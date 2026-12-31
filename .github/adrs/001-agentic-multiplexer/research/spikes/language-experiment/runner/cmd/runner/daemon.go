package main

// A daemon under test, started from a command template. The runner knows
// nothing about the daemon's language: it starts a process, talks to its
// socket, and looks at it from outside with ps and lsof.

import (
	"bufio"
	"encoding/json"
	"fmt"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
	"unsafe"
)

var sockN = 0

type Daemon struct {
	tmpl, sock, state, log, dir, fake string
	cmd                               *exec.Cmd
	exited                            chan struct{}
	conns                             []net.Conn
	timeout                           time.Duration
	pids                              map[string]int
	extra                             map[string]string
	streams                           map[string]*stream
}

// expand fills {sock} {state} {log} {dir} {restore} in the daemon command.
func (d *Daemon) expand(restore bool) string {
	r := ""
	if restore {
		r = "restore"
	}
	return strings.NewReplacer("{sock}", d.sock, "{state}", d.state, "{log}", d.log, "{dir}", d.dir, "{restore}", r).Replace(d.tmpl)
}

func NewDaemon(tmpl, dir, fake string) (*Daemon, error) {
	sockN++
	d := &Daemon{tmpl: tmpl, dir: dir, fake: fake, timeout: 5 * time.Second,
		sock:  fmt.Sprintf("%s/.%s-%d-%d.sock", os.Getenv("HOME"), sockPrefix(), os.Getpid(), sockN),
		state: filepath.Join(dir, "state.json"), log: filepath.Join(dir, "ph.log"),
		pids: map[string]int{}, extra: map[string]string{}, streams: map[string]*stream{}}
	return d, d.Start(false)
}

func (d *Daemon) Start(restore bool) error {
	cmd := exec.Command("/bin/sh", "-c", "exec "+d.expand(restore))
	cmd.Env = append(os.Environ(),
		"PH_DEFAULT_CMD="+d.fake+" sh",
		"PH_SCROLLBACK_BYTES=4194304",
		"PH_CLIENT_BUFFER=8388608",
		"PH_FAKE="+d.fake)
	cmd.Dir = d.dir
	ef, _ := os.OpenFile(filepath.Join(d.dir, "daemon.stderr"), os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0o600)
	cmd.Stdout, cmd.Stderr = ef, ef
	if err := cmd.Start(); err != nil {
		return err
	}
	d.cmd = cmd
	d.exited = make(chan struct{})
	go func(c *exec.Cmd, ch chan struct{}) { c.Wait(); close(ch) }(cmd, d.exited)
	for i := 0; i < 2500; i++ {
		if c, err := net.Dial("unix", d.sock); err == nil {
			c.Close()
			return nil
		}
		select {
		case <-d.exited:
			return fmt.Errorf("daemon exited at start: %s", d.Stderr(400))
		default:
		}
		time.Sleep(2 * time.Millisecond)
	}
	return fmt.Errorf("daemon did not open its socket in 5 s")
}

func (d *Daemon) Pid() int { return d.cmd.Process.Pid }

func (d *Daemon) Alive() bool {
	select {
	case <-d.exited:
		return false
	default:
		return true
	}
}

// Stderr returns the tail of what the daemon printed (panics, stack traces).
func (d *Daemon) Stderr(n int) string {
	b, _ := os.ReadFile(filepath.Join(d.dir, "daemon.stderr"))
	return string(b[max(0, len(b)-n):])
}

func (d *Daemon) Do(r Req) Reply {
	rep, c, _, err := call(d.sock, r, d.timeout)
	if err != nil {
		return Reply{Err: err.Error()}
	}
	c.Close()
	return rep
}

func (d *Daemon) Snap() (Snap, error) {
	var s Snap
	rep := d.Do(Req{Op: "state"})
	if !rep.OK {
		return s, fmt.Errorf("%s", rep.Err)
	}
	if err := json.Unmarshal([]byte(rep.Text), &s); err != nil {
		return s, err
	}
	for _, t := range s.Tabs {
		for _, p := range t.Panes {
			if p.Pid != 0 {
				d.pids[p.Name] = p.Pid
			}
		}
	}
	return s, nil
}

func (d *Daemon) Patience() time.Duration { return 2 * time.Second }

func (d *Daemon) Crash() error {
	st, _ := d.Snap()
	d.cmd.Process.Signal(syscall.SIGKILL)
	<-d.exited
	if err := d.Start(true); err != nil {
		return err
	}
	for i := 0; i < st.Clients; i++ {
		d.Do(Req{Op: "attach"})
	}
	return nil
}

// Client: the two old lifecycle clients. "slow" subscribes and never reads;
// "gone" subscribes and disconnects at once.
func (d *Daemon) Client(kind string) error {
	rep, c, _, err := call(d.sock, Req{Op: "subscribe"}, d.timeout)
	if err != nil || !rep.OK {
		return fmt.Errorf("subscribe failed: %v %s", err, rep.Err)
	}
	if kind == "gone" {
		c.Close()
	} else {
		d.conns = append(d.conns, c)
	}
	return nil
}

func (d *Daemon) Close() {
	for _, c := range d.conns {
		c.Close()
	}
	for _, s := range d.streams {
		s.c.Close()
	}
	d.cmd.Process.Signal(syscall.SIGTERM)
	select {
	case <-d.exited:
	case <-time.After(500 * time.Millisecond):
		d.cmd.Process.Signal(syscall.SIGKILL)
		<-d.exited
	}
	os.Remove(d.sock)
	for _, pid := range d.pids { // stop pane programs a daemon left behind
		syscall.Kill(pid, syscall.SIGKILL)
	}
}

// ---- feature 4: a client stream that reads one pane's output ----

type stream struct {
	mu       sync.Mutex
	c        net.Conn
	first    byte
	redraw   []byte
	out      []byte
	closed   bool
	stalled  bool // never reads; closed is found by poll, see peerGone
	frames   int
	startErr string
}

// peerGone reports whether the daemon has closed this connection, without
// reading from it. A client that never reads cannot see an EOF behind the
// frames still queued in its receive buffer, but the kernel reports the
// hang-up through poll (POLLHUP) all the same.
func peerGone(c net.Conn) bool {
	rc, err := c.(*net.UnixConn).SyscallConn()
	if err != nil {
		return true
	}
	gone := false
	rc.Control(func(fd uintptr) {
		pfd := struct {
			fd      int32
			events  int16
			revents int16
		}{fd: int32(fd), events: 0x1} // POLLIN
		syscall.Syscall(syscall.SYS_POLL, uintptr(unsafe.Pointer(&pfd)), 1, 0)
		gone = pfd.revents&0x10 != 0 // POLLHUP
	})
	return gone
}

// openStream subscribes to pane; it starts reading after delay (-1 = never).
func (d *Daemon) openStream(name, pane string, delay time.Duration) error {
	rep, c, br, err := call(d.sock, Req{Op: "subscribe", Pane: pane}, d.timeout)
	if err != nil || !rep.OK {
		return fmt.Errorf("subscribe failed: %v %s", err, rep.Err)
	}
	s := &stream{c: c, stalled: delay < 0}
	d.streams[name] = s
	if delay < 0 {
		return nil
	}
	go func() {
		time.Sleep(delay)
		for {
			t, p, err := readFrame(br, 0)
			s.mu.Lock()
			if err != nil {
				s.closed = true
				s.mu.Unlock()
				return
			}
			if s.frames == 0 {
				s.first = t
			}
			s.frames++
			switch t {
			case 'R':
				s.redraw = append(s.redraw[:0], p...)
			case 'O':
				s.out = append(s.out, p...)
			}
			s.mu.Unlock()
		}
	}()
	return nil
}

// streamKeys: NAME.first, .closed, .bytes, .lines, .gaps, .last, .redraw
func (d *Daemon) streamKeys(m map[string]string) {
	for n, s := range d.streams {
		s.mu.Lock()
		m[n+".first"] = string(rune(max(s.first, ' ')))
		if s.first == 0 {
			m[n+".first"] = ""
		}
		if s.stalled && !s.closed {
			s.closed = peerGone(s.c)
		}
		m[n+".closed"] = strconv.FormatBool(s.closed)
		m[n+".bytes"] = strconv.Itoa(len(s.out))
		lines, gaps, _, last := floodLines(string(s.out))
		m[n+".lines"], m[n+".gaps"], m[n+".last"] = strconv.Itoa(lines), strconv.Itoa(gaps), strconv.Itoa(last)
		m[n+".redraw"] = string(s.redraw)
		m[n+".out"] = string(s.out)
		m[n+".end"] = strconv.FormatBool(strings.Contains(string(s.out), "END"))
		s.mu.Unlock()
	}
}

// floodLines counts "line NNNNNN" lines from the fake's flood and how many
// times the numbering skips (lost or reordered output).
func floodLines(s string) (lines, gaps, first, last int) {
	first, last = -1, -1
	for _, l := range strings.Split(s, "\n") {
		i := strings.Index(l, "line ")
		if i < 0 || len(l) < i+11 {
			continue
		}
		n, err := strconv.Atoi(l[i+5 : i+11])
		if err != nil {
			continue
		}
		if lines > 0 && n != last+1 {
			gaps++
		}
		if lines == 0 {
			first = n
		}
		lines++
		last = n
	}
	return
}

// ---- looking at processes from outside ----

// procState: "" if no such process, else ps's STAT (Z = zombie).
func procState(pid int) string {
	out, _ := exec.Command("ps", "-o", "stat=", "-p", strconv.Itoa(pid)).Output()
	return strings.TrimSpace(string(out))
}

func rssMB(pid int) float64 {
	out, _ := exec.Command("ps", "-o", "rss=", "-p", strconv.Itoa(pid)).Output()
	kb, _ := strconv.Atoi(strings.TrimSpace(string(out)))
	return float64(kb) / 1024
}

func cpuPct(pid int) float64 {
	out, _ := exec.Command("ps", "-o", "%cpu=", "-p", strconv.Itoa(pid)).Output()
	f, _ := strconv.ParseFloat(strings.TrimSpace(string(out)), 64)
	return f
}

func fdCount(pid int) int {
	out, _ := exec.Command("lsof", "-n", "-P", "-p", strconv.Itoa(pid)).Output()
	return max(0, strings.Count(string(out), "\n")-1)
}

func threadCount(pid int) int {
	out, _ := exec.Command("ps", "-M", "-p", strconv.Itoa(pid)).Output()
	return max(0, strings.Count(string(out), "\n")-1)
}

// children: direct child pids of pid, and how many are zombies.
func children(pid int) (all []int, zombies int) {
	out, _ := exec.Command("ps", "-A", "-o", "pid=,ppid=,stat=").Output()
	for _, l := range strings.Split(string(out), "\n") {
		f := strings.Fields(l)
		if len(f) < 3 || f[1] != strconv.Itoa(pid) {
			continue
		}
		p, _ := strconv.Atoi(f[0])
		all = append(all, p)
		if strings.HasPrefix(f[2], "Z") {
			zombies++
		}
	}
	return
}

// fakesRunning: phfake processes alive anywhere whose command line has this
// run's fake path (catches orphans re-parented to launchd).
func fakesRunning(fake string) []int {
	out, _ := exec.Command("pgrep", "-f", fake).Output()
	var pids []int
	for _, f := range strings.Fields(string(out)) {
		p, _ := strconv.Atoi(f)
		pids = append(pids, p)
	}
	return pids
}

var _ = bufio.NewReader

// sockPrefix names the sockets under $HOME; PH_SOCK_PREFIX lets two people
// running the runner on one machine tell their sockets apart.
func sockPrefix() string {
	if p := os.Getenv("PH_SOCK_PREFIX"); p != "" {
		return p
	}
	return "r5-ref"
}

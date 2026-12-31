package main

// The real world: ptys, processes, the socket, and main. Nothing here holds
// layout state or makes decisions; it moves bytes between the OS and Core.

import (
	"encoding/json"
	"fmt"
	"log"
	"os"
	"os/exec"
	"strings"
	"sync"
	"syscall"
	"time"
	"unsafe"
)

func ioctl(fd, req uintptr, arg unsafe.Pointer) error {
	if _, _, e := syscall.Syscall(syscall.SYS_IOCTL, fd, req, uintptr(arg)); e != 0 {
		return e
	}
	return nil
}

func setWinsize(f *os.File, cols, rows int) {
	ws := [4]uint16{uint16(rows), uint16(cols), 0, 0}
	ioctl(f.Fd(), syscall.TIOCSWINSZ, unsafe.Pointer(&ws))
}

func openPty() (*os.File, *os.File, error) {
	m, err := os.OpenFile("/dev/ptmx", os.O_RDWR, 0)
	if err != nil {
		return nil, nil, err
	}
	var name [128]byte
	for _, r := range []struct {
		req uintptr
		arg unsafe.Pointer
	}{{0x20007454, nil}, {0x20007452, nil}, {0x40807453, unsafe.Pointer(&name[0])}} { // grant, unlock, name
		if err := ioctl(m.Fd(), r.req, r.arg); err != nil {
			m.Close()
			return nil, nil, err
		}
	}
	s, err := os.OpenFile(strings.TrimRight(string(name[:]), "\x00"), os.O_RDWR|syscall.O_NOCTTY, 0)
	if err != nil {
		m.Close()
	}
	return m, s, err
}

// ptyProc is one pane's program. Its own mutex guards the master fd, so a
// resize or write can never touch an fd that a close has released (the
// round 4 core raced here, baseline finding 10).
//
// Input is queued and written by the pane's own writer goroutine, never
// under the core lock. A program that stops reading its input would
// otherwise block that write, and with it the core lock, the pane's own
// output reader, and the whole daemon (found by the battery's input fuzz:
// the program blocks writing its echo, the daemon blocks writing its input).
// The queue holds at most maxInput bytes; beyond that new input is dropped.
//
// Input that arrives before the program has printed anything is held until
// its first output, or for at most a second. A program that has not started
// yet has not switched its terminal to raw mode, so the pty itself would
// echo the text and the program would then echo it again: the well-known
// race of tmux new-window followed at once by send-keys, which agents hit
// all the time.
type ptyProc struct {
	mu      sync.Mutex
	cond    *sync.Cond
	m       *os.File
	pid     int
	closed  bool
	ready   bool          // the program has printed something, or a second has passed
	queue   []byte        // input not yet written
	dropped int           // input bytes dropped because the queue was full
	done    chan struct{} // closed once the program is reaped
}

const maxInput = 8 << 20

func (p *ptyProc) Write(b []byte) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.closed {
		return
	}
	if len(p.queue)+len(b) > maxInput {
		p.dropped += len(b)
		return
	}
	p.queue = append(p.queue, b...)
	p.cond.Signal()
}

// setReady lets the writer start.
func (p *ptyProc) setReady() {
	p.mu.Lock()
	defer p.mu.Unlock()
	if !p.ready {
		p.ready = true
		p.cond.Signal()
	}
}

// writer writes queued input until the pty is closed.
func (p *ptyProc) writer() {
	for {
		p.mu.Lock()
		for !p.closed && (!p.ready || len(p.queue) == 0) {
			p.cond.Wait()
		}
		if p.closed {
			p.mu.Unlock()
			return
		}
		b := p.queue
		p.queue = nil
		p.mu.Unlock()
		if _, err := p.m.Write(b); err != nil {
			return
		}
	}
}

func (p *ptyProc) Resize(cols, rows int) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if !p.closed {
		setWinsize(p.m, cols, rows)
	}
}

func (p *ptyProc) Pid() int { return p.pid }

// Kill ends the program: hangup to its process group and the pty closed; if
// it is still there a second later, SIGKILL the group. The wait goroutine
// reaps it either way, so nothing is left as a zombie.
func (p *ptyProc) Kill() {
	syscall.Kill(-p.pid, syscall.SIGHUP)
	p.closeMaster()
	go func() {
		select {
		case <-p.done:
		case <-time.After(time.Second):
			syscall.Kill(-p.pid, syscall.SIGKILL)
		}
	}()
}

func (p *ptyProc) closeMaster() {
	p.mu.Lock()
	defer p.mu.Unlock()
	if !p.closed {
		p.closed = true
		p.queue = nil
		p.cond.Broadcast()
		p.m.Close()
	}
}

// ptySpawner starts argv on a new pty as a session leader.
func ptySpawner(c *Core, id int, name string, argv []string, cwd string, cols, rows int) (Proc, error) {
	m, s, err := openPty()
	if err != nil {
		return nil, err
	}
	setWinsize(m, cols, rows)
	cmd := exec.Command(argv[0], argv[1:]...)
	cmd.Dir = cwd
	cmd.Env = append(os.Environ(), "PH_PANE="+name, "TERM=xterm-256color")
	cmd.Stdin, cmd.Stdout, cmd.Stderr = s, s, s
	cmd.SysProcAttr = &syscall.SysProcAttr{Setsid: true, Setctty: true, Ctty: 0}
	if err := cmd.Start(); err != nil {
		m.Close()
		s.Close()
		return nil, err
	}
	s.Close()
	p := &ptyProc{m: m, pid: cmd.Process.Pid, done: make(chan struct{})}
	p.cond = sync.NewCond(&p.mu)
	go p.writer()
	time.AfterFunc(time.Second, p.setReady)
	readDone := make(chan struct{})
	go func() {
		defer close(readDone)
		b := make([]byte, 64<<10)
		for {
			n, err := m.Read(b)
			if n > 0 {
				c.Feed(id, b[:n])
				p.setReady()
			}
			if err != nil {
				return
			}
		}
	}()
	go func() {
		cmd.Wait()
		close(p.done)
		// Let the last output in before the pane is marked ended. A child
		// that kept the pty open (a background job) must not hold this up.
		select {
		case <-readDone:
		case <-time.After(500 * time.Millisecond):
		}
		p.closeMaster()
		c.Exited(id, exitReason(cmd.ProcessState))
	}()
	return p, nil
}

// exitReason: "0".."255" for an exit code, "sigN" for a signal.
func exitReason(ps *os.ProcessState) string {
	if ps == nil {
		return "0"
	}
	if ws, ok := ps.Sys().(syscall.WaitStatus); ok && ws.Signaled() {
		return fmt.Sprintf("sig%d", int(ws.Signal()))
	}
	return fmt.Sprint(ps.ExitCode())
}

// killStale ends a program a previous daemon started and left behind when
// it died (a program that ignores hangup survives its pty closing). Only a
// process that still leads its own group and runs the same command is
// killed, so a reused pid is left alone.
func killStale(pid int, argv []string) {
	if pid <= 1 || len(argv) == 0 {
		return
	}
	out, err := exec.Command("ps", "-o", "pgid=,command=", "-p", fmt.Sprint(pid)).Output()
	if err != nil {
		return
	}
	f := strings.Fields(string(out))
	if len(f) < 2 || f[0] != fmt.Sprint(pid) || !strings.HasPrefix(strings.Join(f[1:], " "), strings.Join(argv, " ")) {
		return
	}
	syscall.Kill(-pid, syscall.SIGKILL)
}

func defaultArgv() []string {
	if f := strings.Fields(os.Getenv("PH_DEFAULT_CMD")); len(f) > 0 {
		return f
	}
	if sh := os.Getenv("SHELL"); sh != "" {
		return []string{sh}
	}
	return []string{"/bin/sh"}
}

func main() {
	a := os.Args[1:]
	if len(a) == 0 {
		fmt.Println("usage: ph daemon SOCK STATE [LOG] [restore] | ph do SOCK JSON")
		return
	}
	switch a[0] {
	case "daemon":
		if len(a) < 3 {
			log.Fatal("usage: ph daemon SOCK STATE [LOG] [restore]")
		}
		lp, restore := "", false
		for _, x := range a[3:] {
			if x == "restore" {
				restore = true
			} else {
				lp = x
			}
		}
		os.Exit(runDaemon(a[1], a[2], lp, restore))
	case "do":
		if len(a) < 3 {
			log.Fatal("usage: ph do SOCK JSON")
		}
		var r Req
		json.Unmarshal([]byte(a[2]), &r)
		rep, c, err := call(a[1], r)
		if err != nil {
			log.Fatal(err)
		}
		c.Close()
		b, _ := json.Marshal(rep)
		fmt.Println(string(b))
	}
}

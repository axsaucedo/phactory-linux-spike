package main

// The robustness battery. Every part starts its own daemon, drives it only
// through the socket and looks at it only from outside (ps, lsof), so it
// runs unchanged against a daemon in any language. Each part prints numbers
// and findings, and passes or fails on the rule written next to it.

import (
	"bufio"
	"encoding/binary"
	"encoding/json"
	"fmt"
	"math/rand"
	"net"
	"os"
	"os/exec"
	"strconv"
	"strings"
	"syscall"
	"time"
)

type Part struct {
	Name     string         `json:"name"`
	Pass     bool           `json:"pass"`
	Rule     string         `json:"rule"`
	Numbers  map[string]any `json:"numbers"`
	Findings []string       `json:"findings"`
	Seconds  float64        `json:"seconds"`
}

type BatterySummary struct {
	Passed int    `json:"passed"`
	Failed int    `json:"failed"`
	Parts  []Part `json:"parts"`
}

func (p *Part) find(f string, a ...any) { p.Findings = append(p.Findings, fmt.Sprintf(f, a...)) }

var allParts = []string{"soak", "churn", "faults", "protofuzz", "termfuzz", "inputfuzz", "restart"}

// seed shifts every random source in the battery, so two runs can differ.
var seed int64

// runFake copies phfake to a folder of this run's own, so every pgrep by its
// path (the restart part counts and kills by it) sees only programs this run
// started, and two batteries on one machine cannot kill each other's panes.
func runFake() string {
	dir, _ := os.MkdirTemp(tmpRoot(), "fake-")
	dst := dir + "/phfake"
	if b, err := os.ReadFile(fakePath()); err == nil && os.WriteFile(dst, b, 0o755) == nil {
		return dst
	}
	return fakePath()
}

func runBattery(cmd, only string, soakSec int, scale float64) BatterySummary {
	var sum BatterySummary
	fake := runFake()
	for _, name := range allParts {
		if only != "" && !strings.Contains(","+only+",", ","+name+",") {
			continue
		}
		dir, _ := os.MkdirTemp(tmpRoot(), "battery-"+name+"-")
		p := Part{Name: name, Numbers: map[string]any{}}
		start := time.Now()
		fmt.Printf("battery %s ...\n", name)
		d, err := NewDaemon(cmd, dir, fake)
		if err != nil {
			p.find("daemon did not start: %v", err)
		} else {
			d.timeout = 2 * time.Second
			stop := watchdog(d, &p)
			switch name {
			case "soak":
				soakPart(d, &p, soakSec)
			case "churn":
				churnPart(d, &p, scale)
			case "faults":
				faultsPart(d, &p, cmd, dir)
			case "protofuzz":
				protoFuzz(d, &p, scale)
			case "termfuzz":
				termFuzz(d, &p)
			case "inputfuzz":
				inputFuzz(d, &p, scale)
			case "restart":
				restartLoop(d, &p, scale)
			}
			close(stop)
			time.Sleep(200 * time.Millisecond)
			d.Close()
		}
		p.Seconds = time.Since(start).Seconds()
		if p.Pass {
			sum.Passed++
		} else {
			sum.Failed++
		}
		fmt.Printf("battery %s pass=%v %v\n", name, p.Pass, p.Numbers)
		for _, f := range p.Findings {
			fmt.Printf("  finding: %s\n", f)
		}
		sum.Parts = append(sum.Parts, p)
	}
	return sum
}

// watchdog kills a daemon that passes 3 GB resident, to protect the machine.
func watchdog(d *Daemon, p *Part) chan struct{} {
	stop := make(chan struct{})
	kills := 0
	go func() {
		for {
			select {
			case <-stop:
				if kills > 0 {
					p.find("watchdog: the daemon passed 3 GB resident and was killed %d times", kills)
				}
				return
			case <-time.After(100 * time.Millisecond):
			}
			if d.Alive() && rssMB(d.Pid()) > 3000 {
				d.cmd.Process.Signal(syscall.SIGKILL)
				kills++
			}
		}
	}()
	return stop
}

// ok sends a request and reports whether a reply came within the deadline.
func (d *Daemon) ok(r Req) (Reply, time.Duration, bool) {
	t0 := time.Now()
	rep, c, _, err := call(d.sock, r, d.timeout)
	if err != nil {
		return Reply{Err: err.Error()}, time.Since(t0), false
	}
	c.Close()
	return rep, time.Since(t0), true
}

func (d *Daemon) crashNote(p *Part, what string) bool {
	if d.Alive() {
		return false
	}
	p.find("daemon died during %s: %s", what, oneLine(d.Stderr(600)))
	return true
}

func oneLine(s string) string {
	s = strings.TrimSpace(s)
	if i := strings.Index(s, "goroutine "); i > 0 && i < len(s) { // keep panic line and first frames
		s = s[:min(len(s), i+400)]
	}
	return strings.Join(strings.Fields(s), " ")
}

type sample struct {
	T       float64 `json:"t"`
	RSS     float64 `json:"rss_mb"`
	FDs     int     `json:"fds"`
	Threads int     `json:"threads"`
	CPU     float64 `json:"cpu"`
	StateMS float64 `json:"state_ms"`
}

func take(d *Daemon, t0 time.Time) sample {
	_, el, _ := d.ok(Req{Op: "state"})
	pid := d.Pid()
	return sample{T: time.Since(t0).Seconds(), RSS: rssMB(pid), FDs: fdCount(pid), Threads: threadCount(pid), CPU: cpuPct(pid),
		StateMS: float64(el.Microseconds()) / 1000}
}

// ---- soak: 22 panes over 8 tabs, agents cycling states with bursts ----
// Rule: alive; no state request over 1 s; from the first quarter to the end,
// resident memory grows less than max(20 MB, 20 %), fds by at most 2,
// threads by at most 4.
func soakPart(d *Daemon, p *Part, sec int) {
	p.Rule = "alive; state < 1 s; from 25% to end: RSS growth < max(20 MB, 20%), fds +2, threads +4"
	d.ok(Req{Op: "ui-size", Cols: 200, Rows: 60})
	d.ok(Req{Op: "attach"})
	n := 0
	for t := 0; t < 8; t++ {
		per := 3
		if t >= 6 {
			per = 2
		}
		for i := 0; i < per; i++ {
			n++
			argv := []string{d.fake, "soak", strconv.Itoa(n)}
			name := fmt.Sprintf("s%d", n)
			if i == 0 {
				d.ok(Req{Op: "newtab", Name: name, Argv: argv})
			} else {
				dir := "h"
				if i == 2 {
					dir = "v"
				}
				d.ok(Req{Op: "split", Pane: fmt.Sprintf("s%d", n-1), Name: name, Data: []byte(dir), Argv: argv})
			}
		}
	}
	// one client reading everything, as the owner's attached terminal would
	if rep, c, br, err := call(d.sock, Req{Op: "subscribe"}, 2*time.Second); err == nil && rep.OK {
		go func() {
			for {
				if _, _, err := readFrame(br, 0); err != nil {
					return
				}
			}
		}()
		defer c.Close()
	}
	t0 := time.Now()
	var ss []sample
	worst := 0.0
	for time.Since(t0) < time.Duration(sec)*time.Second {
		time.Sleep(5 * time.Second)
		if d.crashNote(p, "soak") {
			break
		}
		s := take(d, t0)
		ss = append(ss, s)
		worst = max(worst, s.StateMS)
		d.ok(Req{Op: "tab", B: 1})
	}
	p.Numbers["samples"] = ss
	p.Numbers["panes"] = n
	p.Numbers["worst_state_ms"] = worst
	if len(ss) < 4 || !d.Alive() {
		return
	}
	a, z := ss[len(ss)/4], ss[len(ss)-1]
	p.Numbers["rss_mb_quarter_end"] = []float64{a.RSS, z.RSS}
	// Memory is judged on the mean of the second quarter against the mean of
	// the last quarter, not on two single samples: with full scrollbacks the
	// C library frees whole pages, so resident memory saw-tooths by 30 to 40 MB
	// and one sample at the end decides nothing (referee fix, both daemons).
	mean := func(xs []sample) float64 {
		t := 0.0
		for _, x := range xs {
			t += x.RSS
		}
		return t / float64(len(xs))
	}
	q := len(ss) / 4
	ma, mz := mean(ss[q:2*q]), mean(ss[len(ss)-q:])
	p.Numbers["rss_mb_mean_q2_q4"] = []float64{ma, mz}
	a.RSS, z.RSS = ma, mz
	p.Numbers["fds_quarter_end"] = []int{a.FDs, z.FDs}
	p.Numbers["threads_quarter_end"] = []int{a.Threads, z.Threads}
	cpu := 0.0
	for _, s := range ss {
		cpu += s.CPU
	}
	p.Numbers["mean_cpu_pct"] = cpu / float64(len(ss))
	p.Pass = worst < 1000 && z.RSS-a.RSS < max(20, a.RSS*0.2) && z.FDs-a.FDs <= 2 && z.Threads-a.Threads <= 4
}

// ---- churn ----
// Rule: alive; after each phase fds return within 2 of the start, no zombie
// children, no extra children, resident memory grows less than 30 MB overall.
func churnPart(d *Daemon, p *Part, scale float64) {
	p.Rule = "alive; after each phase fds within +2, 0 zombies, no leftover children; RSS growth < 30 MB"
	d.ok(Req{Op: "ui-size", Cols: 160, Rows: 50})
	d.ok(Req{Op: "newtab", Name: "base", Argv: []string{d.fake, "sh"}})
	time.Sleep(300 * time.Millisecond)
	pid := d.Pid()
	fd0, rss0 := fdCount(pid), rssMB(pid)
	kids0, _ := children(pid)
	check := func(phase string) bool {
		time.Sleep(1500 * time.Millisecond)
		if d.crashNote(p, phase) {
			return false
		}
		fd := fdCount(pid)
		kids, z := children(pid)
		p.Numbers[phase+"_fds"] = []int{fd0, fd}
		p.Numbers[phase+"_children"] = []int{len(kids0), len(kids)}
		p.Numbers[phase+"_zombies"] = z
		good := true
		if fd-fd0 > 2 {
			p.find("%s: file descriptors grew from %d to %d", phase, fd0, fd)
			good = false
		}
		if z > 0 || len(kids) > len(kids0) {
			p.find("%s: %d children left (%d zombies), %d at start", phase, len(kids), z, len(kids0))
			good = false
		}
		return good
	}
	N := max(10, int(1000*scale))
	bad := 0
	for i := 0; i < N; i++ {
		if _, _, ok := d.ok(Req{Op: "newtab", Name: "c", Argv: []string{d.fake, "sh"}}); !ok {
			bad++
		}
		d.ok(Req{Op: "kill", Pane: "c"})
	}
	p.Numbers["create_close_cycles"] = N
	g1 := check("create_close")
	for i := 0; i < N; i++ {
		d.ok(Req{Op: "attach"})
		if rep, c, _, err := call(d.sock, Req{Op: "subscribe"}, 2*time.Second); err == nil && rep.OK {
			c.Close()
		}
		d.ok(Req{Op: "detach"})
	}
	p.Numbers["attach_detach_cycles"] = N
	g2 := check("attach_detach")
	S := max(4, int(200*scale))
	r := rand.New(rand.NewSource(7 + seed))
	for i := 0; i < S; i++ {
		d.ok(Req{Op: "split", Pane: "base", Name: "x1", Data: []byte("h"), Argv: []string{d.fake, "sh"}})
		d.ok(Req{Op: "split", Pane: "x1", Name: "x2", Data: []byte("v"), Argv: []string{d.fake, "sh"}})
		d.ok(Req{Op: "split", Pane: "x2", Name: "x3", Data: []byte("h"), Argv: []string{d.fake, "sh"}})
		for j := 0; j < 10; j++ {
			d.ok(Req{Op: "ui-size", Cols: 40 + r.Intn(200), Rows: 10 + r.Intn(60)})
		}
		for _, n := range []string{"x1", "x2", "x3"} {
			d.ok(Req{Op: "kill", Pane: n})
		}
	}
	p.Numbers["split_resize_storms"] = S
	g3 := check("storms")
	rss := rssMB(pid)
	p.Numbers["rss_mb_start_end"] = []float64{rss0, rss}
	p.Numbers["requests_without_reply"] = bad
	if rss-rss0 > 30 {
		p.find("resident memory grew from %.0f MB to %.0f MB", rss0, rss)
	}
	p.Pass = g1 && g2 && g3 && d.Alive() && rss-rss0 <= 30 && bad == 0
}

// ---- faults ----
func faultsPart(d *Daemon, p *Part, cmd, dir string) {
	p.Rule = "alive and answering after every fault; killed programs reaped; stalled and half-open clients cut off; unwritable state survives; a live socket is not taken over"
	pass := true
	pid := d.Pid()
	d.ok(Req{Op: "ui-size", Cols: 160, Rows: 50})
	for i := 0; i < 10; i++ {
		d.ok(Req{Op: "newtab", Name: fmt.Sprintf("k%d", i), Argv: []string{d.fake, "sh"}})
	}
	time.Sleep(500 * time.Millisecond)
	// 1. kill -9 pane programs
	kids, _ := children(pid)
	for _, k := range kids {
		syscall.Kill(k, syscall.SIGKILL)
	}
	time.Sleep(1500 * time.Millisecond)
	left, z := children(pid)
	p.Numbers["killed_programs"] = len(kids)
	p.Numbers["after_kill_children_zombies"] = []int{len(left), z}
	if z > 0 {
		p.find("kill -9 of pane programs left %d zombies", z)
		pass = false
	}
	if d.crashNote(p, "kill -9 of pane programs") {
		return
	}
	d.ok(Req{Op: "newtab", Name: "F", Argv: []string{d.fake, "sh"}})
	time.Sleep(300 * time.Millisecond)
	fd0 := fdCount(pid)
	// 2. kill -9 clients mid-frame (a child process reading a stream)
	self, _ := os.Executable()
	for i := 0; i < 5; i++ {
		c := exec.Command(self, "client-read", d.sock)
		c.Start()
		time.Sleep(100 * time.Millisecond)
		d.ok(Req{Op: "send", Pane: "F", Data: []byte("flood 20000\r")})
		time.Sleep(time.Duration(20+i*30) * time.Millisecond)
		c.Process.Signal(syscall.SIGKILL)
		c.Wait()
	}
	time.Sleep(2 * time.Second)
	if d.crashNote(p, "kill -9 of clients") {
		return
	}
	// 3. a client that subscribes and never reads, during a flood
	rep, sc, sbr, err := call(d.sock, Req{Op: "subscribe"}, 2*time.Second)
	if err == nil && rep.OK {
		d.ok(Req{Op: "send", Pane: "F", Data: []byte("flood 100000\r")})
		worst := time.Duration(0)
		for i := 0; i < 40; i++ {
			_, el, ok := d.ok(Req{Op: "state"})
			if !ok {
				p.find("stalled client: a state request got no reply in 2 s")
				pass = false
				break
			}
			worst = max(worst, el)
			time.Sleep(50 * time.Millisecond)
		}
		p.Numbers["stalled_client_worst_state_ms"] = worst.Milliseconds()
		time.Sleep(3 * time.Second)
		// drain what the kernel holds; a daemon that cut us off gives EOF
		sc.SetReadDeadline(time.Now().Add(3 * time.Second))
		closed := false
		for {
			if _, _, err := readFrame(sbr, 0); err != nil {
				closed = !isTimeout(err)
				break
			}
		}
		p.Numbers["stalled_client_cut_off"] = closed
		if !closed {
			p.find("a client that stopped reading was never disconnected: the daemon keeps its connection open (one fd and one writer held per such client)")
			pass = false
		}
		sc.Close()
	}
	// 4. half a request, then silence
	var half []net.Conn
	for i := 0; i < 50; i++ {
		if c, err := net.Dial("unix", d.sock); err == nil {
			c.Write([]byte{'J', 0, 0})
			half = append(half, c)
		}
	}
	_, el, ok := d.ok(Req{Op: "state"})
	p.Numbers["half_request_state_ms"] = el.Milliseconds()
	if !ok {
		p.find("with 50 half-sent requests open, a normal request got no reply")
		pass = false
	}
	time.Sleep(10 * time.Second)
	cut := 0
	for _, c := range half {
		c.SetReadDeadline(time.Now().Add(10 * time.Millisecond))
		if _, err := c.Read(make([]byte, 1)); err != nil && !isTimeout(err) {
			cut++
		}
		c.Close()
	}
	p.Numbers["half_requests_cut_after_10s"] = cut
	if cut < len(half) {
		p.find("%d of %d connections that sent half a request were still held open after 10 s (no read deadline)", len(half)-cut, len(half))
	}
	time.Sleep(time.Second)
	p.Numbers["fds_before_after_client_faults"] = []int{fd0, fdCount(pid)}
	if fdCount(pid)-fd0 > 2 {
		p.find("file descriptors grew from %d to %d over the client faults", fd0, fdCount(pid))
		pass = false
	}
	// 5. state file unwritable
	os.Chmod(dir, 0o500)
	d.ok(Req{Op: "newtab", Name: "U", Argv: []string{d.fake, "sh"}})
	_, _, ok = d.ok(Req{Op: "kill", Pane: "U"})
	os.Chmod(dir, 0o700)
	p.Numbers["unwritable_state_survived"] = ok && d.Alive()
	if !ok || !d.Alive() {
		p.find("with the state folder unwritable the daemon stopped answering")
		pass = false
	}
	if !strings.Contains(strings.ToLower(d.Stderr(2000)), "state") {
		p.find("with the state folder unwritable the daemon said nothing (no error on stderr or in a reply): the layout silently stops being saved")
	}
	// 6. a second daemon on the same socket while the first is alive
	before, _ := d.Snap()
	d2 := &Daemon{tmpl: cmd, sock: d.sock, dir: dir + "/second", fake: d.fake, state: dir + "/second/state.json", log: dir + "/second/ph.log",
		pids: map[string]int{}, extra: map[string]string{}, streams: map[string]*stream{}}
	os.MkdirAll(d2.dir, 0o700)
	err2 := d2.Start(false)
	time.Sleep(300 * time.Millisecond)
	after, _ := d.Snap()
	hijacked := len(after.Tabs) != len(before.Tabs)
	p.Numbers["second_daemon_took_live_socket"] = hijacked
	if hijacked {
		p.find("starting a second daemon on the live socket replaced it: the first daemon (with %d tabs) became unreachable", len(before.Tabs))
		pass = false
	}
	if err2 == nil && d2.Alive() {
		d2.cmd.Process.Signal(syscall.SIGKILL)
		<-d2.exited
	}
	// 7. a stale socket file left by a dead daemon
	stale := fmt.Sprintf("%s/.%s-stale-%d.sock", os.Getenv("HOME"), sockPrefix(), os.Getpid())
	l, _ := net.Listen("unix", stale)
	if ul, ok := l.(*net.UnixListener); ok {
		ul.SetUnlinkOnClose(false)
	}
	l.Close()
	d3 := &Daemon{tmpl: cmd, sock: stale, dir: dir + "/third", fake: d.fake, state: dir + "/third/state.json", log: dir + "/third/ph.log",
		pids: map[string]int{}, extra: map[string]string{}, streams: map[string]*stream{}}
	os.MkdirAll(d3.dir, 0o700)
	if err := d3.Start(false); err != nil {
		p.find("a stale socket file stopped the daemon from starting: %v", err)
		pass = false
	} else {
		d3.Close()
	}
	p.Pass = pass && d.Alive()
}

func isTimeout(err error) bool {
	ne, ok := err.(net.Error)
	return ok && ne.Timeout()
}

// clientRead: a stream client in its own process, so it can be kill -9'd.
func clientRead(sock string) {
	_, _, br, err := call(sock, Req{Op: "subscribe"}, 2*time.Second)
	if err != nil {
		return
	}
	for {
		if _, _, err := readFrame(br, 0); err != nil {
			return
		}
	}
}

// ---- protocol fuzz ----
// Rule: every request gets a reply or a closed connection within 2 s; the
// daemon never dies or hangs; afterwards it still works and memory is sane.
func protoFuzz(d *Daemon, p *Part, scale float64) {
	p.Rule = "every request: reply or close within 2 s; no crash, no hang; works afterwards; RSS < 500 MB"
	r := rand.New(rand.NewSource(42 + seed))
	d.ok(Req{Op: "newtab", Name: "P", Argv: []string{d.fake, "sh"}})
	N := max(200, int(20000*scale))
	crashes := map[string]int{}
	hangs := map[string]int{}
	firstCrash := map[string]string{}
	ops := []string{"newtab", "split", "kill", "focus", "tab", "ui-size", "resize-pane", "input", "send", "key", "attach", "detach",
		"next-needy", "redraw", "state", "subscribe", "read", "move-pane", "move-tab", "get-buffer", "", "\x00", strings.Repeat("o", 5000)}
	gen := func(i int) (string, []byte) {
		switch i % 10 {
		case 0:
			b := make([]byte, r.Intn(300))
			r.Read(b)
			return "random bytes", b
		case 1:
			h := []byte{'J', 0xff, 0xff, 0xff, 0xf0}
			return "length near 4 GiB", h
		case 2:
			b, _ := json.Marshal(Req{Op: ops[r.Intn(len(ops))]})
			h := make([]byte, 5)
			h[0] = 'J'
			binary.BigEndian.PutUint32(h[1:], uint32(len(b)+50))
			return "truncated frame", append(h, b...)
		case 3:
			return "bad json", frameBytes('J', []byte(`{"op":"state",`+strings.Repeat("[", r.Intn(5000))))
		case 4:
			return "wrong types", frameBytes('J', []byte(fmt.Sprintf(`{"op":%q,"pane":7,"cols":"x","a":-1,"data":"!!notbase64"}`, ops[r.Intn(len(ops))])))
		case 5:
			req := Req{Op: ops[r.Intn(len(ops))], Pane: []string{"", "P", "nope", "\x00", strings.Repeat("p", 10000)}[r.Intn(5)],
				A: r.Intn(200) - 100, B: r.Intn(200) - 100, Cols: r.Intn(400) - 100, Rows: r.Intn(300) - 100}
			b, _ := json.Marshal(req)
			return "valid frame, odd values (op " + req.Op + ")", frameBytes('J', b)
		case 6:
			return "unknown frame type", frameBytes(byte(r.Intn(256)), []byte(`{"op":"state"}`))
		case 7:
			b, _ := json.Marshal(Req{Op: "key", Data: []byte([]string{"Q-x", "", "C-", "\xff", "S-S-S-"}[r.Intn(5)])})
			return "key op, odd key names", frameBytes('J', b)
		case 8:
			b, _ := json.Marshal(Req{Op: "send", Pane: "P", Data: make([]byte, 1<<20)})
			return "1 MiB send", frameBytes('J', b)
		default:
			b, _ := json.Marshal(Req{Op: "ui-size", Cols: 2000 + r.Intn(2000), Rows: 1000 + r.Intn(1000)})
			return "very large window", frameBytes('J', b)
		}
	}
	replies, closes := 0, 0
	for i := 0; i < N; i++ {
		kind, b := gen(i)
		c, err := net.Dial("unix", d.sock)
		if err != nil {
			crashes[kind]++
			restart(d, p, kind, firstCrash)
			continue
		}
		c.SetDeadline(time.Now().Add(2 * time.Second))
		c.Write(b)
		c.(*net.UnixConn).CloseWrite() // we are done sending; silence is tested in faults

		_, _, err = readFrame(bufio.NewReader(c), 0)
		c.Close()
		switch {
		case err == nil:
			replies++
		case isTimeout(err):
			hangs[kind]++
		default:
			closes++
		}
		if !d.Alive() {
			crashes[kind]++
			restart(d, p, kind, firstCrash)
			continue
		}
		if i%500 == 0 {
			if _, _, ok := d.ok(Req{Op: "state"}); !ok {
				hangs["daemon stopped answering"]++
				restart(d, p, "hang after "+kind, firstCrash)
			}
		}
	}
	rss := 0.0
	if d.Alive() {
		rss = rssMB(d.Pid())
	}
	_, _, works := d.ok(Req{Op: "newtab", Name: "after", Argv: []string{d.fake, "sh"}})
	p.Numbers["requests"] = N
	p.Numbers["replies"] = replies
	p.Numbers["closed_without_reply"] = closes
	p.Numbers["no_answer_in_2s_by_kind"] = hangs
	p.Numbers["daemon_deaths_by_kind"] = crashes
	p.Numbers["rss_mb_end"] = rss
	p.Numbers["works_after"] = works
	for k, v := range firstCrash {
		p.find("crash on %s: %s", k, v)
	}
	for k, v := range hangs {
		p.find("%d requests of kind %q got neither a reply nor a close within 2 s", v, k)
	}
	p.Pass = len(crashes) == 0 && len(hangs) == 0 && works && rss < 500
}

func frameBytes(t byte, p []byte) []byte {
	h := make([]byte, 5)
	h[0] = t
	binary.BigEndian.PutUint32(h[1:], uint32(len(p)))
	return append(h, p...)
}

func restart(d *Daemon, p *Part, kind string, first map[string]string) {
	if _, seen := first[kind]; !seen {
		first[kind] = oneLine(d.Stderr(1500))
	}
	if d.Alive() {
		d.cmd.Process.Signal(syscall.SIGKILL)
		<-d.exited
	}
	os.Remove(d.state)
	os.WriteFile(d.dir+"/daemon.stderr", nil, 0o600)
	if err := d.Start(false); err == nil {
		d.ok(Req{Op: "newtab", Name: "P", Argv: []string{d.fake, "sh"}})
	}
}

// ---- terminal fuzz ----
// Rule: alive; each hostile pane ends showing exactly the known screen
// after its reset; memory < 500 MB.
func termFuzz(d *Daemon, p *Part) {
	p.Rule = "alive; after hostile output and a reset each pane shows exactly the known screen; RSS < 500 MB"
	d.ok(Req{Op: "ui-size", Cols: 160, Rows: 50})
	for i := 1; i <= 4; i++ {
		req := Req{Op: "newtab", Name: fmt.Sprintf("h%d", i), Argv: []string{d.fake, "hostile", strconv.Itoa(i)}}
		if i > 1 {
			req = Req{Op: "split", Pane: fmt.Sprintf("h%d", i-1), Name: fmt.Sprintf("h%d", i), Data: []byte("v"), Argv: req.Argv}
		}
		d.ok(req)
	}
	want := "KNOWN 1\nKNOWN 2\nKNOWN 3\nKNOWN 4\nKNOWN 5\nHOSTILE DONE"
	r := rand.New(rand.NewSource(3 + seed))
	deadline := time.Now().Add(90 * time.Second)
	peak := 0.0
	done := map[string]string{}
	for time.Now().Before(deadline) && len(done) < 4 {
		d.ok(Req{Op: "ui-size", Cols: 60 + r.Intn(140), Rows: 20 + r.Intn(40)}) // resize during the flood
		time.Sleep(200 * time.Millisecond)
		if d.crashNote(p, "terminal fuzz") {
			break
		}
		peak = max(peak, rssMB(d.Pid()))
		s, err := d.Snap()
		if err != nil {
			continue
		}
		for _, t := range s.Tabs {
			for _, pn := range t.Panes {
				if strings.Contains(pn.Text, "HOSTILE DONE") {
					done[pn.Name] = pn.Text
				}
			}
		}
	}
	d.ok(Req{Op: "ui-size", Cols: 160, Rows: 50})
	time.Sleep(300 * time.Millisecond)
	// A pane shorter than the six known lines shows only the last of them on
	// its visible screen (protocol.md section 4); the rest are in its history.
	// So the visible text must be whole trailing lines of the known screen,
	// and the history read with 'read' must end with all of it.
	exact := 0
	if s, err := d.Snap(); err == nil {
		for _, t := range s.Tabs {
			for _, pn := range t.Panes {
				vis := strings.TrimSpace(pn.Text)
				hist := strings.TrimSpace(d.Do(Req{Op: "read", Pane: pn.Name, History: true}).Text)
				if vis != "" && strings.HasSuffix("\n"+want, "\n"+vis) && strings.HasSuffix("\n"+hist, "\n"+want) {
					exact++
				} else {
					p.find("pane %s (%d rows) after reset shows %.120q, history ends %.120q", pn.Name, pn.TermH, pn.Text, lastLines(hist, 6))
				}
			}
		}
	}
	_, el, ok := d.ok(Req{Op: "state"})
	p.Numbers["panes_finished"] = len(done)
	p.Numbers["panes_exact_after_reset"] = exact
	p.Numbers["peak_rss_mb"] = peak
	p.Numbers["state_ms_after"] = el.Milliseconds()
	p.Pass = ok && d.Alive() && exact == 4 && peak < 500
}

// ---- input fuzz ----
// Rule: alive and answering; afterwards plain typing still reaches the pane.
func inputFuzz(d *Daemon, p *Part, scale float64) {
	p.Rule = "alive and answering; afterwards plain typing reaches the pane within 2 s"
	d.ok(Req{Op: "newtab", Name: "K", Argv: []string{d.fake, "keylog"}})
	time.Sleep(300 * time.Millisecond)
	r := rand.New(rand.NewSource(9 + seed))
	frags := []string{"\x1b", "\x1b[", "\x1b[1;", "\x1b[13;2", "\x1b[200~", "\x1b[201~", "\x1bO", "\x1b[<0;1;", "\x1b[?1;", "\x1b]11;rgb:", "\x1b[27u", "\x1b[97;5u"}
	N := max(100, int(5000*scale))
	for i := 0; i < N; i++ {
		var b []byte
		for j := r.Intn(6); j >= 0; j-- {
			if r.Intn(2) == 0 {
				b = append(b, frags[r.Intn(len(frags))]...)
			} else {
				x := make([]byte, r.Intn(20))
				r.Read(x)
				b = append(b, x...)
			}
		}
		b = []byte(strings.ReplaceAll(strings.ReplaceAll(string(b), "\x01", ""), "\x1b[97;5u", "")) // never the prefix key
		if _, _, ok := d.ok(Req{Op: "input", Data: b}); !ok {
			if d.crashNote(p, "input fuzz") {
				break
			}
			p.find("an input request got no reply in 2 s (chunk %q)", b)
			break
		}
	}
	p.Numbers["chunks"] = N
	if !d.Alive() {
		return
	}
	s, _ := d.Snap()
	p.Numbers["tabs_after"] = len(s.Tabs)
	d.ok(Req{Op: "focus", Pane: "K"})
	// A real terminal never leaves a sequence half sent, so the typing comes
	// after a pause: sent at once, "syncmark" would finish a trailing partial
	// CSI such as ESC [ 1 ; and its 's' would be eaten as the final byte
	// (seed 7 at scale 0.1 failed both daemons this way; referee fix).
	time.Sleep(time.Second)
	d.ok(Req{Op: "input", Data: []byte("syncmark")})
	got := false
	for t := time.Now(); time.Since(t) < 2*time.Second; time.Sleep(20 * time.Millisecond) {
		if s, err := d.Snap(); err == nil && strings.Contains(Flatten(s)["K.text"], "syncmark") {
			got = true
			break
		}
	}
	if !got {
		d.ok(Req{Op: "input", Data: []byte("\x1b[201~syncmark2")})
		time.Sleep(500 * time.Millisecond)
		s, _ := d.Snap()
		if strings.Contains(Flatten(s)["K.text"], "syncmark2") {
			p.find("after the fuzz, typing did not reach the pane until a paste-end sequence was sent: an unterminated paste start swallows all later keys")
		} else {
			p.find("after the fuzz, typing never reached the pane again (input decoder stuck)")
		}
	}
	p.Numbers["typing_after"] = got
	p.Pass = got && d.Alive()
}

// ---- restart loop ----
// Rule: 50 kill -9 and restarts, layout identical and agents resumed every
// time; pane programs of killed daemons do not pile up.
func restartLoop(d *Daemon, p *Part, scale float64) {
	p.Rule = "every restart: same layout, agents resumed; programs from killed daemons do not pile up"
	d.ok(Req{Op: "ui-size", Cols: 160, Rows: 50})
	d.ok(Req{Op: "attach"})
	d.ok(Req{Op: "newtab", Name: "A", Argv: []string{d.fake, "agent", "--session-id", "S1"}})
	d.ok(Req{Op: "split", Pane: "A", Name: "B", Data: []byte("h"), Argv: []string{d.fake, "sh"}})
	d.ok(Req{Op: "newtab", Name: "C", Argv: []string{d.fake, "agent", "--session-id", "S2"}})
	d.ok(Req{Op: "split", Pane: "C", Name: "D", Data: []byte("v"), Argv: []string{d.fake, "hupless"}})
	d.ok(Req{Op: "newtab", Name: "E", Argv: []string{d.fake, "sh"}})
	d.ok(Req{Op: "tab", A: 2})
	time.Sleep(500 * time.Millisecond)
	N := max(5, int(50*scale))
	good := 0
	fakes0 := len(fakesRunning(d.fake))
	for i := 0; i < N; i++ {
		before, _ := d.Snap()
		if err := d.Crash(); err != nil {
			p.find("restart %d failed: %v", i+1, err)
			break
		}
		d.ok(Req{Op: "ui-size", Cols: 160, Rows: 50}) // the client sends its size again on reconnect
		bad := settle(d, func(s Snap) []string {
			b := sameLayout(before, s)
			m := Flatten(s)
			if !strings.Contains(m["A.text"], "resumed S1") || !strings.Contains(m["C.text"], "resumed S2") {
				b = append(b, "agents not resumed")
			}
			return b
		})
		if len(bad) > 0 {
			p.find("restart %d: %s", i+1, strings.Join(bad, "; "))
			break
		}
		good++
	}
	time.Sleep(time.Second)
	fakes := len(fakesRunning(d.fake))
	p.Numbers["restarts_ok"] = good
	p.Numbers["restarts"] = N
	p.Numbers["fake_programs_running_start_end"] = []int{fakes0, fakes}
	if fakes > fakes0+1 {
		p.find("%d pane programs from killed daemons are still running (a program that ignores hangup survives each daemon crash and is started again on restore)", fakes-fakes0)
	}
	p.Pass = good == N && fakes <= fakes0+1
	for _, pid := range fakesRunning(d.fake) { // clean up what we started
		syscall.Kill(pid, syscall.SIGKILL)
	}
}

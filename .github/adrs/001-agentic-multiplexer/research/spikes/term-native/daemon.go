package main

// The daemon: owns ptys, feeds each pty's output into a libghostty-vt
// terminal, serves the unix socket. One mutex per pane guards the terminal,
// because libghostty-vt is not safe for concurrent use.

import (
	"bufio"
	"encoding/json"
	"fmt"
	"log"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"os/signal"
	"runtime"
	"strings"
	"sync"
	"syscall"
	"time"
	"unsafe"

	ghostty "go.mitchellh.com/libghostty"
)

type sub struct {
	ch     chan []byte // pre-built frames
	pane   int         // 0 = all-pane events only
	attach bool        // a pass-through client: drop most query replies
	dead   bool
	view   string
	conn   net.Conn
}

type Pane struct {
	id       int
	master   *os.File
	cmd      *exec.Cmd
	argv     []string
	cwd      string
	mu       sync.Mutex // guards everything below
	term     *ghostty.Terminal
	cols     int
	rows     int
	bytes    int64
	exited   bool
	status   Status
	title    string
	attached int
	killed   bool
	// term-native: layout lives in the daemon so any client (and agents) can read it
	name   string
	tab    string
	split  string
	ord    int
	cwdNow string
	views  map[string]int // native views currently showing this pane (tty or terminal id)
}

var (
	pmu    sync.Mutex
	panes  = map[int]*Pane{}
	nextID = 1
	smu    sync.Mutex
	subs   = map[*sub]bool{}
	start  = time.Now()
	// Pause after each pty read so reads batch up. Off by default: on macOS a
	// pty read returns about 1 KB, so even 1 ms capped throughput at 0.9 MB/s.
	linger time.Duration
)

var stateNames = map[ghostty.ProgramStatusState]string{
	ghostty.ProgramStatusStateIdle: "idle", ghostty.ProgramStatusStateWorking: "working",
	ghostty.ProgramStatusStateDone: "done", ghostty.ProgramStatusStateBlocked: "blocked",
	ghostty.ProgramStatusStateError: "error", ghostty.ProgramStatusStateClear: "none",
}
var kindNames = map[ghostty.ProgramStatusKind]string{
	ghostty.ProgramStatusKindPermission: "permission", ghostty.ProgramStatusKindQuestion: "question",
	ghostty.ProgramStatusKindAuth: "auth",
}

// broadcast sends a frame to subscribers of pane id (and, for events, to
// all-pane subscribers). A subscriber that cannot keep up is cut off; it can
// reattach and get a full redraw, which is better than silently losing bytes.
func broadcast(id int, frame []byte, event bool) {
	smu.Lock()
	defer smu.Unlock()
	for s := range subs {
		if s.dead || !(s.pane == id || (event && s.pane == 0)) {
			continue
		}
		select {
		case s.ch <- frame:
		default:
			s.dead = true
			close(s.ch)
			delete(subs, s)
		}
	}
}

func frame(t byte, p []byte) []byte {
	var b strings.Builder
	writeFrame(&b, t, p)
	return []byte(b.String())
}

func emit(p *Pane) { // caller holds p.mu
	b, _ := json.Marshal(p.event())
	log.Printf("event %s", b)
	broadcast(p.id, frame('E', b), true)
}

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

// paneEnv: the daemon's environment minus anything that says "you are in
// tmux" or names the outer terminal, plus our own markers.
func paneEnv(id int, extra []string) []string {
	var env []string
	for _, e := range os.Environ() {
		k := e[:strings.IndexByte(e, '=')]
		switch k {
		case "TMUX", "TMUX_PANE", "TERM", "TERM_PROGRAM", "TERM_PROGRAM_VERSION", "TERM_SESSION_ID",
			"ITERM_SESSION_ID", "LC_TERMINAL", "LC_TERMINAL_VERSION", "COLORTERM", "AMUX_CHILD":
			continue
		}
		env = append(env, e)
	}
	env = append(env, "TERM=xterm-256color", "COLORTERM=truecolor",
		fmt.Sprintf("AMUX_PANE=%d", id), "AMUX_SOCK="+sockPath())
	return append(env, extra...)
}

func newPane(req Req) (*Pane, error) {
	cols, rows := req.Cols, req.Rows
	if cols == 0 {
		cols, rows = 120, 40
	}
	argv := req.Argv
	if len(argv) == 0 {
		argv = []string{"/bin/zsh", "-f"}
	}
	m, s, err := openPty()
	if err != nil {
		return nil, err
	}
	setWinsize(m, cols, rows)
	pmu.Lock()
	id := nextID
	nextID++
	pmu.Unlock()
	p := &Pane{id: id, master: m, argv: argv, cwd: req.Cwd, cols: cols, rows: rows, status: Status{State: "none"},
		name: req.Name, tab: req.Tab, split: req.Split, ord: id, cwdNow: req.Cwd, views: map[string]int{}}
	if p.name == "" {
		p.name = filepath.Base(argv[0])
	}
	if p.tab == "" {
		p.tab = fmt.Sprintf("t%d", id)
	}
	p.term, err = ghostty.NewTerminal(
		ghostty.WithSize(uint16(cols), uint16(rows)),
		ghostty.WithMaxScrollbackLines(50000),
		ghostty.WithMaxScrollbackBytes(1<<40), // lines are the limit, not bytes
		// Replies to the program's queries (DA, DECRQM, OSC 7501 ; ? ...).
		// While a pass-through client is attached its own terminal answers
		// the standard queries, so we only send what it cannot: OSC 7501.
		ghostty.WithWritePty(func(_ *ghostty.Terminal, d []byte) {
			if p.attached > 0 && !strings.HasPrefix(string(d), "\x1b]7501") {
				return
			}
			m.Write(d)
		}),
		ghostty.WithProgramStatus(func(_ *ghostty.Terminal, st ghostty.ProgramStatus) {
			p.status = Status{State: stateNames[st.State], Kind: kindNames[st.Kind], Msg: st.Message, App: st.App}
			emit(p)
		}),
		ghostty.WithTitleChanged(func(t *ghostty.Terminal) { p.title, _ = t.Title() }),
	)
	if err != nil {
		m.Close()
		s.Close()
		return nil, err
	}
	c := exec.Command(argv[0], argv[1:]...)
	c.Dir = req.Cwd
	c.Env = paneEnv(id, req.Env)
	c.Stdin, c.Stdout, c.Stderr = s, s, s
	c.SysProcAttr = &syscall.SysProcAttr{Setsid: true, Setctty: true, Ctty: 0}
	if err := c.Start(); err != nil {
		p.term.Close()
		m.Close()
		s.Close()
		return nil, err
	}
	s.Close()
	p.cmd = c
	pmu.Lock()
	panes[id] = p
	pmu.Unlock()
	go p.readLoop()
	go func() {
		c.Wait()
		p.mu.Lock()
		p.exited = true
		emit(p)
		p.mu.Unlock()
		log.Printf("pane %d exited: %v", id, c.ProcessState)
	}()
	log.Printf("pane %d started pid %d %v", id, c.Process.Pid, argv)
	return p, nil
}

func (p *Pane) readLoop() {
	b := make([]byte, 256<<10)
	for {
		n, err := p.master.Read(b)
		if n > 0 {
			p.mu.Lock()
			p.bytes += int64(n)
			p.term.VTWrite(b[:n])
			// Broadcast under p.mu so a subscriber that joins (which takes
			// p.mu for its redraw) sees no gap and no duplicate.
			broadcast(p.id, frame('O', b[:n]), false)
			p.mu.Unlock()
		}
		if err != nil {
			p.mu.Lock()
			if p.killed { // free the terminal and its scrollback
				p.term.Close()
				p.term = nil
				log.Printf("pane %d terminal freed", p.id)
			}
			p.mu.Unlock()
			return
		}
		if linger > 0 {
			time.Sleep(linger)
		}
	}
}

func getPane(id int) *Pane {
	pmu.Lock()
	defer pmu.Unlock()
	return panes[id]
}

func (p *Pane) info() PaneInfo { // caller holds p.mu
	return PaneInfo{ID: p.id, Pid: p.cmd.Process.Pid, Argv: p.argv, Cwd: p.cwd, Cols: p.cols, Rows: p.rows,
		Bytes: p.bytes, Exited: p.exited, Status: p.status, Title: p.title, Scrollback: sb(p.term),
		Name: p.name, Tab: p.tab, Split: p.split, Ord: p.ord, CwdNow: p.cwdNow, Views: p.viewList()}
}

func (p *Pane) event() Event {
	return Event{Pane: p.id, Status: p.status, Exited: p.exited, Name: p.name, CwdNow: p.cwdNow}
}

func (p *Pane) viewList() []string {
	var v []string
	for k := range p.views {
		v = append(v, k)
	}
	return v
}

// liveCwd: the folder of the pane's foreground process (what a native split
// made from this pane should start in).
func (p *Pane) liveCwd() string {
	var pg int32
	if ioctl(p.master.Fd(), syscall.TIOCGPGRP, unsafe.Pointer(&pg)) == nil && pg > 0 {
		if d := cwdOf(int(pg)); d != "" {
			return d
		}
	}
	return cwdOf(p.cmd.Process.Pid)
}

// redraw returns the VT bytes that recreate the pane: screen, scrollback,
// cursor, modes, kitty keyboard flags, palette. Caller holds p.mu.
// The palette extra is left out: it would repaint the outer terminal's own
// theme with libghostty's default 256 colours.
func (p *Pane) redraw() ([]byte, error) {
	f, err := ghostty.NewFormatter(p.term, ghostty.WithFormatterFormat(ghostty.FormatterFormatVT),
		ghostty.WithFormatterExtras(ghostty.FormatterExtrasAll&^ghostty.FormatterExtraPalette))
	if err != nil {
		return nil, err
	}
	defer f.Close()
	return f.Format()
}

func (p *Pane) resize(cols, rows int) {
	if cols <= 0 || rows <= 0 || (cols == p.cols && rows == p.rows) {
		return
	}
	p.cols, p.rows = cols, rows
	p.term.Resize(uint16(cols), uint16(rows), 8, 16)
	setWinsize(p.master, cols, rows)
}

func serve(c net.Conn) {
	defer c.Close()
	r := bufio.NewReaderSize(c, 1<<16)
	t, b, err := readFrame(r)
	if err != nil || t != 'J' {
		return
	}
	var req Req
	if json.Unmarshal(b, &req) != nil {
		return
	}
	reply := func(rep Reply) { writeJSON(c, 'J', rep) }
	fail := func(e string) { reply(Reply{Err: e}) }
	var p *Pane
	if req.ID != 0 {
		if p = getPane(req.ID); p == nil {
			fail("no such pane")
			return
		}
	}
	switch req.Op {
	case "list":
		pmu.Lock()
		all := make([]*Pane, 0, len(panes))
		for _, q := range panes {
			all = append(all, q)
		}
		pmu.Unlock()
		var out []PaneInfo
		for _, q := range all {
			q.mu.Lock()
			out = append(out, q.info())
			q.mu.Unlock()
		}
		reply(Reply{OK: true, Panes: out})
	case "new":
		np, err := newPane(req)
		if err != nil {
			fail(err.Error())
			return
		}
		reply(Reply{OK: true, ID: np.id})
	case "layout": // set name, tab and split of a pane; Ord via B when non-zero
		p.mu.Lock()
		if req.Name != "" {
			p.name = req.Name
		}
		if req.Tab != "" {
			p.tab = req.Tab
		}
		if req.Split != "" {
			p.split = req.Split
		}
		if req.B != 0 {
			p.ord = req.B
		}
		emit(p)
		p.mu.Unlock()
		reply(Reply{OK: true})
	case "view": // A=1 add, A=0 remove a native view of the pane
		p.mu.Lock()
		if req.A == 1 {
			p.views[req.View]++
		} else if p.views[req.View]--; p.views[req.View] <= 0 {
			delete(p.views, req.View)
		}
		p.mu.Unlock()
		reply(Reply{OK: true})
	case "detach": // end attach clients: all, or those showing a view prefix
		n := 0
		smu.Lock()
		for s := range subs {
			if s.conn != nil && (req.View == "" || strings.HasPrefix(s.view, req.View)) {
				s.conn.Close()
				n++
			}
		}
		smu.Unlock()
		reply(Reply{OK: true, ID: n})
	case "kill":
		p.mu.Lock()
		p.killed = true
		p.mu.Unlock()
		syscall.Kill(-p.cmd.Process.Pid, syscall.SIGHUP)
		p.master.Close()
		pmu.Lock()
		delete(panes, p.id)
		pmu.Unlock()
		reply(Reply{OK: true})
	case "input":
		p.master.Write(req.Data)
		reply(Reply{OK: true})
	case "resize":
		p.mu.Lock()
		p.resize(req.Cols, req.Rows)
		p.mu.Unlock()
		reply(Reply{OK: true})
	case "redraw":
		p.mu.Lock()
		d, err := p.redraw()
		p.mu.Unlock()
		if err != nil {
			fail(err.Error())
			return
		}
		reply(Reply{OK: true, Data: d})
	case "key": // encode a named key with the pane's modes and type it
		p.mu.Lock()
		b, err := encodeKey(p.term, string(req.Data))
		p.mu.Unlock()
		if err != nil {
			fail(err.Error())
			return
		}
		p.master.Write(b)
		reply(Reply{OK: true, Data: b})
	case "paste": // bracketed if the program asked for it
		p.mu.Lock()
		bp, _ := p.term.Mode(ghostty.ModeBracketedPaste)
		p.mu.Unlock()
		b, err := ghostty.PasteEncode(req.Data, bp)
		if err != nil {
			fail(err.Error())
			return
		}
		p.master.Write(b)
		reply(Reply{OK: true, Data: b})
	case "modes":
		p.mu.Lock()
		txt := modeSummary(p.term)
		p.mu.Unlock()
		reply(Reply{OK: true, Text: txt})
	case "text": // plain text of the screen, for agents and harnesses
		p.mu.Lock()
		f, err := ghostty.NewFormatter(p.term, ghostty.WithFormatterFormat(ghostty.FormatterFormatPlain), ghostty.WithFormatterTrim(true))
		var txt string
		if err == nil {
			txt, _ = f.FormatString()
			f.Close()
		}
		p.mu.Unlock()
		reply(Reply{OK: err == nil, Text: txt})
	case "cells":
		p.mu.Lock()
		txt := cellDump(p.term)
		p.mu.Unlock()
		reply(Reply{OK: true, Text: txt})
	case "stats":
		var ms runtime.MemStats
		runtime.ReadMemStats(&ms)
		reply(Reply{OK: true, Text: fmt.Sprintf("pid=%d uptime=%ds panes=%d goroutines=%d heap_mb=%d sys_mb=%d",
			os.Getpid(), int(time.Since(start).Seconds()), len(panes), runtime.NumGoroutine(), ms.HeapAlloc>>20, ms.Sys>>20)})
	case "events":
		s := &sub{ch: make(chan []byte, 256)}
		smu.Lock()
		subs[s] = true
		smu.Unlock()
		reply(Reply{OK: true})
		pump(c, s)
	case "subscribe": // A=1: pass-through attach (resize to client, mute replies)
		s := &sub{ch: make(chan []byte, 4096), pane: p.id, attach: req.A == 1, view: req.View, conn: c}
		p.mu.Lock()
		if s.attach {
			p.resize(req.Cols, req.Rows)
			p.attached++
		}
		d, err := p.redraw()
		smu.Lock()
		subs[s] = true
		smu.Unlock()
		rep := Reply{OK: err == nil, Data: d, Cols: p.cols, Rows: p.rows}
		if req.View != "" {
			p.views[req.View]++
		}
		st, _ := json.Marshal(p.event())
		p.mu.Unlock()
		reply(rep)
		writeFrame(c, 'E', st)
		go func() { // client to daemon: input and resizes
			for {
				t, b, err := readFrame(r)
				if err != nil {
					break
				}
				switch t {
				case 'I':
					p.master.Write(b)
				case 'J':
					var q Req
					if json.Unmarshal(b, &q) == nil && q.Op == "resize" {
						p.mu.Lock()
						p.resize(q.Cols, q.Rows)
						p.mu.Unlock()
					}
				}
			}
			c.Close()
			smu.Lock() // end pump now, not at the next output frame
			if !s.dead {
				s.dead = true
				close(s.ch)
				delete(subs, s)
			}
			smu.Unlock()
		}()
		pump(c, s)
		p.mu.Lock()
		if s.attach {
			p.attached--
		}
		if req.View != "" {
			if p.views[req.View]--; p.views[req.View] <= 0 {
				delete(p.views, req.View)
			}
		}
		p.mu.Unlock()
	default:
		fail("unknown op")
	}
}

// pump writes a subscriber's frames to its connection until either side ends.
func pump(c net.Conn, s *sub) {
	for f := range s.ch {
		if _, err := c.Write(f); err != nil {
			break
		}
	}
	smu.Lock()
	if !s.dead {
		s.dead = true
		close(s.ch)
		delete(subs, s)
	}
	smu.Unlock()
}

// cellDump: one line per viewport row, each cell as text plus a style key,
// for comparing two terminals cell by cell.
func cellDump(t *ghostty.Terminal) string {
	rs, _ := ghostty.NewRenderState()
	defer rs.Close()
	rs.Update(t)
	ri, _ := ghostty.NewRenderStateRowIterator()
	defer ri.Close()
	rc, _ := ghostty.NewRenderStateRowCells()
	defer rc.Close()
	rs.RowIterator(ri)
	var b strings.Builder
	cx, _ := rs.CursorViewportX()
	cy, _ := rs.CursorViewportY()
	vis, _ := rs.CursorVisible()
	fmt.Fprintf(&b, "cursor %d %d %v\n", cx, cy, vis)
	for ri.Next() {
		ri.Cells(rc)
		for rc.Next() {
			g, _ := rc.Graphemes()
			st, _ := rc.Style()
			fmt.Fprintf(&b, "%s|%v%v%v%v%v%v%v\t", string(runesOf(g)), st.FgColor(), st.BgColor(),
				st.Bold(), st.Faint(), st.Italic(), st.Inverse(), st.Underline())
		}
		b.WriteByte('\n')
	}
	return b.String()
}

func runesOf(g []uint32) []rune {
	r := make([]rune, len(g))
	for i, c := range g {
		r[i] = rune(c)
	}
	return r
}

func runDaemon(logPath string) {
	if os.Getenv("AMUX_CHILD") == "" { // detach: re-exec in a new session
		lf, err := os.OpenFile(logPath, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0o644)
		if err != nil {
			log.Fatal(err)
		}
		self, _ := os.Executable()
		c := exec.Command(self, os.Args[1:]...)
		c.Env = append(os.Environ(), "AMUX_CHILD=1")
		c.Stdout, c.Stderr = lf, lf
		c.SysProcAttr = &syscall.SysProcAttr{Setsid: true}
		if err := c.Start(); err != nil {
			log.Fatal(err)
		}
		fmt.Println(c.Process.Pid)
		return
	}
	log.SetFlags(log.LstdFlags | log.Lmicroseconds)
	if v := os.Getenv("AMUX_LINGER_US"); v != "" {
		var us int
		fmt.Sscanf(v, "%d", &us)
		linger = time.Duration(us) * time.Microsecond
	}
	// Catch SIGHUP and SIGPIPE rather than ignore them: an ignored signal
	// stays ignored in every child we exec, so panes would survive a hangup.
	signal.Notify(make(chan os.Signal, 1), syscall.SIGHUP, syscall.SIGPIPE)
	sp := sockPath()
	os.Remove(sp)
	ln, err := net.Listen("unix", sp)
	if err != nil {
		log.Fatal(err)
	}
	sig := make(chan os.Signal, 1)
	signal.Notify(sig, syscall.SIGTERM, syscall.SIGINT)
	go func() {
		<-sig
		log.Printf("stopping")
		os.Remove(sp)
		os.Exit(0)
	}()
	go func() { // heartbeat
		for range time.Tick(60 * time.Second) {
			var ms runtime.MemStats
			runtime.ReadMemStats(&ms)
			var st []string
			pmu.Lock()
			for _, p := range panes {
				st = append(st, fmt.Sprintf("%d:%s", p.id, p.status.State))
			}
			pmu.Unlock()
			log.Printf("heartbeat uptime=%ds panes=%v goroutines=%d heap_mb=%d", int(time.Since(start).Seconds()), st, runtime.NumGoroutine(), ms.HeapAlloc>>20)
		}
	}()
	go func() { // follow each attached pane's folder so native splits can start there
		for range time.Tick(time.Second) {
			pmu.Lock()
			all := make([]*Pane, 0, len(panes))
			for _, p := range panes {
				all = append(all, p)
			}
			pmu.Unlock()
			for _, p := range all {
				p.mu.Lock()
				if p.attached > 0 && !p.exited {
					if d := p.liveCwd(); d != "" && d != p.cwdNow {
						p.cwdNow = d
						emit(p)
					}
				}
				p.mu.Unlock()
			}
		}
	}()
	log.Printf("daemon pid %d listening on %s", os.Getpid(), sp)
	for {
		c, err := ln.Accept()
		if err != nil {
			log.Fatal(err)
		}
		go serve(c)
	}
}

func sb(t *ghostty.Terminal) int {
	n, _ := t.ScrollbackRows()
	return int(n)
}

package main

// The core: all of the daemon's state and logic behind one in-process API,
// Core.Do(Req) Reply. The socket server and the tests both call it. One mutex
// guards everything (round 3 had one per pane plus one for the layout).
//
// Order of attention uses a counter, not timestamps.

import (
	"encoding/json"
	"fmt"
	"log"
	"os"
	"strings"
	"sync"
	"time"

	ghostty "go.mitchellh.com/libghostty"
)

// Proc is a running program in a pane. Write and Resize are ignored once
// it has ended.
type Proc interface {
	Write(b []byte)
	Resize(cols, rows int)
	Kill()
	Pid() int
}

// Spawner starts argv for pane id. The program's output must reach
// c.Feed(id, b) and its end c.Exited(id, reason).
type Spawner func(c *Core, id int, name string, argv []string, cwd string, cols, rows int) (Proc, error)

type Pane struct {
	id         int
	name       string
	argv       []string
	cwd        string
	proc       Proc
	term       *ghostty.Terminal
	cols, rows int
	title      string
	state      string // none, idle, working, blocked, done, error
	kind       string
	unseen     bool      // done or error that nobody has looked at yet
	waitSeq    int       // order in which it started needing attention
	exit       string    // "" while running; "N" or "sigN" once ended with an error
	copy       *copyMode // non-nil in copy mode
}

func (p *Pane) ended() bool { return p.exit != "" }

type Core struct {
	mu          sync.Mutex
	spawn       Spawner
	panes       map[int]*Pane
	nextID      int
	nextTab     int
	tabs        []*Tab
	curTab      int
	uiCols      int
	uiRows      int
	clients     int // attached UI clients
	subs        map[*Sub]bool
	dec         decoder
	prefix      bool
	seq         int
	statePath   string   // layout saved here after every change ("" = off)
	logf        *os.File // daily-use log of commands and state changes (nil = off)
	defaultArgv []string
	unhandled   int    // input sequences or keys that did nothing
	scrollback  uint   // per-pane scrollback budget in bytes (PH_SCROLLBACK_BYTES)
	clientBuf   int    // per-client budget of unsent stream bytes (PH_CLIENT_BUFFER)
	drops       int    // stream clients dropped for going over budget
	buffer      string // the copy buffer (copy mode y, get-buffer)
	saveFailing bool   // the last save failed (reported once on stderr)
}

func NewCore(spawn Spawner, statePath string) *Core {
	return &Core{spawn: spawn, panes: map[int]*Pane{}, nextID: 1, nextTab: 1, uiCols: 120, uiRows: 40,
		subs: map[*Sub]bool{}, statePath: statePath, defaultArgv: []string{"/bin/sh"}, scrollback: 10 << 20, clientBuf: 8 << 20}
}

// Do runs one command. Everything outside goes through here.
func (c *Core) Do(r Req) Reply {
	c.mu.Lock()
	defer c.mu.Unlock()
	rep := c.do(r)
	if r.Op != "state" && r.Op != "redraw" {
		c.save() // focus and tab changes too, not only layout changes
	}
	return rep
}

// Feed: output from a real program. Exited: a real program ended.
func (c *Core) Feed(id int, b []byte) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if p := c.panes[id]; p != nil {
		c.feed(p, b)
	}
}

// Exited: a pane's program ended by itself. A clean exit closes the pane as
// in tmux; a non-zero code or a signal keeps it in place, marked error with
// its last screen, until the owner closes it.
func (c *Core) Exited(id int, reason string) {
	c.mu.Lock()
	defer c.mu.Unlock()
	p := c.panes[id]
	if p == nil || p.ended() {
		return
	}
	if reason == "0" {
		c.exited(id)
		return
	}
	p.exit = reason
	c.logState("exit "+reason, p)
	c.setStatus(p, "error", "")
	c.save()
}

// closePane: the owner closes a pane (kill, C-a x).
func (c *Core) closePane(p *Pane) {
	p.proc.Kill()
	c.exited(p.id)
}

func (c *Core) byName(n string) *Pane {
	if n == "" {
		return c.panes[c.focus()]
	}
	for _, p := range c.panes {
		if p.name == n {
			return p
		}
	}
	return nil
}

func (c *Core) focus() int {
	if c.curTab < len(c.tabs) {
		return c.tabs[c.curTab].Active
	}
	return 0
}

func (c *Core) do(r Req) Reply {
	if r.Op != "state" && r.Op != "redraw" {
		c.logCmd(r)
	}
	var p *Pane
	if r.Pane != "" {
		if p = c.byName(r.Pane); p == nil {
			return Reply{Err: "no such pane " + r.Pane}
		}
	}
	// Ops that act on a pane fall back to the focused one, once, here.
	switch r.Op {
	case "kill", "send", "key", "redraw", "read", "move-pane", "resize-pane", "focus":
		if p == nil {
			p = c.panes[c.focus()]
		}
		if p == nil {
			return Reply{Err: "no pane"}
		}
	}
	switch r.Op {
	case "newtab", "split":
		at := p
		if at == nil {
			at = c.panes[c.focus()]
		}
		dir := byte('h')
		if string(r.Data) == "v" {
			dir = 'v'
		}
		np, err := c.open(r.Op, at, dir, r.Name, r.Argv, r.Cwd)
		if err != nil {
			return Reply{Err: err.Error()}
		}
		return Reply{OK: true, ID: np.id, Text: np.name}
	case "kill":
		if p == nil {
			return Reply{Err: "no pane"}
		}
		c.closePane(p)
	case "focus":
		if p != nil {
			c.focusPane(p.id)
		}
	case "tab": // A: 1-based index, or B: +1/-1
		c.switchTab(r.A, r.B)
	case "ui-size":
		if r.Cols > 1000 || r.Rows > 1000 {
			return Reply{Err: "window larger than 1000 x 1000"}
		}
		if r.Cols > 2 && r.Rows > 3 {
			c.uiCols, c.uiRows = r.Cols, r.Rows
			c.relayout()
		}
	case "resize-pane":
		if p != nil && len(r.Data) == 1 {
			c.resizePane(p.id, r.Data[0], r.A)
			c.relayout()
		}
	case "input": // bytes from a UI client's outer terminal: keys, paste
		c.input(r.Data)
	case "send": // raw bytes to a pane, as an agent's send-text
		if p == nil {
			p = c.panes[c.focus()]
		}
		if p != nil {
			p.proc.Write(r.Data)
		}
	case "key":
		if p == nil {
			p = c.panes[c.focus()]
		}
		b, err := encodeKey(p.term, string(r.Data))
		if err != nil {
			return Reply{Err: err.Error()}
		}
		p.proc.Write(b)
	case "move-pane":
		if p == nil {
			p = c.panes[c.focus()]
		}
		if p == nil {
			return Reply{Err: "no pane"}
		}
		dir := byte('h')
		if r.Dir == "v" {
			dir = 'v'
		}
		if err := c.movePane(p.id, r.Tab, dir); err != nil {
			return Reply{Err: err.Error()}
		}
	case "move-tab":
		if err := c.moveTab(r.Tab, r.To); err != nil {
			return Reply{Err: err.Error()}
		}
	case "attach":
		c.clients++
		c.markSeen()
	case "detach":
		c.clients = max(0, c.clients-1)
	case "next-needy":
		if id := c.nextNeedy(); id != 0 {
			c.focusPane(id)
		}
	case "redraw":
		b, err := redraw(p.term)
		return Reply{OK: err == nil, Data: b}
	case "read": // the screen as text, with the whole scrollback if asked
		if p == nil {
			p = c.panes[c.focus()]
		}
		if p == nil {
			return Reply{Err: "no pane"}
		}
		return Reply{OK: true, Text: paneText(p.term, r.Hist)}
	case "get-buffer":
		return Reply{OK: true, Text: c.buffer}
	case "state":
		b, _ := json.Marshal(c.snapshot(r.A == 1))
		return Reply{OK: true, Text: string(b)}
	default:
		return Reply{Err: "unknown op " + r.Op}
	}
	return Reply{OK: true}
}

// open starts a program in a new tab, or in a split next to pane at.
func (c *Core) open(op string, at *Pane, dir byte, name string, argv []string, cwd string) (*Pane, error) {
	if len(argv) == 0 {
		argv = c.defaultArgv
	}
	if cwd == "" && at != nil {
		cwd = at.cwd
	}
	cols, rows := c.uiCols, c.uiRows-1
	if op == "split" && at != nil {
		if ti, _ := c.tabOf(at.id); ti >= 0 {
			r := c.tabRects(c.tabs[ti])[at.id]
			cols, rows = r.W/2, r.H
		}
	}
	id := c.nextID
	c.nextID++
	if name == "" {
		name = fmt.Sprintf("p%d", id)
	}
	if c.byName(name) != nil {
		c.nextID--
		return nil, fmt.Errorf("a pane named %s exists", name)
	}
	p, err := c.startPane(id, name, argv, cwd, cols, rows)
	if err != nil {
		return nil, err
	}
	if op == "split" && at != nil {
		c.splitPane(at.id, id, dir)
	} else {
		c.addTab(id)
	}
	c.relayout()
	c.markSeen()
	return p, nil
}

func (c *Core) startPane(id int, name string, argv []string, cwd string, cols, rows int) (*Pane, error) {
	p := &Pane{id: id, name: name, argv: argv, cwd: cwd, cols: cols, rows: rows, state: "none"}
	t, err := ghostty.NewTerminal(
		ghostty.WithSize(uint16(cols), uint16(rows)),
		ghostty.WithMaxScrollbackBytes(c.scrollback),
		ghostty.WithWritePty(func(_ *ghostty.Terminal, d []byte) { // replies to the program's queries
			if p.proc != nil {
				p.proc.Write(d)
			}
		}),
		ghostty.WithProgramStatus(func(_ *ghostty.Terminal, st ghostty.ProgramStatus) {
			c.setStatus(p, stateNames[st.State], kindNames[st.Kind])
		}),
		ghostty.WithTitleChanged(func(t *ghostty.Terminal) { p.title, _ = t.Title() }),
	)
	if err != nil {
		return nil, err
	}
	p.term = t
	c.panes[id] = p
	if p.proc, err = c.spawn(c, id, name, argv, cwd, cols, rows); err != nil {
		delete(c.panes, id)
		t.Close()
		return nil, err
	}
	return p, nil
}

var stateNames = map[ghostty.ProgramStatusState]string{
	ghostty.ProgramStatusStateIdle: "idle", ghostty.ProgramStatusStateWorking: "working",
	ghostty.ProgramStatusStateDone: "done", ghostty.ProgramStatusStateBlocked: "blocked",
	ghostty.ProgramStatusStateError: "error", ghostty.ProgramStatusStateClear: "none",
}
var kindNames = map[ghostty.ProgramStatusKind]string{
	ghostty.ProgramStatusKindPermission: "permission", ghostty.ProgramStatusKindQuestion: "question",
	ghostty.ProgramStatusKindAuth: "auth",
}

func (c *Core) feed(p *Pane, b []byte) {
	p.term.VTWrite(b)
	// A shell prompt mark means the shell is in front again: whatever agent
	// ran there is gone, even if it never said so.
	if strings.Contains(string(b), "\x1b]133;A") && p.state != "none" {
		c.setStatus(p, "none", "")
	}
	c.broadcast(p.id, frame('O', b))
}

func (c *Core) exited(id int) {
	p := c.panes[id]
	if p == nil {
		return
	}
	c.logState("exit", p)
	delete(c.panes, id)
	ti, _ := c.tabOf(id)
	c.removePane(id)
	if ti >= 0 && ti < len(c.tabs) && c.tabs[ti].Active == 0 {
		c.tabs[ti].Active = leaves(c.tabs[ti].Root, nil)[0]
	}
	p.term.Close()
	c.relayout()
	c.markSeen()
}

// setStatus records what a program reported and whether it needs the owner.
func (c *Core) setStatus(p *Pane, state, kind string) {
	if state == p.state && kind == p.kind {
		return
	}
	p.state, p.kind = state, kind
	switch state {
	case "blocked":
		c.seq++
		p.waitSeq, p.unseen = c.seq, false
	case "done", "error":
		c.seq++
		p.waitSeq = c.seq
		p.unseen = !c.visible(p)
	default:
		p.unseen = false
	}
	c.logState("status", p)
	b, _ := json.Marshal(map[string]any{"pane": p.name, "state": state, "kind": kind})
	c.broadcast(-1, frame('E', b))
}

// visible: a client is attached and looking at this pane.
func (c *Core) visible(p *Pane) bool { return c.clients > 0 && c.focus() == p.id }

func (c *Core) markSeen() {
	if p := c.panes[c.focus()]; p != nil && c.visible(p) {
		p.unseen = false
	}
}

func (c *Core) focusPane(id int) {
	if ti, _ := c.tabOf(id); ti >= 0 {
		c.curTab, c.tabs[ti].Active = ti, id
		c.markSeen()
	}
}

func (c *Core) switchTab(a, b int) {
	if n := len(c.tabs); n > 0 {
		if a > 0 && a <= n {
			c.curTab = a - 1
		} else if b != 0 {
			c.curTab = ((c.curTab+b)%n + n) % n
		}
		c.markSeen()
	}
}

// nextNeedy: the pane that has waited longest for the owner, blocked before done.
func (c *Core) nextNeedy() int {
	var best *Pane
	rank := func(p *Pane) int {
		if p.state == "blocked" {
			return 2
		}
		if p.unseen {
			return 1
		}
		return 0
	}
	for _, p := range c.panes {
		if rank(p) == 0 || p.id == c.focus() {
			continue
		}
		if best == nil || rank(p) > rank(best) || (rank(p) == rank(best) && p.waitSeq < best.waitSeq) {
			best = p
		}
	}
	if best == nil {
		return 0
	}
	return best.id
}

// relayout resizes every pane to its rectangle and saves the layout.
func (c *Core) relayout() {
	for _, t := range c.tabs {
		for id, r := range c.tabRects(t) {
			if p := c.panes[id]; p != nil && (p.cols != r.W || p.rows != r.H) {
				p.cols, p.rows = r.W, r.H
				p.term.Resize(uint16(r.W), uint16(r.H), 8, 16)
				p.proc.Resize(r.W, r.H)
			}
		}
	}
	c.save()
}

// input handles bytes from the client's outer terminal: the prefix key and
// its bindings act here; everything else is re-encoded for the focused pane.
func (c *Core) input(b []byte) {
	for _, e := range c.dec.feed(b) {
		p := c.panes[c.focus()]
		switch {
		case c.prefix:
			c.prefix = false
			c.binding(e)
		case isKey(e, 'a', ghostty.ModCtrl):
			c.prefix = true
		case p == nil:
			c.unhandled++
		case p.copy != nil: // copy mode takes every key; nothing reaches the program
			if e.kind == evKey {
				c.copyKey(p, e)
			} else {
				c.unhandled++
			}
		case e.kind == evKey:
			p.proc.Write(encodeFor(p.term, e))
		case e.kind == evPaste:
			bp, _ := p.term.Mode(ghostty.ModeBracketedPaste)
			out, _ := ghostty.PasteEncode(e.paste, bp)
			p.proc.Write(out)
		default:
			c.unhandled++
		}
	}
}

func isKey(e inEv, cp rune, mods ghostty.Mods) bool {
	return e.kind == evKey && e.cp == cp && e.mods == mods
}

// binding: the key after the prefix (C-a).
func (c *Core) binding(e inEv) {
	f := c.panes[c.focus()]
	c.logKey(e)
	switch {
	case isKey(e, 's', 0):
		c.open("split", f, 'h', "", nil, "")
	case isKey(e, 'i', 0):
		c.open("split", f, 'v', "", nil, "")
	case isKey(e, 'c', 0):
		c.open("newtab", f, 0, "", nil, "")
	case isKey(e, 'x', 0) && f != nil:
		c.closePane(f)
	case e.kind == evKey && e.text == "!" && f != nil: // break the pane out into a new tab
		c.movePane(f.id, 0, 'h')
	case isKey(e, '[', 0) && f != nil:
		c.enterCopy(f)
	case e.kind == evKey && e.text == "N":
		if id := c.nextNeedy(); id != 0 {
			c.focusPane(id)
		}
	case isKey(e, 'n', 0):
		c.switchTab(0, 1)
	case isKey(e, 'p', 0):
		c.switchTab(0, -1)
	case isKey(e, 'a', ghostty.ModCtrl) && f != nil: // next pane in the tab
		ids := leaves(c.tabs[c.curTab].Root, nil)
		for i, id := range ids {
			if id == f.id {
				c.focusPane(ids[(i+1)%len(ids)])
				break
			}
		}
	case e.kind == evKey && e.mods == 0 && e.cp >= '1' && e.cp <= '9':
		c.switchTab(int(e.cp-'0'), 0)
	default:
		c.unhandled++
	}
}

// ---- state out: one snapshot that every runner reads ----

type SPane struct {
	Name   string   `json:"name"`
	X      int      `json:"x"`
	Y      int      `json:"y"`
	W      int      `json:"w"`
	H      int      `json:"h"`
	TermW  int      `json:"term_w"`
	TermH  int      `json:"term_h"`
	Title  string   `json:"title,omitempty"`
	State  string   `json:"state"`
	Kind   string   `json:"kind,omitempty"`
	Unseen bool     `json:"unseen,omitempty"`
	Text   string   `json:"text"`
	Cursor string   `json:"cursor"`
	Redraw string   `json:"redraw,omitempty"`
	Argv   []string `json:"argv"`
	Pid    int      `json:"pid"`
	Exit   string   `json:"exit"`
	Mode   string   `json:"mode"`
}

type STab struct {
	Active bool    `json:"active"`
	Mark   string  `json:"mark"`
	Panes  []SPane `json:"panes"`
}

type Snap struct {
	Cols      int    `json:"cols"`
	Rows      int    `json:"rows"`
	Focus     string `json:"focus"`
	Clients   int    `json:"clients"`
	Subs      int    `json:"subs"`
	Drops     int    `json:"drops"`
	Unhandled int    `json:"unhandled"`
	Tabs      []STab `json:"tabs"`
}

func (c *Core) snapshot(checkRedraw bool) Snap {
	s := Snap{Cols: c.uiCols, Rows: c.uiRows, Clients: c.clients, Subs: len(c.subs), Drops: c.drops, Unhandled: c.unhandled}
	for i, t := range c.tabs {
		st := STab{Active: i == c.curTab}
		rs := c.tabRects(t)
		for _, id := range leaves(t.Root, nil) {
			p := c.panes[id]
			if p == nil {
				continue
			}
			r := rs[id]
			sp := SPane{Name: p.name, X: r.X, Y: r.Y, W: r.W, H: r.H, TermW: p.cols, TermH: p.rows, Title: p.title,
				State: p.state, Kind: p.kind, Unseen: p.unseen, Argv: p.argv, Exit: p.exit}
			if p.copy != nil {
				sp.Mode = "copy"
			}
			if !p.ended() {
				sp.Pid = p.proc.Pid()
			}
			sp.Text, sp.Cursor = paneText(p.term, false), cursorOf(p.term)
			if checkRedraw {
				sp.Redraw = redrawCheck(p.term, p.cols, p.rows)
			}
			if i == c.curTab && id == t.Active {
				s.Focus = p.name
			}
			st.Mark = worse(st.Mark, mark(p))
			st.Panes = append(st.Panes, sp)
		}
		s.Tabs = append(s.Tabs, st)
	}
	return s
}

func mark(p *Pane) string {
	switch {
	case p.state == "blocked":
		return "blocked"
	case p.unseen:
		return p.state // done or error
	case p.state == "working":
		return "working"
	}
	return ""
}

func worse(a, b string) string {
	rank := map[string]int{"": 0, "working": 1, "done": 2, "error": 3, "blocked": 4}
	if rank[b] > rank[a] {
		return b
	}
	return a
}

// paneText: the visible screen as plain text, or with history the whole
// scrollback and the screen, oldest first. Trailing spaces and empty lines
// trimmed. The formatter alone covers the scrollback too, so the visible
// screen is a selection over the active area.
func paneText(t *ghostty.Terminal, history bool) string {
	opts := []ghostty.FormatterOption{ghostty.WithFormatterFormat(ghostty.FormatterFormatPlain), ghostty.WithFormatterTrim(true)}
	if !history {
		cols, _ := t.Cols()
		rows, _ := t.Rows()
		a, err1 := t.GridRef(ghostty.Point{Tag: ghostty.PointTagActive})
		z, err2 := t.GridRef(ghostty.Point{Tag: ghostty.PointTagActive, X: cols - 1, Y: uint32(rows) - 1})
		if err1 != nil || err2 != nil {
			return ""
		}
		opts = append(opts, ghostty.WithFormatterSelection(&ghostty.Selection{Start: *a, End: *z}))
	}
	f, err := ghostty.NewFormatter(t, opts...)
	if err != nil {
		return ""
	}
	defer f.Close()
	txt, _ := f.FormatString()
	return txt
}

func cursorOf(t *ghostty.Terminal) string {
	rs, _ := ghostty.NewRenderState()
	defer rs.Close()
	rs.Update(t)
	x, _ := rs.CursorViewportX()
	y, _ := rs.CursorViewportY()
	return fmt.Sprintf("%d,%d", x, y)
}

// redraw: the bytes that recreate the pane on a fresh terminal (reattach).
func redraw(t *ghostty.Terminal) ([]byte, error) {
	f, err := ghostty.NewFormatter(t, ghostty.WithFormatterFormat(ghostty.FormatterFormatVT),
		ghostty.WithFormatterExtras(ghostty.FormatterExtrasAll&^ghostty.FormatterExtraPalette))
	if err != nil {
		return nil, err
	}
	defer f.Close()
	return f.Format()
}

// redrawCheck replays the redraw into a fresh terminal, as a reattaching
// client would, and compares cell by cell with the pane.
func redrawCheck(t *ghostty.Terminal, cols, rows int) string {
	b, err := redraw(t)
	if err != nil {
		return "error: " + err.Error()
	}
	n, _ := ghostty.NewTerminal(ghostty.WithSize(uint16(cols), uint16(rows)))
	defer n.Close()
	n.VTWrite(b)
	a, z := cellDump(t), cellDump(n)
	if a == z {
		return "same"
	}
	al, zl := strings.Split(a, "\n"), strings.Split(z, "\n")
	for i := range al {
		if i >= len(zl) || al[i] != zl[i] {
			return fmt.Sprintf("differs at line %d: pane %.60q client %.60q", i, al[i], zl[min(i, len(zl)-1)])
		}
	}
	return "differs"
}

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
			r := make([]rune, len(g))
			for i, x := range g {
				r[i] = rune(x)
			}
			fmt.Fprintf(&b, "%s|%v%v%v%v\t", string(r), st.FgColor(), st.BgColor(), st.Bold(), st.Inverse())
		}
		b.WriteByte('\n')
	}
	return b.String()
}

// ---- save and restore ----

type saved struct {
	Tabs    []*Tab            `json:"tabs"`
	Cur     int               `json:"cur"`
	NextID  int               `json:"next_id"`
	NextTab int               `json:"next_tab"`
	Panes   map[int]savedPane `json:"panes"`
}

type savedPane struct {
	Name string   `json:"name"`
	Argv []string `json:"argv"`
	Cwd  string   `json:"cwd"`
	Pid  int      `json:"pid,omitempty"` // to end it if the daemon died and left it running
}

func (c *Core) save() {
	if c.statePath == "" {
		return
	}
	s := saved{Tabs: c.tabs, Cur: c.curTab, NextID: c.nextID, NextTab: c.nextTab, Panes: map[int]savedPane{}}
	for id, p := range c.panes {
		sp := savedPane{Name: p.name, Argv: p.argv, Cwd: p.cwd}
		if !p.ended() {
			sp.Pid = p.proc.Pid()
		}
		s.Panes[id] = sp
	}
	b, _ := json.Marshal(s)
	err := os.WriteFile(c.statePath+".tmp", b, 0o600)
	if err == nil {
		err = os.Rename(c.statePath+".tmp", c.statePath)
	}
	// Say so on stderr when saving starts failing and when it works again,
	// not on every request.
	if (err != nil) != c.saveFailing {
		c.saveFailing = err != nil
		if err != nil {
			log.Printf("cannot save the layout to %s: %v (layout changes are not being saved)", c.statePath, err)
		} else {
			log.Printf("saving the layout to %s works again", c.statePath)
		}
	}
}

// Shutdown ends every pane's program (SIGTERM to the daemon): hangup, and
// SIGKILL for whatever is still there after a second.
func (c *Core) Shutdown() {
	c.mu.Lock()
	var procs []Proc
	for _, p := range c.panes {
		procs = append(procs, p.proc)
	}
	c.mu.Unlock()
	for _, p := range procs {
		p.Kill()
	}
	deadline := time.Now().Add(1500 * time.Millisecond)
	for _, p := range procs {
		if pp, ok := p.(*ptyProc); ok {
			select {
			case <-pp.done:
			case <-time.After(time.Until(deadline)):
			}
		}
	}
}

// Restore rebuilds the layout from the saved file and starts every program
// again, resuming agents by their session id. A damaged file never crashes
// the daemon: broken trees are dropped, and a pane whose program cannot be
// started is left out with its sibling taking the space.
func (c *Core) Restore() error {
	c.mu.Lock()
	defer c.mu.Unlock()
	b, err := os.ReadFile(c.statePath)
	if err != nil {
		return err
	}
	var s saved
	if err := json.Unmarshal(b, &s); err != nil {
		return err
	}
	for _, sp := range s.Panes { // programs the dead daemon left running
		killStale(sp.Pid, resumeArgv(sp.Argv))
		killStale(sp.Pid, sp.Argv)
	}
	c.nextID, c.nextTab = max(1, s.NextID), max(1, s.NextTab)
	var missing []int
	for _, t := range s.Tabs {
		if t == nil || !validTree(t.Root) {
			continue
		}
		relink(t.Root, nil)
		c.tabs = append(c.tabs, t)
		for _, id := range leaves(t.Root, nil) {
			c.nextID = max(c.nextID, id+1)
			sp, ok := s.Panes[id]
			if !ok || len(sp.Argv) == 0 || c.panes[id] != nil {
				missing = append(missing, id)
				continue
			}
			if _, err := c.startPane(id, sp.Name, resumeArgv(sp.Argv), sp.Cwd, 80, 24); err != nil {
				log.Printf("restore pane %s: %v", sp.Name, err)
				missing = append(missing, id)
				continue
			}
			c.panes[id].argv = sp.Argv
		}
	}
	for _, id := range missing {
		c.removePane(id)
	}
	for _, t := range c.tabs {
		if c.panes[t.Active] == nil || findLeaf(t.Root, t.Active) == nil {
			t.Active = leaves(t.Root, nil)[0]
		}
	}
	c.curTab = max(0, min(s.Cur, len(c.tabs)-1))
	c.relayout()
	return nil
}

// validTree: every node is a leaf or has two valid children.
func validTree(n *Node) bool {
	if n == nil {
		return false
	}
	if n.A == nil && n.B == nil {
		return true
	}
	if n.Ratio <= 0 || n.Ratio >= 1 {
		n.Ratio = 0.5
	}
	return validTree(n.A) && validTree(n.B)
}

// resumeArgv: an agent started with --session-id X comes back with --resume X.
func resumeArgv(argv []string) []string {
	out := append([]string(nil), argv...)
	for i := range out {
		if out[i] == "--session-id" {
			out[i] = "--resume"
		}
	}
	return out
}

// ---- daily-use log: commands and state, never pane output or typed text ----

func (c *Core) logLine(v map[string]any) {
	if c.logf == nil {
		return
	}
	v["t"] = time.Now().Format(time.RFC3339Nano)
	b, _ := json.Marshal(v)
	c.logf.Write(append(b, '\n'))
}

func (c *Core) logCmd(r Req) {
	if r.Op == "input" || r.Op == "send" || r.Op == "paste" {
		c.logLine(map[string]any{"cmd": r.Op, "pane": r.Pane, "bytes": len(r.Data)}) // text is redacted
		return
	}
	c.logLine(map[string]any{"cmd": r.Op, "req": r})
}

func (c *Core) logKey(e inEv) {
	c.logLine(map[string]any{"cmd": "binding", "key": string(e.cp), "text": e.text})
}

func (c *Core) logState(what string, p *Pane) {
	c.logLine(map[string]any{"ev": what, "pane": p.name, "state": p.state, "kind": p.kind, "argv": p.argv})
}

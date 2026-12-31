package main

// The UI client: tabs and splits drawn by us, inside the owner's terminal.
// Layout comes from the daemon (events stream, 'L' frames). Each visible pane
// is mirrored in a local libghostty-vt terminal fed from its own subscribe
// stream, and drawn from that terminal's render state. Input is decoded and
// re-encoded per pane (input.go). Every tab is composed, even a single pane:
// see tui-client.md for why.

import (
	"bufio"
	"encoding/json"
	"fmt"
	"net"
	"os"
	"os/signal"
	"strings"
	"sync"
	"syscall"
	"time"
	"unicode/utf8"

	ghostty "go.mitchellh.com/libghostty"
)

type upane struct {
	id       int
	c        net.Conn
	term     *ghostty.Terminal
	rs       *ghostty.RenderState
	r        Rect
	scrolled bool
	full     bool
	syncAt   time.Time
}

type ui struct {
	mu         sync.Mutex
	panes      map[int]*upane
	L          Layout
	out        *bufio.Writer
	dirty      chan struct{}
	quit       chan struct{}
	full       bool
	prefix     bool
	repeatTo   time.Time // prefix stays armed for repeated resize keys
	tabHits    [][3]int  // x0, x1, tab index
	pressed    bool
	dragPane   int
	curStyle   int
	dec        decoder
	lastChrome string
}

// Looks: status bar colour235, active tab white on colour234, accent
// colour39, and a smiley on the pane border.
const (
	cBar    = "\x1b[0;38;5;250;48;5;235m"
	cTabOn  = "\x1b[0;1;38;5;234;48;5;255m"
	cAccent = "\x1b[0;1;38;5;39;48;5;235m"
	cBorder = "\x1b[0;38;5;240m"
	cActive = "\x1b[0;1;38;5;39m"
	smiley  = "(•ᴗ•)"
)

// Status as a shape and a colour, never colour alone; unknown is not idle.
var glyphs = map[string]string{
	"working": "\x1b[38;5;220m◐", "blocked": "\x1b[38;5;203m●", "done": "\x1b[38;5;114m✓",
	"idle": "\x1b[38;5;245m○", "error": "\x1b[38;5;196m✗", "unknown": "\x1b[38;5;240m·",
}

func glyph(st string) string {
	if g, ok := glyphs[st]; ok {
		return g
	}
	return glyphs["unknown"]
}

func runUI() {
	u := &ui{panes: map[int]*upane{}, dirty: make(chan struct{}, 1), quit: make(chan struct{}), full: true, curStyle: -1}
	u.out = bufio.NewWriterSize(os.Stdout, 1<<16)
	restore := makeRaw(os.Stdin.Fd())
	// Ask the outer terminal what it supports. The answers come back as input
	// and the decoder swallows them (they must never reach a pane).
	os.Stdout.WriteString("\x1b[?1049h\x1b[?25l\x1b[?u\x1b[c")
	chunks := make(chan []byte, 64)
	go func() {
		for {
			b := make([]byte, 64<<10)
			n, err := os.Stdin.Read(b)
			if err != nil {
				close(chunks)
				return
			}
			chunks <- b[:n]
		}
	}()
	var early []inEv
	deadline := time.After(500 * time.Millisecond)
wait:
	for !u.dec.gotDA {
		select {
		case b := <-chunks:
			early = append(early, u.dec.feed(b)...)
		case <-deadline:
			break wait
		}
	}
	keyMode := "\x1b[>4;2m" // modifyOtherKeys 2: the fallback when kitty is missing
	if u.dec.kitty {
		keyMode = "\x1b[>1u" // kitty: disambiguate (shift-enter, ctrl-i vs tab, esc vs alt)
	}
	if os.Getenv("AMUX_LEGACY_KEYS") != "" {
		keyMode = "" // to try the plain-terminal fallback
	}
	os.Stdout.WriteString(keyMode + "\x1b[?2004h\x1b[?1003h\x1b[?1006h\x1b[?1004h")
	cleanup := func() {
		os.Stdout.WriteString("\x1b[<u\x1b[>4;0m\x1b[?2004l\x1b[?1003l\x1b[?1006l\x1b[?1004l\x1b[0 q\x1b[0m\x1b[?25h\x1b[?1049l")
		restore()
	}

	cols, rows := termSize(os.Stdin.Fd())
	rep, c, r, err := call(Req{Op: "events"})
	if err != nil || !rep.OK {
		cleanup()
		die("amux: %v %s", err, rep.Err)
	}
	u.apply(u.req(Req{Op: "ui-size", Cols: cols, Rows: rows}))
	go func() { // layout and status from the daemon
		for {
			t, b, err := readFrame(r)
			if err != nil {
				close(u.quit)
				return
			}
			switch t {
			case 'L':
				u.apply(string(b))
			case 'E':
				var e Event
				if json.Unmarshal(b, &e) == nil {
					u.mu.Lock()
					st := e.Status.State
					if st == "none" {
						st = "unknown"
					}
					for i := range u.L.Tabs {
						for j := range u.L.Tabs[i].Panes {
							if p := &u.L.Tabs[i].Panes[j]; p.ID == e.Pane {
								p.State, p.Kind, p.Msg = st, e.Status.Kind, e.Status.Msg
							}
						}
					}
					u.mu.Unlock()
					u.poke()
				}
			}
		}
	}()
	defer c.Close()
	winch := make(chan os.Signal, 1)
	signal.Notify(winch, syscall.SIGWINCH)
	for _, e := range early {
		u.handle(e)
	}
	ticker := time.NewTicker(time.Second) // keeps the clock and sync timeouts honest; cheap
	defer ticker.Stop()
	var flush <-chan time.Time
	for {
		select {
		case <-u.quit:
			cleanup()
			fmt.Fprintln(os.Stderr, "[detached]")
			return
		case b, ok := <-chunks:
			if !ok {
				cleanup()
				return
			}
			for _, e := range u.dec.feed(b) {
				u.handle(e)
			}
			flush = nil
			if len(u.dec.buf) > 0 {
				flush = time.After(25 * time.Millisecond)
			}
		case <-flush:
			for _, e := range u.dec.flush() {
				u.handle(e)
			}
			flush = nil
		case <-winch:
			cols, rows := termSize(os.Stdin.Fd())
			u.apply(u.req(Req{Op: "ui-size", Cols: cols, Rows: rows}))
		case <-ticker.C:
			u.poke()
		case <-u.dirty:
			u.draw()
		}
	}
}

func (u *ui) poke() {
	select {
	case u.dirty <- struct{}{}:
	default:
	}
}

// req sends one request and returns the layout JSON it replies with.
func (u *ui) req(q Req) string {
	rep, c, _, err := call(q)
	if err != nil {
		return ""
	}
	c.Close()
	return rep.Text
}

// apply takes a new layout, subscribes to new panes, drops gone ones.
func (u *ui) apply(js string) {
	var L Layout
	if js == "" || json.Unmarshal([]byte(js), &L) != nil {
		return
	}
	u.mu.Lock()
	defer u.mu.Unlock()
	u.L, u.full = L, true
	seen := map[int]bool{}
	for _, t := range L.Tabs {
		for _, lp := range t.Panes {
			seen[lp.ID] = true
			p := u.panes[lp.ID]
			if p == nil {
				p = u.subscribe(lp.ID)
				if p == nil {
					continue
				}
				u.panes[lp.ID] = p
			}
			if p.r.W != lp.W || p.r.H != lp.H {
				p.term.Resize(uint16(lp.W), uint16(lp.H), 8, 16)
			}
			p.r, p.full = Rect{lp.X, lp.Y, lp.W, lp.H}, true
		}
	}
	for id, p := range u.panes {
		if !seen[id] {
			p.c.Close()
			p.rs.Close()
			p.term.Close()
			delete(u.panes, id)
		}
	}
	if len(L.Tabs) == 0 {
		select {
		case <-u.quit:
		default:
			close(u.quit)
		}
	}
	u.poke()
}

// subscribe mirrors one pane: the daemon's redraw, then its live output.
// The daemon answers the pane's queries (we are not a pass-through client).
func (u *ui) subscribe(id int) *upane {
	rep, c, r, err := call(Req{Op: "subscribe", ID: id})
	if err != nil || !rep.OK {
		return nil
	}
	p := &upane{id: id, c: c}
	p.term, _ = ghostty.NewTerminal(ghostty.WithSize(uint16(rep.Cols), uint16(rep.Rows)), ghostty.WithMaxScrollbackLines(10000))
	p.term.VTWrite(rep.Data)
	p.rs, _ = ghostty.NewRenderState()
	go func() {
		for {
			t, d, err := readFrame(r)
			if err != nil {
				return
			}
			if t == 'O' {
				u.mu.Lock()
				if u.panes[id] == p {
					p.term.VTWrite(d)
				}
				u.mu.Unlock()
				u.poke()
			}
		}
	}()
	return p
}

func (u *ui) tab() *LTab {
	for i := range u.L.Tabs {
		if u.L.Tabs[i].Active {
			return &u.L.Tabs[i]
		}
	}
	return nil
}

func (u *ui) lpane(id int) *LPane {
	for i := range u.L.Tabs {
		for j := range u.L.Tabs[i].Panes {
			if u.L.Tabs[i].Panes[j].ID == id {
				return &u.L.Tabs[i].Panes[j]
			}
		}
	}
	return nil
}

func (u *ui) send(id int, b []byte) {
	if p := u.panes[id]; p != nil && len(b) > 0 {
		writeFrame(p.c, 'I', b)
	}
}

func (u *ui) mode(id int, m ghostty.Mode) bool {
	if p := u.panes[id]; p != nil {
		v, _ := p.term.Mode(m)
		return v
	}
	return false
}

// focusPane moves focus, telling both programs if they asked for focus events.
func (u *ui) focusPane(id int) {
	u.mu.Lock()
	old := u.L.Focus
	if old != id {
		if u.mode(old, ghostty.ModeFocusEvent) {
			b, _ := ghostty.FocusEncode(ghostty.FocusLost)
			u.send(old, b)
		}
		if u.mode(id, ghostty.ModeFocusEvent) {
			b, _ := ghostty.FocusEncode(ghostty.FocusGained)
			u.send(id, b)
		}
	}
	u.mu.Unlock()
	u.apply(u.req(Req{Op: "focus", ID: id}))
}

func isKey(e inEv, cp rune, mods ghostty.Mods) bool {
	return e.kind == evKey && e.cp == cp && e.mods&^ghostty.ModShift == mods&^ghostty.ModShift &&
		(e.mods&ghostty.ModShift == mods&ghostty.ModShift || cp == 0)
}

func (u *ui) handle(e inEv) {
	switch e.kind {
	case evKey:
		u.key(e)
	case evPaste:
		u.mu.Lock()
		f := u.L.Focus
		b, _ := ghostty.PasteEncode(e.paste, u.mode(f, ghostty.ModeBracketedPaste))
		u.send(f, b)
		u.mu.Unlock()
	case evFocus:
		u.mu.Lock()
		if f := u.L.Focus; u.mode(f, ghostty.ModeFocusEvent) {
			ev := ghostty.FocusLost
			if e.in {
				ev = ghostty.FocusGained
			}
			b, _ := ghostty.FocusEncode(ev)
			u.send(f, b)
		}
		u.mu.Unlock()
	case evMouse:
		u.mouse(e)
	}
}

func (u *ui) key(e inEv) {
	ctrl := ghostty.ModCtrl
	if u.prefix || time.Now().Before(u.repeatTo) {
		armed := u.prefix
		u.prefix = false
		if u.prefixKey(e, armed) {
			u.poke()
			return
		}
		if !armed { // a repeat window passed to a normal key
			u.repeatTo = time.Time{}
		} else {
			u.poke()
			return
		}
	}
	switch {
	case isKey(e, 'a', ctrl):
		u.prefix = true
		u.poke()
		return
	case isKey(e, '\\', ctrl):
		close(u.quit)
		return
	case e.kind == evKey && e.mods == ghostty.ModAlt && e.cp >= '1' && e.cp <= '9':
		u.apply(u.req(Req{Op: "tab", A: int(e.cp - '0')}))
		return
	case e.key == ghostty.KeyPageUp && e.mods == ctrl:
		u.apply(u.req(Req{Op: "tab", B: -1}))
		return
	case e.key == ghostty.KeyPageDown && e.mods == ctrl:
		u.apply(u.req(Req{Op: "tab", B: 1}))
		return
	case e.mods == ctrl && (e.cp == 'h' || e.cp == 'j' || e.cp == 'k' || e.cp == 'l'):
		if id := u.neighbour(byte(e.cp)); id != 0 {
			u.focusPane(id)
		}
		return
	}
	u.mu.Lock()
	f := u.L.Focus
	if p := u.panes[f]; p != nil {
		if p.scrolled { // any key leaves local scrollback
			p.term.ScrollViewportBottom()
			p.scrolled, p.full = false, true
		}
		u.send(f, encodeFor(p.term, e))
	}
	u.mu.Unlock()
	u.poke()
}

// prefixKey: the key after C-a. armed is false inside a resize repeat window.
func (u *ui) prefixKey(e inEv, armed bool) bool {
	u.mu.Lock()
	f := u.L.Focus
	u.mu.Unlock()
	resize := map[rune]byte{'h': 'L', 'j': 'D', 'k': 'U', 'l': 'R'}
	arrows := map[ghostty.Key]byte{ghostty.KeyArrowLeft: 'L', ghostty.KeyArrowDown: 'D', ghostty.KeyArrowUp: 'U', ghostty.KeyArrowRight: 'R'}
	d, isArrow := arrows[e.key]
	if !isArrow && e.mods == 0 {
		d, isArrow = resize[e.cp]
	}
	if isArrow && e.mods == 0 {
		u.apply(u.req(Req{Op: "resize-pane", ID: f, Data: []byte{d}, A: 5}))
		u.repeatTo = time.Now().Add(600 * time.Millisecond)
		return true
	}
	if !armed {
		return false
	}
	switch {
	case isKey(e, 's', 0):
		u.req(Req{Op: "split", ID: f, Data: []byte("h")})
	case isKey(e, 'i', 0):
		u.req(Req{Op: "split", ID: f, Data: []byte("v")})
	case isKey(e, 'c', 0):
		u.req(Req{Op: "newtab", ID: f})
	case isKey(e, 'x', 0):
		u.req(Req{Op: "kill", ID: f})
	case isKey(e, 'd', 0):
		close(u.quit)
	case e.kind == evKey && e.text == "N":
		if id := u.nextNeedy(); id != 0 {
			u.focusPane(id)
		}
	case isKey(e, 'a', ghostty.ModCtrl): // C-a C-a: next pane in the tab
		u.mu.Lock()
		var ids []int
		if t := u.tab(); t != nil {
			for _, p := range t.Panes {
				ids = append(ids, p.ID)
			}
		}
		u.mu.Unlock()
		for i, id := range ids {
			if id == f {
				u.focusPane(ids[(i+1)%len(ids)])
				break
			}
		}
	case e.kind == evKey && e.mods == 0 && e.cp >= '1' && e.cp <= '9':
		u.apply(u.req(Req{Op: "tab", A: int(e.cp - '0')}))
	}
	return true
}

// nextNeedy: the next pane after the focused one that is blocked, else done.
func (u *ui) nextNeedy() int {
	u.mu.Lock()
	defer u.mu.Unlock()
	var all []LPane
	for _, t := range u.L.Tabs {
		all = append(all, t.Panes...)
	}
	start := 0
	for i, p := range all {
		if p.ID == u.L.Focus {
			start = i
		}
	}
	for _, want := range []string{"blocked", "done"} {
		for k := 1; k <= len(all); k++ {
			if p := all[(start+k)%len(all)]; p.State == want && p.ID != u.L.Focus {
				return p.ID
			}
		}
	}
	return 0
}

// neighbour: the pane next to the focused one in direction h/j/k/l.
func (u *ui) neighbour(d byte) int {
	u.mu.Lock()
	defer u.mu.Unlock()
	t := u.tab()
	f := u.lpane(u.L.Focus)
	if t == nil || f == nil {
		return 0
	}
	best, bestD := 0, 1<<30
	for _, p := range t.Panes {
		if p.ID == f.ID {
			continue
		}
		var dist int
		ov := false
		switch d {
		case 'h', 'l':
			ov = p.Y < f.Y+f.H+1 && f.Y < p.Y+p.H+1
			if d == 'l' {
				dist = p.X - (f.X + f.W)
			} else {
				dist = f.X - (p.X + p.W)
			}
		default:
			ov = p.X < f.X+f.W && f.X < p.X+p.W
			if d == 'j' {
				dist = p.Y - (f.Y + f.H)
			} else {
				dist = f.Y - (p.Y + p.H)
			}
		}
		if ov && dist >= 0 && dist < bestD {
			best, bestD = p.ID, dist
		}
	}
	return best
}

func (u *ui) mouse(e inEv) {
	u.mu.Lock()
	if e.my == 0 { // tab bar
		hit := -1
		for _, h := range u.tabHits {
			if e.mx >= h[0] && e.mx < h[1] {
				hit = h[2]
			}
		}
		u.mu.Unlock()
		if hit >= 0 && e.mb&(32|64) == 0 && !e.release {
			u.apply(u.req(Req{Op: "tab", A: hit + 1}))
		}
		return
	}
	target := 0
	if t := u.tab(); t != nil {
		for _, p := range t.Panes {
			if e.mx >= p.X && e.mx < p.X+p.W && e.my >= p.Y && e.my < p.Y+p.H {
				target = p.ID
			}
		}
	}
	wheel := e.mb&64 != 0
	press := !wheel && e.mb&32 == 0 && !e.release
	if u.pressed && !wheel { // a drag stays with the pane it started in
		target = u.dragPane
	}
	if press {
		u.pressed, u.dragPane = true, target
	}
	if e.release {
		u.pressed = false
	}
	p := u.panes[target]
	lp := u.lpane(target)
	focus := u.L.Focus
	u.mu.Unlock()
	if p == nil || lp == nil {
		return
	}
	if press && target != focus {
		u.focusPane(target)
	}
	u.mu.Lock()
	defer u.mu.Unlock()
	tracking, _ := p.term.MouseTracking()
	switch {
	case tracking:
		u.send(target, encodeMouse(p.term, e, e.mx-lp.X, e.my-lp.Y, lp.W, lp.H, u.pressed))
	case wheel && u.mode(target, ghostty.ModeAltScreen) || wheel && u.mode(target, ghostty.ModeAltScreenSaveCursorClearEnter):
		k := keyFromCP(0, 0)
		k.key = ghostty.KeyArrowUp
		if e.mb&1 != 0 {
			k.key = ghostty.KeyArrowDown
		}
		b := encodeFor(p.term, k)
		u.send(target, []byte(strings.Repeat(string(b), 3)))
	case wheel: // our own scrollback view of a shell pane
		if e.mb&1 != 0 {
			p.term.ScrollViewportDelta(3)
		} else {
			p.term.ScrollViewportDelta(-3)
		}
		sb, _ := p.term.Scrollbar()
		p.scrolled = sb.Offset+sb.Len < sb.Total
		p.full = true
		u.poke()
	}
}

// ---- drawing ----

func (u *ui) draw() {
	u.mu.Lock()
	defer u.mu.Unlock()
	out := u.out
	out.WriteString("\x1b[?2026h\x1b[?25l")
	if u.full {
		out.WriteString("\x1b[0m\x1b[2J")
	}
	// Chrome (tab bar, borders) is drawn into its own buffer and only sent
	// when it changed, so a keystroke costs one pane row, not the whole frame.
	pane := u.out
	var chrome strings.Builder
	u.out = bufio.NewWriter(&chrome)
	u.drawBar()
	t := u.tab()
	if t != nil {
		for _, lp := range t.Panes {
			if lp.Border {
				u.drawBorder(lp, t.Panes)
			}
		}
	}
	u.out.Flush()
	u.out = pane
	if t != nil {
		for _, lp := range t.Panes {
			if p := u.panes[lp.ID]; p != nil {
				if u.full {
					p.full = true
				}
				u.drawPane(p)
			}
		}
	}
	if c := chrome.String(); u.full || c != u.lastChrome {
		out.WriteString(c)
		u.lastChrome = c
	}
	u.full = false
	if p := u.panes[u.L.Focus]; p != nil && !p.scrolled {
		cx, _ := p.rs.CursorViewportX()
		cy, _ := p.rs.CursorViewportY()
		vis, _ := p.rs.CursorVisible()
		has, _ := p.rs.CursorViewportHasValue()
		st, _ := p.rs.CursorVisualStyle()
		blink, _ := p.rs.CursorBlinking()
		n := map[ghostty.CursorStyle]int{ghostty.CursorStyleBlock: 2, ghostty.CursorStyleUnderline: 4, ghostty.CursorStyleBar: 6, ghostty.CursorStyleBlockHollow: 2}[st]
		if blink {
			n--
		}
		if n != u.curStyle {
			fmt.Fprintf(out, "\x1b[%d q", n)
			u.curStyle = n
		}
		fmt.Fprintf(out, "\x1b[0m\x1b[%d;%dH", p.r.Y+int(cy)+1, p.r.X+int(cx)+1)
		if vis && has {
			out.WriteString("\x1b[?25h")
		}
	}
	out.WriteString("\x1b[?2026l")
	out.Flush()
}

func width(s string) int { // display width of our own bar text (all narrow)
	n := 0
	in := false
	for _, r := range s {
		switch {
		case r == 0x1b:
			in = true
		case in && r == 'm':
			in = false
		case !in:
			n++
		}
	}
	return n
}

func (u *ui) drawBar() {
	var b strings.Builder
	u.tabHits = u.tabHits[:0]
	x := 0
	if u.prefix {
		b.WriteString(cAccent + " ^A ")
		x += 4
	}
	needs := 0
	for i, t := range u.L.Tabs {
		var g strings.Builder
		for _, p := range t.Panes {
			g.WriteString(glyph(p.State))
			if p.State == "blocked" {
				needs++
			}
		}
		style := cBar
		if t.Active {
			style = cTabOn
		}
		seg := fmt.Sprintf("%s %d %s %s%s ", style, i+1, t.Name, g.String(), style)
		w := width(seg)
		u.tabHits = append(u.tabHits, [3]int{x, x + w, i})
		x += w
		b.WriteString(seg + cBar + " ")
		x++
	}
	right := cAccent + smiley + cBar + " amux "
	if needs > 0 {
		right = fmt.Sprintf("\x1b[0;1;38;5;203;48;5;235m● %d need%s you  ", needs, map[bool]string{true: "s", false: ""}[needs == 1]) + right
	}
	left := b.String()
	pad := u.L.Cols - width(left) - width(right)
	if pad < 0 {
		right, pad = "", max(0, u.L.Cols-width(left))
	}
	fmt.Fprintf(u.out, "\x1b[1;1H%s%s%s%s\x1b[0m", left, cBar, strings.Repeat(" ", pad), right)
}

// drawBorder: the line under a pane in a split, with the smiley, the status
// glyph, the program and the folder; and the divider on the pane's right.
func (u *ui) drawBorder(lp LPane, all []LPane) {
	col := cBorder
	if lp.Active {
		col = cActive
	}
	label := fmt.Sprintf("─ %s %s%s %s %s ", smiley, glyph(lp.State), col, lp.Cmd, lp.Cwd)
	if p := u.panes[lp.ID]; p != nil && p.scrolled {
		label += "[scrollback] "
	}
	if lp.State == "blocked" && lp.Msg != "" {
		label += "needs you: " + lp.Msg + " "
	}
	rs := []rune(stripSGR(label))
	_ = rs
	w := width(label)
	if w > lp.W {
		label = truncate(label, lp.W)
		w = lp.W
	}
	fmt.Fprintf(u.out, "\x1b[%d;%dH%s%s%s", lp.Y+lp.H+1, lp.X+1, col, label, strings.Repeat("─", lp.W-w))
	for _, o := range all { // a divider sits right of this pane when another pane starts there
		if o.X == lp.X+lp.W+1 && o.Y < lp.Y+lp.H+1 && lp.Y < o.Y+o.H+1 {
			dc := cBorder
			if lp.Active || o.Active {
				dc = cActive
			}
			for y := lp.Y; y <= lp.Y+lp.H; y++ {
				fmt.Fprintf(u.out, "\x1b[%d;%dH%s│", y+1, lp.X+lp.W+1, dc)
			}
			break
		}
	}
}

func stripSGR(s string) string {
	var b strings.Builder
	in := false
	for _, r := range s {
		if r == 0x1b {
			in = true
		} else if in && r == 'm' {
			in = false
		} else if !in {
			b.WriteRune(r)
		}
	}
	return b.String()
}

func truncate(s string, n int) string {
	var b strings.Builder
	w, in := 0, false
	for _, r := range s {
		if r == 0x1b {
			in = true
		}
		if !in {
			if w == n {
				break
			}
			w++
		}
		if in && r == 'm' {
			in = false
		}
		b.WriteRune(r)
	}
	return b.String()
}

func sgrColor(b *strings.Builder, c ghostty.StyleColor, base int) {
	switch c.Tag {
	case ghostty.StyleColorPalette:
		fmt.Fprintf(b, ";%d;5;%d", base, c.Palette)
	case ghostty.StyleColorRGB:
		fmt.Fprintf(b, ";%d;2;%d;%d;%d", base, c.RGB.R, c.RGB.G, c.RGB.B)
	default:
		fmt.Fprintf(b, ";%d", base+1)
	}
}

func cellSGR(st *ghostty.Style) string {
	var b strings.Builder
	b.WriteString("\x1b[0")
	for _, f := range []struct {
		on bool
		s  string
	}{{st.Bold(), ";1"}, {st.Faint(), ";2"}, {st.Italic(), ";3"}, {st.Underline() != ghostty.UnderlineNone, ";4"},
		{st.Blink(), ";5"}, {st.Inverse(), ";7"}, {st.Invisible(), ";8"}, {st.Strikethrough(), ";9"}, {st.Overline(), ";53"}} {
		if f.on {
			b.WriteString(f.s)
		}
	}
	sgrColor(&b, st.FgColor(), 38)
	sgrColor(&b, st.BgColor(), 48)
	b.WriteByte('m')
	return b.String()
}

func (u *ui) drawPane(p *upane) {
	// Synchronised output: while the program holds a frame, keep the last
	// one on screen (at most 200 ms, as terminals time it out too).
	if on, _ := p.term.Mode(ghostty.ModeSynchronizedOutput); on && !p.full {
		if p.syncAt.IsZero() {
			p.syncAt = time.Now()
		}
		if time.Since(p.syncAt) < 200*time.Millisecond {
			return
		}
	}
	p.syncAt = time.Time{}
	p.rs.Update(p.term)
	ri, _ := ghostty.NewRenderStateRowIterator()
	defer ri.Close()
	rc, _ := ghostty.NewRenderStateRowCells()
	defer rc.Close()
	p.rs.RowIterator(ri)
	out := u.out
	y := 0
	for ri.Next() && y < p.r.H {
		d, _ := ri.Dirty()
		if d || p.full {
			fmt.Fprintf(out, "\x1b[%d;%dH", p.r.Y+y+1, p.r.X+1)
			ri.Cells(rc)
			x, last := 0, ""
			for rc.Next() && x < p.r.W {
				x++
				wide := ghostty.CellWideNarrow
				if raw, err := rc.Raw(); err == nil {
					wide, _ = raw.Wide()
				}
				if wide == ghostty.CellWideSpacerTail {
					continue // the wide character before it covered this cell
				}
				st, _ := rc.Style()
				if s := cellSGR(st); s != last {
					out.WriteString(s)
					last = s
				}
				g, _ := rc.Graphemes()
				if len(g) == 0 || wide == ghostty.CellWideSpacerHead || (wide == ghostty.CellWideWide && x == p.r.W) {
					out.WriteByte(' ') // a wide character never spills over the pane edge
					continue
				}
				for _, cp := range g {
					out.WriteRune(rune(cp))
				}
			}
			ri.SetDirty(false)
		}
		y++
	}
	p.rs.SetDirty(ghostty.RenderStateDirtyFalse)
	p.full = false
}

var _ = utf8.RuneLen

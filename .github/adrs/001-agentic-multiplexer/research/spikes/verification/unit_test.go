package main

// The narrow unit tests that the "pure parts, each with its own tests"
// approach would have had, for three parts: layout arithmetic, input
// re-encoding, and the status state machine. Written to compare with the
// workflows on the same seeded bugs; not a recommendation.

import (
	"testing"

	ghostty "go.mitchellh.com/libghostty"
)

// ---- layout ----

func layoutCore() *Core { return &Core{uiCols: 120, uiRows: 40, nextTab: 1, panes: map[int]*Pane{}} }

func TestUnitLayoutSingle(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	if r := c.tabRects(c.tabs[0])[1]; r != (Rect{0, 1, 120, 39}) {
		t.Fatalf("got %v", r)
	}
}

func TestUnitLayoutSplitH(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'h')
	r := c.tabRects(c.tabs[0])
	if r[1] != (Rect{0, 1, 60, 38}) || r[2] != (Rect{61, 1, 59, 38}) {
		t.Fatalf("got %v", r)
	}
}

func TestUnitLayoutSplitV(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'v')
	r := c.tabRects(c.tabs[0])
	if r[1] != (Rect{0, 1, 120, 19}) || r[2] != (Rect{0, 21, 120, 18}) {
		t.Fatalf("got %v", r)
	}
}

func TestUnitLayoutNested(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'h')
	c.splitPane(2, 3, 'v')
	r := c.tabRects(c.tabs[0])
	if r[2] != (Rect{61, 1, 59, 19}) || r[3] != (Rect{61, 21, 59, 18}) {
		t.Fatalf("got %v", r)
	}
}

func TestUnitLayoutSplitSetsActive(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'h')
	if c.tabs[0].Active != 2 {
		t.Fatalf("active %d", c.tabs[0].Active)
	}
}

func TestUnitLayoutRemoveSibling(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'h')
	c.splitPane(2, 3, 'v')
	c.removePane(2)
	if r := c.tabRects(c.tabs[0])[3]; r != (Rect{61, 1, 59, 38}) {
		t.Fatalf("got %v", r)
	}
}

func TestUnitLayoutRemoveActive(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'h')
	c.splitPane(2, 3, 'v')
	c.tabs[0].Active = 2
	c.removePane(2)
	if c.tabs[0].Active != 3 {
		t.Fatalf("active %d", c.tabs[0].Active)
	}
}

func TestUnitLayoutRemoveLastClosesTab(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.addTab(2)
	c.removePane(2)
	if len(c.tabs) != 1 || c.curTab != 0 {
		t.Fatalf("tabs %d cur %d", len(c.tabs), c.curTab)
	}
}

func TestUnitLayoutResizeRight(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'h')
	c.resizePane(1, 'R', 12)
	if r := c.tabRects(c.tabs[0])[1]; r.W != 71 {
		t.Fatalf("width %d", r.W)
	}
}

func TestUnitLayoutResizeClamps(t *testing.T) {
	c := layoutCore()
	c.addTab(1)
	c.splitPane(1, 2, 'h')
	c.resizePane(1, 'R', 1000)
	if c.tabs[0].Root.Ratio != 0.9 {
		t.Fatalf("ratio %v", c.tabs[0].Root.Ratio)
	}
}

// ---- input re-encoding ----

func termWith(t *testing.T, setup string) *ghostty.Terminal {
	tm, err := ghostty.NewTerminal(ghostty.WithSize(80, 24))
	if err != nil {
		t.Fatal(err)
	}
	tm.VTWrite([]byte(setup))
	t.Cleanup(func() { tm.Close() })
	return tm
}

func TestUnitInputDecodeKittyShiftEnter(t *testing.T) {
	var d decoder
	ev := d.feed([]byte("\x1b[13;2u"))
	if len(ev) != 1 || ev[0].key != ghostty.KeyEnter || ev[0].mods != ghostty.ModShift {
		t.Fatalf("got %+v", ev)
	}
}

func TestUnitInputDecodeCtrlA(t *testing.T) {
	var d decoder
	ev := d.feed([]byte{1})
	if len(ev) != 1 || ev[0].cp != 'a' || ev[0].mods != ghostty.ModCtrl {
		t.Fatalf("got %+v", ev)
	}
}

func TestUnitInputDecodePaste(t *testing.T) {
	var d decoder
	ev := d.feed([]byte("\x1b[200~a\nb\x1b[201~"))
	if len(ev) != 1 || ev[0].kind != evPaste || string(ev[0].paste) != "a\nb" {
		t.Fatalf("got %+v", ev)
	}
}

func TestUnitInputDecodeSplitRead(t *testing.T) {
	var d decoder
	if ev := d.feed([]byte("\x1b[13")); len(ev) != 0 {
		t.Fatalf("early %+v", ev)
	}
	if ev := d.feed([]byte(";2u")); len(ev) != 1 {
		t.Fatalf("got %+v", ev)
	}
}

func TestUnitInputSwallowsReplies(t *testing.T) {
	var d decoder
	if ev := d.feed([]byte("\x1b[?1u\x1b[?62;22c")); len(ev) != 0 {
		t.Fatalf("replies leaked as %+v", ev)
	}
}

func TestUnitInputEncodeShiftEnterKitty(t *testing.T) {
	var d decoder
	b := encodeFor(termWith(t, "\x1b[>1u"), d.feed([]byte("\x1b[13;2u"))[0])
	if string(b) != "\x1b[13;2u" {
		t.Fatalf("got %q", b)
	}
}

func TestUnitInputEncodeShiftEnterLegacy(t *testing.T) {
	var d decoder
	b := encodeFor(termWith(t, ""), d.feed([]byte("\x1b[13;2u"))[0])
	if string(b) != "\x1b[27;2;13~" {
		t.Fatalf("got %q", b)
	}
}

func TestUnitInputEncodeCtrlC(t *testing.T) {
	var d decoder
	b := encodeFor(termWith(t, ""), d.feed([]byte("\x1b[99;5u"))[0])
	if string(b) != "\x03" {
		t.Fatalf("got %q", b)
	}
}

// ---- status state machine ----

type nopProc struct{}

func (nopProc) Write([]byte)  {}
func (nopProc) Resize(int, int) {}
func (nopProc) Kill()         {}

func statusCore(n int) (*Core, []*Pane) {
	c := layoutCore()
	var ps []*Pane
	for i := 1; i <= n; i++ {
		p := &Pane{id: i, name: string(rune('A' + i - 1)), state: "none", proc: nopProc{}}
		c.panes[i] = p
		c.addTab(i)
		ps = append(ps, p)
	}
	c.curTab = 0
	c.clients = 1
	return c, ps
}

func TestUnitStatusDoneUnseenWhenHidden(t *testing.T) {
	c, p := statusCore(2)
	c.setStatus(p[1], "done", "")
	if !p[1].unseen {
		t.Fatal("hidden done should be unseen")
	}
}

func TestUnitStatusDoneSeenWhenVisible(t *testing.T) {
	c, p := statusCore(2)
	c.setStatus(p[0], "done", "")
	if p[0].unseen {
		t.Fatal("visible done should be seen")
	}
}

func TestUnitStatusFocusClearsUnseen(t *testing.T) {
	c, p := statusCore(2)
	c.setStatus(p[1], "done", "")
	c.focusPane(2)
	if p[1].unseen {
		t.Fatal("focus should clear unseen")
	}
}

func TestUnitStatusNextNeedyOldestBlocked(t *testing.T) {
	c, p := statusCore(4)
	c.setStatus(p[2], "blocked", "permission")
	c.setStatus(p[1], "blocked", "permission")
	if got := c.nextNeedy(); got != 3 {
		t.Fatalf("got %d", got)
	}
}

func TestUnitStatusNextNeedyBlockedBeforeDone(t *testing.T) {
	c, p := statusCore(3)
	c.setStatus(p[1], "done", "")
	c.setStatus(p[2], "blocked", "permission")
	if got := c.nextNeedy(); got != 3 {
		t.Fatalf("got %d", got)
	}
}

func TestUnitStatusTabMark(t *testing.T) {
	_, p := statusCore(2)
	p[0].state, p[1].state, p[1].unseen = "blocked", "done", true
	if m := worse(mark(p[1]), mark(p[0])); m != "blocked" {
		t.Fatalf("got %q", m)
	}
}

func TestUnitStatusWorkingClearsUnseen(t *testing.T) {
	c, p := statusCore(2)
	c.setStatus(p[1], "done", "")
	c.setStatus(p[1], "working", "")
	if p[1].unseen {
		t.Fatal("working should clear unseen")
	}
}

func TestUnitStatusPromptClears(t *testing.T) {
	c, p := statusCore(1)
	p[0].term = termWith(t, "")
	c.setStatus(p[0], "working", "")
	c.feed(p[0], []byte("\x1b]133;A\x07$ "))
	if p[0].state != "none" {
		t.Fatalf("got %s", p[0].state)
	}
}

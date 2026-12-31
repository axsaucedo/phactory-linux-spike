package main

// Layout lives in the daemon: tabs, each a binary tree of splits whose leaves
// are panes. The daemon turns the tree into pane rectangles for the size of
// the attached UI client, resizes each pty to its rectangle, and broadcasts
// the layout as JSON to every events subscriber ('L' frames). So detach and
// reattach restore tabs and splits, and agents and the harness read the same
// layout through `amux list -json`.
//
// Screen model: row 0 is the tab bar. A pane alone in its tab fills the rest.
// In a split, every pane gives up its bottom row to a border line (as
// tmux does with pane-border-status bottom), and side-by-side panes
// are separated by a one-column divider.

/*
#include <libproc.h>
#include <string.h>
static int pidcwd(int pid, char *buf, int n) {
	struct proc_vnodepathinfo v;
	if (proc_pidinfo(pid, PROC_PIDVNODEPATHINFO, 0, &v, sizeof v) <= 0) return -1;
	strlcpy(buf, v.pvi_cdir.vip_path, n);
	return 0;
}
*/
import "C"

import (
	"encoding/json"
	"strings"
	"sync"
	"syscall"
	"unsafe"
)

type Node struct {
	Pane  int     // leaf when A == nil
	Dir   byte    // 'h': A left of B, 'v': A above B
	Ratio float64 // share of A
	A, B  *Node
	up    *Node
}

type Tab struct {
	ID     int
	Root   *Node
	Active int // pane id
}

type Rect struct{ X, Y, W, H int }

type LPane struct {
	ID     int    `json:"id"`
	X      int    `json:"x"`
	Y      int    `json:"y"`
	W      int    `json:"w"`
	H      int    `json:"h"`
	Border bool   `json:"border"` // a border line sits under the pane
	Cwd    string `json:"cwd"`
	Active bool   `json:"active"`
	State  string `json:"state"`
	Kind   string `json:"kind,omitempty"`
	Msg    string `json:"msg,omitempty"`
	Cmd    string `json:"cmd"`
	Exited bool   `json:"exited,omitempty"`
}

type LTab struct {
	ID     int     `json:"id"`
	Name   string  `json:"name"`
	Active bool    `json:"active"`
	Panes  []LPane `json:"panes"`
}

type Layout struct {
	Cols  int    `json:"cols"`
	Rows  int    `json:"rows"`
	Tabs  []LTab `json:"tabs"`
	Focus int    `json:"focus"` // active pane of the active tab
}

var (
	lmu       sync.Mutex // guards tabs, curTab, uiCols, uiRows; taken before any p.mu
	tabs      []*Tab
	curTab    int
	nextTab   = 1
	uiCols    = 120
	uiRows    = 40
	shellArgv = []string{"/bin/zsh", "-f"}
)

func leaves(n *Node, out []int) []int {
	if n == nil {
		return out
	}
	if n.A == nil {
		return append(out, n.Pane)
	}
	return leaves(n.B, leaves(n.A, out))
}

func findLeaf(n *Node, id int) *Node {
	if n == nil {
		return nil
	}
	if n.A == nil {
		if n.Pane == id {
			return n
		}
		return nil
	}
	if l := findLeaf(n.A, id); l != nil {
		return l
	}
	return findLeaf(n.B, id)
}

func tabOf(id int) (int, *Node) {
	for i, t := range tabs {
		if l := findLeaf(t.Root, id); l != nil {
			return i, l
		}
	}
	return -1, nil
}

// rects assigns rectangles to every leaf under n. split tells whether the tab
// has more than one pane (then every pane keeps a border row at its bottom).
func rects(n *Node, r Rect, split bool, out map[int]Rect) {
	if n.A == nil {
		if split {
			r.H-- // border line
		}
		out[n.Pane] = r
		return
	}
	if n.Dir == 'h' {
		aw := int(float64(r.W-1)*n.Ratio + 0.5)
		aw = max(1, min(aw, r.W-2))
		rects(n.A, Rect{r.X, r.Y, aw, r.H}, split, out)
		rects(n.B, Rect{r.X + aw + 1, r.Y, r.W - aw - 1, r.H}, split, out)
	} else {
		ah := int(float64(r.H)*n.Ratio + 0.5)
		ah = max(2, min(ah, r.H-2))
		rects(n.A, Rect{r.X, r.Y, r.W, ah}, split, out)
		rects(n.B, Rect{r.X, r.Y + ah, r.W, r.H - ah}, split, out)
	}
}

func tabRects(t *Tab) map[int]Rect {
	out := map[int]Rect{}
	rects(t.Root, Rect{0, 1, uiCols, uiRows - 1}, t.Root.A != nil, out)
	return out
}

// paneCwd: the folder of the pane's foreground process (so a split next to
// Claude opens in Claude's project), falling back to the shell's, then OSC 7.
func paneCwd(p *Pane) string {
	var pg int32
	pids := []int{}
	if ioctl(p.master.Fd(), syscall.TIOCGPGRP, unsafe.Pointer(&pg)) == nil && pg > 0 {
		pids = append(pids, int(pg))
	}
	pids = append(pids, p.cmd.Process.Pid)
	buf := make([]byte, 1024)
	for _, pid := range pids {
		if C.pidcwd(C.int(pid), (*C.char)(unsafe.Pointer(&buf[0])), C.int(len(buf))) == 0 {
			return C.GoString((*C.char)(unsafe.Pointer(&buf[0])))
		}
	}
	return p.cwd
}

func shortPath(s string) string {
	h := homeDir()
	if h != "" && strings.HasPrefix(s, h) {
		return "~" + s[len(h):]
	}
	return s
}

// layoutLocked builds the JSON view. Caller holds lmu.
func layoutLocked() Layout {
	L := Layout{Cols: uiCols, Rows: uiRows}
	for i, t := range tabs {
		lt := LTab{ID: t.ID, Active: i == curTab}
		rs := tabRects(t)
		for _, id := range leaves(t.Root, nil) {
			p := getPane(id)
			if p == nil {
				continue
			}
			r := rs[id]
			lp := LPane{ID: id, X: r.X, Y: r.Y, W: r.W, H: r.H, Border: t.Root.A != nil, Active: id == t.Active}
			lp.Cwd = shortPath(paneCwd(p))
			p.mu.Lock()
			lp.State, lp.Kind, lp.Msg, lp.Exited = p.status.State, p.status.Kind, p.status.Msg, p.exited
			if lp.State == "none" {
				lp.State = "unknown" // never reported: unknown, not idle
			}
			p.mu.Unlock()
			lp.Cmd = fgName(p)
			lt.Panes = append(lt.Panes, lp)
			if id == t.Active {
				lt.Name = lp.Cwd[strings.LastIndexByte(lp.Cwd, '/')+1:]
				if i == curTab {
					L.Focus = id
				}
			}
		}
		L.Tabs = append(L.Tabs, lt)
	}
	return L
}

// fgName: the name of the pane's foreground process, for the border label.
func fgName(p *Pane) string {
	var pg int32
	if ioctl(p.master.Fd(), syscall.TIOCGPGRP, unsafe.Pointer(&pg)) != nil || pg <= 0 {
		return ""
	}
	var name [64]byte
	if C.proc_name(C.int(pg), unsafe.Pointer(&name[0]), 64) <= 0 {
		return ""
	}
	return C.GoString((*C.char)(unsafe.Pointer(&name[0])))
}

// relayout resizes every pane to its rectangle and tells subscribers.
// Caller holds lmu.
func relayout() {
	for _, t := range tabs {
		for id, r := range tabRects(t) {
			if p := getPane(id); p != nil {
				p.mu.Lock()
				if p.term != nil {
					p.resize(r.W, r.H)
				}
				p.mu.Unlock()
			}
		}
	}
	b, _ := json.Marshal(layoutLocked())
	broadcast(-1, frame('L', b), true)
}

// addTab puts a new pane in a tab of its own and makes it current.
func addTab(id int) {
	tabs = append(tabs, &Tab{ID: nextTab, Root: &Node{Pane: id}, Active: id})
	nextTab++
	curTab = len(tabs) - 1
}

// splitPane replaces leaf `at` by a split of it and the new pane `id`.
func splitPane(at, id int, dir byte) bool {
	ti, l := tabOf(at)
	if l == nil {
		return false
	}
	old := &Node{Pane: at, up: l}
	nw := &Node{Pane: id, up: l}
	l.Pane, l.Dir, l.Ratio, l.A, l.B = 0, dir, 0.5, old, nw
	tabs[ti].Active = id
	curTab = ti
	return true
}

// removePane drops a pane from the layout; its sibling takes its place.
func removePane(id int) {
	ti, l := tabOf(id)
	if l == nil {
		return
	}
	t := tabs[ti]
	if l.up == nil {
		tabs = append(tabs[:ti], tabs[ti+1:]...)
		if curTab >= len(tabs) {
			curTab = max(0, len(tabs)-1)
		}
		return
	}
	par := l.up
	sib := par.A
	if sib == l {
		sib = par.B
	}
	// The sibling's contents move up into the parent node.
	par.Pane, par.Dir, par.Ratio, par.A, par.B = sib.Pane, sib.Dir, sib.Ratio, sib.A, sib.B
	if par.A != nil {
		par.A.up, par.B.up = par, par
	}
	if t.Active == id {
		t.Active = leaves(par, nil)[0]
	}
}

// resizePane moves the nearest divider in direction d ('L','R','U','D') by n cells.
func resizePane(id int, d byte, n int) {
	ti, l := tabOf(id)
	if l == nil {
		return
	}
	want := byte('h')
	if d == 'U' || d == 'D' {
		want = 'v'
	}
	for c := l; c.up != nil; c = c.up {
		par := c.up
		if par.Dir != want {
			continue
		}
		// Size of the parent along the split axis.
		r := tabRects(tabs[ti])
		ls := leaves(par, nil)
		lo, hi := 1<<30, 0
		for _, x := range ls {
			if want == 'h' {
				lo, hi = min(lo, r[x].X), max(hi, r[x].X+r[x].W)
			} else {
				lo, hi = min(lo, r[x].Y), max(hi, r[x].Y+r[x].H+1)
			}
		}
		size := float64(max(1, hi-lo))
		delta := float64(n) / size
		if d == 'L' || d == 'U' {
			delta = -delta
		}
		par.Ratio = min(0.9, max(0.1, par.Ratio+delta))
		return
	}
}

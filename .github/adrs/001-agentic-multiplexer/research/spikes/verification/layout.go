package main

// Layout: tabs, each a binary tree of splits whose leaves are panes. Copied
// from the round 3 tui-client spike (layout.go) with the package globals
// (tabs, curTab, uiCols, uiRows) moved into Core. The arithmetic is unchanged.
//
// Screen model: row 0 is the tab bar. A pane alone in its tab fills the rest.
// In a split, every pane gives up its bottom row to a border line, and
// side-by-side panes are separated by a one-column divider.

type Node struct {
	Pane  int     `json:"pane,omitempty"` // leaf when A == nil
	Dir   byte    `json:"dir,omitempty"`  // 'h': A left of B, 'v': A above B
	Ratio float64 `json:"ratio,omitempty"`
	A     *Node   `json:"a,omitempty"`
	B     *Node   `json:"b,omitempty"`
	up    *Node
}

type Tab struct {
	ID     int   `json:"id"`
	Root   *Node `json:"root"`
	Active int   `json:"active"` // pane id
}

type Rect struct{ X, Y, W, H int }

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

func relink(n *Node, up *Node) { // restore parent links after loading from JSON
	if n == nil {
		return
	}
	n.up = up
	relink(n.A, n)
	relink(n.B, n)
}

func (c *Core) tabOf(id int) (int, *Node) {
	for i, t := range c.tabs {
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

func (c *Core) tabRects(t *Tab) map[int]Rect {
	out := map[int]Rect{}
	rects(t.Root, Rect{0, 1, c.uiCols, c.uiRows - 1}, t.Root.A != nil, out)
	return out
}

// addTab puts a new pane in a tab of its own and makes it current.
func (c *Core) addTab(id int) {
	c.tabs = append(c.tabs, &Tab{ID: c.nextTab, Root: &Node{Pane: id}, Active: id})
	c.nextTab++
	c.curTab = len(c.tabs) - 1
}

// splitPane replaces leaf `at` by a split of it and the new pane `id`.
func (c *Core) splitPane(at, id int, dir byte) bool {
	ti, l := c.tabOf(at)
	if l == nil {
		return false
	}
	old := &Node{Pane: at, up: l}
	nw := &Node{Pane: id, up: l}
	l.Pane, l.Dir, l.Ratio, l.A, l.B = 0, dir, 0.5, old, nw
	c.tabs[ti].Active = id
	c.curTab = ti
	return true
}

// removePane drops a pane from the layout; its sibling takes its place.
func (c *Core) removePane(id int) {
	ti, l := c.tabOf(id)
	if l == nil {
		return
	}
	t := c.tabs[ti]
	if l.up == nil {
		c.tabs = append(c.tabs[:ti], c.tabs[ti+1:]...)
		if c.curTab >= len(c.tabs) {
			c.curTab = max(0, len(c.tabs)-1)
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
func (c *Core) resizePane(id int, d byte, n int) {
	ti, l := c.tabOf(id)
	if l == nil {
		return
	}
	want := byte('h')
	if d == 'U' || d == 'D' {
		want = 'v'
	}
	for x := l; x.up != nil; x = x.up {
		par := x.up
		if par.Dir != want {
			continue
		}
		r := c.tabRects(c.tabs[ti])
		lo, hi := 1<<30, 0
		for _, p := range leaves(par, nil) {
			if want == 'h' {
				lo, hi = min(lo, r[p].X), max(hi, r[p].X+r[p].W)
			} else {
				lo, hi = min(lo, r[p].Y), max(hi, r[p].Y+r[p].H+1)
			}
		}
		delta := float64(n) / float64(max(1, hi-lo))
		if d == 'L' || d == 'U' {
			delta = -delta
		}
		par.Ratio = min(0.9, max(0.1, par.Ratio+delta))
		return
	}
}

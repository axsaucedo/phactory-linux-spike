package main

// Copy mode (C-a [), as tmux's vi copy mode for the keys it has: a copy
// cursor that moves over the pane's screen and scrollback, a selection
// started with v and copied with y into the daemon's copy buffer. Keys in
// copy mode never reach the program. Positions are rows of the whole
// screen (0 = oldest kept line), so the program's later output does not
// move them; only scrollback pruning of the oldest page would.

import (
	ghostty "go.mitchellh.com/libghostty"
)

type copyMode struct {
	x, y   int  // copy cursor: column, row of the whole screen
	sel    bool // v pressed
	sx, sy int  // where the selection started
}

func (c *Core) enterCopy(p *Pane) {
	if p == nil || p.copy != nil {
		return
	}
	hist, _ := p.term.ScrollbackRows()
	rs, _ := ghostty.NewRenderState()
	defer rs.Close()
	rs.Update(p.term)
	cx, _ := rs.CursorViewportX()
	cy, _ := rs.CursorViewportY()
	p.copy = &copyMode{x: int(cx), y: int(hist) + int(cy)}
	c.fixX(p, -1)
}

func cellWide(t *ghostty.Terminal, x, y int) ghostty.CellWide {
	ref, err := t.GridRef(ghostty.Point{Tag: ghostty.PointTagScreen, X: uint16(x), Y: uint32(y)})
	if err != nil {
		return ghostty.CellWideNarrow
	}
	cell, err := ref.Cell()
	if err != nil {
		return ghostty.CellWideNarrow
	}
	w, _ := cell.Wide()
	return w
}

func cellText(t *ghostty.Terminal, x, y int) bool {
	ref, err := t.GridRef(ghostty.Point{Tag: ghostty.PointTagScreen, X: uint16(x), Y: uint32(y)})
	if err != nil {
		return false
	}
	cell, err := ref.Cell()
	if err != nil {
		return false
	}
	ok, _ := cell.HasText()
	return ok
}

// fixX keeps the copy cursor on a character, never on the second cell of
// a wide one: dir -1 steps back onto the wide character, +1 past it.
func (c *Core) fixX(p *Pane, dir int) {
	m := p.copy
	cols, _ := p.term.Cols()
	m.x = max(0, min(m.x, int(cols)-1))
	if w := cellWide(p.term, m.x, m.y); w == ghostty.CellWideSpacerTail || w == ghostty.CellWideSpacerHead {
		if dir > 0 && m.x+1 < int(cols) {
			m.x++
		} else if m.x > 0 {
			m.x--
		}
	}
}

// copyKey handles one key in copy mode.
func (c *Core) copyKey(p *Pane, e inEv) {
	m := p.copy
	total, _ := p.term.TotalRows()
	cols, _ := p.term.Cols()
	k := e.text
	switch {
	case e.key == ghostty.KeyArrowLeft:
		k = "h"
	case e.key == ghostty.KeyArrowRight:
		k = "l"
	case e.key == ghostty.KeyArrowDown:
		k = "j"
	case e.key == ghostty.KeyArrowUp:
		k = "k"
	case e.key == ghostty.KeyEscape:
		k = "q"
	}
	if e.mods&(ghostty.ModCtrl|ghostty.ModAlt) != 0 {
		k = ""
	}
	switch k {
	case "h":
		m.x--
		c.fixX(p, -1)
	case "l":
		if cellWide(p.term, m.x, m.y) == ghostty.CellWideWide {
			m.x++
		}
		m.x++
		if m.x >= int(cols) {
			m.x = int(cols) - 1
		}
		c.fixX(p, 1)
		if cellWide(p.term, m.x, m.y) == ghostty.CellWideSpacerTail { // stepped onto a tail at the right edge
			c.fixX(p, -1)
		}
	case "j", "k":
		if k == "j" {
			m.y = min(m.y+1, int(total)-1)
		} else {
			m.y = max(m.y-1, 0)
		}
		c.fixX(p, -1)
	case "0":
		m.x = 0
	case "$":
		m.x = 0
		for x := int(cols) - 1; x >= 0; x-- {
			if cellText(p.term, x, m.y) {
				m.x = x
				break
			}
		}
		c.fixX(p, -1)
	case "g":
		m.y = 0
		c.fixX(p, -1)
	case "G":
		m.y = int(total) - 1
		c.fixX(p, -1)
	case "v":
		m.sel, m.sx, m.sy = true, m.x, m.y
	case "y":
		if m.sel {
			c.buffer = copyText(p.term, m.sx, m.sy, m.x, m.y)
		}
		p.copy = nil
	case "q":
		p.copy = nil
	default:
		c.unhandled++
	}
}

// copyText: the text from one point to another, inclusive, in reading
// order. Soft-wrapped rows are joined without a newline, trailing spaces
// trimmed, a wide character once.
func copyText(t *ghostty.Terminal, ax, ay, bx, by int) string {
	if by < ay || (by == ay && bx < ax) {
		ax, ay, bx, by = bx, by, ax, ay
	}
	if cellWide(t, bx, by) == ghostty.CellWideWide { // take the whole wide character
		bx++
	}
	a, err1 := t.GridRef(ghostty.Point{Tag: ghostty.PointTagScreen, X: uint16(ax), Y: uint32(ay)})
	if err1 != nil {
		return ""
	}
	start := *a
	z, err2 := t.GridRef(ghostty.Point{Tag: ghostty.PointTagScreen, X: uint16(bx), Y: uint32(by)})
	if err2 != nil {
		return ""
	}
	f, err := ghostty.NewFormatter(t, ghostty.WithFormatterFormat(ghostty.FormatterFormatPlain),
		ghostty.WithFormatterTrim(true), ghostty.WithFormatterUnwrap(true),
		ghostty.WithFormatterSelection(&ghostty.Selection{Start: start, End: *z}))
	if err != nil {
		return ""
	}
	defer f.Close()
	s, _ := f.FormatString()
	return s
}

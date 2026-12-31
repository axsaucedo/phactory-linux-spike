package main

// Composing client, deliberately crude: a tab bar line plus two panes side
// by side. Each pane is mirrored into a local libghostty-vt terminal (fed
// with the daemon's redraw and then its stream) and drawn from that
// terminal's render state, dirty rows only. Ctrl-] switches focus, Ctrl-\
// detaches. Keys go to the focused pane as raw legacy bytes.

import (
	"bufio"
	"fmt"
	"net"
	"os"
	"os/signal"
	"strings"
	"sync"
	"syscall"
	"time"

	ghostty "go.mitchellh.com/libghostty"
)

type cpane struct {
	id      int
	c       net.Conn
	term    *ghostty.Terminal
	rs      *ghostty.RenderState
	x, w, h int
	status  string
	full    bool
}

func compose(a, b int) {
	cols, rows := termSize(os.Stdin.Fd())
	var mu sync.Mutex // guards the panes' terminals and drawing
	dirty := make(chan struct{}, 1)
	poke := func() {
		select {
		case dirty <- struct{}{}:
		default:
		}
	}
	ps := []*cpane{{id: a}, {id: b}}
	layout := func() {
		w := (cols - 1) / 2
		ps[0].x, ps[0].w = 0, w
		ps[1].x, ps[1].w = w+1, cols-w-1
		for _, p := range ps {
			p.h, p.full = rows-1, true
			if p.term != nil {
				p.term.Resize(uint16(p.w), uint16(p.h), 8, 16)
				writeJSON(p.c, 'J', Req{Op: "resize", Cols: p.w, Rows: p.h})
			}
		}
	}
	layout()
	for _, p := range ps {
		rep, c, r, err := call(Req{Op: "subscribe", ID: p.id})
		if err != nil || !rep.OK {
			die("amux: %v %s", err, rep.Err)
		}
		p.c = c
		writeJSON(c, 'J', Req{Op: "resize", Cols: p.w, Rows: p.h})
		p.term, _ = ghostty.NewTerminal(ghostty.WithSize(uint16(rep.Cols), uint16(rep.Rows)), ghostty.WithMaxScrollbackLines(1000))
		p.term.VTWrite(rep.Data)
		p.term.Resize(uint16(p.w), uint16(p.h), 8, 16)
		p.rs, _ = ghostty.NewRenderState()
		go func(p *cpane, r *bufio.Reader) {
			for {
				t, d, err := readFrame(r)
				if err != nil {
					return
				}
				mu.Lock()
				if t == 'O' {
					p.term.VTWrite(d)
				} else if t == 'E' {
					p.status = string(d)
				}
				mu.Unlock()
				poke()
			}
		}(p, r)
	}
	restore := makeRaw(os.Stdin.Fd())
	out := bufio.NewWriterSize(os.Stdout, 1<<16)
	out.WriteString("\x1b[?1049h\x1b[2J")
	focus := 0
	winch := make(chan os.Signal, 1)
	signal.Notify(winch, syscall.SIGWINCH)
	quit := make(chan bool)
	go func() {
		b := make([]byte, 4096)
		for {
			n, err := os.Stdin.Read(b)
			if err != nil {
				close(quit)
				return
			}
			for _, ch := range b[:n] {
				switch ch {
				case 0x1c:
					close(quit)
					return
				case 0x1d:
					mu.Lock()
					focus = 1 - focus
					ps[0].full, ps[1].full = true, true
					mu.Unlock()
					poke()
				default:
					writeFrame(ps[focus].c, 'I', []byte{ch})
				}
			}
		}
	}()
	poke()
	for {
		select {
		case <-quit:
			out.WriteString("\x1b[?1049l\x1b[0m\x1b[?25h")
			out.Flush()
			restore()
			return
		case <-winch:
			mu.Lock()
			cols, rows = termSize(os.Stdin.Fd())
			layout()
			out.WriteString("\x1b[2J")
			mu.Unlock()
			poke()
		case <-dirty:
			mu.Lock()
			out.WriteString("\x1b[?2026h\x1b[?25l")
			drawBar(out, ps, focus, cols)
			for _, p := range ps {
				drawPane(out, p)
			}
			cx, cy, vis := cursorOf(ps[focus])
			fmt.Fprintf(out, "\x1b[0m\x1b[%d;%dH", cy+2, ps[focus].x+cx+1)
			if vis {
				out.WriteString("\x1b[?25h")
			}
			out.WriteString("\x1b[?2026l")
			out.Flush()
			mu.Unlock()
			time.Sleep(8 * time.Millisecond) // cap at roughly 120 frames a second
		}
	}
}

func drawBar(out *bufio.Writer, ps []*cpane, focus, cols int) {
	var b strings.Builder
	for i, p := range ps {
		st := "?"
		if i := strings.Index(p.status, `"state":"`); i >= 0 {
			st = p.status[i+9:]
			st = st[:strings.IndexByte(st, '"')]
		}
		mark := " "
		if i == focus {
			mark = "*"
		}
		fmt.Fprintf(&b, " %s%d %s ", mark, p.id, st)
	}
	s := b.String()
	if len(s) > cols {
		s = s[:cols]
	}
	fmt.Fprintf(out, "\x1b[H\x1b[0;7m%s%s\x1b[0m", s, strings.Repeat(" ", cols-len(s)))
}

func sgrColor(out *bufio.Writer, c ghostty.StyleColor, base int) {
	switch c.Tag {
	case ghostty.StyleColorPalette:
		fmt.Fprintf(out, ";%d;5;%d", base, c.Palette)
	case ghostty.StyleColorRGB:
		fmt.Fprintf(out, ";%d;2;%d;%d;%d", base, c.RGB.R, c.RGB.G, c.RGB.B)
	default:
		fmt.Fprintf(out, ";%d", base+1)
	}
}

func drawPane(out *bufio.Writer, p *cpane) {
	p.rs.Update(p.term)
	ri, _ := ghostty.NewRenderStateRowIterator()
	defer ri.Close()
	rc, _ := ghostty.NewRenderStateRowCells()
	defer rc.Close()
	p.rs.RowIterator(ri)
	y := 0
	for ri.Next() {
		d, _ := ri.Dirty()
		if d || p.full {
			fmt.Fprintf(out, "\x1b[%d;%dH\x1b[0m", y+2, p.x+1)
			ri.Cells(rc)
			x := 0
			for rc.Next() && x < p.w {
				x++
				if raw, err := rc.Raw(); err == nil {
					if wd, _ := raw.Wide(); wd == ghostty.CellWideSpacerTail {
						continue // the wide character before it covered this cell
					}
				}
				st, _ := rc.Style()
				out.WriteString("\x1b[0")
				if st.Bold() {
					out.WriteString(";1")
				}
				if st.Faint() {
					out.WriteString(";2")
				}
				if st.Italic() {
					out.WriteString(";3")
				}
				if st.Underline() != ghostty.UnderlineNone {
					out.WriteString(";4")
				}
				if st.Inverse() {
					out.WriteString(";7")
				}
				sgrColor(out, st.FgColor(), 38)
				sgrColor(out, st.BgColor(), 48)
				out.WriteString("m")
				g, _ := rc.Graphemes()
				if len(g) == 0 {
					out.WriteByte(' ')
				}
				for _, cp := range g {
					out.WriteRune(rune(cp))
				}
			}
			ri.SetDirty(false)
		}
		if p.x > 0 {
			fmt.Fprintf(out, "\x1b[0m\x1b[%d;%dH│", y+2, p.x)
		}
		y++
	}
	p.rs.SetDirty(ghostty.RenderStateDirtyFalse)
	p.full = false
}

func cursorOf(p *cpane) (int, int, bool) {
	x, _ := p.rs.CursorViewportX()
	y, _ := p.rs.CursorViewportY()
	v, _ := p.rs.CursorVisible()
	return int(x), int(y), v
}

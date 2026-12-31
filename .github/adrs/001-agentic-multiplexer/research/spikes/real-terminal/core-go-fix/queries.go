package main

// One answerer per query. The daemon's libghostty terminal answers every
// query a program sends, attached or not. To stop the outer terminal from
// answering a second time, queries are removed from the stream that goes to
// clients. Facts only the outer terminal knows (colours, cell pixel size) are
// fetched once by the client on attach, sent with the subscribe request, and
// set on the daemon's terminals so libghostty answers with them.

import (
	"bytes"
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
	"syscall"
	"time"

	ghostty "go.mitchellh.com/libghostty"
)

// qfilter removes query sequences from a byte stream. It keeps state across
// chunks, so a query split over two pty reads is still caught.
type qfilter struct {
	st  int // 0 ground, 1 ESC, 2 CSI, 3 string (OSC/DCS/APC), 4 ESC inside string
	buf []byte
	log func(q []byte) // called with each query removed (may be nil)
}

const strCap = 64 << 10 // longer strings (images) are passed on without holding them

func (f *qfilter) run(in []byte) []byte {
	out := make([]byte, 0, len(in))
	for _, c := range in {
		switch f.st {
		case 0:
			if c == 0x1b {
				f.st, f.buf = 1, append(f.buf[:0], c)
			} else {
				out = append(out, c)
			}
		case 1:
			f.buf = append(f.buf, c)
			switch c {
			case '[':
				f.st = 2
			case ']', 'P', '_':
				f.st = 3
			default:
				out, f.st = append(out, f.buf...), 0
			}
		case 2:
			f.buf = append(f.buf, c)
			if c >= 0x40 && c <= 0x7e {
				if !csiQuery(f.buf[2:len(f.buf)-1], c) {
					out = append(out, f.buf...)
				} else if f.log != nil {
					f.log(f.buf)
				}
				f.st = 0
			}
		case 3, 4:
			if f.buf == nil { // too long: passing through until the terminator
				out = append(out, c)
				if c == 0x07 || (f.st == 4 && c == '\\') {
					f.st = 0
					f.buf = []byte{}
				} else if c == 0x1b {
					f.st = 4
				} else {
					f.st = 3
				}
				continue
			}
			f.buf = append(f.buf, c)
			end := c == 0x07 || (f.st == 4 && c == '\\')
			if end {
				if !strQuery(f.buf) {
					out = append(out, f.buf...)
				} else if f.log != nil {
					f.log(f.buf)
				}
				f.st = 0
			} else if c == 0x1b {
				f.st = 4
			} else {
				f.st = 3
				if len(f.buf) > strCap {
					out = append(out, f.buf...)
					f.buf = nil
				}
			}
		}
	}
	if f.buf == nil {
		f.buf = []byte{}
	}
	return out
}

func csiQuery(p []byte, final byte) bool {
	s := string(p)
	switch final {
	case 'c': // DA1, DA2, DA3
		return true
	case 'n': // DSR, cursor position, colour scheme; not CSI > Ps n (modifyOtherKeys reset)
		return !strings.HasPrefix(s, ">")
	case 'p': // DECRQM
		return strings.HasSuffix(s, "$")
	case 'u': // kitty keyboard flags query; push/pop/set must pass
		return strings.HasPrefix(s, "?")
	case 'q': // XTVERSION; CSI Ps SP q (cursor shape) must pass
		return strings.HasPrefix(s, ">")
	case 't': // window and cell size reports
		first, _, _ := strings.Cut(s, ";")
		switch first {
		case "11", "13", "14", "15", "16", "18", "19", "20", "21":
			return true
		}
	}
	return false
}

func strQuery(b []byte) bool {
	body := bytes.TrimSuffix(bytes.TrimSuffix(b[2:], []byte{0x07}), []byte("\x1b\\"))
	s := string(body)
	switch b[1] {
	case ']':
		if s == "10;?" || s == "11;?" || s == "12;?" || s == "7501;?" {
			return true
		}
		return strings.HasPrefix(s, "4;") && strings.HasSuffix(s, ";?")
	case 'P': // DECRQSS. XTGETTCAP (+q) passes: libghostty does not answer
		// it, so the outer terminal is its only answerer (Neovim asks for
		// Ms, the OSC 52 capability). Rule: strip only what the daemon answers.
		return strings.HasPrefix(s, "$q")
	case '_': // kitty graphics query action
		if strings.HasPrefix(s, "G") {
			ctl, _, _ := strings.Cut(s[1:], ";")
			for _, kv := range strings.Split(ctl, ",") {
				if kv == "a=q" {
					return true
				}
			}
		}
	}
	return false
}

// Facts the outer terminal knows and the daemon cannot.
type Facts struct {
	Fg, Bg, Cursor string         `json:",omitempty"` // "rrggbb"
	Palette        map[int]string `json:",omitempty"` // index -> "rrggbb", 0..15
	CellW, CellH   int            `json:",omitempty"`
	Kitty          bool           // kitty graphics query answered OK
	Version        string         `json:",omitempty"`
}

var outer *Facts // last attached client's facts; guarded by pmu

func rgb(s string) *ghostty.ColorRGB {
	v, err := strconv.ParseUint(s, 16, 32)
	if err != nil || len(s) != 6 {
		return nil
	}
	return &ghostty.ColorRGB{R: uint8(v >> 16), G: uint8(v >> 8), B: uint8(v)}
}

// apply sets the facts on a pane's terminal. Caller holds p.mu.
func (p *Pane) apply(f *Facts) {
	if f == nil || p.term == nil {
		return
	}
	if c := rgb(f.Fg); c != nil {
		p.term.SetColorForeground(c)
	}
	if c := rgb(f.Bg); c != nil {
		p.term.SetColorBackground(c)
	}
	if c := rgb(f.Cursor); c != nil {
		p.term.SetColorCursor(c)
	}
	if len(f.Palette) > 0 {
		pal := ghostty.DefaultPalette()
		for i, h := range f.Palette {
			if c := rgb(h); c != nil && i >= 0 && i < len(pal) {
				pal[i] = *c
			}
		}
		p.term.SetColorPalette(&pal)
	}
	if f.CellW > 0 && f.CellH > 0 {
		p.cellW, p.cellH = f.CellW, f.CellH
		p.term.Resize(uint16(p.cols), uint16(p.rows), uint32(f.CellW), uint32(f.CellH))
	}
}

// askOuter queries the terminal on stdin/stdout once, in raw mode, and parses
// the replies. DA1 goes last: every terminal answers it, so its reply marks
// the end. Gives up after 600 ms.
func askOuter() *Facts {
	q := "\x1b]10;?\x1b\\\x1b]11;?\x1b\\\x1b]12;?\x1b\\"
	for i := 0; i < 16; i++ {
		q += fmt.Sprintf("\x1b]4;%d;?\x1b\\", i)
	}
	q += "\x1b[16t\x1b[>q\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c"
	os.Stdout.WriteString(q)
	got := []byte{}
	end := time.Now().Add(600 * time.Millisecond)
	da := regexp.MustCompile("\x1b\\[\\?[0-9;]*c")
	b := make([]byte, 4096)
	for !da.Match(got) && time.Now().Before(end) {
		// select() with a timeout, so no reader is left behind to eat keys
		var rs syscall.FdSet
		rs.Bits[0] = 1
		tv := syscall.NsecToTimeval(int64(time.Until(end)))
		if err := syscall.Select(1, &rs, nil, nil, &tv); err != nil || rs.Bits[0]&1 == 0 {
			continue
		}
		n, err := syscall.Read(0, b)
		if err != nil || n <= 0 {
			break
		}
		got = append(got, b[:n]...)
	}
	return parseFacts(string(got))
}

func hex16(s string) string { // "rgb:c7f1/c7f1/c7f1" -> "c7c7c7"
	s = strings.TrimPrefix(s, "rgb:")
	parts := strings.Split(s, "/")
	if len(parts) != 3 {
		return ""
	}
	out := ""
	for _, p := range parts {
		if len(p) < 2 {
			return ""
		}
		out += p[:2]
	}
	return out
}

func parseFacts(r string) *Facts {
	f := &Facts{Palette: map[int]string{}}
	for _, seq := range strings.Split(r, "\x1b") {
		seq = strings.TrimSuffix(strings.TrimSuffix(seq, "\x07"), "\\")
		switch {
		case strings.HasPrefix(seq, "]10;"):
			f.Fg = hex16(seq[4:])
		case strings.HasPrefix(seq, "]11;"):
			f.Bg = hex16(seq[4:])
		case strings.HasPrefix(seq, "]12;"):
			f.Cursor = hex16(seq[4:])
		case strings.HasPrefix(seq, "]4;"):
			a := strings.SplitN(seq[3:], ";", 2)
			if len(a) == 2 {
				if i, err := strconv.Atoi(a[0]); err == nil {
					f.Palette[i] = hex16(a[1])
				}
			}
		case strings.HasPrefix(seq, "[6;") && strings.HasSuffix(seq, "t"):
			a := strings.Split(strings.TrimSuffix(seq[3:], "t"), ";")
			if len(a) == 2 {
				f.CellH, _ = strconv.Atoi(a[0])
				f.CellW, _ = strconv.Atoi(a[1])
			}
		case strings.HasPrefix(seq, "P>|"):
			f.Version = seq[3:]
		case strings.HasPrefix(seq, "_Gi=31;"):
			f.Kitty = strings.HasPrefix(seq[7:], "OK")
		}
	}
	return f
}

package main

// The input re-encoder. The UI client puts the OUTER terminal in the richest
// input mode it has (kitty keyboard flag 1, else modifyOtherKeys 2; bracketed
// paste; SGR any-motion mouse; focus events). decoder turns what arrives into
// key, paste, mouse and focus events. Each event is then encoded again for
// ONE pane with libghostty-vt's own encoders, set from that pane's mirror
// terminal, so the pane gets exactly what Ghostty would send it for the modes
// its program asked for (legacy or kitty flags, paste brackets, mouse mode).
// Replies to the client's own queries (kitty flags, DA1) are swallowed here
// and never reach a pane.

import (
	"strconv"
	"strings"
	"time"
	"unicode/utf8"

	ghostty "go.mitchellh.com/libghostty"
)

type evKind int

const (
	evKey evKind = iota
	evPaste
	evMouse
	evFocus
)

type inEv struct {
	kind evKind
	// key
	key  ghostty.Key
	mods ghostty.Mods
	text string // text the key produces (unmodified by ctrl/alt), "" for functional keys
	cp   rune   // unshifted codepoint, 0 for functional keys
	// paste
	paste []byte
	// mouse (SGR fields, 0-based cell)
	mb      int
	mx, my  int
	release bool
	// focus
	in bool
}

type decoder struct {
	buf     []byte
	inPaste bool
	pasteAt time.Time // when the open paste started
	kitty   bool      // outer answered CSI ? u
	gotDA   bool      // outer answered DA1
}

var csiTilde = map[int]ghostty.Key{1: ghostty.KeyHome, 2: ghostty.KeyInsert, 3: ghostty.KeyDelete, 4: ghostty.KeyEnd,
	5: ghostty.KeyPageUp, 6: ghostty.KeyPageDown, 7: ghostty.KeyHome, 8: ghostty.KeyEnd, 11: ghostty.KeyF1, 12: ghostty.KeyF2,
	13: ghostty.KeyF3, 14: ghostty.KeyF4, 15: ghostty.KeyF5, 17: ghostty.KeyF6, 18: ghostty.KeyF7, 19: ghostty.KeyF8,
	20: ghostty.KeyF9, 21: ghostty.KeyF10, 23: ghostty.KeyF11, 24: ghostty.KeyF12}
var csiFinal = map[byte]ghostty.Key{'A': ghostty.KeyArrowUp, 'B': ghostty.KeyArrowDown, 'C': ghostty.KeyArrowRight,
	'D': ghostty.KeyArrowLeft, 'H': ghostty.KeyHome, 'F': ghostty.KeyEnd, 'P': ghostty.KeyF1, 'Q': ghostty.KeyF2,
	'R': ghostty.KeyF3, 'S': ghostty.KeyF4}
var punct = map[rune]ghostty.Key{'`': ghostty.KeyBackquote, '-': ghostty.KeyMinus, '=': ghostty.KeyEqual,
	'[': ghostty.KeyBracketLeft, ']': ghostty.KeyBracketRight, '\\': ghostty.KeyBackslash, ';': ghostty.KeySemicolon,
	'\'': ghostty.KeyQuote, ',': ghostty.KeyComma, '.': ghostty.KeyPeriod, '/': ghostty.KeySlash, ' ': ghostty.KeySpace}

// keyFromCP: a key event for a codepoint (kitty CSI u, modifyOtherKeys, or plain text).
func keyFromCP(cp rune, mods ghostty.Mods) inEv {
	e := inEv{kind: evKey, mods: mods}
	switch cp {
	case 13:
		e.key = ghostty.KeyEnter
		return e
	case 9:
		e.key = ghostty.KeyTab
		return e
	case 127, 8:
		e.key = ghostty.KeyBackspace
		return e
	case 27:
		e.key = ghostty.KeyEscape
		return e
	}
	lc := cp
	if cp >= 'A' && cp <= 'Z' {
		lc = cp + 32
		e.mods |= ghostty.ModShift
	}
	e.cp, e.text = lc, string(cp)
	switch {
	case lc >= 'a' && lc <= 'z':
		e.key = ghostty.KeyA + ghostty.Key(lc-'a')
	case lc >= '0' && lc <= '9':
		e.key = ghostty.KeyDigit0 + ghostty.Key(lc-'0')
	default:
		if k, ok := punct[lc]; ok {
			e.key = k
		} else {
			e.key = ghostty.KeyUnidentified
		}
	}
	return e
}

// xmods: xterm/kitty modifier parameter (1 + bits) to ghostty mods.
func xmods(p string) ghostty.Mods {
	n, _ := strconv.Atoi(strings.SplitN(p, ":", 2)[0])
	n--
	var m ghostty.Mods
	if n&1 != 0 {
		m |= ghostty.ModShift
	}
	if n&2 != 0 {
		m |= ghostty.ModAlt
	}
	if n&4 != 0 {
		m |= ghostty.ModCtrl
	}
	if n&8 != 0 {
		m |= ghostty.ModSuper
	}
	return m
}

// feed decodes as much as it can; an incomplete sequence stays buffered.
//
// A paste start with no end for 2 s is closed by force, so a lost paste-end
// cannot swallow every later key; and a partial sequence that grows past
// 4 KiB is dropped, so garbage cannot grow the buffer without bound.
func (d *decoder) feed(b []byte) []inEv {
	var out []inEv
	if d.inPaste && (time.Since(d.pasteAt) > 2*time.Second || len(d.buf) > 16<<20) {
		out = append(out, inEv{kind: evPaste, paste: d.buf})
		d.buf, d.inPaste = nil, false
	}
	if !d.inPaste && len(d.buf) > 4096 {
		d.buf = nil
	}
	d.buf = append(d.buf, b...)
	for len(d.buf) > 0 {
		if d.inPaste {
			i := strings.Index(string(d.buf), "\x1b[201~")
			if i < 0 {
				return out
			}
			out = append(out, inEv{kind: evPaste, paste: append([]byte(nil), d.buf[:i]...)})
			d.buf, d.inPaste = d.buf[i+6:], false
			continue
		}
		ev, n, ok := d.one(d.buf)
		if n == 0 { // incomplete
			return out
		}
		d.buf = d.buf[n:]
		if ok {
			out = append(out, ev...)
		}
	}
	return out
}

// flush: called after a short quiet time; a lone ESC is the Escape key.
func (d *decoder) flush() []inEv {
	if len(d.buf) == 0 || d.inPaste {
		return nil
	}
	b := d.buf
	d.buf = nil
	out := []inEv{keyFromCP(27, 0)}
	if len(b) > 1 {
		out = append(out, d.feed(b[1:])...)
	}
	return out
}

// one decodes one event at the start of b. n == 0 means "need more bytes".
func (d *decoder) one(b []byte) ([]inEv, int, bool) {
	c := b[0]
	if c != 0x1b {
		switch {
		case c == 0x0d:
			return []inEv{keyFromCP(13, 0)}, 1, true
		case c == 0x09:
			return []inEv{keyFromCP(9, 0)}, 1, true
		case c == 0x7f:
			return []inEv{keyFromCP(127, 0)}, 1, true
		case c == 0:
			return []inEv{keyFromCP(' ', ghostty.ModCtrl)}, 1, true
		case c >= 1 && c <= 26: // ctrl-letter (legacy; ctrl-h is 0x08)
			return []inEv{keyFromCP(rune('a'+c-1), ghostty.ModCtrl)}, 1, true
		case c >= 28 && c <= 31:
			return []inEv{keyFromCP(rune("\\]^/"[c-28]), ghostty.ModCtrl)}, 1, true
		}
		if !utf8.FullRune(b) {
			return nil, 0, false
		}
		r, n := utf8.DecodeRune(b)
		return []inEv{keyFromCP(r, 0)}, n, true
	}
	if len(b) < 2 {
		return nil, 0, false
	}
	switch b[1] {
	case '[':
		// CSI: parameters 0x30-0x3f, intermediates 0x20-0x2f, final 0x40-0x7e.
		i := 2
		for i < len(b) && b[i] >= 0x20 && b[i] <= 0x3f {
			i++
		}
		if i >= len(b) {
			return nil, 0, false
		}
		params, final := string(b[2:i]), b[i]
		n := i + 1
		return d.csi(params, final), n, true
	case 'O':
		if len(b) < 3 {
			return nil, 0, false
		}
		if k, ok := csiFinal[b[2]]; ok {
			return []inEv{{kind: evKey, key: k}}, 3, true
		}
		return nil, 3, false
	}
	// ESC + key: alt in legacy encoding.
	ev, n, ok := d.one(b[1:])
	if n == 0 {
		return nil, 0, false
	}
	for i := range ev {
		ev[i].mods |= ghostty.ModAlt
	}
	return ev, n + 1, ok
}

func (d *decoder) csi(params string, final byte) []inEv {
	switch {
	case params == "200" && final == '~':
		d.inPaste, d.pasteAt = true, time.Now()
		return nil
	case strings.HasPrefix(params, "<") && (final == 'M' || final == 'm'):
		f := strings.Split(params[1:], ";")
		if len(f) != 3 {
			return nil
		}
		b, _ := strconv.Atoi(f[0])
		x, _ := strconv.Atoi(f[1])
		y, _ := strconv.Atoi(f[2])
		return []inEv{{kind: evMouse, mb: b, mx: x - 1, my: y - 1, release: final == 'm'}}
	case params == "" && (final == 'I' || final == 'O'):
		return []inEv{{kind: evFocus, in: final == 'I'}}
	case strings.HasPrefix(params, "?") && final == 'u': // our kitty query's answer
		d.kitty = true
		return nil
	case strings.HasPrefix(params, "?") && final == 'c': // our DA1 query's answer
		d.gotDA = true
		return nil
	case strings.HasPrefix(params, "?") || strings.HasPrefix(params, ">"):
		return nil // any other reply to a query: never forward as input
	}
	f := strings.Split(params, ";")
	mods := ghostty.Mods(0)
	if len(f) > 1 {
		mods = xmods(f[1])
	}
	switch final {
	case 'u': // kitty: code[:shifted[:base]];mods[:event];text
		code, _ := strconv.Atoi(strings.SplitN(f[0], ":", 2)[0])
		if len(f) > 1 && strings.Contains(f[1], ":3") {
			return nil // key release (only with flag 2, which we do not ask for)
		}
		return []inEv{keyFromCP(rune(code), mods)}
	case '~':
		n, _ := strconv.Atoi(f[0])
		if n == 27 && len(f) == 3 { // modifyOtherKeys: 27;mods;code~
			code, _ := strconv.Atoi(f[2])
			return []inEv{keyFromCP(rune(code), mods)}
		}
		if k, ok := csiTilde[n]; ok {
			return []inEv{{kind: evKey, key: k, mods: mods}}
		}
	case 'Z':
		return []inEv{{kind: evKey, key: ghostty.KeyTab, mods: ghostty.ModShift}}
	default:
		if k, ok := csiFinal[final]; ok {
			return []inEv{{kind: evKey, key: k, mods: mods}}
		}
	}
	return nil
}

// encodeFor: a key event as the pane's program expects it, from its modes.
func encodeFor(t *ghostty.Terminal, e inEv) []byte {
	ev, err := ghostty.NewKeyEvent()
	if err != nil {
		return nil
	}
	defer ev.Close()
	ev.SetAction(ghostty.KeyActionPress)
	ev.SetKey(e.key)
	ev.SetMods(e.mods)
	if e.text != "" {
		ev.SetUTF8(e.text)
		if e.mods&ghostty.ModShift != 0 && e.text != strings.ToLower(e.text) {
			ev.SetConsumedMods(ghostty.ModShift) // shift made the capital
		}
	}
	if e.cp != 0 {
		ev.SetUnshiftedCodepoint(e.cp)
	}
	enc, err := ghostty.NewKeyEncoder()
	if err != nil {
		return nil
	}
	defer enc.Close()
	enc.SetFromTerminal(t)
	enc.SetOptionAsAlt(ghostty.OptionAsAltTrue)
	b, _ := enc.Encode(ev)
	return b
}

// encodeMouse: an SGR mouse event re-encoded for a pane, at (x, y) inside it.
func encodeMouse(t *ghostty.Terminal, e inEv, x, y, w, h int, anyPressed bool) []byte {
	ev, err := ghostty.NewMouseEvent()
	if err != nil {
		return nil
	}
	defer ev.Close()
	var mods ghostty.Mods
	if e.mb&4 != 0 {
		mods |= ghostty.ModShift
	}
	if e.mb&8 != 0 {
		mods |= ghostty.ModAlt
	}
	if e.mb&16 != 0 {
		mods |= ghostty.ModCtrl
	}
	ev.SetMods(mods)
	btn := e.mb & 3
	switch {
	case e.mb&64 != 0:
		ev.SetAction(ghostty.MouseActionPress)
		ev.SetButton([]ghostty.MouseButton{ghostty.MouseButtonFour, ghostty.MouseButtonFive, ghostty.MouseButtonSix, ghostty.MouseButtonSeven}[btn])
	case e.mb&32 != 0:
		ev.SetAction(ghostty.MouseActionMotion)
		if btn == 3 {
			ev.ClearButton()
		} else {
			ev.SetButton([]ghostty.MouseButton{ghostty.MouseButtonLeft, ghostty.MouseButtonMiddle, ghostty.MouseButtonRight}[btn])
		}
	default:
		if e.release {
			ev.SetAction(ghostty.MouseActionRelease)
		} else {
			ev.SetAction(ghostty.MouseActionPress)
		}
		if btn < 3 {
			ev.SetButton([]ghostty.MouseButton{ghostty.MouseButtonLeft, ghostty.MouseButtonMiddle, ghostty.MouseButtonRight}[btn])
		}
	}
	ev.SetPosition(ghostty.MousePosition{X: float32(x*8 + 4), Y: float32(y*16 + 8)})
	enc, err := ghostty.NewMouseEncoder()
	if err != nil {
		return nil
	}
	defer enc.Close()
	enc.SetFromTerminal(t)
	enc.SetSize(ghostty.MouseEncoderSize{ScreenWidth: uint32(w * 8), ScreenHeight: uint32(h * 16), CellWidth: 8, CellHeight: 16})
	enc.SetAnyButtonPressed(anyPressed)
	b, _ := enc.Encode(ev)
	return b
}

package main

// Named keys encoded with libghostty-vt's key encoder using a terminal's
// current modes (kitty keyboard flags, cursor-key mode, ...). Used by the
// "key" op (an agent's send-keys) and by the composing client.

import (
	"fmt"
	"strings"

	ghostty "go.mitchellh.com/libghostty"
)

var keyNames = map[string]ghostty.Key{
	"Enter": ghostty.KeyEnter, "Tab": ghostty.KeyTab, "Escape": ghostty.KeyEscape,
	"Backspace": ghostty.KeyBackspace, "Up": ghostty.KeyArrowUp, "Down": ghostty.KeyArrowDown,
	"Left": ghostty.KeyArrowLeft, "Right": ghostty.KeyArrowRight, "Space": ghostty.KeySpace,
	"Home": ghostty.KeyHome, "End": ghostty.KeyEnd, "PageUp": ghostty.KeyPageUp, "PageDown": ghostty.KeyPageDown,
	"Backslash": ghostty.KeyBackslash,
}

// encodeKey: "C-c", "S-Enter", "M-x", "Up", "a". Letters map to KeyA..KeyZ.
func encodeKey(t *ghostty.Terminal, spec string) ([]byte, error) {
	var mods ghostty.Mods
	for len(spec) > 2 && spec[1] == '-' {
		switch spec[0] {
		case 'C':
			mods |= ghostty.ModCtrl
		case 'S':
			mods |= ghostty.ModShift
		case 'M':
			mods |= ghostty.ModAlt
		}
		spec = spec[2:]
	}
	ev, err := ghostty.NewKeyEvent()
	if err != nil {
		return nil, err
	}
	defer ev.Close()
	ev.SetAction(ghostty.KeyActionPress)
	ev.SetMods(mods)
	if k, ok := keyNames[spec]; ok {
		ev.SetKey(k)
		if cp, ok := map[string]rune{"Space": ' ', "Backslash": '\\'}[spec]; ok {
			ev.SetUnshiftedCodepoint(cp)
			if mods&ghostty.ModCtrl == 0 {
				ev.SetUTF8(string(cp))
			}
		}
	} else if len(spec) == 1 && spec[0] >= 'a' && spec[0] <= 'z' {
		ev.SetKey(ghostty.KeyA + ghostty.Key(spec[0]-'a'))
		ev.SetUnshiftedCodepoint(rune(spec[0]))
		if mods&ghostty.ModShift != 0 {
			ev.SetUTF8(strings.ToUpper(spec))
		} else if mods&ghostty.ModCtrl == 0 {
			ev.SetUTF8(spec)
		}
	} else {
		return nil, fmt.Errorf("unknown key %q", spec)
	}
	enc, err := ghostty.NewKeyEncoder()
	if err != nil {
		return nil, err
	}
	defer enc.Close()
	enc.SetFromTerminal(t)
	return enc.Encode(ev)
}

// modeSummary: the input-related modes a terminal has on.
func modeSummary(t *ghostty.Terminal) string {
	var on []string
	for name, m := range map[string]ghostty.Mode{"paste2004": ghostty.ModeBracketedPaste,
		"mouse1000": ghostty.ModeMouseEventNormal, "mouse1002": ghostty.ModeMouseEventButton,
		"mouse1003": ghostty.ModeMouseEventAny, "sgr1006": ghostty.ModeMouseFormatSGR,
		"focus1004": ghostty.ModeFocusEvent, "altscreen1049": ghostty.ModeAltScreenSaveCursorClearEnter} {
		if v, _ := t.Mode(m); v {
			on = append(on, name)
		}
	}
	f, _ := t.KittyKeyboardFlags()
	return fmt.Sprintf("%v kitty=%d", on, f)
}

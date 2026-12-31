package main

// Ghostty 1.3 layer: its AppleScript dictionary (new window, new tab, split,
// focus, terminal ids). Views are "ghostty:<terminal id>", recorded by us.

import (
	"fmt"
	"strings"
)

func ghosttyOpen(gs []tabGroup) (string, error) {
	if len(gs) == 0 {
		return "no panes", fmt.Errorf("nothing to open")
	}
	var b strings.Builder
	b.WriteString("tell application \"Ghostty\"\nset ids to {}\n")
	for ti, g := range gs {
		for pi, p := range g.panes {
			fmt.Fprintf(&b, "set cfg to new surface configuration\nset command of cfg to %s\n", q(attachCmd(p.ID)))
			switch {
			case ti == 0 && pi == 0:
				b.WriteString("set w to new window with configuration cfg\nset s to focused terminal of selected tab of w\n")
			case pi == 0:
				b.WriteString("set t to new tab in w with configuration cfg\nset s to focused terminal of t\n")
			case p.Split == "down":
				b.WriteString("set s to split s direction down with configuration cfg\n")
			default:
				b.WriteString("set s to split s direction right with configuration cfg\n")
			}
			fmt.Fprintf(&b, "set end of ids to \"%d=\" & (id of s)\n", p.ID)
		}
	}
	b.WriteString("set AppleScript's text item delimiters to \",\"\nreturn (id of w) & \" \" & (ids as text)\nend tell")
	out, err := osa(b.String())
	if err != nil {
		return out, err
	}
	// Record which Ghostty terminal shows which pane, for amux focus.
	f := strings.Fields(out)
	if len(f) == 2 {
		for _, kv := range strings.Split(f[1], ",") {
			var id int
			var tid string
			if n, _ := fmt.Sscanf(strings.Replace(kv, "=", " ", 1), "%d %s", &id, &tid); n == 2 {
				must(Req{Op: "view", ID: id, A: 1, View: "ghostty:" + tid})
			}
		}
	}
	return out, nil
}

func ghosttyFocus(views []string) (string, error) {
	for _, v := range views {
		if !strings.HasPrefix(v, "ghostty:") {
			continue
		}
		out, err := osa(`tell application "Ghostty"
if not (exists terminal id ` + q(v[8:]) + `) then return "gone"
focus terminal id ` + q(v[8:]) + `
return "ok"
end tell`)
		if out == "ok" {
			return out, err
		}
	}
	return "none", nil
}

// ghosttyHere: right after a native split the new terminal is the focused
// one of the front window's selected tab (a race if the owner clicks away
// within a few hundred ms). Its tab mates tell us the daemon tab.
func ghosttyHere() (string, string) {
	out, _ := osa(`tell application "Ghostty"
set t to selected tab of front window
set mine to id of focused terminal of t
set ts to {}
repeat with x in terminals of t
if id of x is not mine then set end of ts to "ghostty:" & (id of x)
end repeat
set AppleScript's text item delimiters to ","
return mine & " " & (ts as text)
end tell`)
	f := strings.SplitN(out, " ", 2)
	if len(f) < 2 {
		return "", ""
	}
	return tabOfViews(strings.Split(f[1], ",")), "ghostty:" + f[0]
}

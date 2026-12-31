package main

// iTerm2 layer: AppleScript only (no Python API needed).

import (
	"fmt"
	"os"
	"strings"
)

func itermProfile() string {
	if p := os.Getenv("AMUX_ITERM_PROFILE"); p != "" {
		return "profile " + q(p)
	}
	return "default profile"
}

func itermOpen(gs []tabGroup) (string, error) {
	if len(gs) == 0 {
		return "no panes", fmt.Errorf("nothing to open")
	}
	pr := itermProfile()
	var b strings.Builder
	b.WriteString("tell application \"iTerm2\"\n")
	for ti, g := range gs {
		for pi, p := range g.panes {
			c := q(attachCmd(p.ID))
			switch {
			case ti == 0 && pi == 0:
				fmt.Fprintf(&b, "set w to (create window with %s command %s)\nset s to current session of current tab of w\n", pr, c)
			case pi == 0:
				fmt.Fprintf(&b, "tell w to set t to (create tab with %s command %s)\nset s to current session of t\n", pr, c)
			case p.Split == "down":
				fmt.Fprintf(&b, "tell s to set s to (split horizontally with %s command %s)\n", pr, c)
			default:
				fmt.Fprintf(&b, "tell s to set s to (split vertically with %s command %s)\n", pr, c)
			}
		}
	}
	b.WriteString("return id of w\nend tell")
	return osa(b.String())
}

func itermFocus(views []string) (string, error) {
	var ttys []string
	for _, v := range views {
		if strings.HasPrefix(v, "tty:") {
			ttys = append(ttys, q(v[4:]))
		}
	}
	if len(ttys) == 0 {
		return "none", nil
	}
	return osa(`tell application "iTerm2"
set want to {` + strings.Join(ttys, ",") + `}
repeat with w in windows
repeat with t in tabs of w
repeat with s in sessions of t
if want contains (tty of s) then
select w
tell t to select
tell s to select
activate
return "ok"
end if
end repeat
end repeat
end repeat
return "none"
end tell`)
}

// itermHere finds the tab this new session sits in and the daemon tab of the
// panes next to it.
func itermHere() string {
	me := ttyName()
	out, _ := osa(`tell application "iTerm2"
repeat with w in windows
repeat with t in tabs of w
set ts to {}
set found to false
repeat with s in sessions of t
if tty of s is ` + q(me) + ` then
set found to true
else
set end of ts to "tty:" & (tty of s)
end if
end repeat
if found then
set AppleScript's text item delimiters to ","
return ts as text
end if
end repeat
end repeat
return ""
end tell`)
	if t := tabOfViews(strings.Split(out, ",")); t != "" {
		return t
	}
	return ""
}

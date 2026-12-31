package main

// exportLog turns the daily-use log (commands and state changes, never pane
// output or typed text) into a workflow that replays the session with fake
// programs: every program becomes a fake agent, and every status the real
// agent reported becomes a "status" step that makes the fake report the
// same. The invariants then judge the replay without anyone writing an
// expectation.

import (
	"bufio"
	"encoding/json"
	"fmt"
	"os"
	"strings"
)

func exportLog(path string) string {
	f, err := os.Open(path)
	if err != nil {
		return "# " + err.Error() + "\n"
	}
	defer f.Close()
	var b strings.Builder
	fmt.Fprintf(&b, "# exported from %s\nref: own\n", path)
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	for sc.Scan() {
		var e struct {
			Cmd, Ev, Pane, State, Kind, Key, Text string
			Bytes                                 int
			Req                                   Req
		}
		if json.Unmarshal(sc.Bytes(), &e) != nil {
			continue
		}
		r := e.Req
		session := func() string {
			for i := 0; i+1 < len(r.Argv); i++ {
				if r.Argv[i] == "--session-id" {
					return " --session-id " + r.Argv[i+1]
				}
			}
			return ""
		}
		switch {
		case e.Ev == "status":
			fmt.Fprintf(&b, "status %s %s %s\n", e.Pane, e.State, e.Kind)
		case e.Ev == "exit":
			fmt.Fprintf(&b, "# pane %s ended\n", e.Pane)
		case e.Cmd == "newtab":
			fmt.Fprintf(&b, "newtab %s fake agent%s\n", r.Name, session())
		case e.Cmd == "split":
			fmt.Fprintf(&b, "split %s %s %s fake agent%s\n", r.Pane, string(r.Data), r.Name, session())
		case e.Cmd == "kill" || e.Cmd == "focus":
			fmt.Fprintf(&b, "%s %s\n", e.Cmd, r.Pane)
		case e.Cmd == "tab":
			if r.A > 0 {
				fmt.Fprintf(&b, "tab %d\n", r.A)
			} else {
				fmt.Fprintf(&b, "tab %+d\n", r.B)
			}
		case e.Cmd == "ui-size":
			fmt.Fprintf(&b, "size %d %d\n", r.Cols, r.Rows)
		case e.Cmd == "attach" || e.Cmd == "detach":
			b.WriteString(e.Cmd + "\n")
		case e.Cmd == "binding":
			k := e.Key
			if e.Text == "" && k == "a" {
				k = "C-a"
			} else if e.Text != "" {
				k = e.Text
			}
			fmt.Fprintf(&b, "keys C-a %s\n", k)
		case e.Cmd == "input" || e.Cmd == "send" || e.Cmd == "paste":
			fmt.Fprintf(&b, "# %s of %d bytes, not recorded\n", e.Cmd, e.Bytes)
		}
	}
	return b.String()
}

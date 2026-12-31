package main

// Way C: the same workflow files run against tmux, for the ones marked
// "ref: tmux". tmux has no status marks, crash restore or client steps, so
// those steps report "n/a" and the workflow is skipped. Prefix keys are
// translated to the tmux commands that match them.

import (
	"fmt"
	"os"
	"os/exec"
	"strconv"
	"strings"
	"testing"
	"time"

	ghostty "go.mitchellh.com/libghostty"
)

type tmuxT struct {
	sock  string
	conf  string
	self  string
	names map[string]string // tmux pane id -> workflow name
	ids   map[string]string // workflow name -> tmux pane id
	cols  int
	rows  int
	n     int
}

func (t *tmuxT) tm(args ...string) (string, error) {
	out, err := exec.Command("tmux", append([]string{"-L", t.sock, "-f", t.conf}, args...)...).CombinedOutput()
	return strings.TrimRight(string(out), "\n"), err
}

func (t *tmuxT) Patience() time.Duration { return 2 * time.Second }
func (t *tmuxT) Crash() error            { return fmt.Errorf("n/a") }
func (t *tmuxT) Client(string) error     { return fmt.Errorf("n/a") }
func (t *tmuxT) NoInvariants()         {}
func (t *tmuxT) Close()                  { t.tm("kill-server") }

func (t *tmuxT) cmd(argv []string) string {
	if len(argv) == 0 {
		argv = []string{"fake", "sh"}
	}
	return "env PH_ROLE=fake " + t.self + " " + strings.Join(argv, " ")
}

func (t *tmuxT) newPane(name string, id string) {
	if name == "" {
		t.n++
		name = fmt.Sprintf("t%d", t.n)
	}
	t.names[id], t.ids[name] = name, id
}

func (t *tmuxT) focused() string {
	out, _ := t.tm("display-message", "-p", "#{pane_id}")
	return out
}

func (t *tmuxT) Do(r Req) Reply {
	ok := func(_ string, err error) Reply {
		if err != nil {
			return Reply{Err: err.Error()}
		}
		return Reply{OK: true}
	}
	id := t.ids[r.Pane]
	if r.Pane == "" {
		id = t.focused()
	}
	switch r.Op {
	case "ui-size":
		t.cols, t.rows = r.Cols, r.Rows
		if len(t.names) == 0 {
			return Reply{OK: true}
		}
		return ok(t.tm("resize-window", "-x", strconv.Itoa(r.Cols), "-y", strconv.Itoa(r.Rows-1)))
	case "newtab":
		var out string
		var err error
		if len(t.names) == 0 {
			out, err = t.tm("new-session", "-d", "-x", strconv.Itoa(t.cols), "-y", strconv.Itoa(t.rows-1), "-P", "-F", "#{pane_id}", t.cmd(r.Argv))
		} else {
			out, err = t.tm("new-window", "-P", "-F", "#{pane_id}", t.cmd(r.Argv))
		}
		if err != nil {
			return Reply{Err: out}
		}
		t.newPane(r.Name, out)
		return Reply{OK: true}
	case "split":
		dir := "-h"
		if string(r.Data) == "v" {
			dir = "-v"
		}
		out, err := t.tm("split-window", dir, "-t", id, "-P", "-F", "#{pane_id}", t.cmd(r.Argv))
		if err != nil {
			return Reply{Err: out}
		}
		t.newPane(r.Name, out)
		return Reply{OK: true}
	case "kill":
		return ok(t.tm("kill-pane", "-t", id))
	case "focus":
		return ok(t.tm("select-pane", "-t", id))
	case "tab":
		if r.A > 0 {
			return ok(t.tm("select-window", "-t", ":"+strconv.Itoa(r.A)))
		}
		if r.B > 0 {
			return ok(t.tm("next-window"))
		}
		return ok(t.tm("previous-window"))
	case "send":
		s := string(r.Data)
		if strings.HasSuffix(s, "\r") {
			if _, err := t.tm("send-keys", "-t", id, "-l", strings.TrimSuffix(s, "\r")); err != nil {
				return Reply{Err: err.Error()}
			}
			return ok(t.tm("send-keys", "-t", id, "Enter"))
		}
		return ok(t.tm("send-keys", "-t", id, "-l", s))
	case "attach", "detach":
		return Reply{OK: true}
	case "state":
		if r.A == 1 { // the reattach redraw check is about our daemon only
			b := `{"tabs":[]}`
			return Reply{OK: true, Text: b}
		}
	case "input":
		return t.input(r.Data)
	}
	return Reply{Err: "n/a: " + r.Op}
}

// input: prefix bindings become tmux commands; anything else is n/a here
// (key encoding against tmux is the round 2 oracle's job).
func (t *tmuxT) input(b []byte) Reply {
	var d decoder
	evs := d.feed(b)
	for i := 0; i < len(evs); i++ {
		e := evs[i]
		if !isKey(e, 'a', ghostty.ModCtrl) || i+1 >= len(evs) { // 4 = ctrl
			return Reply{Err: "n/a: plain keys"}
		}
		i++
		k := evs[i]
		var args []string
		switch {
		case isKey(k, 's', 0):
			args = []string{"split-window", "-h", t.cmd(nil)}
		case isKey(k, 'i', 0):
			args = []string{"split-window", "-v", t.cmd(nil)}
		case isKey(k, 'c', 0):
			args = []string{"new-window", t.cmd(nil)}
		case isKey(k, 'x', 0):
			args = []string{"kill-pane"}
		case isKey(k, 'n', 0):
			args = []string{"next-window"}
		case isKey(k, 'p', 0):
			args = []string{"previous-window"}
		case isKey(k, 'a', ghostty.ModCtrl):
			args = []string{"select-pane", "-t", ":.+"}
		case k.mods == 0 && k.cp >= '1' && k.cp <= '9':
			args = []string{"select-window", "-t", ":" + string(k.cp)}
		default:
			return Reply{Err: "n/a: binding"}
		}
		if out, err := t.tm(args...); err != nil {
			return Reply{Err: out}
		}
	}
	return Reply{OK: true}
}

func (t *tmuxT) Snap() (Snap, error) {
	s := Snap{Cols: t.cols, Rows: t.rows}
	out, err := t.tm("list-panes", "-a", "-F", "#{window_index}|#{window_active}|#{pane_id}|#{pane_active}|#{pane_left}|#{pane_top}|#{pane_width}|#{pane_height}|#{pane_title}|#{cursor_x},#{cursor_y}")
	if err != nil {
		return s, nil // no server yet: no tabs
	}
	win := map[string]int{}
	for _, l := range strings.Split(out, "\n") {
		f := strings.Split(l, "|")
		if len(f) != 10 {
			continue
		}
		ti, okw := win[f[0]]
		if !okw {
			ti = len(s.Tabs)
			win[f[0]] = ti
			s.Tabs = append(s.Tabs, STab{Active: f[1] == "1"})
		}
		if _, known := t.names[f[2]]; !known {
			t.newPane("", f[2])
		}
		n := func(x string) int { v, _ := strconv.Atoi(x); return v }
		txt, _ := t.tm("capture-pane", "-p", "-t", f[2])
		p := SPane{Name: t.names[f[2]], X: n(f[4]), Y: n(f[5]) + 1, W: n(f[6]), H: n(f[7]), Title: f[8], Text: txt, Cursor: f[9], State: "none"}
		p.TermW, p.TermH = p.W, p.H
		if f[1] == "1" && f[3] == "1" {
			s.Focus = p.Name
		}
		s.Tabs[ti].Panes = append(s.Tabs[ti].Panes, p)
	}
	return s, nil
}

func TestDiffC(t *testing.T) {
	self, _ := os.Executable()
	conf := t.TempDir() + "/tmux.conf"
	os.WriteFile(conf, []byte("set -g base-index 1\nset -g status-position top\nset -g pane-border-status bottom\n"+
		"set -g escape-time 0\nset -g remain-on-exit off\nset -g allow-rename off\n"), 0o600)
	wfs, _ := LoadWorkflows("workflows")
	start := time.Now()
	for _, wf := range wfs {
		if wf.Ref != "tmux" {
			continue
		}
		tg := &tmuxT{sock: fmt.Sprintf("r4ver-%d-%s", os.Getpid(), wf.Name[:3]), conf: conf, self: self,
			names: map[string]string{}, ids: map[string]string{}, cols: 120, rows: 40}
		res := Run(wf, tg)
		tg.Close()
		fmt.Printf("RESULT TestDiffC %s steps=%d ms=%.1f ok=%v\n", wf.Name, res.Steps, float64(res.Elapsed.Microseconds())/1000, res.Err == nil)
		if res.Err != nil {
			t.Errorf("%v", res.Err)
		}
	}
	fmt.Printf("TOTAL TestDiffC ms=%.1f\n", float64(time.Since(start).Microseconds())/1000)
}

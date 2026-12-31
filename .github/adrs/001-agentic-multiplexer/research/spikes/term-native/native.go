package main

// Shared part of the terminal-native layer: group the daemon's panes into
// tabs, run AppleScript, and the commands open / focus / here / layout.

import (
	"context"
	"fmt"
	"os"
	"os/exec"
	"sort"
	"strings"
	"time"
)

type tabGroup struct {
	name  string
	panes []PaneInfo
}

// groups returns the live panes grouped by tab, tabs and panes in order.
func groups() []tabGroup {
	ps := must(Req{Op: "list"}).Panes
	sort.Slice(ps, func(i, j int) bool { return ps[i].Ord < ps[j].Ord })
	var out []tabGroup
	idx := map[string]int{}
	for _, p := range ps {
		if p.Exited {
			continue
		}
		i, ok := idx[p.Tab]
		if !ok {
			i = len(out)
			idx[p.Tab] = i
			out = append(out, tabGroup{name: p.Tab})
		}
		out[i].panes = append(out[i].panes, p)
	}
	return out
}

// attachCmd is the command a native split runs to show one pane.
func attachCmd(id int) string {
	self, _ := os.Executable()
	return fmt.Sprintf("/usr/bin/env AMUX_SOCK=%s %s attach %d", sockPath(), self, id)
}

func hereCmd() string {
	self, _ := os.Executable()
	return fmt.Sprintf("/usr/bin/env AMUX_SOCK=%s %s here", sockPath(), self)
}

func osa(script string) (string, error) {
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	out, err := exec.CommandContext(ctx, "osascript", "-e", script).CombinedOutput()
	return strings.TrimSpace(string(out)), err
}

func q(s string) string { return `"` + strings.ReplaceAll(strings.ReplaceAll(s, `\`, `\\`), `"`, `\"`) + `"` }

func termKind(a []string) (string, []string) {
	k := "iterm"
	if os.Getenv("TERM_PROGRAM") == "ghostty" {
		k = "ghostty"
	}
	if len(a) > 1 && a[0] == "-t" {
		k, a = a[1], a[2:]
	}
	return k, a
}

func nativeMain(cmd string, a []string) {
	kind, a := termKind(a)
	t0 := time.Now()
	switch cmd {
	case "open":
		var out string
		var err error
		if kind == "ghostty" {
			out, err = ghosttyOpen(groups())
		} else {
			out, err = itermOpen(groups())
		}
		if err != nil {
			die("amux open: %v: %s", err, out)
		}
		fmt.Printf("%s\n(opened in %d ms)\n", out, time.Since(t0).Milliseconds())
	case "focus":
		id := atoi(a[0])
		var p *PaneInfo
		for _, x := range must(Req{Op: "list"}).Panes {
			if x.ID == id {
				p = &x
			}
		}
		if p == nil {
			die("no such pane")
		}
		var out string
		var err error
		if kind == "ghostty" {
			out, err = ghosttyFocus(p.Views)
		} else {
			out, err = itermFocus(p.Views)
		}
		if err != nil || out != "ok" {
			die("amux focus: not shown in any open %s view (%v %s); run amux open", kind, err, out)
		}
		fmt.Printf("focused pane %d in %d ms\n", id, time.Since(t0).Milliseconds())
	case "close":
		if kind == "ghostty" {
			osa(`tell application "Ghostty" to close window id ` + q(a[0]))
		} else {
			osa(`tell application "iTerm2" to close (first window whose id is ` + a[0] + `)`)
		}
	case "here":
		here(kind)
	}
}

// here: the command a native split or tab runs when the owner makes one with
// the terminal's own shortcut. It makes a daemon pane in the folder the
// terminal started us in, joins the tab of its neighbours, and attaches.
func here(kind string) {
	cwd, _ := os.Getwd()
	shell := os.Getenv("AMUX_SHELL")
	if shell == "" {
		shell = "/bin/zsh -f"
	}
	var tab, view string
	if kind == "ghostty" {
		tab, view = ghosttyHere()
	} else {
		tab = itermHere()
	}
	id := must(Req{Op: "new", Cwd: cwd, Tab: tab, Split: "right", Argv: strings.Fields(shell)}).ID
	if view != "" {
		os.Setenv("AMUX_VIEW", view)
	}
	attach(id)
}

// tabOfViews maps native views (ttys or terminal ids) to the tab of the
// daemon pane they show; "" if none of them shows a pane.
func tabOfViews(views []string) string {
	for _, p := range must(Req{Op: "list"}).Panes {
		for _, v := range p.Views {
			for _, w := range views {
				if v == w {
					return p.Tab
				}
			}
		}
	}
	return ""
}

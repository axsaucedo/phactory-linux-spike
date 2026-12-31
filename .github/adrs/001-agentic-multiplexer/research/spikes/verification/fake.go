package main

// Fake programs for panes. Each is a small state machine: input bytes in,
// output bytes out. The same code runs two ways: inside the test process
// (fakeSpawner, no pty, no process) or as `ph fake <name>` on a real pty.
//
//   sh     a line shell: echoes what you type, prints a prompt with the
//          OSC 133;A mark. "agent --session-id S" turns it into an agent.
//   agent  reports OSC 7501 states on cue lines: work, ask (blocked on a
//          permission, then y approves), finish (done), fail (error),
//          quit (clears and returns to the shell), die (returns to the shell
//          without saying anything, like a crash or ctrl-c).
//   keys   asks for kitty keyboard flag 1 and bracketed paste, and prints
//          every input chunk it receives, escaped.
//   keylog like keys, but prints everything received so far as all=...
//   query  sends a DA1 query on start and prints the replies it gets.
// Every program sets its title to size=WxH so a test can see the size the
// program itself was given.

import (
	"fmt"
	"strconv"
	"strings"
)

type fakeProg struct {
	kind    string
	all     []byte // keylog: everything received so far
	session string
	line    []byte
	agent   bool
	cols    int
	rows    int
}

func osc7501(state, kind string) string {
	s := "\x1b]7501;state=" + state
	if kind != "" {
		s += ":kind=" + kind
	}
	return s + "\x1b\\"
}

func newFake(argv []string) *fakeProg {
	f := &fakeProg{kind: "sh"}
	if len(argv) > 1 {
		f.kind = argv[1]
	}
	for i := 2; i+1 < len(argv); i++ {
		if argv[i] == "--session-id" || argv[i] == "--resume" {
			f.session = argv[i+1]
		}
	}
	return f
}

func (f *fakeProg) title() string { return fmt.Sprintf("\x1b]2;size=%dx%d\x07", f.cols, f.rows) }

func (f *fakeProg) Start(cols, rows int, argv []string) string {
	f.cols, f.rows = cols, rows
	out := f.title()
	switch f.kind {
	case "agent":
		f.agent = true
		resumed := strings.Contains(strings.Join(argv, " "), "--resume")
		if resumed {
			out += "resumed " + f.session + "\r\n"
		} else {
			out += "agent " + f.session + " ready\r\n"
		}
		return out + osc7501("idle", "") + "> "
	case "keys", "keylog":
		return out + "\x1b[>1u\x1b[?2004hkeys ready\r\n"
	case "query":
		return out + "query\r\n\x1b[c"
	}
	return out + f.prompt()
}

func (f *fakeProg) prompt() string { return "\x1b]133;A\x07$ " }

func (f *fakeProg) Resize(cols, rows int) string {
	f.cols, f.rows = cols, rows
	return f.title()
}

// Input returns output and whether the program exits.
func (f *fakeProg) Input(b []byte) (string, bool) {
	if f.kind == "keylog" { // the whole input so far, however it was split into reads
		f.all = append(f.all, b...)
		return "all=" + strings.Trim(strconv.Quote(string(f.all)), "\"") + "\r\n", false
	}
	if f.kind == "keys" || f.kind == "query" {
		return "got " + strings.Trim(strconv.Quote(string(b)), "\"") + "\r\n", false
	}
	var out strings.Builder
	for _, c := range b {
		switch {
		case c == '\r' || c == '\n':
			out.WriteString("\r\n")
			s, exit := f.run(string(f.line))
			f.line = f.line[:0]
			out.WriteString(s)
			if exit {
				return out.String(), true
			}
		case c == 0x7f:
			if len(f.line) > 0 {
				f.line = f.line[:len(f.line)-1]
				out.WriteString("\b \b")
			}
		case c >= 0x20:
			f.line = append(f.line, c)
			out.WriteByte(c)
		}
	}
	return out.String(), false
}

func (f *fakeProg) run(line string) (string, bool) {
	w := strings.Fields(line)
	if !f.agent {
		switch {
		case len(w) == 0:
		case w[0] == "exit":
			return "", true
		case w[0] == "agent":
			f.agent = true
			if len(w) > 2 {
				f.session = w[2]
			}
			return "agent " + f.session + " ready\r\n" + osc7501("idle", "") + "> ", false
		case w[0] == "flood" && len(w) == 2:
			n, _ := strconv.Atoi(w[1])
			var b strings.Builder
			for i := 0; i < n; i++ {
				fmt.Fprintf(&b, "line %06d %s\r\n", i, strings.Repeat("x", 80))
			}
			return b.String() + "END\r\n" + f.prompt(), false
		case w[0] == "edit": // like an editor: alternate screen, cursor parked mid-screen
			return "\x1b[?1049h\x1b[2J\x1b[1;1H~ edit buffer\x1b[5;10Hline five\x1b[3;4H", false
		case w[0] == "echo":
			return strings.Join(w[1:], " ") + "\r\n" + f.prompt(), false
		default:
			return w[0] + ": not found\r\n" + f.prompt(), false
		}
		return f.prompt(), false
	}
	switch line {
	case "work":
		return osc7501("working", "") + "working...\r\n", false
	case "ask":
		return osc7501("blocked", "permission") + "Allow edit? [y/n] ", false
	case "y":
		return osc7501("working", "") + "approved\r\n", false
	case "finish":
		return osc7501("done", "") + "all done\r\n> ", false
	case "fail":
		return osc7501("error", "") + "failed\r\n> ", false
	case "quit":
		f.agent = false
		return osc7501("clear", "") + "bye\r\n" + f.prompt(), f.kind == "agent"
	case "die":
		f.agent = false
		return "^C\r\n" + f.prompt(), f.kind == "agent"
	}
	return "said: " + line + "\r\n> ", false
}

// fakeProc runs a fakeProg inside the test process. Output is queued on the
// core and fed before the current Do returns, so a test never waits.
type fakeProc struct {
	c    *Core
	id   int
	prog *fakeProg
	dead bool
}

func (p *fakeProc) emit(s string, exit bool) {
	for len(s) > 0 { // in pieces, as a pty read returns them
		b := []byte(s[:min(len(s), 4096)])
		s = s[len(b):]
		p.c.later(func() {
			if q := p.c.panes[p.id]; q != nil {
				p.c.feed(q, b)
			}
		})
	}
	if exit && !p.dead {
		p.dead = true
		p.c.later(func() { p.c.exited(p.id) })
	}
}

func (p *fakeProc) Write(b []byte) {
	if !p.dead {
		p.emit(p.prog.Input(b))
	}
}
func (p *fakeProc) Resize(cols, rows int) {
	if !p.dead {
		p.emit(p.prog.Resize(cols, rows), false)
	}
}
func (p *fakeProc) Kill() { p.dead = true }

func fakeSpawner(c *Core, id int, argv []string, cwd string, cols, rows int) (Proc, error) {
	if len(argv) == 0 || argv[0] != "fake" {
		return nil, fmt.Errorf("in-process runner only runs fake programs, not %v", argv)
	}
	p := &fakeProc{c: c, id: id, prog: newFake(argv)}
	p.emit(p.prog.Start(cols, rows, argv), false)
	return p, nil
}

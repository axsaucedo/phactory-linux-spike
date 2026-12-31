package main

// Workflows: plain-text scripts that run unchanged against any Target.
// A Target is "something that takes commands and shows its state": the core
// in this process (way B), the real daemon binary over its socket (way A), or
// tmux (way C). The whole interface is Do(Req), Snap(), and three lifecycle
// steps (crash, slow client, gone client).
//
// Lines:
//   size 120 40                 the client's window size
//   newtab A [argv...]          new tab with pane A (default program: fake sh)
//   split A h|v B [argv...]     split pane A, new pane B
//   kill A | focus A | tab 2 | tab +1
//   attach | detach | reattach  reattach also checks every pane redraws the same
//   keys C-a s S-Enter x ...    keys as the outer terminal sends them
//   paste "text"                a paste from the outer terminal
//   say A work                  type a line into pane A's program (a cue for fakes)
//   type A "raw\r"              raw bytes into pane A, as an agent's send-text
//   crash                       kill the daemon without warning, start it, restore
//   client slow | client gone   a client that stops reading, or vanishes
//   expect K=V K~=sub K!~=sub   wait until all hold, else fail with the state
// After every step the runner also checks invariants that hold in any state.

import (
	"encoding/json"
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
	"time"
)

type Target interface {
	Do(Req) Reply
	Snap() (Snap, error)
	Crash() error
	Client(kind string) error // "slow" or "gone"
	Close()
	Patience() time.Duration // how long expect waits for state to settle
}

type step struct {
	line int
	text string
	w    []string
}

type Workflow struct {
	Name  string
	Ref   string // "tmux" when tmux can do the same, else "own"
	Steps []step
}

func ParseWorkflow(name, src string) (*Workflow, error) {
	wf := &Workflow{Name: name, Ref: "own"}
	for i, l := range strings.Split(src, "\n") {
		l = strings.TrimSpace(l)
		if l == "" || l[0] == '#' {
			continue
		}
		if strings.HasPrefix(l, "ref:") {
			wf.Ref = strings.TrimSpace(l[4:])
			continue
		}
		w, err := fields(l)
		if err != nil {
			return nil, fmt.Errorf("%s:%d: %v", name, i+1, err)
		}
		wf.Steps = append(wf.Steps, step{i + 1, l, w})
	}
	return wf, nil
}

// fields splits on spaces, keeping "quoted strings" (Go escapes) whole.
func fields(l string) ([]string, error) {
	var out []string
	for {
		l = strings.TrimLeft(l, " ")
		if l == "" {
			return out, nil
		}
		sp, q := strings.IndexByte(l, ' '), strings.IndexByte(l, '"')
		if q >= 0 && (sp < 0 || q < sp) {
			qp, err := strconv.QuotedPrefix(l[q:])
			if err != nil {
				return nil, err
			}
			s, _ := strconv.Unquote(qp)
			out = append(out, l[:q]+s)
			l = l[q+len(qp):]
			continue
		}
		if sp < 0 {
			return append(out, l), nil
		}
		out, l = append(out, l[:sp]), l[sp+1:]
	}
}

// Failure is what a failed workflow reports: where, what, and the evidence.
type Failure struct {
	Workflow string
	Step     step
	Msg      string
	State    map[string]string
	Trail    []string
}

func (f *Failure) Error() string {
	var b strings.Builder
	fmt.Fprintf(&b, "workflow %q failed at line %d: %s\n  %s\n", f.Workflow, f.Step.line, f.Step.text, f.Msg)
	b.WriteString("  steps before it:\n")
	for _, t := range f.Trail {
		b.WriteString("    " + t + "\n")
	}
	b.WriteString("  state:\n")
	keys := make([]string, 0, len(f.State))
	for k := range f.State {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		v := f.State[k]
		if strings.HasSuffix(k, ".text") {
			v = "\n      | " + strings.ReplaceAll(lastLines(v, 6), "\n", "\n      | ")
		}
		fmt.Fprintf(&b, "    %s = %s\n", k, v)
	}
	return b.String()
}

func lastLines(s string, n int) string {
	l := strings.Split(strings.TrimRight(s, "\n"), "\n")
	return strings.Join(l[max(0, len(l)-n):], "\n")
}

// Flatten turns a snapshot into KEY=VALUE pairs, keyed by pane name.
func Flatten(s Snap) map[string]string {
	m := map[string]string{"tabs": strconv.Itoa(len(s.Tabs)), "focus": s.Focus, "clients": strconv.Itoa(s.Clients),
		"subs": strconv.Itoa(s.Subs), "unhandled": strconv.Itoa(s.Unhandled)}
	for i, t := range s.Tabs {
		var names []string
		for _, p := range t.Panes {
			names = append(names, p.Name)
			k := p.Name + "."
			m[k+"size"] = fmt.Sprintf("%dx%d", p.W, p.H)
			m[k+"pos"] = fmt.Sprintf("%d,%d", p.X, p.Y)
			m[k+"term"] = fmt.Sprintf("%dx%d", p.TermW, p.TermH)
			m[k+"prog"] = strings.TrimPrefix(p.Title, "size=")
			m[k+"state"] = p.State
			m[k+"kind"] = p.Kind
			m[k+"unseen"] = strconv.FormatBool(p.Unseen)
			m[k+"text"] = p.Text
			m[k+"cursor"] = p.Cursor
			m[k+"tab"] = strconv.Itoa(i + 1)
			if p.Redraw != "" {
				m[k+"redraw"] = p.Redraw
			}
		}
		n := strconv.Itoa(i + 1)
		m["tab."+n+".mark"] = t.Mark
		m["tab."+n+".panes"] = strings.Join(names, ",")
		if t.Active {
			m["active"] = n
		}
	}
	return m
}

// Invariants: things that must hold after any step of any workflow.
func Invariants(s Snap) []string {
	var bad []string
	act := 0
	for ti, t := range s.Tabs {
		if t.Active {
			act++
		}
		grid := make([][]bool, s.Rows)
		for y := range grid {
			grid[y] = make([]bool, s.Cols)
		}
		focusHere := false
		for _, p := range t.Panes {
			if p.Name == s.Focus && t.Active {
				focusHere = true
			}
			if p.W != p.TermW || p.H != p.TermH {
				bad = append(bad, fmt.Sprintf("pane %s has a %dx%d box but a %dx%d terminal", p.Name, p.W, p.H, p.TermW, p.TermH))
			}
			if pr := strings.TrimPrefix(p.Title, "size="); pr != p.Title && pr != fmt.Sprintf("%dx%d", p.W, p.H) {
				bad = append(bad, fmt.Sprintf("pane %s has a %dx%d box but its program was told %s", p.Name, p.W, p.H, pr))
			}
			if s.Clients > 0 && p.Name == s.Focus && p.Unseen {
				bad = append(bad, fmt.Sprintf("pane %s is in front of the owner but still marked unseen %s", p.Name, p.State))
			}
			h := p.H
			if len(t.Panes) > 1 {
				h++ // border row
			}
			for y := p.Y; y < p.Y+h; y++ {
				for x := p.X; x < p.X+p.W; x++ {
					if y < 0 || x < 0 || y >= s.Rows || x >= s.Cols {
						bad = append(bad, fmt.Sprintf("tab %d: pane %s goes outside the window at %d,%d", ti+1, p.Name, x, y))
						y, x = 1<<30, 1<<30
						break
					}
					if grid[y][x] {
						bad = append(bad, fmt.Sprintf("tab %d: pane %s overlaps another at %d,%d", ti+1, p.Name, x, y))
						y, x = 1<<30, 1<<30
						break
					}
					grid[y][x] = true
				}
			}
		}
		for y := 1; y < s.Rows && len(bad) == 0; y++ { // a gap is only allowed as a one-column divider
			for x := 0; x < s.Cols; x++ {
				if !grid[y][x] && !(x > 0 && x < s.Cols-1 && grid[y][x-1] && grid[y][x+1]) {
					bad = append(bad, fmt.Sprintf("tab %d: cell %d,%d belongs to no pane and is not a divider", ti+1, x, y))
					break
				}
			}
		}
		if t.Active && s.Focus != "" && !focusHere {
			bad = append(bad, fmt.Sprintf("focus %s is not in the active tab %d", s.Focus, ti+1))
		}
	}
	if len(s.Tabs) > 0 && act != 1 {
		bad = append(bad, fmt.Sprintf("%d active tabs", act))
	}
	return bad
}

// outerKey: bytes the outer terminal (Ghostty, kitty flag 1 set by our
// client) sends for a key spec such as C-a, S-Enter, M-1, Enter, N, x.
func outerKey(spec string) []byte {
	mods := 1
	for len(spec) > 2 && spec[1] == '-' {
		mods += map[byte]int{'S': 1, 'M': 2, 'C': 4}[spec[0]]
		spec = spec[2:]
	}
	named := map[string]int{"Enter": 13, "Tab": 9, "Escape": 27, "Backspace": 127, "Space": 32}
	cp, ok := named[spec]
	if !ok {
		cp = int([]rune(spec)[0])
	}
	if mods == 1 {
		if cp == 13 {
			return []byte("\r")
		}
		if cp == 27 {
			return []byte("\x1b[27u")
		}
		return []byte(string(rune(cp)))
	}
	return []byte(fmt.Sprintf("\x1b[%d;%du", cp, mods))
}

type Result struct {
	Name    string
	Err     error
	Elapsed time.Duration
	Steps   int
}

// Run executes a workflow against a target.
func Run(wf *Workflow, t Target) (res Result) {
	start := time.Now()
	res.Name = wf.Name
	var trail []string
	fail := func(st step, msg string) {
		s, _ := t.Snap()
		res.Err = &Failure{Workflow: wf.Name, Step: st, Msg: msg, State: relevant(Flatten(s), st), Trail: trail[max(0, len(trail)-6):]}
	}
	for _, st := range wf.Steps {
		res.Steps++
		if err := doStep(t, st, fail); err != "" {
			fail(st, err)
		}
		if res.Err != nil {
			break
		}
		if _, ref := t.(interface{ NoInvariants() }); ref {
			// a reference implementation is not held to our invariants
		} else if bad := settle(t, func(s Snap) []string { return Invariants(s) }); len(bad) > 0 {
			fail(st, "invariant broken after this step: "+strings.Join(bad, "; "))
			break
		}
		trail = append(trail, fmt.Sprintf("%d: %s", st.line, st.text))
	}
	res.Elapsed = time.Since(start)
	return res
}

// settle polls until check returns nothing or patience runs out. In process
// the first poll is final: state is already settled when Do returns.
func settle(t Target, check func(Snap) []string) []string {
	deadline := time.Now().Add(t.Patience())
	for {
		s, err := t.Snap()
		if err != nil {
			return []string{"cannot read state: " + err.Error()}
		}
		bad := check(s)
		if len(bad) == 0 || time.Now().After(deadline) {
			return bad
		}
		time.Sleep(2 * time.Millisecond)
	}
}

func relevant(m map[string]string, st step) map[string]string {
	out := map[string]string{}
	for k, v := range m {
		if !strings.Contains(k, ".") || strings.HasPrefix(k, "tab.") {
			out[k] = v
			continue
		}
		pane := strings.SplitN(k, ".", 2)[0]
		if strings.Contains(" "+st.text+" ", " "+pane) || strings.Contains(st.text, pane+".") || pane == m["focus"] {
			out[k] = v
		}
	}
	return out
}

func doStep(t Target, st step, fail func(step, string)) string {
	w := st.w
	arg := func(i int) string {
		if i < len(w) {
			return w[i]
		}
		return ""
	}
	do := func(r Req) string {
		if rep := t.Do(r); !rep.OK {
			return fmt.Sprintf("command %s failed: %s", r.Op, rep.Err)
		}
		return ""
	}
	switch w[0] {
	case "size":
		c, _ := strconv.Atoi(arg(1))
		r, _ := strconv.Atoi(arg(2))
		return do(Req{Op: "ui-size", Cols: c, Rows: r})
	case "newtab":
		return do(Req{Op: "newtab", Name: arg(1), Argv: w[min(2, len(w)):]})
	case "split":
		return do(Req{Op: "split", Pane: arg(1), Data: []byte(arg(2)), Name: arg(3), Argv: w[min(4, len(w)):]})
	case "kill":
		return do(Req{Op: "kill", Pane: arg(1)})
	case "focus":
		return do(Req{Op: "focus", Pane: arg(1)})
	case "tab":
		n, _ := strconv.Atoi(arg(1))
		if strings.HasPrefix(arg(1), "+") || strings.HasPrefix(arg(1), "-") {
			return do(Req{Op: "tab", B: n})
		}
		return do(Req{Op: "tab", A: n})
	case "attach", "detach":
		return do(Req{Op: w[0]})
	case "reattach":
		if e := do(Req{Op: "detach"}); e != "" {
			return e
		}
		if e := do(Req{Op: "attach"}); e != "" {
			return e
		}
		s, err := snapRedraw(t)
		if err != nil {
			return err.Error()
		}
		for _, tb := range s.Tabs {
			for _, p := range tb.Panes {
				if p.Redraw != "same" {
					return fmt.Sprintf("after reattach pane %s does not redraw the same: %s", p.Name, p.Redraw)
				}
			}
		}
	case "keys":
		var b []byte
		for _, k := range w[1:] {
			b = append(b, outerKey(k)...)
		}
		return do(Req{Op: "input", Data: b})
	case "outer": // raw bytes from the outer terminal (e.g. its replies to queries)
		return do(Req{Op: "input", Data: []byte(arg(1))})
	case "paste":
		return do(Req{Op: "input", Data: []byte("\x1b[200~" + arg(1) + "\x1b[201~")})
	case "say":
		return do(Req{Op: "send", Pane: arg(1), Data: []byte(strings.Join(w[2:], " ") + "\r")})
	case "status": // make the fake agent in pane A report a state, as a real one did
		cue := map[string]string{"working": "work", "blocked": "ask", "done": "finish", "error": "fail", "none": "quit"}[arg(2)]
		if cue == "" {
			return ""
		}
		return do(Req{Op: "send", Pane: arg(1), Data: []byte(cue + "\r")})
	case "type":
		return do(Req{Op: "send", Pane: arg(1), Data: []byte(arg(2))})
	case "crash":
		before, _ := t.Snap()
		if err := t.Crash(); err != nil {
			return "restart failed: " + err.Error()
		}
		bad := settle(t, func(s Snap) []string { return sameLayout(before, s) })
		if len(bad) > 0 {
			return "after crash and restore the layout differs: " + strings.Join(bad, "; ")
		}
	case "client":
		if err := t.Client(arg(1)); err != nil {
			return err.Error()
		}
	case "expect":
		var want [][3]string
		for _, e := range w[1:] {
			for _, op := range []string{"!~=", "~=", "="} {
				if i := strings.Index(e, op); i > 0 {
					want = append(want, [3]string{e[:i], op, e[i+len(op):]})
					break
				}
			}
		}
		bad := settle(t, func(s Snap) []string {
			m := Flatten(s)
			var bad []string
			for _, x := range want {
				got, ok := m[x[0]]
				okv := ok && ((x[1] == "=" && got == x[2]) || (x[1] == "~=" && strings.Contains(got, x[2])) ||
					(x[1] == "!~=" && !strings.Contains(got, x[2])))
				if !okv {
					if strings.HasSuffix(x[0], ".text") {
						got = "(screen below)"
					} else if !ok {
						got = "(no such key)"
					}
					bad = append(bad, fmt.Sprintf("expected %s%s%q, got %q", x[0], x[1], x[2], got))
				}
			}
			return bad
		})
		if len(bad) > 0 {
			return strings.Join(bad, "; ")
		}
	default:
		return "unknown step " + w[0]
	}
	return ""
}

func snapRedraw(t Target) (Snap, error) {
	rep := t.Do(Req{Op: "state", A: 1})
	var s Snap
	err := json.Unmarshal([]byte(rep.Text), &s)
	return s, err
}

// sameLayout: tabs, pane names, boxes and focus are as before.
func sameLayout(a, b Snap) []string {
	f := func(s Snap) []string {
		var out []string
		for i, t := range s.Tabs {
			for _, p := range t.Panes {
				out = append(out, fmt.Sprintf("tab %d pane %s %dx%d at %d,%d", i+1, p.Name, p.W, p.H, p.X, p.Y))
			}
		}
		return append(out, "focus "+s.Focus)
	}
	x, y := f(a), f(b)
	if strings.Join(x, "\n") == strings.Join(y, "\n") {
		return nil
	}
	return []string{fmt.Sprintf("before %v, after %v", x, y)}
}

func LoadWorkflows(dir string) ([]*Workflow, error) {
	ents, err := os.ReadDir(dir)
	if err != nil {
		return nil, err
	}
	var out []*Workflow
	for _, e := range ents {
		if !strings.HasSuffix(e.Name(), ".wf") {
			continue
		}
		b, _ := os.ReadFile(dir + "/" + e.Name())
		wf, err := ParseWorkflow(strings.TrimSuffix(e.Name(), ".wf"), string(b))
		if err != nil {
			return nil, err
		}
		out = append(out, wf)
	}
	return out, nil
}

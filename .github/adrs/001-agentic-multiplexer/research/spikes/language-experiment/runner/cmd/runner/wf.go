package main

// Workflows: plain-text scripts, the format of research/spikes/verification
// (see its wf.go), run against a daemon over its socket. Steps added for the
// contest are marked "new".
//
//   size 120 40 | newtab A [argv] | split A h|v B [argv] | kill A | focus A
//   tab 2 | tab +1 | attach | detach | reattach | keys C-a s ... | outer "raw"
//   paste "text" | say A line | type A "raw" | crash | client slow|gone
//   expect K=V K~=sub K!~=sub K<=n K>=n
// new:
//   signal A 9               send signal 9 to pane A's program (pid from state)
//   gone A                   pane A's last known program has no process left, zombie included
//   history A                read pane A with history; sets A.hist, A.hist.bytes,
//                            A.hist.lines, A.hist.first, A.hist.last, A.hist.gaps
//   buffer                   read the copy buffer into key "buffer"
//   move A 2 [h|v]           move pane A into tab 2 (0 = a new tab at the end)
//   movetab 3 1              move tab 3 to position 1
//   stream N A delay-ms|stall  a client on pane A's output (feature 4); keys N.*
//   expect@20 ...            expect with 20 s of patience instead of 2 s
//   responsive MS            for 1 s, every state call must answer within MS
// "fake X ..." in a pane's argv is replaced by the phfake executable.

import (
	"fmt"
	"os"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"time"
)

type step struct {
	line int
	text string
	w    []string
}

type Workflow struct {
	Name  string
	Ref   string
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

// Failure: where, what, and the evidence.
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
		if strings.HasSuffix(k, ".text") || strings.HasSuffix(k, ".hist") {
			v = "\n      | " + strings.ReplaceAll(lastLines(v, 6), "\n", "\n      | ")
		} else if len(v) > 200 {
			v = fmt.Sprintf("%.200q...", v)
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
		"subs": strconv.Itoa(s.Subs), "unhandled": strconv.Itoa(s.Unhandled), "drops": strconv.Itoa(s.Drops), "active": ""}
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
			m[k+"exit"] = p.Exit
			m[k+"mode"] = p.Mode
			m[k+"pid"] = strconv.Itoa(p.Pid)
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
			if pr := strings.TrimPrefix(p.Title, "size="); p.Exit == "" && pr != p.Title && pr != fmt.Sprintf("%dx%d", p.W, p.H) {
				bad = append(bad, fmt.Sprintf("pane %s has a %dx%d box but its program was told %s", p.Name, p.W, p.H, pr))
			}
			if s.Clients > 0 && p.Name == s.Focus && p.Unseen {
				bad = append(bad, fmt.Sprintf("pane %s is in front of the owner but still marked unseen %s", p.Name, p.State))
			}
			h := p.H
			if len(t.Panes) > 1 {
				h++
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
		for y := 1; y < s.Rows && len(bad) == 0; y++ {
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

// outerKey: bytes the outer terminal (Ghostty, kitty flag 1) sends for a key.
// New names for copy mode: Up Down Left Right and single punctuation.
func outerKey(spec string) []byte {
	if b, ok := map[string]string{"Up": "\x1b[A", "Down": "\x1b[B", "Right": "\x1b[C", "Left": "\x1b[D"}[spec]; ok {
		return []byte(b)
	}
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
	Name    string            `json:"name"`
	OK      bool              `json:"ok"`
	Steps   int               `json:"steps"`
	MS      float64           `json:"ms"`
	Line    int               `json:"failing_line,omitempty"`
	Step    string            `json:"failing_step,omitempty"`
	Msg     string            `json:"message,omitempty"`
	State   map[string]string `json:"state,omitempty"`
	Stderr  string            `json:"daemon_stderr,omitempty"`
	Err     error             `json:"-"`
	Crashed bool              `json:"daemon_died,omitempty"`
}

// Run executes a workflow against a daemon.
func Run(wf *Workflow, d *Daemon) (res Result) {
	start := time.Now()
	res.Name = wf.Name
	var trail []string
	fail := func(st step, msg string) {
		m := map[string]string{}
		if s, err := d.Snap(); err == nil {
			m = d.flat(s)
		}
		f := &Failure{Workflow: wf.Name, Step: st, Msg: msg, State: relevant(m, st), Trail: trail[max(0, len(trail)-6):]}
		res.Err, res.Line, res.Step, res.Msg, res.State = f, st.line, st.text, msg, f.State
	}
	for _, st := range wf.Steps {
		res.Steps++
		if err := doStep(d, st); err != "" {
			fail(st, err)
		}
		if res.Err == nil {
			if bad := settle(d, Invariants); len(bad) > 0 {
				fail(st, "invariant broken after this step: "+strings.Join(bad, "; "))
			}
		}
		if res.Err != nil {
			break
		}
		trail = append(trail, fmt.Sprintf("%d: %s", st.line, st.text))
	}
	if !d.Alive() {
		res.Crashed = true
		res.Stderr = d.Stderr(2000)
	}
	res.OK = res.Err == nil
	res.MS = float64(time.Since(start).Microseconds()) / 1000
	return res
}

func (d *Daemon) flat(s Snap) map[string]string {
	m := Flatten(s)
	for k, v := range d.extra {
		m[k] = v
	}
	d.streamKeys(m)
	return m
}

func settle(d *Daemon, check func(Snap) []string) []string {
	return settleFor(d, d.Patience(), check)
}

func settleFor(d *Daemon, patience time.Duration, check func(Snap) []string) []string {
	deadline := time.Now().Add(patience)
	for {
		s, err := d.Snap()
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
		if !strings.Contains(k, ".") || strings.HasPrefix(k, "tab.") || k == "buffer" {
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

func (d *Daemon) argv(w []string) []string {
	if len(w) > 0 && w[0] == "fake" {
		return append([]string{d.fake}, w[1:]...)
	}
	return w
}

var floodRe = regexp.MustCompile(`line (\d{6}) `)

func doStep(d *Daemon, st step) string {
	w := st.w
	if strings.HasPrefix(w[0], "expect@") {
		w = append([]string{"expect"}, w[1:]...)
	}
	arg := func(i int) string {
		if i < len(w) {
			return w[i]
		}
		return ""
	}
	num := func(i int) int { n, _ := strconv.Atoi(arg(i)); return n }
	do := func(r Req) string {
		if rep := d.Do(r); !rep.OK {
			return fmt.Sprintf("command %s failed: %s", r.Op, rep.Err)
		}
		return ""
	}
	switch w[0] {
	case "size":
		return do(Req{Op: "ui-size", Cols: num(1), Rows: num(2)})
	case "newtab":
		return do(Req{Op: "newtab", Name: arg(1), Argv: d.argv(w[min(2, len(w)):])})
	case "split":
		return do(Req{Op: "split", Pane: arg(1), Data: []byte(arg(2)), Name: arg(3), Argv: d.argv(w[min(4, len(w)):])})
	case "kill":
		return do(Req{Op: "kill", Pane: arg(1)})
	case "focus":
		return do(Req{Op: "focus", Pane: arg(1)})
	case "tab":
		n := num(1)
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
		rep := d.Do(Req{Op: "state", A: 1})
		var s Snap
		if err := jsonUnmarshal(rep.Text, &s); err != nil {
			return "cannot read state: " + err.Error() + " " + rep.Err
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
	case "outer":
		return do(Req{Op: "input", Data: []byte(arg(1))})
	case "paste":
		return do(Req{Op: "input", Data: []byte("\x1b[200~" + arg(1) + "\x1b[201~")})
	case "say":
		return do(Req{Op: "send", Pane: arg(1), Data: []byte(strings.Join(w[2:], " ") + "\r")})
	case "type":
		return do(Req{Op: "send", Pane: arg(1), Data: []byte(arg(2))})
	case "crash":
		before, _ := d.Snap()
		if err := d.Crash(); err != nil {
			return "restart failed: " + err.Error()
		}
		if bad := settle(d, func(s Snap) []string { return sameLayout(before, s) }); len(bad) > 0 {
			return "after crash and restore the layout differs: " + strings.Join(bad, "; ")
		}
	case "client":
		if err := d.Client(arg(1)); err != nil {
			return err.Error()
		}
	case "signal":
		s, _ := d.Snap()
		pid, _ := strconv.Atoi(d.flat(s)[arg(1)+".pid"])
		if pid == 0 {
			return "the state gives no pid for pane " + arg(1)
		}
		return errText(syscallKill(pid, num(2)))
	case "gone":
		pid := d.pids[arg(1)]
		if pid == 0 {
			return "the state never gave a pid for pane " + arg(1)
		}
		deadline := time.Now().Add(3 * time.Second)
		for {
			ps := procState(pid)
			if ps == "" {
				return ""
			}
			if time.Now().After(deadline) {
				return fmt.Sprintf("process %d of pane %s still exists 3 s later (ps stat %q)", pid, arg(1), ps)
			}
			time.Sleep(20 * time.Millisecond)
		}
	case "history":
		rep := d.Do(Req{Op: "read", Pane: arg(1), History: true})
		if !rep.OK {
			return "command read failed: " + rep.Err
		}
		t := rep.Text
		k := arg(1) + ".hist"
		d.extra[k] = t
		d.extra[k+".bytes"] = strconv.Itoa(len(t))
		d.extra[k+".lines"] = strconv.Itoa(strings.Count(strings.TrimRight(t, "\n"), "\n") + 1)
		lines, gaps, first, last := floodLines(t)
		_ = lines
		d.extra[k+".gaps"], d.extra[k+".first"], d.extra[k+".last"] = strconv.Itoa(gaps), strconv.Itoa(first), strconv.Itoa(last)
	case "buffer":
		rep := d.Do(Req{Op: "get-buffer"})
		if !rep.OK {
			return "command get-buffer failed: " + rep.Err
		}
		d.extra["buffer"] = rep.Text
	case "move":
		return do(Req{Op: "move-pane", Pane: arg(1), Tab: num(2), Dir: arg(3)})
	case "movetab":
		return do(Req{Op: "move-tab", Tab: num(1), To: num(2)})
	case "stream":
		delay := time.Duration(num(3)) * time.Millisecond
		if arg(3) == "stall" {
			delay = -1
		}
		if err := d.openStream(arg(1), arg(2), delay); err != nil {
			return err.Error()
		}
	case "responsive":
		lim := time.Duration(num(1)) * time.Millisecond
		end := time.Now().Add(time.Second)
		for time.Now().Before(end) {
			t0 := time.Now()
			rep := d.Do(Req{Op: "state"})
			if el := time.Since(t0); !rep.OK || el > lim {
				return fmt.Sprintf("a state request took %v (limit %v), reply ok=%v %s", el.Round(time.Millisecond), lim, rep.OK, rep.Err)
			}
			time.Sleep(20 * time.Millisecond)
		}
	case "sleep": // only for fault timing in the battery, never for state
		time.Sleep(time.Duration(num(1)) * time.Millisecond)
	case "expect":
		patience := d.Patience()
		if n, err := strconv.Atoi(strings.TrimPrefix(st.w[0], "expect@")); err == nil && n > 0 {
			patience = time.Duration(n) * time.Second
		}
		var want [][3]string
		for _, e := range w[1:] {
			for _, op := range []string{"!~=", "~=", "<=", ">=", "="} {
				if i := strings.Index(e, op); i > 0 {
					want = append(want, [3]string{e[:i], op, e[i+len(op):]})
					break
				}
			}
		}
		bad := settleFor(d, patience, func(s Snap) []string {
			m := d.flat(s)
			if strings.Contains(st.text, "daemon.") {
				m["daemon.rss_mb"] = fmt.Sprintf("%.0f", rssMB(d.Pid()))
			}
			var bad []string
			for _, x := range want {
				got, ok := m[x[0]]
				gn, _ := strconv.ParseFloat(got, 64)
				wn, _ := strconv.ParseFloat(x[2], 64)
				okv := ok && ((x[1] == "=" && got == x[2]) || (x[1] == "~=" && strings.Contains(got, x[2])) ||
					(x[1] == "!~=" && !strings.Contains(got, x[2])) ||
					(x[1] == "<=" && got != "" && gn <= wn) || (x[1] == ">=" && got != "" && gn >= wn))
				if !okv {
					if strings.HasSuffix(x[0], ".text") || strings.HasSuffix(x[0], ".hist") {
						got = "(screen below)"
					} else if !ok {
						got = "(no such key)"
					}
					bad = append(bad, fmt.Sprintf("expected %s%s%q, got %.200q", x[0], x[1], x[2], got))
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

func errText(err error) string {
	if err != nil {
		return err.Error()
	}
	return ""
}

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

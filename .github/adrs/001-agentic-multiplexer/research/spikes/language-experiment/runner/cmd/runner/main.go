// runner: the referee's language-neutral test runner for the language experiment.
//
//	runner run --daemon-cmd 'CMD' --workflows DIR [--workflows DIR2] [--only NAME] [--repeat N] [--json FILE]
//	runner battery --daemon-cmd 'CMD' [--only soak,churn,...] [--soak-seconds 600] [--json FILE]
//
// CMD starts a daemon in the foreground. It may use {sock} {state} {log} {dir}
// and {restore} ("restore" when the runner restarts it after a crash, else empty).
// See ../../../protocol.md for what the daemon must speak.
package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"syscall"
	"time"
)

type multi []string

func (m *multi) String() string     { return strings.Join(*m, ",") }
func (m *multi) Set(s string) error { *m = append(*m, s); return nil }

func jsonUnmarshal(s string, v any) error { return json.Unmarshal([]byte(s), v) }

func syscallKill(pid, sig int) error { return syscall.Kill(pid, syscall.Signal(sig)) }

// fakePath: phfake next to this runner binary.
func fakePath() string {
	self, _ := os.Executable()
	return filepath.Join(filepath.Dir(self), "phfake")
}

func tmpRoot() string {
	d := os.Getenv("PH_RUNNER_TMP")
	if d == "" {
		d, _ = filepath.Abs("tmp/runner")
	}
	os.MkdirAll(d, 0o700)
	return d
}

func main() {
	if len(os.Args) < 2 {
		fmt.Println("usage: runner run|battery --daemon-cmd CMD ...")
		os.Exit(2)
	}
	if os.Args[1] == "client-read" { // battery helper: a stream client to kill -9
		clientRead(os.Args[2])
		return
	}
	fs := flag.NewFlagSet(os.Args[1], flag.ExitOnError)
	cmd := fs.String("daemon-cmd", "", "command that starts the daemon; {sock} {state} {log} {dir} {restore}")
	var dirs multi
	fs.Var(&dirs, "workflows", "folder of .wf files (repeatable)")
	only := fs.String("only", "", "run only these (comma separated workflow names or battery parts)")
	repeat := fs.Int("repeat", 1, "repeat the set N times")
	jsonOut := fs.String("json", "", "write the JSON summary here as well")
	soakSec := fs.Int("soak-seconds", 600, "battery: soak duration")
	scale := fs.Float64("scale", 1, "battery: multiply iteration counts (0.1 for a quick check)")
	fs.Int64Var(&seed, "seed", 0, "battery: added to every random seed, so runs can differ")
	fs.Parse(os.Args[2:])
	if *cmd == "" {
		fmt.Fprintln(os.Stderr, "--daemon-cmd is required")
		os.Exit(2)
	}
	var summary any
	code := 0
	switch os.Args[1] {
	case "run":
		s := runWorkflows(*cmd, dirs, *only, *repeat)
		summary = s
		if s.Failed > 0 {
			code = 1
		}
	case "battery":
		s := runBattery(*cmd, *only, *soakSec, *scale)
		summary = s
		if s.Failed > 0 {
			code = 1
		}
	default:
		fmt.Fprintln(os.Stderr, "unknown command", os.Args[1])
		os.Exit(2)
	}
	b, _ := json.MarshalIndent(summary, "", "  ")
	if *jsonOut != "" {
		os.WriteFile(*jsonOut, b, 0o644)
	}
	fmt.Println(string(b))
	os.Exit(code)
}

type RunSummary struct {
	Passed  int      `json:"passed"`
	Failed  int      `json:"failed"`
	TotalMS float64  `json:"total_ms"`
	Results []Result `json:"results"`
}

func runWorkflows(cmd string, dirs []string, only string, repeat int) RunSummary {
	var wfs []*Workflow
	for _, dir := range dirs {
		w, err := LoadWorkflows(dir)
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
		wfs = append(wfs, w...)
	}
	var sum RunSummary
	start := time.Now()
	for i := 0; i < max(1, repeat); i++ {
		for _, wf := range wfs {
			if only != "" && !strings.Contains(","+only+",", ","+wf.Name+",") {
				continue
			}
			res := runOne(cmd, wf)
			if res.OK {
				sum.Passed++
				fmt.Printf("PASS %-34s steps=%-3d ms=%.0f\n", wf.Name, res.Steps, res.MS)
			} else {
				sum.Failed++
				fmt.Printf("FAIL %-34s line %d: %s -- %s\n", wf.Name, res.Line, res.Step, firstLine(res.Msg))
				if os.Getenv("PH_VERBOSE") != "" && res.Err != nil {
					fmt.Println(res.Err)
				}
			}
			sum.Results = append(sum.Results, res)
		}
	}
	sum.TotalMS = float64(time.Since(start).Microseconds()) / 1000
	return sum
}

func firstLine(s string) string {
	if len(s) > 240 {
		s = s[:240] + "..."
	}
	return s
}

func runOne(cmd string, wf *Workflow) Result {
	dir, _ := os.MkdirTemp(tmpRoot(), wf.Name+"-")
	d, err := NewDaemon(cmd, dir, fakePath())
	if err != nil {
		return Result{Name: wf.Name, Msg: "daemon did not start: " + err.Error(), Err: err}
	}
	done := make(chan Result, 1)
	go func() { done <- Run(wf, d) }()
	var res Result
	select {
	case res = <-done:
	case <-time.After(120 * time.Second):
		res = Result{Name: wf.Name, Msg: "workflow hung: no result in 120 s", Err: fmt.Errorf("hung"), MS: 30000}
	}
	d.Close()
	if res.OK {
		os.RemoveAll(dir)
	}
	return res
}

package main

// Run the workflow set. go test -run TestWorkflowsB (in process, way B)
// or -run TestWorkflowsA (real daemon binary and ptys, way A).
// PH_WF=dir picks another folder of workflows; PH_REPEAT=n repeats the set.

import (
	"fmt"
	"os"
	"strconv"
	"testing"
	"time"
)

func TestMain(m *testing.M) {
	if os.Getenv("PH_ROLE") != "" { // this test binary re-executed as the daemon or a fake program
		main()
		os.Exit(0)
	}
	os.Exit(m.Run())
}

func runSet(t *testing.T, mk func(dir string) (Target, error)) {
	dir := os.Getenv("PH_WF")
	if dir == "" {
		dir = "workflows"
	}
	wfs, err := LoadWorkflows(dir)
	if err != nil {
		t.Fatal(err)
	}
	n, _ := strconv.Atoi(os.Getenv("PH_REPEAT"))
	n = max(n, 1)
	start := time.Now()
	fails := map[string]int{}
	for i := 0; i < n; i++ {
		for _, wf := range wfs {
			tg, err := mk(t.TempDir())
			if err != nil {
				t.Fatal(err)
			}
			done := make(chan Result, 1)
			go func() { done <- Run(wf, tg) }()
			var res Result
			select {
			case res = <-done:
				tg.Close()
			case <-time.After(10 * time.Second): // a hang is a failure too
				res = Result{Name: wf.Name, Err: fmt.Errorf("workflow %q hung: no step finished in 10 s", wf.Name), Elapsed: 10 * time.Second}
			}
			if res.Err != nil {
				fails[wf.Name]++
				if fails[wf.Name] == 1 {
					t.Errorf("%v", res.Err)
				}
			}
			if i == 0 {
				fmt.Printf("RESULT %s %s steps=%d ms=%.1f ok=%v\n", t.Name(), wf.Name, res.Steps, float64(res.Elapsed.Microseconds())/1000, res.Err == nil)
			}
		}
	}
	fmt.Printf("TOTAL %s workflows=%d repeats=%d ms=%.1f fails=%v\n", t.Name(), len(wfs), n, float64(time.Since(start).Microseconds())/1000, fails)
}

func TestWorkflowsB(t *testing.T) {
	runSet(t, func(dir string) (Target, error) { return newInProc(dir), nil })
}

func TestWorkflowsA(t *testing.T) {
	self, _ := os.Executable()
	runSet(t, func(dir string) (Target, error) { return newOutside(self, dir) })
}

func TestWorkflowsR(t *testing.T) {
	runSet(t, func(dir string) (Target, error) { return newInProcPty(dir), nil })
}

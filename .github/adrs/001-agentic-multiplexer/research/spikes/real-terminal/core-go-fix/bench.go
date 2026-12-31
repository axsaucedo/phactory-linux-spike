package main

// bench-echo: keystroke round trip through the daemon. Sends one byte as
// input to a pane running cat (the pty echoes it) and times the echo.

import (
	"bytes"
	"fmt"
	"sort"
	"time"
)

func benchEcho(id, n int) {
	rep, c, r, err := call(Req{Op: "subscribe", ID: id})
	if err != nil || !rep.OK {
		die("amux: %v %s", err, rep.Err)
	}
	defer c.Close()
	var ds []time.Duration
	for i := 0; i < n; i++ {
		ch := byte('a' + i%26)
		t0 := time.Now()
		writeFrame(c, 'I', []byte{ch})
		for {
			t, p, err := readFrame(r)
			if err != nil {
				die("read: %v", err)
			}
			if t == 'O' && bytes.IndexByte(p, ch) >= 0 {
				break
			}
		}
		ds = append(ds, time.Since(t0))
		time.Sleep(20 * time.Millisecond)
	}
	sort.Slice(ds, func(i, j int) bool { return ds[i] < ds[j] })
	fmt.Printf("echo round trip n=%d p50=%v p90=%v p99=%v max=%v\n", n, ds[n/2], ds[n*9/10], ds[n*99/100], ds[n-1])
}

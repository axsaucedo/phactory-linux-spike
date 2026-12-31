// amux: spike of an agent-first multiplexer core on libghostty-vt.
//
//	amux daemon [log]            start the daemon (detaches; prints its pid)
//	amux list [-json] | text ID | stats | events  one-shot queries; events streams status
//	amux new [-cwd D] [-env K=V]... [--] argv...
//	amux kill ID | send ID 'go-quoted text' | resize ID COLS ROWS
//	amux redraw ID | cells ID | compare ID1 ID2 | modes ID
//	amux key ID C-c|S-Enter|Up|... | paste ID 'text'
//	amux attach ID               pass-through client, detach with Ctrl-\
//	amux compose ID1 ID2         composing client: tab bar + two panes
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"strconv"
	"strings"
	"time"
)

func die(f string, a ...any) {
	fmt.Fprintf(os.Stderr, f+"\n", a...)
	os.Exit(1)
}

func must(req Req) Reply {
	rep, c, _, err := call(req)
	if err != nil {
		die("amux: %v", err)
	}
	c.Close()
	if !rep.OK {
		die("amux: %s", rep.Err)
	}
	return rep
}

func atoi(s string) int {
	n, err := strconv.Atoi(s)
	if err != nil {
		die("amux: not a number: %q", s)
	}
	return n
}

func main() {
	if len(os.Args) < 2 {
		die("usage: see main.go")
	}
	a := os.Args[2:]
	switch os.Args[1] {
	case "daemon":
		lp := "amux.log"
		if len(a) > 0 {
			lp = a[0]
		}
		runDaemon(lp)
	case "text":
		fmt.Print(must(Req{Op: "text", ID: atoi(a[0])}).Text)
	case "list":
		if len(a) > 0 && a[0] == "-json" {
			b, _ := json.MarshalIndent(must(Req{Op: "list"}).Panes, "", " ")
			fmt.Println(string(b))
			return
		}
		for _, p := range must(Req{Op: "list"}).Panes {
			st := p.Status.State
			if p.Status.Kind != "" {
				st += "/" + p.Status.Kind
			}
			if p.Exited {
				st += " (exited)"
			}
			msg, _ := json.Marshal(p.Status.Msg)
			fmt.Printf("%d\tpid=%d\t%dx%d\t%s\tmsg=%s\t%s\t%q\tsb=%d\n", p.ID, p.Pid, p.Cols, p.Rows, st, msg, strings.Join(p.Argv, " "), p.Title, p.Scrollback)
		}
	case "new":
		req := Req{Op: "new"}
		for len(a) > 0 && strings.HasPrefix(a[0], "-") {
			switch a[0] {
			case "-cwd":
				req.Cwd, a = a[1], a[2:]
			case "-env":
				req.Env, a = append(req.Env, a[1]), a[2:]
			case "-name":
				req.Name, a = a[1], a[2:]
			case "-tab":
				req.Tab, a = a[1], a[2:]
			case "-split":
				req.Split, a = a[1], a[2:]
			case "-size":
				fmt.Sscanf(a[1], "%dx%d", &req.Cols, &req.Rows)
				a = a[2:]
			case "--":
				a = a[1:]
				goto done
			default:
				die("unknown flag %s", a[0])
			}
		}
	done:
		req.Argv = a
		fmt.Println(must(req).ID)
	case "kill":
		must(Req{Op: "kill", ID: atoi(a[0])})
	case "send":
		s, err := strconv.Unquote(`"` + a[1] + `"`)
		if err != nil {
			die("bad text: %v", err)
		}
		must(Req{Op: "input", ID: atoi(a[0]), Data: []byte(s)})
	case "key":
		fmt.Printf("%q\n", must(Req{Op: "key", ID: atoi(a[0]), Data: []byte(a[1])}).Data)
	case "paste":
		s, _ := strconv.Unquote(`"` + a[1] + `"`)
		fmt.Printf("%q\n", must(Req{Op: "paste", ID: atoi(a[0]), Data: []byte(s)}).Data)
	case "modes":
		fmt.Println(must(Req{Op: "modes", ID: atoi(a[0])}).Text)
	case "resize":
		must(Req{Op: "resize", ID: atoi(a[0]), Cols: atoi(a[1]), Rows: atoi(a[2])})
	case "redraw":
		os.Stdout.Write(must(Req{Op: "redraw", ID: atoi(a[0])}).Data)
	case "cells":
		fmt.Print(must(Req{Op: "cells", ID: atoi(a[0])}).Text)
	case "compare":
		x := strings.Split(must(Req{Op: "cells", ID: atoi(a[0])}).Text, "\n")
		y := strings.Split(must(Req{Op: "cells", ID: atoi(a[1])}).Text, "\n")
		diff := 0
		for i := 0; i < len(x) || i < len(y); i++ {
			var xr, yr []string
			if i < len(x) {
				xr = strings.Split(x[i], "\t")
			}
			if i < len(y) {
				yr = strings.Split(y[i], "\t")
			}
			for j := 0; j < len(xr) || j < len(yr); j++ {
				if j >= len(xr) || j >= len(yr) || xr[j] != yr[j] {
					diff++
					if diff <= 5 {
						fmt.Printf("row %d col %d: %q vs %q\n", i, j, get(xr, j), get(yr, j))
					}
				}
			}
		}
		fmt.Printf("differing cells: %d (row 0 is the cursor line)\n", diff)
	case "stats":
		fmt.Println(must(Req{Op: "stats"}).Text)
	case "events":
		rep, c, r, err := call(Req{Op: "events"})
		if err != nil || !rep.OK {
			die("amux: %v %s", err, rep.Err)
		}
		defer c.Close()
		for {
			_, b, err := readFrame(r)
			if err != nil {
				return
			}
			fmt.Printf("%s %s\n", time.Now().Format("15:04:05.000"), b)
		}
	case "attach":
		attach(atoi(a[0]))
	case "open", "focus", "close", "here":
		nativeMain(os.Args[1], a)
	case "layout": // amux layout ID [-name N] [-tab T] [-split right|down] [-ord K]
		req := Req{Op: "layout", ID: atoi(a[0])}
		for a = a[1:]; len(a) > 1; a = a[2:] {
			switch a[0] {
			case "-name":
				req.Name = a[1]
			case "-tab":
				req.Tab = a[1]
			case "-split":
				req.Split = a[1]
			case "-ord":
				req.B = atoi(a[1])
			}
		}
		must(req)
	case "detach": // amux detach [view-prefix]: closes native views, panes keep running
		v := ""
		if len(a) > 0 {
			v = a[0]
		}
		fmt.Println(must(Req{Op: "detach", View: v}).ID, "clients detached")
	case "tabs":
		for _, g := range groups() {
			fmt.Printf("%s:", g.name)
			for _, p := range g.panes {
				fmt.Printf(" %d(%s%s %s %v)", p.ID, p.Name, map[string]string{"down": " v", "": ""}[p.Split], p.Status.State, p.Views)
			}
			fmt.Println()
		}
	case "bench-echo":
		benchEcho(atoi(a[0]), atoi(a[1]))
	case "compose":
		compose(atoi(a[0]), atoi(a[1]))
	default:
		die("unknown command %s", os.Args[1])
	}
}

func get(s []string, i int) string {
	if i < len(s) {
		return s[i]
	}
	return "<none>"
}

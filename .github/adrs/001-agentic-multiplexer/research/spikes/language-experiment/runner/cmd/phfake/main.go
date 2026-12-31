// phfake: the fake programs that run in panes during the language experiment.
// One small standalone executable, so a Go daemon and a Rust daemon start the
// same real processes on real ptys. Pure Go, no cgo.
//
//	phfake sh       a line shell: echoes typing, prompt with the OSC 133;A mark.
//	                Lines: echo X, flood N, edit, agent --session-id S,
//	                exit N (exit with code N), selfkill N (kill itself with signal N).
//	phfake agent    reports OSC 7501 states on cue lines: work, ask, y, finish,
//	                fail, quit, die. --session-id S / --resume S.
//	phfake keys     asks for kitty keyboard flag 1 and bracketed paste, prints input.
//	phfake keylog   like keys, prints everything received so far as all=...
//	phfake query    sends DA1 on start and prints the replies.
//	phfake hupless  ignores SIGHUP and SIGTERM and never exits on its own.
//	phfake soak N   an agent that cycles states by itself with output bursts (seed N).
//	phfake hostile N  writes hostile output (seed N), then a reset and a known screen.
//
// Every program sets its title to size=WxH so a test sees the size it was given.
package main

import (
	"fmt"
	"math/rand"
	"os"
	"os/signal"
	"strconv"
	"strings"
	"syscall"
	"time"
	"unsafe"
)

func ioctl(fd, req uintptr, arg unsafe.Pointer) error {
	if _, _, e := syscall.Syscall(syscall.SYS_IOCTL, fd, req, uintptr(arg)); e != 0 {
		return e
	}
	return nil
}

func size() (int, int) {
	var ws [4]uint16
	ioctl(0, syscall.TIOCGWINSZ, unsafe.Pointer(&ws))
	return int(ws[1]), int(ws[0])
}

func rawMode() {
	var t syscall.Termios
	ioctl(0, syscall.TIOCGETA, unsafe.Pointer(&t))
	t.Lflag &^= syscall.ECHO | syscall.ICANON | syscall.ISIG | syscall.IEXTEN
	t.Iflag &^= syscall.ICRNL | syscall.IXON
	t.Oflag &^= syscall.OPOST
	ioctl(0, syscall.TIOCSETA, unsafe.Pointer(&t))
}

type fakeProg struct {
	kind     string
	all      []byte
	session  string
	line     []byte
	agent    bool
	cols     int
	rows     int
	exitCode int
	sig      int
}

func osc7501(state, kind string) string {
	s := "\x1b]7501;state=" + state
	if kind != "" {
		s += ":kind=" + kind
	}
	return s + "\x1b\\"
}

func (f *fakeProg) title() string { return fmt.Sprintf("\x1b]2;size=%dx%d\x07", f.cols, f.rows) }
func (f *fakeProg) prompt() string { return "\x1b]133;A\x07$ " }

func (f *fakeProg) Start(argv []string) string {
	out := f.title()
	switch f.kind {
	case "agent":
		f.agent = true
		if strings.Contains(strings.Join(argv, " "), "--resume") {
			out += "resumed " + f.session + "\r\n"
		} else {
			out += "agent " + f.session + " ready\r\n"
		}
		return out + osc7501("idle", "") + "> "
	case "keys", "keylog":
		return out + "\x1b[>1u\x1b[?2004hkeys ready\r\n"
	case "query":
		return out + "query\r\n\x1b[c"
	case "hupless":
		return out + "hupless ready\r\n"
	}
	return out + f.prompt()
}

// Input returns output and whether the program exits.
func (f *fakeProg) Input(b []byte) (string, bool) {
	switch f.kind {
	case "keylog":
		f.all = append(f.all, b...)
		return "all=" + strings.Trim(strconv.Quote(string(f.all)), "\"") + "\r\n", false
	case "keys", "query":
		return "got " + strings.Trim(strconv.Quote(string(b)), "\"") + "\r\n", false
	case "hupless", "soak", "hostile":
		return "", false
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
			if len(w) > 1 {
				f.exitCode, _ = strconv.Atoi(w[1])
			}
			return "", true
		case w[0] == "selfkill" && len(w) == 2:
			f.sig, _ = strconv.Atoi(w[1])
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
		case w[0] == "edit":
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

// soak: an agent cycling through states on its own, with output bursts.
func soak(seed int64) {
	r := rand.New(rand.NewSource(seed))
	states := []string{"working", "blocked", "working", "done", "idle"}
	for i := 0; ; i++ {
		st := states[i%len(states)]
		kind := ""
		if st == "blocked" {
			kind = "permission"
		}
		var b strings.Builder
		b.WriteString(osc7501(st, kind))
		for j := r.Intn(400); j > 0; j-- {
			fmt.Fprintf(&b, "\x1b[3%dmstep %d.%d\x1b[0m %s\r\n", r.Intn(8), i, j, strings.Repeat("y", r.Intn(100)))
		}
		os.Stdout.WriteString(b.String())
		time.Sleep(time.Duration(500+r.Intn(2500)) * time.Millisecond)
	}
}

// hostile: random bytes, truncated escapes, huge OSC strings, deep scrollback
// churn; then end any open string, reset, and draw a known screen.
func hostile(seed int64) {
	r := rand.New(rand.NewSource(seed))
	w := func(s string) { os.Stdout.WriteString(s) }
	pieces := []func(){
		func() { b := make([]byte, 4096); r.Read(b); os.Stdout.Write(b) },
		func() { w([]string{"\x1b[", "\x1b]", "\x1bP", "\x1b[?", "\x1b[38;2;", "\x1b]8;;", "\x1b_G", "\x1b[999999999;999999999H"}[r.Intn(8)]) },
		func() { w("\x1b]2;" + strings.Repeat("T", 1<<20) + "\x07") },
		func() { w("\x1b]8;;http://x/" + strings.Repeat("u", 64<<10) + "\x1b\\link\x1b]8;;\x1b\\") },
		func() {
			var b strings.Builder
			for i := 0; i < 2000; i++ {
				fmt.Fprintf(&b, "churn %d 漢字😀 \x1b[1;4;7m%s\x1b[0m\r\n", i, strings.Repeat("z", r.Intn(300)))
			}
			w(b.String())
		},
		func() { w(strings.Repeat("\x1b[1L\x1b[1M\x1b[r\x1b[5;3r\x1bM\x1bD", 200)) },
		func() { w(strings.Repeat("e\u0301\u200d\U0001F468\u200d\U0001F469", 500)) },
	}
	for i := 0; i < 300; i++ {
		pieces[r.Intn(len(pieces))]()
	}
	w("\x1b\\\x07\x18\x1bc") // end strings, cancel, full reset
	for i := 1; i <= 5; i++ {
		fmt.Printf("KNOWN %d\r\n", i)
	}
	w("HOSTILE DONE")
	select {}
}

func main() {
	argv := append([]string{"fake"}, os.Args[1:]...)
	f := &fakeProg{kind: "sh"}
	if len(argv) > 1 {
		f.kind = argv[1]
	}
	for i := 2; i+1 < len(argv); i++ {
		if argv[i] == "--session-id" || argv[i] == "--resume" {
			f.session = argv[i+1]
		}
	}
	rawMode()
	f.cols, f.rows = size()
	if f.kind == "hupless" {
		signal.Ignore(syscall.SIGHUP, syscall.SIGTERM)
	}
	os.Stdout.WriteString(f.Start(argv))
	seed := int64(1)
	if len(argv) > 2 {
		seed, _ = strconv.ParseInt(argv[2], 10, 64)
	}
	switch f.kind {
	case "soak":
		go soak(seed)
	case "hostile":
		go hostile(seed)
	}
	win := make(chan os.Signal, 4)
	signal.Notify(win, syscall.SIGWINCH)
	in := make(chan []byte)
	go func() {
		b := make([]byte, 4096)
		for {
			n, err := os.Stdin.Read(b)
			if err != nil {
				close(in)
				return
			}
			in <- append([]byte(nil), b[:n]...)
		}
	}()
	for {
		select {
		case <-win:
			f.cols, f.rows = size()
			os.Stdout.WriteString(f.title())
		case b, ok := <-in:
			if !ok {
				if f.kind == "hupless" {
					select {} // a program that does not notice its terminal went away
				}
				return
			}
			out, exit := f.Input(b)
			os.Stdout.WriteString(out)
			if exit {
				if f.sig != 0 {
					syscall.Kill(os.Getpid(), syscall.Signal(f.sig))
					time.Sleep(time.Second)
				}
				os.Exit(f.exitCode)
			}
		}
	}
}

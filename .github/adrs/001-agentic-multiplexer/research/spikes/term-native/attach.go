package main

// Pass-through client: the outer terminal draws the pane's own bytes. On
// attach it gets the libghostty-vt formatter output (screen, scrollback,
// cursor, modes), then the live stream. Input bytes go to the pane as is.

import (
	"bytes"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"net/url"
	"os"
	"strings"
	"os/signal"
	"syscall"
	"unsafe"
)

// Detach: Ctrl-\ as a legacy byte, or as the kitty keyboard encoding when the
// app inside has turned kitty keyboard on (the outer terminal mirrors it).
var detachKeys = [][]byte{{0x1c}, []byte("\x1b[92;5u")}

// Undo whatever modes the pane put on the outer terminal.
const restoreOuter = "\x1b[?1049l\x1b[<100u\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l" +
	"\x1b[?2004l\x1b[?1004l\x1b[?2026l\x1b[?25h\x1b[0m\x1b[r\r\n"

func termSize(fd uintptr) (int, int) {
	var ws [4]uint16
	ioctl(fd, syscall.TIOCGWINSZ, unsafe.Pointer(&ws))
	return int(ws[1]), int(ws[0])
}

func makeRaw(fd uintptr) func() {
	var old syscall.Termios
	if ioctl(fd, syscall.TIOCGETA, unsafe.Pointer(&old)) != nil {
		return func() {}
	}
	t := old
	t.Iflag &^= syscall.IGNBRK | syscall.BRKINT | syscall.PARMRK | syscall.ISTRIP | syscall.INLCR | syscall.IGNCR | syscall.ICRNL | syscall.IXON
	t.Oflag &^= syscall.OPOST
	t.Lflag &^= syscall.ECHO | syscall.ECHONL | syscall.ICANON | syscall.ISIG | syscall.IEXTEN
	t.Cflag &^= syscall.CSIZE | syscall.PARENB
	t.Cflag |= syscall.CS8
	t.Cc[syscall.VMIN], t.Cc[syscall.VTIME] = 1, 0
	ioctl(fd, syscall.TIOCSETA, unsafe.Pointer(&t))
	return func() { ioctl(fd, syscall.TIOCSETA, unsafe.Pointer(&old)) }
}

// deco: what the attach client adds on top of the pane's own bytes, so the
// native tab and split show the pane's name and agent status.
type deco struct {
	iterm  bool
	ev     Event
	last   string // last status we decorated, to notify only on change
	title  string
}

var glyphs = map[string]string{"working": "◐", "blocked": "●", "done": "✓", "idle": "○", "error": "✗"}

func (d *deco) titleSeq() string {
	g := glyphs[d.ev.Status.State]
	if d.ev.Exited {
		g = "✗"
	}
	t := strings.TrimSpace(g + " " + d.ev.Name)
	d.title = t
	// OSC 2 is the pane title in both terminals. iTerm2 also gets a user
	// variable, so a profile's tab title can show it next to the app title.
	s := "\x1b]0;" + t + "\x07" // OSC 0: tab title in iTerm2 (OSC 1 part), pane title in both
	if d.iterm {
		s += "\x1b]1337;SetUserVar=amux=" + base64.StdEncoding.EncodeToString([]byte(t)) + "\x07"
	}
	return s
}

func (d *deco) apply(out *os.File, e Event) {
	d.ev = e
	out.WriteString(d.titleSeq())
	if e.CwdNow != "" { // OSC 7: lets the terminal start a native split in this folder
		h, _ := os.Hostname()
		out.WriteString("\x1b]7;file://" + h + (&url.URL{Path: e.CwdNow}).EscapedPath() + "\x07")
		os.Chdir(e.CwdNow) // iTerm2 "reuse previous session's directory" reads the process folder
	}
	st := e.Status.State
	if st == d.last {
		return
	}
	d.last = st
	msg := e.Status.Msg
	if msg == "" {
		msg = st
	}
	if d.iterm {
		switch st {
		case "blocked":
			out.WriteString("\x1b]6;1;bg;red;brightness;230\x07\x1b]6;1;bg;green;brightness;120\x07\x1b]6;1;bg;blue;brightness;40\x07")
			out.WriteString("\x1b]1337;SetBadgeFormat=" + base64.StdEncoding.EncodeToString([]byte("needs you")) + "\x07")
			out.WriteString("\x1b]1337;RequestAttention=yes\x07")
		case "done":
			out.WriteString("\x1b]6;1;bg;red;brightness;60\x07\x1b]6;1;bg;green;brightness;170\x07\x1b]6;1;bg;blue;brightness;90\x07")
			out.WriteString("\x1b]1337;SetBadgeFormat=\x07")
		default:
			out.WriteString("\x1b]6;1;bg;*;default\x07\x1b]1337;SetBadgeFormat=\x07")
		}
	}
	if st == "blocked" || st == "done" { // a desktop notification from the terminal itself
		if d.iterm {
			out.WriteString("\x1b]9;" + e.Name + ": " + msg + "\x07")
		} else {
			out.WriteString("\x1b]777;notify;" + e.Name + ";" + msg + "\x07")
		}
	}
}

func myView() string {
	if os.Getenv("TERM_PROGRAM") == "iTerm.app" {
		if t, err := os.Readlink("/dev/fd/0"); err == nil && strings.HasPrefix(t, "/dev/tty") {
			return "tty:" + t
		}
		return "tty:" + ttyName()
	}
	return os.Getenv("AMUX_VIEW")
}

func attach(id int) {
	cols, rows := termSize(os.Stdin.Fd())
	d := &deco{iterm: os.Getenv("TERM_PROGRAM") == "iTerm.app"}
	rep, c, r, err := call(Req{Op: "subscribe", ID: id, A: 1, Cols: cols, Rows: rows, View: myView()})
	if err != nil || !rep.OK {
		die("amux: %v %s", err, rep.Err)
	}
	restore := makeRaw(os.Stdin.Fd())
	out := os.Stdout
	// Clean slate, then the formatter's picture of the pane.
	out.WriteString("\x1b[!p\x1b[H\x1b[2J\x1b[3J")
	out.Write(rep.Data)

	winch := make(chan os.Signal, 1)
	signal.Notify(winch, syscall.SIGWINCH)
	go func() {
		for range winch {
			cl, rw := termSize(os.Stdin.Fd())
			writeJSON(c, 'J', Req{Op: "resize", Cols: cl, Rows: rw})
		}
	}()
	go func() { // stdin to pane
		b := make([]byte, 64<<10)
		for {
			n, err := os.Stdin.Read(b)
			if err != nil {
				c.Close()
				return
			}
			for _, k := range detachKeys {
				if i := bytes.Index(b[:n], k); i >= 0 {
					if i > 0 {
						writeFrame(c, 'I', b[:i])
					}
					c.Close()
					return
				}
			}
			if writeFrame(c, 'I', b[:n]) != nil {
				return
			}
		}
	}()
	for {
		t, p, err := readFrame(r)
		if err != nil {
			break
		}
		switch t {
		case 'O':
			out.Write(p)
			// The app set its own title: put ours back (the pane name and status).
			if bytes.Contains(p, []byte("\x1b]0;")) || bytes.Contains(p, []byte("\x1b]2;")) || bytes.Contains(p, []byte("\x1b]1;")) {
				out.WriteString(d.titleSeq())
			}
		case 'E':
			var e Event
			if json.Unmarshal(p, &e) == nil && e.Pane == id {
				d.apply(out, e)
				if e.Exited {
					out.WriteString(restoreOuter)
					restore()
					fmt.Fprintf(os.Stderr, "[pane %d exited]\r\n", id)
					os.Exit(0)
				}
			}
		}
	}
	out.WriteString(restoreOuter)
	restore()
	os.Stderr.WriteString("[detached]\r\n")
}

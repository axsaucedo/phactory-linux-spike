package main

// Pass-through client: the outer terminal draws the pane's own bytes. On
// attach it gets the libghostty-vt formatter output (screen, scrollback,
// cursor, modes), then the live stream. Input bytes go to the pane as is.

import (
	"bytes"
	"os"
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

func attach(id int) {
	cols, rows := termSize(os.Stdin.Fd())
	restore := makeRaw(os.Stdin.Fd())
	var facts *Facts
	if os.Getenv("AMUX_OLD_REPLIES") == "" {
		facts = askOuter() // once per attach; the daemon answers from these
	}
	rep, c, r, err := call(Req{Op: "subscribe", ID: id, A: 1, Cols: cols, Rows: rows, Facts: facts})
	if err != nil || !rep.OK {
		restore()
		die("amux: %v %s", err, rep.Err)
	}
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
		if t == 'O' {
			out.Write(p)
		}
		// 'E' status events: a pass-through client has nowhere of its own to
		// draw them; a real client would use a status line or notifications.
	}
	out.WriteString(restoreOuter)
	restore()
	os.Stderr.WriteString("[detached]\r\n")
}

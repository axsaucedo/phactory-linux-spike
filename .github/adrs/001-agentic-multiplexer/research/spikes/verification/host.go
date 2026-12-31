package main

// The real world: ptys, processes, the socket, and main. Nothing here holds
// state or makes decisions; it moves bytes between the OS and Core.

import (
	"encoding/json"
	"fmt"
	"log"
	"net"
	"os"
	"os/exec"
	"os/signal"
	"strings"
	"syscall"
	"unsafe"
)

func ioctl(fd, req uintptr, arg unsafe.Pointer) error {
	if _, _, e := syscall.Syscall(syscall.SYS_IOCTL, fd, req, uintptr(arg)); e != 0 {
		return e
	}
	return nil
}

func setWinsize(f *os.File, cols, rows int) {
	ws := [4]uint16{uint16(rows), uint16(cols), 0, 0}
	ioctl(f.Fd(), syscall.TIOCSWINSZ, unsafe.Pointer(&ws))
}

func openPty() (*os.File, *os.File, error) {
	m, err := os.OpenFile("/dev/ptmx", os.O_RDWR, 0)
	if err != nil {
		return nil, nil, err
	}
	var name [128]byte
	for _, r := range []struct {
		req uintptr
		arg unsafe.Pointer
	}{{0x20007454, nil}, {0x20007452, nil}, {0x40807453, unsafe.Pointer(&name[0])}} { // grant, unlock, name
		if err := ioctl(m.Fd(), r.req, r.arg); err != nil {
			m.Close()
			return nil, nil, err
		}
	}
	s, err := os.OpenFile(strings.TrimRight(string(name[:]), "\x00"), os.O_RDWR|syscall.O_NOCTTY, 0)
	if err != nil {
		m.Close()
	}
	return m, s, err
}

type ptyProc struct {
	m   *os.File
	cmd *exec.Cmd
}

func (p *ptyProc) Write(b []byte)        { p.m.Write(b) }
func (p *ptyProc) Resize(cols, rows int) { setWinsize(p.m, cols, rows) }
func (p *ptyProc) Kill() {
	syscall.Kill(-p.cmd.Process.Pid, syscall.SIGHUP)
	p.m.Close()
}

// ptySpawner starts argv on a real pty. "fake X" runs this binary's fake X.
func ptySpawner(c *Core, id int, argv []string, cwd string, cols, rows int) (Proc, error) {
	if argv[0] == "fake" {
		self, _ := os.Executable()
		argv = append([]string{self}, argv...)
	}
	m, s, err := openPty()
	if err != nil {
		return nil, err
	}
	setWinsize(m, cols, rows)
	cmd := exec.Command(argv[0], argv[1:]...)
	cmd.Dir = cwd
	cmd.Env = append(os.Environ(), "PH_ROLE=fake", fmt.Sprintf("PH_PANE=%d", id))
	cmd.Stdin, cmd.Stdout, cmd.Stderr = s, s, s
	cmd.SysProcAttr = &syscall.SysProcAttr{Setsid: true, Setctty: true, Ctty: 0}
	if err := cmd.Start(); err != nil {
		m.Close()
		s.Close()
		return nil, err
	}
	s.Close()
	go func() {
		b := make([]byte, 64<<10)
		for {
			n, err := m.Read(b)
			if n > 0 {
				c.Feed(id, b[:n])
			}
			if err != nil {
				break
			}
		}
	}()
	go func() {
		cmd.Wait()
		c.Exited(id)
	}()
	return &ptyProc{m: m, cmd: cmd}, nil
}

// runFake hosts a fake program on the real pty it was started on.
func runFake(argv []string) {
	var t syscall.Termios // raw mode, as a real full-screen program would set
	ioctl(0, syscall.TIOCGETA, unsafe.Pointer(&t))
	t.Lflag &^= syscall.ECHO | syscall.ICANON | syscall.ISIG | syscall.IEXTEN
	t.Iflag &^= syscall.ICRNL | syscall.IXON
	t.Oflag &^= syscall.OPOST
	ioctl(0, syscall.TIOCSETA, unsafe.Pointer(&t))
	size := func() (int, int) {
		var ws [4]uint16
		ioctl(0, syscall.TIOCGWINSZ, unsafe.Pointer(&ws))
		return int(ws[1]), int(ws[0])
	}
	f := newFake(argv)
	cols, rows := size()
	os.Stdout.WriteString(f.Start(cols, rows, argv))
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
			os.Stdout.WriteString(f.Resize(size()))
		case b, ok := <-in:
			if !ok {
				return
			}
			out, exit := f.Input(b)
			os.Stdout.WriteString(out)
			if exit {
				return
			}
		}
	}
}

func runDaemon(sock, statePath, logPath string, restore bool) {
	core := NewCore(ptySpawner, statePath)
	if logPath != "" {
		core.logf, _ = os.OpenFile(logPath, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0o600)
	}
	if restore {
		if err := core.Restore(); err != nil {
			log.Printf("restore: %v", err)
		}
	}
	signal.Ignore(syscall.SIGPIPE)
	os.Remove(sock)
	ln, err := net.Listen("unix", sock)
	if err != nil {
		log.Fatal(err)
	}
	for {
		c, err := ln.Accept()
		if err != nil {
			log.Fatal(err)
		}
		go serve(core, c)
	}
}

func main() {
	a := os.Args[1:]
	if len(a) == 0 {
		fmt.Println("usage: ph daemon SOCK STATE [LOG] [restore] | ph do SOCK JSON | ph fake KIND ... | ph export LOG")
		return
	}
	switch a[0] {
	case "fake":
		runFake(append([]string{"fake"}, a[1:]...))
	case "daemon":
		lp, restore := "", false
		for _, x := range a[3:] {
			if x == "restore" {
				restore = true
			} else {
				lp = x
			}
		}
		runDaemon(a[1], a[2], lp, restore)
	case "do":
		var r Req
		json.Unmarshal([]byte(a[2]), &r)
		rep, c, err := call(a[1], r)
		if err != nil {
			log.Fatal(err)
		}
		c.Close()
		b, _ := json.Marshal(rep)
		fmt.Println(string(b))
	case "export":
		fmt.Print(exportLog(a[1]))
	}
}

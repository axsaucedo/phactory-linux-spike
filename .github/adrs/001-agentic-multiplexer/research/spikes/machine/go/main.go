// ptyspike: minimal pty-owning daemon for the machine spike.
// Usage:
//   ptyspike daemon -sock S -log L [-tick SECONDS] [-tickcmd CMD] [-shells N]   (detaches itself)
//   ptyspike client -sock S CMD...      one request, prints reply
// Protocol (one line request): LIST | NEW n | TYPE id text | DUMP id | STATS | ATTACH id | QUIT
package main

import (
	"bufio"
	"flag"
	"fmt"
	"io"
	"net"
	"os"
	"os/exec"
	"runtime"
	"strings"
	"sync"
	"syscall"
	"time"
	"unsafe"
)

const (
	tiocPtyGrant = 0x20007454
	tiocPtyUnlk  = 0x20007452
	tiocPtyGName = 0x40807453
	tiocSWinsz   = 0x80087467
)

func ioctl(fd uintptr, req uintptr, arg unsafe.Pointer) error {
	_, _, e := syscall.Syscall(syscall.SYS_IOCTL, fd, req, uintptr(arg))
	if e != 0 {
		return e
	}
	return nil
}

type pty struct {
	id     int
	master *os.File
	cmd    *exec.Cmd
	mu     sync.Mutex
	buf    []byte // ring-ish: keep last 256 KiB
	total  int64
	subs   map[chan []byte]bool
}

const bufMax = 256 << 10

var (
	mu    sync.Mutex
	ptys  = map[int]*pty{}
	next  = 1
	logf  *os.File
	start = time.Now()
)

func logln(format string, a ...any) {
	fmt.Fprintf(logf, "%s %s\n", time.Now().Format(time.RFC3339), fmt.Sprintf(format, a...))
}

func spawn() (*pty, error) {
	m, err := os.OpenFile("/dev/ptmx", os.O_RDWR, 0)
	if err != nil {
		return nil, err
	}
	if err := ioctl(m.Fd(), tiocPtyGrant, nil); err != nil {
		return nil, err
	}
	if err := ioctl(m.Fd(), tiocPtyUnlk, nil); err != nil {
		return nil, err
	}
	var name [128]byte
	if err := ioctl(m.Fd(), tiocPtyGName, unsafe.Pointer(&name[0])); err != nil {
		return nil, err
	}
	n := strings.TrimRight(string(name[:]), "\x00")
	s, err := os.OpenFile(n, os.O_RDWR|syscall.O_NOCTTY, 0)
	if err != nil {
		return nil, err
	}
	ws := [4]uint16{40, 120, 0, 0}
	ioctl(m.Fd(), tiocSWinsz, unsafe.Pointer(&ws))
	sh := os.Getenv("SHELL")
	if sh == "" {
		sh = "/bin/zsh"
	}
	c := exec.Command(sh, "-i")
	c.Env = append(os.Environ(), "TERM=xterm-256color")
	c.Stdin, c.Stdout, c.Stderr = s, s, s
	c.SysProcAttr = &syscall.SysProcAttr{Setsid: true, Setctty: true, Ctty: 0}
	if err := c.Start(); err != nil {
		return nil, err
	}
	s.Close()
	mu.Lock()
	p := &pty{id: next, master: m, cmd: c, subs: map[chan []byte]bool{}}
	next++
	ptys[p.id] = p
	mu.Unlock()
	go p.reader()
	go func() { c.Wait(); logln("pty %d shell exited: %v", p.id, c.ProcessState) }()
	return p, nil
}

func (p *pty) reader() {
	b := make([]byte, 64<<10)
	for {
		n, err := p.master.Read(b)
		if n > 0 {
			p.mu.Lock()
			p.total += int64(n)
			p.buf = append(p.buf, b[:n]...)
			if len(p.buf) > bufMax {
				p.buf = append([]byte(nil), p.buf[len(p.buf)-bufMax:]...)
			}
			for ch := range p.subs {
				cp := append([]byte(nil), b[:n]...)
				select {
				case ch <- cp:
				default:
				}
			}
			p.mu.Unlock()
		}
		if err != nil {
			return
		}
	}
}

func get(id string) *pty {
	var i int
	fmt.Sscanf(id, "%d", &i)
	mu.Lock()
	defer mu.Unlock()
	return ptys[i]
}

func stats() string {
	var ms runtime.MemStats
	runtime.ReadMemStats(&ms)
	mu.Lock()
	n := len(ptys)
	var tot int64
	for _, p := range ptys {
		tot += p.total
	}
	mu.Unlock()
	return fmt.Sprintf("pid=%d uptime=%ds ptys=%d bytes_read=%d goroutines=%d heap_mb=%d", os.Getpid(), int(time.Since(start).Seconds()), n, tot, runtime.NumGoroutine(), ms.HeapAlloc>>20)
}

func handle(c net.Conn) {
	defer c.Close()
	r := bufio.NewReaderSize(c, 1<<20)
	for {
		line, err := r.ReadString('\n')
		if err != nil {
			return
		}
		line = strings.TrimRight(line, "\r\n")
		f := strings.SplitN(line, " ", 3)
		switch f[0] {
		case "LIST":
			mu.Lock()
			for id, p := range ptys {
				fmt.Fprintf(c, "%d pid=%d bytes=%d\n", id, p.cmd.Process.Pid, p.total)
			}
			mu.Unlock()
			fmt.Fprintln(c, "OK")
		case "NEW":
			n := 1
			if len(f) > 1 {
				fmt.Sscanf(f[1], "%d", &n)
			}
			for i := 0; i < n; i++ {
				p, err := spawn()
				if err != nil {
					fmt.Fprintf(c, "ERR %v\n", err)
					break
				}
				fmt.Fprintf(c, "%d\n", p.id)
			}
			fmt.Fprintln(c, "OK")
		case "TYPE":
			if len(f) < 3 {
				fmt.Fprintln(c, "ERR usage")
				continue
			}
			p := get(f[1])
			if p == nil {
				fmt.Fprintln(c, "ERR nopty")
				continue
			}
			p.master.Write([]byte(f[2] + "\r"))
			fmt.Fprintln(c, "OK")
		case "DUMP":
			p := get(f[1])
			if p == nil {
				fmt.Fprintln(c, "ERR nopty")
				continue
			}
			p.mu.Lock()
			c.Write(p.buf)
			p.mu.Unlock()
			fmt.Fprintf(c, "\nOK total=%d\n", p.total)
		case "STATS":
			fmt.Fprintln(c, stats())
		case "ATTACH":
			p := get(f[1])
			if p == nil {
				fmt.Fprintln(c, "ERR nopty")
				continue
			}
			ch := make(chan []byte, 1024)
			p.mu.Lock()
			c.Write(p.buf)
			p.subs[ch] = true
			p.mu.Unlock()
			done := make(chan struct{})
			go func() { // client keystrokes go to the pty until it disconnects
				io.Copy(p.master, r)
				close(done)
			}()
		loop:
			for {
				select {
				case b := <-ch:
					if _, err := c.Write(b); err != nil {
						break loop
					}
				case <-done:
					break loop
				}
			}
			p.mu.Lock()
			delete(p.subs, ch)
			p.mu.Unlock()
			return
		case "QUIT":
			fmt.Fprintln(c, "OK bye")
			logln("QUIT received, exiting")
			os.Exit(0)
		default:
			fmt.Fprintln(c, "ERR unknown")
		}
	}
}

func daemon(args []string) {
	fs := flag.NewFlagSet("daemon", flag.ExitOnError)
	sock := fs.String("sock", "./tmp/ptyspike.sock", "")
	logp := fs.String("log", "./tmp/ptyspike.log", "")
	tick := fs.Int("tick", 0, "seconds between typed tick commands (0=off)")
	tickcmd := fs.String("tickcmd", "echo tick-$(date +%H:%M:%S)", "")
	shells := fs.Int("shells", 1, "initial shells")
	fs.Parse(args)
	if os.Getenv("PTYSPIKE_CHILD") == "" {
		// detach: re-exec in a new session, stdio to log, then exit parent
		lf, _ := os.OpenFile(*logp, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0644)
		c := exec.Command(os.Args[0], append([]string{"daemon"}, args...)...)
		c.Env = append(os.Environ(), "PTYSPIKE_CHILD=1")
		c.Stdin, c.Stdout, c.Stderr = nil, lf, lf
		c.SysProcAttr = &syscall.SysProcAttr{Setsid: true}
		if err := c.Start(); err != nil {
			fmt.Println("start failed:", err)
			os.Exit(1)
		}
		fmt.Printf("daemon pid %d\n", c.Process.Pid)
		return
	}
	logf, _ = os.OpenFile(*logp, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0644)
	os.Remove(*sock)
	l, err := net.Listen("unix", *sock)
	if err != nil {
		logln("listen: %v", err)
		os.Exit(1)
	}
	logln("START pid=%d ppid=%d sock=%s go=%s", os.Getpid(), os.Getppid(), *sock, runtime.Version())
	for i := 0; i < *shells; i++ {
		if _, err := spawn(); err != nil {
			logln("spawn: %v", err)
		}
	}
	go func() {
		for range time.Tick(60 * time.Second) {
			logln("HEARTBEAT %s", stats())
		}
	}()
	if *tick > 0 {
		go func() {
			for range time.Tick(time.Duration(*tick) * time.Second) {
				mu.Lock()
				list := make([]*pty, 0, len(ptys))
				for _, p := range ptys {
					list = append(list, p)
				}
				mu.Unlock()
				for _, p := range list {
					p.master.Write([]byte(*tickcmd + "\r"))
				}
				logln("TICK typed %q into %d ptys", *tickcmd, len(list))
			}
		}()
	}
	for {
		c, err := l.Accept()
		if err != nil {
			logln("accept: %v", err)
			return
		}
		go handle(c)
	}
}

func client(args []string) {
	fs := flag.NewFlagSet("client", flag.ExitOnError)
	sock := fs.String("sock", "./tmp/ptyspike.sock", "")
	fs.Parse(args)
	c, err := net.DialTimeout("unix", *sock, 3*time.Second)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	defer c.Close()
	req := strings.Join(fs.Args(), " ")
	fmt.Fprintln(c, req)
	if strings.HasPrefix(req, "ATTACH") {
		// attach for -d seconds env, then detach
		d := 2 * time.Second
		c.SetReadDeadline(time.Now().Add(d))
		io.Copy(os.Stdout, c)
		return
	}
	r := bufio.NewReader(c)
	c.SetReadDeadline(time.Now().Add(30 * time.Second))
	for {
		l, err := r.ReadString('\n')
		fmt.Print(l)
		if err != nil || strings.HasPrefix(l, "OK") || strings.HasPrefix(l, "ERR") || (req == "STATS") {
			return
		}
	}
}

func main() {
	if len(os.Args) < 2 {
		fmt.Println("usage: ptyspike daemon|client ...")
		os.Exit(2)
	}
	switch os.Args[1] {
	case "daemon":
		daemon(os.Args[2:])
	case "client":
		client(os.Args[2:])
	}
}

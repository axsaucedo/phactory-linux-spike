package main

// The two ways of running ph for a workflow.
//   inProc  (way B): the core in this process, fake programs, no pty, no
//                    process, no socket except for client steps (net.Pipe).
//   outside (way A): the real daemon binary on a socket, real ptys, fake
//                    programs as real child processes.

import (
	"bufio"
	"encoding/json"
	"fmt"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"syscall"
	"time"
)

type inProc struct {
	c     *Core
	spawn Spawner
	wait  time.Duration
	dir   string
	conns []net.Conn
}

func newInProc(dir string) *inProc {
	return &inProc{c: NewCore(fakeSpawner, filepath.Join(dir, "state.json")), dir: dir, spawn: fakeSpawner}
}

// newInProcPty: the core in this process but with real ptys and real child
// processes (no fake pty interface). Measures what the fake programs buy.
func newInProcPty(dir string) *inProc {
	return &inProc{c: NewCore(ptySpawner, filepath.Join(dir, "state.json")), dir: dir, spawn: ptySpawner, wait: 2 * time.Second}
}

func (t *inProc) Do(r Req) Reply { return t.c.Do(r) }
func (t *inProc) Snap() (Snap, error) {
	var s Snap
	err := json.Unmarshal([]byte(t.c.Do(Req{Op: "state"}).Text), &s)
	return s, err
}
func (t *inProc) Patience() time.Duration { return t.wait }

// Crash: drop the core on the floor, as SIGKILL would, and restore.
func (t *inProc) Crash() error {
	clients := t.c.clients
	for _, p := range t.c.panes {
		p.proc.Kill()
	}
	t.c = NewCore(t.spawn, t.c.statePath)
	if err := t.c.Restore(); err != nil {
		return err
	}
	t.c.clients = clients // the client reconnects
	return nil
}

// Client: a subscriber on an in-memory connection through the real serve().
func (t *inProc) Client(kind string) error {
	a, b := net.Pipe()
	go serve(t.c, a)
	req, _ := json.Marshal(Req{Op: "subscribe"})
	writeFrame(b, 'J', req)
	if _, _, err := readFrame(bufio.NewReader(b)); err != nil {
		return err
	}
	if kind == "gone" {
		b.Close()
	} else {
		t.conns = append(t.conns, b) // never read again
	}
	return nil
}

func (t *inProc) Close() {
	t.c.mu.Lock()
	defer t.c.mu.Unlock()
	for _, c := range t.conns {
		c.Close()
	}
	for _, p := range t.c.panes {
		p.proc.Kill()
	}
}

type outside struct {
	bin, sock, state, log string
	cmd                   *exec.Cmd
	conns                 []net.Conn
}

var sockN = 0

// newOutside starts the daemon binary. Sockets live under a short path
// because macOS caps socket paths at 104 bytes.
func newOutside(bin, dir string) (*outside, error) {
	sockN++
	t := &outside{bin: bin, sock: fmt.Sprintf("%s/.r4-ver-%d-%d.sock", os.Getenv("HOME"), os.Getpid(), sockN),
		state: filepath.Join(dir, "state.json"), log: filepath.Join(dir, "ph.log")}
	return t, t.start(false)
}

func (t *outside) start(restore bool) error {
	args := []string{"daemon", t.sock, t.state, t.log}
	if restore {
		args = append(args, "restore")
	}
	t.cmd = exec.Command(t.bin, args...)
	t.cmd.Env = append(os.Environ(), "PH_ROLE=main")
	t.cmd.Stderr = os.Stderr
	if err := t.cmd.Start(); err != nil {
		return err
	}
	for i := 0; i < 500; i++ { // wait for the socket
		if c, err := net.Dial("unix", t.sock); err == nil {
			c.Close()
			return nil
		}
		time.Sleep(2 * time.Millisecond)
	}
	return fmt.Errorf("daemon did not start")
}

func (t *outside) Do(r Req) Reply {
	rep, c, err := call(t.sock, r)
	if err != nil {
		return Reply{Err: err.Error()}
	}
	c.Close()
	return rep
}

func (t *outside) Snap() (Snap, error) {
	var s Snap
	rep := t.Do(Req{Op: "state"})
	if !rep.OK {
		return s, fmt.Errorf("%s", rep.Err)
	}
	err := json.Unmarshal([]byte(rep.Text), &s)
	return s, err
}

func (t *outside) Patience() time.Duration { return 2 * time.Second }

func (t *outside) Crash() error {
	st, _ := t.Snap()
	t.cmd.Process.Signal(syscall.SIGKILL)
	t.cmd.Wait()
	if err := t.start(true); err != nil {
		return err
	}
	for i := 0; i < st.Clients; i++ {
		t.Do(Req{Op: "attach"})
	}
	return nil
}

func (t *outside) Client(kind string) error {
	rep, c, err := call(t.sock, Req{Op: "subscribe"})
	if err != nil || !rep.OK {
		return fmt.Errorf("subscribe failed: %v %s", err, rep.Err)
	}
	if kind == "gone" {
		c.Close()
	} else {
		t.conns = append(t.conns, c)
	}
	return nil
}

func (t *outside) Close() {
	for _, c := range t.conns {
		c.Close()
	}
	t.cmd.Process.Signal(syscall.SIGTERM)
	t.cmd.Process.Signal(syscall.SIGKILL)
	t.cmd.Wait()
	os.Remove(t.sock)
}

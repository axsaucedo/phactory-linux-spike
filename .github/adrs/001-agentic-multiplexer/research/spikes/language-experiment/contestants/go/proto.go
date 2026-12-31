package main

// Wire protocol, as in round 3: a frame is 1 type byte, a 4-byte big-endian
// length, then the payload. 'J' JSON request or reply, 'O' pane output,
// 'E' status event. One request per connection; "subscribe" turns the
// connection into a stream of 'O' and 'E' frames.

import (
	"bufio"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"net"
	"os"
	"os/signal"
	"runtime/debug"
	"strconv"
	"strings"
	"sync/atomic"
	"syscall"
	"time"
)

type Req struct {
	Op   string   `json:"op"`
	Pane string   `json:"pane,omitempty"` // target pane by name ("" = focused)
	Name string   `json:"name,omitempty"` // name for a new pane
	Cwd  string   `json:"cwd,omitempty"`
	Argv []string `json:"argv,omitempty"`
	Data []byte   `json:"data,omitempty"`
	Cols int      `json:"cols,omitempty"`
	Rows int      `json:"rows,omitempty"`
	A    int      `json:"a,omitempty"`
	B    int      `json:"b,omitempty"`
	Tab  int      `json:"tab,omitempty"`     // move-pane, move-tab: 1-based tab (move-pane: 0 = new tab)
	To   int      `json:"to,omitempty"`      // move-tab: new 1-based position
	Dir  string   `json:"dir,omitempty"`     // move-pane: "v" below, else right
	Hist bool     `json:"history,omitempty"` // read: scrollback too
}

type Reply struct {
	OK   bool   `json:"ok"`
	Err  string `json:"err,omitempty"`
	ID   int    `json:"id,omitempty"`
	Data []byte `json:"data,omitempty"`
	Text string `json:"text,omitempty"`
}

func writeFrame(w io.Writer, t byte, p []byte) error {
	h := [5]byte{t}
	binary.BigEndian.PutUint32(h[1:], uint32(len(p)))
	if _, err := w.Write(append(h[:], p...)); err != nil {
		return err
	}
	return nil
}

func frame(t byte, p []byte) []byte {
	var b strings.Builder
	writeFrame(&b, t, p)
	return []byte(b.String())
}

const maxFrame = 16 << 20

var errTooLarge = errors.New("frame larger than 16 MiB")

// readFrame reads one frame. The length in the header is checked against
// maxFrame and never allocated up front: the payload grows only as bytes
// actually arrive.
func readFrame(r *bufio.Reader) (byte, []byte, error) {
	var h [5]byte
	if _, err := io.ReadFull(r, h[:]); err != nil {
		return 0, nil, err
	}
	n := int64(binary.BigEndian.Uint32(h[1:]))
	if n > maxFrame {
		return h[0], nil, errTooLarge
	}
	p, err := io.ReadAll(io.LimitReader(r, n))
	if err == nil && int64(len(p)) < n {
		err = io.ErrUnexpectedEOF
	}
	return h[0], p, err
}

// call sends one request over the socket and returns the reply.
func call(sock string, req Req) (Reply, net.Conn, error) {
	c, err := net.Dial("unix", sock)
	if err != nil {
		return Reply{}, nil, err
	}
	b, _ := json.Marshal(req)
	if err := writeFrame(c, 'J', b); err != nil {
		c.Close()
		return Reply{}, nil, err
	}
	t, p, err := readFrame(bufio.NewReader(c))
	if err != nil {
		c.Close()
		return Reply{}, nil, err
	}
	var rep Reply
	if t != 'J' || json.Unmarshal(p, &rep) != nil {
		c.Close()
		return Reply{}, nil, fmt.Errorf("bad reply frame %q", t)
	}
	return rep, c, nil
}

// serve: one connection of the socket server. All logic is in Core.Do.
// A request must arrive whole within 5 s. A bad request gets an error reply
// where one can be sent; a panic in a handler is logged with its stack and
// answered as an error instead of taking the daemon and every pane down.
func serve(core *Core, c net.Conn) {
	defer c.Close()
	reply := func(r Reply) {
		c.SetWriteDeadline(time.Now().Add(5 * time.Second))
		out, _ := json.Marshal(r)
		writeFrame(c, 'J', out)
	}
	defer func() {
		if e := recover(); e != nil {
			log.Printf("panic serving a request: %v\n%s", e, debug.Stack())
			reply(Reply{Err: fmt.Sprint("internal error: ", e)})
		}
	}()
	c.SetReadDeadline(time.Now().Add(5 * time.Second))
	t, b, err := readFrame(bufio.NewReader(c))
	if err == errTooLarge {
		reply(Reply{Err: err.Error()})
		return
	}
	if err != nil {
		return // closed, timed out, or cut off mid-frame: nobody to answer
	}
	var req Req
	if t != 'J' {
		reply(Reply{Err: fmt.Sprintf("frame type %q, want J", t)})
		return
	}
	if err := json.Unmarshal(b, &req); err != nil {
		reply(Reply{Err: "bad request: " + err.Error()})
		return
	}
	c.SetReadDeadline(time.Time{})
	if req.Op == "subscribe" {
		s, err := core.Subscribe(c, req.Pane, req.A)
		if err != nil {
			out, _ := json.Marshal(Reply{Err: err.Error()})
			writeFrame(c, 'J', out)
			return
		}
		s.run()
		core.Unsubscribe(s)
		return
	}
	reply(core.Do(req))
}

func runDaemon(sock, statePath, logPath string, restore bool) int {
	// A live daemon on the socket is left alone; a stale file is removed.
	if probe, err := net.DialTimeout("unix", sock, time.Second); err == nil {
		probe.Close()
		log.Printf("another daemon is listening on %s", sock)
		return 1
	}
	os.Remove(sock)
	ln, err := net.Listen("unix", sock)
	if err != nil {
		log.Print(err)
		return 1
	}
	core := NewCore(ptySpawner, statePath)
	core.defaultArgv = defaultArgv()
	if n, err := strconv.ParseUint(os.Getenv("PH_SCROLLBACK_BYTES"), 10, 64); err == nil {
		core.scrollback = uint(n)
	}
	if n, err := strconv.Atoi(os.Getenv("PH_CLIENT_BUFFER")); err == nil && n > 0 {
		core.clientBuf = n
	}
	if logPath != "" {
		core.logf, _ = os.OpenFile(logPath, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0o600)
	}
	signal.Ignore(syscall.SIGPIPE)
	term := make(chan os.Signal, 1)
	signal.Notify(term, syscall.SIGTERM, syscall.SIGINT)
	var stopping atomic.Bool
	go func() {
		<-term
		stopping.Store(true)
		time.AfterFunc(3*time.Second, func() { os.Exit(0) }) // even if the core is wedged
		ln.Close()
		core.Shutdown()
		os.Exit(0)
	}()
	if restore {
		if err := core.Restore(); err != nil {
			log.Printf("restore: %v", err)
		}
	}
	for {
		c, err := ln.Accept()
		if err != nil {
			if stopping.Load() {
				select {} // the signal goroutine exits the process
			}
			log.Printf("accept: %v", err) // e.g. out of fds: back off, keep serving
			time.Sleep(100 * time.Millisecond)
			continue
		}
		go serve(core, c)
	}
}

func jsonReply(r Reply) ([]byte, error) { return json.Marshal(r) }

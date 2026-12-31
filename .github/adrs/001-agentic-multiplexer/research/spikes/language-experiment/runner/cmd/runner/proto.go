package main

// The wire protocol as protocol.md states it: a frame is 1 type byte, a 4-byte
// big-endian length, then the payload. 'J' is a JSON request or reply.
// One request per connection, except "subscribe", which turns the connection
// into a stream of 'R' (redraw), 'O' (output) and 'E' (event) frames.

import (
	"bufio"
	"encoding/binary"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"time"
)

type Req struct {
	Op      string   `json:"op"`
	Pane    string   `json:"pane,omitempty"`
	Name    string   `json:"name,omitempty"`
	Cwd     string   `json:"cwd,omitempty"`
	Argv    []string `json:"argv,omitempty"`
	Data    []byte   `json:"data,omitempty"` // base64 in JSON
	Cols    int      `json:"cols,omitempty"`
	Rows    int      `json:"rows,omitempty"`
	A       int      `json:"a,omitempty"`
	B       int      `json:"b,omitempty"`
	History bool     `json:"history,omitempty"` // read
	Tab     int      `json:"tab,omitempty"`     // move-pane, move-tab
	To      int      `json:"to,omitempty"`      // move-tab
	Dir     string   `json:"dir,omitempty"`     // move-pane
}

type Reply struct {
	OK   bool   `json:"ok"`
	Err  string `json:"err,omitempty"`
	ID   int    `json:"id,omitempty"`
	Data []byte `json:"data,omitempty"`
	Text string `json:"text,omitempty"`
}

type SPane struct {
	Name   string   `json:"name"`
	X      int      `json:"x"`
	Y      int      `json:"y"`
	W      int      `json:"w"`
	H      int      `json:"h"`
	TermW  int      `json:"term_w"`
	TermH  int      `json:"term_h"`
	Title  string   `json:"title,omitempty"`
	State  string   `json:"state"`
	Kind   string   `json:"kind,omitempty"`
	Unseen bool     `json:"unseen,omitempty"`
	Text   string   `json:"text"`
	Cursor string   `json:"cursor"`
	Redraw string   `json:"redraw,omitempty"`
	Argv   []string `json:"argv"`
	Pid    int      `json:"pid,omitempty"`  // feature 1
	Exit   string   `json:"exit,omitempty"` // feature 1
	Mode   string   `json:"mode,omitempty"` // feature 5
}

type STab struct {
	Active bool    `json:"active"`
	Mark   string  `json:"mark"`
	Panes  []SPane `json:"panes"`
}

type Snap struct {
	Cols      int    `json:"cols"`
	Rows      int    `json:"rows"`
	Focus     string `json:"focus"`
	Clients   int    `json:"clients"`
	Subs      int    `json:"subs"`
	Drops     int    `json:"drops"` // feature 4
	Unhandled int    `json:"unhandled"`
	Tabs      []STab `json:"tabs"`
}

func writeFrame(w io.Writer, t byte, p []byte) error {
	h := [5]byte{t}
	binary.BigEndian.PutUint32(h[1:], uint32(len(p)))
	_, err := w.Write(append(h[:], p...))
	return err
}

// readFrame refuses frames over max bytes (0 = 64 MiB).
func readFrame(r *bufio.Reader, max int) (byte, []byte, error) {
	if max == 0 {
		max = 64 << 20
	}
	var h [5]byte
	if _, err := io.ReadFull(r, h[:]); err != nil {
		return 0, nil, err
	}
	n := int(binary.BigEndian.Uint32(h[1:]))
	if n > max {
		return 0, nil, fmt.Errorf("frame of %d bytes is over the %d limit", n, max)
	}
	p := make([]byte, n)
	_, err := io.ReadFull(r, p)
	return h[0], p, err
}

// call sends one request and returns the reply and the open connection.
func call(sock string, req Req, timeout time.Duration) (Reply, net.Conn, *bufio.Reader, error) {
	c, err := net.DialTimeout("unix", sock, timeout)
	if err != nil {
		return Reply{}, nil, nil, err
	}
	c.SetDeadline(time.Now().Add(timeout))
	b, _ := json.Marshal(req)
	if err := writeFrame(c, 'J', b); err != nil {
		c.Close()
		return Reply{}, nil, nil, err
	}
	br := bufio.NewReader(c)
	t, p, err := readFrame(br, 0)
	if err != nil {
		c.Close()
		return Reply{}, nil, nil, err
	}
	var rep Reply
	if t != 'J' || json.Unmarshal(p, &rep) != nil {
		c.Close()
		return Reply{}, nil, nil, fmt.Errorf("bad reply frame %q", t)
	}
	c.SetDeadline(time.Time{})
	return rep, c, br, nil
}

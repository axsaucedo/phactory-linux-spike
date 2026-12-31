package main

// Wire protocol, as in round 3: a frame is 1 type byte, a 4-byte big-endian
// length, then the payload. 'J' JSON request or reply, 'O' pane output,
// 'E' status event. One request per connection; "subscribe" turns the
// connection into a stream of 'O' and 'E' frames.

import (
	"bufio"
	"encoding/binary"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"strings"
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

func readFrame(r *bufio.Reader) (byte, []byte, error) {
	var h [5]byte
	if _, err := io.ReadFull(r, h[:]); err != nil {
		return 0, nil, err
	}
	p := make([]byte, binary.BigEndian.Uint32(h[1:]))
	_, err := io.ReadFull(r, p)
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
func serve(core *Core, c net.Conn) {
	defer c.Close()
	t, b, err := readFrame(bufio.NewReader(c))
	var req Req
	if err != nil || t != 'J' || json.Unmarshal(b, &req) != nil {
		return
	}
	if req.Op == "subscribe" {
		s := core.Subscribe(max(16, req.A))
		ok, _ := json.Marshal(Reply{OK: true})
		writeFrame(c, 'J', ok)
		for f := range s.ch {
			if _, err := c.Write(f); err != nil {
				break
			}
		}
		core.Unsubscribe(s)
		return
	}
	out, _ := json.Marshal(core.Do(req))
	writeFrame(c, 'J', out)
}

package main

// Wire protocol: every message is a frame of 1 type byte, a 4-byte big-endian
// length, then the payload.
//   'J' JSON request (client to daemon) or JSON reply (daemon to client)
//   'O' raw pane output bytes (daemon to a subscribed client)
//   'E' JSON status event (daemon to a subscribed client)
//   'I' raw input bytes for the subscribed pane (client to daemon)
// After a "subscribe" or "events" request the connection becomes a stream.

import (
	"bufio"
	"encoding/binary"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"os"
	"path/filepath"
)

type Req struct {
	Op   string   `json:"op"`
	ID   int      `json:"id,omitempty"`
	Cwd  string   `json:"cwd,omitempty"`
	Argv []string `json:"argv,omitempty"`
	Env  []string `json:"env,omitempty"`
	Data []byte   `json:"data,omitempty"`
	Cols int      `json:"cols,omitempty"`
	Rows int      `json:"rows,omitempty"`
	A    int      `json:"a,omitempty"`
	B    int      `json:"b,omitempty"`
	// term-native: layout and the native view showing a pane
	Name  string `json:"name,omitempty"`
	Tab   string `json:"tab,omitempty"`
	Split string `json:"split,omitempty"` // "right" or "down", relative to the previous pane in the tab
	View  string `json:"view,omitempty"`  // e.g. "tty:/dev/ttys012" or "ghostty:<terminal id>"
}

type Status struct {
	State string `json:"state"`
	Kind  string `json:"kind,omitempty"`
	Msg   string `json:"msg,omitempty"`
	App   string `json:"app,omitempty"`
}

type PaneInfo struct {
	ID         int      `json:"id"`
	Pid        int      `json:"pid"`
	Argv       []string `json:"argv"`
	Cwd        string   `json:"cwd"`
	Cols       int      `json:"cols"`
	Rows       int      `json:"rows"`
	Bytes      int64    `json:"bytes"`
	Exited     bool     `json:"exited"`
	Status     Status   `json:"status"`
	Title      string   `json:"title,omitempty"`
	Scrollback int      `json:"scrollback"`
	Name       string   `json:"name"`
	Tab        string   `json:"tab"`
	Split      string   `json:"split,omitempty"`
	Ord        int      `json:"ord"`
	CwdNow     string   `json:"cwd_now,omitempty"`
	Views      []string `json:"views,omitempty"`
}

type Reply struct {
	OK    bool       `json:"ok"`
	Err   string     `json:"err,omitempty"`
	ID    int        `json:"id,omitempty"`
	Panes []PaneInfo `json:"panes,omitempty"`
	Data  []byte     `json:"data,omitempty"`
	Text  string     `json:"text,omitempty"`
	Cols  int        `json:"cols,omitempty"`
	Rows  int        `json:"rows,omitempty"`
}

type Event struct {
	Pane   int    `json:"pane"`
	Status Status `json:"status"`
	Exited bool   `json:"exited,omitempty"`
	Name   string `json:"name,omitempty"`
	CwdNow string `json:"cwd_now,omitempty"`
}

func writeFrame(w io.Writer, t byte, p []byte) error {
	h := [5]byte{t}
	binary.BigEndian.PutUint32(h[1:], uint32(len(p)))
	if _, err := w.Write(h[:]); err != nil {
		return err
	}
	_, err := w.Write(p)
	return err
}

func writeJSON(w io.Writer, t byte, v any) error {
	b, _ := json.Marshal(v)
	return writeFrame(w, t, b)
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

func sockPath() string {
	if s := os.Getenv("AMUX_SOCK"); s != "" {
		return s
	}
	h, _ := os.UserHomeDir()
	return filepath.Join(h, ".r3-term-native.sock")
}

// call sends one request and returns the reply; conn stays open for streams.
func call(req Req) (Reply, net.Conn, *bufio.Reader, error) {
	c, err := net.Dial("unix", sockPath())
	if err != nil {
		return Reply{}, nil, nil, err
	}
	if err := writeJSON(c, 'J', req); err != nil {
		return Reply{}, nil, nil, err
	}
	r := bufio.NewReaderSize(c, 1<<16)
	t, p, err := readFrame(r)
	if err != nil {
		return Reply{}, nil, nil, err
	}
	var rep Reply
	if t != 'J' || json.Unmarshal(p, &rep) != nil {
		return Reply{}, nil, nil, fmt.Errorf("bad reply frame %q", t)
	}
	return rep, c, r, nil
}

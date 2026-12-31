package main

// Stream clients. A client that sends "subscribe" gets its reply and then a
// stream of frames on the same connection. With a pane name it gets one R
// frame (a redraw of that pane) and then every byte of that pane's output
// as O frames. Without one it gets every pane's output and status events,
// as in round 4.
//
// Frames are queued per client in memory and written by the client's own
// goroutine, so a slow client never blocks the pane, the core lock, or
// other clients. The queue has a budget: PH_CLIENT_BUFFER bytes for a pane
// stream (nothing is lost under it), or a number of frames for the old
// all-panes stream. Over budget the connection is closed and counted in
// drops. A reader goroutine notices a client that hangs up even when no
// output is flowing, so a vanished client never leaks its fd.

import (
	"errors"
	"io"
	"net"
	"sync"
)

type Sub struct {
	conn    net.Conn
	pane    int // 0: every pane (the old stream)
	mu      sync.Mutex
	cond    *sync.Cond
	q       [][]byte
	pending int // bytes queued and not yet written
	limit   int // bytes for a pane stream, frames for the old stream
	closed  bool
}

// push queues a frame; false means the client is over its budget.
func (s *Sub) push(f []byte) bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return true
	}
	s.q = append(s.q, f)
	s.pending += len(f)
	s.cond.Signal()
	if s.pane == 0 {
		return len(s.q) <= s.limit
	}
	return s.pending <= s.limit
}

func (s *Sub) close() {
	s.mu.Lock()
	defer s.mu.Unlock()
	if !s.closed {
		s.closed = true
		s.q = nil
		s.cond.Signal()
		s.conn.Close()
	}
}

// run writes queued frames until the client or the daemon closes.
func (s *Sub) run() {
	go func() { // a client that hangs up, even when nothing is being written
		io.Copy(io.Discard, s.conn)
		s.close()
	}()
	for {
		s.mu.Lock()
		for len(s.q) == 0 && !s.closed {
			s.cond.Wait()
		}
		if s.closed {
			s.mu.Unlock()
			return
		}
		batch := s.q
		s.q = nil
		s.mu.Unlock()
		n := 0
		var err error
		for _, f := range batch {
			if _, err = s.conn.Write(f); err != nil {
				break
			}
			n += len(f)
		}
		s.mu.Lock()
		s.pending -= n
		s.mu.Unlock()
		if err != nil {
			s.close()
			return
		}
	}
}

// Subscribe registers a stream client. Its first queued frames are the ok
// reply and, for a pane stream, the pane's redraw, both taken under the
// core lock so no output can slip in between.
func (c *Core) Subscribe(conn net.Conn, pane string, frames int) (*Sub, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	s := &Sub{conn: conn, limit: max(16, frames)}
	s.cond = sync.NewCond(&s.mu)
	ok, _ := jsonReply(Reply{OK: true})
	s.push(frame('J', ok))
	if pane != "" {
		p := c.byName(pane)
		if p == nil {
			return nil, errors.New("no such pane " + pane)
		}
		b, err := redraw(p.term)
		if err != nil {
			return nil, err
		}
		s.pane, s.limit = p.id, c.clientBuf
		s.push(frame('R', b))
	}
	c.subs[s] = true
	return s, nil
}

func (c *Core) Unsubscribe(s *Sub) {
	s.close()
	c.mu.Lock()
	defer c.mu.Unlock()
	delete(c.subs, s)
}

// broadcast queues a frame for every client that wants it: pane output
// (pane > 0) for that pane's streams and the old streams, status events
// (pane -1) for the old streams only. A client over budget is dropped.
func (c *Core) broadcast(pane int, f []byte) {
	for s := range c.subs {
		if s.pane != 0 && s.pane != pane {
			continue
		}
		if !s.push(f) {
			s.close()
			delete(c.subs, s)
			c.drops++
		}
	}
}

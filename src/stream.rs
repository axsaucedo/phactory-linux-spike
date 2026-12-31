// Stream clients (protocol.md sections 7 and 9). The core pushes frames into
// a client's queue and never waits; a writer thread drains it to the socket.
// With nothing queued the core hands a small frame to the socket itself, when
// it has room, which spares the echo of a key a thread's waking up.
// The queue counts the bytes the client has not read yet (queued plus the
// frame being written). Over the budget, or over the frame limit of an old
// style all-panes stream, the client is closed: its socket is shut down,
// which also wakes a writer blocked on a full socket.
use crate::layout::PaneId;
use std::collections::VecDeque;
use std::io::Write;
use std::net::Shutdown;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex};

/// A socket that polls as writable takes at least this much (SO_SNDLOWAT).
const ROOM: usize = 2048;
/// How many bytes a client may leave unread before it is closed.
const BUDGET: usize = 8 << 20;

#[derive(Default)]
struct Q {
    frames: VecDeque<Vec<u8>>,
    bytes: usize,
    closed: bool,
    /// Nothing more comes: close once what is queued has been sent.
    ending: bool,
}

pub struct Sub {
    pub id: u64,
    pub pane: Option<PaneId>,
    q: Arc<(Mutex<Q>, Condvar)>,
    sock: UnixStream,
    max_frames: usize,
}

pub fn start(id: u64, pane: Option<PaneId>, sock: UnixStream, max_frames: usize) -> Option<Sub> {
    let q = Arc::new((Mutex::new(Q::default()), Condvar::new()));
    let mut w = sock.try_clone().ok()?;
    let _ = w.set_write_timeout(None);
    let wq = q.clone();
    std::thread::Builder::new()
        .name(format!("stream-{id}"))
        .spawn(move || {
            loop {
                let f = {
                    let (m, cv) = &*wq;
                    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
                    while g.frames.is_empty() && !g.closed && !g.ending {
                        g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
                    }
                    if g.closed || g.frames.is_empty() {
                        break;
                    }
                    g.frames.pop_front()
                };
                let Some(f) = f else { continue };
                let ok = w.write_all(&f).is_ok();
                let mut g = wq.0.lock().unwrap_or_else(|e| e.into_inner());
                g.bytes = g.bytes.saturating_sub(f.len());
                if !ok {
                    g.closed = true;
                    break;
                }
            }
            let _ = w.shutdown(Shutdown::Both);
        })
        .ok()?;
    Some(Sub { id, pane, q, sock, max_frames })
}

impl Sub {
    /// Queue a frame. False means the client is over its budget (or already
    /// gone) and must be dropped.
    pub fn push(&self, f: &[u8]) -> bool {
        let (m, cv) = &*self.q;
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        if g.closed || g.bytes + f.len() > BUDGET || g.frames.len() >= self.max_frames {
            return false;
        }
        // Nothing unwritten means the writer sleeps, and it cannot wake up
        // for more while we hold the lock, so the frames stay in order.
        if g.bytes == 0 && !g.ending && self.sent_now(f) {
            return true;
        }
        g.bytes += f.len();
        g.frames.push_back(f.to_vec());
        cv.notify_one();
        true
    }

    /// Write a frame that the socket takes whole without waiting. macOS does
    /// not heed MSG_DONTWAIT here, and O_NONBLOCK would hold for the threads
    /// that share the socket, so it is asked for room first.
    fn sent_now(&self, f: &[u8]) -> bool {
        let mut p = libc::pollfd { fd: self.sock.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
        // SAFETY: one valid pollfd, and no wait.
        f.len() <= ROOM && unsafe { libc::poll(&mut p, 1, 0) } == 1 && p.revents == libc::POLLOUT && (&self.sock).write_all(f).is_ok()
    }

    /// Bytes queued and not yet written to the client.
    pub fn queued(&self) -> usize {
        self.q.0.lock().unwrap_or_else(|e| e.into_inner()).bytes
    }

    /// Close the stream after everything queued has reached the client.
    pub fn end(&self) {
        let (m, cv) = &*self.q;
        m.lock().unwrap_or_else(|e| e.into_inner()).ending = true;
        cv.notify_all();
    }

    pub fn close(&self) {
        let (m, cv) = &*self.q;
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        g.closed = true;
        g.frames.clear();
        cv.notify_all();
        let _ = self.sock.shutdown(Shutdown::Both);
    }
}

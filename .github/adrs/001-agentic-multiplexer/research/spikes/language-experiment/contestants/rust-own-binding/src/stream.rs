// Stream clients (protocol.md sections 7 and 9). The core pushes frames into
// a client's queue and never waits; a writer thread drains it to the socket.
// The queue counts the bytes the client has not read yet (queued plus the
// frame being written). Over the budget, or over the frame limit of an old
// style all-panes stream, the client is closed: its socket is shut down,
// which also wakes a writer blocked on a full socket.
use crate::layout::PaneId;
use std::collections::VecDeque;
use std::io::Write;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex};

#[derive(Default)]
struct Q {
    frames: VecDeque<Vec<u8>>,
    bytes: usize,
    closed: bool,
}

pub struct Sub {
    pub id: u64,
    pub pane: Option<PaneId>,
    q: Arc<(Mutex<Q>, Condvar)>,
    sock: UnixStream,
    budget: usize,
    max_frames: usize,
}

pub fn start(id: u64, pane: Option<PaneId>, sock: UnixStream, budget: usize, max_frames: usize) -> Option<Sub> {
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
                    while g.frames.is_empty() && !g.closed {
                        g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
                    }
                    if g.closed {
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
    Some(Sub { id, pane, q, sock, budget, max_frames })
}

impl Sub {
    /// Queue a frame. False means the client is over its budget (or already
    /// gone) and must be dropped.
    pub fn push(&self, f: &[u8]) -> bool {
        let (m, cv) = &*self.q;
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        if g.closed || g.bytes + f.len() > self.budget || g.frames.len() >= self.max_frames {
            return false;
        }
        g.bytes += f.len();
        g.frames.push_back(f.to_vec());
        cv.notify_one();
        true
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

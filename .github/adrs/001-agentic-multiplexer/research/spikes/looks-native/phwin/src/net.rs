// The daemon, seen from a window: one-shot requests on a worker thread (in
// order, so typing never blocks the main thread) and one stream per pane.
use crate::proto;
use dispatch2::DispatchQueue;
use serde_json::{Value, json};
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};

pub enum Msg {
    Bytes(String, Vec<u8>),
    Redraw(String, Vec<u8>),
    State(Value),
    Command(String),
    Quit,
}

/// Messages for the main thread. One wake-up drains everything that came.
#[derive(Clone)]
pub struct Inbox(Arc<(Mutex<Vec<Msg>>, AtomicBool)>);
impl Inbox {
    pub fn new() -> Inbox { Inbox(Arc::new((Mutex::new(Vec::new()), AtomicBool::new(false)))) }
    pub fn put(&self, m: Msg) {
        self.0.0.lock().unwrap().push(m);
        if !self.0.1.swap(true, Ordering::AcqRel) {
            DispatchQueue::main().exec_async(crate::drain);
        }
    }
    pub fn take(&self) -> Vec<Msg> {
        self.0.1.store(false, Ordering::Release);
        std::mem::take(&mut self.0.0.lock().unwrap())
    }
}

pub fn b64(b: &[u8]) -> String { base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b) }

pub fn call(sock: &str, mut req: Value) -> Option<Value> {
    req["v"] = json!(proto::PROTO);
    let go = || -> Result<Value, String> {
        let mut s = UnixStream::connect(sock).map_err(|e| format!("connect: {e}"))?;
        // proto::read_frame sets a timeout before each read, which macOS
        // refuses once the daemon has replied and closed. Set it here, once.
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        proto::write_json(&mut s, &req).map_err(|e| format!("write: {e}"))?;
        let mut b = Vec::new();
        s.read_to_end(&mut b).map_err(|e| format!("read: {e}"))?;
        serde_json::from_slice(b.get(5..).unwrap_or(&[])).map_err(|e| e.to_string())
    };
    go().map_err(|e| eprintln!("phwin: {}: {e}", req["op"])).ok()
}

/// Requests in order, each followed by a fresh look at the state. The daemon
/// has no "layout changed" event yet, so the state is also asked for every
/// 100 ms (a real client would subscribe to it).
pub fn worker(sock: String, inbox: Inbox) -> Sender<Value> {
    let (tx, rx): (Sender<Value>, Receiver<Value>) = channel();
    std::thread::spawn(move || {
        let mut last = String::new();
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(req) => {
                    let mut looks = req["op"] != "send";
                    call(&sock, req);
                    while let Ok(r) = rx.try_recv() {
                        looks |= r["op"] != "send";
                        call(&sock, r);
                    }
                    if !looks { continue }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => return,
            }
            let Some(r) = call(&sock, json!({"op": "state"})) else { eprintln!("phwin: the daemon is gone"); inbox.put(Msg::Quit); return };
            let t = r["text"].as_str().unwrap_or("");
            let Ok(mut v) = serde_json::from_str::<Value>(t) else { continue };
            // Only what the chrome shows: screen text changes all the time.
            for tab in v["tabs"].as_array_mut().into_iter().flatten() {
                for p in tab["panes"].as_array_mut().into_iter().flatten() {
                    for k in ["text", "cursor", "title", "redraw"] { p[k] = Value::Null }
                }
            }
            let s = v.to_string();
            if s != last {
                last = s;
                inbox.put(Msg::State(v));
            }
        }
    });
    tx
}

/// Follow one pane: a redraw, then its raw output, as `ph attach <pane>` gets.
pub fn follow(sock: String, pane: String, inbox: Inbox) {
    std::thread::spawn(move || {
        let Ok(mut s) = UnixStream::connect(&sock) else { return };
        if proto::write_json(&mut s, &json!({"op": "subscribe", "pane": pane, "v": proto::PROTO})).is_err() { return }
        let far = Instant::now() + Duration::from_secs(86400 * 365);
        while let Ok((k, b)) = proto::read_frame(&mut s, far) {
            match k {
                b'R' => inbox.put(Msg::Redraw(pane.clone(), b)),
                b'O' => inbox.put(Msg::Bytes(pane.clone(), b)),
                _ => {}
            }
        }
    });
}

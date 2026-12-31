// The socket side: refuse to replace a live daemon, accept connections, read
// one request per connection with a deadline and a size limit, hand it to the
// core, write the reply. A subscribe connection becomes a stream.
use crate::core::{Config, Core, Msg};
use crate::proto::{self, ReadErr, Reply, Req};
use std::io::Read;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, sync_channel};
use std::time::{Duration, Instant};

/// A connection that has not sent a whole request by then is closed.
const REQUEST_DEADLINE: Duration = Duration::from_secs(5);
/// Connections being served at once; more are closed at once.
const MAX_CONNS: usize = 512;

pub struct Args {
    pub sock: String,
    pub state: String,
    pub restore: bool,
}

pub fn run(a: Args) -> i32 {
    // Block the stop signals before any thread exists, so only the signal
    // thread below sees them. Pane programs get a clean mask from std's spawn.
    // SAFETY: sigset_t is plain data, filled by sigemptyset/sigaddset.
    let mut set: libc::sigset_t = unsafe { std::mem::zeroed() };
    // SAFETY: valid pointer to a sigset_t we own.
    unsafe {
        libc::sigemptyset(&mut set);
        for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            libc::sigaddset(&mut set, s);
        }
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }

    if let Ok(meta) = std::fs::symlink_metadata(&a.sock) {
        if UnixStream::connect(&a.sock).is_ok() {
            eprintln!("ph: another daemon answers on {}; leaving it alone", a.sock);
            return 1;
        }
        if !meta.file_type().is_socket() {
            eprintln!("ph: {} exists and is not a socket", a.sock);
            return 1;
        }
        let _ = std::fs::remove_file(&a.sock);
    }
    Core::kill_orphans(&a.state);
    let listener = match UnixListener::bind(&a.sock) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("ph: cannot listen on {}: {e}", a.sock);
            return 1;
        }
    };
    let _ = std::fs::set_permissions(&a.sock, std::fs::Permissions::from_mode(0o600));

    let (tx, rx) = std::sync::mpsc::channel::<Msg>();
    let stx = tx.clone();
    std::thread::spawn(move || {
        let mut sig = 0;
        // SAFETY: sigwait on the set blocked above, with a valid out-pointer.
        while unsafe { libc::sigwait(&set, &mut sig) } == 0 {
            eprintln!("ph: signal {sig}, stopping");
            let _ = stx.send(Msg::Shutdown);
        }
    });

    let dir = std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_else(|_| "/".into());
    let default_argv: Vec<String> = std::env::var("PH_DEFAULT_CMD")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| std::env::var("SHELL").ok())
        .unwrap_or_else(|| "/bin/sh".into())
        .split_whitespace()
        .map(String::from)
        .collect();
    let num = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(d);
    let cfg = Config {
        state_path: a.state.clone(),
        dir,
        default_argv,
        scrollback_bytes: num("PH_SCROLLBACK_BYTES", 10 << 20),
        client_buffer: num("PH_CLIENT_BUFFER", 8 << 20),
    };
    let mut core = Core::new(cfg, tx.clone());
    if a.restore {
        core.restore();
    }
    let ltx = tx.clone();
    std::thread::spawn(move || accept_loop(listener, ltx));
    eprintln!("ph: daemon pid {} on {}", std::process::id(), a.sock);
    drop(tx);
    core.run(rx, &a.sock);
    0
}

fn accept_loop(l: UnixListener, tx: Sender<Msg>) {
    let live = Arc::new(AtomicUsize::new(0));
    let next_sub = Arc::new(AtomicU64::new(1));
    for s in l.incoming() {
        let Ok(s) = s else {
            std::thread::sleep(Duration::from_millis(10)); // EMFILE and friends
            continue;
        };
        if live.load(Ordering::SeqCst) >= MAX_CONNS {
            continue; // dropped: closes it
        }
        live.fetch_add(1, Ordering::SeqCst);
        let (tx, live2, ns) = (tx.clone(), live.clone(), next_sub.clone());
        let spawned = std::thread::Builder::new().name("conn".into()).spawn(move || {
            serve(s, tx, &ns);
            live2.fetch_sub(1, Ordering::SeqCst);
        });
        if spawned.is_err() {
            live.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

fn serve(mut s: UnixStream, tx: Sender<Msg>, next_sub: &AtomicU64) {
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    let reply = |s: &mut UnixStream, r: Reply| {
        let _ = proto::write_json(s, &r);
    };
    let (kind, payload) = match proto::read_frame(&mut s, Instant::now() + REQUEST_DEADLINE) {
        Ok(f) => f,
        Err(ReadErr::Gone) => return,
        Err(ReadErr::Bad(e)) => return reply(&mut s, Reply::err(e)),
    };
    if kind != b'J' {
        return reply(&mut s, Reply::err(format!("frame type {:?} is not J", kind as char)));
    }
    let req: Req = match serde_json::from_slice(&payload) {
        Ok(r) => r,
        Err(e) => return reply(&mut s, Reply::err(format!("bad request: {e}"))),
    };
    let is_sub = req.op == "subscribe";
    let conn = if is_sub {
        let id = next_sub.fetch_add(1, Ordering::SeqCst);
        match s.try_clone() {
            Ok(c) => Some((id, c)),
            Err(_) => return,
        }
    } else {
        None
    };
    let sid = conn.as_ref().map(|c| c.0);
    let (rtx, rrx) = sync_channel(1);
    if tx.send(Msg::Req(Box::new(req), conn, rtx)).is_err() {
        return;
    }
    match rrx.recv() {
        Ok(Some(r)) => reply(&mut s, r),
        Ok(None) => {
            // Now a stream: the writer thread sends; here we only notice the
            // client going away (anything it sends is ignored).
            let _ = s.set_read_timeout(None);
            let mut buf = [0u8; 4096];
            while matches!(s.read(&mut buf), Ok(n) if n > 0) {}
            if let Some(id) = sid {
                let _ = tx.send(Msg::SubGone(id));
            }
        }
        Err(_) => {}
    }
}

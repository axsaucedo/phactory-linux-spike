// The socket side: refuse to replace a live daemon, accept connections, read
// one request per connection with a deadline and a size limit, hand it to the
// core, write the reply. A subscribe connection becomes a stream.
use crate::ended;
use crate::core::{Config, Core, Msg, OWED};
use crate::proc;
use crate::proto::{self, ReadErr, Reply, Req};
use crate::pty;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, sync_channel};
use std::time::{Duration, Instant};

/// A connection that has not sent a whole request by then is closed.
const REQUEST_DEADLINE: Duration = Duration::from_secs(5);

/// How long ph is patient with somebody who stops in the middle. A test makes it short, so that it need not wait the 5 s out.
fn patience(usual: Duration) -> Duration {
    static SHORT: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    SHORT.get_or_init(|| std::env::var("PH_PATIENCE_MS").ok()?.parse().ok()).map_or(usual, Duration::from_millis)
}

/// How long a new daemon waits for another one that has the lock and does not answer.
const LOCK_WAIT: Duration = Duration::from_secs(2);
/// And for one that says it is stopping. On a busy Mac that takes seconds, and nobody tries again.
pub const STOP_WAIT: Duration = Duration::from_secs(30);
/// Connections being served at once; more are refused.
const MAX_CONNS: usize = 512;

pub struct Args {
    pub sock: String,
    pub state: String,
    pub log: String,
    pub restore: bool,
}

pub fn run(a: Args) -> i32 {
    // Each start says how far it is: one that once said nothing for 15 s left no trace of where it stood.
    let (began, pid) = (std::time::Instant::now(), std::process::id());
    eprintln!("ph: pid {pid} begins");
    // Block the stop signals and SIGCHLD before any thread exists, so only the
    // two signal threads below see them. A child inherits the mask, so pty::spawn
    // clears it for pane programs.
    // SAFETY: sigset_t is plain data, filled by sigemptyset/sigaddset.
    let mut set: libc::sigset_t = unsafe { std::mem::zeroed() };
    // SAFETY: valid pointer to a sigset_t we own.
    unsafe {
        libc::sigemptyset(&mut set);
        for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGCHLD] {
            libc::sigaddset(&mut set, s);
        }
        // Without a handler a SIGCHLD is dropped, not kept for sigwait. This
        // one never runs.
        extern "C" fn never(_: libc::c_int) {}
        libc::signal(libc::SIGCHLD, never as *const () as libc::sighandler_t);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
    proc::real(&[&a.sock, &a.state]);
    proto::DAEMON.store(true, Ordering::Relaxed);
    ended::listen();
    let leaving = ended::Leaving::watch();

    pty::raise_file_limit();
    // Held until this process ends, however it ends.
    let _lock = match lock(&a.sock) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("ph: {e}");
            return 1;
        }
    };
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
    Core::kill_orphans(&a.state, &a.sock);
    // Nobody else's from the first moment on. No other thread makes a file yet.
    // SAFETY: umask only sets the mask of this process, which is put back at once.
    let mask = unsafe { libc::umask(0o177) };
    let bound = UnixListener::bind(&a.sock).and_then(|l| std::fs::set_permissions(&a.sock, std::fs::Permissions::from_mode(0o600)).map(|_| l));
    // SAFETY: as above.
    unsafe { libc::umask(mask) };
    let listener = match bound {
        Ok(l) => l,
        Err(e) => {
            eprintln!("ph: cannot listen on {}: {e}", a.sock);
            return 1;
        }
    };
    eprintln!("ph: pid {pid} has its socket after {} ms", began.elapsed().as_millis());

    let (tx, rx) = std::sync::mpsc::channel::<Msg>();
    let stx = tx.clone();
    std::thread::spawn(move || while stx.send(if ended::wait(&set, &leaving) { Msg::AppEnded } else { Msg::Shutdown }).is_ok() {});
    let stx = tx.clone();
    std::thread::spawn(move || {
        // SIGTERM is for the thread above.
        // SAFETY: a copy of the set, which we own.
        unsafe { libc::sigdelset(&mut set, libc::SIGTERM) };
        let mut sig = 0;
        // SAFETY: sigwait on the set blocked above, with a valid out-pointer.
        while unsafe { libc::sigwait(&set, &mut sig) } == 0 {
            let _ = stx.send(if sig == libc::SIGCHLD {
                Msg::Exited
            } else {
                eprintln!("ph: signal {sig}, stopping");
                Msg::Shutdown
            });
        }
    });

    let dir = std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_else(|_| "/".into());
    let default_argv: Vec<String> = std::env::var("PH_DEFAULT_CMD")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|c| c.split_whitespace().map(String::from).collect())
        // A new pane runs the owner's shell as a login, interactive shell.
        .unwrap_or_else(|| vec![std::env::var("SHELL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/bin/sh".into()), "-l".into(), "-i".into()]);
    let num = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(d);
    let cfg = Config {
        state_path: a.state.clone(),
        log_path: a.log.clone(),
        sock_path: a.sock.clone(),
        dir,
        default_argv,
        // About 50,000 rows of a 118-column pane:
        // libghostty-vt keeps about 1 KiB per row at that width.
        scrollback_bytes: num("PH_SCROLLBACK_BYTES", 48 << 20),
    };
    // Before a session comes back, which is started with them. Not by a ph that keeps its state elsewhere than its clients look.
    if std::path::Path::new(&a.state).parent().is_some_and(|d| d == std::path::Path::new(&crate::client::dir())) && let Err(e) = crate::told::write() {
        eprintln!("ph: {e}");
    }
    let mut core = Core::new(cfg, tx.clone());
    core.load_settings();
    if a.restore {
        core.restore();
    }
    core.check_items();
    core.index_soon();
    core.drop_held();
    core.end_left_notes();
    core.see_to_cut();
    core.begin_auto();
    if std::env::var_os("PH_NO_PHANTOM").is_none() {
        core.begin_lead();
    }
    core.start_feeds();
    let ltx = tx.clone();
    std::thread::spawn(move || accept_loop(listener, ltx));
    eprintln!("ph: daemon pid {pid} on {} after {} ms", a.sock, began.elapsed().as_millis());
    drop(tx);
    core.run(rx);
    0
}

/// The daemon says in its lock file that it is stopping. Whoever has the lock next empties it.
pub fn stops(sock: &str) {
    let _ = std::fs::write(format!("{sock}.lock"), "stopping");
}

/// Whether the daemon that had the lock last was stopping, and no other has it yet.
pub fn stopping(sock: &str) -> bool {
    std::fs::metadata(format!("{sock}.lock")).is_ok_and(|m| m.len() > 0)
}

/// Take the lock beside the socket. Everything after it (removing the socket,
/// ending the programs the last daemon left) would harm a daemon that is
/// alive, and a failed connection does not prove that it is dead. One that
/// is just stopping gets a moment to finish, also while connections still go
/// through: a program that it was just starting has a copy of its socket and
/// of this lock until its exec, and answers nothing.
fn lock(sock: &str) -> Result<std::fs::File, String> {
    let path = format!("{sock}.lock");
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).open(&path).map_err(|e| format!("cannot open {path}: {e}"))?;
    let begun = Instant::now();
    // SAFETY: flock(2) on a file we own; the lock goes with the last copy of
    // the descriptor, which no program keeps (it is close-on-exec).
    while unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        // Two windows that come back from a restart each start a daemon. The one
        // too many must not wait here and take over when the other is stopped.
        if proto::answers(sock, Duration::from_millis(200)) || begun.elapsed() > if stopping(sock) { STOP_WAIT } else { LOCK_WAIT } {
            return Err(format!("another daemon holds {path}; leaving it alone"));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = f.set_len(0);
    Ok(f)
}

fn accept_loop(l: UnixListener, tx: Sender<Msg>) {
    let live = Arc::new(AtomicUsize::new(0));
    let next_sub = Arc::new(AtomicU64::new(1));
    for s in l.incoming() {
        let Ok(mut s) = s else {
            std::thread::sleep(Duration::from_millis(10)); // EMFILE and friends
            continue;
        };
        if !proto::is_ours(&s) {
            // Said, as below.
            let _ = proto::write_json(&mut s, &Reply { v: proto::PROTO, ..Reply::err("this ph belongs to another user; nothing was done") });
            continue;
        }
        if live.load(Ordering::SeqCst) >= MAX_CONNS {
            // Said, or it would look as if no daemon ran. So short an answer never waits for its reader.
            let _ = proto::write_json(&mut s, &Reply { v: proto::PROTO, ..Reply::err(format!("ph has {MAX_CONNS} connections open and takes no more; nothing was done")) });
            continue;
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
    let _ = s.set_write_timeout(Some(patience(Duration::from_secs(5))));
    let reply = |s: &mut UnixStream, mut r: Reply| {
        r.v = proto::PROTO;
        let _ = proto::write_json(s, &r);
        // A client reads until the end, and closing is not one while anybody
        // else has a copy. A pane started between accept and the close-on-exec
        // that follows it keeps one for as long as it is open.
        let _ = s.shutdown(std::net::Shutdown::Write);
    };
    let (kind, payload) = match proto::read_frame(&mut s, Instant::now() + patience(REQUEST_DEADLINE)) {
        Ok(f) => f,
        Err(ReadErr::Gone) => return,
        Err(ReadErr::Bad(e)) => return reply(&mut s, Reply::err(e)),
    };
    if kind != b'J' {
        return reply(&mut s, Reply::err(format!("frame type {:?} is not J", kind as char)));
    }
    let mut req: Req = match serde_json::from_slice(&payload) {
        Ok(r) => r,
        Err(e) => return reply(&mut s, Reply::err(format!("bad request: {e}"))),
    };
    if req.v != 0 && req.v != proto::PROTO && !matches!(req.op.as_str(), "kill-server" | "restart") {
        return reply(&mut s, Reply::err(proto::mismatch(req.v)));
    }
    req.line = proc::line(proto::peer(&s));
    let is_ui = req.op == "ui";
    if is_ui || matches!(req.op.as_str(), "input" | "send" | "key") {
        let pid = req.line.first().copied().unwrap_or(0);
        let window = if is_ui { proc::window(pid, std::process::id() as i32).unwrap_or(0) } else { 0 };
        req.hand = proc::test_terminal(pid) || proc::test_terminal(window);
        req.window = if req.hand { 0 } else { window };
    }
    let is_feed = req.op == "feed";
    let is_wait = req.op == "wait";
    let is_sub = req.op == "subscribe" || is_ui || is_feed;
    let conn = if is_sub || is_wait {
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
    let last = matches!(req.op.as_str(), "kill-server" | "restart");
    OWED.fetch_add(last as usize, Ordering::SeqCst);
    if tx.send(Msg::Req(Box::new(req), conn, rtx)).is_err() {
        return;
    }
    // Its end is far off, and until then nothing is written that would show that the client has
    // gone. The core drops the wait then, which ends the recv below.
    if is_wait && let (Some(id), Ok(mut c)) = (sid, s.try_clone()) {
        let _ = s.set_read_timeout(None);
        let tx = tx.clone();
        std::thread::spawn(move || {
            until_gone(&mut c);
            let _ = tx.send(Msg::SubGone(id));
        });
    }
    match rrx.recv() {
        Ok(Some(r)) => {
            reply(&mut s, r);
            OWED.fetch_sub(last as usize, Ordering::SeqCst);
            if is_wait {
                let _ = s.shutdown(std::net::Shutdown::Read); // ends the thread that looks after it
            }
        }
        Ok(None) => {
            // Now a stream: the writer thread sends. Here we read what an
            // attached client sends (I frames of typed bytes, J frames such
            // as its size) and notice it going away. A subscriber's bytes
            // are ignored.
            let _ = s.set_read_timeout(None);
            let id = sid.unwrap_or_default();
            if is_ui || is_feed {
                let forever = Instant::now() + Duration::from_secs(10 * 365 * 86400);
                while let Ok((kind, payload)) = proto::read_frame(&mut s, forever) {
                    if is_feed {
                        let (done, wait) = sync_channel(1);
                        let key = || serde_json::from_slice::<serde_json::Value>(&payload).ok().and_then(|v| Some(format!("{}: ", v["pane"].as_str()?))).unwrap_or_default();
                        let r = serde_json::from_slice(&payload).map_err(|e| format!("{}bad request: {e}", key()));
                        if tx.send(Msg::Feed(id, r, done)).is_err() || wait.recv().is_err() {
                            break;
                        }
                        continue;
                    }
                    let m = match kind {
                        b'I' => Msg::ClientIn(id, payload),
                        b'J' => match serde_json::from_slice::<Req>(&payload) {
                            Ok(r) => Msg::ClientReq(id, Box::new(r)),
                            Err(_) => continue,
                        },
                        _ => continue,
                    };
                    if tx.send(m).is_err() {
                        break;
                    }
                }
            } else {
                until_gone(&mut s);
            }
            let _ = tx.send(Msg::SubGone(id));
        }
        Err(_) => {}
    }
}

/// Until the client closes its end. What it still sends means nothing.
fn until_gone(s: &mut UnixStream) {
    let mut buf = [0u8; 4096];
    while matches!(s.read(&mut buf), Ok(n) if n > 0) {}
}

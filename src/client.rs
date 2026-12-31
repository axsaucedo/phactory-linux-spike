// The client: a thin pipe between the owner's terminal and the daemon. It
// puts the terminal in raw mode on the alternate screen with the richest
// input it offers, tells the daemon its size, writes what the daemon draws
// and forwards what is typed. All drawing happens in the daemon.
use crate::fx;
use crate::permit;
use crate::server;
use crate::proto::{self, frame};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

/// Where the daemon keeps everything (`PH_DIR`, else `~/.ph`).
pub fn dir() -> String {
    std::env::var("PH_DIR").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| format!("{}/.ph", std::env::var("HOME").unwrap_or_default()))
}

/// Whether its folder is one in which somebody works, the usual one or that of the staging copy, and not that of a trial or a test.
pub fn lived_in() -> bool {
    let home = std::env::var("HOME").unwrap_or_default();
    [".ph", ".ph-dev"].iter().any(|d| dir().trim_end_matches('/') == format!("{home}/{d}"))
}

/// Whether this is the staging copy (`ph --dev`), which has a folder of its own.
pub fn staging() -> bool {
    dir().ends_with("/.ph-dev")
}

/// What a person types to open this ph, as the plain name is the real one.
fn opens() -> &'static str {
    if staging() { "ph --dev" } else { "ph" }
}

/// The daemon's socket (`PH_SOCK`, else `~/.ph/ph.sock`).
pub fn sock() -> String {
    std::env::var("PH_SOCK").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| format!("{}/ph.sock", dir()))
}

/// Whether a variable of the shell that starts the daemon is passed on. Every
/// pane inherits the daemon's environment for as long as it lives, so one
/// started from an agent's pane must not carry that agent's variables. These
/// say who the owner is, where his programs are and which terminal he uses;
/// his login shell sets the rest again in each pane. PH_SHADER is about the
/// terminal of one client, never about a pane, and PH_PLUGIN is about one program.
fn daemon_keeps(name: &str) -> bool {
    const KEEP: [&str; 10] = ["HOME", "USER", "LOGNAME", "SHELL", "PATH", "TMPDIR", "LANG", "SSH_AUTH_SOCK", "TERM_PROGRAM", "TERM_PROGRAM_VERSION"];
    KEEP.contains(&name) || name.starts_with("LC_") || (name.starts_with("PH_") && !matches!(name, "PH_PANE" | "PH_SHADER" | "PH_PLUGIN"))
}

/// Start the daemon in the background if nothing answers on the socket. It
/// gets its own session and no terminal, so closing this terminal (and its
/// SIGHUP) leaves it running. It restores the last layout if there is one.
pub fn ensure_daemon() -> Result<(), String> {
    let sock = sock();
    if UnixStream::connect(&sock).is_ok() {
        return Ok(());
    }
    // macOS has room for 104 bytes with the 0 at the end.
    if sock.len() > 103 {
        return Err(format!("the path of ph's socket is too long for macOS, {} bytes and not at most 103: {sock}; set PH_SOCK to a shorter one", sock.len()));
    }
    let d = dir();
    std::fs::create_dir_all(&d).map_err(|e| format!("cannot make {d}: {e}"))?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700)).map_err(|e| format!("{d} cannot be closed to others, and ph does not start in a folder that they can read: {e}"))?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let log = std::fs::OpenOptions::new().create(true).append(true).open(format!("{d}/daemon.log")).map_err(|e| e.to_string())?;
    let mut cmd = std::process::Command::new(exe);
    cmd.env_clear().envs(std::env::vars_os().filter(|(k, _)| k.to_str().is_some_and(daemon_keeps)));
    cmd.args(["daemon", &sock, &format!("{d}/layout.json"), &format!("{d}/log.jsonl"), "restore"])
        .current_dir(std::env::var("HOME").unwrap_or_else(|_| "/".into()))
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone().map_err(|e| e.to_string())?)
        .stderr(log);
    use std::os::unix::process::CommandExt;
    // SAFETY: setsid, fork and _exit are async-signal-safe.
    // The fork leaves it to launchd: a client that outlives its daemon (`ph
    // restart`) would keep the dead one as a zombie.
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            if libc::fork() > 0 {
                libc::_exit(0);
            }
            Ok(())
        });
    }
    cmd.spawn().and_then(|mut c| c.wait()).map_err(|e| format!("cannot start the daemon: {e}"))?;
    // Longer while the one before is stopping: that may take its time, and the new one waits for it.
    let own = Duration::from_secs(5);
    let last = Instant::now() + server::STOP_WAIT + own;
    let mut until = Instant::now() + own;
    while Instant::now() < until {
        if UnixStream::connect(&sock).is_ok() {
            return Ok(());
        }
        if server::stopping(&sock) {
            until = last.min(Instant::now() + own);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err(format!("the daemon did not answer on {sock}; see {d}/daemon.log"))
}

/// How long the daemon may be silent about something that it answers at once, also on a busy Mac. One that is held (by a signal, by a
/// disk that hangs) still takes connections, and a command would sit there for good.
const ANSWERS: Duration = Duration::from_secs(10);

/// A wait has its own time, which the daemon keeps. After so much silence it is asked whether it is there at all.
const LOOK: Duration = Duration::from_secs(5);

/// How long a request may take. A message is typed into an agent, which takes seconds, and those before it for the same pane come
/// first. An answer may have to look into a list of the agent's. What ends ph waits for its programs.
fn limit(op: &str) -> Option<Duration> {
    match op {
        "advance" => None,
        "tell" | "enter" | "answer" => Some(Duration::from_secs(60)),
        "kill-server" | "restart" => Some(server::STOP_WAIT),
        _ => Some(ANSWERS),
    }
}

/// One request on its own connection: the reply's JSON, or empty if no daemon is there. An error if there is one and it says nothing
/// for as long as this request may take.
fn request(sock: &str, req: &str, op: &str) -> std::io::Result<String> {
    if proto::DAEMON.load(Ordering::Relaxed) {
        eprintln!("ph: the daemon asked itself for {op:?}, which nobody would answer; it goes on without");
        return Ok(String::new());
    }
    let late = |e: &std::io::Error| matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut);
    let Ok(mut s) = UnixStream::connect(sock) else { return Ok(String::new()) };
    // These two have a time of their own, which the daemon keeps.
    let wait = ["wait", "permit"].contains(&op);
    let time = if wait { Some(LOOK) } else { limit(op) };
    // macOS refuses this on a connection that is closed already, which then answers at once.
    let _ = s.set_read_timeout(time).and(s.set_write_timeout(time));
    s.write_all(&frame(b'J', req.as_bytes())).or_else(|e| if late(&e) { Err(e) } else { Ok(()) })?;
    let mut out = Vec::new();
    while let Err(e) = s.read_to_end(&mut out) {
        match late(&e) {
            true if wait && proto::answers(sock, ANSWERS) => {}
            true => return Err(e),
            false => break,
        }
    }
    Ok(if out.len() >= 5 { String::from_utf8_lossy(&out[5..]).into_owned() } else { String::new() })
}

/// The same, also empty if the daemon says nothing.
pub fn raw(sock: &str, req: &str) -> String {
    let v: Value = serde_json::from_str(req).unwrap_or_default();
    request(sock, req, v["op"].as_str().unwrap_or("")).unwrap_or_default()
}

/// The daemon is there and says nothing: nobody knows what came of it, or will once it goes on.
fn silent(op: &str) -> String {
    let look = if op == "tell" { "ph read shows whether it was typed" } else { "look with ph ls before you run it again" };
    format!("ph does not answer: count this as NOT RECORDED, though ph may still do it once it goes on; {look}; {}/daemon.log may say why", dir())
}

/// Do what ends the daemon, and come back when it has ended, or what is typed next would meet it on its way out. Its programs have
/// a while to end, and one that never does must not hold this for ever.
pub fn ending(stop: impl FnOnce() -> i32) -> i32 {
    let pid = UnixStream::connect(sock()).map_or(0, |s| proto::peer(&s));
    let code = stop();
    let until = Instant::now() + Duration::from_secs(10);
    // SAFETY: signal 0 only asks whether the process is there.
    while code == 0 && pid > 0 && unsafe { libc::kill(pid, 0) } == 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    code
}

fn no_daemon() -> String {
    format!("no daemon on {}; type {} to start one", sock(), opens())
}

/// Whether a daemon runs that speaks as we do, for a command that changes files before it asks for anything.
pub fn check_daemon() -> Result<(), String> {
    ask(json!({"op": "version"})).map(drop)
}

/// The pane that this process says it is of. Not to the staging copy, whose panes have the same names.
fn says() -> String {
    if std::env::var_os("PH_SOCK").is_some() { my_pane() } else { String::new() }
}

/// One request, one reply, on its own connection. Which pane asks the daemon finds out itself, by the process at this end;
/// what is said here counts only when it finds none, and gives less than to say nothing.
pub fn call(mut req: Value) -> Result<Value, String> {
    req["says"] = json!(says());
    req["plugin"] = json!(std::env::var("PH_PLUGIN").unwrap_or_default());
    req["v"] = json!(proto::PROTO);
    let op = req["op"].as_str().unwrap_or("");
    let reply = request(&sock(), &req.to_string(), op).map_err(|_| silent(op))?;
    serde_json::from_str(&reply).map_err(|_| if reply.is_empty() { no_daemon() } else { reply })
}

/// The same for a request whose answer is its text, usually a pane's name.
pub fn ask(req: Value) -> Result<String, String> {
    match call(req)? {
        v if v["ok"] == true => Ok(v["text"].as_str().unwrap_or("").to_string()),
        v => Err(v["err"].as_str().unwrap_or("failed").to_string()),
    }
}

/// `ph feed NAME`: each line of the input goes to the daemon as a request, and what that sends back is
/// a line of the output. The end of the input ends it, but not one without a name that never said anything: it listens.
pub fn feed(name: &str) -> Result<(), String> {
    let mut said = !name.is_empty();
    let gone = |e: std::io::Error| e.to_string();
    let mut s = UnixStream::connect(sock()).map_err(|_| no_daemon())?;
    proto::write_json(&mut s, &json!({"op": "feed", "name": name, "v": proto::PROTO})).map_err(gone)?;
    let first = proto::read_frame(&mut s, Instant::now() + Duration::from_secs(5)).map_err(|_| "no answer from the daemon")?.1;
    let first: Value = serde_json::from_slice(&first).unwrap_or_default();
    if first["ok"] != true {
        return Err(first["err"].as_str().unwrap_or("failed").into());
    }
    let mut to = s.try_clone().map_err(gone)?;
    let over = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ends = over.clone();
    std::thread::spawn(move || {
        for l in std::io::BufRead::split(std::io::stdin().lock(), b'\n').map_while(Result::ok).filter(|l| !l.trim_ascii().is_empty()) {
            said = true;
            if to.write_all(&frame(b'J', &l)).is_err() {
                return;
            }
        }
        if said {
            ends.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = to.shutdown(std::net::Shutdown::Write);
        }
    });
    while let Ok((_, b)) = proto::read_frame(&mut s, Instant::now() + Duration::from_secs(10 * 365 * 86400)) {
        let mut out = std::io::stdout();
        if out.write_all(&[&b[..], b"\n"].concat()).and_then(|_| out.flush()).is_err() {
            break;
        }
    }
    if over.load(std::sync::atomic::Ordering::SeqCst) { Ok(()) } else { Err("the connection to ph has ended".into()) }
}

/// `ph restart`: the daemon stops with its layout saved, and each attached client
/// becomes the ph that is installed now, which starts the new daemon.
/// With `then`, the session in this pane leaves itself a line, which the next daemon tells it (core/cut.rs).
pub fn restart(then: Option<&str>) -> Result<String, String> {
    if then.is_some() && my_pane().is_empty() {
        return Err("--then is for a session in a pane of ph, which is told the text after the restart".into());
    }
    if UnixStream::connect(sock()).is_err() {
        return Ok("no ph runs; ph starts the one that is installed".into());
    }
    ask(json!({"op": "restart", "text": then.unwrap_or_default()}))?;
    Ok(format!("ph restarts, and its windows come back by themselves; with none open, type {}", opens()))
}

/// The daemon restarts: become the ph that is on disk now, called as this one
/// was. `path` is the daemon's PATH, for the next one: that of a window which
/// Ghostty started without a shell has none of his folders. Returns only if
/// that failed.
fn become_new(path: &[u8]) -> String {
    use std::os::unix::{ffi::OsStrExt, process::CommandExt};
    restore();
    println!("ph: restarting");
    let mut new = match std::env::current_exe() {
        Ok(me) => std::process::Command::new(me),
        Err(e) => return format!("cannot restart: {e}"),
    };
    if !path.is_empty() {
        new.env("PATH", std::ffi::OsStr::from_bytes(path));
    }
    format!("cannot restart: {}", new.args(std::env::args_os().skip(1)).exec())
}

/// All of it, on one line.
pub fn flat(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

/// Fit for a row, and no longer than a record may be. Not for the words of the host user, which are kept whole (`flat`).
pub fn one_line(s: &str) -> String {
    let s = flat(s);
    if s.chars().nth(LONGEST).is_none() { s } else { s.chars().take(LONGEST - 1).chain(['…']).collect() }
}

const LONGEST: usize = 2000;

/// `ph hook`, which Claude Code runs when a turn begins, when it ends, and when a
/// permission is asked for or a prompt waits
/// (setup.rs puts it in its settings), with the event as JSON on stdin. It says
/// nothing and never fails: a word of ours would reach the agent, and an error
/// him. After 2 s it gives up.
pub fn hook(hold: bool) -> i32 {
    if !hold {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(2));
            std::process::exit(0);
        });
    }
    // A `claude -p` that an agent runs has the pane and the hooks of its parent.
    let nested = std::env::var("CLAUDE_CODE_ENTRYPOINT").is_ok_and(|e| e != "cli");
    let mut said = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut said);
    let e: Value = serde_json::from_slice(&said).unwrap_or_default();
    // The one that Claude Code waits for (permit.rs).
    if hold {
        if !nested && !my_pane().is_empty() && e["hook_event_name"] == "PermissionRequest" {
            permit::hold(&e);
        }
        return 0;
    }
    let (mut behind, mut question) = (0, String::new());
    let text = match e["hook_event_name"].as_str() {
        Some("UserPromptSubmit") => "began",
        Some("Stop") => {
            behind = e["background_tasks"].as_array().map_or(0, Vec::len);
            "ended"
        }
        // Not every prompt is in its record: that of its sandbox about a host is not.
        Some("Notification") if e["notification_type"] == "permission_prompt" => {
            question = one_line(e["message"].as_str().unwrap_or("a prompt waits for you"));
            "asks"
        }
        _ => return 0,
    };
    if !nested && !my_pane().is_empty() {
        raw(&sock(), &json!({"op": "hook", "pane": my_pane(), "text": text, "a": behind, "data": b64(&question), "says": says(), "v": proto::PROTO}).to_string());
    }
    0
}

/// What does not show, or changes the order of what does, written out: they must see all that they say yes to.
pub fn plain(s: &str) -> String {
    let hidden = |c: char| c.is_control() && !matches!(c, '\n' | '\t') || matches!(c as u32, 0xad | 0x61c | 0x115f | 0x1160 | 0x180b..=0x180f | 0x200b..=0x200f | 0x2028..=0x202e | 0x2060..=0x206f | 0x3164 | 0xfe00..=0xfe0f | 0xfeff | 0xffa0 | 0xfff9..=0xfffb | 0xe0000..=0xe0fff);
    s.chars().map(|c| if hidden(c) { c.escape_unicode().to_string() } else { c.into() }).collect()
}

/// The letter of ph's prefix.
pub fn leader() -> char {
    ask(json!({"op": "keys"})).ok().and_then(|k| k.strip_prefix("C-")?.chars().next()).unwrap_or('a')
}

/// Bytes in a request.
pub fn b64(s: &str) -> String {
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, s)
}

/// The pane this process runs in, if it is one.
pub fn my_pane() -> String {
    std::env::var("PH_PANE").unwrap_or_default()
}

/// Every pane as the daemon knows it (`panes` in docs/protocol.md), or none if
/// no daemon answers.
pub fn panes() -> Vec<Value> {
    let v: Value = serde_json::from_str(&raw(&sock(), r#"{"op":"panes"}"#)).unwrap_or_default();
    serde_json::from_str(v["text"].as_str().unwrap_or("[]")).unwrap_or_default()
}

/// A pane that a command was given, by its name: "3" means p3. Every command has its
/// panes from here. An empty one ends the command: to the daemon it means the pane in
/// front, and it is what a script says whose `P=$(ph new)` has failed.
pub fn pane(s: &str) -> String {
    if s.is_empty() {
        eprintln!("ph: {NO_NAME}");
        std::process::exit(1);
    }
    if s.bytes().all(|b| b.is_ascii_digit()) { format!("p{s}") } else { s.to_string() }
}

pub const NO_NAME: &str = "the name of the pane is empty; ph ls shows the names";

/// Whether the word after `--right` or `--below` is the pane to go beside, and not
/// the program or the prompt already: `p7`, `7`, or the name of a pane there is. An
/// empty word is a pane too, which `pane` then refuses.
pub fn is_pane(w: &str) -> bool {
    let n = w.strip_prefix('p').unwrap_or(w);
    w.is_empty() || (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) || panes().iter().any(|p| p["pane"] == w)
}

/// The pane of the phantom, the session behind the φ. In the names of the code it is the lead.
pub const PHANTOM: &str = "phantom";

/// What the phantom may say yes to in the owner's name. Only he writes it.
pub fn mandate() -> String {
    format!("{}/mandate.md", dir())
}

/// Every such yes, a line each.
pub fn ledger() -> String {
    format!("{}/mandate-ledger.md", dir())
}

/// The owner's rules for resuming agents, next to the layout.
pub fn resume_conf() -> String {
    format!("{}/resume.conf", dir())
}

// ---- the terminal ----

static SAVED: OnceLock<libc::termios> = OnceLock::new();
static KITTY: OnceLock<bool> = OnceLock::new();
/// The daemon may put the shader's numbers in this terminal's palette.
static SHADER: OnceLock<bool> = OnceLock::new();
static SIG_W: AtomicI32 = AtomicI32::new(-1);

const SETUP: &str = "\x1b[?1049h\x1b[?2004h\x1b[?1000h\x1b[?1002h\x1b[?1006h\x1b[?1004h\x1b[H\x1b[2J";
const TEARDOWN: &str = "\x1b[?1004l\x1b[?1016l\x1b[?1006l\x1b[?1003l\x1b[?1002l\x1b[?1000l\x1b[?2004l\x1b[0 q\x1b[?25h\x1b[0m\x1b[?1049l";

/// Put the terminal back as we found it. Safe to call twice, and from a
/// panic or a signal path.
fn restore() {
    let keys = if *KITTY.get().unwrap_or(&false) { "\x1b[<u" } else { "\x1b[>4m" };
    let mut out = std::io::stdout();
    if *SHADER.get().unwrap_or(&false) {
        let _ = out.write_all(fx::RESET);
    }
    let _ = out.write_all(format!("{keys}{TEARDOWN}").as_bytes());
    let _ = out.flush();
    if let Some(t) = SAVED.get() {
        // SAFETY: tcsetattr with the termios read from this terminal at start.
        // TCSANOW: draining output could wait for ever on a closed terminal.
        unsafe { libc::tcsetattr(0, libc::TCSANOW, t) };
    }
}

extern "C" fn on_signal(sig: libc::c_int) {
    let fd = SIG_W.load(Ordering::Relaxed);
    let b = sig as u8;
    // SAFETY: write(2) is async-signal-safe; one byte from a local.
    unsafe { libc::write(fd, (&b as *const u8).cast(), 1) };
}

/// A file to poll from which a byte comes for each of these signals, its number.
pub fn wakes(signals: &[libc::c_int]) -> libc::c_int {
    let mut fds = [0; 2];
    // SAFETY: pipe fills two fds; the handler only writes to the second.
    unsafe {
        libc::pipe(fds.as_mut_ptr());
        libc::fcntl(fds[1], libc::F_SETFL, libc::O_NONBLOCK);
        for fd in fds {
            libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC); // each restart would leave two behind
        }
    }
    SIG_W.store(fds[1], Ordering::Relaxed);
    for sig in signals {
        // SAFETY: installing a handler that only calls write(2).
        unsafe { libc::signal(*sig, on_signal as *const () as libc::sighandler_t) };
    }
    fds[0]
}

/// The window in cells, and a cell in pixels (0 if the terminal does not say). The window may have some
/// pixels over, so a cell that `was` and still fits is that one yet, and not one a pixel larger.
fn size(was: (u32, u32)) -> (u16, u16, u32, u32) {
    // SAFETY: winsize is plain data; TIOCGWINSZ fills it.
    let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
    unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) };
    let (cols, rows) = (ws.ws_col.max(1), ws.ws_row.max(1));
    let cell = |px: u16, n: u16, was: u32| if was > 0 && px as u32 / was == n as u32 { was } else { (px / n) as u32 };
    (cols, rows, cell(ws.ws_xpixel, cols, was.0), cell(ws.ws_ypixel, rows, was.1))
}

/// The device of this terminal, `/dev/ttys016`, empty if it has none.
fn tty() -> String {
    // SAFETY: ttyname gives null, or a string that stays until it is called again.
    let name = unsafe { libc::ttyname(0) };
    if name.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned() }
}

/// Which of our shaders the Ghostty that started this terminal runs, if any:
/// the file `ph setup` writes sets PH_SHADER next to the shader, so a
/// window has the one only with the other.
fn has_shader() -> Option<String> {
    std::env::var("PH_SHADER").ok().filter(|v| !v.is_empty())
}

/// Give this terminal its own palette back before anything else, in case a
/// client was killed here with SIGKILL and left the shader's numbers in it.
/// Without asking: a palette that nobody changed stays as it is. PH_SHADER of
/// any version says that a client may have been here; inside tmux the numbers
/// never reached the palette.
pub fn mend_palette() {
    let set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    // SAFETY: isatty on fd 1.
    if set("PH_SHADER") && !set("TMUX") && unsafe { libc::isatty(1) } == 1 {
        let _ = std::io::stdout().write_all(fx::RESET);
    }
}

/// Ask the terminal, once, what the daemon needs to know about it: whether
/// it speaks the kitty keyboard protocol, its foreground, background and
/// cursor colours, the first 16 palette colours and its cell size in pixels.
/// It is also asked its name: PH_SHADER comes along into tmux and other
/// terminals started from there, where no number reaches the shader and no
/// picture shows. Device attributes go last as the end marker (every
/// terminal answers them). Returns whether it has kitty keys, whether it is
/// Ghostty, its facts, and any typing that arrived meanwhile.
fn probe() -> (bool, bool, proto::Facts, Vec<u8>) {
    let mut q = String::from("\x1b[>q\x1b[?u\x1b]10;?\x1b\\\x1b]11;?\x1b\\\x1b]12;?\x1b\\");
    for i in 0..16 {
        q.push_str(&format!("\x1b]4;{i};?\x1b\\"));
    }
    q.push_str("\x1b[16t\x1b[c");
    let mut out = std::io::stdout();
    let _ = out.write_all(q.as_bytes());
    let _ = out.flush();
    let mut got = Vec::new();
    // Half a second is for a terminal that never answers. Ghostty does, but on a very busy Mac later than that, as when all sessions
    // come back after a restart: it passed for a plain terminal then, without pictures until he came anew.
    let patience = if std::env::var("TERM_PROGRAM").is_ok_and(|v| v == "ghostty") { 10_000 } else { 500 };
    let until = Instant::now() + Duration::from_millis(patience);
    while Instant::now() < until {
        let mut p = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
        let left = until.saturating_duration_since(Instant::now()).as_millis() as i32;
        // SAFETY: one valid pollfd.
        if unsafe { libc::poll(&mut p, 1, left.max(1)) } <= 0 {
            break;
        }
        let mut b = [0u8; 4096];
        // SAFETY: read into a local buffer.
        let n = unsafe { libc::read(0, b.as_mut_ptr().cast(), b.len()) };
        if n <= 0 {
            break;
        }
        got.extend_from_slice(&b[..n as usize]);
        if find_reply(&got, b'c').is_some() {
            break;
        }
    }
    let kitty = find_reply(&got, b'u').is_some();
    let mut f = proto::Facts { palette: vec![String::new(); 16], ..Default::default() };
    let mut rest = Vec::new();
    let mut ghostty = false;
    let mut i = 0;
    while i < got.len() {
        // Its name and version: DCS > | ghostty 1.4.0 ST.
        if got[i..].starts_with(b"\x1bP>|") {
            let Some(e) = (i + 4..got.len()).find(|&j| got[j..].starts_with(b"\x1b\\")) else { break };
            ghostty = got[i + 4..e].starts_with(b"ghostty");
            i = e + 2;
            continue;
        }
        // An OSC reply, ended by ST or BEL: a colour.
        if got[i..].starts_with(b"\x1b]") {
            let end = (i + 2..got.len()).find(|&j| got[j] == 7 || got[j..].starts_with(b"\x1b\\"));
            let Some(e) = end else { break };
            let body = String::from_utf8_lossy(&got[i + 2..e]).into_owned();
            let parts: Vec<&str> = body.split(';').collect();
            let rgb = |s: &str| -> String { s.strip_prefix("rgb:").map(|v| v.split('/').map(|c| c.get(..2).unwrap_or("")).collect::<String>()).filter(|h| h.len() == 6).unwrap_or_default() };
            match parts.as_slice() {
                ["10", c] => f.fg = rgb(c),
                ["11", c] => f.bg = rgb(c),
                ["12", c] => f.cursor = rgb(c),
                ["4", n, c] => {
                    if let Some(slot) = n.parse::<usize>().ok().and_then(|n| f.palette.get_mut(n)) {
                        *slot = rgb(c);
                    }
                }
                _ => {}
            }
            i = if got[e] == 7 { e + 1 } else { e + 2 };
            continue;
        }
        // A CSI reply: kitty flags (?..u), device attributes (?..c), cell size (6;h;w t).
        if got[i..].starts_with(b"\x1b[") {
            let mut j = i + 2;
            while j < got.len() && (got[j].is_ascii_digit() || got[j] == b';' || got[j] == b'?') {
                j += 1;
            }
            if j < got.len() && matches!(got[j], b'u' | b'c' | b't') && (got[j] != b't' || got[i + 2..j].starts_with(b"6;")) {
                if got[j] == b't' {
                    let v: Vec<u32> = String::from_utf8_lossy(&got[i + 4..j]).split(';').filter_map(|x| x.parse().ok()).collect();
                    if let [h, w] = v[..] {
                        (f.cell_h, f.cell_w) = (h, w);
                    }
                }
                i = j + 1;
                continue;
            }
        }
        rest.push(got[i]);
        i += 1;
    }
    (kitty, ghostty, f, rest)
}

/// The span of a `CSI ? ... <f>` reply in `b`.
fn find_reply(b: &[u8], f: u8) -> Option<(usize, usize)> {
    let mut i = 0;
    while i + 3 <= b.len() {
        if b[i..].starts_with(b"\x1b[?") {
            let mut j = i + 3;
            while j < b.len() && (b[j].is_ascii_digit() || b[j] == b';') {
                j += 1;
            }
            if j < b.len() && b[j] == f {
                return Some((i, j + 1));
            }
        }
        i += 1;
    }
    None
}

/// Attach to the daemon: the whole screen, or with `pane` that one pane
/// passed straight through. `hint` is what the status line should tell him
/// first, given whether this window has the shader of another ph. Returns the
/// exit code.
pub fn attach(pane: Option<&str>, hint: fn(bool) -> Option<(&'static str, &'static str)>) -> i32 {
    let sock = sock();
    let mut s = match UnixStream::connect(&sock) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ph: cannot reach the daemon on {sock}: {e}");
            return 1;
        }
    };
    // SAFETY: isatty and tcgetattr on fd 0 with a termios we own.
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::isatty(0) } == 0 || unsafe { libc::tcgetattr(0, &mut t) } != 0 {
        eprintln!("ph: attach needs a terminal");
        return 1;
    }
    let _ = SAVED.set(t);
    let mut raw = t;
    // SAFETY: cfmakeraw edits our copy; tcsetattr applies it.
    unsafe {
        libc::cfmakeraw(&mut raw);
        libc::tcsetattr(0, libc::TCSAFLUSH, &raw);
    }
    std::panic::set_hook(Box::new(|i| {
        restore();
        eprintln!("ph: {i}");
    }));
    let sig_r = wakes(&[libc::SIGWINCH, libc::SIGTERM, libc::SIGHUP, libc::SIGINT, libc::SIGQUIT]);

    mend_palette();
    let (kitty, ghostty, facts, early) = probe();
    let _ = KITTY.set(kitty);
    // The shader of another ph could misread the numbers, or not know a style.
    let loaded = has_shader().filter(|_| ghostty && pane.is_none());
    let shader = loaded.as_ref().is_some_and(|v| *v == fx::shader_id());
    let _ = SHADER.set(shader);
    let other = loaded.is_some() && !shader;
    let keys = if kitty { "\x1b[>1u" } else { "\x1b[>4;2m" };
    let mut out = std::io::stdout();
    let _ = out.write_all(format!("{SETUP}{keys}").as_bytes());
    let _ = out.flush();

    let cell = (facts.cell_w, facts.cell_h);
    let (cols, rows, ..) = size(cell);
    let ascii = std::env::var("PH_ASCII").is_ok_and(|v| v == "1")
        || ["LC_ALL", "LC_CTYPE", "LANG"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
            .is_some_and(|v| !v.to_lowercase().replace('-', "").contains("utf8"));
    let cwd = std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    let req = serde_json::json!({"op": "ui", "cols": cols, "rows": rows, "pane": pane.unwrap_or(""), "ascii": ascii, "kitty": kitty, "shader": shader, "other_shader": other, "pictures": ghostty, "tty": if ghostty { tty() } else { String::new() }, "hint": hint(other), "cwd": cwd, "facts": facts, "v": proto::PROTO});
    let _ = s.write_all(&frame(b'J', req.to_string().as_bytes()));
    if !early.is_empty() {
        let _ = s.write_all(&frame(b'I', &early));
    }
    let why = pump(&mut s, sig_r, cell);
    restore();
    match why {
        Ok(msg) => {
            // A daemon that stops takes its socket with it, and one that was killed leaves it.
            if msg == DETACHED && !proto::answers(&sock, Duration::from_secs(2)) && std::path::Path::new(&sock).exists() {
                let what = match UnixStream::connect(&sock) {
                    Ok(_) => "the connection to the daemon has ended, and it did not answer",
                    Err(_) => "the daemon has died, and with it the programs in its panes; type ph to have the tabs and folders back",
                };
                eprintln!("ph: {what} ({}/daemon.log may say why)", dir());
                return 1;
            }
            let _ = writeln!(std::io::stdout(), "{msg}"); // the terminal may be gone
            0
        }
        Err(e) => {
            eprintln!("ph: {e}");
            1
        }
    }
}

const DETACHED: &str = "[detached]";

/// Copy bytes both ways until the daemon closes (a detach) or a signal.
fn pump(s: &mut UnixStream, sig_r: i32, mut cell: (u32, u32)) -> Result<String, String> {
    let mut inb: Vec<u8> = Vec::new();
    let mut out = std::io::stdout();
    let mut first = true;
    let mut b = [0u8; 16 << 10];
    loop {
        let mut p = [
            libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 },
            libc::pollfd { fd: s.as_raw_fd(), events: libc::POLLIN, revents: 0 },
            libc::pollfd { fd: sig_r, events: libc::POLLIN, revents: 0 },
        ];
        // SAFETY: three valid pollfds; no timeout, so an idle client sleeps.
        if unsafe { libc::poll(p.as_mut_ptr(), 3, -1) } < 0 {
            continue; // EINTR from a signal; the pipe has it
        }
        if p[2].revents != 0 {
            let mut b = [0u8; 16];
            // SAFETY: read into a local buffer.
            let n = unsafe { libc::read(sig_r, b.as_mut_ptr().cast(), b.len()) };
            for &sig in &b[..n.max(0) as usize] {
                if sig as i32 == libc::SIGWINCH {
                    let (cols, rows, cell_w, cell_h) = size(cell);
                    if cell_w > 0 && cell_h > 0 {
                        cell = (cell_w, cell_h);
                    }
                    let r = serde_json::json!({"op": "ui-size", "cols": cols, "rows": rows, "cell_w": cell_w, "cell_h": cell_h});
                    let _ = s.write_all(&frame(b'J', r.to_string().as_bytes()));
                } else {
                    return Ok(format!("ph: stopped by signal {sig}"));
                }
            }
        }
        if p[0].revents != 0 {
            let mut b = [0u8; 4096];
            // SAFETY: read into a local buffer.
            let n = unsafe { libc::read(0, b.as_mut_ptr().cast(), b.len()) };
            if n <= 0 {
                return Ok("ph: the terminal went away".into());
            }
            if s.write_all(&frame(b'I', &b[..n as usize])).is_err() {
                return Ok(DETACHED.into());
            }
        }
        if p[1].revents != 0 {
            let n = match s.read(&mut b) {
                Ok(0) | Err(_) => return Ok(DETACHED.into()),
                Ok(n) => n,
            };
            inb.extend_from_slice(&b[..n]);
            while inb.len() >= 5 {
                let len = u32::from_be_bytes([inb[1], inb[2], inb[3], inb[4]]) as usize;
                if len > proto::MAX_FRAME {
                    return Err("bad frame from the daemon".into());
                }
                if inb.len() < 5 + len {
                    break;
                }
                let payload = &inb[5..5 + len];
                match inb[0] {
                    b'O' | b'R' => {
                        let _ = out.write_all(payload);
                    }
                    b'X' => return Err(become_new(payload)),
                    b'J' if first => {
                        let v: serde_json::Value = serde_json::from_slice(payload).unwrap_or_default();
                        if v["ok"] != true {
                            return Err(v["err"].as_str().unwrap_or("the daemon refused").to_string());
                        }
                    }
                    _ => {}
                }
                first = false;
                inb.drain(..5 + len);
            }
            let _ = out.flush();
        }
    }
}

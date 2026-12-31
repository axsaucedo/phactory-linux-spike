// A daemon under test, started from a command template. The runner knows
// nothing about the daemon's insides: it starts a process, talks to its
// socket, and looks at it from outside with ps and lsof.
use crate::proto::{Conn, Reply, Req, Snap, call, hang_up, op, read_frame};
use crate::term::{Own, Term, ph_bin};
use crate::wf::timed;
use ph_tools::{atoi, lossy, mkdir_all};
use std::collections::BTreeMap;
use std::io::BufReader;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, Once, OnceLock};
use std::time::Duration;

pub type Keys = BTreeMap<String, String>;

pub static SOCK_N: AtomicUsize = AtomicUsize::new(0);

/// The hook that wakes the phantom and `ph heavy` look again so many times as fast in a test, in a pane as well as with phbg.
pub const PACE: &str = "4";

pub fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

pub fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| default.into())
}

/// Every child of the runner that has not ended yet, so that a runner
/// stopped by a signal can stop them too.
static LIVE: Mutex<BTreeSet<i32>> = Mutex::new(BTreeSet::new());

/// Held while `run` starts a workflow, and for good once the run ends, so that
/// none is started that nobody would stop.
pub static STARTING: Mutex<()> = Mutex::new(());

/// This run's own folder, `~/.ph-run-<pid>`. Every socket and lock the run
/// makes goes in it (macOS caps a socket's path at 104 bytes, so they cannot
/// live in the worktree), workflows find it as PH_RUN_DIR, and the runner
/// removes it whole when it ends, also on a signal. So no run can touch
/// another's files, and none is left in the home. `make clean` removes the
/// folders of runs that died without that.
pub fn run_dir() -> &'static str {
    static DIR: OnceLock<String> = OnceLock::new();
    DIR.get_or_init(|| {
        let d = format!("{}/.ph-run-{}", env_or("HOME", ""), std::process::id());
        mkdir_all(&d, 0o700);
        d
    })
}

/// Stop every child still running (SIGTERM, then SIGKILL after half a
/// second) and remove the run's folder. A child that is a runner itself (see
/// run_workflows) needs that half second for its own, so it gets longer.
pub fn end_run() {
    std::mem::forget(STARTING.lock());
    let live: Vec<i32> = LIVE.lock().unwrap().iter().copied().collect();
    for pid in &live {
        let _ = kill(*pid, libc::SIGTERM);
    }
    let patience = if std::env::args().nth(1).is_some_and(|c| c == "run") { 300 } else { 50 };
    for _ in 0..patience {
        if LIVE.lock().unwrap().is_empty() {
            break;
        }
        sleep_ms(10);
    }
    for pid in LIVE.lock().unwrap().iter() {
        let _ = kill(*pid, libc::SIGKILL);
    }
    crate::tmuxref::end_tmux();
    let _ = std::fs::remove_dir_all(run_dir());
}

/// A child process that a thread of its own waits for.
pub struct Proc {
    pub pid: i32,
    status: Mutex<Option<ExitStatus>>,
    ended: Condvar,
}

impl Proc {
    pub fn watch(mut child: Child) -> Arc<Proc> {
        let p = Arc::new(Proc { pid: child.id() as i32, status: Mutex::new(None), ended: Condvar::new() });
        let q = p.clone();
        LIVE.lock().unwrap().insert(p.pid);
        std::thread::spawn(move || {
            let status = child.wait().ok();
            LIVE.lock().unwrap().remove(&q.pid);
            *q.status.lock().unwrap() = status;
            q.ended.notify_all();
        });
        p
    }

    pub fn alive(&self) -> bool {
        self.status.lock().unwrap().is_none()
    }

    /// Whether it had ended within `t`.
    pub fn wait(&self, t: Duration) -> bool {
        let status = self.status.lock().unwrap();
        self.ended.wait_timeout_while(status, t, |s| s.is_none()).unwrap().0.is_some()
    }

    /// Kill it and wait until it is gone.
    pub fn end(&self) {
        let _ = self.signal(libc::SIGKILL);
        self.wait(Duration::MAX);
    }

    pub fn signal(&self, sig: i32) -> Result<(), String> {
        if !self.alive() {
            return Err("process already finished".into());
        }
        kill(self.pid, sig)
    }

    /// How it ended, "exit N" or "signal N", or empty while it runs.
    pub fn how(&self) -> String {
        use std::os::unix::process::ExitStatusExt;
        self.status.lock().unwrap().map_or(String::new(), |s| s.code().map_or(format!("signal {}", s.signal().unwrap_or(0)), |c| format!("exit {c}")))
    }

    /// The exit code, -1 for a signal, or empty while it runs.
    pub fn code(&self) -> String {
        self.status.lock().unwrap().map_or(String::new(), |s| s.code().unwrap_or(-1).to_string())
    }
}

pub fn kill(pid: i32, sig: i32) -> Result<(), String> {
    // SAFETY: kill(2) involves no memory of ours.
    if unsafe { libc::kill(pid, sig) } == 0 { Ok(()) } else { Err(std::io::Error::last_os_error().to_string()) }
}

/// Everything behind a lock is shared with the thread that runs the workflow.
/// No lock is held across anything that can block, so close() works even when
/// that thread hangs.
pub struct Daemon {
    pub tmpl: String,
    pub sock: String,
    pub state: String,
    pub log: String,
    pub dir: String,
    pub fake: String,
    timeout: Duration,
    /// How far, in ms, the step before this one sent the daemon's clock ahead.
    pub ahead: AtomicI64,
    proc: Mutex<Option<Arc<Proc>>>,
    pub conns: Mutex<Vec<BufReader<Conn>>>,
    pub pids: Mutex<BTreeMap<String, i32>>,
    /// When each of those processes started, as first seen, so a pid that
    /// went to another program meanwhile is told apart (see close).
    starts: Mutex<BTreeMap<i32, u64>>,
    pub extra: Mutex<Keys>,
    streams: Mutex<BTreeMap<String, Arc<Stream>>>,
    pub terms: Mutex<BTreeMap<String, Arc<Term>>>,
    pub owns: Mutex<BTreeMap<String, Own>>,
    pub cmd_out: Arc<Mutex<Keys>>,
    pub bg: Mutex<Vec<Arc<Proc>>>,
}

/// ph starts the phantom with itself, and a workflow counts its tabs: so not here, but for one that says
/// `write phantom-starts` before it starts ph again or on a socket of its own.
pub fn no_phantom(cmd: &mut Command, dir: &str) {
    if !std::path::Path::new(&format!("{dir}/phantom-starts")).exists() {
        cmd.env("PH_NO_PHANTOM", "1");
    }
}

/// In the program that is ph and the test tools in one (tools/fast) ours are started by a fork, and Rust only forks when something is to
/// be done in the child. Elsewhere this changes nothing.
pub fn by_fork(cmd: &mut Command) -> &mut Command {
    if std::env::var_os("FAST_LINKS").is_some() {
        // SAFETY: it does nothing.
        unsafe { std::os::unix::process::CommandExt::pre_exec(cmd, || Ok(())) };
    }
    cmd
}

pub fn new_sock() -> String {
    let n = SOCK_N.fetch_add(1, Ordering::SeqCst) + 1;
    format!("{}/{n}.sock", run_dir())
}

impl Daemon {
    pub fn new(tmpl: &str, sock: String, dir: &str, fake: &str, timeout: Duration) -> Daemon {
        Daemon {
            tmpl: tmpl.into(),
            sock,
            state: format!("{dir}/state.json"),
            log: format!("{dir}/ph.log"),
            dir: dir.into(),
            fake: fake.into(),
            timeout,
            ahead: Default::default(),
            proc: Default::default(),
            conns: Default::default(),
            pids: Default::default(),
            starts: Default::default(),
            extra: Default::default(),
            streams: Default::default(),
            terms: Default::default(),
            owns: Default::default(),
            cmd_out: Default::default(),
            bg: Default::default(),
        }
    }

    /// Fill {sock} {state} {log} {dir} {restore} in the daemon command.
    fn expand(&self, restore: bool) -> Vec<String> {
        let fill = |w: &str| {
            w.replace("{sock}", &self.sock)
                .replace("{state}", &self.state)
                .replace("{log}", &self.log)
                .replace("{dir}", &self.dir)
                .replace("{restore}", if restore { "restore" } else { "" })
        };
        self.tmpl.split_whitespace().map(fill).filter(|w| !w.is_empty()).collect()
    }

    pub fn start(&self, restore: bool) -> Result<(), String> {
        let bin = ph_bin();
        let bin_dir = bin.rsplit_once('/').map_or(".", |(d, _)| d);
        let stderr = std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(self.stderr_path()).map_err(|e| e.to_string())?;
        let words = self.expand(restore);
        let mut cmd = Command::new(words.first().ok_or("no daemon command")?);
        no_phantom(&mut cmd, &self.dir);
        let child = by_fork(&mut cmd)
            .args(&words[1..])
            .env("PH_DEFAULT_CMD", format!("{} sh", self.fake))
            .env("PH_SCROLLBACK_BYTES", env_or("PH_SCROLLBACK_BYTES", "4194304"))
            .env("PH_POWER_FILE", format!("{}/power", self.dir)) // `write power mains`; on battery without it
            // What a test types is typed by the host user: this program is the terminal they sit at (proc::test_terminal).
            .env("PH_TERMINAL", std::env::current_exe().unwrap_or_default())
            // A program with that name is looked at as a terminal app is, by a codesign that a test puts there.
            .env("PH_TERMINAL_LIKE", "/phfake-terminal")
            .env("PH_CODESIGN", format!("{}/codesign", self.dir))
            .env("PH_FAKE", &self.fake)
            .env("PH_BIN", &bin) // for fake editors that run ph move
            .env("PATH", format!("{}:{bin_dir}:{}", fake_bin(&self.fake), env_or("PATH", "")))
            // Where Claude Code keeps its session files; the fake agent writes
            // them here the way Claude does, and the daemon reads them.
            .env("CLAUDE_CONFIG_DIR", format!("{}/claude", self.dir))
            .env("CODEX_HOME", format!("{}/codex", self.dir))
            .env("COPILOT_HOME", format!("{}/copilot", self.dir))
            // Where ph looks for sessions to index, instead of the owner's own,
            // and where the ph commands in a pane keep the index.
            .env("PH_STORES", &self.dir)
            .env("PH_DIR", &self.dir)
            // Banners go to a file, never to the owner's screen.
            .env("PH_NOTIFY_DRY", format!("{}/banners", self.dir))
            // `write now "2026-12-26 09:00"`: what time it is for automations;
            // and what would keep the Mac awake is a fake that only writes that down.
            .env("PH_NOW_FILE", format!("{}/now", self.dir))
            .env("PH_CAFFEINATE", format!("{}/caffeinate", fake_bin(&self.fake)))
            // `write load 45`: how busy the machine is, and where `ph heavy` has its slots.
            // `write login gone`: the Mac no longer knows who ph is.
            .env("PH_LOGIN_FILE", format!("{}/login", self.dir))
            .env("PH_LOAD_FILE", format!("{}/load", self.dir))
            .env("PH_PACE", PACE)
            .env("HEAVY_DIR", format!("{}/heavy", self.dir))
            // A bash in a pane would write what was typed to his own.
            .env("HISTFILE", "/dev/null")
            // Where md-editor keeps words that were not saved, and asks about them the next time.
            .env("XDG_STATE_HOME", format!("{}/unsaved", self.dir))
            // Where a workflow puts a socket of its own.
            .env("PH_RUN_DIR", run_dir())
            // What a daemon started from inside a tmux would inherit;
            // no pane may see it.
            .env("TMUX", "/tmp/tmux-501/default,1,0")
            .env("TMUX_PANE", "%1")
            .current_dir(&self.dir)
            .stdin(Stdio::null())
            .stdout(stderr.try_clone().map_err(|e| e.to_string())?)
            .stderr(stderr)
            .spawn()
            .map_err(|e| e.to_string())?;
        let p = Proc::watch(child);
        *self.proc.lock().unwrap() = Some(p.clone());
        // Up when it answers, not when a connection goes through: the socket
        // takes connections from its bind on, before the restore is done and
        // they are read, and after a crash one can even reach the dying
        // daemon. Then the next request found nobody listening (r01, r06).
        let deadline = std::time::Instant::now() + Duration::from_secs(15);
        while std::time::Instant::now() < deadline {
            if call(&self.sock, &op("version"), Duration::from_secs(1)).is_ok_and(|(rep, _)| rep.ok) {
                return Ok(());
            }
            if !p.alive() {
                return Err(format!("daemon exited at start: {}", self.stderr(400)));
            }
            sleep_ms(2);
        }
        p.end(); // the callers give up on it, so it must not stay behind
        Err("daemon did not answer in 15 s".into())
    }

    pub fn proc(&self) -> Arc<Proc> {
        self.proc.lock().unwrap().clone().expect("the daemon was started")
    }

    pub fn pid(&self) -> i32 {
        self.proc().pid
    }

    pub fn alive(&self) -> bool {
        self.proc().alive()
    }

    pub fn stderr_path(&self) -> String {
        format!("{}/daemon.stderr", self.dir)
    }

    /// The tail of what the daemon printed (panics, stack traces).
    pub fn stderr(&self, n: usize) -> String {
        let b = std::fs::read(self.stderr_path()).unwrap_or_default();
        lossy(&b[b.len().saturating_sub(n)..])
    }

    pub fn call(&self, r: &Req) -> std::io::Result<(Reply, BufReader<Conn>)> {
        call(&self.sock, r, self.timeout)
    }

    pub fn request(&self, r: &Req) -> Reply {
        match self.call(r) {
            Ok((rep, _)) => rep,
            Err(e) => Reply { err: e.to_string(), ..Default::default() },
        }
    }

    pub fn snap(&self) -> Result<Snap, String> {
        let rep = timed("- state", || self.request(&op("state")));
        if !rep.ok {
            return Err(rep.err);
        }
        let s: Snap = serde_json::from_str(&rep.text).map_err(|e| e.to_string())?;
        let mut pids = self.pids.lock().unwrap();
        let mut starts = self.starts.lock().unwrap();
        for p in s.tabs.iter().flat_map(|t| &t.panes).chain(&s.popup).filter(|p| p.pid != 0) {
            pids.insert(p.name.clone(), p.pid);
            if let (std::collections::btree_map::Entry::Vacant(e), Some(t)) = (starts.entry(p.pid), start_time(p.pid)) {
                e.insert(t);
            }
        }
        Ok(s)
    }

    pub fn crash(&self) -> Result<(), String> {
        let st = self.snap().unwrap_or_default();
        self.proc().end();
        self.start_again(st)
    }

    /// A clean stop (SIGTERM, as at logout) and a start with restore.
    pub fn restart(&self) -> Result<(), String> {
        let st = self.snap().unwrap_or_default();
        let p = self.proc();
        let _ = p.signal(libc::SIGTERM);
        if !p.wait(Duration::from_secs(5)) {
            return Err("the daemon did not stop within 5 s of SIGTERM".into());
        }
        self.start_again(st)
    }

    fn start_again(&self, before: Snap) -> Result<(), String> {
        self.start(true)?;
        for _ in 0..before.clients {
            self.request(&op("attach"));
        }
        Ok(())
    }

    fn subscribe(&self, pane: &str) -> Result<BufReader<Conn>, String> {
        match self.call(&Req { pane, ..op("subscribe") }) {
            Ok((rep, br)) if rep.ok => Ok(br),
            Ok((rep, _)) => Err(format!("subscribe failed: {}", rep.err)),
            Err(e) => Err(format!("subscribe failed: {e}")),
        }
    }

    /// The two old lifecycle clients. "slow" subscribes and never reads;
    /// "gone" subscribes and disconnects at once.
    pub fn client(&self, kind: &str) -> Result<(), String> {
        let c = self.subscribe("")?;
        if kind != "gone" {
            self.conns.lock().unwrap().push(c);
        }
        Ok(())
    }

    pub fn close(&self) {
        self.close_terms();
        self.conns.lock().unwrap().clear();
        for s in self.streams.lock().unwrap().values() {
            hang_up(&s.c);
        }
        let p = self.proc();
        let _ = p.signal(libc::SIGTERM);
        if !p.wait(Duration::from_millis(500)) {
            p.end();
        }
        let _ = std::fs::remove_file(&self.sock);
        let _ = std::fs::remove_file(format!("{}.lock", self.sock)); // the daemon's lock, which it leaves
        // Only the processes that are still the ones the daemon started: a
        // pane that ended long ago may have left its pid to another program,
        // another run's or one of the owner's.
        let starts = self.starts.lock().unwrap().clone();
        for pid in self.pids.lock().unwrap().values() {
            if starts.get(pid).is_some_and(|t| start_time(*pid) == Some(*t)) {
                let _ = kill(*pid, libc::SIGKILL); // stop pane programs a daemon left behind
            }
        }
    }

    /// Subscribe to pane; start reading after `delay` (None = never).
    pub fn open_stream(&self, name: &str, pane: &str, delay: Option<Duration>) -> Result<(), String> {
        let mut br = self.subscribe(pane)?;
        let c = br.get_ref().s.try_clone().map_err(|e| e.to_string())?;
        let s = Arc::new(Stream { c, stalled: delay.is_none(), data: Default::default() });
        self.streams.lock().unwrap().insert(name.into(), s.clone());
        let Some(delay) = delay else { return Ok(()) };
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            loop {
                let f = read_frame(&mut br);
                let mut d = s.data.lock().unwrap();
                let Ok((t, p)) = f else {
                    d.closed = true;
                    return;
                };
                d.first.get_or_insert(t);
                match t {
                    b'R' => d.redraw = p,
                    b'O' => d.out.extend_from_slice(&p),
                    _ => {}
                }
            }
        });
        Ok(())
    }

    /// NAME.first, .closed, .bytes, .lines, .gaps, .last, .redraw
    pub fn stream_keys(&self, m: &mut Keys) {
        for (n, s) in self.streams.lock().unwrap().iter() {
            let mut d = s.data.lock().unwrap();
            if s.stalled && !d.closed {
                d.closed = peer_gone(&s.c);
            }
            let out = lossy(&d.out);
            let f = flood_lines(&out);
            m.insert(format!("{n}.first"), d.first.map_or(String::new(), |t| (t as char).to_string()));
            m.insert(format!("{n}.closed"), d.closed.to_string());
            m.insert(format!("{n}.bytes"), d.out.len().to_string());
            m.insert(format!("{n}.lines"), f.lines.to_string());
            m.insert(format!("{n}.gaps"), f.gaps.to_string());
            m.insert(format!("{n}.last"), f.last.to_string());
            m.insert(format!("{n}.redraw"), lossy(&d.redraw));
            m.insert(format!("{n}.end"), out.contains("END").to_string());
            m.insert(format!("{n}.out"), out);
        }
    }
}

/// A client stream that reads one pane's output.
struct Stream {
    c: UnixStream,
    stalled: bool, // never reads; closed is found by poll, see peer_gone
    data: Mutex<StreamData>,
}

#[derive(Default)]
struct StreamData {
    first: Option<u8>,
    redraw: Vec<u8>,
    out: Vec<u8>,
    closed: bool,
}

/// Whether the daemon has closed this connection, without reading from it. A
/// client that never reads cannot see an EOF behind the frames still queued in
/// its receive buffer, but the kernel reports the hang-up through poll
/// (POLLHUP) all the same.
fn peer_gone(c: &UnixStream) -> bool {
    let mut p = libc::pollfd { fd: c.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one valid pollfd, and a timeout of 0.
    unsafe { libc::poll(&mut p, 1, 0) };
    p.revents & libc::POLLHUP != 0
}

pub struct Flood {
    pub lines: i64,
    pub gaps: i64,
    pub first: i64,
    pub last: i64,
}

/// Count "line NNNNNN" lines from the fake's flood and how many times the
/// numbering skips (lost or reordered output).
pub fn flood_lines(s: &str) -> Flood {
    let mut f = Flood { lines: 0, gaps: 0, first: -1, last: -1 };
    for l in s.split('\n') {
        let Some(n) = l.find("line ").and_then(|i| l.get(i + 5..i + 11)).and_then(|n| n.parse::<i64>().ok()) else { continue };
        if f.lines > 0 && n != f.last + 1 {
            f.gaps += 1;
        }
        if f.lines == 0 {
            f.first = n;
        }
        f.lines += 1;
        f.last = n;
    }
    f
}

// ---- looking at processes from outside ----

pub fn output(prog: &str, args: &[&str]) -> String {
    Command::new(prog).args(args).output().map_or(String::new(), |o| lossy(&o.stdout))
}

fn ps(what: &str, pid: i32) -> String {
    output("ps", &["-o", what, "-p", &pid.to_string()]).trim().to_string()
}

/// When a process started, in microseconds, from the kernel's own record
/// (no ps: a ps that reads other processes can hang on a busy machine, seen
/// for minutes with ps -E).
fn start_time(pid: i32) -> Option<u64> {
    // SAFETY: plain data, filled by a call that writes at most its size.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: a valid pointer and its size.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size) };
    (n == size).then(|| info.pbi_start_tvsec * 1_000_000 + info.pbi_start_tvusec)
}

/// "" if no such process, else the first letter of ps's STAT (Z = zombie, T = stopped). Not
/// from ps itself, which was started 268 times a run to ask.
pub fn proc_state(pid: i32) -> String {
    let mut name = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PID, pid];
    let mut info = [0u8; 1024]; // a kinfo_proc, of 648 bytes; p_stat is at 36
    let mut size = info.len();
    // SAFETY: four numbers, a buffer and its size, which is set to what was written.
    let r = unsafe { libc::sysctl(name.as_mut_ptr(), 4, info.as_mut_ptr().cast(), &mut size, std::ptr::null_mut(), 0) };
    match info[36] {
        _ if r != 0 || size == 0 => "",
        4 => "T",
        5 => "Z",
        _ => "S",
    }
    .into()
}

pub fn rss_mb(pid: i32) -> f64 {
    rusage(pid).map_or(0.0, |r| r.ri_resident_size as f64 / (1 << 20) as f64)
}

/// The physical footprint in MB, which Activity Monitor shows. Unlike the
/// resident size it counts what macOS has compressed, so it does not move
/// with how busy the machine is.
pub fn footprint_mb(pid: i32) -> f64 {
    rusage(pid).map_or(0.0, |r| r.ri_phys_footprint as f64 / (1 << 20) as f64)
}

fn rusage(pid: i32) -> Option<libc::rusage_info_v2> {
    // SAFETY: plain data, filled by a call that writes one of it.
    unsafe {
        let mut r: libc::rusage_info_v2 = std::mem::zeroed();
        (libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, (&raw mut r).cast()) == 0).then_some(r)
    }
}

/// What the kernel says of a process. No lsof and no ps for it: on a busy Mac each takes tenths of a second to start, and the
/// battery asks a hundred times.
fn pidinfo<T>(pid: i32, what: i32) -> Option<T> {
    let size = size_of::<T>() as i32;
    // SAFETY: plain data, filled by a call that writes at most its size.
    unsafe {
        let mut t: T = std::mem::zeroed();
        (libc::proc_pidinfo(pid, what, 0, (&raw mut t).cast(), size) == size).then_some(t)
    }
}

pub fn fd_count(pid: i32) -> i64 {
    let mut all = vec![0u8; 4096 * libc::PROC_PIDLISTFD_SIZE as usize];
    // SAFETY: the call writes at most as many bytes as the buffer has.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, all.as_mut_ptr().cast(), all.len() as i32) };
    (n / libc::PROC_PIDLISTFD_SIZE) as i64
}

pub fn thread_count(pid: i32) -> i64 {
    pidinfo::<libc::proc_taskinfo>(pid, libc::PROC_PIDTASKINFO).map_or(0, |t| t.pti_threadnum as i64)
}

/// Direct child pids of pid, and how many are zombies.
pub fn children(pid: i32) -> (Vec<i32>, usize) {
    let mut all = vec![0i32; 8192];
    // SAFETY: the call writes at most as many bytes as the buffer has, and says how many pids it wrote.
    let n = unsafe { libc::proc_listchildpids(pid, all.as_mut_ptr().cast(), (all.len() * size_of::<i32>()) as i32) };
    all.truncate(n.max(0) as usize);
    let zombies = all.iter().filter(|p| proc_state(**p) == "Z").count();
    (all, zombies)
}

/// The programs of this run's own copy of phfake that still run, orphans too: each has
/// written down its pid in the folder `pids` beside it. A pid that another program has
/// by now does not have that path in its command.
pub fn fakes_running(fake: &str) -> Vec<i32> {
    let pids = std::fs::read_dir(std::path::Path::new(fake).with_file_name("pids")).into_iter().flatten().flatten();
    pids.map(|f| atoi(&f.file_name().to_string_lossy()) as i32).filter(|p| ps("command=", *p).contains(fake)).collect()
}

/// A folder of hard links to phfake named like the real programs (claude, copilot,
/// codex, nvim), so the daemon sees those process names (macOS names a process
/// after a symlink's target, so they cannot be symlinks).
pub fn fake_bin(fake: &str) -> String {
    static ONCE: Once = Once::new();
    // Beside the program itself, also when `fake` is a link to it.
    let real = std::fs::canonicalize(fake).map_or(fake.to_string(), |p| p.to_string_lossy().into_owned());
    let dir = format!("{}/fakebin", real.rsplit_once('/').map_or(".", |(d, _)| d));
    ONCE.call_once(|| {
        mkdir_all(&dir, 0o755);
        use std::os::unix::fs::MetadataExt;
        let ino = |path: &str| std::fs::metadata(path).map(|m| m.ino()).ok();
        for n in ["claude", "claude.exe", "codex", "copilot", "nvim", "ghostty", "caffeinate"] {
            // Already this build's: another workflow may be starting it now.
            if ino(&format!("{dir}/{n}")) == ino(fake) {
                continue;
            }
            let _ = std::fs::remove_file(format!("{dir}/{n}"));
            let _ = std::fs::hard_link(&real, format!("{dir}/{n}"));
        }
    });
    // A run whose phfake is a link by name has such a link to this folder too: its programs are told by the path they run from.
    if std::fs::read_link(fake).is_ok() {
        let own = std::path::Path::new(fake).with_file_name("fakebin");
        let _ = std::os::unix::fs::symlink(&dir, &own); // the second time it is there
        return own.to_string_lossy().into_owned();
    }
    dir
}

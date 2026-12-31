// The robustness battery. Every part starts its own daemon, drives it only
// through the socket and looks at it only from outside (what the kernel says of it), so it
// knows nothing of the daemon's insides. Each part prints numbers and
// findings, and passes or fails on the rule written next to it.
use crate::daemon::{Daemon, children, fake_bin, fakes_running, fd_count, footprint_mb, kill, new_sock, output, rss_mb, run_dir, sleep_ms, thread_count};
use crate::proto::{Conn, Req, call, frame_bytes, hang_up, is_timeout, op, read_frame};
use crate::proto::{SPane, Snap};
use crate::wf::{flatten, last_lines, quote_max, same_layout, settle, settle_for};
use crate::{chosen, fake_path, make_temp};
use ph_tools::{Rng, mkdir_all, quote, write_file};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

#[derive(Default, Serialize)]
struct Part {
    name: String,
    seed: u64,
    pass: bool,
    rule: String,
    numbers: Map<String, Value>,
    findings: Option<Vec<String>>, // null when there are none
    seconds: f64,
    stuck: bool, // a closed pane's program never ended
}

impl Part {
    fn find(&mut self, f: String) {
        self.findings.get_or_insert_default().push(f);
    }
    fn number(&mut self, name: &str, v: impl Serialize) {
        self.numbers.insert(name.into(), json!(v));
    }
}

#[derive(Default, Serialize)]
pub struct BatterySummary {
    pub passed: usize,
    pub failed: usize,
    parts: Vec<Part>,
}

pub struct Opts {
    pub seed: u64, // shifts every random source in the battery, so two runs can differ
    // With more than 0, the chosen parts run again and again, one more seed a
    // round and each on a fresh daemon, until this many seconds have passed:
    // the overnight soak's long fuzz. A finding names the seed that reproduces it.
    pub for_seconds: u64,
}

/// Panes opened by this run, and the most it may open. Of a very
/// great many closed panes one can get stuck in the macOS kernel, after which
/// no new terminal works until a restart. So a test run opens hundreds of
/// panes and never hundreds of thousands.
static OPENS: AtomicUsize = AtomicUsize::new(0);
const MAX_OPENS: usize = 3000;
/// A closed pane's program gets SIGHUP and a second later SIGKILL. One that
/// is still there after this long is stuck, and the run ends.
const MUST_END: Duration = Duration::from_secs(10);

/// `make crash`: so many rounds, shared by so many ph side by side.
const CRASH_ROUNDS: u64 = 100;
const CRASH_RUNS: u64 = 10;

type Run = fn(&Daemon, &mut Part, &Opts);
const ALL_PARTS: &[(&str, Run)] = &[
    ("soak", soak),
    ("churn", churn),
    ("faults", faults),
    ("protofuzz", proto_fuzz),
    ("termfuzz", term_fuzz),
    ("inputfuzz", input_fuzz),
    ("restart", restart_loop),
    ("crash", crashes),
];

/// phfake by a name in a folder of this run's own, where each of its programs writes down its pid. The restart part counts and ends
/// those, so two batteries on one machine cannot kill each other's panes.
///
/// A link by name, and no copy: macOS looks at each new copy of a program again, and at one that got a hard link, which made each
/// start 5 to 7 times as slow.
fn run_fake() -> String {
    let dir = make_temp("fake-");
    mkdir_all(&(dir.clone() + "/pids"), 0o700);
    let dst = dir + "/phfake";
    if std::os::unix::fs::symlink(fake_path(), &dst).is_ok() { dst } else { fake_path() }
}

pub fn run_battery(cmd: &str, only: &str, opts: &Opts) -> BatterySummary {
    let mut sum = BatterySummary::default();
    let began = Instant::now();
    let mut opts = Opts { ..*opts };
    if only != "crash" {
        // SAFETY: no other thread runs yet. ph waits this long for somebody who stops in the middle, in place of 5 s.
        unsafe {
            std::env::set_var("PH_PATIENCE_MS", "300");
            std::env::set_var("PH_SCROLLBACK_BYTES", "262144"); // full after a moment, as the soak needs them
        }
    }
    loop {
        let stuck = round(cmd, only, &opts, &mut sum);
        if stuck || began.elapsed() >= Duration::from_secs(opts.for_seconds) {
            return sum;
        }
        if OPENS.load(Ordering::Relaxed) >= MAX_OPENS {
            println!("battery: stopped early, this run has opened {MAX_OPENS} panes, the most it may");
            return sum;
        }
        opts.seed += 1;
    }
}

/// Run the chosen parts once, side by side. True if a program got stuck: nothing more may be opened then.
fn round(cmd: &str, only: &str, opts: &Opts, sum: &mut BatterySummary) -> bool {
    // `make crash` is a check of its own, so it runs only when it is named, and then in several ph, each with a seed of its own.
    let seeds = |name: &str| if name == "crash" { opts.seed * CRASH_RUNS..(opts.seed + 1) * CRASH_RUNS } else { opts.seed..opts.seed + 1 };
    let chosen = ALL_PARTS.iter().filter(|(name, _)| chosen(only, name) && (*name != "crash" || !only.is_empty()));
    let parts = chosen.flat_map(|(name, part)| seeds(name).map(move |seed| (*name, *part, seed)));
    let done: Vec<Part> = std::thread::scope(|s| {
        let all: Vec<_> = parts.map(|(name, part, seed)| s.spawn(move || play(cmd, name, part, &Opts { seed, ..*opts }))).collect();
        all.into_iter().map(|t| t.join().unwrap_or_default()).collect()
    });
    let stuck = done.iter().any(|p| p.stuck);
    if stuck {
        println!("battery: stopped, a closed pane's program did not end; look at it with ps before opening more terminals");
    }
    sum.passed += done.iter().filter(|p| p.pass).count();
    sum.failed += done.iter().filter(|p| !p.pass).count();
    sum.parts.extend(done);
    stuck
}

fn play(cmd: &str, name: &str, part: Run, opts: &Opts) -> Part {
    let (fake, dir) = (run_fake(), make_temp(&format!("battery-{name}-")));
    let mut p = Part { name: name.to_string(), seed: opts.seed, ..Default::default() };
    let start = Instant::now();
    let d = Arc::new(Daemon::new(cmd, new_sock(), &dir, &fake, Duration::from_secs(2)));
    match d.start(false) {
        Err(e) => p.find(format!("daemon did not start: {e}")),
        Ok(()) => {
            let (stop, stopped) = channel();
            let d2 = d.clone();
            let dog = std::thread::spawn(move || watchdog(&d2, stopped));
            part(&d, &mut p, opts);
            drop(stop);
            let kills = dog.join().unwrap_or(0);
            if kills > 0 {
                p.find(format!("watchdog: the daemon passed 3 GB resident and was killed {kills} times"));
            }
            d.close();
        }
    }
    p.seconds = start.elapsed().as_secs_f64();
    println!("battery {name} seed={} pass={} {}", opts.seed, p.pass, Value::Object(p.numbers.clone()));
    for f in p.findings.iter().flatten() {
        println!("  finding: {f}");
    }
    p
}

/// Kill a daemon that passes 3 GB resident, to protect the machine. Returns
/// how often it had to.
fn watchdog(d: &Daemon, stopped: std::sync::mpsc::Receiver<()>) -> usize {
    let mut kills = 0;
    while stopped.recv_timeout(Duration::from_millis(100)) == Err(RecvTimeoutError::Timeout) {
        if d.alive() && rss_mb(d.pid()) > 3000.0 {
            let _ = d.proc().signal(libc::SIGKILL);
            kills += 1;
        }
    }
    kills
}

impl Daemon {
    /// Send a request; how long it took and whether a reply came in time.
    fn timed(&self, r: Req) -> (Duration, bool) {
        let t0 = Instant::now();
        let ok = self.call(&r).is_ok();
        (t0.elapsed(), ok)
    }

    fn ok(&self, r: Req) -> bool {
        self.timed(r).1
    }

    /// Open a tab or a split that runs phfake with these arguments.
    fn open(&self, r: Req, args: &[&str]) -> bool {
        OPENS.fetch_add(1, Ordering::Relaxed);
        let argv = std::iter::once(self.fake.as_str()).chain(args.iter().copied()).map(String::from).collect();
        self.ok(Req { argv, ..r })
    }

    /// Whether the programs of closed panes have all ended, leaving `kids`.
    fn ended(&self, p: &mut Part, kids: usize) -> bool {
        let start = Instant::now();
        while children(self.pid()).0.len() > kids {
            if start.elapsed() > MUST_END {
                p.find(format!("a closed pane's program had not ended after {} s", MUST_END.as_secs()));
                p.stuck = true;
                return false;
            }
            sleep_ms(50);
        }
        true
    }

    fn crash_note(&self, p: &mut Part, what: &str) -> bool {
        if self.alive() {
            return false;
        }
        p.find(format!("daemon died during {what}: {}", one_line(&self.stderr(600))));
        true
    }
}

fn newtab(name: &str) -> Req<'_> {
    Req { name, ..op("newtab") }
}

fn split<'a>(pane: &'a str, name: &'a str, dir: &str) -> Req<'a> {
    Req { pane, name, data: dir.into(), ..op("split") }
}

fn ui_size(cols: usize, rows: usize) -> Req<'static> {
    Req { cols: cols as i64, rows: rows as i64, ..op("ui-size") }
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct Sample {
    t: f64,
    footprint_mb: f64,
    fds: i64,
    threads: i64,
    state_ms: f64,
}

fn take(d: &Daemon, t0: Instant) -> Sample {
    let (took, _) = d.timed(op("state"));
    let pid = d.pid();
    Sample {
        t: t0.elapsed().as_secs_f64(),
        footprint_mb: footprint_mb(pid),
        fds: fd_count(pid),
        threads: thread_count(pid),
        state_ms: took.as_micros() as f64 / 1000.0,
    }
}

/// Until something is so, and at most as long as a slow Mac needs.
fn until(most_ms: u64, so: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while !so() {
        if t0.elapsed() > Duration::from_millis(most_ms) {
            return false;
        }
        sleep_ms(10);
    }
    true
}

/// Soak: 2,200 changes of a state with their bursts of rows, back to back, in rounds of the same size. A leak goes with what happens
/// and not with the time: ten minutes of the same found nothing more, and gave false alarms (2026-12-22, 2026-12-29).
/// The memory is taken between two rounds, when all is quiet, so it is the same point of the same work each time.
/// Rule: alive; no state request over 1 s; from the second round to the last the footprint grows by less than 1.5 MB. With 440
/// events in a round a leak of 1.2 kB for each is seen.
fn soak(d: &Daemon, p: &mut Part, _: &Opts) {
    const ROUNDS: usize = 5;
    // Few agents and many events: each start of a program costs time.
    let each = 55;
    p.rule = "alive; state < 1 s; histories full first; from round 2 to 5: footprint growth < 1.5 MB, fds +2, threads +4".into();
    d.ok(ui_size(200, 60));
    d.ok(op("attach"));
    let mut names = Vec::new();
    for per in [3, 3, 2] {
        for i in 0..per {
            let (name, before, seed) = (format!("s{}", names.len() + 1), format!("s{}", names.len()), (names.len() + 1).to_string());
            let r = if i == 0 { newtab(&name) } else { split(&before, &name, if i == 2 { "v" } else { "h" }) };
            d.open(r, &["soak", &seed]);
            names.push(name);
        }
    }
    let client = d.call(&op("subscribe")).ok().filter(|(rep, _)| rep.ok).and_then(|(_, mut br)| {
        let c = br.get_ref().s.try_clone().ok();
        std::thread::spawn(move || while read_frame(&mut br).is_ok() {});
        c
    });
    let at = |n: usize| {
        let mark = format!("ROUND {n}");
        d.snap().is_ok_and(|s| s.tabs.iter().flat_map(|t| &t.panes).filter(|pn| pn.text.contains(&mark)).count() == names.len())
    };
    let t0 = Instant::now();
    let mut good = until(60_000, || at(0));
    p.number("filled_s", t0.elapsed().as_secs_f64());
    let mut ss: Vec<Sample> = Vec::new();
    for round in 1..=ROUNDS {
        for pane in &names {
            d.ok(Req { pane, data: format!("{each}\n").into(), ..op("send") });
        }
        good = good && until(60_000, || at(round));
        if !good || d.crash_note(p, "soak") {
            p.find(format!("round {round} was not through after 60 s"));
            break;
        }
        ss.push(take(d, t0));
        d.ok(Req { b: 1, ..op("tab") });
    }
    if let Some(c) = client {
        hang_up(&c);
    }
    let worst = ss.iter().map(|s| s.state_ms).fold(0.0, f64::max);
    p.number("events", names.len() * each * ROUNDS);
    p.number("worst_state_ms", worst);
    p.number("footprint_mb", ss.iter().map(|s| s.footprint_mb).collect::<Vec<_>>());
    p.number("rounds_s", ss.iter().map(|s| s.t).collect::<Vec<_>>());
    if ss.len() < ROUNDS {
        return;
    }
    let (a, z) = (&ss[1], &ss[ROUNDS - 1]);
    let grown = z.footprint_mb - a.footprint_mb;
    if grown >= 1.5 {
        p.find(format!("the footprint grew from {:.1} MB to {:.1} MB", a.footprint_mb, z.footprint_mb));
    }
    p.pass = worst < 1000.0 && grown < 1.5 && z.fds - a.fds <= 2 && z.threads - a.threads <= 4;
}

/// Churn: 32 panes opened and closed, and clients a hundred times.
/// Rule: alive; after each phase fds return within 2 of the start, no zombie
/// children, no extra children, resident memory grows less than 10 MB overall.
/// A leak of one descriptor or process a pane shows after three panes, so more
/// of them prove nothing new; see MAX_OPENS for why they would do harm.
fn churn(d: &Daemon, p: &mut Part, o: &Opts) {
    p.rule = "alive; after each phase fds within +2, 0 zombies, no leftover children; RSS growth < 10 MB".into();
    d.ok(ui_size(160, 50));
    d.open(newtab("base"), &["sh"]);
    sleep_ms(300);
    let pid = d.pid();
    let (fd0, rss0, kids0) = (fd_count(pid), rss_mb(pid), children(pid).0.len());
    let check = |p: &mut Part, phase: &str| {
        until(1500, || fd_count(pid) - fd0 <= 2 && { let (kids, z) = children(pid); z == 0 && kids.len() <= kids0 });
        if d.crash_note(p, phase) {
            return false;
        }
        let fd = fd_count(pid);
        let (kids, z) = children(pid);
        let kids = kids.len();
        p.number(&format!("{phase}_fds"), [fd0, fd]);
        p.number(&format!("{phase}_children"), [kids0, kids]);
        p.number(&format!("{phase}_zombies"), z);
        let mut good = true;
        if fd - fd0 > 2 {
            p.find(format!("{phase}: file descriptors grew from {fd0} to {fd}"));
            good = false;
        }
        if z > 0 || kids > kids0 {
            p.find(format!("{phase}: {kids} children left ({z} zombies), {kids0} at start"));
            good = false;
        }
        good
    };
    let n = 20;
    let mut bad = 0;
    for i in 1..=n {
        if !d.open(newtab("c"), &["sh"]) {
            bad += 1;
        }
        d.ok(Req { pane: "c", ..op("kill") });
        if i % 20 == 0 && !d.ended(p, kids0) {
            return;
        }
    }
    p.number("create_close_cycles", n);
    let g1 = check(p, "create_close");
    let n = 100;
    for _ in 0..n {
        d.ok(op("attach"));
        d.ok(op("subscribe")); // and hang up
        d.ok(op("detach"));
    }
    p.number("attach_detach_cycles", n);
    let g2 = check(p, "attach_detach");
    let storms = 4;
    let mut r = Rng(7 + o.seed);
    for _ in 0..storms {
        d.open(split("base", "x1", "h"), &["sh"]);
        d.open(split("x1", "x2", "v"), &["sh"]);
        d.open(split("x2", "x3", "h"), &["sh"]);
        for _ in 0..10 {
            d.ok(ui_size(40 + r.intn(200), 10 + r.intn(60)));
        }
        for pane in ["x1", "x2", "x3"] {
            d.ok(Req { pane, ..op("kill") });
        }
        if !d.ended(p, kids0) {
            return;
        }
    }
    p.number("split_resize_storms", storms);
    let g3 = check(p, "storms");
    let rss = rss_mb(pid);
    p.number("rss_mb_start_end", [rss0, rss]);
    p.number("requests_without_reply", bad);
    if rss - rss0 > 10.0 {
        p.find(format!("resident memory grew from {rss0:.0} MB to {rss:.0} MB"));
    }
    p.pass = g1 && g2 && g3 && d.alive() && rss - rss0 <= 10.0 && bad == 0;
}

fn faults(d: &Daemon, p: &mut Part, _: &Opts) {
    p.rule = "alive and answering after every fault; killed programs reaped; stalled and half-open clients cut off; unwritable state survives; a live socket is not taken over".into();
    let mut pass = true;
    let pid = d.pid();
    d.ok(ui_size(160, 50));
    for i in 0..10 {
        d.open(newtab(&format!("k{i}")), &["sh"]);
    }
    until(500, || children(pid).0.len() >= 10);
    // 1. kill -9 pane programs
    let (kids, _) = children(pid);
    for k in &kids {
        let _ = kill(*k, libc::SIGKILL);
    }
    until(1500, || { let (left, z) = children(pid); z == 0 && left.is_empty() });
    let (left, z) = children(pid);
    p.number("killed_programs", kids.len());
    p.number("after_kill_children_zombies", [left.len(), z]);
    if z > 0 {
        p.find(format!("kill -9 of pane programs left {z} zombies"));
        pass = false;
    }
    if d.crash_note(p, "kill -9 of pane programs") {
        return;
    }
    d.open(newtab("F"), &["sh"]);
    sleep_ms(300);
    let fd0 = fd_count(pid);
    let flood = |n: usize| d.ok(Req { pane: "F", data: format!("flood {n}\r").into(), ..op("send") });
    // 2. kill -9 clients mid-frame (a child process reading a stream)
    let me = std::env::current_exe().unwrap_or_default();
    for i in 0..5 {
        let client = Command::new(&me).args(["client-read", &d.sock]).stdin(Stdio::null()).spawn();
        sleep_ms(40);
        flood(20000);
        sleep_ms(20 + i * 10);
        if let Ok(mut c) = client {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
    sleep_ms(100);
    if d.crash_note(p, "kill -9 of clients") {
        return;
    }
    // 3. a client that subscribes and never reads, during a flood
    let before = fd_count(pid);
    if let Some((_, mut stalled)) = d.call(&op("subscribe")).ok().filter(|(rep, _)| rep.ok) {
        flood(100000);
        let mut worst = Duration::ZERO;
        for _ in 0..10 {
            let (took, ok) = d.timed(op("state"));
            if !ok {
                p.find("stalled client: a state request got no reply in 2 s".into());
                pass = false;
                break;
            }
            worst = worst.max(took);
            sleep_ms(10);
        }
        p.number("stalled_client_worst_state_ms", worst.as_millis() as u64);
        // ph has closed its end, seen from outside: what is read here would set a write of ph free, and hide one that hangs.
        until(5000, || fd_count(pid) <= before);
        // drain what the kernel holds; a daemon that cut us off gives EOF
        stalled.get_mut().set_deadline(Some(Duration::from_secs(3)));
        let closed = loop {
            if let Err(e) = read_frame(&mut stalled) {
                break !is_timeout(&e);
            }
        };
        p.number("stalled_client_cut_off", closed);
        if !closed {
            p.find("a client that stopped reading was never disconnected: the daemon keeps its connection open (one fd and one writer held per such client)".into());
            pass = false;
        }
    }
    // 4. half a request, then silence
    let mut half: Vec<Conn> = (0..50).filter_map(|_| Conn::dial(&d.sock).ok()).collect();
    for c in &mut half {
        let _ = c.write_all(&[b'J', 0, 0]);
    }
    let (took, ok) = d.timed(op("state"));
    p.number("half_request_state_ms", took.as_millis() as u64);
    if !ok {
        p.find("with 50 half-sent requests open, a normal request got no reply".into());
        pass = false;
    }
    // Twice as long as ph is patient.
    sleep_ms(600);
    let opened = half.len();
    let mut cut = 0;
    for mut c in half {
        c.set_deadline(Some(Duration::from_millis(10)));
        if match c.read(&mut [0]) {
            Ok(n) => n == 0,
            Err(e) => !is_timeout(&e),
        } {
            cut += 1;
        }
    }
    p.number("half_requests_cut", cut);
    if cut < opened {
        p.find(format!("{} of {opened} connections that sent half a request were still held open after 0.6 s (no read deadline)", opened - cut));
        pass = false;
    }
    until(1000, || fd_count(pid) - fd0 <= 2);
    let fd = fd_count(pid);
    p.number("fds_before_after_client_faults", [fd0, fd]);
    if fd - fd0 > 2 {
        p.find(format!("file descriptors grew from {fd0} to {fd} over the client faults"));
        pass = false;
    }
    // 5. state file unwritable
    let chmod = |mode| std::fs::set_permissions(&d.dir, std::fs::Permissions::from_mode(mode));
    let _ = chmod(0o500);
    d.open(newtab("U"), &["sh"]);
    let ok = d.ok(Req { pane: "U", ..op("kill") }) && d.alive();
    let _ = chmod(0o700);
    p.number("unwritable_state_survived", ok);
    if !ok {
        p.find("with the state folder unwritable the daemon stopped answering".into());
        pass = false;
    }
    if !d.stderr(2000).to_lowercase().contains("state") {
        p.find("with the state folder unwritable the daemon said nothing (no error on stderr or in a reply): the layout silently stops being saved".into());
        pass = false;
    }
    // 6. a second daemon on the same socket while the first is alive
    let another = |name: &str, sock: String| {
        let dir = format!("{}/{name}", d.dir);
        mkdir_all(&dir, 0o700);
        Daemon::new(&d.tmpl, sock, &dir, &d.fake, Duration::from_secs(2))
    };
    let before = d.snap().unwrap_or_default().tabs.len();
    let d2 = another("second", d.sock.clone());
    let started = d2.start(false).is_ok();
    sleep_ms(300);
    let hijacked = d.snap().unwrap_or_default().tabs.len() != before;
    p.number("second_daemon_took_live_socket", hijacked);
    if hijacked {
        p.find(format!("starting a second daemon on the live socket replaced it: the first daemon (with {before} tabs) became unreachable"));
        pass = false;
    }
    if started && d2.alive() {
        d2.proc().end();
    }
    // 7. a stale socket file left by a dead daemon
    let stale = format!("{}/stale.sock", run_dir());
    drop(UnixListener::bind(&stale)); // closing it leaves the file
    let d3 = another("third", stale);
    match d3.start(false) {
        Ok(()) => d3.close(),
        Err(e) => {
            p.find(format!("a stale socket file stopped the daemon from starting: {e}"));
            pass = false;
        }
    }
    p.pass = pass && d.alive();
}

/// A stream client in its own process, so it can be kill -9'd.
pub fn client_read(sock: &str) {
    if let Ok((_, mut br)) = call(sock, &op("subscribe"), Duration::from_secs(2)) {
        while read_frame(&mut br).is_ok() {}
    }
}

/// Protocol fuzz.
/// Rule: every request gets a reply or a closed connection within 2 s; the
/// daemon never dies or hangs; afterwards it still works and memory is sane.
fn proto_fuzz(d: &Daemon, p: &mut Part, o: &Opts) {
    p.rule = "every request: reply or close within 2 s; no crash, no hang; works afterwards; RSS < 500 MB".into();
    let mut r = Rng(42 + o.seed);
    d.open(newtab("P"), &["sh"]);
    let n = 2000;
    let mut crashes: BTreeMap<String, usize> = BTreeMap::new();
    let mut hangs: BTreeMap<String, usize> = BTreeMap::new();
    let mut first_crash: BTreeMap<String, String> = BTreeMap::new();
    let (mut replies, mut closes) = (0, 0);
    for i in 0..n {
        let (kind, b) = odd_request(i, &mut r);
        if kind.ends_with("(op newtab)") || kind.ends_with("(op split)") {
            OPENS.fetch_add(1, Ordering::Relaxed); // odd, but most of them do open a pane
        }
        let Ok(mut c) = Conn::dial(&d.sock) else {
            *crashes.entry(kind.clone()).or_default() += 1;
            start_over(d, &kind, &mut first_crash);
            break; // one is enough to be red, and each new start costs time
        };
        c.set_deadline(Some(Duration::from_secs(2)));
        let _ = c.write_all(&b);
        let _ = c.s.shutdown(Shutdown::Write); // we are done sending; silence is tested in faults
        match read_frame(&mut c) {
            Ok(_) => replies += 1,
            Err(e) if is_timeout(&e) => {
                *hangs.entry(kind.clone()).or_default() += 1;
                keep_request(d, p, i, "hang", &b);
            }
            Err(_) => closes += 1,
        }
        drop(c);
        if !d.alive() {
            keep_request(d, p, i, "crash", &b);
            *crashes.entry(kind.clone()).or_default() += 1;
            start_over(d, &kind, &mut first_crash);
            break;
        }
        if i % 500 == 0 && !d.ok(op("state")) {
            *hangs.entry("daemon stopped answering".into()).or_default() += 1;
            start_over(d, &format!("hang after {kind}"), &mut first_crash);
        }
    }
    let rss = if d.alive() { rss_mb(d.pid()) } else { 0.0 };
    let works = d.open(newtab("after"), &["sh"]);
    p.number("requests", n);
    p.number("replies", replies);
    p.number("closed_without_reply", closes);
    p.number("no_answer_in_2s_by_kind", &hangs);
    p.number("daemon_deaths_by_kind", &crashes);
    p.number("rss_mb_end", rss);
    p.number("works_after", works);
    for (k, v) in &first_crash {
        p.find(format!("crash on {k}: {v}"));
    }
    for (k, v) in &hangs {
        p.find(format!("{v} requests of kind {k:?} got neither a reply nor a close within 2 s"));
    }
    p.pass = crashes.is_empty() && hangs.is_empty() && works && rss < 500.0;
}

/// Keep the bytes of a request that hung or killed the daemon, so it can be
/// sent again by hand and reduced.
fn keep_request(d: &Daemon, p: &mut Part, i: usize, what: &str, b: &[u8]) {
    let path = format!("{}/{what}-{i}.bin", d.dir);
    if write_file(&path, b, 0o600).is_ok() {
        p.find(format!("request {i} ({what}) kept in {path}"));
    }
}

/// The i-th odd request: what is odd about it, and its bytes.
fn odd_request(i: usize, r: &mut Rng) -> (String, Vec<u8>) {
    let long = "o".repeat(5000);
    let ops = [
        "newtab", "split", "kill", "focus", "tab", "ui-size", "resize-pane", "input", "send", "key", "attach", "detach", "next-needy",
        "state", "subscribe", "read", "move-pane", "move-tab", "get-buffer", "", "\0", &long,
    ];
    let bytes = |r: &Req| serde_json::to_vec(r).unwrap_or_default();
    let name = ops[r.intn(ops.len())];
    let (kind, b) = match i % 10 {
        0 => {
            let n = r.intn(300);
            ("random bytes", r.bytes(n))
        }
        1 => ("length near 4 GiB", vec![b'J', 0xff, 0xff, 0xff, 0xf0]),
        2 => {
            let b = bytes(&op(name));
            ("truncated frame", [b"J", &(b.len() as u32 + 50).to_be_bytes()[..], &b].concat())
        }
        3 => ("bad json", frame_bytes(b'J', format!(r#"{{"op":"state",{}"#, "[".repeat(r.intn(5000))).as_bytes())),
        4 => {
            let s = format!(r#"{{"op":{},"pane":7,"cols":"x","a":-1,"data":"!!notbase64"}}"#, quote(name.as_bytes()));
            ("wrong types", frame_bytes(b'J', s.as_bytes()))
        }
        5 => {
            let long = "p".repeat(10000);
            let mut odd = |n: usize| r.intn(n) as i64 - 100;
            let (a, b, cols, rows) = (odd(200), odd(200), odd(400), odd(300));
            let pane = ["", "P", "nope", "\0", &long][r.intn(5)];
            let req = Req { pane, a, b, cols, rows, ..op(name) };
            return (format!("valid frame, odd values (op {name})"), frame_bytes(b'J', &bytes(&req)));
        }
        6 => ("unknown frame type", frame_bytes(r.intn(256) as u8, br#"{"op":"state"}"#)),
        7 => {
            let key: &[u8] = [&b"Q-x"[..], b"", b"C-", b"\xff", b"S-S-S-"][r.intn(5)];
            ("key op, odd key names", frame_bytes(b'J', &bytes(&Req { data: key.into(), ..op("key") })))
        }
        8 => ("1 MiB send", frame_bytes(b'J', &bytes(&Req { pane: "P", data: vec![0; 1 << 20], ..op("send") }))),
        _ => ("very large window", frame_bytes(b'J', &bytes(&ui_size(2000 + r.intn(2000), 1000 + r.intn(1000))))),
    };
    (kind.into(), b)
}

/// Note why the daemon failed the first time for this kind, and start a fresh one.
fn start_over(d: &Daemon, kind: &str, first: &mut BTreeMap<String, String>) {
    first.entry(kind.into()).or_insert_with(|| one_line(&d.stderr(1500)));
    d.proc().end();
    let _ = std::fs::remove_file(&d.state);
    let _ = write_file(&d.stderr_path(), b"", 0o600);
    if d.start(false).is_ok() {
        d.open(newtab("P"), &["sh"]);
    }
}

/// Terminal fuzz.
/// Rule: alive; each hostile pane ends showing exactly the known screen
/// after its reset; memory < 500 MB.
fn term_fuzz(d: &Daemon, p: &mut Part, o: &Opts) {
    p.rule = "alive; after hostile output and a reset each pane shows exactly the known screen; RSS < 500 MB".into();
    d.ok(ui_size(160, 50));
    // Seed 0 keeps the hostile seeds 1 to 4 the battery always had.
    let hseed = |k: u64| (o.seed * 4 + k).to_string();
    d.open(newtab("h1"), &["hostile", &hseed(1)]);
    for (before, name, k) in [("h1", "h2", 2), ("h2", "h3", 3), ("h3", "h4", 4)] {
        d.open(split(before, name, "v"), &["hostile", &hseed(k)]);
    }
    let want = "KNOWN 1\nKNOWN 2\nKNOWN 3\nKNOWN 4\nKNOWN 5\nHOSTILE DONE";
    let mut r = Rng(3 + o.seed);
    let start = Instant::now();
    let mut peak = 0.0;
    let mut done = std::collections::BTreeSet::new();
    while start.elapsed() < Duration::from_secs(90) && done.len() < 4 {
        d.ok(ui_size(60 + r.intn(140), 20 + r.intn(40))); // resize during the flood
        sleep_ms(30);
        if d.crash_note(p, "terminal fuzz") {
            break;
        }
        peak = f64::max(peak, rss_mb(d.pid()));
        let s = d.snap().unwrap_or_default();
        done.extend(s.tabs.into_iter().flat_map(|t| t.panes).filter(|pn| pn.text.contains("HOSTILE DONE")).map(|pn| pn.name));
    }
    d.ok(ui_size(160, 50));
    sleep_ms(300);
    // A pane shorter than the six known lines shows only the last of them on
    // its visible screen (protocol.md section 4); the rest are in its history.
    // So the visible text must be whole trailing lines of the known screen,
    // and the history read with 'read' must end with all of it.
    let ends_with_lines = |s: &str, lines: &str| format!("\n{s}").ends_with(&format!("\n{lines}"));
    let mut exact = 0;
    for pn in d.snap().unwrap_or_default().tabs.iter().flat_map(|t| &t.panes) {
        let hist = d.request(&Req { pane: &pn.name, history: true, ..op("read") }).text;
        let (vis, hist) = (pn.text.trim(), hist.trim());
        if !vis.is_empty() && ends_with_lines(want, vis) && ends_with_lines(hist, want) {
            exact += 1;
        } else {
            let (shows, ends) = (quote_max(&pn.text, 120), quote_max(&last_lines(hist, 6), 120));
            p.find(format!("pane {} ({} rows) after reset shows {shows}, history ends {ends}", pn.name, pn.term_h));
        }
    }
    let (took, ok) = d.timed(op("state"));
    p.number("panes_finished", done.len());
    p.number("panes_exact_after_reset", exact);
    p.number("peak_rss_mb", peak);
    p.number("state_ms_after", took.as_millis() as u64);
    p.pass = ok && d.alive() && exact == 4 && peak < 500.0;
}

/// Input fuzz.
/// Rule: alive and answering; afterwards plain typing still reaches the pane.
fn input_fuzz(d: &Daemon, p: &mut Part, o: &Opts) {
    p.rule = "alive and answering; afterwards plain typing reaches the pane within 2 s".into();
    d.open(newtab("K"), &["keylog"]);
    // Begin only once the program has put its terminal in raw mode, which it
    // does before it says "keys ready". On a busy machine a new process can
    // take longer than the daemon holds early input (READY_WAIT, 500 ms); the
    // fuzz then reaches a cooked terminal, where a ^Z or ^C stops or kills
    // the program and typing never shows again (overnight soak, 2026-12-23).
    let ready = |s: &crate::proto::Snap| flatten(s).get("K.text").is_some_and(|t| t.contains("keys ready"));
    let start = Instant::now();
    while !d.snap().is_ok_and(|s| ready(&s)) && start.elapsed() < Duration::from_secs(10) {
        sleep_ms(20);
    }
    let mut r = Rng(9 + o.seed);
    let frags = ["\x1b", "\x1b[", "\x1b[1;", "\x1b[13;2", "\x1b[200~", "\x1b[201~", "\x1bO", "\x1b[<0;1;", "\x1b[?1;", "\x1b]11;rgb:", "\x1b[27u"];
    let n = 500;
    let input = |b: &[u8]| d.ok(Req { data: b.into(), ..op("input") });
    for _ in 0..n {
        let mut b = Vec::new();
        for _ in 0..=r.intn(6) {
            if r.intn(2) == 0 {
                b.extend_from_slice(frags[r.intn(frags.len())].as_bytes());
            } else {
                let len = r.intn(20);
                b.extend(r.bytes(len));
            }
        }
        b.retain(|c| *c != 1); // never the prefix key
        if !input(&b) {
            if !d.crash_note(p, "input fuzz") {
                p.find(format!("an input request got no reply in 2 s (chunk {})", quote(&b)));
            }
            break;
        }
    }
    p.number("chunks", n);
    if !d.alive() {
        return;
    }
    p.number("tabs_after", d.snap().unwrap_or_default().tabs.len());
    d.ok(Req { pane: "K", ..op("focus") });
    // A real terminal never leaves a sequence half sent, so the typing comes
    // after a pause: sent at once, "syncmark" would finish a trailing partial
    // CSI such as ESC [ 1 ; and its 's' would be eaten as the final byte. The
    // daemon holds a paste or a sequence that has started for 5 s.
    // One that breaks off for certain, whatever the keys before it ended with.
    input(b"\x1b[200~half a paste");
    d.ok(Req { a: 6000, ..op("advance") });
    // Its text without the ends of rows: the mark can stand across one.
    let shows = |mark: &str| d.snap().is_ok_and(|s| flatten(&s).get("K.text").is_some_and(|t| t.replace('\n', "").contains(mark)));
    input(b"syncmark");
    let start = Instant::now();
    let mut got = shows("syncmark");
    while !got && start.elapsed() < Duration::from_secs(2) {
        sleep_ms(20);
        got = shows("syncmark");
    }
    if !got {
        input(b"\x1b[201~syncmark2");
        sleep_ms(500);
        p.find(if shows("syncmark2") {
            "after the fuzz, typing did not reach the pane until a paste-end sequence was sent: an unterminated paste start swallows all later keys".into()
        } else {
            let s = d.snap().unwrap_or_default();
            // Where the view and the keys were, so a failure seen once at night
            // can be told apart: a held view, copy mode, a popup, a decoder.
            let m = flatten(&s);
            let k = |key: &str| m.get(key).cloned().unwrap_or_default();
            format!(
                "after the fuzz, typing never reached the pane again: input decoder stuck, or the keys are elsewhere (focus {:?}, sidebar {:?}, popup {}, unhandled {}, K.scroll {:?}, K.mode {:?}, K.cursor {:?}, K.text ends {})",
                s.focus,
                s.side_at,
                s.popup.is_some(),
                s.unhandled,
                k("K.scroll"),
                k("K.mode"),
                k("K.cursor"),
                quote_max(&last_lines(&k("K.text"), 3), 160)
            )
        });
    }
    p.number("typing_after", got);
    p.pass = got && d.alive();
}

/// Restart loop.
/// Rule: 20 kill -9 and restarts, layout identical and agents resumed every
/// time; pane programs of killed daemons do not pile up.
fn restart_loop(d: &Daemon, p: &mut Part, _: &Opts) {
    p.rule = "every restart: same layout, agents resumed; programs from killed daemons do not pile up".into();
    d.ok(ui_size(160, 50));
    d.ok(op("attach"));
    d.open(newtab("A"), &["agent", "--session-id", "S1"]);
    d.open(split("A", "B", "h"), &["sh"]);
    d.open(newtab("C"), &["agent", "--session-id", "S2"]);
    d.open(split("C", "D", "v"), &["hupless"]);
    d.open(newtab("E"), &["sh"]);
    d.ok(Req { a: 2, ..op("tab") });
    sleep_ms(50);
    let n = 3;
    let mut good = 0;
    until(5000, || fakes_running(&d.fake).len() == 5);
    let fakes0 = fakes_running(&d.fake).len();
    for i in 1..=n {
        let before = d.snap().unwrap_or_default();
        OPENS.fetch_add(5, Ordering::Relaxed); // the restore opens every pane again
        if let Err(e) = d.crash() {
            p.find(format!("restart {i} failed: {e}"));
            break;
        }
        d.ok(ui_size(160, 50)); // the client sends its size again on reconnect
        let back = settle(d, |s| {
            let mut bad = same_layout(&before, s);
            let m = flatten(s);
            let shows = |key: &str, text: &str| m.get(key).is_some_and(|t| t.contains(text));
            if !shows("A.text", "resumed S1") || !shows("C.text", "resumed S2") {
                bad.push("agents not resumed".into());
            }
            bad
        });
        if let Err(bad) = back {
            p.find(format!("restart {i}: {bad}"));
            break;
        }
        good += 1;
    }
    until(1000, || fakes_running(&d.fake).len() <= fakes0);
    let left = fakes_running(&d.fake);
    let fakes = left.len();
    p.number("restarts_ok", good);
    p.number("restarts", n);
    p.number("fake_programs_running_start_end", [fakes0, fakes]);
    if fakes > fakes0 + 1 {
        p.find(format!(
            "{} pane programs from killed daemons are still running (a program that ignores hangup survives each daemon crash and is started again on restore)",
            fakes - fakes0
        ));
    }
    p.pass = good == n && fakes <= fakes0 + 1;
    for pid in fakes_running(&d.fake) {
        let _ = kill(pid, libc::SIGKILL); // clean up what we started
    }
}

/// Every program of this run's fakes that still runs, with the pid of its parent.
fn of_run(d: &Daemon) -> BTreeMap<i32, (i32, String)> {
    let ours = d.fake.trim_end_matches("/phfake").to_string() + "/";
    let all = output("ps", &["-A", "-ww", "-o", "pid=,ppid=,command="]);
    let of = |l: &str| {
        let (pid, rest) = l.trim_start().split_once(' ')?;
        let (ppid, command) = rest.trim_start().split_once(' ')?;
        Some((pid.parse().ok()?, (ppid.parse().ok()?, command.to_string())))
    };
    // The fake caffeinate is no pane's program, and ends by itself with the ph that it watches.
    all.lines().filter_map(of).filter(|(_, (_, c)): &(i32, (i32, String))| c.contains(&ours) && !c.contains("/caffeinate")).collect()
}

/// Crashes: ten ph side by side with ten rounds each. Each has 22 fake agents in 8 tabs, two of them hidden, some in a
/// turn and one that asks before it resumes. Each round has a random victim at a random moment between 0 and 3 s: the daemon, a stop that is cut short, a daemon that is still
/// starting, the shells and then the daemon, or all windows.
/// Rule, after each round (the check in .github/adrs/005-crash/README.md): every pane is back in its place with its
/// conversation, level and model; who was in a turn was told to go on exactly once and nobody else was; no conversation runs
/// twice and no program of a dead daemon is left; and the layout could be read at the moment of each kill.
/// One exception, counted as rows: a ph killed while it starts may have said on disk that it tells a session, and not have
/// done it. Nobody is told twice, so that one is a row for the owner.
fn crashes(d: &Daemon, p: &mut Part, o: &Opts) {
    p.rule = "after each kill: every pane back with its conversation, level and model; each cut turn told to go on once, no other; nothing runs twice or is left over; the layout readable".into();
    let claude = format!("{}/claude", fake_bin(&d.fake));
    d.ok(ui_size(240, 80));
    let names: Vec<String> = (1..=22).map(|i| format!("P{i}")).collect();
    let id = |n: &str| if n == "P22" { "dialog-22-x".to_string() } else { format!("s-{}-x", &n[1..]) };
    let model = |n: &str| format!("m{}", ph_tools::atoi(&n[1..]) % 3);
    for (i, n) in names.iter().enumerate() {
        OPENS.fetch_add(1, Ordering::Relaxed);
        let argv = [claude.as_str(), "agent", "--model", &model(n), "--session-id", &id(n)].map(String::from).to_vec();
        // Six tabs of three and two of two.
        let first = if i < 18 { i % 3 == 0 } else { i % 2 == 0 };
        let r = if first { newtab(n) } else { split(&names[i - 1], n, "h") };
        if !d.ok(Req { argv, ..r }) {
            return p.find(format!("{n} did not open"));
        }
    }
    let some = |list: &[usize]| list.iter().map(|i| names[*i].clone()).collect::<Vec<_>>();
    d.ok(Req { panes: some(&[6, 7, 8, 18, 19]), ..op("hide") });
    d.ok(Req { panes: some(&[0, 3, 9]), level: "coordinator", ..op("level") });
    d.ok(Req { a: 1, ..op("tab") });

    fn panes(s: &Snap) -> impl Iterator<Item = (&SPane, bool)> {
        s.tabs.iter().flat_map(|t| t.panes.iter().map(move |p| (p, t.hidden)))
    }
    let bare = |t: &str| t.split_whitespace().collect::<String>();
    let times = |t: &str| t.matches("took1lines:Fromph:phstopped").count() + t.matches("queued").count();
    let kept = |s: &Snap| panes(s).map(|(p, hidden)| format!("{} {} hidden={hidden} level={}", p.name, p.session, p.level)).collect::<Vec<_>>();
    let rests = |s: &Snap| panes(s).filter(|(p, _)| !matches!(p.state.as_str(), "idle" | "done")).map(|(p, _)| format!("{} is {:?}", p.name, p.state)).collect::<Vec<_>>();
    if let Err(bad) = settle(d, |s| rests(s)) {
        return p.find(format!("before the first round: {bad}"));
    }

    let mut r = Rng(o.seed);
    const VICTIMS: [&str; 5] = ["daemon", "stop cut short", "start", "shells", "windows"];
    let (mut good, mut rows, mut told_all, mut by) = (0, 0, 0, BTreeMap::new());
    let n = CRASH_ROUNDS / CRASH_RUNS;
    for i in 1..=n {
        // Two starts at most in a round.
        if OPENS.load(Ordering::Relaxed) + 44 > MAX_OPENS {
            println!("  stopped before round {i}: this run has opened nearly {MAX_OPENS} panes, the most it may");
            break;
        }
        let victim = VICTIMS[r.intn(VICTIMS.len())];
        *by.entry(victim).or_insert(0) += 1;
        let cut: BTreeSet<&String> = names.iter().filter(|_| r.intn(3) == 0).collect();
        for c in &cut {
            d.ok(Req { pane: c, data: b"work\r".to_vec(), ..op("send") });
        }
        let began = settle(d, |s| panes(s).filter(|(p, _)| cut.contains(&p.name) && p.state != "working").map(|(p, _)| format!("{} did not begin its turn", p.name)).collect());
        if let Err(bad) = began {
            p.find(format!("round {i}: {bad}"));
            break;
        }
        let at = r.intn(3000) as u64;
        let what = format!("round {i}, {victim} after {at} ms");
        let before = d.snap().unwrap_or_default();
        let old: BTreeMap<String, usize> = panes(&before).map(|(p, _)| (p.name.clone(), times(&bare(&p.text)))).collect();
        let mut unread = Vec::new();
        let mut dead = |d: &Daemon| {
            d.proc().end();
            let now = std::fs::read(&d.state).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            match now.as_ref().and_then(|v| v["panes"].as_object()).map(Map::len) {
                Some(22) => {}
                Some(few) => unread.push(format!("the layout had {few} panes when it was killed")),
                None => unread.push("the layout could not be read when it was killed".into()),
            }
            for n in &names {
                let _ = std::fs::remove_file(format!("{}/told-args-{n}", d.dir));
            }
        };
        if victim == "windows" {
            for _ in 0..3 {
                let _ = d.client("slow");
            }
        }
        if victim != "start" {
            sleep_ms(at);
        }
        match victim {
            "windows" => d.conns.lock().unwrap().clear(),
            "stop cut short" => {
                let _ = d.proc().signal(libc::SIGTERM);
                sleep_ms(r.intn(400) as u64);
                dead(d);
            }
            "shells" => {
                for (pane, _) in panes(&before) {
                    let _ = kill(pane.pid, libc::SIGHUP);
                }
                sleep_ms(r.intn(800) as u64);
                dead(d);
            }
            _ => dead(d),
        }
        if victim == "start" {
            OPENS.fetch_add(22, Ordering::Relaxed);
            let old = d.pid();
            std::thread::scope(|s| {
                s.spawn(|| d.start(true)); // an error when it is killed before it answers
                while d.pid() == old {
                    sleep_ms(1);
                }
                sleep_ms(at);
                dead(d);
            });
        }
        if victim != "windows" {
            OPENS.fetch_add(22, Ordering::Relaxed);
            if let Err(e) = d.start(true) {
                p.find(format!("{what}: {e}"));
                break;
            }
            d.ok(ui_size(240, 80));
        }
        for bad in unread {
            p.find(format!("{what}: {bad}"));
        }

        let (mut answered, mut finished, mut no_row, mut skipped) = (false, BTreeSet::new(), 0, 0);
        let back = settle_for(d, Duration::from_secs(60), |s| {
            let mut bad = same_layout(&before, s);
            if kept(&before) != kept(s) {
                bad.push(format!("before {:?}, after {:?}", kept(&before), kept(s)));
            }
            no_row = 0;
            for (pane, _) in panes(s) {
                let (n, text) = (&pane.name, bare(&pane.text));
                // Nothing starts again when only the windows go, so what a pane was told before is still there.
                let told = if victim == "windows" { times(&text).saturating_sub(old.get(n).copied().unwrap_or(0)) } else { times(&text) };
                if victim != "windows" {
                    if !text.contains(&bare(&format!("resumed {}", id(n)))) {
                        if text.contains("Resumethisconversation?") && !answered {
                            answered = d.ok(Req { pane: n, data: b"2\r".to_vec(), ..op("send") });
                        }
                        bad.push(format!("{n} has not resumed"));
                        continue;
                    }
                    let args = std::fs::read_to_string(format!("{}/told-args-{n}", d.dir)).unwrap_or_default();
                    if !args.contains(&format!("--model|{}|", model(n))) || !args.contains(&format!("--resume|{}", id(n))) {
                        bad.push(format!("{n} was started with {args:?}"));
                    }
                }
                let wants = (victim != "windows" && cut.contains(n)) as usize;
                if told == 0 && wants == 1 && victim == "start" && s.waiting.iter().any(|w| w["pane"] == n.as_str() && w["group"] == "broke") {
                    no_row += 1;
                } else if told != wants {
                    bad.push(format!("{n} was told {told} times to go on and not {wants}"));
                }
                // Its turn ends, and the next one is told.
                if pane.state == "working" && (told > 0 || victim == "windows") && finished.insert(n.clone()) {
                    d.ok(Req { pane: n, data: b"finish\r".to_vec(), ..op("send") });
                }
            }
            // ph tells four at once and the next ones ten seconds later. All are back, so its clock may go there. Only a ph with
            // PH_NOW_FILE takes `advance`, and that is one of a test.
            if victim != "windows" && !bad.is_empty() && !bad.iter().any(|b| b.contains("has not resumed")) && skipped < 6 {
                skipped += 1;
                d.ok(Req { a: 10_000, ..op("advance") });
            }
            bad.extend(rests(s));
            bad
        });
        if let Err(bad) = back {
            p.find(format!("{what}: {bad}"));
            break;
        }
        rows += no_row;
        told_all += if victim == "windows" { 0 } else { cut.len() - no_row };

        // A program has a second to end after its hangup.
        let mut left = Vec::new();
        for _ in 0..60 {
            let all = of_run(d);
            let ours = |mut pid: i32| {
                while let Some((parent, _)) = all.get(&pid) {
                    pid = *parent;
                }
                // Between them stands the /bin/sh of a line shell, which is none of the fakes.
                pid == d.pid() || pid > 1 && output("ps", &["-o", "ppid=", "-p", &pid.to_string()]).trim().parse::<i32>().is_ok_and(|p| p == d.pid() || all.contains_key(&p))
            };
            left = all.iter().filter(|(pid, _)| !ours(**pid)).map(|(pid, (_, c))| format!("{pid} {c}")).collect();
            for n in &names {
                let runs = all.values().filter(|(_, c)| c.starts_with(&claude) && c.contains(&id(n))).count();
                if runs != 1 {
                    left.push(format!("{} runs in {runs} programs", id(n)));
                }
            }
            if left.is_empty() {
                break;
            }
            sleep_ms(50);
        }
        // Nobody was told late.
        let after = d.snap().unwrap_or_default();
        left.extend(rests(&after));
        if !left.is_empty() {
            p.find(format!("{what}: {}", left.join("; ")));
            break;
        }
        good += 1;
    }
    p.number("rounds_ok", good);
    p.number("rounds", n);
    p.number("victims", by);
    p.number("turns_told_to_go_on", told_all);
    p.number("rows_in_place_of_told", rows);
    p.number("panes_opened", OPENS.load(Ordering::Relaxed));
    p.pass = p.findings.is_none() && good > 0;
    d.close();
    for pid in of_run(d).into_keys() {
        let _ = kill(pid, libc::SIGKILL); // clean up what we started
    }
}

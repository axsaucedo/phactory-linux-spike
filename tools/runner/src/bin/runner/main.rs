//! runner: runs ph's workflows, battery and speed bench. It talks to the daemon only through
//! its socket and looks at it from outside (ps, lsof). It shares no code with
//! ph; src/lib.rs says why.
//!
//!   runner run --daemon-cmd 'CMD' --workflows DIR [--workflows DIR2] [--only NAME,'PREFIX*'] [--jobs N] [--repeat N] [--json FILE] [--passed FILE --inputs A,B,... [--all yes]]
//!   runner battery --daemon-cmd 'CMD' [--only soak,churn,...] [--seed N] [--for-seconds N] [--json FILE]
//!   runner bench --daemon-cmd 'CMD' --baseline FILE [--json FILE]          compare with the baseline
//!   runner bench-update --daemon-cmd 'CMD' --baseline FILE [--json FILE]   write it
//!   runner quick --daemon-cmd 'CMD' --baseline FILE [--json FILE]          ph alone, in seconds: what it does, not how long it takes
//!   runner quick-set --daemon-cmd 'CMD' --baseline FILE                    set its limits, once: it never changes a file that is there
//!   runner drive --daemon-cmd 'CMD' --baseline FILE [--json FILE]          driving ph from a program (drive.rs)
//!   runner drive-update --daemon-cmd 'CMD' --baseline FILE                 write its baseline
//!   runner drive-table --daemon-cmd 'CMD' [--panes 5,15,30]                its long table, which judges nothing
//!   runner answers --daemon-cmd 'CMD' [--only GROUP] [--repeat 3] [--json FILE]  how soon each action shows something (answers.rs)
//!   runner answers-broken --daemon-cmd 'CMD' [--only CASE] [--json FILE]     what is said when something fails, to read; judges nothing
//!   runner one --daemon-cmd 'CMD' --workflows DIR --only NAME --json FILE  one workflow; what `run` starts for each
//!
//! --passed is where `run` keeps what each workflow last passed with: the workflow and every
//! file in --inputs (ph, this runner, the fakes, ...), by their content. One that would be the
//! same again is not run, unless --all.
//!
//! CMD starts a daemon in the foreground: words between spaces, no shell. It may use {sock} {state} {log} {dir}
//! and {restore} ("restore" when the runner restarts it after a crash, else empty).
//! See docs/protocol.md for what the daemon must speak.
mod answers;
mod battery;
mod bench;
mod daemon;
mod drive;
mod proto;
#[cfg(target_os = "linux")]
#[path = "sys/linux.rs"]
mod sys;
#[cfg(target_os = "macos")]
#[path = "sys/mac.rs"]
mod sys;
mod term;
mod tmuxref;
mod wf;

use daemon::{Daemon, Proc, STARTING, end_run, env_or, fake_bin, new_sock};
use serde::Serialize;
use std::os::unix::fs::DirBuilderExt;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use wf::{Outcome, Workflow, load_workflow, load_workflows, ms_since};

/// phfake next to this runner binary.
fn fake_path() -> String {
    let me = std::env::current_exe().unwrap_or_default();
    me.with_file_name("phfake").to_string_lossy().into_owned()
}

/// A new folder under PH_RUNNER_TMP (or tmp/runner).
fn make_temp(prefix: &str) -> String {
    let root = std::path::absolute(env_or("PH_RUNNER_TMP", "tmp/runner")).unwrap_or_default();
    let root = root.to_string_lossy();
    ph_tools::mkdir_all(&root, 0o700);
    loop {
        // Neither digits nor vowels, and no x or z: the name is on many a screen, and "100" in it
        // was taken for what must not be there (y02), and "zz" for what matches nothing (o05).
        let mut n = std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos() as usize;
        let mut t = String::new();
        for _ in 0..7 {
            t.push(b"bcdfghjkmnpqrstvw"[n % 17] as char);
            n /= 17;
        }
        let dir = format!("{root}/{prefix}{t}");
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            _ => return dir, // a folder we cannot make fails at the daemon's start
        }
    }
}

/// Stop what the run started, remove its folder, and exit.
fn finish(code: i32) -> ! {
    end_run();
    std::process::exit(code);
}

static SIGNALLED: AtomicI32 = AtomicI32::new(-1);

extern "C" fn on_signal(sig: i32) {
    let b = sig as u8;
    // SAFETY: write(2) is async-signal-safe, and the byte lives on this stack.
    unsafe { libc::write(SIGNALLED.load(Ordering::SeqCst), (&raw const b).cast(), 1) };
}

/// On Ctrl-C, SIGTERM or a closed terminal, end the run as at its end. The
/// handler only writes to a pipe, and a thread does the work. A handler is
/// reset by exec, so the children still get these signals as usual (a mask
/// would be inherited and keep the daemons from stopping).
fn finish_on_signals() {
    let mut fds = [0; 2];
    // SAFETY: pipe(2) fills two fds; fcntl and signal take plain values.
    unsafe {
        if libc::pipe(fds.as_mut_ptr()) != 0 {
            return;
        }
        for fd in fds {
            libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
        }
        SIGNALLED.store(fds[1], Ordering::SeqCst);
        for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            libc::signal(sig, on_signal as *const () as libc::sighandler_t);
        }
    }
    std::thread::spawn(move || {
        let mut b = [0u8];
        // SAFETY: reads one byte into b.
        while unsafe { libc::read(fds[0], b.as_mut_ptr().cast(), 1) } != 1 {}
        eprintln!("runner: signal {}, stopping the run", b[0]);
        finish(128 + b[0] as i32);
    });
}

fn usage(msg: &str) -> ! {
    eprintln!("{msg}\nusage: runner run|battery|bench --daemon-cmd CMD ...");
    std::process::exit(2);
}

/// The runner is often started in a pane of the owner's own ph, whose PH_SOCK,
/// PH_DIR and PH_PANE lead to his session. Nothing a test starts may inherit
/// them, so only what is meant for the runner itself stays. Nor do they inherit which terminal
/// app that is, which ph heeds: a workflow that needs one says it.
fn leave_his_ph() {
    const OURS: [&str; 6] = ["PH_BIN", "PH_RUNNER_TMP", "PH_NOTIFY_HELPER", "PH_EDITOR_BIN", "PH_SHIPPED", "PH_VERBOSE"];
    for (k, _) in std::env::vars_os().filter(|(k, _)| k.to_str().is_some_and(|k| k.starts_with("TERM_PROGRAM") || k.starts_with("PH_") && !OURS.contains(&k))) {
        // SAFETY: the first thing main does, so there is no other thread.
        unsafe { std::env::remove_var(k) };
    }
}

fn number<T: std::str::FromStr>(flag: &str, value: &str) -> T {
    value.parse().unwrap_or_else(|_| usage(&format!("{flag}: not a number: {value}")))
}

/// Public for the program that is ph and the test tools in one (tools/fast).
pub fn main() {
    leave_his_ph();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else { usage("no command") };
    let (mut cmd, mut dirs, mut only, mut jobs, mut repeat, mut json) = (String::new(), Vec::new(), String::new(), 1, 1, String::new());
    let (mut baseline, mut before) = (String::new(), Before::default());
    let mut sizes = vec![5, 15, 30];
    let mut opts = battery::Opts { seed: 0, for_seconds: 0 };
    if let ("client-read", Some(sock)) = (command.as_str(), args.get(1)) {
        return battery::client_read(sock); // battery helper: a stream client to kill -9
    }
    let mut it = args[1..].iter();
    while let Some(a) = it.next() {
        // --name value or --name=value, with one dash or two
        let name = a.trim_start_matches('-');
        let (name, value) = match name.split_once('=') {
            Some((n, v)) => (n, v.to_string()),
            None => (name, it.next().unwrap_or_else(|| usage(&format!("{a} needs a value"))).clone()),
        };
        match name {
            "daemon-cmd" => cmd = value,
            "workflows" => dirs.push(value), // repeatable
            "only" => only = value,
            "jobs" => jobs = number(a, &value),
            "repeat" => repeat = number(a, &value),
            "json" => json = value,
            "baseline" => baseline = value,
            "panes" => sizes = value.split(',').map(|n| number(a, n)).collect(),
            "passed" => before.file = value,
            "inputs" => before.inputs = value.split(',').map(String::from).collect(),
            "all" => before.all = true,
            "seed" => opts.seed = number(a, &value),
            "for-seconds" => opts.for_seconds = number(a, &value), // repeat the parts, a new seed a round
            _ => usage(&format!("unknown flag {a}")),
        }
    }
    if cmd.is_empty() {
        usage("--daemon-cmd is required");
    }
    finish_on_signals();
    if command == "one" {
        finish(one_workflow(&cmd, &dirs[0], &only, &json));
    }
    if let Some(why) = Some(command).filter(|c| ["bench", "drive", "answers"].iter().any(|b| c.starts_with(b))).and_then(|_| bench::low_priority()) {
        eprintln!("{command}: {why}");
        finish(2);
    }
    let load = bench::load();
    let start = Instant::now();
    let mut late = Vec::new();
    let (summary, passed, failed) = match command.as_str() {
        "run" => {
            let s = run_workflows(&cmd, &dirs, &only, jobs, repeat, &json, &before);
            for r in &s.results {
                late.extend(r["late"].as_array().into_iter().flatten().filter_map(|l| Some(format!("late: {} {}", r["name"].as_str()?, l.as_str()?))));
            }
            (serde_json::to_string_pretty(&s), s.passed, s.failed)
        }
        "battery" => {
            // Few odd requests in a run, so each run has others. The seed stands in its lines, and --seed plays it again.
            if opts.seed == 0 {
                opts.seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_millis() as u64 % 100_000 + 1);
            }
            let s = battery::run_battery(&cmd, &only, &opts);
            (serde_json::to_string_pretty(&s), s.passed, s.failed)
        }
        "bench" | "bench-update" => match bench::run_bench(&cmd, &baseline, command == "bench-update") {
            Ok((all, passed, failed)) => (serde_json::to_string_pretty(&all), passed, failed),
            Err(e) => {
                eprintln!("bench: {e}");
                finish(1);
            }
        },
        "quick" | "quick-set" => match bench::run_quick(&cmd, &baseline, command == "quick-set") {
            Ok((all, passed, failed)) => (serde_json::to_string_pretty(&all), passed, failed),
            Err(e) => {
                eprintln!("{command}: {e}");
                finish(1);
            }
        },
        "answers" => match answers::run_answers(&cmd, &only, repeat) {
            Ok((all, passed, failed)) => (serde_json::to_string_pretty(&all), passed, failed),
            Err(e) => {
                eprintln!("answers: {e}");
                finish(1);
            }
        },
        "answers-broken" => match answers::run_broken(&cmd, &only) {
            Ok((all, passed, failed)) => (serde_json::to_string_pretty(&all), passed, failed),
            Err(_) => finish(1),
        },
        "drive" | "drive-update" | "drive-table" => match if command == "drive-table" { drive::run_table(&cmd, &sizes) } else { drive::run_drive(&cmd, &baseline, command == "drive-update") } {
            Ok((all, passed, failed)) => (serde_json::to_string_pretty(&all), passed, failed),
            Err(e) => {
                eprintln!("drive: {e}");
                finish(1);
            }
        },
        _ => usage(&format!("unknown command {command}")),
    };
    // With --json the full summary goes to the file and the screen keeps
    // one line per workflow or part plus the total; without it, as before.
    let summary = summary.unwrap_or_default();
    if json.is_empty() {
        println!("{summary}");
    } else if let Err(e) = std::fs::write(&json, summary) {
        eprintln!("{json}: {e}");
    }
    println!("{passed} passed, {failed} failed in {:.1} s", start.elapsed().as_secs_f64());
    before.say();
    for l in late {
        println!("{l}");
    }
    if load > BUSY {
        println!("The machine was busy when this began, with {load:.1} programs for each processor: its times are not comparable.");
    }
    finish(if failed > 0 { 1 } else { 0 });
}

/// With more programs than this for each processor at the start, a slow or
/// failed run says so, or it would be read as the change's doing.
const BUSY: f64 = 2.0;

/// Whether `name` is in the comma separated list `only`, where `q*` is every
/// name that starts with q, or the list is empty.
fn chosen(only: &str, name: &str) -> bool {
    only.is_empty() || only.split(',').any(|o| o.strip_suffix('*').map_or(o == name, |start| name.starts_with(start.trim_end_matches('*'))))
}

#[derive(Default, Serialize)]
struct RunSummary {
    passed: usize,
    failed: usize,
    total_ms: f64,
    results: Vec<serde_json::Value>,
}

/// Run the workflows, `jobs` at a time, each in a runner of its own. A process
/// and not a thread, because a workflow owns more than its daemon: d19 kills
/// "the client whose parent is the runner", the tmux to compare with is one
/// per run, and a pty or socket opened by one thread leaks into what another
/// starts at that moment, which then keeps it open.
///
/// The longest go first, by the summary that the last run left in `last`, so that the end of
/// a run is not one long workflow and idle processors. One that is not in there may be long.
fn run_workflows(cmd: &str, dirs: &[String], only: &str, jobs: usize, repeat: usize, last: &str, before: &Before) -> RunSummary {
    let mut names = Vec::new();
    for dir in dirs {
        let wfs = load_workflows(dir).unwrap_or_else(|e| usage(&e));
        names.extend(wfs.into_iter().filter(|wf| chosen(only, &wf.name)).map(|wf| (dir, wf.name)));
    }
    if names.is_empty() {
        usage(&format!("no workflow is called {only}"));
    }
    let keys = before.keys(&names);
    let done = before.read();
    let same = |dir: &str, name: &str| keys.get(&format!("{dir}/{name}")).is_some_and(|k| done.contains(k));
    let known = names.len();
    names.retain(|(dir, name)| before.all || !same(dir, name));
    before.skipped.store(known - names.len(), Ordering::SeqCst);
    let last: serde_json::Value = std::fs::read(last).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let took = |name: &str| last["results"].as_array().into_iter().flatten().find(|r| r["name"] == name).and_then(|r| r["ms"].as_f64()).unwrap_or(f64::MAX);
    names.sort_by(|a, b| took(&b.1).total_cmp(&took(&a.1)));
    fake_bin(&fake_path()); // before anything runs from it
    let start = Instant::now();
    let queue = Mutex::new(names.iter().cycle().take(names.len() * repeat.max(1)));
    let results = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| {
                loop {
                    let Some((dir, name)) = queue.lock().unwrap().next() else { return };
                    let res = start_one(cmd, dir, name);
                    results.lock().unwrap().push(res);
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    before.write(&names, &keys, done, &results);
    // Of what was not run only how long it took, for the order of the next run.
    let old = last["results"].as_array().into_iter().flatten().filter(|r| !results.iter().any(|n| n["name"] == r["name"]));
    let old: Vec<_> = old.map(|r| serde_json::json!({"name": r["name"], "ms": r["ms"], "ran": false})).collect();
    results.sort_by_key(|r| r["name"].to_string());
    let passed = results.iter().filter(|r| r["ok"] == true).count();
    let failed = results.len() - passed;
    results.extend(old);
    RunSummary { passed, failed, total_ms: ms_since(start), results }
}

/// What passed before and need not run again.
#[derive(Default)]
struct Before {
    file: String,
    inputs: Vec<String>,
    all: bool,
    skipped: AtomicUsize,
}

impl Before {
    /// For each workflow the sum of its own content and of everything it runs with. Empty
    /// when there is no --passed, or when one of the files cannot be read: then all run.
    fn keys(&self, names: &[(&String, String)]) -> BTreeMap<String, String> {
        if self.file.is_empty() {
            return BTreeMap::new();
        }
        let files: Vec<String> = names.iter().map(|(dir, name)| format!("{dir}/{name}.wf")).collect();
        let sums = |files: &[String]| -> Vec<String> {
            let o = Command::new("/usr/bin/shasum").args(["-a", "256"]).args(files).output();
            let o = o.ok().filter(|o| o.status.success()).map(|o| ph_tools::lossy(&o.stdout)).unwrap_or_default();
            o.lines().filter_map(|l| l.split(' ').next()).map(String::from).collect()
        };
        let (with, own) = (sums(&self.inputs), sums(&files));
        if with.len() != self.inputs.len() || own.len() != files.len() {
            return BTreeMap::new();
        }
        let system = Command::new("/usr/sbin/sysctl").args(["-n", "kern.osversion"]).output().map(|o| ph_tools::lossy(&o.stdout)).unwrap_or_default();
        let with = format!("{} {}", with.join(" "), system.trim());
        files.iter().zip(own).map(|(f, own)| (f.trim_end_matches(".wf").into(), format!("{own} {with}"))).collect()
    }

    /// The keys that are in the file, one a line.
    fn read(&self) -> BTreeSet<String> {
        std::fs::read_to_string(&self.file).unwrap_or_default().lines().map(String::from).collect()
    }

    /// Keep those that passed and forget those that failed. Nothing is kept of a run during
    /// which a file changed (a build beside it): nobody knows then what was tested.
    fn write(&self, names: &[(&String, String)], keys: &BTreeMap<String, String>, mut done: BTreeSet<String>, results: &[serde_json::Value]) {
        if self.file.is_empty() || self.keys(names) != names.iter().filter_map(|(d, n)| keys.get_key_value(&format!("{d}/{n}"))).map(|(k, v)| (k.clone(), v.clone())).collect() {
            return;
        }
        // Those of another build go, or the file grows with every one.
        let with = |k: &String| k.split_once(' ').map(|k| k.1.to_string());
        let now = keys.values().next().and_then(with);
        done.retain(|k| with(k) == now);
        for (dir, name) in names {
            let Some(key) = keys.get(&format!("{dir}/{name}")) else { continue };
            let mut own = results.iter().filter(|r| r["name"] == *name).peekable();
            if own.peek().is_some() && own.all(|r| r["ok"] == true) { done.insert(key.clone()) } else { done.remove(key) };
        }
        if let Err(e) = std::fs::write(&self.file, done.into_iter().collect::<Vec<_>>().join("\n")) {
            eprintln!("{}: {e}", self.file);
        }
    }

    fn say(&self) {
        let n = self.skipped.load(Ordering::SeqCst);
        if n > 0 {
            println!("{n} not run: they passed before with this very ph, these tools and this text. make test-all runs them all, as before a merge.");
        }
    }
}

/// One workflow in a process of its own, which prints its line itself.
fn start_one(cmd: &str, dir: &str, name: &str) -> serde_json::Value {
    let tmp = make_temp("result-");
    let json = format!("{tmp}/result.json");
    let mut one = Command::new(std::env::current_exe().unwrap_or_default());
    one.args(["one", "--daemon-cmd", cmd, "--workflows", dir, "--only", name, "--json", &json]);
    // By name, those that ask macOS itself what runs, by ps: of a fork it says the program that forked (tools/fast).
    if ["f1g-program-does-not-end"].contains(&name) {
        one.env("FAST_REAL", "1");
    }
    if let Ok(dir) = std::env::var("FAST_TRACE") {
        // All that this workflow starts counts into one file, also what is killed (tools/fast/choose.py).
        one.env("LLVM_PROFILE_FILE", format!("{dir}/{name}-%m%c.profraw"));
    }
    let starting = STARTING.lock();
    let child = daemon::by_fork(&mut one).spawn().map(Proc::watch);
    drop(starting);
    let how = child.map_or_else(|e| e.to_string(), |p| {
        p.wait(Duration::MAX);
        p.how()
    });
    let res = std::fs::read(&json).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| {
        println!("FAIL {name:<34} its runner ended without a result: {how}");
        serde_json::json!({"name": name, "ok": false, "message": format!("its runner ended without a result: {how}")})
    });
    let _ = std::fs::remove_dir_all(tmp);
    res
}

fn one_workflow(cmd: &str, dir: &str, name: &str, json: &str) -> i32 {
    let wf = load_workflow(dir, name).unwrap_or_else(|e| usage(&e));
    let res = run_one(cmd, &Arc::new(wf));
    if res.ok {
        println!("PASS {name:<34} steps={:<3} ms={:.0}", res.steps, res.ms);
    } else {
        println!("FAIL {name:<34} line {}: {} -- {}", res.line.unwrap_or(0), res.step, brief(&res.msg));
        if let Some(f) = res.failure.as_ref().filter(|_| !env_or("PH_VERBOSE", "").is_empty()) {
            println!("{f}");
        }
    }
    if let Err(e) = std::fs::write(json, serde_json::to_string(&res).unwrap_or_default()) {
        eprintln!("{json}: {e}");
    }
    i32::from(!res.ok)
}

/// What was wrong, cut short, and whole the screens that are on the lines after it.
fn brief(s: &str) -> String {
    let (what, screens) = s.split_at(s.find('\n').unwrap_or(s.len()));
    if what.chars().count() > 240 { what.chars().take(240).collect::<String>() + "..." + screens } else { s.into() }
}

fn run_one(cmd: &str, wf: &Arc<Workflow>) -> Outcome {
    let dir = make_temp(&format!("{}-", wf.name));
    let d = Arc::new(Daemon::new(cmd, new_sock(), &dir, &fake_path(), Duration::from_secs(5)));
    if let Err(e) = wf::timed("start", || d.start(false)) {
        return Outcome { name: wf.name.clone(), msg: format!("daemon did not start: {e}"), ..Default::default() };
    }
    let (done, result) = channel();
    let (wf2, d2) = (wf.clone(), d.clone());
    std::thread::spawn(move || {
        let _ = done.send(wf::run(&wf2, &d2));
    });
    let mut res = result.recv_timeout(Duration::from_secs(120)).unwrap_or_else(|_| Outcome {
        name: wf.name.clone(),
        msg: "workflow hung: no result in 120 s".into(),
        ms: 30000.0,
        ..Default::default()
    });
    wf::timed("close", || d.close());
    (res.cpu_ms, res.costs) = (wf::cpu_ms(), wf::costs());
    if res.ok {
        let _ = std::fs::remove_dir_all(&dir);
    }
    res
}

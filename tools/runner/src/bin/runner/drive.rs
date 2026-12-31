// The bench of driving ph from a program: what an agent does to a whole window, such as
// opening 15 sessions with their names and in their order. Each job is done in three ways:
//
//   commands    one ph command after another, as few and as good as today's commands allow
//   at once     the same commands, started together wherever their order does not matter
//   one caller  the same requests from one program that is already running. That is what a
//               form of the commands which takes all of it in one call would cost.
//
// How many programs and how many requests a job takes is the same on every machine at every
// load, so those are held to exactly. Requests are counted by a socket between the commands
// and the daemon, in a round whose times are not used.
//
// How long starting `ph version` takes in the same minutes says how busy the machine is, and the
// limits on time grow with it. A window is attached, as the owner's is.
use crate::daemon::{Daemon, Proc, fake_bin, new_sock, run_dir, sleep_ms};
use crate::term::{answer, ready, spawn_in_pty};
use crate::{fake_path, make_temp};
use ph_tools::{b64_encode, mkdir_all, write_file};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// How long an agent of this bench takes from its start until it can be typed to.
const STARTS: u64 = 300;
/// For the trial that only counts: agents start at once.
static AT_ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Rounds that are timed, for each way.
const ROUNDS: usize = 7;

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Commands,
    AtOnce,
    OneCaller,
}

const WAYS: [(Way, &str); 3] = [(Way::Commands, "commands"), (Way::AtOnce, "at once"), (Way::OneCaller, "one caller")];

/// What one job took: its time, the programs it started and the requests it made.
#[derive(Default)]
struct Took {
    ms: Vec<f64>,
    programs: usize,
    requests: usize,
}

type All = BTreeMap<String, Took>;

struct Scene {
    d: Daemon,
    /// Where the commands find the daemon: at its socket, or at the one that counts.
    sock: String,
    way: Way,
    programs: AtomicUsize,
    requests: Arc<AtomicUsize>,
    window: Arc<Proc>,
}

impl Drop for Scene {
    fn drop(&mut self) {
        self.window.end();
        self.d.close();
        let _ = std::fs::remove_dir_all(&self.d.dir);
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// One request, as docs/protocol.md has it.
fn ask(sock: &str, req: &Value) -> Result<String, String> {
    let e = |e: std::io::Error| e.to_string();
    let mut s = UnixStream::connect(sock).map_err(e)?;
    s.set_read_timeout(Some(Duration::from_secs(60))).map_err(e)?;
    let b = req.to_string();
    s.write_all(&[b"J", &(b.len() as u32).to_be_bytes()[..], b.as_bytes()].concat()).map_err(e)?;
    let mut got = Vec::new();
    s.read_to_end(&mut got).map_err(e)?;
    let v: Value = serde_json::from_slice(got.get(5..).unwrap_or_default()).map_err(|e| e.to_string())?;
    if v["ok"] == true { Ok(v["text"].as_str().unwrap_or("").into()) } else { Err(format!("{req}: {}", v["err"])) }
}

/// A socket that passes everything on to the daemon and counts the connections: a request is one.
fn counting(to: &str, n: Arc<AtomicUsize>) -> Result<String, String> {
    let (at, to) = (format!("{}/count{}.sock", run_dir(), crate::daemon::SOCK_N.fetch_add(1, Ordering::SeqCst)), to.to_string());
    let l = UnixListener::bind(&at).map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        for mut c in l.incoming().map_while(Result::ok) {
            n.fetch_add(1, Ordering::SeqCst);
            let to = to.clone();
            // One frame there and all of the answer back. No copy of a socket is made, so that dropping
            // it ends it.
            std::thread::spawn(move || -> std::io::Result<()> {
                let mut s = UnixStream::connect(to)?;
                let mut head = [0u8; 5];
                c.read_exact(&mut head)?;
                let mut b = vec![0; u32::from_be_bytes([head[1], head[2], head[3], head[4]]) as usize];
                c.read_exact(&mut b)?;
                s.write_all(&[&head[..], &b].concat())?;
                b.clear();
                s.read_to_end(&mut b)?;
                c.write_all(&b)
            });
        }
    });
    Ok(at)
}

impl Scene {
    fn new(cmd: &str, way: Way, count: bool) -> Result<Scene, String> {
        let (dir, fake) = (make_temp("drive-"), fake_path());
        // An agent that takes a moment, as the real ones do, and is then the fake one.
        let (bin, slow) = (fake_bin(&fake), format!("{dir}/slow"));
        mkdir_all(&slow, 0o700);
        let script = format!("#!/bin/sh\n{}exec '{bin}/claude' \"$@\"\n", if AT_ONCE.load(Ordering::SeqCst) { String::new() } else { format!("sleep 0.{STARTS}\n") });
        write_file(&format!("{slow}/claude"), script.as_bytes(), 0o755).map_err(|e| e.to_string())?;
        let path = format!("{slow}:{}", crate::daemon::env_or("PATH", ""));
        // The clock of the Mac and his own size of history, as in bench.rs.
        let d = Daemon::new(&format!("env -u PH_NOW_FILE PH_SCROLLBACK_BYTES=50331648 PATH={path} {cmd}"), new_sock(), &dir, &fake, Duration::from_secs(5));
        d.start(false)?;
        ask(&d.sock, &json!({"op": "newtab", "name": "home"}))?;
        let (mut pty, window) = spawn_in_pty(d.ph_command("", &[]), 160, 50)?;
        let w = window.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 64 << 10];
            while w.alive() {
                ready(&pty, libc::POLLIN, 200);
                if let Ok(n) = pty.read(&mut buf) {
                    answer(&pty, &buf[..n]);
                }
            }
        });
        let requests = Arc::new(AtomicUsize::new(0));
        let sock = if count { counting(&d.sock, requests.clone())? } else { d.sock.clone() };
        let s = Scene { d, sock, way, programs: AtomicUsize::new(0), requests, window };
        let end = Instant::now() + Duration::from_secs(5);
        while s.state()?["clients"] != 1 && Instant::now() < end {
            sleep_ms(2);
        }
        sleep_ms(100);
        Ok(s)
    }

    /// What the bench itself looks at, which is not counted.
    fn state(&self) -> Result<Value, String> {
        serde_json::from_str(&ask(&self.d.sock, &json!({"op": "state"}))?).map_err(|e| e.to_string())
    }

    /// The commands, each as a program of its own, typed in the pane `home`: one after the
    /// other, or together. What each printed.
    fn ph(&self, all: &[Vec<String>], together: bool) -> Result<Vec<String>, String> {
        let start = |a: &Vec<String>| {
            self.programs.fetch_add(1, Ordering::SeqCst);
            let mut c = self.d.ph_command("", a);
            c.env("PH_SOCK", &self.sock).env_remove("PH_PANE").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
            c.spawn().map_err(|e| e.to_string())
        };
        let end = |a: &Vec<String>, c: std::process::Child| {
            let o = c.wait_with_output().map_err(|e| e.to_string())?;
            let text = |b: &[u8]| String::from_utf8_lossy(b).trim_end().to_string();
            if o.status.success() { Ok(text(&o.stdout)) } else { Err(format!("ph {}: {}", a.join(" "), text(&o.stderr))) }
        };
        if together && self.way == Way::AtOnce {
            let running = all.iter().map(|a| Ok((a, start(a)?))).collect::<Result<Vec<_>, String>>()?;
            return running.into_iter().map(|(a, c)| end(a, c)).collect();
        }
        all.iter().map(|a| end(a, start(a)?)).collect()
    }

    /// The same from one caller: a request each.
    fn all(&self, all: &[Value]) -> Result<Vec<String>, String> {
        all.iter().map(|r| ask(&self.sock, r)).collect()
    }

    fn time(&self, out: &mut All, job: &str, f: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let (p, r) = (self.programs.load(Ordering::SeqCst), self.requests.load(Ordering::SeqCst));
        let t = Instant::now();
        f().map_err(|e| format!("{job}: {e}"))?;
        let took = ms(t);
        let of = out.entry(job.into()).or_default();
        if self.sock == self.d.sock {
            of.ms.push(took);
        } else {
            of.programs = self.programs.load(Ordering::SeqCst) - p;
            of.requests = self.requests.load(Ordering::SeqCst) - r;
        }
        Ok(())
    }
}

fn words(s: &str) -> Vec<String> {
    s.split(' ').map(String::from).collect()
}

/// `move-tab` for each tab that is not in its place, first to last: `now` in the order of `want`.
fn moves(now: &mut Vec<String>, want: &[String]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (i, w) in want.iter().enumerate() {
        let Some(at) = now.iter().position(|n| n == w).filter(|at| *at != i) else { continue };
        let it = now.remove(at);
        now.insert(i, it);
        out.push((at + 1, i + 1));
    }
    out
}

/// The panes of the tabs, first tab first. Each has one.
fn order(state: &Value) -> Vec<String> {
    state["tabs"].as_array().into_iter().flatten().filter_map(|t| t["panes"][0]["name"].as_str()).map(String::from).collect()
}

impl Scene {
    fn commands(&self) -> bool {
        self.way != Way::OneCaller
    }

    fn open(&self, names: &[String]) -> Result<(), String> {
        let dir = |n: &str| format!("{}/work/{n}", self.d.dir);
        if self.commands() {
            let new: Vec<_> = names.iter().map(|n| words(&format!("new -n {n} -c {} claude --session-id id-{n}", dir(n)))).collect();
            self.ph(&new, true).map(drop)
        } else {
            let new: Vec<_> = names.iter().map(|n| json!({"op": "newtab", "no_focus": true, "name": n, "cwd": dir(n), "argv": ["claude", "--session-id", format!("id-{n}")]})).collect();
            self.all(&new).map(drop)
        }
    }

    fn ready(&self, names: &[String], state: &str) -> Result<(), String> {
        if self.commands() {
            self.ph(&[words(&format!("wait {} --all --state {state} --timeout 60", names.join(" ")))], false).map(drop)
        } else {
            ask(&self.sock, &json!({"op": "wait", "panes": names, "all": true, "state": state, "timeout_ms": 60000})).map(drop)
        }
    }

    /// Every tab gets a name, and its place in the order of `want`.
    fn arrange(&self, want: &[String]) -> Result<(), String> {
        let mut now: Vec<String> = if self.commands() {
            let ls: Value = serde_json::from_str(&self.ph(&[words("ls --json")], false)?[0]).map_err(|e| e.to_string())?;
            ls.as_array().into_iter().flatten().filter_map(|p| p["pane"].as_str()).map(String::from).collect()
        } else {
            order(&serde_json::from_str(&ask(&self.sock, &json!({"op": "state"}))?).map_err(|e| e.to_string())?)
        };
        let names: Vec<(usize, String)> = now.iter().enumerate().skip(1).map(|(i, n)| (i + 1, format!("tab-{n}"))).collect();
        let want: Vec<String> = [&["home".to_string()], want].concat();
        let moves = moves(&mut now, &want);
        if self.commands() {
            self.ph(&names.iter().map(|(i, n)| words(&format!("rename-tab {i} {n}"))).collect::<Vec<_>>(), true)?;
            self.ph(&moves.iter().map(|(a, b)| words(&format!("move-tab {a} {b}"))).collect::<Vec<_>>(), false)?;
        } else {
            self.all(&names.iter().map(|(i, n)| json!({"op": "rename-tab", "tab": i, "name": n})).collect::<Vec<_>>())?;
            self.all(&moves.iter().map(|(a, b)| json!({"op": "move-tab", "tab": a, "to": b})).collect::<Vec<_>>())?;
        }
        Ok(())
    }

    /// The window is what was asked for.
    fn is(&self, want: &[String]) -> Result<(), String> {
        let s = self.state()?;
        let tabs: Vec<_> = s["tabs"].as_array().into_iter().flatten().skip(1).filter_map(|t| t["name"].as_str()).map(String::from).collect();
        let named: Vec<_> = want.iter().map(|n| format!("tab-{n}")).collect();
        if order(&s)[1..] == *want && tabs == named { Ok(()) } else { Err(format!("wanted {named:?}, there is {tabs:?}")) }
    }

    fn send(&self, names: &[String], line: &str) -> Result<(), String> {
        if self.commands() {
            let send = |n: &String| ["send", n, line, "--enter"].map(String::from).to_vec();
            self.ph(&names.iter().map(send).collect::<Vec<_>>(), true).map(drop)
        } else {
            self.all(&names.iter().map(|n| json!({"op": "send", "pane": n, "data": b64_encode(format!("{line}\r").as_bytes())})).collect::<Vec<_>>()).map(drop)
        }
    }

    fn read(&self, names: &[String]) -> Result<Vec<String>, String> {
        if self.commands() {
            self.ph(&names.iter().map(|n| words(&format!("read {n}"))).collect::<Vec<_>>(), true)
        } else {
            self.all(&names.iter().map(|n| json!({"op": "read", "pane": n})).collect::<Vec<_>>())
        }
    }

    /// Wait, uncounted and untimed, until all of the screens have it.
    fn shows(&self, names: &[String], what: &str) -> Result<(), String> {
        for n in names {
            ask(&self.d.sock, &json!({"op": "wait", "panes": [n], "text": what, "timeout_ms": 20000}))?;
        }
        Ok(())
    }
}

/// Jobs a to e, one after the other on the same panes.
fn jobs(cmd: &str, way: Way, n: usize, count: bool, out: &mut All) -> Result<(), String> {
    let s = Scene::new(cmd, way, count)?;
    let names: Vec<String> = (1..=n).map(|i| format!("w{i}")).collect();
    for n in &names {
        mkdir_all(&format!("{}/work/{n}", s.d.dir), 0o700);
    }
    s.time(out, "open", || {
        s.open(&names)?;
        s.ready(&names, "idle")
    })?;
    // The order is turned round: the most moves there can be.
    let want: Vec<String> = names.iter().rev().cloned().collect();
    if way == Way::AtOnce {
        // Panes that were opened together stand in any order; the same work as for the others.
        let mut now = order(&s.state()?);
        for (a, b) in moves(&mut now, &[&["home".to_string()], &names[..]].concat()) {
            ask(&s.d.sock, &json!({"op": "move-tab", "tab": a, "to": b}))?;
        }
    }
    s.time(out, "arrange", || s.arrange(&want))?;
    s.is(&want)?;
    s.time(out, "send", || s.send(&names, "hello there"))?;
    s.shows(&names, "said: hello there")?;
    let mut screens = Vec::new();
    s.time(out, "read", || s.read(&names).map(|r| screens = r))?;
    if let Some(bad) = screens.iter().find(|r| !r.contains("said: hello there")) {
        return Err(format!("read: {bad:?}"));
    }
    s.time(out, "tell", || match way {
        Way::Commands => s.ph(&[[&["tell".to_string()], &names[..], &["go on".to_string()]].concat()], false).map(drop),
        Way::AtOnce => s.ph(&names.iter().map(|n| ["tell", n, "go on"].map(String::from).to_vec()).collect::<Vec<_>>(), true).map(drop),
        // As one program can: each on a connection of its own, all of them open.
        Way::OneCaller => std::thread::scope(|t| {
            let all: Vec<_> = names.iter().map(|n| (&s, n)).map(|(s, n)| t.spawn(move || ask(&s.sock, &json!({"op": "tell", "pane": n, "text": "go on"})))).collect();
            all.into_iter().try_for_each(|h| h.join().unwrap_or_else(|_| Err("a thread ended".into())).map(drop))
        }),
    })?;
    // All of them end their turn half a second after the wait began. What is measured is from the
    // last of them until the caller knows.
    let last = std::sync::Mutex::new(Instant::now());
    let mut told = Duration::ZERO;
    let mut only = All::new();
    s.time(&mut only, "wait", || {
        std::thread::scope(|t| {
            let ends = t.spawn(|| {
                sleep_ms(if AT_ONCE.load(Ordering::SeqCst) { 50 } else { 500 });
                for n in &names {
                    ask(&s.d.sock, &json!({"op": "send", "pane": n, "data": b64_encode(b"finish\r")}))?;
                }
                *last.lock().unwrap() = Instant::now();
                Ok::<_, String>(())
            });
            s.ready(&names, "done")?;
            ends.join().unwrap_or_else(|_| Err("a thread ended".into()))?;
            told = last.lock().unwrap().elapsed();
            Ok(())
        })
    })?;
    let (of, one) = (out.entry("wait".into()).or_default(), only.remove("wait").unwrap_or_default());
    if count {
        (of.programs, of.requests) = (one.programs, one.requests);
    } else {
        of.ms.push(told.as_secs_f64() * 1000.0);
    }
    Ok(())
}

/// How the sessions are brought back.
#[derive(PartialEq)]
enum Back {
    /// With today's commands at their best.
    Best,
    /// As it was done on 26 December, without its sleeps.
    AsItWas,
    /// With one document for `ph apply`, and one wait.
    Apply,
}

/// Job f: N stopped sessions come back, each in a tab of its own with a name, in their order.
fn recovery(cmd: &str, way: Way, n: usize, count: bool, how: Back, out: &mut All) -> Result<(), String> {
    let s = Scene::new(cmd, way, count)?;
    let names: Vec<String> = (1..=n).map(|i| format!("w{i}")).collect();
    let dir = |n: &str| format!("{}/work/{n}", s.d.dir);
    for n in &names {
        let mut c = std::process::Command::new(fake_path());
        c.args(["transcript", "claude", &format!("id-{n}"), &dir(n), "cli", "5m", "what was asked before"]).env("STORE", format!("{}/claude", s.d.dir)).current_dir(&s.d.dir);
        if !c.status().is_ok_and(|s| s.success()) {
            return Err("no transcript".into());
        }
    }
    if how == Back::Apply {
        let tabs: Vec<_> = names.iter().map(|n| json!({"name": format!("tab-{n}"), "panes": [{"name": n, "folder": dir(n), "session": format!("id-{n}")}]})).collect();
        let doc = format!("{}/doc.json", s.d.dir);
        write_file(&doc, json!({"tabs": tabs}).to_string().as_bytes(), 0o600).map_err(|e| e.to_string())?;
        return s.time(out, "recovery with ph apply", || {
            s.ph(&[words(&format!("apply {doc}"))], false)?;
            s.ready(&names, "idle")
        }).and_then(|()| s.is(&names));
    }
    if how == Back::AsItWas {
        // A shell, the command typed into it, then the
        // tabs. They had been opened in another order, so nearly all had to be moved.
        let mixed: Vec<String> = names.iter().rev().cloned().collect();
        return s.time(out, "recovery as it was done", || {
            for n in &mixed {
                s.ph(&[words(&format!("new -n {n} -c {}", dir(n)))], false)?;
                s.ph(&[["send", n, &format!("claude --resume id-{n}"), "--enter"].map(String::from).to_vec()], false)?;
            }
            s.ready(&names, "idle")?;
            s.arrange(&names)
        }).and_then(|()| s.is(&names));
    }
    s.time(out, "recovery", || {
        let argv = |n: &str| ["claude".to_string(), "--resume".into(), format!("id-{n}")];
        if s.commands() {
            let new: Vec<_> = names.iter().map(|n| [words(&format!("new -n {n} -c {}", dir(n))), argv(n).to_vec()].concat()).collect();
            s.ph(&new, true)?;
        } else {
            s.all(&names.iter().map(|n| json!({"op": "newtab", "no_focus": true, "name": n, "cwd": dir(n), "argv": argv(n)})).collect::<Vec<_>>())?;
        }
        s.arrange(&names)?;
        s.ready(&names, "idle")
    })?;
    s.is(&names)
}

/// What starting ph costs, and one round trip to a daemon with these panes.
fn start_of_ph(cmd: &str) -> Result<(Vec<f64>, Vec<f64>), String> {
    let s = Scene::new(cmd, Way::Commands, false)?;
    let (mut start, mut trip) = (Vec::new(), Vec::new());
    for _ in 0..40 {
        let t = Instant::now();
        s.ph(&[words("version")], false)?;
        start.push(ms(t));
        let t = Instant::now();
        ask(&s.sock, &json!({"op": "version"}))?;
        trip.push(ms(t));
    }
    Ok((start, trip))
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

/// What the owner expects of a job with 15 panes, in ms, with the agents' start in it. Proposed on
/// 26 December 2026, for him to decide.
const EXPECTED: [(&str, f64); 9] = [("open", 1000.0), ("arrange", 500.0), ("send", 250.0), ("read", 250.0), ("tell", 1000.0), ("wait", 50.0), ("recovery", 1000.0), ("recovery with ph apply", 1000.0), ("recovery as it was done", 2000.0)];

/// How much a job may grow since the baseline, beside the start of ph in the same minutes. Its fastest
/// round is judged, as in bench.rs, and SLACK ms are for the jobs that take next to nothing.
const GROWN: f64 = 1.6;
const SLACK: f64 = 40.0;

/// What is the agents' own time in a job, or the pause of `ph tell` before Enter, which no machine changes.
fn fixed(job: &str) -> f64 {
    if ["open", "tell"].contains(&job) || job.starts_with("recovery") { STARTS as f64 } else { 0.0 }
}

struct Run {
    ways: Vec<(&'static str, All)>,
    start: Vec<f64>,
    trip: Vec<f64>,
}

fn mid(v: &[f64]) -> f64 {
    v[v.len() / 2]
}

fn measure(cmd: &str, n: usize, ways: &[(Way, &'static str)]) -> Result<Run, String> {
    let mut out: Vec<(&str, All)> = ways.iter().map(|w| (w.1, All::new())).collect();
    let (mut start, mut trip) = start_of_ph(cmd)?;
    for round in 0..=ROUNDS {
        for ((way, called), (_, of)) in ways.iter().zip(&mut out) {
            jobs(cmd, *way, n, round == 0, of)
                .and_then(|()| recovery(cmd, *way, n, round == 0, Back::Best, of))
                .and_then(|()| if *way == Way::Commands { recovery(cmd, *way, n, round == 0, Back::AsItWas, of) } else { Ok(()) })
                .and_then(|()| if *way == Way::Commands { recovery(cmd, *way, n, round == 0, Back::Apply, of) } else { Ok(()) })
                .map_err(|e| format!("{called}, {n} panes: {e}"))?;
        }
    }
    let more = start_of_ph(cmd)?;
    start.extend(more.0);
    trip.extend(more.1);
    out.iter_mut().flat_map(|w| w.1.values_mut()).for_each(|t| t.ms = sorted(std::mem::take(&mut t.ms)));
    Ok(Run { ways: out, start: sorted(start), trip: sorted(trip) })
}

/// What a job misses, in words; nothing if all is well. `start` is that of ph, in the same run.
fn misses(job: &str, t: &Took, start: f64, old: &Value) -> Vec<String> {
    let (was, mut out) = (&old["jobs"][job], Vec::new());
    // On a machine that takes longer to start ph than it did for the baseline, so may the jobs.
    let busy = old["start"].as_f64().map_or(1.0, |w| (start / w).max(1.0));
    let most = EXPECTED.iter().find(|e| e.0 == job).map_or(f64::MAX, |e| e.1);
    if t.ms[0] > most * busy {
        out.push(format!("expected at most {most} ms"));
    }
    if let Some(w) = was["ms"].as_f64() {
        let may = fixed(job) + (w - fixed(job)).max(0.0) * busy * GROWN + SLACK;
        if t.ms[0] > may {
            out.push(format!("was {w:.0} ms, so at most {may:.0}"));
        }
    }
    for (what, n) in [("programs", t.programs), ("requests", t.requests)] {
        if let Some(w) = was[what].as_u64().filter(|w| n as u64 > *w) {
            out.push(format!("{what}: {n}, and it was {w}"));
        }
    }
    out
}

/// No job here takes a minute. One that hangs is said, and the run ended.
fn watch() {
    std::thread::spawn(|| {
        sleep_ms(15 * 60 * 1000);
        eprintln!("drive: not done after 15 minutes, something hangs");
        crate::finish(1);
    });
}

/// `make bench-drive`: the jobs by commands with 15 panes, held to what is expected and to the
/// baseline, or written as the new one.
pub fn run_drive(cmd: &str, baseline: &str, update: bool) -> Result<(Value, usize, usize), String> {
    watch();
    let old: Value = std::fs::read(baseline).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    if old.is_null() && !update {
        return Err(format!("no baseline in {baseline}: run make bench-drive-update"));
    }
    let load = crate::bench::load();
    let old = if update { Value::Null } else { old };
    let once = || measure(cmd, 15, &WAYS[..1]).map(|mut r| (r.ways.remove(0).1, mid(&r.start)));
    let (mut all, mut start) = once()?;
    let mut again = BTreeMap::new();
    let slow: Vec<String> = all.iter().filter(|(job, t)| !misses(job, t, start, &old).is_empty()).map(|(job, _)| job.clone()).collect();
    if !slow.is_empty() && !update {
        // A real slowdown shows twice.
        println!("over the limit, measuring again: {}", slow.join("; "));
        let (second, s) = once()?;
        (again, start) = (second, start.max(s));
    }
    for job in slow.iter().filter(|_| !update) {
        all.extend(again.remove_entry(job));
    }
    println!("15 panes, ph starts in {start:.1} ms, load {load:.1} for each processor");
    println!("{:<26} {:>8} {:>8} {:>8} {:>8} {:>9} {:>9} {:>9}", "", "fastest", "median", "slowest", "was", "expected", "programs", "requests");
    let (mut jobs, mut failed) = (Map::new(), 0);
    for (job, t) in &all {
        let missed = misses(job, t, start, &old).join("; ");
        let most = EXPECTED.iter().find(|e| e.0 == job).map_or(0.0, |e| e.1);
        let was = old["jobs"][job]["ms"].as_f64().map_or("-".into(), |w| format!("{w:.0}"));
        println!("{job:<26} {:>8.0} {:>8.0} {:>8.0} {was:>8} {most:>9} {:>9} {:>9}{}", t.ms[0], mid(&t.ms), t.ms[t.ms.len() - 1], t.programs, t.requests, if missed.is_empty() { String::new() } else { format!("   MISSED: {missed}") });
        failed += usize::from(!missed.is_empty());
        jobs.insert(job.clone(), json!({"ms": t.ms[0], "median": mid(&t.ms), "slowest": t.ms[t.ms.len() - 1], "programs": t.programs, "requests": t.requests}));
    }
    let n = jobs.len();
    let new = json!({"start": start, "load for each processor": load, "jobs": jobs});
    if update {
        std::fs::write(baseline, serde_json::to_string_pretty(&new).unwrap_or_default() + "\n").map_err(|e| format!("{baseline}: {e}"))?;
        return Ok((new, n, 0));
    }
    Ok((new, n - failed, failed))
}

/// The table for the design record: all three ways, for each number of panes. It judges nothing.
pub fn run_table(cmd: &str, sizes: &[usize]) -> Result<(Value, usize, usize), String> {
    watch();
    let mut all = Map::new();
    println!("load {:.1} for each processor; an agent takes {STARTS} ms to start, which is in open and recovery", crate::bench::load());
    for &n in sizes {
        let r = measure(cmd, n, &WAYS)?;
        println!("\n{n} panes. Starting ph: {:.1} ms (fastest {:.1}); one request: {:.2} ms", mid(&r.start), r.start[0], mid(&r.trip));
        println!("{:<26} {:<11} {:>9} {:>17} {:>9} {:>9}", "", "", "median", "fastest-slowest", "programs", "requests");
        for (way, jobs) in r.ways {
            for (job, t) in jobs {
                let v = t.ms;
                println!("{job:<26} {way:<11} {:>6.0} ms {:>7.0} - {:>4.0} ms {:>9} {:>9}", mid(&v), v[0], v[v.len() - 1], t.programs, t.requests);
                all.insert(format!("{n} {job}, {way}"), json!({"ms": v, "start": mid(&r.start), "programs": t.programs, "requests": t.requests}));
            }
        }
    }
    let n = all.len();
    Ok((Value::Object(all), n, 0))
}

/// For the quick bench: only the round that counts programs and requests, its four parts side by side. With 3 panes:
/// how many requests a command makes shows with few as with many, and each program that starts slows the whole Mac.
pub fn counts(cmd: &str) -> Result<Map<String, Value>, String> {
    AT_ONCE.store(true, Ordering::SeqCst);
    let parts: Vec<Result<All, String>> = std::thread::scope(|s| {
        let of = |how: Option<Back>| s.spawn(move || {
            let mut out = All::new();
            match how {
                None => jobs(cmd, Way::Commands, 3, true, &mut out),
                Some(how) => recovery(cmd, Way::Commands, 3, true, how, &mut out),
            }
            .map(|()| out)
        });
        let all = [of(None), of(Some(Back::Best)), of(Some(Back::AsItWas)), of(Some(Back::Apply))];
        all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("a part ended".into()))).collect()
    });
    let all = parts.into_iter().collect::<Result<Vec<_>, _>>()?;
    Ok(all.into_iter().flatten().map(|(job, t)| (job, json!({"programs": t.programs, "requests": t.requests}))).collect())
}

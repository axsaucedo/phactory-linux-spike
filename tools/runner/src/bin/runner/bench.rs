// The speed bench: the things the owner feels, measured for ph and for tmux
// side by side on the same machine in the same run, and compared with what
// the owner expects (adrs/verification.md) and with the stored baseline.
//
// Each measure is judged by its ratio to tmux, because both slow down
// together on a busy machine. Samples alternate between the two for the same
// reason. Latencies are what a terminal sees: from writing a key to the pty
// until the bytes that show its effect come out of it.
//
// tmux runs on a private server with no config, given what ph has by
// default: the mouse on and a history of 50,000 lines.
use crate::daemon::{Daemon, Proc, new_sock, sleep_ms};
use crate::proto::{Req, op};
use crate::term::{answer, find, ready, spawn_in_pty, write_all};
use crate::tmuxref::{kill_server, tmux, tmux_command};
use crate::{fake_path, make_temp};
use ph_tools::write_file;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

const COLS: i64 = 160;
const ROWS: i64 = 50;
const FLOOD_LINES: usize = 200_000;
const FLOODS: usize = 6;

struct Measure {
    name: &'static str,
    unit: &'static str,
    /// What the owner expects: at most so many times tmux, and at most so
    /// much. A change that misses one is brought to him; the number is not
    /// loosened to fit it.
    ratio: Option<f64>,
    most: Option<f64>,
    /// And no regression: at most so many times the baseline's ratio to tmux.
    grown: Option<f64>,
}

const fn expect(name: &'static str, unit: &'static str, ratio: Option<f64>, most: Option<f64>, grown: Option<f64>) -> Measure {
    Measure { name, unit, ratio, most, grown }
}

const MEASURES: &[Measure] = &[
    expect("attach", "ms", Some(1.0), None, Some(1.5)),
    expect("open a pane", "ms", Some(1.5), None, Some(1.5)),
    expect("echo, 1 pane", "ms", Some(2.0), Some(0.5), Some(1.5)),
    expect("echo, 22 panes", "ms", Some(2.0), Some(0.5), Some(1.5)),
    // No worse than with 1 pane. The two are measured half a minute apart, in
    // which the machine may have got busier, so what tmux lost is allowed.
    expect("echo, 22 panes over 1", "x", Some(1.0), None, None),
    expect("switch tab", "ms", Some(1.0), None, Some(1.5)),
    expect("switch focus", "ms", Some(1.0), None, Some(1.5)),
    expect("wheel through history", "ms", Some(1.0), None, Some(1.5)),
    expect("print 200,000 lines, attached", "ms", Some(1.0), None, Some(1.5)),
    expect("print 200,000 lines, no client", "ms", Some(1.0), None, Some(1.5)),
    expect("memory, 1 pane", "MB", None, None, Some(1.3)),
    expect("memory, 22 panes", "MB", None, None, Some(1.3)),
    expect("memory, each extra pane", "MB", None, Some(0.25), None),
    expect("idle CPU, 1 pane", "%", None, Some(1.0), None),
    expect("idle CPU, 22 panes", "%", None, Some(1.0), None),
];

/// ph or tmux, driven the same way.
struct Mux<'a> {
    ph: Option<&'a Daemon>, // None is tmux
    client: Option<Client>,
    prefix: &'static str,
}

impl Mux<'_> {
    fn command(&self, args: &[&str]) -> Command {
        match self.ph {
            Some(d) => d.ph_command("", &args.iter().map(|a| a.to_string()).collect::<Vec<_>>()),
            None => tmux_command(args),
        }
    }

    fn attach(&mut self) -> Result<(), String> {
        let mut cmd = self.command(if self.ph.is_some() { &[] } else { &["attach"] });
        cmd.env("TERM", "xterm-256color").env("LANG", "en_US.UTF-8");
        let (pty, proc) = spawn_in_pty(cmd, COLS, ROWS)?;
        self.client = Some(Client { pty, proc, got: Vec::new(), drawn: 0, patience: 10 });
        Ok(())
    }

    fn client(&mut self) -> &mut Client {
        self.client.as_mut().expect("a client is attached")
    }

    /// Run the command an agent would use to open a tab.
    fn open(&self, argv: &[&str]) -> Result<(), String> {
        let new: &[&str] = if self.ph.is_some() { &["new"] } else { &["new-window"] };
        let o = self.command(&[new, argv].concat()).output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(()) } else { Err(format!("cannot open a pane: {}", String::from_utf8_lossy(&o.stderr))) }
    }

    /// Split the pane in front.
    fn split(&self, dir: &str, argv: &[&str]) -> Result<(), String> {
        match self.ph {
            Some(d) => {
                let argv = argv.iter().map(|a| a.to_string()).collect();
                let rep = d.request(&Req { data: dir.into(), argv, ..op("split") });
                if rep.ok { Ok(()) } else { Err(rep.err) }
            }
            None => tmux(&[&["split-window", if dir == "v" { "-v" } else { "-h" }], argv].concat()).map(drop),
        }
    }

    /// Type into the pane in front with no client attached.
    fn send(&self, line: &str) -> Result<(), String> {
        match self.ph {
            Some(d) => {
                let rep = d.request(&Req { data: format!("{line}\r").into(), ..op("send") });
                if rep.ok { Ok(()) } else { Err(rep.err) }
            }
            None => tmux(&["send-keys", line, "Enter"]).map(drop),
        }
    }

    fn pid(&self) -> Result<i32, String> {
        match self.ph {
            Some(d) => Ok(d.pid()),
            None => tmux(&["display-message", "-p", "#{pid}"])?.trim().parse().map_err(|_| "tmux gives no pid".into()),
        }
    }
}

/// An attached client in a pty that this thread reads itself, so nothing
/// stands between the bytes arriving and the clock.
struct Client {
    pty: File,
    proc: Arc<Proc>,
    got: Vec<u8>, // since the last settle
    drawn: usize, // all bytes that ever came
    patience: u64, // seconds until something that does not come is an error
}

impl Drop for Client {
    fn drop(&mut self) {
        self.proc.end();
    }
}

impl Client {
    /// Read once, waiting up to `ms`. Whether anything came.
    fn read(&mut self, ms: i32) -> bool {
        let mut buf = [0u8; 64 << 10];
        ready(&self.pty, libc::POLLIN, ms);
        let Ok(n) = self.pty.read(&mut buf) else { return false };
        answer(&self.pty, &buf[..n]);
        self.got.extend_from_slice(&buf[..n]);
        self.drawn += n;
        n > 0
    }

    /// Let the screen come to rest and forget what was drawn.
    fn settle(&mut self) {
        let mut last = Instant::now();
        while last.elapsed() < Duration::from_millis(15) {
            if self.read(5) {
                last = Instant::now();
            }
        }
        self.got.clear();
    }

    /// Wait until the client has drawn `what`, or anything if it is empty.
    fn wait(&mut self, what: &str) -> Result<(), String> {
        let start = Instant::now();
        let mut from = 0;
        while start.elapsed() < Duration::from_secs(self.patience) {
            if !self.got.is_empty() && (what.is_empty() || find(&self.got[from..], what).is_some()) {
                return Ok(());
            }
            from = self.got.len().saturating_sub(what.len());
            self.read(20);
        }
        Err(format!("waited {} s for {what:?} on the screen, and {} bytes came: {:?}", self.patience, self.got.len(), String::from_utf8_lossy(&self.got[self.got.len().saturating_sub(400)..])))
    }

    fn write(&self, keys: &str) -> Result<(), String> {
        write_all(&self.pty, keys.as_bytes())
    }

    /// Milliseconds from sending keys until `what` is drawn.
    fn time(&mut self, keys: &str, what: &str) -> Result<f64, String> {
        self.settle();
        let t = Instant::now();
        self.write(keys)?;
        self.wait(what)?;
        Ok(ms(t))
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// Take `n` samples from each, turn by turn.
fn samples(n: usize, m: &mut [Mux; 2], mut f: impl FnMut(usize, &mut Mux) -> Result<f64, String>) -> Result<[Vec<f64>; 2], String> {
    let mut out = [Vec::new(), Vec::new()];
    for i in 0..n {
        for (mux, out) in m.iter_mut().zip(&mut out) {
            out.push(f(i, mux).map_err(|e| format!("{}: {e}", if mux.ph.is_some() { "ph" } else { "tmux" }))?);
        }
    }
    for v in &mut out {
        v.sort_by(f64::total_cmp);
    }
    Ok(out)
}

fn at(v: &[f64], part: f64) -> f64 {
    v[((v.len() - 1) as f64 * part).round() as usize]
}

/// What was measured for ph and tmux: the number that is judged, and for
/// times also the median and the 95th percentile.
#[derive(Default)]
struct Measured {
    judged: [f64; 2],
    usual: Option<([f64; 2], [f64; 2])>,
}

type Results = BTreeMap<&'static str, Measured>;

/// The fast tenth is judged: on a busy machine it is what stays put, because
/// some samples always get the processor at once. What makes only some keys
/// slow does not show in it, so the median is held against the baseline too.
fn times(v: &[Vec<f64>; 2]) -> Measured {
    let both = |part| [at(&v[0], part), at(&v[1], part)];
    Measured { judged: both(0.1), usual: Some((both(0.5), both(0.95))) }
}

/// CPU seconds a process has used, and its memory in MB: the physical
/// footprint, which Activity Monitor shows. The resident size that ps shows
/// leaves out what macOS has compressed, so on a full machine it falls by ten
/// times while nothing was given back, and it counts pages only ever read.
fn usage(pid: i32) -> (f64, f64) {
    unsafe extern "C" {
        /// How many ns a tick of the CPU times is, as a fraction.
        fn mach_timebase_info(out: *mut [u32; 2]) -> i32;
    }
    // SAFETY: both are plain data, filled by calls that write one of each.
    unsafe {
        let mut r: libc::rusage_info_v2 = std::mem::zeroed();
        let mut t = [0u32; 2];
        libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, (&raw mut r).cast());
        mach_timebase_info(&mut t);
        let ns = (r.ri_user_time + r.ri_system_time) as f64 * t[0] as f64 / t[1] as f64;
        (ns / 1e9, r.ri_phys_footprint as f64 / (1 << 20) as f64)
    }
}

/// Daemon memory, and its CPU over 2 seconds with a client attached and nothing
/// happening. Before that the daemon gets the second after which it looks at
/// what the new panes run.
fn at_rest(out: &mut Results, m: &mut [Mux; 2], memory: &'static str, cpu: &'static str) -> Result<(), String> {
    let pids = [m[0].pid()?, m[1].pid()?];
    for mux in m.iter_mut() {
        mux.client().settle();
    }
    sleep_ms(1300);
    out.insert(memory, Measured { judged: pids.map(|p| usage(p).1), usual: None });
    let before = pids.map(|p| usage(p).0);
    let start = Instant::now();
    sleep_ms(2000);
    let after = pids.map(|p| usage(p).0);
    let percent = |i: usize| (after[i] - before[i]) / start.elapsed().as_secs_f64() * 100.0;
    out.insert(cpu, Measured { judged: [percent(0), percent(1)], usual: None });
    Ok(())
}

/// Type one character into `cat` and wait for its echo, then rub it out.
fn echo(m: &mut [Mux; 2]) -> Result<Measured, String> {
    let v = samples(100, m, |_, mux| {
        let t = mux.client().time("%", "%")?;
        mux.client().write("\x7f")?;
        Ok(t)
    })?;
    Ok(times(&v))
}

fn measure(d: &Daemon, dir: &str) -> Result<Results, String> {
    // A pane that shows a mark of 8 equal letters, so any redraw of it has
    // the whole mark, and then waits for typing.
    let pane = format!("{dir}/pane.sh");
    write_file(&pane, b"#!/bin/sh\nprintf '%s\\n' \"$1$1$1$1$1$1$1$1\"\nexec cat\n", 0o755).map_err(|e| e.to_string())?;
    // Prints the flood for each line typed. The mark is not in what is typed
    // and differs each time, since the last one may be drawn again. The file says it is done when nobody is attached to see it.
    let flood = format!("{dir}/flood.sh");
    write_file(&flood, b"#!/bin/sh\nwhile read -r f; do cat \"$1/lines\"; echo \"done-$f\"; : > \"$1/$f\"; done\n", 0o755).map_err(|e| e.to_string())?;
    let lines: String = (0..FLOOD_LINES).map(|i| format!("line {i:06} {}\n", "x".repeat(48))).collect();
    write_file(&format!("{dir}/lines"), lines.as_bytes(), 0o600).map_err(|e| e.to_string())?;

    let mut out = Results::new();
    let mut clock = Instant::now();
    let mut part = |name: &str| {
        if std::env::var_os("BENCH_PARTS").is_some() {
            println!("part {name}: {:.2} s", clock.elapsed().as_secs_f64());
        }
        clock = Instant::now();
    };
    let first = d.request(&Req { argv: vec![pane.clone(), "A".into()], ..op("newtab") });
    if !first.ok {
        return Err(first.err);
    }
    let (cols, rows) = (COLS.to_string(), ROWS.to_string());
    let new = ["new-session", "-d", "-x", &cols, "-y", &rows, &pane, "A"];
    let options = [";", "set", "-g", "mouse", "on", ";", "set", "-g", "history-limit", "50000"];
    tmux(&[&new[..], &options].concat())?;
    let mut m = [Mux { ph: Some(d), client: None, prefix: "\x01" }, Mux { ph: None, client: None, prefix: "\x02" }];

    let v = samples(24, &mut m, |_, mux| {
        mux.client = None;
        sleep_ms(20);
        let t = Instant::now();
        mux.attach()?;
        mux.client().wait("AAAAAAAA")?;
        Ok(ms(t))
    })?;
    out.insert("attach", times(&v));
    part("attach");
    at_rest(&mut out, &mut m, "memory, 1 pane", "idle CPU, 1 pane")?;
    part("at rest, 1 pane");
    out.insert("echo, 1 pane", echo(&mut m)?);
    part("echo, 1 pane");

    let v = samples(16, &mut m, |_, mux| {
        mux.client().settle();
        let t = Instant::now();
        mux.open(&[&pane, "Z"])?;
        mux.client().wait("ZZZZZZZZ")?;
        let t = ms(t);
        mux.client().time("\x04", "AAAAAAAA")?; // end it: the first tab is back
        Ok(t)
    })?;
    out.insert("open a pane", times(&v));
    part("open a pane");

    // 22 panes: the first tab's one and 7 tabs of 3.
    for mux in &mut m {
        for mark in ["B", "C", "D", "E", "F", "G", "H"] {
            mux.open(&[&pane, mark])?;
            mux.split("h", &[&pane, "."])?;
            mux.split("v", &[&pane, "."])?;
        }
        mux.client().settle();
    }
    part("make 22 panes");
    at_rest(&mut out, &mut m, "memory, 22 panes", "idle CPU, 22 panes")?;
    part("at rest, 22 panes");
    out.insert("echo, 22 panes", echo(&mut m)?);
    part("echo, 22 panes");
    let of = |name: &str, i: usize| out[name].judged[i];
    let over = [0, 1].map(|i| of("echo, 22 panes", i) / of("echo, 1 pane", i));
    let each = [0, 1].map(|i| (of("memory, 22 panes", i) - of("memory, 1 pane", i)) / 21.0);
    out.insert("echo, 22 panes over 1", Measured { judged: over, usual: None });
    out.insert("memory, each extra pane", Measured { judged: each, usual: None });
    let v = samples(40, &mut m, |i, mux| {
        let mark = ["A", "B", "C", "D", "E", "F", "G", "H"][i % 8].repeat(8);
        // In ph by its number, since no letter is the next tab there: also two keys, and the same tabs in the same order.
        let next = if mux.ph.is_some() { format!("{}{}", mux.prefix, i % 8 + 1) } else { format!("{}n", mux.prefix) };
        mux.client().time(&next, &mark)
    })?;
    out.insert("switch tab", times(&v));
    part("switch tab");
    let v = samples(40, &mut m, |_, mux| {
        let next = if mux.ph.is_some() { "\x0c" } else { "\x02o" };
        mux.client().time(next, "")
    })?;
    out.insert("switch focus", times(&v));
    part("switch focus");

    // Last, since tmux keeps the memory of a history that has gone.
    for mux in &mut m {
        mux.open(&[&flood, dir])?;
    }
    let v = samples(FLOODS, &mut m, |i, mux| mux.client().time(&format!("seen{i}\r"), &format!("done-seen{i}")))?;
    out.insert("print 200,000 lines, attached", times(&v));
    part("print 200,000 lines, attached");
    let v = samples(30, &mut m, |_, mux| mux.client().time("\x1b[<64;20;20M", ""))?;
    out.insert("wheel through history", times(&v));
    part("wheel through history");
    for mux in &mut m {
        mux.client().time(&"\x1b[<65;20;20M".repeat(40), &format!("done-seen{}", FLOODS - 1))?; // back to the bottom
        mux.client().settle();
    }
    let v = samples(FLOODS, &mut m, |i, mux| {
        mux.client = None;
        let done = format!("{dir}/unseen{i}{}", mux.ph.is_some());
        let name = done.rsplit('/').next().unwrap_or("");
        let t = Instant::now();
        mux.send(name)?;
        while !std::path::Path::new(&done).exists() {
            if t.elapsed() > Duration::from_secs(10) {
                return Err("a flood with no client took over 10 s".into());
            }
            sleep_ms(1);
        }
        Ok(ms(t))
    })?;
    out.insert("print 200,000 lines, no client", times(&v));
    part("print 200,000 lines, no client");
    Ok(out)
}

fn measure_once(cmd: &str) -> Result<Results, String> {
    let dir = make_temp("bench-");
    // ph as the owner runs it: its own history size, where the workflows use a small
    // one, and the clock of the Mac, not the file that they may write a time to. At each
    // key ph would look for that file, which took a sixth of an echo.
    let d = Daemon::new(&format!("env -u PH_NOW_FILE PH_SCROLLBACK_BYTES=50331648 {cmd}"), new_sock(), &dir, &fake_path(), Duration::from_secs(5));
    let measured = d.start(false).and_then(|()| measure(&d, &dir));
    d.close();
    kill_server();
    let _ = std::fs::remove_dir_all(&dir);
    measured
}

/// The most the ratio to tmux may be by the baseline, if it has one.
fn grown(e: &Measure, before: &Value) -> Option<f64> {
    Some(before["ratio"].as_f64()? * e.grown?)
}

/// How much the ratio of the medians may grow. Over 12 runs it stayed within
/// 1.4 times its middle, but for one attach.
const MEDIAN_GROWN: f64 = 1.75;

/// With more than this many programs waiting for each processor nothing gets
/// one at once. A key passes through more threads in ph than in tmux, so its
/// echo then takes 3 times tmux's and not 2, which says nothing of a change.
const SWAMPED: f64 = 8.0;

/// Programs that wait for a processor, for each there is, over the last minute.
pub fn load() -> f64 {
    let mut l = [0f64; 1];
    // SAFETY: getloadavg writes at most the one number asked for.
    unsafe { libc::getloadavg(l.as_mut_ptr(), 1) };
    l[0] / std::thread::available_parallelism().map_or(1.0, |n| n.get() as f64)
}

/// Why nothing can be timed here, if so. At low priority (`taskpolicy -c utility`, as `ph heavy` runs
/// what it is given) macOS stretches a wait of 8 ms, which is ph's between two frames, to about 40. tmux
/// has no such wait, so ph would look 100 times slower than it is.
pub fn low_priority() -> Option<String> {
    let (_keep, never) = std::sync::mpsc::channel::<()>();
    let mut waits: Vec<f64> = (0..15).map(|_| Instant::now()).map(|t| (never.recv_timeout(Duration::from_millis(8)), ms(t)).1).collect();
    waits.sort_by(f64::total_cmp);
    (waits[7] > 20.0).then(|| format!("this runs at low priority: a wait of 8 ms took {:.0}. Start it without ph heavy or taskpolicy, when the Mac is quiet", waits[7]))
}

/// What a measure misses, in words; nothing if all is well.
fn misses(e: &Measure, m: &Measured, before: &Value) -> Vec<String> {
    let [ph, tmux] = m.judged;
    let over = |value: f64, most: Option<f64>| most.filter(|most| value > *most);
    let mut out = Vec::new();
    if let Some(r) = over(ph / tmux, e.ratio) {
        out.push(format!("expected at most {r} times tmux"));
    }
    // A time in ms is meant for the machine as it was for the baseline: when
    // tmux takes longer than it did then, so may we.
    let busy = before["tmux"].as_f64().filter(|_| e.unit == "ms").map_or(1.0, |was| (tmux / was).max(1.0));
    if let Some(n) = over(ph / busy, e.most) {
        out.push(format!("expected at most {n} {}", e.unit));
    }
    if let Some(r) = over(ph / tmux, grown(e, before)) {
        out.push(format!("was {:.2} times tmux, so at most {r:.2}", before["ratio"].as_f64().unwrap_or_default()));
    }
    let median = |who: &str| before[who][0].as_f64();
    if let (Some(([a, b], _)), Some(was)) = (m.usual, median("ph_median_p95").zip(median("tmux_median_p95")).map(|(a, b)| a / b))
        && a / b > was * MEDIAN_GROWN
    {
        out.push(format!("the median was {was:.2} times tmux's and is {:.2}, so some are slow", a / b));
    }
    out
}

/// Run the bench, print the table and compare with the baseline (or write it).
/// Returns the summary and how many measures passed and failed.
pub fn run_bench(cmd: &str, baseline: &str, update: bool) -> Result<(Value, usize, usize), String> {
    let old: Value = std::fs::read(baseline).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let mut measured = measure_once(cmd)?;
    if update {
        // A baseline from one odd run would make later runs fail or hide a
        // regression, so it is the middle one of three, measure by measure.
        let (mut b, mut c) = (measure_once(cmd)?, measure_once(cmd)?);
        for (name, a) in &mut measured {
            let mut three = [std::mem::take(a), b.remove(name).unwrap_or_default(), c.remove(name).unwrap_or_default()];
            three.sort_by(|x, y| f64::total_cmp(&(x.judged[0] / x.judged[1]), &(y.judged[0] / y.judged[1])));
            *a = std::mem::take(&mut three[1]);
        }
    } else {
        // A real slowdown shows twice; on a swamped machine one odd number
        // does not.
        let slow: Vec<&str> = MEASURES.iter().filter(|e| measured.get(e.name).is_some_and(|m| !misses(e, m, &old[e.name]).is_empty())).map(|e| e.name).collect();
        if !slow.is_empty() {
            println!("over the limit, measuring again: {}", slow.join("; "));
            let mut again = measure_once(cmd)?;
            for name in slow {
                measured.extend(again.remove_entry(name));
            }
        }
    }

    let swamped = load() > SWAMPED;
    let (mut all, mut passed, mut failed) = (Map::new(), 0, 0);
    println!("{:<30} {:>9} {:>9} {:>7} {:>8} {:>8} {:>7}   {:>19} {:>19}", "", "ph", "tmux", "ratio", "expected", "and", "was", "ph median / p95", "tmux median / p95");
    for e in MEASURES {
        let (name, unit) = (e.name, e.unit);
        let Some(m) = measured.get(name) else { continue };
        let missed = misses(e, m, &old[name]);
        let Measured { judged: [ph, tmux], usual } = m;
        let ratio = ph / tmux;
        let ok = missed.is_empty() || (swamped && e.unit == "ms");
        let show = |v: Option<f64>| v.filter(|v| v.is_finite()).map_or("-".into(), |v| format!("{v:.2}"));
        print!("{name:<30} {ph:>6.2} {unit:<2} {tmux:>6.2} {unit:<2} {:>7} {:>8} {:>8} {:>7}", show(Some(ratio)), e.ratio.map_or("-".into(), |r| format!("{r}x")), e.most.map_or("-".into(), |n| format!("{n} {unit}")), show(old[name]["ratio"].as_f64()));
        let mut entry = json!({"unit": unit, "ph": ph, "tmux": tmux, "ratio": ratio, "ok": ok});
        if let Some((median, p95)) = usual {
            print!("   {:>10.2} / {:>6.2} {:>10.2} / {:>6.2}", median[0], p95[0], median[1], p95[1]);
            entry["ph_median_p95"] = json!([median[0], p95[0]]);
            entry["tmux_median_p95"] = json!([median[1], p95[1]]);
        }
        println!("{}", match missed.join("; ") {
            m if m.is_empty() => m,
            m if ok => format!("   not judged, the machine is swamped: {m}"),
            m => format!("   MISSED: {m}"),
        });
        if ok {
            passed += 1;
        } else {
            failed += 1;
        }
        all.insert(name.to_string(), entry);
    }
    let all = Value::Object(all);
    if update {
        let text = serde_json::to_string_pretty(&all).unwrap_or_default() + "\n";
        std::fs::write(baseline, text).map_err(|e| format!("{baseline}: {e}"))?;
        return Ok((all, passed + failed, 0));
    }
    if old.is_null() {
        return Err(format!("no baseline in {baseline}: run make bench-update"));
    }
    Ok((all, passed, failed))
}

// ---- The trial of a bench that takes two seconds. ph alone, against fixed limits. Beside the times it counts
// what has next to no noise: the instructions of the daemon and of the client, and the bytes that are drawn.

/// Instructions that a process has run, and how often it was woken.
fn work(pid: i32) -> [f64; 2] {
    // SAFETY: plain data, filled by a call that writes one of it.
    unsafe {
        let mut r: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, (&raw mut r).cast());
        [r.ri_instructions as f64, (r.ri_pkg_idle_wkups + r.ri_interrupt_wkups) as f64]
    }
}

type Row = (String, Value);

/// `n` times the same: the fast tenth and the median in ms, and for each time the instructions and the bytes.
fn quick(name: &str, n: usize, mux: &mut Mux, out: &mut Vec<Row>, mut f: impl FnMut(usize, &mut Mux) -> Result<f64, String>) -> Result<(), String> {
    let d = mux.pid()?;
    let c = mux.client().proc.pid;
    mux.client().settle();
    // Each on its own, and the low tenth of them is judged: something else that ph does now and then may fall into
    // some of them. What makes every try dearer shows in the cheapest too.
    let mut v: [Vec<f64>; 4] = Default::default();
    for i in 0..n {
        let before = [0.0, work(d)[0], work(c)[0], mux.client().drawn as f64];
        let t = f(i, mux).map_err(|e| format!("{name}: {e}"))?;
        mux.client().settle();
        let after = [t, work(d)[0], work(c)[0], mux.client().drawn as f64];
        (0..4).for_each(|k| v[k].push(after[k] - before[k]));
    }
    v.iter_mut().for_each(|v| v.sort_by(f64::total_cmp));
    let mut row = json!({"daemon": at(&v[1], 0.1)});
    // A new pane starts a program, and how long that takes is up to the Mac.
    if name != "open a pane" {
        row["fastest ms"] = json!(v[0][0]);
    }
    // Where something goes on for a while, what is drawn depends on how many frames fit into the time.
    if name != "open a pane" && !name.starts_with("print") {
        row["client"] = json!(at(&v[2], 0.1));
        row["bytes"] = json!(at(&v[3], 0.1));
    }
    out.push((name.into(), row));
    Ok(())
}

fn quick_echo(name: &str, mux: &mut Mux, out: &mut Vec<Row>) -> Result<(), String> {
    quick(name, 20, mux, out, |_, mux| {
        let t = mux.client().time("%", "%")?;
        mux.client().write("\x7f")?;
        Ok(t)
    })
}

/// One of the lanes, with a daemon of its own that has one pane and a client.
fn lane(name: &str, cmd: &str, f: impl FnOnce(&Daemon, &str, &str, &mut Mux, &mut Vec<Row>) -> Result<(), String>) -> Result<Vec<Row>, String> {
    let begun = Instant::now();
    let dir = make_temp("quick-");
    let pane = format!("{dir}/pane.sh");
    write_file(&pane, b"#!/bin/sh\nprintf '%s\\n' \"$1$1$1$1$1$1$1$1\"\nexec cat\n", 0o755).map_err(|e| e.to_string())?;
    let d = Daemon::new(&format!("{}PH_SCROLLBACK_BYTES=50331648 {cmd}", std::env::var("QUICK_ENV").unwrap_or("env -u PH_NOW_FILE ".into())), new_sock(), &dir, &fake_path(), Duration::from_secs(5));
    let mut out = Vec::new();
    let done = d.start(false).and_then(|()| {
        let first = d.request(&Req { argv: vec![pane.clone(), "A".into()], ..op("newtab") });
        if !first.ok {
            return Err(first.err);
        }
        // Without the shader what is in front glides to its new place for 200 ms, and how many of those frames fall into a
        // try is up to the clock.
        let still = d.request(&Req { argv: vec!["motion=off".into()], ..op("set") });
        if !still.ok {
            return Err(still.err);
        }
        let mut mux = Mux { ph: Some(&d), client: None, prefix: "\x01" };
        mux.attach()?;
        // On a full machine a shell has taken over 10 s to start, which says nothing of ph.
        mux.client().patience = 60;
        mux.client().wait("AAAAAAAA")?;
        f(&d, &dir, &pane, &mut mux, &mut out)
    });
    d.close();
    let _ = std::fs::remove_dir_all(&dir);
    println!("lane {name}: {:.2} s", begun.elapsed().as_secs_f64());
    done.map(|()| out)
}

/// Tabs of 3 panes, beside the first tab with its one.
fn more_panes(d: &Daemon, pane: &str, mux: &mut Mux, marks: &[&str]) -> Result<(), String> {
    for mark in marks {
        let new = d.request(&Req { argv: vec![pane.into(), mark.to_string()], ..op("newtab") });
        if !new.ok {
            return Err(new.err);
        }
        mux.split("h", &[pane, "."])?;
        mux.split("v", &[pane, "."])?;
    }
    mux.client().settle();
    Ok(())
}

fn quick_once(cmd: &str) -> Result<Map<String, Value>, String> {
    let all = std::thread::scope(|s| {
        let one = s.spawn(|| lane("one pane", cmd, |d, _, pane, mux, out| {
            quick_echo("echo, 1 pane", mux, out)?;
            quick("open a pane", 3, mux, out, |_, mux| {
                mux.client().settle();
                let t = Instant::now();
                // By a request, since each program that starts costs more than all of ph's part.
                let new = d.request(&Req { argv: vec![pane.into(), "Z".into()], ..op("newtab") });
                if !new.ok {
                    return Err(new.err);
                }
                mux.client().wait("ZZZZZZZZ")?;
                let t = ms(t);
                mux.client().time("\x04", "AAAAAAAA")?;
                Ok(t)
            })?;
            // Each client is a program of its own, so its instructions are read before it ends.
            let (pid, mut c, mut of) = (mux.pid()?, Vec::new(), Vec::new());
            for _ in 0..3 {
                mux.client = None;
                sleep_ms(10);
                let before = work(pid)[0];
                mux.attach()?;
                mux.client().patience = 60;
                mux.client().wait("AAAAAAAA")?;
                mux.client().settle();
                c.push(work(mux.client().proc.pid)[0]);
                of.push(work(pid)[0] - before);
            }
            [&mut c, &mut of].into_iter().for_each(|v| v.sort_by(f64::total_cmp));
            out.push(("attach".into(), json!({"daemon": of[0], "client": c[0]})));
            Ok(())
        }));
        let many = s.spawn(|| lane("22 panes", cmd, |d, _, pane, mux, out| {
            let before = usage(d.pid()).1;
            more_panes(d, pane, mux, &["B", "C", "D", "E", "F", "G", "H"])?;
            quick_echo("echo, 22 panes", mux, out)?;
            quick("switch tab", 16, mux, out, |i, mux| {
                let mark = ["A", "B", "C", "D", "E", "F", "G", "H"][i % 8].repeat(8);
                mux.client().time(&format!("\x01{}", i % 8 + 1), &mark)
            })?;
            quick("switch focus", 16, mux, out, |_, mux| mux.client().time("\x0c", ""))?;
            let now = usage(d.pid()).1;
            out.push(("memory, 22 panes".into(), json!({"MB": now, "MB for each": (now - before) / 21.0})));
            Ok(())
        }));
        let flood = s.spawn(|| lane("flood", cmd, |d, dir, _, mux, out| {
            let flood = format!("{dir}/flood.sh");
            write_file(&flood, b"#!/bin/sh\nwhile read -r f; do cat \"$1/lines\"; echo \"done-$f\"; : > \"$1/$f\"; done\n", 0o755).map_err(|e| e.to_string())?;
            let lines: String = (0..FLOOD_LINES).map(|i| format!("line {i:06} {}\n", "x".repeat(48))).collect();
            write_file(&format!("{dir}/lines"), lines.as_bytes(), 0o600).map_err(|e| e.to_string())?;
            mux.open(&[&flood, dir])?;
            quick("print 200,000 lines, attached", 2, mux, out, |i, mux| mux.client().time(&format!("seen{i}\r"), &format!("done-seen{i}")))?;
            quick("wheel through history", 12, mux, out, |_, mux| mux.client().time("\x1b[<64;20;20M", ""))?;
            // And with nobody attached.
            mux.client = None;
            sleep_ms(50);
            let before = work(d.pid())[0];
            mux.send("unseen")?;
            let (t, done) = (Instant::now(), format!("{dir}/unseen"));
            while !std::path::Path::new(&done).exists() {
                if t.elapsed() > Duration::from_secs(60) {
                    return Err("a flood with no client took over 60 s".into());
                }
                sleep_ms(1);
            }
            sleep_ms(50);
            out.push(("print 200,000 lines, no client".into(), json!({"daemon": work(d.pid())[0] - before})));
            out.push(("memory after the flood".into(), json!({"MB": usage(d.pid()).1})));
            Ok(())
        }));
        // Nothing happens here. A second after the last output ph looks at what runs in a pane, so that is waited for.
        let still = s.spawn(|| lane("at rest", cmd, |d, _, pane, mux, out| {
            more_panes(d, pane, mux, &["B", "C"])?;
            sleep_ms(1250);
            let (a, cpu) = (work(d.pid()), usage(d.pid()).0);
            sleep_ms(400);
            let b = work(d.pid());
            out.push(("at rest, 7 panes".into(), json!({"CPU %": (usage(d.pid()).0 - cpu) / 0.4 * 100.0, "woken in 1 s": (b[1] - a[1]) / 0.4})));
            Ok(())
        }));
        [one, many, flood, still].map(|t| t.join().unwrap_or_else(|_| Err("a lane ended".into())))
    });
    Ok(all.into_iter().collect::<Result<Vec<_>, String>>()?.concat().into_iter().collect())
}

/// The limit for a number, set once from what ph took then. Work has next to no noise, so 30 percent are room enough. The
/// fastest of some tries is there for a wait that costs no work, so its limit is wide. What the owner has approved stays.
fn quick_limit(name: &str, what: &str, took: f64) -> f64 {
    match what {
        "programs" => took,
        "requests" => took * 1.1 + 1.0, // some ask again until all is there, once more or less
        "CPU %" => 1.0,
        "woken in 1 s" => 100.0,
        "MB for each" => 0.25,
        "fastest ms" if name.starts_with("echo") => 0.5,
        "fastest ms" => took * 3.0 + 1.0,
        _ => took * 1.3,
    }
}

/// `make bench-quick`: what a change to ph costs, in seconds and on a busy machine too.
pub fn run_quick(cmd: &str, limits: &str, set: bool) -> Result<(Value, usize, usize), String> {
    // They do not move with ph: many small slowdowns would add up and nobody would see them.
    if set && std::path::Path::new(limits).exists() {
        return Err(format!("{limits} is there, and its limits stay. Only the owner changes one, by hand"));
    }
    let most: Value = std::fs::read(limits).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    if most.is_null() && !set {
        return Err(format!("no limits in {limits}"));
    }
    let slow_waits = low_priority().is_some();
    let once = || -> Result<Map<String, Value>, String> {
        std::thread::scope(|s| {
            let counts = s.spawn(|| crate::drive::counts(cmd));
            let mut all = quick_once(cmd)?;
            all.extend(counts.join().unwrap_or_else(|_| Err("the counts ended".into()))?);
            Ok(all)
        })
    };
    let each = |all: &Map<String, Value>| -> Vec<(String, String, f64)> {
        all.iter().flat_map(|(n, v)| v.as_object().into_iter().flatten().filter_map(|(w, x)| Some((n.clone(), w.clone(), x.as_f64()?)))).collect()
    };
    let mut all = once()?;
    if set {
        // From the middle of three, number by number.
        let more = (0..2).map(|_| once()).collect::<Result<Vec<_>, _>>()?;
        for (n, w, x) in each(&all) {
            let mut three: Vec<f64> = more.iter().filter_map(|m| m.get(&n)?[&w].as_f64()).chain([x]).collect();
            three.sort_by(f64::total_cmp);
            all[&n][&w] = json!(quick_limit(&n, &w, three[1]));
        }
        std::fs::write(limits, serde_json::to_string_pretty(&all).unwrap_or_default() + "\n").map_err(|e| format!("{limits}: {e}"))?;
        return Ok((Value::Object(all.clone()), all.len(), 0));
    }
    // At low priority no time is judged. A number without a limit is a mistake, and so is a limit without its number.
    let missed = |n: &str, w: &str, x: f64| -> Option<String> {
        let Some(most) = most[n][w].as_f64() else { return Some(format!("{n}: {w} has no limit")) };
        (x > most && !(slow_waits && w == "fastest ms")).then(|| format!("{n}: {w} {x:.4}, at most {most:.4}"))
    };
    let mut wrong: Vec<String> = each(&all).into_iter().filter_map(|(n, w, x)| missed(&n, &w, x)).collect();
    if !wrong.is_empty() {
        // What a change does shows twice.
        println!("over the limit, measuring again: {}", wrong.join("; "));
        let again = once()?;
        let twice: Vec<String> = each(&again).into_iter().filter(|(n, w, x)| missed(n, w, *x).is_some() && all.get(n).and_then(|v| v[w].as_f64()).is_some_and(|x| missed(n, w, x).is_some())).filter_map(|(n, w, x)| missed(&n, &w, x)).collect();
        (all, wrong) = (again, twice);
    }
    if let Some(most) = most.as_object() {
        wrong.extend(each(most).into_iter().filter(|(n, w, _)| all.get(n).and_then(|v| v.get(w)).is_none()).map(|(n, w, _)| format!("{n}: {w} was not measured")));
    }
    wrong.iter().for_each(|w| println!("MISSED {w}"));
    let n = each(&all).len();
    Ok((Value::Object(all), n - wrong.len(), wrong.len()))
}

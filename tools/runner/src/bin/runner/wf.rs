// Workflows: plain-text scripts, run against a daemon over its socket.
//
//   size 120 40 | newtab A [argv] | split A h|v B [argv] | kill A | focus A
//   tab 2 | tab +1 | attach | detach | reattach | keys C-a s ... | outer "raw"
//   paste "text" | say A line | type A "raw" | crash | client slow|gone
//   expect K=V K~=sub K!~=sub K<=n K>=n
//   signal A 9               send signal 9 to pane A's program (pid from state)
//   gone A                   pane A's last known program has no process left, zombie included
//   history A                read pane A with history; sets A.hist, A.hist.bytes,
//                            A.hist.lines, A.hist.first, A.hist.last, A.hist.gaps
//   buffer                   read the copy buffer into key "buffer"
//   move A 2 [h|v]           move pane A into tab 2 (0 = a new tab at the end)
//   movetab 3 1              move tab 3 to position 1
//   stream N A delay-ms|stall  a client on pane A's output; keys N.*
//   expect@20 ...            expect with 20 s of patience, and 15 s at least, as without a number. One that needed longer
//                            than its number passes, and the end of the run names it as late
//   within@2 ...             expect where the number is what ph promises, or where a longer wait would let a wrong ph
//                            pass, as when a lock is let go by then: after 2 s it fails
//   responsive MS            for 1 s, every state call must answer within MS
//   readlog                  read the daemon's log into keys log and log.lines
//                            (banners, notify.jsonl, awake and auto/runs.jsonl need no step:
//                            every expect that names them reads what the helper was told and what was decided;
//                            mandate-ledger.md and the phantom's phantom/rules.md, told-PANE and
//                            phantom/tasks.md are read the same way;
//                            .lines and .last are how many lines and the last of them)
//   restart                  stop the daemon with SIGTERM and start it with restore. The
//                            layout must be the same after it, as after crash; not with
//                            "restart runs" or "crash runs": a run of an automation that
//                            was cut off begins again in a new pane, or not at all
//   write FILE "text"        write a file in the run's folder (the daemon's state folder), and make the folder it is in.
//                            With phantom/.transcript "/an-older-talk" somebody has used the phantom before, so
//                            that it starts at once and not with its card (k62)
//   advance MS               send the daemon's clock ahead: whatever is due in that time
//                            happens now, in its order. For a wait on ph's own timers
//                            (for an expect@N after it, that much sooner is late, but not under 5 s)
//   sleep MS                 only for what a program other than the daemon times
//   term, termkeys, ...      the real client in a pty: see term.rs
//   tmuxcopy ...             what tmux copies for the same keys: see tmuxref.rs
//
// "fake X ..." in a pane's argv is replaced by the phfake executable, and
// "fake:NAME X ..." by phfake under that name (claude, codex, nvim), so the
// daemon sees a process called NAME. Those names are also first on the
// daemon's PATH, so a shell in a pane that types `claude` gets the fake.
use crate::daemon::{Daemon, Keys, fake_bin, flood_lines, kill, proc_state, rss_mb, sleep_ms};
use crate::proto::{Req, STab, Snap, op};
use ph_tools::{atoi, lossy, quote, unquote_prefix, write_file};
use serde::Serialize;
use std::fmt;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
pub struct Step {
    pub line: usize,
    pub text: String,
    w: Vec<Vec<u8>>, // bytes, since "\xff" is not text
}

impl Step {
    /// Word i as text, empty if there is none.
    pub fn arg(&self, i: usize) -> String {
        lossy(self.raw(i))
    }
    pub fn raw(&self, i: usize) -> &[u8] {
        self.w.get(i).map_or(b"", |w| w)
    }
    pub fn num(&self, i: usize) -> i64 {
        atoi(&self.arg(i))
    }
    /// The words from i on.
    pub fn args(&self, i: usize) -> Vec<String> {
        self.w.iter().skip(i).map(|w| lossy(w)).collect()
    }
}

pub struct Workflow {
    pub name: String,
    steps: Vec<Step>,
}

fn parse_workflow(name: &str, src: &str) -> Result<Workflow, String> {
    let mut steps = Vec::new();
    for (i, l) in src.split('\n').enumerate() {
        let l = l.trim();
        // ref: names what the expected behaviour is checked against, for the reader.
        if l.is_empty() || l.starts_with('#') || l.starts_with("ref:") {
            continue;
        }
        let w = fields(l).map_err(|e| format!("{name}:{}: {e}", i + 1))?;
        // Such a line can lose its quotes in a pane and end programs that are not the test's.
        if let Some(bad) = ["pkill", "killall"].into_iter().find(|k| l.contains(k)) {
            return Err(format!("{name}:{}: {bad} is not run: it ends whatever fits its pattern, on the whole Mac. Stop a process by the pid that the test wrote down when it started it", i + 1));
        }
        // A word that says nothing to check would pass for ever.
        if l.starts_with("expect") || l.starts_with("within") {
            let bad = w.iter().skip(1).map(|w| lossy(w)).find(|w| condition(w).is_none());
            if let Some(bad) = bad.or((w.len() == 1).then(String::new)) {
                return Err(format!("{name}:{}: {} is not a condition; write KEY=VALUE, or ~= !~= <= >=", i + 1, quote(bad.as_bytes())));
            }
        }
        steps.push(Step { line: i + 1, text: l.into(), w });
    }
    Ok(Workflow { name: name.into(), steps })
}

/// Words split at spaces; a "quoted part" ends its word and may hold spaces.
fn fields(mut l: &str) -> Result<Vec<Vec<u8>>, String> {
    let mut out = Vec::new();
    loop {
        l = l.trim_start_matches(' ');
        if l.is_empty() {
            return Ok(out);
        }
        let word = l.find([' ', '"']).unwrap_or(l.len());
        let mut w = l.as_bytes()[..word].to_vec();
        l = &l[word..];
        if l.starts_with('"') {
            let (s, n) = unquote_prefix(l)?;
            w.extend(s);
            l = &l[n..];
        }
        out.push(w);
    }
}

pub fn load_workflow(dir: &str, name: &str) -> Result<Workflow, String> {
    parse_workflow(name, &std::fs::read_to_string(format!("{dir}/{name}.wf")).map_err(|e| format!("{name}: {e}"))?)
}

pub fn load_workflows(dir: &str) -> Result<Vec<Workflow>, String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| format!("{dir}: {e}"))?
        .flatten()
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".wf").map(String::from))
        .collect();
    names.sort();
    names.iter().map(|n| load_workflow(dir, n)).collect()
}

/// Where a workflow failed, what was wrong, and the evidence.
pub struct Failure {
    workflow: String,
    step: Step,
    msg: String,
    state: Keys,
    trail: Vec<String>,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "workflow {:?} failed at line {}: {}\n  {}", self.workflow, self.step.line, self.step.text, self.msg)?;
        writeln!(f, "  steps before it:")?;
        for t in &self.trail {
            writeln!(f, "    {t}")?;
        }
        writeln!(f, "  state:")?;
        for (k, v) in &self.state {
            if k.ends_with(".text") || k.ends_with(".hist") {
                writeln!(f, "    {k} = \n      | {}", last_lines(v, 6).replace('\n', "\n      | "))?;
            } else if v.len() > 200 {
                writeln!(f, "    {k} = {}...", quote_max(v, 200))?;
            } else {
                writeln!(f, "    {k} = {v}")?;
            }
        }
        Ok(())
    }
}

pub fn last_lines(s: &str, n: usize) -> String {
    let l: Vec<&str> = s.trim_end_matches('\n').split('\n').collect();
    l[l.len().saturating_sub(n)..].join("\n")
}

/// The first n characters, quoted.
pub fn quote_max(s: &str, n: usize) -> String {
    quote(s.chars().take(n).collect::<String>().as_bytes())
}

/// The text of a pane without a line that the /bin/sh of macOS puts there now and then, before the program that it starts has
/// begun: "sh: child setpgid (52178 to 52178): Operation not permitted". It says nothing of ph, and comes more often on a busy Mac.
fn said(text: &str) -> String {
    let noise = |l: &str| l.starts_with("sh: child setpgid (") && l.trim_end().ends_with("): Operation not permitted");
    if text.lines().any(noise) { text.split_inclusive('\n').filter(|l| !noise(l)).collect() } else { text.into() }
}

/// Turn a snapshot into KEY=VALUE pairs, keyed by pane name.
pub fn flatten(s: &Snap) -> Keys {
    let mut m = Keys::new();
    let mut set = |k: String, v: String| {
        m.insert(k, v);
    };
    set("tabs".into(), s.tabs.len().to_string());
    set("focus".into(), s.focus.clone());
    set("clients".into(), s.clients.to_string());
    set("subs".into(), s.subs.to_string());
    set("waits".into(), s.waits.to_string());
    set("feeds".into(), s.feeds.join(","));
    set("asks".into(), s.asks.join(","));
    set("unopened".into(), s.unopened.iter().map(|p| format!("{} {}", p.name, p.state)).collect::<Vec<_>>().join(","));
    set("unhandled".into(), s.unhandled.to_string());
    set("drops".into(), s.drops.to_string());
    set("forced".into(), s.forced.to_string());
    set("active".into(), String::new());
    set("cols".into(), s.cols.to_string());
    set("rows".into(), s.rows.to_string());
    set("looking".into(), s.looking.to_string());
    set("popup".into(), s.popup.as_ref().map_or(String::new(), |p| p.name.clone()));
    set("side".into(), s.side.to_string());
    set("side_at".into(), s.side_at.clone().unwrap_or_default());
    set("list_at".into(), s.list_at.clone().unwrap_or_default());
    set("view".into(), s.view.clone().unwrap_or_default());
    // The popup's pane is in tab 0, which is none.
    let of = s.tabs.iter().enumerate().flat_map(|(i, t)| t.panes.iter().map(move |p| (i + 1, p))).chain(s.popup.iter().map(|p| (0, p)));
    for (n, p) in of {
        let mut key = |k: &str, v: String| set(format!("{}.{k}", p.name), v);
        key("size", format!("{}x{}", p.w, p.h));
        key("over", p.over.clone());
        key("box", format!("{},{},{},{}", p.bx.0, p.bx.1, p.bx.2, p.bx.3));
        key("pos", format!("{},{}", p.x, p.y));
        key("term", format!("{}x{}", p.term_w, p.term_h));
        key("prog", p.title.strip_prefix("size=").unwrap_or(&p.title).into());
        key("state", p.state.clone());
        key("kind", p.kind.clone());
        key("unseen", p.unseen.to_string());
        key("text", said(&p.text));
        key("cursor", p.cursor.clone());
        key("tab", n.to_string());
        key("exit", p.exit.clone());
        key("mode", p.mode.clone());
        key("scroll", p.scroll.clone());
        key("pid", p.pid.to_string());
        key("shown", p.shown.clone());
        key("cwd", p.cwd.clone());
        key("msg", p.msg.clone());
        // `writer working, reader blocked approve Bash: make`
        let child = |c: &serde_json::Value| ["name", "state", "question"].map(|k| c[k].as_str().unwrap_or("")).join(" ").trim().to_string();
        key("children", p.children.iter().map(child).collect::<Vec<_>>().join(", "));
        key("session", p.session.clone());
        key("temporary", p.temporary.clone());
        if !p.redraw.is_empty() {
            key("redraw", p.redraw.clone());
        }
    }
    for (i, t) in s.tabs.iter().enumerate() {
        let n = i + 1;
        set(format!("tab.{n}.mark"), t.mark.clone());
        set(format!("tab.{n}.shown"), t.shown.clone());
        set(format!("tab.{n}.name"), t.name.clone());
        set(format!("tab.{n}.zoom"), t.zoom.clone());
        set(format!("tab.{n}.panes"), t.panes.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(","));
        if t.active {
            set("active".into(), n.to_string());
        }
    }
    m
}

/// The end of what `drawn_invariants` says of a window without a border in the focus's colour.
pub const NO_FOCUS: &str = ": 0 focused borders drawn, want 1";

/// The pane whose page is zoomed (`C-a z`).
fn large(t: &STab) -> Option<&String> {
    t.panes.iter().map(|p| &p.over).find(|o| !o.is_empty() && **o == t.zoom)
}

/// Things that must hold after any step of any workflow.
pub fn invariants(s: &Snap) -> Vec<String> {
    let mut bad = Vec::new();
    for (ti, t) in s.tabs.iter().enumerate() {
        let n = ti + 1;
        let mut grid = vec![vec![false; s.cols.max(0) as usize]; s.rows.max(0) as usize];
        for p in &t.panes {
            let name = &p.name;
            if (p.w, p.h) != (p.term_w, p.term_h) {
                bad.push(format!("pane {name} has a {}x{} box but a {}x{} terminal", p.w, p.h, p.term_w, p.term_h));
            }
            if let Some(told) = p.title.strip_prefix("size=")
                && p.exit.is_empty()
                && told != format!("{}x{}", p.w, p.h)
            {
                bad.push(format!("pane {name} has a {}x{} box but its program was told {told}", p.w, p.h));
            }
            if s.looking && *name == s.focus && p.unseen {
                bad.push(format!("pane {name} is in front of the owner but still marked unseen {}", p.state));
            }
            // The zoomed pane floats over the others, which keep their places.
            // A page has the box of the pane that it stands on.
            let floats = *name == t.zoom || !p.over.is_empty();
            if !p.over.is_empty() && !t.panes.iter().any(|q| q.name == p.over && q.bx == p.bx) {
                bad.push(format!("the page {name} does not have the box of {}, which it stands on", p.over));
            }
            // The terminal is inside its box: at least a border on all four
            // sides, and as wide a margin on the left as on the right.
            let (bx, by, bw, bh) = p.bx;
            let (left, right, top, bottom) = (p.x - bx, bx + bw - p.x - p.w, p.y - by, by + bh - p.y - p.h);
            if p.w > 0 && p.h > 0 && (left != right || !(1..=2).contains(&left) || !(1..=2).contains(&top) || !(1..=2).contains(&bottom)) {
                bad.push(format!("pane {name} at {},{} {}x{} does not sit inside its box {bx},{by} {bw}x{bh}", p.x, p.y, p.w, p.h));
            }
            // Only full screen lies over the sidebar.
            let side = if (*name == t.zoom || p.over == t.zoom) && t.full { 0 } else { s.side };
            'cells: for y in by..by + bh {
                for x in bx..bx + bw {
                    if y < s.area.0 || x < side || y >= s.area.1 || x >= s.cols {
                        bad.push(format!("tab {n}: pane {name} goes outside the area between the tab bar and the status line at {x},{y}"));
                        break 'cells;
                    }
                    let cell = &mut grid[y as usize][x as usize];
                    if *cell && !floats {
                        bad.push(format!("tab {n}: pane {name} overlaps another at {x},{y}"));
                        break 'cells;
                    }
                    *cell |= !floats;
                }
            }
        }
        for y in s.area.0..s.area.1 {
            if !bad.is_empty() || t.panes.is_empty() || !t.zoom.is_empty() {
                break;
            }
            if let Some(x) = grid[y as usize].iter().skip(s.side as usize).position(|c| !c) {
                bad.push(format!("tab {n}: cell {},{y} belongs to no pane's box", x as i64 + s.side));
            }
        }
        if t.active && s.popup.is_none() && !s.focus.is_empty() && !t.panes.iter().any(|p| p.name == s.focus) {
            bad.push(format!("focus {} is not in the active tab {n}", s.focus));
        }
    }
    if let Some(p) = &s.popup {
        let (name, (bx, by, bw, bh)) = (&p.name, p.bx);
        if (p.w, p.h) != (p.term_w, p.term_h) || p.exit.is_empty() && p.title.strip_prefix("size=").is_some_and(|t| t != format!("{}x{}", p.w, p.h)) {
            bad.push(format!("the popup {name} is {}x{} but its terminal is {}x{} and its title {}", p.w, p.h, p.term_w, p.term_h, p.title));
        }
        if bx < 0 || by < s.area.0 || bx + bw > s.cols || by + bh > s.area.1 || p.x <= bx || p.y <= by || p.x + p.w >= bx + bw || p.y + p.h >= by + bh {
            bad.push(format!("the popup {name} at {bx},{by} {bw}x{bh} is not between the tab bar and the status line, or its terminal not inside it"));
        }
        if s.focus != *name {
            bad.push(format!("the popup {name} is open but the focus is {}", s.focus));
        }
    }
    let active = s.tabs.iter().filter(|t| t.active).count();
    if !s.tabs.is_empty() && active != 1 {
        bad.push(format!("{active} active tabs"));
    }
    bad
}

/// The bytes the outer terminal (Ghostty, kitty flag 1) sends for a key.
pub fn outer_key(spec: &str) -> Vec<u8> {
    match spec {
        "Up" => return b"\x1b[A".into(),
        "Down" => return b"\x1b[B".into(),
        "Right" => return b"\x1b[C".into(),
        "Left" => return b"\x1b[D".into(),
        _ => {}
    }
    let (mut spec, mut mods) = (spec, 1);
    while spec.len() > 2 && spec.as_bytes()[1] == b'-' {
        mods += match spec.as_bytes()[0] {
            b'S' => 1,
            b'M' => 2,
            b'C' => 4,
            _ => 0,
        };
        spec = &spec[2..];
    }
    let code = match spec {
        "PageUp" => return format!("\x1b[5;{mods}~").into(),
        "PageDown" => return format!("\x1b[6;{mods}~").into(),
        "Enter" => '\r',
        "Tab" => '\t',
        "Escape" => '\x1b',
        "Backspace" => '\x7f',
        "Space" => ' ',
        "backslash" => '\\',
        _ => spec.chars().next().unwrap_or(' '),
    };
    match (mods, code) {
        (1, '\x1b') => b"\x1b[27u".into(),
        (1, c) => c.to_string().into(),
        (_, c) => format!("\x1b[{};{mods}u", c as u32).into(),
    }
}

#[derive(Default, Serialize)]
pub struct Outcome {
    pub name: String,
    pub ok: bool,
    pub steps: usize,
    pub ms: f64,
    pub cpu_ms: f64,
    pub costs: Costs,
    /// The steps that took a quarter of a second and more, as `LINE STEP` and their ms.
    pub slow: Vec<(String, f64)>,
    /// The expects that held, but only after their own number of seconds.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub late: Vec<String>,
    #[serde(rename = "failing_line", skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(rename = "failing_step", skip_serializing_if = "String::is_empty")]
    pub step: String,
    #[serde(rename = "message", skip_serializing_if = "String::is_empty")]
    pub msg: String,
    #[serde(skip_serializing_if = "Keys::is_empty")]
    pub state: Keys,
    #[serde(rename = "daemon_stderr", skip_serializing_if = "String::is_empty")]
    pub stderr: String,
    #[serde(rename = "daemon_died", skip_serializing_if = "std::ops::Not::not")]
    pub crashed: bool,
    #[serde(skip)]
    pub failure: Option<Failure>,
}

/// Where a workflow's time goes: how often each part ran and its milliseconds, for tmp/test.json.
pub type Costs = std::collections::BTreeMap<&'static str, (usize, f64)>;
static COSTS: std::sync::Mutex<Costs> = std::sync::Mutex::new(Costs::new());

pub fn timed<T>(part: &'static str, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let done = work();
    let mut costs = COSTS.lock().unwrap();
    let c = costs.entry(part).or_default();
    *c = (c.0 + 1, c.1 + ms_since(start));
    done
}

/// Processor time so far, in ms, of this runner and of what it started and has seen the end of.
pub fn cpu_ms() -> f64 {
    [libc::RUSAGE_SELF, libc::RUSAGE_CHILDREN].into_iter().map(|who| {
        // SAFETY: getrusage fills the plain data it is given.
        let r = unsafe {
            let mut r: libc::rusage = std::mem::zeroed();
            libc::getrusage(who, &mut r);
            r
        };
        let ms = |t: libc::timeval| t.tv_sec as f64 * 1000.0 + t.tv_usec as f64 / 1000.0;
        ms(r.ru_utime) + ms(r.ru_stime)
    }).sum()
}

pub fn costs() -> Costs {
    COSTS.lock().unwrap().clone()
}

/// Milliseconds since `t`, to the microsecond.
pub fn ms_since(t: Instant) -> f64 {
    t.elapsed().as_micros() as f64 / 1000.0
}

/// Run a workflow against a daemon.
pub fn run(wf: &Workflow, d: &Daemon) -> Outcome {
    let start = Instant::now();
    let mut res = Outcome { name: wf.name.clone(), ok: true, ..Default::default() };
    let mut trail: Vec<String> = Vec::new();
    for st in &wf.steps {
        res.steps += 1;
        let part = match &*st.arg(0) {
            "sleep" => "sleep",
            "advance" => "advance",
            w if w.starts_with("expect") || w.starts_with("within@") => "expect",
            "restart" | "crash" => "restart",
            "phrun" => "phrun",
            "term" => "term",
            _ => "step",
        };
        let began = Instant::now();
        let own = own_patience(d, st);
        let done = timed(part, || do_step(d, st));
        let took = began.elapsed();
        if let Some(own) = own.filter(|own| done.is_ok() && took > *own) {
            res.late.push(format!("line {}, {:.1} s for {}", st.line, took.as_secs_f64(), own.as_secs_f64()));
        }
        let done = done.and_then(|()| timed("guards", || {
            let mut faded = 0;
            let check = |s: &Snap| {
                let bad = Some(invariants(s)).filter(|b| !b.is_empty()).unwrap_or_else(|| d.drawn_invariants(s));
                // In cells the light of the focus fades over for 0.2 s, after nearly every step.
                if faded < 400 && bad.iter().any(|b| b.ends_with(NO_FOCUS)) {
                    let ms = if faded == 0 { 200 } else { 50 };
                    faded += ms;
                    let _ = d.advance(ms);
                }
                bad
            };
            settle(d, check).map_err(|bad| format!("invariant broken after this step: {bad}"))
        }));
        if ms_since(began) >= 250.0 {
            res.slow.push((format!("{} {}", st.line, st.text.chars().take(80).collect::<String>()), ms_since(began)));
        }
        if part != "advance" {
            d.ahead.store(0, Ordering::SeqCst);
        }
        if let Err(msg) = done {
            let mut m = d.snap().map_or(Keys::new(), |s| flat(d, &s));
            // And the screen of the client a term step names (`termkeys T ...`).
            d.term_keys(&format!("{} {}.", st.text, st.arg(1)), &mut m);
            (res.ok, res.line, res.step, res.msg) = (false, Some(st.line), st.text.clone(), msg.clone());
            res.state = relevant(m, st);
            let trail = trail.split_off(trail.len().saturating_sub(6));
            res.failure = Some(Failure { workflow: wf.name.clone(), step: st.clone(), msg, state: res.state.clone(), trail });
            break;
        }
        trail.push(format!("{}: {}", st.line, st.text));
    }
    if !d.alive() {
        res.crashed = true;
        res.stderr = format!("{}\n[the daemon ended: {}]", d.stderr(2000), d.proc().how());
    }
    res.ms = ms_since(start);
    res
}

fn flat(d: &Daemon, s: &Snap) -> Keys {
    let mut m = flatten(s);
    m.extend(d.extra.lock().unwrap().clone());
    d.stream_keys(&mut m);
    m
}

/// How long an expect, and the invariants after a step, wait for the state.
/// It costs a passing workflow nothing, since a check ends as soon as it
/// holds. 2 s was too little with five programs waiting for each processor
/// (a setup script of phfake calls took longer, n03 and others failed).
/// Speed is the bench's to judge.
// A step goes on as soon as it is true, so this costs time only where something is wrong. At the low priority of a whole suite the
// start of one program can take longer than 5 s, which it was.
pub const PATIENCE: Duration = Duration::from_secs(15);

/// Check the state until nothing is wrong, or say what still is after PATIENCE.
pub fn settle(d: &Daemon, check: impl FnMut(&Snap) -> Vec<String>) -> Result<(), String> {
    settle_for(d, PATIENCE, check)
}

pub fn settle_for(d: &Daemon, patience: Duration, mut check: impl FnMut(&Snap) -> Vec<String>) -> Result<(), String> {
    let began = Instant::now();
    let deadline = began + patience;
    let (mut wait, mut said) = (1, false);
    loop {
        // Judged by a look that began after the deadline: on a busy machine
        // one look can take that long, and show how it was at its start.
        let last = Instant::now() > deadline;
        let s = d.snap().map_err(|e| format!("cannot read state: {e}"))?;
        let bad = check(&s);
        if bad.is_empty() {
            return Ok(());
        }
        if last {
            return Err(bad.join("; "));
        }
        // Somebody sits there and waits for the first wave of `make fast`: a red one is known long before its patience is over.
        if !said && began.elapsed() > Duration::from_secs(5) && std::env::var_os("FAST_SAYS").is_some() {
            said = true;
            let name = d.dir.rsplit('/').next().and_then(|n| n.rsplit_once('-')).map_or("", |n| n.0);
            println!("WAITS {name:<33} {}", bad[0].lines().next().unwrap_or("").chars().take(200).collect::<String>());
        }
        // Soon at first, then less often: a look costs the daemon and us half a millisecond.
        sleep_ms(wait);
        let most = if began.elapsed() < Duration::from_millis(500) { 16 } else { 50 };
        wait = (wait * 2).min(most);
    }
}

/// The keys worth showing when this step fails.
fn relevant(m: Keys, st: &Step) -> Keys {
    let focus = m.get("focus").cloned().unwrap_or_default();
    let words = format!(" {} ", st.text);
    let keep = |k: &str| {
        if k.contains(".sgr.") && !st.text.contains(k) {
            return false;
        }
        let Some((pane, _)) = k.split_once('.') else { return true };
        pane == "tab" || words.contains(&format!(" {pane}")) || st.text.contains(&format!("{pane}.")) || pane == focus
    };
    m.into_iter().filter(|(k, _)| keep(k)).collect()
}

fn argv(d: &Daemon, mut w: Vec<String>) -> Vec<String> {
    if let Some(prog) = w.first_mut() {
        if prog == "fake" {
            *prog = d.fake.clone();
        } else if let Some(name) = prog.strip_prefix("fake:") {
            *prog = format!("{}/{name}", fake_bin(&d.fake)); // phfake under another name: fake:claude
        }
    }
    w
}

fn send(d: &Daemon, r: Req) -> Result<(), String> {
    let rep = d.request(&r);
    if rep.ok { Ok(()) } else { Err(format!("command {} failed: {}", r.op, rep.err)) }
}

/// Stop the daemon one way or the other and check that the layout comes back.
fn same_after(d: &Daemon, stop: fn(&Daemon) -> Result<(), String>, what: &str) -> Result<(), String> {
    let before = d.snap().unwrap_or_default();
    stop(d).map_err(|e| format!("restart failed: {e}"))?;
    settle(d, |s| same_layout(&before, s)).map_err(|bad| format!("after {what} and restore the layout differs: {bad}"))
}

fn do_step(d: &Daemon, st: &Step) -> Result<(), String> {
    let word = st.arg(0);
    let (a1, a2, a3) = (st.arg(1), st.arg(2), st.arg(3));
    let (n1, n2) = (st.num(1), st.num(2));
    let what = if word.starts_with("expect@") || word.starts_with("within@") { "expect" } else { &word };
    match what {
        "size" => send(d, Req { cols: n1, rows: n2, ..op("ui-size") }),
        "newtab" => send(d, Req { name: &a1, argv: argv(d, st.args(2)), ..op("newtab") }),
        "split" => send(d, Req { pane: &a1, data: a2.into(), name: &a3, argv: argv(d, st.args(4)), ..op("split") }),
        "kill" => send(d, Req { pane: &a1, ..op("kill") }),
        "focus" => send(d, Req { pane: &a1, ..op("focus") }),
        "tab" if a1.starts_with(['+', '-']) => send(d, Req { b: n1, ..op("tab") }),
        "tab" => send(d, Req { a: n1, ..op("tab") }),
        "attach" | "detach" => send(d, op(what)),
        "reattach" => {
            send(d, op("detach"))?;
            send(d, op("attach"))?;
            let rep = d.request(&Req { a: 1, ..op("state") });
            let s: Snap = serde_json::from_str(&rep.text).map_err(|e| format!("cannot read state: {e} {}", rep.err))?;
            match s.tabs.iter().flat_map(|t| &t.panes).find(|p| p.redraw != "same") {
                Some(p) => Err(format!("after reattach pane {} does not redraw the same: {}", p.name, p.redraw)),
                None => Ok(()),
            }
        }
        "keys" => send(d, Req { data: st.args(1).iter().flat_map(|k| outer_key(k)).collect(), ..op("input") }),
        "outer" => send(d, Req { data: st.raw(1).into(), ..op("input") }),
        "paste" => send(d, Req { data: [b"\x1b[200~", st.raw(1), b"\x1b[201~"].concat(), ..op("input") }),
        "say" => send(d, Req { pane: &a1, data: (st.args(2).join(" ") + "\r").into(), ..op("send") }),
        "type" => send(d, Req { pane: &a1, data: st.raw(2).into(), ..op("send") }),
        "restart" if a1 == "runs" => d.restart(),
        "crash" if a1 == "runs" => d.crash(),
        "restart" => same_after(d, Daemon::restart, "a clean stop"),
        "crash" => same_after(d, Daemon::crash, "crash"),
        // All at once: a daemon may read it at any moment.
        "write" => {
            let to = format!("{}/{a1}", d.dir);
            ph_tools::mkdir_all(to.rsplit_once('/').map_or("", |t| t.0), 0o700);
            write_file(&format!("{to}.new"), &[st.raw(2), b"\n"].concat(), 0o600).and_then(|_| std::fs::rename(format!("{to}.new"), to)).map_err(|e| e.to_string())
        }
        "client" => d.client(&a1),
        "signal" => {
            let s = d.snap().unwrap_or_default();
            match flat(d, &s).get(&format!("{a1}.pid")).map_or(0, |p| atoi(p)) {
                0 => Err(format!("the state gives no pid for pane {a1}")),
                pid => kill(pid as i32, n2 as i32),
            }
        }
        "gone" => {
            let pid = d.pids.lock().unwrap().get(&a1).copied();
            let pid = pid.ok_or_else(|| format!("the state never gave a pid for pane {a1}"))?;
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                let ps = proc_state(pid);
                if ps.is_empty() {
                    return Ok(());
                }
                if Instant::now() > deadline {
                    return Err(format!("process {pid} of pane {a1} still exists 3 s later (ps stat {ps:?})"));
                }
                sleep_ms(20);
            }
        }
        "history" => {
            let rep = d.request(&Req { pane: &a1, history: true, ..op("read") });
            if !rep.ok {
                return Err(format!("command read failed: {}", rep.err));
            }
            let f = flood_lines(&rep.text);
            let t = rep.text;
            let mut extra = d.extra.lock().unwrap();
            extra.insert(format!("{a1}.hist.bytes"), t.len().to_string());
            extra.insert(format!("{a1}.hist.lines"), (t.trim_end_matches('\n').matches('\n').count() + 1).to_string());
            extra.insert(format!("{a1}.hist.gaps"), f.gaps.to_string());
            extra.insert(format!("{a1}.hist.first"), f.first.to_string());
            extra.insert(format!("{a1}.hist.last"), f.last.to_string());
            extra.insert(format!("{a1}.hist"), t);
            Ok(())
        }
        "readlog" => {
            let log = lossy(&std::fs::read(&d.log).unwrap_or_default());
            let mut extra = d.extra.lock().unwrap();
            extra.insert("log.lines".into(), log.matches('\n').count().to_string());
            extra.insert("log".into(), log);
            Ok(())
        }
        "buffer" => {
            let rep = d.request(&op("get-buffer"));
            if !rep.ok {
                return Err(format!("command get-buffer failed: {}", rep.err));
            }
            d.extra.lock().unwrap().insert("buffer".into(), rep.text);
            Ok(())
        }
        "move" => send(d, Req { pane: &a1, tab: n2, dir: &a3, ..op("move-pane") }),
        "movetab" => send(d, Req { tab: n1, to: n2, ..op("move-tab") }),
        "stream" => d.open_stream(&a1, &a2, (a3 != "stall").then(|| Duration::from_millis(st.num(3).max(0) as u64))),
        "responsive" => {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(1) {
                let t0 = Instant::now();
                let rep = d.request(&op("state"));
                let took = ms_since(t0);
                if !rep.ok || took > n1 as f64 {
                    return Err(format!("a state request took {took:.0}ms (limit {n1}ms), reply ok={} {}", rep.ok, rep.err));
                }
                sleep_ms(20);
            }
            Ok(())
        }
        "term" | "samescreen" | "termkeys" | "termraw" | "termpaste" | "termsize" | "termkill" | "termwait" | "termclose" | "phrun" | "phbg" => d.term_step(st),
        "tmuxcopy" => d.tmux_copy(&a1, n2, st.num(3), &st.arg(4), &st.args(5)),
        // The daemon goes from one thing that is due to the next, however far it is sent, so nothing in between is lost or out of
        // its order. What a client got is dated to the end of a slice, so the last 10 s go in small ones, and the last 2 s in
        // smaller ones. Before that 10 minutes go at once: each slice is a request that every window answers.
        "advance" => {
            d.ahead.store(n1, Ordering::SeqCst);
            // At its end the daemon's clock is `n1` further than at its beginning, however long it took: on a busy Mac
            // the time for the slices had made an age a minute more.
            let (began, mut sent) = (Instant::now(), 0);
            loop {
                let left = n1 - sent - began.elapsed().as_millis() as i64;
                if left <= 0 {
                    return Ok(());
                }
                let slice = if left > 10_500 { (left - 10_000).min(600_000) } else if left > 2500 { 500 } else { left.min(100) };
                d.advance(slice as u64)?;
                sent += slice;
            }
        }
        "sleep" => {
            sleep_ms(n1.max(0) as u64);
            Ok(())
        }
        "expect" => expect(d, st),
        _ => Err(format!("unknown step {word}")),
    }
}

/// `KEY=VALUE` in its parts: the first operator of this list found in the
/// word, not the leftmost one.
fn condition(e: &str) -> Option<(String, &'static str, String)> {
    ["!~=", "~=", "<=", ">=", "="].into_iter().find_map(|op| {
        let i = e.find(op).filter(|i| *i > 0)?;
        Some((e[..i].to_string(), op, e[i + op.len()..].to_string()))
    })
}

/// What the number of an expect@N or a within@N leaves, 5 s for an advance, and nothing for any other step.
fn own_patience(d: &Daemon, st: &Step) -> Option<Duration> {
    let word = st.arg(0);
    if word == "advance" {
        return Some(Duration::from_secs(5));
    }
    let secs = atoi(word.strip_prefix("expect@").or(word.strip_prefix("within@"))?);
    // What an advance took of it is gone, but for the five seconds that a program may need to start.
    Some(Duration::from_millis((secs * 1000 - d.ahead.load(Ordering::SeqCst)).max(secs.min(5) * 1000) as u64))
}

fn expect(d: &Daemon, st: &Step) -> Result<(), String> {
    let own = own_patience(d, st).unwrap_or(PATIENCE);
    let patience = if st.arg(0).starts_with("within@") { own } else { own.max(PATIENCE) };
    let want: Vec<(String, &str, String)> = st.args(1).into_iter().filter_map(|e| condition(&e)).collect();
    settle_for(d, patience, |s| {
        let mut m = flat(d, s);
        d.term_keys(&st.text, &mut m);
        for file in ["banners", "notify.jsonl", "awake", "auto/runs.jsonl", "mandate-ledger.md", "phantom/rules.md", "phantom/tasks.md"].into_iter().filter(|f| st.text.contains(f)) {
            let text = lossy(&std::fs::read(format!("{}/{file}", d.dir)).unwrap_or_default());
            m.insert(format!("{file}.lines"), text.matches('\n').count().to_string());
            m.insert(format!("{file}.last"), text.lines().last().unwrap_or_default().to_string());
            m.insert(file.into(), text);
        }
        // What phfake was told in its system prompt.
        for (file, ..) in want.iter().filter(|w| w.0.starts_with("told-")) {
            m.insert(file.clone(), lossy(&std::fs::read(format!("{}/{file}", d.dir)).unwrap_or_default()));
        }
        if st.text.contains("daemon.") {
            m.insert("daemon.rss_mb".into(), format!("{:.0}", rss_mb(d.pid())));
        }
        let mut bad = Vec::new();
        let mut screens = String::new();
        for (key, op, value) in &want {
            // $KEY is another key's value: what tmux copied
            let value = value.strip_prefix('$').and_then(|k| m.get(k)).unwrap_or(value);
            let got = m.get(key);
            let num = |s: &str| s.parse::<f64>().unwrap_or(0.0);
            let ok = got.is_some_and(|got| match *op {
                "=" => got == value,
                "~=" => got.contains(value.as_str()),
                "!~=" => !got.contains(value.as_str()),
                "<=" => !got.is_empty() && num(got) <= num(value),
                _ => !got.is_empty() && num(got) >= num(value),
            });
            if !ok {
                let got = match got {
                    None => "(no such key)",
                    // With the message, so that it is what was judged, and in every log.
                    Some(got) if [".text", ".hist", ".screen"].iter().any(|k| key.ends_with(k)) => {
                        let shown = format!("\n    {key} =\n      | {}", last_lines(got, 60).replace('\n', "\n      | "));
                        if !screens.contains(&shown) {
                            screens += &shown;
                        }
                        "(screen below)"
                    }
                    Some(got) => got,
                };
                bad.push(format!("expected {key}{op}{}, got {}", quote(value.as_bytes()), quote_max(got, 200)));
            }
        }
        if let Some(last) = bad.last_mut() {
            *last += &screens;
        }
        bad
    })
}

pub fn same_layout(a: &Snap, b: &Snap) -> Vec<String> {
    let layout = |s: &Snap| {
        let mut out = Vec::new();
        let phantom = |s: &Snap| s.tabs.iter().position(|t| t.panes.iter().any(|p| p.name == "phantom"));
        for (i, t) in s.tabs.iter().enumerate() {
            // ph opens the phantom by itself at a start, in a tab at the end, and that may be quicker than this look.
            if phantom(s) == Some(i) && phantom(a).is_none() {
                continue;
            }
            // A page over a pane does not come back.
            for p in t.panes.iter().filter(|p| p.over.is_empty()) {
                // One that a page had the whole window over has its place again.
                if a.tabs.iter().any(|t| large(t) == Some(&p.name)) {
                    out.push(format!("tab {} pane {}", i + 1, p.name));
                    continue;
                }
                out.push(format!("tab {} pane {} {}x{} at {},{}", i + 1, p.name, p.w, p.h, p.x, p.y));
            }
        }
        // A popup does not come back, and the focus with it, and neither does a page.
        if a.popup.is_none() && !a.tabs.iter().flat_map(|t| &t.panes).any(|p| p.name == a.focus && !p.over.is_empty()) {
            out.push(format!("focus {}", s.focus));
        }
        out.join(", ")
    };
    let (x, y) = (layout(a), layout(b));
    if x == y { Vec::new() } else { vec![format!("before [{x}], after [{y}]")] }
}

// Runs of automations: the clock, the pane a run gets, and what happens at its
// end. Not here: what an automation is, its schedule and the record of its runs
// (src/auto.rs), and the `ph auto` command (src/auto/cli.rs).
use super::{Core, Dir};
use super::children::NEEDS;
use super::mac::{Held, caffeinate, let_go};
use super::views::What;
use crate::state::State;
use crate::agents::Session;
use crate::auto::{self, Auto, Run, Trigger};
use crate::layout::PaneId;
use crate::{pty, temp};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use crate::clock::Instant;
use std::time::{Duration, SystemTime};

/// The tab they are in, made when it is needed.
const TAB: &str = "auto";
/// What is this much late was missed, in seconds. We look once a minute.
const LATE: i64 = 120;
/// An agent often goes on by itself at once: only then is its turn the last.
const SETTLE: Duration = Duration::from_secs(2);
/// After a program has ended, for its last output to arrive.
const LAST_WORDS: Duration = Duration::from_millis(200);
/// A `skip-if` is a cheap look. One that hangs must not keep the run away.
const CHECK: Duration = Duration::from_secs(60);
/// How often we look while a test says what time it is.
const FAKED: Duration = Duration::from_millis(200);

/// Behind the name of a run's pane that another is about to replace.
const BEFORE: &str = "-before";

/// What an agent is told whose run was cut off. Its session alone would come back
/// and wait for somebody to type.
const GO_ON: &str = "ph was stopped while you worked on this, and has just started you again. See what is done already, then go on and finish it.";
/// And one that he continues without a word.
const FINISH: &str = "This run stopped before its end. See what is done already, then go on and finish it.";
/// Behind what he says to it: what a run said of itself holds until it says something else.
const AGAIN: &str = "(This continues the run of an automation. If it wrote $PH_RUN_DIR/outcome before, write that file again at the end.)";

/// A run in a pane, while it goes on.
pub(super) struct Live {
    run: Run,
    /// What keeps the Mac awake for it.
    awake: Option<Held>,
    deadline: Option<(Instant, u64)>,
    /// When it is over, unless its agent goes on before that, and how its
    /// program ended, if that is why.
    over: Option<Instant>,
    exit: Option<String>,
    /// When it was given its pane, by the clock of the files: what it said before is old.
    since: SystemTime,
}

impl Live {
    fn new(run: Run, pid: i32, limit: Option<u64>) -> Option<Box<Live>> {
        Some(Box::new(Live { run, awake: caffeinate(&["-i", "-w", &pid.to_string()]), deadline: limit.map(|s| (Instant::now() + Duration::from_secs(s), s)), over: None, exit: None, since: SystemTime::now() }))
    }

    fn has_said(&self, dir: &str) -> bool {
        let at = std::fs::metadata(format!("{}/outcome", auto::folder(dir, &self.run.run_id))).and_then(|m| m.modified());
        at.is_ok_and(|t| t >= self.since) && auto::said(dir, &self.run.run_id).is_some()
    }
}

/// Why a run ended that took too long, before the time.
const OVER_TIME: &str = "it was over its time limit of";

/// A run whose `skip-if` is being asked.
pub(super) struct Check {
    pid: i32,
    auto: Auto,
    run: Run,
    until: Instant,
}

impl Core {
    // ---- the clock ----

    /// At the start of the daemon: go on with the runs that the last one was
    /// stopped in, each once and once more after he has continued it, and look what is due.
    pub fn begin_auto(&mut self) {
        let Some(dir) = self.dir() else { return };
        let states = auto::states(&dir);
        for mut r in auto::runs(&dir).into_iter().filter(Run::going) {
            let again = auto::read(&dir, &r.name).ok().filter(|a| a.resume && (r.resumed_from.is_empty() || !r.trail.is_empty()) && !states.get(&r.name).is_some_and(|s| s.paused));
            (r.end, r.outcome) = (Some(auto::now()), auto::INTERRUPTED.into());
            r.reason = format!("ph was stopped while it ran{}", if again.is_some() { ", and has started it again" } else { "" });
            self.record(&dir, &r);
            if let Some(a) = again {
                let _ = self.start_run(&dir, a, r.trigger, r.scheduled_at, Some(&r.run_id));
            }
        }
        self.auto_due = Some(Instant::now());
    }

    pub(super) fn runs_due(&self) -> Option<Instant> {
        let of = |l: &Live| [l.over, l.deadline.map(|d| d.0)];
        self.panes.values().filter_map(|p| p.run.as_deref()).flat_map(of).flatten().chain(self.checks.iter().map(|c| c.until)).chain(self.auto_due).min()
    }

    pub(super) fn tick_runs(&mut self, now: Instant) {
        let ripe = |t: Option<Instant>| t.is_some_and(|t| now >= t);
        let over: Vec<PaneId> = self.panes.values().filter(|p| p.run.as_ref().is_some_and(|l| ripe(l.over))).map(|p| p.id).collect();
        for id in over {
            self.run_over(id);
        }
        let late: Vec<(PaneId, u64)> = self.panes.values().filter_map(|p| Some((p.id, p.run.as_ref()?.deadline.filter(|d| now >= d.0)?.1))).collect();
        for (id, limit) in late {
            let why = format!("{OVER_TIME} {}", if limit % 60 == 0 { format!("{} min", limit / 60) } else { format!("{limit} s") });
            self.end_run(id, None, &why);
            self.discard(id);
            self.save();
        }
        for c in self.checks.extract_if(.., |c| now >= c.until).collect::<Vec<_>>() {
            pty::kill_group(c.pid, libc::SIGKILL);
            self.open_first(c.auto, c.run);
        }
        if ripe(self.auto_due) {
            self.look_at_clock();
        }
    }

    /// Start what is due. Only with the wall clock, once a minute: a Mac that has
    /// slept, or was off, is then only one on which much time has gone by.
    fn look_at_clock(&mut self) {
        self.auto_due = None;
        let Some(dir) = self.dir() else { return };
        // An agent that never says its state ends its run by what it wrote.
        for p in self.panes.values_mut().filter(|p| p.state == State::None) {
            if let Some(l) = p.run.as_mut().filter(|l| !l.run.agent.is_empty() && l.over.is_none() && l.has_said(&dir)) {
                l.over = Some(Instant::now() + SETTLE);
            }
        }
        // A crash loses at most a minute of what a run printed.
        self.panes.keys().for_each(|id| self.keep_log(*id));
        let names = auto::names(&dir);
        if names.is_empty() {
            return; // nothing to look at, until one is added
        }
        let now = auto::now();
        let was = auto::states(&dir);
        let mut states = was.clone();
        states.retain(|n, _| names.contains(n));
        let mut due = Vec::new();
        for n in names {
            let a = auto::read(&dir, &n);
            let s = states.entry(n.clone()).or_default();
            // One that cannot be read just now is due when it was before.
            let when = a.as_ref().map_or(s.when.clone(), |a| a.when.clone());
            if s.when != when || s.seen > now + 3600 {
                (s.when, s.seen) = (when, now);
            }
            let Some(times) = auto::when::When::new(&s.when).ok().filter(|_| !s.paused).map(|w| w.between(s.seen, now)).filter(|t| !t.is_empty()) else { continue };
            s.seen = now;
            due.push((n, a, times));
        }
        // Noted before anything starts. If it cannot be, nothing does, or it
        // would start again every minute.
        match if states == was { Ok(()) } else { auto::save(&dir, &states) } {
            Ok(()) => due.into_iter().for_each(|(n, a, times)| self.is_due(&dir, &n, a, &times, now)),
            Err(e) => eprintln!("ph: no automation is started: {e}"),
        }
        let next = if auto::faked().is_some() { FAKED } else { Duration::from_secs(60 - now.rem_euclid(60) as u64) };
        self.auto_due = Some(Instant::now() + next);
    }

    /// The times one was due since we last looked: each that is long past was
    /// missed, and one run makes up for all of them.
    fn is_due(&mut self, dir: &str, name: &str, a: Result<Auto, String>, times: &[i64], now: i64) {
        let line = |t: i64, outcome: &str, reason: &str| {
            let a = a.as_ref().ok();
            let of = |f: fn(&Auto) -> &String| a.map(f).cloned().unwrap_or_default();
            Run { name: name.into(), scheduled_at: Some(t), outcome: outcome.into(), reason: reason.into(), agent: of(|a| &a.agent), model: of(|a| &a.model), folder: of(|a| &a.folder), ..Default::default() }
        };
        let missed = times.iter().filter(|t| now - **t > LATE).count();
        for t in &times[..missed] {
            self.record(dir, &line(*t, auto::MISSED, "the Mac slept or ph was not running"));
        }
        let last = times[times.len() - 1];
        if let Some(since) = self.going(name) {
            if missed < times.len() {
                self.record(dir, &line(last, auto::SKIPPED, &format!("the run from {} still goes on", auto::stamp(since, c"%Y-%m-%d %H:%M"))));
            }
            return;
        }
        match &a {
            Err(e) => {
                let r = line(last, "failed", e);
                self.record(dir, &r);
            }
            Ok(a) => {
                if missed > 0 {
                    self.auto_row(&line(last, auto::MISSED, ""), format!("missed {}, runs now", if missed == 1 { "once".into() } else { format!("{missed} times") }));
                }
                let _ = self.start_run(dir, a.clone(), Trigger::Clock, Some(last), None);
            }
        }
    }

    /// The pane of a run that goes on.
    pub(super) fn pane_of(&self, run_id: &str) -> Option<PaneId> {
        self.panes.values().find(|p| p.run.as_ref().is_some_and(|l| l.run.run_id == run_id)).map(|p| p.id)
    }

    /// Since when a run of it goes on, if one does.
    fn going(&self, name: &str) -> Option<i64> {
        self.panes.values().filter_map(|p| Some(&p.run.as_ref()?.run)).chain(self.checks.iter().map(|c| &c.run)).find(|r| r.name == name).and_then(|r| r.start)
    }

    fn record(&mut self, dir: &str, r: &Run) {
        (self.autos.read, self.dirty) = (false, true);
        if let Err(e) = auto::record(dir, r) {
            eprintln!("ph: {e}");
        }
    }

    // ---- a run ----

    /// Begin a run, also `again` for one that was cut off. Returns its id.
    fn start_run(&mut self, dir: &str, a: Auto, trigger: Trigger, scheduled_at: Option<i64>, again: Option<&str>) -> Result<String, String> {
        let id = auto::begin(dir, &a.name).inspect_err(|e| eprintln!("ph: {e}"))?;
        let own = auto::folder(dir, &id);
        let mut run = Run { run_id: id.clone(), name: a.name.clone(), trigger, scheduled_at, start: Some(auto::now()), agent: a.agent.clone(), model: a.model.clone(), folder: a.folder.clone(), log: format!("{own}/log"), resumed_from: again.unwrap_or_default().into(), ..Default::default() };
        self.record(dir, &run);
        // Only a session with something in it can be resumed; else from the start.
        let session = again.and_then(|r| auto::session(dir, r)).filter(|s| !s.transcripts().is_empty());
        if session.is_some() {
            self.open_run(a, run, session, GO_ON);
            return Ok(id);
        }
        if a.skip_if.is_empty() {
            self.open_first(a, run);
            return Ok(id);
        }
        use std::os::unix::process::CommandExt;
        let out = || std::fs::File::create(&run.log);
        let mut cmd = std::process::Command::new("/bin/sh");
        cmd.args(["-c", &a.skip_if]).current_dir(&a.folder).envs(env(dir, &run)).process_group(0).stdin(std::process::Stdio::null());
        crate::pty::take_signals(&mut cmd);
        let child = out().and_then(|o| Ok((o.try_clone()?, o))).and_then(|(o, e)| cmd.stdout(o).stderr(e).spawn());
        match child {
            // Its end is told to the core like that of any program (`checked`).
            Ok(c) => {
                self.checks.push(Check { pid: c.id() as i32, auto: a, run, until: Instant::now() + CHECK });
                Ok(id)
            }
            Err(e) => {
                auto::end(dir, &mut run, None, &format!("cannot run its skip-if: {e}"));
                self.record(dir, &run);
                Err(run.reason)
            }
        }
    }

    /// A program ended: was it a `skip-if`? With 0 there is nothing to do.
    pub(super) fn checked(&mut self, pid: i32, status: &str) -> bool {
        let Some(i) = self.checks.iter().position(|c| c.pid == pid) else { return false };
        let mut c = self.checks.remove(i);
        if status != "0" {
            self.open_first(c.auto, c.run);
        } else if let Some(dir) = self.dir() {
            (c.run.end, c.run.outcome) = (Some(auto::now()), "nothing-to-do".into());
            self.record(&dir, &c.run);
            let _ = auto::keep(&dir, &c.run, &c.auto.skip_if, None);
        }
        true
    }

    fn open_first(&mut self, a: Auto, run: Run) {
        let asked = if a.cmd.is_empty() { a.prompt.clone() } else { a.cmd.clone() };
        self.open_run(a, run, None, &asked);
    }

    /// Give a run its pane, or say in the ledger why it has none.
    fn open_run(&mut self, a: Auto, mut run: Run, session: Option<Session>, asked: &str) {
        let Some(dir) = self.dir() else { return };
        if let Err(e) = self.run_pane(&dir, &a, &run, session.as_ref(), asked) {
            auto::end(&dir, &mut run, None, &e);
            self.record(&dir, &run);
        }
        if let Err(e) = auto::keep(&dir, &run, asked, session.as_ref()) {
            eprintln!("ph: {e}");
        }
    }

    fn run_pane(&mut self, dir: &str, a: &Auto, run: &Run, session: Option<&Session>, asked: &str) -> Result<(), String> {
        // The pane of the last run stayed for him to read. Not if he is at it,
        // its agent has gone on, or he has put it somewhere else.
        let old = self.panes.values().filter(|p| p.auto == a.name && p.run.is_none() && !matches!(p.state, State::Working | State::Blocked));
        // One with the conversation that goes on goes in any case, or there would be two of it.
        let same = |id: &PaneId| session.is_some_and(|s| self.panes[id].agent.as_ref().is_some_and(|a| a.id == s.id));
        let old: Vec<PaneId> = old.map(|p| p.id).filter(|id| same(id) || Some(*id) != self.focus() && self.tab_of(*id).is_some_and(|t| self.tabs[t].name == TAB)).collect();
        // The shell leaves with the program, and so says how that ended.
        let line = if a.cmd.is_empty() {
            let file = format!("{}/prompt", auto::folder(dir, &run.run_id));
            std::fs::write(&file, temp::argument(asked)).map_err(|e| format!("cannot write {file}: {e}"))?;
            temp::command(&session.map_or(a.agent.clone(), Session::back), &a.agent, &a.model, &file) + &crate::told::typed(&a.agent, true, false)
        } else {
            a.cmd.clone()
        } + "; exit\r";
        // The old one gives up its name now but goes only when the new one is there,
        // or the tab would go with it and come back with another number.
        for id in &old {
            self.panes.entry(*id).and_modify(|p| p.name += BEFORE);
        }
        let mut name = a.name.clone();
        while self.panes.values().any(|p| p.name == name) {
            name.push('_');
        }
        // Beside the widest one there; in another such tab once they get small.
        let room = |id: &PaneId, r: &crate::layout::Rect| r.w >= 80 || r.h >= 16 || old.contains(id);
        let at = (0..self.tabs.len()).filter(|t| self.tabs[*t].name == TAB).flat_map(|t| self.tab_boxes(t)).filter(|(id, r)| room(id, r)).max_by_key(|(_, r)| r.w * r.h);
        let was = self.view();
        let env = env(dir, run);
        let beside = at.and_then(|(at, r)| self.open(Some(at), if r.w >= 80 { Dir::H } else { Dir::V }, &name, Vec::new(), &a.folder, &env).ok());
        let id = match beside {
            Some(id) => id,
            None => {
                let id = self.open(None, Dir::H, &name, Vec::new(), &a.folder, &env).inspect_err(|_| {
                    for id in &old {
                        self.panes.entry(*id).and_modify(|p| p.name.truncate(p.name.len() - BEFORE.len()));
                    }
                })?;
                self.tab_of(id).into_iter().for_each(|t| self.tabs[t].name = TAB.into());
                id
            }
        };
        self.view_again(was, id);
        old.into_iter().for_each(|id| self.discard(id));
        let Some(p) = self.panes.get_mut(&id) else { return Ok(()) };
        p.auto = a.name.clone();
        p.run = Live::new(run.clone(), p.pid, a.timeout);
        p.input.send(line.into_bytes());
        self.dirty = true;
        self.save(); // with the pid, or a daemon that dies now leaves it running
        Ok(())
    }

    /// Go on with a run that stopped short, in its own conversation.
    fn continue_run(&mut self, dir: &str, name: &str, answer: &str) -> Result<String, String> {
        let mut a = auto::read(dir, name)?;
        if self.going(name).is_some() {
            return Err(format!("a run of {name} goes on already; ph auto log {name} shows it"));
        }
        let mut run = auto::unfinished(&auto::runs(dir), name).last().map(|r| (*r).clone()).ok_or(format!("nothing of {name} is unfinished; ph auto log {name} lists its runs"))?;
        let own = auto::folder(dir, &run.run_id);
        let or = format!("ph auto run {name} starts from the beginning, ph auto dismiss {name} ends the matter");
        if run.agent.is_empty() {
            return Err(format!("{} was a command, which cannot go on where it stopped; {or}", run.run_id));
        }
        let session = auto::session(dir, &run.run_id).filter(|s| !s.transcripts().is_empty()).ok_or(format!("{} has no conversation to go on with; {or}", run.run_id))?;
        if let Some(p) = self.panes.values().find(|p| p.agent.as_ref().is_some_and(|s| s.id == session.id) && (p.auto != name || matches!(p.state, State::Working | State::Blocked))) {
            return Err(format!("its conversation is open in {}; answer it there", p.name));
        }
        // What it was asked and what it showed stay, under another name.
        for f in ["prompt", "log"] {
            let _ = std::fs::rename(format!("{own}/{f}"), format!("{own}/{f}-{}", run.trail.len() / 2 + 1));
        }
        (a.agent, a.model, a.folder) = (run.agent.clone(), run.model.clone(), run.folder.clone());
        a.cmd.clear();
        a.prompt = format!("{}\n\n{AGAIN}", if answer.is_empty() { FINISH } else { answer });
        run.then(auto::CONTINUED, answer);
        self.runs_on(dir, &mut run);
        let id = run.run_id.clone();
        let asked = a.prompt.clone();
        self.open_run(a, run, Some(session), &asked);
        Ok(id)
    }

    /// The line of a run that had ended is one that goes on again.
    fn runs_on(&mut self, dir: &str, run: &mut Run) {
        (run.end, run.exit, run.outcome, run.reason) = (None, None, String::new(), String::new());
        self.record(dir, run);
    }

    /// The agent of a run that stopped short works again, since somebody wrote in its pane:
    /// that is the run going on, and what comes of it counts.
    fn taken_up(&mut self, id: PaneId) {
        let at = |p: &super::Pane| Some((p.auto.clone(), p.agent.as_ref()?.id.clone(), p.pid));
        let Some((name, session, pid)) = self.panes.get(&id).filter(|p| !p.auto.is_empty() && p.run.is_none() && p.own.0 == State::Working).and_then(at) else { return };
        let Some(dir) = self.dir().filter(|_| self.going(&name).is_none()) else { return };
        let Some(mut run) = auto::unfinished(&auto::runs(&dir), &name).last().filter(|r| r.session == session).map(|r| (*r).clone()) else { return };
        run.then(auto::CONTINUED, "in its pane");
        self.runs_on(&dir, &mut run);
        // No time limit: he is there.
        self.panes.entry(id).and_modify(|p| p.run = Live::new(run, pid, None));
        self.save();
    }

    /// What the pane of a run that stopped short had in its environment, for when it comes back.
    pub(super) fn run_env(&self, name: &str) -> Vec<(&'static str, String)> {
        let Some(dir) = self.dir().filter(|_| !name.is_empty()) else { return Vec::new() };
        // One that went well has its name alone: its session is still one that nobody sits at.
        auto::unfinished(&auto::runs(&dir), name).last().map_or(vec![("PH_AUTO_NAME", name.into())], |r| env(&dir, r).into())
    }

    /// ph has found the session of its agent, which a crash must not lose.
    pub(super) fn run_session(&mut self, id: PaneId) {
        let Some(dir) = self.dir() else { return };
        let Some(p) = self.panes.get_mut(&id) else { return };
        let Some((l, s)) = p.run.as_mut().zip(p.agent.as_ref()) else { return };
        l.run.session = s.id.clone();
        let (run, s) = (l.run.clone(), s.clone());
        self.record(&dir, &run);
        let asked = std::fs::read_to_string(format!("{}/prompt", auto::folder(&dir, &run.run_id))).unwrap_or_default();
        if let Err(e) = auto::keep(&dir, &run, asked.trim_start(), Some(&s)) {
            eprintln!("ph: {e}");
        }
    }

    /// The agent has said something of its turn. The end of the turn is the end
    /// of the run, with nothing left behind it: an agent that he can type to
    /// does not exit.
    pub(super) fn run_turns(&mut self, id: PaneId) {
        self.taken_up(id);
        let Some(p) = self.panes.get_mut(&id) else { return };
        let (state, behind) = (p.own.0, p.behind);
        let Some(l) = p.run.as_mut().filter(|l| l.exit.is_none()) else { return };
        // Not idle: that is a turn he broke off, to tell it something else.
        let ended = behind == 0 && matches!(state, State::Done | State::Error);
        l.over = ended.then(|| l.over.unwrap_or(Instant::now() + SETTLE));
    }

    /// Its program ended: the run is over in a moment.
    pub(super) fn run_exits(&mut self, id: PaneId, status: &str) -> bool {
        let Some(p) = self.panes.get_mut(&id) else { return false };
        let Some(l) = p.run.as_mut() else { return false };
        (l.exit, l.over, l.deadline) = (Some(status.into()), Some(Instant::now() + LAST_WORDS), None);
        p.pid = 0; // reaped, so it may be another's soon
        true
    }

    fn run_over(&mut self, id: PaneId) {
        let Some(p) = self.panes.get(&id) else { return };
        let exit = p.run.as_ref().and_then(|l| l.exit.clone());
        let failed = p.state == State::Error && exit.is_none();
        let Some(r) = self.end_run(id, exit.as_deref(), if failed { "its agent failed" } else { "" }) else { return };
        // The end of a turn is told by the agent's state. This is for the others.
        let Some(exit) = exit else { return self.save() };
        if exit == "0" {
            self.discard(id);
        } else if let Some(p) = self.panes.get_mut(&id) {
            (p.exit, p.fg) = (exit.clone(), None);
            self.set_status(id, State::Error, "", &r.reason);
        }
        self.save();
        // Its pane has gone, or he would not hear of the end of a long command. One that stopped short is a row already.
        if exit == "0" && r.outcome == "ok" {
            self.auto_row(&r, "finished".into());
        }
    }

    /// The run in a pane is over, whatever becomes of the pane. `why` is for one
    /// that did not end by itself.
    pub(super) fn end_run(&mut self, id: PaneId, exit: Option<&str>, why: &str) -> Option<Run> {
        let dir = self.dir()?;
        self.keep_log(id);
        let p = self.panes.get_mut(&id)?;
        let mut l = p.run.take()?;
        let session = p.agent.clone();
        // It had come to its end and said how: nobody cut it short in the moment before that is noted.
        let why = if l.over.is_some() && p.state != State::Error && l.has_said(&dir) { "" } else { why };
        // It would wait for the pane's shell, which stays with an agent.
        l.awake.take().into_iter().for_each(let_go);
        auto::end(&dir, &mut l.run, exit, why);
        self.record(&dir, &l.run);
        let asked = std::fs::read_to_string(format!("{}/prompt", auto::folder(&dir, &l.run.run_id))).unwrap_or_default();
        if let Err(e) = auto::keep(&dir, &l.run, asked.trim_start(), session.as_ref()) {
            eprintln!("ph: {e}");
        }
        // Its turn or its program can have ended well, and whoever waits for all others would hear no more than that.
        // A bad exit is told by the pane's state.
        let silent = why.is_empty() && exit.is_none_or(|e| e == "0") || why.starts_with(OVER_TIME);
        if silent && ["blocked-on-owner", "failed"].contains(&l.run.outcome.as_str()) {
            self.event(id, NEEDS, format!("{} is {}", l.run.name, l.run.needs()));
        }
        let pane = self.name_of(Some(id));
        self.tell_feeds(&serde_json::json!({"event": "run", "name": l.run.name, "pane": pane, "run_id": l.run.run_id, "outcome": l.run.outcome}));
        Some(l.run)
    }

    /// Every run ends, for one reason.
    pub(super) fn end_runs(&mut self, why: &str) {
        let ids: Vec<PaneId> = self.panes.keys().copied().collect();
        ids.into_iter().for_each(|id| drop(self.end_run(id, None, why)));
        let Some(dir) = self.dir() else { return };
        for mut c in std::mem::take(&mut self.checks) {
            pty::kill_group(c.pid, libc::SIGKILL);
            auto::end(&dir, &mut c.run, None, why);
            self.record(&dir, &c.run);
        }
    }

    /// All that its pane has, as text. Not its raw output, in which an agent draws
    /// its screen again ten times a second: hours of that can be read by nobody.
    /// As much as a pane keeps, 5 MB of text, takes 20 ms.
    pub(super) fn keep_log(&self, id: PaneId) {
        let Some(p) = self.panes.get(&id) else { return };
        let Some(l) = &p.run else { return };
        if let Err(e) = std::fs::write(&l.run.log, p.text(true)) {
            eprintln!("ph: cannot write {}: {e}", l.run.log);
        }
    }

    // ---- telling him ----

    /// What a notification about the end of its agent's turn adds: what the run
    /// said of itself.
    pub(super) fn run_says(&self, p: &super::Pane) -> Option<String> {
        let l = p.run.as_ref().filter(|_| p.behind == 0 && matches!(p.state, State::Done | State::Error))?;
        let (word, rest) = auto::said(&self.dir()?, &l.run.run_id)?;
        Some(says(&word, rest.lines().next().unwrap_or("")))
    }

    // ---- requests ----

    /// Whether everything in a tab is a run.
    pub(super) fn of_runs(&self, tab: usize) -> bool {
        self.tab_boxes(tab).keys().all(|id| self.panes.get(id).is_some_and(|p| !p.auto.is_empty()))
    }

    /// `ph auto`: `{"do":"add","name":"jobs","set":{"when":"daily 07:00",...}}`.
    pub(super) fn request_auto(&mut self, text: &str) -> Result<Value, String> {
        let dir = self.dir().ok_or("no folder to keep automations in")?;
        let r: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let set: BTreeMap<String, String> = serde_json::from_value(r["set"].clone()).unwrap_or_default();
        let name = r["name"].as_str().unwrap_or_default();
        let mut states = auto::states(&dir);
        self.autos.read &= r["do"] == "list";
        let mut begun = Value::Null;
        // A new schedule counts from now, whatever was due by the old one.
        let mut anew = |a: Auto| {
            let s = states.entry(a.name.clone()).or_default();
            if s.when != a.when {
                (s.when, s.seen) = (a.when, auto::now());
            }
            auto::save(&dir, &states).map(|_| a.name)
        };
        let name = match r["do"].as_str().unwrap_or_default() {
            "list" => {
                let runs = auto::runs(&dir);
                return Ok(auto::names(&dir).iter().map(|n| self.describe(&dir, n, &states, &runs)).collect());
            }
            "add" => match r["file"].as_str() {
                Some(f) => auto::link(&dir, f),
                None => auto::add(&dir, name, &set),
            }
            .and_then(&mut anew)?,
            "edit" => auto::edit(&dir, name, &set).and_then(&mut anew)?,
            "rm" => {
                auto::remove(&dir, name)?;
                states.remove(name);
                auto::save(&dir, &states)?;
                return Ok(json!({"name": name}));
            }
            to @ ("pause" | "resume") => {
                auto::read(&dir, name)?;
                let s = states.entry(name.into()).or_default();
                // What was due meanwhile was not missed.
                if s.paused && to == "resume" {
                    s.seen = auto::now();
                }
                s.paused = to == "pause";
                auto::save(&dir, &states)?;
                name.into()
            }
            "run" => {
                let a = auto::read(&dir, name)?;
                if self.going(name).is_some() {
                    return Err(format!("a run of {name} goes on already; ph auto log {name} shows it"));
                }
                begun = json!(self.start_run(&dir, a, Trigger::Manual, None, None)?);
                name.into()
            }
            "continue" => {
                begun = json!(self.continue_run(&dir, name, r["answer"].as_str().unwrap_or_default().trim())?);
                name.into()
            }
            "dismiss" => {
                let all: Vec<Run> = auto::unfinished(&auto::runs(&dir), name).into_iter().cloned().collect();
                if all.is_empty() {
                    return Err(format!("nothing of {name} is unfinished; ph auto log {name} lists its runs"));
                }
                for mut r in all {
                    r.then(auto::DISMISSED, "");
                    self.record(&dir, &r);
                }
                // One whose program is gone would say its failure for ever. Its log is kept.
                let dead: Vec<PaneId> = self.panes.values().filter(|p| p.auto == name && p.run.is_none() && !p.exit.is_empty()).map(|p| p.id).collect();
                dead.into_iter().for_each(|id| self.discard(id));
                name.into()
            }
            o => return Err(format!("no such thing to do: {o:?}")),
        };
        self.auto_due = Some(Instant::now()); // there may have been none until now
        // From the box to type one in: he sees what he made.
        if r["show"] == true {
            self.toggle_view(What::Autos, &name);
        }
        let mut v = self.describe(&dir, &name, &states, &auto::runs(&dir));
        if !begun.is_null() {
            v["run_id"] = begun;
        }
        Ok(v)
    }

    /// Everything about one, for the list and for whatever shows it.
    pub(super) fn describe(&self, dir: &str, name: &str, states: &auto::States, runs: &[Run]) -> Value {
        let s = states.get(name).cloned().unwrap_or_default();
        let (a, error) = match auto::read(dir, name) {
            Ok(a) => (a, String::new()),
            Err(e) => (Auto { when: s.when.clone(), ..Default::default() }, e),
        };
        let when = auto::when::When::new(&a.when).ok();
        let now = auto::now();
        let last = runs.iter().rev().find(|r| r.name == name && !r.going());
        let live = runs.iter().rev().find(|r| r.name == name && r.going());
        let pane = self.panes.values().find(|p| p.auto == name && p.run.is_some()).or(self.panes.values().rfind(|p| p.auto == name));
        let link = auto::file(dir, name);
        let file = std::fs::read_link(&link);
        json!({
            "name": name, "when": a.when, "says": when.as_ref().map(|w| w.says()), "preview": when.as_ref().map(|w| w.preview(now)),
            "next": when.as_ref().filter(|_| !s.paused).and_then(|w| w.next(now)), "paused": s.paused, "error": error,
            "agent": a.agent, "model": a.model, "folder": a.folder, "prompt": a.prompt, "cmd": a.cmd, "skip_if": a.skip_if, "timeout": a.timeout, "resume": a.resume,
            "registered": file.is_ok(), "file": file.map_or(link, |f| f.to_string_lossy().into_owned()),
            "last": last, "running": live, "unfinished": auto::unfinished(runs, name), "overdue": last.is_some_and(Run::bad),
            "pane": pane.map(|p| &p.name), "state": pane.map(|p| Self::shown(p, &self.fg_info(p))),
        })
    }
}

/// What a run said of itself, in a few words.
fn says(outcome: &str, more: &str) -> String {
    let what = match outcome {
        "ok" => return more.into(),
        "nothing-to-do" => "nothing to do",
        "blocked-on-owner" => "it needs you to go on",
        _ => "failed",
    };
    if more.is_empty() { what.into() } else { format!("{what}: {more}") }
}

fn env(dir: &str, r: &Run) -> [(&'static str, String); 3] {
    [("PH_RUN_ID", r.run_id.clone()), ("PH_AUTO_NAME", r.name.clone()), ("PH_RUN_DIR", auto::folder(dir, &r.run_id))]
}

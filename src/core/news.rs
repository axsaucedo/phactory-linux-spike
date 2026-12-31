// What happened to the agents, numbered, and `ph wait --any`, which ends on the next of
// it: how one session follows all others without asking again and again. The first such
// wait knows no number, so it begins with what stands already. Not here: the wait itself
// and the one for panes that are named (requests.rs).
use super::children::NEEDS;
use super::pane::Pane;
use super::requests::Wait;
use super::Core;
use crate::state::State;
use crate::clock::{self, Instant};
use crate::layout::PaneId;
use crate::{auto, proc};
use crate::proto::{Reply, Req};
use std::collections::VecDeque;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// More than happens between two waits.
const KEPT: usize = 1000;

/// When a session seems to hang, in seconds: one command of its turn runs for so long, it has waited so long in `ph heavy`,
/// or nothing has moved in its turn for so long. The host user said yes to these on 27 December 2026.
/// They are guesses.
const COMMAND: i64 = 10 * 60;
const CALM: i64 = 15 * 60;
const TURN: i64 = 30 * 60;
/// The kind of its row (inbox.rs).
pub(super) const HANGS: &str = "hangs";
/// More processes than one pane has below it.
const MANY: usize = 400;

/// A process below a pane's program.
struct Below {
    pid: i32,
    /// In seconds of the calendar.
    start: i64,
    /// Not one of the agent's own helpers, which stay in its job: a server it talks to lives as long as the session.
    counts: bool,
    /// It is `ph heavy`, or that runs it: the session itself has said that it is long.
    heavy: bool,
    under: bool,
    leaf: bool,
}

fn below(pid: i32, under: bool, job: &[i32], all: &mut Vec<Below>) {
    for c in proc::children(pid) {
        let (at, Some(start)) = (all.len(), proc::start_time(c)) else { continue };
        if at >= MANY {
            return;
        }
        // git starts its watcher of files by itself beside any command, and it stays for good: no session waits for it. Many
        // options can stand before its name, and a shell can stand above it with the same words.
        if proc::argv(c).iter().any(|a| a == "fsmonitor--daemon") {
            continue;
        }
        let heavy = proc::name(c).starts_with("ph") && proc::argv(c).get(1).is_some_and(|a| a == "heavy");
        all.push(Below { pid: c, start: (start / 1_000_000) as i64, counts: !job.contains(&c), heavy, under, leaf: true });
        below(c, under || heavy, job, all);
        all[at].leaf = all.len() == at + 1;
    }
}

/// The program of a command line and at most one plain word after it, as `cargo test`. No more: the rest can hold a password or a
/// token, and the row is kept in a file and shown in a banner. For the same reason the log has only the number of arguments.
fn short(argv: &[String]) -> String {
    let plain = |w: &&str| !w.is_empty() && w.len() <= 20 && !w.starts_with('-') && w.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
    // A program can write what it likes over its own first word.
    let first = argv.first().and_then(|w| w.split_whitespace().next()?.rsplit('/').next()).filter(|w| w.len() <= 40 && w.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)));
    let Some(first) = first else { return "a command".into() };
    argv.get(1).map(String::as_str).filter(plain).map_or(first.into(), |w| format!("{first} {w}"))
}

struct Event {
    number: u64,
    pane: String,
    /// Which pane closed it, if one did: that is no news to itself.
    by: String,
    why: &'static str,
    kind: String,
    message: String,
}

/// The events, the latest last. They are not saved. A daemon counts from the time it
/// starts at, in ms, so a number from the one before it is older than all of its own.
pub(super) struct News {
    first: u64,
    last: u64,
    events: VecDeque<Event>,
}

impl News {
    pub(super) fn new() -> News {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        News { first: now, last: now, events: VecDeque::new() }
    }
}

/// `ph wait --any`: who asks, the number of the last event it knows, and after how long
/// an agent that works without a step forward has stalled.
pub(super) struct Any {
    pub(super) from: String,
    since: u64,
    stall: Duration,
}

impl Core {
    pub(super) fn any(&self, r: &Req) -> Any {
        Any { from: r.from.clone(), since: if r.since > 0 { r.since } else { self.news.last }, stall: Duration::from_millis(r.stall_ms.max(1) as u64) }
    }

    pub(super) fn event(&mut self, id: PaneId, why: &'static str, message: String) {
        let Some(p) = self.panes.get(&id) else { return };
        self.news.last += 1;
        self.news.events.push_back(Event { number: self.news.last, pane: p.name.clone(), by: p.closer.clone(), why, kind: if why == NEEDS { String::new() } else { p.kind.clone() }, message });
        if self.news.events.len() > KEPT {
            self.news.first = self.news.events.pop_front().map_or(0, |e| e.number);
        }
    }

    /// What no pane needs him for, but the Mac under them (mac.rs).
    pub(super) fn mac_event(&mut self, message: String) {
        self.news.last += 1;
        self.news.events.push_back(Event { number: self.news.last, pane: String::new(), by: String::new(), why: NEEDS, kind: String::new(), message });
    }

    /// A pane goes from state `was` to the one it is in now.
    pub(super) fn turned(&mut self, id: PaneId, was: State) {
        let Some(p) = self.panes.get(&id) else { return };
        let why = match (was, p.state) {
            (_, State::Blocked) => "blocked",
            (_, State::Error) => "failed",
            (_, State::Done) | (State::Working, State::Idle) => "done",
            (State::Working | State::Blocked, State::None) => "quit",
            _ => return,
        };
        self.event(id, why, p.msg.clone());
    }

    /// What this wait has to tell, if anything: the events after the last it knows, and
    /// the number to go on from.
    pub(super) fn any_news(&self, a: &Any) -> Option<Reply> {
        let of = |e: &Event| serde_json::json!({"pane": e.pane, "why": e.why, "kind": e.kind, "message": e.message});
        let mut events: Vec<_> = self.news.events.iter().filter(|e| e.number > a.since && e.pane != a.from && (e.by.is_empty() || e.by != a.from)).map(of).collect();
        if a.since < self.news.first || a.since > self.news.last {
            events.insert(0, serde_json::json!({"pane": "", "why": "unknown", "kind": "", "message": "ph was restarted since that number, or too much has happened: look at ph ls"}));
        }
        (!events.is_empty()).then(|| Reply::text(serde_json::json!({"since": self.news.last, "events": events}).to_string()))
    }

    /// What a wait that knows no number would sleep through: who needs him, asks, has failed
    /// or stalled before it began, the longest first. Not when nothing does.
    pub(super) fn standing(&self, a: &Any) -> Option<Reply> {
        let mut panes: Vec<&Pane> = self.panes.values().filter(|p| p.name != a.from).collect();
        panes.sort_by_key(|p| p.waiting);
        let of = |pane: &str, why: &str, kind: &str, message: &str| serde_json::json!({"pane": pane, "why": why, "kind": kind, "message": message, "standing": true});
        let mut events: Vec<_> = self.mac_needs().map(|(what, _)| of("", NEEDS, "", what)).into_iter().collect();
        events.extend(self.auto_needs().iter().map(|n| of(n["pane"].as_str().unwrap_or(""), NEEDS, "", &format!("{} is {}", n["name"].as_str().unwrap_or(""), n["needs"].as_str().unwrap_or("")))));
        for p in panes {
            if !p.needs.is_empty() {
                events.push(of(&p.name, NEEDS, "", &p.needs));
            }
            match p.state {
                State::Blocked if p.kind != NEEDS => events.push(of(&p.name, "blocked", &p.kind, &p.msg)),
                State::Error => events.push(of(&p.name, "failed", &p.kind, &p.msg)),
                // One that nobody was told of yet is news, and found by the wait itself.
                State::Working if p.stalled == Some(progress(p)) && progress(p).elapsed() >= a.stall => events.push(of(&p.name, "stalled", "", &stuck_for(p))),
                _ => {}
            }
        }
        (!events.is_empty()).then(|| Reply::text(serde_json::json!({"since": self.news.last, "events": events}).to_string()))
    }

    /// The number to go on from, for a wait that ran out of time.
    pub(super) fn latest(&self) -> u64 {
        self.news.last
    }

    /// Agents that have worked for as long as a wait allows, with no turn ended, no commit
    /// and no worker started or finished, each told once. What they print is no measure: Claude
    /// Code shows a clock that runs, also when nothing else does.
    pub(super) fn find_stalled(&mut self) {
        let Some(limit) = self.shortest() else { return };
        let late: Vec<PaneId> = self.panes.values().filter(|p| stands(p).is_some_and(|t| Instant::now() >= t + limit)).map(|p| p.id).collect();
        for id in late {
            // Looked at only now: its limit starts again from a commit made since.
            let commit = self.panes.get(&id).and_then(|p| committed(&self.fg_info(p).cwd));
            let Some(p) = self.panes.get_mut(&id) else { continue };
            if let Some(ago) = commit.filter(|ago| *ago < progress(p).elapsed()) {
                p.worker = Some(progress(p) + (progress(p).elapsed() - ago));
                if ago < limit {
                    continue;
                }
            }
            p.stalled = Some(progress(p));
            let how = stuck_for(p);
            self.event(id, "stalled", how);
        }
    }

    /// Why a session that works seems to hang, in words that stay as they are for as long as it does. With true it is news for
    /// who waits for all; a turn in which nothing moves is theirs by their own limit (find_stalled). What it prints is no
    /// measure here either, so ph looks at the processes below it: a tool call of Claude Code leads a job of its own, and
    /// what the agent keeps beside it does not (seen with `ps` on 27 December 2026).
    pub(super) fn hangs(&mut self, id: PaneId) -> Option<(bool, String)> {
        let p = self.panes.get(&id)?;
        let works = |p: &Pane| p.state == State::Working && p.pid > 0 && progress(p).elapsed().as_secs() as i64 >= COMMAND;
        if !works(p) {
            return None;
        }
        // A commit since is a step, as for a stall.
        let commit = committed(&self.fg_info(p).cwd);
        let job: Vec<i32> = self.fg_job(p).into_iter().map(|j| j.0).collect();
        let p = self.panes.get_mut(&id)?;
        if let Some(ago) = commit.filter(|ago| *ago < progress(p).elapsed()) {
            p.worker = Some(progress(p) + (progress(p).elapsed() - ago));
        }
        if !works(p) {
            return None;
        }
        let (now, mut all) = (clock::epoch(), Vec::new());
        let (still, turn) = (progress(p).elapsed().as_secs() as i64, now - p.since.elapsed().as_secs() as i64);
        below(p.pid, false, &job, &mut all);
        all.retain(|b| b.leaf && b.counts);
        // It has no command yet while it waits. That is no hanging, and said as what it is.
        if let Some(w) = all.iter().filter(|b| b.heavy).min_by_key(|b| b.start) {
            let what = short(proc::argv(w.pid).get(2..).unwrap_or(&[]));
            return (now - w.start >= CALM).then(|| (true, format!("waits in ph heavy since {} for a calm Mac or a free place: {what}", auto::clock(w.start))));
        }
        // Of this turn only: what an earlier one left running in the background is not what it waits for. Both are whole
        // seconds, so one that began with the turn can seem to be older by one or two.
        if let Some(c) = all.iter().filter(|b| !b.under && b.start + 2 >= turn && now - b.start >= COMMAND).min_by_key(|b| b.start) {
            return Some((true, format!("{} runs since {}", short(&proc::argv(c.pid)), auto::clock(c.start))));
        }
        (still >= TURN).then(|| (false, format!("works since {} with no turn ended, no commit and no worker started or finished", auto::clock(now - still))))
    }

    /// It was found to hang: who waits for all hears it as a stall, once.
    pub(super) fn tell_hanging(&mut self, id: PaneId, says: String) {
        let Some(at) = self.panes.get(&id).map(progress) else { return };
        if self.panes.get(&id).is_some_and(|p| p.stalled != Some(at)) {
            self.panes.entry(id).and_modify(|p| p.stalled = Some(at));
            self.event(id, "stalled", says);
        }
    }

    /// When the next one has stalled.
    pub(super) fn stall_due(&self) -> Option<Instant> {
        let limit = self.shortest()?;
        self.panes.values().filter_map(stands).min().map(|t| t + limit)
    }

    fn shortest(&self) -> Option<Duration> {
        self.waits.iter().filter_map(|w: &Wait| w.any.as_ref()).map(|a| a.stall).min()
    }
}

/// How long ago the last commit was made in the repository or worktree that a folder is in:
/// git writes a line in this log for each. It does for a checkout too, which is a step as well.
fn committed(folder: &str) -> Option<Duration> {
    let git = Path::new(folder).ancestors().map(|d| d.join(".git")).find(|g| g.exists())?;
    // A worktree's .git is a file: "gitdir: <its own folder in the repository>".
    let git = match std::fs::read_to_string(&git) {
        Ok(t) => git.parent()?.join(t.trim().strip_prefix("gitdir: ")?),
        Err(_) => git,
    };
    std::fs::metadata(git.join("logs/HEAD")).ok()?.modified().ok()?.elapsed().ok()
}

/// When its agent last took a step that ph can see.
fn progress(p: &Pane) -> Instant {
    p.worker.map_or(p.since, |w| w.max(p.since))
}

fn stuck_for(p: &Pane) -> String {
    let secs = progress(p).elapsed().as_secs();
    let how = if secs < 120 { format!("{secs} seconds") } else { format!("{} minutes", secs / 60) };
    format!("works for {how} with no turn ended and no worker started or finished")
}

/// The same for one that works and was not told to have stalled since.
fn stands(p: &Pane) -> Option<Instant> {
    (p.state == State::Working && p.stalled != Some(progress(p))).then(|| progress(p))
}

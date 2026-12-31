// What a stop of ph cut off: which sessions were in a turn is on disk while they work
// (`working.jsonl`), so that it holds after a crash or a kill too. After the start the
// phantom is woken once with them (lead/wait.rs), and has them as all else that broke off
// (inbox.rs): what has not gone on and what it did not see to in 10 minutes is a row. ph tells each of them to go on itself, once
// it is back, a few at a time and the phantom first (the owner, 27 December 2026: "each one that was cut is told to go on"). The
// text asks it to look first at what its last step did, since it may have been cut in the middle of something public. The session
// that left itself a line gets that instead (`ph then`, and `ph restart --then` for the one that asks for the restart). The phantom hears only of those that
// ph could not tell. Not here: what comes back and how (saved.rs), and the rows (inbox.rs).
use super::inbox::HEARS;
use super::{Core, PaneId};
use crate::state::State;
use crate::agents::Session;
use crate::auto;
use crate::client::PHANTOM;
use crate::clock::{self, Instant};
use crate::proto::{Reply, Req};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};
use std::time::Duration;

/// For so long the others wait for one that does not say its state, as Copilot never does.
const BACK: Duration = Duration::from_secs(30);

/// What a session shows that is there and has said nothing by then. Claude Code asks before it resumes a long or an old
/// conversation, and no hook tells of it.
pub(super) const ASKS: &str = "not back yet, it may ask whether to resume the conversation";

/// So many are sent on at once. Each pays for its whole conversation when it goes on, and all of them in one second are a
/// load of their own. The next one is told `APART` after these, and not when one of
/// them has ended its turn, which can be an hour away.
const AT_ONCE: usize = 4;
const APART: Duration = Duration::from_secs(10);

/// So long it works before that counts as a turn: Claude Code says `working` for a moment when it resumes, and then `idle`.
const TURN: Duration = Duration::from_secs(5);

/// While somebody works the file of who does is touched so often, so that its time says when ph died. The text has minutes.
const STAMP: Duration = Duration::from_secs(10);

/// A session that is in a turn, or was when ph stopped: a line of the file.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub(super) struct Cut {
    pub(super) pane: String,
    /// What it works on (`ph about`), and since when, 0 if that is not known.
    about: String,
    since: i64,
    /// What it asked to be told after the restart, and when that was.
    #[serde(skip_serializing_if = "String::is_empty")]
    then: String,
    #[serde(skip_serializing_if = "is_zero")]
    left: i64,
    #[serde(skip)]
    id: PaneId,
    #[serde(skip)]
    session: Option<Session>,
    /// It was told that, and what came of it is not known yet.
    #[serde(skip)]
    answer: Option<Receiver<Option<Reply>>>,
    /// ph has told it its line, or to go on. In the file: before the stop, and it had not begun a turn since.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    told: bool,
    /// Told before the stop already. Nobody is told twice for one turn: it is the phantom's, or a row.
    #[serde(skip)]
    twice: bool,
    /// The agent that was at such a question. Once that is answered ph tells it, however late.
    #[serde(skip)]
    asks: Option<i32>,
    /// The phantom was woken with it.
    #[serde(skip)]
    heard: bool,
    /// It is written down as what broke off, and is a row from then on (seconds since 1970, 0: at once).
    #[serde(skip)]
    held: Option<i64>,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

#[derive(Default)]
pub(super) struct Cuts {
    /// Those that have not gone on since the start.
    all: Vec<Cut>,
    start: Option<(Instant, i64)>,
    /// When ph stopped, by the time of the file. 0: not known.
    stopped: i64,
    stamped: Option<Instant>,
    /// Those that came back with an agent that had said its state before, until it is seen whether it does again.
    back: Vec<PaneId>,
    /// The lines that sessions left themselves for after the next restart, and when.
    then: BTreeMap<PaneId, (String, i64)>,
    /// The file as it was written last.
    written: Option<String>,
    /// When ph has sent one on since the start.
    going: Vec<Instant>,
}

impl Core {
    /// Those that were in a turn when ph stopped.
    pub(super) fn were_working(&mut self) -> Vec<Cut> {
        let Some(dir) = self.dir() else { return Vec::new() };
        let time = std::fs::metadata(format!("{dir}/working.jsonl")).and_then(|m| m.modified()).ok();
        self.cuts.stopped = time.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
        let text = std::fs::read_to_string(format!("{dir}/working.jsonl")).unwrap_or_default();
        let mut all: Vec<Cut> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        for c in &mut all {
            // A line that it left itself is given again: what came of it before the stop is not known.
            c.twice = c.told && c.then.is_empty();
            c.told = c.twice;
        }
        all
    }

    /// The session in `pane` is to be told `then` after the next restart, in place of what it left before; nothing if that is empty.
    /// False if it cannot be kept.
    pub(super) fn leave_line(&mut self, pane: &str, then: &str) -> bool {
        let Some(id) = self.pane_by_name(pane) else { return false };
        let was = self.cuts.then.remove(&id);
        if !then.is_empty() {
            self.cuts.then.insert(id, (then.into(), clock::epoch()));
        }
        let kept = self.save_working();
        if !kept {
            self.cuts.then.remove(&id);
            self.cuts.then.extend(was.map(|w| (id, w)));
        }
        kept
    }

    /// Its pane is back, with its agent at rest.
    pub(super) fn was_cut(&mut self, c: Cut, id: PaneId, session: Option<Session>) {
        self.cuts.all.push(Cut { id, session, ..c });
    }

    /// With each save of the layout, and by the same rules: not once a stop has begun, nor just after panes were killed.
    /// Whether the file is as it should be.
    pub(super) fn save_working(&mut self) -> bool {
        let works = self.panes.values().filter(|p| p.state == State::Working && p.agent.is_some() && p.feed.is_empty() && self.tab_of(p.id).is_some());
        let mut now: Vec<Cut> = works.map(|p| Cut { pane: p.name.clone(), about: p.about.clone(), since: p.began, ..Default::default() }).collect();
        // One that has a line and is at rest is here for that alone. A line goes with its pane.
        for (p, (then, left)) in self.cuts.then.iter().filter_map(|(id, t)| Some((self.panes.get(id)?, t))) {
            match now.iter_mut().find(|c| c.pane == p.name) {
                Some(c) => (c.then, c.left) = (then.clone(), *left),
                None => now.push(Cut { pane: p.name.clone(), about: p.about.clone(), then: then.clone(), left: *left, ..Default::default() }),
            }
        }
        // Those that nobody has seen to yet are still cut if ph stops again.
        let left = self.cuts.all.iter().filter(|c| !now.iter().any(|n| n.pane == c.pane));
        // And those whose program a signal has just ended: what did that may end ph next.
        let ended = |c: &Cut| self.worked.is_some() && self.panes.values().any(|p| p.name == c.pane && p.exit.starts_with("sig"));
        let before = self.cuts.written.iter().flat_map(|t| t.lines()).filter_map(|l| serde_json::from_str(l).ok());
        let gone: Vec<Cut> = before.filter(|c: &Cut| ended(c) && !now.iter().chain(&self.cuts.all).any(|n| n.pane == c.pane)).collect();
        let text: String = left.chain(&gone).chain(&now).filter_map(|c| serde_json::to_string(c).ok()).map(|l| l + "\n").collect();
        if self.cuts.written.as_ref() == Some(&text) {
            return true;
        }
        let Some(path) = self.dir().map(|d| format!("{d}/working.jsonl")) else { return false };
        let tmp = format!("{path}.tmp");
        let kept = std::fs::write(&tmp, &text).and_then(|_| std::fs::rename(&tmp, &path)).is_ok();
        if kept {
            if let Some(was) = self.cuts.written.replace(text) {
                self.before.keep(&path, was.into_bytes());
            }
            self.cuts.stamped = Some(Instant::now()); // a file just written has the time
            crate::disk::soon(&path);
        }
        kept
    }

    pub(super) fn stamp_due(&self) -> Option<Instant> {
        let works = self.shutting.is_none() && self.cuts.written.as_ref().is_some_and(|t| !t.is_empty());
        self.cuts.stamped.filter(|_| works).map(|t| t + STAMP)
    }

    pub(super) fn stamp(&mut self) {
        self.cuts.stamped = Some(Instant::now());
        let file = self.dir().and_then(|d| std::fs::File::options().append(true).open(format!("{d}/working.jsonl")).ok());
        let _ = file.map(|f| f.set_modified(std::time::SystemTime::now()));
    }

    /// One that was told begins its turn. One that nobody told may only be resuming: see_to_cut sees whether it is a turn.
    pub(super) fn goes_on(&mut self, id: PaneId) {
        self.cuts.all.retain(|c| c.id != id || !c.told || c.twice);
    }

    /// Those that were cut and that ph could not send on, for the look at what is missing.
    pub(super) fn not_sent_on(&self) -> Vec<String> {
        let could = |c: &&Cut| (c.heard || c.held.is_some()) && (!c.told || c.twice) && self.panes.contains_key(&c.id);
        self.cuts.all.iter().filter(could).map(|c| format!("the session {} was cut in a turn, and ph could not tell it to go on", c.pane)).collect()
    }

    /// Since when it works, if it does.
    fn works(&self, c: &Cut) -> Option<Instant> {
        self.panes.get(&c.id).filter(|p| p.state == State::Working).map(|p| p.since)
    }

    /// While as many as may be were sent on just now: when the next one can be.
    fn place_due(&self) -> Option<Instant> {
        let first = self.cuts.going.iter().rev().nth(AT_ONCE - 1)?;
        Some(*first + APART).filter(|t| Instant::now() < *t)
    }

    pub(super) fn cut_due(&self) -> Option<Instant> {
        let back = self.cuts.start.filter(|_| !self.cuts.all.is_empty() || !self.cuts.back.is_empty())?.0 + BACK;
        let held = self.cuts.all.iter().filter_map(|c| c.held).min().map(|h| Instant::now() + Duration::from_secs((h - clock::epoch()).max(0) as u64));
        let turn = self.cuts.all.iter().filter(|c| !c.told || c.twice).filter_map(|c| self.works(c)).map(|t| t + TURN).filter(|t| Instant::now() < *t).min();
        self.place_due().into_iter().chain(turn).chain(if Instant::now() < back { Some(back) } else { held }).min()
    }

    /// The agent in front there.
    fn agent_in(&self, id: PaneId) -> Option<i32> {
        self.panes.get(&id).and_then(|p| self.fg_info(p).agent).map(|a| a.0)
    }

    /// Its pane is back, and its agent told of itself before.
    pub(super) fn comes_back(&mut self, id: PaneId) {
        self.cuts.back.push(id);
    }

    /// Whether its agent can be told something.
    pub(super) fn is_back(&self, id: PaneId) -> bool {
        self.panes.get(&id).is_none_or(|p| !p.resuming && p.own.0 != State::None) && !self.no_line(id)
    }

    /// At the start, and whenever something happens for as long as one of them has not gone on.
    pub fn see_to_cut(&mut self) {
        if self.cuts.all.is_empty() && self.cuts.back.is_empty() || self.shutting.is_some() {
            return;
        }
        let (start, at) = *self.cuts.start.get_or_insert_with(|| (Instant::now(), clock::epoch()));
        let died = if self.cuts.stopped > 0 { self.cuts.stopped } else { at };
        let late = start.elapsed() >= BACK;
        let mut all = std::mem::take(&mut self.cuts.all);
        for id in if late { std::mem::take(&mut self.cuts.back) } else { Vec::new() } {
            if let Some(pid) = self.agent_in(id).filter(|_| !self.is_back(id)) {
                all.iter_mut().filter(|c| c.id == id).for_each(|c| c.asks = Some(pid));
                self.prompts(id, ASKS);
            }
        }
        all.iter_mut().filter(|c| c.asks.is_some() && c.asks != self.agent_in(c.id)).for_each(|c| c.asks = None);
        let before = (all.len(), all.iter().filter(|c| c.told).count());
        // It is in a turn that somebody else began, so nobody has to send it on. One that has not had its own line yet still gets that.
        all.retain(|c| c.told && !c.twice || !c.then.is_empty() || self.works(c).is_none_or(|t| t.elapsed() < TURN));
        all.sort_by_key(|c| c.pane != PHANTOM);
        all.retain_mut(|c| {
            // To go on: only one that says it is back can take it, and one that never does is the phantom's.
            if c.then.is_empty() && !c.told && (c.asks.is_some() || !c.heard && c.held.is_none()) && self.panes.contains_key(&c.id) && self.is_back(c.id) && self.works(c).is_none() && self.place_due().is_none() {
                c.told = true;
                self.cuts.going.push(Instant::now());
                self.tell_of_ph(c.id, format!("From ph: ph stopped at {} while you were in the middle of a turn, and has started again. First look at what your last step did: it may be done or half done, also a commit, a push or a message. Then go on with your work.", auto::clock(died)));
            }
            if !c.then.is_empty() && !c.told && (late && c.asks.is_none() || self.is_back(c.id)) && self.place_due().is_none() {
                self.cuts.going.push(Instant::now());
                let (tx, rx) = sync_channel(1);
                (c.told, c.answer) = (true, Some(rx));
                self.tell(Req { pane: c.pane.clone(), from: c.pane.clone(), text: format!("You left yourself this line at {} (ph then), and ph was started again after it stopped at {}: {}", at_time(c.left), at_time(died), c.then), ..Default::default() }, tx);
            }
            match c.answer.as_ref().map(Receiver::try_recv) {
                Some(Ok(Some(r))) if r.ok => return false,
                Some(Ok(_) | Err(TryRecvError::Disconnected)) => c.answer = None, // refused: whoever sends it on has its line
                _ => {}
            }
            self.panes.contains_key(&c.id)
        });
        // Those that ph could not tell are the phantom's, all of them in one turn of it, and rows if it does nothing or is not there.
        let all_back = all.iter().all(|c| self.is_back(c.id));
        let hears = self.waits.iter().any(|w| w.any.as_ref().is_some_and(|a| a.from == PHANTOM));
        let alone = self.lead().is_none();
        let mut woken = false;
        for c in &mut all {
            let back = self.is_back(c.id);
            if c.answer.is_some() || !c.told && (c.asks.is_some() || !c.heard && (back || !late)) {
                continue; // it is not back yet, asks something first, or waits for its turn
            }
            let sent = c.told && !c.twice && c.then.is_empty();
            if hears && !sent && !c.heard && (late || all_back) {
                (c.heard, woken) = (true, true);
                self.event(c.id, "cut", c.how(died));
            }
            if c.held.is_none() {
                // One that ph sent on has 10 minutes to begin, also without a phantom.
                let held = if sent { clock::epoch() + HEARS } else if alone { 0 } else { at + HEARS };
                c.held = Some(held);
                let says = if c.about.is_empty() { "ph stopped or was killed, work was running".into() } else { format!("cut by a restart of ph at {}, was: {}", auto::clock(died), c.about) };
                self.broke_off(c.id, c.session.clone(), says, held);
            }
        }
        // Until it is a row it is cut also for the ph after the next stop.
        all.retain(|c| c.held.is_none_or(|h| h > clock::epoch()));
        let changed = before != (all.len(), all.iter().filter(|c| c.told).count());
        self.cuts.all = all;
        if woken {
            self.end_waits();
        }
        if changed {
            self.save();
        }
    }
}

/// With the day, if that is not today: a line can wait for days.
fn at_time(t: i64) -> String {
    let day = auto::day(t);
    if day == "today" { auto::clock(t) } else { format!("{} {day}", auto::clock(t)) }
}

impl Cut {
    /// For the phantom.
    fn how(&self, at: i64) -> String {
        let since = if self.since > 0 { format!(", at work since {}", auto::clock(self.since)) } else { String::new() };
        let was = if self.about.is_empty() { String::new() } else { format!(", was: {}", self.about) };
        let then = if self.then.is_empty() { String::new() } else { format!(", did not get the line it left itself: {}", self.then) };
        format!("by a restart of ph at {}{since}{was}{then}", auto::clock(at))
    }
}

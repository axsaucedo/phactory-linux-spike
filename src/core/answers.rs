// What has become of each answer that the host user gave on the Phactory Floor: one for the phantom (`floor` in lead.rs) and one that
// is typed into a session (`enter` in tell.rs). The Floor names each by an id of its own, so it can send one again when it heard
// nothing, and nothing arrives twice. The file phantom/answers.json has it, for the Floor to read and for the next ph.
// One that presses keys in a session is `pressed` until ph has seen that something came of it: the question has left the screen, or the
// session goes on. If nothing does, it says so within a minute and the phantom hears it. Nothing is ever pressed again for that.
// It says what became of an answer and never whose word it is: any program can write into it, so that stays in memory (`Lead::typed`).
use super::Core;
use super::pane::Pane;
use crate::clock::{self, Instant};
use crate::proto::Req;
use crate::layout::PaneId;
use crate::plug::sha256;
use crate::state::State;
use crate::{disk, notes, proc};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// So many are kept. One that is still on its way is kept however many there are, or it could arrive twice.
const KEPT: usize = 50;
/// When the file is tried again, if it could not be written.
const AGAIN: Duration = Duration::from_secs(1);
/// So long after their key something has come of it, or it is said that nothing has. With a look and a line for the phantom it is a minute at most.
const LIMIT: Duration = Duration::from_secs(40);
/// A question is over once it has been off its screen for so long. Another screen can hide it for a moment.
const LEFT: Duration = Duration::from_secs(4);
/// What went wrong longer ago than this, before a restart, is no news for the phantom.
const NEWS: i64 = 10 * 60 * 1000;

const SENDING: &str = "sending";
const ARRIVED: &str = "arrived";
const READ: &str = "read";
const ENTERED: &str = "entered";
const NOT_ENTERED: &str = "not entered";
const NOT_KNOWN: &str = "not known";
const PRESSED: &str = "pressed";
const DONE: &str = "done";
const NO_EFFECT: &str = "no effect";

/// The phantom was told that nothing in it is a yes. The Floor can ask for one more key, and send it anew.
const NO_PROOF: &str = "without proof that you typed it";

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Answer {
    /// Empty from a program that names none.
    id: String,
    /// The session that it is typed into, empty for one to the phantom.
    pane: String,
    /// The code of the question that it answers.
    ask: String,
    /// The SHA-256 of the words, to know them again: they themselves stand in no more files than they have to.
    sum: String,
    state: String,
    /// Why it is not entered, not known or without effect, what is missing in one that is read, or why one is still on its way after LIMIT.
    why: String,
    /// In ms since 1970: when it came, and since when it is in that state.
    arrived: i64,
    since: i64,
    /// While it is being sent: how many with these words stood in the phantom's file before it.
    stood: usize,
    /// How many stand before it that the phantom has not read.
    before: usize,
    /// The phantom has heard that nothing came of it.
    told: bool,
}

/// By what ph sees that something came of the keys it pressed.
pub(super) enum Effect {
    /// The question with this code has left the screen.
    Left(String),
    /// The session goes on, after a yes to what its auto mode had refused.
    GoesOn(String),
    /// The hook that asked has ended, and the session asks no more. A subagent has no state of its own.
    Taken { hook: (i32, Option<u64>), child: bool },
}

struct Watch {
    id: String,
    pane: PaneId,
    effect: Effect,
    until: Instant,
    /// The session has said since that it works.
    went: bool,
    /// Their no: if the session ends for it, as for a folder that it is not to trust, that is what they asked for.
    no: bool,
    /// Something else was entered there before that, by the host user or another session, so it may work for that.
    other: bool,
}

impl Answer {
    fn is(&mut self, state: &str, why: &str) {
        (self.state, self.why, self.since) = (state.into(), why.into(), clock::millis());
    }

    /// Nothing more will come of it.
    fn over(&self) -> bool {
        ![SENDING, ARRIVED, PRESSED].contains(&self.state.as_str())
    }

    fn wrong(&self) -> bool {
        [NOT_ENTERED, NOT_KNOWN, NO_EFFECT].contains(&self.state.as_str()) || self.state == ARRIVED && !self.why.is_empty()
    }
}

/// What the phantom does: `work`, `rest`, `asks` for something, or empty if ph does not know. And since when, in ms.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Phantom {
    does: String,
    since: i64,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub(super) struct Answers {
    phantom: Phantom,
    answers: Vec<Answer>,
    /// The file says all of this.
    #[serde(skip)]
    wrote: bool,
    #[serde(skip)]
    again: Option<Instant>,
    #[serde(skip)]
    watched: Vec<Watch>,
}

/// How often the words with this checksum stand in the file that the phantom's hook reads.
fn stand(dir: &str, sum: &str) -> usize {
    let all = std::fs::read_to_string(format!("{dir}/phantom/page-comments.txt")).unwrap_or_default();
    notes::each(&all).iter().filter(|c| sha256(c.trim_end().as_bytes()) == sum).count()
}

impl Answers {
    /// As the last ph left it. What it was doing just then is looked up or said to be not known, and never done again.
    pub(super) fn load(dir: Option<String>) -> Answers {
        let Some(dir) = dir else { return Answers::default() };
        let path = format!("{dir}/phantom/answers.json");
        let mut all: Answers = match std::fs::read(&path) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|e| {
                eprintln!("ph: cannot read {path}: {e}");
                Answers::default()
            }),
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound {
                    eprintln!("ph: cannot read {path}: {e}");
                }
                Answers::default()
            }
        };
        all.phantom = Phantom::default();
        // One that did not come into the phantom's file was never sent, and the Floor sends it again.
        all.answers.retain(|a| a.state != SENDING || stand(&dir, &a.sum) > a.stood);
        for a in &mut all.answers {
            a.told |= a.wrong() && clock::millis() - a.arrived >= NEWS;
            if a.state == SENDING {
                a.is(ARRIVED, "");
            } else if a.state == ARRIVED && !a.pane.is_empty() {
                a.is(NOT_KNOWN, "ph stopped while it was typed");
            } else if a.state == PRESSED {
                a.is(NOT_KNOWN, "ph stopped before it saw what came of it");
            }
        }
        all
    }

    pub(super) fn due(&self) -> Option<Instant> {
        self.again.into_iter().chain(self.watched.iter().map(|w| w.until)).chain(self.answers.iter().any(|a| !a.told && (a.wrong() || a.state == ARRIVED)).then(|| Instant::now() + AGAIN)).min()
    }

    pub(super) fn pane_of(&self, id: &str) -> Option<String> {
        self.answers.iter().find(|a| a.id == id && !id.is_empty()).map(|a| a.pane.clone())
    }

    /// Enter in that pane, which is not the answer: that was pressed before it is watched.
    pub(super) fn also_entered(&mut self, pane: PaneId) {
        self.watched.iter_mut().filter(|w| w.pane == pane && !w.went).for_each(|w| w.other = true);
    }

    /// The agent in that pane says that it works.
    pub(super) fn went_on(&mut self, pane: PaneId) {
        self.watched.iter_mut().filter(|w| w.pane == pane).for_each(|w| w.went = true);
    }
}

impl Core {
    /// An answer comes in, for `pane` or for the phantom, and the file has it before anything is done with it. If one with this id
    /// came before, nothing is to be done: this says what became of it.
    pub(super) fn answer_comes(&mut self, r: &Req, pane: &str, text: &str) -> Result<Option<String>, String> {
        if r.id.len() > 64 || !r.id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) {
            return Err("an id has up to 64 letters, digits and - _ .".into());
        }
        let sum = sha256(text.as_bytes());
        if let Some(a) = self.answers.answers.iter().find(|a| a.id == r.id && !a.id.is_empty()) {
            if a.pane != pane || a.sum != sum {
                return Err(format!("the id {} stands for another answer already", r.id));
            }
            return Ok(Some(if a.why.is_empty() { a.state.clone() } else { format!("{}: {}", a.state, a.why) }));
        }
        let dir = self.dir().ok_or("ph has no folder for it")?;
        let now = clock::millis();
        let (state, stood) = if pane.is_empty() { (SENDING, stand(&dir, &sum)) } else { (ARRIVED, 0) };
        self.answers.answers.push(Answer { id: r.id.clone(), pane: pane.into(), ask: r.name.clone(), sum, state: state.into(), arrived: now, since: now, stood, ..Answer::default() });
        if let Err(e) = self.write_answers() {
            self.answers.answers.pop();
            return Err(e);
        }
        Ok(None)
    }

    /// The last one that came is in the phantom's file, or could not be written there and then it never came.
    pub(super) fn answer_sent(&mut self, there: bool) {
        if !there {
            self.answers.answers.pop();
        } else if let Some(a) = self.answers.answers.last_mut() {
            a.is(ARRIVED, "");
        }
        self.answers_changed();
    }

    /// The phantom's hook puts these words into its turn, as theirs or not. Of two with the same words the first one goes first.
    pub(super) fn answer_read(&mut self, text: &str, typed: bool) {
        let sum = sha256(text.as_bytes());
        if let Some(a) = self.answers.answers.iter_mut().find(|a| a.pane.is_empty() && a.state == ARRIVED && a.sum == sum) {
            a.is(READ, if typed { "" } else { NO_PROOF });
            self.answers_changed();
        }
    }

    /// What came of one that was to be typed. An error once something was typed leaves open whether the session has it.
    pub(super) fn answer_entered(&mut self, id: &str, came: Result<(), &str>, typed: bool) {
        if let Some(a) = self.answers.answers.iter_mut().find(|a| a.id == id && !id.is_empty()) {
            match came {
                Ok(()) => a.is(ENTERED, ""),
                Err(why) => a.is(if typed { NOT_KNOWN } else { NOT_ENTERED }, why),
            }
            self.answers_changed();
        }
    }

    /// The keys of their answer were pressed in that pane. Now ph looks what comes of it.
    pub(super) fn answer_pressed(&mut self, id: &str, pane: PaneId, effect: Effect, no: bool) {
        self.answers.watched.push(Watch { id: id.into(), pane, effect, until: Instant::now() + LIMIT, went: false, no, other: false });
        if let Some(a) = self.answers.answers.iter_mut().find(|a| a.id == id && !id.is_empty()) {
            a.is(PRESSED, "");
            self.answers_changed();
        }
    }

    /// It needed no key in the session.
    pub(super) fn answer_over(&mut self, id: &str) {
        if let Some(a) = self.answers.answers.iter_mut().find(|a| a.id == id && a.state == ARRIVED) {
            a.is(DONE, "nothing was to be pressed");
            self.answers_changed();
        }
    }

    /// Whether something has come of the answers that went in, and of those that wait for the phantom.
    pub(super) fn see_to_effects(&mut self) {
        for w in std::mem::take(&mut self.answers.watched) {
            // Nothing if the session has ended, also where its shell is still there: then nobody saw what came of it.
            let there = |p: &&Pane| p.exit.is_empty() && (w.went || self.fg_info(p).agent.is_some());
            let blocked = self.panes.get(&w.pane).filter(there).map(|p| p.own.0 == State::Blocked);
            // For how long it has been off its screen as ph has seen it. What stands there since the last look nobody knows.
            let left = |code: &String| self.permits.dialogs.iter().find(|d| d.code == *code).map(|d| Some(self.permits.looked?.saturating_duration_since(d.left?)));
            // It left a moment ago, and that is looked at to the end.
            if blocked.is_some() && !w.went && Instant::now() >= w.until && matches!(&w.effect, Effect::Left(c) if left(c).flatten().is_some_and(|t| t < LEFT)) {
                self.answers.watched.push(Watch { until: Instant::now() + AGAIN, ..w });
                continue;
            }
            let ended = blocked.is_none() && w.no;
            let came = ended || blocked.is_some() && match &w.effect {
                // The same words on the screen after the session has worked are another question.
                Effect::Left(code) => w.went || left(code).is_none_or(|l| l.is_some_and(|t| t >= LEFT)),
                Effect::GoesOn(_) => w.went,
                Effect::Taken { hook, child } => (hook.1.is_none() || proc::start_time(hook.0) != hook.1) && (*child || w.went || blocked != Some(true)),
            };
            // It works, and nobody can tell whether for their yes or for what else was entered there.
            let open = w.other && came && matches!(w.effect, Effect::GoesOn(_));
            let why = match &w.effect {
                _ if blocked.is_none() => "its session has ended since, and ph did not see what came of it",
                _ if open => "the keys were pressed, but something was entered in its tab too, and its session may go on for that",
                _ if self.panes[&w.pane].hears().is_err() => "the keys were pressed, but its program hangs and has not read them, so they still wait there",
                Effect::Left(_) if self.permits.holds(w.pane) => "the keys were pressed, and ph has not seen its screen since, as it asks something else too",
                // Or the next one with the same words, or a program that has read the key and is slow. So nobody is asked to answer again.
                Effect::Left(_) => "the keys were pressed, and the question still stands on its screen",
                Effect::GoesOn(_) => "the keys were pressed, and its session has not gone on",
                Effect::Taken { .. } => "Claude Code has it, and its session still asks",
            };
            // Whether it counted cannot be seen from here.
            let unseen = open || blocked.is_none() || matches!(w.effect, Effect::Left(_)) && self.panes[&w.pane].hears().is_ok();
            let over = came || blocked.is_none() || Instant::now() >= w.until;
            if !over {
                self.answers.watched.push(w);
                continue;
            }
            if let Effect::Left(code) | Effect::GoesOn(code) = &w.effect {
                if came && !open || blocked.is_none() {
                    self.permits.dialogs.retain(|d| d.code != *code);
                } else {
                    self.permits.dialogs.iter_mut().filter(|d| d.code == *code).for_each(|d| (d.given, d.failed) = (false, why.into()));
                }
            }
            let seen = match &w.effect {
                _ if ended => "its session has ended for the no",
                Effect::Left(_) => "the question has left its screen",
                Effect::GoesOn(_) => "its session goes on",
                Effect::Taken { .. } => "Claude Code has taken it",
            };
            let (state, why) = if came && !open { (DONE, seen) } else { (if unseen { NOT_KNOWN } else { NO_EFFECT }, why) };
            self.log(serde_json::json!({"pane": self.name_of(Some(w.pane)), "answer": w.id, "effect": state, "why": why}));
            if let Some(a) = self.answers.answers.iter_mut().find(|a| a.id == w.id && !w.id.is_empty()) {
                a.is(state, why);
                self.answers.wrote = false;
            }
        }
        let (now, limit, phantom) = (clock::millis(), LIMIT.as_millis() as i64, &self.answers.phantom);
        let (works, since) = (phantom.does == "work", phantom.since);
        let mut news = Vec::new();
        for i in 0..self.answers.answers.len() {
            let (before, rest) = self.answers.answers.split_at_mut(i + 1);
            let a = &mut before[i];
            if a.state == ARRIVED {
                let late = now - a.since.max(if a.pane.is_empty() { since } else { 0 }) >= limit && !(a.pane.is_empty() && works);
                let why = match (late, a.pane.is_empty()) {
                    (false, _) => "",
                    (true, true) => "the phantom is not at work and has not read it",
                    (true, false) => "it still waits to be typed",
                };
                if a.why != why {
                    a.why = why.into();
                    self.answers.wrote = false;
                }
            }
            // They may have answered the same question once more by then, and that went in.
            let mended = !a.pane.is_empty() && rest.iter().any(|b| (&b.pane, &b.ask) == (&a.pane, &a.ask) && [ENTERED, DONE].contains(&b.state.as_str()));
            // What a stop of ph left open is news since this ph began.
            let age = now - if a.state == NOT_KNOWN && a.since - a.arrived < limit { a.since } else { a.arrived };
            if a.wrong() && !a.told && age >= limit {
                a.told = true;
                self.answers.wrote = false;
                if !mended {
                    let to = if a.pane.is_empty() { "you".into() } else { format!("the session in pane {}", a.pane) };
                    let next = match a.state.as_str() {
                        NOT_ENTERED => "It did not go in, and they can answer again. See what holds it up, and tell them in one line.",
                        ARRIVED => "It still waits there and can go in by itself. See what holds it up, and tell them in one line.",
                        _ => "It may have gone in all the same, so nobody asks them for a second answer. Look at its tab first, and tell them in one line what stands there.",
                    };
                    news.push(format!("From ph, not typed by the host user:\nAn answer that they gave on the Phactory Floor to {to} is stuck ({}): {}. ph does not press or send it again. {next}", a.state, a.why));
                }
            }
        }
        if let Some(id) = self.lead() {
            news.into_iter().for_each(|n| self.ph_tells(id, n));
        }
        if !self.answers.wrote && !self.answers.answers.is_empty() && self.answers.again.is_none_or(|t| Instant::now() >= t) {
            self.answers_changed();
        }
    }

    /// What the phantom does goes into the file too, for as long as a program of the host user's stands beside it.
    pub(super) fn see_to_answers(&mut self) {
        if self.lead.panel.is_empty() || self.panel().or(self.lead.away).is_none() {
            return;
        }
        let does = match self.lead().map_or(State::None, |id| self.panes[&id].state) {
            State::Working => "work",
            State::Done | State::Idle | State::Error => "rest",
            State::Blocked => "asks",
            State::Unknown | State::None => "",
        };
        if does != self.answers.phantom.does {
            self.answers.phantom = Phantom { does: does.into(), since: clock::millis() };
            self.answers.wrote = false;
        }
        if !self.answers.wrote && self.answers.again.is_none_or(|t| Instant::now() >= t) {
            self.answers_changed();
        }
    }

    /// Something has happened already and cannot be taken back, so a file that cannot be written now is written later.
    fn answers_changed(&mut self) {
        self.answers.wrote = false;
        if let Err(e) = self.write_answers() {
            eprintln!("ph: {e}");
            self.answers.again = Some(Instant::now() + AGAIN);
        }
    }

    /// Whole or not at all: the Floor reads it whenever it changes.
    fn write_answers(&mut self) -> Result<(), String> {
        let dir = self.dir().ok_or("ph has no folder for it")?;
        let all = &mut self.answers;
        while all.answers.len() > KEPT && let Some(i) = all.answers.iter().position(Answer::over) {
            all.answers.remove(i);
        }
        let mut before = 0;
        for a in &mut all.answers {
            a.before = 0;
            if a.pane.is_empty() && !a.over() {
                a.before = before;
                before += 1;
            }
        }
        let (file, tmp) = (format!("{dir}/phantom/answers.json"), format!("{dir}/phantom/answers.json.tmp"));
        std::fs::write(&tmp, serde_json::json!(all).to_string()).and_then(|()| std::fs::rename(&tmp, &file)).map_err(|e| format!("cannot write {file}: {e}"))?;
        (all.wrote, all.again) = (true, None);
        disk::soon(&file);
        Ok(())
    }
}

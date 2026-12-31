// What runs behind a pane's agent and has a record of its own: its subagents, for
// Claude Code also its background shells, and a question that Codex asks before it has
// a state. And what its session says it needs him for. The pane shows how many there are, and waits for him when one of these does.
// Not here: the agent's own state (core.rs), and what the row looks like (list.rs).
use super::Core;
use super::feed::short;
use super::pane::{Pane, Report};
use crate::state::State;
use crate::waiting::READ;
use crate::clock::Instant;
use crate::layout::PaneId;
use crate::proto;
use std::time::{SystemTime, UNIX_EPOCH};

/// The kind of what a session itself says it needs him for (`ph needs`).
pub(super) const NEEDS: &str = "needs";

/// What a yes or an answer is for: what a session needs him for, or a row that the phantom has put up for it. By its words, since
/// it can be another one by the time that the answer is there.
pub(super) enum Asked {
    Need(String),
    Row(String),
    /// What a run that stopped short needs. That is over by itself once its agent works again (`taken_up`).
    Run,
}

/// No more than this many for one pane, whatever a program prints.
const MOST: usize = 256;

pub(super) struct Child {
    pub(super) id: String,
    /// What the agent calls it; empty for what is no subagent.
    pub(super) name: String,
    /// Working, blocked or idle.
    state: State,
    kind: String,
    question: String,
    /// The question came from a hook, since its own record goes on saying `working`: so
    /// it is the agent's record that says when it is answered.
    hooked: bool,
    since: SystemTime,
}

impl Child {
    fn new(id: String) -> Child {
        Child { id, name: String::new(), state: State::None, kind: String::new(), question: String::new(), hooked: false, since: SystemTime::now() }
    }

    fn turn(&mut self, state: State, kind: &str, question: &str, hooked: bool) {
        if self.state != state || self.question != question {
            self.since = SystemTime::now();
        }
        (self.state, self.kind, self.question, self.hooked) = (state, kind.into(), question.into(), hooked);
    }

    /// Whether this is what the agent asks for it. Claude Code shows one question at a
    /// time and says which, but not whose. A long one may be cut.
    fn is_asked(&self, by_agent: &str) -> bool {
        let start = by_agent.trim_end_matches(['…', '.']);
        self.hooked && !start.is_empty() && self.question.starts_with(start)
    }
}

impl Pane {
    /// All that a feed says runs behind its row now (feed.rs).
    pub(super) fn set_children(&mut self, said: &[proto::Child]) {
        let mut old = std::mem::take(&mut self.children);
        for s in said.iter().take(MOST) {
            let mut c = old.iter().position(|o| o.id == s.id).map_or_else(|| Child::new(s.id.clone()), |i| old.swap_remove(i));
            c.name = short(&s.name, 60);
            c.turn(State::of(&s.state).unwrap_or_default(), "", &short(&s.question, 300), false);
            self.children.push(c);
        }
    }

    /// The agent's own record, before it counts: which questions of its subagents are
    /// answered by it, and whether any can still run.
    pub(super) fn agent_says(&mut self, state: State, msg: &str) {
        let (was, asked, _) = &self.own;
        if *was == State::Blocked && (state != State::Blocked || msg != asked) {
            // Another question may be next, and the others wait for theirs.
            for c in self.children.iter_mut().filter(|c| c.hooked && (state != State::Blocked || c.is_asked(asked))) {
                c.turn(State::Working, "", "", false);
            }
        }
        // A prompt that only the hook told of is over when the agent speaks again.
        self.prompt.clear();
        // Claude Code says `working` as long as anything runs behind it.
        if matches!(state, State::Done | State::Idle) {
            self.children.clear();
        }
    }
}

/// What stands beside a proof until somebody else has tried it.
const UNTRIED: &str = "nobody has tried it yet";
/// And once somebody has said that it is not right, before who that was.
const WRONG: &str = "it is wrong, says ";
/// The same beside what its builder said later.
const CALLED: &str = "called wrong by ";

impl Core {
    /// A record with an id: of a child of the pane's agent.
    pub(super) fn child_says(&mut self, id: PaneId, r: Report) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        let at = p.children.iter().position(|c| c.id == r.id);
        if matches!(r.state, State::None | State::Done | State::Error) {
            if let Some(i) = at {
                p.children.remove(i);
                p.worker = Some(Instant::now());
            }
        } else if at.is_some() || p.children.len() < MOST {
            let i = at.unwrap_or(p.children.len());
            if at.is_none() {
                p.worker = Some(Instant::now());
                p.children.push(Child::new(r.id));
            }
            let c = &mut p.children[i];
            if !r.title.is_empty() {
                c.name = r.title.chars().filter(|c| !c.is_control()).collect();
            }
            c.turn(r.state, r.kind, if r.state == State::Blocked { &r.msg } else { "" }, false);
        }
        self.settle(id);
    }

    /// `ph hook`: a subagent asks for a permission. One that is not known has ended
    /// since: the hook runs beside the agent, and can come late.
    pub(super) fn child_asks(&mut self, id: PaneId, child: &str, question: &str) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        let Some(c) = p.children.iter_mut().find(|c| c.id == child) else { return };
        c.turn(State::Blocked, "permission", question, true);
        self.settle(id);
    }

    /// A question of a subagent's that ph held is over (permit.rs).
    pub(super) fn child_heard(&mut self, id: PaneId, child: &str, question: &str) {
        if let Some(c) = self.panes.get_mut(&id).and_then(|p| p.children.iter_mut().find(|c| c.id == child && c.hooked && c.question == question)) {
            c.turn(State::Working, "", "", false);
        }
        self.settle(id);
    }

    /// Its session needs him (`ph needs`), for as long as it takes; without a reason it does
    /// not any more.
    pub(super) fn needs(&mut self, id: PaneId, reason: &str) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        // The next reason waits from now on, the same one since it was said first.
        let news = p.needs != reason;
        if news {
            p.waiting = Instant::now();
        }
        p.needs = reason.into();
        if reason.is_empty() {
            self.settled(id, None);
        }
        self.settle(id);
        // Also while it works on, or behind another question.
        if news && !reason.is_empty() {
            self.event(id, NEEDS, reason.into());
        }
        self.save();
    }

    /// Its session says that the work is done, and what shows it (`ph done`). A trial of 26 December 2026, to be looked at
    /// again in a day or two: with `Pane::proof` and the request `done` it is all there is of it.
    /// With `to_try` there is something in it that the host user will see or use, and it is not ready until somebody else has tried it.
    pub(super) fn says_done(&mut self, id: PaneId, proof: &str, to_try: &str) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        // An open trial is over once somebody has tried it, and not by the next thing that its builder says.
        if !to_try.is_empty() {
            p.tried.clear();
        }
        let to_try = if to_try.is_empty() { std::mem::take(&mut p.to_try) } else { to_try.into() };
        let to_try = to_try.as_str();
        p.said = true;
        (p.to_try, p.proof) = (to_try.into(), if to_try.is_empty() { proof.into() } else if p.wrong.is_empty() { format!("{proof} | {UNTRIED}: {to_try}") } else { format!("{proof} | {CALLED}{}, not tried again since: {to_try}", p.wrong) });
        let e = serde_json::json!({"pane": p.name, "done": proof, "try": to_try});
        self.log(e);
        self.needs(id, "");
        self.tell_starter(id, proof, to_try);
    }

    /// `ph tried`: `by`, a session that did not build it or the host user, says what came of trying it.
    pub(super) fn was_tried(&mut self, id: PaneId, by: &str, came: &str, wrong: bool) -> Result<(), String> {
        let who = if by.is_empty() { "the host user" } else { by };
        let Some(p) = self.panes.get_mut(&id).filter(|p| !p.to_try.is_empty() || wrong && !(p.proof.is_empty() && p.tried.is_empty())) else {
            return Err(format!("nothing of {} waits to be tried: ph done with --try says that", self.name_of(Some(id))));
        };
        let what = std::mem::take(&mut p.to_try);
        // What was said of it before goes, but for the builder's own words.
        let own = [UNTRIED, "tried by ", WRONG, CALLED].iter().filter_map(|w| p.proof.find(&format!(" | {w}"))).min().unwrap_or(p.proof.len());
        p.proof.truncate(own);
        let last = std::mem::take(&mut p.tried);
        if p.proof.is_empty() {
            p.proof = last.clone(); // a later turn has taken the words of its builder
        }
        p.wrong = if wrong { who.into() } else { String::new() };
        let verdict = if wrong {
            // Its check is open again: it is not ready until somebody has tried it anew.
            p.to_try = [&what, &last].into_iter().find(|w| !w.is_empty()).map_or(came.into(), |w| w.clone());
            format!("{WRONG}{who}: {came}")
        } else {
            p.tried = what.clone();
            format!("tried by {who}, {what}: {came}")
        };
        p.proof += &format!(" | {verdict}");
        let name = p.name.clone();
        let e = serde_json::json!({"pane": name, "tried": came, "by": who, "try": what, "wrong": wrong});
        self.log(e);
        if wrong {
            self.is_read("wrong", |i| i.pane == name && i.group == READ);
        }
        self.settle(id);
        // Its state is the same, so this says it to the phantom and to whoever waits, and puts it in the list.
        if let Some(p) = self.panes.get(&id).filter(|p| matches!(p.state, State::Done | State::Idle)) {
            self.event(id, "done", p.msg.clone());
            if !wrong {
                self.is_to_read(id);
            }
        }
        self.tell_tried(id, who, came, wrong);
        if wrong && let Some(p) = self.panes.get(&id).filter(|p| p.own.0 != State::None) {
            self.tell_of_ph(id, format!("From ph: what you built is wrong, says {who}: {came}\nMend it. It is ready only once a session that did not build it has tried it again: {}", p.to_try));
        }
        Ok(())
    }

    /// The lead has said yes in his name and the agent has it, so its session does not need him
    /// any more, unless by now for something else. The line of the yes in the ledger names the need.
    /// If it was a row that the phantom has put up, that one is over, and the session's own need stays.
    pub(super) fn answered(&mut self, id: PaneId, asked: Option<Asked>) {
        match asked {
            Some(Asked::Need(n)) if !n.is_empty() && self.panes.get(&id).is_some_and(|p| p.needs == n) => {
                let next = self.settled(id, Some(&n));
                self.needs(id, &next);
            }
            Some(Asked::Row(says)) => self.row_answered(id, &says),
            _ => {}
        }
    }

    /// `ph hook`: Claude Code shows a prompt, which it says six seconds late, and mostly its
    /// own record has said it already. Not of the one of its sandbox, about a host.
    pub(super) fn prompts(&mut self, id: PaneId, what: &str) {
        let Some(p) = self.panes.get_mut(&id).filter(|p| !p.at_prompt()) else { return };
        p.prompt = what.into();
        self.settle(id);
    }

    /// Something was typed in the pane, `enter` with that key, `he` if it was not another
    /// pane. Any key can answer a prompt. What a session needs him for is answered by
    /// Enter, and by nobody else, but not by the Enter that answers another question there.
    pub(super) fn typed_in(&mut self, id: PaneId, enter: bool, he: bool) {
        if enter {
            self.notify.asked(&self.name_of(Some(id)));
            self.answers.also_entered(id);
        }
        if enter && he && self.panes.get(&id).is_some_and(|p| !p.at_prompt()) {
            self.answers(id);
        }
        self.permits.over(id);
        let Some(p) = self.panes.get_mut(&id) else { return };
        match p.kind.as_str() {
            "permission" if !p.prompt.is_empty() => p.prompt.clear(),
            NEEDS if enter && he && !p.needs.is_empty() => p.needs.clear(),
            _ => return,
        }
        // The end of that turn is no news any more.
        if p.own.0 == State::Done {
            p.own.0 = State::Idle;
        }
        self.settle(id);
        self.save();
    }

    /// The pane shows its agent's own state, but `blocked` while a child waits for him, or
    /// while its session needs him and does not work.
    pub(super) fn settle(&mut self, id: PaneId) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        p.count = p.children.iter().filter(|c| !c.name.is_empty()).count();
        let (state, msg, kind) = p.own.clone();
        let first = p.children.iter().filter(|c| c.state == State::Blocked).min_by_key(|c| c.since);
        let of = |name: &str, q: &str| [name, q].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(": ");
        let (state, kind, msg) = match (state, first) {
            (State::Blocked, _) => {
                let whose = p.children.iter().filter(|c| c.is_asked(&msg)).min_by_key(|c| c.since).map_or("", |c| &c.name);
                let msg = of(whose, &msg);
                (state, kind, msg)
            }
            (_, Some(c)) => {
                let msg = of(&c.name, &c.question);
                (State::Blocked, c.kind.clone(), if msg.is_empty() { c.id.clone() } else { msg })
            }
            (State::Working | State::Done | State::Idle | State::None, None) if !p.prompt.is_empty() => (State::Blocked, "permission".into(), p.prompt.clone()),
            // A page that waits for him is such a need, until it is closed.
            (State::Working | State::Done | State::Idle | State::None, None) if !p.needs.is_empty() || !p.page.is_empty() => {
                (if state == State::Working { state } else { State::Blocked }, NEEDS.into(), if p.needs.is_empty() { &p.page } else { &p.needs }.clone())
            }
            // He has answered something that runs behind it: it waits again, which is no news.
            (State::Done, None) if p.state == State::Blocked && p.behind > 0 => {
                p.own.0 = State::Idle;
                (State::Idle, kind, msg)
            }
            (State::Done | State::Idle, None) if !p.proof.is_empty() => (state, kind, p.proof.clone()),
            _ => (state, kind, msg),
        };
        self.show_status(id, state, &kind, &msg);
    }
}

/// For its row once that is open: what each is called, how it is, and since when.
pub(super) fn named(p: &Pane) -> Vec<(String, State, String)> {
    let age = |c: &Child| super::list::span(c.since.elapsed().map_or(0, |d| d.as_secs()));
    p.children.iter().filter(|c| p.opened && !c.name.is_empty()).map(|c| (c.name.clone(), c.state, age(c))).collect()
}

/// For `ph ls --json`.
pub(super) fn json(p: &Pane) -> serde_json::Value {
    let of = |c: &Child| {
        let since = c.since.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        serde_json::json!({"id": c.id, "name": c.name, "state": c.state, "question": c.question, "since": since})
    };
    p.children.iter().map(of).collect()
}

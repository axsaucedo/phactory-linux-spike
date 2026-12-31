// What waits for him, as rows that nothing covers up: the one list that the sidebar, the
// counts on the status line, `ph focus --waiting` and `ph waiting` have. A row comes when a pane begins to wait
// and leaves when he has dealt with it, not when the pane shows something else: a
// question has waited for hours, because the pane that had it had gone on to another state.
// It is in a file (waiting.rs) and not only in memory, since what waits has to be there after
// a restart, a crash and a kill. Not here: the state of a pane (children.rs), and the list the
// rows are drawn in (list.rs).
use super::children::{Asked, NEEDS};
use super::list::Line;
use super::news::HANGS;
use super::pane::Pane;
use super::views::id_of;
use super::{Core, Dir};
use crate::state::State;
use crate::client::PHANTOM;
use crate::agents::Session;
use crate::auto;
use crate::clock::{self, Instant};
use crate::notify::Event;
use crate::draw::{self, Brush};
use crate::layout::PaneId;
use crate::proto::Req;
use crate::look::{Rgb, mix};
use crate::vt::{Style, columns};
use crate::waiting::{self, ASKED, BROKE, GROUPS, HOLDS, Item, READ};
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Duration;

const NOTHING: &str = "Nothing waits for you.";
/// A page of `ph view` that stands over a pane until he closes it.
const PAGE: &str = "page";
/// The item of the Mac, which is of no pane.
const MAC: &str = "mac";
/// So many lines of its words a row has, and once it is selected.
const WORDS: usize = 3;
const ALL_WORDS: usize = 20;
/// How long `s` puts a row off, in seconds.
const SNOOZE: i64 = 60 * 60;
/// So many read rows are in the list. The older ones only `ph waiting --history` and the palette find.
const ROLL: usize = 500;
/// How he marks a row as read himself.
const DISMISSED: &str = "dismissed";
const OPENED: &str = "opened";
/// The phantom has so long, in seconds, to see to what it is told. What it did not hear of by then becomes a row by itself.
pub(super) const HEARS: i64 = 10 * 60;
/// It may be gone for so long, as in a restart, before what it had becomes rows.
const GONE: Duration = Duration::from_secs(60);
/// How the phantom takes a row out, or one that never was there, with why.
const OUT: &str = "taken out: ";
const BACK: &str = "held back: ";
/// How what is no matter for him goes into the history while the phantom runs.
const TOLD: &str = "told the phantom";

/// What waits, and the number of the last row.
#[derive(Default)]
pub(super) struct Inbox {
    open: Vec<Item>,
    /// What was read last, and every question that is `away`.
    read: Vec<Item>,
    /// What he marked himself, the last at the end, for `D`.
    marked: Vec<u64>,
    /// How often a row has come, changed or been read.
    changed: Cell<u64>,
    /// How the last writing of a row went, until `save` has seen to it.
    pub(super) wrote: Cell<Option<std::io::Result<()>>>,
    /// Since when the phantom does not hear, while it has something.
    deaf: Option<Instant>,
    /// It has heard since this start of ph.
    heard: bool,
    last: u64,
}

impl Inbox {
    pub(super) fn load(dir: Option<String>) -> Inbox {
        let all = dir.map(|d| waiting::load(&d)).unwrap_or_default();
        let last = all.last().map_or(0, |i| i.n);
        let (open, read) = all.into_iter().partition(|i| i.left == 0);
        let mut inbox = Inbox { last, open, read, ..Default::default() };
        inbox.roll();
        inbox
    }

    /// The oldest go. They are in the file, for the history.
    fn roll(&mut self) {
        self.read.sort_by_key(|i| (i.since, i.n));
        let mut over = self.read.len().saturating_sub(ROLL);
        self.read.retain(|i| i.away || over == 0 || { over -= 1; false });
    }
}

impl Core {
    // ---- what comes and what goes ----

    fn keep_item(&self, i: &Item) {
        self.inbox.changed.set(self.inbox.changed.get() + 1);
        if let Some(dir) = self.dir() {
            self.inbox.wrote.set(Some(waiting::write(&dir, i)));
        }
    }

    /// A row that is in his list and unread has its notification, and that once (notify.rs).
    fn announce(&mut self, i: &Item) {
        // A run and the end of its agent's turn are one row in the list, whichever is there first.
        let runs = self.auto_needs();
        let twin = |r: &serde_json::Value| self.inbox.open.iter().any(|o| o.n != i.n && self.notify.knows(o.n) && if i.run.is_empty() { r["pane"] == i.pane.as_str() && r["run_id"] == o.run.as_str() } else { r["run_id"] == i.run.as_str() && r["pane"] == o.pane.as_str() });
        let again = self.notify.knows(i.n);
        if !i.unread() {
            return;
        }
        if !again && runs.iter().filter(|r| r["pane"] != "").any(twin) {
            return self.notify.known(i.n);
        }
        let state = state_of(i);
        let mut e = Event { pane: format!("+{}", i.n), tab: i.who.clone(), agent: i.agent.clone(), state, kind: i.kind.clone(), msg: i.says.clone(), face: draw::label(state), ..Default::default() };
        // What a session said, or the phantom of it, is all there is to say, and so is a page that waits.
        if [PAGE, ASKED].contains(&e.kind.as_str()) {
            e.kind = NEEDS.into();
        }
        if let Some(r) = runs.iter().find(|r| r["run_id"] == i.run.as_str() && !i.run.is_empty()) {
            e.agent = r["agent"].as_str().filter(|a| !a.is_empty()).unwrap_or("command").into();
        }
        if let Some((what, says)) = self.mac_trouble().filter(|_| i.run == MAC) {
            (e.pane, e.agent, e.msg) = (super::mac::NO_PANE.into(), what.into(), says.into());
        }
        if let Some(p) = self.panes.values().find(|p| p.name == i.pane && !i.pane.is_empty()) {
            let id = p.id;
            // A run is known by its automation: they are all in one tab. A hidden session is known by its name, since its tab is nowhere to be seen.
            e.tab = if p.unopened { p.feed.clone() } else if self.is_hidden(id) { self.called(id) } else if p.auto.is_empty() { self.tab_of(id).map_or("popup".into(), |t| self.tabs[t].name.clone()) } else { p.auto.clone() };
            let fg = self.fg_info(p);
            // Two of the same agent in one tab are told apart by their folders, as
            // the titles of their panes do it.
            let twin = |t: &super::Tab| self.panes.values().any(|q| q.id != id && t.root.contains(q.id) && self.fg_info(q).prog == fg.prog);
            e.folder = self.tab_of(id).filter(|t| twin(&self.tabs[*t])).map(|_| super::folder_name(&fg.cwd)).unwrap_or_default();
            (e.pane, e.agent, e.worked) = (p.name.clone(), fg.prog, self.notify.worked(id));
            // Without words of its own the row has some of ph's, which the notification says better.
            let bare = ["finished", "ended with an error"].contains(&i.says.as_str());
            if state == p.state && (bare || i.says == p.msg) {
                e.msg = self.run_says(p).unwrap_or(if bare { String::new() } else { e.msg });
            } else if state == State::Done {
                e.kind = NEEDS.into(); // the phantom's words
            }
            if state == State::Done && p.behind > 0 {
                return self.notify.goes_on(&e);
            }
        }
        if state == State::Done && i.pane.is_empty() {
            e.kind = NEEDS.into(); // its words are all there is to say
        }
        if state == State::Error && self.panes.values().all(|p| p.name != i.pane || p.state != State::Error) {
            e.kind = "broke".into();
        }
        self.notify.row(i.n, e);
    }

    /// Whether the phantom hears what the sessions say: it is there, and an agent runs in it.
    fn phantom_hears(&self) -> bool {
        self.lead().and_then(|id| self.panes.get(&id)).is_some_and(|p| p.exit.is_empty() && !matches!(p.own.0, State::None | State::Error))
    }

    /// Something new. While the phantom runs it is told of all but what only he can see to (a dialog, a page for him, the Mac and
    /// what the phantom itself needs), and decides what becomes a row. Without it each is a row at once.
    fn arrives(&mut self, mut i: Item) {
        let his = i.group == HOLDS && ![NEEDS, HANGS].contains(&i.kind.as_str()) || i.run == MAC || i.pane == PHANTOM && i.group != READ;
        if his || !self.phantom_hears() {
            self.comes(i);
        } else if i.group == READ {
            if !self.inbox.read.iter().any(|o| o.how == TOLD && (&o.pane, &o.says) == (&i.pane, &i.says)) {
                self.inbox.last += 1;
                (i.n, i.left, i.how, i.held) = (self.inbox.last, i.since, TOLD.into(), i.since);
                self.keep_item(&i);
                self.inbox.read.push(i);
                self.inbox.roll();
            }
        } else {
            i.held = clock::epoch() + HEARS;
            let (run, says) = (!i.run.is_empty(), format!("{} is {}", i.who, i.says));
            // Of a session it hears by its state, and of a run by nothing else.
            if self.comes(i) && run {
                self.mac_event(says);
            }
        }
    }

    /// A row more, unless it is there: the same question twice is one, and so are two things to
    /// read in one pane, or two times it broke off. Those keep their age and have the later words.
    pub(super) fn comes(&mut self, mut new: Item) -> bool {
        let same = |i: &Item| (&i.pane, &i.run, &i.group) == (&new.pane, &new.run, &new.group) && (new.group != HOLDS && !new.pane.is_empty() || (&i.who, &i.kind, i.said()) == (&new.who, &new.kind, new.said()));
        if let Some(i) = self.inbox.open.iter_mut().find(|i| same(i)) {
            let more = !(new.group == HOLDS || i.said() == new.says || new.says.is_empty());
            if more {
                (i.says, i.own) = (new.says, String::new());
            }
            let i = i.clone();
            if more {
                self.keep_item(&i);
            }
            self.announce(&i);
            return false;
        }
        if self.inbox.read.iter().any(|i| i.away && i.repeats(&new)) {
            return false;
        }
        self.inbox.last += 1;
        new.n = self.inbox.last;
        self.keep_item(&new);
        self.announce(&new);
        self.inbox.open.push(new);
        self.dirty = true;
        true
    }

    /// The rows that are new in the list, whichever way they came.
    fn announce_all(&mut self) {
        self.inbox.open.clone().iter().filter(|i| !self.notify.knows(i.n)).collect::<Vec<_>>().into_iter().for_each(|i| self.announce(i));
    }

    /// The rows he has had a notification of, at a start of ph.
    pub(super) fn announced(&self) -> Vec<u64> {
        self.inbox.open.iter().filter(|i| i.unread()).map(|i| i.n).collect()
    }

    /// What an automation has to say that is of no pane: it missed its time, or its command has ended. His at once, also while the
    /// phantom runs, which hears of neither.
    pub(super) fn auto_row(&mut self, r: &auto::Run, says: String) {
        self.comes(Item { group: READ.into(), says, who: r.name.clone(), agent: r.agent.clone(), since: clock::epoch(), ..Default::default() });
    }

    /// They are dealt with: read, and dim in their place, for good.
    pub(super) fn is_read(&mut self, how: &str, which: impl Fn(&Item) -> bool) {
        // What ends a question ends that it stays away. A close does not: its session can be resumed, and say it again.
        let by_him = [DISMISSED, OPENED].contains(&how) || how.starts_with(OUT) || how.starts_with(BACK);
        for at in 0..self.inbox.read.len() {
            let i = &mut self.inbox.read[at];
            if i.away && !by_him && which(i) && (how != "closed" || i.kind == PAGE || i.session.is_none()) {
                i.away = false;
                self.keep_item(&self.inbox.read[at]);
            }
        }
        for mut i in self.inbox.open.extract_if(.., |i| which(i)).collect::<Vec<_>>() {
            (i.left, i.how, i.until, i.kept) = (clock::epoch(), how.into(), 0, false);
            i.away = by_him && i.group == HOLDS;
            self.notify.gone(i.n);
            self.keep_item(&i);
            self.inbox.read.push(i);
            self.inbox.roll();
            self.dirty = true;
        }
    }

    /// At a start: a question whose session has finished something since is over, though its row is still there. None finishes with a question open.
    /// One that was open when ph stopped stays, since nobody has answered it (a04).
    /// Only what the session said itself to the phantom counts: `ph waiting --look` puts such a row there at any time.
    pub(super) fn old_questions(&mut self) {
        let of = |i: &Item| (i.pane.clone(), i.session.as_ref().map(|s| s.id.clone()));
        let done: Vec<_> = self.inbox.read.iter().filter(|i| i.group == READ && i.how == TOLD && i.session.is_some()).map(|i| (i.n, of(i))).collect();
        self.is_read("went on", |i| i.left == 0 && i.group == HOLDS && i.run.is_empty() && ![NEEDS, PAGE, ASKED, HANGS].contains(&i.kind.as_str()) && done.iter().any(|(n, o)| *n > i.n && *o == of(i)));
    }

    /// What a pane says is to read, whether it said it just now or the host user has seen that pane since.
    pub(super) fn is_to_read(&mut self, id: PaneId) {
        let Some(p) = self.panes.get(&id) else { return };
        let new = self.item(p, READ, "", p.msg.clone());
        self.comes(new);
    }

    fn item(&self, p: &Pane, group: &str, kind: &str, says: String) -> Item {
        let mut row = self.row(p);
        // An agent that has just ended is still what broke off, and not the shell it leaves.
        if let Some(s) = p.agent.as_ref().filter(|_| row.agent.is_empty()) {
            let tab = if s.name.is_empty() { row.tab_name } else { s.name.clone() };
            (row.agent, row.name) = (s.agent.clone(), if tab.is_empty() { row.folder } else { tab });
        }
        Item { group: group.into(), kind: kind.into(), says, pane: p.name.clone(), who: row.name, agent: row.agent, since: clock::epoch(), session: p.agent.clone(), folder: row.path, ..Default::default() }
    }

    /// A pane shows something new, after `was`, its state and its kind.
    pub(super) fn waits_now(&mut self, id: PaneId, was: (State, &str)) {
        let Some(p) = self.panes.get(&id).filter(|_| self.shutting.is_none()) else { return };
        let (name, state, msg) = (p.name.clone(), p.state, p.msg.clone());
        let (asks, lives) = (p.at_prompt(), p.exit.is_empty());
        let new = match state {
            _ if p.kind == NEEDS => Some((HOLDS, if p.needs.is_empty() { PAGE } else { NEEDS }, msg.clone())),
            State::Blocked => Some((HOLDS, p.kind.as_str(), msg.clone())),
            State::Error if !p.exit.is_empty() && was.0 == State::Working => Some((BROKE, "", broke(&p.exit))),
            State::Error if !p.exit.is_empty() => Some((BROKE, "", format!("ended with {}", p.exit))),
            State::Error => Some((BROKE, "", if msg.is_empty() { "ended with an error".into() } else { msg.clone() })),
            // Not ready, and who started it has been told that. Without one it is said in the row.
            State::Done if !p.to_try.is_empty() && self.panes.get(&p.by).is_some_and(|s| s.own.0 != State::None) => None,
            State::Done if p.unseen => Some((READ, "", if msg.is_empty() { "finished".into() } else { msg.clone() })),
            State::None if was.0 == State::Working && p.run.is_none() => Some((BROKE, "", broke(""))),
            _ => None,
        };
        let new = new.map(|(group, kind, says)| self.item(p, group, kind, says));
        let read = p.page.is_empty();
        // Its prompt is gone, or another one. Also when the agent itself is gone: nobody waits there for an answer, and the row led
        // to an empty shell for two hours (the host user, 28 December 2026: "i clicke d that and nothing is urrning there").
        // An agent that lives and says an error asks no more either, as after its own dialog about a limit is closed.
        if was.0 == State::Blocked && was.1 != NEEDS && (state != State::Error || lives) {
            self.is_read(if state == State::None { "ended" } else { "answered" }, |i| i.pane == name && i.group == HOLDS && ![NEEDS, PAGE, ASKED, HANGS].contains(&i.kind.as_str()) && !(asks && i.says == msg));
        }
        if state != State::Working {
            self.is_read("went on", |i| i.pane == name && i.kind == HANGS);
        }
        if read {
            self.is_read("read", |i| i.pane == name && i.kind == PAGE);
        }
        if state == State::Working || was.0 == State::Error && !matches!(state, State::None | State::Unknown) {
            self.is_read("went on", |i| i.pane == name && i.group == BROKE);
        }
        new.into_iter().for_each(|i| self.arrives(i));
        if state == State::Working {
            self.goes_on(id);
        }
        if (state == State::Working) != (was.0 == State::Working) {
            self.save(); // whether it works, for the start after a kill
        }
    }

    /// Once a minute, with the look at the Mac: a session that seems to hang has a row, which goes when it goes on. A
    /// stall that is told only to who waits for it is seen by nobody else. The phantom
    /// has the row first, as it has what a session needs.
    pub(super) fn find_hanging(&mut self) {
        if self.shutting.is_some() {
            return;
        }
        let ids: Vec<PaneId> = self.panes.keys().copied().collect();
        for id in ids {
            let found = self.hangs(id);
            let Some(p) = self.panes.get(&id) else { continue };
            let name = p.name.clone();
            match found {
                None => self.is_read("went on", |i| i.pane == name && i.kind == HANGS),
                Some((news, says)) if !self.inbox.open.iter().any(|i| i.pane == name && i.kind == HANGS) => {
                    let new = self.item(p, HOLDS, HANGS, says.clone());
                    self.arrives(new);
                    if news {
                        self.tell_hanging(id, says);
                    }
                }
                Some(_) => {}
            }
        }
    }

    /// He is in this pane now, and reads what it says.
    pub(super) fn opened_item(&mut self, id: PaneId) {
        if self.shutting.is_some() {
            return; // the panes close one by one, and each brings the next to the front
        }
        let name = self.name_of(Some(id));
        self.is_read(OPENED, |i| i.pane == name && i.group == READ && !i.kept);
    }

    /// He has typed Enter in it, at no prompt: that answers all that its session asked. A run of
    /// an automation has its own end (`ph auto`), and a page is there until it is closed. In the phantom's pane each message
    /// is an Enter, so what the phantom has put up there itself stays until it takes it out.
    pub(super) fn answers(&mut self, id: PaneId) {
        let (name, phantom) = (self.name_of(Some(id)), self.lead() == Some(id));
        self.is_read("answered", |i| i.pane == name && i.group == HOLDS && i.run.is_empty() && i.kind != PAGE && !(phantom && i.kind == ASKED));
    }

    /// Its session has said that it needs him no more, or for `one` thing the lead has said yes.
    /// Returns what it still needs.
    pub(super) fn settled(&mut self, id: PaneId, one: Option<&str>) -> String {
        let name = self.name_of(Some(id));
        self.is_read(if one.is_some() { "settled by a yes" } else { "settled" }, |i| i.pane == name && i.kind == NEEDS && one.is_none_or(|o| i.said() == o));
        self.inbox.open.iter().rfind(|i| i.pane == name && i.run.is_empty() && i.kind == NEEDS).map(|i| i.said().to_string()).unwrap_or_default()
    }

    /// The answer to this row of the phantom's has been typed into its session.
    pub(super) fn row_answered(&mut self, id: PaneId, says: &str) {
        let name = self.name_of(Some(id));
        self.is_read("answered", |i| i.pane == name && i.run.is_empty() && i.kind == ASKED && i.says == says);
    }

    /// What the rows of a session say that wait for an answer.
    pub(super) fn asked_on_cards<'a>(&'a self, name: &'a str) -> impl Iterator<Item = String> + 'a {
        self.inbox.open.iter().filter(move |i| i.pane == name && i.run.is_empty() && [ASKED, NEEDS].contains(&i.kind.as_str())).map(|i| i.says.clone())
    }

    /// The projects of the pieces of work that a session has or had, from the file that the Floor has them in: a piece can end between the
    /// drawing of the card and the key. Without the file, or with a broken one, there are none.
    fn projects_of(&self, name: &str) -> Vec<String> {
        let file = self.dir().and_then(|d| std::fs::read(format!("{d}/phantom/board/.work")).ok());
        let rows: Vec<Value> = file.and_then(|f| serde_json::from_slice(&f).ok()).unwrap_or_default();
        rows.iter().filter(|w| w["session"] == name).filter_map(|w| w["project"].as_str()).filter(|j| !j.is_empty()).map(str::to_string).collect()
    }

    /// What an answer on the card of a session ends, if it still waits for what the card says. `title` is as the Floor makes it (waits() in its store.py): one line, cut above 180 characters,
    /// and then with the project of the session's piece of work in front, unless the line begins with that already.
    pub(super) fn still_asks(&self, p: &Pane, title: &str) -> Result<Asked, String> {
        let projects = self.projects_of(&p.name);
        let is = |says: &str| {
            let all = says.split_whitespace().collect::<Vec<_>>().join(" ");
            let line = match all.chars().count() {
                0 => "It waits for you".into(),
                1..=180 => all,
                _ => all.chars().take(177).collect::<String>() + "...",
            };
            title == line || projects.iter().any(|j| !line.to_lowercase().starts_with(&format!("{}:", j.to_lowercase())) && title == format!("{j}: {line}"))
        };
        let rows = || self.inbox.open.iter().filter(|i| i.pane == p.name && i.run.is_empty());
        // The phantom may have put it in other words.
        if !p.needs.is_empty() && (is(&p.needs) || rows().any(|i| i.kind == NEEDS && i.said() == p.needs && is(&i.says))) {
            return Ok(Asked::Need(p.needs.clone()));
        }
        if let Some(i) = rows().find(|i| i.kind == ASKED && is(&i.says)) {
            return Ok(Asked::Row(i.says.clone()));
        }
        // The row of a run has no pane of its own: it stands for the one that its agent is still in, as in `waiting`.
        let runs = self.auto_needs();
        let run = self.inbox.open.iter().find(|i| runs.iter().any(|r| r["pane"] == p.name.as_str() && r["run_id"] == i.run.as_str()));
        if run.is_some_and(|i| is(&i.says) || is(i.said())) {
            return Ok(Asked::Run);
        }
        let now = Some(&p.needs).filter(|n| !n.is_empty()).or_else(|| rows().rfind(|i| i.kind == ASKED).or(run).map(|i| &i.says));
        Err(now.map_or("what the card asks is over, and the session waits for nothing now".into(), |n| format!("it asks something else by now than the card says: {n}")))
    }

    /// The pane goes, and its rows are read, whoever closed it. If its program was killed or failed
    /// they stay unread, and lead back to its session.
    pub(super) fn item_pane_gone(&mut self, id: PaneId) {
        let Some(p) = self.panes.get(&id) else { return };
        let (name, session) = (p.name.clone(), p.agent.clone());
        let his = p.exit.is_empty() && p.closer.is_empty() || !p.auto.is_empty() || !p.feed.is_empty();
        let closed = p.exit.is_empty();
        if p.state == State::Working && !his {
            let new = self.item(p, BROKE, "", if p.exit.is_empty() { format!("closed by {} at {}, work was running", p.closer, auto::clock(clock::epoch())) } else { broke(&p.exit) });
            self.arrives(new);
        }
        self.is_read("closed", |i| i.pane == name && i.run.is_empty() && (his || closed || i.kind == PAGE || i.group != HOLDS && session.is_none()));
        self.change_items(|i| i.pane == name, |i| {
            i.pane.clear();
            i.session = session.clone().or(i.session.take());
        });
    }

    /// `ph waiting --add`, `--look`, `--change` and `--drop`: the phantom, and nobody else, puts a row there for a pane, says it in other
    /// words and takes it out, the last two by the number of the row. What a dialog asks is not its to take away while the program
    /// that asks lives. A pane's name takes out what its session said, never what the phantom has put up for it: that goes by its number.
    pub(super) fn edit_row(&mut self, r: &Req) -> Result<String, String> {
        if r.from != PHANTOM || self.lead().is_none() {
            return Err("only the phantom changes the list, from its own pane".into());
        }
        let by_row = r.a > 0;
        if r.text.is_empty() || by_row != r.pane.is_empty() || r.state != "drop" && by_row != (r.state == "change") {
            return Err(crate::rows::usage("waiting"));
        }
        let (row, says) = (by_row.then_some(r.a as u64), r.text.clone());
        let its = |i: &Item| i.group != HOLDS || i.kind == ASKED || i.kind == NEEDS && i.run != MAC || i.run.is_empty() && self.pane_named(&i.pane).is_none_or(|p| !p.exit.is_empty());
        let of = |i: &Item| its(i) && row.map_or(i.pane == r.pane, |n| i.n == n);
        if r.state == "drop" {
            let (put, which): (Vec<_>, Vec<_>) = self.inbox.open.iter().filter(|i| of(i)).map(|i| (i.n, i.held > 0, i.kind == ASKED)).partition(|i| i.2 && !by_row);
            for (n, held, _) in &which {
                self.is_read(&format!("{}{says}", if *held { BACK } else { OUT }), |i| i.n == *n);
            }
            let put: Vec<String> = put.iter().map(|i| i.0.to_string()).collect();
            let stays = if put.is_empty() { String::new() } else { format!("what you put up for {} stays: ph waiting --drop {} takes it out", r.pane, put.join(" or ")) };
            return match which.is_empty() {
                true if stays.is_empty() => Err("nothing is there that the phantom can take out".into()),
                true => Err(stays),
                false => Ok(stays),
            };
        }
        // A question that its session asked stays that question, whatever it is called: the answer to it ends the row.
        let known = self.inbox.open.iter().rfind(|i| of(i) && (r.state == "change" || r.state == "add" && i.held > 0)).map(|i| i.n);
        if let Some(n) = known {
            self.change_items(|i| i.n == n, |i| (i.own, i.says, i.held) = (i.said().into(), says.clone(), 0));
            // One that he has already keeps its one notification, whatever it is called now.
            self.announce_all();
            self.dirty = true;
            return Ok(n.to_string());
        }
        let p = self.pane_named(&r.pane).filter(|_| r.state != "change").ok_or_else(|| format!("no row {} waits", r.a))?;
        if r.state == "look" && !p.to_try.is_empty() {
            return Err(format!("nobody but {} has tried it, so it is not ready for the host user: {}", p.name, p.to_try));
        }
        let (group, kind) = if r.state == "look" { (READ, "") } else { (HOLDS, ASKED) };
        let new = self.item(p, group, kind, says);
        self.comes(new);
        let there = self.inbox.open.iter().rfind(|i| i.pane == r.pane && i.group == group && i.says == r.text);
        there.map(|i| i.n.to_string()).ok_or("the host user marked that very row as read, and nobody has answered it since: say it in other words, or leave it".into())
    }

    fn change_items(&mut self, which: impl Fn(&Item) -> bool, how: impl Fn(&mut Item)) {
        let Inbox { open, read, .. } = &mut self.inbox;
        let changed: Vec<Item> = open.iter_mut().chain(read).filter(|i| which(i)).map(|i| {
            how(i);
            i.clone()
        }).collect();
        changed.iter().for_each(|i| self.keep_item(i));
    }

    /// ph itself stopped while the agent in this pane worked (cut.rs). The phantom has it until `held`, or it is a row at once with 0.
    pub(super) fn broke_off(&mut self, id: PaneId, session: Option<Session>, says: String, held: i64) {
        let Some(p) = self.panes.get(&id) else { return };
        let new = self.item(p, BROKE, "", says);
        self.comes(Item { agent: session.as_ref().map(|s| s.agent.clone()).unwrap_or(new.agent), session, held, ..new });
    }

    /// After a start: the rows of panes that have not come back.
    pub fn check_items(&mut self) {
        let here: Vec<String> = self.panes.values().map(|p| p.name.clone()).collect();
        self.change_items(|i| !i.pane.is_empty() && !here.contains(&i.pane), |i| i.pane.clear());
        self.is_read("closed", |i| i.kind == PAGE);
    }

    /// The runs that stopped short and the Mac say themselves what waits: the rows are made to be
    /// as `now`, those of runs or that of the Mac.
    fn match_items(&mut self, mac: bool, now: Vec<Item>) {
        let runs: Vec<String> = now.iter().map(|i| i.run.clone()).collect();
        self.is_read("settled", |i| !i.run.is_empty() && !i.kept && (i.run == MAC) == mac && !runs.contains(&i.run));
        now.into_iter().for_each(|i| self.arrives(i));
    }

    pub(super) fn match_runs(&mut self) {
        let text = |v: &Value| v.as_str().unwrap_or("").to_string();
        let since = |v: &Value| clock::epoch() - (auto::now() - v.as_i64().unwrap_or(0)).max(0);
        let now: Vec<Item> = self.auto_needs().iter().map(|r| Item { group: HOLDS.into(), kind: NEEDS.into(), says: text(&r["needs"]), who: text(&r["name"]), run: text(&r["run_id"]), since: since(&r["since"]), ..Default::default() }).collect();
        // That the agent of a run finished a turn is no news of its own once the run is settled.
        let over: Vec<String> = self.inbox.open.iter().filter(|i| !i.run.is_empty() && !now.iter().any(|n| n.run == i.run)).map(|i| i.who.clone()).collect();
        let panes: Vec<String> = self.panes.values().filter(|p| over.contains(&p.auto)).map(|p| p.name.clone()).collect();
        self.is_read("settled", |i| i.group == READ && panes.contains(&i.pane));
        self.match_items(false, now);
    }

    pub(super) fn match_mac(&mut self) {
        let now = self.mac_needs().map(|(says, _)| Item { group: HOLDS.into(), kind: NEEDS.into(), says: says.into(), who: "the Mac".into(), run: MAC.into(), since: clock::epoch(), ..Default::default() });
        self.match_items(true, now.into_iter().collect());
    }

    // ---- what the lists ask ----

    /// All that is unread, the newest first. A run stands for the pane its agent is still in.
    pub(super) fn waiting(&self) -> Vec<Item> {
        let mut all = self.inbox.open.clone();
        for r in self.auto_needs().iter().filter(|r| r["pane"] != "" && self.inbox.open.iter().any(|i| i.held == 0 && r["run_id"] == i.run.as_str())) {
            let pane = r["pane"].as_str().unwrap_or("");
            all.retain(|i| i.pane != pane);
            all.iter_mut().filter(|i| i.run == r["run_id"].as_str().unwrap_or("")).for_each(|i| i.pane = pane.into());
        }
        all.retain(Item::unread);
        self.in_order(all)
    }

    fn in_order(&self, mut all: Vec<Item>) -> Vec<Item> {
        // As it is called now. When its agent has gone and nobody named the pane, it keeps the name it had. Each pane once: it
        // can have hundreds of rows.
        let mut names: BTreeMap<String, Option<String>> = BTreeMap::new();
        for i in all.iter_mut().filter(|i| i.run.is_empty() && !i.pane.is_empty()) {
            let now = names.entry(i.pane.clone()).or_insert_with(|| {
                let p = self.pane_named(&i.pane)?;
                let row = self.row(p);
                (!row.agent.is_empty() || !p.given().is_empty()).then_some(row.name)
            });
            i.who = now.clone().unwrap_or(std::mem::take(&mut i.who));
        }
        all.sort_by_key(|i| std::cmp::Reverse((i.since, i.n)));
        all
    }

    /// The rows of the sidebar, the newest first: what is unread, what is snoozed, and what is read.
    pub(super) fn side_items(&self) -> Vec<Item> {
        let mut all = self.waiting();
        all.extend(self.inbox.open.iter().filter(|i| i.snoozed() && i.held == 0).chain(self.inbox.read.iter().filter(|i| i.held == 0)).cloned());
        self.in_order(all)
    }

    pub(super) fn items_changed(&self) -> u64 {
        self.inbox.changed.get()
    }

    /// The row that he marked as read or snoozed last, if it is still so.
    pub(super) fn last_marked(&mut self) -> Option<Item> {
        while let Some(n) = self.inbox.marked.pop() {
            let i = self.inbox.open.iter().chain(&self.inbox.read).find(|i| i.n == n && !i.unread()).cloned();
            if i.is_some() {
                return i;
            }
        }
        None
    }

    /// When what a pane waits for began, and its number, if it does wait, also for the phantom: the oldest of it.
    pub(super) fn waits_since(&self, p: &Pane) -> Option<(i64, u64)> {
        self.inbox.open.iter().filter(|i| i.pane == p.name && !i.snoozed()).map(|i| (i.since, i.n)).min()
    }

    /// The same by what matters most: what holds up work, what broke off, what is to read, and in each the oldest.
    pub(super) fn urgency(&self, p: &Pane) -> Option<(usize, i64, u64)> {
        let group = |i: &Item| GROUPS.iter().position(|g| *g == i.group).unwrap_or(GROUPS.len());
        self.inbox.open.iter().filter(|i| i.pane == p.name && i.unread()).map(|i| (group(i), i.since, i.n)).min()
    }

    fn pane_named(&self, name: &str) -> Option<&Pane> {
        self.panes.values().find(|p| p.name == name && !name.is_empty())
    }

    /// As what the status line counts it.
    pub(super) fn counted_as(&self, i: &Item) -> &'static str {
        match state_of(i) {
            State::Blocked if !i.run.is_empty() || self.pane_named(&i.pane).is_some_and(|p| p.state == State::Working) => draw::NEEDS_YOU,
            state => state.word(),
        }
    }

    /// For the snapshot, the newest first.
    pub(super) fn waiting_json(&self) -> Value {
        let all = self.waiting();
        // Its clock is ahead of the machine's in a test.
        let ahead = clock::ahead();
        all.iter().map(|i| {
            let p = self.pane_named(&i.pane);
            let state = if !i.run.is_empty() { "blocked" } else { p.map_or("gone", |p| self.shown_now(p).word()) };
            let mut v = json!({"pane": i.pane, "tab": 0, "group": i.group, "who": i.who, "state": state, "kind": i.kind, "message": i.says, "n": i.n, "waiting_since": i.since - ahead});
            if let Some((p, t)) = p.and_then(|p| Some((p, self.tab_of(p.id)?))).filter(|_| i.run.is_empty()) {
                (v["tab"], v["tab_name"], v["needs"]) = (json!(self.number_of(t)), json!(self.tabs[t].name), json!(p.needs));
            } else {
                (v["tab_name"], v["needs"]) = (json!(i.who), json!(if i.kind == NEEDS { &i.says } else { "" }));
            }
            if !i.run.is_empty() && i.run != MAC {
                v["run_id"] = json!(i.run);
            }
            v
        }).collect()
    }

    /// What the phantom has and he does not see, a line each, for `ph waiting`.
    pub(super) fn held_json(&self) -> Value {
        self.inbox.open.iter().filter(|i| i.held > 0).map(|i| format!("a row at {} unless it sees to it: {} {}: {}  #{}", auto::clock(i.held), i.pane, i.who, i.words(), i.n)).collect()
    }

    // ---- the rows of the sidebar ----

    pub(super) fn item_at(&self, id: PaneId) -> Option<Item> {
        self.side_items().into_iter().find(|i| line_id(i) == id)
    }

    /// The row of the pane he is in.
    pub(super) fn item_line(&self, pane: Option<PaneId>) -> PaneId {
        let name = self.name_of(pane);
        self.waiting().iter().find(|i| i.pane == name && !name.is_empty()).map_or(0, line_id)
    }

    /// Enter: its session is in front of him, in its pane, or resumed in a new tab if that is gone. That is read then.
    pub(super) fn open_item(&mut self, i: &Item) {
        self.inbox.marked.extend(Some(i.n).filter(|_| i.unread()));
        if !i.pane.is_empty() || !i.run.is_empty() || i.session.is_some() {
            self.is_read(OPENED, |o| o.n == i.n);
        }
        if let Some(id) = self.pane_named(&i.pane).map(|p| p.id) {
            (self.list, self.side_keys) = (None, None);
            return self.focus_pane(id);
        }
        if i.run == MAC {
            return self.say(&i.who, i.says.clone());
        }
        if !i.run.is_empty() {
            return self.go_on_with(&i.who, &i.run);
        }
        if i.session.is_none() && i.group == READ {
            self.is_read(OPENED, |o| o.n == i.n);
            return self.say(&i.who, i.says.clone());
        }
        let Some(s) = &i.session else { return self.say(&i.who, "its pane is gone, and no session is known to resume: Backspace marks it read".into()) };
        let there = self.panes.values().find(|p| p.agent.as_ref().is_some_and(|a| a.id == s.id)).map(|p| p.id);
        let place = self.place_of(&s.id);
        let id = match there.map_or_else(|| self.open(None, Dir::H, "", Vec::new(), &i.folder, &place), Ok) {
            Ok(id) => id,
            Err(e) => return self.say(&i.who, e),
        };
        if there.is_none() {
            self.panes[&id].input.send((crate::told::again(s.back(), &s.agent, !place.is_empty(), false) + "\r").into_bytes());
        }
        let name = self.name_of(Some(id));
        self.change_items(|o| o.pane.is_empty() && o.session.as_ref().is_some_and(|o| o.id == s.id), |o| o.pane = name.clone());
        (self.list, self.side_keys) = (None, None);
        self.focus_pane(id);
        self.mark_seen();
    }

    /// Backspace: he needs it no more, also if its session still asks.
    pub(super) fn dismiss(&mut self, i: &Item) {
        self.inbox.marked.push(i.n);
        self.is_read(DISMISSED, |o| o.n == i.n);
    }

    /// `X`: all that is unread. What is snoozed comes back at its time.
    pub(super) fn dismiss_all(&mut self) {
        self.is_read(DISMISSED, Item::unread);
    }

    /// `D`: it is unread again.
    pub(super) fn undo_read(&mut self, i: &Item) {
        self.inbox.open.extend(self.inbox.read.extract_if(.., |o| o.n == i.n));
        self.change_items(|o| o.n == i.n, |o| (o.left, o.how, o.until, o.away, o.kept) = (0, String::new(), 0, false, true));
        self.notify.known(i.n); // by his own hand
        self.dirty = true;
    }

    /// `s`: not now.
    pub(super) fn snooze(&mut self, i: &Item) {
        self.inbox.marked.push(i.n);
        self.change_items(|o| o.n == i.n && o.left == 0, |o| o.until = clock::epoch() + SNOOZE);
        self.notify.gone(i.n);
        self.dirty = true;
    }

    /// When the next one comes back, or is a row without the phantom. Looked at once a minute, since a Mac that sleeps stops the clock of the waits.
    pub(super) fn snooze_due(&self) -> Option<Instant> {
        let until = self.inbox.open.iter().map(|i| i.until.max(i.held)).filter(|u| *u > 0).min()?;
        let due = Instant::now() + Duration::from_secs((until - clock::epoch()).clamp(0, 60) as u64);
        Some(self.inbox.deaf.map_or(due, |t| due.min(t + GONE)))
    }

    pub(super) fn end_snoozes(&mut self) {
        // While ph stops, the phantom's pane closes too, and is back after the start.
        let hears = self.phantom_hears();
        self.inbox.heard |= hears;
        // After a start it may take longer than a minute to come back, with all the others. Until ph has heard of it once only the
        // 10 minutes count, unless it has no pane to come back in.
        let deaf = !hears && (self.inbox.heard || self.lead().is_none()) && self.shutting.is_none() && self.inbox.open.iter().any(|i| i.held > 0);
        self.inbox.deaf = deaf.then(|| self.inbox.deaf.unwrap_or_else(Instant::now));
        let gone = self.inbox.deaf.is_some_and(|t| t.elapsed() >= GONE);
        let over = |i: &Item| i.left == 0 && (i.until > 0 && !i.snoozed() || i.held > 0 && (gone || i.held <= clock::epoch()));
        if self.inbox.open.iter().any(over) {
            self.change_items(over, |i| (i.until, i.held) = (0, 0));
            self.announce_all();
            self.dirty = true;
        }
    }

    /// The heading with how many are unread, and the rows: the logo or the sign, who, for how long, and the words, the
    /// whole of them once it is selected. Made for 20 columns, and roomier in more.
    pub(super) fn item_lines(&self, all: &[Item], at: PaneId, front: &str, w: i32, b: &Brush) -> Vec<Line> {
        let mut out = Vec::new();
        let many = all.iter().filter(|i| i.unread()).count();
        if many > 0 {
            out.push(Line { head: true, text: b.light(" NEEDS YOU", State::Blocked), right: vec![(many.to_string(), Style { bold: true, ..b.state(State::Blocked) })], ..Default::default() });
        } else {
            let words = super::list::wrap(NOTHING, w - 2, 2).into_iter().map(|l| Line { text: vec![(format!(" {l}"), draw::fg(draw::DIM))], ..Default::default() });
            out.extend(std::iter::once(Line::default()).chain(words).chain((!all.is_empty()).then(Line::default)));
        }
        let narrow = w < super::list::NARROW;
        for i in all {
            // Its reason has the colour that its state has on a tab: amber waits for him, red broke off, green is done.
            let holds = i.group == HOLDS;
            let state = state_of(i);
            let id = line_id(i);
            let dim = !i.unread();
            let wash = if id == at { 2 } else { (i.pane == front && !front.is_empty() && !dim) as u8 };
            let sign = if dim { b.sign(&i.agent, State::Idle, true) } else if b.logos() { b.sign(&i.agent, state, false) } else { (format!("{} ", draw::mark(state, true)), b.state(state)) };
            let secs = clock::epoch() - i.since;
            let age = if i.snoozed() { format!("{}{}", if narrow { "" } else { "back " }, auto::clock(i.until)) } else if narrow { super::list::span(secs.max(0) as u64) } else { waiting::long(secs) };
            // The blank and the sign before the name, and 2 blanks round the age.
            let who = told_apart(i, all, w - 6 - columns(&age));
            out.push(Line { pane: Some(id), text: vec![(" ".into(), Style::default()), sign, (who, if dim { draw::fg(draw::DIM) } else { Style { bold: true, ..draw::fg(draw::BRIGHT) } })], right: vec![(age, if dim { draw::fg(draw::GREY) } else if holds { draw::fg(warmth(secs)) } else { b.state(state) })], wash, ..Default::default() });
            let ink = draw::fg(if id == at || holds && !dim { draw::BRIGHT } else { draw::DIM });
            let (indent, most) = (indent(w), if id == at { ALL_WORDS } else { WORDS });
            // A line that only he sees who asks: at 20 columns each one is taken from the questions.
            let of = self.pane_named(&i.pane).filter(|p| id == at && self.is_hidden(p.id)).map(|p| self.panes.get(&p.by).map_or("hidden".into(), |by| format!("hidden, of {}", self.row(by).name)));
            out.extend(of.into_iter().flat_map(|l| super::list::wrap(&l, w - 1 - indent as i32, 2)).map(|l| Line { pane: Some(id), text: vec![(format!("{:indent$}{l}", ""), draw::fg(draw::DIM))], wash, ..Default::default() }));
            out.extend(super::list::wrap(&i.words(), w - 1 - indent as i32, most).into_iter().map(|l| Line { pane: Some(id), text: vec![(format!("{:indent$}{l}", ""), ink)], wash, ..Default::default() }));
        }
        out
    }
}

/// The state that its reason has the colour of: what it holds up is blocked, what broke off failed, and what is to read is done.
fn state_of(i: &Item) -> State {
    match i.group.as_str() {
        HOLDS => State::Blocked,
        BROKE => State::Error,
        _ => State::Done,
    }
}

/// Its name in `room` columns. One that has to be cut, and begins as another one that waits
/// does, keeps its end, which is what tells the two apart.
fn told_apart(i: &Item, all: &[Item], room: i32) -> String {
    let (n, room) = (i.who.chars().count(), room.max(2) as usize);
    let start: String = i.who.chars().take(room - 1).collect();
    if columns(&i.who) <= room as i32 || !all.iter().any(|o| o.who != i.who && o.who.starts_with(&start)) {
        return i.who.clone();
    }
    format!("…{}", i.who.chars().skip(n + 1 - room).collect::<String>())
}

/// How far in its words stand.
fn indent(w: i32) -> usize {
    if w < super::list::NARROW { 2 } else { 3 }
}

pub(super) fn line_id(i: &Item) -> PaneId {
    id_of(&format!("waits {}", i.n))
}

/// With how its program ended, if ph knows.
fn broke(exit: &str) -> String {
    let how = if exit.starts_with("sig") { "killed" } else { "ended" };
    format!("{how} at {}, work was running", auto::clock(clock::epoch()))
}

/// The colour of the age of what holds up work: grey, and amber after an hour. Never red: that is for what broke off.
fn warmth(secs: i64) -> Rgb {
    mix(draw::GREY, draw::state_color(State::Blocked), (secs.max(0) as f32 / 3600.0).min(1.0))
}

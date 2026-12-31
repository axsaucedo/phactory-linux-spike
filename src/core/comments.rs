// What he leaves on a page of `ph view` goes to the session that opened it, however the page ends, and he sees at once how
// much went to whom. Who gets it is in a file beside the comments from the moment the page opens (`notes::owed`), and goes
// once it is settled, so it holds over a restart and a crash. It goes the way of `ph tell` (tell.rs), with the same guards.
// And where he is when a page is closed. Not here: the comments themselves (notes.rs), and those on the page beside the
// phantom, which reach it while that stays open (lead/panel.rs).
use super::pane::Pane;
use super::{Core, PaneId};
use crate::state::State;
use crate::clock::{self, Instant};
use crate::find;
use crate::notes;
use crate::proto::Req;
use crate::waiting::{BROKE, Item};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

/// How long the status line says what became of the comments.
const SAID: Duration = Duration::from_secs(8);
/// After a start a session has so long to come back before it counts as gone.
const BACK: Duration = Duration::from_secs(30);
/// When it is tried again to write comments that could not be written.
const AGAIN: Duration = Duration::from_secs(10);

/// A page and the session that is to have the comments on it.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub(super) struct Page {
    /// The document, as it was named.
    of: String,
    /// The pane of the session, empty if he opened the page from a shell.
    to: String,
    /// He opened it himself, by a click on a link in that pane: the session hears only of comments.
    click: bool,
    /// He has closed it himself.
    closed: bool,
    /// Where the comments are once the page is closed.
    #[serde(skip)]
    file: PathBuf,
    /// How many are in it, as `notes::count` says.
    #[serde(skip)]
    has: (usize, usize, String),
    /// That file could not be written, and everybody was told so: the next try.
    #[serde(skip)]
    again: Option<Instant>,
    /// He has seen that they were sent, or that they are held.
    #[serde(skip)]
    said: bool,
}

/// Those of the last ph, until their sessions are back, and those whose comments are not written yet.
#[derive(Default)]
pub(super) struct Owed {
    all: Vec<Page>,
    start: Option<Instant>,
}

fn many(n: usize) -> String {
    match n {
        0 => "no comments".into(),
        1 => "1 comment".into(),
        n => format!("{n} comments"),
    }
}

impl Page {
    /// In the words of the session that opened it.
    fn message(&self) -> String {
        let (n, open, early) = (self.has.0, self.has.1, self.has.2.as_str());
        let closed = match (early, self.click) {
            ("", true) => format!("the host user has closed {}, which they opened by a click on a link in your pane", self.of),
            ("", false) => format!("the host user has closed {}, which you opened for them", self.of),
            (why, _) => format!("{} was closed early, and not by the host user on the page itself: {why}", self.of),
        };
        if n + open == 0 {
            return format!("From ph: {closed}. They left no comments, which does not say that they agree.");
        }
        let open = if open > 0 { ", and one that they had not finished" } else { "" };
        format!("From ph: {closed}. They left {}{open}, in {}\nRead that file and see to each.", many(n), self.file.display())
    }

    /// For him to read.
    fn path(&self) -> String {
        find::short(&self.file.to_string_lossy())
    }

    fn settled(&self) {
        let _ = std::fs::remove_file(notes::owed(&self.file));
    }
}

impl Core {
    /// The request `run`, of a page whose block for a shell the host user wants to run. It is written into the ledger here, and
    /// what asks opens the shell.
    pub(super) fn run_block(&self, r: &Req) -> Result<String, String> {
        let page = self.panes.values().filter(|p| !r.claims && r.from == p.name).find_map(|p| Some((p, p.notes.as_ref()?)));
        let (p, notes) = page.ok_or("only a page of ph view runs a block; nothing was run")?;
        if !p.just_keyed(5) {
            return Err("not run: ph has seen no key of the host user on this page just now".into());
        }
        self.ledger(&format!("run from the page {} by keys from a terminal window: {}", notes.of, serde_json::json!(r.text)))?;
        Ok(serde_json::json!({"at": self.name_of(Some(self.under(p.id))), "cwd": p.cwd}).to_string())
    }

    /// A page of `ph view` has opened: who opened it.
    pub(super) fn page_opened(&mut self, id: PaneId, r: &Req) {
        let from = self.panes.values().find(|p| p.name == r.from && !r.from.is_empty());
        let to = from.filter(|p| self.has_agent(p)).map_or(String::new(), |p| p.name.clone());
        let page = Page { of: r.title.clone(), to, click: r.click, file: PathBuf::from(&r.notes), ..Default::default() };
        if !page.to.is_empty()
            && let Err(e) = std::fs::write(notes::owed(&page.file), serde_json::to_vec(&page).unwrap_or_default())
        {
            self.say("ph view", format!("after a restart of ph nobody would know whose the comments are: {e}"));
        }
        self.panes.entry(id).and_modify(|p| (p.notes, p.was) = (Some(page), Some(id)));
    }

    fn has_agent(&self, p: &Pane) -> bool {
        p.own.0 != State::None || self.fg_info(p).agent.is_some()
    }

    /// If the pane is a page of `ph view`, its comments are there from now on, and go to its session. Always before
    /// anybody hears that it is closed, or whoever waits for that reads too early.
    pub(super) fn end_notes(&mut self, id: PaneId, early: Option<&str>) {
        let Some(mut page) = self.panes.get_mut(&id).and_then(|p| p.notes.take()) else { return };
        page.closed = early.is_none();
        let ended = notes::end(&page.file, early);
        // Else the next ph sees to it.
        if self.shutting.is_some() {
            return;
        }
        let itself = self.panes.get(&id).is_some_and(|p| p.closer == page.to);
        let waits = self.waits_for_end(&page.to, id);
        self.page_over(page, ended, itself, waits);
    }

    /// Its comments are written, or they are not: what is known of how many there are is only what is in that file.
    /// `itself`: the session closed it. `waits`: it waits for the end of that pane.
    fn page_over(&mut self, mut page: Page, ended: std::io::Result<()>, itself: bool, waits: bool) {
        page.has = match ended.and_then(|()| notes::count(&page.file)) {
            Ok(has) => has,
            Err(e) => return self.not_written(page, &e),
        };
        if page.again.is_some() {
            let draft = find::short(&notes::draft(&page.file).to_string_lossy());
            self.is_read("written", |i| i.group == BROKE && i.says.ends_with(&draft));
        }
        let n = page.has.0;
        let nothing = n + page.has.1 == 0;
        let to = self.pane_by_name(&page.to).filter(|_| !page.to.is_empty());
        // It has the file's name, and hears of the end from its wait or from its own command.
        let hears = to.is_some() && (nothing && itself || waits);
        if page.to.is_empty() || page.click && nothing || hears {
            let whose = match (hears, nothing) {
                (true, false) => format!("{} sent to {}", many(n), self.whom(&page)),
                (false, false) => format!("{}, in {}", many(n), page.path()),
                _ => many(0),
            };
            self.said(&page, whose);
            page.settled();
            return;
        }
        self.send(page);
    }

    /// The file of the comments cannot be written. They are in the draft, which stays; he and the session are told once where,
    /// and it is tried again until it is written, by the next ph too.
    fn not_written(&mut self, mut page: Page, e: &std::io::Error) {
        let draft = notes::draft(&page.file);
        let gone = e.kind() == std::io::ErrorKind::NotFound && !draft.exists();
        if page.again.is_none() {
            let (at, file) = (find::short(&draft.to_string_lossy()), page.path());
            let says = if gone { format!("the comments are not there: {e} · {file}") } else { format!("the comments cannot be written to {file}: {e}. They are in {at}") };
            eprintln!("ph: {}: {says}", page.of);
            self.said(&page, says.clone());
            self.comes(Item { group: BROKE.into(), says: format!("{}: {says}", page.of), who: if page.to.is_empty() { "ph view".into() } else { self.whom(&page) }, since: clock::epoch(), ..Default::default() });
            if let Some(to) = self.pane_by_name(&page.to).filter(|_| !page.to.is_empty()) {
                let more = if gone { "How many there were is not known." } else { "How many there are is not said here: read them there. ph tries again, and tells you when they are in their place." };
                self.tell_from_ph(to, format!("From ph: {} is closed, and {says}\n{more}", page.of));
            }
        }
        if gone {
            return page.settled();
        }
        page.again = Some(Instant::now() + AGAIN);
        // Also for one that he opened from a shell: the next ph then knows that he had closed it.
        let _ = std::fs::write(notes::owed(&page.file), serde_json::to_vec(&page).unwrap_or_default());
        self.owed.all.push(page);
    }

    fn send(&mut self, page: Page) {
        match self.pane_by_name(&page.to) {
            Some(to) => {
                let text = page.message();
                self.tell_of_page(to, text, page);
            }
            None => self.undelivered(page, "its pane is closed"),
        }
    }

    /// How he calls that session.
    fn whom(&self, page: &Page) -> String {
        let id = self.pane_by_name(&page.to);
        if id.is_some() && id == self.lead() { "the phantom".into() } else { id.map(|id| self.called(id)).filter(|n| !n.is_empty()).unwrap_or(page.to.clone()) }
    }

    fn said(&mut self, page: &Page, what: String) {
        self.notice = Some((page.of.clone(), what, Instant::now() + SAID));
        self.dirty = true;
    }

    /// How far its message has come: typed, or held with why.
    pub(super) fn page_on_its_way(&mut self, page: &mut Page, held: Option<&str>) {
        if std::mem::replace(&mut page.said, true) {
            return;
        }
        let n = page.has.0;
        let to = self.whom(page);
        self.said(page, match held {
            _ if n == 0 => many(0),
            None => format!("{} sent to {to}", many(n)),
            Some(why) => format!("{} for {to}, held: {why}", many(n)),
        });
    }

    pub(super) fn page_arrived(&mut self, mut page: Page) {
        self.page_on_its_way(&mut page, None);
        page.settled();
    }

    /// Nobody has them: he is told, and a row in his list says where they are.
    pub(super) fn undelivered(&mut self, page: Page, why: &str) {
        page.settled();
        let (n, open) = (page.has.0, page.has.1);
        if n + open == 0 {
            return self.said(&page, many(0));
        }
        let (to, what) = (self.whom(&page), if n == 0 { "an unfinished comment".into() } else { many(n) });
        self.said(&page, format!("{what} did not reach {to}: {why} · {}", page.path()));
        // Of no pane, or it would be read as soon as that goes on with something else.
        self.comes(Item { group: BROKE.into(), says: format!("{what} on {} did not reach {to}: {why}. Read {}", page.of, page.path()), who: to, since: clock::epoch(), ..Default::default() });
    }

    // ---- after a start ----

    /// The pages that were open when the last daemon stopped, and what it had not delivered. Before the first request,
    /// or it would end one of now.
    pub fn end_left_notes(&mut self) {
        let Some(dir) = self.dir() else { return };
        notes::end_left(&dir);
        self.owed.all = notes::left_owed(&dir).into_iter().filter_map(|(file, text)| Some(Page { file, ..serde_json::from_slice(&text).ok()? })).collect();
        self.owed.start = Some(Instant::now());
    }

    /// Comments that a session has not had yet.
    pub(super) fn still_owed(&self) -> Vec<String> {
        self.owed.all.iter().map(|p| format!("the comments on {} have not reached {}", p.of, if p.to.is_empty() { "anybody" } else { &p.to })).collect()
    }

    pub(super) fn owed_due(&self) -> Option<Instant> {
        let start = self.owed.start.map(|s| s + BACK);
        self.owed.all.iter().filter_map(|p| p.again.or(start)).min()
    }

    /// Whenever something happens for as long as one is owed: to each session once it is back.
    pub(super) fn see_to_owed(&mut self) {
        if self.owed.all.is_empty() || self.shutting.is_some() {
            return;
        }
        let now = Instant::now();
        let late = self.owed.start.is_some_and(|s| now >= s + BACK);
        let all = std::mem::take(&mut self.owed.all);
        let is_due = |p: &Page| p.again.map_or_else(|| late || self.pane_by_name(&p.to).is_none_or(|id| self.is_back(id)), |t| now >= t);
        let (now, later): (Vec<Page>, _) = all.into_iter().partition(is_due);
        self.owed.all = later;
        for page in now {
            let ended = if page.file.exists() { Ok(()) } else { notes::end(&page.file, None) };
            self.page_over(page, ended, false, false);
        }
    }

    // ---- where he is then ----

    /// After every message: he has come to a page for the first time, from the pane that was in front before it.
    pub(super) fn note_page(&mut self, before: PaneId) {
        if let Some(p) = self.focus().and_then(|id| self.panes.get_mut(&id)).filter(|p| p.was == Some(p.id)) {
            p.was = Some(before);
        }
    }

    /// Where a page leaves him that he closes, or that ends in front of him: in the pane that he came to it from, and if
    /// that is gone with the session that opened it.
    pub(super) fn back_from(&self, id: PaneId) -> Option<PaneId> {
        let p = self.panes.get(&id).filter(|_| self.shutting.is_none() && self.popup.is_none() && self.focus() == Some(id))?;
        [p.was?, p.by].into_iter().find(|b| *b != id && self.tab_of(*b).is_some())
    }
}

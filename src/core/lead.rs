// The way in to the phantom (the `lead` in this code): the one session that is always a key away, behind the φ at the
// left of the tab row. One setting says which it is (`ph set phantom=...`), and that is a command
// that starts it; what it is and what it can do is that command's business.
//
// The lead is the pane called `phantom`, unless the setting is off. The command opens it
// itself, with `ph new -n phantom`, and is over then: so the program can choose its folder and
// arguments anew each time, or find that the pane is open.
use super::{Core, Node, PaneId, Tab, layout};
use crate::state::State;
use crate::client::{self, PHANTOM as LEAD};
use crate::clock::Instant;
use crate::proto::Req;
use crate::pty;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::Duration;

const OFF: &str = "the phantom is off: ph set phantom=claude turns it on";
/// Claude Code itself (lead.rs beside main.rs), or none. The first is what a new ph has.
pub(super) const USE: [&str; 2] = ["claude", "off"];

/// What runs in the pane of the page beside it (lead/panel.rs), and how that pane is known.
pub(super) const PANEL: &str = "phantom-panel";
/// So many columns the phantom keeps, or no page comes. The host user's phantom, 27 December 2026.
const LEAST: i32 = 80;
/// And the page has so many, or it could not be read.
const PAGE: i32 = 40;

/// So often in so long either of them may end by itself. Then it stays as it is, with what it said.
const FALLS: usize = 3;
const WITHIN: Duration = Duration::from_secs(60);

/// So long it is said why there is no page: he looks for it, and the line at the bottom is not where.
const SAID: Duration = Duration::from_secs(8);

#[derive(Default)]
pub(super) struct Lead {
    /// One of USE, empty as long as he has chosen none, or a line of his own for /bin/sh. Off: a pane of that name is like any other.
    pub(super) cmd: String,
    /// Every how many minutes it looks at sessions that ended a turn and did not say how (lead/wait.rs). 0: never.
    pub(super) check: i64,
    /// The model that it starts with, empty for the one of ph (lead::MODEL beside main.rs).
    pub(super) model: String,
    /// `off`: no page of its tasks beside it (lead/panel.rs). Empty: that page. Else what he has there in its place: `floor`, or a command.
    pub(super) panel: String,
    /// The command of the second view of that page, which Tab shows. Empty: none.
    pub(super) map: String,
    /// Where the history of its notes is sent (lead/keep.rs). Empty: nowhere.
    pub(super) backup: String,
    /// The address that they said yes to by a key. ph.json has it for the next start, and only that is read there: the daemon waits for no file.
    pub(super) agreed: String,
    /// The answers that they typed on the Phactory Floor and that the phantom has not had yet. Only here: what stands in a file any
    /// program can write, also the line in the ledger. A restart of ph forgets them, and they are then said to be not proven.
    typed: Vec<String>,
    /// That page while there is no room for it: in no tab, and its program runs on.
    pub(super) away: Option<PaneId>,
    /// When one of the two ended by itself lately, so that ph does not start for ever what cannot run.
    fell: Vec<(PaneId, Instant)>,
    /// The window or the tabs have changed, so there may be room for that page now.
    pub(super) look: bool,
    /// The columns that the tabs had when that was looked at last.
    wide: i32,
    /// It is started with ph and with its setting. Not in a test, which says when.
    always: bool,
    /// ph began with no tab at all: the window that comes has a first one, and stands on the phantom.
    pub(super) first: bool,
    /// The process that runs that line now.
    starting: Option<i32>,
    /// He has been with it since that line began: then the end of the line does not take him there again.
    been: bool,
    /// The pane he was in before he came to it.
    from: Option<PaneId>,
}

impl Core {
    /// Which of USE it is, or his own command.
    pub(super) fn lead_use(&self) -> &str {
        if self.lead.cmd.is_empty() { USE[0] } else { &self.lead.cmd }
    }

    pub(super) fn lead(&self) -> Option<PaneId> {
        if self.lead_use() == "off" {
            return None;
        }
        self.panes.values().find(|p| p.name == LEAD).map(|p| p.id).filter(|id| self.tab_of(*id).is_some())
    }

    /// Its tab, which is always the last one, and has no number.
    pub(super) fn lead_tab(&self) -> Option<usize> {
        self.tab_of(self.lead()?)
    }

    /// Where the history of its notes may go (lead/keep.rs): `backup-to` is that address, `backup-yes` the person's yes to the one in `name`, from the
    /// page that asks for it, and `backup-wrong` what they have to know: it is a row of theirs, whether the phantom is there or not.
    pub(super) fn backup(&mut self, r: &Req) -> Result<String, String> {
        use crate::waiting::{BROKE, Item, READ};
        let to = self.lead.backup.clone();
        let agreed = self.lead.agreed == to;
        let (group, says) = match (r.text.as_str(), r.name.as_str()) {
            ("backup-to", _) if agreed || to.is_empty() => return Ok(to),
            ("backup-to", _) => (BROKE, format!("the notes of the phantom are sent nowhere: nobody said yes to {to} by a key. ph set backup={to} asks again")),
            ("backup-yes", to) => {
                self.may_add(r).map_err(|_| "only the person says yes to that, on the page that ph set backup=ADDRESS opens")?;
                crate::lead::keep::address(to)?;
                (self.lead.backup, self.lead.agreed) = (to.into(), to.into());
                self.save_settings();
                (READ, format!("the notes of the phantom go to {to} from now on. ph set backup=off ends it"))
            }
            (_, "public") => (BROKE, format!("anybody can read {to}, without a login. ph sends no more notes there, but those that were sent are open. Make that repository private")),
            (_, "unsaved") => (BROKE, "the history of the phantom's notes cannot be saved: ph cannot write in phantom.git in its folder".into()),
            _ => (BROKE, format!("the notes of the phantom have not reached {to} for a day: {}. ph tries again at the end of each of its turns", client::one_line(&r.title).chars().take(300).collect::<String>())),
        };
        self.comes(Item { group: group.into(), says, who: "the phantom's notes".into(), since: crate::clock::epoch(), ..Default::default() });
        Ok(String::new())
    }

    /// How many tabs have a number: all but the lead's and the hidden ones.
    pub(super) fn numbered(&self) -> usize {
        let lead = self.lead_tab();
        self.tabs.iter().enumerate().filter(|(ti, t)| !t.hidden && Some(*ti) != lead).count()
    }

    /// The tabs with a number, the hidden ones, of which the row draws the first if he visits it, and the lead's: so a
    /// new tab, which goes to the end, changes no number.
    pub(super) fn order_tabs(&mut self) {
        let (front, lead) = (self.front(), self.lead_tab().map(|ti| self.tabs[ti].active));
        let place = |t: &Tab| if Some(t.active) == lead { 3 } else if !t.hidden { 0 } else if Some(t.active) == front { 1 } else { 2 };
        if !self.tabs.is_sorted_by_key(place) {
            self.tabs.sort_by_key(place);
            self.cur = front.and_then(|f| self.tab_of(f)).unwrap_or(self.cur);
        }
    }

    /// Where he is while that is not the lead, to lead him back there, and where he has been.
    pub(super) fn note_place(&mut self) {
        if self.lead_tab() != Some(self.cur) {
            self.lead.from = self.front();
        } else {
            self.lead.been = true;
        }
        self.note_trail();
        self.note_visit();
    }

    /// Where he goes if the lead's pane `id` closes in front of him, or that of a hidden session which he visits.
    pub(super) fn after_lead(&self, id: PaneId) -> Option<PaneId> {
        let visits = self.is_hidden(id) && self.tab_of(id).is_some_and(|t| matches!(self.tabs[t].root, Node::Leaf(_)));
        if visits { self.was_in(&[id]) } else { self.lead.from.filter(|_| self.lead() == Some(id)) }.filter(|_| self.front() == Some(id))
    }

    /// A click on φ, `C-a g`, `M-0` and `ph phantom`: to the lead, which is started if it is not
    /// open, and from it back to where he was. Says what is in front then.
    pub(super) fn go_lead(&mut self) -> Result<String, String> {
        if self.lead_use() == "off" {
            self.say(LEAD, OFF.into());
            return Err(OFF.into());
        }
        self.close_popup();
        self.note_place();
        let to = match self.lead() {
            None => return self.start_lead().inspect_err(|e| self.say(LEAD, e.clone())),
            Some(id) if self.lead_tab() != Some(self.cur) => id,
            Some(_) => match self.lead.from.filter(|p| self.tab_of(*p).is_some()).or(self.tabs.first().filter(|_| self.numbered() > 0).map(|t| t.active)) {
                Some(p) => p,
                None => return Err("there is no other tab to go back to".into()),
            },
        };
        self.focus_pane(to);
        if self.lead() == Some(to) {
            self.show_panel();
        }
        Ok(self.name_of(Some(to)))
    }

    /// The page of its tasks, wherever he has put it: the pane that ph itself opened for it, and none that a session starts with the
    /// same words.
    pub(super) fn panel(&self) -> Option<PaneId> {
        self.panes.values().find(|p| p.floor).map(|p| p.id).filter(|id| self.tab_of(*id).is_some())
    }

    /// An answer of the host user, from the program that stands there in place of that page: it goes to the phantom, and into the
    /// ledger if ph has seen a key of theirs there just now. The host user, 28 December 2026: "If i say yes in a card that is askin for
    /// permissions, THIS IS THE PROTECTION". That program sends it by one of its own, on a Mac that may be busy, so not 5 seconds.
    pub(super) fn floor(&mut self, r: &Req) -> Result<String, String> {
        let page = self.panel().and_then(|id| self.panes.get(&id)).filter(|p| !r.claims && r.from == p.name);
        let page = page.ok_or("only the program beside the phantom sends an answer of the host user; nothing was sent")?;
        let text = r.text.trim_end();
        if text.trim().is_empty() || text.starts_with(char::is_whitespace) || crate::notes::each(text).len() != 1 {
            return Err("an answer is one message: its first line is not set in, and all others are; nothing was sent".into());
        }
        let typed = page.just_keyed(30);
        if let Some(before) = self.answer_comes(r, "", text).map_err(|e| format!("{e}; nothing was sent"))? {
            return Ok(before);
        }
        let sent = self.send_answer(text, typed);
        self.answer_sent(sent.is_ok());
        sent.map_err(|e| format!("{e}; nothing was sent"))?;
        if typed {
            self.lead.typed.push(text.into());
        }
        Ok(if typed { "typed" } else { "not typed" }.into())
    }

    fn send_answer(&self, text: &str, typed: bool) -> Result<(), String> {
        if typed {
            self.ledger(&format!("the host user answered on the Phactory Floor, by keys from a terminal window: {}", serde_json::json!(text)))?;
        }
        let path = format!("{}/phantom/page-comments.txt", self.dir().ok_or("ph has no folder for it")?);
        let add = |mut f: std::fs::File| {
            let was = f.metadata()?.len();
            // Half of it would reach the phantom as an answer.
            std::io::Write::write_all(&mut f, format!("{text}\n").as_bytes()).inspect_err(|_| _ = f.set_len(was))
        };
        std::fs::OpenOptions::new().create(true).append(true).open(&path).and_then(add).map_err(|e| format!("cannot write {path}: {e}"))
    }

    /// Whether they typed this answer, which the phantom's hook is putting into its turn now. Each counts once: the same words again, written into
    /// the file by a program, are not theirs.
    pub(super) fn was_typed(&mut self, r: &Req) -> Result<String, String> {
        if r.claims || !r.from.is_empty() && self.lead() != self.pane_by_name(&r.from) {
            return Err("only the phantom asks for that".into());
        }
        let text = r.text.trim_end();
        let at = self.lead.typed.iter().position(|t| t == text);
        self.answer_read(text, at.is_some());
        Ok(at.map(|i| self.lead.typed.remove(i)).map_or(String::new(), |_| "typed".into()))
    }

    /// The page of its tasks at the right of its tab, whenever the phantom that is Claude Code is there, however it came
    /// to be, unless it is off or he has closed it. The phantom has half of the tab, or `LEAST` columns if that is more, and
    /// the page the rest. An error says why there is no room for it.
    fn open_panel(&mut self) -> Result<(), String> {
        let Some(lead) = self.lead().filter(|id| self.panes[id].argv.get(1).is_some_and(|a| a == "phantom-run")) else { return Ok(()) };
        let Some((ti, dir)) = self.tab_of(lead).zip(self.dir()) else { return Ok(()) };
        if self.lead.panel == "off" || self.panel().is_some() {
            return Ok(());
        }
        let away = self.lead.away.filter(|id| self.panes.contains_key(id));
        if away.is_none() && self.ui.is_empty() {
            return Ok(()); // it comes with the first window
        }
        if let Some(why) = self.no_room_for_panel(lead, ti) {
            return Err(why);
        }
        let me = std::env::current_exe().map_or("ph".into(), |p| p.to_string_lossy().into_owned());
        if let Some(page) = away {
            self.tabs[ti].root.split(lead, page, layout::Dir::H);
            self.lead.away = None;
            self.relayout();
            self.keep_least(lead);
            self.relayout();
            return Ok(());
        }
        let was = self.view();
        match self.open(Some(lead), layout::Dir::H, "", vec![me, PANEL.into()], &format!("{dir}/phantom"), &[]) {
            Ok(id) => {
                self.panes.entry(id).and_modify(|p| p.floor = true);
                self.keep_least(lead);
                self.view_again(was, id);
                Ok(())
            }
            Err(e) => Err(format!("no page of its tasks: {e}")),
        }
    }

    /// Move the line between the two until the phantom has its columns, if the page keeps enough. A page that is there
    /// stays also where both have too little: he may be writing a note on it.
    fn keep_least(&mut self, lead: PaneId) {
        let Some((page, ti)) = self.panel().zip(self.tab_of(lead)).filter(|(p, ti)| self.tab_of(*p) == Some(*ti)) else { return };
        let boxes = self.tab_boxes(ti);
        let [has, left] = [lead, page].map(|id| boxes.get(&id).map_or(0, |b| layout::inner(*b, self.pad()).w));
        let more = LEAST - has;
        if more > 0 && left - more >= PAGE {
            self.tabs[ti].root.resize(lead, layout::Dir::H, more, &boxes);
        }
    }

    /// After a change of the window or the tabs. Why there is none is said when he goes there. The line between the two is
    /// moved only when the room has changed, as by the sidebar: where he drags it, it stays.
    pub(super) fn see_to_panel(&mut self) {
        if !std::mem::take(&mut self.lead.look) || self.shutting.is_some() {
            return;
        }
        let wide = self.area().w;
        if wide != self.lead.wide {
            self.hide_panel();
        }
        let _ = self.open_panel();
        if std::mem::replace(&mut self.lead.wide, wide) != wide
            && let Some(lead) = self.lead()
        {
            self.keep_least(lead);
            self.relayout();
        }
    }

    /// The window has another width, and the two have no room beside each other now: the page leaves the tab, with its program,
    /// his place in it and a note that he writes, until there is room again.
    fn hide_panel(&mut self) {
        let Some((page, lead)) = self.panel().zip(self.lead()) else { return };
        let Some(ti) = self.tab_of(lead).filter(|ti| self.tab_of(page) == Some(*ti)) else { return };
        let mut alone = self.tabs[ti].root.clone();
        alone.remove(page);
        let all = layout::tab_boxes(&alone, self.area()).get(&lead).copied().unwrap_or_default();
        let edge = all.w - layout::inner(all, self.pad()).w;
        if all.w < LEAST + PAGE + 2 * edge {
            self.remove_from_layout(page);
            self.lead.away = Some(page);
        }
    }

    /// The phantom while it is the one that the setting says, and its page: neither can be closed, and each is started again when it
    /// ends. The host user, 27 December 2026: "we need to make sure that neither the phantom session can be quit nor the panel
    /// completely closed". After a change of the setting the old one closes, and so does one that a command of his own opened.
    pub(super) fn stays(&self, id: PaneId) -> bool {
        if self.lead_use() != "claude" {
            return false;
        }
        let runs = |id: PaneId, what: &str| self.panes[&id].argv.get(1).is_some_and(|a| a == what);
        self.shutting.is_none() && self.lead().is_some_and(|l| runs(l, "phantom-run")) && (self.lead() == Some(id) || self.panel() == Some(id) || self.lead.away == Some(id))
    }

    /// `C-a x` on one of the two. One that ph has given up is started again.
    pub(super) fn wont_close(&mut self, id: PaneId) {
        if !self.panes[&id].exit.is_empty() {
            return self.anew(id);
        }
        let (what, off) = if self.panel() == Some(id) { ("the page of its tasks", "ph set panel=off") } else { (LEAD, "ph set phantom=off") };
        self.say(what, format!("stays open · {off} turns it off"));
    }

    /// Start its program again in the same place, in a terminal that is new, as `ph close` asks for it.
    pub(super) fn anew(&mut self, id: PaneId) {
        self.lead.fell.retain(|f| f.0 != id);
        self.again(id);
    }

    fn again(&mut self, id: PaneId) {
        let Some(mut p) = self.panes.remove(&id) else { return };
        self.is_read("closed", |i| i.pane == p.name); // what the list says of it, as that it failed, is over
        if p.exit.is_empty() && p.pid > 0 {
            self.dying.push(super::Dying::new(&p, false));
        }
        match self.start_pane(id, p.name.clone(), p.argv.clone(), p.argv.clone(), (p.cwd.clone(), &[]), (p.cols, p.rows)) {
            Ok(()) => {
                self.panes.entry(id).and_modify(|new| (new.explicit, new.floor) = (true, p.floor));
            }
            Err(e) => {
                p.exit = e.clone();
                self.panes.insert(id, p);
                self.given_up(id, &format!("it cannot be started: {e}"));
            }
        }
        self.relayout();
        self.save();
    }

    /// It stays as it is, and its pane says what he can do.
    fn given_up(&mut self, id: PaneId, why: &str) {
        let off = if self.lead() == Some(id) { "ph set phantom=off" } else { "ph set panel=off" };
        let said = format!("\r\n\x1b[33mph: {why}\r\nC-{} x here starts it, {off} turns it off.\x1b[0m\r\n", self.leader);
        self.panes.entry(id).and_modify(|p| {
            (p.fg, p.pid, p.stale) = (None, 0, true);
            p.term.vt_write(said.as_bytes());
        });
        self.set_status(id, State::Error, "", "");
        self.save();
    }

    /// Its program has ended, by him, by a fault or by a kill: it is there again at once. The third time in a minute that nobody
    /// ended it on purpose it is left, with what it said, and with what he can do.
    pub(super) fn fell(&mut self, id: PaneId, status: &str) {
        let page = self.panel() == Some(id);
        let p = &self.panes[&id];
        if status != "0" || p.typed.is_none() {
            self.lead.fell.push((id, Instant::now()));
        } else if page && self.front() == Some(id) && let Some(lead) = self.lead() {
            self.focus_pane(lead); // he closed it, and what he wants is behind it
        }
        self.lead.fell.retain(|f| f.1.elapsed() < WITHIN);
        self.panes.entry(id).and_modify(|p| p.exit = status.into());
        if self.lead.fell.iter().filter(|f| f.0 == id).count() < FALLS {
            return self.again(id);
        }
        self.given_up(id, &format!("it ended {FALLS} times in a minute, the last time with {status}, and is not started again by itself."));
    }

    /// Why the window has no place for the page beside the phantom. It comes by itself once it has.
    fn no_room_for_panel(&self, lead: PaneId, ti: usize) -> Option<String> {
        if self.lead.away.is_none_or(|id| !self.panes.contains_key(&id)) && !self.ui.iter().any(|c| c.pictures) {
            return Some("the page of its tasks needs a window that shows pictures, as Ghostty does (ph set panel=off)".into());
        }
        let all = self.tab_boxes(ti).get(&lead).copied()?;
        let edge = all.w - layout::inner(all, self.pad()).w;
        let short = LEAST + PAGE + 2 * edge - all.w;
        (short > 0).then(|| format!("{short} columns more, and the page of its tasks has room beside it (ph set panel=off)"))
    }

    /// Why the page beside the phantom, or the program in its place, is not there, if it should be.
    pub(super) fn no_floor(&self, stood: bool) -> Option<String> {
        let own = !["", "on", "off"].contains(&self.lead.panel.as_str());
        if self.lead_use() != "claude" || self.lead.panel == "off" || !stood && !own {
            return None;
        }
        let what = if own { "the Floor" } else { "the page beside the phantom" };
        let why = match self.panel().or(self.lead.away).and_then(|id| self.panes.get(&id)) {
            Some(p) if !p.exit.is_empty() => format!("its program ended with {}", p.exit),
            // It says so once it can take an answer.
            Some(_) if self.lead.panel == "floor" && !self.board_answers() => "its program runs, but has not said that it is ready".into(),
            Some(_) => return None,
            // It comes with the first window that has a place for it.
            None if self.ui.is_empty() => return None,
            None => match self.lead() {
                None => "the phantom is not there".into(),
                Some(lead) if self.tab_of(lead).is_some_and(|ti| self.no_room_for_panel(lead, ti).is_some()) => return None,
                Some(_) => "it did not open".into(),
            },
        };
        Some(format!("{what}: {why}"))
    }

    /// The same as he goes to the phantom, where he looks for it.
    fn show_panel(&mut self) {
        if let Err(why) = self.open_panel() {
            self.notice = Some((LEAD.into(), why, Instant::now() + SAID));
        }
    }

    /// The phantom's pane is about to close, and its page goes with it.
    pub(super) fn close_panel(&mut self) {
        if let Some(id) = self.lead.away.take().or(self.panel()) {
            self.close_pane(id);
        }
    }

    /// ph has started: the phantom is there, with its agent, before he asks for it. The owner, 27 December 2026: "phantom should
    /// always be open when ph starts. always." One that came back with the layout is it. He stays in the tab he was in.
    pub fn begin_lead(&mut self) {
        self.lead.always = true;
        self.lead.first = (0..self.tabs.len()).all(|t| self.of_runs(t));
        let first = self.lead.first;
        self.lead_there(!first);
    }

    /// Start it if it is not there, and behind him or not.
    fn lead_there(&mut self, behind: bool) {
        if !self.lead.always || self.lead_use() == "off" || self.lead().is_some() || self.lead.starting.is_some() {
            return;
        }
        match self.start_lead() {
            Ok(_) => self.lead.been = behind,
            Err(e) => self.say(LEAD, e),
        }
    }

    fn start_lead(&mut self) -> Result<String, String> {
        if self.lead.starting.is_some() {
            return Err("the phantom is being started".into());
        }
        let dir = self.dir().ok_or("ph has no folder to start the phantom from")?;
        let failed = |e: std::io::Error| format!("cannot start the phantom: {e}");
        let out = std::fs::File::create(format!("{dir}/phantom.log")).map_err(failed)?;
        let line = match (self.lead_use(), std::env::current_exe().map_err(failed)?.display()) {
            ("claude", me) => format!("'{me}' phantom-open"),
            (own, _) => own.into(),
        };
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", &line]).current_dir(&self.cfg.dir).process_group(0);
        crate::pty::take_signals(&mut cmd);
        cmd.env("PH_DIR", &dir).env("PH_SOCK", &self.cfg.sock_path).env_remove("PH_PANE");
        cmd.stdin(Stdio::null()).stdout(out.try_clone().map_err(failed)?).stderr(out);
        self.lead.starting = Some(cmd.spawn().map_err(failed)?.id() as i32);
        self.lead.been = false;
        self.say(LEAD, "starting the phantom".into());
        Ok("starting the phantom".into())
    }

    /// A program ended: was it what starts the lead? Then he is with the lead, or hears why not. Its pane may have been in
    /// front long before, and he has gone on.
    pub(super) fn lead_started(&mut self, pid: i32, status: &str) -> bool {
        if self.lead.starting != Some(pid) {
            return false;
        }
        self.lead.starting = None;
        if let Some(id) = self.lead() {
            if self.lead_tab() != Some(self.cur) && !self.lead.been {
                self.focus_pane(id);
            }
            if self.lead_tab() == Some(self.cur) {
                self.show_panel();
            }
        } else {
            let said = self.dir().and_then(|d| std::fs::read(format!("{d}/phantom.log")).ok()).unwrap_or_default();
            let said = String::from_utf8_lossy(&said).lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.chars().filter(|c| !c.is_control()).collect());
            let why: String = said.unwrap_or_else(|| format!("its command ended with {status} and opened no pane called {LEAD}"));
            let why = format!("the phantom did not start: {why}");
            // With no window there yet, the first one hears it.
            if self.ui.is_empty() {
                self.unread.push(why);
            } else {
                self.say(LEAD, why);
            }
        }
        self.dirty = true;
        true
    }

    pub(super) fn stop_starting_lead(&mut self) {
        if let Some(pid) = self.lead.starting.take() {
            pty::kill_group(pid, libc::SIGKILL);
        }
    }

    /// A setting of the phantom, and what that does. `phantom` is one of USE, or a command of his own, which has a blank or a / in it.
    pub(super) fn change_lead(&mut self, name: &str, w: &str) -> Result<String, String> {
        let words = format!("{name}={w}");
        match name {
            "check" => {
                self.lead.check = if w == "off" { 0 } else { w.parse().ok().filter(|m| (0..=1440).contains(m)).ok_or("check is off, or the minutes, up to 1440")? };
                self.relayout();
                let idle = if self.lead_use() == "claude" { "" } else { ". Only the phantom that is Claude Code does it: ph set phantom=claude" };
                Ok(if self.lead.check == 0 { format!("{words}: a session that ends a turn and does not say how wakes it not") } else { format!("{words}: {w} min after a session ended a turn and did not say how, ph wakes it to look{idle}") })
            }
            "model" => {
                crate::auto::whole(w)?;
                self.lead.model = if w == crate::lead::MODEL { String::new() } else { w.into() };
                self.relayout();
                Ok(format!("{words}: from the next time the phantom starts: ph close phantom starts it anew, in the same talk"))
            }
            "panel" => {
                let w = w.trim();
                if w == "floor" {
                    crate::plug::floor()?;
                } else if !["on", "off"].contains(&w) && !w.contains('/') {
                    return Err("panel is on or off, or floor, or a command with the path of its program".into());
                }
                let was = std::mem::replace(&mut self.lead.panel, if w == "on" { String::new() } else { w.into() });
                self.save_settings(); // what stands there reads it as it starts
                if self.lead.panel != was {
                    self.close_panel();
                }
                let why = self.open_panel().err();
                self.relayout();
                let what = if self.lead.panel.is_empty() { "the page of its tasks" } else if w == "floor" { "the Phactory Floor" } else { "your program" };
                let there = if self.panel().is_some() { format!("{what} is on the right of its tab") } else { format!("{what} comes as soon as the phantom that is Claude Code is open in a window") };
                Ok(format!("{words}: {}", if w == "off" { "no page beside the phantom" } else { why.as_deref().unwrap_or(&there) }))
            }
            "map" => {
                self.lead.map = if w.trim() == "off" { String::new() } else { w.trim().into() };
                self.save_settings(); // the page reads it there as it starts
                if self.panel().is_some() {
                    self.close_panel();
                    let _ = self.open_panel();
                }
                self.relayout();
                Ok(if self.lead.map.is_empty() { "map=off: Tab shows nothing else on the page beside the phantom".into() } else { format!("{words}: Tab on the page beside the phantom shows it, and its end leads back") })
            }
            "backup" => {
                // An address comes only from the page that says what goes there (`backup` below).
                if w.trim() != "off" {
                    return Err("for an address type ph set backup=ADDRESS in a shell: it shows what would go there, and asks".into());
                }
                (self.lead.backup, self.lead.agreed) = Default::default();
                // Not here, since another program can hold that file.
                std::thread::spawn(|| crate::lead::keep::agree(""));
                self.relayout();
                Ok("backup=off: the history of its notes stays on this Mac".into())
            }
            _ => {
                let cmd = if w.trim().is_empty() { "off" } else { w.trim() };
                if !USE.contains(&cmd) && !cmd.contains([' ', '/']) {
                    return Err(format!("phantom is {}, or a command of your own, as in phantom='ph new -n phantom claude'", USE.join(" or ")));
                }
                self.stop_starting_lead(); // one that never ends would keep this one from starting
                if cmd == "off" {
                    self.close_panel(); // it is the phantom's, and that is a pane like any other now
                }
                self.lead.cmd = cmd.into();
                self.lead_there(true);
                self.relayout();
                Ok(if cmd == "off" { "phantom=off: what your sessions say reaches you as it does without it".into() } else { format!("phantom={cmd}: a click on φ, C-{} g, M-0 or ph phantom {} it", self.leader, if self.lead.starting.is_some() { "goes to" } else { "opens" }) })
            }
        }
    }
}

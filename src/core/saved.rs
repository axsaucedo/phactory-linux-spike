// The layout file: what is saved, when it is written, and starting everything
// again from it. Not here: how a pane starts (pane.rs) and how an agent's
// session is found (agents.rs).
use super::temp::Temp;
use super::{Core, Tab, size};
use crate::state::State;
use crate::agents::{self, Session};
use crate::draw;
use crate::layout::PaneId;
use crate::look::Look;
use crate::notify;
use crate::plug;
use crate::proto::Facts;
use crate::proc;
use crate::pty;
use crate::rows;
use crate::temp;
use serde::{Deserialize, Serialize};
use crate::clock::Instant;
use crate::disk;
use std::collections::BTreeMap;
use std::time::Duration;

/// So many layouts from before panes were lost are kept.
const KEPT: usize = 5;
/// How long the status line says that something cannot be saved.
const SAID: Duration = Duration::from_secs(8);

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    /// The socket of the ph that wrote it, which is what one ph is known by: only that one may end what the pids in here name.
    #[serde(default)]
    sock: String,
    tabs: Vec<Tab>,
    cur: usize,
    next_id: PaneId,
    #[serde(default)]
    left: Vec<String>,
    #[serde(default)]
    cols: u16,
    #[serde(default)]
    rows: u16,
    panes: BTreeMap<PaneId, SavedPane>,
    #[serde(default)]
    facts: Facts,
    #[serde(default)]
    notify: notify::Saved,
    /// A window that shows pictures was there.
    #[serde(default)]
    pictures: bool,
    /// The ph that wrote this notes with which options a Copilot was started.
    #[serde(default)]
    copilot_options: bool,
    /// The pid and start time of what runs in the popup. It does not come
    /// back, but must not outlive a daemon that died.
    #[serde(default)]
    popup: Option<(i32, u64)>,
    /// And if that is temporary, it is discarded then.
    #[serde(default)]
    popup_temp: Option<Temp>,
}

#[derive(Serialize, Deserialize, Clone)]
struct SavedPane {
    name: String,
    argv: Vec<String>,
    #[serde(default)]
    explicit: bool,
    cwd: String,
    #[serde(default)]
    pid: i32,
    #[serde(default)]
    start: u64,
    #[serde(default)]
    agent: Option<Session>,
    /// It has said its state.
    #[serde(default)]
    spoke: bool,
    #[serde(default)]
    temp: Option<Temp>,
    #[serde(default)]
    parent: String,
    #[serde(default)]
    about: String,
    #[serde(default)]
    by: PaneId,
    #[serde(default)]
    opener: PaneId,
    /// The automation it ran, and whether that run went on.
    #[serde(default)]
    auto: String,
    #[serde(default)]
    running: bool,
    #[serde(default)]
    project: String,
    /// That of its agent, while one ran.
    #[serde(default)]
    agent_project: Option<String>,
    /// What its session needs him for.
    #[serde(default)]
    needs: String,
    /// How it said that its work ended, and what waits to be tried of that.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    proof: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    to_try: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    tried: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    wrong: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    env: BTreeMap<String, String>,
    /// A row of this feed that he opened, and what it is called.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    feed: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    called: String,
    /// The plugin whose view it is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    plugin: String,
    /// The folder it was started in, if it was last seen in another one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    from: String,
    /// `Pane::ran`
    #[serde(default, skip_serializing_if = "String::is_empty")]
    ran: String,
    /// `Pane::held`
    #[serde(default, skip_serializing_if = "String::is_empty")]
    held: String,
    /// The agent that ran in it, if ph had not learned its session.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    unknown: String,
}

fn is_never(minutes: &i64) -> bool {
    *minutes == 0
}

/// What the owner has set (`ph set`), in a file of its own beside
/// the layout. The layout is forgotten on purpose (`ph kill-server`) or set aside
/// for a clean start, and his settings must not go with it: they did once, and
/// notifications were silently back at their default.
#[derive(Serialize, Deserialize, Default)]
struct Settings {
    #[serde(default)]
    look: BTreeMap<String, String>,
    #[serde(default)]
    notify: BTreeMap<String, String>,
    /// The projects pinned in the sidebar.
    #[serde(default)]
    pins: Vec<String>,
    /// As `C-b`.
    #[serde(default)]
    prefix: String,
    /// What starts the lead; empty without one.
    #[serde(default)]
    phantom: String,
    /// Every how many minutes it looks at what ended without a word on how, 0 for never. `ph phantom-wait` reads it here too.
    #[serde(default, skip_serializing_if = "is_never")]
    check: i64,
    /// The model of the phantom, empty for the one of ph. `ph phantom-run` reads it here too.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    model: String,
    /// `off` if no page of its tasks stands beside the phantom, or what does in its place: `floor`, or a command. `ph phantom-panel` reads it here too.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    panel: String,
    /// What Tab shows on that page, if he has said. `ph phantom-panel` reads it here too.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    map: String,
    /// Where the history of the phantom's notes is sent, if they gave an address. `ph phantom-send` reads it here too.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    backup: String,
    /// `on` or `working`; empty while ph does not keep the Mac awake.
    #[serde(default)]
    awake: String,
}

impl Core {
    // ---- save and restore ----

    fn settings_path(&self) -> Option<String> {
        Some(format!("{}/settings.json", self.dir()?))
    }

    /// Before the layout is restored: that saves, and would write the defaults over the file.
    pub fn load_settings(&mut self) {
        let Some(path) = self.settings_path() else { return };
        let Some(s) = self.read_or_set_aside::<Settings>(&path, "settings", "what it set is back at its default") else { return };
        self.fx.look = Look::restored(&s.look);
        self.notify.set(&s.notify);
        self.pins = s.pins;
        self.leader = rows::leader(&s.prefix).unwrap_or('a');
        self.lead.cmd = s.phantom;
        self.lead.check = s.check;
        self.lead.model = s.model;
        self.lead.panel = s.panel;
        self.lead.map = s.map;
        self.lead.backup = s.backup;
        self.lead.agreed = crate::lead::keep::agreed();
        self.awake.mode = s.awake;
    }

    /// A file of ours, or None if there is none or it cannot be read. The next save would
    /// write over that one, and it may be all there is of what he had: it is kept under
    /// another name, and the log and the first window say so.
    fn read_or_set_aside<T: serde::de::DeserializeOwned>(&mut self, path: &str, what: &str, then: &str) -> Option<T> {
        let read = std::fs::read(path);
        if read.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
            return None;
        }
        let e = match read.map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())) {
            Ok(v) => return Some(v),
            Err(e) => e,
        };
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let aside = format!("{path}.unreadable-{secs}");
        let base = |p: &str| p.rsplit('/').next().unwrap_or_default().to_string();
        let (kept, short) = match std::fs::rename(path, &aside) {
            Ok(()) => (format!("the old file is kept as {aside}"), format!("is kept as {}", base(&aside))),
            Err(r) => (format!("cannot keep the old file as {aside}: {r}"), "cannot be kept".into()),
        };
        eprintln!("ph: cannot read the saved {what} ({e}); {then}; {kept}");
        self.unread.push(format!("{} could not be read and {short}: {then}", base(path)));
        None
    }

    pub(super) fn save_settings(&mut self) {
        let Some(path) = self.settings_path() else { return };
        let Ok(b) = serde_json::to_vec(&Settings { look: self.fx.look.saved(), notify: self.notify.settings(), pins: self.pins.clone(), prefix: format!("C-{}", self.leader), phantom: self.lead.cmd.clone(), check: self.lead.check, model: self.lead.model.clone(), panel: self.lead.panel.clone(), map: self.lead.map.clone(), backup: self.lead.backup.clone(), awake: self.awake.mode.clone() }) else { return };
        if b == self.last_settings {
            return;
        }
        let tmp = format!("{path}.tmp");
        match std::fs::write(&tmp, &b).and_then(|_| std::fs::rename(&tmp, &path)) {
            Ok(()) => {
                self.last_settings = b;
                self.unwritten.remove(&path);
                disk::soon(&path);
            }
            Err(e) => self.cannot_save(&path, "what you set", &e),
        }
    }

    /// Whenever something happens: how the last row of what waits was written, which a program can bring about too.
    pub(super) fn see_to_rows(&mut self) {
        if let (Some(wrote), Some(dir)) = (self.inbox.wrote.take(), self.dir()) {
            let path = crate::waiting::path(&dir);
            match wrote {
                Ok(()) => _ = self.unwritten.remove(&path),
                Err(e) => self.cannot_save(&path, "what is new or marked in the list of what waits", &e),
            }
        }
    }

    /// A file that is written anew with each change cannot be. He is told once for each cause, and the settings and the layout,
    /// which are in one folder, mostly have the same one. With no window there is nobody to tell yet.
    fn cannot_save(&mut self, path: &str, what: &str, e: &std::io::Error) {
        let why = e.to_string();
        if self.ui.is_empty() || self.unwritten.get(path) == Some(&why) {
            return;
        }
        // The rows are only written when one changes, so that they could not be says nothing of now.
        let known = self.unwritten.iter().any(|(p, w)| *w == why && !p.ends_with(".jsonl"));
        self.unwritten.insert(path.into(), why);
        if !known {
            eprintln!("ph: cannot write {path}: {e}");
            self.notice = Some(("not saved".into(), format!("cannot write {}: {e}. ph goes on, but {what} is gone after a restart", crate::find::short(path)), Instant::now() + SAID));
            self.dirty = true;
        }
    }

    fn saved(&self) -> Saved {
        let popup = self.running().or(self.popup.as_ref().map(|p| p.id));
        Saved {
            sock: self.cfg.sock_path.clone(),
            pictures: self.ui.iter().any(|c| c.pictures),
            copilot_options: true,
            popup: popup.and_then(|id| self.panes.get(&id)).map(|p| (p.pid, p.start)),
            popup_temp: popup.and_then(|id| self.panes.get(&id)).and_then(|p| p.temp.clone()),
            // A page does not come back, and a zoom that began with it not either.
            tabs: self.tabs.iter().map(|t| Tab { zoom: t.zoom.filter(|z| !self.zoomed_for_page(*z)), ..t.clone() }).collect(),
            cur: self.cur,
            next_id: self.next_id,
            // And of the panes that do not come back: what is in the popup, and an automation that runs.
            left: self.left.iter().chain(self.panes.values().filter(|p| (p.run.is_some() || self.tab_of(p.id).is_none()) && self.is_a_sessions(p)).map(|p| &p.name)).cloned().collect(),
            cols: self.ui_cols,
            rows: self.ui_rows,
            facts: self.facts.clone(),
            notify: self.notify.saved(),
            panes: self
                .panes
                .values()
                .filter(|p| self.tab_of(p.id).is_some())
                .map(|p| (p.id, SavedPane { name: p.name.clone(), argv: p.argv.clone(), explicit: p.explicit, cwd: if p.here.is_empty() { p.cwd.clone() } else { p.here.clone() }, pid: p.pid, start: p.start, agent: p.agent.clone(), spoke: p.spoke, temp: p.temp.clone(), parent: p.parent.clone(), about: p.about.clone(), proof: p.proof.clone(), to_try: p.to_try.clone(), tried: p.tried.clone(), wrong: p.wrong.clone(), by: p.by, opener: p.opener, auto: p.auto.clone(), running: p.run.is_some(), project: p.project.clone(), agent_project: self.agent_here(p).then(|| p.agent_project.1.clone()), needs: p.needs.clone(), env: p.env.clone(), plugin: p.plugin.clone(), feed: p.feed.clone(), called: if p.feed.is_empty() { String::new() } else { p.called.clone() }, from: if p.here.is_empty() || p.here == p.cwd { String::new() } else { p.cwd.clone() }, ran: p.ran.clone(), held: p.held.clone(), unknown: if p.agent.is_none() { p.fg.as_ref().and_then(|f| f.agent).map_or(String::new(), |a| a.1.into()) } else { String::new() } }))
                .collect(),
        }
    }

    /// Write the state file atomically if anything changed. A failure is said
    /// on stderr once and shown in the snapshot until a save works again.
    pub(super) fn save(&mut self) {
        if self.cfg.state_path.is_empty() || self.shutting.is_some() {
            return;
        }
        self.save_settings();
        if self.unsaved.is_some() {
            return;
        }
        self.save_working();
        let s = self.saved();
        let Ok(b) = serde_json::to_vec(&s) else { return };
        if b == self.last_saved && self.save_err.is_empty() {
            return;
        }
        self.keep_layout(s.panes.len());
        let tmp = format!("{}.tmp", self.cfg.state_path);
        let res = std::fs::write(&tmp, &b).and_then(|_| std::fs::rename(&tmp, &self.cfg.state_path));
        match res {
            Ok(()) => {
                if !self.save_err.is_empty() {
                    eprintln!("ph: saving state works again");
                }
                self.save_err.clear();
                self.unwritten.remove(&self.cfg.state_path);
                let was = std::mem::replace(&mut self.last_saved, b);
                if !was.is_empty() {
                    self.before.keep(&self.cfg.state_path, was);
                }
                disk::soon(&self.cfg.state_path);
            }
            Err(e) => {
                let msg = format!("cannot save state to {}: {e}", self.cfg.state_path);
                if msg != self.save_err {
                    eprintln!("ph: {msg}");
                }
                self.save_err = msg;
                self.cannot_save(&self.cfg.state_path.clone(), "the tabs and panes that are new since then", &e);
            }
        }
    }

    /// The layout on disk is about to be written over by one of `panes` panes. If those are fewer
    /// it is kept, as `.1`, with the ones before it. Once a minute at most: of panes that
    /// go one after the other, the layout from before the first is the one to have.
    fn keep_layout(&mut self, panes: usize) {
        let had = std::mem::replace(&mut self.on_disk.0, panes);
        if panes >= had || self.on_disk.1.is_some_and(|t| t.elapsed() < Duration::from_secs(60)) {
            return;
        }
        self.on_disk.1 = Some(Instant::now());
        let at = |n: usize| format!("{}.{n}", self.cfg.state_path);
        for n in (1..KEPT).rev() {
            let _ = std::fs::rename(at(n), at(n + 1));
        }
        // A link and no copy: the save puts a new file in its place and writes nothing into this one.
        let _ = std::fs::hard_link(&self.cfg.state_path, at(1));
    }

    /// Programs left running by a daemon that died without closing them:
    /// recognised by pid and start time from the state file, and killed. Not from a copy of the layout of another ph, which may
    /// want them back or end them itself. And only those that nobody owns: a pane's program is a child of
    /// its daemon, and goes to launchd (1) when that dies. A copy of the layout of a ph that runs names programs that live, and
    /// a daemon on such a copy killed them all on 28 December 2026.
    pub fn kill_orphans(state_path: &str, sock: &str) {
        let of = |path: &str| std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Saved>(&b).ok());
        let good = || std::path::Path::new(state_path).exists().then(|| of(&format!("{state_path}{}", disk::GOOD))).flatten();
        let Some(s) = of(state_path).or_else(good) else { return };
        if s.sock != sock {
            return;
        }
        let ours = |pid, start| pid > 0 && start != 0 && proc::start_time(pid) == Some(start);
        // A daemon that is killed lets go of its lock a moment before its programs go to launchd. Once for all of them.
        let until = Instant::now() + Duration::from_millis(500);
        for (pid, start) in s.panes.values().map(|p| (p.pid, p.start)).chain(s.popup) {
            while ours(pid, start) && proc::parent(pid) != 1 && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
            if ours(pid, start) && proc::parent(pid) == 1 {
                pty::kill_group(pid, libc::SIGKILL);
                // SAFETY: kill(2) of one pid, in case it left its group.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
    }

    pub fn restore(&mut self) {
        let path = self.cfg.state_path.clone();
        // Only for one that cannot be read. One that is not there was forgotten on purpose.
        let good = std::path::Path::new(&path).exists().then(|| std::fs::read(format!("{path}{}", disk::GOOD)).ok()).flatten().and_then(|b| serde_json::from_slice::<Saved>(&b).ok());
        let then = if good.is_some() { "the last one that was whole is taken, from about a second before" } else { "ph starts empty" };
        let Some(s) = self.read_or_set_aside::<Saved>(&path, "layout", then).or(good) else { return };
        self.on_disk.0 = s.panes.len();
        let mut cut = self.were_working();
        self.next_id = s.next_id.max(s.panes.keys().max().map_or(1, |m| m + 1));
        self.left = s.left;
        self.facts = s.facts.clone();
        if s.cols > 2 && s.rows > 4 && s.cols <= 1000 && s.rows <= 1000 {
            self.ui_cols = s.cols;
            self.ui_rows = s.rows;
        }
        // Keep only tabs whose every leaf is a known pane, each pane once.
        let mut used = std::collections::BTreeSet::new();
        for t in s.tabs {
            let mut ids = Vec::new();
            t.root.leaves(&mut ids);
            if ids.is_empty() || ids.iter().any(|i| !s.panes.contains_key(i) || !used.insert(*i)) {
                eprintln!("ph: dropping a malformed tab from the state file");
                continue;
            }
            let active = if ids.contains(&t.active) { t.active } else { ids[0] };
            self.tabs.push(Tab { active, ..t });
        }
        let dir = self.dir();
        if let Some((t, d)) = s.popup_temp.zip(dir.as_ref())
            && let Err(e) = temp::hold(d, &t.key, t.seen)
        {
            eprintln!("ph: {e}");
        }
        self.cur = s.cur.min(self.tabs.len().saturating_sub(1));
        // The page beside the phantom: the file says only where it stood, and ph opens its own program there. Any session can write
        // into that file, so nothing in it says which pane is that page.
        let page = vec![std::env::current_exe().map_or("ph".into(), |p| p.to_string_lossy().into_owned()), super::lead::PANEL.to_string()];
        let of = |t: &Tab| {
            let mut ids = Vec::new();
            t.root.leaves(&mut ids);
            ids
        };
        let lead = self.tabs.iter().map(of).find(|ids| ids.iter().any(|i| s.panes[i].name == crate::client::PHANTOM)).unwrap_or_default();
        let beside = lead.iter().copied().find(|i| s.panes[i].argv.get(1) == page.get(1));
        let floor = beside.or_else(|| self.tabs.iter().flat_map(of).find(|i| !lead.is_empty() && s.panes[i].argv == page));
        self.old_questions();
        let agents = used.iter().filter_map(|i| Some((*i, s.panes.get(i)?))).filter(|(_, p)| p.agent.is_some() && !p.running && p.feed.is_empty());
        self.look_later(agents.map(|(i, p)| (i, p.name.clone(), p.spoke)).collect(), floor.is_some(), s.pictures);
        let mut unknown = Vec::new();
        for ti in 0..self.tabs.len() {
            let mut ids = Vec::new();
            self.tabs[ti].root.leaves(&mut ids);
            let rs = self.rects(ti);
            for id in ids {
                let sp = s.panes[&id].clone();
                if sp.running {
                    continue; // `begin_auto` starts it again, or not, in a pane of its own
                }
                let mut sp = if floor == Some(id) { SavedPane { argv: page.clone(), cwd: format!("{}/phantom", self.dir().unwrap_or_default()), env: BTreeMap::new(), agent: None, plugin: String::new(), feed: String::new(), explicit: true, ..sp } } else { sp };
                let r = rs.get(&id).copied().unwrap_or_default();
                // A folder that is gone: the home folder, and say so in the pane.
                let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
                let gone = !sp.cwd.is_empty() && !std::path::Path::new(&sp.cwd).is_dir();
                let cwd = if gone { home } else { sp.cwd.clone() };
                let own = is_shell(&sp.argv) && !runs_something(&sp.argv) || sp.argv == self.cfg.default_argv;
                let unsure = !own && unsure(&sp);
                // An agent we started with an id we chose resumes as its own
                // program. Anything else comes back as a shell (the pane's own
                // if it was one), with the agent session that ran in it, if
                // any, resumed by typing its resume command.
                // One in which nothing was said yet is begun again instead.
                let resumed = if floor == Some(id) { Some(page.clone()) } else if unsure { None } else { resume_argv(&sp.argv, sp.agent.as_ref()) };
                // A plugin's view runs again, as its manifest says now. Without that it is a shell.
                let view = dir.as_ref().and_then(|d| plug::read(d, &sp.plugin).ok()).and_then(|p| Some((p.argv("view").ok()?, p.env())));
                let held = if resumed.is_some() || !sp.plugin.is_empty() || !sp.feed.is_empty() { String::new() } else { held(&mut sp, own, s.copilot_options) };
                let mut ran = String::new();
                let (argv, run, typed) = if let Some((view, _)) = &view {
                    (view.clone(), view.clone(), None)
                } else if let Some(resumed) = resumed {
                    (sp.argv.clone(), resumed, None)
                } else if !sp.feed.is_empty() {
                    // The command that opens a row is there to be run again.
                    (sp.argv.clone(), sp.argv.clone(), None)
                } else {
                    let agent = !held.is_empty() || sp.agent.is_some() || sp.argv.first().and_then(|a| agents::kind(a.rsplit('/').next()?)).is_some();
                    if !agent && sp.plugin.is_empty() && sp.auto.is_empty() && sp.argv.get(1) != page.get(1) {
                        // Its folder can be gone since: then the cd fails, and it does not run in the home folder.
                        ran = if own && gone && !sp.ran.is_empty() { format!("cd {} && {}", agents::word(&sp.cwd), sp.ran) } else if own { sp.ran.clone() } else { command_line(&sp.argv, if sp.from.is_empty() { &sp.cwd } else { &sp.from }, &cwd) };
                    }
                    let shell = if sp.plugin.is_empty() && own { sp.argv.clone() } else { self.cfg.default_argv.clone() };
                    (shell.clone(), shell, sp.agent.as_ref().filter(|_| held.is_empty()).map(Session::back).filter(|c| !c.is_empty()))
                };
                let env: Vec<_> = sp.env.iter().map(|(k, v)| (k.as_str(), v.clone())).chain(self.run_env(&sp.auto)).chain(view.iter().flat_map(|v| v.1.clone())).collect();
                if let Err(e) = self.start_pane(id, sp.name.clone(), argv, run, (cwd, &env), size(r)) {
                    eprintln!("ph: cannot restart pane {}: {e}", sp.name);
                    continue;
                }
                let Some(p) = self.panes.get_mut(&id) else { continue };
                // A program that came back as the default shell is a shell now.
                p.explicit = view.is_some() || sp.explicit && p.argv == sp.argv;
                p.plugin = if view.is_some() { sp.plugin.clone() } else { String::new() };
                // Without its folder there is nothing to discard.
                p.temp = sp.temp.clone().filter(|t| dir.as_ref().is_some_and(|d| std::path::Path::new(&temp::folder(d, &t.key)).is_dir()));
                p.floor = floor == Some(id);
                p.parent = sp.parent.clone();
                p.about = sp.about.clone();
                (p.proof, p.to_try, p.tried, p.wrong) = (sp.proof.clone(), sp.to_try.clone(), sp.tried.clone(), sp.wrong.clone());
                (p.by, p.opener) = (sp.by, sp.opener);
                p.auto = sp.auto.clone();
                p.project = sp.project.clone();
                if gone {
                    // The path goes last: it can be any length, and must not push
                    // what happened off a narrow pane's first row.
                    p.term.vt_write(format!("\x1b[33mph: folder no longer exists, opened in home instead: {}\x1b[0m\r\n", draw::plain(&sp.cwd)).as_bytes());
                }
                if !ran.is_empty() {
                    let how = if fits(&ran) { ENTER } else { "" };
                    let shown = short(&ran);
                    p.term.vt_write(format!("\x1b[33mph: this ran here and is not run again by itself{how}: {shown}\x1b[0m\r\n").as_bytes());
                    p.ran = ran;
                }
                if !held.is_empty() {
                    p.term.vt_write(format!("\x1b[33mph: {}\x1b[0m\r\n", draw::plain(&held)).as_bytes());
                    p.agent = sp.agent.clone();
                    p.resuming = p.agent.is_some();
                    p.agent_project.1 = sp.agent_project.clone().unwrap_or_else(|| p.project.clone());
                    p.held = held;
                    if p.agent.is_none() {
                        unknown.push((id, sp.name.clone(), false));
                    }
                }
                // Noted until it is seen, or a second stop before that would bring back the one of its command line.
                if typed.is_none() && view.is_none() && p.argv.first().and_then(|a| agents::kind(a.rsplit('/').next()?)).is_some() {
                    p.agent = sp.agent.clone();
                    p.resuming = p.agent.is_some();
                    p.agent_project.1 = sp.agent_project.clone().unwrap_or_else(|| p.project.clone());
                }
                if let Some(t) = typed {
                    let has = |name: &str| env.iter().any(|(k, _)| *k == name);
                    let auto = has("PH_AUTO_NAME");
                    let t = crate::told::again(t, sp.agent.as_ref().map_or("", |a| &a.agent), auto || has(crate::told::LEVEL), auto);
                    p.agent = sp.agent.clone();
                    p.resuming = true;
                    // Until it is back, or its row would go to the shell's project and return.
                    p.agent_project.1 = sp.agent_project.clone().unwrap_or_else(|| p.project.clone());
                    p.input.send(format!("{t}\r").into_bytes());
                }
                (p.feed, p.called) = (sp.feed.clone(), sp.called.clone());
                if !sp.feed.is_empty() {
                    self.set_status(id, State::Unknown, "", &format!("{} is gone", sp.feed));
                } else if view.is_none() && sp.agent.is_some() && !sp.needs.is_empty() {
                    p.needs = sp.needs.clone();
                    self.settle(id);
                }
                if let Some(p) = self.panes.get_mut(&id).filter(|_| sp.spoke) {
                    p.spoke = true;
                    self.comes_back(id);
                }
                if let Some(c) = cut.iter().position(|c| c.pane == sp.name && sp.feed.is_empty()) {
                    self.was_cut(cut.swap_remove(c), id, sp.agent.clone());
                }
            }
        }
        self.missing.also(unknown);
        self.notify.restore(s.notify, self.announced());
        // Panes that failed to start, and those of runs, leave the layout.
        let gone: Vec<PaneId> = used.into_iter().filter(|i| !self.panes.contains_key(i)).collect();
        for id in gone {
            self.remove_from_layout(id);
        }
        self.relayout();
        self.save();
    }
}

/// A shell, by its program's name: it comes back as itself after a restart.
pub(super) fn is_shell(argv: &[String]) -> bool {
    let n = argv.first().map(|a| a.rsplit('/').next().unwrap_or(a)).unwrap_or("");
    matches!(n.trim_start_matches('-'), "sh" | "bash" | "zsh" | "fish" | "dash" | "ksh" | "tcsh" | "csh" | "nu")
}

/// Whether a shell was started for a command or a script, which is not run a second time.
fn runs_something(argv: &[String]) -> bool {
    // Those that take a word of their own.
    let file = |w: &String| ["--rcfile", "--init-file", "-o", "-O"].contains(&w.as_str());
    let command = |w: &str| w == "--command" || w.starts_with("--command=") || w.starts_with('-') && !w.starts_with("--") && w.contains('c');
    argv.windows(2).any(|w| command(&w[1]) || !w[1].starts_with('-') && !file(&w[0]))
}

pub(super) const ENTER: &str = ". Enter as the first key runs it";

/// What the pane says of that command: the program and its first word. What follows can be a password, and other sessions read the screen.
/// That word too, so only one that looks like the name of a task or a file is said.
pub(super) fn short(ran: &str) -> String {
    let all: Vec<&str> = ran.split_whitespace().collect();
    let mut words = &all[..];
    // The folder that it is run in goes before it.
    while words.first() == Some(&"cd") && let Some(i) = words.iter().position(|w| *w == "&&") {
        words = &words[i + 1..];
    }
    let name = |w: &&&str| !w.starts_with('-') && w.chars().all(|c| c.is_ascii_alphabetic() || "._-/".contains(c));
    let program = words.first().map_or("", |w| w.trim_matches('\'').rsplit('/').next().unwrap_or(""));
    let said: Vec<&str> = std::iter::once(program).chain(words.get(1).filter(name).copied()).collect();
    said.join(" ") + if said.len() < words.len() { " (arguments left out)" } else { "" }
}

/// Whether ph types this command when Enter is pressed. A terminal keeps 1024 bytes of what nobody has read yet, and half a command must not run.
pub(super) fn fits(ran: &str) -> bool {
    ran.len() <= 1000 && !ran.contains(|c: char| c.is_control())
}

/// A command as one types it in `cwd`, for one that was started in the folder `from`.
fn command_line(argv: &[String], from: &str, cwd: &str) -> String {
    let words = argv.iter().map(|w| agents::word(w)).collect::<Vec<_>>().join(" ");
    // Also if that folder is gone: then the cd fails, and nothing runs in a folder that it was not meant for.
    let same = from.is_empty() || std::fs::canonicalize(from).ok() == std::fs::canonicalize(cwd).ok();
    if same { words } else { format!("cd {} && {words}", agents::word(from)) }
}

/// Why the agent of a pane is not started again, in the words that the pane shows, or nothing. No agent comes back with more rights or
/// fewer limits than it had: its options are those of the command its pane was started with, and where ph cannot know them all it says
/// what is missing. `own` is a pane that was a plain shell, `options` whether what was noted of a Copilot has its options.
fn held(sp: &mut SavedPane, own: bool, options: bool) -> String {
    if !sp.held.is_empty() {
        return sp.held.clone(); // it was held before, and nobody has started it since
    }
    let unsure = !own && unsure(sp);
    // Somebody types that line: it brings the text of the level, as a line that ph types does.
    let auto = !sp.auto.is_empty();
    let level = auto || sp.env.contains_key(crate::told::LEVEL);
    let name = sp.argv.first().and_then(|a| a.rsplit('/').next()).unwrap_or_default();
    let started = agents::kind(name);
    let Some(s) = &mut sp.agent else {
        if unsure {
            return "its agent is not started again, since ph is not sure which word of the command it is, and had not learned its session. If something was said in it, ph find WORDS finds it".into();
        }
        let Some(kind) = started.or(agents::kind(&sp.unknown)) else { return String::new() };
        return format!("{kind} ran here, and ph had not learned which session it was, so it is not started again. If something was said in it, ph find WORDS finds it");
    };
    let missing = if started == Some(s.agent.as_str()) {
        s.as_started(&sp.argv).join(", ")
    } else if !own {
        // Its own options are in there, if it is a word of that command.
        let this = |i: usize| called(&sp.argv[i]) == Some(s.agent.as_str());
        let at = agent_at(&sp.argv).filter(|i| this(*i)).or_else(|| (0..sp.argv.len()).find(|i| this(*i)));
        let mut missing = vec![format!("what {name} gave it, in which it ran")];
        missing.extend(at.map(|i| s.as_started(&sp.argv[i..])).unwrap_or_default());
        missing.join(", ")
    } else if s.agent == "copilot" && !options {
        "the options it was started with, if it had any: the ph before this one did not note them".into()
    } else {
        String::new()
    };
    if missing.is_empty() {
        return missing;
    }
    let why = if unsure { "ph is not sure which word of the command it is" } else { "it could have more rights than before" };
    format!("{} is not started again by itself, since {why}. ph cannot give it again: {missing}. With that, start it as: {}", s.agent, crate::told::again(s.resume.clone(), &s.agent, level, auto))
}

/// Which word of a command line is the agent: the first, or before `--session-id` the only one that can be it, with an option behind it. A folder
/// can have the name of an agent, so a variable is none, and no path behind an option, as in `env CLAUDE_CONFIG_DIR=/x/claude` or `env -C /x/claude`.
/// The bare name behind an option is one, as in `env -i claude`. Beside such a path only a bare name behind no option is sure.
fn agent_at(argv: &[String]) -> Option<usize> {
    let agent = |i: usize| argv.get(i).is_some_and(|w| called(w).is_some());
    if agent(0) {
        return Some(0);
    }
    let end = argv.iter().position(|a| a == "--session-id").unwrap_or(argv.len());
    let could: Vec<usize> = (1..end).filter(|i| agent(*i) && !argv[*i].contains('=') && argv.get(i + 1).is_some_and(|w| w.starts_with('-'))).collect();
    let path = |i: usize| argv[i].contains('/');
    let behind = |i: usize| argv[i - 1].starts_with('-') && argv[i - 1] != "--";
    let mut all = could.iter().copied().filter(|i| !(path(*i) && behind(*i)));
    all.next().filter(|i| all.next().is_none() && (could.len() == 1 || !path(*i) && !behind(*i)))
}

/// The agent that a word of a command is called like, whatever folder it is in.
fn called(word: &str) -> Option<&'static str> {
    agents::kind(word.rsplit('/').next()?)
}

/// A command with a session of our choice in which an agent is, by a word of it or since one was seen there, but it is not sure which word that is.
fn unsure(sp: &SavedPane) -> bool {
    let has = sp.agent.is_some() || !sp.unknown.is_empty() || sp.argv.iter().any(|w| called(w).is_some());
    has && sp.argv.iter().any(|a| a == "--session-id") && sp.argv.get(1).is_none_or(|a| a != "phantom-run") && agent_at(&sp.argv).is_none()
}

/// An agent started with --session-id X comes back with --resume and the session it
/// had last, since /clear and /resume change it, or X if nothing was said in that one.
/// As it was started if X has no transcript either. None for anything else.
fn resume_argv(argv: &[String], seen: Option<&Session>) -> Option<Vec<String>> {
    // The lead's own program finds its conversation by itself (lead.rs).
    if argv.get(1).is_some_and(|a| a == "phantom-run") {
        return Some(argv.to_vec());
    }
    let i = argv.iter().position(|a| a == "--session-id")?;
    // Another program can stand in front of it, as env or sandbox-exec, and stays there. A program with no agent in it gets all its words again.
    let at = agent_at(argv).unwrap_or(0);
    let kind = agents::kind(argv[at].rsplit('/').next().unwrap_or_default());
    let first = kind.map(|k| Session { agent: k.into(), id: argv.get(i + 1).cloned().unwrap_or_default(), resume: String::new(), store: seen.map(|s| s.store.clone()).unwrap_or_default(), name: String::new() });
    let known = seen.filter(|s| Some(s.agent.as_str()) == kind && !s.transcripts().is_empty()).cloned().or(first);
    let mut out = argv.to_vec();
    if known.as_ref().is_none_or(|s| !s.transcripts().is_empty()) {
        // Without its first prompt, which it has had.
        if let Some(again) = known.and_then(|s| agents::resume_argv(&s.agent, &argv[at..], &s.id)) {
            return Some([&argv[..at], &again].concat());
        }
        out[i] = "--resume".into();
    }
    Some(out)
}

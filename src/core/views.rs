// The other lists in the overview's popup: his automations with their runs (C-a a),
// and the settings (C-a S).
// The box, the split, the scrolling and the filter are the overview's
// (list.rs); here is what is in them and what their keys do. Everything a key does
// is a command too, and goes the way that takes. Letters are keys here, so a filter
// begins with /.
use super::Core;
use super::keys::tab_key;
use super::list::{Line, List, light, marks, wrap};
use super::popup::{LIST, Shape};
use crate::state::State;
use crate::auto::{self, Run};
use crate::draw::{self, Brush, Grid};
use crate::input::{self, Ev, KeyEv};
use crate::layout::{PaneId, Rect};
use crate::look::{self, mix};
use super::settings::Set;
use crate::vt::{Key, Mods, Style, columns};
use crate::plug::{self, Is};
use crate::rows::{self, Hit};
use crate::{find, view};
use serde_json::{Value, json};
use std::hash::{Hash, Hasher};

/// Of one automation the runs that are listed: the latest. All are counted.
const LISTED: usize = 200;
/// Of a log what is read to show its end.
const TAIL: u64 = 64 << 10;

/// Which list the popup has.
#[derive(Clone, Default, PartialEq)]
pub(super) enum What {
    #[default]
    Panes,
    Autos,
    /// The runs of one automation.
    Runs(String),
    Settings,
}

impl What {
    pub(super) fn title(&self, ascii: bool) -> String {
        match self {
            What::Panes => "overview".into(),
            What::Autos => "automations".into(),
            What::Settings => "settings".into(),
            What::Runs(name) => format!("automations {} {name}", if ascii { "-" } else { "·" }),
        }
    }

    pub(super) fn empty(&self) -> &'static str {
        if *self == What::Autos { "no automations yet; n makes one" } else { "it has not run yet" }
    }

    /// Whether its first and last row say how much is out of view.
    pub(super) fn marks(&self) -> bool {
        matches!(self, What::Panes | What::Settings)
    }

    /// Whether what is known of the selected line is beside the list.
    pub(super) fn beside(&self) -> bool {
        *self != What::Settings
    }
}

/// All automations, as `ph auto --json` has them, and all runs, the latest last.
#[derive(Default)]
pub(super) struct Autos {
    list: Vec<Value>,
    runs: Vec<Run>,
    /// Nothing has changed since.
    pub(super) read: bool,
}

/// Not one of a few choices: Enter waits for the key.
const PREFIX: &str = "prefix";
/// The way to the list of keys, at the end of the settings.
const ALL_KEYS: &str = "all keys";
/// Where the columns of the settings begin: the value, or the button of a plugin, and what it does. What one can choose stands at the
/// left, and at the right is only text.
const VALUE: i32 = 17;
const DOES: i32 = 33;

impl Set {
    /// It has no next value: Enter waits for what he types.
    fn typed(&self) -> bool {
        self.choices.is_empty() && self.value.parse::<i64>().is_err()
    }

    /// What Enter sets, or with -1 the key to the left: the next choice or the one
    /// before, round, or a number one more or less.
    fn next(&self, by: i64) -> String {
        let next = match self.choices.iter().position(|c| *c == self.value) {
            _ if self.typed() => self.value.clone(),
            Some(i) => self.choices[(i as i64 + by).rem_euclid(self.choices.len() as i64) as usize].to_string(),
            // One of his own, by the command: a number goes on from there, and a command gives way to the first choice.
            None => self.value.parse::<i64>().map_or_else(|_| self.choices[0].into(), |n| (n + by).max(0).to_string()),
        };
        format!("{}={next}", self.name)
    }

    /// The command that does the same.
    fn runs(&self) -> String {
        if self.name == ALL_KEYS { "ph keys".into() } else { format!("ph set {}", self.next(1)) }
    }
}

/// What stands for the row of a plugin, which can have the name of a setting, and one of his own that of one that comes with ph.
fn row_id(p: &plug::Row) -> PaneId {
    id_of(&format!("{} {}", if p.is == Is::Ships { "shipped" } else { "plugin" }, p.name))
}

/// What stands for a line of a view where a list has the numbers of panes. Not its
/// place: that is another's when one comes or goes, and a key would hit the wrong one.
pub(super) fn id_of(name: &str) -> PaneId {
    let mut h = std::hash::DefaultHasher::new();
    name.hash(&mut h);
    h.finish() as PaneId | 1 << 31
}

fn run_key(r: &Run) -> String {
    if r.run_id.is_empty() { format!("{} {:?} {}", r.name, r.scheduled_at, r.outcome) } else { r.run_id.clone() }
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

/// When a run began, or should have.
fn time(r: &Run) -> i64 {
    r.start.or(r.scheduled_at).unwrap_or(0)
}

fn at(t: i64) -> String {
    format!("{} {}", auto::day(t), auto::clock(t))
}

/// Late, and nothing makes up for it now.
fn late(a: &Value) -> bool {
    a["overdue"] == true && a["running"].is_null() && a["paused"] != true
}

/// A run of it stopped short and waits for him.
fn open(a: &Value) -> bool {
    a["unfinished"].as_array().is_some_and(|u| !u.is_empty()) && a["running"].is_null() && a["paused"] != true
}

/// The mark and the word of an outcome. That there was nothing to do is no failure: it
/// differs from one in shape, colour and word.
fn outcome(o: &str, b: &Brush) -> [(String, Style); 2] {
    let (state, mark) = match o {
        "ok" => (State::Done, draw::mark(State::Done, b.ascii)),
        "failed" => (State::Error, draw::mark(State::Error, b.ascii)),
        "blocked-on-owner" => (State::Blocked, draw::mark(State::Blocked, b.ascii)),
        "running" => (State::Working, b.mark(State::Working)),
        "nothing-to-do" => (State::Idle, draw::mark(State::Idle, b.ascii)),
        _ => (State::Blocked, if b.ascii { "~" } else { "◌" }), // it was due and was not done
    };
    let dim = draw::fg(draw::DIM);
    let ink = if state == State::Idle { draw::fg(draw::GREY) } else { b.state(state) };
    [(format!("{mark} "), ink), (o.into(), if matches!(state, State::Idle | State::Done) { dim } else { ink })]
}

/// An agent's logo, or a character for it; a command has the shell's.
fn sign(agent: &str, b: &Brush) -> (String, Style) {
    match agent {
        "" => ("$ ".into(), draw::fg(draw::DIM)),
        _ if b.logos() => b.sign(agent, State::Idle, false),
        _ => (format!("{:2}", rows::icon(agent, b.ascii)), draw::fg(look::THEME[0])),
    }
}

/// The pieces one after another; the column after them.
fn puts(g: &mut Grid, x: i32, y: i32, parts: &[(String, Style)], b: &Brush, end: i32) -> i32 {
    parts.iter().fold(x, |x, (t, st)| draw::put(g, x, y, &draw::cut(t, end - x, b.ascii), *st, end))
}

/// The end of a log that is kept.
fn tail(path: &str) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let mut b = Vec::new();
    let _ = std::fs::File::open(path).and_then(|mut f| {
        let from = f.metadata()?.len().saturating_sub(TAIL);
        f.seek(SeekFrom::Start(from))?;
        f.read_to_end(&mut b)
    });
    String::from_utf8_lossy(&b).into_owned()
}

impl Core {
    /// Read what there is of automations, if something has changed since. The runs of
    /// years are one file, so not at every frame.
    pub(super) fn load_autos(&mut self) {
        if self.autos.read {
            return;
        }
        let (mut list, mut runs) = (Vec::new(), Vec::new());
        if let Some(dir) = self.dir() {
            let names = auto::names(&dir);
            if !names.is_empty() {
                runs = auto::runs(&dir);
                let states = auto::states(&dir);
                list = names.iter().map(|n| self.describe(&dir, n, &states, &runs)).collect();
            }
        }
        self.autos = Autos { list, runs, read: true };
        self.match_runs();
    }

    fn runs_of(&self, name: &str) -> impl Iterator<Item = &Run> {
        self.autos.runs.iter().rev().filter(move |r| r.name == name)
    }

    /// What the runs that stopped short need him for: one line for each automation, with the
    /// pane its agent is still in and that pane's state, if there is one.
    pub(super) fn auto_needs(&self) -> Vec<Value> {
        let of = |a: &Value| {
            let all = a["unfinished"].as_array()?;
            let r: Run = serde_json::from_value(all.last()?.clone()).ok()?;
            let pane = self.panes.values().find(|p| p.auto == r.name && p.run.is_none() && p.agent.as_ref().is_none_or(|s| s.id == r.session));
            Some(json!({"name": r.name, "run_id": r.run_id, "needs": r.needs(), "since": r.end, "agent": r.agent, "runs": all.len(), "pane": pane.map_or("", |p| &p.name), "state": pane.map_or("", |p| p.state.word())}))
        };
        self.autos.list.iter().filter_map(of).collect()
    }

    /// How many are late or unfinished, and how many run now.
    pub(super) fn auto_late(&self) -> (usize, usize) {
        let of = |f: fn(&Value) -> bool| self.autos.list.iter().filter(|a| f(a)).count();
        (of(|a| late(a) || open(a)), of(|a| a["running"].is_object()))
    }

    /// The same for the sidebar: in words, or in a narrow one as a single number in the
    /// colour of the more urgent.
    pub(super) fn auto_counts(&self, w: i32, b: &Brush) -> Vec<(String, Style)> {
        let (late, now) = self.auto_late();
        let (amber, blue) = (b.state(State::Blocked), b.state(State::Working));
        if w < super::list::NARROW {
            return Some(((late + now).to_string(), if late > 0 { amber } else { blue })).filter(|_| late + now > 0).into_iter().collect();
        }
        let words = [(late, "late", amber), (now, "now", blue)].into_iter().filter(|c| c.0 > 0);
        words.enumerate().map(|(i, (n, what, ink))| (format!("{}{n} {what}", if i > 0 { " " } else { "" }), ink)).collect()
    }

    // ---- opening, and what is selected ----

    /// C-a a: a view in the popup, or away with it. `name` is selected in it, else the
    /// first that is late.
    pub(super) fn toggle_view(&mut self, what: What, name: &str) {
        let open = self.list.as_ref().is_some_and(|l| l.what == what || what == What::Autos && matches!(l.what, What::Runs(_))) && name.is_empty();
        self.close_popup();
        if open || self.front().is_none() {
            return;
        }
        if what == What::Settings {
            self.plugins = plug::known(&self.dir().unwrap_or_default()); // the files are read once, since each is checked
        }
        self.autos.read = false; // he may have changed a file himself
        self.load_autos();
        let first = || self.autos.list.iter().find(|a| late(a)).map_or("", |a| text(a, "name"));
        // The settings begin where he was last.
        let at = if name.is_empty() && what == What::Settings { if self.set_at == 0 { id_of(self.settings()[0].name) } else { self.set_at } } else { id_of(if name.is_empty() { first() } else { name }) };
        self.list = Some(List { what, at, ..Default::default() });
    }

    /// What is selected, by name, for the snapshot.
    pub(super) fn list_name(&self, id: PaneId) -> Option<String> {
        match self.list.as_ref().map_or(&What::Panes, |l| &l.what) {
            What::Panes => super::list::entry_name(id).or_else(|| self.item_at(id).map(|i| if i.pane.is_empty() { i.who } else { i.pane })).or_else(|| self.panes.get(&id).map(|p| p.name.clone())).or_else(|| self.heading_name(id)),
            What::Autos => self.auto_at(id).map(|a| text(a, "name").into()),
            What::Runs(n) => self.run_at(n, id).map(run_key),
            What::Settings => self.plugin_at(id).map(|p| p.name.clone()).or_else(|| self.setting_at(id).map(|s| s.name.into())),
        }
    }

    fn auto_at(&self, id: PaneId) -> Option<&Value> {
        self.autos.list.iter().find(|a| id_of(text(a, "name")) == id)
    }

    fn run_at(&self, name: &str, id: PaneId) -> Option<&Run> {
        self.runs_of(name).find(|r| id_of(&run_key(r)) == id)
    }

    /// What `ph set` lists, and at the end the way to the keys.
    fn setting_rows(&self) -> Vec<Set> {
        let keys = Set { group: "Keys", name: ALL_KEYS, what: "the list of them, to look one up or press it", choices: &[], or: "", value: String::new() };
        self.settings().into_iter().chain([keys]).collect()
    }

    fn plugin_at(&self, id: PaneId) -> Option<&plug::Row> {
        self.plugins.iter().find(|p| row_id(p) == id)
    }

    fn setting_at(&self, id: PaneId) -> Option<Set> {
        self.setting_rows().into_iter().find(|s| id_of(s.name) == id)
    }

    /// The next value of a setting (1) or the one before (-1), as its command does it.
    fn turn(&mut self, id: PaneId, by: i64) {
        let Some(s) = self.setting_at(id) else { return };
        if s.name == ALL_KEYS {
            return self.toggle_popup('?', "keys", "keys", LIST);
        }
        if s.typed() {
            let now = if [PREFIX, "map"].contains(&s.name) { String::new() } else { s.value };
            return self.list.iter_mut().for_each(|l| (l.ask, l.value) = (Some(s.name.into()), now.clone()));
        }
        self.set_here(&s.next(by));
    }

    /// The button of a plugin (`Is::button`), or one of the keys beside it. No request does this. To turn one on needs a key of the
    /// host user's own, as the y on the page of one that is new does: it starts a program that runs as them.
    fn press_button(&mut self, id: PaneId, button: &str) {
        let (Some(name), Some(dir)) = (self.plugin_at(id).map(|p| p.name.clone()), self.dir()) else { return };
        let feed = plug::read(&dir, &name).is_ok_and(|p| !p.get("feed").is_empty());
        let done = match button {
            "Install" | "Update" => {
                self.not_come.remove(&name);
                self.close_popup();
                let argv = [super::popup::ph(), "plugins".into(), "yes".into(), String::new(), name.clone()].to_vec();
                self.open_popup(argv, &dir, &format!("plugin {name}"), Shape { size: (80, 90), at: (50, 50) }, &[]).map(|_| ())
            }
            "Turn on" if !self.hand => Err(self.not_his().into()),
            "Turn on" => plug::sleep(&dir, &name, false).and_then(|()| if feed { self.restart_feed(&name).map(|_| ()) } else { Ok(()) }),
            _ => {
                self.stop_feed(&name);
                if button == "Remove" { crate::added::gone(&dir, &name).map(|said| self.say("plugins", said.lines().next().unwrap_or_default().into())) } else { plug::sleep(&dir, &name, true) }
            }
        };
        self.log(json!({"op": "plugin", "name": name, "button": button, "ok": done.is_ok(), "from": format!("client {}", self.from.unwrap_or(0))}));
        self.plugins = plug::known(&dir);
        if let Err(e) = done {
            self.say(&name, e);
        }
    }

    /// p in the settings: to the plugins, and back to where he was.
    fn visit_plugins(&mut self, id: PaneId) {
        let (first, here, setting) = (self.plugins.first().map(row_id), self.plugin_at(id).is_some(), id_of(self.settings()[0].name));
        let Some(l) = &mut self.list else { return };
        l.filter.clear();
        (l.at, l.back) = if here { (if l.back == 0 { setting } else { l.back }, 0) } else { (first.unwrap_or(id), id) };
    }

    /// The key he pressed for it. One that is nothing with ctrl says how it should be.
    fn set_prefix(&mut self, k: &KeyEv) {
        self.set_here(&format!("prefix={}{}", if k.mods == Mods::CTRL { "C-" } else { "" }, if k.key == Key::Tab { 'i' } else { k.cp }));
    }

    // ---- keys and clicks ----

    /// A key while a view has them; false if it goes on to ph's keys without a prefix.
    pub(super) fn view_key(&mut self, e: &Ev) -> bool {
        let id = self.list_at().unwrap_or(0);
        let Some(l) = &mut self.list else { return false };
        let k = match e {
            Ev::Paste(b) if l.typing => {
                l.filter.extend(String::from_utf8_lossy(b).chars().filter(|c| !c.is_control()));
                self.first_found();
                return true;
            }
            Ev::Paste(b) if l.what == What::Settings && l.ask.as_ref().is_some_and(|a| a != PREFIX) => {
                l.value.extend(String::from_utf8_lossy(b).chars().filter(|c| !c.is_control()));
                return true;
            }
            Ev::Key(k) => k,
            _ => return true,
        };
        if tab_key(k).is_some() {
            return false;
        }
        if !l.typing && id > 0 {
            l.at = id; // the first a filter left stays selected when that goes
        }
        if !std::mem::take(&mut l.remove).is_empty() {
            if k.text == "y" {
                self.press_button(id, "Remove");
            }
            return true;
        }
        if let Some(name) = l.ask.take() {
            if name == PREFIX && l.what == What::Settings {
                if k.key != Key::Escape {
                    self.set_prefix(k);
                }
                return true;
            }
            if l.what == What::Settings {
                match k.key {
                    Key::Escape => {}
                    Key::Enter => {
                        let word = format!("{name}={}", l.value.trim());
                        self.set_here(&word);
                    }
                    _ => {
                        input::edit_line(&mut l.value, k);
                        l.ask = Some(name);
                    }
                }
                return true;
            }
            if k.text == "y" {
                self.auto_do("rm", &name);
            }
            return true;
        }
        let j = if l.typing { Mods::CTRL } else { k.mods };
        match (k.key, k.cp) {
            (Key::ArrowDown, _) => self.list_step(1),
            (Key::ArrowUp, _) => self.list_step(-1),
            (_, 'j') if k.mods == j => self.list_step(1),
            (_, 'k') if k.mods == j => self.list_step(-1),
            (Key::Escape, _) if l.typing || !l.filter.is_empty() => {
                (l.typing, l.filter) = (false, String::new());
                if l.at == 0 {
                    l.at = l.from;
                }
            }
            (Key::Escape, _) => match &l.what {
                What::Runs(n) => *l = List { what: What::Autos, at: id_of(n), ..Default::default() },
                _ => self.close_popup(),
            },
            (_, 'q') if !l.typing && k.mods.is_empty() => return self.view_key(&Ev::Key(input::key_from_cp(27, Mods::empty()))),
            (Key::Enter, _) if l.typing => (l.typing, l.at) = (false, id),
            _ if l.typing => {
                input::edit_line(&mut l.filter, k);
                self.first_found();
            }
            (Key::Enter, _) => self.view_enter(id),
            (Key::ArrowRight, _) | (_, 'l') if l.what == What::Settings && k.mods.is_empty() => self.turn(id, 1),
            (Key::ArrowLeft, _) | (_, 'h') if l.what == What::Settings && k.mods.is_empty() => self.turn(id, -1),
            _ if k.text == "/" => (l.typing, l.from) = (true, l.at),
            _ if k.mods.is_empty() => self.view_letter(id, &k.text),
            _ => {}
        }
        true
    }

    /// A click selects, and one on what is selected is Enter.
    pub(super) fn view_click(&mut self, id: PaneId) {
        if self.list_at() == Some(id) {
            return self.view_enter(id);
        }
        if let Some(l) = &mut self.list {
            (l.at, l.ask) = (id, None);
            l.remove.clear();
        }
    }

    fn view_enter(&mut self, id: PaneId) {
        match self.list.as_ref().map(|l| l.what.clone()) {
            Some(What::Autos) => {
                let Some(name) = self.auto_at(id).map(|a| text(a, "name").to_string()) else { return };
                self.list = Some(List { what: What::Runs(name), ..Default::default() }); // the latest
            }
            Some(What::Runs(n)) => {
                let Some(r) = self.run_at(&n, id).cloned() else { return };
                if let Some(pane) = self.pane_of(&r.run_id) {
                    self.close_popup();
                    self.focus_pane(pane);
                } else if std::path::Path::new(&r.log).is_file() {
                    self.close_popup();
                    let title = format!("{n} {} {}", if self.ui.iter().any(|c| c.ascii) { "-" } else { "·" }, at(time(&r)));
                    if let Err(e) = view::reading(&r.log).and_then(|argv| self.open_popup(argv, "", &title, Shape { size: (90, 92), at: (50, 50) }, &[])) {
                        self.say("ph view", e);
                    }
                }
            }
            Some(What::Settings) => match self.plugin_at(id).map(|p| p.is) {
                Some(is) if is.button().is_empty() => self.say("plugins", if is == Is::Ships { "it comes with ph and stays on; where it opens files, a plugin of your own that opens the same goes before it" } else { "it cannot be used as it is; its row says why" }.into()),
                Some(is) => self.press_button(id, is.button()),
                None => self.turn(id, 1),
            },
            _ => {}
        }
    }

    fn view_letter(&mut self, id: PaneId, key: &str) {
        match self.list.as_ref().map(|l| l.what.clone()) {
            Some(What::Settings) => match (key, self.plugin_at(id)) {
                ("p", _) => self.visit_plugins(id),
                ("u", Some(p)) if p.newer && p.is != Is::Changed => self.press_button(id, "Update"),
                ("x", Some(p)) if p.added => {
                    let name = p.name.clone();
                    self.list.iter_mut().for_each(|l| l.remove = name.clone());
                }
                _ => {}
            },
            Some(What::Autos) if key == "n" => self.toggle_popup('n', "auto add", "new automation", self.quick_shape()),
            Some(What::Runs(n)) if key == "o" => {
                if let Some(r) = self.run_at(&n, id).cloned() {
                    self.go_on(&r);
                }
            }
            Some(What::Autos) => {
                let Some(a) = self.auto_at(id) else { return };
                let (name, paused) = (text(a, "name").to_string(), a["paused"] == true);
                match key {
                    "r" => self.auto_do("run", &name),
                    "p" => self.auto_do(if paused { "resume" } else { "pause" }, &name),
                    "e" => self.toggle_popup('e', &format!("auto edit {name}"), &format!("edit {name}"), self.quick_shape()),
                    "d" | "x" => self.list.iter_mut().for_each(|l| l.ask = Some(name.clone())),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// As `ph auto run NAME` and the like.
    fn auto_do(&mut self, what: &str, name: &str) {
        self.log(json!({"op": "auto", "do": what, "name": name, "from": format!("client {}", self.from.unwrap_or(0))}));
        if let Err(e) = self.request_auto(&json!({"do": what, "name": name}).to_string()) {
            self.say(&format!("ph auto {what} {name}"), e);
        }
    }

    /// Enter on a run in the sidebar: its session, or without one what the run printed.
    pub(super) fn go_on_with(&mut self, name: &str, run: &str) {
        let session = self.dir().and_then(|d| auto::session(&d, run)).is_some();
        let of = self.runs_of(name).find(|r| r.run_id == run).cloned().filter(|_| session);
        match of {
            Some(r) => self.go_on(&r),
            None => {
                self.toggle_view(What::Autos, name);
                self.view_enter(id_of(name));
            }
        }
    }

    /// The agent of a run that is over, in its session: where it is open, else in a
    /// new tab, as `ph open` does.
    fn go_on(&mut self, r: &Run) {
        let open = self.panes.values().find(|p| !r.session.is_empty() && p.agent.as_ref().is_some_and(|a| a.id == r.session)).map(|p| p.id);
        if let Some(id) = open {
            self.close_popup();
            return self.focus_pane(id);
        }
        let Some(s) = self.dir().and_then(|d| auto::session(&d, &r.run_id)) else { return self.say("cannot go on with it", "the run has no session of an agent".into()) };
        self.close_popup();
        // One that stopped short goes on in that pane, once he writes in it.
        let env = self.run_env(&r.name);
        let auto = if env.first().is_some_and(|e| e.1 == r.run_id) { r.name.clone() } else { String::new() };
        match self.open(None, super::Dir::H, "", Vec::new(), &r.folder, if auto.is_empty() { &[] } else { &env }) {
            Ok(id) => {
                let line = crate::told::again(s.back(), &s.agent, !auto.is_empty(), true);
                self.panes.entry(id).and_modify(|p| p.auto = auto);
                self.panes[&id].input.send((line + "\r").into_bytes());
            }
            Err(e) => self.say("ph open", e),
        }
    }

    // ---- the list ----

    pub(super) fn view_lines(&self, l: &List, sel: PaneId, w: i32, b: &Brush) -> Vec<Line> {
        let words: Vec<String> = l.filter.split_whitespace().map(str::to_lowercase).collect();
        // How far what was typed is from the best hit, by which the lines stand. They keep their order if nothing is typed.
        let far = |hits: &[Hit]| hits.iter().map(rows::far).sum::<usize>();
        let wash = |id| if id == sel { 2 } else { 0 };
        let (dim, grey, name_ink) = (draw::fg(draw::DIM), draw::fg(draw::GREY), draw::fg(draw::NAME));
        let bright = draw::fg(draw::BRIGHT);
        let mut out = Vec::new();
        match &l.what {
            What::Panes => {}
            What::Autos => {
                let mut found = Vec::new();
                for a in &self.autos.list {
                    let (name, paused) = (text(a, "name"), a["paused"] == true);
                    let last = if a["running"].is_null() { text(&a["last"], "outcome") } else { "running" };
                    let broken = !text(a, "error").is_empty();
                    let state = if broken { "cannot run" } else if paused { "paused" } else if late(a) { "overdue" } else if open(a) { "unfinished" } else { "" };
                    let Some(hits) = rows::hits(&words, name, &[text(a, "agent"), last, state], &[text(a, "says")]) else { continue };
                    let marks = marks(&words, &hits);
                    let lit = |s: &str, ink| light(&[(s, true)], ink, true, &marks);
                    let id = id_of(name);
                    let ink = if id == sel { bright } else if paused { grey } else if late(a) || last == "running" || broken { bright } else { name_ink };
                    let right = if last.is_empty() {
                        vec![("has not run".into(), grey)]
                    } else {
                        let [mark, word] = outcome(last, b);
                        [vec![mark], lit(&word.0, word.1)].concat()
                    };
                    let first = Line { pane: Some(id), text: [vec![("  ".into(), dim), sign(text(a, "agent"), b)], lit(name, ink)].concat(), right, wash: wash(id), ..Default::default() };
                    let next = a["next"].as_i64().map(|t| if auto::day(t) == "today" { auto::clock(t) } else { auto::day(t) }).unwrap_or_default();
                    let mut right = Vec::new();
                    match state {
                        "cannot run" => right.extend(lit(state, b.state(State::Error))),
                        "paused" => right.extend(lit(state, grey)),
                        "overdue" => {
                            let l = &a["last"];
                            let since = l["scheduled_at"].as_i64().or(l["start"].as_i64()).unwrap_or(0);
                            right.extend(lit(state, b.state(State::Blocked)));
                            right.push((format!(" {}", super::list::span((auto::now() - since).max(0) as u64)), b.state(State::Blocked)));
                            right.push((format!(" {} {next}", if b.ascii { "-" } else { "·" }), dim));
                        }
                        "unfinished" => {
                            right.extend(lit(state, b.state(State::Blocked)));
                            right.push((format!(" {} {next}", if b.ascii { "-" } else { "·" }), dim));
                        }
                        _ => right.push((next, dim)),
                    }
                    let says = light(&[("    ", false), (text(a, "says"), true)], if paused { grey } else { dim }, false, &marks);
                    found.push((far(&hits), [first, Line { pane: Some(id), text: says, right, wash: wash(id), ..Default::default() }]));
                }
                found.sort_by_key(|f| f.0);
                for (_, lines) in found {
                    if !out.is_empty() {
                        out.push(Line::default());
                    }
                    out.extend(lines);
                }
            }
            What::Runs(n) => {
                let mut found = Vec::new();
                for r in self.runs_of(n).take(LISTED) {
                    let o = if r.going() { "running" } else { &r.outcome };
                    let when = at(time(r));
                    let Some(hits) = rows::hits(&words, "", &[o], &[&when, &r.reason]) else { continue };
                    let marks = marks(&words, &hits);
                    let id = id_of(&run_key(r));
                    let ink = if id == sel { bright } else { name_ink };
                    let [mark, word] = outcome(o, b);
                    let pad = " ".repeat(16usize.saturating_sub(when.chars().count()));
                    let text = [light(&[(" ", false), (&when, true), (&pad, false)], ink, false, &marks), vec![mark], light(&[(&word.0, true)], word.1, true, &marks)].concat();
                    found.push((far(&hits), Line { pane: Some(id), text, right: vec![(r.took(), grey)], wash: wash(id), ..Default::default() }));
                }
                found.sort_by_key(|f| f.0);
                out.extend(found.into_iter().map(|f| f.1));
            }
            What::Settings => {
                // Every row under its group: how each word hits it, and its lines.
                type Row = (Vec<Hit>, Vec<Line>);
                let mut groups: Vec<(&str, Vec<Row>)> = Vec::new();
                let mut add = |group, hits, lines| match groups.last_mut().filter(|g| g.0 == group) {
                    Some(g) => g.1.push((hits, lines)),
                    None => groups.push((group, vec![(hits, lines)])),
                };
                for p in &self.plugins {
                    let Some(hits) = rows::hits(&words, &p.name, &["Plugins", p.is.word(), p.is.button()], &[&p.what]) else { continue };
                    let lines = self.plugin_lines(p, row_id(p) == sel, w, b, &marks(&words, &hits));
                    add("Plugins", hits, lines);
                }
                for s in &self.setting_rows() {
                    let Some(hits) = rows::hits(&words, s.name, &[s.group], &[s.what, &s.value]) else { continue };
                    let marks = marks(&words, &hits);
                    let mut lines = Vec::new();
                    let id = id_of(s.name);
                    let on = id == sel;
                    let (ink, more) = if on { (bright, bright) } else { (name_ink, dim) };
                    let of = |w: i32| w.max(0) as usize;
                    let does = w - DOES - 1;
                    let pad = |s: &str, n: usize| " ".repeat(n.saturating_sub(s.chars().count()));
                    let mut text = light(&[("   ", false), (s.name, true), (&pad(s.name, of(VALUE - 5)), false)], ink, true, &marks);
                    let room = of(DOES - VALUE - 2);
                    let value = draw::cut(&s.value, room as i32, b.ascii);
                    if on && !s.value.is_empty() {
                        let [open, close] = if b.ascii { ["< ", " >"] } else { ["‹ ", " ›"] };
                        text.push((open.into(), key_ink()));
                        text.extend(light(&[(&value, true)], Style { bold: true, ..bright }, false, &marks));
                        text.push((format!("{close}{}", pad(&value, room)), key_ink()));
                    } else {
                        text.extend(light(&[("  ", false), (&value, true), (&pad(&value, room + 2), false)], bright, false, &marks));
                    }
                    let what = draw::cut(s.what, does - 1, b.ascii);
                    text.extend(light(&[(&what, true), (&pad(&what, of(does)), false)], more, false, &marks));
                    let line = |text| Line { pane: Some(id), text, wash: wash(id), ..Default::default() };
                    lines.push(line(text));
                    if on {
                        let mut text = vec![(" ".repeat(of(VALUE)), dim)];
                        for c in s.choices.iter().chain(Some(&s.or).filter(|o| !o.is_empty())) {
                            text.extend([(c.to_string(), if *c == s.value { Style { bold: true, ..bright } } else { dim }), ("   ".into(), dim)]);
                        }
                        text.push((if s.runs().is_empty() { String::new() } else { format!("in a shell: {}", s.runs()) }, grey));
                        if text.len() > 1 {
                            lines.push(line(text));
                        }
                    }
                    add(s.group, hits, lines);
                }
                groups.iter_mut().for_each(|g| g.1.sort_by_key(|r| far(&r.0)));
                groups.sort_by_key(|g| g.1.iter().map(|r| far(&r.0)).min());
                for (group, rows) in groups {
                    if !out.is_empty() {
                        out.push(Line::default());
                    }
                    let hit: Vec<_> = rows.iter().flat_map(|r| marks(&words, &r.0)).collect();
                    out.push(Line { text: light(&[(" ", false), (group, true)], Style { bold: true, ..draw::fg(look::THEME[0]) }, true, &hit), ..Default::default() });
                    out.extend(rows.into_iter().flat_map(|r| r.1));
                }
            }
        }
        out
    }

    /// A plugin: its button, or how it stands if it has none, and what it does. Below it why it did not come.
    fn plugin_lines(&self, p: &plug::Row, on: bool, w: i32, b: &Brush, marks: &[(&str, rows::How)]) -> Vec<Line> {
        let (bright, dim) = (draw::fg(draw::BRIGHT), draw::fg(draw::DIM));
        // A text in a column of `n`, with what hit lit, between what is only there for the eye.
        let cell = |[open, s, close]: [&str; 3], n: i32, ink, name| {
            let s = draw::cut(s, n - 1 - columns(open) - columns(close), b.ascii);
            let pad = " ".repeat((n.max(1) as usize).saturating_sub([open, &s, close].iter().map(|t| t.chars().count()).sum()));
            light(&[(open, false), (&s, true), (close, false), (&pad, false)], ink, name, marks)
        };
        let press = match p.is.button() {
            "" => (["", p.is.word(), ""], dim),
            button => (["[ ", button, " ]"], if on { key_ink() } else { bright }),
        };
        let line = |text| Line { pane: Some(row_id(p)), text, wash: if on { 2 } else { 0 }, ..Default::default() };
        let name = cell(["", &p.name, ""], VALUE - 3, if on { bright } else { draw::fg(draw::NAME) }, true);
        let first = [vec![("   ".into(), dim)], name, cell(press.0, DOES - VALUE, press.1, true), cell(["", &p.what, ""], w - DOES - 1, if on { bright } else { dim }, false)].concat();
        let why = self.not_come.get(&p.name).filter(|_| p.is != Is::Ships).map_or("", |e| e);
        [first].into_iter().chain(wrap(why, w - DOES - 1, 3).into_iter().map(|l| vec![(" ".repeat(DOES as usize), dim), (l, b.state(State::Error))])).map(line).collect()
    }

    /// What the columns of the settings are, beside the filter.
    pub(super) fn view_head(&self, g: &mut Grid, r: Rect) {
        let grey = draw::fg(draw::GREY);
        // Over the button of a plugin there is nothing to say.
        if self.list_at().and_then(|id| self.plugin_at(id)).is_none() {
            draw::put(g, VALUE, 0, "now", grey, r.w);
        }
        draw::put(g, DOES, 0, "what it does", grey, r.w);
    }

    /// The last row of the list: its keys, or what it asks.
    pub(super) fn view_foot(&self, g: &mut Grid, l: &List, r: Rect, b: &Brush) {
        let keys: &[(&str, &str)] = match &l.what {
            _ if l.typing => &[("enter", "keep it"), ("esc", "show all")],
            What::Settings if !l.remove.is_empty() => &[],
            What::Settings => match self.list_at().and_then(|id| self.plugin_at(id)) {
                Some(p) => {
                    let all = [("enter", p.is.button()), ("u", if p.newer && p.is != Is::Changed { "Update" } else { "" }), ("x", if p.added { "Remove" } else { "" }), ("p", "back to the settings"), ("j k", "move"), ("/", "filter"), ("esc", "close")];
                    return foot(g, 1, r.h - 1, &all.into_iter().filter(|k| !k.1.is_empty()).collect::<Vec<_>>(), r.w);
                }
                None => &[("enter", "the next value"), ("left right", "back and on"), ("p", "plugins"), ("j k", "move"), ("/", "filter"), ("esc", "close")],
            },
            What::Runs(_) => &[("enter", "read it"), ("o", "go on with it"), ("esc", "back")],
            _ => &[("enter", "runs"), ("r", "run now"), ("p", "pause"), ("e", "edit"), ("n", "new")],
        };
        if let Some(name) = l.ask.as_ref().filter(|a| l.what == What::Settings && *a != PREFIX) {
            let ask = [(format!("{name}: "), b.state(State::Blocked)), (format!("{}{}", l.value, if b.ascii { "_" } else { "▏" }), Style::default()), ("  enter sets it, esc leaves it".into(), draw::fg(draw::DIM))];
            puts(g, 1, r.h - 1, &ask, b, r.w);
            return;
        }
        if l.ask.is_some() && l.what == What::Settings {
            puts(g, 1, r.h - 1, &[("press the new prefix".into(), b.state(State::Blocked)), (": ctrl and a letter. Escape keeps the one there is".into(), draw::fg(draw::DIM))], b, r.w);
            return;
        }
        if let Some(name) = l.ask.as_ref().or(Some(&l.remove).filter(|n| !n.is_empty())) {
            let ask = [(format!("remove {name}? "), b.state(State::Blocked)), ("y".into(), key_ink()), (" yes, any other key no".into(), draw::fg(draw::DIM))];
            puts(g, 1, r.h - 1, &ask, b, r.w);
            return;
        }
        foot(g, 1, r.h - 1, keys, r.w);
    }

    // ---- what is beside it ----

    pub(super) fn view_beside(&self, g: &mut Grid, l: &List, id: PaneId, r: Rect, b: &Brush) {
        match &l.what {
            What::Autos => self.about_auto(g, id, r, b),
            What::Runs(n) => self.about_run(g, n, id, r, b),
            _ => {}
        }
    }

    fn about_auto(&self, g: &mut Grid, id: PaneId, r: Rect, b: &Brush) {
        let Some(a) = self.auto_at(id) else { return };
        let (bright, dim, grey) = (draw::fg(draw::BRIGHT), draw::fg(draw::DIM), draw::fg(draw::GREY));
        let end = r.x + r.w;
        let name = text(a, "name");
        puts(g, r.x, 0, &[(name.into(), Style { bold: true, ..bright }), (format!("  {}", find::short(text(a, "folder"))), dim)], b, end);
        let mut y = 2;
        let mut row = |k: &str, v: &[(String, Style)]| {
            draw::put(g, r.x, y, k, grey, end);
            puts(g, r.x + 9, y, v, b, end);
            y += 1;
        };
        if !text(a, "error").is_empty() {
            for (i, l) in wrap(text(a, "error"), r.w - 9, 3).into_iter().enumerate() {
                row(if i == 0 { "error" } else { "" }, &[(l, b.state(State::Error))]);
            }
        }
        row("when", &[(text(a, "says").into(), bright)]);
        let run = |v: &Value| serde_json::from_value::<Run>(v.clone()).ok();
        let (last, now) = (run(&a["last"]), run(&a["running"]));
        if let Some(l) = &now {
            let [mark, word] = outcome("running", b);
            row("now", &[mark, word, (format!("  since {}", at(time(l))), dim)]);
        }
        if let Some(l) = &last {
            let [mark, word] = outcome(&l.outcome, b);
            let why = if l.reason.is_empty() { String::new() } else { format!(", {}", l.reason) };
            row("last", &[mark, word, (format!("  {}{why}", at(time(l))), dim)]);
        }
        row("next", &[a["next"].as_i64().map_or(("paused".into(), grey), |t| (at(t), bright))]);
        let model = Some(text(a, "model")).filter(|m| !m.is_empty()).map(|m| format!("  {m}")).unwrap_or_default();
        let (agent, cmd) = (text(a, "agent"), text(a, "cmd"));
        if !agent.is_empty() {
            row("agent", &[sign(agent, b), (agent.into(), bright), (model, dim)]);
        }
        for (i, l) in wrap(if cmd.is_empty() { text(a, "prompt") } else { cmd }, r.w - 9, 3).into_iter().enumerate() {
            row(if i > 0 { "" } else if cmd.is_empty() { "prompt" } else { "command" }, &[(l, bright)]);
        }
        if !text(a, "skip_if").is_empty() {
            row("skip-if", &[(text(a, "skip_if").into(), bright)]);
        }
        row("file", &[(find::short(text(a, "file")), dim)]);
        let kept = self.runs_of(name).filter(|r| !r.run_id.is_empty()).count();
        let folder = self.dir().map(|d| find::short(&auto::folder(&d, ""))).unwrap_or_default();
        row("runs", &[(kept.to_string(), bright), (format!(", kept in {}", folder.trim_end_matches('/')), dim)]);
        y += 1;
        let paused = a["paused"] == true;
        let does = [
            ("enter", "its runs", format!("ph auto log {name}")),
            ("r", "run it now", format!("ph auto run {name}")),
            ("p", if paused { "go on with it" } else { "pause it" }, format!("ph auto {} {name}", if paused { "resume" } else { "pause" })),
            ("e", "edit it", format!("ph auto edit {name}")),
            ("n", "a new one", "ph auto add".into()),
            ("d", "remove it", format!("ph auto rm {name}")),
        ];
        for (k, what, command) in &does {
            draw::put(g, r.x, y, k, key_ink(), end);
            draw::put(g, r.x + 7, y, what, bright, end);
            draw::put(g, r.x + 23, y, &draw::cut(command, r.w - 23, b.ascii), grey, end);
            y += 1;
        }
        let Some(of) = now.as_ref().or(last.as_ref()).filter(|l| !l.run_id.is_empty()) else { return };
        if y + 4 <= r.h {
            draw::put(g, r.x, y + 1, if now.is_some() { "what it shows now" } else { "the end of the last run" }, grey, end);
            draw::put(g, r.x, y + 2, &rule(r.w - 1, b), rule_ink(), end);
            self.end_of(g, of, Rect { y: y + 3, h: r.h - y - 3, ..r });
        }
    }

    fn about_run(&self, g: &mut Grid, name: &str, id: PaneId, r: Rect, b: &Brush) {
        let Some(run) = self.run_at(name, id) else { return };
        let (bright, dim, grey) = (draw::fg(draw::BRIGHT), draw::fg(draw::DIM), draw::fg(draw::GREY));
        let end = r.x + r.w;
        puts(g, r.x, 0, &[(at(time(run)), Style { bold: true, ..bright }), (format!("  {}", run.run_id), dim)], b, end);
        let [mark, word] = outcome(if run.going() { "running" } else { &run.outcome }, b);
        let dot = if b.ascii { " - " } else { " · " };
        let more = [run.took(), run.exit.map(|e| format!("exit {e}")).unwrap_or_default(), if run.trigger == auto::Trigger::Manual { "started by hand".into() } else { String::new() }, run.agent.clone(), run.model.clone()];
        let more: String = more.iter().filter(|m| !m.is_empty()).map(|m| format!("{dot}{m}")).collect();
        puts(g, r.x, 1, &[mark, word, (more, dim)], b, end);
        let mut y = 2;
        for l in wrap(&run.reason, r.w, 3) {
            draw::put(g, r.x, y, &l, bright, end);
            y += 1;
        }
        if run.run_id.is_empty() {
            return;
        }
        self.end_of(g, run, Rect { y: y + 1, h: r.h - y - 3, ..r });
        let what = if self.pane_of(&run.run_id).is_some() { [" goes to its pane".to_string(), String::new()] } else { [" reads it: ".into(), format!("ph view {}", find::short(&run.log))] };
        let [says, command] = what;
        puts(g, r.x, r.h - 1, &[("enter".into(), key_ink()), (says, dim), (command, grey)], b, end);
    }

    /// The last lines of a run: of its log, or of its pane while it goes on.
    fn end_of(&self, g: &mut Grid, run: &Run, r: Rect) {
        let pane = self.pane_of(&run.run_id).and_then(|id| self.panes.get(&id));
        let all = pane.map_or_else(|| tail(&run.log), |p| p.text(false));
        let lines: Vec<&str> = all.trim_end().lines().collect();
        for (i, l) in lines[lines.len().saturating_sub(r.h.max(0) as usize)..].iter().enumerate() {
            draw::put(g, r.x, r.y + i as i32, l, draw::fg(draw::NAME), r.x + r.w);
        }
    }
}

fn key_ink() -> Style {
    Style { bold: true, ..draw::fg(look::bright(look::THEME[2])) }
}

pub(super) fn rule_ink() -> Style {
    draw::fg(mix((0, 0, 0), look::THEME[0], 0.35))
}

pub(super) fn rule(w: i32, b: &Brush) -> String {
    (if b.ascii { "-" } else { "─" }).repeat(w.max(0) as usize)
}

/// Keys and what they do, as many as fit.
fn foot(g: &mut Grid, x: i32, y: i32, keys: &[(&str, &str)], end: i32) {
    let mut x = x;
    for (k, what) in keys {
        if x + columns(k) + 1 + columns(what) > end {
            return;
        }
        x = draw::put(g, x, y, k, key_ink(), end);
        x = draw::put(g, x + 1, y, what, draw::fg(draw::DIM), end) + 2;
    }
}

// The notifications: one for every row that enters the list of what waits for him
// (core/inbox.rs), and nothing else, with the log of every decision. A
// small app of ours shows it (helper/), because macOS takes notifications only from
// an app. In notify/cli.rs: `ph notify`. Not
// here: what is a row, and the marks on tabs and panes, which show every state all the time.
pub mod cli;

use crate::state::State;
use crate::layout::PaneId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::sync::mpsc::{Sender, channel};
use crate::clock::Instant;
use std::time::Duration;

/// A finished agent often goes on by itself at once: only then is it done.
const SETTLE: Duration = Duration::from_secs(2);
/// Once sent, a notification is left alone for this long, whatever he does: one
/// that is cleared before macOS has shown it is never shown, and macOS took 3.6 s
/// to look at one on his machine (2026-12-23).
const SHOWN: Duration = Duration::from_secs(5);
/// With this many notifications up from the last minute the next ones share one.
const BURST: usize = 3;
const MINUTE: Duration = Duration::from_secs(60);
/// The shared notification's name. A pane's own notification has the pane's.
const SHARED: &str = "+more";
/// Longest text of a notification, in characters: macOS shows about two lines.
const TEXT: usize = 120;
/// The button of a notification, which does what a click does. No "Allow" beside
/// it: a notification shows a part of a question, and answers are typed in the pane.
const GO: &str = "Go to it";
/// How the helper is told what not every notification has.
const SUBTITLE: &str = "PH_BANNER_SUBTITLE";
const BUTTON: &str = "PH_BANNER_BUTTON";

pub struct Setting {
    pub name: &'static str,
    pub what: &'static str,
    /// None for a number.
    pub choices: &'static [&'static str],
    default: &'static str,
}

const fn set(name: &'static str, what: &'static str, choices: &'static [&'static str], default: &'static str) -> Setting {
    Setting { name, what, choices, default }
}

const MODE: usize = 0;
const SOUND: usize = 1;
const HOOK: usize = 2;
const WAIT: usize = 3;
pub const SETTINGS: [Setting; 4] = [
    set("mode", "on: send them; log: only write down what would be sent; off: neither", &["log", "on", "off"], "log"),
    set("sound", "which notifications make a sound; blocked: only those of an agent that needs you", &["none", "blocked", "all"], "blocked"),
    set("hook", "what a Claude Code hook of your own announces too: send it as well, or skip it", &["send", "skip"], "send"),
    set("wait", "seconds a blocked agent waits for you before the notification", &[], "6"),
];

/// The settings, each as the word he would type.
#[derive(Clone, PartialEq)]
pub struct Settings([String; SETTINGS.len()]);

impl Default for Settings {
    fn default() -> Self {
        Settings(std::array::from_fn(|i| SETTINGS[i].default.into()))
    }
}

impl Settings {
    fn is(&self, i: usize, v: &str) -> bool {
        self.0[i] == v
    }

    fn num(&self, i: usize) -> u64 {
        self.0[i].parse().unwrap_or(0)
    }

    /// `mode=on wait=10`: all of it, or nothing and what is wrong.
    fn change(&mut self, words: &str) -> Result<(), String> {
        let mut new = self.clone();
        for w in words.split_whitespace() {
            let (k, v) = w.split_once('=').ok_or_else(|| format!("{w:?} is not a setting; say for example mode=on"))?;
            let i = SETTINGS.iter().position(|s| s.name == k).ok_or_else(|| format!("no setting {k:?}; there are {}", SETTINGS.map(|s| s.name).join(", ")))?;
            let c = SETTINGS[i].choices;
            if c.is_empty() && v.parse::<u32>().is_err() {
                return Err(format!("{k} is a number"));
            }
            if !c.is_empty() && !c.contains(&v) {
                return Err(format!("{k} is one of {}", c.join(", ")));
            }
            new.0[i] = v.into();
        }
        *self = new;
        Ok(())
    }

    fn saved(&self) -> BTreeMap<String, String> {
        SETTINGS.iter().zip(&self.0).map(|(s, v)| (s.name.into(), v.clone())).collect()
    }
}

/// What an agent wants, and whose it is.
#[derive(Clone, Default)]
pub struct Event {
    pub pane: String,
    pub tab: String,
    pub agent: String,
    /// Its folder, if the tab has another pane with the same agent.
    pub folder: String,
    pub state: State,
    pub kind: String,
    pub msg: String,
    /// Its state as the title of its pane shows it: `(°□°) ▲ blocked`.
    pub face: String,
    /// How long its agent worked for it.
    pub worked: Duration,
}

/// The rule: every row has a notification (his decision of 27 December 2026: "any notifications that i get should get banners"),
/// wherever he is and whatever it is. A reason (Err) against it is that the row was there before ph was restarted, `old`, and
/// is only said again, or that a hook of his own tells him of the same. The reasons are fixed texts, so the log can count them. What only time can tell, a row that was dealt with before its
/// notification was due, has been settled before this.
fn decide(s: &Settings, e: &Event, old: bool) -> Result<&'static str, &'static str> {
    if old {
        return Err("its row was there before ph was restarted");
    }
    // His hook hears Claude Code's permission_prompt, which comes for a
    // question too, and idle_prompt, which comes a minute after the end.
    if s.is(HOOK, "skip") && e.agent == "claude" && matches!(e.state, State::Done | State::Blocked) && !matches!(e.kind.as_str(), "auth" | "needs") {
        return Err("your own hook announces it");
    }
    Ok(match e.state {
        State::Blocked => "waits for you",
        State::Error => "failed",
        _ => "finished",
    })
}

/// How long a pane's agent has worked in this run. A question in the middle is part of the run, but not of the time.
struct Work {
    state: State,
    behind: usize,
    since: Instant,
    worked: Duration,
}

/// What we know of one row.
struct Watch {
    event: Event,
    since: Instant,
    /// When to decide, while it is not settled.
    due: Option<Instant>,
    /// Its notification is up (or would be), and whether that is the shared one.
    up: Option<bool>,
    /// When it was sent, and when it is to go, once something has said so.
    sent: Option<Instant>,
    goes: Option<Instant>,
    /// The row was there at the start of ph, and nobody has said it again.
    old: bool,
    /// The row has been dealt with: it is forgotten once its notification is gone.
    read: bool,
}

impl Watch {
    fn new(event: Event) -> Self {
        Watch { event, since: Instant::now(), due: None, up: None, sent: None, goes: None, old: false, read: false }
    }
}

/// What the layout file keeps.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Saved {
    day: String,
    sent: u64,
    /// The rows whose notifications are up, which share one, and under which name.
    shown: Vec<(u64, bool, String)>,
    click: String,
}

/// What the helper is to do: its arguments, and what else it is told, by name.
type Job = (Vec<String>, Vec<(&'static str, String)>);

pub struct Notify {
    settings: Settings,
    /// By the number of the row.
    rows: BTreeMap<u64, Watch>,
    work: BTreeMap<PaneId, Work>,
    /// How many notifications today, and which day that is.
    day: String,
    sent: u64,
    /// The notifications of the last minute that are still up, for BURST.
    recent: Vec<(u64, Instant)>,
    /// What kept the last click from raising ph's window; empty if nothing did.
    click: String,
    log: String,
    helper: String,
    sock: String,
    /// To the thread that runs the helper, once there is one.
    to_helper: Option<Sender<Job>>,
    helping: Option<std::thread::JoinHandle<()>>,
}

impl Notify {
    /// `dir`: the folder ph keeps everything in.
    pub fn new(dir: Option<String>, sock: &str) -> Self {
        let sock = std::path::absolute(sock).map_or(sock.into(), |p| p.to_string_lossy().into_owned());
        let log = dir.as_ref().map(|d| format!("{d}/notify.jsonl")).unwrap_or_default();
        let helper = cli::helper(&dir.unwrap_or_default());
        Notify { settings: Settings::default(), rows: BTreeMap::new(), work: BTreeMap::new(), day: String::new(), sent: 0, recent: Vec::new(), click: String::new(), log, helper, sock, to_helper: None, helping: None }
    }

    // ---- what the core tells ----

    /// The state of a pane, for how long its agent works: what runs behind it after a reply is its work too, and the next
    /// turn goes on with it.
    pub fn works(&mut self, id: PaneId, state: State, behind: usize) {
        let now = Instant::now();
        let w = self.work.entry(id).or_insert_with(|| Work { state: State::None, behind: 0, since: now, worked: Duration::ZERO });
        if w.state == State::Working || w.behind > 0 {
            w.worked += now - w.since;
        }
        if state == State::Working && w.state != State::Blocked && w.behind == 0 {
            w.worked = Duration::ZERO;
        }
        (w.state, w.behind, w.since) = (state, behind, now);
    }

    pub fn worked(&self, id: PaneId) -> Duration {
        self.work.get(&id).map_or(Duration::ZERO, |w| w.worked)
    }

    /// A row is in the list and unread. Each has one notification, also if it is said again.
    pub fn row(&mut self, n: u64, e: Event) {
        if self.knows(n) {
            if let Some(w) = self.rows.get_mut(&n).filter(|w| w.old && w.due.is_none()) {
                (w.event, w.due) = (e, Some(Instant::now()));
            }
            return;
        }
        let wait = match e.state {
            State::Blocked => Duration::from_secs(self.settings.num(WAIT)),
            State::Done => SETTLE,
            _ => Duration::ZERO,
        };
        self.rows.insert(n, Watch { due: Some(Instant::now() + wait), ..Watch::new(e) });
    }

    pub fn knows(&self, n: u64) -> bool {
        self.rows.get(&n).is_some_and(|w| !w.read)
    }

    /// It is unread, and has had its notification, or needs none.
    pub fn known(&mut self, n: u64) {
        self.rows.insert(n, Watch::new(Event::default()));
    }

    /// He, or time, has dealt with it, or it is snoozed.
    pub fn gone(&mut self, n: u64) {
        let Some(w) = self.rows.get_mut(&n) else { return };
        w.read = true;
        if w.due.take().is_some() {
            let e = w.event.clone();
            self.write(&e, "nothing", if e.state == State::Blocked { "answered in time" } else { "dealt with in time" }, None);
        }
        self.fade(n);
        self.rows.retain(|_, w| !w.read || w.up.is_some());
    }

    /// The end of a turn with work behind it. Its row has its notification when that is over: the end is the news.
    pub fn goes_on(&self, e: &Event) {
        self.write(e, "nothing", "replied, and work goes on behind it", None);
    }

    /// The owner came to this pane from elsewhere, or typed in it: what is up has
    /// done its work.
    pub fn seen(&mut self, pane: &str) {
        self.fade_of(pane, |_| true);
    }

    /// Something was entered there: that it had finished is old.
    pub fn asked(&mut self, pane: &str) {
        self.fade_of(pane, |e| e.state == State::Done);
    }

    fn fade_of(&mut self, pane: &str, which: fn(&Event) -> bool) {
        let of: Vec<u64> = self.rows.iter().filter(|(_, w)| w.event.pane == pane && which(&w.event)).map(|(n, _)| *n).collect();
        of.into_iter().for_each(|n| self.fade(n));
    }

    /// What is up for this row goes, but not before it was shown.
    fn fade(&mut self, n: u64) {
        let Some(w) = self.rows.get_mut(&n).filter(|w| w.up.is_some() && w.goes.is_none()) else { return };
        w.goes = Some(w.sent.map_or_else(Instant::now, |t| t + SHOWN));
    }

    /// A pane is closed: what is up leads nowhere now, and what is still to come leads only to the window.
    pub fn closed(&mut self, id: PaneId, pane: &str) {
        self.work.remove(&id);
        let of: Vec<u64> = self.rows.iter().filter(|(_, w)| w.event.pane == pane).map(|(n, _)| *n).collect();
        for n in of {
            self.take_down(n);
            self.rows.entry(n).and_modify(|w| w.event.pane = format!("+{n}"));
        }
        self.rows.retain(|_, w| !w.read);
    }

    /// When something is to be decided next.
    pub fn due(&self) -> Option<Instant> {
        self.rows.values().flat_map(|w| [w.due, w.goes]).flatten().min()
    }

    /// The rows to decide about now.
    pub fn ripe(&self) -> Vec<u64> {
        let now = Instant::now();
        self.rows.iter().filter(|(_, w)| w.due.is_some_and(|t| now >= t)).map(|(n, _)| *n).collect()
    }

    /// Take down what is to go now. Whether anything was.
    pub fn tidy(&mut self) -> bool {
        let now = Instant::now();
        let go: Vec<u64> = self.rows.iter().filter(|(_, w)| w.goes.is_some_and(|t| now >= t)).map(|(n, _)| *n).collect();
        go.iter().for_each(|n| self.take_down(*n));
        self.rows.retain(|_, w| !w.read || w.up.is_some());
        !go.is_empty()
    }

    pub fn judge(&mut self, n: u64) {
        let today = local("%Y-%m-%d");
        if today != self.day {
            (self.day, self.sent) = (today, 0);
        }
        let Some(w) = self.rows.get_mut(&n) else { return };
        w.due = None;
        let (e, old) = (w.event.clone(), std::mem::take(&mut w.old));
        match decide(&self.settings, &e, old) {
            Err(why) => self.write(&e, "nothing", why, None),
            Ok(why) => self.send(n, &e, why),
        }
    }

    // ---- notifications ----

    fn send(&mut self, n: u64, e: &Event, why: &str) {
        let now = Instant::now();
        // A pane that has a notification of its own gets the next in its place.
        let mut own = false;
        for w in self.rows.iter_mut().filter(|(m, w)| **m != n && w.event.pane == e.pane && w.up == Some(false)).map(|(_, w)| w) {
            (own, w.up, w.goes) = (true, None, None);
        }
        self.recent.retain(|(m, t)| now - *t < MINUTE && self.rows.get(m).is_some_and(|w| w.up == Some(false)));
        let shared = self.recent.len() >= BURST && !own;
        let another = shared && self.rows.values().any(|w| w.up == Some(true));
        if !shared {
            self.recent.push((n, now));
        }
        self.sent += !another as u64;
        let Some(w) = self.rows.get_mut(&n) else { return };
        (w.up, w.sent, w.goes) = (Some(shared), Some(now), None);
        let (mut title, mut body) = words(e);
        let mut first = e.pane.clone();
        let mut sharing: Vec<&Watch> = self.rows.values().filter(|w| w.up == Some(true)).collect();
        if shared && sharing.len() > 1 {
            sharing.sort_by_key(|w| w.since);
            first = sharing[0].event.pane.clone(); // a click goes to the one that has waited longest
            title = format!("{} more agents want you", sharing.len());
            body = one_line(&sharing.iter().map(|w| name(&w.event)).collect::<Vec<_>>().join(", "));
        }
        let sharing = sharing.len();
        let on = self.settings.is(MODE, "on");
        self.write(e, if on { "sent" } else { "log" }, why, Some((&title, &body)));
        if on {
            let sound = self.settings.is(SOUND, "all") || (self.settings.is(SOUND, "blocked") && e.state == State::Blocked);
            let banner = if shared { SHARED } else { &e.pane };
            // This is the place for another way to reach him, his phone for
            // example: the same words, handed to another program.
            // One that stands for many has no face; only a question needs him now.
            let subtitle = if sharing > 1 { String::new() } else { e.face.clone() };
            let button = if e.state == State::Blocked { GO } else { "" };
            self.run(&["post", banner, &first, &self.sock.clone(), if sound { "sound" } else { "none" }, &title, &body], vec![(SUBTITLE, subtitle), (BUTTON, button.into())]);
        }
    }

    /// Take a row's notification away. The shared one goes with the last row in it.
    fn take_down(&mut self, n: u64) {
        let Some(w) = self.rows.get_mut(&n) else { return };
        w.goes = None;
        let Some(shared) = w.up.take() else { return };
        let banner = if shared { SHARED.into() } else { w.event.pane.clone() };
        if self.settings.is(MODE, "on") && !(shared && self.rows.values().any(|w| w.up == Some(true))) {
            self.run(&["clear", &banner], vec![]);
        }
    }

    /// Take every notification away.
    fn clear(&mut self) {
        let any = self.rows.values_mut().filter_map(|w| w.up.take()).count() > 0;
        if any && self.settings.is(MODE, "on") {
            self.run(&["clear", "all"], vec![]);
        }
    }

    /// The layout is about to be forgotten, and the next panes get the same
    /// names: a notification left behind would lead to a wrong one.
    pub fn forget(&mut self) {
        self.clear();
        self.to_helper = None;
        if let Some(t) = self.helping.take() {
            let _ = t.join(); // the daemon ends next: only here it waits, under a second
        }
    }

    /// Have the helper do something. A thread of its own runs one after the
    /// other, so that a notification and its taking away stay in order and nothing
    /// here waits. What the helper complains about ends up in daemon.log.
    fn run(&mut self, args: &[&str], more: Vec<(&'static str, String)>) {
        let helper = self.helper.clone();
        let to = self.to_helper.get_or_insert_with(|| {
            let (tx, rx) = channel::<Job>();
            self.helping = Some(std::thread::spawn(move || {
                for (args, more) in rx {
                    let mut cmd = std::process::Command::new(&helper);
                    match cmd.args(args).envs(more).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).spawn() {
                        // The core may reap it first; then this only says that it is gone.
                        Ok(mut child) => drop(child.wait()),
                        Err(e) => eprintln!("ph: cannot run {helper}: {e}"),
                    }
                }
            }));
            tx
        });
        let _ = to.send((args.iter().map(|a| a.to_string()).collect(), more));
    }

    // ---- the log ----

    /// One line for each decision, with the notification's words only if there is
    /// (or would be) a notification.
    fn write(&self, e: &Event, decision: &str, why: &str, banner: Option<(&str, &str)>) {
        if self.settings.is(MODE, "off") || self.log.is_empty() {
            return;
        }
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let mut v = serde_json::json!({
            "t": ms, "time": local("%Y-%m-%d %H:%M:%S"), "pane": e.pane, "tab": e.tab, "agent": e.agent,
            "state": e.state, "kind": e.kind, "worked": e.worked.as_secs(), "decision": decision, "why": why,
        });
        if let Some((title, body)) = banner {
            (v["title"], v["body"]) = (title.into(), body.into());
        }
        use std::os::unix::fs::OpenOptionsExt;
        let f = std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(&self.log);
        if let Err(err) = f.and_then(|mut f| writeln!(f, "{v}")) {
            eprintln!("ph: cannot write {}: {err}", self.log);
        }
    }

    // ---- settings and restart ----

    /// The settings with `mode=on wait=10` changed, all of it or nothing.
    pub fn could(&self, words: &str) -> Result<Settings, String> {
        let mut new = self.settings.clone();
        new.change(words)?;
        if words.contains("mode=on") && !std::path::Path::new(&self.helper).exists() {
            return Err("the app that shows notifications is not installed; run ph setup --notify".into());
        }
        Ok(new)
    }

    pub fn change(&mut self, words: &str) -> Result<(), String> {
        let new = self.could(words)?;
        if new.0[MODE] != self.settings.0[MODE] {
            self.clear(); // with the old mode: only then are there any
            self.sent = 0; // what log only counted was never sent
        }
        self.settings = new;
        Ok(())
    }

    /// For `ph notify`: how many went today, and where everything is.
    pub fn how(&self) -> serde_json::Value {
        let sent = if self.day == local("%Y-%m-%d") { self.sent } else { 0 };
        serde_json::json!({"mode": self.settings.0[MODE], "sent": sent, "log": self.log, "click": self.click})
    }

    /// The app says how a click went, for `ph notify`: `refused` when macOS does
    /// not let it control Ghostty, else what Ghostty said.
    pub fn clicked(&mut self, why: &str) {
        self.click = one_line(why);
    }

    /// Notifications are on and nothing can show them.
    pub fn no_app(&self) -> bool {
        self.settings.is(MODE, "on") && !std::path::Path::new(&self.helper).exists()
    }

    /// What he has set, for the settings file.
    pub fn settings(&self) -> BTreeMap<String, String> {
        self.settings.saved()
    }

    /// From the settings file. One that is gone has its default.
    pub fn set(&mut self, s: &BTreeMap<String, String>) {
        for (k, v) in s {
            let _ = self.settings.change(&format!("{k}={v}"));
        }
    }

    pub fn saved(&self) -> Saved {
        let on = self.settings.is(MODE, "on");
        let shown = self.rows.iter().filter(|_| on).filter_map(|(n, w)| Some((*n, w.up?, w.event.pane.clone()))).collect();
        Saved { day: self.day.clone(), sent: self.sent, shown, click: self.click.clone() }
    }

    /// After a restart: the notifications that were up are still there, and the rows that `wait` have had theirs.
    pub fn restore(&mut self, s: Saved, wait: Vec<u64>) {
        (self.day, self.sent, self.click) = (s.day, s.sent, s.click);
        for n in wait {
            self.rows.insert(n, Watch { old: true, ..Watch::new(Event::default()) });
        }
        for (n, shared, pane) in s.shown {
            let read = !self.knows(n);
            self.rows.insert(n, Watch { up: Some(shared), old: !read, read, ..Watch::new(Event { pane, ..Default::default() }) });
            if read {
                self.fade(n);
            }
        }
    }
}

/// Whose notification it is: the tab, the agent in it, and its folder where
/// that alone would name two panes.
fn name(e: &Event) -> String {
    let folder = if e.folder.is_empty() { String::new() } else { format!(" · {}", e.folder) };
    let agent = if e.agent.is_empty() { String::new() } else { format!(" · {}", e.agent) };
    one_line(&format!("{}{agent}{folder}", e.tab))
}

/// A notification's title and text. The text says all there is: hardly anyone
/// clicks a notification.
fn words(e: &Event) -> (String, String) {
    let worked = match e.worked.as_secs() {
        s @ 0..60 => format!("{} s", s.max(1)),
        s => format!("{} min", (s + 30) / 60),
    };
    let what = match (e.state, e.kind.as_str()) {
        (State::Blocked, "permission") => "asks for permission".into(),
        (State::Blocked, "question") => "has a question".into(),
        (State::Blocked, "auth") => "needs a login".into(),
        (State::Blocked, "hangs") => "may hang".into(),
        (State::Blocked, _) => "waits for you".into(),
        (State::Error, "broke") => "broke off".into(),
        (State::Error, _) => "failed".into(),
        _ => format!("finished after {worked}"),
    };
    let msg = if e.kind == "needs" { e.msg.clone() } else if e.msg.trim().is_empty() { what } else { format!("{what}: {}", e.msg) };
    (name(e), one_line(&msg))
}

/// Text from an agent, fit to show: one line, short, without control
/// characters or the ones that turn the direction of what follows.
fn one_line(s: &str) -> String {
    let s: String = s.chars().filter(|c| !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).collect();
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= TEXT { s } else { s.chars().take(TEXT - 1).collect::<String>() + "…" }
}

/// The time here, in strftime's format.
fn local(format: &str) -> String {
    let format = std::ffi::CString::new(format).unwrap_or_default();
    let mut buf = [0u8; 64];
    // SAFETY: tm is plain data that localtime_r fills, and strftime writes at
    // most the size it is given.
    let n = unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        libc::strftime(buf.as_mut_ptr().cast(), buf.len(), format.as_ptr(), &tm)
    };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Settings, agent, state, kind, and the answer.
    type Case = (&'static str, &'static str, State, &'static str, Result<&'static str, &'static str>);

    /// A unit test on purpose, where this project has workflows: the rule is a
    /// decision of the owner's, and this table is that decision, every case
    /// and its answer side by side, which 20 workflows would only hide. The
    /// workflows a01 to a06 test the paths around it. Change a line here only
    /// when he has changed his mind. He did on 27 December 2026: "any notifications that i get should get banners.
    /// no choosing of one vs other. etc." Until then the tab in front, a hidden session that only finished
    /// and a program that never was an agent had none.
    #[test]
    fn the_rule() {
        let usual = "";
        let table: &[Case] = &[
            // settings     agent     state      kind
            (usual,         "claude", State::Blocked, "permission", Ok("waits for you")),
            (usual,         "claude", State::Blocked, "question",   Ok("waits for you")),
            (usual,         "codex",  State::Error,   "",           Ok("failed")),
            (usual,         "claude", State::Done,    "",           Ok("finished")),
            // His own hook, if he leaves Claude's prompts and ends to it.
            ("hook=skip",   "claude", State::Blocked, "permission", Err("your own hook announces it")),
            ("hook=skip",   "claude", State::Blocked, "question",   Err("your own hook announces it")),
            ("hook=skip",   "claude", State::Done,    "",           Err("your own hook announces it")),
            ("hook=skip",   "claude", State::Blocked, "auth",       Ok("waits for you")),
            ("hook=skip",   "claude", State::Blocked, "needs",      Ok("waits for you")),
            ("hook=skip",   "claude", State::Error,   "",           Ok("failed")),
            ("hook=skip",   "codex",  State::Blocked, "permission", Ok("waits for you")),
        ];
        for (set, agent, state, kind, want) in table {
            let mut s = Settings::default();
            s.change(set).unwrap();
            let e = Event { agent: agent.to_string(), state: *state, kind: kind.to_string(), ..Default::default() };
            assert_eq!(decide(&s, &e, false), *want, "{set} {agent} {state} {kind}");
            assert!(decide(&s, &e, true).is_err(), "old news after a restart: {agent} {state}");
        }
    }
}

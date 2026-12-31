// The core: every pane, terminal and layout, owned by one thread.
//
// libghostty-vt terminals are not Send, so the compiler makes us keep them all
// on one thread. Everything else (socket connections, pty readers and
// writers, stream writers) runs on its own thread and talks
// to the core only through the Msg channel. Nothing the core does blocks on a
// client or a program: pane input goes through a per-pane writer thread, and
// stream output through a per-client queue with a byte budget.
//
// The rest of `impl Core` is in src/core/, one file per kind of work: the modules
// below. Same struct, same thread; they are only separate files. Here: the struct, the loop, opening, closing and
// moving panes, attention and layout.
mod again;
mod answers;
mod asks;
mod auto;
mod children;
mod commands;
mod comments;
mod cut;
mod dialog;
mod feed;
mod float;
mod hidden;
mod inbox;
mod keys;
mod lead;
mod links;
mod list;
mod mac;
mod missing;
mod news;
mod pane;
mod permit;
mod popup;
mod render;
mod recent;
mod requests;
mod saved;
mod settings;
mod tell;
mod temp;
mod views;

use crate::state::State;
use crate::draw;
use crate::input::{Decoder, Ev};
use crate::fx::Fx;
use crate::look::Look;
use crate::marks::Logos;
use crate::notes;
use crate::layout::{self, Dir, Node, PaneId, Rect};
use crate::notify::Notify;
use crate::proto::{Facts, Reply, Req, frame};
use crate::stream::Sub;
use crate::vt::Mode;
use crate::pty;
use crate::rows;
use keys::Drag;
use lead::Lead;
use children::NEEDS;
use list::{List, Side};
use pane::{LEARN_AFTER, Pane, cursor_shape};
use popup::Popup;
use render::{CLIENT_BEHIND, Client, FRAME, folder_name};
use requests::Wait;
use views::Autos;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Receiver, Sender, SyncSender};
use crate::clock::{self, Instant};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// What a pane says whose agent waits while things still run behind it.
fn still(n: usize) -> String {
    format!("{n} {} still running", if n == 1 { "thing" } else { "things" })
}

/// The most characters that a name given to a pane or a tab can have.
const LONGEST: usize = 100;
/// How long the status line shows a notice instead of who waits.
const NOTICE: Duration = Duration::from_secs(2);
/// A pane that he steps out of sooner than this, with nothing typed in it, was only on the way.
const STAYED: Duration = Duration::from_millis(500);
/// So long ph waits for more sessions to begin before it looks for them on the disk.
const INDEX_WAITS: Duration = Duration::from_secs(3);
/// Requests to stop whose answer is not written yet: server.rs writes it on a thread of its own.
pub static OWED: AtomicUsize = AtomicUsize::new(0);
/// How long a closed pane's program has after SIGHUP before SIGKILL.
const KILL_GRACE: Duration = Duration::from_secs(1);
/// How long it has after SIGKILL before ph says that it does not end. Nothing can refuse that
/// signal, so what is still there is stuck in macOS; the battery allows as long for each of
/// the hundreds of panes it closes. Then the next terminal may not open either (PTY-HANG.md in the design record).
const MUST_END: Duration = Duration::from_secs(10);
/// How long the saved layout keeps panes whose shells ended by a signal. What ends many of
/// them at once may be ending the daemon too, one after the other, and it may take a second.
const LOST_FOR: Duration = Duration::from_secs(10);

/// The program of a closed pane, until it has ended.
struct Dying {
    pid: i32,
    pane: String,
    /// When it gets SIGKILL, and after that when it counts as stuck.
    due: Instant,
    killed: bool,
    stuck: bool,
    /// The group of the job that was in front there, if that is another than the program's. A shell gives each job one of its own, by the
    /// number of its first command, which may have ended before the others.
    front: Option<i32>,
    /// The program has ended, and what it left behind still runs.
    gone: bool,
}

impl Dying {
    /// The program of this pane is told that its terminal goes. When ph `stops`, a job is left as it is.
    fn new(p: &Pane, stops: bool) -> Dying {
        let front = pty::foreground(p.master.as_raw_fd()).filter(|g| *g != p.pid && !stops);
        pty::kill_group(p.pid, libc::SIGHUP);
        Dying { pid: p.pid, pane: p.name.clone(), due: Instant::now() + KILL_GRACE, killed: false, stuck: false, front, gone: false }
    }

    /// Something of the pane still runs, though its program has ended.
    fn leaves(&self) -> bool {
        [Some(self.pid), self.front].into_iter().flatten().any(pty::group_lives)
    }

    fn end(&self) {
        [Some(self.pid), self.front].into_iter().flatten().for_each(|g| pty::kill_group(g, libc::SIGKILL));
    }
}

pub enum Msg {
    /// A request. For subscribe the connection comes along and the reply is
    /// sent on the stream instead (None comes back on the channel). For wait it
    /// comes along for its number, by which SubGone says that its client has gone.
    Req(Box<Req>, Option<(u64, UnixStream)>, SyncSender<Option<Reply>>),
    PtyOut(PaneId, Vec<u8>),
    /// Bytes typed in an attached client's terminal, and a request sent on
    /// its connection (its size).
    ClientIn(u64, Vec<u8>),
    ClientReq(u64, Box<Req>),
    /// What a feed sent, and where to say that it was dealt with: until then no more is read
    /// from it, so one that floods waits like a pane's program.
    Feed(u64, Result<Box<Req>, String>, SyncSender<()>),
    /// One program or more ended (SIGCHLD).
    Exited,
    SubGone(u64),
    /// Whether the window of a client is that of a terminal app, by who signed it, or None if macOS could not say.
    Whose(u64, Option<bool>),
    /// The load of the Mac, and whether it still knows who we are.
    Mac(f64, bool),
    /// Something for the status line, from a thread that did a thing for him: what, and why.
    Say(&'static str, String),
    Shutdown,
    /// The same signal, since the app that ph was started from has ended.
    AppEnded,
}

/// Where he has been, as Vim's jump list: `C-a o` goes back in it and `C-a O` forward. Each
/// pane is in it once, so it is never longer than there are panes.
#[derive(Default)]
struct Trail {
    back: Vec<PaneId>,
    here: Option<PaneId>,
    /// The next one is last.
    ahead: Vec<PaneId>,
    /// When he came here. None if by `C-a o` or `C-a O`: then it counts, however soon he leaves.
    came: Option<Instant>,
    /// He is leaving by a step to the neighbour, and not by a jump, which counts from anywhere.
    step: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tab {
    pub root: Node,
    pub active: PaneId,
    /// The folder it was opened in, or what the owner or an agent called it.
    #[serde(default)]
    pub name: String,
    /// The pane that floats over the tab (`C-a z`). Saved with the layout, so a
    /// zoomed tab comes back zoomed.
    #[serde(default)]
    pub zoom: Option<PaneId>,
    /// And that it has the whole window, over the sidebar too (`C-a Z`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub full: bool,
    /// While `ph layout` has arranged it: the panes as he had them, which arrangement it is
    /// and what that made. When the tab is no longer that, he has changed it.
    #[serde(default)]
    pub arranged: Option<(Node, usize, Node)>,
    /// Out of the row and without a number (hidden.rs).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

pub struct Config {
    pub state_path: String,
    pub log_path: String,
    pub sock_path: String,
    pub dir: String,
    pub default_argv: Vec<String>,
    pub scrollback_bytes: usize,
}

/// The tab row where the tabs do not fit: a window onto a longer one.
#[derive(Default)]
struct TabRow {
    first: usize,
    /// The first one after those in the row.
    end: usize,
    /// He asked for the page that ends with this one.
    last: Option<usize>,
    /// He scrolled it since the last frame: it glides there, but in cells, which cannot.
    rolled: bool,
    /// The wheel's reports since the last tab it went by, and whether they go back.
    turned: i32,
    back: bool,
    /// The tab in front, how many there are, and the window's columns, when it was last brought into view.
    shown: (usize, usize, u16),
}

pub struct Core {
    /// How far a test still sends the clock ahead, what every window is sent once it is
    /// there, so that the test knows when all before that has come, and whom to tell.
    ahead: Option<(Duration, Vec<u8>, SyncSender<Option<Reply>>)>,
    cfg: Config,
    tx: Sender<Msg>,
    panes: BTreeMap<PaneId, Pane>,
    /// In the order of their numbers, then the hidden ones, and the lead's at the end, which have none (lead.rs).
    tabs: Vec<Tab>,
    cur: usize,
    lead: Lead,
    awake: mac::Awake,
    health: mac::Health,
    ui_cols: u16,
    ui_rows: u16,
    /// The client in use, whose window that size is, and whose terminal the facts are of.
    in_use: Option<u64>,
    clients: i64,
    subs: Vec<Sub>,
    feeds: Vec<feed::Feed>,
    started: BTreeMap<String, feed::Started>,
    drops: u64,
    unhandled: u64,
    /// For the raw `input` request; each client has its own.
    dec: Decoder,
    /// ph waits for the key after its prefix, which is ctrl and `leader`.
    prefix: bool,
    leader: char,
    /// A name being typed for the tab this pane is in. None while
    /// nothing was typed: the name it has is only shown.
    rename: Option<(PaneId, Option<String>)>,
    next_id: PaneId,
    /// The names of closed panes that were a session's, the newest last (asks.rs).
    left: Vec<String>,
    dying: Vec<Dying>,
    last_saved: Vec<u8>,
    /// How many panes the layout on disk has, and when one that had more was kept.
    on_disk: (usize, Option<Instant>),
    /// Until when nothing is saved, since panes were lost to a signal (LOST_FOR).
    unsaved: Option<Instant>,
    /// Until when it stays written down who was in a turn, since a program was ended by a signal.
    worked: Option<Instant>,
    last_settings: Vec<u8>,
    save_err: String,
    /// The files of ph's own that cannot be written, each with why, once he was told (saved.rs).
    unwritten: BTreeMap<String, String>,
    shutting: Option<Instant>,
    /// It stops to be started again (`ph restart`).
    restarting: bool,
    /// And starts itself again (again.rs).
    again: bool,
    before: again::Before,
    buffer: String,
    ui: Vec<Client>,
    /// Whether the client's own terminal window has focus (focus events).
    term_focus: bool,
    /// The pane he came to last. None since he left the window.
    came_to: Option<PaneId>,
    /// Something may look different: draw for the clients.
    dirty: bool,
    /// The panes as last drawn, for each kind of client.
    kept: [Option<draw::Panes>; 4],
    /// The same of what floats over them.
    over: [[draw::Over; 2]; 4],
    /// Whether this is the staging copy (`ph --dev`). Kept, since every frame asks.
    staging: bool,
    /// When a frame was last sent: the next one waits FRAME after it.
    drawn: Option<Instant>,
    /// The client whose typing is being handled, for C-a d.
    from: Option<u64>,
    /// The one that typed last, for a key picked in the palette.
    typist: Option<u64>,
    /// What is handled now are keys of the host user: from a client in a window of a terminal app. Not what `ph press` or the
    /// request `input` do in their place. `dec_hand` is the same of what that request sent last.
    hand: bool,
    dec_hand: bool,
    /// Resize keys repeat without the prefix until this time, as tmux's -r.
    repeat: Option<Instant>,
    /// Columns each tab spans on row 0, for clicks.
    tab_spans: Vec<(i32, i32)>,
    /// And the φ before them, the way in to the lead.
    logo: i32,
    row: TabRow,
    waits: Vec<Wait>,
    /// What waits for him.
    inbox: inbox::Inbox,
    cuts: cut::Cuts,
    /// What has to be back after a start, and when ph looks for it.
    missing: missing::Missing,
    /// The commands of sessions that run, for the line in the log when one ends.
    commands: commands::Commands,
    tells: Vec<tell::Tell>,
    permits: permit::Permits,
    answers: answers::Answers,
    owed: comments::Owed,
    /// What happened to the agents, for `ph wait --any`.
    news: news::News,
    /// The append-only log of commands and state changes (ADR-001, ADR-002).
    log: Option<std::fs::File>,
    /// The day that its lines are of, in UTC.
    log_day: String,
    /// The pane `ph focus --waiting` went to last, and since when it was waiting then.
    jumped: Option<(PaneId, (usize, i64, u64))>,
    /// When to interrupt him with a notification.
    notify: Notify,
    /// Said on the status line until then: the key it answers, and what.
    notice: Option<(String, String, Instant)>,
    /// Files that could not be read at the start, for the first window to say.
    unread: Vec<String>,
    /// The pane focused before the current one, for C-\.
    last: Option<PaneId>,
    trail: Trail,
    /// The pane in front after the last message, and whether that was a visit to a hidden one.
    visit: Option<(PaneId, bool)>,
    /// A pane rang the bell since the last frame.
    bell: bool,
    /// Text copied since the last frame, by him or by a program in a pane,
    /// for the owner's clipboard.
    clip: Option<Vec<u8>>,
    /// A mouse drag in progress: a selection or a divider.
    drag: Option<Drag>,
    /// A press on a link to a file, until it is known whether it is a click.
    held: Option<links::Held>,
    /// The cards of the Floor that can be opened by their IDs.
    cards: links::Cards,
    /// The pane that was last told where the pointer is with no button down.
    hovered: Option<PaneId>,
    /// When and where a click on a link last opened a file.
    opened_file: Option<(Instant, (i32, i32))>,
    /// What a feed has floating over the panes.
    float: Option<float::Float>,
    /// The `ph view` of each such file, by its pid, and the pane that it asks for (links.rs).
    pages: Vec<(i32, PaneId)>,
    /// The last left click: when, where, and how many in a row.
    clicks: (Option<Instant>, i32, i32, u8),
    /// The pane whose copied mouse selection stops being painted, and when.
    leave: Option<(PaneId, Instant)>,
    /// The name of the tab in front, for the window title.
    tab_title: String,
    /// The owner's terminal's colours and cell size, from the last client
    /// that attached; programs asking for them get these.
    facts: Facts,
    /// The settings of the look, and what Ghostty's shader is told.
    fx: Fx,
    /// The official logos he has.
    logos: Logos,
    /// An agent works, by the last frame; and the turn of its mark in cells.
    working: bool,
    spun: (usize, Instant),
    /// What cells drew in front last, the pane and the columns of the tab;
    /// where that was before, since when; and when it took its last step.
    front: (Option<PaneId>, (i32, i32)),
    glide: Option<(Option<PaneId>, (i32, i32), Instant)>,
    stepped: Instant,
    /// When to look up what runs in the panes that printed.
    look_due: Option<Instant>,
    /// When a window that he is not in gets the frame that it was not given.
    behind_due: Option<Instant>,
    /// When the index of sessions is brought up to date, once for all that began until then.
    index_due: Option<Instant>,
    /// When we last asked what powers the machine.
    power_seen: Instant,
    front_seen: Instant,
    /// The pane that floats over the tab in front.
    popup: Option<Popup>,
    /// The overview while it is open as a popup, and while the sidebar has the
    /// keys; the sidebar as last drawn; when the times in them were made.
    list: Option<List>,
    /// The row of the settings that he was on last: the box opens there again, for as long as ph runs.
    set_at: PaneId,
    /// The plugins as the settings showed them when they were opened.
    plugins: Vec<crate::plug::Row>,
    /// Why one did not come the last time that it was fetched, for its row there.
    not_come: BTreeMap<String, String>,
    side_keys: Option<List>,
    /// The entry of the sidebar that opened what floats now, and the pane that was in
    /// front: closed, that leads back to the entry (`Core::come_back`).
    back: Option<(PaneId, Option<PaneId>)>,
    side: Side,
    /// The icon he has just pressed, until the frame that lights it.
    pressed: Option<crate::fx::Press>,
    /// The projects he has pinned, and the headings of the sidebar that he closed,
    /// each as the key of its group. Those are open again after a restart.
    pins: Vec<String>,
    /// The pane that C-a } or C-a { led into a tab, how that tab was before, and how it stood after the last of these keys (pane_on).
    passes: Option<(PaneId, Node, Node)>,
    closed: BTreeSet<String>,
    aged: Instant,
    /// When to look which automations are due; None without any. Those whose
    /// `skip-if` runs.
    auto_due: Option<Instant>,
    checks: Vec<auto::Check>,
    /// What the views and the sidebar show of them, read when it is drawn after a change.
    autos: Autos,
}

/// The program that was asked for, as it may stand in the log: only one that there is. Anything else is a word that somebody typed.
fn program_word(word: &str) -> String {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let there = !word.is_empty() && if word.contains('/') { std::path::Path::new(word).is_file() } else { std::env::split_paths(&path).any(|d| d.join(word).is_file()) };
    if there { word.into() } else { "...".into() }
}

/// Why ph refused something, for the log: without any word that was typed for it, since each can be a password.
fn reason(why: &str, typed: &[String]) -> String {
    let mut why = why.to_string();
    for w in typed.iter().flat_map(|t| t.split_whitespace()).filter(|w| w.len() > 3 && w.contains(|c: char| !c.is_alphanumeric())) {
        why = why.replace(w, "...");
    }
    // And what a sentence of ph has made of one: in quotes, in small letters or cut short.
    let bare: Vec<String> = typed.iter().flat_map(|t| t.split(|c: char| !c.is_alphanumeric())).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let hides = |run: &str| {
        let run = run.to_lowercase();
        bare.iter().any(|w| *w == run || run.len() > 3 && w.contains(&run) || w.len() > 3 && run.contains(w.as_str()))
    };
    let (mut said, mut rest) = (String::new(), why.as_str());
    while !rest.is_empty() {
        let word = rest.starts_with(char::is_alphanumeric);
        let (run, after) = rest.split_at(rest.find(|c: char| c.is_alphanumeric() != word).unwrap_or(rest.len()));
        said += if word && hides(run) { "..." } else { run };
        rest = after;
    }
    feed::short(&said, 300)
}

impl Core {
    pub fn new(cfg: Config, tx: Sender<Msg>) -> Self {
        let log = (!cfg.log_path.is_empty()).then(|| std::fs::OpenOptions::new().create(true).append(true).open(&cfg.log_path).ok()).flatten();
        let mut c = Core {
            cfg,
            tx,
            panes: BTreeMap::new(),
            tabs: Vec::new(),
            cur: 0,
            lead: Lead::default(),
            awake: Default::default(),
            health: Default::default(),
            ui_cols: 120,
            ui_rows: 40,
            in_use: None,
            clients: 0,
            subs: Vec::new(),
            feeds: Vec::new(),
            started: BTreeMap::new(),
            drops: 0,
            unhandled: 0,
            dec: Decoder::default(),
            prefix: false,
            leader: 'a',
            rename: None,
            next_id: 1,
            left: Vec::new(),
            dying: Vec::new(),
            last_saved: Vec::new(),
            on_disk: (0, None),
            unsaved: None,
            worked: None,
            last_settings: Vec::new(),
            save_err: String::new(),
            unwritten: BTreeMap::new(),
            shutting: None,
            again: false,
            before: Default::default(),
            restarting: false,
            buffer: String::new(),
            ui: Vec::new(),
            term_focus: true,
            came_to: None,
            dirty: false,
            kept: Default::default(),
            over: Default::default(),
            drawn: None,
            from: None,
            typist: None,
            hand: false,
            dec_hand: false,
            repeat: None,
            tab_spans: Vec::new(),
            logo: 0,
            row: TabRow::default(),
            waits: Vec::new(),
            inbox: Default::default(),
            cuts: Default::default(),
            missing: Default::default(),
            commands: Default::default(),
            tells: Vec::new(),
            permits: Default::default(),
            answers: Default::default(),
            owed: Default::default(),
            news: news::News::new(),
            log: None,
            log_day: String::new(),
            last: None,
            trail: Trail::default(),
            visit: None,
            jumped: None,
            notify: Notify::new(None, ""),
            notice: None,
            unread: Vec::new(),
            facts: Facts::default(),
            fx: Fx::new(Look::default(), None),
            logos: Logos::default(),
            look_due: None,
            behind_due: None,
            index_due: None,
            ahead: None,
            power_seen: Instant::now(),
            front_seen: Instant::now(),
            working: false,
            spun: (0, Instant::now()),
            front: (None, (0, 0)),
            glide: None,
            stepped: Instant::now(),
            popup: None,
            list: None,
            set_at: 0,
            plugins: Vec::new(),
            not_come: BTreeMap::new(),
            side_keys: None,
            back: None,
            side: Side::default(),
            pressed: None,
            pins: Vec::new(),
            passes: None,
            closed: BTreeSet::new(),
            aged: Instant::now(),
            auto_due: None,
            checks: Vec::new(),
            autos: Autos::default(),
            bell: false,
            clip: None,
            drag: None,
            held: None,
            cards: Default::default(),
            hovered: None,
            opened_file: None,
            float: None,
            pages: Vec::new(),
            clicks: (None, 0, 0, 0),
            leave: None,
            tab_title: String::new(),
            staging: false,
        };
        // Of a ph that last ran some days ago: its lines are of the day of the last one.
        let last = log.as_ref().and_then(|f| f.metadata().ok()).filter(|m| m.len() > 0).and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        c.log_day = clock::day(last.map_or_else(clock::epoch, |t| t.as_secs() as i64));
        c.log = log;
        // A crash leaves no line, so this one says that ph was away and did not only have nothing to write.
        c.log(serde_json::json!({"op": "start"}));
        c.inbox = inbox::Inbox::load(c.dir());
        c.answers = answers::Answers::load(c.dir());
        c.staging = c.dir().is_some_and(|d| d.ends_with("/.ph-dev"));
        c.notify = Notify::new(c.dir(), &c.cfg.sock_path);
        c
    }

    /// The answer to a request that ph refuses, with its reason in the log. `word` is what else was typed that `why` can repeat.
    fn refuse(&mut self, op: &str, pane: &str, word: &str, why: String) -> Reply {
        self.log(serde_json::json!({"op": op, "pane": self.pane_word(pane), "ok": false, "why": reason(&why, &self.typed_for(&[pane, word]))}));
        Reply::err(why)
    }

    /// The name of a pane as it may stand in the log: only one that there is.
    fn pane_word<'a>(&self, name: &'a str) -> &'a str {
        if name.is_empty() || self.pane_by_name(name).is_some() { name } else { "..." }
    }

    /// Of these words those that no reason in the log may repeat: all but the names of panes. And what such a pane asks, on its
    /// screen, by `ph needs` or by a row of the phantom's, which ph says when it refuses to type there: that can be a whole command.
    fn typed_for(&self, words: &[&str]) -> Vec<String> {
        let there = |w: &&&str| !w.is_empty() && self.pane_by_name(w).is_some();
        let panes = words.iter().filter(there).filter_map(|w| self.panes.get(&self.pane_by_name(w)?));
        let asks = panes.flat_map(|p| [p.msg.clone(), p.needs.clone()].into_iter().chain(self.asked_on_cards(&p.name)));
        words.iter().filter(|w| !there(w)).map(|w| w.to_string()).chain(asks).collect()
    }

    /// One line in the log: what happened, when. Never pane output or
    /// typed text: callers log the length of what was typed, not the bytes.
    fn log(&mut self, mut v: serde_json::Value) {
        self.log_by_day();
        let Some(f) = self.log.as_mut() else { return };
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        v["t"] = serde_json::json!(ms as u64);
        use std::io::Write;
        let _ = writeln!(f, "{v}");
    }

    /// With the first line of a new day the log of the last one gets that day's name, in one step, and is packed beside it: in one file it
    /// grew by some megabytes a day for ever. A file of that name that is there already is never written over.
    fn log_by_day(&mut self) {
        let day = clock::day(clock::epoch());
        if self.log.is_none() && !self.cfg.log_path.is_empty() {
            // It could not be opened, perhaps for a moment only.
            self.log = std::fs::OpenOptions::new().create(true).append(true).open(&self.cfg.log_path).ok();
        }
        if self.log.is_none() || day == self.log_day {
            return;
        }
        let old = std::mem::replace(&mut self.log_day, day);
        let Some((start, end)) = self.cfg.log_path.rsplit_once('.') else { return };
        let kept = format!("{start}-{old}.{end}");
        if [kept.clone(), format!("{kept}.gz")].iter().any(|f| std::path::Path::new(f).exists()) || std::fs::rename(&self.cfg.log_path, &kept).is_err() {
            return;
        }
        self.log = std::fs::OpenOptions::new().create(true).append(true).open(&self.cfg.log_path).ok();
        // One that a stop cut off while it was packed is still there whole, and is packed now.
        let pack = "exec /usr/bin/gzip -f \"$1\"-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].\"$2\"";
        let null = std::process::Stdio::null;
        if let Err(e) = std::process::Command::new("/bin/sh").args(["-c", pack, "sh", start, end]).stdin(null()).stdout(null()).spawn() {
            eprintln!("ph: cannot pack {kept}: {e}");
        }
    }

    /// The layout after a change, as pane names per tab and the focus.
    fn layout_log(&self) -> serde_json::Value {
        let tabs: Vec<Vec<&str>> = self
            .tabs
            .iter()
            .map(|t| {
                let mut ids = Vec::new();
                t.root.leaves(&mut ids);
                ids.iter().filter_map(|i| self.panes.get(i)).map(|p| p.name.as_str()).collect()
            })
            .collect();
        let focus = self.focus().and_then(|i| self.panes.get(&i)).map(|p| p.name.clone()).unwrap_or_default();
        serde_json::json!({"tabs": tabs, "focus": focus})
    }

    // ---- the loop ----

    pub fn run(mut self, rx: Receiver<Msg>) {
        loop {
            // Sleep until a message comes, or until something is due: a
            // SIGKILL after a grace period, a lone ESC or an unfinished
            // paste to end, the end of a shutdown. With nothing due the
            // core blocks, so an idle daemon uses no CPU at all.
            let first = match self.next_due() {
                // A test sends the clock ahead: from one thing that is due to the
                // next, each at its time, and what comes meanwhile goes first.
                due if self.ahead.is_some() => rx.try_recv().ok().or_else(|| {
                    self.go_ahead(due);
                    None
                }),
                None => match rx.recv() {
                    Ok(m) => Some(m),
                    Err(_) => return, // every sender is gone
                },
                Some(t) => match rx.recv_timeout(t) {
                    Ok(m) => Some(m),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                    Err(_) => return,
                },
            };
            let mut batch: Vec<Msg> = first.into_iter().collect();
            let until = Instant::now() + Duration::from_millis(2);
            while batch.len() < 256 && Instant::now() < until {
                match rx.try_recv() {
                    Ok(m) => batch.push(m),
                    Err(_) => break,
                }
            }
            // Output of one pane is fed in one vt_write, but never reordered
            // with requests or exits.
            let mut out: BTreeMap<PaneId, (Vec<u8>, i32)> = BTreeMap::new();
            for m in batch {
                match m {
                    Msg::PtyOut(id, b) => {
                        #[cfg(feature = "forks")]
                        self.panes.get(&id).inspect(|p| crate::tape::add(&p.name, "out", &b));
                        let e = out.entry(id).or_default();
                        e.0.extend_from_slice(&b);
                        e.1 += 1;
                    }
                    other => {
                        self.flush_output(&mut out);
                        self.guard("a message", |c| c.handle(other));
                    }
                }
            }
            self.flush_output(&mut out);
            self.guard("a timer", Self::tick);
            self.guard("the feeds", Self::tell_changes);
            self.guard("a frame", Self::render);
            if let Some(t) = self.shutting
                && (self.dying.iter().all(|d| d.gone) || Instant::now() > t + Duration::from_millis(500))
            {
                self.dying.iter().for_each(Dying::end);
                self.dying.retain(|d| !d.gone);
                if self.restarting {
                    self.send_restart();
                }
                // Who asked for this has the answer first, or ph restart says that it failed.
                let until = Instant::now() + Duration::from_millis(500);
                while OWED.load(Ordering::SeqCst) > 0 && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(1));
                }
                if self.again {
                    self.begin_again(&rx);
                }
                eprintln!("ph: stopped");
                std::process::exit(0);
            }
        }
    }

    fn go_ahead(&mut self, due: Option<Duration>) {
        let Some((left, mark, reply)) = self.ahead.take() else { return };
        let step = due.map_or(left, |d| d.min(left));
        clock::skip(step);
        if step < left {
            self.ahead = Some((left - step, mark, reply));
        } else {
            self.guard("a timer", Self::tick);
            self.guard("a frame", Self::render);
            for c in self.ui.iter().filter(|c| c.pane.is_none()) {
                c.sub.push(&frame(b'O', &mark));
            }
            let _ = reply.send(Some(Reply::ok()));
        }
    }

    /// Tell the attached clients to start again, as the last thing: the socket is
    /// gone since the stop began, so none finds this daemon once more. A client that does not read
    /// is not waited for.
    fn send_restart(&self) {
        let f = frame(b'X', std::env::var("PATH").unwrap_or_default().as_bytes());
        for c in &self.ui {
            c.sub.push(&f);
        }
        let until = Instant::now() + Duration::from_millis(500);
        while self.ui.iter().any(|c| c.sub.queued() > 0) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Run one piece of the loop's work. A panic in it is a bug, but one
    /// bug must not end every pane's program: it costs that piece of work
    /// and is said on stderr. Requests have their own guard, to answer.
    fn guard(&mut self, what: &str, f: impl FnOnce(&mut Self)) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(self))).is_err() {
            eprintln!("ph: internal error handling {what}; it was dropped, the daemon goes on");
            (self.from, self.hand) = (None, false);
        }
    }

    fn handle(&mut self, mut m: Msg) {
        // What would be done now is gone in a moment, so nobody is told that it was.
        if self.shutting.is_some() && let Msg::Req(_, _, reply) = &m {
            let _ = reply.send(Some(Reply::err("ph is stopping, and did nothing; try again in a moment")));
            return;
        }
        self.note_setting();
        let own = if let Msg::Req(r, ..) = &mut m { self.who_asks(r) } else { false };
        // A request that only reads changes nothing on screen: an agent that
        // asks for the state all day must not make the daemon draw.
        self.dirty |= !matches!(&m, Msg::Req(r, ..) if matches!(r.op.as_str(), "version" | "state" | "frames" | "panes" | "read" | "get-buffer" | "wait" | "advance")) && !matches!(m, Msg::ClientIn(..));
        match m {
            Msg::ClientIn(id, b) => self.client_input(id, |d| d.feed(&b)),
            Msg::ClientReq(id, r) => {
                // Its own window, which is not the layout's size when there
                // are two. The terminal may have moved its rows: draw all.
                if let Some(c) = self.ui.iter_mut().find(|c| c.sub.id == id).filter(|_| r.op == "ui-size") {
                    (c.win.cols, c.win.rows) = (r.cols.clamp(1, 1000) as u16, r.rows.clamp(1, 1000) as u16);
                    if r.cell_w > 0 && r.cell_h > 0 {
                        c.win.cell = (r.cell_w, r.cell_h);
                        (c.facts.cell_w, c.facts.cell_h) = c.win.cell;
                    }
                    c.prev.clear();
                }
                self.log(serde_json::json!({"op": r.op, "cols": r.cols, "rows": r.rows}));
                self.take_window(id);
                self.save();
            }
            Msg::Feed(id, r, done) => {
                self.feed(id, r);
                let _ = done.send(());
            }
            Msg::Req(r, conn, reply) if r.op == "wait" => {
                self.log(serde_json::json!({"op": "wait", "from": r.from, "pane": if r.panes.is_empty() { self.pane_word(&r.pane).to_string() } else { r.panes.iter().map(|p| self.pane_word(p)).collect::<Vec<_>>().join(",") }, "state": r.state.split(',').map(|s| if requests::waits_for(s.trim()) { s } else { "..." }).collect::<Vec<_>>().join(","), "len": r.text.len()}));
                self.wait(*r, conn.map_or(0, |c| c.0), reply)
            }
            Msg::Req(r, _, reply) if r.op == "tell" => {
                self.log(serde_json::json!({"op": "tell", "from": r.from, "pane": self.pane_word(&r.pane), "len": r.text.len()}));
                self.tell(*r, reply)
            }
            Msg::Req(r, _, reply) if r.op == "permit" => self.permit(*r, reply),
            Msg::Req(r, _, reply) if r.op == "enter" => self.enter(*r, reply),
            Msg::Req(r, _, reply) if r.op == "answer" => {
                let said = self.answer(&r).map_or_else(|e| self.refuse("answer", &r.pane, &r.text, e), Reply::text);
                // One that has to look into Claude Code's list first answers when it has.
                match self.permits.visit.as_mut().filter(|v| v.reply.is_none()) {
                    Some(v) => v.reply = Some(reply),
                    None => _ = reply.send(Some(said)),
                }
            }
            Msg::Req(r, _, reply) if r.op == "advance" && self.ahead.is_none() && std::env::var_os("PH_NOW_FILE").is_some() => {
                self.ahead = Some((Duration::from_millis(r.a.max(0) as u64), r.data, reply));
            }
            Msg::Req(r, conn, reply) => {
                let op = r.op.clone();
                // The project he picked goes to the pane in front, which stays that.
                if op == "send" && own {
                    self.back = None;
                }
                let mut entry = (!matches!(op.as_str(), "version" | "state" | "frames" | "panes")).then(|| {
                    serde_json::json!({"op": op, "from": r.from, "pane": self.pane_word(&r.pane), "len": r.data.len(),
                        "argv0": r.argv.first().map(|a| program_word(a)), "argc": r.argv.len(), "cwd": r.cwd, "cols": r.cols, "rows": r.rows})
                });
                let set = r.argv.first().filter(|_| op == "set").and_then(|a| Some(a.split_once('=')?.0.to_string()));
                let mut typed = self.typed_for(&[&r.pane, &r.name, &r.cwd, &r.dir, &r.state, &r.kind, &r.about, &r.yes, &r.no, &r.size, &r.at, &r.title, &r.level, &r.under, &r.session, &r.text]);
                typed.extend(self.typed_for(&r.argv.iter().chain(&r.panes).chain(r.env.values()).map(String::as_str).collect::<Vec<_>>()));
                typed.push(String::from_utf8_lossy(&r.data).into_owned());
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.request(*r, conn)));
                let rep = match res {
                    Ok(rep) => rep,
                    Err(_) => {
                        eprintln!("ph: internal error handling op {op:?}; the request failed, the daemon goes on");
                        Some(Reply::err("internal error"))
                    }
                };
                if !matches!(op.as_str(), "version" | "state" | "frames" | "panes" | "read" | "get-buffer") {
                    self.save();
                    self.dirty = true; // what it changed may stand in a list, as a need does
                }
                if let Some(e) = entry.as_mut() {
                    e["ok"] = serde_json::json!(rep.as_ref().is_none_or(|r| r.ok));
                    if let Some(r) = rep.as_ref().filter(|r| !r.ok) {
                        e["why"] = reason(&r.err, &typed).into();
                        // Of a folder nobody knows then whether it is one.
                        e["cwd"] = "...".into();
                    } else if let Some(name) = set {
                        // It is one of ph's settings. What it is set to can be an address or a command with a password.
                        e["argv0"] = format!("{name}=...").into();
                    }
                    e["layout"] = self.layout_log();
                    let e = e.take();
                    self.log(e);
                }
                let _ = reply.send(rep);
            }
            Msg::Exited => {
                // Nobody else reaps, so a pid is not another process's before
                // the core has found its pane.
                while let Some((pid, status)) = pty::reap() {
                    self.exited(pid, status);
                }
            }
            Msg::SubGone(id) => {
                self.subs.retain(|s| {
                    if s.id == id {
                        s.close();
                    }
                    s.id != id
                });
                self.waits.retain(|w| w.conn != id);
                self.client_gone(id);
                self.feed_gone(id);
            }
            Msg::Shutdown => {
                if self.shutting.is_none() {
                    self.shutting = Some(Instant::now());
                    // First of all: who comes now starts the next daemon, which waits for this one, and does not end with it.
                    crate::server::stops(&self.cfg.sock_path);
                    let _ = std::fs::remove_file(&self.cfg.sock_path);
                    self.stop_starting_lead();
                    let ids: Vec<PaneId> = self.panes.keys().copied().collect();
                    for id in ids {
                        self.close_pane(id);
                    }
                }
            }
            Msg::AppEnded => self.app_ended(),
            Msg::Whose(id, said) => self.window_is(id, said),
            Msg::Mac(load, login) => self.mac_is(load, login),
            Msg::Say(what, why) => self.say(what, why),
            Msg::PtyOut(..) => {}
        }
        self.note_place();
        self.come_back();
        self.see_to_lent();
    }

    fn next_due(&self) -> Option<Duration> {
        let now = Instant::now();
        let mut due: Option<Instant> = self.dying.iter().filter(|d| !d.stuck).map(|d| d.due).chain(self.waits.iter().map(|w| w.deadline)).chain(self.stall_due()).chain(self.tell_due()).chain(self.permits.due()).chain(self.answers.due()).chain(self.dialogs_due()).chain(self.lent_due()).chain(self.permits.visit.as_ref().map(|v| v.next)).chain(self.panes.values().filter(|_| !self.waits.is_empty()).filter_map(|p| p.asked).map(|t| t + requests::REACTS).filter(|t| *t > now)).chain(self.panes.values().filter_map(|p| p.learn_due)).chain(self.look_due).chain(self.behind_due).chain(self.index_due).chain(self.unsaved).chain(self.worked).chain(self.leave.map(|l| l.1)).chain(self.notice.as_ref().map(|n| n.2)).chain(self.notify.due()).chain(self.shader_due()).chain(self.spin_due()).chain(self.step_due()).chain(self.power_due()).chain(self.front_due()).chain(self.ages_due()).chain(self.runs_due()).chain(self.feeds_due()).chain(self.awake_due()).chain(self.health_due()).chain(self.snooze_due()).chain(self.cut_due()).chain(self.stamp_due()).chain(self.owed_due()).chain(self.missing_due()).chain(self.commands_due()).chain(self.dec.due()).chain(self.ui.iter().filter_map(|c| c.dec.due())).chain(self.panes.values().filter_map(|p| p.seen.borrow().held)).min();
        let behind = self.ui.iter().any(|c| c.sub.queued() > CLIENT_BEHIND);
        if self.shutting.is_some() || (behind && self.dirty) {
            due = Some(due.map_or(now + Duration::from_millis(20), |d| d.min(now + Duration::from_millis(20))));
        }
        // A change waiting for its frame. (With a client behind, the 20 ms
        // above is the wait.)
        if let Some(t) = self.drawn.filter(|_| self.dirty && !behind && !self.ui.is_empty()) {
            due = Some(due.map_or(t + FRAME, |d| d.min(t + FRAME)));
        }
        due.map(|d| d.saturating_duration_since(now).max(Duration::from_millis(1)))
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let due: Vec<PaneId> = self.panes.values().filter(|p| p.learn_due.is_some_and(|t| now >= t)).map(|p| p.id).collect();
        for id in due {
            self.learn(id);
        }
        self.see_to_panel();
        self.see_to_lent();
        self.end_waits();
        self.go_on_telling();
        self.go_on_visiting();
        self.see_to_permits();
        self.see_to_answers();
        self.see_to_effects();
        if self.unsaved.is_some_and(|t| now >= t) || self.worked.is_some_and(|t| now >= t) {
            self.unsaved = self.unsaved.filter(|t| now < *t);
            self.worked = self.worked.filter(|t| now < *t);
            self.save();
        }
        if self.stamp_due().is_some_and(|t| now >= t) {
            self.stamp();
        }
        if self.index_due.is_some_and(|t| now >= t) {
            self.index_due = None;
            self.log(serde_json::json!({"op": "index"}));
            self.index();
        }
        if self.behind_due.is_some_and(|t| now >= t) {
            self.behind_due = None;
            self.dirty = true;
        }
        if self.look_due.is_some_and(|t| now >= t) {
            self.look_due = None;
            self.dirty |= self.look_up(|p| p.fg_old);
        }
        let ripe = self.notify.ripe();
        if self.notify.tidy() | !ripe.is_empty() {
            for id in ripe {
                self.notify.judge(id);
            }
            self.save(); // which notifications are up
        }
        if self.leave.is_some_and(|l| now >= l.1) {
            self.end_flash();
        }
        if self.notice.as_ref().is_some_and(|n| now >= n.2) {
            self.notice = None;
            self.dirty = true;
        }
        if self.spin_due().is_some_and(|t| now >= t) {
            self.spun = (self.spun.0 + 1, now);
            self.dirty = true;
        }
        if self.power_due().is_some_and(|t| now >= t) {
            self.check_power();
        }
        if self.front_due().is_some_and(|t| now >= t) {
            self.check_front();
        }
        self.dirty |= self.ages_due().is_some_and(|t| now >= t);
        if self.step_due().is_some_and(|t| now >= t) {
            self.stepped = now;
            self.dirty = true;
            // Only now, so the frame at its end is drawn however late it is.
            self.glide = self.glide.filter(|g| g.2.elapsed() < render::MOVING);
        }
        for p in self.panes.values_mut().filter(|p| p.seen.borrow().held.is_some_and(|t| now >= t)) {
            p.seen.borrow_mut().held = None; // it held its screen for too long
            p.stale = true;
            self.dirty = true;
        }
        // Nobody looks whether a stuck one has ended: macOS says so then (Msg::Exited).
        let mut stuck = Vec::new();
        for d in self.dying.iter_mut().filter(|d| !d.stuck && now >= d.due) {
            if d.killed {
                d.stuck = true;
                stuck.push(serde_json::json!({"pane": d.pane, "stuck": d.pid}));
            } else {
                d.end();
                d.front = None; // its number may be a stranger's by the time ph stops
                (d.killed, d.due) = (true, now + MUST_END);
            }
        }
        self.dying.retain(|d| !(d.gone && d.killed));
        for e in stuck {
            self.log(e);
            self.dirty = true;
        }
        if self.runs_due().is_some_and(|t| now >= t) {
            self.tick_runs(now);
        }
        if self.feeds_due().is_some_and(|t| now >= t) {
            self.feeds_again(now);
        }
        self.keep_awake();
        self.look_at_mac();
        self.end_snoozes();
        self.see_to_cut();
        self.see_to_owed();
        self.see_what_is_missing();
        self.see_to_commands();
        self.see_to_rows();
        let evs = self.dec.flush_stale(now);
        self.hand = self.dec_hand;
        self.input_events(evs);
        self.hand = false;
        let ids: Vec<u64> = self.ui.iter().filter(|c| c.dec.due().is_some_and(|t| now >= t)).map(|c| c.sub.id).collect();
        for id in ids {
            self.client_input(id, |d| d.flush_stale(now));
        }
    }

    /// Has macOS say whose the window of a client is, beside everything else: it takes a tenth of a second, and seconds on a busy Mac.
    /// Until then its keys do all but what only the host user's own may, and he is told so.
    fn ask_whose(&mut self, id: u64) {
        let Some(c) = self.ui.iter_mut().find(|c| c.sub.id == id && c.window > 0 && !c.asking) else { return };
        c.asking = true;
        let (tx, pid) = (self.tx.clone(), c.window);
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Whose(id, crate::proc::signed(pid)));
        });
    }

    fn window_is(&mut self, id: u64, said: Option<bool>) {
        let Some(c) = self.ui.iter_mut().find(|c| c.sub.id == id) else { return };
        (c.asking, c.hand) = (false, said == Some(true));
        // Whoever finds that his keys do not count sees here why.
        let e = serde_json::json!({"window": crate::proc::name(c.window), "terminal": said});
        if said.is_some() {
            c.window = 0;
            self.log(e);
        } else {
            self.log(e);
            self.say("not known", "macOS could not say who signed the app of this window, so its keys answer no question yet; ph asks again at the next key".into());
        }
    }

    /// Where he is in the settings: whatever closes the box, a key, a click or a request, comes after the last move in it.
    fn note_setting(&mut self) {
        if let Some(l) = self.list.as_ref().filter(|l| l.what == views::What::Settings) {
            self.set_at = if l.at == 0 { l.from } else { l.at }; // 0 while he types in the filter
        }
    }

    /// What a client's terminal sent, decoded by that client's own decoder:
    /// half a sequence from one must not meet the typing of another.
    fn client_input(&mut self, id: u64, decode: impl FnOnce(&mut Decoder) -> Vec<Ev>) {
        let watched = self.watched();
        let Some(c) = self.ui.iter_mut().find(|c| c.sub.id == id) else { return };
        let mut evs = decode(&mut c.dec);
        let (hand, ask) = (c.hand, c.window > 0 && evs.iter().any(|e| matches!(e, Ev::Key(_) | Ev::Paste(_) | Ev::Mouse(_))));
        let cell = (c.win.cell.0.max(1) as i32, c.win.cell.1.max(1) as i32);
        for m in evs.iter_mut().filter(|_| c.pixels).filter_map(|e| if let Ev::Mouse(m) = e { Some(m) } else { None }) {
            let at = (m.x + 1, m.y + 1); // pixels count from 0, cells from 1
            (m.px, m.x, m.y) = (Some(at), at.0.div_euclid(cell.0), at.1.div_euclid(cell.1));
        }
        // Leaving the window is not doing something in it.
        // Nor is that the pointer passes over it, on its way to another.
        let other = self.in_use != Some(id);
        evs.retain(|e| !(other && matches!(e, Ev::Mouse(m) if m.hovers())));
        if evs.iter().any(|e| !matches!(e, Ev::Focus(false))) {
            c.used = Instant::now();
            self.fx.act();
            // Before what he does is done: the mouse is counted in the cells of this window.
            if self.in_use != Some(id) {
                self.take_window(id);
            }
        }
        if ask {
            self.ask_whose(id); // it could not be said before, and he types now
        }
        // At his first key there, and not only once a question is open. Nobody is asked about such a window, so the mark is free.
        if let Some(c) = self.ui.iter_mut().find(|c| c.sub.id == id && c.window == crate::proc::SERVER && !c.asking)
            && evs.iter().any(|e| matches!(e, Ev::Key(_)))
        {
            c.asking = true;
            self.say("iTerm2", keys::ITERM.into());
        }
        (self.from, self.typist, self.hand) = (Some(id), Some(id), hand);
        // The wheel only moves a view, and what is kept has none. To look costs a tenth of its step.
        let keep = !evs.iter().all(|e| matches!(e, Ev::Mouse(m) if m.b & 64 != 0));
        let ours = self.input_events(evs);
        (self.from, self.hand) = (None, false);
        self.dirty |= self.watched() != watched; // what moves goes on in the other window
        if ours {
            self.dirty = true;
            if keep {
                self.save();
            }
        }
    }

    /// Each pane's output is guarded on its own, so trouble with one never
    /// loses another's output or its reader's credit.
    fn flush_output(&mut self, out: &mut BTreeMap<PaneId, (Vec<u8>, i32)>) {
        for (id, (b, chunks)) in std::mem::take(out) {
            self.guard("a pane's output", |c| c.pane_output(id, &b, chunks));
        }
    }

    fn pane_output(&mut self, id: PaneId, b: &[u8], chunks: i32) {
        let shown = !self.ui.is_empty() && (self.focus() == Some(id) || self.tabs.get(self.cur).is_some_and(|t| t.root.contains(id)));
        let Some(p) = self.panes.get_mut(&id) else { return };
        p.credit.give(chunks);
        p.output(b, shown, self.ui.iter().any(|c| c.pictures));
        // Only what is on the screen needs a frame. Of the others learn() says after a second whether
        // their row changes, and what an agent reports asks for a frame below.
        let front = shown || p.drawn.is_some();
        p.fg_old |= front;
        p.learn_due.get_or_insert(Instant::now() + LEARN_AFTER);
        self.dirty |= front;
        if let Some(n) = cursor_shape(b) {
            p.shape = n;
        }
        let seen = std::mem::take(&mut p.seen.borrow_mut().status);
        // What it says of itself is in the lists and their counts, whoever sees the pane.
        self.dirty |= !seen.is_empty();
        // A bell in any pane rings the owner's terminal, as in tmux.
        self.bell |= std::mem::take(&mut p.seen.borrow_mut().bell);
        self.dirty |= self.bell;
        // And what it puts on the clipboard goes to the owner's.
        if let Some(text) = p.seen.borrow_mut().clip.take() {
            self.clip = Some(text);
            self.dirty = true;
        }
        let of = frame(b'O', b);
        let mut dropped = Vec::new();
        for s in &self.subs {
            if (s.pane.is_none() || s.pane == Some(id)) && !s.push(&of) {
                dropped.push(s.id);
            }
        }
        for c in self.ui.iter().filter(|c| c.pane == Some(id)) {
            if !c.sub.push(&of) {
                dropped.push(c.sub.id);
            }
        }
        self.drop_subs(dropped);
        for ev in seen {
            match ev {
                Some(r) => {
                    self.note_reporter(id);
                    // The row of a feed has the name that the feed gives it.
                    if let Some(p) = self.panes.get_mut(&id).filter(|p| p.feed.is_empty() && r.id.is_empty() && !r.app.is_empty()) {
                        (p.called, p.fg) = (feed::short(&r.app, 60), None);
                    }
                    if r.id.is_empty() { self.reported(id, r.state, r.kind, &r.msg) } else { self.child_says(id, r) }
                }
                None => {
                    if self.panes.get(&id).is_some_and(|p| p.state != State::None || !p.children.is_empty()) {
                        self.set_status(id, State::None, "", "");
                        self.panes.entry(id).and_modify(|p| (p.quit, p.behind) = (true, 0));
                    }
                }
            }
        }
    }

    fn drop_subs(&mut self, ids: Vec<u64>) {
        if ids.is_empty() {
            return;
        }
        for id in &ids {
            self.client_gone(*id);
        }
        self.subs.retain(|s| {
            if ids.contains(&s.id) {
                s.close();
                false
            } else {
                true
            }
        });
        self.drops += ids.len() as u64;
    }

    /// The pane that gets the keys: the popup, or the one in front, or the page over that.
    fn focus(&self) -> Option<PaneId> {
        self.popup.as_ref().map(|p| p.id).or(self.front().map(|f| self.top(f)))
    }

    /// The pane in front in its tab, whatever floats or stands over it.
    fn front(&self) -> Option<PaneId> {
        self.tabs.get(self.cur).map(|t| t.active)
    }

    // ---- panes ----

    fn open(&mut self, at: Option<PaneId>, dir: Dir, name: &str, argv: Vec<String>, cwd: &str, env: &[(&str, String)]) -> Result<PaneId, String> {
        if !name.is_empty() && self.panes.values().any(|p| p.name == name) {
            return Err(format!("a pane named {name} exists"));
        }
        if !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("a pane cannot be named {name}: a number means the pane p{name}"));
        }
        if name.chars().any(char::is_control) || name.chars().count() > LONGEST {
            return Err(format!("a pane's name has at most {LONGEST} characters, all on one line"));
        }
        let explicit = !argv.is_empty();
        let argv = if argv.is_empty() { self.cfg.default_argv.clone() } else { argv };
        let cwd = if !cwd.is_empty() {
            cwd.to_string()
        } else if let Some(p) = at.and_then(|a| self.panes.get(&a)) {
            p.cwd.clone()
        } else {
            self.cfg.dir.clone()
        };
        let at = at.map(|a| self.under(a));
        let (id, name) = self.fresh(name);
        // Put it in the layout first so it starts at its real size.
        let (old_cur, mut old_active) = (self.cur, None);
        match at {
            Some(at) => {
                let Some(ti) = self.tab_of(at) else { return Err("pane not in a tab".into()) };
                if let Some(r) = self.rects(ti).get(&at) {
                    let small = if dir == Dir::H { r.w < 4 } else { r.h < 4 };
                    if small {
                        return Err("pane too small to split".into());
                    }
                }
                self.tabs[ti].root.split(at, id, dir);
                old_active = Some(std::mem::replace(&mut self.tabs[ti].active, id));
                self.cur = ti;
            }
            None => {
                self.tabs.push(Tab { root: Node::Leaf(id), active: id, name: folder_name(&cwd), zoom: None, full: false, arranged: None, hidden: false });
                self.cur = self.tabs.len() - 1;
            }
        }
        let ti = self.cur;
        let r = self.rects(ti).get(&id).copied().unwrap_or_default();
        match self.start_pane(id, name, argv.clone(), argv, (cwd, env), size(r)) {
            Ok(()) => {
                if let Some(p) = self.panes.get_mut(&id) {
                    p.explicit = explicit;
                }
                self.relayout();
                self.mark_seen();
                Ok(id)
            }
            Err(e) => {
                if let Some(a) = old_active {
                    self.tabs[ti].root.remove(id);
                    self.tabs[ti].active = a;
                } else {
                    self.tabs.pop();
                }
                self.cur = old_cur;
                Err(e)
            }
        }
    }

    /// The number and the name of a new pane.
    fn fresh(&mut self, name: &str) -> (PaneId, String) {
        let id = self.next_id;
        self.next_id += 1;
        let mut name = if name.is_empty() { format!("p{id}") } else { name.to_string() };
        while self.panes.values().any(|p| p.name == name) {
            name.push('_');
        }
        (id, name)
    }

    /// Bring the index of sessions up to date (index.rs), in a process of its
    /// own: it can read many files, and must not hold up this thread or leave
    /// its memory behind. Not on a timer: at the start, and for a new session.
    /// After a restart thirty of them begin within seconds, and each run looks at every file: so one for all, a moment later.
    pub fn index_soon(&mut self) {
        self.index_due.get_or_insert(Instant::now() + INDEX_WAITS);
    }

    fn index(&self) {
        let (Ok(ph), Some(dir)) = (std::env::current_exe(), self.dir()) else { return };
        let mut cmd = std::process::Command::new(ph);
        cmd.arg("index").env("PH_DIR", dir).env("PH_SOCK", &self.cfg.sock_path).env_remove("PH_PANE");
        cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        // Starting a process takes a millisecond or so. It is reaped with the
        // panes' programs, by whoever sees it end first.
        std::thread::spawn(move || cmd.spawn());
    }

    /// What was discarded is deleted when its day is over. Looked at now and once
    /// an hour, on a thread of its own, since there can be many files.
    pub fn drop_held(&self) {
        let Some(dir) = self.dir() else { return };
        std::thread::spawn(move || {
            loop {
                crate::temp::drop_held(&dir);
                notes::sweep(&dir);
                std::thread::sleep(Duration::from_secs(3600));
            }
        });
    }

    /// The folder ph keeps everything in: the one the layout file is in.
    fn dir(&self) -> Option<String> {
        let d = std::path::Path::new(&self.cfg.state_path).parent().filter(|_| !self.cfg.state_path.is_empty())?;
        Some(std::path::absolute(d).ok()?.to_string_lossy().into_owned())
    }

    /// Close a pane: end its program (SIGHUP now, SIGKILL after a grace
    /// period) and take it out of the layout.
    fn close_pane(&mut self, id: PaneId) {
        // Not when ph stops: it comes back as the phantom does.
        if self.shutting.is_none() && self.lead() == Some(id) {
            self.close_panel();
        }
        // Not when ph stops: the pane comes back, and its notification still leads to it.
        if self.shutting.is_none() {
            self.not_missed(id);
            self.keep_name(id);
            if self.panes.get(&id).is_some_and(|p| p.state != State::None) {
                self.event(id, "closed", String::new());
                // Whatever closed it. Its turn would stay open for whoever counts from the log.
                self.log(serde_json::json!({"pane": self.name_of(Some(id)), "state": State::None, "kind": ""}));
            }
            self.item_pane_gone(id);
            self.notify.closed(id, &self.name_of(Some(id)));
            self.end_run(id, None, "its pane was closed");
        } else {
            self.keep_log(id);
        }
        self.end_notes(id, self.shutting.map(|_| "ph stopped"));
        let (page, home) = (self.page_on(id), self.back_from(id));
        let back = home.or_else(|| self.after_lead(id)).filter(|_| page.is_none());
        let lifted = self.lift(id).is_some();
        let Some(mut p) = self.panes.remove(&id) else { return };
        let waits = std::mem::take(&mut p.page);
        if p.exit.is_empty() && p.pid > 0 {
            self.dying.push(Dying::new(&p, self.shutting.is_some()));
        }
        drop(p); // closes the pty master; reader and writer threads end with the program
        // Clients attached to this one pane have nothing left to show, but on
        // a restart it comes back.
        let ids: Vec<u64> = self.ui.iter().filter(|c| c.pane == Some(id) && !self.restarting).map(|c| c.sub.id).collect();
        for c in ids {
            self.client_gone(c);
        }
        for s in self.subs.extract_if(.., |s| s.pane == Some(id)) {
            s.end();
        }
        if let Some(p) = &mut self.popup {
            p.under.take_if(|u| u.id == id);
        }
        if let Some(p) = self.popup.take_if(|p| p.id == id) {
            self.popup = p.under.map(|u| *u);
            self.relayout(); // the window may have changed meanwhile
            self.mark_seen(); // he looks at what was under it again
            return;
        }
        if lifted {
            self.relayout();
            self.mark_seen(); // as after a popup
            if let Some(b) = home {
                self.focus_pane(b);
            }
            return;
        }
        // He may be reading the page over it: that takes its place in the tab, and waits for him if it did.
        if let Some((page, t)) = page.zip(self.tab_of(id).map(|ti| &mut self.tabs[ti])) {
            self.panes.entry(page).and_modify(|p| (p.over, p.page, p.waiting) = (None, waits, Instant::now()));
            t.root.swap(id, page);
            t.active = if t.active == id { page } else { t.active };
            t.zoom = t.zoom.map(|z| if z == id { page } else { z });
            self.settle(page);
            self.relayout();
            return;
        }
        self.remove_from_layout(id);
        if let Some(b) = back.filter(|b| self.tab_of(*b).is_some()) {
            self.focus_pane(b);
        }
        if self.tabs.is_empty() {
            self.close_popup(); // nothing is left for it to float over
            self.side_keys = None;
        }
    }

    fn remove_from_layout(&mut self, id: PaneId) {
        let Some(ti) = self.tab_of(id) else { return };
        let t = &mut self.tabs[ti];
        if matches!(t.root, Node::Leaf(p) if p == id) {
            self.tabs.remove(ti);
            if ti < self.cur {
                self.cur -= 1;
            } else if ti == self.cur {
                // Not to the lead, if there is another, and before a hidden one to the lead.
                self.cur = if self.numbered() > 0 { ti.min(self.numbered() - 1) } else { self.lead_tab().unwrap_or(0) };
            }
        } else if let Some(took) = t.root.remove(id)
            && t.active == id
        {
            t.active = took;
        }
        self.relayout();
        self.mark_seen();
    }

    fn exited(&mut self, pid: i32, status: String) {
        if let Some(i) = self.dying.iter().position(|d| d.pid == pid) {
            // What it started can ignore the hangup, and would run on with nobody to see it: it has the same time to end. Not at a stop of
            // ph, where the pane comes back and a job in it may be meant to stay.
            if self.shutting.is_none() && !self.dying[i].killed && self.dying[i].leaves() {
                self.dying[i].gone = true;
                return;
            }
            let d = self.dying.remove(i);
            if d.stuck {
                self.log(serde_json::json!({"pane": d.pane, "stuck": pid, "exit": status}));
            }
            return;
        }
        if self.lead_started(pid, &status) || self.checked(pid, &status) || self.feed_ended(pid, &status) {
            return;
        }
        let Some(id) = self.panes.values().find(|p| p.pid == pid).map(|p| p.id) else { return };
        if self.run_exits(id, &status) {
            return;
        }
        let e = serde_json::json!({"pane": self.panes[&id].name, "exit": status});
        self.log(e);
        // Before its state changes, which saves who is in a turn.
        if status.starts_with("sig") {
            // From the first one: a row of them must not put off the save for ever.
            let until = Instant::now() + LOST_FOR;
            self.worked.get_or_insert(until);
            // A pane that has a program of its own stays in the layout, and what is done with it is saved.
            if !self.panes[&id].explicit && !self.stays(id) {
                self.unsaved.get_or_insert(until);
            }
        }
        if self.stays(id) {
            return self.fell(id, &status);
        }
        // A shell exits with the status of its last command, so the status of
        // a default pane says nothing about a failure.
        if status == "0" || !self.panes[&id].explicit {
            // It has ended, and close_pane must know: it would hang up and then
            // kill the group of a process that is gone, and call it stuck.
            self.panes.get_mut(&id).expect("pane exists").exit = status;
            self.discard(id);
        } else {
            self.end_notes(id, Some(&format!("the reader ended with {status}")));
            let p = self.panes.get_mut(&id).expect("pane exists");
            p.exit = status;
            p.fg = None;
            p.pid = 0;
            self.set_status(id, State::Error, "", "");
        }
        self.save();
    }

    /// A pane changes places with the next pane of its tab, or the one before
    /// (tmux's swap-pane -D and -U, `C-a }` and `C-a {`), going round at the ends.
    /// The pane is the same, with its program and its focus; both are told their
    /// new size.
    fn swap_pane(&mut self, id: PaneId, back: bool) -> Result<(), String> {
        let id = self.under(id);
        let Some(t) = self.tabs.iter_mut().find(|t| t.root.contains(id)) else { return Err("no such pane".into()) };
        let mut all = Vec::new();
        t.root.leaves(&mut all);
        if all.len() < 2 {
            return Err("it is the only pane of its tab".into());
        }
        let at = all.iter().position(|p| *p == id).unwrap_or(0);
        let other = all[(at + if back { all.len() - 1 } else { 1 }) % all.len()];
        t.root.swap(id, other);
        self.relayout();
        Ok(())
    }

    /// `C-a }` and `C-a {`: past the last pane of its tab it goes into the next tab, as its first pane, and past the first one into the tab
    /// before, as its last. So the same key leads through all panes. With no tab that way it goes round in its own, and a pane that is alone
    /// stays, since its tab would close.
    fn pane_on(&mut self, id: PaneId, back: bool) -> Result<(), String> {
        let pane = self.under(id);
        // Whoever moved a divider or rearranged the tab since the last of these keys made it as it is now: how it was before does not come back.
        if self.passes.as_ref().is_some_and(|(p, _, stood)| *p == pane && self.tab_of(pane).is_none_or(|ti| self.tabs[ti].root != *stood)) {
            self.passes = None;
        }
        let done = self.pane_step(id, back);
        let now = self.tab_of(pane).map(|ti| self.tabs[ti].root.clone());
        if let (Some((p, _, stood)), Some(now)) = (&mut self.passes, now)
            && *p == pane
        {
            *stood = now;
        }
        done
    }

    fn pane_step(&mut self, id: PaneId, back: bool) -> Result<(), String> {
        let edge = |n: &Node, first: bool| {
            let mut all = Vec::new();
            n.leaves(&mut all);
            (if first { all.first().copied() } else { all.last().copied() }, all.len())
        };
        let pane = self.under(id);
        let from = self.tab_of(pane).filter(|ti| *ti < self.numbered());
        let to = from.and_then(|ti| if back { ti.checked_sub(1) } else { Some(ti + 1) }).filter(|to| *to < self.numbered());
        let Some((_, to)) = from.zip(to).filter(|(ti, _)| matches!(edge(&self.tabs[*ti].root, back), (Some(e), n) if e == pane && n > 1)) else {
            return self.swap_pane(id, back);
        };
        let (Some(there), _) = edge(&self.tabs[to].root, !back) else { return self.swap_pane(id, back) };
        let (left, before) = (from.unwrap_or(to), self.tabs[to].root.clone());
        let was = std::mem::replace(&mut self.tabs[to].active, there);
        if let Err(e) = self.move_pane(pane, to as i64 + 1, layout::Dir::H) {
            self.tabs[to].active = was;
            return Err(e);
        }
        if !back {
            self.tabs[to].root.swap(pane, there);
        }
        // A tab that it only went through is again as it was.
        let panes = |n: &Node| {
            let mut all = Vec::new();
            n.leaves(&mut all);
            all
        };
        let stands = self.tabs[to].root.clone();
        if let Some((_, tree, _)) = self.passes.replace((pane, before, stands)).filter(|(p, tree, _)| *p == pane && panes(tree) == panes(&self.tabs[left].root)) {
            self.tabs[left].root = tree;
        }
        self.relayout();
        Ok(())
    }

    /// `C-a =`: the panes of a tab in the next arrangement that changes something, round to
    /// the one he had, or in the one that is named. The pane in front is the large one.
    fn arrange(&mut self, ti: usize, how: &str) -> Result<&'static str, String> {
        let names = layout::ARRANGED;
        let named = names.iter().position(|n| *n == how);
        if named.is_none() && how != "next" {
            return Err(format!("no layout {how:?}; there are next, {}", names.join(", ")));
        }
        let area = self.area();
        let t = &mut self.tabs[ti];
        if matches!(t.root, Node::Leaf(_)) {
            return Err("it is the only pane of its tab".into());
        }
        let boxes = |n: &Node| layout::tab_boxes(n, area);
        let (now, own) = (boxes(&t.root), names.len() - 1);
        let (his, at) = t.arranged.take().filter(|a| boxes(&a.2) == now).map_or((t.root.clone(), own), |a| (a.0, a.1));
        let mut ids = Vec::new();
        his.leaves(&mut ids);
        let make = |k: usize| if k == own { Some(his.clone()) } else { layout::arranged(k, &ids, t.active, area) };
        let found = match named {
            Some(k) => make(k).map(|n| (k, n)),
            None => (1..=names.len()).map(|i| (at + i) % names.len()).filter_map(|k| make(k).map(|n| (k, n))).find(|(_, n)| boxes(n) != now),
        };
        let Some((k, root)) = found else {
            t.arranged = (at != own).then(|| (his, at, t.root.clone()));
            return Err(format!("{} panes have no room for {}", ids.len(), named.map_or("another layout", |k| names[k])));
        };
        t.arranged = (k != own).then(|| (his, k, root.clone()));
        (t.root, t.zoom) = (root, None);
        self.relayout();
        Ok(names[k])
    }

    /// The pane that `id` is put beside when it goes to `tab`, none for a tab of its own, or why it cannot go there.
    fn joins(&self, id: PaneId, tab: i64, dir: Dir) -> Result<Option<PaneId>, String> {
        if tab < 0 || tab as usize > self.numbered() {
            return Err(format!("no tab {tab}"));
        }
        if tab == 0 {
            return Ok(None);
        }
        let ti = tab as usize - 1;
        let to = self.tabs[ti].active;
        if to != id && self.rects(ti).get(&to).is_some_and(|r| (if dir == Dir::H { r.w } else { r.h }) < 4) {
            return Err("target pane too small to split".into());
        }
        Ok(Some(to))
    }

    /// Move a pane next to the active pane of tab `tab` (1-based), or into a
    /// new tab at the end when `tab` is 0. It leaves its tree as if closed;
    /// its program, screen and process stay; it is focused.
    fn move_pane(&mut self, id: PaneId, tab: i64, dir: Dir) -> Result<(), String> {
        let src = self.tab_of(id).ok_or("pane not in a tab")?;
        // Kept as a pane and not as a number, since removing the pane may
        // remove its tab and shift the numbers.
        let target_pane = self.joins(id, tab, dir)?;
        if self.stays(id) || tab > 0 && self.lead() == Some(id) {
            return Err("the phantom keeps a tab of its own, with the page of its tasks".into());
        }
        let alone = matches!(self.tabs[src].root, Node::Leaf(_));
        if tab as usize == src + 1 && alone {
            return Err("the pane is alone in that tab".into());
        }
        if tab == 0 && alone && self.tabs[src].hidden {
            self.focus_pane(id);
            return self.unhide(id);
        }
        // Leave the old tree.
        if alone {
            self.tabs.remove(src);
            if src < self.cur {
                self.cur -= 1;
            }
            self.cur = self.cur.min(self.tabs.len().saturating_sub(1));
        } else {
            let t = &mut self.tabs[src];
            if let Some(took) = t.root.remove(id)
                && t.active == id
            {
                t.active = took;
            }
        }
        // Join the new one.
        let at = target_pane.map(|t| if t == id { self.tabs[src].active } else { t });
        match at.and_then(|a| self.tab_of(a).map(|ti| (a, ti))) {
            Some((a, ti)) => {
                self.tabs[ti].root.split(a, id, dir);
                self.tabs[ti].active = id;
                self.cur = ti;
            }
            None => {
                self.tabs.push(Tab { root: Node::Leaf(id), active: id, name: self.tab_name_of(id), zoom: None, full: false, arranged: None, hidden: false });
                self.cur = self.tabs.len() - 1;
            }
        }
        self.relayout();
        self.mark_seen();
        Ok(())
    }

    /// Move tab `tab` to position `to` (both 1-based); the tab in front stays in front.
    fn move_tab(&mut self, tab: i64, to: i64) -> Result<(), String> {
        let n = self.numbered() as i64;
        if tab < 1 || tab > n || to < 1 || to > n {
            return Err(format!("tabs are numbered 1 to {n}"));
        }
        let front = self.tabs.get(self.cur).map(|t| t.active);
        let t = self.tabs.remove(tab as usize - 1);
        self.tabs.insert(to as usize - 1, t);
        if let Some(f) = front {
            self.cur = self.tab_of(f).unwrap_or(0);
        }
        Ok(())
    }

    /// Name tab `ti`. Control characters go, since the name is drawn and put
    /// in the window title; an empty name takes its first pane's folder.
    fn rename_tab(&mut self, ti: usize, name: &str) {
        let name: String = name.chars().filter(|c| !c.is_control()).take(LONGEST).collect();
        let name = if name.trim().is_empty() { self.tab_name_of(self.tabs[ti].root.first()) } else { name.trim().to_string() };
        self.tabs[ti].name = name;
    }

    /// What a tab is called after a pane: the folder its program is in now, or
    /// the words of a temporary one's prompt.
    fn tab_name_of(&self, id: PaneId) -> String {
        self.panes.get(&id).map(|p| p.temp.as_ref().map_or_else(|| folder_name(&self.fg_info(p).cwd), |t| t.name().into())).unwrap_or_default()
    }

    // ---- attention ----

    /// The owner is looking at this pane: a client is attached, its window
    /// has focus, and the pane is the focused one of the tab in front.
    fn visible(&self, id: PaneId) -> bool {
        self.clients > 0 && self.term_focus && self.list.is_none() && self.focus() == Some(id)
    }

    /// An agent's own report. Claude Code says `working` for as long as anything
    /// runs behind it, also when it has ended its turn and waits for him; its
    /// hook has told us which it is (`turn_ended`), and holds until the next turn.
    fn reported(&mut self, id: PaneId, state: State, kind: &str, msg: &str) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        if state == State::Working {
            self.answers.went_on(id);
        }
        if !matches!(state, State::Blocked | State::Working) {
            self.permits.turn_over(id);
        } else if p.own.0 == State::Blocked && (state != State::Blocked || p.own.1 != msg) {
            self.permits.went_on(id, &p.own.1);
        }
        p.agent_says(state, msg);
        match (p.behind, state) {
            (1.., State::Working) if p.own.0 != State::Blocked => {}
            // He has answered something that runs behind it: it waits again.
            (n @ 1.., State::Working) => self.set_status(id, State::Idle, "", &still(n)),
            (_, State::Blocked) => self.set_status(id, state, kind, msg),
            _ => {
                // All that ran behind it has ended and no turn came of that: the end of its
                // work, which nobody was told of when it replied.
                let over = std::mem::take(&mut p.behind) > 0 && matches!(state, State::Done | State::Idle);
                if over {
                    p.state = State::Working;
                }
                self.set_status(id, if over { State::Done } else { state }, kind, msg);
            }
        }
        self.run_turns(id);
    }

    /// The agent has ended its turn, and `behind` things still run. With none it
    /// reports the end itself.
    fn turn_ended(&mut self, id: PaneId, behind: usize) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        p.behind = behind;
        if behind > 0 && p.own.0 != State::Blocked {
            self.set_status(id, State::Done, "", &still(behind));
        }
        self.run_turns(id);
    }

    /// The agent begins a turn, whoever asked for it.
    fn turn_began(&mut self, id: PaneId) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        // No turn begins while a question is open, whoever says so.
        if std::mem::take(&mut p.behind) > 0 && p.own.0 != State::Blocked {
            self.set_status(id, State::Working, "", "");
        }
        self.run_turns(id);
    }

    /// The state of the pane's agent itself. None, or an end of its program, is also the
    /// end of what ran behind it.
    fn set_status(&mut self, id: PaneId, state: State, kind: &str, msg: &str) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        if state == State::Working && matches!(p.own.0, State::Done | State::Idle) {
            p.said = false;
            // One that waits to be tried stands until it is: whoever tries it may ask its builder something first.
            if p.to_try.is_empty() {
                p.proof.clear();
            }
        }
        if state != State::None && p.feed.is_empty() {
            p.spoke = true;
            if p.prompt == cut::ASKS {
                p.prompt.clear();
            }
        }
        // It is back, so whether to resume is answered. The key that did it left a pane with no state, which answers nothing.
        let back = p.spoke.then(|| p.name.clone());
        p.own = (state, msg.into(), kind.into());
        // That its program ended is no word of its own.
        if state != State::None && p.exit.is_empty() {
            self.missing.came_back(id);
        }
        if let Some(name) = back.filter(|_| state != State::None) {
            self.is_read("answered", |i| i.pane == name && i.says == cut::ASKS);
        }
        let Some(p) = self.panes.get_mut(&id) else { return };
        // Its turn has ended, and it takes what was in its box.
        let yes = if matches!(state, State::Done | State::Idle | State::None) { p.yes.take() } else { None };
        if state == State::None || p.pid == 0 {
            p.children.clear();
            if p.feed.is_empty() {
                (p.called, p.fg) = (String::new(), None);
            }
            // Nobody is left to hear his answer, unless the agent is on its way back.
            if !p.resuming {
                p.needs.clear();
                p.prompt.clear();
            }
        }
        self.answered(id, yes);
        self.settle(id);
    }

    /// What the pane shows (`Core::settle`), and who is told of it.
    fn show_status(&mut self, id: PaneId, state: State, kind: &str, msg: &str) {
        let vis = self.visible(id);
        let Some(p) = self.panes.get_mut(&id) else { return };
        if p.state != state || p.kind != kind {
            let e = serde_json::json!({"pane": p.name, "state": state, "kind": kind});
            self.log(e);
        }
        let Some(p) = self.panes.get_mut(&id) else { return };
        if p.state == state && p.kind == kind && p.msg == msg {
            return;
        }
        self.dirty = true; // the lists and their counts have it, whether the pane is on the screen or not
        // What it needs him for does not wait for the end of its turn, and is no work.
        self.notify.works(id, if kind == NEEDS { State::Blocked } else { state }, if state == State::Done { p.behind } else { 0 });
        p.msg = msg.into();
        if p.state == state && p.kind == kind {
            if state == State::Blocked || kind == NEEDS {
                self.turned(id, State::Blocked);
            }
            self.waits_now(id, (state, kind));
            return;
        }
        if p.state != state {
            p.since = Instant::now();
            if state == State::Working && p.state != State::Blocked {
                p.began = clock::epoch();
            }
        }
        p.asked = None;
        let was = std::mem::replace(&mut p.state, state);
        let was_kind = std::mem::replace(&mut p.kind, kind.into());
        p.learn_due = Some(Instant::now());
        match state {
            _ if kind == NEEDS => p.unseen = false, // it waits since it said so
            State::Blocked => {
                p.waiting = Instant::now();
                p.unseen = false;
            }
            State::Done | State::Error => {
                p.waiting = Instant::now();
                p.unseen = !vis;
            }
            _ => p.unseen = false,
        }
        let ev = serde_json::json!({"pane": p.name, "state": state, "kind": kind}).to_string();
        self.waits_now(id, (was, &was_kind));
        let ef = frame(b'E', ev.as_bytes());
        let mut dropped = Vec::new();
        for s in self.subs.iter().filter(|s| s.pane.is_none()) {
            if !s.push(&ef) {
                dropped.push(s.id);
            }
        }
        self.drop_subs(dropped);
        self.turned(id, was);
    }

    fn mark_seen(&mut self) {
        if let Some(id) = self.focus()
            && self.visible(id)
            && let Some(p) = self.panes.get_mut(&id)
        {
            p.unseen = false;
            self.opened_item(id);
            if self.came_to.replace(id) != Some(id) {
                self.notify.seen(&self.name_of(Some(id)));
                self.notify.seen(&self.name_of(Some(self.under(id)))); // that a page waits there
                self.widen(id);
            }
        }
    }

    fn focus_pane(&mut self, id: PaneId) {
        let id = self.under(id);
        self.back = None;
        let old = self.front();
        self.open_row(id);
        if old != Some(id) {
            self.last = old;
        }
        if let Some(ti) = self.tab_of(id) {
            self.cur = ti;
            self.tabs[ti].active = id;
            self.mark_seen();
        }
        self.relayout();
        self.focus_moved(old);
    }

    /// Programs that asked for focus events hear when the owner's keys
    /// leave them and come to them, as in tmux. A popup is no such move.
    fn focus_moved(&self, old: Option<PaneId>) {
        let new = self.front();
        if old == new {
            return;
        }
        // The pane under a page too: it is in front when that closes.
        let with_page = |id: Option<PaneId>, b| id.into_iter().chain(id.and_then(|i| self.page_on(i))).map(move |i| (i, b));
        for (id, b) in with_page(old, b"\x1b[O").chain(with_page(new, b"\x1b[I")) {
            if let Some(p) = self.panes.get(&id)
                && p.exit.is_empty()
                && p.term.mode(Mode::FOCUS_EVENTS).unwrap_or(false)
            {
                p.input.send(b.to_vec());
            }
        }
    }

    fn switch_tab(&mut self, a: i64, b: i64) {
        self.back = None;
        let n = self.numbered() as i64;
        if n == 0 {
            return;
        }
        let old = self.front();
        if a > 0 && a <= n {
            self.cur = (a - 1) as usize;
        } else if a <= 0 && b != 0 {
            // From the lead or a hidden one, which are before the first and after the last.
            let cur = if self.cur as i64 >= n && b > 0 { -1 } else { (self.cur as i64).min(n) };
            self.cur = (cur + b.signum()).rem_euclid(n) as usize;
        }
        self.mark_seen();
        self.focus_moved(old);
    }

    /// `ph focus --waiting`: go to the next session that waits for the owner, as the status
    /// line counts them, in the order of the sidebar, and round again. The place in
    /// the round is what the pane jumped to last waits for and since when, not which
    /// panes still wait, since looking at a finished one takes it off.
    fn next_needy(&mut self) {
        let f = self.front();
        let since = |p: &Pane| Some((p.id, self.urgency(p)?));
        let after = self.jumped.filter(|j| Some(j.0) == f).map(|j| j.1);
        let next = self.panes.values().filter_map(since).filter(|p| Some(p.0) != f).min_by_key(|p| (after.is_some_and(|a| p.1 <= a), p.1));
        if let Some((id, _)) = next {
            self.jumped = next;
            self.focus_pane(id);
        } else {
            let here = f.and_then(|id| since(self.panes.get(&id)?)).is_some();
            let say = if here { "no other pane is waiting for you" } else { "no pane is waiting for you" };
            self.say("waiting", say.into());
        }
    }

    /// Whoever moved him, it is seen here: a key, a click, an agent, a pane that closed.
    fn note_trail(&mut self) {
        let step = std::mem::take(&mut self.trail.step);
        let Some(now) = self.front().filter(|f| self.trail.here != Some(*f)) else { return };
        let mut t = std::mem::take(&mut self.trail);
        // If the one he was in has closed, he did not move, and the way forward stays.
        if let Some(was) = t.here.filter(|p| self.tab_of(*p).is_some()) {
            t.ahead.clear();
            let typed = self.panes.get(&self.top(was)).and_then(|p| p.typed);
            if !step || t.came.is_none_or(|c| c.elapsed() >= STAYED || typed.is_some_and(|k| k >= c)) {
                t.back.push(was);
            }
        }
        for l in [&mut t.back, &mut t.ahead] {
            l.retain(|p| *p != now && self.tab_of(*p).is_some());
        }
        (t.here, t.came) = (Some(now), Some(Instant::now()));
        self.trail = t;
    }

    /// `C-a o`, and `C-a O` for the way forward again.
    fn retrace(&mut self, back: bool) {
        let mut t = std::mem::take(&mut self.trail);
        let (from, to) = if back { (&mut t.back, &mut t.ahead) } else { (&mut t.ahead, &mut t.back) };
        from.retain(|p| self.tab_of(*p).is_some());
        let next = from.pop();
        if next.is_some() {
            to.extend(t.here);
            (t.here, t.came) = (next, None);
        }
        self.trail = t;
        match next {
            Some(id) => self.focus_pane(id),
            None if back => self.say(&rows::keyed("C-a o", self.leader), "no pane to go back to".into()),
            None => self.say(&rows::keyed("C-a O", self.leader), "no pane to go forward to".into()),
        }
    }

    /// The programs of closed panes that do not end.
    fn stuck(&self) -> Vec<i32> {
        self.dying.iter().filter(|d| d.stuck).map(|d| d.pid).collect()
    }

    /// Say something on the status line for a moment.
    fn say(&mut self, key: &str, text: String) {
        self.notice = Some((key.into(), text, Instant::now() + NOTICE));
    }

    // ---- layout ----

    /// The tab a pane is in, or the pane that it stands on.
    fn tab_of(&self, id: PaneId) -> Option<usize> {
        let id = self.under(id);
        self.tabs.iter().position(|t| t.root.contains(id))
    }

    fn pad(&self) -> usize {
        self.fx.look.get(crate::look::PAD)
    }

    /// Where the panes go in the window.
    fn area(&self) -> Rect {
        layout::area(self.ui_cols, self.ui_rows, self.side_width())
    }

    /// The same with the sidebar: where a popup floats.
    fn area_all(&self) -> Rect {
        layout::area(self.ui_cols, self.ui_rows, 0)
    }

    /// Every pane's terminal in a tab. A zoomed pane has a box of its own;
    /// the others keep their sizes while hidden, as in tmux. A page has the size of the
    /// pane under it, which so has only to be shown again when that closes.
    fn rects(&self, ti: usize) -> BTreeMap<PaneId, Rect> {
        let t = &self.tabs[ti];
        let mut r = layout::tab_rects(&t.root, self.area(), self.pad());
        if let Some(z) = t.zoom {
            r.insert(z, layout::inner(self.zoom_box(z), self.pad()));
        }
        let pages: Vec<_> = self.panes.values().filter_map(|p| Some((p.id, *r.get(&p.over.as_ref()?.on)?))).collect();
        r.extend(pages);
        r
    }

    /// The boxes of every pane in a tab, as if it was not zoomed.
    fn tab_boxes(&self, ti: usize) -> BTreeMap<PaneId, Rect> {
        layout::tab_boxes(&self.tabs[ti].root, self.area())
    }

    /// The boxes drawn in a tab: a zoomed pane's lies over the others, and a page has the
    /// place of the pane under it.
    fn boxes(&self, ti: usize) -> BTreeMap<PaneId, Rect> {
        self.tab_boxes(ti).into_iter().chain(self.tabs[ti].zoom.map(|z| (z, self.zoom_box(z)))).map(|(id, b)| (self.top(id), b)).collect()
    }

    fn relayout(&mut self) {
        self.lead.look = true;
        self.order_tabs();
        // Zoom ends when the focus moves off the zoomed pane (a movement
        // key, a split, a close) or it is alone, as tmux unzooms. A page over it
        // floats also then, and full screen gives any the columns of the sidebar.
        let pages: Vec<PaneId> = self.panes.values().filter_map(|p| Some(p.over.as_ref()?.on)).collect();
        for t in &mut self.tabs {
            if t.zoom.is_some_and(|z| z != t.active || matches!(t.root, Node::Leaf(_)) && !t.full && !pages.contains(&z)) {
                t.zoom = None;
            }
            t.full &= t.zoom.is_some();
        }
        let over = self.popup_box().map(|(id, b)| (id, layout::inner(b, self.pad())));
        for rects in (0..self.tabs.len()).map(|ti| self.rects(ti)).chain([over.into_iter().collect()]).collect::<Vec<_>>() {
            for (id, r) in rects {
                let (w, h) = size(r);
                if let Some(p) = self.panes.get_mut(&id)
                    && (p.cols, p.rows) != (w, h)
                {
                    p.stale = true;
                    p.cols = w;
                    p.rows = h;
                    let (cw, ch) = (self.facts.cell_w, self.facts.cell_h);
                    let _ = p.term.resize(w, h, if cw > 0 { cw } else { 8 }, if ch > 0 { ch } else { 16 });
                    p.keep_view();
                    pty::resize(p.master.as_raw_fd(), w, h, (cw, ch));
                    if cw > 0 && ch > 0 {
                        p.seen.borrow_mut().size = Some((w, h, cw, ch));
                    }
                }
            }
        }
    }

    /// The pane next to the focused one in direction L, R, U or D: the one
    /// whose box touches that side and overlaps it most. At the window's edge
    /// it wraps to the far side, as tmux does.
    fn neighbour(&self, from: PaneId, d: u8) -> Option<PaneId> {
        self.next_to(from, d, false).or_else(|| self.next_to(from, d, true))
    }

    /// The same without wrapping, or only by wrapping.
    fn next_to(&self, from: PaneId, d: u8, wrap: bool) -> Option<PaneId> {
        let from = self.under(from);
        let boxes = self.tab_boxes(self.tab_of(from)?);
        let f = *boxes.get(&from)?;
        let overlap = |a0: i32, a1: i32, b0: i32, b1: i32| (a1.min(b1) - a0.max(b0)).max(0);
        let (x0, x1, y0, y1) = (boxes.values().map(|b| b.x).min()?, boxes.values().map(|b| b.x + b.w).max()?, boxes.values().map(|b| b.y).min()?, boxes.values().map(|b| b.y + b.h).max()?);
        boxes
            .iter()
            .filter(|(id, _)| **id != from)
            .filter_map(|(id, b)| {
                let (touch, ov) = match d {
                    b'L' => (if wrap { b.x + b.w == x1 } else { b.x + b.w == f.x }, overlap(b.y, b.y + b.h, f.y, f.y + f.h)),
                    b'R' => (if wrap { b.x == x0 } else { f.x + f.w == b.x }, overlap(b.y, b.y + b.h, f.y, f.y + f.h)),
                    b'U' => (if wrap { b.y + b.h == y1 } else { b.y + b.h == f.y }, overlap(b.x, b.x + b.w, f.x, f.x + f.w)),
                    _ => (if wrap { b.y == y0 } else { f.y + f.h == b.y }, overlap(b.x, b.x + b.w, f.x, f.x + f.w)),
                };
                (touch && ov > 0).then_some((*id, ov))
            })
            .max_by_key(|(id, ov)| (*ov, std::cmp::Reverse(*id)))
            .map(|(id, _)| id)
    }

    fn client_gone(&mut self, id: u64) {
        if let Some(i) = self.ui.iter().position(|c| c.sub.id == id) {
            self.log(serde_json::json!({"op": "detach", "client": id}));
            self.ui.remove(i).sub.close();
            self.clients = (self.clients - 1).max(0);
            self.came_to.take_if(|_| self.clients == 0);
            if self.in_use.take_if(|c| *c == id).is_some()
                && let Some(c) = self.ui.iter().filter(|c| c.pane.is_none()).max_by_key(|c| c.used).map(|c| c.sub.id)
            {
                self.take_window(c);
            }
        }
    }

    /// This client is the one in use: it came, its window changed, he does something in it, or the
    /// one that was has left. The layout has the size of its window from now on, and every pane the
    /// colours of its terminal and the size of its cells. What that did not say stays as it was. A
    /// client on one pane has no say.
    fn take_window(&mut self, id: u64) {
        let Some(c) = self.ui.iter().find(|c| c.sub.id == id && c.pane.is_none()) else { return };
        let (cols, rows, mut f) = (c.win.cols, c.win.rows, c.facts.clone());
        (self.in_use, self.dirty) = (Some(id), true);
        if cols > 2 && rows > 4 && (cols, rows) != (self.ui_cols, self.ui_rows) {
            (self.ui_cols, self.ui_rows) = (cols, rows);
            self.relayout();
        }
        if f.is_empty() {
            return;
        }
        if f.cell_w == 0 || f.cell_h == 0 {
            (f.cell_w, f.cell_h) = (self.facts.cell_w, self.facts.cell_h);
        }
        if f != self.facts {
            self.facts = f;
            for id in self.panes.keys().copied().collect::<Vec<_>>() {
                self.apply_facts(id);
            }
        }
    }
}

fn size(r: Rect) -> (u16, u16) {
    (r.w.clamp(1, 1000) as u16, r.h.clamp(1, 1000) as u16)
}

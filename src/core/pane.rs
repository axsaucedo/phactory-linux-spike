// One pane: its program and the threads around it, its terminal's callbacks,
// the view into its history, and what runs in it (program, folder, agent).
// Not here: where a pane is on screen, its focus and its closing (core.rs).
use super::auto::Live;
use super::children::{Asked, Child, NEEDS};
use super::dialog;
use super::temp::Temp;
use super::{Core, Msg};
use crate::state::State;
use crate::agents::{self, Session};
use crate::copy::Copy;
use crate::draw::{self, Drawn};
use crate::layout::PaneId;
use crate::pictures::Pictures;
use crate::proc;
use crate::proto::Req;
use crate::pty;
use crate::screen;
use crate::vt::{self, Coordinate, Point, StatusKind, StatusState, Terminal};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::os::fd::{AsRawFd, OwnedFd};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};
use crate::clock::Instant;
use std::time::Duration;

/// Most input bytes queued for one pane whose program does not read them.
const MAX_PENDING_INPUT: usize = 4 << 20;
/// Chunks of pty output in flight from one pane's reader to the core.
const PTY_CREDIT: i32 = 4;
/// Longest a new pane's input waits for its program's first output.
const READY_WAIT: Duration = Duration::from_millis(500);
/// The same for ph's own boxes, which always draw first: started late on a busy
/// machine, they lost what he typed after C-a Space, and a ^o never came.
const OWN_WAIT: Duration = Duration::from_secs(10);
/// How long after a pane's output we look at its processes again.
pub(super) const LEARN_AFTER: Duration = Duration::from_secs(1);

/// Most a program may put on the owner's clipboard at once.
const MAX_CLIP: usize = 1 << 20;
/// Longest a program may hold its screen (synchronised output), as in tmux:
/// one that never lets go must not freeze its pane.
const HOLD_MAX: Duration = Duration::from_secs(1);

/// A status report (OSC 7501). With an id it is not the agent's own (children.rs).
pub(super) struct Report {
    pub(super) id: String,
    pub(super) app: String,
    pub(super) title: String,
    pub(super) state: State,
    pub(super) kind: &'static str,
    pub(super) msg: String,
}

/// What a terminal's callbacks saw during one vt_write.
#[derive(Default)]
pub(super) struct Seen {
    /// Status reports and shell prompt marks (None), in the order they came:
    /// a prompt then an agent's first report must end as the report.
    pub(super) status: Vec<Option<Report>>,
    /// Columns, rows and the cell size in pixels, for size queries; None
    /// until a client has said how big its cells are.
    pub(super) size: Option<(u16, u16, u32, u32)>,
    /// The program rang the bell.
    pub(super) bell: bool,
    /// What the program put on the clipboard.
    pub(super) clip: Option<Vec<u8>>,
    /// The program holds its screen while it draws; until when we let it.
    pub(super) held: Option<Instant>,
}

/// The terminal's callbacks: replies go to the program, the rest is noted
/// for the core to act on after vt_write returns.
struct Fx {
    input: InputQ,
    seen: Rc<RefCell<Seen>>,
}

impl vt::Effects for Fx {
    fn pty_write(&mut self, data: &[u8]) {
        self.input.send(data.to_vec());
    }
    fn program_status(&mut self, r: vt::ProgramStatus) {
        if let Some((state, kind)) = status_names(&r) {
            let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
            self.seen.borrow_mut().status.push(Some(Report { id: text(r.id), app: text(r.app), title: text(r.title), state, kind, msg: text(r.message) }));
        }
    }
    fn prompt_start(&mut self) {
        self.seen.borrow_mut().status.push(None);
    }
    fn size(&mut self) -> Option<(u16, u16, u32, u32)> {
        self.seen.borrow().size
    }
    fn bell(&mut self) {
        self.seen.borrow_mut().bell = true;
    }
    fn clipboard_write(&mut self, text: &[u8]) -> bool {
        let fits = !text.is_empty() && text.len() <= MAX_CLIP;
        if fits {
            self.seen.borrow_mut().clip = Some(text.to_vec());
        }
        fits
    }
    fn render_hold(&mut self, held: bool) {
        self.seen.borrow_mut().held = held.then(|| Instant::now() + HOLD_MAX);
    }
}

/// Input for one pane's program, written by its own thread so a program that
/// stops reading cannot block the core.
#[derive(Clone)]
pub(super) struct InputQ {
    tx: Sender<Vec<u8>>,
    pending: Arc<AtomicUsize>,
    pty: Rc<OwnedFd>,
    /// The program has written something (see READY_WAIT).
    ready: Rc<Cell<bool>>,
}

impl InputQ {
    /// Why `n` more bytes have no room, if they have none. Only the core sends, so what fits now still does when it is sent.
    pub(super) fn full(&self, n: usize) -> Option<String> {
        let waits = self.pending.load(Ordering::SeqCst);
        (waits + n > MAX_PENDING_INPUT).then(|| format!("{waits} bytes wait there that its program has not read, and with {n} more it would be over the {MAX_PENDING_INPUT} that ph keeps"))
    }

    /// What has no room is dropped whole, and nobody hears of it here: who can tell somebody asks `full` first.
    pub(super) fn send(&self, b: Vec<u8>) {
        if b.is_empty() || self.full(b.len()).is_some() {
            return;
        }
        #[cfg(feature = "forks")]
        crate::tape::sent(self.pty.as_raw_fd(), &b);
        let n = b.len();
        if n == 1 && self.pending.load(Ordering::SeqCst) == 0 && self.ready.get() && pty::write_byte(self.pty.as_raw_fd(), b[0]) {
            return; // a letter typed: its echo need not wait for a thread to wake up
        }
        self.pending.fetch_add(n, Ordering::SeqCst);
        if self.tx.send(b).is_err() {
            self.pending.fetch_sub(n, Ordering::SeqCst);
        }
    }
}

/// Flow control between a pane's pty reader and the core.
pub struct Credit {
    m: Mutex<(i32, bool)>,
    cv: Condvar,
}

impl Credit {
    fn take(&self) -> bool {
        let mut g = self.m.lock().unwrap_or_else(|e| e.into_inner());
        while g.0 <= 0 && !g.1 {
            g = self.cv.wait(g).unwrap_or_else(|e| e.into_inner());
        }
        if g.1 {
            return false;
        }
        g.0 -= 1;
        true
    }
    pub(super) fn give(&self, n: i32) {
        let mut g = self.m.lock().unwrap_or_else(|e| e.into_inner());
        g.0 += n;
        self.cv.notify_all();
    }
    fn close(&self) {
        let mut g = self.m.lock().unwrap_or_else(|e| e.into_inner());
        g.1 = true;
        self.cv.notify_all();
    }
}

pub struct Pane {
    pub id: PaneId,
    pub name: String,
    pub argv: Vec<String>,
    /// Started with a program the owner or an agent named, not the default
    /// command: only then is a non-zero exit worth keeping on screen.
    pub(super) explicit: bool,
    pub cwd: String,
    pub term: Terminal,
    pub(super) seen: Rc<RefCell<Seen>>,
    pub(super) master: Rc<OwnedFd>,
    pub pid: i32,
    pub(super) start: u64,
    pub(super) input: InputQ,
    pub(super) credit: Arc<Credit>,
    pub cols: u16,
    pub rows: u16,
    /// What it shows, with its message `msg`: its agent's own state, or that a child waits.
    pub state: State,
    pub kind: String,
    /// What its agent said last of itself: state, message, kind.
    pub(super) own: (State, String, String),
    pub(super) children: Vec<Child>,
    /// What waits for him apart from its agent's state: what its session said that it needs
    /// him for (`ph needs`), and a prompt that only a hook tells of. Empty for none.
    pub(super) needs: String,
    /// What a yes and a no to that would change, if it said so.
    pub(super) either: [String; 2],
    /// How its session said that this turn's work ended (`ph done`), until the next one begins.
    pub(super) proof: String,
    /// What others can try of it, with the commit it is at, as long as nobody but its builder has (`ph done --try`, `ph tried`).
    pub(super) to_try: String,
    /// What somebody has tried since, for one who finds later that it is wrong.
    pub(super) tried: String,
    /// Who said that it is wrong, until somebody has tried it again.
    pub(super) wrong: String,
    /// `ph done` was said in this turn, or in the one that has ended. What stands in `proof` can be of an older one.
    pub(super) said: bool,
    /// A yes that is in its box: the need that it answers.
    pub(super) yes: Option<Asked>,
    pub(super) prompt: String,
    /// How many of them have a name: what its row says, counted when a record comes.
    pub(super) count: usize,
    /// He has opened its row, so that it names them.
    pub(super) opened: bool,
    pub unseen: bool,
    /// When it last became blocked, failed or done: since when it waits for
    /// the owner, if it does.
    pub(super) waiting: Instant,
    /// When it came into the state it reports.
    pub(super) since: Instant,
    /// When its turn began, in seconds of the calendar: a question in it does not begin another.
    pub(super) began: i64,
    /// What the session in it is about and where it ends, in one line (`ph about`).
    pub(super) about: String,
    /// When a worker of its agent last came or went, or it was found to have committed, and
    /// the step forward after which it was told to have stalled (news.rs).
    pub(super) worker: Option<Instant>,
    pub(super) stalled: Option<Instant>,
    /// The pane that is closing it.
    pub(super) closer: String,
    pub exit: String,
    pub(super) copy: Option<Copy>,
    /// What the mouse is selecting, or has just copied. Not a mode: no key
    /// goes to it.
    pub(super) sel: Option<Copy>,
    pub(super) pics: Pictures,
    /// The first row shown while the view is not live (scrolled back, in
    /// copy mode or while the mouse selects), followed by the library as output scrolls and old rows
    /// are trimmed, so new output never moves what the owner is reading.
    pub(super) hold: Option<vt::Tracked>,
    /// Which screen the hold was made on: a switch drops it.
    held_alt: bool,
    pub(super) msg: String,
    /// Its agent has ended its turn, and this many things still run behind it.
    pub(super) behind: usize,
    /// The pane as last read for drawing, while its tab is in front. While its
    /// program holds the screen this stays the last whole frame.
    pub(super) drawn: Option<Drawn>,
    /// The IDs that are links in it: those of the cards, in the pane of the phantom only.
    pub(super) cards: Rc<BTreeSet<String>>,
    /// Its terminal changed since `drawn` was read.
    pub(super) stale: bool,
    /// Whether a question of its agent stood on the screen that was read last, once something floats over it (float.rs).
    pub(super) question: std::cell::OnceCell<bool>,
    /// Cursor shape the program asked for (DECSCUSR), 0 for the default.
    pub(super) shape: u8,
    /// The folder of its own shell, or of the agent in it, as last seen: where it comes back. Not that of what the shell runs.
    pub(super) here: String,
    /// The agent session last seen running in the pane, saved for restore.
    pub(super) agent: Option<Session>,
    /// Restored with a resume command typed that has not yet been seen to
    /// start an agent: keep the session until one runs, so a resume that
    /// failed (the agent's binary briefly missing during an update) is
    /// tried again at the next restore instead of being forgotten.
    pub(super) resuming: bool,
    /// The command that ran here before a restart and was not run again, as one types it, until something is typed here.
    pub(super) ran: String,
    /// Why the agent that ran here before a restart was not started again (saved.rs), until one runs here. If it is not known which
    /// session it had, until something is typed here.
    pub(super) held: String,
    /// An agent has said its state here, so that one that says none is noticed after a restart (cut.rs).
    pub(super) spoke: bool,
    /// A page of `ph view`: the document, the file of its comments and whose they are (comments.rs).
    pub(super) notes: Option<super::comments::Page>,
    /// The pane that he first came to this page from, and the page itself until he has.
    pub(super) was: Option<PaneId>,
    /// When a key of the host user's own keyboard went to it last (`Core::hand`).
    pub(super) hand: Option<Instant>,
    /// It stands over a pane and is in no tree of a tab (popup.rs).
    pub(super) over: Option<super::popup::Over>,
    /// What to say while a page stands over this one that came when he was elsewhere: `read plan.md`.
    pub(super) page: String,
    /// Wiped when it is closed, unless he keeps it.
    pub(super) temp: Option<Temp>,
    /// The session whose pane it was started from, until a session of its own
    /// is seen in it.
    pub(super) parent: String,
    /// The automation it runs or ran (`ph auto`), empty for any other pane, and
    /// the run while that goes on.
    pub(super) auto: String,
    pub(super) run: Option<Box<Live>>,
    /// The pane whose command opened it, 0 for none. That pane may be gone.
    pub(super) by: PaneId,
    /// The session whose command opened it, 0 for the host user: `by` may be the one that a resumed session worked under before.
    pub(super) opener: PaneId,
    /// Who reported its state: the job that was in front then, and of that job the agent, if
    /// one was in it and the job had not reported before the agent came. The state is theirs
    /// for as long as they live.
    pub(super) reporter: Option<(i32, Option<i32>)>,
    /// An agent was in front when it was looked up last.
    pub(super) had: bool,
    /// The agent that ran in it is gone, and nothing was typed since.
    pub(super) quit: bool,
    /// Something was sent to it, and it has not changed its state since: that is the
    /// state from before, which nobody who sent something waits for.
    pub(super) asked: Option<Instant>,
    /// When the owner last typed in it.
    pub(super) typed: Option<Instant>,
    /// What he typed there and has not sent, as far as ph can know it from his keys (tell.rs).
    /// None: there may be something, and ph does not know what.
    pub(super) line: Option<String>,
    /// His last key there was C-x, which begins a command of two keys.
    pub(super) chord: bool,
    /// They have just answered the question of a block there (dialog.rs).
    pub(super) unblocked: bool,
    /// When they last said yes to Claude Code's own question there, and ph saw it (dialog.rs), by the calendar, since the other clock
    /// stands still while the Mac sleeps. And in which session.
    pub(super) allowed: Option<(i64, String)>,
    /// Until then a message is being typed there, and what he types waits in `later`.
    pub(super) telling: Option<Instant>,
    pub(super) later: Vec<Vec<u8>>,
    /// What runs in front, for drawing. None until a frame needs it.
    pub(super) fg: Option<Fg>,
    /// The pane printed since `fg` was looked up, so it may be another now.
    pub(super) fg_old: bool,
    /// The project it was started in, for as long as it lives, wherever its shell goes;
    /// empty if it was in none (`Core::project_at`).
    pub(super) project: String,
    /// The agent last seen in it, by its process, and the project that one was started in.
    /// While it runs the pane is in that (`Core::project_of`).
    pub(super) agent_project: (i32, String),
    /// It is the page beside the phantom, which ph itself opened there (`Core::open_panel`).
    pub(super) floor: bool,
    /// The plugin whose key opened it.
    pub(super) plugin: String,
    /// He has typed in it, and no plugin has used that yet (`Core::may_move`).
    pub(super) keyed: bool,
    /// A row of a feed (feed.rs): whose, and what it is called, as a program can also say of
    /// itself in its report. Until he goes to it, it is `unopened`: in no tab, and its
    /// program has not begun.
    pub(super) feed: String,
    /// The name of the parent that the feed says, which may come later than the row.
    pub(super) under: String,
    pub(super) called: String,
    pub(super) unopened: bool,
    /// The variables asked for it, which it has again after a restart.
    pub(super) env: BTreeMap<String, String>,
    /// When to look again at the pane's processes (after output settles).
    pub(super) learn_due: Option<Instant>,
    /// When Enter was last pressed here, by the clock that files have.
    pub(super) entered: Option<std::time::SystemTime>,
    /// It is a page of ph's own that takes a yes of the person. Decided once, before its program starts: a link can lead elsewhere later.
    pub(super) adds: bool,
}

/// A command that is ph's page about a plugin (added.rs), or about where the phantom's notes may go (lead/keep.rs): ph's own program, not another
/// one with the same words behind it.
pub(super) fn takes_a_yes(argv: &[String]) -> bool {
    let real = |p: &str| std::fs::canonicalize(p).ok();
    argv.get(1..3).is_some_and(|a| a == ["plugins", "yes"] || a == ["phantom", "yes"]) && real(&argv[0]).is_some_and(|p| Some(p) == real(&super::popup::ph()))
}

impl Pane {
    /// What it was called when it was opened, or nothing if ph numbered it.
    pub(super) fn given(&self) -> &str {
        if self.name.strip_prefix('p').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) { "" } else { &self.name }
    }

    /// Feed the program's output to the terminal. `shown`: someone sees this
    /// pane, so the last frame it finished is kept if another has begun.
    /// `pictures`: some window shows them.
    pub(super) fn output(&mut self, b: &[u8], shown: bool, pictures: bool) {
        self.input.ready.set(true);
        self.pics.feed(b, pictures);
        if !self.pics.answer.is_empty() {
            self.input.send(std::mem::take(&mut self.pics.answer));
        }
        // One read of the pty often has the end of a frame and the start of
        // the next: that is the moment to look, or a program that draws all
        // the time would be seen only when a hold runs out.
        const HOLD: &[u8] = b"\x1b[?2026h";
        let begins = b.windows(HOLD.len()).rposition(|w| w == HOLD).filter(|_| shown);
        let (before, rest) = b.split_at(begins.unwrap_or(0));
        self.write(before);
        if begins.is_some() && self.seen.borrow().held.is_none() {
            self.read();
        }
        self.write(rest);
    }

    /// Bring `drawn` up to date.
    pub(super) fn read(&mut self) {
        if self.stale || self.drawn.is_none() {
            if std::mem::take(&mut self.pics.changed) {
                self.drawn = None; // the same characters may show another picture
            }
            draw::read_pane(self.id, &mut self.drawn, &mut self.term, &self.pics, &self.cards);
            self.question.take();
            self.stale = false;
        }
    }

    fn write(&mut self, b: &[u8]) {
        if b.is_empty() {
            return;
        }
        self.term.vt_write(b);
        self.keep_view();
        if self.seen.borrow().held.is_none() {
            self.stale = true;
        }
    }

    /// The first row shown, in screen space (row 0 is the oldest kept).
    pub(super) fn top(&self) -> u32 {
        match &self.hold {
            Some(h) => h.at().map_or(0, |c| c.y),
            None => self.term.scrollbar().map_or(0, |s| s.offset as u32),
        }
    }

    /// The row the live screen starts at: the most the view can start at.
    fn bottom(&self) -> u32 {
        self.term.scrollbar().map_or(0, |s| s.total.saturating_sub(s.len) as u32)
    }

    /// Show the pane from row `top` on and hold it there; `None`, or the
    /// bottom with nothing to hold it for, goes back to live.
    pub(super) fn show(&mut self, top: Option<i64>) {
        self.stale = true;
        let bottom = self.bottom() as i64;
        match top.map(|y| y.clamp(0, bottom)) {
            Some(y) if y < bottom || self.copy.is_some() || self.sel.is_some() => {
                self.term.scroll(0, Some(y as u64));
                self.hold = self.term.track(Point::Viewport(Coordinate { x: 0, y: 0 }));
                self.held_alt = self.term.alt_screen().unwrap_or(false);
                for c in self.copy.iter_mut().chain(&mut self.sel) {
                    c.viewed(y as u32);
                }
            }
            _ => {
                self.hold = None;
                self.term.scroll(0, None);
            }
        }
    }

    /// After output or a resize: a held view stays on the rows it showed.
    /// A switch to or from the alternate screen ends it.
    pub(super) fn keep_view(&mut self) {
        if self.hold.is_none() {
            return;
        }
        if self.term.alt_screen().unwrap_or(false) != self.held_alt {
            (self.copy, self.sel) = (None, None);
            self.show(None);
            return;
        }
        let y = self.top();
        self.term.scroll(0, Some(y as u64));
        for c in self.copy.iter_mut().chain(&mut self.sel) {
            c.rebase(y, &self.term);
        }
    }

    /// The id of the agent session in it, or empty.
    pub(super) fn session(&self) -> &str {
        self.agent.as_ref().map_or("", |a| &a.id)
    }

    /// Its screen as text, or all it has kept, with what pictures say in their place.
    pub(super) fn text(&self, history: bool) -> String {
        let text = if history { screen::history_text(&self.term) } else { screen::screen_text(&self.term) };
        let all = self.term.total_rows().unwrap_or(1).max(1) as u32;
        self.pics.text(&self.term, text, (0, if history { 0 } else { all.saturating_sub(self.rows as u32) }), all - 1)
    }

    /// What was selected, with what its pictures say in their place.
    pub(super) fn copied(&self, c: &Copy, text: String) -> String {
        let Some((s, e)) = c.selection(self.cols) else { return text };
        self.pics.text(&self.term, text, s, e.1)
    }

    /// Nothing is pressed for them while keys wait there unread: the program hangs, and once it goes on it would take both, the second
    /// for whatever it asks next.
    pub(super) fn hears(&self) -> Result<(), String> {
        let waits = pty::unread(self.master.as_raw_fd()) > 0;
        if waits { Err(format!("{} has not read the keys that were typed there before, and they still wait; nothing was pressed. Try it again in a moment", self.name)) } else { Ok(()) }
    }

    /// Why nothing types here but the keyboard of the host user: a question is open, which any key could answer, or it is a
    /// page of theirs. The host user, 27 December 2026, on whether a session may press keys in another's open question: it may
    /// not.
    pub(super) fn keyboard_only(&self) -> Option<String> {
        if self.at_prompt() {
            let asks = if self.msg.is_empty() { &self.kind } else { &self.msg };
            return Some(format!("{} asks the host user something, and only their keyboard answers there: {asks}", self.name));
        }
        let page = self.notes.is_some() || self.floor;
        page.then(|| format!("{} is a page of the host user, and only their keyboard types there", self.name))
    }

    /// Their keyboard sent a key or a click here just now, so what the page here asks for is what they want. The page starts a
    /// program for it, on a Mac that may be busy.
    pub(super) fn just_keyed(&self, secs: u64) -> bool {
        self.hand.is_some_and(|t| t.elapsed() <= Duration::from_secs(secs))
    }

    /// Why nothing can be typed in a row.
    pub(super) fn not_open(&self) -> String {
        format!("{} is not open; ph focus {} opens it", self.name, self.name)
    }

    /// Its agent shows a question, which anything typed there could answer. One whose session
    /// only said that it needs him is at its usual input, or works.
    pub(super) fn at_prompt(&self) -> bool {
        self.state == State::Blocked && self.kind != NEEDS
    }

    /// It waits for the owner: what the status line counts and `ph focus --waiting` visits.
    pub(super) fn waits(&self) -> bool {
        matches!(self.state, State::Blocked | State::Error) || (self.state == State::Done && self.unseen) || self.kind == NEEDS
    }

    /// While not live: how many rows back the view is, and of how many. A
    /// view the mouse holds at the bottom while it selects counts as live.
    pub(super) fn back(&self) -> Option<(u32, u32)> {
        let n = self.hold.as_ref().map(|_| self.bottom().saturating_sub(self.top()))?;
        (n > 0 || self.copy.is_some()).then(|| (n, self.bottom()))
    }

    /// Copy mode's cursor stays on screen: the view follows it.
    pub(super) fn follow_copy(&mut self) {
        let Some(y) = self.copy.as_ref().map(|c| c.y() as i64) else { return };
        let (top, rows) = (self.top() as i64, self.rows as i64);
        if y < top {
            self.show(Some(y));
        } else if y >= top + rows {
            self.show(Some(y - rows + 1));
        }
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        self.credit.close();
    }
}

/// The program in front in a pane, the folder it is in, and the known agent
/// in its job (its pid and which one).
#[derive(Clone, PartialEq, Default)]
pub(super) struct Fg {
    pub(super) prog: String,
    pub(super) cwd: String,
    pub(super) agent: Option<(i32, &'static str)>,
}

impl Core {
    pub(super) fn start_pane(&mut self, id: PaneId, name: String, argv: Vec<String>, run: Vec<String>, (cwd, more): (String, &[(&str, String)]), (cols, rows): (u16, u16)) -> Result<(), String> {
        let project = self.project_at(&cwd);
        let mut term = Terminal::new(cols, rows).map_err(|e| format!("terminal: {e:?}"))?;
        let _ = term.set_scrollback_max_lines(None);
        let _ = term.no_pictures();
        let _ = term.set_scrollback_max_bytes(Some(self.cfg.scrollback_bytes));
        // Every pane knows its own name and the socket, and says it can do
        // 256 colours and true colour however the daemon was started.
        let mut env = vec![("PH_PANE", name.clone()), ("PH_SOCK", self.cfg.sock_path.clone()), ("COLORTERM", "truecolor".into()), ("PH_DIR", self.dir().unwrap_or_default())];
        env.extend_from_slice(more);
        // Not in argv, which is what he and a restart know of it.
        let mut run = crate::told::with(run, &env);
        let adds = takes_a_yes(&run);
        if adds {
            run[0] = super::popup::ph(); // and not a link that can lead elsewhere by now
        }
        let sp = pty::spawn(&run, &cwd, &env, cols, rows).map_err(|e| format!("start {}: {e}", run.first().map(String::as_str).unwrap_or("")))?;
        let pid = sp.pid;
        let start = proc::start_time(pid).unwrap_or(0);
        let fail = |e: std::io::Error| {
            pty::kill_group(pid, libc::SIGKILL);
            e.to_string()
        };
        // Writer thread: the only place that blocks on the program's input.
        // It holds input until the program has written something (or for
        // READY_WAIT), so text sent right after a pane opens reaches the
        // program after it has set up its terminal, instead of being echoed
        // by the tty's default cooked mode first.
        let (wtx, wrx) = std::sync::mpsc::channel::<Vec<u8>>();
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<()>(1);
        let pending = Arc::new(AtomicUsize::new(0));
        let mut wf = std::fs::File::from(sp.master.try_clone().map_err(fail)?);
        let master = Rc::new(sp.master);
        #[cfg(feature = "forks")]
        crate::tape::begin(master.as_raw_fd(), &name, cols, rows);
        let wpending = pending.clone();
        let wait = if run.first() == Some(&super::popup::ph()) { OWN_WAIT } else { READY_WAIT };
        std::thread::Builder::new()
            .name(format!("pane-{id}-in"))
            .spawn(move || {
                use std::io::Write;
                let _ = ready_rx.recv_timeout(wait);
                for b in wrx {
                    let ok = wf.write_all(&b).is_ok();
                    wpending.fetch_sub(b.len(), Ordering::SeqCst);
                    if !ok {
                        break;
                    }
                }
            })
            .map_err(fail)?;
        let input = InputQ { tx: wtx, pending, pty: master.clone(), ready: Default::default() };
        // Reader thread, with credits so a flooding program waits for the core.
        let credit = Arc::new(Credit { m: Mutex::new((PTY_CREDIT, false)), cv: Condvar::new() });
        let mut rf = std::fs::File::from(master.try_clone().map_err(fail)?);
        let (rtx, rcredit) = (self.tx.clone(), credit.clone());
        std::thread::Builder::new()
            .name(format!("pane-{id}-out"))
            .spawn(move || {
                use std::io::Read;
                let mut buf = [0u8; 4 << 10]; // macOS gives at most 1 KiB of a pty at once
                let mut ready = Some(ready_tx);
                loop {
                    let n = match rf.read(&mut buf) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => n,
                    };
                    if let Some(r) = ready.take() {
                        let _ = r.try_send(());
                    }
                    if !rcredit.take() || rtx.send(Msg::PtyOut(id, buf[..n].to_vec())).is_err() {
                        return;
                    }
                }
            })
            .map_err(fail)?;
        let seen = Rc::new(RefCell::new(Seen::default()));
        term.set_effects(Box::new(Fx { input: input.clone(), seen: seen.clone() }))
            .map_err(|e| {
                pty::kill_group(pid, libc::SIGKILL);
                format!("effects: {e:?}")
            })?;
        self.panes.insert(
            id,
            Pane {
                id,
                name,
                argv,
                explicit: false,
                cwd,
                term,
                seen,
                master,
                pid,
                start,
                input,
                credit,
                cols,
                rows,
                state: State::None,
                kind: String::new(),
                own: Default::default(),
                children: Vec::new(), needs: String::new(), either: Default::default(), proof: String::new(), to_try: String::new(), tried: String::new(), wrong: String::new(), said: false, yes: None, prompt: String::new(),
                count: 0,
                opened: false,
                unseen: false,
                waiting: Instant::now(),
                since: Instant::now(),
                began: 0,
                about: String::new(),
                worker: None,
                stalled: None,
                closer: String::new(),
                exit: String::new(),
                copy: None,
                sel: None,
                pics: Pictures::default(),
                hold: None,
                held_alt: false,
                msg: String::new(),
                behind: 0,
                drawn: None,
                cards: Default::default(),
                stale: true,
                question: Default::default(),
                shape: 0,
                here: String::new(),
                agent: None,
                resuming: false,
                ran: String::new(),
                held: String::new(),
                spoke: false,
                temp: None,
                notes: None,
                was: None,
                over: None,
                page: String::new(),
                hand: None,
                parent: String::new(),
                auto: String::new(),
                run: None,
                by: 0,
                opener: 0,
                reporter: None,
                had: false,
                quit: false,
                asked: None,
                typed: None,
                line: Some(String::new()),
                chord: false,
                unblocked: false,
                allowed: None,
                telling: None,
                later: Vec::new(),
                fg: None,
                fg_old: false,
                project,
                agent_project: Default::default(),
                floor: false,
                plugin: String::new(),
                keyed: false,
                feed: String::new(),
                called: String::new(),
                unopened: false,
                under: String::new(),
                env: more.iter().filter(|(k, _)| crate::told::kept(k)).map(|(k, v)| (k.to_string(), v.clone())).collect(),
                learn_due: None,
                entered: None,
                adds,
            },
        );
        self.apply_facts(id);
        Ok(())
    }

    /// The program in front in a pane (an agent's name if one is anywhere
    /// in the foreground job, else what it is `called`, else the job leader's,
    /// without `.exe`) and the folder it is in now.
    pub(super) fn fg_info(&self, p: &Pane) -> Fg {
        let pid = if p.pid > 0 { pty::foreground(p.master.as_raw_fd()).unwrap_or(p.pid) } else { 0 };
        let mut name = if pid > 0 { proc::name(pid) } else { String::new() };
        if name.is_empty() {
            name = p.argv.first().map(|a| a.rsplit('/').next().unwrap_or(a).to_string()).unwrap_or_default();
        }
        let agent = self.fg_agent(p);
        if let Some((_, a)) = agent {
            name = a.into();
        } else if !p.called.is_empty() {
            name = p.called.clone();
        }
        let prog = name.strip_suffix(".exe").unwrap_or(&name).to_string();
        let cwd = (pid > 0).then(|| proc::cwd(pid)).flatten().unwrap_or_else(|| if p.here.is_empty() { p.cwd.clone() } else { p.here.clone() });
        Fg { prog, cwd, agent }
    }

    /// Every process of the pane's foreground job, with its name.
    pub(super) fn fg_job(&self, p: &Pane) -> Vec<(i32, String)> {
        let Some(pg) = (p.pid > 0).then(|| pty::foreground(p.master.as_raw_fd())).flatten() else { return Vec::new() };
        proc::group(pg).into_iter().map(|pid| (pid, proc::name(pid))).collect()
    }

    /// It is Copilot, and the line to type in is not on its screen. Copilot (1.0.130) reports `idle` from its start on, also while it
    /// still draws and while it asks something in a frame, so its state alone does not say that text may go in. The screen is
    /// looked at first: which program is in front is asked of macOS.
    pub(super) fn no_line(&self, id: PaneId) -> bool {
        self.screen_of(id).is_some_and(|(p, text)| self.lineless(p, &text))
    }

    fn screen_of(&self, id: PaneId) -> Option<(&Pane, String)> {
        self.panes.get(&id).filter(|p| p.exit.is_empty() && !p.unopened).map(|p| (p, screen::screen_text(&p.term)))
    }

    fn lineless(&self, p: &Pane, text: &str) -> bool {
        // The last such mark, near the end and with no frame after it: what stands higher up may be old, or come from a file.
        let mut after = text.trim_end().lines().rev().take_while(|r| !r.starts_with(['╭', '│', '╰'])).take(8);
        // In a window whose colours it knows, as Ghostty's, the line stands in a box of heavy strokes and has no mark.
        let mut below = "";
        let line = after.any(|r| r.starts_with('❯') || std::mem::replace(&mut below, r).starts_with('╹') && r.starts_with('┃'));
        !line && self.fg_agent(p).is_some_and(|a| a.1 == "copilot")
    }

    /// Only the host user's own keys go in: the line to type in is not there, or a question of its agent stands on the screen that its
    /// state does not tell, as after a block, where Claude Code has ended its turn and asks above its usual line. A message goes in
    /// there as ever, since it is typed into that line (tell.rs).
    pub(super) fn only_theirs(&self, id: PaneId) -> bool {
        self.screen_of(id).is_some_and(|(p, text)| self.lineless(p, &text) || self.asks(p, &text))
    }

    pub(super) fn asks_on_screen(&self, id: PaneId) -> bool {
        self.screen_of(id).is_some_and(|(p, text)| self.asks(p, &text))
    }

    /// A card needs the whole question. Here a part of it near the end of the screen is enough, also where a narrow pane breaks its words, and
    /// so are the words of Claude Code's list of blocked actions. A session that only quotes them there takes messages, and no keys but theirs.
    fn asks(&self, p: &Pane, text: &str) -> bool {
        const WORDS: [&str; 4] = ["Runanyway?", "ctrl+xo", "ctrl+xd", "·rtoretry"];
        let rows: Vec<&str> = text.trim_end().lines().rev().take(12).collect();
        let end: String = rows.iter().rev().flat_map(|r| r.chars()).filter(|c| !c.is_whitespace() && !"│╰╭".contains(*c)).collect();
        (WORDS.iter().any(|w| end.contains(w)) || dialog::dialog(text).is_some()) && self.fg_agent(p).is_some()
    }

    /// C-x begins a command of Claude Code, and after a block an answer: only from the host user, whatever stands on its screen.
    pub(super) fn begins_a_command(&self, id: PaneId, bytes: &[u8]) -> bool {
        let c_x = bytes.contains(&0x18) || bytes.windows(5).any(|w| w == b"\x1b[120" || w == b";120~");
        c_x && self.panes.get(&id).is_some_and(|p| self.fg_agent(p).is_some_and(|a| a.1 == "claude"))
    }

    /// A known agent in the pane's foreground job, recognised by its
    /// process name: its pid and which agent it is. The oldest one: what an agent starts has
    /// its name too, for good or until it becomes another program, and macOS lists the newest first.
    fn fg_agent(&self, p: &Pane) -> Option<(i32, &'static str)> {
        self.fg_job(p).into_iter().filter_map(|(pid, n)| agents::kind(&n).map(|k| (pid, k))).min_by_key(|a| (proc::start_time(a.0), a.0))
    }

    /// The pane's program has reported a state: remember who that was. Output says not which
    /// process wrote it, so a job that reported before an agent came into it goes on as itself.
    pub(super) fn note_reporter(&mut self, id: PaneId) {
        let Some(p) = self.panes.get(&id).filter(|p| p.pid > 0) else { return };
        let Some(job) = pty::foreground(p.master.as_raw_fd()) else { return };
        if p.reporter.is_none_or(|r| r.0 != job || !lives(r)) {
            let who = Some((job, self.fg_agent(p).map(|a| a.0)));
            self.panes.entry(id).and_modify(|p| p.reporter = who);
        }
    }

    /// Tell a pane's terminal the owner's colours and cell size, so it
    /// answers programs that ask (Neovim and Codex shade from the
    /// background colour) with his terminal's values, not the library's.
    pub(super) fn apply_facts(&mut self, id: PaneId) {
        let f = &self.facts;
        let Some(p) = self.panes.get_mut(&id) else { return };
        if f.is_empty() {
            return;
        }
        let _ = p.term.set_colors(hex(&f.fg), hex(&f.bg), hex(&f.cursor), &palette(&f.palette));
        if f.cell_w > 0 && f.cell_h > 0 {
            let _ = p.term.resize(p.cols, p.rows, f.cell_w, f.cell_h);
            p.stale = true; // a resize ends a hold, so what was kept for it is old
            p.seen.borrow_mut().size = Some((p.cols, p.rows, f.cell_w, f.cell_h));
            pty::resize(p.master.as_raw_fd(), p.cols, p.rows, (f.cell_w, f.cell_h));
        }
    }

    /// Look at what runs in a pane now: the folder of its shell or agent
    /// and the agent session in its foreground job, both kept for restore.
    /// Done after output settles and on status changes, never on a timer, so
    /// an idle daemon stays idle.
    pub(super) fn learn(&mut self, id: PaneId) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        p.learn_due = None; // first, so trouble below is not tried again at once
        let Some(p) = self.panes.get(&id) else { return };
        let conf = std::path::Path::new(&self.cfg.state_path).with_file_name("resume.conf");
        let found = p.exit.is_empty().then(|| {
            let fg = self.fg_info(p);
            let taken: Vec<&str> = self.panes.iter().filter(|(i, _)| **i != id).filter_map(|(_, p)| Some(p.agent.as_ref()?.id.as_str())).collect();
            let agent = fg.agent.and_then(|(pid, k)| agents::find(pid, k, &conf.to_string_lossy(), p.agent.as_ref(), &taken, p.entered));
            // What its shell runs may work anywhere, and be another shell, or one that macOS says nothing of, as sudo.
            let own = fg.agent.map_or(p.pid, |a| a.0);
            (fg, agent, proc::cwd(own).filter(|_| own > 0))
        });
        let Some(p) = self.panes.get_mut(&id) else { return };
        if let Some((fg, agent, own)) = found {
            p.here = own.unwrap_or(std::mem::take(&mut p.here));
            let pid = fg.agent.filter(|_| agent.is_some()).map(|a| a.0);
            // Not every shell prints a mark with its prompt, and without one an
            // agent that has quit would keep its last state.
            let runs = fg.agent.is_some();
            // The state is for whoever reported it to lose: not an agent that a program
            // started in its own job, and not that program when the agent leaves.
            let left = match p.reporter {
                Some(r) if p.state != State::None || !p.children.is_empty() => !lives(r),
                _ => p.had && !runs,
            };
            (p.had, p.quit) = (runs, (p.quit || left) && !runs);
            if left && !runs {
                p.line = Some(String::new()); // its box went with it
            }
            // Nobody waits there for an answer any more: a row for it would lead to an empty shell.
            let gone = left && !runs && !p.needs.is_empty();
            // What is drawn was looked up as the output came, which is often
            // before the program it started was in front.
            self.dirty |= p.fg.as_ref() != Some(&fg);
            let fg_copilot = fg.agent.is_some_and(|a| a.1 == "copilot");
            (p.fg, p.fg_old) = (Some(fg), false);
            self.place_agent(id);
            if fg_copilot {
                self.copilot_asks(id);
            }
            if gone {
                self.needs(id, "");
            }
            let Some(p) = self.panes.get_mut(&id) else { return };
            let id_of = |a: &Option<agents::Session>| a.as_ref().map(|a| a.id.clone());
            let new = agent.is_some() && id_of(&agent) != id_of(&p.agent);
            // A session that did not come back stays noted, but not once he has
            // started another agent there: its command is not for that one.
            let other = p.fg.as_ref().and_then(|f| f.agent).is_some_and(|(_, k)| p.agent.as_ref().is_some_and(|s| s.agent != k));
            if agent.is_some() || !p.resuming || other {
                p.resuming = false;
                if runs {
                    p.held.clear();
                }
                self.dirty |= p.agent != agent; // a list may show its new name
                p.agent = agent;
            }
            if let Some(pid) = pid {
                self.note_session(id, pid);
            }
            self.save();
            if new {
                self.index_soon();
                self.note_level(id, false);
                self.run_session(id);
            }
            if left {
                self.panes.entry(id).and_modify(|p| p.behind = 0);
                self.set_status(id, State::None, "", "");
            }
        }
    }
}

/// The variables of a request, for `start_pane`. A pane's name, socket and folder are ph's to say, and
/// the two that a plugin's program has are for its lifetime: they are not kept (`Pane::env`).
pub(super) fn env_of(r: &Req) -> Result<Vec<(&str, String)>, String> {
    let wrong = |k: &str, v: &str| k.is_empty() || k.contains(['=', '\0']) || v.contains('\0') || k.starts_with("PH_") && !["PH_PLUGIN", "PH_BIN"].contains(&k);
    match r.env.iter().find(|(k, v)| wrong(k, v)) {
        Some((k, _)) => Err(format!("{k:?} cannot be set for a pane")),
        None => Ok(r.env.iter().map(|(k, v)| (k.as_str(), v.clone())).collect()),
    }
}

fn status_names(r: &vt::ProgramStatus) -> Option<(State, &'static str)> {
    let s = match r.state? {
        StatusState::Idle => State::Idle,
        StatusState::Working => State::Working,
        StatusState::Done => State::Done,
        StatusState::Blocked => State::Blocked,
        StatusState::Error => State::Error,
        StatusState::Clear => State::None,
    };
    let k = match r.kind {
        StatusKind::Permission => "permission",
        StatusKind::Question => "question",
        StatusKind::Auth => "auth",
        StatusKind::None => "",
    };
    Some((s, k))
}

/// Whether who reported a state (`Pane::reporter`) is still there.
fn lives((job, agent): (i32, Option<i32>)) -> bool {
    let all = proc::group(job);
    agent.map_or(!all.is_empty(), |a| all.contains(&a))
}

/// `rrggbb` as a colour.
fn hex(s: &str) -> Option<(u8, u8, u8)> {
    let v = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
    Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// The 256-colour palette: the owner's first 16 where his terminal gave
/// them, xterm's otherwise, then xterm's 6x6x6 cube and grey ramp.
fn palette(first: &[String]) -> [(u8, u8, u8); 256] {
    const XTERM: [(u8, u8, u8); 16] = [
        (0, 0, 0), (205, 0, 0), (0, 205, 0), (205, 205, 0), (0, 0, 238), (205, 0, 205), (0, 205, 205), (229, 229, 229),
        (127, 127, 127), (255, 0, 0), (0, 255, 0), (255, 255, 0), (92, 92, 255), (255, 0, 255), (0, 255, 255), (255, 255, 255),
    ];
    let mut p = [(0, 0, 0); 256];
    let level = |v: usize| if v == 0 { 0 } else { (55 + v * 40) as u8 };
    for (i, c) in p.iter_mut().enumerate() {
        *c = match i {
            0..16 => first.get(i).and_then(|h| hex(h)).unwrap_or(XTERM[i]),
            16..232 => (level((i - 16) / 36), level((i - 16) / 6 % 6), level((i - 16) % 6)),
            _ => {
                let g = (8 + (i - 232) * 10) as u8;
                (g, g, g)
            }
        };
    }
    p
}

/// The last cursor shape (DECSCUSR, `CSI n SP q`) a program asked for in
/// this output. The emulator keeps no shape we can read, so we watch for it.
pub(super) fn cursor_shape(b: &[u8]) -> Option<u8> {
    let mut found = None;
    let mut i = 0;
    while let Some(at) = b[i..].windows(2).position(|w| w == b"\x1b[") {
        let start = i + at + 2;
        let mut j = start;
        while j < b.len() && b[j].is_ascii_digit() && j - start < 2 {
            j += 1;
        }
        if b.get(j) == Some(&b' ') && b.get(j + 1) == Some(&b'q') {
            found = Some(std::str::from_utf8(&b[start..j]).ok().and_then(|n| n.parse().ok()).unwrap_or(0));
        }
        i = start;
    }
    found
}

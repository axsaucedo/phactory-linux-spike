// The core: every pane, terminal and layout, owned by one thread.
//
// libghostty-vt terminals are not Send, so the compiler makes us keep them all
// on one thread. Everything else (socket connections, pty readers and
// writers, process waiters, stream writers) runs on its own thread and talks
// to the core only through the Msg channel. Nothing the core does blocks on a
// client or a program: pane input goes through a per-pane writer thread, and
// stream output through a per-client queue with a byte budget.
use crate::input::{self, Decoder, Ev, KeyEv};
use crate::layout::{self, Dir, Node, PaneId, Rect};
use crate::proto::{Reply, Req, frame};
use crate::stream::{self, Sub};
use crate::copy::{Copy, Outcome};
use crate::{pty, screen};
use libghostty_vt::Terminal;
use libghostty_vt::effect::{self, ProgramStatusKind, ProgramStatusState, SemanticPromptKind};
use libghostty_vt::key::Mods;
use libghostty_vt::mode::Mode;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// Most input bytes queued for one pane whose program does not read them.
const MAX_PENDING_INPUT: usize = 4 << 20;
/// Chunks of pty output in flight from one pane's reader to the core.
const PTY_CREDIT: i32 = 4;
/// Longest a new pane's input waits for its program's first output.
const READY_WAIT: Duration = Duration::from_millis(500);
/// How long a closed pane's program has after SIGHUP before SIGKILL.
const KILL_GRACE: Duration = Duration::from_secs(1);

pub enum Msg {
    /// A request. For subscribe the connection comes along and the reply is
    /// sent on the stream instead (None comes back on the channel).
    Req(Box<Req>, Option<(u64, UnixStream)>, SyncSender<Option<Reply>>),
    PtyOut(PaneId, Vec<u8>),
    Exited(i32),
    SubGone(u64),
    Shutdown,
}

/// What a terminal's callbacks saw during one vt_write.
#[derive(Default)]
struct Seen {
    status: Vec<(String, String)>,
    prompt: bool,
}

fn status_names(r: &effect::ProgramStatus) -> Option<(&'static str, &'static str)> {
    if !r.id().is_empty() {
        return None; // only the root record is the pane's own state
    }
    let s = match r.state().ok()? {
        ProgramStatusState::Idle => "idle",
        ProgramStatusState::Working => "working",
        ProgramStatusState::Done => "done",
        ProgramStatusState::Blocked => "blocked",
        ProgramStatusState::Error => "error",
        ProgramStatusState::Clear => "none",
        _ => return None,
    };
    let k = match r.kind() {
        Ok(ProgramStatusKind::Permission) => "permission",
        Ok(ProgramStatusKind::Question) => "question",
        Ok(ProgramStatusKind::Auth) => "auth",
        _ => "",
    };
    Some((s, k))
}

/// The terminal's callbacks: replies go to the program, the rest is noted
/// for the core to act on after vt_write returns.
struct Fx {
    input: InputQ,
    seen: Rc<RefCell<Seen>>,
}

impl effect::OnPtyWrite for Fx {
    fn on_pty_write(&mut self, _t: &Terminal<'_>, data: &[u8]) {
        self.input.send(data.to_vec());
    }
}

impl effect::OnProgramStatus for Fx {
    fn on_program_status(&mut self, _t: &Terminal<'_>, r: effect::ProgramStatus) {
        if let Some((st, k)) = status_names(&r) {
            self.seen.borrow_mut().status.push((st.into(), k.into()));
        }
    }
}

impl effect::OnSemanticPrompt for Fx {
    fn on_semantic_prompt(&mut self, _t: &Terminal<'_>, r: effect::SemanticPrompt) {
        if matches!(r.kind(), Ok(SemanticPromptKind::PromptStart)) {
            self.seen.borrow_mut().prompt = true;
        }
    }
}

/// Input for one pane's program, written by its own thread so a program that
/// stops reading cannot block the core.
#[derive(Clone)]
struct InputQ {
    tx: Sender<Vec<u8>>,
    pending: Arc<AtomicUsize>,
}

impl InputQ {
    fn send(&self, b: Vec<u8>) {
        if b.is_empty() {
            return;
        }
        let n = b.len();
        if self.pending.fetch_add(n, Ordering::SeqCst) + n > MAX_PENDING_INPUT {
            self.pending.fetch_sub(n, Ordering::SeqCst);
            return; // the program is not reading; drop rather than grow
        }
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
    fn give(&self, n: i32) {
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
    pub cwd: String,
    pub term: Terminal<'static>,
    seen: Rc<RefCell<Seen>>,
    master: OwnedFd,
    pub pid: i32,
    start: u64,
    input: InputQ,
    credit: Arc<Credit>,
    pub cols: u16,
    pub rows: u16,
    pub state: String,
    pub kind: String,
    pub unseen: bool,
    wait_seq: u64,
    pub exit: String,
    copy: Option<Copy>,
}

impl Drop for Pane {
    fn drop(&mut self) {
        self.credit.close();
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tab {
    pub root: Node,
    pub active: PaneId,
}

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    tabs: Vec<Tab>,
    cur: usize,
    next_id: PaneId,
    #[serde(default)]
    cols: u16,
    #[serde(default)]
    rows: u16,
    panes: BTreeMap<PaneId, SavedPane>,
}

#[derive(Serialize, Deserialize, Clone)]
struct SavedPane {
    name: String,
    argv: Vec<String>,
    cwd: String,
    #[serde(default)]
    pid: i32,
    #[serde(default)]
    start: u64,
}

pub struct Config {
    pub state_path: String,
    pub dir: String,
    pub default_argv: Vec<String>,
    pub scrollback_bytes: usize,
    pub client_buffer: usize,
}

pub struct Core {
    cfg: Config,
    tx: Sender<Msg>,
    panes: BTreeMap<PaneId, Pane>,
    tabs: Vec<Tab>,
    cur: usize,
    ui_cols: u16,
    ui_rows: u16,
    clients: i64,
    subs: Vec<Sub>,
    drops: u64,
    unhandled: u64,
    dec: Decoder,
    prefix: bool,
    seq: u64,
    next_id: PaneId,
    dying: Vec<(i32, Instant, bool)>,
    last_saved: Vec<u8>,
    save_err: String,
    shutting: Option<Instant>,
    buffer: String,
}

impl Core {
    pub fn new(cfg: Config, tx: Sender<Msg>) -> Self {
        Core {
            cfg,
            tx,
            panes: BTreeMap::new(),
            tabs: Vec::new(),
            cur: 0,
            ui_cols: 120,
            ui_rows: 40,
            clients: 0,
            subs: Vec::new(),
            drops: 0,
            unhandled: 0,
            dec: Decoder::default(),
            prefix: false,
            seq: 0,
            next_id: 1,
            dying: Vec::new(),
            last_saved: Vec::new(),
            save_err: String::new(),
            shutting: None,
            buffer: String::new(),
        }
    }

    // ---- the loop ----

    pub fn run(mut self, rx: Receiver<Msg>, sock_path: &str) {
        loop {
            let first = match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(m) => Some(m),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => return,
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
                        let e = out.entry(id).or_default();
                        e.0.extend_from_slice(&b);
                        e.1 += 1;
                    }
                    other => {
                        self.flush_output(&mut out);
                        self.handle(other);
                    }
                }
            }
            self.flush_output(&mut out);
            self.tick();
            if let Some(t) = self.shutting
                && (self.dying.is_empty() || Instant::now() > t + Duration::from_millis(500))
            {
                for (pid, _, _) in &self.dying {
                    pty::kill_group(*pid, libc::SIGKILL);
                }
                let _ = std::fs::remove_file(sock_path);
                eprintln!("ph: stopped");
                std::process::exit(0);
            }
        }
    }

    fn handle(&mut self, m: Msg) {
        match m {
            Msg::Req(r, conn, reply) => {
                let op = r.op.clone();
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.request(*r, conn)));
                let rep = match res {
                    Ok(rep) => rep,
                    Err(_) => {
                        eprintln!("ph: internal error handling op {op:?}; the request failed, the daemon goes on");
                        Some(Reply::err("internal error"))
                    }
                };
                if !matches!(op.as_str(), "state" | "redraw" | "read" | "get-buffer") {
                    self.save();
                }
                let _ = reply.send(rep);
            }
            Msg::Exited(pid) => self.exited(pid),
            Msg::SubGone(id) => self.subs.retain(|s| {
                if s.id == id {
                    s.close();
                }
                s.id != id
            }),
            Msg::Shutdown => {
                if self.shutting.is_none() {
                    self.shutting = Some(Instant::now());
                    let ids: Vec<PaneId> = self.panes.keys().copied().collect();
                    for id in ids {
                        self.close_pane(id);
                    }
                }
            }
            Msg::PtyOut(..) => {}
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        for d in self.dying.iter_mut() {
            if !d.2 && now >= d.1 {
                pty::kill_group(d.0, libc::SIGKILL);
                d.2 = true;
            }
        }
        let evs = self.dec.flush_stale(now);
        if !evs.is_empty() {
            self.input_events(evs);
            self.save();
        }
    }

    fn flush_output(&mut self, out: &mut BTreeMap<PaneId, (Vec<u8>, i32)>) {
        for (id, (b, chunks)) in std::mem::take(out) {
            let Some(p) = self.panes.get_mut(&id) else { continue };
            p.credit.give(chunks);
            p.term.vt_write(&b);
            let seen = std::mem::take(&mut *p.seen.borrow_mut());
            let of = frame(b'O', &b);
            let mut dropped = Vec::new();
            for s in &self.subs {
                if (s.pane.is_none() || s.pane == Some(id)) && !s.push(&of) {
                    dropped.push(s.id);
                }
            }
            self.drop_subs(dropped);
            for (st, k) in seen.status {
                self.set_status(id, &st, &k);
            }
            if seen.prompt && self.panes.get(&id).is_some_and(|p| p.state != "none") {
                self.set_status(id, "none", "");
            }
        }
    }

    fn drop_subs(&mut self, ids: Vec<u64>) {
        if ids.is_empty() {
            return;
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

    // ---- requests ----

    fn pane_by_name(&self, name: &str) -> Option<PaneId> {
        if name.is_empty() {
            return self.focus();
        }
        self.panes.values().find(|p| p.name == name).map(|p| p.id)
    }

    fn focus(&self) -> Option<PaneId> {
        self.tabs.get(self.cur).map(|t| t.active)
    }

    fn request(&mut self, r: Req, conn: Option<(u64, UnixStream)>) -> Option<Reply> {
        let target = if r.pane.is_empty() {
            self.focus()
        } else {
            match self.pane_by_name(&r.pane) {
                Some(id) => Some(id),
                None => return Some(Reply::err(format!("no such pane {}", r.pane))),
            }
        };
        let need = |t: Option<PaneId>| t.ok_or_else(|| Reply::err("no pane"));
        let rep = match r.op.as_str() {
            "newtab" | "split" => {
                let dir = if r.data == b"v" { Dir::V } else { Dir::H };
                let at = if r.op == "split" { target } else { None };
                if r.op == "split" && at.is_none() {
                    return Some(Reply::err("no pane to split"));
                }
                match self.open(at, dir, &r.name, r.argv.clone(), &r.cwd) {
                    Ok(id) => Reply { ok: true, id, text: self.panes[&id].name.clone(), ..Default::default() },
                    Err(e) => Reply::err(e),
                }
            }
            "kill" => match need(target) {
                Ok(id) => {
                    self.close_pane(id);
                    Reply::ok()
                }
                Err(e) => e,
            },
            "focus" => match need(target) {
                Ok(id) => {
                    self.focus_pane(id);
                    Reply::ok()
                }
                Err(e) => e,
            },
            "tab" => {
                self.switch_tab(r.a, r.b);
                Reply::ok()
            }
            "ui-size" => {
                if r.cols > 1000 || r.rows > 1000 {
                    Reply::err("window larger than 1000x1000")
                } else {
                    if r.cols > 2 && r.rows > 3 {
                        self.ui_cols = r.cols as u16;
                        self.ui_rows = r.rows as u16;
                        self.relayout();
                    }
                    Reply::ok()
                }
            }
            "resize-pane" => match need(target) {
                Ok(id) => {
                    if r.data.len() == 1 {
                        let (want, sign) = match r.data[0] {
                            b'L' => (Dir::H, -1),
                            b'R' => (Dir::H, 1),
                            b'U' => (Dir::V, -1),
                            b'D' => (Dir::V, 1),
                            _ => return Some(Reply::err("direction must be L, R, U or D")),
                        };
                        if let Some(ti) = self.tab_of(id) {
                            let rects = self.rects(ti);
                            let cells = (r.a.clamp(0, 1000) as i32) * sign;
                            self.tabs[ti].root.resize(id, want, cells, &rects);
                            self.relayout();
                        }
                    }
                    Reply::ok()
                }
                Err(e) => e,
            },
            "input" => {
                let evs = self.dec.feed(&r.data);
                self.input_events(evs);
                Reply::ok()
            }
            "send" => match need(target) {
                Ok(id) => {
                    if let Some(p) = self.panes.get(&id).filter(|p| p.exit.is_empty()) {
                        p.input.send(r.data.clone());
                    }
                    Reply::ok()
                }
                Err(e) => e,
            },
            "key" => match need(target) {
                Ok(id) => {
                    let spec = String::from_utf8_lossy(&r.data).into_owned();
                    match input::named_key(&spec) {
                        None => Reply::err(format!("unknown key {spec:?}")),
                        Some(k) => {
                            if let Some(p) = self.panes.get(&id).filter(|p| p.exit.is_empty()) {
                                p.input.send(input::encode_for(&p.term, &k));
                            }
                            Reply::ok()
                        }
                    }
                }
                Err(e) => e,
            },
            "attach" => {
                self.clients += 1;
                self.mark_seen();
                Reply::ok()
            }
            "detach" => {
                self.clients = (self.clients - 1).max(0);
                Reply::ok()
            }
            "next-needy" => {
                if let Some(id) = self.next_needy() {
                    self.focus_pane(id);
                }
                Reply::ok()
            }
            "redraw" => match need(target) {
                Ok(id) => Reply { ok: true, data: screen::redraw(&self.panes[&id].term), ..Default::default() },
                Err(e) => e,
            },
            "state" => Reply::text(serde_json::to_string(&self.snapshot(r.a == 1)).unwrap_or_default()),
            "subscribe" => {
                let Some((sid, sock)) = conn else { return Some(Reply::err("subscribe needs a connection")) };
                let pane = if r.pane.is_empty() { None } else { target };
                let budget = self.cfg.client_buffer;
                let max_frames = if pane.is_none() { r.a.clamp(16, 1 << 20) as usize } else { usize::MAX };
                let Some(sub) = stream::start(sid, pane, sock, budget, max_frames) else {
                    return Some(Reply::err("cannot start stream"));
                };
                let ok = serde_json::to_vec(&Reply::ok()).unwrap_or_default();
                sub.push(&frame(b'J', &ok));
                if let Some(id) = pane {
                    sub.push(&frame(b'R', &screen::redraw(&self.panes[&id].term)));
                }
                self.subs.push(sub);
                return None;
            }
            "move-pane" => match need(target) {
                Ok(id) => {
                    let dir = if r.dir == "v" { Dir::V } else { Dir::H };
                    match self.move_pane(id, r.tab, dir) {
                        Ok(()) => Reply::ok(),
                        Err(e) => Reply::err(e),
                    }
                }
                Err(e) => e,
            },
            "move-tab" => match self.move_tab(r.tab, r.to) {
                Ok(()) => Reply::ok(),
                Err(e) => Reply::err(e),
            },
            "read" => match need(target) {
                Ok(id) => {
                    let t = &self.panes[&id].term;
                    Reply::text(if r.history { screen::history_text(t) } else { screen::screen_text(t) })
                }
                Err(e) => e,
            },
            "get-buffer" => Reply { ok: true, text: self.buffer.clone(), ..Default::default() },
            other => Reply::err(format!("unknown op {other}")),
        };
        Some(rep)
    }

    // ---- panes ----

    fn open(&mut self, at: Option<PaneId>, dir: Dir, name: &str, argv: Vec<String>, cwd: &str) -> Result<PaneId, String> {
        if !name.is_empty() && self.panes.values().any(|p| p.name == name) {
            return Err(format!("a pane named {name} exists"));
        }
        let argv = if argv.is_empty() { self.cfg.default_argv.clone() } else { argv };
        let cwd = if !cwd.is_empty() {
            cwd.to_string()
        } else if let Some(p) = at.and_then(|a| self.panes.get(&a)) {
            p.cwd.clone()
        } else {
            self.cfg.dir.clone()
        };
        let id = self.next_id;
        self.next_id += 1;
        let mut name = if name.is_empty() { format!("p{id}") } else { name.to_string() };
        while self.panes.values().any(|p| p.name == name) {
            name.push('_');
        }
        // Put it in the layout first so it starts at its real size.
        let (old_cur, old_active) = (self.cur, self.focus());
        match at {
            Some(at) => {
                let Some(ti) = self.tab_of(at) else { return Err("pane not in a tab".into()) };
                if let Some(r) = self.rects(ti).get(&at) {
                    let small = if dir == Dir::H { r.w < 3 } else { r.h < 4 };
                    if small {
                        return Err("pane too small to split".into());
                    }
                }
                self.tabs[ti].root.split(at, id, dir);
                self.tabs[ti].active = id;
                self.cur = ti;
            }
            None => {
                self.tabs.push(Tab { root: Node::Leaf(id), active: id });
                self.cur = self.tabs.len() - 1;
            }
        }
        let ti = self.cur;
        let r = self.rects(ti).get(&id).copied().unwrap_or_default();
        match self.start_pane(id, name, argv.clone(), argv, cwd, size(r)) {
            Ok(()) => {
                self.relayout();
                self.mark_seen();
                Ok(id)
            }
            Err(e) => {
                if at.is_some() {
                    self.tabs[ti].root.remove(id);
                    if let Some(a) = old_active {
                        self.tabs[ti].active = a;
                    }
                } else {
                    self.tabs.pop();
                }
                self.cur = old_cur;
                Err(e)
            }
        }
    }

    fn start_pane(&mut self, id: PaneId, name: String, argv: Vec<String>, run: Vec<String>, cwd: String, (cols, rows): (u16, u16)) -> Result<(), String> {
        let mut term = Terminal::new(cols, rows).map_err(|e| format!("terminal: {e:?}"))?;
        let _ = term.set_scrollback_max_lines(None);
        let _ = term.set_scrollback_max_bytes(Some(self.cfg.scrollback_bytes));
        let env = [("PH_PANE", name.clone())];
        let sp = pty::spawn(&run, &cwd, &env, cols, rows).map_err(|e| format!("start {}: {e}", run.first().map(String::as_str).unwrap_or("")))?;
        let pid = sp.pid;
        let start = pty::start_time(pid).unwrap_or(0);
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
        let wpending = pending.clone();
        std::thread::Builder::new()
            .name(format!("pane-{id}-in"))
            .spawn(move || {
                use std::io::Write;
                let _ = ready_rx.recv_timeout(READY_WAIT);
                for b in wrx {
                    let ok = wf.write_all(&b).is_ok();
                    wpending.fetch_sub(b.len(), Ordering::SeqCst);
                    if !ok {
                        break;
                    }
                }
            })
            .map_err(fail)?;
        let input = InputQ { tx: wtx, pending };
        // Reader thread, with credits so a flooding program waits for the core.
        let credit = Arc::new(Credit { m: Mutex::new((PTY_CREDIT, false)), cv: Condvar::new() });
        let mut rf = std::fs::File::from(sp.master.try_clone().map_err(fail)?);
        let (rtx, rcredit) = (self.tx.clone(), credit.clone());
        std::thread::Builder::new()
            .name(format!("pane-{id}-out"))
            .spawn(move || {
                use std::io::Read;
                let mut buf = vec![0u8; 64 << 10];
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
        // Waiter thread: tells the core when the program ends, without reaping.
        let xtx = self.tx.clone();
        std::thread::Builder::new()
            .name(format!("pane-{id}-wait"))
            .spawn(move || {
                pty::wait_exit_nowait(pid);
                let _ = xtx.send(Msg::Exited(pid));
            })
            .map_err(fail)?;
        let seen = Rc::new(RefCell::new(Seen::default()));
        term.register_effects(Fx { input: input.clone(), seen: seen.clone() })
            .and_then(|h| h.with_on_pty_write())
            .and_then(|h| h.with_on_program_status())
            .and_then(|h| h.with_on_semantic_prompt())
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
                cwd,
                term,
                seen,
                master: sp.master,
                pid,
                start,
                input,
                credit,
                cols,
                rows,
                state: "none".into(),
                kind: String::new(),
                unseen: false,
                wait_seq: 0,
                exit: String::new(),
                copy: None,
            },
        );
        Ok(())
    }

    /// Close a pane: end its program (SIGHUP now, SIGKILL after a grace
    /// period) and take it out of the layout.
    fn close_pane(&mut self, id: PaneId) {
        let Some(p) = self.panes.remove(&id) else { return };
        if p.exit.is_empty() && p.pid > 0 {
            pty::kill_group(p.pid, libc::SIGHUP);
            self.dying.push((p.pid, Instant::now() + KILL_GRACE, false));
        }
        drop(p); // closes the pty master; reader and writer threads end with the program
        self.remove_from_layout(id);
    }

    fn remove_from_layout(&mut self, id: PaneId) {
        let Some(ti) = self.tab_of(id) else { return };
        let t = &mut self.tabs[ti];
        if matches!(t.root, Node::Leaf(p) if p == id) {
            self.tabs.remove(ti);
            if ti < self.cur {
                self.cur -= 1;
            }
            self.cur = self.cur.min(self.tabs.len().saturating_sub(1));
        } else if let Some(took) = t.root.remove(id)
            && t.active == id
        {
            t.active = took;
        }
        self.relayout();
        self.mark_seen();
    }

    fn exited(&mut self, pid: i32) {
        let status = pty::reap(pid);
        if let Some(i) = self.dying.iter().position(|d| d.0 == pid) {
            self.dying.remove(i);
            return;
        }
        let Some(id) = self.panes.values().find(|p| p.pid == pid).map(|p| p.id) else { return };
        let status = status.unwrap_or_else(|| "?".into());
        if status == "0" {
            self.close_pane(id);
        } else {
            let p = self.panes.get_mut(&id).expect("pane exists");
            p.exit = status;
            p.pid = 0;
            self.set_status(id, "error", "");
        }
        self.save();
    }

    /// Move a pane next to the active pane of tab `tab` (1-based), or into a
    /// new tab at the end when `tab` is 0. It leaves its tree as if closed;
    /// its program, screen and process stay; it is focused.
    fn move_pane(&mut self, id: PaneId, tab: i64, dir: Dir) -> Result<(), String> {
        let src = self.tab_of(id).ok_or("pane not in a tab")?;
        if tab < 0 || tab as usize > self.tabs.len() {
            return Err(format!("no tab {tab}"));
        }
        let alone = matches!(self.tabs[src].root, Node::Leaf(_));
        if tab as usize == src + 1 && alone {
            return Err("the pane is alone in that tab".into());
        }
        // Remember the target tab by identity, since removing the pane may
        // remove its tab and shift the numbers.
        let target_pane = if tab == 0 { None } else { Some(self.tabs[tab as usize - 1].active) };
        if let Some(t) = target_pane.filter(|t| *t != id)
            && let Some(ti) = self.tab_of(t)
            && let Some(r) = self.rects(ti).get(&t)
            && (if dir == Dir::H { r.w < 3 } else { r.h < 4 })
        {
            return Err("target pane too small to split".into());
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
                self.tabs.push(Tab { root: Node::Leaf(id), active: id });
                self.cur = self.tabs.len() - 1;
            }
        }
        self.relayout();
        self.mark_seen();
        Ok(())
    }

    /// Move tab `tab` to position `to` (both 1-based); the tab in front stays in front.
    fn move_tab(&mut self, tab: i64, to: i64) -> Result<(), String> {
        let n = self.tabs.len() as i64;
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

    // ---- attention ----

    fn visible(&self, id: PaneId) -> bool {
        self.clients > 0 && self.focus() == Some(id)
    }

    fn set_status(&mut self, id: PaneId, state: &str, kind: &str) {
        let vis = self.visible(id);
        let Some(p) = self.panes.get_mut(&id) else { return };
        if p.state == state && p.kind == kind {
            return;
        }
        p.state = state.into();
        p.kind = kind.into();
        match state {
            "blocked" => {
                self.seq += 1;
                p.wait_seq = self.seq;
                p.unseen = false;
            }
            "done" | "error" => {
                self.seq += 1;
                p.wait_seq = self.seq;
                p.unseen = !vis;
            }
            _ => p.unseen = false,
        }
        let ev = serde_json::json!({"pane": p.name, "state": state, "kind": kind}).to_string();
        let ef = frame(b'E', ev.as_bytes());
        let mut dropped = Vec::new();
        for s in self.subs.iter().filter(|s| s.pane.is_none()) {
            if !s.push(&ef) {
                dropped.push(s.id);
            }
        }
        self.drop_subs(dropped);
    }

    fn mark_seen(&mut self) {
        if let Some(id) = self.focus()
            && self.visible(id)
            && let Some(p) = self.panes.get_mut(&id)
        {
            p.unseen = false;
        }
    }

    fn focus_pane(&mut self, id: PaneId) {
        if let Some(ti) = self.tab_of(id) {
            self.cur = ti;
            self.tabs[ti].active = id;
            self.mark_seen();
        }
    }

    fn switch_tab(&mut self, a: i64, b: i64) {
        let n = self.tabs.len() as i64;
        if n == 0 {
            return;
        }
        if a > 0 && a <= n {
            self.cur = (a - 1) as usize;
        } else if a <= 0 && b != 0 {
            self.cur = ((self.cur as i64 + b.signum()).rem_euclid(n)) as usize;
        }
        self.mark_seen();
    }

    fn next_needy(&self) -> Option<PaneId> {
        let rank = |p: &Pane| {
            if p.state == "blocked" {
                2
            } else if p.unseen {
                1
            } else {
                0
            }
        };
        let f = self.focus();
        self.panes
            .values()
            .filter(|p| rank(p) > 0 && Some(p.id) != f)
            .max_by(|a, b| rank(a).cmp(&rank(b)).then(b.wait_seq.cmp(&a.wait_seq)))
            .map(|p| p.id)
    }

    // ---- layout ----

    fn tab_of(&self, id: PaneId) -> Option<usize> {
        self.tabs.iter().position(|t| t.root.contains(id))
    }

    fn rects(&self, ti: usize) -> BTreeMap<PaneId, Rect> {
        layout::tab_rects(&self.tabs[ti].root, self.ui_cols, self.ui_rows)
    }

    fn relayout(&mut self) {
        for ti in 0..self.tabs.len() {
            for (id, r) in self.rects(ti) {
                let (w, h) = size(r);
                if let Some(p) = self.panes.get_mut(&id)
                    && (p.cols, p.rows) != (w, h)
                {
                    p.cols = w;
                    p.rows = h;
                    let _ = p.term.resize(w, h, 8, 16);
                    pty::resize(p.master.as_raw_fd(), w, h);
                }
            }
        }
    }

    // ---- input from the client's terminal ----

    fn input_events(&mut self, evs: Vec<Ev>) {
        for e in evs {
            let f = self.focus();
            if self.prefix {
                self.prefix = false;
                self.binding(&e);
                continue;
            }
            if let Ev::Key(k) = &e
                && k.is('a', Mods::CTRL)
            {
                self.prefix = true;
                continue;
            }
            let Some(p) = f.and_then(|id| self.panes.get_mut(&id)) else {
                self.unhandled += 1;
                continue;
            };
            if let Some(c) = p.copy.as_mut() {
                // Copy mode takes every key; nothing reaches the program.
                if let Ev::Key(k) = &e {
                    match c.key(&p.term, k) {
                        Outcome::Stay => {}
                        Outcome::Leave => p.copy = None,
                        Outcome::Copied(text) => {
                            p.copy = None;
                            self.buffer = text;
                        }
                    }
                }
                continue;
            }
            if !p.exit.is_empty() {
                continue; // an ended pane takes no input
            }
            match e {
                Ev::Key(k) => p.input.send(input::encode_for(&p.term, &k)),
                Ev::Paste(text) => {
                    let bracketed = p.term.mode(Mode::BRACKETED_PASTE).unwrap_or(false);
                    p.input.send(paste(&text, bracketed));
                }
                Ev::Other => self.unhandled += 1,
            }
        }
    }

    fn binding(&mut self, e: &Ev) {
        let Ev::Key(k) = e else {
            self.unhandled += 1;
            return;
        };
        let f = self.focus();
        let none = Mods::empty();
        let k: &KeyEv = k;
        if k.is('s', none) || k.is('i', none) || k.is('c', none) {
            let (at, dir) = match k.cp {
                's' => (f, Dir::H),
                'i' => (f, Dir::V),
                _ => (None, Dir::H),
            };
            if (k.cp != 'c' && at.is_none()) || self.open(at, dir, "", Vec::new(), "").is_err() {
                self.unhandled += 1;
            }
        } else if k.is('x', none) && f.is_some() {
            self.close_pane(f.unwrap_or_default());
        } else if k.is('[', none) && f.is_some() {
            if let Some(p) = f.and_then(|id| self.panes.get_mut(&id)) {
                p.copy = Some(Copy::enter(&p.term));
            }
        } else if k.text == "!" && f.is_some() {
            if self.move_pane(f.unwrap_or_default(), 0, Dir::H).is_err() {
                self.unhandled += 1;
            }
        } else if k.text == "N" {
            if let Some(id) = self.next_needy() {
                self.focus_pane(id);
            }
        } else if k.is('n', none) {
            self.switch_tab(0, 1);
        } else if k.is('p', none) {
            self.switch_tab(0, -1);
        } else if k.is('a', Mods::CTRL) && f.is_some() {
            let mut ids = Vec::new();
            self.tabs[self.cur].root.leaves(&mut ids);
            if let Some(i) = ids.iter().position(|x| Some(*x) == f) {
                let next = ids[(i + 1) % ids.len()];
                self.focus_pane(next);
            }
        } else if k.mods == none && ('1'..='9').contains(&k.cp) {
            self.switch_tab(k.cp as i64 - '0' as i64, 0);
        } else {
            self.unhandled += 1;
        }
    }

    // ---- snapshot ----

    fn snapshot(&self, check_redraw: bool) -> serde_json::Value {
        use serde_json::json;
        let rank = |m: &str| match m {
            "working" => 1,
            "done" => 2,
            "error" => 3,
            "blocked" => 4,
            _ => 0,
        };
        let mut tabs = Vec::new();
        let mut focus = String::new();
        for (ti, t) in self.tabs.iter().enumerate() {
            let rs = self.rects(ti);
            let mut ids = Vec::new();
            t.root.leaves(&mut ids);
            let mut mark = "";
            let mut panes = Vec::new();
            for id in ids {
                let Some(p) = self.panes.get(&id) else { continue };
                let r = rs.get(&id).copied().unwrap_or_default();
                if ti == self.cur && id == t.active {
                    focus = p.name.clone();
                }
                let m = if p.state == "blocked" {
                    "blocked"
                } else if p.unseen {
                    p.state.as_str()
                } else if p.state == "working" {
                    "working"
                } else {
                    ""
                };
                if rank(m) > rank(mark) {
                    mark = m;
                }
                let title = String::from_utf8_lossy(p.term.title().unwrap_or(b"")).into_owned();
                let mut v = json!({
                    "name": p.name, "x": r.x, "y": r.y, "w": r.w, "h": r.h,
                    "term_w": p.term.cols().unwrap_or(0), "term_h": p.term.rows().unwrap_or(0),
                    "title": title, "state": p.state, "kind": p.kind, "unseen": p.unseen,
                    "text": screen::screen_text(&p.term),
                    "cursor": format!("{},{}", p.term.cursor_x().unwrap_or(0), p.term.cursor_y().unwrap_or(0)),
                    "argv": p.argv, "pid": p.pid, "exit": p.exit, "mode": if p.copy.is_some() { "copy" } else { "" },
                });
                if check_redraw {
                    v["redraw"] = json!(screen::redraw_check(&p.term));
                }
                panes.push(v);
            }
            tabs.push(json!({"active": ti == self.cur, "mark": mark, "panes": panes}));
        }
        let mut s = json!({
            "cols": self.ui_cols, "rows": self.ui_rows, "focus": focus, "clients": self.clients,
            "subs": self.subs.len(), "drops": self.drops, "unhandled": self.unhandled, "tabs": tabs,
        });
        if !self.save_err.is_empty() {
            s["save_error"] = json!(self.save_err);
        }
        s
    }

    // ---- save and restore ----

    fn saved(&self) -> Saved {
        Saved {
            tabs: self.tabs.clone(),
            cur: self.cur,
            next_id: self.next_id,
            cols: self.ui_cols,
            rows: self.ui_rows,
            panes: self
                .panes
                .values()
                .map(|p| (p.id, SavedPane { name: p.name.clone(), argv: p.argv.clone(), cwd: p.cwd.clone(), pid: p.pid, start: p.start }))
                .collect(),
        }
    }

    /// Write the state file atomically if anything changed. A failure is said
    /// on stderr once and shown in the snapshot until a save works again.
    fn save(&mut self) {
        if self.cfg.state_path.is_empty() || self.shutting.is_some() {
            return;
        }
        let Ok(b) = serde_json::to_vec(&self.saved()) else { return };
        if b == self.last_saved && self.save_err.is_empty() {
            return;
        }
        let tmp = format!("{}.tmp", self.cfg.state_path);
        let res = std::fs::write(&tmp, &b).and_then(|_| std::fs::rename(&tmp, &self.cfg.state_path));
        match res {
            Ok(()) => {
                if !self.save_err.is_empty() {
                    eprintln!("ph: saving state works again");
                }
                self.save_err.clear();
                self.last_saved = b;
            }
            Err(e) => {
                let msg = format!("cannot save state to {}: {e}", self.cfg.state_path);
                if msg != self.save_err {
                    eprintln!("ph: {msg}");
                }
                self.save_err = msg;
            }
        }
    }

    /// Programs left running by a daemon that died without closing them:
    /// recognised by pid and start time from the state file, and killed.
    pub fn kill_orphans(state_path: &str) {
        let Ok(b) = std::fs::read(state_path) else { return };
        let Ok(s) = serde_json::from_slice::<Saved>(&b) else { return };
        for p in s.panes.values() {
            if p.pid > 0 && p.start != 0 && pty::start_time(p.pid) == Some(p.start) {
                pty::kill_group(p.pid, libc::SIGKILL);
                // SAFETY: kill(2) of one pid, in case it left its group.
                unsafe { libc::kill(p.pid, libc::SIGKILL) };
            }
        }
    }

    pub fn restore(&mut self) {
        let b = match std::fs::read(&self.cfg.state_path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("ph: nothing to restore: {e}");
                return;
            }
        };
        let s: Saved = match serde_json::from_slice(&b) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("ph: state file unreadable, starting empty: {e}");
                return;
            }
        };
        self.next_id = s.next_id.max(s.panes.keys().max().map_or(1, |m| m + 1));
        if s.cols > 2 && s.rows > 3 && s.cols <= 1000 && s.rows <= 1000 {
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
            self.tabs.push(Tab { root: t.root, active });
        }
        self.cur = s.cur.min(self.tabs.len().saturating_sub(1));
        for ti in 0..self.tabs.len() {
            let mut ids = Vec::new();
            self.tabs[ti].root.leaves(&mut ids);
            let rs = self.rects(ti);
            for id in ids {
                let sp = s.panes[&id].clone();
                let run = resume_argv(&sp.argv);
                let r = rs.get(&id).copied().unwrap_or_default();
                if let Err(e) = self.start_pane(id, sp.name.clone(), sp.argv.clone(), run, sp.cwd.clone(), size(r)) {
                    eprintln!("ph: cannot restart pane {}: {e}", sp.name);
                }
            }
        }
        // Panes that failed to start leave the layout.
        let gone: Vec<PaneId> = used.into_iter().filter(|i| !self.panes.contains_key(i)).collect();
        for id in gone {
            self.remove_from_layout(id);
        }
        self.relayout();
        self.save();
    }
}

fn size(r: Rect) -> (u16, u16) {
    (r.w.clamp(1, 1000) as u16, r.h.clamp(1, 1000) as u16)
}

/// An agent started with --session-id X comes back with --resume X.
fn resume_argv(argv: &[String]) -> Vec<String> {
    argv.iter().map(|a| if a == "--session-id" { "--resume".to_string() } else { a.clone() }).collect()
}

fn paste(text: &[u8], bracketed: bool) -> Vec<u8> {
    let mut data = text.to_vec();
    let mut out = vec![0u8; data.len() * 2 + 16];
    match libghostty_vt::paste::encode(&mut data, bracketed, &mut out) {
        Ok(n) => {
            out.truncate(n);
            out
        }
        Err(_) => Vec::new(),
    }
}

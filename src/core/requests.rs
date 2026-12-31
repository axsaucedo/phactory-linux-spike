// The socket's requests: one arm per op, `ph wait`, and the state snapshot.
// Not here: framing and connections (server.rs), and the work behind an op,
// which is a method in the file it belongs to.
use super::children::{self, NEEDS};
use super::news::Any;
use super::pane::{Fg, Pane, env_of};
use super::popup::Kind;
use super::render::Client;
use super::saved::is_shell;
use super::{Core, Msg};
use crate::state::{State, WORDS};
use crate::clock;
use crate::draw;
use crate::fx::Win;
use crate::index;
use crate::input::{self, Decoder};
use crate::layout::{self, Dir, PaneId, Rect};
use crate::look;
use crate::marks;
use crate::pictures;
use crate::proto::{self, Reply, Req, frame};
use crate::pty;
use crate::screen;
use crate::stream;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::SyncSender;
use crate::clock::Instant;
use std::time::Duration;

/// A `ph wait`: the panes with what each has come to, the states that end it,
/// text that ends it once on a pane's screen, whether for all of them, the
/// deadline, where to reply.
pub(super) struct Wait {
    panes: Vec<(PaneId, String, Option<Met>)>,
    want: Vec<String>,
    text: String,
    all: bool,
    /// For no pane by name, but for the next thing that happens to any other.
    pub(super) any: Option<Any>,
    pub(super) deadline: Instant,
    /// A time of day that ends it, or 0. The deadline is then only when to look at the clock again.
    until: i64,
    /// The pane that waits.
    from: String,
    /// The connection it came on: the wait goes with it.
    pub(super) conn: u64,
    reply: SyncSender<Option<Reply>>,
}

/// Why a wait is over for a pane: its state, and whether that is what was asked
/// for, by the state or by the text. If not, nothing more will come of it: the
/// pane `closed`, its program ended with an `error`, its agent `quit`, or its turn is over
/// and its session needs the owner.
struct Met {
    state: String,
    text: bool,
    ok: bool,
    /// What its session needs the owner for, if that is why.
    needs: String,
}

/// How long the state from before something was sent to an agent does not count for
/// `ph wait`. It says that it works within a moment, unless it had nothing to do.
pub(super) const REACTS: Duration = Duration::from_secs(3);

/// A wait that names no time ends after this one: nobody sits for a day at a command.
const LONGEST: Duration = Duration::from_secs(86400);

/// Whether `ph wait --state` takes it: a state of `ph ls`, or one of the two ways to go.
pub(super) fn waits_for(word: &str) -> bool {
    State::of(word).is_some() || ["quit", "closed"].contains(&word)
}

/// Once a minute, or sooner if it is less: a Mac that sleeps stops the clock that waits go by.
fn look_again(until: i64) -> Instant {
    Instant::now() + Duration::from_secs((until - crate::auto::now()).clamp(0, 60) as u64)
}

/// A text of somebody's, as one line of a list.
pub(super) fn one_line(s: &str) -> String {
    s.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

type View = (Option<PaneId>, Vec<(PaneId, Option<PaneId>, bool)>);

impl Core {
    /// `ph wait`: reply now if a pane (or all of them) is already in one of the
    /// states, else when it reports one, closes, or the timeout passes.
    pub(super) fn wait(&mut self, mut r: Req, conn: u64, reply: SyncSender<Option<Reply>>) {
        let deadline = Instant::now() + if r.timeout_ms > 0 { Duration::from_millis(r.timeout_ms as u64) } else { LONGEST };
        if r.any {
            // Events of the asking pane are left out, and those of the Mac have no pane either.
            if r.from.is_empty() {
                r.from = "no pane".into();
            }
            self.load_autos();
            let any = self.any(&r);
            if let Some(stands) = Some(&any).filter(|_| r.since == 0).and_then(|a| self.standing(a)) {
                let _ = reply.send(Some(stands));
                return;
            }
            self.waits.push(Wait { from: r.from, panes: Vec::new(), want: Vec::new(), text: String::new(), all: false, any: Some(any), deadline: if r.until > 0 { look_again(r.until) } else { deadline }, until: r.until, conn, reply });
            return self.end_waits();
        }
        let names = if r.panes.is_empty() { vec![r.pane] } else { r.panes };
        let mut panes = Vec::new();
        for n in names {
            let Some(id) = self.pane_by_name(&n) else {
                let _ = reply.send(Some(Reply::err(format!("no such pane {n}"))));
                return;
            };
            panes.push((id, self.panes[&id].name.clone(), None));
        }
        let want: Vec<String> = r.state.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        if want.is_empty() && r.text.is_empty() {
            let _ = reply.send(Some(Reply::err("say what to wait for: --state done or --text TEXT")));
            return;
        }
        if let Some(w) = want.iter().find(|w| !waits_for(w)) {
            let _ = reply.send(Some(Reply::err(format!("no state {w:?}; there are {WORDS}, none, quit, closed"))));
            return;
        }
        self.waits.push(Wait { from: r.from, panes, want, text: r.text, all: r.all, any: None, deadline, until: 0, conn, reply });
        self.end_waits();
    }

    /// Whether pane `who` waits for pane `id` now, by its name or as for any other.
    pub(super) fn waits_for(&self, who: &str, id: PaneId) -> bool {
        self.waits.iter().any(|w| w.from == who && (w.any.is_some() || w.panes.iter().any(|p| p.0 == id)))
    }

    /// Whether pane `who` waits for this very pane, and so hears that it is closed.
    pub(super) fn waits_for_end(&self, who: &str, id: PaneId) -> bool {
        self.waits.iter().any(|w| w.from == who && w.panes.iter().any(|p| p.0 == id))
    }

    pub(super) fn end_waits(&mut self) {
        self.find_stalled();
        let mut waits = std::mem::take(&mut self.waits);
        waits.retain_mut(|w| {
            for i in 0..w.panes.len() {
                if w.panes[i].2.is_none() {
                    w.panes[i].2 = self.met(w.panes[i].0, w);
                }
            }
            let over = |p: &(PaneId, String, Option<Met>)| p.2.is_some();
            let late = Instant::now() >= w.deadline;
            let rep = if let Some(a) = &w.any {
                match self.any_news(a) {
                    Some(r) => r,
                    None if late && w.until > crate::auto::now() => {
                        w.deadline = look_again(w.until);
                        return true;
                    }
                    None if late && w.until > 0 => Reply::text(serde_json::json!({"since": self.latest(), "events": [{"pane": "", "why": "time", "kind": "", "message": crate::auto::clock(w.until)}]}).to_string()),
                    None if late => Reply::err(format!("timed out: nothing happened; go on with --since {}", self.latest())),
                    None => return true,
                }
            } else if if w.all { w.panes.iter().all(over) } else { w.panes.iter().any(over) } {
                let met = w.panes.iter().filter_map(|(_, name, m)| {
                    let m = m.as_ref()?;
                    let mut v = serde_json::json!({"pane": name, "state": m.state, "text": m.text, "ok": m.ok});
                    if !m.needs.is_empty() {
                        v["needs"] = m.needs.as_str().into();
                    }
                    Some(v)
                });
                Reply::text(serde_json::Value::Array(met.collect()).to_string())
            } else if late {
                let left = w.panes.iter().filter(|p| !over(p)).filter_map(|(id, name, _)| Some(format!("{name} is {}", self.shown_now(self.panes.get(id)?))));
                Reply::err(format!("timed out: {}", left.collect::<Vec<_>>().join(", ")))
            } else {
                return true;
            };
            let _ = w.reply.send(Some(rep));
            false
        });
        self.waits = waits;
    }

    /// The state that `ph ls` shows.
    pub(super) fn shown_now(&self, p: &Pane) -> State {
        Self::shown(p, &self.fg_info(p))
    }

    fn met(&self, id: PaneId, w: &Wait) -> Option<Met> {
        let wants = |s: &str| w.want.iter().any(|w| w == s);
        let end = |state: &str| Some(Met { state: state.into(), text: false, ok: wants(state), needs: String::new() });
        let Some(p) = self.panes.get(&id) else { return end("closed") };
        // What runs in the pane matters, and is looked up, only if it has not
        // reported.
        let shown = match p.state {
            State::None if wants("none") || wants("unknown") => self.shown_now(p),
            _ => Self::shown(p, &Fg::default()),
        }
        .word();
        let old = p.state != State::None && p.asked.is_some_and(|t| t.elapsed() < REACTS);
        // Its session needs the owner: that is `blocked`, also while it works. Who waits for
        // `done` alone hears it when the turn is over, since nothing more comes by itself.
        if !old && p.kind == NEEDS && (wants("blocked") || (p.state == State::Blocked && wants("done"))) {
            return Some(Met { state: shown.into(), text: false, ok: wants("blocked"), needs: p.msg.clone() });
        }
        if !old && wants(shown) {
            return end(shown);
        }
        // Done stays true once he has seen it, or whoever waits for it would
        // miss it whenever he is watching.
        if !old && p.state == State::Done && wants("done") {
            return end("done");
        }
        if !w.text.is_empty() && p.text(false).contains(w.text.as_str()) {
            return Some(Met { state: self.shown_now(p).word().into(), text: true, ok: true, needs: String::new() });
        }
        if !p.exit.is_empty() {
            return end("error");
        }
        // Text can still come from the shell that the agent left.
        if p.quit && (w.text.is_empty() || wants("quit")) { end("quit") } else { None }
    }

    // ---- requests ----

    pub(super) fn pane_by_name(&self, name: &str) -> Option<PaneId> {
        if name.is_empty() {
            return self.focus();
        }
        self.panes.values().find(|p| p.name == name).map(|p| p.id)
    }

    pub(super) fn request(&mut self, r: Req, conn: Option<(u64, UnixStream)>) -> Option<Reply> {
        let target = if r.pane.is_empty() {
            self.focus()
        } else {
            match self.pane_by_name(&r.pane) {
                Some(id) => Some(id),
                None => return Some(Reply::err(format!("no such pane {}", r.pane))),
            }
        };
        // What is about the layout and names no pane means the one in front:
        // a popup is in no tab.
        let target = if r.pane.is_empty() && matches!(r.op.as_str(), "split" | "page" | "resize-pane" | "move-pane" | "swap-pane" | "move-focus") { self.front() } else { target };
        let moves = !r.plugin.is_empty() && ["popup", "page", "quick", "focus", "tab", "move-focus", "next-needy", "press", "zoom", "phantom", "move-pane", "move-tab", "layout", "hide"].contains(&r.op.as_str());
        // `ph view` asks for the focus once its pane is there, so it is refused before.
        if (moves || !r.plugin.is_empty() && !r.notes.is_empty()) && !self.may_move(&r) {
            return Some(Reply::err(format!("the plugin {} may take the focus, open a popup or move panes only from its own pane, once each time the person has typed there", r.plugin)));
        }
        if let Some(p) = target.and_then(|id| self.panes.get(&id)).filter(|p| p.unopened && matches!(r.op.as_str(), "split" | "zoom" | "resize-pane" | "swap-pane" | "move-pane" | "ui")) {
            return Some(Reply::err(p.not_open()));
        }
        if let Err(e) = self.may(&r, target) {
            return Some(Reply::err(e));
        }
        // Who asks is not the owner: his typing stays where it was.
        let aside = !r.from.is_empty() || !r.plugin.is_empty();
        let need = |t: Option<PaneId>| t.ok_or_else(|| Reply::err("no pane"));
        let rep = match r.op.as_str() {
            "newtab" | "split" => {
                let dir = if r.data == b"v" { Dir::V } else { Dir::H };
                let at = if r.op == "split" { target } else { None };
                if r.op == "split" && at.is_none() {
                    return Some(Reply::err("no pane to split"));
                }
                // Beside the popup is beside what it floats over.
                let at = at.map(|a| if self.tab_of(a).is_some() { a } else { self.front().unwrap_or(a) });
                let was = self.view();
                if !["", "coordinator", "worker"].contains(&r.level.as_str()) {
                    return Some(Reply::err(format!("the level is coordinator or worker, not {:?}", r.level)));
                }
                // Who gave the command, if that is a session and not a shell of his: the one that started the new one.
                // A script in a shell that a session opened starts it for that session, and the command of an automation for that one.
                let from = self.panes.values().find(|p| p.name == r.from);
                let session = |p: &&Pane| p.name == crate::client::PHANTOM || self.fg_info(p).agent.is_some();
                let behind = |p: &Pane| p.env.get(crate::told::STARTED_BY).cloned().or_else(|| self.panes.get(&p.opener).map(|o| o.name.clone())).or_else(|| (!p.auto.is_empty()).then(|| p.name.clone()));
                let by = from.filter(session).map(|p| p.name.clone()).or_else(|| from.and_then(behind));
                let place = if r.session.is_empty() { crate::told::place(by, &r.name, &r.level) } else { self.place_of(&r.session) };
                match env_of(&r).and_then(|env| self.open(at, dir, &r.name, r.argv.clone(), &r.cwd, &env.into_iter().chain(place).collect::<Vec<_>>())) {
                    Ok(id) => {
                        self.opened(id, &r);
                        // A pane opened by an agent (from a pane), or by a program that
                        // says so, does not take the owner's focus: his typing stays
                        // where it was.
                        if aside || r.no_focus {
                            self.view_again(was, id);
                        }
                        Reply { ok: true, id, text: self.panes[&id].name.clone(), ..Default::default() }
                    }
                    Err(e) => Reply::err(e),
                }
            }
            "popup" => match self.request_popup(&r).inspect(|id| self.opened(*id, &r)) {
                Ok(id) => Reply { ok: true, id, text: self.panes[&id].name.clone(), ..Default::default() },
                Err(e) => Reply::err(e),
            },
            "page" => match need(target).and_then(|on| self.request_page(&r, on).map_err(Reply::err)) {
                Ok(id) => {
                    self.opened(id, &r);
                    Reply { ok: true, id, text: self.name_of(Some(id)), ..Default::default() }
                }
                Err(e) => e,
            },
            "quick" => match self.request_quick(&r) {
                Ok(id) => Reply { ok: true, id, text: self.panes[&id].name.clone(), ..Default::default() },
                Err(e) => Reply::err(e),
            },
            "kill" => match need(target) {
                Ok(id) if self.stays(id) => {
                    self.anew(id);
                    Reply::text(format!("{} is started again: it stays open", self.name_of(Some(id))))
                }
                Ok(id) => {
                    self.panes.entry(id).and_modify(|p| p.closer = r.from.clone());
                    self.end_notes(id, Some("by ph close"));
                    self.discard(id);
                    Reply::ok()
                }
                Err(e) => e,
            },
            // `ph about`: what the session in a pane is about, or no more with no text.
            "about" => match need(target) {
                Ok(id) => {
                    self.panes.entry(id).and_modify(|p| p.about = one_line(&r.text));
                    Reply::ok()
                }
                Err(e) => e,
            },
            "level" => {
                let under = if r.under.is_empty() && r.level == "coordinator" { crate::client::PHANTOM } else { &r.under };
                let ids: Result<Vec<PaneId>, String> = r.panes.iter().map(|n| self.pane_by_name(n).ok_or_else(|| format!("no such pane {n}"))).collect();
                match ids {
                    Err(e) => Reply::err(e),
                    _ if !["coordinator", "worker", "none"].contains(&r.level.as_str()) => Reply::err(format!("the level is coordinator, worker or none, not {:?}", r.level)),
                    _ if r.panes.iter().any(|p| p == crate::client::PHANTOM) => Reply::err("the phantom is the master and has its own text: its level cannot be set"),
                    _ if r.level == "none" && !under.is_empty() => Reply::err("none takes the level away, so it has no --under"),
                    _ if r.level == "worker" && under.is_empty() => Reply::err("a worker works under a session: say which with --under PANE"),
                    _ if r.panes.iter().any(|p| p == under) => Reply::err(format!("{under} cannot work under itself")),
                    _ if !under.is_empty() && under != crate::client::PHANTOM && self.pane_by_name(under).is_none() => Reply::err(format!("no such pane {under}")),
                    Ok(ids) => Reply::text(ids.into_iter().map(|id| self.set_level(id, &r.level, under)).collect::<Vec<_>>().join("\n")),
                }
            }
            "keep" => match need(target) {
                Ok(id) => self.keep(id, &r.name, &r.cwd).map_or_else(Reply::err, Reply::text),
                Err(e) => e,
            },
            "focus" => match need(target) {
                Ok(id) => {
                    self.focus_pane(id);
                    if r.from.is_empty() {
                        self.uncover(id); // he asked, not a pane: with a click on a notification
                    }
                    // Where he sees it, for the click to raise: the window he was in last.
                    let shows = self.ui.iter().filter(|c| !c.tty.is_empty() && c.pane.is_none_or(|p| p == id));
                    Reply::text(shows.max_by_key(|c| c.used).map(|c| c.tty.clone()).unwrap_or_default())
                }
                Err(e) => e,
            },
            "tab" => {
                let n = self.numbered();
                if n == 0 || r.a < 0 || r.a > n as i64 {
                    Reply::err(self.no_tab())
                } else {
                    self.switch_tab(r.a, r.b);
                    Reply::text(self.name_of(self.front()))
                }
            }
            // Close every pane in a tab, as C-a x does one after another.
            "kill-tab" => {
                let ids = self.tab_panes(r.tab);
                if ids.is_empty() {
                    Reply::err(self.no_tab())
                } else {
                    for id in ids {
                        self.panes.entry(id).and_modify(|p| p.closer = r.from.clone());
                        self.end_notes(id, Some("by ph close"));
                        self.discard(id);
                    }
                    Reply::ok()
                }
            }
            "zoom" => match need(target).and_then(|id| self.zoom(id, &r.state).map_err(Reply::err)) {
                Ok(()) => Reply::ok(),
                Err(e) => e,
            },
            "ui-size" => {
                if r.cols > 1000 || r.rows > 1000 {
                    Reply::err("window larger than 1000x1000")
                } else {
                    if r.cols > 2 && r.rows > 4 {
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
                        let Some(ti) = self.tab_of(id) else { return Some(Reply::err("the popup keeps its size")) };
                        let (boxes, id) = (self.tab_boxes(ti), self.under(id));
                        let cells = (r.a.clamp(0, 1000) as i32) * sign;
                        if !self.tabs[ti].root.resize(id, want, cells, &boxes) {
                            return Some(Reply::err(format!("no pane {} {}: there is no line to move", if want == Dir::H { "beside" } else { "above or below" }, self.name_of(Some(id)))));
                        }
                        self.relayout();
                    }
                    Reply::ok()
                }
                Err(e) => e,
            },
            "input" => {
                let evs = self.dec.feed(&r.data);
                (self.dec_hand, self.hand) = (r.hand, r.hand);
                self.input_events(evs);
                self.hand = false;
                Reply::ok()
            }
            // `ph hook`: Claude Code begins a turn, or has ended one with `a`
            // things still running behind it, or its subagent `name` asks for `data`,
            // or without a name it shows a prompt that says `data`.
            "hook" => match need(target) {
                Ok(id) => {
                    #[cfg(feature = "forks")]
                    crate::tape::add(&self.panes[&id].name, "hook", serde_json::json!({"text": r.text, "a": r.a, "name": r.name, "says": String::from_utf8_lossy(&r.data)}).to_string().as_bytes());
                    match r.text.as_str() {
                        "began" => self.turn_began(id),
                        "ended" => self.turn_ended(id, r.a.max(0) as usize),
                        "asks" if r.name.is_empty() => self.prompts(id, &String::from_utf8_lossy(&r.data)),
                        "asks" => self.child_asks(id, &r.name, &String::from_utf8_lossy(&r.data)),
                        other => return Some(Reply::err(format!("unknown event {other:?}"))),
                    }
                    Reply::ok()
                }
                Err(e) => e,
            },
            // `ph needs`: its session needs him for `text`, or with none does not any more.
            "needs" => match need(target) {
                Ok(id) => {
                    if let Some(p) = self.panes.get_mut(&id) {
                        p.either = [r.yes, r.no];
                    }
                    self.needs(id, &r.text);
                    Reply::ok()
                }
                Err(e) => e,
            },
            "floor" => self.floor(&r).map_or_else(Reply::err, Reply::text),
            "typed" => self.was_typed(&r).map_or_else(Reply::err, Reply::text),
            "run" => self.run_block(&r).map_or_else(Reply::err, Reply::text),
            "row" => self.edit_row(&r).map_or_else(Reply::err, Reply::text),
            // `ph done`: the work of this turn is done, and `text` shows it.
            "done" => match need(target) {
                Ok(id) => {
                    self.says_done(id, &r.text, r.argv.first().map_or("", String::as_str));
                    Reply::ok()
                }
                Err(e) => e,
            },
            // `ph tried`: what came of it when somebody else tried what the session in `pane` built.
            "tried" => match need(target) {
                Ok(id) => self.was_tried(id, if self.they_ask(&r) { "" } else { &r.from }, &r.text, r.all).map_or_else(Reply::err, |_| Reply::ok()),
                Err(e) => e,
            },
            // `ph then`: what the session in `pane` is told after the next restart, or nothing if `text` is empty.
            "then" => match need(target) {
                Ok(id) if self.panes[&id].agent.is_none() && self.fg_info(&self.panes[&id]).agent.is_none() => Reply::err("no agent runs there, which could be told something"),
                Ok(_) if self.leave_line(&r.pane, &r.text) => Reply::ok(),
                Ok(_) => Reply::err("cannot write working.jsonl, which keeps it"),
                Err(e) => e,
            },
            "send" => match need(target) {
                Ok(id) => self.sent_to(id, r.data.clone(), r.from.is_empty(), r.hand),
                Err(e) => e,
            },
            "key" => match need(target) {
                Ok(id) => {
                    let spec = String::from_utf8_lossy(&r.data).into_owned();
                    match input::named_key(&spec) {
                        None => Reply::err(format!("unknown key {spec:?}")),
                        Some(k) => {
                            let data = input::encode_for(&self.panes[&id].term, &k);
                            self.sent_to(id, data, r.from.is_empty(), r.hand)
                        }
                    }
                }
                Err(e) => e,
            },
            "press" => {
                let spec = String::from_utf8_lossy(&r.data).into_owned();
                self.press(&spec).map_or_else(Reply::err, |()| Reply::ok())
            }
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
                let was = self.front();
                self.next_needy();
                Reply::text(self.name_of(self.front().filter(|f| Some(*f) != was)))
            }
            "state" => {
                self.load_autos();
                Reply::text(serde_json::to_string(&self.snapshot(r.a == 1)).unwrap_or_default())
            }
            // For the tests: what each client that draws the window should show.
            "frames" => {
                // What waits for its frame is drawn first, or a test looks at a window that is
                // as it should be and about to change.
                if self.dirty {
                    self.drawn = None;
                    self.render();
                }
                let uri = |c: &draw::Cell| c.link.as_ref().and_then(|l| l.split_once(';')).map_or(String::new(), |l| l.1.into());
                let of = |c: &Client| {
                    let cells: Vec<Vec<_>> = c.prev.iter().map(|r| r.iter().map(draw::Cell::text).collect()).collect();
                    let links: Vec<_> = c.prev.iter().enumerate().flat_map(|(y, r)| screen::link_runs(y, r.iter().map(uri))).collect();
                    // The programs' pictures in each row, by number: a cell's text says only which part.
                    let numbers = |r: &draw::Row| -> Vec<u32> { r.iter().filter_map(pictures::drawn).filter(|_| c.pictures).collect::<Vec<_>>().chunk_by(|a, b| a == b).map(|n| n[0]).collect() };
                    serde_json::json!({"cells": cells, "links": links, "pictures": c.prev.iter().map(numbers).collect::<Vec<_>>()})
                };
                Reply::text(serde_json::to_string(&self.ui.iter().filter(|c| c.pane.is_none()).map(of).collect::<Vec<_>>()).unwrap_or_default())
            }
            // What the finder asks at every letter, so only what is known
            // already or quickly looked up, and no screens.
            "panes" => {
                let of = |p: &Pane| {
                    let fg = self.fg_info(p);
                    let a = p.agent.as_ref();
                    serde_json::json!({
                        "pane": p.name, "tab": self.tab_of(p.id).map(|t| t + 1), "active": self.tab_of(p.id).is_some_and(|t| self.tabs[t].active == p.id), "project": self.project_of(p), "focused": self.running().or(self.front()) == Some(p.id), "state": Self::shown(p, &fg),
                        "program": fg.prog, "folder": fg.cwd, "shell": self.at_shell(p), "session": a.map(|a| &a.id), "resume": a.map(|a| &a.resume),
                        "temporary": p.temp.as_ref().map(|t| &t.key), "row": self.row(p),
                    })
                };
                let own = self.popup.as_ref().filter(|p| !matches!(p.kind, Kind::Asked | Kind::Quick { .. })).map(|p| p.id);
                Reply::text(serde_json::Value::Array(self.panes.values().filter(|p| Some(p.id) != own).map(of).collect()).to_string())
            }
            "subscribe" => {
                let Some((sid, sock)) = conn else { return Some(Reply::err("subscribe needs a connection")) };
                let pane = if r.pane.is_empty() { None } else { target };
                let max_frames = if pane.is_none() { r.a.clamp(16, 1 << 20) as usize } else { usize::MAX };
                let Some(sub) = stream::start(sid, pane, sock, max_frames) else {
                    return Some(Reply::err("cannot start stream"));
                };
                let ok = serde_json::to_vec(&Reply { ok: true, v: proto::PROTO, ..Default::default() }).unwrap_or_default();
                sub.push(&frame(b'J', &ok));
                if let Some(id) = pane {
                    sub.push(&frame(b'R', &screen::redraw(&self.panes[&id].term)));
                }
                self.subs.push(sub);
                return None;
            }
            "feed" => return self.begin_feed(&r, conn),
            // `ph plugins`: how their feeds are; with a name it is started again.
            "plugins" if r.name.is_empty() => Reply::text(self.feeds_json().to_string()),
            "plugins" if r.text == "yes" => self.may_add(&r).map_or_else(Reply::err, |()| Reply::ok()),
            "plugins" if r.text == "failed" => {
                let git = r.argv.join(" ");
                // Git says the whole address again. What stands before its last @ is a login, whatever signs are in that.
                let said: Vec<String> = git.split(' ').map(|w| w.rfind('@').filter(|_| w.contains("://")).map_or_else(|| w.to_string(), |at| format!("...{}", &w[at..]))).collect();
                self.log(serde_json::json!({"op": "plugin", "name": r.name, "git": said.join(" ")}));
                let here = crate::added::record(&self.dir().unwrap_or_default(), &r.name).is_some();
                self.not_come.insert(r.name.clone(), crate::added::why_not(&r.name, &git, here));
                Reply::ok()
            }
            "plugins" if r.text == "stop" => {
                self.stop_feed(&r.name);
                Reply::ok()
            }
            "plugins" => self.restart_feed(&r.name).map_or_else(|e| Reply::err(format!("{}: {e}", r.name)), Reply::text),
            "ui" => {
                let Some((sid, sock)) = conn else { return Some(Reply::err("ui needs a connection")) };
                let pane = if r.pane.is_empty() { None } else { target };
                let Some(sub) = stream::start(sid, None, sock, usize::MAX) else {
                    return Some(Reply::err("cannot start stream"));
                };
                let ok = serde_json::to_vec(&Reply { ok: true, v: proto::PROTO, ..Default::default() }).unwrap_or_default();
                sub.push(&frame(b'J', &ok));
                if let Some(id) = pane {
                    sub.push(&frame(b'R', &screen::redraw(&self.panes[&id].term)));
                }
                self.logos = marks::Logos::read(&self.dir().unwrap_or_default()); // he may have put them there since
                let dec = Decoder::new(r.kitty);
                if r.shader && !self.ui.iter().any(|c| c.shader) {
                    self.new_scene();
                }
                let facts = r.facts.clone().unwrap_or_default();
                let cell = (facts.cell_w, facts.cell_h);
                let win = Win { cols: r.cols.clamp(1, 1000) as u16, rows: r.rows.clamp(1, 1000) as u16, cell };
                self.ui.push(Client { sub, hand: r.hand, window: r.window, asking: false, tty: r.tty.clone(), used: Instant::now(), dec, ascii: r.ascii, pane, prev: Vec::new(), cursor: None, title: String::new(), shader: r.shader, other_shader: r.other_shader, pictures: r.pictures, logos: Default::default(), pics: Vec::new(), floats: None, pixels: false, hover: false, win, facts, sent: Vec::new(), drew: None });
                self.ask_whose(sid);
                self.take_window(sid);
                self.clients += 1;
                // Tabs of runs that began before he came are not a place for him.
                // Nor is that of the phantom, which ph itself has opened: he comes to it, and has a tab to go to.
                let first = std::mem::take(&mut self.lead.first);
                if pane.is_none() && (0..self.tabs.len()).all(|t| self.of_runs(t) || first && self.lead_tab() == Some(t)) {
                    let _ = self.open(None, Dir::H, "", Vec::new(), &r.cwd, &[]); // a first tab, where ph was run
                    if let Some(lead) = self.lead() {
                        self.focus_pane(lead);
                    }
                }
                // What is not set up outside ph (setup.rs) must not stay unseen.
                let app = || self.notify.no_app().then(|| ("notifications".into(), "they are on, but the app that shows them is missing; run ph setup".into()));
                let unread = if pane.is_none() { std::mem::take(&mut self.unread).join("; ") } else { String::new() };
                let unread = Some(("ph".to_string(), unread)).filter(|u| !u.1.is_empty());
                if let Some((key, text)) = unread.or(r.hint.clone()).or_else(app).filter(|_| pane.is_none()) {
                    self.notice = Some((key, text, Instant::now() + Duration::from_secs(10)));
                }
                if r.other_shader && pane.is_none() {
                    self.shader_note();
                }
                self.term_focus = true;
                self.check_power();
                self.mark_seen();
                return None;
            }
            "swap-pane" => match need(target).and_then(|id| self.swap_pane(id, r.dir == "back").map_err(Reply::err)) {
                Ok(()) => Reply::ok(),
                Err(e) => e,
            },
            "move-pane" => match need(target) {
                Ok(id) => {
                    let dir = if r.dir == "v" { Dir::V } else { Dir::H };
                    let was = self.view();
                    // A quick prompt's agent or a page leaves the popup or its pane first.
                    let out = self.leaves() == Some(id) || self.under(id) != id;
                    if out {
                        if let Err(e) = self.joins(id, r.tab, dir) {
                            return Some(Reply::err(e));
                        }
                        self.take_out(id, None);
                    }
                    match if out && r.tab == 0 { Ok(()) } else { self.move_pane(id, r.tab, dir) } {
                        Ok(()) => {
                            if aside || r.no_focus {
                                self.view_again(was, id);
                            }
                            Reply::text(self.tab_of(id).map_or(String::new(), |t| self.number_of(t).to_string()))
                        }
                        Err(e) => Reply::err(e),
                    }
                }
                Err(e) => e,
            },
            "move-focus" => match need(target) {
                // `ph move left` from an editor at its edge: focus the pane
                // next to the asking one, wrapping as the keys do.
                Ok(id) if self.focus() == Some(id) && r.dir.bytes().next().is_some_and(|d| self.move_to_side(id, d.to_ascii_uppercase())) => Reply::text("overview".into()),
                Ok(id) => match r.dir.as_bytes().first().and_then(|d| self.neighbour(id, d.to_ascii_uppercase())) {
                    Some(to) => {
                        self.trail.step = true;
                        self.focus_pane(to);
                        Reply::text(self.panes[&to].name.clone())
                    }
                    None => Reply::err("no pane that way"),
                },
                Err(e) => e,
            },
            // `ph hide` and `ph show`: `panes`, all of them or none.
            "hide" | "show" => {
                let ids: Result<Vec<PaneId>, String> = r.panes.iter().map(|n| self.pane_by_name(n).ok_or_else(|| format!("no such pane {n}"))).collect();
                let done = ids.and_then(|ids| if r.op == "hide" { self.hide(&ids) } else { ids.into_iter().try_for_each(|id| self.unhide(id)) });
                done.map_or_else(Reply::err, |_| Reply::ok())
            }
            "move-tab" => match self.move_tab(r.tab, r.to) {
                Ok(()) => Reply::ok(),
                Err(e) => Reply::err(e),
            },
            "layout" if r.tab < 1 || r.tab > self.numbered() as i64 => Reply::err(self.no_tab()),
            "layout" => self.arrange(r.tab as usize - 1, if r.text.is_empty() { "next" } else { &r.text }).map_or_else(Reply::err, |n| Reply::text(n.into())),
            "rename-tab" => {
                if r.tab < 1 || r.tab > self.numbered() as i64 {
                    Reply::err(self.no_tab())
                } else {
                    self.rename_tab(r.tab as usize - 1, &r.name);
                    Reply::ok()
                }
            }
            "read" => match need(target) {
                Ok(id) => {
                    if !r.claims && self.lead().is_some_and(|l| self.panes[&l].name == r.from) {
                        self.phantom_read(id);
                    }
                    Reply::text(self.panes[&id].text(r.history))
                }
                Err(e) => e,
            },
            // `ph set`: with `argv` (glow=high, pin=/path) change those and say what each does, else
            // every setting, for a person or with `a` = 1 as JSON.
            "set" => match if r.argv.is_empty() { Ok(if r.a == 1 { self.settings_json().to_string() } else { self.list_settings() }) } else { self.set(&r.argv) } {
                Ok(said) => Reply::text(said),
                Err(e) => Reply::err(e),
            },
            // `ph look`: who draws now, and when the lights rest.
            "look" => {
                let look = self.fx.look;
                let other = self.ui.iter().any(|c| c.other_shader);
                let staging = self.staging;
                let fix = if staging { "ph --dev opens a window with the staging one" } else { "Run ph setup --shader, reload Ghostty's config (cmd+shift+,) and open a new window" };
                let by = match (self.ui.iter().any(|c| c.draws(true)), look.on(look::SHADER)) {
                    _ if self.ui.is_empty() => "no window is attached",
                    (true, true) if other => &format!("Ghostty's shader draws it, but not in every window: one has the shader of another ph. {fix}"),
                    (true, true) => "Ghostty's shader draws it",
                    (true, false) => "cells draw it: the shader is off",
                    _ if other => &format!("cells draw it: this window has the shader of another ph. {fix}"),
                    _ => "cells draw it: the shader is not loaded in this terminal (ph setup --ghostty)",
                };
                let rests = match look.choice(look::COLOURS) {
                    "auto" if self.fx.power() == Some(true) => "auto: on mains power, so all lights rest a minute after your last key\n",
                    "auto" => "auto: on battery, so all lights rest 5 s after your last key\n",
                    _ => "",
                };
                // Which shader, so that he can tell it from the real ph's.
                let which = if staging { format!("\nstaging shader: {}", crate::fx::shader_id()) } else { String::new() };
                Reply::text(format!("{rests}now: {by}{which}"))
            }
            // `ph keys` in all its forms: what the prefix is.
            "keys" => Reply::text(format!("C-{}", self.leader)),
            // `ph phantom`: to the phantom and back.
            // Only whether they may (asks.rs): the command itself brings the notes.
            "phantom" if r.text == "restore" => Reply::text(String::new()),
            "phantom" if r.text.starts_with("backup-") => self.backup(&r).map_or_else(Reply::err, Reply::text),
            "phantom" => match self.go_lead() {
                Ok(said) => Reply::text(said),
                Err(e) => Reply::err(e),
            },
            // `ph awake`: `text` is on, off or working, or nothing to only say which it is.
            "awake" => match self.change_awake(&r.text) {
                Ok(said) => Reply::text(said.into()),
                Err(e) => Reply::err(e),
            },
            // `ph notify`: the mode, how many went today and where the log is.
            "notify" => Reply::text(self.notify.how().to_string()),
            // `ph auto`: `text` is what to do, as JSON (auto/cli.rs).
            "auto" => match self.request_auto(&r.text) {
                Ok(v) => Reply::text(v.to_string()),
                Err(e) => Reply::err(e),
            },
            "clicked" => {
                self.notify.clicked(&r.text);
                Reply::ok()
            }
            "version" => Reply::ok(),
            "get-buffer" => Reply { ok: true, text: self.buffer.clone(), ..Default::default() },
            "kill-server" => {
                // Stop on purpose: forget the layout so the next start is empty.
                self.end_runs("ph was stopped with ph kill-server");
                let _ = std::fs::remove_file(&self.cfg.state_path);
                self.notify.forget();
                self.handle(Msg::Shutdown);
                Reply::ok()
            }
            // Stop as on SIGTERM, and have the attached clients come back. `text`: what `from` is told then.
            "restart" if !r.text.is_empty() && !self.leave_line(&r.from, &r.text) => Reply::err("cannot write working.jsonl, which keeps the text of --then; ph goes on"),
            "restart" => {
                (self.unsaved, self.worked) = (None, None); // he asks for it, and has seen what is gone
                // Also in the last second, which ph has not looked at yet.
                for id in self.panes.values().filter(|p| p.learn_due.is_some()).map(|p| p.id).collect::<Vec<_>>() {
                    self.learn(id);
                }
                self.save();
                self.restarting = true;
                self.handle(Msg::Shutdown);
                Reply::ok()
            }
            other => Reply::err(format!("unknown op {other}")),
        };
        // Only what was done uses it: a popup refused because one is open does not.
        if moves && rep.ok {
            self.panes.values_mut().filter(|p| p.name == r.from).for_each(|p| p.keyed = false);
        }
        Some(rep)
    }

    /// Send bytes to a pane's program, as if they were typed: by `he`, or by another pane. `hand`: it is the keyboard itself.
    pub(super) fn type_into(&mut self, id: PaneId, he: bool, hand: bool, bytes: impl FnOnce(&Pane) -> Vec<u8>) -> Reply {
        let no_line = !hand && self.no_line(id);
        let Some(p) = self.panes.get_mut(&id) else { return Reply::err("no pane") };
        if !p.exit.is_empty() {
            return Reply::err(format!("the program in {} has ended ({}); nothing reads what is typed", p.name, p.exit));
        }
        if p.unopened {
            return Reply::err(p.not_open());
        }
        if p.adds {
            return Reply::err("only the keyboard answers there: it asks the person");
        }
        if !hand && let Some(why) = p.keyboard_only() {
            return Reply::err(why);
        }
        if no_line {
            return Reply::err(format!("{} has no line to type in on its screen, so it may be asking the host user something, and only their keyboard types there", p.name));
        }
        let bytes = bytes(p);
        if let Some(why) = p.input.full(bytes.len()) {
            return Reply::err(format!("{} has no room for it: {why}", p.name));
        }
        p.quit = false; // it may start another agent
        p.hand = if hand { Some(Instant::now()) } else { p.hand };
        p.asked = Some(Instant::now());
        let first = p.runs_again(&bytes, hand);
        // Enter, as either kind of terminal sends it: something was asked.
        let enter = bytes.contains(&b'\r') || bytes == b"\x1b[13u";
        // Before it is sent, or what the program writes at it could be older.
        p.entered = if enter { Some(std::time::SystemTime::now()) } else { p.entered };
        p.input.send(bytes);
        self.typed_in(id, enter, he);
        if first {
            self.save();
        }
        Reply::ok()
    }

    /// Its own shell is in front, so what is typed is a command.
    fn at_shell(&self, p: &Pane) -> bool {
        pty::foreground(p.master.as_raw_fd()) == Some(p.pid) && (is_shell(&p.argv) || p.argv == self.cfg.default_argv)
    }

    pub(super) fn name_of(&self, id: Option<PaneId>) -> String {
        id.and_then(|id| self.panes.get(&id)).map(|p| p.name.clone()).unwrap_or_default()
    }

    fn no_tab(&self) -> String {
        match self.numbered() {
            0 => "there is no tab".into(),
            n => format!("tabs are numbered 1 to {n}"),
        }
    }

    /// The panes of tab `tab` (1-based), none if there is no such tab.
    pub(super) fn tab_panes(&self, tab: i64) -> Vec<PaneId> {
        let mut ids = Vec::new();
        if let Some(t) = usize::try_from(tab - 1).ok().filter(|i| *i < self.numbered()).and_then(|i| self.tabs.get(i)) {
            t.root.leaves(&mut ids);
        }
        // A page first, or it takes the place of the pane under it.
        ids.into_iter().flat_map(|id| self.page_on(id).into_iter().chain([id])).collect()
    }

    /// What he looks at: the pane in front, and of every tab the one in front
    /// there and whether it is zoomed or has the whole window.
    pub(super) fn view(&self) -> View {
        (self.front(), self.tabs.iter().map(|t| (t.active, t.zoom, t.full)).collect())
    }

    /// After an agent changed the layout about pane `new`: he looks at what he
    /// did before.
    pub(super) fn view_again(&mut self, (front, tabs): View, new: PaneId) {
        for (active, zoom, full) in tabs.into_iter().filter(|t| t.0 != new) {
            if let Some(t) = self.tab_of(active).map(|ti| &mut self.tabs[ti]) {
                (t.active, t.zoom, t.full) = (active, zoom, full);
            }
        }
        self.cur = front.and_then(|f| self.tab_of(f)).unwrap_or(self.cur);
        self.relayout();
        self.mark_seen();
    }

    /// `ph zoom`: `on`, `full`, `off`, or empty for the other of on and off. It is in front in its tab
    /// then, and that tab stays where it is.
    pub(super) fn zoom(&mut self, id: PaneId, to: &str) -> Result<(), String> {
        if self.leaves() == Some(id) && self.zoom_page(to) {
            return Ok(());
        }
        let id = self.under(id);
        let ti = self.tab_of(id).ok_or("the popup cannot be zoomed")?;
        let page = self.page_on(id);
        let t = &mut self.tabs[ti];
        if matches!(t.root, layout::Node::Leaf(_)) && page.is_none() && t.zoom != Some(id) && to != "full" {
            return Err("it is alone in its tab, and has all of it".into());
        }
        let on = if to.is_empty() { t.zoom != Some(id) } else { to != "off" };
        if on {
            (t.active, t.zoom, t.full) = (id, Some(id), to == "full");
        } else {
            t.zoom = t.zoom.filter(|z| *z != id);
            // He wants it there, however narrow.
            page.and_then(|p| self.panes.get_mut(&p)?.over.as_mut()).into_iter().for_each(|o| o.kept = true);
        }
        self.relayout();
        self.mark_seen();
        Ok(())
    }

    // ---- snapshot ----

    fn snapshot(&self, check_redraw: bool) -> serde_json::Value {
        use serde_json::json;
        let rank_old = |m: &str| match m {
            "working" => 1,
            "done" => 2,
            "error" => 3,
            "blocked" => 4,
            _ => 0,
        };
        let of = |p: &Pane, r: Rect, b: Rect, fg: &Fg, shown: State| {
            let title = String::from_utf8_lossy(p.term.title().unwrap_or(b"")).into_owned();
            let mut v = json!({
                "name": p.name, "x": r.x, "y": r.y, "w": r.w, "h": r.h, "box": [b.x, b.y, b.w, b.h], "shell": self.at_shell(p),
                "term_w": p.term.cols().unwrap_or(0), "term_h": p.term.rows().unwrap_or(0),
                "title": title, "state": p.state, "kind": p.kind, "unseen": p.unseen,
                "text": p.text(false),
                "cursor": format!("{},{}", p.term.cursor_x().unwrap_or(0), p.term.cursor_y().unwrap_or(0)),
                "argv": p.argv, "pid": p.pid, "exit": p.exit, "mode": if p.copy.is_some() { "copy" } else { "" },
                "scroll": p.back().map(|(n, of)| format!("{n}/{of}")).unwrap_or_default(),
                "shown": shown, "waiting_since": self.waits_since(p).map(|w| index::now() - (clock::epoch() - w.0)), "prog": fg.prog, "cwd": fg.cwd, "msg": p.msg, "needs": p.needs, "yes": if p.needs.is_empty() { "" } else { &p.either[0] }, "no": if p.needs.is_empty() { "" } else { &p.either[1] }, "why_done": p.proof, "to_try": p.to_try, "about": p.about, "children": children::json(p),
                "session": p.session(),
                "temporary": p.temp.as_ref().map(|t| t.key.clone()).unwrap_or_default(), "project": self.project_of(p),
                // The phantom's pane may be closed, and is another one when it is opened again.
                "parent": self.panes.get(&p.by).map(|p| p.name.as_str()).or(p.env.get(crate::told::STARTED_BY).map(String::as_str).filter(|n| *n == crate::client::PHANTOM)).unwrap_or_default(), "level": p.env.get(crate::told::LEVEL).map_or("", |l| l), "auto": p.auto, "over": self.name_of(p.over.as_ref().map(|o| o.on)),
            });
            if check_redraw {
                v["redraw"] = json!(screen::redraw_check(&p.term));
            }
            v
        };
        let mut tabs = Vec::new();
        let focus = self.focus().and_then(|f| self.panes.get(&f)).map(|p| p.name.clone()).unwrap_or_default();
        for (ti, t) in self.tabs.iter().enumerate() {
            let (rs, bs) = (self.rects(ti), self.tab_boxes(ti));
            let mut ids = Vec::new();
            t.root.leaves(&mut ids);
            let mut mark = "";
            let mut roll = State::None;
            let mut panes = Vec::new();
            for id in ids {
                let Some(p) = self.panes.get(&id) else { continue };
                let r = rs.get(&id).copied().unwrap_or_default();
                let b = if t.zoom == Some(id) { self.zoom_box(id) } else { bs.get(&id).copied().unwrap_or_default() };
                let m = if p.state == State::Blocked {
                    "blocked"
                } else if p.unseen {
                    p.state.word()
                } else if p.state == State::Working {
                    "working"
                } else {
                    ""
                };
                if rank_old(m) > rank_old(mark) {
                    mark = m;
                }
                let fg = self.fg_info(p);
                let shown = Self::shown(p, &fg);
                roll = roll.min(shown);
                panes.push(of(p, r, b, &fg, shown));
                if let Some(q) = self.page_on(id).and_then(|q| self.panes.get(&q)) {
                    let fg = self.fg_info(q);
                    panes.push(of(q, r, b, &fg, Self::shown(q, &fg)));
                }
            }
            let zoom = t.zoom.and_then(|z| self.panes.get(&z)).map(|p| p.name.clone()).unwrap_or_default();
            tabs.push(json!({"active": ti == self.cur, "mark": mark, "shown": roll, "name": t.name, "panes": panes, "zoom": zoom, "full": t.full, "phantom": self.lead_tab() == Some(ti), "hidden": t.hidden}));
        }
        let area = self.area();
        let mut s = json!({
            "cols": self.ui_cols, "rows": self.ui_rows, "area": [area.y, area.y + area.h], "focus": focus, "clients": self.clients, "pictures": self.ui.iter().any(|c| c.pictures),
            "subs": self.subs.len(), "drops": self.drops, "unhandled": self.unhandled, "tabs": tabs,
            "looking": self.clients > 0 && self.term_focus, "awake": self.is_awake(), "waits": self.waits.len(), "feeds": self.feed_names(), "asks": self.asks_known(),
        });
        // The overview: the columns of the sidebar, and what is selected in it
        // and in the popup while they have the keys, and which list that popup has.
        let at = |on: bool| self.list_at().filter(|_| on).and_then(|id| self.list_name(id));
        s["view"] = json!(self.list.as_ref().map(|l| l.what.title(true)));
        (s["side"], s["side_at"], s["list_at"]) = (json!(area.x), json!(at(self.side_keys.is_some() && self.list.is_none())), json!(at(self.list.is_some())));
        if let Some((p, b)) = self.popup_box().and_then(|(id, b)| Some((self.panes.get(&id)?, b))) {
            let fg = self.fg_info(p);
            s["popup"] = of(p, layout::inner(b, self.pad()), b, &fg, Self::shown(p, &fg));
        }
        // The rows of feeds that he has not gone to.
        s["unopened"] = self.panes.values().filter(|p| p.unopened).map(|p| (p, self.fg_info(p))).map(|(p, fg)| of(p, Rect::default(), Rect::default(), &fg, Self::shown(p, &fg))).collect();
        s["waiting"] = self.waiting_json();
        s["held"] = self.held_json();
        s["runs"] = json!(self.auto_needs());
        s["since"] = json!(self.latest()); // to wait from here
        if let Some((needs, since)) = self.mac_needs() {
            s["mac"] = json!({"needs": needs, "since": since});
        }
        let stuck = self.stuck();
        if !stuck.is_empty() {
            s["stuck"] = json!(stuck);
        }
        s["forced"] = json!(crate::disk::FORCED.load(std::sync::atomic::Ordering::Relaxed));
        if !self.save_err.is_empty() {
            s["save_error"] = json!(self.save_err);
        }
        s
    }
}

// Drawing for the attached clients: when a frame goes out, to whom, and what
// is on it. Not here: how a box, the tab bar or a row diff is drawn (draw.rs),
// or anything that changes a pane or the layout.
use super::Core;
use super::keys::Drag;
use super::list;
use super::pane::{Fg, Pane};
use crate::state::State;
use crate::draw::{self, Brush, Cursor, Grid};
use crate::fx::{self, SIDE};
use crate::input::Decoder;
use crate::layout::{self, PaneId};
use crate::look;
use crate::marks::Mark;
use crate::pictures;
use crate::proto::{Facts, frame};
use crate::rows;
use crate::stream::Sub;
use crate::vt::Mode;
use std::collections::BTreeMap;
use crate::clock::Instant;
use std::time::Duration;

/// Over this many bytes not yet read by a client, frames wait: the client
/// gets one fresh frame when it catches up instead of every one in between.
pub(super) const CLIENT_BEHIND: usize = 256 << 10;
/// The shortest time between two frames sent: 125 a second, more than a
/// screen shows, and short enough not to be felt.
pub(super) const FRAME: Duration = Duration::from_millis(8);
/// In cells the mark of a working agent makes a turn in 0.8 s.
const SPIN: Duration = Duration::from_millis(200);
/// How often the power source is looked at.
const POWER: Duration = Duration::from_secs(30);
/// How often the panes on screen are looked at again for what runs in front.
/// A program that comes later than ph looks after output (LEARN_AFTER), and
/// prints nothing, is seen this way. Not the job's process group, which an
/// exec keeps: `sh later.sh` that execs tail is the same job.
const FRONT: Duration = Duration::from_secs(1);
/// And what fades or slides in cells does so in steps of this.
const STEP: Duration = Duration::from_millis(33);
/// A window with the shader that he is not in gets a frame at most this often:
/// each makes its Ghostty draw the whole window, and he is looking elsewhere.
const BEHIND: Duration = Duration::from_millis(250);
/// Over this many unread bytes a client gets no ticks: what moves skips to its
/// end instead of piling up.
const TICK_BEHIND: usize = 4 << 10;

pub(super) const MOVING: Duration = Duration::from_millis(look::MOVE as u64);

/// How a frame starts (`draw::diff`).
const SYNC: &[u8] = b"\x1b[?2026h";

/// An attached client: the daemon draws the whole screen for it and it only
/// writes what it gets. With `pane` set it is "attach to one pane": that
/// pane's own output passed straight through, no chrome.
pub(super) struct Client {
    pub(super) sub: Sub,
    /// Its terminal device if that is Ghostty, else empty, and when he last did
    /// something in it or came to it: a click raises the last one.
    pub(super) tty: String,
    /// It is in a window of a terminal app, so its keys are the host user's (proc::window, proc::signed).
    pub(super) hand: bool,
    /// The program that shows it, while it is not known whether it is one, and whether macOS is being asked now.
    pub(super) window: i32,
    pub(super) asking: bool,
    pub(super) used: Instant,
    pub(super) dec: Decoder,
    pub(super) ascii: bool,
    pub(super) pane: Option<PaneId>,
    pub(super) prev: Grid,
    pub(super) cursor: Option<Cursor>,
    /// The window title last sent.
    pub(super) title: String,
    /// Its terminal is Ghostty with our shader, outside tmux.
    pub(super) shader: bool,
    /// It has the shader of another ph, so it is drawn in cells.
    pub(super) other_shader: bool,
    /// It shows pictures, and the logos it has, for which size of a cell and
    /// which colour of the line under the tabs.
    pub(super) pictures: bool,
    pub(super) logos: ((u32, u32), look::Rgb, Vec<Mark>),
    /// The programs' pictures it has, the one shown longest ago first.
    pub(super) pics: Vec<Has>,
    /// What floats, as it has it: its number and where, in pixels.
    pub(super) floats: Option<(u32, i32, i32)>,
    /// Its terminal says where the mouse is in pixels.
    pub(super) pixels: bool,
    /// It says where the mouse is with no button down.
    pub(super) hover: bool,
    /// Its own window, and the numbers last sent to it for the shader.
    pub(super) win: fx::Win,
    /// What its terminal said about itself, for when it is the one in use again.
    pub(super) facts: Facts,
    pub(super) sent: Vec<u32>,
    /// When it last got a frame.
    pub(super) drew: Option<Instant>,
}

/// A picture (pictures.rs) that a client's terminal has: our number, how many of
/// the bytes for it were sent, and how much of the terminal's memory it takes.
pub(super) struct Has {
    ours: u32,
    sent: usize,
    size: usize,
}

/// What a terminal is given to hold beyond the pictures on the screen. Ghostty
/// drops some by itself past 320 MB, and would not say so. It takes about twice of it.
/// What scrolls back into view is sent again, so this is a few screens.
const MOST_PICTURES: usize = 48 << 20;

impl Client {
    /// The pictures of a frame that its terminal lacks, to go before it, and what
    /// takes others away, to go after: those of no pane, and more than it is to hold.
    fn pictures(&mut self, g: &Grid, panes: &BTreeMap<PaneId, Pane>) -> (Vec<u8>, String) {
        let mut shown: Vec<u32> = Vec::new();
        for n in g.iter().flat_map(|r| r.iter()).filter_map(pictures::drawn) {
            if shown.last() != Some(&n) && !shown.contains(&n) {
                shown.push(n);
            }
        }
        let all = || panes.values().flat_map(|p| &p.pics.all);
        let (mut new, mut gone) = (Vec::new(), String::new());
        for p in all().filter(|p| shown.contains(&p.ours)) {
            let had = self.pics.iter().position(|h| h.ours == p.ours).map(|i| self.pics.remove(i));
            new.extend_from_slice(p.rest(had.map_or(0, |h| h.sent)));
            self.pics.push(Has { ours: p.ours, sent: p.ready(), size: p.size });
        }
        let mut sum: usize = self.pics.iter().map(|h| h.size).sum();
        self.pics.retain(|h| {
            let keep = shown.contains(&h.ours) || (sum <= MOST_PICTURES && all().any(|p| p.ours == h.ours));
            if !keep {
                sum -= h.size;
                gone += &pictures::delete(h.ours);
            }
            keep
        });
        (new, gone)
    }

    /// Draws the whole window, and whether with the shader.
    pub(super) fn draws(&self, shader: bool) -> bool {
        self.pane.is_none() && self.shader == shader
    }
}

impl Core {
    // ---- drawing ----

    /// The state the owner sees for a pane (ADR-003). Done becomes idle
    /// once seen. With no report, a known agent is unknown (never idle)
    /// and anything else, a shell or an editor, is none: no mark at all.
    pub(super) fn shown(p: &Pane, fg: &Fg) -> State {
        match p.state {
            State::Done if !p.unseen => State::Idle,
            State::None if fg.agent.is_some() => State::Unknown,
            state => state,
        }
    }

    /// Draw for every attached client what changed since its last frame.
    /// A client still busy with earlier frames is skipped and gets one
    /// fresh frame when it catches up.
    pub(super) fn render(&mut self) {
        // Its panes close, but the windows keep their last picture and stay.
        if self.restarting {
            self.dirty = false;
            return;
        }
        if self.ui.is_empty() {
            (self.bell, self.clip) = (false, None); // nobody to ring or copy for
            self.panes.values_mut().for_each(|p| p.drawn = None);
            (self.kept, self.over) = Default::default();
            return;
        }
        // The first change after a pause is drawn at once, so typing is not
        // held back. Under a flood a frame goes out at most every FRAME, or
        // the program would wait for screens nobody can see.
        if !self.dirty || self.drawn.is_some_and(|t| t.elapsed() < FRAME) {
            self.tick_shader();
            return;
        }
        if self.tabs.is_empty() {
            // The last pane closed: like tmux, the clients leave.
            let ids: Vec<u64> = self.ui.iter().filter(|c| c.pane.is_none()).map(|c| c.sub.id).collect();
            for id in ids {
                self.client_gone(id);
            }
        }
        self.dirty = false;
        let ready: Vec<usize> = (0..self.ui.len()).filter(|&i| self.ui[i].pane.is_none()).collect();
        if ready.iter().any(|&i| self.ui[i].sub.queued() > CLIENT_BEHIND) {
            self.dirty = true;
        }
        let mut ready: Vec<usize> = ready.into_iter().filter(|&i| self.ui[i].sub.queued() <= CLIENT_BEHIND).collect();
        let watched = self.watched();
        ready.retain(|&i| {
            let c = &self.ui[i];
            let next = c.drew.filter(|_| self.shader_on(i) && watched != Some(c.sub.id)).map(|t| t + BEHIND).filter(|t| *t > Instant::now());
            self.behind_due = self.behind_due.into_iter().chain(next).min();
            next.is_none()
        });
        if ready.is_empty() {
            return;
        }
        // Taken only now: a client that is behind gets them when it catches up.
        let bell = std::mem::take(&mut self.bell);
        // Copied text goes to the clipboard of the machine the owner sits
        // at, through his terminal (OSC 52), which also works over ssh where
        // pbcopy would fill the far machine's. Ghostty allows these writes
        // by default (clipboard-write = allow).
        let clip = self.clip.take().map(|t| {
            use base64::Engine;
            format!("\x1b]52;c;{}\x1b\\", base64::engine::general_purpose::STANDARD.encode(t))
        });
        self.look_up(|p| p.fg.is_none());
        self.read_front();
        let mut frames: [Option<(Grid, Cursor)>; 4] = Default::default();
        let mut dropped = Vec::new();
        for i in ready {
            let (ascii, shader) = (self.ui[i].ascii, self.shader_on(i));
            let kind = kind(ascii, shader);
            if frames[kind].is_none() {
                frames[kind] = Some(self.compose(ascii, shader));
            }
            let Some((g, c)) = &frames[kind] else { continue };
            let shown = self.float_shows(c) && self.ui.iter().filter(|c| c.pane.is_none()).all(|c| c.pictures && c.win.cell.0 > 0 && c.win.cell.1 > 0);
            self.float.iter_mut().for_each(|f| f.shown = shown);
            // A tab can have the name of a folder, and that any character.
            let title = draw::plain(&format!("ph · {}", self.tab_title));
            let (lead, held) = (look::THEME[0], self.held().is_some());
            let cl = &mut self.ui[i];
            let fitted;
            let own = (cl.win.cols, cl.win.rows);
            let g = if own == (self.ui_cols, self.ui_rows) {
                g
            } else {
                fitted = draw::fit(g, own.0, own.1);
                &fitted
            };
            let mut logos = Vec::new();
            let pictures = cl.pictures && cl.win.cell.0 > 0 && cl.win.cell.1 > 0;
            let mut bytes = draw::diff(&cl.prev, g, cl.cursor.as_ref(), c, shader, lead, pictures.then_some(&mut logos));
            let cells = !bytes.is_empty();
            let numbers = if shader { self.fx.bytes(&mut cl.sent, cl.win, watched == Some(cl.sub.id)) } else { Vec::new() };
            if !numbers.is_empty() {
                // In the same synchronised update, so cells and numbers land together.
                let end = if cells { bytes.split_off(SYNC.len()) } else { b"\x1b[?2026l".to_vec() };
                bytes = [SYNC, &numbers, &end].concat();
            }
            // A logo goes out once, before the first frame that shows it.
            let line = draw::quiet(lead);
            if (cl.logos.0, cl.logos.1) != (cl.win.cell, line) {
                cl.logos = (cl.win.cell, line, Vec::new());
            }
            for m in logos {
                if !cl.logos.2.contains(&m) {
                    bytes = [self.logos.upload(m, draw::logo_ink(m), cl.win.cell, line), bytes].concat();
                    cl.logos.2.push(m);
                }
            }
            if pictures && (!cl.pics.is_empty() || self.panes.values().any(|p| !p.pics.all.is_empty())) {
                let (new, gone) = cl.pictures(g, &self.panes);
                bytes = [new, bytes, gone.into_bytes()].concat();
            }
            if pictures {
                let (before, after) = cl.float(self.float.as_ref());
                bytes = [before.into_bytes(), bytes, after.into_bytes()].concat();
            }
            // Only while a program in front asks for it: what needs no more than a
            // cell stays as it always was. 1006 brings the cells back.
            let fine = pictures && self.panes.values().any(|p| p.drawn.is_some() && p.term.mode(Mode::MOUSE_PIXELS).unwrap_or(false));
            if fine != cl.pixels {
                cl.pixels = fine;
                bytes.extend_from_slice(if fine { b"\x1b[?1016h" } else { b"\x1b[?1016l\x1b[?1006h" });
            }
            // Where the pointer is with no button down it says only while he picks a tab for a pane,
            // or a program in front asks for it. Without that it is as it was, by the clicks and
            // drags of 1002, which the end of 1003 ends too.
            let hover = held || self.panes.values().any(|p| p.drawn.is_some() && p.term.mode(Mode::MOUSE_ANY).unwrap_or(false));
            if hover != cl.hover {
                cl.hover = hover;
                bytes.extend_from_slice(if hover { b"\x1b[?1003h" } else { b"\x1b[?1003l\x1b[?1002h" });
            }
            // The window title names the tab in front; ST, not BEL, ends it.
            if cl.title != title {
                bytes.extend_from_slice(format!("\x1b]2;{title}\x1b\\").as_bytes());
                cl.title = title;
            }
            if bell {
                bytes.push(7);
            }
            if let Some(c) = &clip {
                bytes.extend_from_slice(c.as_bytes());
            }
            if bytes.is_empty() {
                continue;
            }
            if !cl.sub.push(&frame(b'O', &bytes)) {
                dropped.push(cl.sub.id);
            }
            cl.drew = Some(Instant::now());
            // Only a frame with something in it starts the wait: a key makes
            // an empty one before its echo comes, which must not hold the
            // echo back. Nor may one with nothing but numbers.
            if cells {
                self.drawn = Some(Instant::now());
            }
            cl.prev = g.clone();
            cl.cursor = Some(Cursor { ..*c });
        }
        (self.pressed, self.row.rolled) = (None, false);
        for (kept, _) in self.kept.iter_mut().zip(&frames).filter(|(_, f)| f.is_none()) {
            *kept = None; // no client of this kind is left, or none was ready
        }
        for (over, _) in self.over.iter_mut().zip(&frames).filter(|(_, f)| f.is_none()) {
            *over = Default::default();
        }
        self.drop_subs(dropped);
        // Asking the system about a pane's processes takes longer than the
        // rest of an echo, and hardly ever says anything new. So the frame
        // goes out first, and another one follows if it did. Not at once:
        // while we ask, the client's write to its terminal is held up, often
        // by 0.1 ms.
        if self.panes.values().any(|p| p.fg_old) {
            self.look_due.get_or_insert(Instant::now() + FRAME);
        }
    }

    /// Read what changed in the panes on screen. Those of other tabs keep
    /// nothing for drawing, which is most of what 22 quiet panes would hold,
    /// and are read whole when their tab comes to the front.
    fn read_front(&mut self) {
        self.see_to_cards();
        let mut front = self.tabs.get(self.cur).map(|_| self.boxes(self.cur)).unwrap_or_default();
        front.extend(self.popup_box());
        front.extend(self.list.as_ref().and_then(|_| self.list_at()).map(|at| (at, Default::default()))); // seen beside the list
        // First what goes, so that what comes can take its place.
        for p in self.panes.values_mut().filter(|p| !front.contains_key(&p.id)) {
            if p.seen.borrow().held.is_none() {
                p.drawn = None; // held, it is the last whole frame, and there is no other
            }
        }
        for id in front.keys() {
            if let Some(p) = self.panes.get_mut(id) {
                p.read();
            }
        }
    }

    /// Look up what runs in front in some panes; whether it is news. Only
    /// panes that printed are asked, since 22 of them cost more than a frame.
    pub(super) fn look_up(&mut self, which: impl Fn(&Pane) -> bool) -> bool {
        let found: Vec<(PaneId, Fg)> = self.panes.values().filter(|p| which(p)).map(|p| (p.id, self.fg_info(p))).collect();
        let mut news = false;
        for (id, fg) in found {
            if let Some(p) = self.panes.get_mut(&id) {
                news |= p.fg.as_ref() != Some(&fg);
                (p.fg, p.fg_old) = (Some(fg), false);
            }
            self.place_agent(id);
        }
        news
    }

    /// Whether this client gets the numbers now: its terminal can show them,
    /// and the owner has not switched the shader off.
    fn shader_on(&self, i: usize) -> bool {
        self.ui[i].shader && self.fx.look.on(look::SHADER)
    }

    /// The window he is in, if he is in one of ours. Only there does anything
    /// move: each tick makes a Ghostty draw all of its window anew, and a second
    /// one, often behind the first, cost as much as the one he looks at.
    pub(super) fn watched(&self) -> Option<u64> {
        self.ui.iter().filter(|_| self.term_focus).filter(|c| c.pane.is_none()).max_by_key(|c| c.used).map(|c| c.sub.id)
    }

    /// Something moves: tell the shaders the time. No cell changes, and it
    /// never makes a frame wait.
    fn tick_shader(&mut self) {
        if self.shader_due().is_none_or(|t| t > Instant::now()) {
            return;
        }
        let moving = !self.fx.settled();
        self.fx.advance();
        let mut behind = false;
        let watched = self.watched();
        for c in self.ui.iter_mut().filter(|c| c.draws(true) && watched == Some(c.sub.id)) {
            if c.sub.queued() > TICK_BEHIND {
                behind = true;
                continue;
            }
            let b = self.fx.bytes(&mut c.sent, c.win, true);
            if !b.is_empty() {
                c.sub.push(&frame(b'O', &b));
            }
        }
        // One that missed the last tick would stay half way: it gets a frame.
        self.dirty |= behind && moving && self.fx.settled();
    }

    pub(super) fn shader_due(&self) -> Option<Instant> {
        if (0..self.ui.len()).any(|i| self.ui[i].draws(true) && self.shader_on(i)) { self.fx.due() } else { None }
    }

    /// When to look at the panes on screen again (FRONT).
    pub(super) fn front_due(&self) -> Option<Instant> {
        self.ui.iter().any(|c| c.pane.is_none()).then(|| self.front_seen + FRONT)
    }

    /// Look at the panes on screen again; a frame follows only if one changed.
    pub(super) fn check_front(&mut self) {
        self.front_seen = Instant::now();
        let mut front = self.tabs.get(self.cur).map(|_| self.boxes(self.cur)).unwrap_or_default();
        front.extend(self.popup_box());
        self.dirty |= self.look_up(|p| p.pid > 0 && front.contains_key(&p.id));
    }

    /// The status line shows the power, and with `colours=auto` it decides
    /// how soon the lights rest. It is asked when
    /// a window attaches, when the owner comes back to one, and this often while
    /// he is in it: macOS can tell us of a change only through a run loop, which
    /// the daemon does not have.
    pub(super) fn power_due(&self) -> Option<Instant> {
        (self.term_focus && self.ui.iter().any(|c| c.pane.is_none())).then(|| self.power_seen + POWER)
    }

    pub(super) fn check_power(&mut self) {
        let (was, now) = (self.fx.power(), crate::proc::mains());
        self.power_seen = Instant::now();
        if was == now {
            return;
        }
        self.fx.set_power(now);
        self.dirty = true;
        if was.is_some() && self.notice.is_none() && self.fx.look.choice(look::COLOURS) == "auto" {
            let (key, text) = if now == Some(true) { ("plugged in", "lights rest a minute after your last key") } else { ("on battery", "lights rest 5 s after your last key") };
            self.say(key, text.into());
        }
    }

    /// When the working mark of the clients drawn in cells turns on.
    pub(super) fn spin_due(&self) -> Option<Instant> {
        (self.cells_move() && self.working && self.term_focus && !self.fx.idle()).then(|| self.spun.1 + SPIN)
    }

    /// When cells that fade or slide take their next step.
    pub(super) fn step_due(&self) -> Option<Instant> {
        (self.cells_move() && (self.leave.is_some() || self.glide.is_some())).then(|| self.stepped + STEP)
    }

    fn cells_move(&self) -> bool {
        self.fx.look.on(look::MOTION) && (0..self.ui.len()).any(|i| self.ui[i].pane.is_none() && !self.shader_on(i))
    }

    /// In cells the light in front slides to another tab and fades over to
    /// another pane: where it was, and how far it has got.
    fn glide(&mut self, front: (Option<PaneId>, (i32, i32))) -> Option<(Option<PaneId>, (i32, i32), f32)> {
        if self.front != front {
            let was = std::mem::replace(&mut self.front, front);
            self.glide = (was.0.is_some() && self.fx.look.on(look::MOTION)).then(|| (was.0, was.1, Instant::now()));
        }
        let (pane, tab, since) = self.glide?;
        let u = look::ease(since.elapsed().as_secs_f64() / MOVING.as_secs_f64()) as f32;
        (u < 1.0).then_some((pane, tab, u))
    }

    /// Start the shader's scene afresh: nothing it shows was there before.
    pub(super) fn new_scene(&mut self) {
        self.fx = fx::Fx::new(self.fx.look, self.fx.power());
        self.ui.iter_mut().for_each(|c| c.sent.clear());
    }

    /// Change the look, for everyone at once.
    pub(super) fn set_look(&mut self, look: look::Look) {
        let was = std::mem::replace(&mut self.fx.look, look);
        if was.on(look::SHADER) != look.on(look::SHADER) {
            for c in self.ui.iter_mut().filter(|c| c.draws(true)) {
                if !c.sent.is_empty() {
                    c.sub.push(&frame(b'O', fx::RESET));
                }
                c.prev.clear(); // a program's colours from 16 on go out another way now
            }
            self.new_scene();
        }
        if [look::PAD, look::SIDEBAR, look::WIDTH].iter().any(|i| was.get(*i) != look.get(*i)) {
            self.relayout();
        }
    }

    fn compose(&mut self, ascii: bool, shader: bool) -> (Grid, Cursor) {
        self.load_autos();
        self.order_tabs();
        let brush = Brush { ascii, shader, look: self.fx.look, spin: if shader { 0 } else { self.spun.0 }, leader: self.leader };
        let (cols, rows) = (self.ui_cols, self.ui_rows);
        let mut top = draw::grid(cols, 1);
        let mut tabs = Vec::new();
        let unknown = Fg::default(); // never drawn: render() looked every pane up
        let mut counts = [(State::Blocked, "blocked", 0), (State::Blocked, draw::NEEDS_YOU, 0), (State::Error, "error", 0), (State::Done, "done", 0)];
        let mut working = 0;
        for (ti, t) in self.tabs.iter().enumerate() {
            let mut ids = Vec::new();
            t.root.leaves(&mut ids);
            let fgs = ids.iter().filter_map(|id| self.panes.get(id)).map(|p| (p, p.fg.as_ref().unwrap_or(&unknown)));
            let marks: Vec<draw::Agent> = fgs.map(|(p, fg)| (Self::shown(p, fg), agent_of(fg))).filter(|m| m.0 != State::None).collect();
            working += marks.iter().filter(|m| m.0 == State::Working).count();
            let (marks, more) = if brush.logos() { draw::few(marks) } else { (marks, 0) };
            let name = if t.hidden && ti == self.cur { self.called(t.active) } else { t.name.clone() };
            tabs.push(draw::TabView { more, name, marks, active: ti == self.cur, zoom: t.zoom.is_some(), hidden: t.hidden });
        }
        working += self.panes.values().filter(|p| p.unopened && Self::shown(p, &unknown) == State::Working).count();
        // The rows of the sidebar and of `ph waiting`, one by one: what waits is counted nowhere else.
        for i in self.waiting() {
            let what = self.counted_as(&i);
            counts.iter_mut().filter(|c| c.1 == what).for_each(|c| c.2 += 1);
        }
        self.tab_title = tabs.iter().find(|t| t.active).map(|t| t.name.clone()).unwrap_or_default();
        // The φ is the lead's tab. It calls him as well while the lead needs him and works on,
        // and when the Mac does, which is the lead's to see to.
        let needs = self.mac_needs().is_some() || self.lead().and_then(|id| self.panes.get(&id)).is_some_and(|p| p.state == State::Working && p.waits());
        let lead = self.lead_tab().and_then(|_| tabs.pop()).map(|t| (if needs { State::Blocked } else { draw::roll(&t) }, t.active));
        // Of the hidden ones only that in front is in the row.
        tabs.truncate(self.numbered() + tabs.get(self.cur).is_some_and(|t| t.hidden) as usize);
        let cur = self.cur.min(tabs.len());
        self.working = working > 0;
        // The tab in front comes into view when another one is, or the row is another one.
        let now = (cur, tabs.len(), cols);
        let show = self.row.last.take().or((self.row.shown != now).then_some(cur));
        let bar = draw::tab_bar(&mut top, &tabs, lead, self.prefix, (self.row.first, show), &brush);
        (self.row.first, self.row.end, self.row.shown) = (bar.seen.0, bar.seen.1, now);
        self.tab_spans = bar.tabs.iter().map(|t| (t.from, t.to)).collect();
        self.logo = bar.logo;
        let in_lead = lead.is_some_and(|l| l.1);
        let dragging = matches!(self.drag, Some(Drag::Border { .. } | Drag::Side { .. }));
        let mut scene = fx::Scene { cols, rows, focus: self.term_focus, prefix: self.prefix, dragging, logo: bar.logo, apart: bar.apart, logos: brush.logos(), agents: [working, counts[0].2 + counts[1].2], tab: if in_lead { fx::IN_LEAD } else { cur }, lead: lead.map(|l| l.0), row_from: bar.seen.0, rolled: self.row.rolled, ..Default::default() };
        for ((t, v), at) in self.tabs.iter().zip(&tabs).zip(&bar.tabs) {
            let state = draw::roll(v);
            // The two columns of `+3` have the place of one logo or of two.
            let more = if v.more == 0 { 0 } else if bar.apart { 1 } else { 2 };
            let mut marks: Vec<_> = v.marks.iter().map(|m| m.0).chain(std::iter::repeat_n(State::None, more)).collect();
            // Scrolled out it stands where the mark at that side is, which has no logos.
            if !(bar.seen.0..bar.seen.1).contains(&scene.tabs.len()) {
                marks.clear();
            }
            scene.tabs.push(fx::TabAt { id: t.root.first(), at: *at, state, marks, hidden: t.hidden });
        }
        // What has the light: the list, the sidebar, or the pane with the keys.
        let focus = if self.list.is_some() { None } else if self.side_keys.is_some() { Some(SIDE) } else { self.focus() };
        let mut glide = None;
        if !shader || cur >= fx::MAX_TABS {
            let span = if in_lead { (0, bar.logo) } else { self.tab_spans.get(cur).copied().unwrap_or_default() };
            if self.row.rolled {
                self.front.1 = span;
            }
            glide = self.glide((focus, span)).filter(|_| !shader);
            let to = |a: i32, b: i32| glide.map_or(b, |g| a + ((b - a) as f32 * g.2).round() as i32);
            let from = glide.map_or(span, |g| g.1);
            draw::front_tab(&mut top, (to(from.0, span.0), to(from.1, span.1)), &brush);
        }
        // The light round the box in front, on its way from the last one.
        let lit = |id| match glide {
            Some((was, _, u)) if was != focus => if Some(id) == focus { u } else if was == Some(id) { 1.0 - u } else { 0.0 },
            _ => (Some(id) == focus) as u8 as f32,
        };
        let mut cursor = Cursor { x: 0, y: 0, visible: false, shape: 0 };
        // The staging copy says so whenever the line has nothing else to say, and so do the feeds.
        let lines = self.feed_lines();
        let lines: Vec<(&str, &str)> = self.staging.then_some(("dev", "the staging copy")).into_iter().chain(lines.iter().map(|l| (l.0.as_str(), l.1.as_str()))).collect();
        let mut says: &[(&str, &str)] = &lines;
        let mut prompt: Option<(String, String)> = None;
        let (float, over) = (self.zoomed(), self.popup_box());
        let (mut ids, mut views, mut contents) = (Vec::new(), Vec::new(), Vec::new());
        let named = |bx, focused, lit| draw::PaneView { bx, focused, lit, awake: 1.0, state: State::None, agent: "", prog: "overview".into(), folder: String::new(), msg: String::new(), mode: String::new(), exit: String::new(), matches: Vec::new(), picked: Vec::new() };
        if let Some((bx, cells, row, icons)) = self.side_cells(&brush) {
            (scene.row, scene.icons) = (row, icons);
            let focused = focus == Some(SIDE);
            let (prog, mode) = self.side_title();
            views.push(draw::PaneView { prog, mode, ..named(bx, focused, lit(SIDE)) });
            contents.push(cells);
            ids.push((SIDE, bx, State::None, false, false));
            if focused {
                scene.active = SIDE;
            }
        }
        self.aged = Instant::now();
        if self.cur < self.tabs.len() {
            for (id, bx) in self.boxes(self.cur).into_iter().filter(|b| Some(b.0) != float.map(|f| f.0)).chain(float).chain(over) {
                let Some(p) = self.panes.get(&id) else { continue };
                let r = layout::inner(bx, self.pad());
                let cells = r.w > 0 && r.h > 0; // a small window can leave it none
                let (mut matches, mut picked) = (Vec::new(), Vec::new());
                let focused = Some(id) == focus;
                for c in p.copy.iter().chain(&p.sel).filter(|_| cells) {
                    let top = p.top();
                    for (dy, a, b) in c.matches(&p.term, top, r.h as u32) {
                        matches.push((dy as i32, a as i32, b as i32));
                    }
                    let end = top + r.h as u32 - 1;
                    if let Some((s, e)) = c.selection(p.cols).filter(|(s, e)| s.1 <= end && e.1 >= top) {
                        // The part of it in view.
                        let (a, b) = (if s.1 < top { (0, top) } else { s }, if e.1 > end { (p.cols - 1, end) } else { e });
                        let cell = |(x, y): (u16, u32)| (r.x + x as i32, r.y + (y - top) as i32);
                        // Copied: the light that says so runs from where the drag ended.
                        let copied = self.leave.filter(|l| l.0 == id && self.fx.look.on(look::MOTION)).map(|l| {
                            let left = l.1.saturating_duration_since(Instant::now()).as_secs_f32();
                            1.0 - (left / (look::COPY as f32 / 1000.0)).min(1.0)
                        });
                        let p = draw::Picked { from: cell(a), to: cell(b), cols: (r.x, r.x + r.w - 1), back: (c.x(), c.y()) == s && s != e, copied };
                        picked.push(p);
                        scene.picked = Some(p);
                    }
                    if focused && let Some((d, q)) = &c.prompt {
                        prompt = Some((d.to_string(), q.clone()));
                    }
                }
                let fg = p.fg.as_ref().unwrap_or(&unknown);
                let title = self.popup.as_ref().filter(|p| p.id == id).map(|p| &p.title).or(p.over.as_ref().map(|o| &o.title)).map_or("", |t| t);
                let (prog, folder) = if title.is_empty() { (fg.prog.clone(), folder_name(&fg.cwd)) } else { (title.into(), String::new()) };
                // First, so that a long message does not push it off the edge.
                let (prog, folder) = match &p.temp {
                    Some(t) => (format!("{prog}{}temporary", if ascii { " - " } else { " · " }), t.name().into()),
                    None if !p.auto.is_empty() => (prog, p.auto.clone()),
                    None => (prog, folder),
                };
                let state = Self::shown(p, fg);
                let msg = list::says(p, state);
                let mode = match (p.copy.is_some(), p.back()) {
                    (true, Some((0, _)) | None) => "COPY · q leaves".to_string(),
                    (true, Some((n, of))) => format!("COPY · {n}/{of} back · q leaves"),
                    (false, Some((n, of))) => format!("{n}/{of} back · esc returns"),
                    (false, None) if self.leaves() == Some(id) => format!("{}C-{} s i c takes it out", if p.temp.is_some() { "^o folder · " } else { "" }, self.leader),
                    // Nothing else says that a pane is under it.
                    (false, None) => p.over.as_ref().map_or(String::new(), |o| format!("over {}", self.name_of(Some(o.on)))),
                };
                let lit = lit(id);
                // Scrolled back, the rows are history and all of them show.
                let exit = if p.back().is_none() { p.exit.clone() } else { String::new() };
                // The shader puts it to rest with the window too.
                let awake = if shader && !self.term_focus { 0.0 } else { lit };
                views.push(draw::PaneView { bx, focused, lit, awake, state, agent: agent_of(fg), prog, folder, msg, mode, exit, matches, picked });
                contents.push(p.drawn.as_ref().map(|d| d.cells.clone()).unwrap_or_default());
                ids.push((id, bx, state, float.is_some_and(|f| f.0 == id), p.drawn.as_ref().is_some_and(|d| d.neon())));
                if focused {
                    scene.active = id;
                }
                if focused && cells {
                    let (cx, cy, on) = p.drawn.as_ref().map_or((0, 0, true), |d| (d.cursor.0 as i32, d.cursor.1 as i32, d.cursor.2));
                    // Scrolled back, the program's cursor is somewhere below the view.
                    let vis = p.exit.is_empty() && p.back().is_none() && on;
                    cursor = Cursor { x: r.x + cx.min(r.w - 1), y: r.y + cy.min(r.h - 1), visible: vis, shape: p.shape };
                    // In copy mode the cursor is copy mode's, a steady block.
                    if let Some(c) = &p.copy {
                        let dy = c.y() as i32 - p.top() as i32;
                        cursor = Cursor { x: r.x + (c.x() as i32).min(r.w - 1), y: r.y + dy.clamp(0, r.h - 1), visible: true, shape: 2 };
                    }
                }
            }
        }
        // A zoomed pane that floats and the popup are drawn after them, and
        // over them, in this order.
        let mut above = Vec::new();
        for _ in float.iter().chain(&over) {
            above.extend(ids.pop().zip(views.pop()).zip(contents.pop()));
        }
        above.reverse();
        if let Some(bx) = self.list_box() {
            let r = layout::inner(bx, self.pad());
            let (cells, x, row) = self.list_cells(r, &brush);
            scene.row = row;
            cursor = Cursor { x: r.x + x.unwrap_or(0), y: r.y, visible: x.is_some(), shape: 6 };
            let title = self.list.as_ref().map(|l| l.what.title(ascii)).unwrap_or_default();
            above.push((((0, bx, State::None, false, false), draw::PaneView { prog: title, ..named(bx, true, 1.0) }), cells));
        }
        let kind = kind(ascii, shader);
        let panes = draw::panes(self.kept[kind].take(), (cols, rows), brush, views, contents);
        for ((id, bx, state, zoomed, neon), title) in ids.into_iter().zip(&panes.titles) {
            scene.panes.push(fx::PaneAt { id, bx, state, title: *title, zoomed, neon });
        }
        let mut g = panes.frame.clone();
        let mut last = std::mem::take(&mut self.over[kind]);
        let n = above.len();
        for (i, (((id, bx, state, zoomed, neon), view), cells)) in above.into_iter().enumerate() {
            let title = last[i].draw(&mut g, bx, self.side_width(), brush, view, cells);
            // The shader draws one floating box. Under a popup a zoomed pane
            // is to it a pane that covers others.
            if i + 1 == n {
                scene.popup = Some(fx::PopupAt { id, bx, title, zoomed, works: state == State::Working });
            } else {
                scene.panes.push(fx::PaneAt { id, bx, state, title, zoomed, neon });
            }
        }
        last.iter_mut().skip(n).for_each(|o| *o = Default::default());
        self.over[kind] = last;
        let mut bottom = draw::grid(cols, 1);
        // It stays until that program is gone, but for what he types or is told for a moment.
        let stuck = rows::stuck(&self.stuck()).or(self.mac_needs().map(|n| n.0.into()));
        let alarm;
        if let Some(t) = &stuck {
            alarm = [("", t.as_str())];
            says = &alarm;
        }
        let said;
        if let Some((key, text, _)) = &self.notice {
            said = [(key.as_str(), text.as_str())];
            says = &said;
        }
        // Typing a search or a name: the status line is its prompt.
        let (line, typing);
        if let Some((d, q)) = &prompt {
            line = format!("{q}_");
            typing = [(d.as_str(), line.as_str())];
            says = &typing;
        }
        let ask;
        let now;
        if let Some((id, name)) = &self.rename {
            now = self.name_now(*id);
            ask = draw::Ask { what: "rename tab", text: name.as_deref().unwrap_or(&now), typed: name.is_some() };
            says = if name.is_some() { &draw::RENAME_HINTS[2..] } else { &draw::RENAME_HINTS };
            let x;
            (scene.segs, x) = draw::status_line(&mut bottom, &counts, (self.fx.power(), self.is_awake()), self.prefix, says, Some(&ask), &brush);
            cursor = Cursor { x, y: rows as i32 - 1, visible: true, shape: 6 };
        } else {
            scene.segs = draw::status_line(&mut bottom, &counts, (self.fx.power(), self.is_awake()), self.prefix, says, None, &brush).0;
        }
        if shader {
            scene.cursor = cursor.visible.then_some((cursor.x, cursor.y));
            scene.sought = draw::sought(&g);
            scene.pressed = self.pressed_at(&bar.tabs);
            self.fx.update(scene);
        }
        self.kept[kind] = Some(panes);
        if let [first, .., last] = &mut g[..] {
            (*first, *last) = (top.remove(0), bottom.remove(0));
        }
        (g, cursor)
    }
}

fn agent_of(fg: &Fg) -> &'static str {
    fg.agent.map_or("", |a| a.1)
}

/// The clients that see the same frame, so it is made once.
fn kind(ascii: bool, shader: bool) -> usize {
    ascii as usize * 2 + shader as usize
}

/// The last part of a folder's path, `~` for home: what a new tab is called,
/// and the folder on a pane's border.
pub(super) fn folder_name(cwd: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    if cwd == home { "~".to_string() } else { cwd.rsplit('/').find(|s| !s.is_empty()).unwrap_or("/").to_string() }
}

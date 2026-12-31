// The channel to the Ghostty shader. The daemon tells the shader where
// everything is, what state it is in and when it last changed, as numbers in
// the palette entries 16 to 255 of the client's terminal (OSC 4), which
// Ghostty hands to a shader as `iPalette`. docs/protocol.md section 10 is the
// contract, and shader/phactory.glsl reads it. Not here: what is drawn in
// cells (draw.rs), and which client gets the numbers (core/render.rs).
use crate::state::State;
use crate::draw;
use crate::layout::{PaneId, Rect};
use crate::look::{COLOURS, COPY, GLOW, Look, MOTION, MOVE, PAD, THEME, ease};
use std::collections::BTreeMap;
use crate::clock::Instant;
use std::time::Duration;

/// The shader this ph ships, which `ph setup` writes out.
pub const SHADER: &str = include_str!("../shader/phactory.glsl");
/// The version of the layout of these numbers, checked by the shader itself.
/// Raise it, there too, with every change of the layout.
pub const VERSION: u32 = 17;

/// Which shader this ph ships: the CRC-32 of its text, in hex. Made from the
/// contents, so that no change can forget to change it: a new style is unknown
/// to an older shader although no number moved.
pub fn shader_id() -> String {
    let crc = SHADER.bytes().fold(!0u32, |c, b| (0..8).fold(c ^ b as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }));
    format!("{:08x}", !crc)
}

/// The two files that Ghostty loads, in this order, with their names: the shader
/// twice, once for each of its parts. Why in two is said at its top.
pub fn shaders() -> [(String, String); 2] {
    let id = shader_id();
    [(format!("phactory-{id}.glsl"), SHADER.into()), (format!("phactory-{id}-bars.glsl"), SHADER.replacen("#define PART 1", "#define PART 2", 1))]
}

/// While something moves the clock is sent this often, in ms.
const TICK: u32 = 8;
/// The working lights travel a long way, and at 30 a second one sees the steps.
/// On battery they make do with that.
const SMOOTH: u32 = 16;
/// How long one more agent at work or waiting takes to show at the right of the tab bar.
const COUNT: u32 = 350;
/// How long the cursor's smear and its flare last, as in the shader. A smear
/// belongs to the owner if he did something this short a time before.
const SMEAR: u32 = 250;
const FLARE: u32 = 450;
const HIS: u32 = 1000;
/// Slow turning: colours, and a working agent's mark. 30 a second is enough.
const SLOW: u32 = 33;
/// The same with `colours=off`, which is there to save the battery.
const SLOWEST: u32 = 125;
/// What goes on by itself, the colours and the light of a working agent, is sent no more often
/// than this. The light goes a third as fast for it (bit 10 of word 15), so that it moves no
/// further from one picture to the next.
const LIGHTS: u32 = 50;
/// How long after the owner's last act all lights come to rest (`colours`): on battery, and always with
/// `active`; on mains power, where he may watch an agent without a key. Then how long the colours take to
/// come to rest, and to get going again.
const RESTS: u32 = 5000;
const RESTS_ON_MAINS: u32 = 60_000;
const REST: f64 = 1500.0;
const WAKE: f64 = 300.0;
/// One turn of the colours.
const TURN: f64 = 9000.0;

const BASE: usize = 16;
const SLOTS: usize = 240;
const TAB: usize = 24;
const PANE: usize = 88;
/// The icons of the sidebar, two rows of the window in each. They have the places of
/// the 12th pane to the 19th: with more than 11, characters stand there.
const ICON: usize = 154;
pub const ICON_PANES: usize = 11;
pub const ICON_ROWS: usize = 2 * (NEON - ICON);
const NEON: usize = 202;
const SEG: usize = 208;
const SEG_OLD: usize = 218;
const SEG_AT: usize = 228;
const LEAD_AT: usize = 229;
/// `Scene::tab` while the lead is in front, which is none of the tabs in the row.
pub const IN_LEAD: usize = usize::MAX;
const NOTE: usize = 230;
const PICK: usize = 232;
const POPUP: usize = 236;
const SEAL: usize = 239;
/// More than this get no effects: cells draw them (draw.rs).
pub const MAX_TABS: usize = 16;
pub const MAX_PANES: usize = 20;
pub const MAX_SEGS: usize = SEG_OLD - SEG;
/// No tab has fewer columns: what has is the mark at an end of the row, in place of a tab
/// that is scrolled out of it.
const TAB_LEAST: i32 = 5;

/// Hands the palette back to the terminal's own colours.
pub const RESET: &[u8] = b"\x1b]104\x1b\\";

/// Stands for the sidebar among the panes: to the shader it is one more box,
/// the first, which stays where it is when another tab comes in.
pub const SIDE: PaneId = PaneId::MAX;

/// A client's own window: its size in cells, and a cell in pixels.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Win {
    pub cols: u16,
    pub rows: u16,
    pub cell: (u32, u32),
}

pub struct TabAt {
    pub id: PaneId, // the first pane of a tab stands for the tab
    pub at: draw::TabCols,
    pub state: State,
    /// The marks at its right end, one per agent pane; `None` for what else stands there.
    pub marks: Vec<State>,
    /// It has a dot where the others have their number.
    pub hidden: bool,
}

pub struct PaneAt {
    pub id: PaneId,
    pub bx: Rect,
    pub state: State,
    pub title: draw::Title,
    pub zoomed: bool,
    /// Something in it is drawn in neon (draw.rs).
    pub neon: bool,
}

/// The rows a list has lit, in the window: what is selected in it, or in front.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct RowAt {
    pub y: i32,
    pub h: i32,
    pub w: i32,
    /// In the popup's list and not in the sidebar.
    pub popup: bool,
    /// Selected with the keys, and not only the pane in front.
    pub strong: bool,
}

/// The icons in one row of the sidebar. The shader draws them over the characters that
/// say the same, so a row is whole without them.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Icon {
    /// Which entry (`list::ICONS`), or 1 to 9 for the number of a tab; 0 for none.
    pub which: u32,
    /// It is selected or in front.
    pub lit: bool,
    /// The number of the state whose colour it has, 0 for that of the theme.
    pub state: u32,
}

impl Icon {
    /// 12 bits for the shader; 0 is none.
    pub fn number(&self) -> u32 {
        let number = self.which < 10;
        if self.which == 0 { 0 } else { self.state << 8 | (if number { self.which } else { (self.which - 10) & 15 }) << 4 | (number as u32) << 2 | 2 | self.lit as u32 }
    }
}

/// What he pressed, by a click or Enter, that has an icon: a tab by its place, or a row
/// of the sidebar by what it is of.
#[derive(Clone, Copy)]
pub enum Press {
    Tab(usize),
    Row(PaneId),
}

/// The popup, while it is open.
#[derive(Clone, Copy, Default)]
pub struct PopupAt {
    pub id: PaneId, // 0 for the overview
    pub bx: Rect,
    pub title: draw::Title,
    /// It is a pane of the tab, zoomed.
    pub zoomed: bool,
    /// Its agent is at work.
    pub works: bool,
}

/// What the frame just composed shows.
#[derive(Default)]
pub struct Scene {
    pub cols: u16,
    pub rows: u16,
    /// The owner's terminal window has the focus.
    pub focus: bool,
    pub prefix: bool,
    /// A divider follows the pointer: nothing may lag behind it.
    pub dragging: bool,
    /// Of the tab bar, as `draw::Bar`.
    pub logo: i32,
    pub apart: bool,
    /// Its marks, and those in titles, are logos: pictures, which stay as they are.
    pub logos: bool,
    /// The state of the lead, behind the logo, while it is open.
    pub lead: Option<State>,
    pub tab: usize,
    pub tabs: Vec<TabAt>,
    /// The first tab in the row. When that changes the row has scrolled: a glide if he
    /// scrolled it himself, else a step.
    pub row_from: usize,
    pub rolled: bool,
    /// How many agents work and how many are blocked.
    pub agents: [usize; 2],
    pub panes: Vec<PaneAt>,
    /// Whether something is in neon, whether a program has something selected, and the rows
    /// of the window with either, 24 in each: most have none, and looking for it is most of
    /// what a pixel costs the shader.
    pub sought: (bool, bool, [u32; SEG - NEON]),
    pub active: PaneId,
    pub segs: Vec<draw::Seg>,
    pub picked: Option<draw::Picked>,
    pub popup: Option<PopupAt>,
    pub row: Option<RowAt>,
    /// The icons of each row of the window, as `Icon::number`.
    pub icons: Vec<u32>,
    /// He has just pressed the icon whose first cell this is.
    pub pressed: Option<(i32, i32)>,
    /// The cursor's cell while it shows: with Ghostty's own cursor uniform it
    /// gives the shader the exact place of cell 0,0.
    pub cursor: Option<(i32, i32)>,
}

/// When something started, on our clock; 0 is over.
#[derive(Clone, Copy, Default)]
struct Ev {
    t: u32,
    dur: u32,
}

struct PaneFx {
    new: Rect,
    old: Rect,
    geo: Ev,
    state: State,
    was: State,
    st: Ev,
    title: draw::Title,
    /// Drawn over the others while it moves: it is or was zoomed.
    top: bool,
    neon: bool,
    /// It closed: its light goes out while the others close over it.
    ghost: bool,
}

#[derive(Clone, Copy)]
struct TabFx {
    new: (i32, i32),
    old: (i32, i32),
    state: State,
    was: State,
    st: Ev,
}

/// What the shader does with the selected text.
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    None,
    Selecting,
    /// Its light runs through it from where the drag ended, and takes it along.
    Copied,
    /// Let go without copying.
    Dropped,
}

pub struct Fx {
    pub look: Look,
    /// Whether the machine runs on mains power, as `Core::check_power` saw it last,
    /// and where the mark that says so comes from (0 battery, 1 mains), since when.
    power: (Option<bool>, f64, Ev),
    /// When the owner last did something, and how fast the colours turn now, 0 to 1.
    acted: u32,
    /// The same by the clock on the wall, which a test can set (PH_NOW_FILE).
    acted_at: i64,
    pace: f64,
    phase: f64,
    /// The clock of what moves at the right of the tab bar, in ms: it goes with
    /// the colours, and faster while agents work.
    flow: f64,
    t0: Instant,
    last: Scene,
    panes: BTreeMap<PaneId, PaneFx>,
    tabs: BTreeMap<PaneId, TabFx>,
    tabs_ev: Ev,
    gone: (i32, i32),
    /// The row he scrolled is on its way since `tabs_ev`: so many columns were left then.
    roll: f64,
    ring: (Rect, Ev),
    tab: ((i32, i32), (i32, i32), Ev), // now, before, since
    switch: (u32, Ev),
    segs: ([draw::Seg; MAX_SEGS], [draw::Seg; MAX_SEGS], Ev), // now, before, since
    /// The pane whose note on the right (how far back it is) opens or closes,
    /// and the cells the note had before.
    note: (PaneId, i32, Ev),
    pick: (draw::Picked, Pick, Ev),
    /// The icon that sparks fly from, and since when.
    press: ((i32, i32), Ev),
    /// How many agents work and how many are blocked: before, now, since when.
    counts: ([f64; 2], [f64; 2], Ev),
    /// The lit rows of a list, where their light comes from (first row, how many), since when.
    row: (Option<RowAt>, [f64; 2], Ev),
    /// The popup as it is or last was, whether it is open, since when.
    popup: (PopupAt, bool, Ev),
    ticked: u32,
    /// When he last typed something for a program, and until when the cursor's
    /// flare and its smear last.
    typed: u32,
    cursor: [u32; 2],
    /// Something moves until then; `settled` once the shader was told it is over.
    until: u32,
    /// Until then it is something that needs every tick, and until then the light of
    /// the cursor, which does with fewer. After both it is a slow one, as a breath.
    fine: u32,
    flare: u32,
    settled: bool,
}

/// How long a state's arrival is shown. When he has been idle a blocked pane breathes once and not
/// four times: enough to be noticed from the side, and it ends as bright as it stays.
fn state_ms(s: State, idle: bool) -> u32 {
    match s {
        State::Blocked if idle => 1500,
        State::Blocked => 6000, // it breathes for 6 s, then rests bright
        State::Done => 1600,
        State::Error => 1000,
        _ => MOVE,
    }
}

/// How much of that is fast: the ripple of a blocked pane, the light that runs round a
/// done one, the two blinks of an error. What comes after needs no more than the colours do.
fn fast_ms(s: State) -> u32 {
    match s {
        State::Blocked => 700,
        State::Done => 1300,
        State::Error => 600,
        _ => MOVE,
    }
}

fn between(a: i32, b: i32, u: f64) -> i32 {
    (a as f64 + (b - a) as f64 * u).round() as i32
}

fn span(a: (i32, i32), b: (i32, i32), u: f64) -> (i32, i32) {
    (between(a.0, b.0, u), between(a.1, b.1, u))
}

fn rect(a: Rect, b: Rect, u: f64) -> Rect {
    let (x, y) = (between(a.x, b.x, u), between(a.y, b.y, u));
    Rect { x, y, w: between(a.x + a.w, b.x + b.w, u) - x, h: between(a.y + a.h, b.y + b.h, u) - y }
}

impl Ev {
    /// How far it is, eased; 1 when it is over.
    fn at(&self, now: u32) -> f64 {
        if self.t == 0 { 1.0 } else { ease((now - self.t) as f64 / self.dur as f64) }
    }

    /// Its time for the shader, in steps of 4 ms; 0 when it is over.
    fn stamp(&self, now: u32) -> u32 {
        if self.t > 0 && now < self.t + self.dur { ((self.t >> 2) & 0xffff).max(1) } else { 0 }
    }
}

impl Fx {
    pub fn new(look: Look, power: Option<bool>) -> Fx {
        Fx {
            look,
            power: (power, 0.0, Ev::default()),
            acted: 1000,
            acted_at: crate::auto::now(),
            pace: 0.0,
            phase: 0.0,
            flow: 0.0,
            t0: Instant::now(),
            last: Scene::default(),
            panes: BTreeMap::new(),
            tabs: BTreeMap::new(),
            tabs_ev: Ev::default(),
            gone: (0, 0),
            roll: 0.0,
            ring: Default::default(),
            tab: Default::default(),
            switch: Default::default(),
            segs: Default::default(),
            note: Default::default(),
            pick: (draw::Picked::default(), Pick::None, Ev::default()),
            press: Default::default(),
            counts: Default::default(),
            row: Default::default(),
            popup: Default::default(),
            ticked: 0,
            typed: 0,
            cursor: [0; 2],
            until: 0,
            fine: 0,
            flare: 0,
            settled: true,
        }
    }

    pub fn power(&self) -> Option<bool> {
        self.power.0
    }

    pub fn set_power(&mut self, power: Option<bool>) {
        let from = self.power_at(self.now());
        let since = if self.power.0.is_none() || !self.look.on(MOTION) { Ev::default() } else { self.start(COUNT) };
        self.power = (power, from, since);
    }

    /// The mark on its way from battery, 0, to mains, 1.
    fn power_at(&self, now: u32) -> f64 {
        let to = (self.power.0 == Some(true)) as u8 as f64;
        self.power.1 + (to - self.power.1) * self.power.2.at(now)
    }

    pub fn settled(&self) -> bool {
        self.settled
    }

    /// From 1000, since 0 means "over".
    fn now(&self) -> u32 {
        self.t0.elapsed().as_millis() as u32 + 1000
    }

    /// The owner did something: typed, clicked, moved. A program that prints
    /// does not count, or the colours would never rest beside a working agent.
    pub fn act(&mut self) {
        (self.acted, self.acted_at) = (self.now(), crate::auto::now());
        if self.pace == 0.0 {
            self.ticked = self.acted; // the time asleep must not count as turning
        }
    }

    /// A key or a paste went to a program. Its echo is what lights up the cursor.
    pub fn typed(&mut self) {
        self.typed = self.now();
    }

    fn turning(&self) -> bool {
        self.look.on(MOTION) && self.look.on(COLOURS) && !self.idle()
    }

    /// He has done nothing for so long that nothing moves by itself any more.
    pub fn idle(&self) -> bool {
        let after = match self.look.choice(COLOURS) {
            "always" => return false,
            "active" => RESTS,
            _ if self.power.0 == Some(true) => RESTS_ON_MAINS,
            _ => RESTS,
        };
        self.now() >= self.acted + after || crate::auto::now() - self.acted_at >= after as i64 / 1000
    }

    /// When the next tick is due, if anything moves.
    pub fn due(&self) -> Option<Instant> {
        let at = |ms: u32| self.t0 + Duration::from_millis(ms.saturating_sub(1000) as u64);
        let now = self.now();
        if now >= self.until && !self.settled {
            return Some(at(now));
        }
        // Each light asks for the pace that it needs, and the fastest one is sent. Nobody
        // watches what goes on by itself in a window without the focus.
        let by_itself = self.look.on(MOTION) && self.last.focus;
        let working = by_itself && self.last.agents[0] > 0 && !self.idle();
        let smooth = if self.power.0 == Some(true) { SMOOTH } else { SLOW };
        let every = [
            (now < self.fine, TICK),
            (now < self.flare, smooth),
            (working && self.look.on(COLOURS), smooth.max(LIGHTS)),
            (now < self.until, SLOW),
            (by_itself && (self.turning() || self.pace > 0.0), SLOW.max(LIGHTS)),
            (working, SLOWEST),
        ];
        every.iter().filter(|e| e.0).map(|e| e.1).min().map(|ms| at((self.ticked + ms).max(now)))
    }

    fn start(&mut self, dur: u32) -> Ev {
        self.start_with(dur, dur)
    }

    /// The first `fast` ms of it need every tick.
    fn start_with(&mut self, dur: u32, fast: u32) -> Ev {
        let t = self.now();
        self.until = self.until.max(t + dur);
        self.fine = self.fine.max(t + fast);
        self.settled = false;
        Ev { t, dur }
    }

    /// The cursor is somewhere else than in the last frame. A program may move it
    /// all day; only what the owner did lights it.
    fn cursor_moved(&mut self, from: (i32, i32), to: (i32, i32), now: u32) {
        if now > self.acted + HIS {
            return;
        }
        self.cursor[1] = now + SMEAR;
        if from.1 != to.1 || from.0.abs_diff(to.0) > 2 {
            self.fine = self.fine.max(now + SMEAR);
        }
        if self.typed > 0 && now < self.typed + HIS {
            (self.cursor[0], self.typed) = (now + FLARE, 0);
        }
        self.flare = self.flare.max(self.cursor[0]).max(self.cursor[1]);
        self.until = self.until.max(self.flare);
        self.settled = false;
    }

    /// Compare what is shown now with before and start what moves.
    pub fn update(&mut self, mut s: Scene) {
        s.cursor = s.cursor.or(self.last.cursor);
        let now = self.now();
        let still = !self.look.on(MOTION);
        let first = self.last.cols == 0;
        let resized = (s.cols, s.rows) != (self.last.cols, self.last.rows);
        let id_of = |s: &Scene| s.tabs.get(s.tab).map(|t| t.id);
        let same_tab = id_of(&self.last) == id_of(&s);
        // Nothing slides on a window resize, under the pointer or on a tab
        // switch, nor with more panes than the shader is told of.
        let jump = first || resized || !same_tab || still || s.dragging || s.panes.len() > MAX_PANES;
        if jump {
            let shown = |id: &PaneId| same_tab && s.panes.iter().any(|q| q.id == *id);
            self.panes.retain(|id, p| shown(id) && !p.ghost);
            for p in self.panes.values_mut() {
                (p.geo, p.top) = (Ev::default(), false);
            }
        }
        self.update_panes(&s, jump, now, still);
        if s.active != self.last.active || !same_tab {
            self.act();
            // From tab to tab as well: the light is one, and goes on.
            let from = if first || resized || still || s.dragging { None } else { self.last.panes.iter().find(|p| p.id == self.last.active).map(|p| p.bx) };
            self.ring = match from {
                // Mid-flight it goes on from where it is, near enough.
                Some(r) => (rect(self.ring.0, r, self.ring.1.at(now)), self.start(MOVE)),
                None => (self.ring.0, Ev::default()),
            };
        }
        if !same_tab && !first && !resized && !still {
            self.switch = (if s.tab.wrapping_add(1) > self.last.tab.wrapping_add(1) { 2 } else { 1 }, self.start(MOVE));
        }
        self.update_tabs(&s, first || resized || still, now, still);
        self.update_segs(&s, first || resized || still, now);
        self.update_pick(&s, still);
        // They have the numbers of the selection, so not while there is one.
        let free = self.pick.1 != Pick::Selecting && self.pick.2.stamp(now) == 0;
        if let Some(at) = s.pressed.filter(|_| free && !still) {
            self.press = (at, Ev { t: now, dur: FLARE });
            self.flare = self.flare.max(now + FLARE);
            self.until = self.until.max(self.flare);
            self.settled = false;
        }
        let counts = s.agents.map(|n| n.min(15) as f64);
        if counts != self.counts.1 {
            let from = self.counted(now);
            self.counts = if first || still { (counts, counts, Ev::default()) } else { (from, counts, self.start(COUNT)) };
        }
        if s.row != self.row.0 {
            // It glides within one list; to another it goes at once.
            let from = self.lit_row(now);
            let same = matches!((s.row, self.row.0), (Some(a), Some(b)) if (a.popup, a.w) == (b.popup, b.w)) && !still && !resized;
            self.row = (s.row, from, if same { self.start(MOVE) } else { Ev::default() });
        }
        // Another one in its place opens anew, but for a zoomed pane that was
        // there all along under a popup.
        let new = s.popup.is_some_and(|p| p.id != self.popup.0.id && !p.zoomed);
        if s.popup.is_some() != self.popup.1 || new {
            self.popup.1 = s.popup.is_some();
            self.popup.2 = if still { Ev::default() } else { self.start(MOVE) };
        }
        self.popup.0 = s.popup.unwrap_or(self.popup.0);
        if let (Some(from), Some(to), false) = (self.last.cursor, s.cursor, first || resized || still)
            && from != to
        {
            self.cursor_moved(from, to, now);
        }
        self.last = s;
    }

    /// The lit rows on their way: the first, and how many.
    fn lit_row(&self, now: u32) -> [f64; 2] {
        let (to, u) = (self.row.0.map_or([0.0; 2], |r| [r.y as f64, r.h as f64]), self.row.2.at(now));
        [0, 1].map(|i| self.row.1[i] + (to[i] - self.row.1[i]) * u)
    }

    /// The two counts on their way from what they were, so that nothing jumps.
    fn counted(&self, now: u32) -> [f64; 2] {
        let u = self.counts.2.at(now);
        [0, 1].map(|i| self.counts.0[i] + (self.counts.1[i] - self.counts.0[i]) * u)
    }

    /// The status line: a segment whose place changed goes there, a new one
    /// opens from its middle, and one that went closes.
    fn update_segs(&mut self, s: &Scene, jump: bool, now: u32) {
        let mut next = [draw::Seg::default(); MAX_SEGS];
        for g in s.segs.iter().take(MAX_SEGS) {
            next[g.slot] = *g;
        }
        if next == self.segs.0 {
            return;
        }
        let u = self.segs.2.at(now);
        let shut = |g: draw::Seg| draw::Seg { from: g.from + g.width / 2, width: 0, ..g };
        let from: [draw::Seg; MAX_SEGS] = std::array::from_fn(|i| {
            let (new, old, before) = (next[i], self.segs.0[i], self.segs.1[i]);
            if old.kind == 0 || (new.kind != 0 && (new.kind == 1) != (old.kind == 1)) {
                return shut(new);
            }
            let (from, width) = if before.kind == 0 { (old.from, old.width) } else { span((before.from, before.width), (old.from, old.width), u) };
            draw::Seg { from, width, ..old }
        });
        self.segs = if jump { (next, next, Ev::default()) } else { (next, from, self.start(MOVE)) };
    }

    fn update_pick(&mut self, s: &Scene, still: bool) {
        let was = self.pick.1;
        let (now, dur) = match (&s.picked, was) {
            (Some(p), Pick::None | Pick::Selecting | Pick::Dropped) if p.copied.is_some() && !still => (Pick::Copied, COPY),
            (Some(p), _) if p.copied.is_none() || still => (Pick::Selecting, MOVE),
            (None, Pick::Selecting) if !still => (Pick::Dropped, MOVE),
            (None, Pick::Selecting) => (Pick::None, 0),
            (_, was) => (was, 0),
        };
        if let Some(p) = s.picked {
            self.pick.0 = p;
        }
        if now != was {
            self.pick.1 = now;
            self.pick.2 = if still { Ev::default() } else { self.start(dur) };
        }
    }

    fn update_panes(&mut self, s: &Scene, jump: bool, now: u32, still: bool) {
        let (geo, idle) = (Ev { t: now, dur: MOVE }, self.idle());
        let (mut moved, mut news) = (false, (0, 0));
        // Panes that went: a ghost, drawn under the others while they close over it.
        let zoomed = s.panes.iter().any(|p| p.zoomed);
        let gone: Vec<PaneId> = self.panes.iter().filter(|(id, p)| !p.ghost && !s.panes.iter().any(|q| q.id == **id)).map(|(id, _)| *id).collect();
        // A page of `ph view` that comes over a pane or goes has the box of the one that was seen
        // there: it is there at once, and nothing closes over the other.
        let taken = |b: Rect| s.panes.iter().any(|q| q.bx == b && !self.last.panes.iter().any(|l| l.id == q.id));
        let gave = |b: Rect| self.last.panes.iter().any(|l| l.bx == b && !s.panes.iter().any(|q| q.id == l.id));
        let covered: Vec<PaneId> = gone.iter().copied().filter(|id| self.panes.get(id).is_some_and(|p| taken(p.new))).collect();
        for id in gone {
            if zoomed || covered.contains(&id) {
                self.panes.remove(&id);
            } else if let Some(p) = self.panes.get_mut(&id) {
                (p.old, p.ghost, p.geo, p.top) = (p.new, true, geo, false);
                moved = true;
            }
        }
        let was_zoomed = |id: PaneId| self.last.panes.iter().any(|l| l.id == id && l.zoomed);
        // He came back to the window: what waits for him says so again.
        let back = s.focus && !self.last.focus;
        let mut note = None;
        for q in &s.panes {
            let sn = q.state;
            if let Some(p) = self.panes.get_mut(&q.id).filter(|p| !p.ghost) {
                if p.new != q.bx {
                    let cur = rect(p.old, p.new, p.geo.at(now));
                    p.top = !jump && (q.zoomed || p.top || (was_zoomed(q.id) && cur.w * cur.h > q.bx.w * q.bx.h));
                    (p.old, p.new, p.geo) = if jump { (q.bx, q.bx, Ev::default()) } else { (cur, q.bx, geo) };
                    moved |= !jump;
                }
                if p.title.note != q.title.note && !still {
                    note = Some((q.id, p.title.note));
                }
                if p.state != sn || (back && sn == State::Blocked) {
                    p.was = p.state;
                }
                if !still && (p.state != sn || (back && sn == State::Blocked)) {
                    p.st = Ev { t: now, dur: state_ms(sn, idle) };
                    news = (news.0.max(p.st.dur), news.1.max(fast_ms(sn)));
                }
                (p.state, p.title, p.neon) = (sn, q.title, q.neon);
                continue;
            }
            // A new pane grows out of the edge it shares with the pane it
            // split. Back from a zoom the others were there all along: they
            // are only uncovered.
            // One that floated comes back to its place at once: its light is
            // what goes there.
            let still = jump || q.zoomed || gave(q.bx) || q.id == self.popup.0.id || self.last.panes.iter().any(|l| l.zoomed);
            let (old, geo) = if still { (q.bx, Ev::default()) } else { (if q.id == SIDE { Rect { w: 0, ..q.bx } } else { self.edge(q.bx) }, geo) };
            moved |= !still;
            self.panes.insert(q.id, PaneFx { new: q.bx, old, geo, state: sn, was: sn, st: Ev::default(), title: q.title, top: false, neon: q.neon, ghost: false });
        }
        if moved || news.0 > 0 {
            self.start_with(news.0.max(MOVE), news.1.max(MOVE));
        }
        if let Some((id, cells)) = note {
            self.note = (id, cells, self.start(MOVE));
        }
    }

    /// Tabs make room for a new one and close over one that went.
    fn update_tabs(&mut self, s: &Scene, jump: bool, now: u32, still: bool) {
        let (at, idle) = (self.tabs_ev.at(now), self.idle());
        let left = self.roll * (1.0 - at);
        let cur = |t: &TabFx| {
            let (x, w) = span(t.old, t.new, at);
            (if t.new.1 < TAB_LEAST { x } else { x + left.round() as i32 }, w)
        };
        let (mut moved, mut news) = (false, (0, 0));
        if let Some((_, t)) = self.tabs.iter().find(|(id, _)| !s.tabs.iter().any(|q| q.id == **id)) {
            (self.gone, moved) = (cur(t), true);
        } else if self.tabs_ev.t > 0 && now >= self.tabs_ev.t + MOVE {
            self.gone = (0, 0);
        }
        // The light still flies if another tab is in front as well.
        let step = s.row_from != self.last.row_from;
        let rolls = step && s.rolled && !jump;
        let mut light = jump || step && s.tab == self.last.tab;
        if rolls {
            // From where it is, so that one of many reports goes on from the last. A light that
            // rests on a tab goes along with it, and has no time of its own.
            self.roll = (left + rolled(&self.last, s)).clamp(-(s.cols as f64), s.cols as f64);
            self.tabs_ev = self.start(MOVE);
            light = s.tab == self.last.tab && self.tab.2.at(now) >= 1.0 && s.tabs.get(s.tab).is_some_and(|t| in_row(t) && self.tab.0.1 >= TAB_LEAST);
        } else if jump || step {
            self.roll = 0.0;
        }
        let jump = jump || step;
        let mut next = BTreeMap::new();
        for q in s.tabs.iter().take(MAX_TABS) {
            let sn = q.state;
            let to = (q.at.from, q.at.to - q.at.from);
            let t = match self.tabs.get(&q.id) {
                None => {
                    moved |= !jump;
                    TabFx { new: to, old: if jump { to } else { (to.0, 0) }, state: sn, was: sn, st: Ev::default() }
                }
                Some(t) => {
                    moved |= t.new != to;
                    let mut n = TabFx { new: to, old: cur(t), ..*t };
                    if n.state != sn {
                        // A tab shows its most urgent pane. When that calms
                        // down, what is left is not news.
                        let more = !still && (sn == State::None || sn < n.state);
                        n.st = if more { Ev { t: now, dur: state_ms(sn, idle) } } else { Ev::default() };
                        (n.was, n.state) = (n.state, sn);
                        if more {
                            news = (news.0.max(n.st.dur), news.1.max(fast_ms(sn)));
                        }
                    }
                    n
                }
            };
            next.insert(q.id, t);
        }
        if moved && !jump {
            (self.tabs_ev, self.roll) = (self.start(MOVE), 0.0);
        } else {
            // Nothing new moved: keep the places tabs are still coming from.
            for (id, t) in &mut next {
                t.old = if jump { t.new } else { self.tabs.get(id).map_or(t.new, |o| o.old) };
            }
        }
        self.tabs = next;
        if news.0 > 0 {
            self.start_with(news.0, news.1);
        }
        if let Some(t) = s.tabs.get(s.tab) {
            let to = (t.at.from, t.at.to - t.at.from);
            if to != self.tab.0 {
                let mut from = span(self.tab.1, self.tab.0, self.tab.2.at(now));
                if self.tab.0.1 >= TAB_LEAST {
                    from.0 += left.round() as i32;
                }
                self.tab = (to, from, if light { Ev::default() } else { self.start(MOVE) });
            }
        }
    }

    /// His fingers turned back: a row that is still on its way is where it goes, at once.
    pub fn hold_row(&mut self) {
        if self.roll != 0.0 {
            (self.roll, self.tabs_ev) = (0.0, Ev::default());
        }
    }

    /// The thin strip a new pane opens from: the far side of the pane it was cut out of.
    fn edge(&self, b: Rect) -> Rect {
        for p in self.panes.values().filter(|p| !p.ghost) {
            let o = if p.geo.t > 0 { p.old } else { p.new };
            if o.x <= b.x && o.y <= b.y && o.x + o.w >= b.x + b.w && o.y + o.h >= b.y + b.h {
                return if b.y == o.y { Rect { x: b.x + b.w, w: 0, ..b } } else { Rect { y: b.y + b.h, h: 0, ..b } };
            }
        }
        Rect { x: b.x + b.w / 2, y: b.y + b.h / 2, w: 0, h: 0 }
    }

    /// Move the clock and the colours on, and end what is over.
    pub fn advance(&mut self) -> u32 {
        let now = self.now();
        if now >= self.until {
            self.settled = true;
            for e in self.panes.values_mut().flat_map(|p| [&mut p.geo, &mut p.st]).chain(self.tabs.values_mut().map(|t| &mut t.st)).chain([&mut self.tabs_ev, &mut self.ring.1, &mut self.tab.2, &mut self.switch.1, &mut self.segs.2, &mut self.note.2, &mut self.pick.2, &mut self.press.1, &mut self.counts.2, &mut self.popup.2, &mut self.row.2, &mut self.power.2]) {
                e.t = 0;
            }
        }
        let dt = now.saturating_sub(self.ticked).min(250) as f64;
        self.ticked = now;
        self.pace = if self.turning() { (self.pace + dt / WAKE).min(1.0) } else { (self.pace - dt / REST).max(0.0) };
        let went = dt * self.pace * self.pace * (3.0 - 2.0 * self.pace);
        self.phase += went / TURN;
        self.flow += went * (1.0 + 0.6 * self.counted(now)[0].min(1.0));
        self.panes.retain(|_, p| !p.ghost || p.geo.stamp(now) > 0);
        now
    }

    /// The numbers for the shader now, in a window like `win`. In one that the
    /// owner is not in all is where it goes already, and its clocks stand.
    fn words(&mut self, win: Win, watched: bool) -> [u32; SLOTS] {
        let clock = self.advance();
        let now = if watched { clock } else { u32::MAX };
        let (s, l) = (&self.last, &self.look);
        let two = |a: i32, b: i32| ((a.clamp(0, 0xfff) as u32) << 12) | b.clamp(0, 0xfff) as u32;
        let pair = |p: (i32, i32)| two(p.0, p.1);
        let size = |r: Rect, more: u32| (r.w.clamp(0, 0x3ff) as u32) << 14 | (r.h.clamp(0, 0x3ff) as u32) << 4 | more;
        let seg = |g: &draw::Seg| (g.from.clamp(0, 0x3ff) as u32) << 14 | (g.width.clamp(0, 0x3ff) as u32) << 4 | g.kind & 0xf;
        // Over the others first, then the one in front, so it is told of
        // whatever the number of panes; ghosts last, under everything.
        let mut order: Vec<(&PaneId, &PaneFx)> = self.panes.iter().filter(|(_, p)| watched || !p.ghost).collect();
        let over = |id: &PaneId| s.panes.iter().any(|q| q.id == *id && q.zoomed);
        order.sort_by_key(|(id, p)| (p.ghost, **id != SIDE, !(p.top || over(id)), self.panes.len() > MAX_PANES && **id != s.active));
        // What closed gives way to the icons. `Core::side_icons` counts the same.
        let icons = order.iter().filter(|(_, p)| !p.ghost).count() <= ICON_PANES;
        order.truncate(if icons { ICON_PANES } else { MAX_PANES });
        let active = order.iter().position(|(id, p)| **id == s.active && !p.ghost);
        let front = active.map_or(255, |i| i as u32);
        let moving = order.iter().any(|(_, p)| p.geo.stamp(now) > 0);
        let still = !l.on(MOTION);

        let mut w = [0u32; SLOTS];
        w[0] = 0x504800 | VERSION;
        w[1] = clock & 0xff_ffff;
        w[2] = (win.cell.0 & 0xff) << 16 | (win.cell.1 & 0xff) << 8 | (still as u32) | (s.focus as u32) << 1 | (s.prefix as u32) << 2 | (moving as u32) << 3 | ((now < self.cursor[0]) as u32) << 4 | ((now < self.cursor[1]) as u32) << 5 | (s.logos as u32) << 6 | ((s.tabs.len() > MAX_TABS) as u32) << 7;
        w[3] = two(s.cols as i32, s.rows as i32);
        w[4] = (order.len() as u32) << 16 | (s.tabs.len().min(MAX_TABS) as u32) << 8 | front;
        (w[5], w[6], w[7]) = (two(self.ring.0.x, self.ring.0.y), size(self.ring.0, 0), self.ring.1.stamp(now) << 8);
        let lit = if s.tab < MAX_TABS { s.tab as u32 } else { 255 };
        (w[8], w[9], w[10]) = (pair(self.tab.0), pair(self.tab.1), self.tab.2.stamp(now) << 8 | lit);
        for (i, c) in THEME.iter().enumerate() {
            w[11 + i] = (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
        }
        w[14] = active.map_or(0, |i| pair(order[i].1.title.name));
        w[15] = 1 << 10 | 1 << 9 | (l.get(PAD) as u32) << 4 | l.get(GLOW) as u32;
        let rolls = self.roll != 0.0 && self.tabs_ev.stamp(now) > 0;
        w[16] = self.tabs_ev.stamp(now) << 8 | (s.apart as u32) << 7 | (rolls as u32) << 6 | s.logo as u32;
        w[17] = self.switch.1.stamp(now) << 8 | self.switch.0;
        if let Some(r) = self.row.0 {
            let [y, h] = self.lit_row(now).map(|v| (v * 16.0).round() as u32);
            w[17] |= (r.w.clamp(0, 63) as u32) << 2;
            w[23] = y.min(0xfff) << 12 | h.min(0x7f) << 5 | (r.strong as u32) << 1 | r.popup as u32;
        }
        // The light round what is in front sinks as the colours come to rest.
        let level = if matches!(l.choice(COLOURS), "active" | "auto") && !still { self.pace } else { 1.0 };
        w[23] |= ((self.popup.1 && self.popup.0.works) as u32) << 2 | (s.sought.1 as u32) << 3 | (s.sought.0 as u32) << 4;
        w[18] = ((self.phase.fract() * 65535.0) as u32) << 8 | (level * 255.0) as u32;
        w[19] = s.cursor.map_or(0xff_ffff, pair);
        w[20] = if rolls { (self.roll * 256.0).round() as i32 as u32 & 0xff_ffff } else if self.tabs_ev.stamp(now) > 0 { pair(self.gone) } else { 0 };
        w[21] = (self.flow / 4.0) as u64 as u32 & 0xff_ffff;
        w[22] = two(win.cols as i32, win.rows as i32);
        w[LEAD_AT] = s.lead.map_or(0, |state| 1 << 5 | ((s.tab == IN_LEAD) as u32) << 4 | state.number());
        for (i, q) in s.tabs.iter().enumerate().take(MAX_TABS) {
            let Some(t) = self.tabs.get(&q.id) else { continue };
            let o = TAB + i * 4;
            (w[o], w[o + 1]) = (pair(t.new), pair(t.old));
            w[o + 2] = t.st.stamp(now) << 8 | (q.hidden as u32) << 7 | t.state.number() << 4 | t.was.number();
            w[o + 3] = q.marks.iter().rev().take(8).enumerate().fold(0, |a, (j, m)| a | m.number() << (3 * j)); // from the right end
        }
        for (i, (id, p)) in order.iter().enumerate() {
            let o = PANE + i * 6;
            w[o] = two(p.new.x, p.new.y);
            w[o + 1] = size(p.new, p.ghost as u32 | ((**id == SIDE) as u32) << 1 | (p.neon as u32) << 2);
            w[o + 2] = two(p.old.x, p.old.y);
            w[o + 3] = size(p.old, p.was.number());
            w[o + 4] = p.geo.stamp(now) << 8 | p.state.number() << 4 | half(p.title.note);
            w[o + 5] = p.st.stamp(now) << 8 | p.title.label.clamp(0, 255) as u32;
        }
        if icons {
            for (y, n) in s.icons.iter().enumerate().take(ICON_ROWS) {
                w[ICON + y / 2] |= n << (12 * (y % 2));
            }
        }
        if order.len() < MAX_PANES {
            w[NEON..SEG].copy_from_slice(&s.sought.2); // the place of the 20th pane, which is hardly ever there
        }
        for i in 0..MAX_SEGS {
            (w[SEG + i], w[SEG_OLD + i]) = (seg(&self.segs.0[i]), seg(&self.segs.1[i]));
        }
        w[SEG_AT] = self.segs.2.stamp(now) << 8 | (self.power_at(now) * 255.0).round() as u32;
        let noted = order.iter().position(|(id, _)| **id == self.note.0).unwrap_or(255) as u32;
        (w[NOTE], w[NOTE + 1]) = (self.note.2.stamp(now) << 8 | noted, {
            let [busy, asks] = self.counted(now).map(|n| (n * 64.0).round() as u32);
            busy << 14 | asks << 4 | half(self.note.1)
        });
        let (p, at) = (&self.pick.0, self.pick.2.stamp(now));
        let mode = match self.pick.1 {
            Pick::Selecting => 1,
            Pick::Copied if at > 0 => 2,
            Pick::Dropped if at > 0 => 3,
            _ => 0,
        };
        if mode > 0 {
            (w[PICK], w[PICK + 1], w[PICK + 2]) = (pair(p.from), pair(p.to), pair(p.cols));
            w[PICK + 3] = at << 8 | mode | (p.back as u32) << 4;
        } else if self.press.1.stamp(now) > 0 {
            (w[PICK], w[PICK + 3]) = (pair(self.press.0), self.press.1.stamp(now) << 8 | 1 << 5);
        }
        let (p, open, at) = (&self.popup.0, self.popup.1, self.popup.2.stamp(now));
        if open || at > 0 {
            (w[POPUP], w[POPUP + 1]) = (two(p.bx.x, p.bx.y), size(p.bx, half(p.title.note)));
            w[POPUP + 2] = at << 8 | (open as u32) << 7 | p.title.label.clamp(0, 127) as u32;
        }
        if open {
            w[14] = pair(p.title.name);
        }
        // The last entry depends on the first ones: a shader that has only
        // some of a change sees that they do not fit and draws nothing.
        w[SEAL] = seal(&w);
        w
    }

    /// The bytes that bring one client's palette from `sent` to now: only the
    /// entries that changed, and nothing when nothing moves.
    pub fn bytes(&mut self, sent: &mut Vec<u32>, win: Win, watched: bool) -> Vec<u8> {
        let mut out = Vec::new();
        let mut w = self.words(win, watched);
        let full = sent.len() != SLOTS;
        if !watched && !full {
            for i in [1, 18, 21] {
                w[i] = sent[i];
            }
        }
        // At rest the clock stands too, or a program that prints would move the lights on with each line.
        if !full && self.due().is_none() {
            w[1] = sent[1];
        }
        if w[..] == sent[..] {
            return out;
        }
        // Ghostty drops an OSC longer than 2 KiB whole, so at most 100 entries in one.
        let changed: Vec<usize> = (0..SLOTS).filter(|&i| full || w[i] != sent[i]).collect();
        for part in changed.chunks(100) {
            out.extend_from_slice(b"\x1b]4");
            for &i in part {
                out.extend_from_slice(format!(";{};#{:06x}", BASE + i, w[i]).as_bytes());
            }
            out.extend_from_slice(b"\x1b\\");
        }
        *sent = w.to_vec();
        out
    }
}

/// Whether a tab is in the row, and not behind the mark at an end of it.
fn in_row(t: &TabAt) -> bool {
    t.at.to - t.at.from >= TAB_LEAST
}

/// How many columns the row scrolled from `a` to `b`: by a tab that is in both, or, a page
/// further, the whole of it.
fn rolled(a: &Scene, b: &Scene) -> f64 {
    let ends = |s: &Scene| (s.tabs.iter().find(|t| in_row(t)).map_or(0, |t| t.at.from), s.tabs.iter().rfind(|t| in_row(t)).map_or(0, |t| t.at.to));
    let both = b.tabs.iter().filter(|t| in_row(t)).find_map(|t| a.tabs.iter().find(|o| o.id == t.id && in_row(o)).map(|o| o.at.from - t.at.from));
    let page = if b.row_from > a.row_from { ends(a).1 - ends(b).0 } else { ends(a).0 - ends(b).1 };
    both.unwrap_or(page) as f64
}

/// A note's cells in steps of two, which fit 4 bits.
fn half(cells: i32) -> u32 {
    ((cells + 1) / 2).clamp(0, 15) as u32
}

fn seal(w: &[u32; SLOTS]) -> u32 {
    w[0] ^ w[2] ^ w[3] ^ w[4] ^ w[15] ^ w[22]
}

/// xterm's colours 16 to 255. A cell that uses one goes out as true colour to
/// a client that gets the numbers, because its palette entries carry them.
pub fn xterm(i: u8) -> (u8, u8, u8) {
    if i >= 232 {
        let v = 8 + (i - 232) * 10;
        return (v, v, v);
    }
    let i = i.saturating_sub(16);
    let c = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
    (c(i / 36), c(i / 6 % 6), c(i % 6))
}

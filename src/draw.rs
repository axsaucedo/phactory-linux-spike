// Drawing the screen a client sees: a grid of cells made from each pane's
// terminal plus our chrome (tab bar, a box per pane, the status line), and
// the bytes that move the client's terminal from the last frame to this one.
//
// The chrome is complete in cells: this is what shows in iTerm2, in
// tmux and in Ghostty without our shader. For a client whose Ghostty runs the
// shader the same cells go out without the tiles behind tabs and the status
// line, since the shader draws those (fx.rs says where they are).
//
// A state is the colour of the logo of the agent's tool (marks.rs). In the tab
// bar that colour is all that says it: the owner chose so (2026-12-23), to see at
// one glance who is in a tab and how each of them is. Titles have the word and
// the face too. A terminal that shows no pictures has a character for the tool in
// that colour, and one without Unicode, which has none for a tool, a sign for each
// state.
use crate::state::State;
use crate::fx;
use crate::layout::{self, PaneId, Rect};
use crate::look::{self, Look, Rgb, bright, cycle, mix};
use crate::marks::{self, Mark};
use crate::pictures::{self, Pictures};
use crate::rows;
use crate::screen::sgr;
use crate::vt::{clusters, columns, CellWide, Changes, Style, StyleColor, Terminal};
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

pub const K_ACTIVE: (u8, u8, u8) = (43, 183, 253);
pub const K_BLOCKED: (u8, u8, u8) = (251, 183, 41);
pub const K_DONE: (u8, u8, u8) = (41, 201, 121);
pub const GREY: (u8, u8, u8) = (88, 88, 92);
/// A tab that is not in front.
const NUMBER: Rgb = (112, 112, 120);
pub const NAME: Rgb = (176, 176, 186);
pub const DIM: (u8, u8, u8) = (150, 150, 150);
pub const BRIGHT: (u8, u8, u8) = (230, 230, 230);
/// A pane that is not live (scrolled back, in copy mode): tmux's yellow.
pub const MODE: (u8, u8, u8) = (240, 200, 90);

/// A window has thousands of these, so they are small and copying one takes no
/// memory of its own.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Cell {
    pub ch: char, // NUL is a blank
    /// What combines with the character, which few have.
    pub more: Option<Box<str>>,
    pub st: Style,
    /// The link (OSC 8) it is part of, as `link` says it to a terminal. What ph
    /// draws itself has none, so whatever covers a cell takes its link away.
    pub link: Option<Rc<String>>,
    pub wide: bool, // the next cell is its tail and is not drawn
}

impl Cell {
    fn blank(&self) -> bool {
        self.ch == '\0'
    }

    /// Whether terminals differ on how many columns it takes, or may: all but
    /// letters, signs, lines and blocks. Not a logo, which only Ghostty gets.
    fn disputed(&self) -> bool {
        self.ch != marks::PLACE && (self.wide || self.more.is_some() || self.ch >= '\u{2300}' && !matches!(self.ch, '\u{2500}'..='\u{259f}'))
    }

    /// Its text, and nothing for a blank one and for the tail of a wide one.
    pub fn text(&self) -> String {
        if matches!(self.ch, '\0' | ' ') { String::new() } else { format!("{}{}", self.ch, self.more.as_deref().unwrap_or_default()) }
    }
}

/// Rows are shared, not copied, between a pane, the frame made of it and the
/// frame a client has. A row that nobody changed is the same row, and
/// comparing those is comparing two pointers.
pub type Row = Rc<Vec<Cell>>;
pub type Grid = Vec<Row>;

pub fn grid(cols: u16, rows: u16) -> Grid {
    let blank = Rc::new(vec![Cell::default(); cols as usize]); // one row, until it is drawn on
    vec![blank; rows as usize]
}

/// Row `y` of a frame, to draw on.
fn row_mut(g: &mut Grid, y: i32) -> Option<&mut Vec<Cell>> {
    g.get_mut(usize::try_from(y).ok()?).map(Rc::make_mut)
}

pub fn rgb(c: (u8, u8, u8)) -> StyleColor {
    StyleColor::Rgb(c.0, c.1, c.2)
}

pub fn fg(c: (u8, u8, u8)) -> Style {
    Style { fg_color: rgb(c), ..Default::default() }
}

/// The two colours that mean neon: what a program draws in exactly these, the
/// shader gives the theme's turning colours and a light. The deep one is the
/// first at 0.3, for a ground under it. Elsewhere they are the theme's purple.
pub const NEON: Rgb = (184, 44, 255);
pub const NEON_DEEP: Rgb = (55, 13, 77);
/// What is selected in ph stands on this with the purple theme (`picked`). A
/// program may paint its own selection in it, and then it is the same everywhere:
/// the shader finds it and draws its look for a selection, and it does not rest with
/// its row.
/// A page that is a picture and paints no ground says it with bold cells in that row (md-editor).
pub const PICKED: Rgb = (50, 34, 77);

fn is_neon(c: StyleColor) -> bool {
    matches!(c, StyleColor::Rgb(r, g, b) if (r, g, b) == NEON || (r, g, b) == NEON_DEEP)
}

/// What the shader has to look for in the picture: whether there is neon in it, and
/// what a program selected, and the rows of the window that have either, 24 to a number.
pub fn sought<const N: usize>(g: &Grid) -> (bool, bool, [u32; N]) {
    let (mut neon, mut chosen, mut rows) = (false, false, [0; N]);
    for (y, r) in g.iter().enumerate() {
        let (n, p) = r.iter().fold((false, false), |(n, p), c| (n || is_neon(c.st.fg_color) || is_neon(c.st.bg_color), p || c.st.bg_color == rgb(PICKED) || c.ch == marks::PLACE && c.st.bold));
        (neon, chosen) = (neon || n, chosen || p);
        if (n || p) && y < N * 24 {
            rows[y / 24] |= 1 << (y % 24);
        }
    }
    (neon, chosen, rows)
}

/// The shader finds neon in the picture by its hue, whatever its brightness,
/// since the edge of a letter is a darker shade of it. macOS may hand it the
/// picture converted to Display P3 or not, so it looks for the hue of both.
/// These are that hue, its P3 form, and the colour that P3 turns into it.
const NEON_HUES: [[f32; 3]; 3] = [[0.579, 0.139, 0.803], [0.559, 0.184, 0.809], [0.616, 0.056, 0.786]];

/// A program's own colour that the shader could take for neon.
fn near_neon(r: u8, g: u8, b: u8) -> bool {
    let c = [r as f32, g as f32, b as f32];
    b > 30 && r > 20 && g < r && NEON_HUES.iter().any(|h| {
        let along: f32 = (0..3).map(|i| c[i] * h[i]).sum();
        (0..3).map(|i| (c[i] - along * h[i]).powi(2)).sum::<f32>().sqrt() < 10.0 * (along / 317.0).max(0.35)
    })
}

/// A program's colour that is nearly neon gets more green, which no neon has. And the line round the pane in front
/// is told from all else by its colour, also when a ph runs in a pane: one that is the same is a little less green.
fn sanitise(c: StyleColor) -> StyleColor {
    let StyleColor::Rgb(r, g, b) = c else { return c };
    if near_neon(r, g, b) && !is_neon(c) {
        return StyleColor::Rgb(r, g + 10 + b / 8, b);
    }
    if (r, g, b) == K_ACTIVE { StyleColor::Rgb(r, g - 3, b) } else { c }
}

/// A name that a folder or a program chose, for a sequence of ph's own: a control
/// character in it could end that early and have the rest taken for commands.
pub fn plain(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

/// A longer link is left out: Ghostty drops a sequence over 2 KiB whole, and then
/// the link before it would go on.
const MAX_LINK: usize = 2000;

/// What OSC 8 says for a link to `uri` in a pane, or none if it is not one to pass on.
/// A control character in it could end the sequence early and have the rest taken for
/// commands, in a terminal that knows them as single bytes too: such a link is dropped.
/// Other characters than ASCII are written as in a URL, as the convention wants it.
/// The id makes one link of its rows and pieces. It is ph's own, since two programs
/// may use the same one, and since the library doesn't tell us theirs.
fn link(pane: PaneId, uri: &[u8]) -> Option<Rc<String>> {
    let text = std::str::from_utf8(uri).ok().filter(|t| !t.is_empty() && !t.contains(|c: char| c.is_control()))?;
    let mut id = DefaultHasher::new();
    text.hash(&mut id);
    let mut out = format!("id=ph{pane}-{:x};", id.finish());
    let most = out.len() + MAX_LINK;
    for b in text.bytes() {
        if b.is_ascii() { out.push(b.into()) } else { out += &format!("%{b:02X}") }
    }
    (out.len() <= most).then(|| Rc::new(out))
}

/// The signs of a card's ID, and where a link to that card leads. No program prints one: ph makes it itself.
pub const ID: usize = 3;
pub const CARD: &str = ";ph:card/";

/// Makes each `#q4d` of a row a link to that card, if there is one. Not a longer word, not a part of an address, and nothing that is a
/// link already.
fn card_links(pane: PaneId, row: &mut [Cell], cards: &BTreeSet<String>) {
    let word = |c: Option<&Cell>| c.is_some_and(|c| c.ch.is_alphanumeric() || "#/_-".contains(c.ch));
    for x in (0..row.len().saturating_sub(ID)).filter(|x| row[*x].ch == '#' && row[*x].link.is_none()).collect::<Vec<_>>() {
        let id: String = row[x + 1..=x + ID].iter().map(|c| c.ch).collect();
        if cards.contains(&id) && !word(x.checked_sub(1).and_then(|b| row.get(b))) && !word(row.get(x + ID + 1)) {
            let to = link(pane, format!("{}{id}", &CARD[1..]).as_bytes());
            for c in &mut row[x..=x + ID] {
                (c.link, c.st.underline) = (to.clone(), true);
            }
        }
    }
}

/// What a pane shows, read from its terminal as far as it changed.
pub struct Drawn {
    pub cells: Grid,
    /// The program's cursor, and whether it wants it seen.
    pub cursor: (u16, u16, bool),
    changes: Changes,
    size: (u16, u16),
    /// The rows with neon in them.
    neon: Vec<bool>,
}

impl Drawn {
    pub fn neon(&self) -> bool {
        self.neon.contains(&true)
    }
}

/// Bring what we know of a pane's viewport (the live screen, unless the owner
/// scrolled back) up to date. Only rows the library marked are read, and one
/// that reads as it was stays the same row.
pub fn read_pane(id: PaneId, d: &mut Option<Drawn>, t: &mut Terminal, pics: &Pictures, cards: &BTreeSet<String>) {
    let size = (t.cols().unwrap_or(0), t.rows().unwrap_or(0));
    if d.as_ref().is_none_or(|d| d.size != size) {
        *d = Changes::new().ok().map(|changes| Drawn { cells: grid(size.0, size.1), cursor: (0, 0, true), changes, size, neon: vec![false; size.1 as usize] });
    }
    let Some(d) = d else { return };
    let _ = d.changes.read(t, |y, from| {
        let mut row: Vec<Cell> = Vec::with_capacity(from.len());
        let (mut neon, mut pictures) = (false, false);
        for x in 0..from.len() {
            if from.repeats(x) && row[x - 1].more.is_none() {
                row.push(row[x - 1].clone());
                continue;
            }
            let mut c = Cell { st: from.style(x), ..Default::default() };
            let wide = from.wide(x);
            if matches!(wide, CellWide::Narrow | CellWide::Wide) {
                c.wide = wide == CellWide::Wide;
                (c.ch, c.more) = from.text(x);
            }
            if c.ch == marks::PLACE {
                pictures = true; // its colour is the number of a picture
            } else {
                c.st.fg_color = sanitise(c.st.fg_color);
            }
            c.st.bg_color = sanitise(c.st.bg_color);
            neon |= is_neon(c.st.fg_color) || is_neon(c.st.bg_color);
            row.push(c);
        }
        if pictures {
            pics.place(&mut row);
        }
        if from.linked {
            let (mut uri, mut last, mut now) = (Vec::new(), Vec::new(), None);
            for (x, c) in row.iter_mut().enumerate() {
                from.uri(x, &mut uri);
                if uri != last {
                    now = link(id, &uri);
                    last.clone_from(&uri);
                }
                c.link.clone_from(&now);
            }
        }
        if !cards.is_empty() {
            card_links(id, &mut row, cards);
        }
        if let Some(n) = d.neon.get_mut(y) {
            *n = neon;
        }
        if let Some(to) = d.cells.get_mut(y).filter(|to| ***to != row) {
            *to = Rc::new(row);
        }
    });
    d.cursor = (t.cursor_x().unwrap_or(0), t.cursor_y().unwrap_or(0), t.cursor_visible().unwrap_or(true));
}

/// Search matches in copy mode: tmux's cyan.
const MATCH: (u8, u8, u8) = (90, 190, 210);

/// Colour columns a..=b of row `dy` of the pane at `r` as a selection or a
/// match: dark text on `bg`.
fn paint(g: &mut Grid, r: Rect, dy: i32, a: i32, b: i32, bg: (u8, u8, u8)) {
    let Some(row) = row_mut(g, r.y + dy).filter(|_| dy >= 0 && dy < r.h) else { return };
    for x in a.max(0)..=b.min(r.w - 1) {
        if let Some(c) = row.get_mut((r.x + x) as usize) {
            c.st.fg_color = rgb((20, 20, 24));
            c.st.bg_color = rgb(bg);
            c.st.inverse = false;
        }
    }
}

/// Copy a pane's cells into the frame at `r`: those rows that are not in
/// `had`, which it shows already.
fn blit_new(g: &mut Grid, cells: &[Row], had: &[Row], r: Rect, rest: Option<Rest>) {
    for (y, row) in cells.iter().enumerate().take(r.h.max(0) as usize) {
        if had.get(y).is_some_and(|h| Rc::ptr_eq(h, row)) {
            continue;
        }
        let Some(out) = row_mut(g, r.y + y as i32) else { break };
        let rest = rest.filter(|_| row.iter().any(|c| is_neon(c.st.fg_color) || is_neon(c.st.bg_color)));
        let out = out.get_mut(r.x.max(0) as usize..).unwrap_or_default();
        let n = row.len().min(r.w.max(0) as usize).min(out.len());
        out[..n].clone_from_slice(&row[..n]);
        if let Some(c) = out[..n].last_mut().filter(|c| c.wide) {
            *c = Cell { st: c.st, ..Default::default() }; // a wide char cut by the edge
        }
        if let Some(rest) = rest {
            out[..n].iter_mut().for_each(|c| rest.on(c));
        }
    }
}

/// The same, all of them.
pub fn blit(g: &mut Grid, cells: &[Row], r: Rect) {
    blit_new(g, cells, &[], r, None);
}

/// How the rows with neon look in a pane that is not in front: a status line, a
/// prompt. Neon is dimmer there, and so is every colour beside it, or an amber or
/// red piece would shine in a line that rests. What has no colour of its own is
/// the pane's text and stays.
#[derive(Clone, Copy)]
struct Rest {
    /// What is left of a colour: half of it at rest, as in the shader.
    part: f32,
    /// For cells, the colour neon has there. The shader dims neon by itself, and
    /// all of a cell with the deep form in it.
    lead: Option<Rgb>,
}

impl Rest {
    fn of(v: &PaneView, brush: &Brush) -> Option<Rest> {
        (v.awake < 1.0).then(|| Rest { part: 0.5 + 0.5 * v.awake, lead: (!brush.shader).then(|| look::THEME[0]) })
    }

    fn on(self, c: &mut Cell) {
        if let Some(m) = logo_in(c) {
            c.st.fg_color = rgb(Mark { rest: true, ..m }.number());
            return;
        }
        if pictures::drawn(c).is_some() {
            return;
        }
        let st = &mut c.st;
        let less = |c: Rgb| rgb(mix((0, 0, 0), c, self.part));
        let dim = |c: StyleColor| match c {
            c if is_neon(c) => self.lead.map_or(c, |l| less(flat_neon(c, l))),
            StyleColor::Rgb(r, g, b) => less((r, g, b)),
            StyleColor::Palette(i) if i >= 16 => less(fx::xterm(i)),
            c => c,
        };
        if self.lead.is_none() && [st.fg_color, st.bg_color].contains(&rgb(NEON_DEEP)) {
            return;
        }
        st.faint |= matches!(st.fg_color, StyleColor::Palette(..16)); // only the terminal knows it
        (st.fg_color, st.bg_color) = (dim(st.fg_color), if st.bg_color == rgb(PICKED) { st.bg_color } else { dim(st.bg_color) });
    }
}

/// Neon where no shader turns it: the theme's first colour.
fn flat_neon(c: StyleColor, lead: Rgb) -> Rgb {
    if c == rgb(NEON) { lead } else { mix((0, 0, 0), lead, 0.3) }
}

/// Put columns `from` to `to` of a row on `bg`.
pub fn wash(g: &mut Grid, from: i32, to: i32, y: i32, bg: Rgb) {
    for x in from..to {
        if let Some(c) = cell(g, x, y) {
            c.st.bg_color = rgb(bg);
        }
    }
}

/// Write `s` at x,y in one style; returns the column after it. Clipped at
/// `max_x`. An agent's message can hold any character: a wide one takes two
/// cells, a control character is a space, and a combining one with nothing to
/// combine with is left out.
pub fn put(g: &mut Grid, x: i32, y: i32, s: &str, st: Style, max_x: i32) -> i32 {
    let mut x = x;
    let Some(row) = row_mut(g, y) else { return x };
    let max_x = max_x.min(row.len() as i32);
    for (t, n) in clusters(s).into_iter().filter(|c| c.1 > 0) {
        if x + n > max_x {
            break;
        }
        if x >= 0 {
            let mut chars = t.chars();
            let ch = chars.next().filter(|c| *c != ' ' && !c.is_control()).unwrap_or_default();
            row[x as usize] = Cell { ch, more: Some(chars.as_str()).filter(|m| !m.is_empty()).map(Into::into), st, link: None, wide: n == 2 };
            if n == 2 {
                row[x as usize + 1] = Cell { st, ..Default::default() };
            }
        }
        x += n;
    }
    x
}

/// `s` in at most `max` columns, cut with an ellipsis.
pub fn cut(s: &str, max: i32, ascii: bool) -> String {
    if columns(s) <= max {
        return s.to_string();
    }
    let dots = if ascii { "..." } else { "…" };
    let mut room = max - columns(dots);
    let out: String = clusters(s).iter().take_while(|c| { room -= c.1; room >= 0 }).map(|c| c.0).collect();
    if columns(dots) > max { String::new() } else { out.trim_end().to_string() + dots }
}

/// How a pane's program ended and how to close the pane, on the row under
/// its last text, or over the last row when the screen is full.
fn ended(g: &mut Grid, cells: &Grid, r: Rect, exit: &str, leader: char) {
    let how = match exit.strip_prefix("sig").and_then(|n| n.parse().ok()) {
        Some(n) => format!("ended by a signal ({})", crate::pty::signal_name(n)),
        None => format!("ended with status {exit}"),
    };
    let text = cells.iter().rposition(|row| row.iter().any(|c| !c.blank()));
    let y = text.map_or(0, |y| y as i32 + 1).min(r.h - 1);
    let line = format!("{:<w$}", format!("{how}, C-{leader} x closes"), w = r.w.max(0) as usize);
    put(g, r.x, r.y + y, &line, Style { bold: true, ..fg(state_color(State::Error)) }, r.x + r.w);
}

// ---- states ----

/// A state's colour with the light of its own range in it, at `k` of the way:
/// amber to gold, green to mint, red to coral. The shader's turn within it.
fn state_hue(st: State, k: f32) -> Rgb {
    let to = match st {
        State::Blocked => (255, 214, 72),
        State::Done => (108, 255, 158),
        State::Error => (255, 128, 128),
        _ => return state_color(st),
    };
    mix(state_color(st), to, k)
}

pub fn state_color(st: State) -> (u8, u8, u8) {
    match st {
        State::Working => (79, 163, 255),
        State::Blocked => K_BLOCKED,
        State::Done => K_DONE,
        State::Idle => (138, 138, 138),
        State::Error => (255, 92, 92),
        State::Unknown => (180, 140, 255),
        State::None => (108, 108, 108),
    }
}

/// The mark for a state (`Brush::mark` turns the one for working).
pub fn mark(st: State, ascii: bool) -> &'static str {
    match (st, ascii) {
        (State::Working, false) => "◐",
        (State::Blocked, false) => "▲",
        (State::Done, false) => "●",
        (State::Idle, false) => "○",
        (State::Error, false) => "✕",
        (State::Unknown, _) => "?",
        (_, false) => "·",
        (State::Working, true) => "*",
        (State::Blocked, true) => "!",
        (State::Done, true) => "+",
        (State::Idle, true) => "o",
        (State::Error, true) => "x",
        (_, true) => ".",
    }
}

/// The face on the pane border, one per state.
pub fn face(st: State, ascii: bool) -> &'static str {
    match (st, ascii) {
        (State::Working, false) => "(•ᴗ•)",
        (State::Blocked, false) => "(°□°)",
        (State::Done, false) => "(^ᴗ^)",
        (State::Idle, false) => "(-ᴗ-)",
        (State::Error, false) => "(×_×)",
        (State::Unknown, false) => "(•_•)?",
        (_, false) => "(•ᴗ•)",
        (State::Working, true) => "(o.o)",
        (State::Blocked, true) => "(O_O)",
        (State::Done, true) => "(^.^)",
        (State::Idle, true) => "(-.-)",
        (State::Error, true) => "(x_x)",
        (State::Unknown, true) => "(o_o)?",
        (_, true) => "(o.o)",
    }
}

/// A state in words, as the title of a pane has it.
pub fn label(st: State) -> String {
    format!("{} {} {st}", face(st, false), mark(st, false))
}

// ---- logos ----

/// The logo that says a state.
pub fn tool_mark(agent: &str, state: State) -> Mark {
    Mark { tool: marks::of(agent), state, turn: 0, wide: true, rest: false, under: false }
}

/// The logo that a cell is part of.
fn logo_in(c: &Cell) -> Option<Mark> {
    match c.st.fg_color {
        StyleColor::Rgb(r, g, b) if c.ch == marks::PLACE => Mark::from((r, g, b)),
        _ => None,
    }
}

pub fn is_logo(c: &Cell) -> bool {
    logo_in(c).is_some()
}

/// Its colour. A grey logo is lighter than a grey word: it has less to show.
pub fn logo_ink(m: Mark) -> Rgb {
    let light = [1.0, 0.8, 0.6][m.turn] * if m.rest { 0.72 } else { 1.0 } * if m.under { 0.45 } else { 1.0 };
    mix((0, 0, 0), if m.state == State::Idle { (150, 150, 162) } else { state_color(m.state) }, light)
}

/// A cell of a logo for a terminal that shows no pictures: a character for the
/// tool, then a blank.
fn logo_char(c: &Cell, m: Mark) -> Cell {
    let ch = marks::TOOLS.get(m.tool).and_then(|t| rows::icon(t, false).chars().next()).unwrap_or('›');
    let first = c.more.as_deref() == Some(marks::FIRST);
    Cell { ch: if first { ch } else { '\0' }, more: None, st: Style { fg_color: rgb(logo_ink(m)), ..c.st }, link: None, wide: false }
}

/// More agents than this in a tab, and the others are a number.
const MOST: usize = 6;

/// An agent in a tab: its state and its tool.
pub type Agent = (State, &'static str);

/// Of many agents in a tab those that need the owner most, in the order of the
/// panes, and how many more there are.
pub fn few(all: Vec<Agent>) -> (Vec<Agent>, usize) {
    let mut at: Vec<usize> = (0..all.len()).collect();
    at.sort_by_key(|i| all[*i].0);
    at.truncate(MOST);
    at.sort();
    (at.iter().map(|i| all[*i]).collect(), all.len() - at.len())
}

// ---- chrome ----

pub struct TabView {
    pub name: String,
    /// One for each agent pane.
    pub marks: Vec<Agent>,
    /// How many more agents there are than have a logo.
    pub more: usize,
    pub active: bool,
    /// A pane fills the tab (`C-a z`): a Z after the name, as tmux.
    pub zoom: bool,
    /// He visits it: a dot for its number.
    pub hidden: bool,
}

#[derive(PartialEq)]
pub struct PaneView {
    pub bx: Rect, // the box, border included
    pub focused: bool,
    /// How much of the light round the pane in front it has, 0 to 1: in cells
    /// it fades from one pane to the next.
    pub lit: f32,
    /// How much the neon in it shines, 0 to 1: a pane at rest has it dimmer.
    pub awake: f32,
    pub state: State,
    /// Which agent runs in it, or "".
    pub agent: &'static str,
    pub prog: String,
    pub folder: String,
    pub msg: String,
    /// Shown on the right of the top border when the pane is not live.
    pub mode: String,
    /// Drawn over its cells: how its program ended, a search's matches (row,
    /// first and last column) and what is selected.
    pub exit: String,
    pub matches: Vec<(i32, i32, i32)>,
    pub picked: Vec<Picked>,
}

/// The panes of the last frame of one kind, to make the next one from. It
/// holds all that went into it, so a frame that would differ in anything but
/// the panes' cells is seen to and drawn anew.
pub struct Panes {
    size: (u16, u16),
    brush: Brush,
    views: Vec<PaneView>,
    cells: Vec<Grid>,
    pub titles: Vec<Title>,
    pub frame: Grid,
}

/// Draw the panes of a window, each with its box, over the last frame if all
/// that changed is what is in them. The first and last row are not theirs.
pub fn panes(last: Option<Panes>, size: (u16, u16), brush: Brush, views: Vec<PaneView>, cells: Vec<Grid>) -> Panes {
    let inner = |v: &PaneView| layout::inner(v.bx, brush.look.get(look::PAD));
    let shape = |g: &Grid| (g.len(), g.first().map_or(0, |r| r.len()));
    let same = |a: &Grid, b: &Grid| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Rc::ptr_eq(a, b));
    if let Some(mut p) = last.filter(|p| p.size == size && p.brush == brush && p.views == views) {
        // What lies over the cells would be lost with a row drawn again.
        let over = |v: &PaneView| !(v.exit.is_empty() && v.matches.is_empty() && v.picked.is_empty());
        if views.iter().zip(&p.cells).zip(&cells).all(|((v, had), now)| same(had, now) || (!over(v) && shape(had) == shape(now))) {
            for ((v, had), now) in views.iter().zip(&p.cells).zip(&cells) {
                blit_new(&mut p.frame, now, had, inner(v), Rest::of(v, &brush));
            }
            p.cells = cells;
            return p;
        }
    }
    let mut g = grid(size.0, size.1);
    let mut titles = Vec::new();
    for (v, cells) in views.iter().zip(&cells) {
        let r = inner(v);
        if r.w > 0 && r.h > 0 {
            blit_new(&mut g, cells, &[], r, Rest::of(v, &brush));
            if !v.exit.is_empty() {
                ended(&mut g, cells, r, &v.exit, brush.leader);
            }
            for (dy, a, b) in &v.matches {
                paint(&mut g, r, *dy, *a, *b, MATCH);
            }
            for p in &v.picked {
                picked(&mut g, p, &brush);
            }
        }
        titles.push(pane_box(&mut g, v, &brush));
    }
    Panes { size, brush, views, cells, titles, frame: g }
}

/// What the popup of the last frame was drawn from, to make the next from.
#[derive(Default)]
pub struct Over {
    panes: Option<Panes>,
    /// The rows it stood over, each as it was and dimmed.
    under: Vec<(Row, Row)>,
    clear: usize,
}

impl Over {
    /// Draw the popup over a finished frame. What is under it is dimmed here
    /// in cells; the shader does that itself. The sidebar, the first `side`
    /// columns, stays clear beside what does not cover it, as in the shader.
    pub fn draw(&mut self, g: &mut Grid, bx: Rect, side: i32, brush: Brush, view: PaneView, cells: Grid) -> Title {
        let size = (g.first().map_or(0, |r| r.len()) as u16, g.len() as u16);
        let end = g.len().saturating_sub(1);
        if !brush.shader {
            self.under.resize_with(g.len(), Default::default);
            let clear = if bx.x >= side { side as usize } else { 0 };
            if clear != self.clear {
                (self.clear, self.under) = (clear, vec![Default::default(); g.len()]);
            }
            for (row, had) in g.iter_mut().zip(&mut self.under).take(end).skip(1) {
                if !Rc::ptr_eq(row, &had.0) {
                    *had = (row.clone(), Rc::new(row.iter().enumerate().map(|(x, c)| if x < clear { c.clone() } else { dimmed(c) }).collect()));
                }
                *row = had.1.clone();
            }
        }
        let p = panes(self.panes.take(), size, brush, vec![view], vec![cells]);
        for y in bx.y..bx.y + bx.h {
            let (Some(row), Some(from)) = (row_mut(g, y), p.frame.get(y as usize)) else { continue };
            let (a, b) = (bx.x as usize, ((bx.x + bx.w) as usize).min(row.len()));
            if a > 0 && row[a - 1].wide {
                row[a - 1] = Cell { st: row[a - 1].st, ..Default::default() }; // its other half is covered
            }
            row[a..b].clone_from_slice(&from[a..b]);
        }
        let title = p.titles.first().copied().unwrap_or_default();
        self.panes = Some(p);
        title
    }
}

/// A cell under the popup: half as bright. Colours that only the terminal
/// knows are left to it (faint).
fn dimmed(c: &Cell) -> Cell {
    let half = |c: StyleColor| match c {
        StyleColor::Rgb(r, g, b) => rgb(mix((0, 0, 0), (r, g, b), 0.45)),
        StyleColor::Palette(i) if i >= 16 => rgb(mix((0, 0, 0), fx::xterm(i), 0.45)),
        c => c,
    };
    if pictures::drawn(c).is_some() {
        return c.clone(); // another colour is another picture, so it stays as bright as it is
    }
    let fg_color = logo_in(c).map_or_else(|| half(c.st.fg_color), |m| rgb(Mark { under: true, ..m }.number()));
    let bg_color = half(c.st.bg_color);
    let faint = c.st.faint || !matches!(fg_color, StyleColor::Rgb(..));
    Cell { st: Style { fg_color, bg_color, faint, ..c.st }, ..c.clone() }
}

/// How the chrome is drawn for one kind of client.
#[derive(Clone, Copy, PartialEq)]
pub struct Brush {
    pub ascii: bool,
    /// The client's shader draws what stands behind the letters.
    pub shader: bool,
    pub look: Look,
    /// Which quarter the working mark shows.
    pub spin: usize,
    /// The prefix is ctrl and this.
    pub leader: char,
}

/// Selected text as a window shows it: from and to in reading order, between
/// the first and last column of its pane.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Picked {
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub cols: (i32, i32),
    /// The drag ended at its start.
    pub back: bool,
    /// It was copied: how far the light has run through it, 0 to 1.
    pub copied: Option<f32>,
}

impl Brush {
    /// Whether a state is on the logo of the tool, or the character that stands for that.
    /// ASCII has neither, so there a state is a sign of its own.
    pub fn logos(&self) -> bool {
        !self.ascii
    }

    /// What says an agent's state in a title or a list, and the blank after it.
    pub fn sign(&self, agent: &str, state: State, rest: bool) -> (String, Style) {
        if self.logos() { self.tool_mark(Mark { rest, ..tool_mark(agent, state) }) } else { (format!("{} ", self.mark(state)), self.state(state)) }
    }

    /// In cells the logo of a working agent gets darker and lighter.
    fn tool_mark(&self, m: Mark) -> (String, Style) {
        let turn = if m.state == State::Working { [0, 1, 2, 1][self.spin % 4] } else { 0 };
        (m.text(), fg(Mark { turn, ..m }.number()))
    }

    /// The sign for a state, where there are no logos and for how a run went. In cells
    /// the one for working turns; with the shader it stands still, since the shader moves.
    pub fn mark(&self, st: State) -> &'static str {
        match (st, self.ascii) {
            (State::Working, false) => ["◐", "◓", "◑", "◒"][self.spin % 4],
            (State::Working, true) => ["*", "/", "-", "\\"][self.spin % 4],
            _ => mark(st, self.ascii),
        }
    }

    /// The colour of a state's letters. The shader gives those that need the
    /// owner their hues, and needs them at full brightness for that.
    pub fn state(&self, st: State) -> Style {
        let hues = self.shader && st.news();
        fg(if hues { bright(state_color(st)) } else { state_color(st) })
    }

    /// The number of a tab in a list, as in the tab row: quiet or in the colour of a state, and bright while it is a key that ph waits for.
    /// The shader makes a tile of it.
    pub fn tile(&self, sign: &str, st: State, waits: bool) -> (String, Style) {
        (format!("{sign:>2}"), if waits { Style { bold: true, ..fg(BRIGHT) } } else if st == State::None { fg(NUMBER) } else { self.state(st) })
    }

    /// Letters in the colours of a state, from the one end of its range to the other, as the line
    /// round a pane that waits has them.
    pub fn light(&self, text: &str, st: State) -> Vec<(String, Style)> {
        let n = text.chars().count().max(2) as f32 - 1.0;
        text.chars().enumerate().map(|(i, c)| (c.to_string(), Style { bold: true, ..fg(state_hue(st, i as f32 / n)) })).collect()
    }

    /// The turning colours at `k` turns. In cells they stand still.
    fn at(&self, k: f32) -> Rgb {
        cycle(look::THEME, k)
    }

    /// Give the letters from column `a` to `b` the turning colours.
    fn colour(&self, g: &mut Grid, a: i32, b: i32, y: i32) {
        for x in a..b {
            if let Some(c) = cell(g, x, y) {
                c.st.fg_color = rgb(bright(self.at((x - a) as f32 / look::SPAN as f32)));
                c.st.bold = true;
            }
        }
    }
}

fn cell(g: &mut Grid, x: i32, y: i32) -> Option<&mut Cell> {
    row_mut(g, y)?.get_mut(usize::try_from(x).ok()?)
}

/// The columns of a tab. One that is scrolled out of the row has those of the mark at its side.
#[derive(Clone, Copy)]
pub struct TabCols {
    pub from: i32,
    pub to: i32,
}

/// Where the tab bar has what: the tabs, how many columns the logo has, and
/// whether there is a blank between the marks of a tab.
pub struct Bar {
    pub tabs: Vec<TabCols>,
    /// The tabs in the row, from the first to before the second; the others are scrolled out.
    pub seen: (usize, usize),
    pub logo: i32,
    pub apart: bool,
}

/// The logo whole, and the letter alone: it never goes. The "ph" of phactory is the
/// Greek letter phi.
fn logos(ascii: bool) -> [&'static str; 2] {
    if ascii { [" phactory  ", " ph  "] } else { [" φactory  ", " φ  "] }
}

/// The most and the fewest characters of a tab's name. Where they do not fit with the fewest the row scrolls.
const NAME_MOST: usize = 20;
const NAME_LEAST: usize = 8;
/// The columns of the mark at an end of the row that says how many tabs are further on.
const MORE_COLS: i32 = 4;

/// Which tabs are in a row of `room` columns: from `first`, or as near to it as
/// leaves no room empty at the end and has the tab `show` in view.
fn window(widths: &[i32], room: i32, first: usize, show: Option<usize>) -> (usize, usize) {
    let n = widths.len();
    let end = |from: usize| {
        let room = room - if from > 0 { MORE_COLS } else { 0 };
        if widths[from..].iter().sum::<i32>() <= room {
            return n;
        }
        let mut left = room - MORE_COLS;
        let fit = widths[from..].iter().take_while(|w| { left -= **w; left >= 0 }).count();
        (from + fit.max(1)).min(n)
    };
    let mut from = first.min(n.saturating_sub(1));
    while from > 0 && end(from - 1) == n {
        from -= 1;
    }
    if let Some(at) = show.filter(|at| *at < n) {
        from = from.min(at);
        while end(from) <= at {
            from += 1;
        }
    }
    (from, end(from))
}

/// The columns of a tab, the blank after it included, as `tab_bar` draws it,
/// with a blank between its marks or without, and at most so much of its name.
fn tab_width(i: usize, t: &TabView, apart: bool, most: usize, logos: bool) -> i32 {
    let marks = t.marks.len() as i32;
    let marks = if apart { 2 * marks + (logos && marks > 0) as i32 } else { marks + (marks > 0) as i32 } + 2 * (t.more > 0) as i32;
    columns(&format!(" {} {}  ", tab_sign(i, t, false), tab_name(t, most, false))) + 2 * t.zoom as i32 + marks
}

fn tab_sign(i: usize, t: &TabView, ascii: bool) -> String {
    if t.hidden { if ascii { "." } else { "·" }.into() } else { (i + 1).to_string() }
}

fn tab_name(t: &TabView, most: usize, ascii: bool) -> String {
    let mut name: String = t.name.chars().take(most).collect();
    if most < NAME_MOST && t.name.chars().count() > most {
        name.pop();
        name.push(if ascii { '~' } else { '…' });
    }
    name
}

/// The state of a tab: that of its agent who needs him most.
pub fn roll(t: &TabView) -> State {
    t.marks.iter().map(|m| m.0).min().unwrap_or_default()
}

/// Row 0: the logo, whole if the tabs leave room for that, then each tab's number
/// and name and one mark per agent pane: the logo of its tool, in two cells or in
/// one. The name of the tab in front is bold in the turning colours, and its state
/// stays on the marks; any other tab that needs the owner has its name in that
/// colour. Marks of several agents stand apart if that leaves room for the logo. While ph
/// `waits` for the key after its prefix the numbers that are one are bright. If they
/// do not all fit, the row begins with the tab `first`, and has the tab `show` in it.
/// The logo is the way in to the `lead`, if he has one: white once it is open, in the colour of its
/// state while that waits for him behind it. With it, whether it is in front.
pub fn tab_bar(g: &mut Grid, tabs: &[TabView], lead: Option<(State, bool)>, waits: bool, (first, show): (usize, Option<usize>), b: &Brush) -> Bar {
    let w = g.first().map_or(0, |r| r.len()) as i32;
    let mut out = Vec::new();
    let mut lit = Vec::new();
    let need = |apart, most| tabs.iter().enumerate().map(|(i, t)| tab_width(i, t, apart, most, b.logos())).sum::<i32>();
    let [whole, letter] = logos(b.ascii);
    let apart = need(true, NAME_MOST) + columns(whole) <= w;
    let logo = if need(apart, NAME_MOST) + columns(whole) <= w { whole } else { letter };
    // Too many tabs for the row: their names give way, all to the same length, and then the row scrolls.
    let most = (NAME_LEAST..=NAME_MOST).rev().find(|n| need(apart, *n) + columns(logo) <= w).unwrap_or(NAME_LEAST);
    let hue = look::THEME[0];
    let asks = lead.filter(|(state, front)| !front && state.news()).map(|l| l.0);
    let open = asks.map(|s| b.state(s)).or(lead.map(|_| fg(BRIGHT)));
    let mut x = put(g, 0, 0, logo, open.unwrap_or(fg(if b.shader { bright(hue) } else { mix((0, 0, 0), hue, 0.8) })), w);
    let logo = x;
    if let Some(s) = asks.filter(|_| !b.shader) {
        lit.push(((0, logo), s));
    }
    if let Some(c) = cell(g, 1, 0).filter(|_| logo > 0) {
        c.st = Style { bold: true, ..open.unwrap_or(fg(if b.shader { bright(hue) } else { hue })) };
    }
    let widths: Vec<i32> = tabs.iter().enumerate().map(|(i, t)| tab_width(i, t, apart, most, b.logos())).collect();
    let (first, end) = window(&widths, w - logo, first, show);
    // How many are further on at an end, in the colour of the one there that needs him most.
    let more = |g: &mut Grid, lit: &mut Vec<_>, hidden: &[TabView], x: i32, text: String| {
        let state = hidden.iter().filter(|t| !t.active).map(roll).min().unwrap_or_default();
        let news = state.news();
        let to = put(g, x, 0, &text, if news { b.state(state) } else { fg(NUMBER) }, w);
        if news && !b.shader {
            lit.push(((x, to), state));
        }
        TabCols { from: x, to }
    };
    if first > 0 {
        let at = more(g, &mut lit, &tabs[..first], x, format!("{}{first} ", if b.ascii { '<' } else { '‹' }));
        out.resize(first, at);
        x += MORE_COLS;
    }
    for (i, t) in tabs.iter().enumerate().take(end).skip(first) {
        let roll = roll(t);
        let news = roll.news();
        let base = fg(if t.active { BRIGHT } else { DIM });
        let from = x;
        x = put(g, x, 0, " ", base, w);
        let n0 = x;
        // The number is there to be found, the name to be read.
        let of = |quiet: Rgb| if news && !t.active { b.state(roll) } else if t.active { base } else { fg(quiet) };
        x = put(g, x, 0, &format!("{} ", tab_sign(i, t, b.ascii)), if waits && i < 9 && !t.hidden { Style { bold: true, ..fg(BRIGHT) } } else { of(NUMBER) }, w);
        x = put(g, x, 0, &tab_name(t, most, b.ascii), of(NAME), w);
        if t.active {
            b.colour(g, n0, x, 0);
        }
        if t.zoom {
            x = put(g, x, 0, " Z", fg(MODE), w);
        }
        if !t.marks.is_empty() {
            x = put(g, x, 0, " ", base, w);
        }
        for (i, &(state, agent)) in t.marks.iter().enumerate() {
            if b.logos() {
                let (text, st) = b.tool_mark(Mark { wide: apart, ..tool_mark(agent, state) });
                x = put(g, x, 0, &text, st, w);
            } else {
                x = put(g, x + (apart && i > 0) as i32, 0, b.mark(state), b.state(state), w);
            }
        }
        if t.more > 0 {
            x = put(g, x, 0, &format!("+{}", t.more.min(9)), fg(NUMBER), w);
        }
        x = put(g, x, 0, " ", base, w);
        if news && !t.active && (!b.shader || i >= fx::MAX_TABS) {
            lit.push(((from, x), roll));
        }
        out.push(TabCols { from, to: x });
        x += 1;
    }
    if end < tabs.len() {
        let text = format!("{}{}", tabs.len() - end, if b.ascii { '>' } else { '›' });
        let at = more(g, &mut lit, &tabs[end..], w - columns(&text), text);
        out.resize(tabs.len(), at);
    }
    // In cells one quiet line runs under all of it, which has a tab's colour under news.
    if !b.shader {
        let quiet = rgb(quiet(hue));
        for c in row_mut(g, 0).into_iter().flatten() {
            c.st.underline = true;
            if c.blank() {
                c.st.fg_color = quiet;
            }
        }
    }
    for ((from, to), state) in lit {
        for x in from..to {
            let Some(c) = cell(g, x, 0) else { break };
            c.st.underline = true;
            if c.blank() {
                c.st.fg_color = rgb(mix((0, 0, 0), state_hue(state, (x - from) as f32 / (to - from) as f32), 0.85));
            }
        }
    }
    Bar { tabs: out, seen: (first, end), logo, apart }
}

/// The tab in front in cells: it stands out of the line under the tabs, filled
/// with the turning colours.
pub fn front_tab(g: &mut Grid, (from, to): (i32, i32), b: &Brush) {
    for x in from..to {
        let Some(c) = cell(g, x, 0) else { return };
        c.st.underline = false;
        c.st.bg_color = rgb(mix((0, 0, 0), b.at((x - from) as f32 / (to - from) as f32 * 0.6), 0.36));
    }
}

/// The colour of the line under the tabs in cells.
pub fn quiet(lead: Rgb) -> Rgb {
    mix(GREY, lead, 0.3)
}

/// What a pane's top edge holds, for the shader: the cells of the label from
/// the third one on, those of the note on the right, and the name's columns.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Title {
    pub label: i32,
    pub note: i32,
    pub name: (i32, i32),
}

/// A box on all four sides, rounded, with the pane's label on the top edge.
fn pane_box(g: &mut Grid, p: &PaneView, brush: &Brush) -> Title {
    let b = p.bx;
    if b.w < 2 || b.h < 2 {
        return Title::default();
    }
    let ascii = brush.ascii;
    let news = p.state.news();
    let line = fg(if news && !p.focused { state_color(p.state) } else { GREY });
    let [tl, tr, bl, br, h, v] = if ascii { ["+", "+", "+", "+", "-", "|"] } else { ["╭", "╮", "╰", "╯", "─", "│"] };
    let right = b.x + b.w;
    let mid = h.repeat((b.w - 2) as usize);
    put(g, b.x, b.y, &format!("{tl}{mid}{tr}"), line, right);
    put(g, b.x, b.y + b.h - 1, &format!("{bl}{mid}{br}"), line, right);
    for y in b.y + 1..b.y + b.h - 1 {
        put(g, b.x, y, v, line, right);
        put(g, right - 1, y, v, line, right);
    }
    if news && !p.focused {
        dye(g, b, |line, u| mix(line, state_hue(p.state, 1.0), u));
    }
    if p.lit > 0.0 {
        // The line round the pane in front: the active blue at the
        // corners, and the theme's leading one between them.
        let own = look::THEME[0];
        dye(g, b, |line, u| mix(line, mix(K_ACTIVE, own, u.sqrt()), p.lit));
    }
    // Label: " (•ᴗ•) ▲ blocked · claude · proj · message "
    let text = fg(if p.focused { BRIGHT } else { DIM });
    let st = brush.state(p.state);
    let end = right - 2;
    let sep = if ascii { " - " } else { " · " };
    // A pane with no agent (a shell, an editor) has no face and no mark.
    let mut x = put(g, b.x + 2, b.y, " ", text, end);
    if p.state != State::None {
        x = put(g, x, b.y, face(p.state, ascii), st, end);
        x = put(g, x, b.y, " ", st, end);
        let (sign, own) = brush.sign(p.agent, p.state, p.awake < 0.5);
        x = put(g, x, b.y, &sign, own, end);
        x = put(g, x, b.y, p.state.word(), st, end);
        x = put(g, x, b.y, sep, text, end);
    }
    let n0 = x;
    let name: Vec<&str> = [&p.prog, &p.msg, &p.folder].into_iter().map(String::as_str).filter(|s| !s.is_empty()).collect();
    x = put(g, x, b.y, &cut(&name.join(sep), end - 1 - x, ascii), text, end); // a blank between the name and the line, however long it is
    let name = (n0, x);
    if p.focused {
        brush.colour(g, n0, x, b.y);
    }
    x = put(g, x, b.y, " ", text, end);
    let mut note = 0;
    if !p.mode.is_empty() {
        note = p.mode.chars().count() as i32 + 2;
        put(g, (end - note).max(b.x + 1), b.y, &format!(" {} ", p.mode), Style { bold: true, ..fg(MODE) }, end);
    }
    Title { label: x - b.x - 2, note, name }
}

/// Colour a box's line anew: from the colour a cell has and how far it is from
/// the corners, 0 at them to 1 half way between.
fn dye(g: &mut Grid, b: Rect, colour: impl Fn(Rgb, f32) -> Rgb) {
    let (w, h) = ((b.w - 1).max(1) as f32, (b.h - 1).max(1) as f32);
    let mut dye = |x: i32, y: i32, u: f32| {
        if let Some(c) = cell(g, x, y) {
            let line = if let StyleColor::Rgb(r, g, b) = c.st.fg_color { (r, g, b) } else { GREY };
            c.st.fg_color = rgb(colour(line, (u * std::f32::consts::PI).sin().max(0.0)));
        }
    };
    for i in 0..b.w {
        dye(b.x + i, b.y, i as f32 / w);
        dye(b.x + i, b.y + b.h - 1, i as f32 / w);
    }
    for i in 1..b.h - 1 {
        dye(b.x, b.y + i, i as f32 / h);
        dye(b.x + b.w - 1, b.y + i, i as f32 / h);
    }
}

/// While a tab is renamed. The first two only until something is typed.
pub const RENAME_HINTS: [(&str, &str); 4] = [("Tab", "edit this name"), ("C-u", "its folder's name"), ("Enter", "accept"), ("Esc", "cancel")];

/// A question the status line asks: the answer so far, or, while nothing is
/// `typed`, dimmed, what it is without one.
pub struct Ask<'a> {
    pub what: &'a str,
    pub text: &'a str,
    pub typed: bool,
}

/// Selected text: its letters in the turning colours on a dim wash of the
/// theme's. Once copied, a light runs back through it from where the drag
/// ended and takes the wash along. The shader draws all of that itself; it
/// needs the letters white while they are selected, and as they are after.
fn picked(g: &mut Grid, p: &Picked, b: &Brush) {
    let wide = p.cols.1 - p.cols.0 + 1;
    let at = |x: i32, y: i32| (y - p.from.1) * wide + x;
    let (first, last) = (at(p.from.0, p.from.1), at(p.to.0, p.to.1));
    let band = ((last - first + 1) / 6).max(5) as f32;
    let head = p.copied.map(|u| crate::look::ease(u as f64) as f32 * ((last - first + 1) as f32 + band));
    let lead = look::THEME[0];
    for y in p.from.1..=p.to.1 {
        for x in p.cols.0..=p.cols.1 {
            let i = at(x, y);
            if i < first || i > last || (b.shader && p.copied.is_some()) {
                continue;
            }
            let Some(c) = cell(g, x, y) else { continue };
            if pictures::drawn(c).is_some() {
                // Its letters are pixels: what is behind them says that it is selected.
                // The shader lays its own light there.
                c.st.bg_color = if p.copied.is_some() || b.shader { c.st.bg_color } else { rgb(mix((0, 0, 0), lead, 0.45)) };
                continue;
            }
            // How far the light still has to go to get here, in cells.
            let ahead = head.map_or(1.0, |h| (if p.back { i - first } else { last - i }) as f32 + 1.0 - h);
            if ahead < -band {
                continue; // it has passed
            }
            let (ink, wash) = if b.shader {
                (rgb((255, 255, 255)), StyleColor::None)
            } else if ahead <= 0.0 && head.is_some_and(|h| h > 0.0) {
                (rgb((20, 10, 30)), rgb(mix(lead, (255, 255, 255), 0.25)))
            } else {
                (rgb(mix(bright(b.at((x + 2 * y) as f32 / 40.0)), (255, 255, 255), 0.35)), rgb(mix((0, 0, 0), lead, 0.30)))
            };
            (c.st.fg_color, c.st.bg_color, c.st.inverse, c.st.faint) = (ink, wash, false, false);
        }
    }
}

/// One piece of the status line, for the shader. `kind`: 1 a key, 3 blocked,
/// 4 done, 5 error (as the states are numbered in fx.rs), 6 the prefix, 7 the
/// power. A
/// segment keeps its `slot` while it is there, so the shader can move it: keys
/// from the first on, the prefix, the power and each state always in the same one.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Seg {
    pub slot: usize,
    pub from: i32,
    pub width: i32,
    pub kind: u32,
}

/// The slot after those for keys: the prefix. Then the power and the three states.
const PREFIX: usize = fx::MAX_SEGS - 5;
/// Before it the one of the agents that work on and need him, as `ph ls` and `ph waiting` say it.
const NEEDS: usize = PREFIX - 1;
pub const NEEDS_YOU: &str = "needs you";
const AWAKE: &str = " awake";

/// The last row in segments, mostly empty. On the right the prefix while it is
/// pressed, how many agents need the owner, by state, and at the end whether the
/// machine is on `mains` power, if it says that and there is room, with `awake` before it while
/// ph keeps it so. The left is
/// only for what he is asked or told for a moment, on caps. What has no
/// cap is an alarm, cut if it is too long. Returns where the segments are and the cursor's column in the question.
pub fn status_line(g: &mut Grid, counts: &[(State, &'static str, usize)], (mains, awake): (Option<bool>, bool), prefix: bool, says: &[(&str, &str)], ask: Option<&Ask>, b: &Brush) -> (Vec<Seg>, i32) {
    let Some(y) = g.len().checked_sub(1).map(|y| y as i32) else { return (Vec::new(), 0) };
    let w = g[y as usize].len() as i32;
    let lead = look::THEME[0];
    let key_bg = mix((16, 16, 20), lead, 0.18);
    let tint = |st: State| mix((0, 0, 0), state_color(st), 0.25);
    let needs: Vec<(State, bool, String)> = counts.iter().filter(|c| c.2 > 0).map(|(st, word, n)| (*st, *word == NEEDS_YOU, format!(" {} {n} {word} ", mark(*st, b.ascii)))).collect();
    let power = match (mains, b.ascii) {
        (None, _) => "",
        (Some(on), false) => if on { " ϟ " } else { " ▯ " },
        (Some(on), true) => if on { " ac " } else { " bat " },
    };
    let full = needs.iter().map(|(_, _, t)| columns(t) + 1).sum::<i32>() + 6 * prefix as i32;
    let end = w - columns(power);
    let power = if full <= end { power } else { "" };
    let awake = if awake && full + AWAKE.len() as i32 <= end { AWAKE } else { "" };
    let mut segs = Vec::new();
    if !power.is_empty() {
        put(g, end, y, power, fg(mix(GREY, lead, 0.35)), w);
        segs.push(Seg { slot: PREFIX + 1, from: end, width: w - end, kind: 7 });
    }
    let at = w - columns(power) - awake.len() as i32;
    put(g, at, y, awake, fg(mix(GREY, lead, 0.35)), w);
    let mut seg = |g: &mut Grid, x: i32, text: &str, st: Style, slot: usize, kind: u32, bg: Rgb| {
        let to = put(g, x, y, text, if b.shader { st } else { Style { bg_color: rgb(bg), ..st } }, w);
        segs.push(Seg { slot, from: x, width: to - x, kind });
        to
    };
    let mut x = (at - full).max(0);
    let right = x;
    if prefix {
        x = seg(g, x, &format!(" C-{} ", b.leader), Style { bold: true, ..fg(if b.shader { BRIGHT } else { (20, 20, 24) }) }, PREFIX, 6, lead) + 1;
    }
    for (st, works, text) in &needs {
        let kind = st.number();
        let slot = if *works { NEEDS } else { fx::MAX_SEGS + 2 - kind as usize };
        x = seg(g, x, text, b.state(*st), slot, kind, tint(*st)) + 1;
    }
    let (mut x, mut cursor, mut key) = (0, 0, 0);
    if let Some(a) = ask {
        x = seg(g, x, &format!(" {} ", a.what), fg(BRIGHT), key, 1, key_bg);
        let end = put(g, x, y, a.text, fg(if a.typed { BRIGHT } else { GREY }), right - 1);
        cursor = if a.typed { end } else { x };
        (x, key) = (end + 2, 1);
    }
    for (k, d) in says {
        if k.is_empty() {
            // With the mark of an error, as the shader draws one there for this kind.
            let text = format!(" {} {} ", mark(State::Error, b.ascii), cut(d, right - 5, b.ascii));
            seg(g, x, &text, b.state(State::Error), key, State::Error.number(), tint(State::Error));
            break;
        }
        // Alone it is something said just now: the start of it is better than nothing.
        let short = if says.len() == 1 { cut(d, right - x - columns(k) - 3, b.ascii) } else { d.to_string() };
        let d = short.as_str();
        if key == NEEDS || d.is_empty() || x + columns(k) + columns(d) + 3 > right {
            break;
        }
        x = seg(g, x, &format!(" {k} "), fg(BRIGHT), key, 1, key_bg);
        x = put(g, x, y, &format!("{d}  "), fg(DIM), right);
        key += 1;
    }
    (segs, cursor)
}

// ---- bytes for the client's terminal ----

/// The part of a frame that a client's own window shows, blank past the frame:
/// with two windows of different sizes the layout has the size of one of them.
pub fn fit(g: &Grid, cols: u16, rows: u16) -> Grid {
    let mut out = grid(cols, rows);
    for (to, from) in out.iter_mut().zip(g) {
        let (to, n) = (Rc::make_mut(to), (cols as usize).min(from.len()));
        to[..n].clone_from_slice(&from[..n]);
    }
    out
}

pub struct Cursor {
    pub x: i32,
    pub y: i32,
    pub visible: bool,
    pub shape: u8, // DECSCUSR as the program asked; 0 is the terminal's default
}

/// Bytes that turn `prev` into `next` on the client's terminal: every row
/// that differs is drawn again whole, inside synchronised output so a frame
/// never tears. Empty when nothing changed. With `numbers` the client's
/// palette entries from 16 on are the shader's, so a program's use of one goes
/// out as the true colour it stands for. Without, neon is the theme's `lead`.
/// The logos in it are added to `logos`; without that they are characters.
/// A link (OSC 8) is open only while its cells are written: every row closes its own.
pub fn diff(prev: &Grid, next: &Grid, pc: Option<&Cursor>, c: &Cursor, numbers: bool, lead: Rgb, mut logos: Option<&mut Vec<Mark>>) -> Vec<u8> {
    let plain = |c: StyleColor| match c {
        c if !numbers && is_neon(c) => rgb(flat_neon(c, lead)),
        StyleColor::Palette(i) if numbers && i >= 16 => rgb(fx::xterm(i)),
        c => c,
    };
    let pictures = logos.is_some();
    // What to put for the cell of a logo, if not the logo.
    let instead = |cell: &Cell| match logo_in(cell) {
        _ if cell.ch != marks::PLACE => None,
        Some(_) if pictures => None,
        None if pictures && pictures::drawn(cell).is_some() => None,
        Some(m) => Some(logo_char(cell, m)),
        // Selected, or a terminal without pictures.
        None => Some(Cell { st: cell.st, ..Default::default() }),
    };
    let disputed = |c: &Cell| c.disputed() || c.ch == marks::PLACE && instead(c).is_some_and(|c| c.disputed());
    let mut out = Vec::new();
    for (y, row) in next.iter().enumerate() {
        if prev.get(y) == Some(row) {
            continue;
        }
        let mut cur: Option<Style> = None;
        let mut open: Option<Rc<String>> = None;
        let write = |out: &mut Vec<u8>, cur: &mut Option<Style>, open: &mut Option<Rc<String>>, cell: &Cell| {
            if *open != cell.link {
                out.extend_from_slice(format!("\x1b]8;{}\x1b\\", cell.link.as_ref().map_or(";", |l| l)).as_bytes());
                open.clone_from(&cell.link);
            }
            if *cur != Some(cell.st) {
                // What a program selected has white letters for the shader, as ph's own has.
                let chosen = numbers && cell.st.bg_color == rgb(PICKED) && cell.ch != marks::PLACE;
                let st = if chosen { Style { fg_color: rgb((255, 255, 255)), faint: false, inverse: false, ..cell.st } } else { cell.st };
                out.extend_from_slice(sgr(&Style { fg_color: plain(st.fg_color), bg_color: plain(st.bg_color), ..st }).as_bytes());
                if cell.ch == marks::PLACE && cell.st.underline {
                    // Else it has the colour of the letters, which is a number here.
                    let (r, g, b) = quiet(lead);
                    out.extend_from_slice(format!("\x1b[58;2;{r};{g};{b}m").as_bytes());
                }
                *cur = Some(cell.st);
            }
            if cell.blank() {
                out.push(b' ');
            } else {
                out.extend_from_slice(cell.ch.encode_utf8(&mut [0; 4]).as_bytes());
                out.extend_from_slice(cell.more.as_deref().unwrap_or_default().as_bytes());
            }
        };
        let from = out.len();
        out.extend_from_slice(format!("\x1b[{};1H", y + 1).as_bytes());
        // How wide some characters are is the terminal's to say, and one more or
        // less than we think would move all that comes after it. So each of these
        // is put at its own column, and then the rest, over what one of them took
        // too much. On a row that is clear, and from the right: a terminal joins
        // what it prints to the cell at its left if the two make one character. Without
        // wrapping (?7): at the end of a row one that is wider there went on in the next
        // row, and so did all that came after it.
        // Few rows have one, and looking for it first would cost all of them.
        let (mut x, mut at, mut some) = (0, 0, false);
        while let Some(cell) = row.get(x) {
            // Most cells go on in the style of the one before and are one plain character.
            // A step of the wheel writes every row again, so what a cell takes shows there.
            if at == x && cur == Some(cell.st) && open.is_none() && cell.link.is_none() && !cell.disputed() && cell.ch != marks::PLACE {
                out.extend_from_slice((if cell.blank() { ' ' } else { cell.ch }).encode_utf8(&mut [0; 4]).as_bytes());
                (x, at) = (x + 1, x + 1);
                continue;
            }
            if !disputed(cell) {
                if at != x {
                    out.extend_from_slice(format!("\x1b[{}G", x + 1).as_bytes());
                }
                if cell.ch == marks::PLACE {
                    let other = instead(cell).or_else(|| pictures::follows((x > 0 && at == x).then(|| &row[x - 1]), cell).then(|| Cell { more: None, ..cell.clone() }));
                    write(&mut out, &mut cur, &mut open, other.as_ref().unwrap_or(cell));
                    if let Some(l) = &mut logos {
                        l.extend(logo_in(cell));
                    }
                } else {
                    write(&mut out, &mut cur, &mut open, cell);
                }
                at = x + 1;
            } else if !some {
                // Again from the start, this time with those put first.
                (some, cur, open) = (true, None, None);
                out.truncate(from);
                out.extend_from_slice(format!("\x1b[{};1H\x1b[2K\x1b[?7l", y + 1).as_bytes());
                for (x, c) in row.iter().enumerate().rev().filter(|(x, c)| disputed(c) && !(*x > 0 && row[x - 1].wide)) {
                    out.extend_from_slice(format!("\x1b[{}G", x + 1).as_bytes());
                    write(&mut out, &mut cur, &mut open, instead(c).as_ref().unwrap_or(c));
                }
                out.extend_from_slice(b"\x1b[?7h");
                (x, at) = (0, usize::MAX);
                continue;
            }
            x += 1 + cell.wide as usize;
        }
        if open.is_some() {
            out.extend_from_slice(b"\x1b]8;;\x1b\\");
        }
        out.extend_from_slice(b"\x1b[0m");
    }
    let moved = pc.is_none_or(|p| (p.x, p.y, p.visible, p.shape) != (c.x, c.y, c.visible, c.shape));
    if out.is_empty() && !moved {
        return out;
    }
    let mut f = b"\x1b[?2026h\x1b[?25l".to_vec();
    f.extend_from_slice(&out);
    if pc.is_none_or(|p| p.shape != c.shape) {
        f.extend_from_slice(format!("\x1b[{} q", c.shape).as_bytes());
    }
    f.extend_from_slice(format!("\x1b[{};{}H", c.y + 1, c.x + 1).as_bytes());
    if c.visible {
        f.extend_from_slice(b"\x1b[?25h");
    }
    f.extend_from_slice(b"\x1b[?2026l");
    f
}

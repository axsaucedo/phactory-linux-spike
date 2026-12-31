// Copy mode (protocol.md section 9, feature 5): a copy cursor over the whole
// screen including scrollback, tmux's vi keys to move, select,
// search and copy. Positions are in libghostty-vt's "screen" space (row 0
// is the oldest scrollback row). The pane holds its view on a tracked cell,
// and `rebase` shifts these rows by however far that cell moved, so output
// that trims the oldest rows does not move the cursor or the selection.
// The copied text comes from the library's own formatter over a selection,
// which joins soft-wrapped rows and writes a wide character once.
use crate::input::{KeyEv, edit_line};
use crate::vt::{CellWide, Coordinate, Key, Mods, Point, Terminal};
use std::collections::HashMap;

pub struct Copy {
    x: u16,
    y: u32,
    anchor: Option<(u16, u32)>,
    /// `V`: the selection is whole rows.
    lines: bool,
    /// The view's first row when the rows above were last lined up with it.
    base: u32,
    /// A search being typed after `/` or `?`.
    pub prompt: Option<(char, String)>,
    pub query: String,
    /// The last search went up (`?`).
    up: bool,
    /// tmux's memory for up and down: the column to go back to, and the
    /// length of the row it was taken on. At the end of a row, up and down
    /// stay at the end of each row.
    lastcx: u16,
    lastsx: u16,
}

pub enum Outcome {
    Stay,
    Leave,
    Copied(String),
}

/// tmux's default `word-separators`: a run of these is a word of its own.
const SEPARATORS: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^`{|}~";

fn class(c: char) -> u8 {
    if c == ' ' {
        0
    } else if SEPARATORS.contains(c) {
        1
    } else {
        2
    }
}

fn total(t: &Terminal) -> u32 {
    t.total_rows().unwrap_or(1).max(1) as u32
}

fn wide(t: &Terminal, x: u16, y: u32) -> CellWide {
    t.grid_ref(Point::Screen(Coordinate { x, y }))
        .ok()
        .and_then(|r| r.wide().ok())
        .unwrap_or(CellWide::Narrow)
}

/// The characters of one row, trailing blanks dropped, and the column each
/// starts at (a wide character is one character on two columns).
pub fn row_text(t: &Terminal, y: u32) -> (Vec<char>, Vec<u16>) {
    let cols = t.cols().unwrap_or(0);
    let (mut chars, mut at) = (Vec::new(), Vec::new());
    let mut buf = ['\0'; 16];
    let mut keep = 0;
    for x in 0..cols {
        let Ok(r) = t.grid_ref(Point::Screen(Coordinate { x, y })) else { break };
        if r.wide().unwrap_or(CellWide::Narrow) == CellWide::SpacerTail {
            continue;
        }
        let n = if r.has_text().unwrap_or(false) { r.graphemes(&mut buf).unwrap_or(0) } else { 0 };
        if n == 0 {
            chars.push(' ');
            at.push(x);
        } else {
            for c in &buf[..n] {
                chars.push(*c);
                at.push(x);
            }
            keep = chars.len();
        }
    }
    chars.truncate(keep);
    at.truncate(keep);
    (chars, at)
}

/// Rows read once per key: a motion may look at the same row many times.
struct Rows<'t> {
    t: &'t Terminal,
    total: u32,
    got: HashMap<u32, (Vec<char>, Vec<u16>)>,
}

impl Rows<'_> {
    fn row(&mut self, y: u32) -> &(Vec<char>, Vec<u16>) {
        let t = self.t;
        self.got.entry(y).or_insert_with(|| row_text(t, y))
    }
    fn len(&mut self, y: u32) -> usize {
        self.row(y).0.len()
    }
    /// The character at (row, index); the end of a row reads as a space,
    /// so words never run from one row into the next.
    fn at(&mut self, (y, i): (u32, usize)) -> char {
        self.row(y).0.get(i).copied().unwrap_or(' ')
    }
    fn next(&mut self, (y, i): (u32, usize)) -> Option<(u32, usize)> {
        if i < self.len(y) {
            Some((y, i + 1))
        } else if y + 1 < self.total {
            Some((y + 1, 0))
        } else {
            None
        }
    }
    fn prev(&mut self, (y, i): (u32, usize)) -> Option<(u32, usize)> {
        if i > 0 {
            Some((y, i - 1))
        } else if y > 0 {
            Some((y - 1, self.len(y - 1)))
        } else {
            None
        }
    }
    /// The index of the character at column x (or the end of the row).
    fn index(&mut self, x: u16, y: u32) -> usize {
        let at = &self.row(y).1;
        at.iter().rposition(|&c| c <= x).unwrap_or(0).min(at.len())
    }
    /// The column after a row's last character.
    fn end(&mut self, y: u32) -> u16 {
        let n = self.len(y);
        self.col((y, n))
    }
    fn col(&mut self, (y, i): (u32, usize)) -> u16 {
        let at = &self.row(y).1;
        match at.get(i) {
            Some(&x) => x,
            None => at.last().map_or(0, |&x| x + 1),
        }
    }
}

impl Copy {
    /// At the program's cursor when the view is live (`top` is then the
    /// live screen's first row), else at the bottom left of the view.
    pub fn enter(t: &Terminal, top: u32, held: bool) -> Self {
        let rows = t.rows().unwrap_or(1).max(1) as u32;
        let (x, y) = if held { (0, top + rows - 1) } else { (t.cursor_x().unwrap_or(0), top + t.cursor_y().unwrap_or(0) as u32) };
        let mut c = Copy { x, y: y.min(total(t) - 1), anchor: None, lines: false, base: top, prompt: None, query: String::new(), up: false, lastcx: 0, lastsx: 0 };
        c.settle(t);
        c
    }

    /// A mouse selection that starts at (x, y).
    pub fn mouse(t: &Terminal, top: u32, x: u16, y: u32) -> Self {
        let mut c = Self::enter(t, top, true);
        c.select_from(x, y, t);
        c
    }

    pub fn y(&self) -> u32 {
        self.y
    }

    pub fn x(&self) -> u16 {
        self.x
    }

    /// The view now starts at `top`; if that is because the rows moved
    /// (old ones trimmed), move with them.
    pub fn rebase(&mut self, top: u32, t: &Terminal) {
        let d = top as i64 - self.base as i64;
        let mv = |y: u32| (y as i64 + d).max(0) as u32;
        self.y = mv(self.y);
        self.anchor = self.anchor.map(|(x, y)| (x, mv(y)));
        self.base = top;
        self.settle(t);
    }

    /// The view was moved on purpose: the rows did not.
    pub fn viewed(&mut self, top: u32) {
        self.base = top;
    }


    /// Keep the cursor between rows `a` and `b` (the view, after a scroll).
    pub fn clamp_rows(&mut self, a: u32, b: u32, t: &Terminal) {
        self.y = self.y.clamp(a, b);
        self.settle(t);
    }

    /// Never rest on the second cell of a wide character, nor off the grid.
    fn settle(&mut self, t: &Terminal) {
        let cols = t.cols().unwrap_or(1).max(1);
        self.y = self.y.min(total(t) - 1);
        self.x = self.x.min(cols - 1);
        if self.x > 0 && wide(t, self.x, self.y) == CellWide::SpacerTail {
            self.x -= 1;
        }
    }

    /// The selection, start and end in reading order, both included.
    pub fn selection(&self, cols: u16) -> Option<((u16, u32), (u16, u32))> {
        let a = self.anchor?;
        let b = (self.x, self.y);
        let (s, e) = if (a.1, a.0) <= (b.1, b.0) { (a, b) } else { (b, a) };
        Some(if self.lines { ((0, s.1), (cols.saturating_sub(1), e.1)) } else { (s, e) })
    }

    /// Only what is selected, without the search.
    pub fn picked(self) -> Copy {
        Copy { query: String::new(), prompt: None, ..self }
    }

    /// Start a selection at (x, y), as a mouse press does.
    fn select_from(&mut self, x: u16, y: u32, t: &Terminal) {
        self.x = x;
        self.y = y;
        self.settle(t);
        self.anchor = Some((self.x, self.y));
        self.lines = false;
    }

    /// Move the cursor to (x, y), as a mouse drag does.
    pub fn move_to(&mut self, x: u16, y: u32, t: &Terminal) {
        self.x = x;
        self.y = y;
        self.settle(t);
    }

    /// Select the word (or run of separators) under (x, y); `line` the row.
    pub fn select_word(&mut self, x: u16, y: u32, line: bool, t: &Terminal) {
        let cols = t.cols().unwrap_or(1).max(1);
        if line {
            self.anchor = Some((0, y));
            self.x = cols - 1;
            self.y = y;
            self.lines = true;
            return;
        }
        let mut r = Rows { t, total: total(t), got: HashMap::new() };
        let i = r.index(x, y).min(r.len(y));
        let c = class(r.at((y, i)));
        let (mut s, mut e) = (i, i);
        while s > 0 && class(r.at((y, s - 1))) == c {
            s -= 1;
        }
        while e + 1 < r.len(y) && class(r.at((y, e + 1))) == c {
            e += 1;
        }
        self.anchor = Some((r.col((y, s)), y));
        self.x = r.col((y, e));
        self.y = y;
        self.lines = false;
        self.settle(t);
    }

    pub fn text(&self, t: &Terminal) -> String {
        let cols = t.cols().unwrap_or(1).max(1);
        let Some((mut s, e)) = self.selection(cols) else { return String::new() };
        let mut r = Rows { t, total: total(t), got: HashMap::new() };
        // A start past the end of its row's text is that row's newline: the
        // library's formatter gives nothing for it, so start on the next row.
        let mut text = String::new();
        if s.1 < e.1 && s.0 >= r.end(s.1) {
            text.push('\n');
            s = (0, s.1 + 1);
        }
        let p = |(x, y): (u16, u32)| Point::Screen(Coordinate { x, y });
        let (Ok(a), Ok(b)) = (t.grid_ref(p(s)), t.grid_ref(p(e))) else { return String::new() };
        let raw = crate::vt::format(t, crate::vt::Format::Plain, false, true, false, Some((a, b))).unwrap_or_default();
        // As tmux: empty rows inside the selection stay, and a selection
        // that reaches past the end of its last row's text ends with a
        // newline; then one trailing newline goes, as with a copy binding that chomps.
        let raw = String::from_utf8_lossy(&raw);
        let lines: Vec<&str> = raw.split('\n').map(|l| l.trim_end_matches([' ', '\r'])).collect();
        text.push_str(&lines.join("\n"));
        // The formatter also drops empty rows at the end of a selection.
        let empty = (s.1 + 1..=e.1).rev().take_while(|&y| r.end(y) == 0).count();
        let have = text.len() - text.trim_end_matches('\n').len();
        text.push_str(&"\n".repeat(empty.saturating_sub(have)));
        if self.lines || e.0 >= r.end(e.1) {
            text.push('\n');
        }
        text.strip_suffix('\n').unwrap_or(&text).to_string()
    }

    /// One key. `top` is the view's first row and `rows` its height; keys
    /// that page (C-u, C-d, C-b, C-f) move `top` too.
    pub fn key(&mut self, t: &Terminal, k: &KeyEv, top: &mut i64, rows: u32) -> Outcome {
        if self.prompt.is_some() {
            self.prompt_key(t, k);
            return Outcome::Stay;
        }
        let cols = t.cols().unwrap_or(1).max(1);
        let plain = k.mods.is_empty() || k.mods == Mods::SHIFT;
        let ch = if plain && !k.text.is_empty() { k.text.chars().next().unwrap_or('\0') } else { '\0' };
        let ctrl = |c: char| k.mods == Mods::CTRL && k.cp == c;
        let mut r = Rows { t, total: total(t), got: HashMap::new() };
        let half = (rows / 2).max(1) as i64;
        let mut page = 0;
        match (ch, k.key) {
            ('h', _) | (_, Key::ArrowLeft) => self.x = self.x.saturating_sub(1),
            ('l', _) | (_, Key::ArrowRight) => {
                let step = if wide(t, self.x, self.y) == CellWide::Wide { 2 } else { 1 };
                if self.x + step < cols {
                    self.x += step;
                }
            }
            ('k', _) | (_, Key::ArrowUp) => self.vertical(&mut r, self.y as i64 - 1),
            ('j', _) | (_, Key::ArrowDown) => self.vertical(&mut r, self.y as i64 + 1),
            ('0', _) | (_, Key::Home) => self.x = 0,
            ('^', _) => {
                let i = (0..r.len(self.y)).find(|&i| r.at((self.y, i)) != ' ').unwrap_or(0);
                self.x = r.col((self.y, i)).min(cols - 1);
            }
            ('$', _) | (_, Key::End) => {
                let n = r.len(self.y);
                self.x = r.col((self.y, n.saturating_sub(1)));
            }
            ('w', _) | ('W', _) => self.word(&mut r, ch == 'W', 'w'),
            ('b', _) | ('B', _) => self.word(&mut r, ch == 'B', 'b'),
            ('e', _) | ('E', _) => self.word(&mut r, ch == 'E', 'e'),
            ('g', _) => (self.x, self.y) = (0, 0),
            ('G', _) => {
                self.y = r.total - 1;
                let n = r.len(self.y);
                self.x = r.col((self.y, n.saturating_sub(1)));
            }
            ('H', _) => (self.x, self.y) = (0, *top as u32),
            ('M', _) => (self.x, self.y) = (0, *top as u32 + (rows - 1) / 2),
            ('L', _) => (self.x, self.y) = (0, *top as u32 + rows - 1),
            _ if ctrl('u') => page = -half,
            _ if ctrl('d') => page = half,
            // A page is the view less two rows, so two stay in sight, as tmux.
            _ if ctrl('b') || k.key == Key::PageUp => page = -(rows.saturating_sub(2).max(1) as i64),
            _ if ctrl('f') || k.key == Key::PageDown => page = rows.saturating_sub(2).max(1) as i64,
            ('v', _) | (' ', _) => {
                self.anchor = Some((self.x, self.y));
                self.lines = false;
            }
            ('V', _) => {
                self.anchor = Some((self.x, self.y));
                self.lines = true;
            }
            ('y', _) | (_, Key::Enter) => {
                if self.anchor.is_none() {
                    return Outcome::Leave;
                }
                return Outcome::Copied(self.text(t));
            }
            ('/', _) | ('?', _) => self.prompt = Some((ch, String::new())),
            ('n', _) => self.find(t, self.up),
            ('N', _) => self.find(t, !self.up),
            // Escape clears a selection first, as in tmux, and leaves when
            // there is none.
            (_, Key::Escape) if self.anchor.is_some() => self.anchor = None,
            ('q', _) | (_, Key::Escape) => return Outcome::Leave,
            _ if ctrl('c') => return Outcome::Leave,
            _ => {}
        }
        if page != 0 {
            // The view moves by the page and the cursor with it, keeping
            // its column the way up and down do.
            *top += page;
            let to = (self.y as i64 + page).clamp(0, r.total as i64 - 1);
            self.vertical(&mut r, to);
        }
        self.settle(t);
        Outcome::Stay
    }

    /// Up or down a row, as tmux's cursor-up and cursor-down.
    fn vertical(&mut self, r: &mut Rows, to: i64) {
        if to < 0 || to >= r.total as i64 {
            return;
        }
        let ox = r.end(self.y);
        if self.x != ox {
            self.lastcx = self.x;
            self.lastsx = ox;
        }
        self.y = to as u32;
        let px = r.end(self.y);
        self.x = self.lastcx;
        if (self.x >= self.lastsx && self.x != px) || self.x > px {
            self.x = px;
        }
    }

    /// Typing a search: Enter runs it, Escape gives up.
    fn prompt_key(&mut self, t: &Terminal, k: &KeyEv) {
        let Some((dir, mut q)) = self.prompt.take() else { return };
        match k.key {
            Key::Enter => {
                if !q.is_empty() {
                    self.query = q;
                }
                self.up = dir == '?';
                if !self.query.is_empty() {
                    self.find(t, self.up);
                }
                return;
            }
            Key::Escape => return,
            _ => edit_line(&mut q, k),
        }
        self.prompt = Some((dir, q));
    }

    /// w, b and e, as tmux's vi keys: a word is a run of letters and digits
    /// or a run of separators; with `big` only spaces separate words.
    fn word(&mut self, r: &mut Rows, big: bool, how: char) {
        let cls = |c: char| if big { (c != ' ') as u8 * 2 } else { class(c) };
        let mut p = (self.y, r.index(self.x, self.y));
        match how {
            'w' => {
                let c = cls(r.at(p));
                while c != 0 && cls(r.at(p)) == c {
                    let Some(n) = r.next(p) else { break };
                    p = n;
                }
                while cls(r.at(p)) == 0 {
                    let Some(n) = r.next(p) else { break };
                    p = n;
                }
            }
            'e' => {
                if let Some(n) = r.next(p) {
                    p = n;
                }
                while cls(r.at(p)) == 0 {
                    let Some(n) = r.next(p) else { break };
                    p = n;
                }
                let c = cls(r.at(p));
                while let Some(n) = r.next(p).filter(|&n| cls(r.at(n)) == c && n.0 == p.0) {
                    p = n;
                }
            }
            _ => {
                if let Some(n) = r.prev(p) {
                    p = n;
                }
                while cls(r.at(p)) == 0 {
                    let Some(n) = r.prev(p) else { break };
                    p = n;
                }
                let c = cls(r.at(p));
                while let Some(n) = r.prev(p).filter(|&n| cls(r.at(n)) == c && n.0 == p.0) {
                    p = n;
                }
            }
        }
        // The end of the last row is not a place to rest.
        if p.1 >= r.len(p.0) && p.1 > 0 {
            p.1 = r.len(p.0) - 1;
        }
        self.y = p.0;
        self.x = r.col(p);
    }

    /// Where the query matches in a row: start and end columns, both
    /// included. All lower case in the query means any case, as tmux does.
    fn hits(&self, chars: &[char], at: &[u16]) -> Vec<(usize, u16, u16)> {
        let fold = !self.query.chars().any(char::is_uppercase);
        let low = |c: char| if fold { c.to_lowercase().next().unwrap_or(c) } else { c };
        let q: Vec<char> = self.query.chars().map(low).collect();
        if q.is_empty() || chars.len() < q.len() {
            return Vec::new();
        }
        let s: Vec<char> = chars.iter().map(|c| low(*c)).collect();
        (0..=s.len() - q.len())
            .filter(|&i| s[i..i + q.len()] == q[..])
            .map(|i| {
                let last = at[i + q.len() - 1];
                let w = if i + q.len() < at.len() && at[i + q.len()] > last + 1 { 1 } else { 0 };
                (i, at[i], last + w)
            })
            .collect()
    }

    /// Every match on the rows shown, as (row of the view, first column,
    /// last column), for drawing.
    pub fn matches(&self, t: &Terminal, top: u32, rows: u32) -> Vec<(u32, u16, u16)> {
        if self.query.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for dy in 0..rows.min(total(t).saturating_sub(top)) {
            let (chars, at) = row_text(t, top + dy);
            out.extend(self.hits(&chars, &at).into_iter().map(|(_, a, b)| (dy, a, b)));
        }
        out
    }

    /// Move to the next match after the cursor (`up`: before it), wrapping
    /// round the history, as tmux's wrap-search.
    fn find(&mut self, t: &Terminal, up: bool) {
        let n = total(t);
        let cols = t.cols().unwrap_or(1).max(1);
        // One pass of the formatter over the whole history finds the rows
        // worth reading cell by cell.
        let all = crate::screen::text(t, Point::Screen(Coordinate { x: 0, y: 0 }), Point::Screen(Coordinate { x: cols - 1, y: n - 1 }), false);
        let lines: Vec<&str> = all.split('\n').collect();
        let fold = !self.query.chars().any(char::is_uppercase);
        let q = if fold { self.query.to_lowercase() } else { self.query.clone() };
        let maybe = |y: u32| lines.get(y as usize).is_some_and(|l| if fold { l.to_lowercase().contains(&q) } else { l.contains(&q) });
        for step in 0..=n {
            let y = if up { (self.y as i64 - step as i64).rem_euclid(n as i64) as u32 } else { (self.y + step) % n };
            if !maybe(y) {
                continue;
            }
            let (chars, at) = row_text(t, y);
            let hits = self.hits(&chars, &at);
            let pick = if up {
                hits.iter().rev().find(|h| step > 0 && step < n || h.1 < self.x)
            } else {
                hits.iter().find(|h| step > 0 && step < n || h.1 > self.x)
            };
            // On the last step the search came round to the cursor's row
            // again: any match there counts except the one it is on.
            let pick = pick.or_else(|| if step == n { hits.iter().find(|h| h.1 != self.x) } else { None });
            if let Some(h) = pick {
                self.x = h.1;
                self.y = y;
                self.settle(t);
                return;
            }
        }
    }
}

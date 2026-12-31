// Pictures that the programs in panes send by the kitty graphics protocol, kept
// for the terminals of those who watch (kb/concepts/kitty-graphics.md). Only
// pictures that placeholder characters stand for: ph moves, covers, clips and
// scrolls those like text, while any other would land where the cursor of the
// whole window is. A program that sends one gets an error it can read. Not here:
// ph's own logos (marks.rs), and which client has got what (render.rs).
use crate::draw::Cell;
use crate::marks::PLACE;
use crate::vt::{Coordinate, Point, StyleColor, Terminal};
use base64::Engine;
use std::sync::atomic::{AtomicU32, Ordering};

/// The longest command: the protocol has 4096 bytes of data in one at most.
const LONGEST: usize = 8 << 10;
/// What is kept for one pane. The oldest go first: they are far up in what it
/// printed, and what they say stays, to be shown in their place. A picture in a
/// file counts as its name.
const MOST: usize = 32 << 20;
const MOST_PICTURES: usize = 4000;
/// Our numbers are 0x60_0000 to 0x7f_ffff. None is a logo's, whose red is 80.
const FIRST: u32 = 0x60_0000;
const NUMBERS: u32 = 0x20_0000;
const NOT_PLAIN: &str = "EINVAL:a picture has letters of base64 only, and plain keys";
static NEXT: AtomicU32 = AtomicU32::new(0);

/// The characters that say which row and which column of a picture a cell has, in
/// their order, from the protocol: 297 in ranges, both ends included.
#[rustfmt::skip]
const MARKS: [(u32, u32); 86] = [
    (0x305, 0x305), (0x30d, 0x30e), (0x310, 0x310), (0x312, 0x312), (0x33d, 0x33f), (0x346, 0x346), (0x34a, 0x34c), (0x350, 0x352), (0x357, 0x357), (0x35b, 0x35b),
    (0x363, 0x36f), (0x483, 0x487), (0x592, 0x595), (0x597, 0x599), (0x59c, 0x5a1), (0x5a8, 0x5a9), (0x5ab, 0x5ac), (0x5af, 0x5af), (0x5c4, 0x5c4), (0x610, 0x617),
    (0x657, 0x65b), (0x65d, 0x65e), (0x6d6, 0x6dc), (0x6df, 0x6e2), (0x6e4, 0x6e4), (0x6e7, 0x6e8), (0x6eb, 0x6ec), (0x730, 0x730), (0x732, 0x733), (0x735, 0x736),
    (0x73a, 0x73a), (0x73d, 0x73d), (0x73f, 0x741), (0x743, 0x743), (0x745, 0x745), (0x747, 0x747), (0x749, 0x74a), (0x7eb, 0x7f1), (0x7f3, 0x7f3), (0x816, 0x819),
    (0x81b, 0x823), (0x825, 0x827), (0x829, 0x82d), (0x951, 0x951), (0x953, 0x954), (0xf82, 0xf83), (0xf86, 0xf87), (0x135d, 0x135f), (0x17dd, 0x17dd), (0x193a, 0x193a),
    (0x1a17, 0x1a17), (0x1a75, 0x1a7c), (0x1b6b, 0x1b6b), (0x1b6d, 0x1b73), (0x1cd0, 0x1cd2), (0x1cda, 0x1cdb), (0x1ce0, 0x1ce0), (0x1dc0, 0x1dc1), (0x1dc3, 0x1dc9), (0x1dcb, 0x1dcc),
    (0x1dd1, 0x1de6), (0x1dfe, 0x1dfe), (0x20d0, 0x20d1), (0x20d4, 0x20d7), (0x20db, 0x20dc), (0x20e1, 0x20e1), (0x20e7, 0x20e7), (0x20e9, 0x20e9), (0x20f0, 0x20f0), (0x2cef, 0x2cf1),
    (0x2de0, 0x2dff), (0xa66f, 0xa66f), (0xa67c, 0xa67d), (0xa6f0, 0xa6f1), (0xa8e0, 0xa8f1), (0xaab0, 0xaab0), (0xaab2, 0xaab3), (0xaab7, 0xaab8), (0xaabe, 0xaabf), (0xaac1, 0xaac1),
    (0xfe20, 0xfe26), (0x10a0f, 0x10a0f), (0x10a38, 0x10a38), (0x1d185, 0x1d189), (0x1d1aa, 0x1d1ad), (0x1d242, 0x1d244),
];

/// Within what one row says: lines end here, since they are not as high as rows.
const BREAK: char = '\u{2028}';

/// The picture that a colour names, without the highest byte.
fn low(c: StyleColor) -> u32 {
    match c {
        StyleColor::Rgb(r, g, b) => u32::from_be_bytes([0, r, g, b]),
        StyleColor::Palette(i) => i as u32,
        StyleColor::None => 0,
    }
}

/// One that no other picture has.
pub fn number() -> u32 {
    FIRST + NEXT.fetch_add(1, Ordering::Relaxed) % NUMBERS
}

fn number_of(mark: char) -> Option<u32> {
    let mut n = 0;
    for (a, b) in MARKS {
        if (a..=b).contains(&(mark as u32)) {
            return Some(n + mark as u32 - a);
        }
        n += b - a + 1;
    }
    None
}

fn mark(mut n: u32) -> Option<char> {
    for (a, b) in MARKS {
        if n <= b - a {
            return char::from_u32(a + n);
        }
        n -= b - a + 1;
    }
    None
}

/// The row, the column and the highest byte of the number, as far as a cell says.
fn says(more: Option<&str>) -> [Option<u32>; 3] {
    let mut m = more.unwrap_or_default().chars().map(number_of);
    [m.next().flatten(), m.next().flatten(), m.next().flatten()]
}

pub struct Picture {
    /// The number the program gave it, and ours, which no other pane has.
    theirs: u32,
    pub ours: u32,
    /// The commands that make a terminal show it, whole ones up to `ready`.
    bytes: Vec<u8>,
    ready: usize,
    /// What it takes in the terminal's memory, as far as we can tell.
    pub size: usize,
    /// How many columns it is shown over, 0 if that was not said.
    cols: usize,
    /// What each of its rows says, if its program told us, for whoever copies it.
    words: Vec<String>,
}

impl Picture {
    /// What a terminal that has the first `had` bytes still lacks.
    pub fn rest(&self, had: usize) -> &[u8] {
        &self.bytes[had.min(self.ready)..self.ready]
    }

    pub fn ready(&self) -> usize {
        self.ready
    }

    /// The program's keys with our number, and no answer asked for: it would
    /// come to the client, as typing.
    fn named(&self, keys: &[(&str, &str)]) -> String {
        let rest: String = keys.iter().filter(|k| !matches!(k.0, "i" | "I" | "q" | "p")).map(|(k, v)| format!(",{k}={v}")).collect();
        format!("i={},q=2{rest}", self.ours)
    }

    fn add(&mut self, keys: &str, data: &[u8], whole: bool) {
        for part in [b"\x1b_G", keys.as_bytes(), data, b"\x1b\\"] {
            self.bytes.extend_from_slice(part);
        }
        if whole {
            self.ready = self.bytes.len();
        }
    }
}

#[derive(Default)]
pub struct Pictures {
    /// A command that is still coming in: one can take many reads.
    apc: Vec<u8>,
    /// Pieces of the last picture follow: the number to answer to, and how.
    open: Option<(u32, Quiet)>,
    pub all: Vec<Picture>,
    /// Another picture has a number that is on the screen.
    pub changed: bool,
    /// What the program is told, as typing.
    pub answer: Vec<u8>,
}

/// What a program wants to hear (`q`): all, only what went wrong, nothing.
type Quiet = u8;

impl Pictures {
    /// Look for commands in what a program prints. Nearly nothing for one that
    /// sends none. `shows`: a window shows pictures now.
    pub fn feed(&mut self, mut b: &[u8], shows: bool) {
        while let Some(&c) = b.first() {
            match self.apc.len() {
                0 => {
                    let Some(at) = b.iter().position(|c| *c == 0x1b) else { return };
                    b = &b[at..];
                }
                1 if c != b'_' => {
                    self.apc.clear();
                    continue;
                }
                2 if c != b'G' && c != b'p' => {
                    self.apc.clear();
                    continue;
                }
                _ => {}
            }
            self.apc.push(b[0]);
            b = &b[1..];
            if self.apc.ends_with(b"\x1b\\") {
                let apc = std::mem::take(&mut self.apc);
                let inside = &apc[2..apc.len() - 2];
                match inside.strip_prefix(b"G") {
                    Some(c) => self.command(c, shows),
                    None => self.worded(inside),
                }
            } else if self.apc.len() > LONGEST {
                self.apc.clear();
                if let Some((id, q)) = self.open.take() {
                    self.all.pop();
                    self.tell(id, q, "EFBIG:a command has 4096 bytes of data at most");
                }
            }
        }
    }

    fn tell(&mut self, id: u32, q: Quiet, what: &str) {
        if q == 0 || (q == 1 && what != "OK") {
            self.answer.extend_from_slice(format!("\x1b_Gi={id};{what}\x1b\\").as_bytes());
        }
    }

    fn command(&mut self, c: &[u8], shows: bool) {
        let end = c.iter().position(|c| *c == b';').unwrap_or(c.len());
        // Keys and data go to the owner's terminal as they came, past the grid: any other
        // byte could end the picture early there, and the rest would be orders of its own.
        let plain = c[..end].iter().all(|b| b.is_ascii_alphanumeric() || b"=,._-".contains(b)) && c[end..].iter().skip(1).all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(b));
        if !plain && let Some((id, q)) = self.open.take() {
            self.all.pop();
            return self.tell(id, q, NOT_PLAIN);
        }
        let Ok(head) = std::str::from_utf8(&c[..end]) else { return };
        let keys: Vec<(&str, &str)> = head.split(',').filter_map(|k| k.split_once('=')).collect();
        let key = |k: &str| keys.iter().find(|x| x.0 == k).map(|x| x.1);
        let more = key("m") == Some("1");
        let Some(id) = key("i").and_then(|i| i.parse::<u32>().ok()).filter(|i| *i > 0) else {
            if key("a") == Some("d") {
                self.delete(key("d"), None);
            } else if let (Some((id, q)), None) = (self.open, key("a")) {
                if let Some(p) = self.all.last_mut() {
                    p.add(&format!("q=2,m={}", more as u8), &c[end..], !more);
                }
                if !more {
                    self.open = None;
                }
                self.limit(id, q, !more);
            }
            return; // one with no number can't be placed by characters, or answered
        };
        let q = key("q").and_then(|q| q.parse().ok()).unwrap_or(0);
        let placed = key("U") == Some("1");
        let cols = key("c").and_then(|c| c.parse().ok()).unwrap_or(0);
        let action = key("a").unwrap_or("t");
        let wrong = match (action, key("t").unwrap_or("d")) {
            _ if !plain => NOT_PLAIN,
            ("d", _) => return self.delete(key("d"), Some(id)),
            ("t" | "T" | "p" | "q", _) if key("o").is_some_and(|o| o != "z") => "EINVAL:no such compression",
            // Both are gone once one window has read them, and there may be two.
            ("t" | "T" | "q", "t" | "s") => "EINVAL:ph takes pictures as data (t=d) or by a file that stays (t=f)",
            ("T" | "p" | "q", _) if !placed => "EINVAL:ph shows only pictures placed by characters (U=1)",
            ("q", _) if !shows => "ENOTSUP:no window that shows pictures",
            ("t" | "T" | "p" | "q", _) => "",
            _ => "EINVAL:ph has no moving pictures",
        };
        if !wrong.is_empty() {
            return self.tell(id, q, wrong);
        }
        match action {
            "q" => self.tell(id, q, "OK"),
            "p" => {
                let found = self.all.iter_mut().find(|p| p.theirs == id).map(|p| {
                    p.cols = cols;
                    p.add(&p.named(&keys), b"", true);
                });
                self.tell(id, q, if found.is_some() { "OK" } else { "ENOENT:no such picture" });
            }
            _ => {
                self.all.retain(|p| p.theirs != id);
                let ours = number();
                let mut p = Picture { theirs: id, ours, bytes: Vec::new(), ready: 0, size: size(&keys, c.get(end + 1..).unwrap_or_default()), cols: 0, words: Vec::new() };
                p.cols = cols;
                p.add(&p.named(&keys), &c[end..], !more);
                self.all.push(p);
                self.changed = true;
                self.open = more.then_some((id, q));
                self.limit(id, q, !more);
            }
        }
    }

    fn delete(&mut self, what: Option<&str>, id: Option<u32>) {
        let had = self.all.len();
        match (what.unwrap_or("a"), id) {
            ("a" | "A", _) => self.all.clear(),
            ("i" | "I", Some(id)) => self.all.retain(|p| p.theirs != id),
            _ => {}
        }
        self.changed |= self.all.len() < had;
    }

    /// Keep no more than we want of one pane, and say how the last picture did.
    fn limit(&mut self, id: u32, q: Quiet, whole: bool) {
        let mut sum: usize = self.all.iter().map(|p| p.bytes.len()).sum();
        let last = self.all.len().saturating_sub(1);
        for p in self.all.iter_mut().take(last) {
            if sum <= MOST {
                break;
            }
            sum -= std::mem::take(&mut p.bytes).len();
            self.changed |= p.ready > 0;
            (p.ready, p.size) = (0, 0);
        }
        let many = self.all.len().saturating_sub(MOST_PICTURES);
        let mut n = 0;
        self.all.retain(|p| {
            n += 1;
            n > many && (p.ready > 0 || n > last || !p.words.is_empty())
        });
        if sum > MOST {
            self.all.clear();
            self.open = None;
            self.tell(id, q, "EFBIG:ph keeps 32 MB of pictures for a pane");
        } else if whole {
            self.tell(id, q, "OK");
        }
    }

    /// `ph;NUMBER;TEXT`: what the rows of a picture say, a line for each.
    fn worded(&mut self, c: &[u8]) {
        let mut parts = std::str::from_utf8(c).unwrap_or_default().splitn(3, ';');
        let (Some("ph"), Some(id), Some(text)) = (parts.next(), parts.next().and_then(|i| i.parse::<u32>().ok()), parts.next()) else { return };
        let Ok(text) = base64::engine::general_purpose::STANDARD.decode(text) else { return };
        if let Some(p) = self.all.iter_mut().find(|p| p.theirs == id) {
            // With each line of it ph tells nobody but who copies: no controls.
            p.words = String::from_utf8_lossy(&text).split('\n').map(|l| l.chars().filter(|c| !c.is_control()).collect()).collect();
        }
    }

    /// Give the placeholders in a row our numbers, and each its own row and
    /// column, so that what covers a part of the row does not shift the rest. One
    /// that names no picture is a blank, or it could show that of another pane. In a
    /// pane that became narrower than the picture its rows are broken, as those of
    /// any text, and it would show in slices: then each cell has a letter of what
    /// the picture says, until there is room again. So also for one that was let go.
    pub fn place(&self, row: &mut [Cell]) {
        // The picture of the cell before, with its number, row and column.
        let mut last: Option<(usize, u32, u32, u32)> = None;
        let wide = row.len();
        for c in row {
            let before = last.take();
            if c.ch != PLACE || crate::draw::is_logo(c) {
                continue;
            }
            let [row, col, high] = says(c.more.as_deref());
            let low = low(c.st.fg_color);
            let same = before.filter(|l| l.1 & 0xff_ffff == low && row.is_none_or(|r| r == l.2) && col.is_none_or(|c| c == l.3 + 1) && high.is_none_or(|h| h == l.1 >> 24));
            let id = high.map(|h| low | h << 24).or(same.map(|l| l.1)).unwrap_or(low);
            let (row, col) = (row.or(same.map(|l| l.2)).unwrap_or(0), col.or(same.map(|l| l.3 + 1)).unwrap_or(0));
            let Some(i) = same.map(|l| l.0).or_else(|| self.all.iter().rposition(|p| p.theirs == id)) else {
                (c.ch, c.more) = ('\0', None);
                continue;
            };
            last = Some((i, id, row, col));
            let p = &self.all[i];
            if (p.cols > wide || p.bytes.is_empty()) && !p.words.is_empty() {
                let ch = p.words.get(row as usize).and_then(|w| w.chars().nth(col as usize)).filter(|c| *c != BREAK && crate::vt::columns(c.encode_utf8(&mut [0; 4])) == 1).unwrap_or('\0');
                (c.ch, c.more, c.st.fg_color) = (ch, None, StyleColor::None);
                continue;
            }
            let [_, r, g, b] = p.ours.to_be_bytes();
            (c.st.fg_color, c.st.underline) = (StyleColor::Rgb(r, g, b), false);
            // Past the last column that has a mark the one before says it.
            c.more = mark(row).zip(mark(col)).map(|(r, c)| [r, c].iter().collect::<String>().into());
        }
    }

    /// `text` is what a terminal gives from the cell `from` to the row `to` (in
    /// screen space). Where that has placeholders, put what the picture says there. A row that
    /// it says nothing of is left out: lines of print are not as high as rows.
    pub fn text(&self, t: &Terminal, text: String, from: (u16, u32), to: u32) -> String {
        if !text.contains(PLACE) {
            return text;
        }
        // Where in their lines the pictures start; a row is looked at only there.
        let mut at: Vec<u16> = text.split('\n').filter_map(|l| l.chars().position(|c| c == PLACE)).flat_map(|x| [x as u16, x as u16 + from.0]).collect();
        at.sort_unstable();
        at.dedup();
        let mut rows = (from.1..=to).filter_map(|y| at.iter().find_map(|&x| self.says(t, x, y)));
        let line = |l: &str| {
            if !l.contains(PLACE) {
                return Some(l.to_string());
            }
            let mut start = l.chars();
            if start.next() == Some(PLACE) && says(Some(&start.as_str().chars().take(2).collect::<String>()))[1].is_some_and(|c| c > 0) {
                return None; // the rest of a row that was broken, as in `says`
            }
            let said = rows.next().unwrap_or_default();
            // The marks go with the characters they belong to.
            let mut mine = false;
            let left: String = l.chars().filter(|c| {
                mine = *c == PLACE || (mine && number_of(*c).is_some());
                !mine
            }).collect();
            let whole = said.clone().unwrap_or_default() + &left;
            // It can say that lines break within one.
            (said.is_none_or(|s| !s.is_empty()) || !left.trim_end().is_empty()).then(|| whole.trim_end().replace(BREAK, "\n"))
        };
        text.split('\n').filter_map(line).collect::<Vec<_>>().join("\n")
    }

    /// If a cell has a picture, what that says in this row, if its program told us.
    fn says(&self, t: &Terminal, x: u16, y: u32) -> Option<Option<String>> {
        let cell = t.grid_ref(Point::Screen(Coordinate { x, y })).ok()?;
        let mut buf = ['\0'; 16];
        let n = cell.graphemes(&mut buf).ok()?;
        if buf[0] != PLACE {
            return None;
        }
        let more: String = buf[1..n.max(1)].iter().collect();
        let [r, col, high] = says(Some(&more));
        if x == 0 && col.is_some_and(|c| c > 0) {
            return None; // the rest of a row that was broken
        }
        let low = low(cell.style().ok()?.fg_color);
        let r = r.unwrap_or(0) as usize;
        Some(self.all.iter().find(|p| p.theirs == low | high.unwrap_or(0) << 24).filter(|p| !p.words.is_empty()).map(|p| p.words.get(r).cloned().unwrap_or_default()))
    }
}

/// How much memory a picture takes where it is drawn. A PNG says its size in its
/// first bytes; of one in a file we do not know, so it counts as a screenful.
fn size(keys: &[(&str, &str)], data: &[u8]) -> usize {
    let n = |k: &str| keys.iter().find(|x| x.0 == k).and_then(|x| x.1.parse::<usize>().ok()).unwrap_or(0).min(20_000);
    if n("s") * n("v") > 0 {
        return n("s") * n("v") * 4;
    }
    let head = data.get(..32).and_then(|d| base64::engine::general_purpose::STANDARD.decode(d).ok()).filter(|d| d.starts_with(b"\x89PNG"));
    let of = |d: &[u8]| (u32::from_be_bytes([d[0], d[1], d[2], d[3]]) as usize).min(20_000);
    head.map_or(16 << 20, |d| of(&d[16..20]) * of(&d[20..24]) * 4)
}

/// The number of the picture that a cell of a frame shows a part of.
pub fn drawn(c: &Cell) -> Option<u32> {
    match c.st.fg_color {
        StyleColor::Rgb(r, g, b) if c.ch == PLACE => Some(u32::from_be_bytes([0, r, g, b])).filter(|n| (FIRST..FIRST + NUMBERS).contains(n)),
        _ => None,
    }
}

/// Whether a cell shows the part of a picture right of that of the cell before
/// it: the terminal takes that for granted, so nothing need be said.
pub fn follows(before: Option<&Cell>, c: &Cell) -> bool {
    let Some(b) = before.filter(|b| b.ch == PLACE && b.st == c.st) else { return false };
    let ([row, col, _], [r, k, _]) = (says(b.more.as_deref()), says(c.more.as_deref()));
    c.more.is_none() || (row == r && col.zip(k).is_some_and(|(a, b)| a + 1 == b))
}

/// Take a picture away from a terminal.
pub fn delete(ours: u32) -> String {
    format!("\x1b_Ga=d,d=I,i={ours},q=2\x1b\\")
}

// Input from the client's outer terminal (kitty keyboard flag 1, bracketed
// paste) decoded into events, and keys encoded again for one pane with
// libghostty-vt's key encoder, set from that pane's terminal modes.
// Replies to the client's own queries never become events.
use crate::vt::{self, Key, Mods, Terminal};
use crate::clock::Instant;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Key(KeyEv),
    Paste(Vec<u8>),
    Mouse(MouseEv),
    Focus(bool), // the outer terminal's window gained or lost focus
    Other,
}

/// An SGR mouse report from the outer terminal: the button code as sent
/// (64 and up is the wheel, +32 is motion), 0-based cell, press or release.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouseEv {
    pub b: u32,
    pub x: i32,
    pub y: i32,
    /// Where in the window in pixels, if the client's terminal was asked for that.
    pub px: Option<(i32, i32)>,
    pub press: bool,
}

impl MouseEv {
    /// The pointer moved with no button down.
    pub fn hovers(&self) -> bool {
        self.b & 99 == 35
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyEv {
    pub key: Key,
    pub mods: Mods,
    pub text: String, // what the key types, "" for functional keys
    pub cp: char,     // unshifted codepoint, '\0' for functional keys
}

impl KeyEv {
    pub fn is(&self, cp: char, mods: Mods) -> bool {
        self.cp == cp && self.mods == mods
    }
    fn func(key: Key, mods: Mods) -> Self {
        KeyEv { key, mods, text: String::new(), cp: '\0' }
    }
}

const PASTE_END: &[u8] = b"\x1b[201~";
/// A paste or a sequence that has started is held until it completes, however
/// it was cut on the way. After this long with no input at all its end is
/// taken as lost, as in tmux: a paste is pasted as far as it came and a
/// sequence is dropped, so one lost byte cannot swallow every later key.
const HOLD: Duration = Duration::from_secs(5);
/// A lone ESC with nothing after it for this long is the Escape key, from a
/// terminal without kitty keys.
const ESC_TIMEOUT: Duration = Duration::from_millis(50);
const MAX_PENDING: usize = 1 << 20;

#[derive(Default)]
pub struct Decoder {
    buf: Vec<u8>,
    in_paste: bool,
    last: Option<Instant>, // when the last input arrived
    /// The terminal has kitty keys, where Escape is `ESC [ 27 u`: a lone ESC
    /// is then always the start of something.
    kitty: bool,
}

pub fn key_from_cp(cp: u32, mods: Mods) -> KeyEv {
    let func = |k| KeyEv::func(k, mods);
    match cp {
        13 => return func(Key::Enter),
        9 => return func(Key::Tab),
        127 | 8 => return func(Key::Backspace),
        27 => return func(Key::Escape),
        _ => {}
    }
    let Some(c) = char::from_u32(cp) else { return func(Key::Unidentified) };
    let mut mods = mods;
    let lc = if c.is_ascii_uppercase() {
        mods |= Mods::SHIFT;
        c.to_ascii_lowercase()
    } else {
        c
    };
    let key = match lc {
        'a'..='z' => Key::letter(lc as u32 - 'a' as u32),
        '0'..='9' => Key::digit(lc as u32 - '0' as u32),
        '`' => Key::Backquote,
        '-' => Key::Minus,
        '=' => Key::Equal,
        '[' => Key::BracketLeft,
        ']' => Key::BracketRight,
        '\\' => Key::Backslash,
        ';' => Key::Semicolon,
        '\'' => Key::Quote,
        ',' => Key::Comma,
        '.' => Key::Period,
        '/' => Key::Slash,
        ' ' => Key::Space,
        _ => Key::Unidentified,
    };
    KeyEv { key, mods, text: c.to_string(), cp: lc }
}

/// xterm/kitty modifier parameter (1 + bits).
fn xmods(p: &str) -> Mods {
    let n: u32 = p.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(1);
    let n = n.saturating_sub(1);
    let mut m = Mods::empty();
    if n & 1 != 0 {
        m |= Mods::SHIFT;
    }
    if n & 2 != 0 {
        m |= Mods::ALT;
    }
    if n & 4 != 0 {
        m |= Mods::CTRL;
    }
    if n & 8 != 0 {
        m |= Mods::SUPER;
    }
    m
}

fn final_key(f: u8) -> Option<Key> {
    Some(match f {
        b'A' => Key::ArrowUp,
        b'B' => Key::ArrowDown,
        b'C' => Key::ArrowRight,
        b'D' => Key::ArrowLeft,
        b'H' => Key::Home,
        b'F' => Key::End,
        b'P' => Key::F1,
        b'Q' => Key::F2,
        b'R' => Key::F3,
        b'S' => Key::F4,
        _ => return None,
    })
}

fn tilde_key(n: u32) -> Option<Key> {
    Some(match n {
        1 | 7 => Key::Home,
        2 => Key::Insert,
        3 => Key::Delete,
        4 | 8 => Key::End,
        5 => Key::PageUp,
        6 => Key::PageDown,
        11 => Key::F1,
        12 => Key::F2,
        13 => Key::F3,
        14 => Key::F4,
        15 => Key::F5,
        17 => Key::F6,
        18 => Key::F7,
        19 => Key::F8,
        20 => Key::F9,
        21 => Key::F10,
        23 => Key::F11,
        24 => Key::F12,
        _ => return None,
    })
}

enum One {
    More,             // need more bytes
    Skip(usize),      // consumed, no event
    Evs(usize, Vec<Ev>),
}

impl Decoder {
    pub fn new(kitty: bool) -> Self {
        Decoder { kitty, ..Default::default() }
    }

    pub fn feed(&mut self, b: &[u8]) -> Vec<Ev> {
        let now = Instant::now();
        let mut out = self.flush_stale(now);
        self.last = Some(now);
        self.buf.extend_from_slice(b);
        self.run(&mut out);
        if self.buf.len() > MAX_PENDING {
            if self.in_paste {
                // Pass on what came so far and stay in the paste. Not cut
                // inside a character or in what may be half an end marker.
                let mut cut = self.buf.len() - PASTE_END.len();
                while cut > 1 && self.buf[cut] & 0xc0 == 0x80 {
                    cut -= 1;
                }
                out.push(Ev::Paste(self.buf.drain(..cut).collect()));
            } else {
                self.buf.clear(); // garbage that never completes a sequence
            }
        }
        out
    }

    /// Decode everything complete in the buffer. It walks an offset and drops
    /// the decoded bytes once at the end: removing each key from the front as
    /// it went made one big input take time growing with the square of its size.
    fn run(&mut self, out: &mut Vec<Ev>) {
        let mut at = 0;
        while at < self.buf.len() {
            if self.in_paste {
                let Some(i) = find(&self.buf[at..], PASTE_END) else { break };
                out.push(Ev::Paste(self.buf[at..at + i].to_vec()));
                at += i + PASTE_END.len();
                self.in_paste = false;
                continue;
            }
            match self.one(at) {
                One::More => break,
                One::Skip(n) => at += n,
                One::Evs(n, evs) => {
                    at += n;
                    out.extend(evs);
                }
            }
        }
        self.buf.drain(..at);
    }

    /// Escape, or Alt with a letter that also begins a reply: a terminal without kitty keys says no more.
    fn lone_esc(&self) -> bool {
        !self.kitty && !self.in_paste && matches!(self.buf[..], [0x1b] | [0x1b, b']' | b'P' | b'_'])
    }

    /// When to stop waiting for the rest of what has started, if anything has.
    pub fn due(&self) -> Option<Instant> {
        let wait = if self.lone_esc() { ESC_TIMEOUT } else { HOLD };
        self.last.filter(|_| !self.buf.is_empty() || self.in_paste).map(|l| l + wait)
    }

    /// Called on a timer: what has waited long enough ends here.
    pub fn flush_stale(&mut self, now: Instant) -> Vec<Ev> {
        if self.due().is_none_or(|d| now < d) {
            return Vec::new();
        }
        let esc = self.lone_esc();
        let b = std::mem::take(&mut self.buf);
        if std::mem::take(&mut self.in_paste) {
            vec![Ev::Paste(b)]
        } else if esc {
            vec![Ev::Key(b.get(1).map_or(key_from_cp(27, Mods::empty()), |c| key_from_cp(*c as u32, Mods::ALT)))]
        } else {
            Vec::new()
        }
    }

    fn one(&mut self, at: usize) -> One {
        let b = &self.buf[at..];
        let c = b[0];
        if c != 0x1b {
            let k = match c {
                0x0d => Some(key_from_cp(13, Mods::empty())),
                0x09 => Some(key_from_cp(9, Mods::empty())),
                0x7f => Some(key_from_cp(127, Mods::empty())),
                0 => Some(key_from_cp(' ' as u32, Mods::CTRL)),
                1..=26 => Some(key_from_cp((b'a' + c - 1) as u32, Mods::CTRL)),
                28..=31 => Some(key_from_cp(b"\\]^/"[(c - 28) as usize] as u32, Mods::CTRL)),
                _ => None,
            };
            if let Some(k) = k {
                return One::Evs(1, vec![Ev::Key(k)]);
            }
            let n = utf8_len(c);
            if n == 0 {
                return One::Skip(1); // stray continuation byte
            }
            if b.len() < n {
                return One::More;
            }
            return match std::str::from_utf8(&b[..n]).ok().and_then(|s| s.chars().next()) {
                Some(ch) => One::Evs(n, vec![Ev::Key(key_from_cp(ch as u32, Mods::empty()))]),
                None => One::Skip(1),
            };
        }
        if b.len() < 2 {
            return One::More;
        }
        match b[1] {
            b'[' => {
                let mut i = 2;
                while i < b.len() && (0x20..=0x3f).contains(&b[i]) {
                    i += 1;
                    if i > 64 {
                        return One::Skip(i); // absurdly long: drop it
                    }
                }
                if i >= b.len() {
                    return One::More;
                }
                let params = String::from_utf8_lossy(&b[2..i]).into_owned();
                let fin = b[i];
                let n = i + 1;
                match self.csi(&params, fin) {
                    Some(evs) => One::Evs(n, evs),
                    None => One::Skip(n),
                }
            }
            b'O' => {
                if b.len() < 3 {
                    return One::More;
                }
                match final_key(b[2]) {
                    Some(k) => One::Evs(3, vec![Ev::Key(KeyEv::func(k, Mods::empty()))]),
                    None => One::Skip(3),
                }
            }
            0x1b => One::Evs(1, vec![Ev::Key(key_from_cp(27, Mods::empty()))]),
            // A reply as OSC, DCS or APC: what a program made the terminal say must not be typed.
            // It ends with ST, an OSC also with BEL, and one that lost its end at the next ESC.
            b']' | b'P' | b'_' => match b[2..].iter().position(|c| *c == 0x1b || (*c == 7 && b[1] == b']')).map(|i| i + 2) {
                Some(i) if b[i] == 7 => One::Skip(i + 1),
                Some(i) if i + 1 < b.len() => One::Skip(if b[i + 1] == b'\\' { i + 2 } else { i }),
                _ => One::More,
            },
            _ => {
                // ESC + key: alt in the legacy encoding.
                match self.one(at + 1) {
                    One::More => One::More,
                    One::Skip(n) => One::Skip(n + 1),
                    One::Evs(n, mut evs) => {
                        for e in evs.iter_mut() {
                            if let Ev::Key(k) = e {
                                k.mods |= Mods::ALT;
                            }
                        }
                        One::Evs(n + 1, evs)
                    }
                }
            }
        }
    }

    fn csi(&mut self, params: &str, fin: u8) -> Option<Vec<Ev>> {
        if params == "200" && fin == b'~' {
            self.in_paste = true;
            return None;
        }
        if let Some(p) = params.strip_prefix('<').filter(|_| fin == b'M' || fin == b'm') {
            let n: Vec<i32> = p.split(';').map(|v| v.parse().unwrap_or(0)).collect();
            if n.len() != 3 {
                return Some(vec![Ev::Other]);
            }
            return Some(vec![Ev::Mouse(MouseEv { b: n[0].max(0) as u32, x: n[1] - 1, y: n[2] - 1, px: None, press: fin == b'M' })]);
        }
        if params.is_empty() && (fin == b'I' || fin == b'O') {
            return Some(vec![Ev::Focus(fin == b'I')]);
        }
        if fin == b'R' && params.split(';').next().and_then(|v| v.parse::<u32>().ok()).is_some_and(|r| r > 1) {
            return None; // a cursor position report, not F3 (which is always row 1)
        }
        if params.starts_with('?') || params.starts_with('>') || params.starts_with('=') {
            return None; // a reply to one of the client's queries: never typing
        }
        let f: Vec<&str> = params.split(';').collect();
        let mods = f.get(1).map(|m| xmods(m)).unwrap_or(Mods::empty());
        let num = |s: &str| s.split(':').next().and_then(|x| x.parse::<u32>().ok());
        match fin {
            b'u' => {
                if f.get(1).is_some_and(|m| m.contains(":3")) {
                    return None; // key release
                }
                let code = num(f[0])?;
                Some(vec![Ev::Key(key_from_cp(code, mods))])
            }
            b'~' => {
                let n = num(f[0])?;
                if n == 27 && f.len() == 3 {
                    let code = num(f[2])?;
                    return Some(vec![Ev::Key(key_from_cp(code, mods))]);
                }
                tilde_key(n).map(|k| vec![Ev::Key(KeyEv::func(k, mods))])
            }
            b'Z' => Some(vec![Ev::Key(KeyEv::func(Key::Tab, Mods::SHIFT))]),
            _ => final_key(fin).map(|k| vec![Ev::Key(KeyEv::func(k, mods))]),
        }
    }
}

fn utf8_len(c: u8) -> usize {
    match c {
        0x00..=0x7f => 1,
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => 0,
    }
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

/// A key event as the pane's program expects it, from its terminal's modes.
pub fn encode_for(t: &Terminal, e: &KeyEv) -> Vec<u8> {
    let shift_made_capital = !e.text.is_empty() && e.mods.contains(Mods::SHIFT) && e.text != e.text.to_lowercase();
    let consumed = if shift_made_capital { Mods::SHIFT } else { Mods::empty() };
    vt::encode_key(t, e.key, e.mods, consumed, &e.text, e.cp)
}

/// One key in a line being typed on the status line: C-u empties it.
pub fn edit_line(q: &mut String, k: &KeyEv) {
    match k.key {
        Key::Backspace => {
            q.pop();
        }
        _ if k.mods == Mods::CTRL && k.cp == 'u' => q.clear(),
        _ if k.mods.is_empty() || k.mods == Mods::SHIFT => q.push_str(&k.text),
        _ => {}
    }
}

/// A named key ("C-c", "S-Enter", "M-x", "Up", "a") as a key event.
pub fn named_key(spec: &str) -> Option<KeyEv> {
    let mut mods = Mods::empty();
    let mut s = spec;
    while s.len() > 2 && s.as_bytes()[1] == b'-' {
        match s.as_bytes()[0] {
            b'C' => mods |= Mods::CTRL,
            b'S' => mods |= Mods::SHIFT,
            b'M' => mods |= Mods::ALT,
            _ => return None,
        }
        s = &s[2..];
    }
    let f = |k| Some(KeyEv::func(k, mods));
    match s {
        "Enter" => f(Key::Enter),
        "Tab" => f(Key::Tab),
        "Escape" => f(Key::Escape),
        "Backspace" => f(Key::Backspace),
        "Up" => f(Key::ArrowUp),
        "Down" => f(Key::ArrowDown),
        "Left" => f(Key::ArrowLeft),
        "Right" => f(Key::ArrowRight),
        "Home" => f(Key::Home),
        "End" => f(Key::End),
        "PageUp" => f(Key::PageUp),
        "PageDown" => f(Key::PageDown),
        "Space" => Some(text_key(' ', Key::Space, mods)),
        "Backslash" => Some(text_key('\\', Key::Backslash, mods)),
        _ if s.chars().count() == 1 && !s.contains(|c: char| c.is_control() || c.is_whitespace()) => {
            let c = s.chars().next()?;
            let k = key_from_cp(c as u32, Mods::empty()).key;
            Some(text_key(c, k, mods))
        }
        _ => None,
    }
}

fn text_key(c: char, key: Key, mods: Mods) -> KeyEv {
    let text = if mods.contains(Mods::SHIFT) {
        c.to_ascii_uppercase().to_string()
    } else if mods.contains(Mods::CTRL) {
        String::new()
    } else {
        c.to_string()
    };
    KeyEv { key, mods, text, cp: c }
}

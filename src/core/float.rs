// The one picture over all panes, which a feed gives (`float`): shown above the text, so that no letter
// round it is lost, and away while anything asks for him. Any plugin can give it, so ph bounds its size and
// what the mouse does. How it looks and moves is the feed's. Not here: when a frame is drawn (render.rs).
use super::{Core, Pane, dialog};
use super::keys::Drag;
use super::render::Client;
use crate::draw::Cursor;
use crate::input::MouseEv;
use crate::layout::{self, Rect};
use crate::pictures;
use crate::proto::{Req, frame};
use crate::state::State;
use base64::Engine;
use serde_json::{Value, json};

/// The most columns and rows: a ghost of 10 by 5 with its bubble beside it. And the most cells that take the mouse.
const MOST: (usize, usize) = (40, 5);
const HAND: usize = 50;
/// Of its picture, just above the ghost with its longest joke, which is 800 by 200.
const PIXELS: u64 = 200_000;

pub(super) struct Float {
    pub(super) feed: String,
    png: String,
    /// Another one for another picture.
    id: u32,
    /// A character for each cell of it: `#` takes the mouse, and any other leaves it to the pane.
    shape: Vec<String>,
    /// Its corner in cells of the window, which may be between two.
    at: (f64, f64),
    /// Whether it is to be seen now, for the mouse.
    pub(super) shown: bool,
    /// The insides of the panes in front, as its feed was told them.
    told: Vec<[i32; 4]>,
}

impl Core {
    /// `float`: all of it anew each time but the picture, and with no shape it goes.
    pub(super) fn feed_float(&mut self, feed: &str, r: &Req) -> Result<(), String> {
        let was = self.float.as_ref();
        if let Some(f) = was.filter(|f| f.feed != feed) {
            return Err(format!("{} floats already, and there is one at a time", f.feed));
        }
        if r.shape.is_empty() {
            self.float = None;
            return Ok(());
        }
        let wide = r.shape[0].len();
        if wide == 0 || wide > MOST.0 || r.shape.len() > MOST.1 || r.shape.iter().any(|s| s.len() != wide) || r.shape.concat().matches('#').count() > HAND {
            return Err(format!("a float needs shape, at most {} rows of {} characters, all as long, and {HAND} of them # at most: the cells that take the mouse", MOST.1, MOST.0));
        }
        // Decoded only for its header, which says its size: it goes to a terminal as it came, and there a small file can
        // unpack to gigabytes. IHDR has to come first, or the size would be read from something else.
        let side = |b: &[u8], at: usize| b.get(at..at + 4).map_or(u64::MAX, |n| n.iter().fold(0, |all, x| all << 8 | *x as u64));
        let small = |b: Vec<u8>| b.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") && side(&b, 16).saturating_mul(side(&b, 20)) <= PIXELS;
        let png = |p: &String| p.len() <= 1 << 20 && base64::engine::general_purpose::STANDARD.decode(p).is_ok_and(small);
        let (png, id) = match was.filter(|f| r.picture.is_empty() || f.png == r.picture) {
            Some(f) => (f.png.clone(), f.id),
            None if png(&r.picture) => (r.picture.clone(), pictures::number()),
            None => return Err(format!("a float needs picture, a PNG in base64 of at most 1 MB and {PIXELS} pixels")),
        };
        let (shown, told) = self.float.take().map(|f| (f.shown, f.told)).unwrap_or_default();
        self.float = Some(Float { feed: feed.into(), png, id, shape: r.shape.clone(), at: r.place, shown, told });
        self.keep_float();
        Ok(())
    }

    /// Never over the tab row, the status line or the sidebar, where it is said who asks.
    fn keep_float(&mut self) {
        let a = self.area();
        let Some(f) = &mut self.float else { return };
        let within = |at: f64, from: i32, room: i32, size: usize| at.min((from + room - size as i32) as f64).max(from as f64);
        f.at = (within(f.at.0, a.x, a.w, f.shape[0].len()), within(f.at.1, a.y, a.h, f.shape.len()));
    }

    /// Whether it may be seen: under nothing that opens, and not where he types, selects or is asked.
    pub(super) fn float_shows(&mut self, cursor: &Cursor) -> bool {
        self.keep_float();
        let Some(f) = &self.float else { return false };
        let a = self.area();
        if f.shape[0].len() as i32 > a.w || f.shape.len() as i32 > a.h {
            return false; // it would cover what says who asks
        }
        // Between two cells it touches one more.
        let end = |at: f64, size: usize| (at + size as f64).ceil() as i32 - at as i32;
        let b = Rect { x: f.at.0 as i32, y: f.at.1 as i32, w: end(f.at.0, f.shape[0].len()), h: end(f.at.1, f.shape.len()) };
        let over = |r: Rect| r.x < b.x + b.w && b.x < r.x + r.w && r.y < b.y + b.h && b.y < r.y + r.h;
        let asks = || self.boxes(self.cur).into_iter().any(|(id, r)| over(r) && self.panes.get(&id).is_some_and(|p| p.state == State::Blocked || !p.needs.is_empty() || self.asks_unsaid(p)));
        let busy = self.popup.is_some() || self.list.is_some() || self.rename.is_some() || self.lead_tab() == Some(self.cur) || matches!(self.drag, Some(Drag::Select { on: true, .. }));
        !(busy || self.cur >= self.tabs.len() || cursor.visible && b.has(cursor.x, cursor.y) || asks())
    }

    /// Its agent may stand at a question that its state does not tell. The screen is read once after each change of it, since this is
    /// asked at every frame.
    fn asks_unsaid(&self, p: &Pane) -> bool {
        let Some((_, agent)) = p.fg.as_ref().and_then(|f| f.agent) else { return false };
        let copilot = agent == "copilot"; // it says idle, others are at one after their turn, as "Run anyway?"
        let shows = || if copilot { self.no_line(p.id) } else { dialog::stands(&p.term) };
        // One that has said no state yet may ask whether its folder is trusted, or whether to resume. A state can change with no new
        // letter on the screen, so it is no part of what is kept.
        p.own.0 == State::None || (copilot || p.state != State::Working) && *p.question.get_or_init(shows)
    }

    /// The mouse on it is its feed's until the button is up.
    pub(super) fn press_float(&mut self, m: &MouseEv) -> bool {
        let Some(f) = self.float.as_ref().filter(|f| m.b == 0 && f.shown) else { return false };
        let (x, y) = (m.x - f.at.0.round() as i32, m.y - f.at.1.round() as i32);
        let on = x >= 0 && y >= 0 && f.shape.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)) == Some(&b'#');
        if on {
            self.drag = Some(Drag::Float);
            self.float_mouse("held", m);
        }
        on
    }

    pub(super) fn float_mouse(&mut self, is: &str, m: &MouseEv) {
        self.tell_float(json!({"event": "float", "is": is, "at": [m.x, m.y]}));
    }

    fn tell_float(&mut self, e: Value) {
        let Some(x) = self.float.as_ref().and_then(|f| self.feeds.iter().find(|x| x.name == f.feed)) else { return };
        if !x.sub.push(&frame(b'E', e.to_string().as_bytes())) {
            self.feed_gone(x.sub.id);
        }
    }

    /// Its feed keeps it off the lines between panes, which the shader draws over it.
    pub(super) fn tell_float_panes(&mut self) {
        let boxes = match self.zoomed() {
            _ if self.float.is_none() || self.cur >= self.tabs.len() => return,
            Some(z) => vec![z.1],
            None => self.boxes(self.cur).into_values().collect(),
        };
        let now: Vec<[i32; 4]> = boxes.into_iter().map(|b| layout::inner(b, self.pad())).map(|r| [r.x, r.y, r.w, r.h]).collect();
        if let Some(f) = self.float.as_mut().filter(|f| f.told != now) {
            f.told.clone_from(&now);
            self.tell_float(json!({"event": "float", "is": "among", "panes": now}));
        }
    }
}

impl Client {
    /// What its terminal needs to show it there, or no more: before the frame and after it.
    pub(super) fn float(&mut self, f: Option<&Float>) -> (String, String) {
        let (cw, ch) = (self.win.cell.0 as f64, self.win.cell.1 as f64);
        // A window smaller than the others shows a part of the frame, and it only if it is whole there.
        let fits = |f: &&Float| f.at.0 + f.shape[0].len() as f64 <= self.win.cols as f64 && f.at.1 + f.shape.len() as f64 <= self.win.rows as f64;
        let want = f.filter(|f| f.shown).filter(fits).map(|f| (f.id, (f.at.0 * cw) as i32, (f.at.1 * ch) as i32));
        if want == self.floats && !self.prev.is_empty() {
            return Default::default();
        }
        let was = std::mem::replace(&mut self.floats, want);
        let gone = was.filter(|w| want.is_none_or(|n| n.0 != w.0)).map_or(String::new(), |w| pictures::delete(w.0));
        let Some((f, (id, x, y))) = f.zip(want) else { return (gone, String::new()) };
        let mut out = String::from("\x1b[?2026h\x1b7");
        if was.is_none_or(|w| w.0 != id) {
            let mut head = format!("a=t,f=100,i={id},");
            let mut rest = f.png.as_str();
            while !rest.is_empty() {
                let (part, next) = rest.split_at(rest.len().min(4096)); // base64, so any byte is a character
                out += &format!("\x1b_G{head}q=2,m={};{part}\x1b\\", !next.is_empty() as u8);
                (head, rest) = (String::new(), next);
            }
        }
        let (cw, ch) = (cw as i32, ch as i32);
        out += &format!("\x1b[{};{}H\x1b_Ga=p,i={id},p=1,c={},r={},X={},Y={},z=1,C=1,q=2\x1b\\{gone}\x1b8\x1b[?2026l", y / ch + 1, x / cw + 1, f.shape[0].len(), f.shape.len(), x % cw, y % ch);
        (String::new(), out)
    }
}

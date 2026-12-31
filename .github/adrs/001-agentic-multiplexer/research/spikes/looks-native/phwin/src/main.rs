// phwin: a native window on a running phactory daemon. A spike: it shows what
// leaving the terminal buys in looks and motion, and what it costs.
//
//   phwin <socket> [--drift] [--size WxH] [--commands]
//
// The daemon owns the panes, their layout and the keys; this only draws.
mod look;
mod net;
#[allow(dead_code)]
mod proto;
mod term;
#[allow(dead_code)]
mod vt;

use look::*;
use net::{Inbox, Msg, b64};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::NSString;
use objc2_quartz_core::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use std::time::Instant;

static INBOX: OnceLock<Inbox> = OnceLock::new();
thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }

const BAR: f64 = 44.0;
const GAP: f64 = 3.0;

struct Finder { panel: Retained<NSVisualEffectView>, shade: Retained<CALayer>, rows: Vec<(CGRect, String)>, sel: usize, mark: Retained<CALayer> }

struct App {
    view: Retained<PhView>,
    root: Retained<CALayer>,
    canvas: Retained<CALayer>,
    cards: HashMap<String, Card>,
    ring: Ring,
    tabs: Tabs,
    side: Side,
    finder: Option<Finder>,
    font: term::Font,
    sock: String,
    tx: Sender<Value>,
    size: CGSize,
    grid: (i64, i64),
    snap: Value,
    focus: String,
    /// A new pane grows out of here: the finder row it was picked from.
    seed: Option<CGRect>,
    /// The stretch past the end of the history, let go when the fingers lift.
    held: bool,
    sel: Option<(String, CGPoint, CGPoint, Vec<Retained<CALayer>>)>,
    lat: Option<(Instant, usize, Vec<f64>)>,
    frames: (usize, usize),
}

/// Everything the main thread was told since the last turn, in one commit.
pub fn drain() {
    let msgs = INBOX.get().unwrap().take();
    with(|a| for m in msgs { a.take(m) });
}

fn with(f: impl FnOnce(&mut App)) {
    APP.with_borrow_mut(|a| if let Some(a) = a {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        f(a);
        a.draw();
        CATransaction::commit();
        a.lap();
    });
}

impl App {
    fn send(&self, v: Value) { let _ = self.tx.send(v); }
    fn input(&self, b: &[u8]) { self.send(json!({"op": "input", "data": b64(b)})) }

    fn take(&mut self, m: Msg) {
        match m {
            Msg::Redraw(p, b) => if let Some(c) = self.cards.get_mut(&p) {
                c.term.t.vt_write(b"\x1bc");
                c.term.t.vt_write(&b);
                c.term.dirty = true;
            },
            Msg::Bytes(p, b) => if let Some(c) = self.cards.get_mut(&p) {
                let (off, was) = (c.term.off, c.term.max_off(self.font.ch));
                c.term.t.vt_write(&b);
                // Reading back: new output must not move what he reads.
                if off > 0.0 { c.term.off += (c.term.max_off(self.font.ch) - was).max(0.0) }
                c.term.dirty = true;
            },
            Msg::State(v) => { self.snap = v; self.apply() }
            Msg::Command(c) => self.command(&c),
            Msg::Quit => std::process::exit(0),
        }
    }

    fn draw(&mut self) {
        for (n, c) in &mut self.cards {
            if c.on && c.term.dirty { self.frames.0 += 1; self.frames.1 += c.term.draw(&self.font, *n == self.focus) }
        }
    }

    /// After a commit: the next typing sample, if one is being taken.
    fn lap(&mut self) {
        let Some((at, left, v)) = &mut self.lat else { return };
        let seen = self.cards.get(&self.focus).map(|c| c.term.t.cursor_x().unwrap_or(0) as usize).unwrap_or(0);
        if seen <= v.len() % 8 { return }
        CATransaction::flush();
        v.push(at.elapsed().as_secs_f64() * 1000.0);
        *left -= 1;
        if *left == 0 {
            v.sort_by(f64::total_cmp);
            println!("echo ms: p50 {:.2} p90 {:.2} max {:.2} n {}", v[v.len() / 2], v[v.len() * 9 / 10], v[v.len() - 1], v.len());
            self.lat = None;
            return;
        }
        let nl = v.len() % 8 == 0;
        let sock = self.sock.clone();
        let focus = self.focus.clone();
        // Not back to back: a person's keys, with quiet between them.
        std::thread::spawn(move || {
            if nl { net::call(&sock, json!({"op": "send", "pane": focus, "data": b64(b"\n")})); }
            std::thread::sleep(std::time::Duration::from_millis(30));
            INBOX.get().unwrap().put(Msg::Command("key".into()));
        });
    }

    fn side_w(&self) -> f64 { if self.side.open { SIDE_W } else { 0.0 } }

    /// The daemon lays panes out in cells; tell it how many fit.
    fn resize(&mut self) {
        let (w, h) = (self.size.width - self.side_w() - 12.0, self.size.height - BAR - 8.0);
        let g = ((w / self.font.cw) as i64, (h / self.font.ch) as i64 + 2);
        if g != self.grid {
            self.grid = g;
            self.send(json!({"op": "ui-size", "cols": g.0, "rows": g.1}));
        }
    }

    /// A pane's box in the window, from its terminal's place in cells.
    fn place_of(&self, p: &Value) -> (CGRect, u16, u16) {
        let n = |k: &str| p[k].as_f64().unwrap_or(0.0);
        let (cw, ch) = (self.font.cw, self.font.ch);
        let r = rect(self.side_w() + 6.0 + (n("x") - 1.0) * cw, BAR + (n("y") - 2.0) * ch, (n("w") + 2.0) * cw, (n("h") + 2.0) * ch);
        (inset(r, GAP), n("w") as u16, n("h") as u16)
    }

    /// Bring the window to the daemon's state: whatever differs, moves.
    fn apply(&mut self) {
        let snap = std::mem::take(&mut self.snap);
        let s = |v: &Value| v.as_str().unwrap_or("").to_string();
        let empty = Vec::new();
        let tabs = snap["tabs"].as_array().unwrap_or(&empty);
        let focus = s(&snap["focus"]);
        let all: Vec<(usize, &Value)> = tabs.iter().enumerate().flat_map(|(i, t)| t["panes"].as_array().unwrap_or(&empty).iter().map(move |p| (i, p))).collect();
        let front = tabs.iter().position(|t| t["active"] == true).unwrap_or(0);
        let was_front = self.root.name().and_then(|n| n.to_string().parse::<usize>().ok());
        self.root.setName(Some(&NSString::from_str(&front.to_string())));
        let turn = was_front.is_some_and(|w| w != front);
        let dir = if was_front.unwrap_or(0) < front { 1.0 } else { -1.0 };
        let zoom = tabs.get(front).map(|t| s(&t["zoom"])).unwrap_or_default();

        // Gone: the card shrinks into itself while its neighbours take the room.
        let gone: Vec<String> = self.cards.keys().filter(|n| !all.iter().any(|(_, p)| p["name"] == n.as_str())).cloned().collect();
        for n in gone {
            let mut c = self.cards.remove(&n).unwrap();
            let l = c.layer.clone();
            if c.on { c.hide(inset(c.at, c.at.size.width.min(c.at.size.height) * 0.12), 0.18) }
            l.setZPosition(-1.0);
            let keep = std::cell::Cell::new(Some(c));
            later(0.25, move || { if let Some(c) = keep.take() { c.layer.removeFromSuperlayer() } });
        }
        for (i, p) in &all {
            let name = s(&p["name"]);
            let (r, cols, rows) = self.place_of(p);
            let new = !self.cards.contains_key(&name);
            if new {
                let c = Card::new(cols.max(1), rows.max(1));
                self.canvas.addSublayer(&c.layer);
                self.cards.insert(name.clone(), c);
                net::follow(self.sock.clone(), name.clone(), INBOX.get().unwrap().clone());
            }
            let first = was_front.is_none();
            let c = self.cards.get_mut(&name).unwrap();
            c.term.resize(cols, rows);
            let on = *i == front && (zoom.is_empty() || zoom == name);
            if on {
                let shift = |r: CGRect, d: f64| rect(r.origin.x + d, r.origin.y, r.size.width, r.size.height);
                let from = if c.on { None }
                    else if let Some(s) = self.seed.filter(|_| new) { Some(s) }
                    else if turn { Some(shift(r, 60.0 * dir)) }
                    else if new && !first { Some(inset(r, r.size.width.min(r.size.height) * 0.16)) }
                    else { Some(r) };
                if !c.on { c.term.dirty = true }
                c.show(r, from, self.font.cw, Some(SNAP));
                c.layer.setZPosition(if zoom == name { 10.0 } else { 0.0 });
                c.dim(name != focus);
            } else if c.on {
                let r = c.at;
                if turn { c.hide(rect(r.origin.x - 60.0 * dir, r.origin.y, r.size.width, r.size.height), 0.16) } else { c.hide(r, 0.2) }
            }
            let prog = s(&p["prog"]);
            let msg = s(&p["msg"]);
            let cwd = s(&p["cwd"]);
            let folder = cwd.rsplit('/').next().unwrap_or("").to_string();
            let title = if name.starts_with('p') && name[1..].parse::<u32>().is_ok() { prog } else { name.clone() };
            c.facts(&title, if msg.is_empty() { &folder } else { &msg }, p["shown"].as_str().unwrap_or("none"));
        }
        let moved = focus != self.focus;
        if moved {
            for n in [&self.focus, &focus] { if let Some(c) = self.cards.get_mut(n) { c.term.dirty = true } }
            self.focus = focus.clone();
        }
        if let Some(c) = self.cards.get(&focus) {
            let from = if moved { self.seed.take() } else { None };
            self.ring.go(inset(c.at, 0.5), from, moved || turn);
        }
        let bar: Vec<_> = tabs.iter().map(|t| (s(&t["name"]), s(&t["shown"]), t["active"] == true)).collect();
        self.tabs.show(&bar, if self.side.open { SIDE_W + 14.0 } else { 84.0 }, true);
        // Who needs him first, else in tab order.
        let rank = |p: &Value| match p["shown"].as_str().unwrap_or("") { "blocked" => 0, "error" => 1, "done" => 2, _ => 3 };
        let mut list = all.clone();
        list.sort_by_key(|(_, p)| rank(p));
        let list: Vec<_> = list.iter().map(|(i, p)| {
            let note = if s(&p["msg"]).is_empty() { s(&p["shown"]) } else { s(&p["msg"]) };
            (s(&p["name"]), format!("{}  {}", i + 1, s(&p["name"])), note.replace("none", "shell"), s(&p["shown"]), p["name"] == focus.as_str())
        }).collect();
        self.side.show(&list, self.size.height);
        self.snap = snap;
    }

    fn sidebar(&mut self) {
        self.side.open = !self.side.open;
        self.resize();
        self.apply();
    }

    /// The finder: a real blur of what is behind it, in and out.
    fn finder(&mut self) {
        if let Some(f) = self.finder.take() { return self.finder_close(f) }
        let mtm = MainThreadMarker::new().unwrap();
        let (w, h) = (460.0, 60.0 + 34.0 * self.cards.len().min(8) as f64);
        let (x, y) = ((self.size.width - w) / 2.0, 120.0);
        let shade = CALayer::new();
        shade.setBackgroundColor(Some(&color((0, 0, 0), 1.0)));
        shade.setFrame(rect(0.0, 0.0, self.size.width, self.size.height));
        shade.setZPosition(50.0);
        shade.setOpacity(0.0);
        self.root.addSublayer(&shade);
        fade(&shade, 0.38, 0.14);
        let panel = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), rect(x, self.size.height - y - h, w, h));
        panel.setMaterial(NSVisualEffectMaterial::HUDWindow);
        panel.setBlendingMode(NSVisualEffectBlendingMode::WithinWindow);
        panel.setState(NSVisualEffectState::Active);
        panel.setWantsLayer(true);
        unsafe { self.view.superview() }.unwrap().addSubview(&panel);
        let l = panel.layer().unwrap();
        l.setCornerRadius(14.0);
        l.setMasksToBounds(true);
        l.setBorderWidth(1.0);
        l.setBorderColor(Some(&color((197, 141, 251), 0.55)));
        let inner = CALayer::new();
        inner.setGeometryFlipped(true);
        inner.setFrame(rect(0.0, 0.0, w, h));
        inner.setZPosition(5.0);
        l.addSublayer(&inner);
        let t = text("Go to pane", 15.0, (170, 170, 185), 0.0);
        t.setFrame(rect(18.0, 14.0, w - 36.0, 22.0));
        inner.addSublayer(&t);
        let mark = CALayer::new();
        mark.setBackgroundColor(Some(&color((197, 141, 251), 0.22)));
        mark.setCornerRadius(8.0);
        inner.addSublayer(&mark);
        let mut rows = Vec::new();
        let panes: Vec<(String, String, String)> = self.side.hits.iter().take(8).map(|(_, p)| {
            let c = &self.cards[p];
            (p.clone(), p.clone(), c.state.clone())
        }).collect();
        for (i, (pane, name, state)) in panes.iter().enumerate() {
            let ry = 48.0 + i as f64 * 34.0;
            let (dot, a, b) = (CALayer::new(), text(name, 13.5, (230, 230, 240), 0.23), text(state, 12.0, state_color(state), 0.0));
            dot.setFrame(rect(20.0, ry + 11.0, 8.0, 8.0));
            dot.setCornerRadius(4.0);
            dot.setBackgroundColor(Some(&color(state_color(state), 1.0)));
            a.setFrame(rect(38.0, ry + 6.0, 260.0, 20.0));
            b.setFrame(rect(w - 110.0, ry + 7.0, 100.0, 18.0));
            for l in [&*dot, &*a as &CALayer, &*b] { inner.addSublayer(l) }
            rows.push((rect(x + 8.0, y + ry, w - 16.0, 30.0), pane.clone()));
        }
        mark.setFrame(rect(8.0, 48.0, w - 16.0, 30.0));
        pop(&l, true, w, h);
        self.finder = Some(Finder { panel, shade, rows, sel: 0, mark });
    }

    fn finder_close(&mut self, f: Finder) {
        let l = f.panel.layer().unwrap();
        let s = f.panel.frame().size;
        fade(&f.shade, 0.0, 0.12);
        pop(&l, false, s.width, s.height);
        later(0.14, move || { f.panel.removeFromSuperview(); f.shade.removeFromSuperlayer() });
    }

    fn finder_key(&mut self, e: &NSEvent) {
        let Some(mut f) = self.finder.take() else { return };
        match e.keyCode() {
            125 | 126 => {
                f.sel = if e.keyCode() == 125 { (f.sel + 1).min(f.rows.len() - 1) } else { f.sel.saturating_sub(1) };
                place(&f.mark, rect(8.0, 48.0 + f.sel as f64 * 34.0, f.panel.frame().size.width - 16.0, 30.0), Some((0.14, 0.1)));
                self.finder = Some(f);
            }
            36 => self.pick(f),
            _ => self.finder_close(f),
        }
    }

    /// The row he picked becomes the ring that flies to its pane.
    fn pick(&mut self, f: Finder) {
        if let Some((r, p)) = f.rows.get(f.sel).cloned() {
            self.seed = Some(r);
            self.send(json!({"op": "focus", "pane": p}));
        }
        self.finder_close(f);
    }

    /// Scroll the pane under the pointer by points. Past an end it stretches
    /// with less and less give, and springs back when the fingers lift.
    fn scroll(&mut self, pane: &str, dy: f64, held: bool, over: bool) {
        let ch = self.font.ch;
        self.held = held;
        let Some(c) = self.cards.get_mut(pane) else { return };
        let t = &mut c.term;
        let max = t.max_off(ch);
        if max <= 0.0 { return }
        let past = if t.off < 0.0 { -t.off } else { (t.off - max).max(0.0) };
        let give = if past > 0.0 { (1.0 - past / 90.0).max(0.0) * 0.5 } else { 1.0 };
        t.off += dy * give;
        if !held && !(-0.5..=max + 0.5).contains(&t.off) || over && !(0.0..=max).contains(&t.off) {
            let end = t.off.clamp(0.0, max);
            let l = t.layer.clone();
            let d = t.off - end;
            t.off = end;
            keys(&l, "sublayerTransform.translation.y", &(0..=20).map(|i| d * (-(i as f64) / 4.0).exp()).collect::<Vec<_>>(), 0.35, 1.0);
        }
        t.dirty = true;
    }

    fn pane_at(&self, p: CGPoint) -> Option<String> {
        self.cards.iter().filter(|(_, c)| c.on && hit(c.at, p)).max_by_key(|(_, c)| c.layer.zPosition() as i64).map(|(n, _)| n.clone())
    }

    /// Lines on stdin, for the showpieces and the measurements.
    fn command(&mut self, c: &str) {
        let w: Vec<&str> = c.split_whitespace().collect();
        let n = |i: usize| w.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
        match w.first().copied().unwrap_or("") {
            "sidebar" => self.sidebar(),
            "finder" => self.finder(),
            "pick" => if let Some(mut f) = self.finder.take() {
                f.sel = (n(1) as usize).min(f.rows.len().saturating_sub(1));
                place(&f.mark, rect(8.0, 48.0 + f.sel as f64 * 34.0, f.panel.frame().size.width - 16.0, 30.0), Some((0.14, 0.1)));
                if w.len() > 2 { self.pick(f) } else { self.finder = Some(f) }
            },
            "scroll" => { let f = self.focus.clone(); self.scroll(&f, n(1), true, false) }
            "lift" => { let f = self.focus.clone(); self.scroll(&f, 0.0, false, true) }
            // One typed letter, timed until its row is committed to the screen.
            "echo" => { self.lat = Some((Instant::now(), n(1) as usize, Vec::new())); self.command("key") }
            "key" => if let Some(l) = &mut self.lat { l.0 = Instant::now(); self.send(json!({"op": "send", "pane": self.focus, "data": b64(b"x")})) },
            "stats" => println!("pane draws {} rows drawn {}", self.frames.0, self.frames.1),
            // For the measurements: the same window with one thing on or off.
            "drift" => { self.ring.drift = n(1) > 0.0; self.ring.flare() }
            "window" => { let win = self.view.window().unwrap(); if n(1) > 0.0 { win.orderFrontRegardless() } else { win.orderOut(None) } }
            "quit" => std::process::exit(0),
            _ => {}
        }
    }
}

fn hit(r: CGRect, p: CGPoint) -> bool { p.x >= r.origin.x && p.y >= r.origin.y && p.x < r.origin.x + r.size.width && p.y < r.origin.y + r.size.height }

/// Scale about the middle (a view's layer is anchored at its corner) and fade.
fn pop(l: &CALayer, open: bool, w: f64, h: f64) {
    let (from, to, dur) = if open { (0.90, 1.0, 0.26) } else { (1.0, 0.95, 0.12) };
    let curve = |u: f64| if open { 1.0 - (-9.0 * u).exp() * (7.0 * u).cos() } else { u };
    let at = |u: f64| from + (to - from) * curve(u);
    let steps: Vec<f64> = (0..=26).map(|i| i as f64 / 26.0).collect();
    let v = |f: &dyn Fn(f64) -> f64| steps.iter().map(|u| f(*u)).collect::<Vec<_>>();
    keys(l, "transform.scale", &v(&at), dur, 1.0);
    keys(l, "transform.translation.x", &v(&|u| w * (1.0 - at(u)) / 2.0), dur, 1.0);
    keys(l, "transform.translation.y", &v(&|u| h * (1.0 - at(u)) / 2.0), dur, 1.0);
    l.setOpacity(open as u8 as f32);
    keys(l, "opacity", &if open { [0.0, 1.0, 1.0] } else { [1.0, 0.4, 0.0] }, dur * 0.8, 1.0);
}

/// Run `f` on the main thread after `secs`.
fn later(secs: f64, f: impl Fn() + 'static) {
    let f = std::cell::RefCell::new(Some(f));
    let b = block2::RcBlock::new(move |_: std::ptr::NonNull<objc2_foundation::NSTimer>| if let Some(f) = f.borrow_mut().take() { f() });
    unsafe { objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(secs, false, &b) };
}

/// A key press as the bytes a terminal with the kitty protocol would send, so
/// the daemon's own key handling (`C-a` and all) works unchanged.
fn key_bytes(e: &NSEvent) -> Vec<u8> {
    let f = e.modifierFlags();
    let on = |m| f.contains(m);
    let mods = 1 + on(NSEventModifierFlags::Shift) as u32 + 2 * on(NSEventModifierFlags::Option) as u32 + 4 * on(NSEventModifierFlags::Control) as u32;
    let arrow = |c: char| if mods == 1 { format!("\x1b[{c}") } else { format!("\x1b[1;{mods}{c}") };
    let tilde = |n: u32| if mods == 1 { format!("\x1b[{n}~") } else { format!("\x1b[{n};{mods}~") };
    let plain = |n: u32, s: &str| if mods == 1 { s.to_string() } else { format!("\x1b[{n};{mods}u") };
    match e.keyCode() {
        126 => arrow('A'), 125 => arrow('B'), 124 => arrow('C'), 123 => arrow('D'), 115 => arrow('H'), 119 => arrow('F'),
        116 => tilde(5), 121 => tilde(6), 117 => tilde(3),
        36 => plain(13, "\r"), 48 => plain(9, "\t"), 51 => plain(127, "\x7f"), 53 => "\x1b[27u".into(),
        _ => {
            let bare = e.charactersIgnoringModifiers().map(|s| s.to_string().to_lowercase()).unwrap_or_default();
            if mods > 2 { bare.chars().next().map(|c| format!("\x1b[{};{mods}u", c as u32)).unwrap_or_default() }
            else { e.characters().map(|s| s.to_string()).unwrap_or_default() }
        }
    }.into_bytes()
}

define_class!(
    // SAFETY: NSView has no subclassing rules this breaks; no Drop.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "PhView"]
    struct PhView;

    impl PhView {
        #[unsafe(method(acceptsFirstResponder))]
        fn first(&self) -> bool { true }

        // AppKit sets the layer's own flip from this, whatever the layer said.
        #[unsafe(method(isFlipped))]
        fn flipped(&self) -> bool { true }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, e: &NSEvent) { with(|a| a.key(e)) }

        #[unsafe(method(performKeyEquivalent:))]
        fn key_equivalent(&self, e: &NSEvent) -> bool {
            let cmd = e.modifierFlags().contains(NSEventModifierFlags::Command);
            if cmd { with(|a| a.key(e)) }
            cmd
        }

        #[unsafe(method(scrollWheel:))]
        fn wheel(&self, e: &NSEvent) {
            with(|a| {
                let Some(p) = a.pane_at(self.at(e)) else { return };
                let dy = if e.hasPreciseScrollingDeltas() { e.scrollingDeltaY() } else { e.scrollingDeltaY() * a.font.ch * 3.0 };
                let over = e.phase() == NSEventPhase::Ended || e.momentumPhase() == NSEventPhase::Ended;
                let held = e.phase() != NSEventPhase::None && !over;
                a.scroll(&p, dy, held, over);
            });
        }

        #[unsafe(method(mouseDown:))]
        fn down(&self, e: &NSEvent) {
            with(|a| {
                let p = self.at(e);
                if let Some(mut f) = a.finder.take() {
                    match f.rows.iter().position(|r| hit(r.0, p)) { Some(i) => { f.sel = i; a.pick(f) } None => a.finder_close(f) }
                } else if let Some(i) = a.tabs.hits.iter().position(|r| hit(*r, p)) {
                    a.send(json!({"op": "tab", "a": i + 1}));
                } else if a.side.open && p.x < SIDE_W {
                    if let Some((_, n)) = a.side.hits.iter().find(|r| hit(r.0, p)) { a.send(json!({"op": "focus", "pane": n})) }
                } else if let Some(n) = a.pane_at(p) {
                    a.unselect();
                    if n != a.focus { a.send(json!({"op": "focus", "pane": n})) }
                    a.sel = Some((n, p, p, Vec::new()));
                }
            });
        }

        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, e: &NSEvent) { with(|a| a.select(self.at(e))) }

        #[unsafe(method(mouseUp:))]
        fn up(&self, _e: &NSEvent) { with(|a| a.copy()) }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, s: CGSize) {
            let _: () = unsafe { msg_send![super(self), setFrameSize: s] };
            with(|a| { a.size = s; a.ring.layer.setFrame(rect(0.0, 0.0, s.width, s.height)); a.resize(); a.apply() });
        }
    }
);

impl PhView {
    fn at(&self, e: &NSEvent) -> CGPoint {
        self.convertPoint_fromView(e.locationInWindow(), None)
    }
}

impl App {
    fn key(&mut self, e: &NSEvent) {
        if e.modifierFlags().contains(NSEventModifierFlags::Command) {
            match e.charactersIgnoringModifiers().map(|s| s.to_string()).as_deref() {
                Some("b") => self.sidebar(),
                Some("k") => self.finder(),
                Some("v") => if let Some(s) = NSPasteboard::generalPasteboard().stringForType(unsafe { NSPasteboardTypeString }) {
                    self.input(format!("\x1b[200~{s}\x1b[201~").as_bytes());
                },
                Some("q") => std::process::exit(0),
                _ => {}
            }
        } else if self.finder.is_some() { self.finder_key(e) } else {
            if let Some(c) = self.cards.get_mut(&self.focus) { c.term.off = 0.0; c.term.dirty = true }
            self.input(&key_bytes(e));
        }
    }

    /// A selection is a few plain rectangles over the text: no copy mode, and
    /// it cannot cross into another pane.
    fn select(&mut self, to: CGPoint) {
        let (cw, ch) = (self.font.cw, self.font.ch);
        let Some((n, from, end, marks)) = &mut self.sel else { return };
        let Some(c) = self.cards.get(n) else { return };
        *end = to;
        for m in marks.drain(..) { m.removeFromSuperlayer() }
        let cell = |p: CGPoint| (((p.y - c.at.origin.y - HEAD) / ch).floor().clamp(0.0, c.term.rows as f64 - 1.0), ((p.x - c.at.origin.x - cw) / cw).round().clamp(0.0, c.term.cols as f64));
        let (mut a, mut b) = (cell(*from), cell(*end));
        if a > b { std::mem::swap(&mut a, &mut b) }
        let mut y = a.0;
        while y <= b.0 {
            let x0 = if y == a.0 { a.1 } else { 0.0 };
            let x1 = if y == b.0 { b.1 } else { c.term.cols as f64 };
            let m = CALayer::new();
            m.setBackgroundColor(Some(&color((70, 130, 255), 0.35)));
            m.setCornerRadius(2.0);
            m.setZPosition(4.0);
            m.setFrame(rect(x0 * cw, y * ch, (x1 - x0) * cw, ch));
            c.term.layer.addSublayer(&m);
            marks.push(m);
            y += 1.0;
        }
    }

    fn unselect(&mut self) {
        if let Some((_, _, _, marks)) = self.sel.take() {
            for m in marks { fade(&m, 0.0, 0.12); later(0.13, move || m.removeFromSuperlayer()) }
        }
    }

    /// Letting go copies, and that is all it does.
    fn copy(&mut self) {
        let (cw, ch) = (self.font.cw, self.font.ch);
        let Some((n, from, end, marks)) = &self.sel else { return };
        if marks.is_empty() { return }
        let Some(c) = self.cards.get(n) else { return };
        let first = ((c.term.max_off(ch) - c.term.off) / ch).round().max(0.0) as u32;
        let cell = |p: &CGPoint| (((p.y - c.at.origin.y - HEAD) / ch).floor().clamp(0.0, c.term.rows as f64 - 1.0) as u32 + first, ((p.x - c.at.origin.x - cw) / cw).round().clamp(0.0, c.term.cols as f64) as u16);
        let (mut a, mut b) = (cell(from), cell(end));
        if a > b { std::mem::swap(&mut a, &mut b) }
        let at = |y: u32, x: u16| c.term.t.grid_ref(vt::Point::Screen(vt::Coordinate { x: x.min(c.term.cols - 1), y }));
        if let (Ok(s), Ok(e)) = (at(a.0, a.1), at(b.0, b.1.saturating_sub(1)))
            && let Ok(t) = vt::format(&c.term.t, vt::Format::Plain, true, true, false, Some((s, e)))
        {
            let pb = NSPasteboard::generalPasteboard();
            pb.clearContents();
            pb.setString_forType(&NSString::from_str(&String::from_utf8_lossy(&t)), unsafe { NSPasteboardTypeString });
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let Some(sock) = args.first().cloned() else { eprintln!("phwin <socket> [--drift] [--size WxH] [--commands]"); std::process::exit(2) };
    let size = args.iter().position(|a| a == "--size").and_then(|i| args.get(i + 1)).and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1180.0, 720.0));
    let mtm = MainThreadMarker::new().unwrap();
    let app = NSApplication::sharedApplication(mtm);
    // Scripted runs stay out of the Dock and never take the keyboard.
    app.setActivationPolicy(if has("--commands") { NSApplicationActivationPolicy::Accessory } else { NSApplicationActivationPolicy::Regular });
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable | NSWindowStyleMask::Resizable | NSWindowStyleMask::FullSizeContentView;
    let win = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), rect(60.0, 60.0, size.0, size.1), style, NSBackingStoreType::Buffered, false) };
    win.setTitle(&NSString::from_str("phwin"));
    win.setTitleVisibility(NSWindowTitleVisibility::Hidden);
    win.setTitlebarAppearsTransparent(true);
    win.setAppearance(NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }).as_deref());
    win.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(0.06, 0.06, 0.085, 1.0)));
    let host = NSView::initWithFrame(NSView::alloc(mtm), rect(0.0, 0.0, size.0, size.1));
    let view: Retained<PhView> = unsafe { msg_send![PhView::alloc(mtm), initWithFrame: rect(0.0, 0.0, size.0, size.1)] };
    view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
    let root = CALayer::new();
    root.setGeometryFlipped(true);
    root.setBackgroundColor(Some(&color((15, 15, 22), 1.0)));
    view.setLayer(Some(&root));
    view.setWantsLayer(true);
    host.addSubview(&view);
    win.setContentView(Some(&host));

    let inbox = INBOX.get_or_init(Inbox::new).clone();
    let tx = net::worker(sock.clone(), inbox.clone());
    let canvas = CALayer::new();
    let ring = Ring::new(has("--drift"));
    let (tabs, side) = (Tabs::new(), Side::new(size.1));
    ring.layer.setFrame(rect(0.0, 0.0, size.0, size.1));
    ring.layer.setZPosition(20.0);
    tabs.layer.setZPosition(25.0);
    side.layer.setZPosition(30.0);
    for l in [&canvas, &ring.layer, &tabs.layer, &side.layer] { root.addSublayer(l) }
    let mut a = App {
        view: view.clone(), root, canvas, cards: HashMap::new(), ring, tabs, side, finder: None,
        font: term::Font::new("MesloLGS NF", 13.0), sock, tx, size: CGSize::new(size.0, size.1), grid: (0, 0),
        snap: Value::Null, focus: String::new(), seed: None, held: false, sel: None, lat: None, frames: (0, 0),
    };
    a.resize();
    a.send(json!({"op": "attach"}));
    APP.set(Some(a));
    if has("--commands") {
        std::thread::spawn(move || {
            for l in std::io::stdin().lines().map_while(Result::ok) { inbox.put(Msg::Command(l)) }
            inbox.put(Msg::Quit);
        });
        if has("--float") { win.setLevel(NSFloatingWindowLevel) }
        win.orderFrontRegardless();
        win.makeKeyWindow(); // of this app only; the app itself stays in the background
    } else {
        win.center();
        win.makeKeyAndOrderFront(None);
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
    }
    win.makeFirstResponder(Some(&view));
    println!("window {}", win.windowNumber());
    app.run();
}

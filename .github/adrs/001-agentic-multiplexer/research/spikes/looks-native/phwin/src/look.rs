// Motion and chrome. Every animation is handed to Core Animation once and
// played by the system's render server at the display's rate: this process
// draws nothing while things move.
use crate::term::{SCALE, Term};
use objc2::AllocAnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSFont, NSFontWeight};
use objc2_core_foundation::{CFRetained, CFType, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGColor, CGPath};
use objc2_foundation::{NSArray, NSNumber, NSString, NSValue, ns_string};
use objc2_quartz_core::*;
use std::ptr::null;

pub type Rgb = (u8, u8, u8);
pub const AMBER: Rgb = (251, 183, 41);
pub const GREEN: Rgb = (41, 201, 121);
pub const BLUE: Rgb = (79, 163, 255);
pub const RED: Rgb = (255, 92, 92);
pub const GREY: Rgb = (110, 110, 118);
/// The drift of the owner's own shader border: blue, pink, purple.
const DRIFT: [Rgb; 5] = [(43, 183, 253), (255, 95, 200), (150, 90, 255), (60, 120, 255), (43, 183, 253)];

/// Spring presets: (how long it feels, bounce). Short enough that a second
/// key never waits for the first animation.
pub const SNAP: (f64, f64) = (0.22, 0.18);
pub const SOFT: (f64, f64) = (0.32, 0.12);
const TAIL: (f64, f64) = (0.46, 0.0);
const TAIL2: (f64, f64) = (0.62, 0.0);

pub fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect { CGRect::new(CGPoint::new(x, y), CGSize::new(w.max(0.0), h.max(0.0))) }
pub fn inset(r: CGRect, d: f64) -> CGRect { rect(r.origin.x + d, r.origin.y + d, r.size.width - 2.0 * d, r.size.height - 2.0 * d) }
pub fn color(c: Rgb, a: f64) -> CFRetained<CGColor> { CGColor::new_srgb(c.0 as f64 / 255.0, c.1 as f64 / 255.0, c.2 as f64 / 255.0, a) }
fn obj<T>(c: &T) -> &AnyObject {
    // SAFETY: only used for CF and Foundation objects, which are Objective-C objects.
    unsafe { &*(c as *const T as *const AnyObject) }
}
fn num(v: f64) -> Retained<NSNumber> { NSNumber::new_f64(v) }

fn rate(a: &CAAnimation) { a.setPreferredFrameRateRange(CAFrameRateRange::new(80.0, 120.0, 120.0)) }

/// Play `key` from where it is on screen now to `to`, as a spring.
fn spring(l: &CALayer, key: &str, from: &AnyObject, to: &AnyObject, (dur, bounce): (f64, f64)) {
    let a = CASpringAnimation::initWithPerceptualDuration_bounce(CASpringAnimation::alloc(), dur, bounce);
    let k = NSString::from_str(key);
    a.setKeyPath(Some(&k));
    a.setDuration(a.settlingDuration());
    // SAFETY: the value types match the key path at every call site.
    unsafe {
        a.setFromValue(Some(from));
        a.setToValue(Some(to));
    }
    rate(&a);
    l.addAnimation_forKey(&a, Some(&k));
}

/// What is on screen now, in the middle of an animation or not.
pub fn shown(l: &CALayer) -> Retained<CALayer> { unsafe { l.presentationLayer() }.unwrap_or_else(|| unsafe { Retained::retain(l as *const _ as *mut CALayer).unwrap() }) }

/// Move and size a layer. The contents are clipped, never scaled, so text
/// stays sharp all the way.
pub fn place(l: &CALayer, r: CGRect, how: Option<(f64, f64)>) { place_from(l, None, r, how) }

/// `from`: start there instead of where the layer is on screen. The screen
/// only learns of a change at the end of the turn, so a layer that was just
/// moved to its starting place would still start from the old one.
pub fn place_from(l: &CALayer, from: Option<CGRect>, r: CGRect, how: Option<(f64, f64)>) {
    let a = l.anchorPoint();
    let at = |r: CGRect| (CGPoint::new(r.origin.x + r.size.width * a.x, r.origin.y + r.size.height * a.y), rect(0.0, 0.0, r.size.width, r.size.height));
    let (mid, b) = at(r);
    if from.is_none() && l.position() == mid && l.bounds() == b { return }
    let (p0, b0) = match from { Some(f) => at(f), None => { let was = shown(l); (was.position(), was.bounds()) } };
    l.setPosition(mid);
    l.setBounds(b);
    if let Some(s) = how {
        unsafe {
            spring(l, "position", &NSValue::valueWithPoint(p0), &NSValue::valueWithPoint(mid), s);
            spring(l, "bounds", &NSValue::valueWithRect(b0), &NSValue::valueWithRect(b), s);
        }
    }
}

pub fn fade(l: &CALayer, to: f32, dur: f64) {
    if l.opacity() == to { return }
    let from = shown(l).opacity();
    l.setOpacity(to);
    keys(l, "opacity", &[from as f64, to as f64], dur, 1.0);
}

/// A plain keyframe animation of a number.
pub fn keys(l: &CALayer, key: &str, v: &[f64], dur: f64, repeat: f32) {
    let k = NSString::from_str(key);
    let a = CAKeyframeAnimation::animationWithKeyPath(Some(&k));
    let v: Vec<Retained<NSNumber>> = v.iter().map(|x| num(*x)).collect();
    let v = NSArray::from_retained_slice(&v);
    unsafe { a.setValues(Some(v.cast_unchecked())) };
    a.setDuration(dur);
    a.setRepeatCount(repeat);
    a.setCalculationMode(unsafe { kCAAnimationLinear });
    rate(&a);
    l.addAnimation_forKey(&a, Some(&k));
}

/// The cursor glides to its cell instead of jumping, fast enough not to lag.
pub fn glide(l: &CALayer, r: CGRect, focused: bool) {
    let was = shown(l).frame();
    if was == r { return }
    l.setBackgroundColor(Some(&color((200, 205, 215), 1.0)));
    l.setCornerRadius(1.5);
    let far = (was.origin.x - r.origin.x).abs() > 1.0 || (was.origin.y - r.origin.y).abs() > 1.0;
    place(l, r, (focused && far && was.size.width > 0.0).then_some((0.09, 0.0)));
}

pub fn text(s: &str, size: f64, c: Rgb, weight: NSFontWeight) -> Retained<CATextLayer> {
    let t = CATextLayer::new();
    let f = NSFont::systemFontOfSize_weight(size, weight);
    unsafe {
        t.setFont(Some(&*(&*f as *const NSFont as *const CFType)));
        t.setTruncationMode(kCATruncationEnd);
    }
    t.setFontSize(size);
    t.setContentsScale(SCALE);
    t.setForegroundColor(Some(&color(c, 1.0)));
    say(&t, s);
    t
}
pub fn say(t: &CATextLayer, s: &str) { unsafe { t.setString(Some(&NSString::from_str(s))) } }

pub fn state_color(st: &str) -> Rgb {
    match st { "working" => BLUE, "blocked" => AMBER, "done" => GREEN, "error" => RED, _ => GREY }
}
fn round(r: CGRect, k: f64) -> CFRetained<CGPath> {
    let k = k.min(r.size.width / 2.0).min(r.size.height / 2.0).max(0.0);
    unsafe { CGPath::with_rounded_rect(r, k, k, null()) }
}
fn stroke(w: f64, a: f64) -> Retained<CAShapeLayer> {
    let s = CAShapeLayer::new();
    s.setFillColor(None);
    s.setStrokeColor(Some(&color((255, 255, 255), a)));
    s.setLineWidth(w);
    s
}
fn repath(s: &CAShapeLayer, from: Option<&CGPath>, p: &CGPath, how: Option<(f64, f64)>) {
    // SAFETY: a CAShapeLayer's presentation layer is a CAShapeLayer.
    let was = shown(s).downcast::<CAShapeLayer>().ok().and_then(|l| l.path());
    s.setPath(Some(p));
    if let (Some(h), Some(f)) = (how, from.or(was.as_deref())) { spring(s, "path", obj(f), obj(p), h) }
}

/// The line around the pane that has the keys: one gradient seen through
/// strokes (a sharp line, 3 soft ones for the glow, 2 slow ones for the tail
/// it leaves when the focus moves).
pub struct Ring { pub layer: Retained<CALayer>, wheel: Retained<CAGradientLayer>, near: Vec<Retained<CAShapeLayer>>, tail: Vec<Retained<CAShapeLayer>>, glow: Retained<CALayer>, at: CGRect, pub drift: bool }

fn wheel(size: f64) -> Retained<CAGradientLayer> {
    let g = CAGradientLayer::new();
    let c: Vec<CFRetained<CGColor>> = DRIFT.iter().map(|c| color(*c, 1.0)).collect();
    let c: Vec<&AnyObject> = c.iter().map(|c| obj(&**c)).collect();
    unsafe {
        g.setType(kCAGradientLayerConic);
        g.setColors(Some(&NSArray::from_slice(&c)));
    }
    g.setStartPoint(CGPoint::new(0.5, 0.5));
    g.setEndPoint(CGPoint::new(1.0, 0.5));
    g.setBounds(rect(0.0, 0.0, size, size));
    g
}

impl Ring {
    pub fn new(drift: bool) -> Ring {
        let (layer, mask, glow) = (CALayer::new(), CALayer::new(), CALayer::new());
        let wheel = wheel(3200.0);
        layer.addSublayer(&wheel);
        let near: Vec<_> = [(2.0, 1.0), (5.0, 0.22), (10.0, 0.10), (18.0, 0.05)].iter().map(|(w, a)| stroke(*w, *a)).collect();
        let tail: Vec<_> = [(3.0, 0.30), (3.0, 0.16)].iter().map(|(w, a)| stroke(*w, *a)).collect();
        mask.addSublayer(&near[0]);
        for s in &near[1..] { glow.addSublayer(s) }
        for s in &tail { s.setOpacity(0.0); mask.addSublayer(s) }
        mask.addSublayer(&glow);
        glow.setOpacity(0.6);
        unsafe { layer.setMask(Some(&mask)) };
        layer.setZPosition(20.0);
        Ring { layer, wheel, near, tail, glow, at: rect(0.0, 0.0, 0.0, 0.0), drift }
    }

    pub fn go(&mut self, r: CGRect, from: Option<CGRect>, moved: bool) {
        if r == self.at { return }
        let first = self.at.size.width == 0.0;
        self.at = r;
        let p = round(r, 10.0);
        let f = from.map(|f| round(f, 10.0));
        for s in &self.near { repath(s, f.as_deref(), &p, (!first).then_some(SNAP)) }
        for (s, t) in self.tail.iter().zip([TAIL, TAIL2]) {
            repath(s, f.as_deref(), &p, (!first).then_some(t));
            if moved { keys(s, "opacity", &[1.0, 1.0, 0.0], t.0 * 1.1, 1.0) }
        }
        let mid = CGPoint::new(r.origin.x + r.size.width / 2.0, r.origin.y + r.size.height / 2.0);
        place(&self.wheel, rect(mid.x - 1600.0, mid.y - 1600.0, 3200.0, 3200.0), (!first).then_some(SNAP));
        if moved || first { self.flare() }
    }

    /// Bright and turning for a moment, then at rest. At rest it costs nothing.
    pub fn flare(&self) {
        keys(&self.glow, "opacity", &[1.0, 0.9, 0.6], 1.2, 1.0);
        let t = std::f64::consts::TAU;
        if self.drift { keys(&self.wheel, "transform.rotation.z", &[0.0, t], 9.0, f32::MAX) } else {
            // Ease out by hand: equal times, shrinking steps.
            let v: Vec<f64> = (0..=24).map(|i| { let u = i as f64 / 24.0; t * 0.5 * (1.0 - (1.0 - u).powi(3)) }).collect();
            keys(&self.wheel, "transform.rotation.z", &v, 1.6, 1.0);
        }
    }
}

/// A pane on screen: a card that clips its terminal, with a title and an
/// edge that shows the agent's state.
pub struct Card {
    pub layer: Retained<CALayer>,
    pub term: Term,
    title: Retained<CATextLayer>,
    note: Retained<CATextLayer>,
    dot: Retained<CALayer>,
    view: Retained<CALayer>,
    veil: Retained<CALayer>,
    edge: Retained<CAShapeLayer>,
    pub at: CGRect,
    pub state: String,
    pub on: bool,
}

pub const HEAD: f64 = 22.0;

impl Card {
    pub fn new(cols: u16, rows: u16) -> Card {
        let term = Term::new(cols, rows);
        let (layer, view, veil, dot, edge) = (CALayer::new(), CALayer::new(), CALayer::new(), CALayer::new(), stroke(2.0, 1.0));
        layer.setBackgroundColor(Some(&color((10, 10, 14), 1.0)));
        layer.setCornerRadius(10.0);
        layer.setCornerCurve(unsafe { kCACornerCurveContinuous });
        layer.setMasksToBounds(true);
        layer.setBorderWidth(1.0);
        layer.setBorderColor(Some(&color((255, 255, 255), 0.10)));
        view.setMasksToBounds(true);
        view.setAnchorPoint(CGPoint::new(0.0, 0.0));
        term.layer.setAnchorPoint(CGPoint::new(0.0, 0.0));
        view.addSublayer(&term.layer);
        veil.setBackgroundColor(Some(&color((10, 10, 14), 1.0)));
        veil.setAnchorPoint(CGPoint::new(0.0, 0.0));
        veil.setOpacity(0.0);
        let title = text("", 11.5, (205, 205, 215), 0.23);
        let note = text("", 11.0, (140, 140, 150), 0.0);
        dot.setCornerRadius(3.5);
        for l in [&*view, &*title as &CALayer, &*note, &*dot, &*veil, &*edge] { layer.addSublayer(l) }
        edge.setOpacity(0.0);
        layer.setOpacity(0.0);
        Card { layer, term, title, note, dot, view, veil, edge, at: rect(0.0, 0.0, 0.0, 0.0), state: "none".into(), on: false }
    }

    /// `from`: where a card that was not on screen starts.
    pub fn show(&mut self, r: CGRect, from: Option<CGRect>, cw: f64, how: Option<(f64, f64)>) {
        place_from(&self.layer, from, r, how);
        fade(&self.layer, 1.0, 0.10);
        (self.at, self.on) = (r, true);
        self.title.setFrame(rect(cw + 14.0, 4.0, 150.0, 16.0));
        self.note.setFrame(rect(cw + 168.0, 4.0, r.size.width - cw - 180.0, 16.0));
        self.dot.setFrame(rect(cw, 9.0, 7.0, 7.0));
        self.view.setFrame(rect(cw, HEAD, r.size.width - 2.0 * cw, r.size.height - HEAD - 4.0));
        self.veil.setBounds(rect(0.0, 0.0, r.size.width, r.size.height));
        repath(&self.edge, None, &round(rect(1.0, 1.0, r.size.width - 2.0, r.size.height - 2.0), 9.0), how);
    }

    pub fn hide(&mut self, to: CGRect, dur: f64) {
        self.on = false;
        place(&self.layer, to, Some((dur, 0.0)));
        fade(&self.layer, 0.0, dur * 0.8);
    }

    pub fn dim(&self, on: bool) { fade(&self.veil, if on { 0.28 } else { 0.0 }, 0.16) }

    pub fn facts(&mut self, title: &str, note: &str, state: &str) {
        say(&self.title, title);
        say(&self.note, note);
        self.dot.setBackgroundColor(Some(&color(state_color(state), 1.0)));
        if state == self.state { return }
        self.state = state.to_string();
        self.edge.removeAllAnimations();
        self.edge.setLineDashPattern(None);
        self.edge.setStrokeColor(Some(&color(state_color(state), 1.0)));
        let (w, h) = (self.at.size.width, self.at.size.height);
        match state {
            // Two beats, then it holds: it waits for him, it does not nag.
            "blocked" => {
                self.edge.setOpacity(0.75);
                keys(&self.edge, "opacity", &[0.0, 1.0, 0.25, 1.0, 0.75], 1.0, 1.0);
                keys(&self.edge, "lineWidth", &[2.0, 7.0, 2.0, 6.0, 2.0], 1.0, 1.0);
            }
            // One sweep around the card, then gone.
            "done" => {
                self.edge.setOpacity(0.0);
                keys(&self.edge, "strokeEnd", &[0.0, 0.85, 1.0, 1.0, 1.0], 1.1, 1.0);
                keys(&self.edge, "opacity", &[1.0, 1.0, 1.0, 0.6, 0.0], 1.1, 1.0);
                keys(&self.edge, "lineWidth", &[4.0, 4.0, 4.0, 3.0, 2.0], 1.1, 1.0);
            }
            "error" => {
                self.edge.setOpacity(0.7);
                keys(&self.layer, "position.x", &[0.0, -7.0, 6.0, -4.0, 2.0, 0.0].map(|d| self.layer.position().x + d), 0.32, 1.0);
            }
            // A short light that runs along the edge while the agent works.
            "working" => {
                let round = 2.0 * (w + h) - 16.0;
                let dash = [num(70.0), num(round - 70.0)];
                self.edge.setLineDashPattern(Some(&NSArray::from_retained_slice(&dash)));
                self.edge.setOpacity(0.8);
                keys(&self.edge, "lineDashPhase", &[round, 0.0], 3.2, f32::MAX);
            }
            _ => fade(&self.edge, 0.0, 0.3),
        }
    }
}

/// The tab bar: words, a pill that slides under the tab in front, and a thin
/// gradient line that glows a little.
pub struct Tabs { pub layer: Retained<CALayer>, pill: Retained<CALayer>, line: Retained<CAGradientLayer>, tabs: Vec<Tab>, pub hits: Vec<CGRect> }
struct Tab { text: Retained<CATextLayer>, dot: Retained<CALayer>, name: String, state: String }

impl Tabs {
    pub fn new() -> Tabs {
        let (layer, pill, line) = (CALayer::new(), CALayer::new(), CAGradientLayer::new());
        pill.setBackgroundColor(Some(&color((255, 255, 255), 0.09)));
        pill.setCornerRadius(8.0);
        let c: Vec<CFRetained<CGColor>> = DRIFT.iter().map(|c| color(*c, 1.0)).collect();
        let c: Vec<&AnyObject> = c.iter().map(|c| obj(&**c)).collect();
        unsafe { line.setColors(Some(&NSArray::from_slice(&c))) };
        line.setStartPoint(CGPoint::new(0.0, 0.5));
        line.setEndPoint(CGPoint::new(1.0, 0.5));
        line.setCornerRadius(1.0);
        line.setShadowColor(Some(&color((120, 130, 255), 1.0)));
        line.setShadowOpacity(0.9);
        line.setShadowRadius(5.0);
        line.setShadowOffset(CGSize::new(0.0, 0.0));
        layer.addSublayer(&pill);
        layer.addSublayer(&line);
        Tabs { layer, pill, line, tabs: Vec::new(), hits: Vec::new() }
    }

    pub fn show(&mut self, want: &[(String, String, bool)], x0: f64, moved: bool) {
        while self.tabs.len() > want.len() {
            let t = self.tabs.pop().unwrap();
            t.text.removeFromSuperlayer();
            t.dot.removeFromSuperlayer();
        }
        self.hits.clear();
        let mut x = x0;
        for (i, (name, state, active)) in want.iter().enumerate() {
            let label = format!("{}  {}", i + 1, name);
            let w = label.chars().count() as f64 * 7.0 + 44.0;
            let r = rect(x, 7.0, w, 28.0);
            let new = i >= self.tabs.len();
            if new {
                let (text, dot) = (text("", 12.5, (225, 225, 235), 0.23), CALayer::new());
                dot.setCornerRadius(3.5);
                self.layer.addSublayer(&text);
                self.layer.addSublayer(&dot);
                self.tabs.push(Tab { text, dot, name: String::new(), state: String::new() });
            }
            let t = &mut self.tabs[i];
            if t.name != label { say(&t.text, &label); t.name = label }
            let how = (!new).then_some(SNAP);
            place(&t.text, rect(x + 26.0, 13.0, w - 34.0, 18.0), how);
            place(&t.dot, rect(x + 12.0, 17.5, 7.0, 7.0), how);
            fade(&t.text, if *active { 1.0 } else { 0.55 }, 0.15);
            if new { keys(&t.text, "opacity", &[0.0, t.text.opacity() as f64], 0.2, 1.0) }
            if t.state != *state {
                t.state = state.clone();
                t.dot.setBackgroundColor(Some(&color(state_color(state), 1.0)));
                t.dot.removeAnimationForKey(ns_string!("transform.scale"));
                match state.as_str() {
                    "blocked" => keys(&t.dot, "transform.scale", &[1.0, 2.1, 0.9, 1.9, 1.0], 0.9, 1.0),
                    "done" => keys(&t.dot, "transform.scale", &[0.2, 1.6, 1.0], 0.35, 1.0),
                    "working" => keys(&t.dot, "transform.scale", &[1.0, 0.55, 1.0], 1.1, f32::MAX),
                    _ => {}
                }
            }
            if *active {
                let how = (moved && self.pill.bounds().size.width > 0.0).then_some(SNAP);
                place(&self.pill, r, how);
                place(&self.line, rect(x + 10.0, 35.0, w - 20.0, 2.0), how);
                if moved { keys(&self.line, "shadowRadius", &[12.0, 9.0, 5.0], 0.8, 1.0) }
            }
            self.hits.push(r);
            x += w + 6.0;
        }
    }
}

/// The list of panes on the left, sorted by who needs him.
pub struct Side { pub layer: Retained<CALayer>, rows: Vec<(String, Retained<CALayer>, Retained<CATextLayer>, Retained<CATextLayer>, Retained<CALayer>)>, pub open: bool, pub hits: Vec<(CGRect, String)> }
pub const SIDE_W: f64 = 230.0;

impl Side {
    pub fn new(h: f64) -> Side {
        let layer = CALayer::new();
        layer.setBackgroundColor(Some(&color((22, 22, 30), 1.0)));
        layer.setFrame(rect(-SIDE_W, 0.0, SIDE_W, h));
        let line = CALayer::new();
        line.setBackgroundColor(Some(&color((255, 255, 255), 0.08)));
        line.setFrame(rect(SIDE_W - 1.0, 0.0, 1.0, 4000.0));
        layer.addSublayer(&line);
        Side { layer, rows: Vec::new(), open: false, hits: Vec::new() }
    }

    pub fn show(&mut self, want: &[(String, String, String, String, bool)], h: f64) {
        place(&self.layer, rect(if self.open { 0.0 } else { -SIDE_W }, 0.0, SIDE_W, h), Some(SOFT));
        self.rows.retain(|r| {
            let keep = want.iter().any(|w| w.0 == r.0);
            if !keep { r.1.removeFromSuperlayer() }
            keep
        });
        self.hits.clear();
        for (i, (pane, name, note, state, focused)) in want.iter().enumerate() {
            let r = rect(8.0, 48.0 + i as f64 * 48.0, SIDE_W - 16.0, 44.0);
            if !self.rows.iter().any(|x| x.0 == *pane) {
                let (row, a, b, dot) = (CALayer::new(), text("", 13.0, (225, 225, 235), 0.23), text("", 11.0, (140, 140, 150), 0.0), CALayer::new());
                row.setCornerRadius(8.0);
                a.setFrame(rect(26.0, 5.0, SIDE_W - 56.0, 18.0));
                b.setFrame(rect(26.0, 23.0, SIDE_W - 56.0, 16.0));
                dot.setFrame(rect(10.0, 11.0, 8.0, 8.0));
                dot.setCornerRadius(4.0);
                for l in [&*a as &CALayer, &*b, &*dot] { row.addSublayer(l) }
                row.setFrame(r);
                self.layer.addSublayer(&row);
                self.rows.push((pane.clone(), row, a, b, dot));
            }
            let row = self.rows.iter().find(|x| x.0 == *pane).unwrap();
            say(&row.2, name);
            say(&row.3, note);
            row.4.setBackgroundColor(Some(&color(state_color(state), 1.0)));
            row.1.setBackgroundColor(Some(&color((255, 255, 255), if *focused { 0.09 } else { 0.0 })));
            place(&row.1, r, Some(SOFT)); // a pane that needs him slides up the list
            self.hits.push((r, pane.clone()));
        }
    }
}

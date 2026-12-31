// One pane's terminal: libghostty-vt parses, CoreText draws each row into its
// own small bitmap, Core Animation moves the bitmaps. A row is drawn again
// only when its cells change, and scrolling moves rows without drawing them.
use crate::vt::{CellWide, Coordinate, Point, Style, StyleColor, Terminal};
use objc2::rc::Retained;
use objc2_core_foundation::{CFRange, CFRetained, CFString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_core_text::{CTFont, CTFontOrientation, CTFontSymbolicTraits};
use objc2_quartz_core::CALayer;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ptr::{NonNull, null, null_mut};

pub const SCALE: f64 = 2.0;
/// The first 16 colours of a dark theme.
const PAL: [u32; 16] = [0x000000, 0xd63232, 0x00bb00, 0xbbbb00, 0x4a6cff, 0xc93cc9, 0x00bbbb, 0xbbbbbb, 0x6e6e6e, 0xff5555, 0x55ff55, 0xffff55, 0x7088ff, 0xff55ff, 0x55ffff, 0xffffff];
const FG: (u8, u8, u8) = (0xbb, 0xbb, 0xbb);

type GlyphMap = HashMap<(char, bool), (usize, u16)>;
pub struct Font { fonts: RefCell<Vec<CFRetained<CTFont>>>, map: RefCell<GlyphMap>, pub cw: f64, pub ch: f64, ascent: f64 }

impl Font {
    pub fn new(name: &str, size: f64) -> Font {
        // SAFETY: plain CoreText calls on live objects; the arrays outlive the calls.
        unsafe {
            let f = CTFont::with_name(&CFString::from_str(name), size, null());
            let b = f.copy_with_symbolic_traits(size, null(), CTFontSymbolicTraits::TraitBold, CTFontSymbolicTraits::TraitBold).unwrap_or(f.clone());
            let (mut c, mut g) = ([b'M' as u16], [0u16]);
            f.glyphs_for_characters(NonNull::from(&mut c[0]), NonNull::from(&mut g[0]), 1);
            let adv = f.advances_for_glyphs(CTFontOrientation::Horizontal, NonNull::from(&mut g[0]), null_mut(), 1);
            let (a, d, l) = (f.ascent(), f.descent(), f.leading());
            let half = |v: f64| (v * SCALE).round() / SCALE; // whole device pixels
            Font { cw: half(adv), ch: half(a + d + l), ascent: half(a), fonts: RefCell::new(vec![f, b]), map: RefCell::default() }
        }
    }

    fn glyph(&self, c: char, bold: bool) -> (usize, u16) {
        if let Some(g) = self.map.borrow().get(&(c, bold)) { return *g }
        let mut u = [0u16; 2];
        let n = c.encode_utf16(&mut u).len();
        let mut g = [0u16; 2];
        let mut fonts = self.fonts.borrow_mut();
        let base = fonts[bold as usize].clone();
        // SAFETY: both arrays hold n elements and outlive the calls.
        let hit = unsafe {
            if base.glyphs_for_characters(NonNull::from(&mut u[0]), NonNull::from(&mut g[0]), n as isize) {
                (bold as usize, g[0])
            } else {
                let f = base.for_string(&CFString::from_str(&c.to_string()), CFRange { location: 0, length: n as isize });
                f.glyphs_for_characters(NonNull::from(&mut u[0]), NonNull::from(&mut g[0]), n as isize);
                fonts.push(f);
                (fonts.len() - 1, g[0])
            }
        };
        self.map.borrow_mut().insert((c, bold), hit);
        hit
    }
}

fn rgb(c: StyleColor, dflt: (u8, u8, u8)) -> (u8, u8, u8) {
    let hex = |v: u32| ((v >> 16) as u8, (v >> 8) as u8, v as u8);
    match c {
        StyleColor::None => dflt,
        StyleColor::Rgb(r, g, b) => (r, g, b),
        StyleColor::Palette(i @ 0..=15) => hex(PAL[i as usize]),
        StyleColor::Palette(i @ 16..=231) => {
            let i = i - 16;
            let l = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            (l(i / 36), l(i / 6 % 6), l(i % 6))
        }
        StyleColor::Palette(i) => { let v = 8 + (i - 232) * 10; (v, v, v) }
    }
}

#[derive(Clone, PartialEq)]
struct Cell { c: char, st: Style, wide: bool }

struct Row { layer: Retained<CALayer>, cells: Vec<Cell> }

pub struct Term {
    pub t: Terminal,
    pub cols: u16,
    pub rows: u16,
    /// Rows live here; it is taller than what shows by one row, for scrolling.
    pub layer: Retained<CALayer>,
    pub cursor: Retained<CALayer>,
    lines: Vec<Row>,
    /// How far back the view is, in points; under 0 or over the top is the stretch at an end.
    pub off: f64,
    pub dirty: bool,
}

impl Term {
    pub fn new(cols: u16, rows: u16) -> Term {
        let mut t = Terminal::new(cols, rows).unwrap();
        let _ = t.set_scrollback_max_bytes(Some(8 << 20));
        let cursor = CALayer::new();
        cursor.setZPosition(5.0);
        let layer = CALayer::new();
        layer.addSublayer(&cursor);
        Term { t, cols, rows, layer, cursor, lines: Vec::new(), off: 0.0, dirty: true }
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        if (cols, rows) == (self.cols, self.rows) || cols == 0 || rows == 0 { return }
        let _ = self.t.resize(cols, rows, 8, 16);
        (self.cols, self.rows, self.dirty) = (cols, rows, true);
    }

    pub fn max_off(&self, ch: f64) -> f64 { self.t.total_rows().unwrap_or(0).saturating_sub(self.rows as usize) as f64 * ch }

    fn read(&self, y: usize) -> Vec<Cell> {
        let mut buf = ['\0'; 16];
        (0..self.cols).map(|x| {
            let blank = Cell { c: ' ', st: Style::default(), wide: false };
            let Ok(r) = self.t.grid_ref(Point::Screen(Coordinate { x, y: y as u32 })) else { return blank };
            let has = r.has_text().unwrap_or(false) && r.graphemes(&mut buf).unwrap_or(0) > 0;
            Cell { c: if has { buf[0] } else { ' ' }, st: r.style().unwrap_or_default(), wide: r.wide() == Ok(CellWide::Wide) }
        }).collect()
    }

    /// Bring the layers up to the terminal; returns how many rows were drawn.
    pub fn draw(&mut self, f: &Font, focused: bool) -> usize {
        self.dirty = false;
        let total = self.t.total_rows().unwrap_or(0);
        let live = total.saturating_sub(self.rows as usize);
        let clamped = self.off.clamp(0.0, live as f64 * f.ch);
        let back = (clamped / f.ch).ceil() as usize;
        let first = live - back.min(live);
        let frac = back as f64 * f.ch - self.off;
        while self.lines.len() < self.rows as usize + 1 {
            let l = CALayer::new();
            l.setContentsScale(SCALE);
            l.setAnchorPoint(CGPoint::new(0.0, 0.0));
            self.layer.addSublayer(&l);
            self.lines.push(Row { layer: l, cells: Vec::new() });
        }
        while self.lines.len() > self.rows as usize + 1 { self.lines.pop().unwrap().layer.removeFromSuperlayer() }
        // While scrolling by a row most rows only move: reuse the bitmap that
        // already shows the same cells instead of drawing it again.
        let mut old: Vec<Row> = self.lines.drain(..).collect();
        let mut drawn = 0;
        for i in 0..=self.rows as usize {
            let cells = if first + i < total { self.read(first + i) } else { Vec::new() };
            let at = old.iter().position(|r| r.cells == cells).unwrap_or(0);
            let mut row = old.swap_remove(at);
            if row.cells != cells {
                draw_row(&row.layer, &cells, f);
                row.cells = cells;
                drawn += 1;
            }
            row.layer.setPosition(CGPoint::new(0.0, i as f64 * f.ch - frac));
            self.lines.push(row);
        }
        let (cx, cy) = (self.t.cursor_x().unwrap_or(0) as f64, self.t.cursor_y().unwrap_or(0) as f64);
        let r = CGRect::new(CGPoint::new(cx * f.cw, cy * f.ch + self.off), CGSize::new(f.cw, f.ch));
        self.cursor.setHidden(!self.t.cursor_visible().unwrap_or(true));
        self.cursor.setOpacity(if focused { 0.55 } else { 0.18 });
        crate::look::glide(&self.cursor, r, focused);
        drawn
    }
}

fn draw_row(layer: &CALayer, cells: &[Cell], f: &Font) {
    let (w, h) = ((cells.len() as f64 * f.cw * SCALE).ceil() as usize, (f.ch * SCALE).ceil() as usize);
    layer.setBounds(CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(w as f64 / SCALE, h as f64 / SCALE)));
    // SAFETY: CoreGraphics owns the bitmap (null data); arrays outlive each call.
    unsafe {
        if w == 0 { layer.setContents(None); return }
        let space = CGColorSpace::with_name(Some(kCGColorSpaceSRGB));
        let Some(cx) = CGBitmapContextCreate(null_mut(), w, h, 8, 0, space.as_deref(), CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0) else { return };
        let g = Some(&*cx);
        CGContext::scale_ctm(g, SCALE, SCALE);
        let set = |c: (u8, u8, u8), a: f64| CGContext::set_rgb_fill_color(g, c.0 as f64 / 255.0, c.1 as f64 / 255.0, c.2 as f64 / 255.0, a);
        let mut runs: HashMap<(usize, (u8, u8, u8), bool), (Vec<u16>, Vec<CGPoint>)> = HashMap::new();
        for (x, c) in cells.iter().enumerate() {
            let (mut fg, mut bg) = (rgb(c.st.fg_color, if c.st.bold { (255, 255, 255) } else { FG }), rgb(c.st.bg_color, (0, 0, 0)));
            if c.st.inverse { std::mem::swap(&mut fg, &mut bg) }
            let px = x as f64 * f.cw;
            let span = if c.wide { 2.0 } else { 1.0 };
            if c.st.bg_color != StyleColor::None || c.st.inverse {
                set(bg, 1.0);
                CGContext::fill_rect(g, CGRect::new(CGPoint::new(px, 0.0), CGSize::new(f.cw * span, f.ch)));
            }
            if c.st.underline {
                set(fg, 0.8);
                CGContext::fill_rect(g, CGRect::new(CGPoint::new(px, 1.0), CGSize::new(f.cw * span, 1.0)));
            }
            if c.c != ' ' && !c.st.invisible {
                let (font, glyph) = f.glyph(c.c, c.st.bold);
                let r = runs.entry((font, fg, c.st.faint)).or_default();
                r.0.push(glyph);
                r.1.push(CGPoint::new(px, f.ch - f.ascent));
            }
        }
        let fonts = f.fonts.borrow();
        for ((font, fg, faint), (mut gl, mut ps)) in runs {
            set(fg, if faint { 0.55 } else { 1.0 });
            fonts[font].draw_glyphs(NonNull::from(&mut gl[0]), NonNull::from(&mut ps[0]), gl.len(), &cx);
        }
        let img = CGBitmapContextCreateImage(g);
        layer.setContents(img.as_deref().map(|i| &*(i as *const CGImage as *const objc2::runtime::AnyObject)));
    }
}

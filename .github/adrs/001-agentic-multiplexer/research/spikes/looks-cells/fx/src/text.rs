// Cells drawn to pixels with the terminal's own font, so a pane can move as a picture
// and be swapped for real cells when it lands.
use crate::gfx::{Img, PAD};
use crate::{p3, Cell, Grid};
use core_foundation::{base::{CFRange, TCFType}, string::{CFString, CFStringRef}};
use core_graphics::{color_space::CGColorSpace, context::CGContext, geometry::CGPoint};
use core_text::font::{new_from_name, CTFont, CTFontRef};
use std::collections::HashMap;

extern "C" {
    fn CTFontCreateForString(f: CTFontRef, s: CFStringRef, r: CFRange) -> CTFontRef;
}

pub struct Text {
    pub name: String,
    font: CTFont,
    pub cw: usize,
    pub ch: usize,
    base: f64, // baseline above the cell's bottom
    glyphs: HashMap<char, Vec<u8>>,
}

impl Text {
    pub fn new(name: &str, px: f64, cw: usize, ch: usize) -> Text {
        let font = new_from_name(name, px).expect("font");
        let face = font.ascent() + font.descent() + font.leading();
        // as Ghostty: the face is centred in the cell and its baseline rounded
        let base = ((ch as f64 - face) / 2.0 + font.leading() / 2.0 + font.descent()).round();
        Text { name: name.into(), font, cw, ch, base, glyphs: HashMap::new() }
    }

    fn glyph(&mut self, c: char) -> &[u8] {
        let (cw, ch) = (self.cw, self.ch);
        if !self.glyphs.contains_key(&c) {
            let g = boxes(c, cw, ch).unwrap_or_else(|| self.raster(c));
            self.glyphs.insert(c, g);
        }
        &self.glyphs[&c]
    }

    fn raster(&self, c: char) -> Vec<u8> {
        let mut buf = vec![0u8; self.cw * self.ch];
        let cs = CGColorSpace::create_device_gray();
        let ctx = CGContext::create_bitmap_context(Some(buf.as_mut_ptr() as *mut _), self.cw, self.ch, 8, self.cw, &cs, 0);
        ctx.set_allows_font_smoothing(true);
        ctx.set_should_smooth_fonts(false);
        ctx.set_should_antialias(true);
        ctx.set_gray_fill_color(1.0, 1.0);
        let mut u = [0u16; 2];
        let n = c.encode_utf16(&mut u).len() as isize;
        let mut g = [0u16; 2];
        let mut font = self.font.clone();
        if !unsafe { font.get_glyphs_for_characters(u.as_ptr(), g.as_mut_ptr(), n) } {
            let s = CFString::new(&c.to_string());
            font = unsafe { CTFont::wrap_under_create_rule(CTFontCreateForString(font.as_concrete_TypeRef(), s.as_concrete_TypeRef(), CFRange { location: 0, length: n })) };
            unsafe { font.get_glyphs_for_characters(u.as_ptr(), g.as_mut_ptr(), n) };
        }
        font.draw_glyphs(&g[..1], &[CGPoint::new(0.0, self.base)], ctx);
        buf
    }

    /// A picture of some cells on an opaque background, with the margin `Gfx::scaled` needs.
    pub fn draw(&mut self, g: &Grid, bg: [u8; 3]) -> Img {
        let (cw, ch) = (self.cw, self.ch);
        let (cols, rows) = (g.first().map_or(0, |r| r.len()), g.len());
        let w = cols * cw + PAD as usize;
        let mut im = Img::new(w, rows * ch + PAD as usize);
        for (r, row) in g.iter().enumerate() {
            for (c, cell) in row.iter().enumerate() {
                let Cell { ch: sym, fg, bg: cbg } = *cell;
                let b = p3(cbg.unwrap_or(bg));
                let f = p3(fg);
                let cov = if sym == ' ' { None } else { Some(self.glyph(sym)) };
                let solid = [b[0], b[1], b[2], 255];
                for y in 0..ch {
                    let o = ((r * ch + y) * w + c * cw) * 4;
                    let line = &mut im.px[o..o + cw * 4];
                    for p in line.chunks_exact_mut(4) {
                        p.copy_from_slice(&solid);
                    }
                    let Some(cov) = cov else { continue };
                    for (p, a) in line.chunks_exact_mut(4).zip(&cov[y * cw..]) {
                        if *a > 0 {
                            for k in 0..3 {
                                p[k] = ((b[k] as u32 * (255 - *a as u32) + f[k] as u32 * *a as u32 + 127) / 255) as u8;
                            }
                        }
                    }
                }
            }
        }
        im
    }
}

/// Box drawing: Ghostty draws these itself, edge to edge, so the font's own will not line up.
fn boxes(c: char, w: usize, h: usize) -> Option<Vec<u8>> {
    let (mx, my, t) = (w as f32 / 2.0, h as f32 / 2.0, 1.0f32);
    let r = mx;
    let f: Box<dyn Fn(f32, f32) -> f32> = match c {
        '─' => Box::new(move |_, y| (y - my).abs()),
        '│' => Box::new(move |x, _| (x - mx).abs()),
        '╭' | '╮' | '╰' | '╯' => {
            let (sx, sy) = (if "╭╰".contains(c) { 1.0 } else { -1.0 }, if "╭╮".contains(c) { 1.0 } else { -1.0 });
            Box::new(move |x, y| {
                let (u, v) = ((x - mx) * sx, (y - my) * sy);
                if u > r { v.abs() } else if v > r { u.abs() } else { (((u - r).powi(2) + (v - r).powi(2)).sqrt() - r).abs() }
            })
        }
        _ => return None,
    };
    let mut o = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            o[y * w + x] = ((t + 0.5 - f(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    Some(o)
}

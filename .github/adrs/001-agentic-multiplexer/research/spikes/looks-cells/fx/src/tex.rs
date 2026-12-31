// The sprite sheets: everything that glows is painted once, at start, then only moved and cropped.
// A drifting colour is a crop window sliding along a strip that repeats every PERIOD pixels.
use crate::gfx::{upload, upload_loop, Gfx, Img};

pub const OUT: i32 = 26; // how far the halo reaches outside the line
pub const INN: i32 = 14; // and inside it, where text is; also the corner radius
const T: i32 = OUT + INN;
pub const PERIOD: i32 = 1200;
const TILE: i32 = 1024;
const LEVELS: i32 = 8;
const PHASES: i32 = 48;
const CAP: i32 = 10;

pub const HUE: u32 = 0;
pub const AMBER: u32 = 1;
pub const GREEN: u32 = 2;
pub const RED: u32 = 3;
pub const LILAC: u32 = 4;
pub const GREY: u32 = 5;
pub const PILL_ACTIVE: u32 = 0;
pub const PILL_IDLE: u32 = 1;
pub const PILL_CHIP: u32 = 2;
pub const PILL_AMBER: u32 = 3;
pub const PILL_GREEN: u32 = 4;
pub const PILL_RED: u32 = 5;
pub const COMET: u32 = 300;
pub const PULSE: u32 = 310;
pub const SPIN: u32 = 311;
pub const DIM: u32 = 400;
pub const COMET_R: i32 = 80;

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)
}
fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The drift: blue, pink, purple.
pub fn hue(phase: f32) -> [f32; 3] {
    let (a, b, c) = ([0.0, 0.69, 1.0], [1.0, 0.37, 0.53], [0.69, 0.53, 1.0]);
    let k = phase.rem_euclid(1.0) * 3.0;
    match k as i32 {
        0 => mix(a, b, smooth(k)),
        1 => mix(b, c, smooth(k - 1.0)),
        _ => mix(c, a, smooth(k - 2.0)),
    }
}

fn set_color(set: u32, phase: f32) -> [f32; 3] {
    match set {
        HUE => hue(phase),
        AMBER => [1.0, 0.70, 0.10],
        GREEN => [0.10, 0.86, 0.45],
        RED => [1.0, 0.30, 0.32],
        LILAC => [0.77, 0.55, 1.0],
        _ => [0.35, 0.35, 0.38],
    }
}

/// Colour and alpha at `d` pixels from the line, positive outside.
fn glow(d: f32, lvl: f32, c: [f32; 3], light: bool) -> ([f32; 3], f32) {
    let core = (1.7 - d.abs()).clamp(0.0, 1.0);
    let reach = if d > 0.0 { OUT as f32 } else { INN as f32 };
    let halo = lvl * (0.55 * (-d.abs() / 3.5).exp() + 0.30 * (-d.abs() / 10.0).exp()) * smooth(1.0 - d.abs() / reach);
    let line = core * (0.62 + 0.38 * lvl);
    (if light { c } else { mix(c, [1.0; 3], core * lvl * 0.45) }, line + (1.0 - line) * halo)
}

fn ring_sheets(out: &mut Vec<u8>, set: u32, light: bool) {
    let (w, ph) = if set == HUE { (PERIOD + TILE, PHASES) } else { (TILE, 1) };
    let mut hs = Img::new(w as usize, (T * 2 * LEVELS) as usize);
    let mut vs = Img::new((T * 2 * LEVELS) as usize, w as usize);
    let mut co = Img::new((T * ph) as usize, (T * 4 * LEVELS) as usize);
    for l in 0..LEVELS {
        let lvl = l as f32 / (LEVELS - 1) as f32;
        for x in 0..w {
            let c = set_color(set, x as f32 / PERIOD as f32);
            for k in 0..T {
                let e = k as f32 + 0.5;
                for (side, d) in [(0, OUT as f32 - e), (1, e - INN as f32)] {
                    let (c, a) = glow(d, lvl, c, light);
                    let row = (T * (2 * l + side) + k) as usize;
                    hs.set(x as usize, row, c, a);
                    vs.set(row, x as usize, c, a);
                }
            }
        }
        for q in 0..4 {
            for p in 0..ph {
                for y in 0..T {
                    for x in 0..T {
                        // distance from the arc, measured from its centre INN inside both edges
                        let (u, v) = (if q % 2 == 0 { T - 1 - x } else { x }, if q < 2 { T - 1 - y } else { y });
                        let r = ((u as f32 + 0.5).powi(2) + (v as f32 + 0.5).powi(2)).sqrt();
                        let phase = p as f32 / ph as f32 + (x + y) as f32 / PERIOD as f32;
                        let (c, a) = glow(r - INN as f32, lvl, set_color(set, phase), light);
                        co.set((p * T + x) as usize, ((l * 4 + q) * T + y) as usize, c, a);
                    }
                }
            }
        }
    }
    upload(out, 100 + set * 3, &hs);
    upload(out, 101 + set * 3, &vs);
    upload(out, 102 + set * 3, &co);
}

fn pill_px(style: u32, phase: f32, y: f32, h: f32, edge: f32, light: bool) -> ([f32; 3], f32) {
    let inside = (edge + 0.5).clamp(0.0, 1.0);
    let k = y / h;
    let (c, a) = match style {
        PILL_ACTIVE => (hue(phase), 0.46 - 0.26 * k),
        PILL_IDLE => (if light { [0.0; 3] } else { [1.0; 3] }, 0.07),
        PILL_CHIP => (if light { [0.97; 3] } else { [0.045, 0.045, 0.065] }, 1.0),
        PILL_AMBER => ([1.0, 0.70, 0.10], 0.30 - 0.14 * k),
        PILL_GREEN => ([0.10, 0.86, 0.45], 0.26 - 0.12 * k),
        _ => ([1.0, 0.30, 0.32], 0.28 - 0.12 * k),
    };
    (c, a * inside)
}

fn pill_sheets(out: &mut Vec<u8>, style: u32, ch: i32, light: bool) {
    let (w, ph) = if style == PILL_ACTIVE { (PERIOD + TILE, PHASES) } else { (TILE, 1) };
    let h = ch - 6;
    let mut body = Img::new(w as usize, h as usize);
    let mut caps = Img::new((ph * 2 * CAP) as usize, h as usize);
    for y in 0..h {
        for x in 0..w {
            let (c, a) = pill_px(style, x as f32 / PERIOD as f32, y as f32, h as f32, 9.0, light);
            body.set(x as usize, y as usize, c, a);
        }
        for p in 0..ph {
            for x in 0..2 * CAP {
                let u = if x < CAP { CAP - x } else { x - CAP + 1 } as f32 - 0.5;
                let v = (CAP as f32 - (y as f32 + 0.5)).max(y as f32 + 0.5 - (h - CAP) as f32).max(0.0);
                let edge = CAP as f32 - (u * u + v * v).sqrt();
                let (c, a) = pill_px(style, p as f32 / ph as f32, y as f32, h as f32, edge, light);
                caps.set((p * 2 * CAP + x) as usize, y as usize, c, a);
            }
        }
    }
    upload(out, 200 + style * 2, &body);
    upload(out, 201 + style * 2, &caps);
}

/// Everything, once. About 50 MB of pixels in the terminal, 7 MB on the wire.
pub fn sheets(ch: i32, light: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for s in 0..6 {
        ring_sheets(&mut out, s, light);
        pill_sheets(&mut out, s, ch, light);
    }
    let n = COMET_R * 2;
    let mut im = Img::new(n as usize, n as usize);
    for y in 0..n {
        for x in 0..n {
            let r = (((x - COMET_R) as f32 + 0.5).powi(2) + ((y - COMET_R) as f32 + 0.5).powi(2)).sqrt();
            let a = 0.95 * (-(r / 7.0).powi(2)).exp() + 0.42 * (-r / 16.0).exp();
            im.set(x as usize, y as usize, mix([0.35, 0.72, 1.0], [1.0; 3], (-(r / 8.0).powi(2)).exp()), a * smooth(1.0 - r / COMET_R as f32));
        }
    }
    upload(&mut out, COMET, &im);
    // The two loops the terminal runs by itself.
    let pulse: Vec<Img> = (0..24)
        .map(|f| {
            let k = 0.5 - 0.5 * (f as f32 / 24.0 * std::f32::consts::TAU).cos();
            let mut im = Img::new(120, 48);
            for y in 0..48 {
                for x in 0..120 {
                    let (u, v) = ((x as f32 - 59.5) / 60.0, y as f32 / 48.0);
                    im.set(x, y, [1.0, 0.70, 0.10], (0.12 + 0.75 * k) * smooth(1.0 - u.abs()) * (1.0 - v).powi(2));
                }
            }
            im
        })
        .collect();
    upload_loop(&mut out, PULSE, &pulse, 50);
    let s = ch as usize;
    let spin: Vec<Img> = (0..30)
        .map(|f| {
            let mut im = Img::new(s, s);
            for y in 0..s {
                for x in 0..s {
                    let (u, v) = (x as f32 + 0.5 - s as f32 / 2.0, y as f32 + 0.5 - s as f32 / 2.0);
                    let ang = (v.atan2(u) / std::f32::consts::TAU - f as f32 / 30.0).rem_euclid(1.0);
                    let d = ((u * u + v * v).sqrt() - 8.0).abs();
                    im.set(x, y, mix([0.0, 0.69, 1.0], [0.69, 0.53, 1.0], ang), (2.4 - d).clamp(0.0, 1.0) * ang.powf(1.6));
                }
            }
            im
        })
        .collect();
    // every step of a loop redraws the whole window: FX_LOOP_MS trades smoothness for power
    let ms: usize = std::env::var("FX_LOOP_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(33);
    let few: Vec<Img> = spin.into_iter().step_by((ms / 33).max(1)).collect();
    upload_loop(&mut out, SPIN, &few, ms as u32);
    for k in 1..=16 {
        let mut im = Img::new(1, 1);
        im.set(0, 0, [0.0; 3], k as f32 * 0.045);
        upload(&mut out, DIM + k, &im);
    }
    out
}

/// A glowing rounded line around x0,y0,x1,y1 (the line's centre), 4 edges and 4 corners.
pub fn ring(g: &mut Gfx, set: u32, key: u32, r: [f32; 4], lvl: f32, drift: i32, z: i32) {
    let [x0, y0, x1, y1] = r.map(|v| v.round() as i32);
    if x1 - x0 < 2 * INN || y1 - y0 < 2 * INN - 2 {
        return;
    }
    let l = (lvl.clamp(0.0, 1.0) * (LEVELS - 1) as f32).round() as i32;
    let id = 100 + set * 3;
    let k = key * 64;
    let wrap = |v: i32| if set == HUE { (v + drift).rem_euclid(PERIOD) } else { 0 };
    for (n, (x, y)) in [(x0 - OUT, y0 - OUT), (x1 - INN, y0 - OUT), (x0 - OUT, y1 - INN), (x1 - INN, y1 - INN)].into_iter().enumerate() {
        let p = wrap(x + y) * PHASES / PERIOD;
        g.crop(id + 2, k + n as u32, (x, y), (p * T, (l * 4 + n as i32) * T, T, T), z);
    }
    let mut n = 0;
    for (side, y) in [(0, y0 - OUT), (1, y1 - INN)] {
        let mut x = x0 + INN;
        while x < x1 - INN {
            let w = (x1 - INN - x).min(TILE);
            g.crop(id, k + n, (x, y), (wrap(x + y), T * (2 * l + side), w, T), z);
            (x, n) = (x + w, n + 1);
        }
    }
    let mut n = 0;
    for (side, x) in [(0, x0 - OUT), (1, x1 - INN)] {
        let mut y = y0 + INN;
        while y < y1 - INN {
            let h = (y1 - INN - y).min(TILE);
            g.crop(id + 1, k + n, (x, y), (T * (2 * l + side), wrap(x + y), T, h), z);
            (y, n) = (y + h, n + 1);
        }
    }
}

/// A filled rounded shape one row high.
pub fn pill(g: &mut Gfx, style: u32, key: u32, x0: f32, x1: f32, row: i32, drift: i32, z: i32) {
    let (x0, x1, y, h) = (x0.round() as i32, x1.round() as i32, row * g.ch + 3, g.ch - 6);
    if x1 - x0 < 2 * CAP {
        return;
    }
    let wrap = |v: i32| if style == PILL_ACTIVE { (v + drift).rem_euclid(PERIOD) } else { 0 };
    let id = 200 + style * 2;
    let cap = |x: i32| wrap(x) * PHASES / PERIOD * 2 * CAP;
    g.crop(id + 1, key * 2, (x0, y), (cap(x0), 0, CAP, h), z);
    g.crop(id + 1, key * 2 + 1, (x1 - CAP, y), (cap(x1) + CAP, 0, CAP, h), z);
    g.crop(id, key, (x0 + CAP, y), (wrap(x0 + CAP), 0, (x1 - x0 - 2 * CAP).min(TILE), h), z);
}

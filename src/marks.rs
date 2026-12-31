// The logo of the tool that runs in a pane, in the colour of the pane's state:
// a picture in two cells, or in one where there is no room. It goes to the
// terminal once, through the kitty graphics protocol, and placeholder characters
// in a row say where it is (kb/concepts/drawing.md). So to the rest of ph a logo
// is text. Not here: which colour a state has, where logos stand and what stands
// there without pictures (draw.rs), and the light that runs over the one of a
// working agent (the shader).
use crate::state::State;
use crate::look::Rgb;
use std::fmt::Write;

/// The tools by number: these, and any other program that tells ph its state.
pub const TOOLS: [&str; 3] = ["claude", "codex", "copilot"];
pub const OTHER: usize = TOOLS.len();
/// Stands for a part of a picture, which the marks that combine with it name.
pub const PLACE: char = '\u{10EEEE}';
/// Row 0, column 0, and row 0, column 1.
pub const FIRST: &str = "\u{305}\u{305}";
const SECOND: &str = "\u{305}\u{30D}";

pub fn of(agent: &str) -> usize {
    TOOLS.iter().position(|t| *t == agent).unwrap_or(OTHER)
}

/// What one picture shows. Its number is the colour of its characters, which is
/// how the protocol has it: so one says all of this.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub tool: usize,
    pub state: State,
    /// How far the mark of a working agent has got, 0 to 2, where no shader moves it.
    pub turn: usize,
    /// In two cells.
    pub wide: bool,
    /// Its pane is not the one in front.
    pub rest: bool,
    /// It is under a popup.
    pub under: bool,
}

/// Red says that a colour is one of these numbers, with the upper half of green.
const RED: u8 = 80;
const GREEN: u8 = 64;

impl Mark {
    pub fn number(&self) -> Rgb {
        (RED, GREEN | (self.wide as u8) << 2 | (self.rest as u8) << 1 | self.under as u8, (self.turn << 5 | (self.state as usize) << 2 | self.tool) as u8)
    }

    pub fn from(n: Rgb) -> Option<Mark> {
        let (g, b) = (n.1, n.2 as usize);
        let state = *State::ALL.get(b >> 2 & 7)?;
        let m = Mark { tool: b & 3, state, turn: b >> 5, wide: g & 4 != 0, rest: g & 2 != 0, under: g & 1 != 0 };
        (n.0 == RED && g & !7 == GREEN && m.turn < 3).then_some(m)
    }

    /// The characters that stand for it.
    pub fn text(&self) -> String {
        format!("{PLACE}{FIRST}{}", if self.wide { format!("{PLACE}{SECOND}") } else { String::new() })
    }
}

/// How much of each pixel a logo covers: all that is used of an official one,
/// since the state gives it its colour.
struct Mask {
    w: usize,
    h: usize,
    alpha: Vec<u8>,
}

/// The official logos, for those tools whose file is in the folder `logos` of
/// ph's own folder. Each belongs to its company, so ph ships none.
#[derive(Default)]
pub struct Logos([Option<Mask>; TOOLS.len()]);

pub fn path(dir: &str, tool: &str) -> String {
    format!("{dir}/logos/{tool}.pam")
}

impl Logos {
    /// Read once, and not while a frame is drawn.
    pub fn read(dir: &str) -> Logos {
        Logos(TOOLS.map(|t| std::fs::read(path(dir, t)).ok().and_then(|b| mask(&b))))
    }

    /// The tools whose official logo is there and can be read.
    pub fn found(&self) -> Vec<&'static str> {
        TOOLS.into_iter().zip(&self.0).filter(|t| t.1.is_some()).map(|t| t.0).collect()
    }

    /// The bytes that give the terminal a picture, at the exact size of its
    /// cells, which is what makes it as sharp as the letters. It is put in place
    /// under the number `line`: that is the colour of the line under a tab in
    /// cells, and the terminal reads the colour of an underline as that number.
    pub fn upload(&self, m: Mark, ink: Rgb, (cw, ch): (u32, u32), line: Rgb) -> Vec<u8> {
        use base64::Engine;
        let cells = 1 + m.wide as usize;
        let (w, h) = (cw.min(100) as usize * cells, ch.min(200) as usize);
        let alpha = self.0.get(m.tool).and_then(|l| l.as_ref()).map_or_else(|| own(m.tool, w, h), |l| l.fit(w, h));
        let pixels: Vec<u8> = alpha.into_iter().flat_map(|a| [ink.0, ink.1, ink.2, a]).collect();
        let data = base64::engine::general_purpose::STANDARD.encode(pixels);
        let id = u32::from_be_bytes([0, m.number().0, m.number().1, m.number().2]);
        let mut out = String::new();
        let mut head = format!("a=t,i={id},f=32,s={w},v={h},");
        let mut rest = data.as_str();
        while !rest.is_empty() {
            let (part, next) = rest.split_at(rest.len().min(4096)); // the most the protocol takes at once
            let _ = write!(out, "\x1b_G{head}q=2,m={};{part}\x1b\\", !next.is_empty() as u8);
            (head, rest) = (String::new(), next);
        }
        let _ = write!(out, "\x1b_Ga=p,U=1,q=2,i={id},p={},c={cells},r=1\x1b\\", u32::from_be_bytes([0, line.0, line.1, line.2]));
        out.into_bytes()
    }
}

/// How large a logo is in its cells, in pixels.
fn size(w: usize, h: usize) -> f32 {
    (h as f32 * 0.70).min(w as f32 - LEFT)
}

/// It stands at the left of its cells: what they have to spare is the blank
/// between it and what comes after it.
const LEFT: f32 = 1.0;

/// The middle of a small letter, in cells from the top: as MARKY in the shader.
fn middle(h: usize) -> f32 {
    (h as f32 * 0.545).floor()
}

/// One of our own marks: plain figures that remind of no company's logo, a
/// diamond, a square in a square, two chevrons, and a prompt for the rest.
fn own(tool: usize, w: usize, h: usize) -> Vec<u8> {
    let r = size(w, h) * 0.5;
    // How far a pixel is outside of the figure.
    let shape = |x: f32, y: f32| {
        let square = |x: f32, y: f32, half: f32, round: f32| {
            let (x, y) = (x.abs() - half + round, y.abs() - half + round);
            x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - round
        };
        // A line of width 2w from a to b.
        let line = |a: (f32, f32), b: (f32, f32), w: f32| {
            let (px, py, dx, dy) = (x - a.0 * r, y - a.1 * r, (b.0 - a.0) * r, (b.1 - a.1) * r);
            let u = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            (px - dx * u).hypot(py - dy * u) - w * r
        };
        match tool {
            0 => {
                let s = std::f32::consts::FRAC_1_SQRT_2;
                square((x + y) * s, (y - x) * s, r * 0.74, r * 0.14)
            }
            1 => (square(x, y, r * 0.86, r * 0.26).abs() - r * 0.10).min(square(x, y, r * 0.36, r * 0.08)),
            2 => [-0.62f32, 0.14].iter().flat_map(|t| [-0.78, 0.78].map(|x| line((x, t + 0.56), (0.0, *t), 0.14))).fold(f32::MAX, f32::min),
            _ => line((-0.72, -0.52), (-0.16, 0.0), 0.10).min(line((-0.16, 0.0), (-0.72, 0.52), 0.10)).min(line((0.14, 0.56), (0.80, 0.56), 0.10)),
        }
    };
    (0..w * h).map(|i| ((0.5 - shape((i % w) as f32 + 0.5 - LEFT - r, (i / w) as f32 + 0.5 - middle(h))).clamp(0.0, 1.0) * 255.0).round() as u8).collect()
}

impl Mask {
    /// Made smaller to fit into its cells.
    fn fit(&self, w: usize, h: usize) -> Vec<u8> {
        let step = self.w.max(self.h) as f32 / size(w, h);
        let (left, top) = (LEFT + (size(w, h) - self.w as f32 / step) / 2.0, middle(h) - self.h as f32 / step / 2.0);
        let span = |i: usize, from: f32| ((i as f32 - from) * step).floor() as i32..((i as f32 + 1.0 - from) * step).ceil() as i32;
        let at = |x: i32, y: i32| if (0..self.w as i32).contains(&x) && (0..self.h as i32).contains(&y) { self.alpha[y as usize * self.w + x as usize] as u32 } else { 0 };
        (0..w * h).map(|i| {
            let (xs, ys) = (span(i % w, left), span(i / w, top));
            let n = (xs.len() * ys.len()) as u32;
            (ys.flat_map(|y| xs.clone().map(move |x| at(x, y))).sum::<u32>() / n.max(1)) as u8
        }).collect()
    }
}

/// A picture from a PAM file, which is a few words and then the pixels, so that
/// reading it takes no crate. How much is covered is the last number of each.
fn mask(all: &[u8]) -> Option<Mask> {
    const END: &[u8] = b"ENDHDR\n";
    let end = all.windows(END.len()).position(|b| b == END)? + END.len();
    let head = std::str::from_utf8(&all[..end]).ok()?.strip_prefix("P7\n")?;
    let word = |k: &str| head.lines().find_map(|l| l.strip_prefix(k)?.trim().parse::<usize>().ok()).filter(|n| (1..=4096).contains(n));
    let (w, h, depth, px) = (word("WIDTH")?, word("HEIGHT")?, word("DEPTH")?, &all[end..]);
    if !matches!(depth, 2 | 4) || word("MAXVAL")? != 255 || px.len() < w * h * depth {
        return None;
    }
    Some(Mask { w, h, alpha: px.chunks_exact(depth).take(w * h).map(|p| p[depth - 1]).collect() })
}

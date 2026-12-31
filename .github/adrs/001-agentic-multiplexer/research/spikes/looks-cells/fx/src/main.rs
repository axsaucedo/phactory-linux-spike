// A believable phactory screen, drawn two ways from one model:
//   px     pictures for glow, shape and motion, cells for every letter at rest
//   cells  cells only, for a terminal with no graphics protocol
//   none   no motion at all
// usage: fx <px|cells|none> <scene> [log]     scenes: see `script`; `play` reads keys
mod gfx;
mod tex;
mod text;
use gfx::{free, upload, Gfx};
use std::collections::HashMap;
use std::io::Write;
use std::time::Instant;
use tex::*;
use text::Text;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell {
    pub ch: char,
    pub fg: [u8; 3],
    pub bg: Option<[u8; 3]>,
}
pub type Grid = Vec<Vec<Cell>>;
type Rc = (i32, i32, i32, i32); // x, y, w, h in cells

/// Cells are converted from sRGB to Display P3 by Ghostty, pictures are not: do it for them.
pub fn p3(c: [u8; 3]) -> [u8; 3] {
    let l = c.map(|v| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    let m = [
        0.822_462 * l[0] + 0.177_538 * l[1],
        0.033_194 * l[0] + 0.966_806 * l[1],
        0.017_083 * l[0] + 0.072_397 * l[1] + 0.910_520 * l[2],
    ];
    m.map(|v| ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }).clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
}

#[derive(Clone, Copy)]
struct Tw {
    a: f32,
    b: f32,
    t0: f32,
    d: f32,
}
impl Tw {
    fn at(v: f32) -> Tw {
        Tw { a: v, b: v, t0: 0.0, d: 0.0 }
    }
    fn v(&self, t: f32) -> f32 {
        if t >= self.t0 + self.d {
            return self.b;
        }
        let p = ((t - self.t0) / self.d).clamp(0.0, 1.0);
        self.a + (self.b - self.a) * (1.0 - (1.0 - p).powi(4))
    }
    fn to(&mut self, t: f32, b: f32, d: f32) {
        *self = Tw { a: self.v(t), b, t0: t, d };
    }
    fn on(&self, t: f32) -> bool {
        t < self.t0 + self.d
    }
}

struct Theme {
    bg: [u8; 3],
    fg: [u8; 3],
    bright: [u8; 3],
    dim: [u8; 3],
    line: [u8; 3],
    panel: [u8; 3],
}

struct Pane {
    prog: &'static str,
    name: &'static str,
    state: &'static str,
    kind: usize,
    scroll: Tw, // pixels above live
    since: f32, // when it entered its state
}

struct Tab {
    name: &'static str,
    panes: Vec<usize>,
}

/// Something that moves this frame: a picture in px mode, a block of cells in cells mode.
struct Layer {
    id: u32,
    grid: Grid,
    from: [f32; 4],
    to: [f32; 4],
    d: f32,
    scale: bool,
    z: i32,
    ring: Option<u32>,
    label: (i32, i32, i32), // columns and row of the focused label, kept above the line
}

#[derive(Clone, Copy, Debug)]
enum Act {
    Focus(i32),
    Tab(usize),
    Split,
    Close,
    Zoom,
    Swap,
    Side,
    Popup,
    Over,
    State(usize, &'static str),
    Scroll(f32),
    Live,
    Quit,
}

const BLUE: [u8; 3] = [79, 163, 255];
const SIDE_W: i32 = 26;
/// Below cell backgrounds: a popup's cells, or a program's own colours, cover the light.
const UNDER: i32 = i32::MIN / 2 - 10;

fn state_color(s: &str) -> [u8; 3] {
    match s {
        "working" => BLUE,
        "blocked" => [251, 183, 41],
        "done" => [41, 201, 121],
        "error" => [255, 92, 92],
        _ => [138, 138, 138],
    }
}
fn mark(s: &str) -> char {
    match s {
        "working" => '◐',
        "blocked" => '▲',
        "done" => '●',
        "error" => '✕',
        _ => '○',
    }
}
fn face(s: &str) -> &'static str {
    match s {
        "blocked" => "(°□°)",
        "done" => "(^ᴗ^)",
        "error" => "(×_×)",
        _ => "(•ᴗ•)",
    }
}

fn put(g: &mut Grid, x: i32, y: i32, s: &str, fg: [u8; 3], bg: Option<[u8; 3]>) -> i32 {
    let mut x = x;
    for ch in s.chars() {
        if let Some(c) = g.get_mut(y as usize).and_then(|r| r.get_mut(x as usize)) {
            *c = Cell { ch, fg, bg: bg.or(c.bg) };
        }
        x += 1;
    }
    x
}

fn boxed(g: &mut Grid, (x, y, w, h): Rc, col: impl Fn(i32, i32) -> [u8; 3]) {
    for i in 0..w {
        for (yy, l, m, r) in [(y, "╭", "─", "╮"), (y + h - 1, "╰", "─", "╯")] {
            put(g, x + i, yy, if i == 0 { l } else if i == w - 1 { r } else { m }, col(x + i, yy), None);
        }
    }
    for j in 1..h - 1 {
        put(g, x, y + j, "│", col(x, y + j), None);
        put(g, x + w - 1, y + j, "│", col(x + w - 1, y + j), None);
    }
}

fn blend(a: [u8; 3], b: [u8; 3], k: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k.clamp(0.0, 1.0)) as u8)
}
fn hue8(p: f32) -> [u8; 3] {
    hue(p).map(|v| (v * 255.0) as u8)
}

struct App {
    px: bool,
    motion: bool,
    live: bool,
    cols: i32,
    rows: i32,
    th: Theme,
    panes: Vec<Pane>,
    tabs: Vec<Tab>,
    cur: usize,
    focus: Vec<usize>, // per tab: index into its panes
    zoom: bool,
    side: bool,
    popup: bool,
    over: bool,
    ring: [Tw; 4],
    pill: [Tw; 2],
    glow: Tw, // extra light after a change, fading to rest
    dim: Tw,
    drift: f32,
    bursts: Vec<(f32, u32, [f32; 4])>,
    layers: Vec<Layer>,
    carried: Vec<usize>, // panes a layer shows, so their cells stay blank until it lands
    until: f32, // when the layers land
    t_layers: f32,
    g: Gfx,
    text: Text,
    next_id: u32,
    dead: Vec<u32>,
    chunks: HashMap<(usize, i32, i32), u32>,
    out: Vec<u8>,
    snap_ms: Vec<f32>,
}

/// Line `i` of a pane's endless, invented output.
fn line(kind: usize, i: i32, th: &Theme) -> Vec<(String, [u8; 3])> {
    let s = |t: &str, c: [u8; 3]| (t.to_string(), c);
    let (v, gr, rd) = ([150, 150, 255], [90, 200, 90], [220, 90, 90]);
    let k = i.rem_euclid(12) as usize;
    match kind % 3 {
        0 => match k {
            0 => vec![s("● ", v), s("Read daemon/layout.rs", th.fg)],
            1 => vec![s("  ⎿  142 lines", th.dim)],
            2 => vec![s("● ", v), s("Update daemon/layout.rs", th.fg)],
            3 => vec![s("  + fn split(&mut self, p: PaneId, dir: Dir) -> Result<()> {", gr)],
            4 => vec![s("  - fn split(&mut self, p: i32) {", rd)],
            5 => vec![s("  +     self.tree.insert(p, dir, 0.5)", gr)],
            6 => vec![s(&format!("  Running cargo test, batch {}", i.div_euclid(12)), th.fg)],
            7 => vec![s("  ok ", gr), s(&format!("  layout   0.{:02}s", i.rem_euclid(90)), th.fg)],
            8 => vec![s("● ", v), s("The split keeps the focused pane's size.", th.fg)],
            9 => vec![s("  Next: the close path, then the tests.", th.dim)],
            _ => vec![],
        },
        1 => match k {
            0 => vec![s("$ ", [255, 150, 90]), s("ph ls", th.fg)],
            1 => vec![s("api-refactor    claude   ", th.fg), s("working", BLUE), s("   12m", th.dim)],
            2 => vec![s("docs-sweep      codex    ", th.fg), s("blocked", [251, 190, 60]), s("    3m", th.dim)],
            3 => vec![s("fix-flaky-ci    claude   ", th.fg), s("done", gr), s("      41m", th.dim)],
            4 => vec![s("$ ", [255, 150, 90]), s("git log --oneline", th.fg)],
            5..=9 => vec![s(&format!("{:07x} ", (i as u32).wrapping_mul(2654435761) >> 4), [200, 180, 90]), s("fix: keep the ratio when a pane closes", th.fg)],
            _ => vec![],
        },
        _ => match k {
            0 => vec![s("codex ", v), s("wants to run:", th.fg)],
            1 => vec![s("  rm -rf build/ && make release", th.fg)],
            2 => vec![s("  approve? [y/n]", [251, 190, 60])],
            4..=8 => vec![s(&format!("{:>3} ", i.rem_euclid(400)), th.dim), s("let area = rect.inner(1);", th.fg)],
            _ => vec![],
        },
    }
}

impl App {
    /// A new window or font size: every placement is stale, and the sheets too if the cell
    /// changed. `CSI 2 J` is never sent here, it would also throw away the pictures.
    fn resize(&mut self, t: f32, ws: &libc::winsize, light: bool, font_px: f64) {
        let (cols, rows) = (ws.ws_col as i32, ws.ws_row as i32);
        let (cw, ch) = (ws.ws_xpixel as i32 / cols, ws.ws_ypixel as i32 / rows);
        self.land();
        self.out.extend_from_slice(b"\x1b_Ga=d,d=a,q=2\x1b\\");
        if self.px && (cw, ch) != (self.g.cw, self.g.ch) {
            self.out.extend_from_slice(b"\x1b_Ga=d,d=A,q=2\x1b\\");
            self.out.append(&mut sheets(ch, light));
            let k = ch as f64 / self.text.ch as f64;
            self.text = Text::new(&self.text.name.clone(), font_px * k, cw as usize, ch as usize);
        }
        self.dead.extend(self.chunks.drain().map(|c| c.1));
        (self.cols, self.rows) = (cols, rows);
        self.g = Gfx::new(cw, ch, cols, rows);
        self.over = false;
        self.ring = self.line_px(self.focus_rect()).map(Tw::at);
        let s = self.spans()[self.cur];
        self.pill = [s.0, s.1].map(|c| Tw::at((c * cw) as f32));
        let _ = t;
    }

    fn blank(&self, w: i32, h: i32) -> Grid {
        vec![vec![Cell { ch: ' ', fg: self.th.fg, bg: None }; w.max(0) as usize]; h.max(0) as usize]
    }

    /// Rows `from..from + h` of a pane's output; row -1 is the last one printed.
    fn content(&self, p: usize, w: i32, h: i32, from: i32) -> Grid {
        let mut g = self.blank(w, h);
        for y in 0..h {
            if from + y >= 0 {
                continue;
            }
            let mut x = 0;
            for (s, c) in line(self.panes[p].kind, from + y + 8 + 1200, &self.th) {
                x = put(&mut g, x, y, &s, c, None);
            }
        }
        g
    }

    fn area(&self) -> Rc {
        let x = if self.side { SIDE_W } else { 0 };
        (x, 1, self.cols - x, self.rows - 2)
    }

    /// The box of every pane of a tab, in cells.
    fn rects(&self, tab: usize) -> Vec<(usize, Rc)> {
        let (x, y, w, h) = self.area();
        let ps = &self.tabs[tab].panes;
        if self.zoom && tab == self.cur {
            return vec![(ps[self.focus[tab]], (x, y, w, h))];
        }
        let n = ps.len() as i32;
        let r: Vec<Rc> = match n {
            1 => vec![(x, y, w, h)],
            2 => vec![(x, y, w / 2, h), (x + w / 2, y, w - w / 2, h)],
            3 => vec![(x, y, w / 2, h), (x + w / 2, y, w - w / 2, h / 2), (x + w / 2, y + h / 2, w - w / 2, h - h / 2)],
            _ => {
                let c = (n as f32).sqrt().ceil() as i32;
                let rw = (n + c - 1) / c;
                (0..n)
                    .map(|i| {
                        let (cx, cy) = (i % c, i / c);
                        let (x0, x1) = (w * cx / c, w * (cx + 1) / c);
                        let (y0, y1) = (h * cy / rw, h * (cy + 1) / rw);
                        (x + x0, y + y0, x1 - x0, y1 - y0)
                    })
                    .collect()
            }
        };
        ps.iter().copied().zip(r).collect()
    }

    fn focused(&self) -> usize {
        self.tabs[self.cur].panes[self.focus[self.cur]]
    }
    fn cell_px(&self, (x, y, w, h): Rc) -> [f32; 4] {
        let (cw, ch) = (self.g.cw as f32, self.g.ch as f32);
        [x as f32 * cw, y as f32 * ch, w as f32 * cw, h as f32 * ch]
    }
    /// The line through the middle of a box's border cells.
    fn line_px(&self, r: Rc) -> [f32; 4] {
        let [x, y, w, h] = self.cell_px(r);
        let (hx, hy) = (self.g.cw as f32 / 2.0, self.g.ch as f32 / 2.0);
        [x + hx, y + hy, x + w - hx, y + h - hy]
    }
    fn focus_rect(&self) -> Rc {
        let f = self.focused();
        self.rects(self.cur).into_iter().find(|r| r.0 == f).unwrap().1
    }

    /// One pane's box as cells: border, label, content.
    fn pane_grid(&self, p: usize, (_, _, w, h): Rc, border: bool) -> Grid {
        let mut g = self.blank(w, h);
        let up = if self.panes[p].scroll.on(1e9) { 0.0 } else { self.panes[p].scroll.b };
        let c = self.content(p, w - 2, h - 2, -(h - 2) - (up / self.g.ch as f32).round() as i32);
        for (y, r) in c.into_iter().enumerate() {
            g[y + 1][1..w as usize - 1].copy_from_slice(&r);
        }
        if border {
            boxed(&mut g, (0, 0, w, h), |_, _| self.th.line);
        }
        g
    }

    fn label(&self, g: &mut Grid, p: usize, (x, y, w, _): Rc, focused: bool) -> (i32, i32) {
        let pn = &self.panes[p];
        let c = state_color(pn.state);
        let fg = if focused { self.th.bright } else { self.th.dim };
        let end = x + w - 2;
        let mut e = put(g, x + 2, y, " ", fg, None);
        let spin = self.px && pn.state == "working";
        for (s, c) in [(format!("{} ", face(pn.state)), c), ((if spin { "  ".into() } else { format!("{} ", mark(pn.state)) }), c), (format!("{} · {} ", pn.prog, pn.name), fg)] {
            let room = (end - e).max(0) as usize;
            e = put(g, e, y, &s.chars().take(room).collect::<String>(), c, None);
        }
        (x + 2, e)
    }

    /// Columns of each tab.
    fn spans(&self) -> Vec<(i32, i32)> {
        let mut x = 1;
        self.tabs
            .iter()
            .map(|t| {
                let w = t.name.chars().count() as i32 + 7;
                x += w + 1;
                (x - w - 1, x - 1)
            })
            .collect()
    }
    fn tab_state(&self, i: usize) -> &'static str {
        let has = |s: &str| self.tabs[i].panes.iter().any(|p| self.panes[*p].state == s);
        ["blocked", "error", "done", "working"].into_iter().find(|s| has(*s)).unwrap_or("idle")
    }

    fn side_grid(&self) -> Grid {
        let mut g = self.blank(SIDE_W, self.rows - 2);
        for r in g.iter_mut() {
            for c in r.iter_mut() {
                c.bg = Some(self.th.panel);
            }
        }
        put(&mut g, 2, 1, "SPACES", self.th.dim, None);
        let mut y = 3;
        for (i, t) in self.tabs.iter().enumerate() {
            put(&mut g, 2, y, t.name, if i == self.cur { self.th.bright } else { self.th.fg }, None);
            for p in t.panes.iter().take(4) {
                y += 1;
                let pn = &self.panes[*p];
                let x = put(&mut g, 3, y, &format!("{} ", mark(pn.state)), state_color(pn.state), None);
                put(&mut g, x, y, &pn.name.chars().take(18).collect::<String>(), self.th.dim, None);
            }
            y += 2;
        }
        g
    }

    fn popup_rect(&self) -> Rc {
        let (w, h) = (56, 13);
        ((self.cols - w) / 2, (self.rows - h) / 2 - 1, w, h)
    }
    fn popup_grid(&self, border: bool) -> Grid {
        let (_, _, w, h) = self.popup_rect();
        let mut g = self.blank(w, h);
        for r in g.iter_mut() {
            for c in r.iter_mut() {
                c.bg = Some(self.th.panel);
            }
        }
        if border {
            boxed(&mut g, (0, 0, w, h), |_, _| [197, 141, 251]);
        }
        put(&mut g, 3, 1, "❯ ", [197, 141, 251], None);
        put(&mut g, 5, 1, "docs", self.th.bright, None);
        for (i, p) in self.panes.iter().take(6).enumerate() {
            let y = 3 + i as i32;
            let on = i == 0;
            if on {
                put(&mut g, 2, y, &" ".repeat(w as usize - 4), self.th.fg, Some(blend(self.th.panel, [197, 141, 251], 0.25)));
            }
            let x = put(&mut g, 3, y, &format!("{} ", mark(p.state)), state_color(p.state), None);
            put(&mut g, x, y, p.name, if on { self.th.bright } else { self.th.fg }, None);
            put(&mut g, 28, y, &format!("{:<8} {}", p.prog, p.state), self.th.dim, None);
        }
        put(&mut g, 3, h - 2, "enter open   esc close", self.th.dim, None);
        g
    }

    /// The cells of a frame. Panes in `skip` are being carried by a layer.
    fn compose(&self, t: f32, skip: &[usize], moving: bool) -> Grid {
        let mut g = self.blank(self.cols, self.rows);
        let foc = self.focused();
        let (p0, p1) = (self.pill[0].v(t) / self.g.cw as f32, self.pill[1].v(t) / self.g.cw as f32);
        let phase = |x: i32, y: i32| (x * self.g.cw + y * self.g.ch) as f32 / PERIOD as f32 + self.drift;
        if !self.px {
            // the active tab: a raised block whose ends land between cells
            for x in p0.floor() as i32..p1.ceil() as i32 {
                let c = blend(self.th.bg, hue8(phase(x, 0)), 0.32 + 0.2 * self.glow.v(t));
                let (l, r) = ((p0 - x as f32).clamp(0.0, 1.0), (p1 - x as f32).clamp(0.0, 1.0));
                let eighth = |k: f32| [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'][(k * 8.0).round() as usize];
                let cell = if self.pill[0].on(t) && l > 0.0 {
                    Cell { ch: eighth(l), fg: self.th.bg, bg: Some(c) }
                } else if self.pill[1].on(t) && r < 1.0 {
                    Cell { ch: eighth(r), fg: c, bg: None }
                } else {
                    Cell { ch: ' ', fg: c, bg: Some(c) }
                };
                if let Some(q) = g[0].get_mut(x.max(0) as usize) {
                    *q = cell;
                }
            }
            if !self.pill[0].on(t) && !self.pill[1].on(t) {
                put(&mut g, p0 as i32 - 1, 0, "\u{e0b6}", blend(self.th.bg, hue8(phase(p0 as i32, 0)), 0.32), None);
                put(&mut g, p1 as i32, 0, "\u{e0b4}", blend(self.th.bg, hue8(phase(p1 as i32, 0)), 0.32), None);
            }
        }
        for (i, (x0, _)) in self.spans().into_iter().enumerate() {
            let st = self.tab_state(i);
            let on = i == self.cur;
            let x = put(&mut g, x0 + 1, 0, &format!("{} ", i + 1), if on { self.th.bright } else { self.th.dim }, None);
            let hot = matches!(st, "blocked" | "error" | "done");
            let x = put(&mut g, x, 0, self.tabs[i].name, if on { self.th.bright } else if hot { state_color(st) } else { self.th.dim }, None);
            let mut c = state_color(st);
            if !self.px && st == "blocked" && self.motion {
                c = blend(c, self.th.bg, 0.5 - 0.5 * (t * 4.0).cos()); // a breathing mark, repainted by us
            }
            put(&mut g, x + 1, 0, &mark(st).to_string(), c, None);
        }
        let (rx, ry, rw, rh) = self.area();
        if self.side && !moving {
            for (y, r) in self.side_grid().into_iter().enumerate() {
                g[y + 1][..SIDE_W as usize].copy_from_slice(&r);
            }
        }
        if !self.over {
            for (p, r) in self.rects(self.cur) {
                if skip.contains(&p) {
                    continue;
                }
                let scrolling = self.px && self.panes[p].scroll.on(t);
                for (y, row) in self.pane_grid(p, r, p != foc || !self.px).into_iter().enumerate() {
                    if scrolling && y > 0 && y < r.3 as usize - 1 {
                        continue;
                    }
                    g[r.1 as usize + y][r.0 as usize..(r.0 + r.2) as usize].copy_from_slice(&row);
                }
                self.label(&mut g, p, r, p == foc);
            }
        } else {
            let _ = (rx, ry, rw, rh);
            for (i, r) in self.thumbs().into_iter().enumerate() {
                let y = ((r[1] + r[3]) / self.g.ch as f32) as i32 + 1;
                put(&mut g, (r[0] / self.g.cw as f32) as i32 + 1, y, &format!("{} {}", i + 1, self.tabs[i].name), if i == self.cur { self.th.bright } else { self.th.dim }, None);
            }
        }
        let y = self.rows - 1;
        let mut x = 1;
        let hints = [("h/l", "focus"), ("s", "split"), ("x", "close"), ("z", "zoom"), ("m", "swap"), ("b", "sidebar"), ("p", "finder"), ("o", "overview"), ("j/k", "scroll"), ("a", "agent"), ("q", "quit")];
        for (k, d) in hints.iter().skip(if self.over { hints.len() } else { 0 }) {
            x = put(&mut g, x, y, k, self.th.bright, None);
            x = put(&mut g, x + 1, y, d, self.th.dim, None) + 2;
        }
        g
    }

    fn thumbs(&self) -> Vec<[f32; 4]> {
        let (w, h) = (self.g.w as f32, self.g.h as f32);
        let k = 0.44;
        let gap = (w - 2.0 * w * k) / 3.0;
        let vg = (h - 2.0 * h * k * 0.94) / 3.0;
        (0..self.tabs.len().min(4)).map(|i| [gap + (i % 2) as f32 * (w * k + gap), vg + (i / 2) as f32 * (h * k * 0.94 + vg), w * k, (h - 2.0 * self.g.ch as f32) * k]).collect()
    }

    fn layer(&mut self, grid: Grid, from: [f32; 4], to: [f32; 4], d: f32, z: i32, scale: bool, ring: Option<u32>) {
        let id = self.next_id;
        self.next_id = if id > 9000 { 1000 } else { id + 1 };
        if self.px {
            let t = Instant::now();
            let im = self.text.draw(&grid, self.th.bg);
            upload(&mut self.out, id, &im);
            self.snap_ms.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        self.layers.push(Layer { id, grid, from, to, d, scale, z, ring, label: (0, 0, 0) });
    }

    /// The whole tab as one picture.
    fn tab_grid(&self, tab: usize) -> Grid {
        let (ax, ay, aw, ah) = self.area();
        let mut g = self.blank(aw, ah);
        let foc = self.tabs[tab].panes[self.focus[tab]];
        for (p, r) in self.rects(tab) {
            for (y, row) in self.pane_grid(p, r, true).into_iter().enumerate() {
                let x = (r.0 - ax) as usize;
                g[(r.1 - ay) as usize + y][x..x + r.2 as usize].copy_from_slice(&row);
            }
            self.label(&mut g, p, (r.0 - ax, r.1 - ay, r.2, r.3), p == foc);
        }
        g
    }

    fn land(&mut self) {
        self.dead.extend(self.layers.drain(..).map(|l| l.id));
        self.until = 0.0;
        self.carried.clear();
    }

    fn act(&mut self, t: f32, a: Act) {
        if self.over && !matches!(a, Act::Over | Act::Tab(_) | Act::Focus(_)) {
            return;
        }
        let old = self.rects(self.cur);
        let old_cur = self.cur;
        let old_side = self.side;
        let mut d = 0.24;
        let was = self.focused();
        match a {
            Act::Focus(n) if self.over => {
                self.cur = (self.cur as i32 + n).rem_euclid(self.tabs.len().min(4) as i32) as usize;
            }
            Act::Focus(n) => {
                let k = self.tabs[self.cur].panes.len() as i32;
                self.focus[self.cur] = (self.focus[self.cur] as i32 + n).rem_euclid(k) as usize;
                if self.zoom {
                    self.zoom = false;
                }
            }
            Act::Tab(i) => {
                if i >= self.tabs.len() || i == self.cur {
                    return;
                }
                let from = self.tab_grid(self.cur);
                self.land();
                self.zoom = false;
                self.cur = i;
                if !self.over {
                    let to = self.tab_grid(i);
                    let r = self.cell_px(self.area());
                    let s = if i > old_cur { r[2] } else { -r[2] };
                    self.layer(from, r, [r[0] - s, r[1], r[2], r[3]], 0.26, 15, false, None);
                    self.carried = self.tabs[i].panes.clone();
                    self.layer(to, [r[0] + s, r[1], r[2], r[3]], r, 0.26, 16, false, None);
                    let (area, f) = (self.area(), self.focus_rect());
                    let mut row = self.blank(area.2, 1);
                    let (a, b) = self.label(&mut row, self.focused(), (f.0 - area.0, 0, f.2, 1), true);
                    self.layers.last_mut().unwrap().label = (a, b, f.1 - area.1);
                    self.until = t + 0.26;
                    // the line rides in with its tab
                    let l = self.line_px(self.focus_rect());
                    self.ring = [l[0] + s, l[1], l[2] + s, l[3]].map(Tw::at);
                    d = 0.26;
                }
            }
            Act::Split => {
                if self.tabs[self.cur].panes.len() >= 12 {
                    return;
                }
                self.zoom = false;
                let k = self.panes.len();
                self.panes.push(Pane { prog: "claude", name: "new-agent", state: "working", kind: k, scroll: Tw::at(0.0), since: t });
                let f = self.focus[self.cur] + 1;
                self.tabs[self.cur].panes.insert(f, k);
                self.focus[self.cur] = f;
            }
            Act::Close => {
                if self.tabs[self.cur].panes.len() < 2 {
                    return;
                }
                self.zoom = false;
                let f = self.focus[self.cur];
                self.tabs[self.cur].panes.remove(f);
                self.focus[self.cur] = f.saturating_sub(1);
            }
            Act::Zoom => self.zoom = !self.zoom,
            Act::Swap => {
                let n = self.tabs[self.cur].panes.len();
                let f = self.focus[self.cur];
                self.tabs[self.cur].panes.swap(f, (f + 1) % n);
                self.focus[self.cur] = (f + 1) % n;
                d = 0.34;
            }
            Act::Side => self.side = !self.side,
            Act::Popup => {
                self.land();
                self.popup = !self.popup;
                let r = self.cell_px(self.popup_rect());
                let k = 0.90;
                let small = [r[0] + r[2] * (1.0 - k) / 2.0, r[1] + r[3] * (1.0 - k) / 2.0 + 14.0, r[2] * k, r[3] * k];
                let g = self.popup_grid(!self.px);
                let (f, to, d) = if self.popup { (small, r, 0.18) } else { (r, small, 0.09) };
                self.dim.to(t, if self.popup { 10.0 } else { 0.0 }, d);
                if self.motion {
                    self.layer(g, f, to, d, 50, true, Some(LILAC));
                    (self.t_layers, self.until) = (t, t + d);
                }
                return;
            }
            Act::Over => {
                self.zoom = false;
                self.land();
                self.over = !self.over;
                let full = self.cell_px(self.area());
                let th = self.thumbs();
                for i in 0..self.tabs.len().min(4) {
                    let g = self.tab_grid(i);
                    let c = th[i];
                    let away = [c[0] + c[2] * 0.09, c[1] + c[3] * 0.09, c[2] * 0.82, c[3] * 0.82];
                    let far = if i == self.cur { full } else { away };
                    let (a, b) = if self.over { (far, th[i]) } else { (th[i], far) };
                    self.layer(g, a, b, 0.32, if i == self.cur { 20 } else { 15 }, true, Some(GREY));
                }
                if self.over {
                    let r = self.line_px(self.area());
                    self.ring = r.map(Tw::at);
                }
                self.t_layers = t;
                if !self.over {
                    self.carried = self.tabs[self.cur].panes.clone();
                }
                self.until = if self.over { f32::INFINITY } else { t + 0.32 };
            }
            Act::State(p, s) => {
                self.panes[p].state = s;
                self.panes[p].since = t;
                let set = match s {
                    "blocked" => AMBER,
                    "done" => GREEN,
                    "error" => RED,
                    _ => return,
                };
                if let Some(r) = old.iter().find(|r| r.0 == p) {
                    let r = self.line_px(r.1);
                    self.bursts.push((t, set, r));
                    if s == "blocked" {
                        self.bursts.push((t + 0.28, set, r));
                    }
                } else if let Some(i) = self.tabs.iter().position(|b| b.panes.contains(&p)) {
                    let (a, b) = self.spans()[i];
                    let c = self.g.cw as f32;
                    self.bursts.push((t, set, [a as f32 * c, 3.0, b as f32 * c, self.g.ch as f32 - 3.0]));
                }
                return;
            }
            Act::Scroll(rows) => {
                let f = self.focused();
                let s = &mut self.panes[f].scroll;
                let to = (s.b + rows * self.g.ch as f32).max(0.0);
                s.to(t, to, if self.motion { 0.22 } else { 0.0 });
                return;
            }
            Act::Live => {
                self.live = !self.live;
                return;
            }
            Act::Quit => return,
        }
        let new = if self.over { vec![] } else { self.rects(self.cur) };
        let same_tab = old_cur == self.cur;
        let mut carried = false;
        if same_tab && !self.over && !matches!(a, Act::Over | Act::Tab(_)) && self.motion {
            let moved: Vec<_> = new.iter().filter(|n| old.iter().find(|o| o.0 == n.0) != Some(n)).copied().collect();
            let gone: Vec<_> = old.iter().filter(|o| !new.iter().any(|n| n.0 == o.0)).copied().collect();
            if !moved.is_empty() || !gone.is_empty() {
                self.land();
                carried = true;
                self.carried = moved.iter().map(|m| m.0).collect();
                self.t_layers = t;
                self.until = t + d;
                let grey = Some(GREY);
                for (p, r) in gone {
                    // a closed pane shrinks into its far edge; one hidden by zoom stays put underneath
                    let g = self.pane_grid(p, r, !self.px);
                    let f = self.cell_px(r);
                    let to = if matches!(a, Act::Close) { [f[0] + f[2] * 0.5, f[1] + f[3] * 0.5, 0.0, 0.0] } else { f };
                    self.layer(g, f, to, d, 12, matches!(a, Act::Close), grey);
                }
                for (p, r) in moved {
                    let to = self.cell_px(r);
                    let was_at = old.iter().find(|o| o.0 == p);
                    let from = match was_at {
                        Some(o) => self.cell_px(o.1),
                        None if matches!(a, Act::Split) => {
                            // the line is born with the new pane, at the edge it grows from
                            let l = self.line_px(r);
                            self.ring = [l[2], l[1], l[2], l[3]].map(Tw::at);
                            [to[0] + to[2], to[1], 0.0, to[3]]
                        }
                        None => to,
                    };
                    let mut g = self.pane_grid(p, r, !self.px);
                    let label = self.label(&mut g, p, (0, 0, r.2, r.3), p == self.focused());
                    // blank up to the larger of the two sizes: a shrinking pane still covers what is behind it
                    if let (true, Some(o)) = (self.px, was_at) {
                        let none = Cell { ch: ' ', fg: self.th.fg, bg: None };
                        g.iter_mut().for_each(|row| row.resize(r.2.max(o.1 .2) as usize, none));
                        let w = g[0].len();
                        g.resize(r.3.max(o.1 .3) as usize, vec![none; w]);
                    }
                    let z = if p == self.focused() { 20 } else if was_at.is_none() && !matches!(a, Act::Split) { 13 } else { 16 };
                    self.layer(g, from, to, d, z, false, grey);
                    self.layers.last_mut().unwrap().label = (label.0, label.1, 0);
                }
                if self.side != old_side {
                    let w = SIDE_W as f32 * self.g.cw as f32;
                    let (y, h) = (self.g.ch as f32, (self.rows - 2) as f32 * self.g.ch as f32);
                    let (f, to) = if self.side { (-w, 0.0) } else { (0.0, -w) };
                    let g = self.side_grid();
                    self.layer(g, [f, y, w, h], [to, y, w, h], d, 22, false, None);
                }
            }
        }
        if matches!(a, Act::Tab(_)) && !self.over {
            self.t_layers = t;
        }
        if !self.motion {
            self.land();
        }
        // The line: the side that leads goes fast, the side that trails follows, as the cursor smear.
        let to = if self.over { let r = self.thumbs()[self.cur]; [r[0], r[1], r[0] + r[2], r[1] + r[3]] } else { self.line_px(self.focus_rect()) };
        for i in 0..4 {
            let here = self.ring[i].v(t);
            let ahead = (to[i] > here) == (i >= 2);
            let k = if !self.motion { 0.0 } else if carried || matches!(a, Act::Over) || !same_tab && !self.over { d } else if ahead { 0.13 } else { 0.30 };
            self.ring[i].to(t, to[i], k);
        }
        let (a0, a1) = self.spans()[self.cur];
        for (i, to) in [a0 as f32 * self.g.cw as f32, a1 as f32 * self.g.cw as f32].into_iter().enumerate() {
            let ahead = (to > self.pill[i].v(t)) == (i == 1);
            self.pill[i].to(t, to, if !self.motion { 0.0 } else if ahead { 0.12 } else { 0.28 });
        }
        if was != self.focused() || carried || !same_tab {
            self.glow = if self.motion { Tw { a: 1.0, b: 0.0, t0: t + 0.1, d: 1.1 } } else { Tw::at(0.0) };
        }
    }

    /// Everything that is a picture, for time t.
    fn pictures(&mut self, t: f32) {
        let drift = (self.drift * PERIOD as f32) as i32;
        let (cw, ch) = (self.g.cw, self.g.ch);
        let in_flight = !self.layers.is_empty();
        // panes in flight, not just a popup over them
        let moving = in_flight && (self.over || !self.carried.is_empty());
        let top = if moving { 25 } else { UNDER };
        let glow = 0.42 + 0.58 * self.glow.v(t);
        // tab bar
        let spans = self.spans();
        for (i, &(a, b)) in spans.iter().enumerate() {
            let (x0, x1) = ((a * cw) as f32, (b * cw) as f32);
            let st = self.tab_state(i);
            if i != self.cur {
                let style = match st { "blocked" => PILL_AMBER, "done" => PILL_GREEN, "error" => PILL_RED, _ => PILL_IDLE };
                pill(&mut self.g, style, i as u32, x0, x1, 0, 0, -20);
            }
            if st == "blocked" {
                // the terminal breathes this one by itself
                self.g.stretch(PULSE, i as u32, (120, 48), (a - 1, 0, b - a + 2, 2), -21);
            }
        }
        let (p0, p1) = (self.pill[0].v(t), self.pill[1].v(t));
        pill(&mut self.g, PILL_ACTIVE, 90, p0, p1, 0, drift, -19);
        ring(&mut self.g, HUE, 1, [p0 + 1.0, 3.0, p1 - 1.0, ch as f32 - 4.0], glow * 0.8, drift, -18);
        // panes
        let r = [0, 1, 2, 3].map(|i| self.ring[i].v(t));
        ring(&mut self.g, HUE, 0, r, glow, drift, top + 1);
        let rects = if self.over { vec![] } else { self.rects(self.cur) };
        let foc = self.focused();
        for (n, (p, rc)) in rects.iter().enumerate() {
            if moving {
                break;
            }
            let k = n as u32 + 10;
            if *p == foc && !self.ring.iter().any(|w| w.on(t)) {
                let mut g = self.blank(self.cols, 1);
                let (a, b) = self.label(&mut g, *p, (rc.0, 0, rc.2, 1), true);
                pill(&mut self.g, PILL_CHIP, k, (a * cw) as f32, (b * cw) as f32, rc.1, 0, -5);
            }
            let l = self.line_px(*rc);
            match self.panes[*p].state {
                "blocked" => ring(&mut self.g, AMBER, k, l, if *p == foc { 0.0 } else { 0.35 }, 0, UNDER - 1),
                "working" => {
                    self.g.crop(SPIN, k, ((rc.0 + 9) * cw - 8, rc.1 * ch), (0, 0, ch, ch), -4);
                    if self.live {
                        let (w, h) = (l[2] - l[0], l[3] - l[1]);
                        let mut s = ((t - self.panes[*p].since) * 620.0) % (2.0 * (w + h));
                        let (x, y) = if s < w { (l[0] + s, l[1]) } else if { s -= w; s < h } { (l[2], l[1] + s) } else if { s -= h; s < w } { (l[2] - s, l[3]) } else { (l[0], l[3] - (s - w)) };
                        self.g.crop(COMET, k, (x as i32 - COMET_R, y as i32 - COMET_R), (0, 0, 2 * COMET_R, 2 * COMET_R), UNDER + 2);
                    }
                }
                _ => {}
            }
        }
        // a change of state: a line that leaves the border and fades
        for (n, (t0, set, r)) in self.bursts.clone().into_iter().enumerate() {
            let k = (t - t0) / 0.7;
            if (0.0..1.0).contains(&k) {
                let o = 26.0 * (1.0 - (1.0 - k).powi(3));
                ring(&mut self.g, set, 40 + n as u32, [r[0] - o, r[1] - o, r[2] + o, r[3] + o], (1.0 - k).powf(1.5), 0, 28);
            }
        }
        // layers
        let el = t - self.t_layers;
        for (n, l) in self.layers.iter().enumerate() {
            let at = |i: usize| Tw { a: l.from[i], b: l.to[i], t0: 0.0, d: l.d }.v(el);
            let r = [at(0), at(1), at(2), at(3)];
            let (iw, ih) = (l.grid[0].len() as i32 * cw, l.grid.len() as i32 * ch);
            if l.scale {
                self.g.scaled(l.id, 0, (iw, ih), (r[0], r[1], r[2], r[3]), l.z);
            } else {
                self.g.crop(l.id, 0, (r[0].round() as i32, r[1].round() as i32), (0, 0, iw.min(r[2].round() as i32), ih.min(r[3].round() as i32)), l.z);
            }
            let (a, b) = (l.label.0 * cw, (l.label.1 * cw).min(r[2] as i32 - cw));
            if b > a {
                self.g.crop(l.id, 1, (r[0].round() as i32 + a, r[1].round() as i32 + l.label.2 * ch), (a, l.label.2 * ch, b - a, ch), if matches!(l.z, 16 | 20) { 27 } else { l.z + 2 });
            }
            if let Some(set) = l.ring {
                let (hx, hy) = if l.scale { (0.0, 0.0) } else { (cw as f32 / 2.0, ch as f32 / 2.0) };
                let lvl = if set == GREY { 0.0 } else { 0.7 };
                ring(&mut self.g, set, 60 + n as u32, [r[0] + hx, r[1] + hy, r[0] + r[2] - hx, r[1] + r[3] - hy], lvl, 0, l.z + 1);
            }
        }
        // the popup's backdrop: over everything while it flies, around it once it is cells again
        let k = self.dim.v(t).round() as u32;
        if k > 0 {
            if in_flight {
                self.g.flat(DIM + k, 0, (0, 0, self.cols, self.rows), 40);
            } else {
                let (x, y, w, h) = self.popup_rect();
                self.g.flat(DIM + k, 0, (0, 0, self.cols, y), 40);
                self.g.flat(DIM + k, 1, (0, y + h, self.cols, self.rows - y - h), 40);
                self.g.flat(DIM + k, 2, (0, y, x, h), 40);
                self.g.flat(DIM + k, 3, (x + w, y, self.cols - x - w, h), 40);
                let [x, y, w, h] = self.cell_px((x, y, w, h));
                ring(&mut self.g, LILAC, 60, [x, y, x + w, y + h], 0.7, 0, 51);
            }
        }
        // a scrolling pane: its history as strips of rows, slid by pixels
        for (p, rc) in rects {
            if in_flight || !self.panes[p].scroll.on(t) {
                continue;
            }
            const ROWS: i32 = 24;
            let (w, h) = (rc.2 - 2, (rc.3 - 2) * ch);
            let top = -h - self.panes[p].scroll.v(t).round() as i32; // pixels, 0 is the end of the output
            let mut c = top.div_euclid(ROWS * ch);
            while c * ROWS * ch < top + h {
                let id = match self.chunks.get(&(p, w, c)) {
                    Some(id) => *id,
                    None => {
                        let t0 = Instant::now();
                        let g = self.content(p, w, ROWS, c * ROWS);
                        let im = self.text.draw(&g, self.th.bg);
                        let id = 10_000 + self.chunks.len() as u32;
                        upload(&mut self.out, id, &im);
                        self.chunks.insert((p, w, c), id);
                        self.snap_ms.push(t0.elapsed().as_secs_f32() * 1000.0);
                        id
                    }
                };
                let y = c * ROWS * ch - top; // where the strip starts inside the pane
                let (sy, y0) = (0.max(-y), 0.max(y));
                let hh = (ROWS * ch - sy).min(h - y0);
                self.g.crop(id, 0, ((rc.0 + 1) * cw, (rc.1 + 1) * ch + y0), (0, sy, w * cw, hh), 14);
                c += 1;
            }
        }
    }

    /// The same frame in cells only: layers land on whole cells, light is colour.
    fn cell_layers(&self, g: &mut Grid, t: f32) {
        let (cw, ch) = (self.g.cw as f32, self.g.ch as f32);
        let phase = |x: i32, y: i32| (x as f32 * cw + y as f32 * ch) / PERIOD as f32 + self.drift;
        let glow = 0.72 + 0.28 * self.glow.v(t);
        let el = t - self.t_layers;
        let k = self.dim.v(t) * 0.045;
        if k > 0.0 {
            for c in g.iter_mut().flatten() {
                c.fg = blend(c.fg, self.th.bg, k);
                c.bg = c.bg.map(|b| blend(b, self.th.bg, k));
            }
        }
        for l in &self.layers {
            let at = |i: usize| Tw { a: l.from[i], b: l.to[i], t0: 0.0, d: l.d }.v(el);
            let (x, y) = ((at(0) / cw).round() as i32, (at(1) / ch).round() as i32);
            let (w, h) = ((at(2) / cw).round() as i32, (at(3) / ch).round() as i32);
            for (j, row) in l.grid.iter().enumerate().take(h.max(0) as usize) {
                for (i, c) in row.iter().enumerate().take(w.max(0) as usize) {
                    if let Some(q) = g.get_mut((y + j as i32) as usize).and_then(|r| r.get_mut((x + i as i32) as usize)) {
                        *q = *c;
                    }
                }
            }
        }
        if self.over || self.popup || self.dim.on(t) {
            return;
        }
        let r = [0, 1, 2, 3].map(|i| (self.ring[i].v(t) / if i % 2 == 0 { cw } else { ch }).floor() as i32);
        let rc = (r[0], r[1], r[2] - r[0] + 1, r[3] - r[1] + 1);
        let bg = self.th.bg;
        if rc.2 > 1 && rc.3 > 1 {
            let (keep, foc) = (g.clone(), self.focused());
            boxed(g, rc, |x, y| blend(bg, hue8(phase(x, y)), glow));
            if !self.ring.iter().any(|w| w.on(t)) {
                self.label(g, foc, rc, true);
            }
            let _ = keep;
        }
        for (t0, set, r) in &self.bursts {
            let k = (t - t0) / 0.7;
            if (0.0..1.0).contains(&k) {
                let col = match *set { AMBER => [251, 183, 41], GREEN => [41, 201, 121], _ => [255, 92, 92] };
                let c = blend(col, self.th.line, k);
                let (x, y) = ((r[0] / cw) as i32, (r[1] / ch) as i32);
                if y > 0 {
                    boxed(g, (x, y, (r[2] / cw) as i32 - x + 1, (r[3] / ch) as i32 - y + 1), |_, _| c);
                }
            }
        }
    }

    fn frame(&mut self, t: f32, prev: &mut Grid, stats: &mut Stats) {
        if self.until > 0.0 && t >= self.until {
            self.land();
        }
        self.bursts.retain(|b| t < b.0 + 0.7);
        let in_flight = !self.layers.is_empty();
        let skip = self.carried.clone();
        let mut g = self.compose(t, &skip, in_flight);
        if self.px {
            self.pictures(t);
        } else {
            self.cell_layers(&mut g, t);
        }
        if self.popup && !in_flight {
            let (x, y, _, _) = self.popup_rect();
            for (j, row) in self.popup_grid(!self.px).into_iter().enumerate() {
                g[y as usize + j][x as usize..x as usize + row.len()].copy_from_slice(&row);
            }
        }
        let up = self.out.len();
        diff(prev, &g, &mut self.out);
        let cells = self.out.len() - up;
        self.g.flush(&mut self.out);
        for id in self.dead.drain(..) {
            free(&mut self.out, id);
        }
        *prev = g;
        if !self.out.is_empty() {
            let mut f = b"\x1b[?2026h".to_vec();
            f.append(&mut self.out);
            f.extend_from_slice(b"\x1b[?2026l");
            stats.upload += up;
            stats.cells += cells;
            stats.moves += f.len() - up - cells;
            stats.sent.push((t, f.len()));
            let t0 = Instant::now();
            write_all(&f);
            stats.write_ms.push(t0.elapsed().as_secs_f32() * 1000.0);
        }
    }

    fn busy(&self, t: f32) -> bool {
        (self.until > 0.0 && self.until.is_finite())
            || (self.over && t < self.t_layers + 0.4)
            || self.ring.iter().chain(&self.pill).chain([&self.glow, &self.dim]).any(|w| w.on(t))
            || !self.bursts.is_empty()
            || self.panes.iter().any(|p| p.scroll.on(t))
            || self.live
            || (!self.px && self.motion && (0..self.tabs.len()).any(|i| self.tab_state(i) == "blocked"))
    }
}

/// Runs of changed cells, never whole rows.
fn diff(prev: &Grid, next: &Grid, out: &mut Vec<u8>) {
    let mut cur: Option<([u8; 3], Option<[u8; 3]>)> = None;
    for (y, row) in next.iter().enumerate() {
        let mut at = usize::MAX;
        for (x, c) in row.iter().enumerate() {
            if prev.get(y).and_then(|r| r.get(x)) == Some(c) {
                continue;
            }
            if at != x {
                let _ = write!(out, "\x1b[{};{}H", y + 1, x + 1);
            }
            if cur != Some((c.fg, c.bg)) {
                let [r, g, b] = c.fg;
                match c.bg {
                    Some([br, bg, bb]) => { let _ = write!(out, "\x1b[38;2;{r};{g};{b};48;2;{br};{bg};{bb}m"); }
                    None => { let _ = write!(out, "\x1b[38;2;{r};{g};{b};49m"); }
                }
                cur = Some((c.fg, c.bg));
            }
            let mut b = [0; 4];
            out.extend_from_slice(c.ch.encode_utf8(&mut b).as_bytes());
            at = x + 1;
        }
    }
}

fn write_all(mut b: &[u8]) {
    while !b.is_empty() {
        let n = unsafe { libc::write(1, b.as_ptr() as *const _, b.len()) };
        if n < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted { continue; }
            return;
        }
        b = &b[n as usize..];
    }
}

#[derive(Default)]
struct Stats {
    upload: usize,
    cells: usize,
    moves: usize,
    sent: Vec<(f32, usize)>,
    write_ms: Vec<f32>,
}

fn script(scene: &str) -> Vec<(f32, Act)> {
    use Act::*;
    let mut v: Vec<(f32, Act)> = match scene {
        "tabs" => vec![(1.0, Tab(1)), (1.9, Tab(2)), (2.8, Tab(3)), (3.7, Tab(0)), (4.6, State(5, "blocked")), (6.6, Tab(1)), (7.6, State(5, "working")), (8.2, Tab(0)), (9.0, State(6, "done")), (10.5, Quit)],
        "focus" => vec![(0.8, Focus(1)), (1.7, Focus(1)), (2.6, Focus(1)), (3.4, Focus(-1)), (4.2, Focus(-1)), (4.7, Focus(1)), (5.0, Focus(1)), (5.3, Focus(1)), (6.8, Quit)],
        "panes" => vec![(0.8, Split), (2.0, Close), (3.2, Split), (4.2, Split), (5.4, Close), (6.2, Close), (7.4, Quit)],
        "move" => vec![(0.8, Swap), (1.9, Swap), (3.0, Zoom), (4.2, Zoom), (5.4, Swap), (6.8, Quit)],
        "agent" => vec![(0.3, Live), (3.0, State(1, "blocked")), (5.4, State(1, "working")), (7.2, State(1, "done")), (9.4, State(2, "error")), (11.5, Quit)],
        "side" => vec![(0.8, Side), (2.2, Side), (3.2, Popup), (4.8, Popup), (5.6, Side), (6.4, Popup), (7.6, Popup), (8.4, Side), (9.6, Quit)],
        "over" => vec![(0.8, Over), (2.0, Focus(1)), (2.6, Focus(1)), (3.2, Focus(1)), (4.0, Over), (5.4, Over), (6.2, Focus(-2)), (7.0, Over), (8.4, Quit)],
        "scroll" => {
            let mut v: Vec<_> = (0..14).map(|i| (0.8 + i as f32 * 0.07, Scroll(3.0))).collect();
            v.extend((0..14).map(|i| (2.8 + i as f32 * 0.07, Scroll(-3.0))));
            v.extend([(5.0, Scroll(20.0)), (6.0, Scroll(-20.0)), (7.0, Quit)]);
            v
        }
        "live" => vec![(0.5, Live), (15.5, Quit)],
        "idle" => vec![(15.0, Quit)],
        // a change every quarter second without rest: the worst case for cost
        "storm" => (0..60).map(|i| (0.5 + i as f32 * 0.25, [Focus(1), Focus(1), Swap, Focus(1)][i % 4])).chain([(15.5, Quit)]).collect(),
        "wait" => vec![(3600.0, Quit)],
        _ => vec![],
    };
    if scene == "all" {
        let mut t = 0.0;
        for s in ["tabs", "focus", "panes", "move", "agent", "side", "over", "scroll"] {
            for (a, b) in script(s) {
                if !matches!(b, Quit) { v.push((t + a, b)); } else { t += a; }
            }
            if s == "agent" { v.push((t, Live)); }
        }
        v.push((t, Quit));
    }
    v
}

fn key(b: &[u8]) -> Option<Act> {
    use Act::*;
    Some(match b.first()? {
        b'l' | b'\t' => Focus(1),
        b'h' => Focus(-1),
        b's' => Split,
        b'x' => Close,
        b'z' => Zoom,
        b'm' => Swap,
        b'b' => Side,
        b'p' | 27 => Popup,
        b'o' | b'\r' => Over,
        b'k' => Scroll(6.0),
        b'j' => Scroll(-6.0),
        b'v' => Live,
        b'q' | 3 => Quit,
        c @ b'1'..=b'9' => Tab((c - b'1') as usize),
        _ => return None,
    })
}

fn cpu() -> f64 {
    let mut u: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
    let s = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
    s(u.ru_utime) + s(u.ru_stime)
}

/// Wait for a key or `secs`. A critical kqueue timer, because select and poll wake up to
/// 2 ms late on macOS and 120 frames a second become 96.
fn wait_for_key(secs: f32) -> bool {
    use std::sync::OnceLock;
    static KQ: OnceLock<i32> = OnceLock::new();
    let kq = *KQ.get_or_init(|| unsafe {
        let kq = libc::kqueue();
        for (id, f) in [(0, libc::EVFILT_READ), (libc::SIGWINCH as usize, libc::EVFILT_SIGNAL)] {
            let e = libc::kevent { ident: id, filter: f, flags: libc::EV_ADD, fflags: 0, data: 0, udata: std::ptr::null_mut() };
            libc::kevent(kq, &e, 1, std::ptr::null_mut(), 0, std::ptr::null());
        }
        kq
    });
    const NOTE_CRITICAL: u32 = 0x20;
    let e = libc::kevent { ident: 1, filter: libc::EVFILT_TIMER, flags: libc::EV_ADD | libc::EV_ONESHOT, fflags: libc::NOTE_NSECONDS | NOTE_CRITICAL, data: (secs as f64 * 1e9) as isize, udata: std::ptr::null_mut() };
    let mut got = e;
    let n = unsafe { libc::kevent(kq, &e, 1, &mut got, 1, std::ptr::null()) };
    n > 0 && got.filter == libc::EVFILT_READ
}

fn size() -> libc::winsize {
    let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
    unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) };
    ws
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map_or("px", |s| s);
    let scene = args.get(2).map_or("play", |s| s).to_string();
    let env = |k: &str| std::env::var(k).ok();
    let light = env("FX_LIGHT").is_some();
    let many: usize = env("FX_PANES").and_then(|s| s.parse().ok()).unwrap_or(0);
    let hz: f32 = env("FX_HZ").and_then(|s| s.parse().ok()).unwrap_or(120.0);
    let font_px: f64 = env("FX_FONT_PX").and_then(|s| s.parse().ok()).unwrap_or(26.0);
    let mut old: libc::termios = unsafe { std::mem::zeroed() };
    unsafe {
        libc::tcgetattr(0, &mut old);
        let mut raw = old;
        libc::cfmakeraw(&mut raw);
        libc::tcsetattr(0, libc::TCSANOW, &raw);
    }
    // without this macOS wakes us 2 ms late and 120 frames a second become 96
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0) };
    let ws = size();
    let (cols, rows) = (ws.ws_col as i32, ws.ws_row as i32);
    let (cw, ch) = ((ws.ws_xpixel / ws.ws_col.max(1)) as i32, (ws.ws_ypixel / ws.ws_row.max(1)) as i32);
    write_all(b"\x1b[?1049h\x1b[?25l\x1b[H\x1b[2J");
    let th = if light {
        Theme { bg: [250, 250, 248], fg: [60, 60, 66], bright: [10, 10, 14], dim: [130, 130, 138], line: [200, 200, 206], panel: [238, 238, 240] }
    } else {
        Theme { bg: [0, 0, 0], fg: [187, 187, 187], bright: [240, 240, 240], dim: [128, 128, 134], line: [70, 70, 76], panel: [18, 18, 26] }
    };
    let p = |prog, name, state, kind| Pane { prog, name, state, kind, scroll: Tw::at(0.0), since: 0.0 };
    let mut panes = vec![
        p("claude", "api-refactor", "working", 0),
        p("codex", "docs-sweep", "working", 2),
        p("zsh", "phactory", "idle", 1),
        p("claude", "fix-flaky-ci", "working", 0),
        p("zsh", "notes", "idle", 1),
        p("codex", "release-notes", "working", 2),
        p("claude", "theme-colours", "working", 0),
        p("zsh", "scratch", "idle", 1),
    ];
    let mut first = vec![0, 1, 2];
    if matches!(scene.as_str(), "panes" | "scroll") {
        first = vec![0];
    }
    if many > 0 {
        first = (0..many).map(|i| { panes.push(p(["claude", "codex", "zsh"][i % 3], "worker", ["working", "idle", "idle"][i % 3], i)); 8 + i }).collect();
    }
    if env("FX_CALM").is_some() {
        panes.iter_mut().for_each(|p| p.state = "idle"); // nothing for the terminal to run by itself
    }
    let tabs = vec![Tab { name: "api", panes: first }, Tab { name: "docs", panes: vec![5, 3] }, Tab { name: "theme", panes: vec![6] }, Tab { name: "notes", panes: vec![4, 7] }];
    let t0 = Instant::now();
    let mut a = App {
        px: mode == "px", motion: mode != "none", live: false, cols, rows, th, panes, focus: vec![0; tabs.len()], tabs, cur: 0, zoom: false, side: false, popup: false, over: false,
        ring: [Tw::at(0.0); 4], pill: [Tw::at(0.0); 2], glow: Tw::at(0.0), dim: Tw::at(0.0), drift: 0.0, bursts: vec![], layers: vec![], carried: vec![], until: 0.0, t_layers: 0.0,
        g: Gfx::new(cw, ch, cols, rows), text: Text::new(&env("FX_FONT").unwrap_or("MesloLGS NF".into()), font_px, cw as usize, ch as usize), next_id: 1000, dead: vec![], chunks: HashMap::new(), out: vec![], snap_ms: vec![],
    };
    let (mut sheet_ms, mut sheet_bytes) = (0.0, 0);
    if a.px {
        let s = sheets(ch, light);
        sheet_ms = t0.elapsed().as_secs_f32() * 1000.0;
        sheet_bytes = s.len();
        write_all(&s);
    }
    let sheet_sent = t0.elapsed().as_secs_f32() * 1000.0;
    let f = a.line_px(a.focus_rect());
    a.ring = f.map(Tw::at);
    let s0 = a.spans()[0];
    a.pill = [s0.0, s0.1].map(|c| Tw::at((c * cw) as f32));
    let mut todo = script(&scene);
    let mut stats = Stats::default();
    let mut prev: Grid = vec![];
    let start = Instant::now();
    let cpu0 = cpu();
    let (mut last, mut frames, mut gaps) = (0.0f32, 0u32, Vec::<f32>::new());
    let mut was_busy = false;
    let step = 1.0 / hz;
    let mut ws = ws;
    'run: loop {
        let t = start.elapsed().as_secs_f32();
        let now = size();
        if (now.ws_col, now.ws_row, now.ws_xpixel, now.ws_ypixel) != (ws.ws_col, ws.ws_row, ws.ws_xpixel, ws.ws_ypixel) && now.ws_col > 0 {
            ws = now;
            a.resize(t, &ws, light, font_px);
            prev = vec![];
        }
        if a.cols < 60 || a.rows < 20 {
            // a demo has no small layout: wait for a bigger window, or for q
            if wait_for_key(0.2) {
                let mut b = [0u8; 64];
                let n = unsafe { libc::read(0, b.as_mut_ptr() as *mut _, 64) };
                if n <= 0 || b[..n as usize].contains(&b'q') {
                    break;
                }
            }
            continue;
        }
        let mut quit = false;
        while todo.first().is_some_and(|x| x.0 <= t) {
            match todo.remove(0).1 {
                Act::Quit => quit = true,
                act => a.act(t, act),
            }
        }
        if quit {
            break 'run;
        }
        let busy = a.busy(t);
        if was_busy && busy {
            gaps.push((t - last) * 1000.0);
        }
        if busy {
            // colour drifts only while something else moves, or always with `live`
            a.drift += (t - last).min(0.05) * 0.10;
        }
        a.frame(t, &mut prev, &mut stats);
        frames += 1;
        last = t;
        let now = start.elapsed().as_secs_f32();
        was_busy = a.busy(now);
        let wait = if was_busy { (t + step - now).max(0.0) } else { todo.first().map_or(3600.0, |x| (x.0 - now).max(0.0)) };
        if wait_for_key(wait) {
            let mut b = [0u8; 64];
            let n = unsafe { libc::read(0, b.as_mut_ptr() as *mut _, 64) };
            if n <= 0 {
                break;
            }
            let t = start.elapsed().as_secs_f32();
            if b[0] == b'a' {
                let f = a.focused();
                let next = match a.panes[f].state { "working" => "blocked", "blocked" => "done", "done" => "error", _ => "working" };
                a.act(t, Act::State(f, next));
            } else {
                match key(&b[..n as usize]) {
                    Some(Act::Quit) => break,
                    Some(k) => a.act(t, k),
                    None => {}
                }
            }
        }
    }
    let secs = start.elapsed().as_secs_f64();
    let used = cpu() - cpu0;
    if let Some(log) = args.get(3) {
        gaps.sort_by(f32::total_cmp);
        let pc = |v: &Vec<f32>, k: f32| v.get(((v.len() as f32 - 1.0) * k) as usize).copied().unwrap_or(0.0);
        a.snap_ms.sort_by(f32::total_cmp);
        stats.write_ms.sort_by(f32::total_cmp);
        let mut peak = 0;
        for i in 0..stats.sent.len() {
            peak = peak.max(stats.sent[i..].iter().take_while(|s| s.0 < stats.sent[i].0 + 1.0).map(|s| s.1).sum::<usize>());
        }
        let line = format!(
            "{{\"mode\":\"{mode}\",\"scene\":\"{scene}\",\"panes\":{},\"secs\":{secs:.1},\"cpu_pct\":{:.2},\"frames\":{frames},\"frame_ms_p50\":{:.2},\"frame_ms_p99\":{:.2},\"frame_ms_max\":{:.2},\"bytes_upload\":{},\"bytes_cells\":{},\"bytes_moves\":{},\"peak_bytes_per_s\":{peak},\"sheet_ms\":{sheet_ms:.0},\"sheet_sent_ms\":{sheet_sent:.0},\"sheet_bytes\":{sheet_bytes},\"snapshots\":{},\"snap_ms_p50\":{:.1},\"snap_ms_max\":{:.1},\"write_ms_p99\":{:.2},\"write_ms_max\":{:.2},\"placements\":{}}}\n",
            a.tabs[0].panes.len(), used / secs * 100.0, pc(&gaps, 0.5), pc(&gaps, 0.99), pc(&gaps, 1.0), stats.upload, stats.cells, stats.moves, a.snap_ms.len(), pc(&a.snap_ms, 0.5), pc(&a.snap_ms, 1.0), pc(&stats.write_ms, 0.99), pc(&stats.write_ms, 1.0), a.g.count()
        );
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(log).and_then(|mut f| f.write_all(line.as_bytes()));
    }
    // a recorder needs the window to outlive the clip
    std::thread::sleep(std::time::Duration::from_secs(env("FX_HOLD").and_then(|s| s.parse().ok()).unwrap_or(0)));
    write_all(b"\x1b_Ga=d,d=A,q=2\x1b\\\x1b[?1049l\x1b[?25h");
    unsafe { libc::tcsetattr(0, libc::TCSANOW, &old) };
}

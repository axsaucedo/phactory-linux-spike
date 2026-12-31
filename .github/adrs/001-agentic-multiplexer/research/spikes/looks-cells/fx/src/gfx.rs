// The kitty graphics protocol as a retained display list: each frame names the
// placements it wants, and only the ones that changed since the last frame are sent.
// Moving a placement is about 60 bytes and never uploads pixels again.
use flate2::{write::ZlibEncoder, Compression};
use std::collections::BTreeMap;
use std::io::Write;

/// Pixels on their way to the terminal: straight alpha, already in the colour space it shows.
pub struct Img {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Img {
    pub fn new(w: usize, h: usize) -> Img {
        Img { w, h, px: vec![0; w * h * 4] }
    }
    pub fn set(&mut self, x: usize, y: usize, c: [f32; 3], a: f32) {
        let i = (y * self.w + x) * 4;
        for k in 0..3 {
            self.px[i + k] = (c[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
        self.px[i + 3] = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn b64(d: &[u8], out: &mut Vec<u8>) {
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            out.push(if k <= c.len() { B64[(n >> (18 - 6 * k)) as usize & 63] } else { b'=' });
        }
    }
}

/// `head` is the control data of the first chunk; `more` what every later chunk repeats.
fn send(out: &mut Vec<u8>, head: &str, more: &str, px: &[u8]) {
    let mut z = ZlibEncoder::new(Vec::new(), Compression::fast());
    z.write_all(px).unwrap();
    let z = z.finish().unwrap();
    let n = z.len().div_ceil(3072).max(1);
    for (k, c) in z.chunks(3072).enumerate() {
        let m = (k + 1 < n) as u8;
        if k == 0 {
            out.extend_from_slice(format!("\x1b_G{head},q=2,o=z,f=32,m={m};").as_bytes());
        } else {
            out.extend_from_slice(format!("\x1b_G{more}q=2,m={m};").as_bytes());
        }
        b64(c, out);
        out.extend_from_slice(b"\x1b\\");
    }
}

pub fn upload(out: &mut Vec<u8>, id: u32, im: &Img) {
    send(out, &format!("a=t,i={id},s={},v={}", im.w, im.h), "", &im.px);
}

/// Hand the terminal every frame once and let it run them: no bytes from us afterwards.
pub fn upload_loop(out: &mut Vec<u8>, id: u32, frames: &[Img], gap_ms: u32) {
    upload(out, id, &frames[0]);
    for f in &frames[1..] {
        send(out, &format!("a=f,i={id},s={},v={},z={gap_ms},X=1", f.w, f.h), "a=f,", &f.px);
    }
    out.extend_from_slice(format!("\x1b_Ga=a,q=2,i={id},r=1,z={gap_ms}\x1b\\\x1b_Ga=a,q=2,i={id},s=3,v=1\x1b\\").as_bytes());
}

pub fn free(out: &mut Vec<u8>, id: u32) {
    out.extend_from_slice(format!("\x1b_Ga=d,d=I,q=2,i={id}\x1b\\").as_bytes());
}

#[derive(Clone, PartialEq, Debug)]
struct Place {
    x: i32,
    y: i32,
    sx: i32,
    sy: i32,
    sw: i32,
    sh: i32,
    c: i32, // 0: shown at its own size
    r: i32,
    z: i32,
}

pub struct Gfx {
    pub cw: i32,
    pub ch: i32,
    pub w: i32,
    pub h: i32,
    want: BTreeMap<(u32, u32), Place>,
    have: BTreeMap<(u32, u32), Place>,
}

impl Gfx {
    pub fn new(cw: i32, ch: i32, cols: i32, rows: i32) -> Gfx {
        Gfx { cw, ch, w: cw * cols, h: ch * rows, want: BTreeMap::new(), have: BTreeMap::new() }
    }

    /// Pixels sx,sy,w,h of an image at x,y, one to one, clipped to the window.
    pub fn crop(&mut self, id: u32, key: u32, (mut x, mut y): (i32, i32), (mut sx, mut sy, mut w, mut h): (i32, i32, i32, i32), z: i32) {
        if x < 0 {
            (sx, w, x) = (sx - x, w + x, 0);
        }
        if y < 0 {
            (sy, h, y) = (sy - y, h + y, 0);
        }
        w = w.min(self.w - x);
        h = h.min(self.h - y);
        if w > 0 && h > 0 {
            self.want.insert((id, key), Place { x, y, sx, sy, sw: w, sh: h, c: 0, r: 0, z });
        }
    }

    /// One pixel stretched over whole cells: a dim.
    pub fn flat(&mut self, id: u32, key: u32, (x, y, w, h): (i32, i32, i32, i32), z: i32) {
        if w > 0 && h > 0 {
            self.want.insert((id, key), Place { x: x * self.cw, y: y * self.ch, sx: 0, sy: 0, sw: 1, sh: 1, c: w, r: h, z });
        }
    }

    /// A whole picture stretched over whole cells.
    pub fn stretch(&mut self, id: u32, key: u32, (iw, ih): (i32, i32), (x, y, w, h): (i32, i32, i32, i32), z: i32) {
        let x0 = x.max(0);
        self.want.insert((id, key), Place { x: x0 * self.cw, y: y * self.ch, sx: 0, sy: 0, sw: iw, sh: ih, c: w - (x0 - x), r: h, z });
    }

    /// An iw x ih picture scaled to any size. The protocol only scales to whole cells, so the
    /// image carries a transparent margin (`PAD`) and the source rectangle takes in as much
    /// of it as fills the last cell.
    pub fn scaled(&mut self, id: u32, key: u32, (iw, ih): (i32, i32), (x, y, w, h): (f32, f32, f32, f32), z: i32) {
        let (px, py) = (x.round().max(0.0) as i32, y.round().max(0.0) as i32);
        if w < 2.0 || h < 2.0 || px >= self.w || py >= self.h {
            return;
        }
        let (ox, oy) = (px % self.cw, py % self.ch);
        let c = (ox as f32 + w).div_euclid(self.cw as f32) as i32 + 1;
        let r = (oy as f32 + h).div_euclid(self.ch as f32) as i32 + 1;
        let sw = ((c * self.cw - ox) as f32 * iw as f32 / w).round() as i32;
        let sh = ((r * self.ch - oy) as f32 * ih as f32 / h).round() as i32;
        self.want.insert((id, key), Place { x: px, y: py, sx: 0, sy: 0, sw: sw.min(iw + PAD), sh: sh.min(ih + PAD), c, r, z });
    }

    /// Bytes from the last frame's placements to this one's. The cursor is left anywhere.
    pub fn flush(&mut self, out: &mut Vec<u8>) {
        // Placement 0 means "a new one each time" in the protocol, so ours start at 1.
        for (k, p) in &self.want {
            if self.have.get(k) == Some(p) {
                continue;
            }
            let (cx, cy) = (p.x / self.cw, p.y / self.ch);
            out.extend_from_slice(format!("\x1b[{};{}H\x1b_Ga=p,q=2,C=1,i={},p={},z={},x={},y={},w={},h={}", cy + 1, cx + 1, k.0, k.1 + 1, p.z, p.sx, p.sy, p.sw, p.sh).as_bytes());
            if p.x % self.cw + p.y % self.ch > 0 {
                out.extend_from_slice(format!(",X={},Y={}", p.x % self.cw, p.y % self.ch).as_bytes());
            }
            if p.c > 0 {
                out.extend_from_slice(format!(",c={},r={}", p.c, p.r).as_bytes());
            }
            out.extend_from_slice(b"\x1b\\");
        }
        for k in self.have.keys().filter(|k| !self.want.contains_key(k)) {
            out.extend_from_slice(format!("\x1b_Ga=d,d=i,q=2,i={},p={}\x1b\\", k.0, k.1 + 1).as_bytes());
        }
        self.have = std::mem::take(&mut self.want);
    }

    pub fn count(&self) -> usize {
        self.have.len()
    }
}

/// The transparent margin right of and below a picture that will be scaled: one cell at half size.
pub const PAD: i32 = 80;

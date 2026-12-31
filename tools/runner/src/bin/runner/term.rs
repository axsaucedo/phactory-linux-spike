// The real client in a real pty, as the owner runs it, and the ph commands
// as an agent runs them. What a client drew is read back through the real
// emulator: its bytes go through the hidden `ph screen-text`, a fresh
// libghostty-vt terminal of the pty's size, which prints every cell. One runs
// beside each client and is fed what is new; a client that got another size gets
// a new one, fed from the start.
//
//   term N COLS ROWS [KIND] [@own] [ph args...]  start `ph [args]` in a pty, and wait for the
//                                  first frame of one that shows the whole window; @own gives it
//                                  its own socket and folder (so `ph` starts a daemon).
//                                  KIND is the terminal it runs in: +shader is Ghostty with
//                                  our shader, +ghostty is Ghostty without it, +late is that one
//                                  on a busy Mac, which answers after 1.5 s, +tmux is tmux
//                                  started from the first, +killed is the first after a kill -9 of
//                                  a client that had put its numbers in the palette, +oldshader is
//                                  Ghostty with the shader of another ph, +ascii is one without
//                                  UTF-8; without one it says nothing of itself
//   termkeys N keys...             what the outer terminal sends for keys (as keys)
//   termraw N "bytes"              raw bytes from the outer terminal (mouse, focus)
//   termpaste N "text"             a bracketed paste
//   termsize N COLS ROWS [CW CH]   resize the pty (the client gets SIGWINCH), with a cell of CW x CH pixels
//   termkill N SIG                 signal the client process (its pid is in the file N.pid)
//   termclose N                    close the terminal (the client's session gets SIGHUP)
//   termwait N SECS                wait up to SECS for client N to end by itself, asking the
//                                  daemon nothing meanwhile (a request could make it draw again)
//   samescreen N M                 the two clients' drawn screens are identical, cell for cell
//   phrun NAME [@own|@N] args...   run `ph args` and wait; NAME.out NAME.err NAME.code
//   phbg NAME [@own|@N] args...    the same in the background; NAME.code is "" until it ends.
//                                  In both, `--since W.since` is the number that W, a `ph wait --any`, ended with.
//                                  `ph wait` is waited for until the daemon has it
//
// Keys for term N: N.row.Y, N.screen, N.cursor, N.cursor_visible, N.sgr.X.Y
// (the SGR of one cell), N.modes, N.tty (raw or cooked), N.device
// (`/dev/ttys016`), N.alive, N.code,
// N.bells (BEL bytes the client wrote), N.title (the last window title),
// N.clip (the last clipboard write, OSC 52, decoded), N.frames (synchronised updates so far), N.starts (how many times a client went
// to the other screen, so 2 once it is back after a restart), N.quiet (ms since the
// client last wrote anything), N.logos.Y (the logos in a row, as `claude idle,
// codex blocked`), N.pictures (those sent to the terminal, and
// how many of them more than once), N.programs (the pictures of programs that
// the terminal has now, each as its data), N.programs.size (the sizes in pixels they have, as
// `1696x264`), N.float (where the one over the text stands, `108,1 10x5`, or nothing) and N.fx.*, what a shader would read in the
// terminal's palette (docs/protocol.md section 10, see fx_keys). N.links are the
// links (OSC 8) in the cells, as `3-9,2 https://example.com, ...`: from and to
// column, row, where it leads. N.links.ids is how many ids the client gave links so
// far: two links with one id are one link to a terminal. N.fx.since.typed
// and N.fx.since.moves say whether the cursor's flare and smear were on at any
// moment since the last key went to the client: they last 0.45 s, less than one
// look at a busy machine takes. N.fx.since.pressed has the icons that sparks flew from since
// then, and "now" at the end while they do. N.fx.since.ticks is how many times the clock was
// sent since then, each of which is a picture in Ghostty, N.since.first the ms from that key
// to the first thing written after it, and N.since.over to the end of the flight of the light in front.
use crate::daemon::{Daemon, Keys, PACE, Proc, SOCK_N, proc_state, run_dir, sleep_ms};
use crate::proto::{Reply, Req, Snap, call, op};
use crate::wf::{NO_FOCUS, PATIENCE, Step, outer_key, settle, timed};
use ph_tools::{b64_decode, lossy, quote};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::CStr;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

pub struct Term {
    master: Mutex<Option<Arc<File>>>, // None once closed
    proc: Arc<Proc>,
    seen: Mutex<Seen>,
    shows: Mutex<Option<Emulator>>,
    /// What the guards last found in order: how much had come, the size, and the frames sent.
    good: Mutex<(usize, (i64, i64), String)>,
    composed: bool, // the whole screen, not one pane passed through
    sock: String, // of the daemon it is a client of
}

/// `ph screen-text` beside a client, how much of what the client wrote it was given,
/// and what it said last.
struct Emulator {
    child: std::process::Child,
    size: (i64, i64),
    fed: usize,
    screen: Arc<Screen>,
}

impl Drop for Emulator {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

type Rows = Vec<Arc<Vec<String>>>;

/// What a terminal shows: a row's text, the text of each cell, the same in a terminal that
/// counts each character of an emoji, and the style of each cell.
#[derive(Clone, Default)]
struct Screen {
    rows: Vec<String>,
    cells: Rows,
    plain: Rows,
    styles: Rows,
    links: Value,
    cursor: (i64, i64),
    cursor_visible: bool,
    modes: String,
}

/// A line of `ph screen-text COLS ROWS follow`: a row that did not change is null.
#[derive(serde::Deserialize)]
struct Line {
    rows: Vec<Option<String>>,
    cells: Vec<Option<Vec<String>>>,
    plain: Vec<Option<Vec<String>>>,
    styles: Vec<Option<Vec<String>>>,
    links: Value,
    cursor: (i64, i64),
    cursor_visible: bool,
    modes: String,
}

impl Screen {
    fn take(&mut self, l: Line) {
        let put = |rows: &mut Rows, new: Vec<Option<Vec<String>>>| {
            rows.resize(new.len(), Default::default());
            rows.iter_mut().zip(new).for_each(|(r, n)| if let Some(n) = n { *r = Arc::new(n) });
        };
        put(&mut self.cells, l.cells);
        put(&mut self.plain, l.plain);
        put(&mut self.styles, l.styles);
        self.rows.resize(l.rows.len(), String::new());
        self.rows.iter_mut().zip(l.rows).for_each(|(r, n)| if let Some(n) = n { *r = n });
        (self.links, self.cursor, self.cursor_visible, self.modes) = (l.links, l.cursor, l.cursor_visible, l.modes);
    }
}

/// How far ahead of the machine's clock ours is, in ms (`Daemon::advance`): what is
/// measured here is time as the daemon has it.
pub static AHEAD: AtomicU64 = AtomicU64::new(0);

fn now() -> Instant {
    Instant::now() + Duration::from_millis(AHEAD.load(Ordering::SeqCst))
}

/// What the daemon sends every window once its clock is where `advance` sends it. It is
/// taken out again, so nothing but `marks` ever sees it.
pub const MARK: &str = "\x1b_ahead\x1b\\";

struct Seen {
    out: Vec<u8>,
    marks: usize,
    /// How much of `out` there was when the last key went to the client.
    keyed: usize,
    keyed_at: Instant,
    /// What came after it: the first output, and when the light in front had arrived.
    first: Option<Instant>,
    over: Option<Instant>,
    last: Instant,
    cols: i64,
    rows: i64,
}

#[derive(Clone)]
pub struct Own {
    sock: String,
    dir: String,
}

pub fn ph_bin() -> String {
    std::env::var("PH_BIN").ok().filter(|b| !b.is_empty()).unwrap_or_else(|| {
        let b = std::path::absolute("target/release/ph").unwrap_or_default();
        b.to_string_lossy().into_owned()
    })
}

/// `cell` is a cell's size in pixels, 0 if the terminal does not say.
fn set_size(f: &File, cols: i64, rows: i64, cell: (i64, i64)) {
    let ws = libc::winsize { ws_row: rows as u16, ws_col: cols as u16, ws_xpixel: (cols * cell.0) as u16, ws_ypixel: (rows * cell.1) as u16 };
    // SAFETY: TIOCSWINSZ reads a winsize.
    unsafe { libc::ioctl(f.as_raw_fd(), libc::TIOCSWINSZ, &ws) };
}

fn open_pty() -> io::Result<(File, File)> {
    // Non-blocking, so no thread sits in a read that would keep the terminal
    // open after it is closed.
    let open = |path: &str, flags| OpenOptions::new().read(true).write(true).custom_flags(libc::O_NOCTTY | flags).open(path);
    let m = open("/dev/ptmx", libc::O_NONBLOCK)?;
    // SAFETY: two ioctls on the pty master.
    if unsafe { libc::ioctl(m.as_raw_fd(), libc::TIOCPTYGRANT as _) | libc::ioctl(m.as_raw_fd(), libc::TIOCPTYUNLK as _) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let s = open(&device(&m)?, 0)?;
    Ok((m, s))
}

/// The name of the program's side of a pty, `/dev/ttys016`.
fn device(m: &File) -> io::Result<String> {
    let mut name = [0u8; 128];
    // SAFETY: writes at most 128 bytes.
    if unsafe { libc::ioctl(m.as_raw_fd(), libc::TIOCPTYGNAME as _, name.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(CStr::from_bytes_until_nul(&name).unwrap_or_default().to_string_lossy().into_owned())
}

/// Wait up to `ms` for the pty to be ready.
pub fn ready(f: &File, events: i16, ms: i32) {
    let mut p = libc::pollfd { fd: f.as_raw_fd(), events, revents: 0 };
    // SAFETY: one valid pollfd.
    unsafe { libc::poll(&mut p, 1, ms) };
}

/// Write everything, waiting while the pty is full.
pub fn write_all(mut f: &File, mut b: &[u8]) -> Result<(), String> {
    while !b.is_empty() {
        match f.write(b) {
            Ok(n) => b = &b[n..],
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => ready(f, libc::POLLOUT, 20),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

/// By its first byte, since all that a client ever wrote is searched again and again.
pub fn find(b: &[u8], what: &str) -> Option<usize> {
    let mut at = 0;
    loop {
        // SAFETY: memchr reads within the rest of the slice and returns a place in it, or null.
        let p = unsafe { libc::memchr(b[at..].as_ptr().cast(), what.as_bytes()[0].into(), b.len() - at) };
        if p.is_null() {
            return None;
        }
        at = p as usize - b.as_ptr() as usize;
        if b[at..].starts_with(what.as_bytes()) {
            return Some(at);
        }
        at += 1;
    }
}

fn count(mut b: &[u8], what: &str) -> usize {
    let mut n = 0;
    while let Some(i) = find(b, what) {
        (b, n) = (&b[i + 1..], n + 1);
    }
    n
}

/// The text of every cell, row by row.
type Cells = Vec<Vec<String>>;

/// A frame the daemon sent: its cells, its links as [row, from, to, uri], and the numbers
/// of the programs' pictures in each row.
#[derive(serde::Deserialize, PartialEq)]
struct Sent {
    cells: Cells,
    links: Value,
    pictures: Vec<Vec<u32>>,
}

/// The number of a program's picture that a cell with this style shows a part of.
fn of_program(cell: &str, sgr: &str) -> Option<u32> {
    let c = Some(cell).filter(|c| c.starts_with('\u{10eeee}')).and(sgr.split("38;2;").nth(1))?;
    let n = c.split([';', 'm']).take(3).fold(0, |n, v| n << 8 | v.parse::<u32>().unwrap_or(0));
    (0x60_0000..0x80_0000).contains(&n).then_some(n)
}

/// Where a program's picture stands wrong: another one than was sent, or another row of
/// it, or one the terminal has not got (`held`). `astray` can't say, since a cell that
/// goes on from the one before is written without the marks that say which part it is.
fn misplaced(cells: &Rows, styles: &Rows, sent: &Sent, held: &BTreeMap<u32, String>) -> Option<String> {
    let row_mark = |c: &str| c.chars().nth(1);
    sent.cells.iter().zip(&sent.pictures).enumerate().find_map(|(y, (row, numbers))| {
        let at = |rows: &Rows, x: usize| rows.get(y).and_then(|r| r.get(x)).cloned().unwrap_or_default();
        let shows: Vec<Option<u32>> = (0..row.len()).map(|x| of_program(&at(cells, x), &at(styles, x))).collect();
        let mut all: Vec<u32> = shows.iter().flatten().copied().collect();
        all.dedup();
        if all != *numbers {
            return Some(format!("row {y} shows the pictures {all:?}, and {numbers:?} were sent"));
        }
        if let Some(n) = all.iter().find(|n| held.get(n).is_none_or(|d| d.starts_with('-'))) {
            return Some(format!("row {y} shows picture {n}, which the terminal has not got"));
        }
        let mut part = None;
        (0..row.len()).filter(|x| shows[*x].is_some()).find_map(|x| {
            part = row_mark(&at(cells, x)).or(part);
            (part != row_mark(&row[x]) && row_mark(&row[x]).is_some()).then(|| format!("row {y} shows another row of its picture than was sent, from column {x} on"))
        })
    })
}

/// Where a screen is not the frame the daemon sent: the first such cell. Only
/// the daemon knows what it put for the logo of a client that has no pictures.
fn astray(shows: &Rows, sent: &Cells) -> Option<String> {
    if shows.len() != sent.len() {
        return Some(format!("{} rows, and {} were sent", shows.len(), sent.len()));
    }
    shows.iter().zip(sent).enumerate().find_map(|(y, (a, b))| {
        let x = (0..a.len().max(b.len())).find(|x| a.get(*x) != b.get(*x) && !b.get(*x).is_some_and(|c| c.starts_with('\u{10eeee}')))?;
        Some(format!("row {y} from column {x} on: it shows {}, and {} was sent", quote(a[x.min(a.len())..].concat().as_bytes()), quote(b[x.min(b.len())..].concat().as_bytes())))
    })
}

/// Where a letter or a line is at another place in a terminal that counts the
/// columns of emoji in its own way. What becomes of the emoji is up to it.
fn moved(cells: &Rows, plain: &Rows) -> Option<String> {
    let firm = |c: &str| c.chars().next().is_some_and(|c| c < '\u{2300}' || ('\u{2500}'..='\u{259f}').contains(&c)) && c.chars().count() == 1;
    let mut all = cells.iter().zip(plain).enumerate().flat_map(|(y, (a, b))| a.iter().zip(b.iter()).enumerate().map(move |(x, c)| (x, y, c)));
    all.find(|(_, _, (a, b))| firm(a) && a != b).map(|(x, y, (a, b))| format!("{a:?} at {x},{y} is {b:?} there"))
}

/// What a picture's number says (src/marks.rs), as `codex blocked`, and more
/// words where it is not in two cells, in front and at its brightest.
fn logo(n: u32) -> Option<String> {
    let (g, b) = (n >> 8 & 0xff, n & 0xff);
    if n >> 16 != 80 || g >> 3 != 8 {
        return None;
    }
    let tool = ["claude", "codex", "copilot", "other"][(b & 3) as usize];
    let state = ["blocked", "error", "done", "working", "unknown", "idle", "none", "?"][(b >> 2 & 7) as usize];
    let more = [(g & 4 == 0, " narrow"), (g & 2 != 0, " rest"), (g & 1 != 0, " under"), (b >> 5 == 1, " darker"), (b >> 5 == 2, " darkest")];
    Some(more.iter().filter(|m| m.0).fold(format!("{tool} {state}"), |s, m| s + m.1))
}

/// The logos in a row, from the text of its cells and their colours, and the
/// pictures of programs (`held`), each at the cell that says which row it is.
fn logos(row: &[String], styles: &[String], held: &BTreeMap<u32, String>) -> Vec<String> {
    row.iter().zip(styles).filter(|(c, _)| **c == "\u{10eeee}\u{305}\u{305}").map(|(_, sgr)| {
        let n = sgr.split("38;2;").nth(1).map(|c| c.split([';', 'm']).take(3).fold(0, |n, v| n << 8 | v.parse::<u32>().unwrap_or(0)));
        let of_program = |n| held.get(&n).map(|d| format!("picture {d}"));
        n.and_then(|n| logo(n).or_else(|| of_program(n))).unwrap_or("?".into())
    }).collect()
}

/// The pictures of programs (src/pictures.rs) that the terminal has now: the
/// number of each and its data as sent. One that is not in place has a `-` before.
fn held(out: &[u8]) -> BTreeMap<u32, String> {
    let (mut all, mut last) = (BTreeMap::new(), 0);
    let Some(first) = find(out, "\x1b_G") else { return all };
    for c in lossy(&out[first..]).split("\x1b_G").skip(1).filter_map(|c| c.split_once("\x1b\\")) {
        let (head, data) = c.0.split_once(';').unwrap_or((c.0, ""));
        let key = |k: &str| head.split(',').find_map(|w| w.strip_prefix(k)?.strip_prefix('='));
        let id = key("i").and_then(|i| i.parse().ok()).unwrap_or(last);
        last = id;
        if !(0x60_0000..0x80_0000).contains(&id) {
            continue;
        }
        match key("a") {
            Some("t") => drop(all.insert(id, format!("-{data}"))),
            Some("T") => drop(all.insert(id, data.into())),
            Some("p") => drop(all.entry(id).and_modify(|d| *d = d.trim_start_matches('-').into())),
            Some("d") => drop(all.remove(&id)),
            _ => drop(all.entry(id).and_modify(|d| d.push_str(data))),
        }
    }
    all
}

/// Where the picture stands that lies over the text, if one does: `column,row 10x5`.
fn floats(out: &[u8], held: &BTreeMap<u32, String>) -> String {
    let all = lossy(out);
    let Some((before, after)) = all.rsplit_once("\x1b_Ga=p,i=").filter(|p| p.1.contains(",z=1,")) else { return String::new() };
    let of = |k: &str| after.split(',').find_map(|w| w.strip_prefix(k)).unwrap_or("?");
    let at = before.rsplit_once("\x1b[").and_then(|p| p.1.strip_suffix('H')?.split_once(';')).and_then(|(y, x)| Some((x.parse::<i32>().ok()? - 1, y.parse::<i32>().ok()? - 1)));
    let there = after.split(',').next().and_then(|i| i.parse().ok()).is_some_and(|i: u32| held.contains_key(&i));
    at.filter(|_| there).map_or(String::new(), |(x, y)| format!("{x},{y} {}x{}", of("c="), of("r=")))
}

/// The sizes in pixels that those pictures were made in, each once.
fn sizes(out: &[u8], held: &BTreeMap<u32, String>) -> String {
    let all = lossy(out);
    let size = |c: &str| {
        let head = c.split([';', '\x1b']).next()?;
        let of = |k: &str| head.split(',').find_map(|w| w.strip_prefix(k)?.parse::<u32>().ok());
        held.contains_key(&of("i=")?).then_some(format!("{}x{}", of("s=")?, of("v=")?))
    };
    all.split("\x1b_G").skip(1).filter_map(size).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ")
}

/// The pictures that were sent, in their order, each with its size in pixels and
/// how much of that is not left clear.
fn pictures(out: &[u8]) -> Vec<String> {
    let Some(first) = find(out, "\x1b_Ga=t,") else { return Vec::new() };
    let all = lossy(&out[first..]);
    all.split("\x1b_Ga=t,").skip(1).filter_map(|p| {
        let of = |k: &str| p.split(';').next()?.split(',').find_map(|w| w.strip_prefix(k)?.parse::<u32>().ok());
        // Its data comes in parts, the last of which says m=0; what puts it in place has none.
        let data: String = p.split("\x1b\\").take_while(|c| !c.contains("a=p")).filter_map(|c| c.split_once(';')).map(|c| c.1).collect();
        let rgba = b64_decode(data.as_bytes());
        let covered = rgba.chunks(4).filter(|p| p.get(3).is_some_and(|a| *a > 127)).count();
        Some(format!("{} {}x{}:{}%", logo(of("i=")?)?, of("s=")?, of("v=")?, covered * 400 / rgba.len().max(1)))
    }).collect()
}

/// What the client said between `ESC ] 8 ;` and its end, each time: `ID;URI`.
fn links(out: &[u8]) -> Vec<&[u8]> {
    let (mut all, mut b) = (Vec::new(), out);
    while let Some(i) = find(b, "\x1b]8;") {
        b = &b[i + 4..];
        all.push(&b[..find(b, "\x1b").unwrap_or(b.len())]);
    }
    all
}

/// What stands between the last `start` and the string terminator after it.
fn last_osc<'a>(b: &'a [u8], start: &str) -> Option<&'a [u8]> {
    let i = (0..b.len()).rev().find(|i| b[*i] == start.as_bytes()[0] && b[*i..].starts_with(start.as_bytes()))?;
    let rest = &b[i + start.len()..];
    find(rest, "\x1b\\").map(|j| &rest[..j])
}

/// The palette entries 16 to 255 as the client's bytes leave them (OSC 4 sets
/// some, OSC 104 takes all back), or none if they are the terminal's own.
fn palette(b: &[u8]) -> Vec<Option<u32>> {
    let mut p = vec![None; 240];
    let mut b = b;
    while let Some(i) = find(b, "\x1b]") {
        b = &b[i + 2..];
        if b.starts_with(b"104\x1b\\") {
            p.fill(None);
        } else if b.starts_with(b"4;") {
            let end = find(b, "\x1b\\").unwrap_or(b.len());
            // Ghostty drops a longer one whole.
            let words = lossy(if end <= 2048 { &b[2..end] } else { b"" });
            for w in words.split(';').collect::<Vec<_>>().chunks(2) {
                if let [n, c] = w
                    && let Some(slot) = n.parse::<usize>().ok().and_then(|n| p.get_mut(n.wrapping_sub(16)))
                {
                    *slot = c.strip_prefix('#').and_then(|c| u32::from_str_radix(c, 16).ok());
                }
            }
        }
    }
    p
}

/// The numbers as the shader reads them, each under a name.
fn fx_keys(name: &str, out: &[u8], m: &mut Keys) {
    let p = palette(out);
    let w: Vec<u32> = p.iter().map(|v| v.unwrap_or(0)).collect();
    let mut key = |k: String, v: String| {
        m.insert(format!("{name}.fx{k}"), v);
    };
    key(".set".into(), p.iter().flatten().count().to_string());
    let on = w[0] >> 8 == 0x5048 && w[239] == w[0] ^ w[2] ^ w[3] ^ w[4] ^ w[15] ^ w[22];
    key("".into(), if on { "on" } else { "off" }.into());
    if !on {
        return;
    }
    let (hi, lo) = (|v: u32| v >> 12, |v: u32| v & 0xfff);
    let pair = |v: u32| format!("{},{}", hi(v), lo(v));
    let bx = |a: u32, b: u32| format!("{},{},{},{}", hi(a), lo(a), b >> 14, b >> 4 & 0x3ff);
    let when = |v: u32| if v >> 8 == 0 { "rest" } else { "moving" }.to_string();
    let name_of = |n: u32| ["none", "idle", "working", "blocked", "done", "error", "unknown"].get((n & 7) as usize).unwrap_or(&"?").to_string();
    let state = |v: u32| name_of(v >> 4);
    key(".version".into(), (w[0] & 0xff).to_string());
    key(".cell".into(), format!("{}x{}", w[2] >> 16, w[2] >> 8 & 0xff));
    for (i, n) in ["still", "focus", "prefix", "moving"].iter().enumerate() {
        key(format!(".{n}"), (w[2] >> i & 1).to_string());
    }
    key(".logos".into(), (w[2] >> 6 & 1).to_string());
    key(".tabs.more".into(), (w[2] >> 7 & 1).to_string());
    key(".grid".into(), pair(w[3]));
    key(".window".into(), pair(w[22]));
    key(".ring".into(), format!("{} {}", when(w[7]), bx(w[5], w[6])));
    key(".light".into(), format!("{} {} {}", when(w[10]), pair(w[8]), pair(w[9])));
    key(".front".into(), if w[10] & 0xff == 255 { "none".into() } else { (w[10] & 0xff).wrapping_add(1).to_string() });
    key(".popup".into(), if w[237] == 0 { "none".into() } else { format!("{} {} {}", if w[238] >> 7 & 1 == 1 { "open" } else { "closed" }, when(w[238]), bx(w[236], w[237])) });
    key(".theme".into(), format!("{:06x} {:06x} {:06x}", w[11], w[12], w[13]));
    key(".name".into(), pair(w[14]));
    key(".flow.at".into(), w[21].to_string());
    key(".style".into(), format!("pad={} glow={}", w[15] >> 4 & 15, w[15] & 15));
    key(".slow".into(), (w[15] >> 10 & 1).to_string());
    key(".waves".into(), if w[15] >> 8 & 1 == 0 { "on" } else { "off" }.into());
    key(".cursor.typed".into(), (w[2] >> 4 & 1).to_string());
    key(".cursor.moves".into(), (w[2] >> 5 & 1).to_string());
    key(".row".into(), if w[23] >> 5 & 127 == 0 { "none".into() } else { format!("{} {}+{}x{}{}", if w[23] & 1 == 1 { "popup" } else { "sidebar" }, (w[23] >> 12) as f64 / 16.0, (w[23] >> 5 & 127) as f64 / 16.0, w[17] >> 2 & 63, if w[23] & 2 == 2 { " selected" } else { "" }) });
    key(".popup.works".into(), (w[23] >> 2 & 1).to_string());
    key(".chosen".into(), (w[23] >> 3 & 1).to_string());
    key(".logo".into(), (w[16] & 0x3f).to_string());
    key(".lead".into(), if w[229] >> 5 & 1 == 0 { "none".into() } else { format!("{}{}", name_of(w[229]), if w[229] >> 4 & 1 == 1 { " in front" } else { "" }) });
    key(".roll".into(), if w[16] >> 6 & 1 == 1 { ((((w[20] << 8) as i32) >> 8) as f64 / 256.0).to_string() } else { "0".into() });
    key(".apart".into(), (w[16] >> 7 & 1).to_string());
    key(".counts".into(), format!("{} {}", (w[231] >> 14) as f64 / 64.0, (w[231] >> 4 & 0x3ff) as f64 / 64.0));
    key(".switch".into(), when(w[17]));
    key(".phase".into(), (w[18] >> 8).to_string());
    key(".level".into(), (w[18] & 0xff).to_string());
    let (panes, tabs, active) = ((w[4] >> 16) as usize, (w[4] >> 8 & 0xff) as usize, w[4] & 0xff);
    key(".panes".into(), panes.to_string());
    key(".tabs".into(), tabs.to_string());
    key(".active".into(), if active == 255 { "none".into() } else { (active + 1).to_string() });
    let rows: Vec<String> = (0..144).filter(|y| panes < 20 && w[202 + y / 24] >> (y % 24) & 1 == 1).map(|y| y.to_string()).collect();
    key(".neon".into(), if rows.is_empty() { "none".into() } else { rows.join(" ") });
    key(".icons".into(), if w[15] >> 9 & 1 == 1 { "on" } else { "off" }.into());
    for y in 0..96 {
        // Past 11 panes the places of these have other panes in them.
        let n = if panes <= 11 && w[15] >> 9 & 1 == 1 { w[154 + y / 2] >> (12 * (y % 2)) & 0xfff } else { 0 };
        let what = match n >> 1 & 7 {
            1 => ["new", "automations", "projects", "history", "by-tab", "settings", "keys", "search", "letter", "letter", "space"].get((n >> 4 & 15) as usize).unwrap_or(&"?"),
            2 => "closed",
            3 => "open",
            _ => "?",
        };
        let more = match (n >> 1 & 7, n >> 4) {
            (2 | 3, x @ 128..) => format!("pin@{}", x - 128),
            (2 | 3, t @ 1..) => t.to_string(),
            _ => String::new(),
        };
        let all: Vec<String> = [what.into(), more, if n & 1 == 1 { "lit".into() } else { String::new() }].into_iter().filter(|s| !s.is_empty()).collect();
        key(format!(".icon.{y}"), if n == 0 { "none".into() } else { all.join(" ") });
    }
    for i in 0..panes.min(20) {
        let o = 88 + i * 6;
        let k = format!(".pane.{}", i + 1);
        key(k.clone(), bx(w[o], w[o + 1]));
        key(format!("{k}.neon"), (w[o + 1] >> 2 & 1).to_string());
        key(format!("{k}.from"), bx(w[o + 2], w[o + 3]));
        key(format!("{k}.box"), if w[o + 1] & 1 != 0 { "gone".into() } else { when(w[o + 4]) });
        key(format!("{k}.state"), state(w[o + 4]));
        key(format!("{k}.was"), name_of(w[o + 3]));
        key(format!("{k}.note"), ((w[o + 4] & 15) * 2).to_string());
        key(format!("{k}.news"), when(w[o + 5]));
        key(format!("{k}.label"), (w[o + 5] & 0xff).to_string());
    }
    for i in 0..tabs.min(16) {
        let o = 24 + i * 4;
        let k = format!(".tab.{}", i + 1);
        key(k.clone(), pair(w[o]));
        key(format!("{k}.state"), state(w[o + 2]));
        key(format!("{k}.was"), name_of(w[o + 2]));
        key(format!("{k}.news"), when(w[o + 2]));
        key(format!("{k}.hidden"), (w[o + 2] >> 7 & 1).to_string());
    }
    let segs = |w: &[u32]| w.iter().filter(|s| **s & 15 > 0).map(|s| format!("{}+{}:{}", s >> 14, s >> 4 & 0x3ff, s & 15)).collect::<Vec<_>>().join(" ");
    key(".segs".into(), segs(&w[208..218]));
    key(".segs.from".into(), segs(&w[218..228]));
    key(".segs.box".into(), when(w[228]));
    key(".power".into(), (w[228] & 0xff).to_string());
    key(".noted".into(), format!("{} {} {}", when(w[230]), (w[230] & 0xff) + 1, (w[231] & 15) * 2));
    let pick = ["none", "selecting", "copied", "dropped"][(w[235] & 3) as usize];
    let end = if w[235] & 16 != 0 { "start" } else { "end" };
    key(".pick".into(), if w[235] & 3 == 0 { pick.into() } else { format!("{pick} {} to {} within {} from its {end}", pair(w[232]), pair(w[233]), pair(w[234])) });
}

/// Whether any palette write in `b` set the cursor's flare (typed) or smear
/// (moves) in entry 18, where fx_keys reads them.
fn cursor_since(b: &[u8]) -> (bool, bool) {
    let (mut typed, mut moves, mut b) = (false, false, b);
    while let Some(i) = find(b, "\x1b]4;") {
        b = &b[i + 4..];
        let end = find(b, "\x1b\\").unwrap_or(b.len());
        let words = lossy(&b[..end]);
        for w in words.split(';').collect::<Vec<_>>().chunks(2) {
            if let [n, c] = w
                && *n == "18"
                && let Some(v) = c.strip_prefix('#').and_then(|c| u32::from_str_radix(c, 16).ok())
            {
                typed |= v >> 4 & 1 == 1;
                moves |= v >> 5 & 1 == 1;
            }
        }
    }
    (typed, moves)
}

/// The icons that sparks flew from since a key, each once for every time that was sent for it,
/// as `3,4`: the first cell. "none" if there was none, and "now" after it while they fly.
fn pressed_since(out: &[u8], keyed: usize) -> String {
    let b = out;
    let (mut at, mut all, mut on, mut b) = (0, Vec::new(), false, b);
    while let Some(i) = find(b, "\x1b]4;") {
        b = &b[i + 4..];
        let words = lossy(&b[..find(b, "\x1b\\").unwrap_or(b.len())]);
        for w in words.split(';').collect::<Vec<_>>().chunks(2) {
            let [n, c] = w else { continue };
            let Some(v) = c.strip_prefix('#').and_then(|c| u32::from_str_radix(c, 16).ok()) else { continue };
            match *n {
                "248" => at = v,
                "251" => {
                    on = v & 35 == 32;
                    if on && out.len() - b.len() >= keyed {
                        all.push(format!("{},{}", at >> 12, at & 0xfff));
                    }
                }
                _ => {}
            }
        }
    }
    let all = if all.is_empty() { "none".into() } else { all.join(" ") };
    if on { all + " now" } else { all }
}

/// The kind of terminal a client runs in, for what it answers.
pub fn answer_as(m: &File, q: &[u8], kind: &str) {
    let name = match kind {
        "+shader" | "+killed" | "+oldshader" | "+ghostty" | "+late" => "ghostty 1.4.0",
        "+tmux" => "tmux 3.4",
        _ => "",
    };
    if !name.is_empty() && find(q, "\x1b[>q").is_some() {
        let _ = write_all(m, format!("\x1bP>|{name}\x1b\\").as_bytes());
    }
    // tmux has a cell of its own.
    answer_with(m, q, if kind == "+tmux" { "\x1b[6;17;8t" } else { CELL });
}

/// Keep what the client writes, until the terminal is closed or it ends.
fn read_master(master: Weak<File>, t: Arc<Term>, kind: String) {
    let (mut buf, mut part) = (vec![0u8; 64 << 10], Vec::new());
    while let Some(m) = master.upgrade() {
        ready(&m, libc::POLLIN, 20);
        let n = match (&*m).read(&mut buf) {
            Ok(0) => return,
            Ok(n) => n,
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => continue,
            Err(_) => return,
        };
        let q = &buf[..n];
        {
            let mut s = t.seen.lock().unwrap();
            part.extend_from_slice(q);
            while let Some(i) = find(&part, MARK) {
                part.drain(i..i + MARK.len());
                s.marks += 1;
            }
            // The begin of a mark waits for the rest of it.
            let whole = (1..MARK.len()).rev().find(|n| part.ends_with(&MARK.as_bytes()[..*n])).map_or(part.len(), |n| part.len() - n);
            if whole == 0 {
                continue;
            }
            s.out.extend(part.drain(..whole));
            s.last = now();
            let now = s.last;
            s.first.get_or_insert(now);
            // The time of that flight is entry 7 of the numbers, 0 when it is over.
            if q.windows(5).position(|w| w == b";23;#").is_some_and(|i| q[i + 5..].starts_with(b"0000")) {
                s.over = Some(now);
            }
        }
        if kind == "+late" && find(q, "\x1b[>q").is_some() {
            sleep_ms(1500);
        }
        answer_as(&m, q, &kind);
    }
}

/// Answer the client's questions in `q` the way Ghostty does, with colours
/// and a cell size of our own so a test can tell them from the emulator
/// library's defaults.
pub fn answer(m: &File, q: &[u8]) {
    answer_with(m, q, CELL);
}

const CELL: &str = "\x1b[6;33;16t";

fn answer_with(m: &File, q: &[u8], cell: &str) {
    for (ask, answer) in [
        ("\x1b[?u", "\x1b[?0u"),
        ("\x1b]10;?", "\x1b]10;rgb:c0c0/c0c0/c0c0\x1b\\"),
        ("\x1b]11;?", "\x1b]11;rgb:1010/2020/3030\x1b\\"),
        ("\x1b]12;?", "\x1b]12;rgb:ffff/cccc/0000\x1b\\"),
        ("\x1b]4;1;?", "\x1b]4;1;rgb:d6d6/3232/3232\x1b\\"),
        ("\x1b[16t", cell),
        ("\x1b[c", "\x1b[?62;22c"),
    ] {
        if find(q, ask).is_some() {
            let _ = write_all(m, answer.as_bytes());
        }
    }
}

/// Start a program with a new pty of this size as its terminal.
pub fn spawn_in_pty(mut cmd: Command, cols: i64, rows: i64) -> Result<(File, Arc<Proc>), String> {
    let (m, s) = open_pty().map_err(|e| format!("pty: {e}"))?;
    set_size(&m, cols, rows, (0, 0));
    let slave = || s.try_clone().map_err(|e| e.to_string());
    cmd.stdin(slave()?).stdout(slave()?).stderr(slave()?);
    // SAFETY: the closure only calls async-signal-safe functions.
    unsafe {
        cmd.pre_exec(|| {
            // New session, and the pty (now fd 0) as its controlling terminal.
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    // Our copies of the client's side of the pty close here (cmd holds
    // three), or the terminal would never see the client leave.
    Ok((m, Proc::watch(child)))
}

impl Term {
    fn master(&self) -> Result<Arc<File>, String> {
        self.master.lock().unwrap().clone().ok_or_else(|| "the terminal is closed".into())
    }

    /// The client's bytes through a real emulator of the pty's size.
    fn screen(&self) -> Result<Arc<Screen>, String> {
        timed("- screen", || self.read_screen())
    }

    fn read_screen(&self) -> Result<Arc<Screen>, String> {
        let mut shows = self.shows.lock().unwrap();
        let (b, size) = {
            let s = self.seen.lock().unwrap();
            let size = (s.cols, s.rows);
            shows.take_if(|e| e.size != size);
            if let Some(e) = shows.as_ref().filter(|e| e.fed == s.out.len()) {
                return Ok(e.screen.clone());
            }
            (s.out[shows.as_ref().map_or(0, |e| e.fed)..].to_vec(), size)
        };
        if shows.is_none() {
            let child = crate::daemon::by_fork(&mut Command::new(ph_bin()))
                .args(["screen-text", &size.0.to_string(), &size.1.to_string(), "follow"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("screen-text: {e}"))?;
            *shows = Some(Emulator { child, size, fed: 0, screen: Default::default() });
        }
        let e = shows.as_mut().expect("there is one now");
        let line = ask(&mut e.child, &b).and_then(|l| serde_json::from_slice(&l).map_err(|e| e.to_string()));
        match line {
            Ok(l) => {
                Arc::make_mut(&mut e.screen).take(l);
                e.fed += b.len();
                Ok(e.screen.clone())
            }
            // It may have died half way; the next look begins a new one.
            Err(e) => {
                *shows = None;
                Err(format!("screen-text: {e}"))
            }
        }
    }

    /// Everything the steps can ask of this client. The style of each cell (`sgr`) is
    /// thousands of keys, so only for a step that names one.
    fn keys(&self, name: &str, sgr: bool, m: &mut Keys) {
        let screen = self.screen();
        timed("- keys", || self.keys_of(name, screen, sgr, m));
    }

    fn keys_of(&self, name: &str, screen: Result<Arc<Screen>, String>, sgr: bool, m: &mut Keys) {
        let v = match screen {
            Ok(v) => v,
            Err(e) => {
                m.insert(format!("{name}.error"), e);
                return;
            }
        };
        m.insert(format!("{name}.screen"), v.rows.join("\n"));
        let (held, sizes, floats) = {
            let out = &self.seen.lock().unwrap().out;
            let held = held(out);
            let sizes = sizes(out, &held);
            let floats = floats(out, &held);
            (held, sizes, floats)
        };
        m.insert(format!("{name}.float"), floats);
        m.insert(format!("{name}.programs"), held.values().cloned().collect::<Vec<_>>().join(", "));
        m.insert(format!("{name}.programs.size"), sizes);
        for (y, r) in v.rows.iter().enumerate() {
            m.insert(format!("{name}.logos.{y}"), logos(&v.cells[y], &v.styles[y], &held).join(", "));
            m.insert(format!("{name}.row.{y}"), r.clone());
        }
        let all: Vec<String> = v.links.as_array().into_iter().flatten().map(|l| format!("{}-{},{} {}", l[1], l[2], l[0], l[3].as_str().unwrap_or(""))).collect();
        m.insert(format!("{name}.links"), all.join(", "));
        for (y, r) in v.styles.iter().enumerate().filter(|_| sgr) {
            for (x, c) in r.iter().enumerate() {
                m.insert(format!("{name}.sgr.{x}.{y}"), c.clone());
            }
        }
        m.insert(format!("{name}.cursor"), format!("{},{}", v.cursor.0, v.cursor.1));
        m.insert(format!("{name}.cursor_visible"), v.cursor_visible.to_string());
        m.insert(format!("{name}.modes"), v.modes.clone());
        // SAFETY: termios is plain data, zero if the terminal is closed.
        let mut tio: libc::termios = unsafe { std::mem::zeroed() };
        if let Ok(f) = self.master() {
            // SAFETY: tcgetattr fills the termios it is given.
            unsafe { libc::tcgetattr(f.as_raw_fd(), &mut tio) };
            m.insert(format!("{name}.device"), device(&f).unwrap_or_default());
        }
        let cooked = tio.c_lflag & libc::ICANON != 0 && tio.c_lflag & libc::ECHO != 0;
        m.insert(format!("{name}.tty"), if cooked { "cooked" } else { "raw" }.into());
        m.insert(format!("{name}.code"), self.proc.code());
        let s = self.seen.lock().unwrap();
        m.insert(format!("{name}.bells"), count(&s.out, "\x07").to_string());
        if let Some(t) = last_osc(&s.out, "\x1b]2;") {
            m.insert(format!("{name}.title"), lossy(t));
        }
        // The last clipboard write (OSC 52) the client sent its terminal, decoded.
        let clip = last_osc(&s.out, "\x1b]52;c;").map_or(Vec::new(), b64_decode);
        m.insert(format!("{name}.clip"), lossy(&clip));
        m.insert(format!("{name}.starts"), count(&s.out, "\x1b[?1049h").to_string());
        m.insert(format!("{name}.frames"), count(&s.out, "\x1b[?2026h").to_string());
        m.insert(format!("{name}.quiet"), now().saturating_duration_since(s.last).as_millis().to_string());
        let ids: std::collections::BTreeSet<&[u8]> = links(&s.out).into_iter().filter(|l| *l != b";").map(|l| l.split(|c| *c == b';').next().unwrap_or_default()).collect();
        m.insert(format!("{name}.links.ids"), ids.len().to_string());
        let sent = pictures(&s.out);
        m.insert(format!("{name}.pictures.again"), (1..sent.len()).filter(|i| sent[..*i].contains(&sent[*i])).count().to_string());
        m.insert(format!("{name}.pictures"), sent.join(", "));
        fx_keys(name, &s.out, m);
        let (typed, moves) = cursor_since(&s.out[s.keyed.min(s.out.len())..]);
        let ticks = count(&s.out[s.keyed.min(s.out.len())..], ";17;#");
        m.insert(format!("{name}.fx.since.ticks"), ticks.to_string());
        for (k, t) in [("first", s.first), ("over", s.over)] {
            m.insert(format!("{name}.since.{k}"), t.map_or(String::new(), |t| t.duration_since(s.keyed_at).as_millis().to_string()));
        }
        m.insert(format!("{name}.fx.since.typed"), (typed as u8).to_string());
        m.insert(format!("{name}.fx.since.moves"), (moves as u8).to_string());
        m.insert(format!("{name}.fx.since.pressed"), pressed_since(&s.out, s.keyed));
        m.insert(format!("{name}.alive"), self.proc.alive().to_string());
    }
}

/// Give the emulator `b` and read the line that it answers with.
pub fn ask(c: &mut std::process::Child, b: &[u8]) -> Result<Vec<u8>, String> {
    let (Some(to), Some(from)) = (&mut c.stdin, &mut c.stdout) else { return Err("no pipes".into()) };
    to.write_all(&[&(b.len() as u32).to_be_bytes(), b].concat()).map_err(|e| e.to_string())?;
    let (mut line, mut buf) = (Vec::new(), vec![0; 64 << 10]);
    while line.last() != Some(&b'\n') {
        match from.read(&mut buf).map_err(|e| e.to_string())? {
            0 => return Err("it ended".into()),
            n => line.extend_from_slice(&buf[..n]),
        }
    }
    Ok(line)
}

/// An own daemon's name at the start of the arguments, and the rest.
fn target(args: &[String]) -> (&str, &[String]) {
    match args.first() {
        Some(a) if a.starts_with('@') => (a, &args[1..]),
        _ => ("", args),
    }
}

impl Daemon {
    /// The ph binary with the test daemon's socket (or an own one), and fakes for panes.
    pub fn ph_command(&self, target: &str, args: &[String]) -> Command {
        let (mut sock, mut dir) = (self.sock.clone(), self.dir.clone());
        if !target.is_empty() {
            let mut owns = self.owns.lock().unwrap();
            let n = owns.len() + SOCK_N.load(Ordering::SeqCst) * 10;
            let o = owns.entry(target.into()).or_insert_with(|| Own {
                sock: format!("{}/own{n}.sock", run_dir()),
                dir: format!("{}/own-{}", self.dir, target.trim_start_matches('@')),
            });
            (sock, dir) = (o.sock.clone(), o.dir.clone());
        }
        let mut cmd = Command::new(ph_bin());
        for (k, _) in std::env::vars_os() {
            let n = k.to_string_lossy();
            if (n.starts_with("PH_") && n != "PH_EDITOR_BIN" && n != "PH_SHIPPED") || n.starts_with("TMUX") || n.starts_with("LC_") {
                cmd.env_remove(&k);
            }
        }
        cmd.args(args).current_dir(&self.dir).env("PH_SOCK", sock).env("PH_DIR", dir).env("PH_STORES", &self.dir);
        cmd.env("PH_DEFAULT_CMD", format!("{} sh", self.fake)).env("TERM", "xterm-256color").env("LANG", "en_US.UTF-8");
        cmd.env("PH_NOTIFY_DRY", format!("{}/banners", self.dir)); // never the owner's screen
        cmd.env("PH_NOW_FILE", format!("{}/now", self.dir)).env("PH_CAFFEINATE", format!("{}/caffeinate", crate::daemon::fake_bin(&self.fake)));
        cmd.env("PH_LOAD_FILE", format!("{}/load", self.dir)).env("PH_LOGIN_FILE", format!("{}/login", self.dir)).env("HEAVY_DIR", format!("{}/heavy", self.dir));
        cmd.env("PH_RUN_DIR", run_dir()).env("PH_PACE", PACE);
        // What an own one starts is a stand-in too, as in the main one: k52 had the real Claude Code of whoever ran the suite.
        if !target.is_empty() {
            cmd.env("PATH", format!("{}:{}", crate::daemon::fake_bin(&self.fake), crate::daemon::env_or("PATH", "")));
        }
        crate::daemon::no_phantom(&mut cmd, &self.dir);
        crate::daemon::by_fork(&mut cmd);
        cmd
    }

    /// PH_SHADER in a window that runs the shader of this ph: what the file
    /// that `ph setup` writes says, read from it as Ghostty does. HOME
    /// and the flag keep it away from the owner's own files.
    fn shader_id(&self) -> Result<String, String> {
        let dir = format!("{}/look-install", self.dir);
        let conf = format!("{dir}/ghostty.conf");
        if !std::path::Path::new(&conf).exists() {
            let args = ["setup", "--shader"].map(String::from);
            let o = self.ph_command("", &args).env("PH_DIR", &dir).env("HOME", &dir).output().map_err(|e| e.to_string())?;
            if !o.status.success() {
                return Err(format!("ph setup --shader: {}", lossy(&o.stderr)));
            }
        }
        let text = std::fs::read_to_string(&conf).map_err(|e| format!("{conf}: {e}"))?;
        text.lines().find_map(|l| l.strip_prefix("env = PH_SHADER=")).map(String::from).ok_or_else(|| format!("no PH_SHADER in {conf}"))
    }

    fn start_term(&self, name: &str, cols: i64, rows: i64, args: &[String]) -> Result<(), String> {
        let (kind, args) = match args.first() {
            Some(k) if k.starts_with('+') => (k.clone(), &args[1..]),
            _ => (String::new(), args),
        };
        let (target, args) = target(args);
        let mut cmd = self.ph_command(target, args);
        match kind.as_str() {
            "+shader" | "+killed" | "+tmux" => cmd.env("PH_SHADER", self.shader_id()?),
            "+oldshader" => cmd.env("PH_SHADER", "1"),
            "+late" => cmd.env("TERM_PROGRAM", "ghostty"),
            "+ascii" => cmd.env("PH_ASCII", "1"),
            _ => &mut cmd,
        };
        let left: String = if kind == "+killed" { (16..256).map(|n| format!("\x1b]4;{n};#504801\x1b\\")).collect() } else { String::new() };
        let sock = cmd.get_envs().find(|(k, _)| *k == "PH_SOCK").and_then(|(_, v)| v).map_or(String::new(), |v| v.to_string_lossy().into());
        let (m, proc) = spawn_in_pty(cmd, cols, rows)?;
        // For a pane that signals the client itself: it needs no search for one that looks like it.
        ph_tools::write_file(&format!("{}/{name}.pid", self.dir), proc.pid.to_string().as_bytes(), 0o600).map_err(|e| e.to_string())?;
        let m = Arc::new(m);
        let weak = Arc::downgrade(&m);
        let t = Arc::new(Term {
            master: Mutex::new(Some(m)),
            proc,
            seen: Mutex::new(Seen { out: left.into(), marks: 0, keyed: 0, keyed_at: now(), first: None, over: None, last: now(), cols, rows }),
            shows: Default::default(),
            good: Default::default(),
            composed: args.is_empty(),
            sock,
        });
        self.terms.lock().unwrap().insert(name.into(), t.clone());
        let reader = t.clone();
        std::thread::spawn(move || read_master(weak, reader, kind));
        // Its first whole frame, before anything looks at its screen: a client
        // on a busy machine can take seconds to start, and another may be
        // attached already. One that ends instead has nothing to draw.
        let deadline = Instant::now() + Duration::from_secs(15);
        while t.composed && t.proc.alive() && find(&t.seen.lock().unwrap().out, "\x1b[?2026l").is_none() {
            if Instant::now() > deadline {
                return Err(format!("client {name} drew nothing in 15 s"));
            }
            sleep_ms(2);
        }
        Ok(())
    }

    fn term(&self, name: &str) -> Result<Arc<Term>, String> {
        self.terms.lock().unwrap().get(name).cloned().ok_or_else(|| format!("no client {name}"))
    }

    /// Add the drawn screen of every client the step names.
    pub fn term_keys(&self, text: &str, m: &mut Keys) {
        let terms = self.terms.lock().unwrap().clone();
        for (name, t) in terms.iter().filter(|(n, _)| text.contains(&format!("{n}."))) {
            t.keys(name, text.contains(&format!("{name}.sgr.")), m);
        }
        m.extend(self.cmd_out.lock().unwrap().clone());
    }

    /// What must hold on every live client's drawn screen once it has caught
    /// up with the daemon: in every cell what the daemon thinks is there (also in
    /// a terminal that counts emoji in another way, but for those), the tab bar on row 0, exactly one focused border, and every focused corner
    /// closed inside the window.
    pub fn drawn_invariants(&self, s: &Snap) -> Vec<String> {
        let mut bad = Vec::new();
        let terms = self.terms.lock().unwrap().clone();
        // What each daemon says it sent, which is of all its clients: asked before any screen is read.
        let mut all_sent: BTreeMap<&str, (String, Vec<Sent>)> = BTreeMap::new();
        for (name, t) in &terms {
            let (cols, rows) = {
                let s = t.seen.lock().unwrap();
                (s.cols, s.rows)
            };
            if !t.composed || !t.proc.alive() || s.tabs.is_empty() || (cols, rows) != (s.cols, s.rows) || s.clients == 0 {
                continue;
            }
            let frames = || call(&t.sock, &op("frames"), Duration::from_secs(5)).map(|r| r.0.text).unwrap_or_default();
            let (said, sent) = all_sent.entry(&t.sock).or_insert_with(|| (frames(), Vec::new()));
            let v = t.screen();
            // The same bytes, size and frames as when all was well: it still is.
            let looked = (t.shows.lock().unwrap().as_ref().map_or(0, |e| e.fed), (cols, rows), said.clone());
            if v.is_ok() && *t.good.lock().unwrap() == looked {
                continue;
            }
            if sent.is_empty() {
                *sent = serde_json::from_str(said).unwrap_or_default();
            }
            let shows = v.as_ref().cloned().unwrap_or_default();
            let (wrong, checked) = (bad.len(), t.good.lock().unwrap().0);
            if let Some(m) = moved(&shows.cells, &shows.plain) {
                bad.push(format!("client {name} in a terminal that counts each character: {m}"));
            }
            let links = &shows.links;
            let held = held(&t.seen.lock().unwrap().out);
            let other = |f: &Sent| (f.links != *links).then(|| format!("its links are {links}, and {} were sent", f.links));
            let off: Vec<String> = sent.iter().map_while(|f| astray(&shows.cells, &f.cells).or_else(|| other(f)).or_else(|| misplaced(&shows.cells, &shows.styles, f, &held))).collect();
            // A program's bytes in a link must not reach the terminal as commands.
            // Those from before the last look in order are checked, but for one that was cut there.
            let since = checked.saturating_sub(4096);
            if let Some(l) = self::links(&t.seen.lock().unwrap().out[since..]).into_iter().find(|l| l.len() > 2044 || l.iter().any(|b| !(0x20..0x7f).contains(b))) {
                bad.push(format!("client {name}: a link was sent that a terminal could take for commands, or drop: {}", quote(l)));
            }
            // Under a program that never stops printing it is behind by a frame, always.
            // And one that is stopped shows an old frame.
            let behind = off.len() == sent.len();
            if behind && frames() == *said && !proc_state(t.proc.pid).starts_with('T') {
                bad.push(format!("client {name} does not show what it was sent: {}", off.first().map_or("no frame", |s| s)));
            }
            let drawn: Vec<String> = shows.cells.iter().zip(&shows.styles).flat_map(|(c, s)| logos(c, s, &held)).filter(|l| !l.starts_with("picture ")).collect();
            let sent = if drawn.is_empty() { Vec::new() } else { pictures(&t.seen.lock().unwrap().out) };
            for l in drawn {
                if !sent.iter().any(|s| s.rsplit_once(' ').is_some_and(|s| s.0 == l)) {
                    bad.push(format!("client {name}: the logo {l:?} is shown and its picture was not sent"));
                }
            }
            let row0 = shows.rows.first().cloned().unwrap_or_default();
            // The logo as far as it has room, a slope or a blank, and the first tab.
            let tabs = [" φactory", " φ", " phactory", " ph"].iter().find_map(|l| row0.strip_prefix(l)).unwrap_or(&row0);
            // Scrolled, `‹3` says that the first one here is the 4th.
            let tabs = tabs.trim_start_matches([' ', '◢']);
            let (gone, tabs) = tabs.strip_prefix(['‹', '<']).and_then(|t| t.split_once(' ')).unwrap_or(("0", tabs));
            // With all of them hidden there is none, or only the one he visits, which has a dot.
            let none = row0.contains(['φ', 'p']) && (tabs.is_empty() || tabs.starts_with("· ") || tabs.starts_with(". "));
            if !none && !gone.parse::<u32>().is_ok_and(|n| tabs.trim_start().starts_with(&format!("{} ", n + 1))) {
                bad.push(format!("client {name}: row 0 is not the tab bar: {}", quote(row0.as_bytes())));
                continue;
            }
            if row0.starts_with(" ph") {
                continue; // in ASCII all four corners are the same sign
            }
            let active = "38;2;43;183;253";
            let is = |x: i64, y: i64, ch: &str| {
                let at = |rows: &Rows, is: &dyn Fn(&str) -> bool| rows.get(y as usize).and_then(|r| r.get(x as usize)).is_some_and(|c| is(c));
                at(&shows.cells, &|c| c == ch) && at(&shows.styles, &|s| s.contains(active))
            };
            let cells = (0..rows).flat_map(|y| (0..cols).map(move |x| (x, y)));
            let corners: Vec<(i64, i64)> = cells.filter(|(x, y)| is(*x, *y, "╭")).collect();
            let [(x0, y0)] = corners[..] else {
                bad.push(if corners.is_empty() { format!("client {name}{NO_FOCUS}") } else { format!("client {name}: {} focused borders drawn, want 1", corners.len()) });
                continue;
            };
            if y0 < 1 || !(y0 + 1..rows - 1).any(|y| is(x0, y, "╰")) {
                bad.push(format!("client {name}: the focused border at {x0},{y0} is not closed inside the window"));
            }
            if bad.len() == wrong && !behind {
                *t.good.lock().unwrap() = looked;
            }
        }
        bad
    }

    /// Send the daemon's clock ahead, and wait until every window has what came of it.
    pub fn advance(&self, ms: u64) -> Result<(), String> {
        let terms: Vec<Arc<Term>> = self.terms.lock().unwrap().values().filter(|t| t.composed && t.sock == self.sock && t.proc.alive()).cloned().collect();
        let marks = |t: &Term| t.seen.lock().unwrap().marks;
        let before: Vec<usize> = terms.iter().map(|t| marks(t)).collect();
        AHEAD.fetch_add(ms, Ordering::SeqCst);
        // Hours of the clock are much work, for a ph that has little of a busy Mac. Over 5 s it is late (own_patience).
        let rep = call(&self.sock, &Req { a: ms as i64, data: MARK.into(), ..op("advance") }, PATIENCE).map_or_else(|e| Reply { err: e.to_string(), ..Default::default() }, |r| r.0);
        if !rep.ok {
            return Err(format!("command advance failed: {}", rep.err));
        }
        let deadline = Instant::now() + PATIENCE;
        for (t, before) in terms.iter().zip(before) {
            while marks(t) == before && t.proc.alive() {
                if Instant::now() > deadline {
                    return Err("a client did not take what came of advance".into());
                }
                std::thread::sleep(Duration::from_micros(200));
            }
        }
        Ok(())
    }

    fn since(&self, wait: &str) -> Result<String, String> {
        let m = self.cmd_out.lock().unwrap();
        let said = ["out", "err"].map(|k| m.get(&format!("{wait}.{k}")).cloned().unwrap_or_default()).concat();
        let after = said.rsplit_once("since").map_or("", |s| s.1).trim_start_matches(['"', ':', ' ']);
        let n: String = after.chars().take_while(char::is_ascii_digit).collect();
        if n.is_empty() { Err(format!("{wait} gave no number to go on from: {said:?}")) } else { Ok(n) }
    }

    fn run_ph(&self, name: &str, args: &[String], wait: bool) -> Result<(), String> {
        let (target, args) = target(args);
        let args: Vec<String> = args.iter().map(|a| if a == "fake" { self.fake.clone() } else { a.clone() }).collect();
        let args = args.iter().map(|a| a.strip_suffix(".since").map_or(Ok(a.clone()), |w| self.since(w))).collect::<Result<Vec<_>, _>>()?;
        let mut cmd = self.ph_command(target, &args);
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let waits = || lossy(&std::fs::read(&self.log).unwrap_or_default()).matches("\"op\":\"wait\"").count();
        let before = waits();
        let mut child = cmd.spawn().map_err(|e| e.to_string())?;
        let (mut so, mut se) = (child.stdout.take().expect("piped"), child.stderr.take().expect("piped"));
        let p = Proc::watch(child);
        self.cmd_out.lock().unwrap().insert(format!("{name}.code"), String::new());
        let (done, finished) = channel();
        let (q, cmd_out, name) = (p.clone(), self.cmd_out.clone(), name.to_string());
        std::thread::spawn(move || {
            let err = std::thread::spawn(move || {
                let mut b = Vec::new();
                let _ = se.read_to_end(&mut b);
                b
            });
            let mut out = Vec::new();
            let _ = so.read_to_end(&mut out);
            let err = err.join().unwrap_or_default();
            q.wait(Duration::MAX);
            let mut m = cmd_out.lock().unwrap();
            m.insert(format!("{name}.out"), lossy(&out).trim_end_matches('\n').into());
            m.insert(format!("{name}.err"), lossy(&err));
            m.insert(format!("{name}.code"), q.code());
            let _ = done.send(());
        });
        if !wait {
            // A `ph wait` waits only once the daemon has it, or the next step comes first.
            let deadline = Instant::now() + PATIENCE;
            while args[0] == "wait" && waits() == before && p.alive() && Instant::now() < deadline {
                sleep_ms(2);
            }
            self.bg.lock().unwrap().push(p);
            return Ok(());
        }
        finished.recv_timeout(Duration::from_secs(15)).map_err(|_| {
            let _ = p.signal(libc::SIGKILL);
            format!("ph {} did not finish in 15 s", args.join(" "))
        })
    }

    pub fn term_step(&self, st: &Step) -> Result<(), String> {
        let what = st.arg(0);
        match what.as_str() {
            "term" => return self.start_term(&st.arg(1), st.num(2), st.num(3), &st.args(4)),
            "phrun" | "phbg" => return self.run_ph(&st.arg(1), &st.args(2), what == "phrun"),
            _ => {}
        }
        let t = self.term(&st.arg(1))?;
        match what.as_str() {
            "samescreen" => {
                let u = self.term(&st.arg(2))?;
                settle(self, |_| {
                    let (mut a, mut b) = (Keys::new(), Keys::new());
                    t.keys("x", true, &mut a);
                    u.keys("x", true, &mut b);
                    let empty = String::new();
                    a.iter()
                        .filter(|(k, _)| k.contains(".row.") || k.contains(".sgr.") || *k == "x.cursor" || *k == "x.links")
                        .map(|(k, v)| (k, v, b.get(k).unwrap_or(&empty)))
                        .find(|(_, v, w)| v != w)
                        .map(|(k, v, w)| format!("the screens differ at {k}: {} against {}", quote(v.as_bytes()), quote(w.as_bytes())))
                        .into_iter()
                        .collect()
                })
            }
            "termkeys" | "termraw" | "termpaste" => {
                let b: Vec<u8> = match what.as_str() {
                    "termkeys" => st.args(2).iter().flat_map(|k| outer_key(k)).collect(),
                    "termraw" => st.raw(2).into(),
                    _ => [b"\x1b[200~", st.raw(2), b"\x1b[201~"].concat(),
                };
                {
                    let mut s = t.seen.lock().unwrap();
                    (s.keyed, s.keyed_at, s.first, s.over) = (s.out.len(), now(), None, None);
                }
                write_all(&*t.master()?, &b)
            }
            "termsize" => {
                let (cols, rows) = (st.num(2), st.num(3));
                {
                    let mut s = t.seen.lock().unwrap();
                    (s.cols, s.rows) = (cols, rows);
                }
                if let Ok(m) = t.master() {
                    set_size(&m, cols, rows, (st.num(4), st.num(5)));
                }
                Ok(())
            }
            "termkill" => t.proc.signal(st.num(2) as i32),
            "termwait" => {
                let secs = st.num(2).max(1) as u64;
                if t.proc.wait(Duration::from_secs(secs)) { Ok(()) } else { Err(format!("client {} still runs after {secs} s", st.arg(1))) }
            }
            _ => {
                // termclose: the reader lets go within 20 ms, and that closes the pty.
                t.master.lock().unwrap().take();
                if t.proc.wait(Duration::from_secs(3)) { Ok(()) } else { Err("the client did not end when its terminal closed".into()) }
            }
        }
    }

    pub fn close_terms(&self) {
        for t in self.terms.lock().unwrap().values() {
            let _ = t.proc.signal(libc::SIGKILL);
            t.master.lock().unwrap().take();
            t.shows.lock().unwrap().take();
        }
        for p in self.bg.lock().unwrap().iter() {
            let _ = p.signal(libc::SIGKILL);
        }
        let owns = self.owns.lock().unwrap().clone();
        for (target, o) in owns {
            let _ = self.run_ph("cleanup", &[target, "kill-server".into(), "--force".into()], true);
            let _ = std::fs::remove_file(format!("{}.lock", o.sock));
            let _ = std::fs::remove_file(o.sock);
        }
    }
}

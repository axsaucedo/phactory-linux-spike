// Wire format (protocol.md section 2): 1 byte type | 4 bytes length, big-endian | payload.
// Requests and replies are JSON in J frames; streams add O, E and R frames.
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// This process is the daemon, set at its start. A request of its own would wait for its own answer, and all of ph with it.
pub static DAEMON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub const MAX_FRAME: usize = 16 << 20;

/// The protocol a ph binary speaks. A daemon refuses a request that names another
/// (except kill-server and restart), so one left running after an upgrade says so
/// instead of misbehaving. Change it whenever requests, replies or frames change meaning.
pub const PROTO: u32 = 5;

/// Why this daemon will not talk to a client of another build.
pub fn mismatch(client: u32) -> String {
    format!("the running ph daemon is from another build (protocol {PROTO}, this ph speaks {client}). `ph restart` starts this one in its place; the layout is kept.")
}

pub fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(payload.len() + 5);
    v.push(kind);
    v.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    v.extend_from_slice(payload);
    v
}

/// The process that connected at the other end, 0 if that cannot be told.
#[cfg(target_os = "macos")]
pub fn peer(s: &UnixStream) -> i32 {
    let mut pid: libc::pid_t = 0;
    let mut len = std::mem::size_of_val(&pid) as libc::socklen_t;
    // SAFETY: LOCAL_PEERPID writes one pid_t.
    unsafe { libc::getsockopt(s.as_raw_fd(), libc::SOL_LOCAL, libc::LOCAL_PEERPID, (&raw mut pid).cast(), &mut len) };
    pid
}

#[cfg(target_os = "linux")]
pub fn peer(s: &UnixStream) -> i32 {
    let mut c = libc::ucred { pid: 0, uid: u32::MAX, gid: 0 };
    let mut len = std::mem::size_of_val(&c) as libc::socklen_t;
    // SAFETY: SO_PEERCRED writes one ucred.
    unsafe { libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut c).cast(), &mut len) };
    c.pid
}

/// The program at the other end belongs to the same user. The mode of the socket keeps others out already; this holds also where a
/// folder or a mode was changed.
#[cfg(target_os = "macos")]
pub fn is_ours(s: &UnixStream) -> bool {
    let (mut uid, mut gid) = (0, 0);
    // SAFETY: getpeereid writes one uid and one gid, both ours.
    unsafe { libc::getpeereid(s.as_raw_fd(), &mut uid, &mut gid) == 0 && uid == libc::geteuid() }
}

#[cfg(target_os = "linux")]
pub fn is_ours(s: &UnixStream) -> bool {
    let mut c = libc::ucred { pid: 0, uid: u32::MAX, gid: 0 };
    let mut len = std::mem::size_of_val(&c) as libc::socklen_t;
    // SAFETY: SO_PEERCRED writes one ucred.
    unsafe { libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut c).cast(), &mut len) };
    // SAFETY: it only reads who we are.
    c.uid == unsafe { libc::geteuid() }
}

pub enum ReadErr {
    /// The peer closed, timed out or the socket failed: just close.
    Gone,
    /// Something we can answer with an error reply before closing.
    Bad(String),
}

/// Read one frame, giving up at `deadline`. The payload buffer grows only as
/// bytes arrive, so a header claiming 4 GiB costs nothing until they do.
pub fn read_frame(s: &mut UnixStream, deadline: Instant) -> Result<(u8, Vec<u8>), ReadErr> {
    let mut head = [0u8; 5];
    read_full(s, &mut head, deadline)?;
    let kind = head[0];
    let n = u32::from_be_bytes([head[1], head[2], head[3], head[4]]) as usize;
    if n > MAX_FRAME {
        return Err(ReadErr::Bad(format!("frame of {n} bytes is over the 16 MiB limit")));
    }
    let mut buf = Vec::new();
    while buf.len() < n {
        let at = buf.len();
        buf.resize(n.min(at + (64 << 10)), 0);
        read_full(s, &mut buf[at..], deadline)?;
    }
    Ok((kind, buf))
}

fn read_full(s: &mut UnixStream, mut b: &mut [u8], deadline: Instant) -> Result<(), ReadErr> {
    while !b.is_empty() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ReadErr::Gone);
        }
        // A deadline days away means none (an attached client may be quiet for days).
        let t = if left > Duration::from_secs(86400) { None } else { Some(left.max(Duration::from_millis(1))) };
        // macOS refuses it once the peer has closed, and then a read does not wait: there may be a last answer to read.
        let _ = s.set_read_timeout(t);
        match s.read(b) {
            Ok(0) => return Err(ReadErr::Gone),
            Ok(n) => b = &mut b[n..],
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return Err(ReadErr::Gone),
        }
    }
    Ok(())
}

/// Whether a daemon serves this socket: it says something within `limit`. A connection alone proves
/// nothing, and may never end: macOS keeps one open for good that was made while its daemon was being killed.
pub fn answers(sock: &str, limit: Duration) -> bool {
    let Ok(mut s) = UnixStream::connect(sock) else { return false };
    let _ = s.set_read_timeout(Some(limit));
    s.write_all(&frame(b'J', br#"{"op":"version"}"#)).is_ok() && matches!(s.read(&mut [0; 1]), Ok(1))
}

pub fn write_json(s: &mut UnixStream, v: &impl Serialize) -> io::Result<()> {
    let b = serde_json::to_vec(v).map_err(io::Error::other)?;
    s.write_all(&frame(b'J', &b))
}

/// Base64 in JSON, as protocol.md section 3 says.
pub mod b64 {
    use super::*;
    use serde::{Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&base64::engine::general_purpose::STANDARD.encode(v))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s: Option<String> = Option::deserialize(d)?;
        match s {
            None => Ok(Vec::new()),
            Some(s) => base64::engine::general_purpose::STANDARD.decode(s.as_bytes()).map_err(serde::de::Error::custom),
        }
    }
}

/// One of the `children` of a row (core/feed.rs), named as in `ph ls --json`.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Child {
    pub id: String,
    pub name: String,
    pub state: String,
    pub question: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Req {
    pub op: String,
    pub pane: String,
    pub name: String,
    pub argv: Vec<String>,
    pub cwd: String,
    #[serde(with = "b64")]
    pub data: Vec<u8>,
    pub cols: i64,
    pub rows: i64,
    pub a: i64,
    pub b: i64,
    pub history: bool,
    pub tab: i64,
    pub to: i64,
    pub dir: String,
    pub ascii: bool,
    /// `ui`: the client's terminal has kitty keys.
    pub kitty: bool,
    pub state: String,
    /// `row`: the kind of question of a blocked one, and what runs behind it.
    pub kind: String,
    pub children: Vec<Child>,
    /// `float`: a PNG in base64, which of its cells take the mouse, and its column and row (core/float.rs).
    pub picture: String,
    pub shape: Vec<String>,
    pub place: (f64, f64),
    pub timeout_ms: i64,
    /// `wait`: the panes, and whether for all of them or the first.
    pub panes: Vec<String>,
    pub all: bool,
    /// `newtab`, `split`: one line of what the pane is for.
    pub about: String,
    /// `tell`: the line of the mandate that it is a yes under, if it is one.
    pub yes: String,
    /// `needs`: what a yes and a no would change, both optional (`yes` is the one above).
    pub no: String,
    /// `wait`: for whatever happens to any other pane (core/news.rs), after the event of
    /// this number, and when an agent that works has stalled.
    pub any: bool,
    pub since: u64,
    pub stall_ms: i64,
    /// `wait` with `any`: the second since 1970 at which it ends in any case.
    pub until: i64,
    /// `popup`: its size and place, in percent (`80x60`), and its title, which a `page` has too.
    pub size: String,
    pub at: String,
    pub title: String,
    /// The process that asked and those above it (proc::line), as the kernel knows them and not as the request says.
    #[serde(skip)]
    pub line: Vec<i32>,
    /// The pane which that is in (core/asks.rs), empty for a program outside of every pane, which counts as the host user.
    #[serde(skip)]
    pub from: String,
    /// What the asker says of itself, its PH_PANE. It counts only if nothing leads to a pane, `claims` is set then, and it gives
    /// less than to say nothing.
    pub says: String,
    #[serde(skip)]
    pub claims: bool,
    /// It is the keyboard of the host user: a client in a window of a terminal app (proc::window). The daemon finds that
    /// out itself (server.rs), and what the request says of it does not count.
    #[serde(skip)]
    pub hand: bool,
    /// The program that shows the window of a `ui` client, while macOS has not said yet who signed it (proc::signed).
    #[serde(skip)]
    pub window: i32,
    /// The plugin it came from (its PH_PLUGIN), empty for anything else.
    pub plugin: String,
    /// `newtab`, `split`, `move-pane`: he stays where he is, as if a pane had asked.
    pub no_focus: bool,
    /// Of a new session: `coordinator` or `worker`, or empty for what the one that starts it makes it (told.rs).
    /// `level`: one of these or `none`, for the `panes`, and the pane they work `under`.
    pub level: String,
    pub under: String,
    /// `newtab`, `split`: the session that is resumed there, which has the level that it had. `enter`: the one that asked.
    pub session: String,
    /// `newtab`, `split`, `popup`: variables for its program, beside those of the daemon.
    pub env: std::collections::BTreeMap<String, String>,
    /// `floor`, `enter`: what the Phactory Floor calls this answer (core/answers.rs), or empty.
    pub id: String,
    /// `wait`: text that ends the wait once it is on the pane's screen.
    pub text: String,
    /// `newtab`, `split`: the key of a temporary pane (temp.rs), and the pane
    /// it was started from.
    pub temporary: String,
    pub parent: String,
    /// `popup`, `newtab`, `split`: the file that comes when the pane is closed (notes.rs).
    pub notes: String,
    /// The same: he opened that page himself, by a click on a link in the pane that asks.
    pub click: bool,
    /// The client's protocol (PROTO); 0 from clients that do not say.
    pub v: u32,
    /// `ui`: the client's terminal is Ghostty and runs our shader.
    pub shader: bool,
    /// `ui`: it is Ghostty, but with the shader of another ph.
    pub other_shader: bool,
    /// `ui`: it is Ghostty, which shows pictures in place of characters (marks.rs).
    pub pictures: bool,
    /// `ui`: the client's terminal device, if that terminal is Ghostty: by it
    /// a click on a notification finds the window.
    pub tty: String,
    /// `ui`: what the status line shows first: a word and what it is about.
    pub hint: Option<(String, String)>,
    /// `ui-size` of a client: a cell in pixels, 0 if not known.
    pub cell_w: u32,
    pub cell_h: u32,
    /// `ui`: what the client's own terminal said about itself on attach.
    pub facts: Option<Facts>,
}

/// The owner's terminal's colours (`rrggbb`, empty if it did not say) and
/// cell size in pixels, asked once by the client on attach, so the daemon
/// can answer programs that ask the same questions.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Facts {
    pub fg: String,
    pub bg: String,
    pub cursor: String,
    /// Colours 0 to 15 of the palette.
    pub palette: Vec<String>,
    pub cell_w: u32,
    pub cell_h: u32,
}

impl Facts {
    pub fn is_empty(&self) -> bool {
        *self == Facts::default()
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Reply {
    pub ok: bool,
    /// The daemon's protocol, set on every reply as it is sent.
    pub v: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub err: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub id: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty", with = "b64")]
    pub data: Vec<u8>,
}

fn is_zero(v: &u32) -> bool {
    *v == 0
}

impl Reply {
    pub fn ok() -> Self {
        Reply { ok: true, ..Default::default() }
    }
    pub fn err(e: impl Into<String>) -> Self {
        Reply { err: e.into(), ..Default::default() }
    }
    pub fn text(t: String) -> Self {
        Reply { ok: true, text: t, ..Default::default() }
    }
}

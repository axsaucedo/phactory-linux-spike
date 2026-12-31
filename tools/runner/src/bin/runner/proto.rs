// The wire protocol as protocol.md states it: a frame is 1 type byte, a 4-byte
// big-endian length, then the payload. 'J' is a JSON request or reply.
// One request per connection, except "subscribe", which turns the connection
// into a stream of 'R' (redraw), 'O' (output) and 'E' (event) frames.
use ph_tools::b64_encode;
use serde::{Deserialize, Serialize, Serializer};
use std::io::{self, BufReader, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

fn zero(n: &i64) -> bool {
    *n == 0
}

fn base64<S: Serializer>(b: &[u8], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&b64_encode(b))
}

#[derive(Default, Serialize)]
pub struct Req<'a> {
    pub op: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub pane: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub name: &'a str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub argv: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", serialize_with = "base64")]
    pub data: Vec<u8>,
    #[serde(skip_serializing_if = "zero")]
    pub cols: i64,
    #[serde(skip_serializing_if = "zero")]
    pub rows: i64,
    #[serde(skip_serializing_if = "zero")]
    pub a: i64,
    #[serde(skip_serializing_if = "zero")]
    pub b: i64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub history: bool, // read
    #[serde(skip_serializing_if = "zero")]
    pub tab: i64, // move-pane, move-tab
    #[serde(skip_serializing_if = "zero")]
    pub to: i64, // move-tab
    #[serde(skip_serializing_if = "str::is_empty")]
    pub dir: &'a str, // move-pane
    #[serde(skip_serializing_if = "str::is_empty")]
    pub text: &'a str, // look
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub panes: Vec<String>, // hide, level
    #[serde(skip_serializing_if = "str::is_empty")]
    pub level: &'a str, // level
}

/// A request with only its op set: `Req { pane: "A", ..op("kill") }`.
pub fn op(op: &str) -> Req<'_> {
    Req { op, ..Default::default() }
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Reply {
    pub ok: bool,
    pub err: String,
    pub text: String,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct SPane {
    pub name: String,
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
    #[serde(rename = "box")]
    pub bx: (i64, i64, i64, i64), // x, y, w, h with its border and padding
    pub over: String,             // the pane that this page of `ph view` stands on, with the same box
    pub term_w: i64,
    pub term_h: i64,
    pub title: String,
    pub state: String,
    pub kind: String,
    pub unseen: bool,
    pub text: String,
    pub cursor: String,
    pub redraw: String,
    pub pid: i32,
    pub exit: String,
    pub mode: String,
    pub scroll: String, // rows back/rows of history while not live
    pub shown: String,  // the state as drawn
    pub cwd: String,
    pub msg: String,
    pub children: Vec<serde_json::Value>,
    pub session: String,
    pub level: String,
    #[serde(default)]
    pub temporary: String,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct STab {
    pub active: bool,
    pub mark: String,
    pub shown: String,
    pub name: String,
    pub zoom: String, // the pane floating over the tab
    pub full: bool,   // over the sidebar too
    pub hidden: bool,
    pub panes: Vec<SPane>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Snap {
    pub cols: i64,
    pub rows: i64,
    pub area: (i64, i64), // the first row of the panes, and the one after their last
    pub focus: String,
    pub looking: bool, // a client is attached and its window has focus
    pub clients: i64,
    pub subs: i64,
    pub waits: i64, // how many `ph wait` listen
    pub feeds: Vec<String>,
    pub asks: Vec<String>, // `A held`, `A dialog`, `A gone`
    pub unopened: Vec<SPane>, // the rows of feeds that nobody has gone to
    pub drops: i64,
    pub unhandled: i64,
    pub forced: i64,
    pub tabs: Vec<STab>,
    pub side: i64,               // the columns of the sidebar, left of the panes
    pub side_at: Option<String>, // the pane selected in it while it has the keys
    pub list_at: Option<String>, // the same in the overview's popup
    pub view: Option<String>,    // which list that popup has
    pub waiting: Vec<serde_json::Value>, // the rows of what waits for the owner
    pub popup: Option<SPane>, // floats over the tab in front, in no tab
}

/// A connection with one deadline for everything done on it, where the
/// standard library only has a timeout for each single read or write.
pub struct Conn {
    pub s: UnixStream,
    deadline: Option<Instant>,
}

impl Conn {
    pub fn dial(sock: &str) -> io::Result<Conn> {
        Ok(Conn { s: UnixStream::connect(sock)?, deadline: None })
    }

    // Setting a timeout fails on macOS once the other side has closed. That
    // is fine: such a socket never blocks.
    pub fn set_deadline(&mut self, t: Option<Duration>) {
        self.deadline = t.map(|t| Instant::now() + t);
        let _ = self.s.set_read_timeout(t);
        let _ = self.s.set_write_timeout(t);
    }

    fn left(&self) -> io::Result<Option<Duration>> {
        let left = self.deadline.map(|d| d.saturating_duration_since(Instant::now()));
        if left.is_some_and(|l| l.is_zero()) { Err(io::ErrorKind::TimedOut.into()) } else { Ok(left) }
    }
}

impl Read for Conn {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if let Some(left) = self.left()? {
            let _ = self.s.set_read_timeout(Some(left));
        }
        self.s.read(b)
    }
}

impl Write for Conn {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if let Some(left) = self.left()? {
            let _ = self.s.set_write_timeout(Some(left));
        }
        self.s.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn is_timeout(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock)
}

pub fn frame_bytes(t: u8, p: &[u8]) -> Vec<u8> {
    let mut b = vec![t];
    b.extend_from_slice(&(p.len() as u32).to_be_bytes());
    b.extend_from_slice(p);
    b
}

/// Refuses frames over 64 MiB.
pub fn read_frame(r: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut h = [0u8; 5];
    r.read_exact(&mut h)?;
    let n = u32::from_be_bytes([h[1], h[2], h[3], h[4]]) as usize;
    if n > 64 << 20 {
        return Err(io::Error::other(format!("frame of {n} bytes is over the limit")));
    }
    let mut p = vec![0; n];
    r.read_exact(&mut p)?;
    Ok((h[0], p))
}

/// Send one request and return the reply and the open connection.
pub fn call(sock: &str, req: &Req, timeout: Duration) -> io::Result<(Reply, BufReader<Conn>)> {
    let mut c = Conn::dial(sock)?;
    c.set_deadline(Some(timeout));
    c.write_all(&frame_bytes(b'J', &serde_json::to_vec(req)?))?;
    let mut br = BufReader::new(c);
    let (t, p) = read_frame(&mut br)?;
    let rep = serde_json::from_slice(&p).ok().filter(|_| t == b'J');
    let rep = rep.ok_or_else(|| io::Error::other(format!("bad reply frame {:?}", t as char)))?;
    br.get_mut().set_deadline(None);
    Ok((rep, br))
}

/// End a connection for good, whoever else still holds a handle on it.
pub fn hang_up(s: &UnixStream) {
    let _ = s.shutdown(Shutdown::Both);
}

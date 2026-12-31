// Wire format (protocol.md section 2): 1 byte type | 4 bytes length, big-endian | payload.
// Requests and replies are JSON in J frames; streams add O, E and R frames.
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

pub const MAX_FRAME: usize = 16 << 20;

pub fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(payload.len() + 5);
    v.push(kind);
    v.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    v.extend_from_slice(payload);
    v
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
    let mut buf = Vec::with_capacity(n.min(64 << 10));
    let mut chunk = [0u8; 64 << 10];
    while buf.len() < n {
        let want = (n - buf.len()).min(chunk.len());
        read_full(s, &mut chunk[..want], deadline)?;
        buf.extend_from_slice(&chunk[..want]);
    }
    Ok((kind, buf))
}

fn read_full(s: &mut UnixStream, mut b: &mut [u8], deadline: Instant) -> Result<(), ReadErr> {
    while !b.is_empty() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ReadErr::Gone);
        }
        s.set_read_timeout(Some(left.max(Duration::from_millis(1)))).map_err(|_| ReadErr::Gone)?;
        match s.read(b) {
            Ok(0) => return Err(ReadErr::Gone),
            Ok(n) => b = &mut b[n..],
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return Err(ReadErr::Gone),
        }
    }
    Ok(())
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
}

#[derive(Debug, Default, Serialize)]
pub struct Reply {
    pub ok: bool,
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

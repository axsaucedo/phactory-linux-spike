// Wire protocol: every frame is [u32 big-endian length][u8 kind][payload].
// Length counts kind + payload.
//   'J' JSON request, reply or event (UTF-8)
//   'O' pane output, daemon -> client: [u32 pane][bytes]
//   'I' pane input, client -> daemon:  [u32 pane][bytes]
use std::io::{self, Read, Write};

pub const SOCK_NAME: &str = ".r2-core-rust.sock";

pub fn sock_path() -> String {
    std::env::var("CORE_SOCK").unwrap_or_else(|_| format!("{}/{}", std::env::var("HOME").unwrap(), SOCK_NAME))
}

pub fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(payload.len() + 5);
    v.extend_from_slice(&((payload.len() + 1) as u32).to_be_bytes());
    v.push(kind);
    v.extend_from_slice(payload);
    v
}

pub fn pane_frame(kind: u8, pane: u32, data: &[u8]) -> Vec<u8> {
    let mut p = Vec::with_capacity(data.len() + 4);
    p.extend_from_slice(&pane.to_be_bytes());
    p.extend_from_slice(data);
    frame(kind, &p)
}

pub fn json_frame(v: &serde_json::Value) -> Vec<u8> {
    frame(b'J', v.to_string().as_bytes())
}

pub fn read_frame(r: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let n = u32::from_be_bytes(len) as usize;
    if n == 0 || n > 64 << 20 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "bad frame length"));
    }
    let mut buf = vec![0u8; n];
    r.read_exact(&mut buf)?;
    let kind = buf.remove(0);
    Ok((kind, buf))
}

pub fn split_pane(p: &[u8]) -> (u32, &[u8]) {
    (u32::from_be_bytes([p[0], p[1], p[2], p[3]]), &p[4..])
}

/// One-shot request: connect, send, read frames until the first JSON reply.
pub fn request(v: serde_json::Value) -> io::Result<serde_json::Value> {
    let mut s = std::os::unix::net::UnixStream::connect(sock_path())?;
    s.write_all(&json_frame(&v))?;
    loop {
        let (k, p) = read_frame(&mut s)?;
        if k == b'J' {
            return Ok(serde_json::from_slice(&p).unwrap_or(serde_json::Value::Null));
        }
    }
}

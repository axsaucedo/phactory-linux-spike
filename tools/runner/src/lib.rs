//! ph's test tools: `runner` runs the workflows and the battery, `phfake` is
//! the programs that stand in for agents and editors.
//!
//! This crate must never import or copy code from `ph` itself: no proto.rs, no
//! vt.rs, no path dependency on the root crate. It knows the daemon only as
//! docs/protocol.md describes it, through the socket and the binary, so that
//! one bug cannot hide in both the daemon and its tests.
//!
//! This file holds the few helpers both programs need.
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

/// Quote bytes in the form the workflows expect on the screen
/// (`got \x1b[13;2u`), since Rust's own {:?} writes \u{1b}.
pub fn quote(b: &[u8]) -> String {
    let mut out = String::from("\"");
    for chunk in b.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\x07' => out.push_str("\\a"),
                '\x08' => out.push_str("\\b"),
                '\x0c' => out.push_str("\\f"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\x0b' => out.push_str("\\v"),
                c if c < ' ' || c == '\x7f' => out.push_str(&format!("\\x{:02x}", c as u32)),
                c if printable(c) => out.push(c),
                c if (c as u32) < 0x10000 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push_str(&format!("\\U{:08x}", c as u32)),
            }
        }
        for x in chunk.invalid() {
            out.push_str(&format!("\\x{x:02x}"));
        }
    }
    out.push('"');
    out
}

/// The standard library knows which characters are printable but only says so
/// through its escaping. The leading letter keeps combining marks, which it
/// escapes at the start of a string only, as they are. It also escapes the
/// plain quote, so ASCII is answered here.
fn printable(c: char) -> bool {
    matches!(c, ' '..='~') || !format!("a{c}").escape_debug().any(|e| e == '\\')
}

/// Read the quoted string at the start of `s` (which begins with `"`): its
/// bytes, and how much of `s` it took. Escapes are C's plus \u and \U, so
/// `\x1b`, `\a` and `\u00e9` work.
pub fn unquote_prefix(s: &str) -> Result<(Vec<u8>, usize), String> {
    let bad = || "invalid syntax".to_string();
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 1;
    loop {
        let c = *b.get(i).ok_or_else(bad)?;
        i += 1;
        if c == b'"' {
            return Ok((out, i));
        }
        if c != b'\\' {
            out.push(c);
            continue;
        }
        let e = *b.get(i).ok_or_else(bad)?;
        i += 1;
        let number = |start: usize, len: usize, radix: u32| {
            let digits = s.get(start..start + len).filter(|d| d.chars().all(|c| c.is_digit(radix)));
            digits.and_then(|d| u32::from_str_radix(d, radix).ok()).ok_or_else(bad)
        };
        match e {
            b'a' => out.push(7),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'v' => out.push(11),
            b'\\' | b'"' => out.push(e),
            b'x' => {
                out.push(number(i, 2, 16)? as u8);
                i += 2;
            }
            b'0'..=b'7' => {
                let n = number(i - 1, 3, 8)?;
                i += 2;
                out.push(u8::try_from(n).map_err(|_| bad())?);
            }
            b'u' | b'U' => {
                let len = if e == b'u' { 4 } else { 8 };
                let c = char::from_u32(number(i, len, 16)?).ok_or_else(bad)?;
                i += len;
                out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
            }
            _ => return Err(bad()),
        }
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { B64[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

/// Decodes up to the first byte that is not base64 (padding included).
pub fn b64_decode(b: &[u8]) -> Vec<u8> {
    let (mut out, mut n, mut bits) = (Vec::new(), 0u32, 0);
    for v in b.iter().map_while(|c| B64.iter().position(|x| x == c)) {
        n = n << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8);
        }
    }
    out
}

/// A small seeded random source (splitmix64), so a fuzz run can be repeated.
pub struct Rng(pub u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    /// A number from 0 to n-1.
    pub fn intn(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

/// The number in `s`, or 0 if it is not one.
pub fn atoi(s: &str) -> i64 {
    s.parse().unwrap_or(0)
}

pub fn lossy(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

pub fn mkdir_all(dir: &str, mode: u32) {
    let _ = std::fs::DirBuilder::new().recursive(true).mode(mode).create(dir);
}

pub fn write_file(path: &str, b: &[u8], mode: u32) -> std::io::Result<()> {
    std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(mode).open(path)?.write_all(b)
}

// Pass-through client: one pane, raw bytes both ways. The outer terminal does the emulation.
// Detach: Ctrl-\ then d. Ctrl-\ Ctrl-\ sends a literal Ctrl-\.
use crate::proto::{self, json_frame, pane_frame};
use crate::pty;
use serde_json::json;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::channel;

pub enum In {
    Stdin(Vec<u8>),
    Sock(u8, Vec<u8>),
    Resize(u16, u16),
    Closed,
}

/// Leave the outer terminal as we found it: kitty keyboard, mouse, paste, focus, alt screen, cursor.
pub const RESTORE: &[u8] = b"\x1b[=0;1u\x1b[<10u\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1004l\x1b[?2004l\x1b[?2026l\x1b[?1049l\x1b[?25h\x1b[0m\r\n";

/// The prefix key Ctrl-\\: legacy 0x1c, or kitty-encoded CSI 92;5u (once the program inside turns
/// the kitty keyboard on, the outer terminal sends that). Returns its length at the start of d.
fn prefix_len(d: &[u8]) -> Option<usize> {
    if d.first() == Some(&0x1c) { return Some(1) }
    for p in [&b"\x1b[92;5u"[..], b"\x1b[92;5:1u"] { if d.starts_with(p) { return Some(p.len()) } }
    None
}

/// What a chunk of keyboard input means: bytes for the pane, and commands after the prefix.
pub enum Key { Bytes(Vec<u8>), Cmd(u8) }

/// Split input at the prefix key. `prefix` carries "prefix seen" across reads.
/// The key after the prefix becomes a Cmd (its kitty form CSI <code>u is decoded too);
/// prefix twice sends one literal Ctrl-\\.
pub fn keys(mut d: &[u8], prefix: &mut bool) -> Vec<Key> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    while !d.is_empty() {
        if *prefix {
            *prefix = false;
            if let Some(n) = prefix_len(d) { cur.push(0x1c); d = &d[n..]; continue }
            if d[0] == 0x1b && d.len() > 2 && d[1] == b'[' {
                let end = d.iter().position(|&b| b == b'u').unwrap_or(d.len() - 1);
                let code: u32 = std::str::from_utf8(&d[2..end]).ok().and_then(|x| x.split(';').next()?.parse().ok()).unwrap_or(0);
                out.push(Key::Bytes(std::mem::take(&mut cur)));
                out.push(Key::Cmd(code as u8));
                d = &d[end + 1..];
                continue;
            }
            out.push(Key::Bytes(std::mem::take(&mut cur)));
            out.push(Key::Cmd(d[0]));
            d = &d[1..];
            continue;
        }
        if let Some(n) = prefix_len(d) { *prefix = true; d = &d[n..]; continue }
        cur.push(d[0]);
        d = &d[1..];
    }
    out.push(Key::Bytes(cur));
    out.retain(|k| !matches!(k, Key::Bytes(b) if b.is_empty()));
    out
}

/// Drop terminal replies that the outer terminal sends because the stream we pass through
/// contains the program's queries. The daemon's libghostty-vt already answered them, so a
/// second answer would arrive as typed input. Returns the bytes to forward and the dropped count.
pub fn filter_replies(d: &[u8]) -> (Vec<u8>, usize) {
    let mut out = Vec::with_capacity(d.len());
    let mut i = 0;
    let mut dropped = 0;
    while i < d.len() {
        if d[i] == 0x1b && i + 1 < d.len() {
            let rest = &d[i..];
            let end = match rest[1] {
                b'[' => {
                    // CSI params final
                    let mut j = 2;
                    while j < rest.len() && (0x20..0x40).contains(&rest[j]) {
                        j += 1;
                    }
                    if j < rest.len() {
                        let params = &rest[2..j];
                        let fin = rest[j];
                        let reply = (fin == b'c' && (params.starts_with(b"?") || params.starts_with(b">") || params.starts_with(b"=")))
                            || (fin == b'y' && params.ends_with(b"$"))
                            || (fin == b'u' && params.starts_with(b"?"))
                            || (fin == b'R' && !params.starts_with(b"1;") && params.contains(&b';'))
                            || (fin == b'n' && params == b"0")
                            || (fin == b't' && (params.starts_with(b"4;") || params.starts_with(b"8;") || params.starts_with(b"6;")));
                        if reply { Some(j + 1) } else { None }
                    } else {
                        None
                    }
                }
                b']' | b'P' | b'_' => {
                    // OSC / DCS / APC reply, ends with BEL or ST
                    let mut j = 2;
                    let mut e = None;
                    while j < rest.len() {
                        if rest[j] == 0x07 { e = Some(j + 1); break }
                        if rest[j] == 0x1b && j + 1 < rest.len() && rest[j + 1] == b'\\' { e = Some(j + 2); break }
                        j += 1;
                    }
                    e
                }
                _ => None,
            };
            if let Some(n) = end {
                dropped += n;
                i += n;
                continue;
            }
        }
        out.push(d[i]);
        i += 1;
    }
    (out, dropped)
}

pub fn spawn_io(sock: &UnixStream) -> std::sync::mpsc::Receiver<In> {
    let (tx, rx) = channel();
    let t1 = tx.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            match std::io::stdin().read(&mut buf) {
                Ok(0) | Err(_) => { let _ = t1.send(In::Closed); return }
                Ok(n) => { let _ = t1.send(In::Stdin(buf[..n].to_vec())); }
            }
        }
    });
    let mut s = sock.try_clone().unwrap();
    let t2 = tx.clone();
    std::thread::spawn(move || {
        while let Ok((k, p)) = proto::read_frame(&mut s) {
            if t2.send(In::Sock(k, p)).is_err() { return }
        }
        let _ = t2.send(In::Closed);
    });
    // SIGWINCH by polling: simpler than a signal handler for a spike.
    std::thread::spawn(move || {
        let mut last = pty::term_size(0);
        loop {
            std::thread::sleep(std::time::Duration::from_millis(200));
            let now = pty::term_size(0);
            if now != last {
                last = now;
                if tx.send(In::Resize(now.0, now.1)).is_err() { return }
            }
        }
    });
    rx
}

pub fn run(pane: u32, filter: bool) {
    let mut sock = UnixStream::connect(proto::sock_path()).expect("connect");
    let (cols, rows) = pty::term_size(0);
    let saved = pty::raw_mode();
    let mut out = std::io::stdout().lock();
    // Full reset of the outer terminal, then the daemon's redraw.
    let _ = out.write_all(b"\x1bc");
    sock.write_all(&json_frame(&json!({"op":"subscribe","pane":pane,"cols":cols,"rows":rows}))).unwrap();
    let rx = spawn_io(&sock);
    let mut prefix = false;
    let mut dropped = 0usize;
    let mut why = "closed";
    'ev: for ev in rx {
        match ev {
            In::Sock(b'O', p) => {
                let (_, d) = proto::split_pane(&p);
                let _ = out.write_all(d);
                let _ = out.flush();
            }
            In::Sock(b'J', p) => {
                let v: serde_json::Value = serde_json::from_slice(&p).unwrap_or_default();
                if v["ok"] == false { why = "error"; eprintln!("{v}"); break }
            }
            In::Sock(..) => {}
            In::Stdin(d) => {
                let (d, n) = if filter { filter_replies(&d) } else { (d, 0) };
                dropped += n;
                for k in keys(&d, &mut prefix) {
                    match k {
                        Key::Cmd(b'd') => { why = "detached"; break 'ev }
                        Key::Cmd(_) => {}
                        Key::Bytes(b) => { let _ = sock.write_all(&pane_frame(b'I', pane, &b)); }
                    }
                }
            }
            In::Resize(c, r) => {
                let _ = sock.write_all(&json_frame(&json!({"op":"resize","pane":pane,"cols":c,"rows":r})));
            }
            In::Closed => break,
        }
    }
    let _ = out.write_all(RESTORE);
    let _ = out.flush();
    pty::restore(&saved);
    eprintln!("[core-rust] {why} from pane {pane}; dropped {dropped} reply bytes from the outer terminal");
}

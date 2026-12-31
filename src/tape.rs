// Only in the program for quick checks (tools/fast): what the program of a pane draws, what it is sent and which hooks it calls, written down
// for phfake to play it again (phfake play). With PH_TAPES, a folder: a file for each pane, a line of JSON for each piece.
use std::collections::BTreeMap;
use std::io::Write;
use std::os::fd::RawFd;
use std::sync::Mutex;

static NAMES: Mutex<BTreeMap<RawFd, String>> = Mutex::new(BTreeMap::new());

/// A pane begins, whose program has this terminal.
pub fn begin(fd: RawFd, pane: &str, cols: u16, rows: u16) {
    NAMES.lock().unwrap_or_else(|e| e.into_inner()).insert(fd, pane.into());
    add(pane, "size", format!("{cols}x{rows}").as_bytes());
}

pub fn sent(fd: RawFd, b: &[u8]) {
    if let Some(pane) = NAMES.lock().unwrap_or_else(|e| e.into_inner()).get(&fd) {
        add(pane, "in", b);
    }
}

pub fn add(pane: &str, kind: &str, b: &[u8]) {
    let Ok(dir) = std::env::var("PH_TAPES") else { return };
    use base64::Engine;
    let line = serde_json::json!([kind, base64::engine::general_purpose::STANDARD.encode(b)]);
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/{pane}.tape")).and_then(|mut f| writeln!(f, "{line}"));
}

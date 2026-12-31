// The first start of the phantom: a card that says what it is and what it costs, before any model runs, and what a phantom that
// nobody has met is asked then. It holds nothing up: all else of ph is there meanwhile. Not here: each later start, which goes on with the talk (lead.rs).
use super::{NOTES, auth, dir, file, model};
use crate::quick::{Raw, out, size};
use crate::{client, index, temp};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// The first line of what a new phantom is asked. The log of the phantom knows it by this line (log.rs).
pub const MEET: &str = "We have not met. In at most 8 lines: who you are and what you do for me, in two sentences. Then the projects below that I worked in lately, by name. Then one offer: to look after one of them, by starting a session there that reads it and stops at a plan. Start nothing before I say yes.";
/// So long the first question waits for the index, which reads all past sessions when it is made. Without it the phantom asks.
const PATIENCE: Duration = Duration::from_secs(20);

const NO_CLAUDE: &str = "It needs Claude Code, which is not installed here. The rest of ph works without it.";
const NO_LOGIN: &str = "Claude Code is not logged in: run `claude auth login` in another tab first.";

/// Whether somebody has talked with a phantom in this folder: its hook has noted a talk, or a note has a line in it. The notes of
/// a new one have none, in every version of ph.
pub fn met() -> bool {
    !file(".transcript").trim().is_empty() || NOTES.iter().map(|n| n.0).chain(["rules.md"]).any(|name| file(name).lines().any(|l| l.starts_with("- ")))
}

/// The folders that they worked in lately, looked up behind the card.
pub fn folders() -> Receiver<Vec<String>> {
    let (to, from) = channel();
    std::thread::spawn(move || to.send(lately()));
    from
}

/// Up to five, the latest first: the name, where and when, and nothing that was said there.
fn lately() -> Vec<String> {
    let index = index::update(true).unwrap_or_else(|_| index::load());
    let mut last: BTreeMap<&str, i64> = BTreeMap::new();
    for s in index.sessions.iter().filter(|s| s.held && !s.prompts.is_empty() && s.note.temporary.is_empty() && !s.note.discarded) {
        let at = last.entry(&s.project).or_default();
        *at = s.changed.max(*at);
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let mut all: Vec<(&str, i64)> = last.into_iter().filter(|(p, _)| *p != home && *p != dir() && Path::new(p).is_dir()).collect();
    all.sort_by_key(|(_, at)| -at);
    all.iter().take(5).map(|(p, at)| client::one_line(&format!("- {}: {p}, last on {}", p.rsplit('/').next().unwrap_or(p), temp::clock_at(*at, c"%Y-%m-%d", false)))).collect()
}

pub fn question(folders: &Receiver<Vec<String>>) -> String {
    let all = folders.recv_timeout(PATIENCE).unwrap_or_default();
    format!("{MEET}\n\n{}", if all.is_empty() { "Ask me which folder I work in.".into() } else { all.join("\n") })
}

/// Shows the card until they decide. Whether the phantom is to start: else they turned it off, or the terminal is gone.
/// It sleeps until a key or a new size comes.
pub fn card() -> bool {
    let sizes = client::wakes(&[libc::SIGWINCH]);
    let _raw = Raw::enter();
    let (mut wrong, mut pasting) = (if installed() { String::new() } else { NO_CLAUDE.into() }, false);
    loop {
        draw(&wrong);
        let mut on = [0, sizes].map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
        let mut b = [0u8; 4096];
        // SAFETY: poll and read on fds that are open, into locals of the size given.
        let n = unsafe {
            libc::poll(on.as_mut_ptr(), 2, -1);
            if on[1].revents != 0 {
                libc::read(sizes, b.as_mut_ptr().cast(), b.len());
            }
            if on[0].revents == 0 {
                continue;
            }
            libc::read(0, b.as_mut_ptr().cast(), b.len())
        };
        if n <= 0 {
            return false;
        }
        // What is pasted here was meant for somebody else, and may come in pieces.
        let b = &b[..n as usize];
        let has = |mark: &[u8]| b.windows(mark.len()).any(|w| w == mark);
        pasting |= has(b"\x1b[200~");
        if pasting {
            pasting = !has(b"\x1b[201~");
            continue;
        }
        match b[0] {
            b'\r' | b'\n' if !installed() => wrong = NO_CLAUDE.into(),
            b'\r' | b'\n' if auth(Command::new("claude")).is_some_and(|a| a.1) => wrong = NO_LOGIN.into(),
            b'\r' | b'\n' => return true,
            b'n' => match client::ask(json!({"op": "set", "argv": ["phantom=off"]})) {
                Ok(_) => return false,
                Err(e) => wrong = e,
            },
            _ => {}
        }
    }
}

fn installed() -> bool {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(|d| d.join("claude").is_file())
}

fn draw(wrong: &str) {
    let home = std::env::var("HOME").unwrap_or_default();
    let folder = dir().strip_prefix(&home).filter(|_| !home.is_empty()).map_or(dir(), |d| format!("~{d}"));
    let wide = size().0.min(100);
    let mut text = vec!["This is the phantom: one session that looks after all your others.".into(), "Tell it what you want done. It starts the sessions, follows them, and tells you what needs you.".into(), String::new()];
    if wrong != NO_CLAUDE {
        text.push(format!("It is Claude Code on your own plan, with the model {}.", model()));
        text.push("(another one: ph set model=ID)".into());
        text.push("Its first question names up to five folders that you worked in lately, so their names go to the maker of the model.".into());
        text.push(format!("Claude Code will ask once whether you trust {folder}, where it keeps its notes."));
    }
    if !wrong.is_empty() {
        text.push(wrong.into());
    }
    text.push(String::new());
    let mut lines: Vec<String> = text.iter().flat_map(|t| wrap(t, wide)).collect();
    for (key, what) in [("Enter", if wrong.is_empty() { "start it" } else { "look again" }), ("n", "use ph without it (ph set phantom=claude brings it back)")] {
        lines.extend(wrap(what, wide.saturating_sub(7)).iter().enumerate().map(|(i, l)| format!("\x1b[1m{:<7}\x1b[0m{l}", if i == 0 { key } else { "" })));
    }
    out(format!("\x1b[?25l\x1b[2J\x1b[H{}", lines.join("\r\n")).as_bytes());
}

/// Lines of at most `wide` characters, broken between words. An empty text is an empty line.
fn wrap(text: &str, wide: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in text.split(' ') {
        let line = out.last_mut().expect("never empty");
        if line.is_empty() {
            line.push_str(word);
        } else if line.chars().count() + 1 + word.chars().count() <= wide {
            *line += &format!(" {word}");
        } else {
            out.push(word.into());
        }
    }
    out
}

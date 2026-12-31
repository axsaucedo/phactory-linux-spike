// The times at which the phantom is to be woken, a line each in its tasks.md. Not here: who looks
// whether one has come (wait.rs).
use super::{dir, file};
use crate::auto;
use std::fs;

fn put(file: &str, text: &str) -> Result<(), String> {
    let path = format!("{}/{file}", dir());
    fs::write(format!("{path}.tmp"), text).and_then(|_| fs::rename(format!("{path}.tmp"), &path)).map_err(|e| format!("cannot write {path}: {e}"))
}

/// Under this in tasks.md stands when the phantom is to be woken, his local time, and what for:
/// `- 2026-12-27 07:30 the plan limit ends`. The file is the alarm, so it outlives a restart.
const WAKE: &str = "\n## Wake\n";
const AT: &std::ffi::CStr = c"%Y-%m-%d %H:%M";

/// The next of them, and its line.
fn wake() -> Option<(i64, String)> {
    let all = format!("\n{}\n", file("tasks.md"));
    let of = |l: &str| Some((auto::until(l.strip_prefix("- ")?.get(..16)?).ok()?, l.to_string()));
    all.split_once(WAKE)?.1.lines().take_while(|l| !l.starts_with("## ")).filter_map(of).min()
}

/// The one whose time has come, also while it did not run: its line goes, and only then it rings.
pub fn rings() -> Option<String> {
    let (t, line) = wake().filter(|w| w.0 <= auto::now())?;
    let all = format!("\n{}", file("tasks.md"));
    let from = all.find(WAKE)?;
    let at = from + all[from..].find(&format!("\n{line}"))?;
    put("tasks.md", &format!("{}{}", &all[..at], &all[at + 1 + line.len()..])[1..]).ok()?;
    let late = auto::now() - t > 120;
    Some(format!("{}: {}", if late { format!("it was to wake at {}", auto::stamp(t, AT)) } else { format!("it is {}", auto::clock(t)) }, line[18..].trim()))
}

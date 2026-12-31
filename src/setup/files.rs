// What ph setup does to files, once for all its pieces. A piece only says what a file is to
// say (`Change`); how that is shown before and after, that a file of his is copied first, and
// how it is given back are here. So a new piece behaves as the others do. Not here: what
// belongs in which file (ghostty.rs, zshrc.rs, agents.rs).
use crate::client;
use crate::notify;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub const COMMENT: &str = "# Added by `ph setup`. `ph setup --undo` takes it out again.";

pub enum Change {
    /// A file that is ph's alone, and what it is to say.
    Ours(String, String),
    /// A file of his, and what it is to say.
    His(String, String),
    Delete(String),
    /// A setting, as `ph set` takes it.
    Set(&'static str),
}
use Change::*;

/// The change of a file of his from `text` to `new`, if there is one.
pub fn his(file: &str, text: &str, new: String) -> Option<Change> {
    (new != text).then(|| His(file.into(), new))
}

pub fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

/// A folder that a variable names, or this one.
pub fn folder(var: &str, default: String) -> String {
    std::env::var(var).ok().filter(|d| !d.is_empty()).unwrap_or(default)
}

pub fn ours(name: &str) -> String {
    format!("{}/{name}", client::dir())
}

/// A path as he would write it, with `~` for his home folder.
pub fn short(path: &str) -> String {
    let home = home();
    path.strip_prefix(&home).filter(|r| !home.is_empty() && r.starts_with('/')).map_or(path.into(), |r| format!("~{r}"))
}

/// A path to show, with where it really is when a symlink leads there.
pub fn told(path: &str) -> String {
    match fs::canonicalize(path) {
        Ok(real) if fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink()) => format!("{}\n  (a link to {})", short(path), real.display()),
        _ => short(path),
    }
}

/// A file of his, empty if there is none. A link that leads nowhere is an error.
pub fn read(path: &str) -> Result<String, String> {
    if fs::symlink_metadata(path).is_err() {
        return Ok(String::new());
    }
    fs::read_to_string(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => format!("{} is a link that leads nowhere", short(path)),
        _ => format!("cannot read {}: {e}", short(path)),
    })
}

/// Write a file whole or not at all, through a symlink to the file it leads
/// to, with the permissions it had.
pub fn write(path: &str, text: &str) -> Result<(), String> {
    let real = match fs::canonicalize(path) {
        Ok(p) => p,
        Err(_) if fs::symlink_metadata(path).is_ok() => return Err(format!("{} is a link that leads nowhere", short(path))),
        Err(_) => path.into(),
    };
    let tmp = real.with_file_name(format!(".ph-config-{}", std::process::id()));
    let put = || {
        fs::create_dir_all(real.parent().unwrap_or(Path::new("/")))?;
        fs::write(&tmp, text)?;
        if let Ok(m) = fs::metadata(&real) {
            fs::set_permissions(&tmp, m.permissions())?;
        }
        fs::rename(&tmp, &real)
    };
    put().map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("cannot write {}: {e}", short(path))
    })
}

/// Where the copy of a file of his is, as it was before ph changed it: beside it, where he
/// finds it without ph, and beside the link if it is one, not in the repository that has his configs.
fn copy_of(path: &str) -> String {
    format!("{path}.before-ph")
}

/// A copy of a file of his as it is now, with the date in its name, so that no older one is written over. It is read again
/// and compared.
fn dated_copy(path: &str) -> Result<String, String> {
    let e = |e: std::io::Error| format!("not changed: cannot make a copy of {} first: {e}", short(path));
    let now = std::process::Command::new("date").arg("+%Y-%m-%d-%H%M%S").output().map_err(e)?;
    let base = format!("{path}.before-ph-{}", String::from_utf8_lossy(&now.stdout).trim());
    let copy = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") }).find(|c| fs::symlink_metadata(c).is_err()).unwrap_or(base);
    fs::copy(path, &copy).map_err(e)?;
    if fs::read(path).map_err(e)? != fs::read(&copy).map_err(e)? {
        return Err(format!("not changed: the copy {} is not the same as {}", short(&copy), short(path)));
    }
    Ok(copy)
}

/// Change a file of his. The first time a copy of it is made, and never written over.
/// Says where that is. None of a file that has something of ph in it already: that is not
/// as it was before, and ph may have made it. But the settings of an agent get a copy each time: they decide what it may do.
fn change(path: &str, text: &str) -> Result<String, String> {
    let copy = copy_of(path);
    let had = fs::symlink_metadata(&copy).is_ok();
    let now = read(path)?;
    let first = !had && fs::metadata(path).is_ok() && !["Added by `ph ", "ph hook"].iter().any(|m| now.contains(m));
    if first {
        fs::copy(path, &copy).map_err(|e| {
            let _ = fs::remove_file(&copy);
            format!("not changed: cannot make a copy of {} first: {e}", short(path))
        })?;
    }
    let dated = if !first && path.ends_with("settings.json") && fs::metadata(path).is_ok() { Some(dated_copy(path)?) } else { None };
    write(path, text)?;
    let locked = if fs::metadata(path).is_ok_and(|m| m.permissions().readonly()) { "it is read-only, and was changed all the same\n" } else { "" };
    if let Some(copy) = dated {
        return Ok(format!("{locked}a copy of it as it was: {}\n\n", short(&copy)));
    }
    Ok(locked.to_string() + &match (first, had) {
        (true, _) => format!("a copy of it as it was: {}\n\n", short(&copy)),
        // From an earlier piece, an earlier setup or himself: ph cannot tell what is in it.
        (_, true) => format!("no new copy of it: there is one from before, which stays: {}\n\n", short(&copy)),
        _ => String::new(),
    })
}

pub fn delete(path: &str) -> Result<String, String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(format!("deleted {}\n", short(path))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("cannot delete {}: {e}", short(path))),
    }
}

/// What a change is called and the lines it is about, `would` it be done or was it.
fn shown(c: &Change, would: bool) -> (String, String) {
    let (file, text) = match c {
        Ours(f, _) => return (format!("{} {}", if would { "write" } else { "wrote" }, short(f)), String::new()),
        Delete(f) => return (format!("{} {}", if would { "delete" } else { "deleted" }, short(f)), String::new()),
        Set(s) => return (format!("{} ph set {s}", if would { "run" } else { "ran" }), String::new()),
        His(f, t) => (f, t),
    };
    let old = read(file).unwrap_or_default();
    let (a, b) = (lines(file, &old), lines(file, text));
    let all = diff(&a, &b);
    let (adds, takes) = (all.iter().any(|l| l.0 == '+'), all.iter().any(|l| l.0 == '-'));
    let does = match (adds, takes) {
        (true, false) if b.starts_with(&a) => ["add to the end of", "added to the end of"],
        (true, false) => ["add to", "added to"],
        (false, true) => ["take out of", "took out of"],
        _ => ["change in", "changed in"],
    };
    let line = |(sign, l): &(char, &String)| match (l.is_empty(), adds && takes) {
        (true, _) => "\n".into(),
        (_, true) => format!("  {sign} {l}\n"),
        _ => format!("  {l}\n"),
    };
    let body = all.iter().skip_while(|l| l.1.is_empty()).map(line).collect();
    (format!("{} {}", does[!would as usize], told(file)), body)
}

/// The lines of a file as they are compared. JSON is written anew by whoever changes it, so
/// there it is what it says that counts, and not how it is laid out.
fn lines(file: &str, text: &str) -> Vec<String> {
    match serde_json::from_str::<Value>(text) {
        Ok(v) if file.ends_with(".json") => format!("{v:#}").lines().map(|l| l.trim_end_matches(',').into()).collect(),
        _ => text.lines().map(String::from).collect(),
    }
}

/// The lines that go (`-`) and that come (`+`), in their order.
fn diff<'a>(a: &'a [String], b: &'a [String]) -> Vec<(char, &'a String)> {
    let same = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[same..], &b[same..]);
    let same = a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[..a.len() - same], &b[..b.len() - same]);
    // How many lines the rest of both has in common, from each line on.
    let mut common = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i][j] = if a[i] == b[j] { common[i + 1][j + 1] + 1 } else { common[i + 1][j].max(common[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut all) = (0, 0, Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
        } else if i == a.len() || (j < b.len() && common[i][j + 1] > common[i + 1][j]) {
            all.push(('+', &b[j]));
            j += 1;
        } else {
            all.push(('-', &a[i]));
            i += 1;
        }
    }
    all
}

/// What the changes would do, for the question. The same lines in several files are shown once.
pub fn plan(all: &[Change]) -> String {
    let mut out: Vec<(String, String)> = Vec::new();
    for (what, body) in all.iter().map(|c| shown(c, true)) {
        match out.last_mut() {
            Some(last) if last.1 == body && !body.is_empty() => last.0 += &format!("\nand {what}"),
            _ => out.push((what, body)),
        }
    }
    out.into_iter().map(|(what, body)| said(&what, &body)).collect()
}

fn said(what: &str, body: &str) -> String {
    if body.is_empty() { format!("{what}\n") } else { format!("{what}:\n\n{body}\n") }
}

/// Make the changes and say each. With `copy` a file of his is copied before its first one; to
/// take a piece out needs none.
pub fn carry(all: &[Change], copy: bool) -> Result<String, String> {
    let mut out = String::new();
    for c in all {
        let (what, body) = shown(c, false);
        let done = match c {
            // Two of his files may be links to one.
            His(f, t) if read(f).is_ok_and(|now| now == *t) => continue,
            Delete(f) if fs::symlink_metadata(f).is_err() => continue,
            Ours(f, t) => write(f, t).map(|_| String::new()),
            His(f, t) if copy => change(f, t),
            His(f, t) => write(f, t).map(|_| String::new()),
            Delete(f) => delete(f).map(|_| String::new()),
            Set(s) => notify::cli::change(s).map(|_| String::new()),
        };
        match done {
            Ok(note) => out += &(said(&what, &body) + &note),
            Err(e) => return Err(out + &e),
        }
    }
    Ok(out)
}

/// After an undo: `was` is what the file said before it. A copy that is no longer needed
/// goes, and so does a file that is there only because ph made it.
pub fn tidy(file: &str, was: &str, whole: bool) -> Result<String, String> {
    let (now, copy) = (read(file)?, copy_of(file));
    // Settings that ph made, or that were empty, are left with this.
    let blank = |t: &str| t.trim().is_empty() || (whole && t.trim() == "{}");
    if fs::symlink_metadata(&copy).is_ok() {
        let first = read(&copy)?;
        // Settings that say the same get the layout back that they had.
        let json = |t: &str| serde_json::from_str::<Value>(t).ok();
        let same = now == first || (file.ends_with(".json") && json(&now).is_some() && json(&now) == json(&first));
        if !(same || blank(&now) && first.trim().is_empty()) {
            return Ok(if whole { format!("{} has changes of your own since ph setup, so the copy from before stays: {}\n", short(file), short(&copy)) } else { String::new() });
        }
        if now != first || fs::metadata(file).is_err() {
            write(file, &first)?;
        }
        return delete(&copy);
    }
    if now == was || !blank(&now) || !fs::symlink_metadata(file).is_ok_and(|m| m.is_file()) {
        return Ok(String::new());
    }
    let said = delete(file)?;
    if let Some(dir) = file.strip_suffix("/ghostty/config") {
        // Only if they are empty.
        let _ = fs::remove_dir(format!("{dir}/ghostty")).and_then(|_| fs::remove_dir(dir));
    }
    Ok(said)
}

/// Change the lines of `text`. A file that ended without a newline ends
/// without one after it too: by that alone it can be given back as it was.
pub fn edit(text: &str, change: impl FnOnce(&mut Vec<String>)) -> String {
    // Not lines(), which would drop the \r of a file that has them.
    let whole = text.strip_suffix('\n').unwrap_or(text);
    let mut lines: Vec<String> = if text.is_empty() { Vec::new() } else { whole.split('\n').map(str::to_string).collect() };
    change(&mut lines);
    let end = if lines.is_empty() || !(text.is_empty() || text.ends_with('\n')) { "" } else { "\n" };
    lines.join("\n") + end
}

/// `text` with our comment and `line` at its end.
pub fn with_line(text: &str, line: &str) -> String {
    edit(text, |lines| lines.extend([COMMENT.into(), line.into()]))
}

/// `text` without them. A line with no comment of ours above it is his own.
pub fn without_line(text: &str, line: &str) -> String {
    edit(text, |lines| {
        if let Some(i) = lines.windows(2).position(|w| w[0] == COMMENT && w[1] == line) {
            lines.drain(i..i + 2);
        }
    })
}

pub fn comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

/// The words of a line of shell, without quotes, as paths from his home.
pub fn words(line: &str) -> impl Iterator<Item = String> {
    line.split(|c: char| c.is_whitespace() || "\"';()".contains(c)).map(|w| ["~/", "$HOME/", "${HOME}/"].iter().find_map(|h| w.strip_prefix(h)).map_or(w.into(), |r| format!("{}/{r}", home())))
}

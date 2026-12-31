// Temporary work: a session in a folder of its own that is discarded when it is
// closed, unless the owner moves it somewhere. How a quick prompt or a quick
// shell is started, moving the folder, holding what was discarded for a day, and
// the notes on sessions that no transcript has. Not here: the box he types in
// (quick.rs), and which pane is temporary and when it is closed (core/temp.rs).
use crate::agents;
use crate::client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

/// How long what was discarded can be had back, in seconds. Then it is deleted.
pub const HELD: i64 = 24 * 3600;

// ---- notes ----

/// What ph knows of a session and its agent does not. In a file of its own,
/// since the index is made again from the transcripts whenever it is gone.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Note {
    /// The key of its folder and prompt while it is temporary, else empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub temporary: String,
    /// It was temporary and its pane was closed: the finder hides it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub discarded: bool,
    /// What it was called when it was kept.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Where its own folder went when it was kept.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub folder: String,
    /// The session whose pane it was started from.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub parent: String,
    /// The level of the pane it ran in, and the pane it worked under (told.rs), for when it is opened again.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub level: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub under: String,
}

impl Note {
    pub fn keep(&mut self, name: &str, folder: &str) {
        *self = Note { name: name.into(), folder: folder.into(), temporary: String::new(), discarded: false, ..std::mem::take(self) };
    }
}

pub type Notes = BTreeMap<String, Note>;

fn file(dir: &str) -> String {
    format!("{dir}/sessions.json")
}

fn read(dir: &str) -> Result<Notes, String> {
    match fs::read(file(dir)) {
        Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("cannot read {}: {e}", file(dir))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Notes::new()),
        Err(e) => Err(format!("cannot read {}: {e}", file(dir))),
    }
}

/// By session id. Empty if there are none or they cannot be read.
pub fn notes(dir: &str) -> Notes {
    read(dir).unwrap_or_default()
}

/// Change the notes. The daemon and the `ph` commands both do, so one waits for
/// the other. A file that cannot be read is left alone.
pub fn note(dir: &str, change: impl FnOnce(&mut Notes)) -> Result<(), String> {
    let err = |e: std::io::Error| format!("cannot write {}: {e}", file(dir));
    let lock = fs::OpenOptions::new().create(true).append(true).mode(0o600).open(format!("{dir}/sessions.lock")).map_err(err)?;
    // SAFETY: flock on a file we hold open; the lock ends with it.
    unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) };
    let was = read(dir)?;
    let mut now = was.clone();
    change(&mut now);
    if now == was {
        return Ok(());
    }
    let tmp = format!("{}.tmp", file(dir));
    let mut f = fs::OpenOptions::new().create(true).write(true).truncate(true).mode(0o600).open(&tmp).map_err(err)?;
    f.write_all(&serde_json::to_vec_pretty(&now).unwrap_or_default()).and_then(|_| fs::rename(&tmp, file(dir))).map_err(err)
}

// ---- its folder ----

/// Where the folders of temporary sessions are. Nothing outside of it is ever
/// removed.
pub fn root(dir: &str) -> String {
    format!("{}/tmp", fs::canonicalize(dir).map_or(dir.into(), |d| d.to_string_lossy().into_owned()))
}

/// Everything about one temporary piece of work goes by its key, the name of
/// its folder in `root`: the day and the first words of the prompt.
pub fn folder(dir: &str, key: &str) -> String {
    format!("{}/{key}", root(dir))
}

/// Where one that was discarded is held.
fn held(dir: &str, key: &str) -> String {
    format!("{}/held/{key}", root(dir).strip_suffix("/tmp").unwrap_or(dir))
}

fn prompt_file(dir: &str, key: &str) -> String {
    format!("{}.prompt", folder(dir, key))
}

/// The key without its day: what it is called.
pub fn name(key: &str) -> &str {
    key.get(11..).filter(|n| !n.is_empty()).unwrap_or(key)
}

/// One name in `root` and not a way out of it.
fn sound(key: &str) -> bool {
    !key.is_empty() && !key.contains('/') && !key.starts_with('.')
}

/// The first words of a prompt, as the name of a folder.
fn slug(prompt: &str) -> String {
    let mut out = String::new();
    for w in prompt.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).take(6) {
        if !out.is_empty() && out.chars().count() + w.chars().count() > 32 {
            break;
        }
        out += if out.is_empty() { "" } else { "-" };
        out.extend(w.chars().take(32).flat_map(char::to_lowercase));
    }
    if out.is_empty() { "quick".into() } else { out }
}

fn today() -> String {
    clock(c"%Y-%m-%d", false)
}

/// The time now, here or in UTC, in strftime's format.
pub fn clock(format: &std::ffi::CStr, utc: bool) -> String {
    // SAFETY: with no place to put it, time only answers.
    clock_at(unsafe { libc::time(std::ptr::null_mut()) }, format, utc)
}

/// The same for a second since 1970.
pub fn clock_at(t: i64, format: &std::ffi::CStr, utc: bool) -> String {
    let mut buf = [0u8; 64];
    // SAFETY: localtime_r and gmtime_r fill a tm we own, strftime writes at most the size.
    let n = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if utc { libc::gmtime_r(&t, &mut tm) } else { libc::localtime_r(&t, &mut tm) };
        libc::strftime(buf.as_mut_ptr().cast(), buf.len(), format.as_ptr(), &tm)
    };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// What is in a folder: how many files, and when last something changed.
/// Finder's own notes do not count. It stops counting at 1000.
pub fn contents(folder: &str) -> (usize, i64) {
    use std::os::unix::fs::MetadataExt;
    let (mut n, mut last, mut dirs) = (0, 0, vec![folder.to_string()]);
    while let Some(d) = dirs.pop() {
        last = last.max(fs::symlink_metadata(&d).map_or(0, |m| m.mtime()));
        for e in fs::read_dir(&d).into_iter().flatten().flatten().filter(|e| e.file_name() != ".DS_Store") {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                dirs.push(e.path().to_string_lossy().into_owned());
            } else {
                n += 1;
                last = last.max(e.metadata().map_or(0, |m| m.mtime()));
            }
            if n >= 1000 {
                return (n, last);
            }
        }
    }
    (n, last)
}

/// Take away what belongs to one key, if there is no file in its folder.
pub fn remove(dir: &str, key: &str) -> Result<(), String> {
    if !sound(key) {
        return Err(format!("not the name of a temporary folder: {key:?}"));
    }
    let _ = fs::remove_file(prompt_file(dir, key));
    let f = folder(dir, key);
    if fs::symlink_metadata(&f).is_ok_and(|m| m.is_symlink()) {
        return Ok(()); // it was moved, and this only leads there
    }
    remove_empty(Path::new(&f)).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(format!("cannot remove {f}: {e}")) })
}

/// Take away what is of no more use beside the folders: links to kept folders
/// that are gone, and prompts from before `then`, which were read long ago.
fn sweep(dir: &str, then: i64) {
    for e in fs::read_dir(root(dir)).into_iter().flatten().flatten() {
        let old = || contents(&e.path().to_string_lossy()).1 <= then;
        let dead = e.file_type().is_ok_and(|t| t.is_symlink()) && !e.path().exists();
        let alone = e.path().extension().is_some_and(|x| x == "prompt") && !e.path().with_extension("").exists();
        if dead || (alone && old()) {
            let _ = fs::remove_file(e.path());
        }
    }
}

pub fn count(files: usize) -> String {
    match files {
        1 => "1 file".into(),
        1000.. => "over 1000 files".into(),
        n => format!("{n} files"),
    }
}

// ---- discarding ----

/// What was discarded, and what it takes to have it back. The folder is beside
/// this note as `files`, and what the agents kept as 0, 1, ...
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Held {
    pub key: String,
    /// When it was discarded, in seconds since 1970.
    pub at: i64,
    pub sessions: Vec<agents::Session>,
    /// Where 0, 1, ... were.
    pub records: Vec<String>,
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Discard: its folder and what its agents kept of its sessions go aside, so
/// that no finder shows them, ours or the agents' own.
pub fn hold(dir: &str, key: &str, sessions: Vec<agents::Session>) -> Result<(), String> {
    if !sound(key) {
        return Err(format!("not the name of a temporary folder: {key:?}"));
    }
    let to = held(dir, key);
    let err = |e: std::io::Error| format!("cannot put {key} aside: {e}");
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&to).map_err(err)?;
    // One that broke off has put some of it aside already, and only its list says where that was.
    let list = format!("{to}/held.json");
    let mut h: Held = match fs::read(&list) {
        Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("cannot read {list}: {e}"))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Held::default(),
        Err(e) => return Err(err(e)),
    };
    (h.key, h.at) = (key.into(), now());
    for s in sessions {
        let new: Vec<String> = s.records().into_iter().filter(|r| !h.records.contains(r)).collect();
        h.records.extend(new);
        if !h.sessions.iter().any(|o| o.id == s.id) {
            h.sessions.push(s);
        }
    }
    // First, so that whatever happens then can be put back.
    let tmp = format!("{list}.tmp");
    let mut f = fs::OpenOptions::new().create(true).write(true).truncate(true).mode(0o600).open(&tmp).map_err(err)?;
    f.write_all(&serde_json::to_vec_pretty(&h).unwrap_or_default()).and_then(|_| fs::rename(&tmp, &list)).map_err(err)?;
    for (i, r) in h.records.iter().enumerate() {
        let aside = format!("{to}/{i}");
        if Path::new(&aside).exists() || !Path::new(r).exists() {
            continue;
        }
        fs::rename(r, aside).map_err(err)?;
        // The folder that Claude Code made for this one folder of ours.
        if r.contains("/projects/") {
            let _ = Path::new(r).parent().map(fs::remove_dir); // only if it is empty
        }
    }
    let _ = fs::remove_file(prompt_file(dir, key));
    fs::rename(folder(dir, key), format!("{to}/files")).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(err(e)) })
}

/// What is held now, the latest first.
pub fn all_held(dir: &str) -> Vec<Held> {
    let mut all: Vec<Held> = fs::read_dir(held(dir, "")).into_iter().flatten().flatten().filter_map(|e| {
        let h: Held = serde_json::from_slice(&fs::read(e.path().join("held.json")).ok()?).ok()?;
        (sound(&h.key) && e.file_name() == h.key.as_str()).then_some(h)
    }).collect();
    all.sort_by_key(|h| -h.at);
    all
}

/// How many files are held with it.
pub fn held_files(dir: &str, h: &Held) -> usize {
    contents(&format!("{}/files", held(dir, &h.key))).0
}

/// Put back what was discarded, all of it where it was.
pub fn unhold(dir: &str, h: &Held) -> Result<(), String> {
    let (from, to) = (held(dir, &h.key), folder(dir, &h.key));
    let err = |e: std::io::Error| format!("cannot put {} back: {e}", h.key);
    if fs::symlink_metadata(&to).is_ok() {
        return Err(format!("there is another {to}"));
    }
    for (i, r) in h.records.iter().enumerate().filter(|(i, _)| Path::new(&format!("{from}/{i}")).exists()) {
        Path::new(r).parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| fs::rename(format!("{from}/{i}"), r)).map_err(err)?;
    }
    let files = format!("{from}/files");
    if Path::new(&files).exists() { fs::rename(files, &to) } else { fs::create_dir(&to) }.map_err(err)?;
    note(dir, |notes| h.sessions.iter().for_each(|s| notes.entry(s.id.clone()).or_default().discarded = false))?;
    fs::remove_dir_all(&from).map_err(err)
}

/// Delete for good what has been held for its time, and what is of no more use
/// beside the folders.
pub fn drop_held(dir: &str) {
    sweep(dir, now() - HELD);
    for h in all_held(dir).iter().filter(|h| now() - h.at >= HELD) {
        let _ = note(dir, |notes| h.sessions.iter().for_each(|s| drop(notes.remove(&s.id))));
        if let Err(e) = fs::remove_dir_all(held(dir, &h.key)) {
            eprintln!("ph: cannot delete {}: {e}", held(dir, &h.key));
        }
    }
}

// ---- keeping ----

/// What something kept is called: what he said, or the words of its prompt.
pub fn title(said: &str, key: &str) -> String {
    let said: String = said.chars().filter(|c| !c.is_control()).collect();
    if said.trim().is_empty() { name(key).into() } else { said.trim().into() }
}

/// Move the folder of a temporary session to `to`: into
/// it if that is a folder, else to that very place. Without `to` it goes where
/// kept work is. A link stays behind, because an agent that is running, and the
/// conversation it resumes later, know the old path. Returns the new folder.
pub fn keep_folder(dir: &str, key: &str, name: &str, to: &str) -> Result<String, String> {
    if !sound(key) {
        return Err(format!("not the name of a temporary folder: {key:?}"));
    }
    let old = folder(dir, key);
    let file = name.replace('/', "-");
    let file = file.trim_start_matches('.');
    let file = if file.is_empty() { "kept" } else { file };
    let base = if to.is_empty() {
        let kept = format!("{}/kept", root(dir).strip_suffix("/tmp").unwrap_or(dir));
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&kept).map_err(|e| format!("cannot make {kept}: {e}"))?;
        format!("{kept}/{file}")
    } else if Path::new(to).is_dir() {
        format!("{}/{file}", to.trim_end_matches('/'))
    } else {
        to.into()
    };
    let mut new = base.clone();
    let mut n = 1;
    while fs::symlink_metadata(&new).is_ok() {
        n += 1;
        new = format!("{base}-{n}");
    }
    fs::rename(&old, &new).map_err(|e| format!("cannot move {old} to {new}: {e}"))?;
    let _ = std::os::unix::fs::symlink(&new, &old);
    let _ = fs::remove_file(prompt_file(dir, key));
    Ok(new)
}

fn remove_empty(d: &Path) -> std::io::Result<()> {
    for e in fs::read_dir(d)?.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
        remove_empty(&e.path())?;
    }
    // Finder leaves one in every folder that was looked at.
    if fs::read_dir(d)?.flatten().all(|e| e.file_name() == ".DS_Store") {
        let _ = fs::remove_file(d.join(".DS_Store"));
    }
    fs::remove_dir(d)
}

// ---- starting ----

pub struct Start<'a> {
    /// Empty for a shell, with the prompt as the command to run in it, if any.
    pub agent: &'a str,
    /// What its pane is called, or empty for the next number. Not in a popup.
    pub name: &'a str,
    pub prompt: &'a str,
    /// Run it in this folder instead of a temporary one of its own.
    pub project: Option<&'a str>,
    /// `--right`, `--below` or `--tab`, as seen from pane `at`, or `--popup`.
    pub place: &'a str,
    pub at: &'a str,
    /// The pane that asks, or empty for the owner, who is taken there.
    pub from: &'a str,
    /// He is not taken there either.
    pub no_focus: bool,
}

/// Start a quick prompt: a shell, with the agent's name typed into it, so
/// the owner's functions and profiles apply as if he had typed it. Returns the
/// name of the pane.
pub fn start(s: &Start) -> Result<String, String> {
    // A shell gets the command as he would type it: that is what it is for.
    let typed = if s.prompt.trim().is_empty() { String::new() } else { s.prompt.trim_matches('\n').replace('\n', "\r") + "\r" };
    // Until a new shell reads keys itself, macOS keeps 1024 bytes of a line and
    // drops the rest with its Enter.
    if s.agent.is_empty() && typed.split('\r').any(|l| l.len() > 1000) {
        return Err("too long for a line of a new shell: open the shell and paste it there".into());
    }
    if let Some(p) = s.project.filter(|_| s.agent.is_empty()) {
        return open(s, p, "", &typed);
    }
    let dir = client::dir();
    let err = |e: std::io::Error| format!("cannot make a temporary folder: {e}");
    fs::DirBuilder::new().recursive(true).mode(0o700).create(root(&dir)).map_err(err)?;
    let base = format!("{}-{}", today(), slug(s.prompt));
    let mut key = base.clone();
    // The prompt's file is made for every session, with or without a folder, so
    // it is what says that a key is taken.
    let mut n = 1;
    let mut f = loop {
        let free = fs::symlink_metadata(folder(&dir, &key)).is_err() && !Path::new(&held(&dir, &key)).exists();
        match fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(prompt_file(&dir, &key)) {
            Ok(f) if free => break f,
            Ok(_) => drop(fs::remove_file(prompt_file(&dir, &key))),
            Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(err(e)),
            Err(_) => {}
        }
        n += 1;
        key = format!("{base}-{n}");
    };
    let mut run = || -> Result<String, String> {
        f.write_all(argument(s.prompt).as_bytes()).map_err(err)?;
        let cwd = match s.project {
            Some(p) => p.to_string(),
            None => {
                fs::DirBuilder::new().mode(0o700).create(folder(&dir, &key)).map_err(err)?;
                folder(&dir, &key)
            }
        };
        let line = command(s.agent, s.agent, "", &prompt_file(&dir, &key)) + if s.from.is_empty() { String::new() } else { crate::told::typed(s.agent, false, false) }.as_str() + "\r";
        open(s, &cwd, if s.project.is_none() { &key } else { "" }, if s.agent.is_empty() { &typed } else { &line })
    };
    run().inspect_err(|_| drop(remove(&dir, &key)))
}

/// A shell in `cwd` with `line` typed into it.
fn open(s: &Start, cwd: &str, temporary: &str, line: &str) -> Result<String, String> {
    // The pane that asks, which need not be the one it goes beside. The box has
    // none of its own to say.
    let parent = if s.from.is_empty() { s.at } else { s.from };
    let (op, data) = match s.place {
        // In one request, because the box that asks is gone after it.
        "--popup" => return client::ask(json!({"op": "quick", "text": s.agent, "data": client::b64(line), "cwd": cwd, "temporary": temporary, "parent": parent})),
        "--tab" => ("newtab", ""),
        "--below" => ("split", "v"),
        _ => ("split", "h"),
    };
    let pane = client::ask(json!({"op": op, "pane": if op == "split" { s.at } else { "" }, "data": client::b64(data), "cwd": cwd, "name": s.name, "temporary": temporary, "parent": parent, "no_focus": s.no_focus}))?;
    if !line.is_empty() {
        client::ask(json!({"op": "send", "pane": pane, "data": client::b64(line)}))?;
    }
    Ok(pane)
}

/// What starts an agent on a prompt, as he would type it: `start` is the agent's
/// name, or the command that resumes a session of it. The one place that knows how.
///
/// The prompt is never part of what the shell reads as a command: it is the
/// output of cat inside quotes, which no shell looks into. By its path, because
/// `cat` may be an alias of his.
pub fn command(start: &str, agent: &str, model: &str, prompt_file: &str) -> String {
    // A session that goes on brings the model it was started with: the one of now takes its place.
    let start = match start.split_once(" --model ").filter(|_| !model.is_empty()) {
        Some((before, rest)) => before.to_string() + rest.find(' ').map_or("", |i| &rest[i..]),
        None => start.into(),
    };
    let model = if model.is_empty() { String::new() } else { format!(" --model {}", agents::quoted(model)) };
    let first = if agent == "copilot" { " -i" } else { "" }; // its first argument is a command
    format!("{start}{model}{first} \"$(/bin/cat {})\"", agents::quoted(prompt_file))
}

/// A prompt as an agent's first argument. One that starts with a dash would be
/// an option and a single word can be a command of the agent's (`update`), so
/// those get a blank in front, which means nothing to an agent.
pub fn argument(prompt: &str) -> String {
    let p = prompt.trim_matches('\n');
    let word = !p.contains(char::is_whitespace) && p.starts_with(|c: char| c.is_ascii_alphanumeric());
    if word || p.starts_with('-') { format!(" {p}") } else { p.into() }
}

// The index of agent sessions: one line of JSON per transcript, in
// `<PH_DIR>/index/sessions.jsonl`. It is made from the agents' own files, which
// are only read, and can be deleted at any time. What the owner typed is in it
// and how the last answer began; what tools printed is not. Not here: searching
// it and showing what is found (find.rs).
use crate::agents;
use crate::client;
use crate::temp::{self, Note};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Goes up when what a line holds changes: the index is then made again.
const VERSION: u32 = 1;
/// Characters kept of one prompt. Longer ones are pastes: logs, files, diffs.
const PROMPT: usize = 4000;
/// Characters kept of a title and of the last answer.
const SHORT: usize = 600;

/// The first line of the file.
#[derive(Serialize, Deserialize, Default, PartialEq, Clone)]
struct Head {
    version: u32,
    /// Folders panes were seen in, and when last (seconds since 1970).
    folders: BTreeMap<String, i64>,
    /// See `root`.
    #[serde(default)]
    root: String,
}

/// One transcript.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct Session {
    path: String,
    /// How far it was read, and its size and time then. A transcript only
    /// grows, so the next read goes on from there.
    read: u64,
    size: u64,
    mtime: i64,
    pub agent: String,
    pub id: String,
    /// The folder of the agent's own that the transcript is in (its profile, if
    /// profiles have a folder each).
    pub store: String,
    pub folder: String,
    /// The repository `folder` belongs to, or `folder` itself.
    pub project: String,
    /// Seconds since 1970, from the first and last entry.
    pub started: i64,
    pub changed: i64,
    pub title: String,
    /// The owner gave the title, so a generated one does not replace it.
    named: bool,
    /// Somebody typed in it: not `claude -p`, `codex exec` or a subagent.
    pub held: bool,
    /// Claude Code said so of one entry at least.
    by_hand: bool,
    pub prompts: Vec<String>,
    /// How the last answer began.
    pub reply: String,
    /// What ph noted of it, never written here (temp.rs).
    #[serde(skip)]
    pub note: Note,
    /// What resumes it, if ph has seen it run in a pane: only then is the
    /// command line known that a rule in resume.conf looks at.
    pub resume: String,
}

pub struct Index {
    pub sessions: Vec<Session>,
    pub folders: BTreeMap<String, i64>,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn file() -> String {
    format!("{}/index/sessions.jsonl", client::dir())
}

/// The index as it is on disk, with the notes; empty if there is none or it is
/// of another ph.
pub fn load() -> Index {
    noted(on_disk())
}

/// The index brought up to date, with the notes.
pub fn update(aside: bool) -> Result<Index, String> {
    refresh(aside).map(noted)
}

/// Put on every session what ph noted of it. One in a temporary folder is
/// temporary whatever the notes say; if the folder was kept it has moved, and
/// if it is gone the session was discarded.
fn noted(mut index: Index) -> Index {
    let notes = temp::notes(&client::dir());
    let root = format!("{}/", temp::root(&client::dir()));
    for s in &mut index.sessions {
        s.note = notes.get(&s.id).cloned().unwrap_or_default();
        if let Some(key) = s.folder.strip_prefix(&root).and_then(|r| r.split('/').next()).map(String::from) {
            s.project = format!("{root}{key}");
            if !s.note.folder.is_empty() {
                s.folder = s.folder.replacen(&s.project, &s.note.folder, 1);
                s.project = project_of(&s.note.folder);
            } else if s.note.name.is_empty() {
                s.note.discarded |= !Path::new(&s.project).exists();
                s.note.temporary = key;
            }
        }
        if !s.note.name.is_empty() {
            s.title = s.note.name.clone();
        }
    }
    index
}

/// The folder his projects are in: the one in his home
/// folder that most of them are under. It is in the first line of the file,
/// because reading all of it takes a tenth of a second. Empty if nobody knows.
pub fn root() -> String {
    let mut line = String::new();
    let _ = fs::File::open(file()).map(|f| BufReader::new(f).read_line(&mut line));
    serde_json::from_str::<Head>(&line).map(|h| h.root).unwrap_or_default()
}

pub fn root_of(index: &Index) -> String {
    let home = home();
    let all: BTreeSet<&String> = index.sessions.iter().filter(|s| s.held).map(|s| &s.project).chain(index.folders.keys()).collect();
    let mut under: BTreeMap<&str, usize> = BTreeMap::new();
    for (top, _) in all.iter().filter_map(|p| p.strip_prefix(&home)?.strip_prefix('/')?.split_once('/')).filter(|p| !p.0.starts_with('.')) {
        *under.entry(top).or_default() += 1;
    }
    under.iter().max_by_key(|u| u.1).map(|u| format!("{home}/{}", u.0)).filter(|d| Path::new(d).is_dir()).unwrap_or_default()
}

fn on_disk() -> Index {
    let text = fs::read(file()).unwrap_or_default();
    let mut lines = text.split(|b| *b == b'\n');
    let head: Head = lines.next().and_then(|l| serde_json::from_slice(l).ok()).unwrap_or_default();
    if head.version != VERSION {
        return Index { sessions: Vec::new(), folders: BTreeMap::new() };
    }
    Index { sessions: lines.filter_map(|l| serde_json::from_slice(l).ok()).collect(), folders: head.folders }
}

/// Bring the index up to date: read what is new in the transcripts that
/// changed, and forget those that are gone. If another ph is at it already,
/// wait: after it there is next to nothing left to read. `aside`: nobody waits
/// for it, so it keeps off most of the processors.
fn refresh(aside: bool) -> Result<Index, String> {
    let (dir, path) = (format!("{}/index", client::dir()), file());
    let err = |e: std::io::Error| format!("cannot write the index in {dir}: {e}");
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(err)?;
    let lock = fs::OpenOptions::new().create(true).append(true).mode(0o600).open(format!("{dir}/lock")).map_err(err)?;
    // SAFETY: flock on a file we hold open; the lock ends with it.
    unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) };
    let mut index = on_disk();
    let before = index.folders.clone();
    let mut known: HashMap<String, Session> = index.sessions.drain(..).map(|s| (s.path.clone(), s)).collect();
    let had = known.len();
    for (agent, store) in stores() {
        for path in transcripts(&agent, &store) {
            known.entry(path.clone()).or_insert_with(|| Session { path, agent: agent.clone(), store: store.clone(), ..Default::default() });
        }
    }
    let mut changed = known.len() != had;
    let all: Vec<Mutex<Session>> = known.into_values().map(Mutex::new).collect();
    let (next, touched) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let workers = if aside { 2 } else { std::thread::available_parallelism().map_or(4, |n| n.get()) };
    std::thread::scope(|sc| {
        for _ in 0..workers {
            sc.spawn(|| {
                while let Some(s) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if s.lock().is_ok_and(|mut s| s.refresh()) {
                        touched.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    changed |= touched.into_inner() > 0;
    index.sessions = all.into_iter().filter_map(|s| s.into_inner().ok()).filter(|s| !s.path.is_empty()).collect();
    changed |= codex_names(&mut index.sessions);
    // What the daemon knows and no transcript says.
    for p in client::panes() {
        let text = |k: &str| p[k].as_str().unwrap_or("").to_string();
        let (id, resume) = (text("session"), text("resume"));
        for s in index.sessions.iter_mut().filter(|s| !id.is_empty() && s.id == id && s.resume != resume) {
            s.resume = resume.clone();
            changed = true;
        }
        // To the hour, or the file would be written again every time.
        index.folders.insert(project_of(&text("folder")), now() / 3600 * 3600);
    }
    index.folders.remove("");
    if changed || index.folders != before || root() != root_of(&index) || !Path::new(&path).exists() {
        let put = || {
            let tmp = format!("{path}.tmp");
            let mut out = std::io::BufWriter::new(fs::OpenOptions::new().create(true).write(true).truncate(true).mode(0o600).open(&tmp)?);
            serde_json::to_writer(&mut out, &Head { version: VERSION, folders: index.folders.clone(), root: root_of(&index) })?;
            for s in &index.sessions {
                out.write_all(b"\n")?;
                serde_json::to_writer(&mut out, s)?;
            }
            out.flush()?;
            fs::rename(&tmp, &path)
        };
        put().map_err(err)?;
    }
    Ok(index)
}

// ---- where the agents keep their sessions ----

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

/// The agents' own folders: the usual ones, those this process was told of and those that the owner's resume.conf names. A ph with
/// another folder than the usual one has no index yet, and would read the whole history of the host user, tens of gigabytes: it has
/// only what `PH_STORES` or its own resume.conf names.
fn stores() -> Vec<(String, String)> {
    let (told, real) = (std::env::var_os("PH_STORES").is_some(), client::lived_in());
    let mut all: Vec<(&str, String)> = if told || real { ["claude", "codex"].map(|a| (a, agents::usual_store(a))).into() } else { Vec::new() };
    if !told && real {
        let told = [("claude", "CLAUDE_CONFIG_DIR"), ("codex", "CODEX_HOME")].map(|(a, v)| (a, std::env::var(v).unwrap_or_default()));
        all.extend(told.into_iter().filter(|t| !t.1.is_empty()));
    }
    for agent in ["claude", "codex"] {
        all.extend(agents::rules(&client::resume_conf(), agent).iter().filter_map(|r| agents::store_in(&r.1)).map(|d| (agent, d)));
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for (a, d) in all {
        let d = d.trim_end_matches('/').to_string();
        if !out.iter().any(|o| o.1 == d) {
            out.push((a.into(), d));
        }
    }
    out
}

fn list(dir: &str) -> Vec<String> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| Some(format!("{dir}/{}", e.file_name().to_str()?))).collect()
}

/// Claude Code: `projects/<folder>/<id>.jsonl`; its subagents are a level
/// deeper and are left out. Codex: `sessions/YYYY/MM/DD/rollout-<time>-<id>.jsonl`.
fn transcripts(agent: &str, store: &str) -> Vec<String> {
    let (top, depth) = if agent == "claude" { ("projects", 1) } else { ("sessions", 3) };
    let mut found = vec![format!("{store}/{top}")];
    for _ in 0..=depth {
        found = found.iter().flat_map(|d| list(d)).collect();
    }
    found.retain(|p| p.ends_with(".jsonl"));
    found
}

/// Codex keeps the names its owner gave to sessions in a file of its own.
fn codex_names(all: &mut [Session]) -> bool {
    #[derive(Deserialize)]
    struct Name {
        id: String,
        thread_name: String,
    }
    let mut names = HashMap::new();
    for (_, store) in stores().iter().filter(|s| s.0 == "codex") {
        let text = fs::read_to_string(format!("{store}/session_index.jsonl")).unwrap_or_default();
        names.extend(text.lines().filter_map(|l| serde_json::from_str::<Name>(l).ok()).map(|n| (n.id, clean(&n.thread_name, SHORT))));
    }
    let mut changed = false;
    for s in all.iter_mut().filter(|s| s.agent == "codex") {
        if let Some(n) = names.get(&s.id).filter(|n| **n != s.title) {
            (s.title, changed) = (n.clone(), true);
        }
    }
    changed
}

/// The project a folder belongs to: the repository it is in, for a worktree
/// the one it was made from, else the folder itself. The folder may be gone
/// (most old worktrees are), so its parents are asked too.
pub fn project_of(folder: &str) -> String {
    repository(folder).unwrap_or_else(|| folder.to_string())
}

/// The same, if there is a repository.
pub fn repository(folder: &str) -> Option<String> {
    let home = home();
    for dir in Path::new(folder).ancestors().take_while(|d| d.as_os_str() != home.as_str() && d.parent().is_some()) {
        let git = dir.join(".git");
        let Ok(m) = fs::metadata(&git) else { continue };
        // A worktree's .git is a file: "gitdir: <repository>/.git/worktrees/<name>".
        let main = (m.is_file()).then(|| fs::read_to_string(&git).ok()).flatten();
        let main = main.as_deref().and_then(|t| t.trim().strip_prefix("gitdir: ")?.split_once("/.git/worktrees/")).map(|m| m.0.to_string());
        return Some(main.unwrap_or_else(|| dir.to_string_lossy().into_owned()));
    }
    None
}

// ---- reading a transcript ----

/// What we need of a line. The rest is skipped without being kept, which is
/// what makes many large transcripts readable: most of it is what tools printed.
#[derive(Deserialize)]
struct Line<'a> {
    #[serde(borrow, rename = "type", default)]
    kind: Cow<'a, str>,
    #[serde(borrow, default)]
    timestamp: Option<Cow<'a, str>>,
    #[serde(borrow, default)]
    cwd: Option<Cow<'a, str>>,
    #[serde(borrow, default)]
    entrypoint: Option<Cow<'a, str>>,
    #[serde(rename = "isMeta", default)]
    meta: Option<bool>,
    #[serde(rename = "isSidechain", default)]
    side: Option<bool>,
    #[serde(rename = "isCompactSummary", default)]
    summary: Option<bool>,
    #[serde(rename = "toolUseResult", default)]
    tool: Option<serde::de::IgnoredAny>,
    #[serde(rename = "aiTitle", default)]
    ai_title: Option<String>,
    #[serde(rename = "customTitle", default)]
    custom_title: Option<String>,
    #[serde(borrow, default)]
    message: Option<&'a RawValue>,
    #[serde(borrow, default)]
    attachment: Option<&'a RawValue>,
    #[serde(borrow, default)]
    payload: Option<&'a RawValue>,
}

/// Claude Code's `message` and `attachment`, and Codex's `payload`.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Body<'a> {
    #[serde(rename = "type")]
    kind: String,
    role: String,
    #[serde(borrow)]
    content: Option<&'a RawValue>,
    #[serde(borrow)]
    prompt: Option<&'a RawValue>,
    #[serde(rename = "commandMode")]
    mode: String,
    #[serde(rename = "isMeta")]
    meta: bool,
    id: Option<String>,
    cwd: Option<String>,
    #[serde(borrow)]
    source: Option<&'a RawValue>,
}

/// The text of a message: a string, or a list of parts of which some are text.
fn text_of(raw: Option<&RawValue>) -> String {
    #[derive(Deserialize)]
    struct Part {
        #[serde(default)]
        text: String,
    }
    let raw = raw.map_or("", |r| r.get());
    if raw.starts_with('"') {
        return serde_json::from_str(raw).unwrap_or_default();
    }
    let parts: Vec<Part> = serde_json::from_str(raw).unwrap_or_default();
    parts.into_iter().map(|p| p.text).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n")
}

/// Text that can be shown in a terminal, cut to `max` characters: whatever is
/// in a transcript, no escape sequence in it reaches the owner's.
fn clean(s: &str, max: usize) -> String {
    s.trim().chars().map(|c| if c == '\t' { ' ' } else { c }).filter(|c| *c == '\n' || !c.is_control()).take(max).collect()
}

/// What the owner typed of a user message, if he did: agents put their own
/// notes, command output and instructions in the same place.
fn typed(text: &str) -> Option<String> {
    let t = text.trim_start();
    // A slash command, as he typed it, if he said more than its name.
    let tag = |n: &str| t.split_once(&format!("<{n}>"))?.1.split_once(&format!("</{n}>")).map(|x| x.0.trim());
    if t.starts_with("<command-") {
        return tag("command-args").filter(|a| !a.is_empty()).map(|a| format!("{} {a}", tag("command-name").unwrap_or("")));
    }
    const NOT_HIS: [&str; 6] = ["[Request interrupted", "Caveat:", "This session is being continued", "# AGENTS.md", "<local-command", "<system-reminder"];
    // A tag at the start is somebody's wrapping, but for what he pasted.
    let wrapped = t.starts_with('<') && t[1..].starts_with(|c: char| c.is_ascii_lowercase()) && t.contains("</") && !["<pasted", "<image", "<stdin"].iter().any(|p| t.starts_with(p));
    (!t.is_empty() && !wrapped && !NOT_HIS.iter().any(|p| t.starts_with(p))).then(|| t.to_string())
}

impl Session {
    /// Its title is a name: the owner gave it, or it is one word. All others are sentences.
    pub fn has_name(&self) -> bool {
        self.named || !self.note.name.is_empty() || !self.title.contains(' ')
    }

    /// Read what was added since the last time. Whether anything changed; a
    /// transcript that is gone loses its path.
    fn refresh(&mut self) -> bool {
        let Ok(m) = fs::metadata(&self.path) else {
            self.path.clear();
            return true;
        };
        if (m.size(), m.mtime()) == (self.size, self.mtime) {
            return false;
        }
        if m.size() < self.read {
            *self = Session { path: self.path.clone(), agent: self.agent.clone(), store: self.store.clone(), resume: self.resume.clone(), ..Default::default() };
        }
        if self.read == 0 {
            self.held = self.agent == "claude"; // until it says otherwise
            let name = Path::new(&self.path).file_stem().unwrap_or_default().to_string_lossy().into_owned();
            self.id = if self.agent == "codex" { name.get(name.len().saturating_sub(36)..).unwrap_or("").into() } else { name };
        }
        (self.size, self.mtime) = (m.size(), m.mtime());
        let folder = self.folder.clone();
        let Ok(mut f) = fs::File::open(&self.path) else { return true };
        if f.seek(SeekFrom::Start(self.read)).is_err() {
            return true;
        }
        let mut f = BufReader::with_capacity(256 << 10, f);
        let mut line = Vec::new();
        // A line without its end is still being written.
        while f.read_until(b'\n', &mut line).is_ok() && line.ends_with(b"\n") {
            self.read += line.len() as u64;
            if self.agent == "claude" {
                self.claude(&line);
            } else {
                self.codex(&line);
            }
            line.clear();
        }
        if self.folder != folder {
            self.project = project_of(&self.folder);
        }
        if self.started == 0 {
            (self.started, self.changed) = (self.mtime, self.mtime);
        }
        true
    }

    fn at(&mut self, time: Option<Cow<str>>) {
        if let Some(t) = time.and_then(|t| seconds(&t)) {
            self.changed = self.changed.max(t);
            self.started = if self.started == 0 { t } else { self.started.min(t) };
        }
    }

    fn prompt(&mut self, text: &str) {
        self.prompts.extend(typed(text).map(|t| clean(&t, PROMPT)));
    }

    fn claude(&mut self, line: &[u8]) {
        let Ok(l) = serde_json::from_slice::<Line>(line) else { return };
        if let Some(t) = l.custom_title.filter(|t| !t.is_empty()) {
            (self.title, self.named) = (clean(&t, SHORT), true);
        } else if let Some(t) = l.ai_title.filter(|_| !self.named) {
            self.title = clean(&t, SHORT);
        }
        let from = |raw: Option<&RawValue>, what: fn(&Body) -> bool| -> String {
            let b: Body = raw.and_then(|r| serde_json::from_str(r.get()).ok()).unwrap_or_default();
            if what(&b) { text_of(b.content.or(b.prompt)) } else { String::new() }
        };
        match &*l.kind {
            "user" | "assistant" if l.side != Some(true) => {}
            // What he typed while the agent worked.
            "attachment" if line.windows(14).any(|w| w == b"queued_command") => {
                let t = from(l.attachment, |b| b.kind == "queued_command" && b.mode == "prompt" && !b.meta);
                return self.prompt(&t);
            }
            _ => return,
        }
        self.at(l.timestamp);
        if let Some(e) = l.entrypoint {
            // Once his, always his, whatever script went on with it.
            self.by_hand |= e == "cli";
            self.held = self.by_hand;
        }
        // Its folder is the one Claude Code keeps it under, wherever it was
        // resumed from: `/cd` moves the transcript when it moves the session.
        let under = |d: &str| Path::new(&self.path).parent().and_then(Path::file_name).is_some_and(|n| *n.to_string_lossy() == d.replace(|c: char| !c.is_ascii_alphanumeric(), "-"));
        if let Some(d) = l.cwd.filter(|d| **d != self.folder && (under(d) || !under(&self.folder))) {
            self.folder = d.into_owned();
        }
        if l.kind == "assistant" {
            let t = from(l.message, |_| true);
            if !t.trim().is_empty() {
                self.reply = clean(&t, SHORT);
            }
        } else if l.tool.is_none() && l.meta != Some(true) && l.summary != Some(true) {
            let t = from(l.message, |_| true);
            self.prompt(&t);
        }
    }

    fn codex(&mut self, line: &[u8]) {
        // Its kind is at the start of a line; most are not worth reading on.
        let start = &line[..line.len().min(300)];
        let has = |what: &[u8]| start.windows(what.len()).any(|w| w == what);
        if !has(b"\"message\"") && !has(b"\"session_meta\"") {
            return;
        }
        let Ok(l) = serde_json::from_slice::<Line>(line) else { return };
        let Some(b) = l.payload.and_then(|p| serde_json::from_str::<Body>(p.get()).ok()) else { return };
        self.at(l.timestamp);
        if l.kind == "session_meta" {
            // A forked session goes on with the first line of the other one.
            if self.folder.is_empty() {
                (self.id, self.folder) = (b.id.unwrap_or_default(), b.cwd.unwrap_or_default());
                self.held = b.source.is_none_or(|s| s.get() == "\"cli\"" || s.get() == "\"vscode\"");
            }
        } else if b.kind == "message" && b.role == "user" {
            self.prompt(&text_of(b.content));
        } else if b.kind == "message" && b.role == "assistant" {
            self.reply = clean(&text_of(b.content), SHORT);
        }
    }
}

/// `2026-12-20T10:11:12.123Z` as seconds since 1970.
fn seconds(t: &str) -> Option<i64> {
    let n = |a: usize, b: usize| t.get(a..b)?.parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    // Days from the civil calendar, with the year starting in March.
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let days = 365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + d - 1 - 719468;
    Some(days * 86400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19)?)
}

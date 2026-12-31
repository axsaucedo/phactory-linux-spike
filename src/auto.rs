// Automations: agents that ph starts by itself, at set times or when told to.
// ph is only the clock and the runner: what a run may do is between him and the
// agent's own settings. Here: the file that declares one, what ph remembers of
// it, and the record of its runs. In auto/when.rs: schedules. In auto/cli.rs:
// `ph auto`. Not here: starting a run and noticing its end (core/auto.rs).
pub mod cli;
pub mod when;

use crate::agents;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use when::When;

// ---- time ----

/// The time, in seconds since 1970. With PH_NOW_FILE, and while there is such a
/// file, the one it says (`2026-12-26 09:00`): a test cannot wait for Saturday.
pub fn now() -> i64 {
    if let Some(t) = faked().and_then(|s| date(&s)) {
        return t;
    }
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn date(s: &str) -> Option<i64> {
    let n: Vec<i32> = s.split(|c: char| !c.is_ascii_digit()).filter_map(|w| w.parse().ok()).collect();
    let [year, month, day, hour, minute] = n[..] else { return None };
    Some(when::at(year - 1900, month - 1, day, hour, minute))
}

/// `07:30`, which is the next time that the clock of this Mac says so, or `2026-12-27 07:30`.
pub fn until(s: &str) -> Result<i64, String> {
    let next = || When::new(&format!("daily {s}")).ok()?.next(now());
    date(s).filter(|t| stamp(*t, c"%Y-%m-%d %H:%M") == s).or_else(next).ok_or(format!("{s:?} is no time; say 07:30, or 2026-12-27 07:30"))
}

pub fn faked() -> Option<String> {
    // Asked at every key, and looking through the environment costs more than the time does.
    static FILE: OnceLock<Option<OsString>> = OnceLock::new();
    fs::read_to_string(FILE.get_or_init(|| std::env::var_os("PH_NOW_FILE")).as_ref()?).ok()
}

fn local(t: i64) -> libc::tm {
    // SAFETY: localtime_r fills a tm we own.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        tm
    }
}

pub fn stamp(t: i64, format: &std::ffi::CStr) -> String {
    let mut buf = [0u8; 64];
    // SAFETY: strftime writes at most the size it is given.
    let n = unsafe { libc::strftime(buf.as_mut_ptr().cast(), buf.len(), format.as_ptr(), &local(t)) };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// The day of a time as he would say it.
pub fn day(t: i64) -> String {
    let (now, is) = (now(), |d: i64| stamp(d, c"%Y%j") == stamp(t, c"%Y%j"));
    match (t - now).abs() {
        _ if is(now) => "today".into(),
        _ if is(now + 86400) => "tomorrow".into(),
        _ if is(now - 86400) => "yesterday".into(),
        0..518400 => stamp(t, c"%a"),
        _ => stamp(t, c"%e %b").trim().into(),
    }
}

pub fn clock(t: i64) -> String {
    stamp(t, c"%H:%M")
}

/// `90s`, `30m` or `2h` in seconds.
fn span(s: &str) -> Option<u64> {
    let unit = match s.chars().last()? {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        _ => return None,
    };
    s[..s.len() - 1].parse::<u32>().ok().filter(|n| *n > 0).map(|n| n as u64 * unit)
}

// ---- what is declared ----

/// The words a file can have, in the order they are written.
pub const KEYS: [&str; 9] = ["when", "agent", "model", "folder", "prompt", "cmd", "skip-if", "timeout", "resume"];

/// One automation, as its file says.
#[derive(Clone, Default)]
pub struct Auto {
    pub name: String,
    pub when: String,
    /// Empty with `cmd`.
    pub agent: String,
    pub model: String,
    pub folder: String,
    pub prompt: String,
    pub cmd: String,
    pub skip_if: String,
    pub timeout: Option<u64>,
    /// Start again what ph was stopped in the middle of.
    pub resume: bool,
}

fn root(dir: &str) -> String {
    format!("{dir}/auto")
}

/// The file of an automation. For one that lives in a repository this is a link
/// to it, and that link is all that ph has of it.
pub fn file(dir: &str, name: &str) -> String {
    format!("{}/{name}.conf", root(dir))
}

pub fn names(dir: &str) -> Vec<String> {
    let mut all: Vec<String> = fs::read_dir(root(dir)).into_iter().flatten().flatten().filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".conf")?.to_string())).filter(|n| sound(n).is_ok()).collect();
    all.sort();
    all
}

/// It names files, and the pane of its runs, which must not look like `p7`.
fn sound(name: &str) -> Result<(), String> {
    let fine = name.len() <= 40 && name.starts_with(|c: char| c.is_ascii_lowercase()) && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_".contains(c));
    let pane = name.strip_prefix('p').is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
    if fine && !pane { Ok(()) } else { Err(format!("{name:?} cannot be a name: small letters, digits, - and _, a letter first, and not like a pane's (p7)")) }
}

/// `key = value` lines. A value goes on in the lines under it that are moved in,
/// which is how a prompt has more than one. `#` begins a comment.
fn parse(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut all: Vec<(String, String)> = Vec::new();
    let mut empty = 0;
    for l in text.lines() {
        if l.trim().is_empty() {
            empty += 1;
            continue;
        }
        if l.starts_with([' ', '\t']) {
            let (_, v) = all.last_mut().ok_or(format!("cannot read the line {l:?}"))?;
            let inside = l.strip_prefix('\t').or(l.strip_prefix(INDENT)).unwrap_or(l.trim_start());
            *v += &format!("{}{inside}", "\n".repeat(empty + 1));
        } else if !l.starts_with('#') {
            let (k, v) = l.split_once('=').ok_or(format!("cannot read the line {l:?}; it is key = value"))?;
            let k = k.trim();
            if !KEYS.contains(&k) {
                return Err(format!("there is no {k:?}; there are {}", KEYS.join(", ")));
            }
            if all.iter().any(|a| a.0 == k) {
                return Err(format!("{k} is there twice"));
            }
            all.push((k.into(), v.trim().into()));
        }
        empty = 0;
    }
    Ok(all)
}

const INDENT: &str = "    ";

/// The same text with one value changed, or taken out if it is empty. The rest
/// stays as he laid it out: the file may be in a repository.
fn with(text: &str, key: &str, value: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let of = |l: &str| l.split_once('=').is_some_and(|(k, _)| !l.starts_with([' ', '\t', '#']) && k.trim() == key);
    let begin = lines.iter().position(|l| of(l)).unwrap_or(lines.len());
    let more = lines.iter().enumerate().skip(begin + 1).take_while(|(_, l)| l.starts_with([' ', '\t']) || l.trim().is_empty()).filter(|(_, l)| !l.trim().is_empty()).last();
    let end = more.map_or((begin + 1).min(lines.len()), |(i, _)| i + 1);
    let new = value.trim().lines().enumerate().map(|(i, l)| if i == 0 { format!("{key} = {l}") } else if l.trim().is_empty() { String::new() } else { format!("{INDENT}{l}") });
    let mut out: Vec<String> = lines[..begin].iter().map(|l| l.to_string()).chain(new).collect();
    out.extend(lines[end..].iter().map(|l| l.to_string()));
    out.join("\n") + "\n"
}

pub fn read(dir: &str, name: &str) -> Result<Auto, String> {
    let link = file(dir, name);
    let path = fs::canonicalize(&link).map_err(|_| match fs::read_link(&link) {
        Ok(to) => format!("{} is gone", to.display()),
        Err(_) => format!("there is no automation {name:?}; ph auto lists them"),
    })?;
    let text = fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    check(name, &path, &text).map_err(|e| format!("{}: {e}", path.display()))
}

/// What a file says, if all of it can be done.
fn check(name: &str, path: &Path, text: &str) -> Result<Auto, String> {
    let all = parse(text)?;
    let get = |k: &str| all.iter().find(|a| a.0 == k).map(|a| a.1.trim().to_string()).unwrap_or_default();
    let mut a = Auto { name: name.into(), when: get("when"), model: get("model"), prompt: get("prompt"), cmd: get("cmd"), skip_if: get("skip-if"), ..Default::default() };
    if a.when.is_empty() {
        return Err("it does not say when: --when \"weekly sat 09:00\"".into());
    }
    When::new(&a.when)?;
    match (a.prompt.is_empty(), a.cmd.is_empty()) {
        (true, true) => return Err("it has neither a prompt nor a command".into()),
        (false, false) => return Err("it has a prompt and a command; say one or the other".into()),
        _ => {}
    }
    let agent = get("agent");
    if a.cmd.is_empty() {
        let said = if agent.is_empty() { "claude" } else { &agent };
        a.agent = agents::kind(said).ok_or(format!("{said:?} is not one of {}", agents::ALL.join(", ")))?.into();
    } else if !agent.is_empty() || !a.model.is_empty() {
        return Err("a command has no agent and no model".into());
    }
    // It is typed into a shell as one line, and macOS keeps 1024 bytes of it.
    if a.cmd.contains('\n') || a.cmd.len() > 900 {
        return Err("the command is one line of at most 900 characters; put more in a script".into());
    }
    if !a.model.is_empty() {
        whole(&a.model)?;
    }
    let timeout = get("timeout");
    a.timeout = span(&timeout);
    if a.timeout.is_none() && !timeout.is_empty() {
        return Err(format!("{timeout:?} is not a time limit; say for example 30m or 2h"));
    }
    a.resume = match get("resume").as_str() {
        "" | "yes" => true,
        "no" => false,
        o => return Err(format!("resume is yes or no, not {o:?}")),
    };
    // From the file, so that one in a repository works in every copy of it.
    let folder = get("folder");
    let home = folder.strip_prefix('~').filter(|r| r.is_empty() || r.starts_with('/')).map(|r| format!("{}{r}", std::env::var("HOME").unwrap_or_default()));
    let folder = path.parent().unwrap_or(path).join(home.unwrap_or(folder));
    a.folder = fs::canonicalize(&folder).ok().filter(|f| f.is_dir()).ok_or(format!("there is no folder {}", folder.display()))?.to_string_lossy().into_owned();
    Ok(a)
}

/// Declare one, from what was typed.
pub fn add(dir: &str, name: &str, set: &BTreeMap<String, String>) -> Result<Auto, String> {
    sound(name)?;
    free(dir, name)?;
    write_conf(name, Path::new(&file(dir, name)), "", set)
}

/// Declare one by a file that lives elsewhere. It keeps that file's name.
pub fn link(dir: &str, path: &str) -> Result<Auto, String> {
    let path = fs::canonicalize(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let name = path.file_name().and_then(|n| n.to_str()?.strip_suffix(".conf")).ok_or(format!("{} does not end in .conf", path.display()))?;
    sound(name)?;
    free(dir, name)?;
    let text = fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let a = check(name, &path, &text)?;
    make(&root(dir))?;
    std::os::unix::fs::symlink(&path, file(dir, name)).map_err(|e| format!("cannot write {}: {e}", file(dir, name)))?;
    Ok(a)
}

fn free(dir: &str, name: &str) -> Result<(), String> {
    make(&root(dir))?;
    if fs::symlink_metadata(file(dir, name)).is_ok() { Err(format!("there is an automation {name} already; ph auto edit {name} changes it")) } else { Ok(()) }
}

/// Change what was typed, in the file itself, wherever that is.
pub fn edit(dir: &str, name: &str, set: &BTreeMap<String, String>) -> Result<Auto, String> {
    let link = file(dir, name);
    let path = fs::canonicalize(&link).map_err(|_| read(dir, name).err().unwrap_or_default())?;
    let text = fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    write_conf(name, &path, &text, set)
}

fn write_conf(name: &str, path: &Path, text: &str, set: &BTreeMap<String, String>) -> Result<Auto, String> {
    let new = KEYS.iter().filter_map(|k| Some((k, set.get(*k)?))).fold(text.to_string(), |t, (k, v)| with(&t, k, v));
    let a = check(name, path, &new)?;
    write(&path.to_string_lossy(), new.as_bytes())?;
    Ok(a)
}

/// Forget one. A file in a repository stays; what its runs left stays too.
pub fn remove(dir: &str, name: &str) -> Result<(), String> {
    fs::remove_file(file(dir, name)).map_err(|_| read(dir, name).err().unwrap_or_default())
}

// ---- what ph remembers ----

/// Of each automation, by name, in `auto/state.json`.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct State {
    pub paused: bool,
    /// The schedule that `seen` is about. With another one the old times mean
    /// nothing: changed from weekly to daily, it would be due at once.
    pub when: String,
    /// Every time up to this one has been dealt with.
    pub seen: i64,
}

pub type States = BTreeMap<String, State>;

pub fn states(dir: &str) -> States {
    fs::read(format!("{}/state.json", root(dir))).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save(dir: &str, s: &States) -> Result<(), String> {
    write(&format!("{}/state.json", root(dir)), &serde_json::to_vec_pretty(s).unwrap_or_default())
}

fn make(folder: &str) -> Result<(), String> {
    fs::DirBuilder::new().recursive(true).mode(0o700).create(folder).map_err(|e| format!("cannot make {folder}: {e}"))
}

/// All of a file at once, so that nobody reads half of it and it is never lost on the way. Its rights stay.
fn write(path: &str, b: &[u8]) -> Result<(), String> {
    let tmp = format!("{path}.ph-{}", std::process::id());
    let put = || {
        let mut f = fs::OpenOptions::new().create(true).write(true).truncate(true).mode(0o600).open(&tmp)?;
        f.write_all(b)?;
        if let Ok(m) = fs::metadata(path) {
            f.set_permissions(m.permissions())?;
        }
        fs::rename(&tmp, path)
    };
    put().map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("cannot write {path}: {e}")
    })
}

// ---- runs ----

/// What began a run. More will come: after another run, a second try.
#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Trigger {
    #[default]
    Clock,
    Manual,
}

/// What a run can say of itself, in the first word of its file `outcome`.
pub const OUTCOMES: [&str; 4] = ["ok", "nothing-to-do", "failed", "blocked-on-owner"];
/// And what ph says of one that did not go to its end, or did not begin.
pub const INTERRUPTED: &str = "interrupted";
pub const MISSED: &str = "missed";
pub const SKIPPED: &str = "skipped";

/// What he did with a run that had stopped, in its trail.
pub const CONTINUED: &str = "continued";
pub const DISMISSED: &str = "dismissed";

/// Something that happened to a run, and when.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Step {
    pub at: i64,
    pub what: String,
    pub why: String,
}

/// A line of `auto/runs.jsonl`: a run, or one that should have been and was not,
/// which has no id and no start. A run that goes on has no end and no outcome.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Run {
    pub run_id: String,
    pub name: String,
    pub trigger: Trigger,
    pub scheduled_at: Option<i64>,
    pub start: Option<i64>,
    pub end: Option<i64>,
    /// None for an agent that ended its turn and is still there, or a signal.
    pub exit: Option<i32>,
    pub outcome: String,
    pub reason: String,
    pub agent: String,
    pub model: String,
    pub session: String,
    pub folder: String,
    pub log: String,
    pub report: String,
    pub counters: Value,
    pub resumed_from: String,
    /// What was before the outcome above, if it was continued or dismissed: each end it had
    /// come to, and what he did then.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub trail: Vec<Step>,
}

impl Run {
    pub fn going(&self) -> bool {
        self.start.is_some() && self.outcome.is_empty()
    }

    /// How long it took, once it is over, since it was last continued.
    pub fn took(&self) -> String {
        let again = self.trail.iter().rfind(|s| s.what == CONTINUED).map(|s| s.at);
        again.or(self.start).zip(self.end).map_or(String::new(), |(s, e)| match e - s {
            n @ 0..60 => format!("{n} s"),
            n => format!("{} min", (n + 30) / 60),
        })
    }

    /// It did not do what it was due for. That it found nothing to do, or waits
    /// for him, is something else.
    pub fn bad(&self) -> bool {
        ["failed", INTERRUPTED, MISSED, SKIPPED].contains(&self.outcome.as_str()) && !self.dismissed()
    }

    pub fn dismissed(&self) -> bool {
        self.trail.last().is_some_and(|s| s.what == DISMISSED)
    }

    /// He has done something about how it ended: that goes into its trail.
    pub fn then(&mut self, what: &str, why: &str) {
        let end = Step { at: self.end.unwrap_or_default(), what: self.outcome.clone(), why: self.reason.clone() };
        self.trail.extend([end, Step { at: now(), what: what.into(), why: why.into() }]);
    }

    /// Why it needs him, in words.
    pub fn needs(&self) -> String {
        let how = if self.outcome == "failed" { "unfinished, it failed" } else { "unfinished" };
        if self.reason.is_empty() { how.into() } else { format!("{how}: {}", self.reason) }
    }
}

pub fn ledger(dir: &str) -> String {
    format!("{}/runs.jsonl", root(dir))
}

pub fn runs(dir: &str) -> Vec<Run> {
    fs::read_to_string(ledger(dir)).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// The runs of one that stopped short, and that nobody has finished or dismissed since, the
/// latest last. What came after them does not settle it.
pub fn unfinished<'a>(runs: &'a [Run], name: &str) -> Vec<&'a Run> {
    let short = |r: &Run| !r.run_id.is_empty() && ["failed", INTERRUPTED, "blocked-on-owner"].contains(&r.outcome.as_str()) && !r.dismissed();
    runs.iter().filter(|r| r.name == name && short(r) && !runs.iter().any(|o| o.resumed_from == r.run_id)).collect()
}

/// All that happened to a run, with the ones it was started again from.
pub fn steps(runs: &[Run], r: &Run) -> Vec<Step> {
    let before = runs.iter().find(|o| !o.run_id.is_empty() && o.run_id == r.resumed_from);
    let mut all = before.map_or(Vec::new(), |b| steps(runs, b));
    let (what, why) = if before.is_some() { ("started again", &r.run_id) } else { ("started", &String::new()) };
    all.push(Step { at: r.start.unwrap_or_default(), what: what.into(), why: why.clone() });
    all.extend(r.trail.clone());
    if !r.going() && !r.dismissed() {
        all.push(Step { at: r.end.unwrap_or_default(), what: r.outcome.clone(), why: r.reason.clone() });
    }
    all
}

/// The folder of one run.
pub fn folder(dir: &str, run_id: &str) -> String {
    format!("{}/runs/{run_id}", root(dir))
}

/// A name for a run that begins now, and its folder.
pub fn begin(dir: &str, name: &str) -> Result<String, String> {
    make(&format!("{}/runs", root(dir)))?;
    let base = format!("{name}-{}", stamp(now(), c"%Y%m%d-%H%M"));
    let mut id = base.clone();
    let mut n = 1;
    while let Err(e) = fs::DirBuilder::new().mode(0o700).create(folder(dir, &id)) {
        if e.kind() != std::io::ErrorKind::AlreadyExists {
            return Err(format!("cannot make {}: {e}", folder(dir, &id)));
        }
        n += 1;
        id = format!("{base}-{n}");
    }
    Ok(id)
}

/// Put a run in the ledger, in the place of what that said of it before: a
/// reader finds one line for each. Only the daemon writes it.
pub fn record(dir: &str, r: &Run) -> Result<(), String> {
    let path = ledger(dir);
    make(&root(dir))?;
    let line = serde_json::to_string(r).unwrap_or_default();
    let text = fs::read_to_string(&path).unwrap_or_default();
    let own = format!("{{\"run_id\":\"{}\",", r.run_id);
    if r.run_id.is_empty() || !text.lines().any(|l| l.starts_with(&own)) {
        let f = fs::OpenOptions::new().create(true).append(true).mode(0o600).open(&path);
        return f.and_then(|mut f| writeln!(f, "{line}")).map_err(|e| format!("cannot write {path}: {e}"));
    }
    let new: String = text.lines().map(|l| format!("{}\n", if l.starts_with(&own) { &line } else { l })).collect();
    write(&path, new.as_bytes())
}

/// `run.json`, in the run's folder: its line, what it was asked, and what it
/// takes to resume its session.
pub fn keep(dir: &str, r: &Run, asked: &str, session: Option<&agents::Session>) -> Result<(), String> {
    let mut v = json!(r);
    (v["asked"], v["resume"]) = (json!(asked), json!(session));
    write(&format!("{}/run.json", folder(dir, &r.run_id)), &serde_json::to_vec_pretty(&v).unwrap_or_default())
}

/// The session a run was in, if ph had seen it.
pub fn session(dir: &str, run_id: &str) -> Option<agents::Session> {
    let v: Value = serde_json::from_slice(&fs::read(format!("{}/run.json", folder(dir, run_id))).ok()?).ok()?;
    serde_json::from_value(v["resume"].clone()).ok()
}

/// What a run said of itself: one of OUTCOMES, and the rest of the file.
pub fn said(dir: &str, run_id: &str) -> Option<(String, String)> {
    let text = fs::read_to_string(format!("{}/outcome", folder(dir, run_id))).ok()?;
    // Agents write it as a sentence too: "failed: no disk", "Failed, no disk".
    let (word, rest) = text.trim().split_once(|c: char| ":,.;".contains(c) || c.is_whitespace()).unwrap_or((text.trim(), ""));
    let word = word.to_lowercase();
    OUTCOMES.contains(&word.as_str()).then(|| (word, rest.trim().into()))
}

/// A run is over: what it said counts, else how it ended. `why` is for one that did not
/// get to its end: then it has failed, whatever it said before.
pub fn end(dir: &str, r: &mut Run, exit: Option<&str>, why: &str) {
    r.end = Some(now());
    r.exit = exit.and_then(|e| e.parse().ok());
    let bad = match exit {
        Some("0") | None => why.to_string(),
        Some(e) => e.strip_prefix("sig").map_or(format!("exit {e}"), |n| format!("ended by signal {n}")),
    };
    let Some((word, rest)) = said(dir, &r.run_id) else {
        (r.outcome, r.reason) = (if bad.is_empty() { "ok" } else { "failed" }.into(), bad);
        return;
    };
    r.outcome = if why.is_empty() { word.clone() } else { "failed".into() };
    // Anything it likes: the path of a report, numbers as JSON, words.
    let (text, json) = rest.split_at(rest.find('{').unwrap_or(rest.len()));
    match serde_json::Deserializer::from_str(json).into_iter::<Value>().next() {
        Some(Ok(v)) => r.counters = v,
        _ if json.is_empty() => {}
        _ => r.reason = rest.clone(),
    }
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let path: PathBuf = Path::new(&r.folder).join(l);
        if r.report.is_empty() && path.is_file() {
            r.report = path.to_string_lossy().into_owned();
        } else if r.reason.is_empty() {
            r.reason = l.into();
        }
    }
    if !why.is_empty() {
        r.reason = format!("{why}, after it said {word}{}{}", if r.reason.is_empty() { "" } else { ": " }, r.reason);
    } else if r.reason.is_empty() {
        r.reason = bad;
    }
}

/// An alias is another model after an update, and nobody notices.
pub fn whole(model: &str) -> Result<(), String> {
    if model.split('[').next().is_some_and(|m| m.contains(|c: char| c.is_ascii_digit())) {
        return Ok(());
    }
    Err(format!("{model:?} is a short name, which can mean another model tomorrow; say the whole id, like claude-opus-5-6"))
}

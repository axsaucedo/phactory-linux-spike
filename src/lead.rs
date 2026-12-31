// The phantom that is Claude Code itself: his one session behind the φ (core/lead.rs is the way
// in). ph writes its folder when it opens it, ~/.ph/phantom: what it may do,
// and the notes it keeps, which are his and stay. ph tells it the state of things at each
// start and after each compaction (`state`) and with his words only what is new (`news`), so that he never has to brief it, and starts it
// again in its old conversation when it was killed (`run`). Not here: a loop of our own, and
// anything that a session of a project does.
pub mod alarm;
mod first;
pub mod keep;
pub mod log;
pub mod panel;
pub mod wait;

use crate::client;
use serde_json::{Value, json};
use std::fs;
use std::io::{Read, Write};
use std::process::{Command, Stdio};

const MANDATE: &str = include_str!("mandate.md");
/// His notes, and what is in them at first.
const NOTES: [(&str, &str); 5] = [
    ("tasks.md", "# Tasks\n\n## Projects\n\n## Now\n\n## Next\n\n## Waits for you\n\n## Done\n"),
    ("backlog.md", "<!-- Ideas and possible work that nobody has decided on: a heading for each project, a line for each. Nothing here starts without your yes. -->\n<!-- Only the phantom writes here: tell it `later: ...` or `sound before the sidebar`, or leave notes in ph view. -->\n"),
    ("log.md", "# Log\n\nWhat you said (written by ph) and what happened, a line each, in UTC.\n"),
    ("kb/index.md", "# Knowledge base\n\nWhat we know, and why. A page says what is true now, with its date and source. Each page has a line below.\n\n## Decisions\n\n## Learnings\n\n## Projects\n"),
    ("kb/log.md", "# Log\n\nEach learning and each decision, a line each, with the time in UTC and the source.\n"),
];
/// What one that knows them is asked when its talk begins (a new one: first.rs), so that its first words are how things stand. Never again in that talk.
const FIRST: &str = "How do things stand?";
/// Always this one, whatever the default is. The owner, 26 December 2026: "Let's make sure that phantom always starts at least with opus 5.6."
pub const MODEL: &str = "claude-opus-5-6";
/// Claude Code puts more than 10,000 letters of a hook into a file that nobody reads.
const MOST: usize = 9000;

pub fn dir() -> String {
    format!("{}/phantom", client::dir())
}

/// A text of ours for a model, with the folder that this ph has: the staging copy has another.
pub fn here(text: &str) -> String {
    text.replace("~/.ph", &client::dir())
}

pub fn file(name: &str) -> String {
    fs::read_to_string(format!("{}/{name}", dir())).unwrap_or_default()
}

/// MODEL, or what `ph set model=ID` set.
pub fn model() -> String {
    wait::settings()["model"].as_str().unwrap_or(MODEL).into()
}

fn me() -> String {
    std::env::current_exe().map_or("ph".into(), |p| p.to_string_lossy().into_owned())
}

fn knows(command: &str) -> bool {
    crate::rows::COMMANDS.iter().any(|c| c.name() == command)
}

/// Its rights and hooks, for Claude Code.
fn settings() -> String {
    let me = me();
    let hook = json!([{"hooks": [crate::told::hook(&["phantom-state", "--hook"], 30)]}]);
    let mut events = json!({});
    // With this one ph knows a lead that only waits from one that thinks, also where he has no `ph setup --notify`.
    let turn = json!([hook[0], {"hooks": [crate::told::hook(&["hook"], 10)]}]);
    for e in ["UserPromptSubmit", "Stop"] {
        events[e] = json!([turn[0], turn[1], wait::hooked(&me)]);
    }
    events["UserPromptSubmit"].as_array_mut().expect("made above").push(json!({"hooks": [crate::told::hook(&["remind", "phantom"], crate::told::REMINDS)]}));
    // A talk that goes on begins with no turn, and only a turn would have ph wait behind it.
    let mut waits = wait::hooked(&me);
    waits["matcher"] = json!("resume");
    // Each long note by a hook of its own, since Claude Code hands on 10,000 letters of each one.
    let note = |name: &str| crate::told::hook(&["phantom-state", name], 30);
    let all = json!({"hooks": [hook[0]["hooks"][0], note("kb/index.md"), note("tasks.md")]});
    events["SessionStart"] = json!([all, waits]);
    let v = json!({"permissions": rights(), "hooks": events});
    serde_json::to_string_pretty(&v).unwrap_or_default() + "\n"
}

/// What the host user has beside it in place of its tasks (`panel=`), which it may also fill: with these five and nothing more of that
/// program, and only if the command is a path and plain words, in quotes or not, since a sign of the shell would mean more in a rule.
fn floor() -> Option<String> {
    panel::other().filter(|p| p.contains('/') && p.chars().all(|c| c.is_ascii_alphanumeric() || "/._- '".contains(c)))
}

/// The folder of the Phactory Floor that stands there, and not of another program.
pub fn floor_dir() -> Option<String> {
    Some(floor()?.trim_matches('\'').strip_suffix("/bin/board")?.into())
}

/// The programs of ph that it may call, and where it may write. All else is refused without
/// asking: a question of its own would stand on a screen that he opens to hear how things are.
/// No clock either: ph wakes it (wait.rs), and each look on a clock costs the whole talk.
fn rights() -> Value {
    let me = me();
    let floor = floor().into_iter().flat_map(|p| ["add *", "end *", "ls", "top *", "back *"].map(|w| format!("Bash({p} {w})")));
    let allow = ["Read", "Glob", "Grep", "Agent", "Edit(**)", "Bash(ph *)", "Bash(date *)", "Bash(date)"].map(String::from).into_iter().chain([format!("Bash({me} *)")]).chain(floor);
    // What it says to a session goes by `ph tell`, which types nothing into an open question. These could answer one.
    let typed = ["Bash(ph send *)", "Bash(ph press *)", "Bash(ph do *)"].into_iter().filter(|_| knows("tell"));
    let deny = ["Edit(log.jsonl)", "ScheduleWakeup", "CronCreate", "Workflow", "Edit(CLAUDE.md)", "Edit(.claude/**)", "Bash(ph setup *)", "Bash(ph kill-server *)", "Bash(ph kill-server)"].into_iter().chain(typed).map(String::from);
    json!({"defaultMode": "dontAsk", "allow": allow.collect::<Vec<_>>(), "deny": deny.chain([format!("Edit(/{})", client::mandate()), format!("Edit(/{})", client::ledger())]).collect::<Vec<_>>()})
}

fn put(name: &str, text: &str, ours: bool) -> Result<String, String> {
    let path = format!("{}/{name}", dir());
    match fs::read_to_string(&path) {
        Ok(old) if old == text || !ours => Ok(format!("already there, not changed: {path}\n")),
        _ => fs::write(&path, text).map(|_| format!("wrote {path}\n")).map_err(|e| format!("cannot write {path}: {e}")),
    }
}

/// His notes. What is there stays.
pub fn notes() -> Result<String, String> {
    fs::create_dir_all(format!("{}/kb", dir())).map_err(|e| format!("cannot make {}/kb: {e}", dir()))?;
    NOTES.iter().map(|(name, text)| put(name, text, false)).collect()
}

/// A mandate and its ledger, if there is none: `ph setup` and the phantom's start do it, so that it is no errand of his.
/// One that is there is his, and a new file is the only thing this can write. Says what it wrote.
pub fn mandate() -> Result<String, String> {
    let new = |path: &str, text: &str| match fs::OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut f) => f.write_all(text.as_bytes()).map(|_| true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }.map_err(|e| format!("cannot write {path}: {e}"));
    let (path, ledger) = (client::mandate(), client::ledger());
    fs::create_dir_all(client::dir()).map_err(|e| format!("cannot make {}: {e}", client::dir()))?;
    if !new(&path, &here(MANDATE))? {
        return Ok(String::new());
    }
    new(&ledger, "")?;
    Ok(format!("wrote {path}: what the phantom may approve for you, as yet only research that costs nothing. Change it in your editor; to read it: ph view {path}\n"))
}

/// `ph setup --undo`: both go if he has never changed a word of it and no yes was given. Else they are his and stay.
pub fn no_mandate() -> String {
    let same = |path: &str, text: &str| fs::read_to_string(path).is_ok_and(|t| t == text);
    let (path, ledger) = (client::mandate(), client::ledger());
    if !same(&path, &here(MANDATE)) || !same(&ledger, "") || fs::remove_file(&path).and_then(|_| fs::remove_file(&ledger)).is_err() {
        return String::new();
    }
    format!("deleted {path}, which you had not changed, and its empty ledger\n")
}

/// The page that ph wrote into the phantom's folder until its text came by a flag: the first line, and the sums of what stood there
/// with a program beside the phantom and without one. ph takes out what it wrote. One that somebody changed is theirs, and is put
/// aside, since it would speak against the new text; the phantom says so (`state`).
const PAGE: &str = "# Master Orchestrator Session: How to Do Each Part, Step by Step\n";
const PAGES: [u64; 2] = [0x198d_4140_b569_52a9, 0xb4b3_45ec_dfd0_b8ef];
const ASIDE: &str = "CLAUDE.md.before";

fn no_page() -> Result<String, String> {
    let (text, path) = (file("CLAUDE.md"), format!("{}/CLAUDE.md", dir()));
    if !text.starts_with(PAGE) {
        return Ok(String::new());
    }
    let as_made = floor().map_or(text.clone(), |f| text.replace(&f, "FLOOR")).replace(&client::dir(), "~/.ph");
    let sum = as_made.bytes().fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let (done, said) = if PAGES.contains(&sum) { (fs::remove_file(&path), format!("deleted {path}, which ph had written\n")) } else { (fs::rename(&path, format!("{}/{ASIDE}", dir())), format!("put {path} aside as {ASIDE}, since somebody had changed it\n")) };
    done.map(|()| said).map_err(|e| format!("cannot take out {path}: {e}"))
}

/// All that it needs, put in place each time ph opens it, so that he has no step to take: what is ph's is
/// written anew, as after an upgrade, and his notes never are.
fn place() -> Result<String, String> {
    let d = dir();
    let mut said = notes()? + &mandate()?;
    fs::create_dir_all(format!("{d}/.claude")).map_err(|e| format!("cannot make {d}: {e}"))?;
    // The program beside it may be another one than at the last start.
    crate::told::write()?;
    said += &(no_page()? + &put(".claude/settings.json", &settings(), true)?);
    Ok(said)
}

/// `ph setup --phantom`: the same without opening it, and it is chosen.
pub fn setup() -> Result<String, String> {
    let said = place()?;
    client::ensure_daemon()?;
    let how = client::ask(json!({"op": "set", "argv": ["phantom=claude"]})).map_err(|e| format!("{said}{e}"))?;
    Ok(format!("{said}{how}\nClaude Code asks once whether you trust that folder.\n"))
}

/// `ph setup --undo phantom`: ph's file goes, his notes stay.
pub fn undo() -> Result<String, String> {
    let d = dir();
    let mut said = String::new();
    if fs::remove_file(format!("{d}/.claude/settings.json")).is_ok() {
        said += &format!("deleted {d}/.claude/settings.json\n");
    }
    let _ = fs::remove_dir(format!("{d}/.claude"));
    client::ask(json!({"op": "set", "argv": ["phantom=off"]}))?;
    Ok(if said.is_empty() { "nothing to take out\n".into() } else { format!("{said}ph has no phantom now. Your notes stay in {d}\n") })
}

/// The command that ph runs for φ: a pane called `phantom`, with `run` in it.
pub fn open() -> Result<(), String> {
    notes()?;
    client::ask(json!({"op": "newtab", "cwd": dir(), "name": client::PHANTOM, "argv": [me(), "phantom-run"], "no_focus": true})).map(|_| ())
}

/// Runs Claude Code in this pane, always in the one conversation of the phantom. However it ends, the daemon runs this again
/// (core/lead.rs, `fell`).
pub fn run() -> i32 {
    if let Err(e) = place() {
        eprintln!("ph: {e}");
        return 1;
    }
    let d = dir();
    // One that was started and said nothing yet, as when they did not trust the folder, had its Enter.
    let folders = (!first::met()).then(first::folders);
    if folders.is_some() && file(".session").trim().is_empty() && !first::card() {
        return 0;
    }
    let id = fs::read_to_string(format!("{d}/.session")).ok().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| {
        let new = Command::new("/usr/bin/uuidgen").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_lowercase()).unwrap_or_default();
        let _ = fs::write(format!("{d}/.session"), &new);
        new
    });
    // A conversation in which nothing was said is not on the disk, and its id can be used again.
    let old = fs::metadata(file(".transcript").trim()).is_ok();
    // An old one is asked nothing: each start of ph and each time he opens it again would put the question in his chat.
    // The hook still tells it the state, and waits for what needs him.
    // Its notes may have come back from a backup while the card stood there.
    let ask = folders.filter(|_| !first::met()).map_or(FIRST.into(), |f| first::question(&f));
    let (which, ask) = if old { ("--resume", None) } else { ("--session-id", Some(ask)) };
    let how = [which, id.trim(), "--name", client::PHANTOM, "--append-system-prompt", &crate::told::level(client::PHANTOM)].map(String::from).into_iter().chain(ask);
    let ended = Command::new("claude").args(["--model", &model()]).args(how).current_dir(&d).status();
    let status = match ended {
        Ok(s) if s.success() => return 0,
        Ok(s) => s.to_string(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("\r\nph: Claude Code is not installed, or `claude` is not on the PATH. Only the phantom needs it, and all else works without.");
            return 1;
        }
        Err(e) => e.to_string(),
    };
    // What a killed program leaves of the terminal's settings.
    let _ = Command::new("/bin/stty").arg("sane").status();
    eprintln!("\r\nph: claude ended with {status}. {}", login(Command::new("claude")).unwrap_or_default());
    1
}

/// What is wrong with his login, if something is. After a sign-out from the Mac the programs that
/// ph had started are in no session of his any more: they have no name for him and no keychain.
fn login(claude: Command) -> Option<String> {
    let cure = "The host user has to run `ph restart` in a new terminal window. Until then sessions may look busy and cannot work.";
    let say = |c: &str, a: &[&str]| Command::new(c).args(a).stdin(Stdio::null()).stderr(Stdio::null()).output().map(|o| (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned()));
    if say("/usr/bin/id", &["-un"]).is_ok_and(|(_, name)| name.trim().parse::<u32>().is_ok()) {
        return Some(format!("ph has lost the login of the host user, as after a sign-out from the Mac. {cure}"));
    }
    match auth(claude) {
        Some((ok, out)) if !ok || out => Some(format!("Claude Code is not logged in. If the host user was signed out of the Mac: {cure} Otherwise they log in with `claude auth login`.")),
        _ => None,
    }
}

/// Whether `claude auth status` ended well, and whether it says that nobody is logged in. None if it cannot be run.
fn auth(mut claude: Command) -> Option<(bool, bool)> {
    let o = claude.args(["auth", "status"]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    Some((o.status.success(), String::from_utf8_lossy(&o.stdout).replace(' ', "").contains("\"loggedIn\":false")))
}

/// One line on one pane, cut where a person would stop reading.
fn line(p: &Value) -> String {
    let text = |k: &str| p[k].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let waits = p["children"].as_array().map_or(0, Vec::len);
    // Of one that has ended: with ph done its message is what shows it.
    let silent = if p["shown"] == "done" && p["why_done"] == "" { "it did not say how it ended" } else { "" };
    let either = [("yes", text("yes")), ("no", text("no"))].iter().filter(|e| !e.1.is_empty()).map(|(k, t)| format!("{k}: {t}")).collect::<Vec<_>>().join(", ");
    let mut parts = vec![text("about"), text("needs"), either, text("msg"), silent.into()];
    parts.retain(|t| !t.is_empty());
    parts.dedup(); // a need is the message too, while nothing else is
    let said = parts.iter().map(|t| t.chars().take(160).collect::<String>()).collect::<Vec<_>>().join(" | ");
    let folder = p["cwd"].as_str().unwrap_or("");
    // A time and no count of minutes: a line that says nothing new is then the same text as the last time, and is not told again.
    let now = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs() as i64);
    let since = p["waiting_since"].as_i64().map(|t| format!(", waits since {} UTC", crate::temp::clock_at(t, if now - t < 20 * 3600 { c"%H:%M" } else { c"%Y-%m-%d %H:%M" }, true))).unwrap_or_default();
    // His word for it is the name of its tab.
    let name = [p["name"].as_str().unwrap_or(""), p["tab"].as_str().unwrap_or("")];
    let yours = match p["parent"].as_str().unwrap_or("") {
        "" => String::new(),
        by if by == client::my_pane() => ", started by you".into(),
        by => format!(", worker of {by}"),
    };
    format!("- {}{} ({}{}{since}{yours}){}{said}\n", name[0], if name[1].is_empty() || name[0] == name[1] { String::new() } else { format!(" \"{}\"", name[1]) }, folder.rsplit('/').next().unwrap_or(""), if waits > 0 { format!(", +{waits}") } else { String::new() }, if said.is_empty() { "" } else { ": " })
}

/// The first line of all that it is told: the time and the numbers.
fn head(title: &str, told: &[&Value]) -> String {
    let at_work = told.iter().filter(|p| !needs(p) && p["shown"] == "working").count();
    format!("# {title}, from ph at {} UTC. Now: sessions {}, need the host user {}, at work {at_work}.\n", crate::temp::clock(c"%Y-%m-%d %H:%M", true), told.len(), told.iter().filter(|p| needs(p)).count())
}

fn gone() -> String {
    login(Command::new("claude")).map(|l| format!("\n## THE LOGIN IS GONE\n{l}\n")).unwrap_or_default()
}

/// The first `most` bytes of a text in whole lines, and where the rest is.
fn cut(text: &str, most: usize, rest: &str) -> String {
    if text.len() <= most {
        return text.into();
    }
    let end = text[..text.floor_char_boundary(most)].rfind('\n').map_or(0, |i| i + 1);
    format!("{}(cut here: {rest})\n", &text[..end])
}

/// The last yes given in his name, a line each.
fn yes() -> Vec<String> {
    let ledger = fs::read_to_string(client::ledger()).unwrap_or_default();
    let yes: Vec<&str> = ledger.lines().filter(|l| !l.trim().is_empty()).collect();
    yes[yes.len().saturating_sub(5)..].iter().map(|l| (*l).into()).collect()
}

/// How things stand, for the lead to read at a start and after a compaction: what it may approve, the sessions, and the last of its
/// log. What it must not miss comes first, and a part that is too long is cut by itself and says where the rest is.
fn now() -> String {
    let panes = panes();
    let mut out = gone();
    // Named and shown here: it looked for them in its own folder, and said that there was no yes.
    let yes = yes();
    let new = if fs::read_to_string(client::mandate()).is_ok_and(|t| t == here(MANDATE)) { " It is still as ph wrote it: tell the host user once that it is there for them to change." } else { "" };
    // With its lines, or it reads the file before each yes, which is a step more.
    let mandate = fs::read_to_string(client::mandate()).unwrap_or_default();
    let lines: String = mandate.lines().filter(|l| l.contains("Who:") || l.starts_with(|c: char| c.is_ascii_digit())).map(|l| format!("{l}\n")).collect();
    out += &format!("\n## Yes in the name of the host user\nBy {}.{new}\n{}The last ones in {}:\n{}\n", client::mandate(), cut(&lines, 3000, "read the rest in that file"), client::ledger(), if yes.is_empty() { "none so far".into() } else { cut(&yes.join("\n"), 1000, "read the rest there") });
    if fs::exists(format!("{}/{ASIDE}", dir())).is_ok_and(|there| there) {
        out += &format!("\n## A page that ph put aside\n{}/{ASIDE} was your CLAUDE.md, and somebody had changed it. Tell the host user once, so that they take from it what they want to keep.\n", dir());
    }
    out += &cut(&listed(false), MOST.saturating_sub(out.len() + 2500), "ph ls --screens has every session");
    // The latest line is the last.
    let log = lately();
    let from = log.len().saturating_sub(2000);
    let last = if from == 0 { &log[..] } else { log[log.ceil_char_boundary(from)..].split_once('\n').map_or("", |l| l.1) };
    out += &format!("\n## The last of your log.md\n{last}\n");
    head("How things stand", &told(&panes)) + &out
}

/// One of its notes, for the same moment: `ph phantom-state tasks.md` and `kb/index.md`, so that it looks there before it answers from
/// memory. Of the tasks not what stands under Projects, which it reads in the file when it needs it.
pub fn noted(name: &str) -> String {
    let mut under = false;
    let lines: String = file(name).lines().filter(|l| { if l.starts_with("## ") { under = l.trim() == "## Projects"; } !under && !l.starts_with("# ") && !l.trim().is_empty() }).map(|l| format!("{l}\n")).collect();
    if lines.is_empty() { String::new() } else { format!("\n## Your {name}\n{}", cut(&lines, MOST, &format!("read the rest in {}/{name}, and shorten it", dir()))) }
}

/// `ph phantom-state`: all that it is given at a start.
pub fn state() -> String {
    now() + &noted("kb/index.md") + &noted("tasks.md")
}

/// With his words: the first line, and under it only what differs from `known`, which is what it was told the last
/// time. A session that is not named is as it was, so each old copy in its talk stays short.
fn news(known: &str, facts: &[(String, String)], panes: &[Value]) -> String {
    let known: Vec<(&str, &str)> = known.lines().filter_map(|l| l.split_once('\t')).collect();
    let mut new: String = facts.iter().filter(|(name, text)| !known.contains(&(name.as_str(), text.as_str()))).map(|(_, text)| format!("- {text}\n")).collect();
    let mut closed: Vec<&str> = known.iter().map(|k| k.0).filter(|name| !name.is_empty() && !facts.iter().any(|f| f.0 == *name)).collect();
    closed.dedup();
    closed.iter().for_each(|name| new += &format!("- {name}: closed\n"));
    let out = gone() + &if new.is_empty() { String::new() } else { format!("\n## New since you last heard\n{new}") };
    head("Only what is new, the rest is as before (ph ls --screens)", &told(panes)) + &cut(&out, MOST, "ph ls --screens has every session")
}

/// The sessions that it hears of: the agents, and a shell only when it needs him.
fn told(panes: &[Value]) -> Vec<&Value> {
    panes.iter().filter(|p| needs(p) || !["unknown", "none"].contains(&p["shown"].as_str().unwrap_or(""))).collect()
}

/// What it is told again when it changes, a line each: every session under its title, with its name before it so that
/// one that is closed can be said, and the last yes given in his name.
fn facts(panes: &[Value]) -> Vec<(String, String)> {
    let title = |p: &Value| GROUPS.iter().find(|(_, of)| if of.is_empty() { needs(p) } else { p["shown"] == *of }).map_or("", |g| g.0);
    let sessions = told(panes).into_iter().map(|p| (p["name"].as_str().unwrap_or("").to_string(), format!("{}: {}", title(p), line(p).trim_start_matches("- ").trim_end())));
    sessions.chain(yes().into_iter().map(|l| (String::new(), format!("Yes in the name of the host user: {l}")))).collect()
}

/// The titles under which the sessions stand, and the state that each is for. The first is for all that need him.
const GROUPS: [(&str, &str); 7] = [("Needs the host user", ""), ("At work (working)", "working"), ("Stopped, and the host user may not have seen it (done)", "done"), ("Ended with an error (error)", "error"), ("At rest (idle)", "idle"), ("An agent that has not said its state (unknown)", "unknown"), ("A shell or another program (none)", "none")];

fn needs(p: &Value) -> bool {
    p["shown"] == "blocked" || p["needs"].as_str().is_some_and(|n| !n.is_empty())
}

fn snapshot() -> Value {
    client::ask(json!({"op": "state"})).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// All panes but the lead's.
fn panes() -> Vec<Value> {
    snapshot()["tabs"].as_array().into_iter().flatten().filter(|t| t["phantom"] != true).flat_map(|t| {
        let mut panes = t["panes"].as_array().cloned().unwrap_or_default();
        panes.iter_mut().for_each(|p| p["tab"] = t["name"].clone());
        panes
    }).filter(|p| p["name"] != client::PHANTOM).collect()
}

/// `ph ls --screens`: all that says what is running, in one call: each session with its subagents, the last commit where it
/// works and the end of its screen, and the automations. One look had been a call for the list, one for the screens and
/// one for the automations, and the owner, 26 December 2026: "it seems every single step does ask for multiple steps so
/// let's make sure things are fast".
pub fn screens() -> String {
    let auto = crate::auto::cli::run(&[]).unwrap_or_else(|e| e);
    format!("{}\n## Automations\n{auto}\n", listed(true)).trim_start().into()
}

/// What stands under a session's line there. One at rest has said its last word, so a few lines do.
fn under(p: &Value, commits: &mut std::collections::BTreeMap<String, String>) -> String {
    let cut = |t: &str| t.chars().take(160).collect::<String>();
    let mut out = String::new();
    for c in p["children"].as_array().into_iter().flatten() {
        let text = |k: &str| client::one_line(c[k].as_str().unwrap_or(""));
        out += cut(&format!("    subagent {}: {} since {} {}", text("name"), text("state"), crate::auto::clock(c["since"].as_i64().unwrap_or(0)), text("question"))).trim_end();
        out.push('\n');
    }
    let folder = p["cwd"].as_str().unwrap_or("").to_string();
    let commit = commits.entry(folder.clone()).or_insert_with(|| {
        let o = Command::new("git").args(["-C", &folder, "log", "-1", "--format=%h %cr: %s"]).stdin(Stdio::null()).output();
        o.map(|o| cut(String::from_utf8_lossy(&o.stdout).trim())).unwrap_or_default()
    });
    if !commit.is_empty() {
        out += &format!("    last commit there: {commit}\n");
    }
    // What a "done" is held against: a file that it names and that is not there is how a false one is found.
    if p["shown"] == "done" || p["shown"] == "idle" {
        let mut names: Vec<String> = fs::read_dir(&folder).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned() + if e.path().is_dir() { "/" } else { "" }).filter(|n| !n.starts_with('.')).collect();
        names.sort();
        names.truncate(40);
        out += &format!("    in its folder: {}\n", names.join(" "));
    }
    let lines: Vec<&str> = p["text"].as_str().unwrap_or("").lines().map(str::trim_end).filter(|l| !l.is_empty()).collect();
    let most = if p["shown"] == "idle" { 3 } else { 12 };
    lines[lines.len().saturating_sub(most)..].iter().for_each(|l| out += &format!("    | {}\n", cut(l)));
    out
}

/// The sessions, by what they want of him, the longest wait first. With `look`, what stands under each.
fn listed(look: bool) -> String {
    let mut commits = Default::default();
    let (mut out, mut panes) = (String::new(), panes());
    panes.sort_by_key(|p| p["waiting_since"].as_i64().unwrap_or(i64::MAX)); // the longest wait first
    for (title, of) in GROUPS {
        if !look && ["unknown", "none"].contains(&of) {
            continue;
        }
        let rows: String = panes.iter().filter(|p| if of.is_empty() { needs(p) } else { !needs(p) && p["shown"] == of }).map(|p| line(p) + &if look { under(p, &mut commits) } else { String::new() }).collect();
        if !rows.is_empty() {
            out += &format!("\n## {title}\n{rows}");
        }
    }
    if panes.is_empty() {
        out += "\nNo session is open.\n";
    }
    out
}

/// What he typed goes into its log.md, by ph and not by the model, which forgets: a new start then still knows what he
/// said. Not what another session or a program put in the box.
fn note(given: &Value) {
    let said = given["prompt"].as_str().unwrap_or("");
    if given["hook_event_name"] != "UserPromptSubmit" || log::who(said) != "he" {
        return;
    }
    he_said(said);
}

/// A line of log.md for what he said, with the time: every word of it, however long.
fn he_said(what: &str) {
    let line = format!("- {} UTC, the host user said: {}\n", crate::temp::clock(c"%Y-%m-%d %H:%M", true), client::flat(what));
    let _ = fs::OpenOptions::new().create(true).append(true).open(format!("{}/log.md", dir())).and_then(|mut f| f.write_all(line.as_bytes()));
}

/// The last of log.md, a line each.
fn lately() -> String {
    let log = file("log.md");
    let last: Vec<String> = log.lines().filter(|l| l.starts_with("- ")).map(|l| if l.chars().nth(300).is_some() { l.chars().take(300).chain(" … (cut here, whole in log.md)".chars()).collect() } else { l.into() }).collect();
    last[last.len().saturating_sub(12)..].join("\n")
}

/// `ph phantom-state`, and with --hook what Claude Code runs at its starts, after a compaction and with
/// his words. With his words it is one line and what is new since the last time, else the whole state.
pub fn tell(hook: bool) {
    let mut given = String::new();
    if hook {
        let _ = std::io::stdin().read_to_string(&mut given);
    }
    let given: Value = serde_json::from_str(&given).unwrap_or_default();
    if hook {
        // Of the talk before too, if this is the start of another. A log that fails must not stop a turn.
        let _ = log::gather();
        note(&given);
    }
    if given["hook_event_name"] == "Stop" {
        keep::save();
        return;
    }
    // Asked for before the sessions, so that nothing falls between the two.
    let since = snapshot()["since"].as_u64().unwrap_or(0);
    let panes = panes();
    let facts = facts(&panes);
    let text = if given["hook_event_name"] == "UserPromptSubmit" { news(&file(".said"), &facts, &panes) } else if hook { now() } else { state() };
    if hook {
        if given["hook_event_name"] == "SessionStart" {
            wait::begins(since);
        }
        wait::tell_ended();
        let _ = fs::write(format!("{}/.transcript", dir()), given["transcript_path"].as_str().unwrap_or(""));
        let _ = fs::write(format!("{}/.said", dir()), facts.iter().map(|(name, text)| format!("{name}\t{text}\n")).collect::<String>());
    }
    print!("{text}");
}

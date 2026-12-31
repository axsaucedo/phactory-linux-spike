// What ph setup changes for his agents: the standing rules in what they read, Claude Code's
// hooks that tell ph how a turn stands, a hook of his own that shows notifications too, and
// whether Claude Code trusts ph's folder.
use super::apart;
use super::files::{Change, comment, edit, folder, his, home, read, short, told, words};
use super::{Look, State, State::*};
use crate::{client, notify, permit};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

// ---- what they read ----

const BEGIN: &str = "<!-- Added by `ph setup --agents`. `ph setup --undo agents` takes it out again. -->";

const END: &str = "<!-- /ph -->";
/// The standing rules that every session has from its start: that it is in ph and how it behaves, and no
/// copy of the skill, which says how a job is done: that comes from the ph that runs, so it is never out of date.
/// Their last lines are what loads it, since Codex lists only the name of a skill. In all sessions, so keep them short.
const RULES: &str = crate::told::RULES;

/// The instructions that each agent he has reads in every project, whether they
/// are there or not. Codex reads one of two.
pub fn instructions() -> Vec<String> {
    let home = home();
    let dir = |var: &str, name: &str| Some(folder(var, format!("{home}/{name}"))).filter(|d| Path::new(d).is_dir());
    let codex = |d: String| {
        let over = format!("{d}/AGENTS.override.md");
        if fs::metadata(&over).is_ok_and(|m| m.len() > 0) { over } else { format!("{d}/AGENTS.md") }
    };
    let claude = dir("CLAUDE_CONFIG_DIR", ".claude").map(|d| format!("{d}/CLAUDE.md"));
    claude.into_iter().chain(dir("CODEX_HOME", ".codex").map(codex)).chain(dir("COPILOT_HOME", ".copilot").map(|d| format!("{d}/copilot-instructions.md"))).collect()
}

/// Codex may read the other one of its two by the time that something is taken out.
pub fn other_instructions() -> Vec<String> {
    instructions().iter().filter_map(|f| f.strip_suffix("AGENTS.override.md").map(|d| format!("{d}AGENTS.md"))).collect()
}

/// Where our lines are in a file of his, the two marks included.
fn section(text: &str) -> Option<(usize, usize)> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let from = lines.iter().position(|l| *l == BEGIN)?;
    Some((from, from + lines[from..].iter().position(|l| *l == END)?))
}

/// `text` with the rules between their two marks, in the place of others of ph, or at the end.
fn with_rules(file: &str, text: &str) -> Result<String, String> {
    let at = section(text);
    if at.is_none() && text.contains(BEGIN) {
        return Err(format!("{} has the first line of what ph setup adds and not the last, {END}. Put that back, or take the rest out", told(file)));
    }
    if at.is_some_and(|(a, b)| text.split('\n').skip(a + 1).take(b - a - 1).eq(RULES.lines())) {
        return Ok(text.into());
    }
    let new = [BEGIN].into_iter().chain(RULES.lines()).chain([END]).map(String::from);
    Ok(edit(text, |lines| match at {
        Some((a, b)) => drop(lines.splice(a..=b, new)),
        None => {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.extend(new);
        }
    }))
}

fn without_rules(text: &str) -> String {
    let Some((a, b)) = section(text) else { return text.into() };
    edit(text, |lines| {
        // With the blank line that came with it.
        let a = a - (a > 0 && lines[a - 1].is_empty()) as usize;
        lines.drain(a..=b);
    })
}

pub fn rules() -> Result<Look, String> {
    let files = instructions();
    if files.is_empty() {
        return Ok(Look::new(NotApplicable, "you have no folder of Claude Code, Codex or Copilot".into()));
    }
    let (mut changes, mut new, mut old) = (Vec::new(), Vec::new(), Vec::new());
    for f in &files {
        let text = read(f)?;
        if let Some(c) = his(f, &text, with_rules(f, &text)?) {
            changes.push(c);
            if text.contains(BEGIN) { old.push(told(f)) } else { new.push(told(f)) }
        }
    }
    let (state, about) = match (new.is_empty(), old.is_empty()) {
        (true, true) => (Done, files.iter().map(|f| told(f)).collect::<Vec<_>>().join("\n")),
        (true, false) => (Differs, format!("from another ph: {}", old.join("\n"))),
        _ => (Missing, format!("nothing about ph in {}", new.join("\n"))),
    };
    Ok(Look { state, about, changes })
}

pub fn no_rules() -> Result<Vec<Change>, String> {
    let mut all = Vec::new();
    for f in instructions().into_iter().chain(other_instructions()) {
        let text = read(&f)?;
        all.extend(his(&f, &text, without_rules(&text)));
    }
    Ok(all)
}

// ---- Claude Code ----

/// The folder whose trust covers ph's own: Claude Code asks for a folder
/// unless it, or one above it, has been trusted. In a repository it looks no
/// higher than the repository (seen with 2.1.357).
pub fn trusted() -> Option<String> {
    let file = format!("{}/.claude.json", folder("CLAUDE_CONFIG_DIR", home()));
    let known: Value = serde_json::from_str(&fs::read_to_string(file).ok()?).ok()?;
    let dir = fs::canonicalize(client::dir()).unwrap_or_else(|_| client::dir().into());
    let top = dir.ancestors().position(|d| d.join(".git").exists()).unwrap_or(usize::MAX);
    dir.ancestors().take(top.saturating_add(1)).map(|d| d.to_string_lossy().into_owned()).find(|d| known["projects"][d]["hasTrustDialogAccepted"] == true)
}

/// Claude Code reports `working` while anything runs behind it, also when it has
/// ended its turn, and also of a subagent that waits for a permission. It says nothing of
/// a prompt of its sandbox. These events
/// tell ph (client.rs, `hook`). In the
/// background, so that a turn never waits for us; nothing outside a pane.
const TURNS: [&str; 4] = ["UserPromptSubmit", "Stop", "PermissionRequest", "Notification"];
const TELL: &str = r#"{"hooks": [{"type": "command", "command": "[ -z \"$PH_PANE\" ] || ph hook || true", "async": true, "timeout": 10}]}"#;

/// The one that Claude Code waits for: it holds a permission question until it is answered on the Phactory Floor (permit.rs). Without an
/// answer it says nothing, and Claude Code asks in its own pane.
fn tell_of(event: &str) -> Value {
    let mut v: Value = serde_json::from_str(TELL).unwrap_or_default();
    if event == "PermissionRequest" {
        v["hooks"][0] = json!({"type": "command", "command": "[ -z \"$PH_PANE\" ] || ph hook --hold || true", "timeout": permit::HOLD});
    }
    v
}

/// The rules by which Claude Code asks before the acts that come to the Phactory Floor. Without them its own check decides alone,
/// and the hook is never asked.
fn ask_rules() -> Vec<Value> {
    permit::ACTS.iter().map(|a| json!(format!("Bash({a})"))).collect()
}

/// Claude Code's settings, if he has Claude Code and this is the real ph.
pub fn settings() -> Option<String> {
    let dir = folder("CLAUDE_CONFIG_DIR", format!("{}/.claude", home()));
    (!apart() && Path::new(&dir).is_dir()).then(|| format!("{dir}/settings.json"))
}

/// Whether an entry among the hooks of an event is ph's.
fn is_ours(entry: &Value) -> bool {
    entry["hooks"].as_array().is_some_and(|h| h.len() == 1 && h[0]["command"].as_str().is_some_and(|c| c.contains("ph hook")))
}

/// His settings, once it is sure that their hooks are laid out as Claude Code has them.
fn parsed(file: &str, text: &str) -> Result<Value, String> {
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    let v: Value = serde_json::from_str(text).map_err(|e| format!("{} is no JSON: {e}", told(file)))?;
    let odd = v.get("hooks").is_some_and(|h| !h.is_object() || TURNS.iter().any(|e| h.get(e).is_some_and(|g| !g.is_array())))
        || v.get("permissions").is_some_and(|p| !p.is_object() || p.get("ask").is_some_and(|a| !a.is_array()));
    if !v.is_object() || odd {
        return Err(format!("the hooks or permissions in {} are not laid out as Claude Code has them", told(file)));
    }
    Ok(v)
}

/// Our four hooks in his settings, and what Claude Code cannot tell ph without those that are
/// missing. Empty if nothing is.
pub fn hooks() -> Result<(Vec<Change>, String), String> {
    let Some(file) = settings() else { return Ok(Default::default()) };
    let text = read(&file)?;
    let mut v = parsed(&file, &text)?;
    let missing: Vec<&str> = TURNS.into_iter().filter(|e| !v["hooks"][e].as_array().is_some_and(|l| l.iter().any(|h| is_ours(h) && h["hooks"][0]["command"] == tell_of(e)["hooks"][0]["command"]))).collect();
    let unasked: Vec<Value> = ask_rules().into_iter().filter(|r| !v["permissions"]["ask"].as_array().is_some_and(|a| a.contains(r))).collect();
    let what = match missing[..] {
        [] if unasked.is_empty() => return Ok(Default::default()),
        [] => "that something is about to go public, be deleted, released or force-pushed",
        ["Notification"] => "that a prompt of Claude Code's sandbox waits for you",
        ["PermissionRequest"] => "what Claude Code asks a permission for, to have it answered on the Phactory Floor",
        ["PermissionRequest", ..] => "which subagent of Claude Code waits for you",
        _ => "that Claude Code waits for you while something runs behind it",
    };
    for e in missing {
        let ours = tell_of(e);
        match v["hooks"][e].as_array_mut() {
            // In place of the one that only told of a question.
            Some(l) => match l.iter_mut().find(|h| is_ours(h)) {
                Some(old) => *old = ours,
                None => l.push(ours),
            },
            None => v["hooks"][e] = json!([ours]),
        }
    }
    if !unasked.is_empty() {
        match v["permissions"]["ask"].as_array_mut() {
            Some(l) => l.extend(unasked),
            None => v["permissions"]["ask"] = json!(unasked),
        }
    }
    Ok((his(&file, &text, format!("{v:#}\n")).into_iter().collect(), format!("not all that ph needs is in {}, so ph cannot tell {what}", told(&file))))
}

pub fn no_hooks() -> Result<Vec<Change>, String> {
    let Some(file) = settings() else { return Ok(Vec::new()) };
    let text = read(&file)?;
    // What is no JSON has nothing of ours that we could find.
    let Ok(mut v) = parsed(&file, &text) else { return Ok(Vec::new()) };
    let was = v.clone();
    if let Some(all) = v.get_mut("hooks").and_then(Value::as_object_mut) {
        all.retain(|_, list| {
            let Some(l) = list.as_array_mut() else { return true };
            let had = l.len();
            l.retain(|e| !is_ours(e));
            l.len() == had || !l.is_empty()
        });
        if all.is_empty() && v != was {
            v.as_object_mut().map(|o| o.remove("hooks"));
        }
    }
    let ours = ask_rules();
    if let Some(p) = v.get_mut("permissions").and_then(Value::as_object_mut) {
        let had = p.get("ask").and_then(Value::as_array).map_or(0, Vec::len);
        if let Some(l) = p.get_mut("ask").and_then(Value::as_array_mut) {
            l.retain(|r| !ours.contains(r));
        }
        if had > 0 && p["ask"] == json!([]) {
            p.remove("ask");
            if p.is_empty() {
                v.as_object_mut().map(|o| o.remove("permissions"));
            }
        }
    }
    Ok(if v == was { Vec::new() } else { his(&file, &text, format!("{v:#}\n")).into_iter().collect() })
}

/// The scripts, or commands in the settings, by which hooks of his own show a notification when
/// Claude Code waits or has finished. A hook that does something else on them does not count.
fn own_hooks() -> Vec<String> {
    let shows = |t: &str| t.lines().any(|l| !comment(l) && ["terminal-notifier", "display notification", "notify-send", "alerter ", "growlnotify"].iter().any(|w| l.contains(w)));
    let file = format!("{}/settings.json", folder("CLAUDE_CONFIG_DIR", format!("{}/.claude", home())));
    let set: Value = fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut own = Vec::new();
    for h in ["Notification", "Stop"].iter().flat_map(|e| list(&set["hooks"][e])).flat_map(|g| list(&g["hooks"])) {
        let command = h["command"].as_str().unwrap_or("");
        if shows(command) {
            own.push(command.into());
        } else {
            own.extend(words(command).filter(|w| w.starts_with('/') && fs::read_to_string(w).is_ok_and(|t| t.len() < 256 << 10 && shows(&t))));
        }
    }
    own.sort();
    own.dedup();
    own
}

/// Whether a script of his says nothing in a pane of ph.
fn guarded(script: &str) -> bool {
    read(script).is_ok_and(|t| t.lines().any(|l| !comment(l) && l.contains("PH_PANE") && l.contains("exit")))
}

/// Exactly one of the two is to tell him: his hook, or ph.
pub fn own_hook() -> Look {
    let (own, on, skip) = (own_hooks(), notify::cli::setting("mode") == "on", notify::cli::setting("hook") == "skip");
    let names = own.iter().map(|f| short(f)).collect::<Vec<_>>().join(" and ");
    let silent = own.iter().all(|f| guarded(f));
    let (state, about, set): (State, String, Option<&'static str>) = match (on, silent, skip) {
        _ if own.is_empty() => (NotApplicable, "no hook of yours for Claude Code shows a notification".into(), None),
        (true, true, false) => (Done, format!("{names} says nothing in ph, so ph's notification is the only one"), None),
        (true, false, true) => (Done, format!("ph leaves Claude Code's questions and ends to {names} (ph set hook=skip)"), None),
        (true, false, false) => (Missing, format!("{names} shows a notification too, so in ph you get two for one event"), Some("hook=skip")),
        (true, true, true) => (Differs, format!("{names} says nothing in ph, and ph leaves it to that script (ph set hook=skip): nothing tells you that Claude Code waits"), Some("hook=send")),
        (false, true, _) => (Differs, format!("{names} says nothing in ph, and ph's own notifications are not on: nothing tells you that Claude Code waits. Turn them on: ph set mode=on"), None),
        (false, false, _) => (NotApplicable, format!("ph's notifications are not on, so {names} is the only one that tells you"), None),
    };
    Look { state, about, changes: set.map(Change::Set).into_iter().collect() }
}

pub fn no_own_hook() -> Vec<Change> {
    if notify::cli::setting("hook") == "skip" { vec![Change::Set("hook=send")] } else { Vec::new() }
}

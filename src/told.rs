// What ph tells the agents that it starts. All of it is in texts/, a file for each: what every session reads once at its start (the
// setup writes that into the files of the agents), the text of its level, a reminder at each of its prompts, and guides for single
// jobs. New words are a new file there and no change here. The text of the level and the reminder come by a flag for that one
// session, so nothing of it stands in a setting of the host user's, and a session that they start themselves has none.
// Not here: writing into their files (setup/agents.rs), and the folder of the phantom (lead.rs).
use crate::{agents, client, lead};
use serde_json::json;
use std::fs;
use std::path::Path;

pub const RULES: &str = include_str!("texts/1-global-instructions/every-session.md");
/// Each level, what is told once at the start, and what at each prompt.
const LEVELS: [(&str, &str, &str); 3] = [
    ("phantom", include_str!("texts/1-global-instructions/phantom.md"), include_str!("texts/2-system-prompts/phantom.md")),
    ("coordinator", include_str!("texts/1-global-instructions/coordinator.md"), include_str!("texts/2-system-prompts/coordinator.md")),
    ("worker", include_str!("texts/1-global-instructions/worker.md"), include_str!("texts/2-system-prompts/worker.md")),
];
/// A guide more or less is a file and a line here. The one for cards comes with the Phactory Floor.
const GUIDES: [(&str, &str); 2] = [("sessions", include_str!("texts/3-guides/sessions.md")), ("rav", include_str!("texts/3-guides/rav.md"))];
/// How the first line of a message ends that no person typed: the skill teaches it, and the log of the phantom goes by it.
pub const NOT_TYPED: &str = "not typed by the host user:";
/// The variable of a pane that says which session opened it, also for an agent that takes no such text.
pub const STARTED_BY: &str = "PH_STARTED_BY";

/// The level of a session below the master (the Phantom): `coordinator` (the main session of a project) or `worker`.
pub const LEVEL: &str = "PH_LEVEL";

/// Where the Phactory Floor has its guide for cards, seen from its folder.
const CARDS: &str = "docs/cards.md";

/// A text as this ph gives it: with its own folder, and with that of the Phactory Floor. Without a Floor the lines that name it are
/// left out, and those with its guide where it has none, since an instruction that names what is not there fails at the worst time.
fn said(text: &str) -> String {
    let floor = if text.contains("FLOOR") { lead::floor_dir() } else { None };
    let guide = floor.as_ref().is_some_and(|d| Path::new(&format!("{d}/{CARDS}")).is_file());
    let lines = text.lines().filter(|l| guide || !l.contains(if floor.is_some() { CARDS } else { "FLOOR" }));
    lead::here(&lines.map(|l| l.replace("FLOOR", floor.as_deref().unwrap_or_default()) + "\n").collect::<String>())
}

/// What a session of that level is told at its start.
pub fn level(level: &str) -> String {
    LEVELS.iter().find(|l| l.0 == level).map(|l| said(l.1)).unwrap_or_default()
}

/// A guide, as `ph skill` prints it, and the names of those that are there.
pub fn guide(name: &str) -> Result<String, String> {
    let cards = lead::floor_dir().and_then(|d| fs::read_to_string(format!("{d}/{CARDS}")).ok());
    let all: Vec<(&str, &str)> = GUIDES.into_iter().chain(cards.as_deref().map(|c| ("cards", c))).collect();
    let names = || all.iter().map(|g| g.0).collect::<Vec<_>>().join(", ");
    let none = || format!("no guide {name:?}; there is {}{}", names(), if cards.is_none() { " (cards comes with the Phactory Floor: ph set panel=floor)" } else { "" });
    all.iter().find(|g| g.0 == name).map(|g| said(g.1)).ok_or_else(none)
}

fn me() -> String {
    agents::quoted(&std::env::current_exe().map_or("ph".into(), |p| p.to_string_lossy().into_owned()))
}

/// A hook of Claude Code that starts this ph itself. With `args` there is no shell before it: on a busy Mac /bin/sh alone took up to 14
/// seconds to begin, without any time of the processor, where ph took 0.1.
pub fn hook(args: &[&str], timeout: u32) -> serde_json::Value {
    json!({"type": "command", "command": std::env::current_exe().map_or("ph".into(), |p| p.to_string_lossy().into_owned()), "args": args, "timeout": timeout})
}

/// By this setting Claude Code says no at once where a menu would come, and goes on. It knows it from 2.1.319 on.
pub const NO_MENU: &str = "denyInsteadOfPrompting";

/// The variables that a pane has if it works for another session, or for an automation. The host user can look into it at any time, and it
/// stays what it is: Claude Code reads its settings at its start.
pub const NOBODY_SITS: [&str; 2] = [STARTED_BY, "PH_AUTO_NAME"];

/// The folder with the hooks for Copilot.
fn hooks(agent: &str) -> String {
    format!("{}/agent-hooks/{agent}", client::dir())
}

/// The texts and hooks as files in ph's folder, for the agents to read again and to be started with: at each start of ph, and
/// only those that are not as they should be.
pub fn write() -> Result<(), String> {
    let texts = LEVELS.iter().map(|l| (format!("instructions/{}.md", l.0), said(l.1))).chain([("instructions/every-session.md".into(), said(RULES))]);
    let guides = GUIDES.iter().map(|g| (format!("guides/{}.md", g.0), said(g.1)));
    let copilot = |what: &str| json!([{"type": "command", "bash": format!("{} {what} copilot || true", me()), "timeoutSec": 5}]);
    let hooks = [
        ("copilot/plugin.json", json!({"name": "ph", "version": "1.0.0", "description": "What ph tells the sessions that it starts", "hooks": "hooks.json"})),
        ("copilot/hooks.json", json!({"version": 1, "hooks": {"sessionStart": copilot("told"), "userPromptTransformed": copilot("remind")}})),
    ];
    for (name, text) in texts.chain(guides).chain(hooks.map(|(n, v)| (format!("agent-hooks/{n}"), format!("{v:#}\n")))) {
        let path = format!("{}/{name}", client::dir());
        if fs::read_to_string(&path).is_ok_and(|old| old == text) {
            continue;
        }
        // Whole or not at all, since an agent may read it at this moment.
        let dir = path.rsplit_once('/').map_or("", |p| p.0);
        fs::create_dir_all(dir).and_then(|()| fs::write(format!("{path}.new"), text)).and_then(|()| fs::rename(format!("{path}.new"), &path)).map_err(|e| format!("cannot write {path}: {e}"))?;
    }
    Ok(())
}

/// `ph remind [phantom|copilot]`: the few lines for each prompt of a session with a level, and nothing for any other.
pub fn remind(of: &str) {
    let level = if of == "phantom" { of.into() } else { std::env::var(LEVEL).unwrap_or_default() };
    let Some(text) = LEVELS.iter().find(|l| l.0 == level).map(|l| said(l.2)) else { return };
    if of != "copilot" {
        return print!("{text}");
    }
    // Copilot takes no text beside the prompt, but another prompt.
    let given: serde_json::Value = serde_json::from_reader(std::io::stdin()).unwrap_or_default();
    if let Some(prompt) = given["transformedPrompt"].as_str() {
        println!("{}", json!({"modifiedTransformedPrompt": format!("{text}\n{prompt}")}));
    }
}

/// What the pane of a new session says of its place: none for one that he starts himself, which has only the rules in
/// his own file. What the phantom starts with a name is a coordinator, unless it says otherwise; a quick prompt has none
/// and is one piece of work. Not a line in the brief: ph would have to understand it, and the text comes before it.
pub fn place(by: Option<String>, name: &str, level: &str) -> Vec<(&'static str, String)> {
    let level = match (level, &by) {
        ("", None) => return Vec::new(),
        ("", Some(m)) if m == client::PHANTOM && !name.is_empty() => "coordinator",
        ("", Some(_)) => "worker",
        (l, _) => l,
    };
    [(LEVEL, level.into())].into_iter().chain(by.map(|b| (STARTED_BY, b))).collect()
}

/// The variables of a pane that are kept with it and given again after a restart: its own, and of ph's these two.
pub fn kept(k: &str) -> bool {
    !k.starts_with("PH_") || k == LEVEL || k == STARTED_BY
}

/// The text of its level and what ph knows of this one session, or nothing without a level. `var` reads its environment.
fn text(var: &dyn Fn(&str) -> String, brief: Option<&str>) -> String {
    let (auto, by) = (var("PH_AUTO_NAME"), var(STARTED_BY));
    let of = match var(LEVEL).as_str() {
        "coordinator" => "coordinator",
        "" if auto.is_empty() => return String::new(),
        _ => "worker",
    };
    let who = if !auto.is_empty() {
        format!("The host user's automation `{auto}` started this session at its set time, and nobody watches it. Its prompt says how to tell how it ended: do that in place of `ph done` and `ph needs`.")
    } else if by.is_empty() {
        "The host user started this session themselves.".into()
    } else {
        let who = if by == client::PHANTOM { "Your master is the Phantom".into() } else { format!("Your coordinator is the session in pane `{by}`") };
        format!("{who}. To tell or ask it something while you work: `ph tell {by} \"TEXT\"`.")
    };
    let brief = brief.map(|b| format!(" Your brief is `{b}`: read all of it before you do anything else.")).unwrap_or_default();
    format!("{}\n**This session:** {who}{brief}\n", level(of))
}

/// Codex takes it as a setting, which would take the place of one of his own: then ph adds nothing.
fn codex_has_his() -> bool {
    let dir = std::env::var("CODEX_HOME").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| format!("{}/.codex", std::env::var("HOME").unwrap_or_default()));
    std::fs::read_to_string(format!("{dir}/config.toml")).is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("developer_instructions")))
}

/// A command that ph is about to start, with the text if it is an agent that takes one and has a level. Not one of the agent's own
/// commands (`claude update`), nor a call that brings a text of its own.
pub fn with(mut run: Vec<String>, env: &[(&str, String)]) -> Vec<String> {
    let kind = run.first().and_then(|p| agents::kind(p.rsplit('/').next().unwrap_or(p)));
    if run.get(1).is_some_and(|a| is_command(a)) {
        return run;
    }
    let var = |k: &str| env.iter().rev().find(|(n, _)| *n == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let brief = run.iter().skip(1).flat_map(|a| a.split_whitespace()).map(|w| w.trim_matches(|c: char| "\"'`(),;:.".contains(c))).find(|w| {
        w.ends_with(".md") && w.contains('/') && Path::new(&w.replacen('~', &std::env::var("HOME").unwrap_or_default(), 1)).is_file()
    });
    let text = text(&var, brief);
    if text.is_empty() {
        return run;
    }
    let given = |o: &str| run.iter().any(|a| a.starts_with(o));
    let file = || (!given("--settings")).then(|| ["--settings".to_string(), settings(&var)]).into_iter().flatten();
    if run.iter().any(|a| a == "--append-system-prompt" || a.starts_with("--append-system-prompt=") || a.contains("developer_instructions")) {
        // Its own text stays alone. The settings are another thing.
        let more: Vec<String> = if kind == Some("claude") { file().collect() } else { Vec::new() };
        run.splice(1..1, more);
        return run;
    }
    // An automation has no level and nobody who watches it: Codex would ask there whether the hook is trusted. Claude Code asks nothing.
    let hook = !var(LEVEL).is_empty();
    let more = match kind {
        Some("claude") => ["--append-system-prompt".into(), text].into_iter().chain(file()).collect(),
        Some("codex") => (!codex_has_his()).then(|| ["-c".into(), setting(&text)]).into_iter().flatten().chain(hook.then(|| ["-c".into(), codex()]).into_iter().flatten()).collect(),
        Some("copilot") if Path::new(&hooks("copilot")).is_dir() => vec!["--plugin-dir".into(), hooks("copilot")],
        _ => Vec::new(),
    };
    run.splice(1..1, more);
    run
}

/// JSON's way to write a text is TOML's too.
fn setting(text: &str) -> String {
    format!("developer_instructions={}", json!(text))
}

/// A word right behind the agent that is one of its own commands, as in `claude update`. A prompt has more words, or is one of its own that begins with /.
fn is_command(word: &str) -> bool {
    !word.starts_with(['-', '/']) && !word.contains(char::is_whitespace)
}

/// The settings for Claude Code, as it reads them beside those of the host user: the reminder, and no menu if nobody sits at the session. They
/// stand in the command itself, so that no file can be missing, from another ph, or changed by somebody. Of two such flags it takes one, so theirs stays alone.
fn settings(var: &dyn Fn(&str) -> String) -> String {
    let mut all = json!({"hooks": {"UserPromptSubmit": [{"hooks": [hook(&["remind"], REMINDS)]}]}});
    if NOBODY_SITS.iter().any(|k| !var(k).is_empty()) {
        all["permissions"] = json!({NO_MENU: true});
    }
    all.to_string()
}

/// What whoever starts a Claude Code has to know that does not get these.
pub fn without_ours(run: &[&String]) -> Option<String> {
    const BEFORE: [&str; 11] = ["env", "nice", "nohup", "caffeinate", "time", "exec", "command", "sh", "bash", "zsh", "sudo"];
    let is = |w: &str| agents::kind(w.rsplit('/').next().unwrap_or(w)) == Some("claude");
    let first = run.first().map_or("", |w| w.rsplit('/').next().unwrap_or(w));
    let menu = "no reminder, and it can stand at a permission menu that nobody sees";
    if is(first) {
        if run.iter().any(|a| a.starts_with("--settings")) {
            return Some(format!("this session has settings of its own, so it does not get those of ph: {menu}. To have it refused at once, put {{\"permissions\": {{\"{NO_MENU}\": true}}}} into them"));
        }
        return run.get(1).filter(|w| is_command(w)).map(|w| format!("ph takes {w} for a command of Claude Code, so this session does not get the settings of ph: {menu}. If it is a prompt, write it in more than one word"));
    }
    let behind = BEFORE.contains(&first) && run[1..].iter().flat_map(|a| a.split_whitespace()).any(is);
    behind.then(|| format!("Claude Code stands behind {first} here, so it does not get the settings of ph: {menu}. Start it as the command itself: ph new claude, with --env for a variable"))
}

/// The hook for Codex, beside those of the host user. It asks once whether this command is trusted, and again if one letter of it
/// changes: so no text stands in it.
fn codex() -> String {
    format!("{CODEX_HOOK}=[{{hooks=[{{type=\"command\",command={},timeout={REMINDS}}}]}}]", json!(format!("{} remind || true", me())))
}
/// In seconds. What an agent runs at each prompt asks no ph that may be busy, and whatever goes wrong ends well: a prompt never waits for it.
pub const REMINDS: u32 = 5;
const CODEX_HOOK: &str = "hooks.UserPromptSubmit";

/// Whether a word of a command line is one that ph gave, and gives anew at the next start.
pub fn ours(word: &str) -> bool {
    word.starts_with("developer_instructions") || word.starts_with(CODEX_HOOK) || word.starts_with("{\"hooks\":{\"UserPromptSubmit\"") && word.contains("\"remind\"") || word == strict() || word == hooks("copilot")
}

/// The same for a line that is typed into a shell, where the host user's own functions add to it: the shell asks ph for the text
/// (`ph told`), so it is not on the screen, and for the settings, since the shell has the variables of its pane. With `own`
/// the line has settings already. Claude Code takes the text beside one from a file, and of two of a kind the last.
pub fn typed(agent: &str, auto: bool, own: bool) -> String {
    let me = me();
    match agent {
        "claude" => format!(" --append-system-prompt \"$({me} told)\"") + &typed_settings(own),
        "codex" => [(!codex_has_his(), "codex"), (!auto, "codex-hook")].iter().filter(|w| w.0).map(|w| format!(" -c \"$({me} told {})\"", w.1)).collect(),
        "copilot" if Path::new(&hooks("copilot")).is_dir() => format!(" --plugin-dir {}", agents::quoted(&hooks("copilot"))),
        _ => String::new(),
    }
}

fn strict() -> String {
    json!({"permissions": {NO_MENU: true}}).to_string()
}

fn typed_settings(own: bool) -> String {
    // Should ph not run at that moment, then the stricter one alone, and not an empty word.
    if own { String::new() } else { format!(" --settings \"$({} told settings || echo '{}')\"", me(), strict()) }
}

/// What is typed to have a session back, `line`, in a pane that `has` a level or an `auto`mation: with the text, unless a rule of
/// the host user's in resume.conf brings one.
pub fn again(line: String, agent: &str, has: bool, auto: bool) -> String {
    let theirs = ["append-system-prompt", "developer_instructions"].iter().any(|w| line.contains(w));
    let own = line.contains("--settings");
    let more = match (has && !line.is_empty(), theirs) {
        (true, false) => typed(agent, auto, own),
        (true, true) if agent == "claude" => typed_settings(own),
        _ => String::new(),
    };
    line + &more
}

/// `ph told [settings|codex|codex-hook|copilot]`, for such a line and for Copilot's hook.
pub fn print(agent: &str) {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let t = text(&var, None);
    match agent {
        "settings" => println!("{}", settings(&var)),
        "codex" => println!("{}", setting(&t)),
        "codex-hook" => println!("{}", codex()),
        "copilot" if t.is_empty() => {}
        "copilot" => println!("{}", json!({"additionalContext": t})),
        _ => println!("{t}"),
    }
}

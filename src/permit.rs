// A permission question of Claude Code's that ph holds until the host user has answered it on the Phactory Floor. Claude Code runs
// `ph hook --hold` when it is about to ask, and waits for it: the daemon keeps the question, the Floor shows it, and the hook
// returns their yes or no for this one call. If there is none, for whatever reason, it returns nothing, and Claude Code asks in
// its own pane as ever. Not here: what is held and whose answer counts (core/permit.rs).
use crate::client;
use serde_json::{Value, json};
use std::time::Duration;

/// So many seconds the hook may wait, by its entry in Claude Code's settings (setup/agents.rs). Then the question goes to its own pane.
pub const HOLD: i64 = 86400;
/// So many seconds a session waits for its card that nobody sits at. Then it is refused for now, and the session goes on with the rest.
pub const WAITS: u64 = 300;
/// A longer one is answered in its pane only: nobody reads all of it on a card.
const MOST: usize = 6000;

/// The acts that come to the Phactory Floor, as the ask rules in Claude Code's settings name them (docs/guide.md): what goes public,
/// what deletes or releases, and a force push. By the host user's yes of 28 December 2026 to these, and not to every push, which
/// would be far too many questions. Any other question stays in its own pane. `*` is any text.
pub const ACTS: [&str; 12] = ["gh repo edit *--visibility*", "gh repo create *--public*", "gh repo delete *", "gh release create *", "git push *--force*", "git push -f*", "git push * -f*", "git push * +*", "git -C * push *--force*", "git -C * push -f*", "git -C * push * -f*", "git -C * push * +*"];

/// Whether a command does one of them, also behind another one or a variable.
fn acts(command: &str) -> bool {
    let has = |act: &str| {
        let mut rest = command;
        act.split('*').all(|part| rest.find(part).map(|i| rest = &rest[i + part.len()..]).is_some())
    };
    ACTS.iter().any(|a| has(a))
}

/// Where a push goes, without a password in the address, and the commit in its folder. Only of a plain `git push` or
/// `git -C FOLDER push`: of any other command, such as one behind `cd`, it says nothing, since a wrong target is worse than none.
fn target(e: &Value) -> String {
    let command = e["tool_input"]["command"].as_str().unwrap_or("");
    let cwd = std::path::Path::new(e["cwd"].as_str().unwrap_or("."));
    let plain = |w: &str| w.trim_matches(['"', '\'']).to_string();
    let words: Vec<String> = if command.contains(['&', '|', ';', '$', '`', '\n', '\\', '<', '>', '(']) { Vec::new() } else { command.split_whitespace().map(plain).collect() };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (at, rest) = match words[..] {
        ["git", "push", ref rest @ ..] => (cwd.to_path_buf(), rest),
        ["git", "-C", folder, "push", ref rest @ ..] => (cwd.join(folder), rest),
        _ => return String::new(),
    };
    let git = |a: &[&str]| std::process::Command::new("git").arg("-C").arg(&at).args(a).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty());
    let bare = |url: String| match url.split_once("://") {
        Some((kind, rest)) => format!("{kind}://{}", rest.rsplit_once('@').map_or(rest, |r| r.1)),
        None => url,
    };
    // Options with a word of their own would be taken for the remote: then it says nothing.
    let odd = rest.iter().any(|w| ["-o", "--push-option", "--receive-pack", "--exec", "--repo"].iter().any(|o| w.starts_with(o)));
    let usual = || git(&["symbolic-ref", "HEAD"]).and_then(|b| git(&["for-each-ref", "--format=%(push:remotename)", &b])).unwrap_or("origin".into());
    let remote = rest.iter().find(|w| !w.starts_with('-')).map_or_else(usual, |w| w.to_string());
    let to = git(&["remote", "get-url", "--push", &remote]).filter(|_| !odd).map(|u| format!("\ntarget: {}", bare(u))).unwrap_or_default();
    to + &git(&["log", "-1", "--format=%h %s (%D)"]).map(|c| format!("\ncommit there now: {c}")).unwrap_or_default()
}

/// The question in the words of the agent's own record, by which the two are known to be one.
pub fn words(e: &Value) -> String {
    let what = ["command", "file_path"].iter().find_map(|k| e["tool_input"][k].as_str()).map_or(String::new(), |w| format!(": {w}"));
    client::one_line(&format!("approve {}{what}", e["tool_name"].as_str().unwrap_or("a tool")))
}

/// All of what is asked: the tool, the folder and each field of its input.
fn whole(e: &Value) -> String {
    let mut t = format!("tool: {}\nfolder: {}", e["tool_name"].as_str().unwrap_or("?"), e["cwd"].as_str().unwrap_or("?"));
    for (k, v) in e["tool_input"].as_object().into_iter().flatten() {
        let v = v.as_str().map_or_else(|| v.to_string(), String::from);
        t += &if v.contains('\n') { format!("\n{k}:\n    {}", v.replace('\n', "\n    ")) } else { format!("\n{k}: {v}") };
    }
    client::plain(&(t + &target(e)))
}

/// `ph hook --hold`, with the event `PermissionRequest`. Says the decision to Claude Code, or nothing.
pub fn hold(e: &Value) {
    // Claude Code may end the shell that runs this and not this. Then nobody would hear the answer.
    std::thread::spawn(|| {
        // SAFETY: getppid only answers.
        let by = unsafe { libc::getppid() };
        while by != 1 && unsafe { libc::getppid() } == by {
            std::thread::sleep(Duration::from_millis(500));
        }
        std::process::exit(0);
    });
    let (me, text) = (client::my_pane(), whole(e));
    // Without the text the daemon hears of the question, for a subagent's row, and does not hold it.
    let text = if text.len() > MOST || !e["tool_input"]["command"].as_str().is_some_and(acts) { String::new() } else { text };
    // What the agent says of its command, for the title of the card. It is a word of the agent's and may be wrong: `text` is what counts.
    let says = client::plain(&e["tool_input"]["description"].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ")).chars().take(200).collect::<String>();
    let ask = json!({"op": "permit", "pane": me, "title": says, "name": e["agent_id"].as_str().unwrap_or(""), "data": client::b64(&words(e)), "text": text});
    // ph has gone or hangs. Where nobody sees a menu that has to end in a no, and else Claude Code asks in its own pane.
    let alone = crate::told::NOBODY_SITS.iter().any(|k| std::env::var(k).is_ok_and(|v| !v.is_empty()));
    let said = client::ask(ask).unwrap_or_else(|_| if alone { "hangs".into() } else { String::new() });
    let (word, why) = said.split_once('\n').unwrap_or((&said, ""));
    let decision = match word {
        // This one call, and nothing more: no rule for the next ones is ever sent (`updatedPermissions`).
        "yes" => json!({"behavior": "allow"}),
        "no" => json!({"behavior": "deny", "message": format!("The host user said no to this{}. Do not try it in another way; ask them what they want instead.", if why.is_empty() { String::new() } else { format!(": {why}") })}),
        "late" => json!({"behavior": "deny", "message": format!("Nobody has answered this on the host user's card within {} minutes, so it is refused for now. Go on with the rest, and do not try it in another way. If it still matters at the end, tell them with ph needs what waits. Once they are there, run it again: their yes counts only on the card that comes then.", WAITS / 60)}),
        "hangs" => json!({"behavior": "deny", "message": "ph does not answer, so nobody can be asked, and this is refused for now. Go on with the rest, and do not try it in another way."}),
        _ => return,
    };
    println!("{}", json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": decision}}));
}


// `ph auto`: what is typed becomes one request, and the answer a line or a table.
// The runs of one are read from their files here. All that decides something is
// in the daemon, the only one that writes.
use super::{Run, ledger, runs, stamp, steps};
use crate::client;
use crate::quick;
use crate::rows;
use serde_json::{Value, json};

/// The options of `add` and `edit`, and the word each is in the file.
const OPTIONS: [(&str, &str); 9] = [("--when", "when"), ("--agent", "agent"), ("--model", "model"), ("-c", "folder"), ("--cmd", "cmd"), ("--skip-if", "skip-if"), ("--timeout", "timeout"), ("--resume", "resume"), ("--prompt", "prompt")];

pub fn run(a: &[String]) -> Result<String, String> {
    // What follows the first word of a prompt is the prompt's.
    let own = a.iter().position(|w| w == "--").unwrap_or(a.len());
    let as_json = a[..own].iter().any(|w| w == "--json");
    let a: Vec<String> = a.iter().enumerate().filter(|(i, w)| *i > own || *w != "--json").map(|(_, w)| w.clone()).collect();
    let words: Vec<&str> = a.iter().map(String::as_str).collect();
    let wrong = || rows::usage("auto");
    match words[..] {
        [] => {
            let v = ask(json!({"do": "list"}))?;
            Ok(if as_json { v.to_string() } else { table(&v) })
        }
        ["log", name] => log(name, as_json),
        ["log", name, run] => one(name, run),
        ["add"] | ["add", "--pane", ..] => boxed(words.get(2), None),
        ["edit", name] | ["edit", name, "--pane", ..] => {
            let all = ask(json!({"do": "list"}))?;
            let was = all.as_array().and_then(|l| l.iter().find(|a| a["name"] == name)).ok_or(format!("there is no automation {name:?}; ph auto lists them"))?;
            boxed(words.get(3), Some(was.clone()))
        }
        ["add", file] => {
            let file = std::fs::canonicalize(file).map_err(|e| format!("{file}: {e}; for one of your own: {}", wrong()))?;
            tell(&ask(json!({"do": "add", "file": file}))?, as_json, false)
        }
        ["add" | "edit", name, ..] if a.len() > 2 => {
            let mut set = options(&a[2..])?;
            if words[0] == "add" && set["folder"].is_null() {
                set["folder"] = json!(std::env::current_dir().map_err(|e| e.to_string())?);
            }
            tell(&ask(json!({"do": words[0], "name": name, "set": set}))?, as_json, false)
        }
        ["continue", name, ..] => tell(&ask(json!({"do": "continue", "name": name, "answer": words[2..].join(" ")}))?, as_json, false),
        ["dismiss", name] => {
            let v = ask(json!({"do": "dismiss", "name": name}))?;
            Ok(if as_json { v.to_string() } else { format!("{name}: nothing of it waits for you any more; ph auto log {name} still has it") })
        }
        [what @ ("run" | "pause" | "resume" | "rm"), name] => {
            let v = ask(json!({"do": what, "name": name}))?;
            tell(&v, as_json, what == "rm")
        }
        _ => Err(wrong()),
    }
}

/// A box to type it in, for a person.
fn boxed(at: Option<&&str>, was: Option<Value>) -> Result<String, String> {
    // SAFETY: isatty on fd 0.
    if unsafe { libc::isatty(0) } == 0 {
        return Err(rows::usage("auto"));
    }
    quick::automation(at.map_or(&client::my_pane(), |a| *a), was)
}

fn ask(what: Value) -> Result<Value, String> {
    let t = client::ask(json!({"op": "auto", "text": what.to_string()}))?;
    serde_json::from_str(&t).map_err(|e| e.to_string())
}

/// `--when W ... PROMPT` as the words of the file. An empty value takes one out.
fn options(a: &[String]) -> Result<Value, String> {
    let mut set = json!({});
    let mut it = a.iter().peekable();
    while let Some(o) = it.next_if(|o| o.starts_with('-')) {
        if o == "--" {
            break;
        }
        let (_, k) = OPTIONS.iter().find(|x| x.0 == o).ok_or_else(|| format!("unknown option {o}; {}", rows::usage("auto")))?;
        let v = it.next().ok_or(format!("{o} needs a value"))?;
        // From where it was typed: the daemon is in another folder.
        set[k] = if *k == "folder" { json!(std::fs::canonicalize(v).map_err(|_| format!("no such folder: {v}"))?) } else { json!(v) };
    }
    let prompt = it.cloned().collect::<Vec<_>>().join(" ");
    if !prompt.trim().is_empty() {
        set["prompt"] = json!(prompt);
    }
    Ok(set)
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

fn tell(v: &Value, as_json: bool, gone: bool) -> Result<String, String> {
    if as_json {
        return Ok(v.to_string());
    }
    let name = text(v, "name");
    Ok(if gone {
        format!("{name} is gone; its runs are kept")
    } else if v["run_id"].is_string() {
        text(v, "run_id").into()
    } else if v["paused"] == true {
        format!("{name}: paused; ph auto resume {name} goes on with it")
    } else {
        format!("{name}: {}", text(v, "preview"))
    })
}

fn day(v: &Value) -> String {
    v.as_i64().map_or("-".into(), |t| stamp(t, c"%Y-%m-%d %H:%M"))
}

/// Columns as wide as what is in them.
fn columns(rows: &[Vec<String>]) -> String {
    let wide = |i: usize| rows.iter().filter_map(|r| r.get(i)).map(|c| c.chars().count()).max().unwrap_or(0);
    let line = |r: &Vec<String>| r.iter().enumerate().map(|(i, c)| format!("{c:<w$}", w = wide(i))).collect::<Vec<_>>().join("  ").trim_end().to_string();
    rows.iter().map(line).collect::<Vec<_>>().join("\n")
}

fn table(v: &Value) -> String {
    let all = v.as_array().cloned().unwrap_or_default();
    if all.is_empty() {
        return "no automations; ph auto add NAME --when \"weekly sat 09:00\" PROMPT makes one, and ph auto --help says how".into();
    }
    let mut rows = vec![["NAME", "WHEN", "LAST", "NEXT", ""].map(String::from).to_vec()];
    for a in &all {
        let l = &a["last"];
        let last = if l.is_null() { "-".into() } else { format!("{} {}", day(l.get("start").filter(|t| !t.is_null()).unwrap_or(&l["scheduled_at"])), text(l, "outcome")) };
        let open = a["unfinished"].as_array().cloned().unwrap_or_default();
        let mut more = Vec::new();
        if !text(a, "error").is_empty() {
            more.push(format!("cannot run: {}", text(a, "error")));
        }
        if a["running"].is_object() {
            more.push(match a["pane"].as_str() {
                Some(p) => format!("runs in {p}{}", if text(a, "state") == "blocked" { ", waits for you" } else { "" }),
                None => "looks if there is something to do".into(),
            });
        }
        if a["overdue"] == true {
            more.push(format!("overdue{}", Some(text(l, "reason")).filter(|r| !r.is_empty()).map(|r| format!(": {r}")).unwrap_or_default()));
        }
        if let Some(u) = open.last() {
            // The end of a later run does not cover it up.
            let late = u["run_id"] == l["run_id"];
            let since = if late { String::new() } else { format!(" since {}", day(&u["end"])) };
            let why = if late && a["overdue"] == true { String::new() } else { format!(": {}", text(u, "reason")) };
            more.push(format!("unfinished{since}{}{why}", if open.len() > 1 { format!(", {} runs", open.len()) } else { String::new() }));
        }
        rows.push(vec![text(a, "name").into(), text(a, "says").into(), last, if a["paused"] == true { "paused".into() } else { day(&a["next"]) }, more.join("; ")]);
    }
    let hint = if all.iter().any(|a| a["unfinished"].as_array().is_some_and(|u| !u.is_empty())) { "\n\nph auto continue NAME [ANSWER] goes on with an unfinished run, ph auto dismiss NAME ends the matter" } else { "" };
    columns(&rows) + hint
}

/// The runs of one, the latest last, and under one that did not go straight to its end all
/// that happened to it.
fn log(name: &str, as_json: bool) -> Result<String, String> {
    let dir = client::dir();
    let mine: Vec<Run> = runs(&dir).into_iter().filter(|r| r.name == name).collect();
    if as_json {
        return Ok(json!(mine).to_string());
    }
    if mine.is_empty() {
        super::read(&dir, name)?;
        return Ok(format!("{name} has not run yet"));
    }
    let row = |r: &Run| {
        let more = [&r.report, &r.reason].into_iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("  ");
        vec![day(&json!(r.start.or(r.scheduled_at))), if r.going() { "running".into() } else { r.outcome.clone() }, r.took(), if r.run_id.is_empty() { "-".into() } else { r.run_id.clone() }, more]
    };
    let table = columns(&mine.iter().map(row).collect::<Vec<_>>());
    let mut out = String::new();
    for (l, r) in table.lines().zip(&mine) {
        out += &format!("{l}\n");
        let all = steps(&mine, r);
        if all.len() > 2 && !mine.iter().any(|o| !r.run_id.is_empty() && o.resumed_from == r.run_id) {
            let lines: Vec<_> = all.iter().map(|s| vec!["   ".into(), day(&json!(s.at)), s.what.clone(), s.why.clone()]).collect();
            out += &format!("{}\n", columns(&lines));
        }
    }
    Ok(format!("{out}\nph auto log {name} RUN prints what was on its screen; {} has them all", ledger(&dir)))
}

/// What a run had on its screen, or has now.
fn one(name: &str, run: &str) -> Result<String, String> {
    let r = runs(&client::dir()).into_iter().rfind(|r| r.name == name && !run.is_empty() && r.run_id == run).ok_or(format!("{name} has no run {run:?}; ph auto log {name} lists them"))?;
    let pane = ask(json!({"do": "list"})).ok().filter(|_| r.going()).and_then(|v| v.as_array()?.iter().find(|a| a["name"] == name)?["pane"].as_str().map(String::from));
    if let Some(p) = pane {
        return client::ask(json!({"op": "read", "pane": p, "history": true}));
    }
    Ok(std::fs::read_to_string(&r.log).map_err(|e| format!("cannot read {}: {e}", r.log))?.trim_end().into())
}

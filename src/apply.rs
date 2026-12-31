// `ph apply FILE`: one document that says which tabs and panes there are to be, done once.
// It opens what is missing, moves what is somewhere else, closes nothing and keeps nothing.
// All of it is planned on a copy of the tabs, and then sent. So --dry says exactly what
// would be done, and the numbers of tabs, which change with each move, are known before.
use crate::{client, find};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Its words are those of `ph ls --json`. One it does not know is an error, or what
/// somebody meant by it would be left out without a word.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Doc {
    tabs: Vec<DocTab>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DocTab {
    name: String,
    panes: Vec<DocPane>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct DocPane {
    name: String,
    folder: String,
    about: String,
    session: String,
    command: String,
    /// `right` of the pane before it in its tab, or `below` it.
    place: String,
    /// In no tab of the row, whatever tab it is written under: that one's name is its own.
    hidden: bool,
}

/// A tab as it is, or as it will be by then.
struct Tab {
    id: usize,
    name: String,
    panes: Vec<String>,
}

pub fn apply(a: &[String]) -> Result<String, String> {
    let dry = a.iter().any(|w| w == "--dry");
    let file = a.iter().find(|w| *w != "--dry").ok_or("which file? - is the standard input")?;
    let text = if file == "-" { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(file) };
    let mut doc: Doc = serde_json::from_str(&text.map_err(|e| format!("cannot read {file}: {e}"))?).map_err(|e| format!("{file} is not a document for ph apply: {e}"))?;
    check(&mut doc)?;
    // Whoever asks, what he looks at stays: 15 tabs would else come to the front one after the other.
    let ask = |mut r: Value| {
        r["no_focus"] = true.into();
        client::ask(r).map(drop)
    };
    let steps = plan(&mut doc, &serde_json::from_str(&client::ask(json!({"op": "state"}))?).map_err(|e| e.to_string())?)?;
    let mut did = Vec::new();
    for (said, requests) in steps {
        if let Err(e) = requests.into_iter().filter(|_| !dry).try_for_each(ask) {
            println!("{}", Value::Array(did));
            return Err(format!("{e}, at {said}; what is printed was done, and the same document goes on from there"));
        }
        did.push(said);
    }
    Ok(Value::Array(did).to_string())
}

/// All that can be wrong with it is said before anything is opened. Folders become whole paths.
fn check(doc: &mut Doc) -> Result<(), String> {
    let (home, mut names, mut sessions) = (std::env::var("HOME").unwrap_or_default(), BTreeSet::new(), BTreeSet::new());
    for t in &mut doc.tabs {
        t.name = client::one_line(t.name.trim()).chars().take(100).collect();
        if t.name.is_empty() || t.panes.is_empty() {
            return Err(format!("a tab needs a name and panes: {:?}", t.name));
        }
        for p in &mut t.panes {
            if p.name.is_empty() || p.name.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("a pane in {} needs a name that is no number, or a second ph apply would open it again: {:?}", t.name, p.name));
            }
            if !names.insert(p.name.clone()) || !p.session.is_empty() && !sessions.insert(p.session.clone()) {
                return Err(format!("{} or its session is in the document twice", p.name));
            }
            if !p.session.is_empty() && !p.command.is_empty() {
                return Err(format!("{} has a session and a command; it can have one of them", p.name));
            }
            if !["", "right", "below"].contains(&p.place.as_str()) {
                return Err(format!("{}: place is right or below, not {:?}", p.name, p.place));
            }
            if !p.folder.is_empty() || p.session.is_empty() {
                let dir = p.folder.strip_prefix('~').filter(|d| d.is_empty() || d.starts_with('/')).map_or(p.folder.clone(), |d| format!("{home}{d}"));
                let dir = if dir.is_empty() { ".".into() } else { dir };
                p.folder = std::fs::canonicalize(&dir).ok().filter(|d| d.is_dir()).ok_or(format!("{}: no such folder: {dir}", p.name))?.to_string_lossy().into_owned();
            }
        }
    }
    Ok(())
}

/// The pane of the state that this one is: by its session, else by its name.
fn find_open<'a>(p: &DocPane, open: &'a [Value]) -> Result<Option<&'a Value>, String> {
    let by_session = open.iter().find(|q| !p.session.is_empty() && q["session"] == *p.session);
    let it = by_session.or(open.iter().find(|q| q["name"] == *p.name));
    match it.and_then(|q| q["session"].as_str()).filter(|s| ![p.session.as_str(), ""].contains(s) && !p.session.is_empty()) {
        Some(other) => Err(format!("{} is open with another session, {other}; nothing was done", p.name)),
        None => Ok(it),
    }
}

/// The hidden panes leave the document and are done first, each in a tab of its own that is out of the row again
/// before the next one, so the numbers of all other tabs are as if they were not there.
fn hide(doc: &mut Doc, open: &[Value], tabs: &mut Vec<Tab>) -> Result<Vec<(Value, Vec<Value>)>, String> {
    let mut steps = Vec::new();
    for t in &mut doc.tabs {
        for p in t.panes.extract_if(.., |p| p.hidden) {
            let it = find_open(&p, open)?;
            let name = it.and_then(|q| q["name"].as_str()).unwrap_or(&p.name).to_string();
            let mut requests = Vec::new();
            if it.is_none() {
                let (folder, typed) = if p.session.is_empty() { (String::new(), p.command.clone()) } else { find::back(&[&p.session])?.pop().unwrap_or_default() };
                requests.push(json!({"op": "newtab", "name": name, "cwd": if p.folder.is_empty() { &folder } else { &p.folder }, "about": p.about, "session": p.session, "parent": client::my_pane()}));
                if !typed.is_empty() {
                    requests.push(json!({"op": "send", "pane": name, "data": client::b64(&format!("{typed}\r"))}));
                }
                requests.push(json!({"op": "rename-tab", "tab": tabs.len() + 1, "name": t.name}));
            } else if !tabs.iter().any(|t| t.panes.contains(&name)) {
                continue; // hidden already
            }
            requests.push(json!({"op": "hide", "panes": [name]}));
            tabs.iter_mut().for_each(|t| t.panes.retain(|q| *q != name));
            tabs.retain(|t| !t.panes.is_empty());
            steps.push((json!({"did": if it.is_some() { "hid" } else { "opened" }, "pane": name, "tab": t.name, "hidden": true}), requests));
        }
    }
    doc.tabs.retain(|t| !t.panes.is_empty());
    Ok(steps)
}

/// Each step as it is said, and the requests that do it.
fn plan(doc: &mut Doc, state: &Value) -> Result<Vec<(Value, Vec<Value>)>, String> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let all = list(&state["tabs"]);
    let in_tabs = || all.iter().filter(|t| t["phantom"] != true);
    let mut tabs: Vec<Tab> = in_tabs().filter(|t| t["hidden"] != true).enumerate().map(|(id, t)| Tab { id, name: text(&t["name"]), panes: list(&t["panes"]).iter().filter(|p| p["over"] == "").map(|p| text(&p["name"])).collect() }).collect();
    let open: Vec<Value> = in_tabs().flat_map(|t| list(&t["panes"])).collect();
    let mut steps = hide(doc, &open, &mut tabs)?;
    // What is open is known by its session, else by its name: by then it has the name that it has now.
    let (mut wanted, mut gone) = (Vec::<Vec<(String, bool)>>::new(), Vec::new());
    for t in &doc.tabs {
        let mut panes = Vec::new();
        for p in &t.panes {
            let it = find_open(p, &open)?;
            if it.is_none() && !p.session.is_empty() {
                gone.push(p.session.as_str());
            }
            panes.push((it.map_or(p.name.clone(), |q| text(&q["name"])), it.is_some()));
        }
        wanted.push(panes);
    }
    let mut back = find::back(&gone)?.into_iter();

    // Which tab each one is: the one with its name that has a pane of it, else one with its name,
    // else one that has nothing but its panes, which he may have renamed. Each is taken once.
    let mut home: Vec<Option<usize>> = vec![None; doc.tabs.len()];
    let has = |t: &Tab, n: usize| t.panes.iter().any(|p| wanted[n].iter().any(|w| w.0 == *p));
    let only = |t: &Tab, n: usize| t.panes.iter().all(|p| wanted[n].iter().any(|w| w.0 == *p));
    for round in 0..3 {
        for (n, d) in doc.tabs.iter().enumerate().filter(|_| !tabs.is_empty()) {
            let fits = |t: &&Tab| [t.name == d.name && has(t, n), t.name == d.name, only(t, n)][round] && !home.contains(&Some(t.id));
            if home[n].is_none() {
                home[n] = tabs.iter().find(fits).map(|t| t.id);
            }
        }
    }

    let mut next = tabs.iter().map(|t| t.id + 1).max().unwrap_or(0);
    for ((d, want), home) in doc.tabs.iter().zip(&wanted).zip(&mut home) {
        for (i, (p, (name, there))) in d.panes.iter().zip(want).enumerate() {
            // The tab may have ended, with the last pane that was moved out of it.
            let at = tabs.iter().position(|t| Some(t.id) == *home);
            if at.is_some_and(|at| tabs[at].panes.contains(name)) {
                continue;
            }
            let (side, tab) = (if p.place == "below" { "v" } else { "h" }, at.map_or(0, |at| at + 1));
            let mut requests = Vec::new();
            if *there {
                requests.push(json!({"op": "move-pane", "pane": name, "tab": tab, "dir": side}));
            } else {
                let (folder, typed) = if p.session.is_empty() { (String::new(), p.command.clone()) } else { back.next().unwrap_or_default() };
                let beside = at.map(|at| if i > 0 { &want[i - 1].0 } else { &tabs[at].panes[tabs[at].panes.len() - 1] });
                let cwd = if p.folder.is_empty() { &folder } else { &p.folder };
                requests.push(json!({"op": if beside.is_some() { "split" } else { "newtab" }, "pane": beside.map_or("", |b| b), "data": client::b64(side), "name": name, "cwd": cwd, "about": p.about, "session": p.session, "parent": client::my_pane()}));
                // Into his own shell, as ph open does it, so it has his functions and stays when the command ends.
                if !typed.is_empty() {
                    requests.push(json!({"op": "send", "pane": name, "data": client::b64(&format!("{typed}\r"))}));
                }
            }
            tabs.iter_mut().for_each(|t| t.panes.retain(|q| q != name));
            tabs.retain(|t| !t.panes.is_empty());
            match tabs.iter_mut().find(|t| Some(t.id) == *home) {
                Some(t) => t.panes.push(name.clone()),
                None => {
                    tabs.push(Tab { id: next, name: d.name.clone(), panes: vec![name.clone()] });
                    requests.push(json!({"op": "rename-tab", "tab": tabs.len(), "name": d.name}));
                    *home = Some(next);
                    next += 1;
                }
            }
            steps.push((json!({"did": if *there { "moved" } else { "opened" }, "pane": name, "tab": d.name}), requests));
        }
        if let Some(at) = tabs.iter().position(|t| Some(t.id) == *home && t.name != d.name) {
            steps.push((json!({"did": "renamed", "tab": d.name, "was": tabs[at].name}), vec![json!({"op": "rename-tab", "tab": at + 1, "name": d.name})]));
            tabs[at].name = d.name.clone();
        }
    }

    // The document's order, among the places that its tabs have. The others stay where they are.
    let mut places = home.iter().flatten();
    let target: Vec<usize> = tabs.iter().map(|t| if home.contains(&Some(t.id)) { *places.next().unwrap_or(&t.id) } else { t.id }).collect();
    let (mut moves, was) = (Vec::new(), tabs.iter().map(|t| t.id).collect::<Vec<_>>());
    for (to, id) in target.iter().enumerate() {
        let from = tabs.iter().position(|t| t.id == *id).unwrap_or(to);
        if from != to {
            let t = tabs.remove(from);
            tabs.insert(to, t);
            moves.push(json!({"op": "move-tab", "tab": from + 1, "to": to + 1}));
        }
    }
    for (to, t) in tabs.iter().enumerate().filter(|(to, t)| was[*to] != t.id) {
        steps.push((json!({"did": "placed", "tab": t.name, "to": to + 1}), std::mem::take(&mut moves)));
    }
    Ok(steps)
}

// What waits for him, and what waited: the file both are kept in, and `ph waiting`, which
// prints them. Not here: what puts a row there and takes it away (core/inbox.rs).
use crate::agents::Session;
use crate::{auto, client, clock, find};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;

/// Why a row is there, what matters most first: a session or a run that stops without him, one that broke off, and what is
/// to look at. The list has them all under one heading, and the reason is in the colour of a row.
pub const HOLDS: &str = "holds";
pub const BROKE: &str = "broke";
pub const READ: &str = "read";
pub const GROUPS: [&str; 3] = [HOLDS, BROKE, READ];

/// The kind of a question that the phantom put there itself, of a session that did not ask.
pub const ASKED: &str = "phantom";

/// So many rows are kept: some months of them.
const KEPT: usize = 5000;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    /// Its number. A later line of the file with the same one is how it is now.
    pub n: u64,
    pub group: String,
    /// `permission`, `question`, `needs`, `page` and the like.
    pub kind: String,
    /// The question or the reason, in its own words.
    pub says: String,
    /// The same in the words of its session, once the phantom has put it in others.
    pub own: String,
    /// The pane it is in, and empty once that is gone.
    pub pane: String,
    pub who: String,
    pub agent: String,
    pub since: i64,
    /// When it was dealt with and how, 0 while it waits. It is read then, and stands dim in the list for as long as there is room.
    pub left: i64,
    pub how: String,
    /// Snoozed until then, or 0: it is unread, and in no count.
    pub until: i64,
    /// A question that he marked as read, and that nobody has answered: its session may say it again, and it stays read.
    pub away: bool,
    /// The phantom has it, and until then it is no row. Kept when it is dealt with before: then it never was one, and is only in the history.
    pub held: i64,
    /// He made it unread again, so that he comes to its pane does not make it read.
    pub kept: bool,
    /// To have the session back when its pane is gone.
    pub session: Option<Session>,
    pub folder: String,
    /// The run of an automation it is of.
    pub run: String,
}

impl Item {
    pub fn snoozed(&self) -> bool {
        self.until > clock::epoch()
    }

    /// What its session said, by which it is known when it says it again.
    pub fn said(&self) -> &str {
        if self.own.is_empty() { &self.says } else { &self.own }
    }

    pub fn unread(&self) -> bool {
        self.left == 0 && self.held == 0 && !self.snoozed()
    }

    /// The same question of the same session, which after a resume is in another pane.
    pub fn repeats(&self, o: &Item) -> bool {
        let same = match (&self.session, &o.session) {
            (Some(a), Some(b)) => a.id == b.id,
            _ => self.pane == o.pane,
        };
        same && (&self.group, &self.run, &self.kind, self.said()) == (&o.group, &o.run, &o.kind, o.said())
    }

    pub fn words(&self) -> String {
        let kind = if matches!(self.kind.as_str(), "needs" | "page" | ASKED) { "" } else { &self.kind };
        [kind, &self.says].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(": ")
    }

    pub fn has(&self, words: &str) -> bool {
        let all = [&self.who, &self.pane, &self.kind, &self.says, &self.how, &self.folder].map(|w| w.to_lowercase()).join(" ");
        words.to_lowercase().split_whitespace().all(|w| all.contains(w))
    }
}

pub fn path(dir: &str) -> String {
    format!("{dir}/waiting.jsonl")
}

/// Every row there is, by its number. A line that a kill cut short is left out.
pub fn read(dir: &str) -> Vec<Item> {
    let text = std::fs::read(path(dir)).unwrap_or_default();
    let mut all = BTreeMap::new();
    for i in text.split(|c| *c == b'\n').filter_map(|l| serde_json::from_slice::<Item>(l).ok()) {
        all.insert(i.n, i);
    }
    all.into_values().collect()
}

/// A row as it is now, at the end of the file: written at once, so that no kill loses it.
pub fn write(dir: &str, i: &Item) -> std::io::Result<()> {
    let line = serde_json::to_string(i).unwrap_or_default();
    // It begins with a newline, or a line that was cut short would take this one with it.
    let done = std::fs::OpenOptions::new().create(true).append(true).open(path(dir)).and_then(|mut f| f.write_all(format!("\n{line}").as_bytes()));
    done.inspect(|()| crate::disk::soon(&path(dir)))
}

/// At a start of ph: all of it, and if that has grown long the file without its oldest rows.
pub fn load(dir: &str) -> Vec<Item> {
    let mut all = read(dir);
    if all.len() > 2 * KEPT {
        let old = all.len() - KEPT;
        all = all.into_iter().enumerate().filter(|(at, i)| *at >= old || i.left == 0 || i.away).map(|(_, i)| i).collect();
        let text: String = all.iter().filter_map(|i| serde_json::to_string(i).ok()).map(|l| l + "\n").collect();
        let tmp = path(dir) + ".tmp";
        let _ = std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path(dir)));
    }
    all
}

/// What left the list and has these words, the last first.
pub fn history(words: &str) -> Vec<Item> {
    let mut all: Vec<Item> = read(&client::dir()).into_iter().filter(|i| i.left > 0 && i.has(words)).collect();
    all.sort_by_key(|i| std::cmp::Reverse((i.left, i.n)));
    all
}

/// When it left, how, and how long it had waited: `14:07 answered after 5h12`.
pub fn ended(i: &Item) -> String {
    let day = auto::day(i.left);
    let day = if day == "today" { String::new() } else { format!("{day} ") };
    let wait = i.left - i.since;
    format!("{day}{} {} {}", auto::clock(i.left), i.how, if wait < 60 { "at once".into() } else { format!("after {}", long(wait)) })
}

/// A wait, to the minute for its first day: an hour is long, and `5h` said the same for one.
pub fn long(secs: i64) -> String {
    match secs {
        ..60 => "now".into(),
        s @ ..3600 => format!("{}m", s / 60),
        s @ ..86400 => format!("{}h{:02}", s / 3600, s / 60 % 60),
        s => format!("{}d", s / 86400),
    }
}

/// `ph waiting [--history [TEXT]]`, and what the phantom does with a row. `panes`: every pane as `ph ls --json` has it.
pub fn command(a: &[String], as_json: bool, panes: fn(&Value) -> Vec<Value>) -> Result<String, String> {
    if a.first().is_some_and(|w| w == "--history") {
        let all = history(&a[1..].iter().filter(|w| *w != "--json").cloned().collect::<Vec<_>>().join(" "));
        if as_json {
            return Ok(json!(all).to_string());
        }
        let line = |i: &Item| format!("{:<34} {:<21} {}", ended(i), i.who, i.words());
        return Ok(if all.is_empty() { "nothing left the list".into() } else { all.iter().map(line).collect::<Vec<_>>().join("\n") });
    }
    // The phantom's own (core/inbox.rs): a row more, in other words, or out.
    if let Some(what) = a.first().and_then(|w| w.strip_prefix("--")).filter(|w| ["add", "look", "change", "drop"].contains(w)) {
        let [_, of, text @ ..] = a else { return Err(crate::rows::usage("waiting")) };
        // A row is there to be changed or taken out. What is added is for a pane, and 3 is p3 as everywhere.
        let row = if ["change", "drop"].contains(&what) { of.parse::<u64>().unwrap_or(0) } else { 0 };
        let of = if row > 0 { String::new() } else { client::pane(of) };
        return client::ask(json!({"op": "row", "state": what, "pane": of, "a": row, "text": client::one_line(&text.join(" "))}));
    }
    if let Some(w) = a.iter().find(|w| *w != "--json") {
        let why = if w.starts_with('-') { format!("unknown option {w}") } else { format!("{w:?} is one word too many") };
        return Err(format!("{why}; {}", crate::rows::usage("waiting")));
    }
    let s: Value = serde_json::from_str(&client::ask(json!({"op": "state"}))?).unwrap_or_default();
    let mut all = s["waiting"].as_array().cloned().unwrap_or_default();
    // What `ph ls` has of the pane, and over that what waits in it.
    let panes = panes(&s);
    for i in &mut all {
        if let Some(mut p) = panes.iter().find(|p| p["pane"] == i["pane"] && i["pane"] != "").cloned() {
            i.as_object().into_iter().flatten().for_each(|(k, v)| p[k] = v.clone());
            *i = p;
        }
    }
    if as_json {
        return Ok(json!(all).to_string());
    }
    let text = |p: &Value, k: &str| p[k].as_str().unwrap_or("").to_string();
    // For what it does with a row, which nobody else can.
    let numbers = client::my_pane() == client::PHANTOM;
    let held = s["held"].as_array().into_iter().flatten().filter(|_| numbers).filter_map(Value::as_str).map(|h| format!("with the phantom, {h}")).collect::<Vec<_>>();
    let line = |p: &Value| {
        let kind = text(p, "kind").replace("needs", "needs you").replace(ASKED, "needs you");
        let says = [kind, text(p, "message")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(": ");
        format!("{:<6} {:<21} {:<8} {:>4}  {says}{}", text(p, "pane"), text(p, "tab_name"), text(p, "state"), find::age(p["waiting_since"].as_i64().unwrap_or(0)), if numbers { format!("  #{}", p["n"]) } else { String::new() })
    };
    let none = all.is_empty().then(|| "no pane is waiting for you".to_string());
    Ok(none.into_iter().chain(all.iter().map(line)).chain(held).collect::<Vec<_>>().join("\n"))
}

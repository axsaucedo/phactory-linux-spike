// What the owner can set, in one table: `ph set` lists and changes it, and the settings box (C-a S,
// views.rs) shows it. Not here: the file it is kept in (saved.rs), and what a setting does.
use super::Core;
use crate::{look, notify, rows};
use serde_json::{Value, json};

/// A setting. It is changed with `ph set NAME=VALUE`.
pub(super) struct Set {
    pub(super) group: &'static str,
    pub(super) name: &'static str,
    pub(super) what: &'static str,
    pub(super) choices: &'static [&'static str],
    /// What it takes beside its choices, or without any.
    pub(super) or: &'static str,
    pub(super) value: String,
}

/// Their order in the list and in the box.
const GROUPS: [&str; 6] = ["Look", "Layout", "Notifications", "Phantom", "Mac", "Keys"];

impl Core {
    pub(super) fn settings(&self) -> Vec<Set> {
        let look = look::SETTINGS.iter().enumerate().map(|(i, s)| {
            let group = if ["sidebar", "width", "group", "side", "pad"].contains(&s.name) { "Layout" } else { "Look" };
            Set { group, name: s.name, what: s.what, choices: s.choices, or: if i == look::WIDTH { "20 to 64" } else { "" }, value: self.fx.look.value(i) }
        });
        let now = self.notify.settings();
        let told = notify::SETTINGS.iter().map(|s| Set { group: "Notifications", name: s.name, what: s.what, choices: s.choices, or: if s.choices.is_empty() { "a number" } else { "" }, value: now.get(s.name).cloned().unwrap_or_default() });
        let set = |group, name, what, choices, or, value: &str| Set { group, name, what, choices, or, value: value.into() };
        let l = &self.lead;
        let or_else = |value: &str, without: &str| if value.is_empty() { without.to_string() } else { value.into() };
        let more = [
            set("Phantom", "phantom", "Claude Code itself, or none", &super::lead::USE, "a command of your own", self.lead_use()),
            set("Phantom", "check", "minutes until it looks at a session that ended and did not say how", &["off", "5", "15", "30"], "minutes up to 1440", &if l.check == 0 { "off".to_string() } else { l.check.to_string() }),
            set("Phantom", "model", "the model it starts with", &[], "the whole id of a model", &or_else(&l.model, crate::lead::MODEL)),
            set("Phantom", "panel", "what stands on the right of its tab: the page of its tasks, nothing, or the Phactory Floor", &["on", "off", "floor"], "a command with its path, for a program of your own there", &or_else(&l.panel, "on")),
            set("Phantom", "map", "what Tab shows on that page", &[], "a command, or off", &or_else(&l.map, "off")),
            set("Phantom", "backup", "a private repository that gets the history of its notes", &[], "off here; an address with ph set backup=ADDRESS in a shell", &or_else(&l.backup, "off")),
            set("Mac", "awake", "the Mac stays awake: always, or while an agent works", &["off", "working", "on"], "", &or_else(&self.awake.mode, "off")),
            set("Keys", "prefix", "the key before ph's own", &[], "ctrl and a letter, as C-b", &format!("C-{}", self.leader)),
        ];
        let mut all: Vec<Set> = look.chain(told).chain(more).collect();
        all.sort_by_key(|s| GROUPS.iter().position(|g| *g == s.group));
        all
    }

    /// What `ph set` prints.
    pub(super) fn list_settings(&self) -> String {
        let (mut out, mut group) = (String::new(), "");
        for s in self.settings() {
            if s.group != group {
                out += &format!("{}{}\n", if group.is_empty() { "" } else { "\n" }, s.group);
                group = s.group;
            }
            let takes = [s.choices.join(" "), s.or.into()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", or ");
            out += &format!("{:<8} {:<10} {}\n{:20}{takes}\n", s.name, s.value, s.what, "");
        }
        if !self.pins.is_empty() {
            out += "\nPinned projects\n";
        }
        self.pins.iter().for_each(|p| out += &format!("pin      {p}\n"));
        out
    }

    pub(super) fn settings_json(&self) -> Value {
        let mut all: serde_json::Map<_, _> = self.settings().into_iter().map(|s| (s.name.to_string(), json!(s.value))).collect();
        all.insert("pins".into(), json!(self.pins));
        all.into()
    }

    /// `NAME=VALUE`, each a word, and what there is to say of each. The words of the look and of the notifications are
    /// tried first and changed last, so that a wrong word changes none of them. The others are done one after the
    /// other, and end at the first that cannot be.
    pub(super) fn set(&mut self, words: &[String]) -> Result<String, String> {
        let all = self.settings();
        let (mut look, mut told, mut others) = (String::new(), String::new(), Vec::new());
        for w in words {
            let (name, value) = w.split_once('=').ok_or_else(|| format!("{w:?} is not a setting; say for example glow=high"))?;
            match all.iter().find(|s| s.name == name) {
                Some(s) if ["Look", "Layout"].contains(&s.group) => look += &format!("{w} "),
                Some(s) if s.group == "Notifications" => told += &format!("{w} "),
                None if name == "unpin" && !self.pins.iter().any(|p| p == value) => return Err(format!("not pinned: {value}")),
                None if !["pin", "unpin"].contains(&name) => return Err(format!("no setting {name:?}; there are {}, pin, unpin", all.iter().map(|s| s.name).collect::<Vec<_>>().join(", "))),
                _ => others.push((name, value)),
            }
        }
        let mut new = self.fx.look;
        new.change(&look)?;
        self.notify.could(&told)?;
        let mut said = Vec::new();
        for (name, value) in others {
            said.push(match name {
                "pin" | "unpin" => {
                    self.pin(value, name == "pin");
                    format!("{name}={value}")
                }
                "prefix" => {
                    (self.leader, self.prefix) = (rows::leader(value)?, false);
                    format!("prefix={value}")
                }
                "awake" => format!("awake={}", self.change_awake(value)?),
                _ => self.change_lead(name, value)?,
            });
        }
        if new != self.fx.look {
            self.set_look(new);
            self.check_power();
        }
        self.notify.change(&told)?;
        said.extend(look.split_whitespace().chain(told.split_whitespace()).map(String::from));
        Ok(said.join("\n"))
    }

    /// The same by a key or a click: in the log like the command, and what is wrong is said in the status line.
    pub(super) fn set_here(&mut self, word: &str) {
        // An address may have a password in it, and so may a command, so the log has no value at all. On the status line that of backup is hidden.
        let shown = if word.starts_with("backup=") { "backup=..." } else { word };
        let name = word.split_once('=').map_or("...".into(), |w| format!("{}=...", w.0));
        self.log(json!({"op": "set", "argv": [name], "from": format!("client {}", self.from.unwrap_or(0))}));
        if let Err(e) = self.set(&[word.into()]) {
            self.say(&format!("ph set {shown}"), e);
        }
    }
}

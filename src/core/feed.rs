// Programs that stay connected (`ph feed`) and what each shows in ph while it does: what it
// sets is not saved, and goes with the connection. A row for something that has no pane is a pane
// in no tab, whose program begins when he goes to it: so all that ph does with an agent's pane
// holds for it. Not here: the connection (server.rs, stream.rs).
use super::pane::{Fg, Pane, env_of};
use super::views::id_of;
use super::{Core, Tab};
use crate::state::{State, WORDS};
use crate::clock::{self, Instant};
use crate::layout::{Node, PaneId};
use crate::index;
use crate::plug::{self, Plugin};
use crate::proto::{self, Reply, Req, frame};
use crate::pty;
use crate::stream::{self, Sub};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{ChildStdin, Command, Stdio};
use std::time::Duration;

/// Of all feeds together. Each is a small shell that waits, and one of the 511 terminals of macOS.
const ROWS: usize = 100;
/// What waits in a row for him to come, and is then the program, on a clean screen.
const WAITS: &str = "read -r _ && printf '\\033[H\\033[2J' && exec \"$@\"";

/// What is kept of what a feed that ph started says about its errors.
const LOG: usize = 1 << 20;
/// After this time one that has ended is started once more.
const AGAIN: Duration = Duration::from_secs(60);
/// Ends the job of such a feed once its own input does: that is with ph, however hard that ends.
const WATCH: &str = "read -r _; kill -HUP -- -$1; sleep 1; kill -KILL -- -$1";

/// The program of a line `feed = COMMAND`, which ph has started.
pub(super) struct Started {
    pid: i32,
    /// How it ended, or why it did not start; empty while it runs.
    ended: String,
    /// The input of what ends it: held open, and nothing is written.
    watch: Option<ChildStdin>,
    /// Whether this is the one more start that each has, and when it is due for one that had none.
    second: bool,
    again: Option<Instant>,
}

pub(super) struct Feed {
    pub(super) sub: Sub,
    /// Empty for one that only listens.
    pub(super) name: String,
    /// The process group it is in, which tells one that ph started last from one of before.
    group: i32,
    /// What its entry in the sidebar says at the right, if it has one.
    entry: Option<String>,
    /// What it says on the status line, while ph has nothing to say there.
    line: String,
    /// The last of its lines that was wrong, and why.
    refused: String,
    /// What it was told last: of every pane its name, state, kind, message, tab and parent, and of the one
    /// in front its name and folder.
    told: BTreeMap<PaneId, [String; 7]>,
    front: (String, String),
    /// Who waits for him, as it was told last.
    waiting: Value,
}

/// What a program says, as a row can show it.
pub(super) fn short(s: &str, most: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(most).collect()
}

fn said(r: Reply) -> Vec<u8> {
    frame(b'J', &serde_json::to_vec(&Reply { v: proto::PROTO, ..r }).unwrap_or_default())
}

impl Core {
    /// The feeds that are connected, by name, for `state`.
    pub(super) fn feed_names(&self) -> Vec<&str> {
        self.feeds.iter().map(|f| if f.name.is_empty() { "-" } else { f.name.as_str() }).collect()
    }

    /// The first request of a connection. One of each name, so that two never fight over a line.
    pub(super) fn begin_feed(&mut self, r: &Req, conn: Option<(u64, UnixStream)>) -> Option<Reply> {
        let Some((id, sock)) = conn else { return Some(Reply::err("feed needs a connection")) };
        // SAFETY: asks about a process, and says -1 of one that is gone.
        let group = unsafe { libc::getpgid(proto::peer(&sock)) };
        if let Some(f) = self.feeds.iter().find(|f| !r.name.is_empty() && f.name == r.name) {
            // One that was started before a restart may have come late and taken the name.
            if f.group == group || self.started.get(&r.name).is_none_or(|s| s.pid != group) {
                return Some(Reply::err(format!("a feed {} is connected already", r.name)));
            }
            self.feed_gone(f.sub.id);
        }
        let Some(sub) = stream::start(id, None, sock, usize::MAX) else { return Some(Reply::err("cannot start stream")) };
        sub.push(&said(Reply::ok()));
        // It says anew what there is, so nothing of an earlier run stays that he has not opened.
        let old: Vec<PaneId> = self.panes.values().filter(|p| p.unopened && p.feed == r.name).map(|p| p.id).collect();
        old.into_iter().for_each(|id| self.close_pane(id));
        self.feeds.push(Feed { sub, name: r.name.clone(), group, entry: None, line: String::new(), refused: String::new(), told: BTreeMap::new(), front: Default::default(), waiting: Value::Null });
        None
    }

    /// Each one after it. Only what is wrong is answered.
    pub(super) fn feed(&mut self, id: u64, r: Result<Box<Req>, String>) {
        let Some(i) = self.feeds.iter().position(|f| f.sub.id == id) else { return };
        let done = r.and_then(|r| match r.op.as_str() {
            _ if self.feeds[i].name.is_empty() => Err("a feed without a name only listens".into()),
            "entry" => {
                self.feeds[i].entry = Some(short(&r.text, 12));
                Ok(())
            }
            "status" => {
                self.feeds[i].line = short(&r.text, 60);
                Ok(())
            }
            "float" => self.feed_float(&self.feeds[i].name.clone(), &r),
            "row" => self.feed_row(self.feeds[i].name.clone(), &r).map_err(|e| format!("{}: {e}", short(&r.pane, 60))),
            other => Err(format!("a feed has no op {other:?}")),
        });
        if let Err(e) = done {
            self.feeds[i].refused = short(&e, 300);
            let e = said(Reply::err(e));
            // One that has read nothing for 8 MB is not there.
            if !self.feeds.iter().any(|f| f.sub.id == id && f.sub.push(&e)) {
                self.feed_gone(id);
            }
        }
    }

    /// Its rows stay, and say that nobody knows any more.
    pub(super) fn feed_gone(&mut self, id: u64) {
        let Some(i) = self.feeds.iter().position(|f| f.sub.id == id) else { return };
        let f = self.feeds.remove(i);
        f.sub.close();
        self.float.take_if(|x| x.feed == f.name);
        let left: Vec<PaneId> = self.panes.values().filter(|p| !f.name.is_empty() && p.feed == f.name && p.exit.is_empty() && p.reporter.is_none()).map(|p| p.id).collect();
        for id in left {
            self.panes.entry(id).and_modify(|p| p.set_children(&[]));
            self.set_status(id, State::Unknown, "", &format!("{} is gone", f.name));
        }
    }

    // ---- rows without a pane ----

    /// A row by its key, which is the pane's name: new, changed, or with the state `closed` gone.
    fn feed_row(&mut self, feed: String, r: &Req) -> Result<(), String> {
        let state = State::of(&r.state).filter(|s| *s != State::None);
        if r.pane.is_empty() || r.pane != short(&r.pane, 60).trim() || state.is_none() && r.state != "closed" {
            return Err(format!("a row needs pane, its key of at most 60 characters, and a state: {WORDS}, closed"));
        }
        // The lead's, one that ph gives itself, one that begins like an option or `+mac`.
        if r.pane == crate::client::PHANTOM || r.pane.starts_with(['-', '+']) || r.pane.strip_prefix('p').is_some_and(|n| n.parse::<u32>().is_ok()) {
            return Err("ph uses this name itself; give the row another key".into());
        }
        let id = match self.panes.values().find(|p| p.name == r.pane) {
            Some(p) if p.feed != feed => return Err(format!("a pane named {} exists", r.pane)),
            Some(p) if r.state == "closed" => {
                // Once open it is his.
                if p.unopened {
                    self.close_pane(p.id);
                }
                return Ok(());
            }
            Some(p) => p.id,
            None if r.state == "closed" => return Ok(()),
            None if r.argv.is_empty() => return Err("a row needs argv, the command that opens it".into()),
            None if self.panes.values().filter(|p| p.unopened).count() >= ROWS => return Err(format!("there are {ROWS} rows already")),
            None if !r.cwd.is_empty() && !std::path::Path::new(&r.cwd).is_dir() => return Err(format!("no such folder: {}", r.cwd)),
            None => {
                let (id, name) = self.fresh(&r.pane);
                let run = ["/bin/sh", "-c", WAITS, "row"].map(String::from).into_iter().chain(r.argv.clone()).collect();
                self.start_pane(id, name, r.argv.clone(), run, (r.cwd.clone(), &env_of(r)?), (80, 24))?;
                self.panes.entry(id).and_modify(|p| (p.explicit, p.unopened, p.feed) = (true, true, feed));
                self.panes.values_mut().filter(|p| p.under == r.pane).for_each(|p| p.by = id);
                id
            }
        };
        let by = self.panes.values().find(|p| p.name == r.parent).map_or(0, |p| p.id);
        let Some(p) = self.panes.get_mut(&id) else { return Ok(()) };
        (p.by, p.under, p.called, p.fg) = (by, r.parent.clone(), short(if r.name.is_empty() { &r.pane } else { &r.name }, 60), None);
        // Open, its program can say its state itself, and knows better.
        if p.exit.is_empty() && p.reporter.is_none() {
            p.set_children(&r.children);
            self.set_status(id, state.unwrap_or_default(), &short(&r.kind, 20), &short(&r.text, 300));
        }
        Ok(())
    }

    /// He goes to a row: it has a tab now, and its program begins.
    pub(super) fn open_row(&mut self, id: PaneId) {
        let Some(p) = self.panes.get_mut(&id).filter(|p| p.unopened) else { return };
        p.unopened = false;
        let name = p.called.clone();
        self.tabs.push(Tab { root: Node::Leaf(id), active: id, name, zoom: None, full: false, arranged: None, hidden: false });
        self.relayout();
        if let Some(p) = self.panes.get(&id) {
            p.input.send(b"\r".to_vec());
        }
    }

    // ---- what happens, told to each ----

    pub(super) fn tell_feeds(&mut self, e: &Value) {
        let f = frame(b'E', e.to_string().as_bytes());
        let gone: Vec<u64> = self.feeds.iter().filter(|x| !x.sub.push(&f)).map(|x| x.sub.id).collect();
        gone.into_iter().for_each(|id| self.feed_gone(id));
    }

    /// Panes that came, went or say something else now, and the one in front: seen by comparing, once
    /// for each round of the loop, since much opens and closes them. So a new feed is told of all there
    /// are in the same way, and one state that a next one replaced at once is left out.
    pub(super) fn tell_changes(&mut self) {
        if self.feeds.is_empty() || self.shutting.is_some() {
            return;
        }
        let fg = |p: &Pane| p.fg.clone().unwrap_or_else(|| self.fg_info(p));
        let tab = |p: &Pane| self.tab_of(p.id).unwrap_or_default().to_string();
        let now: BTreeMap<PaneId, [String; 7]> = self.panes.values().map(|p| (p.id, [p.name.clone(), Self::shown(p, &fg(p)).word().into(), p.kind.clone(), p.msg.clone(), p.called.clone(), tab(p), self.name_of(Some(p.by))])).collect();
        let front = self.focus().and_then(|id| self.panes.get(&id)).map(|p| (p.id, p.name.clone(), fg(p).cwd)).unwrap_or_default();
        let waiting = self.waiting_json();
        // By the daemon's clock, or a test that sends it ahead would make each row another one.
        let mut same = waiting.clone();
        same.as_array_mut().into_iter().flatten().for_each(|r| r["waiting_since"] = json!(r["waiting_since"].as_i64().unwrap_or(0) + clock::ahead()));
        let mut feeds = std::mem::take(&mut self.feeds);
        let mut gone = Vec::new();
        for f in &mut feeds {
            let mut all: Vec<Value> = f.told.iter().filter(|t| !now.contains_key(t.0)).map(|t| json!({"event": "closed", "pane": t.1[0]})).collect();
            all.extend(now.iter().filter(|n| f.told.get(n.0) != Some(n.1)).map(|n| self.heard(if f.told.contains_key(n.0) { "state" } else { "opened" }, *n.0)));
            if !all.is_empty() {
                f.told = now.clone();
            }
            if (&f.front.0, &f.front.1) != (&front.1, &front.2) {
                all.push(self.heard("focus", front.0));
                f.front = (front.1.clone(), front.2.clone());
            }
            // The whole list: its order counts, and what the Mac itself needs is of no pane.
            if f.waiting != same {
                all.push(json!({"event": "waiting", "rows": waiting}));
                f.waiting = same.clone();
            }
            if !all.iter().all(|e| f.sub.push(&frame(b'E', e.to_string().as_bytes()))) {
                gone.push(f.sub.id);
            }
        }
        self.feeds = feeds;
        gone.into_iter().for_each(|id| self.feed_gone(id));
        self.tell_float_panes();
    }

    /// An event of a pane, with what `ph ls --json` says of it, by the same names.
    fn heard(&self, event: &str, id: PaneId) -> Value {
        let Some(p) = self.panes.get(&id) else { return json!({"event": event, "pane": ""}) };
        let fg: Fg = p.fg.clone().unwrap_or_else(|| self.fg_info(p));
        let tab = self.tab_of(id).map_or(0, |t| self.number_of(t));
        json!({
            "event": event, "pane": p.name, "parent": self.name_of(Some(p.by)), "state": Self::shown(p, &fg), "kind": p.kind, "message": p.msg,
            "tab": tab, "program": fg.prog, "folder": fg.cwd, "since": index::now() - p.since.elapsed().as_secs() as i64,
        })
    }

    /// What they say on the status line, each after its name, and in the order of the names: in that of
    /// connecting, chance would say at each start whose words find room.
    pub(super) fn feed_lines(&self) -> Vec<(String, String)> {
        let mut all: Vec<_> = self.feeds.iter().filter(|f| !f.line.is_empty()).map(|f| (f.name.clone(), f.line.clone())).collect();
        all.sort();
        all
    }

    // ---- those that ph starts ----

    /// When ph starts. One that ends is started once more and then no more, so none can loop.
    pub fn start_feeds(&mut self) {
        for p in plug::all(&self.dir().unwrap_or_default()).iter().filter(|p| !p.get("feed").is_empty() && !p.asleep) {
            let _ = self.start_feed(p, false);
        }
    }

    fn start_feed(&mut self, p: &Plugin, second: bool) -> Result<(), String> {
        let (started, err) = match self.spawn_feed(p, second) {
            Ok((pid, watch)) => (Started { pid, ended: String::new(), watch: Some(watch), second, again: None }, Ok(())),
            Err(e) => (Started { pid: 0, ended: format!("did not start: {}", short(&e, 100)), watch: None, second, again: None }, Err(e)),
        };
        self.started.insert(p.name.clone(), started);
        err
    }

    pub(super) fn feeds_due(&self) -> Option<Instant> {
        self.started.values().filter_map(|s| s.again).min()
    }

    /// Those whose minute is over, but for one that somebody runs by hand now, or that is no plugin any more.
    pub(super) fn feeds_again(&mut self, now: Instant) {
        let mut due = Vec::new();
        for (name, s) in self.started.iter_mut().filter(|s| s.1.again.is_some_and(|t| now >= t)) {
            s.again = None;
            due.push(name.clone());
        }
        for name in due.iter().filter(|n| !self.feeds.iter().any(|f| f.name == **n)).cloned().collect::<Vec<_>>() {
            if let Ok(p) = plug::read(&self.dir().unwrap_or_default(), &name).and_then(|p| p.argv("feed").map(|_| p)) {
                let _ = self.start_feed(&p, true);
            }
        }
        self.dirty |= !due.is_empty();
    }

    fn spawn_feed(&self, p: &Plugin, second: bool) -> Result<(i32, ChildStdin), String> {
        let (argv, dir) = (p.argv("feed")?, self.dir().ok_or("ph has no folder")?);
        let failed = |e: std::io::Error| e.to_string();
        let data = format!("{dir}/plugins-data/{}", p.name);
        std::fs::create_dir_all(&data).map_err(failed)?;
        // The second start keeps what the first one said, which is why it ended.
        let mut log = std::fs::OpenOptions::new().create(true).write(true).truncate(!second).open(format!("{data}/feed.log")).map_err(failed)?;
        log.seek(std::io::SeekFrom::End(0)).map_err(failed)?;
        let mut cmd = Command::new(&argv[0]);
        cmd.args(&argv[1..]).current_dir(&p.dir).envs(p.env()).env("PH_DIR", &dir).env("PH_SOCK", &self.cfg.sock_path).env_remove("PH_PANE");
        pty::take_signals(&mut cmd);
        let mut c = cmd.process_group(0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().map_err(failed)?;
        let (pid, mut err) = (c.id() as i32, c.stderr.take().ok_or("it has no output")?);
        std::thread::spawn(move || {
            let (mut buf, mut len) = ([0; 4096], 0);
            while let Some(n) = err.read(&mut buf).ok().filter(|n| *n > 0) {
                if len > LOG {
                    let _ = log.set_len(0).and_then(|_| log.rewind());
                    len = 0;
                }
                len += n;
                let _ = log.write_all(&buf[..n]);
            }
        });
        let mut sh = Command::new("/bin/sh");
        sh.args(["-c", WATCH, "watch", &pid.to_string()]).process_group(0).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        match sh.spawn().map(|mut w| w.stdin.take()) {
            Ok(Some(w)) => Ok((pid, w)),
            _ => {
                pty::kill_group(pid, libc::SIGKILL);
                Err("nothing could watch it".into())
            }
        }
    }

    /// `ph plugins restart`, also for one that ph has not started yet.
    pub(super) fn restart_feed(&mut self, name: &str) -> Result<String, String> {
        let p = plug::read(&self.dir().unwrap_or_default(), name)?;
        p.argv("feed")?;
        if let Some(id) = self.feeds.iter().find(|f| f.name == name).map(|f| f.sub.id) {
            self.feed_gone(id); // or the new one would find its name taken
        }
        self.start_feed(&p, false).map(|_| format!("the feed of {name} is started"))
    }

    /// Its plugin is gone, or has no feed any more: it ends for good, and what it showed goes with it.
    pub(super) fn stop_feed(&mut self, name: &str) {
        if let Some(id) = self.feeds.iter().find(|f| f.name == name).map(|f| f.sub.id) {
            self.feed_gone(id);
        }
        self.started.remove(name); // and with it the input of what ends it
        let rows: Vec<PaneId> = self.panes.values().filter(|p| p.feed == name && p.unopened).map(|p| p.id).collect();
        rows.into_iter().for_each(|id| self.close_pane(id));
        self.dirty = true;
    }

    /// Whether the yes to a plugin is the person's: from its page, in the popup, that no session opened, after a key of
    /// theirs. Nothing else types there (`Pane::adds`).
    pub(super) fn may_add(&self, r: &Req) -> Result<(), String> {
        let page = self.popup.as_ref().and_then(|p| self.panes.get(&p.id)).filter(|p| p.name == r.from && p.adds && p.opener == 0 && !p.env.contains_key(crate::told::STARTED_BY));
        page.filter(|p| p.keyed).map(|_| ()).ok_or("only the person says yes to a plugin, on the page that ph plugins add opens".into())
    }

    /// A program ended: was it one of these?
    pub(super) fn feed_ended(&mut self, pid: i32, status: &str) -> bool {
        let Some(s) = self.started.values_mut().find(|s| s.pid == pid && s.ended.is_empty()) else { return false };
        (s.ended, s.watch) = (format!("ended with {status}"), None);
        s.again = (!s.second).then(|| Instant::now() + AGAIN);
        self.dirty = true;
        true
    }

    /// The plugins that ph has started and that are not there.
    pub(super) fn feeds_missing(&self) -> Vec<String> {
        let gone = self.started.iter().filter(|(name, s)| !s.ended.is_empty() && !self.feeds.iter().any(|f| f.name == **name));
        gone.map(|(name, s)| format!("the plugin {name}: its feed {}", s.ended)).collect()
    }

    /// For `ph plugins`: how the feed of each plugin is, and what it shows.
    pub(super) fn feeds_json(&self) -> Value {
        let names: BTreeSet<&String> = self.started.keys().chain(self.feeds.iter().map(|f| &f.name)).chain(self.panes.values().map(|p| &p.feed)).filter(|n| !n.is_empty()).collect();
        let of = |name: &String| {
            let f = self.feeds.iter().find(|f| f.name == *name);
            let state = match self.started.get(name) {
                _ if f.is_some() => "running",
                Some(s) if s.ended.is_empty() => "running, but not connected by ph feed",
                Some(s) => &s.ended,
                None => "not connected",
            };
            let rows: Vec<Value> = self.panes.values().filter(|p| p.feed == *name).map(|p| json!({"pane": p.name, "name": p.called, "state": Self::shown(p, &Fg::default()), "message": p.msg, "open": !p.unopened})).collect();
            let again = f.is_none() && self.started.get(name).is_some_and(|s| s.again.is_some());
            (name.clone(), json!({"feed": state, "again": again, "entry": f.and_then(|f| f.entry.as_ref()), "status": f.map_or("", |f| &f.line), "refused": f.map_or("", |f| &f.refused), "rows": rows}))
        };
        json!({"path": std::env::var("PATH").unwrap_or_default(), "feeds": names.into_iter().map(of).collect::<serde_json::Map<_, _>>()})
    }

    // ---- its entry in the sidebar ----

    /// The entries by name, each with the number of its line and what it says.
    pub(super) fn feed_entries(&self) -> Vec<(PaneId, String, String)> {
        let ended = self.started.iter().filter(|s| !s.1.ended.is_empty() && !self.feeds.iter().any(|f| f.name == *s.0)).map(|s| (s.0, "ended"));
        let mut all: Vec<_> = self.feeds.iter().filter_map(|f| Some((&f.name, f.entry.as_deref()?))).chain(ended).collect();
        all.sort();
        all.into_iter().map(|(name, says)| (id_of(&format!("feed {name}")), name.clone(), says.into())).collect()
    }

    pub(super) fn feed_of(&self, id: PaneId) -> Option<String> {
        self.feed_entries().into_iter().find(|e| e.0 == id).map(|e| e.1)
    }

    /// Enter on it opens the view of the plugin with that name.
    pub(super) fn press_feed(&mut self, name: &str) {
        let opened = plug::read(&self.dir().unwrap_or_default(), name).and_then(|p| self.open_plugin(&p));
        if let Err(e) = opened {
            self.say(name, e);
        }
    }
}

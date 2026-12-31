// Does ph answer at once? Every action of the host user is played in the real client, with 30 panes, and
// timed as their terminal sees it: from the byte that it sends to the first frame that shows something new,
// and to the last one that changes a word. Over LIMIT is red, and so is an action that shows nothing at all
// (adrs/verification.md). A sentence that stands already is no change either, so what only says something
// waits until that has gone.
//
// While C-a waits for its key the screen says so. That this goes out is no answer to the key, so a frame counts
// only when it is neither the screen before C-a nor the one after it.
//
//   runner answers --daemon-cmd 'CMD' [--only GROUP,'WHAT*'] [--repeat 3] [--json FILE]
//   runner answers-broken --daemon-cmd 'CMD' [--only NAME] [--json FILE]    the same with the way broken: what
//                                  is on the screen, and when, while ph is held, a file cannot be written, ...
//
// The words of a step, with _ for a blank: a key (C-a, Enter, x), 'TEXT to type, @TEXT a click on it,
// ~TEXT wait until it is on the screen, !TEXT until it is gone, $ARGS a ph command, +N wait N ms.
use crate::daemon::{Daemon, new_sock};
use crate::term::{answer_as, ask, find, ph_bin, ready, spawn_in_pty, write_all};
use crate::wf::outer_key;
use crate::{bench, chosen, fake_path, make_temp};
use ph_tools::{mkdir_all, write_file};
use serde_json::{Value, json};
use std::collections::hash_map::DefaultHasher;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

const COLS: i64 = 200;
const ROWS: i64 = 55;
/// The most from a key to the first change, in ms.
const LIMIT: f64 = 100.0;
/// An action that shows nothing for so long is silent.
const SILENT: u64 = 1000;
/// The screen is at rest after so long without a byte.
const REST: u64 = 120;

struct Act {
    group: &'static str,
    what: &'static str,
    before: &'static str,
    keys: &'static str,
    /// On the screen once it is finished. Empty: whatever it is when it comes to rest.
    want: &'static str,
    undo: &'static str,
}

const fn a(group: &'static str, what: &'static str, before: &'static str, keys: &'static str, want: &'static str, undo: &'static str) -> Act {
    Act { group, what, before, keys, want, undo }
}

/// Each begins in the pane "home", alone in the first tab, with nothing open, and ends there.
/// Of the group "side" only with the sidebar; of "idle" are those that have nothing to do, which must say so.
const ACTS: &[Act] = &[
    a("keys", "C-a", "", "C-a", "", "Escape"),
    a("keys", "a letter to a shell", "", "x", "", "Backspace"),
    a("keys", "C-a s", "C-a", "s", "", "C-a x"),
    a("keys", "C-a i", "C-a", "i", "", "C-a x"),
    a("keys", "C-a !", "C-a s +50 C-a", "!", "", "C-a x $focus_home"),
    a("keys", "C-a }", "$focus_a1 C-a", "}", "", "C-a {"),
    a("keys", "C-a {", "$focus_a1 C-a", "{", "", "C-a }"),
    a("keys", "C-a =", "$focus_d1 C-a", "=", "", ""),
    a("keys", "C-a z", "$focus_a1 C-a", "z", "", "C-a z"),
    a("keys", "C-a Z", "$focus_a1 C-a", "Z", "", "C-a Z"),
    a("keys", "C-a x", "C-a s +50 C-a", "x", "", ""),
    a("keys", "C-a b", "$focus_c1 C-a", "b", "", "$show_c1"),
    a("keys", "C-a , and its name", "C-a", ",", "", "Escape"),
    a("keys", "C-a m", "C-a", "m", "", "Escape $set_sidebar=SIDE"),
    a("keys", "C-a e", "C-a", "e", "overview", "Escape"),
    a("keys", "C-a a", "C-a", "a", "automations", "Escape"),
    a("keys", "C-a p", "C-a", "p", "", "+150 Escape +50"),
    a("keys", "C-a S", "C-a", "S", "what it does", "Escape"),
    a("keys", "C-a [", "C-a", "[", "", "q"),
    a("keys", "C-a PageUp", "C-a", "PageUp", "", "q"),
    a("keys", "C-a c", "C-a", "c", "", "C-a x $focus_home"),
    a("keys", "C-a 2", "C-a", "2", "", "M-1"),
    a("keys", "M-2", "", "M-2", "", "M-1"),
    a("keys", "C-Tab", "", "C-Tab", "", "M-1"),
    a("keys", "C-S-Tab", "M-2", "C-S-Tab", "", "M-1"),
    a("keys", "C-l", "$focus_a1", "C-l", "", ""),
    a("keys", "C-h", "$focus_a2", "C-h", "", ""),
    a("keys", "C-j", "$focus_a2", "C-j", "", ""),
    a("keys", "C-k", "$focus_a3", "C-k", "", ""),
    a("keys", "C-Backslash", "$focus_a1 C-l", "C-backslash", "", ""),
    a("keys", "C-a h, resize", "$focus_a1 C-a", "h", "", "+700 C-a l +700"),
    a("keys", "C-a o", "$focus_a1 +600 $focus_home +600 C-a", "o", "", ""),
    a("keys", "C-a O", "$focus_a1 +600 $focus_home +600 C-a o C-a", "O", "", ""),
    a("keys", "C-a w", "C-a", "w", "overview", "Escape"),
    a("keys", "C-a /", "C-a", "/", "overview", "Escape"),
    a("keys", "C-a f", "C-a", "f", "", "+300 Escape +50"),
    a("keys", "C-a ?", "C-a", "?", "split right", "Escape +50"),
    a("keys", "C-a Space", "C-a", "Space", "", "+200 Escape +50"),
    a("keys", "C-a C-a", "$focus_long C-a", "C-a", "", "Backspace"),
    a("keys", "C-a g", "C-a", "g", "", "+300 $focus_home"),
    a("idle", "C-a K, no temporary session", "C-a", "K", "only a temporary", "!only_a_temporary"),
    a("idle", "C-a q, a key that ph has not", "C-a", "q", "", "+2100"),
    a("idle", "C-a z, alone in its tab", "C-a", "z", "", "+2100"),
    a("idle", "C-a }, alone in its tab", "C-a", "}", "", "+2100"),
    a("idle", "C-a =, alone in its tab", "C-a", "=", "", "+2100"),
    a("idle", "C-a !, alone in its tab", "C-a", "!", "", "!of_its_own_already"),
    a("idle", "C-a 9, no such tab", "C-a", "9", "", "+2100"),
    a("idle", "M-9, no such tab", "", "M-9", "", "+2100"),
    a("idle", "C-l, no pane there", "", "C-l", "", "+2100 $focus_home"),
    a("idle", "C-j, no pane there", "", "C-j", "", "+2100"),
    a("idle", "C-Backslash, never moved", "", "C-backslash", "", "+2100"),
    a("idle", "C-a h, no edge to move", "C-a", "h", "", "+2100 $set_width=48"),
    a("idle", "C-a s, no room", "$focus_n1 C-a s C-a s C-a s C-a s C-a s +2100 C-a", "s", "too small to split", "+2100"),
    a("idle", "C-a O, nothing ahead", "C-a", "O", "", "+2100"),
    a("overview", "a letter of the search", "C-a w", "b", "", "Escape Escape C-a w Escape"),
    a("overview", "a search that finds nothing", "C-a w 'zzq", "z", "", "Escape Escape C-a w Escape"),
    a("overview", "Down", "C-a w", "Down", "", "Escape"),
    a("overview", "j", "C-a w Down", "j", "", "Escape"),
    a("overview", "l", "C-a w Down", "l", "", "Escape"),
    a("overview", "h", "C-a w Down", "h", "", "l Escape"),
    a("overview", "Tab", "C-a w", "Tab", "", "Tab Escape"),
    a("overview", "Space, subagents", "C-a w Down", "Space", "", "Escape"),
    a("overview", "p, pin", "C-a w Down", "p", "", "p Escape"),
    a("overview", "m, move", "C-a w Down", "m", "", "Escape Escape"),
    a("overview", "Enter on what was found", "C-a w 'b2", "Enter", "", ""),
    a("overview", "a click on a row", "C-a w", "@b2", "", "Escape"),
    a("overview", "the wheel", "C-a w", "%65:b2", "", "Escape"),
    a("palette", "a letter", "C-a f +500", "b", "", "Escape +50"),
    a("palette", "Down", "C-a f +500", "Down", "", "Escape +50"),
    a("palette", "Enter on a pane", "C-a f +500 'b2 +200", "Enter", "", "+100"),
    a("palette", "a file, /", "C-a f +500", "/", "", "Escape +50"),
    a("palette", "Escape", "C-a f +500", "Escape", "", ""),
    a("quick", "a letter", "C-a Space +300", "x", "", "Backspace Escape +50"),
    a("quick", "Tab", "C-a Space +300", "Tab", "", "Escape +50"),
    a("quick", "C-t, the next tool", "C-a Space +300", "C-t", "", "Escape +50"),
    a("quick", "C-o, the folder", "C-a Space +300", "C-o", "", "Escape +50 Escape +50"),
    a("quick", "Enter, an agent starts", "C-a Space +300 'one", "Enter", "", "+400 C-a x +100"),
    a("quick", "Enter, a shell starts", "C-a Space +300 Tab +100 'pwd", "Enter", "", "+300 C-a x +100"),
    a("settings", "j", "C-a S k", "j", "", "Escape"),
    a("settings", "a filter", "C-a S /", "w", "", "Escape Escape"),
    a("settings", "a click on a row", "C-a S", "@wait", "", "Escape"),
    a("autos", "j", "C-a a", "j", "", "Escape"),
    a("autos", "r, run it now", "C-a a", "r", "", "+300 Escape"),
    a("autos", "p, pause", "C-a a", "p", "", "p Escape"),
    a("autos", "e, edit", "C-a a", "e", "", "+300 Escape +50 Escape"),
    a("autos", "n, a new one", "C-a a", "n", "", "+300 Escape +50 Escape"),
    a("autos", "d, remove", "C-a a", "d", "remove", "Escape Escape"),
    a("autos", "d y, a yes", "$auto_add_a0_--when_hourly_--cmd_true C-a a d ~remove_a0", "y", "!remove_a0", "Escape"),
    a("autos", "Enter, its runs", "C-a a", "Enter", "", "Escape Escape"),
    a("autos", "Enter on a run", "C-a a Enter", "Enter", "", "+300 q +50 Escape Escape"),
    a("mouse", "a click on a tab", "", "@_3_", "", "M-1"),
    a("mouse", "a click on a pane", "$focus_a1", "@a2", "", ""),
    a("mouse", "a click on φ", "", "@φ", "", "+300 $focus_home"),
    a("mouse", "the wheel in a pane", "$focus_long", "%64:line", "", "%65:line"),
    a("mouse", "a double click on a word", "$focus_long", "@@line", "", "+400"),
    a("mouse", "the edge of a pane", "$focus_a1", "^a2", "", "$resize_a1_right_5"),
    a("mouse", "a click on a link to a file", "$focus_link", "@doc.md", "Enter comments", "q +100"),
    a("side", "j", "C-a m", "j", "", "Escape"),
    a("side", "C-j, the next zone", "C-a m", "C-j", "", "Escape"),
    a("side", "Tab", "C-a m", "Tab", "", "Tab Escape"),
    a("side", "Enter, to its session", "C-a m C-j", "Enter", "", ""),
    a("side", "x, seen", "C-a m", "x", "", "D Escape"),
    a("side", "D, take it back", "C-a m x", "D", "", "Escape"),
    a("side", "s, snooze", "C-a m", "s", "", "D Escape"),
    a("side", "X, all seen", "C-a m", "X", "", "D D D D Escape"),
    a("side", "/", "C-a m", "/", "overview", "Escape Escape"),
    a("side", "C-d", "C-a m Tab", "C-d", "", "Tab Escape"),
    a("side", "a click on its title", "", "@waiting", "", "@tabs"),
    a("side", "a click on New", "", "@New", "", "+200 Escape +50 Escape"),
    a("side", "a click on Automations", "", "@Automations", "", "Escape Escape"),
    a("side", "a click on Projects", "", "@Projects", "", "+200 Escape Escape +50"),
    a("side", "a click on Settings", "", "@Settings", "what it does", "Escape Escape"),
    a("side", "a click on Keys", "", "@Keys", "split right", "+100 Escape Escape +50"),
    a("side", "a click on the search", "", "@search", "overview", "Escape Escape"),
    a("page", "ph view opens a page", "", "$view_doc.md", "Enter comments", "q +100"),
    a("page", "j", "$view_doc.md ~Enter_comments", "j", "", "q +100"),
    a("page", "C-d", "$view_doc.md ~Enter_comments", "C-d", "", "q +100"),
    a("page", "Enter, a comment", "$view_doc.md ~Enter_comments", "Enter", "", "Escape Escape q +100"),
    a("page", "a letter of a comment", "$view_doc.md ~Enter_comments Enter +50", "g", "", "Escape Escape q +100"),
    a("page", "Enter, the comment is kept", "$view_doc.md ~Enter_comments Enter +50 'good", "Enter", "", "q +100"),
    a("page", "q with a comment", "$focus_a1 $view_doc.md ~Enter_comments Enter +50 'good Enter +200", "q", "", "+2100"),
    a("page", "C-a z", "$focus_a1 $view_doc.md ~Enter_comments C-a", "z", "", "q +100"),
    a("page", "C-a s, take it out", "$focus_a1 $view_doc.md ~Enter_comments C-a", "s", "", "q +100"),
    a("plugin", "its key, a view that draws at once", "C-a", "t", "fast view", "Escape +50"),
    a("plugin", "its key, a view that needs 2 s", "C-a", "y", "slow view", "Escape +50"),
    a("plugin", "its key, a program that is not there", "C-a", "u", "", "+2100"),
    a("agents", "ph new, an agent in a tab", "", "$new_-n_fresh_claude", "", "+300 $close_fresh $focus_home"),
];

/// What the terminal shows: the text of each row, a number for its style, and the cursor.
#[derive(Clone, Default, PartialEq)]
struct Shot {
    rows: Vec<String>,
    look: Vec<u64>,
    cursor: String,
    /// The last picture that was sent: a page of ph view is one, and none of its words are in the cells.
    picture: u64,
}

impl Shot {
    fn has(&self, want: &str) -> bool {
        match want.strip_prefix('!') {
            Some(gone) => !self.rows.iter().any(|r| r.contains(gone)),
            None => self.rows.iter().any(|r| r.contains(want)),
        }
    }

    /// The rows that are not as in the other, for a person to read.
    fn news(&self, was: &Shot) -> Vec<String> {
        let new = self.rows.iter().zip(&was.rows).filter(|(a, b)| a != b).map(|(a, _)| a.replace(|c| c == '\u{10eeee}' || ('\u{300}'..'\u{370}').contains(&c), "").split_whitespace().collect::<Vec<_>>().join(" "));
        new.filter(|r| !r.is_empty()).collect()
    }
}

struct Eyes {
    child: Child,
    shot: Shot,
    cells: Vec<Vec<String>>,
}

impl Drop for Eyes {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn sum(v: &Value) -> u64 {
    let mut h = DefaultHasher::new();
    v.to_string().hash(&mut h);
    h.finish()
}

impl Eyes {
    fn new() -> Result<Eyes, String> {
        let args = ["screen-text", &COLS.to_string(), &ROWS.to_string(), "follow"].map(String::from);
        let child = Command::new(ph_bin()).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
        Ok(Eyes { child: child.map_err(|e| e.to_string())?, shot: Shot::default(), cells: Vec::new() })
    }

    fn see(&mut self, b: &[u8]) -> Result<(), String> {
        if let Some(i) = find(b, "\x1b_G") {
            let mut h = DefaultHasher::new();
            b[i..].hash(&mut h);
            self.shot.picture = h.finish();
        }
        let v: Value = serde_json::from_slice(&ask(&mut self.child, b)?).map_err(|e| e.to_string())?;
        let n = v["rows"].as_array().map_or(0, Vec::len);
        self.shot.rows.resize(n, String::new());
        self.shot.look.resize(n, 0);
        self.cells.resize(n, Vec::new());
        for y in 0..n {
            if let Some(r) = v["rows"][y].as_str() {
                self.shot.rows[y] = r.into();
            }
            if !v["styles"][y].is_null() {
                self.shot.look[y] = sum(&v["styles"][y]);
            }
            if let Some(c) = v["cells"][y].as_array() {
                self.cells[y] = c.iter().map(|c| c.as_str().filter(|c| !c.is_empty()).unwrap_or(" ").into()).collect();
            }
        }
        self.shot.cursor = format!("{} {}", v["cursor"], v["cursor_visible"]);
        Ok(())
    }

    /// The cell where a text begins, the first from the top.
    fn find(&self, what: &str) -> Option<(usize, usize)> {
        self.cells.iter().enumerate().find_map(|(y, row)| {
            (0..row.len()).find(|x| row[*x..].iter().take(what.chars().count()).map(String::as_str).collect::<String>().starts_with(what)).map(|x| (x, y))
        })
    }
}

struct Scene {
    d: Daemon,
    pty: File,
    window: Arc<crate::daemon::Proc>,
    /// "" or "@r": whose daemon the commands speak to.
    of: &'static str,
    eyes: Eyes,
    /// What came and was not looked at yet, with when.
    came: Vec<(Instant, Vec<u8>)>,
    side: &'static str,
    commands: Vec<Child>,
}

impl Drop for Scene {
    fn drop(&mut self) {
        self.window.end();
        self.d.close();
        let _ = std::fs::remove_dir_all(&self.d.dir);
    }
}

fn since(t: Instant, from: Instant) -> f64 {
    t.saturating_duration_since(from).as_secs_f64() * 1000.0
}

impl Scene {
    /// 30 panes: a shell alone, tabs of agents beside each other, one with a pane too narrow to split, a
    /// long text, a link, and the rest hidden. Some agents wait for an answer.
    fn new(cmd: &str, of: &'static str) -> Result<Scene, String> {
        let (dir, fake) = (make_temp("answers-"), fake_path());
        let d = Daemon::new(&format!("env -u PH_NOW_FILE PH_SCROLLBACK_BYTES=50331648 {cmd}"), new_sock(), &dir, &fake, Duration::from_secs(5));
        let put = |name: &str, text: &str| write_file(&format!("{dir}/{name}"), text.as_bytes(), 0o755).map_err(|e| e.to_string());
        put("doc.md", &format!("# Plan\n\nFirst we build it.\n\n{}", "One more paragraph of it.\n\n".repeat(80)))?;
        put("long.sh", "#!/bin/sh\ni=0; while [ $i -lt 400 ]; do echo \"line $i of a long text\"; i=$((i+1)); done; exec cat\n")?;
        put("link.sh", &format!("#!/bin/sh\nprintf '\\033]8;;file://{dir}/doc.md\\033\\\\doc.md\\033]8;;\\033\\\\\\n'; exec cat\n"))?;
        for (name, key, view) in [("fast", "t", "#!/bin/sh\necho fast view; exec cat\n"), ("slow", "y", "#!/bin/sh\nsleep 2; echo slow view; exec cat\n"), ("lost", "u", "")] {
            mkdir_all(&format!("{dir}/plugins/{name}"), 0o700);
            let runs = if view.is_empty() { "no-such-program" } else { "./view" };
            put(&format!("plugins/{name}/plugin.conf"), &format!("about = {name}\nkey = {key}\nview = {runs}\n"))?;
            put(&format!("plugins/{name}/view"), view)?;
        }
        d.start(false)?;
        let (pty, window) = spawn_in_pty(d.ph_command(of, &[]), COLS, ROWS)?;
        let mut s = Scene { d, pty, window, of, eyes: Eyes::new()?, came: Vec::new(), side: "off", commands: Vec::new() };
        s.rest(400)?;
        if of.is_empty() {
            let first = s.ph("ls --json")?.split("\"pane\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("p1").to_string();
            s.ph("new -n home")?;
            s.ph(&format!("close {first}"))?;
        }
        for (tab, more) in [("a1", vec!["a2", "a3"]), ("b1", vec!["b2"]), ("c1", vec![]), ("d1", vec!["d2", "d3"]), ("e1", vec![])] {
            s.ph(&format!("new --no-focus -n {tab} claude --session-id id-{tab}"))?;
            for (i, n) in more.iter().enumerate() {
                let beside = if i == 0 { "--right" } else { "--below" };
                let at = if i == 0 { tab } else { more[0] };
                s.ph(&format!("new --no-focus {beside} {at} -n {n} claude --session-id id-{n}"))?;
            }
        }
        s.ph(&format!("new --no-focus -n long {dir}/long.sh"))?;
        s.ph(&format!("new --no-focus -n link {dir}/link.sh"))?;
        s.ph("new --no-focus -n n0 /bin/cat")?;
        for n in ["n1", "n2", "n3", "n4", "n5"] {
            // As many as there is room for.
            let _ = s.ph(&format!("new --no-focus --right n0 -n {n} /bin/cat"));
        }
        for i in 1..=12 {
            s.ph(&format!("new --hidden -n h{i} claude --session-id id-h{i}"))?;
        }
        s.ph("auto add aa --when hourly --cmd true")?;
        s.ph("auto add bb --when hourly --cmd true")?;
        s.ph("auto run aa")?;
        for n in ["b2", "d2", "h3"] {
            s.ph(&format!("send {n} ask --enter"))?;
        }
        for n in ["c1", "h5"] {
            s.ph(&format!("send {n} finish --enter"))?;
        }
        if of.is_empty() {
            s.ph("focus home")?;
        }
        s.rest(1500)?;
        Ok(s)
    }

    /// A ph command, waited for.
    fn ph(&mut self, args: &str) -> Result<String, String> {
        let mut c = self.start(args)?;
        while c.try_wait().map_err(|e| e.to_string())?.is_none() {
            self.read(2);
        }
        let o = c.wait_with_output().map_err(|e| e.to_string())?;
        let text = |b: &[u8]| String::from_utf8_lossy(b).trim_end().to_string();
        if o.status.success() { Ok(text(&o.stdout)) } else { Err(format!("ph {args}: {}", text(&o.stderr))) }
    }

    fn start(&self, args: &str) -> Result<Child, String> {
        let args: Vec<String> = args.split(' ').map(String::from).collect();
        let mut c = self.d.ph_command(self.of, &args);
        c.env_remove("PH_PANE").current_dir(&self.d.dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        c.spawn().map_err(|e| e.to_string())
    }

    /// Read once, waiting up to ms. Whether anything came.
    fn read(&mut self, ms: i32) -> bool {
        let mut buf = [0u8; 64 << 10];
        ready(&self.pty, libc::POLLIN, ms);
        let Ok(n) = self.pty.read(&mut buf) else { return false };
        let at = Instant::now();
        // One that shows pictures, or no page has its editor, and without the shader: all is in the cells then.
        answer_as(&self.pty, &buf[..n], "+ghostty");
        if n > 0 {
            self.came.push((at, buf[..n].to_vec()));
        }
        n > 0
    }

    /// Until nothing has come for ms, or for 10 s.
    fn quiet(&mut self, ms: u64) {
        let (begin, mut last) = (Instant::now(), Instant::now());
        while last.elapsed() < Duration::from_millis(ms) && begin.elapsed() < Duration::from_secs(10) {
            if self.read(5) {
                last = Instant::now();
            }
        }
    }

    /// Look at what came, frame by frame: when each was whole, and what the screen was then.
    fn look(&mut self) -> Result<Vec<(Instant, Shot)>, String> {
        const END: &[u8] = b"\x1b[?2026l";
        let (mut part, mut out) = (Vec::new(), Vec::new());
        for (at, b) in std::mem::take(&mut self.came) {
            part.extend(b);
            if let Some(i) = part.windows(END.len()).rposition(|w| w == END) {
                self.eyes.see(&part[..i + END.len()])?;
                part.drain(..i + END.len());
                out.push((at, self.eyes.shot.clone()));
            }
        }
        if !part.is_empty() {
            self.eyes.see(&part)?;
        }
        Ok(out)
    }

    fn rest(&mut self, ms: u64) -> Result<(), String> {
        self.quiet(ms);
        self.look().map(drop)
    }

    fn mouse(&self, b: u32, at: (usize, usize), press: bool) -> Vec<u8> {
        format!("\x1b[<{b};{};{}{}", at.0 + 1, at.1 + 1, if press { 'M' } else { 'm' }).into()
    }

    /// What the terminal sends for a word, or nothing for one that only waits.
    fn bytes(&mut self, w: &str) -> Result<Vec<u8>, String> {
        let text = |s: &str| s.replace('_', " ");
        let place = |s: &Scene, t: &str| s.eyes.find(&text(t)).ok_or(format!("{t:?} is not on the screen"));
        let end = |s: &mut Scene, t: String| -> Result<(), String> {
            let start = Instant::now();
            while !s.eyes.shot.has(&t) {
                if start.elapsed() > Duration::from_secs(5) {
                    return Err(format!("waited 5 s for {t:?}"));
                }
                s.rest(20)?;
            }
            Ok(())
        };
        let (kind, rest) = w.split_at(w.chars().next().map_or(0, char::len_utf8));
        if rest.is_empty() {
            return Ok(outer_key(w));
        }
        match kind {
            "'" => return Ok(text(rest).into()),
            "@" => {
                let twice = rest.strip_prefix('@');
                let at = place(self, twice.unwrap_or(rest))?;
                let one = [self.mouse(0, at, true), self.mouse(0, at, false)].concat();
                return Ok(if twice.is_some() { one.repeat(2) } else { one });
            }
            // The wheel over a text, and a drag of the edge at its left by 5.
            "%" => {
                let (b, t) = rest.split_once(':').unwrap_or(("65", rest));
                let at = place(self, t)?;
                return Ok(self.mouse(b.parse().unwrap_or(65), at, true));
            }
            "^" => {
                let at = place(self, rest)?;
                let edge = (0..=at.0).rev().find(|x| self.eyes.cells[at.1 + 3][*x] == "│").ok_or("no edge there")?;
                let at = (edge, at.1 + 3);
                return Ok([self.mouse(0, at, true), self.mouse(32, (at.0 - 5, at.1), true), self.mouse(0, (at.0 - 5, at.1), false)].concat());
            }
            // Back from the next value of a setting: some ask for words, and a plugin opens a page.
            "<" => {
                // One that cannot be turned only says so, and the same sentence again would be no change.
                if self.eyes.shot.has("it comes with ph") {
                    self.quiet_for(2100);
                    return Ok(Vec::new());
                }
                let shot = &self.eyes.shot;
                let button = shot.rows.iter().any(|r| r.contains("▌") && r.contains("[ Turn "));
                let undo = if button { "Enter" } else if !shot.has("what it does") { "Escape Escape C-a S" } else if shot.has("esc leaves it") || shot.has("press the new prefix") { "Escape" } else { "Left" };
                self.steps(undo)?;
            }
            "~" => end(self, text(rest))?,
            "!" => end(self, format!("!{}", text(rest)))?,
            "+" => self.quiet_for(rest.parse().unwrap_or(0)),
            "$" => drop(self.ph(&text(rest).replace("SIDE", self.side))?),
            _ => return Ok(outer_key(w)),
        }
        Ok(Vec::new())
    }

    fn quiet_for(&mut self, ms: u64) {
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(ms) {
            self.read(5);
        }
    }

    fn steps(&mut self, words: &str) -> Result<(), String> {
        for w in words.split(' ').filter(|w| !w.is_empty()) {
            let b = self.bytes(w)?;
            write_all(&self.pty, &b)?;
            self.rest(30)?;
        }
        Ok(())
    }

    /// Play it once: the ms to its first change if there was one, and to the last change of a word; whether what
    /// was wanted came; and what is new on the screen.
    fn play(&mut self, act: &Act) -> Result<Played, String> {
        let words: Vec<&str> = act.before.split(' ').filter(|w| !w.is_empty()).collect();
        let (before, prefix) = if words.last() == Some(&"C-a") { (words[..words.len() - 1].join(" "), true) } else { (words.join(" "), false) };
        self.steps(&before)?;
        // What fades for 0.2 s after a step is no answer to the key.
        self.rest(260)?;
        let mut was = vec![self.eyes.shot.clone()];
        if prefix {
            self.steps("C-a")?;
            was.push(self.eyes.shot.clone());
        }
        let start = if let Some(args) = act.keys.strip_prefix('$') {
            let t = Instant::now();
            let c = self.start(&args.replace('_', " "))?;
            self.commands.push(c);
            t
        } else {
            let b = self.bytes(act.keys)?;
            let t = Instant::now();
            write_all(&self.pty, &b)?;
            t
        };
        let (mut first, mut done, mut text) = (None, 0.0, was[was.len() - 1].rows.clone());
        loop {
            self.quiet(REST);
            for (at, shot) in self.look()? {
                if first.is_none() && !was.contains(&shot) {
                    first = Some(since(at, start));
                }
                if shot.rows != text {
                    (done, text) = (since(at, start), shot.rows.clone());
                }
            }
            let there = act.want.is_empty() || self.eyes.shot.has(act.want);
            let most = if there { SILENT } else { 5000 };
            if (first.is_some() && there) || start.elapsed() > Duration::from_millis(most) {
                let news = self.eyes.shot.news(&was[0]);
                for mut c in self.commands.drain(..) {
                    let _ = c.wait();
                }
                self.steps(act.undo)?;
                return Ok(Played { first, done: first.map_or(0.0, |f| done.max(f)), there, news });
            }
        }
    }
}

struct Played {
    first: Option<f64>,
    done: f64,
    there: bool,
    news: Vec<String>,
}

fn middle(v: &mut [f64]) -> (f64, f64) {
    v.sort_by(f64::total_cmp);
    if v.is_empty() { (0.0, 0.0) } else { (v[v.len() / 2], v[v.len() - 1]) }
}

/// The row that is marked in the settings: its name, and the key that does something there. One with a value goes to
/// the next with Right, and the others, as a plugin with its button, have only Enter.
fn marked(s: &Scene) -> Option<(String, &'static str)> {
    let row = s.eyes.shot.rows.iter().find_map(|r| r.split_once('▌')).map(|r| r.1.trim_start())?;
    let name = row.split("  ").next().unwrap_or("").to_string();
    Some((name, if row.contains('‹') { "Right" } else { "Enter" }))
}

/// Every row of the settings, from the first to the last.
fn settings(s: &mut Scene, n: usize, all: &mut Vec<Value>) -> Result<(), String> {
    s.steps(&format!("C-a S {}", "k ".repeat(60)))?;
    let mut seen = Vec::new();
    while let Some((name, key)) = marked(s).filter(|m| !seen.contains(&m.0)) {
        let act = Act { group: "settings", what: "", before: "", keys: key, want: "", undo: "<<" };
        all.push(measured(s, &act, &format!("{name}, {key}"), n));
        seen.push(name);
        s.steps("j")?;
    }
    s.steps("Escape Escape")?;
    // The walk goes by what the list looks like: if that changes it must not find nothing and be green.
    if seen.len() < 15 { Err(format!("only {} rows of the settings were found: {}", seen.len(), seen.join(", "))) } else { Ok(()) }
}

fn measured(s: &mut Scene, act: &Act, what: &str, n: usize) -> Value {
    let (mut first, mut done, mut silent, mut missing, mut news, mut bad) = (Vec::new(), Vec::new(), 0, 0, Vec::new(), String::new());
    for _ in 0..n {
        match s.play(act) {
            Ok(p) => {
                match p.first {
                    Some(f) => {
                        first.push(f);
                        done.push(p.done);
                    }
                    None => silent += 1,
                }
                missing += usize::from(!p.there);
                news = p.news;
            }
            Err(e) => {
                bad = e;
                let _ = s.steps("Escape Escape Escape");
                let _ = s.ph("focus home");
                break;
            }
        }
    }
    let (f, d) = (middle(&mut first), middle(&mut done));
    let ok = bad.is_empty() && silent == 0 && missing == 0 && f.0 <= LIMIT;
    println!("{} {:<8} {what:<40} first {:>7.1} / {:>7.1}   done {:>7.1} / {:>7.1}{}{}{}   load {:.1}", if ok { "ok " } else { "RED" }, act.group, f.0, f.1, d.0, d.1,
        if silent > 0 { format!("   SILENT {silent} of {n}") } else { String::new() },
        if missing > 0 { format!("   {:?} did not come {missing} of {n}", act.want) } else { String::new() },
        if bad.is_empty() { String::new() } else { format!("   NOT MEASURED: {bad}") }, bench::load() );
    json!({"sidebar": s.side, "group": act.group, "what": what, "n": first.len(), "first": [f.0, f.1], "done": [d.0, d.1], "silent": silent, "missing": missing, "error": bad, "load": bench::load(), "news": news.iter().take(4).collect::<Vec<_>>(), "ok": ok})
}

pub fn run_answers(cmd: &str, only: &str, n: usize) -> Result<(Value, usize, usize), String> {
    let mut all = Vec::new();
    let mut s = Scene::new(cmd, "")?;
    for side in ["off", "on"] {
        s.side = side;
        s.ph(&format!("set sidebar={side}"))?;
        s.ph("focus home")?;
        s.rest(300)?;
        println!("-- sidebar {side}");
        all.push(json!({"screen": s.eyes.shot.rows, "ok": true}));
        for act in ACTS.iter().filter(|a| (chosen(only, a.group) || chosen(only, a.what)) && (a.group != "side" || side == "on")) {
            // One with a long wait to come back to where it began is played less often.
            let n = if act.undo.contains("+2100") || act.undo.starts_with('!') { n.div_ceil(4) } else { n };
            all.push(measured(&mut s, act, act.what, n));
            let _ = s.steps("$focus_home");
        }
        if chosen(only, "settings") {
            settings(&mut s, n.div_ceil(4), &mut all)?;
        }
    }
    let rows = all.iter().filter(|r| !r["what"].is_null()).count();
    let failed = all.iter().filter(|r| r["ok"] != true).count();
    Ok((json!(all), rows - failed, failed))
}

// ---- with the way broken ----

const CASES: &[&str] = &["held", "yes", "unwritable", "gone", "works", "programs", "restart"];

impl Scene {
    /// What changes on the screen in the next ms, with when. For a person to read, and so is all that follows.
    fn watch(&mut self, from: Instant, ms: u64) -> Result<Vec<Value>, String> {
        let mut was = self.eyes.shot.clone();
        self.quiet_for(ms);
        let mut out = Vec::new();
        for (at, shot) in self.look()? {
            if shot.rows != was.rows {
                let news = shot.news(&was);
                // The first rows, and the last, where ph says what went wrong.
                let last = news.len().saturating_sub(1).max(3);
                out.push(json!([since(at, from).round(), news.iter().take(3).chain(news.get(last)).map(|r| r.chars().take(180).collect::<String>()).collect::<Vec<_>>()]));
                was = shot;
            }
        }
        Ok(out)
    }

    fn signal(&self, sig: i32) {
        let _ = self.d.proc().signal(sig);
    }

    /// The keys, with the daemon stopped for 5 s, and what is seen then and in the 3 s after it.
    fn held(&mut self, what: &str, before: &str, keys: &[&str]) -> Result<Value, String> {
        self.steps(before)?;
        self.rest(200)?;
        self.signal(libc::SIGSTOP);
        let t = Instant::now();
        for k in keys {
            let b = self.bytes(k)?;
            write_all(&self.pty, &b)?;
            self.quiet_for(50);
        }
        let during = self.watch(t, 5000);
        self.signal(libc::SIGCONT);
        Ok(json!({"case": "held", "what": what, "during": during?, "after": self.watch(t, 3000)?}))
    }

    fn told(&mut self, case: &str, what: &str, before: &str, keys: &[&str], ms: u64) -> Result<Value, String> {
        self.steps(before)?;
        self.rest(200)?;
        let t = Instant::now();
        for k in keys {
            let b = self.bytes(k)?;
            write_all(&self.pty, &b)?;
            self.quiet_for(80);
        }
        Ok(json!({"case": case, "what": what, "seen": self.watch(t, ms)?}))
    }

    fn ph_of(&mut self, args: &[&str]) -> Result<(), String> {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let o = self.d.ph_command(self.of, &args).env_remove("PH_PANE").current_dir(&self.d.dir).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).into()) }
    }

    /// The agent shows its dialog.
    fn asks(&mut self, who: &str) -> Result<(), String> {
        self.ph_of(&["send", who, "dialog perm", "--enter"])?;
        self.rest(600)
    }

    /// A command, with what it says and how long it took.
    fn says(&mut self, case: &str, env: &[(&str, &str)], args: &str) -> Result<Value, String> {
        let args: Vec<String> = args.split(' ').map(String::from).collect();
        let mut c = self.d.ph_command(self.of, &args);
        c.env_remove("PH_PANE").envs(env.iter().copied()).current_dir(&self.d.dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let t = Instant::now();
        let mut c = c.spawn().map_err(|e| e.to_string())?;
        while c.try_wait().map_err(|e| e.to_string())?.is_none() {
            self.read(5);
        }
        let took = since(Instant::now(), t);
        let o = c.wait_with_output().map_err(|e| e.to_string())?;
        let text = [o.stdout, o.stderr].concat();
        let seen = self.watch(t, 1500)?;
        Ok(json!({"case": case, "what": format!("ph {}", args.join(" ")), "ms": took.round(), "code": o.status.code(), "says": String::from_utf8_lossy(&text).chars().take(400).collect::<String>(), "seen": seen}))
    }
}

fn mode(path: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}

fn broken(cmd: &str, case: &str, out: &mut Vec<Value>) -> Result<(), String> {
    let mut s = Scene::new(cmd, if case == "restart" { "@r" } else { "" })?;
    let dir = s.d.dir.clone();
    match case {
        "held" => {
            out.push(s.held("a comment is kept, and the page closed", "$focus_a1 $view_doc.md ~Enter_comments Enter +50 'good", &["Enter", "q"])?);
            out.push(s.held("words typed to a shell", "$focus_home", &["'held_words"])?);
            out.push(s.held("C-a w", "C-u", &["C-a", "w"])?);
            out.push(s.held("a setting, Right", "Escape C-a S", &["Right"])?);
            out.push(s.held("a click on a tab", "Left Escape $focus_home", &["@_3_"])?);
            s.signal(libc::SIGSTOP);
            out.push(s.says("held", &[], "ls")?);
            s.signal(libc::SIGCONT);
        }
        // A dialog of Claude Code's: its own key in its pane, and a yes on a card of the Phactory Floor, by the stand-in for that.
        "yes" => {
            let line = "─".repeat(60);
            let perm = format!("{line}\n Bash command\n\n   gh workflow run nightly\n   Start it\n\n Do you want to proceed?\n ❯ 1. Yes\n   2. Yes, and don't ask again for: gh workflow *\n   3. No\n\n Esc to cancel\n");
            write_file(&format!("{dir}/perm"), perm.as_bytes(), 0o644).map_err(|e| e.to_string())?;
            write_file(&format!("{dir}/floor.sh"), b"exec $PH_FAKE floor\n", 0o755).map_err(|e| e.to_string())?;
            s.asks("b1")?;
            out.push(s.told(case, "Enter in the pane of the dialog", "$focus_b1", &["Enter"], 1500)?);
            s.asks("a1")?;
            out.push(s.held("Enter in the pane of the dialog", "$focus_a1", &["Enter"])?);
            s.ph_of(&["set", &format!("panel=exec sh {dir}/floor.sh")])?;
            s.steps("$focus_home C-a g +2500 C-l +300")?;
            out.push(json!({"case": case, "what": "the Floor stands", "screen": s.eyes.shot.rows.iter().filter(|r| r.contains("FLOOR")).collect::<Vec<_>>()}));
            for how in ["as it should be", "held", "the ledger cannot be written", "the session is gone"] {
                s.asks("d1")?;
                s.quiet_for(1800);
                let ledger = format!("{dir}/mandate-ledger.md");
                let r = match how {
                    "held" => s.held("yes on a card", "", &["'yes", "Enter"]),
                    "the ledger cannot be written" => {
                        mode(&ledger, 0o400);
                        let r = s.told(case, how, "", &["'yes", "Enter"], 2500);
                        mode(&ledger, 0o600);
                        out.push(r?);
                        s.told(case, "yes again, once it can be written", "", &["'yes", "Enter"], 2500)
                    }
                    "the session is gone" => {
                        s.ph("close d1")?;
                        s.told(case, how, "", &["'yes", "Enter"], 2500)
                    }
                    _ => s.told(case, how, "", &["'yes", "Enter"], 2500),
                };
                out.push(r?);
            }
        }
        "unwritable" => {
            s.steps("$focus_b1 $view_doc.md ~Enter_comments Enter +50 'good")?;
            let all = ["", "/auto", "/notes", "/phantom"].map(|d| format!("{dir}{d}"));
            all.iter().rev().for_each(|d| mode(d, 0o500));
            out.push(s.told(case, "a comment is kept, and the page closed", "", &["Enter", "q"], 4000)?);
            out.push(s.says(case, &[], "waiting")?);
            out.push(s.told(case, "a setting, Right", "$focus_home C-a S", &["Right"], 2500)?);
            out.push(s.told(case, "C-a c, the layout is not saved", "Left Escape", &["C-a", "c"], 2500)?);
            out.push(s.told(case, "p, pause an automation", "C-a x C-a a", &["p"], 2500)?);
            out.push(s.told(case, "x, a row is marked as seen", "Escape $set_sidebar=on C-a m", &["x"], 2500)?);
            out.push(s.says(case, &[], "view doc.md")?);
            out.push(json!({"case": case, "what": "what the notes folder has", "files": std::process::Command::new("/usr/bin/find").arg(format!("{dir}/notes")).output().map(|o| String::from_utf8_lossy(&o.stdout).replace(&dir, "")).unwrap_or_default()}));
            all.iter().for_each(|d| mode(d, 0o700));
        }
        "gone" | "works" => {
            s.ph("new --no-focus -n sh /bin/sh")?;
            let who = if case == "gone" { "b1" } else { "a1" };
            if case == "works" {
                s.ph(&format!("send {who} work --enter"))?;
            }
            let line = format!("$PH_FAKE as {who} $PH_BIN view {dir}/doc.md");
            let mut c = s.d.ph_command("", &["send".into(), "sh".into(), line, "--enter".into()]);
            let _ = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
            s.steps(&format!("+500 $focus_{who} ~Enter_comments Enter +50 'good Enter +200"))?;
            if case == "gone" {
                s.ph("close b1")?;
            }
            out.push(s.told(case, "q on a page with a comment", "", &["q"], 9500)?);
            out.push(s.says(case, &[], "waiting")?);
            if case == "gone" {
                s.steps("$focus_home")?;
                out.push(s.says(case, &[], "tell b1 are-you-there")?);
            } else {
                out.push(s.says(case, &[], &format!("read {who}"))?);
            }
        }
        "programs" => {
            // A plugin of one's own that opens Markdown goes before the editor.
            let own = format!("{dir}/plugins/mine");
            mkdir_all(&own, 0o700);
            for (name, runs) in [("ends", "exit 3"), ("hangs", "exec sleep 60"), ("missing", "")] {
                let view = if runs.is_empty() { "no-such-program" } else { "./view" };
                let put = |f: &str, text: String| write_file(&format!("{own}/{f}"), text.as_bytes(), 0o755).map_err(|e| e.to_string());
                put("plugin.conf", format!("about = mine\nview = {view}\nopens = md\n"))?;
                put("view", format!("#!/bin/sh\n{runs}\n"))?;
                s.steps("$focus_a1")?;
                let r = s.says(case, &[], "view doc.md")?;
                let pane = r["says"].as_str().and_then(|t| t.lines().next()).unwrap_or("none").to_string();
                out.push(json!({"with": name, "view": r}));
                out.push(s.told(case, "then q", "", &["q"], 1000)?);
                out.push(s.told(case, "then Escape", "", &["Escape"], 1000)?);
                let _ = s.ph(&format!("close {pane}"));
                s.steps("$focus_home")?;
            }
            out.push(s.told(case, "a plugin whose program is not there", "", &["C-a", "u"], 2500)?);
            out.push(s.told(case, "a plugin that draws nothing for 2 s", "", &["C-a", "y"], 3000)?);
            s.steps("Escape")?;
            out.push(s.says(case, &[], "new no-such-program")?);
        }
        _ => {
            for _ in 0..5 {
                let before = s.ph("ls --json")?.matches("\"pane\":").count();
                s.rest(500)?;
                let (t, c) = (Instant::now(), s.start("restart")?);
                s.commands.push(c);
                s.quiet_for(5000);
                let first = |s: &Scene, what: &str| s.came.iter().find(|c| find(&c.1, what).is_some()).map(|c| since(c.0, t).round());
                let marks = json!({"first byte": s.came.first().map(|c| since(c.0, t).round()), "the old screen goes": first(&s, "\x1b[?1049l"), "restarting": first(&s, "ph: restarting"), "the new one asks": first(&s, "\x1b[?1049h"), "last byte": s.came.last().map(|c| since(c.0, t).round())});
                let whole = s.look()?.into_iter().find(|(at, shot)| since(*at, t) > 20.0 && shot.has("φ") && shot.has("$")).map(|(at, _)| since(at, t).round());
                for mut c in s.commands.drain(..) {
                    let _ = c.wait();
                }
                let after = s.ph("ls --json")?.matches("\"pane\":").count();
                out.push(json!({"case": case, "panes": [before, after], "ms": marks, "whole again": whole}));
            }
            let _ = s.ph("kill-server --force");
        }
    }
    Ok(())
}

pub fn run_broken(cmd: &str, only: &str) -> Result<(Value, usize, usize), String> {
    let mut all = Vec::new();
    // For whoever writes a row above: the screen after these words.
    if let Some(words) = only.strip_prefix("show:") {
        let mut s = Scene::new(cmd, "")?;
        for part in words.split("/show ") {
            let how = s.steps(part);
            s.rest(300)?;
            println!("==== {part} {how:?}\n{}", s.eyes.shot.rows.iter().map(|r| r.trim_end()).filter(|r| !r.trim_matches(['│', ' ']).is_empty() && !r.contains('\u{10eeee}')).collect::<Vec<_>>().join("\n"));
        }
        return Ok((json!(null), 1, 0));
    }
    for case in CASES.iter().filter(|c| chosen(only, c)) {
        let from = all.len();
        if let Err(e) = broken(cmd, case, &mut all) {
            all.push(json!({"case": case, "error": e}));
        }
        // As each ends, so that a run which is cut has left what it found.
        for r in &all[from..] {
            println!("{}", serde_json::to_string(r).unwrap_or_default());
        }
    }
    let failed = all.iter().filter(|r| !r["error"].is_null()).count();
    Ok((json!(all), all.len() - failed, failed))
}

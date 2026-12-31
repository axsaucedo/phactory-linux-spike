// Plugins: a folder in <PH_DIR>/plugins with a plugin.conf, lines of key = value, that says what
// `ph NAME` runs, what a key opens and which files it is for. The files are read each time and nothing
// is kept, so a change counts at once. To list plugins runs nothing of them. Not here: opening a
// view (core/popup.rs) and a file (view.rs).
use crate::{added, agents, client, layout, rows};
use serde_json::{Value, json};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What a plugin.conf can say. Another line may be a later ph's: it is ignored, and `ph plugins` says so.
const LINES: [&str; 9] = ["about", "run", "view", "key", "place", "size", "opens", "feed", "test"];

/// How long the test of a plugin may take.
const TEST: Duration = Duration::from_secs(120);
/// Beside a test: runs its ph, and ends that and deletes the folder once its own input ends, which is with the `ph` that
/// tests, however hard that ends.
const BESIDE: &str = "d=$1; shift; \"$@\" < /dev/null > \"$d/daemon.log\" 2>&1 & read -r _; kill $!; wait $!; rm -rf -- \"$d\"";

pub struct Plugin {
    pub name: String,
    pub dir: PathBuf,
    /// Why nothing of it runs, for one that was added and is not what he said yes to (added.rs).
    off: String,
    /// That he switched it off himself, and its files are what he said yes to.
    pub asleep: bool,
    lines: Vec<(String, String)>,
}

/// Why nothing runs of one that he switched off himself.
/// It names no key: the daemon reads this too, and would have to ask itself which one the prefix is.
const ASLEEP: &str = "off, as you turned it off in the settings, where you can turn it on again";

fn asleep(ph_dir: &str, name: &str) -> String {
    format!("{ph_dir}/plugins/.off/{name}")
}

/// Switch one off that stays installed, or on again. Only the settings do that, by a key of his (views.rs): there is no command.
pub fn sleep(ph_dir: &str, name: &str, off: bool) -> Result<(), String> {
    let file = asleep(ph_dir, name);
    let done = if off { std::fs::create_dir_all(format!("{ph_dir}/plugins/.off")).and_then(|()| std::fs::write(&file, "")) } else { std::fs::remove_file(&file) };
    done.or_else(|e| if !off && e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(format!("cannot change {file}: {e}")) })
}

fn names(ph_dir: &str) -> Vec<String> {
    let dirs = std::fs::read_dir(format!("{ph_dir}/plugins")).into_iter().flatten().flatten().filter(|e| e.path().is_dir());
    let mut names: Vec<String> = dirs.map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).collect();
    names.sort();
    names
}

/// The plugins that can be used, by name: of two that want the same, the first has it.
pub fn all(ph_dir: &str) -> Vec<Plugin> {
    names(ph_dir).iter().filter_map(|n| read(ph_dir, n).ok()).collect()
}

/// The plugin of this name, or why there is none.
pub fn read(ph_dir: &str, name: &str) -> Result<Plugin, String> {
    if name.is_empty() || name.starts_with('-') || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)) {
        return Err("its name is not made of letters, digits, - and _; rename the folder".into());
    }
    let dir = std::path::absolute(format!("{ph_dir}/plugins/{name}")).map_err(|e| e.to_string())?;
    let p = load(dir, name)?;
    let off = added::off(ph_dir, name, &p.dir);
    let asleep = off.is_empty() && Path::new(&asleep(ph_dir, name)).exists();
    Ok(Plugin { off: if asleep { ASLEEP.into() } else { off }, asleep, ..p })
}

/// A plugin as the settings show it.
pub struct Row {
    pub name: String,
    pub what: String,
    pub is: Is,
    /// It was added, so ph can take it away again. One that he wrote is his only copy.
    pub added: bool,
    /// The list in ph has another version of it.
    pub newer: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Is {
    On,
    Off,
    /// Its files are not what he said yes to.
    Changed,
    /// Its plugin.conf cannot be read.
    Broken,
    /// On the list in ph, and not here.
    New,
    Ships,
}

impl Is {
    pub fn word(self) -> &'static str {
        match self {
            Is::On => "on",
            Is::Off => "off",
            Is::Changed => "changed",
            Is::Broken => "broken",
            Is::New => "not installed",
            Is::Ships => "comes with ph",
        }
    }

    /// The button on its row, which Enter presses.
    pub fn button(self) -> &'static str {
        match self {
            Is::On => "Turn off",
            Is::Off => "Turn on",
            Is::Changed => "Update",
            Is::New => "Install",
            Is::Broken | Is::Ships => "",
        }
    }
}

/// What is installed, what comes with ph and has its program, and what is on its list, from the files alone: nothing of them runs, and no network.
pub fn known(ph_dir: &str) -> Vec<Row> {
    let mine = names(ph_dir);
    let row = |n: &String| match read(ph_dir, n) {
        Ok(p) if p.off.is_empty() => (p.get("about").to_string(), Is::On),
        Ok(p) if p.asleep => (p.get("about").to_string(), Is::Off),
        Ok(p) => (p.off, Is::Changed),
        Err(e) => (e, Is::Broken),
    };
    let all = all(ph_dir);
    let ships = |p: Plugin| {
        let first = all.iter().find(|m| !m.asleep && m.opens().any(|k| p.opens().any(|o| o == k)));
        let what = first.map_or(p.get("about").to_string(), |m| format!("your plugin {} goes before it", m.name));
        Row { name: p.name, what, is: Is::Ships, added: false, newer: false }
    };
    let new = added::listed_ones(ph_dir).into_iter().filter(|n| !mine.contains(&n.0)).map(|(name, what)| Row { name, what, is: Is::New, added: false, newer: false });
    mine.iter().map(|n| { let (what, is) = row(n); Row { name: n.clone(), what, is, added: added::record(ph_dir, n).is_some(), newer: added::is_newer(ph_dir, n) } }).chain(shipped_ones().filter(|p| p.argv("view").is_ok()).map(ships)).chain(new).collect()
}

/// What the plugin.conf in this folder says.
fn load(dir: PathBuf, name: &str) -> Result<Plugin, String> {
    let conf = dir.join("plugin.conf");
    match conf.metadata() {
        Ok(m) if m.is_file() => {}
        Ok(_) => return Err(format!("{} is not a file", conf.display())), // a pipe would hold us
        Err(_) if conf.is_symlink() => return Err(format!("{} is a link that leads to no file", conf.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(format!("there is no file {}", conf.display())),
        Err(e) => return Err(format!("cannot read {}: {e}", conf.display())),
    }
    let text = std::fs::read_to_string(&conf).map_err(|e| format!("cannot read {}: {e}", conf.display()))?;
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    Ok(Plugin { name: name.into(), off: String::new(), asleep: false, dir, lines: lines.map(|l| l.split_once('=').unwrap_or((l, ""))).map(|(k, v)| (k.trim().into(), v.trim().replace(char::is_control, " "))).collect() })
}

/// Whether ph has a command of this name, which no plugin can take.
pub fn owned(name: &str) -> bool {
    // In any case, since the disk of a Mac finds the folder `ls` as `LS` too.
    rows::COMMANDS.iter().map(|c| c.name()).chain(rows::HIDDEN.iter().copied()).any(|c| c.eq_ignore_ascii_case(name))
}

impl Plugin {
    pub fn get(&self, key: &str) -> &str {
        self.lines.iter().find(|l| l.0 == key).map_or("", |l| &l.1)
    }

    /// The words of a command, where `./` is the plugin's folder and no shell reads them. Its program is
    /// looked for here, or what is said of a missing one would not say where.
    pub fn argv(&self, key: &str) -> Result<Vec<String>, String> {
        self.argv_on(key, &std::env::var("PATH").unwrap_or_default())
    }

    fn argv_on(&self, key: &str, path: &str) -> Result<Vec<String>, String> {
        if !self.off.is_empty() {
            return Err(self.off.clone());
        }
        let mut argv: Vec<String> = self.get(key).split_whitespace().map(|w| w.strip_prefix("./").map_or(w.into(), |f| self.dir.join(f).display().to_string())).collect();
        let Some(program) = argv.first_mut() else { return Err(format!("no line {key} = COMMAND in {}/plugin.conf", self.dir.display())) };
        use std::os::unix::fs::PermissionsExt;
        let runs = |p: &Path| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
        if program.contains('/') {
            return if runs(Path::new(program)) { Ok(argv) } else { Err(format!("not there, or not executable: {program}")) };
        }
        let found = std::env::split_paths(path).map(|d| d.join(&*program)).find(|p| runs(p));
        *program = found.ok_or(format!("no program {program} on the PATH ({path})"))?.display().to_string();
        Ok(argv)
    }

    /// The kinds of file its view is for, by the end of their names.
    fn opens(&self) -> impl Iterator<Item = String> {
        self.get("opens").split_whitespace().map(|k| k.trim_start_matches('.').to_lowercase())
    }

    /// Where its view opens.
    pub fn place(&self) -> Result<&str, String> {
        match self.get("place") {
            "" => Ok("popup"),
            p if ["popup", "right", "below", "tab"].contains(&p) => Ok(p),
            p => Err(format!("place = {p} is not popup, right, below or tab")),
        }
    }

    /// The key it asks for, which is none for one with no view to open.
    pub fn wants(&self) -> &str {
        if self.get("view").is_empty() { "" } else { self.get("key") }
    }

    /// The key after ph's prefix that opens its view, empty without one, or why it does not get it.
    pub fn key(&self, all: &[Plugin]) -> Result<&str, String> {
        let key = self.wants();
        if key.chars().count() > 1 {
            return Err(format!("key = {key} is not one character"));
        }
        if let Some(does) = rows::taken(key) {
            return Err(format!("C-a {key} is ph's own ({does}); choose another key"));
        }
        match all.iter().find(|p| !key.is_empty() && p.wants() == key) {
            Some(p) if p.name != self.name => Err(format!("the plugin {} has C-a {key}; choose another key", p.name)),
            _ => Ok(key),
        }
    }

    /// What keeps a part of it from working, and what to do about it. `path` is the PATH of the ph
    /// that runs, where a key and a feed look.
    pub fn problems(&self, all: &[Plugin], path: Option<&str>) -> Vec<String> {
        if !self.off.is_empty() {
            return vec![self.off.clone()];
        }
        let mut out: Vec<String> = self.lines.iter().filter(|l| !LINES.contains(&l.0.as_str())).map(|l| format!("the line {:?} is ignored: ph knows {}", l.0, LINES.join(", "))).collect();
        for key in LINES {
            let said: Vec<_> = self.lines.iter().filter(|l| l.0 == key).collect();
            out.extend(said.first().filter(|l| l.1.is_empty()).map(|_| format!("the line {key} is empty; say what, or take it out")));
            out.extend(said.get(1).map(|_| format!("there is more than one line {key}, and only the first counts")));
        }
        if owned(&self.name) {
            out.push(format!("ph {} is ph's own command; rename the folder", self.name));
        }
        if ["run", "view", "feed"].iter().all(|k| self.get(k).is_empty()) {
            out.push("it has no line run = COMMAND and no line view = COMMAND, so it does nothing".into());
        }
        for key in ["key", "opens"].into_iter().filter(|k| !self.get(k).is_empty() && self.get("view").is_empty()) {
            out.push(format!("{key} needs a line view = COMMAND, the program to open"));
        }
        out.extend(["run", "view", "feed", "test"].into_iter().filter(|k| !self.get(k).is_empty()).filter_map(|k| path.filter(|_| !["run", "test"].contains(&k)).map_or_else(|| self.argv(k), |p| self.argv_on(k, p)).err().map(|e| format!("{k}: {e}"))));
        out.extend(self.key(all).err().into_iter().chain(self.place().err()));
        out.extend(layout::shares(self.get("size"), (0, 0), 1).err().map(|e| format!("size: {e}")));
        for k in self.opens() {
            out.extend(all.iter().find(|p| p.opens().any(|o| o == k)).filter(|p| p.name != self.name).map(|p| format!("the plugin {} opens {k} files", p.name)));
        }
        out
    }

    /// What its programs know beside the variables of any pane.
    pub fn env(&self) -> [(&'static str, String); 3] {
        // Python would write its __pycache__ into the folder, and then the plugin is not what he said yes to.
        [("PH_PLUGIN", self.name.clone()), ("PH_BIN", std::env::current_exe().unwrap_or_default().display().to_string()), ("PYTHONDONTWRITEBYTECODE", "1".into())]
    }

    /// `ph NAME ARGS`: its program takes the place of this one. Only comes back with why not.
    pub fn run(&self, args: &[String]) -> String {
        let argv = match self.argv("run") {
            Ok(argv) => argv,
            Err(e) => return format!("{}: {e}", self.name),
        };
        let e = Command::new(&argv[0]).args(&argv[1..]).args(args).envs(self.env()).env("PH_DIR", client::dir()).env("PH_SOCK", client::sock()).exec();
        format!("{}: cannot run {}: {e}", self.name, argv[0])
    }

    /// Its test, once the ph on this socket answers. It stands for the person, so it is not told that it is a plugin, and
    /// may press keys and open popups.
    fn tested(&self, sock: &str, clean: impl Fn(&mut Command)) -> Result<(), String> {
        let (argv, start) = (self.argv("test")?, Instant::now());
        while client::raw(sock, r#"{"op":"version"}"#).is_empty() {
            if start.elapsed() > Duration::from_secs(10) {
                return Err(format!("the ph for the test of {} does not answer", self.name));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // A popup needs a tab to stand over.
        let mut tab = Command::new(&self.env()[1].1);
        clean(&mut tab);
        tab.args(["new", "-n", "person", "-c"]).arg(&self.dir).arg("/bin/sh").stdout(Stdio::null()).status().map_err(|e| e.to_string())?;
        let mut cmd = Command::new(&argv[0]);
        clean(&mut cmd);
        let mut c = cmd.args(&argv[1..]).current_dir(&self.dir).env("PH_BIN", &self.env()[1].1).stdin(Stdio::null()).spawn().map_err(|e| format!("cannot run {}: {e}", argv[0]))?;
        let start = Instant::now();
        loop {
            match c.try_wait().map_err(|e| e.to_string())? {
                Some(s) if s.success() => return Ok(()),
                Some(s) => return Err(format!("the test of {} failed: it {}", self.name, s.code().map_or(format!("ended by {s}"), |n| format!("ended with {n}")))),
                None if start.elapsed() > TEST => {
                    let _ = c.kill().and_then(|_| c.wait());
                    return Err(format!("the test of {} failed: it was not over after {} seconds", self.name, TEST.as_secs()));
                }
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    /// Its line in `ph help`.
    pub fn help(&self, all: &[Plugin]) -> String {
        let key = self.key(all).ok().filter(|k| !k.is_empty()).map_or(String::new(), |k| rows::keyed(&format!(" (C-a {k})"), client::leader()));
        format!("  ph {:<26} {}{key}", self.name, self.get("about"))
    }
}

/// The plugin that a file is opened with by `ph view`.
pub fn opener(ph_dir: &str, file: &str) -> Option<Plugin> {
    let kind = Path::new(file).extension()?.to_string_lossy().to_lowercase();
    all(ph_dir).into_iter().find(|p| !p.asleep && p.opens().any(|k| k == kind))
}

/// Where those are that come with ph: beside md-editor, in the staging copy's folder for that one. The tests have theirs in ph's folder too, and
/// `PH_SHIPPED` says so. In the ph of the host user, which heeds no such variable (proc::real), that folder never counts: any session can make it.
fn shipped() -> Option<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let tests = std::env::var_os("PH_SHIPPED").map(PathBuf::from);
    let beside = (client::staging() || tests.is_some()).then(|| PathBuf::from(client::dir()).join("shipped"));
    beside.into_iter().chain(tests).chain([PathBuf::from(home).join(".local/share/ph/shipped")]).find(|d| d.is_dir())
}

fn shipped_ones() -> impl Iterator<Item = Plugin> {
    let dirs = shipped().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path());
    dirs.filter_map(|d| load(d.clone(), &d.file_name()?.to_string_lossy()).ok())
}

/// The one of those that shows a file, where no plugin of the host user's does.
pub fn ours(file: &str) -> Option<Plugin> {
    let kind = Path::new(file).extension()?.to_string_lossy().to_lowercase();
    shipped_ones().find(|p| p.opens().any(|k| k == kind))
}

/// The command of the Phactory Floor that came with ph. Never a folder in `plugins/`: what stands beside the phantom gets the keys that
/// answer a permission, and any session can make one there.
pub fn floor() -> Result<String, String> {
    let dir = shipped().ok_or("no folder of plugins is beside it".to_string());
    let argv = dir.and_then(|d| load(d.join("floor"), "floor")).and_then(|p| p.argv("view"));
    let word = |w: &String| if w.contains(' ') { agents::quoted(w) } else { w.clone() };
    argv.map(|a| a.iter().map(word).collect::<Vec<_>>().join(" ")).map_err(|e| format!("the Phactory Floor did not come with this ph: {e}. make install in ph's repository puts it there, if it can fetch the Floor's; ph set panel=on shows the page of tasks"))
}

/// The keys that plugins have, as `rows::KEYS` has those of ph: the key and what it does.
pub fn keys(ph_dir: &str) -> Vec<(String, String)> {
    let all = all(ph_dir);
    let key = |p: &Plugin| p.key(&all).ok().filter(|k| !k.is_empty()).map(|k| (format!("C-a {k}"), format!("{}: {}", p.name, p.get("about"))));
    all.iter().filter_map(key).collect()
}

/// `ph plugins`: each with what it has, and what is wrong with it.
pub fn list(as_json: bool) -> String {
    let (dir, leader) = (client::dir(), client::leader());
    let all = all(&dir);
    // Without a ph that runs there is no feed either.
    let now: Value = client::ask(json!({"op": "plugins"})).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let of = |name: &String| {
        let p = read(&dir, name).unwrap_or_else(|e| Plugin { name: name.clone(), dir: PathBuf::new(), off: String::new(), asleep: false, lines: vec![(String::new(), e)] });
        let problems = if p.dir.as_os_str().is_empty() { vec![p.get("").to_string()] } else { p.problems(&all, now["path"].as_str()) };
        let command = if p.get("run").is_empty() || owned(name) { String::new() } else { format!("ph {name}") };
        let key = p.key(&all).ok().filter(|k| !k.is_empty()).map_or(String::new(), |k| format!("C-a {k}"));
        let opens: Vec<String> = p.opens().collect();
        let (f, text) = (&now["feeds"][name], |v: &Value| v.as_str().unwrap_or_default().to_string());
        let feed = if f["feed"].is_null() && !p.get("feed").is_empty() { "not started".into() } else { text(&f["feed"]) };
        let from = added::record(&dir, name).map_or(String::new(), |r| r.from());
        if as_json {
            return rows::keyed(&json!({"name": name, "about": p.get("about"), "folder": format!("{dir}/plugins/{name}"), "from": from, "off": p.off, "command": command, "key": key, "opens": opens, "feed": feed, "again": f["again"] == true, "entry": f["entry"], "status": f["status"], "refused": f["refused"], "rows": f["rows"], "problems": problems}).to_string(), leader);
        }
        let has: Vec<String> = [command, key, opens.join(" ")].into_iter().filter(|h| !h.is_empty()).collect();
        let rows: Vec<String> = f["rows"].as_array().into_iter().flatten().map(|r| format!("{} {}", text(&r["pane"]), text(&r["state"]))).collect();
        let shows = [("feed", feed.clone()), ("entry", text(&f["entry"])), ("status", text(&f["status"])), ("rows", rows.join(", "))];
        let shows: Vec<String> = shows.into_iter().filter(|s| !s.1.is_empty()).map(|s| format!("{}: {}", s.0, s.1)).collect();
        let (log, refused) = (format!("; its errors are in {dir}/plugins-data/{name}/feed.log"), text(&f["refused"]));
        let refused = if refused.is_empty() { refused } else { format!("refused last: {refused}{log}") };
        let again = if p.get("feed").is_empty() || feed == "running" { String::new() } else { format!("ph plugins restart {name} starts it{}", if feed.starts_with("ended") { log.clone() } else { String::new() }) + if f["again"] == true { "; ph starts it once more, a minute after it ended" } else { "" } };
        let from = if from.is_empty() { from } else { format!("from {from}") };
        let lines = [format!("{name}: {}", p.get("about")), from, has.join(", "), shows.join("; "), refused, again].into_iter().chain(problems.iter().map(|e| format!("problem: {e}")));
        rows::keyed(&lines.filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n    "), leader)
    };
    let others = now["feeds"].as_object().into_iter().flatten().map(|f| f.0.clone()); // of no plugin
    let each: Vec<String> = names(&dir).into_iter().chain(others).collect::<std::collections::BTreeSet<_>>().iter().map(of).collect();
    match (as_json, each.is_empty()) {
        (true, _) => format!("[{}]", each.join(",")),
        (_, true) => format!("no plugins in {dir}/plugins"),
        _ => each.join("\n"),
    }
}

/// `ph plugins test NAME`: its own test, against a ph with a folder of its own and only this plugin in it.
pub fn test(name: &str) -> Result<String, String> {
    let mine = read(&client::dir(), name)?;
    mine.argv("test")?;
    let wrong = mine.problems(&[], None);
    if !wrong.is_empty() {
        return Err(format!("{name} is not tested yet: {}", wrong.join("; ")));
    }
    let failed = |e: std::io::Error| format!("cannot test {name}: {e}");
    let dir = std::env::temp_dir().join(format!("ph-test-{}", std::process::id())).display().to_string();
    let sock = format!("{dir}/s");
    if sock.len() > 103 {
        return Err(format!("the path of a socket is too long for macOS: {sock}; set TMPDIR to a shorter folder"));
    }
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o700).create(&dir).map_err(failed)?;
    let me = std::env::current_exe().map_err(failed)?;
    // None of the variables of the ph he works in, and nothing of this one reaches his screen or his Mac.
    let clean = |c: &mut Command| {
        std::env::vars_os().filter(|v| v.0.to_string_lossy().starts_with("PH_")).for_each(|v| _ = c.env_remove(v.0));
        c.env("PH_DIR", &dir).env("PH_SOCK", &sock);
    };
    let mut beside = Command::new("/bin/sh");
    beside.args(["-c", BESIDE, "beside", &dir]).arg(&me).args(["daemon", &sock, &format!("{dir}/layout.json"), &format!("{dir}/log.jsonl")]);
    clean(&mut beside);
    beside.env("PH_STORES", &dir).env("PH_NOTIFY_DRY", format!("{dir}/banners")).env("PH_CAFFEINATE", "/usr/bin/true").env("PH_NO_PHANTOM", "1").env("PH_LOAD_FILE", format!("{dir}/load")).env("PH_LOGIN_FILE", format!("{dir}/login"));
    let copied = std::fs::create_dir(format!("{dir}/plugins")).and_then(|_| Command::new("/bin/cp").arg("-R").arg(&mine.dir).arg(format!("{dir}/plugins/{name}")).status());
    // Of a group of its own, or a Ctrl-C would end it before it has cleaned up.
    let mut beside = beside.process_group(0).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(failed)?;
    let ended = copied.map_err(failed).and_then(|c| if c.success() { read(&dir, name) } else { Err(format!("cannot copy {}", mine.dir.display())) }).and_then(|p| p.tested(&sock, clean));
    let log = std::fs::read_to_string(format!("{dir}/plugins-data/{name}/feed.log")).unwrap_or_default();
    drop(beside.stdin.take());
    let _ = beside.wait();
    ended.map(|_| format!("{name}: its test passed")).inspect_err(|_| {
        if !log.is_empty() {
            eprintln!("what its feed wrote to its errors:\n{}", log.trim_end());
        }
    })
}

/// What `ph help` says of them, or nothing without any.
pub fn help() -> String {
    let dir = client::dir();
    let all = all(&dir);
    let lines: Vec<String> = all.iter().filter(|p| !owned(&p.name)).map(|p| p.help(&all)).collect();
    if lines.is_empty() { String::new() } else { format!("\n\nPlugins, from {dir}/plugins:\n{}", lines.join("\n")) }
}

/// The SHA-256 of these bytes, in hex: of the files of a plugin, and of an answer of the host user (core/answers.rs).
#[cfg(target_os = "macos")]
pub fn sha256(data: &[u8]) -> String {
    unsafe extern "C" {
        // Of libSystem, which every program of a Mac has, so no crate is needed for it.
        fn CC_SHA256(data: *const u8, len: u32, md: *mut u8) -> *mut u8;
    }
    let mut md = [0u8; 32];
    // SAFETY: it reads len bytes of data, which lives until then, and writes the 32 of md.
    unsafe { CC_SHA256(data.as_ptr(), data.len() as u32, md.as_mut_ptr()) };
    md.iter().map(|b| format!("{b:02x}")).collect()
}

/// The same by the program that every Linux has.
#[cfg(target_os = "linux")]
pub fn sha256(data: &[u8]) -> String {
    use std::io::Write;
    let mut c = std::process::Command::new("sha256sum").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().expect("sha256sum");
    c.stdin.take().unwrap().write_all(data).unwrap();
    String::from_utf8_lossy(&c.wait_with_output().unwrap().stdout).chars().take(64).collect()
}

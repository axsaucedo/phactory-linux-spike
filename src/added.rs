// Plugins of other people: `ph plugins add, update` and `remove`. What is fetched is shown on a page, and only a
// key that the person presses there takes it. <PH_DIR>/plugins/.added/NAME then has where it is from and a fingerprint of
// each of its files, and one whose files are not those any more is off (`off`), whoever starts it. A folder that
// somebody put there by hand has no such file, and is used as it is. `plugin-list/` in ph's repository has those that somebody
// has read, each at one commit, and only with the person's own yes. Not here: what a plugin.conf means (plug.rs).
use crate::plug::{self, Plugin};
use crate::quick::{self, Raw};
use crate::{client, index};
use serde_json::json;
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Component, Path};
use std::process::{Command, Stdio};
use std::time::Duration;

/// All files of a plugin are read each time it is used, so it cannot be of any size.
const MOST: u64 = 20 << 20;
/// So long the page about a plugin stands before a key on it counts.
pub const STANDS: Duration = Duration::from_secs(1);
const BOLD: &str = "\x1b[1m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const GREEN: &str = "\x1b[32m";
const PLAIN: &str = "\x1b[0m";

/// The list as it was when this ph was built. So to look in it needs no network, and it is as old as ph.
const LIST: &str = include_str!(concat!(env!("OUT_DIR"), "/plugin-list"));
/// What the person who reads a plugin has to look at: it reaches the network, or takes more than it says.
const LOOK: [&str; 17] = ["http://", "https://", "curl", "wget", "ssh", "nc", "sudo", "osascript", "security", "launchctl", "crontab", "base64", "eval", "exec(", "socket", "urllib", "requests"];

/// Where one that was added is from, and what it was at the yes. A file of the list is one too, and says more.
#[derive(Default)]
pub struct Record {
    pub source: String,
    /// In that repository; empty for all of it.
    pub folder: String,
    pub commit: String,
    /// The file of its licence, if there is one.
    licence: String,
    /// Of the list: one line on it, who made it, what its programs really do, and the day of the owner's yes.
    about: String,
    author: String,
    said: String,
    approved: String,
    prints: BTreeSet<String>,
}

impl Record {
    fn parse(text: &str) -> Record {
        let (head, prints) = text.split_once("\n\n").unwrap_or((text, ""));
        let get = |key: &str| head.lines().filter_map(|l| l.split_once(" = ")).find(|l| l.0 == key).map_or(String::new(), |l| l.1.to_string());
        Record { source: get("source"), folder: get("folder"), commit: get("commit"), licence: get("licence"), about: get("about"), author: get("author"), said: get("said"), approved: get("approved"), prints: prints.lines().map(String::from).collect() }
    }

    fn text(&self) -> String {
        let prints: Vec<&str> = self.prints.iter().map(String::as_str).collect();
        format!("source = {}\nfolder = {}\ncommit = {}\nlicence = {}\n\n{}\n", self.source, self.folder, self.commit, self.licence, prints.join("\n"))
    }

    /// Whether this is what an entry of the list is about, of whatever commit.
    fn same(&self, on: &Record) -> bool {
        (&self.source, &self.folder) == (&on.source, &on.folder)
    }

    pub fn from(&self) -> String {
        let folder = if self.folder.is_empty() { String::new() } else { format!(", folder {}", self.folder) };
        plain(&format!("{}{folder}, commit {}", self.source, short(&self.commit)))
    }
}

fn short(commit: &str) -> String {
    commit.chars().take(7).collect()
}

fn path(ph_dir: &str, name: &str) -> String {
    format!("{ph_dir}/plugins/.added/{name}")
}

/// The plugins on the list, by name. One without a yes of the owner is only proposed, and not here. A file
/// `plugins/.list` in ph's folder takes its place in a test, which is where `PH_NOW_FILE` is set. That is against mistakes, and not against a program that sets it.
fn list(ph_dir: &str) -> Vec<(String, Record)> {
    let test = std::env::var_os("PH_NOW_FILE").and_then(|_| fs::read_to_string(format!("{ph_dir}/plugins/.list")).ok());
    let text = test.unwrap_or(LIST.into());
    let text = format!("\n{text}");
    let each = text.split("\n== ").filter_map(|e| e.split_once('\n')).map(|(name, e)| (name.to_string(), Record::parse(e)));
    each.filter(|e| !e.1.approved.is_empty()).collect()
}

/// Those on the list, each with its line, for the settings.
pub fn listed_ones(ph_dir: &str) -> Vec<(String, String)> {
    list(ph_dir).into_iter().map(|(name, r)| (name, r.about)).collect()
}

/// Whether the list has another version of one that was added than the one that is here.
pub fn is_newer(ph_dir: &str, name: &str) -> bool {
    record(ph_dir, name).is_some_and(|r| list(ph_dir).iter().any(|e| e.0 == name && e.1.same(&r) && e.1.prints != r.prints))
}

/// `ph plugins find [WORDS]`: those on the list that have all the words.
pub fn find(words: &[String]) -> String {
    let dir = client::dir();
    let has = |(name, r): &&(String, Record)| words.iter().all(|w| format!("{name} {} {}", r.about, r.said).to_lowercase().contains(&w.to_lowercase()));
    let say = |(name, r): &(String, Record)| {
        let have = match record(&dir, name) {
            Some(mine) if mine.same(r) && mine.prints == r.prints => " (you have it)".to_string(),
            Some(mine) if mine.same(r) => format!(" (you have another version: ph plugins update {name})"),
            _ => String::new(),
        };
        format!("{name}: {}{have}\n    by {}, looked at on {}: {}", r.about, r.author, r.approved, r.said)
    };
    let (all, words) = (list(&dir), words.join(" "));
    let found: Vec<String> = all.iter().filter(has).map(say).collect();
    if found.is_empty() { format!("no plugin on the list{}", if words.is_empty() { String::new() } else { format!(" has {words:?}") }) } else { found.join("\n") + "\nph plugins add NAME shows one, and asks" }
}

/// What is known of one that was added; None for a folder that is his own.
pub fn record(ph_dir: &str, name: &str) -> Option<Record> {
    fs::read(path(ph_dir, name)).ok().map(|t| Record::parse(&String::from_utf8_lossy(&t)))
}

/// Why a plugin that was added is off: which files are not as they were at the yes. Empty if all are.
pub fn off(ph_dir: &str, name: &str, dir: &Path) -> String {
    let was = match fs::read(path(ph_dir, name)) {
        Ok(t) => Record::parse(&String::from_utf8_lossy(&t)).prints,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return String::new(),
        Err(e) => return format!("off: cannot read {}: {e}", path(ph_dir, name)),
    };
    let files = differ(&was, &prints(dir));
    if files.is_empty() { files } else { format!("off, since it is not what you said yes to: {files} changed; ph plugins update {name} shows it") }
}

/// The names of the files that are not the same in both.
fn differ(a: &BTreeSet<String>, b: &BTreeSet<String>) -> String {
    let files: BTreeSet<&str> = a.symmetric_difference(b).filter_map(|l| l.split_once("  ").map(|l| l.1)).collect();
    let some: Vec<&str> = files.iter().take(3).copied().collect();
    some.join(", ") + &if files.len() > 3 { format!(" and {} more", files.len() - 3) } else { String::new() }
}

/// Each file under it, by its path from there, and never through a link.
fn files(dir: &Path) -> Vec<String> {
    let (mut left, mut out) = (vec![dir.to_path_buf()], Vec::new());
    while let Some(d) = left.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                left.push(p);
            } else if e.file_name() != ".DS_Store" {
                // The Finder leaves those wherever he looks.
                out.push(p.strip_prefix(dir).unwrap_or(&p).display().to_string());
            }
        }
    }
    out.sort();
    out
}

/// A line for each file, its SHA-256 and its name, as shasum prints them.
fn prints(dir: &Path) -> BTreeSet<String> {
    let print = |f: String| {
        let p = dir.join(&f);
        // Where a link leads is what it is, and not what is there. A pipe would hold us.
        let data = match p.symlink_metadata() {
            Ok(m) if m.is_symlink() => fs::read_link(&p).map(|l| format!("link {}", l.display()).into_bytes()).unwrap_or_default(),
            Ok(m) if m.is_file() => fs::read(&p).unwrap_or_default(),
            _ => Vec::new(),
        };
        format!("{}  {}", plug::sha256(&data), plain(&f))
    };
    files(dir).into_iter().map(print).collect()
}

/// Without what a terminal would act on, or what hides or turns round the text beside it.
fn plain(s: &str) -> String {
    s.chars().map(|c| if c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}') { '?' } else { c }).collect()
}

// ---- fetch ----

/// Git runs nothing of a stranger here: no hooks, no submodules, and no address that is a command.
fn git(at: &Path, args: &[&str]) -> Result<String, String> {
    let mut c = Command::new("git");
    c.arg("-C").arg(at).args(["-c", "core.hooksPath=/dev/null", "-c", "protocol.ext.allow=never"]).args(args);
    c.env("GIT_TERMINAL_PROMPT", "0").env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE").stdin(Stdio::null());
    let o = c.output().map_err(|e| format!("cannot run git: {e}"))?;
    let said = String::from_utf8_lossy(&o.stderr);
    if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).trim().into()) } else { Err(format!("git {}: {}", args[0], plain(&said.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("; ")))) }
}

/// What he can do when a plugin does not come, and not what git says of it, which is in the log.
pub fn why_not(name: &str, git: &str, here: bool) -> String {
    let has = |words: &[&str]| words.iter().any(|w| git.contains(w));
    let why = if has(&["not our ref", "unadvertised object", "couldn't find remote ref"]) {
        "the version that ph's list names is no longer in its repository. A newer ph brings a newer list."
    } else if has(&["resolve host", "Failed to connect", "Couldn't connect", "unable to access", "timed out", "Connection refused", "Network is unreachable"]) {
        if git.contains("github.com") { "GitHub cannot be reached from here." } else { "its address cannot be reached from here." }
    } else {
        "its repository cannot be read. What git says of it is in the log of ph, ~/.ph/log.jsonl."
    };
    format!("{name} cannot be {}: {why}", if here { "updated" } else { "installed" })
}

/// A folder like ph's own with only the new files in it, which is looked at and then taken or deleted.
struct Stage(String);

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Fetches it, of that commit or the newest one. Nothing of it runs.
fn fetch(ph_dir: &str, name: &str, source: &str, folder: &str, commit: &str) -> Result<(Stage, Record), String> {
    if source.starts_with('-') || !Path::new(folder).components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(format!("{source} {folder} is not an address and a folder in it"));
    }
    // Those of pages that were ended before they could delete them.
    for e in fs::read_dir(format!("{ph_dir}/plugins")).into_iter().flatten().flatten() {
        let old = e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|t| t.as_secs() > 86400));
        if old && e.file_name().to_string_lossy().starts_with(".new-") {
            let _ = fs::remove_dir_all(e.path());
        }
    }
    let stage = Stage(format!("{ph_dir}/plugins/.new-{}", std::process::id()));
    let (got, to) = (Path::new(&stage.0).join("got"), Path::new(&stage.0).join("plugins"));
    let failed = |e: std::io::Error| format!("cannot write in {}: {e}", stage.0);
    fs::create_dir_all(&got).and_then(|_| fs::create_dir_all(&to)).map_err(failed)?;
    git(&got, &["init", "-q", "--template="])?;
    // Only the files of the folder and those at the top, with the licence, come over the network: of ph's own repository
    // that is 5 seconds and not 39.
    git(&got, &["remote", "add", "--", "origin", source])?;
    if !folder.is_empty() {
        git(&got, &["sparse-checkout", "set", "--cone", "--", folder])?;
    }
    git(&got, &["fetch", "-q", "--depth", "1", "--no-tags", "--filter=blob:none", "origin", if commit.is_empty() { "HEAD" } else { commit }]).map_err(|e| {
        // The settings show it on its row, and the log has all of it. Without a ph that runs there is neither.
        let _ = client::ask(json!({"op": "plugins", "name": name, "text": "failed", "argv": [e]}));
        why_not(name, &e, record(ph_dir, name).is_some())
    })?;
    git(&got, &["checkout", "-q", "FETCH_HEAD"])?;
    let commit = git(&got, &["rev-parse", "HEAD"])?;
    fs::remove_dir_all(got.join(".git")).map_err(failed)?;
    let licence = |d: &Path| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| ["LICENSE", "LICENCE", "COPYING"].iter().any(|l| n.to_uppercase().starts_with(l)));
    let licence = licence(&got.join(folder)).or(licence(&got)).unwrap_or_default();
    let (from, dir) = (if folder.is_empty() { got.clone() } else { got.join(folder) }, to.join(name));
    if !from.join("plugin.conf").is_file() {
        return Err(format!("there is no plugin.conf in {}, so this is no plugin", if folder.is_empty() { source } else { folder }));
    }
    fs::rename(&from, &dir).map_err(failed)?;
    let all = files(&dir);
    if let Some(l) = all.iter().find(|f| dir.join(f).is_symlink()) {
        return Err(format!("{} is a link, which can lead out of the plugin; ph takes none with links", plain(l)));
    }
    if all.iter().filter_map(|f| dir.join(f).metadata().ok()).map(|m| m.len()).sum::<u64>() > MOST {
        return Err(format!("it has more than {} MB", MOST >> 20));
    }
    let r = Record { source: source.into(), folder: folder.into(), commit, licence, prints: prints(&dir), ..Default::default() };
    fs::write(format!("{}/record", stage.0), r.text()).map_err(failed)?;
    Ok((stage, r))
}

// ---- the commands ----

/// What the list has of it now, which is not the newest one: only what somebody has looked at.
fn listed(name: &str, source: &str, folder: &str) -> Result<(Stage, Record), String> {
    let on = list(&client::dir()).into_iter().find(|e| e.0 == name && (&e.1.source[..], &e.1.folder[..]) == (source, folder)).map(|e| e.1);
    let (stage, r) = fetch(&client::dir(), name, source, folder, on.as_ref().map_or("", |on| &on.commit))?;
    match on.map(|on| differ(&on.prints, &r.prints)).filter(|f| !f.is_empty()) {
        Some(files) => Err(format!("what came is not what was looked at for the list ({files}), so nothing was done")),
        None => Ok((stage, r)),
    }
}

/// `ph plugins add NAME`, of the list, or `add ADDRESS [FOLDER]`.
pub fn add(address: &str, folder: &str) -> Result<String, String> {
    if let Some((name, on)) = list(&client::dir()).into_iter().find(|e| e.0 == address && folder.is_empty()) {
        return bring(&name, &on.source, &on.folder, address);
    }
    if !address.contains(['/', ':']) && !Path::new(address).exists() {
        return Err(format!("{address} is not on the list (ph plugins find); for one that is not, give its address"));
    }
    let (name, source) = named(address, folder);
    let folder = folder.trim_matches('/');
    bring(&name, &source, folder, format!("{address} {folder}").trim())
}

/// The name of a plugin, which is that of its folder or its repository, and its whole address.
fn named(address: &str, folder: &str) -> (String, String) {
    // Git runs in a folder of its own, where a path from here leads nowhere.
    let source = fs::canonicalize(address).map_or(address.to_string(), |p| p.display().to_string());
    let from = [folder.trim_matches('/'), source.trim_end_matches('/')].into_iter().find(|w| !w.is_empty()).unwrap_or_default();
    (from.rsplit(['/', ':']).next().unwrap_or_default().trim_end_matches(".git").to_string(), source)
}

/// Fetches it and shows its page. `said` is what was typed for it.
fn bring(name: &str, source: &str, folder: &str, said: &str) -> Result<String, String> {
    show(brought(name, source, folder)?, name, &format!("add the plugin {name}? ph plugins add {said}"))
}

fn brought(name: &str, source: &str, folder: &str) -> Result<Stage, String> {
    let dir = client::dir();
    if plug::owned(name) {
        return Err(format!("ph {name} is ph's own command, so no plugin can have that name"));
    }
    if Path::new(&format!("{dir}/plugins/{name}")).exists() {
        return Err(format!("there is a plugin {name} already{}", if record(&dir, name).is_some() { format!("; ph plugins update {name} looks for a newer one") } else { String::new() }));
    }
    let (stage, _) = listed(name, source, folder)?;
    plug::read(&stage.0, name)?;
    Ok(stage)
}

/// Its page, in a popup of the person. An agent cannot say yes for them, so that they are asked is all it gets.
fn show(stage: Stage, name: &str, asks: &str) -> Result<String, String> {
    let me = client::my_pane();
    if client::panes().iter().any(|p| p["pane"] == me.as_str() && !["", "none"].contains(&p["state"].as_str().unwrap_or(""))) {
        client::ask(json!({"op": "needs", "pane": me, "text": client::one_line(asks.trim())}))?;
        return Err("only the person can say yes to a plugin. They see now that you ask, and the command shows them its page in a shell".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?.display().to_string();
    client::ask(json!({"op": "popup", "cwd": client::dir(), "title": format!("plugin {name}"), "size": "80x90", "argv": [exe, "plugins", "yes", stage.0, name]}))?;
    std::mem::forget(stage); // it is the page's now
    Ok(format!("{name}: its page is open, and y there takes it"))
}

/// What there is of one that was added, if that is not what is here.
fn newer(name: &str) -> Result<Option<Stage>, String> {
    let dir = client::dir();
    let r = record(&dir, name).ok_or(format!("{name} was not added from anywhere, so there is nothing newer; its folder is yours"))?;
    let (stage, new) = listed(name, &r.source, &r.folder)?;
    let is = prints(&Path::new(&dir).join("plugins").join(name));
    Ok((new.prints != r.prints || is != r.prints).then_some(stage))
}

/// `ph plugins update [NAME]`: with a name its page, else a line for each that was added.
pub fn update(name: &str) -> Result<String, String> {
    let dir = client::dir();
    if !name.is_empty() {
        return match newer(name)? {
            Some(stage) => show(stage, name, &format!("look at the change of the plugin {name}? ph plugins update {name}")),
            None => Ok(format!("{name}: nothing new")),
        };
    }
    let mut names: Vec<String> = fs::read_dir(format!("{dir}/plugins/.added")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.retain(|n| Path::new(&format!("{dir}/plugins/{n}")).exists());
    names.sort();
    let say = |n: &String| match newer(n) {
        Ok(None) => format!("{n}: nothing new"),
        Ok(Some(_)) => format!("{n}: it differs from yours; ph plugins update {n} shows how"),
        Err(e) => format!("{n}: {e}"),
    };
    Ok(if names.is_empty() { "no plugin was added from anywhere".into() } else { names.iter().map(say).collect::<Vec<_>>().join("\n") })
}

/// `ph plugins remove NAME`.
pub fn remove(name: &str) -> Result<String, String> {
    let dir = client::dir();
    let folder = format!("{dir}/plugins/{name}");
    if record(&dir, name).is_none() {
        return Err(if !name.is_empty() && Path::new(&folder).is_dir() { format!("{name} was not added from anywhere, so this may be the only copy; delete {folder} yourself") } else { format!("there is no plugin {name}") });
    }
    // Without a ph that runs there is no feed to end.
    let _ = client::ask(json!({"op": "plugins", "name": name, "text": "stop"}));
    gone(&dir, name)
}

/// The files of one that was added, once its feed has ended.
pub fn gone(dir: &str, name: &str) -> Result<String, String> {
    let kept = away(dir, name)?;
    fs::remove_file(path(dir, name)).map_err(|e| e.to_string())?;
    plug::sleep(dir, name, false)?;
    let data = format!("{dir}/plugins-data/{name}");
    let left = if Path::new(&data).exists() { format!("\nWhat it had saved is still there: {data}") } else { String::new() };
    Ok(format!("{name} is gone{kept}{left}"))
}

/// Takes the folder of one that was added away. What somebody changed in it has no other copy, so that is kept, and said.
fn away(dir: &str, name: &str) -> Result<String, String> {
    let folder = format!("{dir}/plugins/{name}");
    if !Path::new(&folder).exists() {
        return Ok(String::new());
    }
    let failed = |e: std::io::Error| format!("cannot take {folder} away: {e}");
    if off(dir, name, Path::new(&folder)).is_empty() {
        return fs::remove_dir_all(&folder).map(|_| String::new()).map_err(failed);
    }
    let to = format!("{dir}/plugins-data/{name}/changed-{}", index::now());
    fs::create_dir_all(format!("{dir}/plugins-data/{name}")).and_then(|_| fs::rename(&folder, &to)).map_err(failed)?;
    Ok(format!(". Its files had been changed on this Mac, and are kept in {to}"))
}

// ---- the page ----

/// `ph plugins yes STAGE NAME`, which `show` opens and nobody types. The settings open it with no STAGE: it fetches then what it
/// shows, so that it stands there from the key on, and does not come up seconds later under what he types elsewhere.
pub fn page(stage: &str, name: &str) -> Result<String, String> {
    if !stage.is_empty() {
        return ask(stage, name);
    }
    println!("\n  Fetching the plugin {name}. Nothing of it runs. ctrl+c leaves it.");
    let on = || list(&client::dir()).into_iter().find(|e| e.0 == name).map(|e| e.1).ok_or(format!("{name} is not on the list"));
    let got = if record(&client::dir(), name).is_some() { newer(name).and_then(|s| s.ok_or(format!("{name}: nothing new"))) } else { on().and_then(|on| brought(name, &on.source, &on.folder)) };
    match got {
        Ok(stage) => {
            let at = stage.0.clone();
            std::mem::forget(stage); // `ask` has it now
            ask(&at, name)
        }
        Err(e) => {
            let _tty = Raw::enter();
            forget_typed();
            draw(&[format!("{RED}Nothing was changed: {}{PLAIN}", plain(&e))], &[("Enter", "closes this")]);
            while !['\r', '\x1b'].contains(&key()) {}
            Ok(String::new())
        }
    }
}

fn ask(stage: &str, name: &str) -> Result<String, String> {
    let (dir, stage) = (client::dir(), Stage(stage.into()));
    if !stage.0.starts_with(&format!("{dir}/plugins/.new-")) {
        std::mem::forget(stage);
        return Err("ph plugins add opens this page".into());
    }
    let new = plug::read(&stage.0, name)?;
    let mut r = Record::parse(&fs::read_to_string(format!("{}/record", stage.0)).map_err(|e| e.to_string())?);
    // What he sees now is what he says yes to, whatever is in the folder by then.
    r.prints = prints(&new.dir);
    let old = record(&dir, name);
    let diff = old.as_ref().map(|_| diff(&dir, &stage.0, name));
    let mut tty = Raw::enter();
    // The page can come up under what he types elsewhere, so no key counts before it has stood for a moment, and it shows them then.
    draw(&about(&dir, &new, &r, old.as_ref(), diff.as_deref()), &[("", "its keys come in a moment")]);
    std::thread::sleep(STANDS);
    forget_typed();
    loop {
        draw(&about(&dir, &new, &r, old.as_ref(), diff.as_deref()), &if diff.is_some() { [("y", "take it"), ("d", "read what changed"), ("r", "read all of it"), ("Esc", "leave it as it is")].to_vec() } else { [("y", "add it"), ("r", "read its files"), ("Esc", "no")].to_vec() });
        match key() {
            'y' => break,
            'd' if diff.is_some() => tty = read(tty, &stage.0, diff.as_deref().unwrap_or_default())?,
            'r' => tty = read(tty, &stage.0, &whole(&new.dir))?,
            '\x1b' => return Ok(String::new()),
            _ => {}
        }
    }
    let said = match take(&dir, &new, &r, old.is_some()) {
        Ok(t) => format!("{GREEN}{t}{PLAIN}"),
        Err(e) => format!("{RED}Nothing was changed: {}{PLAIN}", plain(&e)),
    };
    draw(&[said], &[("Enter", "closes this")]);
    while !['\r', '\x1b'].contains(&key()) {}
    drop(tty);
    Ok(String::new())
}

/// What was typed before a page can be read is no answer to it.
pub fn forget_typed() {
    // SAFETY: only drops what has come in on the terminal of this page.
    unsafe { libc::tcflush(0, libc::TCIFLUSH) };
}

/// The yes. The record is there before the files, so whatever stops this between the two leaves it off and never unlooked at.
fn take(dir: &str, new: &Plugin, r: &Record, update: bool) -> Result<String, String> {
    let (name, folder) = (&new.name, format!("{dir}/plugins/{}", new.name));
    client::ask(json!({"op": "plugins", "name": name, "text": "yes"}))?;
    if !update && Path::new(&folder).exists() {
        return Err(format!("there is a plugin {name} by now"));
    }
    let kept = away(dir, name)?;
    if !update {
        plug::sleep(dir, name, false)?; // of one that he had deleted by hand
    }
    fs::create_dir_all(format!("{dir}/plugins/.added")).and_then(|_| fs::write(path(dir, name), r.text())).and_then(|_| fs::rename(&new.dir, &folder)).map_err(|e| e.to_string())?;
    let p = plug::read(dir, name)?;
    let all = plug::all(dir);
    let feed = client::ask(if p.get("feed").is_empty() { json!({"op": "plugins", "name": name, "text": "stop"}) } else { json!({"op": "plugins", "name": name}) });
    let key = p.key(&all).ok().filter(|k| !k.is_empty()).map(|k| format!(" C-{} {k} opens it.", client::leader()));
    let run = (!p.get("run").is_empty()).then(|| format!(" ph {name} runs it."));
    let feed = feed.err().map(|e| format!(" Its feed did not start: {}", plain(&e)));
    Ok(format!("{name} is there{kept}.{}{}{}", key.unwrap_or_default(), run.unwrap_or_default(), feed.unwrap_or_default()))
}

/// What a plugin runs, and when: his keys for it, in words.
fn runs(p: &Plugin) -> Vec<(String, String)> {
    let place = p.place().unwrap_or("popup");
    let place = match place {
        "popup" => "in a popup".to_string(),
        "tab" => "in a tab".into(),
        p => format!("{p} of a pane"),
    };
    let key = if p.wants().is_empty() { String::new() } else { format!("C-{} {}, ", client::leader(), p.wants()) };
    let opens = if p.get("opens").is_empty() { String::new() } else { format!(", for files {}", p.get("opens")) };
    let when = [("feed", "all the time, from the start of ph".to_string()), ("run", format!("when you type ph {}", p.name)), ("view", format!("{key}{place}{opens}")), ("test", format!("only for ph plugins test {}", p.name))];
    when.into_iter().filter(|w| !p.get(w.0).is_empty()).map(|w| (p.get(w.0).to_string(), w.1)).collect()
}

fn about(dir: &str, new: &Plugin, r: &Record, old: Option<&Record>, diff: Option<&str>) -> Vec<String> {
    let name = &new.name;
    let mut out = vec![format!("{BOLD}{name}{PLAIN}  {}", new.get("about")), String::new(), format!("From {}", r.from())];
    let on = list(&client::dir()).into_iter().find(|e| e.0 == *name && e.1.same(r) && e.1.prints == r.prints).map(|e| e.1);
    match &on {
        Some(on) => out.extend([format!("{GREEN}On the list since {}.{PLAIN} What its programs do:", plain(&on.approved)), format!("  {}", plain(&on.said))]),
        None => out.push(format!("{YELLOW}Not on the list: nobody has looked at it for you.{PLAIN}")),
    }
    out.push(String::new());
    out.push(format!("{BOLD}It runs as you:{PLAIN} it can read, change and delete what you can. ph cannot hold it back."));
    out.push(String::new());
    let had = old.and_then(|_| plug::read(dir, name).ok());
    let was = had.as_ref().map(runs);
    for (what, when) in runs(new) {
        let new = was.as_ref().is_some_and(|w| !w.contains(&(what.clone(), when.clone())));
        out.push(format!("  {}{what:<24}{PLAIN} {when}{}", if new { YELLOW } else { "" }, if new { " (this is new)" } else { "" }));
    }
    out.push(String::new());
    let all = files(&new.dir);
    let texts: Vec<Option<String>> = all.iter().map(|f| text(&new.dir.join(f))).collect();
    out.push(format!("{} files, {} lines to read", all.len(), texts.iter().flatten().map(|t| t.lines().count()).sum::<usize>()));
    for f in all.iter().zip(&texts).filter(|f| f.1.is_none()).map(|f| f.0) {
        if runs_itself(&new.dir.join(f)) {
            out.push(format!("{YELLOW}{} is a built program, which nobody can read{PLAIN}", plain(f)));
        }
    }
    let look = look(&new.dir);
    if on.is_none() && !look.is_empty() {
        out.push(format!("{YELLOW}Look at:{PLAIN}"));
        out.extend(look.iter().take(5).map(|l| format!("  {l}")));
        out.extend((look.len() > 5).then(|| format!("  and {} lines more", look.len() - 5)));
    }
    let others: Vec<Plugin> = plug::all(dir).into_iter().filter(|p| p.name != *name).collect();
    // The whole PATH would fill the page.
    let brief = |w: String| w.split_once(" on the PATH (").map_or(w.clone(), |w| format!("{} on the PATH; install it, or the plugin cannot use it", w.0));
    let wrong: Vec<String> = new.problems(&others, None).into_iter().map(brief).collect();
    if !wrong.is_empty() {
        out.extend([String::new(), format!("{RED}As it is, this does not work:{PLAIN}")]);
        out.extend(wrong.iter().map(|w| format!("  {}", plain(&w.replace(&format!("{}/", new.dir.display()), "./")))));
    }
    if let (Some(old), Some(diff)) = (old, diff) {
        let changed = differ(&old.prints, &prints(&Path::new(dir).join("plugins").join(name)));
        if !changed.is_empty() {
            out.extend([String::new(), format!("{RED}Changed on this Mac after your yes, so it is off:{PLAIN} {changed}")]);
            out.push("Below, - is what is on this Mac now and + is what y puts there. What is there now is kept.".into());
        }
        out.extend([String::new(), format!("{BOLD}Your {} and this {}:{PLAIN}", short(&old.commit), short(&r.commit))]);
        out.extend(diff.lines().map(|l| match l.chars().next() {
            Some('+') => format!("{GREEN}{l}{PLAIN}"),
            Some('-') => format!("{RED}{l}{PLAIN}"),
            Some(' ' | '@') => l.into(),
            _ => format!("{BOLD}{l}{PLAIN}"),
        }));
    }
    out
}

/// The lines of its programs with a word of `LOOK`.
fn look(dir: &Path) -> Vec<String> {
    let has = |l: &str| LOOK.iter().any(|w| l.match_indices(w).any(|(i, _)| {
        // A whole word, where it is one: `nc` is not in `sync`.
        let edge = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric());
        !w.chars().all(char::is_alphanumeric) || edge(l[..i].chars().next_back()) && edge(l[i + w.len()..].chars().next())
    }));
    let of = |f: &String| {
        let t = text(&dir.join(f)).unwrap_or_default();
        t.lines().enumerate().filter(|l| has(l.1)).map(|l| format!("{}:{}: {}", plain(f), l.0 + 1, l.1.trim().chars().take(100).collect::<String>())).collect::<Vec<_>>()
    };
    files(dir).iter().filter(|f| !f.ends_with(".md")).flat_map(of).collect()
}

/// `ph plugins check ADDRESS [FOLDER]`, before one goes on the list: all that a program can say of it, and the file for
/// `plugin-list/` with the lines open that are for who reads it and for the owner. Nothing of it runs.
pub fn check(address: &str, folder: &str) -> Result<String, String> {
    let (name, source) = named(address, folder);
    let (stage, r) = fetch(&client::dir(), &name, &source, folder.trim_matches('/'), "")?;
    let p = plug::read(&stage.0, &name)?;
    let mut wrong = p.problems(&[], None);
    wrong.iter_mut().for_each(|w| *w = w.replace(&format!("{}/", p.dir.display()), "./"));
    // A program that is missing on this Mac may be there on another, and its plugin.conf says so.
    wrong.retain(|w| !w.contains(" on the PATH ("));
    wrong.extend(list(&client::dir()).iter().find(|e| e.0 == name && !e.1.same(&r)).map(|e| format!("the name {name} is on the list already, from {}", e.1.source)));
    wrong.extend(r.licence.is_empty().then(|| "there is no licence".to_string()));
    wrong.extend(p.get("about").is_empty().then(|| "it has no line about".to_string()));
    let built = |f: &&String| text(&p.dir.join(f)).is_none() && runs_itself(&p.dir.join(f));
    wrong.extend(files(&p.dir).iter().filter(built).map(|f| format!("{} is a built program, which nobody can read", plain(f))));
    if !wrong.is_empty() {
        return Err(format!("{name} cannot go on the list:\n  {}", wrong.join("\n  ")));
    }
    let look = look(&p.dir);
    if !look.is_empty() {
        eprintln!("Look at:\n  {}", look.join("\n  "));
    }
    eprintln!("Read its {} files, write in said what its programs do, and leave approved to the host user. Its own test, once it is read: ph plugins test\n", files(&p.dir).len());
    Ok(format!("about = {}\nauthor = \nsaid = \napproved = \n{}", p.get("about"), r.text().trim_end()))
}

fn runs_itself(f: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    f.metadata().is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

/// What is on this Mac against the new one, with a line for the name of each file.
fn diff(dir: &str, stage: &str, name: &str) -> String {
    let (old, new) = (format!("plugins/{name}"), format!("{}/plugins/{name}", stage.strip_prefix(&format!("{dir}/")).unwrap_or(stage)));
    let o = Command::new("git").arg("-C").arg(dir).args(["diff", "--no-index", "--no-ext-diff", "--no-textconv", "--no-color", "--no-renames", "--src-prefix=", "--dst-prefix=", "--", &old, &new]).env_remove("GIT_DIR").stdin(Stdio::null()).output();
    let text = o.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let (mut out, mut head, mut from) = (Vec::new(), false, String::new());
    let file = |l: &str| l.strip_prefix(&format!("{new}/")).or(l.strip_prefix(&format!("{old}/"))).map(String::from);
    for l in text.lines() {
        // The head of a file ends with its first @@, and one that is no text has only a line.
        if l.starts_with("diff --git ") {
            head = true;
        } else if head && l.starts_with("@@") {
            head = false;
            out.push(plain(l));
        } else if !head {
            out.push(plain(l));
        } else if let Some(f) = l.strip_prefix("--- ") {
            from = file(f).unwrap_or_default();
        } else if let Some(f) = l.strip_prefix("+++ ") {
            out.push(match (from.is_empty(), file(f)) {
                (true, f) => format!("{} (new)", f.unwrap_or_default()),
                (_, None) => format!("{from} (gone)"),
                (_, Some(f)) => f,
            });
        } else if l.starts_with("Binary files ") {
            out.push(l.replace(&format!("{new}/"), "").replace(&format!("{old}/"), ""));
        }
    }
    out.join("\n")
}

/// A file as text that shows all that is in it; None if it is no text.
fn text(file: &Path) -> Option<String> {
    let t = String::from_utf8(fs::read(file).ok()?).ok().filter(|t| !t.contains('\0'))?;
    Some(t.lines().map(|l| plain(&l.replace('\t', "    "))).collect::<Vec<_>>().join("\n"))
}

fn whole(dir: &Path) -> String {
    files(dir).iter().map(|f| format!("======== {} ========\n{}\n", plain(f), text(&dir.join(f)).unwrap_or("(no text)".into()))).collect::<Vec<_>>().join("\n")
}

/// In less, on a screen of its own, and back.
fn read(tty: Raw, stage: &str, t: &str) -> Result<Raw, String> {
    let file = format!("{stage}/read.txt");
    fs::write(&file, t).map_err(|e| e.to_string())?;
    drop(tty);
    // No LESS of his: with -R in it a file could hide its lines.
    let _ = Command::new("/usr/bin/less").arg("-~").arg(&file).env_remove("LESS").env_remove("LESSOPEN").env("LESSSECURE", "1").status();
    Ok(Raw::enter())
}

/// The lines, cut to the window, and the keys always in sight below them.
pub fn draw(lines: &[String], keys: &[(&str, &str)]) {
    let (cols, rows) = quick::size();
    let all: Vec<String> = lines.iter().flat_map(|l| wrap(l, cols.saturating_sub(4).max(20))).collect();
    let room = rows.saturating_sub(4).max(1);
    let mut out = String::from("\x1b[?25l\x1b[2J\x1b[H\r\n");
    let shown = if all.len() > room { room - 1 } else { all.len() };
    all[..shown].iter().for_each(|l| out += &format!("  {l}{PLAIN}\r\n"));
    if shown < all.len() {
        out += &format!("  ... and {} lines more\r\n", all.len() - shown);
    }
    let keys: Vec<String> = keys.iter().map(|k| format!("{BOLD}{}{PLAIN} {}", k.0, k.1)).collect();
    quick::out((out + "\r\n  " + &keys.join("   ")).as_bytes());
}

/// At its spaces, and what goes on begins as far in as the line did. Colours take no room.
fn wrap(l: &str, cols: usize) -> Vec<String> {
    let wide = |s: &str| {
        let mut ink = false;
        s.chars().filter(|c| { let was = ink; ink = *c == '\x1b' || ink && *c != 'm'; !was && !ink }).count()
    };
    let indent = " ".repeat(l.len() - l.trim_start().len());
    let (mut out, mut line) = (Vec::new(), String::new());
    for mut w in l.split_inclusive(' ') {
        // One word that is wider than the page, such as a path. It has no colours in it.
        while let Some((i, _)) = w.char_indices().nth(cols).filter(|_| !w.contains('\x1b')) {
            out.extend((!line.trim().is_empty()).then(|| std::mem::take(&mut line)));
            out.push(w[..i].into());
            w = &w[i..];
        }
        if wide(&line) + wide(w.trim_end()) > cols && !line.trim().is_empty() {
            out.push(std::mem::replace(&mut line, indent.clone()));
        }
        line += w;
    }
    out.push(line);
    out
}

/// The next key that this page knows, Escape when nobody is there any more.
pub fn key() -> char {
    let mut b = [0u8; 64];
    loop {
        match std::io::stdin().read(&mut b) {
            Ok(n) if n > 0 => match &b[..n] {
                b"\x1b" | b"\x1b[27u" | b"\x03" | b"\x1b[99;5u" => return '\x1b',
                [c @ (b'y' | b'd' | b'r' | b'\r')] => return *c as char,
                _ => {}
            },
            _ => return '\x1b',
        }
    }
}

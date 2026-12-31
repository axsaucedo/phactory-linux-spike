// `ph notify`: how they stand, a review of the log, and the app that shows the
// notifications: where it is, signing it and asking for permission, which `ph setup`
// calls. All of it runs in the command, not in the daemon.
use super::SETTINGS;
use crate::client;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const APP: &str = "φactory.app";
/// Where `make helper` puts it, from the repository.
const BUILT: &str = "target/helper/φactory.app";
/// How long `install` waits for his answer to macOS's question.
const ANSWER: Duration = Duration::from_secs(120);

/// The program that shows notifications, in the app in ph's folder. The tests name
/// one of their own. The staging copy uses that of the real ph: macOS asks him about
/// each app, and one is enough.
pub fn helper(dir: &str) -> String {
    let dir = dir.strip_suffix("/.ph-dev").map_or(dir.into(), |home| format!("{home}/.ph"));
    std::env::var("PH_NOTIFY_HELPER").ok().filter(|h| !h.is_empty()).unwrap_or_else(|| in_app(&format!("{dir}/{APP}")))
}

fn in_app(app: &str) -> String {
    format!("{app}/Contents/MacOS/phactory-notify")
}

pub fn run(a: &[String]) -> Result<String, String> {
    let words: Vec<&str> = a.iter().map(String::as_str).collect();
    match words[..] {
        ["log", ref rest @ ..] => log(rest),
        ["test"] => test(),
        ["--json"] => how().map(|v| v.to_string()),
        [] => how().map(|v| show(&v)),
        _ => Err("ph notify says how notifications stand; ph set changes them, as in ph set mode=on wait=10".into()),
    }
}

/// The daemon's answer to `notify`: the mode, how many today, where the log is.
fn how() -> Result<Value, String> {
    serde_json::from_str(&client::ask(json!({"op": "notify"}))?).map_err(|e| e.to_string())
}

/// Change a setting, in a daemon that is started if there is none.
pub fn change(word: &str) -> Result<(), String> {
    client::ensure_daemon()?;
    client::ask(json!({"op": "set", "argv": [word]})).map(|_| ())
}

/// One setting: from the daemon, else from the file.
pub fn setting(name: &str) -> String {
    let read = |t: String| serde_json::from_str::<Value>(&t).ok();
    let now = client::ask(json!({"op": "set", "a": 1})).ok().and_then(read);
    let left = || std::fs::read_to_string(format!("{}/settings.json", client::dir())).ok().and_then(read).map(|v| v["notify"].clone());
    let default = SETTINGS.iter().find(|s| s.name == name).map_or("", |s| s.default);
    now.or_else(left).unwrap_or_default()[name].as_str().unwrap_or(default).into()
}

fn show(v: &Value) -> String {
    let log = text(v, "log");
    let since = read(log).first().map(|l| format!(", since {}", text(l, "time"))).unwrap_or_default();
    let mut out = match text(v, "mode") {
        "on" => format!("on\ntoday: {} sent\n", v["sent"]),
        "off" => return "off: nothing is sent or written down (ph set mode=on)".into(),
        _ => format!("only written down, not sent (ph set mode=on)\ntoday: {} would have been sent\n", v["sent"]),
    };
    out.push_str(&format!("log: {log}{since}; ph notify log shows it\n"));
    out.push_str(&match text(v, "click") {
        "" => String::new(),
        "refused" => "click: φactory may not control Ghostty, so a click may leave ph's window behind another. Allow it in System Settings, Privacy & Security, Automation\n".into(),
        why => format!("click: the last one could not bring ph's window to the front: {why}\n"),
    });
    let app = helper(&client::dir());
    out + &match Path::new(&app).exists() {
        true => format!("app: installed, and macOS says: {}", permission(&app)),
        false => "app: not installed (ph setup --notify), so nothing can be shown yet".into(),
    }
}

fn permission(app: &str) -> String {
    let o = Command::new(app).arg("status").stdin(Stdio::null()).output();
    o.map_or_else(|e| e.to_string(), |o| String::from_utf8_lossy(if o.stdout.is_empty() { &o.stderr } else { &o.stdout }).trim().into())
}

/// What macOS says that keeps the installed app from showing anything.
pub fn refused() -> Option<String> {
    let word = if std::env::var_os("PH_NOTIFY_DRY").is_some() { String::new() } else { permission(&in_app(&app())) };
    matches!(word.as_str(), "denied" | "not asked yet").then_some(word)
}

// ---- the log ----

fn read(path: &str) -> Vec<Value> {
    std::fs::read_to_string(path).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

/// `7d` or `12h` in milliseconds.
pub fn span(s: &str) -> Result<u64, String> {
    let wrong = || format!("{s:?} is not a time; say for example --since 7d, or 12h");
    let hours = match s.chars().last() {
        Some('d') => 24,
        Some('h') => 1,
        _ => return Err(wrong()),
    };
    s[..s.len() - 1].parse::<u32>().map(|n| n as u64 * hours * 3_600_000).map_err(|_| wrong())
}

/// `ph notify log`: day by day what was sent or would have been, and why the
/// rest was not.
fn log(a: &[&str]) -> Result<String, String> {
    let (mut since, mut as_json) = ("7d", false);
    let mut words = a.iter();
    while let Some(w) = words.next() {
        match *w {
            "--json" => as_json = true,
            "--since" => since = words.next().ok_or("--since needs a value")?,
            _ => return Err("ph notify log [--since 7d] [--json]".into()),
        }
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let from = now.saturating_sub(span(since)?);
    let path = how()?;
    let lines: Vec<Value> = read(text(&path, "log")).into_iter().filter(|l| l["t"].as_u64().unwrap_or(0) >= from).collect();
    if as_json {
        return Ok(Value::Array(lines).to_string());
    }
    if lines.is_empty() {
        return Ok(format!("nothing was decided in the last {since}"));
    }
    let mut days: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for l in &lines {
        days.entry(text(l, "time").get(..10).unwrap_or("")).or_default().push(l);
    }
    let sent = |l: &&&Value| text(l, "decision") != "nothing";
    let mut out = String::new();
    for (day, all) in &days {
        let yes: Vec<_> = all.iter().filter(sent).collect();
        let of = |state: &str| yes.iter().filter(|l| text(l, "state") == state).count();
        let logged = yes.iter().filter(|l| text(l, "decision") == "log").count();
        let what = if logged == yes.len() { "would have been sent" } else if logged == 0 { "sent" } else { "sent, or would have been" };
        out.push_str(&format!("{day}  {} {what}: {} blocked, {} failed, {} finished\n", yes.len(), of("blocked"), of("error"), of("done")));
        for l in &yes {
            out.push_str(&format!("  {}  {}: {}\n", text(l, "time").get(11..16).unwrap_or(""), text(l, "title"), text(l, "body")));
        }
        let mut why: BTreeMap<String, usize> = BTreeMap::new();
        for l in all.iter().filter(|l| !sent(l)) {
            *why.entry(format!("{}, {}", text(l, "state"), text(l, "why"))).or_default() += 1;
        }
        let mut why: Vec<_> = why.into_iter().collect();
        why.sort_by_key(|(w, n)| (std::cmp::Reverse(*n), w.clone()));
        if !why.is_empty() {
            out.push_str(&format!("  not sent: {}\n", why.iter().map(|(w, n)| format!("{n} {w}")).collect::<Vec<_>>().join("; ")));
        }
    }
    Ok(out)
}

// ---- the app ----

/// Where the app is once it is installed.
pub fn app() -> String {
    format!("{}/{APP}", client::dir())
}

/// The app to install: the one that `make install` put beside ph (ph in
/// `bin/`, the app in `share/ph/`), else the one built in this folder. In
/// this order, so that a folder he happens to be in cannot offer another.
pub fn source() -> Option<String> {
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).unwrap_or_default();
    let beside = exe.ancestors().nth(2).map(|d| d.join("share/ph").join(APP).to_string_lossy().into_owned());
    beside.into_iter().chain([BUILT.into()]).find(|a| Path::new(&in_app(a)).exists())
}

/// Whether the app can be built here: this is the repository that this very
/// ph was built in.
pub fn repository() -> bool {
    let here = std::env::current_dir().and_then(std::fs::canonicalize).unwrap_or_default();
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).unwrap_or_default();
    exe.starts_with(here.join("target")) && here.join("helper/bundle.sh").exists()
}

pub fn build() -> Result<(), String> {
    match Command::new("make").arg("helper").status() {
        Ok(s) if s.success() && source().is_some() => Ok(()),
        Ok(_) => Err("make helper did not build the app; it says why above".into()),
        Err(e) => Err(format!("cannot run make helper: {e}")),
    }
}

/// Whether the app is installed, and is the one to install. Signing changes
/// the program, so the sum in Info.plist (bundle.sh) says which it is.
pub fn installed() -> Option<bool> {
    let here = std::fs::read(in_app(&app())).ok()?;
    let Some(from) = source() else { return Some(true) };
    let plist = |app: &str| std::fs::read(format!("{app}/Contents/Info.plist")).ok();
    Some(match plist(&from) {
        Some(p) => plist(&app()) == Some(p),
        None => std::fs::read(in_app(&from)).is_ok_and(|b| b == here),
    })
}

/// An identity in his keychain that can sign.
pub struct Identity {
    id: String,
    pub name: String,
}

/// His Apple Development identity, if there is exactly one, or why not. This
/// only reads names: no key is used, and macOS asks nothing.
pub fn identity() -> Result<Identity, String> {
    let o = Command::new("security").args(["find-identity", "-v", "-p", "codesigning"]).stdin(Stdio::null()).output();
    let text = o.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).map_err(|e| format!("cannot ask your keychain: {e}"))?;
    let mut all: Vec<Identity> = text.lines().filter_map(|l| {
        let (before, name) = l.trim_end().strip_suffix('"')?.split_once('"')?;
        name.starts_with("Apple Development").then(|| Identity { id: before.split_whitespace().last().unwrap_or("").into(), name: name.into() })
    }).collect();
    match all.len() {
        1 => Ok(all.remove(0)),
        0 => Err("your keychain has no Apple Development identity".into()),
        n => Err(format!("your keychain has {n} Apple Development identities, and ph does not choose between them")),
    }
}

/// Whether nobody's name is in the app's signature.
pub fn ad_hoc(app: &str) -> bool {
    let o = Command::new("codesign").args(["-dv", app]).output();
    o.is_ok_and(|o| String::from_utf8_lossy(&o.stderr).contains("Signature=adhoc"))
}

fn sign(app: &str, id: &Identity) -> bool {
    let run = |args: &[&str]| Command::new("codesign").args(args).arg(app).status().is_ok_and(|s| s.success());
    run(&["--force", "--timestamp=none", "-s", &id.id]) && run(&["--verify", "--strict"])
}

/// Copy the app into ph's folder, sign it there if there is an identity to do
/// it with, and have macOS ask him. `stop` ends the wait for his answer.
pub fn install(from: &str, id: Option<&Identity>, stop: fn() -> bool) -> Result<String, String> {
    if !Path::new(&in_app(from)).exists() {
        return Err(format!("there is no app at {from}. In ph's repository, `make helper` builds it"));
    }
    let (dir, app) = (client::dir(), app());
    let tmp = format!("{dir}/.{APP}.new");
    let fail = |e: std::io::Error| format!("cannot write {app}: {e}");
    std::fs::create_dir_all(&dir).map_err(fail)?;
    let copy = || {
        let _ = std::fs::remove_dir_all(&tmp);
        // ditto takes a Mac's signature along; elsewhere there is none.
        let copy: &[&str] = if cfg!(target_os = "macos") { &["/usr/bin/ditto"] } else { &["/bin/cp", "-R"] };
        match Command::new(copy[0]).args(&copy[1..]).args([from, &tmp]).status().map_err(fail)?.success() {
            true => Ok(()),
            false => Err(format!("cannot copy {from}")),
        }
    };
    copy()?;
    if let Some(id) = id {
        if sign(&tmp, id) {
            println!("signed as {}", id.name);
        } else {
            copy()?; // as it was, whatever codesign left
            println!("codesign did not sign it, so it stays signed ad hoc. ph setup --notify --sign tries again.");
        }
    }
    // The build signed it ad hoc, on this Mac or another. Where that does not hold, nobody's
    // name is put in again, which takes no keychain.
    let quiet = |args: &[&str]| Command::new("codesign").args(args).arg(&tmp).output().is_ok_and(|o| o.status.success());
    if !quiet(&["--verify", "--strict"]) && !quiet(&["--force", "--timestamp=none", "-s", "-"]) {
        println!("codesign could not sign the app, not even ad hoc. If macOS refuses it, notifications stay off, and ph works without them.");
    }
    if Path::new(&app).exists() {
        std::fs::remove_dir_all(&app).map_err(fail)?;
    }
    std::fs::rename(&tmp, &app).map_err(fail)?;
    println!("installed {app}");
    let bin = in_app(&app);
    if std::env::var_os("PH_NOTIFY_DRY").is_some() {
        let _ = Command::new(&bin).arg("ask").status();
        return Ok("macOS was not asked: this is a test".into());
    }
    // Started this way once, macOS knows the app from then on: before, it
    // refuses everything from it without a question.
    if !Command::new("/usr/bin/open").args(["-g", "-n", &app, "--args", "ask"]).status().map_err(fail)?.success() {
        return Err(format!("macOS does not start {app}, so notifications stay off. ph works without them"));
    }
    let (until, mut told) = (Instant::now() + ANSWER, false);
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let word = permission(&bin);
        if stop() {
            return Ok("installed. ph no longer waits for your answer to macOS; ph notify says how it stands".into());
        }
        if word.starts_with("allowed") {
            return Ok(format!("macOS says: {word}. `ph notify test` shows one notification"));
        }
        if word == "denied" || Instant::now() > until {
            return Err(format!("macOS says: {word}, so no notification is shown. ph works without them. To have them, open System Settings, Notifications, φactory, switch on Allow notifications, and run this again"));
        }
        if !told {
            told = true;
            println!("{QUESTION}");
        }
    }
}

/// What he sees and has to click, once.
const QUESTION: &str = "
At the top right of your screen macOS now asks: \"φactory\" Notifications. Rest the pointer on
it, and click Allow (or Options, and then Allow). Do not close it with the x: macOS takes
that for a no, and does not ask again.
waiting for your answer, up to 2 minutes...";

/// One notification now, whatever the mode is, that leads to this pane.
fn test() -> Result<String, String> {
    let panes = client::panes();
    let here = client::my_pane();
    let pane = if here.is_empty() { panes.iter().find(|p| p["focused"] == true).map(|p| text(p, "pane").to_string()).unwrap_or_default() } else { here };
    let app = helper(&client::dir());
    let sock = std::path::absolute(client::sock()).map_or(client::sock(), |p| p.to_string_lossy().into_owned());
    let o = Command::new(&app).args(["post", "+test", &pane, &sock, "none", "φactory test", &format!("Click it, or the button: Ghostty comes forward at pane {pane}.")]).envs([(super::SUBTITLE, "(•ᴗ•) hello"), (super::BUTTON, super::GO)]).output();
    match o {
        Ok(o) if o.status.success() => Ok("sent. Go to another tab and click the notification: Ghostty comes forward and this pane is in front.".into()),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().trim_start_matches("phactory-notify: ").into()),
        Err(_) => Err("the app that shows notifications is not installed; ph setup --notify does that".into()),
    }
}

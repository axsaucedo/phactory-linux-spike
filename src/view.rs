// `ph view` and `ph edit`: a file over what is in front, or printed where it is typed. A page of Markdown is
// shown by the plugin `editor`, which comes with ph (shipped/editor). Code, differences and `ph edit` start its
// program here: md-editor, which knows nothing of ph, draws in the pane it is started in and keeps the comments in
// a file. Where no window shows pictures, and for what is no text, it is bat or less. A plugin of the host user's
// that opens a kind of file goes before all of these. Not here: how a page's pictures get to his terminal
// (pictures.rs).
use crate::{client, find, look, notes, plug};
use serde_json::{Value, json};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A longer file opens in less, which is there at once: the editor lays out all of it first, about 1.5 s for this much.
const LONG: u64 = 1 << 20;

/// Where `make install` puts md-editor, in the staging copy's folder for that one.
pub fn editor() -> Option<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let asked = std::env::var_os("PH_EDITOR_BIN").map(PathBuf::from);
    asked.into_iter().chain([PathBuf::from(client::dir()).join("md-editor"), PathBuf::from(home).join(".local/share/ph/md-editor")]).find(|p| p.is_file())
}

/// A program on his PATH, whole: the daemon's may be another.
pub fn have(name: &str) -> Option<String> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file()).map(|p| p.display().to_string())
}

pub fn theme() -> String {
    look::THEME.map(|c| format!("{:02x}{:02x}{:02x}", c.0, c.1, c.2)).join(",")
}

#[derive(Default)]
struct Asked {
    file: String,
    diff: Option<String>,
    line: u32,
    place: &'static str,
    json: bool,
    print: bool,
    all: bool,
}

fn asked(a: &[String], command: &str) -> Result<Asked, String> {
    let mut r = Asked::default();
    let mut it = a.iter();
    while let Some(w) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("{w} needs a value"));
        match w.as_str() {
            "--line" => r.line = value()?.parse().map_err(|_| "--line is a number")?,
            "--split" => r.place = "split",
            "--tab" => r.place = "tab",
            "--full" => r.place = "full",
            "--json" => r.json = true,
            "--diff" if command == "view" => r.diff = Some(value()?),
            "--print" if command == "view" => r.print = true,
            "--all" if command == "view" => r.all = true,
            "-" => {}
            o if o.starts_with("--") => return Err(format!("no option {o}; {}", crate::rows::usage(command))),
            f if r.file.is_empty() => r.file = f.into(),
            f => return Err(format!("one file at a time, and {f} is a second")),
        }
    }
    Ok(r)
}

/// What to do with a file, by its name.
fn is(file: &str, kinds: &[&str]) -> bool {
    Path::new(file).extension().is_some_and(|e| kinds.iter().any(|k| e.eq_ignore_ascii_case(k)))
}

fn markdown(file: &str) -> bool {
    is(file, &["md", "markdown"])
}

/// Whether the editor shows it: text, and not too much of it.
fn fits(file: &str) -> bool {
    std::fs::metadata(file).is_ok_and(|m| m.len() <= LONG) && std::fs::read(file).is_ok_and(|b| std::str::from_utf8(&b).is_ok())
}

pub fn view(a: &[String]) -> Result<String, String> {
    let r = asked(a, "view")?;
    if !r.file.is_empty() && r.diff.is_none() && !Path::new(&r.file).is_file() {
        return Err(format!("no file {}", r.file));
    }
    if r.print {
        return Err(print(&r));
    }
    if r.file.is_empty() && r.diff.is_none() {
        return Err(crate::rows::usage("view"));
    }
    // A plugin of the host user's, or the one that comes with ph. One that asks for a kind of its own hands it back to ph, and is not
    // opened again.
    let theirs = plug::opener(&client::dir(), &r.file).filter(|p| std::env::var("PH_PLUGIN").as_ref() != Ok(&p.name)).map(|p| (p, false));
    let plugin = theirs.or_else(|| plug::ours(&r.file).filter(|_| fits(&r.file) && shows()).map(|p| (p, true)));
    if let Some((p, ours)) = plugin.filter(|_| r.diff.is_none()) {
        let file = std::path::absolute(&r.file).map_err(|e| e.to_string())?;
        let argv = p.argv("view").map_err(|e| format!("the plugin {} opens such files: {e}", p.name))?.into_iter().chain([file.display().to_string()]).collect();
        let notes = notes::begin(&client::dir(), &r.file)?;
        let env = told(&r, &notes)?.into_iter().chain(p.env().into_iter().filter(|_| !ours)).collect();
        return open(&r, argv, notes, env, ours);
    }
    if r.diff.is_none() && is(&r.file, &["html", "htm", "pdf", "png", "jpg", "jpeg", "gif", "webp", "svg", "heic"]) {
        let ok = Command::new("open").arg(&r.file).status().is_ok_and(|s| s.success());
        return match ok {
            true if r.json => Ok(json!({"pane": null, "notes": null}).to_string()),
            true => Ok(format!("opened {} outside of ph, which shows Markdown, code and diffs", r.file)),
            false => Err(format!("open {} failed", r.file)),
        };
    }
    let blind = !shows();
    let Some(editor) = editor().filter(|_| r.diff.is_some() || !markdown(&r.file)).filter(|_| (r.diff.is_some() || fits(&r.file)) && !blind) else {
        let argv = reader(&r)?;
        let said = open(&r, argv, notes::begin(&client::dir(), name(&r))?, Default::default(), false)?;
        // Beside what --json prints, which stays what it is.
        if blind {
            eprintln!("ph: no window that shows pictures is attached, so it is shown as it is written, without comments");
        }
        return Ok(said);
    };
    let changes = r.diff.as_ref().map(|from| diff(from, &r.file)).transpose()?;
    let notes = notes::begin(&client::dir(), name(&r))?;
    let file = match changes {
        Some(text) => {
            let to = notes::diff(&notes);
            std::fs::write(&to, text).map_err(|e| format!("cannot write {}: {e}", to.display())).inspect_err(|_| notes::forget(&notes))?;
            to.display().to_string()
        }
        None => r.file.clone(),
    };
    // Locked: reading never changes the page, and ph edit is for that.
    let mut argv = page(&editor, Some("-M"), &notes, r.line, file);
    if r.diff.is_none() {
        before(&mut argv, &notes, &r.file)?;
    }
    open(&r, argv, notes, Default::default(), true)
}

/// What the program of a plugin knows of the page that it shows: where the comments go and those of before, the line to begin at,
/// the colours, how it is edited, and what runs a block of it. For that the daemon says whether it was the host user's key.
fn told(r: &Asked, notes: &Path) -> Result<[(&'static str, String); 6], String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    notes::remember(notes, Path::new(&r.file)).map_err(|e| format!("cannot find the earlier comments: {e}")).inspect_err(|_| notes::forget(notes))?;
    let path = |p: PathBuf| p.display().to_string();
    let [_, edit] = how_to_edit(&r.file);
    Ok([("VIEW_NOTES", path(notes::draft(notes))), ("VIEW_SENT", path(notes::sent(notes))), ("VIEW_LINE", r.line.to_string()), ("VIEW_THEME", theme()), ("VIEW_EDIT", edit), ("VIEW_RUN", format!("{} run-block", crate::agents::quoted(&me.to_string_lossy())))])
}

/// `ph run-block`, which the editor of a page runs: the commands on its input go into a shell beside the page, where they are
/// seen to run. Only after a key of the host user on that page, which the daemon knows and nobody here (core/comments.rs).
pub fn run_block() -> Result<String, String> {
    let mut block = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut block).map_err(|e| format!("cannot read the commands: {e}"))?;
    if client::plain(&block) != block || block.contains('\t') {
        return Err("not run: there are signs in it that do not show on the page. Copy it and look".into());
    }
    if block.lines().any(|l| l.len() > 1000) {
        return Err("not run: a line of it is too long for a new shell".into());
    }
    let me = client::my_pane();
    let to: Value = serde_json::from_str(&client::ask(json!({"op": "run", "text": block}))?).unwrap_or_default();
    let (at, cwd) = (to["at"].as_str().unwrap_or(""), to["cwd"].as_str().unwrap_or(""));
    let pane = crate::temp::start(&crate::temp::Start { agent: "", name: "", prompt: &block, project: Some(cwd), place: "--right", at, from: &me, no_focus: true })?;
    Ok(format!("it runs in {pane}, beside this page"))
}

pub fn edit(a: &[String]) -> Result<String, String> {
    let r = asked(a, "edit")?;
    if r.file.is_empty() {
        return Err(crate::rows::usage("edit"));
    }
    let file = Path::new(&r.file);
    if !markdown(&r.file) {
        return Err(format!("{} is no Markdown, and only that is edited here; ph view shows it", r.file));
    }
    // A name that is not there yet is a new page.
    if file.exists() && !file.is_file() || file.parent().is_some_and(|d| !d.as_os_str().is_empty() && !d.is_dir()) {
        return Err(format!("no file {}, and none can be made there", r.file));
    }
    let editor = editor().ok_or("md-editor is not beside ph: make install puts it there")?;
    if !shows() {
        return Err("ph edit needs a window that shows pictures, as Ghostty".into());
    }
    let notes = notes::begin(&client::dir(), &r.file)?;
    let mut argv = page(&editor, None, &notes, r.line, r.file.clone());
    before(&mut argv, &notes, &r.file)?;
    open(&r, argv, notes, Default::default(), true)
}

fn name(r: &Asked) -> &str {
    if r.file.is_empty() { "diff" } else { &r.file }
}

fn page(editor: &Path, how: Option<&str>, notes: &Path, line: u32, file: String) -> Vec<String> {
    // A name may begin with a dash or a plus, and the editor has no word that ends its options.
    let file = if file.starts_with(['-', '+']) { format!("./{file}") } else { file };
    let at = (line > 0).then(|| format!("+{line}"));
    [editor.display().to_string()].into_iter().chain(how.map(String::from)).chain(["--theme".into(), theme(), "--notes".into(), notes::draft(notes).display().to_string()]).chain(at).chain([file]).collect()
}

/// What a page that is only to read says to a key that would change it.
pub fn how_to_edit(file: &str) -> [String; 2] {
    ["--edit".into(), format!("ph edit {}", find::short(file))]
}

/// What he said of this page before is on it again.
fn before(argv: &mut Vec<String>, notes: &Path, file: &str) -> Result<(), String> {
    notes::remember(notes, Path::new(file)).map_err(|e| format!("cannot find the earlier comments: {e}")).inspect_err(|_| notes::forget(notes))?;
    let at = argv.len() - 1;
    argv.splice(at..at, ["--sent".into(), notes::sent(notes).display().to_string()]);
    Ok(())
}

/// A pane for it, where he asked for one, and what to say of it.
fn open(r: &Asked, argv: Vec<String>, notes: PathBuf, env: std::collections::BTreeMap<&str, String>, comments: bool) -> Result<String, String> {
    let title = match &r.diff {
        Some(d) => format!("{} since {d}", if r.file.is_empty() { "all files" } else { &r.file }),
        None => r.file.clone(),
    };
    let cwd = std::env::current_dir().map_or(String::new(), |d| d.display().to_string());
    // A link has the whole path, which leaves no room for anything beside it.
    let title = title.strip_prefix(&format!("{cwd}/")).map_or(find::short(&title), String::from);
    let me = client::my_pane();
    // From the daemon, for a click on a link in that pane (core/links.rs).
    let click = std::env::var_os("PH_CLICK").is_some();
    let pane = client::ask(match r.place {
        "split" => json!({"op": "split", "pane": me, "data": client::b64("h"), "cwd": cwd, "argv": argv, "env": env, "notes": notes, "title": title, "click": click}),
        "tab" => json!({"op": "newtab", "cwd": cwd, "argv": argv, "env": env, "notes": notes, "title": title, "click": click}),
        _ => json!({"op": if r.place == "full" { "popup" } else { "page" }, "pane": if r.place == "full" { "" } else { &me }, "cwd": cwd, "size": "90x92", "title": title, "argv": argv, "env": env, "notes": notes, "click": click}),
    })
    .inspect_err(|_| notes::forget(&notes))?;
    if ["split", "tab"].contains(&r.place) {
        // One whose program has ended by now is closed already, and was there all the same.
        let _ = client::ask(json!({"op": "focus", "pane": pane}));
    }
    if r.json {
        return Ok(json!({"pane": pane, "notes": notes}).to_string());
    }
    let what = if comments { "the comments left on it, or \"no notes\"" } else { "\"no notes\", since what shows it here takes none" };
    Ok(format!("{pane}\n{}\nThat file appears when this is closed, with {what}. The session that ran this is told then. To wait for it: ph wait {pane} --state closed", notes.display()))
}

/// Whether a window is there that shows pictures.
fn shows() -> bool {
    let state = client::ask(json!({"op": "state"})).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    state.is_some_and(|s| s["pictures"] == true)
}

/// What shows the log of a run, in a popup the daemon opens itself.
pub fn reading(file: &str) -> Result<Vec<String>, String> {
    reader(&Asked { file: file.into(), ..Default::default() })
}

/// What has changed since a commit, in the one form that the editor finds the files and lines in: git can be told others.
fn diff(from: &str, file: &str) -> Result<Vec<u8>, String> {
    let out = Command::new("git").args(["-c", "core.fsmonitor=false", "--no-pager", "diff", "--no-color", "--no-ext-diff", "--no-textconv", "--src-prefix=a/", "--dst-prefix=b/", from, "--"]).args(Some(file).filter(|f| !f.is_empty())).output();
    match out {
        Ok(o) if o.status.success() && o.stdout.is_empty() => Err(format!("nothing has changed since {from}")),
        // A file in another encoding would keep the whole diff away.
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).into_owned().into_bytes()),
        _ => Err(format!("git diff {from} failed")),
    }
}

/// Where the editor does not go. bat has colours and numbers, less is on every Mac, and `q` leaves both.
fn reader(r: &Asked) -> Result<Vec<String>, String> {
    let less = format!("less -R +{}g", r.line.saturating_sub(10).max(1));
    let bat = have("bat").map(|b| vec![b, "--paging=always".into(), "--style=numbers".into(), format!("--pager={less}")]);
    let Some(from) = &r.diff else {
        let mut argv = bat.unwrap_or_else(|| ["less", "-RN", &format!("+{}g", r.line.saturating_sub(10).max(1))].map(String::from).into());
        if r.line > 0 && argv.len() == 4 {
            argv.extend(["--highlight-line".into(), r.line.to_string()]);
        }
        argv.extend(["--".into(), r.file.clone()]);
        return Ok(argv);
    };
    diff(from, &r.file)?;
    let show = bat.map_or(vec!["less".into(), "-R".into()], |b| [b, vec!["-l".into(), "diff".into()]].concat());
    // The words go in as they are, after the script. No program that the settings of the repository name is run for a diff.
    let script = r#"f=$1; r=$2; shift 2; git -c core.fsmonitor=false --no-pager diff --no-color --no-ext-diff --no-textconv "$r" -- ${f:+"$f"} | "$@""#;
    Ok(["/bin/sh", "-c", script, "sh", &r.file, from].map(String::from).into_iter().chain(show).collect())
}

/// Into the output here, with no pane and no daemon. Returns only if that failed.
fn print(r: &Asked) -> String {
    if r.diff.is_some() {
        return "--print is for a file".into();
    }
    let mut c = match editor().filter(|_| r.file.is_empty() || markdown(&r.file)) {
        Some(v) => {
            let mut c = Command::new(v);
            c.args(["--print", "--theme", &theme()]).args(r.all.then_some("--all"));
            c
        }
        None => {
            let mut c = Command::new(have("bat").unwrap_or("cat".into()));
            c.args(have("bat").map(|_| "--paging=never"));
            c
        }
    };
    format!("cannot start it: {}", c.args(Some(&r.file).filter(|f| !f.is_empty())).exec())
}

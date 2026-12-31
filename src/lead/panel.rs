// The page of its tasks on the right half of the phantom's tab: `ph phantom-panel` in a pane of its own, which shows tasks.md with
// the editor of `ph view` and follows it. It is locked there: the phantom writes that file. The daemon opens that pane and keeps it open (core/lead.rs). The notes he leaves there are in
// a file of the phantom's, which the hook that waits behind its turns looks at (wait.rs), so they arrive while the page is open.
// With `ph set panel=floor` the Phactory Floor that came with ph stands there in place of the page, and with `panel=COMMAND` a program of
// his. It writes into that file.
// Not here: the page itself, which is the editor's.
use super::dir;
use crate::{client, notes, plug, view};
use serde_json::json;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::Duration;

fn file() -> String {
    format!("{}/page-comments.txt", dir())
}

/// The command of the program that he has there in place of the page of its tasks. Of `floor` it is the whole path of the one that came
/// with ph, and the bare name if none did.
pub fn other() -> Option<String> {
    let settings = super::wait::settings();
    let said = settings["panel"].as_str().filter(|p| !p.is_empty() && *p != "off")?;
    Some(if said == "floor" { plug::floor().ok() } else { None }.unwrap_or(said.into()))
}

/// Runs the editor in this pane, or that program. After a restart it is there before his window is, and the editor needs to know that pictures
/// are shown: so it waits for that. What keeps the page away stands in its place, and never nothing.
pub fn show() -> i32 {
    let (other, editor) = (other(), view::editor());
    let missing = match other.as_deref() {
        Some("floor") => plug::floor().err(),
        None if editor.is_none() => Some("The page of the phantom's tasks needs md-editor, which is not beside ph: make install puts it there.".into()),
        _ => None,
    };
    if let Some(why) = missing {
        println!("{why}\nAny line closes this.");
        let _ = std::io::stdin().read_line(&mut String::new());
        return 0;
    }
    // It may have been taken away since the phantom opened.
    let _ = crate::lead::notes();
    super::wait::clear_had();
    let mut blind = 0;
    loop {
        let state = client::ask(json!({"op": "state"})).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).unwrap_or_default();
        if state["pictures"] == true {
            break;
        }
        blind += state["clients"].as_i64().is_some_and(|n| n > 0) as u32;
        if blind == 3 {
            println!("What stands beside the phantom comes here in a window that shows pictures, as Ghostty does.\nph set panel=off takes this away.");
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    let map = super::wait::settings()["map"].as_str().map(String::from);
    if let Some(command) = other {
        let me = std::env::current_exe().unwrap_or_default();
        let e = Command::new("/bin/sh").args(["-c", &command]).envs([("PH_BIN", me.display().to_string()), ("PH_SOCK", client::sock()), ("PH_PANE", client::my_pane()), ("PH_THEME", view::theme()), ("PH_GRAPH", map.unwrap_or_default()), ("PH_NOTES", file()), ("PH_ASKS", format!("{}/asks.json", dir())), ("PH_ANSWERS", format!("{}/answers.json", dir()))]).current_dir(dir()).exec();
        eprintln!("ph: cannot start {command}: {e}");
        return 1;
    }
    let e = Command::new(editor.unwrap_or_default()).args(view::how_to_edit(&format!("{}/tasks.md", dir()))).args(["-M", "--theme", &view::theme(), "--notes", &file()]).args(map.iter().flat_map(|m| ["--tab", m.as_str()])).arg("tasks.md").current_dir(dir()).exec();
    eprintln!("ph: cannot start md-editor: {e}");
    1
}

/// `ph floor [--id ID]`, which the program there runs with an answer of the host user on its input. Whether it was they who typed it the
/// daemon says, and nobody here.
pub fn send(args: &[String]) -> Result<String, String> {
    let id = match args {
        [] => "",
        [o, id] if o == "--id" && !id.is_empty() => id,
        _ => return Err("it is ph floor [--id ID], with the answer on its input; nothing was sent".into()),
    };
    let text = std::io::read_to_string(std::io::stdin()).map_err(|e| format!("cannot read the answer: {e}"))?;
    client::ask(json!({"op": "floor", "text": text, "id": id}))
}

/// The comments that are in the file, each with its lines. The editor writes all of them anew each time, in the order of the page.
fn all() -> Vec<String> {
    notes::each(&std::fs::read_to_string(file()).unwrap_or_default())
}

/// The file and line that a comment is on, his words, and the text that it is about.
fn parts(c: &str) -> (&str, String, &str) {
    let (says, about) = c.find("\n    > ").map_or((c, ""), |i| c.split_at(i));
    let (page, words) = says.split_once(": ").unwrap_or(("", says));
    (page, format!("{} {words}", page.rsplit_once(':').map_or("", |p| p.0)), about)
}

/// Those that the phantom has not had. The page moves under them as it is written anew, so one with the same words counts as
/// had if the line or the text it is about is the same too. If in doubt it comes a second time, and none is lost. A program that
/// only adds to the file moves nothing: there two that say "yes" to two things are two.
fn fresh(now: &[String], had: &[String]) -> Vec<String> {
    let (mut new, mut had) = (now.to_vec(), had.to_vec());
    let close: fn(&str, &str) -> bool = |a, b| {
        let (a, b) = (parts(a), parts(b));
        a.1 == b.1 && (a.0 == b.0 || a.2 == b.2)
    };
    let same: [fn(&str, &str) -> bool; 2] = [|a, b| a == b, close];
    for same in &same[..if other().is_some() { 1 } else { 2 }] {
        // Each had one stands for one that is there, or a second "yes" would go for the first.
        new.retain(|c| had.iter().position(|h| same(h, c)).map(|i| had.remove(i)).is_none());
    }
    new
}

/// The new ones, which the phantom then has had. Not one that he is still writing.
pub fn untold(had: &mut Vec<String>) -> Option<Vec<String>> {
    let now: Vec<String> = all().into_iter().filter(|c| !c.lines().next().is_some_and(notes::unfinished)).collect();
    let new = fresh(&now, had);
    *had = now;
    (!new.is_empty()).then_some(new)
}

/// Leave only those in the file that the phantom has not had.
pub fn take_out(had: &mut Vec<String>) {
    // Whole or not at all, or a stop in the middle would lose those that it has not had.
    let tmp = format!("{}.tmp", file());
    if let Err(e) = std::fs::write(&tmp, fresh(&all(), had).concat()).and_then(|()| std::fs::rename(&tmp, file())) {
        eprintln!("ph: cannot write {}: {e}", file());
    }
    had.clear();
}

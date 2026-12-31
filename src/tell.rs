// `ph tell`: one message for the agents in several panes. The typing is the daemon's
// (core/tell.rs), and so is all about a yes in the owner's name (--yes): who may say it, the
// line of the mandate it stands on, and the ledger.
use crate::client;
use crate::rows;
use serde_json::{Value, json};

pub fn tell(a: &[String]) -> i32 {
    let as_json = a.iter().any(|w| w == "--json");
    let mut words: Vec<&String> = a.iter().filter(|w| *w != "--json").collect();
    let yes = words.iter().position(|w| *w == "--yes").map(|i| words.drain(i..words.len().min(i + 2)).nth(1).map_or("", |l| l.as_str()));
    let Some((text, panes)) = words.split_last().filter(|w| !w.1.is_empty() && !w.0.trim().is_empty()) else {
        eprintln!("ph: {}", rows::usage("tell"));
        return 1;
    };
    // All of them are looked at before the first gets it.
    let panes: Vec<String> = panes.iter().map(|p| client::pane(p)).collect();
    let wrong = match yes {
        Some(_) if panes.len() > 1 => "a yes is for one pane, the one that asked",
        // To the daemon an empty line is no yes.
        Some("") => "the mandate has no line \"\"",
        _ => "",
    };
    if !wrong.is_empty() {
        eprintln!("ph: {wrong}; nothing was sent");
        return 1;
    }
    // Said at the end: whoever reads it may have stopped, which ends ph, and the others are to get it too.
    let (mut all, mut said, mut errors) = (Vec::new(), String::new(), String::new());
    // To all of them at once, since each takes the pause before its Enter and its agent's time to begin.
    let ask = |pane: &String| client::ask(json!({"op": "tell", "pane": pane, "text": text, "yes": yes.unwrap_or("")}));
    let answers: Vec<_> = std::thread::scope(|s| {
        let asked: Vec<_> = panes.iter().map(|p| s.spawn(|| ask(p))).collect();
        asked.into_iter().map(|a| a.join().unwrap_or_else(|_| Err("ph failed".into()))).collect()
    });
    for (pane, answer) in panes.into_iter().zip(answers) {
        let (answer, why) = match answer {
            Ok(answer) => (answer, String::new()),
            Err(why) => (String::new(), why),
        };
        if !why.is_empty() {
            // One that the daemon refused says that itself.
            errors += &if why.ends_with("; nothing was sent") { format!("ph: {why}\n") } else { format!("ph: {pane} did not get it: {why}\n") };
        } else {
            said += &format!("{pane} {answer}\n");
        }
        all.push(json!({"pane": pane, "answer": answer, "why": why}));
    }
    eprint!("{errors}");
    if as_json {
        println!("{}", Value::Array(all));
    } else {
        print!("{said}");
    }
    !errors.is_empty() as i32
}

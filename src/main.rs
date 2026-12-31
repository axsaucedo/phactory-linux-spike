// ph: the phactory multiplexer. One daemon owns every pane; `ph` attaches to
// it, and the other commands are thin clients of its socket.
mod added;
mod agents;
mod apply;
mod auto;
mod client;
mod clock;
mod copy;
mod core;
mod disk;
mod draw;
mod ended;
mod find;
mod fx;
mod heavy;
mod index;
mod input;
mod layout;
mod lead;
mod look;
mod marks;
mod notes;
mod notify;
mod pictures;
mod permit;
mod plug;
mod proc;
mod proto;
mod pty;
mod quick;
mod rows;
mod screen;
mod server;
mod setup;
mod state;
mod stream;
#[cfg(feature = "forks")]
mod tape;
mod tell;
mod temp;
mod told;
mod view;
mod vt;
mod waiting;

use serde_json::{Value, json};

/// Round the commands (rows::COMMANDS) in `ph help`.
const HELP: [&str; 2] = [
    "φactory (ph): tabs and panes for agents, in your terminal.
ph help COMMAND is one in full: all its forms and options, and what it prints.",
    "Panes are named p1, p2, ... (a bare number works too). Inside a pane,
PH_PANE is its own name. Keys: C-a is the prefix; C-a d detaches.
A command that fails says why on one line, and exits with 1 or 2.
State lives in ~/.ph (PH_DIR); the socket is ~/.ph/ph.sock (PH_SOCK).
ph --dev opens the staging copy (make dev-reinstall), which lives in ~/.ph-dev;
ph --dev COMMAND ... is that command for it.",
];

/// The staging copy: `ph --dev` is the build that `make dev-reinstall` put beside
/// ph as `ph-dev`, on a folder of its own, so it runs next to the real one and
/// can be broken freely. A `ph` typed in one of its panes means that build too,
/// and `ph-dev` never means the real folder.
fn dev(a: &mut Vec<String>) {
    let asked = a.first().is_some_and(|x| x == "--dev");
    if asked {
        a.remove(0);
        if a.is_empty() {
            a.push("dev-window".into());
        }
    }
    let Ok(me) = std::env::current_exe() else { return };
    let mine = me.file_name().is_some_and(|n| n == "ph-dev");
    if !asked && !mine && !client::staging() {
        return;
    }
    // A socket named for the real one would win over the folder.
    if asked || !client::staging() {
        // SAFETY: nothing else runs yet.
        unsafe { std::env::remove_var("PH_SOCK") };
    }
    if !client::staging() {
        // SAFETY: as above.
        unsafe { std::env::set_var("PH_DIR", format!("{}/.ph-dev", std::env::var("HOME").unwrap_or_default())) };
    }
    if mine {
        return;
    }
    use std::os::unix::process::CommandExt;
    let e = std::process::Command::new(me.with_file_name("ph-dev")).args(a.iter()).exec();
    eprintln!("ph: no ph-dev beside ph ({e}); make dev-reinstall builds it");
    std::process::exit(1);
}

/// `ph --dev` with nothing after it: a Ghostty of its own, with his config and
/// after it the file that `ph setup --shader` wrote for the staging copy, which
/// has the staging shader and starts the staging copy. That file is named on the
/// command line and not in another file: Ghostty reads the files that a config
/// names in the order it finds them, so it comes after the real `ghostty.conf`.
/// With PH_DEV_DRY it only says what it would run.
fn dev_window() -> i32 {
    let conf = format!("{}/ghostty.conf", client::dir());
    if !std::path::Path::new(&conf).exists() {
        return fail(&format!("no {conf}; make dev-reinstall writes it"));
    }
    let args = ["-n", "-a", "Ghostty", "--args", &format!("--config-file={conf}")];
    if std::env::var_os("PH_DEV_DRY").is_some() {
        println!("open {}", args.join(" "));
        return 0;
    }
    // From here, and not from the window, which has no PATH of his.
    if let Err(e) = client::ensure_daemon() {
        return fail(&e);
    }
    let mut open = std::process::Command::new("open");
    for (k, _) in std::env::vars_os().filter(|(k, _)| k.to_str().is_some_and(|k| k.starts_with("PH_") || k.starts_with("TMUX"))) {
        open.env_remove(k);
    }
    match open.args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => fail(&format!("cannot run open: {e}")),
    }
}

/// Whoever reads what ph prints may stop early (`ph ls | head`): then ph ends without a
/// word, in place of the panic of println!. Not by SIGPIPE, which would also end it when
/// the daemon or fzf closes on it, and those are errors to say or to pass over.
fn end_with_the_reader() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        if let Some(t) = i.payload_as_str().filter(|t| t.contains("Broken pipe")) {
            // What goes to stderr says that something failed.
            for (what, code) in [("failed printing to stdout", 0), ("failed printing to stderr", 1)] {
                if t.starts_with(what) {
                    std::process::exit(code);
                }
            }
        }
        usual(i);
    }));
}

/// Public for the program that is ph and the test tools in one (tools/fast).
pub fn main() {
    end_with_the_reader();
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    dev(&mut a);
    let at = a.first().is_some_and(|w| w.trim_start_matches('-') == "help") as usize;
    if let Some(w) = a.get_mut(at) {
        *w = rows::long(w).into();
    }
    let arg = |i: usize| a.get(i).cloned().unwrap_or_default();
    let flag = |f: &str| a.iter().any(|x| x == f);
    if ["look", "set"].contains(&arg(0).as_str()) {
        client::mend_palette();
    }
    // What is not in the table of commands is not run, so none can be added
    // without it, and with it `ph help` and the skill have it.
    let name = arg(0).trim_start_matches('-').to_string();
    let documented = rows::COMMANDS.iter().any(|c| c.name() == name);
    if !name.is_empty() && !plug::owned(&name) && arg(0) != "-h" {
        if let Ok(p) = plug::read(&client::dir(), &arg(0)) {
            fail_exit(&p.run(&a[1..]));
        }
        eprintln!("ph: unknown command {:?}; ph help lists them", arg(0));
        std::process::exit(2);
    }
    if documented && ["--help", "-h"].contains(&arg(1).as_str()) {
        print!("{}", rows::keyed(&rows::help(&name), client::leader()));
        std::process::exit(0);
    }
    if let Some((words, options)) = takes(&name) {
        let (given, more): (Vec<_>, Vec<_>) = a[1..].iter().partition(|w| !w.starts_with("--"));
        if let Some(o) = more.into_iter().find(|o| !options.contains(&o.as_str())) {
            fail_exit(&format!("unknown option {o}; {}", rows::usage(&name)));
        }
        if let Some(w) = given.get(words) {
            fail_exit(&format!("{w:?} is one word too many; {}", rows::usage(&name)));
        }
    }
    let json = flag("--json");
    let me = client::my_pane();
    let wrong = || fail(&rows::usage(&name));
    let quiet = |r: Value| done(call(r), false, |_| String::new());
    let code = match arg(0).as_str() {
        "daemon" => {
            let restore = a.iter().skip(3).any(|x| x == "restore");
            server::run(server::Args { sock: arg(1), state: arg(2), log: a.get(3).filter(|l| *l != "restore").cloned().unwrap_or_default(), restore })
        }
        "do" => {
            println!("{}", client::raw(&arg(1), &arg(2)));
            0
        }
        "screen-text" => match (arg(1).parse(), arg(2).parse()) {
            (Ok(cols), Ok(rows)) if arg(3) == "follow" => screen::follow(cols, rows, std::io::stdin().lock(), std::io::stdout().lock()).map_or_else(|e| fail(&e), |_| 0),
            (Ok(cols), Ok(rows)) => match screen::replay(cols, rows, std::io::stdin()) {
                Ok(d) => {
                    println!("{d}");
                    0
                }
                Err(e) => fail(&e),
            },
            _ => fail("usage: ph screen-text COLS ROWS [follow] < bytes"),
        },
        "" | "attach" => {
            let pane = a.get(1).map(|p| client::pane(p));
            // The window in one of its own panes would draw itself, smaller each time.
            if pane.is_none() && !me.is_empty() && std::env::var_os("PH_SOCK").is_some() && client::panes().iter().any(|p| p["pane"] == me.as_str()) {
                fail_exit(&format!("this is pane {me} of ph already; ph help lists what can be done from here, and env -u PH_PANE ph opens the window all the same"));
            }
            match client::ensure_daemon() {
                Ok(()) if pane.is_some() => client::attach(pane.as_deref(), |_| None),
                Ok(()) => {
                    setup::renew_shader();
                    client::attach(None, setup::hint)
                }
                Err(e) => fail(&e),
            }
        }
        "ls" if flag("--screens") => say(Ok(lead::screens())),
        "ls" => ls(json),
        "waiting" => say(waiting::command(&a[1..], json, panes)),
        "new" => {
            // Our own options end at the first word that is not one of them,
            // or at --. The rest is the program's, whatever it looks like.
            let mut rest = a[1..].iter().peekable();
            let mut env = serde_json::Map::new();
            let (mut dir, mut name, mut about, mut level, mut as_json, mut split, mut at, mut no_focus, mut hidden) = (".".to_string(), String::new(), String::new(), String::new(), false, "", me.clone(), false, false);
            while let Some(o) = rest.next_if(|o| matches!(o.as_str(), "-c" | "-n" | "--about" | "--level" | "--env" | "--json" | "--no-focus" | "--hidden" | "--right" | "--below" | "--")) {
                match o.as_str() {
                    "--" => break,
                    "--json" => as_json = true,
                    "--no-focus" => no_focus = true,
                    "--hidden" => hidden = true,
                    "--right" | "--below" => {
                        split = if o == "--right" { "h" } else { "v" };
                        at = rest.next_if(|w| client::is_pane(w)).map_or(at, |p| client::pane(p));
                    }
                    _ => match rest.next() {
                        Some(v) if o == "-c" => dir = v.clone(),
                        Some(v) if o == "--about" => about = v.clone(),
                        Some(v) if o == "--level" => level = v.clone(),
                        Some(v) if o == "--env" => env.extend([variable(v)]),
                        Some(v) => name = v.clone(),
                        None => fail_exit(&format!("{o} needs a value")),
                    },
                }
            }
            let cwd = folder(&dir);
            let (op, at) = if split.is_empty() { ("newtab", "") } else { ("split", at.as_str()) };
            let run: Vec<&String> = rest.collect();
            if !me.is_empty() && let Some(why) = told::without_ours(&run) {
                eprintln!("ph: {why}");
            }
            let r = call(json!({"op": op, "pane": at, "data": client::b64(split), "cwd": cwd, "name": name, "about": about, "level": level, "argv": run, "parent": me, "no_focus": no_focus || hidden, "env": env}));
            opened(r.and_then(|v| if hidden && v["ok"] == true { call(json!({"op": "hide", "panes": [v["text"]]})).map(|h| if h["ok"] == true { v } else { h }) } else { Ok(v) }), as_json)
        }
        "apply" if a.len() > 1 => say(apply::apply(&a[1..])),
        "popup" => {
            let mut rest = a[1..].iter().peekable();
            let mut r = json!({"op": "popup", "cwd": ""});
            let (mut dir, mut as_json, mut env) = (".".to_string(), false, serde_json::Map::new());
            while let Some(o) = rest.next_if(|o| matches!(o.as_str(), "-c" | "--env" | "--size" | "--at" | "--title" | "--json" | "--")) {
                match o.as_str() {
                    "--" => break,
                    "--json" => as_json = true,
                    _ => match rest.next() {
                        Some(v) if o == "-c" => dir = v.clone(),
                        Some(v) if o == "--env" => env.extend([variable(v)]),
                        Some(v) => r[&o[2..]] = json!(v),
                        None => fail_exit(&format!("{o} needs a value")),
                    },
                }
            }
            r["cwd"] = json!(folder(&dir));
            (r["argv"], r["env"]) = (json!(rest.collect::<Vec<_>>()), json!(env));
            opened(call(r), as_json)
        }
        "about" if a.len() > 1 => {
            let (pane, text) = if a.len() > 2 && client::is_pane(&a[1]) { (client::pane(&a[1]), &a[2..]) } else { (me, &a[1..]) };
            if pane.is_empty() {
                fail_exit("not in a pane of ph, so say which one: ph about <pane> TEXT");
            }
            quiet(json!({"op": "about", "pane": pane, "text": text.join(" ")}))
        }
        "level" if a.len() == 3 || a.len() == 5 && a[3] == "--under" => {
            let panes: Vec<String> = arg(1).split(',').map(client::pane).collect();
            say(client::ask(json!({"op": "level", "panes": panes, "level": a[2], "under": a.get(4).map(|p| client::pane(p)).unwrap_or_default()})))
        }
        "send" if a.len() > 2 => {
            let (mut words, mut keys) = (Vec::new(), Vec::new());
            let mut rest = a[2..].iter();
            // After -- it is all text, as it stands.
            if arg(2) == "--" {
                words.extend(rest.by_ref().skip(1).map(String::as_str));
            }
            while let Some(w) = rest.next() {
                match w.as_str() {
                    "--enter" => keys.push(("key", "Enter")),
                    "--key" => match rest.next() {
                        // Before anything is typed.
                        Some(k) if input::named_key(k).is_none() => fail_exit(&format!("no key {k:?}; ph send --help says how they are written")),
                        Some(k) => keys.push(("key", k)),
                        None => fail_exit("--key needs a value"),
                    },
                    w => words.push(w),
                }
            }
            let words = words.join(" ");
            let text = Some(("send", words.as_str())).filter(|t| !t.1.is_empty());
            let to = |pane: String| text.into_iter().chain(keys.clone()).map(|(op, d)| quiet(json!({"op": op, "pane": pane, "data": client::b64(d)}))).find(|c| *c != 0).unwrap_or(0);
            // Between commas, since every word after the first is text.
            arg(1).split(',').map(client::pane).collect::<Vec<_>>().into_iter().map(to).max().unwrap_or(0)
        }
        "tell" if a.len() > 2 => tell::tell(&a[1..]),
        "read" if a.len() > 1 => match a[1..].iter().filter(|w| !w.starts_with("--")).map(|p| client::pane(p)).collect::<Vec<_>>().as_slice() {
            [] => wrong(),
            [p] => told(client::ask(json!({"op": "read", "pane": p, "history": flag("--history")})), json, "text"),
            all if (1..all.len()).any(|i| all[..i].contains(&all[i])) => fail(&format!("a pane named twice is one word too many; {}", rows::usage("read"))),
            // All that can be read is, and what can't is said.
            all => {
                let (read, not): (Vec<_>, Vec<_>) = all.iter().map(|p| (p, client::ask(json!({"op": "read", "pane": p, "history": flag("--history")})))).partition(|r| r.1.is_ok());
                let read = read.into_iter().map(|(p, t)| (p, t.unwrap_or_default()));
                if json {
                    println!("{}", read.map(|(p, t)| json!({"pane": p, "text": t})).collect::<Value>());
                } else {
                    read.for_each(|(p, t)| println!("--- {p}\n{}", t.trim_end_matches('\n')));
                }
                not.into_iter().filter_map(|r| r.1.err()).map(|e| fail(&e)).max().unwrap_or(0)
            }
        },
        "needs" if a.len() > 1 => match (me.is_empty(), a[1..].join(" ")) {
            (true, _) => fail("ph needs is for a session in a pane of ph, and this is none"),
            (_, reason) if reason.trim().is_empty() => wrong(),
            (_, reason) if reason == "--done" => quiet(json!({"op": "needs", "pane": me})),
            _ => {
                let (mut why, mut yes, mut no) = (Vec::new(), String::new(), String::new());
                let mut words = a[1..].iter();
                while let Some(w) = words.next() {
                    match w.as_str() {
                        "--yes" => yes = words.next().cloned().unwrap_or_default(),
                        "--no" => no = words.next().cloned().unwrap_or_default(),
                        _ => why.push(w.as_str()),
                    }
                }
                let why = client::one_line(why.join(" ").trim());
                if why.is_empty() { wrong() } else { quiet(json!({"op": "needs", "pane": me, "text": why, "yes": client::one_line(&yes), "no": client::one_line(&no)})) }
            }
        },
        "done" if !a[1..].join(" ").trim().is_empty() => match me.is_empty() {
            true => fail("ph done is for a session in a pane of ph, and this is none"),
            _ => {
                let at = a.iter().position(|w| w == "--try").unwrap_or(a.len());
                let (proof, to_try) = (client::one_line(a[1..at].join(" ").trim()), client::one_line(a[a.len().min(at + 1)..].join(" ").trim()));
                // The commit that whoever tries it has before them.
                let git = |_| std::process::Command::new("git").args(["describe", "--always", "--exclude=*", "--dirty= and what is not committed"]).stderr(std::process::Stdio::null()).output().ok();
                let head = Some(()).filter(|_| !to_try.is_empty()).and_then(git).filter(|o| o.status.success()).map(|o| format!(" (at {})", String::from_utf8_lossy(&o.stdout).trim())).unwrap_or_default();
                match (proof.is_empty(), at < a.len(), to_try.is_empty()) {
                    (true, ..) | (_, true, true) => wrong(),
                    (_, true, _) => quiet(json!({"op": "done", "pane": me, "text": proof, "argv": [to_try + &head]})),
                    _ => quiet(json!({"op": "done", "pane": me, "text": proof})),
                }
            }
        },
        "tried" if a.len() > 2 => {
            let bad = arg(2) == "--wrong";
            match a[2 + bad as usize..].join(" ").trim() {
                "" => wrong(),
                came => quiet(json!({"op": "tried", "pane": client::pane(&arg(1)), "all": bad, "text": client::one_line(came)})),
            }
        }
        "then" if a.len() > 1 => match me.is_empty() {
            true => fail("ph then is for a session in a pane of ph, which is told the text after the next restart, and this is none"),
            _ => quiet(json!({"op": "then", "pane": me, "text": client::one_line(a[1..].join(" ").trim())})),
        },
        "copied" => told(client::ask(json!({"op": "get-buffer"})).and_then(|t| if t.is_empty() { Err("nothing was copied in ph yet".into()) } else { Ok(t) }), json, "text"),
        "wait" if a.len() > 1 => wait(&a[1..]),
        "find" => find::find(&a[1..]),
        // The words of `ph find` are never the names of panes.
        "hide" | "show" if a.len() > 1 && (arg(0) == "hide" || a[1..].iter().all(|w| !w.starts_with('-') && client::is_pane(w))) => quiet(json!({"op": arg(0), "panes": a[1..].iter().map(|p| client::pane(p)).collect::<Vec<_>>()})),
        "show" if a.len() > 1 => say(find::show(&a[1..])),
        "open" if a.len() > 1 => told(find::open(&without_json(&a[1..])), json, "pane"),
        "finder" => find::finder(&a[1..], ""),
        "keys" if json => {
            let leader = client::leader();
            let said = |key: &str, does: &str, command: &str| json!({"key": rows::keyed(key, leader), "does": rows::keyed(does, leader), "command": rows::keyed(command, leader)});
            let plugins = plug::keys(&client::dir()).into_iter().map(|(key, does)| said(&key, &does, &format!("ph press {key}")));
            println!("{}", Value::Array(rows::KEYS.iter().map(|k| said(k.key, k.does, k.command)).chain(plugins).collect()));
            0
        }
        "keys" if !arg(1).contains('=') => find::finder(&a[1..], "?"),
        "phantom" if arg(1) == "log" => say(lead::log::print(&a[2..])),
        "files" if a.len() > 1 => say(files(&client::pane(&arg(1)), &arg(2))),
        // The page of ph set backup=, which that opens.
        "phantom" if arg(1) == "yes" => say(lead::keep::page(&arg(2))),
        "phantom" if arg(1) == "restore" => say(lead::keep::restore(a[2..].join(" ").trim())),
        "phantom" if a.len() < 2 => told(client::ask(json!({"op": "phantom"})), false, ""),
        "awake" => told(client::ask(json!({"op": "awake", "text": a[1..].join(" ")})), false, ""),
        "heavy" if a.len() > 1 => heavy::heavy(&a[1..]).unwrap_or_else(|e| fail(&e)),
        "move-to" => say(find::move_to(&a[1..])),
        "project" => find::project(&a[1..]),
        "quick" => match quick::quick(&a[1..]) {
            Ok((pane, _)) if pane.is_empty() => 0,
            Ok((pane, json)) => told(Ok(pane), json, "pane"),
            Err(e) => fail(&e),
        },
        "hook" => client::hook(arg(1) == "--hold"),
        "index" => say(find::index()),
        "move" => match direction(&arg(1)) {
            Some(d) => quiet(json!({"op": "move-focus", "pane": a.get(2).map_or(me, |p| client::pane(p)), "dir": d})),
            None => wrong(),
        },
        "focus" if a.len() > 1 => {
            let ask = |r: Value| client::ask(r);
            let to = match (arg(1).as_str(), arg(2).as_str()) {
                ("--waiting", _) => ask(json!({"op": "next-needy"})).and_then(|p| if p.is_empty() { Err("no other pane is waiting".into()) } else { Ok(p) }),
                ("--tab", "next") => ask(json!({"op": "tab", "b": 1})),
                ("--tab", "previous") => ask(json!({"op": "tab", "b": -1})),
                ("--tab", t) => match tab(t) {
                    Some(n) if n > 0 => ask(json!({"op": "tab", "a": n})),
                    _ => std::process::exit(wrong()),
                },
                (p, _) => ask(json!({"op": "focus", "pane": client::pane(p)})).map(|_| client::pane(p)),
            };
            told(to, json, "pane")
        }
        "zoom" if a.len() > 1 => quiet(json!({"op": "zoom", "pane": client::pane(&arg(1)), "state": if flag("--off") { "off" } else if flag("--full") { "full" } else { "on" }})),
        "resize" => match (direction(&arg(2)), a.get(3).map_or(Ok(5), |n| n.parse::<u16>())) {
            (Some(d), Ok(n)) => quiet(json!({"op": "resize-pane", "pane": client::pane(&arg(1)), "data": client::b64(d), "a": n})),
            _ => wrong(),
        },
        "swap-pane" if a.len() > 1 => quiet(json!({"op": "swap-pane", "pane": client::pane(&arg(1)), "dir": if flag("--back") { "back" } else { "" }})),
        "move-pane" if a.len() > 1 => match a[2..].iter().find(|w| !w.starts_with("--")).map_or(Some(0), |t| tab(t)) {
            Some(tab) => told(client::ask(json!({"op": "move-pane", "pane": client::pane(&arg(1)), "tab": tab, "dir": if flag("--below") { "v" } else { "h" }})), json, "tab"),
            None => wrong(),
        },
        "move-tab" => match (tab(&arg(1)), tab(&arg(2))) {
            (Some(tab), Some(to)) => quiet(json!({"op": "move-tab", "tab": tab, "to": to})),
            _ => wrong(),
        },
        "layout" => match tab(&arg(1)) {
            Some(tab) => told(client::ask(json!({"op": "layout", "tab": tab, "text": without_json(&a[2..]).join(" ")})), json, "layout"),
            None => wrong(),
        },
        "close-tab" => match tab(&arg(1)) {
            Some(tab) => quiet(json!({"op": "kill-tab", "tab": tab})),
            None => wrong(),
        },
        "plugins" if arg(1) == "restart" && (a.len() != 3 || arg(2).is_empty()) => wrong(),
        "plugins" if arg(1) == "restart" => say(client::ask(json!({"op": "plugins", "name": arg(2)}))),
        "plugins" if arg(1) == "test" && (a.len() != 3 || arg(2).is_empty()) => wrong(),
        "plugins" if arg(1) == "test" => say(plug::test(&arg(2))),
        "plugins" if ["add", "remove", "check"].contains(&arg(1).as_str()) && arg(2).is_empty() || arg(1) == "remove" && a.len() > 3 || arg(1) == "update" && a.len() > 3 || ["add", "check"].contains(&arg(1).as_str()) && a.len() > 4 => wrong(),
        "plugins" if arg(1) == "find" => say(Ok(added::find(&a[2..]))),
        "plugins" if arg(1) == "check" => say(added::check(&arg(2), &arg(3))),
        "plugins" if arg(1) == "add" => say(added::add(&arg(2), &arg(3))),
        "plugins" if arg(1) == "update" => say(added::update(&arg(2))),
        "plugins" if arg(1) == "remove" => say(added::remove(&arg(2))),
        // The page of the two before it, which they open.
        "plugins" if arg(1) == "yes" => say(added::page(&arg(2), &arg(3))),
        "plugins" => say(Ok(plug::list(json))),
        "press" if a.len() > 1 => quiet(json!({"op": "press", "data": client::b64(&a[1..].join(" "))})),
        "rename-tab" if a.len() > 1 => match tab(&arg(1)) {
            Some(tab) => done(call(json!({"op": "rename-tab", "tab": tab, "name": a[2..].join(" ")})), false, |_| String::new()),
            None => wrong(),
        },
        "dev-window" if client::staging() => dev_window(),
        "shader-note" => setup::shader_note(),
        "setup" => setup::main(&a[1..]),
        "told" => {
            told::print(&arg(1));
            0
        }
        "remind" => {
            told::remind(&arg(1));
            0
        }
        "phantom-open" => lead::open().map_or_else(|e| fail(&e), |_| 0),
        "phantom-run" => lead::run(),
        "phantom-panel" => lead::panel::show(),
        "run-block" => say(view::run_block()),
        "floor" => say(lead::panel::send(&a[1..])),
        "phantom-wait" => lead::wait::hook(),
        "phantom-send" => {
            let _ = lead::keep::send(false);
            0
        }
        "phantom-state" => {
            match arg(1) {
                name if name.ends_with(".md") => print!("{}", lead::noted(&name)),
                _ => lead::tell(flag("--hook")),
            }
            0
        }
        "set" if a[1..].iter().any(|w| w.starts_with("backup=") && w != "backup=off") => say(find::pins(&without_json(&a[1..])).and_then(|w| lead::keep::set(&w))),
        "set" => say(find::pins(&without_json(&a[1..])).and_then(|w| client::ask(json!({"op": "set", "argv": w, "a": json as i64}))).map(|t| t.trim_end().into())),
        "look" if a.len() < 2 => say(client::ask(json!({"op": "look"}))),
        "notify" => say(notify::cli::run(&a[1..])),
        "close" if a.len() > 1 => {
            // All of them are looked at before the first is closed.
            let panes: Vec<String> = a[1..].iter().map(|p| client::pane(p)).collect();
            panes.iter().map(|p| quiet(json!({"op": "kill", "pane": p}))).max().unwrap_or(0)
        }
        "auto" => say(auto::cli::run(&a[1..])),
        "keep" => say(find::keep(&a[1..])),
        "view" => say(view::view(&a[1..])),
        "edit" => say(view::edit(&a[1..])),
        "tmp" => match (arg(1).as_str(), &a[a.len().min(2)..]) {
            ("" | "list", rest) => say(find::tmp_list(rest)),
            ("restore", rest) => told(find::tmp_restore(&without_json(rest)), json, "pane"),
            ("clean", rest) => say(find::tmp_clean(&without_json(rest), json)),
            _ => wrong(),
        },
        "feed" if a.len() > 1 && arg(1).is_empty() => wrong(), // an unset variable, not a listener
        "feed" => client::feed(&arg(1)).map_or_else(|e| fail(&e), |_| 0),
        "kill-server" => {
            // A slip in a script reaches the ph of the host user easily, as PH_SOCK of its pane names that one.
            let agents = if arg(1) == "--force" || client::staging() { 0 } else { client::panes().iter().filter(|p| p["state"] != "none").count() };
            if agents > 0 {
                fail_exit(&format!("{agents} agent{} in the ph of {}, and this ends them all. ph kill-server --force does it", if agents == 1 { " is open" } else { "s are open" }, client::dir()));
            }
            client::ending(|| quiet(json!({"op": "kill-server"})))
        }
        "restart" => match &a[1..] {
            [] => say(client::restart(None)),
            [o, text] if o == "--then" && !text.trim().is_empty() => say(client::restart(Some(text.trim()))),
            _ => wrong(),
        },
        "--version" | "version" => {
            println!("ph {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "--skill" | "skill" => match rows::skill(&arg(1)) {
            Ok(t) => {
                print!("{t}");
                0
            }
            Err(e) => fail(&e),
        },
        "-h" | "--help" | "help" if a.len() > 1 => match rows::help(&arg(1)) {
            t if t.is_empty() => match plug::read(&client::dir(), &arg(1)) {
                Ok(p) => say(Ok(p.help(&plug::all(&client::dir())))),
                Err(_) => {
                    fail(&format!("unknown command {:?}; ph help lists them", arg(1)));
                    2
                }
            },
            t => {
                print!("{}", rows::keyed(&t, client::leader()));
                0
            }
        },
        "-h" | "--help" | "help" => {
            println!("{}{}", rows::keyed(&format!("{}\n\n{}{}", HELP[0], rows::help(""), HELP[1]), client::leader()), plug::help());
            0
        }
        // In the table, but without the arguments it needs.
        _ if documented => wrong(),
        other => {
            eprintln!("ph: unknown command {other:?}; ph help lists them");
            2
        }
    };
    std::process::exit(code)
}

/// The number of a tab, which a command was given by that or by its name, or as `last`. None if it was given nothing.
fn tab(word: &str) -> Option<usize> {
    if word.is_empty() || word.parse::<u16>().is_ok() {
        return word.parse().ok();
    }
    let state: Value = client::ask(json!({"op": "state"})).and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())).unwrap_or_else(|e| fail_exit(&e));
    let tabs: Vec<&Value> = state["tabs"].as_array().into_iter().flatten().filter(|t| t["phantom"] != true && t["hidden"] != true).collect();
    match (1..=tabs.len()).filter(|n| tabs[n - 1]["name"] == word).collect::<Vec<_>>().as_slice() {
        [n] => Some(*n),
        [] if word == "last" => Some(tabs.len()),
        [] => fail_exit(&format!("no tab is called {word:?}; ph ls has their names and numbers")),
        n => fail_exit(&format!("{} tabs are called {word:?}, so say its number: {n:?}", n.len())),
    }
}

/// NAME=VALUE of an --env.
fn variable(s: &str) -> (String, Value) {
    let (k, v) = s.split_once('=').unwrap_or_else(|| fail_exit(&format!("--env needs NAME=VALUE, not {s:?}")));
    (k.into(), json!(v))
}

fn fail_exit(e: &str) -> ! {
    std::process::exit(fail(e))
}

/// A folder as the daemon, which is in another one, has to have it.
fn folder(dir: &str) -> String {
    match std::fs::canonicalize(dir) {
        Ok(d) if d.is_dir() => d.to_string_lossy().into_owned(),
        _ => fail_exit(&format!("no such folder: {dir}")),
    }
}

/// `ph files`: what is in the folder that a pane works in, and what git says of it. Only names, and only there: with it the
/// phantom, which may run nothing but ph, sees whether what a session calls done is in its project.
fn files(pane: &str, sub: &str) -> Result<String, String> {
    client::check_daemon()?;
    let cwd = client::panes().into_iter().find(|p| p["pane"] == pane).and_then(|p| p["folder"].as_str().map(String::from)).ok_or_else(|| format!("no such pane {pane}"))?;
    let top = std::fs::canonicalize(&cwd).map_err(|e| format!("cannot read {cwd}: {e}"))?;
    let dir = std::fs::canonicalize(top.join(sub)).map_err(|_| format!("{sub} is not in {cwd}"))?;
    if !dir.starts_with(&top) {
        return Err(format!("{sub} is not in {cwd}"));
    }
    let all = std::fs::read_dir(&dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    let mut names: Vec<String> = all.flatten().map(|e| e.file_name().to_string_lossy().into_owned() + if e.path().is_dir() { "/" } else { "" }).collect();
    names.sort();
    let git = |words: &[&str]| {
        let out = std::process::Command::new("git").arg("-C").arg(&dir).args(["-c", "core.fsmonitor=false"]).args(words).output();
        out.ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).lines().take(20).map(|l| format!("  {l}\n")).collect::<String>()).unwrap_or_default()
    };
    Ok(format!("{}\n{}\nnot committed:\n{}last commits:\n{}", dir.display(), names.join("\n"), git(&["status", "--short", "--branch"]), git(&["log", "-5", "--format=%h %cr: %s"])).trim_end().into())
}

/// How many words a command takes at most, and which options, if it does something or
/// nothing and more words could only be a mistake. The others look at their own.
fn takes(name: &str) -> Option<(usize, &'static [&'static str])> {
    Some(match name {
        "ls" => (0, &["--json", "--screens"]),
        "copied" => (0, &["--json"]),
        "restart" if std::env::args().any(|w| w == "--then") => (1, &["--then"]),
        "kill-server" => (0, &["--force"]),
        "restart" | "version" => (0, &[]),
        "hide" => (usize::MAX, &[]),
        "read" => (usize::MAX, &["--history", "--json"]),
        "apply" => (1, &["--dry"]),
        "zoom" => (1, &["--off", "--full"]),
        "swap-pane" => (1, &["--back"]),
        "close-tab" => (1, &[]),
        "move-pane" => (2, &["--below", "--json"]),
        "move" | "move-tab" => (2, &[]),
        "resize" => (3, &[]),
        _ => return None,
    })
}

fn fail(e: &str) -> i32 {
    eprintln!("ph: {e}");
    1
}

/// What a command that needs no daemon did, or why it could not.
fn say(r: Result<String, String>) -> i32 {
    match r {
        Ok(t) => {
            println!("{t}");
            0
        }
        Err(e) => fail(&e),
    }
}

/// The same with a name for it in JSON. A number is one there too.
fn told(r: Result<String, String>, as_json: bool, what: &str) -> i32 {
    say(r.map(|t| if as_json { json!({what: t.parse::<u32>().map_or(json!(t), |n| json!(n))}).to_string() } else { t.trim_end_matches('\n').to_string() }))
}

/// The words but --json, for a command whose others are all its own.
fn without_json(a: &[String]) -> Vec<String> {
    a.iter().filter(|w| *w != "--json").cloned().collect()
}

fn direction(word: &str) -> Option<&'static str> {
    [("left", "L"), ("right", "R"), ("up", "U"), ("down", "D")].into_iter().find(|d| d.0 == word).map(|d| d.1)
}

/// `ph wait`: 0 if what was waited for came, 1 if it cannot come any more or
/// did not in time, and why.
fn wait(a: &[String]) -> i32 {
    let (mut panes, mut all, mut as_json, mut secs) = (Vec::new(), false, false, 0.0);
    let (mut state, mut text) = (String::new(), String::new());
    let (mut any, mut since, mut stall, mut until) = (false, 0, 1800.0, 0);
    let mut it = a.iter();
    while let Some(w) = it.next() {
        let mut value = || it.next().cloned().unwrap_or_else(|| fail_exit(&format!("{w} needs a value")));
        match w.as_str() {
            "--state" => state = value(),
            "--text" => text = value(),
            "--timeout" => secs = value().parse::<f64>().ok().filter(|s| (0.0..1e9).contains(s)).unwrap_or_else(|| fail_exit("--timeout is in seconds, like 60")),
            "--all" => all = true,
            "--any" => (all, any) = (false, true),
            "--since" => since = value().parse::<u64>().unwrap_or_else(|_| fail_exit("--since is the number that the last ph wait --any printed")),
            "--stall" => stall = value().parse::<f64>().ok().filter(|s| *s > 0.0).unwrap_or_else(|| fail_exit("--stall is in seconds, like 1800")),
            "--until" => until = auto::until(&value()).unwrap_or_else(|e| fail_exit(&e)),
            "--json" => as_json = true,
            o if o.starts_with("--") => fail_exit(&format!("unknown option {o}; {}", rows::usage("wait"))),
            _ => panes.push(client::pane(w)),
        }
    }
    if until > 0 && (!any || !panes.is_empty() || secs > 0.0) {
        return fail("--until goes with --any, and not with a pane or --timeout");
    }
    if panes.is_empty() && any && state.is_empty() && text.is_empty() {
        return wait_any(json!({"op": "wait", "any": true, "since": since, "stall_ms": (stall * 1000.0) as i64, "timeout_ms": (secs * 1000.0) as i64, "until": until}), as_json);
    }
    if panes.is_empty() {
        return fail(&rows::usage("wait"));
    }
    if state.is_empty() && text.is_empty() {
        state = "done,blocked,error".into();
    }
    let r = match client::ask(json!({"op": "wait", "panes": panes, "all": all, "state": state, "text": text, "timeout_ms": (secs * 1000.0) as i64})) {
        Ok(r) => r,
        Err(e) => return fail(&e),
    };
    if as_json {
        println!("{r}");
    }
    let mut code = 0;
    for m in serde_json::from_str::<Vec<Value>>(&r).unwrap_or_default() {
        let name = m["pane"].as_str().unwrap_or("");
        let got = if m["text"] == true { &text } else { m["state"].as_str().unwrap_or("") };
        if !as_json {
            let why = m["needs"].as_str().map_or(String::new(), |n| format!(", needs the host user: {n}"));
            println!("{}{got}{why}", if panes.len() > 1 { format!("{name} ") } else { String::new() });
        }
        if m["ok"] != true {
            code = fail(&match got {
                "closed" => format!("{name} was closed"),
                "quit" => format!("the agent in {name} has quit"),
                "blocked" => format!("{name} waits for the host user and is not done"),
                _ => format!("the program in {name} failed; ph read {name} shows why"),
            });
        }
    }
    code
}

/// `ph wait --any`: a line for each thing that happened, or `still` stands, and the number to go on from.
/// With a time or a stall of its own, how to say those again: a wait that ended before its time has lost it else. The
/// time has its day, since 07:30 is tomorrow's once it is over.
fn wait_any(req: Value, as_json: bool) -> i32 {
    let (until, stall) = (req["until"].as_i64().unwrap_or(0), req["stall_ms"].as_i64().unwrap_or(0));
    say(client::ask(req).map(|r| {
        let v: Value = serde_json::from_str(&r).unwrap_or_default();
        if as_json {
            return r;
        }
        let line = |e: &Value| {
            let said: Vec<&str> = ["kind", "message"].iter().filter_map(|k| e[k].as_str()).filter(|t| !t.is_empty()).collect();
            let [pane, why] = ["pane", "why"].map(|k| e[k].as_str().unwrap_or(""));
            let still = if e["standing"] == true { "still " } else { "" };
            format!("{pane} {still}{why}{}{}\n", if said.is_empty() { "" } else { ": " }, said.join(": ")).trim_start().to_string()
        };
        let mut again = String::new();
        if stall != 1_800_000 {
            again += &format!(" --stall {}", stall as f64 / 1000.0);
        }
        if until > 0 && !v["events"].as_array().is_some_and(|e| e.iter().any(|e| e["why"] == "time")) {
            again += &format!(" --until \"{}\"", auto::stamp(until, c"%Y-%m-%d %H:%M"));
        }
        let with = if again.is_empty() { String::new() } else { format!("\nwith{again}") };
        v["events"].as_array().into_iter().flatten().map(line).collect::<String>() + &format!("since {}{with}", v["since"])
    }))
}

/// The reply to a request that opens a pane, with its name under that name too.
fn opened(r: Result<Value, String>, as_json: bool) -> i32 {
    let r = r.map(|mut v| {
        if v["ok"] == true {
            v["pane"] = v["text"].clone();
        }
        v
    });
    done(r, as_json, |v| v["text"].as_str().unwrap_or("").to_string())
}

/// One request from here, which may be a pane.
fn call(req: Value) -> Result<Value, String> {
    client::call(req)
}

/// Print a reply: JSON as it is, or the text `f` makes of it. Errors go to
/// stderr with exit 1.
fn done(r: Result<Value, String>, as_json: bool, f: impl Fn(&Value) -> String) -> i32 {
    match r {
        Ok(v) if v["ok"] == true => {
            let t = if as_json { v.to_string() } else { f(&v) };
            if !t.is_empty() {
                println!("{}", t.trim_end_matches('\n'));
            }
            0
        }
        Ok(v) => fail(v["err"].as_str().unwrap_or("failed")),
        Err(e) => fail(&e),
    }
}

/// What a pane asks or says, for a person.
fn says(kind: &Value, msg: &Value) -> String {
    let kind = kind.as_str().unwrap_or("").replace("needs", "needs you");
    [kind.as_str(), msg.as_str().unwrap_or("")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(": ")
}

/// What is in no tab comes last, as tab 0: the rows of feeds that he has not opened, and the popup.
fn loose(s: &Value) -> Vec<Value> {
    let rows = json!({"name": "not open", "shown": "", "panes": s["unopened"]});
    let popup = json!({"active": true, "name": "popup", "shown": s["popup"]["shown"], "panes": [s["popup"]]});
    [(rows, s["unopened"].as_array().is_some_and(|u| !u.is_empty())), (popup, s["popup"].is_object())].into_iter().filter(|t| t.1).map(|t| t.0).collect()
}

/// The state's panes as `ls --json` lists them.
fn panes(s: &Value) -> Vec<Value> {
    let count = s["tabs"].as_array().map_or(0, Vec::len);
    let mut rows = Vec::new();
    for (i, t) in s["tabs"].as_array().into_iter().flatten().chain(&loose(s)).enumerate() {
        for p in t["panes"].as_array().into_iter().flatten() {
            let phantom = t["phantom"] == true && p["name"] == client::PHANTOM;
            let mut row = json!({
                "tab": if i < count && t["phantom"] != true && t["hidden"] != true { i + 1 } else { 0 }, "hidden": t["hidden"] == true, "tab_name": t["name"], "pane": p["name"], "program": p["prog"], "command": p["argv"], "exit": p["exit"], "shell": p["shell"], "folder": p["cwd"], "project": p["project"],
                "state": p["shown"], "kind": p["kind"], "message": p["msg"], "about": p["about"], "needs": p["needs"], "yes": p["yes"], "no": p["no"], "why_done": p["why_done"], "to_try": p["to_try"], "waiting_since": p["waiting_since"], "children": p["children"], "session": p["session"], "parent": p["parent"], "level": p["level"], "phantom": phantom,
                "focused": t["active"] == true && p["name"] == s["focus"], "zoomed": t["zoom"] == p["name"] || t["zoom"] == p["over"] && p["over"] != "", "over": p["over"], "temporary": p["temporary"] != "",
            });
            // The list has only panes, and this is about one that is gone, so each says it.
            if !s["stuck"].is_null() {
                row["stuck"] = s["stuck"].clone();
            }
            rows.push(row);
        }
    }
    rows
}

/// `ph ls`: the session, its tabs and their panes for a person to read, or
/// with --json a flat list of panes for an agent.
fn ls(as_json: bool) -> i32 {
    let v = match call(json!({"op": "state"})) {
        Ok(v) if v["ok"] == true => v,
        Ok(v) => return fail(v["err"].as_str().unwrap_or("failed")),
        Err(e) => return fail(&e),
    };
    let s: Value = serde_json::from_str(v["text"].as_str().unwrap_or("{}")).unwrap_or_default();
    if as_json {
        println!("{}", Value::Array(panes(&s)));
        return 0;
    }
    let loose = loose(&s);
    let all: Vec<&Value> = s["tabs"].as_array().into_iter().flatten().chain(&loose).collect();
    let tabs: Vec<(&Value, &Vec<Value>)> = all.iter().filter_map(|t| Some((*t, t["panes"].as_array()?))).collect();
    let count_tabs = tabs.len() - loose.len();
    let number = |i: usize| if i < count_tabs && tabs[i].0["phantom"] != true && tabs[i].0["hidden"] != true { i + 1 } else { 0 };
    let hidden = tabs.iter().filter(|t| t.0["hidden"] == true).count();
    let focused = |t: &Value, p: &Value| t["active"] == true && p["name"] == s["focus"];
    let stuck: Vec<i32> = serde_json::from_value(s["stuck"].clone()).unwrap_or_default();
    let count = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    let panes = tabs.iter().map(|t| t.1.len()).sum();
    let attached = if s["clients"].as_i64().unwrap_or(0) > 0 { "attached" } else { "not attached" };
    println!("session: {}, {} ({attached}){}", count(count_tabs - hidden, "tab"), if hidden > 0 { format!("{hidden} hidden, ") } else { String::new() } + &count(panes, "pane"), if s["awake"] == true { ", ph keeps the Mac awake" } else { "" });
    for t in rows::stuck(&stuck).as_deref().into_iter().chain(s["mac"]["needs"].as_str()) {
        println!("{t}");
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    for (i, (t, panes)) in tabs.iter().enumerate() {
        println!("{:>2} {:<21} {}", Some(number(i)).filter(|n| *n > 0 || t["phantom"] == true).map(|n| n.to_string()).unwrap_or_default(), text(&t["name"]), text(&t["shown"]) + if t["hidden"] == true { "  hidden" } else { "" });
        for p in panes.iter() {
            let mark = if focused(t, p) { "*" } else { " " };
            println!("   {mark} {:<6} {:<12} {:<8} {}", text(&p["name"]), text(&p["prog"]), text(&p["shown"]), short_folder(&text(&p["cwd"]), &home) + if p["temporary"] == "" { "" } else { "  temporary" } + &if p["level"] == "" { String::new() } else { format!("  {}", text(&p["level"])) });
            if p["about"] != "" {
                println!("            {}", text(&p["about"]));
            }
            // On its own line, so a long question does not hide the columns.
            let msg = says(&p["kind"], &p["msg"]);
            if !msg.is_empty() {
                println!("            {msg}");
            }
        }
    }
    0
}

/// A folder for `ph ls`: `~` for home, and only its end if it is long, so
/// the line fits 80 columns.
fn short_folder(cwd: &str, home: &str) -> String {
    const WIDTH: usize = 46;
    let f = match cwd.strip_prefix(home) {
        Some(rest) if !home.is_empty() && (rest.is_empty() || rest.starts_with('/')) => format!("~{rest}"),
        _ => cwd.to_string(),
    };
    let n = f.chars().count();
    if n <= WIDTH { f } else { format!("...{}", f.chars().skip(n - (WIDTH - 3)).collect::<String>()) }
}

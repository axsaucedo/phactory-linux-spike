// Finding a session or a project and opening it: `ph find`, `ph show` and
// `ph open`, which agents use too, and the palette, which is fzf over the same
// three, with panes, files and ph's own keys as well. It runs in a terminal and
// knows nothing of where that is: the place it opens in (`C-a f`) is the core's
// business. Not here: what is known of the sessions and how (index.rs), and what
// a row shows of a pane (rows.rs).
use crate::state::State;
use crate::agents;
use crate::client;
use crate::draw;
use crate::index::{self, Index, Session};
use crate::look::{self, Rgb};
use crate::plug;
use crate::proc;
use crate::rows::{self, Filter, KEYS, On, Row};
use crate::temp;
use crate::waiting::{self, Item};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{IsTerminal, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Default)]
struct Query {
    words: Vec<String>,
    sessions: bool,
    projects: bool,
    agent: String,
    project: String,
    live: bool,
    /// Also what agents ran themselves (`claude -p`, `codex exec`, subagents).
    all: bool,
    /// Only temporary sessions.
    temporary: bool,
    json: bool,
    /// For the palette: in colours, and with the index as it is; what is
    /// typed, as it is; and the pane it is seen from.
    palette: bool,
    typed: String,
    pane: String,
}

/// One line of `ph find`.
struct Hit {
    id: String,
    /// How far what was typed is from the best hit; this goes before the score.
    far: usize,
    score: f64,
    changed: i64,
    line: String,
    json: Value,
}

fn query(a: &[String]) -> Result<Query, String> {
    let mut q = Query::default();
    let mut it = a.iter();
    while let Some(w) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("{w} needs a value"));
        match w.as_str() {
            "--sessions" => q.sessions = true,
            "--projects" => q.projects = true,
            "--live" => q.live = true,
            "--all" => q.all = true,
            "--temporary" => q.temporary = true,
            "--json" => q.json = true,
            "--agent" => q.agent = value()?,
            "--project" => q.project = project_named(&value()?),
            "--for-finder" => q.palette = true,
            "--pane" => q.pane = value()?,
            "--" => q.words.extend(it.by_ref().cloned()),
            o if o.starts_with("--") => return Err(format!("unknown option {o}; {}", rows::usage("find"))),
            _ => q.words.push(w.clone()),
        }
    }
    q.typed = q.words.join(" ");
    q.words = q.words.iter().flat_map(|w| w.split_whitespace()).map(str::to_lowercase).collect();
    Ok(q)
}

/// The project a folder is in. What is no folder is taken as a project's name.
fn project_named(name: &str) -> String {
    match std::fs::canonicalize(name) {
        Ok(d) => index::project_of(&d.to_string_lossy()),
        Err(_) => name.trim_end_matches('/').to_string(),
    }
}

/// The words of `ph set`, with the project that the folder of `pin=` and `unpin=` is in.
pub fn pins(a: &[String]) -> Result<Vec<String>, String> {
    a.iter().map(|w| {
        let Some((what @ ("pin" | "unpin"), folder)) = w.split_once('=') else { return Ok(w.clone()) };
        // No shell makes a home folder of ~ after a =.
        let folder = folder.strip_prefix("~/").map_or(folder.into(), |f| format!("{}/{f}", std::env::var("HOME").unwrap_or_default()));
        if what == "pin" && !Path::new(&folder).is_dir() {
            return Err(format!("no such folder: {folder}"));
        }
        // One that is gone can still be unpinned, by its whole path.
        Ok(format!("{what}={}", project_named(&folder)))
    }).collect()
}

/// The last part of a folder: what a project is called.
fn base(folder: &str) -> &str {
    folder.rsplit('/').next().unwrap_or(folder)
}

/// Where sessions run now.
struct Live {
    /// By session, the pane it is in, as the daemon says it.
    panes: HashMap<String, Value>,
    /// Sessions of Claude Code in other terminals, and their process.
    elsewhere: HashMap<String, i64>,
    /// The projects of all panes.
    projects: HashSet<String>,
}

fn live(index: &Index) -> Live {
    let all = client::panes();
    let text = |p: &Value, k: &str| p[k].as_str().unwrap_or("").to_string();
    let panes: HashMap<String, Value> = all.iter().map(|p| (text(p, "session"), p.clone())).filter(|p| !p.0.is_empty()).collect();
    let stores: HashSet<&String> = index.sessions.iter().filter(|s| s.agent == "claude").map(|s| &s.store).collect();
    let mut elsewhere = HashMap::new();
    for e in stores.iter().flat_map(|s| std::fs::read_dir(format!("{s}/sessions"))).flatten().flatten() {
        let v: Value = std::fs::read(e.path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        // The file of one that was killed stays, and its number may be another's.
        if let (Some(pid), Some(id)) = (v["pid"].as_i64(), v["sessionId"].as_str())
            && !panes.contains_key(id)
            && agents::kind(&proc::name(pid as i32)).is_some()
        {
            elsewhere.insert(id.to_string(), pid);
        }
    }
    Live { projects: all.iter().map(|p| index::project_of(&text(p, "folder"))).filter(|f| !f.is_empty()).collect(), panes, elsewhere }
}

/// How well a session or a project matches: every word must be somewhere, and
/// counts by the best place it is in. One that is nowhere can still be in one of
/// `names` with gaps, which the first number counts, more for a later name. None if it is not.
fn score(words: &[String], places: &[(f64, &str)], names: &[(&str, bool)]) -> Option<(usize, f64)> {
    let (mut far, mut sum) = (0, 0.0);
    for w in words {
        match places.iter().filter(|p| p.1.contains(w.as_str())).map(|p| p.0).max_by(f64::total_cmp) {
            Some(n) => sum += n,
            None => far += names.iter().position(|(t, name)| rows::hit(t, w, *name).is_some())? + 1,
        }
    }
    Some((far, sum))
}

/// Being recent counts as much as a word in the title, and half of that a
/// month later.
fn recent(changed: i64) -> f64 {
    8.0 * 0.5f64.powf((index::now() - changed).max(0) as f64 / (30.0 * 86400.0))
}

pub fn age(t: i64) -> String {
    let s = (index::now() - t).max(0);
    match s {
        0..60 => "now".into(),
        60..3600 => format!("{}m", s / 60),
        3600..86400 => format!("{}h", s / 3600),
        _ => format!("{}d", s / 86400),
    }
}

fn ago(t: i64) -> String {
    let a = age(t);
    if a == "now" { a } else { format!("{a} ago") }
}

/// A title, or how the first prompt began, on one line.
fn title(s: &Session) -> String {
    let t = if s.title.is_empty() { s.prompts.first().map_or("", String::as_str) } else { &s.title };
    one_line(t, 100)
}

fn one_line(s: &str, max: usize) -> String {
    let t = draw::plain(&s.split_whitespace().collect::<Vec<_>>().join(" "));
    if t.chars().count() > max { t.chars().take(max - 1).chain(['…']).collect() } else { t }
}

/// The words around the first place one of `words` is in the prompts.
fn excerpt(s: &Session, words: &[String]) -> String {
    for p in s.prompts.iter() {
        let low = p.to_lowercase();
        // Lower case can have another length; then the place is only near.
        if let Some(at) = words.iter().filter_map(|w| low.find(w.as_str())).min() {
            let mut from = at.saturating_sub(30).min(p.len());
            while !p.is_char_boundary(from) {
                from -= 1;
            }
            return one_line(&p[from..], 80);
        }
    }
    String::new()
}

/// Colours for the finder; nothing at all for everybody else.
struct Paint(Option<[Rgb; 3]>);

impl Paint {
    fn new(colours: bool) -> Paint {
        Paint(colours.then_some(look::THEME))
    }
    fn theme(&self, i: usize, s: &str) -> String {
        let s = &draw::plain(s);
        self.0.map_or(s.into(), |t| format!("\x1b[38;2;{};{};{}m{s}\x1b[0m", t[i].0, t[i].1, t[i].2))
    }
    /// A logo in the colour of a state, as the characters that ph reads as one.
    fn logo(&self, agent: &str, state: State) -> String {
        let m = draw::tool_mark(agent, state);
        let (r, g, b) = m.number();
        format!("\x1b[38;2;{r};{g};{b}m{}\x1b[0m", m.text())
    }
    fn dim(&self, s: &str) -> String {
        if self.0.is_some() && !s.is_empty() { format!("\x1b[2m{s}\x1b[0m") } else { s.into() }
    }
}

fn hits(q: &Query, index: &Index) -> Vec<Hit> {
    let live = live(index);
    let paint = Paint::new(q.palette);
    let mut out = Vec::new();
    let in_project = |p: &str| q.project.is_empty() || p == q.project || base(p) == q.project;
    if q.sessions || !q.projects {
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for s in index.sessions.iter().filter(|s| (q.agent.is_empty() || s.agent == q.agent) && in_project(&s.project)) {
            let pane = live.panes.get(&s.id);
            // An empty one is nothing to go back to, unless it is there now.
            if pane.is_none() && (q.live || s.prompts.is_empty() || !(q.all || s.held)) {
                continue;
            }
            let temporary = !s.note.temporary.is_empty();
            if (s.note.discarded && pane.is_none()) || (q.temporary && !temporary) {
                continue;
            }
            let (mut far, mut points) = (0, recent(s.changed));
            // For the palette with gaps too. A title that an agent made is a sentence.
            let names = [(s.title.as_str(), s.has_name()), (base(&s.project), true)];
            let names = if q.palette { &names[..] } else { &[] };
            if !q.words.is_empty() {
                let (t, p) = (s.title.to_lowercase(), s.project.to_lowercase());
                let first = s.prompts.first().map(|p| p.to_lowercase()).unwrap_or_default();
                let rest = s.prompts.iter().skip(1).map(|p| p.to_lowercase()).collect::<Vec<_>>().join("\n");
                let Some(n) = score(&q.words, &[(8.0, &t), (4.0, &p), (3.0, &first), (1.0, &rest), (8.0, &s.id), (4.0, if temporary { "temporary" } else { "" })], names) else { continue };
                far = n.0;
                points += n.1;
            }
            let shown = pane.map(|p| (p["pane"].as_str().unwrap_or(""), p["state"].as_str().unwrap_or("")));
            let mark = match shown {
                Some((p, state)) => paint.theme(1, &format!("[{p} {state}] ")),
                None if live.elsewhere.contains_key(&s.id) => paint.theme(2, "[open outside ph] "),
                None => String::new(),
            };
            let mark = if temporary { mark + &paint.theme(2, "[temporary] ") } else { mark };
            let title = title(s);
            let in_title = |w: &String| title.to_lowercase().contains(w.as_str()) || names.first().is_some_and(|(t, name)| rows::hit(t, w, *name).is_some());
            let found = if q.words.iter().all(in_title) { String::new() } else { excerpt(s, &q.words) };
            let found_there = if found.is_empty() { String::new() } else { paint.dim(&format!("  … {found}")) };
            let line = if q.palette {
                // For the palette: what it is called, and all else after that.
                format!(" {}{title} {mark}{}{found_there}", paint.logo(&s.agent, State::None), paint.dim(&format!(" {} · {}", one_line(base(&s.project), 60), age(s.changed))))
            } else {
                format!("{:>4} {:<6} {:<18} {mark}{title}{found_there}", age(s.changed), s.agent, one_line(base(&s.project), 18))
            };
            let json = json!({
                "kind": "session", "id": s.id, "agent": s.agent, "project": s.project, "folder": s.folder, "title": title,
                "started": s.started, "changed": s.changed, "turns": s.prompts.len(), "last_prompt": one_line(s.prompts.last().map_or("", String::as_str), 300),
                "match": found, "pane": shown.map(|p| p.0), "state": shown.map(|p| p.1), "open_elsewhere": live.elsewhere.contains_key(&s.id), "by_agent": !s.held,
                "temporary": temporary, "parent": Some(&s.note.parent).filter(|p| !p.is_empty()),
            });
            let hit = Hit { id: s.id.clone(), far, score: points, changed: s.changed, line, json };
            // A session can have more than one transcript, left by a move or a
            // copy: the one that went on last is it.
            match seen.get(s.id.as_str()) {
                Some(&i) => {
                    let old: &mut Hit = &mut out[i];
                    if old.changed < hit.changed {
                        *old = hit;
                    }
                }
                None => {
                    seen.insert(&s.id, out.len());
                    out.push(hit);
                }
            }
        }
    }
    if (q.projects || !q.sessions) && q.agent.is_empty() && !q.temporary {
        for (p, (changed, count)) in projects(index, &live).into_iter().filter(|p| in_project(&p.0)) {
            let now = live.projects.contains(&p);
            if q.live && !now {
                continue;
            }
            let (name, path) = (base(&p).to_lowercase(), p.to_lowercase());
            let names = [(base(&p), true)];
            let Some((far, n)) = score(&q.words, &[(8.0, &name), (4.0, &path)], if q.palette { &names } else { &[] }) else { continue };
            let sessions = format!("{count} session{}", if count == 1 { "" } else { "s" });
            let mark = if now { paint.theme(1, "[open] ") } else { String::new() };
            let line = format!("{} {} {} {mark}{} {}", paint.dim(&format!("{:>4}", age(changed))), paint.dim("folder"), paint.theme(0, &format!("{:<18}", base(&p))), short(&p), paint.dim(&format!("· {sessions}")));
            let json = json!({"kind": "project", "id": p, "project": p, "folder": p, "title": base(&p), "changed": changed, "sessions": count, "open": now});
            out.push(Hit { id: p, far, score: n + recent(changed), changed, line, json });
        }
    }
    out.sort_by(|a, b| a.far.cmp(&b.far).then(b.score.total_cmp(&a.score)).then(b.changed.cmp(&a.changed)));
    out
}

/// The folders he works in, when last, and how many sessions he had there: the
/// repositories that sessions and panes were in, and other folders where he
/// talked to an agent himself. Folders that are gone, those of temporary
/// sessions and the system's temporary ones are not on the list.
fn projects(index: &Index, live: &Live) -> BTreeMap<String, (i64, usize)> {
    let mut all: BTreeMap<String, (i64, usize)> = BTreeMap::new();
    for s in &index.sessions {
        let p = all.entry(s.project.clone()).or_default();
        // What agents ran by themselves does not make a project recent.
        *p = (p.0.max(if s.held { s.changed } else { 1 }), p.1 + s.held as usize);
    }
    for (f, t) in &index.folders {
        let p = all.entry(f.clone()).or_default();
        p.0 = p.0.max(*t);
    }
    for f in &live.projects {
        all.entry(f.clone()).or_default().0 = index::now();
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let root = format!("{}/", temp::root(&client::dir()));
    all.retain(|p, (_, held)| p.len() > 1 && !p.starts_with(&root) && *p != home && !p.starts_with("/private/") && !p.starts_with("/tmp/") && (Path::new(p).join(".git").exists() || (*held > 0 && Path::new(p).is_dir())));
    all
}

/// A path as he would write it, with `~` for his home folder.
pub fn short(path: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    draw::plain(&path.strip_prefix(&home).filter(|r| !home.is_empty() && r.starts_with('/')).map_or(path.into(), |r| format!("~{r}")))
}

/// `ph index`: only bring the index up to date, out of the way of everything
/// else. The daemon runs this when it starts and when it sees a new session.
pub fn index() -> Result<String, String> {
    // SAFETY: setpriority on this process.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10) };
    index::update(true).map(|i| format!("{} sessions", i.sessions.len()))
}

pub fn find(a: &[String]) -> i32 {
    let got = query(a).and_then(|q| {
        if q.palette && !q.projects {
            return Ok((palette(&q), q));
        }
        let index = if q.palette { index::load() } else { index::update(false)? };
        Ok((hits(&q, &index), q))
    });
    let (hits, q) = match got {
        Ok(h) => h,
        Err(e) => {
            eprintln!("ph: {e}");
            return 2;
        }
    };
    let text = if q.json {
        Value::Array(hits.into_iter().map(|h| h.json).collect()).to_string()
    } else {
        // For the finder each line carries, unseen, what it was found for.
        let of = if q.palette { format!("\t{}", draw::plain(&q.typed)) } else { String::new() };
        hits.iter().map(|h| format!("{}\t{}{of}", draw::plain(&h.id), h.line)).collect::<Vec<_>>().join("\n")
    };
    if !text.is_empty() {
        let _ = writeln!(std::io::stdout(), "{text}"); // fzf stops reading when he types on
    }
    0
}

// ---- the palette's lines ----

/// What the palette lists, by the first character typed: `>` commands, `?` keys,
/// `/` files, `!` what waited for him and is gone from the list, `@` agents, and else panes and then past sessions.
fn palette(q: &Query) -> Vec<Hit> {
    let paint = Paint::new(q.palette);
    let hit = |id: String, line: String| Hit { id, far: 0, score: 0.0, changed: 0, line, json: Value::Null };
    let typed = q.typed.trim_start();
    match typed.chars().next() {
        Some(c @ ('>' | '?')) => {
            let (words, leader) = (Filter::new(&typed[1..]).words, client::leader());
            let said = |t: &str| rows::keyed(t, leader);
            let own = KEYS.iter().filter(|k| c == '?' || k.on == On::Pane).map(|k| (if k.on == On::Read { "note" } else { "key" }, k.key.to_string(), k.does.to_string()));
            let plugins = if c == '?' { plug::keys(&client::dir()) } else { Vec::new() }.into_iter().map(|(key, does)| ("key", key, does));
            let row = |(kind, key, does): (&str, String, String)| {
                let (shown, does) = (said(&key), said(&does));
                let far = rows::hits(&words, &shown, &[], &[&does])?.iter().map(rows::far).sum();
                Some(Hit { far, ..hit(format!("{kind}:{key}"), format!(" {} {does}", paint.theme(0, &format!("{shown:<13}")))) })
            };
            let mut rows: Vec<Hit> = own.chain(plugins).filter_map(row).collect();
            rows.sort_by_key(|h| h.far);
            rows
        }
        Some('!') => {
            let panes = client::panes();
            let row = |i: Item| {
                let session = i.session.as_ref().map_or("", |s| &s.id);
                // Where it is open now, or else its session, to resume.
                let open = panes.iter().find(|p| if session.is_empty() { p["pane"] == i.pane.as_str() } else { p["session"] == session });
                let id = open.and_then(|p| p["pane"].as_str()).map(|p| format!("pane:{p}")).unwrap_or(if session.is_empty() { "note:".into() } else { session.into() });
                hit(id, format!(" {}{}  {}  {}", paint.logo(&i.agent, State::None), paint.theme(1, &one_line(&i.who, 30)), one_line(&i.words(), 80), paint.dim(&waiting::ended(&i))))
            };
            waiting::history(&typed[1..]).into_iter().map(row).collect()
        }
        Some('/') => {
            let folder = client::panes().iter().find(|p| p["pane"] == q.pane.as_str()).and_then(|p| p["folder"].as_str().map(String::from)).unwrap_or_default();
            let line = |f: &str| match f.rsplit_once('/') {
                Some((d, name)) => format!(" {}{name}", paint.dim(&format!("{d}/"))),
                None => format!(" {f}"),
            };
            files(&folder, typed[1..].trim()).iter().map(|f| hit(format!("{folder}/{f}"), line(&draw::plain(f)))).collect()
        }
        _ => {
            let filter = Filter::new(typed);
            let past = hits(&Query { sessions: true, words: filter.words.clone(), project: q.project.clone(), all: q.all, palette: q.palette, ..Default::default() }, &index::load());
            // One that runs in a pane is found by what was typed in it as well.
            let said: HashSet<&str> = past.iter().filter_map(|h| h.json["pane"].as_str()).collect();
            // As in the overview: the best hit first, and before all a number is the tab that has it, and there the pane in front.
            let number = typed.trim().parse::<usize>().ok();
            let mut live: Vec<(_, Row)> = Vec::new();
            for p in client::panes() {
                let Ok(r) = serde_json::from_value::<Row>(p["row"].clone()) else { continue };
                let here = q.project.is_empty() || index::project_of(p["folder"].as_str().unwrap_or("")) == q.project;
                let far = r.hits(base(p["project"].as_str().unwrap_or("")), &filter).map(|h| h.iter().map(rows::far).sum());
                let typed_in = || Some(usize::MAX).filter(|_| filter.fits(&r.agent, &r.path) && said.contains(r.pane.as_str()));
                if let Some(far) = far.or_else(typed_in).filter(|_| here) {
                    let tab = number.map(|n| (r.number() != n, p["active"] != true));
                    live.push(((tab, far, !r.waits, r.front, r.tab), r)); // he is in the one in front
                }
            }
            live.sort_by_key(|r| r.0);
            let row = |r: &Row| {
                let tab = if r.tab == usize::MAX { if r.tab_name.is_empty() { "in the popup" } else { "not open" }.into() } else if r.lead { "the phantom".into() } else if r.hidden { "hidden".into() } else { format!("tab {}", r.number()) };
                let temporary = if r.temporary { paint.theme(2, " [temporary]") } else { String::new() };
                let many = if r.children > 0 { format!("+{}", r.children) } else { String::new() };
                let more: Vec<&str> = [&r.folder, &tab, &r.says, &many, &r.age].into_iter().map(String::as_str).filter(|m| !m.is_empty() && *m != r.name).collect();
                let first = if r.state == State::None { "   ".into() } else { format!(" {}", paint.logo(&r.agent, r.state)) };
                format!("{first}{}{temporary}  {}", paint.theme(1, &one_line(&r.name, 60)), paint.dim(&one_line(&more.join(" · "), 120)))
            };
            let live: Vec<Hit> = live.iter().map(|(_, r)| hit(format!("pane:{}", r.pane), row(r))).collect();
            live.into_iter().chain(past.into_iter().filter(|h| h.json["pane"].is_null() && filter.fits(h.json["agent"].as_str().unwrap_or(""), &format!("{} {}", h.json["project"], h.json["folder"])))).collect()
        }
    }
}

/// The files under a folder that match, the best first: those git would take, or
/// without a repository all but hidden ones. Matched by fzf itself.
fn files(folder: &str, typed: &str) -> Vec<String> {
    let git = Command::new("git").args(["-C", folder, "ls-files", "-co", "--exclude-standard"]).stderr(Stdio::null()).output();
    let mut all = match git {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        _ => walk(folder).join("\n"),
    };
    if !typed.is_empty()
        && let Ok(mut c) = Command::new("fzf").env("FZF_DEFAULT_OPTS", "").env_remove("FZF_DEFAULT_OPTS_FILE").args(["--scheme=path", "--filter", typed]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()
        && let Some(mut i) = c.stdin.take()
    {
        use std::io::Write;
        std::thread::spawn(move || i.write_all(all.as_bytes()));
        all = c.wait_with_output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    }
    all.lines().take(MOST).map(String::from).collect()
}

/// More files than this nobody reads through.
const MOST: usize = 5000;

fn walk(folder: &str) -> Vec<String> {
    let (mut out, mut dirs) = (Vec::new(), vec![String::new()]);
    while let Some(d) = dirs.pop().filter(|_| out.len() < 4 * MOST) {
        for e in std::fs::read_dir(format!("{folder}/{d}")).into_iter().flatten().flatten() {
            let name = format!("{d}{}", e.file_name().to_string_lossy());
            match e.file_type() {
                _ if e.file_name().to_string_lossy().starts_with('.') => {}
                Ok(t) if t.is_dir() => dirs.push(format!("{name}/")),
                _ => out.push(name),
            }
        }
    }
    out.sort();
    out
}

// ---- what is behind a line ----

fn session<'a>(index: &'a Index, id: &str) -> Result<&'a Session, String> {
    index.sessions.iter().filter(|s| s.id == id).max_by_key(|s| s.changed).ok_or(format!("no session or project {id:?}; ph find lists them"))
}

/// `ph show <id>`: what a session or project is, to read. For the finder, with
/// its colours, and first the prompts that have the words he looks for.
pub fn show(a: &[String]) -> Result<String, String> {
    let mut q = query(&a[1..])?;
    let id = &a[0];
    let paint = Paint::new(q.palette);
    if id.starts_with("key:") || id.starts_with("note:") {
        return Ok(String::new()); // its row says all there is
    }
    if let Some(pane) = id.strip_prefix("pane:") {
        let r = client::panes().iter().find(|p| p["pane"] == pane).and_then(|p| serde_json::from_value::<Row>(p["row"].clone()).ok()).unwrap_or_default();
        let head = format!("{}\n{} {}\n{}", paint.theme(0, &r.name), r.program, paint.dim(&format!("{} {}", r.state, r.age)), r.says);
        return Ok(format!("{}\n\n{}", head.trim_end(), client::ask(json!({"op": "read", "pane": pane}))?.trim_end()));
    }
    if Path::new(id).is_file() {
        use std::io::Read;
        let mut b = Vec::new();
        std::fs::File::open(id).and_then(|f| f.take(64 << 10).read_to_end(&mut b)).map_err(|e| format!("cannot read {id}: {e}"))?;
        let text = if b.contains(&0) { "not a text file".into() } else { String::from_utf8_lossy(&b).replace('\t', "    ") };
        return Ok(format!("{}\n\n{}", paint.theme(0, &short(id)), text.chars().filter(|c| *c == '\n' || !c.is_control()).collect::<String>()));
    }
    if q.json {
        return show_json(id);
    }
    q.words = Filter::new(&q.typed).words;
    let index = if q.palette { index::load() } else { index::update(false)? };
    if id.starts_with('/') {
        q = Query { sessions: true, project: id.clone(), palette: q.palette, ..Default::default() };
        let hits = hits(&q, &index);
        let list: String = hits.iter().take(30).map(|h| format!("{}\n", h.line)).collect();
        return Ok(format!("{}\n{}\n\n{list}", paint.theme(0, base(id)), short(id)));
    }
    let s = session(&index, id)?;
    let live = live(&index);
    let mut out = format!("{}\n", paint.theme(0, &title(s)));
    let mut row = |k: &str, v: String| out += &format!("{} {v}\n", paint.dim(&format!("{k:<8}")));
    row("project", short(&s.project));
    if s.folder != s.project {
        let gone = if Path::new(&s.folder).is_dir() { "" } else { " (gone)" };
        row("folder", format!("{}{gone}", short(&s.folder)));
    }
    row("agent", format!("{}{}", s.agent, if s.held { "" } else { ", run by an agent or a script" }));
    row("when", format!("last {}, started {}, {} prompt{}", ago(s.changed), ago(s.started), s.prompts.len(), if s.prompts.len() == 1 { "" } else { "s" }));
    if let Some(p) = live.panes.get(id) {
        row("open", format!("in pane {}, {}", p["pane"].as_str().unwrap_or(""), p["state"].as_str().unwrap_or("")));
    } else if live.elsewhere.contains_key(id) {
        row("open", "in a terminal outside ph".into());
    }
    if !s.note.temporary.is_empty() {
        row("temporary", format!("discarded when its pane closes, unless you move it: ph keep {id}"));
    }
    let named = |id: &str| session(&index, id).map_or(id.into(), |s| format!("{id}  {}", title(s)));
    if !s.note.parent.is_empty() {
        row("started", format!("from {}", named(&s.note.parent)));
    }
    for child in index.sessions.iter().filter(|c| c.note.parent == *id && !c.note.discarded) {
        row("led to", named(&child.id));
    }
    row("resume", resume(s));
    // The first, the last three, and the first five that have the words.
    let n = s.prompts.len();
    let found: Vec<usize> = (0..n).filter(|i| !q.words.is_empty() && q.words.iter().any(|w| s.prompts[*i].to_lowercase().contains(w.as_str()))).take(5).collect();
    let mut last = None;
    for i in (0..n).filter(|i| *i == 0 || i + 3 >= n || found.contains(i)) {
        if last.is_some_and(|l| l + 1 < i) {
            out += &paint.dim(&format!("\n  … {} more\n", i - last.unwrap_or(0) - 1));
        }
        last = Some(i);
        let lines: Vec<&str> = s.prompts[i].lines().filter(|l| !l.trim().is_empty()).collect();
        let more = if lines.len() > 8 { "\n  …" } else { "" };
        let mark = paint.theme(if found.contains(&i) { 1 } else { 0 }, "›");
        out += &format!("\n{mark} {}{more}\n", lines[..lines.len().min(8)].join("\n  "));
    }
    if !s.reply.is_empty() {
        out += &format!("\n{}\n", paint.dim(&format!("the last answer began:\n{}", s.reply)));
    }
    Ok(out)
}

/// The same for a program: what `ph find --json` says of it, and of a session all
/// that was typed and how the last answer began, of a project its sessions.
fn show_json(id: &str) -> Result<String, String> {
    let index = index::update(false)?;
    let found = |q: Query| hits(&Query { all: true, ..q }, &index).into_iter().map(|h| h.json);
    if id.starts_with('/') {
        let of = || Query { project: id.into(), ..Default::default() };
        let mut v = found(Query { projects: true, ..of() }).next().ok_or(format!("no project {id:?}; ph find lists them"))?;
        v["all"] = found(Query { sessions: true, ..of() }).collect();
        return Ok(v.to_string());
    }
    let s = session(&index, id)?;
    let mut v = found(Query { sessions: true, words: vec![id.to_lowercase()], ..Default::default() }).find(|h| h["id"] == id).unwrap_or(json!({"kind": "session", "id": id}));
    (v["prompts"], v["reply"]) = (json!(s.prompts), json!(s.reply));
    Ok(v.to_string())
}

/// What to type to resume it.
fn resume(s: &Session) -> String {
    if s.resume.is_empty() { agents::resume_unseen(&client::resume_conf(), &s.agent, &s.id, &s.store) } else { s.resume.clone() }
}

// ---- opening ----

/// `ph open <id>`: next to, or in, the pane it is typed in.
pub fn open(a: &[String]) -> Result<String, String> {
    let me = client::my_pane();
    let (mut place, mut at) = ("--tab", me.clone());
    let mut it = a[1..].iter().peekable();
    while let Some(w) = it.next() {
        place = match w.as_str() {
            p @ ("--tab" | "--right" | "--below" | "--here") => p,
            o => return Err(format!("unknown option {o}; {}", rows::usage("open"))),
        };
        if matches!(place, "--right" | "--below") {
            at = it.next_if(|w| client::is_pane(w)).map_or(at, |p| client::pane(p));
        }
    }
    let id = std::fs::canonicalize(&a[0]).ok().filter(|p| p.is_dir()).map_or(a[0].clone(), |p| p.to_string_lossy().into_owned());
    open_at(&index::update(false)?, &id, place, &at, &me)
}

/// The folder of session `id`, and what to type there to have it back.
fn resumed(index: &Index, live: &Live, id: &str) -> Result<(String, String), String> {
    let s = session(index, id)?;
    if !agents::is_id(id) {
        return Err(format!("not the id of a session: {id:?}"));
    }
    // Two agents that write one transcript lose what the other wrote.
    if let Some(pid) = live.elsewhere.get(id) {
        return Err(format!("this session is open in a terminal outside ph (process {pid}); end it there first"));
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let folder = [&s.folder, &s.project, &home].into_iter().find(|d| Path::new(d).is_dir()).cloned().unwrap_or_default();
    Ok((folder, crate::told::again(resume(s), &s.agent, !s.note.level.is_empty(), false)))
}

/// The same for several sessions that are in no pane, for `ph apply`. The index is read once.
pub fn back(ids: &[&str]) -> Result<Vec<(String, String)>, String> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let index = index::update(false)?;
    let live = live(&index);
    let one = |id: &&str| match live.panes.get(*id) {
        Some(p) => Err(format!("it is open in {}, which is in no tab with a number", p["pane"])),
        None => resumed(&index, &live, id),
    };
    ids.iter().map(|id| one(id).map_err(|e| format!("{id}: {e}"))).collect()
}

/// Open it in `place` as seen from pane `at` (empty: the one in front). `from`
/// is the pane that asks, or empty for the owner, who is taken there. Returns
/// the name of the pane it is in.
fn open_at(index: &Index, id: &str, place: &str, at: &str, from: &str) -> Result<String, String> {
    let (mut temporary, mut resumes) = (String::new(), "");
    let (folder, command) = if id.starts_with('/') {
        if !Path::new(id).is_dir() {
            return Err(format!("the folder is gone: {id}"));
        }
        (id.to_string(), String::new())
    } else {
        temporary = session(index, id)?.note.temporary.clone();
        let live = live(index);
        let back = resumed(index, &live, id)?;
        if let Some(p) = live.panes.get(id).and_then(|p| p["pane"].as_str()) {
            // An agent that asks learns where it is; only he is taken there.
            if from.is_empty() {
                client::ask(json!({"op": "focus", "pane": p}))?;
            }
            return Ok(p.into());
        }
        resumes = id;
        back
    };
    let (pane, typed) = if place == "--here" {
        let panes = client::panes();
        let p = panes.iter().find(|p| if at.is_empty() { p["focused"] == true } else { p["pane"] == at }).ok_or("no pane to open it in")?;
        // In front is either the shell or, typed there, this very command.
        if p["shell"] != true && !(p["program"] == "ph" && at == from) {
            return Err(format!("{} runs {}, not a shell; open it somewhere else", p["pane"].as_str().unwrap_or(""), p["program"].as_str().unwrap_or("a program")));
        }
        let cd = format!("cd {}", agents::quoted(&folder));
        (p["pane"].as_str().unwrap_or("").to_string(), if command.is_empty() { cd } else { format!("{cd} && {command}") })
    } else {
        let split = if place == "--below" { "v" } else { "h" };
        let op = if place == "--tab" { "newtab" } else { "split" };
        (client::ask(json!({"op": op, "pane": if op == "split" { at } else { "" }, "data": client::b64(split), "cwd": folder, "temporary": temporary, "session": resumes, "parent": if id.starts_with('/') { from } else { "" }}))?, command)
    };
    // Typed into his own shell, as after a restart, so his functions and
    // profiles are there.
    if !typed.is_empty() {
        client::ask(json!({"op": "send", "pane": pane, "data": client::b64(&format!("{typed}\r"))}))?;
    }
    Ok(pane)
}

/// Open a file in his editor, in a shell of its own in `folder`; or with
/// `--here` type its name into pane `at`, for the agent or the command there.
fn open_file(file: &str, folder: &str, place: &str, at: &str) -> Result<String, String> {
    let name = file.strip_prefix(&format!("{folder}/")).unwrap_or(file);
    let plain = name.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-+,@".contains(&b) || !b.is_ascii());
    let name = if plain { name.into() } else { agents::quoted(name) };
    let (pane, text) = if place == "--here" {
        (at.to_string(), format!("{name} "))
    } else {
        let split = if place == "--below" { "v" } else { "h" };
        let op = if place == "--tab" { "newtab" } else { "split" };
        let pane = client::ask(json!({"op": op, "pane": if op == "split" { at } else { "" }, "data": client::b64(split), "cwd": folder}))?;
        (pane, format!("${{VISUAL:-${{EDITOR:-vi}}}} {name}\r"))
    };
    client::ask(json!({"op": "send", "pane": pane, "data": client::b64(&text)})).map(|_| pane)
}

// ---- temporary sessions ----

/// `ph keep [<pane or session>] [--name NAME] [--to DIR]`.
pub fn keep(a: &[String]) -> Result<String, String> {
    let (mut target, mut name, mut to, mut json) = (String::new(), String::new(), String::new(), false);
    let mut it = a.iter();
    while let Some(w) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("{w} needs a value"));
        match w.as_str() {
            "--name" => name = value()?,
            "--to" => {
                // The daemon is in another folder.
                let d = value()?;
                to = std::path::absolute(&d).map_or(d, |d| d.to_string_lossy().into_owned());
            }
            "--json" => json = true,
            o if o.starts_with("--") => return Err(format!("unknown option {o}; {}", rows::usage("keep"))),
            "" => return Err(client::NO_NAME.into()),
            _ => target = w.clone(),
        }
    }
    let panes = client::panes();
    let me = client::my_pane();
    let numbered = format!("p{target}");
    let is = |p: &&Value| match target.as_str() {
        "" if me.is_empty() => p["focused"] == true,
        "" => p["pane"] == me.as_str(),
        t => p["pane"] == t || p["pane"] == numbered.as_str() || p["session"] == t,
    };
    let kept = |folder: &str, more: &str| if json { json!({"folder": folder}).to_string() } else { format!("kept in {}{more}", short(folder)) };
    if let Some(p) = panes.iter().find(is).filter(|p| p["temporary"].is_string() || p["session"] != target.as_str()) {
        let folder = client::ask(json!({"op": "keep", "pane": p["pane"], "name": name, "cwd": to}))?;
        let more = if p["session"].is_null() {
            ""
        } else if p["program"] == "claude" {
            "\nIts agent goes on through a link at the old place. It may ask once before it writes in the new one; /cd there takes it along."
        } else {
            "\nIts agent goes on through a link at the old place."
        };
        return Ok(kept(&folder, more));
    }
    if target.is_empty() {
        return Err("say which pane or session to keep; ph tmp list shows them".into());
    }
    // No pane has it: it was left behind.
    let index = index::update(false)?;
    let s = session(&index, &target)?;
    let key = &s.note.temporary;
    if key.is_empty() {
        return Err(format!("{target} is not temporary"));
    }
    let dir = client::dir();
    let name = temp::title(&name, key);
    let folder = temp::keep_folder(&dir, key, &name, &to)?;
    temp::note(&dir, |notes| {
        for s in index.sessions.iter().filter(|s| s.note.temporary == *key) {
            notes.entry(s.id.clone()).or_default().keep(&name, &folder);
        }
    })?;
    Ok(kept(&folder, ""))
}

/// Something temporary: its key, the pane it is open in, its session, its own
/// folder, the files in that, and when it changed last.
struct Left {
    key: String,
    pane: String,
    session: String,
    folder: String,
    files: usize,
    changed: i64,
}

/// What is open, and the folders that were left behind by a daemon that was
/// stopped for good.
fn left() -> Result<Vec<Left>, String> {
    let (dir, index, panes) = (client::dir(), index::update(false)?, client::panes());
    let root = temp::root(&dir);
    let text = |p: &Value, k: &str| p[k].as_str().unwrap_or("").to_string();
    let mut keys: Vec<String> = std::fs::read_dir(&root).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    keys.extend(panes.iter().map(|p| text(p, "temporary")).filter(|k| !k.is_empty()));
    keys.sort();
    keys.dedup();
    let one = |key: String| {
        let folder = Some(temp::folder(&dir, &key)).filter(|f| Path::new(f).is_dir()).unwrap_or_default();
        // A shell he split off beside it is in there as well.
        let inside = |p: &&Value| p["temporary"] == key.as_str() || (!folder.is_empty() && Path::new(&text(p, "folder")).starts_with(&folder));
        let session = index.sessions.iter().filter(|s| s.note.temporary == key).max_by_key(|s| s.changed);
        let (files, changed) = if folder.is_empty() { (0, 0) } else { temp::contents(&folder) };
        Left { pane: panes.iter().find(inside).map_or(String::new(), |p| text(p, "pane")), session: session.map_or(String::new(), |s| s.id.clone()), changed: changed.max(session.map_or(0, |s| s.changed)), folder, files, key }
    };
    Ok(keys.into_iter().map(one).collect())
}

/// `ph tmp list`: that, and what was discarded and is still held.
pub fn tmp_list(a: &[String]) -> Result<String, String> {
    let (left, dir) = (left()?, client::dir());
    let held = temp::all_held(&dir);
    let goes = |h: &temp::Held| (h.at + temp::HELD - index::now()).max(0);
    if a.iter().any(|w| w == "--json") {
        let of = |l: &Left| json!({"name": temp::name(&l.key), "key": l.key, "pane": Some(&l.pane).filter(|p| !p.is_empty()), "session": l.session, "folder": l.folder, "files": l.files, "changed": l.changed, "held": null});
        let was = |h: &temp::Held| json!({"name": temp::name(&h.key), "key": h.key, "pane": null, "session": h.sessions.last().map_or("", |s| &s.id), "folder": "", "files": temp::held_files(&dir, h), "changed": h.at, "held": goes(h)});
        return Ok(Value::Array(left.iter().map(of).chain(held.iter().map(was)).collect()).to_string());
    }
    if left.is_empty() && held.is_empty() {
        return Ok("nothing temporary is open, left behind or held".into());
    }
    let line = |l: &Left| {
        let at = if l.pane.is_empty() { "left".into() } else { l.pane.clone() };
        format!("{at:<5} {:<34} {:>4}  {}  {}", temp::name(&l.key), age(l.changed), temp::count(l.files), short(&l.folder))
    };
    let was = |h: &temp::Held| format!("held  {:<34} {:>4}  {}  deleted in {}h, ph tmp restore {0}", temp::name(&h.key), age(h.at), temp::count(temp::held_files(&dir, h)), (goes(h) + 3599) / 3600);
    Ok(left.iter().map(line).chain(held.iter().map(was)).collect::<Vec<_>>().join("\n"))
}

/// `ph tmp restore [NAME]`: what was discarded is back in a new tab, the latest
/// if he does not say which. Returns the name of the pane.
pub fn tmp_restore(a: &[String]) -> Result<String, String> {
    client::check_daemon()?;
    let dir = client::dir();
    let is = |h: &temp::Held| a.first().is_none_or(|n| *n == h.key || n == temp::name(&h.key) || h.sessions.iter().any(|s| s.id == *n));
    let h = temp::all_held(&dir).into_iter().find(is).ok_or("nothing like that is held; ph tmp list shows what is")?;
    temp::unhold(&dir, &h)?;
    let pane = client::ask(json!({"op": "newtab", "cwd": temp::folder(&dir, &h.key), "temporary": h.key, "session": h.sessions.last().map_or("", |s| &s.id)}))?;
    if let Some(s) = h.sessions.last() {
        let has = temp::notes(&dir).get(&s.id).is_some_and(|n| !n.level.is_empty());
        client::ask(json!({"op": "send", "pane": pane, "data": client::b64(&(crate::told::again(s.back(), &s.agent, has, false) + "\r"))}))?;
    }
    Ok(pane)
}

/// `7d`, `12h` or `30m`, in seconds.
fn span(s: &str) -> Option<i64> {
    let unit = match s.chars().last()? {
        'm' => 60,
        'h' => 3600,
        'd' => 86400,
        _ => return None,
    };
    s[..s.len() - 1].parse::<i64>().ok().filter(|n| *n >= 0)?.checked_mul(unit)
}

/// `ph tmp clean`: what was left behind and is old is discarded, as if its pane
/// had been closed now.
pub fn tmp_clean(a: &[String], json: bool) -> Result<String, String> {
    let older = match a {
        [] => "7d",
        [o, age] if o == "--older-than" => age,
        _ => return Err(rows::usage("tmp")),
    };
    let age = span(older).ok_or(format!("{older:?} is not an age like 7d, 12h or 30m"))?;
    // Without a daemon nobody can say what the next start brings back.
    client::check_daemon()?;
    let dir = client::dir();
    let old: Vec<Left> = left()?.into_iter().filter(|l| l.pane.is_empty() && index::now() - l.changed >= age).collect();
    let index = index::load();
    for l in &old {
        let of = index.sessions.iter().filter(|s| s.note.temporary == l.key);
        temp::hold(&dir, &l.key, of.map(|s| agents::Session { agent: s.agent.clone(), id: s.id.clone(), resume: resume(s), store: s.store.clone(), name: String::new() }).collect())?;
    }
    if json {
        return Ok(json!({"discarded": old.len()}).to_string());
    }
    Ok(format!("discarded {}, held for a day", if old.len() == 1 { "1 folder".into() } else { format!("{} folders", old.len()) }))
}

// ---- the palette itself ----

/// fzf, in ph's colours. Options of fzf from the environment are for
/// other lists and could change what comes back.
fn fzf(args: &[&str]) -> Result<Command, String> {
    // It draws on stderr and reads the keys from the terminal itself. Without one it waits
    // for ever, also after ph is gone. Stdout is no sign: `d=$(ph project)` is how it is used.
    if !std::io::stderr().is_terminal() || std::fs::File::open("/dev/tty").is_err() {
        return Err("this list is to pick from and needs a terminal; ph keys --json and ph find --projects print theirs".into());
    }
    let c = look::THEME;
    let hex = |c: Rgb| format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
    let dark = |c: Rgb| hex(look::mix((16, 14, 24), c, 0.22));
    let colours = format!(
        "bg:-1,fg:-1,gutter:-1,bg+:{},fg+:#ffffff,hl:{},hl+:{},prompt:{},pointer:{},query:-1,info:{},spinner:{},header:#8a86a0,border:{},scrollbar:{}",
        dark(c[0]), hex(c[1]), hex(c[1]), hex(c[0]), hex(c[1]), hex(c[2]), hex(c[2]), hex(look::mix((40, 36, 60), c[0], 0.4)), hex(c[0])
    );
    let mut cmd = Command::new("fzf");
    // After an Escape it waits 100 ms for the rest of a key, so the list stood there for that long. ph hands over each key whole.
    cmd.env("FZF_DEFAULT_OPTS", "").env_remove("FZF_DEFAULT_OPTS_FILE").env("ESCDELAY", "10");
    cmd.args(["--ansi", "--layout=reverse", "--info=inline-right", "--pointer=▌", "--delimiter=\t", "--with-nth=2..", "--with-shell=/bin/sh -c", "--color", &colours]);
    cmd.args(["--preview-window=right,50%,border-left,wrap,<100(down,50%,border-top,wrap)"]).args(args);
    Ok(cmd)
}

/// Run fzf: the key that ended it ("" for Enter) and the id of the line, or
/// None if he left without one.
fn pick(cmd: Command, input: &str) -> Result<Option<(String, String)>, String> {
    let input = input.to_string();
    pick_from(cmd, move |w| {
        let _ = w.write_all(input.as_bytes());
    })
}

/// The same over lines that `input` writes while fzf is up already.
fn pick_from(mut cmd: Command, input: impl FnOnce(&mut std::process::ChildStdin) + Send + 'static) -> Result<Option<(String, String)>, String> {
    cmd.arg("--print-query");
    Ok(picked(cmd, input)?.map(|(_, key, line)| (key, line[0].clone())).filter(|p| !p.1.is_empty()))
}

/// The same, with --print-query: what was typed, the key, and the parts of the line, of which
/// the first is the id. It is empty if there was no line.
fn picked(mut cmd: Command, input: impl FnOnce(&mut std::process::ChildStdin) + Send + 'static) -> Result<Option<(String, String, Vec<String>)>, String> {
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "the finder needs fzf: brew install fzf".to_string(),
        _ => format!("cannot run fzf: {e}"),
    })?;
    if let Some(mut i) = child.stdin.take() {
        // Nobody waits for the rest of the lines once he has picked one.
        std::thread::spawn(move || input(&mut i));
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    // 1 is no line to pick, 130 is Escape.
    match out.status.code() {
        Some(0 | 1) => {
            let mut lines = text.lines().map(String::from);
            let (typed, key, line) = (lines.next(), lines.next(), lines.next());
            let mut line: Vec<String> = line.unwrap_or_default().split('\t').map(String::from).collect();
            line[0] = line[0].trim().into();
            Ok(typed.map(|t| (t, key.unwrap_or_default(), line)))
        }
        Some(130) => Ok(None),
        _ => Err("fzf failed".into()),
    }
}

/// Where a key opens what is picked: the letters of `C-a s` and `C-a i`
/// (which a terminal sends as Tab).
fn place(key: &str) -> &'static str {
    match key {
        "ctrl-s" => "--right",
        "tab" => "--below",
        "ctrl-o" => "--here",
        _ => "--tab",
    }
}

fn exe() -> String {
    agents::quoted(&std::env::current_exe().map_or("ph".into(), |p| p.to_string_lossy().into_owned()))
}

/// `ph finder [--pane P]`: fzf over `ph find`. P is the pane that results open
/// next to, when it is in a popup. `typed`: what stands in its line at first.
pub fn finder(a: &[String], typed: &str) -> i32 {
    let run = || -> Result<(), String> {
        let at = if a.first().is_some_and(|w| w == "--pane") { a.get(1).cloned().unwrap_or_default() } else { client::my_pane() };
        let folder = client::panes().iter().find(|p| p["pane"] == at.as_str()).and_then(|p| p["folder"].as_str().map(String::from));
        let folder = folder.or(std::env::current_dir().ok().map(|d| d.to_string_lossy().into_owned())).unwrap_or_default();
        let here = index::project_of(&folder);
        let ph = exe();
        // fzf says no more than its prompt about where he is, so the prompt is
        // the state: what is listed, and whether only of this project.
        let list = format!(
            "case $FZF_PROMPT in *projects*) set -- --projects;; *) set -- --sessions;; esac; case $FZF_PROMPT in *here*) set -- \"$@\" --project {};; esac; case $FZF_PROMPT in *all*) set -- \"$@\" --all;; esac; {ph} find --for-finder --pane {} \"$@\" -- {{q}}",
            agents::quoted(&here),
            agents::quoted(&at)
        );
        // All is searched by us. fzf goes through the few projects as well, which is at
        // once and lights what hit, and leaves them in our order.
        let go = |to: &str| format!("change-prompt({to}> )+{}+reload:{list}", if to.starts_with("projects") { "enable-search" } else { "disable-search" });
        let switch = |key: &str, cases: &[(&str, &str)]| {
            let arms: String = cases.iter().map(|(from, to)| format!("'{from}> ') cat <<'PH'\n{}\nPH\n;; ", go(to))).collect();
            format!("{key}:transform:case $FZF_PROMPT in {arms}esac")
        };
        let kinds = switch("ctrl-t", &[("find", "projects"), ("find here", "projects"), ("find all", "projects"), ("find all here", "projects"), ("projects", "find")]);
        let only = switch("ctrl-r", &[("find", "find here"), ("find here", "find"), ("find all", "find all here"), ("find all here", "find all")]);
        let all = switch("ctrl-e", &[("find", "find all"), ("find here", "find all here"), ("find all", "find"), ("find all here", "find here")]);
        let cmd = fzf(&[
            "--disabled",
            "--ignore-case",
            "--no-sort",
            "--with-nth=2", // after that is what the line was found for
            "--prompt=find> ",
            &format!("--query={typed}"),
            "--header=first type @ agents (project=… harness=…) · / files · ! what waited · > commands · ? keys\nenter tab · ^s right · ^i below · ^o here\n^t projects · ^r this project · ^e agents' own too",
            &format!("--preview={ph} show {{1}} --for-finder -- {{q}}"),
            "--bind", &if typed.is_empty() { format!("start:reload:{ph} index > /dev/null; {list}") } else { format!("start:hide-preview+reload:{list}") },
            // A key's row says all there is of it, and there are many.
            "--bind", &format!("change:transform[case {{q}} in '>'*|'?'*) echo hide-preview;; *) echo show-preview;; esac]+reload:{list}"),
            "--bind", &kinds,
            "--bind", &only,
            "--bind", &all,
        ])?;
        let mut cmd = cmd;
        cmd.arg("--print-query");
        // The key with the prompt, since an empty list has no line that says which it was.
        cmd.args(["enter", "ctrl-s", "tab", "ctrl-o"].map(|key| format!("--bind={key}:transform:echo \"print({key} $FZF_PROMPT)+accept\"")));
        let Some((typed, key, line)) = picked(cmd, |_| ())? else { return Ok(()) };
        let (key, list) = key.split_once(' ').unwrap_or((&key, ""));
        let part = |i: usize| line.get(i).cloned().unwrap_or_default();
        let mut id = part(0);
        // The list follows what he types a moment later, and he may be faster:
        // then the line under the cursor was found for something else, and the first
        // of those that he asked for is it, in the same list. That the line fits too says
        // nothing, since nearly every one does with gaps.
        if !typed.trim().is_empty() && (id.is_empty() || part(2) != draw::plain(&typed)) {
            let is = |w: &str| list.contains(w);
            let (projects, project) = (is("projects"), if is("here") { here } else { String::new() });
            let q = Query { words: Filter::new(&typed).words, typed, pane: at.clone(), all: is("all"), project, projects, palette: true, ..Default::default() };
            let now = if projects { hits(&q, &index::load()) } else { palette(&q) };
            id = now.into_iter().next().ok_or("nothing matches")?.id;
        }
        if let Some(pane) = id.strip_prefix("pane:") {
            return client::ask(json!({"op": "focus", "pane": pane})).map(|_| ());
        }
        if let Some(key) = id.strip_prefix("key:") {
            return client::ask(json!({"op": "press", "data": client::b64(key)})).map(|_| ());
        }
        if id.is_empty() || id.starts_with("note:") {
            return Ok(());
        }
        let pane = if Path::new(&id).is_file() { open_file(&id, &folder, place(key), &at)? } else { open_at(&index::load(), &id, place(key), &at, "")? };
        follow(a, &pane)
    };
    match run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("ph: {e}");
            1
        }
    }
}

/// He picked it, so he goes there. In ph's own popup (`--pane`) the daemon knows that it is him, and
/// in a shell the pane asks, which takes nobody along.
fn follow(a: &[String], pane: &str) -> Result<(), String> {
    if a.first().is_some_and(|w| w == "--pane") { Ok(()) } else { client::ask(json!({"op": "focus", "pane": pane})).map(|_| ()) }
}

/// fzf over the projects: the key that ended it and the project's folder. The
/// first is the folder that all of them are in, and it is there at once, so
/// that Enter goes there. The rest follows when the index is read, as it is.
/// Then the index is brought up to date and the list made of it takes the
/// place of the first one, in one go (`reload-sync`), so a new project is there
/// without opening the picker again. What he typed stays.
fn projects_in_fzf(header: &str, args: &[&str]) -> Result<Option<(String, String)>, String> {
    let mut cmd = fzf(&["--prompt=projects> ", &format!("--header={header}"), &format!("--preview={} show {{1}} --for-finder", exe())])?;
    // Once only: a reload ends with `load` too.
    cmd.args(args).arg(format!("--bind=load:unbind(load)+reload-sync:{} project --list", exe()));
    pick_from(cmd, move |w| {
        let root = index::root();
        let head = root_row(&root);
        let _ = w.write_all(head.as_bytes());
        let mut index = index::load();
        if index.sessions.is_empty() {
            index = index::update(false).unwrap_or(index);
        }
        let _ = w.write_all(&project_list(&index, &root).as_bytes()[head.len()..]);
    })
}

/// The line of the folder his projects are in, or nothing if there is none.
fn root_row(root: &str) -> String {
    let paint = Paint::new(true);
    if root.is_empty() { String::new() } else { format!("{root}\t     {} {} {}\n", paint.dim("folder"), paint.theme(0, &format!("{:<18}", base(root))), short(root)) }
}

/// The lines of the project picker. `root` is the first; if nobody knew it, it
/// is found in the index.
fn project_list(index: &Index, root: &str) -> String {
    let root = if root.is_empty() { index::root_of(index) } else { root.to_string() };
    let q = Query { projects: true, palette: true, ..Default::default() };
    let rest: String = hits(&q, index).iter().filter(|h| h.id != root).map(|h| format!("{}\t{}\n", h.id, h.line)).collect();
    root_row(&root) + &rest
}

/// `ph project --list`, which the picker runs: the list again, once the
/// index is up to date. `ph index` does that in a process group of its own, so
/// that it gets to the end if he has picked by then.
fn project_list_anew() -> i32 {
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe).arg("index").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).status();
    }
    let list = project_list(&index::load(), &index::root());
    let _ = std::io::stdout().write_all(list.as_bytes()); // he may have left
    0
}

/// The folders a quick prompt can go to, with fzf: `first`, then the folder of
/// pane `at`, those of the sessions that are open, and all projects. Returns its
/// path, or "" for `first`, or None if he left without one.
pub fn pick_folder(at: &str, first: (&str, &str), args: &[&str]) -> Result<Option<String>, String> {
    let (index, panes) = (index::update(false)?, client::panes());
    let root = temp::root(&client::dir());
    let paint = Paint::new(true);
    let row = |what: &str, name: &str, says: &str| format!("     {} {} {says}", paint.dim(&format!("{what:<6}")), paint.theme(0, &format!("{name:<18}")));
    let mut all = vec![("first".to_string(), row("", first.0, &paint.dim(first.1)))];
    let here = panes.iter().filter(|p| p["pane"] == at).map(|p| ("here", p));
    let open = panes.iter().filter(|p| p["session"].is_string()).map(|p| ("open", p));
    for (what, f) in here.chain(open).filter_map(|(w, p)| Some((w, p["folder"].as_str()?))) {
        if !Path::new(f).starts_with(&root) && !f.is_empty() && !all.iter().any(|a| a.0 == f) {
            all.push((f.into(), row(what, base(f), &short(f))));
        }
    }
    let q = Query { projects: true, palette: true, ..Default::default() };
    for h in hits(&q, &index) {
        if !all.iter().any(|a| a.0 == h.id) {
            all.push((h.id, h.line));
        }
    }
    let list: String = all.iter().map(|(id, line)| format!("{id}\t{line}\n")).collect();
    let mut cmd = fzf(&["--prompt=folder> ", "--preview-window=hidden", "--tiebreak=index", "--bind=ctrl-o:abort", "--expect=tab"])?;
    let picked = pick({ cmd.args(args); cmd }, &list)?;
    Ok(picked.map(|p| if p.1 == "first" { String::new() } else { p.1 }))
}

/// `ph move-to --pane P`: pick a folder, in the popup, and move the temporary
/// session of P there, as `ph keep` does.
pub fn move_to(a: &[String]) -> Result<String, String> {
    let (at, under) = (a.get(1).cloned().unwrap_or_default(), a.last().cloned().unwrap_or_default());
    if let Some(to) = pick_folder(&under, ("kept", "~/.ph/kept, in no project"), &[])? {
        client::ask(json!({"op": "keep", "pane": at, "cwd": to}))?;
    }
    Ok(String::new())
}

/// `ph project`: pick a project. Enter prints its folder, for a shell function
/// to go there; the finder's other keys open it, and ctrl-t in a new tab. In ph's own
/// popup (`--pane P`, the pane in front) Enter is the new tab.
pub fn project(a: &[String]) -> i32 {
    if a.first().is_some_and(|w| w == "--list") {
        return project_list_anew();
    }
    let run = || -> Result<Option<String>, String> {
        let from = a.get(1).filter(|_| a[0] == "--pane");
        let (header, args): (_, &[&str]) = if from.is_some() { ("enter a new tab · ^s right · ^i below", &["--expect=ctrl-s,tab"]) } else { ("enter go there · ^t tab · ^s right · ^i below", &["--height=60%", "--expect=ctrl-t,ctrl-s,tab"]) };
        let Some((key, id)) = projects_in_fzf(header, args)? else { return Ok(None) };
        if key.is_empty() && from.is_none() {
            return Ok(Some(id));
        }
        open_at(&index::load(), &id, place(&key), from.unwrap_or(&client::my_pane()), "").and_then(|p| follow(a, &p)).map(|_| None)
    };
    match run() {
        Ok(Some(folder)) => {
            println!("{folder}");
            0
        }
        Ok(None) if a.first().is_some_and(|w| w == "--pane") => 0, // his popup closes
        Ok(None) => 1, // so that `cd "$(ph project)"` after && does nothing
        Err(e) => {
            eprintln!("ph: {e}");
            1
        }
    }
}

// `ph setup`: everything ph needs outside itself, in one place, by flags or by
// asking: the shader and the line in the Ghostty config, the prompt's colours
// and the lines in .zshrc, Neovim's keys, what his agents read about ph, the app
// that shows notifications, four hooks by which Claude Code says when it has ended
// a turn and which subagent asks, the rules by which it asks before five acts (permit.rs), his own hook that
// shows them too, and the folder that Claude Code must trust. A profile is a word for some of its flags; what he chose is kept as
// flags too, in setup.conf. The configs are the owner's, so each is changed only when he says so.
// Every piece answers two questions, how it stands with the changes that would put it right
// (`look`), and the changes that take it out (`back`); to show, ask, do and undo is the same
// for all (setup/files.rs). Not here: what is in his files (setup/ghostty.rs, zshrc.rs,
// agents.rs), what the shader is told (fx.rs), the app itself (notify/cli.rs), and what a
// logo is (marks.rs).
mod agents;
mod files;
mod ghostty;
mod zshrc;

use crate::client;
use crate::fx;
use crate::lead;
use crate::marks;
use crate::notify;
use crate::proc;
use files::{Change, carry, comment, delete, folder, home, ours, read, short, tidy, told, write};
use serde_json::Value;
use std::fs;
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const NVIM: &str = include_str!("../shell/nvim.lua");
const PROMPT: &str = include_str!("../shell/prompt.zsh");
const USAGE: &str = "ph setup [--check | minimal | standard | full | --again] [FLAG...]
  FLAG: --shader --ghostty --prompt --zshrc --neovim --agents --notify --hook --trust, or --all of them
        --sign or --ad-hoc, --notifications (with --notify)
        --zshrc-prompt --zshrc-cdp --zshrc-tmux (one part of --zshrc)
ph setup --phantom
ph setup --undo [shader ghostty prompt zshrc neovim agents notify hook] | phantom";
/// A word for some flags. What is in none of them: a cdp of his own is
/// replaced only by his yes, and the look's defaults are what ph has anyway.
const PROFILES: [(&str, &str); 3] = [
    ("minimal", "--shader --prompt"),
    ("standard", "--shader --ghostty --prompt --zshrc --neovim --agents"),
    ("full", "--shader --ghostty --prompt --zshrc --neovim --agents --notify --sign --notifications --hook --trust"),
];
const AD_HOC: &str = "Signed ad hoc means signed by nobody: fine on the Mac it was built on, but software that guards\na company's Mac may stop it.";
const LEFT: &str = "\nWhat is left of ph is its programs, and ~/.ph with your settings, logs and temporary work. To be rid of all of it:

  ph kill-server --force   ends every pane, with all agents and the phantom
  make uninstall           in ph's repository: takes out what make install put there
  rm -rf ~/.ph             look first at ~/.ph/kept and ~/.ph/tmp, where work of yours may be";
const RELOAD: &str = "The first time: reload Ghostty's config (cmd+shift+,), open a new window and run ph in it.\nAfter that ph does it by itself: a window with an older shader gets this one when ph starts in it.";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Piece {
    Shader,
    Ghostty,
    Prompt,
    /// The three parts of .zshrc are one flag, but he is asked for each.
    Colours,
    Cdp,
    Tmux,
    Neovim,
    Agents,
    Notify,
    Hook,
    Trust,
}
use Piece::*;

const ALL: [Piece; 11] = [Shader, Ghostty, Prompt, Colours, Cdp, Tmux, Neovim, Agents, Notify, Hook, Trust];

/// How to do a piece, where there is more than one way.
#[derive(Default)]
struct How {
    /// Sign the app for notifications with his identity. None: ask, if we can.
    sign: Option<bool>,
    banners: bool,
    /// He has said that ph's cdp may take the place of his own.
    replace: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Done,
    Missing,
    Differs,
    NotApplicable,
}
use State::*;

/// How a piece stands, what there is to know of it, and what would put it right. One that is
/// not done and has no changes is his to do by hand, and `about` says how.
struct Look {
    state: State,
    about: String,
    changes: Vec<Change>,
}

impl Look {
    fn new(state: State, about: String) -> Look {
        Look { state, about, changes: Vec::new() }
    }
}

impl Piece {
    fn flag(self) -> &'static str {
        match self {
            Shader => "shader",
            Ghostty => "ghostty",
            Prompt => "prompt",
            Colours | Cdp | Tmux => "zshrc",
            Neovim => "neovim",
            Agents => "agents",
            Notify => "notify",
            Hook => "hook",
            Trust => "trust",
        }
    }

    /// The pieces that a flag without its dashes means.
    fn named(word: &str) -> Vec<Piece> {
        ALL.into_iter().filter(|p| p.flag() == word || p.name().replace(' ', "-") == word).collect()
    }

    fn name(self) -> &'static str {
        match self {
            Colours => "zshrc prompt",
            Cdp => "zshrc cdp",
            Tmux => "zshrc tmux",
            _ => self.flag(),
        }
    }

    fn what(self) -> &'static str {
        match self {
            Shader => "lines, tabs and states drawn as light in Ghostty",
            Ghostty => "has Ghostty load that shader",
            Prompt => "ph's colours for a powerlevel10k prompt",
            Colours => "loads those colours in every pane of ph",
            Cdp => "cdp goes to a project that you pick",
            Tmux => "a shell in a pane of ph does not attach to tmux; that line is yours to change",
            Neovim => "C-h/j/k/l leave Neovim at its edge into the next pane",
            Agents => "Claude Code, Codex and Copilot know that they are in ph, and how to use it",
            Notify => "the app that shows a notification when an agent needs you",
            Hook => "one notification, not two, when Claude Code needs you and a hook of yours says so as well",
            Trust => "Claude Code trusts the new folders of the quick prompt",
        }
    }

    /// What it cannot do without.
    fn needs(self) -> Option<Piece> {
        match self {
            Ghostty => Some(Shader),
            Colours => Some(Prompt),
            _ => None,
        }
    }
}

/// Whether ph is told to live elsewhere than in `~/.ph`, as the staging copy and
/// a test are. Setup then writes in that folder and nowhere else: his own
/// configs belong to the real ph.
fn apart() -> bool {
    client::dir().trim_end_matches('/') != format!("{}/.ph", home())
}

fn kept_out(p: Piece) -> bool {
    apart() && !matches!(p, Shader | Prompt)
}

// ---- notifications ----

/// The identity to sign with, if he wants that. Names it first, and what will
/// happen: it is his keychain.
fn identity(how: &mut How) -> Option<notify::cli::Identity> {
    if how.sign == Some(false) {
        println!("The app stays signed ad hoc. {AD_HOC}");
        return None;
    }
    let id = match notify::cli::identity() {
        Ok(id) => id,
        Err(why) => {
            println!("The app stays signed ad hoc: {why}. {AD_HOC}");
            return None;
        }
    };
    println!("Your keychain has one identity to sign the app with:\n\n  {}\n\ncodesign puts that name into the copy of the app in {}. macOS may show a window,\n\"codesign wants to sign using key ... in your keychain\". That is this step: type the password\nof your Mac and click Always Allow, or Allow to be asked again the next time.", id.name, short(&client::dir()));
    if how.sign.is_none() {
        let yes = terminal() && choose("sign it with that? [y/N] ", &["yes", "no"], "no").as_deref() == Some("yes");
        if !yes {
            println!("Not signed with it{}. {AD_HOC}", if terminal() { "" } else { ": --sign does that" });
        }
        how.sign = Some(yes);
    }
    how.sign.filter(|y| *y).map(|_| id)
}

fn banners(how: &mut How) -> Result<String, String> {
    use notify::cli;
    let app = cli::app();
    // Asked to sign what nobody has signed: once more, if there is someone.
    let again = how.sign == Some(true) && cli::ad_hoc(&app) && cli::identity().is_ok();
    let mut said = if app_state().0 == Done && !again {
        format!("already there, not changed: {}\n", short(&app))
    } else {
        if cli::source().is_none() {
            if !cli::repository() {
                return Err(app_state().1);
            }
            println!("building the app: make helper");
            cli::build()?;
        }
        let from = cli::source().unwrap_or_default();
        cli::install(&from, identity(how).as_ref(), stopped)? + "\n"
    };
    said += &carry(&agents::hooks()?.0, true)?;
    if how.banners && cli::setting("mode") != "on" {
        cli::change("mode=on")?;
        said += "notifications are on (ph set mode=on); ph set mode=log only writes them down\n";
    }
    if how.banners {
        said += "The first time you click a notification, macOS asks once whether φactory may control Ghostty. Click Allow:\nthat is how the window with ph comes to the front. If you do not, Ghostty comes forward as it stands.\n";
    }
    Ok(said)
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

fn terminal() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn trust_step() -> String {
    format!("cd {} && claude     (say yes to its question, then /exit)", short(&client::dir()))
}

// ---- each piece ----

/// How the app that shows notifications stands.
fn app_state() -> (State, String) {
    let app = short(&notify::cli::app());
    match (notify::cli::installed(), notify::cli::setting("mode").as_str()) {
        (Some(false), _) => (Differs, format!("{app} is from another ph")),
        (Some(true), mode) => match (notify::cli::refused(), mode) {
            (Some(word), _) => (Differs, format!("{app} is there, but macOS says: {word}")),
            (_, "on") => (Done, app),
            _ => (Done, format!("{app}\nNotifications are only written down, not sent, until you say ph set mode=on")),
        },
        _ if notify::cli::source().is_some() => (Missing, format!("not in {} yet", short(&client::dir()))),
        _ if notify::cli::repository() => (Missing, "not built yet".into()),
        _ => (Missing, "this ph came without its app. In ph's repository, make install puts it beside ph\n(make helper only builds it)".into()),
    }
}

fn state(p: Piece) -> (State, String) {
    look(p).map_or_else(|e| (Differs, e), |l| (l.state, l.about))
}

/// Files that only ph writes: `main` says whether they were ever there, `old` can go.
fn files_of_ours(main: &str, want: Vec<(String, String)>, old: Vec<String>) -> Look {
    let first = short(&want[0].0);
    let changes: Vec<Change> = want.into_iter().filter(|(f, t)| fs::read_to_string(f).ok().as_ref() != Some(t)).map(|(f, t)| Change::Ours(f, t)).chain(old.into_iter().map(Change::Delete)).collect();
    let (state, about) = match (changes.is_empty(), Path::new(main).exists()) {
        (true, _) => (Done, first),
        (_, true) => (Differs, format!("{} is from another ph", short(main))),
        _ => (Missing, format!("no {}", short(main))),
    };
    Look { state, about, changes }
}

fn look(p: Piece) -> Result<Look, String> {
    Ok(match p {
        _ if kept_out(p) => Look::new(NotApplicable, format!("this ph lives in {} and sets up nothing outside it", short(&client::dir()))),
        Shader => ghostty::shader(),
        Ghostty => ghostty::line()?,
        Prompt => files_of_ours(&ours("prompt.zsh"), vec![(ours("prompt.zsh"), PROMPT.into())], Vec::new()),
        Colours | Cdp | Tmux if zshrc::none() => Look::new(NotApplicable, "you do not use zsh".into()),
        Colours => zshrc::colours()?,
        Cdp => zshrc::cdp()?,
        Tmux => zshrc::tmux()?,
        Neovim => neovim()?,
        Agents => agents::rules()?,
        Notify => {
            let (state, about) = app_state();
            match agents::hooks() {
                _ if state != Done => Look::new(state, about),
                Ok((changes, what)) if !changes.is_empty() => Look { state: Differs, about: what, changes },
                Err(e) => Look::new(Differs, e),
                _ => Look::new(Done, about),
            }
        }
        Hook => agents::own_hook(),
        Trust => match agents::trusted() {
            _ if !on_path("claude") => Look::new(NotApplicable, "claude is not on your PATH".into()),
            Some(d) => Look::new(Done, format!("{} is trusted, and with it all below it", short(&d))),
            None => Look::new(Missing, format!("Claude Code will ask in every new folder in {}", short(&ours("tmp")))),
        },
    })
}

fn nvim() -> String {
    format!("{}/nvim", folder("XDG_CONFIG_HOME", format!("{}/.config", home())))
}

/// The file in his Neovim config that asks ph to move, if one does.
fn moves(dir: &Path, deep: usize) -> Option<String> {
    let mut all: Vec<_> = fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).collect();
    all.sort();
    all.into_iter().find_map(|p| {
        if p.is_dir() {
            return if deep > 0 { moves(&p, deep - 1) } else { None };
        }
        let asks = |l: &str| !l.trim_start().starts_with("--") && !l.trim_start().starts_with('"') && l.contains("move") && ["ph move", "'ph'", "\"ph\""].iter().any(|w| l.contains(w));
        let config = p.extension().is_some_and(|e| e == "lua" || e == "vim");
        (config && fs::read_to_string(&p).is_ok_and(|t| t.lines().any(asks))).then(|| p.to_string_lossy().into_owned())
    })
}

fn neovim() -> Result<Look, String> {
    if !Path::new(&nvim()).is_dir() {
        return Ok(Look::new(NotApplicable, format!("no {}", short(&nvim()))));
    }
    let file = nvim_file();
    let text = read(&file)?;
    if text.starts_with(NVIM_OURS) {
        return Ok(files_of_ours(&file, vec![(file.clone(), NVIM.into())], Vec::new()));
    }
    Ok(match moves(Path::new(&nvim()), 4) {
        Some(f) => Look::new(Done, told(&f)),
        None if text.is_empty() => Look { changes: vec![Change::Ours(file, NVIM.into())], ..Look::new(Missing, format!("nothing in {} asks ph to move", short(&nvim()))) },
        None => Look::new(Differs, format!("{} is there and is not from ph setup, so it stays as it is", short(&file))),
    })
}

fn nvim_file() -> String {
    format!("{}/after/plugin/ph.lua", nvim())
}

/// How our file for Neovim begins.
const NVIM_OURS: &str = "-- Written by `ph setup";

/// What there is to say beside the changes of a piece, before and after them.
fn note(p: Piece) -> String {
    match p {
        Shader => format!("{}\n", ghostty::TAB_NOTE),
        Ghostty => ghostty::note().into(),
        Colours => "At the end, so after powerlevel10k, which sets its own colours when it is loaded.\n".into(),
        Hook => "One of the two tells you then: with hook=skip your hook, and ph only of errors, logins and other agents; with hook=send ph.\n".into(),
        _ => String::new(),
    }
}

/// What `apply` would do, for the question.
fn plan(p: Piece) -> String {
    let changes = match p {
        // Also while the app itself is still missing.
        Notify => agents::hooks().map(|h| h.0),
        _ => look(p).map(|l| l.changes),
    }
    .unwrap_or_default();
    let all = files::plan(&changes);
    match p {
        Notify if app_state().0 == Done => all,
        Notify => format!("{}copy it to {}, sign it, and start it once, so that macOS asks you whether it may send notifications\n{all}", if notify::cli::source().is_none() { "build the app (make helper), " } else { "" }, short(&notify::cli::app())),
        Trust => format!("start claude once in {}, where you say yes to its question and leave with /exit", short(&client::dir())),
        _ if all.is_empty() => all,
        _ => all + &note(p),
    }
}

/// Do a piece.
fn apply(p: Piece, how: &mut How) -> Result<String, String> {
    let l = match look(p) {
        Err(_) if p == Notify => Look::new(Differs, String::new()),
        l => l?,
    };
    match (p, l.state) {
        (_, NotApplicable) => Ok(format!("nothing to do: {}\n", l.about)),
        // The app may still be unsigned, and he may want notifications on.
        (Notify, _) => banners(how),
        (_, Done) => Ok(format!("already there, not changed: {}\n", l.about)),
        (Trust, _) => trust(),
        (Tmux, _) => Ok(format!("only you can do this: {}\n", l.about)),
        (Cdp, Differs) if !how.replace => Ok(format!("not changed: {}\nph setup asks whether ph's may take its place.\n", l.about)),
        _ if l.changes.is_empty() => Err(l.about),
        _ => Ok(carry(&l.changes, true)? + &note(p)),
    }
}

fn trust() -> Result<String, String> {
    if !terminal() {
        return Ok(format!("only you can do this, in a terminal, once:\n\n  {}\n", trust_step()));
    }
    let dir = client::dir();
    fs::create_dir_all(&dir).map_err(|e| format!("cannot make {dir}: {e}"))?;
    println!("starting claude in {}. Say yes to its question, then leave with /exit.", short(&dir));
    Command::new("claude").current_dir(&dir).status().map_err(|e| format!("cannot start claude: {e}"))?;
    match agents::trusted() {
        Some(d) => Ok(format!("{} is trusted now, and with it all below it\n", short(&d))),
        None => Err(format!("{} is still not trusted. Once more, or by hand:\n\n  {}", short(&dir), trust_step())),
    }
}

/// The changes that take a piece out, and what is left for him to do.
fn back(p: Piece) -> Result<(Vec<Change>, String), String> {
    let all = match p {
        _ if kept_out(p) => Vec::new(),
        Shader => ghostty::no_shader(),
        Ghostty => return ghostty::no_line(),
        Prompt => match zshrc::loads_prompt()? {
            // Without the file, that line is an error in every new pane.
            Some(f) => return Ok((Vec::new(), format!("{} is not deleted: {} loads it, in a line of your own. Take that out first\n", short(&ours("prompt.zsh")), told(&f)))),
            None => vec![Change::Delete(ours("prompt.zsh"))],
        },
        Colours => zshrc::no_colours()?,
        Cdp => zshrc::no_cdp()?,
        Neovim if read(&nvim_file())?.starts_with(NVIM_OURS) => vec![Change::Delete(nvim_file())],
        Agents => agents::no_rules()?,
        Notify => {
            // Without ph's notifications his own hook has to tell him again.
            let mut all = agents::no_own_hook();
            all.extend(agents::no_hooks()?);
            if Path::new(&notify::cli::app()).exists() && notify::cli::setting("mode") == "on" {
                all.push(Change::Set("mode=log"));
            }
            all
        }
        Hook => agents::no_own_hook(),
        Neovim | Tmux | Trust => Vec::new(),
    };
    Ok((all, String::new()))
}

/// Take a piece out. Empty if there was nothing.
fn take_out(p: Piece) -> Result<String, String> {
    let (all, left) = back(p)?;
    let mut said = carry(&all, false)? + &left;
    if p == Neovim && !said.is_empty() {
        // The folders, if they were made for it: one with a file in it stays.
        let _ = fs::remove_dir(format!("{}/after/plugin", nvim())).and_then(|_| fs::remove_dir(format!("{}/after", nvim())));
    }
    if p == Notify && !kept_out(p) {
        let app = notify::cli::app();
        match fs::remove_dir_all(&app) {
            Ok(()) => said += &format!("deleted {}\n", short(&app)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{said}cannot delete {}: {e}", short(&app))),
        }
    }
    Ok(said)
}

/// Every file of his that a piece may change.
fn his_files() -> Vec<String> {
    if apart() {
        return Vec::new();
    }
    [zshrc::rc()].into_iter().chain(ghostty::all_configs()).chain(agents::instructions()).chain(agents::other_instructions()).chain(agents::settings()).collect()
}

// ---- the command ----

/// He pressed Ctrl-C. Nothing stops in the middle of a change: the piece in
/// hand is finished, or was not begun, and then we stop.
static STOPPED: AtomicBool = AtomicBool::new(false);

fn stopped() -> bool {
    STOPPED.load(Ordering::Relaxed)
}

extern "C" fn on_stop(_: libc::c_int) {
    STOPPED.store(true, Ordering::Relaxed);
}

fn catch_stop() {
    // SAFETY: sigaction with a handler that only stores to an atomic. No
    // SA_RESTART, so that the read of an answer ends too.
    unsafe {
        let mut a: libc::sigaction = std::mem::zeroed();
        a.sa_sigaction = on_stop as *const () as libc::sighandler_t;
        libc::sigaction(libc::SIGINT, &a, std::ptr::null_mut());
    }
}

/// A line that he types, or none at the end of the input or on Ctrl-C. Not
/// read_line, which goes on after a signal.
fn answer() -> Option<String> {
    let mut b = [0u8; 1024];
    // SAFETY: read into a local buffer.
    let n = unsafe { libc::read(0, b.as_mut_ptr().cast(), b.len()) };
    (n > 0 && !stopped()).then(|| String::from_utf8_lossy(&b[..n as usize]).trim().to_lowercase())
}

/// Ask until the answer is one of `words`, or begins one. Enter is `default`.
fn choose(question: &str, words: &[&str], default: &str) -> Option<String> {
    loop {
        say(question);
        match answer() {
            None => {
                STOPPED.store(true, Ordering::Relaxed);
                return None;
            }
            Some(a) if a.is_empty() => return Some(default.into()),
            Some(a) => match words.iter().find(|w| w.starts_with(&a)) {
                Some(w) => return Some(w.to_string()),
                None if words.len() == 2 => println!("  y or n"),
                None => println!("  {}", words.join(", ")),
            },
        }
    }
}

fn say(text: &str) {
    print!("{text}");
    let _ = std::io::stdout().flush();
}

/// `text` with every line after the first moved in under it.
fn under(text: &str, by: usize) -> String {
    text.trim_end().replace('\n', &format!("\n{:by$}", "")).replace(&format!("\n{:by$}\n", ""), "\n\n")
}

/// The command that does these pieces.
fn command(pieces: &[Piece]) -> String {
    let mut flags: Vec<String> = pieces.iter().map(|p| format!(" --{}", p.flag())).collect();
    flags.dedup();
    format!("ph setup{}", flags.concat())
}

/// What puts a piece right that is not: a flag, or his own hand.
fn fix(p: Piece, s: State) -> Option<String> {
    // For who has not chosen yet: each piece by itself, and the way that asks no keychain.
    let new = remembered().is_err();
    let ad_hoc = if new { " --ad-hoc" } else { "" };
    match (p, s) {
        (_, Done | NotApplicable) => None,
        (Cdp, Differs) => Some("ph setup (it asks whether ph's may take its place)".into()),
        (Tmux, _) => Some("by hand".into()),
        (Trust, _) => Some(format!("ph setup --trust, or {}", trust_step())),
        (Notify, _) if notify::cli::source().is_none() && !notify::cli::repository() => Some(format!("make install in ph's repository, then ph setup --notify{ad_hoc}")),
        (Hook, Differs) => Some("ph set mode=on hook=send".into()),
        (Notify, _) => Some(format!("ph setup --notify{ad_hoc}")),
        _ if new => Some(format!("ph setup --{}", p.name().replace(' ', "-"))),
        _ => Some(command(&[p])),
    }
}

/// Whether the official logos are there. Not a piece of the setup: each belongs
/// to its company, so ph does not ship them and never fetches them. It draws
/// its own marks for those that are missing.
fn logos() -> String {
    let dir = client::dir();
    let read = marks::Logos::read(&dir).found();
    let list = |l: &[&str]| l.join(", ");
    let (bad, missing): (Vec<&str>, Vec<&str>) = marks::TOOLS.into_iter().filter(|t| !read.contains(t)).partition(|t| Path::new(&marks::path(&dir, t)).exists());
    let mut out = format!("\nlogos: {}\n", if read.is_empty() { "none of the official ones, so ph draws marks of its own".into() } else { format!("official for {}", list(&read)) });
    if !bad.is_empty() {
        out += &format!("  cannot read that of {}\n", list(&bad));
    }
    if !(missing.is_empty() && bad.is_empty()) {
        let files: Vec<String> = [bad, missing].concat().iter().map(|t| format!("{t}.pam")).collect();
        out += &format!("  for the official ones put {} in {}/logos, then attach again.\n  PAM with transparency, square, 64 pixels or more; from a PNG: magick logo.png {}\n  They belong to their companies, so ph neither ships nor fetches them.\n", files.join(", "), short(&dir), files[0]);
    }
    out
}

/// `ph setup --check`: how every piece stands. Changes nothing.
fn check(json: bool) -> i32 {
    let word = |s| match s {
        Done => "done",
        Missing => "missing",
        Differs => "differs",
        NotApplicable => "not applicable",
    };
    if json {
        let one = |p: Piece| {
            let (s, about) = state(p);
            serde_json::json!({"piece": p.name(), "state": word(s), "about": about, "fix": fix(p, s)})
        };
        println!("{}", ALL.into_iter().map(one).collect::<Value>());
        return 0;
    }
    let (mut left, mut apply) = (Vec::new(), 0);
    // Who has not set up ph yet sees all that it would do.
    let new = remembered().is_err();
    for p in ALL {
        let (s, about) = state(p);
        apply += (s != NotApplicable) as usize;
        let word = word(s);
        println!("{:<14} {word:<15} {}", p.name(), under(&about, 31));
        if let Some(f) = fix(p, s) {
            let would = if new { plan(p) } else { String::new() };
            if !would.is_empty() {
                println!("{:31}would {}", "", under(&would, 31));
            }
            println!("{:31}-> {f}", "");
            left.push(p);
        }
    }
    println!("\n{}", if left.is_empty() { "everything is set up".into() } else { format!("{} of {apply} to do. ph setup asks for each, and says first what it would change.", left.len()) });
    if new {
        println!("Nothing was changed. A file of yours is copied first, to FILE.before-ph, and ph setup --undo gives it back.");
    }
    if let Ok(mine) = remembered() {
        println!("ph setup --again does what you chose before: {}", mine.join(" "));
    }
    print!("{}", logos());
    0
}

/// Do these pieces, and first what they need. Says each as it is done, and
/// goes on after one that fails. When he is asked for one, what it needs is
/// only said if it was missing, and nothing is named again.
fn run(pieces: &[Piece], asked: bool, how: &mut How) -> Vec<Piece> {
    let all = ALL.into_iter().filter(|p| pieces.iter().any(|q| q == p || q.needs() == Some(*p)));
    let mut failed = Vec::new();
    for p in all.filter(|p| !asked || pieces.contains(p) || state(*p).0 != Done) {
        let name = if asked { String::new() } else { format!("{}\n", p.name()) };
        if stopped() {
            failed.push(p);
            continue;
        }
        match apply(p, how) {
            Ok(said) => println!("{name}  {}\n", under(&said, 2)),
            Err(e) => {
                eprintln!("{name}  ph: {}\n", under(&e, 2));
                failed.push(p);
            }
        }
    }
    failed
}

/// The mandate, if there is none: with a profile and with the questions, not with a flag for one thing. It is no piece,
/// since it is his from its first line on: nothing here looks at it or writes it again.
fn mandate() {
    lead::mandate().map_or_else(|e| eprintln!("ph: {e}"), |said| print!("{}", said.replace(&client::dir(), &short(&client::dir()))));
}

/// What is left to do outside ph for these pieces to show.
fn next(done: &[Piece]) {
    if done.contains(&Shader) || done.contains(&Ghostty) {
        println!("{}", if client::staging() { "ph --dev opens a window with it." } else { RELOAD });
    }
    if done.iter().any(|p| matches!(p, Colours | Cdp | Tmux)) {
        println!("New shells have the new lines; exec zsh in one that is open.");
    }
    if done.contains(&Neovim) {
        println!("Neovim has its keys when it is started again.");
    }
}

/// `ph setup` in a terminal: one question for each piece that is not done.
fn walk() -> i32 {
    println!("What ph needs outside itself, one by one. Nothing is changed before you say yes,\nand a file of yours is copied first, to FILE.before-ph.\nEnter takes the answer in capitals, Ctrl-C stops. Without questions: ph setup minimal, standard or full.\n");
    let mut how = How { replace: true, ..How::default() };
    let (mut done, mut skipped, mut failed) = (Vec::new(), Vec::new(), Vec::new());
    for p in ALL {
        let (s, about) = state(p);
        println!("{}: {}", p.name(), p.what());
        // A piece whose question makes no sense is only told.
        let hand = fix(p, s).filter(|_| p == Tmux || (p == Notify && notify::cli::source().is_none() && !notify::cli::repository()));
        if s == Done || s == NotApplicable {
            println!("  {}: {}\n", if s == Done { "done" } else { "not applicable" }, under(&about, 2));
            continue;
        }
        println!("  now: {}", under(&about, 2));
        if let Some(how) = hand {
            println!("  to do it: {how}\n");
            skipped.push(p);
            continue;
        }
        println!("  would {}", under(&plan(p), 2));
        // Yes for files of our own; no for his, and for what asks him more.
        let yes = matches!(p, Shader | Prompt);
        let yes = choose(if yes { "  do it? [Y/n] " } else { "  do it? [y/N] " }, &["yes", "no"], if yes { "yes" } else { "no" }).as_deref() == Some("yes");
        println!();
        if stopped() {
            break;
        }
        if !yes {
            skipped.push(p);
            continue;
        }
        match run(&[p], true, &mut how) {
            f if f.is_empty() => done.push(p),
            f => failed.extend(f),
        }
        if p == Notify && !stopped() && !failed.contains(&p) && notify::cli::setting("mode") != "on" {
            how.banners = choose("  turn notifications on now? Until then ph only writes them down (ph notify log). [y/N] ", &["yes", "no"], "no").as_deref() == Some("yes");
            if how.banners {
                println!();
                failed.extend(run(&[p], true, &mut how));
            }
        }
        if stopped() {
            break;
        }
    }
    let names = |l: &[Piece]| l.iter().map(|p| p.name()).collect::<Vec<_>>().join(", ");
    if stopped() {
        println!("stopped. What was done is whole; ph setup goes on from here.");
    }
    println!("done now: {}", if done.is_empty() { "nothing".into() } else { names(&done) });
    for (what, l) in [("failed", &failed), ("skipped", &skipped)] {
        for p in l {
            println!("{what}: {:<14} later: {}", p.name(), fix(*p, state(*p).0).unwrap_or_else(|| command(&[*p])));
        }
    }
    if !done.is_empty() && !stopped() {
        mandate();
    }
    next(&done);
    let mine = chosen(&failed, &how);
    if !stopped() && !mine.is_empty() && remembered().ok().as_ref() != Some(&mine) {
        println!("\nThis is what you have chosen, as flags:\n\n  {}\n", mine.join(" "));
        if choose("remember it, so that ph setup --again does the same after an upgrade, without asking? [Y/n] ", &["yes", "no"], "yes").as_deref() == Some("yes") {
            remember(&mine);
        }
    }
    if !stopped() {
        print!("{}", logos());
    }
    if stopped() { 130 } else { !failed.is_empty() as i32 }
}

// ---- profiles ----

/// Everything as it stands now, and what he wanted and did not work, as flags.
fn chosen(failed: &[Piece], how: &How) -> Vec<String> {
    let mut flags = Vec::new();
    for p in ALL.into_iter().filter(|p| failed.contains(p) || state(*p).0 == Done) {
        flags.push(format!("--{}", p.name().replace(' ', "-")));
        if p == Notify {
            flags.push(if how.sign.unwrap_or_else(|| !notify::cli::ad_hoc(&notify::cli::app())) { "--sign" } else { "--ad-hoc" }.into());
            flags.extend((notify::cli::setting("mode") == "on").then(|| "--notifications".into()));
        }
    }
    flags
}

fn remember(words: &[String]) {
    let text = format!("# What `ph setup --again` does. Written by `ph setup`, and yours to change:\n# a flag of ph setup, or a profile (minimal, standard, full), on each line.\n{}\n", words.join("\n"));
    match write(&ours(MINE), &text) {
        Ok(()) => println!("remembered in {}: after an upgrade, ph setup --again does this once more", short(&ours(MINE))),
        Err(e) => eprintln!("ph: {e}"),
    }
}

fn remembered() -> Result<Vec<String>, String> {
    let words: Vec<String> = read(&ours(MINE))?.lines().filter(|l| !comment(l)).flat_map(str::split_whitespace).map(str::to_string).collect();
    if words.is_empty() { Err(format!("nothing is remembered in {}. ph setup asks, and remembers; or say ph setup minimal, standard or full\n", short(&ours(MINE)))) } else { Ok(words) }
}

const MINE: &str = "setup.conf";

fn profile(word: &str) -> Option<&'static str> {
    PROFILES.iter().find(|p| p.0 == word).map(|p| p.1)
}

fn undo_all(pieces: &[Piece]) -> i32 {
    // The line that needs a file goes before the file.
    let mut all: Vec<Piece> = ALL.into_iter().filter(|p| pieces.contains(p) || p.needs().is_some_and(|n| pieces.contains(&n))).collect();
    all.sort_by_key(|p| p.needs().is_none());
    let (mut said, mut code) = (false, 0);
    let whole = pieces.len() == ALL.len();
    let before: Vec<(String, String)> = his_files().into_iter().map(|f| (f.clone(), read(&f).unwrap_or_default())).collect();
    if whole {
        let gone = delete(&ours(MINE)).unwrap_or_else(|e| format!("ph: {e}\n")) + &lead::no_mandate();
        said = !gone.is_empty();
        say(&gone);
    }
    let undone = all.into_iter().map(take_out).collect::<Vec<_>>();
    for done in undone.into_iter().chain(before.iter().map(|(f, was)| tidy(f, was, whole))) {
        match done {
            Ok(t) => {
                said |= !t.is_empty();
                say(&t);
            }
            Err(e) => {
                eprintln!("ph: {e}");
                (said, code) = (true, 1);
            }
        }
    }
    if !said {
        println!("nothing to take out");
    } else if pieces.contains(&Shader) || pieces.contains(&Ghostty) {
        println!("Reload Ghostty's config (cmd+shift+,) and ph draws with cells in new windows.");
    }
    if pieces.contains(&Trust) {
        println!("Trust in {} is Claude Code's own record, which ph does not touch.", short(&client::dir()));
    }
    if whole && !apart() {
        println!("{LEFT}");
    }
    code
}

pub fn main(a: &[String]) -> i32 {
    let wrong = |e: &str| {
        eprintln!("ph: {e}{USAGE}");
        2
    };
    catch_stop();
    // By itself, and in none of the profiles: it changes nothing of his.
    let lead = match a.iter().map(|w| w.trim_start_matches("--")).collect::<Vec<_>>()[..] {
        ["phantom"] => Some(lead::setup()),
        ["undo", "phantom"] => Some(lead::undo()),
        _ => None,
    };
    if let Some(done) = lead {
        return done.map_or_else(
            |e| {
                eprintln!("ph: {e}");
                1
            },
            |t| {
                print!("{t}");
                0
            },
        );
    }
    match a.first().map(String::as_str) {
        None if terminal() => return walk(),
        None => return check(false),
        Some("--check") if a[1..].iter().all(|w| w == "--json") => return check(a.len() > 1),
        Some("--undo") => {
            let named: Vec<Vec<Piece>> = a[1..].iter().map(|w| Piece::named(w.trim_start_matches("--"))).collect();
            if let Some(i) = named.iter().position(Vec::is_empty) {
                return wrong(&format!("there is no piece {:?} to take out\n", a[i + 1]));
            }
            return undo_all(&if named.is_empty() { ALL.to_vec() } else { named.concat() });
        }
        _ => {}
    }
    // What he chose before, then the profiles, become the flags they stand for.
    let mut how = How::default();
    let mut words: Vec<String> = Vec::new();
    for w in a {
        match w.as_str() {
            "--again" => match remembered() {
                Ok(mine) => {
                    how.replace = mine.iter().any(|w| w == "--zshrc-cdp");
                    words.extend(mine);
                }
                Err(e) => {
                    eprint!("ph: {e}");
                    return 1;
                }
            },
            _ => words.push(w.clone()),
        }
    }
    let flags: Vec<&str> = words.iter().flat_map(|w| profile(w).unwrap_or(w).split_whitespace()).collect();
    let mut pieces = Vec::new();
    for w in &flags {
        match *w {
            "--all" => pieces.extend(ALL),
            "--sign" | "--ad-hoc" | "--notifications" => {
                pieces.push(Notify);
                match *w {
                    "--notifications" => how.banners = true,
                    _ => how.sign = Some(*w == "--sign"),
                }
            }
            _ => match w.strip_prefix("--").map(Piece::named) {
                Some(p) if !p.is_empty() => pieces.extend(p),
                _ => return wrong(&format!("ph setup has no {w:?}\n")),
            },
        }
    }
    let short_words = a.iter().any(|w| !w.starts_with("--") || w == "--again");
    if short_words {
        println!("{} is: ph setup {}\n", a.join(" "), flags.join(" "));
    }
    let failed = run(&pieces, false, &mut how);
    if (short_words || flags.contains(&"--all")) && !stopped() {
        mandate();
    }
    next(&pieces);
    // The last profile he named is the one to repeat, but never in place of
    // answers of his own.
    if a.iter().any(|w| profile(w).is_some()) && !stopped() {
        match remembered() {
            Ok(old) if old == *a => {}
            Ok(old) if !old.iter().any(|w| profile(w).is_some()) => println!("ph setup --again still does what you chose before; delete {} to change that", short(&ours(MINE))),
            _ => remember(&words),
        }
    }
    if stopped() { 130 } else { !failed.is_empty() as i32 }
}

/// `ph shader-note`, in the popup that a window with the shader of another ph
/// gets when he attaches. It stays until that is closed.
pub fn shader_note() -> i32 {
    let text = if client::staging() {
        "   This window has the shader of the real ph, so the\n   staging copy draws plainly here.\n\n   ph --dev opens a window with the staging shader."
    } else {
        "   This window has the shader of another ph, most\n   often an older one, so ph draws plainly here.\n{first}\n   Reload Ghostty's config (cmd+shift+,), open a new\n   window (cmd+n) and run ph there."
    };
    let first = if look(Shader).is_ok_and(|s| s.state == Done) { "" } else { "\n   Run ph setup first." };
    print!("\x1b[?25l\n{}\n   Your sessions keep running.\n\n   \x1b[2mAny key closes this.\x1b[0m", text.replace("{first}", first));
    let _ = std::io::Write::flush(&mut std::io::stdout());
    let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
    0
}

/// A window whose Ghostty began with the shader of an older ph, after `ph setup`
/// has written ours: have that Ghostty read its config again, which gives every
/// window of it the new shader. On SIGUSR2 it does, from 1.2 on; to one before
/// that the signal would be the end. PH_SHADER of a window stays what it was, so
/// which Ghostty was told of which shader is written down, and is true for all of
/// its windows. Only the Ghostty that shows this very terminal, and only if it
/// loads our file.
pub fn renew_shader() {
    let id = fx::shader_id();
    if std::env::var("PH_SHADER").is_ok_and(|v| v.is_empty() || v == id) || std::env::var_os("PH_SHADER").is_none() {
        return;
    }
    let (ghostty, conf) = (proc::terminal(), ours("ghostty.conf"));
    let version: Vec<u32> = std::env::var("TERM_PROGRAM_VERSION").unwrap_or_default().split('.').map_while(|n| n.parse().ok()).collect();
    if proc::name(ghostty) != "ghostty" || version < vec![1, 2] || !look(Shader).is_ok_and(|s| s.state == Done) {
        return;
    }
    if !proc::args(ghostty).contains(&format!("--config-file={conf}")) && (apart() || !ghostty::loaded_by(&conf).is_ok_and(|f| f.is_some())) {
        return;
    }
    let (note, told) = (ours("ghostty.told"), format!("{ghostty} {} {id}\n", proc::start_time(ghostty).unwrap_or(0)));
    if fs::read_to_string(&note).ok().as_ref() != Some(&told) {
        // SAFETY: a signal to the Ghostty found above, which handles it.
        if unsafe { libc::kill(ghostty, libc::SIGUSR2) } != 0 || write(&note, &told).is_err() {
            return;
        }
        std::thread::sleep(Duration::from_millis(500)); // it compiles the shader, 0.4 s in a try
    }
    // SAFETY: nothing else runs yet.
    unsafe { std::env::set_var("PH_SHADER", id) };
}

/// What to tell him on the status line when he attaches: something ph has is
/// not set up, so that it does not stay unseen. `other`: this window has the
/// shader of another ph.
pub fn hint(other: bool) -> Option<(&'static str, &'static str)> {
    if other && client::staging() {
        return Some(("shader", "this window has that of the real ph; ph --dev opens one with the staging shader"));
    }
    if other && look(Shader).is_ok_and(|s| s.state == Done) {
        return Some(("shader", "this window has an older one; reload Ghostty's config and open a new window"));
    }
    if other {
        return Some(("shader", "this window has that of another ph; run ph setup"));
    }
    (Path::new(&ours("prompt.zsh")).exists() && state(Colours).0 == Missing).then_some(("prompt", "your .zshrc does not load its colours; run ph setup"))
}

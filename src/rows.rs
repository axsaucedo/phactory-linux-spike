// What a list of panes shows of one, and how what is typed picks from it: the
// overview, the sidebar and the palette have the same rows. Not here: making
// them from the panes (core/list.rs), and drawing them there or for fzf
// (core/list.rs, find.rs).
use crate::state::State;
use crate::layout::PaneId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    /// Which tab, from 0, and what it is called. The popup is in none.
    pub tab: usize,
    /// It is the lead's, which has the number 0.
    pub lead: bool,
    /// It is hidden, and has none.
    pub hidden: bool,
    pub tab_name: String,
    pub id: PaneId,
    pub pane: String,
    /// In front in its tab, and that tab in front.
    pub front: bool,
    /// Which agent runs in it, if one does.
    pub agent: String,
    /// What to call it: the name he gave an agent's session, else that he gave its tab, else that
    /// it was opened with (`ph new -n`), else its folder's. A shell that nobody named is its program.
    pub name: String,
    pub program: String,
    pub folder: String,
    /// All of that folder's path.
    pub path: String,
    pub temporary: bool,
    pub state: State,
    pub waits: bool,
    /// What its session is about and where it ends (`ph about`).
    pub about: String,
    /// What it asks or is doing, in its own words.
    pub says: String,
    /// How long it has been in its state.
    pub age: String,
    /// How many subagents work behind its agent.
    pub children: usize,
    /// They by name, how each is and for how long, once he has opened the row.
    pub workers: Vec<(String, State, String)>,
}

impl Row {
    /// The number of its tab, as he sees it.
    pub fn number(&self) -> usize {
        if self.lead || self.hidden { 0 } else { self.tab.wrapping_add(1) }
    }

    /// The number of its tab as it is searched: the hidden ones have a word in its place.
    pub fn tab_word(&self) -> String {
        if self.hidden { "hidden".into() } else { self.number().to_string() }
    }

    /// How each word hits it where it does so best, or none if one does not or it is not of the kind asked for. The `project`
    /// it is in by its name can have the words too.
    pub fn hits(&self, project: &str, f: &Filter) -> Option<Vec<Hit>> {
        let temporary = if self.temporary { "temporary" } else { "" };
        let names = [&self.tab_name, &self.pane, &self.program, &self.folder, self.state.word(), temporary, &self.tab_word(), project];
        hits(&f.words, &self.name, &names, &[&self.about, &self.says]).filter(|_| f.fits(&self.agent, &self.path))
    }
}

/// How each word hits a row of a list where it does so best, as in fzf, where letters with gaps are enough: the row's name, what
/// else in it is a name, or what it says in sentences. None if one word hits nothing.
pub fn hits(words: &[String], name: &str, names: &[&str], said: &[&str]) -> Option<Vec<Hit>> {
    let best = |w: &String| {
        let rest = names.iter().filter_map(|t| hit(t, w, true)).chain(said.iter().filter_map(|t| hit(t, w, false)));
        hit(name, w, true).map(|h| (h.0, false)).into_iter().chain(rest.map(|h| (h.0, true))).min_by_key(far)
    };
    words.iter().map(best).collect()
}

/// How a word hits a text, the best first: it is all of it, or a whole word in it.
#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
pub enum How {
    All,
    Whole,
    Start,
    Part,
    Gaps,
}

/// How, and whether that is in the rest of the row and not in its name.
pub type Hit = (How, bool);

/// How far a hit is from the best. A name is before the rest, but a word of the rest that is hit from its
/// beginning is before a piece out of the middle of a name.
pub fn far(&(how, rest): &Hit) -> usize {
    match (how, rest) {
        (How::All, false) => 0,
        (How::Whole, false) => 1,
        (How::Start, false) => 2,
        (How::All | How::Whole, true) => 3,
        (How::Start, true) => 4,
        (How::Part, _) => 5 + rest as usize,
        (How::Gaps, _) => 7 + rest as usize,
    }
}

/// A text in small letters, each with the place of the one it is from: some become two, as the `İ`. The word and what it is looked for in
/// go through the same, so a `Σ` is one letter at the end of a word too.
fn small(text: &str) -> (Vec<char>, Vec<usize>) {
    text.chars().enumerate().flat_map(|(i, c)| c.to_lowercase().map(move |c| (if c == 'ς' { 'σ' } else { c }, i))).unzip()
}

/// The best hit of a word, which is in small letters, and the places of its letters. In a `name` the letters may have any gaps. A sentence
/// has nearly every word in it that way, so there they are in one word of it, from its beginning. A path or an address is several words. A
/// number has no gaps.
pub fn hit(text: &str, word: &str, name: bool) -> Option<(How, Vec<usize>)> {
    let ((text, place), (word, _)) = (small(text), small(word));
    // An accent that stands on its own is a part of its letter.
    let letter = |c: char| c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(&c);
    let edge = |i: usize| i == 0 || i >= text.len() || !letter(text[i - 1]) || !letter(text[i]);
    let places = |at: Vec<usize>| at.into_iter().map(|i| place[i]).collect::<Vec<_>>();
    let whole = text.windows(word.len().max(1)).enumerate().filter(|(_, t)| *t == word).map(|(i, t)| {
        let end = i + t.len();
        (if i == 0 && end == text.len() { How::All } else if !edge(i) { How::Part } else if edge(end) { How::Whole } else { How::Start }, (i..end).collect())
    });
    if let Some((how, at)) = whole.min_by_key(|h: &(How, Vec<usize>)| h.0) {
        return Some((how, places(at)));
    }
    if word.iter().all(char::is_ascii_digit) {
        return None;
    }
    // From each place where it can begin, and of these the closest together.
    let from = |i: usize| {
        let mut rest = (i..text.len()).take_while(|j| name || letter(text[*j]));
        word.iter().map(|c| rest.find(|j| text[*j] == *c)).collect::<Option<Vec<_>>>()
    };
    let starts = (0..text.len()).filter(|i| text[*i] == word[0] && (name || edge(*i)));
    starts.filter_map(from).min_by_key(|at| at[at.len() - 1] - at[0]).map(|at| (How::Gaps, places(at)))
}

/// What is typed over a list: words, and before them `@` for agents only. After
/// that `project=` and `harness=` (or `tool=`) pick too, among the words.
#[derive(Default)]
pub struct Filter {
    pub agents: bool,
    pub project: String,
    pub harness: String,
    pub words: Vec<String>,
}

impl Filter {
    pub fn new(typed: &str) -> Filter {
        let rest = typed.trim_start().strip_prefix('@');
        let mut f = Filter { agents: rest.is_some(), ..Default::default() };
        for w in rest.unwrap_or(typed).split_whitespace().map(str::to_lowercase) {
            match w.split_once('=').filter(|_| f.agents) {
                Some(("project", p)) => f.project = p.into(),
                Some(("harness" | "tool", h)) => f.harness = h.into(),
                _ => f.words.push(w),
            }
        }
        f
    }

    /// Whether an agent in a folder is one asked for, whatever the words. A
    /// part is enough, so that the list follows while he types.
    pub fn fits(&self, agent: &str, path: &str) -> bool {
        !self.agents || !agent.is_empty() && agent.starts_with(&self.harness) && path.to_lowercase().contains(&self.project)
    }
}

/// An agent in one character, in place of its name.
pub fn icon(agent: &str, ascii: bool) -> &'static str {
    match (agent, ascii) {
        ("claude", false) => "✻",
        ("codex", false) => "⬢",
        ("copilot", false) => "∞",
        ("claude", true) => "c",
        ("codex", true) => "x",
        ("copilot", true) => "p",
        _ => "",
    }
}

/// A key of ph's and what it does. One list: `C-a ?` shows it, and the palette's
/// commands are those of its rows that are about the pane in front. What a row
/// runs is its key, pressed, so the two cannot say different things.
pub struct KeyRow {
    /// As input::named_key reads them, or for a row that only tells, any text.
    pub key: &'static str,
    pub does: &'static str,
    pub on: On,
    /// The command that does the same, for an agent. Every row has one.
    pub command: &'static str,
}

#[derive(PartialEq, Clone, Copy)]
pub enum On {
    /// The pane in front, or the tab round it, and what ph opens beside it: a command.
    Pane,
    /// Anything else that a key alone does.
    Any,
    /// Only to read: several keys, or keys of a place that must be open.
    Read,
}

const fn k(key: &'static str, on: On, command: &'static str, does: &'static str) -> KeyRow {
    KeyRow { key, does, on, command }
}

pub const KEYS: &[KeyRow] = &[
    k("C-a s", On::Pane, "ph new --right PANE", "split right"),
    k("C-a i", On::Pane, "ph new --below PANE", "split below"),
    k("C-a !", On::Pane, "ph move-pane PANE", "move it to a new tab"),
    k("C-a }", On::Pane, "ph swap-pane PANE", "change places with the next pane, and past the last into the next tab"),
    k("C-a {", On::Pane, "ph swap-pane PANE --back", "change places with the pane before, and past the first into the tab before"),
    k("C-a =", On::Pane, "ph layout TAB", "rearrange the tab: columns, rows, a large pane at the left or on top, tiled, and as it was"),
    k("C-a K", On::Pane, "ph keep PANE --to DIR", "move its temporary session to a folder"),
    k("C-a z", On::Pane, "ph zoom PANE", "zoom beside the sidebar, and back"),
    k("C-a Z", On::Pane, "ph zoom PANE --full", "full screen, over the sidebar too, and back"),
    k("C-a x", On::Pane, "ph close PANE", "close it"),
    k("C-a b", On::Pane, "ph hide PANE", "hide the tab: it runs on, asks you as before, and stands under hidden in the overview; in a hidden one, give it its tab again"),
    k("C-a ,", On::Pane, "ph rename-tab TAB NAME", "rename the tab"),
    k("C-a m", On::Pane, "ph set sidebar=on", "sidebar, what waits for you or your tabs: open it and go to it, from inside close it"),
    k("C-a e", On::Any, "ph press C-a e", "the overview with every heading closed but that of the pane in front, and again with all open; in it e alone"),
    k("C-a a", On::Pane, "ph press C-a a", "automations: what ph starts by itself, when, and how it went"),
    k("C-a p", On::Pane, "ph press C-a p", "projects: pick one, for a new tab in it"),
    k("C-a S", On::Pane, "ph press C-a S", "settings: the look, the sidebar, notifications, keys and plugins, to change on the spot"),
    k("C-a [", On::Pane, "ph read PANE --history", "copy mode"),
    k("C-a PageUp", On::Pane, "ph read PANE --history", "copy mode, a page up"),
    k("C-a c", On::Any, "ph new", "new tab"),
    k("C-a 1 .. 9", On::Read, "ph focus --tab N", "go to a tab by its number"),
    k("M-1 .. 9", On::Read, "ph focus --tab N", "the same without the prefix"),
    k("C-a g", On::Any, "ph phantom", "the phantom: open it or go to it, and from it back to where you were; a click on φ too"),
    k("M-0", On::Any, "ph phantom", "the same without the prefix"),
    k("C-Tab", On::Any, "ph focus --tab next", "next tab, without the prefix"),
    k("C-S-Tab", On::Any, "ph focus --tab previous", "previous tab, without the prefix"),
    k("C-h", On::Any, "ph move left PANE", "go to the pane on the left (Vim's splits first), round through the sidebar if it is open"),
    k("C-j", On::Any, "ph move down PANE", "go to the pane below"),
    k("C-k", On::Any, "ph move up PANE", "go to the pane above"),
    k("C-l", On::Any, "ph move right PANE", "go to the pane on the right, round through the sidebar as well"),
    k("C-Backslash", On::Any, "ph press C-Backslash", "back to the pane you moved from"),
    k("C-a h j k l", On::Read, "ph resize PANE left", "resize the pane, or the sidebar from inside it; the arrows too; again without the prefix"),
    k("C-a o", On::Any, "ph press C-a o", "back to the pane you were in before, in any tab; again, one further back"),
    k("C-a O", On::Any, "ph press C-a O", "forward again, after C-a o"),
    k("C-a w", On::Any, "ph press C-a w", "overview: every pane, who waits first"),
    k("C-a /", On::Any, "ph press C-a /", "search the panes, by a word or a tab's number, in the overview"),
    k("C-a f", On::Any, "ph press C-a f", "palette: panes and sessions via fuzzy search, @ agents (project= harness=), / files, ! what waited, > commands, ? keys"),
    k("C-a ?", On::Any, "ph keys --json", "the keyboard shortcuts: this list, to look one up or press it"),
    k("C-a Space", On::Any, "ph quick PROMPT", "quick prompt, or a quick shell with Tab"),
    k("C-a d", On::Any, "ph press C-a d", "detach; everything keeps running"),
    k("C-a C-a", On::Any, "ph press C-a C-a", "a C-a for the program in front"),
    k("quick prompt", On::Read, "ph quick --agent A -c DIR PROMPT", "Tab a shell or an agent, C-t the next tool, C-o the folder, Enter start, S-Enter a new line"),
    k("quick shell", On::Read, "ph quick --shell COMMAND", "Tab in the quick prompt: Enter runs what is typed here, and the shell stays open"),
    k("quick prompt", On::Read, "ph move-pane PANE", "while it runs: C-a s, i or c take it out, C-o moves it to a folder"),
    k("palette", On::Read, "ph open ID --right", "Enter a new tab, C-s right, C-i below, C-o in the pane in front"),
    k("palette", On::Read, "ph find --project DIR --all", "C-t projects, C-r only this project, C-e what agents ran themselves"),
    k("overview", On::Read, "ph focus PANE", "every pane: type to search via fuzzy search, Enter goes there; Down leaves the search, and then j k move, l goes in and h out, / searches again"),
    k("overview Tab", On::Read, "ph set group=tabs", "between projects and tabs, whatever is selected; Enter on a heading closes and opens it"),
    k("overview m", On::Read, "ph move-pane PANE TAB", "move the pane that is selected to another tab: j k, its number or the mouse, then Enter; so C-a m and m moves yours"),
    k("overview Space", On::Read, "ph ls --json", "show the subagents behind the agent that is selected, by name and how each is, and hide them again; a click on +N does it too"),
    k("overview p", On::Read, "ph set pin=DIR", "p or * pins the project of what is selected to the top, and again takes it off"),
    k("sidebar", On::Read, "ph waiting", "what waits for you: j k move, C-j C-k go from zone to zone, Enter or l opens that session and marks the row read, or New, Automations, Projects, the overview, Settings, Keys"),
    k("sidebar Tab", On::Read, "ph set side=tabs", "between what waits and the tabs, which stay in their places, the hidden sessions after them; a click on its title too"),
    k("sidebar Backspace", On::Read, "ph waiting", "mark the row as seen, x too, and X all of them: it goes dim and stays where it is. D takes that back, for the selected row or else for the one marked last; s snoozes for 60 minutes"),
    k("sidebar C-d", On::Read, "ph waiting", "half a page down in the list, to older rows, and C-u up"),
    k("sidebar /", On::Read, "ph press C-a /", "/ or a number searches all panes, in the overview; m moves the pane of the row there, or yours"),
    k("automations", On::Read, "ph auto", "r run now, p pause, e edit, n new, d remove, / filter, Enter its runs and then the log, o go on with a run"),
    k("settings", On::Read, "ph set glow=high", "Enter or right the next value, left the one before, / filter; each row has the command that does the same"),
    k("page", On::Read, "ph view FILE", "j k from paragraph to paragraph, C-d C-u half a page, C-f C-b a page, Tab and S-Tab from link to link and picture, Enter then opens it and everywhere else comments on where you are, Backspace goes back, / n N search, ]c [c the next comment, v or drag to select, q closes; in ph edit Vim's keys, and :w saves; C-a s, i or c take it to a pane of its own, C-a z gives it the whole window, and again its place"),
    k("copy mode", On::Read, "ph copied", "v select, V rows, y copy, / ? search, n N again, q leave"),
];

/// What the status line and `ph ls` say of programs that do not end though their pane was
/// closed, or nothing.
pub fn stuck(pids: &[i32]) -> Option<String> {
    let which = pids.iter().map(i32::to_string).collect::<Vec<_>>().join(", ");
    match pids.len() {
        0 => None,
        1 => Some(format!("a program of a closed pane does not end (pid {which}): save your work and restart the Mac before opening more panes")),
        n => Some(format!("{n} programs of closed panes do not end (pids {which}): save your work and restart the Mac before opening more panes")),
    }
}

/// A text of ours, in which the prefix is `C-a`, as he has to read it.
pub fn keyed(text: &str, leader: char) -> String {
    text.replace("C-a", &format!("C-{leader}"))
}

/// The letter of a prefix, `C-b`, or why that can't be one.
pub fn leader(key: &str) -> Result<char, String> {
    let c = key.strip_prefix("C-").filter(|k| k.len() == 1).and_then(|k| k.chars().next()).filter(char::is_ascii_lowercase);
    match c.ok_or_else(|| format!("{key:?} cannot be the prefix; it is ctrl and a letter, as in prefix=C-b"))? {
        'i' => Err("C-i cannot be the prefix: to many terminals it is Tab".into()),
        'm' => Err("C-m cannot be the prefix: to many terminals it is Enter".into()),
        c @ 'h'..='l' => Err(format!("C-{c} cannot be the prefix: it goes to the next pane")),
        c => Ok(c),
    }
}

/// What an icon becomes after C-a: the key of that row, in one character. None if it has no
/// such key, or the table no such row.
pub fn after_prefix(key: &str, ascii: bool) -> Option<char> {
    let k = KEYS.iter().find(|k| k.key == key)?.key.strip_prefix("C-a ")?;
    if k == "Space" { Some(if ascii { '_' } else { '␣' }) } else { k.chars().next().filter(|_| k.len() == 1) }
}

/// What ph does itself with this key after the prefix, if anything.
pub fn taken(key: &str) -> Option<&'static str> {
    let of = |k: &KeyRow| k.key.strip_prefix("C-a ").is_some_and(|all| all.split(' ').any(|w| w == key) || all.starts_with('1') && matches!(key.as_bytes(), [b'1'..=b'9']));
    KEYS.iter().find(|k| of(k)).map(|k| k.does)
}

/// A command of ph's. One list again: `ph help` is made from it, and main.rs runs no command that is not in it.
pub struct Command {
    /// The heading it has in ph help.
    pub group: &'static str,
    /// Its arguments. Two rows can be one command, and `ph help` has a line only for the first.
    pub usage: &'static str,
    /// Its first sentence is that line, so it is short.
    pub does: &'static str,
    /// What it prints, for an agent; empty if that is nothing.
    pub prints: &'static str,
    /// What `--json` prints instead, if it takes that.
    pub json: &'static str,
}

const LOOK: &str = "Look around";
const OPEN: &str = "Open a pane or an agent";
const TYPE: &str = "Type, wait, read";
const ARRANGE: &str = "Arrange and close";
const FIND: &str = "Find past sessions and projects";
const TEMP: &str = "Temporary work";
const AUTO: &str = "Automations";
const MAC: &str = "The Mac";
const SCRIPT: &str = "For scripts and editors";
const PERSON: &str = "For the person at the screen";
const GROUPS: [&str; 8] = [LOOK, OPEN, TYPE, ARRANGE, FIND, TEMP, AUTO, MAC];
/// What an agent seldom needs: `ph help` only names these, and `ph help WORD` has their lines.
const ASIDE: [(&str, &str); 2] = [("person", PERSON), ("scripts", SCRIPT)];

const fn c(group: &'static str, usage: &'static str, prints: &'static str, json: &'static str, does: &'static str) -> Command {
    Command { group, usage, does, prints, json }
}

const PANE: &str = "the pane's name";
const PANE_JSON: &str = r#"{"pane":"p5"}"#;

const VIEWED: &str = "the pane's name, then the path of the file that appears when it is closed, then a line that says so";
const VIEWED_JSON: &str = r#"{"pane":"p5","notes":"/path/notes/plan-1.txt"}"#;

pub const COMMANDS: &[Command] = &[
    c(PERSON, "attach", "", "", "attach, starting the daemon if it is not running; so does ph alone"),
    c(PERSON, "attach <pane>", "", "", "one pane on its own, passed straight through"),
    c(LOOK, "ls", "the tabs and their panes, laid out for a person", r#"[{"pane":"p2","tab":1,"tab_name":"shop","program":"claude","command":["claude"],"exit":"","shell":false,"folder":"/path/src","project":"/path","state":"blocked","kind":"permission","message":"tests: approve Bash: make","about":"round 3, ends at the ADRs","needs":"","yes":"","no":"","why_done":"","to_try":"","waiting_since":1798229289,"children":[{"id":"a1","name":"tests","state":"blocked","question":"approve Bash: make","since":1798229289}],"session":"<id>","parent":"p1","level":"worker","phantom":false,"focused":false,"zoomed":false,"over":"","temporary":false,"hidden":false}]"#, "every pane and its state; --screens: with the end of each screen. Also its tab (0 for the phantom and for a hidden pane), program and folder, and what its agent asks or does. In --json: command is what it was opened with, exit how its program ended if the pane is still there (3 is a status, sig9 a signal, empty while it runs), project the repository that it was started in, parent the pane whose command opened it, shell whether its shell waits for a command, and children the subagents that its agent reports, each since the second it came into its state. stuck is a list of pids while a program of a closed pane does not end: open no more panes then and tell the host user, since macOS may need a restart"),
    c(LOOK, "ls --screens", "the sessions by what they want of the host user, each with its subagents, the last commit where it works (and the files there, of one that has ended) and the last lines of its screen, then the automations", "", "all that runs, in one look and one call. Of a session at rest the last 3 lines, of the others 12; ph read has the whole screen"),
    c(LOOK, "waiting [--history [TEXT]]", "a line for each: pane, tab, state, for how long, and what it says", "as ph ls for these, with waiting_since in seconds, as date +%s, who, and group: holds (it holds up work), broke (it broke off), read (to read)", "what waits for the host user, the newest first. These are the unread rows of their sidebar: a session asks something, needs them (ph needs), has failed, broke off, or has finished and they have not looked yet. A row stays until they answer there, open it or mark it read, or the need is settled, the session goes on or its pane is closed; one that they snoozed is back at its time. While the phantom runs, what a session needs goes to it first, and is a row when it puts it there or after 10 minutes. A run of ph auto that stopped short stays until it is finished or dismissed; without a pane run_id says which. The Mac is a row with no pane while its load is above 200 or ph has lost the login. --history: what was read, the last first, with TEXT only what has these words; its --json has since, left and how"),
    c(LOOK, "waiting --add | --look PANE TEXT", "the number of the row", "", "only for the phantom: put a row for that session into the list of the host user. --add is a question, in place of what the session itself asked, so the answer there ends it. --look is something finished that they should go and see"),
    c(LOOK, "waiting --change NUMBER TEXT | --drop NUMBER|PANE WHY", "", "", "only for the phantom: say a row in other words, or take it out; with a pane all that its session said, also what is not in the list yet, and never what the phantom put up for it. WHY is in ph waiting --history. Never a dialog that the host user has to answer, unless what asked it has ended"),
    c(OPEN, "new [--right [PANE] | --below [PANE]] [-c DIR] [-n NAME] [--about TEXT] [--level coordinator|worker] [--env NAME=VALUE]... [--no-focus] [--hidden] [COMMAND ARGS...]", PANE, PANE_JSON, "open a pane that runs COMMAND, or a shell, and print its name. It is in DIR (default: here), in a new tab, or right of or below PANE (default: this one). The host user stays where they are; a program outside of any pane says --no-focus for that. --hidden is ph hide at once, --about as ph about. --level picks the text that an agent gets at the end of its system prompt: coordinator for the main session of a project, worker for one piece of work. Without it, what the phantom starts with a name is a coordinator, what any other session starts a worker, and what the host user starts gets none. --env gives the program a variable, also after a restart: it is saved in plain text in layout.json, so never a password or a key. Options come before COMMAND; -- ends them"),
    c(OPEN, "apply [--dry] FILE | -", "what it did, as JSON, and [] if there was nothing to do", "", r#"open and arrange many panes in one call, from a JSON document. FILE or - (the standard input) holds: {"tabs":[{"name":"shop","panes":[{"name":"shop-main","folder":"~/shop","about":"ends at the ADRs","session":"<id>"},{"name":"shop-tests","folder":"~/shop","command":"make test","place":"below"}]}]}. Tabs and panes in their order. A pane needs a name; folder (default: here, or that of its session), about, and session to resume or command to type into its shell are optional; place is right (the default) or below the pane before it, and "hidden":true is ph hide. What is open already, by its session or else its name, is not opened again but moved to its tab. A tab is known by its name, or by its panes. Nothing is ever closed, and tabs that it does not name stay. The same document again does nothing, unless something was closed or moved since. --dry only says what it would do. It returns before the agents are ready: ph wait P1 P2 --all --state idle"#),
    c(OPEN, "popup [--size 80x80] [--at 50x50] [--title TEXT] [-c DIR] [--env NAME=VALUE]... [COMMAND ARGS...]", PANE, PANE_JSON, "a pane that floats over the tab in front until COMMAND ends. It takes the keys; Escape closes it too. Default: a shell. Size and place in percent. One at a time"),
    c(OPEN, "view [--split | --tab | --full] [--line N] FILE", VIEWED, VIEWED_JSON, "show the host user a file, on which they can comment. It opens over this pane while its program runs on, or beside it, in a tab, or over the whole tab (--full), and never in front of them: if they are in another pane it waits over yours, and your row says so. Markdown is a page, code has its colours, Enter comments on any line, r on a block for a shell runs it beside the page, and the page follows its file. The file it names appears once the page is closed: each comment with its line and the text it is about, or \"no notes\", or as the last line \"closed early: \" and why, if it was not they who closed it. What they said of this page before is on it too, and not in that file. Nothing they do there changes the page: ph edit is for that. HTML and pictures open outside of ph, and what is over 1 MB or no text in bat or less, without comments"),
    c(OPEN, "edit [--split | --tab | --full] [--line N] FILE", VIEWED, VIEWED_JSON, "have the host user edit a Markdown file as the finished page. With Vim's keys, in the same places as ph view and with comments too. A name that is not there yet is a new file"),
    c(OPEN, "view --diff REF [FILE]", VIEWED, VIEWED_JSON, "what has changed since a commit, in the same way. A comment names the file that has changed, from the top of the repository, and its line as it is now"),
    c(OPEN, "view --print [--all] [FILE]", "the page", "", "Markdown as a page into the output here, as cat would, also from a pipe; the first 240 rows, or --all. In a terminal without pictures it is coloured text"),
    c(LOOK, "files <pane> [FOLDER]", "names, then what is not committed and the last 5 commits", "", "the files, changes and last commits where a pane works. Or in a FOLDER of it: to see whether what its session calls done is there"),
    c(LOOK, "about [<pane>] TEXT", "", "", "say in one line what a session is about and where it ends. TEXT in quotes, as \"round 3, ends at the ADRs\"; without a pane it is this one. It stands under the pane in the sidebar, the overview and ph ls; an empty TEXT takes it away"),
    c(LOOK, "level <pane>[,<pane>...] coordinator|worker|none [--under PANE]", "for each pane its level, whom it works under, and from when", "", "make a session a coordinator or a worker, under another one. As ph new --level does for a new one. A coordinator is under the phantom unless --under says otherwise, a worker needs --under, and none takes both away. Nothing that runs is stopped: its agent has the text of the level from its next start, as after ph restart, and Claude Code in a conversation that goes on only after a /compact"),
    c(TYPE, "send <pane>[,<pane>...] [TEXT] [--key KEY]... [--enter]", "", "", "type TEXT or press keys in a pane; to an agent use ph tell. Into several with commas between them (p3,p4). A pane that asks the host user something, and a page of theirs, refuse it: only their keyboard answers there. First TEXT, then the keys, then Enter with --enter. KEY is Enter, Escape, Tab, Space, Backspace, Up, Down, Left, Right, Home, End, PageUp, PageDown or a character, with C-, M- or S- before it: C-c, S-Tab"),
    c(TYPE, "tell <pane>... TEXT", "for each pane its name and taken (its agent began a turn with it) or queued (it was busy, and has it when its turn ends) or held (the host user may have a line there that they have not sent: it arrives after their next Enter)", r#"[{"pane":"p7","answer":"taken","why":""},{"pane":"p9","answer":"","why":"no such pane p9"}]"#, "send agents a message, typed and submitted in one step. Its first line says who sends it. Nothing is typed where a question is open, where the host user sent a line in the last 10 seconds, or where no agent runs: that pane is named with the reason, the others get it, and the exit code is 1. One that is held for 30 minutes is given up and you are told; a restart of ph loses it without a word. A session that needs the host user (ph needs) gets it, and needs them still. TEXT in quotes, of any length"),
    c(TYPE, "tell <pane> --yes LINE TEXT", "the same", "the same", "only for the phantom: a yes in the host user's name, by line LINE of their mandate. The mandate is mandate.md in ph's folder, which only they write: it says which yes the phantom may give, and its Who line must name \"the phantom\". The session is told to read that line for itself, its need (ph needs) is over, and mandate-ledger.md beside it notes when, who asked for what, the answer and the line. It is never held; if the mandate does not allow it, nothing is sent"),
    c(TYPE, "read <pane>... [--history]", "the text; of several panes each after a line with its name: --- p5", r#"{"text":"..."}, or of several [{"pane":"p5","text":"..."}]"#, "the visible text of a pane, or of several; --history: scrollback too"),
    c(TYPE, "wait <pane>... [--state S[,S2]] [--text TEXT] [--any | --all] [--timeout SECS]", "the state or the text that ended it; with several panes a line for each, its name first", r#"[{"pane":"p5","state":"done","text":false,"ok":true}]"#, "wait until a pane is done or asks; --any alone: all others at once. It ends when one of the panes (--all: every one) is in one of the states (default: done,blocked,error) or has TEXT on its screen. States: working blocked done idle error unknown none, as in ph ls, and quit (the agent is gone) and closed (the pane is). done becomes idle once the host user has looked, and waiting for done works either way. error: the agent or the program of the pane failed. none: no agent, as in a shell, so wait for its text. A session that needs the host user (ph needs) is blocked, also while it works, and the reason is printed. After ph send or ph tell it waits for what comes of that. It exits with 1 at once if a pane is closed, its agent quit or its program failed, unless you wait for that, and on the timeout"),
    c(TYPE, "tried PANE [--wrong] WHAT", "", "", "say what came of it when you tried what another session built. As \"the list opens, Tab does nothing\". Only for what waits for that (ph done --try), and never by the session that built it. Who started that session is told. With --wrong it does not do what it should, also when somebody had tried it before: its check is open again until it is tried anew"),
    c(TYPE, "done PROOF [--try COMMAND]", "", "", "say that your work is done, and what shows it, in one line. As \"41 tests pass, committed abc123\". With --try the host user will see or use it, and COMMAND is how: it counts as ready only once a session that did not build it has tried it (ph tried). Run it last. The session that started yours is told, unless it waits for you, and it stands on your row once your turn has ended. When you wait for something, that is ph needs"),
    c(TYPE, "then TEXT", "", "", "leave yourself a line for after the next restart. When one is announced and you have work left: TEXT comes back to you as a message, once, with the time you left it. A second one takes the place of the first, and \"\" takes it back. Then end your turn as always"),
    c(TYPE, "needs REASON | --done", "", "", "say that you need the host user, and for what, in one line. They are told, and REASON stands on your row until they type Enter in your pane or the phantom gives you a yes under their mandate. You can go on working. --done takes it back, when it is settled in another way"),
    c(TYPE, "needs REASON --yes TEXT --no TEXT", "", "", "the same for a yes or a no that you want, with what each would change, in a few words"),
    c(TYPE, "wait --any [--since NUMBER] [--stall SECS] [--until HH:MM | --timeout SECS]", "a line for each thing that happened (p5 done, p7 blocked: permission: edit main.go) or that stood before a wait without --since (p7 still blocked: permission: edit main.go; in JSON \"standing\":true), then a line with the number to go on from: since 1798229289000; and with --stall or --until a line that says them again: with --until \"2026-12-27 07:30\"", r#"{"since":1798229289000,"events":[{"pane":"p7","why":"blocked","kind":"permission","message":"edit main.go"}]}"#, "wait for all other panes at once, for whoever leads sessions. It ends when an agent is done, blocked, failed, quit, closed, needs the host user (p5 needs: 3 decisions wait) or is stalled, or the Mac is in trouble (no pane; needs: the load reached 213). Stalled: it works for 1800 seconds, or SECS, with no turn ended, no commit where it works, and no worker of its own started or finished. Without --since it ends at once if something stands already, each with the word still. With --since and the number of the last answer it ends at once if something has happened after that, and does not repeat what stands: nothing is lost or told twice. --until ends it at that local time (the next HH:MM, or \"2026-12-27 07:30\"), with the line time: 07:30. No wait outlives a restart of ph"),
    c(SCRIPT, "copied", "the text", r#"{"text":"..."}"#, "what was last copied in ph, with the mouse or in copy mode"),
    c(ARRANGE, "close <pane>...", "", "", "close panes and end their programs. A temporary one is discarded, and held for a day. The phantom and the page beside it are started anew instead, the phantom in the same talk"),
    c(SCRIPT, "close-tab <tab>", "", "", "close every pane in a tab. A tab, in all these commands, is its number, its name if no other has that, or last"),
    c(ARRANGE, "focus <pane> | --tab <tab>|next|previous | --waiting", PANE, PANE_JSON, "bring a pane, a tab or who waits longest to the front. It moves what the host user looks at, whoever asks"),
    c(SCRIPT, "move left|right|up|down [<pane>]", "", "", "focus the pane next to this one, or to <pane>. For an editor at its edge; docs/guide.md has the lines for Neovim"),
    c(ARRANGE, "hide <pane>...", "", "", "take sessions out of the tab row while they run on. Each still asks the host user and notifies them as before, also when it has only finished. They find it under hidden in the overview, and it is hidden again once they leave it. The panes of its tab that are not named stay"),
    c(ARRANGE, "show <pane>...", "", "", "give hidden sessions a tab again; ph show ID: about a past session"),
    c(SCRIPT, "zoom <pane> [--full] [--off]", "", "", "a pane floats over nearly all of its tab, or goes back. With --full it has the whole window. The tab in front stays: ph focus after it brings the pane into view, still zoomed"),
    c(SCRIPT, "resize <pane> left|right|up|down [CELLS]", "", "", "move the line beside or below a pane, by 5 cells or CELLS. The sidebar's width: ph set width=40"),
    c(SCRIPT, "move-pane <pane> [<tab>] [--below]", "the number of its tab", r#"{"tab":3}"#, "move a pane, with its program, to a tab of its own or into <tab>. There it is right of or below the pane in front"),
    c(SCRIPT, "swap-pane <pane> [--back]", "", "", "a pane changes places with the next one of its tab, or the one before. It goes round at the ends; both keep their programs"),
    c(SCRIPT, "layout <tab> [next|columns|rows|main-left|main-top|tiled|own]", "which one it is now", r#"{"layout":"tiled"}"#, "arrange all panes of a tab: columns, rows, one large, or a grid. main-left and main-top make the one in front large. next, the default, goes round them, and own is how they were before"),
    c(SCRIPT, "move-tab <tab> <to>", "", "", "move a tab to another place in the row: a number, or last"),
    c(SCRIPT, "rename-tab <tab> [NAME]", "", "", "name a tab (without NAME: after its first pane's folder)"),
    c(ARRANGE, "press KEY", "", "", "press a key of ph's own (ph keys) in the window used last. C-a in it is ph's prefix, also if that was changed: C-a w for the overview, C-a S for the settings, C-a d to detach"),
    c(TEMP, "quick [--right [PANE] | --below [PANE] | --tab] [--agent claude|codex|copilot | --shell] [-c DIR] [--no-focus] [PROMPT]", PANE, PANE_JSON, "start an agent with PROMPT in a temporary folder, or a shell command. In a new tab, or in DIR if you say one. With --shell PROMPT is a command, in one pair of quotes: it runs in the host user's shell, here (or in DIR), and the shell stays open. To learn how it ended, have it print a mark: ph quick --shell --right 'ph heavy make test; echo \"exit\"_code=$?', then ph wait PANE --text exit_code= and ph read PANE. The quotes inside keep the typed line from matching, and each further command there takes a mark of its own. --no-focus as for ph new. Without PROMPT, a box to type it in (C-a Space)"),
    c(TEMP, "keep [<pane or session>] [--name NAME] [--to DIR]", "where it is now", r#"{"folder":"/path"}"#, "a temporary session stays. It gets a name, and its folder moves to ~/.ph/kept, or to DIR"),
    c(TEMP, "tmp list", "one a line", r#"[{"name":"...","key":"...","pane":"p5","session":"<id>","folder":"/path","files":2,"changed":1790000000,"held":null}]"#, "temporary work: open, left behind, or discarded and still held. ph tmp restore has one back, ph tmp clean discards what was left behind"),
    c(TEMP, "tmp restore [NAME]", PANE, PANE_JSON, "what was discarded comes back in a new tab. Without NAME, the latest; after a day it is deleted"),
    c(TEMP, "tmp clean [--older-than 7d]", "how many", r#"{"discarded":2}"#, "discard what was left behind"),
    c(AUTO, "auto", "a line for each: when, how its last run went, when the next is, whether it is overdue", r#"[{"name":"deps-check","when":"weekly sat 09:00","says":"every Saturday at 09:00","next":1790000000,"paused":false,"overdue":false,"error":"","agent":"claude","model":"","folder":"/path","prompt":"...","cmd":"","skip_if":"","timeout":7200,"resume":true,"file":"/path","registered":false,"last":{a run},"running":{a run},"unfinished":[{a run}],"pane":"deps-check","state":"working"}]"#, "what ph starts by itself at set times; add, edit, run, log and more. A run that ended with failed, blocked-on-owner or interrupted is unfinished until auto continue or auto dismiss, whatever runs after it"),
    c(AUTO, "auto add NAME --when WHEN [--agent claude|codex|copilot] [--model ID] [-c DIR] [--skip-if CMD] [--timeout 2h] [--resume no] PROMPT", "when it will run, in words, and the next time", "as ph auto for this one", "run an agent with PROMPT in DIR (default: here) at set times. Nobody watches it, so have PROMPT end with one line in the file $PH_RUN_DIR/outcome: ok REPORT-FILE, nothing-to-do, failed REASON, or blocked-on-owner QUESTION if only the host user can decide. For a person, ph auto add alone is a box to type it in. WHEN is hourly, \"daily 07:00\", \"weekly sat 09:00\" or five fields of cron, in local time. --model takes a whole model id. --skip-if is a cheap command that runs first: if it exits with 0 no agent is started. Over its --timeout a run is ended. One that a restart cut off is resumed once, or not with --resume no. One that was missed, since the Mac slept, runs once when it is awake"),
    c(AUTO, "auto add NAME --when WHEN --cmd COMMAND [-c DIR]", "the same", "the same", "the same with a command in the host user's shell in place of an agent"),
    c(AUTO, "auto add FILE.conf", "the same", "the same", "take one that is declared in a file of key = value lines (when, agent, model, folder, prompt, cmd, skip-if, timeout, resume), beside a skill in a repository for example. The file stays where it is and is read at each run. Its folder is seen from the file"),
    c(AUTO, "auto edit NAME [--when WHEN] [any option of add] [PROMPT]", "the same", "the same", "change what is said, in its file; an empty value takes an option out. For a person, ph auto edit NAME alone is a box with what it has"),
    c(AUTO, "auto run NAME", "the id of the run", "the same, with run_id", "run it now. Its pane is in the tab auto and has its name, and nobody's focus moves"),
    c(AUTO, "auto continue NAME [ANSWER]", "the id of the run", "the same, with run_id", "go on with its latest unfinished run, in its own conversation. ANSWER is what the host user says to it. An error if it was a command or left no conversation"),
    c(AUTO, "auto dismiss NAME", "", "the same", "its unfinished runs need the host user no more. Nothing runs"),
    c(AUTO, "auto pause|resume NAME", "", "the same", "stop starting it, and go on. What was due meanwhile is not made up for"),
    c(AUTO, "auto log NAME [RUN]", "its runs, the latest last, and all that happened to one that was cut, continued or dismissed; with RUN what was on the screen of that one", r#"[{"run_id":"deps-check-20261226-0900","name":"deps-check","trigger":"clock","scheduled_at":1790000000,"start":1790000000,"end":1790000300,"exit":0,"outcome":"ok","reason":"","agent":"claude","model":"","session":"<id>","folder":"/path","log":"/path","report":"/path","counters":{},"resumed_from":"","trail":[{"at":1790000300,"what":"blocked-on-owner","why":"which of the two"},{"at":1790003600,"what":"continued","why":"the second"}]}]"#, "how its runs went. Outcomes: ok, nothing-to-do, failed, blocked-on-owner; interrupted when ph was stopped; missed and skipped when it was due and did not run"),
    c(AUTO, "auto rm NAME", "", r#"{"name":"deps-check"}"#, "forget it. What its runs left stays, and so does a file in a repository"),
    c(FIND, "find [WORDS] [--sessions | --projects] [--agent A] [--project DIR] [--live] [--temporary] [--all]", "one a line, its id first, the best match first", r#"[{"kind":"session","id":"<id>","title":"...","agent":"claude","project":"/path","folder":"/path","changed":1790000000,"turns":4,"last_prompt":"...","match":"...","pane":"p5","state":"idle"}]"#, "find past and running sessions, and projects, by words. Looks in titles, folders and all that the host user typed (--all: also what agents ran by themselves; --live: only what is open). Each word has to be there as it is typed; the palette (C-a f) also finds names via fuzzy search"),
    c(FIND, "show <id>", "the text", r#"as find for this one, with "prompts" and "reply"; a project has "all", its sessions"#, "what a session was about, or what happened in a project"),
    c(FIND, "open <id> [--tab | --right [PANE] | --below [PANE] | --here]", PANE, PANE_JSON, "resume a session, or open a shell in a project. In a new tab, beside a pane or in this one. If the session runs in a pane already, it prints that pane's name and opens nothing"),
    c(MAC, "heavy COMMAND ARGS...", "what the command prints", "", "run a build or a test suite so that the Mac stays usable. It waits until enough of the processor is idle, the load is not above 120 and one of up to three places is free, in the order in which they came, says so once on stderr, then runs COMMAND here at low priority with 2 jobs for cargo and make, and exits as it does. Not for a command that mostly waits, as for a model, nor for a bench: low priority makes short waits 5 times as long"),
    c(MAC, "awake [on | off | working]", "on, off or working, and with working whether it is awake now", "", "keep the Mac awake and its screen unlocked. on, or working: only while an agent works. Kept for next time, and the status line says awake meanwhile. A closed lid still puts it to sleep"),
    c(PERSON, "finder", "", "", "the palette (C-a f): find a pane, a session, a file or a command. Its first character picks: @ agents, / files, ! what waited, > commands, ? keys"),
    c(PERSON, "keys", "", r#"[{"key":"C-a s","does":"split right","command":"ph new --right PANE"}]"#, "every key and what it does (C-a ?)"),
    c(PERSON, "phantom", "the pane in front then", "", "go to the phantom, from it back to where you were. It is the one session that is always behind the φ at the left of the tab row, and starts if it is not there. The same as C-a g, M-0 and a click on φ"),
    c(PERSON, "phantom restore ADDRESS", "what it brought", "", "bring the notes of the phantom back from there, as on a new Mac. Only into notes that are still as ph made them, and only files that ph itself would send (ph set backup=ADDRESS). What the phantom may approve for you does not come back"),
    c(PERSON, "phantom log [WORD...] [--since 7d]", "one a line, the latest last", r#"one a line: {"t":"2026-12-26T16:08:16.501Z","kind":"told","pane":"shop","text":"..."}"#, "what the phantom saw and did: he (what you typed), woke, message (from a session), ran, read, wrote, told, yes (with the line of your mandate), refused, failed, said. WORDs pick the lines that have them all, a kind among them: ph phantom log yes"),
    c(PERSON, "p", "the same", "", "short for ph phantom"),
    c(PERSON, "ph", "the same", "", "the same as ph p"),
    c(PERSON, "a", "", "", "short for ph attach"),
    c(PERSON, "project", "its folder", "", "pick a project with fzf"),
    c(PERSON, "set [NAME=VALUE ...]", "every setting, or what each word changes", r#"{"glow":"medium","mode":"log","pins":["/path"]}"#, "every setting by group, with its value and what it takes. glow=high and the like change it, at once and kept for next time. C-a S is the same as a list to go through. The look, notifications, the phantom, awake, and prefix=C-b, the key before most of ph's own: ctrl and a letter, but for h i j k l m. A value with blanks is one word: ph set map='COMMAND'"),
    c(PERSON, "set pin=DIR | unpin=DIR", "the same", "", "the project that DIR is in stays at the top of the overview, also with nothing open in it; or no more"),
    c(PERSON, "set backup=ADDRESS|off", "what it is now", "", "send the history of the phantom's notes to a private repository of yours, which you have made: rules, tasks, backlog and kb with all that was deleted from them, which quote you and name your projects; never log.md, the briefs or a file with a line that looks like a secret. It opens a page that shows this, and y there sends them, now and then at the end of its turns, at most every 10 minutes, with the login that git has for it. The same again sends what is new at once. ADDRESS is https://HOST/PATH, git@HOST:PATH, ssh://git@HOST/PATH or the path of a repository on this Mac. ph asks before each sending whether a stranger can read it, and then sends nothing. off, what a new ph has: the history stays in ~/.ph/phantom.git"),
    c(PERSON, "set panel=on|off|floor|COMMAND", "what it is now", "", "what stands on the right half of the phantom's tab: the page of its tasks, nothing, the Phactory Floor, or a program of yours. floor is the plugin that comes with ph: cards with what waits for your answer. No plugin in ~/.ph/plugins can be named here. COMMAND has the program's path in it. sh -c runs it in ~/.ph/phantom with PH_BIN, PH_SOCK, PH_PANE, PH_THEME (ph's three colours, as rrggbb), PH_GRAPH (the command of map=, which is the program's to run). It gives each answer of yours to ph floor on its input, one message with its further lines set in by four blanks: that reaches the phantom at once as your own word, if ph saw you type there, and else as what a program sent. It is started again when it ends"),
    c(PERSON, "look", "who draws it", "", "how ph is drawn now, by Ghostty's shader or in cells. And why, and when the lights rest"),
    c(PERSON, "notify", "how they stand", r#"{"mode":"log","sent":3,"log":"/path","click":""}"#, "notifications: whether they are sent, how many today, the log and the app. There is one for each new row of what waits for you (ph waiting). ph set mode=on sends them; mode=log, the default, only writes them down; mode=off does neither"),
    c(PERSON, "notify log [--since 7d]", "one a line", "a list of them", "what was sent or would have been, and what not and why"),
    c(PERSON, "notify test", "", "", "one notification now"),
    c(PERSON, "kill-server [--force]", "", "", "stop the daemon and every pane, forget the layout. While an agent is open in it, only with --force"),
    c(PERSON, "restart [--then TEXT]", "", "", "start the installed ph in place of the one that runs. The window, tabs, splits and folders come back, and agents are resumed; other programs and the scrollback go. The phantom is woken with the sessions that were cut in a turn. --then: the session that runs this gets TEXT as a message afterwards"),
    c(PERSON, "setup", "", "", "set up what ph needs outside itself. It asks for each piece, says first what it would change, and can remember your answers"),
    c(PERSON, "setup minimal|standard|full", "", "", "the same without questions: only files in ~/.ph; with your Ghostty, zsh and Neovim configs and what your agents read; all there is"),
    c(PERSON, "setup --again", "", "", "once more what you chose before, for after an upgrade"),
    c(PERSON, "setup --check", "how each piece stands", r#"[{"piece":"shader","state":"missing","about":"...","fix":"ph setup --shader"}]"#, "how each piece stands, and what would put it right; before you have set anything up also what each would change. Changes nothing"),
    c(PERSON, "setup --all, or --shader --ghostty --prompt --zshrc --neovim --agents --notify --hook --trust", "", "", "do these at once. --ghostty and --zshrc add lines to your own configs, --neovim a file to yours, --agents the standing rules to what Claude Code, Codex and Copilot read at every start, for a session in ph, --notify four hooks to Claude Code's settings, by which ph knows when it waits for you, and which of its subagents does, and 12 rules by which it asks before it publishes, deletes a repository, releases or force-pushes"),
    c(PERSON, "setup --phantom", "", "", "never needed: put the phantom's files in place without opening it, and choose it. ph does that by itself each time it opens it. --undo phantom takes them out, turns it off and leaves its notes"),
    c(PERSON, "setup --undo [PIECE...]", "", "", "take out what ph setup put in and give your files back as they were (PIECE: shader ...)"),
    c(SCRIPT, "feed [NAME]", "a line of JSON for each thing that happens, and for each wrong line", "", "for a program that stays connected: each line of JSON shows in ph. docs/plugins.md says how. NAME is the plugin it is of; without one it only listens"),
    c(LOOK, "plugins", "for each its name and about line, what it has, and a line for each problem", r#"[{"name":"todo","about":"...","folder":"/path","from":"","off":"","command":"ph todo","key":"C-a t","opens":["gltf"],"feed":"running","again":false,"entry":"3 open","status":"","refused":"","rows":[{"pane":"...","name":"...","state":"blocked","message":"...","open":false}],"problems":["..."]}]"#, "the plugins in ~/.ph/plugins, what each has and what is wrong. Its command, key and kinds of file, how its feed is, and what to do about a problem in its plugin.conf, programs or key (docs/plugins.md)"),
    c(LOOK, "plugins restart NAME", "", "", "start the feed of a plugin again, or for the first time if ph has not started since it was put there"),
    c(LOOK, "plugins test NAME", "NAME: its test passed", "", "run the test of a plugin (test = COMMAND in its plugin.conf) against a ph of its own that nobody sees, with only this plugin in it. Exits with 1 and says why if it fails"),
    c(LOOK, "plugins find [WORDS]", "for each what it is, who made it and what its programs do", "", "the plugins on ph's list, which somebody has read and ph's maker said yes to"),
    c(LOOK, "plugins add NAME, or ADDRESS [FOLDER]", "NAME: its page is open", "", "fetch a plugin with git, one of the list by its name or any other from an address or a folder on this Mac, and show it to the host user: what it is, what it runs and when, its files and what is wrong with it. Nothing of it runs before they press y there. For an agent it asks them instead, and exits with 1"),
    c(LOOK, "plugins update [NAME]", "for each that was added, whether there is a newer one", "", "with NAME, show the host user what changed in it, which y takes. One whose files are not those they said yes to is off until then"),
    c(LOOK, "plugins check ADDRESS [FOLDER]", "its file for plugin-list/ in ph's repository", "", "what a program can say of a plugin before it goes on the list, and the lines to look at. Runs nothing of it, and exits with 1 and says why if it cannot go there"),
    c(LOOK, "plugins remove NAME", "NAME is gone, and where what it saved is", "", "end its feed and delete its folder, if it was added with ph plugins add"),
    c(LOOK, "skill [GUIDE]", "the guide", "", "what holds for every job in ph, or one guide. There are sessions, to start, brief, check and follow others, rav, for a project, a feature or research, and cards, for the Phactory Floor"),
    c(PERSON, "version", "", "", "which version of ph this is, for a bug report. As ph 0.1.0; so does ph --version"),
    c(LOOK, "help [COMMAND]", "", "", "one line for each command, or all of one, as ph COMMAND --help. ph help person and ph help scripts list the commands that this leaves out"),
];

/// Commands that ph runs itself, or the tests, and no one types.
pub const HIDDEN: [&str; 18] = ["told", "remind", "floor", "run-block", "daemon", "hook", "do", "screen-text", "index", "move-to", "shader-note", "dev-window", "phantom-open", "phantom-panel", "phantom-run", "phantom-send", "phantom-state", "phantom-wait"];

/// The whole word of a short one.
pub fn long(word: &str) -> &str {
    match word {
        "p" | "ph" => "phantom",
        "a" => "attach",
        w => w,
    }
}

impl Command {
    pub fn name(&self) -> &'static str {
        self.usage.split(' ').next().unwrap_or("")
    }

    /// The whole of it. What follows --json may be another program's.
    fn line(&self) -> String {
        let at = [" [COMMAND ", " [PROMPT]"].iter().find_map(|w| self.usage.find(w)).unwrap_or(self.usage.len());
        format!("ph {}{}{}", &self.usage[..at], if self.json.is_empty() { "" } else { " [--json]" }, &self.usage[at..])
    }
}

/// How a command that was called wrongly is called.
pub fn usage(name: &str) -> String {
    let all: Vec<String> = COMMANDS.iter().filter(|c| c.name() == name).map(Command::line).collect();
    format!("usage: {}", all.join(", or "))
}

const LEFT: usize = 30;
const WIDTH: usize = 88;

/// The commands of a heading, by the first row of each.
fn first(group: &str) -> impl Iterator<Item = &'static Command> {
    COMMANDS.iter().enumerate().filter(move |(i, c)| c.group == group && COMMANDS[..*i].iter().all(|b| b.name() != c.name())).map(|(_, c)| c)
}

/// One line for each: what it cannot do without, and the first sentence of what it does.
fn lines(group: &str) -> String {
    let line = |c: &Command| {
        let end = ["[", " |", " --"].iter().filter_map(|w| c.usage.find(w)).min().unwrap_or(c.usage.len());
        format!("  {:<w$}{}\n", format!("ph {} ", c.usage[..end].trim_end()), c.does.split(". ").next().unwrap_or(""), w = LEFT - 2)
    };
    format!("{group}\n\n{}\n", first(group).map(line).collect::<String>())
}

/// `ph help`: a line for each command, by what one wants to do. Of only one command all its forms, what it does and what it prints.
pub fn help(only: &str) -> String {
    if only.is_empty() {
        let named = |(word, group): &(&str, &str)| format!("{group}: ph help {word}\n\n  {}\n\n", wrap(&first(group).map(Command::name).collect::<Vec<_>>().join(", "), WIDTH).join("\n  "));
        return GROUPS.iter().map(|g| lines(g)).chain(ASIDE.iter().map(named)).collect();
    }
    if let Some((_, group)) = ASIDE.iter().find(|a| a.0 == only) {
        return lines(group);
    }
    let mut out = String::new();
    for c in COMMANDS.iter().filter(|c| c.name() == only) {
        // Not broken inside brackets.
        let mut depth = 0;
        let whole = |c: char| {
            depth += (c == '[') as i32 - (c == ']') as i32;
            if c == ' ' && depth > 0 { '\u{a0}' } else { c }
        };
        let left: Vec<String> = wrap(&c.line().chars().map(whole).collect::<String>(), WIDTH - 10).iter().map(|l| l.replace('\u{a0}', " ")).collect();
        out += &format!("  {}", left.join("\n          "));
        let prints = if c.prints.is_empty() { String::new() } else { format!(". Prints {}", c.prints) };
        let mut pad = LEFT.checked_sub(left[0].len() + 2).filter(|p| *p > 0 && left.len() == 1);
        for l in wrap(&format!("{}{prints}", c.does), WIDTH - LEFT) {
            out += &match pad.take() {
                Some(p) => format!("{:p$}{l}", ""),
                None => format!("\n{:LEFT$}{l}", ""),
            };
        }
        if !c.json.is_empty() {
            out += &format!("\n{:LEFT$}--json: {}", "", c.json);
        }
        out += "\n";
    }
    out
}

fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in s.split(' ') {
        match out.last_mut() {
            Some(l) if l.chars().count() + 1 + w.chars().count() <= width => *l += &format!(" {w}"),
            _ => out.push(w.into()),
        }
    }
    out
}

/// `ph skill`: what holds for every job, and which guides there are; with a name that guide.
pub fn skill(job: &str) -> Result<String, String> {
    if !job.is_empty() {
        return crate::told::guide(job);
    }
    // What stands before it, between two lines of dashes, is for a tool that loads skills as folders.
    Ok(include_str!("skill.md").splitn(3, "---\n").nth(2).unwrap_or("").trim_start().into())
}

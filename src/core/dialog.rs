// The dialogs that an agent shows on its own screen, for a card of the Phactory Floor: what the dialog says, whole, and the keys
// that its yes and its no are. The host user, 28 December 2026: "i want to be able to JUST PRESS YES and when i send this card, then
// the multiplexer would press WHATEVER IS NEEDED". A dialog that is not known for sure, or that does not fit on its screen, has no
// card: then only its tab can answer. Not here: the questions that Claude Code hands to ph itself (permit.rs).
use super::Core;
use super::answers::Effect;
use super::pane::Pane;
use super::tell::HIS;
use crate::client::plain;
use crate::clock::{self, Instant};
use crate::input::{self, KeyEv};
use crate::layout::PaneId;
use crate::proto::Req;
use crate::screen::screen_text;
use crate::state::State;
use crate::vt::{Key, Mode, Terminal};
use serde_json::{Value, json};
use std::time::Duration;

/// How often the screens are looked at, while a Floor stands there that can answer.
const LOOK: Duration = Duration::from_secs(1);

pub(super) struct Dialog {
    pub(super) code: String,
    pub(super) pane: PaneId,
    shown: Shown,
    since: i64,
    /// A question after a block that has left the screen. The action still stands in Claude Code's own list (recent.rs).
    pub(super) gone: bool,
    /// Their answer was pressed, and ph looks what comes of it (answers.rs). Meanwhile it waits for nobody and has no card.
    pub(super) given: bool,
    /// Since when it is not on the screen, after their answer was pressed.
    pub(super) left: Option<Instant>,
    /// Why nothing came of their last answer to it, for its card.
    pub(super) failed: String,
}

#[derive(PartialEq, Clone)]
pub(super) struct Shown {
    text: String,
    yes: Vec<&'static str>,
    /// None if no key says no: then the session is told so.
    no: Vec<&'static str>,
    /// Its yes is remembered, and there is no other: the card says so.
    lasting: bool,
    /// Its no ends the turn of the session, so the card says so.
    ends: bool,
    /// The agent has cut the command, so not all that a yes would be for stands here: there is no yes then, but in its tab.
    cut: bool,
    /// Claude Code has blocked it, and asks after the turn. The action can still be let through once the question has gone (recent.rs).
    block: bool,
    /// The answers of one that is neither yes nor no, in their order. With no key at all it is answered in its tab.
    options: Vec<Choice>,
}

#[derive(PartialEq, Clone)]
struct Choice {
    words: String,
    press: Vec<&'static str>,
    marked: bool,
    /// It is remembered for good, so it is given in its tab and never from a card.
    lasting: bool,
}

impl Default for Shown {
    fn default() -> Shown {
        Shown { text: String::new(), yes: Vec::new(), no: vec!["Escape"], lasting: false, ends: false, cut: false, block: false, options: Vec::new() }
    }
}

/// The question of Claude Code after a block of its auto mode: a frame directly above the input box, and that is the last thing on
/// the screen but for its status lines. A session that only quotes one has other rows between it and its box.
fn blocked(rows: &[&str]) -> Option<Shown> {
    let rule = |i: usize| rows.get(i).is_some_and(|r| r.starts_with("───"));
    let input = rows.iter().rposition(|r| r.starts_with('❯')).filter(|i| *i > 1 && rule(i - 1))?;
    let end = (0..input - 1).rev().find(|i| !rows[*i].is_empty()).filter(|i| rows[*i].starts_with('╰') && rows[*i].contains("ctrl+x o once"))?;
    let at = (0..end).rev().find(|i| !rows[*i].starts_with('│')).filter(|i| rows[*i].starts_with("╭ Run anyway?"))?;
    let no = if rows[end].contains("ctrl+x d deny") { vec!["C-x", "d"] } else { Vec::new() };
    let cut = rows[at..=end].iter().any(|r| r.contains('…'));
    Some(Shown { text: rows[at..=end].join("\n"), yes: if cut { Vec::new() } else { vec!["C-x", "o"] }, no, cut, block: true, ..Default::default() })
}

/// The numbered answers at the end of a screen, from the first to the last: the row where they begin, whether each is the marked one,
/// and its words. A long one goes on in the next row, which has no number. Only a number in column `at` is one of an answer: an answer
/// can quote the command, which may have rows that look like answers.
fn numbered(rows: &[&str], at: usize) -> Option<(usize, Vec<(bool, String)>)> {
    let answer = |r: &str| {
        let rest = r.trim_start_matches([' ', '❯', '›']);
        let lead = &r[..r.len() - rest.len()];
        let (n, words) = rest.split_once(". ").filter(|a| a.0.len() == 1 && lead.chars().count() == at)?;
        Some((n.parse::<usize>().ok()?, lead.contains(['❯', '›']), words.trim().to_string()))
    };
    let last = rows.iter().rposition(|r| answer(r).is_some())?;
    let first = rows[..=last].iter().rposition(|r| answer(r).is_some_and(|a| a.0 == 1))?;
    let all: Vec<_> = rows[first..=last].iter().filter_map(|r| answer(r)).collect();
    all.iter().enumerate().all(|(i, a)| a.0 == i + 1).then(|| (first, all.into_iter().map(|a| (a.1, a.2)).collect()))
}

/// The keys that go from the marked answer to this one, and choose it.
fn choose(all: &[(bool, String)], i: usize) -> Option<Vec<&'static str>> {
    let marked = all.iter().position(|a| a.0)?;
    Some(std::iter::repeat_n(if i < marked { "Up" } else { "Down" }, i.abs_diff(marked)).chain(["Enter"]).collect())
}

/// A question of Codex, as 0.180.0 draws it, seen on 28 December 2026: whether a folder is trusted, or a command may run. Escape is its
/// no: it leaves the folder untrusted, with the session at Codex's list of agents, or cancels the command and the turn with it. Of a
/// long command it leaves the middle out: "[… 33 lines] ⌃a view all".
fn of_codex(rows: &[&str]) -> Option<Shown> {
    let end = rows.iter().rposition(|r| !r.trim().is_empty())?;
    let (begins, yes) = match rows[end].trim() {
        "enter continue · esc back · ⌃c quit" => ("Folder access", "Trust and continue"),
        "Press enter to confirm or esc to cancel" => ("Would you like to run the following command?", "Yes, proceed (y)"),
        _ => return None,
    };
    let (first, all) = numbered(&rows[..end], 2)?;
    // A command that has this very line in it stands further in, and does not begin the card.
    let start = rows[..first].iter().rposition(|r| r.strip_prefix("  ") == Some(begins))?;
    let yes = choose(&all, all.iter().position(|a| a.1 == yes)?)?;
    let lasting = begins == "Folder access";
    // Also where the row that says so is cut itself, and where the command has that sign: then there is one look into the tab too many.
    let cut = rows[start..first].iter().any(|r| r.contains('…'));
    Some(Shown { text: rows[start..=end].join("\n"), yes: if cut { Vec::new() } else { yes }, lasting, ends: !lasting, cut, ..Default::default() })
}

/// Those of Copilot whose yes is for more than one thing: that all is allowed, or that a session goes on which another program may hold.
const IN_ITS_TAB: [&str; 2] = ["Enable autopilot mode", "Session in use"];

/// A question of Copilot, as 1.0.130 draws it, seen on 28 and 29 December 2026: whether a folder is trusted, for this session or for good,
/// an extension is started, a path outside of its folder may be used, an address be asked, or a command may run. It stands in a frame at the end of the screen, with at most the status line of the
/// host user below it, one row. Of a long command the beginning fits, and a row says that there is more. One without a plain yes, which
/// is for this once, is answered in its tab.
fn of_copilot(rows: &[&str]) -> Option<Shown> {
    let last = rows.iter().rposition(|r| !r.is_empty())?;
    let end = if last > 0 && rows[last - 1].starts_with('╰') { last - 1 } else { last };
    let start = rows[..end].iter().rposition(|r| !r.starts_with('│')).filter(|i| rows[*i].starts_with('╭') && rows[end].starts_with('╰'))?;
    let inner: Vec<&str> = rows[start + 1..end].iter().map(|r| r.trim_matches('│').trim_end()).collect();
    inner.last().filter(|r| r.ends_with("enter to select · esc to cancel"))?;
    let (first, all) = numbered(&inner, 3)?;
    // The row above the answers says what is asked, and nothing further up does: the first row is a title that the session writes itself
    // for a command (at27, at28). Between the two stands at most Copilot's row that the command is cut.
    let asks = inner.get(1..first)?.iter().rev().map(|r| r.trim()).find(|r| !["", "review full tool output before approving"].contains(r))?;
    // A no to any of these three ends the turn. The one for a path can have no answer "No", so all of them get Escape. 1.0.130-16.
    let turn = match asks {
        "Do you want to run this command?" | "Do you want to allow this access?" => true,
        "Do you want to allow this?" => inner[0].trim() == "Allow path access",
        _ => false,
    };
    // A no to these two does not end the turn: an extension is left out, and the session goes on.
    // In a narrow pane the row about the extension goes over two.
    let said = inner[1..first].iter().map(|r| r.trim()).filter(|r| !r.is_empty()).collect::<Vec<_>>().join(" ");
    let trust = asks == "Do you trust the files in this folder?" || said.ends_with(" It can access this session and influence session permissions.") && inner[0].starts_with(" Launch extension \"");
    let more = !turn && IN_ITS_TAB.contains(&inner[0].trim());
    if !turn && !trust && !more {
        return None;
    }
    let Some(yes) = all.iter().position(|a| a.1 == "Yes").filter(|_| !more) else {
        return Some(Shown { text: inner.join("\n"), no: Vec::new(), ends: turn, ..Default::default() });
    };
    let yes = choose(&all, yes)?;
    let cut = inner[..first].iter().any(|r| r.contains('…') || r.trim_start().starts_with(['↓', '↑']));
    Some(Shown { text: inner.join("\n"), yes: if cut { Vec::new() } else { yes }, ends: turn, cut, ..Default::default() })
}

/// The dialog at the end of a screen, as Claude Code 2.1.358 draws it: below a rule, with its answers, mostly numbered, of which the
/// one that is marked goes with Enter; or its question after a block of auto mode, which names its keys. Or one of Codex or Copilot.
pub(super) fn dialog(screen: &str) -> Option<Shown> {
    // ph's terminal drops signs that do not show or turn the direction of the text (at14). Should it keep one, it is written out.
    read(screen).map(|d| Shown { text: plain(&d.text), ..d })
}

fn read(screen: &str) -> Option<Shown> {
    let rows: Vec<&str> = screen.lines().map(str::trim_end).collect();
    blocked(&rows).or_else(|| of_codex(&rows)).or_else(|| of_copilot(&rows)).or_else(|| of_claude(&rows)).or_else(|| with_options(&rows))
}

/// The answers of its questions at the start that have no numbers. Only these: of others nobody could tell where one ends and the next begins.
const AT_START: [&str; 9] = ["Yes", "No (recommended)", "Use this MCP server", "Use this and all future MCP servers in this project", "Continue without using this MCP server", "No, disable external imports", "Yes, allow external imports", "No, exit", "Yes, I accept"];

/// A question of Claude Code that is not one of a yes and a no, seen on 29 December 2026: before it resumes an old conversation, with
/// numbered answers, and at its start in a folder that brings something along. It stands below a rule, with its last row at the end of the
/// screen. Only the numbered ones have options here. All others are answered in their tab, and so is one that allows everything or is
/// about a login.
fn with_options(rows: &[&str]) -> Option<Shown> {
    let end = rows.iter().rposition(|r| !r.trim().is_empty())?;
    let shown = |below: usize, options: Vec<Choice>| {
        let start = rows[..below].iter().rposition(|r| r.starts_with("───"))? + 1;
        let text = rows[start..=end].join("\n").trim_matches('\n').to_string();
        let low = text.to_lowercase();
        let login = ["login", "log in", "sign in", "sign-in", "api key", "password", "credential"].iter().any(|w| low.contains(w));
        let allows = options.iter().any(|o| ["Yes", "No"].contains(&o.words.split([' ', ',']).next().unwrap_or("")));
        let cut = text.contains('…');
        Some(Shown { text, no: Vec::new(), cut, options: if cut || login || allows { Vec::new() } else { options }, ..Default::default() })
    };
    if rows[end].trim() == "space to select · esc to reject all" {
        return shown(end, Vec::new());
    }
    if !["enter to confirm · esc to cancel", "enter to confirm · esc to reject", "enter to confirm · esc to disable"].contains(&rows[end].trim()) {
        return None;
    }
    let last = rows[..end].iter().rposition(|r| !r.trim().is_empty())?;
    let bare = rows[..=last].iter().rev().take_while(|r| AT_START.contains(&r.trim_start_matches([' ', '❯']))).count();
    if bare > 1 {
        return shown(last + 1 - bare, Vec::new());
    }
    let column = |r: &str| r.chars().take_while(|c| [' ', '❯'].contains(c)).count();
    let at = rows[..end].iter().rfind(|r| r.trim_start().starts_with("❯ ")).map(|r| column(r))?;
    let (first, all) = numbered(&rows[..end], at).filter(|a| a.1.len() > 1 && a.1.iter().filter(|o| o.0).count() == 1)?;
    // The words to the letter, also where they go on in the next row, which stands further in than the numbers.
    let mut words: Vec<String> = Vec::new();
    for r in rows[first..end].iter().filter(|r| !r.trim().is_empty()) {
        let begins = all.get(words.len()).is_some_and(|o| column(r) == at && r.trim_start_matches([' ', '❯']).starts_with(&format!("{}. {}", words.len() + 1, o.1)));
        match words.last_mut() {
            _ if begins => words.push(all[words.len()].1.clone()),
            Some(w) if column(r) > at => *w += &format!(" {}", r.trim()),
            _ => return None,
        }
    }
    let options = words.into_iter().enumerate().map(|(i, words)| {
        let lasting = ["ask again", "always", "never", "all future"].iter().any(|w| words.to_lowercase().contains(w));
        Some(Choice { press: choose(&all, i)?, marked: all[i].0, lasting, words: plain(&words) })
    });
    shown(first, options.collect::<Option<_>>()?)
}

fn of_claude(rows: &[&str]) -> Option<Shown> {
    // Those of "Trust this folder?" have no numbers. They count only as the last thing on the screen, over its own last row: a command
    // that quotes them above numbered answers would turn the keys round.
    let trust = |r: &str| ["No, exit", "Yes, I trust this folder"].into_iter().find(|w| r.trim_start_matches([' ', '❯']) == *w).map(|w| (r.trim_start().starts_with('❯'), w.to_string()));
    let mut ends = (0..rows.len()).rev().filter(|i| !rows[*i].is_empty());
    let lasting = ends.next().filter(|i| rows[*i].trim() == "enter to confirm · esc to cancel").and_then(|_| ends.next()).filter(|i| trust(rows[*i]).is_some());
    let (first, all) = match lasting {
        Some(last) if last > 0 => (last - 1, rows[last - 1..=last].iter().map(|r| trust(r)).collect::<Option<Vec<_>>>()?),
        _ => numbered(rows, 3)?,
    };
    // The seconds of a countdown are no other question.
    let still = |r: &&&str| !r.contains("automatically block this request in");
    // Numbers that a session only quotes have other rows below them. Below its own answers Claude
    // Code has one row, " tab to amend · esc to cancel". What stands under that can be a status line of theirs, but no rule: a dialog begins so.
    let mut below = rows[first..].iter().skip_while(|r| r.starts_with("   ") || r.starts_with(" ❯ ")).filter(still).filter(|r| !r.trim().is_empty());
    if lasting.is_none() && (below.next().is_some_and(|r| !r.to_lowercase().ends_with("esc to cancel")) || below.any(|r| r.starts_with("───"))) {
        return None;
    }
    // Its rule stands at the edge. One further in belongs to the command, and hides nothing of it.
    let start = rows[..first].iter().rposition(|r| r.starts_with("───"))? + 1;
    // Never one that says yes to more than this: "Yes, and don't ask again".
    let yes = all.iter().position(|a| a.1 == "Yes" || a.1.starts_with("Yes, I trust"))?;
    let no = all.iter().position(|a| a.1 == "No" || a.1.starts_with("No,"))?;
    let end = rows.iter().rposition(|r| !r.trim().is_empty())?;
    let text = rows[start..=end].iter().filter(still).copied().collect::<Vec<_>>().join("\n").trim_matches('\n').into();
    let cut = rows[start..first].iter().any(|r| r.contains('…'));
    Some(Shown { text, yes: if cut { Vec::new() } else { choose(&all, yes)? }, no: choose(&all, no)?, lasting: lasting.is_some(), cut, ..Default::default() })
}

/// The question of Copilot itself. One of another agent that it quotes is none.
fn copilots(t: &Terminal) -> Option<Shown> {
    of_copilot(&screen_text(t).lines().map(str::trim_end).collect::<Vec<_>>()).map(|d| Shown { text: plain(&d.text), ..d })
}

/// Whether one stands there now.
pub(super) fn stands(t: &Terminal) -> bool {
    dialog(&screen_text(t)).is_some()
}

/// So long after another key the screen may not show yet what that did, as a mark that moved: an Enter then is not taken for a yes.
const DRAWN: Duration = Duration::from_secs(1);

impl Pane {
    /// This key of theirs is the yes to the question whether something may run, as it stands on the screen: Enter with the mark on it,
    /// or its number, and after a block the letter behind C-x. Also where the command is cut, since the tab is the only place for that.
    pub(super) fn says_yes(&self, k: &KeyEv) -> bool {
        let (enter, one, once) = (k.key == Key::Enter && k.mods.is_empty(), k.text == "1", self.chord && k.text == "o");
        if !(once || (enter || one) && self.at_prompt() && self.typed_lately(DRAWN).is_none()) {
            return false;
        }
        let marked = |d: &Shown| d.text.lines().map(str::trim).rfind(|r| r.starts_with('❯')) == Some("❯ 1. Yes");
        let first = |d: &Shown| d.text.lines().map(|r| r.trim_start_matches([' ', '❯']).trim_end()).rfind(|r| r.starts_with("1. ")) == Some("1. Yes");
        dialog(&screen_text(&self.term)).is_some_and(|d| if d.block { once } else { d.may_run() && (enter && marked(&d) || one && first(&d)) })
    }

    pub(super) fn said_yes(&mut self) {
        self.allowed = Some((clock::epoch(), self.session().to_string()));
    }
}

impl Shown {
    /// It asks whether something may run, and not whether a folder is trusted or which answer is meant.
    fn may_run(&self) -> bool {
        !self.lasting && self.options.is_empty()
    }
}

impl Core {
    /// Whether the screens are to be looked at again, and when next.
    pub(super) fn dialogs_due(&self) -> Option<Instant> {
        self.looks().then(|| self.permits.looked.map_or_else(Instant::now, |t| t + LOOK))
    }

    /// With a Floor that can answer, and until something has come of what was answered there. Why nothing did outlasts a Floor that is closed.
    fn looks(&self) -> bool {
        self.board_answers() || self.permits.dialogs.iter().any(|d| d.given || !d.failed.is_empty())
    }

    /// Claude Code says no state while it asks something before its first line, so its pane would not wait for them.
    /// It turns on focus reports before each of these. Until then what stands there is from before it (at35, at36).
    fn silent_ones(&mut self) {
        const START: &str = "a question at its start";
        let silent = |p: &&Pane| p.exit.is_empty() && p.own.0 == State::None && (!p.at_prompt() || p.prompt == START);
        let begun = |p: &Pane| p.term.mode(Mode::FOCUS_EVENTS).unwrap_or(false);
        let asks = |p: &Pane| begun(p) && with_options(&screen_text(&p.term).lines().map(str::trim_end).collect::<Vec<_>>()).is_some() && self.fg_info(p).agent.is_some_and(|a| a.1 == "claude");
        let all: Vec<(PaneId, bool)> = self.panes.values().filter(silent).map(|p| (p.id, asks(p), p.prompt == START)).filter(|(_, now, was)| now != was).map(|(id, now, _)| (id, now)).collect();
        for (id, now) in all {
            if now {
                self.prompts(id, START);
            } else if let Some(p) = self.panes.get_mut(&id) {
                p.prompt.clear();
                self.settle(id);
            }
        }
    }

    /// Copilot asks whether to trust a folder and says `idle`, and for an extension `blocked` without a word: the pane waits for them all the same, for as long as the question is there.
    /// One that has said no state yet draws nothing: what stands there is from before it, and a yes would go to what it asks first (at26).
    pub(super) fn copilot_asks(&mut self, id: PaneId) {
        const ASKS: [&str; 3] = ["trust this folder", "start an extension", "a question for its tab"];
        let Some(p) = self.panes.get_mut(&id) else { return };
        let asks = of_copilot(&screen_text(&p.term).lines().map(str::trim_end).collect::<Vec<_>>()).filter(|d| !d.ends && p.own.0 != State::None);
        if let Some(d) = asks {
            let which = if d.yes.is_empty() && !d.cut { 2 } else { d.text.starts_with(" Launch extension") as usize };
            self.prompts(id, ASKS[which]);
        } else if ASKS.contains(&p.prompt.as_str()) {
            p.prompt.clear();
            self.settle(id);
        }
    }

    /// Which dialogs stand on the screens of agents that do not work. One that has changed is another one, with a code of its own.
    pub(super) fn look_for_dialogs(&mut self) {
        if !self.looks() {
            self.permits.dialogs.clear();
            return;
        }
        if self.permits.looked.is_some_and(|t| t.elapsed() < LOOK) {
            return;
        }
        self.permits.looked = Some(Instant::now());
        self.silent_ones();
        let asked = |id: PaneId| self.permits.holds(id);
        // The screen first: which program is in front is asked of macOS, and most panes at rest show no dialog.
        let shown = |p: &Pane| dialog(&screen_text(&p.term)).filter(|d| p.at_prompt() || d.block);
        let rest = self.panes.values().filter(|p| p.exit.is_empty() && p.state != State::Working && (p.own.0 != State::None || p.at_prompt()) && !asked(p.id));
        let now: Vec<(PaneId, Shown)> = rest.filter_map(|p| Some((p, shown(p)?))).filter(|(p, _)| self.fg_info(p).agent.is_some()).map(|(p, d)| (p.id, d)).collect();
        let mut was = std::mem::take(&mut self.permits.dialogs);
        let mut still = Vec::new();
        for (pane, shown) in now {
            // After their key the same words in other rows are the same question still: its pane has another width. Nor is it another one
            // when the mark has moved on its way to their answer.
            let d = match was.iter().position(|d| d.pane == pane && (d.shown == shown || d.given && words(&d.shown) == words(&shown))) {
                Some(i) => {
                    still.push(pane);
                    Dialog { gone: false, left: None, shown, ..was.remove(i) }
                }
                None => Dialog { code: self.permits.code(&shown.text), pane, shown, since: clock::epoch(), gone: false, given: false, left: None, failed: String::new() },
            };
            self.permits.dialogs.push(d);
        }
        // What was blocked can still be let through when its question has gone, unless they answered that in its tab.
        // And one that was answered stays until something has come of that. While ph holds a question of the same pane, nobody has looked.
        for mut d in was.into_iter().filter(|d| d.given || d.shown.block) {
            d.left = (d.given && !self.permits.holds(d.pane)).then(|| d.left.unwrap_or_else(Instant::now));
            let stands = |p: &Pane| p.exit.is_empty() && (d.gone || d.given || !p.unblocked) && self.fg_info(p).agent.is_some();
            if self.panes.get(&d.pane).is_some_and(stands) {
                self.permits.dialogs.push(Dialog { gone: d.shown.block, ..d });
            }
        }
        // Their key in the tab counts until the question has gone: on a busy Mac its agent draws that later than ph looks.
        self.panes.values_mut().filter(|p| !still.contains(&p.id)).for_each(|p| p.unblocked = false);
    }

    pub(super) fn dialogs_for_floor(&self) -> Vec<Value> {
        let of = |d: &Dialog| {
            let p = &self.panes[&d.pane];
            let (yes, no) = if d.gone { (if d.shown.cut { String::new() } else { "/permissions r".into() }, "nothing".into()) } else { (keys(&d.shown.yes), keys(&d.shown.no)) };
            let options: Vec<Value> = d.shown.options.iter().enumerate().map(|(i, o)| json!({"n": i + 1, "words": o.words, "marked": o.marked, "recommended": o.words.contains("recommended)"), "lasting": o.lasting})).collect();
            let resume = d.shown.options.iter().any(|o| o.words == "Resume full session as-is");
            let old = d.shown.text.lines().find_map(|l| l.trim().strip_prefix("This session is ")?.strip_suffix(" tokens.")?.split_once(" old and "));
            let (age, size) = old.filter(|_| resume).map_or_else(Default::default, |(a, s)| (a.to_string(), format!("{s} tokens")));
            json!({"code": d.code, "kind": "dialog", "gone": d.gone, "failed": d.failed, "lasting": d.shown.lasting, "ends": d.shown.ends, "agent": self.fg_info(p).agent.map_or("", |a| a.1), "pane": p.name, "session": p.session(), "name": self.called(d.pane), "about": p.about, "folder": self.fg_info(p).cwd, "asks": p.msg, "text": d.shown.text, "yes": yes, "no": no, "cut": d.shown.cut, "since": d.since, "options": options, "same": if resume { "resume" } else { "" }, "age": age, "size": size})
        };
        self.permits.dialogs.iter().filter(|d| !d.given && self.panes.contains_key(&d.pane)).map(of).collect()
    }

    /// The host user's answer to one: the keys that this dialog has for it, if it still stands there as the card showed it.
    pub(super) fn answer_dialog(&mut self, r: &Req) -> Result<String, String> {
        let gone = || format!("no question {} waits here: it was answered, or it has changed; nothing was answered", r.name);
        let d = self.permits.dialogs.iter().find(|d| d.code == r.name && !d.given).ok_or_else(gone)?;
        let (id, shown, left) = (d.pane, d.shown.clone(), d.gone);
        let p = self.panes.get(&id).ok_or_else(gone)?;
        // The one place for this rule: they must see all that they say yes to.
        if shown.cut && r.text == "yes" {
            let agent = match self.fg_info(p).agent.map_or("", |a| a.1) {
                "codex" => "Codex",
                "copilot" => "Copilot",
                _ => "Claude Code",
            };
            return Err(too_long(agent, &p.name, if left { "let it through there with /permissions" } else { "say yes there" }));
        }
        if left {
            return self.answer_blocked(r, id, &shown.text);
        }
        // As it is now, and not at the last look.
        if dialog(&screen_text(&p.term)).as_ref() != Some(&shown) {
            self.permits.looked = None;
            return Err(gone());
        }
        let name = p.name.clone();
        if !shown.block && shown.yes.is_empty() && shown.no.is_empty() && shown.options.is_empty() {
            return Err(in_its_tab(&name));
        }
        let option = r.text.parse::<usize>().ok().and_then(|n| shown.options.get(n.checked_sub(1)?));
        if option.is_none() && !shown.options.is_empty() {
            return Err(format!("this question has the answers 1 to {}, and no {}; nothing was answered", shown.options.len(), r.text));
        }
        if option.is_some_and(|o| o.lasting) {
            return Err(format!("this answer lasts beyond this question, so it is given in its tab, {name}; nothing was answered"));
        }
        if r.data != shown.text.as_bytes() || option.is_none() && !["yes", "no"].contains(&r.text.as_str()) {
            return Err("the card does not say letter by letter what is asked; nothing was answered".into());
        }
        let press = option.map_or(if r.text == "yes" { &shown.yes } else { &shown.no }, |o| &o.press);
        let said = option.map_or(r.text.clone(), |o| format!("answer {} ({})", r.text, o.words));
        if press.is_empty() {
            return Err(format!("this question names no key for {}; send {name} your words instead", r.text));
        }
        let line = format!("{name} showed a question ({}), {said} on its card of the Phactory Floor, by keys from a terminal window, {} pressed there: {}", r.name, keys(press), json!(shown.text));
        // A yes to what was refused lets the session go on. Anything else is over when the question has gone.
        let effect = if r.text == "yes" && shown.block { Effect::GoesOn(r.name.clone()) } else { Effect::Left(r.name.clone()) };
        self.press_answer(r, &r.text, id, press, &line, effect)?;
        if r.text == "yes" && shown.may_run() {
            self.panes.entry(id).and_modify(Pane::said_yes);
        }
        Ok(format!("{name} has the {}{}", if option.is_some() { "answer " } else { "" }, r.text))
    }

    /// The keys of an answer to the question that stands on the screen of a pane, once the ledger has it.
    fn press_answer(&mut self, r: &Req, answer: &str, id: PaneId, press: &[&'static str], line: &str, effect: Effect) -> Result<(), String> {
        self.panes[&id].hears()?;
        self.ledger(line)?;
        for k in press.iter().filter_map(|k| input::named_key(k)) {
            let sent = self.type_into(id, false, true, |p| input::encode_for(&p.term, &k));
            if !sent.ok {
                return Err(sent.err);
            }
        }
        if let Effect::Left(code) | Effect::GoesOn(code) = &effect {
            self.permits.dialogs.iter_mut().filter(|d| d.code == *code).for_each(|d| d.given = true);
            self.log(json!({"pane": self.name_of(Some(id)), "permit": code, "answer": answer}));
        }
        self.answer_pressed(&r.id, id, effect, answer == "no");
        Ok(())
    }

    /// Whether Copilot asks something in that pane, so that a yes for it is a key there and no message.
    /// Not one that has said no state yet: what stands there is from before it (at26).
    pub(super) fn copilot_shows(&self, id: PaneId) -> bool {
        self.panes.get(&id).is_some_and(|p| p.exit.is_empty() && p.own.0 != State::None && self.fg_info(p).agent.is_some_and(|a| a.1 == "copilot") && (p.at_prompt() || copilots(&p.term).is_some()))
    }

    /// The phantom reads a pane: which question stands there, since its yes is only for one that it has read.
    pub(super) fn phantom_read(&mut self, id: PaneId) {
        match copilots(&self.panes[&id].term) {
            Some(d) => self.permits.read.insert(id, to_the_letter(&d)),
            None => self.permits.read.remove(&id),
        };
    }

    /// The phantom's yes to a permission question of Copilot, by a line of the mandate that names these: the plain yes is pressed, for this
    /// once. The words of the phantom go into the ledger and never into the session. What stands on the screen is read here, and nothing
    /// that the agent writes comes in between that and the key.
    pub(super) fn yes_to_copilot(&mut self, r: &Req, id: PaneId, from: Option<PaneId>) -> Result<String, String> {
        let line = self.mandate_line(r, from).map_err(|e| format!("{e}; nothing was sent"))?;
        let (low, name) = (line.to_lowercase(), self.name_of(Some(id)));
        if !low.contains("copilot") || !low.contains("permission question") {
            return Err(format!("line {} of the mandate does not name Copilot's permission questions, and {name} asks one; nothing was answered", r.yes));
        }
        let shown = copilots(&self.panes[&id].term).ok_or_else(|| format!("ph does not know the question on its screen, so it is answered in its tab, {name}; nothing was answered"))?;
        if shown.cut {
            return Err(too_long("Copilot", &name, "say yes there"));
        }
        if shown.yes.is_empty() {
            return Err(in_its_tab(&name));
        }
        // A key of theirs may have moved the mark, and the screen does not show it yet.
        if let Some(why) = self.panes[&id].typed_lately(HIS) {
            return Err(format!("{why}; nothing was answered"));
        }
        let here = self.permits.dialogs.iter().find(|d| d.pane == id && words(&d.shown) == words(&shown));
        if here.is_some_and(|d| d.given) {
            return Err(format!("{name} was given an answer to this question a moment ago, and ph still looks what comes of it; nothing was answered"));
        }
        if self.permits.read.get(&id) != Some(&to_the_letter(&shown)) {
            return Err(format!("the question in {name} is another one than you read last; read it with ph read {name}, then answer. Nothing was answered"));
        }
        let known = here.map(|d| d.code.clone());
        let code = known.clone().unwrap_or_else(|| self.permits.code(&shown.text));
        let one = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        let said = format!("{name} asked on its screen, {} said yes: {} (line {}: {}), {} pressed there: {}", r.from, one(&r.text), r.yes, one(&line), keys(&shown.yes), json!(shown.text));
        let press = shown.yes.clone();
        if known.is_none() {
            self.permits.dialogs.push(Dialog { code: code.clone(), pane: id, shown, since: clock::epoch(), gone: false, given: false, left: None, failed: String::new() });
        }
        self.press_answer(r, "yes", id, &press, &said, Effect::Left(code))?;
        Ok(format!("{name} has the yes"))
    }
}

/// The words of a question without the mark at one of its answers, and without the rows that its width makes.
fn words(s: &Shown) -> String {
    s.text.split_whitespace().collect::<String>().replace(['❯', '›'], "")
}

/// The question as it is shown, but for the mark at one of its answers. Each blank counts, since a command can be another one by it.
fn to_the_letter(s: &Shown) -> String {
    let row = |r: &str| if r.trim_start().starts_with(['❯', '›']) { r.replacen(['❯', '›'], " ", 1) } else { r.into() };
    s.text.lines().map(row).collect::<Vec<_>>().join("\n")
}

fn too_long(agent: &str, name: &str, there: &str) -> String {
    format!("this command is longer than what {agent} shows; read it whole in its tab, {name}, and {there}. Nothing was answered")
}

fn in_its_tab(name: &str) -> String {
    format!("this question is answered in its tab, {name}; nothing was answered")
}

fn keys(k: &[&str]) -> String {
    k.join(" ")
}

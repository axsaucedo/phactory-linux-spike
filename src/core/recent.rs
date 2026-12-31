// A yes for an action that Claude Code's auto mode has blocked, when its question "Run anyway?" has left the screen because the
// session went on. The action still stands in `/permissions`, on the tab "Recently blocked", where `r` lets Claude try it again,
// once and with no rule; its check looks at it again. ph opens that tab, looks for the very call that the card showed, presses r
// there and closes it. The list shows seven rows of a call, and ctrl+o the next ones, so ph reads all of it first, and
// every call: only if exactly one is the one on the card, letter by letter, it goes back to that and presses. Else it presses nothing and
// closes the list. What a screen cannot tell is whether a full row ends in a blank, a new line or neither. "Always allow", an
// `Enter` on a row and the other tabs are never touched. As Claude Code 2.1.358 draws it, seen on 28 December 2026.
use super::Core;
use super::answers::Effect;
use super::dialog::dialog;
use crate::clock::Instant;
use crate::input;
use crate::layout::PaneId;
use crate::proto::{Reply, Req};
use crate::screen::screen_text;
use crate::state::State;
use serde_json::json;
use std::sync::mpsc::SyncSender;
use std::time::Duration;

/// All of it, from their key on. Then the list is closed again, and nothing is pressed in it.
const MOST: Duration = Duration::from_secs(8);
const LOOK: Duration = Duration::from_millis(100);
/// So long after a key the mark in the list would have moved, if there were another call.
const STAYS: Duration = Duration::from_millis(600);
/// Between the command and its Enter, and between r and Escape: what comes together could be taken for one paste.
const PAUSE: Duration = Duration::from_millis(300);

pub(super) struct Visit {
    code: String,
    /// What the Floor calls their answer (answers.rs).
    pub(super) id: String,
    pub(super) pane: PaneId,
    /// The call, as the card has it.
    call: Vec<Sign>,
    step: Step,
    pub(super) next: Instant,
    until: Instant,
    pub(super) reply: Option<SyncSender<Option<Reply>>>,
}

enum Step {
    /// The command is typed, and its Enter follows.
    Typed,
    /// The list is to come, or more of it: what stood there last, the rows of this call so far, those that are the one on the card,
    /// and when the last key was pressed.
    Look { last: (String, usize), got: Vec<String>, fit: Vec<(usize, String)>, since: Instant },
    /// All was looked at, and this one is it: back to it.
    Back { to: (usize, String), last: usize },
    /// There it is read once more, from its first row, since the list may have changed: how many rows were above, and those so far.
    Check { to: (usize, String), last: Option<usize>, got: Vec<String> },
    /// r was pressed, and Escape follows.
    Pressed,
}

/// What a call is made of, as a screen shows it.
#[derive(Clone, Copy)]
enum Sign {
    Letter(char),
    /// A row ends. The next letter may follow at once, after a blank or in a new line of the call: those of the three that it can be.
    End { joined: bool, blank: bool, line: bool },
}

/// The rows of a call one after the other, `end` with what lies between a row and the next.
fn signs(rows: &[String], end: impl Fn(&str, &str) -> Sign) -> Vec<Sign> {
    let mut all: Vec<Sign> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        all.extend((i > 0).then(|| end(&rows[i - 1], r)));
        all.extend(r.chars().map(Sign::Letter));
    }
    all
}

/// The call in the question that stood on the screen, and so on the card: what is below "Claude says", in a frame of its own. A row
/// that goes on with the one above is one blank further in. One that Claude Code itself has cut never gets here (dialog.rs).
fn asked(text: &str) -> Option<Vec<Sign>> {
    let rows: Vec<&str> = text.lines().collect();
    let says = rows.iter().position(|r| r.starts_with("│ Claude says:"))?;
    let rows: Vec<&str> = rows[says + 1..].iter().copied().take_while(|r| r.starts_with('│')).skip_while(|r| !r.starts_with("│ │")).collect();
    // Only a full row breaks a word, and none is longer than that.
    let full = rows.iter().map(|r| r.chars().count()).max()?;
    let call = rows.iter().map(|r| r.strip_prefix("│ │").map(|r| r.strip_prefix(' ').unwrap_or(r).trim_end().to_string())).collect::<Option<Vec<_>>>()?;
    let goes_on = |r: &str| r.starts_with(' ') && !r.starts_with("  ");
    // Behind a \ at the end of a line a blank could stand, which nobody sees and which changes what the next line is.
    if call.windows(2).any(|w| w[0].ends_with('\\') && !goes_on(&w[1])) {
        return None;
    }
    let long = |r: &str| r.chars().count() + "│ │ ".chars().count() >= full;
    let all = signs(&call, |r, next| if goes_on(next) { Sign::End { joined: long(r), blank: true, line: false } } else { Sign::End { joined: false, blank: false, line: true } });
    // The blank of a row that goes on is none of the call.
    let mut call = Vec::new();
    for s in all {
        if !(matches!(s, Sign::Letter(' ')) && matches!(call.last(), Some(Sign::End { line: false, .. }))) {
            call.push(s);
        }
    }
    (!call.is_empty()).then_some(call)
}

/// Whether what the list has shown so far is this call, letter by letter: None if it is another one, and else whether that is all of
/// it. The two are broken into rows at other places, also within a word.
fn same(asked: &[Sign], shown: &[Sign]) -> Option<bool> {
    use Sign::{End, Letter};
    let (mut i, mut j) = (0, 0);
    while j < shown.len() {
        match (*asked.get(i)?, shown[j]) {
            (Letter(x), Letter(y)) if x == y => (i, j) = (i + 1, j + 1),
            (End { joined, blank, line }, End { joined: o, blank: p, line: q }) if joined && o || blank && p || line && q => (i, j) = (i + 1, j + 1),
            (End { blank: true, .. }, Letter(' ')) | (Letter(' '), End { blank: true, .. }) => (i, j) = (i + 1, j + 1),
            (End { joined: true, .. }, Letter(_)) => i += 1,
            (Letter(_), End { joined: true, .. }) => j += 1,
            _ => return None,
        }
    }
    Some(i == asked.len())
}

/// The list as it stands there.
struct List {
    /// The marked call, with its number, which is its place.
    marked: String,
    at: usize,
    /// How many calls stand on the screen.
    all: usize,
    /// The rows of that one that are shown, how many are above them, and whether more follow.
    rows: Vec<String>,
    above: usize,
    more: bool,
    /// So many letters a row of a call can have.
    width: usize,
}

impl List {
    /// The rows so far as a call. A row with room left for the next word ends a line of the call. If the word had no room there, it
    /// can be a blank too, and in a full row anything.
    fn signs(&self, rows: &[String]) -> Vec<Sign> {
        signs(rows, |r, next| {
            let (long, word) = (r.chars().count(), next.split(' ').next().unwrap_or("").chars().count());
            Sign::End { joined: long >= self.width, blank: long + 1 + word > self.width, line: true }
        })
    }
}

/// The number of a marked row, 0 if it has none.
fn place(marked: &str) -> usize {
    marked.trim_start_matches(['❯', ' ']).split(". ").next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// None as well if anything in it is not known: then nothing is pressed.
fn list(screen: &str) -> Option<List> {
    const FRAME: &str = "   │ ";
    let rows: Vec<&str> = screen.lines().map(str::trim_end).collect();
    let top = rows.iter().rposition(|r| r.trim_start().starts_with("Permissions  Recently blocked"))?;
    let end = rows.iter().rposition(|r| r.contains("r to retry") && r.contains("esc to close")).filter(|i| *i > top)?;
    let rows = &rows[top + 1..end];
    let marked = rows.iter().find(|r| r.trim_start().starts_with('❯') && r.contains(". ✘"))?.trim();
    let at = Some(place(marked)).filter(|n| *n > 0)?;
    let all = rows.iter().filter(|r| r.contains(". ✘")).count();
    let lines: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].starts_with("  ╌╌╌")).collect();
    let [from, to] = lines[..] else { return None };
    let width = rows[from].chars().count().checked_sub(1 + FRAME.chars().count())?;
    let (call, below): (Vec<&str>, Vec<&str>) = rows[from + 1..to].iter().partition(|r| r.starts_with(FRAME.trim_end()));
    let rows = call.iter().map(|r| if *r == FRAME.trim_end() { Some(String::new()) } else { r.strip_prefix(FRAME).map(String::from) }).collect::<Option<_>>()?;
    // "… +3 lines, +7 above (ctrl+o to see more)", or "… +10 lines above (ctrl+o to see the first lines)".
    let number = |s: &str| s.trim_start_matches('+').split(' ').next().and_then(|n| n.parse::<usize>().ok());
    let (above, more) = match below.iter().map(|r| r.trim()).filter(|r| !r.is_empty()).collect::<Vec<_>>()[..] {
        [] => (0, false),
        [cut] => {
            let (counts, key) = cut.strip_prefix("… ")?.split_once(" (ctrl+o to see ")?;
            match (counts.split_once(", "), key) {
                (Some((_, above)), "more)") if above.ends_with(" above") => (number(above)?, true),
                (None, "more)") if !counts.contains("above") => (0, true),
                (None, "the first lines)") if counts.ends_with(" above") => (number(counts)?, false),
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(List { marked: marked.into(), at, all, rows, above, more, width })
}

/// The command stands alone in the input box, the last one on the screen. Claude Code has a no-break space behind its mark.
fn command_typed(screen: &str) -> bool {
    let rows: Vec<&str> = screen.lines().map(str::trim_end).collect();
    let rule = |i: usize| rows.get(i).is_some_and(|r| r.starts_with("───"));
    rows.iter().rposition(|r| r.starts_with('❯')).is_some_and(|i| i > 0 && rows[i][3..].trim() == "/permissions" && rule(i - 1) && rule(i + 1))
}

/// The list is there, and it is the last thing on the screen.
fn list_in_front(screen: &str) -> bool {
    screen.lines().any(|r| r.trim_start().starts_with("Permissions  Recently blocked")) && screen.trim_end().ends_with("esc to close")
}

impl Core {
    /// Their answer to a block whose question has gone. A no presses nothing, since the block stands anyway.
    pub(super) fn answer_blocked(&mut self, r: &Req, id: PaneId, text: &str) -> Result<String, String> {
        let p = self.panes.get(&id).ok_or("its pane is closed; nothing was answered")?;
        let name = p.name.clone();
        if r.data != text.as_bytes() || !["yes", "no"].contains(&r.text.as_str()) {
            return Err("the card does not say letter by letter what is asked; nothing was answered".into());
        }
        let ledger = |what: &str| format!("{name} had an action blocked ({}), {} on its card of the Phactory Floor, by keys from a terminal window, {what}: {}", r.name, r.text, json!(text));
        if r.text == "no" {
            self.ledger(&ledger("nothing pressed, the block stands"))?;
            self.permits.dialogs.retain(|d| d.code != r.name);
            return Ok(format!("{name} has the no"));
        }
        let call = asked(text).ok_or("ph cannot read the command on this card to the letter, or a line of it ends in a \\, so it cannot tell that it is the same one; nothing was pressed")?;
        if self.permits.visit.is_some() {
            return Err("ph is at another blocked action just now; nothing was pressed".into());
        }
        if p.state == State::Working {
            return Err(format!("{name} works; once it is at rest your yes can go in; nothing was pressed"));
        }
        p.hears()?;
        if let Some(why) = self.keeps_out(p, false) {
            return Err(format!("{why}; nothing was pressed"));
        }
        if self.permits.holds(id) || dialog(&screen_text(&p.term)).is_some() {
            return Err("something else asks there now; nothing was pressed".into());
        }
        self.ledger(&ledger("to be tried again from Claude Code's list of blocked actions"))?;
        let now = Instant::now();
        self.panes[&id].input.send(b"/permissions".to_vec());
        self.permits.visit = Some(Visit { code: r.name.clone(), id: r.id.clone(), pane: id, call, step: Step::Typed, next: now + PAUSE, until: now + MOST, reply: None });
        self.keep_keys(id);
        Ok(String::new())
    }

    /// What they type in that pane meanwhile comes after it, and never into the list.
    fn keep_keys(&mut self, id: PaneId) {
        self.panes.entry(id).and_modify(|p| p.telling = Some(Instant::now() + 2 * PAUSE));
    }

    /// The next step at that list, if it is time for it.
    pub(super) fn go_on_visiting(&mut self) {
        let Some(mut v) = self.permits.visit.take() else { return };
        let now = Instant::now();
        if now < v.next {
            self.permits.visit = Some(v);
            return;
        }
        self.keep_keys(v.pane);
        match self.visit(&mut v) {
            None => {
                self.permits.visit = Some(v);
            }
            Some(said) => {
                // One that did not go in keeps its card, with the reason on it: no yes is lost without a word.
                self.permits.dialogs.iter_mut().filter(|d| d.code == v.code).for_each(|d| (d.given, d.failed) = (said.is_ok(), said.as_ref().err().cloned().unwrap_or_default()));
                match &said {
                    Ok(_) => {
                        self.panes.entry(v.pane).and_modify(super::Pane::said_yes);
                        self.answer_pressed(&v.id, v.pane, Effect::GoesOn(v.code.clone()), false);
                        // What they typed there meanwhile goes in now, and the session may work for that.
                        if self.panes.get(&v.pane).is_some_and(|p| !p.later.is_empty()) {
                            self.answers.also_entered(v.pane);
                        }
                    }
                    // Once r was pressed it may have counted.
                    Err(why) => self.answer_entered(&v.id, Err(why), matches!(v.step, Step::Pressed)),
                }
                self.log(json!({"pane": self.name_of(Some(v.pane)), "permit": v.code, "answer": if said.is_ok() { "yes" } else { "not pressed" }, "why": said.as_ref().err()}));
                if let Some(reply) = v.reply {
                    let _ = reply.send(Some(said.map_or_else(Reply::err, Reply::text)));
                }
                self.see_to_permits();
            }
        }
    }

    /// The visit ends with no key. What stands in the input box is not known then, so nothing is typed there until it is seen empty.
    /// What the host user typed there meanwhile was for the input box. It never answers what `asks` there now, and never goes into a list
    /// that may still be open.
    fn leave(&mut self, id: PaneId, asks: bool, why: String) -> Option<Result<String, String>> {
        let p = self.panes.get_mut(&id)?;
        p.line = None;
        if !std::mem::take(&mut p.later).is_empty() {
            let name = p.name.clone();
            self.say(&name, format!("{}, so what you typed there just before was not typed", if asks { "asks something now" } else { "was left as it stands" }));
            self.dirty = true;
        }
        Some(Err(why))
    }

    fn visit(&mut self, v: &mut Visit) -> Option<Result<String, String>> {
        let now = Instant::now();
        let Some(p) = self.panes.get(&v.pane).filter(|p| p.exit.is_empty()) else {
            return Some(Err(if matches!(v.step, Step::Pressed) { "r was pressed at that action, and its session has ended since" } else { "its session has ended; nothing was pressed" }.into()));
        };
        let name = p.name.clone();
        let screen = screen_text(&p.term);
        // The screen is read anew for each key, and only what is ph's own to answer gets one.
        let read = p.hears().is_ok();
        let asks = p.at_prompt() || self.permits.holds(v.pane) || dialog(&screen).is_some();
        let ready = if matches!(v.step, Step::Typed) { p.state != State::Working && command_typed(&screen) } else { list_in_front(&screen) };
        if asks || !ready || !read {
            v.next = now + LOOK;
            if !asks && now + Duration::from_secs(3) < v.until {
                return None;
            }
            let why = match (asks, &v.step) {
                (true, _) => "something else asks there now",
                _ if !read => "its program has not read the last key",
                (_, Step::Typed) => "the command does not stand alone in its input box",
                _ => "Claude Code did not show its list of blocked actions",
            };
            let so_far = match v.step {
                Step::Typed => "nothing was pressed, and /permissions may still stand in its input box",
                Step::Pressed => return self.leave(v.pane, asks, format!("r was pressed at that action, but ph did not close the list, since {why}; look in its tab whether it was tried again")),
                _ => "ph pressed nothing more and left the screen as it is",
            };
            return self.leave(v.pane, asks, format!("{why}; {so_far}"));
        }
        let press = |core: &mut Core, key: &str| {
            let k = input::named_key(key);
            k.map(|k| core.type_into(v.pane, false, true, |p| input::encode_for(&p.term, &k)));
        };
        v.next = now + LOOK;
        match &v.step {
            Step::Typed => {
                press(self, "Enter");
                v.step = Step::Look { last: (String::new(), 0), got: Vec::new(), fit: Vec::new(), since: now };
            }
            Step::Look { .. } | Step::Back { .. } | Step::Check { .. } if now >= v.until || list(&screen).is_none() && now + Duration::from_secs(3) >= v.until => {
                press(self, "Escape");
                return Some(Err("ph could not read all of Claude Code's list of blocked actions; nothing was pressed".into()));
            }
            Step::Look { last, got, fit, since } => {
                let l = list(&screen)?;
                let moved = (l.marked.as_str(), l.above) != (last.0.as_str(), last.1);
                let begun = !last.0.is_empty();
                // Below the last one the mark stays, or begins again above.
                let all = begun && got.is_empty() && (!moved && since.elapsed() >= STAYS || moved && l.at <= place(&last.0));
                if all {
                    if place(&last.0) < l.all {
                        press(self, "Escape");
                        return Some(Err("ph could not read all of Claude Code's list of blocked actions; nothing was pressed".into()));
                    }
                    let [to] = &fit[..] else {
                        press(self, "Escape");
                        let why = if fit.is_empty() { "that action is no longer among the recently blocked ones, to the letter" } else { "more than one of the recently blocked actions looks like that one" };
                        return Some(Err(format!("{why}; nothing was pressed")));
                    };
                    v.step = Step::Back { to: to.clone(), last: 0 };
                    return None;
                }
                if !moved {
                    return None;
                }
                let (mut fit, last) = (fit.clone(), (l.marked.clone(), l.above));
                // The last rows of a long call are shown with some that were there before.
                let rows: Vec<String> = got.iter().take(l.above).cloned().chain(l.rows.iter().cloned()).collect();
                let is = if rows.len() == l.above + l.rows.len() { same(&v.call, &l.signs(&rows)) } else { None };
                if is.is_some() && l.more {
                    press(self, "C-o");
                    v.step = Step::Look { last, got: rows, fit, since: now };
                } else {
                    fit.extend((is == Some(true)).then(|| (l.at, l.marked.clone())));
                    press(self, "Down");
                    v.step = Step::Look { last, got: Vec::new(), fit, since: now };
                }
            }
            Step::Back { to, last } => {
                let l = list(&screen).filter(|l| l.at != *last)?;
                if (l.at, &l.marked) == (to.0, &to.1) {
                    v.step = Step::Check { to: to.clone(), last: None, got: Vec::new() };
                } else {
                    press(self, if l.at > to.0 { "Up" } else { "Down" });
                    v.step = Step::Back { to: to.clone(), last: l.at };
                }
            }
            Step::Check { to, last, got } => {
                let l = list(&screen).filter(|l| Some(l.above) != *last || (l.at, &l.marked) != (to.0, &to.1))?;
                let rows: Vec<String> = got.iter().take(l.above).cloned().chain(l.rows.iter().cloned()).collect();
                let is = if rows.len() == l.above + l.rows.len() { same(&v.call, &l.signs(&rows)) } else { None };
                if (l.at, &l.marked) == (to.0, &to.1) && is == Some(true) && !l.more {
                    press(self, "r");
                    (v.step, v.next) = (Step::Pressed, now + PAUSE);
                } else if (l.at, &l.marked) == (to.0, &to.1) && (got.is_empty() && l.above > 0 || is.is_some() && l.more) {
                    // After the last rows ctrl+o shows the first ones again.
                    press(self, "C-o");
                    v.step = Step::Check { to: to.clone(), last: Some(l.above), got: if l.above > 0 && got.is_empty() { Vec::new() } else { rows } };
                } else {
                    press(self, "Escape");
                    return Some(Err("Claude Code's list of blocked actions has changed meanwhile; nothing was pressed".into()));
                }
            }
            // It closes the list, and with that the yes counts.
            Step::Pressed => {
                press(self, "Escape");
                return Some(Ok(format!("{name} may try it again, once")));
            }
        }
        None
    }
}

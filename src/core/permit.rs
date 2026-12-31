// The permission questions that Claude Code has handed to ph (permit.rs beside main.rs), and whose answer to one counts: that of
// the Phactory Floor, right after a key of the host user on it. Not that of a session, and not a line in the
// phantom's chat, since what is typed there can be typed by a program. Each question has a code of its own.
use super::Core;
use super::answers::Effect;
use super::dialog::Dialog;
use super::recent::Visit;
use super::render::Client;
use crate::clock::Instant;
use crate::input::Ev;
use crate::layout::PaneId;
use crate::permit::WAITS;
use crate::told::{NO_MENU, STARTED_BY};
use crate::proto::{Reply, Req};
use crate::vt::{Key, Mods};
use crate::{auto, clock, proc};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::mpsc::SyncSender;
use std::time::Duration;

/// More at once go to their own panes: each holds a connection.
const MOST: usize = 50;
/// So many codes are not used again: an old one may still be on the Floor.
const SPENT: usize = 120;
/// So long after a key they still are where they pressed it.
const THERE: Duration = Duration::from_secs(60);
/// How often it is looked whether those who asked are still there.
const LOOK: Duration = Duration::from_secs(2);
/// For so many seconds after their yes to Claude Code's own question each one of ph's says why it comes.
const JUST: i64 = 120;

struct Ask {
    code: String,
    pane: PaneId,
    /// The subagent that asks, if one does.
    child: String,
    words: String,
    /// What the agent says of its command, in its own words.
    says: String,
    text: String,
    /// Why it comes, if they have just said yes to Claude Code's own question there.
    note: String,
    since: i64,
    /// The same moment by the clock that stands still while the Mac sleeps.
    asked: Instant,
    /// Its own menu may stand in the pane.
    menu: bool,
    /// The hook that waits, by its pid and when that began.
    hook: (i32, Option<u64>),
    reply: SyncSender<Option<Reply>>,
}

#[derive(Default)]
pub(super) struct Permits {
    asks: Vec<Ask>,
    spent: Vec<String>,
    count: u64,
    /// The program of the Floor that said it can answer: its pane, and the pid that this runs.
    board: Option<(PaneId, i32)>,
    /// What the file for the Floor says.
    wrote: String,
    /// The dialogs on the screens of agents, and when they were looked for (dialog.rs).
    pub(super) dialogs: Vec<Dialog>,
    pub(super) looked: Option<Instant>,
    /// The words of the question that the phantom read last in a pane, until a key goes there or the turn is over (dialog.rs).
    pub(super) read: HashMap<PaneId, String>,
    /// The list of blocked actions that ph has open in a pane, for a yes (recent.rs).
    pub(super) visit: Option<Visit>,
    /// The letters that the Floor takes after ph's prefix now, as it named them itself. `\r` is Enter.
    letters: String,
    /// The prefix was handed to the Floor, whose buttons glow.
    lent: Option<Lent>,
}

/// In which pane, by which window, and since when.
struct Lent {
    pane: PaneId,
    from: Option<u64>,
    at: Instant,
}

/// What the Floor gets for ph's prefix: `ESC [ N ~` with these, and `SIGN` and the code of a letter for that letter after it. Each says
/// how it is and none switches over, so the Floor cannot get out of step, and no key or paste arrives there as one of them.
const SIGN: u32 = 9000;
const DARK: u32 = SIGN;
const GLOW: u32 = SIGN + 1;

/// So long the Floor's buttons glow with no key after the prefix.
const GLOWS: Duration = Duration::from_secs(5);

impl Permits {
    /// A key went to the pane: whatever its menu asked may have its answer there, and Claude Code does not end the hook then. Where no menu stands a key has answered nothing. What the phantom has read there is over too.
    pub(super) fn over(&mut self, id: PaneId) {
        self.let_go(|a| a.pane == id && a.menu);
        self.read.remove(&id);
    }

    /// With an empty reply, or the hook would take it that ph has gone.
    fn let_go(&mut self, which: impl Fn(&Ask) -> bool) {
        for a in self.asks.extract_if(.., |a| which(a)) {
            let _ = a.reply.send(Some(Reply::ok()));
        }
    }

    /// Its turn is over, so nothing of it waits any more, with a menu or without. A subagent can work on.
    pub(super) fn turn_over(&mut self, id: PaneId) {
        self.over(id);
        self.let_go(|a| a.pane == id && a.child.is_empty());
    }

    /// The agent goes on from what it asked last. A long question is cut in its report. In other words than ours it is not known.
    pub(super) fn went_on(&mut self, id: PaneId, asked: &str) {
        let start = asked.trim_end_matches(['\u{2026}', '.']);
        self.let_go(|a| a.pane == id && !start.is_empty() && a.words.starts_with(start));
    }

    pub(super) fn due(&self) -> Option<Instant> {
        (!self.asks.is_empty()).then(|| Instant::now() + LOOK)
    }

    pub(super) fn holds(&self, id: PaneId) -> bool {
        self.asks.iter().any(|a| a.pane == id)
    }

    /// A letter and a number, which stand for this question only.
    pub(super) fn code(&mut self, what: &str) -> String {
        const LETTERS: &[u8] = b"abcdefghjkmnpqrstuvwxyz";
        loop {
            self.count += 1;
            let mut h = std::hash::DefaultHasher::new();
            (self.count, what).hash(&mut h);
            let n = h.finish() as usize;
            let code = format!("{}{}", LETTERS[n % LETTERS.len()] as char, 2 + n / LETTERS.len() % 8);
            if !self.spent.contains(&code) {
                self.spent.push(code.clone());
                let over = self.spent.len().saturating_sub(SPENT);
                self.spent.drain(..over);
                return code;
            }
        }
    }
}

impl Core {
    /// `ph hook --hold`: the agent in a pane, or its subagent `name`, asks for a permission.
    pub(super) fn permit(&mut self, r: Req, reply: SyncSender<Option<Reply>>) {
        let Some(p) = self.pane_by_name(&r.pane).filter(|_| !r.pane.is_empty()).and_then(|id| self.panes.get(&id)).filter(|p| !r.claims && r.from == p.name) else {
            // No session may ask in the name of another.
            let _ = reply.send(Some(self.refuse("permit", &r.pane, "", "no such pane, or the question does not come from it".into())));
            return;
        };
        let id = p.id;
        let child = p.children.iter().find(|c| c.id == r.name && !r.name.is_empty()).map(|c| (c.id.clone(), c.name.clone()));
        let words = String::from_utf8_lossy(&r.data).into_owned();
        if let Some((c, _)) = &child {
            self.child_asks(id, c, &words);
        }
        let menu = self.has_menus(id);
        if r.text.is_empty() || !self.board_answers() || menu && self.sees(id) || self.permits.asks.len() >= MOST {
            let _ = reply.send(Some(Reply::ok()));
            return;
        }
        let (child, name) = child.unwrap_or_default();
        let text = if name.is_empty() { r.text } else { format!("asked by its subagent: {name}\n{}", r.text) };
        // Claude Code can show a long script only in part, so ph asks again all the same.
        let (p, now) = (&self.panes[&id], clock::epoch());
        let note = p.allowed.as_ref().filter(|a| !a.1.is_empty() && a.1 == p.session() && (0..JUST).contains(&(now - a.0))).map_or(String::new(), |a| {
            // A yes lets all of it run, so only a command that is nothing else is called the release.
            let release = text.lines().find_map(|l| l.strip_prefix("command: ")).is_some_and(|c| c.starts_with("gh release create ") && !c.contains(['&', '|', ';', '$', '`', '\\', '<', '>', '(']));
            let (s, what) = (now - a.0, if release { "for the release alone" } else { "for this whole command" });
            format!("You answered Claude Code's own question in this session at {}, {s} second{} before this one. This is ph's question, {what}.", auto::clock(a.0), if s == 1 { "" } else { "s" })
        });
        let code = self.permits.code(&text);
        // Never the command: log.jsonl has no arguments, which may hold a password. What they allowed stands in the ledger.
        self.log(json!({"pane": r.pane, "permit": code}));
        self.permits.asks.push(Ask { code, pane: id, child, words, says: r.title, text, note, since: clock::epoch(), asked: Instant::now(), menu, hook: r.line.first().map_or((0, None), |pid| (*pid, proc::start_time(*pid))), reply });
        self.see_to_permits();
    }

    /// The questions that ph has for the Floor, for `state`: `A held` for one that Claude Code waits for, `A dialog` for one on its screen,
    /// `A gone` for one that has left it and can still be let through.
    pub(super) fn asks_known(&self) -> Vec<String> {
        let held = self.permits.asks.iter().map(|a| (a.pane, "held"));
        let dialogs = self.permits.dialogs.iter().filter(|d| !d.given).map(|d| (d.pane, if d.gone { "gone" } else { "dialog" }));
        held.chain(dialogs).map(|(id, how)| format!("{} {how}", self.name_of(Some(id)))).collect()
    }

    /// A Floor stands beside the phantom that has said it can answer, and it is still the same program.
    pub(super) fn board_answers(&self) -> bool {
        self.permits.board.is_some_and(|(id, pid)| self.panel() == Some(id) && self.panes.get(&id).is_some_and(|p| p.pid == pid && p.exit.is_empty()))
    }

    /// ph's prefix was pressed, by the host user's own keyboard. A Floor that has the keys and has named letters hears of it, so that its
    /// buttons glow with the tabs.
    pub(super) fn lend(&mut self) {
        let Some(pane) = self.focus().filter(|id| self.hand && self.board_answers() && self.panel() == Some(*id) && !self.permits.letters.is_empty()) else { return };
        self.permits.lent = Some(Lent { pane, from: self.from, at: Instant::now() });
        self.sign(pane, GLOW);
    }

    /// Whether what comes after the prefix is the Floor's: one of its letters. It gets that with a sign on it, and only so does a
    /// letter answer there. For all else its buttons turn dark, and ph does what it always does.
    pub(super) fn floor_takes(&mut self, e: &Ev) -> bool {
        let Some(l) = self.permits.lent.take() else { return false };
        let letter = match e {
            Ev::Key(k) if self.hand && Mods::SHIFT.contains(k.mods) && self.focus() == Some(l.pane) => {
                let c = if k.key == Key::Enter && k.mods.is_empty() { Some('\r') } else { k.text.chars().next().filter(|_| k.text.len() == 1) };
                c.filter(|c| self.permits.letters.contains(*c))
            }
            _ => None,
        };
        self.sign(l.pane, letter.map_or(DARK, |c| SIGN + c as u32));
        if let Some(p) = self.panes.get_mut(&l.pane).filter(|_| letter.is_some()) {
            p.hand = Some(Instant::now());
        }
        letter.is_some()
    }

    /// The prefix that the Floor heard of is over: something else is in front, that window has gone, or nobody pressed a key.
    pub(super) fn see_to_lent(&mut self) {
        let Some(l) = &self.permits.lent else { return };
        let (pane, lit, late) = (l.pane, l.at.elapsed(), l.at.elapsed() >= GLOWS || l.from.is_some_and(|id| self.ui.iter().all(|c| c.sub.id != id)));
        if late || !self.prefix || self.focus() != Some(pane) {
            self.dirty |= late;
            self.prefix &= !late;
            self.permits.lent = None;
            self.log(json!({"op": "dark", "after": lit.as_millis() as u64}));
            self.sign(pane, DARK);
        }
    }

    pub(super) fn lent_due(&self) -> Option<Instant> {
        self.permits.lent.as_ref().map(|l| l.at + GLOWS)
    }

    fn sign(&mut self, pane: PaneId, n: u32) {
        if let Some(p) = self.panes.get_mut(&pane) {
            p.his(format!("\x1b[{n}~").into_bytes());
        }
    }

    /// They look at the pane, where its own dialog is.
    fn sees(&self, id: PaneId) -> bool {
        self.visible(id) || self.ui.iter().any(|c| c.pane == Some(id))
    }

    /// It works for another session or for an automation (told.rs).
    fn alone(&self, id: PaneId) -> bool {
        self.panes.get(&id).is_some_and(|p| p.env.contains_key(STARTED_BY) || !p.auto.is_empty())
    }

    /// Whether its Claude Code can show a menu: it was started without the setting that ph gives where nobody sits, as one from before, one
    /// with settings of its own, or one that somebody typed into a shell. Its own command line says so.
    fn has_menus(&self, id: PaneId) -> bool {
        let pid = self.panes.get(&id).and_then(|p| self.fg_info(p).agent).map(|a| a.0);
        // The word behind --settings alone: a prompt can have these letters too.
        let no = |a: &str| a.split_whitespace().collect::<String>().contains(&format!("\"{NO_MENU}\":true"));
        let argv = pid.map_or(Vec::new(), proc::argv);
        !(argv.windows(2).any(|w| w[0] == "--settings" && no(&w[1])) || argv.iter().filter_map(|a| a.strip_prefix("--settings=")).any(no))
    }

    /// The host user is where they can answer it, and pressed a key there in the last minute: on the Floor, with this card open perhaps, in the
    /// pane, or in a window of that pane alone. Nobody is refused what they are about to answer.
    fn at_it(&self, id: PaneId) -> bool {
        let here = |c: &Client| c.used.elapsed() < THERE;
        let front = self.visible(id) || self.panel().is_some_and(|f| self.visible(f));
        self.ui.iter().any(|c| here(c) && (c.pane == Some(id) || front && c.pane.is_none()))
    }

    /// Lets go of what cannot wait here any longer: they have come to its pane, the Floor is gone, or the hook or the pane is. Its
    /// own dialog stands there. And writes what is left for the Floor.
    pub(super) fn see_to_permits(&mut self) {
        let answers = self.board_answers();
        for a in std::mem::take(&mut self.permits.asks) {
            let gone = !self.panes.contains_key(&a.pane) || a.hook.1.is_none() || proc::start_time(a.hook.0) != a.hook.1;
            if gone || !answers || a.menu && self.sees(a.pane) {
                let _ = a.reply.send(Some(Reply::ok()));
                if gone {
                    self.child_heard(a.pane, &a.child, &a.words);
                }
            } else if self.alone(a.pane) && a.asked.elapsed().as_secs() >= WAITS && !self.at_it(a.pane) {
                let name = self.name_of(Some(a.pane));
                // It is refused also where that cannot be written.
                if let Err(e) = self.ledger(&format!("{name} asked for a permission ({}), and nobody answered within {} minutes, so ph refused it for now: {}", a.code, WAITS / 60, json!(a.text))) {
                    eprintln!("ph: {e}");
                }
                let _ = a.reply.send(Some(Reply::text("late".into())));
                self.child_heard(a.pane, &a.child, &a.words);
                self.log(json!({"pane": name, "permit": a.code, "answer": "late"}));
            } else {
                self.permits.asks.push(a);
            }
        }
        self.look_for_dialogs();
        if self.permits.board.is_none() {
            return;
        }
        let of = |a: &Ask| {
            let p = &self.panes[&a.pane];
            json!({"code": a.code, "kind": "permission", "agent": self.fg_info(p).agent.map_or("", |a| a.1), "pane": p.name, "session": p.session(), "name": self.called(a.pane), "about": p.about, "folder": self.fg_info(p).cwd, "asks": a.words, "says": a.says, "text": a.text, "note": a.note, "since": a.since, "options": [], "same": "", "age": "", "size": ""})
        };
        let all = Value::from(self.permits.asks.iter().map(of).chain(self.dialogs_for_floor()).collect::<Vec<_>>()).to_string();
        if let Some(dir) = self.dir().filter(|_| all != self.permits.wrote) {
            // Whole or not at all: the Floor reads it whenever it changes.
            let (file, tmp) = (format!("{dir}/phantom/asks.json"), format!("{dir}/phantom/asks.json.tmp"));
            match std::fs::write(&tmp, &all).and_then(|()| std::fs::rename(&tmp, &file)) {
                Ok(()) => self.permits.wrote = all,
                Err(e) => eprintln!("ph: cannot write {file}: {e}"),
            }
        }
    }

    /// The program of the Phactory Floor, if it is that which asks: its pane and its pid. Not one that it starts, either, since only
    /// its own process has the card and the key.
    pub(super) fn floor_of(&self, r: &Req) -> Result<(PaneId, i32), String> {
        let floor = self.panel().and_then(|id| self.panes.get(&id)).filter(|p| !r.claims && r.from == p.name && r.line.first() == Some(&p.pid));
        floor.map(|p| (p.id, p.pid)).ok_or("only the program of the Phactory Floor itself answers a question; nothing was answered".into())
    }

    /// The same, right after a key or a click of the host user there.
    pub(super) fn by_their_key(&self, r: &Req) -> Result<(), String> {
        let (id, _) = self.floor_of(r)?;
        if !self.panes[&id].just_keyed(5) {
            return Err("ph has seen no key of the host user on the Phactory Floor just now; nothing was answered".into());
        }
        Ok(())
    }

    /// The request `answer`. One with the `id` of an earlier one presses nothing, and says what became of that.
    pub(super) fn answer(&mut self, r: &Req) -> Result<String, String> {
        self.floor_of(r)?;
        let asked = self.permits.asks.iter().find(|a| a.code == r.name).map(|a| a.pane).or(self.permits.dialogs.iter().find(|d| d.code == r.name).map(|d| d.pane));
        let pane = self.answers.pane_of(&r.id).or(asked.map(|id| self.name_of(Some(id))));
        let Some(pane) = pane.filter(|_| !r.id.is_empty()) else { return self.answer_once(r) };
        let words = format!("{} {} {}", r.text, r.name, String::from_utf8_lossy(&r.data));
        if let Some(before) = self.answer_comes(r, &pane, &words).map_err(|e| format!("{e}; nothing was answered"))? {
            return Ok(before);
        }
        let said = self.answer_once(r);
        match &said {
            Err(why) => self.answer_entered(&r.id, Err(why), false),
            // Nothing was to be pressed for it.
            Ok(_) if self.permits.visit.as_ref().is_none_or(|v| v.id != r.id) => self.answer_over(&r.id),
            Ok(_) => {}
        }
        said
    }

    fn answer_once(&mut self, r: &Req) -> Result<String, String> {
        let board = self.floor_of(r)?;
        if r.text == "ready" {
            if self.permits.board.replace(board) != Some(board) {
                self.permits.wrote.clear();
            }
            self.permits.letters = r.data.iter().filter(|b| b.is_ascii_alphanumeric() || **b == b'\r').map(|b| *b as char).collect();
            self.see_to_permits();
            return Ok(self.permits.letters.clone());
        }
        self.by_their_key(r)?;
        let Some(i) = self.permits.asks.iter().position(|a| a.code == r.name) else {
            let said = self.answer_dialog(r);
            self.see_to_permits();
            return said;
        };
        let (a, word) = (&self.permits.asks[i], &r.text);
        if !["yes", "no"].contains(&word.as_str()) || r.data != a.text.as_bytes() {
            return Err("the card does not say letter by letter what is asked; nothing was answered".into());
        }
        let name = self.name_of(Some(a.pane));
        let why = if r.title.is_empty() { String::new() } else { format!(" ({})", r.title) };
        // First the ledger, and no more than ph knows: that keys came from a window of a terminal app, and not who pressed them.
        self.ledger(&format!("{name} asked for a permission ({}), {word}{why} on its card of the Phactory Floor, by keys from a terminal window: {}", a.code, json!(a.text)))?;
        let a = self.permits.asks.remove(i);
        self.answer_pressed(&r.id, a.pane, Effect::Taken { hook: a.hook, child: !a.child.is_empty() }, r.text == "no");
        let _ = a.reply.send(Some(Reply::text(if r.title.is_empty() { word.clone() } else { format!("{word}\n{}", r.title) })));
        self.child_heard(a.pane, &a.child, &a.words);
        self.log(json!({"pane": name, "permit": a.code, "answer": word}));
        self.see_to_permits();
        Ok(format!("{name} has the {word}"))
    }
}

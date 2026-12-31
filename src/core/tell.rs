// `ph tell`: a message for the agent in a pane, typed and submitted in one step, with who
// sends it on its first line. It answers once the agent has it, or why not, or that it is
// held: until he has sent the line that he may have there. And a yes in the
// owner's name: only the phantom's, under a line of the mandate, which he writes, and in the ledger.
use super::Core;
use super::children::Asked;
use super::comments::Page;
use super::feed::short;
use super::pane::Pane;
use super::requests::{REACTS, one_line};
use crate::client::PHANTOM;
use crate::state::State;
use crate::clock::Instant;
use crate::input::{self, KeyEv};
use crate::layout::PaneId;
use crate::proto::{Reply, Req};
use crate::pty;
use crate::screen::screen_text;
use crate::vt::{self, Key, Mode, Mods};
use std::os::fd::AsRawFd;
use std::sync::mpsc::SyncSender;
use std::time::Duration;

/// Between the text and its Enter. Agents take what comes together with a paste for a
/// part of it, and would leave the message in the box.
const PAUSE: Duration = Duration::from_millis(300);

/// For so long after the owner typed in a pane nothing is typed there: he may not be done, also
/// when the line he typed is sent. A line that he has not sent keeps it out for as long as it is there.
pub(super) const HIS: Duration = Duration::from_secs(10);

/// When a message of ph's own is tried again, if the owner types there or a question is open.
const AGAIN: Duration = Duration::from_secs(15);

/// How long an agent may take to say that its turn has begun. On a busy Mac 3 s were too few: a sender heard that its message did not
/// arrive, though it had, and sent it twice.
const SLOW: Duration = Duration::from_secs(15);

/// How long a message is held for his line. Then its sender hears that it did not arrive.
const HELD: Duration = Duration::from_secs(30 * 60);

pub(super) struct Tell {
    pane: PaneId,
    text: String,
    /// For a yes: what it answers.
    yes: Option<Asked>,
    step: Step,
    /// When that step is over.
    due: Instant,
    /// None for what ph sends itself: it is tried again until it can be typed.
    reply: Option<SyncSender<Option<Reply>>>,
    /// The pane that sent it, which hears of it if it is held and then does not arrive.
    from: Option<PaneId>,
    /// Until his line there is sent, and `due` is when it is given up.
    held: bool,
    /// What the Phactory Floor calls it, if it is an answer from there (answers.rs).
    id: String,
    /// It is about the comments on this page (comments.rs).
    page: Option<Page>,
    /// For the phantom too it is typed if it can be: it is to go on after a stop of ph, and no session's message.
    typed: bool,
}

impl Tell {
    /// It holds up no other message now, but for one that is held behind it.
    fn later(&self) -> bool {
        self.reply.is_none() && self.step == Step::Wait && Instant::now() < self.due
    }

    /// From ph itself, which has no answer to wait for.
    fn of_ph(pane: PaneId, text: String) -> Tell {
        Tell { pane, text, yes: None, step: Step::Wait, due: Instant::now(), reply: None, from: None, held: false, id: String::new(), page: None, typed: false }
    }
}

/// What a session writes, with `> ` before each line whose first word is "from", as in the line of a sender. Only the first line of a message says
/// who sent it, and ph writes that one.
fn no_sender(text: &str) -> String {
    let lines = text.replace("\r\n", "\n").replace(['\r', '\x0b', '\x0c', '\u{85}', '\u{2028}', '\u{2029}'], "\n");
    let sender = |l: &str| {
        let mut words = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
        words.next().is_some_and(|w| w.eq_ignore_ascii_case("from"))
    };
    lines.split('\n').map(|l| if sender(l) { format!("> {l}") } else { l.into() }).collect::<Vec<String>>().join("\n")
}

#[derive(PartialEq)]
enum Step {
    Wait,
    /// The text is there, and Enter follows.
    Typed,
    /// Until its agent says that it began.
    Sent,
}

impl Core {
    /// A message of ph itself, which waits like any other until that session can take it.
    pub(super) fn ph_tells(&mut self, id: PaneId, text: String) {
        self.tells.push(Tell::of_ph(id, text));
    }

    pub(super) fn tell(&mut self, r: Req, reply: SyncSender<Option<Reply>>) {
        let Some(id) = self.pane_by_name(&r.pane).filter(|_| !r.pane.is_empty()) else {
            let _ = reply.send(Some(self.refuse("tell", &r.pane, "", format!("no such pane {}", r.pane))));
            return;
        };
        // In a shell the program in front is this very ph.
        let program = |p: &Pane| self.fg_info(p).agent.map_or_else(|| p.argv.first().and_then(|a| a.rsplit('/').next()).map_or("a program".into(), |a| a.replace(|c: char| !c.is_alphanumeric() && !"-_.".contains(c), "_")), |a| a.1.into());
        let named = |p: &Pane| if self.lead() == Some(p.id) { "the phantom".into() } else { program(p) };
        let from = self.panes.values().find(|p| p.name == r.from && !r.from.is_empty());
        let says = if r.claims { "a program that says it is " } else { "" };
        let who = match from {
            Some(p) => format!("{says}{} (pane {})", named(p), p.name),
            None if r.claims => format!("{says}of pane {}, which has closed", r.from),
            None => "a program outside of ph".into(),
        };
        let from = from.map(|p| p.id);
        if !r.yes.is_empty() && self.copilot_shows(id) {
            let _ = reply.send(Some(self.yes_to_copilot(&r, id, from).map_or_else(|why| self.refuse("tell", &r.pane, &r.yes, why), Reply::text)));
            return;
        }
        let said = if r.yes.is_empty() { Ok(r.text.trim().into()) } else { self.allowed(&r, id, from) };
        let said = match said {
            Ok(said) => said,
            Err(e) => {
                let _ = reply.send(Some(self.refuse("tell", &r.pane, &r.yes, format!("{e}; nothing was sent"))));
                return;
            }
        };
        let text = format!("From {who}, {}\n{}", crate::told::NOT_TYPED, no_sender(&said));
        let yes = self.panes.get(&id).filter(|_| !r.yes.is_empty()).map(|p| Asked::Need(p.needs.clone()));
        self.tells.push(Tell { yes, reply: Some(reply), from, ..Tell::of_ph(id, text) });
        self.go_on_telling();
    }

    /// The request `enter`: the host user's answer on a card of the Phactory Floor, for the session in a pane. It goes in as their own
    /// line, since it is one: the card showed it, and their key there sent it. With `ready` it only says that ph can do this.
    /// One with the `id` of an earlier one is never typed again, whatever became of that: a yes that goes in twice is worse than one that is asked again.
    pub(super) fn enter(&mut self, r: Req, reply: SyncSender<Option<Reply>>) {
        if r.text == "ready" {
            let _ = reply.send(Some(self.floor_of(&r).map_or_else(Reply::err, |_| Reply::ok())));
            return;
        }
        if !r.id.is_empty() {
            let new = self.floor_of(&r).and_then(|_| self.answer_comes(&r, &r.pane, &format!("{} {} {}", r.text, r.name, String::from_utf8_lossy(&r.data))));
            let said = match new {
                Ok(None) => None,
                Ok(Some(before)) => Some(Reply::text(before)),
                Err(e) => Some(self.refuse("enter", &r.pane, "", format!("{e}; nothing was typed"))),
            };
            if said.is_some() {
                let _ = reply.send(said);
                return;
            }
        }
        match self.line_of_card(&r) {
            // As a yes: never held for later, and what it answers is over once it is taken.
            Ok((id, text, asked)) => {
                self.tells.push(Tell { yes: Some(asked), reply: Some(reply), id: r.id, ..Tell::of_ph(id, text) });
                self.go_on_telling();
            }
            Err(e) => {
                self.answer_entered(&r.id, Err(&e), false);
                let _ = reply.send(Some(self.refuse("enter", &r.pane, "", format!("{e}; nothing was typed"))));
            }
        }
    }

    /// Where the answer goes, all that is typed and the question that it ends, once it is sure that it can be, that a key of theirs sent it, and that the ledger has it.
    fn line_of_card(&mut self, r: &Req) -> Result<(PaneId, String, Asked), String> {
        self.by_their_key(r)?;
        let id = self.pane_by_name(&r.pane).filter(|_| !r.pane.is_empty()).ok_or(format!("no such pane {}", r.pane))?;
        // The name of a pane that is closed can be that of another one now.
        self.learn(id);
        if !r.session.is_empty() && self.panes[&id].session() != r.session {
            return Err(format!("another session than the one that asked is in pane {} now", r.pane));
        }
        let said = std::str::from_utf8(&r.data).map_err(|_| "the answer is no text")?;
        // A paste could be left by the one, and a line that begins with the other is a command of the agent and no answer.
        if said.trim() != said || said.is_empty() || said.contains(|c: char| c.is_control() && c != '\n') || said.starts_with(['/', '!', '#', '&']) {
            return Err("the answer is empty, begins with / ! # or &, or has signs that do not show".into());
        }
        if !["yes", "no"].contains(&r.text.as_str()) || r.name.is_empty() || !r.name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) {
            return Err("it needs yes or no, and the name of its card".into());
        }
        // The Floor shows what waited some seconds ago. What comes without an id is a comment to a dialog that is over, and no answer.
        let p = &self.panes[&id];
        let asked = if r.name == r.pane && !r.id.is_empty() { self.still_asks(p, &r.title)? } else { Asked::Need(p.needs.clone()) };
        if let Some(why) = self.keeps_out(p, false) {
            return Err(why);
        }
        let card = if r.name == r.pane { "the card of this session".into() } else { format!("card {}", r.name) };
        self.ledger(&format!("{}, {} on {card} of the Phactory Floor (\"{}\"), by keys from a terminal window, typed there: {}", r.pane, r.text, one_line(&r.title), serde_json::json!(said)))?;
        Ok((id, format!("{said}\n(Given by the host user with their own key on {card} of the Phactory Floor.)"), asked))
    }

    /// Line `r.yes` of the mandate, if it is the phantom that says yes, and the host user lets it.
    pub(super) fn mandate_line(&self, r: &Req, from: Option<PaneId>) -> Result<String, String> {
        if r.claims || from.is_none() || from != self.lead() {
            return Err("only the phantom says yes in the host user's name, from its own pane".into());
        }
        let n = &r.yes;
        let mandate = format!("{}/mandate.md", self.dir().ok_or("ph has no folder with a mandate")?);
        let all = std::fs::read_to_string(&mandate).map_err(|e| format!("cannot read the mandate, {mandate}: {e}"))?;
        let who = all.lines().find_map(|l| l.trim().strip_prefix("**Who:**")).unwrap_or("").to_lowercase();
        if !who.split(|c: char| !c.is_alphanumeric()).any(|w| w == PHANTOM) {
            return Err(format!("the Who line of {mandate} does not name \"the phantom\", so the phantom may say yes to nothing; only the host user changes that"));
        }
        let number = n.bytes().all(|b| b.is_ascii_digit());
        let line = all.lines().find_map(|l| l.trim().strip_prefix(n.as_str())?.strip_prefix(". ")).filter(|_| number);
        line.map(String::from).ok_or_else(|| format!("{mandate} has no line {n:?}"))
    }

    /// The words of a yes under line `r.yes` of the mandate, once the ledger has it: the session
    /// that gets it looks there, and counts a yes without a line in it for nothing.
    fn allowed(&self, r: &Req, to: PaneId, from: Option<PaneId>) -> Result<String, String> {
        let one = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        let (line, n, dir) = (self.mandate_line(r, from)?, &r.yes, self.dir().unwrap_or_default());
        let need = self.panes.get(&to).filter(|p| !p.needs.is_empty()).map_or(String::new(), |p| format!(" for \"{}\"", one(&p.needs)));
        self.ledger(&format!("{} asked{need}, {} said yes: {} (line {n}: {})", r.pane, r.from, one(&r.text), one(&line)))?;
        Ok(format!("Yes, under line {n} of the host user's mandate: \"{line}\"\n{}\nDo not rely on this message: read line {n} yourself in {dir}/mandate.md, and go on only if it covers what you asked for. The yes is noted in {dir}/mandate-ledger.md.", r.text.trim()))
    }

    /// One more line in the ledger, with the time of the clock, in UTC.
    pub(super) fn ledger(&self, what: &str) -> Result<(), String> {
        use std::io::Write;
        let path = format!("{}/mandate-ledger.md", self.dir().unwrap_or_default());
        let mut buf = [0u8; 32];
        // SAFETY: gmtime_r fills a tm we own, and strftime writes at most the size it is given.
        let n = unsafe {
            let (t, mut tm) = (libc::time(std::ptr::null_mut()), std::mem::zeroed());
            libc::gmtime_r(&t, &mut tm);
            libc::strftime(buf.as_mut_ptr().cast(), buf.len(), c"%Y-%m-%d %H:%M:%S UTC".as_ptr(), &tm)
        };
        // One thing is one line, whatever words a program put into it. The words themselves stay as they are.
        let line = format!("- {}: {}\n", String::from_utf8_lossy(&buf[..n]), what.replace(|c: char| c.is_control() || "\u{2028}\u{2029}".contains(c), " "));
        std::fs::OpenOptions::new().create(true).append(true).open(&path).and_then(|mut f| f.write_all(line.as_bytes())).map_err(|e| format!("cannot write {path}: {e}"))
    }

    /// `ph done` of a session that another one started: that one is told, unless it waits for it anyway. If it is gone, or no agent, the
    /// phantom hears of it as of every end, and so it does for what it started itself.
    pub(super) fn tell_starter(&mut self, id: PaneId, proof: &str, to_try: &str) {
        let Some(p) = self.panes.get(&id) else { return };
        let Some(to) = self.panes.get(&p.by).filter(|s| self.lead() != Some(s.id) && s.own.0 != State::None && !self.waits_for(&s.name, id)) else { return };
        let text = format!("From ph: the session in pane {}, which you started, is done: {proof}\n{}", p.name, if to_try.is_empty() { "Check the proof before you go on with it.".into() } else { format!("Nobody has tried this yet, so it is not ready: {to_try}\nHave a session try it that did not build it, and that then says: ph tried {} \"WHAT CAME OF IT\"", p.name) });
        self.tells.push(Tell::of_ph(to.id, text));
        self.go_on_telling();
    }

    pub(super) fn tell_tried(&mut self, id: PaneId, by: &str, came: &str, wrong: bool) {
        let Some(p) = self.panes.get(&id) else { return };
        let Some(to) = self.panes.get(&p.by).filter(|s| self.lead() != Some(s.id) && s.own.0 != State::None && s.name != by) else { return };
        let what = if wrong { format!("is wrong, says {by}: {came}\nIt is not ready any more: it has to be mended, and then tried again by a session that did not build it: {}", p.to_try) } else { format!("was tried by {by}: {came}") };
        self.tells.push(Tell::of_ph(to.id, format!("From ph: what the session in pane {} built {what}", p.name)));
        self.go_on_telling();
    }

    /// A message of ph's own, which is tried again until it can be typed.
    pub(super) fn tell_of_ph(&mut self, id: PaneId, text: String) {
        self.tells.push(Tell { typed: true, ..Tell::of_ph(id, text) });
        self.go_on_telling();
    }

    pub(super) fn tell_due(&self) -> Option<Instant> {
        let his = self.panes.values().filter_map(|p| p.telling);
        // A held one goes on by the time since his keys.
        let (now, held) = (Instant::now(), self.tells.iter().filter(|t| t.held && t.step == Step::Wait).filter_map(|t| self.panes.get(&t.pane)));
        let keys = held.flat_map(|p| [p.typed.map(|t| t + PAUSE), p.typed.map(|t| t + HIS), p.asked.map(|t| t + PAUSE), p.asked.map(|t| t + HIS)]).flatten().filter(|t| *t > now);
        self.tells.iter().filter(|t| t.step != Step::Wait || t.reply.is_none()).map(|t| t.due).chain(his).chain(keys).min()
    }

    /// Each message as far as it can go now, one after another for one pane.
    pub(super) fn go_on_telling(&mut self) {
        let mut left: Vec<Tell> = Vec::new();
        for mut t in std::mem::take(&mut self.tells) {
            // One that is to be tried again holds nothing up.
            let first = (t.held || !t.later()) && !left.iter().any(|l| l.pane == t.pane && (!l.later() || t.held && l.held));
            let answer = if first { self.step(&mut t) } else { None };
            if let Some(page) = t.page.take() {
                left.extend(self.tell_page(t, page, answer));
                continue;
            }
            // Refused now, but its agent is there and may take it later.
            let agent = self.panes.get(&t.pane).filter(|p| p.own.0 != State::None && t.step == Step::Wait);
            match answer {
                Some(Err(_)) if t.held && agent.is_some() && Instant::now() < t.due => left.push(t),
                Some(Err(why)) if t.held => {
                    let (pane, text) = (self.name_of(Some(t.pane)), one_line(t.text.split_once('\n').map_or("", |t| t.1)));
                    let pane = if pane.is_empty() { "a pane".into() } else { format!("pane {pane}") };
                    let came = if t.step == Step::Sent { "may have arrived; look before you send it again" } else { "did not arrive, and is given up" };
                    left.extend(t.from.map(|from| Tell::of_ph(from, format!("From ph: your message to {pane} {came}: {why}. It began: {}", short(&text, 80)))));
                }
                Some(Err(_)) if t.reply.is_none() && agent.is_some() => {
                    t.due = Instant::now() + AGAIN;
                    left.push(t);
                }
                // Behind one that is held it is held too, or it would arrive before it.
                Some(Err(_)) if t.yes.is_none() && agent.is_some_and(|p| !p.at_prompt() && (p.unsent() || left.iter().any(|l| l.held && l.pane == t.pane))) => {
                    if let Some(reply) = t.reply.take() {
                        let _ = reply.send(Some(Reply::text("held".into())));
                    }
                    (t.held, t.due) = (true, Instant::now() + HELD);
                    let (pane, from) = (self.name_of(Some(t.pane)), self.name_of(t.from));
                    self.log(serde_json::json!({"op": "tell", "by": "held", "pane": pane, "from": from}));
                    left.push(t);
                }
                Some(answer) => {
                    // One of ph's own that a question caught between its text and its Enter: nobody waits for it, so the phantom hears of it.
                    if let Err(why) = &answer && t.reply.is_none() && t.id.is_empty() && t.step == Step::Typed && self.lead() != Some(t.pane) {
                        let of = short(&one_line(&t.text), 200);
                        let text = format!("From ph: a message of mine stands in the box of pane {} and is not sent: {why}. It says: {of}", self.name_of(Some(t.pane)));
                        eprintln!("ph: {text}");
                        left.extend(self.lead().map(|lead| Tell::of_ph(lead, text)));
                    }
                    self.answer_entered(&t.id, answer.as_ref().map(|_| ()).map_err(String::as_str), t.step != Step::Wait);
                    if let Err(why) = &answer && t.yes.is_some() {
                        let pane = self.name_of(Some(t.pane));
                        let pane = if pane.is_empty() { "a pane that is closed" } else { pane.as_str() };
                        if let Err(e) = self.ledger(&format!("{pane} did not get the yes above: {why}")) {
                            eprintln!("ph: {e}");
                        }
                    }
                    if let Some(reply) = t.reply {
                        let pane = self.name_of(Some(t.pane));
                        let _ = reply.send(Some(answer.map_or_else(|why| self.refuse("tell", &pane, "", why), |a| Reply::text(a.into()))));
                    }
                }
                None => left.push(t),
            }
        }
        self.tells = left;
        // The message is sent: now what he typed meanwhile.
        // Never into Claude Code's list, while ph is at it.
        let visited = self.permits.visit.as_ref().map(|v| v.pane);
        let mut lost = None;
        for p in self.panes.values_mut().filter(|p| Some(p.id) != visited && p.telling.is_some_and(|t| Instant::now() >= t)) {
            p.telling = None;
            for b in std::mem::take(&mut p.later) {
                match p.no_room(&b) {
                    None => p.his(b),
                    // What of his line is there is not known any more.
                    why => (lost, p.line) = (why, None),
                }
            }
        }
        if let Some(why) = lost {
            self.say("not typed", why);
        }
    }

    /// A message of ph's own, tried again until it can be typed.
    pub(super) fn tell_from_ph(&mut self, pane: PaneId, text: String) {
        self.tells.push(Tell::of_ph(pane, text));
        self.go_on_telling();
    }

    pub(super) fn tell_of_page(&mut self, pane: PaneId, text: String, page: Page) {
        self.tells.push(Tell { page: Some(page), ..Tell::of_ph(pane, text) });
        self.go_on_telling();
    }

    /// The same for the comments on a page: held for his line or a question for as long as any message, and then his to see to.
    fn tell_page(&mut self, mut t: Tell, mut page: Page, answer: Option<Result<&'static str, String>>) -> Option<Tell> {
        let agent = self.panes.get(&t.pane).is_some_and(|p| p.own.0 != State::None) && t.step == Step::Wait;
        match answer {
            Some(Ok(_)) => {
                self.page_arrived(page);
                return None;
            }
            Some(Err(why)) if agent && (!t.held || Instant::now() < t.due) => {
                self.page_on_its_way(&mut page, Some(&why));
                if !t.held {
                    (t.held, t.due) = (true, Instant::now() + HELD);
                }
            }
            Some(Err(why)) => {
                self.undelivered(page, &why);
                return None;
            }
            None if t.step != Step::Wait => self.page_on_its_way(&mut page, None),
            None => {}
        }
        t.page = Some(page);
        Some(t)
    }

    /// `ph send` typed `data` in a pane: `he`, or another session, whose own text is no line of
    /// his. An Enter ends the line. Nothing of that if it did not go in.
    pub(super) fn sent_to(&mut self, id: PaneId, data: Vec<u8>, he: bool, hand: bool) -> Reply {
        let asked = self.panes.get(&id).is_some_and(Pane::at_prompt); // it answers that, and then it asks no more
        if !hand && !asked {
            let name = self.name_of(Some(id));
            // Without its line to type in Copilot has a reason of its own (`no_line`), which type_into gives.
            if self.asks_on_screen(id) && !self.no_line(id) {
                return Reply::err(format!("{name} asks the host user something on its screen, and only their keyboard answers there; ph tell reaches it"));
            }
            if self.begins_a_command(id, &data) {
                return Reply::err(format!("C-x begins a command of Claude Code in {name}, and only the host user's keyboard does that"));
            }
        }
        let enter = data.ends_with(b"\r") || data == b"\x1b[13u";
        let sent = self.type_into(id, he, hand, |_| data);
        if sent.ok
            && !asked
            && (enter || he)
            && let Some(p) = self.panes.get_mut(&id)
        {
            p.line = enter.then(String::new);
        }
        sent
    }

    /// The next step of a message, if it is time for it, and what came of it once that is known.
    fn step(&mut self, t: &mut Tell) -> Option<Result<&'static str, String>> {
        let Some(p) = self.panes.get(&t.pane) else { return Some(Err("it was closed".into())) };
        let now = Instant::now();
        let over = now >= t.due;
        match t.step {
            // Enter was sent there just now, and what follows at once would be joined to that line.
            Step::Wait if t.held && p.asked.is_some_and(|a| a.elapsed() < PAUSE) => return None,
            Step::Wait => {
                let why = self.keeps_out(p, t.held);
                // ph's word to go on is typed there if it can be: after a start of ph no hook may wait yet.
                if t.yes.is_none() && (!t.typed || why.is_some()) && self.by_hook(p) && self.post(&t.text) {
                    let (pane, from) = (p.name.clone(), self.name_of(t.from));
                    let why = why.map(|w| super::reason(&w, std::slice::from_ref(&p.msg)));
                    self.log(serde_json::json!({"op": "tell", "by": "hook", "pane": pane, "from": from, "why": why}));
                    return Some(Ok("taken"));
                }
                // With room for the marks of a paste and the Enter, or that would be left out.
                if let Some(why) = why.or_else(|| p.input.full(t.text.len() + 20)) {
                    let late = if t.yes.is_some() && p.unsent() { ", and a yes is not held for later" } else { "" };
                    return Some(Err(format!("{why}{late}; nothing was typed")));
                }
                // Without bracketed paste each line would be a message of its own.
                let whole = p.term.mode(Mode::BRACKETED_PASTE).unwrap_or(false);
                let text = if whole { t.text.clone() } else { one_line(&t.text) };
                (t.step, t.due) = (Step::Typed, now + PAUSE);
                p.input.send(vt::paste(text.as_bytes(), whole));
                self.panes.entry(t.pane).and_modify(|p| p.telling = Some(now + PAUSE));
            }
            Step::Typed if over && (p.at_prompt() || self.no_line(t.pane)) => {
                self.panes.entry(t.pane).and_modify(|p| p.line = None); // the next message would be joined to it
                return Some(Err("it asked something just now; the text was typed, but not submitted".into()));
            }
            Step::Typed if over => {
                // As it is at the Enter: a turn may have begun since the text was typed, and then no other is reported for this one.
                let busy = p.state == State::Working;
                let enter = input::named_key("Enter")?;
                let sent = self.type_into(t.pane, false, false, |p| input::encode_for(&p.term, &enter));
                if !sent.ok {
                    self.panes.entry(t.pane).and_modify(|p| p.line = None); // as above
                    return Some(Err(format!("the text was typed, but not submitted, since its Enter was not: {}", sent.err)));
                }
                // As before the Enter: agents take what comes together with it for one paste.
                self.panes.entry(t.pane).and_modify(|p| p.telling = Some(now + PAUSE));
                if busy {
                    // It has it when this turn ends (set_status).
                    if let Some(p) = self.panes.get_mut(&t.pane).filter(|_| t.yes.is_some()) {
                        p.yes = t.yes.take();
                    }
                    return Some(Ok("queued"));
                }
                // Where nobody waits for the answer there is time for an agent on a busy Mac.
                (t.step, t.due) = (Step::Sent, Instant::now() + if t.reply.is_some() { REACTS } else { SLOW });
            }
            // It has said another state since.
            Step::Sent if p.asked.is_none() => {
                self.answered(t.pane, t.yes.take());
                return Some(Ok("taken"));
            }
            Step::Sent if over => return Some(Err("the text was typed and submitted, but its agent has not begun a turn; ph read shows what is there".into())),
            _ => {}
        }
        None
    }

    /// The phantom that is Claude Code has a hook that waits behind each turn (lead/wait.rs), and that hands over what sessions tell it, so
    /// that only the host user's words stand in their chat. Not at a question or in a pane that is not ready: that is told to the sender as for any other pane.
    fn by_hook(&self, p: &Pane) -> bool {
        let ready = p.exit.is_empty() && !p.unopened && !p.at_prompt() && p.own.0 != State::None;
        ready && self.lead() == Some(p.id) && self.fg_info(p).agent.is_some_and(|a| a.1 == "claude")
    }

    /// Puts a message where that hook finds it. A file, so that a restart loses none.
    fn post(&self, text: &str) -> bool {
        use std::io::Write;
        let Some(dir) = self.dir() else { return false };
        let line = format!("{}\n", serde_json::json!({"t": crate::clock::epoch(), "text": text}));
        let put = || {
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/{PHANTOM}/.post"))?;
            f.lock()?;
            f.write_all(line.as_bytes())
        };
        put().map_err(|e: std::io::Error| eprintln!("ph: a message for the phantom: {e}")).is_ok()
    }

    /// Why nothing may be typed in a pane now. One that was `held` for his line goes right after it, once a
    /// turn goes on. An Enter that began none may have opened a menu, and then it waits as any other.
    pub(super) fn keeps_out(&self, p: &Pane, held: bool) -> Option<String> {
        if !p.exit.is_empty() {
            return Some("its program has ended".into());
        }
        if p.unopened {
            return Some(p.not_open());
        }
        if p.at_prompt() {
            let asks = [p.kind.as_str(), &p.msg].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(": ");
            return Some(format!("it asks something ({asks})"));
        }
        if self.no_line(p.id) {
            return Some("the line to type in is not on its screen, so it may be asking the host user something".into());
        }
        let rest = if held && p.state == State::Working { PAUSE } else { HIS };
        if let Some(why) = p.typed_lately(rest) {
            return Some(why);
        }
        if p.unsent() {
            return Some("the host user may have a line there that they have not sent".into());
        }
        match self.fg_info(p).agent {
            // It may be at a question, and we would not know.
            Some(_) if p.own.0 == State::None => Some("its agent has not said its state, and may be asking something".into()),
            None if p.own.0 == State::None => Some("no agent runs there (ph send types into any program)".into()),
            _ => None,
        }
    }
}

impl Pane {
    /// The host user typed there less than `rest` ago.
    pub(super) fn typed_lately(&self, rest: Duration) -> Option<String> {
        self.typed.filter(|t| t.elapsed() < rest).map(|t| format!("the host user typed there {} seconds ago", t.elapsed().as_secs()))
    }

    /// He may have a line there that he has not sent.
    fn unsent(&self) -> bool {
        let shown = || [self.typed, self.asked].into_iter().flatten().all(|t| t.elapsed() >= HIS);
        self.line.as_ref().is_none_or(|l| !l.is_empty()) && !(shown() && self.box_empty())
    }

    /// The input box of Claude Code is on the screen with nothing in it: its mark alone in a row
    /// between two rules, as 2.1.357 draws it. The last such mark, since its talk may quote one.
    fn box_empty(&self) -> bool {
        let text = screen_text(&self.term);
        let rows: Vec<&str> = text.lines().collect();
        let rule = |i: usize| rows.get(i).is_some_and(|r| r.starts_with("───"));
        rows.iter().rposition(|r| r.starts_with('❯')).is_some_and(|i| i > 0 && rows[i].trim() == "❯" && rule(i - 1) && rule(i + 1))
    }

    /// Bytes that he typed: after a message that is being typed there now, and never into it.
    pub(super) fn his(&mut self, b: Vec<u8>) {
        if self.telling.is_some() { self.later.push(b) } else { self.input.send(b) }
    }

    /// Why bytes that he types would not go in now. Behind a message it is asked when that is through.
    pub(super) fn no_room(&self, b: &[u8]) -> Option<String> {
        self.input.full(b.len()).filter(|_| self.telling.is_none())
    }

    /// `bytes` are about to be typed here. If they are the first since a restart and Enter alone, the command that ran here before it
    /// (saved.rs) goes in front of them. With anything else it is forgotten. It is not typed before that: what comes next would be
    /// joined to it, and no key takes a line away in every shell and state. It has to stand on the screen still, since a shell can clear
    /// that as it starts and an Enter out of habit must not run what nobody sees, and the shell has to be in front. True if there was one.
    /// Only the keyboard itself (`hand`) runs it. An Enter of anybody else is one at an empty line, and the command waits on: a session
    /// cannot run it, nor take it from them, and theirs can come before macOS has said whose the window is.
    pub(super) fn runs_again(&mut self, bytes: &[u8], hand: bool) -> bool {
        if self.agent.is_none() && !bytes.is_empty() {
            self.held.clear();
        }
        if self.ran.is_empty() || bytes.is_empty() || !hand && bytes == b"\r" {
            return false;
        }
        let ran = std::mem::take(&mut self.ran);
        let bare = |s: &str| s.split_whitespace().collect::<String>(); // it can go over several rows
        let seen = || bare(&screen_text(&self.term)).contains(&bare(&format!("{}: {}", super::saved::ENTER, super::saved::short(&ran))));
        if bytes == b"\r" && super::saved::fits(&ran) && pty::foreground(self.master.as_raw_fd()) == Some(self.pid) && seen() {
            self.input.send(ran.into_bytes());
        }
        true
    }

    /// What a key of his does to his line. Only what puts text there makes one: letters, a paste, and
    /// the keys with which an agent brings text back. While all of it is known, the keys that take text
    /// out empty it again. Any other key leaves an empty line empty, but one with text may be changed by
    /// it (Tab completes, an arrow moves where Backspace takes out): then there may be a line until his next Enter.
    pub(super) fn his_key(&mut self, k: &KeyEv) {
        // It goes to the question and not into the box.
        if self.at_prompt() {
            return;
        }
        let plain = k.mods.is_empty() || k.mods == Mods::SHIFT;
        // The letter after C-x names a command of Claude Code.
        if std::mem::replace(&mut self.chord, k.is('x', Mods::CTRL)) && plain && !k.text.is_empty() {
            // Claude Code's own question after a block has its answer.
            self.unblocked |= ["o", "d", "y"].contains(&k.text.as_str());
            return;
        }
        // S-Tab changes the mode of an agent, C-o shows more of its talk.
        if (k.key == Key::Tab && k.mods == Mods::SHIFT) || k.is('o', Mods::CTRL) {
            return;
        }
        let ctrl = |keys: &str| k.mods.contains(Mods::CTRL) && keys.contains(k.cp);
        // Paste, yank, stash, search, editor and undo (C-_, which a plain terminal sends as C-/). And what
        // stops a turn, or goes up from the box, can give back a message that he sent.
        let back = ctrl("vysrg_-/") || self.state == State::Working && (matches!(k.key, Key::Escape | Key::ArrowUp) || ctrl("c"));
        self.line = match (k.key, self.line.take()) {
            // After a backslash it is a new line, and in the name of a file (@) it picks one.
            (Key::Enter, l) if k.mods.is_empty() => {
                let stays = l.is_some_and(|l| l.ends_with('\\') || l.rsplit(char::is_whitespace).next().is_some_and(|w| w.starts_with('@')));
                (!stays).then(String::new)
            }
            (Key::Backspace, Some(mut l)) if k.mods.is_empty() => {
                l.pop();
                Some(l)
            }
            (_, Some(l)) if plain && !k.text.is_empty() => Some(l + &k.text),
            _ if back => None,
            (_, Some(_)) if ctrl("uc") => Some(String::new()),
            // Agents differ in what a word is: the least that any of them takes out.
            (_, Some(mut l)) if ctrl("w") => {
                l.truncate(l.trim_end().len());
                let word = l.trim_end_matches(|c: char| c.is_ascii_alphanumeric()).len();
                l.pop(); // at least one, if it ends in a sign
                l.truncate(word.min(l.len()));
                Some(l)
            }
            (_, l) => l.filter(String::is_empty),
        };
    }
}

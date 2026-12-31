// Who asks, and what that one may. The daemon goes by the process at the other end of the connection (proc::line), never by
// what a request says. It guards against mistakes and agents that a text has misled. It is no wall:
// what it cannot tell stands in docs/security.md, under what ph does not protect against.
use super::pane::{Pane, takes_a_yes};
use super::popup::Kind;
use super::{Core, PaneId};
use crate::agents;
use crate::client::PHANTOM;
use crate::proc;
use crate::proto::Req;
use crate::told::STARTED_BY;

/// What one that only says which pane it is of may still do, beside `tell` and `wait`: it reads, and tells of its agent's turn.
const CLAIMED: [&str; 8] = ["version", "state", "panes", "read", "get-buffer", "keys", "subscribe", "hook"];

/// So many names of closed panes are kept.
const LEFT: usize = 1000;

impl Core {
    /// Fill in who asks: the pane that the process runs in, by those above it. Says whether it is a popup of ph's
    /// own, in which only the host user types.
    pub(super) fn who_asks(&self, r: &mut Req) -> bool {
        let of = |pid: &i32| {
            let page = self.pages.iter().find(|p| p.0 == *pid).map(|p| p.1);
            page.or(self.panes.values().find(|p| p.pid > 0 && p.pid == *pid).map(|p| p.id))
        };
        let id = r.line.iter().find_map(of);
        let own = self.popup.as_ref().is_some_and(|p| Some(p.id) == id && matches!(p.kind, Kind::Own(_)));
        // What started it has ended, and nothing leads to a pane any more: its own word gives it little.
        r.claims = id.is_none() && !r.says.is_empty() && (self.panes.values().any(|p| p.name == r.says) || self.left.contains(&r.says));
        r.from = if r.claims { r.says.clone() } else { self.name_of(id.filter(|_| !own)) };
        own
    }

    /// A pane is a session's also if an agent has said its state there, since its program may have ended already.
    pub(super) fn is_a_sessions(&self, p: &Pane) -> bool {
        p.name != PHANTOM && (p.spoke || !self.theirs(p.id, &[]))
    }

    /// A pane closes. If it was a session's, what still runs of it must not count as the host user once the pane is gone.
    /// A name goes by the last pane that had it.
    pub(super) fn keep_name(&mut self, id: PaneId) {
        let Some(p) = self.panes.get(&id) else { return };
        let (name, sessions) = (p.name.clone(), self.is_a_sessions(p));
        self.left.retain(|n| *n != name);
        if sessions {
            self.left.push(name);
            self.left.drain(..self.left.len().saturating_sub(LEFT));
        }
    }

    /// Whether the host user types there: no known agent is on the way up from the command, and no session opened the pane.
    fn theirs(&self, id: PaneId, line: &[i32]) -> bool {
        let p = &self.panes[&id];
        p.name != PHANTOM && p.opener == 0 && !p.env.contains_key(STARTED_BY) && self.no_agent(id, line)
    }

    fn no_agent(&self, id: PaneId, line: &[i32]) -> bool {
        self.fg_info(&self.panes[&id]).agent.is_none() && !line.iter().any(|pid| agents::kind(&proc::name(*pid)).is_some())
    }

    /// Whether the host user asks: from outside of every pane, or by hand in a shell of theirs.
    pub(super) fn they_ask(&self, r: &Req) -> bool {
        !r.claims && self.panes.values().find(|p| p.name == r.from).is_none_or(|p| self.theirs(p.id, &r.line))
    }

    /// Whether pane `id` was started by `me`, or by one that is under it.
    fn is_under(&self, id: PaneId, me: PaneId) -> bool {
        let mut at = id;
        // Two that are under each other must not hold this for ever.
        for _ in 0..64 {
            let Some(p) = self.panes.get(&at) else { return false };
            if p.by == me || p.opener == me {
                return true;
            }
            at = p.by;
        }
        false
    }

    /// Why this one may not ask for that, if so.
    pub(super) fn may(&self, r: &Req, target: Option<PaneId>) -> Result<(), String> {
        let op = r.op.as_str();
        if r.claims && op == "hook" && r.pane != r.from {
            return Err(format!("only the session in a pane says that of itself, and pane {} asks", r.from));
        }
        if r.claims {
            return if CLAIMED.contains(&op) { Ok(()) } else { Err(format!("ph cannot see that pane {} asks, since what started this command has ended: such a one may only tell, read and wait. If you are the host user, ask from a new window of your terminal", r.from)) };
        }
        let Some(me) = self.panes.values().find(|p| p.name == r.from).map(|p| p.id) else { return Ok(()) };
        let lead = self.lead() == Some(me);
        // Asked for only where it counts, since it looks at processes.
        let theirs = || self.theirs(me, &r.line);
        let under = |id: PaneId| lead || self.is_under(id, me);
        let named = || r.panes.iter().filter_map(|n| self.pane_by_name(n));
        let not = match op {
            "kill-server" | "attach" | "ui" | "input" | "press" => return if theirs() { Ok(()) } else { Err(format!("only the host user may do that, and pane {} asks", r.from)) },
            // Whoever has that name counts as the phantom from then on. The real one is started by the daemon, outside of every pane.
            "newtab" | "split" if r.name == PHANTOM => return if theirs() { Ok(()) } else { Err(format!("a session cannot open a pane called {PHANTOM}, and pane {} asks: ph phantom starts it", r.from)) },
            // Their `n` on the card before its first start (lead/first.rs): no agent runs there yet, and no session can type there.
            "set" if lead && r.argv == ["phantom=off"] && self.no_agent(me, &r.line) => return Ok(()),
            "popup" if takes_a_yes(&r.argv) => return if theirs() { Ok(()) } else { Err(format!("only the host user opens a page that takes their yes, and pane {} asks", r.from)) },
            // `ph phantom restore` asks whether it may, before it writes the notes.
            "phantom" if r.text == "restore" => return if theirs() { Ok(()) } else { Err("only the host user changes the settings of the phantom".into()) },
            "set" if self.settings().iter().any(|s| s.group == "Phantom" && !(lead && s.name == "check") && r.argv.iter().any(|w| w.split('=').next() == Some(s.name))) => return if theirs() { Ok(()) } else { Err("only the host user changes the settings of the phantom".into()) },
            "hook" | "needs" | "done" | "then" if target != Some(me) => return if theirs() { Ok(()) } else { Err(format!("only the session in a pane says that of itself, and pane {} asks", r.from)) },
            "tried" if target == Some(me) => return Err("who built it cannot say that it was tried: another session does, or the host user".into()),
            "send" | "key" => target.filter(|id| !under(*id)),
            "about" | "kill" | "keep" => target.filter(|id| *id != me && !under(*id)),
            "kill-tab" => self.tab_panes(r.tab).into_iter().find(|id| *id != me && !under(*id)),
            "hide" | "show" => named().find(|id| *id != me && !under(*id)),
            "level" => {
                let above = if r.under.is_empty() && r.level == "coordinator" { PHANTOM } else { &r.under };
                named().find(|id| !under(*id)).or(self.pane_by_name(above).filter(|id| !above.is_empty() && *id != me && !under(*id)))
            }
            _ => None,
        };
        match not {
            Some(id) if !theirs() => Err(format!("pane {} did not start {}: only what started it, the phantom and the host user may do that; ph tell reaches it", r.from, self.name_of(Some(id)))),
            _ => Ok(()),
        }
    }
}

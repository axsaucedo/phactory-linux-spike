// Hidden sessions: a tab that is out of the row and has no number, while all in it runs on at the size of the
// window. Going there is a visit: it stands at the end of the row for as long as it is in front, and nothing has to
// be put away after it, since only the tab in front is ever drawn there. Not here: where they stand in the overview (list.rs).
use super::{Core, Node, PaneId, Tab};
use crate::clock::Instant;
use crate::rows;
use std::time::Duration;

/// How long the status line says that one is hidden: it is what tells him the way back.
const SAID: Duration = Duration::from_secs(3);

impl Core {
    pub(super) fn is_hidden(&self, id: PaneId) -> bool {
        self.tab_of(id).is_some_and(|t| self.tabs[t].hidden)
    }

    /// The number of a tab as he sees it: 0 for the phantom's and for a hidden one, which come after all others.
    pub(super) fn number_of(&self, ti: usize) -> usize {
        if ti < self.numbered() { ti + 1 } else { 0 }
    }

    /// What he calls the session in a hidden tab, in the row while he visits it and on the status line: as its row in the
    /// lists has it, since workers have the folder of their session as the name of their tab.
    pub(super) fn called(&self, id: PaneId) -> String {
        let Some((p, r)) = self.panes.get(&id).map(|p| (p, self.row(p))) else { return String::new() };
        if r.agent.is_empty() && p.given().is_empty() { r.tab_name } else { r.name }
    }

    /// Where he was before the pane in front, among the tabs in the row and the phantom's, but not in one of `not`.
    pub(super) fn was_in(&self, not: &[PaneId]) -> Option<PaneId> {
        self.been(not).next()
    }

    fn been(&self, not: &[PaneId]) -> impl Iterator<Item = PaneId> {
        let there = |p: &PaneId| !not.contains(p) && self.tab_of(*p).is_some() && !self.is_hidden(*p);
        self.trail.back.iter().rev().copied().chain(self.tabs.iter().map(|t| t.active)).filter(there)
    }

    /// `C-a b`: the tab in front out of the row, and one that is hidden and that he visits into it, for good.
    pub(super) fn hide_key(&mut self) -> Result<(), String> {
        let Some(t) = self.tabs.get(self.cur) else { return Ok(()) };
        if t.hidden {
            let (id, name) = (t.active, self.called(t.active));
            self.unhide(id)?;
            self.say(&name, format!("has a tab again · {} hides it", rows::keyed("C-a b", self.leader)));
            return Ok(());
        }
        let mut ids = Vec::new();
        t.root.leaves(&mut ids);
        self.hide(&ids)
    }

    /// `ph hide`. A tab goes as it is if all its panes are named, and else a pane goes without the
    /// others, which he did not ask to lose. Nothing is done unless all of it can be.
    pub(super) fn hide(&mut self, ids: &[PaneId]) -> Result<(), String> {
        let ids: Vec<PaneId> = ids.iter().map(|id| self.under(*id)).collect();
        for id in &ids {
            match self.tab_of(*id) {
                None => return Err(format!("{} is in no tab, so there is nothing to hide", self.name_of(Some(*id)))),
                t if t == self.lead_tab() => return Err("the phantom is behind the φ and has no tab to hide".into()),
                _ => {}
            }
        }
        let rest = |t: &Tab| {
            let mut all = Vec::new();
            t.root.leaves(&mut all);
            all.retain(|p| !ids.contains(p));
            all
        };
        if self.lead().is_none() && self.tabs.iter().all(|t| t.hidden || rest(t).is_empty()) {
            return Err("it is the last tab, and something has to be in front of you".into());
        }
        let old = self.front();
        for id in &ids {
            let Some(ti) = self.tab_of(*id).filter(|t| !self.tabs[*t].hidden) else { continue };
            if rest(&self.tabs[ti]).is_empty() {
                self.tabs[ti].hidden = true;
                continue;
            }
            let (name, t) = (self.tab_name_of(*id), &mut self.tabs[ti]);
            t.active = t.root.remove(*id).filter(|_| t.active == *id).unwrap_or(t.active);
            self.tabs.push(Tab { root: Node::Leaf(*id), active: *id, name, zoom: None, full: false, arranged: None, hidden: true });
        }
        self.relayout();
        // The phantom has a key, so he is there only if no tab is left.
        let lead = self.lead_tab();
        let to = self.been(&ids).find(|p| self.tab_of(*p) != lead).or(self.lead());
        if let Some(to) = to.filter(|_| self.front().is_some_and(|f| ids.contains(&f))) {
            self.focus_pane(to);
        } else if self.front() != old {
            self.mark_seen();
            self.focus_moved(old);
        }
        Ok(())
    }

    /// `ph show`, and `C-a b` in one that he visits: a tab like any other, the last one, with what he opened beside it.
    pub(super) fn unhide(&mut self, id: PaneId) -> Result<(), String> {
        let ti = self.tab_of(id).ok_or_else(|| format!("{} is in no tab", self.name_of(Some(id))))?;
        self.tabs[ti].hidden = false;
        self.relayout();
        Ok(())
    }

    /// Whoever moved him, it is seen here, as in `note_trail`: he is no longer in a tab that is hidden.
    pub(super) fn note_visit(&mut self) {
        let front = self.front();
        let now = front.map(|f| (f, self.is_hidden(f)));
        let Some((was, again)) = std::mem::replace(&mut self.visit, now) else { return };
        self.note_page(was);
        if !self.is_hidden(was) || self.tab_of(was) == Some(self.cur) {
            return;
        }
        let (name, back) = (self.called(was), if self.trail.ahead.last() == Some(&was) { "C-a O" } else { "C-a o" });
        let text = format!("is hidden{} · {} goes back to it", if again { " again" } else { "" }, rows::keyed(back, self.leader));
        self.notice = Some((name, text, Instant::now() + SAID));
    }
}

// Two lists. The overview, in a popup (C-a w): every pane under its project or its tab, as he
// likes (`Group`), who waits for him first in each, with the end of the selected pane's screen
// beside it. And the sidebar (C-a m), which is there all the time: what waits for him (inbox.rs), or
// with Tab every tab in its place, between a few fixed entries that open something else. Lines, scrolling and
// the mouse are the same code for both. Not here: where the two are in the window (core.rs)
// and in the frame (render.rs), and what the other lists in the same popup have in them
// (views.rs).
use super::pane::Pane;
use super::keys::tab_key;
use super::popup::LIST;
use super::children::{self, NEEDS};
use super::render::folder_name;
use super::views::{What, id_of, rule, rule_ink};
use super::{Core, Dir};
use crate::state::State;
use crate::clock;
use crate::draw::{self, Brush, Grid};
use crate::fx;
use crate::index;
use crate::input::{self, Ev, KeyEv, MouseEv};
use crate::layout::{self, PaneId, Rect};
use crate::look::{self, mix};
use crate::proc;
use crate::rows::{self, Filter, Hit, Row};
use crate::temp;
use crate::waiting::Item;
use crate::vt::{Key, Mods, Style, clusters, columns};
use std::path::Path;
use crate::clock::Instant;
use std::time::Duration;

/// How often the times in the list are made anew while nothing else happens.
const AGES: Duration = Duration::from_secs(20);
/// The popup shows the selected pane beside the list from this width on.
const BOTH: i32 = 70;

/// The entries that are always in the sidebar, over the list and under it: a sign,
/// the name, and the row of `rows::KEYS` that does the same. The shader can draw an icon
/// over the sign (`ICONS`), and these are for everybody else.
/// That of the sessions says how many there are, and has no sign (`Core::side_zones`).
const ENTRIES: [(&str, &str, &str); 6] = [("+", "New", "C-a Space"), ("@", "Automations", "C-a a"), ("#", "Projects", "C-a p"), ("~", "Sessions", "C-a w"), ("=", "Settings", "C-a S"), ("?", "Keys", "C-a ?")];
/// The numbers of their icons in the shader; that of the sessions has none.
const ICONS: [u32; 6] = [10, 11, 12, 0, 15, 16];
/// The row at the top to search in, which is that of the overview: from the sidebar it opens that. Selected, all that he types goes in it.
const SEARCH: PaneId = fx::SIDE - 1 - ENTRIES.len() as PaneId;
/// The first and the last row of a list that goes on there. A click turns the page.
const ABOVE: PaneId = SEARCH - 1;
const BELOW: PaneId = SEARCH - 2;
const SEARCH_ICON: u32 = 17;
const SEARCH_WORD: &str = "search";
/// The letter in the cell in place of a sign: a small one, and after it a tall one. The
/// space bar the shader draws, since no font has it in the middle.
const LETTER_ICON: u32 = 18;
const SPACE_ICON: u32 = 20;
/// The last line while a pane is being moved: a tab of its own.
const NEW_TAB: PaneId = SEARCH - 3;
/// So many of them are at the top.
const TOP: usize = 3;
const AUTOMATIONS: usize = 1;
const SESSIONS: usize = 3;
/// With fewer columns there is one number for the counts of the automations.
pub(super) const NARROW: i32 = 28;
/// In a sidebar of fewer rows they scroll with the list, or it would have none.
const SHORT: i32 = 15;
/// The one heading, the last, for all that was started in no project: temporary work, an
/// agent in the home folder, a stray shell. And what it says of itself where there is room.
const MISC: &str = "misc";
/// So many subagents an open row names, so that one agent does not fill the list.
const WORKERS: usize = 8;
const MISC_NOTE: &str = "temporary, loose";
/// The panes in the lead's tab. They have no heading, since the row says it, and stand over all others.
const LEAD: &str = crate::client::PHANTOM;
/// The heading of the hidden sessions, over all others while one of them waits, and else the last.
const HIDDEN: &str = "hidden";

/// An entry has a number like a pane's, from the end: no pane gets that far.
fn entry_id(i: usize) -> PaneId {
    fx::SIDE - 1 - i as PaneId
}

fn entry(id: PaneId) -> Option<usize> {
    (0..ENTRIES.len()).find(|i| entry_id(*i) == id)
}

/// An entry by its name, for the snapshot.
pub(super) fn entry_name(id: PaneId) -> Option<String> {
    if id == NEW_TAB { Some("new tab".into()) } else if id == SEARCH { Some(SEARCH_WORD.into()) } else { entry(id).map(|i| ENTRIES[i].1.to_lowercase()) }
}

/// What the sidebar shows under the line to type in: what stays at the top, what
/// scrolls, what stays at the bottom. Between them is a line.
struct Zones {
    head: Vec<Line>,
    body: Vec<Line>,
    foot: Vec<Line>,
}

impl Zones {
    /// The row where the body begins, and how many it has of `h`.
    fn body(&self, h: i32) -> (i32, usize) {
        let with_rule = |l: &[Line]| if l.is_empty() { 0 } else { l.len() as i32 + 1 };
        let from = 1 + with_rule(&self.head);
        (from, (h - from - with_rule(&self.foot)).max(0) as usize)
    }

    /// The body begins with its line `top`, and says at its edges what is out of view.
    fn turn_to(&mut self, h: i32, top: usize, b: &Brush) {
        let (_, room) = self.body(h);
        mark_more(&mut self.body, room, top, false, b);
    }

    /// Each line in view with its row; `top` is the first of the body.
    fn placed(&self, h: i32, top: usize) -> Vec<(i32, &Line)> {
        let (from, room) = self.body(h);
        let at = |from: i32| move |(i, l)| (from + i as i32, l);
        let body = self.body.iter().skip(top).take(room).enumerate().map(at(from));
        self.head.iter().enumerate().map(at(1)).chain(body).chain(self.foot.iter().enumerate().map(at(h - self.foot.len() as i32))).collect()
    }
}

/// The list that has the keys, in the popup or in the sidebar.
#[derive(Default)]
pub(super) struct List {
    /// The pane selected, or in a view the number of its line (`views::id_of`).
    pub(super) at: PaneId,
    pub(super) filter: String,
    /// What it lists: panes, or one of the views.
    pub(super) what: What,
    /// He types in its filter, and a question that waits for a yes.
    pub(super) typing: bool,
    pub(super) ask: Option<String>,
    /// What he has typed for the setting that `ask` names.
    pub(super) value: String,
    /// The plugin that he is asked about, whether to remove it.
    pub(super) remove: String,
    /// The setting that he was on when he went to the plugins.
    pub(super) back: PaneId,
    /// Where he was when he began to search.
    pub(super) from: PaneId,
    /// The pane that he moves to another tab, which he picks here.
    pub(super) held: Option<Held>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Held {
    pub(super) pane: PaneId,
    /// The number of a tab as far as he has typed it.
    typed: usize,
}

/// A line of the list as drawn: whose it is, and what a click on it means.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Line {
    pub(super) pane: Option<PaneId>,
    pub(super) text: Vec<(String, Style)>,
    pub(super) right: Vec<(String, Style)>,
    /// A heading, which `pane` is the number of, if it can be selected.
    pub(super) head: bool,
    /// How strongly it stands on the theme's colour: selected, in front, or not.
    pub(super) wash: u8,
    pub(super) icon: fx::Icon,
}

/// A pane in the overview: its row, the project it is in, and what the pane is
/// called whose command opened it, while that is open.
#[derive(Clone, PartialEq)]
pub(super) struct Open {
    row: Row,
    project: String,
    by: String,
    /// Under `hidden`: how many hidden sessions there are over it, each opened by the one before.
    depth: usize,
    /// How each word that he typed hits it.
    hits: Vec<Hit>,
}

/// A heading of the overview and the panes under it: a project, or a tab.
struct Group {
    /// The project's folder, or what stands for a tab (`Core::group_of`).
    key: String,
    name: String,
    /// The folder a project is in, if another one that is listed has its name.
    of: String,
    pinned: bool,
    /// Only the heading shows.
    closed: bool,
    panes: Vec<Open>,
}

/// The sidebar as last drawn, and what from. `top`: the first line in view.
#[derive(Default)]
pub(super) struct Side {
    from: Option<(Vec<Item>, Rect, Brush, usize)>,
    /// The selected row: none while the keys are elsewhere, and 0 with nothing to stand on. Two pictures, since then the search is marked.
    sel: Option<PaneId>,
    /// The tabs, if it lists those.
    tabs: Option<Vec<Open>>,
    /// The sessions, and the row of the pane in front. When the ages were made.
    tally: Tally,
    front: PaneId,
    aged: i64,
    /// How many automations are late and run now.
    late: (usize, usize),
    feeds: Vec<(PaneId, String, String)>,
    /// How often the rows had changed, the read ones too: they are up to 500, and are not compared in each frame.
    rows: u64,
    /// Drawn while ph waited for the key after C-a.
    prefix: bool,
    cells: Grid,
    top: usize,
    shown: PaneId,
    row: Option<fx::RowAt>,
    icons: Vec<u32>,
    /// Whose the icon of each row is.
    at_row: Vec<PaneId>,
}

/// How many agents there are, how many of them work, and how many are idle; and the panes that are hidden.
type Tally = (usize, usize, usize, usize);

pub(super) fn age(since: Instant) -> String {
    span(since.elapsed().as_secs())
}

pub(super) fn span(secs: u64) -> String {
    match secs {
        0..60 => "now".into(),
        s @ 60..3600 => format!("{}m", s / 60),
        s @ 3600..86400 => format!("{}h", s / 3600),
        s => format!("{}d", s / 86400),
    }
}

/// What a pane asks or is doing: its kind of question, and its own words.
pub(super) fn says(p: &Pane, state: State) -> String {
    let words = [if state == State::Blocked && p.kind != NEEDS { p.kind.as_str() } else { "" }, p.msg.as_str()];
    words.into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(": ")
}

impl Core {
    // ---- the groups ----

    /// Every pane of a tab, in the order of the layout.
    fn side_panes(&self) -> Vec<Open> {
        let mut ids = Vec::new();
        self.tabs.iter().for_each(|t| t.root.leaves(&mut ids));
        ids.extend(self.panes.values().filter(|p| p.unopened).map(|p| p.id));
        let panes: Vec<&Pane> = ids.iter().filter_map(|id| self.panes.get(id)).collect();
        let mut all: Vec<Open> = panes.iter().map(|p| self.row(p)).map(|row| Open { project: self.project_of(&self.panes[&row.id]).into(), row, by: String::new(), depth: 0, hits: Vec::new() }).collect();
        for (i, p) in panes.iter().enumerate().filter(|(_, p)| p.by > 0) {
            // An agent by its name, a shell by its tab's.
            let called = |r: &Row| if r.agent.is_empty() && !r.tab_name.is_empty() { r.tab_name.clone() } else { r.name.clone() };
            let by = all.iter().find(|o| o.row.id == p.by).map(|o| called(&o.row));
            all[i].by = by.or_else(|| self.panes.get(&p.by).map(|p| called(&self.row(p)))).unwrap_or_default();
        }
        all
    }

    /// The project of a pane that starts in this folder: the repository it is in, else a
    /// folder he has pinned as one, else none. The files are asked once, here.
    pub(super) fn project_at(&self, folder: &str) -> String {
        let folder = std::fs::canonicalize(folder).map_or(folder.to_string(), |f| f.to_string_lossy().into_owned());
        if self.dir().is_some_and(|d| Path::new(&folder).starts_with(temp::root(&d))) {
            return String::new();
        }
        index::repository(&folder).or_else(|| self.pins.iter().filter(|p| Path::new(&folder).starts_with(p)).max_by_key(|p| p.len()).cloned()).unwrap_or_default()
    }

    /// The project a pane is in now: of a shell the one it was opened in, and while an agent
    /// runs in it, the one that agent was started in.
    pub(super) fn project_of<'a>(&self, p: &'a Pane) -> &'a str {
        if self.agent_here(p) { &p.agent_project.1 } else { &p.project }
    }

    /// The agent it was last seen with runs, or is on its way back after a restart.
    pub(super) fn agent_here(&self, p: &Pane) -> bool {
        let pid = p.fg.as_ref().and_then(|f| f.agent).map(|a| a.0);
        p.resuming || pid.is_some_and(|pid| pid == p.agent_project.0)
    }

    /// An agent was just seen in this pane. If it is another one than before, look where it
    /// was started, once: what it does after that moves nothing, as `cd` does not.
    pub(super) fn place_agent(&mut self, id: PaneId) {
        let Some(p) = self.panes.get(&id) else { return };
        let Some((pid, _)) = p.fg.as_ref().and_then(|f| f.agent).filter(|a| a.0 != p.agent_project.0) else { return };
        // One that ph resumes comes back where it was.
        let project = if p.resuming { p.agent_project.1.clone() } else { proc::cwd(pid).map_or(p.project.clone(), |d| self.project_at(&d)) };
        if let Some(p) = self.panes.get_mut(&id) {
            p.agent_project = (pid, project);
        }
    }

    /// Which heading a pane is under. A tab is known by its first pane, since its
    /// number changes when another one goes.
    fn group_of(&self, id: PaneId, project: &str) -> String {
        match self.tab_of(id) {
            t @ Some(_) if t == self.lead_tab() => LEAD.into(),
            Some(t) if self.tabs[t].hidden => HIDDEN.into(),
            Some(t) if self.by_tab() => format!("tab {}", self.tabs[t].root.first()),
            _ if project.is_empty() => MISC.into(),
            _ => project.into(),
        }
    }

    fn by_tab(&self) -> bool {
        // Where a pane can go is a tab, whatever he has the list by.
        self.held().is_some() || self.fx.look.choice(look::GROUP) == "tabs"
    }

    /// The panes by project or by tab, those that wait first in each, the longest
    /// first. The lead is over all, then pinned projects, with or without a pane, and then the
    /// groups in which one waits: so they move only when a wait begins or ends. What is typed
    /// picks, also in a group that is closed.
    fn groups(&self, all: &[Open], typed: &str) -> Vec<Group> {
        let (by_tab, filter) = (self.by_tab(), Filter::new(typed));
        let new = |key: &str, tab: Option<&Row>| Group {
            key: key.into(),
            name: tab.map_or_else(|| folder_name(key), |r| format!("{} {}", r.number(), r.tab_name)),
            of: String::new(),
            pinned: !by_tab && self.pins.iter().any(|p| p == key),
            closed: typed.is_empty() && self.closed.contains(key),
            panes: Vec::new(),
        };
        let mut out: Vec<Group> = self.pins.iter().filter(|_| !by_tab).map(|p| new(p, None)).collect();
        // The number of its tab is among what a pane is found by, and the name of its project,
        // whose path would have every word in it that his folders do.
        let found = |o: &Open| {
            let hits = o.row.hits(&if by_tab { String::new() } else { folder_name(&o.project) }, &filter)?;
            Some(Open { hits, ..o.clone() })
        };
        for o in all.iter().filter_map(found) {
            let key = self.group_of(o.row.id, &o.project);
            let i = out.iter().position(|g| g.key == key).unwrap_or_else(|| {
                out.push(new(&key, Some(&o.row).filter(|r| by_tab && r.tab != usize::MAX && !r.hidden && key != LEAD)));
                out.len() - 1
            });
            out[i].panes.push(o);
        }
        out.sort_by_key(|g| [MISC, HIDDEN].iter().position(|k| g.key == *k).map_or(0, |i| i + 1));
        let named = |g: &Group| !filter.agents && filter.words.iter().all(|w| g.key.to_lowercase().contains(w.as_str()) || rows::hit(&g.name, w, true).is_some());
        out.retain(|g| !g.panes.is_empty() || named(g));
        for g in &mut out {
            g.panes.sort_by_key(|o| (!o.row.waits, self.urgency(&self.panes[&o.row.id])));
            if g.key == HIDDEN {
                self.as_tree(&mut g.panes);
            }
        }
        // While he moves a pane the tabs stand by number, which is how he picks one.
        let first = |g: &Group| g.panes.iter().filter(|_| !g.pinned && self.held().is_none()).filter_map(|o| self.urgency(&self.panes[&o.row.id])).min();
        out.sort_by_key(|g| (g.key != LEAD, !g.pinned, first(g).is_none(), first(g)));
        // The best hit is first, and of equals the one that would be without a search.
        if !filter.words.is_empty() {
            let far = |o: &Open| o.hits.iter().map(rows::far).sum::<usize>();
            for g in &mut out {
                // The hidden ones are a tree by project, which holds as long as all are hit alike.
                if g.key == HIDDEN && g.panes.iter().any(|o| far(o) != far(&g.panes[0])) {
                    g.panes.iter_mut().for_each(|o| o.depth = 0);
                    let of: Vec<_> = g.panes.iter().map(|o| (o.project.clone(), far(o))).collect();
                    g.panes.sort_by_cached_key(|o| (of.iter().filter(|p| p.0 == o.project).map(|p| p.1).min(), o.project.clone()));
                    g.panes.chunk_by_mut(|a, b| a.project == b.project).for_each(|p| p.sort_by_key(far));
                } else if g.key != HIDDEN {
                    g.panes.sort_by_key(far);
                }
            }
            // A project without a pane is hit by its own name, or by its path.
            let own = |g: &Group| filter.words.iter().map(|w| rows::far(&rows::hit(&g.name, w, true).map_or((rows::How::Part, true), |h| (h.0, false)))).sum();
            out.sort_by_key(|g| (g.panes.iter().map(far).min().unwrap_or_else(|| own(g)), g.panes.is_empty()));
        }
        // A number is first of all the tab that has it, and there the pane in front, before
        // others with it somewhere.
        if let Ok(n) = typed.trim().parse::<usize>() {
            let far = |o: &Open| (o.row.number() != n) as u8 * 2 + self.tabs.get(o.row.tab).is_none_or(|t| t.active != o.row.id) as u8;
            out.iter_mut().for_each(|g| g.panes.sort_by_key(far));
            out.sort_by_key(|g| g.panes.iter().map(far).min().unwrap_or(3));
        }
        let names: Vec<String> = out.iter().map(|g| g.name.clone()).collect();
        for g in out.iter_mut().filter(|g| !by_tab && names.iter().filter(|n| **n == g.name).count() > 1) {
            g.of = g.key.rsplit_once('/').map(|d| folder_name(d.0)).unwrap_or_default();
        }
        out
    }

    /// The hidden ones by project, and in it each session before those that it opened. They keep these places when one
    /// waits: he looks for one of many where it stood before.
    fn as_tree(&self, panes: &mut Vec<Open>) {
        let of: Vec<(PaneId, String)> = panes.iter().map(|o| (o.row.id, o.project.clone())).collect();
        let mut all: Vec<_> = std::mem::take(panes).into_iter().map(|mut o| {
            let mut path = vec![o.row.id];
            while let Some(up) = self.panes.get(&path[0]).map(|p| p.by).filter(|by| !path.contains(by) && of.iter().any(|p| p.0 == *by)) {
                path.insert(0, up);
            }
            // Workers in another repository stay with their session.
            o.project = of.iter().find(|p| p.0 == path[0]).map(|p| p.1.clone()).unwrap_or_default();
            o.depth = path.len() - 1;
            if o.depth > 0 {
                o.by.clear(); // it stands under that one
            }
            ((o.project.is_empty(), folder_name(&o.project), o.project.clone(), path), o)
        }).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        panes.extend(all.into_iter().map(|o| o.1));
    }

    /// The groups as the list shows them that has the keys.
    fn keyed_groups(&self) -> Vec<Group> {
        self.groups(&self.side_panes(), self.keyed_ref().map_or("", |l| &l.filter))
    }

    /// The heading over a pane. It stands for it while it is closed.
    fn heading_of(&self, id: PaneId) -> Option<PaneId> {
        Some(id_of(&self.group_of(id, self.project_of(self.panes.get(&id)?))))
    }

    /// What is selected, for the snapshot, if it is a heading.
    pub(super) fn heading_name(&self, id: PaneId) -> Option<String> {
        self.feed_of(id).map(|f| format!("entry {f}")).or_else(|| self.keyed_groups().into_iter().find(|g| g.id() == id).map(|g| format!("heading {}", g.name)))
    }

    /// Enter or a click on a heading: only that, or its panes too. A pinned project
    /// without a pane gets one, as from the Projects entry: a shell in a new tab.
    fn press_heading(&mut self, id: PaneId) {
        let Some(g) = self.keyed_groups().into_iter().find(|g| g.id() == id) else { return };
        if g.panes.is_empty() {
            (self.list, self.side_keys) = (None, None);
            // Without this it would open in the home folder.
            let there = if Path::new(&g.key).is_dir() { Ok(()) } else { Err("its folder is gone".into()) };
            if let Err(e) = there.and_then(|_| self.open(None, Dir::H, "", Vec::new(), &g.key, &[])) {
                self.say(&g.name, e);
            }
            return;
        }
        // It may have been selected only as what stands for a pane under it.
        if self.list_at() == Some(id) {
            self.keyed().into_iter().for_each(|l| l.at = id);
        }
        if !self.closed.remove(&g.key) {
            self.closed.insert(g.key);
        }
    }

    /// What a key does to the row that is selected in the sidebar: `x` (also Backspace, and `C-a x`, which closes no
    /// pane there) marks it read, `s` snoozes it, and the next unread one is selected. `D` makes it unread, and on one that
    /// is unread the one before it that he had marked: it takes back what he did last, since the selection has gone on.
    pub(super) fn row_key(&mut self, key: char) -> bool {
        if self.list.is_some() || self.side_keys.is_none() {
            return false;
        }
        let i = self.list_at().and_then(|at| self.item_at(at));
        if key == 'D' {
            let back = i.filter(|i| !i.unread()).or_else(|| self.last_marked()).filter(|_| !self.side_tabs());
            if let Some(i) = back {
                self.undo_read(&i);
                self.side_keys.iter_mut().for_each(|l| l.at = super::inbox::line_id(&i));
            }
            return true;
        }
        let Some(i) = i else { return true };
        let all = self.side_items();
        let n = all.iter().position(|o| o.n == i.n).unwrap_or(0);
        let next = all[n + 1..].iter().find(|o| o.unread()).or(all[..n].iter().rfind(|o| o.unread())).unwrap_or(&i);
        let at = super::inbox::line_id(next);
        if key == 's' { self.snooze(&i) } else { self.dismiss(&i) }
        self.side_keys.iter_mut().for_each(|l| l.at = at);
        true
    }

    /// `C-d` and `C-u` in the sidebar: half of what is in view further down or up, and what is there is selected.
    fn half_page(&mut self, down: bool) {
        let Some(r) = self.side_box().map(|b| layout::inner(b, self.pad())) else { return };
        let zones = self.side_zones(&self.side_items(), self.tally(), 0, r, &self.brush());
        let (half, lines, at) = ((zones.body(r.h).1 / 2).max(1), zones.body, self.list_at());
        // From an entry over the list, or under it.
        let from = lines.iter().position(|l| l.pane.is_some() && l.pane == at).unwrap_or(if at.and_then(entry).is_some_and(|i| i >= TOP) { lines.len() } else { 0 });
        let to = if down { (from + half).min(lines.len().saturating_sub(1)) } else { from.saturating_sub(half) };
        let (before, after) = lines.split_at(to.min(lines.len()));
        let (before, after) = (before.iter().rev().find_map(|l| l.pane), after.iter().find_map(|l| l.pane));
        if let (Some(to), Some(l)) = (if down { after.or(before) } else { after.filter(|a| Some(*a) != at).or(before).or(after) }, &mut self.side_keys) {
            l.at = to;
            self.side.top = if down { self.side.top + half } else { self.side.top.saturating_sub(half) };
        }
    }

    /// `e` in the overview, and `C-a e`, which opens that: every heading closes but that of what is
    /// selected, or of the pane in front, and when they are closed all open.
    pub(super) fn fold_all(&mut self) {
        if self.list.as_ref().is_none_or(|l| l.what != What::Panes) {
            self.toggle_list();
        }
        self.list.iter_mut().for_each(|l| (l.typing, l.filter) = (false, String::new()));
        let groups = self.groups(&self.side_panes(), "");
        let has = |g: &&Group, id| g.id() == id || g.panes.iter().any(|o| o.row.id == id);
        let at = self.list_at().filter(|at| groups.iter().any(|g| has(&g, *at))).or(self.front()).unwrap_or(0);
        let (own, others): (Vec<&Group>, Vec<&Group>) = groups.iter().filter(|g| !g.panes.is_empty() && g.key != LEAD).partition(|g| has(g, at));
        let shut = others.iter().any(|g| !g.closed);
        for g in others.iter().filter(|_| shut) {
            self.closed.insert(g.key.clone());
        }
        for g in own.iter().chain(others.iter().filter(|_| !shut)) {
            self.closed.remove(&g.key);
        }
    }

    /// `*` or `p`: pin the project of what is selected, or no more.
    fn pin_key(&mut self) {
        let Some(at) = self.list_at().filter(|_| !self.by_tab()) else { return };
        let Some(g) = self.keyed_groups().into_iter().find(|g| g.id() == at || g.panes.iter().any(|o| o.row.id == at)) else { return };
        if let Some(why) = [(MISC, "it was started in no project"), (LEAD, "the phantom is at the top"), (HIDDEN, "it is hidden")].iter().find(|k| k.0 == g.key) {
            self.say("cannot pin it", why.1.into());
        } else {
            self.pin(&g.key, !g.pinned);
        }
    }

    /// The last one pinned comes under the others.
    pub(super) fn pin(&mut self, project: &str, on: bool) {
        self.pins.retain(|p| p != project);
        if on {
            self.pins.push(project.into());
        }
    }

    /// Tab in the overview: by project or by tab.
    fn flip(&mut self) {
        let to = if self.by_tab() { "group=projects" } else { "group=tabs" };
        self.set_here(to);
    }

    /// What a list shows of a pane.
    pub(super) fn row(&self, p: &Pane) -> Row {
        let fg = p.fg.clone().unwrap_or_else(|| self.fg_info(p));
        let state = Self::shown(p, &fg);
        let (tab, waits) = (self.tab_of(p.id), self.urgency(p).is_some());
        let tab_name = tab.map_or(if p.unopened { p.called.clone() } else { String::new() }, |t| self.tabs[t].name.clone());
        let folder = folder_name(&fg.cwd);
        let agent = fg.agent.map_or("", |a| a.1).to_string();
        let named = p.agent.as_ref().map(|a| a.name.clone()).unwrap_or_default();
        // As he knows it, whatever program it is: a session is never called `claude`, and a shell only if nobody named it.
        // The name of a tab is that of the one session in it, if somebody gave it, and else a folder's.
        let alone = tab.is_some_and(|t| matches!(self.tabs[t].root, layout::Node::Leaf(_)) && ![&folder, &folder_name(&p.cwd), &folder_name(&p.project)].contains(&&tab_name));
        let session = !agent.is_empty() || state != State::None;
        let of = |it: bool| if it && session { tab_name.clone() } else { String::new() };
        let name = if self.lead() == Some(p.id) { LEAD.into() } else { [named, p.auto.clone(), if p.feed.is_empty() { String::new() } else { p.called.clone() }, of(alone), p.given().into(), of(true), if session { folder.clone() } else { fg.prog.clone() }].into_iter().find(|n| !n.is_empty()).unwrap_or_default() };
        Row {
            tab: tab.unwrap_or(usize::MAX),
            lead: tab.is_some() && tab == self.lead_tab(),
            hidden: self.is_hidden(p.id),
            tab_name,
            id: p.id,
            pane: p.name.clone(),
            front: tab == Some(self.cur) && self.front() == Some(p.id),
            agent,
            name,
            folder,
            path: fg.cwd,
            temporary: p.temp.is_some(),
            state,
            waits,
            about: p.about.clone(),
            says: says(p, state),
            age: Some(age(p.since)).filter(|a| !matches!(state, State::None | State::Unknown) && (waits || a != "now")).unwrap_or_default(),
            program: fg.prog,
            children: p.count,
            workers: children::named(p),
        }
    }

    // ---- opening and closing ----

    /// The columns the sidebar takes from the panes, which keep half of any window.
    pub(super) fn side_width(&self) -> i32 {
        if self.fx.look.on(look::SIDEBAR) { self.fx.look.get(look::WIDTH).min(self.ui_cols as usize / 2) as i32 } else { 0 }
    }

    /// The sidebar's edge goes to this column, by the mouse or a key.
    pub(super) fn set_side_width(&mut self, to: i32) {
        let mut look = self.fx.look;
        look.set_width(to.clamp(0, self.ui_cols as i32 / 2) as usize);
        self.set_look(look);
    }

    fn side_box(&self) -> Option<Rect> {
        let a = self.area();
        (a.x > 0).then_some(Rect { x: 0, w: a.x, ..a })
    }

    /// The box of the list in a popup, while that is open.
    pub(super) fn list_box(&self) -> Option<Rect> {
        self.list.as_ref().map(|_| LIST.rect(self.area_all()))
    }

    /// C-a w: the list in a popup, or away with it. He is in the search at once. Who is first in the
    /// sidebar is selected, so Enter alone goes there.
    pub(super) fn toggle_list(&mut self) {
        let open = self.list.as_ref().is_some_and(|l| l.what == What::Panes);
        self.close_popup();
        if !open && self.front().is_some() {
            let oldest = self.panes.values().filter(|p| Some(p.id) != self.front()).filter_map(|p| Some((self.urgency(p)?, p.id))).min().map(|w| w.1);
            self.list = oldest.or(self.front()).map(|at| List { at, from: at, typing: true, ..Default::default() });
        }
    }

    fn set_side(&mut self, on: bool) {
        let mut look = self.fx.look;
        let _ = look.change(if on { "sidebar=on" } else { "sidebar=off" });
        self.set_look(look);
    }

    /// C-a m: to the sidebar, which comes if it is not there, and from inside it
    /// away with it.
    pub(super) fn toggle_side(&mut self) {
        let inside = self.side_keys.is_some() && self.list.is_none();
        self.close_popup();
        self.set_side(!inside);
        if !inside {
            self.enter_side();
        }
    }

    fn enter_side(&mut self) {
        // A page that has the whole window lies over it.
        if self.covers().is_some() {
            (self.tabs[self.cur].zoom, self.came_to) = (None, None);
            self.relayout();
        }
        // On the row of the pane in front, else the first that is unread, else in the search.
        let at = Some(self.side_front()).filter(|at| *at != 0).or_else(|| self.waiting().first().map(super::inbox::line_id)).unwrap_or(SEARCH);
        self.side_keys = self.front().map(|_| List { at, ..Default::default() });
    }

    /// Whether the sidebar lists the tabs, and not what waits.
    fn side_tabs(&self) -> bool {
        self.fx.look.choice(look::SIDE) == "tabs"
    }

    /// The row in the sidebar of the pane he is in, or 0.
    fn side_front(&self) -> PaneId {
        if self.side_tabs() { self.front().unwrap_or(0) } else { self.item_line(self.front()) }
    }

    /// Tab in the sidebar, or a click on its title: what waits, or the tabs. The session that was selected stays so.
    fn flip_side(&mut self) {
        let was = self.list_at().filter(|_| self.list.is_none());
        let pane = was.and_then(|at| self.item_at(at).map_or(Some(at), |i| self.panes.values().find(|p| p.name == i.pane).map(|p| p.id)));
        let to = if self.side_tabs() { "side=waiting" } else { "side=tabs" };
        self.set_here(to);
        let at = pane.filter(|id| self.panes.contains_key(id)).map(|id| if self.side_tabs() { id } else { self.item_line(Some(id)) });
        let at = [at.unwrap_or(0), self.side_front(), was.unwrap_or(0)].into_iter().find(|at| *at != 0).unwrap_or(0);
        self.side_keys.iter_mut().for_each(|l| l.at = at);
    }

    /// The sidebar is in the round of C-h and C-l like one more pane at the
    /// left: C-h from the leftmost pane and C-l from the rightmost go into it.
    pub(super) fn move_to_side(&mut self, from: PaneId, dir: u8) -> bool {
        let goes = matches!(dir, b'L' | b'R') && self.side_width() > 0 && self.next_to(from, dir, false).is_none();
        if goes {
            self.enter_side();
        }
        goes
    }

    /// And out of it: C-l to the leftmost pane, C-h round to the rightmost. If
    /// there are some above each other, to the one level with the pane in front.
    fn leave_side(&mut self, dir: u8) {
        let Some(front) = self.front() else { return };
        let back = if dir == b'L' { b'R' } else { b'L' };
        let there = self.next_to(front, back, false).is_none(); // in front is the one at that edge
        let to = if there { None } else { self.next_to(front, dir, true) };
        self.jump(to.or(Some(front)));
    }

    fn keyed_ref(&self) -> Option<&List> {
        self.list.as_ref().or(self.side_keys.as_ref())
    }

    /// The list that takes the keys now.
    pub(super) fn keyed(&mut self) -> Option<&mut List> {
        self.list.as_mut().or(self.side_keys.as_mut())
    }

    /// When the times in a list that shows are due.
    pub(super) fn ages_due(&self) -> Option<Instant> {
        (self.ui.iter().any(|c| c.pane.is_none()) && (self.list.is_some() || self.side_width() > 0)).then(|| self.aged + AGES)
    }

    // ---- keys and the mouse ----

    /// A key while a list has them. False if it is none of the list's and goes
    /// on to ph's keys without a prefix. The overview and the sidebar have the same.
    pub(super) fn list_key(&mut self, e: &Ev) -> bool {
        if self.list.as_ref().is_some_and(|l| l.what != What::Panes) {
            return self.view_key(e);
        }
        if let (Some(held), Ev::Key(k)) = (self.held(), e) {
            return self.held_key(held, k);
        }
        let popup = self.list.is_some();
        let searching = self.keyed_ref().is_some_and(|l| l.typing);
        // Nothing is typed yet: the arrows go from the search into the list, where letters are keys again.
        let empty = searching && self.keyed_ref().is_some_and(|l| l.filter.is_empty());
        let k = match e {
            Ev::Paste(b) if searching => {
                let text = String::from_utf8_lossy(b);
                self.keyed().into_iter().for_each(|l| l.filter.extend(text.chars().filter(|c| !c.is_control())));
                self.first_found();
                return true;
            }
            Ev::Key(k) => k,
            _ => return true,
        };
        // To another tab, which closes it.
        if tab_key(k).is_some() {
            return false;
        }
        let steps = matches!((k.key, k.cp), (Key::ArrowDown | Key::ArrowUp, _)) || k.mods == Mods::CTRL && matches!(k.cp, 'j' | 'k');
        if empty && steps {
            self.keyed().into_iter().for_each(|l| l.typing = false);
        }
        match (k.key, k.cp) {
            (Key::ArrowDown, _) => self.list_step(1),
            (Key::ArrowUp, _) => self.list_step(-1),
            (Key::Tab, _) if popup && k.mods.is_empty() => self.flip(),
            (Key::Escape, _) if empty => self.close_popup(),
            _ if empty && k.text == "/" => {} // he is in the search already, where C-a w has put him
            _ if empty && k.text == " " => self.open_workers(self.list_at()), // no search begins with a blank
            (Key::Enter, _) => {
                let at = self.list_at();
                self.jump(at);
            }
            (_, 'h' | 'l') if !popup && k.mods == Mods::CTRL => self.leave_side(if k.cp == 'h' { b'L' } else { b'R' }),
            (_, 'j' | 'k') if !popup && k.mods == Mods::CTRL => self.zone_step(k.cp == 'j'),
            (_, 'd' | 'u') if !popup && k.mods == Mods::CTRL => self.half_page(k.cp == 'd'),
            (_, 'j') if k.mods == Mods::CTRL => self.list_step(1),
            (_, 'k') if k.mods == Mods::CTRL => self.list_step(-1),
            _ if !popup => self.side_key(k),
            _ if !searching => self.move_key(k),
            (Key::Escape, _) => self.keyed().into_iter().for_each(|l| (l.typing, l.filter, l.at) = (false, String::new(), l.from)),
            _ => {
                self.keyed().into_iter().for_each(|l| input::edit_line(&mut l.filter, k));
                self.first_found();
            }
        }
        true
    }

    /// What he typed has changed: the first that fits is selected, or with
    /// nothing typed where he was.
    pub(super) fn first_found(&mut self) {
        if let Some(l) = self.keyed() {
            l.at = if l.filter.is_empty() { l.from } else { 0 };
        }
    }

    /// A key in the sidebar. What is about panes and not about what waits is in the overview, which
    /// opens for it: a search, and moving a pane.
    fn side_key(&mut self, k: &KeyEv) {
        // A terminal may send a capital as the small letter with Shift.
        let text = if k.mods == Mods::SHIFT { k.text.to_uppercase() } else { k.text.clone() };
        match (k.key, text.as_str()) {
            _ if !(k.mods.is_empty() || k.mods == Mods::SHIFT) => {}
            (Key::Escape, _) => self.close_popup(),
            (Key::Tab, _) if k.mods.is_empty() => self.flip_side(),
            (_, "j") => self.list_step(1),
            (_, "k") => self.list_step(-1),
            (Key::ArrowRight, _) | (_, "l") => self.jump(self.list_at()),
            (Key::Backspace, _) | (_, "x") => _ = self.row_key('x'),
            (_, "s") => _ = self.row_key('s'),
            (_, "D") => _ = self.row_key('D'),
            (_, "X") if !self.side_tabs() => self.dismiss_all(),
            (_, "/") => self.search(),
            (_, "m") => self.take_up(),
            (_, n) if n.parse::<u8>().is_ok() => self.search_for(n),
            _ => {}
        }
    }

    /// A key in the overview while he does not search: they move, as in a tree of files. Only a digit is
    /// typed, for a tab past the ninth, which no key goes to.
    fn move_key(&mut self, k: &KeyEv) {
        match (k.key, k.cp) {
            _ if !(k.mods.is_empty() || k.mods == Mods::SHIFT) => {}
            // There letters are typed and not keys, but for `/`, which only begins.
            _ if self.list_at() == Some(SEARCH) && !k.text.is_empty() && k.text != "/" => self.search_for(&k.text),
            (Key::Escape, _) => self.close_popup(),
            (Key::ArrowLeft, _) => self.side_out(),
            (Key::ArrowRight, _) => self.side_in(),
            _ => match k.text.as_str() {
                "j" => self.list_step(1),
                "k" => self.list_step(-1),
                "h" => self.side_out(),
                "l" => self.side_in(),
                "/" => self.search(),
                "*" | "p" => self.pin_key(),
                "e" => self.fold_all(),
                " " => self.open_workers(self.list_at()),
                "m" => self.take_up(),
                n if n.parse::<u8>().is_ok() => self.search_for(n),
                _ => {}
            },
        }
    }

    /// Space, or a click on the number of its subagents: the row names them, or no more.
    fn open_workers(&mut self, id: Option<PaneId>) {
        if let Some(p) = id.and_then(|id| self.panes.get_mut(&id)).filter(|p| p.count > 0) {
            p.opened = !p.opened;
        }
    }

    fn search_for(&mut self, typed: &str) {
        self.search();
        self.keyed().into_iter().for_each(|l| l.filter = typed.into());
        self.first_found();
    }

    /// `C-a /`: a search in the overview, from anywhere.
    pub(super) fn search_key(&mut self) {
        if self.list.as_ref().is_some_and(|l| l.what != What::Panes) {
            self.close_popup();
        }
        self.search();
    }

    /// `/`, or a click on its row: he types there what he looks for.
    fn search(&mut self) {
        if self.list.is_none() {
            self.toggle_list();
        }
        if let Some(l) = self.list.as_mut().filter(|l| !l.typing) {
            (l.typing, l.from) = (true, l.at);
        }
    }

    /// `l`: into what is selected. An open heading leads to its first pane, a closed
    /// one opens, and all else is as with Enter.
    fn side_in(&mut self) {
        let Some(at) = self.list_at() else { return };
        match self.keyed_groups().into_iter().find(|g| g.id() == at) {
            Some(g) if g.panes.is_empty() => {}
            Some(g) if !g.closed => self.list_step(1),
            _ => self.jump(Some(at)),
        }
    }

    /// `h`: from a pane to its heading, and an open heading closes.
    fn side_out(&mut self) {
        let Some(at) = self.list_at() else { return };
        for g in self.keyed_groups() {
            if g.id() == at {
                return if g.closed || g.panes.is_empty() {} else { self.jump(Some(at)) };
            }
            if g.panes.iter().any(|o| o.row.id == at) {
                self.keyed().into_iter().for_each(|l| l.at = g.id());
            }
        }
    }

    // ---- moving a pane to another tab ----

    pub(super) fn held(&self) -> Option<Held> {
        self.keyed_ref().and_then(|l| l.held).filter(|h| self.tab_of(h.pane).is_some())
    }

    /// `m`: the pane selected in the list is taken up, and he picks a tab for it there.
    fn take_up(&mut self) {
        // From the sidebar that of its row, or the one in front.
        let mut pane = self.list_at();
        if self.list.is_none() {
            let of = pane.and_then(|at| self.item_at(at)).and_then(|i| self.panes.values().find(|p| p.name == i.pane)).map(|p| p.id);
            pane = of.or(pane.filter(|id| self.panes.contains_key(id))).or(self.front());
            self.toggle_list();
        }
        let Some(pane) = pane else { return };
        if self.tab_of(pane).is_none() {
            return self.say("cannot move it", "select a pane first".into());
        }
        self.keyed().into_iter().for_each(|l| *l = List { at: 0, held: Some(Held { pane, typed: 0 }), ..Default::default() });
        let all = self.places(pane);
        let next = self.tab_of(pane).map_or(0, |t| t + 2);
        // The next tab, or the last that there is.
        let at = (next..=self.numbered()).find_map(|n| self.tab_place(n).filter(|p| all.contains(p))).or(all.first().copied());
        match at {
            Some(at) => self.keyed().into_iter().for_each(|l| l.at = at),
            None => {
                self.put_back();
                self.say("cannot move it", "there is no other tab".into());
            }
        }
    }

    /// The heading of a tab, by its number.
    fn tab_place(&self, n: usize) -> Option<PaneId> {
        self.tabs.get(n.checked_sub(1)?).and_then(|t| self.heading_of(t.root.first()))
    }

    /// Where a pane can go: every tab but its own, and one of its own if it is not alone.
    fn places(&self, pane: PaneId) -> Vec<PaneId> {
        let own = self.heading_of(pane);
        let alone = self.tab_of(pane).is_some_and(|t| matches!(self.tabs[t].root, layout::Node::Leaf(_)));
        (1..=self.numbered()).filter_map(|n| self.tab_place(n)).filter(|p| Some(*p) != own).chain((!alone || self.is_hidden(pane)).then_some(NEW_TAB)).collect()
    }

    /// The keys while he picks: j and k from tab to tab, a number, Enter and Escape. The keys
    /// that go to another tab do that, and with it he has let go.
    fn held_key(&mut self, held: Held, k: &KeyEv) -> bool {
        match (k.key, k.cp) {
            _ if tab_key(k).is_some() => return false,
            (Key::Escape, _) => self.put_back(),
            (Key::Enter, _) => self.put_down(held.pane),
            (Key::ArrowDown, _) | (_, 'j') => self.list_step(1),
            (Key::ArrowUp, _) | (_, 'k') => self.list_step(-1),
            (_, c @ '0'..='9') => {
                let (d, all) = (c as usize - '0' as usize, self.places(held.pane));
                // 1 and then 2 is tab 12, if there is one.
                let to = [held.typed * 10 + d, d].into_iter().find_map(|n| Some((n, self.tab_place(n).filter(|p| all.contains(p))?)));
                if let (Some((typed, at)), Some(l)) = (to, self.keyed()) {
                    (l.at, l.held) = (at, Some(Held { typed, ..held }));
                }
            }
            _ => {}
        }
        true
    }

    fn put_back(&mut self) {
        self.list = self.held().map(|h| List { at: h.pane, ..Default::default() });
    }

    /// `ph move-pane` to the tab he picked, and he goes with it.
    fn put_down(&mut self, pane: PaneId) {
        let Some(at) = self.list_at() else { return };
        let tab = (1..=self.numbered()).find(|n| self.tab_place(*n) == Some(at)).unwrap_or(0);
        self.log(serde_json::json!({"op": "move-pane", "pane": self.panes[&pane].name, "tab": tab, "from": format!("client {}", self.from.unwrap_or(0))}));
        match self.move_pane(pane, tab as i64, Dir::H) {
            Ok(()) => {
                (self.list, self.side_keys) = (None, None);
                self.focus_pane(pane);
            }
            Err(e) => self.say("cannot move it", e),
        }
    }

    /// The list while he moves a pane: that one says so, and a new tab is at the end.
    fn held_lines(&self, lines: &mut Vec<Line>, at: PaneId) {
        let Some(h) = self.held() else { return };
        for l in lines.iter_mut().filter(|l| l.pane == Some(h.pane)) {
            l.wash = 1;
        }
        if let Some(l) = lines.iter_mut().find(|l| l.pane == Some(h.pane)) {
            l.right = vec![("moving".into(), Style { bold: true, ..draw::fg(look::bright(look::THEME[0])) })];
        }
        if self.places(h.pane).contains(&NEW_TAB) {
            let on = at == NEW_TAB;
            lines.push(Line::default());
            lines.push(Line { pane: Some(NEW_TAB), head: true, text: vec![(" +  new tab".into(), Style { bold: true, ..draw::fg(if on { draw::BRIGHT } else { draw::DIM }) })], wash: if on { 2 } else { 0 }, icon: fx::Icon { which: ICONS[0], lit: on, ..Default::default() }, ..Default::default() });
        }
    }

    /// What can be selected, in order.
    fn stops(&self, l: &List) -> Vec<PaneId> {
        if let Some(h) = l.held {
            return self.places(h.pane);
        }
        if l.what != What::Panes {
            let mut all: Vec<PaneId> = self.view_lines(l, 0, BOTH, &self.brush()).iter().filter_map(|l| l.pane).collect();
            all.dedup();
            return all;
        }
        // Low, the sidebar is one list in this order.
        let lines = if self.list.is_some() { self.lines_of(l, 0, BOTH, &self.brush()) } else { self.side_zones(&self.side_items(), Tally::default(), 0, Rect { w: BOTH, ..Default::default() }, &self.brush()).body };
        let mut all: Vec<PaneId> = lines.iter().filter_map(|l| l.pane).collect();
        all.dedup();
        if l.filter.is_empty() {
            all.insert(0, SEARCH);
        }
        all
    }

    /// C-j and C-k in the sidebar: to the first entry at the top, the first row that waits,
    /// or the first at the bottom, which is that of the sessions.
    fn zone_step(&mut self, down: bool) {
        let at = self.list_at();
        let zone = match at.and_then(entry) {
            Some(i) if i < TOP => 0,
            Some(_) => 2,
            None => (at != Some(SEARCH)) as i32,
        };
        let foot = entry_id(TOP);
        let first = if self.side_tabs() { self.lead().or(self.tabs.first().map(|t| t.root.first())) } else { self.waiting().first().map(super::inbox::line_id) };
        let to = match (zone, down) {
            (0, true) | (2, false) => Some(first.unwrap_or(if down { foot } else { entry_id(0) })),
            (1, false) => Some(entry_id(0)),
            (1, true) => Some(foot),
            _ => None,
        };
        if let (Some(to), Some(l)) = (to, &mut self.side_keys) {
            l.at = to;
        }
    }

    /// What is selected, or the first there is if a filter has hidden it.
    pub(super) fn list_at(&self) -> Option<PaneId> {
        let l = self.keyed_ref()?;
        let all = self.stops(l);
        // The pane it was on is gone: the first pane, before any entry.
        let pane = || all.iter().find(|id| l.filter.is_empty() && entry(**id).is_none() && **id != SEARCH && self.feed_of(**id).is_none());
        let heading = || self.heading_of(l.at).and_then(|h| all.iter().find(|id| **id == h));
        all.iter().find(|id| **id == l.at).or_else(heading).or_else(pane).or(all.first()).copied()
    }

    pub(super) fn list_step(&mut self, by: i32) {
        let Some(at) = self.list_at() else { return };
        let Some(l) = self.keyed_ref() else { return };
        let all = self.stops(l);
        let i = all.iter().position(|id| *id == at).unwrap_or(0) as i32;
        let to = all[(i + by).clamp(0, all.len() as i32 - 1) as usize];
        if let Some(l) = self.keyed() {
            l.at = to;
        }
    }

    fn jump(&mut self, to: Option<PaneId>) {
        if to == Some(SEARCH) {
            return self.search();
        }
        // Whatever this does, the light is where its row stands after.
        self.pressed = to.filter(|id| !self.panes.contains_key(id)).map(fx::Press::Row);
        if let Some(i) = to.and_then(|id| self.item_at(id)) {
            self.open_item(&i);
        } else if let Some(i) = to.and_then(entry) {
            if let Some(k) = ENTRIES[i].2.strip_prefix("C-a ").and_then(input::named_key) {
                self.binding(&Ev::Key(k));
            }
            self.back = to.map(|id| (id, self.front()));
        } else if let Some(id) = to.filter(|id| self.panes.contains_key(id)) {
            (self.list, self.side_keys) = (None, None);
            self.focus_pane(id);
        } else if let Some(name) = to.and_then(|id| self.feed_of(id)) {
            self.press_feed(&name);
            self.back = to.map(|id| (id, self.front()));
        } else if let Some(id) = to {
            self.press_heading(id);
            self.unfilter(to);
        }
    }

    /// What was found by typing is acted on where it stands in the whole list.
    fn unfilter(&mut self, at: Option<PaneId>) {
        if let Some((l, at)) = self.keyed().filter(|l| l.typing).zip(at) {
            (l.at, l.typing, l.filter) = (at, false, String::new());
        }
    }

    /// The mouse in the list's popup or in the sidebar; true if it was there.
    /// A click goes to the pane, and in the popup it opens or closes a heading; the wheel moves.
    pub(super) fn list_mouse(&mut self, m: &MouseEv, click: bool, wheel: bool) -> bool {
        let popup = self.list_box();
        // What floats over the sidebar covers it for the pointer too.
        let over = self.covers().is_some_and(|(_, b)| b.has(m.x, m.y));
        let Some(bx) = popup.or(self.side_box().filter(|_| !over)).filter(|b| b.has(m.x, m.y)) else { return false };
        let up = m.b & 1 == 0;
        // While he moves a pane the pointer picks as well, by the row it is on.
        let points = m.b & 35 == 35 && self.held().is_some();
        if wheel && m.b & 2 == 0 {
            if popup.is_some() {
                self.list_step(if up { -1 } else { 1 });
            } else {
                self.side.top = if up { self.side.top.saturating_sub(1) } else { self.side.top + 1 };
            }
        }
        if click && popup.is_none() && m.y == bx.y {
            self.flip_side();
            return true;
        }
        if click || points {
            let r = layout::inner(bx, self.pad());
            if m.y == r.y && self.held().is_none() && self.list.as_ref().is_none_or(|l| l.what == What::Panes) {
                self.search();
                return true;
            }
            let hit = match (popup, &self.list) {
                (Some(_), Some(l)) => {
                    let (r, _) = split(r, &l.what);
                    let sel = self.list_at().unwrap_or(0);
                    let (mut lines, h) = (self.lines_of(l, sel, r.w, &self.brush()), room(r, &l.what));
                    let top = scroll(&lines, sel, h, 0);
                    // In the settings a heading or a blank line can be the first that is out of it.
                    let next = [lines[..top.min(lines.len())].iter().rev().find_map(|l| l.pane), lines.iter().skip(top + h).find_map(|l| l.pane)];
                    if l.what.marks() {
                        mark_more(&mut lines, h, top, l.what == What::Settings, &self.brush());
                    }
                    let hit = usize::try_from(m.y - r.y - 2 + top as i32).ok().and_then(|y| lines.get(y).cloned()).filter(|_| m.x < r.x + r.w && m.y >= r.y);
                    // Here the selection says what is in view, so it goes to what is out of it.
                    if let Some(i) = hit.as_ref().filter(|_| self.held().is_none()).and_then(|l| [ABOVE, BELOW].iter().position(|id| l.pane == Some(*id))) {
                        self.keyed().into_iter().for_each(|l| l.at = next[i].unwrap_or(l.at));
                        return true;
                    }
                    hit
                }
                _ => {
                    let mut zones = self.side_zones(&self.side_items(), self.tally(), 0, r, &self.brush());
                    let h = zones.body(r.h).1;
                    // The wheel may have gone further since it was drawn.
                    let (top, page) = (self.side.top.min(zones.body.len().saturating_sub(h)), h.saturating_sub(2));
                    zones.turn_to(r.h, top, &self.brush());
                    let hit = zones.placed(r.h, top).into_iter().find(|(y, _)| *y == m.y - r.y).map(|(_, l)| l.clone());
                    match hit.as_ref().and_then(|l| l.pane) {
                        Some(ABOVE) if click => self.side.top = top.saturating_sub(page),
                        Some(BELOW) if click => self.side.top = top + page,
                        _ => {}
                    }
                    hit.filter(|l| l.pane != Some(ABOVE) && l.pane != Some(BELOW))
                }
            };
            if self.list.as_ref().is_some_and(|l| l.what != What::Panes) {
                if let Some(id) = hit.and_then(|l| l.pane) {
                    self.view_click(id);
                }
                return true;
            }
            let w = if popup.is_some() { split(r, &What::Panes).0.w } else { r.w };
            let many = hit.as_ref().is_some_and(|l| l.is_on_number(m.x - r.x, w));
            let id = hit.and_then(|l| l.pane);
            if let Some(h) = self.held() {
                let place = id.and_then(|id| self.heading_of(id)).or(id).filter(|p| self.places(h.pane).contains(p));
                self.keyed().zip(place).into_iter().for_each(|(l, p)| l.at = p);
            } else if many {
                self.open_workers(id);
            } else if let Some(id) = id {
                self.jump(Some(id));
            }
        }
        true
    }

    // ---- drawing ----

    /// How cells are drawn that no one sees: only their number matters.
    fn brush(&self) -> Brush {
        Brush { ascii: false, shader: false, look: self.fx.look, spin: 0, leader: self.leader }
    }

    fn lines_of(&self, l: &List, at: PaneId, w: i32, b: &Brush) -> Vec<Line> {
        if l.what != What::Panes {
            return self.view_lines(l, at, w, b);
        }
        let mut lines = group_lines(&self.groups(&self.side_panes(), &l.filter), at, self.by_tab(), &l.filter, w, b);
        self.held_lines(&mut lines, at);
        lines
    }

    /// The agents there are, by what they do: for the line under what waits.
    fn tally(&self) -> Tally {
        let unknown = Default::default();
        let all: Vec<State> = self.panes.values().map(|p| Self::shown(p, p.fg.as_ref().unwrap_or(&unknown))).filter(|s| *s != State::None).collect();
        let of = |s: State| all.iter().filter(|a| **a == s).count();
        (all.len(), of(State::Working), of(State::Idle), self.panes.keys().filter(|id| self.is_hidden(**id)).count())
    }

    /// Whether the shader draws icons in the sidebar. It is told of them where there are few
    /// panes in the tab, the sidebar one of them.
    fn side_icons(&self, b: &Brush) -> bool {
        b.shader && self.tabs.get(self.cur).is_some_and(|_| self.boxes(self.cur).len() < fx::ICON_PANES)
    }

    fn side_zones(&self, items: &[Item], (all, work, idle, hidden): Tally, at: PaneId, r: Rect, b: &Brush) -> Zones {
        let (plain, lead) = (draw::fg(draw::NAME), draw::fg(look::THEME[0]));
        let ink_of = |on: bool| if on { draw::fg(draw::BRIGHT) } else { plain };
        let line = |i: usize| {
            let (on, name) = (entry_id(i) == at, ENTRIES[i].1);
            // While ph waits for the key after C-a the sign is that key.
            let press = rows::after_prefix(ENTRIES[i].2, b.ascii).filter(|_| self.prefix);
            let (pane, wash) = (Some(entry_id(i)), if on { 2 } else { 0 });
            if i == SESSIONS {
                let ink = if on { ink_of(true) } else { draw::fg(draw::DIM) };
                let key = Some((rows::keyed(ENTRIES[i].2, b.leader), draw::fg(if on || press.is_some() { draw::BRIGHT } else { draw::GREY }))).filter(|_| r.w >= NARROW);
                let count = Line { pane, text: vec![(format!(" {all} session{}{}", if all == 1 { "" } else { "s" }, if hidden > 0 { format!(", {hidden} hidden") } else { String::new() }), ink)], wash, ..Default::default() };
                let how = Line { pane, text: vec![(format!(" {work} work, {idle} idle"), ink)], right: key.into_iter().collect(), wash, ..Default::default() };
                let few = Line { pane, text: vec![(format!(" {hidden} hidden"), ink)], wash, ..Default::default() };
                return if r.w >= NARROW { vec![count, how] } else if hidden > 0 { vec![few, how] } else { vec![how] };
            }
            let sign = press.map_or(ENTRIES[i].0.into(), String::from);
            let which = press.map_or(ICONS[i], letter_icon);
            let sign_ink = if press.is_some() && self.side_icons(b) { draw::fg((255, 255, 255)) } else if on { ink_of(true) } else { lead };
            let ink = ink_of(on);
            let right = if i == AUTOMATIONS { self.auto_counts(r.w, b) } else { Vec::new() };
            vec![Line { pane, text: vec![(format!(" {sign} "), sign_ink), (format!(" {name}"), ink)], right, wash, icon: fx::Icon { which, lit: on || press.is_some(), ..Default::default() }, ..Default::default() }]
        };
        let some = |from: usize, to: usize| (from..to).flat_map(line).collect::<Vec<_>>();
        let body = if self.side_tabs() { self.tab_lines(at, b) } else { self.item_lines(items, at, &self.name_of(self.front()), r.w, b) };
        let (mut head, foot) = (some(0, TOP), some(TOP, ENTRIES.len()));
        for (id, name, says) in self.feed_entries() {
            let on = id == at;
            head.push(Line { pane: Some(id), text: vec![(" : ".into(), if on { ink_of(true) } else { lead }), (format!(" {name}"), ink_of(on))], right: vec![(says, plain)], wash: if on { 2 } else { 0 }, ..Default::default() });
        }
        if r.h < SHORT + self.feeds.len() as i32 {
            return Zones { head: Vec::new(), body: [head, body, foot].concat(), foot: Vec::new() };
        }
        Zones { head, body, foot }
    }

    /// Every tab with its sessions, each in one line that stays where it is whatever happens in it: the list of what waits
    /// is for news. The owner, 26 December 2026: "i dont want it to be moving around when something is ready". The hidden ones are last.
    fn tab_lines(&self, at: PaneId, b: &Brush) -> Vec<Line> {
        let plain = draw::fg;
        let row = |o: &Open, before: Vec<(String, Style)>| {
            let r = &o.row;
            let (wash, state) = (if r.id == at { 2 } else { r.front as u8 }, b.state(r.state));
            let sign = if r.state == State::None { ("  ".into(), Style::default()) } else { b.sign(&r.agent, r.state, false) };
            let ink = if wash > 0 || r.waits { draw::BRIGHT } else { draw::NAME };
            let age = vec![(r.age.clone(), if r.waits { state } else { plain(draw::GREY) })];
            Line { pane: Some(r.id), text: [before, vec![sign, (r.name.clone(), Style { bold: true, ..plain(ink) })]].concat(), right: age, wash, ..Default::default() }
        };
        let indent = |n: usize| vec![(" ".repeat(n), Style::default())];
        let all = self.side_panes();
        let (mut out, mut hidden) = (Vec::new(), Vec::new());
        let lead = self.lead_tab();
        for ti in lead.into_iter().chain((0..self.tabs.len()).filter(|t| Some(*t) != lead)) {
            let of: Vec<&Open> = all.iter().filter(|o| o.row.tab == ti).collect();
            let sign = if Some(ti) == lead { if b.ascii { "0" } else { "φ" }.into() } else { (ti + 1).to_string() };
            // In the colour of what a session there is at, and lit only while C-a waits for its key.
            let state = [State::Blocked, State::Error, State::Working, State::Done].into_iter().find(|s| of.iter().any(|o| o.row.state == *s)).unwrap_or(State::None);
            // The shader has the digits. A number of two, and the φ, stay letters.
            let digit = Some(ti) != lead && ti < 9;
            let tile = vec![b.tile(&sign, state, digit && self.prefix), (" ".into(), Style::default())];
            let icon = if digit { fx::Icon { which: ti as u32 + 1, lit: self.prefix, state: state.number() } } else { fx::Icon::default() };
            if self.tabs[ti].hidden {
                hidden.extend(of.into_iter().cloned());
            } else if let [one] = of[..] {
                let mut one = one.clone();
                if one.row.name == one.row.program {
                    one.row.name = one.row.tab_name.clone(); // a shell is known by its tab
                }
                out.push(Line { icon, ..row(&one, tile) });
            } else {
                out.push(Line { head: true, text: [tile, vec![(self.tabs[ti].name.clone(), plain(draw::DIM))]].concat(), icon, ..Default::default() });
                out.extend(of.into_iter().map(|o| row(o, indent(3))));
            }
        }
        if !hidden.is_empty() {
            self.as_tree(&mut hidden);
            out.push(Line::default());
            out.push(Line { head: true, text: vec![(format!(" {HIDDEN}"), Style { bold: true, ..plain(draw::DIM) })], right: vec![(hidden.len().to_string(), plain(draw::DIM))], ..Default::default() });
            out.extend(hidden.iter().map(|o| row(o, indent(3 + 2 * o.depth.min(3)))));
        }
        out
    }

    /// Which list it has, and while he is in it the key to the other.
    pub(super) fn side_title(&self) -> (String, String) {
        let (now, other) = if self.side_tabs() { ("tabs", "waiting") } else { ("waiting", "tabs") };
        let note = if self.side_keys.is_none() || self.list.is_some() { String::new() } else if self.side_width() < NARROW { "Tab".into() } else { format!("Tab: {other}") };
        (now.into(), note)
    }

    /// The sidebar's box and cells. They are made again only if something in
    /// them is new: every key that is echoed asks for them.
    pub(super) fn side_cells(&mut self, brush: &Brush) -> Option<(Rect, Grid, Option<fx::RowAt>, Vec<u32>)> {
        let bx = self.side_box()?;
        let r = layout::inner(bx, self.pad());
        let sel = self.side_keys.as_ref().map(|l| l.at);
        let (items, rows, tally, front) = (self.waiting(), self.items_changed(), self.tally(), self.side_front());
        let tabs = self.side_tabs().then(|| self.side_panes());
        let (late, feeds, aged) = (self.auto_late(), self.feed_entries(), clock::epoch() / AGES.as_secs() as i64);
        let same = |s: &Side| s.from.as_ref().is_some_and(|f| f.0 == items && (f.1, f.2, f.3) == (r, *brush, s.top)) && s.sel == sel && (s.late, s.rows, s.prefix, s.tally, s.front, s.aged, &s.feeds, &s.tabs) == (late, rows, self.prefix, tally, front, aged, &feeds, &tabs);
        if !same(&self.side) {
            let at = self.side_keys.as_ref().and_then(|_| self.list_at()).unwrap_or(0);
            let mut zones = self.side_zones(&self.side_items(), tally, at, r, brush);
            let shown = if at > 0 { at } else { front };
            // What is selected, or in front, is in view when that changes, and
            // the wheel moves away from it.
            let (_, h) = zones.body(r.h);
            // Once he is out of it the newest are in view again.
            let top = if shown == 0 && self.side.shown != 0 { 0 } else if shown != self.side.shown { scroll(&zones.body, shown, h, self.side.top) } else { self.side.top };
            let top = top.min(zones.body.len().saturating_sub(h));
            let mut g = draw::grid(r.w as u16, r.h as u16);
            zones.turn_to(r.h, top, brush);
            let mut seen = zones.placed(r.h, top);
            let search = search_line(None, at, self.prefix);
            seen.insert(0, (0, &search));
            for (y, l) in &seen {
                l.draw(&mut g, *y, 0, r.w, brush);
            }
            let rules = [(&zones.head, zones.head.len() as i32 + 1), (&zones.foot, r.h - zones.foot.len() as i32 - 1)];
            for (_, y) in rules.into_iter().filter(|(l, _)| !l.is_empty()) {
                draw::put(&mut g, 1, y, &rule(r.w - 2, brush), rule_ink(), r.w - 1);
            }
            let row = lit(seen.iter().copied(), shown).map(|(y, h)| fx::RowAt { y: r.y + y, h, w: r.w, popup: false, strong: at > 0 });
            let mut icons = vec![0; (r.y + r.h).max(0) as usize];
            let mut rows_of = vec![0; icons.len()];
            for (y, l) in seen.iter().filter(|_| self.side_icons(brush)) {
                icons[(r.y + y) as usize] = l.icon.number();
                rows_of[(r.y + y) as usize] = l.pane.filter(|_| l.icon.which > 0).unwrap_or(0);
            }
            // Equal rows stay the same rows, so that only new ones are sent on.
            for (new, had) in g.iter_mut().zip(&self.side.cells).filter(|(new, had)| new == had) {
                *new = had.clone();
            }
            self.side = Side { from: Some((items, r, *brush, top)), sel, tabs, tally, front, aged, late, rows, prefix: self.prefix, cells: g, top, shown, row, icons, at_row: rows_of, feeds };
        }
        Some((bx, self.side.cells.clone(), self.side.row, self.side.icons.clone()))
    }

    /// The first cell of the icon he has just pressed, in the frame just made: of a tab
    /// with its number, or of a row of the sidebar, if one is there.
    pub(super) fn pressed_at(&self, tabs: &[draw::TabCols]) -> Option<(i32, i32)> {
        match self.pressed? {
            fx::Press::Tab(i) => tabs.get(i).filter(|_| i < 9).map(|t| (t.from + 1, 0)),
            fx::Press::Row(id) => {
                let y = self.side.at_row.iter().position(|r| *r == id)?;
                self.side_box().map(|b| (layout::inner(b, self.pad()).x + 1, y as i32))
            }
        }
    }

    /// The popup's cells, the column of the cursor in the filter if he types there,
    /// and the rows of what is selected.
    pub(super) fn list_cells(&self, r: Rect, brush: &Brush) -> (Grid, Option<i32>, Option<fx::RowAt>) {
        let mut g = draw::grid(r.w.max(0) as u16, r.h.max(0) as u16);
        let Some(l) = &self.list else { return (g, None, None) };
        let (left, right) = split(Rect { x: 0, y: 0, ..r }, &l.what);
        let (lead, dim) = (look::THEME[0], draw::fg(draw::DIM));
        let view = l.what != What::Panes;
        let at = self.list_at();
        let end = if view { filter_line(&mut g, &l.filter, if l.typing { "type to filter" } else { "/ to filter" }, left.w, brush) } else { 4 + columns(&l.filter) };
        let end = Some(end).filter(|_| l.typing);
        let mut all = self.lines_of(l, at.unwrap_or(0), left.w, brush);
        let h = room(left, &l.what);
        // The shader's lit row is at most 63 columns wide, so this one stands on cells.
        let cells = Brush { shader: brush.shader && l.what.beside(), ..*brush };
        if l.what == What::Settings && !l.typing && l.filter.is_empty() {
            self.view_head(&mut g, left);
        }
        let top = scroll(&all, at.unwrap_or(0), h, 0);
        if l.what.marks() {
            mark_more(&mut all, h, top, l.what == What::Settings, brush);
        }
        let seen = &all[top.min(all.len())..(top + h).min(all.len())];
        for (y, line) in seen.iter().enumerate() {
            line.draw(&mut g, y as i32 + 2, 0, left.w, &cells);
        }
        let search = search_line(l.typing.then_some(&l.filter), at.unwrap_or(0), self.prefix);
        if !view {
            search.draw(&mut g, 0, 0, left.w, &cells);
        }
        let row = lit((2..).zip(seen).chain([(0, &search)]), at.unwrap_or(0)).filter(|_| l.what.beside()).map(|(y, h)| fx::RowAt { y: r.y + y, h, w: left.w, popup: true, strong: true });
        if all.is_empty() {
            draw::put(&mut g, 3, 2, if view && l.filter.is_empty() { l.what.empty() } else { "nothing matches" }, dim, left.w);
        }
        if view {
            self.view_foot(&mut g, l, left, brush);
        }
        if right.w <= 0 || !view && at.is_none() {
            return (g, end, row);
        }
        for y in (0..r.h).filter(|_| !brush.shader) {
            draw::put(&mut g, right.x - 2, y, if brush.ascii { "|" } else { "│" }, draw::fg(mix((0, 0, 0), lead, 0.35)), r.w);
        }
        if view {
            self.view_beside(&mut g, l, at.unwrap_or(0), right, brush);
            return (g, end, row);
        }
        let Some(p) = at.and_then(|id| self.panes.get(&id)) else { return (g, end, row) };
        let fg = p.fg.clone().unwrap_or_default();
        let state = Self::shown(p, &fg);
        let x = draw::put(&mut g, right.x, 0, &fg.prog, Style { bold: true, ..draw::fg(draw::BRIGHT) }, r.w);
        let home = std::env::var("HOME").unwrap_or_default();
        let folder = fg.cwd.strip_prefix(&home).filter(|_| !home.is_empty()).map_or(fg.cwd.clone(), |f| format!("~{f}"));
        // Its end says more than its start.
        let (room, n) = ((r.w - x - 2).max(0) as usize, folder.chars().count());
        let folder = if n > room { format!("…{}", folder.chars().skip(n + 1 - room).collect::<String>()) } else { folder };
        draw::put(&mut g, x + 2, 0, &folder, dim, r.w);
        let mut y = 1;
        if state != State::None {
            let since = if state == State::Unknown { String::new() } else { format!(" · {}", age(p.since)) };
            let (sign, st) = brush.sign(fg.agent.map_or("", |a| a.1), state, false);
            let x = draw::put(&mut g, right.x, y, &sign, st, r.w);
            draw::put(&mut g, x, y, &format!("{state}{since}"), brush.state(state), r.w);
            y += 1;
        }
        for line in wrap(&says(p, state), right.w, 8) {
            draw::put(&mut g, right.x, y, &line, draw::fg(draw::BRIGHT), r.w);
            y += 1;
        }
        // The end of its screen, as it looks.
        y += 1;
        let cells = p.drawn.as_ref().map(|d| d.cells.as_slice()).unwrap_or_default();
        let used = cells.iter().rposition(|row| row.iter().any(|c| c.ch != '\0')).map_or(0, |i| i + 1);
        let last = &cells[used.saturating_sub((r.h - y).max(0) as usize)..used];
        draw::blit(&mut g, last, Rect { x: right.x, y, w: right.w, h: (r.h - y).max(0) });
        (g, end, row)
    }
}

/// The first row of the overview and of the sidebar. What he looks for takes the place of
/// the word. After the prefix its sign is a key like those of the entries, the same `/`.
fn search_line(typed: Option<&String>, at: PaneId, prefix: bool) -> Line {
    let (on, press) = (typed.is_some(), rows::after_prefix("C-a /", false).filter(|_| prefix));
    let (text, ink) = typed.filter(|t| !t.is_empty()).map_or((SEARCH_WORD, draw::GREY), |t| (t, draw::BRIGHT));
    let sign = draw::fg(if on || press.is_some() || at == SEARCH { draw::BRIGHT } else { draw::GREY });
    let which = press.map_or(SEARCH_ICON, letter_icon);
    Line { pane: Some(SEARCH), text: vec![(" / ".into(), sign), (format!(" {text}"), draw::fg(ink))], wash: if at == SEARCH { 2 } else { 0 }, icon: fx::Icon { which, lit: on || at == SEARCH || press.is_some(), ..Default::default() }, ..Default::default() }
}

/// The number of the icon that is this key.
fn letter_icon(c: char) -> u32 {
    if matches!(c, '␣' | '_') { SPACE_ICON } else { LETTER_ICON + !"acemnorsuvwxz".contains(c) as u32 }
}

/// The line at the top of a view, to type in; the column of the cursor.
fn filter_line(g: &mut Grid, typed: &str, hint: &str, w: i32, b: &Brush) -> i32 {
    let x = draw::put(g, 1, 0, if b.ascii { "> " } else { "› " }, Style { bold: true, ..draw::fg(look::THEME[0]) }, w);
    if !typed.is_empty() {
        return draw::put(g, x, 0, typed, draw::fg(draw::BRIGHT), w);
    }
    draw::put(g, x, 0, hint, draw::fg(draw::GREY), w);
    x
}

/// The rows of `at` among those in view: the first and how many. In cells they
/// stand on a wash; the shader draws that, and lets it glide to the next.
fn lit<'a>(seen: impl Iterator<Item = (i32, &'a Line)>, at: PaneId) -> Option<(i32, i32)> {
    let mut of = seen.filter(|(_, l)| l.pane == Some(at));
    let (first, _) = of.next()?;
    Some((first, 1 + of.count() as i32))
}

/// The popup's inside as the list and what is beside it, if there is room.
fn split(r: Rect, what: &What) -> (Rect, Rect) {
    let w = if r.w < BOTH || !what.beside() { r.w } else { (r.w * 42 / 100).min(52) };
    (Rect { w, ..r }, Rect { x: r.x + w + 3, w: (r.w - w - 3).max(0), ..r })
}

/// The rows for lines under the filter. A view has one for its keys at the end.
fn room(r: Rect, what: &What) -> usize {
    (r.h - if *what == What::Panes { 2 } else { 4 }).max(0) as usize
}

/// The first line to show of `lines` in `h` rows, so that the one of `at` is in
/// view with its heading, and off a row that says what is out of view; `top` if it is with that.
fn scroll(lines: &[Line], at: PaneId, h: usize, top: usize) -> usize {
    let of = |l: &Line| l.pane == Some(at);
    let (Some(a), Some(b)) = (lines.iter().position(of), lines.iter().rposition(of)) else { return top };
    let a = if a > 0 && (lines[a - 1].head || lines[a - 1].pane.is_none()) { a - 1 } else { a };
    let edge = marks_more(lines, h) as usize;
    let last = b + 1 == lines.len();
    top.max((b + 1 + if last { 0 } else { edge }).saturating_sub(h)).min(a.saturating_sub(edge))
}

/// Whether a list says at its edges that it goes on: if it does, and has room for that.
fn marks_more(lines: &[Line], h: usize) -> bool {
    lines.len() > h && h >= 5
}

/// The first and the last of the `h` lines in view give way to how many panes and headings
/// there are over them and under them, if there are any: a list that ended at its edge
/// looked whole, and `misc` is the last heading. With `names` they say which headings those are, where these are no rows themselves.
fn mark_more(lines: &mut [Line], h: usize, top: usize, names: bool, b: &Brush) {
    if !marks_more(lines, h) {
        return;
    }
    let count = |of: &[Line]| {
        let mut ids: Vec<PaneId> = of.iter().filter_map(|l| l.pane).collect();
        ids.dedup();
        ids.len()
    };
    let line = |of: &[Line], id, sign: &str, way| {
        let heads: Vec<String> = of.iter().filter(|l| names && l.pane.is_none() && !l.text.is_empty()).map(|l| l.text.iter().map(|t| t.0.trim()).collect()).collect();
        let heads = if heads.is_empty() { heads.concat() } else { format!(": {}", heads.join(", ")) };
        Line { pane: Some(id), text: vec![(format!(" {sign}  {} more {way}{heads}", count(of)), draw::fg(draw::DIM))], ..Default::default() }
    };
    let end = top + h;
    let below = (end < lines.len()).then(|| line(&lines[end - 1..], BELOW, if b.ascii { "v" } else { "↓" }, "below"));
    if top > 0 {
        lines[top] = line(&lines[..=top], ABOVE, if b.ascii { "^" } else { "↑" }, "above");
    }
    if let Some(l) = below {
        lines[end - 1] = l;
    }
}

/// The groups as lines: a heading, and under it its panes, unless it is
/// closed. Then it says how many there are, and has the mark of the first that waits.
/// At its right a sign says whether it is open.
fn group_lines(groups: &[Group], at: PaneId, by_tab: bool, typed: &str, w: i32, b: &Brush) -> Vec<Line> {
    let words = Filter::new(typed).words;
    let (lead, plain) = (look::THEME[0], |c| draw::fg(c));
    let dot = if b.ascii { " - " } else { " · " };
    let mut out: Vec<Line> = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        // Headings with nothing under them stand together.
        let bare = |g: &Group| g.closed || g.panes.is_empty();
        if i > 0 && !(bare(g) && bare(&groups[i - 1])) {
            out.push(Line::default());
        }
        let (id, front) = (g.id(), g.panes.iter().any(|o| o.row.front));
        let name = Style { bold: true, ..plain(if front { look::bright(lead) } else { draw::DIM }) };
        let mut text = vec![(format!(" {}", g.name), name)];
        let of = if g.key == MISC { MISC_NOTE } else { &g.of };
        text.push((if of.is_empty() { String::new() } else { format!("{dot}{of}") }, plain(draw::DIM)));
        text.push((if g.pinned { " *".into() } else { String::new() }, plain(lead)));
        let mut right = Vec::new();
        if g.closed {
            right.extend(g.panes.iter().find(|o| o.row.waits).map(|o| (format!("{} ", draw::mark(o.row.state, b.ascii)), b.state(o.row.state))));
            right.push((g.panes.len().to_string(), plain(draw::NAME)));
        }
        if !g.panes.is_empty() {
            let sign = match (g.closed, b.ascii) {
                (true, false) => " ▸",
                (false, false) => "▾",
                (true, true) => " >",
                (false, true) => "v",
            };
            right.push((sign.into(), plain(draw::GREY)));
        }
        // All of it or nothing: a piece of it would say something else.
        let taken: i32 = text.iter().chain(&right).map(|t| columns(&t.0)).sum();
        if g.key == MISC && taken + 3 > w {
            text[1].0.clear();
        }
        // While he types, Enter is for what he finds and not for what that is under.
        let pane = Some(id).filter(|_| typed.is_empty() || g.panes.is_empty());
        // The words that hit a pane under it by this.
        let own = || words.iter().filter_map(|w| Some((w.as_str(), rows::hit(&g.name, w, true)?.0)));
        let hit: Vec<_> = if g.panes.is_empty() { own().collect() } else { g.panes.iter().flat_map(|o| marks(&words, &o.hits)).collect() };
        // The number of a tab and its name are searched apart, and what ph itself calls a group is not.
        let (number, called) = g.name.split_once(' ').filter(|_| by_tab).unwrap_or(("", &g.name));
        let searched = ![MISC, LEAD].contains(&g.key.as_str());
        text.splice(..1, light(&[(" ", false), (number, true), (if number.is_empty() { "" } else { " " }, false), (called, searched)], name, true, &hit));
        // The best hit is first, so the phantom's panes may stand under another project's then.
        if g.key != LEAD || !words.is_empty() {
            out.push(Line { pane, head: true, text, right, wash: if id == at { 2 } else { (front && g.closed) as u8 }, ..Default::default() });
        }
        let mut project = None;
        for Open { row: r, by, project: of, depth, hits } in g.panes.iter().filter(|_| !g.closed) {
            let named = if of.is_empty() { MISC.into() } else { folder_name(of) };
            if g.key == HIDDEN && project.replace(of) != Some(of) {
                out.push(Line { text: vec![(format!("  {named}"), plain(draw::DIM))], ..Default::default() });
            }
            // What is said after the name, and which of it is searched.
            let (mut more, number): (Vec<(&str, bool)>, _) = (Vec::new(), r.number().to_string());
            // A shell or an editor by its name says what runs in it. Of an agent the logo does.
            if r.agent.is_empty() && r.name != r.program && !r.lead {
                more.extend([(dot, false), (r.program.as_str(), true)]);
            }
            if r.temporary {
                more.extend([(dot, false), ("temporary", true)]);
            }
            if r.tab == usize::MAX {
                more.extend([(dot, false), ("not open", false)]);
            } else if !by_tab && !r.lead && !r.hidden {
                more.extend([(dot, false), ("tab ", false), (number.as_str(), true)]);
            }
            if !by.is_empty() {
                more.extend([(if b.ascii { " <- " } else { " ← " }, false), (by.as_str(), false)]);
            }
            if r.folder != *(if r.hidden { &named } else if by_tab { &r.tab_name } else { &g.name }) {
                more.extend([(dot, false), (r.folder.as_str(), true)]);
            }
            let from = out.len();
            let indent = if r.hidden { 1 + 2 * depth } else { 0 };
            out.extend(pane_lines(r, &more, at, w - indent as i32, b, &marks(&words, hits)));
            out[from..].iter_mut().for_each(|l| l.text.insert(0, (" ".repeat(indent), Style::default())));
        }
    }
    out
}

/// The words that he typed, each with how it hits a pane.
pub(super) fn marks<'a>(words: &'a [String], hits: &[Hit]) -> Vec<(&'a str, rows::How)> {
    words.iter().map(String::as_str).zip(hits.iter().map(|h| h.0)).collect()
}

/// Pieces of a row in which the letters that hit are lit, in the colour that fzf has for them in the palette. Each piece alone, as it is
/// searched, if it is; and only where a word hits as well as it does anywhere in the row.
pub(super) fn light(pieces: &[(&str, bool)], ink: Style, name: bool, marks: &[(&str, rows::How)]) -> Vec<(String, Style)> {
    let mut out: Vec<(String, Style)> = Vec::new();
    for (text, searched) in pieces {
        // All of a piece is no better here than a whole word in it: a row breaks what is said into several.
        let as_well = |a: rows::How, b: rows::How| a.max(rows::How::Whole) == b.max(rows::How::Whole);
        let hit = |(w, how): &(&str, rows::How)| rows::hit(text, w, name).filter(|h| as_well(h.0, *how));
        let on: Vec<usize> = marks.iter().filter(|_| *searched).filter_map(hit).flat_map(|h| h.1).collect();
        let mut at = 0;
        // A letter with its accent, which may be a character of its own, is one.
        for (t, _) in clusters(text) {
            let to = at + t.chars().count();
            let st = if on.iter().any(|i| (at..to).contains(i)) { Style { bold: ink.bold, ..draw::fg(look::THEME[1]) } } else { ink };
            at = to;
            match out.last_mut().filter(|l| l.1 == st) {
                Some(l) => l.0.push_str(t),
                None => out.push((t.into(), st)),
            }
        }
    }
    out
}

/// A pane's lines. `more` is said after its name.
fn pane_lines(r: &Row, more: &[(&str, bool)], at: PaneId, w: i32, b: &Brush, marks: &[(&str, rows::How)]) -> Vec<Line> {
    let (lead, plain) = (look::THEME[0], |c| draw::fg(c));
    let mut out = Vec::new();
    let wash = if r.id == at { 2 } else { r.front as u8 };
    let sign = if r.state == State::None { ("  ".into(), Style::default()) } else { b.sign(&r.agent, r.state, false) };
    let name = plain(if r.front || r.waits || r.id == at { draw::BRIGHT } else { draw::DIM });
    let icon = Some(rows::icon(&r.agent, b.ascii)).filter(|i| !i.is_empty() && !b.logos()).map(|i| format!("{i} ")).unwrap_or_default();
    let state = b.state(r.state);
    // At the right, where a narrow sidebar cuts nothing.
    let many = match r.children {
        0 => String::new(),
        n if r.age.is_empty() => format!("+{n}"),
        n => format!("+{n} "),
    };
    out.push(Line {
        pane: Some(r.id),
        text: [vec![("  ".to_string(), state), sign, (icon, plain(lead))], light(&[(&r.name, true)], name, true, marks), light(more, plain(draw::DIM), true, marks)].concat(),
        right: vec![(many, plain(draw::DIM)), (r.age.clone(), if r.waits { state } else { plain(draw::GREY) })],
        wash,
        ..Default::default()
    });
    // Two lines, since its start says what it is and its end where it stops.
    for l in wrap(&r.about, w - 5, 2) {
        out.push(Line { pane: Some(r.id), text: light(&[("    ", false), (&l, true)], plain(draw::DIM), false, marks), wash, ..Default::default() });
    }
    let words = plain(if r.waits { draw::BRIGHT } else { draw::DIM });
    for l in wrap(&r.says, w - 5, if r.waits { 3 } else { 1 }) {
        out.push(Line { pane: Some(r.id), text: light(&[("    ", false), (&l, true)], words, false, marks), wash, ..Default::default() });
    }
    for &(ref name, state, ref age) in r.workers.iter().take(WORKERS) {
        let text = vec![(format!("    {} ", b.mark(state)), b.state(state)), (name.clone(), plain(draw::DIM))];
        let right = vec![(if age == "now" { String::new() } else { age.clone() }, plain(draw::GREY))];
        out.push(Line { pane: Some(r.id), text, right, wash, ..Default::default() });
    }
    if r.workers.len() > WORKERS {
        out.push(Line { pane: Some(r.id), text: vec![(format!("    {} more", r.workers.len() - WORKERS), plain(draw::DIM))], wash, ..Default::default() });
    }
    out
}

/// `s` in lines of at most `w` columns, broken between words, the last one cut
/// if there are more than `max`.
pub(super) fn wrap(s: &str, w: i32, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if s.is_empty() || w < 4 {
        return out;
    }
    let mut words = s.split_whitespace().peekable();
    while let Some(word) = words.next() {
        let full = out.len() == max;
        match out.last_mut() {
            Some(l) if columns(l) + 1 + columns(word) <= w => *l += &format!(" {word}"),
            _ if full => {
                let rest = [out.pop().unwrap_or_default(), word.into()].into_iter().chain(words.by_ref().map(String::from)).collect::<Vec<_>>().join(" ");
                out.push(draw::cut(&rest, w, false));
            }
            _ => out.push(word.into()),
        }
    }
    out.iter().map(|l| draw::cut(l, w, false)).collect()
}

impl Group {
    /// A heading has a number like a pane's.
    fn id(&self) -> PaneId {
        id_of(&self.key)
    }
}

impl Line {
    /// Whether column `x` of `w` is on the `+3` of a pane's row, the first of what is at its right.
    fn is_on_number(&self, x: i32, w: i32) -> bool {
        let from = w - 1 - self.right.iter().map(|r| columns(&r.0)).sum::<i32>();
        !self.head && self.right.first().is_some_and(|r| r.0.starts_with('+') && (from..from + columns(r.0.trim_end())).contains(&x))
    }

    fn draw(&self, g: &mut Grid, y: i32, x: i32, w: i32, b: &Brush) {
        let lead = look::THEME[0];
        let right: i32 = self.right.iter().map(|r| columns(&r.0)).sum();
        let end = x + w - if right == 0 { 1 } else { right + 2 };
        let mut at = x;
        for (t, st) in &self.text {
            at = draw::put(g, at, y, &draw::cut(t, end - at, b.ascii), *st, end);
        }
        let mut at = x + w - 1 - right;
        for (t, st) in &self.right {
            at = draw::put(g, at, y, t, *st, x + w - 1);
        }
        if b.shader {
            return;
        }
        if self.wash > 0 {
            draw::wash(g, x, x + w, y, mix((0, 0, 0), lead, if self.wash == 2 { 0.34 } else { 0.14 }));
        }
        if self.wash == 2 {
            draw::put(g, x, y, if b.ascii { "|" } else { "▌" }, Style { bg_color: draw::rgb(mix((0, 0, 0), lead, 0.34)), ..draw::fg(look::bright(lead)) }, x + 1);
        }
    }
}

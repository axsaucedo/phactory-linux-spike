// The popup: an ordinary pane that floats over the tab in front, is drawn last
// and takes the keys while it is open. It is in no tab, so nothing under it is
// resized or told. And the page of `ph view`, which stands over one pane of a tab in the
// same way: the tree has the pane under it, and both have its box. Not here: how it is drawn (render.rs, draw.rs) and which
// keys and clicks close it (keys.rs).
use super::list::List;
use super::pane::env_of;
use super::{Core, Tab, size};
use crate::clock::Instant;
use crate::layout::{self, Dir, Node, PaneId, Rect};
use crate::plug::Plugin;
use crate::proto::Req;
use std::time::Duration;

pub(super) struct Popup {
    pub(super) id: PaneId,
    /// What its top edge says in place of its program and folder.
    pub(super) title: String,
    pub(super) shape: Shape,
    pub(super) kind: Kind,
    /// Zoomed: a page of `ph view` that has all beside the sidebar for now, or with true the whole window.
    pub(super) zoom: Option<bool>,
    /// The quick prompt's agent that waits under this one.
    pub(super) under: Option<Box<Popup>>,
}

/// What a pane that is a page of `ph view` stands on.
pub(super) struct Over {
    pub(super) on: PaneId,
    /// What its top edge says in place of its program and folder.
    pub(super) title: String,
    /// The pane under it was zoomed before the page came, and is again when it goes.
    zoomed: bool,
    /// He has put it back on its pane himself (`Core::widen`).
    pub(super) kept: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// `ph popup`.
    Asked,
    /// One of ph's own, by the key after C-a that opens and closes it.
    Own(char),
    /// Something to read, once: the first key closes it.
    Note,
    /// A quick prompt's agent, or a quick shell. Another of ph's own can open over it, about it,
    /// and closing that leads back to it.
    Quick { agent: bool },
}

/// Where it floats, in percent: its size, of the window between tab bar and status line, and
/// where the room it leaves goes (0 none before it, 50 half, 100 all).
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub(super) size: (i32, i32),
    pub(super) at: (i32, i32),
}

const CENTRED: Shape = Shape { size: (80, 80), at: (50, 50) };
/// A list with what is known of the selected line beside it.
pub(super) const LIST: Shape = Shape { size: (90, 86), at: (50, 50) };
/// A zoomed pane: nearly all, with the tab it is of in view round it.
const ZOOMED: Shape = Shape { size: (94, 92), at: (50, 50) };
const FULL: Shape = Shape { size: (100, 100), at: (50, 50) };
/// A page with fewer columns than this is not readable.
const READABLE: i32 = 60;
/// The least it takes of the window, if the window has that.
const LEAST: (i32, i32) = (20, 5);

impl Shape {
    fn read(size: &str, at: &str) -> Result<Shape, String> {
        Ok(Shape { size: layout::shares(size, CENTRED.size, 1)?, at: layout::shares(at, CENTRED.at, 0)? })
    }

    pub(super) fn rect(&self, a: Rect) -> Rect {
        let part = |all: i32, share: i32, least: i32| (all * share / 100).clamp(least.min(all), all);
        let (w, h) = (part(a.w, self.size.0, LEAST.0), part(a.h, self.size.1, LEAST.1));
        Rect { x: a.x + (a.w - w) * self.at.0 / 100, y: a.y + (a.h - h) * self.at.1 / 100, w, h }
    }
}

pub(super) fn ph() -> String {
    std::env::current_exe().map_or("ph".into(), |p| p.to_string_lossy().into_owned())
}

fn plain(title: &str) -> String {
    title.chars().filter(|c| !c.is_control()).collect()
}

impl Core {
    /// The popup and its box.
    pub(super) fn popup_box(&self) -> Option<(PaneId, Rect)> {
        // Some keep their size in cells when the window changes.
        let shape = |p: &Popup| match p.kind {
            Kind::Own(' ' | 'n' | 'e') => self.quick_shape(),
            Kind::Note => self.cells(56, 12),
            _ if p.zoom.is_some() => FULL,
            _ => p.shape,
        };
        self.popup.as_ref().map(|p| (p.id, shape(p).rect(if p.zoom == Some(false) { self.area() } else { self.area_all() })))
    }

    /// The box of a zoomed pane. With a page over it that is all beside the sidebar: he reads, and has
    /// no use for the panes round it. Full screen is the whole window, for both.
    pub(super) fn zoom_box(&self, id: PaneId) -> Rect {
        match (self.is_full(id), self.page_on(id)) {
            (true, _) => FULL.rect(self.area_all()),
            (_, Some(_)) => FULL.rect(self.area()),
            _ => ZOOMED.rect(self.area()),
        }
    }

    fn is_full(&self, id: PaneId) -> bool {
        self.tabs.iter().any(|t| t.full && t.zoom == Some(id))
    }

    /// What lies over the sidebar too: the popup, or what is on full screen.
    pub(super) fn covers(&self) -> Option<(PaneId, Rect)> {
        self.popup_box().or(self.zoomed().filter(|z| self.is_full(self.under(z.0))))
    }

    /// Whether what `C-a Z` is about is on full screen: the page in the popup, or else the pane in front.
    pub(super) fn covers_all(&self) -> bool {
        self.popup.as_ref().filter(|_| self.page().is_some()).map_or(self.zoomed().is_some_and(|z| self.is_full(self.under(z.0))), |p| p.zoom == Some(true))
    }

    /// The zoomed pane of the tab in front, which floats over its tab. It is the
    /// same pane, so its program is told the size; the others keep theirs.
    pub(super) fn zoomed(&self) -> Option<(PaneId, Rect)> {
        let z = self.tabs.get(self.cur)?.zoom?;
        Some((self.top(z), self.zoom_box(z)))
    }

    // ---- a page over a pane ----

    /// The page that stands on a pane.
    pub(super) fn page_on(&self, id: PaneId) -> Option<PaneId> {
        self.panes.values().find(|p| p.over.as_ref().is_some_and(|o| o.on == id)).map(|p| p.id)
    }

    /// What is seen in the place of a pane, and gets its keys and clicks.
    pub(super) fn top(&self, id: PaneId) -> PaneId {
        self.page_on(id).unwrap_or(id)
    }

    /// The pane that is in the tree: this one, or the one that this page stands on.
    pub(super) fn under(&self, id: PaneId) -> PaneId {
        self.panes.get(&id).and_then(|p| p.over.as_ref()).map_or(id, |o| o.on)
    }

    /// `ph view`: a page over the pane that asks, and with its focus if it has that. If he is
    /// not there the page waits, and the pane says so as one does that needs him (`Core::settle`).
    pub(super) fn request_page(&mut self, r: &Req, on: PaneId) -> Result<PaneId, String> {
        let on = self.under(on);
        let Some(ti) = self.tab_of(on) else { return Err(format!("{} is in the popup, and a page opens over a pane of a tab; there are --split, --tab and --print", self.name_of(Some(on)))) };
        if let Some(p) = self.page_on(on) {
            return Err(format!("a page is open over {} ({}); one at a time", self.name_of(Some(on)), self.name_of(Some(p))));
        }
        let (id, name) = self.fresh("");
        let at = self.rects(ti).get(&on).copied().unwrap_or_default();
        self.start_pane(id, name, r.argv.clone(), r.argv.clone(), (r.cwd.clone(), &env_of(r)?), size(at))?;
        let (zoomed, there, title) = (self.tabs[ti].zoom == Some(on), self.visible(on), plain(&r.title));
        if let Some(p) = self.panes.get_mut(&on).filter(|_| !there) {
            (p.page, p.waiting) = (format!("read {title}"), Instant::now());
        }
        if let Some(p) = self.panes.get_mut(&id) {
            p.explicit = true;
            p.over = Some(Over { on, title, zoomed, kept: false });
        }
        self.settle(on);
        self.relayout();
        self.mark_seen();
        Ok(id)
    }

    /// He comes to a page: over a pane that is too narrow to read in, it has all beside the sidebar. Not
    /// before, since nothing comes in front of him.
    pub(super) fn widen(&mut self, id: PaneId) {
        let Some(on) = self.panes.get(&id).and_then(|p| p.over.as_ref()).filter(|o| !o.kept && self.side_keys.is_none()).map(|o| o.on) else { return };
        let Some(ti) = self.tab_of(on) else { return };
        if self.tabs[ti].zoom.is_none() && self.tab_boxes(ti).get(&on).is_some_and(|b| layout::inner(*b, self.pad()).w < READABLE) {
            self.tabs[ti].zoom = Some(on);
            self.relayout();
        }
    }

    /// Whether the zoom of a pane ends with the page over it.
    pub(super) fn zoomed_for_page(&self, id: PaneId) -> bool {
        self.panes.values().filter_map(|p| p.over.as_ref()).any(|o| o.on == id && !o.zoomed)
    }

    /// A page leaves the pane that it stands on, which waits for him no more, and a zoom that
    /// began with it ends. Says which pane that was, if it was a page.
    pub(super) fn lift(&mut self, id: PaneId) -> Option<PaneId> {
        let o = self.panes.get_mut(&id)?.over.take()?;
        if let Some(t) = self.tab_of(o.on).map(|ti| &mut self.tabs[ti]).filter(|_| !o.zoomed) {
            t.zoom.take_if(|z| *z == o.on);
        }
        // Not when ph stops: that is no news of the pane.
        if self.shutting.is_none() && self.panes.get_mut(&o.on).is_some_and(|p| !std::mem::take(&mut p.page).is_empty()) {
            self.settle(o.on);
        }
        Some(o.on)
    }

    // ---- the popup ----

    /// `ph popup`. One at a time: a second is refused, since whoever asks for
    /// it cannot know what the owner is doing in the first.
    pub(super) fn request_popup(&mut self, r: &Req) -> Result<PaneId, String> {
        let shape = Shape::read(&r.size, &r.at)?;
        if let Some(p) = &self.popup {
            return Err(format!("a popup is open ({}); one at a time", self.panes.get(&p.id).map_or("", |p| &p.name)));
        }
        if self.list.is_some() {
            return Err("one of ph's own lists is open; one popup at a time".into());
        }
        // It has the keys at once, and what they are typing is for somebody else.
        if let Some(p) = self.panes.values().max_by_key(|p| p.typed).filter(|p| !r.from.is_empty() && p.name != r.from && p.typed.is_some_and(|t| t.elapsed() < Duration::from_secs(3))) {
            return Err(format!("the host user types in pane {} just now, and a popup would take their next keys; try again in a moment, or open a pane with ph new --no-focus", p.name));
        }
        self.open_popup(r.argv.clone(), &r.cwd, &r.title, shape, &env_of(r)?)
    }

    pub(super) fn open_popup(&mut self, argv: Vec<String>, cwd: &str, title: &str, shape: Shape, env: &[(&str, String)]) -> Result<PaneId, String> {
        let Some(front) = self.front() else { return Err("there is no tab to open a popup over".into()) };
        let cwd = if cwd.is_empty() { self.panes.get(&front).map(|p| self.fg_info(p).cwd).unwrap_or_default() } else { cwd.into() };
        let explicit = !argv.is_empty();
        let argv = if explicit { argv } else { self.cfg.default_argv.clone() };
        let (id, name) = self.fresh("");
        let r = layout::inner(shape.rect(self.area_all()), self.pad());
        self.start_pane(id, name, argv.clone(), argv, (cwd, env), size(r))?;
        if let Some(p) = self.panes.get_mut(&id) {
            p.explicit = explicit;
        }
        // The keys go with it, and back to where they were in the sidebar once it has closed.
        if let Some(l) = self.side_keys.take() {
            self.back = Some((l.at, Some(front)));
        }
        self.popup = Some(Popup { id, title: plain(title), shape, kind: Kind::Asked, zoom: None, under: None });
        Ok(id)
    }

    /// `C-a f`: a command of ph's own in a popup, or away with it. It is told
    /// the pane it is about: the quick prompt's agent it opens over and then the
    /// one in front, or only that.
    pub(super) fn toggle_popup(&mut self, key: char, command: &str, title: &str, shape: Shape) {
        let again = self.popup.as_ref().is_some_and(|p| p.kind == Kind::Own(key));
        let name = |id: Option<PaneId>| id.and_then(|f| self.panes.get(&f)).map(|p| p.name.clone());
        let mut argv = vec![ph()];
        argv.extend(command.split(' ').chain(["--pane"]).map(String::from));
        // About the agent in the popup, and seen from the pane under that.
        argv.extend(name(self.running()).into_iter().chain(name(self.front())));
        if let Err(e) = self.float(again, Kind::Own(key), argv, title, shape, &[]) {
            self.say(&format!("C-{} {}", self.leader, if key == ' ' { "Space".into() } else { key.to_string() }), e);
        }
    }

    /// What a key opens in a popup, in place of what floats there but for a quick prompt's agent,
    /// which waits under it. `again`: it is what floats there, and only goes.
    fn float(&mut self, again: bool, kind: Kind, argv: Vec<String>, title: &str, shape: Shape, env: &[(&str, String)]) -> Result<(), String> {
        if self.popup.as_ref().is_some_and(|p| !matches!(p.kind, Kind::Quick { .. })) {
            self.close_top();
        }
        if again {
            return Ok(());
        }
        let under = self.popup.take().map(Box::new);
        self.close_popup(); // the overview
        let opened = self.open_popup(argv, "", title, shape, env);
        match (&mut self.popup, &opened) {
            (Some(p), Ok(_)) => (p.kind, p.under) = (kind, under),
            (p, _) => *p = under.map(|u| *u),
        }
        opened.map(|_| ())
    }

    /// A plugin's key: its view, in the place it names and about the folder of the pane in front. In
    /// a popup the key again closes it. Anywhere else it is there once: the key goes to it.
    pub(super) fn open_plugin(&mut self, p: &Plugin) -> Result<(), String> {
        let (argv, place, shape, env) = (p.argv("view")?, p.place()?, Shape::read(p.get("size"), "")?, p.env());
        let there = self.panes.values().find(|q| q.plugin == p.name && (self.tab_of(q.id).is_some() == (place != "popup"))).map(|q| (q.id, q.exit.is_empty()));
        if place == "popup" {
            self.float(there.is_some(), Kind::Asked, argv, &p.name, shape, &env)?;
        } else {
            self.close_popup();
            match there {
                Some((id, true)) => {
                    self.focus_pane(id);
                    return Ok(());
                }
                Some((id, false)) => self.close_pane(id), // it failed, and he tries again
                None => {}
            }
            let (at, dir) = (self.front().filter(|_| place != "tab"), if place == "below" { Dir::V } else { Dir::H });
            self.open(at, dir, "", argv, &self.here(), &env)?;
        }
        if let Some(q) = self.focus().and_then(|id| self.panes.get_mut(&id)).filter(|_| there.is_none() || place != "popup") {
            (q.plugin, q.keyed) = (p.name.clone(), true);
        }
        Ok(())
    }

    /// Whether a plugin's program may take him somewhere or open a popup: once for each time that he
    /// typed in its pane, and only while that is in front. This is against mistakes, such as a
    /// popup that opens itself again.
    pub(super) fn may_move(&self, r: &Req) -> bool {
        self.focus().and_then(|id| self.panes.get(&id)).is_some_and(|p| p.name == r.from && p.keyed)
    }

    /// A quick prompt that starts: its agent takes the place of the box it was
    /// typed in. `data` is typed into its shell. Only the program in the box gives up the box: to
    /// anybody else it is an open popup, since what he typed in it is nowhere else.
    pub(super) fn request_quick(&mut self, r: &Req) -> Result<PaneId, String> {
        // By its process: `from` is empty for it, as for him outside of ph.
        let boxed = self.popup.take_if(|p| p.kind == Kind::Own(' ') && self.panes.get(&p.id).is_some_and(|b| b.pid > 0 && r.line.contains(&b.pid)));
        let id = match self.request_popup(r) {
            Ok(id) => {
                self.back = None; // it led somewhere
                id
            }
            Err(e) => {
                self.popup = boxed.or(self.popup.take());
                return Err(e);
            }
        };
        if let Some(b) = boxed {
            self.close_pane(b.id);
        }
        if let (Some(p), Some(pane)) = (&mut self.popup, self.panes.get(&id)) {
            p.kind = Kind::Quick { agent: !r.text.is_empty() };
            pane.input.send(r.data.clone());
        }
        self.opened(id, r);
        Ok(id)
    }

    /// The pane of a quick prompt that runs in the popup.
    pub(super) fn running(&self) -> Option<PaneId> {
        let p = self.popup.as_ref()?;
        if matches!(p.kind, Kind::Quick { .. }) { Some(p.id) } else { p.under.as_ref().map(|u| u.id) }
    }

    /// The page of `ph view` that is open in the popup.
    fn page(&self) -> Option<PaneId> {
        self.popup.as_ref().map(|p| p.id).filter(|id| self.panes.get(id).is_some_and(|p| p.notes.is_some()))
    }

    /// What in the popup, or over the pane in front, is worth a place of its own, and is not
    /// ended by a key that makes one.
    pub(super) fn leaves(&self) -> Option<PaneId> {
        self.running().or(self.page()).or(self.front().filter(|_| self.popup.is_none()).and_then(|f| self.page_on(f)))
    }

    /// A page gets all beside the sidebar, the whole window (`full`), or goes back to its size. False if there is none in the popup.
    pub(super) fn zoom_page(&mut self, to: &str) -> bool {
        if self.page().is_none() {
            return false;
        }
        if let Some(p) = &mut self.popup {
            p.zoom = match to {
                "" => p.zoom.is_none().then_some(false),
                "on" => Some(false),
                "full" => Some(true),
                _ => None,
            };
        }
        self.relayout();
        true
    }

    /// The quick prompt's agent, or a page, leaves the popup or its pane and is an ordinary pane:
    /// beside or below the one it was over, or without `dir` in a tab of its own.
    pub(super) fn take_out(&mut self, id: PaneId, dir: Option<Dir>) {
        let Some(front) = self.front() else { return };
        let at = Some(self.under(id)).filter(|u| *u != id).unwrap_or(front);
        let Some(ti) = self.tab_of(at) else { return };
        let r = self.rects(ti).get(&at).copied().unwrap_or_default();
        if dir.is_some_and(|d| (if d == Dir::H { r.w } else { r.h }) < 4) {
            return self.say("no room", format!("C-{} c takes it to a tab of its own", self.leader));
        }
        if self.lift(id).is_none() {
            while self.popup.as_ref().is_some_and(|p| p.id != id) {
                self.close_top();
            }
            self.popup = None;
        }
        match dir {
            Some(d) => {
                self.tabs[ti].root.split(at, id, d);
                (self.tabs[ti].active, self.cur) = (id, ti);
            }
            None => {
                self.tabs.push(Tab { root: Node::Leaf(id), active: id, name: self.tab_name_of(id), zoom: None, full: false, arranged: None, hidden: false });
                self.cur = self.tabs.len() - 1;
            }
        }
        self.last = Some(front);
        self.relayout();
        self.mark_seen();
        self.focus_moved(Some(front));
    }

    /// The quick prompt is a box to type in: about 84 by 18 cells whatever the
    /// window, a little above the middle.
    pub(super) fn quick_shape(&self) -> Shape {
        self.cells(84, 18)
    }

    fn cells(&self, w: i32, h: i32) -> Shape {
        let a = self.area_all();
        let part = |want: i32, all: i32| (want * 100 / all.max(1)).clamp(1, 100);
        Shape { size: (part(w, a.w).min(94), part(h, a.h).min(94)), at: (50, 40) }
    }

    /// He attached with a window that has the shader of another ph. The line at
    /// the bottom that says so went unseen.
    pub(super) fn shader_note(&mut self) {
        if self.popup.is_none()
            && self.list.is_none()
            && self.open_popup(vec![ph(), "shader-note".into()], "", "shader", self.cells(56, 12), &[]).is_ok()
            && let Some(p) = &mut self.popup
        {
            p.kind = Kind::Note;
        }
    }

    /// What floats on top goes.
    pub(super) fn close_top(&mut self) {
        if let Some(p) = &self.popup {
            self.discard(p.id);
        }
    }

    /// Whatever floats goes, and the keys leave the sidebar.
    pub(super) fn close_popup(&mut self) {
        if self.list.take().is_some() | self.side_keys.take().is_some() {
            self.mark_seen();
        }
        while self.popup.is_some() {
            self.close_top();
        }
    }

    /// What an entry of the sidebar opened is gone and led nowhere: he is on that
    /// entry again. Asked after everything that may have closed it, since most of what
    /// can float ends by itself.
    pub(super) fn come_back(&mut self) {
        if self.popup.is_none() && self.list.is_none()
            && let Some((at, front)) = self.back.take()
            && self.side_keys.is_none() && self.front() == front && self.side_width() > 0
        {
            self.side_keys = Some(List { at, ..Default::default() });
            self.dirty = true;
        }
    }

    /// He asked from outside ph for this pane, and wants to see it: the overview
    /// goes, the keys leave the sidebar, and so does a popup of ph's own. What he
    /// runs in a popup stays, since closing it would end it, and the status line
    /// says where the pane is.
    pub(super) fn uncover(&mut self, id: PaneId) {
        if self.list.take().is_some() | self.side_keys.take().is_some() {
            self.mark_seen();
        }
        if self.popup.as_ref().is_some_and(|p| p.id != id && matches!(p.kind, Kind::Own(_) | Kind::Note)) {
            self.close_top();
        }
        if self.popup.as_ref().is_some_and(|p| p.id != id) {
            self.say("popup", "the pane you asked for is under it".into());
        }
    }

    /// Escape closes it, unless its program has a use for the key: one that
    /// drew itself a screen of its own (an editor, fzf) or that asked for keys
    /// by name (an agent). One that has ended has no use for any. A quick shell is no
    /// exception: what runs in it ends, as in any other popup. A page over a pane is one to it.
    pub(super) fn escape_closes(&self) -> bool {
        let Some(p) = self.focus().and_then(|id| self.panes.get(&id)).filter(|p| self.popup.is_some() || p.over.is_some()) else { return false };
        // In a page Escape is a key like others, also before the editor has drawn it: he may be typing already.
        if p.exit.is_empty() && p.argv.iter().any(|a| a == "--notes") {
            return false;
        }
        // Ph's own and an agent have a use for it, or will when they have started.
        if p.exit.is_empty() && self.popup.as_ref().is_some_and(|p| !matches!(p.kind, Kind::Asked | Kind::Quick { agent: false })) {
            return false;
        }
        !p.exit.is_empty() || !(p.term.alt_screen().unwrap_or(false) || p.term.kitty_flags().unwrap_or(0) > 0)
    }
}
// What the owner types and points at: the prefix and root bindings, copy
// mode's keys, the mouse, and passing the rest to the focused program.
// Not here: decoding bytes into keys (input.rs) and what a binding then does
// to panes and tabs (core.rs).
use super::Core;
use super::popup::{Kind, LIST};
use super::views::What;
use crate::state::State;
use crate::copy::{Copy, Outcome};
use crate::input::{self, Ev, KeyEv};
use crate::layout::{self, Dir, PaneId};
use crate::look;
use crate::plug;
use crate::rows;
use crate::vt::{self, Key, Mode, Mods};
use crate::clock::Instant;
use std::time::Duration;

/// Why a key does not reach a question that is open.
const ASKING: &str = "macOS has not said yet who signed the app of this window; press it again in a moment";
pub(super) const ITERM: &str = "keys in iTerm2 answer no question for now, since ph cannot tell who types there; answer it in Ghostty or in Terminal";
const NO_WINDOW: &str = "a question is answered only by keys from a window of a terminal app that ph knows, not through ph press, tmux, ssh or a program that types";

const ALONE: &str = "it is the only pane of its tab";

/// Cells a resize key moves a divider, and how long it repeats.
const RESIZE_STEP: i32 = 5;
const REPEAT_TIME: Duration = Duration::from_millis(600);
/// So many columns of the fingers' way scroll the tab row by one tab.
const TAB_TURN: i32 = 6;
/// Two clicks closer than this, on the same cell, are a double click.
pub(super) const CLICK_TIME: Duration = Duration::from_millis(400);
/// How long a selection is still shown after it was copied.
const FLASH: Duration = Duration::from_millis(look::COPY as u64);

/// What a held left button is doing.
#[derive(Clone, Copy)]
pub(super) enum Drag {
    /// Selecting in a pane from (column, screen row); `on` once it moved.
    /// `live`: the pane was live at the press and nobody scrolled it since,
    /// so it is live again at the release.
    Select { pane: PaneId, x: u16, y: u32, on: bool, live: bool },
    /// Moving the divider whose second box starts at `at`, crossing `cross`.
    Border { dir: Dir, at: i32, cross: i32, grab: i32 },
    /// What floats has the mouse (float.rs).
    Float,
    /// Moving the sidebar's edge, held this many cells right of it.
    Side { grab: i32 },
}

impl Core {
    // ---- input from the client's terminal ----

    /// Whether any of it was for us. What only went to a program changes
    /// neither the screen nor the layout until the program answers.
    pub(super) fn input_events(&mut self, evs: Vec<Ev>) -> bool {
        let mut passed = 0;
        let all = evs.len();
        // "Attach to one pane" sends everything to that pane; only C-a d
        // and C-a C-a are bound there.
        let only = self.from.and_then(|id| self.ui.iter().find(|c| c.sub.id == id)).and_then(|c| c.pane);
        for e in evs {
            // A program in front asked where the pointer is. To him that is no act: it does not
            // end C-a or a resize, and no frame nor layout is due for it.
            if let Ev::Mouse(m) = &e
                && m.hovers()
                && self.held().is_none()
            {
                if only.is_none() {
                    let was = self.hovered.take();
                    self.mouse(*m);
                    self.left(was.filter(|_| was != self.hovered));
                }
                passed += 1;
                continue;
            }
            self.note_place(); // the last one may have moved him, and one read has many
            self.note_setting();
            self.come_back(); // the last one may have closed what floated
            if only.is_none() && matches!(e, Ev::Key(_) | Ev::Paste(_)) && self.popup.as_ref().is_some_and(|p| p.kind == Kind::Note) {
                self.close_popup();
                if !matches!(&e, Ev::Key(k) if k.is(self.leader, Mods::CTRL)) {
                    continue; // C-a goes on to what it begins
                }
            }
            if only.is_none() && self.rename.is_some() && matches!(e, Ev::Key(_) | Ev::Paste(_)) {
                self.rename_key(&e);
                continue;
            }
            if self.prefix {
                self.prefix = false;
                if only.is_some() {
                    match &e {
                        Ev::Key(k) if k.is('d', Mods::empty()) => self.detach_from(),
                        Ev::Key(k) if k.is(self.leader, Mods::CTRL) => self.type_key(only, k),
                        _ => self.unhandled += 1,
                    }
                    continue;
                }
                if !self.floor_takes(&e) {
                    self.binding(&e);
                }
                continue;
            }
            if let Ev::Key(k) = &e {
                if k.is(self.leader, Mods::CTRL) {
                    self.prefix = true;
                    self.repeat = None;
                    if only.is_none() {
                        self.lend();
                    }
                    continue;
                }
                // In the sidebar j and k move again at once: only its width repeats.
                if only.is_none() && self.side_keys.is_some() && matches!(resize_dir(k), Some(b'L' | b'R')) && self.repeated(k) {
                    continue;
                }
                if only.is_none() && self.keyed().is_some() && self.list_key(&e) {
                    continue;
                }
                // Only while it is in the popup and has a folder to move: else it is
                // the program's.
                if only.is_none() && k.is('o', Mods::CTRL) && self.popup.as_ref().is_some_and(|p| matches!(p.kind, Kind::Quick { .. }) && self.panes.get(&p.id).is_some_and(|p| p.temp.is_some())) {
                    self.move_folder();
                    continue;
                }
                if only.is_none() && (self.repeated(k) || self.root_binding(k)) {
                    continue;
                }
            }
            self.repeat = None;
            if matches!(e, Ev::Paste(_)) && only.is_none() && self.keyed().is_some() {
                self.list_key(&e);
                continue;
            }
            if let Ev::Mouse(m) = e {
                if only.is_none() {
                    self.mouse(m);
                }
                continue;
            }
            if let Ev::Focus(on) = e {
                self.term_focus = on;
                if !on {
                    self.came_to = None;
                } else {
                    self.check_power();
                    self.mark_seen();
                }
                // The pane under a popup too: it is in front when that closes.
                let under = self.front().filter(|f| only.is_none() && self.focus() != Some(*f));
                for p in only.or(self.focus()).into_iter().chain(under).filter_map(|id| self.panes.get(&id)) {
                    if p.term.mode(Mode::FOCUS_EVENTS).unwrap_or(false) {
                        p.input.send(if on { b"\x1b[I".to_vec() } else { b"\x1b[O".to_vec() });
                    }
                }
                continue;
            }
            let over = only.is_none() && self.popup.is_some();
            let escape = only.is_none() && matches!(&e, Ev::Key(k) if k.key == Key::Escape && k.mods.is_empty()) && self.escape_closes();
            let c_x = match &e {
                Ev::Key(k) if k.is('x', Mods::CTRL) => &b"\x18"[..],
                Ev::Paste(text) => text,
                _ => &[],
            };
            let no_line = !self.hand && only.or(self.focus()).is_some_and(|id| self.only_theirs(id) || self.begins_a_command(id, c_x));
            let Some(p) = only.or(self.focus()).and_then(|id| self.panes.get_mut(&id)) else {
                self.unhandled += 1;
                continue;
            };
            if p.copy.is_some() {
                // Copy mode takes every key; nothing reaches the program.
                if let Ev::Key(k) = &e {
                    let mut top = p.top() as i64;
                    let was = top;
                    let Some(c) = p.copy.as_mut() else { continue };
                    match c.key(&p.term, k, &mut top, p.rows as u32) {
                        Outcome::Stay => {
                            if top != was {
                                p.show(Some(top));
                            }
                            p.follow_copy();
                        }
                        Outcome::Leave => p.copy = None,
                        Outcome::Copied(text) => {
                            // As the mouse's: it stays for a moment, if the
                            // live screen has it.
                            let text = p.copy.as_ref().map_or(String::new(), |c| p.copied(c, text));
                            p.sel = p.copy.take().map(Copy::picked);
                            self.leave = Some((p.id, Instant::now() + FLASH));
                            self.clip = Some(text.clone().into_bytes());
                            self.buffer = text;
                        }
                    }
                    if p.copy.is_none() {
                        p.show(None);
                    }
                }
                continue;
            }
            // Scrolled back: Escape only goes back to live. Anything else
            // typed goes to the program too, as in a terminal.
            let held = p.hold.is_some();
            if held && matches!(e, Ev::Key(_) | Ev::Paste(_)) {
                let back = only.is_none() && p.back().is_some() && matches!(&e, Ev::Key(k) if k.key == Key::Escape && k.mods.is_empty());
                p.show(None);
                if back {
                    continue;
                }
            }
            if escape {
                let id = p.id;
                self.discard(id);
                continue;
            }
            if !p.exit.is_empty() {
                continue; // an ended pane takes no input
            }
            if !self.hand && (p.at_prompt() || p.adds || no_line) {
                self.say("not typed", self.not_his().into());
                continue;
            }
            // fzf in a popup of ph's own knows ctrl+i only as Tab, and would type
            // what a terminal that tells them apart sends.
            let fzf = over && p.term.kitty_flags().unwrap_or(0) == 0 && self.popup.as_ref().is_some_and(|p| matches!(p.kind, Kind::Own(_)));
            let bytes = match &e {
                Ev::Key(k) if fzf && k.is('i', Mods::CTRL) => b"\t".to_vec(),
                Ev::Key(k) => input::encode_for(&p.term, k),
                Ev::Paste(text) => vt::paste(text, p.term.mode(Mode::BRACKETED_PASTE).unwrap_or(false)),
                _ => Vec::new(),
            };
            // Before anything is noted of it: an Enter that does not go in sends no line and answers nothing.
            if let Some(why) = p.no_room(&bytes) {
                self.say("not typed", why);
                continue;
            }
            // ADR-003: typing from the owner's own client may go anywhere.
            self.fx.typed();
            self.notify.seen(&p.name);
            let (id, mut enter) = (p.id, false);
            (p.quit, p.keyed) = (false, true);
            p.hand = if self.hand { Some(Instant::now()) } else { p.hand };
            if self.hand && matches!(&e, Ev::Key(k) if p.says_yes(k)) {
                p.said_yes();
            }
            p.typed = Some(Instant::now());
            let (mut first, mut waits) = (false, false);
            match e {
                Ev::Key(k) if fzf && k.is('i', Mods::CTRL) => p.input.send(bytes),
                Ev::Key(k) => {
                    if k.key == Key::Enter && k.mods.is_empty() {
                        enter = true;
                        p.entered = Some(std::time::SystemTime::now());
                    }
                    p.his_key(&k);
                    first = p.runs_again(&bytes, self.hand);
                    waits = enter && !self.hand && !p.ran.is_empty();
                    p.his(bytes);
                }
                Ev::Paste(_) => {
                    if !p.at_prompt() {
                        p.line = None;
                    }
                    first = p.runs_again(&bytes, self.hand);
                    p.his(bytes);
                }
                _ => self.unhandled += 1,
            }
            self.typed_in(id, enter, true);
            if first {
                self.save();
            }
            if waits {
                self.say("not run", self.not_his().into());
            }
            if !self.visible(id) {
                self.opened_item(id); // he is there, though his window has not said so
            }
            passed += !held as usize;
        }
        self.come_back();
        passed < all
    }

    /// Typing a tab's new name takes every key, as a search does. The name it
    /// has is only shown at first: typing starts a new one, Tab takes it to
    /// edit, and Enter keeps it. C-u is an empty name, the folder's.
    fn rename_key(&mut self, e: &Ev) {
        let Some((id, mut name)) = self.rename.take() else { return };
        let Some(ti) = self.tab_of(id) else { return }; // closed meanwhile
        match e {
            Ev::Key(k) if k.key == Key::Enter => {
                if let Some(name) = name {
                    self.rename_tab(ti, &name);
                }
                return;
            }
            Ev::Key(k) if k.key == Key::Escape => return,
            Ev::Key(k) if k.key == Key::Tab => {
                name.get_or_insert(self.name_now(id));
            }
            Ev::Key(k) => {
                let mut typed = name.clone().unwrap_or_default();
                input::edit_line(&mut typed, k);
                if name.is_some() || !typed.is_empty() || k.is('u', Mods::CTRL) {
                    name = Some(typed);
                }
            }
            Ev::Paste(b) => name.get_or_insert_default().extend(String::from_utf8_lossy(b).chars().filter(|c| !c.is_control())),
            _ => {}
        }
        self.rename = Some((id, name));
    }

    /// The name the tab of this pane has.
    pub(super) fn name_now(&self, id: PaneId) -> String {
        self.tab_of(id).map(|ti| self.tabs[ti].name.clone()).unwrap_or_default()
    }

    /// C-a K, and C-o in the popup: pick the folder that a temporary session
    /// moves to.
    fn move_folder(&mut self) {
        let about = self.running().or(self.front());
        if about.and_then(|id| self.panes.get(&id)).is_some_and(|p| p.temp.is_some()) {
            self.toggle_popup('K', "move-to", "move to a folder", self.quick_shape());
        } else {
            self.say("cannot move it", "only a temporary session has a folder of its own to move".into());
        }
    }

    /// A key as the program in `pane` (or the focused one) expects it.
    fn type_key(&mut self, pane: Option<PaneId>, k: &KeyEv) {
        let (hand, id) = (self.hand, pane.or(self.focus()));
        let no_line = !hand && id.is_some_and(|id| self.only_theirs(id) || k.is('x', Mods::CTRL) && self.begins_a_command(id, b"\x18"));
        if let Some(p) = id.and_then(|id| self.panes.get_mut(&id)).filter(|p| p.exit.is_empty() && (hand || !p.at_prompt() && !no_line)) {
            let bytes = input::encode_for(&p.term, k);
            if let Some(why) = p.no_room(&bytes) {
                return self.say("not typed", why);
            }
            p.his_key(k);
            let first = p.runs_again(&bytes, hand);
            p.his(bytes);
            if first {
                self.save();
            }
        }
    }

    fn detach_from(&mut self) {
        if let Some(id) = self.from {
            self.client_gone(id);
        }
    }

    fn log_key(&mut self, prefix: &str, k: &KeyEv) {
        let key = if k.text.is_empty() && k.cp != '\0' { k.cp.to_string() } else if k.text.is_empty() { format!("{:?}", k.key) } else { k.text.clone() };
        let e = serde_json::json!({"op": "key", "prefix": prefix, "key": key, "mods": format!("{:?}", k.mods), "from": format!("client {}", self.from.unwrap_or(0))});
        self.log(e);
    }

    fn root_binding(&mut self, k: &KeyEv) -> bool {
        let bound = self.root_binding_do(k);
        if bound {
            self.log_key("", k);
        }
        bound
    }

    /// Keys bound without the prefix: C-h/j/k/l move between panes, M-1..9
    /// pick a tab, M-0 the lead, C-Tab and C-S-Tab the next and the previous one.
    fn root_binding_do(&mut self, k: &KeyEv) -> bool {
        let dir = match k.cp {
            'h' => Some(b'L'),
            'j' => Some(b'D'),
            'k' => Some(b'U'),
            'l' => Some(b'R'),
            '\\' => Some(b'P'),
            _ => None,
        };
        if k.mods == Mods::CTRL
            && let Some(d) = dir
            && self.popup.is_none() // nothing is beside it: its program gets them
            && let Some(f) = self.focus()
        {
            // Vim or Neovim anywhere in the focused pane's foreground job
            // gets the key itself, as with vim-tmux-navigator; it moves
            // between its own splits and calls `ph move` at its edge.
            if self.panes.get(&f).is_some_and(|p| self.fg_job(p).iter().any(|(_, n)| is_vim(n))) {
                return false;
            }
            if self.move_to_side(f, d) {
                return true;
            }
            let to = if d == b'P' { self.last.filter(|l| *l != self.under(f) && self.tab_of(*l) == Some(self.cur)) } else { self.neighbour(f, d) };
            if let Some(id) = to {
                self.trail.step = true;
                self.focus_pane(id);
            } else {
                let none = match d {
                    b'L' => "no pane on the left",
                    b'R' => "no pane on the right",
                    b'U' => "no pane above",
                    b'D' => "no pane below",
                    _ => "no pane to go back to in this tab",
                };
                self.say_key("", k, none.into());
            }
            return true;
        }
        if let Some((to, by)) = tab_key(k) {
            if (to, by) == TO_LEAD {
                let _ = self.go_lead(); // it has said on the status line why not
                return true;
            }
            self.close_popup();
            self.go_tab("", k, to, by);
            return true;
        }
        false
    }

    /// A key of ph's by its name ("C-a s", "C-l"), as if he had pressed it on
    /// what was in front before the palette he picked it in.
    pub(super) fn press(&mut self, spec: &str) -> Result<(), String> {
        let unknown = || format!("no key of ph's: {spec:?}");
        let keys: Vec<KeyEv> = spec.split(' ').map(input::named_key).collect::<Option<_>>().ok_or_else(unknown)?;
        if self.popup.as_ref().is_some_and(|p| matches!(p.kind, Kind::Own('f' | '?'))) {
            self.close_top();
        }
        // The window he typed in last, or one he has not typed in yet.
        self.from = self.ui.iter().max_by_key(|c| (Some(c.sub.id) == self.typist, c.used)).map(|c| c.sub.id);
        let was = self.unhandled;
        let known = match &keys[..] {
            // `C-a` is what the prefix is called in our own list, whichever it is.
            [a, k] if a.is('a', Mods::CTRL) || a.is(self.leader, Mods::CTRL) => {
                let k = if k.is('a', Mods::CTRL) { input::named_key(&format!("C-{}", self.leader)).unwrap_or(k.clone()) } else { k.clone() };
                self.plugin_key(&k).unwrap_or_else(|| {
                    self.binding(&Ev::Key(k));
                    if self.unhandled == was { Ok(()) } else { Err(unknown()) }
                })
            }
            [k] if self.root_binding(k) => Ok(()),
            _ => Err(unknown()),
        };
        self.from = None;
        known
    }

    /// After C-a and a resize key, more resize keys within a moment resize
    /// again without the prefix, as tmux's `bind -r`.
    fn repeated(&mut self, k: &KeyEv) -> bool {
        if self.repeat.is_some_and(|t| Instant::now() < t) && resize_dir(k).is_some() {
            self.binding(&Ev::Key(k.clone()));
            return true;
        }
        false
    }

    /// To a tab by its number, or `by` so many further.
    fn go_tab(&mut self, after: &str, k: &KeyEv, to: i64, by: i64) {
        if to > self.numbered() as i64 {
            return self.say_key(after, k, format!("there is no tab {to}"));
        }
        self.switch_tab(to, by);
    }

    /// The folder the focused pane's program is in now (not where it started).
    pub(super) fn here(&self) -> String {
        self.focus().and_then(|id| self.panes.get(&id)).map(|p| self.fg_info(p).cwd).unwrap_or_default()
    }

    /// Whether that key is about the sidebar's edge, and there is one.
    fn resize_side(&mut self, d: u8) -> bool {
        let now = self.side_width();
        match d {
            b'L' if now > 0 => self.set_side_width(now - RESIZE_STEP),
            b'R' if now > 0 => self.set_side_width(now + RESIZE_STEP),
            _ => return false,
        }
        true
    }

    /// A key that has nothing to do here says so, or it looks as if it had not arrived. `after` is the prefix, or empty.
    fn say_key(&mut self, after: &str, k: &KeyEv, why: String) {
        let name = if k.text.is_empty() && k.cp != '\0' { k.cp.to_string() } else if k.text.is_empty() { format!("{:?}", k.key) } else { k.text.clone() };
        let name = if k.text == " " { "Space".into() } else { name };
        let held: String = [(Mods::CTRL, "C-"), (Mods::ALT, "M-")].iter().filter(|m| k.mods.contains(m.0)).map(|m| m.1).collect();
        self.say(rows::keyed(&format!("{after} {held}{name}"), self.leader).trim_start(), why);
    }

    /// Why what was typed last does not count as the host user's own keyboard.
    pub(super) fn not_his(&self) -> &'static str {
        let window = self.from.and_then(|id| self.ui.iter().find(|c| c.sub.id == id)).map_or(0, |c| c.window);
        if window == crate::proc::SERVER { ITERM } else if window > 0 { ASKING } else { NO_WINDOW }
    }

    /// A plugin's key: its view is there, or why not. None for a key that no plugin has.
    fn plugin_key(&mut self, k: &KeyEv) -> Option<Result<(), String>> {
        if !Mods::SHIFT.contains(k.mods) || k.text.is_empty() || rows::taken(&k.text).is_some() {
            return None;
        }
        // The files are read at each press of a key that ph has not, so a new plugin needs no restart.
        let all = plug::all(&self.dir().unwrap_or_default());
        // One without a view only has the key if no other wants it: then it says what is missing.
        let p = all.iter().find(|p| p.wants() == k.text).or_else(|| all.iter().find(|p| p.get("key") == k.text))?;
        self.log_key(&format!("C-{}", self.leader), k);
        self.back = None; // a key goes where it says
        Some(self.open_plugin(p).inspect_err(|e| self.say(&p.name, e.clone())).map_err(|e| format!("{}: {e}", p.name)))
    }

    pub(super) fn binding(&mut self, e: &Ev) {
        let Ev::Key(k) = e else {
            self.unhandled += 1;
            return;
        };
        if self.plugin_key(k).is_some() {
            return;
        }
        self.log_key(&format!("C-{}", self.leader), k);
        if !(self.popup.is_some() && k.is('x', Mods::empty())) {
            self.back = None; // a key goes where it says, but the one that closes what floats
        }
        let none = Mods::empty();
        let k: &KeyEv = k;
        // A quick prompt's agent in the popup, or a page, goes where a new pane would.
        if let Some(id) = self.leaves().filter(|_| ["s", "i", "c", "!"].contains(&k.text.as_str())) {
            (self.list, self.side_keys) = (None, None);
            return self.take_out(id, match k.text.as_str() { "s" => Some(Dir::H), "i" => Some(Dir::V), _ => None });
        }
        let again = if self.covers_all() { "off" } else { "full" };
        if k.is('z', none) && self.zoom_page("") || k.text == "Z" && self.zoom_page(again) {
            return;
        }
        // Keys that go somewhere else than the popup, which is most of them,
        // close it and act as if it had not been there.
        if ["s", "i", "c", ",", "z", "Z", "!", "{", "}", "=", "N", "n", "g", "o", "O"].contains(&k.text.as_str()) || (k.mods == none && ('1'..='9').contains(&k.cp)) {
            self.close_popup();
        }
        // In the sidebar the resize keys are about its width, the one size it has.
        if self.side_keys.is_some() && self.list.is_none() && let Some(d) = resize_dir(k) {
            self.resize_side(d);
            self.repeat = Some(Instant::now() + REPEAT_TIME);
            return;
        }
        if self.keyed().is_some() && k.is('x', none) && self.row_key('x') {
            return;
        }
        // The overview has no use for the others that are about a pane.
        if self.keyed().is_some() && !["w", "d", "f", "?", " ", "a", "S", "p", "/", "e", "m"].contains(&k.text.as_str()) {
            self.close_popup();
            return;
        }
        let f = self.focus();
        if let Some(d) = resize_dir(k) {
            if let Some(id) = f
                && let Some(ti) = self.tab_of(id)
            {
                let (want, sign) = match d {
                    b'L' => (Dir::H, -1),
                    b'R' => (Dir::H, 1),
                    b'U' => (Dir::V, -1),
                    _ => (Dir::V, 1),
                };
                let (boxes, id) = (self.tab_boxes(ti), self.under(id));
                // With no pane beside it, the edge of the sidebar is the one that can move.
                if !self.tabs[ti].root.resize(id, want, RESIZE_STEP * sign, &boxes) && !self.resize_side(d) {
                    self.say_key("C-a", k, "no edge to move there".into());
                }
                self.relayout();
            }
            self.repeat = Some(Instant::now() + REPEAT_TIME);
        } else if k.is('s', none) || k.is('i', none) || k.is('c', none) {
            let (at, dir) = match k.cp {
                's' => (f, Dir::H),
                'i' => (f, Dir::V),
                _ => (None, Dir::H),
            };
            let here = self.here();
            let opened = if k.cp != 'c' && at.is_none() { Err("there is no pane to split".into()) } else { self.open(at, dir, "", Vec::new(), &here, &[]).map(|_| ()) };
            if let Err(e) = opened {
                self.say_key("C-a", k, e);
            }
        } else if k.is('x', none) && let Some(id) = f.filter(|id| self.stays(*id)) {
            self.wont_close(id);
        } else if k.is('x', none) && let Some(id) = f {
            // Easy to press where he only means to go: what has ended is said.
            let ends = self.panes.get(&id).filter(|p| self.is_hidden(id) && self.front() == Some(id) && p.temp.is_none());
            let ends = ends.map(|p| (self.called(id), if p.state == State::Working { ", its work was cut" } else { "" }, p.agent.is_some()));
            self.discard(id);
            if let Some((name, cut, agent)) = ends {
                let find = if agent { format!(" · {} finds it again", rows::keyed("C-a f", self.leader)) } else { String::new() };
                self.say(&name, format!("has ended{cut}{find}"));
            }
        } else if k.is('b', none) {
            self.close_popup();
            if let Err(e) = self.hide_key() {
                self.say(&rows::keyed("C-a b", self.leader), e);
            }
        } else if k.text == "K" {
            self.move_folder();
        } else if k.is('d', none) {
            self.detach_from();
        } else if (k.is('[', none) || (k.key == Key::PageUp && k.mods == none)) && f.is_some() {
            // C-a [ enters copy mode where the view is; C-a PageUp also goes
            // a page up, as tmux's default `copy-mode -u`.
            if let Some(p) = f.and_then(|id| self.panes.get_mut(&id))
                && p.copy.is_none()
            {
                let top = p.top();
                p.copy = Some(Copy::enter(&p.term, top, p.hold.is_some()));
                p.show(Some(top as i64));
                let mut top = top as i64;
                if k.key == Key::PageUp
                    && let Some(c) = p.copy.as_mut()
                {
                    c.key(&p.term, k, &mut top, p.rows as u32);
                    p.show(Some(top));
                }
            }
        } else if k.is(',', none) && f.is_some() {
            self.rename = f.map(|id| (id, None));
        } else if k.is('z', none) && f.is_some() {
            // C-a z: the focused pane floats over the tab, and again back.
            let zoomed = |c: &Core| c.tabs.get(c.cur).and_then(|t| t.zoom);
            let was = zoomed(self);
            let _ = self.zoom(f.unwrap_or_default(), "");
            if zoomed(self) == was {
                self.say_key("C-a", k, ALONE.into());
            }
        } else if k.text == "Z" && f.is_some() {
            // Full screen, over the sidebar too, and also alone in its tab.
            let _ = self.zoom(f.unwrap_or_default(), again);
        } else if k.text == "!" && f.is_some() {
            // Alone in its tab it only put that last, without a word, and he: "c-a ! doesnt work" (26 December 2026).
            let alone = self.tabs.get(self.cur).is_some_and(|t| !t.hidden && matches!(t.root, layout::Node::Leaf(_)));
            let done = if alone { Err("it has a tab of its own already".into()) } else { self.move_pane(f.unwrap_or_default(), 0, Dir::H) };
            if let Err(e) = done {
                self.say(&rows::keyed("C-a !", self.leader), e);
            }
        } else if (k.text == "{" || k.text == "}") && f.is_some() {
            if let Err(e) = self.pane_on(f.unwrap_or_default(), k.text == "{") {
                self.say_key("C-a", k, e);
            }
        } else if k.text == "=" && f.is_some() {
            let said = self.arrange(self.cur, "next").map_or_else(|e| e, String::from);
            self.say("layout", said);
        } else if k.is('f', none) {
            self.toggle_popup('f', "finder", "find", LIST);
        } else if k.text == "?" {
            self.toggle_popup('?', "keys", "keys", LIST);
        } else if k.is(' ', none) {
            if self.running().is_some() {
                self.close_popup();
            } else {
                self.toggle_popup(' ', "quick", "quick prompt", self.quick_shape());
            }
        } else if k.is('w', none) {
            self.toggle_list();
        } else if k.text == "/" {
            self.search_key();
        } else if k.is('e', none) {
            self.fold_all();
        } else if k.is('a', none) {
            self.toggle_view(What::Autos, "");
        } else if k.text == "S" {
            self.toggle_view(What::Settings, "");
        } else if k.is('p', none) {
            self.toggle_popup('p', "project", "projects", LIST);
        } else if k.is('m', none) {
            self.toggle_side();
        } else if k.is('o', none) || k.text == "O" {
            self.retrace(k.text != "O");
        } else if k.is('g', none) {
            let _ = self.go_lead();
        } else if k.is(self.leader, Mods::CTRL) {
            self.type_key(None, k); // pressed twice it is the program's
        } else if k.mods == none && ('1'..='9').contains(&k.cp) {
            self.go_tab("C-a", k, k.cp as i64 - '0' as i64, 0);
        } else {
            self.unhandled += 1;
            // Escape only takes the prefix back.
            if k.key != Key::Escape {
                self.say_key("C-a", k, format!("is no key of ph · {} lists them", rows::keyed("C-a ?", self.leader)));
            }
        }
    }

    /// The pointer is no longer over this pane. Only kitty has a report for that, for a program
    /// that counts in pixels: 288, and the place in it means nothing.
    fn left(&self, id: Option<PaneId>) {
        if let Some(p) = id.and_then(|id| self.panes.get(&id)).filter(|p| p.exit.is_empty())
            && [Mode::MOUSE_ANY, Mode::MOUSE_PIXELS].iter().all(|m| p.term.mode(*m).unwrap_or(false))
        {
            p.input.send(b"\x1b[<288;0;0M".to_vec());
        }
    }

    /// A click focuses the pane (or picks the tab) under the pointer; the
    /// wheel goes to the pane under the pointer, not the focused one. A pane
    /// gets mouse events only if its program asked for them.
    /// `links`: a press on a link to a file is held, and may turn out to be a click on it.
    pub(super) fn point(&mut self, m: input::MouseEv, links: bool) {
        let (wheel, motion) = (m.b & 64 != 0, m.b & 32 != 0);
        let click = m.press && !wheel && !motion;
        let left = m.b & 3 == 0 && !wheel;
        if click {
            self.end_flash();
        }
        // A drag that started on a divider or in a pane follows the
        // pointer wherever it goes until the button comes up.
        if let Some(d) = self.drag {
            if motion && left {
                self.drag_to(d, m);
                return;
            }
            if !m.press {
                self.drag = None;
                if let Drag::Float = d {
                    self.float_mouse("dropped", &m);
                }
                self.drag_end(d);
                return;
            }
        }
        if click && self.press_float(&m) {
            return;
        }
        if wheel && m.y < self.area().y && self.list.is_none() && self.popup.is_none() {
            self.turn_row(m.b);
            return;
        }
        // The sidebar's edge is its line and that of the pane beside it, as between
        // two panes, but not under something that floats there.
        let edge = self.area().x;
        if click && left && edge > 0 && self.covers().is_none() && self.list.is_none() && self.area().y <= m.y && m.y < self.area().y + self.area().h && (m.x == edge - 1 || (m.x == edge && self.zoomed().is_none())) {
            self.drag = Some(Drag::Side { grab: m.x - edge });
            return;
        }
        // A click outside the popup closes it, and one on a tab goes there
        // too. Nothing else that is done outside of it does anything.
        if self.list_mouse(&m, click, wheel) {
            return;
        }
        let listed = self.list.is_some();
        // A click on a link that brings him to its pane does only that.
        let mut here = self.side_keys.is_none();
        if click {
            self.side_keys = None; // to a pane or a tab
        }
        if listed {
            if !click {
                return;
            }
            self.back = None;
            self.close_popup();
        }
        let area = self.area();
        let over = self.popup_box().or(self.zoomed());
        let mut closed = listed;
        if over.is_some_and(|(_, b)| !b.has(m.x, m.y)) {
            if !click {
                return;
            }
            if self.popup.is_some() {
                self.back = None;
                self.close_top();
                closed = true;
            } else if area.has(m.x, m.y) {
                // Beside a zoomed pane: it goes back to its place.
                self.tabs[self.cur].zoom = None;
                self.relayout();
                return;
            }
        }
        if m.y < area.y {
            if click && m.x < self.logo {
                let _ = self.go_lead();
            } else if click && let Some(i) = self.tab_spans.iter().position(|(a, b)| m.x >= *a && m.x < *b) {
                // One out of the row has the columns of the mark at its side, which goes a page that way.
                self.row.rolled = !(self.row.first..self.row.end).contains(&i);
                if i < self.row.first {
                    (self.row.last, self.row.first) = (Some(self.row.first - 1), 0);
                } else if i >= self.row.end {
                    self.row.first = self.row.end;
                } else {
                    self.switch_tab(i as i64 + 1, 0);
                    self.pressed = Some(crate::fx::Press::Tab(i));
                }
            }
            return;
        }
        if self.tabs.get(self.cur).is_none() || closed {
            return;
        }
        let Some((id, bx)) = over.or_else(|| self.boxes(self.cur).into_iter().find(|(_, b)| b.has(m.x, m.y))) else { return };
        // A press on a border between two panes grabs the divider, as tmux
        // does with the mouse on, whatever the program asked for.
        if click && left && over.is_none() {
            let edge = if m.x == bx.x && bx.x > area.x {
                Some((Dir::H, m.x, m.y))
            } else if m.x == bx.x + bx.w - 1 && m.x + 1 < area.x + area.w {
                Some((Dir::H, m.x + 1, m.y))
            } else if m.y == bx.y && bx.y > area.y {
                Some((Dir::V, m.y, m.x))
            } else if m.y == bx.y + bx.h - 1 && m.y + 1 < area.y + area.h {
                Some((Dir::V, m.y + 1, m.x))
            } else {
                None
            };
            if let Some((dir, at, cross)) = edge {
                let grab = if dir == Dir::H { m.x } else { m.y };
                self.drag = Some(Drag::Border { dir, at, cross, grab });
                return;
            }
        }
        if click && Some(id) != self.focus() {
            here = false;
            self.focus_pane(id);
        }
        let r = layout::inner(bx, self.pad());
        if r.w < 1 || r.h < 1 {
            return; // squeezed to nothing by a small window: no cell to point at
        }
        let inside = m.x >= r.x && m.y >= r.y && m.x < r.x + r.w && m.y < r.y + r.h;
        if links && click && m.b == 0 && inside && self.hold(m, id, (m.x - r.x) as u16, (m.y - r.y) as u16, here) {
            return;
        }
        // A left press in a pane whose program did not ask for the mouse:
        // one starts a selection if it drags, two select a word and three a
        // row, copied at once, as tmux's.
        let tracking = self.panes.get(&id).is_some_and(|p| p.term.mouse_tracking().unwrap_or(false));
        if click && left && !tracking && inside {
            let now = Instant::now();
            let again = self.clicks.0.is_some_and(|t| now - t < CLICK_TIME) && (self.clicks.1, self.clicks.2) == (m.x, m.y);
            let n = if again { (self.clicks.3 % 3) + 1 } else { 1 };
            self.clicks = (Some(now), m.x, m.y, n);
            let Some(p) = self.panes.get_mut(&id) else { return };
            let (x, y) = ((m.x - r.x) as u16, p.top() + (m.y - r.y) as u32);
            if n == 1 {
                self.drag = Some(Drag::Select { pane: id, x, y, on: false, live: p.hold.is_none() });
                return;
            }
            let mut c = Copy::mouse(&p.term, p.top(), x, y);
            c.select_word(x, y, n == 3, &p.term);
            p.sel = Some(c);
            self.copy_selection(id);
            return;
        }
        let Some(p) = self.panes.get_mut(&id) else { return };
        // A swipe that is not quite straight mixes sideways reports (66, 67)
        // in. Only a program that asked for the mouse has a use for them.
        let asked = p.term.mouse_tracking().unwrap_or(false);
        if wheel && !asked && m.b & 2 != 0 {
            return;
        }
        // The wheel over a program that did not ask for the mouse scrolls
        // the pane's history, a row a report: Ghostty has already turned the
        // fingers' movement (or a notch) into rows, one report for each.
        if wheel && !asked && !p.term.alt_screen().unwrap_or(false) {
            let d = if m.b & 1 == 0 { -1 } else { 1 };
            let top = p.top() as i64 + d;
            p.show(Some(top));
            let top = p.top();
            if let Some(c) = p.copy.as_mut() {
                c.clamp_rows(top, top + p.rows as u32 - 1, &p.term);
            }
            if let Some(Drag::Select { live, .. }) = &mut self.drag {
                *live = false;
            }
            return;
        }
        let hand = self.hand;
        let no_line = !hand && self.only_theirs(id);
        let Some(p) = self.panes.get_mut(&id).filter(|p| p.exit.is_empty() && (hand || !p.at_prompt() && !no_line)) else { return };
        // A click, and not that the pointer passes over it.
        if hand && !motion && !wheel {
            p.hand = Some(Instant::now());
        }
        let t = &p.term;
        if t.mouse_tracking().unwrap_or(false) {
            let any = t.mode(Mode::MOUSE_ANY).unwrap_or(false);
            if motion && !(any || !m.hovers() && t.mode(Mode::MOUSE_BUTTON).unwrap_or(false)) {
                return; // it was another pane that asked for the moves with no button down
            }
            if m.hovers() {
                if !inside {
                    return; // on its border it has left
                }
                self.hovered = Some(id);
            }
            let (x, y) = ((m.x - r.x).clamp(0, r.w - 1), (m.y - r.y).clamp(0, r.h - 1));
            let cell = (self.facts.cell_w as i32, self.facts.cell_h as i32);
            if cell.0 > 0 && cell.1 > 0 && t.mode(Mode::MOUSE_PIXELS).unwrap_or(false) {
                // The middle of the cell, where the terminal says no more.
                let px = m.px.unwrap_or((m.x * cell.0 + cell.0 / 2, m.y * cell.1 + cell.1 / 2));
                let at = |v: i32, from: i32, n: i32, c: i32| (v - from * c).clamp(0, n * c - 1);
                let (x, y) = (at(px.0, r.x, r.w, cell.0), at(px.1, r.y, r.h, cell.1));
                p.input.send(format!("\x1b[<{};{x};{y}{}", m.b, if m.press { 'M' } else { 'm' }).into_bytes());
                return;
            }
            p.input.send(mouse_bytes(t.mode(Mode::MOUSE_SGR).unwrap_or(false), m.b, x, y, m.press));
        } else if wheel && t.alt_screen().unwrap_or(false) && t.mode(Mode::ALT_SCROLL).unwrap_or(false) {
            let key = if m.b & 1 == 0 { Key::ArrowUp } else { Key::ArrowDown };
            let k = input::KeyEv { key, mods: Mods::empty(), text: String::new(), cp: '\0' };
            p.input.send(input::encode_for(t, &k));
        }
    }

    /// The pointer moved with the button held.
    /// The wheel over the tab row scrolls it and leaves the tab in front, as a browser's.
    /// Ghostty sends a report for each column the fingers go sideways and for each row
    /// they go up or down, which is two columns, and three for a notch of a wheel.
    fn turn_row(&mut self, b: u32) {
        let d: i32 = if b & 2 != 0 { 1 } else { 2 } * if b & 1 == 0 { -1 } else { 1 };
        // Back the other way it answers at once, without what was left, and what glides stops.
        if self.row.back != (d < 0) {
            self.row.back = d < 0;
            (self.row.turned, self.row.rolled) = (0, false);
            self.fx.hold_row();
        }
        self.row.turned += d;
        let tabs = self.row.turned / TAB_TURN;
        self.row.turned %= TAB_TURN;
        self.row.first = self.row.first.saturating_add_signed(tabs as isize);
        self.row.rolled |= tabs != 0;
    }

    fn drag_to(&mut self, d: Drag, m: input::MouseEv) {
        match d {
            Drag::Side { grab } => self.set_side_width(m.x - grab),
            Drag::Float => self.float_mouse("moved", &m),
            Drag::Border { dir, at, cross, grab } => {
                let area = self.area();
                let Some(t) = self.tabs.get_mut(self.cur) else { return };
                let to = at + if dir == Dir::H { m.x } else { m.y } - grab;
                if let Some(now) = t.root.drag(area, dir, at, cross, to) {
                    self.drag = Some(Drag::Border { dir, at: now, cross, grab: grab + now - at });
                    self.relayout();
                }
            }
            Drag::Select { pane, x, y, on, mut live } => {
                let over = self.popup_box().filter(|o| o.0 == pane).map(|o| o.1);
                let Some(r) = over.or_else(|| self.tabs.get(self.cur).and_then(|_| self.boxes(self.cur).get(&pane).copied())).map(|b| layout::inner(b, self.pad())).filter(|r| r.w > 0 && r.h > 0) else { return };
                let Some(p) = self.panes.get_mut(&pane) else { return };
                if !on {
                    // The first move starts the selection at the press. The
                    // view is held while the button is down, so output does
                    // not move the text under the pointer.
                    let top = p.top();
                    p.sel = Some(Copy::mouse(&p.term, top, x, y));
                    p.show(Some(top as i64));
                    self.clicks.0 = None; // a press after a drag is a new first click
                }
                // Past the top or bottom edge the view scrolls a row a move.
                let top = p.top() as i64;
                let dy = if m.y < r.y { -1 } else if m.y >= r.y + r.h { 1 } else { 0 };
                if dy != 0 {
                    p.show(Some(top + dy));
                    live = false;
                }
                self.drag = Some(Drag::Select { pane, x, y, on: true, live });
                let top = p.top();
                let row = top + (m.y - r.y).clamp(0, r.h - 1) as u32;
                let col = (m.x - r.x).clamp(0, r.w - 1) as u16;
                if let Some(c) = p.sel.as_mut() {
                    c.move_to(col, row, &p.term);
                }
            }
        }
    }

    /// The button came up: the selection is copied. A pane that was live is
    /// live again; one that was scrolled back stays where it is.
    fn drag_end(&mut self, d: Drag) {
        let Drag::Select { pane, on: true, live, .. } = d else { return };
        self.copy_selection(pane);
        if let Some(p) = self.panes.get_mut(&pane).filter(|_| live) {
            p.show(None);
        }
    }

    /// Stop painting the selection that was copied last.
    pub(super) fn end_flash(&mut self) {
        let Some(p) = self.leave.take().and_then(|(id, _)| self.panes.get_mut(&id)) else { return };
        p.sel = None;
        if p.hold.is_some() {
            p.show(Some(p.top() as i64)); // live, if it was scrolled to the bottom meanwhile
        }
        self.dirty = true;
    }

    /// Copy what the mouse selected in a pane, and leave it painted for a
    /// moment so the owner sees what he got.
    fn copy_selection(&mut self, id: PaneId) {
        let Some(p) = self.panes.get(&id) else { return };
        let Some(c) = &p.sel else { return };
        let text = p.copied(c, c.text(&p.term));
        self.clip = Some(text.clone().into_bytes());
        self.buffer = text;
        self.leave = Some((id, Instant::now() + FLASH));
    }
}

/// Vim or Neovim, by process name.
fn is_vim(name: &str) -> bool {
    matches!(name, "vi" | "vim" | "nvim" | "view" | "vimdiff" | "nvimdiff" | "gvim")
}

/// What `tab_key` says for the lead, whose tab has no number.
const TO_LEAD: (i64, i64) = (0, 0);

/// A key that goes to another tab without the prefix: to which, or how many further. Only
/// a terminal with kitty keys tells C-Tab from Tab.
pub(super) fn tab_key(k: &KeyEv) -> Option<(i64, i64)> {
    match k.key {
        _ if k.mods == Mods::ALT && k.cp.is_ascii_digit() => Some((k.cp as i64 - '0' as i64, 0)),
        Key::Tab if k.mods == Mods::CTRL => Some((0, 1)),
        Key::Tab if k.mods == Mods::CTRL | Mods::SHIFT => Some((0, -1)),
        _ => None,
    }
}

/// A resize key after the prefix: arrows or h/j/k/l, as L R U D.
fn resize_dir(k: &KeyEv) -> Option<u8> {
    if !k.mods.is_empty() {
        return None;
    }
    match (k.key, k.cp) {
        (Key::ArrowLeft, _) | (_, 'h') => Some(b'L'),
        (Key::ArrowRight, _) | (_, 'l') => Some(b'R'),
        (Key::ArrowUp, _) | (_, 'k') => Some(b'U'),
        (Key::ArrowDown, _) | (_, 'j') => Some(b'D'),
        _ => None,
    }
}

/// A mouse event for a program: SGR if it asked for it, else the old X10
/// form (which cannot carry a cell past 223).
fn mouse_bytes(sgr: bool, b: u32, x: i32, y: i32, press: bool) -> Vec<u8> {
    if sgr {
        return format!("\x1b[<{};{};{}{}", b, x + 1, y + 1, if press { 'M' } else { 'm' }).into_bytes();
    }
    let b = if press { b } else { (b & !3) | 3 };
    let c = |v: i32| (32 + v + 1).clamp(33, 255) as u8;
    vec![0x1b, b'[', b'M', (32 + b).min(255) as u8, c(x), c(y)]
}

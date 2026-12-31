// A click on a link to a file, which opens the file in the reader beside the pane, or to a folder, which opens it in Neovim there, and on
// the ID of a card in the phantom's pane, which opens that card on the Phactory Floor.
// Not here: how a link gets into the frame (draw.rs), what the mouse does else
// (keys.rs), and what shows which kind of file (view.rs).
use super::keys::CLICK_TIME;
use super::{Core, Msg};
use crate::clock::Instant;
use crate::draw;
use crate::input::MouseEv;
use crate::layout::{Dir, PaneId};
use crate::{proc, view};
use crate::vt::{Coordinate, Point};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::SystemTime;

/// Where a link leads. A folder is a `File` too.
enum To {
    File { folder: String, file: PathBuf, line: u32 },
    Card(String),
}

/// The IDs of the cards that the Floor can open, and when its file with them was written.
#[derive(Default)]
pub(super) struct Cards {
    all: Rc<BTreeSet<String>>,
    at: Option<SystemTime>,
}

/// A press on a link, kept from the program until it is known whether it is a click.
pub(super) struct Held {
    press: MouseEv,
    pane: PaneId,
    to: To,
    /// Not if the press brought him to the pane: then a click does only that.
    opens: bool,
}

impl Core {
    /// What the mouse did. A press that is held is over with what comes next: let go on its
    /// cell it was a click. With anything else it goes where it would have gone, and that after it.
    pub(super) fn mouse(&mut self, m: MouseEv) {
        // The second of two quick clicks on a cell is no second page, and leaves the first one its keys.
        if m.b & !32 == 0 && self.opened_file.is_some_and(|(t, at)| t.elapsed() < CLICK_TIME && at == (m.x, m.y)) {
            return;
        }
        if let Some(h) = self.held.take() {
            let left = m.b & !32 == 0 && (m.x, m.y) == (h.press.x, h.press.y);
            if left && !m.press {
                match h {
                    Held { opens: false, .. } => {}
                    Held { to: To::Card(id), .. } => self.open_card(&id),
                    Held { press, pane, to: To::File { folder, file, line }, .. } => self.open_file((press.x, press.y), pane, &folder, &file, line),
                }
                return;
            }
            if left && m.b == 32 {
                self.held = Some(h);
                return;
            }
            self.point(h.press, false);
        }
        self.point(m, true);
    }

    /// The IDs of the cards that stand on the Floor, for the pane of the phantom: there each is a link (`draw::card_links`). The Floor
    /// writes them into a file whenever they change. Without a Floor there are none.
    pub(super) fn see_to_cards(&mut self) {
        let Some(lead) = self.lead() else { return };
        let file = self.dir().filter(|_| self.board_answers()).map(|d| format!("{d}/phantom/board/.ids"));
        let at = file.as_ref().and_then(|f| std::fs::metadata(f).ok()?.modified().ok());
        if at != self.cards.at {
            let text = file.filter(|_| at.is_some()).and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
            self.cards = Cards { all: Rc::new(text.lines().filter(|l| l.len() == draw::ID && l.bytes().all(|b| b.is_ascii_alphanumeric())).map(String::from).collect()), at };
        }
        if let Some(p) = self.panes.get_mut(&lead).filter(|p| !Rc::ptr_eq(&p.cards, &self.cards.all)) {
            (p.cards, p.drawn) = (self.cards.all.clone(), None); // what stands there already may have become a link
        }
    }

    /// The Floor finds the ID in a file, whole or not at all, and opens the card, once a comment that is typed there has ended.
    fn open_card(&mut self, id: &str) {
        let (Some(dir), Some(floor)) = (self.dir().map(|d| format!("{d}/phantom/board")), self.panel()) else {
            return self.say("not opened", "the Phactory Floor is not there".into());
        };
        let new = format!("{dir}/.open.new");
        match std::fs::write(&new, id).and_then(|()| std::fs::rename(&new, format!("{dir}/.open"))) {
            Ok(()) => self.focus_pane(floor),
            Err(e) => self.say("not opened", e.to_string()),
        }
    }

    /// Hold a press on this cell of a pane, if a link there leads to a file or a card.
    pub(super) fn hold(&mut self, press: MouseEv, pane: PaneId, x: u16, row: u16, opens: bool) -> bool {
        let Some(p) = self.panes.get(&pane) else { return false };
        let mut uri = Vec::new();
        if let Ok(r) = p.term.grid_ref(Point::Screen(Coordinate { x, y: p.top() + row as u32 })) {
            r.uri(&mut uri);
        }
        let to = if uri.is_empty() {
            // One that the program did not print is ph's own.
            let link = p.drawn.as_ref().and_then(|d| d.cells.get(row as usize)?.get(x as usize)?.link.clone());
            link.and_then(|l| Some(To::Card(l.split_once(draw::CARD)?.1.into())))
        } else {
            let folder = self.fg_info(p).cwd;
            // Without Neovim a folder stays the terminal's to open.
            let can = |file: &Path| !file.is_dir() || view::have("nvim").is_some();
            file_of(&uri, &folder).filter(|(file, _)| can(file)).map(|(file, line)| To::File { folder, file, line })
        };
        self.held = to.map(|to| Held { press, pane, to, opens });
        self.held.is_some()
    }

    /// `ph view` does it, as it would from the pane, in a process of its own: it asks this thread.
    fn open_file(&mut self, at: (i32, i32), pane: PaneId, folder: &str, file: &Path, line: u32) {
        self.opened_file = Some((Instant::now(), at));
        if file.is_dir() {
            // From inside of it, with a dot: a folder's name can look like an option.
            let beside = if self.tab_of(pane).is_some() { Some(pane) } else { self.front() }; // a popup is in no tab
            let done = self.open(beside, Dir::H, "", vec!["nvim".into(), ".".into()], &file.to_string_lossy(), &[]);
            return done.map_or_else(|e| self.say("not opened", e), |_| ());
        }
        let (Some(p), Ok(ph), Some(dir)) = (self.panes.get(&pane), std::env::current_exe(), self.dir()) else { return };
        let mut cmd = Command::new(ph);
        cmd.args(["view", "--split", "--line", &line.to_string()]).arg(file).stdin(Stdio::null());
        cmd.env("PH_DIR", dir).env("PH_SOCK", &self.cfg.sock_path).env("PH_PANE", &p.name).env("PH_CLICK", "1").env_remove("PH_PLUGIN");
        if Path::new(folder).is_dir() {
            cmd.current_dir(folder);
        }
        let child = cmd.stdout(Stdio::null()).stderr(Stdio::piped()).spawn();
        if let Ok(c) = &child {
            self.pages.retain(|p| proc::start_time(p.0).is_some());
            self.pages.push((c.id() as i32, pane));
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let why = match child.and_then(|c| c.wait_with_output()) {
                Ok(o) if o.status.success() => return,
                Ok(o) => String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or_default().to_string(),
                Err(e) => e.to_string(),
            };
            let _ = tx.send(Msg::Say("not opened", why));
        });
    }
}

/// The file or the folder on this Mac that a link leads to, and the line it names, or 0. A path that is no
/// `file:` address is one from the folder of the pane's program. A link for VS Code leads to the same as one to its file.
fn file_of(uri: &[u8], folder: &str) -> Option<(PathBuf, u32)> {
    let uri = std::str::from_utf8(uri).ok()?;
    let code = uri.strip_prefix("vscode://file").map(|p| format!("file:{}", p.split('?').next().unwrap_or(p)));
    let uri = code.as_deref().unwrap_or(uri);
    let path = match uri.strip_prefix("file:") {
        Some(p) => match p.strip_prefix("//") {
            Some(p) => p.strip_prefix("localhost").unwrap_or(p),
            None => p,
        },
        None if uri.contains("://") => return None,
        None => uri,
    };
    // What is left of an address with a host begins with that.
    if path.is_empty() || uri.starts_with("file:") && !path.starts_with('/') {
        return None;
    }
    let at = |path: &str| {
        let name = decoded(path);
        let file = Path::new(folder).join(OsStr::from_bytes(&name));
        (!name.iter().any(u8::is_ascii_control)).then_some(file)
    };
    let is = |path: &str| at(path).filter(|f| f.is_file());
    // The whole of it first: a name may end in what looks like a line.
    at(path).filter(|f| f.is_file() || f.is_dir()).map(|f| (f, 0)).or_else(|| {
        let cut = |path: &str| {
            let (path, n) = path.rsplit_once('#').or_else(|| path.rsplit_once(':'))?;
            Some((path.to_string(), n.trim_start_matches('L').parse::<u32>().ok()?))
        };
        let (path, line) = cut(path)?;
        // With a column behind the line.
        is(&path).map(|f| (f, line)).or_else(|| cut(&path).and_then(|(path, line)| Some((is(&path)?, line))))
    })
}

/// `%20` and the like as the bytes they stand for.
fn decoded(path: &str) -> Vec<u8> {
    let (mut rest, mut out) = (path.as_bytes(), Vec::new());
    while let [c, after @ ..] = rest {
        let hex = |i: usize| after.get(i).and_then(|c| (*c as char).to_digit(16));
        let byte = hex(0).zip(hex(1)).filter(|_| *c == b'%').map(|(h, l)| (h * 16 + l) as u8);
        out.push(byte.unwrap_or(*c));
        rest = if byte.is_some() { &after[2..] } else { after };
    }
    out
}

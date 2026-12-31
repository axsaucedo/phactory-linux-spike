// Layout: each tab is a binary tree of splits whose leaves are pane ids.
// Row 0 of the window is the tab bar and the last row the status line. The
// rows between are cut into one box per pane, and every box has a border on
// all four sides, so a pane's terminal is its box less one cell each side
// (protocol.md section 8). `pad` (ph set) puts blank cells inside them: from
// 1 a row under a pane's title and a column inside its left and right line; at
// 2 a row above its bottom line too.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type PaneId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dir {
    H, // a left of b
    V, // a above b
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Node {
    Leaf(PaneId),
    Split { dir: Dir, ratio: f64, a: Box<Node>, b: Box<Node> },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Two shares of the window in percent, `80x60`, or `or` for an empty text.
pub fn shares(s: &str, or: (i32, i32), least: i32) -> Result<(i32, i32), String> {
    if s.is_empty() {
        return Ok(or);
    }
    let of = |n: &str| n.trim().parse().ok().filter(|n| (least..=100).contains(n));
    let both = s.replace('%', "").split_once(['x', ',']).and_then(|(a, b)| Some((of(a)?, of(b)?)));
    both.ok_or(format!("{s:?} is not two shares of the window in percent, like 80x60"))
}

impl Node {
    pub fn leaves(&self, out: &mut Vec<PaneId>) {
        match self {
            Node::Leaf(p) => out.push(*p),
            Node::Split { a, b, .. } => {
                a.leaves(out);
                b.leaves(out);
            }
        }
    }

    pub fn first(&self) -> PaneId {
        match self {
            Node::Leaf(p) => *p,
            Node::Split { a, .. } => a.first(),
        }
    }

    pub fn contains(&self, id: PaneId) -> bool {
        match self {
            Node::Leaf(p) => *p == id,
            Node::Split { a, b, .. } => a.contains(id) || b.contains(id),
        }
    }

    /// The two panes change places. The tree and its sizes stay, so each takes the
    /// other's box.
    pub fn swap(&mut self, x: PaneId, y: PaneId) {
        match self {
            Node::Leaf(p) if *p == x => *p = y,
            Node::Leaf(p) if *p == y => *p = x,
            Node::Leaf(_) => {}
            Node::Split { a, b, .. } => {
                a.swap(x, y);
                b.swap(x, y);
            }
        }
    }

    /// Replace leaf `at` by a split of it and `new` (new goes right or below).
    pub fn split(&mut self, at: PaneId, new: PaneId, dir: Dir) -> bool {
        match self {
            Node::Leaf(p) if *p == at => {
                *self = Node::Split { dir, ratio: 0.5, a: Box::new(Node::Leaf(at)), b: Box::new(Node::Leaf(new)) };
                true
            }
            Node::Leaf(_) => false,
            Node::Split { a, b, .. } => a.split(at, new, dir) || b.split(at, new, dir),
        }
    }

    /// Remove leaf `id`; its sibling takes the parent's place. Returns the
    /// first leaf of the node that took its place, or None if `id` is not here.
    /// The caller handles the case where the whole tree is the leaf.
    pub fn remove(&mut self, id: PaneId) -> Option<PaneId> {
        let Node::Split { a, b, .. } = self else { return None };
        let keep = if matches!(**a, Node::Leaf(p) if p == id) {
            Some(std::mem::replace(&mut **b, Node::Leaf(0)))
        } else if matches!(**b, Node::Leaf(p) if p == id) {
            Some(std::mem::replace(&mut **a, Node::Leaf(0)))
        } else {
            None
        };
        if let Some(k) = keep {
            *self = k;
            return Some(self.first());
        }
        let Node::Split { a, b, .. } = self else { return None };
        a.remove(id).or_else(|| b.remove(id))
    }

    /// Boxes, border included, of every leaf inside `r`.
    fn boxes(&self, r: Rect, out: &mut BTreeMap<PaneId, Rect>) {
        match self {
            Node::Leaf(p) => {
                out.insert(*p, r);
            }
            Node::Split { dir: Dir::H, ratio, a, b } => {
                let aw = ((r.w as f64) * ratio).round() as i32;
                let aw = aw.min(r.w - MIN_BOX).max(MIN_BOX.min(r.w / 2));
                a.boxes(Rect { w: aw, ..r }, out);
                b.boxes(Rect { x: r.x + aw, w: r.w - aw, ..r }, out);
            }
            Node::Split { dir: Dir::V, ratio, a, b } => {
                let ah = ((r.h as f64) * ratio).round() as i32;
                let ah = ah.min(r.h - MIN_BOX).max(MIN_BOX.min(r.h / 2));
                a.boxes(Rect { h: ah, ..r }, out);
                b.boxes(Rect { y: r.y + ah, h: r.h - ah, ..r }, out);
            }
        }
    }

    /// Move the nearest divider above leaf `id` that splits in direction `want`
    /// by `cells` (positive: right or down). The step is relative to the span
    /// of that split, taken from the current boxes.
    pub fn resize(&mut self, id: PaneId, want: Dir, cells: i32, boxes: &BTreeMap<PaneId, Rect>) -> bool {
        let Node::Split { dir, ratio, a, b } = self else { return false };
        let in_a = a.contains(id);
        if !in_a && !b.contains(id) {
            return false;
        }
        let child = if in_a { a.as_mut() } else { b.as_mut() };
        if child.resize(id, want, cells, boxes) {
            return true; // a deeper split took it
        }
        if *dir != want {
            return false;
        }
        let mut ids = Vec::new();
        a.leaves(&mut ids);
        b.leaves(&mut ids);
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for r in ids.iter().filter_map(|p| boxes.get(p)) {
            if want == Dir::H {
                lo = lo.min(r.x);
                hi = hi.max(r.x + r.w);
            } else {
                lo = lo.min(r.y);
                hi = hi.max(r.y + r.h);
            }
        }
        let span = (hi - lo).max(1) as f64;
        *ratio = (*ratio + cells as f64 / span).clamp(0.1, 0.9);
        true
    }
}

impl Node {
    /// Move the divider of direction `dir` that starts its second box at
    /// `at` and crosses `cross` (a row for side-by-side boxes, a column for
    /// stacked ones) so the second box starts at `to`, as the mouse drags it.
    /// Returns where it ended up, after the limits on box sizes.
    pub fn drag(&mut self, r: Rect, dir: Dir, at: i32, cross: i32, to: i32) -> Option<i32> {
        let Node::Split { dir: d, ratio, a, b } = self else { return None };
        let (start, len, c0, c1) = if *d == Dir::H { (r.x, r.w, r.y, r.y + r.h) } else { (r.y, r.h, r.x, r.x + r.w) };
        let cut = |ratio: f64| {
            let n = ((len as f64) * ratio).round() as i32;
            n.min(len - MIN_BOX).max(MIN_BOX.min(len / 2))
        };
        let n = cut(*ratio);
        if *d == dir && start + n == at && (c0..c1).contains(&cross) {
            *ratio = (((to - start) as f64) / len as f64).clamp(0.1, 0.9);
            return Some(start + cut(*ratio));
        }
        let (ra, rb) = if *d == Dir::H { (Rect { w: n, ..r }, Rect { x: r.x + n, w: r.w - n, ..r }) } else { (Rect { h: n, ..r }, Rect { y: r.y + n, h: r.h - n, ..r }) };
        a.drag(ra, dir, at, cross, to).or_else(|| b.drag(rb, dir, at, cross, to))
    }
}

/// The arrangements of a tab's panes in the order they go round, tmux's five, and at the
/// end the one he made himself.
pub const ARRANGED: [&str; 6] = ["columns", "rows", "main-left", "main-top", "tiled", "own"];
/// What the large pane has of the tab.
const MAIN: f64 = 0.6;
/// No arrangement gives a pane a smaller box than this.
const USABLE: (i32, i32) = (12, 4);

/// Equal parts, side by side or one above the other.
fn even(dir: Dir, mut parts: Vec<Node>) -> Node {
    let n = parts.len();
    let first = parts.remove(0);
    if n == 1 { first } else { Node::Split { dir, ratio: 1.0 / n as f64, a: Box::new(first), b: Box::new(even(dir, parts)) } }
}

/// The panes in one of the first five, `main` the large one of those that have one. None if
/// one of them would be too small to use in `r`.
pub fn arranged(how: usize, ids: &[PaneId], main: PaneId, r: Rect) -> Option<Node> {
    let leaves = |ids: &[PaneId]| ids.iter().map(|id| Node::Leaf(*id)).collect::<Vec<_>>();
    let large = |dir, rest_dir| {
        let rest: Vec<PaneId> = ids.iter().copied().filter(|id| *id != main).collect();
        Node::Split { dir, ratio: MAIN, a: Box::new(Node::Leaf(main)), b: Box::new(even(rest_dir, leaves(&rest))) }
    };
    let root = match how {
        0 => even(Dir::H, leaves(ids)),
        1 => even(Dir::V, leaves(ids)),
        2 => large(Dir::H, Dir::V),
        3 => large(Dir::V, Dir::H),
        // As many columns as rows, or one more: a window is wider than high. The last row shares its width.
        _ => even(Dir::V, ids.chunks((ids.len() as f64).sqrt().ceil() as usize).map(|c| even(Dir::H, leaves(c))).collect()),
    };
    tab_boxes(&root, r).values().all(|b| b.w >= USABLE.0 && b.h >= USABLE.1).then_some(root)
}

/// The smallest box: a border around one cell.
const MIN_BOX: i32 = 3;

/// Where the panes go in a window of `cols` x `rows`: below the tab bar,
/// above the status line, and right of the `side` columns of the sidebar.
pub fn area(cols: u16, rows: u16, side: i32) -> Rect {
    Rect { x: side, y: 1, w: cols as i32 - side, h: rows as i32 - 2 }
}

/// Boxes, border included, of every pane in a tab that has `area`.
pub fn tab_boxes(root: &Node, area: Rect) -> BTreeMap<PaneId, Rect> {
    let mut out = BTreeMap::new();
    root.boxes(area, &mut out);
    out
}

/// The terminal of every pane in a tab: its box less the border and padding.
pub fn tab_rects(root: &Node, area: Rect, pad: usize) -> BTreeMap<PaneId, Rect> {
    tab_boxes(root, area).into_iter().map(|(p, b)| (p, inner(b, pad))).collect()
}

/// A box less its border and padding. A small box keeps its cells for the
/// program; the shader has the same two limits (`textOf`). A window too small
/// for its panes can leave a box with no room inside; that is no cells, never
/// a negative size.
pub fn inner(b: Rect, pad: usize) -> Rect {
    let blank = |least: usize, room: bool| 1 + (pad >= least && room) as i32;
    let (side, top, bottom) = (blank(1, b.w >= 20), blank(1, b.h >= 8), blank(2, b.h >= 8));
    Rect { x: b.x + side, y: b.y + top, w: (b.w - 2 * side).max(0), h: (b.h - top - bottom).max(0) }
}

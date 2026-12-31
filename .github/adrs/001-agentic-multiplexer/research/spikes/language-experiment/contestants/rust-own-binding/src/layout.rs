// Layout: each tab is a binary tree of splits whose leaves are pane ids.
// Row 0 of the window is the tab bar. A pane alone in its tab fills the rest;
// in a split tab every pane gives its bottom row to a border line, and panes
// side by side are separated by a one-column divider (protocol.md section 8).
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type PaneId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dir {
    H, // a left of b
    V, // a above b
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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

    fn rects(&self, r: Rect, split: bool, out: &mut BTreeMap<PaneId, Rect>) {
        match self {
            Node::Leaf(p) => {
                let mut r = r;
                if split {
                    r.h -= 1; // border line
                }
                out.insert(*p, r);
            }
            Node::Split { dir: Dir::H, ratio, a, b } => {
                let aw = (((r.w - 1) as f64) * ratio).round() as i32;
                let aw = aw.min(r.w - 2).max(1);
                a.rects(Rect { w: aw, ..r }, split, out);
                b.rects(Rect { x: r.x + aw + 1, w: r.w - aw - 1, ..r }, split, out);
            }
            Node::Split { dir: Dir::V, ratio, a, b } => {
                let ah = ((r.h as f64) * ratio).round() as i32;
                let ah = ah.min(r.h - 2).max(2);
                a.rects(Rect { h: ah, ..r }, split, out);
                b.rects(Rect { y: r.y + ah, h: r.h - ah, ..r }, split, out);
            }
        }
    }

    /// Move the nearest divider above leaf `id` that splits in direction `want`
    /// by `cells` (positive: right or down). The step is relative to the span
    /// of that split, taken from the current rectangles.
    pub fn resize(&mut self, id: PaneId, want: Dir, cells: i32, rects: &BTreeMap<PaneId, Rect>) -> bool {
        let Node::Split { dir, ratio, a, b } = self else { return false };
        let in_a = a.contains(id);
        if !in_a && !b.contains(id) {
            return false;
        }
        let child = if in_a { a.as_mut() } else { b.as_mut() };
        if child.resize(id, want, cells, rects) {
            return true; // a deeper split took it
        }
        if *dir != want {
            return false;
        }
        let mut ids = Vec::new();
        a.leaves(&mut ids);
        b.leaves(&mut ids);
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for r in ids.iter().filter_map(|p| rects.get(p)) {
            if want == Dir::H {
                lo = lo.min(r.x);
                hi = hi.max(r.x + r.w);
            } else {
                lo = lo.min(r.y);
                hi = hi.max(r.y + r.h + 1);
            }
        }
        let span = (hi - lo).max(1) as f64;
        *ratio = (*ratio + cells as f64 / span).clamp(0.1, 0.9);
        true
    }
}

/// Rectangles of every pane in a tab whose area is `cols` x `rows` (row 0 is the tab bar).
pub fn tab_rects(root: &Node, cols: u16, rows: u16) -> BTreeMap<PaneId, Rect> {
    let mut out = BTreeMap::new();
    let split = matches!(root, Node::Split { .. });
    root.rects(Rect { x: 0, y: 1, w: cols as i32, h: rows as i32 - 1 }, split, &mut out);
    out
}

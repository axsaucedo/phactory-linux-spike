// Copy mode (protocol.md section 9, feature 5): a copy cursor over the whole
// screen including scrollback, vi keys to move, v to start a selection, y to
// copy it. Positions are in libghostty-vt's "screen" space (row 0 is the
// oldest scrollback row), so output arriving meanwhile does not move them.
// The copied text comes from the library's own formatter over a selection,
// which joins soft-wrapped rows and writes a wide character once.
use crate::input::KeyEv;
use libghostty_vt::Terminal;
use libghostty_vt::key::{Key, Mods};
use libghostty_vt::point::{Coordinate, Point};
use libghostty_vt::screen::CellWide;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Copy {
    x: u16,
    y: u32,
    anchor: Option<(u16, u32)>,
}

pub enum Outcome {
    Stay,
    Leave,
    Copied(String),
}

fn total(t: &Terminal) -> u32 {
    t.total_rows().unwrap_or(1).max(1) as u32
}

fn wide(t: &Terminal, x: u16, y: u32) -> CellWide {
    t.grid_ref(Point::Screen(Coordinate { x, y }))
        .ok()
        .and_then(|r| r.cell().ok())
        .and_then(|c| c.wide().ok())
        .unwrap_or(CellWide::Narrow)
}

fn has_text(t: &Terminal, x: u16, y: u32) -> bool {
    t.grid_ref(Point::Screen(Coordinate { x, y }))
        .ok()
        .and_then(|r| r.cell().ok())
        .and_then(|c| c.has_text().ok())
        .unwrap_or(false)
}

impl Copy {
    pub fn enter(t: &Terminal) -> Self {
        let y = t.scrollback_rows().unwrap_or(0) as u32 + t.cursor_y().unwrap_or(0) as u32;
        let mut c = Copy { x: t.cursor_x().unwrap_or(0), y: y.min(total(t) - 1), anchor: None };
        c.settle(t);
        c
    }

    /// Never rest on the second cell of a wide character, nor off the grid.
    fn settle(&mut self, t: &Terminal) {
        let cols = t.cols().unwrap_or(1).max(1);
        self.y = self.y.min(total(t) - 1);
        self.x = self.x.min(cols - 1);
        if self.x > 0 && wide(t, self.x, self.y) == CellWide::SpacerTail {
            self.x -= 1;
        }
    }

    pub fn key(&mut self, t: &Terminal, k: &KeyEv) -> Outcome {
        let cols = t.cols().unwrap_or(1).max(1);
        let plain = k.mods.is_empty() || k.mods == Mods::SHIFT;
        let ch = if plain && !k.text.is_empty() { k.text.chars().next().unwrap_or('\0') } else { '\0' };
        match (ch, k.key) {
            ('h', _) | (_, Key::ArrowLeft) => {
                if self.x > 0 {
                    self.x -= 1;
                }
            }
            ('l', _) | (_, Key::ArrowRight) => {
                let step = if wide(t, self.x, self.y) == CellWide::Wide { 2 } else { 1 };
                if self.x + step < cols {
                    self.x += step;
                }
            }
            ('k', _) | (_, Key::ArrowUp) => self.y = self.y.saturating_sub(1),
            ('j', _) | (_, Key::ArrowDown) => self.y += 1,
            ('0', _) => self.x = 0,
            ('$', _) => {
                self.x = (0..cols).rev().find(|&x| has_text(t, x, self.y)).unwrap_or(0);
            }
            ('g', _) => self.y = 0,
            ('G', _) => self.y = total(t) - 1,
            ('v', _) => self.anchor = Some((self.x, self.y)),
            ('y', _) => {
                let Some(a) = self.anchor else { return Outcome::Leave };
                return Outcome::Copied(self.text(t, a, (self.x, self.y)));
            }
            ('q', _) | (_, Key::Escape) => return Outcome::Leave,
            _ => {}
        }
        self.settle(t);
        Outcome::Stay
    }

    fn text(&self, t: &Terminal, a: (u16, u32), b: (u16, u32)) -> String {
        let (s, e) = if (a.1, a.0) <= (b.1, b.0) { (a, b) } else { (b, a) };
        let p = |(x, y): (u16, u32)| Point::Screen(Coordinate { x, y });
        crate::screen::text(t, p(s), p(e), true)
    }
}

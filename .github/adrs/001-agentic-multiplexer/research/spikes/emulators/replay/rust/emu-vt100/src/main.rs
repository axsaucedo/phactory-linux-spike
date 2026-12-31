// vt100 crate replayer. See ../../../FORMAT.md.
use common::{flags, trim_line, Dump, Emu};
use std::num::NonZeroU16;

struct E(vt100::Parser);

fn nz(n: usize) -> NonZeroU16 {
    NonZeroU16::new(n as u16).unwrap()
}

fn col(c: vt100::Color) -> String {
    match c {
        vt100::Color::Default => "d".into(),
        vt100::Color::Idx(i) => format!("i{i}"),
        vt100::Color::Rgb(r, g, b) => format!("r{r:02x}{g:02x}{b:02x}"),
    }
}

impl Emu for E {
    fn new(cols: usize, rows: usize, sb: usize) -> Self {
        E(vt100::Parser::new(nz(rows), nz(cols), sb))
    }
    fn feed(&mut self, b: &[u8]) {
        self.0.process(b)
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        self.0.set_size(nz(rows), nz(cols))
    }
    fn dump(&self) -> Dump {
        let s = self.0.screen();
        let (rows, cols) = s.size();
        let (rows, cols) = (rows.get(), cols.get());
        let mut lines = vec![];
        let mut attrs = vec![];
        for r in 0..rows {
            let mut line = String::new();
            let mut ar = vec![];
            let mut prev = String::from("d|d|");
            for c in 0..cols {
                let cell = s.cell(r, c).unwrap();
                if cell.is_wide_continuation() {
                    ar.push(prev.clone());
                    continue;
                }
                let t = cell.contents();
                line.push_str(if t.is_empty() { " " } else { t });
                let a = format!(
                    "{}|{}|{}",
                    col(cell.fgcolor()),
                    col(cell.bgcolor()),
                    flags(cell.bold(), cell.dim(), cell.italic(), cell.underline(), cell.inverse())
                );
                ar.push(a.clone());
                prev = a;
            }
            lines.push(trim_line(line));
            attrs.push(ar);
        }
        let (cr, cc) = s.cursor_position();
        Dump {
            cols: cols as usize,
            rows: rows as usize,
            cursor: (cr as usize, cc as usize),
            lines,
            attrs: Some(attrs),
            history: Some(s.scrollback_len()),
        }
    }
    fn serialise(&self) -> Option<Vec<u8>> {
        // Built in: contents plus modes, cursor and attributes. No scrollback.
        Some(self.0.screen().state_formatted().into_bytes())
    }
}

fn main() {
    common::main_for::<E>()
}

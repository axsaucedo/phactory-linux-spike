// alacritty_terminal replayer. See ../../../FORMAT.md.
use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::{Color, NamedColor, Processor, StdSyncHandler};
use common::{flags, trim_line, Dump, Emu};

struct E {
    term: Term<VoidListener>,
    parser: Processor<StdSyncHandler>,
}

fn col(c: Color) -> String {
    match c {
        Color::Named(NamedColor::Foreground) | Color::Named(NamedColor::Background) => "d".into(),
        Color::Named(n) if (n as usize) < 16 => format!("i{}", n as usize),
        Color::Named(n) => format!("n{}", n as usize), // dim/bright variants, cursor
        Color::Indexed(i) => format!("i{i}"),
        Color::Spec(c) => format!("r{:02x}{:02x}{:02x}", c.r, c.g, c.b),
    }
}

impl Emu for E {
    fn new(cols: usize, rows: usize, sb: usize) -> Self {
        let config = Config { scrolling_history: sb, ..Default::default() };
        E { term: Term::new(config, &TermSize::new(cols, rows), VoidListener), parser: Processor::new() }
    }
    fn feed(&mut self, b: &[u8]) {
        self.parser.advance(&mut self.term, b)
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        self.term.resize(TermSize::new(cols, rows))
    }
    fn dump(&self) -> Dump {
        let g = self.term.grid();
        let (rows, cols) = (g.screen_lines(), g.columns());
        let mut lines = vec![];
        let mut attrs = vec![];
        for r in 0..rows {
            let row = &g[Line(r as i32)];
            let mut line = String::new();
            let mut ar = vec![];
            let mut prev = String::from("d|d|");
            for c in 0..cols {
                let cell = &row[Column(c)];
                if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                    ar.push(prev.clone());
                    continue;
                }
                if cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) {
                    line.push(' ');
                } else {
                    line.push(cell.c);
                    if let Some(z) = cell.zerowidth() {
                        line.extend(z.iter());
                    }
                }
                let f = cell.flags;
                let a = format!(
                    "{}|{}|{}",
                    col(cell.fg),
                    col(cell.bg),
                    flags(
                        f.contains(Flags::BOLD),
                        f.contains(Flags::DIM),
                        f.contains(Flags::ITALIC),
                        f.intersects(Flags::ALL_UNDERLINES),
                        f.contains(Flags::INVERSE)
                    )
                );
                ar.push(a.clone());
                prev = a;
            }
            lines.push(trim_line(line));
            attrs.push(ar);
        }
        let p = g.cursor.point;
        Dump {
            cols,
            rows,
            cursor: (p.line.0 as usize, p.column.0),
            lines,
            attrs: Some(attrs),
            history: Some(g.history_size()),
        }
    }
    // No built-in serialiser: alacritty_terminal has no "screen to bytes" API.
}

fn main() {
    common::main_for::<E>()
}

// wezterm-term replayer (git dep, not on crates.io). See ../../../FORMAT.md.
use common::{flags, trim_line, Dump, Emu};
use std::sync::Arc;
use wezterm_term::color::{ColorAttribute, ColorPalette};
use wezterm_term::{Intensity, Terminal, TerminalConfiguration, TerminalSize, Underline};

#[derive(Debug)]
struct Cfg(usize);
impl TerminalConfiguration for Cfg {
    fn scrollback_size(&self) -> usize {
        self.0
    }
    fn color_palette(&self) -> ColorPalette {
        ColorPalette::default()
    }
}

struct E(Terminal);

fn size(cols: usize, rows: usize) -> TerminalSize {
    TerminalSize { rows, cols, pixel_width: cols * 8, pixel_height: rows * 16, dpi: 0 }
}

fn col(c: ColorAttribute) -> String {
    match c {
        ColorAttribute::Default => "d".into(),
        ColorAttribute::PaletteIndex(i) => format!("i{i}"),
        ColorAttribute::TrueColorWithPaletteFallback(t, _) | ColorAttribute::TrueColorWithDefaultFallback(t) => {
            let (r, g, b, _) = t.to_srgb_u8();
            format!("r{r:02x}{g:02x}{b:02x}")
        }
    }
}

impl Emu for E {
    fn new(cols: usize, rows: usize, sb: usize) -> Self {
        E(Terminal::new(size(cols, rows), Arc::new(Cfg(sb)), "spike", "0", Box::new(std::io::sink())))
    }
    fn feed(&mut self, b: &[u8]) {
        self.0.advance_bytes(b)
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        self.0.resize(size(cols, rows))
    }
    fn dump(&self) -> Dump {
        let s = self.0.screen();
        let (rows, cols) = (s.physical_rows, s.physical_cols);
        let mut lines = vec![];
        let mut attrs = vec![];
        for l in s.lines_in_phys_range(s.phys_range(&(0..rows as i64))) {
            let mut line = String::new();
            let mut ar = vec![];
            for cell in l.visible_cells() {
                if cell.cell_index() >= cols {
                    break;
                }
                let a = cell.attrs();
                let code = format!(
                    "{}|{}|{}",
                    col(a.foreground()),
                    col(a.background()),
                    flags(
                        a.intensity() == Intensity::Bold,
                        a.intensity() == Intensity::Half,
                        a.italic(),
                        a.underline() != Underline::None,
                        a.reverse()
                    )
                );
                // pad any gap (sparse lines) with blanks
                while ar.len() < cell.cell_index() {
                    ar.push("d|d|".to_string());
                    line.push(' ');
                }
                line.push_str(cell.str());
                for _ in 0..cell.width().max(1) {
                    ar.push(code.clone());
                }
            }
            ar.truncate(cols);
            while ar.len() < cols {
                ar.push("d|d|".to_string());
            }
            lines.push(trim_line(line));
            attrs.push(ar);
        }
        let c = self.0.cursor_pos();
        Dump {
            cols,
            rows,
            cursor: (c.y.max(0) as usize, c.x),
            lines,
            attrs: Some(attrs),
            history: Some(s.scrollback_rows().saturating_sub(rows)),
        }
    }
    // No built-in serialiser in wezterm-term (wezterm's mux sends lines as data, not bytes).
}

fn main() {
    common::main_for::<E>()
}

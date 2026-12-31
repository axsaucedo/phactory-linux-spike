// avt (asciinema virtual terminal) replayer. See ../../../FORMAT.md.
// avt takes &str, not bytes, so the glue must decode UTF-8 across chunk splits.
use avt::{Color, Terminal};
use common::{flags, trim_line, Dump, Emu};

struct E {
    t: Terminal,
    pending: Vec<u8>,
}

fn col(c: Option<Color>) -> String {
    match c {
        None => "d".into(),
        Some(Color::Indexed(i)) => format!("i{i}"),
        Some(Color::RGB(c)) => format!("r{:02x}{:02x}{:02x}", c.r, c.g, c.b),
    }
}

impl Emu for E {
    fn new(cols: usize, rows: usize, sb: usize) -> Self {
        E { t: Terminal::with_scrollback(cols, rows, Some(sb)).unwrap(), pending: vec![] }
    }
    fn feed(&mut self, b: &[u8]) {
        self.pending.extend_from_slice(b);
        let buf = std::mem::take(&mut self.pending);
        let mut rest: &[u8] = &buf;
        loop {
            match std::str::from_utf8(rest) {
                Ok(s) => {
                    self.t.feed(s);
                    break;
                }
                Err(e) => {
                    let (ok, bad) = rest.split_at(e.valid_up_to());
                    self.t.feed(unsafe { std::str::from_utf8_unchecked(ok) });
                    match e.error_len() {
                        Some(n) => {
                            self.t.feed('\u{FFFD}');
                            rest = &bad[n..];
                        }
                        None => {
                            // incomplete sequence at the end: keep for next chunk
                            self.pending = bad.to_vec();
                            break;
                        }
                    }
                }
            }
        }
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        self.t.resize(cols, rows)
    }
    fn dump(&self) -> Dump {
        let (cols, rows) = self.t.size();
        let mut lines = vec![];
        let mut attrs = vec![];
        for row in self.t.screen().visible_rows() {
            let mut line = String::new();
            let mut ar = vec![];
            for cell in row.cells() {
                let p = cell.pen();
                ar.push(format!(
                    "{}|{}|{}",
                    col(p.foreground()),
                    col(p.background()),
                    flags(p.is_bold(), p.is_faint(), p.is_italic(), p.is_underline(), p.is_inverse())
                ));
                if cell.width() == 0 {
                    continue; // wide tail
                }
                line.push(cell.char());
            }
            lines.push(trim_line(line));
            attrs.push(ar);
        }
        let c = self.t.cursor();
        let total = self.t.screen().all_rows().count();
        Dump {
            cols,
            rows,
            cursor: (c.row, c.col),
            lines,
            attrs: Some(attrs),
            history: Some(total.saturating_sub(rows)),
        }
    }
    fn serialise(&self) -> Option<Vec<u8>> {
        // Built in: visible buffers, cursor, modes. No scrollback.
        Some(self.t.dump().into_bytes())
    }
}

fn main() {
    common::main_for::<E>()
}

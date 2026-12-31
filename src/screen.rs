// Reading a terminal: plain text of the screen or the history, the redraw
// bytes, and a cell-level dump and diff for the redraw self-check.
use crate::vt::{self, CellWide, Coordinate, Point, Style, StyleColor, Terminal};
use serde_json::{json, Value};
use std::fmt::Write;
use std::io::Read;

fn color(c: StyleColor, base: u8, out: &mut String) {
    let _ = match c {
        StyleColor::Palette(i) => write!(out, ";{base}8;5;{i}"),
        StyleColor::Rgb(r, g, b) => write!(out, ";{base}8;2;{r};{g};{b}"),
        StyleColor::None => Ok(()),
    };
}

/// SGR sequence that sets exactly this style from a reset.
pub fn sgr(s: &Style) -> String {
    let mut o = String::with_capacity(64);
    o.push_str("\x1b[0");
    if s.bold { o.push_str(";1") }
    if s.faint { o.push_str(";2") }
    if s.italic { o.push_str(";3") }
    if s.underline { o.push_str(";4") }
    if s.blink { o.push_str(";5") }
    if s.inverse { o.push_str(";7") }
    if s.invisible { o.push_str(";8") }
    if s.strikethrough { o.push_str(";9") }
    color(s.fg_color, 3, &mut o);
    color(s.bg_color, 4, &mut o);
    o.push('m');
    o
}

/// The links of a row as [row, first column, last column, uri], from the uri of
/// each cell, empty for none.
pub fn link_runs(y: usize, row: impl Iterator<Item = String>) -> Vec<(usize, usize, usize, String)> {
    let mut runs: Vec<(usize, usize, usize, String)> = Vec::new();
    for (x, uri) in row.enumerate().filter(|c| !c.1.is_empty()) {
        match runs.last_mut() {
            Some(l) if l.2 + 1 == x && l.3 == uri => l.2 = x,
            _ => runs.push((y, x, x, uri)),
        }
    }
    runs
}

/// A row as `dump` says it.
#[derive(PartialEq)]
struct Row {
    text: String,
    cells: Vec<String>,
    styles: Vec<Style>,
    links: Vec<(usize, usize, usize, String)>,
}

fn row(t: &Terminal, y: u16, cols: u16) -> Row {
    let (mut text, mut cells, mut styles, mut uris) = (String::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut uri, mut buf) = (Vec::new(), ['\0'; 16]);
    for x in 0..cols {
        let Ok(r) = t.grid_ref(Point::Active(Coordinate { x, y: y.into() })) else { continue };
        styles.push(r.style().unwrap_or_default());
        r.uri(&mut uri);
        uris.push(String::from_utf8_lossy(&uri).into_owned());
        let wide = r.wide().unwrap_or(CellWide::Narrow);
        if wide == CellWide::SpacerTail {
            cells.push(String::new());
            continue;
        }
        let n = r.graphemes(&mut buf).unwrap_or(0);
        cells.push(buf[..n].iter().filter(|c| !matches!(c, '\0' | ' ')).collect());
        if n == 0 || wide == CellWide::SpacerHead {
            text.push(' ');
        } else {
            text.extend(&buf[..n]);
        }
    }
    text.truncate(text.trim_end().len());
    Row { text, cells, styles, links: link_runs(y.into(), uris.into_iter()) }
}

fn rows(t: &Terminal) -> Vec<Row> {
    let cols = t.cols().unwrap_or(0);
    (0..t.rows().unwrap_or(0)).map(|y| row(t, y, cols)).collect()
}

/// {"rows":[text...], "cells":[[text per cell]...], "styles":[[sgr per cell]...],
/// "links":[link_runs...], "cursor":[x,y]}. A blank cell and the second half of a wide one are "".
/// A row that is the same in `before` is null, but for its links.
fn say(t: &Terminal, all: &[Row], before: &[Row]) -> Value {
    let news: Vec<Option<&Row>> = all.iter().enumerate().map(|(y, r)| Some(r).filter(|r| before.get(y) != Some(r))).collect();
    let of = |f: &dyn Fn(&Row) -> Value| news.iter().map(|r| r.map_or(Value::Null, f)).collect::<Vec<_>>();
    json!({"ok":true,"cols":t.cols().unwrap_or(0),"rows":of(&|r| json!(r.text)),"cells":of(&|r| json!(r.cells)),
           "styles":of(&|r| r.styles.iter().map(sgr).collect()),"links":all.iter().flat_map(|r| &r.links).collect::<Vec<_>>(),
           "cursor":[t.cursor_x().unwrap_or(0), t.cursor_y().unwrap_or(0)]})
}

fn dump(t: &Terminal) -> Value {
    say(t, &rows(t), &[])
}

/// Count differing rows and differing style cells between two dumps, and whether links and cursor are the same.
pub fn diff(a: &Value, b: &Value) -> Value {
    let empty = Vec::new();
    let rows = |v: &Value| v["rows"].as_array().cloned().unwrap_or_default();
    let (ra, rb) = (rows(a), rows(b));
    let text_rows = ra.iter().zip(&rb).filter(|(x, y)| x != y).count() + ra.len().abs_diff(rb.len());
    let (sa, sb) = (a["styles"].as_array().unwrap_or(&empty), b["styles"].as_array().unwrap_or(&empty));
    let mut cells = 0;
    for (x, y) in sa.iter().zip(sb) {
        let (x, y) = (x.as_array().unwrap_or(&empty), y.as_array().unwrap_or(&empty));
        cells += x.iter().zip(y).filter(|(p, q)| p != q).count() + x.len().abs_diff(y.len());
    }
    json!({"text_rows":text_rows,"style_cells":cells,"links_same":a["links"] == b["links"],"cursor_same": a["cursor"] == b["cursor"]})
}

/// Plain text, trailing spaces and trailing empty lines trimmed, rows joined
/// with newlines. `history` adds the scrollback above the visible screen.
/// `unwrap` joins rows the terminal soft-wrapped.
pub fn text(t: &Terminal, from: Point, to: Point, unwrap: bool) -> String {
    let (Ok(a), Ok(b)) = (t.grid_ref(from), t.grid_ref(to)) else { return String::new() };
    let s = vt::format(t, vt::Format::Plain, true, unwrap, false, Some((a, b))).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let mut lines: Vec<&str> = s.split('\n').map(|l| l.trim_end_matches([' ', '\r'])).collect();
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

pub fn screen_text(t: &Terminal) -> String {
    let (cols, rows) = (t.cols().unwrap_or(1), t.rows().unwrap_or(1));
    text(t, Point::Active(Coordinate { x: 0, y: 0 }), Point::Active(Coordinate { x: cols - 1, y: rows as u32 - 1 }), false)
}

/// The whole scrollback plus the visible screen, oldest first.
pub fn history_text(t: &Terminal) -> String {
    let (cols, rows) = (t.cols().unwrap_or(1), t.rows().unwrap_or(1));
    text(t, Point::Screen(Coordinate { x: 0, y: 0 }), Point::Active(Coordinate { x: cols - 1, y: rows as u32 - 1 }), false)
}

/// Bytes that recreate the terminal on a blank one of the same size.
pub fn redraw(t: &Terminal) -> Vec<u8> {
    vt::format(t, vt::Format::Vt, false, false, true, None).unwrap_or_default()
}

/// Replay the redraw into a fresh terminal, as a reattaching client would,
/// and compare cells and cursor with the pane: "same" or what differs.
pub fn redraw_check(t: &Terminal) -> String {
    let (c, r) = (t.cols().unwrap_or(1), t.rows().unwrap_or(1));
    let Ok(mut fresh) = Terminal::new(c, r) else { return "cannot make a terminal".into() };
    fresh.vt_write(&redraw(t));
    let d = diff(&dump(t), &dump(&fresh));
    if d["text_rows"] == 0 && d["style_cells"] == 0 && d["links_same"] == true && d["cursor_same"] == true {
        "same".into()
    } else {
        format!("differs: {d}")
    }
}

/// For the hidden `ph screen-text` of the workflows: feed bytes into a fresh
/// terminal, as the owner's terminal would see them, and dump its cells: text
/// per row, the style of every cell, the cursor and the modes that say
/// whether a client left the terminal as it found it. `plain` is the cells as a
/// terminal has them that counts each character on its own, as some do.
pub fn replay(cols: u16, rows: u16, mut from: impl Read) -> Result<Value, String> {
    let mut b = Vec::new();
    from.read_to_end(&mut b).map_err(|e| e.to_string())?;
    let mut two = Two::new(cols, rows)?;
    two.write(&b);
    Ok(two.dump(&mut Default::default()))
}

/// The same for bytes that keep coming: each part is its length (4 bytes, big-endian) and
/// itself, and after each comes the whole dump as a line. The runner looks thousands of times
/// a run, and a program and a replay from the start for each look was most of its time. A
/// row that is as in the line before is null.
pub fn follow(cols: u16, rows: u16, mut from: impl Read, mut to: impl std::io::Write) -> Result<(), String> {
    let mut two = Two::new(cols, rows)?;
    let (mut before, mut n) = (Default::default(), [0; 4]);
    while from.read_exact(&mut n).is_ok() {
        let mut b = vec![0; u32::from_be_bytes(n) as usize];
        from.read_exact(&mut b).map_err(|e| e.to_string())?;
        two.write(&b);
        writeln!(to, "{}", two.dump(&mut before)).and_then(|_| to.flush()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The terminal, and the one that counts each character on its own.
struct Two(Terminal, Terminal);

impl Two {
    fn new(cols: u16, rows: u16) -> Result<Two, String> {
        let new = || Terminal::new(cols, rows).map_err(|e| format!("cannot make a terminal: {e:?}"));
        let (t, mut plain) = (new()?, new()?);
        let _ = plain.set_mode(vt::Mode::CLUSTERS, false);
        Ok(Two(t, plain))
    }

    fn write(&mut self, b: &[u8]) {
        self.0.vt_write(b);
        self.1.vt_write(b);
    }

    /// What both show, but null for a row that is as in `before`, which is then this.
    fn dump(&self, before: &mut (Vec<Row>, Vec<Row>)) -> Value {
        let t = &self.0;
        let now = (rows(t), rows(&self.1));
        let mut d = say(t, &now.0, &before.0);
        d["plain"] = say(&self.1, &now.1, &before.1)["cells"].take();
        *before = now;
        let m = |x| t.mode(x).unwrap_or(false);
        d["cursor_visible"] = json!(t.cursor_visible().unwrap_or(false));
        d["modes"] = json!(format!(
            "alt={} mouse={} paste={} focus={} kitty={}{}",
            t.alt_screen().unwrap_or(false) as u8,
            t.mouse_tracking().unwrap_or(false) as u8,
            m(vt::Mode::BRACKETED_PASTE) as u8,
            m(vt::Mode::FOCUS_EVENTS) as u8,
            t.kitty_flags().unwrap_or(0),
            match (m(vt::Mode::MOUSE_ANY), m(vt::Mode::MOUSE_PIXELS)) {
                (true, true) => " any=1 pixels=1",
                (true, false) => " any=1",
                (false, true) => " pixels=1",
                _ => "",
            }
        ));
        d
    }
}

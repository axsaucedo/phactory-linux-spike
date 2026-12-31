// Reading a terminal: plain text of the screen or the history, the redraw
// bytes, and a cell-level dump and diff for the redraw self-check.
use libghostty_vt::point::{Coordinate, Point};
use libghostty_vt::screen::CellWide;
use libghostty_vt::style::{Style, StyleColor, Underline};
use libghostty_vt::Terminal;
use serde_json::{json, Value};

fn color(c: StyleColor, base: u8, out: &mut String) {
    match c {
        StyleColor::Palette(i) => out.push_str(&format!(";{base}8;5;{}", i.0)),
        StyleColor::Rgb(r) => out.push_str(&format!(";{base}8;2;{};{};{}", r.r, r.g, r.b)),
        _ => {}
    }
}

/// SGR sequence that sets exactly this style from a reset.
pub fn sgr(s: &Style) -> String {
    let mut o = String::from("\x1b[0");
    if s.bold { o.push_str(";1") }
    if s.faint { o.push_str(";2") }
    if s.italic { o.push_str(";3") }
    if s.underline != Underline::None { o.push_str(";4") }
    if s.blink { o.push_str(";5") }
    if s.inverse { o.push_str(";7") }
    if s.invisible { o.push_str(";8") }
    if s.strikethrough { o.push_str(";9") }
    color(s.fg_color, 3, &mut o);
    color(s.bg_color, 4, &mut o);
    o.push('m');
    o
}

/// {"rows":[text...], "styles":[[sgr per cell]...], "cursor":[x,y]}
pub fn dump(t: &Terminal) -> Value {
    let (cols, rows) = (t.cols().unwrap_or(0), t.rows().unwrap_or(0));
    let mut texts = Vec::new();
    let mut styles = Vec::new();
    let mut buf = ['\0'; 16];
    for y in 0..rows {
        let mut line = String::new();
        let mut st = Vec::new();
        for x in 0..cols {
            let Ok(r) = t.grid_ref(Point::Active(Coordinate { x, y: y.into() })) else { continue };
            let style = r.style().unwrap_or_default();
            st.push(sgr(&style));
            let cell = r.cell().ok();
            let wide = cell.as_ref().and_then(|c| c.wide().ok()).unwrap_or(CellWide::Narrow);
            if wide == CellWide::SpacerTail {
                continue;
            }
            let n = r.graphemes(&mut buf).unwrap_or(0);
            if n == 0 || wide == CellWide::SpacerHead {
                line.push(' ');
            } else {
                line.extend(&buf[..n]);
            }
        }
        texts.push(line.trim_end().to_string());
        styles.push(st);
    }
    json!({"ok":true,"cols":cols,"rows":texts,"styles":styles,
           "cursor":[t.cursor_x().unwrap_or(0), t.cursor_y().unwrap_or(0)]})
}

/// Count differing rows, differing style cells and cursor mismatch between two dumps.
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
    json!({"text_rows":text_rows,"style_cells":cells,"cursor_same": a["cursor"] == b["cursor"]})
}

use libghostty_vt::fmt::{Extras, Format, Formatter};
use libghostty_vt::selection::Selection;

/// Plain text, trailing spaces and trailing empty lines trimmed, rows joined
/// with newlines. `history` adds the scrollback above the visible screen.
/// `unwrap` joins rows the terminal soft-wrapped.
pub fn text(t: &Terminal, from: Point, to: Point, unwrap: bool) -> String {
    let (Ok(a), Ok(b)) = (t.grid_ref(from), t.grid_ref(to)) else { return String::new() };
    let sel = Selection::new(t, a, b, false);
    let Ok(mut f) = Formatter::new(t) else { return String::new() };
    if f.set_format(Format::Plain).and_then(|f| f.set_trim(true)).and_then(|f| f.set_unwrap(unwrap)).and_then(|f| f.set_selection(Some(sel))).is_err() {
        return String::new();
    }
    let s = f.format_alloc(None).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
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
    let Ok(mut f) = Formatter::new(t) else { return Vec::new() };
    let ok = f.set_format(Format::Vt).and_then(|f| f.set_trim(false)).and_then(|f| f.set_extras(Extras::ALL.difference(Extras::PALETTE)));
    if ok.is_err() {
        return Vec::new();
    }
    f.format_alloc(None).map(|b| b.to_vec()).unwrap_or_default()
}

/// Replay the redraw into a fresh terminal, as a reattaching client would,
/// and compare cells and cursor with the pane: "same" or what differs.
pub fn redraw_check(t: &Terminal) -> String {
    let (c, r) = (t.cols().unwrap_or(1), t.rows().unwrap_or(1));
    let Ok(mut fresh) = Terminal::new(c, r) else { return "cannot make a terminal".into() };
    fresh.vt_write(&redraw(t));
    let d = diff(&dump(t), &dump(&fresh));
    if d["text_rows"] == 0 && d["style_cells"] == 0 && d["cursor_same"] == true {
        "same".into()
    } else {
        format!("differs: {d}")
    }
}

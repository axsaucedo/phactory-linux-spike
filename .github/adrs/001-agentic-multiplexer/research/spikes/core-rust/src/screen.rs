// Cell-level dump and diff of a Terminal's active area, plus SGR building for the composer.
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
    let (ra, rb) = (a["rows"].as_array().unwrap(), b["rows"].as_array().unwrap());
    let text_rows = ra.iter().zip(rb).filter(|(x, y)| x != y).count() + ra.len().abs_diff(rb.len());
    let (sa, sb) = (a["styles"].as_array().unwrap(), b["styles"].as_array().unwrap());
    let mut cells = 0;
    for (x, y) in sa.iter().zip(sb) {
        let (x, y) = (x.as_array().unwrap(), y.as_array().unwrap());
        cells += x.iter().zip(y).filter(|(p, q)| p != q).count() + x.len().abs_diff(y.len());
    }
    json!({"text_rows":text_rows,"style_cells":cells,"cursor_same": a["cursor"] == b["cursor"]})
}

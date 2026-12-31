// Composing client: a tab bar line plus two panes side by side, drawn from libghostty-vt render
// state. The client runs its own Terminal per pane, fed by the same stream (redraw + live bytes).
// Ctrl-\ o switches focus, Ctrl-\ d detaches. Crude on purpose: this is to learn what composing costs.
use crate::attach::{keys, spawn_io, In, Key, RESTORE};
use crate::proto::{self, json_frame, pane_frame};
use crate::{pty, screen};
use libghostty_vt::render::{CellIterator, RenderState, RowIterator};
use libghostty_vt::screen::CellWide;
use libghostty_vt::Terminal;
use serde_json::json;
use std::io::Write;
use std::os::unix::net::UnixStream;

struct View {
    id: u32,
    term: Terminal<'static>,
    rs: RenderState<'static>,
    x0: u16,
    state: String,
}

fn layout(cols: u16, rows: u16) -> (u16, u16) {
    ((cols.saturating_sub(1)) / 2, rows.saturating_sub(1))
}

fn draw(v: &mut View, out: &mut Vec<u8>, full: bool) {
    let (mut rows_it, mut cells_it) = (RowIterator::new().unwrap(), CellIterator::new().unwrap());
    let snap = v.rs.update(&v.term).unwrap();
    let mut rit = rows_it.update(&snap).unwrap();
    let mut last_sgr = String::new();
    loop {
        let item = if full { rit.next().map(|r| (0u16, r)) } else { rit.next_dirty() };
        let Some((_, row)) = item else { break };
        let y = row.viewport_y().unwrap_or(0);
        out.extend_from_slice(format!("\x1b[{};{}H", y + 2, v.x0 + 1).as_bytes());
        let mut cit = cells_it.update(row).unwrap();
        let mut col = 0u16;
        while let Some(cell) = cit.next() {
            let wide = cell.raw_cell().ok().and_then(|c| c.wide().ok()).unwrap_or(CellWide::Narrow);
            if wide == CellWide::SpacerTail {
                col += 1;
                continue;
            }
            let st = screen::sgr(&cell.style().unwrap_or_default());
            if st != last_sgr {
                out.extend_from_slice(st.as_bytes());
                last_sgr = st;
            }
            let g = cell.graphemes().unwrap_or_default();
            if g.is_empty() {
                out.push(b' ');
            } else {
                out.extend_from_slice(String::from_iter(g).as_bytes());
            }
            col += 1;
        }
        let _ = col;
        let _ = row.set_dirty(false);
    }
    out.extend_from_slice(b"\x1b[0m");
    let _ = snap.clean();
}

fn tabbar(views: &[View], focus: usize, cols: u16, out: &mut Vec<u8>) {
    let mut s = String::from("\x1b[1;1H\x1b[0;7m");
    for (i, v) in views.iter().enumerate() {
        let mark = match v.state.as_str() { "working" => "~", "blocked" => "!", "done" => "+", "idle" => ".", _ => " " };
        if i == focus { s.push_str("\x1b[1m") } else { s.push_str("\x1b[22m") }
        s.push_str(&format!(" {}:pane {} {} {} ", i + 1, v.id, mark, v.state));
    }
    s.push_str("\x1b[22m");
    let used = s.chars().filter(|c| !c.is_control()).count();
    s.push_str(&" ".repeat((cols as usize).saturating_sub(used.min(cols as usize))));
    s.push_str("\x1b[0m");
    out.extend_from_slice(s.as_bytes());
}

pub fn run(a: u32, b: u32) {
    let mut sock = UnixStream::connect(proto::sock_path()).expect("connect");
    let (mut cols, mut rows) = pty::term_size(0);
    let (pw, ph) = layout(cols, rows);
    let mut views: Vec<View> = [a, b].iter().enumerate().map(|(i, &id)| View {
        id, term: Terminal::new(pw, ph).unwrap(), rs: RenderState::new().unwrap(),
        x0: if i == 0 { 0 } else { pw + 1 }, state: String::new(),
    }).collect();
    for v in &views {
        sock.write_all(&json_frame(&json!({"op":"subscribe","pane":v.id,"cols":pw,"rows":ph}))).unwrap();
    }
    sock.write_all(&json_frame(&json!({"op":"events"}))).unwrap();
    let saved = pty::raw_mode();
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(b"\x1b[?1049h\x1b[2J");
    let rx = spawn_io(&sock);
    let mut focus = 0usize;
    let mut prefix = false;
    let mut full = true;
    'outer: loop {
        let Ok(first) = rx.recv() else { break };
        let mut batch = vec![first];
        while let Ok(e) = rx.try_recv() { batch.push(e) }
        for ev in batch {
            match ev {
                In::Sock(b'O', p) => {
                    let (id, d) = proto::split_pane(&p);
                    if let Some(v) = views.iter_mut().find(|v| v.id == id) { v.term.vt_write(d) }
                }
                In::Sock(b'J', p) => {
                    let e: serde_json::Value = serde_json::from_slice(&p).unwrap_or_default();
                    if e["ev"] == "status" && e["id"] == "" {
                        let id = e["pane"].as_u64().unwrap_or(0) as u32;
                        if let Some(v) = views.iter_mut().find(|v| v.id == id) { v.state = e["state"].as_str().unwrap_or("").into() }
                    }
                    if let Some(st) = e["info"]["state"].as_str() {
                        let id = e["pane"].as_u64().unwrap_or(0) as u32;
                        if let Some(v) = views.iter_mut().find(|v| v.id == id) { v.state = st.into() }
                    }
                }
                In::Sock(..) => {}
                In::Stdin(d) => {
                    for k in keys(&d, &mut prefix) {
                        match k {
                            Key::Cmd(b'd') => break 'outer,
                            Key::Cmd(b'o') => { focus = 1 - focus; full = true }
                            Key::Cmd(_) => {}
                            Key::Bytes(b) => { let _ = sock.write_all(&pane_frame(b'I', views[focus].id, &b)); }
                        }
                    }
                }
                In::Resize(c, r) => {
                    (cols, rows) = (c, r);
                    let (pw, ph) = layout(cols, rows);
                    for (i, v) in views.iter_mut().enumerate() {
                        v.x0 = if i == 0 { 0 } else { pw + 1 };
                        let _ = v.term.resize(pw, ph, 8, 16);
                        let _ = sock.write_all(&json_frame(&json!({"op":"resize","pane":v.id,"cols":pw,"rows":ph})));
                    }
                    full = true;
                }
                In::Closed => break 'outer,
            }
        }
        // One synchronised frame: tab bar, divider, dirty rows of each pane, then the focused cursor.
        let mut out = Vec::new();
        out.extend_from_slice(b"\x1b[?2026h\x1b[?25l");
        if full { out.extend_from_slice(b"\x1b[2J") }
        tabbar(&views, focus, cols, &mut out);
        let (pw, ph) = layout(cols, rows);
        if full { for y in 0..ph { out.extend_from_slice(format!("\x1b[{};{}H\x1b[0;2m\u{2502}\x1b[0m", y + 2, pw + 1).as_bytes()) } }
        for v in views.iter_mut() { draw(v, &mut out, full) }
        full = false;
        let v = &views[focus];
        if v.term.is_cursor_visible().unwrap_or(true) {
            let (x, y) = (v.term.cursor_x().unwrap_or(0), v.term.cursor_y().unwrap_or(0));
            out.extend_from_slice(format!("\x1b[{};{}H\x1b[?25h", y + 2, v.x0 + x + 1).as_bytes());
        }
        out.extend_from_slice(b"\x1b[?2026l");
        let _ = stdout.write_all(&out);
        let _ = stdout.flush();
    }
    let _ = stdout.write_all(RESTORE);
    let _ = stdout.flush();
    pty::restore(&saved);
    eprintln!("[core-rust] compose detached");
}

// The daemon: owns N ptys, each feeding a libghostty-vt Terminal.
// Threading: libghostty-vt Terminals are !Send, so ONE main thread owns all of
// them. Pty reader threads and socket client threads only move bytes over a channel.
use crate::proto::{self, json_frame, pane_frame};
use crate::{pty, screen};
use base64::Engine;
use libghostty_vt::effect::{self, ProgramStatusKind, ProgramStatusState};
use libghostty_vt::fmt::{Extras, Format, Formatter};
use libghostty_vt::Terminal;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

enum Ev {
    Pty(u32, Vec<u8>),
    PtyEof(u32),
    Client(u64, Sender<Vec<u8>>),
    Req(u64, Value),
    Input(u32, Vec<u8>),
    Gone(u64),
}

#[derive(Default)]
struct Status {
    // One record per 7501 id ("" is the root). Value: state, kind, msg.
    records: BTreeMap<String, (String, String, String)>,
    events: Vec<Value>,
}

struct Handler {
    pty: File,
    st: Rc<RefCell<Status>>,
}

fn state_name(s: ProgramStatusState) -> &'static str {
    match s {
        ProgramStatusState::Idle => "idle",
        ProgramStatusState::Working => "working",
        ProgramStatusState::Done => "done",
        ProgramStatusState::Blocked => "blocked",
        ProgramStatusState::Error => "error",
        ProgramStatusState::Clear => "clear",
        _ => "unknown",
    }
}

fn kind_name(k: ProgramStatusKind) -> &'static str {
    match k {
        ProgramStatusKind::Permission => "permission",
        ProgramStatusKind::Question => "question",
        ProgramStatusKind::Auth => "auth",
        _ => "",
    }
}

impl effect::OnPtyWrite for Handler {
    // Replies to the program's queries (DA1, DECRQM, OSC 7501 ; ?) go straight back to the pty.
    fn on_pty_write(&mut self, _t: &Terminal<'_>, data: &[u8]) {
        let _ = self.pty.write_all(data);
    }
}

impl effect::OnProgramStatus for Handler {
    fn on_program_status(&mut self, _t: &Terminal<'_>, r: effect::ProgramStatus) {
        let Ok(state) = r.state() else { return };
        let id = String::from_utf8_lossy(r.id()).into_owned();
        let mut st = self.st.borrow_mut();
        if state == ProgramStatusState::Clear {
            st.records.retain(|k, _| !(id.is_empty() || *k == id || k.starts_with(&format!("{id}/"))));
        } else {
            let kind = kind_name(r.kind().unwrap_or(ProgramStatusKind::None)).to_string();
            let msg = String::from_utf8_lossy(r.message()).into_owned();
            st.records.insert(id.clone(), (state_name(state).into(), kind, msg));
        }
        let (s, k, m) = st.records.get(&id).cloned().unwrap_or(("clear".into(), "".into(), "".into()));
        st.events.push(json!({"ev":"status","id":id,"state":s,"kind":k,"msg":m}));
    }
}

struct Pane {
    term: Terminal<'static>,
    master: File,
    child: std::process::Child,
    argv: Vec<String>,
    cwd: String,
    st: Rc<RefCell<Status>>,
    exited: Option<i32>,
    bytes: u64,
}

pub struct Opts {
    pub scrollback: usize,
}

pub fn run(opts: Opts) {
    let path = proto::sock_path();
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).expect("bind socket");
    let (tx, rx) = channel::<Ev>();
    let ltx = tx.clone();
    std::thread::spawn(move || accept_loop(listener, ltx));
    eprintln!("core-rust daemon pid {} socket {}", std::process::id(), path);
    main_loop(rx, tx, opts);
}

fn accept_loop(l: UnixListener, tx: Sender<Ev>) {
    let mut next = 1u64;
    for s in l.incoming().flatten() {
        let cid = next;
        next += 1;
        let (wtx, wrx) = channel::<Vec<u8>>();
        let mut w = s.try_clone().unwrap();
        // Writer thread: a slow client blocks only itself.
        std::thread::spawn(move || {
            for f in wrx {
                if w.write_all(&f).is_err() {
                    break;
                }
            }
        });
        let _ = tx.send(Ev::Client(cid, wtx));
        let tx = tx.clone();
        std::thread::spawn(move || client_reader(cid, s, tx));
    }
}

fn client_reader(cid: u64, mut s: UnixStream, tx: Sender<Ev>) {
    while let Ok((k, p)) = proto::read_frame(&mut s) {
        let ev = match k {
            b'J' => Ev::Req(cid, serde_json::from_slice(&p).unwrap_or(Value::Null)),
            b'I' if p.len() >= 4 => {
                let (pane, d) = proto::split_pane(&p);
                Ev::Input(pane, d.to_vec())
            }
            _ => continue,
        };
        if tx.send(ev).is_err() {
            return;
        }
    }
    let _ = tx.send(Ev::Gone(cid));
}

fn pty_reader(pane: u32, mut f: File, tx: Sender<Ev>) {
    // Batched reads: one 64 KiB read per wakeup, the main loop coalesces further.
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match f.read(&mut buf) {
            Ok(0) | Err(_) => {
                let _ = tx.send(Ev::PtyEof(pane));
                return;
            }
            Ok(n) => {
                if tx.send(Ev::Pty(pane, buf[..n].to_vec())).is_err() {
                    return;
                }
            }
        }
    }
}

struct Client {
    tx: Sender<Vec<u8>>,
    subs: HashSet<u32>,
    events: bool,
}

struct State {
    panes: BTreeMap<u32, Pane>,
    clients: HashMap<u64, Client>,
    next_pane: u32,
    tx: Sender<Ev>,
    scrollback: usize,
}

fn main_loop(rx: Receiver<Ev>, tx: Sender<Ev>, opts: Opts) {
    let mut s = State { panes: BTreeMap::new(), clients: HashMap::new(), next_pane: 1, tx, scrollback: opts.scrollback };
    loop {
        let Ok(first) = rx.recv() else { return };
        // Coalesce everything already queued: pty bytes per pane are fed in one vt_write.
        let mut batch = vec![first];
        let deadline = Instant::now() + Duration::from_millis(2);
        while let Ok(ev) = rx.try_recv() {
            batch.push(ev);
            if batch.len() > 256 || Instant::now() > deadline {
                break;
            }
        }
        let mut out: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
        for ev in batch {
            match ev {
                Ev::Pty(p, d) => out.entry(p).or_default().extend_from_slice(&d),
                other => {
                    flush_output(&mut s, &mut out);
                    handle(&mut s, other);
                }
            }
        }
        flush_output(&mut s, &mut out);
    }
}

fn flush_output(s: &mut State, out: &mut BTreeMap<u32, Vec<u8>>) {
    for (p, d) in std::mem::take(out) {
        let Some(pane) = s.panes.get_mut(&p) else { continue };
        pane.term.vt_write(&d);
        pane.bytes += d.len() as u64;
        let evs = std::mem::take(&mut pane.st.borrow_mut().events);
        let f = pane_frame(b'O', p, &d);
        for c in s.clients.values() {
            if c.subs.contains(&p) {
                let _ = c.tx.send(f.clone());
            }
        }
        for mut e in evs {
            e["pane"] = json!(p);
            broadcast(s, &e);
        }
    }
}

fn broadcast(s: &State, e: &Value) {
    let f = json_frame(e);
    for c in s.clients.values() {
        if c.events {
            let _ = c.tx.send(f.clone());
        }
    }
}

fn handle(s: &mut State, ev: Ev) {
    match ev {
        Ev::Client(cid, tx) => {
            s.clients.insert(cid, Client { tx, subs: HashSet::new(), events: false });
        }
        Ev::Gone(cid) => {
            s.clients.remove(&cid);
        }
        Ev::Input(p, d) => {
            if let Some(pane) = s.panes.get_mut(&p) {
                let _ = pane.master.write_all(&d);
            }
        }
        Ev::PtyEof(p) => {
            if let Some(pane) = s.panes.get_mut(&p) {
                let code = pane.child.wait().ok().and_then(|c| c.code()).unwrap_or(-1);
                pane.exited = Some(code);
                broadcast(s, &json!({"ev":"exit","pane":p,"code":code}));
            }
        }
        Ev::Req(cid, v) => {
            let reply = request(s, cid, &v);
            if let Some(c) = s.clients.get(&cid) {
                let _ = c.tx.send(json_frame(&reply));
                // A subscribe is followed by the full redraw, then the live stream.
                if v["op"] == "subscribe" && reply["ok"] == true {
                    let p = v["pane"].as_u64().unwrap_or(0) as u32;
                    if let Some(pane) = s.panes.get(&p) {
                        let _ = c.tx.send(pane_frame(b'O', p, &redraw(&pane.term)));
                    }
                }
            }
        }
        Ev::Pty(..) => unreachable!(),
    }
}

pub fn redraw(t: &Terminal) -> Vec<u8> {
    let mut f = Formatter::new(t).unwrap();
    f.set_format(Format::Vt).unwrap();
    f.set_extras(Extras::ALL).unwrap();
    f.set_trim(false).unwrap();
    f.format_alloc(None).map(|b| b.to_vec()).unwrap_or_default()
}

fn pane_info(id: u32, p: &Pane) -> Value {
    let st = p.st.borrow();
    let (state, kind, msg) = st.records.get("").cloned().unwrap_or(("none".into(), "".into(), "".into()));
    let children = st.records.len().saturating_sub(st.records.contains_key("") as usize);
    json!({
        "pane": id, "pid": p.child.id(), "argv": p.argv, "cwd": p.cwd,
        "cols": p.term.cols().unwrap_or(0), "rows": p.term.rows().unwrap_or(0),
        "state": state, "kind": kind, "msg": msg, "children": children,
        "exited": p.exited, "bytes": p.bytes,
        "scrollback_rows": p.term.scrollback_rows().unwrap_or(0),
    })
}

fn request(s: &mut State, cid: u64, v: &Value) -> Value {
    let pane_id = v["pane"].as_u64().unwrap_or(0) as u32;
    let size = |v: &Value| (v["cols"].as_u64().unwrap_or(120) as u16, v["rows"].as_u64().unwrap_or(40) as u16);
    match v["op"].as_str().unwrap_or("") {
        "list" => json!({"ok":true,"panes": s.panes.iter().map(|(i, p)| {
            let mut v = pane_info(*i, p);
            v["attached"] = json!(s.clients.values().filter(|c| c.subs.contains(i)).count());
            v["title"] = json!(String::from_utf8_lossy(p.term.title().unwrap_or(b"")));
            v
        }).collect::<Vec<_>>()}),
        "new" => {
            let (cols, rows) = size(v);
            let argv: Vec<String> = v["argv"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let argv = if argv.is_empty() { vec!["/bin/zsh".into(), "-f".into()] } else { argv };
            let cwd = v["cwd"].as_str().map(String::from).unwrap_or_else(|| std::env::var("HOME").unwrap());
            let id = s.next_pane;
            let mut env: Vec<(String, String)> = v["env"].as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), x.as_str().unwrap_or("").into())).collect()).unwrap_or_default();
            env.push(("CORE_PANE_ID".into(), id.to_string()));
            env.push(("CORE_SOCK".into(), proto::sock_path()));
            match new_pane(s, id, argv, cwd, &env, cols, rows) {
                Ok(()) => {
                    s.next_pane += 1;
                    json!({"ok":true,"pane":id})
                }
                Err(e) => json!({"ok":false,"error":e.to_string()}),
            }
        }
        "kill" => match s.panes.remove(&pane_id) {
            Some(mut p) => {
                unsafe { libc::kill(-(p.child.id() as i32), libc::SIGHUP) };
                let _ = p.child.kill();
                json!({"ok":true})
            }
            None => json!({"ok":false,"error":"no such pane"}),
        },
        "send" => match s.panes.get_mut(&pane_id) {
            Some(p) => {
                let d = base64::engine::general_purpose::STANDARD.decode(v["b64"].as_str().unwrap_or("")).unwrap_or_default();
                let d = if d.is_empty() { v["text"].as_str().unwrap_or("").as_bytes().to_vec() } else { d };
                let _ = p.master.write_all(&d);
                json!({"ok":true,"n":d.len()})
            }
            None => json!({"ok":false,"error":"no such pane"}),
        },
        "resize" => match s.panes.get_mut(&pane_id) {
            Some(p) => {
                let (cols, rows) = size(v);
                let _ = p.term.resize(cols, rows, 8, 16);
                pty::resize(p.master.as_raw_fd(), cols, rows);
                json!({"ok":true})
            }
            None => json!({"ok":false,"error":"no such pane"}),
        },
        "subscribe" => {
            if !s.panes.contains_key(&pane_id) {
                return json!({"ok":false,"error":"no such pane"});
            }
            if v.get("cols").is_some() {
                let (cols, rows) = size(v);
                let p = s.panes.get_mut(&pane_id).unwrap();
                if (p.term.cols().unwrap_or(0), p.term.rows().unwrap_or(0)) != (cols, rows) {
                    let _ = p.term.resize(cols, rows, 8, 16);
                    pty::resize(p.master.as_raw_fd(), cols, rows);
                }
            }
            if let Some(c) = s.clients.get_mut(&cid) {
                c.subs.insert(pane_id);
            }
            let p = &s.panes[&pane_id];
            json!({"ok":true,"pane":pane_id,"cols":p.term.cols().unwrap_or(0),"rows":p.term.rows().unwrap_or(0),"info":pane_info(pane_id, p)})
        }
        "unsubscribe" => {
            if let Some(c) = s.clients.get_mut(&cid) {
                c.subs.remove(&pane_id);
            }
            json!({"ok":true})
        }
        "events" => {
            if let Some(c) = s.clients.get_mut(&cid) {
                c.events = true;
            }
            json!({"ok":true})
        }
        "redraw" => match s.panes.get(&pane_id) {
            Some(p) => json!({"ok":true,"b64": base64::engine::general_purpose::STANDARD.encode(redraw(&p.term))}),
            None => json!({"ok":false,"error":"no such pane"}),
        },
        // Screen text and per-cell styles of the active area, for comparisons in tests.
        "dump" => match s.panes.get(&pane_id) {
            Some(p) => screen::dump(&p.term),
            None => json!({"ok":false,"error":"no such pane"}),
        },
        // Round trip in-process: redraw bytes into a fresh Terminal, compare every cell.
        "verify" => match s.panes.get(&pane_id) {
            Some(p) => {
                let (c, r) = (p.term.cols().unwrap(), p.term.rows().unwrap());
                let mut fresh = Terminal::new(c, r).unwrap();
                let _ = fresh.set_scrollback_max_lines(s.scrollback);
                let _ = fresh.set_scrollback_max_bytes(Some(usize::MAX));
                fresh.vt_write(&redraw(&p.term));
                json!({"ok":true,"diff": screen::diff(&screen::dump(&p.term), &screen::dump(&fresh)),
                       "scrollback":[p.term.scrollback_rows().unwrap_or(0), fresh.scrollback_rows().unwrap_or(0)]})
            }
            None => json!({"ok":false,"error":"no such pane"}),
        },
        "ping" => json!({"ok":true,"pid":std::process::id()}),
        other => json!({"ok":false,"error":format!("unknown op {other:?}")}),
    }
}

fn new_pane(s: &mut State, id: u32, argv: Vec<String>, cwd: String, env: &[(String, String)], cols: u16, rows: u16) -> std::io::Result<()> {
    let sp = pty::spawn(&argv, &cwd, env, cols, rows)?;
    let mut term = Terminal::new(cols, rows).map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let _ = term.set_scrollback_max_lines(s.scrollback);
    // The library's default byte cap is about one page (~400 KB), which silently holds only a few
    // hundred lines; the line limit is the one we mean, so lift the byte cap.
    let _ = term.set_scrollback_max_bytes(Some(usize::MAX));
    let st = Rc::new(RefCell::new(Status::default()));
    term.register_effects(Handler { pty: sp.master.try_clone()?, st: st.clone() })
        .and_then(|h| h.with_on_pty_write())
        .and_then(|h| h.with_on_program_status())
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let reader = sp.master.try_clone()?;
    let tx = s.tx.clone();
    std::thread::spawn(move || pty_reader(id, reader, tx));
    s.panes.insert(id, Pane { term, master: sp.master, child: sp.child, argv, cwd, st, exited: None, bytes: 0 });
    Ok(())
}

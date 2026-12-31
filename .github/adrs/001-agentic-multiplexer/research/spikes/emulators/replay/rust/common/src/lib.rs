// Shared driver for the Rust replayers. See ../../../FORMAT.md.
use serde_json::json;
use std::{fs, path::Path, time::Instant};

pub struct Dump {
    pub cols: usize,
    pub rows: usize,
    pub cursor: (usize, usize),
    pub lines: Vec<String>,
    pub attrs: Option<Vec<Vec<String>>>,
    pub history: Option<usize>,
}

pub trait Emu: Sized {
    fn new(cols: usize, rows: usize, scrollback: usize) -> Self;
    fn feed(&mut self, bytes: &[u8]);
    fn resize(&mut self, cols: usize, rows: usize);
    fn dump(&self) -> Dump;
    fn serialise(&self) -> Option<Vec<u8>> {
        None
    }
}

pub enum Ev {
    Resize(usize, usize),
    Cp,
}

pub fn read_rec(dir: &Path) -> (Vec<u8>, (usize, usize), Vec<(usize, Ev)>) {
    let stream = fs::read(dir.join("stream.bin")).expect("stream.bin");
    let text = fs::read_to_string(dir.join("events.tsv")).expect("events.tsv");
    let mut init = (120, 40);
    let mut evs = vec![];
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        let off: usize = f[0].parse().unwrap();
        let size = || {
            let p: Vec<usize> = f[2].split_whitespace().map(|x| x.parse().unwrap()).collect();
            (p[0], p[1])
        };
        match f[1] {
            "init" => init = size(),
            "resize" => {
                let (c, r) = size();
                evs.push((off, Ev::Resize(c, r)))
            }
            "cp" => evs.push((off, Ev::Cp)),
            _ => {}
        }
    }
    (stream, init, evs)
}

pub fn write_dump(d: &Dump, path: &Path) {
    let mut v = json!({
        "cols": d.cols, "rows": d.rows,
        "cursor": [d.cursor.0, d.cursor.1],
        "lines": d.lines, "history": d.history,
    });
    if let Some(a) = &d.attrs {
        v["attrs"] = json!(a);
    }
    fs::write(path, serde_json::to_string(&v).unwrap()).unwrap();
}

/// Replay the recording, calling `at_cp(k, emu)` at each checkpoint.
fn replay<E: Emu>(dir: &Path, mut at_cp: impl FnMut(usize, &E)) {
    let (stream, (c, r), evs) = read_rec(dir);
    let mut e = E::new(c, r, 10000);
    let mut pos = 0;
    let mut k = 0;
    for (off, ev) in evs {
        let off = off.min(stream.len());
        if off > pos {
            e.feed(&stream[pos..off]);
            pos = off;
        }
        match ev {
            Ev::Resize(c, r) => e.resize(c, r),
            Ev::Cp => {
                at_cp(k, &e);
                k += 1;
            }
        }
    }
}

/// Helper for wide-char aware line building: trims trailing spaces.
pub fn trim_line(s: String) -> String {
    s.trim_end_matches(' ').to_string()
}

pub fn flags(bold: bool, faint: bool, italic: bool, underline: bool, inverse: bool) -> String {
    let mut s = String::new();
    if bold { s.push('b') }
    if faint { s.push('f') }
    if italic { s.push('i') }
    if underline { s.push('u') }
    if inverse { s.push('r') }
    s
}

pub fn main_for<E: Emu>() {
    let args: Vec<String> = std::env::args().collect();
    let usage = "usage: dump <rec> <out> | bench <rec> <n> | scroll <file> <cols> <rows> <sb> | roundtrip <rec> <out>";
    match args.get(1).map(|s| s.as_str()) {
        Some("dump") => {
            let out = Path::new(&args[3]);
            fs::create_dir_all(out).unwrap();
            replay::<E>(Path::new(&args[2]), |k, e| write_dump(&e.dump(), &out.join(format!("{k}.json"))));
        }
        Some("bench") => {
            let (stream, (c, r), _) = read_rec(Path::new(&args[2]));
            let n: usize = args[3].parse().unwrap();
            let mut e = E::new(c, r, 10000);
            let t = Instant::now();
            for _ in 0..n {
                e.feed(&stream);
            }
            let secs = t.elapsed().as_secs_f64();
            std::hint::black_box(e.dump().cursor);
            println!("MBps {:.2}", (stream.len() * n) as f64 / 1e6 / secs);
        }
        Some("scroll") => {
            let data = fs::read(&args[2]).unwrap();
            let p = |i: usize| args[i].parse::<usize>().unwrap();
            let mut e = E::new(p(3), p(4), p(5));
            for chunk in data.chunks(65536) {
                e.feed(chunk);
            }
            let d = e.dump();
            println!("history {:?}", d.history);
        }
        Some("roundtrip") => {
            let out = Path::new(&args[3]);
            fs::create_dir_all(out).unwrap();
            let mut last: Option<(Vec<u8>, usize, usize)> = None;
            let mut none = false;
            replay::<E>(Path::new(&args[2]), |_, e| {
                let d = e.dump();
                match e.serialise() {
                    Some(b) => last = Some((b, d.cols, d.rows)),
                    None => none = true,
                }
            });
            if none {
                println!("no-serialiser");
                std::process::exit(3);
            }
            let (bytes, c, r) = last.unwrap();
            fs::write(out.join("serial.bin"), &bytes).unwrap();
            let mut f = E::new(c, r, 10000);
            f.feed(&bytes);
            write_dump(&f.dump(), &out.join("rt.json"));
        }
        _ => {
            eprintln!("{usage}");
            std::process::exit(2);
        }
    }
}

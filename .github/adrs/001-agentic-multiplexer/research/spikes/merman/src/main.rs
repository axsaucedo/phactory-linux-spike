// The trial: Mermaid blocks through merman, drawn by ph-view's own code. Not part of ph.
//   merman-spike draw OUT FILE...    every ```mermaid block of the files as OUT/<name>-<n>.png, with counts
//   merman-spike time FILE...        read, lay out and draw each block 10 times, the median
//   merman-spike errors OUT          blocks that cannot be drawn: what merman says, and how the page could say it
// Without the feature `merman` it draws each block as ph-view does today, as code: that build is
// what the size of the other is compared with.
#![allow(dead_code)]

// ph-view's source as it is, not a copy. The viewer keeps its drawing private, and what is included
// after it stands in the same module, so nothing of the viewer had to change for the trial.
#[path = "../../../../../../../view/src/code.rs"]
mod code;
#[path = "../../../../../../../view/src/page.rs"]
mod page;
mod md {
    include!("../../../../../../../view/src/md.rs");
    include!("png.rs");
    #[cfg(feature = "merman")]
    include!("mermaid.rs");
}

use page::Theme;
use std::path::{Path, PathBuf};

const THEME: Theme = Theme { lead: [(176, 112, 255), (0, 176, 255), (255, 94, 135)] };
/// The page of the viewer's golden pictures, at the two pixels a number of a Retina display.
const WIDE: usize = 760;
const U: f64 = 2.0;

/// The blocks of a file: its name with a number, and the source.
fn blocks(files: &[String]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f}: {e}"));
        let path = Path::new(f);
        // Two guides have the same name, so the folder is part of it.
        let name = if path.extension().is_some_and(|e| e == "mmd") { path.file_stem() } else { path.parent().and_then(|p| p.file_name()) };
        let name = name.unwrap().to_string_lossy().into_owned();
        if path.extension().is_some_and(|e| e == "mmd") {
            out.push((name, text));
            continue;
        }
        for (i, b) in text.split("\n```mermaid\n").skip(1).enumerate() {
            out.push((format!("{name}-{}", i + 1), b.split("\n```").next().unwrap().to_string()));
        }
    }
    out
}

fn empty() -> md::Md {
    md::Md::new("", Path::new("."), (WIDE as f64 * U) as usize, U, THEME).unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(what) = args.first() else { return println!("draw, time or errors") };
    match what.as_str() {
        "draw" => draw(&PathBuf::from(&args[1]), &blocks(&args[2..])),
        #[cfg(feature = "merman")]
        "time" => time(&blocks(&args[1..])),
        #[cfg(feature = "merman")]
        "errors" => errors(&PathBuf::from(&args[1]), &blocks(&args[2..])),
        _ => println!("draw, time or errors"),
    }
}

fn save(md: &md::Md, to: &Path) {
    let high = md.map.height.ceil() as usize;
    let px = md.strip(0.0, high, true);
    std::fs::write(to, md::png(px, (WIDE as f64 * U) as usize, high).unwrap()).unwrap();
}

#[cfg(not(feature = "merman"))]
fn draw(out: &Path, blocks: &[(String, String)]) {
    for (name, source) in blocks {
        let md = md::Md::new(&format!("```mermaid\n{source}\n```"), Path::new("."), (WIDE as f64 * U) as usize, U, THEME).unwrap();
        save(&md, &out.join(format!("{name}.png")));
    }
}

#[cfg(feature = "merman")]
fn draw(out: &Path, blocks: &[(String, String)]) {
    let maker = md::Diagrams::new(U);
    for (name, source) in blocks {
        println!("== {name}");
        match maker.layout(source, WIDE as f64 - 60.0) {
            Ok(list) => {
                let mut md = empty();
                let k = md.diagram(&list);
                println!("{}", md::report(&list, k));
                save(&md, &out.join(format!("{name}.png")));
            }
            Err(e) => println!("not drawn: {e}"),
        }
    }
}

#[cfg(feature = "merman")]
fn time(blocks: &[(String, String)]) {
    use std::time::Instant;
    let t = Instant::now();
    let maker = md::Diagrams::new(U);
    println!("set up once: {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        (v[4] + v[5]) / 2.0
    };
    for (name, source) in blocks {
        let (mut first, mut lay, mut put, mut px) = (0.0, Vec::new(), Vec::new(), Vec::new());
        for i in 0..10 {
            let t = Instant::now();
            let list = maker.layout(source, WIDE as f64 - 60.0).unwrap();
            lay.push(t.elapsed().as_secs_f64() * 1e3);
            if i == 0 {
                first = lay[0];
            }
            let mut md = empty();
            let t = Instant::now();
            md.diagram(&list);
            put.push(t.elapsed().as_secs_f64() * 1e3);
            let t = Instant::now();
            std::hint::black_box(md.strip(0.0, md.map.height.ceil() as usize, true));
            px.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let (a, b, c) = (median(lay), median(put), median(px));
        println!("{name}: read and lay out {a:.2} ms (the first {first:.2}), shapes and labels {b:.2} ms, into the page {c:.2} ms, all {:.2} ms", a + b + c);
    }
}

#[cfg(feature = "merman")]
fn errors(out: &Path, blocks: &[(String, String)]) {
    let maker = md::Diagrams::new(U);
    for (name, source) in blocks {
        println!("== {name}");
        match maker.layout(source, WIDE as f64 - 60.0) {
            Ok(list) => println!("no error: a {} with {} groups", list.family(), list.groups().len()),
            Err(e) => {
                println!("{e}");
                save(&md::failed(&e, source, (WIDE as f64 * U) as usize, U, THEME), &out.join(format!("{name}.png")));
            }
        }
    }
}

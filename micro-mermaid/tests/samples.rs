// The rules of the layout on the diagrams of the trial, 36 of kaos and 85 of strangers among them. Those
// stay with its reports in the design record and are not in the crate: many are other people's. So this
// file is only of use where that record is, and rules.rs beside it needs nothing.
mod help;
use help::*;
use micro_mermaid::draw;

fn samples() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/adrs/001-agentic-multiplexer/research/spikes/micro-mermaid/samples")
}

#[test]
fn a_broken_source_is_an_error_and_not_a_crash() {
    let dir = samples();
    for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        let source: Vec<char> = std::fs::read_to_string(f).unwrap().chars().collect();
        for i in 0..source.len() {
            let (a, b) = (&source[..i], &source[i + 1..]);
            for odd in ["", "\n", "\"", "é→&a→<", "end", "["] {
                let text: String = a.iter().copied().chain(odd.chars()).chain(b.iter().copied()).collect();
                let _ = draw(&text, 1e6, &|t, _| (t.len() as f64, 17.0));
            }
        }
        let _ = draw(&source.iter().collect::<String>(), 1.0, &|_, _| (0.0, 0.0)).unwrap();
    }
}

#[test]
fn all_diagrams_of_kaos_are_drawn() {
    let dir = samples().join("kaos");
    let files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "mmd")).collect();
    assert_eq!(files.len(), 36);
    for f in files {
        let source = std::fs::read_to_string(&f).unwrap();
        let d = place(&source);
        no_faults(&d, &source);
        assert!(d.left_out.is_empty(), "{}: {:?}", f.display(), d.left_out);
    }
}

/// The fresh blocks are other people's, and what the test on them showed to be missing and small is
/// read now. The 14 that are left are 13 of other kinds and one with shapes that are not drawn.
#[test]
fn the_fresh_blocks_that_are_drawn_have_no_faults() {
    let dir = samples().join("fresh");
    let files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "mmd")).collect();
    let mut drawn = 0;
    for f in &files {
        let source = std::fs::read_to_string(f).unwrap();
        if let Ok(d) = draw(&source, 700.0, &|t, _| (t.chars().count() as f64 * 8.0, 17.0)) {
            no_faults(&d, &source);
            drawn += 1;
        }
    }
    assert_eq!((files.len(), drawn), (85, 71));
}

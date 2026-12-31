// Link the prebuilt static libghostty-vt that `make setup` puts in
// deps/ghostty-vt (the version and checksum are pinned in the Makefile).
// GHOSTTY_DIR overrides the folder, for trying another release by hand.
// Nothing is downloaded here: a build never touches the network.
fn main() {
    println!("cargo:rerun-if-env-changed=GHOSTTY_DIR");
    let dir = std::env::var("GHOSTTY_DIR")
        .unwrap_or_else(|_| format!("{}/deps/ghostty-vt", std::env::var("CARGO_MANIFEST_DIR").unwrap()));
    let lib = format!("{dir}/lib/libghostty-vt.a");
    if !std::path::Path::new(&lib).exists() {
        panic!("{lib} is missing: run `make setup` first");
    }
    println!("cargo:rerun-if-changed={lib}");
    println!("cargo:rustc-link-search=native={dir}/lib");
    println!("cargo:rustc-link-lib=static=ghostty-vt");

    // The list of plugins (src/added.rs), a file for each: all of them in one, each after a line with its name.
    println!("cargo:rerun-if-changed=plugin-list");
    let mut names: Vec<_> = std::fs::read_dir("plugin-list").unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| !n.contains('.')).collect();
    names.sort();
    let all: String = names.iter().map(|n| format!("\n== {n}\n{}", std::fs::read_to_string(format!("plugin-list/{n}")).unwrap())).collect();
    std::fs::write(format!("{}/plugin-list", std::env::var("OUT_DIR").unwrap()), all).unwrap();
}

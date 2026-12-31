fn main() {
    let dir = format!("{}/../../../../../../../deps/ghostty-vt/lib", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=ghostty-vt");
}

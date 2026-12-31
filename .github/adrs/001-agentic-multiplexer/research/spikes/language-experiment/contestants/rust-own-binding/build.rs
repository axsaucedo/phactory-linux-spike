// Link the prebuilt static libghostty-vt from GHOSTTY_DIR/lib (see build.sh).
fn main() {
    println!("cargo:rerun-if-env-changed=GHOSTTY_DIR");
    let dir = std::env::var("GHOSTTY_DIR").expect("set GHOSTTY_DIR to the libghostty-vt install (see build.sh)");
    println!("cargo:rerun-if-changed={dir}/lib/libghostty-vt.a");
    println!("cargo:rustc-link-search=native={dir}/lib");
    println!("cargo:rustc-link-lib=static=ghostty-vt");
}

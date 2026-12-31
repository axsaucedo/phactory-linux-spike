# The library of Ghostty comes ready made only for the Mac, so here it is built from its source.
set -e; mkdir -p out src; curl -fsSL https://release.files.ghostty.org/libghostty-vt/1.1.0/libghostty-vt-1.1.0.tar.gz | tar xz -C src --strip-components 1; cd src; ls; cat README* 2>/dev/null | head -60
v=$(grep -oE 'minimum_zig_version *= *"[^"]+' build.zig.zon | grep -oE '[0-9][^"]*'); echo "zig $v"
mkdir ../zig; curl -fsSL https://ziglang.org/download/$v/zig-x86_64-linux-$v.tar.xz | tar xJ -C ../zig --strip-components 1
../zig/zig build --help | grep -iE 'vt|simd|strip' || true
../zig/zig build -Demit-lib-vt=true -Doptimize=ReleaseFast 2>&1 | tail -30 || true
find zig-out -type f | head -40; cp -R zig-out/* ../out/

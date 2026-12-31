# The library of Ghostty comes ready made only for the Mac, so here it is built from its source.
# For any x86 processor: without that, zig builds for the machine it runs on, and ph dies with "invalid opcode" on another.
set -eu; mkdir -p out src zig; curl -fsSL https://release.files.ghostty.org/libghostty-vt/1.1.0/libghostty-vt-1.1.0.tar.gz | tar xz -C src --strip-components 1
v=$(grep -oE 'minimum_zig_version *= *"[^"]+' src/build.zig.zon | grep -oE '[0-9][^"]*'); echo "zig $v"
curl -fsSL "https://ziglang.org/download/$v/zig-x86_64-linux-$v.tar.xz" | tar xJ -C zig --strip-components 1
cd src; ../zig/zig build -Demit-lib-vt=true -Doptimize=ReleaseFast -Dtarget=x86_64-linux-gnu -Dcpu=baseline
cp -R zig-out/* ../out/; ls -l ../out/lib

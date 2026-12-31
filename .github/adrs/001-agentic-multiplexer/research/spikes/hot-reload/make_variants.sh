#!/bin/sh
# Build the variant binaries the failure cases reload into, each a copy of
# this branch's crate with one change, under tmp/variants/<name>/ph.
set -e
WT=$(cd "$(dirname "$0")/../../../../../.." && pwd)
V=$WT/tmp/variants
mkdir -p "$V"
variant() { # name, then a perl substitution on a file
    name=$1 file=$2 expr=$3
    rm -rf "$V/src-$name"; mkdir -p "$V/src-$name"
    cp -R "$WT/src" "$WT/Cargo.toml" "$WT/Cargo.lock" "$WT/build.rs" "$WT/rust-toolchain.toml" "$WT/skills" "$V/src-$name/"
    perl -0pi -e "$expr" "$V/src-$name/$file"
    if cmp -s "$WT/$file" "$V/src-$name/$file"; then echo "variant $name: substitution did nothing"; exit 1; fi
    (cd "$V/src-$name" && GHOSTTY_DIR=$WT/deps/ghostty-vt CARGO_TARGET_DIR=$V/target cargo build --release --quiet)
    mkdir -p "$V/$name"; cp "$V/target/release/ph" "$V/$name/ph"
    echo "built $name"
}
# Panics at start when it takes over panes, after the handover check passed.
variant crash-at-start src/server.rs 's/(let handover = handover.and_then\(\|f\| crate::core::read_handover\(&f\)\);)/$1\n    if handover.is_some() { panic!("spike: crash while taking over"); }/'
# A new field in each pane's handover, with a default: old handovers read fine.
variant add-field-default src/core.rs 's/(struct HPane \{\n)/$1    #[serde(default)]\n    extra: u32,\n/; s/HPane \{ fd:/HPane { extra: 7, fd:/'
# The same new field without a default: an old handover is missing it.
variant add-field-no-default src/core.rs 's/(struct HPane \{\n)/$1    extra: u32,\n/; s/HPane \{ fd:/HPane { extra: 7, fd:/'
# A field removed: the new build ignores it in an old handover.
variant remove-field src/core.rs 's/    msg: String,\n    unseen: bool,\n    \/\/\/ Bytes/    unseen: bool,\n    \/\/\/ Bytes/; s/state: p.state.clone\(\), kind: p.kind.clone\(\), msg: p.msg.clone\(\),/state: p.state.clone(), kind: p.kind.clone(),/; s/\(p.state, p.kind, p.msg, p.unseen, p.here, p.agent\) = \(hp.state, hp.kind, hp.msg, hp.unseen,/(p.state, p.kind, p.unseen, p.here, p.agent) = (hp.state, hp.kind, hp.unseen,/'
# The handover format number raised.
variant handover-v2 src/core.rs 's/pub const HANDOVER: u32 = 1;/pub const HANDOVER: u32 = 2;/'
# The client protocol raised: the attached client meets a daemon it cannot talk to.
variant proto-3 src/proto.rs 's/pub const PROTO: u32 = 2;/pub const PROTO: u32 = 3;/'
# Bypass the handover check, to see the new build's own fallback (v2 meets v1).
cat > "$V/handover-v2-unchecked.sh" <<EOS
#!/bin/sh
[ "\$1" = handover-check ] && exit 0
exec "$V/handover-v2/ph" "\$@"
EOS
chmod +x "$V/handover-v2-unchecked.sh"; mkdir -p "$V/handover-v2-unchecked"; ln -sf "$V/handover-v2-unchecked.sh" "$V/handover-v2-unchecked/ph"

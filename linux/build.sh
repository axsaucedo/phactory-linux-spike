# ph, its runner and its notifier, built on Linux and packed for the machines that play the workflows. The library comes from the first run.
mkdir -p out deps/ghostty-vt; cp -R library/lib deps/ghostty-vt/; echo 1.1.0 > deps/ghostty-vt/VERSION
build() { n=$1; shift; cargo build --release --locked --message-format short "$@" > out/$n.log 2>&1; c=$?; echo "== $n: exit $c, errors $(grep -cE ': error(\[|:)' out/$n.log)"; grep -E 'error|undefined' out/$n.log | cut -c1-220 | head -70; return $c; }
bad=0; build ph || bad=1; build tools --manifest-path tools/runner/Cargo.toml --target-dir target/tools || bad=1; build notifier --manifest-path helper/Cargo.toml --target-dir target/helper || bad=1
[ $bad = 0 ] && tar czf built.tgz target/release/ph target/tools/release/runner target/tools/release/phfake target/helper/release/phactory-notify deps/ghostty-vt/VERSION

# Each part by itself, so that one that fails hides no other. Nothing is linked here, so an empty library is enough.
mkdir -p out deps/ghostty-vt/lib; ar rcs deps/ghostty-vt/lib/libghostty-vt.a; echo 1.1.0 > deps/ghostty-vt/VERSION
printf '#!/bin/sh\n[ "$1" = -k ] && shift\nexec flock "$@"\n' | sudo tee /usr/local/bin/lockf > /dev/null; sudo chmod +x /usr/local/bin/lockf
make editor-source > out/fetch.log 2>&1; echo "fetch of the editor: $?"
part() { n=$1; shift; cargo check --keep-going --message-format short "$@" > out/$n.log 2>&1; c=$?
  echo "== $n: exit $c, errors $(grep -cE ': error(\[|:)' out/$n.log)"; grep -E ': error(\[|:)' out/$n.log | sed -E 's/.*: (error[^:]*: .*)/\1/' | sort | uniq -c | sort -rn | head -40; }
part ph --locked --all-targets
part tools --locked --manifest-path tools/runner/Cargo.toml --target-dir target/tools
part notifier --locked --manifest-path helper/Cargo.toml --target-dir target/helper
part diagrams --locked --manifest-path micro-mermaid/Cargo.toml --target-dir target/mermaid
(cd deps/md-editor && part_out=1 cargo check --keep-going --message-format short > ../../out/md-editor.log 2>&1); echo "== md-editor errors $(grep -cE ': error(\[|:)|^error' out/md-editor.log)"; grep -E 'error' out/md-editor.log | cut -c1-200 | sort | uniq -c | sort -rn | head -20
at=$(sed -n 's/^FLOOR_AT *:= *//p' Makefile); from=$(sed -n 's/^FLOOR_FROM *[:?]*= *//p' Makefile); git clone -q "$from" deps/phactory-floor && git -C deps/phactory-floor checkout -q $at; mkdir -p deps/phactory-floor/deps; ln -sfn ../../md-editor deps/phactory-floor/deps/md-editor
part floor --locked --manifest-path deps/phactory-floor/Cargo.toml --target-dir target/floor
exit 0

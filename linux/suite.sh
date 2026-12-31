# ph and its test runner built on Linux, and the workflows once, cut off after 9 minutes. The library comes from the run before.
mkdir -p out tmp deps/ghostty-vt target/helper/release; cp -R library/lib deps/ghostty-vt/; echo 1.1.0 > deps/ghostty-vt/VERSION
printf '#!/bin/sh\n[ "$1" = -k ] && shift\nexec flock "$@"\n' | sudo tee /usr/local/bin/lockf > /dev/null; sudo chmod +x /usr/local/bin/lockf
sudo apt-get install -y -qq zsh tmux fzf > out/apt.log 2>&1
build() { n=$1; shift; cargo build --release --locked --message-format short "$@" > out/$n.log 2>&1; echo "== $n: exit $?, errors $(grep -cE ': error(\[|:)' out/$n.log)"; grep -E 'error|undefined' out/$n.log | cut -c1-220 | head -70; }
build ph; build tools --manifest-path tools/runner/Cargo.toml --target-dir target/tools
[ -x target/release/ph ] && [ -x target/tools/release/runner ] || exit 0
target/release/ph --version
timeout -k 10 540 make test-quick -o build-quick -o tools PH=target/release/ph JOBS=6 ONLY="$(ls tests/workflows/*.wf | sed 's|.*/||; s|[.]wf$||' | paste -sd, -)" > out/suite.log 2>&1; echo "suite: exit $?"
tail -5 out/suite.log | cut -c1-300; cp tmp/test-quick.json out/ 2>/dev/null; exit 0

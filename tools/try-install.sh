#!/bin/sh
# Installs ph as a stranger would: a clone of what is committed here and a home folder of its own, ~/.ph-stranger-PID, which goes at the end
# (KEEP=1 leaves it). It says ok or ✕ for each thing that has to be so, and builds all of ph, so it is run by hand:
#     ph heavy sh tools/try-install.sh
#     FLOOR_FROM=FOLDER FLOOR_AT=COMMIT ph heavy sh tools/try-install.sh     with a Floor that is not public yet
# Not fresh: Rust and its crates come from your own ~/.cargo and ~/.rustup, without the network, and Ghostty's library from deps/ here. The
# editor, its engines and the Floor are fetched from GitHub with no login. The phantom is a stand-in, and the window is the terminal of the
# test runner, whose keys count as those of a person, as in every workflow. Your own ph and your own home are not touched.
set -u
here=$(cd "$(dirname "$0")/.." && pwd) real=$HOME home=$HOME/.ph-stranger-$$ log=$here/tmp/try-install.log bad=0
mkdir -p "$here/tmp" "$home/.local/bin" && : > "$log" || exit 1
[ -n "${KEEP:-}" ] || trap 'rm -rf "$real/.ph-stranger-$$"' EXIT
trap 'exit 1' INT TERM HUP
for v in $(env | sed -n 's/^\(PH_[A-Z_]*\)=.*/\1/p'); do unset "$v"; done
export CARGO_HOME="${CARGO_HOME:-$real/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$real/.rustup}" CARGO_NET_OFFLINE=true GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0
export HOME="$home" PATH="$home/.local/bin:$CARGO_HOME/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin" PH_NO_PHANTOM=1
ph=$home/phactory put=$home/.local/share/ph floor=$home/.local/share/ph/shipped/floor

is() { what=$1; shift; echo "== $what" >> "$log"; if "$@" >> "$log" 2>&1; then echo "ok $what"; else echo "✕ $what"; bad=1; fi; }
# make uninstall deletes, so nothing of make runs with another home than the stranger's.
make_there() { case $HOME in "$real"/.ph-stranger-[0-9]*) make -j1 -C "$ph" "$@" > "$home/said" 2>&1; code=$?; cat "$home/said"; return $code ;; *) echo "HOME is $HOME: not run"; return 1 ;; esac; }
install() { make_there install ${FLOOR_FROM:+"FLOOR_FROM=$FLOOR_FROM"} ${FLOOR_AT:+"FLOOR_AT=$FLOOR_AT"}; }
# Without a network, and with a pin that has moved since.
offline() { (unset FLOOR_FROM; export https_proxy=http://127.0.0.1:9 http_proxy=http://127.0.0.1:9; make_there install FLOOR_AT=0000000000000000000000000000000000000000) && [ "$(grep -c 'cannot be fetched from https' "$home/said")" = 1 ] && ! grep -q 'fatal' "$home/said" && [ "$(sum)" = "$had" ]; }
sum() { find "$floor" -type f -exec shasum {} + | sort; }
workflow() { PH_BIN=$home/.local/bin/ph PH_RUNNER_TMP=$home/tmp "$ph/target/tools/release/runner" run --daemon-cmd "$home/.local/bin/ph daemon {sock} {state} {log} {restore}" --workflows "$ph/tools/try-install" --only "$1" --all yes; }
fetched() { [ -x "$floor/target/release/board" ] && [ "$(git -C "$ph/deps/phactory-floor" rev-parse HEAD)" = "${FLOOR_AT:-$(sed -n 's/^FLOOR_AT *:= *//p' "$ph/Makefile")}" ]; }
# The ph of that home, by its own folder, as a person has it: there no variable of a test counts.
own() {
    mkdir -p -m 700 "$home/.ph" && { ph daemon "$home/.ph/ph.sock" "$home/.ph/layout.json" "$home/.ph/log.jsonl" & } && d=$!
    n=0; until ph ls > /dev/null 2>&1 || [ $n = 100 ]; do n=$((n + 1)); sleep 0.1; done
    ph set panel=floor > "$home/seen-own" 2>&1; code=$?; cat "$home/seen-own"; ph kill-server --force; wait "$d"; return $code
}
clean() { ! sed "s|$home||g" "$home"/seen-* | grep -n "$real/"; }
gone() { grep -q '/.ph is yours' "$home/said" && [ ! -e "$put" ] && [ "$(ls -A "$home/.local/bin")" = phactory-metrics ] && [ -d "$home/.ph" ]; }
other() (
    cd "$ph/deps/phactory-floor" && sed -i '' '/^name = "phactory-floor"/,/^version/s/0\.1\.0/9.9.9/' Cargo.toml Cargo.lock && cargo build --release --quiet --target-dir target &&
        cp -R "$floor" "$home/floor-2" && cp target/release/board "$home/floor-2/target/release/board"; code=$?; git checkout -q Cargo.toml Cargo.lock; exit $code
)

is "a clone of what is committed here" git clone -q "$here" "$ph"
mkdir -p "$ph/deps" && cp -R "$here/deps/ghostty-vt" "$ph/deps/" || exit 1
is "make install, with no login" install
is "the Floor is in place, at ${FLOOR_AT:-the pin}" fetched
had=$(sum)
is "the tools of the tests" make_there tools
[ $bad = 0 ] || { echo "The rest needs these: $log"; exit 1; }
echo 0.1.0 > "$home/build"
if [ -x "$real/.local/bin/phactory-metrics" ]; then cp "$real/.local/bin/phactory-metrics" "$home/metrics"; else
    echo "   phactory-metrics is not installed here: a stand-in of three lines"
    printf '#!/bin/sh\n[ "$1" = can ] && exit 0\n[ "$1" = floor ] && read -r _\n' > "$home/metrics"; chmod +x "$home/metrics"
fi
is "ph set panel=floor in its own ~/.ph" own
is "the Floor opens beside the phantom" workflow 1-opens
is "s opens the metrics, and without them it opens nothing and the Floor goes on" workflow 2-metrics
is "a yes with a comment is at the phantom once, and the Floor says that it has it" workflow 3-answer
is "another build of the Floor" other
is "it is there when the Floor is opened anew, and ph is the same process" workflow 4-another-build
is "make install without a network, with a pin that has moved: one sentence, and the Floor stays" offline
rm -rf "$ph/deps/phactory-floor" "$ph"/shipped/floor/bin "$ph"/shipped/floor/target "$ph"/shipped/floor/*.py
is "the same from a clone that never had the Floor" offline
is "that Floor opens" workflow 1-opens
is "what was shown has no path of this Mac" clean
is "make uninstall" make_there uninstall
is "nothing of ph, the Floor or the editor is left but ~/.ph, and it says so" gone
echo "   Left for your own hand: a yes with your own keyboard, in Ghostty."
[ $bad = 0 ] && echo "All is as it should be." || echo "What went wrong is in $log"
exit $bad

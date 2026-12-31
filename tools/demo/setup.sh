#!/bin/sh
# Made-up sessions in the staging copy (ph --dev), to try the sidebar, hiding and the phantom by hand. Run it from any
# terminal; run it again to begin anew. Then tools/demo/later.sh, while you watch.
#
# Every agent here is phfake under the name of claude: no model runs, and the real ph is not touched. All commands go to the
# staging copy's own binary, also the `ph needs` that a stand-in runs in its pane: in the first demo that ran nothing, so
# no question ever came. PH_DEMO is another ph to do it in, for the workflow dm01.
set -u
unset PH_PANE # in a pane too this is him: what another session closes stays on the list of what waits
PH=${PH_DEMO:-$HOME/.local/bin/ph-dev}
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
D=${PH_DEMO_DIR:-$ROOT/tmp/demo-sessions}
FAKE=${PH_FAKE:-$ROOT/target/tools/release/phfake}
[ -x "$PH" ] || { echo "no $PH: run make dev-reinstall first"; exit 1; }
[ -x "$FAKE" ] || { echo "no $FAKE: run make tools first"; exit 1; }

mkdir -p "$D/bin" "$D/claude"
for f in phactory engine seed-garden harness; do mkdir -p "$D/$f/.git"; done
# A new file, never written over: macOS kills a program whose file changes under it.
rm -f "$D/bin/claude" && cp "$FAKE" "$D/bin/claude"

for s in phactory engine seed-garden harness sound water docs; do "$PH" close "$s" >/dev/null 2>&1; done

# new NAME FOLDER ABOUT [--hidden]
new() {
    name=$1 folder=$2 about=$3; shift 3
    "$PH" new --no-focus "$@" -n "$name" -c "$D/$folder" --about "$about" --env PH_BIN="$PH" --env CLAUDE_CONFIG_DIR="$D/claude" \
        "$D/bin/claude" agent --session-id "demo-$name" >/dev/null || exit 1
}
new phactory phactory "the guide, ends at part 3"
new engine engine "round 2, ends at a playable level"
new seed-garden seed-garden "the beds, ends at 10 plants"
new sound engine "the mixer, ends at tests green" --hidden
new water engine "water, ends at 60 frames" --hidden
# This one is to die, and its pane is to stay: so it runs in a shell.
"$PH" new --no-focus -n harness -c "$D/harness" --about "the wrapper's tools" --env CLAUDE_CONFIG_DIR="$D/claude" /bin/sh >/dev/null || exit 1
"$PH" send harness "'$D/bin/claude' agent --session-id demo-harness" --enter
"$PH" new --no-focus -n docs -c "$D/phactory" >/dev/null || exit 1
"$PH" wait phactory engine seed-garden harness sound water --all --state idle --timeout 20 >/dev/null || { echo "a session did not start; see ph --dev ls"; exit 1; }

"$PH" send phactory,harness,sound,water work --enter
"$PH" send engine "needs May round 2 start as proposed? It downloads nothing." --enter
"$PH" send seed-garden work --enter
"$PH" send seed-garden finish --enter
"$PH" set sidebar=on side=waiting

# A new ph only writes down which notifications it would send, so none came in the first trial.
if "$PH" set mode=on wait=2 >/dev/null; then
    echo "Notifications are on in the staging copy now. Off again: ph --dev set mode=log"
else
    echo "Notifications stay off, for the reason above: no banner will come."
fi
cat <<'T'
There are: phactory, engine, seed-garden, harness and docs in tabs, sound and water hidden.
 1. alt-0: the phantom, and its colour rises. alt-0 again: back.
 2. C-a m, then Tab: what waits, your tabs, and back. History is under what waits.
 3. C-a w and type: wat. Enter visits water, which is hidden.
 4. C-a b there: it has a tab. C-a b again: hidden, and you are where you were.
 5. tools/demo/later.sh in another terminal: water asks, harness breaks off, sound finishes.
 6. ph focus --waiting, again and again: to each that waits.
T

#!/bin/sh
# Three files in popups over what you are doing, one after the other. Run it in a pane of ph.
# It only asks your ph for popups, and fetches one Neovim plugin into tmp/ of this
# repository, not into your config. q or Escape closes a popup and the next one opens.
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../.." && pwd); cd "$root" || exit 1
[ -n "$PH_PANE" ] || { echo "run this in a pane of ph"; exit 1; }
ph ls > /dev/null || exit 1
r=$root/tmp/render-markdown.nvim; rev=d0eec75532054052517b493f70d9e804fb40a35c
[ -d "$r" ] || { echo "fetching render-markdown.nvim into tmp/"; mkdir -p tmp; git clone -q https://github.com/MeanderingProgrammer/render-markdown.nvim "$r" && git -C "$r" checkout -q $rev; } || exit 1
echo "1 of 3: a Markdown file. ] and [ go from heading to heading, / searches, Enter on a link follows it."
echo "        Press c to leave a note on a line, and s to have the file beside this pane."
"$here/view" adrs/features.md --wait
echo "2 of 3: code, at a line."
"$here/view" src/notify.rs --line 137 --wait
echo "3 of 3: what the last commits changed in adrs/engine.md."
"$here/view" --diff "$(git log -3 --format=%h -- adrs/engine.md | tail -1)" adrs/engine.md --wait
echo "That is all. The notes you left are printed above, as an agent would get them."

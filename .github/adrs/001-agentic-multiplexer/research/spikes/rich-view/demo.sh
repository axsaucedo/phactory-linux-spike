#!/bin/sh
# Three pages in popups, one after the other. Run it in a pane of `ph --dev`, after
# `make dev-reinstall` in this worktree. q closes a page and the next one opens.
cd "$(dirname "$0")/../../../../../.." || exit 1 # the repository
[ -n "$PH_PANE" ] || { echo "run this in a pane of ph --dev"; exit 1; }
ph help view > /dev/null 2>&1 || { echo "this ph has no view: run it in ph --dev, after make dev-reinstall here"; exit 1; }
keys="j k or the wheel, space and b a page, g G the ends, ] [ headings, / search, drag to copy, c a note, q close"
echo "$keys"; echo
echo "1 of 3: Markdown with wide tables, drawn by our own renderer. Click a link at the top."
ph view --rich adrs/features.md --wait; echo
echo "2 of 3: your review page, drawn by the system's WebKit. Tick a box or type a comment."
echo "        It is a copy with a memory of its own: your answers are in your browser, and what you do here is gone when you close it."
ph view --rich docs/review.html --wait; echo
echo "3 of 3: a page with a picture, and things to try on it."
ph view --rich .github/adrs/001-agentic-multiplexer/research/spikes/rich-view/demo/picture.md --wait; echo
echo "That is all. The notes you left are printed above, as an agent would get them."

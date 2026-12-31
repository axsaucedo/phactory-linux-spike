# The hot reload spike's code (not taken)

**What it was.** The first measurement of whether ph could be upgraded without losing sessions, at three levels: a script that rebuilds and restarts, the daemon re-executing itself with its ptys handed over, and a host process per pane (on paper only). Its report has been in main since then, at `research/spikes/hot-reload/`; this folder keeps the code that produced the numbers, which was never merged.

**Why it was not taken.** It was a spike: 308 lines in `core.rs`, `client.rs`, `main.rs` and `server.rs` against a main that has since been split and grown. Both later builds of `ph reload` were written afresh with it as the map.

**What it taught.** Nothing measured was lost through a reload at level 2, and the client was blank for 24 to 114 ms. Its line count became the estimate quoted to the owner for the real thing, which then came out three times larger (see `reload-full`).

## Its commits

Branch `spike/hot-reload`, from `e7b7f96`. They are in main's history through the merge of this folder.

- `667a186` feat(spike): hot reload by re-exec, keeping every pane's program and pty
- `a8b4da9` test(spike): python helpers to drive daemons and the client for the hot reload spike
- `ab45f35` fix(spike): no typed key lost and no client dropped across a reload
- `4264ed5` fix(spike): adopted pty masters close on exec again
- `c9ca21f` test(spike): x01 workflow and a ph reload command for hot reload
- `5d6e85a` docs(spike): hot reload report, raw measurements and the scripts behind them

## The code

`code.patch` is everything the branch changed outside its own spike folder, against `e7b7f96`: 533 lines. Read it, or try `git apply --3way code.patch` on a branch from that commit.

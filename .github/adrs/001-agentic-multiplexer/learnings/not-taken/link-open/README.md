# ph opening a link itself, with alt+click (a spike, kept for the backlog)

**Not taken yet.** The owner asked on 2026-12-25 whether a click on a folder's link could open it in Neovim instead of VS Code, and then: "Run a spike for B to see if it could be minimal, then lets review, and most likely we add it to the todo / backlog". Links passing through to Ghostty (part A) is merged; this is part B.

**What it found.**
- ph always has the mouse, so Ghostty 1.4.0 opens a link only on shift+cmd+click, as with tmux and `mouse on`. For `vscode:` links Ghostty asks "Open Link from Terminal Output?" every time, and no setting for that was found.
- alt+click is free: Ghostty passes it on and ph uses it for nothing.
- The spike, about 120 lines: alt+click on a link or on a plain word with a `/` in it opens a folder in `nvim` in a popup and a file in `ph view` at its line; web addresses go to `open`; a program at `~/.ph/link`, if there is one, gets the link instead, and that is the only setting.
- Traps: passing any link to `open` would go round Ghostty's safety check, since a `.command` file would run (the spike does not); the daemon does not know his `$EDITOR`; over ssh a path can name the wrong local file; only one popup can be open at a time.

**State.** Workflow `x04-link-open` passes with stand-ins for `nvim` and `open`. His Neovim and a real mouse were not tried; `make lint` was not run on it and the module graph needs `make modgraph`.

**When to take it up.** If shift+cmd+click and Ghostty's question get in his way after a few days with part A. The full report is `research/spikes/link-open/REPORT.md`.

## Its commits

Branch `spike/link-open`, from `1728016`. They are in main's history through the merge of this folder.

- `abd6823` feat: spike, alt+click opens a link or a path in ph
- `5a4c2d1` docs: the spike's line count as counted

## The code

`code.patch` is everything the branch changed outside its own spike folder, against `1728016`: 266 lines. Read it, or try `git apply --3way code.patch` on a branch from that commit.

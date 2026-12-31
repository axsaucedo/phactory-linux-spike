# `ph reload`, cut down to panes (not taken)

**What it was.** `ph reload` handing over only what cannot be had another way: each pane's pty, its screen with scrollback and modes (also the shell's screen under an editor), what its program last said of itself, and the lock and listening socket. Everything else comes back from the saved layout or is learnt again, and the client reconnects by itself. 440 lines of code, 576 with comments, against a target of 400.

**Why it was not taken (2026-12-24).** The owner first parked it ("Leave it on its branch, and decide after a week of living in ph"), then decided: "we wont integrate the reload small into the main codebase". `ph --dev`, the staging copy in a Ghostty of its own, already lets him try a build without stopping his real session, so a reload would only save the one restart when a build is promoted.

**What it measured.** The window stood still for 71 to 82 ms (median, 20 panes). 30 reloads with 20 panes of 5,000 rows: memory 107 MB before, 122 after. Real Claude Code and Codex, logged out, through 6 reloads: pids, screens and input modes unchanged, a half-typed line carried on. A real Ghostty window with the shader through 3 reloads: the look and the logos came back. That last run found a real bug (a client gave up on a reload more than 5 s after the previous one), fixed on the branch.

**What it lost on a reload, on purpose.** ph's own popups and lists, copy mode and a selection, a scrolled-back view, a drag, the copy buffer, colours a program set itself.

**What it taught.**
- "Hand over only what cannot be inferred" shrinks the standing rule from every field of the daemon to every field of a pane.
- A notification that is up must not be sent again, and one that was still due is decided again: it can come late, never twice.
- If this is ever wanted again, start from this branch and not from the full one.

## Its commits

Branch `feat/reload-small`, from `34d688e`. They are in main's history through the merge of this folder.

- `e3edb89` test: the runner can reload the daemon and swap the ph at its path, and the battery reloads it 200 times
- `fb2cfdc` build: make install moves ph into place, and make reinstall reloads the daemon
- `d92d707` feat: ph reload replaces the daemon with the installed ph and keeps every pane's program
- `8e78bd2` refactor: one wait before the exec, and a time limit on asking the new build
- `96731c1` docs: ph reload: the decision, the rule for Pane, the protocol and how to upgrade
- `5f6cb28` fix: clients are told of a reload only once the old daemon accepts no more
- `b955e9a` fix: a window comes back from every reload, however long after the last
- `b0e6e6e` fix: what connects as a reload begins is served, and each client is told once
- `d564559` Merge branch 'main' into feat/reload-small
- `9f28e2a` test: the reload part judges output by what the pane holds after every reload
- `484f356` Merge branch 'main' into feat/reload-small

## The code

`code.patch` is everything the branch changed outside its own spike folder, against `34d688e`: 2067 lines. Read it, or try `git apply --3way code.patch` on a branch from that commit.

# Plan: phase 0, "sit in it"

Status: **approved by the owner on 2026-12-21** ("proceed with phase 0"). We revisit it as we learn, and questions for him are raised as they come up.

## What phase 0 delivers

A `ph` he can run real work in, inside Ghostty: tabs and splits with his current keys, detach and attach, correct input in a split, a status mark per pane from the agent's own report, layout and agents restored after a crash or reboot, the same keys moving between panes and Neovim splits, basic `ph` commands, and a skill that teaches agents those commands.

Copy mode, zoom, the popup, notifications and the glow shader are later phases.

## Two steps, each one branch merged into main

**Step 1: the foundation.** The Rust daemon from the language experiment moves to the top of the repository as the `ph` crate, with our own binding and the input fix. The runner, the fake programs, the workflows and the battery move beside it and run from a Makefile. Nothing new is added. It is done when the experiment's 30 workflows and the full battery pass from `make test` and `make battery` on a stable Rust toolchain.

**Step 2: the client and the rest of phase 0.** The client that draws tabs, panes, the tab bar and the status line inside a real terminal. The `ph` commands. Restore with real agents resumed. Neovim-aware pane movement. The skill. It is done when the new workflows pass and the owner has run it.

## How it is verified

By workflows, as ADR-002 says. Each feature arrives with the workflows that prove it, written before or with the code:

- Open tabs and splits with his keys, and the layout and focus are what tmux gives for the same keys.
- Detach, kill the client, attach: every pane's screen and the layout are as before.
- Shift-enter, ctrl-enter and a three-line paste reach the right pane of a split unchanged, and nothing reaches the other pane.
- An agent works, asks for a permission, is answered, and finishes: the pane and its tab show each state, and unknown is never shown as idle.
- Kill the daemon, start it again: tabs, splits and window size return, and each agent is relaunched with its session id.
- Neovim in a pane with two splits: the movement key moves inside Neovim until its edge, then to the next pane.
- An agent runs `ph ls`, starts a pane, sends it text, waits for a state and reads the result.
- The client's drawn screen, read back through a real emulator, shows the tab bar, borders on all four sides and the right mark for each state.

A hidden set of workflows is kept away from the agents that build it. The battery runs before each step is merged. Real Claude Code and Codex are run in panes in a Ghostty window of our own before the owner is asked to try it.

What a machine cannot check, and the owner judges: how it looks and how it feels to type in.

## Who builds it

Opus and Sonnet workers, one step per brief, each in its own worktree, committing each logical change as it passes its checks.

## What the owner does

- Adds one condition to a shell rc that attaches to tmux, so a shell in a pane does not attach to tmux.
- Runs it, and marks each feature accepted or not in `TODO.md`.

## Phase 1, first step: scrollback, copy mode and zoom

Added 2026-12-21, after phase 0 was built. The owner asked us to keep going across phases and raise questions as they come. Phase 0's builder ranked "a plain shell pane has no scrollback" as the most likely reason to give up in the first ten minutes, so phase 1 starts there, before the rest of its list.

**What it delivers.** The wheel scrolls any pane's history. Copy mode with his vi keys copies to the system clipboard, and a mouse drag selects inside one pane only. `C-a z` zooms a pane to the whole tab and back. Fifteen minutes of real use in a Ghostty window of our own, with the small rough edges fixed and the rest ranked.

**How it is verified.** Workflows, as before: scroll a shell pane's history with the wheel and with keys and see the right lines drawn; enter copy mode, search, select across a wrapped line and a wide character, copy, and read the same text from the clipboard request the outer terminal receives; drag with the mouse in one pane of a split and get only that pane's text; zoom, type, unzoom, and the layout is as before. tmux is the reference for what copy mode's keys select.

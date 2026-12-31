# Zellij

Last read: 2026-12-22, source at `d4dbd0a` (2026-12-21), `CHANGELOG.md`, and the issues linked below. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are).

## What it is and who it is for

A mature Rust multiplexer for people who want tmux with visible key hints and less setup. Since 0.46 it also has an attention inbox for agents and a window of its own. Licence MIT. `[study]`

## Source

https://github.com/zellij-org/zellij. The full study is `research/codebases/zellij.md` in the design record.

## Architecture in brief

- **Pty and emulator:** the server owns both, one server per session. The emulator and, since November 2026, the parser are its own. `[study]`
- **Threads:** one per job (pty, screen, plugins, background jobs). One screen thread owns all tabs and panes. `[src]`
- **What a client gets:** escape codes in a terminal, or versioned frames of cells for its own window. `[study]`
- **Limit on drawing:** waits for 4 ms of quiet, 10 ms at most (`RENDER_MAX_DELAY` in `background_jobs.rs`). `[src]`
- **Protocol:** length and protobuf over a Unix socket. `[study]`
- **Input:** the client decodes, the server encodes again. `[study]`
- **Layout:** its own pane grid, with floating and stacked panes. `[study]`
- **Persistence:** a layout file every 60 seconds. Commands come back waiting for Enter. `[study]`
- **Tests:** snapshots, plus a whole-app harness in one process with scripted ptys. `[study]`

## Worth taking

Paths are in their repository.

- **Two kinds of output from one daemon.** The client says what it can take. Cell frames go out one at a time and wait for an acknowledgement. Read `zellij-utils/src/structured_render.rs` before we build a native window. `[study]`
- **Attention as candidates per pane.** Each source proposes a state and the highest wins. "Seen" needs the outer window to have focus. Read `zellij-utils/src/attention.rs` and `zellij-server/src/attention/tracker.rs`. `[study]`
- **Output soon after a key is treated as the answer to it.** Read `ECHO_WINDOW` (50 ms) in `zellij-server/src/screen.rs` when tuning a frame limit. `[src]`
- **A program can set its own resume command.** Read `zellij-server/src/pty.rs`. `[study]`
- **Compare two emulators cell by cell,** with a resize in the middle. Read `zellij-terminal/src/testing/differential.rs`. `[study]`
- **Check that a saved layout loads before keeping it.** See item 5 below. `[issue]`

## What we already took

Agent status from OSC 7501 with nothing installed, "highest state wins" for a tab, "seen" that depends on window focus, and key hints on the last row.

## What we do differently, and why

- **No emulator of our own.** Their longest list of bugs is wide characters, graphemes, colour replies and reflow.
- **One daemon for everything,** so there is no polling between sessions.
- **One prefix key, no modes.** Their default keys clash with programs, and [#1399](https://github.com/zellij-org/zellij/issues/1399) has been open since 2022.
- **No plugins.** About a quarter of their code is the plugin system. `[study]`
- **A slow client is skipped, then gets one fresh frame.** They disconnect it when a queue of 5,000 messages fills. `[study]`

## Fixed after users hit it

None of these has been followed up in phactory unless it says so.

1. **Colour replies typed into the shell.** An answer meant for a program arrived at the shell prompt instead, and broke `gh auth login`. Ours are answered inside the daemon, but a late answer can still reach the next program. [#5138](https://github.com/zellij-org/zellij/issues/5138) `[issue]`
2. **Asking for 256 palette colours at attach** leaked fragments on slow links. They now ask only when a program does. We ask for colours at attach too. [#5320](https://github.com/zellij-org/zellij/pull/5320) `[issue]`
3. **A pane frozen while scrolled back.** Its output was held until the view was at the bottom, and after a resize it never was. We hold the view, not the output, but a resize while scrolled deserves a workflow. [#5771](https://github.com/zellij-org/zellij/pull/5771) `[issue]`
4. **Control characters inside a paste.** Cleaning was done in several places and missed some. It is now done in one. [#6155](https://github.com/zellij-org/zellij/pull/6155) `[issue]`
5. **Saved layouts that would not load.** They now reload a layout before keeping it, and attaching to a live session no longer needs the file at all. [#5690](https://github.com/zellij-org/zellij/pull/5690) `[issue]`
6. **Copies over 6,140 bytes cut short** by an 8 KB limit on any OSC, while the screen said "copied". Check the clipboard limit in our library when we pass clipboard writes on. [#6062](https://github.com/zellij-org/zellij/pull/6062) `[issue]`
7. **Idle CPU from a one-second loop** that looked up commands and wrote metadata. They moved to events. [#5063](https://github.com/zellij-org/zellij/pull/5063) `[issue]`
8. **Flicker in programs that do not use synchronised output,** fixed by drawing at most every 10 ms. [#4100](https://github.com/zellij-org/zellij/pull/4100) `[issue]`
9. **A socket path that was too long made the session hang silently.** It is now an error that says so. [#4957](https://github.com/zellij-org/zellij/pull/4957) `[issue]`

## To revisit

- If we build a window: do we send it cells, as they do, or raw bytes for a second Ghostty terminal?
- [#3127](https://github.com/zellij-org/zellij/issues/3127) is still open about frequent disk writes. We save on every change, so watch for the same complaint.

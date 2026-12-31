# Side by side

Last read: 2026-12-22, at the commits on each tool's page. phactory is as of `5c862f1`, except the two drawing rows, which are of 2026-12-22.

This is the table from `research/architecture-review.md` in the design record, section 4, and this copy is the one we keep current. **(s)** means read in source on 2026-12-22. Everything else comes from the studies of 2026-12-20. When you change a tool's page, change its column here.

| | phactory | [tmux](tmux.md) | [Zellij](zellij.md) | [herdr](herdr.md) | [tuios](tuios.md) | [cmux-tui](cmux.md) |
|---|---|---|---|---|---|---|
| Owns pty and emulator | Daemon, both | Server, both (s) | Server, both | Server, both. In herdr-core a separate process holds the ptys (s) | Daemon, plus a second emulator per client | A process per terminal holds the pty (s) |
| Threads | One core thread; reader, writer and waiter per pane | One event loop (s) | One thread per job, one of them for all screens (s) | One main loop, one thread per pane that also parses | Many goroutines | Many threads (s) |
| What a client gets | Changed rows as escape codes | Escape codes written straight to its terminal | Escape codes, or cells for its own window | Changed rows of cells | Snapshot, then raw pane output | Raw output, or styled runs (s) |
| Limit on frames | 8 ms from the end of a frame that sent something, the first after a pause at once | Drops output when a client is behind, retries after 100 ms (s) | Waits for 4 ms of quiet, 10 ms at most (s) | 16 ms, one clock for all panes (s) | Frame rate, faster within 50 ms of a key (s) | One update per frame, length not found (s) |
| Honours synchronised output from a pane | Yes, for 1 second at most | Yes, for 1 second at most (s) | Yes (s) | Yes (s), with one [open bug](https://github.com/herdrdev/herdr/issues/2968) | Yes, with a time limit (s) | Not checked |
| Protocol | Length and JSON, one version number | Binary, one version number (s) | Length and protobuf | Length and bincode, plus JSON for scripts | Binary, plus JSON for scripts | JSON lines |
| Input decoded and encoded again | Daemon, by Ghostty's encoder | Server, own code | Client decodes, server encodes | Ghostty's encoder | Own code (s) | Not checked |
| Layout | Two-way split tree with ratios | Tree of cells, any number of children | Its own pane grid | Two-way split tree with ratios (s) | Two-way split tree with ratios (s) | Split tree |
| Saved | On every change | Never | Every 60 s | JSON file, with backups | About 2 s after a change | SQLite and a journal |
| Agent status from | OSC 7501 | OSC 7501, unreleased | OSC 7501, bells and notifications | Screen rules, some hooks, OSC 7501 unreleased | Hooks, then OSC 7501, then screen rules | Hooks |
| Tests | Workflows on the real binary | 413 shell scripts on the real binary (s) | Snapshots, plus a whole-app harness in one process | Rust tests on the real binary | Go tests, much end to end | Rust tests, not studied |

[Boo and zmx](boo-and-zmx.md) are not in the table. They pass one terminal through and have no layout.

## What the table says

- **We agree with the field** on a daemon that owns the ptys and the emulators, one owner for all state, and a split tree with ratios.
- **We differ on purpose** in sending escape codes, saving on every change, and taking status only from the agent's own report.
- **We no longer differ** in the frame limit and in synchronised frames. See [drawing](../concepts/drawing.md).

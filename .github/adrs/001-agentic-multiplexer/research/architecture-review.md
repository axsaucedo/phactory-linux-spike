# Architecture review

Written 2026-12-22 against `bf2110e`. No code in `src/` was changed. Each claim is marked **measured** (we ran it), **read** (we opened the source) or **reasoned**. The scripts and patches are in `spikes/architecture-review/`.

**Index:** [Verdicts](#verdicts) · [Fix these first](#fix-these-first-four-defects) · [1. Modules](#1-module-boundaries) · [2. core.rs](#2-corers) · [3. Go runner](#3-two-languages) · [4. Other tools](#4-against-the-mature-tools) · [5. Awkward parts](#5-the-ranked-awkward-parts) · [6. What was missed](#6-what-the-questions-missed) · [Order of work](#order-of-work) · [Not checked](#not-checked)

## Verdicts

The architecture is sound. One daemon, one core thread, Ghostty's emulator behind a thin binding, frames composed in the daemon, workflows as tests: keep all of it. What needs work is four defects at the edges, how often we draw, and the size of one file.

| Question | Verdict | Cost | When |
|---|---|---|---|
| 1. Module boundaries | **Keep.** `vt` is the door to the emulator, and `screen` is a set of helpers. Two small moves. | About 40 lines moved, low risk | When next touched |
| 2. `core.rs` | **Change.** Split into 5 child files, same struct, same thread. | 0 lines of logic, about 111 `pub(super)`, low risk | Before more of phase 1 |
| 3. Go runner | **Keep Go.** Fix one race in the fake program. | 2 lines moved | Now |
| 4. Approach against other tools | **Keep.** Two accidental differences to fix: no pause between frames, and signals left blocked in panes. | In the rows below | Now |
| 5a. Process lookups | **Change.** They are 50 to 80% of the cost of a frame at 22 panes. | About 35 lines, low risk | Now |
| 5b. The other eight awkward parts | 3 fix when touched, 4 leave, 1 with the feature that needs it | See section 5 | Later |
| 6a. Signals blocked in panes | **Defect.** Ctrl-C does not stop programs run from bash or sh. | 6 lines | Now |
| 6b. A panic outside a request ends the daemon | **Defect.** One wheel notch in a tiny window kills every pane. | About 15 lines | Now |
| 6c. An unreadable layout file is overwritten | **Defect.** | About 3 lines | Now |
| 6d. No pause between frames | **Defect.** A program printing in view runs 17 times slower. | About 20 lines | Now |

## Fix these first: four defects

We found these while checking the design. All four are **measured** on the binary built from this commit, with `sigmask.py`, `probes.py` and `lookups.py`.

**Ctrl-C and hangups are blocked in panes.** `server::run` blocks SIGTERM, SIGINT and SIGHUP for its signal thread. A comment there says panes get a clean mask from Rust's standard library. They do not: a pane's program starts with all three blocked. zsh clears the mask for its children, so nobody notices at its prompt. In bash or sh, and for a program started directly by `ph new`, Ctrl-C did nothing. Hangups are lost too: after `ph kill-server`, 22 of 23 process groups with background programs were still running. This is very likely the open TODO item "a program can outlive the daemon". The fix is to clear the mask before `setsid` in `pty::spawn`. herdr's pty library has that same line (read, `vendor/portable-pty/src/unix.rs:254`).

**A panic while handling typing, the mouse or a frame ends the daemon.** Only requests are guarded. We stacked two panes that use the mouse, made the window 5 rows high and sent one wheel notch. The daemon exited with code 101 at `core.rs:1868`, because a pane squeezed to no rows makes `clamp(0, -2)`. Lines 1914, 1915 and 2176 have the same shape. Fix the four lines, and put the guard that requests have around every message, the tick and the frame. A crash inside the C library would still get through.

**An unreadable layout file is overwritten.** `restore` says "starting empty", and the next change saves over the old file. One new required field in `Saved` would cost you your whole layout on an upgrade. Rename the file aside before starting empty.

**Nothing limits how often we draw.** Printing 200,000 lines took 0.26 s with no client and 4.66 s with one attached. The daemon drew 4,648 frames and sent 77 MB. The core thread was 98% busy, nearly all of it drawing frames nobody could see.

We tried the fixes for the mask, the crashing wheel line, the drawing and the lookups together in a copy (`proto.patch`, 67 lines added, 21 removed). All 59 workflows passed, 3 times in a row, with the fake program's race fixed (section 3). The general panic guard, the other three clamps and the layout rename are not in that patch.

| 22 panes in 8 tabs, 240x60 client | Now | With the patch |
|---|---|---|
| 200,000 lines with a client attached | 4.66 s | 0.28 s |
| Core thread busy during a flood | 98% | 12% |
| Core thread busy, 22 agents printing in bursts | 11 to 18% | 5% |
| Key to next frame, 22 quiet shells, median | 5 to 12 ms | 3 to 5 ms |

The machine was busy with other work (load 10 to 33 on 10 cores), so read the times as rough. Today's build ran 7 times and the final patch twice. The very first run of today's build had a median of 2.3 ms per key, so on a quiet machine typing may gain little. The flood numbers were steady across all runs.

**One trap.** Our first version counted every frame, and typing got slower (12 to 13 ms). A key makes an empty frame before its echo arrives, and that empty frame started the 8 ms wait. Only a frame that sent something may start it. herdr has an open issue about typing delay from a 16 ms limit of this kind (earlier study).

## 1. Module boundaries

**Verdict: keep.** `vt` is meant to be the one door to the emulator, and it is: every `unsafe` call into Ghostty is in `vt.rs`, and nothing else sees the C declarations (read). `screen` is not a layer above it. It is 118 lines of helpers that turn a terminal into text, redraw bytes or a dump. Sending everything through `screen` would add a file of pass-through functions and protect nothing.

| Module | What it uses from `vt` | Right? |
|---|---|---|
| `core` | Owns each `Terminal`; feeds, resizes and scrolls it; status callbacks; modes; keys | Yes, it is the owner |
| `draw` | Reads cells and styles for a frame | Yes. `Style` and `StyleColor` are our own plain types |
| `copy` | Reads cells by position, formats a selection, key names | Yes. It needs cells, not text |
| `input` | Key and modifier names, the key encoder | Yes. The encoder needs the pane's modes |
| `screen` | Reads cells, formats text | Yes |
| `main` | Makes a terminal for the hidden `ph screen-text` | Works, but belongs in `screen.rs` |

The other arrows:

- `stream -> layout` is only the `PaneId` type, and `draw -> screen` is only `sgr`. Both are fine.
- `agents -> pty` is right, but the name misleads. About 85 of the 188 lines in `pty.rs` look at processes (name, folder, arguments, start time), not ptys. Move them to `proc.rs` when you next touch them.
- `client -> main` is missing from your list. `client::check_version` calls `crate::raw`, which is in `main.rs`, so the two files depend on each other. Move `raw` (8 lines) to `client.rs`.

## 2. core.rs

**Verdict: split it, before the next phase 1 feature.** One thread owning all state is right. One file holding every kind of change to it is not required by that. It costs you when two workers build two phase 1 items at once, and each time a reader needs 2,500 lines in view to change 30.

In Rust, a child module can use its parent's private fields. So the split is only moving functions into `src/core/*.rs`, each with its own `impl Core` block. No type changes.

We did it with a script (`split_core.py`). It compiled, clippy was clean and all 59 workflows passed (**measured**). Comparing all lines before and after, only 24 differ. All 24 are `mod`, `use`, `impl Core {` and closing braces, apart from the added `pub(super)`.

| Order | File | Functions | Lines | Phase 1 items that land there |
|---|---|---|---|---|
| 1 | `core/render.rs` | `render`, `compose`, `shown`, `folder_name`, `cursor_shape` | 224 | popup, waiting-on-you view, keys on screen, usage |
| 2 | `core/keys.rs` | `input_events`, `binding`, `root_binding_do`, `mouse`, `drag_to`, `drag_end` | 491 | keys on screen, moving tabs and panes, popup |
| 3 | `core/requests.rs` | `request`, `wait`, `end_waits`, `snapshot` | 344 | finder, later grants between panes |
| 4 | `core/saved.rs` | `saved`, `save`, `restore`, `kill_orphans` | 181 | pinned programs, reload |
| 5 | `core/pane.rs` | `Pane`, `InputQ`, `Credit`, `Fx`, `start_pane`, `learn`, `fg_info` | 469 | usage, lookups |
| stays | `core.rs` | the `Core` struct, the loop, opening, closing and moving panes, focus and attention, layout | 855 | |

Do it as one commit that only moves code, right after the four fixes and while no other branch touches `core.rs`.

**What the split must not do:** no traits between the parts, no messages between them, no `Renderer` or `InputHandler` object with its own state, and no behaviour change in the same commit.

**The popup needs less than the walkthrough says** (reasoned). `focus()` is one function, used in 17 places. A `popup: Option<PaneId>` on `Core` that `focus()` returns first gives the popup its keys. `compose` then draws one more box last. `relayout` and the mouse need a few lines each. tmux replaced its separate popup code with ordinary panes that float (earlier study; the floating flag on a layout cell is in `tmux.h` today). Make ours an ordinary pane too.

## 3. Two languages

**Verdict: keep Go.** "It came from the experiment" is no longer a reason. These are:

- **The fakes must be compiled.** The daemon recognises agents by process name, and macOS names a process after its binary. A Python script called `claude` shows up as `python3.13`. So Python would still need Go or Rust for `phfake`.
- **It shares nothing with the daemon.** A Rust runner could stay as separate, but the pull to import `proto.rs` would be constant, and then one bug could hide in both.
- **It costs little.** 3,176 lines, no dependencies outside the standard library. A cold build takes 4.4 s, a warm one 1.1 s (**measured**).

| | Keep Go | Rust | Python |
|---|---|---|---|
| Lines to write | 0 | About 3,000 to 3,500 (estimate) | About 1,800 (estimate), plus `phfake` in another language |
| Five workflows, wall time | 1.6 s | Not measured, expect the same | 2.1 s (`mini_runner.py`) |
| Tools to install | Go | None extra | Python, and a compiler for the fakes |
| Risk | None | Losing coverage while two runners exist | The same, plus pty and timing details |
| CI | One setup step | None | One setup step |

**Speed does not decide it.** `make test` took 41 s on its first run, 34 s of it workflows. The whole run used 58% of one core, so it mostly waits: for agents to settle, for kill delays, for clicks to time out. The slowest is `c01` at 4.6 s. Python also sent 9,200 requests a second, enough for the fuzzers.

If the wait bothers you, run workflows side by side. Four at once finished in 12 s instead of 34 s. One failed: `c05` waits for text that the typed command itself already shows, so on a busy machine it can copy the wrong row. That workflow needs a stricter wait first.

**One fix now.** `f2a-move-pane` failed 6 times in 800 on today's build. `phfake` reads its window size before it starts listening for size changes, so a change in between is lost. With the two steps swapped (`phfake-race.patch`), it passed 800 of 800, on our patched daemon.

**Look again if** the runner needs a large rewrite for another reason, or if Go is the only thing stopping someone from contributing. Then choose Rust, in its own crate that does not import `ph`.

## 4. Against the mature tools

We cloned tmux `24721d9`, zellij `d4dbd0a`, herdr `fc0f99a`, herdr-core `fae26f2`, tuios `1dc2754` and cmux `3a02cb3a` today. All are public and all were reachable. **(s)** marks what we read in source today. Everything else is from the earlier studies.

| | phactory | tmux | zellij | herdr | tuios | cmux-tui |
|---|---|---|---|---|---|---|
| Owns pty and emulator | Daemon, both | Server, both (s) | Server, both | Server, both | Daemon, plus a second emulator per client | A process per terminal holds the pty (s) |
| Threads | One core thread; reader, writer and waiter per pane | One event loop (s) | One thread per job, one of them for all screens (s) | One main loop, one thread per pane that also parses | Many goroutines | Many threads (s) |
| What a client gets | Changed rows as escape codes | Escape codes written straight to its terminal | Escape codes, or cells for its own window | Changed rows of cells | Raw pane output | Raw output, or styled runs (s) |
| Limit on frames | **None** | Drops output when a client is behind, retries after 100 ms (s) | Waits for 4 ms of quiet, 10 ms at most (s) | 16 ms (s) | Frame rate, with a fast path after a key (s) | Not checked |
| Protocol | Length and JSON, one version number | Binary, one version number (s) | Length and protobuf | Length and bincode, plus JSON for scripts | Binary, plus JSON for scripts | JSON lines |
| Input decoded and encoded again | Daemon, by Ghostty's encoder | Server, own code | Client decodes, server encodes | Ghostty's encoder | Not checked | Not checked |
| Layout | Two-way split tree with ratios | Tree of cells, any number of children | Its own pane grid | Two-way split tree with ratios (s) | Two-way split tree with ratios (s) | Split tree |
| Saved | On every change | Never | Every 60 s | JSON file, with backups | About 2 s after a change | SQLite and a journal |
| Tests | Workflows on the real binary | 413 shell scripts on the real binary (s) | Snapshots, plus a whole-app harness in one process | Rust tests on the real binary | Go tests, much end to end | Not checked |

**The same, and well supported.** A daemon that owns ptys and emulators, clients that only draw, one owner for all state, a split tree with ratios. herdr and cmux-tui also chose Ghostty's emulator. tmux, like us, tests the real binary from outside.

**Different on purpose, and the reason holds:**

- **We send escape codes, not cells.** With one terminal client this is less code. zellij, herdr and cmux send cells because they have native windows. If you build your own Ghostty window, add cells then as a second kind of client, as zellij did.
- **We save on every change.** It costs about 0.1 ms or less, so there is no reason to delay it.
- **Keys are built in, not configured.** One user.

**Different on purpose, and worth remembering.** cmux-tui and herdr-core both keep the ptys in a separate small process that does no emulation, so a crash in the emulator does not end the programs (read today: `terminal_host_runtime.rs`, and `holder.rs`, 532 lines). Ours ends everything. We would not build this now: guard panics first, and count how often the daemon really dies. If it does, copy herdr-core's single holder rather than a process per pane.

**Different by accident:**

- **Lookups on every frame.** tmux also looks up a pane's program when it needs the name, but renames a window at most twice a second (s, `names.c`).
- **No limit on frames.** Every other tool we checked has one.
- **Blocked signals in panes.** tmux and herdr clear theirs (s).

## 5. The ranked awkward parts

| Part | Real problem? | Verdict |
|---|---|---|
| Process lookups on every frame | **Yes.** 1.4 of 2.8 ms per frame with 22 agents, and 4 of 5 ms with 22 shells (measured, busy machine). It also shows stale names: 3 s after `sleep 30` the border still said `bash`, because the later lookup does not trigger a frame. | **Fix now.** Look up a pane when it has printed, keep the answer, and draw again if the later look differs. About 35 lines, in `proto.patch` |
| C layouts copied by hand | Not today. We compiled a check against the 1.1.0 headers and all sizes, offsets and tags match. | **Fix when touched:** add them to `gen-ffi.sh` at the next library upgrade |
| States as strings | Small. 71 lines name a state, and a typo compiles. | **Fix when touched:** make it an enum with the waiting-on-you view |
| Two rankings of urgency | Small. `next_needy` is really a third. | **Fix with the enum:** one order, used by all three. `mark` stays while workflows read it |
| `cursor_shape` scans output | Small. A split sequence leaves the wrong shape until the next one. The comment is wrong, though: the library does expose the shape, in its render state API (`render.h:147`). | **Fix when touched** |
| Two connections per command | No. A connection and reply takes about 0.1 ms, and the check protects against older daemons. | **Leave** |
| Full state saved after typing | No. 0.02 to 0.15 ms per batch at 22 panes. | **Leave** |
| Hints separate from bindings | Not until keys are always on screen. | **Fix with that feature:** one table that both dispatches and draws, about 80 lines |
| `Req.a` and `Req.b` | No. New requests already use named fields. | **Leave** |

**Reading cells one by one is fine for now.** Ghostty's header says this call is not meant for drawing and points to the render state API. We measured 0.06 to 0.5 ms per frame, so it does not pay to change yet. Look again when animation arrives. The render state would also give the cursor shape and changed rows.

## 6. What the questions missed

The four defects above come first. After them, in order:

1. **There is no CI.** Nothing runs `make test` or `make lint` except the person about to commit. `make lint` also skips the Go code, and 2 of its 8 files are not formatted. Add `gofmt -l` and `go vet` to `make lint` (2 lines). CI on a macOS runner is your call, because it costs money.
2. **All clients share one input decoder and one prefix state** (read). If two windows send bytes at once, a paste in one can get the other's bytes in the middle. Move both into `Client` when you first use a second window. About 10 lines.
3. **Copied text can be lost** (read). `render` takes the clipboard text before it checks whether any client can receive it. If the client is behind, that copy never arrives. Fix it with the frame limit. About 3 lines.
4. **Animation needs the frame limit first** (reasoned). Without it, a glow drawn during a flood competes for the same thread. With it, animation is one more deadline in `next_due`.
5. **Comments and docs that are wrong.** `server.rs` says panes get a clean signal mask, and `core.rs` says the emulator keeps no cursor shape. Fix each with its code.

## Order of work

**Before more of phase 1**, one commit each:

1. Fix the race in `phfake`, so the tests can be trusted for the rest.
2. Clear the signal mask in panes. Workflow: Ctrl-C stops a program run from `sh`, and nothing is left after `kill-server`.
3. Guard panics and fix the four clamps. Workflow: a wheel notch in a 5-row window.
4. Set an unreadable layout file aside. Workflow: restore from a broken file, then find the old one.
5. Limit frames and stop the per-frame lookups. Workflow: the border follows `sleep`, and a flood with a client attached ends in time.
6. Split `core.rs`, moving code only.

**When you next touch the file:** state enum and one ranking (waiting-on-you view), one key table (keys on screen), the hand-copied C layouts (library upgrade), one decoder per client (second window), `proc.rs`, and moving `raw` and `screen_text` out of `main.rs`.

**Leave:** the module graph, the Go runner, two connections per command, saving on every change, `Req.a` and `Req.b`, reading cells one by one, and a separate process for ptys.

## Not checked

- Real Claude Code or Codex, and a real Ghostty window. All loads came from `phfake`, `sh` and `seq`.
- The full battery, on today's build or on the patch. Run it before merging any of this.
- The hidden workflows.
- Timings on a quiet machine.
- The size of a Rust or Python rewrite. Those are estimates from the 185-line Python prototype and the Go line count.

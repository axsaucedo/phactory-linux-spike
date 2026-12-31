# Spike: which terminal emulator sits inside each pane

**Hypothesis:** one emulator library is clearly the best fit to sit inside each pane of our multiplexer.

**Verdict: held.** libghostty-vt is clearly ahead. On the usual sessions (Claude Code, Codex, Neovim, htop, a shell) it shows the same screen as tmux, it is the fastest by 2 to 5 times, it is among the lightest in memory, and it is the only candidate whose built-in serialiser recreates a pane exactly, scrollback and modes included. It also answers the agents' status query and hands OSC 7501 status to the host as a callback. alacritty_terminal is a sound second and the natural test oracle. vt100, avt, wezterm-term and libvterm each fail on something a multiplexer needs.

What matters for the design:

- Screen text agreed with tmux at every checkpoint for Neovim, htop, Claude Code and Codex in libghostty-vt and alacritty_terminal. The only disagreements anywhere are emoji with a variation selector, faint text, and reflow on resize. **measured**
- Reattach is the deciding feature, and only libghostty-vt has it complete: its VT formatter round-tripped all five recordings with 0 differing cells, the cursor, 114 lines of scrollback, kitty keyboard flags, mouse, focus, bracketed paste and the alternate screen. vt100 and avt recreate the visible screen but drop scrollback and some modes. alacritty, wezterm and libvterm have no serialiser at all. **measured**
- libghostty-vt was usable here in minutes, without Zig, from the signed prebuilt xcframework of the vt-1.1.0 release. It adds 2.3 MB to a stripped binary. **measured**
- Claude Code only emits OSC 7501 status when the terminal answers its `OSC 7501 ; ?` query. libghostty-vt answers it by itself once the status callback is set. Codex emits it without asking. tmux answers nothing, so neither tmux nor a tmux-based engine ever sees Claude's status. **measured**
- Memory is the real per-pane cost. With 50,000 lines of coloured scrollback, a tmux pane grew its server by 168 MB, alacritty used 177 MB and libghostty-vt 61 MB. At 22 panes and a 50,000-line history, that is the difference between about 1.3 GB and 3.7 GB worst case. **measured** (one synthetic stream; real panes hold less)

## What was run

All on 2026-12-20 on a Mac (Apple silicon, macOS 27.2), in the worktree `r1/spike-emulators`. Code is in `research/spikes/emulators/`; the recording and dump format is in `emulators/FORMAT.md`.

**Recording.** `record/drive.py` starts each program in our own tmux server (`tmux -L emulators`), with tmux-256color, extended keys and escape-time 0. `pipe-pane -O` copies every byte the program writes; tmux answers the program's terminal queries like a real terminal would. The driver types into the pane, marks checkpoints, and resizes the window from 120x40 to 80x24 and back. Recordings:

| Recording | What happens | Bytes | Kept where |
|---|---|---|---|
| shell | zsh with no rc: colour `ls`, 256-colour blocks, bold/faint/italic/underline/inverse/truecolor, a 400-char line, CJK, emoji (VS16, skin tone, ZWJ family, flag), combining accents, `git log --graph` on Ghostty's repo, resize, `seq 1 60` | 3.8 KB | committed (`rec/shell`) |
| nvim | `nvim --clean` on a public C file: vsplit, scroll, insert with CJK and emoji, visual select, resize, `:help windows`, resize back | 80 KB | committed (`rec/nvim`) |
| htop | 3 s running, resize, 2 s, resize back | 33 KB | `./tmp` only (shows process names) |
| Claude Code | throwaway git folder, trust dialog, one prompt (list files, write a 30-line `notes.txt`), streaming, tool calls, resize | 20 KB | `./tmp` only (status line shows account details) |
| Codex | same prompt, streaming, tool call, resize | 60 KB | `./tmp` only |

Claude Code ran in auto mode, so the recorded session has no permission prompt; the raw-pty probe below does have one. Claude Code 2.x drew in the alternate screen with mouse tracking here (its fullscreen renderer), so "classic" inline mode was not recorded. vttest was installed but not driven, for time.

**Replaying.** Each candidate gets a small replayer with the same CLI (`dump`, `bench`, `scroll`, `roundtrip`) that feeds the bytes, applies the resizes at the same offsets, and dumps screen text, per-cell attributes (colours, bold, faint, italic, underline, inverse), cursor and history size at every checkpoint.

| Candidate | Version | How it was built | Glue lines |
|---|---|---|---|
| libghostty-vt | vt-1.1.0 (2026-12-10) | prebuilt `ghostty-vt-1.1.0.xcframework.zip` from release.files.ghostty.org, checksum matched `SHA256SUMS`; C, `clang` 0.16 s | 77 + 118 shared C |
| libvterm | 0.3.3 | `brew install libvterm`; C | 67 + 118 shared |
| alacritty_terminal | 0.26.0 | crates.io, Rust | 95 + 161 shared Rust |
| wezterm-term | git e832d45 | git dependency on the wezterm repo, Rust | 102 + 161 |
| vt100 | 0.18.1 | crates.io, Rust | 77 + 161 |
| avt (asciinema) | 0.21.0 | crates.io, Rust | 96 + 161 |
| tmux (reference) | 3.4 | `replay/tmux_replay.py`: a pane in `tmux -L emu-replay` runs `stty raw -opost; cat segment`, then `capture-pane -p -e -N` | 146 Python |

The Rust replayers were written by a sub-worker in the same worktree (`replay/rust/`); their build and API notes below are its measurements and readings, re-run by me only for the comparison and throughput numbers. xterm.js headless was skipped for time.

Commands: `replay/run_all.sh <worktree>` then `python3 compare/compare.py <worktree>/tmp/out` and `python3 compare/roundtrip.py <worktree>/tmp`.

## Results

### Self-contained table

Read it as: lower differences are better; tmux is the reference. "Rows/attr cells differ" are summed over all checkpoints of all five recordings (30 checkpoints, 120x40 or 80x24 each).

| Engine | Text rows differing from tmux (all 30 checkpoints) | Attribute cells differing | Reflows on resize | Replay MB/s (scroll stream / nvim / Claude / Codex) | Peak memory, 120x40 pane with 50k lines scrollback | Stripped size added | Reattach: built-in serialiser, exact round trip? | Answers terminal queries | Key/mouse encoders | Build here |
|---|---|---|---|---|---|---|---|---|---|---|
| **libghostty-vt 1.1.0** | 3 (emoji row in shell, same as all libs) | 0 | yes | **739 / 284 / 271 / 319** | **61 MB** | 2.3 MB | **yes: VT formatter, screen + scrollback + modes, 0 cells differ** | yes, incl. OSC 7501 | yes (kitty, legacy, mouse, focus, paste) | prebuilt download, minutes; Zig 0.17 not needed |
| alacritty_terminal 0.26 | 3 | 0 | yes | 128 / 106 / 155 / 173 | 177 MB | 0.22 MB | none | yes | no (lives in the app) | 16 s |
| avt 0.21 | 9 | 10 | yes | 114 / 206 / 164 / 180 | 117 MB | 0.14 MB | yes, screen only; loses mouse modes and scrollback | no | no | 5 s |
| vt100 0.18 | 43 | 72 | **no** | 63 / 107 / 124 / 149 | 217 MB | 0.09 MB | yes, screen only; loses kitty keyboard, focus, scrollback | no | no | 7 s |
| wezterm-term (git) | 9 | 34 | yes | 28 / 23 / 28 / 40 | 30 MB | 5.0 MB | none | yes | yes | 7.5 min first fetch (whole repo + submodules), ~110 s build |
| libvterm 0.3.3 | 3 | 2,467 (no faint attribute) | yes | 15* / 93 / 67 / 112 | 273 MB* | 0.05 MB | none | yes | yes (basic) | `brew`, seconds |
| tmux 3.4 (reference) | - | - | yes | ~17 (rough, through a pty) | 168 MB growth of the server | n/a | `capture-pane -e` gives text and colours only, no modes or cursor state | yes, but not OSC 7501 | n/a | installed |

\* libvterm keeps no scrollback; the host stores each line pushed off the top. My naive store (one malloc per line, evict at the limit) explains its slow scroll stream and high memory; a real one would be better. Its 4 MB/s on the shell stream is the same effect.

All **measured**. Throughput is a single-threaded feed of the recording repeated (200 times for the small ones, 3 times for a 6.6 MB stream of 60,000 coloured 100-character lines), best of one run each for mine, three runs for the Rust crates by the sub-worker which agreed within 20%. Memory is max RSS of the replayer process (`/usr/bin/time -l`), which includes the 6.6 MB input; tmux is the RSS growth of its server for the same stream with `history-limit 50000`. Sizes are stripped binaries minus a do-nothing baseline in the same language.

### Round trip (reattach)

Final screen of each recording -> engine's serialiser -> fresh instance of the same engine, same size -> compare. **measured** (`compare/roundtrip.py`)

| Engine | Serial bytes (shell / nvim / htop / Claude / Codex) | Cells differing | Cursor | Scrollback carried | Modes in the output for Claude Code |
|---|---|---|---|---|---|
| libghostty-vt (formatter, VT, all extras) | 11,290 / 15,749 / 12,967 / 9,291 / 9,173 | 0 everywhere | right | yes (114 -> 114 lines) | alt screen, kitty keyboard flags, mouse 1000/1002/1003/1006, focus 1004, bracketed paste, 2031 (colour-scheme reports), palette |
| vt100 (`state_formatted`) | 188 / 6,697 / 5,674 / 2,743 / 3,018 | 0 | right | no (114 -> 0) | mouse 1003/1006, bracketed paste; no kitty keyboard, no focus |
| avt (`dump`) | 605 / 4,011 / 5,871 / 2,474 / 2,025 | 0 | right | no | alt screen, bracketed paste; no mouse, no kitty keyboard |
| tmux (`capture-pane -e` + cursor move, my glue) | 1,296 / 7,067 / 6,420 / 3,629 / 3,442 | 0, except Claude: 34 rows shifted by one | right | no | none |

The libghostty-vt output is larger because it includes the 256-colour palette and scrollback. The tmux row tests my 10-line glue, not a tmux feature: tmux has no serialiser, and writing a full last row scrolled the screen by one. That is exactly the kind of bug a multiplexer writes for itself when the engine has no formatter.

I did not test libghostty-vt's binary snapshot (`ghostty_snapshot_encode`), which restores a whole terminal object rather than redrawing one.

## The differences that matter

**Neovim and htop:** all six libraries matched tmux on every cell, text and attributes, at all checkpoints, including the split, the resize to 80x24 with `:help` open and the resize back. Full-screen TUIs that redraw everything are easy for every candidate.

**Claude Code:** libghostty-vt, alacritty_terminal and libvterm matched tmux's text exactly. The status line contains `⚛️` (an atom with the emoji variation selector VS16). avt and vt100 laid it out one cell narrower than tmux did; wezterm dropped the VS16 and drew the text-style atom. Claude Code uses dim (faint) text heavily: libvterm has no faint attribute at all, which is 203 wrong cells on one screen of Claude and 2,259 on Codex.

**Codex:** text matched everywhere. wezterm, avt and vt100 lost bold where bold and faint are both set (10 cells); xterm keeps both flags, so tmux and libghostty-vt are right.

**Emoji with VS16 in the shell:** all six libraries agree with each other and differ from tmux's `capture-pane` text by one space after `❤️`. The cursor positions agree, so this looks like a capture artifact in tmux 3.4 rather than a width disagreement. Width of VS16 emoji is the one area where terminals still genuinely disagree; libghostty-vt follows Ghostty's grapheme-clustering behaviour (mode 2027).

**Resize:** vt100 does not reflow; after 120x40 -> 80x24 -> 120x40 the shell screen differs in 37 rows and the history count is off. Every other library reflows like tmux. Claude Code redraws itself on SIGWINCH, so reflow matters most for shells and scrollback.

**Synchronised output (mode 2026):** Claude Code asks for it (DECRQM `?2026$p`). libghostty-vt recognises it (answered the DECRQM query, measured) and has a render-hold callback (read in the header); alacritty buffers until the end marker or a 150 ms timeout that the host must drive; vt100 and avt ignore it and draw at once, which is fine for a multiplexer that picks its own frame timing. **read** (headers and crate sources) and **measured** (the query in the recordings).

## Side finding: agent status (OSC 7501) and notifications

The coordinator asked this spike to check what the raw streams carry. Measured with `record/osc7501_probe.py`: a raw pty we own (no tmux) that answers DA1, DA2, XTVERSION, cursor position, kitty keyboard and DECRQM queries, and optionally `OSC 7501 ; ?`.

| Agent, environment | Query sent | Answered? | Records seen |
|---|---|---|---|
| Claude Code, inside our tmux (pipe-pane) | `OSC 7501 ; ?` then DA1 | no (tmux ignores it) | none |
| Claude Code, raw pty, TERM=xterm-256color | same | yes | `blocked kind=permission` (trust dialog), `clear`, `idle`, `working`, `blocked kind=permission msg=<base64 "approve Write: <path>">`, `working`, `done`, `clear` on exit |
| Claude Code, raw pty, TERM=xterm-256color | same | no (DA1 reply only) | none |
| Claude Code, raw pty, TERM=xterm-ghostty, TERM_PROGRAM=ghostty | same | no | none |
| Claude Code, raw pty, TERM=tmux-256color, TMUX and TERM_PROGRAM=tmux set | same | yes | `idle`, `working`, `blocked kind=permission`, `working`, `done`, `clear` |
| Codex 0.177.3, inside our tmux | none | - | `idle` at 4.0 s, `working` at 6.8 s, `done` at 28.6 s from start; on first run also `blocked kind=permission id=startup/trust` and `kind=question id=startup/update` with matching `clear` |
| Codex, raw pty, xterm-256color | none | - | `blocked id=startup/trust`, `clear`, `idle` (my prompt was not submitted in that run) |

So for Claude Code the gate is the query reply alone: environment variables made no difference once we answered, and TERM/TERM_PROGRAM claiming Ghostty did not make it emit without an answer. Claude's `blocked` record arrived 0.7 to 1.0 s before my screen-scraper saw the permission prompt. Codex emits unconditionally. No OSC 9, OSC 777 or OSC 9;4 appeared in any run (Codex wrote OSC 0 titles 227 times, OSC 10/11 colour queries and an OSC 21337 I did not identify; Claude wrote OSC 0 titles and OSC 8 links). Latency against hook events was not measured here; that belongs to the agent-state spike.

What each engine does with these: libghostty-vt answered `OSC 7501 ; ?` with `?:states=idle,working,done,blocked,error:kinds=...` through its write-pty callback, and fired its program-status callback with state, kind, app and message length for every record in the Claude and Codex streams; its desktop-notification callback fired for synthetic OSC 9 and OSC 777, and its progress callback for OSC 9;4. **measured** (`replay/c/ghostty_events.c`). The unknown-sequence callback did not fire for a synthetic OSC 1337 in my test; I did not dig into why. The Rust crates and libvterm have no OSC 7501 support that I found; I did not test whether they pass unknown OSCs to the host. tmux drops all of them.

## Ranking

1. **libghostty-vt.** Matches tmux, fastest, light, the only complete reattach serialiser, encoders, and agent status as a callback with the query answered for us. Costs: a 2.3 MB static dependency built by Zig upstream, one dominant author, and a C API that is verbose (a cell read is four calls).
2. **alacritty_terminal.** Matches tmux on everything here, answers queries, has damage tracking and a slow-moving API. No serialiser and no input encoders, so a multiplexer would write both. Good as the fallback and as a second oracle in tests.
3. **avt.** Fast, small, has a serialiser, but answers no queries, takes text not bytes, and changed its API three times in two months.
4. **wezterm-term.** Complete (encoders, compact scrollback, 30 MB at 50k lines) but unpublished, 5 MB, slow to fetch, and 4 to 10 times slower than the leaders.
5. **vt100.** Easiest API and a serialiser plus screen diffs, but no reflow, highest memory among the crates, and the slowest crates.io option.
6. **libvterm.** No faint, no scrollback storage, no serialiser; Neovim has just left it for libghostty-vt.

tmux stays the reference: same input to tmux and to our engine, compare screens.

## What a multiplexer still builds on top of libghostty-vt

The pty and process handling (spawn, SIGWINCH, exit), the per-pane read loop and threading (the library is single-threaded and does not lock, so one owner thread per terminal or a lock around it), the attach protocol (send the formatter output on attach, then raw bytes or render diffs), composition of several panes into one client screen, scrollback limits and persistence policy (plain-text or VT dumps to disk; the binary snapshot is not yet a stable format), routing of OSC 7501 / notification / title callbacks into the session model, mapping of client keys through the key encoder, and our own policy on which queries to answer for the program while no client is attached. A Rust or Go binding: this spike used C directly, which took 77 lines plus a shared driver; libghostty-rs or go-libghostty were not tried.

## What this means for the design

- Choose libghostty-vt for the engine, pinned to a vt-1.x release, linked from the signed prebuilt library rather than building Zig ourselves until we need a patch.
- Keep alacritty_terminal and tmux as oracles in the test harness, and the five recordings plus `compare.py` as its first regression suite. Re-record when Claude Code or Codex change their renderer.
- Attach = libghostty-vt formatter output with all extras. That one call replaces the whole class of redraw bugs shown in the tmux row above.
- Answer `OSC 7501 ; ?` in every pane, always (libghostty-vt does it once the callback is set). That is how Claude Code status arrives without hooks; hooks are still needed for session ids.
- Default scrollback much lower than 50,000, or store old history compressed or on disk: memory per pane, not CPU, is the cost at 22 panes.
- Decide VS16 emoji width deliberately (follow Ghostty, mode 2027) and test it, since that is where engines and tmux still disagree.

## Not done / could not read

- Building libghostty-vt from source with Zig 0.17, and linking it through libghostty-rs or go-libghostty. The prebuilt xcframework made it unnecessary for the spike; a source build is needed only for patches.
- libghostty-vt binary snapshot encode and decode; damage-tracking cost; a soak with 22 live panes.
- vttest and esctest runs; classic (non-fullscreen) Claude Code; a Claude Code permission prompt inside the tmux recording (auto mode skipped it).
- xterm.js headless, charm cvt and other Go engines.
- Comparing against the Ghostty app's own rendering (only tmux was the reference).
- Hook-versus-OSC-7501 latency, `StopFailure` and notification delays: those belong to the agent-state spike.

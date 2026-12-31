# Spike: a small core daemon on libghostty-vt, in Rust

**Hypothesis:** a small daemon on libghostty-vt can hold panes, survive detach and reattach, redraw correctly with Neovim and an interactive Claude Code session inside, and surface agent status, in well under 2,000 lines.

**Verdict: held.** 1,069 lines of Rust (968 without blanks and comments) do all six parts of the spec. Reattach redrew Neovim and Claude Code with 0 differing rows and the same cursor every time, Claude's own status arrived through OSC 7501 while no client was attached, and a resumed Claude session ran in a pane. Two problems turned up that a real build must solve: in pass-through mode the outer terminal answers the program's queries a second time, and composing loses the keyboard and mouse modes unless we re-encode input.

What matters for the design:

- **Pass-through gets input right for free.** Every key class we tried (shift-enter in kitty form, alt and ctrl chords, arrows, bracketed paste, mouse, focus, UTF-8) arrived at the program byte for byte, because the program's mode switches reach the real terminal. **measured**
- **Pass-through doubles query answers.** The daemon answers DA1, DA2 and cursor-position queries, and the outer terminal answers them again; the copies arrive as typed input. A reply filter on the client removes most of them but not all (a cursor report at row 1 looks exactly like shift-F3). The real fix belongs in the daemon. **measured**
- **Composing costs about 160 lines to draw and works for text,** CJK and emoji included, but the outer terminal never sees the panes' mode switches: no kitty keyboard, no mouse, no bracketed paste, so shift-enter turns into plain Enter. Fixing that means decoding the outer terminal's input and re-encoding it per pane with libghostty-vt's key and mouse encoders. **measured** for the drawing, **read** for the encoders
- **libghostty-vt's default scrollback byte cap is about one page,** so a 50,000-line limit silently kept 561 lines until we lifted it. With it lifted a pane holding 49,665 lines costs about 52 MB. **measured**
- **Killing the daemon kills the panes.** Children get SIGHUP when the pty master closes; nothing is restored on restart. Surviving that needs a per-pane host process (cmux) or fd handoff (herdr); see the section on it. **measured**
- **The binding is good but young.** The safe Rust API is pleasant and the threading rule it forces (one owner thread for all terminals) is the right one. But the crates.io release builds from source with Zig and failed here, and the git version needs a newer compiler than the one installed. **measured**

## What was built

Code is in [`core-rust/`](core-rust/). Build with `core-rust/build.sh` after unzipping the prebuilt library (URL in the script). All runs on 2026-12-20 on a Mac.

| Part | File | Lines (code only) | What it does |
|---|---|---|---|
| Wire protocol | `src/proto.rs` | 46 | Frames of `[u32 length][kind][payload]`: `J` JSON requests, replies and events; `O` pane output; `I` pane input |
| Pty | `src/pty.rs` | 65 | `openpty`, spawn with `setsid` and controlling terminal, resize, raw mode. 9 of the 10 `unsafe` blocks live here |
| Daemon | `src/daemon.rs` | 387 | One main thread owns every Terminal; pty readers and socket clients only pass bytes over a channel. Ops: list, new, kill, send, resize, subscribe, unsubscribe, events, redraw, dump, verify, ping |
| Screen helpers | `src/screen.rs` | 68 | Cell-level dump and diff of a Terminal, SGR from a cell style |
| Pass-through client | `src/attach.rs` | 175 | Raw mode, full reset, subscribe (which sends the formatter redraw), stream both ways, reply filter, detach chord |
| Composing client | `src/compose.rs` | 155 | Its own Terminal per pane fed by the same stream, tab bar line, two panes side by side from render state dirty rows, focus switch |
| CLI | `src/main.rs` | 72 | `daemon`, `attach`, `compose`, `list`, `events`, `new`, `send`, `kill`, `dump`, `verify`, `redraw`, `resize`, `ctl '<json>'` |
| Tests | `tests/*.py`, `tests/*.sh` | 340 | Neovim, Claude Code, input, queries, throughput, memory, kill, compose, day-long run |

The detach chord is Ctrl-\ then d. It is matched in both its plain byte form and its kitty keyboard form (`CSI 92;5u`), because once a program turns the kitty protocol on, the outer terminal sends the chord encoded.

The socket is `~/.r2-core-rust.sock`. `list` returns, per pane: id, pid, argv, folder, size, status (state, kind, msg, number of child records), exit code, bytes seen, scrollback rows, number of attached clients and title. `dump` returns one pane's text by row, a style per cell and the cursor, which is what a test harness or an agent needs to read a pane.

## Results

| Test | How | Result |
|---|---|---|
| Neovim reattach | `tests/nvim_test.py`: `nvim --clean` on a source file; outer terminal is a private tmux server (`-L r2rust`, empty config) running our client; vsplit, scroll, split, detach, `:help windows` while detached, reattach, reattach at 90x30 | 0 differing rows and the same cursor at all four checkpoints; in-daemon round trip (`verify`: redraw bytes into a fresh Terminal, compare every cell's text and style) 0 differing cells. **measured** |
| Claude Code interactive | `tests/claude_test.py`, `command claude --setting-sources project,local --model claude-haiku-5-5 --permission-mode default` in a throwaway git folder under `./tmp` | Trust dialog showed as `blocked kind=permission msg="trust this folder"`; arrow-down + Enter through the client accepted it; then `idle`, `working` on the prompt, `blocked kind=permission msg="approve Write: <path>"` arrived while detached, reattach while blocked gave 0 differing rows, approve, `working`, `done`. **measured** |
| Claude resume | killed the pane, `claude --resume <id>` in a new pane | Conversation shown, state `idle`. **measured** |
| Input, pass-through | `tests/input_test.py`: a Python pty plays the outer terminal and sends the bytes a Ghostty-like terminal sends; a key logger in the pane turns on kitty keyboard, bracketed paste and SGR mouse | All 15 cases arrived byte for byte; the kitty, paste and mouse mode switches reached the outer terminal through the redraw (`CSI = 1;1u`, `?2004h`, `?1000h`). **measured** |
| Input, composing | same test, `compose` mode | Bytes arrive unchanged, but none of the three mode switches reach the outer terminal, so a real terminal would send legacy bytes (shift-enter as `\r`), no mouse reports and unwrapped paste. **measured** for the modes, the consequence is **read** from how terminals behave |
| Double query answers | `tests/query_test.py`: a program sends DA1, DA2, cursor position, OSC 11, DECRQM and `OSC 7501 ; ?` while attached | Without the filter the program received DA1, DA2 and the cursor report twice (daemon plus outer tmux). With the filter one extra cursor report (`ESC[1;1R`) still got through. Nobody answered OSC 11. **measured** |
| Throughput | `tests/perf_test.py`: `cat` of 49 MB of coloured lines, attached client in a pty | 42 MB/s through daemon and client against 107 MB/s for a plain pty read by the same harness. **measured** |
| Echo latency | same, raw-mode echo program, 300 keys | median 0.17 ms, p99 0.81 ms through daemon; plain pty 0.06 / 0.32 ms. **measured** |
| Idle CPU | `tests/mem_cpu.sh`: 11 panes (10 idle `zsh -f`), 60 s | 0.00 s of CPU in 60 s. **measured** |
| Memory | same, 60,000 coloured 100-char lines into one 120x40 pane, scrollback 50,000 | daemon 2.2 MB empty, 54 MB with that pane (49,665 rows held), plus 1.5 MB for 10 idle panes. **measured** |
| Client SIGKILL | `tests/kill_test.sh` | Daemon and panes unaffected, client count drops to 0, reattach possible. **measured** |
| Daemon SIGKILL | same | A pane child that keeps SIGHUP default died; one that ignores SIGHUP lived on with no pty. The socket file was left behind. A restarted daemon has no panes. **measured** |
| Composing screen | `tests/compose_test.py`: Claude pane and a zsh pane with red text, CJK and an emoji, 161x41 outer | Both halves match the daemon's panes row for row; outer cursor is the focused pane's cursor plus the offset; focus switch and typing went to the right pane. Colours not compared. **measured** |
| A shell whose rc starts tmux, in a pane | `zsh -i` with `TMUX=/nonexistent/core-rust-pane,0,0`; a second with TMUX unset and `TMUX_TMPDIR` redirected to `./tmp` | `tmux list-clients` of the outer tmux identical before and after. First pane: prompt loaded, `TMUX_PANE` unset, `tmux display` fails with "error connecting". Second: the rc's `tmux new` tried to start a server in our folder and failed on the socket path length, so the trap is real. **measured** |
| Day-long run | `tests/dayrun.sh start <session-id>` | Running; see below. |

### The status records seen

From the event stream (`core-rust events`), first Claude run, in order: `blocked permission "trust this folder"`, `clear`, `idle`, `working`, `blocked permission "approve Write: <path>"`, `working`, `done`. The library answered `OSC 7501 ; ?` by itself once the program-status callback was registered; we wrote no code for the probe. **measured**

## Composing against pass-through

| | Pass-through (`attach`) | Composing (`compose`) |
|---|---|---|
| Lines | 175 (of which 60 the reply filter, 45 the chord) | 155, plus 68 shared screen helpers |
| Redraw on attach | one formatter call | client keeps its own Terminal per pane; same stream |
| Cursor | right, for free | must place it ourselves (done) |
| Colours and styles | for free | rebuilt from each cell's style (done; palette and RGB kept as such) |
| Wide characters | for free | must skip spacer cells (done; CJK and emoji matched) |
| Mouse | for free | outer never enabled; needs enabling plus coordinate translation per pane |
| Kitty keyboard, shift-enter | for free | needs decoding outer input and re-encoding per pane with the key encoder |
| Bracketed paste | for free | needs enabling on the outer and re-wrapping per pane |
| Synchronised output | passes the program's own markers | we wrap each frame ourselves (done) |
| Images (kitty graphics) | would pass through, untested | would need a placement layer, untested |
| Query answers | doubled (daemon and outer both answer) | only the daemon answers, correct |
| Several panes on screen | no | yes |

So composing is cheap to draw and expensive to make input-correct; pass-through is the reverse. Tabs that hold panes need composing whenever two panes share a tab. A sensible split: pass-through when a tab has one pane (most agent tabs), composing when it has several, and invest in the input encoder once since it is shared.

## Survival after a daemon crash (cmux host process against herdr fd handoff)

In this spike everything dies with the daemon, because the daemon holds each pty master. Two known designs keep panes alive:

- **A host process per pane** (cmux: server, then a small terminal-host process owning one pty, then the shell). After a SIGKILL of the server the hosts keep the ptys and their own emulator state; a restarted server re-adopts them over a socket. In Rust this is the code we already have, split: the pty and Terminal move into a `core-rust host` mode (the same binary, one process per pane), and the daemon becomes a router talking to hosts over Unix sockets with the same frames. I estimate 200 to 300 more lines and about 3 to 5 MB per pane of process overhead on top of the Terminal (**estimate**, not measured; cmux reports about 11 MB per host). Each Terminal then lives alone on its host's main thread, which also removes the single-thread bottleneck.
- **Passing pty fds with SCM_RIGHTS** (herdr). The running daemon hands its fds to its successor during a planned upgrade. It does not survive a crash or SIGKILL, because nobody is left to hand anything over, and the emulator state must be serialised and passed too (the formatter output would do). Rust needs `sendmsg` with control messages through `libc` or the `nix` crate, roughly 80 lines (**estimate**).

I would pick the host process. It is the only one of the two that answers "what survives a SIGKILL", it gives crash isolation per pane (one bad pane cannot take the others down), and it costs little code because the host is the spike's pane loop. fd handoff only covers upgrades, which a host design gets for free by restarting the router.

What a restarted daemon could restore without either: the pane list (argv, folder, profile, Claude session id) if written to disk, then `claude --resume <id>` in fresh panes. That restores the conversation, not the screen or a running tool call.

## Environment for panes

The daemon removes `TMUX`, `TMUX_PANE`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `ITERM_SESSION_ID` and `LC_TERMINAL*` from every pane, sets `TERM=xterm-256color`, `COLORTERM=truecolor`, `CORE_PANE_ID=<id>` and `CORE_SOCK=<socket>`. Removing `TMUX_PANE` matters: hooks of Claude may write status into the tmux pane it names, so an inherited value would make a pane in our tool update a pane in tmux.

A zshrc that attaches to tmux whenever `TMUX` is empty cannot run in our panes as is. Two ways:

1. **Interim, no change to any file:** the tool sets `TMUX` to a socket path that does not exist. Tested: no attach, and every `tmux` call from the rc and scripts fails quietly with "error connecting". The cost is that programs believe they are inside tmux. Claude Code still probes the pty in that case (round 1, one run), and in our test status still arrived.
2. **Proper:** one condition in the rc, attach only when `TMUX` and our pane variable are both empty.

Use 1 until 2 is made. The pane id variable should get the product name (`ROOST_PANE` if the name holds).

## Language notes (for the Go comparison)

| Measure | Rust |
|---|---|
| Lines | 1,069 total, 968 code only; daemon 387, pass-through 175, compose 155, pty 65 |
| Direct dependencies | libghostty-vt (git, rev 2ebb50d), libc, serde_json, base64. 20 crates in the lock file |
| Clean build (crates already downloaded) | 8.8 s release. First ever build including the crate download and a failed Zig attempt: about 4 minutes |
| Incremental build | 1.7 s release |
| Binary | 2.1 MB stripped, libghostty-vt included (the static library itself is 27.5 MB fat, arm64 and x86_64) |
| Compile errors per iteration | 4, then 0, 0, 1 across four build rounds of new code |
| `unsafe` | 10 blocks, 9 in the pty file; none for libghostty-vt |

**Binding.** The first build used the crates.io release 0.2.2, whose build script always compiles Ghostty from source with Zig; that failed with the installed Zig 0.15.2 (undefined symbols in Zig's own build runner). The git head of libghostty-rs accepts `GHOSTTY_LIB_DIR` and `GHOSTTY_INCLUDE_DIR`, so it links the signed prebuilt library, but declares Rust 1.96 while this machine has 1.95. One line (`Infallible` coerced to the error type) needed 1.96; I patched it locally to `match nope {}` through a `[patch]` section that points at a checkout in `./tmp`, which is noted in `Cargo.toml`. Total cost of getting the binding going: about 20 minutes, right at the limit, so the C API was not needed. herdr avoids all of this by vendoring Ghostty's source and building it with Zig itself. **measured**

Once linked, the binding felt good. Callbacks are traits on one handler struct (`OnPtyWrite`, `OnProgramStatus`), status strings are borrowed for the duration of the callback, and a panic in a callback aborts the process, which the docs say plainly. `Terminal` is not `Send` (it holds the handler as `Box<dyn Any>`), so the compiler forces one owner thread for all terminals; that matches the library, which does no locking. Everything else is channels of bytes. The render-state iterators carry lifetimes that fought being stored next to the terminal, which cost one of the four first-round errors; creating them per frame was the easy way out.

**Pty and signals.** `std::process::Command` with a `pre_exec` for `setsid` and `TIOCSCTTY` plus `libc::openpty` was 65 lines and worked first time. No signal handler was written: a pane's exit is seen as end of file on the master followed by `wait`, and the client polls its window size every 200 ms instead of catching SIGWINCH. A real build would want a SIGWINCH handler (a self-pipe or `signal-hook`) and a SIGTERM handler that removes the socket file, which the spike leaves behind.

**What I would not want to maintain.** The reply filter in the client (heuristics on byte patterns, with a known false positive). The dependency on a git revision of a binding that tracks Ghostty closely and the newest compiler. The local one-line patch, which goes away with a compiler update.

**Fluency.** High. Most code compiled on the first or second try; the errors were types (`u16` against `u32`, a lifetime count) rather than design.

## Day-long run

Started 2026-12-20 15:49 UTC with `tests/dayrun.sh start <session id>`: the daemon on `~/.r2-core-rust.sock` with one pane running `claude --resume` of the test session on Haiku 5.5, idle with no prompt pending, and a heartbeat every 60 s.

- Daemon pid: 56768. Heartbeat pid: 56775. Claude pid: 56774.
- Heartbeat log: `<worktree>/tmp/day/heartbeat.log` (time, daemon rss and CPU time, pane pid, state). Daemon log: `<worktree>/tmp/day/daemon.log`.
- Stop: `.github/adrs/001-agentic-multiplexer/research/spikes/core-rust/tests/dayrun.sh stop` from the worktree (kills the pane, the heartbeat and the daemon, removes the socket).
- First two beats: rss 2.8 MB then 3.3 MB, CPU 0.01 s, state `none` then `idle`.

## What a real implementation needs that the spike skipped

- The daemon as sole query answerer in pass-through: strip query sequences from the stream sent to clients, or have the client drop all replies, instead of the heuristic filter.
- Input re-encoding for composing: parse the outer terminal's keys and mouse, re-encode per pane with libghostty-vt's key and mouse encoders against that pane's modes, translate mouse coordinates.
- Survival: per-pane host processes (above), pane list on disk, Claude session ids from hooks or the session file for resume.
- A SIGTERM handler that cleans the socket; socket permissions (0600) and a stale-socket check at start.
- Backpressure: a slow client gets an unbounded queue today.
- Answering colour queries (OSC 10/11) from the owner's theme; nobody answered them here.
- Scrollback policy: the byte cap must be set deliberately; default memory per pane is 52 MB at 50,000 lines.
- Layout (tabs, pane rectangles) in `list`; this spike has panes only, the layout lives in the composing client.

## Not tested

- A real Ghostty or iTerm window as the outer terminal; the outer was a private tmux server or a Python pty, so what real terminals send was assumed from their documented encodings.
- Kitty graphics images in either mode, mouse in composing mode, resize while composing beyond a code path that exists.
- The detach chord sent in kitty form (code path only).
- Colour and style equality between the composed outer screen and the daemon (text and cursor only; the in-daemon round trip covers styles).
- Throughput against tmux on the same stream.
- Subagents, background shells and error states in OSC 7501 (the records arrived as the agent-state spike described; we only saw root records).
- The day-long run's outcome; read the heartbeat log.

## What this means for the design

- Build the core in Rust on libghostty-rs, linking the prebuilt library, and pin the binding revision; keep a C-API fallback in mind only if the binding falls behind a Ghostty release.
- One thread owns all terminals per process; other threads move bytes. If panes move into host processes, each host's main thread owns its one terminal.
- Use pass-through for a tab with a single pane and composing for split tabs, and budget for a shared input re-encoder; it is the work that decides whether shift-enter and paste behave, the landscape's main bug class.
- Make the daemon the only answerer of terminal queries.
- Go with per-pane host processes for crash survival, and write the pane list to disk so a cold start can at least resume agent sessions.
- Set `TMUX` to a dead path in panes until the rc has that condition; always strip `TMUX_PANE`.
- Set scrollback bytes and lines explicitly, and default well below 50,000 lines.

## Not done / could not read

- The C-API binding path (not needed).
- Debug-profile build times; the numbers above are release builds.
- Reading cmux's terminal-host spec myself: the comparison above uses the coordinator's summary of research/codebases/cmux.md and herdr's documented handoff, and the line estimates are mine, not measured.

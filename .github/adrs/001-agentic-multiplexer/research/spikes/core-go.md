# Spike: a multiplexer core in Go on libghostty-vt

Date: 2026-12-20. Machine: a Mac (Apple silicon, macOS 27.2), Go 1.26 (the auto toolchain switch from 1.25.1), libghostty-vt 1.1.0 prebuilt, go-libghostty at commit cb560b3. Code: `research/spikes/core-go/` (build with `./build.sh`). A sibling spike builds the same spec in Rust.

**Summary for the design**

- **The hypothesis held, with room to spare.** A Go daemon of 1,370 lines holds panes, survives detach and reattach, and shows Claude's status (idle, working, blocked with kind and message, done) in `list` and as events. It redraws Neovim and an interactive Claude Code session with **0 differing cells**. That total includes a crude composing client and a benchmark; the daemon core alone is about 640 lines. **measured**
- **go-libghostty worked in about five minutes** against the prebuilt vt-1.1.0 library, through one pkg-config file I wrote by hand. It needed no Zig, no cgo of our own and no callback code, because the binding already turns every libghostty callback into a Go closure. **measured**
- **Pass-through needs almost no input code.** On attach, the libghostty formatter replays the app's modes onto the outer terminal: kitty keyboard flags, bracketed paste, mouse, focus and the alternate screen. The outer terminal then encodes keys exactly as the app asked. Shift-enter (`CSI 13;2u`), ctrl-enter (`CSI 13;5u`), ctrl and alt chords, arrows and a three-line bracketed paste all reached Claude Code correctly with no encoding code. tmux drops shift-enter and ctrl-enter, according to the oracle spike. **measured**
- **Composing takes about three times the code, and that is where the bugs are.** The crude composing client (235 lines) matched both panes cell for cell. But a multi-line paste in it submitted Claude's prompt early. The composer owns the outer terminal's modes, so it would have to re-encode keys and pastes for each pane. Mouse, kitty keyboard, images, hyperlinks and cursor shape are all extra work there. **measured** (the paste) and **read** (code paths not written)
- **A real implementation must avoid three traps**, all found by measurement:
  1. Sleeping 1 ms after each pty read, to batch reads, cut throughput from 84 MB/s to 0.9 MB/s, because macOS pty reads return about 1 KB.
  2. Go's `signal.Ignore(SIGHUP)` is inherited across exec, so panes survived their own kill and a daemon crash.
  3. A pane's terminal must be freed explicitly. It holds about 50 MB for 50,000 lines of scrollback. **measured**
- **A zsh that attaches to tmux at its start nests into tmux unless its rc also checks our pane variable.** Our panes need one extra check in such a `.zshrc`. A fake `TMUX` would also stop the nesting, but it lies to Neovim and Claude Code. A PATH shim did not help, because an rc often rebuilds PATH. **measured**

## Hypothesis

A small daemon on libghostty-vt can hold panes, survive detach and reattach, redraw correctly with Neovim and an interactive Claude Code session inside, and surface agent status, in well under 2,000 lines.

## What I built

One binary, `amux`, with these parts:

| File | Lines (approx., non-blank) | What it does |
|---|---|---|
| `daemon.go` | 535 | Detaches itself and owns the ptys (opened with three ioctls, no pty library). Keeps one libghostty terminal per pane, serves the socket, takes the status callback and writes a heartbeat log |
| `proto.go` | 105 | Framing: 1 type byte, a 4-byte length, then the payload. JSON for requests, replies and events; raw bytes for output and input |
| `main.go` | 160 | One-shot commands: `list [-json]`, `text`, `new`, `kill`, `send`, `key`, `paste`, `resize`, `redraw`, `cells`, `compare`, `modes`, `stats`, `events` |
| `attach.go` | 84 | Pass-through client: raw mode, a redraw on attach, then the stream; forwards input, detaches on Ctrl-\ and restores the outer terminal's modes |
| `keys.go` | 73 | Named keys run through libghostty's key encoder with a pane's current modes (an agent's send-keys) |
| `compose.go` | 235 | Composing client: a tab bar plus two panes side by side, drawn from render state (dirty rows only). Ctrl-] switches focus |
| `bench.go` | 33 | Keystroke echo round trip |
| total | about 1,230 (1,370 with blanks and comments) | |

Each request is one JSON frame. A `subscribe` request turns the connection into a stream. The reply carries the formatter output and the pane size. After that the daemon sends output frames and status-event frames, and the client sends input frames and resize frames. Redraw and subscribe happen under the pane's lock, so a client never misses or doubles a byte between the snapshot and the stream.

`amux list -json` and `amux text <id>` give a harness or an agent each pane's state and screen text by id: folder, size, status, title, scrollback rows and whether it exited. The daemon has no tabs or layout. Layout lives in the client (only the composing client has one), so pane rectangles are not exposed. A real version should store layout in the daemon so that agents can read it.

**How it was tested without touching the owner's terminal.** The attach client ran **inside another pane of the same daemon**. That pane's libghostty terminal is then the "outer terminal". `amux compare A B` diffs the two terminals cell by cell: text, colours, bold, faint, italic, inverse and underline, plus the cursor. As a second, independent outer terminal, I also ran the client inside a private tmux server (`tmux -L r2coreGo`) and compared its `capture-pane` text.

## Results

| Test | Result | How |
|---|---|---|
| Neovim: open a 3,000-line file with CJK and emoji, split, scroll, attach | **0 differing cells** | `amux compare 1 2`, **measured** |
| Neovim: detach, then scroll, vsplit and open `:help` while detached, then reattach | **0 differing cells** | same, **measured** |
| Same, with the client inside a private tmux server | 0 rows differ in text, ignoring the spaces my dump puts after wide characters | `capture-pane -p` against the daemon's screen, **measured** |
| Claude Code: trust dialog | `blocked/permission msg="trust this folder"` | `amux list`, **measured** |
| Claude Code: a prompt with a Bash tool call | `working`, then 1.4 s later `blocked/permission msg="approve Bash: echo spike-ok > out.txt && cat out.txt"` | events stream, **measured** |
| Reattach while blocked | 0 differing cells. I approved with `1` typed through the client; status was `done` 1.3 s later and the file was written | **measured** |
| Detach while working (an 8 s tool call), reattach after it finished | `working` while detached, `done` later, 0 differing cells on reattach | **measured** |
| `claude --resume <id>` in a new pane after the daemon was killed | history redrawn, status `idle` | **measured** |
| Pass-through input to Claude Code (kitty flags 5, bracketed paste, mouse 1003 with SGR, focus reporting on) | Shift-enter inserts a newline. Ctrl-enter arrives as its own key, which Claude treats as submit. Ctrl-a moves to the line start; alt-b and the arrows work. A three-line paste arrives as one paste. The kitty-encoded detach chord works, and all modes are off after detach | `amux key` and `amux paste` typed into the outer pane, **measured** |
| Composing: Neovim and Claude side by side | 0 differing cells (text and style) in each pane's region | `region.py`, **measured** |
| Composing: input | Shift-enter worked only because libghostty's legacy encoder sends `CSI 27;2;13~`. A multi-line paste arrived unbracketed and **submitted Claude's prompt early** | **measured** |
| Throughput: a 37.2 MB coloured `cat`, no pause after reads | The writer finished in 0.44 s with no client attached (84 MB/s). An attached client received all 37.6 MB (CRs added) in about 0.6 to 1.1 s | **measured** |
| Same with a 1 ms pause after each read | 42.6 s (0.9 MB/s) | **measured** |
| Keystroke echo round trip: client to daemon to pty and back, with `cat` in the pane | p50 0.11 ms, p90 0.15 ms, p99 0.35 ms, max 0.43 ms (300 keys) | `amux bench-echo`, **measured**. Excludes the outer terminal's own latency |
| Daemon idle with 10 `zsh -f` panes for 60 s | 0.00 s CPU, 0 idle wakeups (`top`), RSS 10 to 16 MB | **measured** |
| Memory with 50,000 coloured lines of scrollback per pane | About 50 MB per pane: RSS went from 9.4 MB to 168 MB with 3 such panes, and back to 17 MB after killing them | `ps -o rss`, **measured** |
| Redraw of a pane with 50,000 lines of scrollback | 5.1 MB of VT, 94 ms to produce and pipe | `amux redraw`, **measured** |
| SIGKILL the attach client | The daemon and the panes are unaffected. The outer terminal keeps the app's modes (raw mode, kitty keyboard, mouse), so a real terminal would need `reset` | **measured** for the daemon; the outer terminal's state is by reasoning |
| SIGKILL the daemon, after the signal fix | Every pane process dies, because they get SIGHUP when the pty closes. A stale socket file remains | **measured** |
| SIGKILL the daemon, before the signal fix | `sh -c 'cat; sleep'` panes survived both `kill` and the daemon's SIGKILL, as orphans. Neovim, zsh and Claude died anyway, because they install their own SIGHUP handlers | **measured** |

The status at each step of the Claude test came from Claude's own OSC 7501 records. No hooks were configured. The daemon never wrote the answer to `OSC 7501 ; ?` itself: libghostty answered the probe once the status callback was set, as round 1 found.

## Language comparison numbers (Go)

| Measure | Value |
|---|---|
| Lines | 1,370 in total, about 1,230 non-blank. The daemon core (pty, terminal, socket, status) is about 640 |
| Dependencies | go-libghostty (cgo) and the prebuilt static library; otherwise only the standard library. No pty, terminal or TUI library |
| Clean build (empty build cache) | 8.6 s wall clock, mostly spent compiling the cgo binding (31,500 lines of Go plus its C preamble) |
| Incremental build (one file touched) | 1.5 s |
| Binary | 10.4 MB, or 5.5 MB stripped (`-s -w`). Links only libSystem, CoreFoundation and libresolv |
| Compile errors | 0 compiler errors across 7 builds. I caught one wrong constant name by grepping the binding first. All the real bugs were at runtime: the signal inheritance, the unfreed terminal and the read pause |
| Fluency | High. A goroutine per pane reader, a mutex per terminal and a channel per subscriber were all straightforward |

**How the binding felt.** Good. The API uses option functions and methods. Every callback is a Go closure: write-pty, program status, title, bell and notifications. The binding copies C strings into Go memory before calling the closure, so there are no lifetimes to manage. Callbacks run synchronously on the goroutine that called `VTWrite`. Here that goroutine already holds the pane's lock, so a callback must not take that lock again. The docs say plainly that a terminal is not safe for concurrent use, and one mutex per pane was enough. The library runs no threads of its own.

**What cgo costs.**

- Building needs a C toolchain and pkg-config. The clean build is slower (about 8 s), but incremental builds are not, and the build fails outright with `CGO_ENABLED=0`.
- Cross-compiling needs the library built for the target. The vt-1.1.0 release ships Apple (xcframework), Windows and WebAssembly builds but **no Linux build**. A Linux binary therefore means building libghostty-vt with Zig 0.17, which is not installed here.
- The binding's `go.mod` asks for Go 1.26, so the auto toolchain switch kicked in.
- Fetching the module through the Go proxy (`go get go.mitchellh.com/libghostty`) hung for over two minutes. The spike uses a `replace` pointing at a pinned clone instead, and `build.sh` sets that up.
- The binding warns that its Go API is not yet stable.

**How the pty and signal handling felt.** Opening a pty takes three ioctls plus an `exec.Cmd` with `Setsid` and `Setctty`; no library is needed. The trap was signals: `signal.Ignore` sets SIG_IGN, and that survives exec into every child. To swallow SIGHUP in the daemon, use `signal.Notify` instead. Each read on a pty master blocks one goroutine, which is fine at this scale (13 goroutines for 4 panes).

**What I would not want to maintain.** The composing renderer: SGR output per cell, wide-character spacers and cursor placement, plus later the key and paste re-encoding, mouse translation, a scrollback mode and images. Everything else is small and boring.

## Pass-through versus composing

**Pass-through** (`attach.go`, 84 lines) forwards the pane's bytes untouched. The attach starts with the formatter's replay of modes, which puts the outer terminal in exactly the state the app wants. From then on the outer terminal's own key, paste and mouse encoding is right by construction. Mouse coordinates match too, because the pane is the whole screen.

What is left to do is small:

- Pick a detach chord that is recognised in both legacy and kitty encodings (`0x1c` and `CSI 92;5u`), and undo the modes on detach.
- Decide who answers the app's queries. While a client is attached, I let the outer terminal answer the standard queries and the daemon answer only `OSC 7501 ; ?`, which the owner's terminals do not answer. An outer terminal that does answer 7501 would send a second answer; that covers Ghostty itself and our own pane-as-outer test. That did no visible harm here, but I did not study it.
- Leave out the formatter's palette extra. Otherwise every attach repaints the owner's colour theme with libghostty's default 256 colours, as the first redraw showed.
- Expect a client killed with SIGKILL to leave the outer terminal in the app's modes.

**Composing** (`compose.go`, 235 lines) mirrors each pane into a local libghostty terminal and draws from its render state.

It got these right without extra work:

- text, and colours by palette index, so the owner's theme still applies
- bold, faint, italic, inverse and underline
- wide CJK characters and emoji, by skipping spacer tails
- the cursor position in the focused pane
- synchronised output on our own frames

This broke or is missing:

- **Paste.** The composer must turn on bracketed paste itself and re-wrap each paste for the focused pane's mode. Without that, a multi-line paste submits a Claude prompt line by line (measured).
- **Keys.** The composer receives legacy keys. To give Claude shift-enter and kitty chords, it must enable kitty keyboard on the outer terminal, decode what arrives, and re-encode for each pane with that pane's flags. The key encoder exists; the decoder is ours to write.
- **Mouse.** It needs SGR decoding, hit-testing against the layout, and re-encoding with coordinates relative to the pane. Not written.
- **Styling.** Strikethrough, overline, curly and coloured underlines, blink, hyperlinks (OSC 8), cursor shape and colour, the window title and images (kitty graphics) are all lost. Each one is more output code.
- **Frame pacing.** The composer draws at its own rate, so an app's synchronised-output frames can tear. libghostty's render-hold callback would let us wait for them; I did not use it.

So pass-through is the right default when one pane fills the screen, which is common with agents. Save composing for side-by-side views, where its extra code buys something. A native window (Ghostty or a GPU view) that draws each pane straight from libghostty would avoid re-encoding a terminal inside a terminal entirely. That is the window spike's question.

**Bubble Tea and tcell were not tried.** My guess, untested: tcell keeps its own cell buffer, which would duplicate libghostty's render state, but its input decoder would help with the mouse and key work above. Bubble Tea builds views from strings, which fits per-cell dirty drawing poorly.

## Surviving a daemon SIGKILL: two designs, costed in Go

This spike has one process, so a SIGKILL takes every pane down with it; only agents that keep their own state come back, through `--resume`. The coordinator asked me to assess two alternatives (neither was built here):

- **A host process per pane (cmux).** The chain becomes server, then terminal host, then shell. In Go this is a `host` subcommand of the same binary, roughly 200 to 300 extra lines. The host owns the pty and the libghostty terminal and listens on its own socket in a known folder. The server becomes a router that re-adopts the hosts' sockets when it starts. The screen survives because the host keeps the terminal. The cost is about 9 to 10 MB of RSS per pane: this daemon idled at 9.4 MB with no panes, and Go's runtime is that floor. At about 20 panes that is roughly 200 MB before scrollback (an estimate). There is also one more socket hop per byte, probably tens of microseconds (not measured).
- **Passing pty descriptors with SCM_RIGHTS (herdr).** Go supports this directly (`syscall.UnixRights` with `WriteMsgUnix` / `ReadMsgUnix`), so it is perhaps 60 to 100 lines. The new daemon also needs each terminal's state, sent as formatter or snapshot bytes. It only works for a planned handoff such as an upgrade; it does nothing for a SIGKILL or a crash, because nobody is left to send the descriptors.

**My pick:** the host process per pane, because it is the only one of the two that survives a crash, and in Go it is cheap to write. The memory cost is real, though. For a first version I would ship the single daemon plus `--resume` for agents, with metadata persisted. I would keep the protocol per pane so that the host split can come later without changing clients.

## Environment for panes (part 6)

Each pane gets these variables: `AMUX_PANE=<id>`, `AMUX_SOCK=<socket>`, `TERM=xterm-256color` and `COLORTERM=truecolor`. It loses `TMUX`, `TMUX_PANE`, `TERM_PROGRAM*`, `ITERM_SESSION_ID`, `TERM_SESSION_ID` and `LC_TERMINAL*`. Otherwise apps think they are inside tmux or iTerm2 and wrap their escape sequences for them.

A `~/.zshrc` may end with a line that attaches to tmux whenever `TMUX` is empty. I ran a full interactive login zsh (`zsh -i -l`) in a pane, and its prompt and plugins all loaded. `ZDOTDIR` pointed at a copy of the rc files whose last line reads `[[ -z $TMUX && -z $AMUX_PANE ]] && ...`. In the shell, `TMUX` was empty and `AMUX_PANE` was set, and `tmux list-clients` showed the same clients before and after. **measured**. The real files were not changed.

Options considered:

- **Recommended:** document a one-line change to the rc (`&& -z $AMUX_PANE`). It is honest, and somebody who leaves tmux makes that change anyway.
- **A fake non-empty `TMUX`:** stops the attach, but Neovim, Claude Code and others then believe they are in tmux and change their output (escape wrapping, clipboard, notifications). Rejected.
- **A `tmux` shim first on PATH that refuses `attach`:** tested, but the rc rebuilt PATH, so the real tmux was found again. Rejected.

## Day-long run (left running)

- Daemon pid **35598**, socket `~/.r2-core-go.sock`, log `<worktree>/tmp/run/dayrun.log`. The log gets a heartbeat line every 60 s (uptime, pane states, goroutines, heap) plus the status events. The first two heartbeats show `1:idle`, 6 goroutines and 0 MB of heap.
- The binary is a copy at `<worktree>/tmp/run/amux-dayrun`. Pane 1 runs `claude --setting-sources project,local --model claude-haiku-5-5 --resume <the spike's session>` in `tmp/proj-claude`. It is idle, with no pending prompt.
- To check it: `AMUX_SOCK=~/.r2-core-go.sock <worktree>/tmp/run/amux-dayrun list`, then `tail <worktree>/tmp/run/dayrun.log`.
- To stop it: `kill 35598`. SIGTERM removes the socket, and the Claude pane then gets SIGHUP and exits. Run `rm -f ~/.r2-core-go.sock` if the socket remains.

## Did each part of the hypothesis hold

- **Hold panes:** yes, 10 to 12 at once, with a heartbeat, and zero CPU when idle.
- **Survive detach and reattach:** yes, for the client. The daemon itself does not survive a SIGKILL with its panes; only `claude --resume`, or anything else that keeps its own state, comes back.
- **Redraw correctly with Neovim and Claude Code:** yes, 0 differing cells every time, in both client modes.
- **Surface agent status:** yes, with no hooks, including the trust dialog and the text of the permission message.
- **Well under 2,000 lines:** yes, about 640 lines for the daemon core and about 1,230 for everything.

## What a real implementation needs that the spike skipped

- **Restore after a daemon crash.** Persist pane metadata (folder, argv, agent session id), relaunch with `--resume`, and either keep periodic formatter snapshots or use the host-per-pane split above. Today a crash kills every pane.
- **One daemon at a time.** Check whether the socket is live before removing a stale one, and take a lock so that two daemons cannot start.
- **Back-pressure.** A slow client is cut off when its 4,096-frame queue fills; it can reattach. The tests never hit this, and it needs a deliberate policy.
- **Bounded redraw.** 50,000 lines of scrollback replay as 5 MB on every attach. Send the screen first and the scrollback lazily, or cap it.
- **Query answers while attached.** Decide who answers each query, and test against real terminals (iTerm2, Ghostty).
- **Session ids.** OSC 7501 gives the state but not the Claude session id; hooks or the session files are still needed (round 1).
- **Layout in the daemon.** Tabs, pane rectangles and the active pane, as JSON for agents.
- **The detach chord.** It must be configurable and not stolen from apps, and the outer terminal needs recovering after a client crash.
- **Composer input.** Bracketed paste, kitty keyboard decoding and re-encoding, and mouse routing.

## What this means for the design

- Build the core in Go on go-libghostty, unless the Rust spike shows a clear win. The binding costs nothing in code, and the whole core is small. Pin the binding commit and the library version. Vendor or mirror the binding, because fetching it through the proxy was unreliable.
- Make pass-through the default client and the formatter the attach mechanism, without the palette extra. Pass-through gets input right for free, and input is the landscape's biggest bug class (shift-enter and ctrl-enter included).
- Keep composing for an optional overview or side-by-side view, and expect it to carry most of the complexity. A native window is a better place to compose than a terminal inside a terminal.
- Read the pty without pauses. Measure wakeups before adding any batching, and if it is needed, batch adaptively: only when reads come back full.
- Catch SIGHUP rather than ignore it, and free terminals on kill. Budget about 1 MB of memory per pane for every 1,000 lines of scrollback.
- Agent status comes for free from libghostty's OSC 7501 handling. Put state, kind and message in the session list, and drive notifications from the event stream.
- Ask for the one-line `AMUX_PANE` check in the rc instead of faking tmux.

## Not done / could not read

- The day-long run has started but not finished; its result will be in the log.
- No mouse events were sent in either mode; I only checked that the mouse modes were mirrored. Kitty graphics, OSC 8 links and the outer terminal's own latency were not tested.
- The only outer terminals used were libghostty terminals and a private tmux server. I could not drive iTerm2 or the Ghostty app from here.
- Bubble Tea and tcell were not tried, and the host-per-pane and SCM_RIGHTS designs were assessed, not built.
- Codex was not run in a pane.
- CPU wakeups under heavy output were not measured after I removed the pause. Round 1's warning was 45,000 wakeups in 300 s at 100 MB, and my throughput test was too short to trigger that report.
- Also not done: a Linux build, Developer ID signing, and a soak test with many live panes.

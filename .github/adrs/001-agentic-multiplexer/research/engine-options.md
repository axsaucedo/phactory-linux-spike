# Why this and not that: the engine options

Round 1 desk research, written 2026-12-20. Nothing here was benchmarked; the emulators spike fills in the measured section. Every claim is graded: **measured** (I ran it, command given), **read** (I opened the primary page this session, URL given), **reported** (a search summary, a sub-worker's report or a secondary source).

## Summary

- A multiplexer is a terminal inside a terminal. Every pane needs a full terminal emulator in the server, because the server must redraw the screen for a client that attaches later. The choice of that emulator decides how faithful reattach is and which modern features (kitty keyboard, images, notifications) survive.
- There are two very different ways to show panes. **Compose**: the server paints every pane into one outer terminal, as tmux does; features the outer terminal has are lost unless the server re-implements them. **Pass through**: each session has its own real terminal surface (its own window, tab or view), and bytes flow to it untouched while attached; the emulator is only used on reattach and while nobody is watching. Splits then belong to the client, not the server. Boo and zmx do the second on the command line; cmux and the native agent terminals do it in a Mac window.
- libghostty-vt has become the default engine of the agent-era tools: 44 agent tools and 53 terminal apps in the awesome-libghostty list, plus Neovim, JetBrains and KDE (**read**). It ships what a multiplexer server needs and others leave to you: a VT formatter written for "recreate the screen in another terminal", a versioned binary snapshot to save and restore a whole terminal, callbacks for desktop notifications, progress, clipboard and the working directory, key and mouse encoders, and dirty-row render state.
- The main costs of libghostty-vt are a young 1.x C ABI (1.0 on 2026-11-06, 1.1 on 2026-12-10), a build that needs Zig 0.17 when 0.15.2 is installed here, and a dependency on one project's maintainers. All three are manageable; none is a reason to write our own.
- Writing our own emulator is the most expensive path and buys nothing the product needs. The engine is the well-understood part; the product is not.
- Recommendation: libghostty-vt as the engine, a Rust daemon that holds one terminal per pane and serves thin clients, starting with a TUI client inside iTerm and leaving room for a native Mac client. Runner-ups: the same in Go with go-libghostty; or keeping tmux as the engine through control mode. tmux stays the test oracle either way.

## Part 1: how it works

### 1.1 The pty: a fake serial line

A program like a shell or Claude Code does not draw pixels. It writes bytes to a file descriptor and reads key presses from it, as if it were talking to a 1970s terminal at the end of a serial cable. A **pty** (pseudo-terminal) is the kernel's fake cable. It has two ends:

```
   your program (Claude Code)              whoever plays "the terminal"
   ┌──────────────────────┐                ┌──────────────────────────┐
   │ writes "\e[1mHi"     │ ──► pty ──►    │ reads bytes, draws them  │
   │ reads keys           │ ◄── pty ◄──    │ sends key presses        │
   └──────────────────────┘   (kernel)     └──────────────────────────┘
        "slave" side                              "master" side
```

The kernel adds a little behaviour in between (line editing, Ctrl-C becomes a signal, the window size is stored there and a resize sends SIGWINCH). Everything else is a byte stream. Whoever holds the master side decides what the program "sees" as its terminal. In iTerm that is iTerm. Under tmux it is the tmux server.

### 1.2 What a terminal emulator does

A terminal emulator turns that byte stream into a grid of cells, and turns key presses back into bytes.

```
bytes in ─► parser ─► actions ─► screen state ─► (renderer draws it)
"\e[31mok"   (state     "set fg red"   grid of cells: char, colour,
             machine)   "print o,k"    bold, width; cursor; modes;
                                       scrollback; title; cwd ...
keys out ◄─ key encoder ◄─ "Ctrl+Shift+Enter" from the keyboard
```

The parts, in plain terms:

- **Parser.** A state machine (most follow Paul Williams' DEC parser diagram) that splits the stream into printable text and escape sequences. Sequences start with ESC: `ESC [ ... m` sets colours (SGR), `ESC [ H` moves the cursor, `ESC ] ... BEL` is an OSC (operating system command) carrying text such as a title.
- **Screen state.** The grid of cells. Each cell holds a character (or a cluster of code points, for emoji), its display width (1 or 2 columns), colours and attributes, and sometimes a hyperlink. Plus a cursor, tab stops, a scroll region, character sets.
- **Modes.** Dozens of switches programs flip: is the cursor visible, is the mouse reported, is bracketed paste on, which keyboard protocol is active, is synchronised output on.
- **Scrollback.** Lines that scrolled off the top. Only the primary screen has it.
- **Alternate screen.** A second grid with no scrollback that full-screen programs switch to (`ESC [ ?1049 h`). Neovim and less use it; when they exit you get your shell back untouched. Claude Code does not use it by default (it draws inline in the main screen), which is one cause of its scrollback trouble under tmux (see 1.7).
- **Reflow.** When the width changes, soft-wrapped lines are re-wrapped instead of being cut. Neovim's 10-year-old issue "terminal text clipped after resize" was only fixed by moving to libghostty-vt (**read**, https://github.com/neovim/neovim/pull/43184).
- **Mouse.** Clicks and scrolls are encoded back into bytes in one of several formats (SGR 1006 is the modern one).
- **Keyboard protocols.** Legacy encoding cannot tell Ctrl-I from Tab, or report Shift+Enter. The **kitty keyboard protocol** (`CSI > flags u`) fixes that with unambiguous codes; xterm's `modifyOtherKeys` is an older partial fix. Shift+Enter for a newline in Claude Code depends on this.
- **OSC sequences** that matter here: OSC 52 (a program writes to the system clipboard, even over ssh), OSC 8 (clickable hyperlinks), OSC 133 (shell prompt marks: "a prompt starts here, a command runs here, it exited with 1"), OSC 7 (the current directory), OSC 9 and OSC 777 (desktop notifications), OSC 9;4 (a progress bar). For an agent multiplexer, OSC 9/777 and OSC 9;4 are free status signals: the agent tells the terminal "I need you" or "I am 40% done".
- **Images.** Three protocols: sixel (old, bitmaps), iTerm2's inline images (OSC 1337), and the kitty graphics protocol (the richest, images placed in cells and managed by id).
- **Queries.** Programs ask the terminal questions and wait for answers: "where is the cursor" (DSR), "what are you" (DA), "what is your background colour" (OSC 11). If nobody answers, some programs hang or guess. A detached multiplexer must answer on the terminal's behalf.

### 1.3 Why a multiplexer needs an emulator in every pane

tmux sits between the program and your real terminal. The program writes to tmux's pty, not to iTerm. If tmux just forwarded the bytes, two panes would scribble over each other, and nothing would be left to show when you reattach. So tmux parses every pane's output into its own screen state, and then draws all panes into your real terminal itself.

```mermaid
flowchart LR
  A[Claude Code] -- bytes --> P1[pty 1]
  B[shell] -- bytes --> P2[pty 2]
  P1 --> E1[emulator 1: grid]
  P2 --> E2[emulator 2: grid]
  subgraph server [multiplexer server]
    E1 --> C[compositor: lay out panes, borders, status bar]
    E2 --> C
  end
  C -- new escape sequences --> T[outer terminal: iTerm]
```

This is the whole engine question in one picture. The quality of the emulators decides whether the server understands what the programs asked for. The compositor decides what reaches the outer terminal. Anything the server's emulator does not understand is dropped, and anything the compositor does not re-emit never reaches iTerm.

### 1.4 Detach and reattach

When you detach, the programs keep running and keep writing. The server keeps feeding their bytes to its emulators. When a client attaches (a new iTerm window, after a reboot of iTerm, over ssh), it starts from a blank screen. The server must make that screen look exactly like the current state: clear, then draw every visible cell with its style, put the cursor back, and re-send every mode the program had switched on (mouse reporting, bracketed paste, keyboard protocol, cursor shape). If it forgets a mode, the program still thinks it is on and the client does not: for example the mouse stops working in Neovim, or Shift+Enter submits instead of adding a line.

```mermaid
sequenceDiagram
  participant P as program
  participant S as server (emulator)
  participant C as new client
  P->>S: output while nobody is attached
  S->>S: keeps the grid, modes, title, cwd up to date
  S-->>P: answers queries (cursor position, colours)
  C->>S: attach (size 200x50)
  S->>P: resize pty, SIGWINCH
  S->>C: clear + redraw grid + restore modes + cursor
  P->>S: new output
  S->>C: forwarded or re-composed output
```

Holding the state is not optional. abduco and dtach hold none and only forward bytes, so a reattached screen stays blank until the program redraws on its own (**reported**, sub-worker summary of their READMEs; see 3.4).

### 1.5 Client and server

Every serious multiplexer is split in two. The **server** is a long-lived process (a daemon) that owns the ptys and the emulators; it survives when your terminal app quits. The **client** is what you run in a terminal window: it puts your terminal into raw mode, sends your keys to the server over a Unix socket, and draws what the server sends back. tmux, Zellij, WezTerm's mux, Boo and zmx all work this way; they differ in what goes over the socket (section 3.5).

A crash of the server loses every pane. That is why persistence must come first, and why a snapshot format (save a terminal to disk, bring it back) is worth a lot in the emulator choice.

### 1.6 What gets lost in a nested setup

With tmux in iTerm there are two emulators in series: tmux's and iTerm's. A feature works only if the program can ask for it, tmux understands it, tmux re-emits it in a form iTerm understands, and iTerm supports it. Every link can break.

| Feature | What happens through tmux 3.4 (the version installed) |
|---|---|
| True colour | Works only if tmux is told the outer terminal supports it (`terminal-features ... RGB` or `Tc`). A classic setup bug. |
| Kitty keyboard protocol | tmux does not speak it to the inner program, even in 3.8a; it offers its own `extended-keys` (xterm `modifyOtherKeys`/CSI u, reworked in 3.5). PRs for kitty keyboard were closed unmerged; one is "potentially for 3.9". Shift+Enter and similar chords need tmux options on both sides. |
| Images | Kitty graphics: not in any released tmux; landed on master for the unreleased 3.9 behind a build flag. Sixel: only if tmux was built with it (3.4 added it). Otherwise only through `allow-passthrough`, which bypasses tmux and breaks as soon as you switch pane or scroll. |
| OSC 52 clipboard | Works with `set-clipboard on` and an outer terminal that accepts it. |
| OSC 8 hyperlinks | Supported since tmux 3.4 if the outer terminal declares it (`hyperlinks` feature). |
| OSC 9 / 777 notifications | Swallowed unless wrapped in tmux's passthrough (`ESC Ptmux; ...`) and `allow-passthrough on`. A program has to know it runs under tmux. |
| Synchronised output (mode 2026) | Not implemented for inner programs before tmux 3.7 (3.8a is the latest release, from 2026-12-09). tmux 3.4 wraps its own redraws in it, but a pane's begin/end frames are not passed on, so a full agent redraw can tear. |
| Scrollback | tmux keeps its own; the outer terminal's native scrollback and search see only tmux's drawing. Mouse selection crosses pane borders. |
| Focus events | Off by default (`focus-events on` needed), matters to Neovim's autoread. |

The table rows are **reported**: a sub-worker read tmux's CHANGES file and man page (https://github.com/tmux/tmux/blob/master/CHANGES) and the tmux roadmap issue #5406.

**A tiny experiment confirms the notification and image rows** (**measured**, 2026-12-20, tmux 3.4 on a private server `tmux -L eo-exp -f <conf>`; a Python `pty.fork` captured every byte the tmux client wrote to its "outer terminal" while a pane printed OSC 9, OSC 777, OSC 8, OSC 52, a mode 2026 frame and a kitty graphics APC; scripts in this worktree's `tmp/exp/`, `cap.py` and `emit.sh`). With `terminal-features` declaring hyperlinks, sync and clipboard: OSC 8 and OSC 52 reached the outer terminal; OSC 9, OSC 777 and the kitty image did not, with `allow-passthrough` on or off; a pane's `?2026h` was not forwarded as such, but tmux wrapped its own redraws in it. An OSC 9 wrapped in tmux's `ESC Ptmux;` envelope got through only with `allow-passthrough on`. So today an agent's "I need you" notification dies inside tmux unless the agent knows it is under tmux and wraps it.

The direction is clear either way: **every feature the outer terminal has must be re-implemented by a composing multiplexer**, and tmux is perpetually catching up. zmx's author puts it as "native scrollback, terminal notifications, and terminal titles now just work" after leaving tmux (**read**, https://bower.sh/you-might-not-need-tmux), and quotes kitty's author that multiplexers "act as a drag on the ecosystem as a whole".

### 1.7 What agent TUIs ask of an emulator

Claude Code and Codex are the heaviest users of a terminal here. What they ask of the emulator under them:

- **Synchronised output (DEC mode 2026).** The program says "begin frame", draws, then "end frame", and the terminal shows the whole frame at once. Without it a full redraw tears and flickers. Claude Code probes for it at start and uses it when the terminal says yes. Its changelog first claimed 2.1.200 "fixed flicker under tmux 3.4+ by enabling sync output", then corrected in 2.1.212 that tmux through the 3.6 series does not implement it (**reported**, sub-worker reading of https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md and https://code.claude.com/docs/en/fullscreen).
- **Heavy redraw.** Claude Code has two renderers. "Classic" draws on the main screen and leaves the conversation in the terminal's native scrollback, which is what makes resize and Ctrl-L duplicate or flood scrollback. "Fullscreen" (once called no-flicker mode) uses the alternate screen like Neovim, sends only changed cells, captures the mouse and scrolls in-app; it is the default for new users since 2026 and is turned off under iTerm's tmux `-CC` mode, which the docs call incompatible (**reported**, same sources). Codex's TUI (Rust, ratatui and crossterm) uses an inline viewport with history in normal scrollback, wraps frames in synchronised updates, and has an `alternate_screen = always | never | auto` setting whose auto mode looks for multiplexers (**reported**, sub-worker reading of `codex-rs/tui` in openai/codex). So the emulator has to be good at both styles: a flood of main-screen redraws feeding scrollback, and an alternate-screen app with the mouse.
- **Wide and emoji characters.** Spinners, emoji and box drawing. If the multiplexer and the outer terminal disagree on a character's width (1 or 2 columns), every later cell on the line shifts and the screen garbles. Mode 2027 (grapheme clustering) lets program and terminal agree; herdr configures it through libghostty-vt (**read**, `vendor/libghostty-vt.patches.md` in https://github.com/herdrdev/herdr).
- **Bracketed paste.** Pasted text arrives wrapped in markers so the agent does not treat a pasted newline as "submit". A multiplexer that loses the mode on reattach turns a paste into a burst of submitted prompts. Codex has a tmux issue where paste plus Enter wedges the composer (#28167, **reported**).
- **Focus events.** The terminal tells the program when its pane gains or loses focus (mode 1004). Agents can use it to decide when to notify; tmux needs `focus-events on`.
- **Keyboard protocol.** Shift+Enter for a newline needs the kitty protocol or modifyOtherKeys. `/terminal-setup` failing inside tmux is one of Claude Code's most commented tmux issues (#6072, **reported**).
- **Notifications and titles.** Agents emit OSC 9/777 for "needs you" and set the title to their task. In tmux these are swallowed (measured in 1.6); Claude Code's changelog says notifications reach the outer terminal only with `allow-passthrough on` (**reported**).

The size of the pain, by issue counts (**reported**, a sub-worker ran the GitHub search API on 2026-12-20): anthropics/claude-code has 332 issues with "tmux" in the title, 38 open, and 3,113 mentioning it anywhere. Rough themes in the titles: agent teams spawning tmux panes (about 144), rendering, flicker and scroll (about 92), keys, paste, mouse and focus (about 88), notifications and titles (about 47), images and colour (about 25). The most commented, "screen flicker" (#769), has 308 comments. openai/codex has 55 tmux-titled issues, mostly scroll, colour, paste and hangs.

What this means for the emulator: it must implement modes 2026, 2027, 2004 (bracketed paste), 1004 (focus), the kitty keyboard protocol and the notification OSCs, and the server must re-send all of these modes on reattach. A composing server must also forward them to the outer terminal, which is exactly where tmux keeps falling behind.

## Part 2: the emulator options

### 2.0 What to judge an emulator on

For a multiplexer server, not for a terminal app, these are the questions that matter:

1. **State.** Does it hold the full screen, modes, title, cwd and scrollback, and let you read it?
2. **Reattach.** Can it write the screen back out as escape sequences that recreate it in another terminal, modes included? This is the feature most libraries do not have, and everyone who lacks it writes their own, badly.
3. **Persistence.** Can the whole terminal be saved to disk and restored after the server restarts?
4. **Reflow.** Does scrollback re-wrap on resize?
5. **Damage tracking.** Can it tell you which rows changed, so a client gets diffs and not full screens?
6. **Encoders.** Does it turn key and mouse events into bytes for the current modes (kitty keyboard, SGR mouse)? Without this the server must know every keyboard mode itself.
7. **Side effects.** Does it surface notifications, clipboard writes, title and cwd changes, and answer queries while detached?
8. **Images.** Kitty graphics, sixel.
9. **Evidence of correctness.** Tests, fuzzing, conformance runs, and how many people run it daily.
10. **Cost of owning it.** Language, build, ABI stability, release cadence, bus factor, licence.

### 2.1 libghostty-vt (Ghostty's engine as a C library)

**What it is.** The emulation core of the Ghostty terminal, written in Zig and exported as a C library with no threads, no window, no pty and no renderer. You feed it bytes, it holds the terminal, you ask it questions. MIT. (**read**, https://mitchellh.com/writing/libghostty-1-0 and the headers in `include/ghostty/vt/` at ghostty commit ef34846 of 2026-12-19.)

**How you embed it.** From C, or anything with a C FFI. Official examples exist for C, C++, Zig, Swift (an XCFramework) and WebAssembly (`example/` in the repo, **measured** by listing it). Community bindings: Rust (libghostty-rs, by a Ghostty maintainer, 429 stars, pushed today), Go (go-libghostty by Mitchell Hashimoto himself, 171 stars, cgo, static link by default, "I'm not promising any API stability yet" for the Go API), and about ten other languages (**measured**, `gh api repos/...`; **read**, their READMEs). Building it from source needs **exactly Zig 0.17.x** ("Zig 0.16 and Zig 0.18 do not" work, `PACKAGING-LIBGHOSTTY.md`, **reported** by a sub-worker; `minimum_zig_version = "0.17.0"` at tags vt-1.0.0 and vt-1.1.0, **measured** with `gh api .../contents/build.zig.zon?ref=<tag>`). This laptop has Zig 0.15.2 (**measured**, `zig version`), so the first build means installing a second Zig side by side or using a prebuilt library. The release tarball is about 4 MB against about 40 MB for the full repo archive (**reported**, Neovim PR review).

**What it gives you**, from the headers (**read**, `include/ghostty/vt/*.h`, 15,796 lines, **measured** with `wc -l`):

- A whole terminal: `ghostty_terminal_new`, `ghostty_terminal_vt_write`, resize with reflow, primary and alternate screens, scrollback limited by bytes or lines.
- **A formatter for reattach.** `ghostty_formatter_*` turns the terminal into plain text, HTML or VT. The header says VT output "is meant to be written to another terminal to recreate the screen", and twelve "extras" add palette, modes, scroll region, tab stops, cwd (OSC 7), keyboard modes, cursor, style, hyperlink, protection, kitty keyboard flags and character sets. This is exactly the reattach redraw of 1.4, done for you. Boo uses it for that (**read**, https://github.com/coder/boo README, Architecture).
- **Snapshots for persistence.** `ghostty_snapshot_encode` and a decoder save and restore the complete state, including half-parsed input, ordered so the visible screen restores first and old scrollback streams in after. Caveat: "Snapshot format version 1 is a work in progress and doesn't carry a binary-compatibility guarantee" (**read**, `dist/doxygen/pages/guides/snapshots.md`). So a snapshot on disk may not load after a library upgrade. A VT-formatted dump is plain escape sequences and always replays.
- **Render state with dirty rows.** `ghostty_render_state_*` copies what is needed for one frame and iterates only dirty rows (`row_iterator_next_dirty`), with stable row ids across updates. This is damage tracking for a client protocol.
- **Encoders** for keys (legacy, modifyOtherKeys, kitty), mouse, focus and paste, driven by the terminal's current modes.
- **Effects**: callbacks for writing replies to the pty (so queries are answered while detached), bell, title, pwd changes, clipboard read and write, **desktop notifications via OSC 9 and OSC 777**, **progress reports**, colour scheme queries, and unknown sequences (**read**, `GHOSTTY_TERMINAL_OPT_*` in `terminal.h` and `guides/effects.md`). For an agent multiplexer, the notification and progress callbacks are status signals for free, and the unknown-sequence callback is a ready-made log of what we do not handle.
- Kitty graphics (decoded with Wuffs), search, selection. Each optional feature can be compiled out (`-Dvt-features`, **read**, `pages/features.md`).

**What it leaves to you.** The pty, the process, the socket, layout of panes, drawing (fonts, GPU), and any wire protocol. Sixel is not listed among its image protocols in what I read.

**Evidence of correctness.** 3,683 Zig tests under `src/terminal` (**measured**, `grep -rh '^test "' src/terminal | wc -l`); AFL++ fuzzing on dedicated machines around the clock (**read**, `pages/stability.md`); esctest runs headless in CI, reporting only (**read**, `test/esctest/README.md`). Neovim's terminal test suite found five bugs, fixed upstream before the switch merged (**read**, PR 43184). It is the engine of the Ghostty app (65,317 stars, **measured**) and, per its author, of more terminals than the app itself.

**Maturity and ABI.** 1.0 on 2026-11-06, 1.0.1 on 11-11, 1.0.2 on 11-24, 1.1.0 on 12-10 (**measured**, tag dates via `gh api`). The C ABI is semver: minor releases only add functions, types, enum values and fields at the end of sized structs; nothing is removed or re-typed; checked in CI with libabigail (**read**, `pages/stability.md` and the 1.0 post). Behaviour changes come as new functions. The Ghostty README still says the API signatures "are still in flux" in one place (**reported**), an inconsistency worth knowing about.

**Bus factor and cost.** Mitchell Hashimoto has 12,397 of the commits; the next contributor has 1,056 (**measured**, `gh api repos/ghostty-org/ghostty/contributors`). 362 commits touched `src/terminal` in the last 90 days (**measured**). So it is very active and very dependent on one person, though its user base (JetBrains, Neovim, KDE, OrbStack, per the 1.0 post, **read**) makes abandonment unlikely to go unnoticed. Downstream projects carry patches: herdr vendors the source with tracked local patches, for example one exposing the modifyOtherKeys mode as a query (**read**, `vendor/libghostty-vt.patches.md` in herdrdev/herdr).

**Who chose it, and who left something for it.**

- **Neovim** replaced libvterm on 2026-12-12 (+2,870, -13,103 lines). Reasons: libvterm "is missing some features and moving too slowly"; the headline gain is scrollback reflow, closing a 10-year-old issue; it also fixed underline colours, ncurses colour init and a crash on resize with Codex running inside (**read**, https://github.com/neovim/neovim/pull/43184 and linked issues; **reported**, the tracking issue #33155 and news.txt via sub-worker). Costs: an adapter layer, changed default colours, and Zig in the build, which a packager objected to.
- **herdr** launched on 2026-03-27 with the vt100 crate and switched to libghostty-vt nine days later in 0.4.0 ("The legacy vt100 pane backend has been removed, making Ghostty the single terminal backend") (**read**, herdr CHANGELOG.md lines 1185-1188). Fixes that followed mention wrapped-text copy and wide characters.
- **Boo** (Coder, Zig): "GNU screen works the same way boo does... But that emulator is decades old... Whatever it doesn't understand gets dropped or mangled on redraw" (**read**, README).
- **zmx** (Zig, 2,343 stars): session persistence only, restores state on reattach with libghostty-vt (**read**, README and https://bower.sh/you-might-not-need-tmux).
- **cmux** embeds the full libghostty (renderer included) through a Ghostty fork as a git submodule (**measured**, `.gitmodules`).
- The awesome-libghostty list has 161 entries: 53 terminal apps and clients, 44 "AI tools and agent orchestration", 28 libraries (**measured**, counting `- [` lines per section). Rex, Mitchell Hashimoto's own closed-source agent workspace, is reported to be a Go server on libghostty with a Swift app (**reported**, secondary articles only).

**Verdict.** The best fit by a wide margin for a server: it is the only option here that ships reattach formatting, full-state snapshots, encoders and notification callbacks together. The costs are Zig in the build, young 1.x releases, and one dominant maintainer.

### 2.2 libvterm

**What it is.** A small C99 library by Paul Evans: VT220/xterm emulation, callback-based, "doesn't call malloc in normal running" (**reported**, sub-worker read of https://www.leonerd.org.uk/code/libvterm/). Its home is a Bazaar branch on Launchpad; the last listed release is 0.3.3 and the page was last modified in January 2023. Neovim's GitHub mirror is now archived (**reported**). Vim's `:terminal` still uses a modified bundled copy, and Emacs' vterm package builds on it.

**What it gives and lacks.** Screen state and callbacks; no reattach formatter, no snapshot. Scrollback is the embedder's job, which is exactly where Neovim struggled with reflow for ten years. No primary source found this session on kitty keyboard, images or OSC 8 (**not verified**; my understanding is it lacks the first two).

**Verdict.** The case study in why not to pick a slow-moving small library: Neovim, its biggest user, just left it for the reasons a multiplexer would care about most. Not a candidate.

### 2.3 xterm.js headless

**What it is.** The emulator inside VS Code, Tabby, Hyper, Wave and most web terminals, in TypeScript. `@xterm/headless` runs it without a DOM, and `@xterm/addon-serialize` writes the buffer back out as escape sequences. xterm.js 6.0.0 shipped 2025-12-22 (**reported**, sub-worker `gh api`).

**How VS Code uses it** (**reported**, sub-worker read of `src/vs/platform/terminal/node/ptyService.ts` in microsoft/vscode): a separate pty-host process keeps one headless xterm per terminal next to its node-pty process. Every byte from the pty is written into it. When the window reloads or reconnects, VS Code serialises the headless buffer (with or without scrollback and the alternate screen) and the new window's xterm replays it. After a full restart only the screen text comes back; the processes are gone. This is the same design as a multiplexer server, in Node.

**Limits.** Serialisation fidelity has open bugs: SGR mouse mode not restored (#6333), saved cursor, charset and pending wrap lost (#6232), scroll region written after the cursor so the cursor jumps home (#6233), no image serialisation (#5845) (**reported**, open issues in xtermjs/xterm.js). It needs a Node or browser runtime, so a Zig, Rust or Go server would run it as a sidecar. No performance numbers found.

**Verdict.** The right engine only if the client is a web page and the server is Node. Even then, libghostty-vt now builds to WebAssembly under 1 MB with an xterm.js-compatible wrapper, ghostty-web (**read**, 1.0 post). Not a candidate for the server.

### 2.4 Keep tmux as the engine, through control mode

**What it is.** `tmux -CC` turns tmux into a server that speaks a line protocol instead of drawing. iTerm2 uses it to show tmux windows as native tabs and panes as native splits, drawn by iTerm itself; tmux only keeps the processes and state. George Nachman, iTerm2's author, designed it (**reported**, https://github.com/tmux/tmux/wiki/Control-Mode via sub-worker).

**What goes over the wire.** Each command's reply is wrapped in `%begin ... %end`. Asynchronous lines start with `%`: `%output %<pane> <bytes>` carries the raw bytes a pane wrote (control characters and backslash escaped as octal), plus `%layout-change`, `%window-add`, `%session-changed`, `%pause`/`%continue` for flow control, and format subscriptions. A sub-worker ran it on a private server (**measured**, `printf 'list-windows\n' | tmux -L engine-options-cc -C new-session -x 80 -y 24`):

```
%begin 1797755166 524 0
%end 1797755166 524 0
%window-add @0
%sessions-changed
%session-changed $0 0
%begin 1797755166 530 1
1: zsh* (1 pane) [80x24] [layout b25d,80x24,0,0,0] @0 (active)
%end 1797755166 530 1
%exit
```

**What it gives.** Persistence, sessions, layouts, and a mature server (tmux 3.8a, very active), with zero emulator work on our side for the server. The client still needs its own emulator for each pane, because `%output` is raw bytes. On attach the client must ask `capture-pane` for each pane's screen, which is tmux's 3.4-era emulator speaking.

**What it costs.** Everything in 1.6 stays true, because tmux's own emulator is still the one that keeps state and answers queries: no kitty keyboard, notifications swallowed, images not kept. iTerm2 is the only mature client after many years; WezTerm's control-mode support has been an open tracking issue since 2020 with latency, deadlock and broken-pipe bugs; Ghostty's is an open issue, though it has a parser (**reported**). Claude Code turns its fullscreen renderer off under `-CC` and once flooded the control pipe enough to pause the terminal (**reported**, changelog). Agent features would be scraped from tmux formats and hooks.

**Verdict.** A credible fallback and the fastest path to a native-looking client, but it ties the product to the emulator we are trying to get away from. Its best use is as the **test oracle** (the prior research's plan) rather than the engine.

### 2.5 Write our own

**What it is.** A parser (a few hundred lines; the DEC state machine is well documented), a grid, scrollback with reflow, a few hundred escape sequences and modes, key and mouse encoders, a reattach formatter, Unicode width tables, images.

**Evidence of cost.** Ghostty's terminal core is about 216k lines of Zig with 3,683 tests (**measured**, `wc -l` and grep on `src/terminal`). DanTerm, an agent-built pure-Swift terminal, took about seven months of commits to reach signed releases (**measured** in the prior research). tmux-rs, a hand port of tmux to Rust, took one person six months and is "easy to crash" (**read** in the prior research). Everyone in the agent space who started small left for libghostty: herdr in nine days, Boo by design.

**What it buys.** Full control and no Zig. Neither matters to the product the owner described. The strong conformance sinks (esctest, vttest) would make it verifiable, which is why the software-factory research liked it as a factory project, but that is a different goal from replacing tmux soon.

**Verdict.** Not for this project. Revisit only if every library fails the emulators spike on recorded sessions.

### 2.6 alacritty_terminal (Rust)

**What it is.** The state and grid library extracted from the Alacritty terminal, with the `vte` parser underneath. Apache-2.0. Version 0.26.0 of 2026-04-06; 106 reverse dependencies on crates.io and 3.9 million downloads (**reported**, sub-worker via the crates.io API). Zed's terminal uses a pinned fork of it and Lapce a git dependency (**reported**, their Cargo.toml). Zellij uses it only as a dev-dependency, as a **test oracle** for its new native client (**reported**, `zellij-terminal/Cargo.toml`), which is a useful precedent for differential testing.

**Gives.** Grid with scrollback, reflow on resize, damage tracking, selection, vi mode, regex search; it tracks the kitty keyboard mode flags. About 10k lines and 138 tests plus 50 reference-test files (**reported**).

**Leaves to you.** Key encoding: it lives in the Alacritty app, and the maintainer closed a request to move it into the crate on 2026-12-15, saying "I do not want Alacritty to ever support the full extent of [kitty] protocol" (**reported**, alacritty#9130). No images at all (graphics issue open since 2021). No ANSI redraw for reattach; a serde feature can dump the grid as data, and a bug opened today shows deserialising crafted data is unsafe (#9142) (**reported**). No notification or clipboard surfacing beyond events you wire up.

**Maturity and cost.** 0.x with roughly one breaking change per release, a release every 3 to 8 months; 4 commits to the crate in 90 days; one main maintainer (**reported**). Stable and slow, which is good for a library, but slow because it is deliberately minimal.

**Verdict.** The best pure-Rust option if Zig must be avoided, but you would write the reattach formatter, the key encoder and image support yourself, which is a large share of what a multiplexer server needs.

### 2.7 wezterm-term and termwiz (Rust)

**What it is.** The emulator core of WezTerm, which has its own built-in multiplexer. `wezterm-term` is **not published on crates.io**; you take it as a git dependency from the monorepo. `termwiz` (the surrounding toolkit) is, at 0.23.3 from March 2025 (**reported**). MIT.

**Gives.** The most complete Rust feature set: sixel, iTerm2 and kitty images, kitty keyboard flags and a kitty key encoder, reflow, and a surface type with change-based diffing (**reported**, file listing and grep).

**Maintenance.** The last tagged WezTerm release is from 2024-02-03; nightlies continue. 69 commits in 90 days, most by a second committer; the original author's last commit was 2026-10-10. A "next release" checklist issue has been open since October 2024 (**reported**). The prior research measured the same slowdown.

**Verdict.** Richest Rust engine, worst maintenance outlook, and not packaged for embedding. Not a candidate except as a source to read.

### 2.8 vt100 and vte (Rust)

**vte** is only the parser state machine (Paul Williams' diagram) with no meaning attached: 113 million downloads, 223 dependents, stable (**reported**). Everything else in the Rust list uses it, so it is the right base only if we write our own.

**vt100** (0.18.1, 2026-10-19, MIT) is small (depends on vte, unicode-width, itoa) and has exactly the reattach primitive: `contents_formatted`, `contents_diff(prev)`, `state_formatted`, `input_mode_formatted` (**reported**, sub-worker grep of `screen.rs`). That is why shpool uses a fork of it for its reattach redraw, and why herdr started on it. But it has **no reflow**, no images, no key encoding and no kitty keyboard tracking; maintenance came back in October 2026 after a 15-month gap (**reported**). herdr left it after nine days (2.1) and Turborepo replaced its vendored vt100 with libghostty-vt in June 2026 because "Ghostty's VT library is actively maintained, supports modern terminal features" (**reported**, vercel/turborepo#13135).

**avt** (asciinema's virtual terminal, Apache-2.0, 0.21.0) is another small Rust option with dirty-row observers and OSC 133, moving fast; not evaluated further (**reported**).

**Verdict.** Fine for a quick prototype or a test harness; two serious users already outgrew it.

### 2.9 Zellij's own grid

Zellij's emulator is `zellij-server/src/panes/grid.rs`, 7,743 lines, in a panes directory of 25,946 lines, on the `vte` parser, with sixel support and about 455 grid tests (**reported**, `wc -l` and grep by a sub-worker). It is tied to Zellij's internals and not usable on its own. Zellij renders changed chunks of each pane into ANSI on the server and sends them to a thin client. Its new native client has a separate emulation module with kitty and sixel. MIT.

**Verdict.** Not embeddable. Worth reading as the most-tested composing design (about 6,500 Rust tests across the project, **reported**).

### 2.10 Go options

- **charm.land/cvt** (Charm's emulator, previously `charmbracelet/x/vt`, now deprecated in its favour): v1.0.0 on 2026-12-04, v1.0.1 on 12-16, Apache-2.0, about 20.7k lines and 209 test and fuzz functions, with reflow, kitty keyboard and graphics, sixel, damage, selection, search, OSC 133 and a `Render()` that returns the screen as ANSI, a reattach primitive (**reported**, sub-worker listing of the repo and pkg.go.dev). It is three weeks old as a v1, and 67 of its 71 commits are by one community contributor. Used inside Charm's own tools (Bubble Tea, VHS, Crush).
- **hinshun/vt10x**: last commit in 2022, no reflow, no modern protocols. Dead (**reported**).
- **go-libghostty**: cgo bindings to libghostty-vt by Mitchell Hashimoto (2.1). Another route runs libghostty-vt as WebAssembly inside Go (hauntty), which avoids cgo at some speed cost (**reported**, not evaluated).
- **creack/pty** is the standard Go pty package: 1,263 importers, quiet but stable (**reported**).

**Verdict.** In Go, use go-libghostty. cvt is the pure-Go fallback to watch, and a good second engine for the emulators spike.

### 2.11 Others looked at and set aside

- **rio-vt** (Rust, MIT, from the Rio terminal): an embeddable core with images and a C ABI sibling; its maintainer's own benchmark claims parsing several times faster than alacritty_terminal, but a PR to put it in Zed was closed on process grounds, and one person writes 86 of 94 recent commits (**reported**, zed#62149). Too young and too dependent on one person.
- **libtsm** (C): a small VT state machine, little activity, no modern features found (**reported**).
- **Microsoft Terminal's** core is not a published library (**reported**).
- **SwiftTerm** (Swift): a pure-Swift emulator, active; relevant only if the server were Swift, which it should not be (**reported**).

### 2.12 Side by side

| | libghostty-vt | alacritty_terminal | wezterm-term | vt100 | charm cvt | libvterm | xterm.js headless | tmux -CC | Our own |
|---|---|---|---|---|---|---|---|---|---|
| Language, embedding | Zig core, C ABI; Zig, Rust, Go, Swift bindings | Rust crate | Rust, git dep only | Rust crate | Go module | C | TypeScript, Node sidecar | tmux process | any |
| Reattach redraw as VT | Yes, formatter with 12 state extras | No | Partly (surface diffs) | Yes, formatted and diff | Yes, `Render()` | No | Yes, serialize addon, known gaps | via capture-pane | write it |
| Full-state save and restore | Yes, snapshot (format not yet stable) | serde of grid | No | No | Scrollback sink | No | Yes (text) | tmux-resurrect | write it |
| Reflow | Yes | Yes | Yes | No | Yes | Weak | Yes | Yes | write it |
| Damage tracking | Dirty rows with stable ids | Yes | Yes | Diffs | Yes | Callbacks | Yes | n/a | write it |
| Key and mouse encoding | Yes, kitty included | No | Yes, kitty included | No | Yes | Partial | Yes | tmux's | write it |
| Images | Kitty | None | Sixel, iTerm2, kitty | None | Kitty, sixel | None | Addon | Sixel build option | write it |
| Notification and clipboard callbacks | Yes (OSC 9, 777, 52, progress) | Events | Yes | No | Partial | Callbacks | Events | swallowed | write it |
| Tests and fuzzing | 3,683 tests, AFL++ 24/7, esctest in CI | 138 tests, ref tests | about 120 tests | 166 tests, fuzz | 209 tests and fuzz | small | large | 409 regress scripts | ours |
| Release and ABI | 1.x semver ABI since 2026-11 | 0.x, breaks each release | no releases since 2024 | 0.x | v1 since 2026-12 | last release about 2023 | 6.x | stable | ours |
| Bus factor | One dominant author, large user base | One maintainer | Slowing | Two | One contributor | One, archived mirror | Microsoft | tmux maintainer | us |
| Licence | MIT | Apache-2.0 | MIT | MIT | Apache-2.0 | MIT | MIT | ISC | ours |
| Agent-era users | herdr, Boo, zmx, cmux, Turborepo, Neovim, 40+ agent tools | Zed | WezTerm | shpool, mprocs, tui-term | Charm tools | Vim, Emacs vterm | VS Code, Superset, Wave | iTerm2 | DanTerm |

Grades as in the sections above; cells are a summary, not new claims.

## Part 3: where it is drawn

### 3.1 Two models before four places

Section 1.3 showed tmux's model: one server, one outer terminal, the server **composes** every pane into it. There is a second model, and it matters more than the choice of toolkit:

```
COMPOSE (tmux, Zellij, herdr TUI)          PASS THROUGH (Boo, zmx, cmux, native agent apps)
┌──────────── iTerm ────────────┐         ┌── surface A ──┐ ┌── surface B ──┐
│ pane A │ pane B │ status bar  │         │ session A     │ │ session B     │
└───────────────────────────────┘         └───────────────┘ └───────────────┘
   one emulator in iTerm, which                each session gets its own real
   only sees what the server drew              emulator; bytes flow to it as-is
```

In pass-through, while you watch a session its bytes go straight to a real emulator, so kitty keyboard, images, notifications, native scrollback and search work without the server re-implementing them. The server's emulator is used only to redraw on attach and to answer queries while nobody watches. Boo does this byte for byte while attached (**read**, Boo README), and zmx does the same (**reported**). The price: splits and tabs can no longer be faked inside one terminal. They need either several real terminal surfaces (a native window with many terminal views, as cmux does) or a window manager. Boo and zmx simply have no splits.

A composing TUI can still be good, but every feature has to be carried across by hand, forever. herdr's open issues show the tax even on libghostty-vt: kitty images that vanish, OSC colour replies leaking into pane input (**reported**, herdr #6441, #5561, #5995).

### 3.2 The four places

| | TUI inside iTerm | Native Mac window | Web or webview | Hybrid: one daemon, several clients |
|---|---|---|---|---|
| Model | Compose (or pass-through for a single pane) | Pass-through, one terminal view per pane | Compose in the page, xterm.js or libghostty WASM per pane | Daemon holds state; each client picks |
| Real sidebar, badges | Drawn in characters | Yes, AppKit or SwiftUI | Yes, HTML | Per client |
| OS notifications | Only if iTerm passes OSC 9/777 | Yes, native, clickable | Through the browser or Electron | Daemon can send them itself |
| Images, fonts, ligatures | Only what the composer re-emits; fonts are iTerm's | Full, our renderer or libghostty's | Good in xterm.js addons | Per client |
| Works over ssh | Yes | No, needs a remote protocol | Through a web server | The TUI client does |
| Cost to build | Lowest: one binary | High: renderer, input methods, menus, signing | Medium, plus Electron or Tauri weight | Highest in total, but staged |
| How it is tested | Screen snapshots (ratatui TestBackend plus insta, Zellij's 158 snapshot files), end-to-end on a real pty (Boo), and tmux as an oracle | XCTest and XCUITest (cmux, Ghostty), driving the app through its socket (cmux's Python tests); feel needs a person | Playwright; xterm.js headless | Daemon tested headlessly; clients thin |
| Who | herdr TUI, Zellij, Boo, Claude Squad, cmux-tui | cmux, Ghostty, Rex, Paneflow (GPUI), Condr (GPUI), Warp, Zed | VS Code, Superset, Wave, Tabby, Hyper (archived), Conductor (Tauri) | Rex, Condr, herdr plus herdr-app, cmux plus cmux-tui, Zellij plus zellij-terminal, WezTerm |

All rows **reported** by a sub-worker from `gh api` metadata, READMEs, package manifests and issue threads on 2026-12-20, except where marked above.

What changed course (**reported** unless marked):

- **herdr** went from a TUI to also shipping a native desktop app; Hacker News commenters said the original TUI "is more stable" and disliked a new set of shortcuts.
- **cmux** is a Swift app on libghostty; its founder tried Electron and Tauri orchestrators first and left because "the performance bugged me". It later added a Rust TUI multiplexer (`cmux-tui`). Its heaviest bugs are in extras: an embedded browser pane reaching 70 GB of memory (#2962).
- **Zellij**, the classic TUI, now ships `zellij-terminal`, a native OpenGL client for Zellij sessions (also in the prior research, **read** there).
- **OpenCode** went Tauri to Electron to a native Rust UI; **Conductor** rebuilt for speed; **Hyper** is archived; **Vibe Kanban** is sunsetting.
- The pattern among agent tools started in 2026: a server that owns ptys and libghostty-vt state, with a TUI client first and a native client after (herdr, cmux, Condr, Rex, Zellij).

Nobody found regretted the daemon split. The regrets are about Electron's weight and about a native app arriving with different keys and new bugs than the TUI people already used.

### 3.3 What this case asks

Wanted is a better way to find who needs you, a session finder, and project navigation. A list, a preview and a status glyph fit a character grid well; a script in a tmux popup can do them already. Things a grid does poorly: clickable notifications, a persistent sidebar beside full-width panes, images, smooth fonts. Whether those matter is round 2's navigation spike, not this page. The engine answer is to keep both doors open: a daemon whose state and protocol do not assume a TUI.

### 3.4 The server protocol

How the existing tools talk between client and server (**reported**, sub-worker reading of each project's source, files named):

- **tmux**: `imsg` messages over a Unix socket (`tmux-protocol.h`). The client identifies itself (TERM, features, cwd, even its tty file descriptors), then sends commands, resizes and raw key bytes. The server sends back **already-rendered escape sequences for that client's terminal**, diffed against what it last drew (`tty.c`, `screen-redraw.c`). The client just copies them to its tty.
- **Zellij**: length-framed protobuf over a Unix socket (`zellij-utils/src/ipc.rs`). The server sends a rendered ANSI string per frame, plus a newer structured per-pane viewport update for CLI, web and agent subscribers.
- **WezTerm**: frames of leb128 length, serial and PDU id, payload in varbincode, optionally zstd-compressed, over Unix socket, ssh or TLS (`codec/src/lib.rs`). The client keeps its own model of each remote pane and receives **changed lines as cell data**, hyperlinks and images included.
- **Boo**: a small framed Unix-socket protocol (`src/protocol.zig`). Raw bytes in both directions while attached, a VT redraw from libghostty on attach.
- **shpool**: u32 length-prefixed JSON headers, then a stream of typed chunks (data, heartbeat, exit status). Keeps a vt100 emulator only to restore a screenful on attach.
- **dtach and abduco**: raw bytes only, no state; on attach they can only ask the program to redraw itself (Ctrl-L or SIGWINCH).

A simple protocol for us, sketched (an estimate, not designed): a Unix socket, each message a 4-byte length plus a 1-byte type plus a payload. Control messages are small JSON objects (`list`, `attach {session, cols, rows}`, `resize`, `send-keys`, `subscribe status`), so agents and shell scripts can drive it with any tool. Pane data is raw bytes: on attach, one VT-formatted redraw from the emulator; after that, the pty's output as it comes. This is Boo's design with JSON control, and it serves a TUI client, a native client (which feeds the bytes into its own libghostty surface) and a web client the same way. Structured cell diffs, as WezTerm sends, are only worth it if a client cannot run an emulator of its own, and every client we consider can.

## Part 4: the language

Installed here (**measured**, `zig version; rustc --version; go version; swift --version`): Zig 0.15.2, Rust 1.95.0, Go 1.25.1, Swift 6.4.4 with Xcode 27.3.

| | Zig | Rust | Go | Swift (client only) |
|---|---|---|---|---|
| libghostty-vt | Native: import the Zig module, no FFI. But pinned to Zig 0.17.x, not the 0.15.2 installed | libghostty-rs (safe wrapper plus `-sys`, builds via Zig or links a prebuilt lib); herdr keeps its own crate | go-libghostty via cgo, static link, by Mitchell Hashimoto, Go API not yet stable | Official XCFramework; Ghostty's and cmux's own apps |
| Other emulators | none in Zig worth naming | alacritty_terminal, wezterm-term, vt100 (2.6) | charmbracelet/x/vt, vt10x (2.6) | SwiftTerm |
| pty | `std.posix` plus libc `openpty`/`forkpty` by hand (Boo, zmx) | portable-pty (from WezTerm, used by herdr) or nix | creack/pty | Darwin `forkpty` through C interop |
| Agents writing it | Weakest: the language changes every minor release; models mix versions | Good; the compiler catches agents' mistakes, slow compile loop | Good; simple, fast loop | Good for AppKit, weaker on Swift concurrency rules |
| Build loop | Fast, incremental | Slowest: cold builds in minutes, plus Zig for vendored libghostty | Seconds | Xcode, tens of seconds incremental |
| Agent-era picks | Boo, zmx, wispterm | herdr, Condr, Paneflow, cmux-tui, Zellij | Rex's server (reported), Claude Squad, leapmux | cmux, Ghostty, most native agent terminals |

Sources: rows on bindings and picks **reported** by a sub-worker from READMEs and manifests (Uzaaft/libghostty-rs, mitchellh/go-libghostty, herdrdev/herdr Cargo.toml, coder/boo build.zig.zon), with go-libghostty's README and herdr's Cargo.toml also **read** by me. Build times are estimates, not timed.

**Zig churn, concretely.** Three libghostty users, three Zig versions: Boo pins 0.15.2 with a pre-1.0 Ghostty commit (**measured**, Boo's build.zig.zon), cmux-tui needs 0.16.0, and libghostty-vt 1.x needs 0.17 (**reported**, **measured** for the last). Zig 0.16 made I/O an interface passed to every I/O function, and "existing code will likely not compile without changes" (**reported**, Zig 0.16 release notes via search). An agent-written Zig codebase pays this on every Zig upgrade, and agents' training data trails the language: a public test had most models fail on Zig 0.15's changed `ArrayList` API, with only the strongest models passing (**reported**, https://akitaonrails.com/en/2026/01/11/ai-agents-comparing-top-llms-on-the-zig-challenge/).

**Agent skill by language** has no clean benchmark. SWE-bench Multilingual and similar benchmarks put Rust and Go close and ahead of C and C++ (**reported**, search snippets only; the benchmarks differ in method). My own judgement, labelled as such: Go is the easiest for agents to write and review, Rust next with better compile-time safety, Swift fine for UI, Zig the riskiest.

**How the language follows from the engine.** With libghostty-vt as the engine, Zig is the only language that avoids FFI, and Go and Rust each have a binding written by someone on the Ghostty team. The FFI surface a multiplexer server needs is small: create, write, resize, format, snapshot, encode keys, and a dozen callbacks. That is a thin wrapper in any of the three. So the choice is about the rest of the program: the session index, the daemon, the protocol and the CLI, which is ordinary systems code where Go and Rust are both strong and Zig is weakest for agents.

## Measured results (from the emulators spike)

Filled from [spikes/emulators.md](spikes/emulators.md), run on 2026-12-20 on a Mac. All **measured**. Five recordings (shell, Neovim, htop, Claude Code, Codex; 30 checkpoints including a resize to 80x24 and back) were replayed through each engine and through a tmux 3.4 pane. "Rows differing" is summed over all 30 checkpoints; the 3 rows every library shares are one emoji line where tmux's `capture-pane` text differs by a space while cursors agree. Memory is a 120x40 pane after 60,000 coloured lines with 50,000 lines of scrollback. The Ghostty app itself was not used as a reference.

| Engine | Screen matches tmux on recorded Claude Code, Codex, Neovim, shell | Throughput (MB/s, 6.6 MB scroll stream / Claude / Codex) | Memory per pane | Reattach redraw correct (modes, cursor, wide chars) | Snapshot or dump size | Build effort here |
|---|---|---|---|---|---|---|
| libghostty-vt 1.1.0 (C, prebuilt xcframework; no binding tried) | yes: 3 rows (shared emoji line), 0 attribute cells | 739 / 271 / 319 | 61 MB | yes: VT formatter round trip 0 cells differ on all 5, cursor right, scrollback kept, kitty keyboard, mouse, focus, paste, alt screen restored | VT dump 9 to 16 KB per screen incl. palette; binary snapshot not tested | minutes: signed prebuilt download, `clang` 0.16 s, +2.3 MB stripped; Zig 0.17 not needed |
| alacritty_terminal 0.26 | yes: 3 rows, 0 attribute cells | 128 / 155 / 173 | 177 MB | no serialiser; must write our own | - | 16 s clean build, +0.22 MB |
| vt100 0.18 | no reflow on resize: 43 rows, 72 cells | 63 / 124 / 149 | 217 MB | screen exact, but no scrollback, no kitty keyboard or focus modes | 0.2 to 6.7 KB | 7 s, +0.09 MB |
| charm cvt | not tested | | | | | |
| tmux 3.4 (`capture-pane -e`) as reference | reference | ~17 (rough, through a pty) | 168 MB server growth | text and colours only, no modes; a naive redraw shifted Claude's screen by one row | 1.3 to 7 KB | installed |

Also measured, outside the original table: avt 0.21 (9 rows, 10 cells; 114/164/180 MB/s; 117 MB; screen-only serialiser without mouse modes; answers no queries), wezterm-term from git (9 rows, 34 cells; 28/28/40 MB/s; 30 MB; no serialiser; 7.5 min first fetch, +5 MB), libvterm 0.3.3 (3 rows but 2,467 cells, because it has no faint attribute and agent TUIs use dim text heavily; no scrollback storage or serialiser).

Agent status: Claude Code sends `OSC 7501 ; ?` and emits status records only if the terminal answers; tmux never answers. libghostty-vt answers by itself once its program-status callback is set, and fired that callback for every record Claude Code and Codex wrote. Codex emits without asking.

What the spike confirmed from the list below: 2 (screen text, for tmux as reference), 3 (formatter redraw), 5 (throughput and memory), 6 (the status callback; OSC 9/777 only on synthetic input, as neither agent emitted them). Not confirmed: 1 (source build with Zig 0.17 and Rust/Go bindings), 4 (snapshot), 7 (incremental build times).

## Recommendation

**Engine: libghostty-vt.** It is the only option that ships everything a multiplexer server needs: reattach formatting with modes, full-state snapshots, key and mouse encoders for the kitty protocol, notification, progress and clipboard callbacks, reflow, damage tracking, and kitty images. It has the strongest evidence of correctness of any library here, and every agent-era multiplexer that started elsewhere moved to it (herdr from vt100, Turborepo from vt100, Neovim from libvterm). Its costs, Zig 0.17 in the build and one dominant author, are real but bounded: the C ABI is versioned and checked, and a release tarball or prebuilt library keeps Zig out of our own code.

**Language: Rust**, with libghostty-rs or a thin `-sys` binding of our own. Reasons: the closest product to ours (herdr) is Rust on libghostty-vt, so its patches and bugs are a map; there is a pure-Rust fallback engine and test oracle in the same language (alacritty_terminal, as Zellij uses it); ratatui plus insta snapshots is a proven way to test a TUI client; portable-pty is mature; and the compiler catches more of an agent's mistakes. Go is close behind (see runner-up 1). Zig is not recommended for our own code: the engine is Zig, but our code is a daemon, an index and a CLI, and Zig's churn and weak agent support would tax all of it.

**Where it is drawn: a daemon plus a TUI client inside iTerm first, designed so a native client can be added.** The daemon owns ptys and one libghostty-vt terminal per pane, answers queries while detached, and emits notifications itself. The TUI client composes panes like tmux, because two agents side by side in one window is the common case. The protocol is the simple one in 3.4: JSON control messages and raw pane bytes, with a VT redraw on attach. A native Mac client (round 2, spike 8) then only has to feed the same bytes into libghostty surfaces and draw its own sidebar.

**Runner-up 1: the same design in Go with go-libghostty.** Simplest code for agents, build loop in seconds, Rex reportedly made this choice. Flips to first if: libghostty-rs stops tracking the 1.x ABI; the spike finds Rust build times hurt the agent loop (for example over a minute for an incremental change). The pure-Go fallback is charm cvt.

**Runner-up 2: keep tmux as the engine through control mode, and build only the agent layer and a client.** Fastest to something usable, and tmux stays the oracle. Flips to first if: the emulators spike shows libghostty-vt reattach or rendering of real sessions is worse than tmux's. Costs: the notification, keyboard and image losses of 1.6 stay, and iTerm2 is the only mature control-mode client to learn from.

**Not recommended:** writing our own emulator, libvterm, xterm.js on the server, wezterm-term, and a Zig codebase of our own.

### What the measured spike must confirm

1. libghostty-vt builds here, from the vt-1.1.0 release with Zig 0.17 installed side by side (not replacing 0.15.2), and links from Rust and Go. Record the time and steps.
2. Replaying recorded Claude Code (classic and fullscreen), Codex, Neovim and shell sessions gives the same screen text as tmux `capture-pane` and as Ghostty, cell for cell, including wide characters and emoji.
3. A VT redraw from the formatter with all extras, written into a fresh terminal, recreates the screen and the modes (bracketed paste, mouse, kitty keyboard, cursor) for a session mid-flight. Compare with vt100's `contents_formatted` and cvt's `Render()`.
4. Snapshot encode and decode round-trips a long session, and how big it is; whether a VT dump plus scrollback text is an adequate persistence format given that the snapshot format is not yet stable.
5. Throughput and memory per pane at about 20 panes, with a long scrollback.
6. The desktop notification and progress callbacks fire for Claude Code and Codex, so they can feed agent status.
7. Rust and Go incremental build times for a small daemon linking the library.

## What this means for the design

- Treat **pass-through versus compose** as a design decision of its own. It decides which modern features survive more than the choice of emulator does. Compose in the TUI client for now; keep the protocol byte-oriented so a pass-through native client stays cheap.
- **The daemon is the product's spine.** It owns ptys, emulator state, agent status and the session index, and every client, including scripts and agents, talks to it over one small protocol. Nobody in the landscape regretted this split.
- **Persistence: save layouts, commands and agent session ids in plain files, and pane screens as VT text dumps.** Do not bet the restore path on the binary snapshot format until it is stable. A program never survives a server restart anyway; the agent is resumed.
- **Use the emulator's side effects as status signals.** OSC 9/777 notifications, OSC 9;4 progress, titles and OSC 7 cwd arrive as callbacks in libghostty-vt; combined with hooks they give "needs you" without reading the screen. The agent-state spike should test this.
- **Log what we do not understand.** libghostty-vt's unknown-sequence callback gives a running list of gaps from real use, recording sequence types only, never content.
- **Keep tmux as the oracle, not the engine.** Same input to both, compare screens.
- **Pin and vendor.** Pin a vt-1.x release, build it in one place with a pinned Zig, and keep any local patches in a tracked file, as herdr does.

## Not done / could not read

- Nothing was benchmarked; that is the emulators spike. libghostty-vt was not built here.
- I did not read the full snapshot and formatter guides beyond their introductions, so image and kitty-graphics state in snapshots is unverified.
- Read by sub-workers only, not by me (graded **reported** above): libvterm's page, VS Code's `ptyService.ts`, tmux CHANGES and the control-mode wiki, Claude Code's changelog and fullscreen docs, Codex's TUI source, all Rust and Go crate facts, the Zellij, WezTerm and shpool protocol sources, the landscape table in 3.2, and the Zig release notes (search snippets only).
- Not found: a primary source on libvterm's support for kitty keyboard, images or OSC 8; any first-party statement on Conductor's or Rex's stack (secondary only); herdr's docs site (rendered only page chrome) and herdr's wire format in detail; JetBrains' post (403 in the prior research).
- No primary source confirms Claude Code is built on Ink; only renderer behaviour from its changelog and docs is used here.
- Agent skill per language rests on search snippets of benchmarks with different methods and one public Zig test; treat that row of the language table as judgement.

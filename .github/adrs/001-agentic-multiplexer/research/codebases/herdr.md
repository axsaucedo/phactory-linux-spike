# herdr: a codebase dive

Written 2026-12-20 from the source of herdr at commit `fc0f99a5` (2026-12-05, master, after v0.9.5), plus shallow clones of its two October spin-offs, herdr-core and herdr-app. Repos: https://github.com/herdrdev/herdr, https://github.com/herdrdev/herdr-core, https://github.com/herdrdev/herdr-app. Paths are relative to the herdr repo unless they name another repo. Three helpers read parts of the code in parallel (status and integrations, protocol and performance, control surface and the spin-offs); their citations are kept, and the claims I re-opened myself are marked. Grades: **measured** (run, command given), **read** (file or page opened this session), **reported** (issue text, changelog or secondary source), **estimate** (my inference).

## 1. Summary

- herdr is tmux rebuilt around agents. A background server owns the ptys and the terminal state. A TUI client draws the chrome and blits pane surfaces. A sidebar shows each agent's state, rolled up to tab and workspace. It is big: 266k lines of Rust in `src/` alone (measured). It moved fast: 1,889 commits and 99 releases in nine months.
- **The emulator is libghostty-vt.** herdr vendors the full source and builds it with Zig 0.16 from `build.rs`. It calls it through bindgen bindings and a safe wrapper of its own of about 5,000 lines. It does not use libghostty-rs. The `vt100` crate went 13 days after the first commit, after herdr had first had to vendor and patch it.
- **Reattach does not serialise anything.** The server keeps every terminal live and simply composes a full frame for the new client, then sends row diffs.
- **Claude Code status is screen-scraping in every stable release.** The Claude, Codex and Copilot hooks herdr installs report only the session id, never the state. State comes from 22 hand-written screen manifests. When no rule matches, a known agent defaults to idle.
  - That default, plus "done" meaning only "idle and not yet seen", is why a blocked agent shows as idle or done in about sixteen open issues.
  - OSC 7501 support landed on master on 2026-12-05 and is not in v0.9.5, the released one.
- **The hierarchy is five levels:** machine > session > workspace > tab > pane. The sidebar calls a workspace a "space", so there are two names for one thing. That confuses at first.
- **The control surface is the part most worth copying.** It is one JSON-lines socket with 102 methods, a CLI that is a thin client of it, ids in env vars in every pane, and an agent skill from `herdr --skill`. There is no MCP server.
- **A "machine" is a saved SSH profile.** herdr installs itself on the remote host over ssh stdin and reaches it through `herdr remote-client-bridge` over ssh stdio.
- **Memory per pane is capped in bytes:** 10 MB of scrollback, with hidden panes compressed in the background. Ten panes full of output went from 122 MB to 28 MB of server memory within 45 seconds (measured).
- **Typing latency comes from one server-wide 16 ms render gate** and one main loop that handles input, API calls and composing (issue #1134, open).
- **The TUI has stalled.** Commits went from 298 in September to 4 in November. The team moved to a headless core (`hc`: "draws nothing", status only from OSC 7501, no screen reading) and a native GPUI desktop app with JavaScript mods and telemetry on by default. The lesson: screen scraping did not scale, and the product got pulled toward a protocol-first daemon plus a native window.

## 2. Shape

**Size** (measured, `cloc --quiet --csv <dir>`):

| Part | Code lines | What |
| --- | --- | --- |
| `src/` | 266,057 Rust | the product: server, client, API, detection, integrations |
| `tests/` | 20,559 Rust | 20 integration test files |
| `crates/ghostty-vt` | 11,620 Rust | its binding to libghostty-vt (5,376 generated, 5,079 wrapper) |
| `vendor/libghostty-vt` | 358,039 Zig and C headers | vendored Ghostty source, 6 local patches |
| `vendor/portable-pty` | 2,571 Rust | patched copy of WezTerm's pty crate |

The largest modules in `src/` (measured, `wc -l` per directory, thousands of lines):

| Module | Lines |
| --- | --- |
| client | 67k |
| app | 39k |
| server | 30k |
| platform | 18k |
| pane | 13k |
| integration | 12k |
| cli | 11k |
| api | 9.5k |
| terminal | 9.4k |
| protocol | 8.9k |
| config | 8k |
| remote | 7.5k |
| detect | 5.7k |
| persist | 5.2k |

Windows support is a large share of `platform/` and of the issue tracker.

**Dependencies that matter** (read, `Cargo.toml`):
- tokio for async work;
- ratatui 0.30 and crossterm 0.29 for drawing;
- `interprocess` for local sockets;
- bincode 2 for the private client protocol, and serde_json for the public API;
- `portable-pty` pinned at 0.9.0 and patched;
- `toml_edit` and `jsonc-parser` for editing other tools' config files;
- `schemars` for publishing the API schema.

Rust 1.96.1 is pinned in `rust-toolchain.toml`.

**Licence.** Apache-2.0. It was relicensed from AGPL-3.0 after asking contributors (issue #1340, the most-commented issue with 39 comments; CHANGELOG line 359, read). herdr-core and herdr-app are also Apache-2.0 (read).

**Activity** (measured, `git log --format=%ad --date=format:%Y-%m | sort | uniq -c`). The first commit was 2026-03-23. Monthly commits ran 248, 356, 302, 302, 216 and 298 from April to September, then fell to 90 in October, 4 in November and 5 in December. There are 99 releases (`gh release list`), 3,180 issues with 580 open (GitHub search API), and about 56k stars.

**Who writes it** (measured, `git log --format=%an | sort | uniq -c`):
- one main author, with 1,138 + 184 commits under two names;
- one regular contributor, with about 158;
- two bot accounts, `akbash` (128) and `kangal-bot` (83), plus 115 `Co-authored-by: akbash-bot` trailers.

AGENTS.md is long and addressed to coding agents. It has maintainer-only, contributor-only and local-machine-only sections. Pull requests wait for two review bots. Many issues are filed with Claude Code doing the reproduction and carry a disclosure saying so (read, for example #5667). This is an agent-built codebase at scale.

## 3. Architecture

**Processes and threads** (read by a helper, spot-checked).

```
 client process: herdr                        server process: herdr server
 ---------------------                        ---------------------------------------------
 stdin reader thread --+                      per client: reader thread + writer thread
 resize poller thread -+  tokio, 1 thread       (writer: reliable control lane +
 main loop: ratatui    |                         render lane holding 1 droppable frame)
   draws sidebar, tabs |<-- bincode frames ---  herdr-client.sock
   blits pane surfaces |--- input, resize --->  +------ MAIN LOOP (one task) -----------------+
   writes images       |                        | drain internal events, API requests,       |
                                                | client input; run timers; 16 ms gate;      |
                                                | compose each client's frame; diff; send    |
                                                +----^ render_notify ------------- data_tx ---+
                                                     |                               | (pty write)
 herdr-pty-N thread (one per pane): poll(pty, wake) -> read 8 KiB -> lock pane core -> ghostty parse
 tokio tasks per pane: agent detection (reads a screen snapshot), scrollback compression
 JSON API server: herdr.sock -> requests queued to the main loop
```

- **The server** runs a multi-thread tokio runtime around one sequential main loop (`src/server/headless.rs:412-692`). Each pass drains internal events, then API requests, then client input, then timers, then renders, and finally waits on all of them in one `select!`. That loop owns all app state, so there is no global lock. The loop itself is the serialisation point.
- **Each pane has one OS thread** that both reads and writes its pty (`src/pty/actor/unix.rs:382-585`). On output it takes that pane's terminal lock, feeds libghostty, marks the pane dirty and wakes the main loop (`src/pane.rs:2647-2694`). The lock is per pane, and renderers and detection take the same one.
- **The client** is a separate process. Since 2026-09-01 (`207be3c7`, "render the shell in the client") it draws the sidebar, tabs and chrome itself, and the server sends only pane surfaces.
- **AGENTS.md separates state from runtime.** `AppState` is pure data and `PaneState` is separate from `PaneRuntime`, so layout logic is testable without ptys. It also says render must be pure and detection must read only a screen snapshot. The doc records a migration "toward a server-owned runtime protocol with the TUI as one client". That migration ended in a separate repo, herdr-core (section 13).

### The hierarchy above a pane

"Tabs and spaces" confuse. The code explains why (read by me):

```
machine          a saved SSH profile (src/remote/saved.rs); local is implicit
+- session       a whole herdr server: its own sockets, config dir, session.json (src/session.rs:10-28)
   +- workspace  "one per repo, task, or investigation"; shown as a "Space" row in the sidebar;
   |             grouped under a parent workspace when it is a git worktree of the same repo
   +- tab        a layout: a split tree of panes, plus zoom (src/workspace/tab.rs:38-52)
      +- pane    a real terminal; an "agent" is a process herdr recognises in it
```

- **A `Workspace`** (src/workspace.rs:175-206) stores:
  - an id and an optional custom name;
  - an identity folder, from which the automatic label and git branch are derived;
  - an optional worktree group;
  - metadata tokens and pane numbers;
  - its tabs.
- **A `Tab`** stores a layout tree and the view state of its panes. The pane processes live elsewhere.
- **"Space" is the sidebar's word for a workspace row.** `agent_panel_sort = "spaces"` accepts "workspaces" as an alias (src/main.rs:335-337), and configuration.mdx:289 talks about the "active Space". So the screen says "spaces" while the docs and CLI say "workspace".
- **A session is a second, rarely used namespace** above workspaces. The docs say "use workspaces first". That gives three words (session, workspace, space) for two ideas.

**Could it be simpler? Yes.**
- The session level exists only to run separate servers. Few people need that, and a filter or a profile would do.
- A workspace is a fair stand-in for a project, but it is not tied to a folder. Its name comes from a remembered folder, while its panes can go anywhere. The CHANGELOG has several fixes for workspace labels and for nested workspaces of the same repo.
- For us: project (derived from the folder, as round 1 proposed) > tab > pane. Use one word per level, the same on screen, in the CLI and in the API. Show worktrees as rows under their repo.

## 4. Protocol

**Two sockets** (read by a helper):
- `herdr-client.sock` for the TUI protocol;
- `herdr.sock` for the public JSON API (`src/session.rs:171-186`).

Both are `interprocess` local sockets under the config dir, and `HERDR_SOCKET_PATH` overrides them. With a long home folder the path overflows the macOS 104-byte limit (round 1 measured the failure). For my isolated run I used a short scratch HOME.

**TUI framing.** Each frame is `[u32 little-endian length][bincode payload]`, capped at 2 MiB, or 32 MiB for graphics (`src/protocol/wire.rs:20-35, 1646-1710`). `PROTOCOL_VERSION = 22`.
- Client messages: hello, input, resize, detach, attach, observe or control a terminal, pane input, endpoint control.
- Server messages: welcome, full surface, surface patch, graphics, clipboard, window title, mouse capture, bell, notifications.

**What is sent.** Raw pane bytes are never forwarded. There are two encodings:
- **The default TUI client.** The server renders the active tab's panes into a ratatui buffer and converts it to cells (`src/server/headless/render.rs:454-870`). It sends a full `PaneSurface` with revision numbers, then row-level patches against that revision (`src/server/render_stream.rs:171-250`). It skips identical surfaces.
- **`herdr terminal attach` and some remote cases.** The server diffs the frame itself and sends ANSI bytes with a sequence number and a `full` flag.

**Attach, detach, reattach.**
- A new client receives a welcome, a snapshot of the shell (workspaces, tabs, agents), then a full surface. After that it gets patches.
- A forced repaint sends a full frame again.
- No libghostty state is serialised. The server holds every terminal live, so reattach is just "compose from current state".
- Detach is a message. The client restores its own terminal, and the server keeps running.

So round 1's interest in Ghostty's serialiser for reattach is unnecessary for a server that never stops. It matters only when terminals cross a process boundary, as in live handoff below, which herdr does with a short ANSI history instead.

**Multiple clients.** Each client has a reader and a writer thread. The writer has a reliable control lane and a render lane that holds one frame and drops older ones, so a slow client skips frames instead of falling behind. When two clients view the same tab, the last one to interact decides the pane sizes.

**Versioning** has two layers.
- **The private protocol** is tied to the install.
- **A frozen "endpoint generation 1"** is used by local, SSH and cloud clients. It has named codecs (`shell.snapshot.v1`, `shell.surface.v1`, `shell.input.semantic.v1`), optional capabilities, frozen fixtures and bincode digests that tests check (`src/protocol/endpoint.rs:1-75`; AGENTS.md:83-94).

The rules are strict:
- never change a published codec;
- new fields must be optional;
- every enum needs an `Unknown` value.

All of this exists so a new client can talk to an old server that is still holding live panes after an update.

**Live handoff** (`herdr update --handoff`, experimental; `src/server/headless/lifecycle.rs:25-224`, `src/server/handoff.rs`).
1. The old server disconnects clients and pauses every pty reader.
2. It captures per pane: pid, size, keyboard flags, title, agent state, and up to 8 KiB of primary-screen ANSI history.
3. It spawns the new binary as `herdr server --handoff-import`.
4. It sends the pty master file descriptors over the Unix socket with `SCM_RIGHTS`, 64 per message, after a token-checked manifest.
5. The new server replays the history into fresh terminals. On the first attach it nudges each pane with a resize to one row less, waits 30 ms, then resizes back, so the program redraws itself.

Every step rolls back on failure. Tests cover more than 64 panes, a running Python HTTP server and a bad protocol (`tests/live_handoff.rs`).

**Typing latency (#1134, "60Hz Limit", open since 2026-07-07).** Users measured echo times like these [reported]:
- 12 ms median, against 0.05 ms in tmux;
- 16 to 19 ms on v0.9.5 when another pane streams output;
- animations held to about 17 ms per frame.

The cause in the code (read by a helper):
1. **A single global render gate.** `MIN_RENDER_INTERVAL = 16 ms` (`src/app/mod.rs:39`) is checked against one server-wide `last_render_at` (`src/app/runtime.rs:74-93`). If any visible pane rendered in the last 16 ms, your echo waits for the next slot. That caps everything at 60 frames a second and matches the measured 16 to 19 ms.
2. **One loop does everything.** A keypress waits behind the current pass, including composing every client's frame. That cost grows with panes times clients.
3. **The partial fix misses some paths.** `75f46fe8` (2026-10-11, #5149) gives a pane a 32 ms "interactive" window with early renders after input. Only the default client input path arms it; direct `terminal attach` input does not, which matches the v0.9.5 reports.

Per-pane lock contention is small: input is written on the pane's own thread. Related open issues are #3217 (multi-agent lag on macOS), #6122 (pane listings block the main thread for seconds) and #4572 (API calls about 100 ms).

The lesson for us: give input its own path and pace rendering per pane or per client, not with one global clock. Also keep per-pane parsing off the thread that handles keys.

## 5. Emulator

**Engine.** libghostty-vt, the terminal core of Ghostty, built as a C library. herdr vendors the whole source tree at a pinned upstream commit:
- `vendor/libghostty-vt.vendor.json` gives source commit `44f2a44d` and archive `libghostty-vt-1.3.2-HEAD+44f2a44df` (read by me);
- a patch ledger, `vendor/libghostty-vt.patches.md`, gives each patch's reason, verification commands and removal condition.

Six patches are active (read by me):
- expose the modifyOtherKeys mode as a cheap value (a performance fix; formatting the whole screen was the only other way to learn it);
- Wuffs build fixes;
- bounded word selection;
- clear the screen while keeping the cursor line;
- retain PNG images;
- keep a hyperlink when the page under the cursor is replaced.

**Embedding** (read by me).
- `crates/ghostty-vt/build.rs` (137 lines) runs `zig build` on the vendored source at Cargo build time, with `ReleaseFast` and SIMD on by default, and links the static archive.
- It needs Zig 0.16.0 on the build machine and fails with a clear message otherwise (lines 100-116).
- On macOS it copies the `.a` into its own folder, because Apple's linker prefers a sibling dylib (lines 118-130).
- `bindgen` over `include/ghostty/vt.h` generates bindings (`scripts/generate_libghostty_bindings.sh`) into a checked-in 5,376-line `bindings.rs`.
- A 5,079-line `lib.rs` wraps them in a safe `Terminal` type covering write, resize, modes, cursor, screen rows and cells, hyperlinks, kitty graphics, scrollbar, the text and ANSI formatters, focus encoding and incremental compression (`crates/ghostty-vt/src/lib.rs:848-1870`).
- It does not use the community libghostty-rs crate.
- herdr-core and herdr-app each carry their own diverged copy of this crate (a helper ran `diff -rq`).

herdr chose the hard path: building Ghostty from source with Zig in every build, including cross-compiling for Windows. Round 1 found the signed prebuilt static library (vt-1.1.0) links from C in under a second with no Zig. That is the simpler path for us. herdr's patches show when you would need the other one: when you need features the prebuilt library does not have yet.

**Why vt100 went** (commits read by me; the reason is an estimate).
1. The first public commit (2026-03-23) used the `vt100` crate.
2. On 2026-03-31 herdr vendored and patched vt100 to fix alt-screen scrollback (`41e009f9`, 5,383 lines added).
3. On 2026-04-04 it added the Ghostty backend (`41dd733c`).
4. On 2026-04-05 it removed vt100 and made Ghostty the default (`b2e6929a`). The same day it landed "move ghostty pane key and mouse encoding onto live terminal state" (`19239c6c`) and "prevent ghostty pane redraw corruption on wide cells" (`46c65725`).

The commits have no bodies, so the reason is not stated. vt100 has no alt-screen scrollback, no kitty keyboard or mouse encoders, no formatter and weaker wide-character handling. Those are exactly the areas of the fixes around the switch. Ghostty brings key, mouse and focus encoders that read each pane's live modes. That is the bug class (shift-enter, arrows, Ctrl chords) that dominates this tracker.

**What was built around it:**
- **Scrollback is capped in bytes**, not lines: 10 MB per pane by default (`DEFAULT_SCROLLBACK_LIMIT_BYTES`, src/config.rs:76, read). In my run that held about 9,500 rows.
- **Hidden panes are compressed** (src/pane.rs:1440-1530, read). A background task per pane waits for output to settle, takes a permit from a global semaphore, and calls `ghostty_terminal_compress` step by step on a blocking thread.
  - **Measured:** an isolated server (scratch HOME, `SHELL=/bin/sh`, no client attached) had 10 panes each print 300,000 lines.
  - Commands: `herdr workspace create`, `herdr tab create` x9, `herdr pane run <id> "seq 1 300000 | sed ..."`, `ps -o rss=`.
  - Server memory went from 26 MB idle to 122 MB right after the output, then to 28 MB 45 seconds later.
  - The scrollback was still readable (`herdr pane read --source recent`) and still held 9,490 rows.
  - This answers round 1's worry of about 61 MB per pane: cap scrollback in bytes and compress what is not on screen.
- **Reads for agents and the API** use the library's formatters (`read_text_screen`, `read_ansi_screen`). `herdr pane read` returns at most 1,000 lines per call (measured).
- **Input encoding.** Keys, mouse and focus are encoded by Ghostty's encoders against each pane's live modes, with one encoder kept per pane (`2ff17182`). Key corpora in `tests/fixtures/*.tsv` drive the tests.
- **What reaches the outer terminal:**
  - Passed as messages: OSC 52 clipboard writes, the bell, the window title, mouse capture mode, kitty keyboard flags, notifications and OSC 8 links.
  - Re-encoded: kitty graphics. Ghostty parses them, and the server rebuilds placements with its own image ids, cropping around popups. Local Ghostty gets images as temp files.
  - Answered on the pane's behalf: host colours (OSC 10/11) are queried once.
  - Re-drawn from cells: everything else.

  Re-querying all 256 palette colours once froze a pane for seconds (#3266, closed).
- **Testing oracle.** Integration tests feed herdr's output into a second plain libghostty terminal and compare the formatted text (`tests/support/terminal_screen.rs`, read). Ghostty is both engine and judge, so these tests find herdr bugs but never Ghostty bugs.

## 6. Persistence

Read from `docs/next/website/src/content/docs/session-state.mdx` and `src/persist/`; file contents measured on my isolated run.

- **Client detach.** Everything keeps running in the server.
- **Server stop or crash.** The processes die.
  - `session.json` (JSON, `"version": 3`) restores workspaces, tabs, layout, cwd, focus and each pane's agent session reference.
  - Up to 48 layout snapshots rotate in `session-snapshots/`, at most one per 15 minutes. They are never restored automatically.
  - A corrupt file is copied to `session-backups/` before it is replaced.
- **Screen history after a restart** is opt-in (`[experimental] pane_history = true`), because pane output holds secrets. It is replayed only if the saved layout fingerprint matches exactly.
- **Native agent resume** is on by default once an integration is installed.
  - Claude Code comes back with `claude --resume <id>` and Codex with `codex resume <id>`, and 16 other agents with their own flags.
  - The session id comes from the SessionStart hook, or from an agent that reports its own resume command (`pane report-agent ... -- <argv>`).
  - Restores are spaced 100 ms apart.
- **Upgrade without losing processes.** This is live handoff (section 4).
- **Reboot.** The same as a server stop. On Linux herdr asks logind to delay shutdown while it saves. macOS has no equivalent.

Seven layers is thorough. Most of them exist because the server dies on every upgrade. A daemon that rarely upgrades, plus agent resume, covers most of what is needed.

## 7. Agent awareness

From a helper's line-by-line read of the detection code; the lines marked "me" I re-opened.

**Four sources and one arbiter.**
1. **The process tree.** Every 0.5 to 5 s herdr reads the pane's foreground job, unwraps node, bun and shell wrappers, and matches the binary name against a table (src/detect/mod.rs:205-296, 388-420). An agent is dropped only after 6 misses in a row. Nix-wrapped Claude (`.claude-unwrapped`) is missed (#803, open, 20 comments).
2. **Screen manifests.** There are 22 TOML files in `src/detect/manifests/`, one per agent.
   - Each rule says: in this region, these texts with AND, OR and NOT, give this state at this priority. The highest-priority match wins.
   - Manifests are also fetched from a remote catalog and can be overridden locally.
   - The region is the bottom of the buffer, sized to the pane's height, not the user's scrolled view (src/pane/terminal.rs:2943-2954).
   - Claude's file has about a dozen rules. For example, `live_prompt_box` gives idle at priority 950, and `bash_permission_prompt` gives blocked at 850.
   - The loop runs every 300 ms. It has a 3 s startup grace and waits 700 ms before turning working into idle (src/pane/agent_detection.rs).
3. **Hooks.** The installed hook scripts write to the socket.
   - For Pi, OMP, OpenCode, Kilo, Kimi and Mastracode they report the full lifecycle and are trusted over the screen.
   - **For Claude Code, Codex and Copilot they report only the session id, on SessionStart** (src/integration/assets/claude/herdr-agent-state.sh:57-61, read by me).
   - So for Claude Code and Codex, state is pure screen reading in v0.9.5.
4. **OSC 7501.** It is parsed per pane on the pty stream, and the probe `ESC]7501;?` is answered with the supported states (src/pane/osc.rs:540-623, src/pane/terminal.rs:46-47, read by me).
   - Reports with a child `id=` (subagents, background shells) are dropped.
   - `done` and `error` both map to idle.
   - **This landed on master on 2026-12-05** (`3e31b84e`, "honor osc 7501 program status", #6349) **and is not in v0.9.5** (measured: `git merge-base --is-ancestor 3e31b84e v0.9.5` fails).
   - So the released version does not read 7501. This corrects round 1's landscape table.

**States and roll-up.**
- Internally there are only four states: idle, working, blocked, unknown.
- "Done" is not a state. It is idle with `seen = false`, set when a pane goes from working or blocked to idle while it is not in the focused tab (src/app/actions.rs:22-43, 1850-1869; src/app/api_helpers.rs:96-107).
- Each client keeps its own seen marks.
- The roll-up to tab and workspace takes the maximum of blocked 4 > done 3 > working 2 > idle 1 > unknown 0 (src/workspace/aggregate.rs:50-74).

**Arbitration** is one function, `recompute_effective_state` (src/terminal/state.rs:2576-2619). It takes the first of:
1. 7501;
2. a visible screen blocker, over a partial hook;
3. a full-lifecycle hook;
4. the screen.

A full-lifecycle hook silences the screen entirely.

**Why blocked shows as idle or done.** About sixteen open issues report it: #6421, #6063, #5741, #5593, #5667, #4668, #2868, #3467, #5490, #5775, #6141, #5546, #6133, #5499, #5146 and #4429 (titles read via `gh`). About eight more report working shown as idle. The causes in the code:
1. **The fallback is idle.** When no rule matches a known agent, the state is idle (`default_known_agent_idle_fallback`, src/detect/manifest.rs:519-563).
   - So any new dialog shape reads as idle until someone writes a rule. Claude's multi-select question has "space to toggle" and no "enter to" hint, so it matches nothing (#6421, Claude 2.1.346, filed 2026-12-11, read by me).
   - Done means idle and unseen, so the same dialog in a background tab shows as **done**. The "done" sound and toast then fire for an agent that is waiting on you.
2. **Rules outrank each other wrongly.** The idle prompt-box rule at 950 beats the permission rules at 850. Its NOT gates look only inside the prompt box, so a stray horizontal line defeats them (#5667, #6063). A spinner glyph left in the window title triggers a "working" rule at 1100 that beats every blocked rule (#3467; the same in Codex, #5358).
3. **Geometry.** The detection window is the pane's height, so a short pane loses the dialog's header and a narrow pane wraps its footer (#4668, #2868). The working rule scans only 12 lines, so a tall spinner area reads as idle (#6007).
4. **Children are invisible.** 7501 child records are dropped and the Claude hook exits for subagents, so a parent waiting on background agents reads as idle (#5004, #3090).
5. **Some sources stick.** A full-lifecycle hook that misses one event latches the pane: blocked forever (#5014), or a false idle (#6209). External reports are refused on panes an agent owns (#5146).
6. **The roll-up order is disputed.** Done outranks working, so a finished agent hides a working one (#5146). With no client attached, nothing ever becomes done (#5222).

The deeper cause is a design choice. For Claude and Codex the hooks carry the state, as round 1 measured. herdr used them only for the session id and read the screen instead, presumably so status works with no install. herdr-core then reversed this completely: it "does not guess from screen text or recognize agent brands" (herdr-core README, read by a helper).

**The integrations installer** (`herdr integration install <agent>`, `src/integration/`; read by a helper, and I read the Claude script):
- **Claude Code.**
  - It writes `~/.claude/hooks/herdr-agent-state.sh`, overwritten on each install.
  - It edits `settings.json` with a format-preserving JSONC edit. It removes every older herdr hook entry and adds one `SessionStart` entry: matcher `^(startup|resume|clear|compact|fork)$`, command `bash '<path>' session`, timeout 10 s.
  - Re-running it on a current file changes no bytes.
  - Uninstall removes only its own entries and deletes the script.
- **Codex.** It writes `~/.codex/herdr-agent-state.sh`, adds `SessionStart` to `hooks.json`, and sets `[features] hooks = true` in `config.toml` with a line-based edit. Uninstall leaves `config.toml` alone.
- **Copilot.** The same pattern in `~/.copilot`.
- **OpenCode.** It writes three JS plugins and adds them to the plugin arrays. This one reports the full lifecycle.
- **All agents:**
  - every asset carries `HERDR_INTEGRATION_VERSION=N`, and `herdr integration status` reports current or outdated;
  - writes are atomic (temp file and rename) and refuse hard links;
  - config dirs honour `CLAUDE_CONFIG_DIR`, `CODEX_HOME` and `COPILOT_HOME`.

**The hook contract.**
- **Binding a report to a pane.** herdr puts `HERDR_ENV=1`, `HERDR_PANE_ID`, `HERDR_TAB_ID`, `HERDR_WORKSPACE_ID`, `HERDR_SOCKET_PATH` and `HERDR_BIN_PATH` into every pane's environment (src/pane.rs:205-222). A hook runs as a child of the agent, inherits them, and names its own pane.
- **What the script sends.** It does nothing unless those variables are set and python3 exists. Then it writes one JSON line to the socket with a 0.5 s timeout:

  ```json
  {"method":"pane.report_agent_session","params":{"pane_id":"…","source":"herdr:claude","agent":"claude","seq":"<ns>","agent_session_id":"…"}}
  ```
- **The contract for other agents** is the CLI (docs `add-herdr-support.mdx`):
  - `herdr pane report-agent $HERDR_PANE_ID --source X --agent X --state working|idle|blocked --seq N [-- resume argv]`
  - `herdr pane release-agent`

## 8. Attention

Read from `configuration.mdx:487-520`, `agents.mdx`, `src/terminal_notify.rs` and `src/sound.rs`.

- **Toasts.** `[ui.toast] delivery = herdr | terminal | system | off`, held for `delay_seconds` (default 1) before showing. Popups are suppressed for the active tab.
  - `system` on macOS uses `terminal-notifier` and falls back to `osascript`.
  - `terminal` writes OSC 9 (Ghostty, iTerm2, WezTerm) or OSC 99 (kitty) to the outer terminal, wrapped for tmux, so it also works over SSH. The backend is chosen from `TERM_PROGRAM` and `TERM` (terminal_notify.rs:11-32).
- **Sounds.** Two bundled mp3s (`done` and `request`), switchable per agent and played by the client. `HERDR_DISABLE_SOUND` turns them off.
- **Unread model.** Done means an unseen completion, tracked per client. Viewing the pane clears it.
- **No inbox.** The closest things are the sidebar sort and Go To. `agent_panel_sort = "priority"` turns the agent list into an attention queue, and Go To lists every agent grouped by workspace with its status and path.
- **Waiting from scripts.** `herdr agent wait`, `herdr pane wait-output`, and the event subscription `pane.agent_status_changed`.

The model is simple and close to what round 1 proposed: mark always, interrupt rarely, never for the focused tab, after a short hold. Its weakness is upstream: a wrong state gives a wrong notification, and "done" fires for blocked agents.

## 9. Control surface

From a helper's read of `src/cli/`, `src/api/`, the schema and the skill, plus `herdr --help` (measured).

**One socket, two clients.**
- **The API.** Newline-delimited JSON over `<config>/herdr.sock` (mode 0600, overridable with `HERDR_SOCKET_PATH`), at most 1 MiB per request.
  - No auth beyond file permissions.
  - Requests are `{id, method, params}`, replies are `{id, result}` or `{id, error}`, and events are `{event, data}`.
  - The schema is generated from the Rust types with `schemars` and published as `docs/next/api/herdr-api.schema.json`.
- **102 methods** (measured by parsing the schema):
  - server;
  - workspace and worktree;
  - tab;
  - agent: start, prompt, wait, explain;
  - pane and layout, about 37: read, send-keys, send-text, run, split, wait-for-output, report-agent;
  - event subscriptions;
  - plugin and integration.
- **Events.** 26 kinds of lifecycle events, plus 3 filtered subscriptions: output matched, agent status changed, and scroll.
- **The CLI is a thin client** over the same methods. Its groups are workspace, tab, pane (25 subcommands), agent, worktree, session, server, machine, notification, integration, plugin and api.
- **Ids are short and stable:** `w1`, `w1:t1`, `w1:p1`. They do not survive moving a pane to another workspace.

**Telling agents about it.**
- Every `--help` ends with "Are you an AI? Use these resources ONLY IF your task specifically asks you to". It points at herdr.dev/agent-guide.md, at llms.txt, or at `herdr --skill` (measured).
- The skill (`skills/herdr/SKILL.md`, 214 lines) applies only when `HERDR_ENV=1`. It:
  - tells the agent that `--help` is the authority;
  - explains panes versus agents and the env vars;
  - gives safety rules: "never `server stop`", and use `--no-focus` for background work.
- This is the cheapest good idea in the codebase.

**No MCP server.** What looks like "an MCP" is the CLI plus the socket plus the skill. herdr-core's API is JSON-RPC 2.0 documented as OpenRPC (49 methods, with `rpc.discover`). It still has no MCP.

**Plugins.** `herdr-plugin.toml` manifests are installed from GitHub. They offer startup commands, actions, event hooks, panes and link handlers. Installations are leased, so a running plugin keeps its files during an update.

**Machines** (`herdr machine list|add|status|reconnect|...`; `src/remote/attach.rs`, `src/remote/saved.rs`).
- A machine is a saved SSH connection profile, not an inventory. The skill says it "lists saved connection profiles, not a cross-machine pane inventory".
- `machine add <ssh-target>` probes the host and offers to install herdr by streaming the local binary over ssh stdin into `~/.local/bin/herdr`.
- Access runs `herdr remote-client-bridge` on the remote over ssh stdio and exposes it locally as a 0600 socket. It reuses ssh ControlMaster.
- `--machine X <command>` forwards any API call.

herdr-core goes further:
- SSH or any `--via` transport (fly ssh, Vercel Sandbox), with addresses like `box/t3`;
- an end-to-end encrypted QUIC mesh over iroh, with a hosted relay at cloud.herdr.dev.

For a later "sources and sinks" idea, the useful shape is the small one: a machine is a name plus a transport that reaches the same API.

## 10. Projects and sessions

- **Projects.**
  - A workspace is created by hand, or by a CLI call with `--cwd`. Its label and git branch are derived from the folder.
  - Worktrees are first-class. "New worktree" creates a checkout under `~/.herdr/worktrees/<repo>/<branch>` and opens it as a workspace grouped under its source. "Delete worktree checkout" runs `git worktree remove` (configuration.mdx:96-111).
  - There is no list or picker over folders that are not open. Go To searches only what is open.
- **No session history or search.** herdr knows the live panes and the agent session ids it needs for resume. It does not index past Claude or Codex sessions, so round 1's session index has no counterpart here.
- **No throwaway concept and no promotion.** New panes start in the source pane's folder (`new_cwd = "follow"`).
- **No profiles as such.** The nearest things are `--env KEY=VALUE` on workspace and pane creation, custom commands, and named sessions as separate namespaces.

The three pains sit in this gap. herdr is excellent at "what is running now". It has nothing for "find the session from last week" or "this was a throwaway, keep it".

## 11. Looks

- **Rendering.**
  - ratatui on crossterm. The client draws the chrome and the server sends cell surfaces (section 4). Each tab's layout is a split tree.
  - AGENTS.md insists render is pure: `compute_view()` mutates and `render()` only draws. It also says hidden panes must never trigger drawing work.
- **Mouse first.**
  - Click panes, tabs, workspaces and agents. Drag borders. Use right-click menus. Double-click to select a word. Panes have scrollbars.
  - Every action also has a key behind a prefix (`ctrl+b`; several prefixes are allowed).
- **Theming.**
  - Built-in themes: catppuccin, dracula, gruvbox, nord, rose-pine, tokyo night, plus light variants (read, `src/config/`).
  - Panes take their default colours from the host terminal's palette (`8525503d`), so they look like the user's terminal. A `SIGWINCH` re-reads the host colours for theme switchers.
- **Polish.**
  - An onboarding screen that offers the integrations.
  - A release-notes screen after an update, and product announcements.
  - Coloured state dots and sounds.
  - A per-agent window title with the spinner glyph stripped.
  - A narrow layout for phones over SSH.
- **Performance tricks.**
  - Event-driven rendering (`ea57a653`).
  - Retained rendering with early exits for hidden panes.
  - Row-only deltas for clients.
  - A drop-old-frame lane per client.
  - Compression of hidden panes.
  - AGENTS.md's "multiplicative performance paths" rule: price any work in view, render, parse, detection or fan-out per byte x panes x clients, and profile at 1 and 15 panes.

## 12. Testing and tooling

- **Counts** (measured, `grep -rE '#\[(tokio::)?test' | wc -l`): 4,076 unit tests in `src/` and `crates/`, and 270 integration tests in `tests/`.
- **Integration tests spawn the real binary** in a pty, with isolated runtime dirs and cleanup of stray server pids (`tests/support/mod.rs`, read). They speak the private protocol directly: handshake, shift-enter, focus, detach. Files cover:
  - detach and reattach, multiple clients;
  - live handoff, session restore, host shutdown;
  - remote attach, machine setup;
  - broken pipes, Windows server security.
- **Terminal behaviour** is checked in two ways:
  - output is parsed in a second libghostty terminal and compared as text (`tests/support/terminal_screen.rs`);
  - key corpora live in TSV files (`keyboard_protocol_corpus.tsv`, `macos_terminal_variants.tsv`, `linux_terminal_variants.tsv`).

  There is no tmux oracle and no vttest.
- **Compatibility contracts.** Frozen fixtures for the client endpoint (`tests/fixtures/endpoint-*-v1.json`), bincode digests and wire-tag tests. AGENTS.md forbids updating a generation-1 expectation to bless a change.
- **Detection tests.** A script captures an agent's bottom screen (`scripts/capture_agent_screen.py`) and a manifest checker validates the rules. AGENTS.md requires `herdr agent read <pane> --source detection` evidence before anyone changes a manifest.
- **Architecture tests.** `just ui-hot-path-architecture-test` is a Python script that fails the build when hot paths call forbidden things.
- **Benchmarks.** `just bench-render-scale`, `bench-api-fairness` and `bench-release-smoke`. The last compares a release candidate with the current stable binary under hidden and visible output.
- **CI and release.** 11 GitHub workflows. herdr ships through Homebrew, a curl installer, a self-updater with stable and preview channels, Nix, mise, and Windows installers.

## 13. Lessons from its history

- **vt100 to Ghostty in 13 days** (section 5). Choosing a full emulator with key and mouse encoders up front would have saved the detour. Round 1 already chose this.
- **Input is the largest bug class.** Of the 25 most-commented issues (measured, `gh issue list --search sort:comments-desc`), 11 are about keys, paste, mouse or clipboard passing through:
  - Ctrl+/ sent as `/`;
  - a multi-line paste submitting at the first newline;
  - split mouse sequences leaking into the pane;
  - mouse reporting left on after detach;
  - keystrokes tearing synchronized-output frames (#2968, open).

  Windows accounts for 7 of the 25.
- **Status detection is a treadmill.** There are 22 manifests, a remote catalog to ship rule updates between releases, and a steady stream of "agent X version Y changed its footer" fixes (#6393, for Claude 2.1.340). Then the core dropped screen reading altogether.
- **macOS daemon identity** (#808, open, 25 comments). A detached server has no app identity that macOS privacy prompts (Local Network, TCC) can grant, so panes started by the daemon lose those permissions. Round 1 flagged this. It is still open.
- **Performance at many panes.** "Server burns 10+ CPU cores with many populated agent panes" (#4506, closed). Typing latency (#1134, open; section 4).
- **Upgrades kill sessions.** Hence live handoff, endpoint generations, frozen codecs and update channels. Much of the protocol's complexity serves upgrades, not features.
- **The product split.**
  - Commits fell from 298 in September to 4 in November, and the last stable release is v0.9.5 (2026-10-14). herdr-core and herdr-app were created on 2026-10-16.
  - herdr-core is 56k lines of Rust; herdr-app is 108k lines of Rust plus about 12k each of JavaScript and TypeScript (a helper's cloc).
  - The app adds GPUI (Zed's UI toolkit), wgpu, JavaScript mods on QuickJS, and daily telemetry on by default.
    - Sent: versions, OS, bucketed usage counts, agent names.
    - Not sent: terminal text or paths.
    - Off via settings, `DO_NOT_TRACK=1` or `HERDR_TELEMETRY=0`.
    - Source: herdr-app `src/telemetry.rs` and `docs/security.md`, read by a helper.
  - The TUI and the core send nothing.
  - What pulled it there, as far as the code shows (estimate):
    - orchestrating parent and child agents in the core;
    - multi-machine networking with a hosted relay, which is a business;
    - rich UI (peek, images, Windows) that a TUI inside someone else's terminal keeps fighting;
    - the cost of screen scraping.

## 14. What to borrow, what to avoid, open questions

**Borrow, ranked:**
1. **Env vars in every pane, plus a socket that the hook writes one line to** (`src/pane.rs:205-222`, `src/integration/assets/claude/herdr-agent-state.sh`). This is the whole binding of reports to panes, with no lookup.
2. **The "Are you an AI?" help footer and a `--skill` command** (`skills/herdr/SKILL.md`). Cheap, and agents find the tool by themselves.
3. **One JSON-lines socket API generated from types, a CLI as its thin client, and event subscriptions** (`src/api/`, `docs/next/api/herdr-api.schema.json`). Start with about 15 methods, not 102.
4. **Scrollback capped in bytes, and compression of hidden panes** (`src/pane.rs:1440-1530`, `crates/ghostty-vt/src/lib.rs:980-1013`). Measured at under 3 MB per full pane after compression.
5. **Server keeps terminals live and recomposes on attach; per-client writers drop stale frames** (`src/server/render_stream.rs`, `src/server/client_transport.rs:134-318`). Simpler than serialising state.
6. **The installer's manners** (`src/integration/claude_settings.rs`, `targets.rs`):
   - a format-preserving edit;
   - remove its own entries, then add them;
   - a version marker in each asset;
   - a status command;
   - atomic writes;
   - honouring `CLAUDE_CONFIG_DIR`.

   It should also print the diff and ask first, since many maintain their config by hand.
7. **The vendor patch ledger** (`vendor/libghostty-vt.patches.md`): each patch with its reason, verification and removal condition.
8. **Done means completed and unseen, tracked per client** (`src/app/actions.rs`), with popups suppressed for the focused tab.
9. **The hot-path rule** from AGENTS.md, and live handoff via `SCM_RIGHTS` as a later option (`src/server/handoff.rs`).

**Avoid:**
1. **Screen scraping as the main status source, and defaulting to idle when unsure.** Use OSC 7501 first and hooks second, as round 1 measured. When nothing is known, show unknown, never idle or done.
2. **Dropping child records** (subagents, background shells). Keep them as rows under the parent.
3. **One global render clock, and input in the same loop as composing** (#1134). Input gets its own path; pace rendering per pane or per client.
4. **Three names for two levels** (session, workspace, space). Use one word per level, the same in the UI, CLI and API.
5. **Building Ghostty from source with Zig in every build**, until a patch makes it necessary. The prebuilt library is enough to start.
6. **Seven persistence layers, frozen codecs and live handoff before there are users.** Start with detach plus agent resume, and version the protocol with one number that we break freely while we are its only client.

**Open questions for our ADRs:**
- **Claude's OSC 7501 emission.** Does it depend on the exact probe reply herdr sends, and since which Claude version does Claude emit at all? Round 1 saw it on 2.1.353. herdr's Claude issues on 2.1.346 are all screen-based, because 0.9.5 never answered the probe.
- **The roll-up order.** Should done outrank working? herdr's users argue both ways (#5146). Our proposal: blocked > done > working, with working still visible on the row.
- **Remote machines.** Does version one need them, or only a reserved name for later?
- **Rendering split.** Does our client compose pane cells itself from a raw byte stream, or receive cell surfaces like herdr? herdr moved the chrome to the client but kept pane parsing on the server, which keeps one source of truth for agent reads.

## 15. Not done / could not read

- I did not run herdr with a real Claude or Codex session. The status bugs come from code and issue text and were not reproduced.
- The reason for dropping vt100 is inferred. The commits have no bodies, and I found no post by the author.
- herdr-core and herdr-app were read by a helper through READMEs, Cargo files and a few source files from shallow clones. Their commit counts are lower bounds.
- Where machine profiles are stored on disk was not found.
- My isolated server run measured memory only. I did not attach a client, so render cost and typing latency were not measured here; the latency figures are from issue #1134.
- The Windows code, a large share of `platform/` and of the issues, was not read.
- The isolated run used a scratch HOME at `~/.r2-herdr` (removed afterwards) and stopped only its own server. Two other herdr servers on the machine (another worker's and one started from the main checkout) were not touched.

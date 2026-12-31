# Codebase dive: Zellij

Written 2026-12-20 against Zellij main at `ffc52e2e` (2026-12-18, workspace version 0.47.0, unreleased) and the installed 0.46.1. Round 2, codebase track.

## 1. Summary

- Zellij is one Rust server per session that owns the ptys, parses every pane into its own grid, and redraws the whole screen for each attached client. It has done this since 2020 and it still pays for it: keyboard, copy and paste, OSC passthrough and rendering glitches are its most-commented issues for six years. We avoid most of that by using libghostty-vt instead of writing a grid, but we inherit the same "something sits between the program and the real terminal" bug class.
- The native window (`zellij terminal`, 0.46) is not a second emulator. The server sends it a binary frame of cells (20 bytes each, versioned, one frame in flight with an ack) instead of ANSI. The TUI client still gets ANSI. One server, two output dialects, picked per client by a capability message. This is the cleanest template found for our "daemon with a TUI client now and maybe a native window later".
- Their test oracle for that split: feed the same bytes to their own grid and to `alacritty_terminal`, render both dialects, compare cell by cell. We can copy the shape with Ghostty as the engine and tmux or alacritty as the reference.
- Agent awareness is OSC 7501 only, plus generic signals (bell, OSC 9/99/777 notifications, OSC 133 shell marks, foreground process). Zellij answers the 7501 probe, installs nothing into Claude or Codex configs, and does no process-name detection. Measured here: a pane that printed a 7501 "blocked, question" showed as NeedsYou within a second in `zellij action list-panes --json`.
- Attention is a tracker per pane with seven ordered states, "seen" tied to focus and window focus, and roll-up to tab and session by "highest wins". Cross-session aggregation is socket-to-socket polling between servers, no shared files.
- Resurrection saves a KDL layout every 60 s with the detected command per pane, marks every command `start_suspended` ("Press ENTER to run"), and since 0.46 lets a program declare its own resume command (`zellij action set-resurrect-command`). Command panes lose their output on restore. Sessions are indexed in a small SQLite table. Nothing is pruned by age.
- The control surface is broad and usable by agents today: about 130 `zellij action` verbs, `zellij run` returning a pane id, `list-panes --json` with attention state, `dump-screen`, `subscribe`, and `zellij events` as JSON lines.
- The WASM plugin system is about 165,000 lines, over a quarter of the code. It runs the tab bar, status bar and session manager, so the agent inbox itself is a plugin. It went through three runtimes (Wasmer, Wasmtime, wasmi) and still causes idle CPU and memory regressions. We should not build one; the CLI plus events stream covers what agents need.

## 2. Shape

| Component | Rust lines | What it is |
|---|---|---|
| zellij-server | 262,810 | screen, tabs, panes, grid, pty, plugins host, attention, resurrection |
| zellij-utils | 145,231 | IPC types, protobuf contract, config/KDL, CLI definitions, session index |
| default-plugins | 91,511 | tab bar, status bar, session manager (with the inbox), configuration, strider, etc. |
| zellij-terminal | 70,459 | the native window client |
| zellij-integration-tests | 44,373 | in-process whole-app test harness |
| zellij-client | 26,025 | TUI client, stdin parsing, web client |
| zellij-tile | 11,546 | plugin SDK |
| src (binary) + xtask | 6,759 | entry point, CLI commands, old docker e2e |

Measured with `find <dir> -name '*.rs' | xargs cat | wc -l` per directory; the total matches the 607k Rust lines counted in prior research.

- Plugin-related code (server plugins host 41,413 + default-plugins 91,511 + zellij-tile 11,546 + plugin_api 21,306) is about 165,000 lines (measured, same command per folder).
- Dependencies that matter (read, `Cargo.toml` workspace deps): `interprocess` (Unix socket / Windows named pipe), `prost` (protobuf), `kdl` 4.7, `wasmi` (WASM interpreter), `glow`/`glutin`/`winit`/`swash`/`unicode-bidi` for the native window, `alacritty_terminal` 0.26 as a dev-dependency only. The VT parser is now their own: PR #5815 (2026-11-02) "replace vte with own parser, add direct sgr path" (read, `git show 65a22e07`), 849 lines in `zellij-server/src/vt_parser.rs`.
- Licence MIT. Activity: 472 commits on main since 2026-01-01, 194 in the last 90 days (measured, `git log --since ... --oneline | wc -l`). Authors since January: Aram Drevekenin 272, divens 73 (the Windows port), Thomas Linford 20, then a long tail (measured, `git log --format=%an | sort | uniq -c`).
- Humans vs agents: PRs are squash-merged, so trailers are mostly lost. Only 3 commits this year carry a Claude co-author trailer (measured, `grep -ci 'co-authored-by:.*claude'`). There is no AGENTS.md or CLAUDE.md in the repo (measured, `find`). The pace (a 92k-line native client landing in one PR, #5652, then a 25k-line rewrite a week later, #5819) suggests heavy tool use, but that is a guess.

## 3. Architecture

One server process per session, forked off by the first client, listening on a Unix socket named after the session id (read, `zellij-server/src/lib.rs:4095-4190`). The socket gets the sticky bit so XDG cleaners leave it alone (`:4131-4134`). Inside the server, named threads talk over channels (read, `zellij-server/src/thread_bus.rs:1-24`, `lib.rs:5887-6030`):

```
client (TUI, native window, web, CLI)  --unix socket, length-prefixed protobuf-->  server_listener
                                                                                    |  one server_router thread per connection
                                                                                    v
   pty thread  <-- PtyInstruction -->  screen thread (owns tabs, panes, grids, attention, render)
   pty_writer thread (writes keys to ptys)       wasm thread(s) (plugins, pinned executor pool)
   background_jobs thread (resurrection ticker, metadata writer, peers, session index)
   per-client sender thread with a 5,000-message queue
```

- The screen thread is the heart: `screen.rs` alone is 16,896 lines. It holds tabs, each tab holds tiled panes, floating panes and stacks; each terminal pane holds a `Grid` (7,743 lines, `panes/grid.rs`).
- A cell (`TerminalCharacter`) is packed to 16 bytes: the char, a reference-counted style, and a u32 with width plus an id into a grapheme cluster table (read, `panes/terminal_character.rs:1162-1180`). That packing was a recent fix for grapheme clusters (#5714).
- Data model, top down: **session** (a server, a name, an id) > **tab** (name, position, id, swap layout) > **pane**, which is terminal or plugin, tiled, floating or stacked, and can be pinned, suppressed, held (a command waiting for Enter), or embedded. Measured: `list-panes --json` returns about 40 fields per pane including attention and command state.
- Slow clients: each client has a sender thread with a 5,000-message queue. When it fills, the server gives up on that client and sends `ExitReason::Disconnect` ("your terminal didn't process server messages quick enough"). The FIXME admits the number is arbitrary and that "a redraw-on-backpressure mechanism" would be better (read, `zellij-server/src/os_input_output.rs:225-320`). The native window's structured frames do the better thing: one frame in flight, ack, 1 s deadline (see section 4).

What owning the grid cost them, read from the history and issues: a vte crate replaced by their own parser for speed (#5815), a grapheme cluster rewrite (#5714), CJK wide-character erase fixes (#5657), OSC 10/11 replies leaking into the shell in 0.45.0 (#5138, 35 comments), XTSAVE/XTRESTORE misparsed until this month (#6083), OSC 4 palette handling fixed this month (#6170), "random chars replaced with whitespace" (#943), cursor flicker (#1903). Each one is a bug a mature emulator library already fixed. (read: CHANGELOG.md lines 7-140; issues reported by a helper reading GitHub.)

## 4. Protocol

- Transport: `interprocess` local sockets; on Windows two half-duplex named pipes paired per connection (read, `lib.rs:4164-4176`).
- Framing: 4-byte little-endian length, then a protobuf message (read, `zellij-utils/src/ipc.rs:570-600`). The contract is 2,318 lines of `.proto` in `zellij-utils/src/client_server_contract/` (measured, `wc -l`). Socket folder includes `contract_version_1`, so incompatible versions simply do not see each other's sessions.
- Message types (read, `ipc.rs:166-360`): about 40 client-to-server (attach, detach, resize, `Key` with raw bytes and a kitty flag, `Action`, host colours and pixel size, capability flags for kitty graphics, sixel and structured render, `RenderFrameAck`, `SubscribeToEvents`, `RequestSessionAttention`, `PeerAttentionChanged`) and about 30 server-to-client (`Render{content}` ANSI string, `RenderFrame{frame}` binary, `ForwardQueryToHost`, `HostProgramStatus`, `SessionAttention`, `SessionPreview`, `PaneRenderUpdate`, `SessionEvent{json}`, `Exit{reason}`).
- Attach: the client sends `AttachClient` with its config and size; the server adds the client to the screen and forces a full render (read, `screen.rs:1899-1926` `should_force_render`). Each client has its own view (own focused tab and pane), so two clients can look at different tabs of one session.
- Redraw: the server diffs and renders per client. TUI clients receive ANSI strings; structured clients receive frames (read, `zellij-server/src/lib.rs:4919-4922`).
- The structured frame (read, `zellij-utils/src/structured_render.rs`, 3,560 lines): wire version 4 (oldest accepted 2), a 48-byte header (size, seq, cursor, full-repaint flag), 20-byte cells `{ch, fg, bg, underline_color, attrs, width, link}`, then typed records for pane geometry with flags (focused, floating, wants mouse, plugin UI), hyperlinks, scroll, grapheme clusters, row shifts (scroll by moving rows instead of resending them), graphics, and a raw sideband for things like OSC 52 and titles. The web client uses the same frames without row shifts.
- Terminal queries: when a program asks something only the outer terminal knows (pixel size, default colours, palette, clipboard), the server forwards it with a token (`ForwardQueryToHost`) and the client replies (`ForwardedReplyFromHost`). The native client answers these from its own state (read, `zellij-terminal/src/session/host_reply.rs:15-80`). Getting these replies wrong is how #5138 leaked bytes into shells.

## 5. Emulator

- Zellij's own: `vt_parser.rs` (since November 2026) feeding `Grid` in the server. No external terminal library in production. There is no libghostty mention anywhere in the repo (measured, `rg -i ghostty` gives only env-var strip lists and test fixtures "captured from Ghostty user"). The maintainer's December post on Rex says Rex "is built on libghostty" and frames Zellij's own built-in terminal as solving "double-parsing" (reported by a helper who read https://zellij.dev/news/rex-closed-source/).
- Scrollback: default 10,000 lines (read, `zellij-utils/src/consts.rs:14`), configurable via `scroll_buffer_size`. Measured memory: the server was 34 MB with three panes; after a pane printed 200,000 lines of about 80 characters, 41 MB; after a second such pane, 45 MB (`ps -o rss=`, isolated session, 0.46.1). So roughly 4-7 MB per full 10,000-line pane, far below the 61 MB per pane we measured for Ghostty at 50,000 lines, but at a fifth of the history.
- Passed through vs composed: everything is composed. The outer terminal only ever sees Zellij's own rendering. A few things are forwarded deliberately: OSC 7 cwd (#4867), notifications re-encoded per host terminal (kitty gets OSC 99, others OSC 9), OSC 52 clipboard, kitty graphics and sixel when the host supports them, and the session roll-up as Zellij's own OSC 7501 when the host answers the probe (read, `zellij-client/src/host_status.rs`, `zellij-server/src/notifications.rs`).
- Input: the client parses stdin into keys with modifiers and sends both the parsed key and the raw bytes (`ClientToServerMsg::Key`). Kitty keyboard protocol support since 0.41.

## 6. Persistence

- Client detach: the server keeps running; nothing lost.
- Server crash or reboot: the session is "resurrectable" from `<cache>/contract_version_1/session_info/<session-id>/session-layout.kdl`. Measured: on this Mac `<cache>` is `~/Library/Caches/org.Zellij-Contributors.Zellij`; one folder per session id with `session-layout.kdl` and `session-metadata.kdl`.
- What is saved (read via helper, `background_jobs.rs:185-478`, `session_serialization.rs`): every 60 s the screen dumps its layout, the pty thread fills in each pane's command and cwd, and a 1 s writer flushes only if content changed. Only "dirty" sessions are written (more panes than the base layout, a non-shell command, an editor). `zellij action save-session` saves now.
- Measured file (after `set-resurrect-command --pane-id terminal_1 -- claude --resume abc123`):

```kdl
pane command="claude" name="probe" size="50%" {
    args "--resume" "abc123"
    start_suspended true
}
```

- Command detection: the pty's foreground process group (`tcgetpgrp`), its argv via `sysinfo`, unless it is the shell itself. An optional `post_command_discovery_hook` shell command can rewrite it (read via helper, `pty.rs:2252-2310`, `:850-865`). Failure modes: wrappers (`npx`, `node script`, `bash -c`) are saved as the wrapper; environment is never saved; the hook output is split on whitespace so quoting is lost. A `claude` session saved this way would come back as `claude` with no `--resume`, a fresh session.
- `set-resurrect-command` (0.46, #5769) is the fix: the program (or a hook) declares its own resume command per pane. It is held in memory and wins over detection. There is no OSC form; OSC 7577 (resume) is not implemented (measured, `rg 7577` finds nothing).
- "Press ENTER to run": every restored command pane is `start_suspended`, so nothing runs until you press Enter in it; `zellij attach --force-run-commands` runs them all.
- Scrollback: `serialize_pane_viewport` (off by default) and `scrollback_lines_to_serialize` save screen contents, but only for panes without a command (read via helper, `session_serialization.rs:378-386`). Agent panes lose their output.
- Index: `session_index.sqlite` (measured schema): `sessions(name PK, folder, repo, worktree, branch, facts JSON, created_at, last_used_at, id UNIQUE)` with indexes on folder, (repo, branch) and last_used_at. The session manager ranks suggestions for the current folder by tiers over those facts, running sessions before resumable ones, then most recent. Custom facts come from user commands with a 300 ms timeout.
- Pruning: none by age. Rows with neither a socket nor a layout file are dropped lazily; `zellij delete-all-sessions` removes dead ones. #3127 (22 comments, open) complains about frequent disk writes from serialisation.

## 7. Agent awareness

- Source: OSC 7501 only for agent state (read via helper, `zellij-server/src/attention/program_status.rs:99-182`, dispatch at `panes/grid.rs:5672-5685`). Body is `key=value` pairs joined by `:`: `state=idle|working|done|blocked|error|clear`, optional `id` (hierarchical, for sub-tasks), `app`, `kind=permission|question|auth`, `progress`, base64 `title` and `msg`. Limits: 4 KB per sequence, 256 records per pane.
- Probe: Zellij answers `OSC 7501 ; ?` with `?:states=idle,working,done,blocked,error:kinds=permission,question,auth` and echoes the terminator the program used (`program_status.rs:20-38`). Round 1 found Claude Code only emits 7501 when the terminal answers this probe, so this is the reply to copy.
- Other inputs to the same tracker (`zellij-utils/src/attention.rs:96-106`): desktop notifications (OSC 9/99/777), bell, command pane exit, shell command marks (OSC 133/633), foreground process, an idle rule (a shell command counts as working only after 10 s), "watch" rules, unseen output, and "went quiet" (3 s of silence after 10 s of steady output, only when the pane is not visible).
- State model: `Idle < Working < NewOutput < Quiet < Done < Failed < NeedsYou` (`attention.rs:11-19`). Blocked maps to NeedsYou, error to Failed. Each pane keeps candidates from all sources and shows the highest. A Done or Error record disappears once seen. There is no expiry on 7501 records.
- Seen: the pane is visible on a focused client whose outer window has focus (needs focus reporting from the host terminal), or viewed through a preview. Acknowledged: focused since the event. Mute works at pane, tab and session scope.
- Roll-up: tab and session status is the highest counted status plus counts per status.
- Hooks and installers: none. Zellij writes nothing into `~/.claude` or `~/.codex`; a docs page lists per-tool snippets (not read). No process-name detection of agents (measured, `rg -i 'claude|codex'` hits only tests and fixtures).
- Binding to a pane is free: the OSC arrives on that pane's pty. Measured: `zellij run -- sh -c 'printf "\033]7501;state=blocked:kind=question\033\\"; ...'` then `zellij action list-panes --json -a` showed that pane as `NeedsYou`, source `ProgramStatus`, kind `Question`.

## 8. Attention

- The Attention Inbox lives in the session-manager plugin (`default-plugins/session-manager/src/inbox.rs`, about 5,200 lines, read via helper). Shortcut `Ctrl-o i`. Sections in order: Watching, NeedsYou, Failed, Done, Working, WentQuiet, NewOutput, Idle, Muted; newest first inside a section; `s` groups by session. Enter jumps there (across sessions, and across machines through the web client). `c` dismisses. A live view lets you type into the pane without switching to it.
- Across sessions: each server lists peer sockets in the socket folder (watcher plus a 5 s rescan), asks each for its attention over IPC (700 ms timeout, 4 workers), and pushes its own changes to peers with a 150 ms debounce (read via helper, `zellij-server/src/attention/peers.rs:316-389`). No shared files, no central daemon. With N sessions this is N-squared chatter, which is fine for a few sessions and doubtful for dozens (estimate).
- OS integration: notifications from programs are re-encoded for the outer terminal; the native app adds a tray icon with a coloured count ("N need you / failed / done"), a menu with Inbox, Sessions, and "pause for an hour / until tomorrow", and pop-ups on NeedsYou, Failed and Done by default (read via helper, `zellij-terminal/src/app/desktop/tray/macos.rs:153-226`, `zellij-utils/src/input/attention.rs:60`). A comment in the bundle code records a macOS lesson worth keeping: "Notifications only work if the binary itself is signed with the app's id" (`zellij-utils/src/desktop_integration/macos_bundle.rs:188`).
- Interruption rules: mark always (inbox, tray badge), pop up only for three statuses, mute and pause available. I found no rate limiter on forwarded notifications (read via helper; the "0.45 notification flood fix" mentioned in round 1 could not be found in the changelog or git log).

## 9. Control surface

- `zellij action <verb>`: about 130 verbs (measured, `zellij action --help`), covering write and `send-keys`, panes, tabs, focus, scroll, `dump-screen [--full] [--ansi] [-p pane]`, `dump-layout`, `save-session`, `list-panes`, `list-tabs`, `list-clients`, `current-tab-info`, attention verbs (`mute-pane`, `watch-pane`, `mark-pane-seen`, `mark-all-seen`, `go-to-next-attention`), `set-resurrect-command`, `pipe`.
- `zellij run -- <cmd>` returns the new pane id (`terminal_1`); `--name`, `--cwd`, floating, blocking flags (measured).
- `zellij subscribe` streams a pane's viewport and scrollback; `zellij events` streams JSON lines for tab, pane, focus, mode, client and session changes (measured: first line is an `initial_state` object with all tabs and panes). `zellij prompt confirm "Deploy?"` shows a question to the person and prints the answer.
- `zellij pipe` sends data to plugins. `zellij watch` attaches read-only.
- Targeting: `-s <session>` or the `ZELLIJ_SESSION_NAME` env inside a pane; panes by `terminal_<id>`. Auth is the socket's file permissions. No MCP server and nothing telling agents the CLI exists (I found no skill or tool definitions).
- Measured latency: `zellij attach -b` (create a detached session) 0.13 s; `zellij run` 0.03 s.

This is close to what an agent needs. The gaps for us: no stable "wait until this pane is idle/needs you" verb (you poll `list-panes` or filter `events`), and no description an agent can discover.

## 10. Projects and sessions

- A session is a named server; there is no project concept. The session index stores folder, repo, worktree and branch as facts, and the session manager suggests sessions matching the current folder, then the same repo and branch. Custom facts and an external ranking script let a user bolt on their own notion of project.
- Sessions get random two-word names if not named. No search of what happened in a session, no throwaway mode, no profiles or per-session environments beyond layouts and `--cwd`.
- Session previews (`zellij-server/src/session_previews.rs`): connect to another session's socket to draw its screen, or parse its saved layout if it has exited. The interactive version is a "pane mirror" protocol streaming frames with at most 2 in flight and a 2 s lease (read via helper, `zellij-utils/src/pane_mirror.rs`).

## 11. Looks

- The TUI is drawn server-side into each client's grid; the bars and session manager are WASM plugins using shared UI components (all built-in plugins moved to them this month, #6063). Themes are KDL; pane frames, borderless panes, configurable border styles (#5630), hideable bars at runtime (#5781), a right-click menu and popups (#5685).
- The native window: OpenGL via glow, a glyph atlas with dirty-row uploads, swash shaping including right-to-left, damage tracked per row, a pacer that follows the display refresh rate (20-500 Hz), box-drawing characters drawn procedurally with 4x supersampling, smooth and momentum scrolling, opacity and blur (read via helper, `zellij-terminal/src/render/*`). The 0.46 post claims it is tuned for input latency and scroll speed with published benchmarks (reported). It deliberately has no GUI tabs or splits: Zellij is the UI.
- The polish users notice is the discoverable status bar showing the keys of the current mode. The cost is screen space and a modal model (see section 13).

## 12. Testing and tooling

Counts (measured, `rg -c '#\[test\]|#\[tokio::test'` and `find -name '*.snap'`): 8,512 tests, 1,206 insta snapshots. By crate: server 3,303 tests / 803 snapshots, utils 1,398 / 107, zellij-terminal 1,534 / 0, integration-tests 971 / 217, default-plugins 798 / 33, client 319 / 0.

How screens are tested, three layers:

1. **Unit snapshots in the server.** Feed bytes into a `Grid` or drive `Screen` with instructions, render, and compare the text grid to an insta snapshot. Most of the 803 server snapshots are this.
2. **Whole-app integration tests, in process** (`zellij-integration-tests`, added 2026-06 in #5269 replacing the docker e2e suite for most cases). A real server and client run in one process with a fake pty (`fake_pty.rs`: you script output, read stdin, watch resizes), fake OS APIs, and a "host terminal" that parses the client's output with Zellij's own `TerminalPane` into a `GridSnapshot`. Tests read like a user (read, `zellij-integration-tests/src/harness.rs:1-60`):

```rust
let terminal = zellij.expect_pty_spawn();
terminal.output(PROMPT);
zellij.wait_until("first terminal prompt rendered", |grid| {
    grid.tab_bar_appears() && grid.status_bar_appears() && grid.cursor_is_at(col(2).row(1))
});
```

   `wait_until` with a named predicate and a progress deadline, rather than sleeps, is the transferable idea. 89 test files cover attach parity, cold attach, input fragmentation, nested sessions, attention, inbox keys, OSC 133, OSC 7 forwarding and more. The commit that added it lists races it found: "change mode race", "attach/detach race".
3. **Differential tests for the native client** (`zellij-terminal/src/testing/`): the same byte stream goes to Zellij's grid, which renders both the ANSI and the frame dialect; the ANSI is re-parsed by their grid and by `alacritty_terminal`, the frame is applied to the client's screen buffer, and all are compared per cell (text, width class, colours, attributes, link, cursor) at three sizes plus a mid-stream resize, scrollback page by page (read via helper, `differential.rs:533-775`, `projection.rs:13-130`). 62 recorded session fixtures are replayed; headless PNG goldens render on Linux only.

The old black-box e2e suite still exists (docker container, ssh in, compare snapshots; CONTRIBUTING.md "Running the end-to-end tests").

Speed: on CI the integration test job took 21 minutes including the build; unit tests 10 minutes on Linux, 19 on macOS (measured, `gh run view 50384639239 --json jobs`, 2026-12-18). A local timing of one integration test file was attempted but stopped before the build finished (see section 15).

Tooling: `cargo xtask` wraps build, test, integration tests (nextest), e2e and release; protobuf regenerated with `cargo x proto`. Built-in diagnostics arrived this month: a DevTools plugin and `zellij action dump-diagnostics` (#6052), after years of "cannot reproduce" threads. No AGENTS.md.

## 13. Lessons from its history

- **Modal keys collide with programs in panes.** #1399 "Improve default keybindings" (52 comments, open since 2022): the maintainer wrote that the defaults "collide with many terminal applications" and that locked mode is "not a good enough solution". 0.41 added an "unlock-first" preset (press one key, then the mode key), runtime rebinding of the leader and a setup wizard; users still lock and unlock to use Vim, and nested sessions cannot pass the leader through cleanly (read by helper: #1399, https://zellij.dev/news/colliding-keybinds-plugin-manager/). A prefix key, as in tmux, avoids most of this; we should keep one prefix and pass everything else through.
- **Config format churn.** YAML to KDL in 0.32 (2022) because indentation broke large configs; old files were converted automatically (read by helper, https://zellij.dev/news/config-command-layouts/). Plugin SDK breaks still happen (0.46 `Text::new` to `Text::from`, with an ast-grep migration command in the changelog).
- **The plugin runtime churned three times**: Wasmer to Wasmtime (2024, #3349), Wasmtime to wasmi (2025-10, #4449, for single-digit-millisecond loads instead of seconds of compiling, and for Debian packaging). That then caused idle CPU in the bars (#5291) and a hard 16 MB plugin memory cap that broke a large plugin (#4950) (measured: `git log --grep`; issues reported by helper).
- **Owning the grid is an endless bug tail** (section 3). In December 2026 alone they fixed OSC 4, XTSAVE, wide-char cursor, paste sanitising and link detection.
- **Slow clients get disconnected** by a fixed queue size, with a FIXME asking for redraw-on-backpressure (section 3). The structured frame path fixed it properly with acks.
- **Resurrection is mostly fixes**: garbage sessions, corrupted serialisation (#5690 added a round-trip check: a layout that would not reload is not saved), deleted-on-switch (#5889), cwd of new panes (#6007), disk writes (#3127). Process-tree guessing was never good enough, hence `set-resurrect-command`.
- **"Cannot reproduce, setups are complex"** is the recurring maintainer reply on performance regressions (#4903, #5291, #5138). Hence the late diagnostics dump.
- **Most-commented pain overall** (reported by helper, issue search sorted by comments): restore after restart (#575, 103 comments, led to resurrection), Windows (#316, #4745), Debian packaging (#5407), keybindings (#1399, #418, #735), copy, paste and selection (#627, #671, #1288, #3013), open scrollback in editor (#1403, 77), kitty graphics and sixel (#2814, #371), slowness against tmux (#569) and memory (#1625).

## 14. What to borrow, what to avoid, open questions

Borrow, ranked:

1. **Two output dialects from one daemon, picked by capability.** ANSI for the TUI client, a versioned binary cell frame with pane geometry, links, row shifts and a sideband for the native window, one frame in flight with an ack. Study `zellij-utils/src/structured_render.rs` and `zellij-server/src/output/mod.rs:1440-1735`. With libghostty-vt we would build the frame from Ghostty's render state instead of a grid of our own.
2. **The OSC 7501 probe reply and parser limits.** Copy the reply string and the size caps from `zellij-server/src/attention/program_status.rs`. Also re-emit a roll-up as our own 7501 to the outer terminal when it supports it, which makes nesting and outer tools work.
3. **The attention model**: candidates per pane from several sources, highest wins, ordered statuses, "seen" requires the outer window to have focus, mute at three scopes, Done disappears once seen. Study `zellij-utils/src/attention.rs` and `zellij-server/src/attention/tracker.rs`. Simplify: we have one daemon, so no peer polling.
4. **`set-resurrect-command` semantics**: let the program or a hook declare how to resume a pane, prefer it over process-tree guessing, restore suspended behind Enter with a flag to run all. Study `pty.rs:2235-2310` and the KDL above. We should add OSC 7577 so agents can declare it without a CLI call.
5. **The in-process whole-app test harness**: fake pty you script, real server and client, `wait_until(name, predicate)` over a parsed screen. Study `zellij-integration-tests/src/{harness,runner,fake_pty,client_screen}.rs`.
6. **Differential testing against a second emulator**, cell by cell at several sizes with a resize mid-stream. Study `zellij-terminal/src/testing/differential.rs` and `projection.rs`.
7. **A JSON-lines event stream and `list-panes --json` with attention**, as the agent and script interface. These two cover most of what herdr-style control needs.
8. **Round-trip check before saving a layout** (#5690): never write a save file that would not load.
9. **A diagnostics dump from day one.**

Avoid:

- Writing our own grid or parser. Zellij's six-year bug tail is the argument for libghostty-vt.
- A plugin system. 165,000 lines, three runtimes, memory caps, idle CPU, permissions prompts, SDK breaks. Their own inbox being a plugin made it harder, not easier, to ship.
- Peer-to-peer polling between per-session servers. One daemon holding all sessions makes the inbox a local query.
- A fixed-size client queue that disconnects slow clients. Coalesce to "latest frame" instead.
- Modal key schemes with many modes. One prefix, everything else passes through.
- Saving command panes without their output. For agents the transcript is the history, so this matters less for us, but a last-screen snapshot is cheap with Ghostty's serialiser.

Open questions for our ADRs:

- Does our native window, if built, take cell frames from the daemon (Zellij's way) or run its own libghostty-vt fed with raw pane bytes (double parsing, but trivially exact)? Zellij chose frames; with one shared engine the second option may be simpler.
- Do we need any of the generic signals (went quiet, new output, bell) given agents report 7501? Zellij's tracker has nine sources; we may need three.
- Where does the resume command live: our KDL-like layout file, or the session index row? Zellij keeps it in the layout; we key sessions by agent session id, which suggests the index.
- Default scrollback: Zellij's 10,000 lines cost about 4-7 MB per pane (measured); 50,000 cost about 61 MB per pane in Ghostty (round 1). Worth testing Ghostty at 10,000.

## 15. Not done / could not read

- The local timing of one integration test file (`cargo test -p zellij-integration-tests --test basic`) was stopped while still compiling, after the toolchain had to download Rust 1.95 first. CI timings stand in.
- Parts of sections 4, 5, 7, 8 and 12 come from three helper agents in this session that read the code and GitHub; their file and line citations are given as they reported them and I re-checked only some (IPC enums, client queue, thread names, harness, vt_parser history, test counts, CLI, and everything marked measured).
- Not read: the inbox-integrations docs page, GitHub Discussions, the 0.46 benchmark tables, LWN coverage, reactions to the YAML to KDL migration. No issue specifically about large-scrollback memory was found; the memory figure above is my own measurement on 0.46.1.
- No libghostty discussion exists in the repo or issues as far as searched; the only reference is the maintainer's post about Rex.
- The native window (`zellij terminal`) was not launched, to avoid GUI side effects and the app installer.
- My isolated session (scratch HOME, socket dir `~/.r2zj`) was killed and its socket folder removed.

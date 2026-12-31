# cmux: codebase dive

Written 2026-12-20 for round 2. Repo: https://github.com/manaflow-ai/cmux at `1a7cc9c` (main, 2026-12-19). Installed build: cmux 0.65.2 in `/Applications/cmux.app`. Grades: **measured** (I ran it; command given), **read** (I opened the source or doc; path given), **reported** (secondary). Paths below are relative to the repo root unless they start with `/Applications`.

## 1. Summary

- **cmux is two products in one repo, and the second one is our design.** The app people know (Swift, "Classic", 0.65.x) embeds full libghostty and owns every shell, so processes die with the window. Beside it, cmux has built `cmux-tui`: a Rust daemon on libghostty-vt that owns the ptys, survives its clients, and serves a Swift window, a terminal UI, a phone and a Chromium browser as disposable frontends. They are now moving the Mac app's logic out of Swift into that Rust core ("cmux-next"). That is a field-tested vote for "daemon owns the ptys, a native window is just one frontend".
- **I killed the cmux-tui server with SIGKILL and the shell lived on.** Each terminal runs in its own small `__terminal-host` process that holds the pty. A restarted server re-adopted it, and the screen and the shell's pid were unchanged (measured, section 6). This is the best crash-survival trick found so far and it is cheap.
- **Drawing a daemon-owned pane in a native Mac window needs a patched Ghostty.** Full libghostty assumes it owns the pty. cmux's fork adds a "manual mirror IO" mode and an external Metal presenter so a window can draw bytes that come from elsewhere (read, `docs/ghostty-fork.md` 1387-1420). The fork carries about 50 patches documented in a 2,469-line file. The smallest native window is a few hundred lines of Swift; a correct one (IME, focus, fonts) is tens of thousands.
- **Status comes from hooks, not OSC 7501.** cmux treats OSC 7501 as terminal state for the sidebar and uses it only to settle a Claude row stuck on Running (read, `docs/program-status.md`). Agent state comes from hook events bound to a pane by an injected id, then tty, then process tree, never titles or file times (read, `docs/agent-session-tracking-spec.md`). Their own spec says the heuristic layer was redundant and they deleted it.
- **The Feed answers permissions in place by parking the hook.** Claude's `PermissionRequest` hook calls `cmux hooks feed`, which blocks on a semaphore for up to 120 seconds until you click Allow or Deny; on timeout it returns `{}` and Claude falls back to its own prompt (read, `docs/feed.md`). Small, robust, worth copying.
- **Notification policy is a JSON-in, JSON-out hook.** Every notification passes through user scripts that can switch off banner, sound, flash, unread mark, or recording, with agent kind, category and an is-subagent flag attached (read, `docs/notifications.md`).
- **Agent hibernation is "active, paused, dormant".** Idle off-screen agents over a limit of 12 are killed and resumed from their session id when you look at them again (read, `docs/agent-hooks.md`).
- **The cost is enormous, and it is the warning.** About 640k lines of Swift for the app and CLI, 443k lines of Rust for cmux-tui, 260 CI workflows, 10,311 human-filed issues with 5,430 open, and a recurring class of native-only bugs: main-thread hangs, IME, CJK fonts, focus, memory blow-ups. It is written almost entirely by agents (268 of the last 400 commits carry a Claude trailer) and merged by an agent reviewer with no human approval.

## 2. Shape

**Languages and size** (measured, `cloc --quiet --csv <dir>` on a sparse checkout):

| Component | What it is | Lines |
| --- | --- | --- |
| `Sources/` | the macOS app (Swift, 1,575 top-level files) | 536k Swift |
| `CLI/` | the `cmux` command line (one file, `CLI/cmux.swift`, is 46,592 lines) | 107k Swift |
| `Packages/macOS/*` | about 60 Swift packages; I measured nine: Browser 53k, ControlSocket 39k, AgentLaunch 34k, Terminal 25k, TerminalCore 15k, Workspaces 13k, Notifications 6k, ProductAnalytics 1.3k | 9,654 files in all of `Packages/` (not fully counted) |
| `cmux-tui/crates` | Rust daemon, TUI, terminal host, relays, libghostty-vt bindings | 443k Rust |
| `daemon/` | Go remote daemon for SSH hosts | 29k Go |
| `Resources/` | shell integration, wrappers, JS | 47k (31k JS, 9k shell) |
| `web/`, `workers/`, `ios/` | cloud service (BUSL licence), iOS app | not counted |
| `ghostty/` | submodule, fork `manaflow-ai/ghostty` | vendored, not counted |

The tree has 23,493 files (measured, `git ls-tree -r --name-only HEAD | wc -l`). Vendored: Ghostty (submodule), `vendor/bonsplit` (their own split-view library, 7k Swift), Chromium is referenced as a patch overlay in `cmux-browser/`, not vendored.

**Dependencies that matter** (read, `/Applications/cmux.app/Contents/Frameworks`, `Resources`): GhosttyKit (prebuilt xcframework from their fork, checksum-pinned), Sparkle (updates), Sentry (crashes), PostHog (analytics), Iroh (peer-to-peer transport for phone and other Macs), a Rust `nucleo` fuzzy matcher via FFI. The bundle is 263 MB for the main binary alone, plus a 49 MB CLI and a 61 MB `cmux-tui` (measured, `du -sh`).

**Licence**: GPL-3.0-or-later for the app, CLI and cmux-tui; Business Source License 1.1 for the cloud server directories (read, `LICENSE`). It was briefly AGPL in February 2026 (read, `PROJECTS.md`).

**Activity**: 29,258 stars, 2,770 forks, created 2026-01-28 (measured, `gh repo view`). 400 commits on main between 2026-12-10 and 2026-12-19, about 44 a day (measured, `git log -400`). 55,852 remote branches (measured, `git ls-remote --heads | wc -l`). Last stable release 0.65.2 on 2026-10-14; since then only nightlies and FFI artifacts while 1.0 ("cmux-next") is built (read, `CHANGELOG.md`; measured, `gh release list`).

**Who writes it**: of the last 400 commits, 268 carry `Co-authored-by: Claude ...` and 28 `Co-authored-by: Codex ...`; 304 have the human author "Leo" and 67 are bots (`cmux-agents-lanes[bot]`, `cmux-agents-lander[bot]`) (measured, `git log -400 --format=%B | ...`). Issues are often written by agents too, ending "Generated with Claude Code" with an agent-session link (read, issue #66307).

## 3. Architecture

There are two architectures side by side.

**Classic app (what is installed).** One macOS process. It calls `ghostty_app_new` once and `ghostty_surface_new` per terminal; libghostty spawns the shell, owns the pty, parses output and draws with Metal into the NSView it was given (read, `Sources/GhosttyTerminalView.swift` 828-1000, `Packages/macOS/CmuxTerminal/.../TerminalSurface+RuntimeLifecycle.swift` 760-870). Quit the app and every shell dies. The control socket, Feed, notifications, browser (WKWebView) and session snapshot all live in the same process.

**cmux-tui (the daemon, and the direction).** A Rust server per named session owns a registry in SQLite, a JSON-lines control socket, and one `__terminal-host` child process per terminal that holds the pty and speaks a small binary protocol back (read, `cmux-tui/spec/terminal-host.md`; measured, process tree below). Output is parsed once with libghostty-vt; every attached frontend keeps its own mirror, selection and scroll (read, `cmux-tui/docs/concepts.md`). Frontends: the Rust TUI, the Swift app (through `CmuxTuiSurfaceProvider*` files in `Sources/Surfaces/`), iOS, and a Chromium build. The Swift app's tabs, splits and sidebar logic is being ported into Rust behind a C ABI (read, issue #66307; `docs/findings/swift-rust-ffi-boundary.md`).

```text
                    cmux-tui server (one per session)
        SQLite registry + journal, JSON-lines control socket
              |                   |                  |
   __terminal-host        __terminal-host     Chrome target (CDP)
   pty + shell            pty + shell         for a browser tab
              \___ binary "CMTH" frames ___/
                         |
        +----------------+----------------+-----------------+
        |                |                |                 |
   Rust TUI        Swift window      iOS app        cmux Browser
   (kitty gfx)     (Ghostty Metal,   (remote)       (Chromium +
                    manual IO)                       Ghostty)
```

Measured process tree after `cmux-tui server start` and one `workspace create`:

```text
26696  1      cmux-tui server start --session r2cb --socket ~/.r2-cbcmux.sock
27416  26696  cmux-tui __terminal-host --bootstrap-stdio
27417  27416  /bin/sh
```

Resident memory: server 48 MB, one terminal host 11 MB (measured, `ps -o rss=`).

**Data model.** The Classic app's public hierarchy is window > workspace (a sidebar row) > pane (a split region) > surface (a tab inside a pane: terminal, browser, markdown, simulator or agent session) (read, `docs/agent-browser-port-spec.md` "Concepts"; `cmux --skill`). "Panel" is the internal word for surface. cmux-tui's tree is machine > session > workspace > screen > split-tree panes > tabs, where a tab is a placement of a terminal resource and one terminal can be shown in several tabs (read, `cmux-tui/docs/concepts.md`). Workspace ids are regenerated on every restore; only the surface id is kept verbatim, because agent bindings depend on it (read, `docs/agent-session-tracking-spec.md`, "Identity and the binding key").

## 4. Protocol

- **Classic control socket**: Unix socket at `~/.local/state/cmux/cmux.sock`, newline-framed. v1 is text commands; v2 is one JSON object per line, `{"id","method","params"}`, with dotted method names such as `surface.focus`, `feed.push`, `browser.frame.select` (read, `Packages/macOS/CmuxControlSocket/Sources/CmuxControlSocket/Wire/ControlRequest.swift` line 3, `SocketCommandLine.swift`). There is a reconnectable event stream with sequence cursors (`cmux events --cursor-file ... --reconnect`, read `docs/events.md`).
- **Auth**: the default mode `cmuxOnly` admits a peer only if its pid descends from the cmux process tree; a pid that cannot be resolved fails closed (read, `Transport/SocketClientAuthorization.swift`). Capability tokens cover processes reparented by tmux. Other modes are password and `allowAll`; managed Macs can force `cmuxOnly` or `off` (read, `docs/managed-device-policies.md`).
- **cmux-tui raw protocol v12**: JSON Lines over a Unix socket at `$TMPDIR/cmux-tui-<uid>/<session>.sock`; `identify` returns a protocol number and about 25 capability strings, and clients must check a capability before using a newer command (read, `cmux-tui/docs/protocol.md`). A separate public "resource API v2" and a noun-first CLI sit on top; the raw protocol is private.
- **Attach and redraw**: "Attach clients receive a VT replay first, then a base64 stream of subsequent PTY bytes, plus ordered resize frames" (read, `cmux-tui/docs/concepts.md`). That is exactly the reattach plan round 1 proposed with the libghostty-vt serialiser. `terminal state read --json` returned a base64 VT state blob (measured).
- **Terminal host data plane**: a 32-byte header (`CMTH` magic, version 4, kind, flags, length, request id, stream sequence), payloads up to 16 MiB, roles (daemon mirror, renderer, admin) with rights bits, and one-use minted tokens (read, `cmux-tui/spec/terminal-host.md`).
- **Remote**: `cmux relay` copies the same JSON-lines stream over `ssh -T`; Iroh and WireGuard carry phone and cloud links (read, `cmux-tui/docs/protocol.md`, `cmux-tui/crates/cmux-wg`).

## 5. Emulator

**Classic: full libghostty from a fork.** The app links GhosttyKit, the app-level library with surfaces, font shaping and the Metal renderer. Setup per app: `ghostty_config_new`, then `ghostty_config_load_default_files` (this is what reads `~/.config/ghostty/config`, so the user's theme and fonts apply), `ghostty_config_load_recursive_files`, then `ghostty_app_new` with callbacks for wakeup, actions, clipboard read, write and confirm, and surface close (read, `Sources/GhosttyTerminalView.swift` 828-1000, 1269-1300). A wakeup from Ghostty's IO thread schedules `ghostty_app_tick` on the main thread. Per pane: a `ghostty_surface_config_s` with `platform_tag = GHOSTTY_PLATFORM_MACOS`, the NSView, the scale factor, font size, command, working directory and env vars (where `CMUX_SURFACE_ID` and friends are injected), then `ghostty_surface_new`, which turns the NSView into a layer-hosting view with Ghostty's Metal layer (read, `.../TerminalSurface+RuntimeSurfaceCreation.swift` 16-330). So panes, splits and tabs are AppKit/SwiftUI views (their Bonsplit library) and each terminal tab is one Ghostty surface. GPU rendering is entirely Ghostty's; cmux paints only chrome.

cmux layers its own config on top: a managed default theme when the user has none, a light/dark conditional theme, and `cmux reload-config` that reloads both Ghostty and `~/.config/cmux/cmux.json` in place (read, same file 1266-1300; `cmux --help`).

**The fork.** `manaflow-ai/ghostty`, pinned by submodule and by checksum of a prebuilt xcframework. `docs/ghostty-fork.md` lists about 50 patch sections: OSC 7501 parsing (cherry-picked from upstream), CJK and Hangul font fixes, a frame pacing fix for unfocused surfaces, atomic bracketed paste, renderer teardown races, and the two that matter most to us: a **manual mirror IO mode** (`src/termio/Manual.zig`, the embedder feeds bytes instead of Ghostty owning a pty) and an **external Metal presenter** with leased IOSurface frames (read, `docs/ghostty-fork.md` 1387-1420). These are what let a Swift window draw a terminal owned by cmux-tui or a cloud VM.

**cmux-tui: libghostty-vt from Rust.** The `ghostty-vt-sys` crate builds `libghostty-vt.a` from the same submodule with Zig 0.16, and `ghostty-vt` wraps it (read, `cmux-tui/README.md`, crate list). The installed binary reports `ghostty cb1ef7091` (measured, `cmux-tui --version`), the same pin as the app. Browser tabs in the TUI are Chrome targets driven over CDP and drawn with kitty graphics (read, `cmux-tui/docs/concepts.md`).

**Smallest native window that draws a pane this way** (estimate, not built). With stock libghostty and Ghostty owning the pty: `ghostty_init`, config load, `ghostty_app_new` with a wakeup callback, one NSView subclass that calls `ghostty_surface_new`, forwards `keyDown`/`flagsChanged` to `ghostty_surface_key`, mouse to the mouse calls, `setFrameSize` to `ghostty_surface_set_size`, focus to `ghostty_surface_set_focus`, and ticks the app on wakeup. That is a few hundred lines of Swift and inherits the user's theme for free. Adding correct text input (NSTextInputClient, IME preedit, dead keys) is where Ghostty's own view grows to a couple of thousand lines. Drawing a pane whose pty lives in our daemon needs the manual IO mode cmux had to add to its fork; I did not check whether upstream Ghostty has an equivalent now. cmux's real terminal embedding is about 55k lines (`GhosttyTerminalView.swift` 15,191 + CmuxTerminal 25k + CmuxTerminalCore 15k, measured with `wc -l` and `cloc`), almost all of it lifecycle, focus, clipboard, restore and remote cases.

## 6. Persistence

- **Classic app quit**: layout, working directories, scrollback (best effort) and browser history are saved and restored; processes are not (read, `README.md` "Session restore"). Scrollback is replayed into the new shell through the shell integration at startup (read, `Resources/shell-integration/cmux-zsh-integration.zsh` 295-300).
- **Agent resume after quit or reboot**: hooks record, per agent session, the session id, workspace, surface, cwd, pid, lifecycle and a sanitised launch command in `~/.cmuxterm/<agent>-hook-sessions.json`. On relaunch cmux recreates the workspace and runs the agent's own resume command (`claude --resume <id>`, `codex resume <id>`, and 17 others) (read, `docs/agent-hooks.md` table and "What the hooks record"). The sanitiser keeps model, sandbox and cwd flags and drops prompts, credentials and old session selectors.
- **`cmux local-tmux`**: opt-in, one private tmux server under `~/.cmux/local-tmux` owns the processes; cmux is only a client, so quitting or updating cmux detaches instead of killing. It records a random server-incarnation marker so it never reattaches to a different server that reused a session number (read, `docs/local-tmux.md`). `local-zellij` is the same idea. This is the admission: a native app whose processes die with the window must borrow a multiplexer for persistence.
- **cmux-tui**: the server keeps topology in `workspace-registry.sqlite3` with WAL (measured, `ls` of its state dir) and an append-only SQLite journal designed as the source of truth for restore and hooks (read, `cmux-tui/spec/session-journal.md`, 729 lines). **Server crash test** (measured): I started a session in a scratch HOME, wrote to the terminal, ran `kill -9` on the server, and the `__terminal-host` and its shell (pid 27417) were reparented to launchd and kept running. A new `server start` listed the same terminal id as running; writing `echo after-server-crash $$` printed `27417` and the earlier screen text was intact. `server stop` replied "durable session topology was preserved". Reboot still kills everything, as with tmux.

## 7. Agent awareness

**Binding a report to a pane.** Every terminal gets `CMUX_SURFACE_ID`, `CMUX_WORKSPACE_ID`, `CMUX_PANEL_ID`, `CMUX_TAB_ID` and the socket path as protected env vars at spawn. A hook resolves its pane by, in order: explicit `--surface` flags, the inherited env token, the agent's controlling tty matched against the app's table of tty to surface, then the agent pid found in a surface's process tree. "Never from terminal-title string matching. Never from newest-file-by-mtime scans" (read, `docs/agent-session-tracking-spec.md`, principles 2-3 and "Phase 1 audit findings"). The audit found the reliable path already existed and the heuristics were dead weight; slice D deletes them.

**State model.** One `AgentSession` per surface: surface id, workspace id, agent kind, session id, transcript path, state (`launching | idle | working | needsInput | ended`), pid, version, last activity. Events map to states: `SessionStart` idle; `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `TodoWrite` working; `PermissionRequest`, `AskUserQuestion`, `ExitPlanMode`, `Notification` needs input; `Stop` idle; `SubagentStop` unchanged; `SessionEnd` ended. Backstops that do not trust hook delivery: a `DispatchSource` process-exit watcher on the agent pid, and the agent's transcript tail to clear a stuck `working` (read, same spec, "The authority" and "Slice B").

**OSC 7501.** Handled in the Ghostty fork and stored per pane; the sidebar shows the most urgent record (blocked, error, working with percent, done). Working and blocked records clear on the next prompt (OSC 133) or process exit; done and error clear on focus. It is "terminal state, not agent state": it does not drive notifications or agent detection. One exception: if a Claude `working` record ends and no Claude hook arrives within 3 seconds, the Running row is settled to Idle, which covers Esc interrupts and timed-out Stop hooks (read, `docs/program-status.md`; `Packages/macOS/CmuxSidebar/.../ProgramStatusAgentSettlement.swift`).

**Hook installer.** For Claude it writes nothing to `~/.claude`. The bundled `cmux-claude-wrapper` (2,448 lines of bash, measured `wc -l`) sits first on PATH inside cmux panes, and when `CMUX_SURFACE_ID` is set and the socket answers a ping it adds `--session-id` and `--settings <json>` to the real `claude`; otherwise it passes through (read, `/Applications/cmux.app/Contents/Resources/bin/cmux-claude-wrapper` lines 1-8, 823-915). The injected settings (measured, `cmux hooks claude inject-settings`, 33 KB of JSON) register `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse` (PushNotification), `Notification`, `PermissionRequest` (125 s, the Feed), `Stop`, `StopFailure`, `SubagentStop` and `SessionEnd`, plus async 24-hour `inbox-wait` hooks for agent-to-agent messages and an async `auto-name` hook. Each ordinary hook is a zsh one-liner that writes the event to a spool directory and returns `{}` at once, with a fallback that calls the CLI directly; this keeps hook latency off the agent's critical path. For 18 other agents (`codex`, `gemini`, `cursor`, `copilot`, ...) `cmux hooks setup` does write into their config files, and Codex hooks need it because there is no wrapper (read, `docs/agent-hooks.md` table). The Codex gap is explicitly left open because silently editing `~/.codex` "should not be done silently" (read, tracking spec "Slice F").

One thing to avoid: the wrapper launches Claude with `--allow-dangerously-skip-permissions` so a Feed reply can later switch the session to bypass mode (read, `docs/feed.md` "Decision semantics"). Issue #3547 "Latest update forces Claude bypass permissions" (20 comments) is the user reaction.

**Hibernation.** An idle, off-screen agent with a restorable session is killed (SIGTERM to its process group) when more than 12 agents are live, after a 60-second confirmation window where output, input and pid must not change; visiting the tab resumes it with its session id. Under memory pressure the limit is ignored. A failed wake shows Retry and Show command (read, `docs/agent-hooks.md` "Agent Hibernation").

## 8. Attention

- **Model**: `TerminalNotification` records carry workspace (tab) id, surface id, title, subtitle, body, created time, `isRead`, `isAgentEvent`, `paneFlash`, click and reply actions, and agent kind, category and session id (read, `Sources/TerminalNotification.swift` 5-30). The sidebar derives unread rings and badges from them (read, `Packages/macOS/CmuxNotifications/.../SidebarUnreadModel.swift` and siblings). Unread also shows as a blue dot on the pane's tab, a count on the Dock icon and in a menu bar extra (read, `PROJECTS.md` 2026-02-09 to 02-12).
- **Navigation**: `Cmd+Shift+U` jumps to the latest unread; `Ctrl+Cmd+U` marks the current one and jumps to the next. Focusing a pane marks its notifications read; a notification without a surface belongs to its workspace (read, `docs/notifications.md` "Navigation").
- **Suppression**: no banner for the focused pane; optional `suppressWhenAppFocused`; optional `suppressOnlyFocusedSurface` so a second agent in the visible workspace keeps its banner; subagent completions dropped by default (`automation.suppressSubagentNotifications`); OSC desktop notifications from hook-integrated agents are suppressed so they do not double (read, `docs/notifications.md`, `docs/agent-hooks.md`).
- **Notification hooks**: user commands in `cmux.json` receive `{"version":1, "notification":{...}, "context":{cwd, appFocused, focusedPanel, ...}, "agent":{kind, category: turn-complete | needs-permission | idle-reminder, pending, isSubagent}, "origin":{...}, "effects":{record, markUnread, reorderWorkspace, desktop, sound, command, paneFlash}}` on stdin and return a patch of `effects`. Global hooks run first, then project hooks with a trust prompt; a failing hook falls back to defaults (read, `docs/notifications.md` "Notification Hooks").
- **Feed**: a right-sidebar list of permission requests, plan approvals and multiple-choice questions, answerable inline or from the banner's buttons. The hook blocks on a semaphore keyed by request id for up to 120 s; the reply goes back through `feed.permission.reply` and friends; on timeout the agent falls back to its own prompt. Everything is appended to `~/.cmuxterm/workstream.jsonl`, with the last 2,000 items in memory (read, `docs/feed.md`). There is also a terminal Feed (`cmux feed tui`) built on OpenTUI through Bun.
- **Remote notifications** are treated as untrusted text: control characters stripped, title capped at 128 bytes, body 1 KiB, 5-burst then 1 per second per machine, duplicates within 5 s collapsed (read, `docs/notifications.md` "from cmux Cloud machines").

## 9. Control surface

- **CLI**: `cmux` with 219 command lines in its help across nine groups (start, agents, navigate, inspect, customize, automation, browser, remote, diagnostics) plus a tmux-compatibility set (`capture-pane`, `send-keys`-like `send`, `pipe-pane`, `wait-for`, `set-hook`, `display-message`) (measured, `cmux --help`, 273 lines; `grep -E "^    [a-z]" | wc -l` gives 219). Targets accept a UUID, a short ref like `surface:4`, or an index. Inside a pane `CMUX_SURFACE_ID` makes every command default to the caller.
- **For agents**: `cmux --skill` (also `cmux guide`) prints a 60-line Markdown guide: identify yourself, read the screen before sending input, keep the caller's focus, use `cmux browser` for in-app pages (measured). `cmux identify --json`, `cmux tree --all --json`, `cmux capabilities --json` are the discovery calls. The repo ships `skills/cmux` and `skills/cmux-browser` for end users (read). There is no MCP server; the CLI plus a skill is the whole agent interface.
- **tmux impersonation**: Claude agent teams expect tmux; cmux answers enough of tmux's CLI (`#{socket_path}`, `list-panes`) that teammates open as cmux splits (read, `CHANGELOG.md` 0.65.x line 216; issue #123).
- **Browser pane**: in Classic a WKWebView surface, driven through `cmux browser <subcommand>`: open, navigate, snapshot (accessibility-style tree with refs), click, type, fill, wait, eval, screenshot, cookies, storage, console, profiles, and a JS REPL. The command set is a port of vercel-labs `agent-browser` (read, `docs/agent-browser-port-spec.md`; measured, `cmux --help` Browser group). Gaps where WKWebView has no CDP equivalent are reported as `not_supported` (read, `PROJECTS.md` 2026-02-12). Uses: an agent checks its own web app beside its terminal, `cmux diff` renders a git diff in a browser split, `cmux markdown` opens a live-reloading viewer, `Cmd+L` turns the focused pane into a browser. cmux-next replaces WKWebView with a patched Chromium so agents get real CDP (read, `cmux-browser/README.md`).

## 10. Projects and sessions

- No project registry. A workspace is created from a folder (`cmux <path>`, Finder's "New cmux Workspace Here", `new-workspace --cwd`) and is named by its title; optional AI auto-naming summarises the transcript with the agent's own CLI in a no-tools mode and never overwrites a manual name (read, `docs/workspace-auto-naming.md`, `Info.plist` NSServices).
- Workspace groups and a project-level `.cmux/cmux.json` for hooks and commands (read, `docs/workspace-groups.md` title, `docs/notifications.md`).
- Session search: `cmux vault sessions|search|checkpoints|fork` and `cmux recover --query` over a local index of agent sessions, with checkpoints and forks of a session at a turn (measured, `cmux --help` Inspect group; read, `docs/agent-recovery.md`). I did not read the vault implementation.
- Profiles: browser profiles exist; agent launch profiles go through `agents.launchers` and "AI accounts" for their CodeRouter product (measured, `cmux --help`). No per-session agent profile.
- Throwaway handling: none found.

## 11. Looks

- Rendering of terminal text is all Ghostty Metal; the chrome is SwiftUI and AppKit, with their own Bonsplit library for split panes and tab bars (read, `vendor/bonsplit`, `PROJECTS.md`).
- The polish visible in `PROJECTS.md` is pixel-level: shortcut hint pills that appear after a deliberate Command-hold, fade timing tuned to 0.14 s, collision-aware hint lanes, a blur scrim under the traffic lights, debug windows with sliders for every offset (read, `PROJECTS.md` 2026-02-12 entries). Much of that came from many tiny agent commits.
- Two removals show where polish went wrong: an "agent turn rail" and a "restoring session" banner were dropped so agent text lines up with plain terminals, and a Jump to Bottom button was removed (read, `CHANGELOG.md` lines 94-95).
- A data-driven custom sidebar (`cmux sidebar templates|try|new`) and a SwiftUI "interpreter" surface let users and agents build sidebar panels (measured, `cmux --help`; read, doc titles `custom-sidebars.md`, `swiftui-interpreter-surface.md`).

## 12. Testing and tooling

- **Tests**: `cmuxTests` 1,333 files (XCTest), `cmuxUITests` 85 (XCUITest), `tests` 1,132 and `tests_v2` 146 (mostly Python driving the app over the socket), `cmuxCLITests` 44 (measured, `git ls-tree -r --name-only HEAD <dir> | wc -l`). UI tests run in VMs or on a fleet of rented Macs, "never locally (test host launches a cmux DEV app)" (read, tracking spec "Verification"). They test rendering by reading the presented IOSurface pixels (read, `docs/ghostty-fork.md`, `GhosttyMinimumContrastLayerBackgroundTests`) and by vsync-aligned screenshot timelines (read, `PROJECTS.md` 2026-02-10). A `ui-lab` renders SwiftUI views to PNG without building the app, and JSON "dogfood tours" drive a CI build and post screenshots and a GIF to the PR (read, `skills/cmux-testing/SKILL.md`).
- **CI**: 260 workflow files (measured, `ls .github/workflows | wc -l`), Blacksmith macOS runners, a private build fleet, a bot that files issues when the nightly is red or the CI token budget runs low (the most-commented issues are these bot reports, measured with `gh issue list`).
- **Release**: `release.yml` builds, signs with a Developer ID, submits to `xcrun notarytool submit --wait`, builds a styled DMG with `create-dmg` (a Node tool), signs the Sparkle appcast with an EdDSA key whose public half is injected into Info.plist, and checks that the Sparkle build number only grows (read, `.github/workflows/release.yml` 107-170, 353-367, 745-773). A separate workflow resumes stuck nightly notarisations.
- **Agents in development**: `AGENTS.md` (= `CLAUDE.md`, 111 lines) routes to 26 task skills under `skills/` (debugging, ghostty, keyboard shortcuts, testing, release, review). Rules worth noting: commit the failing regression test before the fix and record red and green; never touch the user's running cmux, use tagged dev builds; a PR merges when an independent review subagent passes it, "no person approves it" (read, `AGENTS.md` "CI, review and merge").

## 13. Lessons from its history

- **Native app to daemon.** The product started as "native terminal, app owns processes". Persistence was then bolted on through tmux and Zellij profiles, and the team built a full Rust multiplexer with a crash-surviving terminal host and is now moving the app's own logic into it (read, sections 3 and 6 sources; issue #66307, 2026-11-29). Users asked for this from the start: "Sessions are lost after app restart" (#2823, 18 comments), "first-class zellij integration for live process preservation across cmd+q" (#1663).
- **Heuristic status was removed.** Title matching and newest-transcript-by-mtime were used to find a pane's agent session and were deleted once the env-token, tty and process-tree path was shown to cover every launch (read, tracking spec). The sidebar's Running and Needs Input indicators are still called "flaky and unreliable" (#1027, open).
- **Main-thread stalls are the signature native bug.** "Control socket stalls 10-15 s: all 11 Swift cooperative-pool threads blocked" (#16404), "Workspace switching degrades to 2.5-4 s after ~1 day uptime" (#16325), "Many-pane workspace wedges the main thread in SwiftUI focus navigation" (#10311), "Main thread pinned at 100% in SwiftUI focus key-view-loop recursion" (#16393); the changelog's 0.65 fixes are full of "no longer on the main thread". Their tracking spec makes "no file I/O or JSON parsing on the main thread" a hard rule.
- **Memory blow-ups**: "RSS grows from 400MB to 8GB within minutes" (#4520), "70+ GB memory, bricks macOS" (#2871), "Severe memory leak leading to OOM" (#4529). Hibernation and a 16 GiB self-footprint safety valve exist because of this.
- **Native-only bug counts** (measured, `gh api search/issues` with `in:title`, human authors only, of 10,311 issues): focus 210, drag 152, blank 104, CJK or Japanese or Korean or Chinese 65, font 61, freeze 53, IME 37, clipboard 34, keyboard layout 10. Examples: "option+key shortcuts intercept printable characters on non-US layouts" (#1653), "Cmd+C / Cmd+V never reach a focused TUI: Edit-menu key equivalents consume them" (#11228), Zhuyin and Korean IME breakage (#3679, #7248), file drops opening a preview instead of pasting a path (#3435, #3615, #3647, #3639). None of these exist in a TUI that runs inside the user's terminal.
- **Fork upkeep**: every Ghostty pin carries notes on conflicts, checksums and which CI run built the xcframework (read, `docs/ghostty-fork.md`). Issue #16040: a single upstream Ghostty commit (OSC 133;A prompt line) stopped the dev app from opening its socket.
- **Release churn**: the Show HN thread noted "18 (!) releases in two days" (reported in round 1, landscape.md); 94 changelog versions in under two years (measured, `grep -c '^## ' CHANGELOG.md`).

## 14. What to borrow, what to avoid, open questions

**Borrow (ranked):**

1. **A per-terminal host process that owns the pty**, separate from the server, so a server crash or upgrade loses nothing. Study `cmux-tui/spec/terminal-host.md` and the `cmux-pty` crate. Our core spike should copy this shape: daemon + one tiny host per pane, re-adoption on restart.
2. **The binding rule and the one-record-per-pane state model**: env token, then tty, then process tree; one `AgentSession` with a version number; owned-process exit as the "ended" backstop. Study `docs/agent-session-tracking-spec.md`.
3. **Per-launch hook injection through a wrapper with a fast spool**: inject `--settings` only inside our panes, write the event to a spool file and return `{}` immediately, fall back to a direct socket call. Our version can be 50 lines, not 2,448. Study the output of `cmux hooks claude inject-settings`.
4. **The Feed's parked-hook pattern**: a `PermissionRequest` hook that waits up to about two minutes for a reply from our UI and otherwise returns nothing. Study `docs/feed.md`.
5. **Notification effects as data**: one effects record (record, unread, desktop, sound, flash) that a user hook can patch, with agent kind, category and subagent flag. Study `docs/notifications.md`.
6. **Attach = VT replay, then live bytes**, and **capability strings in `identify`** instead of version checks. Study `cmux-tui/docs/protocol.md`.
7. **Hibernation of idle off-screen agents** as the mechanism behind "active, paused, dormant", resuming by session id. Study `docs/agent-hooks.md`.
8. **Socket auth by process ancestry** (peer pid descends from our daemon) as the default, with tokens for reparented processes. Study `SocketClientAuthorization.swift`.
9. **`identify` plus a printed skill** (`cmux --skill`) as the agent interface before any MCP server.

**Avoid:**

- Building the native window first. cmux spent a year and about 640k lines of Swift to reach the conclusion that the daemon should own everything.
- Forking Ghostty unless a native window is actually built; and if it is, plan for the manual IO patch from day one.
- `--allow-dangerously-skip-permissions` on every launch, silent writes to other agents' config, analytics on by default (`sendAnonymousTelemetry` defaults to `true`, read `Packages/macOS/CmuxSettings/.../AppCatalogSection.swift` 179-183; PostHog DAU and hourly-active events plus Sentry).
- Sprawl: over 200 CLI commands, 19 agent integrations, cloud VMs, phone, billing, a Chromium fork. Claude and Codex are what is needed.
- An event-sourced SQLite journal for topology before there is a need; a JSON snapshot is enough for us.
- cmux's shell integration pushes about 20 `CMUX_*` variables into the default tmux server's global environment with `tmux set-environment -g` whenever a cmux shell starts outside tmux and a default server is running (read, `Resources/shell-integration/cmux-zsh-integration.zsh` 657-780). For anybody whose shells attach to tmux, that is a write into their real tmux server.

**Open questions for our ADRs:**

- Does upstream Ghostty now offer an embedder-fed IO mode for the app library, or would a native window force a fork? (not checked)
- Is a per-pane host process worth it on day one, or does the daemon own ptys first with the host split later? The crash test says the split is cheap at run time (11 MB per host).
- cmux treats OSC 7501 as secondary to hooks; round 1 chose 7501 as primary. Their reason is subagents, plan mode and questions, which hooks name and 7501 does not. Our design should say which source wins when they disagree.

## 15. Not done / could not read

- Did not launch the cmux app on the screen, so the Feed, rings, browser pane and theme pickup were read, not seen.
- Did not build anything from source or count every package in `Packages/` (sparse checkout of 15 of about 60 macOS packages).
- Did not read the vault and recover implementation, the iOS app, the Go remote daemon, or the cmux-next Swift frontend code.
- Did not run cmux-tui's attach to see the VT replay on reattach, or kill a terminal host to see how the server reports it.
- Did not check upstream Ghostty for a manual IO mode.
- Issue counts are title keyword searches and overlap; they show bug classes, not exact totals.
- The `cmux-tui server stop` I ran may also have ended the test terminal; I then killed the remaining processes I had started and removed the socket, and `pgrep -fl cmux-tui` showed nothing.

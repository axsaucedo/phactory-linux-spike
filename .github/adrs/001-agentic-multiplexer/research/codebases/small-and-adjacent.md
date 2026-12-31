# Small and adjacent tools: Boo, zmx, tty7, Kenn's session tools, agent-deck, workmux, kwt and Ghosthub, T3 Code

Written 2026-12-20. Seven tracks in one page, each in the short form of the codebase template. All sources were cloned shallow into `tmp/clones` (git depth 200, so first-commit dates are not reliable) and read locally, except agent-deck and T3 Code, whose clones kept failing on the network, so those were read through `gh api` file by file. Grades: **measured** (a command I ran), **read** (I opened the file or page), **reported** (someone else's summary).

## Summary

1. **The smallest credible daemon is about 3.5k lines of Zig, and it is already built twice.** Boo's daemon-side code (daemon, window, protocol, pty, alt-screen filter, socket paths, process-tree kill) is 3,494 lines (measured, `wc -l`). zmx's equivalent is 3,801 lines. Both are one process per session, one Unix socket per session, a `poll(2)` loop, and Ghostty's terminal library fed in parallel so a reattach can be redrawn from state. Neither composes panes.
2. **Both use the same attach trick.** While a client is attached, bytes pass straight through to the real terminal. The emulator only watches. On attach, the daemon serialises the emulator state and sends that as one burst, then tells the foreground program to redraw (zmx sends `SIGWINCH` to the foreground process group, explicitly for Claude Code and Ink-style apps). That is the design to copy.
3. **Cross-harness session records are solved two ways, and the small way is enough.** Kenn's agentsview is a 1.39M-line Go monolith (measured, cloc, tests included) with a roughly 100-column `sessions` table; agent-deck's Recall and tty7's history reader do the same job in far less by reading each agent's own files and keeping only a few fields. Our round-1 sessions spike (one SQLite file, FTS5, 4.7 ms searches) is closer to the small ones. What agentsview adds that we should copy is its written vocabulary and its noise rules (automated, subagent, interactive).
4. **tty7 has the best project grouping, and its source is public.** Groups are derived from the pane's working directory every time the sidebar is drawn; a linked worktree resolves to its main repo through git's `commondir`; the user can pin a group to a folder to override. Nothing is stored for derived groups except whether they are folded. This is almost exactly our proposed rule, so we can copy it.
5. **T3 Code has the best throwaway-and-promote design, and it is simple.** A scratch thread gets its own folder under one managed scratch root. Promotion creates a project at that same folder and re-points the thread. Nothing moves on disk. Deleting a scratch thread leaves the folder. A separate, off-by-default cleanup rule removes inactive scratch folders and refuses if they contain a Git repo or a scheduled task.
6. **Nobody implements OSC 7577 in these tools.** I grepped every clone: no hit in Boo, zmx, tty7, kwt, Ghosthub, workmux, agentsview. tty7, kwt, workmux and Ghosthub resume by learning the agent's session id from hooks and typing or running `claude --resume <id>`. The only 7577 spec I could find is Rex's page; the sequence is written out in section (e).
7. **Hook-based resume has a recurring shape:** per-pane record of (session id, launch flags, working directory), restored after a reboot with the original flags replayed and a fresh-start fallback (`resume || start`). tty7 and kwt both do this; kwt strips one-time flags (`--fork-session`, `--session-id`, `-c`) before replaying.
8. **What hurt them:** input pass-through (agent-deck's top bugs), identity tied to something that changes (kwt: branch renames), two servers racing for one socket (tty7: fixed by a kernel file lock taken before either endpoint), a daemon writing to a slow client (Boo: a blocking write froze `boo ui`, fixed with per-connection queues and a drop cap).
9. **Over-engineering warning signs:** agentsview (embeddings, ClickHouse and Postgres sync, cost analytics, quality scoring, 128 provider files), tty7 (294k lines of Rust with an editor, SFTP, mobile app and updater), agent-deck's tmux package (3 MB of Go for status detection by screen patterns).

## Size table (measured with `cloc` unless noted)

| Tool | Language | Code lines | Notes |
|---|---|---|---|
| Boo v0.6.4 | Zig | 10,540 (src 8.9k incl. unit tests, `test/integration.zig` 3.1k) | `src/ui.zig` alone is 4,535; daemon side 3,494 (wc); MIT; 83 commits, last 2026-07-05; 80 of 83 by one person, no agent trailers |
| zmx v1.0.2 | Zig | 7,539 | daemon side 3,801 (wc); client 905; MIT; last commit 2026-12-14; 2,344 stars (reported by `gh api`); no agent trailers; its `AGENTS.md` tells agents to act as a tutor and never edit files |
| tty7 | Rust | 293,726 (all files); crates 105k; `src/` 180k | Apache-2.0, public; 242 commits in the shallow clone; about 100 of those carry a `Co-authored-by: Claude Opus 5.5` trailer |
| agentsview | Go | 1,387,029 Go + 134k TypeScript + 50k Svelte | MIT; 200+ commits since 2026-11-01 alone; trailers from Claude, Codex and Antigravity |
| kwt | Go | 152,401 | Apache-2.0; 43 stars; agent trailers on 28 commits |
| Ghosthub | Swift 230,776 + Rust 155,189 | Apache-2.0 | source is public in `kenn-io/ghosthub` |
| workmux | Rust | 119,393 (src: multiplexer 14k, command 53k, state 4.6k, agent_setup 5.7k) | MIT; 3,130 stars; almost all commits by one person |
| agent-deck | Go | about 14 MB of Go source in the tree, no line count (clone failed; sizes read from the git tree API) | MIT; 1,427 stars (landscape); `internal/tmux` is about 3 MB, `internal/recall` about 1 MB |
| T3 Code | TypeScript (Effect) | 1,761,144 in `apps/server`, `apps/web` and `packages` (measured, cloc, tests included; the clone finished only after I had read the files through the API) | MIT; created 2026-02-08, pushed today |

Runtime check (measured, release binaries, my own scratch dirs, all stopped and removed afterwards): Boo's release binary is 1.56 MB; its per-session daemon used about 4.7 MB resident after printing 30,000 lines into the session. zmx's release binary is 2.7 MB.

---

## 1. Boo (coder/boo)

**What it is.** A GNU screen style session keeper: `boo new work -d -- make`, `boo attach`, `boo ui` for a sidebar of sessions. One session is one terminal, no splits (read, README caveats). It exists so scripts and agents can `send`, `peek` the rendered screen and `wait --idle` on a headless session (read, README "Automation").

**Shape (measured).** Zig 0.15.2, one dependency (Ghostty pinned by commit hash in `build.zig.zon`). Files and sizes (`wc -l src/*.zig`): `daemon.zig` 995, `window.zig` 748, `protocol.zig` 299, `pty.zig` 153, `altscreen.zig` 275, `reap.zig` 421, `paths.zig` 250, `client.zig` 632, `keys.zig` 750, `ui.zig` 4,535, `main.zig` 1,140. Releases come very often (v0.5.11 to v0.6.4 in about four weeks, each a `chore: release` commit).

**Architecture (read, `src/daemon.zig:1-13`, README "Architecture").** Each session is its own daemon process, forked on creation, listening on its own socket in `$BOO_DIR`, else `$XDG_RUNTIME_DIR/boo`, else `/tmp/boo-<uid>` (`src/paths.zig`). Single-threaded `poll(2)` loop. One attached client at a time (attaching steals); any number of short control connections. A "window" is the child process on a pty plus a libghostty `Terminal` fed with every byte of output (`src/window.zig:1-4`). Renaming a session renames the socket file and established connections survive (`daemon.zig:607-610`).

**Protocol (read, `src/protocol.zig:1-60`).** Frame is `type:u8 | len:u32 le | payload`, payload cap 1 MiB. Client to daemon: attach, input, resize, detach, command, ui, bg_color. Daemon to client: output, detached, exit, ok, err, screen. New message types are designed so an old daemon ignores them (`ui` and `bg_color` comments say so). There is no version field; compatibility is "unknown types are ignored".

**Replay on attach (read, `src/window.zig:324-414`, `daemon.zig:837-849`).** `repaint()` runs libghostty's `TerminalFormatter` over the visible screen only (no scrollback), emitting styles, cursor, scrolling region, tab stops, keyboard modes and the window title, after a "sanitize" prefix. It strips alt-screen toggles (modes 47, 1047, 1049) with `altscreen.Filter` because the client sits inside the user terminal's own alternate screen, then sends a `screen` message saying "alt" or "primary". Scrollback is replayed only to `boo ui` clients (`historyReplay`), by writing the history rows and then scrolling a full screen of blank lines so they land in the viewer's scrollback. A plain attach is raw passthrough and gets no history (README caveat; open issue #103 "Scrollback in attach mode").

**Queries while detached (read, README).** libghostty's stream handler answers DSR, DA and XTWINOPS while no client is attached, so TUIs do not hang unattended; while attached the real terminal answers, to avoid double replies. A `bg_color` message tells the daemon the client terminal's background, so OSC 11 and the colour-scheme report can be answered inside the session (`protocol.zig:36-45`, fix for issue #91).

**What it deliberately does not do (read, README caveats).** No splits or tabs, one attached client, fixed `C-a` prefix (issue #102 complains), `TERM=xterm-256color` forced, no config file, no status or agent awareness. It does record attention primitives: `boo ls --json` printed `idle_ms`, `unread` (output while detached), `bell_idle_ms` (a bell while detached, "your turn") and `title` (measured, my run).

**Agent control surface (read and measured).** `boo send --text ... --enter`, `--key Enter,C-c,Up`, `boo peek [--scrollback] [--json]`, `boo wait --text|--idle --timeout`, exit codes 3 (no such session) and 4 (timeout). I ran new, send, wait --idle, peek, ls --json, kill against the release binary with `BOO_DIR` pointing at a scratch directory: everything worked, `peek` returned the rendered screen after 30,000 lines of output, and `kill` removed the socket.

**Lessons from history (read, `git log`, closed issues).**
- A blocking write to a slow client froze the session and every other client (fix `aa2edb8`, v0.6.1). The daemon now queues output per connection, flushes on POLLOUT, and drops a client that falls too far behind (`daemon.zig:42-50`, `Conn.send`).
- `boo kill` left grandchildren alive; v0.6.4 snapshots the whole descendant tree first, SIGHUPs the group, SIGTERMs by pid, waits, SIGKILLs, and guards each signal with the process start time against pid reuse (`src/reap.zig:1-25`).
- libghostty logs leaked into the rendered view (issue #64) and the UI froze with helix or neovim (#85). Most fixes are about pass-through correctness, not features.
- `XDG_RUNTIME_DIR` pointing at a non-existent `/run/user/<uid>` on macOS (common in shared dotfiles) broke socket creation; the fix falls back to `/tmp/boo-<uid>` (`paths.zig` comment).
- Zig 0.16 breaks the build (issue #62). Pinning an embedded emulator by commit hash and a compiler that moves is a recurring cost.

**Borrow.** The framing and message set (`protocol.zig`); the per-connection queue with a drop cap; the process-tree kill with start-time guard (`reap.zig`); `repaint()` with alt-screen filtering as the model for our reattach; `peek --json`, `wait --idle` and the `unread` plus bell flags as the primitive for the attention model; the "unknown message types are ignored" rule. **Avoid.** One daemon per session if we want tabs and panes under one roof (see synthesis a); `boo ui` as a client-side compositor of 4.5k lines (it exists because there are no panes in the daemon).

---

## 2. zmx (neurosnap/zmx)

**What it is.** Session persistence with no multiplexing: attach, detach, scrollback restore, and "this project does NOT provide windows, tabs, or splits" (read, README). Same trick as Boo with a different emphasis: it is closer to `abduco` plus Ghostty, and it leaves everything else to the terminal and the window manager.

**Shape (measured).** Zig 0.17 (needs a newer compiler than Boo), 7,539 code lines. Daemon-side: `loop.zig` 1,762, `ipc.zig` 407, `terminal.zig` 1,049 (the Ghostty serialiser), `daemonize.zig` 249, `socket.zig` 244, `signal.zig` 90 = 3,801 lines. Client 905, `main.zig` 1,372, `util.zig` 1,278, `posix.zig` 1,316 (portability), `completions.zig` 545. Ten `bats` shell test files (`test/*.bats`: reattach, kill/run race, switch, labels, cwd, term). Single author in practice (108 of the commits in the clone), no agent trailers; its `AGENTS.md` makes agents act as tutors (read).

**Architecture (read, `docs/posts/architecture.md`).** One daemon and one Unix socket per session ("Abduco inspired the idea of one daemon per session"), `poll(2)` loops on both sides, Ghostty's `libghostty-vt` "doesn't sit in the middle of an active terminal session, it simply receives all the same data the client receives". Multiple clients can attach to one session, with a "leader" client that decides the pty size (`loop.zig:1032-1100`, `setLeader`); keyboard-protocol replies and terminal queries are filtered out when electing a leader (changelog v1.0.0, `terminal.zig:33 isUserInput`).

**Protocol (read, `src/ipc.zig:1-60`).** An 8-byte header `{tag:u8, protocol_version:u8, reserved:u16, len:u32}` as a C `extern struct`, 24 tags (`Input, Output, Resize, Detach, DetachAll, Kill, Info, Init, History, Run, Ack, Switch, Write, TaskComplete, LabelGet/Set/Clear/Data, Send, EnvGet/Set/Data, Capture, Tail`). The tag enum is non-exhaustive on purpose and a `comptime` check fails the build if someone makes it exhaustive, so an old daemon answers `Unsupported` instead of crashing. v1.0.0 froze the ABI: client and daemon must be the same version. Compare Boo: Boo has no version byte, zmx has one and also made it a hard contract.

**Replay on attach (read, `loop.zig:1032-1100`, `terminal.zig:132-264`).** On `Init` the daemon resizes its emulator to the leader's size before serialising (so the snapshot is wrapped at the width the client will draw), sends `serializeTerminalState` as one `Output` message, then sets the pty size, then, if the program has produced output, sends `SIGWINCH` to the foreground process group ("incremental renderers (Ink, Claude Code, etc.) know to repaint"; if the size is unchanged the kernel would suppress the signal, so it is sent explicitly). The serialiser restores colour overrides, cursor style, cwd (OSC 7) and title (OSC 2), and it deliberately leaves out DECSET 2026 (synchronized output) because replaying it made new clients wait on a timeout (`terminal.zig:132-150`). The "Staged" changelog entry keeps soft-wrapped lines wrapped so they reflow on a resize.

**Control surface (read, changelog).** `zmx attach|run|send|write|history|tail|list|kill`, labels (`zmx set s k=v`, `zmx get`), `print-env`, `run` prints `ZMX_TASK_COMPLETED:<id>:<exit>` markers so a script can wait for a command. History formats: plain or `--vt`, `--screen`, `--scrollback N`. It is also a Zig package (`examples/run_and_wait.zig`). I ran the release (v1.0.2) with `ZMX_DIR` in a scratch dir: `zmx run s1 ...` auto-creates the session and ran `bash` regardless of `$SHELL`; `zmx create` exists only in the unreleased "Staged" changelog; `zmx list` and `kill` worked; I removed everything afterwards.

**What it gains by not composing panes (read, the author's post https://bower.sh/you-might-not-need-tmux, fetched).** Native terminal scrollback and selection, no second layer that must learn every modern terminal feature (the author names the kitty graphics and keyboard protocols that tmux blocks), and a maintainable size ("programs that a single person can maintain"). It concedes that window management over SSH remains open and that its own workflow needed adjusting. For us: the pass-through argument is real for Claude Code, where every composed layer is a place for shift-enter, paste or image bugs; but we want tabs, a sidebar and a roll-up, so we must compose something. The lesson is to compose as little as possible: keep the pane contents pass-through and draw only the chrome.

**Community use (read, `docs/posts/community.md`).** "ClaudeTTY" (a native macOS terminal where every tab is a zmx session, so quitting or updating the app leaves them running), `zmx-picker` (an fzf picker and project launcher), `zsm` (a TUI manager). The ecosystem confirms the layering we want: daemon below, any UI above.

**Lessons from history (read, CHANGELOG).** Fixes cluster around attach/detach: stray bytes after a detach key, client SIGHUP not restoring the terminal, a switching client carrying its labels and command to the new session, OSC 133 marks being rewritten (duplicate prompts after a resize), `zmx write` racing canonical mode, "subscribe clients to output before broadcasting". Each is a one-line lesson for our oracle test list.

**Borrow.** The header with a version byte and the build-time rule that the tag enum stays non-exhaustive; resize-before-serialise and SIGWINCH-after-snapshot; the leader-client rule for multiple viewers; `ZMX_TASK_COMPLETED` markers; labels as free key=value metadata on a session. **Avoid.** Requiring identical client and daemon versions without a handover story: tty7 solved that (see section 3).

---

## 3. tty7 (l0ng-ai/tty7)

**Source is public** (Apache-2.0, `gh api` says visibility public, 1,614 stars). The app bundle in the landscape worktree is therefore not needed; for the record it holds a 103.6 MB GUI binary (`tty7-app`), an 8.4 MB server and CLI binary (`tty7`) and a 0.55 MB updater (measured, `ls -la`), matching its README footnote of 105 MB plus 11 MB. I did not launch it.

**What it is.** A native terminal (Zed's GPUI, Rust, `alacritty_terminal` in the client) whose "background server owns your shells and panes, not the window" (read, README). Left sidebar of tabs grouped by repository, split panes, a Search Everywhere with a Sessions tab, agent hooks for 23 agents, remote machines, SSH, a code panel, and a phone app. It is the only product that does repo grouping and past-session search together.

**Shape (measured).** 293,726 lines of Rust: `crates/tty7-core` 87k, `tty7-cli` 9.7k, `tty7-gateway` 4k, `tty7-server` 3.4k, the GUI in `src/` 180k. Daemon code alone is 33.6k lines (`crates/tty7-core/src/daemon`). Agent trailers show about 100 commits co-authored with Claude, so it is largely agent-written. It is a good model of how big this can get when scope is not held: it also has an editor, a diff viewer, SFTP and a mobile client.

**Project grouping (read, `crates/tty7-core/src/core/group_key.rs`, 741 lines, and `core/git/mod.rs:156-175`).**
- Two kinds of group: **pinned** (stored, with an id, a user order, optional name, optional folder) and **auto** (never stored except whether folded).
- An auto group key is `Repo(path)` or `SshHost(user@host)`, "worked out from the tab's cwd every time the sidebar is drawn, so a tab that `cd`s into another repository walks into another group on its own, and a group whose last tab leaves simply stops existing" (`group_key.rs:1-20`).
- Worktrees: `repo_home()` compares `git rev-parse --git-dir` with `--git-common-dir`. If they differ it is a linked worktree and the home is the parent of the common dir (when that dir is named `.git`). A submodule resolves to itself, so it gets its own group. So "worktrees are rows under their repo" is a ten-line function on git's own answer.
- A pinned group may name a folder; a tab that enters the folder joins it, deepest folder wins, a tab dragged out stays out until it leaves and re-enters (`EntryWatch`, tests at `group_key.rs:467-640`). 
- Names are disambiguated only on collision (`group_names`).
- Sidebar docs (read, `docs/window/sidebar.mdx`): "The sidebar groups tabs by repository automatically. Pin what you want to keep." Everything else collects under "Ungrouped".

**Past sessions and Search Everywhere (read, `src/ui/search/mod.rs`, `sources.rs:84-140,435-460`, `crates/tty7-core/src/core/agent_history.rs`).**
- Tabs: All, Files, Actions, Terminals, Sessions, Hosts. Sessions: past agent sessions, the ones that ran in the focused tab's directory first, then newest first, Enter resumes. On an empty All tab, the last three sessions that ran in this directory show first.
- There is **no index**. `agent_history.rs` reads the agents' own files on demand: only the first 64 KB and last 128 KB of each file (head has where it ran and the first prompt, tail has the title the agent last gave it), caches by path, size and mtime, caps the list at 500, newest first. Fields kept: agent, id, cwd, title, branch, updated (`PastSession`, lines 38-50). It reads 14 agents' stores, including OpenCode's SQLite files. Titles are the first prompt (120 chars). Search is fuzzy over that title, not full text.
- A past session leads the All list "only when it is plainly the better answer" (a bias constant `SESSION_SECTION_BIAS` so a two-word guess does not bury commands, `sources.rs:244-258`).
- Reading: this is the cheap design. Our round-1 spike shows full-text across all sessions costs one SQLite file and 15 s to build; tty7 shows the title-only version works with no state at all.

**Resume (read, `core/cli_agent.rs:207-380`, `docs/agents/sessions.mdx`).** The session id comes from the agent's hooks (installed per agent from Settings, written into that agent's own config directory, with an Install/Update/Uninstall state). On restore the pane **types** `claude <original flags> --resume <id>`, with `|| <fresh start under that id>` appended when the shell supports `||`; the comment explains the failure case where Claude refuses a fresh start under an id that now has a conversation. Fork is `claude --resume <id> --fork-session`, `codex fork <id>`, and so on, per agent, and the docs warn that a fork duplicates the transcript on disk. `restore_agent_sessions: false` turns resume off. **No OSC 7577 anywhere in the source** (grep over the whole clone, zero hits).

**How the server keeps shells alive (read).**
- One server per config dir, chosen by an advisory file lock taken before either endpoint is created (`daemon/singleton.rs:1-25`). The comment documents the bug it fixes: a failed connect was taken as proof the server was dead, a second server unlinked the first's socket and the window "quietly rebuilt every session".
- A per-pane **replay ring** of raw pty output, 8 MiB (`daemon/pane.rs:654 RING_CAP`), replayed to a reattaching client, which runs its own emulator. This differs from Boo and zmx, where the daemon holds an emulator and sends a serialised screen. Cost: 8 MiB of raw bytes per pane and replaying them; gain: the daemon needs no emulator.
- Optional periodic **snapshots** of the ring to disk (capped at a screen or two, removed when the pane is closed or no workspace refers to it) so a crash or reboot still shows what was on screen; their own comment argues it cannot be opt-in because "the moment anyone learns they wanted this is the moment a daemon has already died" (`daemon/scrollback.rs:1-40`). The processes cannot be saved; only the picture.
- **Upgrading the daemon without killing shells**: `execve` replaces the image and keeps the pid, children and pty descriptors; state is written to an unlinked temp file and passed by fd number; SSH panes are hung up first (`daemon/handoff.rs:1-40`).
- Layout is `machine.json` written whole with several earlier generations kept beside it (`core/machine.rs`).
- Wire protocol: u32 length, one-byte kind, payload; `PROTOCOL_VERSION = 6` with named features (`FEATURE_RESIZE_ECHO` and others) so a new client can run against an old daemon (`daemon/protocol.rs:1-25`).

**Agent awareness (read, `core/agent_hooks.rs:1-60`).** The hook command runs inside the pane, reads the environment variable `TTY7_PANE`, and reports to the daemon **over its socket**; only if that fails does it write an escape sequence to the controlling tty, because "a tty write is not atomic" and the agent's own output can land inside the sequence and print the rest as text. This is the pane-binding rule: an id injected into the environment of the pane's process, not matching by title or cwd. `tty7 agents --json` carries what a waiting agent asks (questions with options, or the tool and command) under an id that changes per prompt; `tty7 wait %pane --until waiting,done --changed --timeout` is the agent-driving primitive (read, `docs/agents/orchestration.mdx`).

**Lessons from history.** The CHANGELOG is long and detailed. Recurring classes: path spelling across machines and OSes (`path_spelling.rs`), Windows ConPTY, remote panes that cannot fork, and hook install drift ("Outdated" state when a newer hook ships).

**Borrow (ranked).** (1) `group_key.rs` as the grouping spec: auto key from cwd via git common dir, pinned override, fold state only. (2) The head and tail read in `agent_history.rs` with a (path, size, mtime) cache, as the cheap tier of our index. (3) Hooks that report over the daemon socket keyed by a pane id env var, tty as fallback. (4) The `resume || fresh` restore line and the launch-flag replay. (5) The singleton file lock before endpoints. (6) The search bias rule for sessions in the All list. **Avoid.** 290k lines; a raw 8 MiB ring per pane if we use Ghostty (the serialiser is smaller and exact); a hook installer that edits 23 agents' configs (we want per-launch injection, see round 1).

---

## 4. Kenn's session tools (agentsview, kwt, Ghosthub)

Prior page: `research-wiki/.../entities/kenn-software.md` (read). Not repeated: what the tools are and who built them.

### agentsview (kenn-io/agentsview, MIT, Go)

**Shape (measured).** 1,387,029 lines of Go including tests, plus 134k TypeScript and 50k Svelte for the UI. Non-test line counts: `internal/parser` 141,501, `internal/db` 134,610, `internal/sync` 54,649, `internal/server` 25,011, `internal/recall` 5,138. 128 provider files in `internal/parser` covering about 50 agents (listing `*_provider.go`). More than 200 commits since 2026-11-01 (measured), the top authors have agent co-author trailers. Open issues are numbered above 4,100 since February.

**One schema from many harnesses (read).** Each agent has a `Provider` (`internal/parser/provider.go:144`): `Discover`, `WatchPlan`, `SourcesForChangedPath`, `FindSource`, `Fingerprint`, `Parse`, `ParseIncremental`, plus a declarative `Capabilities` struct that says what the format can represent. A parse produces a normalised outcome (session row, messages, tool calls). `sessions` has roughly 100 columns (`internal/db/schema.sql:2-120`): project, machine, agent, entrypoint, `session_kind`, first_message, `cwd`, `git_branch`, `pr_links`, `parent_session_id`, `relationship_type`, `is_automated`, source file path, size, mtime, inode, hash, `deleted_at`, `source_missing_at`, then token counts, health scores, friction and secret-leak counters. Messages go in a second table with FTS5 (`messages_fts`, `porter unicode61`, triggers keep it in step, `db.go:935-950`), with a separate CJK index. A user prompt is indexed as typed dialogue, other rows as the full rendered transcript.

**What is worth copying from the schema.** The few columns that matter to us: id, agent, project, cwd, git branch, first message, started/ended, message counts, file path with size and mtime and hash, parent id and relationship, automated flag, and `source_missing_at` (a missing source file "must not hide or trash the archived session", so Claude's 30-day cleanup does not erase the record). Everything about tokens, cost, quality and secrets is outside our scope.

**Noise rules (read, `docs/activity.md:60-115`).** A session is *Interactive*, *Subagent* or *Automated*. Subagent includes native child sessions and parentless `claude -p`, `codex exec` and Grok headless runs; a human origin wins over conflicting markers; Claude Code `sdk-cli` workers qualify when the first prompt records `turnOrigin=sdk`. Automated is "parentless headless runs whose prompts match built-in or user `[automated]` patterns" or sessions tagged `roborev`; prompt matching needs one or fewer real user messages. The default lists hide Subagents from pickers. This is the same conclusion as our round-1 finding that most sessions are machine-made, with a much more detailed rule set; our rule can start from "parentless and one real user message".

**Project concept (read, `CONTEXT.md`).** Precedence: session assignment, then project mapping rule (longest folder-prefix wins), then inferred classification. "A project correction never moves a directory on disk." Same principle as ours (never move folders to organise them). Observed folder identity is archive, machine and normalised path, so a renamed path is a different folder.

**Index freshness and retention (read).** A watcher (`fsevents`, `sessionwatch`) plus a stat-only freshness pre-check per provider (`UnchangedResultMTime` or `MTimeAndHash`), incremental parse by appended bytes. Delete is a soft trash (`deleted_at`); `agentsview session prune` takes filters (`--project`, `--before`, `--max-messages`, `--first-message`, `--agent`), `--dry-run`, `--yes`, removes parents together with descendants and keeps a parent whose descendant fails the filter (`docs/commands.md:1058-1100`). "No files are pruned automatically." Retention of the archive beats the source: it keeps tool output after Claude Code deletes it (changelog).

**UI.** Svelte web app and desktop wrapper, with MCP server and CLI. Not a model for a terminal tool except for its filters (agent, project, branch, automation, outcome).

**What it learned (changelog and issues, read).** The issue list is mostly about parser edge cases per agent and search speed (regex alternatives, JSON-encoded tool args). Embedding builds "can take hours" (landscape). The lesson is the cost of going deep: every new agent format is a new provider, and every provider is a new class of bug.

**Borrow.** The `Provider` interface shape (discover, fingerprint, parse), the noise vocabulary, soft delete plus dry-run prune with the parent-keeps-ancestors rule, `source_missing_at`, "project correction never moves folders". **Avoid.** Embeddings, remote sync (Postgres, ClickHouse, S3), usage and cost tables, quality scoring, `recall` extraction. The whole 1.4M lines exist to answer questions we are not asking.

### kwt (kenn-io/kwt, Apache-2.0, Go)

**Shape (measured).** 152,401 lines of Go. Non-test: `internal/cmd` 19.4k, `daemon` 5.6k, `tmux` 5.2k, `ssh` 4.6k, `tmuxrestore` 4.3k, `tui` 4.1k, `lifecycle` 3.2k, `agentstate` about 2k (cloc).

**Reboot-safe restore (read, `internal/tmuxrestore/`).** kwt reimplements tmux-resurrect and adds agent resume. A snapshot stores per window the pane geometry (left, top, width, height, index, which is active), the directory, and a `Resume` record per pane (`snapshot.go:13-40`). Hooks keep each pane's resume record current and save the snapshot afterwards, rate-limited to once every 5 s unless the pane's record changed (`hook.go:13-25`). Restore rebuilds the layout and runs `claude ... --resume <id>`; `argv.go` and its tests show the flag policy: model and tool lists kept, one-time actions (`--session-id`, `--fork-session`, `-c`, `-r`) dropped, unknown flags dropped and reported by name only, a recorded permission mode replacing `--dangerously-skip-permissions` while keeping bypass reachable (`argv_test.go`). `conversation.go` looks for the conversation by id in every place the agent keeps them, because "agents move and compress transcripts, so a missing path alone proves nothing"; absent means "found none", unknown means "restore still resumes". It also records whether a turn was cut short by the crash (`Activity`), so `--continue` can nudge an interrupted agent.

**How the hub sits over tmux.** kwt does not edit `~/.tmux.conf`. It runs its own tmux server on a named socket (`tmux -L kwt`, `internal/tmux/tmux.go:712`) and sets per-session options (`default-command`, a workspace path and identity, `update-environment`, `internal/tmux/bootstrap.go:309-379`). Hooks installed by `kwt agent-hook install [--agent X] [--dry-run] [--replace]` edit the agents' config (preview first, uninstall supported). Status goes to tmux as the user option `@kwt_agent = "<state> <unix-seconds> <agent>"`, discovered with `list-panes -a -f '#{@kwt_agent}'`; on Rex and Herdr panes it emits OSC 7501 with `id=kwt` straight to the pane tty (`internal/agentstate/rex.go`, read). A small HTTP daemon (huma over `net/http`) is on demand and serves SSH leases and discovery.

**Lesson from issues (landscape, measured there).** Identity tied to a branch name breaks when the branch is renamed (#148, #109). Our session identity must be an id we mint, not a path or a branch.

### Ghosthub (kenn-io/ghosthub, Apache-2.0)

**Shape (measured).** Swift 230,776 lines (macOS app embedding libghostty), Rust 155,189 (a Windows and Linux port on GPUI plus a loopback web UI). Docs in `docs/architecture.md` are the product source of truth and name every state machine.

**How it sits over multiplexers (read, `docs/architecture.md`, `docs/terminal-sessions.md:655-720`).** Host is the only top-level group. It discovers tmux sessions, Herdr, Rex and Zellij sessions and T3 threads, attaches with `tmux new-session -A -E -s <name>`, and draws the pane with libghostty. Status priority is Approval, then Input, then unseen Done, then Working; Done clears only after the key window has a live view of that session; acknowledgements are stored as exact nanosecond timestamps in a bounded map (512 entries per backend). Saved sessions come from `kwt session snapshot --json` and show as dimmed rows; clicking restores via `kwt session restore`, with an optional "continue interrupted agents" setting off by default. It writes nothing into the user's tmux config; it installs agent hooks per host through kwt, behind a welcome sheet.

**Borrow.** The status priority order and the "Done clears only when seen in a live view" rule; dimmed "saved" rows for things that can be restored. **Avoid.** Being a second UI over four backends: most of its 380k lines are the cost of neutrality.

---

## 5. agent-deck (asheshgoplani/agent-deck, MIT, Go)

Read through `gh api` file by file (the clone kept failing); sizes are from the git tree API in bytes, not lines.

**What it is.** A TUI over tmux where each agent is a session in a group; status from hooks with a screen-pattern fallback; a waiting queue in the tmux status bar; `G` opens Recall. 1,427 stars (landscape). Source tree sizes (bytes): `internal/session` 15.1 MB, `internal/ui` 7.5 MB, `internal/tmux` 3.2 MB, `internal/web` 2.8 MB, `internal/recall` 1.0 MB, `internal/ctxinspect` 0.8 MB. The tmux layer alone has `tmux.go` 113 KB, `pipemanager.go` 108 KB, `tmux_status.go` 73 KB, `detector.go` 53 KB, `patterns.go` 31 KB. This is what "manage agents on top of tmux" costs: status by reading the pane, and a lot of it.

**Recall (read: `internal/recall/ingest/ingest.go:1-60`, `query/query.go:1-50`, `paths.go`, `classify/rules.json`).**
- One machine-global SQLite file `recall.db` (profile is a **column**, not a directory, so one backfill covers every profile; `paths.go:11-20`). A single writer, `ingest`, "never parses a transcript itself": readers hand it decoded events. A source ledger and resume cursors mean only appended bytes are re-read; each file has a prefix and tail signature (4 KB) to detect rewrites.
- **No daemon needed to stay fresh.** Before a search runs, an *interactive sweep* runs with a budget of 150 ms and 32 MiB (`InteractiveDeadline`, `InteractiveBytes`); the rest is deferred to a background sweep guarded by a lock file (`sweep.lock`) and a hook-appended `queue.jsonl`. That is the same conclusion as round 1 (180 ms rescan, no watcher), with an explicit time budget.
- Search: FTS5 candidate set (ceiling 5,000) then ranking in SQL, filters for harness, profile, project (exact cwd), since, deck id, hints (key=value) and tags, and `IncludeSidechains` off by default (subagent transcripts hidden). Hints and tags typed by the user live in the per-profile `state.db` and are attached read-only, so an annotation "typed a second ago is immediately searchable".
- Rules for noise are a JSON file shared by Go and a Python script, with a test that fails if the two copies differ: noise record types, heartbeat prefixes, meta prefixes such as `<system-reminder>`, an interrupt marker, `session_kind` thresholds (a heartbeat share of 0.3 with at least 3 heartbeats marks a session as a heartbeat-driven one).
- Cards: each conversation gets a short card (preview of 200 characters from the first prompt), classified; there is also an MCP server and a `recall timeline` and `rows` command family.

**The tmux 3.4 warning (read and measured).** `internal/tmux/version_warning.go` prints on macOS only, once, when `tmux -V` is at or below 3.6a: "your tmux has an unfixed control-mode NULL deref (tmux #4980) that can crash the server. We apply a SIGTERM+grace mitigation in v1.7.68+...". The trigger is `CONTROL_SHOULD_NOTIFY_CLIENT` in control mode; the code names fix commits that landed on tmux master after 3.6a and were not yet tagged. It only matters to tools that attach with `tmux -C` (agent-deck keeps a `ControlPipe` per session to get `%output` events with no subprocess per call, `controlpipe.go:1-40`). 3.4 is in the affected range, but only a tool using control mode triggers it. For us: do not build on tmux control mode; this is a concrete reason (a crash that kills every session) beyond the input-bug reasons already in round 1. Silence switch: `AGENTDECK_SUPPRESS_TMUX_WARNING=1`.

**Lessons.** Its top bugs are input handling when it wraps a TUI (arrow keys, shift, escape; landscape cites #539, #544, #397, #585, #445). Stability work is tracked in numbered "S" rows and the tmux package has soft-kill tests; the project spent real effort on shutdown and crash behaviour of a layer it does not own.

**Borrow.** The interactive-sweep budget, profile as a column, the shared noise rules file, hints and tags as user annotations attached to sessions, `IncludeSidechains` off by default. **Avoid.** Control mode; status by screen patterns as the primary source; a 15 MB session package.

---

## 6. workmux, and Ghosthub with kwt

**workmux (raine/workmux, MIT, Rust, 119k lines, 3,130 stars).** One worktree is one tmux window (or session) is one agent. It also now has a Rex, WezTerm, Zellij and kitty backend (`src/multiplexer/{tmux,wezterm,zellij,kitty,rex}`), so the multiplexer is an interface (`Multiplexer` trait) rather than a dependency. Almost all by one person.

- **State** is one JSON file per pane under `$XDG_STATE_HOME/workmux/agents/{backend}__{instance}__{pane_id}.json`, written atomically with an `flock` and cached by (dev, ino, len, mtime, ctime) so the sidebar's repeated reads are cheap (`src/state/store.rs:1-60`). A `sent/` directory holds "the last turn `send` started there".
- **Resurrect** (`src/workflow/resurrect.rs`): after a crash or reboot the stale per-pane state files are loaded unreconciled, each is matched to a git worktree by canonical path with descendant matching (an agent in a subfolder of a worktree still matches), grouped by worktree handle, and the best agent record is picked. Per worktree the action is Restore, SkipAlreadyOpen (the window exists) or SkipMain (the main checkout is never recreated). The agent is resumed with `--resume <id>` when the pane reported a session id, else `--continue` (`multiplexer/agent.rs` per-agent `continue_flag`). Records also store a `boot_id`, so a state file from before this boot is recognisable as stale. Remote workspaces come back as attach windows.
- **What it writes into user config (read, `src/agent_setup/claude.rs`).** `workmux setup` detects each agent by its config dir, then merges hooks into `settings.json` (Claude) or an extension file; or you enable a Claude plugin whose hooks are compiled in from `.claude-plugin/plugin.json`. It checks both paths and supports preview and uninstall. Per agent files exist for Claude, Codex, Copilot, Gemini, Grok, OpenCode, Pi, OMP, Antigravity. No tmux.conf edit is needed for state; window icons are drawn by renaming windows.
- **Caution (reported in landscape).** Its Homebrew formula depends on tmux.

**kwt and Ghosthub.** See section 4. In one line each: kwt owns a private tmux socket and saves layout plus resume records on every hook, so a reboot is recoverable; Ghosthub only reads and drives, by `kwt session snapshot` and `tmux new-session -A`. Neither touches `~/.tmux.conf`. Both install hooks into agent config with a preview step.

**Borrow.** workmux's per-pane state file with a `boot_id` and its three-way restore action; matching by path descent so agents in subfolders still find their worktree; the multiplexer trait as the seam that would let our tool also run on top of another backend for tests. **Avoid.** Window-name icons as the status channel; one state file per pane keyed by the multiplexer's pane id (ours would key by our own id).

---

## 7. T3 Code (pingdotgg/t3code, MIT, TypeScript with Effect)

Read through `gh api`: `docs/user/thread-sidebar.md`, `docs/user/project-settings.md`, `apps/server/src/project/ThreadWorkspaceService.ts`, `apps/web/src/hooks/useScratchProject.ts`, `apps/mobile/src/features/threads/turnThreadIntoProject.ts`. Sized after its clone finished (see table); the files below were read through the API.

**Model.** A thread belongs to a project; a project has a `workspaceRoot` folder. A special **scratch project** (`isScratch`) exists per environment, whose managed folders service owns one `scratchRoot` (default `~/.t3/scratch/<date>-<slug>-<id>`, one subfolder per thread). A thread may also have its own `worktreePath`. The client asks the server whether it offers a scratch root (`availableScratchWorkspaceRoot`), picks the primary environment first, and starts a thread under the scratch project (`useScratchProject.ts:31-80`). Git, branch, worktree and diff controls are hidden for scratch threads, and scratch is unavailable if the T3 data dir sits inside a Git repo (docs).

**Turn into project (read, `ThreadWorkspaceService.ts:90-185`).** `promote` requires: not a side chat; the thread's folder is a direct child of the scratch root (checked with real paths); the thread is still scratch, or a previous promotion half-finished ("a partial earlier promotion; finish it"). It then collects every scratch thread whose folder is that same folder (live and archived), refuses if any has unfinished work ("still working. Finish or stop it first."), creates one project at that folder with the thread's title (`bootstrap` returns the project that already owns the folder, so retries and races are idempotent; a conflict returns the winner), moves scheduled tasks, and dispatches `thread.project.adopt-folder` for each thread inside an uninterruptible block. **The folder is not moved**: promotion re-labels the same directory as a project. The docs say the same for "Move to project...": "Files stay in the folder where you left them."

**Cleanup (read, `docs/user/project-settings.md:38-47`).** Off by default; runs on startup, on change and hourly. Rules: inactive days, days after settle, merged PR, or settled with no commits beyond the default branch. Safety: active sessions and shared worktrees are never removed; "Keep worktrees with local changes" defaults to uncommitted changes. **Scratch folders** follow the inactive and settled rules but are skipped if they contain a Git repo or an enabled scheduled task, and the docs warn files cannot be recovered since they are not in Git. A manual **Delete now** shows what was removed, kept or orphaned; "untracked folders are listed but never auto-deleted". I did not find a separate "preview before delete" screen for scratch folders in what I read; the nearest is the manual run report and the end-to-end test `orphan-worktree-cleanup-refreshes-size.e2e.ts`. Deleting a scratch thread leaves its folder (docs).

**Thread lifecycle (read, `thread-sidebar.md:84-100`).** Settle (done for now, stays searchable, any new message reopens it, closes idle terminals), Snooze (hidden until a time, wakes early on approval, question or error), Archive (leaves sidebar and search, refuses new messages). Auto-settle after 7 days of inactivity or when the PR merges or closes; blocked by active work, pending questions, or background work the agent waits on; per-thread "Auto-settle: Never". Drag-to-settle ranges and a 5-second undo toast. This is the state set active, paused, dormant already worked out, with the rule that "settled" stays searchable.

**Borrow.** Scratch = one managed root with one folder per throwaway; promotion = register that folder as a project, nothing moves; refuse while work is running; make promotion idempotent; settle/snooze/archive as a small lifecycle with a 7-day automatic settle; cleanup off by default, protecting uncommitted work and any folder holding a repo. **Avoid.** A scratch project concept in the data model if a column does (a session with `project = NULL` and `home = <scratch folder>`); Effect-style service layers.

---

# Synthesis

## (a) The smallest credible daemon for holding and reattaching panes

Built from Boo and zmx. Together they show the parts; their size shows the cost.

| Part | Boo file (lines) | zmx file (lines) |
|---|---|---|
| Spawn on a pty, own the child, reap it | `pty.zig` 153 | in `posix.zig` / `loop.zig` |
| Single-threaded poll loop, accept, per-connection output queue, drop cap | `daemon.zig` 995 | `loop.zig` 1,762 |
| Framed protocol with unknown-type tolerance | `protocol.zig` 299 | `ipc.zig` 407 (adds version byte) |
| Emulator window: feed, answer queries while detached, size | `window.zig` 748 | `terminal.zig` 1,049 |
| Repaint / serialise for reattach | in `window.zig` | in `terminal.zig` |
| Alt-screen filter for pass-through | `altscreen.zig` 275 | not needed (client keeps its own screen) |
| Kill the whole process tree | `reap.zig` 421 | basic |
| Socket naming and dir | `paths.zig` 250 | `socket.zig` 244 |
| Daemonise, signals | in `main.zig` | `daemonize.zig` 249, `signal.zig` 90 |
| **Daemon side total (wc -l)** | **3,494** | **3,801** |
| Attach client, keys, OSC 52 | 1,668 | 905 |

That gives about **3.5 to 4k lines for the daemon and under 2k for a pass-through attach client**, for one pty per daemon. Our daemon must hold many panes in one process (a tab holds several), which removes the per-session socket and adds a pane table, so budget roughly 4 to 6k lines of Zig or Rust for the engine, plus the control surface. These numbers include in-file unit tests and comments, so they are generous.

**Spec of the minimal contract (from both, read).**
1. The daemon owns the pty master. Detaching a client never touches the child.
2. Every byte of output goes to the emulator. If a client is attached it also goes to the client unchanged.
3. Attach = resize emulator to the client, serialise, send one burst, resize pty, then signal the foreground group so incremental renderers redraw (zmx).
4. While nobody is attached the emulator answers the terminal's queries (DA, DSR, colours), and the attached client's real terminal answers when attached (Boo), and the client reports its background colour on attach so OSC 11 answers match.
5. The writer never blocks on a client: queue per connection, drop on overflow, repaint on reconnect (Boo).
6. Frame header carries a version and the tag enum is non-exhaustive by rule (zmx).
7. Kill takes the whole process tree with start-time guards (Boo).
8. A kernel file lock decides who is the server, taken before the socket exists (tty7).

Open choice: serialise from an emulator (Boo, zmx, matches our round-1 spike) versus replay a raw ring (tty7). Boo and zmx are smaller on the wire and exact; tty7's is simpler in the daemon but costs 8 MiB per pane and needs an emulator in every client. Stay with serialise.

## (b) The best existing design for a cross-harness session record and index

Take **agent-deck Recall's mechanics, tty7's cheap tier, and agentsview's vocabulary**:
- Reader per agent that returns only a small record: id, agent, cwd, branch, title/first prompt, started, updated, parent id, kind (interactive, subagent, automated), source path with (size, mtime), and a `source_missing_at` flag (agentsview). Do not parse more than that on the first pass; head 64 KB plus tail 128 KB is enough for the title and the cwd (tty7, read).
- One SQLite file for the whole machine, **profile as a column** (agent-deck). FTS5 over user prompts first, then assistant text if wanted (agentsview indexes typed dialogue separately from the rest).
- Freshness by a **time-budgeted sweep before each query** (150 ms and 32 MiB in agent-deck) with the remainder deferred, not a watcher. Round 1 measured a 180 ms rescan; no daemon is needed for correctness.
- Noise: shared rule file for automated and subagent kinds, hidden by default (agentsview, agent-deck). Retain the record after the agent deletes its transcript (agentsview).
- Soft delete and a dry-run prune with parents kept when a child fails the filter (agentsview).
- User annotations (hints, tags) in a separate store, attached read-only for search (agent-deck).

What to leave out: parser capabilities matrix, remote sync, embeddings, cost, quality scoring.

## (c) The best existing design for deriving project grouping

**tty7's `group_key.rs`**, with two changes. Rule: group key = `repo_home(cwd)` where a linked worktree resolves through `--git-common-dir` to its main repo; a submodule is its own group; pinned groups are optional overrides stored with an id; derived groups store only their fold state; a session moves group when its working directory moves. Add a one-level domain above the repo (from a tag, then the parent folder, then the remote owner; none of the seven tools do this), and a session's *home* kept as a stable id and not as a cwd, so promoting a throwaway re-homes the record instead of creating a new one (see d). agentsview's mapping rules (longest folder prefix wins, a correction never moves folders) are the right form for the override.

## (d) The best existing design for throwaway and promote

**T3 Code.** One managed scratch root; one folder per throwaway; a throwaway is a session whose home is that folder and whose project is empty; promotion registers that folder as a project and re-homes the session in place; refuse while the agent is working; idempotent on retry; deleting never deletes the folder; automatic cleanup off by default, protects uncommitted work, skips folders holding a repo. Combined with round-1's finding that `claude --resume <id>` finds a session from any folder and `/cd` moves its transcript, we can offer two promote actions: "make this folder a project" (T3's, instant, nothing moves) and "move into an existing project" (round-1's `/cd`). macOS clears `/tmp`, so our scratch root must live under the home folder, not `/tmp`.

Settle, snooze, archive (T3) answer the question of active, paused and dormant: dormant = settled and searchable; a 7-day automatic settle that never fires while the agent works or waits on a question.

## (e) Resume mechanisms compared, and OSC 7577

| Mechanism | Who | How the id and flags are learned | Restore action | Weakness |
|---|---|---|---|---|
| Hook records session id and launch flags per pane; type `agent --resume <id>` into the restored pane, `\|\| fresh start` | tty7 (`cli_agent.rs:342-375`) | hook inside the pane over the daemon socket | types a line into the shell | requires hooks installed; `\|\|` fires on any failure |
| Hook records resume record per pane in a snapshot, run `claude <kept flags> --resume <id>` | kwt (`tmuxrestore`) | hook, plus fallback by finding an agent in the pane's process tree | kwt builds argv, drops one-time flags | rebuilds tmux layout by index; tmux-only |
| Stale per-pane state files matched to worktrees by path | workmux | hook state file with `boot_id` | `--resume <id>` or `--continue` | keyed by multiplexer pane id; worktree-only |
| `--continue` or `--resume` picker by user | by hand | none | manual | slow when it happens often |
| Daemon keeps the process alive | Boo, zmx, tty7 | n/a | reattach, no resume needed | does not survive reboot or daemon crash |
| Program reports its own resume command (OSC 7577) | Rex, Paneflow, pi 1.7, proposed for lazygit and Claude Code (reported) | the program, signed with a per-pane token | terminal reruns the argv on the same pty | none of the tools I read implement it |

**OSC 7577 sequence (read, https://www.superlogical.com/rex/docs/build/program-resume; no implementing code found in any clone I read, so the following is the spec, not an implementation).**
1. **Detection.** The terminal sets `OSC7577_TOKEN` in the environment of the first process on each pty: 22 to 64 characters of `[A-Za-z0-9_-]`, random, fresh per terminal start, never shared between panes. Presence of the variable is the only feature detection; there is no query.
2. **Report.** A program writes `ESC ] 7577 ; body ST` (ST is `ESC \` or BEL). Body is `key=value` pairs joined by `:`. Required: `pid` (owning process, may differ from the sender), `time` (Unix seconds), then either `argv` or `clear=1`, optional `cwd` (base64 absolute path), optional `need=<keys>`, and last `mac=<64 hex>`. `argv` is a comma-separated list of base64 elements; element 1 is a bare command resolved on PATH or an absolute path; at least 64 elements and 2048 bytes total must be accepted.
3. **MAC.** `mac = SHA-256( every body byte before ":mac=" + ":" + token )`, lowercase hex. Plain SHA-256, not HMAC; the token goes last on purpose so a known MAC cannot be extended, and it can be piped on stdin.
4. **Terminal checks, in order.** MAC (a mismatch is ignored, nothing removed); time within a window the terminal picks (60 s suggested) and newer than the last accepted report for that pid; the pid SHOULD be checked (alive, same user, descendant of the pane); strict parse. A report that passes MAC and time but then fails parsing or validation is *rejected*, which removes all records for that owner; an *ignored* report removes nothing.
5. **Lifecycle.** The program reports when its command changes or when it regains the terminal; multiple records may exist, last write wins or hierarchy-aware. A program sends `clear=1` when the user ends it normally, and MUST NOT send it on SIGHUP, SIGTERM or terminal loss. The terminal should clear a record when the owner exits for another reason, but treat an owner that exited within about a second or two before the terminal ended as still running. A user closing the terminal on purpose discards records; quit, restart or crash keeps them. Persist each add and remove at once, files readable only by the user. RIS, DECSTR, alt-screen switches, erasing the screen and OSC 133 MUST NOT remove records.
6. **Resume.** On restart the terminal MAY resume: it runs the argv in the user's shell environment after startup files, on the same pty, as the first process if the owner was the first process, otherwise as a foreground job of the shell. Each element is exactly one argument; the terminal MUST NOT build shell source from it. `cwd` comes from the `cwd` key, then the owner's directory read from the OS at accept time, then OSC 7 only with opt-in, then the default. A failed resume is not retried at the next start. As root, the terminal SHOULD NOT accept reports without opt-in.
7. **Security.** Output that merely reaches the terminal (a `cat`ed file) cannot create a record because it lacks the token. Reporting programs SHOULD remove the token from the environment of programs they start; restricted children get it removed by their parent; never forward it over ssh.

What this means for us. Implementing it in our daemon is small (generate a token per pane, set the variable, verify the MAC, store argv per pane, rerun it), and it would give a uniform resume path for any program that adopts it (neovim, lazygit; Claude Code has an open request, reported). It does not replace the hook route today because Claude Code and Codex do not emit it. Plan: hooks give the id now, record it in our own pane record (flags replayed, `resume || fresh`), and the daemon also accepts 7577 so new programs work with no installer. The spec is young and I could read only Rex's page (and a search summary); I did not read the other implementers' code.

---

## What this means for the design

1. **Engine:** a pass-through daemon holding many panes in one process, Ghostty's library as an observer per pane, serialise on attach, `SIGWINCH` the foreground group afterwards. Copy Boo's connection queue and process-tree kill, zmx's versioned header and non-exhaustive tag rule, tty7's singleton lock. Budget 4 to 6k lines for the engine; anything beyond that is scope creep.
2. **Do not use tmux control mode, ever.** agent-deck's warning shows an unfixed crash in 3.4 to 3.6a, and its input bugs show the other cost.
3. **Sessions:** one SQLite file, profile as a column, a budgeted sweep before each query, head-and-tail reader for the cheap fields, agentsview's interactive/subagent/automated vocabulary, soft delete with dry-run prune. Resist agentsview's breadth.
4. **Projects:** tty7's rule (cwd to repo home via git common dir, pinned override, derived groups stored only as fold state), plus a one-level domain, plus session identity that is our own id.
5. **Throwaway:** T3's model with the scratch root under the home folder; promote registers the folder in place; settle/snooze/archive as the lifecycle with a 7-day auto-settle that never touches running work.
6. **Resume:** per-pane record of (agent, session id, launch argv, cwd) filled by hooks injected per launch over our daemon's socket with an id from the environment (tty7's `TTY7_PANE` pattern), restored as `resume || fresh`, with kwt's flag policy (drop one-time flags, report unknown ones) and the missing-transcript check. Accept OSC 7577 as a second source.
7. **Test list for the oracle, taken from their fixes:** detach key tail leaking into the shell; client SIGHUP restoring the terminal; resize before and after snapshot; DECSET 2026 not replayed; soft-wrapped lines reflowing; OSC 133 marks left alone; slow client does not stall the daemon; kill leaves no grandchildren.

## Not done / could not read

- Boo and zmx were not built from source (Zig 0.15.2 here, zmx needs 0.17); I ran the release binaries only, in scratch directories, and did not attach an interactive client. Attach replay behaviour is from reading the code, not from running it. zmx's `run` ran bash ignoring `$SHELL`; I did not investigate.
- Memory numbers: Boo's 4.7 MB is one idle session after 30,000 lines at default scrollback (measured once); zmx's daemon memory was not captured.
- tty7 was not launched (nothing was opened on the screen). The Sessions tab, resume and grouping were read from source and docs only. I did not read `daemon/pane.rs` beyond constants, the hook installer's writes into each agent's config (docs say each agent's own config directory), or the remote/SSH code.
- agentsview was not run. Its parser details for any single agent were not read beyond the interface and docs; its remote sync and Recall extraction were skipped on purpose.
- agent-deck could not be cloned (network failures after several attempts), so it was read through `gh api` one file at a time and has no line count. T3 Code was read the same way; its clone finished late and was only measured. For agent-deck I did not read `internal/session`, the status detector or the hooks installer. For T3 Code I did not find a dedicated "preview before delete" for scratch folders; the cleanup docs describe a manual run that reports what was removed, kept or orphaned. I did not read the server's managed folders service.
- I did not read open issue lists beyond Boo, agentsview (titles only) and what landscape already recorded; GitHub API rate limits were a risk with many workers running.
- OSC 7577: only Rex's documentation page and one search summary. I did not find, read or run any implementation, and did not check the status of the Claude Code request.
- Not checked: whether Ghosthub or kwt write anything to `~/.tmux.conf` beyond what grep over their source showed (no hit for `tmux.conf` writes).

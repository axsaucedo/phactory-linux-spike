# The control surface: how agents and scripts drive the multiplexer

Written 2026-12-20. Grades: **measured** means I ran it here (command given), **read** means I opened the source, docs or issue (path or URL given), **helper-read** means a research helper of this round opened the primary source and reported the path or URL to me, but I did not reopen it, **reported** means second-hand. The tmux details are in [codebases/tmux.md](codebases/tmux.md).

## Summary

- **tmuxwright is a test driver, and almost all of its code works around tmux.** Of its tmux layer, the parts that matter are: an isolated server per test, global pane ids, a paste buffer to type literal text, and polling `capture-pane` every 50 ms to wait. A multiplexer built for agents should make each of those one call.
- **Every serious tool converged on the same small verb set:** list, spawn, send text, send keys, read screen, wait, close, plus an event stream. The differences are in waiting, identity and safety, not in the verbs.
- **Waiting is what separates good surfaces from bad ones.** tmux, WezTerm and kitty have no "wait until" at all, so callers sleep. herdr, tuios and Boo wait on text, on quiet, on exit and, best of all, on the agent's own reported state. Our core already gets that state from OSC 7501, so `wait --state idle` is cheap for us and is the primitive agents need most.
- **Safety is mostly absent.** In tmux, herdr, Zellij, WezTerm and Boo any process of the same user can read and type into every pane. tuios and kitty are the exceptions. Our default should be: an agent drives its own pane and the panes it started, sees everyone's status, and needs a grant from the person to read or type into anyone else's.
- **A CLI with a JSON mode and a skill is enough for v1; MCP is a thin optional adapter.** Claude Code and Codex both have a shell. The best of these tools teach agents through a skill printed by the binary.
- **Ship a small tmux shim.** Claude Code's agent teams drive panes through about ten tmux commands. tuios and cmux both answer them. The same shim runs tmux's own emulation tests against our core.

## 1. tmuxwright: what it needed from tmux

[tmuxwright](https://github.com/axsaucedo/tmuxwright) is "deterministic E2E testing for terminal software": a Rust engine daemon that speaks JSON-RPC 2.0 over stdio, a TypeScript SDK shaped like Playwright, and a small test runner. It is a driver for testing TUIs more than a way for agents to operate live sessions, but the needs are the same. (read: `README.md`, its delivery report, `crates/*/src`)

**What it asks tmux for** (read: `crates/tmuxwright-tmux/src/session.rs`, `input.rs`, `capture.rs`):

| Need | How it gets it from tmux |
|---|---|
| An isolated world per test | a new server per session, `-L tmw-<random>`, then `new-session -d -x -y -P -F '#{pane_id}'` |
| A stable handle | the `%N` pane id printed at creation |
| Keys | `send-keys -t %N Enter C-c Up` |
| Literal text | `load-buffer -b <name> -` on stdin, then `paste-buffer -b <name> -t %N -d` |
| Mouse | SGR escape bytes sent as hex with `send-keys -H` |
| The screen | `capture-pane -p -J`, or `-e -S -` for colours and history, then its own `vte` parser into a grid |
| Size and cursor | `display-message -p '#{pane_width};#{pane_height};#{cursor_x};#{cursor_y}'` |
| Resize | `resize-window -x -y` |
| Alive? | `has-session` |
| Keep a failed test for a human | skip `kill-server`, print `tmux -L <socket> attach -t <session>` |

Its engine adds what tmux lacks (read: `crates/tmuxwright-engine/src/engine.rs:62-83`, `waits.rs`): `launch`, `send_keys`, `type`, `snapshot`, `wait_stable` (screen hash unchanged for a quiet window), `wait_text`, `wait_hash`, `assert_text`, `preserve`, `trace` (JSONL), `close`.

**What was awkward**, from its own commits and code (read: `git show` of each):

- **Indexes break scripts.** `5d397df`: targeting `session:0.0` failed for anyone with `base-index 1`, so it switched to `%N` ids.
- **Typing text is not one operation.** `send-keys` turns the word "Enter" into a key press, so literal text needs two processes and a named buffer. Then `cb4be87`: `paste-buffer -p` marks the text as a bracketed paste and the shell swallowed the newlines, so commands never ran.
- **The user's config leaks in.** `20e0301`: pane height was 39 or 40 depending on whether the status line was on, because the server loads `~/.tmux.conf` (it never passes `-f /dev/null`).
- **No way to wait.** Every wait is a loop of `capture-pane` subprocesses every 50 ms until the text appears or the hash stops changing (`waits.rs` lines 39, 70, 94). A fork per poll, and "stable" is a guess.
- **A second emulator.** It parses tmux's captured output with its own `vte` grid to get cells and attributes, because tmux returns text or escape sequences, never cells.
- **One call at a time.** The report lists "only one in-flight RPC call", no streams and no concurrent actions as residual risks.

**What a multiplexer built for it would offer natively:** a pane id returned by spawn; `send --text` that is literal and `send --keys` that is keys, with paste as an explicit option; `read` returning cells as JSON from the emulator that already holds them; `wait` for text, quiet, exit or reported state, pushed by the server instead of polled; an isolated instance by flag; and "keep this pane for a human" as a pane property. In other words, tmuxwright's engine moves into the server, and what is left of tmuxwright is the SDK and the runner.

## 2. How existing tools let programs drive them

Details per tool, then a table.

**tmux** (read and measured, see [codebases/tmux.md](codebases/tmux.md)). Transport: the CLI (`tmux <cmd>`, one process per call) or control mode (`tmux -C`, a line protocol on stdin and stdout). 92 commands. Output: `capture-pane` text or escape sequences; control mode gives raw octal-escaped bytes per pane, no screen. Waits: `wait-for` is a named semaphore that something else must signal; `refresh-client -B` pushes a format value when it changes, checked about once a second. Targeting: `session:window.pane` with ids, indexes, names, patterns and tokens; `$TMUX_PANE` tells a process its own pane. Safety: socket file permissions; `server-access` can add other users, read-only or not. Learning: the man page.

**herdr** (helper-read: `src/api/client.rs`, `docs/next/api/herdr-api.schema.json`, `skills/herdr/SKILL.md`; measured: `herdr --help`, `herdr --skill`, `herdr machine list --json`). Transport: a Unix socket, mode 0600, newline-delimited JSON. 102 methods in its schema, grouped as workspace, tab, pane, agent, worktree, integration, plugin, layout, server, notification, events. Output: `pane read --source visible|recent|detection`, text or ANSI, no cells. Events: `events.subscribe` (pane created, closed, focused, exited, agent detected, agent status changed, output matched, layout updated) and `events.wait` with a match expression. Waits: `pane wait-output --match|--regex`; `agent wait --until idle|done|blocked|working`; `agent prompt --wait` fails with `agent_prompt_stalled` if no activity is seen within 5 seconds. Status reports: `pane report-agent` with `state`, `seq`, `agent_session_id`, `resume_argv`. Targeting: `w1:p1` ids never reused, unique agent names, `HERDR_PANE_ID` and `HERDR_SOCKET_PATH` in every pane, `--current`. Safety: file mode only; any same-user process can type anywhere; `agent prompt` refuses a blocked agent. Learning: `herdr --skill` prints a 214-line skill; the help text addresses AIs directly. `machine list` is a list of saved SSH profiles, and `--machine <label>` forwards any API call over SSH. No MCP server. Its open issues are about stale state after a prompt (#6194) and a prompt by name reaching a pane's new occupant during detection lag (#4764).

**cmux** (helper-read: `CLI/SocketClient+V2.swift`, `SocketControlSettings.swift`, `docs/cli-contract.md`; measured: `cmux --help`, `cmux help browser`). Transport: a Unix socket with a v1 text protocol and a v2 JSON request-response envelope with retryable error codes; `cmux rpc <method>` for raw calls; `cmux events` as NDJSON with a resume cursor. Large command set: workspaces, panes, surfaces, `send`, `send-key`, `paste`, `read-screen`, `shot`, `notify`, `set-status`, `set-progress`, sessions, restore, fork, and a full browser automation group (open, snapshot, click, fill, wait for selector or text, cookies, console). Waits: `surface.wait_text_change` after a revision number, woken by the terminal's own output, so no polling; `cmux wait-for` named signals. Safety: socket modes `off | cmuxOnly | automation | password | allowAll`; `cmuxOnly` admits only processes started by cmux. `surface.input_state` reports whether the input line holds a human's draft or a dialog, and typing is refused unless `--force`. Learning: `cmux --skill`, `cmux guide`.

**tuios** (helper-read: `docs/protocol.md`, `skills/tuios/*.md`, `docs/TMUX_SHIM.md`; measured: `tuios list-verbs`). Transport: one daemon socket in a 0700 directory, newline-delimited JSON `{id, verb, params}`, errors carry a hint with the command to run and "did you mean". About 221 verbs. Output: `capture-pane` with `source: visible|recent|last-command-output` (the last uses OSC 133 marks and returns the exit code). Waits: `wait-for` with `window-output` (regex, only new output), `window-exit`, `window-idle`, `agent-state` (working, needs_input, idle, done, errored), `command-finished`, across a group of panes, with a timeout. **Per-pane grants**, the standout: `read`, `write`, `mail`, `fan`, `respond`, `files`, `task`, `admin`, checked on every call from inside a pane, whatever the route (CLI, socket, MCP, tmux shim). Typing into a pane waiting on its human needs `respond`. Outside any pane (the person's shell) nothing is restricted. MCP: `tuios mcp`, read-only by default, own session only unless `--scope all`, text from other panes fenced as data. Also a tmux shim and a herdr-compatible socket. Learning: `tuios --skill [topic]`, about 30 topic files. Breadth is its risk (its own issue #1673 asks for a help mode because the surface is huge, see [landscape](landscape.md)).

**Zellij 0.46** (measured: `zellij action --help`, `zellij web --help`; helper-read: the plugin permissions page). `zellij action` has about 110 subcommands; most take `--pane-id terminal_N`. Output: `dump-screen --full --ansi`, `list-panes --json`, `zellij subscribe` (render updates as JSON) and `zellij events` (20 event types). Waits: none for text; `zellij run --block-until-exit[-success|-failure]`. Plugins have 17 permissions the user approves. CLI access is file permissions only. No skill, no MCP.

**WezTerm** (helper-read: wezterm.org cli docs; not installed). `wezterm cli`: 17 subcommands. `get-text` with scrollback ranges and `--escapes`; `list --format json`. No events and no waits. Targeting: integer pane ids, `$WEZTERM_PANE`. `send-text` defaults to bracketed paste, which caused a bash execution issue (#8455).

**kitty** (helper-read: sw.kovidgoyal.net/kitty/rc_protocol/ and remote-control/; not installed). Commands travel as `ESC P @kitty-cmd <JSON> ESC \` over the tty itself (so `kitten @` works over SSH with no socket) or over a socket. 41 commands. `ls` is JSON; `get-text --extent last_cmd_output` with shell integration. Waits: only `launch --wait-for-child-to-exit`. Targeting: `--match` expressions over id, title, pid, cwd, cmdline, env, user variables and state (`needs_attention`, `self`), combinable with and, or, not. **Safety is the best designed:** `remote_control_password` with per-password action allowlists, a Python hook to allow or deny each command, `launch --allow-remote-control` for one window only, and passwords sent encrypted with a timestamp.

**iTerm2** (helper-read: `api/library/python/iterm2/iterm2/connection.py`; measured: `it2 --help`, the socket is `srw-------`). A websocket over a private Unix socket carrying protobuf; a cookie and key, granted by the person for a chosen duration. Screen streamers block until the screen changes; prompt monitors report command start and end with exit status (shell integration). `it2 handle-agent-hook` turns an agent's hook event into the session status. Claude Code uses `it2` for teammate panes.

**Boo by Coder** (helper-read: `src/protocol.zig`, `src/main.zig`, README). Nine commands: `new`, `attach`, `ui`, `ls`, `send`, `peek`, `wait`, `kill`, `rename`. `peek --json` gives the rendered screen from libghostty-vt with size, cursor and title. `wait --text` or `--idle` (2 seconds quiet) with `--timeout`, and distinct exit codes for timeout (4) and no such session (3). The smallest complete surface in this list.

### Tools built to give agents a terminal

(helper-read: READMEs and source as named; stars measured with `gh repo view` by the helper.)

- **tmux MCP servers.** nickgnd/tmux-mcp (307 stars) wraps commands in `echo START; cmd; echo END` markers, sends them with `send-keys` and makes the agent poll for the result; issues: command injection through shell interpolation (#43), `C-c` typed as text (#31). bnomei/tmux-mcp-rs (61) uses `tmux wait-for` as a side channel for exit codes and has the only real safety model among them: tool groups that can be allowed or denied, allowlists of sockets, sessions and panes, a command filter, and a build without raw input.
- **PTY MCP servers.** Desktop Commander (10.6k stars) starts processes and waits by timeout; issues: timeouts silently capped at 60 s (#447), output silently truncated (#1053), interactive input bypassing its command blocklist (#552), tool descriptions too long for agents (#266). lightos/interactive-shell-mcp renders through a headless xterm and offers stream, snapshot and rendered screen, with `waitForIdle`.
- **iterm-mcp** (574 stars): three tools on the current iTerm session through AppleScript, fixed sleeps, `ps` to guess completion; quoting bugs (#22, #17).
- **Agent-first drivers.** andyk/ht (911 stars) is a headless terminal speaking JSON lines with an event subscription, but no waits (#9 asks for change detection without polling). remorses/tuistory (371) is "tmux for agents": named sessions, `type`, `press`, `snapshot`, `read` (output since the last read), `wait <text|/regex/>`, `wait-idle`, `--json`, idempotent launch, a skill. microsoft/tui-test (334) and fcoury/termwright (23) are Playwright-style with locators, `wait_for_text`, `wait_for_idle` and screenshots; tui-test ships a skill.
- **Claude Code agent teams.** `teammateMode` can be in-process, tmux or iTerm2 (via `it2`) (helper-read: https://code.claude.com/docs/en/agent-teams). Messages travel through JSON mailbox files, not the terminal; the panes are for the human to watch. From issue reports (reported, Claude Code's source is closed): it creates a placeholder pane with `split-window -d -- cat`, sets `remain-on-exit`, then `respawn-pane -k` with the teammate command; arranges with `select-layout main-vertical` and `resize-pane`; finds its own pane from `$TMUX_PANE`. Bugs: long launch commands typed with `send-keys` split at about 255 bytes (#42391), the command typed before a slow zsh finished starting (#59980), `respawn-pane` failing on macOS pty allocation (#93624). tuios and cmux both put a fake `tmux` first on `PATH` that answers these calls and passes anything else to the real tmux; tuios fails loudly on what it cannot do.
- **Codex** runs subagents in-process with `wait_agent` (mailbox activity or timeout) and has its own pty tool that returns output after a yield window (helper-read: `codex-rs/core/src/tools/handlers/multi_agents_v2/wait.rs`). No panes.

### Comparison

| Tool | Transport | Output read | Wait primitives | Own-pane identity | Who may drive what |
|---|---|---|---|---|---|
| tmux | CLI per call; control mode lines | text or ANSI; raw bytes in control mode | named semaphore; format subscription (1 s) | `$TMUX_PANE` | any same-user process, everything |
| herdr | socket, NDJSON | text or ANSI | text/regex, agent state, event match | `HERDR_PANE_ID` | any same-user process |
| cmux | socket, JSON v2, NDJSON events | text, screenshots | text change after revision; signals; browser waits | `CMUX_SURFACE_ID` | socket mode; draft guard |
| tuios | socket, NDJSON | text, ANSI, last command output | output, idle, exit, agent state, command finished | `TUIOS_PANE_ID` + token | 8 per-pane grants |
| Zellij | CLI over socket | text or ANSI, render stream | block until exit only | `ZELLIJ_PANE_ID` | any same-user process; plugin permissions |
| WezTerm | CLI over socket | text or ANSI | none | `WEZTERM_PANE` | any same-user process |
| kitty | escape codes over tty, or socket | text, last command output | child exit only | `KITTY_WINDOW_ID` | passwords with per-action allowlists |
| iTerm2 | protobuf websocket | screen streamer | screen change, prompt monitor | session id | cookie granted by the person |
| Boo | socket, binary frames | rendered screen as JSON | text, idle (2 s) | none | any same-user process |
| tuistory | CLI + skill | text, since-last-read, PNG | text/regex, idle | session name | none |

## 3. What recurs and what is missing

The verbs that every good surface has: **list, spawn, send text, send keys, read, wait, close**, plus an **event stream**. Key names follow tmux's vocabulary everywhere (`Enter`, `C-c`, `Escape`).

What keeps going wrong:

- **Waiting by sleeping.** Fixed sleeps (iterm-mcp), marker scraping (tmux-mcp), polling captures (tmuxwright). The tools that agents like wait on a condition and return the matching state.
- **Stale state after acting.** herdr #6194: after `prompt`, a status query still returns the previous state. The fix is a sequence number: every action returns the sequence it produced, and a wait can say "after sequence N".
- **Typing through a shell.** Injection (tmux-mcp #43), quoting (iterm-mcp), long commands split (Claude Code #42391), commands typed before the shell is ready (#59980). Spawning with argv, cwd and env in one call avoids all of it.
- **Typing over a human.** cmux's draft guard and tuios's `respond` grant exist because an agent typing into a pane where the person is mid-sentence, or answering someone else's permission prompt, is a real failure.
- **Silent truncation.** Desktop Commander #1053. Say when output was cut and how to get the rest.
- **No safety.** Most tools let any process of the user drive every pane.

## 4. A minimal control surface for our tool

Simplest first. The name below is `roost`, a working name.

### Transport

One Unix socket owned by the daemon, in a short 0700 directory (round 1 found herdr failing on the 104-byte path limit). Newline-delimited JSON: `{"id":1,"cmd":"read","args":{...}}` answered by `{"id":1,"ok":true,"result":{...}}` or `{"id":1,"ok":false,"error":{"code":"not_found","message":"...","hint":"roost ls"}}`. The CLI is a thin client over the same socket: every command prints readable text by default and the exact JSON result with `--json`. One schema, two faces. A protocol version in a `hello` reply.

### Targeting

Simpler than tmux's `session:window.pane`:

- Every pane and tab gets a short id when created, never reused: `p12`, `t3`. Spawn prints it.
- A pane can also be called by its session name (the agent's title, unique among live panes) or `self`.
- Inside a pane, `ROOST_PANE` and `ROOST_SOCKET` are set, so `self` and the default target are free.
- No positions, no indexes, no patterns in the API. Tabs exist for the human; agents rarely need them.

### The dozen commands

| Command | Does | Notes |
|---|---|---|
| `ls [--project P] [--state S]` | panes with id, tab, project, cwd, command, agent, state, title, last change | the one read everyone needs |
| `spawn [--tab T\|--split p12] [--cwd D] [--env K=V] -- argv` | new pane running argv directly, prints its id | no typing into a shell, no placeholder |
| `send p12 --text "..."` | literal bytes, no key names | |
| `send p12 --keys Enter C-c` | key presses, encoded for what the program asked for (legacy, modifyOtherKeys or kitty) | |
| `send p12 --paste "..."` | bracketed paste, only when asked | |
| `prompt p12 "..."` | text plus Enter, then waits until the agent reports working; through the harness channel when one exists (Claude's messaging socket), else typed | herdr's `agent prompt`, with a sequence number |
| `read p12 [--lines N] [--history] [--cells]` | screen as text, or cells with attributes, plus cursor, size and the current sequence | from the emulator, no second parser |
| `wait p12 --state idle\|blocked\|done\|exited` | returns when the agent's reported state matches | the main wait |
| `wait p12 --text S \| --regex R [--new]` | returns when it appears (`--new`: only after now) | |
| `wait p12 --quiet 2s` | no output for that long | fallback for programs that report nothing |
| `events [--pane p12] [--after SEQ]` | NDJSON stream: pane added, closed, state changed, title changed, output matched, bell, notification | resumable by sequence |
| `close p12` | ends the pane | |
| `status [p12\|self] STATE [--message M]` | a program or hook reports its own state | for harnesses without OSC 7501 |

Every `wait` takes `--timeout` and `--after SEQ`, returns the matching state and its sequence, and uses distinct exit codes for timeout and no such pane, as Boo does. Every reply that changes something returns the sequence it produced.

Not in v1: layouts, resizing (the person arranges panes), screenshots, recording, the browser, worktrees, file copy, task cards, plugins. Each of those is a verb group in herdr, cmux or tuios, and none is needed for agents to drive sessions.

### Safety

The question is plain: an agent in one pane can read what other agents and the person typed, and can type into them. A prompt injected into one session could then steer another, or answer its permission prompt.

Proposed default, a simpler version of tuios's grants:

- **Outside any pane** (the person's own shell, his scripts, launchd jobs): everything is allowed, protected by the socket directory's file mode. This is tmux's model and it is fine for one user.
- **Inside a pane**, the daemon knows which pane is calling (a per-pane token in the environment, checked against the caller's process). By default it may: list everything and see every pane's state and title; read, send to, wait on and close itself and the panes it spawned.
- **Reading or typing into other panes needs a grant** the person gives from the UI, per pane or per tab, and which can expire: `read` (screens of others) and `drive` (send and prompt to others).
- **Answering a permission prompt or a question of another agent is never allowed through the API by default.** A pane in the blocked state refuses `send` from other panes. That is the person's decision, as tuios does with `respond`.
- **Do not type into the pane the person is focused on** while he is typing in it, unless `--force`. Simplest form: refuse if the person pressed a key in that pane in the last few seconds.
- **Text from other panes is returned as data**, and the skill says so.

### MCP or CLI with a skill

CLI first. Claude Code and Codex have a shell, the CLI costs no context until the skill is loaded, scripts and the person use the same commands, and herdr, cmux, tuios, tuistory and tui-test all teach agents with a skill printed by the binary (`roost --skill`). Errors should carry the next command to run, as tuios's do.

MCP adds typed tool schemas for harnesses without a shell and discovery without reading a skill. It adds nothing the socket does not already provide. Offer `roost mcp` later as a generated adapter over the same commands, read-only unless started with a flag, scoped to the caller's own panes, as tuios does. Keep tool descriptions short (Desktop Commander #266).

### A tmux shim

Put a `tmux` first on `PATH` inside our panes that answers the commands Claude Code agent teams use (`split-window`, `respawn-pane -k`, `send-keys`, `capture-pane -p`, `list-panes -F`, `display-message -p`, `select-pane -T`, `select-layout`, `resize-pane`, `kill-pane`, `set-option -p`) with a handful of formats, and fails loudly on anything else. The same shim plus `new-session -d -x -y`, `has-session`, `kill-session`, `kill-server` and `set-option -g history-limit` runs tmux's 35 input regress scripts against our core ([codebases/tmux.md](codebases/tmux.md) section 12). The shim must not exist outside our panes, and must pass through to the real tmux when the `TMUX` it is given is not ours, as both tuios and cmux do.

### Relation to a future factory layer

The factory (machines, sources, sinks, a slow brain) sits on top of this surface and should need nothing else from it. A source is a consumer of `events`; a sink is a caller of `spawn`, `prompt` and `wait`; a machine is another daemon's socket reached over SSH, the way `herdr --machine <label>` forwards the same API. So the only design rule now is that every command and event already carries what a remote caller needs (ids, sequences, machine-independent JSON), and that nothing in the protocol assumes the caller shares the screen. The slow brain is just a long-running client of `events` with read grants.

## What this means for the design

- Build the socket protocol and the CLI as one thing from the first core spike: `ls`, `spawn`, `send`, `read`, `wait --state|--text|--quiet`, `events`, `close`. That is enough to rewrite tmuxwright's engine as a thin client, which is a good acceptance test.
- Make the agent's reported state, with a sequence number, the centre of the surface. Status from OSC 7501 is already in the core; exposing it as `wait --state` and as events is what no tmux-based tool can do well.
- Return cells from `read --cells`. The emulator holds them; making callers re-parse escape sequences is the worst part of tmuxwright.
- Spawn with argv, cwd and env, never by typing into a shell.
- Default to "own panes only" for callers inside panes, with grants from the person for the rest, and never let the API answer another agent's permission prompt.
- CLI and skill now, MCP later as an adapter, a tmux shim for agent teams and for the oracle.
- Do not copy the breadth of herdr (102 methods), tuios (221 verbs) or cmux. Twelve commands is the budget until a real caller needs more.

## Not done / could not read

- I did not run herdr, cmux, tuios or Zellij servers; their behaviour is from their source, docs and `--help`, opened by a helper.
- Claude Code's tmux calls for agent teams come from issue reports, not source. How it drives `it2` was not found.
- The cmux v2 method list and wire framing, the Zellij protobuf wire, and WezTerm's mux codec were not read.
- kitty, WezTerm and iTerm2's Python API were not run (kitty and WezTerm are not installed).
- Claude Code's cross-session messaging socket (from [harnesses](harnesses.md)) was not tested as the delivery path for `prompt`.
- None of the proposed surface is built or measured; it is a proposal for the core spike.

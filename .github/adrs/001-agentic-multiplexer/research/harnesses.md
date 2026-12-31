# What the agent harnesses expose

Written 2026-12-20. Versions on this machine: Claude Code 2.1.353, Codex CLI 0.177.3, GitHub Copilot CLI 1.0.124-3, opencode 1.1.65. Gemini CLI is not installed here, so it is covered from its repo docs only.

How claims are graded: **measured** (I ran it on this machine, command given), **read** (I opened the primary page this session, URL given), **reported** (secondary source or search summary). Anything unmarked in a table is read from the page named in that section.

## Summary

- **Claude Code and Codex both give a wrapper official, supported ways to learn status, identity and resume, without reading the screen.** The two sets look alike: lifecycle hooks that run a command with JSON on stdin, a way to list live sessions, and a supported way to resume by id.
- **Claude Code has a supported JSON listing of live sessions: `claude agents --json`.** It returns pid, cwd, session id, name and a status (`idle` or `busy`, plus `waiting` with a reason for background sessions) for every interactive and background session. Measured: it matched the sessions that were running. The docs call polling it "the supported way to monitor sessions". This alone replaces most of a tmux status script.
- **Claude Code also writes `~/.claude/sessions/<pid>.json` per live process, with the tmux pane (`0:@4.%8`) in it.** A script can read it. It is not documented as an interface. Prefer `claude agents --json`, keep the file as a fallback.
- **Codex has a real protocol, `codex app-server` (JSON-RPC over stdio, WebSocket or a Unix socket), and `codex --remote <addr>` lets the normal terminal UI attach to one.** That is the strongest surface in this survey: a multiplexer could own one app-server, run each Codex pane as `codex --remote unix://...`, and get `thread/status/changed` (including a `waitingOnApproval` flag), turn events, interrupt and steer from the same connection. Marked experimental, not yet tested here.
- **Status needs three signals combined, because no single one is complete.** Hooks cover turn start, tool use, permission request and stop. The session listing covers liveness and idle/busy. The statusline payload carries context use, cost, rate limits, worktree and PR, but only runs while the UI is drawing. Known bugs: the Claude `Notification` hook does not fire in the VS Code extension and `idle_prompt` fires while background subagents still run (reported).
- **Transcript files are explicitly unstable.** Claude's docs say entry format "changes between versions"; Codex's docs say the transcript is "not a stable interface". Use them for search and indexing, never for live status.
- **Copilot CLI is a third lookalike** (hooks with the same event names in camelCase or PascalCase, `--acp`, `events.jsonl`, SQLite session store, a statusline script). **Agent Client Protocol (ACP) is the harness-neutral control protocol**, and all four harnesses can speak it (Claude and Codex through adapters). It is the right abstraction for "send a prompt and answer a permission", and the wrong one for "show me every session on the machine".
- **The simplest adapter shape is the one herdr publishes**: a pane reports `state` (idle, working, blocked), a resume command, and a release, with an increasing sequence number. Our adapters can be hooks that call one small CLI that does exactly that.

## 1. Claude Code

### Launching and identity

| Surface | What it gives | Grade |
| --- | --- | --- |
| `claude -n <name>`, `/rename`, `--resume <name>` | Name a session at start and resume by name. Unnamed sessions get an AI title and a default `dirname-xx` display name. | read, https://code.claude.com/docs/en/sessions |
| `--session-id <uuid>` | A wrapper can choose the session id up front, so it knows the id of the process it starts without any lookup. | measured, `claude --help` |
| `CLAUDE_CODE_SESSION_ID` env | Set in hooks, Bash tool and MCP subprocesses. Updated on `/clear`. | read, env-vars page |
| `--resume <id>`, `--continue`, `--fork-session`, `/branch` | Resume and fork. Each fork gets a new id. Two terminals resuming the same id write to one transcript and can lose messages. | read, sessions page |
| `claude -p`, `--output-format json\|stream-json`, `--input-format stream-json`, `--include-hook-events`, `--include-partial-messages` | Headless mode. The first stream event is `system/init` (model, tools, MCP servers, plugins, a `capabilities` array to feature-detect). | read, https://code.claude.com/docs/en/headless |
| `--settings <file-or-json>` | Extra settings for one launch. Hook entries merge across user, project, local, plugin and managed levels, so a wrapper can add its hooks per launch without editing `~/.claude`. | read (hooks page, merge rule) |
| `--bg`, `claude agents`, `attach`, `logs`, `stop`, `respawn`, `rm` | Background sessions hosted by a supervisor daemon. Sessions survive closing the terminal. Research preview. | read, https://code.claude.com/docs/en/agent-view; measured (`claude --help`) |
| `--worktree [name]`, `--tmux` | Native git worktree for a session. `--tmux` creates a tmux session for the worktree. | measured, `claude --help` |
| `--remote-control [name]`, `claude remote-control` | Drive a local session from claude.ai or the phone. Needs claude.ai login. Not available behind a custom `ANTHROPIC_BASE_URL`, Bedrock, Vertex or Foundry. | read, https://code.claude.com/docs/en/remote-control |

How a wrapper learns the id of a process it started: pass `--session-id` (best), or read the `SessionStart` hook payload, or match pid and cwd in `claude agents --json`. `/clear` and `/branch` change the id inside a running process, so the id is not fixed for the life of a pane. The `SessionStart` hook with `source` of `clear`, `resume`, `fork` or `compact` is how to follow it.

### Events out

**Hooks** (read, https://code.claude.com/docs/en/hooks). A hook is a command, an HTTP POST, an MCP tool call, a prompt or a sub-agent, run on a lifecycle event. All receive JSON with `session_id`, `transcript_path`, `cwd`, `permission_mode`, `hook_event_name`, `prompt_id` and, inside subagents, `agent_id`. There are about 35 events. The ones a multiplexer cares about:

| Event | Fires | Use for | Can block |
| --- | --- | --- | --- |
| `SessionStart` | start, resume, clear, compact, fork (`source`) | identity, new session id | no |
| `UserPromptSubmit` | prompt sent | state = working | yes |
| `PreToolUse` / `PostToolUse` / `PostToolUseFailure` | around each tool | "doing X" one-liner (tool name and input) | pre: yes |
| `PermissionRequest` | tool needs a decision | state = blocked, and a wrapper can answer allow or deny | yes, via a decision object |
| `Notification` | `permission_prompt`, `idle_prompt`, `agent_needs_input`, `agent_completed`, `auth_*`, `elicitation_*` and more | blocked and idle signals | no |
| `Stop` | turn ends | state = done. Payload has `last_assistant_message`, `background_tasks`, `session_crons` | yes (can force continue) |
| `StopFailure` | turn ends on API error (`rate_limit`, `authentication_failed`, `billing_error`, ...) | red state | no |
| `Interrupt` | user interrupted | back to idle | no |
| `SubagentStart` / `SubagentStop` | subagent lifecycle, with `agent_id`, `agent_type`, transcript path | per-session subagent count | stop: yes |
| `TeammateIdle`, `TaskCreated`, `TaskCompleted` | agent teams and task list | team view | yes |
| `CwdChanged`, `WorktreeCreate`, `WorktreeRemove` | folder and worktree changes | project and worktree label | worktree: yes |
| `PreCompact` / `PostCompact`, `PreModelSwitch` / `PostModelSwitch` | compaction and model change | context and model label | pre: yes |
| `SessionEnd` | `clear`, `resume`, `logout`, `prompt_input_exit`, `other` | release the pane | no |

HTTP hooks exist for nearly every event except `SessionStart` and `Setup` (command or MCP tool only). That matters: a daemon can receive hooks over loopback HTTP instead of forking a script per event, except for the one event that carries the new id. The `Stop` payload's `background_tasks` array is the official way to tell "turn ended but work is still running" from "really idle". Without it a script has to look for a Codex process in the folder.

Hook gotchas for a wrapper: child `claude -p` or SDK runs inherit the hooks and `TMUX_PANE` (guard on `CLAUDE_CODE_ENTRYPOINT`); `--bare` and `--safe-mode` skip hooks; `disableAllHooks` also turns off the statusline.

**Statusline script** (read, https://code.claude.com/docs/en/statusline). Claude Code runs a configured command and pipes it one JSON object on stdin. Fields: `session_id`, `session_name`, `transcript_path`, `model.id/display_name`, `workspace.current_dir/project_dir/added_dirs/git_worktree/repo.{host,owner,name}`, `cost.total_cost_usd/total_duration_ms/total_lines_added/removed`, `context_window.used_percentage/remaining_percentage/context_window_size/current_usage`, `rate_limits.five_hour` and `seven_day` (`used_percentage`, `resets_at`), `prompt_cache`, `effort.level`, `thinking.enabled`, `fast_mode`, `agent.name`, `pr.number/url/review_state`, `worktree.name/path/branch/original_cwd`, `vim.mode`, `version`, `prompt_id`. Rate-limit fields appear only for Pro and Max plans after the first API response. This is the only place context use, cost, PR and rate limits are given as numbers, so the multiplexer should install a statusline script that forwards the payload (see the contract below). Cost: it only updates while the UI renders, and there is exactly one statusline per user config (so the wrapper must wrap an existing one, not replace it, or use `--settings` for a per-launch override).

**OpenTelemetry** (read, https://code.claude.com/docs/en/monitoring-usage). Metrics and log events over OTLP, Prometheus (`:9464`) or console. Events: `user_prompt`, `tool_result`, `tool_decision`, `api_request`, `api_error`, `subagent_completed` and more, all tagged `session.id` and `prompt.id`. Cost, tokens, active time and lines-of-code counters. There is no file exporter, so a local collector would be needed. It is heavy for one machine and offers nothing the hooks and statusline do not, except exact token counts per request. Not recommended for v1.

**Terminal title and OSC.** Claude Code sets the terminal tab title to the session title, with a status glyph in front, unless `CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1`. It also reports working, waiting or done through "OSC 7501 Program Status Protocol", but only to a terminal that implements it, and inside tmux it asks tmux instead. (read, https://code.claude.com/docs/en/terminal-config.) I could not find the protocol spec anywhere (see open questions). If the spec is simple, a multiplexer that implements it gets status from Claude Code with no hooks at all. For notifications Claude Code sends a bell or iTerm2, Kitty or Ghostty notification sequences (`preferredNotifChannel`); inside tmux it needs `allow-passthrough on`.

**Transcripts.** `~/.claude/projects/<cwd with non-alphanumerics as ->/<session-id>.jsonl`, 30-day default retention (`cleanupPeriodDays`). The docs say the entry format is internal and changes between versions. Good for an index, bad for live state.

### Control in

- **Agent SDK** (TypeScript and Python, read https://code.claude.com/docs/en/agent-sdk/overview): runs Claude Code as a library, with `canUseTool` callbacks for permission answers, session resume and fork, and the same hooks. It starts its own process. It is for building an agent, not for steering a pane the user is typing in.
- **Stream-json input** (`claude -p --input-format stream-json`): a long-lived headless process that takes prompts on stdin. Same point: our own process, not an existing pane.
- **Cross-session messaging** (read, https://code.claude.com/docs/en/cross-session-messaging, v2.1.224+): every session binds a Unix socket (`/tmp/cc-socks/<pid>.sock`, measured in the registry file) and exports `CLAUDE_CODE_MESSAGING_SOCKET` and `CLAUDE_CODE_MESSAGING_TOKEN` to hooks and Bash. Claude has `ListAgents` and `SendMessage` tools. The docs describe it as a way for "a script or hook to post into a session", with a line of JSON and an optional auth line, delivered between tool calls or as a new turn when idle, subject to inbound controls (`crossSessionInbound`: accept, hold, refuse). It also supports "tell me when that session next goes idle or exits" subscriptions. This is the closest thing to "send a prompt to a running pane from outside" that is not typing keys. The wire format beyond what the page shows is not documented, and the registry file lists `peerProtocol: 1` and `peerFeatures` (not documented). Treat as promising, test in a spike.
- **Channels** (read, https://code.claude.com/docs/en/channels): an MCP server started with `--channels` that pushes events into a running session and can relay permission prompts. Research preview, needs claude.ai login, allowlisted plugins only unless `--dangerously-load-development-channels`, and the flag is not listed in `--help`. A fit for a "phone bridge", too unstable to build the core on.
- **Typing into the pane.** A multiplexer owns the pty, so it can always send keystrokes. It is the fallback for anything with no API (answering a permission dialog in a harness that has no hook for it). Fragile and invisible to the harness; use it last.
- **Interrupt:** SIGINT or Esc to the pty; in headless mode, a control message with the `interrupt_receipt_v1` capability (read, headless page).
- **Permission answers from outside:** the `PermissionRequest` hook can return allow or deny (with `updatedInput`, and `updatedPermissions` that persist a rule). A hook can also be an HTTP hook, so a daemon can hold the request open and decide. Note that a hook cannot override a deny rule.
- **A multiplexer offering an MCP server** so agents can open panes, name themselves, report status: supported, since Claude Code loads any stdio or HTTP MCP server from `--mcp-config` or a plugin. No special permission is needed. This is the herdr and cmux approach (they ship a CLI and a socket API plus a skill). The agent calls the tool voluntarily, so it is complementary to hooks, never a source of truth for status.
- **IDE protocol** (read, https://code.claude.com/docs/en/vs-code-settings): the VS Code extension runs a local MCP server over `ws://127.0.0.1:<random port 10000-65535>`, writes `~/.claude/ide/<port>.lock` (0600) with an auth token, and the CLI sends `X-Claude-Code-Ide-Authorization`. The CLI sends the selection and active file with each prompt; tools `getDiagnostics` and `executeCode` are exposed to the model. Gemini CLI uses the same idea (MCP over HTTP plus a port file in `$TMPDIR/gemini-ide-<uid>/`, read, its `ide-companion-spec.md`). A multiplexer that wants "open this file in the editor" or "send my selection" could act as an IDE companion by writing the lock file and serving MCP. Not needed for v1.

### Structure inside a session

| Thing | Visible from outside | How |
| --- | --- | --- |
| Subagents | count and type, live | `SubagentStart/Stop` hooks (id, type, transcript path); not listed as rows in `claude agents` |
| Background Bash and monitors, scheduled wakeups | at turn end | `Stop` payload `background_tasks`, `session_crons` |
| Background sessions (`--bg`) | fully | `claude agents --json --all`; states `working`, `blocked`, `done`, `failed`, `stopped`; `waitingFor` is one of permission prompt, input needed, sandbox request, worker request, dialog open |
| Agent teams | per teammate | `TeammateIdle` hook; teammates open as tmux or iTerm2 split panes (`teammateMode`), so a multiplexer will be the host of those panes. Needs `it2` for iTerm2. cmux has `cmux claude-teams` for the same reason (read, its README) |
| Worktrees | name, path, branch | statusline `worktree.*` and `workspace.git_worktree`; `WorktreeCreate` hook can supply the path (a multiplexer could own worktree creation) |
| Workflows, dynamic workflows | in the transcript and Remote Control | no hook list seen; not examined further |
| Cloud sessions (`--cloud`, `--teleport`) | by session id | list lives on claude.ai; `claude --cloud <id>` attaches. Not local files. |
| Plan, goal, PR | PR in the statusline and `claude agents` rows | `pr.*` fields |

So "visualise the features of each session" can be built from supported surfaces: model, effort, permission mode, context %, cost, repo, branch, worktree, PR and review state, subagent count, background task count, last assistant message, time since last turn.

### Usage and limits

Per session: statusline `cost`, `context_window`, and `claude -p --output-format json` for headless runs. Plan limits: statusline `rate_limits` (Pro and Max only, after the first API response). Account totals: `/usage` in the UI; `~/.claude/stats-cache.json` exists (measured, unread, internal). A statusline script can merge Claude plan limits with Codex plan limits.

### Plugins and extension points

A plugin can ship `hooks/hooks.json`, skills, agents, MCP servers and (on this version) "mods" that change the interface (read, hooks page and plugin docs). `--plugin-dir` loads one for a single launch. So the multiplexer can ship a Claude plugin that installs its hooks, its statusline forwarder and its MCP server, and the multiplexer can load it per launch with `--plugin-dir`, leaving the user's config untouched. Plugin hooks merge with user hooks, not replace them (read, hooks page line on plugin hooks). Open point: whether a plugin may set the statusline command (settings key `statusLine` is listed as "any file"; plugin-level statusline not checked).

### Stability

- Documented and versioned: hooks and their payloads, statusline payload, headless flags, `claude agents --json`, SDK, env vars, OTel.
- Research preview, may change: agent view and background sessions, channels, Remote Control details, cross-session messaging wire format.
- Internal and changing: transcript JSONL, `~/.claude/sessions/<pid>.json`, `~/.claude/jobs/<id>/state.json` (the docs say "not a stable interface, prefer --json"), `daemon/roster.json`.
- Known breakages (reported, issue titles at claudeissues.com which mirrors github.com/anthropics/claude-code): `Notification` hook never fires in the VS Code extension (#59718, #66482, #28774); `idle_prompt` fires while background subagents still run (#93672); `idle_prompt` reported to fire after every response in some versions and never in others (#8320, closed not planned); permission prompts do not fire on Windows 11 (#56936). All of these are `Notification` hook issues. `Stop`, `UserPromptSubmit` and `PermissionRequest` are the safer signals.

## 2. Codex CLI

### Launching and identity

| Surface | What it gives | Grade |
| --- | --- | --- |
| `codex [prompt]`, `codex resume [--last\|id]`, `codex fork`, `codex exec resume` | Start, resume, fork. Thread id is a UUIDv7 | measured, `codex --help` |
| `codex exec --json` | JSONL events: `thread.started` (with `thread_id`), `turn.started`, `turn.completed` (with token usage), `turn.failed`, `item.*`, `error` | read, https://developers.openai.com/codex/noninteractive |
| `codex queue --thread <id\|name> --message <text>` | Queue a message for an existing session. A first-party "send a prompt from outside" command. | measured, `codex queue --help`; not run |
| `codex agents` | "Agent command center to browse and switch sessions" (Codex's own session view). | measured, `--help` |
| `codex archive/unarchive/delete <id\|name>` | Session housekeeping, useful for pruning | measured, `--help` |
| `-p <profile>` | Layers `$CODEX_HOME/<name>.config.toml` over the base config | measured, `codex exec --help` |
| `--remote <addr>` | TUI attaches to an existing app-server (`ws://`, `wss://`, `unix://`) | measured; read in the app-server doc |

Naming: `thread/name/set` over the protocol; `session_index.jsonl` maps id to `thread_name` (measured; the same id appears several times as the name changes, last one wins). Resume by id or exact name.

### Events out

- **Hooks** (read, https://developers.openai.com/codex/hooks). Same shape as Claude's: `hooks.json` at `/etc/codex/`, `$CODEX_HOME/` or a trusted project `.codex/`, or inline `[hooks]` in `config.toml`. Events: `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `PreModelRequest`, `PostModelRequest`, `SubagentStart`, `SubagentStop`, `Stop`, `Interrupt`, `SessionEnd`. Common stdin fields: `session_id`, `transcript_path`, `cwd`, `hook_event_name`, `model`, `permission_mode`, plus `turn_id`. Handler types: command and `mcp_tool` (prompt and agent are parsed and skipped). Timeouts: 600 s, but `SessionEnd` and `Interrupt` get 1 s (max 3), so they must be fast. **Codex requires the user to review and trust every non-managed hook by hash; a changed hook is skipped until trusted** (`/hooks`, or `--dangerously-bypass-hook-trust`). That is a first-run step a multiplexer's installer must handle or explain. There is no `Notification` event; blocked is `PermissionRequest`. The payloads are close enough that one adapter can serve both.
- **`notify`** in `config.toml`: runs a program on `agent-turn-complete` only (read, config docs). Hooks supersede it for our purposes.
- **`tui.notifications`**: built-in terminal notifications as OSC 9 or BEL, "unfocused" or "always". (read)
- **OpenTelemetry**: `[otel]` table, OTLP log export of API requests, prompts, tool approvals and results, plus metrics. Off by default. Same verdict as Claude: too heavy for v1.
- **Statusline**: config has a `status_line` and an experimental `tui_extensions_statusline` feature, off here (measured, `codex features list`). Codex gives no statusline JSON payload like Claude's that I found. Context and token use come from `token_count` events in the rollout and from app-server events. Not read in detail.
- **Rollout files**: `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`, with `session_meta`, `turn_context`, `event_msg` (`task_started`, `token_count`, `turn_aborted`, `item_completed`), `response_item`. Includes subagent threads, with `forked_from_id`, `parent_thread_id`, `agent_nickname`, `agent_path`, `thread_source: subagent` (measured on one file). Docs say the transcript format is not stable.
- **State database**: `~/.codex/state_5.sqlite`, table `threads`: id, cwd, title, name, `tokens_used`, `git_sha`, `git_branch`, `git_origin_url`, `model`, `reasoning_effort`, `sandbox_policy`, `approval_mode`, `archived`, `is_pinned`, `project_id`, `attached_thread_parent_id`, `agent_nickname`, `first_user_message`, timestamps (measured with `sqlite3 -readonly`). This is by far the best index source for Codex sessions: one query gives every thread with branch and folder. It is internal (the filename carries a schema number, `state_5`), so isolate it behind one adapter function and prefer `thread/list` over the protocol when a server is running.

### Control in: app-server

`codex app-server` speaks JSON-RPC 2.0 (read, https://developers.openai.com/codex/app-server). Transports: stdio (default), a Unix socket (`--listen unix://`, default `~/.codex/app-server-control/app-server-control.sock`, which exists on this machine, measured), WebSocket (called experimental and unsupported). It is the interface the Codex VS Code extension uses. Methods a multiplexer would use:

- `thread/list` (stored threads with runtime status `notLoaded`, `idle`, `systemError` or `active` with `activeFlags` such as `waitingOnApproval`), `thread/loaded/list`, `thread/read`, `thread/turns/list`
- `thread/start`, `thread/resume`, `thread/fork`, `thread/name/set`, `thread/archive`, `thread/delete`
- `turn/start`, `turn/steer` (add input to a running turn), `turn/interrupt`
- notification `thread/status/changed` and `item/*`, `turn/*` streams
- `item/*/requestApproval` server requests, which a client answers (so approval from outside is first class)
- `thread/backgroundTerminals/list` and `terminate` (experimental): the background shells a session started, which a script otherwise has to detect by pgrep
- `hooks/list`, `skills/list`, `mcpServer/*`, `command/exec`, `process/spawn`

`codex exec --remote <addr>` also takes the address. A WebSocket on a non-loopback address is unauthenticated by default during rollout (read). There is also a TypeScript and Python SDK (`@openai/codex-sdk`: `startThread`, `resumeThread`) that wraps this, and `codex app-server generate-json-schema` / `generate-ts` produce the exact schema for the installed version (measured `--help`), which is how to avoid guessing. Experimental methods need `capabilities.experimentalApi: true`.

Whether the normal interactive `codex` already uses the control socket by default, and what happens to running sessions when the multiplexer's server restarts, is not known (no Codex process was running to inspect). It is the top Codex spike.

### Structure inside a session

Subagents: `SubagentStart/Stop` hooks and `attached_thread_parent_id` / `thread/spawn_edges` in the database (a `thread_spawn_edges` table exists, measured). Background terminals: app-server only. Worktrees: `~/.codex/worktrees` exists (measured) and there is a `thread_sections` and `projects` table, so Codex has its own grouping, which the multiplexer should read, not duplicate. Cloud: `--cloud`, `--env`. IDE: the VS Code extension talks to app-server (read, app-server page); I did not find a lock-file protocol like Claude's.

### Usage and limits

`turn.completed` usage in `exec --json`; `token_count` events in rollouts; `tokens_used` per thread in the database. Plan limits: no documented local surface found. Open question.

### Plugins and extension points

`codex plugin`, hooks bundled in a plugin (`hooks/hooks.json`, though the `plugin_hooks` feature flag shows as `removed`, measured, so read the current docs before depending on it), skills, MCP servers, `AGENTS.md`. A multiplexer would install its hooks into `$CODEX_HOME/hooks.json` and the user then trusts them once.

### Stability

Documented: hooks, `exec --json`, config, SDK. Experimental: app-server WebSocket, `remote-control`, background terminals, `experimentalApi` methods, `queue`. Internal: rollout JSONL, `state_5.sqlite`, `session_index.jsonl`. The CLI is moving fast: the version here is 0.177 and the sample rollout I read was written by 0.171, and the `migrate-rollouts` command exists because the history format changed to "paginated" (measured, `--help`). Expect format drift.

## 3. GitHub Copilot CLI (later priority)

- **Identity and resume:** `--session-id <id>` (set or resume), `-n <name>`, `-r/--resume`, `--continue`, `--connect [sessionId]` (connect to a remote session). (measured, `copilot --help`)
- **Headless:** `-p`, `--output-format json` (JSONL), `--usage-output-file`, `--share`. (measured)
- **ACP:** `copilot --acp` starts it as an Agent Client Protocol server. (measured)
- **Hooks** (read, https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-hooks-reference): JSON files in `.github/hooks/*.json` or `~/.copilot/hooks/`, event names in camelCase or PascalCase (the PascalCase form is compatible with VS Code's Copilot extension, with snake_case fields). Events: `sessionStart`, `sessionEnd`, `userPromptSubmitted`, `userPromptTransformed`, `preToolUse`, `permissionRequest`, `postToolUse`, `postToolUseFailure`, `agentStop`, `subagentStart`, `subagentStop`, `preCompact`, `errorOccurred`, `notification` (async, fire and forget). Handlers: command, HTTP (https required for pre-tool and permission hooks), prompt (only on `sessionStart`). Subagent hooks add `agentId`. Policy hooks can be deployed machine wide.
- **Statusline:** a `statusLine` command in `settings.json` plus a `footer` block of toggles (`showContextWindow`, `showQuota`, `showAiUsed`, ...). Payload not read.
- **Files:** `~/.copilot/session-state/<id>/{events.jsonl, workspace.yaml, checkpoints, ...}`. `workspace.yaml` has id, cwd, name, `user_named`, created and updated times. `events.jsonl` has typed events; the types seen in one session: `tool.execution_start/complete`, `assistant.turn_start/end`, `hook.start/end`, `permission.requested/completed`, `subagent.started/completed`, `session.compaction_start/complete`, `session.context_changed`, `session.model_change`, `session.shutdown`, `system.notification`, `abort`, `skill.invoked` (measured). A SQLite `session-store.db` with `sessions`, `turns`, `checkpoints`, `search_index` and `assistant_usage_events` tables (measured: names only). So Copilot ships its own full-text search index. `open-sessions-state.json` tracks which sessions are open with a `working` flag (measured).
- **Other:** `run/` holds a `ws.port` and `ws.token` (measured, names only), so a local WebSocket server exists; not read. OTel directory exists (`~/.copilot/otel`).
- **Stability:** hooks and ACP are documented; the files and database are internal. Copilot's CLI is versioned fast (1.0.96 to 1.0.124 in the data seen here).

## 4. Others, briefly

| Harness | Events out | Control in | Notes |
| --- | --- | --- | --- |
| **Gemini CLI** (110k stars, active, not installed here) | Hooks: `BeforeTool`, `AfterTool`, `BeforeAgent`, `AfterAgent`, `BeforeModel`, `AfterModel`, `BeforeToolSelection`, `SessionStart`, `SessionEnd`, `Notification` (`ToolPermission` only), `PreCompress`. JSON on stdin (read, its `docs/hooks/reference.md`) | ACP (`--acp`), IDE companion over MCP with a port file | Different event names, same idea. An adapter maps names |
| **opencode** (1.1.65 here, 234k stars) | `opencode serve` runs an HTTP server with an OpenAPI description (the docs list 217 operations, called experimental), event stream, plugins | `opencode attach <url>` attaches the TUI to a running server; `opencode run`, `opencode acp`, `opencode export <id>`, `opencode stats` (measured, `--help`; read, https://opencode.ai/docs/server/) | Same shape as Codex app-server: a server plus attachable UI, so a multiplexer can own the server |
| **Others on ACP** | the ACP page lists more than 50 agents including Cursor, Goose, Cline, Kimi, Qwen, Junie, Kiro, OpenHands (read, https://agentclientprotocol.com/overview/agents) | | Claude and Codex appear via adapters (`claude-agent-acp`, `codex-acp`), not natively |

## 5. ACP, the cross-harness protocol

Read, https://agentclientprotocol.com/protocol/overview. JSON-RPC 2.0, the client launches the agent as a subprocess. Methods: `initialize`, `session/new`, `session/load` (if the agent supports it), `session/resume`, `session/list` (optional capability), `session/prompt`, `session/cancel`, and the client-side `session/request_permission`. `session/update` notifications carry message chunks, tool calls, plans, mode changes, session info, usage, compactions and subagent sessions. Who speaks it: Zed, JetBrains and others as clients; Copilot CLI, Gemini CLI, opencode, Codex (adapter), Claude (adapter) as agents.

What it is not: it does not attach to an already running agent process, and the agent runs as a child of the client. So ACP suits a multiplexer that launches the agent headlessly and draws its own UI. It does not help a multiplexer whose job is to host the real terminal UI of Claude Code or Codex and show state around it. Since the real TUIs are wanted, with their keybindings, slash commands and plugins, ACP is not the core. It is the clean answer for the later "native window with a rich chat view" idea and for harnesses that have no terminal UI worth hosting. Do not build on it in v1.

## 6. How existing wrappers integrate

| Tool | Status signal | Resume | Control | What I found about breakage |
| --- | --- | --- | --- | --- |
| **cmux** (29k stars, Ghostty-based macOS app) | `cmux hooks setup` installs hooks into each agent and keeps a per-session store in `~/.cmuxterm/`; terminal escape sequences (OSC) for notifications; for Claude Code a cmux wrapper script. Supports about a dozen agents | hooks save the native session id, then resume on relaunch | CLI plus socket API: create workspaces and panes, send keys, scriptable browser | The repo has tests for hook session store recovery and "superseded cleanup" (code search), which suggests session-mapping drift is a real maintenance cost. Read: its README. Did not read issues. |
| **herdr** (56k stars, terminal multiplexer in Rust, "the runtime your coding agents live on") | A pane reports `idle/working/blocked` to the herdr CLI through env vars `HERDR_PANE_ID`, `HERDR_SOCKET_PATH` with a monotonic `--seq`; agents or their hooks call it | the agent reports its own resume command, and herdr re-runs it in the pane after a server restart; commands must be a bare name with at most 64 args | CLI and socket API, `herdr agent wait`, agents can spawn panes and prompt each other; a published skill file | The cleanest published contract (read, https://herdr.dev/docs/add-herdr-support/). Not checked: how it detects agents that do not report (it ships its own integrations for those). |
| **claude-squad** (9k stars) | Screen reading: runs each agent in its own tmux session on its own git worktree and watches pane content; `--autoyes` auto-accepts prompts | re-attaches tmux sessions | tmux send-keys | README: errors like "timed out waiting for tmux session". Screen scraping is the pattern we want to avoid. |
| **vibe-kanban** (29k stars) | Runs agents as child processes. Code search shows per-agent executors (claude, amp, cursor, droid) and a Codex executor with a JSON-RPC client, so Claude via stream-json and Codex via app-server | session ids kept in its own database | its own web UI | Reported only from file names. Not read in depth. |
| **Conductor** (Mac app) | Not public how. Workspace layer: one worktree and branch per task, runs Claude Code, Codex, Cursor Agent, opencode with the user's existing login | | | reported only (search summary). Internals could not be verified. |
| **Zed, JetBrains** | ACP: the editor launches the agent adapter and speaks the protocol | `session/load` | permissions through `session/request_permission` | by design; not tested |

The pattern across these: the ones that last (cmux, herdr) use **hooks that call a local CLI or socket**, and the one that scrapes the screen (claude-squad) is a thin tmux driver. Nobody I found relies on transcript files for live state.

## Surface by harness

E = exists, D = documented, S = stable (not research preview, not internal format). "-" means not found.

| Surface | Claude Code | Codex | Copilot CLI | Gemini | opencode |
| --- | --- | --- | --- | --- | --- |
| Lifecycle hooks (command) | E D S | E D S (trust step) | E D S | E D | plugins |
| HTTP hooks | E D S | - (mcp_tool only) | E D (https for permission) | - | - |
| Block or answer a permission from a hook | E D S | E D S | E D S | partial | via API |
| Choose the session id at launch | E D (`--session-id`) | - found | E D (`--session-id`) | - | - |
| List live sessions, supported | E D preview (`claude agents --json`) | E D experimental (`thread/loaded/list`, `thread/list`) | - | - | E (server API) |
| Per-process registry file | E, internal (`sessions/<pid>.json`) | - | `open-sessions-state.json`, internal | - | - |
| Statusline payload | E D S (rich) | experimental, not read | E, not read | - | - |
| Notify program | via hooks | `notify` (turn-complete only) | `notification` hook | `Notification` hook | - |
| OTel | E D S | E D | dir exists, not read | E | - |
| Transcript on disk | E, internal | E, internal (+ SQLite) | E, internal (+ SQLite) | E | E (`export`) |
| Headless with JSON events | E D S | E D S | E D | E | E (`run`) |
| Send a prompt to a running session | partial: cross-session socket (preview), channels (preview) | E D experimental (`queue`, `turn/steer`) | `--connect` (not read) | - | E (server) |
| Interrupt from outside | pty signal, headless control msg | E D (`turn/interrupt`) | - | - | E (server) |
| Server you attach a TUI to | partial (agent view, `attach`) | E experimental (`--remote`) | `--connect` (remote) | - | E (`attach`) |
| ACP | via adapter | via adapter | E native | E native | E native |
| IDE protocol | E D (lock file plus WebSocket MCP) | app-server | `ide/` dir, not read | E D (port file plus MCP) | - |
| Background work visible | `Stop.background_tasks`, `--bg` | app-server `backgroundTerminals` (experimental) | - | - | - |
| Terminal title or OSC | E D (title glyph, OSC 7501, bell and OSC notifications) | OSC 9 or BEL | - | - | - |

## What this means for the design

**The minimal contract the product relies on.** Keep it to four things per session, each with one primary source and one fallback.

1. **Identity.** Primary: the id we pass in (`claude --session-id <uuid>`; for Codex the id from `SessionStart` or `thread.started`). Fallback: hook `session_id`, then pid plus cwd matched against `claude agents --json` or the Codex `threads` table. Rule: a pane owns a harness kind, a cwd and a current session id that may change (`/clear`, `/branch`); update it on `SessionStart`.
2. **Status.** Three states, as herdr does: `working`, `blocked`, `idle`, plus `gone`. Primary: hooks (`UserPromptSubmit` and tool events mean working; `PermissionRequest` means blocked; `Stop` or `Interrupt` means idle; `SessionEnd` means gone). Cross-check on a slow timer with `claude agents --json` or the app-server `thread/status/changed`, so a lost hook cannot leave a pane stuck on working. Derive "working with background tasks" from `Stop.background_tasks`. Do not use `Notification` as the main signal.
3. **Resume.** A pane stores a resume command, not a session model: `claude --resume <id>` plus the launch flags it needs; `codex resume <id>`. Scripts beside tmux-resurrect do the same. After a restart the multiplexer re-runs it in the pane's cwd.
4. **Per-session detail.** From the Claude statusline payload (model, effort, context %, cost, repo, branch, worktree, PR, rate limits), from the last `Stop` payload (last message, background task count), and from subagent hooks (count). For Codex, from the `threads` row (branch, tokens, model, name) and, with a server, from `thread/read`. Show only what each harness provides; a missing field is blank, not guessed.

**A harness-neutral adapter, kept small.** One tiny CLI that the multiplexer ships, say `mux report`, called by every harness hook. It reads the harness's JSON from stdin and sends one line to the daemon's Unix socket:

```
report { pane, harness, session_id, state, resume_cmd, cwd, title?, detail{...}, seq }
```

Each harness gets about 30 lines of mapping (event name to state, fields to detail) and nothing else. The daemon needs no per-harness code beyond a `list()` fallback (Claude: `claude agents --json`; Codex: the `threads` table or `thread/list`). The pane id comes from an environment variable the daemon sets in each pane (like `HERDR_PANE_ID`), so a hook knows which pane it belongs to without any tmux query. This is what hooks that call a status script with a glyph do, minus tmux window names, plus a seq number so late events cannot overwrite newer ones.

**How the hooks get installed.** Claude Code: ship a plugin (or `--settings` JSON) and launch with it, so the user's own settings stay untouched and hooks merge in. Codex: write one `hooks.json` entry set and tell the user to trust it once; if there is such a file already, merge into it, do not replace. Make the installer idempotent and print exactly what it adds.

**Things to avoid.** Do not build on transcript files for status. Do not use OpenTelemetry in v1. Do not use channels or Remote Control as core (preview, login-bound, not available behind a custom base URL). Do not use ACP to host the real TUIs. Do not scrape the screen except as a debug aid.

**Things worth doing early because they are cheap.** (a) Look names up with `claude agents --json`. (b) Forward the statusline payload to the daemon from a wrapper of the current statusline. (c) Offer an MCP server later so agents can name themselves and open panes; it is additive.

**Where the product can go beyond tmux, using these surfaces.** A per-session card (model, context bar, cost, PR, worktree, subagents, background tasks, last message) is entirely supported. An approval queue ("who needs me", with the pending tool and its input, answerable from the queue) is supported through `PermissionRequest` hooks (both harnesses) and app-server approvals. Pending-input text is in the hook payload, so no screen reading is needed for "what is it asking".

## Open questions for spikes

1. **Hook latency and loss.** How late or wrong is hook-derived state against the screen over a working day, with and without `claude agents --json` as a cross-check? (This is the planned agent-state spike. Add: does `PostToolUse` async mode matter? How often does `Stop` miss when the user interrupts?)
2. **`claude agents --json` cost and cadence.** How long does one call take, does it start the supervisor daemon as a side effect, and can it run once a second for a month? (Measured once: it returned within the call and showed every live session, but I did not time it or check for a daemon.)
3. **OSC 7501.** What is the exact sequence? If a multiplexer announces support, does Claude Code then stop writing hooks-equivalent status and send the working, waiting, done signal on the pty? I could not find the spec; ask the Claude Code docs search or read the binary's strings, or test with a pty and log the bytes.
4. **Codex app-server as the host.** Can `codex --remote unix://...` run in a pane with the normal TUI, do two panes share one server, does `thread/status/changed` report `waitingOnApproval` reliably, and what happens to panes when the server dies? Compare with plain `codex` plus hooks.
5. **Cross-session socket.** Can a daemon post a prompt into a running idle Claude session through `CLAUDE_CODE_MESSAGING_SOCKET` (the wire format is only partly documented), and does `crossSessionInbound` block it by default for a non-child sender?
6. **Folder moves.** Does a Claude session resume after its folder is moved or deleted (docs: "resumes in your current directory" if the worktree is gone; transcripts are keyed by cwd path)? Does `/cd` do the "upgrade a throwaway session" move for us? Does Codex survive it (its database stores `cwd`)? This decides the throwaway-to-kept design.
7. **Hook trust in Codex.** What does the user see on first launch with a new hook, and can the installer record trust itself?
8. **Statusline coexistence.** Can the multiplexer get the statusline JSON without replacing the user's statusline, for example by wrapping it, or by setting it per launch with `--settings`? Does a plugin's statusline apply?
9. **Codex plan limits and context use** with no statusline payload: where do they come from locally?
10. **Copilot** `run/ws.port` server and `--connect`: what are they, and is there a status surface better than hooks?
11. **Session list for Codex without a server:** is the `threads` table safe to read while Codex writes it (WAL mode; I only opened it read-only for a count and schema)?

## Not done / could not read

- I read the Claude Code, Codex, Copilot and ACP docs listed above, via `curl` and `WebFetch`. I did not read the Claude Code "workflows", "mods" or "plugins" pages in full, the Copilot statusline payload, the Copilot `--connect` and `run/ws.*` mechanism, the opencode plugin and event docs, or the Codex SDK page past its first screen.
- Nothing was run against live hooks: I read configuration and docs, called `claude agents --json`, read `~/.claude/sessions/*.json`, and queried the Codex and Copilot databases read-only. No hook latency, no app-server, no cross-session socket and no OSC was exercised.
- I did not start `codex app-server` or `opencode serve`.
- Search summaries only (reported): the Notification hook bug list (titles from claudeissues.com, whose pages I did not open) and Conductor's behaviour. vibe-kanban and cmux internals come from GitHub file listings and READMEs, not source reading. Gemini CLI was not run.
- The OSC 7501 spec: not found by search (one query). Only the Claude Code docs page mentions it.
- Windows and Linux behaviour was not considered; this machine is macOS.

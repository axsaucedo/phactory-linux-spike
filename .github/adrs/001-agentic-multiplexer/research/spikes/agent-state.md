# Spike: where agent state comes from

**Update after the follow-up round (OSC 7501).** There is a better primary source than any of the ones below: both agents report their own status to the terminal with OSC 7501 when the pty is ours. Measured in a raw Python pty with no tmux: Claude Code 2.1.353 sends `OSC 7501 ; ?` at startup and emits records only if the terminal answers that probe; `TERM` and `TERM_PROGRAM` made no difference (xterm-256color, xterm-ghostty, xterm-kitty, iTerm.app all silent without an answer). Codex 0.177.3 emits records with no probe at all. The records arrived first or tied with the fastest other source in every transition (working, blocked permission, blocked question, done, idle on interrupt, clear on exit), typically 0.05 to 0.2 s before the hooks. Claude's records also carry the question or the permission text and a child record per background shell. So the conclusion is: OSC 7501 primary, session file and hooks as cross-checks and for what 7501 does not carry (session id, pid, crash, Codex background). Details in "Follow-up: OSC 7501 in a pty we own" and the rewritten state machine section.

**Summary (first round).** The hypothesis mostly held, but not in the form it was stated. For Claude Code (2.1.353) the best single source is not the hooks: it is the `status` field Claude Code already writes into its per-process session file (`~/.claude/sessions/<pid>.json`), which took the values `busy`, `waiting`, `idle` and `shell` and changed within about 0.3 s of the screen in every scenario. Hooks add what the file cannot say: whether "waiting" is a permission prompt or a question, which tool is running, and the list of background tasks at the end of a turn. For Codex CLI (0.177.3) there is no session status file; hooks plus the rollout file tail (`task_started`, `task_complete`, `turn_aborted`) give the same states, with permission prompts reported in under 0.1 s. Hooks were late on the "started working" edge (0.3 to 1.7 s for Claude, up to 3 s on Codex's first prompt), which matters little because the user just pressed Enter. They were on time (under 0.5 s, often before the screen) for every edge that matters: waiting on a permission, waiting on a question, finished. Neither harness reports a crash; a liveness check on the pid is required. Background work is visible only partly: Claude reports it (file status `shell`, `background_tasks` in the Stop payload), Codex does not, beyond its rollout and the process tree. A multiplexer can do all of this without reading the screen, as long as it sets an env var at spawn and installs one small hook per harness.

## Hypothesis

Hooks plus session files give correct agent status (working, waiting on the user, waiting on a permission, finished/idle, background work still running) within one second, for Claude Code and Codex CLI, without reading the screen.

## What scripts on hooks run into

Hooks of Claude Code and Codex can call a script that writes the state into a tmux option for each pane. Four things have to be worked around:

- Child `claude -p` runs inherit the hooks and `TMUX_PANE` and would overwrite the parent's state, so the script has to exit unless `CLAUDE_CODE_ENTRYPOINT` is `cli`. This spike confirmed the problem is real (scenario S9).
- On Stop, "is something still running?" needs a scan of all `codex` processes by folder, because Codex background processes get reparented to pid 1. Two sessions in the same folder are indistinguishable.
- When Codex runs inside the app-server (hook parent is `codex app-server`), the hook has no pane, so the script has to remember the pane for each session id.
- "Waiting on you" from the Claude `permission_prompt` notification arrives about 6 s after the prompt is visible, and it also fires for questions (AskUserQuestion), so a question shows as a permission. Measured here.

## What I ran (all measured)

Everything ran on a private tmux server (`tmux -L agentstate`), in throwaway projects under the worktree's `./tmp`. Code is in `spikes/agent-state/`:

- `setup.sh` writes `tmp/proj-claude/.claude/settings.json` and `tmp/proj-codex/.codex/hooks.json`, registering `rec.py` for every hook event of each harness.
- `rec.py` is the hook: it appends one JSON line per event (timestamp, event, session id, tool, notification type, agent id/type, background task list, parent pid, `TMUX_PANE`, `CLAUDE_CODE_ENTRYPOINT`).
- `poll.py` polls every 100 ms (an effective 0.2 to 0.4 s per cycle) and logs changes in: Claude session files and transcript tail, Codex rollout tail, the pane screen via `capture-pane` (ground truth), and the process tree under each pane.
- `drive.sh` sends keys to my own panes and writes scenario marks into the log. `state.py` is the state machine; `latency.py` and `timeline.py` compare it with the screen.
- Outputs: `latency-results.txt` (per scenario, screen time and the delay of each source) and `timeline-hooks-and-files.txt` (every hook and file change, with the derived state).

Claude was started as `command claude --setting-sources project,local --model claude-haiku-5-5 --permission-mode default`. Two things here matter for anyone repeating this: an interactive `claude` may be a shell function that passes settings (hooks included) through `--settings`, so `command claude` is needed; and `--setting-sources project,local` keeps user-level hooks (and their macOS notifications) out. Codex was started as `env -u TMUX codex --dangerously-bypass-hook-trust -c 'projects={"<proj>"={trust_level="trusted"}}' -c model_reasoning_effort=low -s read-only -a on-request`. Project hooks in `.codex/hooks.json` only load in a trusted project and only run once trusted (hashes stored in the user's `config.toml`); the per-invocation `-c` override and the bypass flag avoided writing trust into the config. Unsetting `TMUX` made global Codex hooks (which still load) exit immediately.

Hook docs read: https://code.claude.com/docs/en/hooks (event list, Notification matchers, Interrupt, StopFailure). The Codex docs page (learn.chatgpt.com/docs/hooks) was behind a Vercel bot check for curl, so I read the event list from the source tree instead (`gh api repos/openai/codex/contents/codex-rs/hooks/src/events`: session_start, user_prompt_submit, pre_tool_use, permission_request, post_tool_use, compact, stop, interrupt, session_end, model_request). Codex has no Notification event and no SubagentStart; SubagentStop exists.

## Results

Delay is source time minus the time the screen showed the change; negative means the source was first. Screen sampling is every 0.2 to 0.4 s, so treat numbers as plus or minus 0.3 s. "File" is the Claude session file `status` for Claude, the rollout tail for Codex. Full numbers in `latency-results.txt`.

| Scenario | Claude Code: hooks | Claude Code: session file | Codex: hooks | Codex: rollout |
|---|---|---|---|---|
| Prompt that just answers | correct; working late +0.7 s, idle -0.2 s | correct; within 0.1 s | correct; working late +3.0 s on first prompt (SessionStart fires lazily at the first prompt), idle -0.04 s | correct; within 0.2 s |
| Tool call | correct; working +0.9 s late | correct | correct; working +0.6 s | correct |
| Permission prompt | correct via PermissionRequest +0.5 s; the `permission_prompt` notification is +6 s | `waiting`, -0.06 s, but cannot say permission vs question | correct via PermissionRequest, -0.07 s | nothing (no record while waiting) |
| Question to the user | correct only by treating PreToolUse AskUserQuestion as "waiting on user" (-0.4 s); PermissionRequest and `permission_prompt` also fire ~5 s later and would mislabel it | `waiting`, -0.3 s | not applicable (no question tool in default mode) | - |
| Long-running tool (sleep 12) | correct: working throughout, idle -0.35 s | correct | correct | correct |
| Background shell outliving the turn | correct idle at Stop; Stop payload lists the running shell in `background_tasks`; nothing fires when it ends, but Claude starts a self-started turn (UserPromptSubmit) to report it | correct and best: status `shell` while it runs, `busy` for the self-started turn, then `idle` | wrong for background: Stop says idle, no hook mentions the running process | partial: an `item_completed` CommandExecution record appears when it ends, nothing clear at start |
| Subagent | correct: SubagentStart/SubagentStop carry agent id and type; the Agent tool returned at once (background agent), then a self-started turn | correct (busy then idle, no subagent detail) | correct as "working": PreToolUse spawn_agent / wait_agent, SubagentStop; no SubagentStart | the subagent gets its own rollout file |
| Interrupt (Escape) | correct: Interrupt hook, +0.5 s after the file | correct: idle (flashed `shell` for 0.2 s) | correct: Interrupt hook -0.4 s; but the interrupted foreground command kept running as a "background terminal" and no hook says so | correct: `turn_aborted` |
| Kill -9 of the agent | no event; state stays "working" forever | the file stays, stuck at `busy`, until a new Claude process cleans it up; a `kill(pid, 0)` check detected death in 0.2 s | no event | no record |
| Headless child (`claude -p` / `codex exec`) started by the session | its hooks fire with the same `TMUX_PANE` and its own session id; mistaken for the parent unless filtered on `CLAUDE_CODE_ENTRYPOINT=sdk-cli`; filtered correctly | the child writes its own session file with `kind: interactive` (!), `entrypoint: sdk-cli` and the same pane; filter on entrypoint | child hooks did not fire in my run (its project was not trusted); it writes its own rollout with the same cwd | separate file, separate id |
| Clean exit | SessionEnd, file removed | file removed | SessionEnd fires even with no prompt sent | - |

Summary per state, against "within one second without the screen":

- **Waiting on a permission:** held for both. Claude: session file or PermissionRequest. Codex: PermissionRequest.
- **Waiting on the user (a question):** held for Claude only via PreToolUse on AskUserQuestion. Not tested on Codex.
- **Finished / idle:** held for both, usually before the screen redrew.
- **Working:** late for hooks (up to 1.7 s Claude, 3 s Codex first prompt); on time from Claude's session file and Codex's rollout (`task_started`).
- **Background work still running:** held for Claude (file status `shell`, `background_tasks`). Did not hold for Codex from hooks; needs the process tree or rollout.
- **Gone / crashed:** no harness reports it. Needs a pid liveness check.

## Follow-up: OSC 7501 in a pty we own (measured)

OSC 7501 is a draft "Program Status Protocol" (revision 0.4, read by the notifications research at control-codes.page/proposals/osc-7501; I re-read the probe and reply format there this session). A program writes `ESC ] 7501 ; state=<idle|working|blocked|done|error|clear> : kind=... : app=... : msg=<base64> : id=<child> ST` and the terminal keeps one record per id.

**How I ran it.** `ptyrec.py` forks the agent into a pty of its own (160x45, no tmux, `TMUX`, `TMUX_PANE`, `TERM_PROGRAM`, `ITERM_SESSION_ID` and `LC_TERMINAL` unset), answers the queries a terminal must answer (DA1, DA2, cursor position, OSC 10/11 colours, DECRQM, XTVERSION; it stays silent on the kitty keyboard query), optionally answers the 7501 probe with `OSC 7501 ; ? : states=idle,working,done,blocked,error : kinds=permission,question,auth ST`, drives a scripted scenario and logs every OSC sequence next to the hook events and the session file. Same isolation as before: the throwaway projects, `--setting-sources project,local` for Claude, per-invocation `-c` trust and `--dangerously-bypass-hook-trust` for Codex. `~/.codex/config.toml` had the same md5 before and after this Codex run. Merged timelines are in `agent-state/osc7501-results.txt`; `osc_timeline.py` prints them.

**Gating.** Claude Code sends `OSC 7501 ; ?` together with DA1, XTVERSION and the kitty keyboard query about 1 s after start. With the probe answered it emitted records; without an answer it emitted none, in all four `TERM` / `TERM_PROGRAM` combinations tried (xterm-256color; xterm-ghostty with TERM_PROGRAM=ghostty; xterm-kitty; xterm-256color with TERM_PROGRAM=iTerm.app). With a fake `TMUX` variable pointing at a socket that does not exist, it still probed the pty and emitted once answered, so "inside tmux it asks tmux" depends on a reachable tmux, not on the variable alone (one run). Codex never probed: it emitted from the first frame with no answer, as its source suggests. Codex also emits a second status sequence, OSC 21337 (`status=Idle;indicator=#00d75f;...`), whose owner I did not identify, and OSC 8 hyperlinks.

**What the records carry.**

| | Claude Code | Codex |
|---|---|---|
| Root states seen | idle (start), working, blocked, done (turn end), idle (after Esc), clear (exit) | idle, working, blocked, done (turn end), idle (next prompt typed, after Esc), clear (exit) |
| `app` | `claude-code` | `codex` |
| `kind` on blocked | `permission`, `question` (AskUserQuestion correctly a question) | `permission` |
| `msg` | yes: the current tool's description ("Writing b.txt"), the permission ("approve Write: <path>"), the question with options ("answer: Do you prefer red or blue? (Red · Blue)"), "1 shell still running" | none |
| Child records | yes: a background shell gets `id=<task id>` with `title`, and `state=clear:id=<task id>` when it ends | none, neither for background terminals nor for approvals in this run |
| Background after the turn | root stays `working` with msg "1 shell still running" until the shell ends | root goes `done`; background terminal not reported |

**Latency** (one run each; source time minus the 7501 record; positive means later than 7501):

| Transition | Claude: session file | Claude: hook | Codex: hook |
|---|---|---|---|
| working (prompt sent) | +0.03 to +0.10 | UserPromptSubmit +0.07 to +0.26 | UserPromptSubmit +0.4 to +1.2 (SessionStart is lazy) |
| blocked permission | +0.06 | PermissionRequest +0.05; Notification +6.05 | PermissionRequest -0.02 |
| blocked question | +0.11 | PreToolUse AskUserQuestion -0.01 | n/a |
| done / idle at turn end | +0.01 to +0.08 | Stop -0.01 to -0.06 (the record follows Stop) | Stop -0.02 to -0.13 |
| idle after Esc | +0.05 | Interrupt +0.08 | Interrupt -0.02 |
| exit | file removed | SessionEnd +0.05 | SessionEnd -0.54 (clear came after) |

All three are within about 0.1 s of each other for Claude, so for Claude the choice is about what each carries, not speed. For Codex, 7501 is up to 1.2 s faster than the hooks on the working edge and equal elsewhere.

**What 7501 does not give** (measured unless marked): the session id (needed to resume), the agent's pid (needed for crash detection and to ignore headless children), a crash (a killed process sends nothing; the spec makes the terminal drop `working`/`blocked` on process exit, which a multiplexer can do because it owns the child; not run), Codex background terminals, Claude subagent child records (not tested in this round), and `StopFailure` / `error` (not triggered). Headless children: a `claude -p` started inside the pane writes to its own stdout, which is captured by the parent's tool call, not the pane, so it should not reach the pane's 7501 stream; not tested in this round.

## Follow-up: `claude agents --json` (not run)

The CLI help says `--json` prints "active sessions (interactive and background) as a JSON array and exit". The agent-view docs (read: https://code.claude.com/docs/en/agent-view) list the fields: `cwd`, `kind`, `startedAt`; `pid` and `status` (`busy`, `waiting`, `idle`) while the process lives; `waitingFor` (`permission prompt`, `input needed`, `sandbox request`, `worker request`, `dialog open`); `state` for background sessions. That makes it the documented face of the same `status` the session file holds, plus a `waitingFor` reason. The docs say the supervisor starts "the first time you background a session or open agent view" and do not say whether `--json` starts it. `claude daemon status` (measured, 0.22 s, read-only) reported the supervisor not running and its control socket unreachable. Because `--json` might start a supervisor that is not running now, I did not run it, as instructed. To settle it safely: run it once with the owner present and check `claude daemon status` and the log before and after.

## The state machine (rewritten after the follow-up)

**Primary source and cross-checks, per harness:**

- **Claude Code:** primary is OSC 7501 on the pty we own (we must answer the probe). It gives working / blocked permission / blocked question / done / idle / clear, the human message, and background shells as child records. Cross-checks: the session file (`~/.claude/sessions/<pid>.json`) gives the session id, pid, pane and a second opinion on status within 0.1 s; hooks give tool names, `background_tasks` at Stop, subagent start/stop and `StopFailure`. If a pane never answers the probe (an old Claude, or the agent started under another terminal), fall back to session file plus hooks as in the first round.
- **Codex:** primary is OSC 7501 (no probe needed) for working / blocked permission / done / idle / clear. Cross-checks: hooks, which also give the session id, the pid (hook parent) and tool names, and the rollout file for turn start and background command completion. Background terminals come only from the process tree under the agent pid.
- **Both:** the multiplexer's own knowledge that the child process exited overrides everything (gone; drop `working`/`blocked` as the spec says).

**Mapping.** One state per pane, taken from the 7501 root record when the pane has sent one:

- `working` -> working; `blocked` -> waiting_permission or waiting_user by `kind`; `done` -> finished (unseen until the user looks); `idle` -> idle; `error` -> error; `clear` -> no agent. Child records in `working` -> the background flag.
- Without 7501, the first-round hook mapping below applies, with the session file for Claude's coarse state.
- Process exit -> gone, whatever the last record said.

First-round hook mapping, kept as the fallback (implemented in `state.py`):

- `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`, `PreCompact`, `PostCompact` -> **working**. Exception: `PreToolUse` with tool `AskUserQuestion` (Codex: `request_user_input`) -> **waiting_user**.
- `PermissionRequest` -> **waiting_permission** (unless the tool is a question tool). Claude `Notification`: `permission_prompt` -> waiting_permission only if not already waiting_user; `elicitation_dialog`, `agent_needs_input` -> waiting_user.
- `Stop`, `StopFailure`, `Interrupt` -> **idle**. `SessionEnd` -> **gone**.
- Ignore events whose `CLAUDE_CODE_ENTRYPOINT` is not `cli` (headless children), and events from Claude's internal helper agent (a `SubagentStop` with an `agent_id` but empty `agent_type`, which fires after every turn).
- Background is a separate counter, not a state: Claude `SubagentStart`/`SubagentStop` with a type, plus `background_tasks` on Stop; Codex has no equivalent.
- Override everything with **gone** when the pid is dead (Claude: pid from the session file, guarded by its `procStart` against pid reuse; Codex: pid is the hook's parent process).
- For Claude, prefer the session file `status` for the coarse state (`busy` working, `waiting`, `idle`, `shell` idle-with-background) and use hooks only to refine "waiting" and to name the tool.

Cases it cannot tell apart, and what would resolve each:

- **Finished vs waiting for a reply.** Both are "idle" (7501 `done`) to every source. Only the content tells: `last_assistant_message` in the Stop payload (both harnesses) ends with a question or not. A cheap heuristic, or let the user mark it. Not tested.
- **Codex background terminals.** Codex runs commands in "background terminals" even in the foreground, and an interrupted command keeps running. Resolve with the process tree under the agent pid (children that are not its MCP servers or helpers), or the app-server protocol, which was not tested.
- **Question vs permission from the Claude session file alone.** Both are `waiting`. Resolve with the PreToolUse tool name.
- **Background work finishing in Claude.** No hook fires when a background shell ends; the file goes `shell` -> `busy` (a self-started turn) -> `idle`. Watching the file resolves it, and so does the 7501 child record (`clear:id=<task>`).
- **Two Codex sessions in one folder.** Matching by folder cannot separate them; the hook's parent pid can.

## What must be installed

- **Claude Code:** one hook command for about eight events (`UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `Notification`, `SubagentStart`, `SubagentStop`, `Stop`, `StopFailure`, `Interrupt`, `SessionEnd`), installed as a Claude plugin (plugins can carry hooks, and the owner can enable or disable it cleanly) or written into user settings. Plus a reader for `~/.claude/sessions/*.json`, which needs nothing installed. The session file `status` field and its values are not documented anywhere I found: treat it as an internal format that may change, and keep hooks as the fallback.
- **Codex:** a hook entry in `~/.codex/hooks.json` (or a Codex plugin's bundled hooks; `codex-rs/plugin/src/bundled_hooks.rs` exists, not tested), which the user must trust once through `/hooks`. Plus a reader for the rollout files in `~/.codex/sessions/YYYY/MM/DD/`.
- **The hook itself must be fast.** Codex shows "Running hooks" and waits: my Python recorder took 0.45 s per call because it shelled out to `ps` (measured with `time`), and that delay was visible. The real hook should only write one line to a socket or file and exit (a tiny binary or `printf | nc -U`), with `async` where the harness allows it.

## How the multiplexer knows which pane a session belongs to

Set an env var at spawn (for example the multiplexer's own pane id, as tmux does with `TMUX_PANE`). Measured: both harnesses pass the environment through to their hooks, so the hook can report the pane with every event; Claude also records `tmux: "<session>:@<window>.%<pane>"` in its session file when inside tmux. The catch is inheritance: every process started inside the pane carries the same var, including headless children (`claude -p`, `codex exec`) and agents those start. So each event needs the pane id **and** the agent's pid (the hook's parent pid), and the multiplexer should own the rule "the session in this pane is the one whose process is the pane's direct child, or the first interactive one to start there". The tty (`pane_tty`) gives the same answer for processes in the foreground, but not for app-server-run sessions, whose hooks run outside any pane (the owner's script handles this with a state file; not reproduced here).

## Stability concerns

- The Claude session file and its `status` values (`busy`, `waiting`, `idle`, `shell`) are undocumented and could change in any release. Claude Code ships often (2.1.353 at the time).
- The hook event lists differ between harnesses and change across versions (Claude listed 35 events on the docs page read this session; Codex lacks Notification and SubagentStart).
- Claude fires `PermissionRequest` for AskUserQuestion: a behaviour that looks like a quirk and could change.
- Hooks are synchronous by default in Codex; a slow hook slows the agent.
- A killed Claude leaves a stale `busy` file until the next Claude start cleans it.
- Codex trust is per hook hash: changing the hook command means the user must trust it again.
- OSC 7501 is a draft by one author (revision 0.4). Claude's emission depends on our probe answer, so a change in how it probes (or a DA1 reply arriving first) would silence it; keep the hook path working as the fallback and alert when a pane running Claude never sends a record.

## Passive recorder

`passive.py` reads `~/.claude/sessions/*.json` and a tmux server's `@agent_status` per pane every second and logs changes to `tmp/passive.jsonl`. It writes nothing else. It shows how often a status from hooks disagrees with what Claude itself reports, and by how long. It does not record Codex, and it has no screen ground truth.

## Not tested / could not read

- A full working day of real data: the passive recorder has just started; no counts yet.
- Codex question prompts (`request_user_input`, plan mode), Codex app-server protocol events and its `notify` setting, Codex plugin-bundled hooks, and Codex sessions running under the app-server.
- Claude `StopFailure` (API errors), compaction, `Elicitation` (MCP input), agent teams, `--resume`, and the statusline payload as a source.
- OSC 7501 for: Claude subagents, `StopFailure` / `error`, a `claude -p` child inside the pane, a kill, Codex approvals of other types (child records per approval were not seen), and through tmux. `claude agents --json` (not run, see above). Each 7501 scenario ran once.
- The Codex hooks docs page directly (bot check on curl); the event list came from the source tree instead, so payload fields for Codex are as observed, not as documented.
- Each scenario ran once; latencies are single samples.

## What this means for the design

- **(Follow-up) Make OSC 7501 the primary source.** The multiplexer answers the `OSC 7501 ; ?` probe in every pane and keeps the records per pane; that alone gives all states for both agents with no install. Add the session file reader (Claude) and the small hook (both) only for session id, pid, tool names and Codex background work, and as the fallback when a pane sends no records.
- (First round, now the fallback) Build the state layer on files the harnesses already write, with hooks as refinements. For Claude: the session file for the coarse state and pid, hooks for permission vs question and tool names. For Codex: hooks for states, the rollout for "turn started" and background completion, and the process tree under the agent pid for background terminals.
- Ship one tiny, fast hook per harness as a plugin, that only forwards the event plus the pane env var and parent pid to the multiplexer's socket. Never do work inside the hook.
- The multiplexer sets a pane id env var at spawn and treats the first interactive agent process in the pane as the owner; ignore `sdk-cli` entrypoints and other children.
- Always run a pid liveness check; no harness tells you it crashed.
- Do not rely on the `permission_prompt` notification for "waiting on you": it is 6 s late and wrong for questions. A mark for "waiting" should hang on `PermissionRequest` plus `PreToolUse` on AskUserQuestion.
- Do not try to tell "finished" from "asked me something in prose" automatically in round 1; show the last message instead and let the user decide.
- No screen reading was needed for any of the five states. It stays useful only as a test oracle, as in this spike.

# Knowing when an agent needs you

Research page for round 1, track `notifications`. Written 2026-12-20. Evidence grades: **measured** (I ran it), **read** (I opened the primary page this session), **reported** (search summary or secondary source, not opened).

## Summary

- **The big finding: the status problem is being solved at the terminal layer.** A draft protocol, OSC 7501 "Program Status Protocol" (author Mitchell Hashimoto, revision 0.4, October 2026), lets a program tell its terminal "I am `working` / `blocked` (permission, question or auth) / `done` / `error` / `idle`". Claude Code (from 2.1.295) and Codex (from rust-v0.163.0) already emit it. cmux, iTerm2, kitty, Orca, Rex and others read it. tmux refuses to (the maintainer closed two requests). A multiplexer we build is a terminal from the agent's point of view, so if it answers the protocol it gets agent status with no hooks, no scripts and no screen reading.
- **Hooks are still needed for three things OSC 7501 does not carry**: knowing which session id is in which pane (for resume), the one-line message ("what is it asking"), and background work still running. Claude Code's Stop hook now lists `background_tasks`, which gives the rule "a session with a background worker counts as working".
- **Reading the screen to guess state is the part that breaks.** herdr, the closest competitor, does it and has roughly a dozen open issues where a blocked agent shows as idle or done. Everyone who ships reliably uses events, not pixels.
- **Two of the usual signals are late by design.** Claude's `permission_prompt` notification fires only after the prompt has waited about 6 seconds, and `idle_prompt` only 60 seconds after the turn ended. The immediate signals are the `PermissionRequest` and `Stop` hooks, or OSC 7501.
- **The best-run products agree on the same small shape**: a per-pane state, roll-up by the most urgent state, a list sorted by urgency, a "seen" bit that clears when you look, and no desktop notification for the pane you are looking at. Noise comes from duplicates (two paths firing for one event), false "needs you" while background work runs, and stale alerts that are never withdrawn. The design below is built to avoid those three.

## 1. What scripts on tmux can do

Hooks of Claude Code and Codex can call a script that puts a glyph into the window name. That gives one mark for a window, also when two agents share it. A Codex hook carries no pane id, so the script has to remember which pane a session was typed into. What stays missing: the "seen" bit, a list ordered by waiting time, a rule about the pane in front of you, an "error" or "rate limited" state, and snooze.

## 2. The signals: what states matter and how each harness exposes them

### The states

| State | Why it matters | Interrupt or only mark |
|---|---|---|
| working | Nothing to do. Do not notify. | mark |
| blocked: permission | Agent stopped on an approval. Costs the most idle time per minute. | interrupt (after a short grace, see section 9) |
| blocked: question | Agent asked you something that only you can answer. | interrupt |
| blocked: auth | Login or credential needed. | interrupt |
| done (unseen) | Finished with a result you have not looked at. | mark; interrupt only if you are away |
| error / failed | API error, crash, max output tokens. | interrupt if unattended work, else mark |
| rate-limited | Special error: it will resume by itself at a known time. | mark with a countdown, no interrupt |
| idle (seen) | Waiting for your next prompt and you know it. | nothing |
| background work running | Parent looks idle but a child is working. Must read as working. | nothing |
| stuck or looping | Working for a long time with no progress. | no harness reports it; derived (section 9) |

### Claude Code (read: code.claude.com/docs/en/hooks.md, agent-view.md, terminal-config)

- **Hook events** that carry state: `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PermissionDenied`, `PostToolUse`, `PostToolUseFailure`, `Notification`, `SubagentStart`, `SubagentStop`, `Stop`, `StopFailure`, `Interrupt`, `TeammateIdle`, `PreCompact`/`PostCompact`, `SessionStart`, `SessionEnd`, `Elicitation`. Every event gets `session_id`, `transcript_path`, `cwd`, `permission_mode`, and `agent_id` when it comes from a subagent.
- **`Stop`** fires when the main agent finishes responding, not on a user interrupt (there is a separate `Interrupt` event). It carries `last_assistant_message` and `background_tasks` (id, type, status, description of in-flight work) and `session_crons`. This is the field that settles the "parent idle but child working" case.
- **`StopFailure`** fires instead of `Stop` on an API error, with an `error` of `rate_limit`, `authentication_failed`, `billing_error`, `invalid_request`, `server_error`, `max_output_tokens` or `unknown`. This is the error and rate-limited signal. Without it an errored session looks like one that still works.
- **`Notification`** types include `permission_prompt`, `idle_prompt`, `elicitation_dialog`, `agent_needs_input`, `agent_completed`, `quota_auto_resume_fired`. Timing, quoted: `permission_prompt` "the prompt has waited about six seconds"; `idle_prompt` "Claude finished responding about 60 seconds ago and you haven't typed since". In a terminal, permission and idle only fire "when you appear to be away from the terminal". The idle timeout is hardcoded (feature request anthropics/claude-code#13922 asks for it to be configurable).
- **`PermissionRequest`** fires when the tool call needs a decision, immediately, with `tool_name` and `tool_input`. No 6-second delay. It can also answer the decision, which is what the phone-approval tools use.
- **`terminalSequence`**: a hook may return a field that makes Claude Code write an escape sequence for it, restricted to OSC 0/1/2/9/99/777 and BEL. It works on `Notification` and `StopFailure`, not from async hooks, not in `-p` mode.
- **Built-in terminal notification**: `preferredNotifChannel` is `auto` (default), `terminal_bell`, or per-terminal names. By default it sends a desktop notification in Ghostty, kitty and iTerm2 when it detects them, a bell or nothing elsewhere. Inside tmux the docs say notifications from panes in windows you are not viewing are not sent, even with passthrough on.
- **OSC 7501**: "status reporting requires Claude Code v2.1.295 or later". The docs say that inside tmux "Claude Code checks tmux for support instead of your terminal" and `allow-passthrough` has no effect on it. How the check works is not documented (open question for a spike).
- **Agent view** (`claude agents`, research preview): Claude Code's own list of background sessions. Row states are Working, Needs input, Idle, Completed, Failed, Stopped. Groups are ordered so attention comes first: Pinned, Ready for review, Needs input, Working, Completed. `claude agents --json` returns `state` as `working`, `blocked`, `done`, `failed` or `stopped`, plus `waitingFor`, and "a finished session reads `done`, not `blocked`. `blocked` always means the session needs something from you." Its supervisor stores state under `~/.claude/jobs/` and `~/.claude/daemon/` and the docs say to use `--json` instead of parsing those files. It covers only sessions started as background sessions, not the interactive sessions in the owner's panes, so it is a model to copy and a source for a later "sessions" feature, not a data source for today's panes.
- **Known gaps** (reported by users as issues, read the issue text): `idle_prompt` fires while background agents are still running (#98373, "a steady stream of false needs-you alerts"; the idle timer ignores running background tasks even though the Stop payload lists them). Requests for outcome-classified notifications and batch rollups for fan-outs (#115329), and for a hook when the trust or MCP approval dialog blocks a session (#116527).

### Codex (read: learn.chatgpt.com/docs/config-file/config-advanced, source on GitHub)

- **`notify = [program, ...]`**: runs a program with one JSON argument on `agent-turn-complete` only (fields `type`, `thread-id`, `turn-id`, `cwd`, `input-messages`, `last-assistant-message`). The docs list no approval event for `notify`.
- **`tui.notifications`**: built-in terminal alerts, filterable by event type (`agent-turn-complete`, `approval-requested`). `notification_method` is `auto`, `osc9` or `bel` (auto picks OSC 9 if it looks supported, else BEL). `notification_condition` is `unfocused` or `always`.
- **Hooks**: `hooks.json` or `[hooks]` in config.toml. Useful for state: `UserPromptSubmit`, `PostToolUse`, `PermissionRequest`, `Stop`, `Interrupt`, `SessionEnd`. The payload has `session_id` but no pane.
- **OSC 7501**: `codex-rs/tui/src/terminal_program_status.rs` emits lifecycle state and blocking reasons, with a child record per approval dialog. Detection in `terminal_capabilities.rs` is "stdout is a terminal and not an old VTE", with no query and no tmux exclusion, so Codex will emit it into any pty we provide. Read from the source on GitHub.
- **app-server**: Codex also runs as `codex app-server`. It speaks a JSON protocol with turn and approval events. I did not read the protocol this session; the `harnesses.md` track covers it.

### Copilot CLI (reported)

Documented hook events are `sessionStart`, `sessionEnd`, `userPromptSubmitted`, `preToolUse`, `postToolUse`, `errorOccurred`, and one reference lists a CLI-only `permissionRequest`. `sessionEnd` is the "finished" signal. I found no dedicated "waiting for input" event. cmux's table of hook integrations lists Copilot as `~/.copilot/hooks/cmux.json` with a `preToolUse` bridge (read).

### Others (read: cmux docs/agent-hooks.md, areweosc7501yet.com)

The OSC 7501 tracker lists emitters done: Claude Code, Codex CLI, Amp, Antigravity CLI, Crush, Docker Agent, Factory Droid, goose, Grok Build, Kiro CLI, Mistral Vibe, opencode (v2), pi, Qoder CLI, Qwen Code. Working: Gemini CLI. Not yet: Cursor CLI. The page was last updated November 4 and a few claims are stale by now (reported). cmux ships per-agent hook installers for about twenty agents, which is the fallback for agents that do not emit it.

## 3. Terminal-level mechanisms

| Mechanism | What it is | Carries | Survives a multiplexer? |
|---|---|---|---|
| BEL (0x07) | The bell character | one bit: "look here" | tmux: yes, sets a per-window bell flag (measured) |
| OSC 9 (iTerm2) | Desktop notification with text | one-shot message | tmux drops it unless wrapped in DCS passthrough (measured: dropped, no flag) |
| OSC 9;4 | Progress bar (taskbar progress) | state 0-4 plus percent | no message, no identity |
| OSC 777;notify | Desktop notification (rxvt, Ghostty, WezTerm, Warp) | title and body | same as OSC 9 |
| OSC 99 (kitty) | Rich desktop notification with ids, urgency, actions | one-shot, can be closed by id | same |
| OSC 1337 RequestAttention (iTerm2) | Bounce the dock icon | attention bit | same (reported) |
| OSC 0/2 title | Window title; Claude Code puts a glyph in it | one free string | tmux keeps it as the pane title |
| OSC 133 | Shell prompt marks | prompt start/end, from the shell not the agent | tmux passes some |
| **OSC 7501 program status** | Persistent per-terminal state records | state, kind, progress, app, title, message, hierarchical ids | tmux: no (issues closed) |

Measured on tmux 3.4 with a throwaway server (`tmux -L notif`, killed afterwards): a BEL printed in a window you are not looking at set `window_bell_flag` and `#{window_flags}` showed `!`. A tmux hook `alert-bell` fired with the window name and pane id. `monitor-silence 2` set the silence flag on idle windows. OSC 9, OSC 777 and OSC 7501 printed in a background window produced no flag at all: tmux swallows them. `allow-passthrough` defaults to off. `monitor-activity` is too coarse for agents (a spinner counts as activity), and `monitor-silence` fires on any idle window including a plain shell. So tmux gives BEL and nothing richer.

Read, from the tmux issue tracker (tmux/tmux #5713, #5889, both closed): the maintainer said support "seems premature", then "between pane titles, OSC 9 progress bars and OSC 133 we have enough coverage ... let's see if this one takes off", and later suggested only a root record per pane, changed when the pane changes "like we do with the pane title". With `allow-passthrough on` the sequence reaches the outer terminal for the visible pane only (reported on the tracker). The Claude Code docs say the same for notifications.

### OSC 7501 in detail (read: control-codes.page/proposals/osc-7501, revision 0.4, dated 2026-10-10)

- Syntax `OSC 7501 ; key=value : key=value ST`. `state` is required: `idle`, `working`, `blocked`, `done`, `error`, or `clear`. An unknown state is ignored, so a newer state cannot be misread as idle.
- `blocked` takes `kind` of `permission`, `question` or `auth`. `working` and `blocked` take `progress` 0 to 100. `app` is a stable name. `title` and `msg` are base64 text, `msg` up to 2048 bytes decoded.
- Records belong to the terminal (one pane), keyed by an `id` path such as `build/test`. No `id` is the root record. A child can be blocked while the root is idle. At most 256 records per terminal.
- Each report replaces its record completely. The terminal must drop `working` and `blocked` when the process exits or the next shell prompt starts (OSC 133 A). `done` and `error` persist until the user has seen them. There is no heartbeat.
- A program can send `OSC 7501 ; ?` to ask for support and the terminal answers; no answer within a timeout (or a DA1 reply first) means unsupported.
- Security: all content is untrusted, control characters are refused, and "terminals should rate-limit external effects such as desktop notifications or sounds".
- It is a draft by one author, a month and a half old, with the main sources being blog posts and project docs. It could change or stall. The risk is small because the sequence is ignored by terminals that do not know it and it is cheap to parse.

Who reads it, as of the tracker (read, may be stale): iTerm2 3.7.5 (tab shows the most urgent record), kitty (merged, unreleased at the time), Orca, Rex, Microsoft's Intelligent Terminal, cmux, zellij (merged, unreleased), the SwiftTerm library, and libghostty-vt, which parses and validates reports and hands them to the host through a callback. Ghostty the app drops them. So if our engine is libghostty-vt, status arrives as a callback, not something we parse.

## 4. OS-level

- **terminal-notifier** (3.1.0, measured). `terminal-notifier -diagnose` prints the authorization, the alert style and the sounds, and says "critical alerts not supported", "time sensitive not supported", "scheduled delivery not supported". Options include `-group` (a new notification with the same group replaces the old one), `-execute` and `-activate` (click action), `-action` buttons, `-reply` (a text field that prints what you typed), `-timeout`, `-ignoreDnD` ("best effort"). `-sender` and `-appIcon` are no longer supported. The binary is an unsigned shell script wrapper around an app bundle (measured: `codesign` says not signed, `file` says shell script); it works because 3.x uses the public UserNotifications API from its own bundle (reported by the project's issues and a search summary).
- **Older advice is stale for 3.x.** Several blog posts and tools say terminal-notifier "does not work on Tahoe" and use `alerter` instead. That applies to the 2.x line. One tool reports alerter 26.5 failing to deliver on macOS 27 while terminal-notifier 3.x works (reported). For us: do not shell out to a tool we do not control for the core path; see "native" below.
- **What a CLI tool cannot do**: show a notification under its own icon and name without being an app bundle; mark one time-sensitive or critical (needs entitlements for critical alerts; time-sensitive support is an open terminal-notifier feature request); break through a Focus mode reliably. An unsigned helper gets whatever the user granted that bundle in System Settings, and a notification permission can be reset by an OS upgrade (`-diagnose` reports it).
- **A native multiplexer app is different**: if we ship a signed app bundle (round 2 `window` spike), notifications come from our own identity, click callbacks arrive in-process so "focus this exact pane" is trivial, the dock badge can show a count, and a menu bar item can list waiting agents. In a terminal program inside iTerm none of that is ours: we can emit OSC 9 or BEL and let iTerm turn it into a banner, or shell out to terminal-notifier like today.
- **Click to focus the exact pane**: a script can do it (activate the terminal, select window, select pane). A new tool should do it through its own socket (`select pane X`) so the same action works from a notification, the inbox and a phone.
- **Dock badge, sounds, menu bar**: sound is a per-event choice (herdr has separate sounds for finished and needs-input, read). VS Code has a setting that puts a count of sessions that "have unread results and are no longer in progress, and sessions that are waiting for input" on the dock icon (reported; off in Stable by default). Count what needs a human, not what is running.
- **Focus modes**: a notification inside a Focus mode is silenced unless the app is allowed. `-ignoreDnD` is a bypass and is the opposite of noise control. Leave it off.

## 5. Remote and phone

- **Claude Code push** (reported): Remote Control plus the Claude mobile app. Settings `agentPushNotifEnabled` ("Push when Claude decides") and `inputNeededNotifEnabled` ("Push when actions required"). Only fires while Remote Control is connected. Open issue anthropics/claude-code#76900: a push is never withdrawn after you answered on another device, so the phone keeps a stale "needs your input". Since 2.1.199 Claude Code sets `CLAUDE_CODE_BRIDGE_SESSION_ID` while connected, which a hook can use to avoid sending a second alert (reported). So the phone already gets Claude's own pushes; our job is not to duplicate them.
- **ntfy** (reported): a hook POSTs to a topic, the phone app shows it, buttons can POST back. Several open-source tools do approve/deny from the phone (claude-remote-approver, hookline, claude-ntfy-hook). The pattern that avoids noise: send nothing while you are at the terminal, push only after a grace period of about 20 seconds (hookline), auto-deny after 120 seconds (claude-remote-approver), and fall back to the terminal prompt if the push fails. Public ntfy.sh topics are only as private as the topic name; self-host or use a long random topic. Pushover is the paid equivalent with priority levels and acknowledgement-expiry (not read this session).
- **Chat webhooks** (Slack, Google Chat): good as a durable log and for "told when away"; poor for interaction without a bot. Treat it as one more sink, not a core feature.
- **Reply-from-phone**: three real options, in rising cost: (1) answer in the Claude app through Remote Control (already there), (2) buttons on a push that call a hook decision (`PermissionRequest` can return allow or deny), (3) a web page served by our multiplexer. Option 2 for permissions only is the minimum that matters; free-text answers belong in the Claude app.

## 6. In-tool attention UI in the landscape

| Tool | Unit | How it knows the state | What it shows | Notable |
|---|---|---|---|---|
| **cmux** (29k stars, read) | workspace with panes | agent hooks for about 20 agents plus OSC 7501 plus OSC 9/99/777; Claude Code through a wrapper that injects hooks | blue ring on the pane, sidebar row, unread badge, notification panel, macOS banner, phone forwarding; `Cmd+Shift+U` jumps to the latest unread, `Ctrl+Cmd+U` to the next | focusing a pane marks its notifications read; banner skipped only for the pane you are looking at (opt-in to skip all while cmux is the active app); a hook-integrated agent's raw OSC notification is suppressed so the hook path is not shown twice; a 3-second watchdog flips a Claude row from Running to Idle when a turn ended with no Stop hook (Esc interrupt, hook timeout), and it never notifies |
| **herdr** (56k stars, read) | pane in workspace in a background server | foreground process, screen manifests (text patterns), optional integrations that call `pane.report_agent`; OSC 7501 in progress | sidebar dots, five states (blocked, working, done "finished and you have not looked", idle "seen", unknown), toast or system banner with terminal-notifier then osascript fallback, separate done and request sounds, sound per agent, "suppresses popups for the active tab" | the "seen" bit is tracked per client; reports carry a sequence number and stale ones are ignored; many open misclassification issues (below) |
| **Warp** (read) | tab | agents emit OSC 777 with a `warp://cli-agent` sentinel through a plugin | Complete, Request, Error types; toasts (max two, newest replaces oldest, hover pauses); a bell icon opening a mailbox with All / Unread / Errors filters, keyboard navigation; attention badge on the tab; navigating to the tab marks read | toasts and mailbox cover only the parent agent, not child agents (an unresolved gap); status over SSH and tmux is unreliable (warpdotdev/warp#12329, read) |
| **Claude Code agent view** (read) | background session | the harness itself | sorted groups, peek panel with reply, footer `← 2 agents`, tab title `2 awaiting input` | the model to copy for ordering; notifications only while agent view is open |
| **zj-agent-mob** (Zellij plugin, read README) | agent across sessions | hooks pipe to the plugin, no daemon | one floating list sorted by urgency, jump, pin, desktop notification "the moment an agent blocks or fails" only when away, approve a permission from the list | proves a list plus jump plus answer-in-place is small |
| **tmux status plugins** for Claude (several, 0 to 7 stars, reported) | window | hooks | per-window badges, waiting durations, a "background shells running" badge | the common hand-made shape; the "waiting duration" idea is worth stealing |
| **VS Code Agents window** (reported) | session | extension host | session list, dock badge count, and a preview setting where a model reads the last message of finished sessions and flags those that "need you" | the only tool I found that tries to tell "finished" from "finished but wants a decision" automatically; a user already reports it flags a session he had read (microsoft/vscode#352634) |
| **claude-squad** (9k stars, read README) | tmux session per worktree | screen text; an `--autoyes` mode | list with preview | no notification story I could find in the README |
| **Conductor** (reported) | worktree workspace | not read | sidebar badges for workspaces that need attention, status groups | official docs not read; ownership news in the search results conflicts |
| **vibe-kanban** | kanban card | not read | not read | its README now says it is sunsetting (read) |

**What users complain about** (all read from issue text unless marked):

- *Misclassified blocked as idle or done* (herdr): at least eleven open issues of the form "permission or question dialog X is detected as idle". Cause stated in one: when no rule matches the screen, the manifest assumes idle, and an unviewed idle maps to Done. Another (herdr#5146) reports that finished panes sort above working ones and a finished pane makes its whole workspace read Done while siblings still work, which inverts the priority a person wants. Lesson: an unknown screen must be "unknown", not "idle", and a roll-up must keep working visible.
- *Duplicate notifications*: herdr#5377 (one finished turn fires two sounds, one second apart); cmux#76244 (one finished turn creates two "finished" notifications). cmux's older design had two paths (hooks and a raw OSC fallback) and needed code to suppress one when the other existed (cmux#2322, which also reports inconsistent delay between completion and delivery).
- *Late or inconsistent delivery* (cmux#2322).
- *Stale alerts*: Claude push never withdrawn (anthropics/claude-code#76900, reported); cmux sidebar preview does not clear when read (cmux#25097, #26639).
- *Stuck blocked*: herdr#6468 and #5014: after a provider error or an aborted approval the pane stays `blocked`. A state with no way out is worse than none.
- *False needs-you while background agents run* (Claude Code#98373).
- *Hooks that cannot reach the terminal* (Warp#12329: a detached hook process has no controlling terminal, so it cannot print the sequence; the reporter proposes a local socket).
- *A fixed idle timeout that is too long for someone who switches windows* (Claude Code#13922, written by a user with ADHD).

## 7. Research and writing on attention and fatigue

- **Google SRE Workbook, On-call (read)**: "All alerts should be immediately actionable." "The signal-to-noise ratio should be high to ensure few false positives." "We target a maximum of two incidents per on-call shift" (12 hours), where one incident is one problem however many alerts it fires. "Thoroughly test new alerts in production to vet false positives before they are upgraded to paging alerts", for about a week, notifying the author instead of the on-call. Mapping: an agent state that nobody acts on should not interrupt; many alerts for one root cause should be one item; a new rule should run in "mark only" mode first.
- **ParallelPilot (Microsoft Research, preprint, reported via a secondary article)**: 16 participants; a dashboard of session status let people run more agents and cut the rating of tracking effort from 4.63 to 2.75 of 7; throughput up 63 percent; perceived control did not improve; the study tested a status dashboard, not push notifications; and the baseline lacked a plain-dashboard arm, so the gain cannot be assigned to the dashboard alone. I did not open the paper.
- **A supervision study (reported, same article)**: in an 11-developer workplace study, prompting and checking took 33.4 percent of session time. Suggestion from Berkeley researchers: group non-urgent updates so people can protect focus time.
- **Practitioner writing (reported, titles only, not opened)**: "notification tells you something happened and then makes you go somewhere else to deal with it" is the argument for answering in place; "delay between when an agent needs input and when you notice" is the bottleneck. This is the case for the list plus the in-place reply, over more banners.
- **Adjacent products**: Warp's mailbox with Unread and Errors filters is the chat-app inbox model; cmux's "jump to latest unread" is the email "next unread" model; Claude Code's agent view groups are the on-call "needs ack, working, resolved" model.

## 8. Design questions, with answers

**Per pane, per tab or per project?** The state belongs to the agent session, which is a pane today. Store it per pane (OSC 7501 records are per terminal, so this falls out). Roll up by taking the most urgent state in a fixed order: blocked, then error, then done-unseen, then working, then idle. cmux uses blocked, error, working, done; herdr's own order puts done above working and a user reported that as wrong (#5146). Working above done is right when you want to know "is anything still running"; done above working is right when you want to know "is there something to read". Show both: the roll-up glyph is the most urgent state, and a small count shows how many are blocked and how many are done-unseen. A tab or project shows no state of its own beyond the roll-up plus the counts.

**An inbox or attention queue?** Yes, and it is the same data as the roll-up, not a separate store: every pane whose state is blocked, error or done-unseen, sorted by how long it has been in that state, oldest first. Claude Code's agent view and zj-agent-mob sort by urgency; sorting by waiting time inside urgency is the on-call convention. One key jumps to the head of the queue. The inbox needs no storage beyond each pane's state and its `since` timestamp.

**When to interrupt, when only to mark?** Interrupt is expensive; marking is free. Default rule: always mark. Interrupt (banner and optional sound) only when all of these hold: the state is blocked or error (or done after a long run), you are not looking at that pane (not the focused pane of the focused window of an active app), the state has persisted past a short grace period, and no banner for the same pane is already showing. "Finished" never makes a sound if you are at the keyboard in the same project. hookline's 20 second grace before pushing to the phone and Claude's own 6-second permission delay are real examples of grace periods.

**Debouncing.** An agent flips working to idle to working between tool calls and between a turn's end and the next injected message. A simple rule: never act on a transition into done or idle until it has held for about 1 to 2 seconds (a herdr agent extension debounces `agent_end` by 250 ms, per herdr#5377; cmux uses 3 seconds for a watchdog). Act immediately on blocked, because delaying it costs idle agent time. Collapse identical text within a few seconds and cap a burst (cmux caps 5 per burst refilling at 1 per second and collapses identical text within 5 seconds, read).

**Finished versus needs a decision.** There are three honest sources. (1) Structured: `blocked` with a `kind` is a decision; `done` is not. (2) Harness classification: Claude's `agent_needs_input` versus `agent_completed`, and the `PermissionRequest` event. (3) Guessing from the last message ("do you want me to...?") with a cheap model, which VS Code is trying and has false positives. Start with (1) and (2). Treat (3) as an optional later spike: a conversational question in a normal reply is invisible to every structured source, and herdr's open issues show that is the common failure.

**Background workers.** A session counts as working if the Claude Stop payload lists any running `background_tasks`, or if a child pane or child record is working. Show it as working with a small "bg" badge, not as idle. Never fire a needs-you alert for an idle parent whose children are still working (Claude Code#98373 is that bug). With OSC 7501 child records this is natural: root idle, child working.

**Acknowledging and snoozing.** Two separate things. "Seen" is automatic: focusing a pane for about a second marks its done and error as seen (herdr, cmux and Warp all do it on focus). "Snooze" is manual and simple: one key mutes a pane's interrupts for a set time but keeps it in the queue. Do not build per-state or per-project rules in version 1.

**Not notifying about the pane you are looking at.** Needs three inputs: our own focus (which pane is selected in the selected tab), whether the window is frontmost, and whether the user is idle. The first two are free in our process. Terminal focus events (DEC 1004) let a multiplexer know when the outer terminal loses focus; tmux's `focus-events` option is the same thing.

**One path, not two.** Both big competitors show duplicate or inconsistent delivery from having a hook path and an OSC path for the same event. Pick one source of truth per event and drop the other when the first is active. Our rule: state comes from OSC 7501 if the pane has ever sent one, else from hooks; the banner is produced by us from the state change, never by passing through an agent's own OSC 9 or 777 (we swallow those for panes whose status we track).

## 9. Proposal for this product (minimal)

### State model

Six states per pane, matching the protocol so no translation is needed: `working`, `blocked` (with `kind` of permission, question or auth), `done` (unseen), `error`, `idle`, `unknown`. Plus three facts on the pane: `since` (when the state began), `msg` (one line: what it is asking or what it finished), and `bg` (children still working). `rate-limited` is `error` with a `retry_at`, shown with a countdown and never interrupting. "Stuck" is derived, not reported: `working` with no output and no hook for a long time (default 10 minutes, a guess to be tested) becomes a quiet "quiet for 10m" annotation, not an alert. `unknown` is what a pane shows before any signal arrives, and what it falls back to when a signal is stale; it is never rendered as idle.

### Where state comes from, in this order

1. **OSC 7501 on the pty.** Answer the `?` probe so agents see support, parse reports (through libghostty-vt's callback if that is the engine), keep per-pane records, drop `working` and `blocked` at process exit and prompt start as the spec requires. This costs no hook install.
2. **Hooks for what the sequence lacks**: a tiny helper (`<tool> report ...`) called from Claude Code `SessionStart`, `Stop` and `StopFailure` and from Codex hooks. It sends session id, pane id, `last_assistant_message`, `background_tasks` and error class to our socket. Pane id comes from an environment variable we put in every pane, which makes looking up panes by folder needless.
3. **Process presence** as the last resort: a pane whose foreground process is a known agent and that has sent nothing is `unknown`, not idle.

We do not read the screen to infer state in version 1. The evidence from herdr's tracker is that it is the part that keeps breaking.

### Roll-up

Pane to tab to project by most urgent state: blocked, error, done-unseen, working, idle. A tab or project label shows that glyph plus two counts, blocked and done-unseen. `bg` makes an idle parent show as working.

### The attention queue

One list: every pane in blocked, error or done-unseen, sorted by state urgency then by `since` oldest first, each row with project, pane title, the `msg` line, and the age. One key opens it, one key jumps to the head, and in the list a key answers a permission (allow once or deny) without switching, because answering in place is what separates a list from another banner. Opening a pane marks its done and error as seen.

### Interruption rules

- Always mark; interrupt rarely.
- Banner only for blocked or error (and done when the run was long, default 2 minutes, to be tested), only when the pane is not the focused pane of the frontmost window, and only after a grace of 6 seconds for permission (the same delay Claude uses) and 0 for question and auth.
- One banner per pane, replaced not stacked (`-group`), withdrawn when the pane is focused or the state changes.
- Burst cap and identical-text collapse, as in cmux.
- Sound: one for blocked, none for done, off by default for everything else. No Focus bypass.
- Phone: off by default. If on, only blocked, only after 60 seconds with no keyboard activity, with the Claude app's own push left alone when Remote Control is connected.

### Mechanisms to support first

1. State from OSC 7501 and a small hook helper; the per-pane state and `since`.
2. Roll-up and glyphs in the tab bar or sidebar, with counts.
3. The attention queue with a jump key and in-place permission answer.
4. macOS banner through terminal-notifier 3.x for now (works on this machine, measured), click selects the exact pane through our socket. If the `window` spike goes native, replace it with our own notifications.
5. BEL passthrough for panes with no other signal, shown as a bell flag like tmux does (measured).

Left for later: phone push, snooze beyond one key, finished-versus-decision classification by a model, project-level rules, dock badge and menu bar item (native window only), Copilot hooks.

## 10. Open questions for a spike

These belong to the `agent-state` spike, plus one for `machine`.

1. **Does Claude Code emit OSC 7501 when its pty is ours?** The docs say that inside tmux it asks tmux. How does it decide? (Probe reply, `TERM_PROGRAM`, `TMUX` variable?) Run Claude Code under a trivial pty that logs bytes, answer the query, and record what it sends for a working turn, a permission prompt, a question, an interrupt and an API error.
2. **What does 7501 miss?** Compare the 7501 stream to Stop, PermissionRequest and StopFailure hook events over a working day: how often is it wrong, late or absent. The key cases: Esc interrupt (cmux has a watchdog for turns that end with no Stop), a hook timeout, a crash, `claude -p` children, a subagent block.
3. **Does 7501 carry the background-work case?** Does Claude Code report a child record for a background subagent, or only the root? Does Codex? If not, `background_tasks` from Stop is the only source.
4. **How late is each current signal?** Measure `Notification` `permission_prompt` against `PermissionRequest` and 7501 `blocked`, and `idle_prompt` against `Stop`. The documented 6 and 60 seconds should show up.
5. **Flapping.** Count working to idle to working flips under 2 seconds in a real session, to pick the debounce number instead of guessing.
6. **Grace and false interrupts.** Replay a day of states against the interruption rules and count how many banners fire, how many were for a pane that was focused, and how many were answered within a minute anyway. Aim for few banners per day.
7. **Is the permission answer from the list safe?** A permission can be answered from the hook (`PermissionRequest` returns a decision) or by typing into the pane. Which is more robust when the dialog changes layout between versions?
8. **Click-to-focus through terminal-notifier 3.x** from a process that is not in a login session (herdr#5905 reports panes outside the launchd user session cannot reach notification services). Our daemon's process tree matters; fold into the `machine` spike.
9. **Does libghostty-vt hand us 7501 usably?** The tracker says it parses and validates and calls back only if the host sets a callback. Check it against the engine spike's build.
10. **Is a model needed to tell finished from decision?** Sample real "done" messages and count how many ended with a question to the user. If it is a few percent, skip the model.

## What this means for the design

- **Own the terminal, get status for free.** Being the thing at the end of the pty means agents report to us directly. This is the strongest reason to build the multiplexer instead of adding another script layer on tmux, and it is not in the earlier research.
- **State is a field on the pane, the inbox is a sorted view of those fields.** No notification database, no event log, no separate attention service. That is the simple version.
- **Mark always, interrupt rarely.** Three rules cover most of the noise seen in the landscape: no banner for the focused pane, one banner per pane, and a grace period before a permission alert.
- **No screen scraping in version 1.** The nearest competitor shows what that costs.
- **Never let `unknown` look like `idle`, and give every state an exit** (process exit, prompt start, a staleness timeout). Stuck `blocked` and false `idle` are the two failures users complain about most.
- **Keep what hand-made scripts got right**: per-pane state, the "background Codex counts as working" rule (now from `background_tasks`), skip-if-unchanged, one-keystroke jump, click-to-focus the exact pane. Drop the glyph in the window name.
- **Do not build for the phone yet.** Claude's own push already covers Claude; ntfy-style approve buttons are a small later addition on the same state change.

## Not done / could not read

- **Not run**: `claude agents --json` (it can start a background supervisor, and I did not want to change the setup); any real OSC 7501 session under our own pty; any measurement of how often hooks flap or arrive late. Everything about timing is from documentation, not measurement.
- **Not opened** (search summary only): the ParallelPilot paper (arXiv 2609.33113), Conductor's own docs, the VS Code release notes and issues, the HN threads, the ntfy tool READMEs, Pushover, the iTerm2 escape-code page for OSC 1337 and the "send escape sequence-generated alerts" setting, the Copilot CLI hooks reference, the Claude Code Remote Control docs page.
- **Not read**: OSC 99 (kitty) and OSC 9;4 specs beyond their one-line descriptions; Codex app-server event protocol (belongs to `harnesses.md`); cmux `feed.md` and its inline approval design; herdr's agents page and keybindings (no "next blocked" key confirmed); Zellij's own program-status support.
- **Possibly stale**: the OSC 7501 adoption table (the tracker's last update is November 4 and the protocol is moving weekly); star counts; the claim that tmux will not add support (a contributor offered a minimal root-record patch in #5889 and the maintainer did not rule it out).
- **Tested only on tmux 3.4 on this machine**, with a private server; newer tmux may differ.

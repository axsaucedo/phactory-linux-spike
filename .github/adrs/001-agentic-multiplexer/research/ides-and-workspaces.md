# How editors and agent workspaces organise the work

Written 2026-12-20. Round 1 broad read. Grades: **read** = I opened the primary page this session (URL given); **reported** = a search summary or a secondary source, not opened in full; **measured** = I ran it (nothing here is measured, this is a desk survey). Product details change monthly, so treat menu names as dated.

## Summary

- **Everyone converged on the same shape in the last year.** A sidebar of sessions, grouped by project (or workspace), each session bound to one folder or one git worktree, a status badge per session, a "done" step that archives it, and a diff/PR panel beside the chat. VS Code, Cursor, Zed, Kiro, Windsurf, JetBrains Air, Codex, Claude desktop, Conductor, Paradev (ex-Superset), Emdash all do this.
- **The unit has moved from the file or the chat to the session.** A session is "one task, one folder or worktree, one agent conversation, one diff". The project is the grouping header above it. Tabs of panes are not the organising idea anywhere except Warp.
- **Attention is the second pillar.** The best answers are an inbox (VS Code Inbox mode, Warp notification mailbox, Antigravity inbox in development), a status badge on every row, and an OS notification only when you are not looking. The pain they all name is "which one is blocked on me".
- **Cleanup is where they differ and where users get hurt.** Worktrees pile up (Cursor users reached hundreds, reported). Good designs tie the worktree to the session and remove it when the session is marked done, after saving a snapshot (Codex, VS Code, JetBrains Air, Zed). Archive is reversible, delete is not.
- **Throwaway work has a name in only two places.** VS Code "quick chats" (not tied to a project, no files or changes) and ChatGPT/Codex "chats" outside a project. Nobody documents promoting a throwaway to a project. That gap is open ground.
- **Almost all of it fits a character grid.** The things that need a native window are images and rendered artifacts, rich diff review with inline comments, drag-and-drop panes, a browser pane and OS-level notifications. The list, the grouping, the status, the inbox, the switcher and the palette all fit in a terminal.
- **Search of past sessions is weak everywhere.** Zed fuzzy-matches titles, JetBrains Air has a search field over recent sessions grouped by date, Warp filters live tabs. Nobody documents full-text search over transcripts. For a user with many transcripts this is where a terminal tool can win.

## The tools, one by one

For each: top-level unit and hierarchy, list and find, status, worktree and cleanup, throwaway, detail per session, review, terminal, keys.

### VS Code (Agents window, Chat view, Copilot CLI sessions)

Read: https://code.visualstudio.com/docs/agents/run/agents-window.md and https://code.visualstudio.com/docs/agents/run/sessions/manage-sessions

- **Hierarchy.** Workspace (a named set of folders, `.code-workspace`) > session (one conversation bound to a folder or worktree) > nested chats (side chats under a parent). A session stays "in progress" while any of its chats is working.
- **Two surfaces.** The Chat view inside the editor lists sessions of the current workspace grouped by time. A separate **Agents window** (`code --agents`, or "Open in Agents") has a left sidebar spanning workspaces, grouped by workspace by default or by custom groups. A session can move between the two.
- **List, find, switch.** Pin sessions, make custom groups, filter by state (active vs Archived/Done) and by "External" (sessions from other apps in the last 24h to 30 days; default 7). Renaming is per chat. The docs describe no free-text search, they point at session history.
- **Attention.** **Inbox mode** surfaces sessions that need you and lets you acknowledge or defer without archiving. Optional dock badge and title-bar indicator (preview). Progress and unread markers per chat.
- **Worktrees.** For a git repo you pick Branch (edit in place) or New Worktree. Archiving a worktree session commits uncommitted changes to the session branch, then removes the folder; restoring recreates it. Delete is permanent and removes the worktree unless shared. "Chat: Open Worktree Cleanup" reclaims space. Optional automatic cleanup (off by default) marks sessions done and later deletes them when the PR is merged, no other PR is open, and the session has been idle past a threshold.
- **Throwaway.** **Quick chats** are not tied to a project, so they have no files or changes. The docs do not say how to promote one.
- **Detail per session.** Status, harness, a "Changes" pill with file counts, context window size and credits. A secondary side bar has Files, Changes, Search, Browser, Canvases.
- **Review and merge.** Changes can be viewed by branch, uncommitted, session or last turn. Then commit, merge locally or open a PR. An experimental "Agent merge" fixes review feedback, failed checks and conflicts on the PR.
- **Cloud and background.** Local, background (Copilot CLI, keeps running after the window closes, via an Agent Host) and cloud agents share one list; `/delegate` hands a session to the cloud. Reported: https://code.visualstudio.com/docs/agents/agent-types/cloud-agents and the 1.110 notes.
- **Terminal.** A real terminal with **shell integration**: command decorations (exit-status icon beside each command), Ctrl/Cmd+Up/Down to jump between commands, sticky scroll of the current command, "run recent command", cwd detection. Read: https://code.visualstudio.com/docs/terminal/shell-integration. The active session decides where terminal commands run.
- **Keys.** Cmd+T nested session, Cmd+Backspace delete a chat, Alt+Enter start in background. Mouse and palette first.

### Cursor 3 (Agents Window)

Read: https://cursor.com/changelog/3-0 (thin). Reported for the rest: https://cursor.com/blog/cursor-3, https://forum.cursor.com/t/cursor-3-agents-window/156509.

- A separate **Agents Window** (palette: "Agents Window") beside the IDE. Sidebar lists local and cloud agents, including ones started from web, mobile, Slack, GitHub or Linear (reported). Environments: local, worktree, cloud, remote SSH.
- Worktrees: `/worktree <task>` and `/best-of-n` (one task, several models, each in its own worktree, compare) per the changelog. 3.2 added worktree handling in the window and "move the branch into your local foreground with one click" (reported, forum).
- Praise: cloud handoff, running alongside the IDE (read forum). Complaints: hard to find and flaky to open, no `.code-workspace` support, single-window workflow, loss of fine control ("I still want to code" on HN), cost ($2,000+ of cloud agents in two days, reported), worktree sprawl (reported: abandoned worktrees were removed after users reached hundreds).

### Zed (Threads sidebar, Agent Panel, ACP)

Read: https://zed.dev/docs/ai/parallel-agents.md and https://zed.dev/docs/ai/agent-panel.md

- **Unit.** Thread. Three kinds: Zed Agent, **External Agent** (Claude Code, Codex over ACP, using the agent's own config) and **Terminal Thread** (any CLI or TUI in a real terminal, listed in the same sidebar with a terminal icon). That last one is the closest anyone comes to the model wanted here.
- **Hierarchy.** Project (can hold several folders, agents read and write across them) > threads. The sidebar holds several projects at once, grouped by project header. Threads in linked worktrees appear under their main project.
- **Find and switch.** `cmd-alt-j` toggle sidebar, `cmd-f` search while focused, `ctrl-tab` cycles recent threads. Thread History (`cmd-g`) lists all threads across projects chronologically, fuzzy search on titles only. Existing external-agent threads can be imported.
- **Archive and delete.** Archive with the hover icon or `shift-backspace`; running threads cannot be archived. Delete from history is permanent and also removes the worktree data.
- **Worktrees.** Picker in the title bar. New worktrees start in detached HEAD so no branch is shared. A `create_worktree` task hook automates setup. Archiving a thread in a linked worktree saves its git state and removes the worktree unless another thread uses it. Restoring brings it back.
- **Status.** A status indicator per thread (states not documented). OS notification or sound when the agent is waiting or done, and Zed blocks idle sleep while generating.
- **Review.** Multi-buffer "Review Changes" with accept or reject per hunk; a "follow the agent" crosshair that jumps to each file it touches.
- **Terminal.** Zed's own terminal, plus terminal threads. No shell integration marks documented in what I read.

### JetBrains (AI Assistant, Junie, ACP, Air)

Read: https://www.jetbrains.com/help/air-ides/air-start-a-new-session.html. Reported: https://blog.jetbrains.com/ai/2026/10/air-in-ides-eap/ (403 to my fetch), https://blog.jetbrains.com/air/2026/03/12/air-launches-as-public-preview/.

- JetBrains moved Junie onto **ACP** and added an ACP Agent Registry with one-click install (reported). **Air** is the new agent-first surface, a standalone app since March 2026 and an EAP inside IDEs since October (reported).
- **Unit.** Session, opened in its own tab (Agent Session View). An Agent Sessions tool window lists them; cloud runs appear grouped under the project of their git remote. The global prompt (press Ctrl twice) has "Existing Session": recent sessions grouped by date with a search field. This double-tap prompt doubles as the switcher and the new-session box.
- **Worktrees.** "New Local Worktree" run mode, base branch and optional branch name chosen up front. Marking the session done saves the worktree and removes it; reopening the session restores it. Default location `~/.air/worktrees/temporary`.
- **Review.** "Review Code" with code notes in the session header, then commit to the worktree branch and cherry-pick or push; for cloud runs apply locally or open a PR.
- **Status.** The docs describe no status labels; permission questions appear in the conversation. Weak on attention.
- **Terminal.** The IDE has its own terminal; I did not open its docs this session (not read).

### Windsurf 2.0 / Devin

Read: https://devin.ai/blog/windsurf-2-0

- **Agent Command Center**: every agent, local and cloud, as a **kanban board organised by status** (in progress, blocked, ready for review). One-click handoff of a local plan to a Devin cloud machine. **Spaces** group the sessions, PRs, files and context for one task, and new sessions inherit that context. Column names and keys not in the page.
- Reported only: third-party pages say Windsurf was renamed and Cascade retired. I could not confirm it against Cognition's pages.

### Google Antigravity (Agent Manager)

Read: https://developers.googleblog.com/build-with-google-antigravity-our-new-agentic-development-platform/ (thin). Read: https://www.testingcatalog.com/google-prepares-new-inbox-mode-for-antigravity-sidebar/ (secondary).

- A **Manager surface** separate from the editor: spawn, orchestrate and observe many agents across workspaces. You pick the workspace when you start a conversation (reported).
- Agents produce **artifacts** (task list, plan, screenshots, browser recordings) that you review and comment on without stopping the agent. This is review of a summary instead of raw tool calls.
- An **Inbox / Resolved** split with an "All caught up" state is reported as in development as of November 2026. A March 2026 forum thread asks if the earlier Inbox was removed. Treat availability as unverified.

### Kiro (Agent Focus)

Read: https://kiro.dev/blog/introducing-agent-focus/

- Experimental chat-first layout beside the IDE: left **Agents panel** (sessions grouped by workspace), centre chat with inline diffs, right auxiliary panel that stays hidden until needed. Status per session: working, blocked on your input, paused. Specs (requirements, design, tasks) are Kiro's own unit of work in the normal IDE (reported). The pitch is the right one: "the IDE was designed for editing code, not for directing agents".

### Warp

Read: https://docs.warp.dev/terminal/windows/vertical-tabs/ and https://docs.warp.dev/agents/capabilities/agent-notifications/. Reported: agent management panel, Drive, blocks (not read this session).

- **The only terminal-native product here, and the closest to tabs of panes.** **Vertical tabs** list each pane or each tab as a row. A row can show cwd, git branch, agent conversation status, diff stats and a PR badge, with a hover card for the full text. "View as" switches between one row per pane and one row per tab (focused pane, or a three-line summary). Drag group headers to reorder tabs; drag a pane onto a group to move it. A search box filters tabs and panes by title, cwd, branch, PR label or diff stats. Double-click renames a tab (panes cannot be renamed).
- **Status badges** on the icon: in progress, done, error, cancelled, blocked (waiting for approval). A dot marks unread agent activity and clears on focus. Claude Code, Codex and Gemini CLI get their brand icon with the same badge.
- **Notifications.** Three kinds: Complete, Request (blocked, needs approval), Error. Toasts (two at most, auto-dismiss, click to jump), a **mailbox** behind a bell with All/Unread/Errors filters and keys (up, down, Enter, Shift+Tab, Esc), and an OS alert only when Warp is in the background. Child agents of an orchestrated run are not in the mailbox, only in a pill bar.
- **Agent management panel** (reported): lists local and cloud runs, filter by source, day, creator, status.
- **Blocks** (reported, not read): each command and its output is one selectable unit. It needs shell integration hooks, the same mechanism as VS Code's decorations.
- Complaint (reported, aggregator): heavy memory use, and giving up control to an agentic workbench.

### Conductor

Read: https://www.conductor.build/docs/guides/git-worktrees/run-claude-code-with-git-worktrees. Reported: product and comparison pages, https://thenewstack.io/a-hands-on-review-of-conductor-an-ai-parallel-runner-app/.

- **Unit.** Repository > **workspace** = one worktree + branch + chat + terminal + diff + checks + PR flow. Cmd+N makes one from the repo's base branch after fetching origin. A setup script installs dependencies, `.worktreeinclude` copies ignored files, `CONDUCTOR_PORT` gives each workspace its own port, and a Run button starts the project. "Spotlight" tests a workspace in the main checkout when it cannot run in isolation.
- **Merge and archive.** Create PR, merge, archive the workspace when done (reported). Mac only for the app; Conductor Cloud and an iOS app exist (reported). Users now compare it with Orca and T3 Code (reported).

### Paradev (was Superset), Emdash, Sculptor, Nimbalyst (was Crystal), Terragon, Orca

Read: READMEs via `gh api repos/<owner>/<repo>/readme` for superset-sh/superset, generalaction/emdash, imbue-ai/sculptor, stravu/crystal, terragon-labs/terragon-oss.

- **Paradev** (repo `superset-sh/superset`, MIT, about 17,600 stars, pushed today, reported by `gh repo view`): sidebar of agent sessions **grouped by project**, one worktree, branch and terminal per workspace, working indicators, a chime on finish and a **dock badge when an agent needs you**. Runs any CLI agent "in a terminal or as a chat". Local, cloud or remote machine. A CLI, MCP server and skills let **agents drive the app and orchestrate other agents**. Web and mobile apps to check in.
- **Emdash** (Apache-2.0, YC W26, about 6,400 stars): worktree per agent, local or over SSH/SFTP, 10+ issue trackers as task intake, diffs, PRs, CI checks and merge in one place. For agents with lifecycle hooks it **writes marked entries into the agent's user config** to track status, notify and resume sessions. State in a local SQLite database. This is the same mechanism the multiplexer would use, and the README shows the cost: editing the user's agent config.
- **Sculptor** (Imbue, about 290 stars, "experimental research preview"): workspace = an isolated copy of your code; **Pairing Mode** syncs an agent's work into your local repo; ships its own skills.
- **Nimbalyst** replaced Crystal (deprecated February 2026): an AI-native workspace with editors for code, markdown, diagrams and spreadsheets plus session tracking per project. It drifted from "session manager" to "workspace app".
- **Terragon**: cloud background agents in containers, task = branch + PR, `terry` CLI to take a task over locally. **Shut down**: the repo carries a snapshot notice dated 2026-01-16 (read); service end 2026-02-09 is reported. Lesson: the vendors (Anthropic, OpenAI, Cursor, GitHub) absorbed the cloud-task idea.
- **Orca** is reported as the most popular in the category (about 39,000 stars, MIT) on a competitor's comparison page, which I could not verify.

### Claude desktop Code tab and Claude Code on the web

Read: https://code.claude.com/docs/en/desktop.md, https://claude.com/blog/claude-code-desktop-redesign, https://code.claude.com/docs/en/claude-code-on-the-web.md (partly, by search of the text).

- **Unit.** Session with its own history, folder and changes. Sidebar lists active and recent sessions; filter by status, project or environment; **group by project**; group and sort icon. Rename from the title bar. "View all" has an Archived tab.
- **Switch.** Cmd+N new, Ctrl+Tab and Cmd+Shift+[ ] cycle, Option-click for **split view**, Cmd-click for a new window, Cmd+/ lists shortcuts. Cmd+; opens a **side chat** that reads the main thread but does not write back.
- **Per-session rail.** Cards for Environment (local, cloud, SSH, WSL, Remote Control switch), Changes (+/- lines, PR and CI status), Context usage, Background tasks (subagents, background shell commands, workflows; click to see output or stop).
- **PR loop.** Auto-fix failing checks and review comments, and "Merge when ready" via GitHub auto-merge. Needs `gh`.
- **Cleanup.** Auto-archive when the PR merges or closes (opt in; cloud and running sessions never archive). Archiving a worktree session may delete the worktree; otherwise it is removed about 30 days after archive or last open. Uncommitted changes are discarded if you choose "Archive anyway".
- **Cross-session.** Claude can list your other desktop sessions, read them, message them, rename and archive them (20 most recent by default). OS notification when a session finishes and you are not viewing it.
- **Web (claude.ai/code).** Same sidebar, archive and permanent delete. `claude --teleport` pulls a cloud session into the terminal; the terminal gets its own copy and the two diverge. From the CLI you cannot push a terminal session up.

### Codex desktop app and Codex cloud

Read: https://learn.chatgpt.com/docs/environments/git-worktrees. Reported (third-party blog): https://codex.danielvaughan.com/2026/04/08/codex-desktop-automations/. The official app pages I could reach were nearly empty (https://learn.chatgpt.com/docs/app), so layout and keys are not read.

- **Unit.** Project (add one per codebase; OpenAI advises one project per package so each sandbox only sees its own files) > thread.
- **Worktrees.** Created under `$CODEX_HOME/worktrees` from the HEAD of the chosen branch, detached, with uncommitted changes applied. **Keeps the 15 most recent Codex-managed worktrees by default**, never deletes one with a pinned or running chat, deletes when the chat is archived or the limit is hit, and **saves a snapshot first so reopening the chat offers a restore**. **Handoff** moves a thread between Local and a worktree and does the git steps. Permanent worktrees were retired.
- **Automations** run on background worktrees. Results land in a **Triage** section of the sidebar as inbox items (all or unread), runs with no findings are archived automatically, and each is approved, revised or rejected (reported).
- A forum report says worktree threads were missing from the project thread list (reported, single user).

### GitHub Copilot (mission control, Agents tab, Copilot app)

Read: https://blog.github.com/news-insights/product-news/github-copilot-app-the-agent-native-desktop-experience/. Reported: https://github.blog/changelog/2025-11-27-a-mission-control-to-assign-steer-and-track-copilot-coding-agent-tasks/ and docs.github.com agent-management.

- Mission control began as a list of cloud coding-agent tasks on github.com, then an **Agents tab per repository**, then a "My Work" view in the Copilot desktop app: active sessions, issues, PRs and background automations across repos. Every session runs in its own git worktree that the app creates and cleans up. "Agent Merge" watches CI, tracks required reviewers, fixes failing checks and merges when your conditions hold. `gh agent-task list` shows the same list from a terminal (reported).
- The unit here is the **PR**, not the folder. The session list is a view of work in flight on the forge.

### Devin, Amp, opencode

- **Devin**: cloud sessions that end in a PR, now inside Windsurf (see above). Not read beyond that.
- **Amp** (read https://ampcode.com/news/thread-map): the unit is a **thread**, and threads link to each other by mention, handoff and fork. The CLI's **thread map** shows the graph of one piece of work (hub and spokes, or a chain); Enter opens a thread. Visibility per thread (private, workspace, unlisted); public discoverable threads were removed (reported). Labels for tagging were reported as coming.
- **opencode** (234,000 stars by `gh repo view`): one server serves the TUI, a web UI and a mobile app, so any client attaches to the same sessions (`opencode serve`, `opencode --server <url>`, `opencode pair`) (read https://opencode.ai/docs/web/). I did not find docs for its desktop app's session list.

## Patterns

### 1. Where a session hangs

Three shapes show up. Most products use the first; tmux uses the second.

```
A. project > session            B. window > pane           C. forge > PR
   repo/                           tab (per project)          repo
     session  (worktree)             pane (agent)               task/PR
     session  (worktree)             pane (agent)               task/PR
   VS Code, Zed, Kiro, Codex,      tmux today, Warp          GitHub mission control,
   Claude desktop, Conductor,      (tabs hold panes)         Devin, Terragon
   Paradev, Emdash, Air
```

A and B can be combined: Warp's vertical tabs show one row per pane or one per tab, and Zed's threads sidebar groups agent and terminal threads under the same project header.

### 2. A session's life

```
 start ---> working <--> blocked on you ---> done ---> archived ---> deleted
   |                                           |           |
   |  (worktree created)           (PR opened) |  (worktree saved, then removed)
   +-- throwaway (quick chat, no project) ?--> promote   (restore recreates it)
```

The "promote" arrow does not exist in any docs I read. Archive saves state and removes the checkout; restore recreates it. Delete is a separate, permanent step (VS Code, Zed, Claude).

### 3. The attention path

```
 per-row badge  ->  unread dot  ->  inbox/mailbox  ->  OS notification (only if not looking)
 (all products)     (Warp, VS Code)   (Warp, VS Code,     (Warp, Zed, Claude desktop,
                                       Codex triage)       Paradev dock badge + chime)
```

Warp's rules are worth copying: three kinds only (Complete, Request, Error), at most two toasts at once, a toast jumps to the session on click, the dot clears when you focus the pane, and OS alerts only when the app is in the background.

### 4. What each row shows

The richest rows combine: status badge, title, folder or project, branch, diff stats (+/-), PR and CI state, context used, background tasks. Warp (vertical tabs: cwd, branch, diff stats, PR badge, status) and the Claude desktop rail (environment, changes, PR and CI, context, background tasks) are the two to study. VS Code adds credits per chat. Almost nobody shows "time since it last needed you" or "cost so far" in the list itself.

### 5. Where it is converging

- **Two windows, not one.** VS Code, Cursor and Kiro each added an agent-first surface *beside* the editor and let you move a session between them. Users reacted well to this and badly to being forced out of the editor (Cursor forum, HN).
- **Worktree per task as the default isolation.** With a setup script, a list of ignored files to copy (`.worktreeinclude` appears in Conductor, Codex and Claude, so it is becoming a convention), and a port per workspace.
- **Reversible removal with a snapshot.** Codex snapshots before deleting a worktree. VS Code commits to the session branch. Zed saves git state. JetBrains saves then removes.
- **The PR loop moved into the app.** Auto-fix CI and review comments, merge when green (Claude desktop, VS Code Agent merge, Copilot Agent Merge).
- **Open protocols.** ACP (Zed, JetBrains) lets one UI host Claude Code, Codex, Gemini. Zed's external threads depend on the integration for restore, checkpoints and token display, so ACP gives a list but not full parity. The other way is to read hooks and session files, as Emdash and Paradev do.
- **Remote and many-client.** A server holds the sessions and several clients attach (opencode, Paradev web and mobile, Claude Remote Control, Codex cloud). This is the multiplexer idea again, one level up.
- **Agents managing agents.** Claude can list, read and message other sessions; Paradev exposes a CLI and MCP so agents drive the app. Worth leaving a door open for, not building.

## What a keyboard-driven terminal user would miss, and what the apps do better

**Missed in the apps:**
- One key to jump to the next session waiting on you. Warp's mailbox and VS Code Inbox are close, but both are mouse-first lists. A key in the terminal is faster than any of them.
- Two agents side by side in one view as the default. Claude desktop does it with Option-click, VS Code shows several sessions side by side, but neither is the normal state.
- Staying alive when the UI closes. Most apps keep sessions as long as the app is open; only VS Code's Agent Host, opencode's server and the cloud products survive a closed window.
- Starting something in under a second from a keystroke into a new folder, including a throwaway.
- Running the same CLI you already use. The apps either wrap it (Paradev, Emdash run the real CLI in a terminal) or replace the UI (Zed's external agents, Air), and the replacements lose features the CLI has first.

**Done better in the apps:**
- Review. Inline comments on diff lines sent back to the agent (Paradev), per-hunk accept in a multi-buffer (Zed), diffs by last turn or by branch (VS Code).
- Per-session facts without opening it: PR and CI state, diff stats, context used, background tasks.
- Cleanup with a safety net: archive, restore, snapshot, 15-worktree cap.
- Visual artifacts and a browser pane (Antigravity, Claude, Cursor Design Mode).
- Handoff between local and cloud.

## Native window or character grid

| Idea | Fits a character grid? |
| --- | --- |
| Sidebar of sessions grouped by project, with badge, title, branch, +/- stats | Yes (Warp's own vertical tabs prove the model, though Warp itself is a native app) |
| Status badges, unread dot, inbox, "next waiting" key | Yes |
| Palette or fuzzy switcher over live and past sessions | Yes, and it is what a terminal does best |
| Archive, restore, promote, prune | Yes |
| Timeline, thread map (Amp's is already a CLI feature) | Yes, as a tree |
| Split view of two agents | Yes |
| Diff view, unified or side by side | Yes, with limits; inline comment threads are awkward |
| OS notification, dock badge, sound | Needs a helper, but works from a terminal program (`terminal-notifier`, bell, OSC 9/777) |
| Images, screenshots, browser recordings, rendered artifacts | Only with a terminal that supports an image protocol; otherwise native |
| Drag-and-drop panes, drag a pane onto a tab | Native |
| Kanban board (Windsurf) | Possible but poor in a grid; a grouped list does the same job |
| Embedded browser pane, design mode | Native |

Most of what is asked for (navigation, finding, throwaway, attention) is in the first block, so round 1 gives no reason on its own to go native. The case for a native window is review and images, and those are not the stated pains.

## Against the three pains

- **Many projects.** Every app assumes you *add* a project (Conductor "open it", Codex "add a project", Zed "Add Project"). None derive the list. The only auto-derived grouping is JetBrains grouping cloud runs under the project of their git remote. Grouping by project in the sidebar is universal, but with many projects a flat grouped list is too long; no app has solved it, and they all rely on search plus "recent". The multiplexer should start with recency and fuzzy search, and show only projects with a live or recent session by default.
- **Finding old sessions.** The best available is title fuzzy search (Zed), a date-grouped list with a search box (Air), and archive tabs (Claude, VS Code). VS Code's docs say to look through history by topic, file or PR, and offer no search. Full-text search across transcripts is not in any product I read. A local index here would be better than all of them.
- **Throwaway sessions that may be kept.** VS Code's quick chat (not tied to a project, no files) and ChatGPT-style chats outside a project are the only precedent; promotion is undocumented. A temporary folder is more honest: a session always has a folder. The design question is only what "upgrade" moves.
- **Tabs holding two agents side by side.** Warp's "View as: Tabs vs Panes" and "Summary" row is the best precedent: the list can show a tab as one row summarising its panes, or each pane as a row. A project-per-tab layout can therefore also drive a sidebar, without giving up tabs.

## Ideas worth borrowing, ranked by value over cost

1. **One row per session with status badge, title, project, branch, diff stats and PR state, plus a "next waiting" key.** Highest value, cheap, fits the grid. Source: Warp rows, Claude rail.
2. **Inbox mode: a view of only the sessions that need you, with acknowledge-and-defer that does not archive.** Cheap. Source: VS Code Inbox, Antigravity's Inbox/Resolved. Keep three notification kinds only (Complete, Request, Error) as Warp does.
3. **Archive is not delete; archive saves, restore recreates.** Source: Codex snapshot, VS Code commit-then-remove, Zed. Gives pruning a safe first step.
4. **Group by project, with recency first and search over everything.** Source: Zed, Claude, Paradev. Add a local transcript index for what nobody offers.
5. **Terminal threads next to agent threads in one list**, so a shell and an agent are the same kind of row. Source: Zed.
6. **Cap and auto-clean worktrees** (Codex keeps the newest 15, never touches pinned or running ones). Cheap if we create worktrees at all; skip creating them in v1 if not needed.
7. **Quick, projectless session with an explicit "promote to project" action.** Source: VS Code quick chat. Nobody does the promote half, so there is nothing to copy; design it.
8. **Tab-as-row summary view** (Warp). Cheap once rows exist.
9. **A side question that does not write back** (Claude's Cmd+;). Useful but it is a harness feature, not a multiplexer one.
10. **Thread map for related sessions** (Amp). Nice, but only if sessions already record forks and handoffs. Later.
11. **Hooks written into the agent's config for status** (Emdash). It works, but it edits the user's config. We should read what the agents already write and ask before editing anything.

## Things to avoid

- **A kanban board for sessions.** A grouped list with a state filter does the same in a grid.
- **Making the agent UI replace the terminal.** Cursor's forum and HN reaction, and Zed's note that external threads lose restore and checkpoints, say the same: keep the real CLI.
- **Silent worktree creation without cleanup.** The reported hundreds of abandoned Cursor worktrees. Always tie one to a session and show how many exist.
- **Notification overload.** Warp limits toasts to two and clears the dot on focus. More than that trains the user to ignore it.
- **Feature drift into a workspace app.** Crystal became Nimbalyst with spreadsheets and diagrams; Terragon died when vendors absorbed it. Stay a navigator and a keeper of sessions.
- **Public sharing by default.** Amp removed public threads after the risk of leaking code and command output.
- **Cloud features.** Cost surprises ($2,000+ in two days, reported), and every vendor is building it. Out of scope.
- **Per-agent-only integration through a protocol.** ACP gives a list but loses restore, checkpoints and token counts for external agents (Zed docs, read).

## Open questions for the navigation mockups (round 2)

1. Is the primary list sessions or projects? Zed and Claude list sessions under project headers; with many projects, projects first or a flat "recent sessions" list with the project as a column?
2. Should a tab (project, two agents) be one row or two? Warp lets the user toggle; which is better here?
3. What is the "next waiting" ordering: oldest waiting first, or the most recently active? No product documents this choice.
4. Does a throwaway get its own section at the bottom of the list, or sit in the same list with a marker? What does promote ask for: name, project, or just a keystroke?
5. How much of review belongs in the tool? Show diff stats and PR state only, or open a diff view too? The apps' strongest advantage is review, and it could be left to a pager or an editor.
6. Do we show past sessions (archived) in the same list as live ones, filtered by default, as VS Code's "External" and Archived toggles do?
7. How much detail on a row before it is noise: which of context used, cost, time since last needed, background tasks is looked at? Needs a mockup.
8. Should the same list appear in the pane switcher popup (as now) and in a persistent sidebar, or only one?
9. Is a second client (a phone or browser view of the same list) wanted, as opencode, Paradev and Claude Remote Control offer? Not for v1, but it changes whether the daemon needs a protocol from day one.

## What this means for the design

- Make **the session row** the central design object, not the tab. A tab is a layout of rows. Everything in the apps (grouping, inbox, archive, search, prune) hangs off a row with a state.
- Build the **inbox and the "next waiting" key first**; they are what the apps do worst for a keyboard user.
- Use **archive as the safe default and delete as the explicit second step**, and make a throwaway a normal session in a temp folder that can be promoted.
- Keep the **real CLIs in real panes**. Do not wrap them in a chat UI. Read status from what agents already write, and edit their config only with consent.
- Do not plan a native window from this survey alone. The things that need one (images, inline diff comments, drag and drop, browser pane) are not among the stated pains.
- Borrow the **local index** idea from nobody: it is our differentiator.

## Not done / could not read

- **Not opened in full or at all:** Cursor's blog and docs pages (blog fetch returned 429; I used the changelog and forum), Conductor's feature, archive and keyboard docs (only the worktree guide read), the official Codex app layout pages (the pages I reached were nearly empty; the review queue detail is from a third-party blog), GitHub mission control docs (search summaries), JetBrains' Air announcement pages (403), Warp blocks, Drive and the agent management panel docs, Devin's own docs, opencode's desktop app, Windsurf's own site (only the Devin blog), JetBrains' new terminal.
- **Not found:** user complaints from Reddit threads (search returned none); HN comments are known only through a dev.to summary of the Cursor 3 thread. Complaint and praise lines marked "reported" are second-hand.
- **Not verified:** the Windsurf rename and Cascade retirement, the Antigravity Inbox status, the Orca star count, the Terragon end-of-service date, Cursor's removal of abandoned worktrees.
- **Not tried:** I installed and ran none of these apps. Nothing here is measured.
- **Fetch tooling note:** WebFetch answers come from a small model summarising the page, so "read" means the page was fetched, not that I read every line. Several pages returned partial answers and I said so where it mattered.

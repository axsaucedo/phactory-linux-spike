# How others did it

Written 2026-12-20. A map of the tools people use to run and navigate many coding-agent sessions, what each one gets right, what its users complain about, and what nobody does yet. The hands-on companion is [try-these.md](try-these.md).

**Summary for the design.**

- The field is crowded and young. About 60 tools were found, most created in 2026, many built mostly by agents, several already stalled (claude-squad has 9,003 stars and 1 commit in 90 days). Stars say little about health.
- Almost everyone agrees on the basics, which scripts on tmux give too: four agent states (working, needs you, done-unseen, idle), state rolled up to the tab or project, a key to jump to the agent that needs you, and `claude --resume <id>` after a reboot. These are table stakes, not differentiators.
- A small open standard is forming for that plumbing: **OSC 7501** (a program reports its status to the terminal) and **OSC 7577** (a program tells the terminal how to resume it). Both come from Rex, the Ghostty team's terminal, and Zellij 0.46, tuios, herdr and cmux already read 7501. Adopting them is cheap and makes our tool work with the agents rather than scrape them.
- The three things wanted most are where the field is weakest. **Finding an old session**: only tty7, agent-deck and Kenn's agentsview search past conversations at all. **Throwaway sessions that can be kept**: only T3 Code has it (scratch threads, "Turn into project", automatic cleanup), and it is a chat app, not a terminal. **Projects that organise themselves**: only tty7 groups tabs by git repository on its own.
- Engine: new tools almost all use Ghostty's engine library (libghostty-vt) inside a server that owns the terminals, with the window as a thin view. Nobody serious writes a new emulator.
- What users reject: heavy GUIs that replace their terminal, input bugs when one TUI wraps another (shift-enter, arrows, paste), notification noise, telemetry on by default, VC-funded churn, and "yet another identical tmux plugin". A loud camp says "I just use tmux".

## How to read this page

Every claim is graded. **Measured** means I or a research subagent ran the command this session (commands are in the "How this was made" section). **Read** means the primary page (README, docs, issue) was opened this session; URLs are given. **Reported** means a search summary or secondary source. The deep reading was split across three subagents whose raw notes are not in git; everything quoted here was checked against them, and the hands-on parts (installs, launches) I ran myself.

Words used below: a **multiplexer** keeps terminals alive in a background server so a window can close and reattach (tmux is one). A **pane** is one terminal. A **hook** is a script the agent runs at fixed moments (session start, needs permission, finished), which is how a tool learns an agent's state exactly. **Screen scraping** means reading the visible text of a pane and guessing the state. A **worktree** is a second checkout of the same git repository in another folder, used so agents do not edit the same files.

## The map at a glance

Numbers are **measured** with `gh api` on 2026-12-20. "90d" is commits since 2026-09-21; ">100" or ">=1000" means the count was capped.

| Tool | Unit you navigate | Drawn where | Engine | Agent state from | Stars | 90d | Licence |
|---|---|---|---|---|---:|---:|---|
| herdr | workspace > tab > pane, agents in a sidebar | TUI in your terminal; also a native app (herdr-app) | own server, libghostty-vt | screen reading, integrations override | 55,973 | 175 (TUI), 755 (app) | Apache-2.0 |
| cmux | workspace (sidebar row) > tab > split | native Mac app (Swift) | libghostty; app owns processes | hooks injected by a `claude` wrapper, OSC 9/99/777 | 29,252 | >=1000 | GPL-3.0 (app) |
| Zellij 0.46 | session > tab > pane, Attention Inbox | TUI; `zellij terminal` own window | own server, own parser | OSC 7501, plugins | 36,729 | 194 | MIT |
| tuios | session > workspace > window, Inbox | TUI in your terminal | own daemon (Go), optional libghostty-vt | hooks for 19 agents, screen fallback, OSC 7501 | 7,009 | >=1000 | MIT |
| tty7 | repo group > tab > split | native app (GPUI) | own server, alacritty_terminal | hooks (one-click per agent) | 1,614 | 420 | Apache-2.0 |
| Rex (Superlogical) | session > window > block | native app | own server, libghostty | OSC 7501 (it wrote the spec) | closed | n/a | proprietary, free (reported) |
| Ghosthub + kwt (Kenn) | host > session, worktrees | native Mac app over your tmux | your tmux / herdr / Rex / Zellij | kwt hooks | 117 + 43 | >100 | Apache-2.0 |
| agentsview (Kenn) | past session (transcript) | web UI, desktop, CLI | SQLite FTS5 index | transcript files | 6,748 | >100 | MIT |
| Claude Code agent view | background session | TUI (`claude agents`) | Claude's own supervisor daemon | native | n/a | n/a | proprietary |
| T3 Code | thread in a project | Electron, web, mobile | own server running the harnesses | native | 106,048 | >100 | MIT |
| workmux | worktree = tmux window | inside tmux | tmux | hooks | 3,130 | 311 | MIT |
| agent-deck | session in groups | TUI over tmux, web | tmux | hooks, screen fallback | 1,427 | 1,338 | MIT |
| agent-of-empires | session under saved projects | TUI over tmux, web | tmux | screen reading, ACP view | 5,509 | 1,697 | MIT |
| claude-squad | instance = tmux session + worktree | TUI over tmux | tmux | screen reading | 9,003 | 1 | AGPL-3.0 |
| luvus | workspace > tab > pane, agents sidebar | TUI | own server, own VT engine | screen reading (claims no hooks) | 1,037 | >100 | Apache-2.0 |
| Condr | workspace per project | native (GPUI) | own server, libghostty-vt | integration | 19 | 907 | Apache-2.0 |
| Boo (Coder) | one session = one terminal | TUI | own server, libghostty-vt | none | 799 | 0 | MIT |
| sesh | one tmux session per folder | picker over tmux/herdr/Rex | none | none | 2,964 | 78 | MIT |
| Conductor | workspace per task (branch + worktree) | native Mac app | own | native | closed | n/a | closed |
| Warp | vertical tab | native terminal | own | plugins for Claude | closed | n/a | closed |
| Nimbalyst (ex Crystal) | session per worktree, kanban | Electron | embedded Ghostty | own SDK wrapper | 2,209 | >100 | MIT |
| vibe-kanban | kanban issue > workspace | web | own | own | 29,060 | 33 | Apache-2.0 |

The other ~40 names found (Corgi, zmx, ccmux, opensessions, Pertmux, Paseo, Ovis, tortie, nodeterm, leapmux, rune, dmux, ccmanager and more) are listed under "Also found" below.

## The tools that matter, in depth

### herdr: the agent-first tmux everyone talks about

herdr is "the runtime your coding agents live on" (read, https://github.com/herdrdev/herdr). It is a client and server multiplexer like tmux: a background server owns the terminals and a TUI draws them inside whatever terminal you use. It has the biggest following in this space (55,973 stars, measured) and the biggest HN threads (404, 368 and 281 points; measured via hn.algolia.com).

- **Unit.** Session > workspace ("one per repo, task, or investigation") > tab > pane. An *agent* is a process it recognises in a pane. (read, https://herdr.dev/agent-guide.md)
- **What it shows.** Five states per agent: blocked, working, done (finished, not yet looked at), idle (seen), unknown. A blocked agent makes its pane, tab and workspace look blocked, so the state rolls up. (read, https://herdr.dev/docs/agents/)
- **How it knows.** By default it finds the agent process and reads the bottom of the pane against per-agent rules. Installed integrations or agents that report their own state override that. "Blocked" is only shown on a strict match, otherwise it falls back to idle, which is a deliberate choice against false alarms. (read, same page)
- **Moving.** Mouse first: click a pane, tab, workspace or agent. Keyboard via a `ctrl+b` prefix, a navigate mode, and an agents sidebar across all workspaces and remote machines. (measured: first-run screen; read: agent guide)
- **Restore.** The most thorough design found: seven layers from live detach, through a layout snapshot and up to 48 rolling snapshots, to native agent resume (on by default once the Claude integration is installed, which runs `claude --resume <id>`), and an experimental live handoff of running terminals to a new server on upgrade. (read, https://herdr.dev/docs/session-state/)
- **Not there.** No search of past conversations, no throwaway concept, no project picker. (read, session-state page)
- **Where it is going.** It split in late 2026 into the TUI (last stable v0.9.5 in October, preview builds since), a headless core `hc` that "draws nothing", and herdr-app, a native desktop app with JavaScript mods and telemetry on by default. A third party builds a GPUI client on it (sheprd) and another a phone and web UI (Ovis). herdr joined Y Combinator. (read: READMEs; measured: release list)
- **Complaints.** Added keystroke latency against tmux under many busy panes (#1134; one user measured about 9 ms more at p50 and 12 ms at p95), status latched on "working" (#198, 23 comments), a nix-wrapped `claude` not detected (#803), and on macOS the server has no app identity so panes lose Local Network access and privacy prompts (#808, 25 comments). On HN: "what does this add over tmux?", "Vibecoded. Nope.", and distrust of VC funding. (measured: issue lists; read: HN threads)
- **Measured here.** `brew install herdr` gives v0.9.5 with no dependencies. It launches in a 160x45 tmux pane, shows a sidebar ("spaces", "agents grouped") and a first-run screen offering integrations for claude, codex, copilot and opencode. Its help text speaks to AI agents directly ("Are you an AI? ... run: herdr --skill"). One gotcha: with a long home folder it fails with "local socket name length exceeds capacity of sun_path", because Unix socket paths are limited to about 104 bytes on macOS. Any daemon we build must keep its socket path short.

### cmux: the best attention and notification design

cmux is a native macOS terminal built on Ghostty's library, with a vertical sidebar of workspaces and notifications for agents (read, https://github.com/manaflow-ai/cmux). It is a terminal app, not a multiplexer: its processes die when you quit, unless you opt into `cmux local-tmux` or `cmux local-zellij`, which hand persistence to tmux or Zellij (read, README "Session restore"; measured: both commands in `cmux --help`).

- **Attention queue.** `Cmd+Shift+U` jumps to the latest unread notification; `Ctrl+Cmd+U` marks the current one read and jumps to the next. A Feed panel lets you answer permission requests, plan approvals and agent questions inline without visiting the pane. (read, docs/feed.md, docs/notifications.md)
- **Anti-noise.** Focusing a pane marks it read; notifications for the focused pane, or when the app is focused, can be suppressed; subagent notifications are suppressed by default; and notification hooks take JSON in and return JSON out, so a script decides about banner, sound and flash. This is the richest anti-noise model found. (read)
- **Naming.** Optional AI naming of workspaces from the transcript, so the sidebar is not ten rows called "Claude Code". Manual names always win. (read, docs/workspace-auto-naming.md)
- **How it knows.** It ships a `cmux-claude-wrapper` that, inside a cmux pane, adds `--session-id` and `--settings` to each `claude` call so Claude's hooks report back to cmux, and passes through unchanged outside cmux (measured: read the script in the installed bundle). So it never edits `~/.claude`. Its tracking spec says to bind a hook to a pane by an injected id, then the terminal device, then the process tree, "never from terminal-title string matching, never from newest-file-by-mtime scans" (read, docs/agent-session-tracking-spec.md). Worth copying.
- **Complaints.** The sidebar's Running and Needs Input indicators are "flaky and unreliable" (#1027), Claude notifications have inconsistent delay (#2322), Linux support (#330, 62 comments). Show HN: "18 (!) releases in two days", "buggy mess". (measured: issue lists; read: HN 47079718)
- **Measured here.** `brew install --cask cmux` gives 0.65.2 (signed, team 7WLXT3NR37), plus a `cmux` CLI. The bundle carries wrappers for claude, codex, amp and pi, a `cmux-tui` binary, a PostHog analytics bundle and its own copy of Ghostty. Launched in the background it ran; its control socket was not up within 8 seconds; I quit it.

### Zellij 0.46: the mature multiplexer that caught up

Zellij is the established Rust multiplexer (MIT, since 2020). In 2026 it added most of what people script on tmux (read, release notes and https://zellij.dev/news/terminal-inbox-session-previews/):

- 0.44: a single-screen session manager to create, attach or resurrect sessions by name.
- 0.45: desktop notifications from OSC 9, 99 and 777, with a fix for notification floods.
- 0.46 (November): an **Attention Inbox** in the session manager fed by OSC 7501, **session previews** (see and type into another session without switching), and `zellij terminal`, Zellij in its own window with a tray icon showing an attention count.

Resurrection saves layout and the command in each pane every 60 seconds, indexes saved sessions in SQLite, and lets a program declare its own resume command (`zellij action set-resurrect-command`). Exited sessions are deleted only by hand. (read, https://zellij.dev/documentation/session-resurrection.html) Plugins add status glyphs on tabs (zellij-agent-activity) and a list of agents across sessions (zellij-agents-manager). Weak spots: keybinding conflicts with editors (#1399, 52 comments, open) and no search of past conversations. The maintainer wrote in 0.46 that "venture capital supported firms have been moving into this space".

**Measured here.** `brew install zellij` gives 0.46.1, no dependencies. It launches and offers on first run to "Install Zellij.app". `Ctrl-o w` opens the session manager with two tabs, Inbox and Sessions.

### tuios: the closest terminal-UI "agent-first tmux"

tuios is a Go TUI multiplexer and tiling window manager with a daemon, "a terminal window manager that knows what your agents are doing" (read, https://github.com/Gaurav-Gosain/tuios). One developer, very active (>=1000 commits in 90 days, measured).

- **Inbox** (`Prefix+i`) gathers "approvals, questions, mail, errors, finished turns" from every session and machine; `Prefix+o` jumps to the **oldest**, and you can answer from the Inbox without visiting the pane. This is the "next agent waiting on me" key. (read)
- State from hooks for 19 harnesses, with process, screen and title fallbacks, and a per-agent table that says which source and which test covers it. It reads and writes OSC 7501; `tuios status working --progress 40` lets any script show up like an agent. (read, docs/AGENT_STATE.md)
- After a real restart the session returns with layout and history, and the Inbox **offers** to resume each agent conversation rather than doing it automatically. (read)
- Extras: per-pane grants limiting what an agent in that pane may do to tuios, an MCP server, a tmux shim so Claude agent teams open tuios panes, worktree helpers. Its own open issue asks for a contextual help mode because the surface is huge (#1673). Breadth is the risk.
- **Measured here.** `brew install tuios` gives 0.13.3 ("pure-Go backend"). It launches to a welcome screen with a sessions rail on the right and offers "U use zellij keys". It leaves a `tuios daemon` running after the client exits; `tuios kill-server` stops it and says "Session state was saved".

### tty7: the only one that answers pains 1 and 2 directly

tty7 is a native GPU terminal (Zed's GPUI, alacritty_terminal as the engine) with a background server that "owns your shells and panes, not the window" (read, https://github.com/l0ng-ai/tty7).

- **Projects organise themselves.** Every unpinned tab is filed under the git repository of its folder, live; a worktree nests under its repository; SSH tabs group under the host; you pin a group to keep it. (read, docs/window/sidebar.mdx) This is the "self-structuring" behaviour that is wanted, with one level of grouping.
- **Past sessions are searchable.** `Cmd+P` Search Everywhere has a **Sessions** tab: "past coding-agent sessions on this machine, the ones that ran in the focused tab's directory first, then the rest, newest first. Enter resumes one." It reads each agent's own history files, so there is no separate index to keep. (read, docs/window/search-everywhere.mdx)
- Fork a conversation into a split from a right-click (`claude --resume <id> --fork-session`). After a reboot, layout, screen and agent conversations come back with their original flags. (read)
- **Measured here.** The notarised release (v26.10.0, Developer ID, `spctl` accepted) launches; quitting the window leaves its `--daemon` running by design (I stopped the one I started). Issues were not read (rate limit), and it is young (created July 2026).

### Rex and its two protocols

Rex is a terminal and multiplexer from Superlogical, the Ghostty team, built on libghostty, free and closed source (reported: flaviocopes.com, terminaltrove; read: https://www.superlogical.com/rex). It cannot be our base, but it wrote two small specs that the others are adopting (read, https://www.superlogical.com/rex/docs/build/program-status and /program-resume):

- **OSC 7501, program status.** An escape sequence a program prints to say `idle`, `working`, `done`, `blocked` (with kind `permission`, `question` or `auth`), or `error`, with an optional message and progress, and nested ids for subtasks. Terminals "should rate-limit external effects such as notifications". Claude Code already emits it (read, anthropics/claude-code#112408).
- **OSC 7577, program resume.** A program reports its argv and folder, signed with a per-terminal token from the environment so that text printed by `cat` cannot plant a resume command. The terminal reruns it after a restart. There is an open request for Claude Code to emit it (#112408, opened 2026-12-18).

Together these replace most of a tmux status and resume script with something the agents speak themselves.

### Kenn Software: Ghosthub, kwt and agentsview

Kenn's bet is the opposite of ours: sit **above** tmux rather than replace it (read, https://kenn.io/blog/ghosthub-multiplexer-hub/).

- **Ghosthub** is a native Mac app (Swift, libghostty 1.4.0 for drawing) that attaches to existing tmux, herdr, Rex and Zellij sessions, local or over SSH, plus T3 Code threads, in one sidebar. Badges: Approval, Input, Done (clears when viewed), Working. A "Needs Attention" sort floats blocked agents to the top across hosts. No content search (the palette searches names), no throwaway concept, no documented jump-to-next-waiting key. Complaints: sessions dropped on collapse and expand (#250), cold-boot sidebar failure (#225), reads only the default tmux socket (#256). (read: README, https://ghosthub.ai/docs/sessions/; measured: issue list)
- **kwt** is the engine under it: a Go CLI with a daemon that manages worktrees and their tmux sessions, records `working | approval | input | done` through hooks, and restores everything after a reboot with `kwt session restore --all --continue`. After a reboot Ghosthub shows dimmed "saved" rows you click to restore. This is tmux-resurrect plus `claude --resume`, turned into a product. A lesson from its issues: tying a session's identity to a branch name breaks when the branch is renamed (#148, #109). (read: README; measured: issues)
- **agentsview** is the one real cross-agent transcript index: a daemon watches the agents' folders into SQLite with full-text search (FTS5), optional embeddings, a web UI, cost analytics and an MCP server (read, https://agentsview.io/docs/). Its docs warn the first embedding build of a large archive "can take hours". For a large archive the useful slice is the keyword index over folder, branch, first prompt, last activity and resume id; the analytics, embeddings and sync are more than we need.
- **Measured here.** Ghosthub 0.15.0 (notarised, Kenn Software Inc.) and kwt 0.11.1 were downloaded into the worktree and verified; I did not launch Ghosthub because it would attach to a live tmux server.

### Claude Code's own views

All read from https://code.claude.com/docs (agent-view, sessions, remote-control, desktop) and the changelog (latest 2.1.353; agent view arrived as a research preview at 2.1.139).

- **Agent view** (`claude agents`) is a terminal screen of every **background** session, grouped Pinned / Ready for review / Needs input / Working / Completed, each row with a Haiku-written one-line summary and a PR badge coloured by CI state. Space opens a peek panel where you can reply inline. Filters like `s:blocked`. `claude agents --json --all` gives machine-readable state. It only sees sessions its own supervisor daemon owns, so ordinary panes are invisible to it until moved with `/bg`. After a reboot, sessions show "failed" for 48 hours and "stopped" after that; both resume on attach.
- **The resume picker** scopes to the current worktree by default; `Ctrl+W` all worktrees, `Ctrl+A` all projects, `Ctrl+B` current branch. It filters on titles, not on what was said. That is why an old session is hard to find. Transcripts are kept 30 days by default (`cleanupPeriodDays`), and the transcript format "is internal and changes between versions", so an index should use the `transcript_path` that hooks report.
- **Remote Control** connects the phone and web apps to local sessions. A multiplexer should not rebuild it, only not break it.
- "FleetView" was not found in any doc or changelog read; it may be another name for agent view (unverified).

Codex is similar and thinner: `codex resume` has Cwd / Repo / All scopes, `codex agents` lists running tasks with search by name, prompt or folder, and its shared background daemon means hook-based tools must run `codex --no-daemon` to know which pane a session is in (read: learn.chatgpt.com developer commands; Ghosthub docs). The Codex app and cloud tasks could not be read in detail.

### T3 Code: the only real throwaway-then-keep design

T3 Code is a server that runs Claude Code, Codex and others, with Electron, web and phone clients (106,048 stars, MIT; read, https://github.com/pingdotgg/t3code docs). It is a chat-first control plane, not a terminal, but it is the best prior art for pain 3 and for pruning:

- Pick **No project** and you get a scratch thread in `~/.t3/scratch/<date>-<slug>-<id>`. Later, **Turn into project** converts that folder in place.
- A sidebar with Pinned / Active / Working / Settled / Snoozed, with a 5-second undo toast. Finished quiet runs settle without an alert.
- Automatic **storage cleanup** (off by default, hourly) removes scratch folders after some days inactive or settled, and worktrees of merged PRs, but never anything with uncommitted changes; "Delete now" shows what would be removed, kept or orphaned.

Complaints are a long tail of provider-adapter bugs and speed ("20+ min vs 3m24s" for the same task, #695). (measured: issue list)

### The tmux-native camp: workmux and agent-deck

These keep tmux and add the agent layer.

- **workmux** (read, https://github.com/raine/workmux): one worktree = one tmux window = one agent. Hooks put working, waiting and done icons in window names, which clear on focus. `workmux dashboard`, a persistent `workmux sidebar`, `workmux last-done` (jump to the most recently finished or waiting agent; press again to cycle) and `workmux resurrect`, which reopens windows after a crash and resumes the agents. `workmux claude prune` removes stale entries from `~/.claude.json`. Users like it as "the perfect level of abstraction over tmux + git". Caution: its brew formula depends on tmux and upgrades an older one.
- **agent-deck** (read, https://github.com/asheshgoplani/agent-deck): a TUI over tmux with declarative groups, fuzzy search with status filters, a waiting queue in the tmux status bar (`Ctrl+b` then `1-6` jumps), and **`G` Recall**, a search across every conversation on the machine. Recall is the only feature in the tmux camp aimed at pain 2 (read, not run). Its top bugs are all input handling: arrow keys, shift and escape sequences leaking when it wraps a TUI (#539, #544, #397, #585, #445). Measured here: the v1.16.45 release binary runs and warns that tmux 3.4 "has an unfixed control-mode NULL deref (tmux #4980) that can crash the server". Homebrew's stable is 3.8a.
- **agent-of-empires** has saved projects with recents (the nearest thing to `p`), web push notifications held 5 seconds and suppressed while you are looking, and a growing scope (web UI, sandbox, plugins, "software factory"), with 463 open issues triaged by a bot. One HN user said it "corrupted my entire tmux session". **claude-squad**, the best-known name, is effectively abandoned (#214 "No more updates?", #250 "Project Seems Abandoned").
- **sesh** (read, https://github.com/joshmedeski/sesh) is the reference project picker: a session per folder, named from the git repo, ranked by frecency (how often and how recently, importing zoxide's history), one popup key, create if missing. It already supports tmux, herdr and Rex as backends. It knows nothing about agents.
- **Status plugins.** gs/tmux-agent-status has the best anti-noise rule found: show nothing while agents work, only a waiting or done count, never a banner for the pane you are looking at, never twice in 10 seconds. andrsnn/tmux-claude-sidebar separates "unread" from status and offers to close windows stale for a day. r/tmux has a thread titled "So is this subreddit just claude code tmux plugins now?" (177 votes) calling them interchangeable.

### Briefly

- **Conductor** (closed Mac app): a workspace (branch + worktree) per task, archive when merged; added auto-resume for Claude and Codex in November (read, changelog titles).
- **Warp**: third-party CLI agents appear in vertical tabs with branch, folder and a waiting indicator, not in its own agent panel; Claude notifications need a plugin (reported plus read).
- **Nimbalyst** (formerly Crystal): Electron, a session per worktree on a kanban, and sessions linked to the files they touched, which is a neat way to find a session ("who changed this file?"). Persistence bugs (#65, #70).
- **vibe-kanban** (29,060 stars) announced it is sunsetting on 2026-04-10 for lack of a business model; the community continues it (read, https://www.vibekanban.com/blog/shutdown).
- **luvus**: a Rust TUI with an agents sidebar, "jump straight to the next blocked or working agent", search across pane history and reboot resume, claiming detection with no hooks (read, README; unverified). Worth a later look.
- **Condr**: GPUI on libghostty-vt, a server and client, worktrees that copy ignored files and run your setup step before the agent starts.
- **Boo** (Coder): a minimal Zig server on libghostty-vt with a clean agent API (`send`, `peek` the rendered screen, `wait --idle`); no commits since July.
- **Also found**: Corgi, zmx (libghostty session persistence for SSH), ccmux, opensessions, tmux-scout, Pertmux, Paseo (T3-like, custom licence), Ovis (UI on herdr), tortie (Electron on a bundled tmux, keeps ended sessions as "Past Sessions"), nodeterm (canvas plus kanban of live Claude sessions on tmux), leapmux, rune, dmux (stalled), ccmanager, Jai, Rudel (session analytics), Emdash, Paperclip (a different category: companies of agents). Index pages: https://github.com/yigitkonur/awesome-herdr, https://flaviocopes.com/herdr-alternatives/ (reported, not opened).

## Screenshots

Linked, not embedded. Each URL returned HTTP 200 when checked by the subagents (measured) unless marked.

- herdr: https://herdr.dev/og.png
- cmux sidebar and notification rings: https://raw.githubusercontent.com/manaflow-ai/cmux/main/docs/assets/main-first-image.png and https://raw.githubusercontent.com/manaflow-ai/cmux/main/docs/assets/notification-rings.png
- Zellij Attention Inbox and session previews: https://zellij.dev/img/inbox-preview.png and https://zellij.dev/img/session-previews.png
- tuios overview and Inbox: https://tuios.dev/shots/overview.webp and https://tuios.dev/shots/inbox.webp
- tty7 tour: https://raw.githubusercontent.com/l0ng-ai/tty7/main/assets/tour.webp
- Rex: https://www.superlogical.com/videos/agents-at-work/wide.webp
- Condr: https://raw.githubusercontent.com/condrdev/condr/main/assets/screenshots/hero-with-phone.png
- Ghosthub (not fetched): https://raw.githubusercontent.com/kenn-io/ghosthub/refs/heads/website-assets/hero.png?asset=hero
- agentsview: https://agentsview.io/assets/generated/screenshots/dashboard.png
- workmux dashboard (not fetched): https://raw.githubusercontent.com/raine/workmux/refs/heads/main/meta/dashboard.webp
- agent-deck (not fetched): https://raw.githubusercontent.com/asheshgoplani/agent-deck/main/docs/images/readme/hero.gif
- T3 Code (not fetched): https://raw.githubusercontent.com/pingdotgg/t3code/main/.github/readme/hero.webp

## What users say

From HN threads (counts measured via the Algolia API, comments read) and Reddit (read through a headed browser because the JSON endpoint and headless fetches were blocked):

- **Why people leave tmux.** Losing track: one user with 10+ agents "occasionally lost an agent or forgot it ... sitting idle waiting for me to approve something for a few days". herdr wins on mouse support, polish and per-agent status. (read, HN 48756578)
- **Why people stay.** "I still don't fully get the additional value over tmux, beside notification regarding the agent status?" A YouTube title: "Tmux is Still Better Than Herdr". On r/tmux the agent plugins are called interchangeable. (read)
- **Everyone builds their own.** "Nearly every top level comment is about coding their own version of this." (read, HN 50148855, 174 points)
- **An architecture critique.** "A coding agent should run as headless daemon, CLI attaches to it ... scraping tmux is the wrong approach." (read, same thread)
- **Rejected.** Heavy GUIs and new terminal apps ("blank screens, glitchy terminals, macOS-only"), input bugs when one TUI wraps another (copy and paste "95% of the time", image paste, shift-enter), notification noise, telemetry on by default, VC-funded churn, and skepticism about running many agents at all ("my brain would be fried"). (read: HN and r/tmux threads)
- **Asked for and missing.** Worktrees listed with the agents in each, multi-machine sync, and glanceable monitoring (the top r/ClaudeAI posts in this area, 719 and 611 votes, are status displays; threads not opened).

## The navigation models

Six distinct models exist. Most tools mix two or three.

1. **Tabs with panes and status glyphs.** Tabs per project, agents in panes, a glyph on each tab. tmux plus plugins, workmux, Zellij tab plugins, and Warp vertical tabs. Works because it keeps your terminal and muscle memory. Weak when there are many tabs: you scan to find who needs you.
2. **A sidebar listing every agent, with roll-up.** herdr, cmux, Ghosthub, tty7, Rex, luvus. The state of each agent is always visible and rolls up to its project. This is what most new tools converge on. Complaints are about the sidebar being wrong (flaky states), not about the model.
3. **An attention queue.** A key that takes you to the next agent that needs you, in a defined order: cmux "latest unread", tuios "oldest first", Zellij and tuios Inbox, Claude agent view's Needs input group, agent-deck's status-bar queue, workmux `last-done`. Users love it; the open design questions are order (newest or oldest), and whether "done" counts as needing you.
4. **A session manager you step into and out of.** A list screen to pick an agent, then attach full screen: claude-squad, agent-deck, agent-of-empires, ccmanager, Claude `claude agents`, Boo `boo ui`. Users push back when it hides tmux and owns the workflow ("so this is a tmux wrapper?"), and its bug magnet is input passing through layers.
5. **Threads and tasks instead of terminals.** Chat-first control planes where the unit is a task: T3 Code, Conductor, Paseo, Nimbalyst, vibe-kanban (kanban), the Codex app. Strong on lifecycle (scratch, settle, archive, prune) and phones. They drop the terminal.
6. **A hub above existing multiplexers.** Ghosthub over tmux, herdr, Rex and Zellij; Ovis over herdr; sesh as a picker over several. Cheap to adopt and keeps your setup, but inherits the base's limits and the glue breaks (Ghosthub's cold-boot and dropped-session bugs).

**Tabs that hold several panes** fit model 1 as the layout and model 2 or 3 as the overlay. That is also where herdr, Zellij 0.46, tuios and cmux have landed: tabs and splits for layout, a sidebar or inbox for "who needs me".

## What nobody does well

- **Finding an old session by what was said.** Claude's and Codex's pickers search titles in a scope. Only agentsview indexes content (a separate web app), agent-deck has Recall (inside its own TUI), and tty7 lists past sessions with cwd first and newest next (titles, not content). Nobody joins "find it" with "open it in the right pane in the right project".
- **Throwaway sessions that can be kept.** Only T3 Code, and only for chat threads. No terminal tool has it. Nearest: tuios's hidden scratch terminal, tortie's Past Sessions.
- **Pruning by a rule you can read.** T3's cleanup (protect uncommitted work, preview before delete) and workmux's `claude prune` are the only examples. Claude itself deletes transcripts after 30 days by default, which is a rule but not one about value.
- **Projects without setup.** tty7's group-by-repo is the only automatic structure. Everyone else needs a config (agent-deck groups, aoe saved projects, sesh's frecency over folders). Nobody does a one-level domain structure.
- **Reliable state.** Every tool has the same bugs: latched "working", missed "blocked", wrapped binaries not detected, Codex's shared daemon breaking per-pane mapping. Hooks plus OSC 7501 beat screen reading; screen reading remains the fallback everywhere.
- **Restore that is a guarantee.** Everyone resumes `claude --resume <id>` from a captured id, and every implementation has caveats (panes with no hook, agents mid-turn, 48-hour windows). Rex's OSC 7577 is the first attempt to make it a protocol.

## The three pains, against the field

| Pain | Best existing answer | What is still missing |
|---|---|---|
| Moving between projects | tty7 groups tabs by git repo automatically; sesh ranks folders by frecency with one key | Joining the two: automatic structure plus a fast picker over local folders and GitHub repos, aware of which projects have live agents |
| Finding a session | tty7 Search Everywhere > Sessions (cwd first, then newest); agentsview full-text index; agent-deck Recall | Content search that opens the result in place, across Claude and Codex, live and past, in one list |
| Throwaway sessions, upgradable | T3 Code scratch threads and "Turn into project" | The same in a terminal: a temp folder, a session that can later be named, moved under a project and still resume |

## What this means for the design

1. **Do not compete on the basics; take them as given.** Four states with roll-up, a sidebar or popup, a jump-to-next key, auto-resume after reboot. Build them early because nobody switches without them, but they are not why the tool exists.
2. **Speak OSC 7501 and OSC 7577 from day one**, with hooks as a second source and screen reading only as a last fallback. Follow cmux's rule for binding a report to a pane: injected id, then tty, then process tree, never title or file times. Inject hooks per launch (cmux's wrapper pattern) rather than editing `~/.claude`.
3. **Make the three pains the product.** A project list that builds itself from git repos (tty7's grouping, one level), one fuzzy key over projects and sessions (sesh's ranking), a session finder over live and past Claude and Codex sessions, and throwaway sessions with a promote action modelled on T3. These are the gaps; nobody in the terminal world does them.
4. **Keep the index small.** Read the agents' own transcript files; index folder, branch, title, first prompt, last activity and resume id, plus full text with SQLite FTS5. Skip embeddings and analytics (agentsview shows that is where cost and bugs pile up). Pruning should be a rule with a preview and must never touch uncommitted work (T3).
5. **Tabs with panes for layout, an inbox for attention.** That is where herdr, Zellij, tuios and cmux landed. Notifications follow the best anti-noise rules found: nothing while working, never for the focused pane, a short hold before firing, no subagent noise, debounce per pane.
6. **Server owns the terminals; libghostty-vt is the default engine** (engine-options.md will test this). Keep the socket path short (herdr's sun_path failure) and plan for macOS app identity for a daemon (herdr #808).
7. **Input pass-through is the biggest bug class** when you wrap TUIs (agent-deck, aoe). Tests for shift-enter, kitty keyboard protocol, paste and clipboard should be in the first oracle suite.
8. **Stay small and stay in the terminal.** The failures in this field are sprawl (aoe, T3's adapter long tail, cmux's 200 settings), abandonment (claude-squad, vibe-kanban), and GUIs that replace the terminal before they are reliable. A TUI first, with a native window only if round 2 shows the grid is too cramped.

## Not done / could not read

- Not run by anyone: agent-deck Recall, workmux `resurrect`, luvus's hookless detection, Ghosthub against real sessions (I did not attach it), tty7's session search on real transcripts. try-these.md is the guide for trying them.
- Not read: Rex's licence and pricing on a primary page (secondary sources only); the OSC 7577 spec in full; agentsview's retention and compaction pages; Conductor's deeper docs and its 0.107 "Conductors" release; the Codex app and `codex cloud` details; Warp's CLI-agent page (404); the tail of Claude's agent-view doc (fetch truncated); the issue lists of Condr, tty7, tortie, rune, nodeterm and leapmux (GitHub search rate limit); the comments of the two top r/ClaudeAI threads.
- Commit counts marked ">100" were capped at one page and are lower bounds.

## How this was made

- Wide search (measured): `gh search repos "<term>" --sort stars` for about 40 terms and GitHub topics (terminal-multiplexer, agent-orchestration, claude-code-manager); HN via `https://hn.algolia.com/api/v1/search?query=...&tags=story`; Reddit via a headed browser.
- Per tool (measured): `gh api repos/O/R` for stars, licence, language and dates; `gh api "repos/O/R/commits?since=2026-09-21T00:00:00Z&per_page=100" --paginate --jq length`; `gh issue list -R O/R --state all --search "sort:reactions-+1-desc"` and `sort:comments-desc`.
- Hands-on (measured, by me): installs and launches as described in try-these.md, each run in a separate tmux server (`tmux -L landscape`) with `HOME` pointed at a scratch folder so no config was written to the real home, then stopped.

## Name check (desk task)

Checked on 2026-12-20 (measured): `command -v`, `brew info --formula` and `--cask`, the crates.io, npm and PyPI JSON APIs, and `gh search repos` by name and in terminal or agent context. Single English words are almost all taken somewhere on crates.io, npm or PyPI; what matters is a clash on the command line, in Homebrew, or with a tool in the same space.

| Name | Command / brew | crates.io | npm / PyPI | GitHub, same space | Verdict |
|---|---|---|---|---|---|
| roost | free / free | `roost`: a per-project remote workspace with browser IDE, 139 downloads | npm: a 2022 provisioning toolkit; PyPI free | nothing notable (a 1-star "roost-terminal" SSH client) | **clean enough** |
| paddock | free / free | `paddock`: "sandboxed Docker environment for running AI coding agents" | npm stub; PyPI iRacing SDK | vakovalskii/paddock (34 stars): "web cockpit for AI coding agents" | **clash** in the same space |
| weft | free / free | HTML templating (2023) | PyPI `weft`: "durable task substrate for agent systems" | WeaveMindAI/weft (2,112 stars, AI orchestration language), jonesphillip/weft (525, AI agents do your tasks) | **crowded** in the agent space |
| atrium | free / free | `atrium`: "tmux for agents: a multi-agent terminal" (created 2026-09) | npm stub; PyPI an API lib | atrium-rs (Bluesky libraries, 421) | **direct clash** |
| foyer | free / free | `foyer`: a widely used Rust cache, 16 million downloads | npm and PyPI taken | foyer-rs/foyer (1,866 stars) | usable as a command, but the Rust name is owned |

Further names checked the same way. Each is free as a command and in Homebrew:

- **rookery** (7 letters): a colony of rooks nesting together, many agents in one place. crates.io a 2023 placeholder, PyPI a dev-tool package manager, GitHub nothing notable in terminals; a 1-star "rookery-agent" assistant. Clean enough.
- **mews** (4): the row of stables where hawks or horses are kept. crates.io a WebSocket library (32k downloads), nothing in the terminal or agent space. Clean, slightly short.
- **cote** (4): a shelter for doves or sheep. crates.io a CLI builder (35k downloads), npm a well-known microservices library, CotEditor on GitHub. Taken in spirit; skip.
- **eyrie** (5): a high nest you watch from. crates.io a framework, PyPI "a commanding place above your work", a small "agentic factory project manager" repo. Hard to spell; skip.
- **ostler** (6): the person who tends the horses at an inn. Free on crates.io and npm; PyPI a repo-planning tool and a 0-star "ostler-agent" kit. Clean, but obscure.

**My pick: roost.** Five letters, easy to type and say, and the metaphor holds: agents settle in it and you check on the roost. Its only same-space neighbour is a 139-download crate. As a backup, **rookery** says "many in one place" more strongly and is also clear in this space. Drop atrium and paddock outright; they are already taken by agent tools.

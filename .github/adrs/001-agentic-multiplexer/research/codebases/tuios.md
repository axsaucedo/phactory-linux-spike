# Codebase dive: tuios

Repo: https://github.com/Gaurav-Gosain/tuios (MIT, Go). Read at HEAD of 2026-12-20 (shallow clone then unshallowed, in `tmp/clones/tuios`). Hands-on runs used the installed Homebrew 0.13.3 (built 2026-11-16, five weeks older than HEAD) and a build of HEAD. Where a doc describes something newer than 0.13.3 it is marked.

Grades: **measured** (I ran it), **read** (I opened the file or page), **reported** (secondary). All paths are inside the clone.

## 1. Summary

1. tuios is the most complete "agent-first multiplexer" in the field, and also a warning about scope. One maintainer wrote about 90% of 10,028 commits, at 1,700 to 2,800 commits a month since October. It has 147 CLI commands, 221 daemon verbs, hooks for 19 agent harnesses, SSH, a web client, federation between machines, a GPU client, a markup language (TML) and nine side libraries. Most of that is not what we need.
2. The core is small and right: a **daemon owns the ptys and one emulator per pane**, clients attach to it, and a client is only a viewer. Persistence, reattach, the Inbox and the control surface all hang off that daemon.
3. The **Inbox is a daemon-side queue of typed items** (approval, plan, ask, question, mail, errored, resume, finished, ...). Items open and close by themselves when the fact behind them stops being true. One pane has at most one blocking item, so a chatty agent updates a row instead of adding rows. This is the model to copy.
4. **Answering without visiting the pane works two ways**: the harness's permission hook is held open by the daemon until the Inbox answers (needs per-harness opt-in, because the pane shows nothing while held), or the daemon reads the prompt off the screen and presses the right key. Both have safety rules (risk rules, a delay before keys count, a digest of what was shown).
5. **State has a ranked source model, not a score**: hook report > OSC 7501 > screen rule > silence timer > process detection. A weaker source can never overwrite a stronger one, with one narrow exception (a visible blocker the hook missed). This ends a whole class of "flaky state" bugs.
6. **The polish is mostly discipline, not a trick**: truecolor themes derived from a few seed colours, a glyph set with an ASCII fallback, a frame diff that only writes changed cells, zero timers at idle, and a first-run screen that asks one question. It is cheap to copy the ideas and expensive to copy the volume.
7. **Hooks writing into the user's config is solved well**: one marker per entry, a `.tuios.bak` copy, atomic replace, uninstall removes only what it wrote. But the hook command is a 700-character inline shell script repeated in 14 events. We should write one small script file instead.
8. **Screen scraping is the maintenance sink.** Issue #1588 (an empty Codex input box read as a draft for seven hours after a Codex update) shows why. Hooks first, screen rules only as fallback, and keep the fallback small.
9. Go worked: a cold full build of HEAD took 1m13s on a loaded 10-core machine, a one-line change in the biggest package rebuilt in 15s (measured), and the 79 MB debug-symbol binary strips to 47 MB. The cost is volume, not language: 933k non-test lines and 559k test lines.
10. Modal keys (window mode versus terminal mode) are the main discoverability tax. The project's own answer is a leader menu (which-key), a key legend in the dock, three first-run choices, keymap presets (tmux, screen, zellij) and, still open, a contextual help mode (#1673).

## 2. Shape

**Language and size (measured).** Go 1.27 modules. Non-test Go lines 933,771; test lines 559,171; 8,593 `Test` functions, 111 `Fuzz`, 231 `Benchmark`. Commands: `find . -name '*.go' ! -name '*_test.go' | xargs cat | wc -l` and the same for `*_test.go`; `grep -rh '^func Test' --include=*_test.go . | wc -l`.

By part, non-test lines / test lines (same method per directory):

| Part | Non-test | Test | What it is |
| --- | --- | --- | --- |
| `internal/` (all) | 529,693 | 209,755 | everything below |
| `internal/app` | 183,118 | 73,679 | the client: window manager model, input, render, Inbox view |
| `internal/session` | 140,448 | 64,894 | the daemon: sessions, ptys, verbs, attention queue, agent state |
| `cmd/` | 165,225 | 18,303 | CLIs and clients (`tuios`, web, wasm, `guios` GPU client) |
| `sketch` | 88,138 | 9,383 | Mermaid to SVG (a side project) |
| `internal/config` | 34,461 | 7,724 | config file, options, keybindings |
| `ui` | 32,607 | 7,275 | reusable component kit |
| `vt` | 25,457 | 24,697 | the terminal emulator |
| `trp` | 19,342 | 5,894 | remote protocol |
| `e2e` | 8,896 | 266,349 | end-to-end tests |

So about 27% of the tree is end-to-end test code in `e2e/`, and `sketch` (diagrams) is bigger than the emulator. That is what a one-person, agent-speed project looks like.

**Dependencies that matter (read, `go.mod`).** Bubble Tea v2 and Lip Gloss v2 (`charm.land/...`), Charm's `ultraviolet`, `x/ansi`, `x/xpty` (ptys), `colorprofile`; `bubbletint` for themes; cobra for the CLI; `go.mitchellh.com/libghostty` for the optional Ghostty backend; wish and quic-go for SSH and remote; `tuiffects` (the author's own port of terminal text effects) for the screensaver. Nine `tuios.dev/*` side modules: `vt`, `cell`, `cellstr`, `ui`, `harness`, `progstatus`, `progresume`, `acp`, `tml` and others (`ls` at top level).

**Activity (measured with `gh api`).** Created 2025-09-06, 7,012 stars, MIT, 20 open of 451 issues (gh reports 32 open issues plus pull requests), 96 contributors. 10,028 commits; the maintainer has 9,032 of them (gh contributors) and 738 of the 781 visible in the first shallow clone. Commits per month from `git log --format=%ad`: 2026-07 284, 08 1,079, 09 1,307, 10 2,772, 11 2,460, 12 (to the 20th) 1,696. Weekly totals for the last eight weeks: 899, 703, 382, 374, 272, 710, 753, 55 (gh `stats/commit_activity`). Latest release 0.13.3 on 2026-11-16, while main kept moving: the release cadence has fallen behind the commit rate (30 releases total).

**Humans or agents.** `docs/CONTRIBUTING.md` says "please add no trailers, such as Co-authored-by", so trailers cannot tell us. Evidence that agents are heavily involved (read): an `AGENTS.md` that tells agents how to build and which commands touch the live daemon; a `pullfrog` workflow that runs an AI agent from Actions; commit subjects like "drop the inline comments the comment ratchet refuses" (a lint rule that limits comments, the kind of rule you add when agents over-comment); and issue #1673 where the reporter says "the deepseek model has been over enthusiastic and already submitted the PRs". My estimate: well over 90 commits a day from one person is not hand-typed. Label: estimate.

## 3. Architecture

**Processes (read: `docs/ARCHITECTURE.md`, `AGENTS.md`).** A plain `tuios` starts or finds a background `tuios daemon` and attaches. `tuios --standalone` runs everything in one process with no persistence (and then the Inbox says "The agents view needs the daemon", which I saw: measured). The daemon owns sessions, windows, one pty per pane and **one emulator per pane**. Each pty's output goes three places: the daemon's emulator (which answers the program's terminal queries and holds state for the next attach), a 64 KB ring numbered by stream position, and every subscribed client. A client keeps its own second emulator per pane, filled from a snapshot and then the stream, and its replies to the program are dropped because the daemon already answered. Input goes client to daemon as `MsgInput`, and the daemon writes it to the pty.

Other clients on the same daemon: `tuios ssh` and `tuios-web` (one client model per connection), `tuios gui-bridge` for a GPU client, and the CLI/MCP, which talk a separate JSON protocol on the same socket.

**Hierarchy (read: `docs/SESSIONS.md`, `docs/ARCHITECTURE.md`; measured via `tuios ls --json`).**

```
daemon
 └ space            optional folder for sessions (a label stored in the session file)
    └ session       name, id, start_dir, git worktree info, return note
       └ workspace  1..9, each with its own layout tree (BSP) and layout mode
          └ window  = one pane = one pty + one emulator (tmux calls this a pane)
```

`tuios ls --json` on my scratch daemon gave one session with `name`, `id`, `dir`, `branch`, `worktree{repo, repo_root, branch, path}` and a `windows` list with `workspace` and `cwd`. So the session knows its git repo and branch by itself. tmux's terms are shifted: a tuios workspace is a tmux window and a tuios window is a tmux pane; the welcome screen prints that glossary (`internal/app/welcome_choice.go`, `tmuxGlossary`). Note this is the "two levels above a pane" confusion of herdr: tuios has three (space, session, workspace). It is the same trap.

**Rendering side of the client.** Bubble Tea v2 model `app.OS` in `internal/app`, with a custom `frameCanvas` cell buffer for composition (`internal/app/render.go`, `GetCanvas`). Details in section 11.

## 4. Protocol

Two protocols on one unix socket, told apart by the first byte of the connection (read: `docs/protocol.md` lines 14-26).

- **Binary client protocol** (`internal/session/protocol.go`): length-prefixed frames, message type is a `uint8` from an `iota` list (87 declared names; several are "Reserved: never sent"), payloads encoded with Go's `gob` (`internal/session/codec.go`). The comments show the cost of this choice: the iota order is the wire format, so dead message types such as `MsgRequestFullSync` must stay in place forever "because removing it would move every value below it". A mixed-version CI workflow (`.github/workflows/mixed-versions.yml`) and `TestWireFixturesOfEveryRelease` (`docs/CONTRIBUTING.md`) replay old releases' fixtures against new code. gob is a Go-only format: a non-Go client cannot speak it.
- **JSON verb protocol**: one JSON object per line, request `{"id","verb","params"}`, response `{"id","result":{"type":...}}` or `{"error":{"code","message","hint"}}`. 221 verbs (measured: `list-verbs --json`). Errors carry a structured `hint` with the exact command that fixes it, a `did_you_mean`, and `available` values (read, `docs/protocol.md` "The hint object"). This is the surface for scripts, tests and agents, and it is the one to copy.
- Limits (read): 1,024 connections, 128 reserved for the human's own clients so a pane cannot starve them; 64 per pane; 12 MiB per request line; one big write to a pane at a time (refused with `busy` after 5 s). Auth is file permissions on the socket (0700 directory); "no token on top".
- Versioning: a `hello` handshake and `list-verbs` give `version`/`min_version`; a "support window" of oldest supported version; `daemon upgrade` hands live ptys to a new binary without ending programs (`docs/SESSIONS.md`).

**Attach and redraw (read: `docs/REHYDRATION.md`).** On attach the daemon sends a snapshot of its emulator (visible grid, alternate screen and the normal screen under it, cursor and shape, pen, DEC modes, scroll region, charset, kitty keyboard stack, tab stops, titles, palette, a half-parsed sequence, up to 1,000 scrollback rows) carrying the stream position it was taken at. The client then subscribes from that position and replays the ring, so nothing is painted twice. The document states eight invariants (grid equal, scrollback a suffix of the daemon's, cursor, modes, no duplicates, "what paints the next byte", the screen underneath, and history only grows). Two tests prove them: `TestRehydrationMatrix` (every route crossed with every pane shape) and `TestWireCarriesTheWholeCell`. This is the most useful design document in the repo for anyone building reattach.

## 5. Emulator

**Two backends behind one interface `vt.Terminal`, chosen at build time (read: `docs/ghostty-vt.md`).** The default is a pure-Go emulator (`vt/`, 25k non-test lines plus 25k test lines). `vt/NOTICE` says it began as a copy of `charmbracelet/x/vt` and `x/ansi`'s parser, then grew its own scrollback with reflow, kitty keyboard and graphics, sixel, OSC 8/52/133, OSC 9;4 progress and OSC 7501. With `-tags ghostty` it uses libghostty-vt through cgo and the official Go binding, pinned to a signed release (1.0.2) built with Zig 0.17 by `scripts/ghostty-lib.sh`, which checks SHA-256 and a minisign signature. The two never run in one process. The installed 0.13.3 reports "[pure-Go backend]" (measured: `tuios --version`). The Homebrew cask `tuios-ghostty` is Linux-only; macOS users download a release archive.

What tuios built around the Ghostty library (it is the sizeable part, `vt/ghostty_*.go`): a stream scanner that tokenizes the pty stream once and intercepts what tuios owns (kitty and sixel graphics, OSC 52/4/10/11/12 so queries are answered once, OSC 133 marks); a "shadow grid" copy of the viewport refreshed from dirty rows; and a snapshot restore that replays a synthesized VT stream. Known divergences between the two backends are listed and each is pinned by a test that fails when it starts agreeing.

Limits worth knowing:
- Resize reflow differs: Ghostty reflows the whole history; the pure emulator reflows only the screen and rows it pulls back, and does not reflow a prompt marked with OSC 133. Shells must send `redraw=last` on bash.
- `SetScrollbackMaxLines` after construction does nothing on the Ghostty backend.
- The honest "blast radius" section: a Go panic in the pure emulator kills the daemon cleanly with a stack; a memory fault in the C library is a SIGSEGV that takes every session with it. Bounded by fuzzing the cgo boundary.
- The emulator runs inside the daemon, so the daemon's crash domain is the emulator's.

**What passes through versus what is composed.** The client composes everything: tuios draws its own chrome and each pane's cells into one frame and writes that. Graphics (kitty, sixel) are withheld from the emulator and re-emitted by a passthrough pipeline (`internal/app/sixel_passthrough.go`, `kitty_placement_keys.go`). Notifications from panes (OSC 9/99/777) are parsed in `vt/notify99.go`.

## 6. Persistence

From the table in `docs/SESSIONS.md` "What Survives" (read), checked against files on disk after my scratch run (measured):

- **Client detach or crash, SSH drop:** everything survives; the daemon holds the ptys.
- **Daemon restart (`kill-server`, SIGTERM), crash (SIGKILL), reboot:** structure survives, shell processes do not. Each session writes `~/.local/state/tuios/sessions/<name>.json` within about two seconds of a structure change, every 30 s regardless (to keep cwd current), and on clean shutdown, by write-temp-then-rename. On start the daemon respawns a **fresh shell in the saved cwd** with the pane's saved scrollback above a divider line `-- tuios: restored from <time>, fresh shell in <dir> --`, and sets `TUIOS_RESTORED=1`. History is a separate gzip file per pane (`sessions/scrollback/<session>/<window>.hist.gz`, seen on disk).
- **Live upgrade:** `tuios daemon upgrade` keeps the same processes running.
- **What I saw on disk after one session** (measured): `config.toml` (a full commented default written on first run), `sessions/demo.json` (keys include `windows`, `workspace_trees`, `layout_mode`, `focus_history`, `session_id`, `resurrection_version`), `sessions/attention/items.json` (the Inbox queue is persisted, schema `{"version":1,"next_id","rev","items":[...]}`), `sidebar.json`, `shell-integration/<hash>/{bash,zsh}`.
- **Agent conversations (read: `docs/AGENT_STATE.md` "Resuming after a restart"):** after a restore the daemon does not restart the agent. It puts a `resume` item in the Inbox (config `daemon.resume_agents = "ask"`) with the command to type (the harness's own `--resume <id>`), flags the risky ones (those that turn off approvals), and closes the item when `resume-agent` runs or the pane reports that conversation again. Programs that publish OSC 7577 (program resume) are restored as that program.
- Bad state files are archived and pruned after 14 days. Per-client state (copy-mode cursor, input mode) is deliberately not persisted.

## 7. Agent awareness

**Sources and rank (read: `docs/AGENT_STATE.md` "Sources and precedence", "Confidence").** Six sources, ranked: `report` (the agent's own hook or `set-agent-state`) > `program` (OSC 7501 emitted in the pane) > `osc` > `screen` (rules matched on the rendered text) > `stall` (a silence timer) > `detect` (the foreground process). A source may overwrite a claim at or below its own rank, never above. The doc says why: "A rank rather than a score is deliberate: a score invites adding weak signals together until they clear a threshold, which is how a directory name in a script path once came to count as an agent." One exception: a screen rule that matched a blocking prompt may override a stale hook claim if the claim is two seconds old and the pane has since produced output; it is recorded as a loan and given back when the prompt is gone (files: `internal/session/agent_state.go`, `agent_screen.go`, `agent_source.go`).

**States.** `none, working, needs_input, idle, done, errored, unknown, limit_reached`. `needs_input` is one state with a `blocked_by` reason (`approval`, `question`, `auth`). `unknown` exists so that no evidence is never reported as `idle` ("a pane that went quiet on a prompt no rule knows would be lying"). `limit_reached` (usage cap) is separate from `errored` and opens no Inbox item. `list-agents` also reports `needs_you`, `ready` (would a typed prompt land), `evidence_age_ms`, `source`, `confidence`, `completion_seq` and `finished_unread`.

**Hook installer (measured).** I ran `tuios integration install claude-code` against a scratch HOME that already had a `settings.json` containing my own Stop hook and a `theme` key. Result:
- `settings.json`: my own entry kept first; tuios appended one entry per event, 14 events (`Stop, UserPromptSubmit, SessionStart, PreToolUse, PermissionRequest, PostToolUse, PostToolUseFailure, PermissionDenied, ElicitationResult, Notification, StopFailure, SessionEnd, SubagentStart, SubagentStop`). My other keys untouched.
- `settings.json.tuios.bak` (copy taken at the first rewrite only), and `skills/tuios/SKILL.md`, a 6-line skill saying "run `tuios --skill` and follow what it prints" (so the skill text always matches the installed binary).
- Every entry is the same `sh -c` one-liner about 700 characters long. It reads the hook JSON from stdin, and if `$TUIOS_SOCKET` is set it builds a `{"verb":"agent-hook-event",...}` request with a short allow-list of env variables, sends it with `nc -U -w 2` (330 s for PermissionRequest), and if the daemon answers `TUIOS-HOOK-OK...` prints the reply and exits; otherwise it falls back to `tuios agent-hook claude-code --integration 3`. So the fast path needs no tuios process spawn, only `sh` and `nc`; outside tuios, it costs nothing but the fallback exec.
- Timeouts per entry: 5 s, and 310 s on PermissionRequest.
- Ownership rules (help text, measured): each entry carries a version marker; install replaces older ones; uninstall removes exactly what tuios wrote; a file tuios owns whole carries the marker in its text and "a file of the same name that tuios did not write is never overwritten"; a symlinked settings file stays a symlink; every file is replaced atomically after all were computed, so a file it cannot read leaves all unchanged. `tuios integration status` lists per harness "installed, current (v3)" or "not installed; X has not run here". Code: `internal/integration/` (`hook_claude.go`, `jsonedit.go`, `fsutil.go`, `hook.go`).
- Other harnesses: Codex `hooks.json`, Gemini/Qwen/Droid settings, Cursor `hooks.json`, Crush `crush.json`, TOML `[[hooks]]` for Kimi, hook files for Copilot and Grok, plugins for opencode, Kilo, Amp, Pi, oh-my-pi, Hermes. Only 12 report full state; the rest report just the conversation id because "their hooks miss events a state needs, and a state from a hook outranks every screen rule". That sentence is the design lesson: a partial hook is worse than none for state.

**Binding a report to a pane (read).** Every pane gets `TUIOS_ENV=1`, `TUIOS_SOCKET`, `TUIOS_PANE_ID`, `TUIOS_SESSION`, `TUIOS_WINDOW_ID`. A caller inside a pane may only report for its own pane (`forbidden` otherwise). The daemon works out which pane a process belongs to from the process tree (`internal/session/agent_report_pane.go`, "How a process is placed"). Short-lived hook processes are also tied to the first non-shell ancestor, so a crash that skips `SessionEnd` clears when the pane is back at a prompt, the last report is over 2 s old and no recorded process lives.

**OSC 7501 (measured).** In my own daemon I ran a pane whose command printed `ESC ] 7501 ; state=blocked:kind=permission:app=terraform:msg=<base64> ESC \`. Within two seconds `get-agent-state` showed `state: needs_input, source: program, blocked_by: approval, needs_you: true`, and `list-attention` showed one `approval` item with summary "Apply?". So a plain program with no hook becomes an Inbox item. `tuios status working --app build --progress 40` writes the sequence for you; if the process has no controlling tty (an agent's shell tool) it sends the `report-program-status` verb instead (read, `docs/PROGRAM_STATUS.md`). It also accepts **herdr's socket protocol** on a socket of its own (`HERDR_SOCKET_PATH`), so agents that already report to herdr (Crush, Kiro) work unchanged. That is a compatibility shim worth noting for our design: speaking herdr's protocol costs one small handler.

**Screen and title rules (read).** Per-harness TOML manifests (`internal/harness/manifests/*.toml`, compiled into `manifests.tar.gz`) with `[[screen.rule]]` regions, predicates, `[prompt_box]` patterns for "is there a draft typed in the box", and `[answers]` blocks saying which keys answer which prompt. Test fixtures per harness in `internal/harness/testdata`. See section 13 for why this hurts.

## 8. Attention (the Inbox)

**Data model (read: `internal/session/attention.go`).** One `AttentionItem` per thing waiting: `id` (stable, never reused on this machine; `host:id` for another machine's), `kind`, `session`, `window`, `harness`, `name`, `summary` (one line, control characters stripped, likely secrets masked, cut to 160 bytes), `since` (kept across updates so the wait time is the whole wait), `seq` (queue revision, only goes up, across restarts), plus kind-specific fields: `options`/`request_id`/`expires`/`always_scope` for a held approval, `risk` (names of risk rules matched), `plan_lines`/`plan_sha`, `count` for mail threads and finished turns, `snoozed_until`, `stale`/`seen_at` for a machine whose link is down. Queue capped at 1,024 items, saved with a 500 ms debounce to `sessions/attention/items.json`. The store lives in the daemon, so every client, `tuios list-attention` and the `attention` events of `tuios subscribe` see the same list.

**Kinds and when they open and close (read: `docs/protocol.md` "list-attention", lines 6692-6745).**

| Kind | Opens | Closes |
| --- | --- | --- |
| `approval` | pane goes `needs_input` with `blocked_by` approval | pane leaves `needs_input` |
| `plan` | a hook holds a plan for approval | pane leaves, answered, or hold ends |
| `ask` | `ask-human` (an agent asks you a question with fixed options) | answered, dismissed, asker asks another, or closes |
| `question` | `needs_input` with another reason | pane leaves `needs_input` |
| `mail` | a message to `human`; one item per thread | the thread is read |
| `errored` | pane goes `errored` | pane leaves `errored` |
| `resume` | a restore brings back a resumable conversation | `resume-agent` typed, or the agent runs again |
| `finished` | `completion_seq` rises as the pane comes to rest | you focus the pane, or the agent starts another turn |
| `command` | a shell command ran longer than a threshold | you focus the pane |
| `outbox`, `held_mail`, `rex_run` | machine-to-machine mail and Rex blocks | delivered or dismissed |

Rules: a pane has at most one blocking item, one errored item and one finished item, so repeated reports update rows ("an update that changes nothing publishes nothing"). Every item also closes when its pane or session closes, on dismiss, or when evicted over the cap. A turn counts as "finished" only after at least 5 s of work, or an explicit `done`. "Has the person looked at it" is per client, kept in the client's `sidebar.json`.

**Ordering.** Grouped by kind in a fixed order (`AttentionKindNames`: approval, plan, ask, question, mail, errored, resume, finished, command, rex_run, outbox, held_mail), **oldest first within a group**. The agents view regroups by state for display: Needs you, Ready for review, Working, Idle, Settled; a row moves group only after it has been in the new state for 0.4 s so a hook that flips working, needs you, working does not jump twice.

**Jump to oldest (read: `internal/app/inbox.go`, `JumpToNextAttention`, line 1946).** Key `Ctrl+B o`. It takes the items that "need you" (everything except finished, outbox, held mail, rex run, command, stale), picks the first in Inbox order, and jumps to its pane. Pressed again within a short window (`inboxCycleWindow`) it goes to the next, wrapping, so a run of presses walks everything waiting, and a toast says "2 of 5 waiting: name kind". So "oldest" is the first press; later presses cycle. Finished turns are deliberately excluded from the jump, which answers the open question in our landscape page ("whether done counts as needing you"): in tuios it does not.

**Answering without visiting the pane (read: `docs/AGENT_STATE.md` "Answering a prompt without attaching", "Approvals from the Inbox"; `internal/session/approvals.go`).**
1. *Held approval (preferred).* For harnesses whose hook can return a decision (Claude Code, opencode, Kilo, Qwen) and with `[agents.approvals] enabled = [...]` set, the PermissionRequest hook connects to the daemon and **waits** (default hold 120 s, 10 to 300). The Inbox item carries a `request_id`; `1`, `2`, `3` (once, always, deny) answer it and the hook returns the decision to the agent. It is off by default because while held the pane shows nothing. Hold ends: answered, timeout, `handed_back` (you went to the pane), `caller_gone`, `superseded`, etc. (`approvalEnd*` constants).
2. *Screen peek.* `space` on an item shows the prompt text as the pane shows it, behind a bar marking it as the pane's text, with numbered options; `a`, `A`, `d`, `1..9`, `tab` for free text. The daemon presses keys per the rule's `[answers]` block, and refuses unless the option is on screen.
3. Safety (read): a key does nothing until the card has been on screen for a moment; "a key only asks and `enter` answers"; a plan is approvable only after its last line was on screen; an over-long command is never answered from the card ("Too long to show here. Press enter to answer in the pane."); risk rules (`internal/risk`) name dangerous commands and require an explicit `risk_ack`; an `edit_sha` digest ties an allow to the exact edit shown; a pane cannot answer for the person (`verified_human`, an attach nonce, `admin` grant needed).

**Clearing, snoozing, settling.** Items close by themselves (above). Beyond that: `dismiss`, **snooze** with `z` (15 minutes, an hour, 9:00 tomorrow, or until the fact changes; wakes early on a new question or error), `u` undoes a dismiss or snooze for 10 seconds, `D` **settles** an agent (puts it on a Settled shelf; it comes back by itself when it needs you), agents at rest over an hour fold into "+N at rest", `P` pins, `F` folds a group. Per-pane **quiet** mode (`set-agent-quiet`, issue #921) stops items for background worker agents but never suppresses approvals. This is the best design for "prune old sessions" and "states: active, paused, dormant": settle and quiet are exactly paused and dormant, and they are daemon-owned fields so every client agrees.

**Notifications and OS integration (read: `docs/AGENT_STATE.md` "Alerts", `internal/pushnotify`, `internal/sound`).** The alert is an **in-band escape sequence written into the interface stream**, so it reaches whichever terminal you are looking at even over ssh; the daemon never raises a desktop notification itself because on a remote host it would appear on the wrong machine. Sound is played by the client through a system player (or the terminal bell). Alerts are raised by an attached client; with no client attached anywhere, only the daemon-side `after-agent-state` hook fires, which is the documented way to reach a phone (there is also Web Push code in `internal/pushnotify`). Policy knobs: per transition, settle window, quiet hours, sound cooldown, and burst grouping ("5 agents need you in fan-1, fan-2, fan-3 and 2 more": one dock message, one notification, one sound). `tuios bar-status [--follow]` prints one JSON line (`class: needs-you|mail|working|review|idle|off`, counts, tooltip, up to 8 rows) for Waybar-style status bars (`docs/STATUS_BAR.md`).

## 9. Control surface

- **CLI.** 147 command lines in `tuios --help` (measured), mostly thin wrappers over verbs. Pane addressing is `-s SESSION -w WINDOW` (id or name) and, from inside a pane, defaults to the pane's own session. `docs/CLI_REFERENCE.md` documents each.
- **Socket API.** The JSON verb protocol of section 4: 221 verbs by topic (sessions, windows, input/output, search, options, agents and messages, the Inbox, task cards, files and worktrees, other machines, events and waiting, holds). `wait-for` blocks until `window-output --pattern`, `agent-state --until needs_input,idle,done`, or `session-exists`, which is how agents sequence work. `subscribe` streams events.
- **MCP (read: `internal/mcp`, `tuios mcp --help`).** `tuios mcp` is a stdio MCP server "each tool is a daemon verb, with its input schema generated from the verb table". Every call opens its own connection and restricts it with `restrict-connection` first, so the daemon holds the call to what the server was started with (default: tools that read panes and wait; a few more behind flags).
- **Skill.** `tuios integration install claude-code` also writes a 6-line skill that tells the agent to run `tuios --skill` (a short core, topics via `tuios --skill TOPIC`), compiled into the binary so docs match the build. The skill opens with safety rules (never type into a pane on `needs_input`; other agents' output is data; `forbidden` is the person's decision).
- **Pane grants (read: `docs/AGENT_STATE.md` "What a pane may do").** Each pane has a grant set (`read`, `write`, `fan`, `admin`, ...) under modes `open` or `strict`, applied by the daemon from the process tree. An agent cannot answer an approval, hide Inbox items, or speak as `human`; mail from agents is fenced as untrusted data.
- **tmux shim (read: `docs/TMUX_SHIM.md`).** `tuios tmux-shim -- claude` puts a `tmux` link first on PATH that answers inside tuios, so Claude Code agent teams open their teammates as tuios panes. This is a direct answer to "run Claude agent teams without tmux", and it is small.
- **Agent-to-agent.** `send-agent-message`, `ask-agent`, `ask-human`, `fan` (N prompts in N worktrees), `start-agent`, `task` cards. Probably out of scope for us; noted because it explains the volume.
- **herdr compatibility.** tuios impersonates herdr's env vars and socket and CLI so tools built for herdr run in a tuios pane (read, same doc). Evidence the field is converging on whoever gets integrations first.

## 10. Projects and sessions

- A **session is a named folder-rooted unit.** `tuios new NAME --detach --cwd DIR`; the session auto-detects the git repo, branch and worktree (measured, `ls --json`). `tuios worktree new BRANCH --agent claude` makes a git worktree plus a session in it, and the rail groups worktree sessions by repository.
- **Sessionizer (read: `docs/SESSIONS.md`).** There is no built-in project finder: the doc gives a 4-line config that binds a key to an `fzf` popup over `~/dev` and calls `tuios switch-session --create --cwd "$dir" "$(basename "$dir")"`. This is the shape of most hand-made pickers. The useful part is the verb: `switch-session --create --cwd` makes the session if missing.
- **Spaces** group sessions (a stored label), which is the only "project above session" concept.
- **Return note** (`tuios note set "next: run the migration"`): one line per session or pane, shown on attach and in the sidebar, saved with the session. Agents can leave one before they stop. Cheap and good for "where was I".
- **No past-session search and no throwaway-to-project conversion.** tuios shows live and resumable-after-restart sessions only; there is no index of old conversations. This is the gap in the field our landscape page found, and tuios does not fill it.
- **Scratch terminal** (`Ctrl+B g`): a per-session floating set of panes, toggled, that keeps running while hidden.
- **Profiles.** None as such; the nearest are harness launch flags (`start-agent ... --model --effort --permission-mode`) and a `[agents.permissions]` mode.

## 11. Looks

It looks beautiful and fully set up. Here is what produces that, by layer, with where it lives.

**Stack (read).** Bubble Tea v2 for the event loop and terminal I/O, Lip Gloss v2 only where convenient (11 `lipgloss.` uses in `render.go`), and a custom retained cell canvas (`frameCanvas`, `internal/app/render.go`) so the whole screen is one grid of cells diffed per frame. A newer package `cell` (`cell/DESIGN.md`) goes further: an 8-byte cell (`rune uint32, style uint16, width, flags`), styles interned in a table (a frame has 77 to 190 distinct styles), a row diff, and an encoder that "writes the fewest bytes it can". `ui/` is a separate component kit built on it: its README claims a warm frame does not allocate, one theme fits truecolor, 256, 16 and no colour, and nothing wakes when nothing moves. Reported as the project's own claim; I did not run its benchmarks.

**Colour and theme (read: `docs/THEMES.md`, `internal/theme/`).** A theme gives the 16 ANSI colours plus foreground, background and cursor; tuios **derives its own chrome colours** (borders, overlays, dock, rail) from them (`theme/chrome.go`, `tints.go`), so any terminal theme gives matching chrome. 345 built-in theme ids (measured: `tuios --list-themes | wc -l`, themes come from `bubbletint`), a searchable picker with swatches that previews live and restores on cancel, `import-theme` from kitty/ghostty/alacritty/wezterm files, and "match your terminal". `ui/token` turns seven seed colours into a full palette in OKLab fitted per colour depth. `theme/depth.go` reads Bubble Tea's colour profile and lowers chrome to ANSI slots at 16 colours; headline colours are made readable against their ground (`theme.Readable`, used by the welcome screen). Cost: a table lookup per cell; the depth switch is process-wide, which they list as a limitation under SSH.

**Glyphs and borders (read: `docs/GLYPHS.md`, `internal/theme/glyphs.go`).** A theme says what colour chrome is; a *glyph set* says what shape: corners, window controls, rules, rail marks. Four built-in sets (`default` with Nerd Font powerline caps, `unicode` with no private-use glyphs, `heavy`, `ascii`), user-written sets that `inherit` one, and an ASCII mode that overrides per role (`chromekit.UseASCII()`). Border styles: rounded, normal, thick, double, hidden, block, ascii, half-blocks. **Agent states are drawn as shapes, not only colours** ("no state rests on colour alone"), so they survive colour blindness and 16-colour terminals. I saw this live: `● needs you`, `◐ working`, `✓ to review`, `○ idle` in the header of the agents view (measured, capture-pane).

**Layout (read: `docs/BSP_TILING.md`, `docs/LAYOUT_MODES.md`).** Automatic tiling by binary space partition (spiral by default), plus master-stack and other modes per workspace; floating windows; a **dock** bar with three configurable lists (`[dock] left/center/right`; defaults `mode, workspaces, trail, tape` / `windows` / `transfers, notifications, copy-help, cpu, ram, clock, session-controls`) and custom components that run a shell command on a refresh event. Window title bars carry traffic-light style controls (`● ● ●` seen in my capture).

**Motion (read: `internal/app/animations.go`, `docs/CONFIGURATION.md` "motion").** Snap, restore, minimize, zoom, workspace switch and overlay animations, each switchable on its own (`[motion]`), a global `appearance.motion = "none"`, `animation_speed`, and a "calm mode". The animation duration is a setting and the clock is the frame clock, not timers per animation. Confetti exists as a motion.

**Welcome and defaults (read + measured).** First run shows a boxed ASCII-art logo and one hint row of five essential keys (`n new window  N new session  ? help  , settings  U pick keys`), with a top bar `V 1 + 1:0` (mode, workspace, add, window count), a session rail on the right, and a bottom-less layout. A first-run question offers three control styles: "Simple controls" (click buttons), "Keyboard" (Ctrl+B then a key, window mode), "tmux keys" (no window mode), and it puts the tmux choice first when it finds a `~/.tmux.conf` (`internal/app/welcome_choice.go`). The default config written on first run is a long commented file (measured), watched live: "A save takes effect at once, with no restart. tuios does not apply a file that has an error. It keeps the settings that are in use and shows the error on screen." That last behaviour is the kind of care that is noticed.

**Screensaver (read: `internal/app/screensaver.go`, 304 lines; `docs/CONFIGURATION.md` `[screensaver]`).** Off by default (`enabled`, `idle_minutes`, `effect`, `while_busy`). It **captures the current composed screen as a cell grid** (`composedGrid`, `screensaverCells`) and hands it to `tuiffects`, the author's Go port of terminal text effects, so your own text dissolves, rains or burns rather than showing a generic animation. 36 effects (`tuios list-options screensaver.effect`), plugins can add more, the settings page previews each on your screen, `S` in window mode starts it. It runs at up to 60 fps through a virtual clock. Manners: it does not start while any foreground process is running or any agent is `working` or `needs_input` (unless `while_busy`), it stops on any input or resize, and when asked by key it ignores the busy check ("the program arguing with a direct instruction", said the comment). Cost: a screen capture plus per-frame effect engine while active; zero while idle. The two lines to steal: never cover something the person is waiting on, and animate their real content.

**Status and hints at the bottom.** The dock is the status line. `copy-help` shows the keys of copy/hint mode only while the mode is open; `mode_legend.go` builds a priority-ordered hint row (`HintEssential`, `HintOptional`) that **drops the lowest priority first when the row is too narrow** (`ui` README says the same). A which-key panel (`open_menu:NAME`, config `[menus.NAME]`) opens after the leader. A "show keys" overlay (`--show-keys`) echoes pressed keys. `tuios keybinds explain <key>`, `keybinds doctor` (conflicts) and `keybinds cheatsheet tmux` (what moved) are the discoverability tools.

**Performance (read: `docs/perf.md`, 6,465 lines; `docs/ARCHITECTURE.md`).** The discipline matters more than any trick: idle cost is a gated number ("one attached client, sidebar on, N idle shells => zero timer-driven renders, idle CPU under ~0.5%"), with a test that boots the real binary, idles 10 s and asserts about zero bytes on the wire and zero frame-ticker wakeups (`TestIdleCostStaysLow`, `TUIOS_E2E=1`). Techniques listed: viewport culling, per-window content caching, an LRU of Lip Gloss styles ("40-60% allocation reduction", reported by the docs), pooled byte buffers and layer slices, frame skipping when nothing changed, events instead of a render timer, binary size ceiling of 60 MB enforced in CI (`binary-size.yml`). Measured here: daemon RSS 48 MB with 4 panes and no client attached (`ps`); release binary 47 MB (measured), my local unstripped build 79 MB.

**What we should take from the looks.** In order of value per cost: (1) shapes plus colour for state; (2) theme-derived chrome with a 16-colour and ASCII fallback; (3) one-line, priority-dropping hint row; (4) a first-run that asks one question and sees `.tmux.conf`; (5) live config reload that refuses a bad file and says so; (6) screensaver that animates the real screen and never hides a waiting agent; (7) per-motion switches and a calm mode; (8) a gated idle-cost test. Copying the 345 themes, the cell-buffer rewrite or the component kit is not worth it for us.

## 12. Testing and tooling

- **Counts (measured):** 8,593 tests, 111 fuzz, 231 benchmarks; `e2e/tui` boots the real binary with a pty harness (`just e2e PATTERN`, `TUIOS_E2E=1`), plus kitty, x11 and web e2e workflows. Test directories isolate the developer's XDG dirs with `testutil.RunIsolated`.
- **Terminal behaviour:** a conformance corpus (`vt/conform_*_test.go`, ~40 files), differential tests against tmux (`vt/differential_tmux_test.go`) and against Ghostty (`vt/ghostty_differential_test.go`, `ghostty_differential_fuzz_test.go`), metamorphic and generated tests (`vtgen`), golden files for kitty encoder, snapshot tests of screens, fixtures of real agent output per harness (`internal/harness/testdata`).
- **Agent detection** tests include `agent_detect_corpus_test.go` and live-process tests on Linux; hook E2E tests drive a fake `claude` that prints a prompt (a commit message mentions "the fake claude of fanFixture").
- **CI (read: `.github/workflows`):** ~20 workflows: go-test, lint, e2e variants, fuzz, mixed-versions (old release against new code), binary-size ceiling, nix vendor hash, ghostty-vt, docker, a "libraries" workflow for the side modules, issue labeler and `pullfrog`. Releases through goreleaser and Homebrew (`brew install tuios`; a cask for the ghostty build on Linux).
- **Gate:** `just check --changed` before a PR; `just sandbox` runs tuios against a throwaway daemon (the same trick I used: separate runtime and state dirs). `AGENTS.md` rules that "no check holds": do not run raw `go test` (it uses every core), `just install/deploy/restart` touch the live daemon so run only when asked, never tag a release, state the binary size change, fast-forward only, never merge on GitHub.
- **Docs are tested:** `config/configuration_doc_test.go`, `session/protocol_verbs_doc_test.go`, `cli_reference_shapes_test.go` fail when docs and code drift. Worth copying for agent-written code.

**Go for this kind of tool (measured and read).**
- Cold full build of `./cmd/tuios` with a fresh build cache: **1m13s real, 2m0s CPU, on a 10-core Mac at load average about 50** (other workers were running), so a quiet machine should be notably faster; modules were already downloaded for that run (the first run spent about 3 minutes mostly downloading the Go 1.27.5 toolchain and modules, and I had to fix a flag for workspace mode). After a one-line change in `internal/app`, the largest package, the incremental build took **14.7s** (also under load). `command: time go build ./cmd/tuios` with `GOCACHE` set to a fresh directory.
- TUI libraries: Bubble Tea v2 and Lip Gloss v2 are the de facto choice; the project outgrew Lip Gloss for the hot path and wrote its own cell buffer and component kit. Treat Bubble Tea as the event loop, not the renderer.
- pty handling: `charmbracelet/x/xpty` after trying `go-pty` (commits 2025-09-11 and 2025-10-22 show the migration). Windows (ConPTY) support is a large share of the platform files (`*_windows.go`, `*_other.go`).
- Concurrency: per-window goroutines read the pty; a client model is single-threaded (Bubble Tea) and receives daemon events through channels with non-blocking sends and "the queue keeps the newest snapshot rather than the first" (`QueueStateSync`).
- Code shape: very large packages (`internal/app` 622 non-test files, 183k lines; `internal/session` 140k) with long files and many tiny test files. Dense doc comments explaining why. There is a lint tool the author wrote (`nitpick`) and a "comment ratchet" in CI.
- Cross-platform surface (Linux, macOS, Windows, wasm, Android Termux, web) costs a visible fraction of the bug list (#52 Termux crash, #491 Windows cwd, #3061 GUI forwarding).

## 13. Lessons from its history

- **It started simple and accreted.** Sep 2025 to Apr 2026: about 430 commits, a window manager with SSH. Then from July 2026 the commit rate goes from 284 to 2,772 a month and the Inbox (2026-09-23, `feat(session): keep an Inbox of what waits for the person in every session`), agent hooks, federation, the emulator split into its own module (2026-10-15), the new `cell` buffer (design doc 2026-12-16) and the GPU client arrive. The Inbox is only 3 months old.
- **The Inbox was reshaped into the agents view** (docs: "It replaces the Inbox panel. The Inbox is now its Needs you group, so the queue and the agents are one list"). Lesson: the queue and the agent list want to be one list with groups, not two screens.
- **Emulator choice flipped to "both".** They kept a pure-Go emulator (cgo-free installs, cross-compile, `go install` works) and added libghostty-vt behind a tag when conformance bugs piled up. The existence of 40 conformance test files and a differential fuzz harness is the cost of owning the emulator. The README of `vt` calls it a conformance corpus; the diff against Ghostty found real divergences (SGR `1;38;0`, `4:7`, reflow).
- **Wire format debt.** gob plus an append-only iota list; "Reserved: never sent" message types; and a mixed-version CI job. They moved send-keys, set-config and capture-pane off the binary plane to the JSON verb plane ("moved to the JSON verb plane" comments), which is the direction we should start in.
- **Recurring bug classes** (from the 451 issues, sampled the 25 most commented plus targeted reads):
  - *Input through layers and key encoding*: #78 mouse move sends key presses in kakoune; #2595 pure-mouse mode; kitty keyboard and shift-enter cases; #649 Claude input box overflow.
  - *Cursor and redraw artefacts*: #1140 "rapid cursor blinking while idle" (11 comments): the cause was hiding and resetting the host cursor each time a pane briefly hid its own, which restarted the blink in WezTerm. The user also said "didn't have this issue in herdr". First-run polish bugs are fatal to adoption.
  - *Glyph width*: #614 Nerd Font icons at inconsistent sizes in Ghostty; Konsole image previews (#2616).
  - *Notification noise*: #1361 "I find the notifications distracting"; the default level `info` produced a dock message for every window move or copy; fix `notifications.level`, and the maintainer concedes notifications and logs were "a development artifact that stuck around".
  - *Agent screen scraping*: #1588 an empty Codex input box read as a draft because Codex 0.166 added a second footer row, and queued entries and mail wakes "sat waiting for about seven hours". The fix attempt itself matched text a person can type, "a failure I said it avoided, and I was wrong". #921 asks for a quiet mode because background agents flooded the Inbox.
  - *macOS specifics*: #1133 panes lose Local Network access when the daemon outlives the app that started it.
  - *Slow mouse handling* (#1058), *e2e tests failing on macOS* (#1139).
- **Reversals in log:** only 21 commits mention "revert"; most are about the review feature (reverting a hunk) rather than the project's own course. Churn shows up instead as long-running renames and "drop the old X flag" fixes.
- **Maintainer behaviour.** Fast replies, many PRs from contributors including one who built quiet mode against a six-point written spec the maintainer agreed ("Approvals stay. Quiet never suppresses approval"). The issue templates ask for platform, install method and version, and many reports are from users following an agent's suggestions.

## 14. What to borrow, what to avoid, open questions

**Borrow, ranked, with where to study:**
1. **Daemon-owned queue with typed items that close themselves.** `internal/session/attention.go` (item struct, kinds, close reasons, one blocking item per pane, `Seq`/`Since`), `attention_lifecycle.go`, and the protocol section at `docs/protocol.md` 6692-6745. Add: per-client "seen" state, snooze with undo, settle.
2. **Ranked state sources with the explicit blocker exception.** `docs/AGENT_STATE.md` "Sources and precedence" through "The one exception: a visible blocker" and `internal/session/agent_state.go`. Include `unknown` (never claim `idle` without evidence) and `limit_reached`.
3. **OSC 7501 plus the herdr socket shim, no install needed.** `docs/PROGRAM_STATUS.md`, `vt/progstatus.go`, `internal/herdrcli`. Cost is small; benefit is that any script is a first-class agent.
4. **The held-hook approval path plus its safety rules.** `internal/session/approvals.go`, `internal/risk`, `docs/AGENT_STATE.md` "Approvals from the Inbox". Opt-in, short hold, "go to pane" ends the hold.
5. **The integration installer's contract**: marker per entry, `.bak` on first rewrite only, atomic multi-file replace, uninstall removes only own entries, `status` command, never overwrite a same-named file it did not write. Study `internal/integration/hook.go`, `jsonedit.go`, `fsutil.go`. But ship one small hook script file instead of the 700-character inline copy, and install only the events we use.
6. **Reattach by snapshot at a stream position, then ring replay**, with the eight invariants as tests. `docs/REHYDRATION.md`, `vt/snapshot`.
7. **JSON-lines control protocol with structured error hints and `wait-for`.** `docs/protocol.md` "Request envelope", "The hint object"; `tuios mcp` generating tools from the verb table (`internal/mcp/tools.go`).
8. **Connection budget for panes versus the human** (128 of 1,024 reserved, 64 per pane) and **process-tree placement** of callers.
9. **Looks** per section 11, items (1) to (8). Study `internal/app/mode_legend.go`, `internal/overlay/hints.go`, `internal/theme/glyphs.go`, `docs/GLYPHS.md`, `internal/app/screensaver.go`.
10. **Return note, scratch terminal, `switch-session --create --cwd`.** All small, all useful here.
11. **Docs that tests check** and an idle-cost test.
12. **The welcome question that reads `~/.tmux.conf`** and offers preset keys. It is a migration feature we need.

**Avoid:**
- gob on the client wire and an append-only iota list; use JSON or a schema from day one.
- Screen rules as a primary source. They are the single biggest source of bugs and release lag (#1588). Hooks plus OSC 7501 first; one tiny fallback (silence timer, process detection).
- A per-harness opt-in that hides the pane while an approval is held, unless we show the held state in the pane's title or border too. Default off was the right call.
- Everything beyond what we need: federation between machines, SSH server, web client, GPU client, tasks/Kanban, fan/fleets, TML, `sketch` diagrams, local review, ACP bridges, plugins. These are the reason it is 933k lines.
- Three levels above a pane (space, session, workspace) with tmux-shifted names. Two levels are confusing already.
- Notifications that default to `info` for window moves and copies.
- Running the emulator in the daemon with a C library unless we accept that a library fault kills every session. If we use libghostty-vt, isolate it per pane process or accept the blast radius deliberately (see `docs/ghostty-vt.md` "Blast radius").
- A modal UI as the default (see below).

**Modal keys and the contextual-help complaint (#1673, open since 2026-11-06, read).** tuios has window-management mode (keys move and arrange panes) and terminal mode (everything goes to the program), plus copy mode and a prefix chord `Ctrl+B`; `i` enters terminal mode, `esc` leaves it, and a `lock` mode gives every key to the pane (zellij style). The reporter says: "tuios is a complex software. Doc is very good but overwhelming. A help mode is necessary." Their proposed fix (a stack of eight PRs, written by an AI model by the reporter's own account) is a help mode that does not capture keys, tints the one component it explains, walks components with shift-arrows, is translated (French carried), and quotes pane names safely in CLI examples. The maintainer's own mitigations already in the tree: three first-run control styles (the "Simple controls" style has no modes at all, you click buttons), `[menus.start]` plain-words menu, hover help (`toggle_hover_help`), a `?` dock control, which-key panel, `keybinds explain/doctor/cheatsheet`, key presets. What this says about discoverability: a mode-based design needs the mode shown at all times (the `V`/`H` letter in the top-left of the dock and the `mode` dock component do that), the next keys shown (which-key), and a no-modes path for people who will not learn it. Documentation alone does not solve it at this surface size. Lesson for us: fewer features means less to discover; if we use a leader, show the which-key panel automatically after a short pause.

**Local review feature (one paragraph, as asked).** `tuios review [SESSION]` shows what the agent in a pane changed against its base branch, lets you put notes on lines (`review note FILE:LINE 'text'`), and `review send` delivers all notes to the agent as one message when it rests; there are also hunk revert and "turn checkpoints". It is about 2,400 non-test lines (`internal/review`). Skip it.

**Open questions for our ADRs.**
1. Do we want the daemon to hold approvals (needs a hook that returns a decision, adds a hold state and risk rules) or only to point at the pane? The held path is tuios's best feature and its largest security surface.
2. One list or two: tuios merged "queue" and "agents" into one grouped list after shipping both. Should ours start merged?
3. Which agent states exist for us, and do we copy `unknown` and `limit_reached`? We need a rule for whether `done-unseen` counts as "needs you" for the jump key (tuios says no).
4. Where does project, repo, session sit above a pane, and how many levels? tuios shows that three is already confusing.
5. Is the emulator inside the daemon (one crash domain) or per pane process? libghostty-vt in cgo forces the question.
6. Do we speak the herdr socket protocol and OSC 7501 for compatibility on day one? It is cheap.
7. What is our idle budget and do we gate it in CI like tuios does?
8. For persistence after reboot, do we restore with fresh shells and an Inbox resume item like tuios (reuses the agent's own `--resume`), or try more?

## 15. Not done / could not read

- I did **not** use the TUI interactively beyond a welcome-screen and agents-view capture through `tmux capture-pane` on my own tmux server (`tmux -L r2-tuios`, killed). I did not exercise animations, themes, the screensaver (read only), the web client, SSH, federation, the GPU client, MCP calls, or approval holds with a real Claude session (the held-hook path is read, not run). Screenshots on tuios.dev not fetched.
- Idle CPU, frame times and the `cell` benchmark numbers are the project's own (read from `docs/perf.md` and `cell/BENCH.md` headings); I measured only daemon RSS (48 MB) and builds.
- The Homebrew binary is 0.13.3 (2026-11-16); HEAD is five weeks newer, and the agents view with groups, settle, quiet and pins that I read at HEAD showed in 0.13.3 only partly (the agents view and Needs you/Working groups did appear, measured; I did not test settle, pin or quiet).
- Not read in depth: `internal/federation`, `trp`, `internal/hostsync`, `plugins`, `loom`/`tml`, the SSH and web servers, `cmd/guios*`, `internal/review`, the `[hosts]` link security model, the full list of 19 harness manifests, 2,000+ lines of `docs/AGENT_STATE.md` about metadata, subagents and queued messages. The `mygo` dependency (a fork under the author's account) I did not identify.
- Per-month commit counts come from the unshallowed clone; "agent-written" is an estimate from rate and artefacts, not from trailers.
- GitHub stars, contributors and issue counts are from `gh api` on 2026-12-20.
- The `tuios daemon` I started ran with a scratch HOME and runtime dir (`~/.r2tu`), was stopped with `tuios kill-server` in that environment, and no other daemon was contacted by my commands (checked: the socket of my commands was under my runtime dir).

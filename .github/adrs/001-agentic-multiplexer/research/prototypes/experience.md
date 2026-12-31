# Seeing the open decisions: the experience page

Written 2026-12-21 for round 4. The page is [experience.html](experience.html): one self-contained file, no network, opens from disk, light and dark.

## Summary

- **What it is.** A simulated phactory screen in the browser (tab bar, panes whose divider has grown into a state face, a status line, the popup, macOS-style banners) driven by scripted scenes with play, pause, step, scrub and speed. Each scene replays the same moment under each option, so the difference is the only thing that changes. About twenty minutes end to end.
- **Eight scenes**, one per open decision: where status comes from, what interrupts you, how a notification reaches you, an agent driving phactory, what gets installed, projects and domains and groups, temporary sessions and relations, and a three-minute day with the recommended defaults.
- **Every option states what is gained, what is lost, and where it comes from** (which existing tool does it that way, or "new"), which answers your question about what we take from each tool and what is new here.
- **A picks panel** at the bottom saves your choices and comments in the browser and copies them as plain text.
- **What the scenes make look best**, in my view: the agent's own status report with nothing installed; marks plus one key plus one quiet banner; terminal-notifier with a click that runs `ph focus`; a CLI with a skill; no tab groups, with the domain in the popup (or, if groups are wanted, grouped by domain automatically, not by project); temporary sessions both outside and inside projects; relations as indentation in the popup.
- **What surprised me while building it**: grouping tabs by project is visibly broken as soon as tabs hold panes of several projects (a mixed tab jumps between groups as you move between its panes), and holding a permission for an inbox makes the agent's pane look stuck.

## How to open it

Open `.github/adrs/001-agentic-multiplexer/research/prototypes/experience.html` in a browser. The theme button at the top right cycles auto, light and dark. Each scene has option buttons, a player, numbered beats you can click, a caption that says what just happened, and a "what we measured and what we made up" note.

The page is built from the sources in [src/](src/): `template.html` holds the page shell, player and picks panel, and `s1.js` to `s9.js` hold one scene each. To change it, edit those and run `python3 src/build.py`, which writes `experience.html`.

## The scenes and what each is for

**1. An agent needs me** (ADR-003 sections 1 and 2). Four agents in three tabs; one starts working, one asks a permission, one asks a question, one finishes while you are elsewhere, Codex crashes, and one hits an API error. A fifth pane runs aider, which never reports. The same 25 seconds replay under five sources: OSC 7501 only, plus hooks, hooks first, reading the screen, and tmux with hooks. A log on the right shows what each source heard and when, with the raw record (`state=blocked:kind=permission:app=claude-code:msg=…`). It shows the six states as shapes and faces, a tab rolling up its most urgent state, "done and not seen" turning into idle when you look, and the aider pane staying a question mark instead of idle.

**2. What interrupts me** (ADR-003 section 3). The same moment at 7 and at 30 sessions, under marks plus one key, an inbox that answers in place, and a sidebar. Toggles add your active, paused and dormant idea (computed from state and time: active means working, waiting or used in the last hour; paused means idle 1 to 24 hours; dormant means idle over a day, folded) and tuios's snooze, settle and quiet. The inbox option shows the risk moment plainly: the pane whose permission is held shows no prompt at all, and you approve `terraform apply` from one line of text.

**3. How a notification reaches me** (ADR-003 section 4). You are in a browser; infra-tf asks for a permission. terminal-notifier's banner (its icon, our text), a signed helper's banner (our icon and buttons), an in-terminal mark with a dock bounce, and a phone message after a quiet spell, each followed by what a click does.

**4. An agent drives phactory** (ADR-003 sections 5 and 6). A transcript of an agent running `ph ls --json`, `ph spawn`, `ph wait --state`, `ph read`, `ph send`, next to the screen. Then it tries to answer another agent's permission prompt: refused under your decided default (with the reason and the next step, and a read grant you give it), and under "any pane drives any pane" it approves a terraform apply by mistake and thinks it helped. A toggle swaps the skill for a tool server, showing what sits in the agent's context in each case.

**5. What gets installed** (ADR-003 section 7). Your files before, after and on removal: `.zshrc` (a last line that attaches to tmux, and the one condition added), `~/.claude/settings.json`, `~/.codex/hooks.json`, phactory's own folder, and how each option comes out again. Three options: nothing in agent settings, hooks as one script file, a wrapper on PATH as cmux does.

**6. Projects, domains and groups** (ADR-001 sections 2 to 4). Answers "where would I see the domain": as a column and an `@shop` filter in the popup, and optionally as a faint label on each tab; one key moves a project to another domain. Four ways to group tabs on a normal and on a heavy day (5 tabs and 9 panes, or 7 tabs and 22 panes): no groups, grouped by project (tty7), grouped by domain, named groups you switch between (herdr's spaces).

**7. Temporary sessions and relations** (ADR-001 sections 2 and 5). A temporary session started outside any project and one inside price-svc (your "incognito" idea, as a toggle), how each is marked (a `~` tab name, a dashed border, a badge with the wipe date), a brainstorm that spawns a worker and a pane, being promoted into a new project, and three ways to see relations: indentation in the popup, a family tree in the preview, a breadcrumb on the pane.

**8. A day in phactory.** Three minutes: `ph attach` after a reboot with every agent shown unknown until it reports, starting work in three panes, an interruption handled with `^a n` and `^a -`, finding an old session by what it was about, a temporary session promoted to a project, and detaching in the evening.

## What is measured and what is simulated

Everything on screen is a mock: project names, prompts, pane contents, keys and command names are invented, and the numbers are examples. The behaviour under each option is taken from earlier research, graded as there:

- **Measured** ([spikes/agent-state.md](../spikes/agent-state.md)): OSC 7501 arrives first or tied on every transition; Claude Code's records carry the permission or question text and Codex's carry no message; Claude only reports after its probe is answered; hook delays (UserPromptSubmit +0.07 to +0.26 s after the record, PermissionRequest +0.05 s, Codex working up to +1.2 s, the first prompt up to 3 s); `permission_prompt` arrives 6 s late and also fires for a question; no agent reports its own crash. Scene 1 uses these numbers as its delays.
- **Measured** ([notifications.md](../notifications.md)): terminal-notifier 3.1.0 supports `-group` and `-execute`.
- **Read** in the codebase dives: tuios's Inbox, held approvals, snooze, settle, quiet and burst grouping; cmux's Feed and wrapper; herdr's screen reading and its blocked-shown-as-idle issues; tty7's automatic groups; T3 Code's scratch and promote.
- **Not measured, drawn anyway and labelled on the page**: what Claude's 7501 record says on an API error (drawn as done, flagged "may be error"); the exact mistakes the screen reader makes in this run (each is a kind of mistake reported in herdr's issues, not reproduced); click-to-pane through `terminal-notifier -execute ph focus`; Ghostty's dock bounce on a bell; the signed helper.

How it was checked (measured): headless Firefox through Python Playwright steps through every option, toggle and beat of every scene and scrubs each to its end, with no script errors or console warnings; picks survive a reload and the copied text carries the recommendation markers and comments; play advances time; the theme toggles. Screenshots at 1400x900 in light and dark were reviewed and fixed (a pane label that let the border show through, a transcript that scrolled its header away, a dock hidden behind the window, and banners that restarted their slide-in on every frame while playing).

## My view of what the scenes show

- **Status: the agent's own report, nothing installed.** Scene 1 makes the gap small and specific. Against hooks it loses three things: Codex's command text, the session id for sessions you start by hand, and a named API error. It gains having nothing of ours in your agent settings, and it is never late. Hooks first is visibly the same picture a little later with the most installed. Reading the screen is the only option that lies, and it lies in exactly the cases that matter (a question read as idle then "done" with a sound, a crash read as idle). tmux with hooks shows the 6 s delay and the question-as-permission very clearly. If one of the three gaps bites in use, add hooks then.
- **Interrupts: mark always, interrupt rarely,** with the derived active, paused and dormant groups in the popup (cheap, no state to manage, and it reads well at 30). The inbox is attractive at 30 but the held permission is the worst moment on the page: an agent that looks stuck in its pane while you approve `terraform apply` from a summary. Leave answering in place out of the first version. Snooze, settle and quiet are only useful at 30; later.
- **Notifications: terminal-notifier now,** because it works today and `-execute ph focus` makes the click useful. A signed helper is only worth it if phactory gets a native window, which would bring its own notifications anyway. A phone message is useful only for "away" and must not duplicate Claude's own push.
- **Control: a CLI with a skill.** The tool-server toggle shows the cost plainly: twelve tool schemas in every session, whether used or not. The refused-then-granted exchange in scene 4 also shows a small extra rule worth keeping: even with a grant, an agent never types into a permission prompt.
- **Install: nothing in agent settings,** one `.zshrc` condition. The wrapper on PATH looks clean on paper, but whoever starts `claude` through a shell function that passes `--settings` gets two layers fighting over one flag.
- **Groups: no groups,** with the domain in the popup. If you want grouping, grouped by domain automatically is the variant that fits mixed tabs; grouped by project breaks on them, and named groups add one more level above a tab.
- **Temporary sessions: both outside and inside a project.** The inside case costs one flag on the session record and covers your "find another session" throwaways well. Relations as indentation in the popup cost nothing on screen; the breadcrumb takes border space from the state and message, which matter more.

Over-engineering flags, from building it: the inbox with held approvals, snooze, settle and quiet, named groups, and the wrapper are each real features in some tool, and each adds keys, state or risk that the scenes do not show you needing at a few sessions.

## What a mock cannot show

- **Feel.** Key repeat, how fast `^a n` feels, how a banner interrupts when you are deep in something, whether the faces are charming or noise after a week.
- **Latency.** Delays here are replayed from single measured samples, not experienced. Rendering cost, input lag and redraw flicker are not in it.
- **Real agent quirks.** Claude Code and Codex change their screens and records often; a new dialog, a probe that changes, a Codex version that adds fields. The scenes show the documented shape, not tomorrow's.
- **Scale over time.** What 30 sessions feel like after three days, how often dormant sessions get in the way, whether the wipe date annoys.
- **Your terminal.** It is drawn in a browser with a browser font, not in Ghostty with your theme.

## What this means for the design

- Decide ADR-003 sections 1, 3, 4, 5 and 7 from the picks the owner returns; the recommendations above match the ADR's current ones, now with something he has seen.
- Add to ADR-003 section 6: even with a grant, an agent never types into another pane's permission prompt; the error names the grant command.
- Add to ADR-003 section 2: active, paused and dormant as derived groups in the popup, with the thresholds shown here (1 hour, 1 day) as starting values.
- Add to ADR-001 section 3: if tab groups are wanted, group by domain automatically; not by project.
- Add to ADR-001 section 5: a temporary session inside a project is a flag on the session record, wiped from the index 7 days after last use unless kept; its files stay.
- Add to ADR-003 section 4: the click-to-pane path is `terminal-notifier -execute "ph focus <pane>"` plus activating Ghostty; spike it.

## Not done / could not read

- Not done: a real notification of any kind (the page draws them); the `-execute ph focus` click path, a signed helper and Ghostty's bell bounce are untested here and belong to the notification spike.
- Not done: a narrow-window layout below about 1100 px is only stacked, not designed.
- Not shown: Codex question prompts, Claude subagent child records and background shells in 7501 (not measured in the spike either), and the tmux shim for Claude agent teams.
- Everything needed was read locally; no web pages were required for this track.

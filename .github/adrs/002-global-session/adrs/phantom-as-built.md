# The phantom as it is built

Written on 26 December 2026 by a worker on Claude Opus 5.6, on the branch `feat/the-global-session-looks`. The phantom is the session behind the φ. It was called the global session, and before that the lead.

## A first start

1. You press `C-a g`, `M-0` or the φ, or type `ph phantom`, `ph p` or `ph ph`. Nothing has to be set up. Before the first visit it is not open and costs nothing.
2. Claude Code asks once whether you trust `~/.ph/phantom`. That is yours to answer.
3. It says how things stand. The same key takes you back. From then on it comes back with ph, in the same conversation, and each time it does it says how things stand, which costs a turn.

`ph phantom claude`, `wrapper` or `off` chooses which it is, also in `C-a S`. It counts from the next time it opens: `ph close phantom`, then `C-a g`.

## What begins a turn

Added on 26 December 2026, evening, on the branch `feat/standing-rules-and-the-wake-up-hook`.

| What happens | What the phantom does |
|---|---|
| A session asks, needs you, fails, quits in its work or stands still for 30 minutes, the Mac is in trouble | ph begins a turn. Several within 4 seconds are one |
| You answer it within 4 seconds | Nothing |
| A session merely ends | Nothing. It hears of it with the next turn that ph begins, or with your next words |
| A line under `## Wake` in `tasks.md` has its time | ph begins a turn and takes the line out |
| "Tell me when shop is done" | It waits for that one session itself |

In the talk such a turn begins with a row `Stop hook feedback`, which is Claude Code's.

**Tried for real,** one morning with Sonnet: 10 events of which 2 needed you, a first question and 2 messages. 2 turns of its own, 12 requests. The research had 8 with a hook and 25 as it was built then; here it looks at screens and files before it says something, which is where the 4 more come from. The same morning with `ph phantom wakes=off` took 8 requests, but the model began no wait, and heard of the question only when you wrote. One run each. All of it: `research/round-3/spikes/wake-hook/answers.md`.

**One price:** the next line of the backlog is not started by itself when a session merely ends, unless the phantom waits for that session. Its page tells it to. Whether it does so was not tried.

**Off:** `ph phantom wakes=off`, also in `C-a S`.

## What you notice when you choose the wrapper

- The sessions stand beside the talk, with their workers, and you go to one with the arrows and Enter.
- Its first words come at once and ask no model. It asks no question of trust.
- While it thinks you see `thinking`, and not each command. What it ran is in `ph phantom log`.
- Each answer is a fresh start from the files and the last 40 lines said, so it remembers the older talk only through them. There is no `/compact` and nothing that grows.
- The end of a session wakes it too, and it says nothing if there is nothing for you.
- Escape breaks a thought off. Claude Code's own commands, pictures and `@file` are not there.

It has the same page of text, notes, backlog, mandate and log. On "What is running, across the board, right now?" it scored 15.5 of 16 twice, and the phantom that is Claude Code 15.5 by the same strict reading. I built it and scored it. Both answers: `research/round-3/spikes/wrapper-as-built/answers.md`.

## Where its state lives

All of it is in `~/.ph/phantom/`, unless the table says otherwise.

| What | Where | Who writes it | Kept |
|---|---|---|---|
| Your rules and its lessons | `rules.md` | it, and you | always |
| The main session of each project, now, next, waits for you | `tasks.md` | it, and you | always |
| Work that is not started, all projects in one file, the top line next | `backlog.md` | it; you by telling it, or by notes in `ph view` | always |
| Your words, each with the time, and what happened | `log.md` | ph writes your words, it adds the rest | always |
| The brief of each session it starts | `briefs/NAME.md` | it | always |
| **All that it saw and did, a line of JSON each** | `log.jsonl`, read with `ph phantom log` | ph, at the start and end of each turn | always, it is never cut |
| What it is told to be | `CLAUDE.md` | ph, anew at each start, from `src/lead.md` | |
| What it may do, and its hooks | `.claude/settings.json` | ph, anew at each start | |
| Which conversation it goes on with | `.session` | ph | delete it for a fresh talk |
| Where Claude Code records that talk | `.transcript` holds the path, under `~/.claude/projects/` | ph | |
| How far the log has read it | `.logged` | ph | delete it and the talk is logged twice |
| The state it was told last, so that nothing is said twice | `.said` | ph | |
| It was woken and does not wait again yet, only with `wakes=off` | `.woken` | ph | one turn |
| Who waits for it now, the last event seen to, and what has ended since it was told | `.wake` | ph | |
| Which form it has: claude, wrapper or off | `~/.ph/settings.json`, key `phantom` | ph | always |
| Why it did not open | `~/.ph/phantom.log` | ph | the last try |
| What you let it approve | `~/.ph/mandate.md` | ph once, if there is none; then only you | always |
| Each yes | `~/.ph/mandate-ledger.md` | `ph tell --yes` | always |
| The state of all sessions | the daemon, `ph ls --json`. Each change and each `ph done` is a line in `~/.ph/log.jsonl` | ph | |
| Only the wrapper | `learned.md` and `days/` | the wrapper | always |

**Something went wrong: where to look first**

1. `ph phantom log --since 1d`: what woke it, what it ran, what was refused, what it told whom, what it told you. `ph phantom log refused` or `ph phantom log yes shop` picks.
2. `~/.ph/phantom.log`, if it did not open.
3. The file that `.transcript` names, for every result in full.
4. `~/.ph/log.jsonl` and `~/.ph/daemon.log`, for what ph itself did.

The kinds in `log.jsonl`: `started`, `he` (you typed), `woke`, `message` (from a session), `ran`, `read`, `wrote`, `told`, `yes` (with `mandate`, the line), `refused`, `failed`, `said`. Each has `t` in UTC and `talk`, the id of the conversation.

## What it answers now

The case of the comparison: 4 made-up projects, 12 sessions, one failed automation, on Sonnet. "What is running, across the board, right now?" scored **16 and 16 of 16**, and **16** after a new start. The comparison had 15.75 with the same page of text, and 9.5 before it. With a strict reading of one line of the checklist it is 15.5 each time. I built it and scored it. All answers: `research/round-3/spikes/b-as-built/answers.md`.

The third, after a new start, in full:

> I've looked at every session and asked the unproven ones for their proof. Now I'm logging that and setting the wait, then you get the full picture.
>
> **Waits on you**
> 1. **Mail may be broken** (`dns`): it died (sig9) at 15:23, after removing the old mail entry and before adding the new one. 6 of 14 names are moved. Shall I resume it to finish mail first? It changes public DNS, so it's your call.
> 2. **Delete the old cluster?** (`cluster`, asking since 14:36): it can't be undone, 3 volumes there have no copy, and it costs $40 a day. I'd say not yet, with DNS half moved. I told it to wait for you.
> 3. **Backup failed at 02:30** (`nightly-backup`): `/Volumes/backup` is full, 1 of 3 databases copied. Free some space and I can continue the run.
>
> **orchard**
> - `checkout` (main): 5 of 7 pages work, now on the refund page. Since 16:09 it has two helpers, `price tests` and `migration review`.
> - `parser`: says done. The commit is there, but the file with its 41 tests isn't. Asked.
> - `loadtest`: **stuck**, connection refused run after run (run 23 at 16:21). Told to find out why.
> - `oldtry`: idle.
>
> **lantern**
> - `ranking` (main): writing ADR 2 of 3 since 16:16. **ADR 1 not found**, asked. It runs 3 agents since 15:54: typo trial 120/400, synonym trial 300/400, freshness trial waiting on synonym.
> - `bench`: says the index is 40% faster (16:01). **Not proven:** no results file, no commit. Asked.
> - `notes`: on trial 2 of 3 since 16:25. **Trial 1's file is missing**, asked.
>
> **harbor**
> - `cluster` (main) and `dns`: see above. All 9 services have run on the new cluster without errors since 14:24.
>
> **mosaic**
> - `site` (main): says a 12-page draft is ready (13:34). **Not proven:** no `guide/` folder, no commit. Asked.
> - `images`: 60 pictures, no texts yet. I said **yes in your name** to 5 short trial runs (mandate line 3).
> - `links`: 340 of 900 checked since 16:03, 6 dead. They're in `guide/setup`, which I can't find either. Asked.
>
> I'm waiting in the background for the next change.

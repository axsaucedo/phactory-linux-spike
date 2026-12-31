# The global session, built twice overnight: the report

Written 2026-12-26 03:12 UTC by the phactory creation session. Everything it rests on is in this folder: `plan/ab-plan.md` (your order), `features.md`, `acceptance.md`, `reports/parity.md` (a worker that built neither), `reports/lead-a.md`.

**On this page:** [in short](#in-short), [try them](#try-them), [what each can do](#what-each-can-do), [the comparison](#the-comparison), [which I would keep](#which-i-would-keep), [what is not finished](#what-is-not-finished), [what was built in ph for both](#what-was-built-in-ph-for-both), [choices made without you](#choices-made-without-you)

## In short

Both leads exist, are in main, and open behind the φ. One setting chooses. Neither is in your installed ph: they are in the staging copy, `ph --dev`.

- **B is Claude Code itself as the lead.** 267 lines of Rust and 80 of instructions. With a real model, Sonnet, it passed all 7 lines it was tried on.
- **A is a harness of ph's own.** 1,233 lines. Each thought is one `claude -p` on your plan with no tools. With Sonnet it passed 4 of 5 lines and failed 1, for a reason in its program. That was mended in the night, and the line then passed 3 of 3.
- **They did not converge.** Sharing code took 22 lines out of A. They are two different things, and each has something the other cannot do.

## Try them

In the staging copy. Your real ph is not touched.

```
ph --dev
```

Then press `M-0`, or click φ, or `C-a g`. That opens **lead B** (it is set up there). Claude Code asks once whether you trust its folder.

To change to **lead A**, in a pane of that window:

```
ph close lead
ph lead cmd='ph harness'
ph lead
```

And back to B: `ph close lead`, `ph setup --lead`, `ph lead`. The notes in `~/.ph-dev/lead` stay with both.

Ten minutes that show the difference: say "start a session on DIR, research first, stop at the ADRs", then "tell me when it is done", then go to another tab. Then "I am leaving", and "what happened?".

Both refuse every yes in your name until the Who line of the mandate says "the lead". In the staging copy the mandate is `~/.ph-dev/mandate.md`.

## What each can do

Both: open with one key and take you back; start with the state of everything; start a session with a brief that carries your rules; wait and be woken when a session ends, needs you or stalls; never answer a session's question for you; say yes only where the mandate has a line, and write the ledger; keep rules, tasks, what was learned and a log of the day as Markdown; keep the Mac awake when you leave; tell you what happened when you come back; never work on a project themselves.

| Only A | Only B |
|---|---|
| The sessions live in the lead's own pane, beside the talk: who needs you on top, with the reason | Claude Code's whole screen and its commands |
| The list of Now, Next and Waits for you there too, without asking | Subagents of the lead, the web, search |
| Each act of the lead as a row, also what it refused | Pictures pasted in |
| First words at once, with no request to a model | Any `ph` command, and your own skills and plugins |
| Its limits are code: the model has no shell, no file tool, no key to press | It can read any file you point it at |

## The comparison

From `reports/parity.md`. "Scripted" means the model's answers were written in advance: it shows what the lead can do, not what a model chooses.

| | Lead A | Lead B |
|---|---|---|
| Acceptance, scripted model, one runner | 15 of 16 lines every time; the screen line 1 of 3 | 16 of 16 every time; 19 of 19 after the mends |
| Real model, Sonnet, same lines, seen by the same worker | L2, L5, L6, L11 pass. L8 failed 0 of 2 | L2, L4, L5, L6, L7, L8, L11 pass. Woke a second time in 4 of 4 |
| Real model, Sonnet, after the fixes of the night, 7 runs | **L8 3 of 3.** L4 with "And now?" passes. The other lines were not run again | L8 passes again. The other lines were not run again |
| The screen line, scripted, after its fix | 9 of 9, and 8 of 8 with the keys pressed at once | 3 of 3 before; not run again |
| One "what is running?", real | 1 request | 1 request, where it took 2 with Haiku |
| Real model before that | 9 lines, reported by its own builder | Haiku, before the mends: 4 of 9 lines |
| Rust of its own | 1,233 lines | 267 lines |
| Requests in 10 idle minutes | 0 | 0 |
| Requests per run on the shared lines | 2.4 | 7.8 |
| New tokens per run, and from the cache | 5,400 and 33,000 | 24,000 and 255,000 |
| As a talk grows | Stays the same size | Grows until Claude Code compacts |
| What holds the wait | The program, always | A hook that puts the wait back if the model forgets |
| Your own settings, hooks and plugins | None come in | All load into the lead |

Read with care: B's pass with Sonnet came after its instructions and hooks were mended **and** with a larger model than its first try, so the runs do not show which of the two helped. A hook that keeps B from going deaf never had to act in a real run.

## Which I would keep

**B as the lead, with A's screen beside it.** My reasons, and what speaks against them:

- B is a fifth of the code and does more: subagents, the web, your skills, any command of ph. Every improvement of Claude Code is one you get for nothing.
- B's known weaknesses were all of one kind, a model forgetting the routine, and each now has a hook in ph and not a sentence: the state at every start, the wait put back after a wake, a turn held once if the lead would go deaf.
- What A has that B cannot is mostly **what you see**: the fleet live in the lead's pane, the list, each act as a row. That is 238 lines of A (`harness/screen.rs`), and it does not need A's own loop. As a pane beside B's talk it would give you A's picture with B's reach.
- **Against this:** A is three times cheaper per request and five times cheaper in new tokens, it cannot forget because there is nothing to forget, and its limits are code. If the lead runs all day for weeks, that cost is real. And A does not load your hooks and plugins, which is cleaner.

So the test for you is one evening with each. If B's cost or its growing talk bothers you, A is there and works. If A's bare pane bothers you, B is there. If you want both at once, the next step is small: A's screen as a view.

## What is not finished

| What | Whose | State |
|---|---|---|
| A hid lines of the day's file that it did not write (L8) | A | **Mended**, and seen with a real model, 3 of 3 |
| A's greeting was written once, before the first report, and stayed wrong | A | **Mended** |
| An open overview closed when `M-0` and `C-a w` were pressed at once | A | **Mended.** It was a fault of the lead and not of the test |
| After a yes, a session stayed under "waits for you" | ph | **Built**: a yes takes the need off |
| Nothing woke a lead at a time of day | ph | **Built**: `ph wait --any --until`. A keeps the time over its own restart; B over a restart of ph has to start its wait again |
| "I am leaving" keeps the Mac awake only while a session works | ph | With only a wake time left the Mac may sleep through it |
| Whether B's 7.8 requests a run fell after its instructions changed | B | Not known: only one line was run again |
| A lead that never starts its first wait | B | Not covered by the hook |
| The safe restart (`ph restart --safe`) | ph | Not built. It was the first thing to cut |
| The picture: the 2D engine's map beside the lead | The engine | Not wired in. That engine was being rebuilt in the night |
| One place that answers every session's prompts | The harness session | Proposed in its record, not built |
| Neither lead has run for a whole night, or with more than 3 sessions | | Nobody verified it |
| Your own ph, your own settings, a real Ghostty window | | Nobody verified it |

## What was built in ph for both

All in main, each with workflows that failed before: the way in (φ, `C-a g`, `M-0`, `ph lead`); the six notification changes, with `ph needs` and `ph waiting`; `ph wait --any`; `ph about`; `ph tell` and `ph tell --yes`, which checks the mandate itself; `ph awake`; `ph heavy`; the Mac's health as a need; the fleet view (what needs you on top, the lead on top, the about line on 2 rows, workers under a row by Space). Main's suite is 319 of 319 with all of it.

## Choices made without you

Each can be undone, and how is in `features.md`, under "Chosen without you".

1. **A group with a pane that waits moves up in the lists,** below pinned ones. Before, what waited was first in its group and moved no group.
2. **Nothing in the tab in front is announced,** not only the pane in front. You approved the pane.
3. **The hold of B's turn** only when a session works or waits for you.
4. **The day's file is dated in UTC.**
5. **"1 needs you" beside "1 blocked"** in the status line.
6. **Space opens a row's workers.**
7. **The bench starts ph without the test's clock.** It measured a cost that only the bench paid. The limit and the baseline are untouched.

**After this report was first written** (03:20 UTC) the faults of lead A in the table above were mended and seen again, and `reports/parity.md` was corrected with new columns beside the old ones. My recommendation stands, with one change of weight: A no longer has a known fault with a real model, so the choice is between what each is, not between one that works and one that does not.

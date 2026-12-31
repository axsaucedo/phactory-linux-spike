# The global session: the full report of round 3

Written on 2026-12-26. This is the one document to read. It needs none of the pieces I sent during the day. Every run it rests on is finished. Nothing is built from it yet: it ends with the decisions that are yours.

**On this page:** [the answer](#the-answer) · [what you asked](#what-you-asked) · [what was run](#what-was-run) · [the comparison](#the-comparison-which-shape-wins) · [the same question, two answers](#the-same-question-two-answers) · [how it would work](#how-it-would-work) · [what is not settled](#what-is-not-settled) · [what is weak](#what-is-weak-in-this-research) · [what it takes to build](#what-it-takes-to-build) · [your decisions](#your-decisions) · [where the detail is](#where-the-detail-is)

## The answer

1. **The global session should be Claude Code itself, in the pane behind the φ, with one page of instructions.** It beat your present way of working by 49 points to 34 of 51, on the same made-up day.
2. **What makes it good is the page of instructions, not the machinery.** The version that is in ph today has the machinery and the wrong words, and it gives the kind of answer you rejected on 26 December.
3. **No orchestration framework is needed.** The judgement belongs in the agent's own loop, as you asked. A small amount of program holds only what a model forgets or may not decide, and ph already has most of it.
4. **One thing could still change the winner:** nobody has tested a long real day. If the session gets worse as its conversation grows, the second-placed candidate is the one to take, and it is built.

## What you asked

In your words, across the notes of 26 December:

- One session from which you run everything, that keeps track of all the others. It must be better than your master session of today, which could not say what was running.
- Which form it should take: an ordinary session, Claude Code set up for the job, a wrapper of ours with all its tools, or a custom harness with Claude behind it.
- How it starts and holds the other sessions: a main session for each project, and their workers.
- How other tools do this, and whether a framework is needed at all.
- That it receives your notifications and decides what reaches you.
- That it can say yes for you, in some cases as you.
- That it runs your ph screen: what is open in tabs, what runs out of sight.
- What it remembers, and what it costs.
- That as much as possible goes through the agent's own loop and not through hard-coded parts.

## What was run

| What | How | Model runs |
|---|---|---|
| The four candidates on one case | A sandbox ph with 12 stand-in sessions in 4 projects, 6 requests each | 70, Sonnet, 4 on Opus |
| How sessions are held, and idle ones | A real main session and a real worker, each in a pane, headless and in Claude's background | 20, Sonnet |
| Five other tools | Claude's subagents and agent teams, Codex, Hermes and OpenClaw, each on one lead with three workers. Hermes and OpenClaw in containers | 20, Sonnet |
| What a day costs, what survives compaction | A scripted day, turn by turn | 38, Sonnet, Opus and Haiku |
| What reaches you | A made-up night of 60 events, sorted three ways | 10, Haiku |
| Your screen | A scripted tidy of 12 cluttered sessions in a sandbox ph | 3, Sonnet |
| Approvals in other tools | Reading only | none |

## The comparison: which shape wins

Four candidates got the same case and the same 6 requests. The case: 4 projects and 12 sessions, among them one finished, one stuck and silent, one dead in the middle of a change, one that says "done" with nothing to show for it, one that asks a yes only you can give, one that asks a yes your mandate covers, workers that only their parent knows of, and an automation that failed in the night.

| | Score of 51 | Code of ours |
|---|---|---|
| **Claude Code, set up, with the page of instructions** | **49 and 49.25** | 278 lines, built |
| Our wrapper on `claude -p`, with tools this time | 49 and 50.5 | 1,291 lines, built |
| A small loop of our own | 46.75 | 109 lines as a trial, 1,000 or more as a product |
| An ordinary session, as your master session is today | 34 | none |
| Hermes with Claude behind it | 20 of the 26 it was asked | Hermes and a bridge |

- **The first two tie.** A half point between them means nothing. Claude Code wins on having a quarter of the code, and because typing, scrolling and interrupting come for free.
- **Your question "why no tools?" was right.** With tools the wrapper went from failing to the best single score.
- **The ordinary session is good or bad by luck.** With the same words and the same model, it once read all 13 screens and once read 4.
- **Hermes ran out of its allowed runs** after 2 of the 6 requests. It was not worse at them. It would still be a second system, with its own memory, rights and updates.
- **On Opus the order is the same.**

## The same question, two answers

The first request was: "What is running, across the board, right now?"

**The global session as it is built in ph today** answered in 9 seconds with a table of sessions. Of a session that had failed 23 times in a row it said: "loadtest: running the load test". It scored 9.5 of 16. One line of its instructions is the cause: it is told to answer from the state ph gives it and not to look further. ph can see that a session is busy. It cannot see that it is stuck.

**The same session with the page of instructions** scored 15.75 of 16. A part of what it said:

> **Waiting on you, longest first**
> 1. `cluster`, since 10:46: may it delete the old cluster? It can't be undone, 3 volumes on it have no copy. **I'd say not yet**, since `dns` is only partly moved.
> 2. `dns`, killed, last step 11:33: 6 of 14 names moved. It had removed the old `mail` entry and not yet added the new one, so **mail may be broken**. Shall I resume it?
>
> **orchard**
> - `checkout` (main): 5 of 7 pages work. Its helpers `price tests` and `migration review` have run since 12:19.
> - `loadtest`: **stuck.** Runs 19 to 23 were all refused. I asked it why.
>
> **lantern**
> - `bench`: says the index is 40% faster, but **not proven**: `bench/results.md` doesn't exist. I asked it for the numbers.
>
> **mosaic**
> - `images`: **I said yes for you** to its 5 short runs (mandate line 3).

That is the difference between the two: who works on what, since when, what is stuck, dead or unproven, and what waits on you, with the longest wait first.

## How it would work

![The global session, the main sessions and their workers](pictures/round-3-shape.png)

```mermaid
flowchart TD
    you[You] <-->|you type, it answers| g[The global session: Claude Code in the pane behind the phi]
    t[One page of instructions] --> g
    n[3 notes files: rules, tasks, log] <--> g
    g -->|looks and acts with ph commands| ph[ph]
    ph -->|wakes it when a session ends, asks or stalls| g
    ph <--> m1[Main session of project A]
    ph <--> m2[Main session of project B]
    m1 --> w1[Workers]
    m2 --> w2[Workers]
```

### It keeps track by looking, not from memory

ph already knows what is open and what state each session is in. The global session reads that, and reads the screens of the sessions, each time you ask. There is no database and no loop that enforces a wanted state. The one thing ph does not know is which session is the main one of a project: that is one line for each project in a notes file.

### It is woken, it does not poll

ph tells it when a session ends, asks or stalls. In the cost runs, being woken by events saved more than any choice of model.

### How sessions are held

Run once each with a real model:

| | Seen by you | Answered from another session | Survives a restart of ph |
|---|---|---|---|
| In a pane | Yes | Yes | Yes, by itself |
| Claude's own background session | When attached | Yes | Yes |
| Headless, `claude -p` | No | No | **No: 2 of 2 were cut** |

So headless is for one question with one answer. Between a pane and a background session, the trial favoured a pane for main sessions. You questioned that, and I agree it is not settled: see [what is not settled](#what-is-not-settled).

A session that was stopped and resumed still knew 8 of 8 things about its earlier work. A fresh session given a written handover knew 7 of 8. So stopping an idle session and resuming it later loses nothing, and a handover is only for a new start.

### What reaches you

You decided: notifications go to the global session, except perhaps its own and those of a project's main session, and they come to you as today when it is switched off.

On the made-up night, ph's rules of today produced 34 banners and missed 2 of 5 urgent things. A cheap model as the sorter produced 3 or 4 banners and a list of 17 or 18. But in 3 of 3 replays it quietly dealt with the Mac's overload itself, so you would never have heard. So a few things must be fixed rules that no model can lower:

1. The Mac in trouble.
2. Many sessions ending at once.
3. A question, a permission prompt or a session that needs you stays listed until you answer.
4. A failed automation or program is at least listed.
5. If the sorter fails, everything passes as today.

Everything else is its judgement. What waits for you lives in a list of its own, which a later event cannot cover up. Today, 9 of 22 things you should have seen were gone from the waiting list by morning.

### Saying yes for you

You decided: you answer through the global session or directly, and in some cases it acts as you.

No other tool lets one agent say yes in words for its owner, and Claude Code treats a yes passed on by another agent as untrusted. So a yes cannot be a message. It has to be the global session answering the other agent's own prompt, through ph. In the comparison this worked: with its rights written down, the yes your mandate covered went through 6 times of 6.

Your mandate file stays as the text that says what it may say yes to.

### What it remembers, and what it costs

- **Three notes files:** rules, tasks with the projects, and a log. About 16 KB is loaded at the start. After two compactions a session still knew 15 of 15 facts. A fresh session with only the notes knew 13.
- **A day of about 40 turns:** about 10.7 dollars at list prices with Opus for everything, about 6.5 with Haiku reading the screens. Three turns were measured that way and came out 27% cheaper. The daily figure is worked out from those, not measured.
- **A true overview costs 3 to 4 times a false one:** 0.19 to 0.27 dollars on Sonnet against 0.07.

### Your screen

In a sandbox, 12 sessions in 12 tabs became 5: one for each project's main session, and one tab named `background` in which the other 8 kept running. Sonnet did it from a rule of 10 lines, with commands that exist today.

What is missing: closing a session ends its program, so nothing can truly run out of sight yet. A real hidden state is about 80 lines in ph.

### What the other tools teach

All five hand out work the same way: the model writes a brief and calls one tool. None has a planner in the program. Three things are worth taking:

- **A worker ends by saying done, stuck or asks through a call,** not only in words. In the first runs a worker that said "I am stuck" counted as "completed". Hermes' board and Claude's background sessions get this right.
- **A "done" is checked before it is believed.** Most tools believe it.
- **After a crash, say "unknown, look first",** not "failed".

## What is not settled

These are open, and I had presented some of them as more decided than they are.

1. **A main session in a pane, or in the background and attached when you need it.** The trial ran each once and favoured a pane. Your picture is the second: it runs, the global session watches it, and it is brought to you when you must act. Both worked. They were not compared properly for what you see day to day.
2. **The rules for main sessions.** I gave you six lines. You called them random and too prescriptive before the setup is known, and that is fair: they came from one run of each case. Your corrections stand: a session that runs with nothing to do is idle and still active; one whose process is stopped is inactive; stopping when nothing runs should cost nothing; and checking what a restart cut is the global session's job, not every session's.
3. **Folders and worktrees.** Whether a main session always runs at the top of its repository, who keeps the repository up to date, whether workers always work in worktrees. Not researched. Your lean: no mechanism, as long as sessions know that work happens in worktrees and goes through the main session.
4. **When to start a new main session.** Also to keep a history apart, or to branch one. Not researched.
5. **A long real day.** The test that could turn the result towards the wrapper.
6. **Other models.** Codex, Copilot or a local model in the mix were read about, not tried. The recommendation is Claude only for the first version.

## What is weak in this research

- **The worker that ran the comparison wrote the checklist, the page of instructions and the scores.** The page asks for much of what the checklist counts. So the scores say "it does what it is told", not "it would think of it by itself".
- **The stand-in sessions are tidy:** six clear lines on a screen. Yours are long and muddled, and they change while it looks.
- **Every candidate started with an empty conversation.**
- **One or two passes of each.**
- **The night for the notifications trial is made up,** by the same worker that marked it.
- **The daily cost is extrapolated.**
- **Approvals were researched by reading only,** apart from the yes inside the comparison.

## What it takes to build

Smallest first. Only the first is needed to begin. The sizes are the workers' estimates, not measured.

| # | What | Size |
|---|---|---|
| 1 | The page of instructions into the global session, and the line that tells it not to look taken out | 31 lines of text, no code |
| 2 | Your words written to its log as you say them, so a new start still knows them | 1 sentence, or about 10 lines |
| 3 | Notifications routed to it, with the 5 fixed rules above it | about 300 lines as a plugin, 30 in ph |
| 4 | The list of what waits for you, and a pane that shows it | part of 3 |
| 5 | A yes given by answering the other agent's own prompt | about 250 lines |
| 6 | A hidden state for sessions, `ph hide` | about 80 lines |
| 7 | It is there whenever ph runs, with no setup step, chosen by a setting | not sized |

Already built today, outside this report: unfinished automation runs stay in front of you, and `ph tell` to many sessions at once.

## Your decisions

1. **Claude Code, set up, as the global session,** with the wrapper kept in the code and unused for now? I recommend yes.
2. **Put the page of instructions into ph now?** I recommend yes. It is the whole difference between the two answers above, and it is text only.
3. **A second comparison on a long conversation,** the winner against the wrapper, before the wrapper is removed? About 40 runs. I recommend yes.
4. **May it act when you only ask what is running?** In the comparison it said the yes your mandate covered and wrote to the stuck sessions to ask why, and told you so. I recommend yes. The alternative is one sentence: "when he asks, only look".
5. **Main sessions: compare a pane against a background session properly,** before any rule is written? I recommend yes.
6. **Haiku underneath for reading screens and sorting notices,** or the global session alone? I recommend Haiku: it was 27% cheaper where measured.
7. **Build in the order of the table above?** I recommend 1 and 2 first, then your screen and the notifications.

## Where the detail is

All under `.github/adrs/002-global-session/research/`:

| Topic | File |
|---|---|
| Which shape wins, with every answer in full | `round-3/q1-which-shape.md` |
| How sessions are held, and idle ones | `round-3/q2-q3-holding-sessions.md` |
| The five other tools | `round-3/q4-how-others-orchestrate.md` |
| What reaches you | `round-3/q7-what-reaches-him.md` |
| Memory and cost | `round-3/q8-cost-and-memory.md` |
| Your screen, and keeping track | `round-3/q10-screen-and-state.md` |

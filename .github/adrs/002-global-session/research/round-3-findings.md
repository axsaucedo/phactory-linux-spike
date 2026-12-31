# Round 3 of the global session's research: where it stands

Written 2026-12-26 11:38 UTC. Seven of the ten questions have a report. Question 1 is running, and 5 and 9 are written from the rest. This page is the one place to read; each line names its report in `round-3/`.

## State of the ten questions, 2026-12-26 12:30 UTC

| # | Question | State | Report |
|---|---|---|---|
| 1 | Which shape leads: your master session, Claude set up, the wrapper, a custom harness | **Running**, outside ph | |
| 2 | Pane, headless or background, for main sessions and workers | Reported, run with a real model, each case once | `q2-q3-holding-sessions.md` |
| 3 | Idle sessions | Reported, run with a real model | `q2-q3-holding-sessions.md` |
| 4 | How other tools run one leading agent and its workers | Reported. All 5 tools run, Hermes and OpenClaw in containers | `q4-how-others-orchestrate.md` |
| 5 | Is an orchestration framework needed | Written last, from 1 to 4 | |
| 6 | Acting for you: approvals | Reported, by reading. You answered: through the global session or directly, and in some cases it acts as you | |
| 7 | What reaches you | Reported, on a made-up night. You answered: notifications go to the global session | `q7-what-reaches-him.md` |
| 8 | What it knows and costs | Reported, 38 runs in all | `q8-cost-and-memory.md` |
| 9 | How it is there | Written last | |
| 10 | It runs your ph screen, and how it keeps track | Reported, tried in a sandbox | `q10-screen-and-state.md` |

## New since the first version of this page

**How sessions are held (2 and 3).** A main session belongs in a pane: it was the only way in which you see it, are asked with the question on screen, can answer from another session, and have it back after a restart of ph. A worker belongs in a pane too. The exception is work that must go on through a restart of ph: that goes into Claude's own background. Headless is only for one question with one answer: 2 of 2 headless workers were cut by a restart of ph, and `nohup` did not protect them. An idle session is left alone and later stopped and resumed: resumed it knew 8 of 8, a fresh one with a handover 7 of 8. The rule for the global session is 6 lines of text and one line per project in a file. No tool of ours is needed for it.

**How others do it (4), now run.** Background Claude sessions show a question asked in words as `blocked`, which the tools run in the morning did not. Codex's lead waited for its 3 workers and named the stuck one. Hermes with a real lead stopped after the stuck worker. OpenClaw called a stuck worker `ok` and lost 1 of 3 after a kill. Agent teams run without a person inside a background session.

**Cost (8), now measured further.** Haiku reading the screens made 3 turns of Opus 27% cheaper. A day: about 10.7 dollars with Opus alone, 6.5 with the helper. After a second compaction it still knew 15 of 15.

## What was found

**How others do it (4).** All five tools hand out work the same way: the model writes a brief and calls one tool. None has a planner in the program. None knows that a worker is stuck: a worker that says "I am stuck" counts as "completed" in both tools that were run. The two that must survive a restart keep a small table and compare it with what really runs every 60 seconds.

**Acting for you (6).** No tool lets one agent session say yes in words for its owner; Claude Code treats a passed-on yes as untrusted. What exists is standing rules inside each agent, and ways to answer an agent's prompt from outside its screen. Recommended: standing rules first, then one list that only you answer, with the global session's advice on each row.

**What reaches you (7).** On a made-up night of 60 events, ph's rules of today gave 34 banners and missed 2 of 5 urgent things. A cheap model as sorter gave 3 or 4 banners and a list of 17 or 18, but in 3 of 3 replays it quietly "answered" the Mac's overload itself. So a few things must be fixed rules above the model, and the rest is its judgement.

**Knowledge and cost (8).** A 40-turn day is put at about 11 dollars at list prices with Opus for everything, about 6 with Haiku reading the screens. Both are worked out from 7 turns. Being woken by events saves more than any choice of model. After a compaction it knew 15 of 15 facts; a fresh session with only the notes knew 13. Three notes files are enough, not five.

**Your screen (10).** It can tidy your screen today with no change to ph: 12 tabs became 5 in a sandbox, by Sonnet from a 10-line rule. No database and no reconciliation loop are needed: ph already knows what is open. The one thing it does not know is which session is a project's main one, and that is one line per project in a file. The gap: nothing can run truly hidden, since closing a session ends its program.

## The pattern across the five

Every report came to the same shape without being told to, and it is your principle: **the judgement is in the agent's loop, and a small program holds only what a model forgets or may not decide.** Named by the reports, that small program is:

1. Who works on what, kept outside the model's memory and checked against what really runs.
2. A wake-up when a worker ends or asks, so nobody polls. ph has it: `ph wait --any`.
3. An end that says "done", "stuck" or "asks" by a call and not only in words. ph has half: `ph needs`.
4. A few things that are never held back from you, whatever the model thinks.
5. A list of what waits for you that a later event cannot cover up.

**A first reading on question 5, not yet a finding:** this points away from a framework and towards a well-instructed session with about five small tools, most of which ph already has in part. It is not settled until questions 1 and 2 are run.

## What is weak

- Question 4 ran 2 of 5 tools; Codex, agent teams and OpenClaw are from reading.
- Question 7's night is made up, and marked by the worker who also wrote the prompt.
- Question 8's daily cost is an extrapolation from 7 turns.
- Question 6 ran nothing.
- No candidate for the global session has yet been run on the same day's work as another. That is question 1, and it is the one that answers "which is winning".

## What it waits on

Question 1: the four candidates on the same case. It runs outside ph, with third-party tools in containers. Its first test for every candidate is "what is running, across the board, right now".

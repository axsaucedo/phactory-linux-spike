# Our own earlier harness

Read on 2026-12-25 in the source and records of our own earlier harness. Nothing was changed or run.

## In short

It is a **runner without a model of its own**: it gives one written piece of work to Claude Code or Codex, runs checks itself, sends failures back and merges what passes. It is careful, tested, and works with a scripted model. **It never thinks, nobody can talk to it, and no real model has ever worked in it.** So it is not a poor version of shape 3. It is most of the lower half of shape 4: how to drive another harness without being fooled by it.

## What it set out to be

- **The run** (2026-12-24) built the smallest version: a thin layer over headless Claude Code and Codex. `FORBIDDEN.md` ruled out every agent SDK and every dependency, "so the run cannot import the hard part instead of building it". It also ruled out `--bare`, since that cannot use the owner's plan.

## What it built

2,699 lines of Python in 13 files with the standard library only (its report says 2,710), and 4,377 lines of checks. 142 checks of its own and 49 written by a worker who had not seen the code; two of those are red because they are wrong themselves.

| Part | Lines | What it does |
|---|---|---|
| `run.py` | 669 | A run from start to merge: prompt, call the agent, check, send back, caps, waits, merge |
| `look.py` | 391 | The live line, the colours, the frames |
| `replay.py` | 288 | Turns a finished run into a test with a scripted model |
| `tree.py`, `report.py` | 203, 201 | Worktrees, protected paths and commits; the report |
| `codex.py`, `claude.py`, `agents.py` | 182, 134, 81 | Starting each agent, reading its events, counting |
| `runs.py`, `process.py`, `runfile.py`, `cli.py` | 167, 107, 100, 44 | Folders, resume and stop; processes; the run file; commands |
| `model.py` | 132 | The scripted model for tests. **Not a client of a real one** |

**It can do today:** one file starts either agent, in a worktree, in the agent's own sandbox; the checks decide and not the agent's words; protected files; caps on time, turns and money; waiting out a plan limit; going on after `kill -9` in the same conversation; phases that stop for the owner; its state in ph by OSC 7501 and the outcome of a `ph auto` run.

## Where it is shallow, and why

"Shallow" is the owner's word. These are the places where the reading bears it out.

1. **Nothing in it decides.** What to do, in which order, with which agent, and whether a check is a good one: all is in the file a person writes. It cannot plan, split work, read a result and change its mind, or ask a question. The candidate page's "intent, sources" were left out.
2. **There is nobody to talk to.** It takes a file and prints a report. The only way in while it runs is `stop`, or `resume` with a note.
3. **It knows one run.** Runs do not know of each other. There is no memory and no picture of what else is going on. It leaves how many run at once to him.
4. **It sees its worker only from outside,** by printed events and session files, and only at the end of a call. It cannot step in during a turn.
5. **It has never met a real model.** Its report names this as "the largest thing we do not know".
6. **The effort went into certainty and not into reach.** By commits, 58 for the product, 73 for checks, 79 for records. A tenth of the code is a replay and a seventh is looks. That was right for a runner that works at night, and it is why it feels small.

The cause is one decision taken early and well argued: the loops are borrowed. What was left to build was plumbing. The question of this round, a session that leads, was not the question then.

## What is worth carrying over

**The knowledge first,** because each point cost a spike. All of it was seen by that session with Claude Code 2.1.358, Codex 0.180.0 and a scripted model, on 2026-12-24.

| Seen | For a lead that starts others |
|---|---|
| An agent's own "done" is worth nothing; the exit code and `subtype` each lie in one case, `is_error` and `terminal_reason` did not | Decide by a check that is run, not by what a worker says |
| In `claude -p` a tool that is not allowed is refused at once. Nothing waits, and a question is only its last text | A worker started that way cannot say that it needs him. In a pane it can, and ph shows it |
| Both resume after `kill -9`. The command that ran lives on. Claude Code lets two processes work in one conversation, Codex refuses the second | Never start a second one on a session before the first is gone. `ph open` has this right |
| A resumed Codex loses `-s workspace-write` without a word. Changed rules do not reach a resumed Claude Code | Settings go into files or `-c`, and are said again |
| `total_cost_usd` loses the cost of a killed call, Codex prints no cost | A budget is an estimate, and each call is written down |
| 429 with a long wait ends at once and prints no time | The lead waits, in growing steps, without asking a model |

**Then the parts:** the run file and the verdict by checks (`run.py`, `runfile.py`, `tree.py`) as a tool that a lead calls for work that has a check: `ph auto` or a pane that runs `harness run FILE`. Nothing has to be merged for that. The scripted model is what the spikes of this round need for their tests. **Not** the look, the replays, or the process handling, which ph has.

For the global session: start workers in panes of their own through ph, never as children in the lead's pane.

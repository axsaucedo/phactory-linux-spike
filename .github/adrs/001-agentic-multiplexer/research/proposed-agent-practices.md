# Proposed: what agents must be told, after 26 December

For your review. Nothing here is submitted: the instruction file and the skill are unchanged until you say which lines go in. Written 2026-12-26.

There are two places, for two kinds of agent:

- **The repository's instructions** (`.github/copilot-instructions.md`, which `CLAUDE.md` and `AGENTS.md` point at): for an agent that works ON ph.
- **The ph skill** (`src/skill.md`, given to every agent in a pane): for an agent that works IN ph, on any project.

**The full setup is already in place.** I checked the three things the repo-full-setup skill checks: the Makefile has the standard targets, `adrs/` is the one source of the architecture, and the instructions are one real file with two symlinks. So nothing is set up again. What follows is only the practices that today showed are missing.

## Part 1: the repository's instructions

Each line is as it would stand in the file, then why.

| # | Proposed line | Why, from what happened |
|---|---|---|
| 1 | **Timed runs at normal priority.** `make bench` and `make bench-drive` are never run through `ph heavy` or any wrapper that lowers priority: macOS then stretches ph's wait between frames from 8 ms to about 40 ms and the bench fails. Builds, the suite and lint do go through it. | The "echo miss" was chased twice. It was the bench run at low priority, not ph. |
| 2 | **One run of `make test-all` in the main checkout for every merge that changes `src`.** A branch that passed in its worktree is not enough. | A workflow once depended on the length of the checkout's path and passed only in the worktree. |
| 3 | **Before a merge also: `make bench-drive`** when the change touches a command an agent calls. | Driving ph from a program now has a bench; nothing tells an agent to run it. |
| 4 | **Look before you show.** A page or picture made by a script is opened and checked before the owner is pointed at it. What is missing or refused is said at its top. | The page of 36 diagrams showed 5 refusals as pictures. |
| 5 | **Say what was run, what was only read, and what nobody ran,** in every report, as three separate things. | Reports mixed measured numbers with estimates, and you could not tell which. |
| 6 | **A tool that is not ours is never installed or run from a ph pane.** It runs outside ph, in a container where it can. | A kill of the terminal from outside takes every session with it. |
| 7 | **No workflow files for GitHub Actions.** | Failing runs cost minutes. |
| 8 | **His words are kept.** When the owner gives notes on a topic that has a design record, they go word for word into that record's `notes/`, and each ask onto its list of what is owed, committed before anything else is done with them. | Topics you raised went missing from a proposal written from memory. |
| 9 | **Drive ph as the skill says:** open sessions together and wait once; no sleeps between commands; several panes in one call where a command takes them. This holds for tests and tools in this repository too. | Opening many panes one at a time with waits is slow. |

**Lines already there that today confirmed,** so no change: commit eagerly; a process is stopped only by its recorded pid; never weaken a workflow; temp files in `./tmp`.

**One line to correct.** The file says of `make upgrade` and `make dev-reinstall` "only he runs it". Your mandate now lets the two named sessions run them once sessions have committed. Proposed: "only the owner, or a session his mandate names, and only after the other sessions have committed".

## Part 2: the ph skill

A worker is already adding the first two, since you asked for them today. They are listed so that you see the whole.

| # | Proposed | Why | State |
|---|---|---|---|
| 1 | **Open together, wait once.** To start several sessions: start them all, then one wait for all. Never one by one with a sleep between. How to know a pane is ready without sleeping. | The waits between commands | Being added |
| 2 | **Timed runs do not go through `ph heavy`.** Today the skill says benches do. | The echo miss | Being added |
| 3 | **End every piece of work with one of three:** done with the evidence, stuck with the reason, or a question through `ph needs`. Never a question only in the last sentence of a message. | In the trials a worker that said "I am stuck" counted as completed in every tool but one. | Proposed |
| 4 | **When you hand out work:** a worker that says "done" is checked against the task before it is believed. | 8 of 10 tools believe "done". | Proposed |
| 5 | **A worker that must outlive your turn** is a session in a pane or a Claude background session, not `nohup claude -p`: that one was cut by a restart of ph in 2 of 2 tries. | The trial of questions 2 and 3 | Proposed |
| 6 | **Risky runs do not belong in a pane:** a tool that is not the owner's, an install of an unknown package, anything that drives a browser. A kill of the terminal from outside takes every session. Say so and ask how it should run. | Practice 6 of Part 1 | Proposed |
| 7 | **Say what you are about, and again when it changes:** `ph about`. | "What is running" could not be answered. | Already in the skill. Proposed: move it up, to the first screen. |
| 8 | **`ph apply`** for opening and arranging many at once, and `ph tell` to several panes. | The speed work | With `ph apply`, when it is built |
| 9 | **An automation that cannot finish** writes its outcome and its reason, and says `ph needs`, so that it stays in front of the owner. | The dependency check stopped and nothing brought it back. | With the automations fix, when it is built |

## What I left out, and why

- **Rules for main sessions and workers** (in a pane or in the background, when to stop one, which folder and worktree). You said these are not settled. They belong in the global session's own instructions once they are.
- **Anything about notifications and approvals.** The same.
- **A rule on which model a worker uses.** It is a preference of yours for this project, not a practice for every agent.

## What you decide

1. Which lines of Part 1 go into the repository's instructions. I recommend all 9 and the correction.
2. Which of Part 2's proposed lines (3, 4, 5, 6, and moving 7 up) go into the skill. I recommend 3, 4, 6 and 7 now, and 5 after one more trial, since it rests on 2 runs.

## The owner's notes on the proposed file, word for word

```
.github/worktrees/agents-md/.github/copilot-instructions.md:9: This seems way tooo exggerated no? Entire checks for every commit? Sounds a bti intense. I'd say it's beter to run checks before submitting a change, not every commit. OTherwise we'd take AGES on any deveopment piece. And there's no way to run this. If htere is actualyl an issue, then it can be fixed. no?
    > Checks before a commit:
.github/worktrees/agents-md/.github/copilot-instructions.md:10: this sounds mroe reasoabel, but how long this takes? let's also say that it can eb targeted if something fails then to be precise and noefficient. so run everything, if somethign fails, then just run that one until fixed, and after before merge run all. but otheriwse no; theres no mention of being efficent here. be EFFICIENT.
    > A merge that changes src gets one run of make test-all in the main checkout itself
.github/worktrees/agents-md/.github/copilot-instructions.md:18: yes
    > at.
.github/worktrees/agents-md/.github/copilot-instructions.md:20: this file is very long no? does it need tobe this length? what do we have that is too much?
    > Commands
.github/worktrees/agents-md/.github/copilot-instructions.md:20: overall so far a lot of the content is reasonabale, so take my question as question not as a blind action.
    > Commands
.github/worktrees/agents-md/.github/copilot-instructions.md:22: yes
    > targets.
.github/worktrees/agents-md/.github/copilot-instructions.md:50: overall file seems good. there's a lot referenced, and referenced blindly, so we shoudl be more preciseof what in adrs we are referencing or what in kb we are referncing. kb is at least more conditional. but ars d we really need to read everythign always or more precise? maybe yes bt asking
    > files

```

Applied on the branch `docs/agent-instructions-after-26-dec`: checks are efficient by rule and not before every commit; which decisions to read is said precisely; the knowledge base is conditional. His question whether the file is too long is answered in chat and not acted on: he asked it as a question.

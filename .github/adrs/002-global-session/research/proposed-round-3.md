# Proposed research, round 3: the global session, as you meant it

Written 26 December 2026, after your notes on the guide. It waits for your yes. Nothing here is built or run.

## What I got wrong

Your notes say it plainly: "this seems wrong to my intent", "a lot of things are wrong". These are the wrong turns, mine:

1. **I compared two things where you wanted three.** You wanted (1) a wrapper on `claude -p` with extra flavours and all batteries included, (2) Claude directly with all batteries included, and (3) a custom harness, perhaps in the way Hermes uses Claude as a backend. I had (1) and (2) built, and left (3) to a side session that never became part of the comparison.
2. **I crippled (1).** It was built with no tools at all, on the idea that limits should be code. You did not ask for that: "why no tools? we dont need to restrict it".
3. **I tested with the wrong models.** The real runs used Haiku and Sonnet, to save your plan. You would run the global session on Opus 5.6 or Fable 5.2, always, with cheaper models underneath for the small decisions. So the result "B failed 5 of 9, then passed 7 of 7" says little about what you would actually run.
4. **I reported a comparison without a winner.** "what are the results of the ab test? which one are we winning?" The honest answer today: on what was tested, (2) is ahead; and what was tested is not what you asked for, so there is no result yet.
5. **I built setup and commands where you want it simply there.** A `ph setup --lead`, a `ph lead` command, a command to choose the version. You want the global session open whenever ph runs, and the choice to be a setting.
6. **I explained commands in isolation.** "i need practical not theoretical".

## Where the three stand today

| | What exists | What is wrong or missing |
|---|---|---|
| **1. A wrapper on `claude -p`, batteries included** | A program in ph that keeps the state and the screen, and asks `claude -p` for each thought. 1,233 lines. It draws your sessions live beside the talk | Its model has no tools. No subagents, no web, no cheaper models underneath. Tested on Sonnet only |
| **2. Claude directly, batteries included** | Claude Code itself in a pane, with instructions and hooks from ph. 267 lines. It has subagents, the web, your skills | It needs a setup step. Its picture of the sessions is ph's lists, not its own. Tested on Haiku and Sonnet only |
| **3. A custom harness** | Not built as a global session. The harness session has: a harness that checks work a worker cannot fake (about 2,700 lines, finished), a comparison of ten other tools with a scripted model (the part with a real model never ran), and a page of three sizes it could take. Hermes and OpenClaw are installed in a sandbox by another session and were never run | Everything that makes it a global session in ph. And the question you raised: can it use Claude on your plan as its backend, as Hermes can |

## What the research would answer

Six questions. Each ends in a page you can read and a number you can compare.

**R1. Which of the three is best at the job you actually do?** The test is a scripted day with stand-ins for the sessions. Each candidate runs it on **Opus 5.6**, as you would. Measured: what reached you and how late, what it got wrong, requests, tokens, and how much came from the cache. One table, one winner per row.

**R2. How is it made cheap?** Your note: it has to be "context efficient, cache efficient, and token efficient", with "cheaper subagents in parallel not run by the orchestrator". Three designs on the same replay: the strong model reads everything; the strong model with Haiku underneath that decides what is worth its attention; plain rules in ph with the strong model called only when a rule cannot decide. Measured: cost of the day, and what each one missed.

**R3. What is the custom harness, and what does it rest on?** Run Hermes and OpenClaw for real, in their sandbox, on the same replay: how each keeps memory, hands out work, and decides what to tell its person. And settle the backend question: which of them can think through Claude on your plan, through what, and at what loss. *My reading of your note is that you mean a harness of ours that calls Claude through such a bridge, in the way Hermes does. You wrote "claude with d2d or such as backend" and I do not know what d2d is: tell me, or I take it as "any bridge that uses your plan".*

**R4. What is the working hierarchy?** From your note: one global session; under it a main session for each project, which runs that project's features with its own workers; and a few sessions you read directly. I write this down with who starts whom and who reports to whom. Then the questions it raises: does the global session speak to workers ever; can there be two global sessions; what is pinned on a dashboard pane (open decisions, what waits, what is promised).

![The hierarchy: you, the global session, a main session per project, their workers, and a dashboard pane](pictures/hierarchy.png)

```mermaid
flowchart TD
    You["You"] --> G["The global session"]
    You -.->|"reads directly, sometimes"| P2
    G --> P1["Main session: ph"]
    G --> P2["Main session: 2D engine"]
    G --> P3["Main session: harness"]
    P1 --> W1["Workers: viewer, tests, guide"]
    P2 --> W2["Workers"]
    P3 --> W3["Workers"]
    G --- D["Dashboard pane: open decisions, who waits, what was promised"]
```

**R5. How is it simply there?** Open whenever ph runs, with no setup step, and every agent knowing how to work with it. What ph can put in place by itself while it runs (a file agents read, a hook, a line in their instructions) and what truly needs a one-time change to your agents' settings. And the choice of version as a setting.

**R6. Where do the files and the mandate come from, and are they the best way?** You are "not super convinced of all these files" and "not convinced" by the mandate. For each: which other projects have the same thing, how they load it, and what else they do. Hermes, OpenClaw, Claude Code's own memory and permissions, Codex's approvals, and a knowledge base in the style you named (Karpathy's). The knowledge-base project of yours is noted as the later home for this, not built here.

## The design decisions you would then review

Not decided now. Each gets the evidence from above and a recommendation, with the option that loses:

1. Which of the three is the global session, or which parts of each.
2. Which model runs it, and which run under it, and who decides what reaches it.
3. Whether it is always open, and where it sits on the screen (a pane, with a small panel beside it).
4. The hierarchy: global, project mains, workers; and whether a second global session ever exists.
5. What it may decide for you, and how that is written down (the mandate, or what other tools do).
6. What it knows and how that is loaded (files, a knowledge base, both).
7. What agents are told about it, and how, with no setup.
8. What the dashboard pane shows.
9. What it costs you in a day, and the limit you want on that.

## What I need from you

- **A yes to the six questions,** or which to drop or change.
- **Real runs on your plan with Opus 5.6:** I ask for up to 120 short runs in all (three candidates, three designs, the replay, with repeats).
- **Running Hermes and OpenClaw** where they are already installed. No new download.
- **What "d2d" is.**

## What you get, and when

One page of results with a winner per row, in the terms of your day; the hierarchy as it was last night and as proposed; and a proposed ADR with the nine decisions. I would run R1 to R3 first, in parallel, and R4 to R6 as desk work beside them. The first page of results within a few hours of your yes.

What is already built stays in the staging copy and is not thrown away: the parts in ph that all three stand on (being woken, saying "needs you", delivering a message, the lists) are used by every candidate.

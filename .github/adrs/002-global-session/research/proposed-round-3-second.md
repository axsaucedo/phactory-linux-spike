# Proposed research, round 3, second proposal: the global session

Written on 2026-12-26 after your notes on the first proposal. You wrote "review and re propose", "which 6 questions", and that topics we explored in parallel were missing. This page replaces the first proposal. It was written from an inventory of all 75 topics, not from memory. Nothing in it starts before you say yes.

## The nine questions

1. **Which shape leads?** Four candidates on the same scripted day, with today's master session as the baseline.
2. **How does it start and hold the others?** A project's main session, and its workers: in a pane, headless, or in the background and opened when wanted.
3. **What happens to sessions that stand idle?** Stop, reuse, start again, and what you see meanwhile.
4. **How do the others orchestrate?** Claude's subagents and agent teams, Codex, Hermes, OpenClaw: read thoroughly and run.
5. **Does this need an orchestration framework,** or is a well-set main session enough?
6. **How does it act for you?** One place that answers approvals, and the mandate looked at again.
7. **What reaches you?** Notices, what it may hold back, pinned decisions.
8. **What does it know, and what does it cost?** Notes, your knowledge bases, context, cache, tokens, which model sits where.
9. **How is it there?** Always open, no setup, a setting and not a command.

![The nine questions on the hierarchy you confirmed](pictures/round-3-questions.png)

```mermaid
flowchart TD
    you[You] --> g[The global session]
    g --> q1{{1. Which shape leads?}}
    g -->|2. pane, headless or background?| m1[Main session of project A]
    g -->|2. pane, headless or background?| m2[Main session of project B]
    m1 -->|2. subagent or session?| w1[Worker]
    m1 --> w2[Worker]
    m2 -->|3. idle: stop and reuse?| z[Stopped main session]
    g --> q4{{4 and 5. As others do it, or a framework?}}
    g -->|6. says yes for you| a[Approvals in one place]
    g -->|7. decides what reaches you| n[Notices and pinned decisions]
    g --> k[8. What it knows and costs]
    g --> h[9. Always there, no setup]
```

## What changed from the first proposal

- The orchestration itself is now questions 2 to 5. The first proposal only touched it.
- Today's master session is a candidate in question 1. You asked for something "even better" than it, and it was never compared.
- The bridge to Claude for a custom harness is A2A. I had misread it.
- 39 topics of the inventory were not in the first proposal. Each is now in a question or in "Left out, and why" below.
- 6 things you raised were dropped without a word to you. They are named in "Dropped, and where each is now".

## Each question

### 1. Which shape leads?

**The candidates.** (a) An ordinary Claude Code session with your present habits: the baseline. (b) Claude Code itself, set up as the global session. (c) A wrapper of ours on `claude -p`, this time with all its tools: you asked "why no tools?". (d) A custom harness in the manner of Hermes, with Claude as its backend over A2A, or over the bridge that Pydantic's harness already has.

**Known.** (b) passed 7 of 7 scripted lines on Sonnet. (c) passed 4 of 5 with no tools, then 3 of 3 on the line that failed. (d) is not built. No winner was ever named, because the three were never run on the same day's work.

**What would be done.** A night with many sessions is first written down as a case: what waited, what was approved pane by pane, what was missed. Then each candidate runs that case in throwaway repositories. Sonnet, as you allowed; one line again on Opus 5.6 to see if the model changes the ranking.

**You get.** One table: per candidate, what it handled, what it missed, what it cost, and which I would pick and why.

### 2. How does it start and hold the others?

**Known, from the meta-harness work.** A headless run lives on when its pane closes, but nobody can open it while it runs. A pane gives one way to see, answer and stop, costs about 56 MB an agent, and dies with a restart of ph. A background session (`claude --bg`, opened with `claude attach`) survived its pane, ph and its own supervisor being stopped, and opens in a pane when wanted: tried with a scripted model only. Built-in subagents start in 20 ms and die with their parent. A row in ph for a session with no pane exists as a plugin, fed by made-up sessions.

**Not known.** Which of these is right for a main session and which for a worker, with a real model. Where the row for a background session gets its real data.

**What would be done.** The same small job run 3 ways for a main session and 3 ways for a worker, with a real model: pane, headless, background. For each: can you see it, answer it, stop it; does it survive a restart of ph; what does it cost. The `detached` row is fed from real sessions.

**You get.** A recommendation per level, and why, with the cases where the other way is the exception.

### 3. What happens to sessions that stand idle?

You raised this on the 20th as "active, paused and dormant" and again today. It was dropped the first time.

**Known.** An idle session asks the model nothing. Coming back takes a quarter of a second. Another tool, cmux, already stops idle agents and brings them back when looked at. Stopping an agent does not stop what it started, in 7 of 9 tools. Two sessions may write into one Claude conversation, so the first must be gone before a restart.

**What would be done.** One main session is stopped and started again 3 ways: left idle, stopped and resumed, stopped and replaced by a fresh one that reads a handover. Measured: what it still knows, tokens, time, and what is left running behind it.

**You get.** A rule for when a main session is stopped, who starts it again, and what its row shows meanwhile.

### 4. How do the others orchestrate?

**Known.** Read for 10 tools. Subagents of Claude and Codex were run with a scripted model. Claude's agent teams were never run; in one measured team 13% of the input went into notices that a worker is idle, and team members stop when their lead is resumed. Agent teams can open their members in panes by talking to tmux, so a small translator could make them ph panes. Hermes was run once with a scripted model. OpenClaw was never run.

**What would be done.** Each is read thoroughly from its documentation, then run on the same small case of one lead and three workers: Claude's subagents, Claude's agent teams, Codex's, Hermes, OpenClaw. Written down for each: how work is handed out, how a worker reports, how the lead learns that one is stuck, what an idle worker costs, what survives a restart.

**You get.** One page per tool and one table across them, with what to take.

### 5. Does this need an orchestration framework?

This is its own question, as you said. It is answered last, from 1 to 4.

**The three answers it could have.** No: a main session with the right instructions and ph's commands is enough. Partly: a small program of ours that holds the state the model forgets (who works on what, what waits) and leaves the thinking to Claude. Yes: a framework of someone else's under the global session.

**Known.** 8 of 10 tools believe a worker that says "done"; the 2 that do not run a check of their own. A rule written in a program held where a sentence in the instructions did not. Both point at "partly". That is my reading, not a result.

**You get.** A recommendation with the option that lost and what would change my mind.

### 6. How does it act for you?

**Known.** You are "not convinced" by the mandate. Copilot hands a question to a port, which you named as a way to answer approvals in one place.

**What would be done.** Read how Hermes, OpenClaw, Codex and Copilot let a person delegate a yes. Try one place that answers both kinds: a permission prompt of an agent, and a session that says it needs you. Propose again what replaces or keeps the mandate.

**You get.** A proposal with 2 options and a trial you can use in `ph --dev`.

### 7. What reaches you?

**Known.** Six notification changes are built and wait for your judgement (card 89). The records contradict each other: one says the global session never holds anything back, your notes say it decides what is brought to you.

**What would be done.** The night's case from question 1 is replayed for notices alone: what a cheap model underneath would have passed up, held, or answered itself. A dashboard pane with pinned open decisions is drawn and tried. The dependency check automation reports to the global session as the trial.

**You get.** The count of what would have reached you, and the pane to look at.

### 8. What does it know, and what does it cost?

**Known.** Claude Code sends 53,389 bytes before the first word in an empty home. The wrapper made 3 times fewer requests in a run. The built versions keep 5 notes files and know of no knowledge base. Three spikes were never run: what a day costs in tokens, what a real model still knows after a long day is shortened, and reaching the global session by one line from anywhere.

**What would be done.** Those 3 spikes are run. One day's cost is measured with Opus on top and Haiku or Sonnet underneath, against Opus everywhere. Where the notes come from and how they are loaded is written down against how Hermes and the Markdown style you named do it. The link to your knowledge bases is a list in its instructions: you say which bases.

**You get.** Cost per day for each arrangement, and a short page on memory with a recommendation.

### 9. How is it there?

**Yours already, so not researched:** open whenever ph runs, no setup step, a setting and not a command. These go straight into the design.

**Still to answer.** Whether it enters ph as a plugin or as a part of ph. Whether the map of the fleet sits beside it. Whether a row can open the full record of a subagent: you asked for "the trace of everything" on the 25th and it was dropped. The records are on disk already.

**You get.** A recommendation on each, and the trace view sized in lines.

## Dropped, and where each is now

| What you raised | Where |
|---|---|
| Better than your master session | Question 1, as the baseline |
| Codex, Copilot, another endpoint or a local model in the mix | Question 8: read what each plan allows a program; one candidate tried with one other model. Or I say plainly that the first version is Claude only |
| The full trace down to sub-subagents | Question 9 |
| Active, paused and dormant sessions | Question 3 |
| The link to your knowledge bases | Question 8 |
| A "slow brain" that reflects beside you | Left out, below |

## Left out, and why

- **The slow brain.** A project of its own. A first trial could be one automation that reads the day and proposes. After this round.
- **An agent that finds past sessions.** ph already searches sessions. Not part of the global session.
- **Notifications on your phone.** You said "not for now" on the 23rd.
- **Your knowledge-base project.** You said later.
- **More than one global session.** You said probably not.

## One thing you were never shown

**`claude -p` may change.** Its documentation says a later version starts in a bare mode by default, and that mode cannot use your subscription. Candidates (c) and (d) stand on it. Question 1 weighs this.

## What it takes

- **Runs on your plan:** questions 1, 2, 3, 4 and 8 use real models. Sonnet unless said.
- **Installs:** Hermes and OpenClaw, into `./tmp` of a worktree, run in a home of their own. You wrote "yes" and "try them" on this; I read that as your approval of these two installs and name each before it happens.
- **Order:** 4 first, since reading and running the others informs 2 and 3. Then 2 and 3 together. 1 after them, on what they found. 6, 7 and 8 beside these. 5 and 9 are written last.
- **Workers:** one per question, Opus 5.6 or Sonnet 5.6, each with its own report in `research/`. I merge and write the findings.

## What I need from you

1. **Yes to the nine questions,** or what to cut or add.
2. **Question 1, candidate (d):** build a small custom harness for the comparison, or judge it from running Hermes with Claude behind it? I recommend the second: it answers the question without 1,000 lines we may throw away.
3. **Which knowledge bases** the global session may read, and whether it may write to any.

## After your notes, 2026-12-26 10:24 UTC

You read this page and wrote "ok proceed with this". What they change:

- **A tenth question: the global session runs your ph screen.** Which sessions are open in tabs and grouped, and which run hidden in the background, still found by search and opened when wanted. You wrote that your tabs are cluttered and that it should be "the master controller of my ph viewer for the human". With it comes how it keeps track: a database or not, and which pattern, such as reconciliation.
- **A principle for all of it:** as much as possible goes through the agent's own loop and not through hard-coded parts. Tools are there to help it, for debugging and deep dives. They are built when needed, tested, and kept clear.
- **Question 3 grows, and stays simple:** which session is the main one of a project, when a new one is started and when the previous one is continued, and when one is marked idle. Only what is actually needed.
- **Question 5:** spikes on building our own, not only a reading.
- **Question 6:** the mandate is "not a bad idea". The work is to see how other frameworks do it and not to reinvent it.
- **Question 7:** the global session receives the notifications and decides what is shown to you. More signal may then come in, since it cuts it down to what matters.
- **New, beside the questions:** how the automations and the other parts already built are used by the global session, and what in them needs mending or extending.
- **For later, noted:** the global session as the way ph itself is improved. You will orchestrate development with it and want key capabilities for that.
- **`claude -p` changing:** fine, we update when it does.
- **Your three answers:** the questions stand with these additions; candidate (d) is judged both ways, a small harness of our own and Hermes with Claude behind it; any knowledge base may be read.

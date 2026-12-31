# Proposed ADRs for the global session, after round 3

Written on 2026-12-26, after your notes on the full report. Every decision here is **proposed**. You have decided none of them unless a line says "you decided".

**On this page:** [at a glance](#at-a-glance) · [in practice](#in-practice-with-your-projects) · [how to read it](#how-to-read-it) · decisions [1 shape](#1-what-the-global-session-is-made-of) · [2 framework](#2-whether-it-needs-an-orchestration-framework) · [3 done, stuck, asks](#3-who-says-that-work-is-done-stuck-or-waiting-for-you) · [4 pane or background](#4-how-a-main-session-and-its-workers-are-held) · [5 life of a main session](#5-the-life-of-a-main-session) · [6 folders](#6-folders-and-worktrees) · [7 waking](#7-what-wakes-it-and-how-often) · [8 what reaches you](#8-what-reaches-you) · [9 sidebar](#9-what-the-sidebar-is-for) · [10 acting for you](#10-how-it-acts-for-you) · [11 what it knows](#11-what-it-knows) · [12 models](#12-which-models) · [13 screen](#13-your-screen-and-how-you-see-what-runs) · [14 always there](#14-how-it-is-simply-there) · [15 parts you have](#15-automations-and-the-other-parts-you-have) · [16 later](#16-left-for-later-on-purpose) · [where is what you asked](#where-is-what-you-asked) · [what to build first](#what-to-build-first)

## At a glance

| # | Decision | Recommended |
|---|---|---|
| 1 | What it is made of | Claude Code itself, set up, in the pane behind the φ. The wrapper stays as the second choice, one setting away |
| 2 | A framework | None. A small program holds six things that a model forgets or may not decide |
| 3 | Who says "done" | A session ends its work with a call: done, stuck or asks. A claim of "done" needs a check |
| 4 | How main sessions run | Your picture: out of sight, watched, brought to you when you must act. First as a hidden ph session, and in Claude's background for work that must outlive ph |
| 5 | Their life | Continue by default. Stopping is free. Five defaults in place of the six rules |
| 6 | Folders | Main session at the top of the repository, workers in worktrees, told in two sentences. No mechanism |
| 7 | What wakes it | At once for what stands still, gathered for the rest. A cheap model reads endings, it does not guard the door |
| 8 | What reaches you | All to the global session. Fixed rules it cannot lower. What blocks work is asked alone, and again as it ages |
| 9 | The sidebar | Your proposal: the list of what needs you and what stalled. The sessions become one line at the bottom |
| 10 | Acting for you | A yes under the mandate at once. "As you" only for lines that you mark so |
| 11 | What it knows | Three notes files, a map of your knowledge bases, your words logged by the program |
| 12 | Models | Opus on top, Haiku underneath, Claude only at first |
| 13 | Your screen | A tab only for what you use. One picture of all that runs, and a page with a subagent's full record |
| 14 | How it is there | Opens with ph, a setting and not a setup, part of ph and not a plugin, called "global" |
| 15 | What you have built | Used as it is. Five small mends |
| 16 | Later | The slow brain, the session finder, ph improving itself, your phone, a second global session |

```mermaid
flowchart TD
    you[You] <-->|talk| g[Global session: Claude Code on Opus]
    list[Sidebar: what needs you, what stalled] --> you
    g -->|looks, starts, tells, says yes| ph[ph: state, waking, rights, list, log]
    ph -->|wakes it: at once or gathered| g
    ph -->|fixed rules and repeats| list
    g -->|adds, never removes a fixed one| list
    h[Haiku: reads screens and endings] --> g
    notes[Rules, tasks, log, map of your knowledge bases] <--> g
    ph --> m1[Main session of project A, hidden until needed]
    ph --> m2[Main session of project B, hidden until needed]
    m1 --> w1[Workers in worktrees]
    m2 --> w2[Workers in worktrees]
    m2 --> bg[Long work in Claude's background]
```

## In practice, with your projects

You asked for "practical not theoretical". This is one day as the design would have it. It is a drawing: nobody has run it.

1. **08:55.** The 2D engine's main session has a proposal ready. It ends its turn with a call: "asks: may round 2 start as proposed?". Its row goes to the top of your sidebar with its age. The global session is woken at once.
2. **It reads the mandate.** A plan that downloads and spends nothing is line 1, so it says yes at once and you see "yes given under line 1". If the plan has a download, it is yours: you get one question, alone, with what a yes and a no change.
3. **09:15.** You have not answered. It is said once more, and then each hour.
4. **Meanwhile** two workers of the harness project finish. That wakes nobody at once: the two ends are gathered and read together.
5. **You say "show me the engine".** Its main session, which ran without a tab, opens in front of you. You type to it, close it, and it runs on.
6. **You say "I am leaving".** The global session asks for every yes it will need, shortens its own conversation, and keeps the Mac awake while something works.

## How to read it

- Each number says how we know it. **Measured:** somebody ran it and counted. **Worked out:** calculated from measured numbers. **Read:** from documentation or source. **Guess:** mine or a worker's, mostly sizes.
- Reports are named by a letter and stand in `../research/round-3/`: **Q1** which shape, **Q2** holding and idle sessions, **Q4** the other tools, **Q6** approvals, **Q7** what reaches you, **Q8** cost and memory, **Q10** screen and state. Other records are named in words, and [the last table](#the-records) says where each one is.
- **Most runs were done once or twice,** on made-up sessions with tidy screens. Where that weakens a point, it says so.
- **Question 9 of round 3, "how is it there", never got a report.** The full report did not tell you. Decision 14 is reasoned from older records and says so.

---

## 1. What the global session is made of

**The question.** Which program thinks and talks behind the φ? It comes first, since it sets how much we build and look after.

**What you said,** all on 26 December. On the guide: "I was hinting that i wanted to have my own harness on this?" and "why no tools? we dont need to restrict it". On the full report, at "What is weak in this research": "whats teh insights on the harness?" That note is answered here, in full.

**The options.** All but the last two took the same made-up case: 4 projects, 12 sessions, 6 requests, scored of 51 (Q1, measured).

| Option | In one line | For | Against |
|---|---|---|---|
| A. An ordinary session | A plain Claude Code session | Nothing to build | 34 of 51. Good or bad by luck: with the same words it once read 13 screens and once 4 |
| **B. Claude Code, set up** | Claude Code with one page of text, a few hooks and its rights | 49 and 49.25. 278 lines, built. Typing, scrolling, breaking off, subagents, web and your skills come for nothing | Its conversation grows. It follows Claude Code's changes. Claude only |
| C. The wrapper with tools | Our program keeps state and screen, and asks `claude -p` afresh for each thought | 49 and 50.5, the best single score. Cannot get worse as a talk grows. Your words are logged by the program | 1,291 lines, built. Every comfort of typing is ours to build. A later `claude -p` may start in a mode that cannot use your plan (read) |
| D. A harness of our own | Our loop, our rules, any model | Cheapest on the case, 0.33 dollars, and the limits are code | 46.75 as a 109-line trial. 1,000 to 1,300 lines for daily use (guess), most of it a screen, login and upkeep: "that is version C again" (Q1) |
| E. Hermes, with Claude behind it | A finished agent program that asks Claude for each step | Memory, a board and chat are there | 20 of the 26 points it was asked for: it ran out of allowed runs after 2 of 6 requests. A second system with its own memory, rights and updates |
| F. A harness that reaches Claude over A2A | The bridge you named | Would let any agent stand behind it | **Not researched,** see below |

### What we know of a harness, form by form

| Form | What happened | What it teaches |
|---|---|---|
| **The wrapper without tools** (night of 25 December) | With Sonnet it passed 4 of 5 lines, and the fifth after a mend. It needed 2.4 requests a run where Claude Code needed 7.8, and 5,400 new tokens against 24,000 (measured, comparison of that night) | Asking afresh each time is cheap and forgets nothing. But what the program leaves out, the model never sees: that was its one failure |
| **The wrapper with tools** (26 December) | The fewest mistakes of all five (Q1) | You were right about the tools. The change was a few settings, one sentence and the page of text |
| **Our own small loop** (109 lines) | The program reads every screen for every word of yours, then asks Claude once. 0.33 dollars for all 6 requests against 0.54 to 0.58 for B. It ran 47 commands for one overview (Q1, measured) | Looking can be done by a program and judging by the model. With 13 sessions that works, with 60 it breaks (guess) |
| **A leading loop through ph on a cheap model** (257 lines, stand-in agents) | A scripted day for about 1 cent, and nothing while idle. It once answered another session's question by quoting words you had said about something else. A rule in the program stopped that; the sentence in its instructions had not (measured, meta-harness trial) | Rights belong in the program, whatever the shape. And it could only repeat what its agents said: it had no way to look whether it was true |
| **The same loop on Pydantic's library** | 62 lines in place of 61, 27 more packages, 2.5 s to start in place of 0.1 s (measured) | A library does not make it smaller. It brings trimming, limits and other makers' models, for the day we need them |
| **Pydantic's harness with the real Claude Code as its model** | Its page says so, for your own use only (read) | This is a bridge that exists for "our harness, Claude's brain, your plan". Nobody here ran it |
| **Hermes with Claude behind it** | Each step of its loop was one run of `claude -p`, through a small bridge we wrote. **That was not A2A** (Q1) | It works, and a request costs many starts of Claude |
| **The runner that a worker cannot fool** (2,700 lines, finished) | 8 of 10 tools believed a model that said "done" and had done nothing. This one did not (measured, scripted model) | Worth keeping as a tool for one job with a check. It never talks or thinks, which is why it felt shallow |
| **The first harness that hands out checked work through ph** (366 lines) | A worker that says "done" while its check fails is sent back by the program (scripted model only) | The same lesson, already joined to ph. No real model ever led with it |
| **Claude's subagents, agent teams, Codex, Hermes, OpenClaw** | All five hand out work by one tool call with a written brief. None has a planner in the program (Q4) | A harness of ours would have no secret to add there. What it could add is around the loop: see decisions 2 and 3 |

**On A2A, plainly.** The records hold one line on it: a task can stop at "input required" and the caller sends another message (read, Q6). By its nature it is a way for two agents to talk, not a way to use Claude as the brain of a third. Claude Code would need a small server in front of it that speaks A2A. That is my reasoning. Nobody has looked for one, or tried it.

**The trade-off.** You give up a program that is wholly yours: B changes when Claude Code changes, runs on Claude only, and its talk grows. You gain a quarter of the code and a finished interface. The parts that would make your own harness worth having (rights, waking, the list, the log) go into ph, where every shape can use them. So moving to C or D later costs a setting and a screen, not a restart.

**Recommended: B, and keep C built and unused until B has had two real days.** B and C tie; half a point means nothing (Q1). B wins on 278 lines against 1,291. What made the difference was the page of text and not the shape: without that page the B in ph today scored 9.5 and 9 of 16 on "what is running" (Q1, measured).

**When a harness of your own becomes right:** a long day makes B worse and C's bare screen bothers you; or you want another maker's model on top; or Claude Code takes away something we stand on.

**Not known.** Whether B gets worse over a long real day, as your master session did. Two real days of use show it for nothing; the made-up version is about 40 runs (guess). Whether A2A or Pydantic's bridge gives anything that `claude -p` does not: about half a day to read, and one small trial for each (guess). The one who scored Q1 also wrote the page and the checklist, so it shows "does what it is told", not "would think of it".

**What it takes.** 31 lines of text into the φ session, and the line that tells it not to look taken out. **But not as the full report proposed it:** that page still holds the six rules you did not accept. Decision 5 replaces them. The changed page needs one more pass of the same case, about 6 requests.

---

## 2. Whether it needs an orchestration framework

**The question.** Is a well-set session enough, or must something else run the sessions beneath it? You called this "a big question potentially".

**What you said.** 26 December: "i would like a lot to be leveraged through the actual agent loop, as opposed to hard coded stuff. the tooling should be to augment and aid". On describing the tabs: "spike to see if this is a reconciliation pattern or something one off, i'd lean towards the latter".

| Option | In one line | For | Against |
|---|---|---|---|
| A. Only the session and its text | No program of ours at all | Simplest. All in the agent's loop | Where text gives way was seen: Sonnet checked claims of "done" in one run and not in the next (Q4). An own rule was broken by a model quoting you (meta-harness trial) |
| **B. The session, and a small program for what a model forgets** | ph holds a few facts and rights, the model does all judging | Keeps your principle. Most of it exists in ph | Each part has to be earned, or it grows |
| C. A framework of someone else | Hermes' board, OpenClaw, or an orchestrator app | They check their table every 60 s against what really runs, and take work up again after a crash (Q4) | Hermes was not better at your case and needed a bridge to see your sessions (Q1). OpenClaw needs over 60 source files for its subagents alone (read, Q4). One orchestrator app delivered one report up to 51 times (read) |
| D. A wanted state that ph enforces | You write how things should be, a loop keeps them so | Repairs itself | It fights your hand: a tab you closed was open again within a second (measured, driving ph from a program) |

**What the small program holds,** and why a sentence was not enough:

| # | It holds | State |
|---|---|---|
| 1 | What is open and how it is, true at every moment. No database: ph answers it, and which session is the main one is one line for each project in a notes file (Q10) | Built, but for that line |
| 2 | Waking the global session when something happens | Built. Gathering is decision 7 |
| 3 | The list of what waits for you, which a later event cannot cover up | Half built, decisions 8 and 9 |
| 4 | How a session ended: done, stuck or asks | Half built, decision 3 |
| 5 | What it may do and say yes to, and a record of each yes | Built, decision 10 |
| 6 | Your words, written down as you say them | Missing, about 10 lines (guess, Q1) |

**The pattern.** The model looks, compares and acts at set moments: when you speak, when something happens, when you come back. Between them your hand wins (Q10). Arranging many tabs is a one-off order, `ph apply`, built today. It put 15 sessions back in 0.5 s, and doing it twice did nothing (measured, fake agents).

**The trade-off.** You give up self-repair: if a session dies in the night, it comes back only when the global session notices and acts. You gain that nothing undoes what you do, and that there is no second truth beside ph.

**Recommended: B.** The same page of text took 5 different set-ups to 13.5 to 16 of 16 on "what is running" (Q1, measured). The orchestration sits in the words and the loop.

**Not known.** Workers that hand work to each other for days, and 60 sessions at once. Only use will show it.

**What it takes.** Parts 3, 4 and 6, sized in their own decisions. One more rule from the other tools: a limit on wake-ups in a row with nobody there. Hermes looped 27 times in 53 s without its brake noticing, since every result was called "completed" (measured, through a mistake in the trial's own script, Q4). About 10 lines (guess).

---

## 3. Who says that work is done, stuck or waiting for you

**The question.** When a session ends its turn, how do ph and the global session know what kind of end it was? This is the fault behind both cases in which you were not told.

**What happened.** Stops reached the person late: a session asked in words, ended its turn and looked idle. You: "this is where it's bad".

| Option | In one line | For | Against |
|---|---|---|---|
| A. Its last words | As today when nothing is called | Nothing to do | In Claude's subagents, Codex, Hermes and OpenClaw a worker that wrote "I am stuck" counted as completed or ok (measured, Q4) |
| **B. A call: done, stuck or asks** | The session says how it ends; `ph needs "why"` is that call for "asks" | 8 of 8 that ended waiting said so, and none of 12 finished ones did (measured, 20 short real runs) | A session can forget. Long sessions were not tried |
| **C. A cheap model reads the last words** of an end without a call | Catches the forgotten call | Right 16 of 20 times on the last message alone (measured) | Wrong 4 of 20 times. So it may put something on your list, never take it off |
| D. The program refuses an end without a call | A reminder, as on Hermes' board, twice at most | Nothing ends silently | It costs a turn each time. A silent but right worker was counted as crashed there (measured, scripted, Q4) |

**And who checks "done"?** Its own word (simple, and 8 of 10 tools fell for a false one), the global session that looks (in Q1 it found "40% faster" without a results file, both times), or a check that the worker cannot change (the finished runner does that).

**The trade-off.** You give up a little of each session's freedom: every brief ends with "say how you end". You gain that a question can no longer pass for a finished turn.

**Recommended: B with C behind it.** For "done": a brief names its check, the global session looks for the proof before it repeats a claim, and a job with a clear check and no person near may go to the finished runner. Three decisions of the harness session waited for your word and were on no card. They fit here, and I recommend all three: borrow the loop (decision 1), let a check decide what is done, and hold a worker back with the system's sandbox and not with rules on words.

**After a crash** the state is "unknown, look first" and not "failed". Hermes, OpenClaw and Claude all say it that way (Q4).

**Not known.** Whether long, real sessions call it. That can be counted from ph's own log after a week: ends with a call, ends without, and questions found later. Whether the runner works with a real model: its trial is ready, limited to 10 dollars, and waits for one command from you.

**What it takes.** "asks" exists. "stuck" and "done, proof is here" need two more words for the same command, about 30 lines (guess). The cheap reader is part of decision 7. A paragraph for the skill that every agent gets.

---

## 4. How a main session and its workers are held

**The question.** Does a project's main session sit in a tab, or does it run out of sight and come to you when needed? **This is open.** The report favoured a pane, and you did not accept it.

**What you said.** 26 December, on the report's line "Your picture is the second": "so why not the second? i feel like we should be able to understand what is running. perhaps through a viz or panel or etc. But the global sess should tell us what's there" (typos mended). And earlier: "as long as its running, and the main session is monitoring it [...] and bring it as an attach session for whenever the user needs to action it".

**The honest answer to "why not the second?"** Because each way was tried once, and in that one run the pane had fewer gaps. That is thin. And after a restart a pane brings the conversation back and **not the work that was running**.

| | A. A pane in a tab | **B. A hidden ph session** | **C. Claude's background, attached on demand** | D. Headless, `claude -p` |
|---|---|---|---|---|
| In one line | As today | The same session with no tab, opened when you or the global session want it | Claude's own supervisor runs it; `claude attach` opens it in a pane | A run with no screen |
| You see it | Tab and row | Row, no tab | Row, if ph is fed from Claude's list | No |
| It asks | With the question and its choices | The same | "blocked", with the words | Only as its last text |
| Answered by the global session | Yes | Yes | After opening it; ph refuses to type to a row (read) | With a second command |
| Restart of ph | Conversation back, running work cut | The same | **Goes on.** One finished its job a minute later | Cut, 2 of 2, nothing committed |
| Agents | All | All | Claude only, marked as a preview by its maker | All |
| Memory | 85 to 95 MB | The same | 85 MB, 20 for its helper, 34 more while open | 50 to 55 MB |
| Against | Clutter, which you named | Not built, about 80 lines (guess, Q10) | It made its own worktree and **pushed a branch unasked,** 2 of 2. It said "blocked" of a finished session 1 time of 2 | Nobody can look in |

Numbers from Q2 and Q4, measured, one run for each cell where no count is given.

**What your option needs to work well,** whether by B or C:

1. **A real row for a session without a pane.** A script of 23 lines fed the real rows into ph once (Q2). It has to become the source of the plugin `detached`, asked every few seconds. A row wakes the global session and counts as waiting like any pane (read, ph's protocol), so the "nothing wakes its starter" of Q2 falls away with it. Nobody has run that.
2. **The view of what runs:** decision 13. The global session tells you in words, the picture shows it.
3. **Opening and putting back:** going to the row opens it, closing the view leaves it running. For C this was seen in a ph pane (scripted model), and an answer typed there reached the same session (real model, Q4).
4. **Manners for C:** start it inside our worktree and say "do not push" in the brief. By the documentation it then stays there. Not run.

**The same for workers.**

| Worker | Held as | Why |
|---|---|---|
| Short, its result needed in this turn | Built-in subagent | Starts in 20 ms, wakes its parent, and dies with it (measured, scripted). You want these "sparringly" |
| Longer, or you may step in | Hidden ph session | Seen, answered, stopped in one way |
| Hours, must outlive ph | Claude's background | The only one that went on |
| One question, one answer | Headless | 10,000 tokens less at the start (Q2) |

**Two things to know.** `nohup claude -p` does not protect a worker: a restart of ph cut 2 of 2 (Q2). And no rule can force agents into one way, since a shell can always start another agent (measured, scripted). It is a habit to teach, not a wall.

**The trade-off.** With B you give up that work goes on through a restart of ph. With C you give up one way for all agents, and take on Claude's own ideas about git. Using B first and C for long work gives you your picture with the parts we know best.

**Recommended: your second option, in two steps.** Hidden ph sessions for main sessions and workers (B), and C for work that must outlive ph. **This departs from the report,** which wanted a pane or first another comparison. What you described needs no visible tab, and nothing in the trial spoke for the tab itself.

**Not known.** Which of B and C is better day to day. Whether C also lives on when the whole terminal is killed from outside. To settle it: two of your projects for two real days, one main session each way, counting cut work, wrong states and times you could not see what ran. About 10 more runs for C's manners (worktree, no push, a row that wakes) (guess). If restarts cut real work in those days, C becomes the normal way.

**What it takes.** Until B is built, one tab named `background` holds them: 12 tabs became 5 in the trial, with today's commands (Q10). `ph hide` about 80 lines. The feeder about 25 lines beside the 67 that are there.

---

## 5. The life of a main session

**The question.** When is a main session started, continued, branched, shortened, stopped and brought back, and by whom?

**What you said.** 26 December, on the six rules: "these rules sound quite random [...] let's be careful from being too prescriptive when we dont know yet the setup". In your notes on the report, at "The rules for main sessions": "ok where are they?" **Here they are, as a proposal.** The six are withdrawn.

**Did they come from research?** Partly. They came from one run of each case (Q2) and one trial of tidying (Q10). The "3 days" was a guess. So they are defaults to try and not validated rules.

**Your words for the states:** *idle* is running with nothing to do, and still active. *Inactive* is a stopped process whose conversation can come back.

### The five defaults, for the global session's page

```markdown
Defaults, not laws. His word goes first, and use your judgement.

1. Each project has one main session, and you know which it is: one line for each in tasks.md.
2. Go on with the one there is. If it is inactive, resume the same conversation.
3. Start or branch a new one when he asks, when the work is new, or when a history should stay apart. Tell it in a few lines what it must know.
4. Stopping an idle one is free if nothing runs behind it. Ask it first what it left running. There is no hurry: do it when you tidy.
5. After a restart, you look what was cut, and have it go on. Not every session for itself.
```

| Choice | Options | For and against | Recommended |
|---|---|---|---|
| **Going on or starting afresh** | Continue; fresh with a handover | Stopped and resumed knew 8 of 8, fresh with a handover 7 of 8 (Q2, measured once). Fresh is cheaper after a pause of more than an hour: about 0.12 dollars against 0.29 on Sonnet (worked out) | Continue |
| **A separate history** | Branch the conversation; fresh with a note; never | A branch keeps all it knew. Two lines may then both think they are the main one, so the line in the notes decides | Branch when you say so |
| **A long conversation** | Let it grow to about 400,000 tokens; shorten at 100,000; shorten in the evening | After two shortenings it knew 15 of 15 facts (Q8, measured). Writing 200,000 tokens again after a pause costs 1.60 dollars on Opus, after a shortening 0.23 (worked out) | At 100,000, and when you leave |
| **An idle one** | Leave it; stop it after N days; stop when tidying | Idle asks nothing of the model and holds about 85 MB. Coming back took 2.5 s (measured). Claude's background may stop one after an hour by itself and brings it back when opened (read) | When tidying, no number of days |
| **After a restart** | Each session looks; the global session looks | One place that looks costs less and can tell you once | The global session, as you said |

**Rule 5 that you did not understand** meant: do not stop a session while something it started still runs. That still matters: a program cut loose with `nohup` lived on and belonged to nobody, 2 of 2, and ph does not see it (Q2, measured). Killing an agent left its running command alive in 7 of 9 tools (measured, scripted). And before resuming, the first process must be gone: Claude lets two write in one conversation, Codex refuses.

**The trade-off.** Looser words mean that it will sometimes do it differently than you would. You gain that nothing is stopped or replaced by a clock.

**Recommended:** the five defaults, tried for two days and then changed from what went wrong.

**Not known.** Branching was **not researched**: what a branch still knows and costs. One trial of about 6 runs (guess). A safe restart, in which sessions first save and the same ones go on, is **not built**: about 100 lines (guess). Until then the global session does it by hand with `ph tell`, which now reaches 15 sessions in 0.3 s (measured, fakes).

**What it takes.** Text. Continuing, finding and resuming exist. A resumed session loses its name and its line of what it is about: about 30 lines to mend (guess, Q10).

---

## 6. Folders and worktrees

**The question.** Where does a main session run, who keeps the repository up to date, and do workers always get a worktree?

**What you said.** 26 December: "how do we think about these main sessions running on which folder, whether we expect it to always be top level repo, and to keep the repos up to date, and always run subsessions in worktrees [...] That's something that happens in github copilot, any new session that is started inside a project starts in a worktree. Probably not necessary as long as they just know that work happens on worktrees, and is coordinated via main session" (typos mended).

**This was not researched in round 3.** The table is reasoned from what other trials happened to show.

| Option | In one line | For | Against |
|---|---|---|---|
| **A. They know it** (your lean) | Two sentences in each brief: work happens in a worktree, the main session coordinates | Nothing to build. Your global instructions say it already | A session can forget. Nothing stops it |
| B. As Copilot, by your description | Every new session starts in its own worktree | No two can meet in one folder | Main sessions then see a copy and not the repository. Each worktree brings its own builds and disk. We did not read how Copilot cleans up |
| C. ph makes the worktree for a worker | `ph new --worktree NAME` | One command, always the same place, removed at the end | A mechanism before we know that A fails |
| D. No rule | All in one folder | Simplest | In 6 tools, three pieces of work in one folder read each other's numbers (measured, scripted, one case) |

**Who does what, proposed:**

- **The main session** sits at the top of the repository. It reads, plans, hands out and merges, and changes no files there but its notes.
- **It keeps the repository up to date:** a fetch and a fast-forward before each new worktree. If that fails, it says so.
- **A worker** changes files in its own worktree only, commits often, and does not push unless told.
- **Whoever merges removes the worktree,** after looking that nobody still runs in it.
- **The global session** touches no repository. It only asks a main session how things stand.

**The trade-off.** You give up a guarantee for simplicity. A forgotten worktree shows as two sessions changing one folder, which the global session can look for.

**Recommended: A, your lean.** Claude's own background sessions already make a worktree by themselves, in a folder of their choosing, and then pushed unasked (Q2). So the sentence also has to say **where**.

**Not known.** How often real workers forget. Count for a week: changes made at the top of a repository by a worker. If it happens more than once or twice, take C, about 40 lines (guess). Reading how Copilot and Codex do it: about an hour.

**What it takes.** Two sentences in the brief.

---

## 7. What wakes it, and how often

**The question.** Each thing that happens could wake the global session. Which ones do so at once, which are gathered, and does a cheap model stand in front?

**What you said.** 26 December, at "ph tells it when a session ends, asks or stalls": "how do we make sure that we batch these in some cases. also are we running these through a haiku for example before [...] i dont know if a few mini wakes is worth vs having a larger batched wake. Probably the latter because of the output tokens no?" (typos mended)

**The answer: yes, gather them. The output tokens are half of the reason.** One ordinary wake on Opus, by size of its conversation. Worked out here from Q8's measured averages for a turn (2.8 requests, 2,500 new tokens, 1,630 written) and its prices:

| Conversation | Reading it again | New text | Words written | Together |
|---|---|---|---|---|
| 30,000 tokens | 1.7 cents | 2.0 | 3.3 | 7 cents |
| 60,000 | 3.4 | 2.0 | 3.3 | 9 |
| 100,000 | 5.6 | 2.0 | 3.3 | 11 |

- **Below about 60,000 tokens the words cost more, above it the reading does.** Gathering saves both.
- **The first wake after an hour of silence is the dear one:** the cache is gone, and 60,000 tokens cost about 48 cents to write again (worked out). At night, events 90 minutes apart would each pay that. So it shortens its conversation when you leave.
- **Notices of small things add up.** In one run with Claude's subagents, 4 of the 7 requests of the leading session only answered notices, each 23,000 to 27,000 tokens (Q4, measured).
- **Seeing more together also judges better.** Haiku got 49 of 60 right in groups of 10, and 54 and 55 with the whole night at once (Q7, measured; the whole night is flattered, since it sees what comes later).

**A day, for 40 turns of which 25 are events** (worked out with Q8's sum, Haiku reading the screens, shortened at 100,000 tokens; the first two are Q8's, the third is mine and takes a gathered wake for an ordinary one, so it is on the low side):

| Way | Dollars a day |
|---|---|
| Every event wakes it | 5.4 |
| Haiku in front keeps 13 of 25 away | 4.4 |
| No Haiku in front, the 25 gathered into 6 wakes | 3.8 |

| Option | For | Against |
|---|---|---|
| A. Every event at once | Built. Nothing is late | Dearest. Many small talks with itself |
| B. Gathered by the clock, all of it | Cheapest and simple | A question waits for the clock |
| **C. At once or gathered, by kind** | What stands still is quick, the rest cheap. The rule needs no model | Two kinds to keep apart |
| D. Haiku in front decides if it wakes | Reads words, costs under 1 cent for a night of 60 events (Q7) | It "answered" the overload of the Mac itself in 3 of 3 replays, so nobody would have heard. One more part that can fail |

**Recommended: C, with Haiku as a reader and not as a guard.**

| At once | Gathered, up to 10 minutes or until the next "at once" or your next word |
|---|---|
| A session asks, needs you, or stands still | A worker or session finished |
| The Mac, the login, many sessions ending together | A turn with work still behind it |
| A failed run | A session opened or closed |
| Something you asked it to tell you | |

- **Haiku reads two things:** screens, for the global session, and the last words of an end without a call (decision 3). What it finds may raise an event to "at once". It may not drop one.
- **Hermes gathers too,** one notice when all workers are done. Its price was seen: a stuck worker is heard of only with the slowest. That is why kind decides here, and not only number.

**The trade-off.** You hear up to 10 minutes later that something finished. Nothing that stands still waits for the clock.

**This departs from Q7,** which put Haiku between the rules and the global session. Once events are gathered, keeping the same events away saves about 0.3 dollars a day more (worked out). That is not worth a door that can stay shut. Q7 itself said to drop it if waking proved cheap.

**Not known.** No run has compared many small wakes with one gathered wake. No group of a few minutes was tried: the made-up night was too thin. Trial: the same 25 events both ways on Opus, about 30 short runs (guess), or simply a real day with the count of wakes from ph's log. The 10 minutes are a guess.

**What it takes.** Today the wait ends at the first event, and all that comes during a turn is told together afterwards. New: the wait holds the gathered kind back for a set time, about 30 lines (guess). One mend: the state it is given changes every minute through "waits 12 min", which sends up to 3,300 tokens again with each message (read, Q8).

---

## 8. What reaches you

**The question.** What do you hear at once, what waits on a list, what is held back, and when are you told again?

**What you decided on 26 December.** "all notifications should go to the master session, except perhaps some obvious ones, like the master session notifications and perhaps main sessions for projects, let's see. and also unless the global session is disabled" (typos mended). The aim, in your words: "notifications that dont get missed but then not get overwhelmed".

**What happens today.** On a made-up night ph sent 34 banners and missed 2 of 5 urgent things. By morning 9 of 22 things you should have seen were gone from the waiting list, covered by something later (Q7).

### First choice: who may hold something back

| Option | For | Against |
|---|---|---|
| A. Nobody, as today | Nothing can be argued away | 34 banners a night, and it reads no words |
| B. The global session decides all | All in the agent's loop | A cheap model quietly closed an overload in 3 of 3 replays. A busy or stopped session means silence |
| **C. Fixed rules first, its judgement for the rest** | Signal without a hole | A few rules live in the program |

**Recommended: C. These it can raise and never lower:**

1. The Mac in trouble, or the login lost.
2. Many sessions ending at once.
3. A question, a permission or a need stays listed until you answer, or a yes under your mandate closes it. Its "no" or "wait" does not close it.
4. A failed run or program is at least listed.
5. If the global session is off, slow or at a plan limit, everything reaches you as today.
6. New: **a question that holds up work is told again as it ages.**

Your exceptions: its own needs, and those of a main session, reach you directly **and** go to it. Their "finished" goes only to it. That is my reading of "let's see".

### Second choice: whether you are told again

The master session proposed a rule: a decision that blocks a stream is asked alone and first, with what a yes and a no change, told again after 20 minutes and then hourly, shown with its age, and approved at once if the mandate covers it. That is its wording, not yours. Against the other ways:

| Option | When a question waits | For | Against |
|---|---|---|---|
| A. A list, no repeats | It stands on the list with its age. You see it if you look | Quiet. One place | Rests on you looking. Nobody has measured where you look |
| B. Everything that waits is repeated | Told again each hour | Nothing to judge | 22 open things would mean 22 reminders an hour (worked out from the made-up night). You would switch it off |
| **C. Only what holds up work is repeated** | The same, and nothing else with it | Loud where time is lost | Somebody must know what holds up work |
| D. No reminder, the global session raises it in its next answer | You hear it when you next talk to it | No banners | It comes at the end of long messages |

**Who judges "holds up work"?**

| Judge | For | Against |
|---|---|---|
| The global session | Knows the whole picture | It can misjudge |
| The asking session says so | Knows best what it needs | May forget, or call everything urgent |
| **ph, from what it sees** | The asker stands still and nothing works behind it: a fact, no opinion | Misses a session that goes on with side work while its main road is shut |

**Recommended: C, with ph as the judge.** A session that asked and stands still counts as held up. The session may say it of itself while it works, and the global session may add one. Neither can take one off.

- **Alone and first.** One question per message, with what a yes and a no change. Never at the end of something else. That is a line in its page of text.
- **Told again after 20 minutes, then hourly,** as one banner for all: "2 questions hold up work, the oldest 3 h". It replaces the last one, so 5 reminders are 5 sounds and 1 line.
- **Quiet at night and when you say "later".** While you are away only "now" makes a sound, as Q7 proposed.
- **At once under the mandate:** then it never becomes a question. See decision 10.

**The trade-off.** You accept to be nagged about few things. If you ignore 3 of them for a working day, that is about 8 reminders and not 24, since they come as one.

**What was held back** stays in a list you can open, each with one line of why, and one key to bring it up. Your correction is written into the text that sorts, in words you can read (Q7's design).

**Not known.** The numbers 20 and 60 are the master session's proposal. Nobody measured them. The night was made up and marked by the one who tested it. **The list matters more than any banner.**

**What it takes.** The rules and reminders about 100 lines, "many ended at once" about 30 (guess, partly Q7). The text for the global session about 20 lines. The list is decision 9.

---

## 9. What the sidebar is for

**The question.** Does the sidebar list your sessions, or what needs you? It is where the list of decision 8 could live.

**What you said.** 26 December: "It may be better to think of the sidebar as a notification bar. As honestly I never use it for actual tabs search [...] both the projects view and the tabs view is pretty useless to be honest."

**What is there today** (read, not looked at in a window): the entries New, Automations and Projects on top; then all sessions under projects or tabs; the switch, settings and keys at the bottom. The global session stands first. A project with a session that needs you moves up, the longest wait first, with its reason in amber. So a part of your idea exists. But the project's other sessions come with it, and one heading after the other fills the list.

| Option | For | Against | A question that waits |
|---|---|---|---|
| A. As today, with a count | Built. The same list as the overview, which you once asked to be "1-1" | You do not use it. A need is one row among 22 | A grey idle row. |
| **B. The list of what needs you and what stalled** (your proposal) | Few rows. An empty bar means that nothing waits. Works with the global session switched off | The list of sessions needs another way in | A row on top: "2D engine asks: may round 2 start?  40 min" |
| C. Both, needs above and sessions below | Nothing is lost. Close to what exists | Keeps the half you call useless, and pushes the needs into a few lines of a 34-column bar | The same row as B, with 20 others under it |

**An honest warning:** B alone shows nothing for a session that never said that it needed you. It takes the call or the cheap reader of decision 3 to fill it. The sidebar is where it shows, not how it is found.

**Recommended: B, with one closed line at the bottom for the sessions.**

```
 HOLDS UP WORK
 !  5 h 12  engine    asks: may round 2 start?
 YOURS TO DECIDE
 >  40 min  miner     3 decisions, plan.md
 STALLED
 ~  35 min  loadtest  same error 23 times
 TO READ
    12 min  harness   guide ready
 ----------------------------------------
 22 sessions: 7 work, 15 idle        C-a w
```

- **It is the pinned list.** Your note on "a dashboard pane, where things can be pinned" is answered here: one list and not a pane and a sidebar beside each other. A pinned open decision is a row that you or the global session put there. Longest wait first.
- **It is kept apart from the state of a pane.** That is the mend for the 9 of 22 that vanished: a later event cannot cover a row. A row goes when you answer, when a yes under the mandate closes it, or when you put it away with one key.
- **Your sessions** are found by the overview (`C-a w`), the search, and by asking.
- **Hidden sessions** (decision 4) are counted in the bottom line and open from the overview.

**The trade-off.** You lose the glance at who works, and the pins of projects move to the overview. The picture of decision 13 gives that glance back when you want it.

**With the ADRs or apart? Apart and early.** It needs no global session, and helps on the first day.

**Not known.** Nobody has measured what you look at. A week with it tells: how often a row was opened from it, and how long rows stood. If you miss the sessions, C is a small step from B.

**What it takes.** About 150 lines, most of it moving and leaving out (guess). `ph waiting` has much of the content already, also rows without a pane, such as the Mac and unfinished automations. It lists the newest first, and would turn round. The separate pinned pane of Q7 (150 lines) falls away.

---

## 10. How it acts for you

**The question.** What may it approve, how does a yes arrive so that the other agent accepts it, and who can change the rules?

**What you decided on 26 December.** "me through the global session or directly me. Global session must have these permissions. And in some cases can act as the owner and not as 'the owner says...'" On the mandate: "not a bad idea, but i meant more to check how other frameworks do it, and not invent something".

**How others do it** (read, Q6): Claude Code and Cursor let you write rules in plain sentences that a model judges; Codex and Hermes use a second model; OpenClaw forbids an agent to approve itself. **None lets one agent say yes in words for its owner,** but Gas Town, where nothing checks it. So your mandate has cousins, and the go-between has none.

### How much it may say yes to

| Option | For | Against |
|---|---|---|
| A. Advice only: you answer all in one list | Safest. What Q6 recommended | You decided for more. You still answer all that is new |
| **B. A yes under a line of the mandate, in its own name** | Sessions read the file and went on (seen) | The model judges whether a line fits. |
| **C. As you, for lines you mark "as me"** | Nothing to believe: it is your answer | The other agent cannot tell you apart. A wrong reading is a yes that looks like yours |

**Recommended: B now, C for few marked lines after a trial.** A yes counts only under a line of the mandate, and each yes is one line in the ledger.

---

## 11. What it knows

**The question.** What does it keep, where does it look things up, and what is loaded at the start?

**What you said.** 25 December: "i dont care about memory system, but def more of a knowledgebase, so markdowns". 26 December: "not super convinced of all these files", then "three is enough for now but let's explore".

**Where the five files came from,** which you asked: from your own two days, not from another tool. Hermes, OpenClaw and Claude Code have files for rules, for you and for lessons. A list of open tasks that is loaded was not found in what we read (Q8).

| Option | For | Against |
|---|---|---|
| A. No files of ours, only Claude Code's own memory | Least to keep | No place for a list of tasks that you edit too. Not tried |
| **B. Three files and a map** | Each earned its place in a trial | You keep an eye on them |
| C. The five of today | Built | One was never loaded, one was hardly ever written (Q8) |
| D. A memory that writes itself, or a profile of you | Learns alone | Where looked at closely it went wrong: guessed, trusted itself, cost much (read). Your instruction file already is your profile |

**Recommended: B.**

| File | Holds | Loaded |
|---|---|---|
| `rules.md` | Your rules, and lessons with their reason | At the start, 2 KB at most |
| `tasks.md` | Now, next, waits for you, promised, and the main session of each project | At the start, 3 KB at most |
| `log.md` | One dated line for each thing that happened or that you said | Never. Searched |
| The map | Where each knowledge base is, what it answers, whether it may write there | At the start, a few lines |

- **All of it is about 16 KB at the start,** about 6,000 tokens beside the 19,000 of Claude Code itself (Q8).
- **What it still knew:** 15 of 15 facts after two shortenings; 13 of 15 in a fresh session with only the notes (Q8, measured once). So the notes are for a new start and for you, not against shortening.
- **Your words go into the log by the program.** In Q1 it forgot after a new start that you had told a session to stop. A sentence, or about 10 lines in the hook that sees your words. I recommend the lines: this is what a model forgets.
- **Your knowledge bases, asked for on the 25th and dropped since:** ph's page on other tools, a wiki, each project's decisions, notes by search, and earlier sessions by `ph find`. It opens the index first and names the page. Read only, except ph's own by a commit on a branch. The first two are already in the style of Karpathy's wiki: an index, linked pages, a log.

**The trade-off.** You give up a memory that grows by itself for one that you can read in two minutes.

**Not known.** Whether three hold for weeks. Which bases are missing: only you know. Your own knowledge-base project stays for later, as you said.

**What it takes.** Text, and about 10 lines for the log.

---

## 12. Which models

**The question.** Which model talks to you, which work beneath, and does another maker join?

**What you said.** 26 December: "i would use opus 5.6. or fable 5.2.. as the global agent ALWAYS, and i would expect that other things may actually run via less smart or costly subagents like haiku". To "Claude only for the first version" in the report you noted: "fine".

| Arrangement | Dollars a day at list prices, worked out | For | Against |
|---|---|---|---|
| Opus for everything | 10.7 | Simplest | Screens fill its context |
| **Opus, Haiku reads the screens, shortened at 100,000** | 5.4 | On 3 real turns 27% cheaper (measured). Its context stays small | It looked at 3 of 5 screens and called a waiting session "at rest" once |
| Fable on top, Haiku beneath | 9.3 | The strongest | Nobody has run Fable here |
| Sonnet for everything | 5.0 | Cheap | You want a strong one on top. On 3 turns Opus opened 5 screens by itself where Sonnet opened 1 |
| Codex, Copilot or a local model beneath | - | Another maker does not share blind spots | A second login, a second way to fail. All read, nothing run |

On your plan you do not pay these prices. They show the proportions. The biggest saving is none of these: not to look on a clock whether something has changed (Q8).

**Recommended:** Opus 5.6 on top, Fable 5.2 as a setting for the days you want it, Haiku 5.5 to read screens and endings, and for the sessions whatever you choose in each. Tell it to look at **all** screens that changed. **Claude only at first,** as you found fine. The first place for another maker is a second opinion by Codex on finished work: it cannot write unless told, and needs no code.

**The trade-off.** You save about half of the day's cost and accept that a small model can overlook something. That is why Haiku may add to your list and never take away.

**Not known.** Fable on top, and Haiku on your long muddy screens. A day with each tells. For the makers beside Claude: what the plans allow a program to do was read. Codex works on a ChatGPT login, Copilot spends credits, a local model loads the Mac.

**What it takes.** One file that describes the reader, one sentence, one setting for shortening. No code (Q8).

---

## 13. Your screen, and how you see what runs

**The question.** What stands in tabs, what is hidden, and where do you look to see all that runs?

**What you said.** 26 December: "i have so much stuff that is just open in tabs that is cluttering my ui [...] it should be the master controller of my ph viewer for the human". And: "we should be able to understand what is running. perhaps through a viz or panel" (typos mended).

### What is in tabs

| Option | For | Against |
|---|---|---|
| A. One tab `background` as a shelf | Works today: 12 tabs became 5, done by Sonnet in 20 s from a rule of 10 lines (Q10, measured once) | Still a tab. All rows there are called "background". Full at 4 unless put in a grid |
| **B. A hidden state** | Truly out of sight, found by search, opened by going to it | About 80 lines (guess, Q10) |
| C. Claude's background for all | Survives a restart | Claude only, see decision 4 |

**Recommended: A today, then B soon.** Q10 wanted to wait and see whether the shelf bothers you. With decision 4 hiding becomes the normal way to hold a session, so it moves up. The global session arranges tabs when you ask, when it starts or stops a session, and when you come back. In between your hand wins.

### How you see what runs

| Way | What it is good for | State |
|---|---|---|
| **Ask it** | "What is running" with meaning: stuck, dead, unproven, since when. 0.19 to 0.27 dollars on Sonnet, about half a minute (Q1) | Needs the page of text |
| **The sidebar** | What needs you, all the time, for nothing | Decision 9 |
| **The picture** | All sessions as a map, who started whom, lights on those that work, an orb for the global session. A click goes there. You called it "surprisingly good" | Built on your 2D engine, opens with a key in the staging copy. It does not yet stand beside the global session, and it cost about 60% of a core while lights run (measured) |
| **A panel beside the talk** | Who works, live, as the wrapper has it | Built only in the wrapper, 238 lines |
| **The full record of a subagent** | "actual trace view of EVERYTHING", which you asked for on the 25th | Dropped twice without a word. All four agents write it to disk already (measured) |

**Recommended:** the picture as your "viz", opened to the right of the global session with the same key and closed again. That is your "small panel on the right". It should show hidden and background sessions too, and stop drawing when nobody looks. **No second panel** beside it.

**For the full record:** one action on a subagent's name opens its record as a page, read only, at any depth. Options: that page; a live view that follows; or leaving it in the agents' own files, as now. The page is enough to look into something.

**The trade-off.** A picture beside the talk takes width, so it is off until asked. You give up a dashboard of its own.

**Not known.** Whether real screens look right after being hidden and small. How the picture reads with 30 sessions. The size of the record page is **not researched**: half a day to draw one from the files of Claude Code and Codex (guess).

**What it takes.** `ph hide` about 80 lines, names on the shelf about 5. The picture: a place beside the talk, about 50 (guess, features page), and being told of changes in place of asking each second, which ph offers already.

---

## 14. How it is simply there

**The question.** How is it open whenever ph runs, how do agents learn of it, how do you choose the version, and what is it called?

**What you said.** 26 December: "ph should be open by default always, when ph is running - i meant the global session should". "It shouldnt be a setup [...] maybe its a symlink or a temp file created whenever ph is running". "this to me sounds like more of a settings flag than something with a lead command". "never call it the lead" (typos mended).

**This was question 9 of round 3, and no report was written.** What follows is reasoned from what is built and from the plugins record.

| Part | Options | For and against | Recommended |
|---|---|---|---|
| **Open** | By a key; started with ph; started with your first visit | An idle session asks nothing of the model and holds about 85 MB. Its first words cost a turn | It starts with ph, and speaks when you come |
| **Setup** | A command once, as today; ph writes its folder itself | You asked for none | ph writes and renews its page of text at each start. Your notes are never touched |
| **Agents know of it** | A line in each brief; a skill put in place while ph runs; a line in your global instruction file | A skill file that ph links when it starts and takes away when it stops is your idea and fits. If ph is killed, the link stays behind | The link, and the brief for sessions it starts. The hooks for notifications stay a one-time setup, since they change your settings |
| **Which version** | A command; a setting | | A setting: `claude`, `wrapper`, `off`. With `off` all reaches you as today |
| **Part of ph or a plugin** | Plugin; part of ph | A plugin can carry a program and its rows. It cannot give a fixed place that comes back after a restart, nor a key that returns to it (plugins record) | Part of ph. The picture and the background rows are plugins |
| **Its name** | Keep `lead`; "global"; another | The word stands in commands, a folder and your mandate's Who line. Renaming later costs more | `global` everywhere, before the mandate names it |

**The trade-off.** You give up that it could be added and removed like a tool. You gain that it is there on the first start.

**Not known.** Whether all three agents pick up a linked skill in a session that already runs, and what is left after a kill. A trial of about 2 hours without a model, then 3 short runs (guess).

**What it takes.** Not sized by anybody. My guess is about 100 lines, most of them the renaming, since the pane, the key and the folder exist.

---

## 15. Automations and the other parts you have

**The question.** How does the global session use what is built, and what must be mended for that?

**What you said.** 26 December: "how do we leverage the automations functionality and api that we have built, as well as other components that we have built and what needs improvement". And on the dependency check: "dont start a fresh one but continue where the last one left off".

**The options for work at set times:**

| Option | For | Against |
|---|---|---|
| A. The global session remembers and does it | No part of ph | A reminder it set in itself was gone with its process (Q8, seen) |
| **B. An automation runs it, and reports to the global session** | Comes back after a restart, has a log, can skip when nothing changed and then wakes no model | Its result must be told in one line |
| C. A person looks at the runs | - | The dependency check's question was lost that way |

**Recommended: B.** An automation ends with one word and one line: ok, nothing to do, failed, or needs you. "Nothing to do" wakes nobody. The rest goes the way of decisions 7 and 8.

**Mended today,** on stand-ins only: a run that stopped short stays on your list until it is finished or dismissed. `ph auto continue` goes on in the same conversation with your answer. The log shows every step. The lesson is that of this page: **an outcome is an event, a question is a state.**

**The other parts:**

| Part | Used for | Left to mend |
|---|---|---|
| Waiting for any session | Its alarm clock | Gathering, decision 7 |
| Telling sessions | Hands your words on, 15 at once in 0.3 s (measured, fakes) | "As me", decision 10 |
| `ph apply` | A whole window in one call, after a crash | Never used with real agents |
| "What it is about" | The line you know a session by | Lost when it is closed and opened again, and not searched. About 30 lines (guess) |
| Rows without a pane | Background sessions | A real source, decision 4 |
| Holding heavy work, keeping awake | In briefs, and when you leave | With only a wake-up time left the Mac may still sleep |
| The load warning | Rule 1 of decision 8 | It says you may be signed out. You corrected that: sessions hang until you sign out and in |

**The trade-off.** You give up that the global session does everything itself. Work that repeats becomes a file you can read.

**Not known.** No real run has been continued that way yet.

**What it takes.** About 45 lines in small mends (guess).

---

## 16. Left for later, on purpose

**The question.** Does the first version need it? Each was held against that alone. **Recommended** is what the second column says, and you can pull any of them forward.

| What | Now or later | Why, and the first step |
|---|---|---|
| **The slow brain,** beside you and reflecting (20 and 21 December) | Later. **Not researched** | In other tools, notes made in the background cost much and helped little (read). First step: one automation each evening that reads the day's log and proposes, and changes nothing. A page of instructions, about 1 run a day |
| **An agent that finds a session** when search does not (21 December) | Later. **Not researched** | The global session can search with `ph find` today, so try asking it first |
| **The global session as the way ph improves** | Later. **Not researched** | You asked to treat it separately. It can already steer ph's main session as any other. First step: it writes what went wrong with ph into its log, and that session reads it |
| **Notifications on your phone** | Later. You said "not for now" on the 23rd | Claude Code can show a session on your phone (read). The to-do list still asks and should not |
| **More than one global session** | No, as you lean: "probably not" | With two leads a message can go to the wrong one |
| **Claude's agent teams in ph panes** | No | A lead that cannot be resumed with its team. Ordinary sessions do the same (Q4) |
| **Your own knowledge-base project** | Later, as you said | Decision 11 leaves the map open for it |

**The trade-off.** The first version will not surprise you with ideas of its own. That was what people loved in two of the products read, and also what cost them trust.

**Not known.** What each of them would bring. **What it takes** now: nothing, but the line on your phone taken off the to-do list.

---

## Where is what you asked

You wrote: "mising insights on many things i had asked. Where are they?" This is every topic you raised: the 75 of the inventory by their number there, and 22 that you added on 26 December. **97 topics:**

| State | Count | Means |
|---|---|---|
| Decided here | 65 | An option is recommended in the decision named. Yours to accept |
| Settled by you | 13 | You said it. It only had to be put in its place |
| Researched | 10 | Something was found and it needs no decision of its own |
| **NOT RESEARCHED** | 9 | Nobody looked, or not at the part you asked for |

### What it is

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 1 | One session that steers everything | Settled by you | You want it. Decision 1 gives it a shape |
| 2 | An ordinary session with a fixed place | Decided here | Decision 1, option A. 34 of 51 |
| 3 | Claude directly, all batteries included | Decided here | Decision 1, recommended |
| 4 | The wrapper on `claude -p`, with its tools | Decided here | Decision 1, option C. Built, second choice |
| 5 | A harness of our own | Decided here | Decision 1, option D and the table of harness forms |
| 6 | A meta-harness that thinks and lets others work | Decided here | Decision 1, table of harness forms |
| 7 | The first harness that hands out and checks work | Decided here | Decision 1, 3. No real model ever led with it |
| 8 | The older harness that a worker cannot fool | Decided here | Decision 1, 3. Kept as a tool for one job with a check |
| 9 | Joining the two: checked work handed to that runner | Decided here | Decision 3. Nobody has tried the paragraph of text it may need |
| 10 | Which version wins the A/B test | Decided here | Decision 1. Claude Code and the wrapper tie, the first has a quarter of the code |
| 11 | Better than your master session of now (was dropped) | Decided here | Decision 1. 49 against 34, on a made-up day |
| 12 | Opus 5.6 or Fable 5.2 on top, always | Decided here | Decision 12. Opus was run 4 times on the case, Fable never |
| 13 | Codex, Copilot or a local model in the mix (was dropped) | Decided here | Decision 12. Read, none run. You found "Claude only at first" fine |
| 14 | A2A as the bridge for a custom harness | **NOT RESEARCHED** | Decision 1. Half a day to read and one small trial |
| 15 | Is an orchestration framework needed | Decided here | Decision 2. No |
| 16 | What to call it: never "the lead" | Decided here | Decision 14. "global" in the commands too |

### How agents are run and seen

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 17 | Only sessions in a pane were visible | Decided here | Decision 4, 13. The number of subagents is built |
| 18 | Every agent headless and detached | Decided here | Decision 4, option D. 2 of 2 were cut by a restart |
| 19 | Every agent in a pane, perhaps an invisible one | Decided here | Decision 4, option B, recommended |
| 20 | Built-in subagents, shown | Decided here | Decision 4, for short work |
| 21 | A rule that forces agents to one way | Decided here | Decision 4. No rule is tight |
| 22 | Background sessions that open when wanted | Decided here | Decision 4, option C. Run with a real model |
| 23 | A row for a session with no pane | Decided here | Decision 4. A real source fed it once by hand |
| 24 | How many subagents, and which one asks | Researched | Built for Claude Code. Codex and Copilot tell ph nothing. See the subagents trial |
| 25 | The full trace, down to sub-subagents (was dropped) | **NOT RESEARCHED** | Decision 13. That the records are on disk is known, the page is not drawn or sized. Half a day |
| 26 | How main sessions and workers are held, and why | Decided here | Decision 4. Open until you choose |
| 27 | Idle sessions: reuse, stop, start again | Decided here | Decision 5 |
| 28 | Active, paused, dormant (was dropped) | Decided here | Decision 5. Now idle and inactive, your words |
| 29 | How Claude's teams, subagents and Codex do it | Researched | Q4, all run. Used in decisions 2, 3 and 7 |
| 30 | A session typed by hand is recognised | Settled by you | Built |

### Acting for you

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 31 | It acts fully on your behalf | Decided here | Decision 10 |
| 32 | The mandate | Decided here | Decision 10. Kept, compared with the others |
| 33 | The ledger | Decided here | Decision 10 |
| 34 | One place that answers, as Copilot does with a port | Decided here | Decision 10. A hook to ph's own connection, no port. Read, not run |
| 35 | Answering a permission from outside | Decided here | Decision 10. Measured for 5 minutes, scripted |
| 36 | Restart without losing work | Decided here | Decision 5. The safe restart is not built |

### What reaches you

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 37 | Told when it is your turn | Decided here | Decision 3, 8 |
| 38 | A session says itself that it needs you | Decided here | Decision 3. 8 of 8 in short runs, and not by the engine on the 26th |
| 39 | It gets the notifications and decides | Decided here | Decision 8. You decided that it gets them |
| 40 | Cheap models that decide what to bring up | Decided here | Decision 7, 8. Haiku may add and never remove |
| 41 | Notifications on your phone | Settled by you | "Not for now". Decision 16 |
| 42 | A prompt that ph took for "done" | Researched | Mended in ph, 6 seconds late. See the notes of round 2 of the meta-harness |

### What it knows

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 43 | No memory system, but Markdown | Settled by you | You said so. Decision 11 names the files |
| 44 | Are these the right files, who else has them | Decided here | Decision 11. They came from your own two days |
| 45 | Linked to your knowledge bases (was dropped) | Decided here | Decision 11. The list is proposed, you say what is missing |
| 46 | A knowledge base in Karpathy's style | Decided here | Decision 11. Two are that already |
| 47 | Your own knowledge-base project | Settled by you | Later. Decision 16 |
| 48 | A profile of you that builds itself | Decided here | Decision 11, option D. Not recommended |
| 49 | What survives when a long talk is shortened | Decided here | Decision 5, 11. 15 of 15 after two |
| 50 | It knows it is the master, and the others know too | Settled by you | You asked, it is built. Decision 14 adds how agents learn of it |
| 51 | The slow brain (was dropped) | **NOT RESEARCHED** | Decision 16. First step: one evening automation that only proposes |
| 52 | A smarter agent that finds a session | **NOT RESEARCHED** | Decision 16. First step: ask the global session |

### What it costs

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 53 | What a session costs to keep | Researched | Idle asks nothing of the model, about 85 MB. Q2 and Q8 |
| 54 | Efficient in context, cache and tokens | Decided here | Decision 7, 12 |
| 55 | It orchestrates and does not work itself | Settled by you | Built as a rule. Decision 2 |
| 56 | What subagents cost against own sessions | Researched | Q2, Q4 and the rules trial. Used in decision 4 |

### What you see, and how it is there

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 57 | The hierarchy: global, main sessions, workers | Settled by you | "yes this hierarchy looks correct". Drawn at the top |
| 58 | More than one global session | Decided here | Decision 16. No |
| 59 | A dashboard with pinned open decisions | Decided here | Decision 9. It becomes the sidebar |
| 60 | The picture of the fleet, the map and the orb | Decided here | Decision 13 |
| 61 | Embedded in ph's screen | Decided here | Decision 13 |
| 62 | Always open, no setup | Decided here | Decision 14. Reasoned: question 9 of the round had no report |
| 63 | Plugin or native | Decided here | Decision 14. Part of ph |
| 64 | Automations, the dependency check as the trial | Decided here | Decision 15 |
| 65 | Keeping the Mac awake, holding heavy work back | Settled by you | Built. One gap in decision 15 |
| 66 | Commands in a practical case | Decided here | "In practice", above. A drawing, nobody ran it |

### Other tools, and evidence

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 67 | Hermes | Decided here | Decision 1, option E. Run, Q1 and Q4 |
| 68 | OpenClaw | Researched | Q4, run with a scripted model. Decision 2 |
| 69 | Muse, Instinct, Grok | Researched | Read only, closed products. See the desk research |
| 70 | Honcho and Gas Town | Researched | Read only. See the desk research |
| 71 | Pydantic's harness, the SDKs, mini-swe-agent | Decided here | Decision 1, table of harness forms |
| 72 | How the agents and their managers show subagents | Researched | See round 1 of the meta-harness. Decision 4, 13 |
| 73 | The bench of ten harnesses | Researched | Scripted part run, used in decision 3. The part with a real model waits for one command from you |
| 74 | Your own two days as the evidence | Decided here | Decision 3, 8, 12 |
| 75 | The night of 25 to 26 December as a case | **NOT RESEARCHED** | A made-up day was used in its place. To write it down from the records: about 2 hours |

### What you added on 26 December

| # | Topic | State | Where, and what is missing |
|---|---|---|---|
| 76 | It is the master of your screen: tabs, groups, hidden | Decided here | Decision 13 |
| 77 | How it keeps track: a database, reconciliation or what | Decided here | Decision 2. Neither |
| 78 | Describing the tabs in one document | Decided here | Decision 2, 15. One-off, built |
| 79 | Through the agent's loop, not hard-coded | Settled by you | Your principle. Decision 2 applies it |
| 80 | Which session is the main one, when a new one, when idle | Decided here | Decision 5 |
| 81 | The global session as the way ph is improved | **NOT RESEARCHED** | Decision 16 |
| 82 | What in the built parts needs mending | Decided here | Decision 15 |
| 83 | More than advice: it has the permissions, and at times acts as you | Decided here | Decision 10. "As you" is not tried |
| 84 | All notifications go to it, with exceptions, unless off | Settled by you | You decided. Decision 8 words the exceptions |
| 85 | Three notes files for now | Settled by you | You decided. Decision 11 |
| 86 | A main session in the background, attached when needed | Decided here | Decision 4. Open. The two were not compared over days |
| 87 | A view or panel of what is running | Decided here | Decision 13 |
| 88 | Where the rules for main sessions are | Decided here | Decision 5. Five defaults, the six are withdrawn |
| 89 | A separate history, branching a session | **NOT RESEARCHED** | Decision 5. About 6 runs |
| 90 | Which folder, who keeps it up to date, worktrees | **NOT RESEARCHED** | Decision 6. An hour of reading and a week of counting |
| 91 | Batched wakes against many small ones | Decided here | Decision 7. Worked out, no run compared them |
| 92 | Haiku in front before the main session wakes | Decided here | Decision 7 |
| 93 | What the insights on the harness are | Decided here | Decision 1 |
| 94 | A long real day with it | **NOT RESEARCHED** | Decision 1. Two real days of use, or about 40 runs |
| 95 | The question that waited, and the sidebar as a notification bar | Decided here | Decision 3, 8, 9. Nobody has measured what you look at |
| 96 | The dependency check goes on where it stopped | Decided here | Decision 15. Built, not yet used on the real one |
| 97 | The load warning says the wrong thing | Settled by you | You corrected it. The wording in ph is still to change |

### Your seven notes on the full report

| At | You wrote | Answered in |
|---|---|---|
| "ph tells it when a session ends, asks or stalls" | Batch them? Haiku before? | Decision 7 |
| "What is not settled" | "ok give me these as adr decisions then" | Its six points: decisions 4, 5, 6, 5, 1 and 12, in that order |
| "Your picture is the second" | "so why not the second?" | Decision 4, and 13 for the view |
| "The rules for main sessions" | "ok where are they?" | Decision 5 |
| "What is weak in this research" | "whats teh insights on the harness?" | Decision 1 |
| "Other models" | "fine" | Decision 12 takes it as said |
| "Your decisions" | "give them in adr. with design decisions. pros cons, tradeoffs and reco" | This page |

### The 18 things the inventory said a proposal must hold

| # | What | Where |
|---|---|---|
| 1 | How it starts and holds the others | Decision 4 |
| 2 | Background sessions with a real model, a real source for their rows | Decision 4. Run; the source fed rows once |
| 3 | Idle main sessions | Decision 5 |
| 4 | Claude's subagents and teams, Codex's | Decisions 2 and 3, report Q4 |
| 5 | Is a framework needed | Decision 2 |
| 6 | A2A beside Pydantic's bridge | Decision 1. **NOT RESEARCHED**, the second only read |
| 7 | Your master session as the baseline | Decision 1, option A |
| 8 | What the three earlier harnesses bring, and checked work | Decisions 1 and 3 |
| 9 | One place for approvals, and who writes the mandate | Decision 10 |
| 10 | What reaches you, and may it hold something back | Decision 8 |
| 11 | Other models, and Fable beside Opus | Decision 12. Fable and the others were not run |
| 12 | Your knowledge bases, and the profile | Decision 11 |
| 13 | The picture beside it, and the full trace | Decision 13. The trace: **NOT RESEARCHED** |
| 14 | Plugin or native | Decision 14. Reasoned |
| 15 | Automations that report to it | Decision 15 |
| 16 | Restart, and work that must survive it | Decisions 4 and 5 |
| 17 | The slow brain and the session finder | Decision 16. **NOT RESEARCHED** |
| 18 | The night of 25 to 26 December as a case | Topic 75. **NOT RESEARCHED**: a made-up day took its place |

### Found earlier and never put to you

| What | Where now |
|---|---|
| Believing "done" is the common fault: 8 of 10 tools | Decision 3 |
| A later `claude -p` may not use your plan | Decision 1. You said: "this is fine. we then update" |
| Three decisions of the harness session | Decision 3 |
| The bench with a real model waits for one command from you | Decision 3 |
| Killing an agent leaves what it started | Decision 5 |
| Which Claude profile a session belongs to | Dropped by you: "we are not supporting profiles explicitly" |
| Claude's teams could open in ph panes | Decision 16 |
| Two sessions writing in one conversation | Decision 5 |
| A model broke a rule by quoting you | Decisions 1 and 2 |

---

## What to build first

In this order if you accept the recommendations. Sizes are guesses. Nothing here has been started.

| # | What | Size | Decision |
|---|---|---|---|
| 1 | The page of text into the φ session, with the five defaults in place of the six rules, and "one question, alone and first". One more pass of the same case | About 50 lines of text, 6 runs | 1, 5, 8 |
| 2 | Every end says done, stuck or asks; the reader for the ends that do not | About 30 lines, and text for the skill | 3 |
| 3 | The sidebar as the list, kept apart from the state of a pane, with the repeats | About 250 lines | 8, 9 |
| 4 | Your words into the log, and three notes files | About 10 lines, and text | 11 |
| 5 | The mandate names the global session. | One line | 10 |
| 6 | **Use it for two real days,** and count what decisions 1, 3, 4 and 7 leave open | None | 1 |
| 7 | Hidden sessions, and the real rows for background ones | About 105 lines | 4, 13 |
| 8 | Gathered wakes | About 30 lines | 7 |
| 9 | There when ph starts, a setting, the name "global" | About 100 lines | 14 |
| 10 | The waiting hook for permissions, after its trial | About 250 lines | 10 |
| 11 | The picture beside the talk; the page with a subagent's record | About 50 lines; not sized | 13 |

Numbers 1 to 3 come first. Number 3 needs no global session and can start on its own.

**What I need from you:** a yes, a no or another option for each of the 16. The three that shape the rest are **4** (hidden, or in Claude's background), **9** (the sidebar) and **10** (what may be done as you).

## The records

| Name here | File, from the folder of this page |
|---|---|
| The full report | `../research/ROUND-3-REPORT.md` |
| Q1, with every answer in full | `../research/round-3/q1-which-shape.md` |
| Q2 | `../research/round-3/q2-q3-holding-sessions.md` |
| Q4, Q7 | `q4-how-others-orchestrate.md`, `q7-what-reaches-him.md` in the same folder |
| Q8, Q10 | `q8-cost-and-memory.md`, `q10-screen-and-state.md` in the same folder |
| The desk research | `../research/desk-research.md` |
| The meta-harness trial, the loop on a cheap model | `../research/spikes/meta-harness/REPORT.md` |
| The comparison of the night of 25 December | `../REPORT.md`, `../reports/parity.md` |
| The features page | `../features.md` |
| Driving ph from a program; automations that end unfinished | `../../001-agentic-multiplexer/research/` |
| The plugins record | `../../003-plugins/research/round-1-findings.md` |
| The runner, the first harness, the bench of ten tools | In another repository of ours |
| The meta-harness rounds, the subagents and rules trials, the 20 short runs | In another repository of ours |

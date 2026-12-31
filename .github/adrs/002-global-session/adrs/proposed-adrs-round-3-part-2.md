# Proposed ADRs for the global session, part 2: in practice

Written on 26 December 2026 by Claude Opus 5.6, from your notes of 14:47 UTC. About 15 minutes. Only the first section is decided. All times are UTC. Sizes in lines are guesses unless a line says otherwise, and dollars are list prices, which you do not pay on your plan. The code block under each picture is only its Mermaid source: skip it.

**On this page:** [decided](#decided-from-your-notes) · [a shape](#a-the-shape) · [b ph](#b-the-small-program-is-ph) · [c done, stuck, asks](#c-done-stuck-or-asks) · [d holding](#d-how-sessions-are-held) · [e life](#e-the-life-of-a-main-session) · [f waking](#f-what-wakes-it) · [g there](#g-how-it-is-there) · [h automations](#h-automations-at-the-system-level) · [**the sidebar, drawn**](#the-visual-proposal-what-waits-for-you) · [what I need from you](#what-i-would-build-first)

## Decided, from your notes

- **The day in practice** is what we build towards: "works".
- **Folders:** the main session at the top of the repository, workers in worktrees. You added: "always keep the main up to date". I read that as: before each new worktree, and long branches take main in often.
- **A yes under a line of the mandate,** in its own name. Speaking *as you* is still open.
- **What it knows:** three notes files, the map of your knowledge bases, the log of your words.
- **Models:** Opus or Fable on top, Haiku reads. Haiku in front comes as a follow-up: "sounds reasonable".
- **Your screen:** a tab only for what you use.
- **Left for later:** the list as it was, with notifications on your phone taken out: "useless".
- **Being told again:** a notification yes, and beside it "an actual visual thing". It is drawn below.
- **The sidebar:** yes in principle, once you have seen it. The lists by project and by tab can go.

# Eight things, in practice

## a. The shape

This is which program answers when you type behind the φ. My last page confused you with names: **C is the harness you asked for.** Its command is `ph harness`. I called it "the wrapper", and then called a second, smaller trial "a harness of our own".

| | What it is, as programs | What it was given | Score of 51 |
|---|---|---|---|
| **B** | Claude Code itself in a ph pane, as you use it all day. Ours is a page of instructions, its rights, and a hook that tells it how your sessions stand. 278 lines | ph's commands, reading files, three notes files | 49 and 49.25 |
| **C** | A program of ours in the pane. It draws the screen, takes your typing and keeps the notes. For each message it starts a fresh `claude -p`. 1,291 lines | The same, handed over again each time | 49 and 50.5 |
| **D, ours** | A 109-line script. It reads every screen itself, then asks Claude once, with no tools | All screens in one text, and 15 commands it may ask for | 46.75 |
| **D, Hermes** | Another project's agent in a container. Claude sat behind a small bridge | A shell with `ph` in it | 20 of the 26 it was asked for, then its runs were used up |

Measured once or twice each, on made-up sessions (report Q1). All four had the same extra page of text. Half a point means nothing.

**What you would notice between B and C:**

1. You ask "what is running?". Both answer in about half a minute, equally well.
2. You paste a picture, press Escape, scroll, or type `/`. In B that is Claude Code. In C we build each of these.
3. It is evening, after 40 messages. B carries the whole talk and compacts when it is full. C starts each answer fresh, with the notes and the last 40 lines.
4. You want to see who works while you talk. C has that list on its screen. B needs the sidebar.

**"Keep C built and unused"** means that it stays in ph's source and a setting says which one opens: `claude`, `harness` or `off`. Today that is a command and not a setting. Both use the same notes, so changing loses only the running talk. One correction: the C in ph today has no tools. The C that scored had 37 more lines, which are not merged.

| Option | For | Against |
|---|---|---|
| **B, with C one setting away** | Little to look after, all comfort there | The talk grows |
| C first | Cannot tire over a long day. Wholly ours | We build an editor and a screen |

**Recommended: B for two real days.** Not known: whether B gets worse as its talk grows.

## b. The small program is ph

**Yes, it is ph. Nothing new is installed or started.** I should have written "ph holds six things that a model forgets".

1. At 08:55 the 2D engine asks something. ph knows, and wakes the global session.
2. The global session reads the screen and decides what to do. That is the model.
3. It says yes under line 1 of your mandate. ph checks that the line exists and writes the yes down.

| ph holds | Today |
|---|---|
| What is open, and how it is | There. Which session is a project's main one is a line in a notes file |
| Waking it | There |
| The list of what waits for you | Half: `ph waiting`, but a later event can cover an earlier one |
| How a session ended | Half: "asks" is there, "done" and "stuck" are not |
| What it may approve, and the record of it | There |
| Your words, written down | Missing, about 10 lines |

The other choice was a plugin beside ph. **Recommended: in ph,** since a wake or a yes must not hang on a program that can be missing. Not known: whether six is enough for 60 sessions.

## c. Done, stuck or asks

At the end of its work a session runs one command that says how it ended. Today a finished turn and a question in words look the same to ph.

![The end of a turn](pictures/r3b-end-of-a-turn.png)

```mermaid
flowchart TD
    e[A session ends its turn] --> q{Did it say how?}
    q -->|done| d[Row under TO READ]
    q -->|stuck or asks| w[Row on top, with its age]
    q -->|it forgot| h[Haiku reads its last words]
    h -->|reads a question| w
    h -->|reads no question| u[Row: ended, did not say how]
    w -->|you answer| g[The row goes]
    d -->|you open it| g
    u -->|you open it| g
```

**What you see:** *asks* is a row on top with the question and its age. *Stuck* is the same, with what it tried. *Done* is a quiet row to read, and the global session looks for the proof before it repeats the claim.

**How it goes under this design:**

1. A session ends with "may round 2 start as proposed?" as its last sentence. Say it forgets the command.
2. Haiku reads the last words and finds a question. The row stands on top of your sidebar.
3. **If Haiku misses it** (it was wrong in 4 of 20 tries, measured), a row further down, under TO READ, says "ended, did not say how". ph needs no model for that, so nothing vanishes.
4. **If your mandate covers it** and names the global session, that says yes at once and you only read about it.
5. **If it is yours** and still open after 20 minutes: one notification, then one each hour. The row stays.

**When:** `ph needs "..."` for "asks" exists, and the skill tells agents to use it. "Done", "stuck" and the "did not say" row come first, about 50 lines. Haiku's reading comes second.

| Option | For | Against |
|---|---|---|
| Only the command | Simple. 8 of 8 short runs that ended waiting used it (measured) | The engine's session did not |
| **The command, and Haiku for those who forget** | Catches most, and the plain row catches the rest | A small call at each forgotten end, under 1 cent (worked out) |
| Refuse to let a session stop without it | Nothing ends silently | Costs a turn each time, also when you are just talking to it |

**Recommended: the second.** Not known: how often long, real sessions forget. ph's log can count it after a week.

## d. How sessions are held

This is where a project's main session lives while you do not look at it. **Hiding a session starts nothing extra:** it is the same pane with the same programs, only without a tab.

![What runs in each of the three ways](pictures/r3b-three-ways.png)

```mermaid
flowchart TD
    subgraph one["1. A tab, as today"]
        p1[ph] --> t1[Pane in a tab] --> z1[zsh] --> c1[claude]
    end
    subgraph two["2. Hidden in ph"]
        p2[ph] --> t2[Pane in no tab] --> z2[zsh] --> c2[claude]
    end
    subgraph three["3. Claude's background"]
        s3[Claude's supervisor] --> c3[claude]
        p3[ph] --> r3[Only a row]
        p3 -.->|while you look| a3[Pane with claude attach]
        a3 -.-> c3
    end
```

The zsh is there when you typed `claude` yourself, or after a restart. A session that the global session starts has no shell at all: ph runs `claude` directly.

**In practice, with the 2D engine:**

1. You say "go on with the engine". The global session starts or resumes its main session, hidden. No tab appears.
2. It asks something. Its row comes up in the sidebar.
3. Enter on the row opens it in front of you, with its whole talk. You answer.
4. You put it away again. It works on.

| | 1. A tab | **2. Hidden in ph** | 3. Claude's background |
|---|---|---|---|
| You get to it | Its tab | Its row, `C-a w`, `C-a f` | Its row, which opens `claude attach` |
| ph restarts | The talk comes back by itself. **The running work is cut** | The same | It works on (seen once) |
| The terminal is killed | As above, seen twice | The same | Not tried. By its documentation it survives a closed terminal |
| Memory, measured | 85 to 95 MB | The same, by its nature | 85, and 20 for a helper, and 34 while you look |
| Agents | All | All | Claude only |
| What goes wrong | Clutter | Forgotten sessions, so they are counted in the sidebar | It pushed a branch unasked, 2 of 2. ph cannot type to its row. Its maker calls it a preview |
| To build | Nothing | About 80 lines | About 25 lines for real rows |

**Recommended: hidden in ph,** and Claude's background only for a job of hours that must outlive ph. Not known: how often a restart really cuts your work.

**The two-day trial** holds the engine's main session hidden and shop's in Claude's background. It counts four things: work cut by a restart, a state shown wrongly, times you could not find or open a session, and anything done in git that nobody asked for. If restarts cut work more than once, the background becomes the normal way.

## e. The life of a main session

**You never manage it. It is one conversation that goes on, and an index remembers where everything was said.** What you do with Fable 5.2 is right, so I take back the advice to shorten at 100,000 tokens for main sessions.

**Compaction makes no branch and no new session.** A long conversation keeps one id and one file across compactions; what was said before is still in the file above a mark with the date. What is missing is a way to find the place.

![One conversation, and an index with a line for each stretch](pictures/r3b-one-conversation.png)

```mermaid
flowchart TD
    k[Your knowledge base] -->|links to| i[Index of the project: a line for each stretch]
    subgraph file["The conversation: one id, one file"]
        a[19 to 22 December] -->|compaction| b[22 to 23 December]
        b -->|compaction| c[23 to 24 December, and so on]
    end
    i -->|line 1| a
    i -->|line 2| b
    i -->|line 3| c
```

**In practice:**

1. The conversation of phactory gets full and compacts. You notice nothing new.
2. ph adds one entry to the index of phactory: the conversation's id, its file and the place in it, "5 January 12:50 to 6 January 20:35", and 2 lines such as "Sidebar by project or by tab, its icons and keys. Automations merged."
3. The same entry is written when a session stops, when you branch it, and when a new one starts. A branch says which one it came from.
4. In March you ask "where did we decide that the sidebar has projects?". The global session reads the index, opens the file at that place, and quotes you.
5. Your knowledge base links to the index. It copies nothing.

**What ph has today:** `ph find` searches the words you typed, the title and the project, in every conversation of Claude Code and Codex, and `ph open` resumes it. **What is missing:** the stretches, what the agent answered, and opening a file at a place.

**How:** Claude Code can run a hook before and after a compaction (read in its documentation, not tried here). We do not need it. ph already reads these files for its search, and skips the summary that Claude writes at each mark. It would keep the date and the place, and let Haiku make 2 lines of the summary, for under 1 cent (worked out).

| Option | For | Against |
|---|---|---|
| Nothing | `ph find` finds your own words already | Not the answers, and not where in a long file |
| **An index entry for each stretch** | Hidden from you. Works backwards too. About 100 lines | The format of these files may change with a version of Claude Code |
| A branch at each compaction | Each stretch has an id of its own | 5 sessions in place of 1, and each may think that it is the main one |

**Recommended: the index entry,** in ph's own folder and not in the repository, because it names paths on this Mac. The links stay good as long as Claude Code keeps the conversations. Not known: whether 2 lines are enough to find a decision.

## f. What wakes it

An idle global session costs nothing. Each event that wakes it is one turn, in which it reads its whole talk again. A made-up morning with 6 events, for a talk of 60,000 tokens:

| Event | Each one wakes it | Gathered |
|---|---|---|
| 08:55 the engine asks | Wake 1 | **Wake 1, at once** |
| 09:02 and 09:04 two workers of the harness project finish | Wakes 2 and 3 | Held |
| 09:08 a phactory session is closed | Wake 4 | Held |
| 09:10 the dependency check of shop fails | Wake 5 | **Wake 2, at once,** and it takes the three with it |
| 09:25 a phactory worker finishes | Wake 6 | **Wake 3,** at 09:35 or with your next word |
| **Cost, worked out at 9 cents a wake** | **54 cents** | **27 cents** |

- **What you see:** 6 short messages against 3. The row of the engine is in the sidebar at 08:55 either way.
- If an hour was quiet before, the first wake costs about 48 cents more, in both ways (worked out).
- Over a day with 25 events it is 5.4 dollars against 3.8 (worked out). No run has compared them.

| Option | For | Against |
|---|---|---|
| **Every event, as built** | Nothing to build. What happens while it thinks is told together already | More small messages |
| Gathered by kind | About half | About 30 lines, and a waiting time to choose |
| Haiku decides whether to wake it | Cheapest in front of a dear model | It "answered" an overloaded Mac by itself in 3 of 3 replays, and you would not have heard |

**Recommended: start with what is built and gather later,** as you suggested. ph's log counts the wakes of the two days. Not known: how many there are on a real day.

## g. How it is there

It is part of ph: it opens with ph, and a setting switches it off. This is about 100 lines to build. **What you would see on a first start:**

1. You type `ph`. The φ at the top left is white: the global session is open. It has said nothing and cost nothing yet.
2. The first time only, Claude Code asks whether you trust its folder.
3. You click φ or press `C-a g`. It tells you how things stand. The same key takes you back.

**The paragraph you did not understand.** Other agents have to know that ph and the global session exist. Your idea was a file that is linked into their skills folder while ph runs. The open question was: does an agent that is *already running* notice a file that appears later? Nobody has tried it.

**It does not matter,** because you have something better. The instruction files already hold a few lines from `ph setup`: "when you run in a pane of ph, run `ph skill`". An agent has them from its first word, and `ph skill` always prints what today's ph can do.

| Option | For | Against |
|---|---|---|
| **The lines you have,** and a paragraph on the global session in `ph skill` | Nothing to link or clean up | An agent may not run it |
| A file linked while ph runs | Your idea, no setup | The question above, and a dead link after a kill |

**Recommended: the first.** Not known: how often agents skip `ph skill`.

## h. Automations at the system level

You asked whether many automatic reminders, scheduled runs and pings will go through this. **No: one scheduled run a day, and no pings.** Events do the rest.

- **The repeat of an aged question:** ph itself, by its own clock. It is arithmetic and asks no model.
- **The check after a restart:** not scheduled. ph's return is the event, and the global session looks once.
- **What stalled:** not a daily look. ph tells it after 30 minutes without a sign of work. That is built.
- **Tidying your screen:** when you ask, and when you come back. Never on a clock, or it would undo what you do by hand.
- **The morning summary:** the one real schedule. At 08:00 ph tells the global session "say how the night went".

| Option | For | Against |
|---|---|---|
| All as `ph auto` entries among yours | One place, each can be paused | Your list fills with things you never asked for |
| All inside ph, invisible | Nothing to see | You cannot stop what you cannot see |
| **A mix:** what only counts is in ph, what wakes a model is a `ph auto` entry marked "system" | You see and can pause everything that costs something | One more mark in the list, about 20 lines |

**Recommended: the mix.** In `C-a a` the system entries stand below yours, under their own heading. Today that is one line: `morning · daily 08:00`. Not known: whether you want the summary by clock, or simply when you first speak.

# The visual proposal: what waits for you

**The sidebar becomes the list of what waits for you, and nothing else moves in it.** The two lists and the switch between them go. The entries at the top and bottom stay, unless you want those gone too. These drawings have the real widths: ph's normal sidebar is 34 columns with its frame. The narrow drawing has 20.

The rows are examples, and the questions are shortened.

**1. Nothing waits.**

```
╭────────────────────────────────╮
│ +  New                         │
│ @  Automations                 │
│ #  Projects                    │
│ ────────────────────────────── │
│                                │
│ Nothing waits for you.         │
│                                │
│ ────────────────────────────── │
│ 22 sessions                    │
│ 7 work, 15 idle          C-a w │
│ =  Settings                    │
│ ?  Keys                        │
╰────────────────────────────────╯
```

**2. The morning of 26 December, variant A: by urgency.** The longest wait is first in each group.

```
╭────────────────────────────────╮
│ +  New                         │
│ @  Automations                 │
│ #  Projects                    │
│ ────────────────────────────── │
│ HOLDS UP WORK                2 │
│ ! 2D engine               5h12 │
│   May round 2 start as         │
│   proposed?                    │
│ ! deps-check              3h24 │
│   Take the new versions, or    │
│   wait a week?                 │
│                                │
│ BROKE OFF                    1 │
│ x harness                 3h08 │
│   killed at 10:59, work was    │
│   running                      │
│                                │
│ TO READ                      2 │
│ o phactory                6h05 │
│   the guide is ready           │
│ o shop                     22m │
│   done, 14 tests pass          │
│ ────────────────────────────── │
│ 22 sessions                    │
│ 7 work, 12 idle          C-a w │
│ =  Settings                    │
│ ?  Keys                        │
╰────────────────────────────────╯
```

**3. One row selected.** It opens and shows what a yes and a no change. The session says both when it asks.

```
 the row, selected                    after y
╭────────────────────────────────╮   ╭────────────────────────────────╮
│ HOLDS UP WORK                2 │   │ HOLDS UP WORK                2 │
│▌! 2D engine               5h12 │   │▌! 2D engine               5h12 │
│▌  May round 2 start as         │   │▌  May round 2 start as         │
│▌  proposed?                    │   │▌  proposed?                    │
│▌  yes: round 2 starts now      │   │▌  yes: round 2 starts now      │
│▌  no: it stops and waits for   │   │▌  no: it stops and waits for   │
│▌  what you want changed        │   │▌  what you want changed        │
│▌                               │   │▌                               │
│▌  Enter open  y yes  z later   │   │▌  send "yes"?  Enter  Escape   │
╰────────────────────────────────╯   ╰────────────────────────────────╯
```

- **Enter** opens the session in front of you, also a hidden one, to read or to answer in your own words.
- **`y`** shows what would be sent, and Enter sends it as typed by you. The second key is there so that a slip approves nothing. If it is not a yes-or-no question, or an agent's own permission prompt, `y` opens the session.
- **`z`** is "later". The row goes to a line `LATER 1` at the bottom and comes back after an hour, with its true age. A "no" needs your reason, so it goes through Enter.

**4. A narrow sidebar, 20 columns.** Drawn without the entries. In a small window ph keeps the sidebar, at half of the window at most.

```
╭──────────────────╮
│ HOLDS UP WORK  2 │
│ ! 2D engi…  5h12 │
│   May round 2    │
│   start as       │
│   proposed?      │
│ ! deps-ch…  3h24 │
│   Import what    │
│   was read, or   │
│   finish         │
│   the scan       │
│   first?         │
│                  │
│ BROKE OFF      1 │
│ x harness   3h08 │
│   killed, was    │
│   at work        │
│                  │
│ TO READ        2 │
│ o phactory  6h05 │
│   guide is       │
│   ready          │
│ o shop       22m │
│   done, tests    │
│   pass           │
│ ──────────────── │
│ 7 work, 12 idle  │
╰──────────────────╯
```

**Variant B: one list by age, no groups, no line of sessions.** Also drawn without the entries.

```
╭────────────────────────────────╮
│ o phactory                6h05 │
│   the guide is ready           │
│ ! 2D engine               5h12 │
│   May round 2 start as         │
│   proposed?                    │
│ ! deps-check              3h24 │
│   Take the new versions, or    │
│   wait a week?                 │
│ x harness                 3h08 │
│   killed at 10:59, work was    │
│   running                      │
│ o shop                     22m │
│   done, 14 tests pass          │
╰────────────────────────────────╯
```

| | For | Against |
|---|---|---|
| **A. By urgency** | What costs time is on top whatever else is old. You see at the bottom that work goes on | 3 headings take rows |
| B. By age | Nothing to sort, shortest | The guide you have not read stands above the engine's question. After a few days the top is old reading |

**Recommended: A, at 34 columns.** At 20 a question takes 3 to 6 lines and names are cut. It is one setting, and I have not touched yours.

**What puts a row there and takes it away:** a session that asks or is stuck stays until you answer, or until a yes under your mandate settles it. Something that broke off stays until it goes on or you dismiss it with `x`. Something to read goes when you open it. A later event never covers a row.

**What exists:** the overview (`C-a w`) already puts who waits first, with the reason and the time. `ph waiting` already lists sessions, stopped automations and trouble with the Mac. The status line counts them. **What is new:** the groups and a list that nothing can cover, about 150 lines; "yes changes, no changes" in `ph needs`, about 30; `y`, `z` and `x`, about 60; the repeated notification, about 100.

**The two lists you give up:** I checked your keys in the source.

- **`C-a w`** has every open pane. It follows the same choice of project or tab, and Tab changes it there too.
- **`C-a f`** finds open and past sessions, and `C-t` in it switches to projects. **The direct key for projects is `C-a p`.**

Without the calls of part c this list stays empty at the wrong moment. So the two belong together. Not known: whether you look at a sidebar at all when it is quiet. A week with it tells.

# What I would build first

1. The sidebar, variant A, with rows that nothing can cover.
2. "Done", "stuck" and the row for an end that did not say how.
3. The page of text for B, and the one setting. Then your two real days with it.
4. Hidden sessions, so that the trial of part d can run.
5. The index of conversations. Gathering and Haiku come after the counts.

**What I need from you.** "All as recommended" is enough, or a number with another choice:

1. **The sidebar:** variant A or B? And 34 columns?
2. **The shape:** B for two real days, C one setting away?
3. **Held:** hidden in ph, with shop in Claude's background as the trial?
4. **An end that says nothing:** Haiku reads it, and what it cannot tell stays as a row?
5. **The index of conversations:** in ph's folder, linked from your knowledge base?
6. **Waking:** every event at first?
7. **System automations:** the mix? And the summary at 08:00, or when you first speak?
8. **The mandate:** does it name the global session?

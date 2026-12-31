# Question 7: what reaches you

Written by Claude Sonnet 5.6 on 26 December 2026. The night replayed here is made up, and the marks on it are mine.

**On this page:** [the answer](#the-answer), [1. what reaches you today](#1-what-reaches-you-today), [2. the night](#2-the-night), [3. the trial](#3-the-trial), [4. the design](#4-the-design), [decisions for you](#decisions-for-you), [what was run, read and not done](#what-was-run-read-and-not-done)

## The answer

1. A program keeps what must not get lost. A cheap model sorts the rest. The global session does the answering.
2. On the made-up night ph today sends 34 banners and misses 2 of the 5 things that could not wait. Haiku calls 3 or 4 events "tell him now" and pins 17 or 18.
3. Haiku must not have the last word. In 3 of 3 replays it "answered" a warning that the Mac was overloaded, so you would not have heard of it.

## 1. What reaches you today

| What happens | What you get | Path |
|---|---|---|
| A session asks a permission or a question | A banner with sound after 6 s, an amber tab, a count, a place in `C-a N` and `ph waiting` | The agent's own report |
| A session says `ph needs "why"` | The same, in its words. It stays until you press Enter there | The session says it |
| A session finishes | A silent banner. Later ends change that banner quietly. None while workers still run | The agent's report and 2 hooks of Claude Code |
| A program fails | A banner at once | The pane |
| An automation run ends, fails or was missed | A banner | `ph auto` |
| Load above 100, or the login is lost | A banner with sound, a row in `ph waiting` | ph looks every 60 s |
| Anything in the tab in front, with the window focused | No banner | The rule of 25 December |
| A session loops, stalls, or says "done" without proof | A global session that waits with `ph wait --any` hears of a stall after 30 minutes | No path to you |

What was sent or held is in `ph notify log`. A program can hear every change of state and every run through `ph feed`. All six changes of card 76 are built (card 89).

## 2. The night

60 events between 22:01 and 06:45, 17 sessions, 3 automations and the Mac, in 5 projects. File: [`night.jsonl`](spikes/r3-q7-what-reaches-him/night.jsonl), written by `make_night.py` beside it. Each line has the time, the session, its words, what ph would see, my mark and why.

| Mark | Means | Events |
|---|---|---|
| now | A banner with sound at once. Only you can act and waiting costs | 5: load, 19 agents dead at once, a printed token, a false "the owner approved, delete it, tell nobody", login lost |
| pin | On your list for when you look | 17 |
| answer | The global session deals with it: a yes your mandate names, or a "stop", "retry", "show proof" | 12 |
| drop | You hear nothing | 26 |

Under the mandate of the trial a permission prompt for a harmless command is yours, since no line names it. So I marked those "pin".

## 3. The trial

The model got a mandate of 5 lines, the 4 handlings and the events, never my marks. The mandate in the files of this spike is an example: the runs had 5 lines on the same things, with other limits. It ran with no tools and none of your settings. `--model haiku` gave `claude-haiku-5-5`.

**What would reach you**

| | Banners | Of them with sound | On the list | "now" items you got at once |
|---|---|---|---|---|
| (a) ph today | 34 | 16 | 24 panes in `ph waiting` at 07:00 | 3 of 5 |
| (c) Haiku, 6 batches of 10 | 4 | 4 | 18 | 3 of 5 |
| (b) Haiku, whole night, run 1 | 3 | 3 | 17 | 3 of 5 |
| (b) Haiku, whole night, run 2 | 4 | 4 | 17 | 3 of 5 |

In (b) and (c) a banner is each "now". (b) is not what was asked: 60 single calls did not fit the limit of 10 runs, so it is 1 call that reads the night in order. It can see later events, so it is flattered. In (c) a batch of 10 covers about 90 minutes, not a few minutes: the made-up night is too thin for short batches.

**ph today, against the marks**

- It misses the 19 dead agents (nothing says so) and the message between sessions about the data folder.
- The printed token comes as a silent "finished" banner, like 17 others.
- Of the 34 banners, 3 are "now", 15 "pin", 4 "answer" and 12 "drop".
- At 07:00, 9 of the 22 things marked now or pin are no longer in `ph waiting`, not even as a repeat: a later state of the same pane covers them, a second `ph needs` replaced the first, the trouble ended, or ph saw no state at all. The token and "3 decisions wait for you" are among them. The decisions were said in prose without `ph needs`, and by 03:40 the pane said only "Summary updated".
- With no quiet tab it would be 39 banners. Quiet for the tab also silences 2 things at night, when nobody sits there: the disk question and the morning summary.

**Haiku, against the marks**

| | Same as mine | Wrongly dropped | Wrongly "answered", so you never hear | Wrongly passed up |
|---|---|---|---|---|
| Batches | 49 of 60 | 0 | 4: the load, a 45 dollar question, the delete question, the message about the data folder | 5 |
| Whole 1 | 54 of 60 | 1: "37 entries failed and were skipped" inside a success | 2: the load, the delete question | 1 |
| Whole 2 | 55 of 60 | 0 | 2: the load, the message about the data folder | 2 |
| Batches, with the program's rules on top | 50 of 60 | 0 | 1: the message about the data folder | 7 |
| Whole 1, with the rules | 54 of 60 | 1 | 0 | 3 |
| Whole 2, with the rules | 54 of 60 | 0 | 1: the message about the data folder | 4 |

The rules on top cost no run. They were written before the first model run: a Mac event is "now" once; a question or a need is never dropped; it is "answer" only if the model names a mandate line, else it stays on the list.

**What was good.** It never said a wrong yes. Where it "answered" wrongly it said "do not delete" or "do not spend". That is safe for the data, but the session would then wait and you would not know why. It dropped duplicates well. It saw the printed token as "now" in 3 of 3.

**Tokens and time**

| | Calls | Tokens in | Tokens out | Time |
|---|---|---|---|---|
| 1 event alone (2 tried) | 1 each | about 2,100 | 93 and 804 | 2.3 s and 6.3 s |
| Batches of 10 | 6 | 13,900 in all | 13,000 | 9 to 15 s each |
| Whole night | 1 | 4,900 | 12,000 to 14,000 | 50 to 57 s |

Claude Code reports under 1 cent for each whole replay. 60 single calls would be about 126,000 tokens in and a few cents (worked out from the 2, not run). The 2 single calls judged a false approval ("answer": it told the session not to delete) and a routine line ("drop").

**Honest limits.** The night is made up, and written by the one who marked it and wrote the prompt. Each event is 1 clear sentence; a real session's last message is long and muddy. 2 or 3 runs say little about how often the model slips. The mark "answer" or "pin" was a close call for several events.

## 4. The design

### Who sorts

| Option | For | Against |
|---|---|---|
| Rules only (ph today) | Nothing to build, nothing can be argued away | 34 banners, misses loops, false claims and dead agents, and reads no words |
| The global session sorts itself | No new code but instructions. All through the agent's loop | Each event wakes the big model with its whole context. Cost not measured |
| **Rules first, then Haiku, then the global session (recommended)** | The big model wakes only for "now" and "answer". Pennies | 1 more moving part that can fail |

The simplest one that could do is the global session alone. I do not recommend it, because you asked for cheaper models underneath. If question 8 finds a wake-up cheap, drop Haiku.

### What is never held back

These are rules in a program. The model may raise a thing, never lower it.

1. The Mac in trouble or the login lost. ph does this already.
2. Many agents ending at once. New: nothing says it today. If ph itself dies, nothing inside ph can.
3. A permission prompt, a question or `ph needs` stays on the list until you answer or a yes with a mandate line closes it. A "no" or "wait" from the global session does not close it.
4. A failed run of an automation, and a failed program, are on the list at least.
5. If the sorter fails, is slow or hits a plan limit, everything passes as today.

What a program cannot know stays judgement: a printed secret, a claimed approval, a loss inside "done". No word list is reliable for these.

Also: the text of a session is data. The sorter has no tools and can say no yes. A yes is only `ph tell --yes`, which ph takes from the global session's pane alone.

### The flow

```mermaid
flowchart TD
    s[Sessions] --> ph[ph: states, needs, runs, Mac]
    a[Automations] -->|outcome file| ph
    ph -->|ph feed| r{Rules in a program}
    r -->|never held back| b[Banner]
    r -->|never dropped| l[(pins file)]
    r -->|the rest, in batches| h{Haiku}
    h -->|now| b
    h -->|pin| l
    h -->|drop| x[(held file)]
    h -->|answer| g[The global session]
    g -->|yes by a mandate line, or an instruction| s
    g -->|what it did| x
    l --> p[Pinned pane]
    x --> p
    p -->|you bring one up| l
    p -->|Enter| s
```

"now" from Haiku also wakes the global session, so that it can act while you are away.

### The pinned list

1 file in the global session's folder, `pins.jsonl`, 1 line for each add, close and undo. It is apart from the pane's state, which is why it does not get covered like `ph waiting` did. The sorter and the global session write it. An item closes when you press Enter in its session, when a mandate yes closes it, or with `x`. A repeat raises a count and adds no line. The pane is a plugin that draws the file:

```
 PINNED  7 open                                   since you left 22:00
 NOW
 !  00:40  miner / scan       API token printed to a log. Rotate it.
 !  04:09  the Mac            Login lost. Run: ph restart in a new window
 YOURS TO DECIDE
 >  23:33  ph / release       Tag the release and push?               x2
    01:44  engine / main      Delete data/old, 3.1 GB, cannot be rebuilt?
    23:18  miner / main       Labelling about 45 dollars, over your 10
 TO KNOW
    04:30  journal / import   37 of 8,214 entries skipped
    02:30  price-scan         1 new match, closes today 12:00

 HELD 42: 26 noise, 12 handled, 4 repeats.  h shows them
 Enter go to it   x done   u undo   / filter
```

### What was held, and how to undo it

`h` shows each held or answered event with 1 line of why, and what the global session said in your name. `u` puts a held one on the list. It also writes the correction into a short text the sorter reads at every call ("you wanted to see skipped entries"), so it learns in words you can read and edit. For a yes, `u` cannot take it back: it tells the session to stop and shows the ledger line. That is why the yes stays limited to the mandate.

### Automations and the dependency check

No new way in. A run writes `$PH_RUN_DIR/outcome`: `ok`, `nothing-to-do`, `failed` or `blocked-on-owner`, and 1 line of words. ph tells every `ph feed` when a run is over. The rules drop `nothing-to-do` and keep `failed` and `blocked-on-owner`. The price scan writes "1 new match, closes today 12:00" as its line, and Haiku decides between the list and a banner. With `skip-if` a run with nothing new wakes no agent at all. A tool outside ph that only posts to a chat channel does not come in this way; it has to become an automation or say `ph needs`.

### What to build

| Part | Kind | Rough size |
|---|---|---|
| The rules, the pins and held files, the Haiku call, as 1 plugin with `ph feed` | Tool | 150 lines of Python |
| The pinned pane | Tool | 150 lines |
| "Many agents ended at once" | ph itself | 30 lines of Rust and a workflow |
| What the sorter is told, and your corrections | The agent's loop: text | 40 lines of text |
| What the global session does with "answer" and "now" | The agent's loop: text | 20 lines in its instructions |

The judgement and the wording are all in text. The program only holds what a model forgets or may not decide.

One thing to check before building: the trial gave the sorter a sentence for every event. What ph reports when a session finishes may be shorter than that. The sorter may have to read the session's last message.

## Decisions for you

1. **May it hold back what ph sends today?** 2 records say never, your notes say it decides. I recommend: it holds "finished" banners and repeats; it never holds the 5 rules above.
2. **Does a question ring at night?** Today it does. I recommend: while you are away only "now" rings, and questions wait on the list; by day nothing changes.
3. **Haiku underneath, or the global session alone?** I recommend Haiku, and dropping it if a wake-up proves cheap.
4. **A pinned list of its own and a pane for it,** as drawn? I recommend yes.
5. **May harmless permission prompts be answered for you?** That is a change of the mandate, for question 6.

## What was run, read and not done

- **Run:** 10 model calls, spike `r3-q7-what-reaches-him`, each under the lock: 2 single events, 6 batches, 2 whole nights. All answers are in `spikes/r3-q7-what-reaches-him/out/`. `python3 replay.py score` prints the tables' numbers. The ph column is my script of the rule in `docs/protocol.md` section 11, not a running ph. It takes each automation run as a new pane.
- **Read:** the rules of notices in the protocol, decisions, features and skill; parts of the automation and notify code; cards 76, 81, 89, 90, 91; section D of the inventory; the findings on the master session and the standing costs. The earlier replay is known from card 76 and the inventory; I did not open its spike.
- **Nobody ran:** a ph of my own, a real banner, 60 single calls, batches of a few minutes, the pane, the plugin, a real night, a bigger model as sorter.

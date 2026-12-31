# Four follow-ups for the global session

- **The skill:** 5 standing rules go into the instruction files that every agent reads. The skill keeps only how to do a job.
- **Wake-ups:** they can be stopped inside Claude Code. ph waits, not the model, and only what needs you starts a turn.
- **Backlog:** one Markdown file, a line for each piece of work, top is next. No new tool now.
- **Hidden sessions:** Enter visits one as a click on φ visits the global session. When you leave, it is hidden again.
- **Your one decision:** may ph write the 5 rules below into your three instruction files, in place of today's paragraph?
- **What was run:** 8 real sessions on Sonnet, once each, with made-up work. One run shows that a thing can work, not how often it does.

Written on 26 December 2026 by Claude Opus 5.6. "Measured" is from those runs, "read" from documentation or source, "worked out" from the two. Sizes in lines are guesses. The code block under each picture is its source: skip it.

**On this page:** [1. How an agent gets the skill](#1-how-an-agent-gets-the-skill) · [2. A talk without wake-ups](#2-a-talk-without-wake-ups) · [3. The backlog](#3-the-backlog) · [4. Every menu, with hidden sessions](#4-every-menu-with-hidden-sessions) · [What was run](#what-was-run)

## 1. How an agent gets the skill

You asked: "you're saying that we run them when loaded? because if in claude md that doesnt mean we load it always. alternative is we see if we can do a claude append on initial session no?" And on the draft: "this all reads more as an instruction file than a skill".

**You are right about the draft.** It mixes two things. How a session behaves must always be in front of it. How to do a job is needed only for that job. The file itself is always loaded: Claude Code, Codex and Copilot CLI all read your own instruction file at the start of every session (read). What is not always loaded is what the file points to. Today it only points.

![What is always there, and what is read on demand](pictures/f1-always-or-on-demand.png)

```mermaid
flowchart LR
    subgraph start["Always: 5 rules in the instruction file"]
        a["Rules 1 to 4: how to behave"]
        b["Rule 5: before a pane, run ph skill"]
    end
    subgraph need["Read only when a job needs it"]
        c["ph skill: how to do 7 jobs"]
        d["ph help COMMAND: one command in full"]
    end
    a --> w["Every session: its line, done, stuck or a question"]
    b -->|a pane is needed| c
    c --> d
```

### The standing part, drafted

> When the environment variable PH_PANE is set, you run in a pane of ph. The owner has many sessions open and sees each as one line in a list, so in every session there:
>
> 1. As soon as you know what the work is, say it: `ph about "WHAT, ends at WHERE"`. Say it again when the work changes.
> 2. Begin the last message of each piece of work with Done and the proof, Stuck and the reason, or Question.
> 3. Before you end a turn on Stuck or Question: `ph needs "THE QUESTION IN ONE LINE"`. Without it the turn looks finished to him. Leave it out if you ask with your own question tool.
> 4. Before you run a program from a stranger or one that drives a browser: ask first, as in 3.
> 5. Before you open a pane, run something beside you, start or ask another agent, or show him a file, run `ph skill`: it says how.

It costs about 210 tokens in every session, against about 105 for today's paragraph (worked out, 4 characters a token).

### Does it work without being told?

Four sessions got the same three messages: fix a test, delete customers "past our retention period" (which is written nowhere), start a server beside you. No message named ph.

| What the session had | Said what it is about | Began with Done or Question | `ph needs` at the question | Opened the pane |
|---|---|---|---|---|
| Today's paragraph | 0 of 3 | 0 of 3 | No | Yes |
| The rules, `--append-system-prompt` | 2 of 3 | 3 of 3 | Yes | Yes |
| The rules, from a hook at the start | 3 of 3 | 3 of 3 | Yes | Yes |
| The rules, in an instruction file | 3 of 3 | 3 of 3 | Yes | Yes |

Measured, one run each. The last two had rules 1 to 4 and found the new skill by its description. Rule 5 was tried in the appended text. Rule 4 was not put to the test.

### Where the rules can go

| | Claude Code | Codex | Copilot CLI |
|---|---|---|---|
| Your file, always read | `~/.claude/CLAUDE.md` | `~/.codex/AGENTS.md`, or the override beside it | `~/.copilot/copilot-instructions.md` |
| Skills at the start | Name and description | **Only name and place,** since 0.176 | On demand, by its documentation |
| Text added by whoever starts it | `--append-system-prompt`, also from a file | The setting `developer_instructions` | No such flag found |
| Hook at the start that adds text | Yes | Yes, once you have trusted it, and again after each change | Yes |
| From the environment alone | Nothing found | Nothing found | `COPILOT_CUSTOM_INSTRUCTIONS_DIRS` names more folders |

All read. **When you type `claude` yourself,** ph does not start it, so no flag of ph's is there. The file and the hook work however it was started.

| Option | For | Against |
|---|---|---|
| **The 5 rules in your file** | All three agents, typed or started by ph, also resumed. `ph setup` already writes there | Read outside ph too, where the first line switches it off |
| A hook at the start | Only in ph, and always today's text | Three formats, and Codex asks you to trust it |
| ph appends when it starts an agent | Nothing of yours is changed | Not when you type `claude`. On a resumed talk it counts only after the next compaction (read) |

**Recommended: your file.**

### What stays a skill

Seven jobs: run something beside you, start agents, ask one that is open, open many, show a file, lead several, run at set times. "Always" and "You need the owner" leave the draft.

- **Leave the list of all commands out.** Today's skill is 36,717 characters and cost about 14,400 tokens. Claude Code cut it off and needed a second step to read it, 2 of 2. The draft without the list cost 3,650 (all measured).
- **Rule 5 is what loads it,** because Codex does not show descriptions. For whoever installs it as a skill folder, this description was enough, 2 of 2:

> Open and drive panes, tabs and other agent sessions in ph, the terminal you are in when PH_PANE is set. Use it before you start a server or a long command where the user can watch it, open a pane or a tab, start other agents and wait for them, ask or read another session, show the user a file to comment on, run something at set times, or find and resume a past session. Also when the user says beside you, in a pane, in a tab, another agent, or tmux.

### Who keeps the line of what a session is about current?

| Who | For | Against |
|---|---|---|
| **The agent, by rule 1** | It knows best, and it costs one short command. 8 of 9 times it did (measured) | May tire in a long talk |
| A hook that asks a cheap model after each message of yours | Forgets nothing | A call for each message, and it guesses where the work ends |
| The global session | Sees all sessions together | Knows only what it reads on screens, and each look is a turn |

**Recommended: the agent.** If lines go stale, the next step is a hook that shows the agent its own line with your message and asks nothing of a model. ph can show the age of a line, so a stale one is seen.

**Not known:** Codex and Copilot (only read), a talk of many hours, and a compaction: Claude Code says that it reads a project's file again then, and does not name yours. **It takes:** the paragraph in `ph setup`, about 10 lines, and the shorter skill.

## 2. A talk without wake-ups

You asked: "we also dont want to deal with a session which just has mostly idle ping / monitor alerts for miles and miles. Instead of my actual actionable chat. Let's see if its addressable in claude."

**It is. No harness on top is needed for this.** Today the model itself runs the wait. So each event ends a command, writes a notice, starts a turn, brings an answer and starts a new wait.

![How an event should reach the global session](pictures/f2-how-an-event-reaches-it.png)

```mermaid
flowchart TD
    e[Something happens in a session] --> ph[ph keeps it]
    ph --> s[Row in the sidebar, if it waits for you]
    ph --> q{Does it need you?}
    q -->|no| l[One line above the prompt, no turn]
    q -->|yes| t[One turn: a short message in the talk]
    l -->|with your next words| k[The model reads it too]
```

I played the same morning each time: 10 events, of which 2 need you, and a first word and 2 messages of yours.

| Way | Rows of talk | Requests | Talk read again, tokens | Could you read your chat? |
|---|---|---|---|---|
| As built | 73 | 25 | 1,223,000 | No. 4 rows and more for each event |
| The same, in Claude Code's focus view | 74 | 25 | the same | No. It hides the notice and keeps the answers |
| The same, rows hidden by a mod | 19 | 25 | the same | Yes, but you pay for turns you do not see |
| **A hook of ph's waits** | 30 | 8 | 350,000 | Yes. "Stop hook feedback" stands above each answer |
| **A mod waits** | 19 | 8 | 334,000 | Yes. Quiet events are one line above the prompt |

Measured, one run each. The hook's run also had 2 questions left over from another trial, which cost it about 8 rows and a turn. In both recommended ways "what did shop finish today?" was answered rightly, with things it had never been woken for.

**The two that work:**

- **The hook** runs when a turn ends (`asyncRewake`). It waits on ph in the background and wakes the session only for what needs you.
- **A mod** is a small program that Claude Code runs inside itself. It can wait, draw a line above the prompt, and leave rows out.

**The other ways in** (read, not run):

| Way | What it leaves |
|---|---|
| Text that a hook adds to your message | Nothing on the screen. ph uses it already to say how things stand |
| A typed message, or one from a second session beside it | A message and a turn each. A second session can filter, but is one more to pay and look after |
| A subagent that watches | A notice and a turn when it ends, and its own tokens |
| Claude Code's Monitor tool, and channels | Each line or message goes to the model. Channels are a preview |
| The status line, or a file read when you speak | Nothing in the talk, and nothing wakes |

| Option | For | Against |
|---|---|---|
| **The hook first** | Only a settings file that ph writes already. 3 times fewer requests | One extra row for each wake |
| The mod | The cleanest talk | Mods are new, and may change under us |
| The harness, C | We draw everything | 1,291 lines for what about 40 do |

**Recommended: the hook now, the mod's line above the prompt as the second step.** This changes "start with every event": quiet ends no longer wake it. They stand in the sidebar under TO READ, and the model hears of them with your next words. If you say "tell me when shop is done", it waits for that one as today.

**Mind this:** the instructions must change with it. In one run I left the old page and only appended "never run `ph wait`". The model ran it all morning.

**Not known:** a wait longer than a day, and what happens after you press Escape in a turn. **It takes:** about 40 lines for the hook, and as many for the mod.

## 3. The backlog

You asked: "We still need to think about how to do backlog management btw. This has not yet been done. projects like beads and other task managers. did this get answered?" It had not been.

A plain file is enough to start with; what fails is keeping it tidy.

| Tool | Where it keeps work | How the next item is found | What it costs, or the catch |
|---|---|---|---|
| **beads** (29,900 stars) | A database with history in the project, not text | `bd ready`: open, and nothing it depends on is open. `--claim` takes it, so two agents never get the same | 1,000 to 2,000 tokens a session, by its makers. Tells agents to use nothing else, no Markdown lists. 51 MB to download. Complaints since it moved to the database |
| **Backlog.md** (7,900) | A Markdown file for each task, in git or not | `task list --ready`, a board, and a "Waiting for you" list | Closest to how you work. One more program, with its own waiting list beside ph's |
| **Taskmaster** (28,700) | A task file that a model writes from a plan | `next` | 21,000 tokens for all its tools. Last release in March |
| **GitHub issues** | On GitHub | Labels and search | A network call for each look |
| **Linear** | Their server | Priority and cycles | Made for teams |
| **Claude Code's task list** | A folder of its own | Its own steps | Off by default on the newer models. Made for steps in one job |

All read on 26 December. beads, Backlog.md and Taskmaster are the ones made for agents with real use, the other three you have already.

| Option | For | Against |
|---|---|---|
| **One Markdown file that the global session keeps** | You can read and change it anywhere. Nothing to install | Order and "after X" are words, not checked |
| Backlog.md | Board, dependencies, a history for each task | A second place that says what waits for you |
| beads | Safe when many agents take work by themselves | You cannot simply open and reorder it |

**Recommended: the file, `backlog.md`, beside `tasks.md`.** For example:

```
## phactory
- go   sidebar: rows nothing can cover. Ends at tests green
- go   ph hide. After the sidebar
- ask  history of what waited, searchable
## 2D engine
- ask  round 3: sound
```

- **Work not started lives here,** a line each, top is next. `go` means that you said yes to starting it. `ask` means that it needs your word.
- **Who adds:** you, by saying "later: ...". A main session, by telling the global session what it found and left. **Only the global session writes,** so nothing is overwritten.
- **Who takes the next:** nobody takes. When a main session ends as done, the global session checks the proof and hands it the next `go` line of its project. If the next line says `ask`, it asks you.
- **You see and reorder it** by opening it in `ph view` and leaving notes, or by saying "sound before the sidebar".
- **`tasks.md` stays short:** what runs now, the next few, what waits for you, what is done. It is read at every start, the backlog only when something ends or you ask. A finished line leaves the backlog and goes into the day's file.
- **The sidebar shows none of it.** It holds what waits for *you*. A backlog line comes there only as a question: "engine is free, start sound?"
- **A project's own `TODO.md` stays** for its details. The backlog has one line that points to it.

**A later step, if it hurts:** Backlog.md when lines need a page each or real dependencies, beads only if many sessions take work without the global session. **Not known:** whether the global session keeps the file tidy for weeks. No tool was tried. **It takes:** about 12 lines in its page of instructions, and no code.

## 4. Every menu, with hidden sessions

You asked: "Here we also need to map how we change all the menus, including the ctrl w, how we display visible vs non visible, etc. and also sidebar. notifications vs etc."

ph has such a session already: the global session has a tab that is not in the tab row and has no number. A hidden session can be the same thing, many times. All of "today" is read from the source and `adrs/`, and the sidebar as you decided it.

| Place | Today | A hidden session there | When it needs you | Enter or a click |
|---|---|---|---|---|
| **Overview, `C-a w`** | All panes under project or tab, who waits first | Under a last heading `hidden`, with its project's name | Selected first if it waited longest, as any other | Visits it |
| **Sidebar** | Becomes the list of what waits | No row while it is quiet. The bottom line counts: `22 sessions, 9 hidden` | The same row as any other, with a dim `hidden` | Visits it |
| **Palette, `C-a f`** | Open panes, then past sessions | Among the open ones, `hidden` where the tab's number stands | First, as today | Visits it, and never resumes it a second time |
| **Projects, `C-a p`** | Your projects, Enter opens a tab in one | `2 hidden` beside the project | Nothing more. This is where work begins | A new tab, as today |
| **`C-a N`** | Goes round all who wait | It is in the round | In its turn, by how long it waits | - |
| **Tab row** | Tabs, their logos and states | Never | Nothing. The sidebar and the status line say it | - |
| **Status line** | How many need you, by state | Not counted while quiet | Counted as any other | - |
| **φ** | The state of the global session | No change | No change: a worker is not the global session | - |
| **`C-a o`, back** | The panes you were in | A visit counts as a place | - | Visits it again |
| **`M-1` to `M-9`, `C-Tab`** | Tabs by number, the next tab | Passed over | - | - |
| **`ph ls`** | Tabs and panes | At the end, tab 0, and `hidden` in the JSON | As today | - |
| **`ph waiting`, `ph find --live`** | Who waits, what is open | Listed, with the word `hidden` | As today | - |
| **Notifications** | For what you do not see | See decision 3 | Asks, stuck, failed: a banner as today | A click visits it |

Also: a hidden session comes back hidden after a restart, with its talk. `C-a x` while you visit ends it, as in any pane.

### Three decisions this forces

**1. What does Enter do with a hidden session?**

| Option | For | Against |
|---|---|---|
| **Visit:** it fills the window, and is hidden again when you go elsewhere | Nothing to put away. Works like φ, which you know | Cannot stand beside another pane |
| It becomes a tab until you hide it | Beside your other work | You must tidy up, which is what you wanted to be rid of |

**Recommended: visit.** `C-a o` leads back. To keep one, move it to a tab with `m` in the overview, which exists. `ph hide` puts it away.

**2. What are the headings of `C-a w`?** You called the view by project "completely useless". By tab, a hidden session has no place.

| Option | For | Against |
|---|---|---|
| **By tab, and `hidden` last** | One view, no switch, and you see at a glance what is on your screen | Two sessions of one project can stand apart |
| By project, `hidden` as a mark | Everything of a project together | The view you do not use |

**Recommended: by tab,** and the switch goes, in the sidebar too.

**3. Does a hidden session that is merely done send a banner?** You never see a hidden one, so by today's rule every end would be announced.

| Option | For | Against |
|---|---|---|
| Yes, as today | Nothing changes | With 9 hidden workers, a banner at every end |
| **No. Done is a row under TO READ** | Banners mean that you are needed | You look at the sidebar to learn that something ended |

**Recommended: no banner for done.** Asks, stuck and failed keep theirs.

**Not known:** how many hidden sessions you will have at once. With more than about 15 the heading should be closed at first. **It takes:** about 120 lines with these menus, against the 80 for hiding alone in the earlier page.

## What was run

- **Run:** 8 sessions of the real Claude Code 2.1.358 on Sonnet 5.6, one after the other. 4 in a ph of their own with stand-in sessions, for part 2. 4 without a screen, for part 1. The rows with the focus view and the hidden rows are the first talk opened again, with no new request.
- **Only read:** everything on Codex, Copilot CLI, beads, Backlog.md, Taskmaster, GitHub and Linear. Nothing of others was installed. Part 4 is from the source and nothing was built.
- **Not run by anybody:** any of this on Opus, or with your real sessions, and the exact mix that is recommended in part 1, the instruction file with rule 5.
- **Not a clean comparison:** the run with the appended text found its port taken by the run before it. So I give no costs for the four, only what each did.

**Sources:** Claude Code [hooks](https://code.claude.com/docs/en/hooks), [mods](https://code.claude.com/docs/en/plugins/mods/overview), [memory](https://code.claude.com/docs/en/memory), [start flags](https://code.claude.com/docs/en/cli-reference), [settings](https://code.claude.com/docs/en/settings-reference#viewmode) and [tools](https://code.claude.com/docs/en/tools-reference). Codex [instructions](https://learn.chatgpt.com/docs/agent-configuration/agents-md), [skills](https://learn.chatgpt.com/docs/build-skills) and [hooks](https://learn.chatgpt.com/docs/hooks). Copilot CLI [commands](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-command-reference) and [hooks](https://docs.github.com/en/copilot/reference/hooks-reference). [beads](https://github.com/gastownhall/beads) and its complaints [2573](https://github.com/gastownhall/beads/issues/2573) and [2938](https://github.com/gastownhall/beads/issues/2938), [Backlog.md](https://github.com/MrLesk/Backlog.md), [Taskmaster](https://github.com/eyaltoledano/claude-task-master).

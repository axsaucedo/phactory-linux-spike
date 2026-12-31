# Question 10: the global session runs your ph screen, and how it keeps track

2026-12-26, by a worker on Claude Opus 5.6. Source read at `01de4027`. Everything was run in a ph of its own with fake agents, never in yours.

**On this page:** [the answer](#the-answer), [1. what ph can do today](#1-what-ph-can-do-today), [2. how it keeps track](#2-how-it-keeps-track), [3. the trial](#3-the-trial), [4. the rule for main sessions](#4-the-rule-for-main-sessions), [5. the parts you have built](#5-the-parts-you-have-built), [what to build](#what-to-build-in-order), [what you decide](#what-you-decide), [what was run and what was not](#what-was-run-and-what-was-not).

## The answer

1. **It can tidy your screen today, with no change to ph.** 12 sessions in 12 tabs became 5 tabs: one for each project's main session, and one called `background` in which the other 8 go on running. Sonnet did it from a written rule of 10 lines, in 20 seconds and 19 commands, with none refused.
2. **It needs no database and no reconciliation loop.** ph knows what is open and how each session is. The one thing ph does not know is which session is the main one of a project, also when that is stopped. That is one line for each project in a Markdown file that the global session keeps.
3. **The first thing to build is small.** A real hidden state, `ph hide`, is about 80 lines. Before it, about 45 lines in 3 other places help more.

## 1. What ph can do today

"Works" means that I called it as the global session would, from its own pane.

| What | Works | What is missing |
|---|---|---|
| Move a session into another tab, `ph move-pane` | Yes. The program goes on, and what you look at stays | The number of a tab changes when another one goes |
| Name, order and arrange tabs: `rename-tab`, `move-tab`, `layout` | Yes | They take a number and not a name. There is no word for "last" |
| Group the sidebar by project | Yes, by itself. A row stands under its project whichever tab it is in | A program can close all headings with a key press, but not one heading, and it cannot see which are closed |
| Pin a project, `ph look pin=DIR` | Yes | Nothing |
| Say what a session is about, `ph about` | Yes, also for another session, and it is there after a restart | It is lost when the session is closed and opened again, and `ph find` does not search it |
| Close a session while its program goes on | **No.** Closing ends the program | This is the gap |
| Find a session, `ph find` | Yes, running and stopped, by its title, its folder and what you typed | Not by its `about` line. A row of a plugin is not found either |
| Open a stopped session, `ph open` | Yes, in its folder with its conversation. One that runs is not opened twice | It comes back as `p14`, without its name or `about` line |
| See all sessions, `ph ls --json` | Yes | Nothing says how long one has been idle. `ph find --json` has when each last changed |
| Bring something to the front, `ph focus` | Yes. It moves what you look at | Nothing. The rule must say: only when you asked |

**Can a session run with no visible tab today?** Not one that you opened in ph. Every open pane is in a tab. There are two ways near it:

- **A tab used as a shelf.** All that you do not need to see sits in one tab, `background`. I had 10 running sessions in it. It is full at 4, unless the tab is put into a grid after each move (`ph layout N tiled`).
- **A Claude session in the background, with a row in ph.** `claude --bg` runs without a pane, and the plugin `detached` can show a row for it. I tried the ph half with a stand-in: the row is there, going to it opens a tab, and after closing that tab the row is back and says `working`. That is hidden, opened and hidden again with no change to ph. The Claude half was tried on 25 December with a scripted model (the meta-harness record, `claude-attach.md`).

### Three ways to have "hidden but running"

| | A. The shelf tab | B. `ph hide` | C. Claude's own background |
|---|---|---|---|
| Lines | 0 in ph, a rule in its instructions | About 80 in ph, and 3 or 4 workflows | 0 in ph, about 60 to 80 in the plugin |
| What you see | One more tab at the end | No tab. The row stays in the sidebar, under one closed heading | A row, no tab |
| Found by search and opened | Yes | Yes | The row opens. `ph find` does not find the row |
| After a restart of ph | The conversation is back, the running work is cut | The same | The work goes on |
| Which agents | All | All | Only Claude Code |
| Weak point | Each session there is redrawn at the size of its small box | None that I know. Not built | Marked as a research preview by Anthropic. Not run by me with the real Claude |

**Recommendation: A now, B when A bothers you, C only for work that must outlive ph.** C belongs to question 2.

**Why B is small.** A plugin's row is already something in no tab: ph lists it, counts it, and opens a tab when you go to it. B gives an ordinary session the same state. My count, from reading: 15 lines for the request, 15 for saving and restoring, 20 for the closed heading, 15 for `ph ls` and `move-pane`, 15 for the command and its help. Hidden tabs in place of hidden sessions would touch more, since the numbers of the tabs are used in many places.

## 2. How it keeps track

### What must be known

| What | Who knows it already |
|---|---|
| Which sessions are open, in which project and tab | ph |
| How each is: working, asks, needs you, finished and not looked at | ph |
| What each is about, and who opened it | ph |
| What is shown and what is in the background | ph: the name of the tab says it |
| How long one has been still | ph's search, from the time of the last change in the conversation |
| Which stopped sessions there are | ph's search, from the agents' own records |
| **Which session is the main one of a project** | **Nobody.** This is the one line to keep |

### Where it lives

The global session keeps `projects.md` in its folder, a line for each project:

```
| Project | Folder | Name | Session | About |
| infra   | ~/code/infra | infra-main | <id> | the move to the new cluster |
```

It holds no state. "Working" or "idle" in that file would be wrong an hour later, and the built version of the global session already has the rule that a state is never written down. You can read and change the file yourself.

**Why no database.** There are perhaps 10 projects, one writer, and nothing to look up that ph does not answer. A database would be a second place that says how things are, and then somebody must keep the two the same.

### Which pattern

**The model looks, compares and acts, at set moments.** That is reconciliation, with the model as the loop's body and events as its clock:

```mermaid
flowchart LR
    w["ph wait --any ends:<br/>something happened"] --> l[Look: ph ls --json<br/>and projects.md]
    o[The owner says something] --> l
    l --> c{Is something not<br/>as the rule says?}
    c -->|yes| a[A few ph commands] --> w2[Wait again in the background]
    c -->|no| w2
    w2 --> w
```

**Why not a program that does it all the time.** Such a loop would undo what you do by hand. You open a session from the background, and it puts it back. Kubernetes can work that way since only one side writes what is wanted. On your screen you are the other side. So the global session arranges things at 3 moments only: when you ask, when it starts or stops a session, and when you come back after being away. In between, your hand wins.

**Events alone are not enough.** After a restart of ph the old number is worthless. ph says so (`ph was restarted since that number: look at ph ls`), and then a fresh look is the only right thing. Since it always looks anyway, a missed event costs time and not truth. ph also tells no wait that you moved something yourself, which I tried.

### What it survives

| What happens | What is lost | Evidence |
|---|---|---|
| ph restarts | Tabs, names, `about` lines, `needs` and conversations come back. What was working is idle, and its work was cut | Run, with fakes |
| Its own context is compacted | Nothing. ph tells it the state again after each compaction | Built, read, not run by me |
| It is replaced by a fresh one | Nothing that matters. A fresh Sonnet with `ph ls` and `projects.md` took up the right stopped session | Run once |

### Whose job is what

| The model | ph, or a tool |
|---|---|
| Which session is the main one, and what may go to the background | What is open and how it is, always true |
| When to start, continue or stop one | Waking it when something happens |
| What you are told | Never typing into an open question, never opening a conversation twice (`ph open`) |
| Writing `projects.md` | Bringing it all back after a restart |

### How others do it

| | What it keeps, and where | What keeps it true | What to take |
|---|---|---|---|
| Kubernetes | What is wanted, in one store. What is, is looked at | Many small loops that compare the two for ever | Wanted and actual are two things. Write down only what is wanted |
| Gas Town | Work items in a ledger in git, sessions are replaceable | A patrol, and a heartbeat every 3 minutes | One command that tells it all again. Not the patrols: its own issues tell of ones that wake for nothing |
| cmux | A file for each agent: session, folder, process, state | Agent hooks. Above 12 terminals it stops the oldest idle one that is out of view, and resumes it when you look | Never stop one that is visible, working or asking. That is their rule and it is right |
| Claude's agent teams | Files for the team, its tasks and its mail | Members tell the lead when they go idle | The warning in their documentation: a task's status can lag, since members forget to mark it |
| Claude's background sessions | Its own supervisor | It may stop one that nobody has opened for an hour, and resumes it on the next word | The same idea as cmux: stopping is invisible if coming back is quick |
| Hermes | A board in SQLite for work that outlives a session | Looks every 60 s for dead workers | Nothing now. It is for many workers without a screen |

Read in the documentation of Kubernetes, Claude Code, cmux and Gas Town today, and for Hermes in `kb/projects/`. None of it was run by me.

## 3. The trial

The scene: 4 projects with 3 sessions each. In each project one main session. 5 work, 1 asks for permission, 1 says that it needs you, 5 have finished.

**Before:** 12 tabs, 3 of them called `shop`, 3 `search`, and so on. The sidebar does not fit.

**After:** `shop`, `search`, `docs`, `infra`, `background`. With `C-a e` the sidebar is 4 lines, each with how many sessions it has and whether one waits.

| Who did it | Time | Result |
|---|---|---|
| A script of 20 lines | 0.5 s | As above. Run a second time it moves nothing |
| Sonnet with a rule in words | 20 s, 19 commands, 0.10 dollars at list price | The same screen. No command failed, nothing was closed, what was in front stayed there. It ended by saying who waits for you |

Then a fresh Sonnet was told "Go on with infra. And put the cost of last month where I can see it." The main session of infra had been stopped before. It resumed that one and not one of the other two, brought the cost session out of the background and to the front, and said so. 17 seconds, 0.10 dollars. One flaw: it resumed infra but did not tell it to go on, so infra stood there idle. The rule must say it.

**So the script is not needed.** The model did the same from words, which is what you asked for.

### Where a command was missing or awkward

The main result, the worst first.

1. **Nothing hides a session.** The shelf is a tab that you see.
2. **On the shelf every row is called `background`.** A row has the name of its tab, and not the name that the session was started with. Only the `about` line tells them apart. A Claude session that you named yourself with `/rename` shows that name (read, not tried).
3. **`ph find` does not search the `about` line.** That is the line you know a session by.
4. **A session that is closed and opened again has lost its name and its `about` line.** The way round it, `ph new -n NAME --about TEXT claude --resume ID`, works, but does not check whether that conversation is open somewhere already. `ph open` does.
5. **The shelf is full at 4** if the grid is not renewed after each move. The message is `target pane too small to split`.
6. **Tabs only by number, and the numbers move.** Both the script and Sonnet had to look again. It went well each time.
7. **No order to put a tab last.** `move-tab N 99` is refused, so it takes another look.
8. **`ph close` says nothing when the session still works.** It just ends it. So the rule must say when it may.
9. **The headings of the sidebar** can only be closed all at once, with a key that opens them again the next time.

## 4. The rule for main sessions

```mermaid
stateDiagram-v2
    [*] --> Shown: new work, a new session
    Shown --> Background: you ask to tidy, and it is idle and seen
    Background --> Shown: you ask for it, or you go to it
    Shown --> Stopped: idle for 3 days, nothing behind it
    Background --> Stopped: idle for 3 days, nothing behind it
    Stopped --> Shown: you go on with the project, same conversation
    Stopped --> [*]: its work has ended, and a new one took its place
```

**Continue is the normal case.** When you say something about a project, the global session looks: is its main session open? Then it goes there. Is it stopped? Then it resumes the same conversation.

**A new one only when** you say that this is new work, or the last one has reached the end that its `about` line names and you now want something else, or it cannot be resumed. The new one takes the line in `projects.md`. The old one stays in search.

**Idle** means that its turn is over, you have seen the result, and it does not need you. ph says so already. Nothing has to be marked.

| It is | What happens | What you see |
|---|---|---|
| Working | Nothing | Its tab, blue |
| Asks or needs you | It is never hidden away without you being told | Its row at the top of the list |
| Finished, not looked at | Stays where it is | Green |
| Idle | Stays until you ask to tidy, or come back from being away | Its tab, then a row under `background` |
| Idle for 3 days | It is closed, if no worker or command runs behind it. You are told in one line | Nothing on the screen. Search finds it, and coming back takes well under a second |

**Why stop at all.** An idle session costs no tokens. It costs about 56 MB (measured on 25 December) and a place in the list. So stopping is for order and not for money, and there is no hurry. 3 days is a proposal.

**A worker of a main session** goes to the background from the start. You see it when you ask, or when it needs you.

**Left out on purpose:** more than one main session for a project, words such as "paused" and "dormant", a timer that hides things, a handover text when one is replaced (question 3 measures that), and a history of who was the main session when.

## 5. The parts you have built

| Part | How the global session would use it | What needs mending, from what I tried |
|---|---|---|
| Automations, `ph auto` | A job at set times that reports to it: the dependency check, a look round each morning | **A command that ends with "blocked on owner" wakes nobody.** The wait ran out, and `ph waiting` did not show it. Only `ph auto` and the feed say it. One with an agent in it does wake it. About 10 lines |
| The feed | Not needed by the model. It is for programs that draw something, such as the map of the fleet | Nothing. It does tell of the run above |
| Plugins | A row for a session without a pane | `detached` still reads made-up sessions. A real source is part of question 2 |
| `ph needs` | Sessions say what they need you for. It is told first, and can say it for itself | Nothing. It is there after a restart |
| `ph wait --any` | Its alarm clock: one wait in the background, for all sessions | Nothing but the runs above. After a restart of ph it says that the number is old |
| `ph tell` | Hands your words to a session | Nothing. It refused to type into an open question, and named one pane that was not there while the others got it |
| `ph about` | The line you know a session by | Keep it with the conversation, and search it |
| `ph heavy` | Named in each brief for builds. Not used by itself | Nothing. I only ran it with an `echo` |
| `ph awake` | `working` when you leave, `off` when you are back | Nothing. Tried with a stand-in for the program that keeps the Mac awake |

## What to build, in order

| | What | Lines in ph, from reading |
|---|---|---|
| 1 | The rule in the instructions of the global session, and `projects.md` | 0, about 25 lines of text |
| 2 | The name and the `about` line stay with a conversation: `ph open` brings them back, and `ph find` searches them | About 30 |
| 3 | A run that waits for you ends `ph wait --any` and stands in `ph waiting` | About 10 |
| 4 | On a tab with several sessions a row has the session's own name | About 5 |
| 5 | `ph hide PANE`, and going to it shows it again | About 80 |

1 can be tried in `ph --dev` at once. 5 is worth it only if the `background` tab bothers you after a few days.

**The simpler option for all of it:** only 1. It is enough to clear your screen. It is not enough for finding things again, since that hangs on 2.

## What you decide

1. **May it rearrange your tabs by itself** at the 3 moments above, or only when you ask? I recommend the 3 moments.
2. **May it stop a main session that was idle for 3 days** without asking, and tell you afterwards? I recommend yes: nothing is lost, and search has it.
3. **`ph hide` now, or first a few days with the `background` tab?** I recommend the few days.

## What was run and what was not

- **Run, in a ph of its own with fake agents:** the moves, the shelf with 10 sessions, search, close and open, 2 restarts of the daemon with all sessions, wait, tell, needs, about, automations, the feed, rows, heavy, awake. The screens were drawn as text by ph itself.
- **Run with a real model:** Sonnet 2 times, once for each task, of the 3 that were allowed. Once is not a rate: it shows that it can, not how often. The fake sessions were quiet meanwhile. On a real day they change while it tidies.
- **Its scene was easy:** the main sessions were called `shop-main`. Yours are not, so `projects.md` has to be filled once, with you.
- **Only read:** the 6 other tools, and the lines to build.
- **Nobody ran:** real Claude Code sessions on a shelf (whether their screens look right after being small), a day with your own number of sessions, and `claude --bg` with a real model.

Scripts, rules and output are in [spikes/q10-screen-and-state](spikes/q10-screen-and-state): `clutter.sh` sets the scene, `tidy.sh` is the script, `screen-rule.md` and `continue-rule.md` are the rules Sonnet had, `model-1.txt` and `model-2.txt` what it did.

Sources: [Kubernetes controllers](https://kubernetes.io/docs/concepts/architecture/controller/), [Claude Code agent view](https://code.claude.com/docs/en/agent-view), [agent teams](https://code.claude.com/docs/en/agent-teams), [cmux agent hooks](https://github.com/manaflow-ai/cmux/blob/main/docs/agent-hooks.md), [Gas Town](https://github.com/gastownhall/gastown).

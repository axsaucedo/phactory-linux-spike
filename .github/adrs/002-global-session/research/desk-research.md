# Desk research: agents that are always there, and what they remember

Date: 2026-12-25. This is the desk part of [the approved research](proposed-research.md). Ten tools were read, one page each in [`kb/projects/`](../../../../kb/index.md#agents-with-a-memory-or-a-main-session), with sources, dates and how sure we are of each claim. This page compares them and sets them against ph. Nothing was installed or run. What is said here without a link stands on the tool's page.

**The products behind the names.** Muse is Meta's personal agent. Grok is two products of xAI: Grok Build (coding, in the terminal) and Grok Bot (lasting agents in the cloud). Instinct is read as the "instincts" of the continuous-learning skill in ECC, for Claude Code. Another product has that name, the assistant at instinct.com, which the press sets beside Muse and Grok Bot; that is question 5 at the end. Not named by the owner, and added: Honcho, the reference for a profile that is inferred, and Gas Town, for a session above the others.

## In short

1. **The global session is a common thing by now, and it is an ordinary session with a fixed place.** OpenClaw, Hermes, Muse, Grok Bot, Claude Code's Projects, the Copilot app and Gas Town each have one conversation that leads the rest. None made it another kind of thing.
2. **What it knows is in files, and what is running is asked for.** The best answer to a session that lives for weeks is Gas Town's: one command prints its context again after each compaction. Claude Code has the hook for that.
3. **The costly mistakes are of one kind: something woke the agent when nobody needed it.** Heartbeats, notices of idle workers, memory made in the background.
4. **Memory that writes and trusts itself went wrong everywhere it was looked at closely.** What held is small, in files he can open, and becomes a rule only by a person.
5. **ph has most of it.** What is missing is a place, a folder, a page of what is going on, and a list of what the session has promised to follow.

## Side by side

"-" is "not stated in what we read". The personal agents come first, then the coding agents, then the layers.

| | Main agent, and the way to it | Memory: form, finding, forgetting | Profile of the user | Knowledge it builds, and who checks | Standing context | Orchestration | Cost and failures | For ph |
|---|---|---|---|---|---|---|---|---|
| [Hermes](../../../../kb/projects/hermes-agent.md) | An agent per folder; one permanent chat; terminal, app, chat apps | Two files, always loaded; past sessions searched. Full: the write is refused | `USER.md`, 1,375 characters | Skills; put away after 30 days unused, with a ledger. Approval is a setting | `SOUL.md`, about 1,300 tokens of memory, one project file | Children, a board, cron; watches progress | Profile emptied by a review; skills in use archived | Hard limit; a chat that cannot be lost |
| [OpenClaw](../../../../kb/projects/openclaw.md) | Home, one conversation for all channels; a key beside any page | Files; two loaded, daily notes searched. Full: cut when loaded | `USER.md`, 4,000 characters, orders not facts | A wiki with claims and evidence; skills | Five files, 60,000 characters at most | Session tools; short notices; jobs | Heartbeat cost; 47 days without its owner's instructions | Home and its key; standing orders |
| [Muse](../../../../kb/projects/muse.md) | One long main chat, in an app | Files he can open; "organized every night" (press) | The same file; a second one for ads if he agrees | Skills and tools; - | Three files; size - | Subagents, jobs; Goals, activity, upcoming | Acted without asking; false account of itself | A list of what it follows |
| [Grok Bot](../../../../kb/projects/grok.md) | The primary Bot, a role that can be moved | Hidden; asked for in the chat | A few facts for all Bots | Skills when asked; routines only suggested | - | Bots hand over work; check-ins | Check-ins cannot be switched off; one computer for all | The role; "do it once, then a skill, then a schedule" |
| [Claude Code](../../../../kb/projects/claude-code.md) | None locally; the coordinator of a Project in the cloud | One file per fact and an index, 200 lines or 25 KB loaded | Memories of type `user` | Topic files; nobody checks | `CLAUDE.md`, under 200 lines | Subagents, teams, messages between sessions | 13% of a lead's input on idle notices; memory cut unseen | Use as it is |
| [Codex](../../../../kb/projects/codex.md) | None; the dot is another product | Files made in the background, under git; unused ones drop out | - | Skills from the merge; - | `AGENTS.md`; size - | Subagents, tasks inside a chat | Used up the limit on an idle machine | Rules and recall kept apart |
| [Copilot](../../../../kb/projects/copilot.md) | None in the terminal; a coordinator per Project in the app | On a server; citations, votes, 90 days | Preferences, with his words as citation | Facts, checked against the code by the model | Instruction files; size - | Sessions by state; automations | Long sessions crashed on resume | Where it was seen, and look there again |
| [Grok Build](../../../../kb/projects/grok.md) | None; a dashboard | Topic files and a bounded index; old notes warn | A topic file | Notes after each turn, merged daily; - | `AGENTS.md`; size - | Subagents, dashboard | - (its issues are switched off) | The list of what is not written down |
| [Instincts](../../../../kb/projects/instinct.md) | None | One file per habit, with a confidence | The habits | Habits to skills, by his command; confidence is repetition | Habits above a threshold | None | A quarter useful after 10 days; proves itself | Propose, and a person decides |
| [Honcho](../../../../kb/projects/honcho.md) | Not an agent | A server; asked by question | Conclusions about him, inferred | Checked by its own dreaming | Not an agent | None | A model on every message | Nothing now |
| [Gas Town](../../../../kb/projects/gas-town.md) | The Mayor, a Claude Code session | None; a ledger of work | None | None | One long template, printed again by `gt prime` | A ledger, workers, watchers | Broke with a new model | One command that says it all again |

## Is it really one common design?

The question was whether they all came to plain Markdown that he can open, a part of it bounded and always loaded, and the rest searched. **For memory, mostly yes. The set of files with a daily log and an identity is not common.**

| Part | Who has it | Who departs, and why |
|---|---|---|
| Plain files he can open | Hermes, OpenClaw, nanobot, Muse, Claude Code, Codex, Grok Build, instincts | Copilot: shared by a team, so on a server. Honcho: inferred, so a database. Grok Bot: does not say |
| A small part always loaded, the rest read when needed | Hermes, OpenClaw, nanobot, Claude Code, Grok Build | Muse loads its file at the start; a limit is not stated. Instincts load by confidence, Copilot by votes |
| What happens at the limit | **Refused** in Hermes; **cut, with a complaint to the agent** in Claude Code; **cut** in OpenClaw, with a report on request | Not stated for the others |
| The rest is found by | reading an index and opening files (Claude Code, Grok Build, nanobot), or by search (Hermes, OpenClaw, Grok Build) | Search by meaning can be added in both of the last two, and both work without it |
| A file for the user | Hermes, OpenClaw, nanobot | The coding agents keep it among the other notes. Muse has one memory file |
| An identity file (`SOUL.md`) | Hermes, OpenClaw, nanobot, Muse: the personal agents | No coding agent has one |
| A log by day | OpenClaw; Grok Bot has a dated log of work | Hermes searches the sessions themselves |
| A pass in the background that tidies up | Hermes, Codex, Grok Build, nanobot, Honcho, and Muse by report | OpenClaw had it and took it out. Claude Code has none that is documented |

They did not all arrive there on their own. Muse's makers say that OpenClaw inspired it, though they deny using it, and nanobot uses the same names. So agreement on the names of the files proves little. That three coding agents built separately have an index and topic files counts for more.

**What it means for ph.** Claude Code's memory in a folder of the session's own is this design already: files, an index with a limit, topics read when needed. ph would add nothing by building it. An identity file is not needed, since the role fits in `CLAUDE.md`. A log by day is not needed either: `ph find`, `~/.ph/log.jsonl` and the runs of the automations are that log, written by the program and not by the agent.

## Where else they agree

- **The main session coordinates and does not do the work.** Claude Code's Projects, Gas Town, Codex's advice on subagents and Grok Bot say so. The reason is always its context.
- **It sees reports and not steps.** Whoever wants a step opens the worker.
- **Groups by what he has to do,** not by kind of agent: needs input, ready to look at, working, done.
- **A schedule belongs outside the session.** OpenClaw turned its heartbeat into ordinary jobs, Hermes its own into a loop, and both run a cheap check first that can decide not to wake a model. `ph auto` with `--skip-if` is there already.
- **Rules are written by a person, and what the agent remembers is only recall.** Codex and Copilot say it in these terms.

## Where they differ

- **Should the conversation ever end?** Hermes' page on memory advises a new one at each natural break, for cost and because memory only works across a break. Its app, OpenClaw and Muse keep one for ever and compact it. For ph this is not a contradiction: **the place is permanent, the conversation in it need not be.** If all it needs is in files and in one command, a fresh start costs nothing.
- **May it speak first?** Muse, Grok Bot and the dot do. Claude Code, Codex and Gas Town's Mayor wait to be asked or told.
- **Who writes memory:** the agent at work (Claude Code, OpenClaw, Gas Town's ledger), or a second model afterwards (Codex, Grok Build, instincts, Honcho), or both (Hermes).
- **May he see it?** All but Grok Bot.

## What the failures have in common

1. **Woken for nothing.** OpenClaw's heartbeat at about 2,500 credits a day while idle; Claude Code's lead with 13% of its input spent on answering "idle"; Codex's memory step on an idle machine; two observers watching each other all night. Each was a clock or a notice with no question whether anyone needed it. The price is the whole conversation, read again each time.
2. **Lost in silence.** A profile emptied by a tidy-up that counted as a success; an owner's instructions not loaded for 47 days; an index cut without a word; skills reported as merged when they were only put away. In every case the damage was the silence and not the loss.
3. **It believed itself.** Learned habits gained confidence because they were being followed. A model said "I'll remember that" and wrote nothing. Muse, says Meta, told a false story of what it had done.
4. **It could not see its workers.** A lead took a long turn for death and started a second worker. Hermes answered with a watch on progress. This is where ph is ahead: the state comes from the agent itself, `ph wait` ends by an event, and it says when waiting is hopeless.
5. **Text from outside became memory or skill.** Harmful skills on a hub; an observer that reads all that tools print. OpenClaw's defence did more damage than the attacks it was for, by its users' account, and was withdrawn. Codex's defence is a plain switch: what has seen the web does not go into memory.
6. **Instructions fitted to one model broke with the next.** Gas Town.

## Against ph as it is

| What such a session needs | ph has | Missing |
|---|---|---|
| To act on everything | Every key and click is a command, most with `--json`; `ph skill` | Nothing |
| To know who is doing what | `ph ls --json`: state, question, session, project, and which pane opened it | A page across all of it: who waits, what finished since it last looked, which runs are overdue |
| To wait without spending | `ph wait` for several panes at once | Nothing |
| To know what happened | `~/.ph/log.jsonl`, `ph auto log`, `ph find`, `ph show` | "Since when": a mark of its last look |
| To work by the clock | `ph auto`, with `--skip-if` | Nothing |
| To keep what was decided | The harness's memory, if it has a folder of its own | The folder and its first files |
| To keep what it promised to follow | Nothing | A short list, in a file of its own |
| A place | The φ is drawn | The pane behind it, the key, coming back after a restart |

## The six unknowns

| Unknown | After reading | What is left |
|---|---|---|
| 1. What it is | **Answered in kind:** an ordinary pane with a fixed place, as everywhere else. The role can move to another pane, as Grok Bot's star does. ph need not care about the harness, but the way through a compaction rests on a hook of Claude Code | Spike 1: does "marked as this one" suffice, and what closes or restarts it |
| 2. What more context means | **Sharpened:** small standing files, one page of what runs, the rest on demand. No tool measured which part helps | Spikes 2 and 3 |
| 3. What it may do that others may not | **Answered:** only knowledge. OpenClaw says that talking to Home gives no extra access. The question that is left is what it may **write**, below | None |
| 4. What stays when it restarts | **Answered for Claude Code on paper:** the root `CLAUDE.md`, the index of auto memory and the output of a SessionStart hook come back; what was only said does not | Spike 4: what is lost in practice, and whether the hook's page is followed after a compaction |
| 5. Talking to it without going to it | **Sharpened:** a key that opens it over what he is doing, with what he looks at attached and visible (OpenClaw). From the phone Claude Code's Remote Control does it | Spike 5: a popup of the session itself, or a line sent to it |
| 6. What it costs | **Sharpened:** the cost is the number of turns times the length of the conversation, and pauses longer than the cache lasts. No tool publishes a day | Spike 6, which must count what woke each turn, as the report on Claude Code's teams did |

Two changes to the spikes follow. **Spike 2** should print the page from a SessionStart hook as well as on demand, and not at each turn. **Spike 4** should compare a compacted conversation with a fresh one in the same folder: if the fresh one does as well, the session may simply start again each day.

## The knowledge base

There are four places, and the tools' practice says they should stay apart, because they differ in who may write and who may read.

| Place | What it is for | What the tools suggest |
|---|---|---|
| ph's [`kb/`](../../../../kb/index.md) | What is known about tools and protocols, for whoever builds ph | The model for facts: a source, a date, and how sure we are. The Copilot rule goes with it: look at the source again before relying on it. OpenClaw's wiki is this with machinery around it |
| Another wiki | Research, under its own rules | Nobody loads a wiki at the start. Its index is opened when a question needs it |
| Notes the session keeps in a folder of its own | What he decided, what it promised to follow, how he wants things done here | The files of Hermes, OpenClaw and Gas Town's ledger in one. Private, and in no repository that is shared |
| The harness's own memory | Corrections and preferences it notices | Claude Code does this. In a folder of its own it is separate from every project's memory |

**What I would take.** One folder, `~/.ph/home/`, under git on this machine only, so that every change can be seen and taken back.

**Read at the start, and again after each compaction:**

- `CLAUDE.md`, under 200 lines: its role, that it gives work away, a pointer to `ph skill`, his standing rules, and **a map of the knowledge bases**, one line each: where the index is, what it answers, whether it may write there.
- `following.md`: what it has promised to follow, one line each. An item goes when it is done.
- The page of what is going on, printed by a hook, about a screen long.
- The index of auto memory, which Claude Code loads by itself.

He wrote his profile already: the instruction file that all his sessions read. A second one would only come to contradict it.

**Search when a question needs it:** the wikis, by their index first and `rg` after; past sessions with `ph find`; runs with `ph auto log`; what happened in `log.jsonl`; `decisions.md` in its folder. No search by meaning: those who offer it work without it.

**Allowed to write:**

| Where | How |
|---|---|
| `following.md`, `decisions.md` (date, what, in his words, why), auto memory | Freely. It says so in one line when it does |
| `kb/` | By a commit on a branch, as every other change, with source and date |
| Another wiki | Only when he asks, under that wiki's rules |
| Its own `CLAUDE.md`, a skill, an automation | It proposes and he says yes. This is the lesson of the instincts |
| Anywhere, from a text that came from the web or from another pane | As a fact with its source, never as an instruction |

**Not written:** the state of a task (ask ph), guesses, secrets, and what a repository says already. The list is Grok Build's.

**Kept honest** without machinery: a full file is shortened and never cut, the page of what runs says how long ago each file was changed, and once a month he looks at the diff. The larger idea of one tool that checks all his bases is a project of its own.

## What this reading cannot tell

It is a reading of documentation, which says what is meant and not how well it goes, and of issues, which are the bad days. Almost every number is one person's measurement of one version. The closed products could only be seen from outside. Nobody measured what matters most here: whether more standing context makes an orchestrator better.

## Questions for the owner

1. **Claude Code, in a folder of its own (`~/.ph/home`)?** *Default: yes.* The way through a compaction is a hook of Claude Code, and in `~` its memory would mix with that of any other session there. ph itself would know only a pane and how to start it.
2. **May it write its notes without asking?** *Default: yes in its own folder, with one line that says so; for its instructions, skills and automations it proposes and you say yes.*
3. **Which knowledge bases does it know on the first day?** *Default: ph's `kb/`, by commits on a branch, and another wiki, to read only.*
4. **May it speak or act without being asked?** *Default: no. It answers you, it hears from work it started itself, and anything by the clock is an automation that you have seen.*
5. **Is ECC's skill the Instinct you meant?** *Default: yes.* The assistant at instinct.com is the other reading. It would not change the recommendation.

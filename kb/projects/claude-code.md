# Claude Code

Last read: 2026-12-25, the documentation at code.claude.com of that day, and the issues linked below. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are). Where its files are and how sessions resume is in [past sessions](../concepts/past-sessions.md); how it learns of a tool is in [telling agents](../concepts/telling-agents.md).

## What it is

The agent most panes of ph run. This page is about what a **long-lived** session of it has already, so that ph builds nothing twice.

Source: https://code.claude.com/docs/en/ (closed source; each page can be read as Markdown by adding `.md`).

## 1. The main agent, and how the user reaches it

- **In the terminal there is none.** Any session can last, and `claude --resume` brings it back. **Agent view** (`claude agents`) is a list of background sessions by state and not a session; sessions open in other terminals are not in it. Research preview. `[docs]` [agent view](https://code.claude.com/docs/en/agent-view)
- **Projects** (public beta, in the cloud) are the global session as Anthropic builds it: one conversation in which Claude is the coordinator. It decides what becomes a thread, keeps track of the threads, and sees what they report, "not every step they take". An Overview beside it groups them: ready for review, waiting on you, working, landing, idle, resolved. `[docs]` [projects](https://code.claude.com/docs/en/claude-projects)
- **From elsewhere:** Remote Control shows a local session on the phone or in a browser and can send a push when it needs him or is done. Channels push events and chat messages into a running session; research preview. `[docs]` [remote control](https://code.claude.com/docs/en/remote-control), [channels](https://code.claude.com/docs/en/channels)

## 2. Memory

- **`CLAUDE.md`** is written by the user and loaded whole at the start; under 200 lines is the advice. **Auto memory** is written by Claude, on by default. `[docs]` [memory](https://code.claude.com/docs/en/memory)
- Auto memory is a folder of Markdown, one file per fact, each with a type: `user`, `feedback`, `project` or `reference`. `MEMORY.md` is only the index, one line per memory. Its first 200 lines or 25 KB are loaded at the start; the files are read when needed. `[docs]`
- **It belongs to a place:** `~/.claude/projects/<project>/memory/`, one per repository, or per folder outside one. `autoMemoryDirectory` puts it elsewhere. So a session with a folder of its own has a memory of its own. `[docs]`
- **Over the limit** the write succeeds, Claude is told to shorten the index, and what is past the limit is not loaded next time. `[docs]`
- He can open, edit, delete and switch it off with `/memory`. Files have a `modified` time. No search beyond reading files. `[docs]`

## 3. Profile of the user

No separate one. The memories of type `user` and `feedback` are it, per project, beside what he writes in `~/.claude/CLAUDE.md`, which every session reads. `[docs]`

## 4. Knowledge it builds

Topic files as above. It leaves out what can be derived from the code or stands in `CLAUDE.md`. It does not write skills by itself; "instincts", of ECC, is a well-known add-on that does. `/doctor prompt-audit` looks for instructions that are out of date or contradict each other, and proposes edits. Nothing checks whether a memory is still true. `[docs]`

## 5. Standing context, and what survives a compaction

From [the table in the documentation](https://code.claude.com/docs/en/context-window#what-survives-compaction) `[docs]`:

| Comes back from disk | Is only in the summary, or gone |
|---|---|
| The root `CLAUDE.md` and rules without a path | What was said, and instructions given in the chat |
| Auto memory's index | Rules for a path and `CLAUDE.md` files further down, until a file there is read again |
| Descriptions of skills, and the start of those that were used | The rest of a long skill |
| Background commands and subagents go on, and Claude is reminded of them | What hooks added earlier |
| **The output of a SessionStart hook with the source `compact`**, run again | |

The last line is what a session needs that must know what is running: a hook that prints the live picture runs at the start, at a resume and after each compaction.

## 6. Orchestration

- **Subagents** report back to the session that started them. **Agent teams** (experimental, off by default) add a shared list of tasks and messages between members: one team per session, a fixed lead, and members in the same process are stopped when the lead exits. `[docs]` [teams](https://code.claude.com/docs/en/agent-teams)
- **Messages between sessions** on one machine go over a socket of each session, not through a server. `notify_when_idle` asks for one notice when another session has finished, costs that session nothing, and lapses after 12 hours. Only between Claude Code sessions. `[docs]` [cross-session messaging](https://code.claude.com/docs/en/cross-session-messaging)
- **Schedules:** `/loop` within a session, which ends after 30 days; desktop and cloud tasks outside one. `[docs]` [scheduled tasks](https://code.claude.com/docs/en/scheduled-tasks)

## 7. What it costs, and where it broke

1. **A lead woken by every notice.** In one measured session with 8 teammates, 13% of the input tokens of the team's part went to answering "idle" notices and echoes, and 22% to all turns that a teammate's message started; an average turn was about 167,000 input tokens. [#47930](https://github.com/anthropics/claude-code/issues/47930) `[issue]`
2. **A lead that cannot see that a worker is busy** asks every few minutes, takes silence for death and starts a second worker on the same task. [#39699](https://github.com/anthropics/claude-code/issues/39699) `[issue]`
3. **Task lists lag:** members forget to mark a task as done, and what depends on it waits. `[docs]`
4. **A session cannot tell whether its memory was loaded whole, cut or not at all,** and says with confidence that there is no such rule. Open. [#82056](https://github.com/anthropics/claude-code/issues/82056) `[issue]`
5. **A rule in memory was followed less after a compaction,** though the file was loaded; one user's report, closed the same day. [#31409](https://github.com/anthropics/claude-code/issues/31409) `[issue]`
6. **A long pause is expensive.** The prompt cache lasts an hour on a subscription and five minutes otherwise; after that the next turn reads the whole conversation again. `[docs]` [prompt caching](https://code.claude.com/docs/en/prompt-caching)

What an always-on session costs in a day is not stated anywhere we read.

## 8. For ph

**Use as it is:** a folder with a `CLAUDE.md`, auto memory, the SessionStart hook, Remote Control for the phone, `/loop` if a session wants one. **Take from Projects:** the coordinator that gives work away and sees reports, and the five or six groups of its Overview. **Do not build:** a memory, a message bus, or a channel. **What ph has and it has not:** the state of every agent in every pane whatever its harness, one wait for several of them, and a record of runs.

# Hermes agent

Last read: 2026-12-25, the documentation at hermesagent.com of that day (1.1.1 was released on 2026-12-24; `main` at `a57b856fe`), and the issues linked below. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

## What it is

An open agent from Nous Research that runs on your own machine and is reached from a terminal, a desktop app or a chat app. It is the clearest example of an agent that keeps a small memory, a searched archive and procedures it writes for itself. We read it for the global session (one lasting agent that leads the others), not as a multiplexer.

Source: https://github.com/NousResearch/hermes-agent and https://hermesagent.com/docs.

## 1. The main agent, and how the user reaches it

- An "agent" is a folder: its own settings, memory, skills, credentials and history, `~/.hermes` for the first and `~/.hermes/profiles/<name>/` for others. A gateway process connects it to Telegram, Slack, Signal, email and more, and the terminal and desktop app open the same one. `[docs]` [profiles](https://hermesagent.com/docs/user-guide/profiles), [messaging](https://hermesagent.com/docs/user-guide/messaging)
- In the desktop app each agent has one permanent **Bot Chat**, made and pinned when the agent is made. A click on the agent always leads there. `/new` in it does not start a new conversation, it compacts, so that the conversation cannot be lost by accident. `[docs]` [agents](https://hermesagent.com/docs/user-guide/bot-mode)

## 2. Memory

- **Written without being asked:** facts about the machine, conventions, corrections and finished work go into `MEMORY.md`; preferences go into `USER.md`. The agent writes them with a `memory` tool (add, patch, remove), and a background review after a turn may write too. `[docs]` [memory](https://hermesagent.com/docs/user-guide/features/memory)
- **Two small files with a hard limit:** 2,200 characters (about 800 tokens) for `MEMORY.md` and 1,375 (about 500) for `USER.md`. Both limits are settings. `[docs]`
- **When a file is full the write is refused.** Nothing is dropped or cut. The error says by how many characters it is over and shows the entries, and the agent must free the room and add the new entry in one batch. A text that can never fit is offered as a skill, with one line in memory that points to it. `[docs]`
- **Loaded once.** Both files go into the system prompt as a snapshot at the start, with how full they are. What is saved later is on disk but not in the prompt until a new session or a compaction, which keeps the prompt cache. `[docs]`
- **Found again:** everything said is in SQLite (`~/.hermes/state.db`) with full-text search, and a `session_search` tool returns the messages themselves, with no summary made by a model. `[docs]`
- **The user can** open and edit the files, and switch on `write_approval`, which holds each write until he says yes (`/memory pending`, `approve`, `reject`). It is off by default. `[docs]`

## 3. Profile of the user

`USER.md`: name, role, time zone, how he likes answers, what annoys him, how skilled he is. The agent fills it as it learns, five to ten entries. An optional layer such as [Honcho](honcho.md) derives more. `[docs]`

## 4. Knowledge it builds

- **Skills.** After a task of several steps, a dead end or a correction, it writes a `SKILL.md` for the next time. The guidance asks for lessons and not logs: a rule with its reason, no dates, no ticket numbers. A linter warns and never blocks. `[docs]` [skills](https://hermesagent.com/docs/user-guide/features/skills)
- **Kept honest by age and not by truth.** A curator marks a skill as stale after 14 days without use and moves it to an archive after 30. It never deletes. Every change is a line in a ledger and can be taken back one at a time. Merging skills with a model exists and is off by default. `[docs]` [curator](https://hermesagent.com/docs/user-guide/features/curator)
- No wiki of its own. It reads a folder of notes when told where that is. `[docs]`

## 5. Standing context

`SOUL.md` (who the agent is, written by the user), the two memory files, and one project file (`.hermes.md`, else `AGENTS.md`, else `CLAUDE.md`). [Which file does what](https://hermesagent.com/docs/user-guide/which-file-does-what) is a one-page table of who writes each and when the agent sees it, and a good model for ours. The two memory files together are about 1,300 tokens; the size of `SOUL.md` in practice is not stated. `[docs]`

## 6. Orchestration

- **`delegate_task`** runs child agents whose results come back as a later message. `/agents` shows them. A monitor looks at progress (calls, tokens streamed), not at the clock: a child with no progress for 450 s, or 1,200 s inside a tool, is interrupted, and if it does not return the parent is told `stalled`. `[docs]` [delegation](https://hermesagent.com/docs/user-guide/features/delegation)
- **Kanban** is a board in SQLite for work that must outlive a session: tasks, dependencies, comments as the way agents talk, one process per worker. A dispatcher looks every 60 s for dead workers and gives their task back. `[docs]` [kanban](https://hermesagent.com/docs/user-guide/features/kanban)
- **Cron**, with a script that can run first and decide that no model is needed. Its heartbeat was retired into `/loop`. `[docs]` [cron](https://hermesagent.com/docs/user-guide/features/cron), [heartbeat](https://hermesagent.com/docs/user-guide/features/heartbeat)

## 7. What it costs, and where it broke

1. **A session that never ends loses the benefit of memory.** Their own page says so: everything is still in the context, so the agent stops searching and curating, compaction runs over an ever longer history, and new entries stay unseen. The advice is a new session at each natural break. The Bot Chat above does the opposite. `[docs]` [memory needs session boundaries](https://hermesagent.com/docs/user-guide/features/memory)
2. **"I'll remember that" without a write.** The most common report: the model says it and never calls the tool. `[docs]`
3. **A background review emptied `USER.md`** in one valid batch, with no warning. [#103419](https://github.com/NousResearch/hermes-agent/issues/103419) `[issue]`
4. **Approving all destroyed entries.** The view cut the old text short, so nobody could see that a 296-character entry became 47. [#136738](https://github.com/NousResearch/hermes-agent/issues/136738) `[issue]`
5. **The curator archived 10 skills in use** in one pass, while its own counters said nothing had been merged. [#29912](https://github.com/NousResearch/hermes-agent/issues/29912) `[issue]`
6. **About 13,900 tokens in every call before anything is said,** 73% of an average call, of which the tools are the largest part. One person's measurement of 0.6.0, six requests. [#4379](https://github.com/NousResearch/hermes-agent/issues/4379) `[issue]`
7. **The background review** can take "a meaningful share" of all tokens on a busy host, so it now has a budget and a switch. `[docs]`

## 8. For ph

**Take:** a small limit on what is always loaded, with a refusal and not a silent cut; the rule that a long text becomes a file with one line that points to it; a permanent place whose conversation cannot be thrown away by a habit such as `/new`; progress and not silence as the sign that a worker lives. **Do not take:** a background review that writes by itself, a second archive of sessions (ph has an index), or a board of tasks.

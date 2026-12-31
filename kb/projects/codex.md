# Codex

Last read: 2026-12-25, the documentation at learn.chatgpt.com of that day, `codex-rs/memories/README.md` at `f8cc658d4`, and the issues linked below. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

## What it is

OpenAI's coding agent, in the terminal, an editor and the ChatGPT desktop app. Its memory is the most engineered of those we read, and it is made in the background and not by the agent at work. OpenAI's always-on agent is another product, the **dot**, which can drive Codex; it is on this page because of that.

Source: https://learn.chatgpt.com/docs/ and https://github.com/openai/codex.

## 1. The main agent, and how the user reaches it

- **Codex has none.** Projects group chats, files and instructions, and have no coordinator. `[docs]` [projects](https://learn.chatgpt.com/docs/projects)
- **A dot** is one lasting agent in ChatGPT and Slack. It keeps working between conversations, divides work among background agents that report to it, can start and steer Codex tasks in the cloud or on a connected computer, and shows them under Activity. A new task gets only the context the dot gives it. `[docs]` [tasks and memory](https://learn.chatgpt.com/docs/dots/tasks-and-memory)

## 2. Memory

- Off by default. When on, earlier chats become files under `~/.codex/memories/` (or `memories_v2/`): `memory_summary.md`, `MEMORY.md`, a summary per session, and skills. `[docs]` `[src]` [memories](https://learn.chatgpt.com/docs/customization/memories), [README](https://github.com/openai/codex/blob/main/codex-rs/memories/README.md)
- **Two steps, run when a session starts.** First a model draws out what is worth keeping from each session that has been idle long enough. Then one agent, with no network and nothing to approve, merges that into the files, guided by a git diff since the last time. `[src]`
- **Forgetting by use:** what has not been used within a number of days is not chosen again, and what was used most ranks first. `[src]`
- The files are "generated state": look at them, but editing by hand is not the way to steer them. Deleting them all is one button; a chat can be kept out with `/memories`. Secrets are removed from what is written. `[docs]`
- Chats that used the web or MCP can be kept out of memory by a setting, which is a defence against planted text. `[docs]`

## 3. Profile of the user

No separate one is described for Codex. A dot starts from ChatGPT's memory and keeps notes of its own on preferences and decisions. **Computer History** (off by default, macOS) turns what happens in chosen apps into text summaries and memory files. `[docs]` [computer history](https://learn.chatgpt.com/docs/customization/computer-history)

## 4. Knowledge it builds

Skills can come out of the merge above. Computer History suggests a skill or an automation when it sees work repeated, and the user decides. Who checks memories for truth is not stated. `[docs]` `[src]`

## 5. Standing context

`AGENTS.md`, global and per project. The documentation says to keep rules that must always hold there, and to treat memory as recall only. How large the injected summary is, is not stated on the pages we read. `[docs]`

## 6. Orchestration

Subagents in threads of their own that the app and `/subagents` show; the advice is to keep the main chat for requirements, decisions and results. Scheduled tasks run alone or inside a chat, with that chat's context. `[docs]` [subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents), [scheduled tasks](https://learn.chatgpt.com/docs/automations)

## 7. What it costs, and where it broke

1. **Memory used up the limit while nobody worked.** Local logs showed the memory step calling the model on an idle machine, and it stopped with `generate_memories = false`. [#19732](https://github.com/openai/codex/issues/19732) `[issue]`. Another user saw half of the 5-hour limit go in one small session. [#18699](https://github.com/openai/codex/issues/18699) `[issue]`. A setting now stops the step when little of the limit is left. `[docs]`
2. **Archiving a finished task drops it from memory.** Open. [#48381](https://github.com/openai/codex/issues/48381) `[issue]`
3. **No commands to look at, prune or delete memories.** Open request. [#30299](https://github.com/openai/codex/issues/30299) `[issue]`

## 8. For ph

**Take:** the line between rules, which are in a file a person keeps, and recall, which may be wrong; git under a folder that an agent writes, so that every change can be seen; and a worker gets what the brief says and no more. **Do not take:** drawing memories out of past sessions with a model in the background. ph's index already has every prompt he typed, searchable, for no tokens.

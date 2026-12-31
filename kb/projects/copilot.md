# GitHub Copilot, CLI and app

Last read: 2026-12-25, GitHub's documentation in `github/docs` at `4810584fb` (2026-12-23), and the issues linked below. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

## What it is

GitHub's agent in the terminal, in an app, and in the cloud. It is here for two things: its memory is the only one that checks a fact against the code before using it, and the app has a coordinator above its sessions.

Source: https://docs.github.com/en/copilot.

## 1. The main agent, and how the user reaches it

- **In the app, a Project** is one conversation with a goal, in which Copilot "coordinates the work": it starts sessions, sets up automations and makes documents. Its Overview groups the work: needs input, open, working, done. There can be many projects, and none stands above all of them. Subject to change. `[docs]` [projects](https://docs.github.com/en/copilot/how-tos/github-copilot-app/working-with-projects)
- **In the terminal** there is no such session. A sidebar shows the state of each. `[docs]` [several sessions](https://docs.github.com/en/copilot/how-tos/copilot-cli/use-copilot-cli/work-with-multiple-sessions)
- From elsewhere: remote control in a browser or on the phone, while the machine is on. `[docs]` [steer remotely](https://docs.github.com/en/copilot/how-tos/copilot-cli/use-copilot-cli/steer-remotely)

## 2. Memory

- **On GitHub's servers and not in files.** Two kinds: facts about a repository, shared with those who work on it, and preferences of a person. Copilot writes both as it works, and asks when it is not clear which of the two a thing is. `[docs]` [Copilot Memory](https://docs.github.com/en/copilot/concepts/prompting-and-context/copilot-memory)
- **Each has a citation:** the code that shows it, or the words he said. Before it uses one, Copilot is told to check the citation against the current branch, and votes the memory up or down. Those voted down are no longer used. `[docs]`
- **They expire** after 90 days unless a vote renews them. Being read is not enough. `[docs]`
- He can see and delete them in settings, not edit them. Citations, votes and expiry are not shown. `[docs]`
- A project in the app has a memory of preferences of its own, which can be edited. `[docs]`

## 3. Profile of the user

The preferences: how he wants answers, what needs his approval, ways of working. On a company's plan the company owns them and can export them. `[docs]`

## 4. Knowledge it builds

The facts above, and `/chronicle`, which reads the history of his sessions when asked: a report of the day, tips, and proposals for his instruction file. He decides. `[docs]` [chronicle](https://docs.github.com/en/copilot/how-tos/copilot-cli/use-copilot-cli/chronicle)

## 5. Standing context

Instruction files, global and per repository. Rules belong there, since a memory "should not be relied on as a rule". How many memories go into a prompt is not stated. `[docs]`

## 6. Orchestration

Sessions of a project with their state, and automations by time or event, local or in the cloud. In a terminal session `/every` and `/after` send a prompt later while it is open. How the coordinator learns that a session has finished is not stated. `[docs]` [schedule prompts](https://docs.github.com/en/copilot/how-tos/copilot-cli/automate-copilot-cli/schedule-prompts)

## 7. What it costs, and where it broke

The cost of memory or of a coordinator is not stated. A **session that had grown for long crashed on resume** for lack of memory, several reports. [#4664](https://github.com/github/copilot-cli/issues/4664), [#4699](https://github.com/github/copilot-cli/issues/4699) `[issue]`. Facts can come from pull requests that were never merged, and the documentation says that not every outdated one will be noticed. `[docs]`

## 8. For ph

**Take:** a fact is written with where it was seen, and is checked there before it is used. ph's `kb/` does the first already with its tags and dates; the second is one sentence in the session's instructions. **Do not take:** votes, expiry by a clock, or a memory that he can only delete.

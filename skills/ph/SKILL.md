---
name: ph
description: Work with ph, the program that your session runs in, whenever PH_PANE is set. Use it to start, brief, check or follow another session in place of a headless run or a long subagent, or to put up a card on the Phactory Floor. It also names ph help, which covers the rest: long commands and servers beside you, messages to a session, pages for the host user, and runs at set times. Also when anyone says master, coordinator, worker, delegate, spawn, in the background, in parallel, beside you, pane, tab, split or tmux.
---

# Do a job in ph

For every job:

- A command that opens a pane prints the pane's id, for example `p3`. Keep it: `P=$(ph new --right)`. The id of a pane never changes, the numbers of tabs do. `PH_PANE` is the id of your own.
- Do in one shell call what needs no look in between: open everything, wait once for all, read all. Wait with `ph wait`, never with `sleep` and never by reading in a loop. Give it a `--timeout` below the limit of your shell tool, and wait again if it says `ph: timed out`.
- You type into, close, hide and describe only the sessions that you started, and what those started. `ph tell` reaches every agent.
- A command that fails exits with 1 and says why in one line. Put that right before you run it again.
- Never run plain `ph` or `ph attach`: that is the whole window, for a person. Leave `ph setup`, `ph look`, `ph keys` and `ph kill-server` to the host user.
- For anything else: `ph help` has a line for each command, and `ph help COMMAND` is one in full, with the shape of its `--json`.

## The guides

Read one before its job:

- `ph skill sessions`: start, brief, check or follow other sessions.
- `ph skill rav`: begin or carry on a project, a feature or research.
- `ph skill cards`: put up, change or end a card of the Phactory Floor.

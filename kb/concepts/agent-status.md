# Agent status: OSC 7501 and OSC 7577

Last read: 2026-12-22 (the tools), 2026-12-20 (the agents, measured with Claude Code 2.1.353 and Codex 0.177.3). Agents change often, so check their version before trusting this page.

## OSC 7501: a program says how it is doing

A program prints `ESC ] 7501 ; state=<state> : kind=<kind> : msg=<base64> : id=<child> ESC \`. The states are idle, working, blocked, done, error and clear. The kinds of blocked are permission, question and auth.

- **Claude Code asks first.** It sends `OSC 7501 ; ?` at start and reports only if the terminal answers. `TERM` makes no difference. `[study]`
- **Codex does not ask.** It reports from the first frame. `[study]`
- **It is as fast as anything else,** usually 0.05 to 0.2 s before the hooks. `[study]`
- **Records with an `id` are children:** subagents and background shells. Every tool that ignored children got complaints that a parent looks finished while they run ([herdr #5004](https://github.com/herdrdev/herdr/issues/5004), [cmux #20346](https://github.com/manaflow-ai/cmux/pull/20346)). `[issue]`
- **What Claude Code 2.1.358 sends for a subagent:** `working` with its name as `title` at the start, `clear` at the end, at every depth. Not who its parent is, and not that it waits for a permission: then the root record says `blocked` with the question, one question at a time, and not whose. A subagent that waits for its own child is cleared and comes back. The `PermissionRequest` hook has the subagent's id and the command, also at once for a question that is second in the queue. After a "No" no hook comes. Recorded with a scripted model, 2026-12-25. `[study]`
- **Codex 0.180 sends nothing for a subagent,** and says `done` while two still run. It does use an id for a question before its first root record: `state=blocked:kind=permission:id=startup/hooks`. `[study]`
- **Claude Code stays `working` after its turn has ended** while a background command, a monitor or a subagent runs (since 2.1.326, by its changelog). Whether it waits for you is only in its `Stop` hook, which runs at every end of a turn and lists `background_tasks`. The `idle_prompt` notification is not sent while a subagent runs. Read in its documentation on 2026-12-24, and seen with 2.1.358. Codex reports `done`.
- **Nothing reports a crash.** After `kill -9` the last state stays. The terminal has to notice that the process is gone. `[study]`

Who reads it: Zellij and tuios in releases, cmux in its source, tmux and herdr on their main branches. `[study]`

## OSC 7577: a program says how to resume it

A program reports the command and folder that bring it back, signed with a token that the terminal put in its environment. A file printed with `cat` cannot fake it, because it does not have the token. herdr-core accepts it since 0.1.23, and the pi agent sends it. In our study neither Claude Code nor Codex did. `[study]` `[issue]`

## What the tools learned

- **Do not read the screen.** Every agent update breaks some rule. herdr has 22 rule files and about 16 open issues of this kind, and dropped the idea in herdr-core. `[study]`
- **When you do not know, say so.** A default of idle hides an agent that waits for you. `[study]`
- **Rank the sources, do not score them.** `[study]`
- **Tie a report to a pane by an id we gave it,** never by title, folder or a reused tty name. `[study]` `[issue]`

## In phactory

Decided in [adrs/agents.md](../../adrs/agents.md). Detail and timings are in `research/spikes/agent-state.md` in the design record, and OSC 7577 is written out in `research/codebases/small-and-adjacent.md`, synthesis (e).

A parent with children still running is shown as waiting, with their number. Since 2026-12-25 we keep the records with an id: a number on the row, and a child that waits makes its pane wait. Open: do we accept OSC 7577?

# cmux

Last read: 2026-12-22, `docs/` and `cmux-tui/` at `3a02cb3` (2026-12-21), `CHANGELOG.md`, and the issues linked below. The Swift app was not read again. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are).

## What it is and who it is for

A native macOS terminal for people who run many agents, with the best notifications we have seen. It is two products in one repository. The app owns its shells, so they end with it. **cmux-tui** is a Rust daemon that owns them instead, and the app is being moved onto it. Licence GPL-3.0 or later, so read it for ideas and copy no code. `[study]`

## Source

https://github.com/manaflow-ai/cmux. The full study is `research/codebases/cmux.md` in the design record.

## Architecture in brief

This is cmux-tui, not the app.

- **Pty and emulator:** one small host process per terminal holds the pty. The server parses with libghostty-vt. `[src]`
- **Threads:** many. `[src]`
- **What a client gets:** a replay of the screen and then raw output, or styled runs of cells. `[src]`
- **Limit on drawing:** changes are merged into at most one update per frame (`cmux-tui/spec/render.md`). We did not find the length of a frame. `[src]`
- **Protocol:** JSON lines. The server lists its capabilities by name and clients check for the one they need. `[study]`
- **Input:** not read.
- **Layout:** a split tree. A terminal can be shown in more than one tab. `[study]`
- **Persistence:** SQLite and a journal. After `kill -9` of the server, the shells lived and were picked up again. `[study]`
- **Tests:** Rust tests, not studied.

## Worth taking

- **How to tie a report to a pane:** an id we put in the environment, then the tty, then the process tree. Never the title or the newest file. Read `docs/agent-session-tracking-spec.md`. `[study]`
- **Answering a permission from elsewhere.** The agent's hook waits up to 120 seconds for an answer and then falls back to the agent's own prompt. Read `docs/feed.md`. `[study]`
- **Pausing idle agents.** Off-screen agents over a limit are stopped and resumed when you look at them. Read `docs/agent-hooks.md`. `[study]`
- **What a window needs from Ghostty:** a mode where the app feeds it bytes. Read `docs/ghostty-fork.md` before planning one. `[study]`

## What we already took

A printed skill as the interface for agents, no tool server, a state that ends when the agent's process does, and the rule that nothing is written to the user's agent settings.

## What we do differently, and why

- **OSC 7501 comes first, not hooks.** It needs nothing installed. Hooks know more about subagents, so this is worth another look when we need that.
- **The daemon came first, and there is no window.** They went the other way, and about 640,000 lines of Swift later are moving to a daemon. `[study]`
- **One process holds all ptys.** Theirs survives a server crash. Ours does not, and we accept that for now.
- **Small on purpose:** two agents, one machine, no telemetry.

## Fixed after users hit it

None of these has been followed up in phactory unless it says so.

1. **Alerts on the wrong pane.** The same folder was open in several tabs, macOS had reused a tty name, and the first match won. [#7228](https://github.com/manaflow-ai/cmux/pull/7228) `[issue]`
2. **A forked conversation came back as its parent.** At the start Claude Code reports the parent's id. The new id appears at the first prompt. Check what we save for `--fork-session`. [#5910](https://github.com/manaflow-ai/cmux/pull/5910) `[issue]`
3. **Agents came back as plain shells after two quick quits.** Late messages from the old processes cleared what the new ones had restored. Try two fast daemon restarts. [#21368](https://github.com/manaflow-ai/cmux/pull/21368) `[issue]`
4. **"Would like to access data from other apps"** on every agent start, because the socket was under `~/Library/Application Support`. Ours is in `~/.ph`, so leave it there. [#5176](https://github.com/manaflow-ai/cmux/pull/5176) `[issue]`
5. **Slow typing from titles that change all the time.** Agents animate their title. Each change did work across the app. They now keep the last title and act every 50 ms. [#8084](https://github.com/manaflow-ai/cmux/pull/8084) `[issue]`
6. **Background subagents marked as ended** when the parent's turn ended. [#20346](https://github.com/manaflow-ai/cmux/pull/20346) `[issue]`
7. **Permission hooks that wait used up the control socket,** and every other command timed out. Waiting requests now have a limit of their own. [#16404](https://github.com/manaflow-ai/cmux/issues/16404) `[issue]`
8. **70 GB of memory.** One user traced it to hooks that waited 120 seconds each, started without a limit. [#2871](https://github.com/manaflow-ai/cmux/issues/2871) `[issue]`
9. **Claude Code forced into bypassing permissions** by a flag the wrapper added. Never change the flags an agent was started with. [#3547](https://github.com/manaflow-ai/cmux/issues/3547) `[issue]`
10. **A sidebar that costs CPU.** Each status, branch or folder change worked out every row again: one user measured 65 to 101% with it open and 4 to 12% with it hidden. Still open. [#2487](https://github.com/manaflow-ai/cmux/issues/2487) `[issue]`
11. **A message that stays after it was dealt with.** A row must lose its words when the state that caused them ends. [#26639](https://github.com/manaflow-ai/cmux/issues/26639) `[issue]`

## To revisit

- [#1027](https://github.com/manaflow-ai/cmux/issues/1027), "status is flaky", is still open even with hooks. What goes wrong there that OSC 7501 would not fix?
- When cmux-tui has a stable release: how often does the host process save people in practice?

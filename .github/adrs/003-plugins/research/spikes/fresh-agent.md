# Spike 7: a fresh agent writes a plugin for ph

**The hypothesis held. Three fresh agents with one page wrote three plugins, and all three do what was asked.** The page had one wrong sentence and about fifteen gaps. The worst obstacle was not the page but ph: its false "does not end" warning made one agent distrust its own correct plugin.

Run on 2026-12-25 with Claude Code 2.1.358 and Sonnet 5.6, against ph with the nine patches of spike 6. Each agent had an empty folder, a task, the page (`research/plugin-page.md`), a shell and a running ph. It had none of the owner's instructions, skills or plugins. Its commands ran in Claude Code's sandbox: no network, no reading of his repositories or settings, and only its own ph's socket. That ph ran in a sandbox too. I judged each plugin by driving it, not by what its author said.

| Task | Result | Lines | Model turns | Tool calls | Time |
|---|---|---|---|---|---|
| `notes`: a command, a key, a popup with a list and delete | all points work | 162 | 20 | 53 | 154 s |
| `waiting`: sidebar count and status text from events, a history in a popup | all points work | 199 | 16 | 41, stopped | 143 s |
| `jobs`: rows from a file that changes, breaks and goes missing | all points work | 253 | 13 | 12 | 215 s |

The plugins are in `fresh-agent/` as the agents left them, with their tasks and `run.py`, which ran them. Claude Code put the first and the third at 0.37 dollars each at list price.

**The cap.** The proposal said 40 turns. I first counted model turns; Claude Code counts tool calls, and by that the first try had 54. From the second on I held to 40 tool calls and told the agent. The second was stopped there, before its closing words, with its plugin done. About eight of its calls were refused by a permission rule of my box, which I loosened for the third.

## What was wrong or missing on the page

The page was run against ph before the first try, which found three mistakes of mine. After each try I corrected it.

- **Wrong:** "all it shows goes when it ends". Rows stay, as `unknown`. The third agent found it by killing its feed.
- **Rows:** an opened row is a real pane, so `closed` does not end it, and closing it takes the row away. The agent handled both once it knew.
- **Views:** what Escape does, that the entry's view gets no arguments, that a view needs no key.
- **Small things:** who creates the data folder, that `ph press` needs an open window, that a second feed is refused.

Not put on the page: the characters a row's key may have, how long a name may be, and what happens past 100 rows. ph should answer those with an error in words.

## What it says about ph

- **A false alarm is worse than none for an agent.** It read `stuck` in `ph ls --json`, believed it, and told the person not to use the plugin. The bug is fixed on `main`, and tries two and three ran with that fix.
- **The agents checked their work by `ph ls --json`, `ph read`, `ph press` and `ph send`.** That a view is an ordinary pane is what made it possible. What they could not check is the sidebar and the status line: no command prints them. One agent attached a window inside a pane to see its entry.
- **All three chose Python in one file,** with `run` and `view` as two ways into it. Nobody missed a library.

## Not run

Another model, a second person's page, a plugin that draws pictures, a real agent's sessions as rows, and the corrected page on a fourth agent.

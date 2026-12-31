# What works with which agent

What ph needs of an agent, and what each of the three gives it. Claude Code comes first in ph. This page notes where the other two fall short, and designs nothing for them.

Every cell says how we know:

- **Real:** tried with the agent itself.
- **Fake:** tried only in a workflow, with a stand-in for the agent. The names are those in `tests/workflows/`.
- **Read:** from the agent's own documentation or from ph's code. Nobody ran it.
- **Not known:** nobody looked, or the pages do not say.

As of 28 December 2026. The versions tried were Claude Code 2.1.353 to 2.1.358, Codex 0.177.3 to 0.180.0 and Copilot CLI 1.0.130 and 1.0.130-6. They change often.

**Their questions on cards** (`make agents-real`) passed on 28 December 2026 with Codex 0.180.0, Copilot CLI 1.0.130-6 and Claude Code 2.1.358, with a scripted model: whether a folder is trusted, yes, no, a question that changed, a restart, and a message that is refused while it asks; and with Codex and Copilot a command that is cut, whose yes is refused, and two sessions at once. Again on 29 December 2026 with the same versions, and with Claude Code also what a folder brings along; and how to resume an old conversation, asked by two sessions after a restart and answered with one press (tried apart from `make agents-real`). With Copilot CLI 1.0.130-16 on 29 December 2026 also a yes of the phantom, a status line of one's own below the question, an extension, and a tool that `--deny-tool` still refuses after a restart; not all lines in one run.

| What ph needs | Claude Code | Codex | Copilot CLI |
|---|---|---|---|
| **State:** working, idle, done, blocked | Works. It reports by itself (OSC 7501). Real: idle, working, blocked, done. Fake: failed (`d06`). When something still runs behind an ended turn, ph needs its hook from `ph setup --notify`. Fake: `a11`. | Works. It reports by itself (OSC 7501). Real: the reports for idle, working, blocked and done, recorded outside ph. Fake: how ph shows them (`d06`). It says done while a terminal of its own still runs. Real. | Works. It reports by itself (OSC 7501). Real, with 1.0.130-6: idle, working, blocked for a permission and for a question. It says `idle` while it starts and while it asks whether to trust the folder. |
| **Questions it asks you** | Works. blocked, with the question's words. Real: the report. Fake: `b02`. | Partly. Its question in words stops nothing: the turn ends, and your answer is a message like any other. ph says `done` and does not show the question. Real. | Partly. blocked, without the question's words. Real, with 1.0.130-6. |
| **Permission request:** you are told | Works. blocked, with the command, which a long one has cut. Real: the report. Fake: `w01`, and for a subagent `b02`. | Partly. blocked, but without words: Codex sends no message with it. Real: the report. A subagent's is not told apart. Read. | Works for the folder and for a command. blocked, without words, as Codex. Real, with 1.0.130-6, and fake: `at13`. |
| **Permission request:** handed over whole, and answered from elsewhere | For five acts, on a card of the Phactory Floor. Its `PermissionRequest` hook has the whole command, may answer allow or deny, and may wait as long as its `timeout` says (10 minutes if it says nothing). Read. An answer after 13 minutes was taken. Real. In auto mode most calls never ask, so they never reach the hook. Fake: `at02`, `at03`, `at04`. Its dialogs "Run anyway?" and "trust this folder" have a card too. Real, and fake: `at06`. | Its question before a command and "Trust this folder?" are cards of the Phactory Floor. One that it shows only in part has a card without a yes: you give that in its tab. A no ends the turn. Real, and fake: `at08`, `at14`. Its questions for edits and for the network have no card. Read. | The same. Real, and fake: `at13`, `at14`. A no ends the turn. Its questions for edits and for the network have no card. Read. |
| **Text of the level** at its start | Works (`--append-system-prompt`), also when it is resumed. Fake: `j31`, `j33`. Real. | Works, as the setting `developer_instructions`. If you have one of your own, ph adds nothing. Fake: `j31`. Real. | Works, by a hook in a folder of ph's that it is started with (`--plugin-dir`). Without the name of its brief. When a turn is broken off, as by a no to a command, it forgets that text; the reminder names the file with it. Fake: `j49`. Real, with 1.0.130-6. |
| **A reminder** at each prompt, for a session with a level | Works, by a hook in a file that it is started with (`--settings`), beside your own hooks. None if the session brings a `--settings` of its own. It needs Claude Code 2.1.139 or later: before that the reminder is missing, and an error line comes at each prompt. Fake: `j49`. Real, with 2.1.358. | Works, by a hook as a setting for that session (`-c`), beside your own. It asks once whether you trust it: `Hooks need review`. Fake: `j49`. Real, with 0.180.0. | Works, by the same folder. Fake: `j49`. Real, with 1.0.130-6. |
| **Resumed after a restart** | Works, in its own conversation, or begun anew if nothing was said in it. Real, and fake: `r01`, `r02`, `r06`. It keeps the state that it reports. Fake: `r14`. It has the options it was started with (permissions, tools, model, settings, folders), but not a value of more than 500 bytes. Fake: `r15`, `r16`. With the real one: not tried. | Works for a conversation in which something was said. Real once, but not since a fix for the second restart. Fake: `r02`, `r04`. If nothing was said, a shell comes back. Real: it has no session until then. It has its sandbox, approvals, model and `-c` settings again. Fake: `r15`. With the real one: not tried. | Works, in its own conversation, or begun anew. Real, and fake: `r07`. It has the options it was started with again. Fake: `r44`. Real, with 1.0.130-6 and without ph: it keeps by itself that all is allowed, and forgets `--deny-tool`. |
| **Messages** (`ph tell`): delivered | Works, idle or busy. Fake: `j14`, `j18`. It is in daily use with real ones, which is no test. | Works, in the same way. Real, idle and at a question, where it is refused. Fake with a stand-in of no particular make: `j14`. | Works while its line to type in is on the screen; else it is refused, since it may be asking something. Real, with 1.0.130-6, and fake: `at09`. |
| **Messages:** held while you have a line there that you have not sent | Works, until your next Enter, 30 minutes at most. Fake: `j34`. | Should work, in the same way. Not tried. | Should work, in the same way. Not tried. |
| **Standing rules** in the file it reads at every start | Works: `~/.claude/CLAUDE.md`. Fake for the writing: `s09`. Real: 3 of 3 sessions ended their work as the rules say. | Written to `~/.codex/AGENTS.md`, or `AGENTS.override.md` if you have one. Fake: `s09`. Whether a real one keeps to them: not tried. | Written to `~/.copilot/copilot-instructions.md`. Fake: `s09`. Whether a real one keeps to them: not tried. |
| **The guides** (`ph skill`, `~/.ph/guides`) | Works. The standing rules name them, and each is a file. | Should work, by the same rules. Not tried. | Should work, by the same rules. Not tried. |

## What they ask at their start

What ph makes of each, for the Phactory Floor. "Options": the card has each answer, and one key takes it. "Its tab": the card has no key and says in which tab the question stands. "Nothing": no card. As of 29 December 2026, with the versions above.

| Question | What ph makes of it | How checked |
|---|---|---|
| Claude Code: trust this folder | Yes and no | Real |
| Claude Code: how to resume an old conversation (from a summary, as it is, don't ask again) | Options, and the same question of several sessions is marked as such. The last answer is remembered, so it is given in its tab | Real, all three answers, with two sessions at once and one press, and fake: `at22`, `at24`. |
| Claude Code: whether to try its fullscreen renderer | Its tab | Real |
| Claude Code: "Resume this conversation?" (go on, or begin a new one) | Options if its answers are numbered, else nothing | Read. Its screen was not seen. |
| Claude Code: a new MCP server in this project | Its tab | Real, and fake: `at23` |
| Claude Code: several new MCP servers in this project | Its tab | Real, and fake: `at23` |
| Claude Code: imports of CLAUDE.md from outside of the folder | Its tab | Real, and fake: `at23` |
| Claude Code: the warning of the mode without permissions | Its tab | Real, and fake: `at23` |
| Claude Code: an API key in the environment | Its tab | Real, and fake: `at23` |
| Claude Code: not logged in | Nothing. It asks no question and says so at its usual line | Real |
| Codex: trust this folder | Yes and no | Real |
| Codex: a new version, a login, hooks that are new, and in which folder to resume | Nothing | Read |
| Copilot: trust this folder | Yes and no | Real |
| Copilot: start an extension | Yes and no | Real, 1.0.130-16. Several extensions are asked for one after the other, each with a card. |
| Copilot: "Enable autopilot mode" | Its tab | Real, 1.0.130-16: its card has no key. Fake: `at28`, `at29`. With `"defaultPermissionMode": "allow-all"` in its settings it does not come. |
| Copilot: a session that another program may hold ("Session in use") | Its tab | Read in its program, and fake: `at28`. |
| Copilot: a path outside of its folder ("Allow path access"), to read or to write | Yes and no | Real for reading, 1.0.130-16. For writing its screen and Escape are real, the yes is fake: `at31`. A command that writes there asks as a command, and says so above it. |
| Copilot: an address ("Do you want to allow this access?") | Yes and no | Real, 1.0.130-16, and `at31`. After a yes it asks for the command too, which is a card of its own. |
| Copilot: a login, a new version | Nothing | Nobody looked |

The phantom can say yes to a question of Copilot whose card has yes and no, by a line of the mandate that names these (`ph tell PANE --yes LINE TEXT`). Real for a command, with 1.0.130-16. Fake: `at28`, `at29` and `at31`.

A no to Copilot is Escape. With the real 1.0.130-16 it did the same as the frame's plain No for each kind:

- A command, a path and an address: nothing is done, the turn is over and the model isn't asked again.
- Start an extension: it is left out, and the session goes on.
- Trust this folder: Copilot ends.

## What is missing, in short

- **Codex:** its questions in words, for edits and for the network.
- **Copilot:** the same.

## Where this was read

- Claude Code: [hooks](https://code.claude.com/docs/en/hooks), read on 27 December 2026, and [sessions](https://code.claude.com/docs/en/sessions), read on 29 December 2026.
- Codex: [hooks](https://learn.chatgpt.com/docs/hooks), [settings](https://learn.chatgpt.com/docs/config-file/config-reference), [AGENTS.md](https://learn.chatgpt.com/docs/agent-configuration/agents-md) and [skills](https://learn.chatgpt.com/docs/build-skills), read on the same day.
- Copilot CLI: [hooks](https://docs.github.com/en/copilot/reference/hooks-reference), [commands](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-command-reference) and [instructions](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-custom-instructions), read on the same day.
- What was tried with real agents is in [adrs/features.md](../adrs/features.md) after the word "Real:", and in ph's design record.

A change to one of these belongs in this table, in the same commit.

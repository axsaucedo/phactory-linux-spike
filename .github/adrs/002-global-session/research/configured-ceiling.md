# How far a configured harness reaches

Date: 2026-12-25. What an outside program can set in an existing harness without forking it: Claude Code first, then Codex and Copilot CLI. From their documentation of that day. **Nothing here was run by us in this task.** What was seen in an earlier run, with Claude Code 2.1.358, Codex 0.180.0 and a scripted model on 2026-12-24, is marked "seen".

## In short

**The ceiling is much higher than this round assumed, because of one thing that is new: mods.** Since Claude Code 2.1.287 a plugin may contain JavaScript that runs inside Claude Code. It can draw a pane, add tools and commands, start a turn from a timer, choose the model of each request, and replace what a compaction leaves. Of the examples the plan gives for "only our own harness can", a mod reaches almost all, by its documentation.

What stays out of reach is not a feature but ownership: which program it is, whose model it runs on, what it looks like as a whole, and when it changes.

## All of it can live in a folder of ph's

`~/.ph/home/` with a `CLAUDE.md`, a `.claude/` folder and one plugin, and a start line such as:

```sh
cd ~/.ph/home && claude --plugin-dir ./plugin --name home
```

Nothing in `~/.claude` has to be touched. Three things to know:

- **His own settings still come in,** unless `--setting-sources` leaves out `user`. That is probably wanted: his instruction file is his profile. It also brings his other plugins, skills and hooks, with their cost.
- **The first start asks him to trust the folder.** `[docs]` [trust](https://code.claude.com/docs/en/hooks#workspace-trust)
- `CLAUDE_CONFIG_DIR` would separate it wholly, and then he would have to sign in again there. Not needed.

## What can be set

"Folder" means: by files in that folder or flags on that line, without his global settings.

| What | What it gives the global session | Folder? | Source |
|---|---|---|---|
| **Instructions** `CLAUDE.md`, `.claude/rules/` | Its role. Read again from disk after a compaction | Yes | [memory](https://code.claude.com/docs/en/memory) |
| **Auto memory** | Its notes, a folder with an index. `autoMemoryDirectory` can put it beside the rest | Yes | [memory](https://code.claude.com/docs/en/memory) |
| **System prompt** `--append-system-prompt-file`, or `--system-prompt-file` in place of the whole | Its role with more weight, or the coding instructions gone. Kept over a resume: a changed file is ignored without a word unless `--system-prompt-snapshot off` (seen) | Yes, flags | [flags](https://code.claude.com/docs/en/cli-reference#system-prompt-flags) |
| **Output style** | The same by a file; leaves out the coding instructions unless told to keep them | Yes | [output styles](https://code.claude.com/docs/en/output-styles) |
| **Skills** | ph's skill in full, loaded when needed, and commands of our own | Yes | [skills](https://code.claude.com/docs/en/skills) |
| **Hooks,** 35 events | See below | Yes | [hooks](https://code.claude.com/docs/en/hooks) |
| **Tools** | ph's commands through its shell; an MCP server; or a mod's own, run in the same process | Yes | [mcp](https://code.claude.com/docs/en/mcp), [mods API](https://code.claude.com/docs/en/plugins/mods/api#add-a-tool) |
| **Which tools at all** `--tools "Bash,Read"` | A lead that cannot edit files, and a shorter start | Yes | [flags](https://code.claude.com/docs/en/cli-reference) |
| **Permissions** | `Bash(ph *)` without asking, the rest as he likes. A redirect needs a rule of its own (seen) | Yes | [permissions](https://code.claude.com/docs/en/permissions) |
| **Subagents, agent teams** | Helpers inside it. Teams are experimental and Claude only; ph's panes do this for all agents | Yes | [subagents](https://code.claude.com/docs/en/sub-agents), [teams](https://code.claude.com/docs/en/agent-teams) |
| **Status line** | A script of ours draws one or more rows, for example who waits. It costs no tokens | Yes | [status line](https://code.claude.com/docs/en/statusline) |
| **Prompts by the clock** `/loop` | Not needed: `ph auto` | - | [scheduled tasks](https://code.claude.com/docs/en/scheduled-tasks) |
| **Messages into it** | Each session has a socket, and "a script or hook" may post to it: a turn starts, or the running one reads it. The words arrive as another session's and not as his. The documentation tells how to find and open it, and not the whole format of a message | Yes | [the inbox socket](https://code.claude.com/docs/en/cross-session-messaging#the-sessions-inbox-socket) |
| **Channels** | Events pushed in by an MCP server. Research preview; one of our own needs a flag called "dangerously" | Partly | [channels](https://code.claude.com/docs/en/channels-reference) |
| **Remote Control** `--remote-control` | The same session on his phone. Needs a claude.ai login | Yes, flag | [remote control](https://code.claude.com/docs/en/remote-control) |
| **Model, effort, fallbacks** | Per session, and with a mod per request | Yes | [model](https://code.claude.com/docs/en/model-config) |
| **As a process** `claude -p`, `stream-json`, the SDK | Its loop with a face of our own | Yes | [headless](https://code.claude.com/docs/en/headless), [our page](../../../../kb/projects/claude-agent-sdk.md) |
| **Plugin** | All of the above but instructions, permissions and flags, as one folder with a version, loaded by `--plugin-dir` for this session only | Yes | [plugins](https://code.claude.com/docs/en/plugins/components) |

### Hooks, for this session

| Event | What it may put in |
|---|---|
| `SessionStart`, with the source `startup`, `resume`, `clear` or `compact` | Up to 10,000 characters of context, a first message, a title. **This is the live picture after each compaction** |
| `UserPromptSubmit` | Context beside each prompt, also on turns that it starts itself |
| `PreCompact` | What the summary must keep, or a veto |
| `PostCompact` | Nothing. It reads the summary |
| `Stop` | Send it on with a reason, or let it end |
| A command hook with `asyncRewake` | Runs in the background and **wakes the session** when it exits with 2 |
| `FileChanged` | A note that a file changed. It cannot speak to the model |

### Mods, on top of that

`[docs]` [overview](https://code.claude.com/docs/en/plugins/mods/overview), [API](https://code.claude.com/docs/en/plugins/mods/api), [events](https://code.claude.com/docs/en/plugins/mods/events), [interface](https://code.claude.com/docs/en/plugins/mods/interface), [types](https://github.com/anthropics/claude-code/blob/main/mods/types/claude-code.d.ts)

| The plan's example of what only our own harness can | With a mod |
|---|---|
| The interface drawn in the pane | A pane beside the talk with tabs, buttons and fields, rows above the line he types in, tool calls drawn our way. Not the whole screen: a pane takes 45% of the width at most, and one that opens by itself needs 144 columns, or 110 after he has opened it once |
| Deciding when the agent wakes | A timer in the background runs `ph ls --json` for no tokens, and `$.prompt.submit` starts a turn only when our code says so |
| A tool that returns ph's state at once | `$.tool.register`, and `$.process.run` in the same process. ph still starts as a program each time |
| What is kept at a compaction | `session.compact` gets all messages and may return its own in their place |
| Cost control per turn | `turn.step` sees each request and its tokens, can send it to a cheaper model, or answer in its place. `--max-budget-usd` works only in `-p` |
| Changing the loop itself | Steps can be watched, changed and answered. The loop cannot be replaced |

**The other side of mods:**

- They are new, and many details carry the version that brought them, from 2.1.286 up to 2.1.339. Limits and names will move.
- **Where a guard is loaded, less works:** with a Team or Enterprise login, or on a machine with managed settings, hooks of a user's mod on the system prompt and on the `classic.` events do not run. An administrator can switch off all mods of users with one option. Then everything that rests on one stops. [admin](https://code.claude.com/docs/en/plugins/mods/admin)
- A mod runs with all his rights and outside the sandbox.

## What a configured session costs before his first word

**Seen, one number:** with an empty home, no project files and a key for a scripted model, the first request of `claude -p` was **119,918 bytes with 12 tools, and 4,310 bytes with 3 tools under `--bare`**. Limits of this number: bytes and not tokens; other starts of the same version offered 23 tools, so it depends on how it is started; the interactive program was not measured; his folder with a long instruction file and many skills would be larger. It is sent again with each request, from the cache if that is still warm.

`--bare` shows how far down it can go, and is no way out: it leaves out hooks, `CLAUDE.md` and memory, and cannot use a subscription. `--tools`, `--system-prompt-file` and `--setting-sources` cut in the same places and keep those. **How far they get is not measured,** and it is the cheapest useful number to get.

## What cannot be reached this way

1. **Another kind of model.** Claude Code speaks Anthropic's formats. An endpoint that offers only the OpenAI one needs a translator, and then loses features. [gateways](https://code.claude.com/docs/en/llm-gateway-protocol)
2. **A loop that we own.** When the closed program changes, the session changes. That can happen **without a new version:** pasted prompts began to be wrapped in a tag while the version stayed the same, and a tool that looked for its own mark at the start of the text delivered the same report to its lead about every 17 seconds for an hour and a half ([agent-orchestrator #7606](https://github.com/OrchestratorInc/agent-orchestrator/issues/7606); the cause is its reporter's reading).
3. **A look that is ph's as a whole.** Its line to type in, its keys, its messages and its size stay.
4. **A start as small as a page.** At best a good part of it is cut.
5. **A session that is certain to have what we gave it.** It cannot say whether its memory was loaded whole or cut ([#82056](https://github.com/anthropics/claude-code/issues/82056)), a settings file of an organisation wins over ours, and an update may rename a hook. A program of ours checks what it sends, because it writes it.
6. **The same thing for Codex or Copilot.** Everything above is Claude Code's. A second harness is a second configuration.
7. **A child that says it waits, over plain `claude -p`.** Seen: a tool that is not allowed is refused at once, and a question is only its last text. **The documentation knows a way round:** with the SDK's `canUseTool`, or an MCP tool for permissions, the run does stop and ask our program, also with a question. So this is a limit of the plain command and not of driving Claude Code. In a pane it needs neither, since ph reads the state.

## Not known by anyone here

What really comes back after a compaction (documentation only), how long a resume takes, how late events arrive, and what an idle hour costs. Also whether the socket takes a message from ph and how it is shown, and everything about mods in practice.

## Codex, briefly

| | |
|---|---|
| Folder of its own | `CODEX_HOME`, or a profile file; `AGENTS.md` in the folder, 32 KB of it by default (seen) |
| Hooks | `SessionStart` also with the source `compact`, `UserPromptSubmit`, `PreCompact`, `PostCompact`, `Stop` and others; added context of about 2,500 tokens by default. A hook must be trusted by him first |
| Prompt | `developer_instructions`, `model_instructions_file`, `compact_prompt` |
| Tools, skills, plugins | MCP servers, skills, plugins |
| Status line | Chosen from given items |
| Another endpoint | A provider with `base_url`, but only over the Responses API, so an endpoint with Chat Completions alone does not do |
| As a process | `codex exec --json`, an SDK, and the **app server**: a documented protocol for whole clients, with approvals, and the terminal interface itself can connect to it. **This is more than Claude Code offers here, and the program is open source** |
| Not there | Anything like mods. After a resume, `-s workspace-write` is lost (seen) |

[config](https://learn.chatgpt.com/docs/config-file/config-reference), [hooks](https://learn.chatgpt.com/docs/hooks), [app server](https://learn.chatgpt.com/docs/app-server)

## Copilot CLI, briefly

`COPILOT_HOME` moves all of its folder. It has instruction files, skills, agents, hooks (at the start of a session too), MCP servers, plugins, a status line, a programmatic mode, an SDK and a server for the ACP protocol. **It takes any OpenAI-compatible endpoint** by a `providers.json`. Whether a hook may add context after a compaction was not found on the pages we read. It reports no state to ph today. [config folder](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-config-dir-reference), [models](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-llm-models), [hooks](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/use-hooks)

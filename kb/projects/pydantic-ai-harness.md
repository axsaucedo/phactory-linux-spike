# Pydantic AI Harness, and Pax

Last read: 2026-12-25, the repository `pydantic/pydantic-ai` at `efa034371` (documentation and file list; the source was measured and not read), [the launch post](https://pydantic.dev/articles/pax-harness-1-0) of 2026-12-22, and PyPI. Nothing was installed or run. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

## What it is

Three layers, all MIT, all in one repository:

| Layer | Package | What it is |
|---|---|---|
| **Pydantic AI** | `pydantic-ai` 2.84.0 | The agent loop: a model, typed tools, message history |
| **The harness** | `pydantic-ai-harness` 1.0.0 | More than 100 "capabilities" that an agent is put together from: files, shell, memory, compaction, sub-agents, spending limits |
| **Pax** | `pydantic-ai-pax` 1.0.0 | A coding agent in the terminal on top of both, **and a terminal interface for any agent of your own** |

**What was released, and when.** The harness had its first release on PyPI on 2026-04-13 as 0.1.1, in a repository of its own, `pydantic/pydantic-ai-harness`. That repository is archived: the code moved into `pydantic/pydantic-ai`. A beta of harness and Pax was announced on 2026-11-25, and **1.0 of both came out on 2026-12-22**, three days before this reading. Pax was called CLAI 2 before (`pydantic-clai2`, until November). A search still finds the old repository first, with 0.36.0 of September as its last release. `[docs]`

Source: https://github.com/pydantic/pydantic-ai, documentation at https://pydantic.dev/docs/ai/harness/ and https://pydantic.dev/docs/ai/pax/.

## 1. The main agent, and how the user reaches it

- **The library has none.** An agent is a Python object. How it starts and who talks to it is up to the program around it. `[docs]`
- **`pax --agent my_module:agent`** gives such an object a full terminal interface: streaming, a line to type in, typing into a running turn, resuming, forking, a status row. None of Pax's own tools come with it unless named with `-x`. `chat(agent)` does the same from Python, `--web` in a browser (alpha). `[docs]` [your own agent](https://github.com/pydantic/pydantic-ai/blob/main/src/pydantic_ai_pax/docs/reference.md#your-own-agent)
- **From another program:** `pax sessions --json` lists live sessions with `idle`, `running` or `waiting` and what they wait for. `pax sessions send ID TEXT` starts a turn in one, or reaches the running one. The text arrives as the words of a named peer and never as the user's, so it cannot approve anything. `[docs]` [sessions](https://github.com/pydantic/pydantic-ai/blob/main/src/pydantic_ai_pax/docs/reference.md#sessions)
- **`--session-id` and `--resume`** are flags of Pax as of Claude Code. By our source, ph brings back a pane that was started with the first by giving it the second, whatever the program. Not run. `[src]`
- **It reports its state by OSC 7501**, on by default: `working`, `blocked` with `permission`, `question` or `auth`, `done`, `error`. This is what ph reads. It also has a plugin for herdr that lets herdr reopen a conversation. `[docs]` [terminal status](https://github.com/pydantic/pydantic-ai/blob/main/src/pydantic_ai_pax/docs/reference.md#terminal-status)
- **Pax has an orchestrator** in its web interface: see 6.

## 2. Memory

- **`Memory`** is a capability: `MEMORY.md` and further Markdown files, in a folder, SQLite or Postgres. The model gets four tools to write, read, search and delete. An excerpt of `MEMORY.md` and the names of the others are put before the prompt, 2,000 tokens at most, once per run and only when they changed. `[docs]` [memory](https://github.com/pydantic/pydantic-ai/blob/main/docs/harness/memory.md)
- **Over the limit** the rest is left out, with a note that says so and names the tool to read it. `[docs]`
- **It is given to the model as data the agent wrote,** never as instructions, so that a note cannot speak for the user. `[docs]`
- Pax keeps it per project in plain files, and it is **off** by default there. A session in the home folder gets none. `[docs]`
- **Conversations** are saved after every step, in SQLite, Postgres or MongoDB (`StepPersistence`), and can be searched (`ConversationSearch`). `[docs]`

## 3. Profile of the user

None is described.

## 4. Knowledge it builds

- **`Skills`** reads the same `SKILL.md` files as Claude Code, from `.agents/skills` and `.claude/skills`. Names and descriptions are always there, the body is loaded when the model asks for it. `[docs]` [skills](https://github.com/pydantic/pydantic-ai/blob/main/docs/harness/skills.md)
- `CapabilityCreation` lets an agent write new tools for itself while it runs, and Pax can load a plugin it has just written. Pax's `/reflect` proposes changes to instructions and skills. `[docs]`

## 5. Standing context

**Whatever we put in.** A bare agent sends our instructions and the descriptions of our tools. The measured size of `Coder` or Pax is not stated; the post says that its smallest coding agent, `Freehand`, starts with 400 tokens. `[docs]`

**Compaction is 14 building blocks,** from emptying old tool results to a summary by a model, joined into tiers. A program can **pin** content so that it survives. `[docs]` [compaction](https://github.com/pydantic/pydantic-ai/blob/main/docs/harness/compaction.md)

## 6. Orchestration

- **`SubAgents`** run inside the same program, on any model. `Peers` passes messages between agents without steering them. `[docs]`
- **Pax's orchestrator is an agent that only delegates.** It has no shell, no file tools and no code. It has twelve tools and one to ask the user: list, create and destroy workspaces; start, send to, read, wait for, interrupt and answer a session; find, archive and unarchive old ones. Its conversation is one file. It speaks to sessions under its own name, **may not approve anything for them**, reads each item cut to 600 characters, and must ask before it destroys a checkout. It drives sessions of Pax only. `[docs]` [orchestrator](https://github.com/pydantic/pydantic-ai/blob/main/src/pydantic_ai_pax/PLUGINS.md#orchestrator-an-agent-that-runs-workspaces)
- **By the clock:** `Timers` lets an agent wake itself, while its program runs; a restart loses them. Runs that outlast a crash need one of ten engines such as Temporal or DBOS. A plain schedule is left to whoever starts the program. `[docs]` [timers](https://github.com/pydantic/pydantic-ai/blob/main/docs/harness/timers.md)
- **Paxie**, a personal assistant that leads many agents on a server, is announced for January 2027 and is not out. `[docs]`

## 7. What it costs, and where it broke

- **Money:** `SpendLimits` refuses the next request once a day's or a conversation's budget is spent. `[docs]` [spend](https://github.com/pydantic/pydantic-ai/blob/main/docs/harness/spend.md)
- **Tracing** is OpenTelemetry, to their own Logfire or any other place. It is optional. `[docs]`
- **It moves fast.** 73 releases of the harness in eight months, eight of them since 2026-11-28. From 1.0 on there is no intended breaking change in a minor version, the rule that Pydantic AI has. Its next major version may come from three months after 2026-06-23 on, so at any time. Everything under `experimental` is outside the promise. `[docs]` [version policy](https://github.com/pydantic/pydantic-ai/blob/main/docs/version-policy.md)
- **Open issues on 2026-12-25:** 2,566 in the repository, 102 with Pax in the title. Of the kind that matters here: a request for a documented way for supervisors to see a session's state ([#18402](https://github.com/pydantic/pydantic-ai/issues/18402)), messages from peers that are neither confirmed nor deduplicated over a restart ([#18327](https://github.com/pydantic/pydantic-ai/issues/18327)), and spending limits that miss some compaction calls ([#20318](https://github.com/pydantic/pydantic-ai/issues/20318)). `[issue]`
- **Weight:** 7.2 MB of Python in the harness and 4.5 MB in Pax, by file size, on top of the framework. Pax names 23 packages that it needs directly. `[src]`

## Models and who pays

- **Any OpenAI-compatible endpoint with a bearer token:** `OpenAIChatModel` with `OpenAICompatibleProvider(name, base_url, api_key)`. There is a provider of its own for a LiteLLM proxy. `[docs]` [compatible APIs](https://github.com/pydantic/pydantic-ai/blob/main/docs/models/compatible-apis.md)
- **What is lost there.** Features that only OpenAI's API has are switched off for a name it does not know, and thinking or structured output may be ignored or refused until the "model profile" is set by hand. OpenAI's newest models refuse tools over Chat Completions while they reason. Native compaction by the provider needs the provider's own API; the building blocks work anywhere. `Caching()` has to be asked for with Claude models, and whether a gateway passes that on is not stated. Tool calls that come in a wrong shape can be repaired in a subclass. `[docs]`
- **Subscriptions:** Pax signs in with ChatGPT and GitHub Copilot. For Claude it starts the unmodified Claude Code through the Claude Agent SDK, with its tools, hooks and memory switched off, and uses it as a model only. "For your own use only", and each call then depends on a second program. `[docs]` [Claude Agent provider](https://github.com/pydantic/pydantic-ai/blob/main/docs/models/claude-agent.md)

## How large a useful agent on it is

Counted on 2026-12-25 from the repositories. `[src]`

| Agent | Size | What it is |
|---|---|---|
| `examples/coding_agent.py` | 25 lines | A coding agent for a folder: `Coder()` and a workspace |
| `examples/research_agent.py` | about 2 KB | Research on the web with sources |
| `create-agent-harness`, template | 84 lines | An agent led by skills, for a job without a person |
| Code Puppy 1.0 (`b1052c6`) | 6,837 lines; the post says 3,760 | Another coding agent built on Pax, with a move from its old version, which had 222,000 lines more |
| Prism | 1 MB of Python | A service that reviews pull requests |

[`create-agent-harness`](https://github.com/EthicalML/agent-skills-marketplace) is a public skill for building such an agent. It sets up one file and a folder of skills: an endpoint by address and key, `Skills(folder)`, two to four typed functions as the default tools, and shell and files only for local runs of skills that need them. It tells the agent never to ask, and checks from the message history, not from the answer, that the skill was really loaded. It was tried in August. Its commented import `pydantic_ai_harness.filesystem` is `file_system` in 1.0, which shows how names moved. It has no interface, no memory and no session that lasts.

## 8. For ph

**It gives:** the loop, any endpoint, typed tools from plain functions, compaction with pinned content, a spending limit, saved conversations, skills, and through Pax a finished interface that speaks OSC 7501. **It leaves to us:** tools for ph's commands, the live picture, what wakes the agent, and what may be remembered. **How much of it a lead that only delegates would need:** the loop, a dozen functions, one compaction, a spending limit and Pax as its face. Not files, shell, sandboxes, sub-agents or durable engines.

**Take:** the tool list of Pax's orchestrator, that it speaks under its own name and can approve nothing, and results cut to a fixed length with a way to read more. **Care:** version 1.0 is days old. Pin exact versions, and use as few capabilities as possible.

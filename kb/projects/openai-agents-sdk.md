# OpenAI Agents SDK

Last read: 2026-12-25, the documentation in `openai/openai-agents-python` at `fa042d96f`. Nothing was installed or run. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are). The same points as [the Claude Agent SDK](claude-agent-sdk.md), shorter.

## What it is

A small framework for agents in Python (0.30.0, 2026-12-24) and TypeScript, MIT. Unlike Claude's it runs the loop itself, in our process, and is **not** Codex as a library. For that there is the [Codex SDK](https://learn.chatgpt.com/docs/codex-sdk) and the [app server](https://learn.chatgpt.com/docs/app-server). `[docs]`

## What comes with it

| Part | |
|---|---|
| The loop, typed tools from functions, MCP | Yes |
| Editing files, running commands, skills | In "sandbox agents", which work in a folder of their own; there is a client for the local machine |
| Codex as a worker | An experimental tool that starts the Codex CLI on a task and can keep its thread |
| Approvals | A tool can wait for a yes, and the paused run can be saved |
| Sessions | SQLite and others |
| Compaction | A session class that uses OpenAI's own Responses API. A general one is not described |
| Subagents | Agents as tools, and handing over |
| Tracing | On by default, **and it sends traces to OpenAI**. Switch it off by a variable or a call |
| Terminal interface | `run_demo_loop`, a loop for tests. No more |
| A clock, a lasting memory of the user | Not described for the plain agent. Sandbox agents have a memory of their own |

All `[docs]`: [index](https://github.com/openai/openai-agents-python/blob/main/docs/index.md), [tools](https://github.com/openai/openai-agents-python/blob/main/docs/tools.md), [sandbox agents](https://github.com/openai/openai-agents-python/blob/main/docs/sandbox_agents.md), [sessions](https://github.com/openai/openai-agents-python/blob/main/docs/sessions/index.md), [tracing](https://github.com/openai/openai-agents-python/blob/main/docs/tracing.md), [repl](https://github.com/openai/openai-agents-python/blob/main/docs/repl.md).

## Who pays, and other models

- An OpenAI API key. Use of a ChatGPT subscription is not stated. `[docs]`
- **Any OpenAI-compatible endpoint:** `OpenAIChatCompletionsModel` with an `AsyncOpenAI(base_url, api_key)`. `[docs]` [models](https://github.com/openai/openai-agents-python/blob/main/docs/models/index.md)
- **What is lost there:** the tools that OpenAI hosts, searching for tools, compaction by the server, chained responses, the websocket, and lasting reasoning, all of which belong to the Responses API. Usage may be missing from a stream unless asked for. Tracing has to be switched off or given another place, as it wants an OpenAI key. The adapters for LiteLLM and Any-LLM are "best-effort, beta". `[docs]`

## Maturity

0.x on purpose: a new middle number may break things, and does (0.21, 0.22 and 0.28 did). 11 releases since 2026-11-25. 16 open issues, the fewest of all we looked at. `[docs]` `[issue]`

## For ph

For a lead that only delegates it would do: loop, tools, SQLite session, any endpoint. We would write the compaction and the whole interface. Pydantic's harness has both, so there is no reason to prefer this one unless the model is OpenAI's own.

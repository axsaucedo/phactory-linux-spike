# Claude Agent SDK

Last read: 2026-12-25, the documentation at code.claude.com of that day, and the two repositories' figures from the same day. Nothing was installed or run. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are). What Claude Code itself remembers and how it leads others is on [its own page](claude-code.md); this one is about using it from a program.

## What it is

"A library that runs the Claude Code binary." Python and TypeScript. A program calls `query()`, the SDK starts a `claude` process and talks to it over its standard input and output. So it is not a loop of our own: **it is Claude Code without its face.** `[docs]` [overview](https://code.claude.com/docs/en/agent-sdk/overview), [hosting](https://code.claude.com/docs/en/agent-sdk/hosting)

Source: https://github.com/anthropics/claude-agent-sdk-python (0.2.205, 2026-12-24, MIT) and https://github.com/anthropics/claude-agent-sdk-typescript (0.3.358, 2026-12-24, no licence stated on GitHub). The binary inside is closed and under Anthropic's commercial terms.

## What comes with it for nothing

| Part | With the SDK |
|---|---|
| Reading, writing, editing files, running commands, the web | Yes, the same tools; a program chooses which |
| Permissions | Yes: rules, modes, and a function of ours, `canUseTool`, that is asked and may take its time |
| A question to the user | Yes, it arrives at the same function as the tool `AskUserQuestion` |
| Compaction | Yes, automatic. Steered by `CLAUDE.md` and a `PreCompact` hook |
| Subagents, skills, MCP, plugins, `CLAUDE.md`, auto memory | Yes, loaded from the folder and from `~/.claude` as the program chooses |
| Hooks | Yes, as functions in the program |
| Tools of ours | Functions in the program, offered through an MCP server in the same process |
| Sessions | Files as Claude Code writes them: resume, continue, fork |
| Limits | A number of turns and an amount of money for a run |
| **The terminal interface** | **No.** Nothing is drawn. Input, streaming, showing tool calls and diffs, asking, scrolling and a status line are ours to build |
| Reporting a state to the terminal | No |
| A clock, or anything that wakes it | No. The program sends the next message |

All `[docs]`: [approvals and questions](https://code.claude.com/docs/en/agent-sdk/user-input), [custom tools](https://code.claude.com/docs/en/agent-sdk/custom-tools), [the loop](https://code.claude.com/docs/en/agent-sdk/agent-loop), [sessions](https://code.claude.com/docs/en/agent-sdk/sessions), [cost](https://code.claude.com/docs/en/agent-sdk/cost-tracking).

## Who pays

- **It takes the credentials that Claude Code would.** In order: a cloud provider, a bearer token, an API key, a helper that prints one, `CLAUDE_CODE_OAUTH_TOKEN`, and last the login of a subscription. The last two are a subscription. `[docs]` [authentication](https://code.claude.com/docs/en/authentication)
- **A product for others must use an API key.** Anthropic does not let developers offer its login in their products, "including agents built on the Agent SDK". `[docs]` [legal](https://code.claude.com/docs/en/legal-and-compliance)
- **For one's own use** the pages say that plan limits "assume ordinary, individual usage of Claude Code and the Agent SDK", and that signing in to the unmodified program with one's own subscription is allowed. So a private tool on one's own subscription is foreseen. A sentence that says it outright for a home-made agent is **not stated**. `[docs]`
- An API key in the environment wins over the subscription. `[docs]`

## Another model behind it

- **Not an OpenAI-compatible endpoint.** `ANTHROPIC_BASE_URL` with a bearer token in `ANTHROPIC_AUTH_TOKEN` points it at a gateway, but the gateway has to speak Anthropic's Messages format, `/v1/messages`, or that of Bedrock or Google. A gateway that offers only `/chat/completions` does not work without a translator between. `[docs]` [gateway formats](https://code.claude.com/docs/en/llm-gateway-protocol)
- **What is lost behind a gateway:** features whose headers or fields it drops, and Remote Control. The cache lasts five minutes unless an hour is asked for. For a model it does not know, effort and thinking can stay off, and the cost shown is a guess. `[docs]`

## The eight questions, where they differ from Claude Code

1. **Main agent:** none. The program is the place. It can hold one session open and send it messages.
2. to 4. **Memory, profile, knowledge:** as Claude Code, if the program loads them. With an empty list of setting sources nothing of the user's comes in. `[docs]`
5. **Standing context:** without a system prompt of ours it uses a very short one; the whole prompt of Claude Code is a preset. The tools' descriptions come on top. `[docs]` For scale, seen by a spike of ours on 2026-12-24 with 2.1.358 and a scripted model: the first request of `claude -p` in an empty home was 119,918 **bytes** with 12 tools, and 4,310 with the 3 tools of `--bare`. The SDK was not measured, and `--bare` cannot use a subscription. `[spike]`
6. **Orchestration:** subagents in the same process. Each further session is a process of its own; the hosting page suggests 1 GiB of memory for each as a start. `[docs]`
7. **Cost and failures:** the money it reports is an estimate from a built-in price list. From the same spike: after `kill -9` a session resumes, the cost of the killed call is lost, and two processes can work in one conversation without either noticing. `[docs]` `[spike]`

**It moves with Claude Code:** 15 releases of the Python package and 23 of the TypeScript one since 2026-11-25; still 0.x. 805 and 274 open issues. `[issue]`

## How much of it a lead that only delegates would need

One session held open, our own system prompt, `--tools` set to none, a dozen functions as tools, and `canUseTool`. That is little of what it is, and it still brings a second program of about 170 MB (a figure from [Pydantic's page](https://github.com/pydantic/pydantic-ai/blob/main/docs/models/claude-agent.md)). What it would bring that nothing else does is the subscription.

## 8. For ph

**Take it** if the global session should be Claude Code in all but its looks. Then the price is the interface, which is the larger part of the work. **Otherwise not:** a mod reaches nearly the same places inside the finished program, and keeps its interface ([mods](https://code.claude.com/docs/en/plugins/mods/overview)).

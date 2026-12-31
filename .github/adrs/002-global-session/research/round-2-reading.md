# Round 2, the reading: what the global session could run on

Date: 2026-12-25. This is the reading part of [round 2](proposed-round-2.md). It compares a configured harness (shape 2), a harness of our own (shape 3) and a meta-harness (shape 4). It stands on [how far a configured harness reaches](configured-ceiling.md), [our own earlier attempt](earlier-harness.md), and pages in the knowledge base on [Pydantic's harness](../../../../kb/projects/pydantic-ai-harness.md), the [Claude Agent SDK](../../../../kb/projects/claude-agent-sdk.md), the [OpenAI Agents SDK](../../../../kb/projects/openai-agents-sdk.md), [mini-swe-agent](../../../../kb/projects/mini-swe-agent.md) and [Instinct](../../../../kb/projects/instinct.md). Nothing was run and no model was called. **All line counts for things of ours are estimates.** What another session has seen by running it is marked "seen".

## In short

1. **The reading favours shape 4: a small lead of our own, built on Pydantic's harness and shown by Pax, that only starts and reads real agents in panes.** About 300 lines of Python that we own, on an OpenAI-compatible endpoint, with the coding done by Claude Code and Codex on their own accounts.
2. **Shape 3 and shape 4 are the same program there.** The lead becomes an agent that also edits files by adding one capability. So shape 4 is the small first step into shape 3 and shuts no door.
3. **Shape 2 can do much more than we thought,** since a plugin may now run code inside Claude Code. It is the one to beat. What it cannot give is another model, a small standing cost that is certain, and a program that does not change under us.
4. **What decides is not known yet:** whether a model on that endpoint leads well enough. That is the first thing for the spikes.

This departs from round 1, which called it an ordinary session with a fixed place. The reading supports a program of its own, as long as it is not a coding harness.

## Is a meta-harness a harness at all?

There are two things with this name, and they differ in size by where the thinking is.

| | A runner | A lead |
|---|---|---|
| Decides by | Code and a file that a person wrote | A model, in a talk with the owner |
| Examples | Our earlier harness; Symphony by OpenAI, "a scheduler/runner and tracker reader" | Gas Town's Mayor, the lead of Claude Code's teams, Pax's orchestrator |
| Is it a harness? | No. It is a program around harnesses | **Yes, a small one.** It has a loop, tools and a context to look after |

**Shape 4 is a lead.** Honestly said: it is a script with a model call in a loop, and what makes it a harness are the three things a script does not have: a talk that goes on, a context that fills up, and a place on the screen. A coding harness is large for other reasons: editing files, holding commands in a sandbox, permissions, and many models. The lead needs none of the first three.

**What this means for upkeep.** The loop hardly changes. What changes is how it reaches its workers. For everyone else that is the part that broke (below), because they drive each agent through its screen, its events or its protocol. ph has that part already, tested, for three agents.

## Prior art for a lead that only delegates

| | What it is | Where it broke, or what it teaches |
|---|---|---|
| [Gas Town's Mayor](../../../../kb/projects/gas-town.md) | A Claude Code session with a role; workers in tmux | Its instructions fitted one model and broke with the next. Watchers that woke for nothing |
| [Claude Code's teams](https://code.claude.com/docs/en/agent-teams) | A lead and members, Claude only, experimental | 13% of the input went into answering "idle". Members stop when the lead is resumed. Task lists lag |
| [Orchestrator.inc](https://github.com/OrchestratorInc/agent-orchestrator) (`4a58b18c0`) | A desktop app: a main agent per project starts workers, each an agent CLI in a worktree. **The closest to shape 4 as a product** | See below |
| [Pax's orchestrator](https://github.com/pydantic/pydantic-ai/blob/main/src/pydantic_ai_pax/PLUGINS.md#orchestrator-an-agent-that-runs-workspaces) | A lead with twelve tools, no shell and no files. **The closest to shape 4 as a design.** Drives sessions of Pax only | Days old, no reports yet. It may approve nothing for a worker |
| [Symphony](https://github.com/openai/symphony) | A runner: one Codex per ticket | No lead at all. Last release 2026-09-15 |
| [One person's pattern](https://brtkwr.com/posts/2026-12-11-the-orchestrator-pattern-i-use-for-coding-agents/) (2026-12-11) | Claude Code sessions in tabs; "you never do the work yourself: you coordinate, track and verify" | Passing workers' questions through the lead was given up: he answers in the worker's tab. A median of 9 direct workers where 6 were meant. What was agreed got lost at a compaction unless written down |

**What broke at Orchestrator.inc,** from its issues:

- **Waking the lead by events was built twice and taken out twice,** because it caused double turns ([#4951](https://github.com/OrchestratorInc/agent-orchestrator/issues/4951)). Without it the lead sat idle until a person typed. Its answer now: workers report, and the lead can set itself a reminder.
- **One report was delivered up to 51 times,** each time a turn of the lead ([#6931](https://github.com/OrchestratorInc/agent-orchestrator/issues/6931), [#7606](https://github.com/OrchestratorInc/agent-orchestrator/issues/7606)).
- **At first the lead could not read what a worker had said,** and asked the confused worker about its own state ([#5597](https://github.com/OrchestratorInc/agent-orchestrator/issues/5597)).
- **After a restart the lead was gone** and could not be started again ([#4700](https://github.com/OrchestratorInc/agent-orchestrator/issues/4700), [#6695](https://github.com/OrchestratorInc/agent-orchestrator/issues/6695)). It died with 40 workers and no limit ([#3921](https://github.com/OrchestratorInc/agent-orchestrator/issues/3921)). It deleted its own worktree while tidying up ([#5598](https://github.com/OrchestratorInc/agent-orchestrator/issues/5598)).
- It is a warning on size: about 100 MB of Go and TypeScript by now. That is the app around the lead, for 45 agents, and not the lead.

**What delegating costs.** [One author](https://madewithlove.com/blog/claude-up-front-codex-in-the-back/) (2026-06-19) measured 5,000 to 7,000 tokens of Claude for each round trip to Codex, more than the whole work when the task was one line. [Another](https://www.xda-developers.com/claude-orchestrating-codex-agents/) (2026-07-29) got 9 of 10 bugs solved with a lead against 8 of 10 alone, and the lead used over 9 million tokens to the worker's 1.2 million; the solo runs had a time limit and the other had none. So a lead that thinks too much costs more than the work. A lead has to be cheap, or say "do it yourself in this pane".

## The comparison

**Common to all shapes, and in ph:** one command that prints the live picture, and a pane with a fixed place that comes back after a restart. About 300 to 500 lines of Rust. It is left out of the table.

| | 2. Configured Claude Code | 3a. Ours on Pydantic's harness, with files and shell | 3b. Ours on the Claude Agent SDK | 3c. Ours on the earlier attempt | **4. A lead that only delegates**, on Pydantic's harness |
|---|---|---|---|---|---|
| **What he would see** | Claude Code as he knows it, in the first tab. With a mod also a pane that shows who waits | Pax: a line to type in, streaming, a status row. Its own look, in themes of its choosing | What we draw | What we draw. The live line and the colours exist | As 3a, with fewer things in it. The work itself is in other panes, where he can step in |
| **Code we would own** | 150 to 500 lines: setup in ph 100 to 150, plugin files 60, a mod if wanted 150 to 300 in JavaScript. And a page of instructions | 300 to 400: ph's commands as tools 120 to 180, the agent 60, live picture and waking 80, starting 30 | 950 to 1,500: tools 120, the session 100, **the interface 600 to 1,200**, questions and approvals 100, state for ph 30 | 1,100 to 1,500 new: loop 200, model 150 to 190, tools 120, compaction 90, interface 500 to 900. Of the 2,699 there about 900 stay | **250 to 350**: tools 120 to 180, the agent 50, live picture and waking 60 to 80, starting 30. Without any library about 800 to 1,000 |
| **We build what the existing harness gives for nothing** | Nothing | Little: his skills and rules load in both. His hooks, plugins and Remote Control do not | The whole face | Everything but the process handling | Nothing it needs |
| **What we could do that the existing one cannot** | - | Any model, any provider; a start as small as we write it; we decide what stays at a compaction and test it | A face of our own on Claude's loop | All of it | As 3a. And the lead's cost is separate from the work's |
| **Who pays for the model** | His subscription | The endpoint by token. ChatGPT or Copilot by login. Claude's subscription only through Claude Code as a second program | His subscription for his own use, by the wording of the pages; an API key for certain. The endpoint only if it speaks Anthropic's format | The endpoint | **The lead: the endpoint. The work: the subscriptions of the agents in the panes** |
| **Standing cost of a turn** | Seen for `claude -p` with an empty home: 119,918 bytes with 12 tools before the first word; 4,310 under `--bare`, which cannot be used here. Between the two: unknown | Our instructions and tools, plus those for files and shell. Not measured | Short prompt, chosen tools. Not measured | What we write | **What we write: a page and about twelve tools.** An estimate of 6 to 10 KB |
| **In ph** | All there: state, session, resume, find | State by OSC 7501 out of the box. Session, logo and finding are missing, 50 to 100 lines | We report the state | State is there | As 3a |
| **The risk** | It changes monthly, and once without a new version. Mods are weeks old, and an administrator can switch them off | Harness 1.0 is three days old, two releases a week. Python and its packages come beside a Rust program. The more it does, the more it is compared with Claude Code | The worst of both: a closed program below, an interface of ours above | Everything is ours, for ever | A weak lead. The same library, but a small part of it: a change of library costs days and not weeks |

**On size.** Two real numbers show the range. A complete coding agent on Pydantic's harness is 25 lines, since `Coder()` is ready-made. Code Puppy, a coding agent on Pax with a character of its own, is 6,837. Ours would sit near the lower end as long as nobody asks it to be a product.

### The libraries, for a lead only

| | Needed of it | Any OpenAI-compatible endpoint with a token? | Lost there |
|---|---|---|---|
| **Pydantic's harness** | Loop, typed functions, one compaction, `SpendLimits`, a notes file, Pax. About 6 of its 100 capabilities | **Yes,** with a provider of its own for LiteLLM too | Compaction by the provider (the building blocks do it instead). Caching for Claude models must be asked for and may not get through. Thinking may need a setting by hand. Some models refuse tools over Chat Completions while they reason |
| **Claude Agent SDK** | A session, functions as tools, `canUseTool`. With all built-in tools off, most of it lies idle | **No.** Only a gateway that speaks Anthropic's Messages format | With such a gateway: features whose headers it drops, a longer cache unless asked for, the right price |
| **OpenAI Agents SDK** | Loop, functions, SQLite session | **Yes** | Compaction, hosted tools, lasting reasoning. Tracing to OpenAI must be switched off |
| **None** | - | A request over HTTP | Nothing hidden, and each model's small differences are ours to find |

Streaming and tool calls work over Chat Completions in the first and third by their pages. **What the endpoint itself passes on, caching first of all, nobody has looked at.** It decides the cost of a long talk.

### Why workers in panes and not as child processes

Seen: `claude -p` cannot say that it waits for him. What is not allowed is refused at once, and a question is only its last text. The SDK's `canUseTool` and Codex's app server do pass a question on, by their documentation, so it is possible. But then each agent needs its own code, and he cannot step in. **In a pane ph has all of it:** the state from the agent itself, `ph wait` for several at once for no tokens, `ph read`, his own keys when he wants to take over, and a resume. Orchestrator.inc had to build each of these.

## What round 1's failures mean for each

| | 2. Configured | 3. Our own | 4. A lead |
|---|---|---|---|
| **Woken for nothing.** The price is the whole talk, read again | A hook or a mod decides. Its own notices, `/loop` and messages from other sessions still wake it | Only our code wakes it | The same, **and it is the greatest danger here:** a lead is made of notices. The rule: `ph wait` inside a turn, and otherwise a notice waits for his next word. Nothing else starts a turn |
| **Memory that trusts itself** | Auto memory writes by itself. He can read it | We choose. Pydantic's gives notes to the model as data and not as orders | A notes file that it writes and he reads. Rules only by his yes |
| **Lost in silence** | It cannot say whether it was loaded | We check and say it | The same, and a worker that ends badly shows in ph |
| **Cannot see its workers** | Through ph, as well as any | Through ph | Through ph, and it is all it does. Results are cut to a length, with a way to read more |
| **Fitted to one model** | Follows Claude's changes | Ours to check when the model changes | The same: short instructions, and a small set of tasks to run after each change |

## What the spikes should show

They stay as planned, with these changes. One more fits in front and is cheap.

0. **What the endpoint passes on.** One long prompt sent twice: does the second say that it read from the cache? One tool call, one stream, and whether `/v1/messages` answers. Four requests. It says what shape 4 costs and whether 3b is possible at all.
1. **Shape 2 as strong as it can be:** `--tools`, `--system-prompt-file`, a `SessionStart` hook with the live picture, and one small mod that draws who waits. **Measure the bytes of the first request** against the 119,918, with a recorder and a scripted model. Then compact, and see what it still knows. Without the mod the spike would compare against last year's Claude Code.
2. **Shape 4 before shape 3a.** Twelve tools on Pydantic's harness, opened with `pax --agent`, in a pane of a ph of its own. Three things to see: does its state arrive by OSC 7501, does ph bring it back by `--session-id` and `--resume`, and does it lead: three tasks to stand-ins, one of which asks a question and one of which fails. **It fails the spike** if it reports a success that did not happen, or asks a worker what `ph read` would have told it.
3. **Shape 3a as an addition to 2, not as a program of its own:** add files and shell, and count what changes in lines, bytes and behaviour. An hour.
4. **Shape 3b only if** spike 0 finds the Messages format, or he wants the subscription in a face of our own. Else leave it out: the reading is clear that it costs the most and gives the least.
5. **The drawings.** The one that matters: the lead in the first tab, three workers in others, one of them blocked. Where does he answer? The pattern above says: in the worker.
6. **The live picture,** common to all, first of all to be written. Its size in bytes is part of the result.

## The verdict

**Shape 4, on Pydantic's harness, with Pax as its face, as the thing to try first. Shape 2 built as well as it can be beside it, as the measure.**

The reasons, in order. Of the products of round 1, those that say anything on it (Claude Code's Projects, Gas Town, Grok Bot, Codex's advice) say that the main session coordinates and does not do the work, so it needs nothing of a coding harness. The people who make Pax gave their own orchestrator twelve tools and no shell. What breaks in such leads is reaching and watching the workers, and that is what ph is good at. It is the smallest program that is ours, on a model he allowed, and the work stays with the best agents he has. It is also a new kind of thing for him, and not one more Claude Code.

**What would have to be true for the others:**

- **Shape 2:** a model on the endpoint leads clearly worse than Claude does, or he wants to do small work in the same session, with his own skills, hooks and phone. Then it is the better one today, and the mod is where ph's hand goes in.
- **Shape 3 in full:** the lead turns out to need files and a shell of its own in most talks. Then it grows out of shape 4 by one capability. On the Claude Agent SDK only if the subscription must pay and Claude Code's own face is not wanted.
- **Shape 1:** the spikes show that he talks to it a few times a day about things that `ph ls` answers. Then a folder and a hook are enough.

**What speaks against this verdict.** Harness 1.0 and Pax 1.0 are three days old. The favourite's strongest point, that it is small, is an estimate. Nobody has seen the lead lead. And a page of ours is only cheap if the cache works on the endpoint.

## Questions for the owner

1. **Is it enough that the session only leads,** and that even a small change goes to an agent in a pane? *Default: yes, with "open it for me here" as the answer to small things.*
2. **May the lead run on that endpoint every day,** and not only in a spike? It sees the titles, questions and last lines of all panes. *Default: yes for the spike with stand-ins only; for daily use he says so.*
3. **Python beside ph?** Pax and the harness come with some 25 packages, installed apart from ph by `uv`. *Default: yes for the spikes. If it stays, decide again: about 800 to 1,000 lines without a library is the other way.*
4. **Who answers a worker's question?** *Default: he does, in the worker's pane. The lead says who asks, and may answer only what he has already decided. It never gives a permission.*
5. **May anything wake it?** *Default: no. It waits for work it started within its turn. Everything else waits for his next word or is an automation.*

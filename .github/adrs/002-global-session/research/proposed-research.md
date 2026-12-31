# Proposed research: one session that runs phactory

Status: approved by the owner on 2026-12-25 ("yes sounds good"), with two additions, marked below. Round 1 is running.

## The question

The owner (2026-12-25): "make the phactory icon on the top left always present ... but now there's a new catch, i want to make it actually a global session. I want a session where i am able to orchestrate phactory ... the whole phactory from there all the time. Which means that i'd like to inject more context about phactory that i would to other sessions that only have access to that skill ... there could be some learnings from hermes and others. Because this is where we can tap into other capabilities."

So: the φ at the left of the tab row opens one agent session that is always there. From it he steers everything in ph: tabs, panes, agents, automations. It knows more about ph than an ordinary session, which has only the generated skill.

What we have to find out is what that session is, what it knows, what it may do, and what is worth taking from tools that already have something like it.

## What exists already

- Every action in ph is a command with `--json`: open, split, send, wait for several panes, focus, move, arrange, close, look, automations. An agent in any pane can already steer the rest with them.
- `ph setup --agents` puts one paragraph into the agents' own instruction files, and `skills/ph/SKILL.md` is generated from the command table. That is all an ordinary session knows.
- ph knows each pane's agent, state, session, project and who opened it; an index of past sessions; a ledger of automation runs; a log of what happened (`~/.ph/log.jsonl`).
- The quick prompt starts an agent in a popup; a popup can become a pane. Automations start agents by a clock.
- An orchestrator run by hand: a Claude Code session that opens other agents in tabs of their own. This is the thing to make first-class.

## What we do not know

1. **What it is.** A pane like any other with a fixed place, a popup that comes and goes, or something of ph's own. Which harness runs in it (his Claude Code, as today), and whether ph should care.
2. **What "more context" means in practice.** Standing instructions, a live picture of what is running, memory of what he decided before, the record of past runs. Which of these help, and which only fill the context window.
3. **What it may do that others may not.** Is the difference only knowledge, or also reach.
4. **What stays when it restarts.** One session that lives for weeks will be compacted many times. What must survive that.
5. **How he talks to it without going to it.** A key from anywhere, a line typed in the palette, a notification answered.
6. **What it costs.** A session that is always there and reads a live picture of everything may spend a great deal.

## Desk research

Read how each of these does its one "main" session, and write a page per tool in `kb/projects/` with what it gives up. Sources are the tools' own documentation and source; a blocked page goes through the browser skill, never skipped.

- **Hermes agent** (the owner named it): its memory that persists across sessions, the skills it writes for itself, its scheduled jobs, how it is reached from outside the terminal.
- **OpenClaw** and tools of its kind: one long-lived agent with a gateway, standing files for identity and memory, a heartbeat.
- **Claude Code itself**: what it already offers a long-lived session (memory files, skills, hooks, subagents, scheduled prompts, messages between sessions, remote control), so that we use it and build nothing twice.
- **The agent managers already in `kb/`** (cmux, herdr, tuios) and the GitHub Copilot app: whether any has a session above the others, and what it shows there.
- **Orchestrators for coding agents** (Claude Code's agent teams, Codex's cloud tasks, and one or two open ones such as Gas Town): how a lead session keeps track of workers, and where that broke for the people who wrote about it.
- **Our own evidence**: what an orchestrator is actually asked to do, how often, and where it loses track.

## Added by the owner on approval

"i would also link it to knowledgebase, do research on muse, and instinct and grok and all these like openclaw that build knowledge as they build and profile and etc."

- **The knowledge base.** The session reads and keeps a knowledge base, and the research asks what that should be: ph's own `kb/`, another wiki, or notes the session writes for itself. How it is linked to the session is part of every tool's page.
- **Tools that build knowledge as they work.** Besides Hermes and OpenClaw: Muse, Instinct and Grok, as he named them, and any other that keeps a profile of its user and a memory that grows by itself. For each: what it writes down without being asked, in what form, how it finds it again, how it forgets or corrects, and what the user can see and edit. The first task of the desk research is to say exactly which products these names are, since each is used by more than one.

## Spikes

Each tests one thing with the least code, in the staging copy or a sandbox, never in his real session.

1. **The session as a pane with a fixed place.** The φ and one key go to a pane that is always first and cannot be closed by accident; it restarts by resuming its session. Hypothesis: nothing new is needed in ph beyond a pane that is marked as this one.
2. **A live picture on demand, not pushed.** One command, `ph status --for-agent` or the like, that prints in a page what he would otherwise ask ten commands for: who waits, who works on what, what finished since last time, automations due. Hypothesis: the session needs a good question to ask, not a stream.
3. **Standing context in files it owns.** A folder (`~/.ph/home/`) that is the session's working directory, with its instructions, a notes file it keeps, and the fuller reference to ph. Hypothesis: the harness's own memory and skills carry this, and ph only provides the folder and the first files.
4. **What survives a compaction.** Run a long scripted day, compact, and ask it what is running and what he decided in the morning. Hypothesis: the live picture from spike 2 plus its notes file is enough; measure what is lost.
5. **Talking to it from anywhere.** A key that opens a one-line box whose text goes to the global session, with its answer as a notification or a popup. Hypothesis: this is the quick prompt pointed at one session.
6. **Cost of a day.** Tokens for a day of use at a real pace, with and without the live picture read at every turn.

## What this round should end with

A findings note that says, for each unknown above, what held and what did not, and one recommendation small enough to build in one piece. Then the ADRs: one is the aim.

## Not in this round

Permissions, several global sessions, a session on another machine, and anything that makes ph call a model itself. ph is a runner; the session is an agent in a harness, as every other.

## Open for the owner before we start

- Is the session Claude Code, as the factory session is today, or should the choice of harness stay open?
- Does it live in `~` or in a folder of its own?
- Which of the tools above do you most want looked at, and is there one missing?

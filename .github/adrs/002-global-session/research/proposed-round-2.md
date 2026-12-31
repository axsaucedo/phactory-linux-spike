# Round 2: what the global session runs on

Status: started on the owner's word, 2026-12-25. He read the findings of the desk research and did not accept one of them.

## What he said

"ok global session makes sense. i am still not convinced that not a new kind of thing. I would say at least it should be a highly configured version of an existing harness. or if not our own. I would like to have a few spikes to see what it could look like if we built our own harness. I just saw that pydantic released their own harness, have a look at that. instinct i meant the assistant obviously ... i want to still continue exploring. we also had another project from the master sessions where we tried to build a harness but that was pretty shallow."

So the first round's "an ordinary session with a fixed place" is not decided. Four shapes stay open (the fourth is below), and this round is to see each one, not to argue for one:

1. **An ordinary session with a fixed place.** What the desk research found in seven products.
2. **A highly configured version of an existing harness.** Claude Code (or another) with its own folder, instructions, skills, hooks, memory, tools for ph and a way to be reached from anywhere: set up by ph, not by hand.
3. **Our own harness.** A program of ours that runs the model loop itself, with ph's state and commands as its own tools, its own memory and its own way of showing itself in ph.

4. **A meta-harness that calls other harnesses.** Added by the owner the same day: "it may be that having a metaharness that just calls sub harnesses may be ok enough. This is where we can explore and do spikes. to explore what is possible." A small loop of our own that thinks and decides, and does its work by starting Claude Code, Codex or Copilot in panes through ph and reading what they did. It owns the orchestration and the knowledge; it never edits a file itself, so it needs none of what a coding harness is made of.

The model for our own code: an OpenAI-compatible endpoint. No key is written to a file.

The same question is explored a second time ("it may be a diff version"): what is found there goes into the findings note beside ours, and differences are named, not merged away.

## A requirement from the first day of running it by hand: the orchestrator acts for him

The orchestrator directs other sessions, and each stops and asks for the owner's approval in its own pane. His words: "this is not great, i would need as part of the harness research that we dont have this problem of having to manually go to the sessions and say yes, and instead being able to have the orchestrator session act on my behalf fully."

So the global session is not only a place to see and steer: it holds his authority, within limits he sets once. The research has to answer:

- **What he grants, and how he says it once.** A standing mandate: what the orchestrator may approve for the sessions it runs (start a spike with a scripted model, download a named list under some size, run tools in a sandbox) and what always comes back to him (spending on a subscription or a paid endpoint above a cap, anything outside a sandbox, anything that publishes or sends, his own settings). In one place he can read and change.
- **How a session knows an approval is real.** A session that takes "yes" from the orchestrator must be sure it comes from the orchestrator and is inside the mandate. What the harnesses offer for this (permission modes and rules, hooks that answer a permission, a named approver, messages between sessions with a sender) and what ph would have to carry.
- **What he sees afterwards.** Every approval given in his name in one ledger, with what was asked, by whom, under which line of the mandate, so that acting for him never means hiding from him.
- **One question, once.** What is outside the mandate is collected by the orchestrator and put to him in one place, with the answer carried back to every session that waits, in place of each session stopping in its own tab.

This belongs to every shape. It is also the part most likely to go wrong: the meta-harness spike already answered a sub-agent's question for him once, by quoting something he had said about another job.

## Corrections to round 1

- **Instinct is the assistant at instinct.com**, not the learning skill for Claude Code. Its page is to be written again for the right product. The page on the skill stays as a record of a memory that trusted itself and went wrong.
- **Muse is Meta's assistant**, as studied.

## Reading

- **Pydantic's harness** (`pydantic-ai-harness`), which he named: what it is, what it gives over a plain agent loop (skills loaded when needed, tools, any model endpoint, sessions, memory, running by a clock), how large a useful agent built on it is, and what it leaves to us.
- **The other ways to build our own:** the Claude Agent SDK (Claude Code's loop as a library), OpenAI's Agents SDK, and one or two small open harnesses, compared on the same points, so that "our own" is not judged on one option.
- **Our earlier attempt,** which he calls shallow: what it built, where it stopped and why, so that we do not repeat it.
- **Instinct, the assistant**, on the eight questions of round 1.
- **What "highly configured" can reach:** everything a harness lets ph set from outside without forking it, for Claude Code first: the folder, instruction and memory files, skills, hooks at session start and after compaction, subagents, MCP servers or plain commands as tools, the status line, permissions, output styles, scheduled prompts, messages between sessions, remote control. This is the ceiling of shape 2, and it decides whether shape 3 is needed.

## Spikes

Each is the least code that shows the thing, in a sandbox and the staging copy, never in his real session. Our own loops use the endpoint he allowed, with a small model and a cap on calls for each spike; the agents they start in panes are stand-ins, never a real agent CLI.

1. **Shape 2, the configured session.** `ph home` (or the φ) opens Claude Code in `~/.ph/home` with files ph writes: instructions, a skill with the whole of ph, a hook that prints the live picture at start and after compaction, notes it keeps. Show what he sees and what the session knows at its first turn and after a compaction.
2. **Shape 3 on Pydantic's harness.** The smallest agent of our own: ph's commands as typed tools, the live picture as its context, its own notes file, started by ph in a pane and reachable by one key. Count the lines, and list what we would have to build that Claude Code gives for nothing (editing files, permissions, compaction, subagents, the terminal interface itself).
3. **Shape 3 on the Claude Agent SDK**, the same agent, for the same count.
4. **What it looks like in ph.** The same day of use drawn for the three shapes: where the session sits, how it shows what it is doing, how he talks to it from another pane, what a restart brings back. As a page of mockups in ph's register.
5. **Shape 4, the meta-harness.** A loop of ours on that endpoint whose only tools are ph's commands: it reads the live picture, starts sub-agents in panes with a task each, waits for them, reads their results and reports. Run a small scripted day through it. Count the lines, and say what it cannot do without a coding harness under it.
6. **The live picture**, common to all three: one command that prints who waits, who works on what, what finished and what is due.

## What this round ends with

A findings note with the three shapes side by side: what he would see, the lines of code we would own, what each can and cannot do, what each costs to run, and a recommendation. Then the questions that are his.

## Defaults that stand

A folder of its own, it writes its own notes and proposes the rest, ph's kb and another wiki, and it does not act unasked.

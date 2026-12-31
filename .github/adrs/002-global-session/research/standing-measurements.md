# What a configured session costs to keep: measurements from the legacy session

Measured on 2026-12-25 with Claude Code 2.1.358, Codex 0.180.0, claude-agent-sdk 0.2.205. Behaviour was seen with a scripted model, tokens with real calls.

## The numbers

| Question | Result |
|---|---|
| First turn, empty folder | `claude -p` 18,540 tokens, Agent SDK 15,438, `codex exec` 17,371 (with an instruction file and skills) |
| First turn, a 27.9 KB instruction file and 20 skills | 28,147, 25,015 and 24,551. So the standing context costs about 7,000 to 10,000 tokens |
| A second turn in Claude Code | All but about 80 tokens come from the cache |
| After compaction, Claude Code | The root CLAUDE.md, MEMORY.md and the output of a SessionStart hook come back. A used skill's body and a subfolder's CLAUDE.md only if the process lives on. What he said is only in the summary |
| Resume after `kill -9`, to the first request | Claude Code 0.23 s, Codex 0.30 s. Only the running command's result is lost, and the model is told |
| An idle hour | 0 requests for both. Claude Code wakes by itself when its own background command ends, and that is one full turn |
| A permission answered from outside | Works in 3 ways: the SDK's `can_use_tool`, `claude -p --permission-prompt-tool stdio`, Codex app-server. Held for 300 s with nothing asked of the model. If the parent goes away the command never runs |
| A question in plain words | A result like any other. There is no line for it |

## What it means for the four shapes

- **Shape 2, a configured Claude Code session, is cheap to keep.** Idle costs nothing, the standing context is cached, a crash costs a quarter of a second, and the context that matters survives compaction if it sits in the root CLAUDE.md, MEMORY.md or a SessionStart hook. Context for the global session goes in those 3 places and not in a skill's body.
- **Acting for him has a mechanism.** A host can hold a worker's permission question and answer it, with no model call while it waits. That is the "how it answers" the meta-harness session left open, for workers the orchestrator starts itself. It does not reach a session he started by hand in a pane.
- **"Needs you" cannot be read off the stream.** A question in prose ends a turn exactly as "done" does. This is the same gap card 76 and round 3 of 003 name, now measured: the session has to say it, or a model has to read the last message.

## Not measured

Subagents, a status line, remote control, whether a model follows what comes back after compaction, and a "no" through plain `claude -p`. The Claude numbers are without his own settings, skills and MCP servers.

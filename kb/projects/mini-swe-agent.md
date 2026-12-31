# mini-swe-agent

Last read: 2026-12-25, the source at `eea7bc9f9` (3.1.0, 2026-12-18). Not run. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are).

**Why this one:** it is the reference for "the least code that is a real coding agent". Its makers, the group behind SWE-bench, wrote it to ask how little is enough, and they publish its results. Pi (`earendil-works/pi`) was small by design too, but its repository is now a toolkit of a dozen packages. Microsoft's FreeHand has a prompt of 200 words and one tool, and about 1.4 MB of Python around them.

Source: https://github.com/SWE-agent/mini-swe-agent, MIT.

## What it is made of `[src]`

| File | Lines | Does |
|---|---|---|
| `agents/default.py` | 196 | The loop: ask the model, run what it says, append, stop at a limit of steps, money or time |
| `agents/interactive.py` | 209 | The same with a person at the terminal who confirms |
| `environments/local.py` | 92 | Runs a command |
| `models/litellm_model.py` | 189 | Asks the model |
| `context/compact.py` | 88 | Shortens the history |
| **Together** | **774** | |

- **One tool, the shell.** Each command is a process of its own. No file tools, no permissions but a question, no subagents, no skills, no MCP, no memory. `[src]`
- **The history only grows,** and is saved whole after each step. `[src]`
- Its README claims over 74% on SWE-bench Verified. `[docs]`
- **Models:** through LiteLLM, so any OpenAI-compatible endpoint. `[src]`

## Where the size of other harnesses comes from

Not from the loop. An earlier count of ours found the leading open harness at 2.5 million lines of Rust. What fills them is holding commands in a sandbox, signing in, interfaces, sessions, and talking to other programs.

## For ph

A lead that only delegates needs less than this: its tools are ph's commands, so it needs no shell. **What this shows is that the loop is a few hundred lines and is never the reason to take a library.** The reasons are the interface, compaction, and models that differ in small ways. **Take:** a limit on steps, money and time in the loop itself, counted also when an answer could not be read.

# Past sessions

What agents keep of a session, and what it takes to find and resume one. Last read: 2026-12-22, transcripts written by Claude Code up to 2.1.355 and Codex up to 0.177.

## Where they are

- **Claude Code:** `<CLAUDE_CONFIG_DIR or ~/.claude>/projects/<folder>/<id>.jsonl`. `<folder>` is the working folder with everything but letters and digits replaced by `-`. Subagents are in `<id>/subagents/` beside it. `sessions/<pid>.json` names the session of each running process; one that was killed leaves its file behind. `[run]`
- **Codex:** `<CODEX_HOME or ~/.codex>/sessions/YYYY/MM/DD/rollout-<time>-<id>.jsonl`. Names the owner gave are in `session_index.jsonl`. A table of threads is in a SQLite file whose name and columns change between versions. `[run]`

- **Copilot:** `<COPILOT_HOME or ~/.copilot>/session-state/<id>/`, with `events.jsonl` after the first prompt and an `inuse.<pid>.lock` while a process has it open. Read in 1.0.130. `--resume=<id>` needs that `events.jsonl` (else "No session, task, or name matched"); `--session-id=<id>` resumes if it is there and begins a session with that id if not. `[run]`

- **A name given with `/rename`:** Claude Code has it in `sessions/<pid>.json` (`name`, with `nameSource` `user`) and as `custom-title` in the transcript, Codex as a line in `session_index.jsonl`, Copilot in the session's `workspace.yaml` (`name`, with `user_named: true`). All three write it at once. `[run]`

Neither format is documented for others to read, so skip every line that does not parse. `[study]`

## What is in a transcript

- **Files only grow,** so an index can go on reading where it stopped. The last line may be half written. `[run]`
- **Most of it is not the conversation.** Most of the bytes are what tools printed. A plain search over the files matches that, not what was meant. `[run]`
- **Not every user message was typed.** Claude Code: leave out those with `isMeta`, `isSidechain`, `isCompactSummary` or `toolUseResult`, and texts wrapped in a tag, such as `<task-notification>`. A slash command is `<command-name>` and `<command-args>`. What was typed while the agent worked is not a user message but an `attachment` of type `queued_command` with `commandMode` `prompt`. Codex puts `# AGENTS.md`, `<environment_context>` and similar in user messages. `[run]`
- **Who started it:** `entrypoint` is `cli` for a person and `sdk-cli` or `sdk-ts` for a script; Codex has `source`, `cli` or `vscode` against `exec` or an object for a subagent. `[run]`
- **A profile is not recorded.** Nothing in a transcript says with which settings the agent was started, unless each profile has a folder of its own. `[run]`
- **One id can have several files,** left by a move or a copy. Key by path, and show the one that went on last. `[run]`

## Resuming

- **Nothing said, nothing kept:** the transcript is made with the first prompt. Before that `claude --resume <id>` says "No conversation found with session ID" and ends with 1, though `sessions/<pid>.json` has the id, and `codex resume <id>` says "No saved session found with ID". Claude Code takes the same id again with `--session-id`. `[run]`
- `claude --resume <id>` works from any folder. `codex resume <id>` too, but it goes on in the old folder, even if that is gone, unless told `-C <folder>`. `[study]`
- **A folder that moved:** both resume by id from the new folder and work there. Claude Code goes on writing the transcript under the old folder's name. A running one keeps the old path in its head: if that is gone its commands fail, and if it is a link, it asks before it writes, because the link leads outside its folder. `[run]`
- **Trust:** Claude Code asks once per folder, with "No, exit" selected; a folder below a trusted one is trusted, and inside a repository the repository counts. A prompt given as an argument is kept while it asks. Codex did not ask in a folder outside a repository. `[run]`
- **A prompt as an argument** (`claude "..."`, `codex "..."`) starts the normal window with it. A single word can be a subcommand; a blank in front prevents that. `[run]`
- Two processes on one transcript lose messages. `[study]`

- **To take a session out of an agent's list,** move its transcript away and put it back later under the same path. Each also has files it shares between sessions, with lines about this one: a SQLite file for Codex and Copilot, `history.jsonl` for Claude Code. We leave those alone. Codex 0.177.3 does not list a session whose rollout is gone, and both Claude Code 2.1.357 and Codex resume by id once the file is back. `[run]`

## What phactory does

`src/index.rs` and [adrs/agents.md](../../adrs/agents.md): one plain file of lines, updated from where each transcript was last read, searched whole.

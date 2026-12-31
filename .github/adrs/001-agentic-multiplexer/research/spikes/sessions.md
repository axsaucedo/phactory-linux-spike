# Spike: finding, pruning and promoting agent sessions

**Summary.** All three hypotheses held, with two caveats worth designing around.

- **Finding (H1) held.** A large store of transcripts of Claude Code, Codex and Copilot fits in one SQLite file with FTS5 full-text search. A refresh after one session changed takes under 1 s, and a search answers in a median of 5 ms (max 16 ms). Plain ripgrep over the raw files takes a median of 6 s per search and matches mostly tool output noise.
- **The harnesses already store most of what a record needs.** Claude Code writes its own title (`ai-title`, `custom-title`), the last prompt, PR links and the git branch into the transcript; Codex keeps a full `threads` table in `~/.codex/state_5.sqlite`; Copilot keeps a `workspace.yaml` per session. No LLM is needed for a good record.
- **Freshness is a non-problem.** Checking the time and size of all files takes well under a second, so "rescan when the finder opens, and every minute in the daemon" is good enough. No file watcher is needed.
- **Pruning (H2) held, but for search more than for disk.** Headless runs with one prompt (`claude -p`, Agent SDK, `codex exec`) drown the sessions a person held. A readable rule finds them with few false positives. The simplest design hides them from search by default and deletes nothing.
- **Promoting (H3) held for both harnesses.** Claude Code has the primitive built in: `/cd <path>` in a live session moves its transcript to the new project's storage (measured). For a session that is not running, moving the `.jsonl` file into the new project's folder is enough. `claude --resume <id>` finds a session from any folder. Codex finds a session by id from anywhere, but resumes in the **old** folder unless given `-C <new folder>`, which also updates its stored folder.
- **Two traps for the multiplexer.** `/cd` typed while Claude is busy is queued as a chat message, not run as a command, so the tool must wait for idle. And moving a folder from under a live session breaks its shell until `/cd` runs (Claude falls back to an empty placeholder folder).

## What was run

Read-only on the stores of the three harnesses, except for the transcripts of five test sessions this spike created itself. The code is in `spikes/sessions/`: `sx.py` (index, search, stats, dry-run prune, about 400 lines of stdlib Python) and `bench.py` (the search benchmark). The index and the query list stay out of the repository.

```sh
python3 sx.py build                 # full or incremental build
python3 sx.py find tmux p:myproj since:30d
python3 sx.py stats
python3 sx.py prune throwaway 25    # dry run, prints a sample
python3 bench.py                    # FTS vs ripgrep on tmp/queries.txt
```

## Where sessions are stored

| Harness | Where |
|---|---|
| Claude Code | `~/.claude/projects/<encoded folder>/<id>.jsonl` |
| Claude subagents | `~/.claude/projects/<folder>/<id>/subagents/*.jsonl` |
| Codex | `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl` + `state_5.sqlite` |
| Copilot CLI | `~/.copilot/session-state/<id>/events.jsonl` + `workspace.yaml` |

Claude's transcript folder name is the working folder with every `/` and `.` replaced by `-`. Most of the bytes are not conversation: tool results, attachments and request bookkeeping. The prompt and reply text the index keeps is under 1% of the raw size.

### Fields available for a session record, without an LLM

| Field | Claude Code | Codex | Copilot |
|---|---|---|---|
| id | file name | `threads.id` | folder name |
| folder | `cwd` on each record (last one, or the one matching the storage folder) | `threads.cwd` | `workspace.yaml cwd` |
| git branch | `gitBranch` | `threads.git_branch` | `branch`, seldom |
| start, end | first and last `timestamp` | timestamps in the rollout | `created_at`, `updated_at` |
| prompts (turns) | user records that are not meta, tool results or command echoes | user `message` items, minus injected context | `user.message` events |
| first prompt | yes | yes, also `threads.first_user_message` | yes |
| title | `custom-title` (user's), `agent-name`, `ai-title` (generated) | `threads.name` (user's) or `threads.title` | `name` |
| last prompt | `last-prompt` record | last user message | last `user.message` |
| files touched | `Edit`/`Write` tool calls | not extracted (would need `apply_patch` parsing) | not extracted |
| PR opened | `pr-link` record | no | no |
| headless or child | `entrypoint` (`cli` vs `sdk-cli`), subagents in a side folder | `source` (`exec`, subagent JSON with parent id) | `client_name` (ambiguous) |
| resumed | not recorded directly; used "sittings" (gaps over 1 hour between messages) as a proxy | same proxy | same proxy |
| live now | `~/.claude/sessions/<pid>.json` with `sessionId`, `status` (`busy`/`idle`), `name`, and the tmux pane; check the pid is alive | not found in this spike | not checked |

Codex already maintains a session index of its own (`threads` table), so for Codex the spike reads that table read-only and only parses the rollout for text. Claude Code keeps no index; the transcript is the record.

## H1: finding

One SQLite file with two tables: `s`, one compact row per session (the fields above), and `f`, an FTS5 table over title, project folder, first prompt and the prompt-and-reply text, capped at 200 KB per session and leaving out tool results. The two share a rowid. Ranking is SQLite's built-in BM25 with title weighted 10, first prompt 5, folder 3 and body 1. Filters (`p:` project substring, `h:` harness, `since:` and `before:` in days) are plain SQL on `s`.

| Step (measured) | Result |
|---|---|
| Incremental refresh, nothing or one session changed | 0.4-0.9 s inside the script |
| 20 searches, warm | median 4.7 ms, max 16 ms |
| Same searches with the db pages evicted | median 29 ms, max 523 ms |
| ripgrep over the raw files, 16 word searches | median 6.1 s, max 11.6 s, and thousands of hits because tool output matches |

ripgrep stays useful as a fallback for an exact string the index did not keep. Tantivy was not tried: SQLite FTS5 is already well under any latency that matters, ships with every language, and keeps metadata and text in one file.

Freshness: a periodic scan stats every file and parses again only what changed. It catches everything, including sessions started outside the multiplexer. A file watcher would save next to nothing and has to handle the same edge cases. A hook at session end misses crashes and sessions without the hook. The scan wins.

## H2: pruning

| Rule | In words |
|---|---|
| empty | no real prompt was ever sent |
| throwaway | headless, a temp folder, a vanished folder or a child session; at most 2 prompts; one sitting; never named; no PR; no edits; older than 30 days |
| stale | older than 90 days; at most 3 prompts; one sitting; never named; no PR; no edits |

Dry runs only, nothing was deleted, and running sessions are always left out. "throwaway" caught almost only runs made by scripts and other agents. "stale" also catches Codex and Copilot sessions that did real work, because the spike does not detect file edits for those two harnesses.

Claude Code deletes transcripts older than `cleanupPeriodDays` in a silent background sweep after a session starts, default 30 days (read: https://code.claude.com/docs/en/settings-reference#cleanupperioddays). It goes by age only, so it deletes a named, valuable session as readily as noise. The index must treat a vanished transcript as removed; the rescan does this.

The cost of noise is in search, not on the disk. So the simplest design hides headless and child sessions from search by default (one flag to include them) and offers pruning as an explicit command with a dry run first.

## H3: promoting a throwaway session

Five test sessions (four Claude, one Codex), created by this spike in the worktree's `./tmp/h3`, each told a codeword on its first prompt. Continuity was checked by asking for the codeword after each step. Claude used `--model haiku`; all cheap one-line prompts.

### Claude Code (2.1.353), measured

| Test | Result |
|---|---|
| (a) Move the folder, then `claude -p --resume <id>` from the new folder | Works; codeword recalled. Transcript stays in the old encoded folder; new records carry the new `cwd`. |
| (b) Delete the folder, resume from an unrelated folder | Works; codeword recalled, `pwd` reports the new folder. |
| (c1) `/cd <new folder>` in a live interactive session (own tmux server) | Works. "Moved to ..." is printed, the transcript file moves to the new folder's encoded storage, a `{"type":"relocated","relocatedCwd": ...}` record is appended, the old storage folder is left empty. Codeword recalled; `pwd` is the new folder. |
| (c2) Session not running: move its `.jsonl` into the new folder's encoded storage, no edits to its content | Works: `claude -c` (continue the latest session in this folder) in the new folder picked it up and recalled the codeword. |
| (c3) Move the folder from under a live session, then `/cd` | `/cd` typed while the agent was busy was queued as a chat message, not run as a command. While the folder was missing, the session's shell fell back to a placeholder folder under the home directory. Sent again when idle, `/cd` worked and relocated the transcript. |

The docs agree (read: https://code.claude.com/docs/en/permissions, "Move the session to another directory"; https://code.claude.com/docs/en/sessions "where the session picker looks"): `/cd` relocates the session to the new folder's project storage, and since v2.1.223 `--resume <id>` searches beyond the current project.

**Recipe: promote a Claude session to project X.**
1. Live session: wait until it is idle (`status` in `~/.claude/sessions/<pid>.json`), move the throwaway folder's files to X if they matter, then type `/cd X`. One command, and Claude Code does the bookkeeping.
2. Not running: `mv ~/.claude/projects/<encoded old>/<id>.jsonl ~/.claude/projects/<encoded X>/` (and the `<id>/` side folder with subagents and tool results, if present; not tested). Then `claude --resume <id>` from X.
3. Or simply resume by id from X and run `/cd X`, which is recipe 1.

**What is lost.** Nothing in the conversation. Files the session wrote in the throwaway folder are lost unless moved too, since `/cd` moves the session, not the files. Absolute paths in the history still point at the old folder, so the agent may refer to files that are gone. The old folder's project settings, local MCP servers and `CLAUDE.md` stop applying and the new folder's take over (from the docs). If the throwaway folder was in `/private/tmp`, macOS may clear it, but the transcript lives in `~/.claude` and survives.

### Codex (0.177.3), measured

| Test | Result |
|---|---|
| `codex exec resume <id>` from a moved folder | Finds the session by id from anywhere (sessions are stored by date). But it resumes in the **old** folder: `workdir` in the output and the agent's own answer was the throwaway path, which no longer existed. |
| Same, with `-C <new folder>` | Works: `pwd` is the new folder, codeword recalled, and `threads.cwd` in `state_5.sqlite` is updated to the new folder, so the folder-filtered `codex resume` picker will list it there. |

**Recipe: promote a Codex session to project X.** Move the files, then `codex resume <id> -C X` (interactive) or `codex exec resume <id> -C X`. **What is lost:** the same file and path caveats as Claude. The trap is resuming without `-C`, which silently points the agent at a folder that may not exist.

### Did it hold

Yes. Both harnesses can promote a session with one command and no file surgery. The multiplexer's "keep this" action can be: name it (Claude `/rename` or a `custom-title`, Codex thread name), pick a project, move the files, then type `/cd X` into the idle Claude pane or relaunch Codex with `resume <id> -C X`.

## What this means for the design

- **The session record is cheap and the harnesses supply it.** Build the finder on one SQLite file with FTS5: one row per session (id, harness, project folder, branch, start, end, prompt count, title and whether the user gave it, first and last prompt, PRs, edited files, headless or child, parent, sittings) and the prompt and reply text. Read Codex's own `threads` table rather than re-deriving it. Do not use an LLM to summarise; the harness titles cover nearly all interactive sessions.
- **Freshness by rescan.** Stat all session files when the finder opens and once a minute; re-parse what changed. No watcher, no hooks needed for the index. Live status comes from `~/.claude/sessions/*.json` at query time.
- **Hide noise, do not delete it.** Default search to interactive, top-level sessions; one toggle shows headless and child runs. Offer pruning as an explicit command that shows a dry run first, with the "throwaway" rule as the default, and never runs automatically.
- **The project is where the transcript is filed.** Use the folder Claude files the session under (which `/cd` changes) as the session's project, not the first `cwd` seen; a session resumed casually from another folder should not change projects.
- **Promotion is `/cd` plus waiting for idle.** The multiplexer owns the pane, so it can wait for the session to be idle and type `/cd X`. For Codex it relaunches with `-C X`. Never move a folder from under a busy session.
- **Over-engineering to avoid.** A separate search engine (tantivy), a file watcher, embeddings or model-written summaries, a background pruning job. None is needed; the measured numbers leave two orders of magnitude of headroom.

## Not done / could not verify

- Files edited by Codex and Copilot sessions are not extracted, so the pruning rules are weaker for them. Copilot's `github/cli` entry point does not distinguish headless from interactive.
- "Resumed" is a proxy (gaps of more than an hour), not a recorded fact.
- The interactive `claude --resume` picker and `codex resume` picker were not driven; their folder filtering is read from the docs and help text, and inferred from `claude -c` and `threads.cwd`.
- Moving a Claude session's side folder (`<id>/subagents`, tool results) with the transcript was not tested.
- Live detection for Codex and Copilot was not attempted.
- A file watcher and tantivy were not tried, for the reasons above.

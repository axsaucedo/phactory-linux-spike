# The second phantom: kept, not in main

27 December 2026. The one page in this repository that says how something was: the code, the help, the guide and the pages in [adrs/](../../../../adrs/README.md) say only how ph is now.

**In one line.** Until 27 December 2026 the phantom had two forms and two ways to begin a turn. Main keeps one of each: Claude Code itself, woken by ph. The other two are on the branch `keep/phantom-wrapper`, whole and as they last worked.

## Why they went

The owner, 27 December 2026, of "the second phantom, the wrapper and `wakes=off`": "let's remove for now, but i do want to revisit. so keep in historical. an dmake sure we can follow".

What stood behind the proposal, from the two reviews of that day:

- The wrapper was a second phantom of 1,283 lines: its own list of sessions for the model, its own filter for what is worth a wake, its own alarm loop and its own log. Every change to the phantom had to be made twice, and the wrapper had fallen behind: no page of tasks beside it, no `check=`, no words for a restart that cut sessions.
- `wakes=off` was the way of waiting from before 26 December 2026, kept beside the hook in six branches of the code, with a page of instructions of its own.
- 17 workflows less in every run of the suite, and one eval script.

He had wanted it within reach when he chose the first form, 26 December 2026: "yes lets start with b first. then having c available then i can try it out after we calibrate with b". So this page and the branch are the reach.

## What it was

**The wrapper** (`ph phantom wrapper`, the hidden `ph phantom-wrapper`). A program of ph in the pane `phantom`, in place of Claude Code. The owner, 25 December 2026: a harness "fully integrated and capable to orchestrate even better than what i was able to do with my current master session, significantly more integrated, completely embedded visually, and from state and context to ph. this harness would still run claude -p". Its files:

| File | What it did |
|---|---|
| `src/harness.rs` | the loop: a thread each for keys, sessions and thinking; one typed line to the day's file, `log.md` and `log.jsonl` |
| `src/harness/fleet.rs` | the sessions from ph (`ph wait --any`), what is a reason to think, the first words, the stall |
| `src/harness/mind.rs` | one thought: a new `claude -p` with the page, the rights, the notes and why it is awake |
| `src/harness/hands.rs` | the actions of an answer (tell, yes, look, read, write, wake, awake, needs), each done or refused in code |
| `src/harness/known.rs` | its notes: `learned.md` and a file for each day in `~/.ph/phantom/days` |
| `src/harness/screen.rs` | its screen: the talk, and beside it who waits and the sessions under their projects |
| `tests/workflows/h10` to `h26` | 17 workflows, with `phfake mind` in place of `claude -p` (`PH_LEAD_MIND`) |
| `tools/lead-eval/accept_harness.py` | the 14 lines of [acceptance.md](../acceptance.md) with the real `claude -p` and a scripted model |

It shared with the first form the page of text (`src/lead.md`, lines marked `[wrapper]`), the rights, the notes and the log. Its decision is the section "The wrapper: the phantom as a loop of ours, with `claude -p` to think" of `adrs/agents.md` on the branch, and its table in `adrs/features.md` there.

**`ph phantom wakes=off`.** For the first form only. ph put no hook behind its turns. The model ran `ph wait --any --since NUMBER` in the background itself, and each thing that happened was a turn of its talk. A hook at the end of a turn held it once if it had forgotten to wait again (the file `.woken`). Workflow `k37` (second half), steps of `k20` and `k33`, and the lines L14 to L19 of `tools/lead-eval/accept.py`.

## What it could do that the one form cannot

The wrapper:

1. **No talk that grows.** Each thought was a new `claude -p`, told everything again. There is no compaction, and a restart loses nothing of a talk because there is none.
2. **Its limits were code.** It had Bash for `ph`, Read, Glob and Grep, and no Edit. It acted by its answer, and `hands::act` did or refused each action: close only what it started, write only its notes, read nothing hidden.
3. **First words that cost nothing.** Who waits, who works and what landed were put together from ph, by no model.
4. **It thought only for a reason, and the end of a session was one.** The first form is not woken for what has merely ended.
5. **The sessions beside the talk,** under their projects with their workers, and a key to go to one. The first form has the page of its tasks there.
6. **A lost login was waited out.** It asked `claude auth status` after a failed thought and every 5 minutes, and kept what was to be thought about.
7. **Nothing of the owner's Claude Code:** none of his settings and no MCP.
8. **`learned.md` and a file for each day,** written by the program and not by the model.

`wakes=off`:

9. **A way back if the wake hook breaks.** The first form is woken by `asyncRewake`, a hook of Claude Code's. If a version of Claude Code changes or drops it, `wakes=off` needed only a background command.
10. **It heard of each thing at once,** also of what merely ended.

What the first form has and the wrapper never got: the page of tasks beside it, `ph phantom check=MINUTES`, the words for a restart that cut sessions, and all that came after 27 December 2026.

## How to bring it back

Commit ids may not hold. Find the commits by subject and date:

| What | Subject | Date |
|---|---|---|
| The last commit with both, the tip of `keep/phantom-wrapper` | `docs: simplify ph, the owner's yes to all eight with his words, for tonight` | 2026-12-27 16:42 UTC |
| The wrapper leaves | `refactor: the phantom has one form, and the wrapper leaves main` | 2026-12-27 |
| `wakes=off` leaves | `refactor: ph always wakes the phantom, and wakes=off leaves main` | 2026-12-27 |
| The wrapper began | `wip: ph harness, a lead of our own, and its nine workflows` | 2026-12-25 |
| The wrapper got tools and the shared page | `feat: the wrapper looks before it answers, and shares the page, the rights and the log` | 2026-12-26 |
| The hook began, and `wakes=off` with it | `feat: ph wakes the phantom only for what needs him or stands still` | 2026-12-26 |

```sh
git log --all --format='%h %ad %s' --date=short --grep='the wrapper leaves main'
git log --all --format='%h %ad %s' --date=short --grep='wakes=off leaves main'
git branch --list 'keep/*'
```

**To try it as it was,** with nothing of main changed:

```sh
git worktree add .github/worktrees/phantom-wrapper keep/phantom-wrapper
cd .github/worktrees/phantom-wrapper && ph heavy make build
make test-quick ONLY=h1,h2,k37       # its workflows
make dev-reinstall                   # the owner runs this one; then: ph --dev phantom wrapper
```

**To have it in main again,** revert the two commits that took it out, the later one first, and mend what main has changed since:

```sh
git revert --no-commit $(git log --format=%h --grep='wakes=off leaves main') $(git log --format=%h --grep='the wrapper leaves main')
```

Each of the two can come back alone. `wakes=off` is the small one, about 70 lines in `src/lead.rs`, `src/lead/wait.rs` and `src/core/lead.rs`. For the wrapper, what the revert will not do by itself:

- It calls into `src/lead.rs` for the page, the rights, the notes, the list of sessions and the look at the login. Those are private there now and may have changed shape.
- It never had the page of tasks, `check=` or the words for a restart. Decide for each whether it gets it or says that it has none.
- The state that the phantom hears, the words for the owner in the texts, the settings and the help were all changed on 27 December 2026, after it left. Its texts are from before.
- `make modgraph` and `make skill` after it, and its rows in [adrs/features.md](../../../../adrs/features.md) and [adrs/agents.md](../../../../adrs/agents.md).

If the branch is gone, the commits are still found by the subjects above in `git log --all`.

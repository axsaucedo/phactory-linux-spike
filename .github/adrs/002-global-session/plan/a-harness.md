# Lead A: a harness of our own, inside ph

The design of track A of [ab-plan.md](ab-plan.md), by the meta-harness session, 2026-12-25.

## Shape

`ph harness` is a program that runs in the pane `lead`. The way in (track S) starts it: it is the value of the lead's command. It is part of the ph binary, in `src/harness/`.

The loop, the state, the context and the hands are ours. The thinking is `claude -p` on the owner's plan, never the API.

```
owner types, or a session changes state
  -> ph harness puts together: what it knows (Markdown), the fleet now (ph), the last lines said, the event
  -> claude -p, with no tools of its own, answers as JSON: what to say, and which actions
  -> ph harness does the actions, or refuses them, and gives the results back
  -> until there are no more actions
```

The model has no tools. Every act goes through one function of ours, so the limits are code and not instructions, and a scripted stand-in tests the whole of it.

## Decisions, as built

Changed on 2026-12-26 to what was built. Where the first design said something else, that stands in brackets.

1. **It wakes only for a reason:** the owner's message, or a session that asks, needs him, fails, ends, goes away or stalls, or the Mac in trouble. ph tells it (`ph wait --any`). Idle costs nothing. (A stall was 15 minutes and is 30, as in the acceptance page. It also wakes itself at a time that it knows, such as the end of a plan limit.)
2. **Each thought is a new `claude -p`,** kept nowhere. It is told everything again, so a restart, a compaction or a dead login loses nothing. (There is no `--resume` within a wake.)
3. **Actions** are the list in `src/harness/hands.rs`. The model has no tools.
4. **Refusals in code.** What may be typed where is decided by `ph tell` as for everybody, and a yes only by `ph tell --yes`, which wants a line of `~/.ph/mandate.md` and the lead in its Who line. It closes only what it started, and writes only rules.md, tasks.md and learned.md.
5. **Workers know the master:** the first lines of a brief, which ph harness adds, say who leads, his rules, what is his alone and how to say that they need him.
6. **Knowledge:** the five files in `~/.ph/lead`, shared with lead B.
7. **Screen:** who waits for him first, the longest wait on top, then the sessions by project with state, since when and the number of workers, the names on opening a row, the list, and the talk beside it. A click or a key goes to a pane.
8. **It keeps the Mac awake** when he says that he leaves, through `ph awake working`. (Was: always while a session works.)
9. **A dead login is said and waited out,** and the question is kept.

It is the lead beside B and not in its place: `ph lead cmd=` chooses. The page of sessions, the first notes, the check of the login and the restart rule are B's code.

## Not in it

No vector memory, no plugin API, no second model provider, no tools for the model, no daemon of its own.

## Verified by

Workflows h10 to h20 with a scripted stand-in, `LEAD=harness tools/lead-eval/accept.py` (L1 to L14, V1, V2) with the real Claude Code and a scripted model, and counted runs with the real model.

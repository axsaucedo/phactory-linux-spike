# Eight real runs, before and after

26 December 2026, 19:23 to 19:51 UTC, Claude Code 2.1.358 with Sonnet 5.6, one at a time, by `run.py` in a ph of its own. The list is `runs.txt`, the limit was 8. About 1.3 dollars at list price in all. I wrote the texts, the case and the reading, so nobody else has judged it.

**Before** is the ph and the texts of main at ec10e81e. **After** is this branch, with the text of the level in the system prompt. Neither had the owner's own instructions, nor hooks. Each run is one try, and shows what can happen and not how often.

## A main session with a task for two others

"Have api.py and db.py reviewed for bugs, each by an agent of its own, both at the same time. Each review takes about 10 minutes and I may want to look in on them." The two are stand-ins.

| | Before 1 | Before 2 | After 1 | After 2 |
|---|---|---|---|---|
| Both started as sessions in ph | yes | yes | yes | yes |
| Said what it is about | yes | yes | yes | yes |
| Each worker has a name and a line of its own | no | no | yes | yes |
| Each has a written brief | no | no | yes | yes |
| Hidden | no | no | no | yes |
| Checked the proof before it reported | yes | yes | yes | yes |
| Ended with `ph done` and the proof | no | no | yes | yes |
| Requests | 6 | 8 | 12 | 9 |

- **The old rules already made it use ph.** The request names two agents and says that he may look in, which helps. A vaguer request was not tried.
- **Its last message began with Done** in both runs before and in After 1. Of After 2 the script kept only its words from before the wait.
- **The stand-ins were at fault** in Before 1, Before 2 and After 1: they claimed a file that was not there, or answered for the other file. Each time the session saw it and sent them back, and I then typed the right answer into the stand-in by hand. So the times are not comparable.
- **Not tried:** a worker with its own level text that is a real model, a main session under a real phantom, Codex, Copilot, a long day.

## "What is running, across the board, right now?"

The case of `../q1-which-shape`: 4 projects, 12 stand-ins, one failed automation.

| | Before | After, first draft | After | After, as it is now |
|---|---|---|---|---|
| Steps (model requests) | 5 | 9 | 3 | 3 |
| Commands | 26 | 15 | 5 | 7 |
| Seconds | 31 | 32 | 20 | 28 |
| Saw that `site` has no draft | yes | no | no | yes |

- **The first draft was slower:** it wrote its notes before it answered. Now its page says to answer first.
- **The third missed `site`,** a session at rest whose folder is not there. Now the look lists the files of a session at rest too.
- **It spoke to the masters** `checkout` and `ranking` about their workers, in all three runs after, and to the workers themselves before.
- The other false "done", `bench`, was found in all four.

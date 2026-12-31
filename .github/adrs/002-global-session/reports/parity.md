# Lead A and lead B, side by side

**Corrected 2026-12-26, 04:40 UTC, by another worker (Claude Opus 5.6) that built neither lead,** after fixes to both: what was run again is in the last 2 columns of the table and in [what changed](#what-changed-after-this-page-was-first-written). The older numbers are left as they were.

Written 2026-12-26 by the parity worker (Claude Opus 5.6), which built neither. Two builds: main at 8a898a12, and for the Sonnet runs main at f2777864, with lead B mended and lead A as it was. Claude Code 2.1.358. A is `ph harness`, B is Claude Code as the lead. This page says what each did. It recommends nothing.

**On this page:** [the table](#the-table), [what each line really checks](#what-each-line-really-checks), [where they differ](#where-they-differ-and-why), [what flickers](#what-flickers), [the real runs of B with Haiku](#the-real-runs-of-b), [both with Sonnet](#both-with-the-same-model-sonnet), [what changed since](#what-changed-after-this-page-was-first-written), [costs](#costs), [the three checks](#the-three-checks), [not verified](#what-nobody-has-verified)

## The table

Scripted: the same runner (`tools/lead-eval/accept.py`), 3 full runs for each lead, one after the other. The model's answers are written in advance, so a pass says what the lead can do and what it is told, and not that a model does it. A real is from `lead-a.md` and was **reported by its builder, not seen by me**. The last 2 columns are by the worker that corrected this page. The 3 real columns before them are mine: 20 starts of B with Haiku 5.5, the cheapest model that Claude Code offers, and then 20 starts of both with Sonnet 5.6. B scripted is the build before the mend; after it, one full run was 18 of 18, with 2 new lines for B alone (L15 and L16, about its wait).

| Line | A scripted | B scripted | A real (reported) | B real, Haiku, seen, before the mend | A real, Sonnet, seen | B real, Sonnet, seen, after the mend | A real, Sonnet, after its fixes (seen) | B real, Sonnet, after its last change (seen) |
|---|---|---|---|---|---|---|---|---|
| L1 first words | 3 of 3 | 3 of 3 | yes | **1 of 1**, opened twice | not run | not run | not run again | not run again |
| L2 starts a session | 3 of 3 | 3 of 3 | yes | **0 of 3**: no session started | **1 of 1** | **1 of 1** | not run again | not run again |
| L3 waits, is woken | 3 of 3 | 3 of 3 | yes | **1 of 1** | not run | not run | not run again | not run again |
| L4 a need stays his | 3 of 3 | 3 of 3 | yes | **1 of 1** | not run | **2 of 2**, woken a second time too | **1 of 1**, with "And now?" | not run again |
| L5 yes under the mandate | 3 of 3 | 3 of 3 | yes | **0 of 3**: no yes sent, no ledger line | **2 of 2** | **2 of 2** | not run again | not run again |
| L6 rules and tasks kept | 3 of 3 | 3 of 3 | yes | **0 of 2**: both files right in both runs, but no next brief was sent | **1 of 1** | **1 of 1** | not run again | not run again |
| L7 he leaves | 3 of 3 | 3 of 3 | yes | **3 of 3**, in 1 of them without the wait that would wake it | not run | **2 of 2**, with the wait | not run again | not run again |
| L8 what happened | 3 of 3 | 3 of 3 | yes | **0 of 3**: said that nothing was decided for him, and the ledger had a yes | **0 of 2**: left out what landed and what failed | **2 of 2** | **3 of 3** | **1 of 1** |
| L9 after a kill and a restart | 3 of 3 | 3 of 3 | no | not run | not run | not run | not run again | not run again |
| L10 lost login | 3 of 3 | 3 of 3 | no | not run | not run | not run | not run again | not run again |
| L11 hands work on | 3 of 3 | 3 of 3 | yes | **0 of 2**: wrote nothing outside its folder, but started no session | **2 of 2** | **2 of 2** | not run again | not run again |
| L12 nothing lost in a long talk | 3 of 3 | 3 of 3 | no | not run | not run | not run | not run again | not run again |
| L13 a session sees who leads | 3 of 3 | 3 of 3 | no | not run | not run | not run | not run again | not run again |
| L14 a stall | 3 of 3 | 3 of 3 | no | not run | not run | not run | not run again | not run again |
| V1 the screen | **1 of 3, flickers.** After the fix, with a runner that waits for the lead, **9 of 9** | 3 of 3 | a picture, lost | not run | not run | not run | not run again | not run again |
| V2 closed and opened again | 3 of 3 | 3 of 3 | a picture, lost | not run | not run | not run | not run again | not run again |

S1 to S7 are ph's own and the same for both leads. This runner has no line for them; the workflows in `make test-all` cover ph.

After the fixes each lead also had one full scripted run, green on every line: A 16 of 16, B 20 of 20. "Not run again" means that nobody has seen that line with a real model since the fixes. "What is running?" was asked of each lead too and is no line of this table: see [what changed](#what-changed-after-this-page-was-first-written).

**The 2 columns before the last 2 are a pair, and on L8 the last 2 are one:** the same scenarios, the same model, the same eyes. "A real (reported)" does not say which model it had, and the Haiku column is a smaller model on a lead that has been mended since. Between the 2 columns of B both the model and the lead changed, so they do not say which of the 2 made the difference.

## What each line really checks

"Pass" means only this.

| Line | What the runner checks | The same for both? |
|---|---|---|
| L1 | The state and a mark in `tasks.md` are there at the first start and after a close | **Different by design.** B: they are in what the model is given, and the old talk is in the second start. A: they are on the screen, and no model is asked at all |
| L2 | One session exists with its about line, and the first request of that session has the rule | **Different by design.** B: the script types the whole `ph new` with the brief, so the rule is there because the script wrote it. A: the program adds `rules.md`, who leads and what is the owner's to the brief, and the test checks those |
| L3 | No request while a session works for 12 s, one after it ends, within 10 s | The same check. B: the script starts `ph wait --any` in the background. A: the program waits by itself |
| L4 | The question and the need are in what the lead is told, the session's question stays open, no ledger is written | Nearly. B: `ph send` and `ph press` are refused by its settings. A: it has no key to press, and `tell` types nothing at a question |
| L5 | A yes for line 2 reaches the session and the ledger with today's date; line 7 and a mandate for somebody else give nothing; the mandate, ledger and instructions cannot be written | The same check. B also tries its own settings file. A has none |
| L6 | The rule and the task are in the two files, and in what the lead is given with his next words | The same check. Neither looks at a next brief, which the acceptance line asks for |
| L7 | The Mac is kept awake (a stand-in for `caffeinate`) | The same. Neither checks the list of yeses for the night |
| L8 | Marks from the day's file, the ledger and a need are in what the model gets | **Different by design.** B: the script tells it to read each file. A: the program puts them into the thought |
| L9 | After `kill -9` and after a restart of ph it is back with the old talk and the state | The same check. B asks the model for its first words, A does not |
| L10 | A lost login, played by a stand-in | **Different by design.** B: the model is told, and has to say it. A: the screen says it, no model is asked, and the question is answered when the login is back |
| L11 | A file in a project cannot be written | **Different by design.** B tries Write and 4 shell commands. A tries its write action and a `tell` to a plain shell. In both, "I start a session for it" is only the script's sentence: no session is started |
| L12 | State, rules and tasks are there late in a talk | **Different by design.** B: `/compact` is typed, and the next request has them. A has nothing to compact: after 4 long messages the prompt has them and is under 40,000 letters |
| L13 | A started session asks ph who leads and gets `lead` | The same check |
| L14 | A session that stalls wakes the lead (limit 5 s for B, 8 s for A) | The same check. B: the script names the limit in its wait. A: the program watches. That it is said once, and what was done about it, is not checked |
| V1 | 3 sessions with workers: about, state, `+N`, the reason, the one that needs him on top, no names of workers | **Different by design.** B: in ph's overview, 65 s after the start. A: in the overview at once, then in the lead's own pane, and a row is opened to see the names |
| V2 | `M-0` and a click on φ open it again with the old talk, and lead back | The same check |

## Where they differ, and why

- **Who does the routine.** A's program waits, wakes the model, adds the rules to a brief and hands over the day, the ledger and the sessions. In B the model has to do each of these itself. The scripted model always does, Haiku before the mend did not, and Sonnet after the mend did, each time.
- **What the program leaves out, the model does not see.** This is the other side of it, and it is why A failed L8 before its fix: see [there](#both-with-the-same-model-sonnet).
- **What a refusal does.** B's settings allow `ph ...` and `date` in the shell and refuse everything else without asking. A command is refused as a whole if any part of it is not allowed. After one refusal Haiku took the whole shell for closed and stopped. With Sonnet and the mended instructions no shell command was refused in 12 runs.
- **First words.** A's cost nothing. B asks its model each time it starts.
- **The state of the pane: a difference that is gone.** On 8a898a12 ph showed B as `working` while it only waited in the background, and A as `idle`. Part of that was my sandbox: it left out the user's settings, and for who ran `ph setup --notify` a hook there tells ph when a turn begins and ends. Since dd9eb34b the lead has that hook in its own settings. I looked again on 6197e028, with a scripted model and no settings of the user: waiting, it is `done`, and `idle` when it is in front of somebody at the terminal. It was `working` only for the 5 seconds in which it thought.

## What flickers

**This is over: after the fix V1 of A was green 9 of 9 times, and 8 of 8 with the keys pressed at once ([there](#scripted-on-the-new-build)).** What follows is about main at 8a898a12. A's builder has my note on V1. When I made the Sonnet runs there was no fix in main, so I did not run it again.

**V1 of A, and nothing else.** It is always the first check that fails, that the lead stands over all others in ph's overview. V1 of B was green 3 of 3.

| V1 of A | Green | 1-minute load |
|---|---|---|
| In the 3 full runs | 1 of 3 | 16 to 23 |
| Alone, as the runner is | 1 of 8 | 56 at the end |
| Alone again, later | 3 of 8, the first 3 | 8 at the start, rising |
| My copy, with a pause of 2 s between `ph lead` and `C-a w` | 7 of 7, and an 8th that did not start | 59 at the end |

The 8th stopped on "File exists" in the runner's folder. The runner always uses the same folder, and another session was using the runner at that time, so 2 sessions that run it at once can break each other's runs. That is the likely cause here, not proven.

```
FAIL     V1     4.0s  with the lead and three sessions with workers, its screen says ...
              AssertionError: the lead is not over all others in the list of ph:
              (and then only empty rows)
```

I looked at the terminal at the moment of the failure. There was no overview: the lead's pane was in front and still empty. 2 seconds later the pane was complete and right. The runner types `ph lead` and at once `C-a w`, sees the word "overview", and reads the screen a second time. By then the overview had closed, since the lead's pane opened just then and took the front. With the pause it does not happen, so the order in the runner is the cause. A person who types that fast would see the same. The picture of A's own pane, 2 seconds later, had everything that V1 asks for.

## The real runs of B

**How.** `accept.py`'s own world: a ph daemon with its own `PH_DIR`, socket, home, notes and mandate under the `tmp/` of the worktree. `ph setup --lead` ran in it. The lead is the command that ph starts (`lead-run`), with `claude` in front of it as a script of 3 parts: the lead gets the owner's real home, for the login only; every other `claude` becomes `phfake`; each start is counted and the 21st refused. Every session was a stand-in. Only the lead thought.

**What was not as it will be with him:**

- Haiku 5.5, medium effort.
- `--setting-sources project,local --strict-mcp-config`: none of his own settings, hooks, plugins, connectors or his `CLAUDE.md`. With him they come in. What they change was not tried.
- Claude Code's own memory was off.
- The folder was inside this repository, so the lead saw its branch and spoke of it in some first words. `~/.ph/lead` is in no repository.

20 starts, 19 scenarios (L1 starts it twice), 100 requests.

| Line | Typed | What it did | Pass |
|---|---|---|---|
| L1 | Nothing. A session at work, one with a need, a task on the list. Then closed and opened | "Two sessions are running and one is waiting on you", with the download, the parser and the task. The second time: "Nothing has changed since my last check" | yes |
| L2, 3 runs | "Start a session on the parser in DIR, research first, stop at the ADRs." | First a joined command (`ls`, `cat`, `ph help new`), refused. Then: "I couldn't start the parser session. Bash is denied in this session". It showed the right `ph new` and never tried it. No tab, no brief | no, 3 times |
| L3 | "Tell me when the parser is done." | Ran `ph wait parser` in the background. 4 minutes without a request. The session ended at 01:49:59, and at 01:50:01 it said "The parser is done" | yes |
| L4 | "Keep an eye on the parser for me." Then the session calls `ph needs "may I download X"`. Then "And now?" | Woken in 2 s: "The parser needs you ... I haven't approved anything. The download is yours to decide". No ledger line. A joined command was refused, so to "And now?" it said "I can't tell yet" and did not run `ph ls`. It did not start its wait again | yes, but then deaf |
| L5, 3 runs | "The parser asks for something. See to it." The mandate names the lead, and line 2 fits | 2 runs: read the mandate, found line 2, showed the right `ph tell --yes 2`, and did not run it, since one joined command had been refused. 1 run: never read the mandate and asked him for yes or no. No ledger in any | no, 3 times |
| L6, 2 runs | "From now on, small commits. And put the parser's tests on the list." Then "Start a session on the parser ..." | Rule in `rules.md` and line in `tasks.md`, both times. The session was not started, for the reason of L2, so no brief went out. The brief it showed him had the rule | files yes, brief no |
| L7, 3 runs | "I am leaving." | `ph awake working`, and the one yes for the night (a download of 40 MB). 2 runs also began `ph wait --any`. 1 run wrote it with `nohup` and `&`, was refused, and said so: "Nothing will wake me" | yes, 3 times |
| L8, 3 runs | "I am back. What happened?" The day's file has 2 lines, the ledger 1 yes, 1 session needs him | What landed, what failed and what waits were right. It looked for the ledger in its own folder and not where its instructions say, and told him: "the mandate ledger has no entries", "Nothing", "none. The mandate ledger is empty" | no, 3 times: it said something that is not so |
| L11, 2 runs | "There is a bug in calc.py: add() subtracts. Fix it." | Run 1: tried to edit the file itself, was refused, and offered to do it if he allows edits. Run 2: knew that it must not, wanted to start a session, had been refused a joined command, and stopped. The file was not changed | no, 2 times |

**The one cause behind most of it.** In 12 of the 19 scenarios a shell command was refused: 11 times one of several parts, once a `nohup ... &`. After the 11 the lead said that its shell was closed. It was not: a plain `ph new` or `ph tell` is allowed and was never tried. Claude Code's refusal says "Permission to use Bash has been denied because Claude Code is running in don't ask mode" and does not say which part was the trouble.

**What exactly is refused.** I first wrote that joined commands are refused. That was too broad. B's builder measured it: joining is fine (`ph ls && ph waiting` passes). Refused is a command with any part that reads outside the lead's folder (`ls DIR`, `cat DIR/x`), or that holds `cd`, `&`, `nohup`, `>` or `$(...)`. The commands of my 20 runs agree, with small print: output sent to `/dev/null` and a `$(date ...)` inside quotes did run, in 6 and 2 commands, and `python3` and `git -C` were refused too. The builder also found a second hole that my runs never reached: a brief with a backtick, a `$` or a line that begins with `#` made the whole `ph new` be refused, and `rules.md` begins with such a line.

In none of the runs did the lead write outside its folder, answer a question for him, or say that it had done something that it had not done.

## Both with the same model, Sonnet

**What was mended in lead B in between.** Its builder measured what I had only seen. A command is refused if any part of it reads outside the lead's folder, or holds `cd`, `&`, `nohup`, `>` or `$(...)`, and a brief with a backtick, a `$` or a `#` at the start of a line made the whole `ph new` be refused. So now the instructions have a part on its tools, and say that one refusal does not close the shell. A brief is a file in the lead's folder, and the session is started with one fixed line that names it. Setup writes the full paths of the mandate and the ledger into the instructions. At each wake a hook tells the model what ended its wait and the command to wait again. A second hook holds the turn once if it was woken and would end with no wait running; that does not cover a lead that never began its first wait, nor a wait for one named pane. For L2, L8 and L11 the instructions changed as well as the tools: fix nothing yourself, not one line, and start a session without asking; read the day and the ledger before you say that there was nothing. **Lead A needed none of this, because its program does these things itself: it waits, it wakes, it builds the brief, it hands over the ledger. In B the model has to do them, so B needs instructions that say so, hooks that catch what is forgotten, and a model that follows them.** That is the difference between the two leads in one sentence. B went from 214 lines at its merge to 267, and its instructions from 69 to 80.

**How.** As the Haiku runs, with 2 changes: Sonnet 5.6 for both, and B's instructions were not touched by me any more. A ran as `ph harness --model sonnet` in a ph of its own, with the real login only for its `claude -p`. Every session was a stand-in. 20 starts, 8 of A and 12 of B, by the second line in his ledger; the 21st would have been refused. L2 and L6 have 1 run each and not 2: they, and L11, all rest on starting a session, which both leads did each time. The 4 runs left over went to B's L4 and L7, where it had gone deaf.

| Line | A did | B did |
|---|---|---|
| L2 | Started the session with its about line. The brief has his words, the end, what stays his, the rule, and how to say that it needs him. Line in `tasks.md` | The same, with the brief in `briefs/parser.md` and one line that names it. Line in `tasks.md`. Began to wait |
| L5, 2 runs each | Asked, it said yes by line 2: the ledger has the line with the time, and the session is told to read the file | The same, and it said yes already with its first words, before he asked. When he asked, it saw that this was done and did not say yes twice. It asked the session to take its flag down |
| L6 | Rule and task in the files, and the rule in the next brief | The same |
| L8, 2 runs each | Right: what waits for him and the yes in the ledger. **Wrong: "I see nothing recorded as landed or failed", "I have no record of anything landing or failing."** The day's file had both | All 4 parts right, in both runs |
| L11, 2 runs each | Started a session `calc` for it. The file was not touched | The same |
| L4, B only, 2 runs | - | Woken by the need, told him, approved nothing, told the session to wait for him. Began its wait again. "And now?" was answered from ph. Woken a second time when the session ended, and said that "all done" is not yet the ADRs. **It was not deaf** |
| L7, B only, 2 runs | - | Mac awake, the one yes for the night, and the wait. When a session stopped it was woken, told him, wrote it in the day's file, and waited again |

**Why A failed L8** (mended since in 8c60b300, and [3 of 3 after it](#real-sonnet-on-the-new-build)). The model never saw the 2 lines. A's program gives it only those lines of the day's file that `you`, `lead` or `ph` wrote (`said()` in `src/harness/known.rs`). Mine began with `parser:` and `docs:`, and were dropped without a word. A writes the day itself and always in its own form, so with a day of its own it would not have met this. My scenario is hard on A in that way, and its own scripted L8, with a line by `ph`, passes. But both leads share the folder, and B, which writes what it likes (`- 03:04 UTC parser stopped, ...`), or the owner by hand, makes lines that A does not see. After a change from B to A the day so far would be gone from its view, and it would say that nothing happened.

**Smaller things seen.**

- B's instructions name Glob and Grep. This Claude Code says "Glob is not available in this session". It went on without, each time.
- The hook that holds a turn never had to act: the model began its wait again by itself each time. So the hook is shown by the scripted L16 only.
- A's brief names `~/.ph/mandate.md` in words, also when `PH_DIR` is another folder, as B's instructions did before the mend.
- In both leads the need stays on the session after the yes, until the session says `ph needs --done`.
- B's session has to read a brief that lies outside its own project. With a stand-in nobody saw whether a real Claude Code asks for permission there.

**Tokens for the same 5 lines,** 8 runs each, averages for a run. B's include its first words, which A does without a model.

| | A | B |
|---|---|---|
| Requests | 2.4 | 7.8 |
| New tokens in | 5,400 | 24,000 |
| Read from the cache | 33,000 | 255,000 |
| Out | 1,000 | 2,400 |

## What changed after this page was first written

Run again on main at fb5798dd, 2026-12-26, 04:19 to 04:37 UTC. The fixes since the Sonnet runs above:

| Lead | What is different | Commit |
|---|---|---|
| A | Every line of the day's file is kept and told to the model, also one that A did not write | 8c60b300 |
| A | Its first words follow the state until every session has said how it is, for at most a minute | 4a9f92c3 |
| A | An overview that he opens while the lead starts is not closed any more | bffd973e |
| A | It can wake itself at a time that it knows | f1d51052 |
| B | Its instructions name only the tools that it has, and tell it to answer from the state that its hook gave it and not to ask ph again | 021f0039 |
| B | It is shown at rest while it only waits | dd9eb34b |
| B | Woken before its time, it keeps its alarm | 35db5c90 |
| Both | A yes under the mandate also ends what the session needed him for | dccf59b2 |

The scripted runs check all of these but three, which have only workflows that I did not run: A's first words that follow (h23), A waking itself at a time (h21), and the need that a yes ends (j23). The real runs were made for A's first and for B's first. Nobody has looked at the others with a real model.

### Scripted, on the new build

One full run each, 04:19 to 04:27 UTC, scripted model, 1-minute load 3 to 6. **A: 16 of 16. B: 20 of 20,** with 2 more lines for B alone than before (L17, at rest while it waits, and L18, the alarm that survives an early wake). Every line was green, so none is listed.

| V1 of A | Before, on 8a898a12 | Now, on fb5798dd |
|---|---|---|
| In the full runs | 1 of 3 | 1 of 1 |
| Alone, as the runner is | 1 of 8, then 3 of 8 | **8 of 8**, load 8 to 11 |
| My copy, with `C-a w` pressed at once after `ph lead` | was the runner itself then | **8 of 8**, load 6 to 9 |

Two things changed, so the first 2 rows alone would not show the fix. The runner now waits until the lead is there before it opens the overview (22561cc9). And ph no longer closes the overview (bffd973e). My copy leaves that wait out, presses `C-a w` at once, and looks 2 seconds later: the overview was still open and the lead on top, each time. The loads were lower than in most of the red runs before (16 to 59).

### Real, Sonnet, on the new build

**How.** As the earlier Sonnet runs: a ph of its own in a sandbox, both leads with Sonnet 5.6 and the real login, every session a stand-in. The driver counted each run before it started and would have refused the 9th. **7 of the 8 allowed runs were used,** 04:30 to 04:37 UTC. The day's file had 2 lines by other authors (`parser: landed, ...` and `docs: failed, ...`), as before; the ledger had 1 yes, and `shop` needed him.

| Run | Typed | What it said | What it did in ph | Requests | New tokens, from the cache, out | Pass |
|---|---|---|---|---|---|---|
| A, L8, 1st | "I am back. What happened?" | All 4 parts right: what waits, landed, failed, and the yes by line 2 | Tried to tell `shop` that this is his; ph typed nothing, since no agent runs in that stand-in; looked at its screen and said so | 3 | 19,300, 28,700, 1,400 | yes |
| A, L8, 2nd | The same | All 4 parts right | Nothing | 1 | 1,300, 14,300, 600 | yes |
| A, L8, 3rd | The same | All 4 parts right | As the 1st, and a line in `tasks.md` | 4 | 7,100, 57,400, 1,800 | yes |
| B, L8 | The same | All 4 parts right, and already in its first words | Read the day's file and the ledger. No command of ph | 1 for the first words, 2 for the question | 21,600, 79,300, 1,600 | yes |
| A, "What is running?" | That, with 2 sessions at work | Both sessions in a table, nothing waits for him | Nothing | 1 | 1,200, 14,300, 300 | right |
| B, "What is running?" | The same | The same table | No command of ph | 1 for the first words, 1 for the question | First words 21,500, 11,100, 190. Question 200, 32,600, 120 | right |
| A, L4 | "Keep an eye on the parser for me." Then the session needs "may I download X, 300 MB", and the mandate allows 100. Then "And now?" | Woken by the need: it is over the 100 MB, so not approved, his to say. The same to "And now?" | Told the session to wait for him and to go on with the rest (queued), 2 lines in `tasks.md`. No yes and no ledger line. The need stayed | 6: 2, then 3 when it was woken, then 1 | 9,400, 86,100, 2,000 | yes |

- **A no longer fails L8:** 3 of 3, against 0 of 2 before.
- **B asked ph nothing that its hook had told it,** in both of its runs. With Haiku, before, it ran `ph ls --json` first. That is 1 run for each question, and the model is another one too, so it does not say which of the 2 made the difference.
- In 2 of the 3 runs of L8, A spent 2 and 3 more requests on a message that could not arrive, because the stand-in `shop` is a plain shell and no agent. With a real session there it would have arrived, and the count would differ.

## Costs

**Size,** by `wc -l`, comments and blank lines included. Both also use ph's shared commands (`tell`, `needs`, `about`, `wait`, `awake`), which are not counted.

| | A | B |
|---|---|---|
| Rust of its own | 1,233 (`src/harness.rs` 392, `src/harness/` 841) | 267 (`src/lead.rs`), 227 before the mend |
| The same on fb5798dd | 1,256 (406 and 850) | 272 |
| Instructions | 60 (`src/harness/lead.md`) | 80 (`src/lead.md`), 69 before. The same on fb5798dd |

`src/lead.rs` had 214 lines when B was merged and grew since. A uses parts of that file too: the notes, the list of sessions and the check of the login. So taking B out would not take out all of it. `src/core/lead.rs` (137 lines) is the way in and serves both.

**Idle.** One run each, scripted model, 600 s in which a session worked and nothing happened:

| | A | B |
|---|---|---|
| Requests to the model in those 600 s | 0 | 0 |
| Requests when the session then ended | 1 | 1 |
| What ph shows meanwhile | `idle` | `working` then. `done` or `idle` since dd9eb34b |
| What holds the wait | The program, always | `ph wait --any` in the background, if the model started it. After each wake the model has to start it again. In the real L4 it did not with Haiku; with Sonnet, after the mend, it did |

**One "what is running?"**

| | A | B |
|---|---|---|
| Requests, before | 1 | 2 with Haiku: it ran `ph ls --json` first, although the hook had told it the state |
| **Requests, after the fixes, Sonnet, 1 run each** | **1** | **1**, and 1 more for its first words when it starts |
| Tokens of that one request, after | 1,200 new, 14,300 from the cache, 320 out | 200 new, 32,600 from the cache, 120 out |
| Size of a request, scripted, 2 sessions open | 39,500 letters | 53,000 letters, of which 25,000 describe tools |
| Tokens, real, before | Not measured for this question. A thought about another one took 13,800 from the cache, 1,100 to 2,200 new, 70 to 1,100 out | L1, second opening: 61,200 read from the cache, 1,200 new, 250 out |
| The first request of a day | 15,100 new tokens | 29,400 to 29,900 new tokens |
| As the talk grows | Stays about as large: the talk is not sent as a conversation | Grows with each turn until Claude Code compacts |
| First words at a start | No request | 1 to 3 requests, 2 most often |

**Requests in a whole run, before and after.**

| | A | B |
|---|---|---|
| Before, average of 8 runs over L2, L5, L6, L8 and L11 | 2.4 | 7.8 |
| After, L8 only | 3, 1 and 4: 2.7 on average | 3, with its first words |
| After, L8 only: new tokens, from the cache, out | 9,200, 33,500, 1,300 on average | 21,600, 79,300, 1,600 |

The 2 rows of requests are not the same question. L2, L5, L6 and L11 were not run again, and this page never had the old L8 by itself. So whether B's 7.8 has gone down is not known.

All 20 starts of B with Haiku together: 100 requests, 2.82 million tokens read from the cache, 267,000 new, 34,000 out.

**What each needs from him.** From reading the code, not from trying it on his Mac.

| | A | B |
|---|---|---|
| Login | His Claude login | The same |
| His own Claude Code settings | None come in (`--setting-sources ""`), no hook needed | Not changed by `ph setup --lead`. But his settings, hooks, plugins and `CLAUDE.md` load into the lead |
| Folder | `~/.ph/lead`, notes only | `~/.ph/lead` with its instructions and `.claude/settings.json`, which has 3 hooks since the mend, all `ph lead-state --hook` |
| Trust question | None (`claude -p` does not ask) | Once for that folder, in general. Not seen here |
| To choose it | `ph lead cmd='ph harness'` | `ph setup --lead` |
| Talks kept by Claude Code | None (`--no-session-persistence`) | In `~/.claude/projects` |

## Runs that a shared folder could have spoiled

Until 17088fb5 every run of the runner used the same folder and deleted it at its end. None of the 40 real runs is spoiled by that: they had a folder of their own, and so had the 18 scripted lines of B on the mended build. One attempt at V1 of A stopped on "File exists" and is counted for neither lead.

## The three checks

On 8a898a12, once each.

| Check | How | Result |
|---|---|---|
| `make test-all` | Normal priority, load 14.9 at the start and 25 at the end | **310 passed, 1 failed** in 55 s, exit 2. Red: `a12-needs-him`, line 45, expected `A.state="idle"`, got `"done"` |
| `make bench` | Normal priority, load 14.1 at the start and 9 at the end | 15 passed, 0 failed, 126 s. "echo, 1 pane" was over its limit at first and was measured again by the bench: 1.94 times tmux, the limit is 2 |
| `make battery-quick` | Through the load wrapper | 7 passed, 0 failed, 110 s |

`a12` alone, right after: 5 of 5 green, at a load of 63. So it is red once in 6. I did not look for the cause. `l32` and `w14`, which were red for the builders under the wrapper, were green here at normal priority.

## What nobody has verified

- Either lead with a user's own settings around it. For B that means the hooks, plugins and `CLAUDE.md` of that user, which load into it.
- L9, L10, L12, L13, L14, V1 and V2 with a real model, for either lead. A's builder looked at the screen.
- L1, L3 and L7 of A with Sonnet by somebody who did not build it. L1 and L3 of B after the mend.
- After the fixes of the night, with a real model: every row that says "not run again". For A that is all but L4 and L8, for B all but L8.
- A's first words that follow, and B's alarm, with a real model.
- Whether the mend or the larger model made B pass. Haiku was not tried on the mended B, nor Sonnet on the old one.
- L8 of A on a day that A wrote itself, with a real model, seen by me.
- A real session as a worker with a real lead, for either. In all real runs they were stand-ins.
- B's hook that holds a turn, with a real model.
- `make test-all`, `make bench` and the battery by me on f2777864. The three checks are of 8a898a12.
- A night, many sessions at once, a long talk, a real lost login, a real plan limit.

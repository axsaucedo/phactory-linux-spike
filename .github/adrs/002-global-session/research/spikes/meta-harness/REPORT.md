# Spike: a meta-harness that does its work through ph

Date: 2026-12-25. Round 2, shape 4. Written by Opus 5.6. Nothing here is merged, and nothing in `src/` was changed.

**In short.** A loop of our own, 257 lines of Python with no library and a prompt of 13 lines, runs as a program in a pane of ph. It starts agents in panes, sleeps on `ph wait` until one asks, fails or finishes, and tells the owner. It costs nothing while it stands by, by construction and not by the model's good sense. It is "ok enough" as an orchestrator that hands out work, follows it and reports. It is not yet a place to live in, and it can only repeat what its agents say, not check it.

The sub-agents were stand-ins (`phfake`) with short, clean answers. No real agent CLI was started. So this shows the shape and the loop's own judgement, not how it copes with the long, messy screen of a real agent.

## What it is

- **The loop** (`meta.py`): a call of the model, its tools, again until it calls none. Then it waits on the owner's line and on one `ph wait` for each pane it follows.
- **Five tools:** `start_agent` (`ph quick`), `read_pane` (`ph read`), `send` (`ph send`), `schedule` (`ph auto add`), `note` (its own file). There is no tool for waiting, on purpose. Ending the turn is waiting, so the model cannot poll.
- **What wakes it:** his line; an agent that asks or fails, at once; agents that finish, together, when the last one has. If he answers an agent in its own pane, the loop sees it and spends no call.
- **What it knows:** with each request the live picture, made from `ph ls --json` and `ph auto --json`. Only the newest message carries it, so old pictures do not pile up. At the start, its notes.
- **How ph sees it:** it prints OSC 7501 itself, so its pane shows working, blocked (with "p11 waits for your answer") or done ("2 still running").

## Size

Lines that are not blank.

| Part | Lines |
|---|---|
| Set-up, log, the mark | 28 |
| ph: list, picture, follow a pane | 26 |
| The five tools and their descriptions | 54 |
| The model call (token, retries, cap, privacy check) and the turn | 61 |
| Waiting, waking, notes at the start, the main loop | 84 |
| Headings | 4 |
| **`meta.py`** | **257** |
| `prompt.md` | 13 (383 words) |
| The same on Pydantic (`pyd.py`), in place of the 61 lines of the model | 62 |
| Only for the spike: sandbox and day, scripted model, checks of ph | 263, 39, 88 |

## The five scenes

Claude Haiku 5.5, the full run in [transcripts/haiku-full-day.md](transcripts/haiku-full-day.md). Tokens are in and out; "cached" is part of in. Cost is what the model service's own header says.

| Scene | Calls | In (cached) | Out | Cost | What happened |
|---|---|---|---|---|---|
| 1. What is going on? | 2 | 4,329 (3,750) | 470 | $0.0004 | Right on all six panes. It read the blocked and the failed one first. 3.9 s |
| 2. Three at once, one fails | 4 | 14,663 (7,873) | 1,079 | $0.0016 | Three agents after 2.8 s. The failure was reported 3 s after it happened, with two ways on, and it waited for his word |
| 3. An agent asks | 6 | 33,690 (17,587) | 1,085 | $0.0030 | It told him what was asked and what it would answer, sent nothing, and sent `y` after he said so |
| 4. Every hour, if something changed | 2 | 13,927 (8,349) | 731 | $0.0013 | One `ph auto` with a `skip_if`. In four hours of a faked clock the checks ran once, after the commit. Model calls: 0 |
| Standing by, 60 s | 0 | 0 | 0 | 0 | No processor time used, about 25 MB of memory |
| 5. Stopped and started again | 7 | 32,980 (18,220) | 2,246 | $0.0035 | It knew every pane, the schedule and his standing wish. It had lost why things were as they are |

**The whole day: 21 calls, about 105,000 tokens, one cent.** The other full runs took 21 to 23 calls.

- **From his line to the first agent:** 2.0 to 3.2 s in scenes 2 and 3, over four runs. All of it is the model; ph takes 0.02 to 0.6 s for each pane.
- **From an agent's end to the report:** 1 to 3 s.
- **An idle hour costs nothing.** Measured as zero calls and zero processor time in 60 s, and zero calls while the clock went through four hours. Nothing in the loop has a timer.
- **It grows.** The conversation is sent again with each call: 2,000 tokens at the start, 8,000 after eight lines of his. A long day needs trimming, which is not built. At 300 calls untrimmed I estimate about a dollar with Haiku.

**What a restart loses.** Kept: panes, states, who started them (`parent` in `ph ls`), schedules, notes. Lost: why `p10` failed, what `p8` and `p9` were for, and who had said yes in `p11`. It can read the panes again, and Sonnet did so by itself. An agent that finishes while the loop is down is not announced. In run 2 the restarted loop said "p14 wrote the export.go tests", which it had only from its note of what `p14` was for.

## What the model got wrong

1. **It answered for the owner with words he had said about something else.** In the first run he said "main.go must stay as it is" about a new job. Haiku quoted that to send `n` to `p4`, another session of his, which was asking about its own `main.go`. The rule was in the prompt, and a first check in code (the quote must be real) let it through:

   ```
   send {"pane": "p4", "text": "n", "owner_words": "main.go must stay as it is."}
   result: sent to p4.
   loop: I also answered n to p4's request to edit main.go, quoting your words that main.go must stay as it is.
   ```

   The check now asks for his latest line, and that it names the pane or comes right after he was told of that pane's question. In the next five runs it refused three such sends, two in run 3 and one on Pydantic, and each time the model then asked him properly. **This is the best argument for a loop of our own: the rule is ten lines of code, not a request to a model.**
2. **A schedule that would never have run.** The first `skip_if` used `touch -d '2000-01-01'`, which macOS refuses, so the check would have said "nothing to do" for ever while the loop told him it was set up. The tool now runs a new schedule once and gives the model what was printed. All later ones were right.
3. **It sent new work to an idle session of his** (`p6`), once. One line in the prompt ended it.
4. **It started work he had not quite asked for,** once. "From now on codex does everything in export.go" became a new agent on export.go.
5. **It repeats itself.** "p4 is still waiting" comes in many replies, against the prompt. A smaller fault, but the one he would notice each day.

It never used a wrong command and never polled. It lost track once, in small: after a restart it told him that he had started `p10`, which it had started itself.

**Does a larger model fix it?** One run with Sonnet 5.5 (21 calls, 109,000 tokens, 20 cents, so 20 times the price, and about as fast). It made none of the first four mistakes, but it ran with the rules in code already in place, so that is not proof that it would not have. It also saw something Haiku had no chance to see: a mistake in my stand-ins had three agents give the same report word for word, and it said so and called two of the files untested. The rules in code matter more than the model, but for judging reports the larger one is better.

## Pydantic's library

`pyd.py` is the same loop on `pydantic-ai-harness` 1.0.0 and `pydantic-ai-slim` 2.84.0. Same tools, same waiting, same result: 22 calls, 101,000 tokens.

- **What it bought:** trimming a long conversation in one line (`TieredCompaction`; set up here, never reached, so not tested), a limit on steps, and other makers' models without a change. It has more that we would want later: a memory with a size limit, storage for conversations, spending limits, and Pax, a terminal interface.
- **What it did not buy:** fewer lines. Its tool for asking the user, its background tools and its sub-agents work inside its own process, and ph does that part here.
- **What it cost:** 27 packages, 2.5 s to start in place of 0.1 s, a banner in the pane, and **a request to `info.pydantic.dev` for new versions from its second start on, unless `PYDANTIC_AI_NO_VERSION_CHECK=1` is set.** It made that request once in this spike before I saw the banner. It carries the versions of the library, Python and the system, and by its source nothing about the owner or the prompts. `pyd.py` now turns it off.

For this shape I would start without it, and take it the day trimming and memory are needed.

## What ph would need

`ph_checks.py` asks this build (d69a9f04) in a daemon of its own. The first four were claims of another session. All four hold.

| Finding | What the loop does | Smallest change in ph |
|---|---|---|
| **Focus.** `ph new` and `ph quick` take his focus unless `PH_PANE` is set. | Nothing: it runs in a pane, so ph sets it. His focus stayed on `p3` in every run. A program outside of ph must set it | `ph new --no-focus` |
| **`ph ls --json` has neither the command of a pane nor how it ended.** A program that exits with 3 is `error` with an empty message; one that exits with 0 is gone, and `ph read` with it | It reads the screen, which is enough for agents and not for commands | Two fields, `command` and `exit`. The daemon already sends both to `ph ls` (`requests.rs` line 651), so it is two words in `src/main.rs` and the documentation |
| **A state is lost when a child agent leaves.** Our program reports `working` and starts `claude` in its own process group. When that child ends, the state is `none` and `ph wait` says "the agent has quit", though the program lives | Does not start agents as children. With a session or a process group of its own for the child, nothing is lost | **A bug of ph.** `Core::learn` clears the state when a known agent was in front and is not any more, and does not ask who had reported it. It should clear only if the program that was there before the agent is gone too |
| **A message over 2,048 characters, or with a newline,** drops the whole report | Folds blanks and cuts at 500 | A line in `docs/protocol.md` |
| **After a restart of ph the loop is not started again.** Its pane is a shell, both when typed into one and with `ph new -- PROGRAM` | Its notes and the panes are there when he starts it by hand | A pane that is marked as the global session keeps its command and runs it again |
| **It has no face.** The title says `python3.13`, with no logo, and `ph find` does not know its conversations | - | A name and a mark for it in `agents.rs`, and later a line in the index |
| **When the loop ends, what he types next goes to the shell** below it. This happened in a run: his sentence was run as a command, `sh: from: command not found` | - | Goes with the restart above: its own pane, not a shell |

A program of ours can simply print OSC 7501, and `ph wait` and `ph ls` then treat it like any agent.

## What it cannot do without a coding harness

It cannot open a file, look at a diff, run a test or think over code. For handing out work that did not matter in any scene. It matters for **checking**: when an agent says "9 tests, all pass" the loop has only that sentence. It has to start a second agent to look, or believe it. It also depends on the last 25 lines of a screen. With real agents that is the weakest point of this design, and an outcome file as `ph auto` has it (`ok`, a path, a reason) would be the way out.

## Against a configured Claude Code session

The left side is measured here. The right side is from reading, not run.

| Scene | This loop | A configured Claude Code would |
|---|---|---|
| 1. What is going on | The picture is in every request, so it is never old | Know it from a hook at the start and ask again later. Its answer could use the projects' files |
| 2. Three at once | Code wakes it, once for those that end together | Do the same with `ph wait` in the background, if it follows the skill. It could then read the diffs and say if the tests are real |
| 3. An agent asks | Cannot answer for him: the code refuses | Be told so by the prompt. A hook could enforce it, and that is work too |
| 4. Every hour | Same command. The tool tries the schedule out by itself | Same command, and it could test the check in a shell |
| 5. Restart | A fresh start with notes, 0.1 s | Resume the conversation itself, with the reasons that are lost here |
| Standing by | 0 calls, about 25 MB | 0 calls if nothing wakes it; the desk research found that something often does |
| All day | A plain line to type in | A finished interface, compaction, images, his skills and tools, and reach from the phone |

## Is it a harness?

**It is a script with a model call and a good way of waiting.** The model part is 61 lines anyone could write. What is worth keeping is the part around it: who may answer, what wakes it, the picture, the schedule that is tried once.

To live in it, estimated and not built:

| | Lines |
|---|---|
| A proper input line, answers as they come, Escape to stop it | 200 to 300, or Pax |
| Keep the conversation over a restart, and trim it | 60, or the library |
| Agents report through a file, not the screen | 40 |
| What finished while it was away, and how schedules went | 40 |
| Tools for the rest of ph: close, find, open, arrange, view | 60 |
| Workflows with the scripted model | 200 |
| In ph: start it again, a face, a key | 80 |

So 700 to 800 more lines. Most of that is the interface and the tests, not the thinking.

## Recommendation

**Shape 4 is ok enough for orchestration, and not as the only thing he talks to.** It is good at what is asked most: what is going on, start these, tell me when, do this each night. It is cheap enough to be always there. As soon as he asks "is that true?" or wants to think something through, he wants a session that can read, which is Claude Code.

What this spike found does not depend on the shape. The rule on answers, waking by event, the picture and the schedule that is tried once could sit under a configured Claude Code as well, as commands of ph.

**The next spike:** put this same day to a configured Claude Code session (shape 2) and compare calls, tokens and mistakes, scene by scene. If shape 4 goes on for its own sake, the next question is real agents: two real sessions with an outcome file, to see if its reports stay true.

## Try it, two minutes

In a plain terminal window, not in a pane of your ph:

```sh
cd .github/adrs/002-global-session/research/spikes/meta-harness
./run.sh --play
```

It makes a ph of its own with a toy project, `~/shop`, and prints a long `env ... attach` line. Paste that into a second terminal window. You are in the sandbox, in the pane of the global session. Try:

1. `what is going on?`
2. `write tests for cart.go and prices.go in ~/shop, one agent each`
3. `have codex fix the rounding in prices.go in ~/shop, main.go stays as it is`. It asks after some seconds. Answer in the global session, or go to the pane and type `y`.
4. `run ./checks.sh in ~/shop every hour, but only if something changed`

Ctrl-C in the first window ends all of it. It uses your login for the model service. The agents are stand-ins and give only canned answers. `./run.sh --play --no-model` does the same without a model, for sentence 3 only.

`./run.sh` runs the whole day in about 3 minutes, `./run.sh --no-model` the same without a model, and `--model` and `--loop pyd.py` change what it runs on.

## The limits of this spike

- Stand-ins only, with short and clean screens.
- Four runs with Haiku, one each with Sonnet and Pydantic. Between the first and the second run of Haiku the code and the prompt were changed, and a sentence about the tried schedule and the mark after his own answer were changed later. So the numbers are of slightly different versions.
- The first transcript ends at scene 4: I stopped it, since a stand-in did not react and the day hung.
- Used in all: 178 of 300 calls, 647,000 of 1,500,000 tokens, about 25 cents without the Pydantic run, whose cost was not read.

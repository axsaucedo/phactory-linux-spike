# Question 8: what the global session knows, and what it costs

Written on 26 December 2026 by a worker on Opus 5.6. The first 20 runs were between 10:50 and 10:58:31 UTC. The 18 that remained ran between 11:44 and 12:10 UTC, outside ph, by a second worker on Opus 5.6. [What the 18 runs changed](#what-the-18-runs-changed) says which numbers are new.

**On this page:** [the answer](#the-answer), [what the 18 runs changed](#what-the-18-runs-changed), [what ran](#what-ran-and-what-did-not), [A1. what a day costs](#a1-what-a-day-costs), [A2. what it still knows](#a2-what-it-still-knows-after-the-day-is-shortened), [A3. one line from anywhere](#a3-one-line-from-anywhere), [B. memory](#b-memory-in-the-others-and-in-ours), [C. other models](#c-other-models), [what remains to be run](#what-remains-to-be-run), [for you to decide](#for-you-to-decide), [sources](#sources)

## The answer

1. **Cost.** With Haiku 5.5 reading the screens, the same 3 turns of Opus 5.6 cost 27% less: 0.245 dollars and not 0.335 (measured). A day of 40 turns comes to about 11 dollars at list prices with Opus for everything and about 6.50 with the helper. The day is still worked out, now from 19 measured turns. Being woken by events in place of looking on a clock saves more than any choice of model.
2. **Memory.** After 2 compactions, on a long day with 15 large screens read, it still knew 15 of 15 facts without opening a file. A fresh session with only the notes knew 13 of 15. The notes files are worth having, but 3 are enough: `rules.md`, `tasks.md` and one `log.md`. About 16 KB is loaded at the start, and everything else is opened when a question needs it.
3. **Other models.** Claude only in the first version. The first place for another model is a second opinion from Codex on a finished piece of work.

## What the 18 runs changed

| | Before, from 7 turns | Now | How |
|---|---|---|---|
| Opus with a helper on Haiku, 3 turns | Never run | **0.245 dollars against 0.335, 27% less** | Measured, 3 runs |
| What one look of the helper costs | Assumed: 2,000 tokens to start it for each screen | 0.0020 dollars for 3 screens in one call. It starts with about 2,900 tokens | Measured, 2 calls |
| What a look leaves in the context of Opus | Assumed: 100 tokens for a screen | About 450, since it asks and answers in full sentences | Measured, 1 call |
| A day, Opus for everything | 10.7 | 10.7 | Worked out, from 19 turns |
| A day, Opus with Haiku | 5.9, or 45% less | **6.5, or 39% less** | Worked out, from 19 turns and the helper as measured |
| The same, compaction at 100,000 | 5.0 | 5.4 | Worked out |
| What it knows after a second compaction | Never run | **15 of 15** | Measured, 15 runs |
| Longest context reached | 58,000 tokens | 192,000 | Measured |
| The day's file | "Never written" | Written once, on the second morning | Seen |

**So the advice stands, with a smaller saving,** and one doubt went away: the second compaction lost none of the 15 facts.

## What ran, and what did not

| | Count | What |
|---|---|---|
| Commands of `claude -p`, first round | 20, the limit | 16 on Sonnet 5.6, 3 on Opus 5.6, 1 on Haiku 5.5 |
| Commands of `claude -p`, second round | 18, the limit | 15 on Sonnet, 3 on Opus with Haiku as its helper |
| Of the first 20, reached a model | 19 | The first try at a compaction was refused by Claude Code and asked no model |
| Runs of ph with a fake agent | 2 | The first stopped at a command I had written wrongly, the second passed |

- **Only read:** all of parts B and C.
- **Nobody ran:** a whole day of 40 turns, a pause of more than an hour, a real Claude that receives a line from another pane, Fable, and any model that is not Claude.
- **The task asked for 12 turns in 2 arrangements.** That is 24 runs and over the limit of 20. So the day has 7 turns with short notes, and 4 of the same turns with everything in the system prompt.
- **Your own settings, plugins and connectors were left out,** so a real session starts larger.
- The lock was held for each run and none is left behind.

The code is in [spikes/q8-cost-and-memory](spikes/q8-cost-and-memory): `world.py` (the made-up day and the 15 facts), `day.py` (one run at a time), `count.py` (the counts), `model_day.py` (the whole day), `one-line.wf` (part A3), and `calls.jsonl` with every call. The second round is in the same `day.py` and `world.py`, with `count_b.py` for its counts and `calls-b.jsonl` for its calls.

## A1. What a day costs

### Measured: the 7 turns on Sonnet

Dollars are list prices of 26 December. On a subscription plan you do not pay them. They are the yardstick, because they weigh cached and new tokens as the maker does.

| Turn | What you said | Requests | Context at its end | New tokens | From the cache | Written by it | Dollars |
|---|---|---|---|---|---|---|---|
| 1 | "What waits for me?" | 5 | 30,901 | 11,745 | 131,150 | 1,338 | 0.074 |
| 2 | A question, a rule, a fact in passing | 3 | 36,013 | 5,112 | 97,461 | 1,925 | 0.050 |
| 3 | "Look at 3 screens" | 2 | 40,192 | 4,179 | 72,898 | 921 | 0.033 |
| 4 | A task, a rule, a fact | 3 | 43,761 | 3,569 | 123,601 | 1,558 | 0.042 |
| 5 | "Look at 2 screens" | 2 | 49,144 | 5,383 | 87,951 | 948 | 0.040 |
| 6 | "Write the brief" | 3 | 55,880 | 6,736 | 152,736 | 2,889 | 0.071 |
| 7 | "I am leaving" | 2 | 57,699 | 1,819 | 112,161 | 1,358 | 0.032 |
| | **All 7** | 20 | | 38,543 | 777,958 | 10,937 | **0.341** |

- The first request holds 26,100 tokens. About 19,000 are Claude Code itself.
- 95% of what was sent came from the cache.
- The cache lasts 1 hour on a subscription plan. Every write in these runs was of that kind.

### Measured: 2 ways to arrange what it knows

**Whole** puts all notes into the system prompt (23,300 bytes of ours). **Notes** gives it a list of the files, and it opens what it needs (8,300 bytes of ours).

| | Notes | Whole |
|---|---|---|
| First request | 26,111 tokens | 31,695 tokens |
| Turns 1 to 3 | 0.156 dollars | 0.173 dollars |
| Turn 4, after a note has changed | 0.042 dollars | 0.125 dollars |

- **The size hardly matters. The change does.** In turn 4 the whole prompt was built again from the changed files, and 26,768 tokens were written new in place of 3,569.
- By default Claude Code protects against this: it keeps the first system prompt until a compaction. Then a changed note is not seen in the prompt. I switched the protection off for turn 4 to see the price. So a note in the system prompt is either out of date or expensive.
- **The rule:** what stands still goes to the start. What changes comes at the end, with your words, or is read from a file.

The built version B follows this already: its instructions stand still, and the state comes with your words. **One thing in it I would mend, found by reading and not run:** the state has the line "waits 12 min" for a session that waits. The number changes every minute, so while anybody waits the whole state goes along with each message, up to 9,000 bytes or about 3,300 tokens. Leaving the minutes out of the comparison mends it.

### Measured: Opus on the same first 3 turns

Opus 5.6 cost 0.335 dollars where Sonnet cost 0.156, so 2.1 times. Twice is the price, the rest is more tokens. It was also better in this one try: it opened all 5 screens in the first turn without being asked, and found the 2 sessions that waited behind a state that said "at work" or "at rest". Sonnet opened 1 screen and told of neither in that turn. One try is not a proof.

### Measured: Opus with Haiku as its helper, the same 3 turns

One file describes the helper `looker` (Haiku, may only read, without your long instruction file), and one sentence tells Opus to look through it.

| | Opus alone | Opus with the helper |
|---|---|---|
| Turn 1, "what waits for me?" | 0.235 | 0.142 |
| Turn 2, a question, a rule, a fact | 0.067 | 0.061 |
| Turn 3, "look at 3 screens" | 0.033 | 0.042 |
| **All 3** | **0.335** | **0.245** |
| Of this, Haiku | | 0.004 |

- **The saving comes from turn 1.** Alone, Opus read all 5 screens itself. In turn 3 it had them already, so the helper was the dearer way there.
- **It obeyed the sentence:** it never opened a screen itself, in 3 of 3 turns.
- **It looked at less.** Alone, it had all 5 screens opened and found that maple waits for you. With the helper it asked only about 3 and called maple "at rest". That is one try of each. The instruction should say: look at all that have changed.
- What Haiku said of the 3 screens was right, both times.

### Measured: a long day, 12 turns on Sonnet

The same 7 turns, but with screens of 700 lines (about 14,900 tokens each) that it was told to read whole, then a compaction, 5 turns of the next day, and a second compaction.

| Turn | Screens read | Requests | Context at its end | Dollars |
|---|---|---|---|---|
| 1 | 5 | 6 | 106,399 | 0.441 |
| 2 | | 2 | 108,017 | 0.041 |
| 3 | 3 | 2 | 152,669 | 0.208 |
| 4 | | 2 | 155,506 | 0.059 |
| 5 | 2 | 2 | 185,508 | 0.160 |
| 6 | | 3 | 190,892 | 0.106 |
| 7 | | 2 | 192,090 | 0.051 |
| Compaction, 20 seconds | | 1 | about 27,000 | 0.058 |
| 8 | 2 | 5 | 60,251 | 0.214 |
| 9 | 2 | 3 | 91,685 | 0.160 |
| 10 | 1 | 3 | 110,723 | 0.131 |
| 11 | | 2 | 112,174 | 0.035 |
| 12 | | 1 | 112,390 | 0.018 |
| Compaction, 19 seconds | | 1 | about 27,000 | 0.049 |
| **All** | 15 | | | **1.73** |

**Reading screens is the day.** The 6 turns that read screens cost 1.31 of the 1.73 dollars. The 6 that did not cost 0.31, and the 2 compactions 0.11.

### Measured: Haiku reads the 3 screens

0.002 dollars and 6 seconds. All 3 answers were right: larch finished, birch waits for a yes to a forced push, cedar silent for 44 minutes. For Opus only to take in the same 3 screens is about 0.056 dollars (worked out), and they stay in its context for the rest of the day.

### Worked out: a day of 40 turns

These are estimates. Assumed: 40 turns, 80 screens read, 2 pauses of more than an hour, 2,350 tokens for a screen. What a turn asks, adds and writes is measured, from 19 turns on Sonnet. The helper is measured from 2 calls. **The sum is too high rather than too low:** for the long day it gives 1.98 where 1.73 was measured, and for the first 7 turns 0.41 where 0.34 was.

| Arrangement | Dollars a day | Against Opus for everything | In the first version of this page |
|---|---|---|---|
| Opus for everything | 10.7 | | 10.7 |
| Opus on top, Sonnet reads the screens (never run) | 7.5 | 30% less | 7.0 |
| **Opus on top, Haiku reads the screens** | **6.5** | **39% less** | 5.9 |
| The same, and compaction at 100,000 tokens | 5.4 | 50% less | 5.0 |
| The same, and Haiku also sorts events, so that 13 of 25 never wake Opus | 4.4 | 59% less | 4.1 |
| Opus for everything, compaction at 100,000 | 7.5 | 30% less | 7.7 |
| Sonnet for everything | 5.0 | 53% less | 5.0 |
| Fable 5.2 for everything | 17.5 | 64% more | 17.8 |
| Fable on top, Haiku underneath, compaction at 100,000 | 9.3 | 13% less | 8.8 |

If only 40 screens are read, Opus for everything is 8.1.

**What this says:**

- **Do not look on a clock.** Looking again and again whether something has changed costs more than any choice of model can save. `ph wait --any` is the answer, and it is built.
- **Screens belong to Haiku.** This is the one clear saving, and it also keeps the context of the global session small.
- **Set the compaction at about 100,000 tokens.** By itself Claude Code waits until about 400,000. The setting exists and 100,000 is its lowest value.
- **A pause of more than an hour is dear with a long context:** all of it is written again. At 200,000 tokens that is 1.60 dollars on Opus, after a compaction 0.23. So compact in the evening.

**How, in the simplest way:** one file that describes a helper on Haiku, with leave to run `ph read` and nothing else, and one sentence in the instructions: "look at a screen through the helper `looker`". Claude Code has this already: `model: haiku`, a list of tools, and `omitClaudeMd: true` so that your long instruction file is not sent along. The simpler option is no helper at all. It costs about 4 dollars a day more and fills the context, so the file is worth it. Nothing needs to be built in ph.

## A2. What it still knows after the day is shortened

15 facts were spread over the 7 turns. 5 stood in the notes from the start. 5 were said as a rule or a task. 5 were only said in passing, such as "I am at the dentist from 15:30 to 17:00".

| | In the notes | Said as a rule or a task | Said in passing | All |
|---|---|---|---|---|
| Not shortened | 5 of 5 | 5 of 5 | 5 of 5 | 15 |
| After a compaction, with its notes at hand | 5 of 5 | 5 of 5 | 5 of 5 | 15 |
| The summary alone, by searching its text | 4 of 5 | 5 of 5 | 5 of 5 | 14 |
| **The long day, after a second compaction** | 5 of 5 | 5 of 5 | 5 of 5 | **15** |
| The second summary alone, by searching its text | 5 of 5 | 5 of 5 | 5 of 5 | 15 |
| The notes files of the long day, by searching their text | 5 of 5 | 5 of 5 | 3 of 5 | 13 |
| A fresh session with only the notes | 5 of 5 | 5 of 5 | 3 of 5 | 13 |

- **A compaction can be forced without a screen:** `/compact` as the message of `claude -p`. It is refused when commands are switched off with `--disable-slash-commands`, which cost the first try.
- **It wrote down more than it was told.** 3 of the 5 facts said in passing were in its notes. The 2 that a fresh session did not know were the blue theme and the dentist. It said "not known" and did not guess.
- **After the second compaction it opened no file.** All 15 answers came from the summary, in one request, although the facts were said before the first compaction and 5 turns of other work lay between.
- **A compaction costs 5 to 6 cents on Sonnet and 19 to 20 seconds.** It brought 192,560 tokens down to 6,715 of its own, and 113,136 to 6,369. With what Claude Code always sends that is about 27,000.
- **The same 2 facts are missing from the notes again:** the blue theme and the dentist. A summary keeps what was said in passing, the notes keep what was said as a rule or a task.
- **The day's file is written rarely:** in none of the 3 folders of the first round, and once in the long day, with 2 lines. In these trials it had no shell to ask for the time, which may be the reason.
- **A reminder was set in the session itself** ("I'll remind you at 19:53") and was gone when the process ended. It also wrote the task down, and only that survived. Version B forbids this kind of reminder, rightly.

**What it says about notes files:** the compaction alone was good on a short day and on a long one, also the second time. So the notes are not needed against compactions, as I had written before. They earn their place in 2 cases that a summary does not cover: a new conversation, and you reading and changing them.

**How far to trust it:** one run each, on Sonnet. The long day was shortened at 192,000 and at 113,000 tokens, which is the size of a real one. But the screens in it were noise, so the 15 facts had little to compete with. A real day has hundreds of small facts, and which of them go was not measured. Nor was a third compaction. The search for fact 1 had a mistake in its pattern ("merge" did not match "Merging"). I mended it after the runs and it changed 3 results from wrong to right.

## A3. One line from anywhere

Run with ph as it is, in a ph of its own, with a fake agent in the place of the global session.

| From where, and when | What happens today |
|---|---|
| A plain shell outside of ph | It arrives, and is headed "From a program outside of ph, not typed by the owner" |
| A shell in a pane of ph | It arrives, and is headed "From sh (pane S), not typed by the owner" |
| It is at work | "queued", and it is there when the turn ends |
| It asks something | Refused, nothing is typed, and the line is not kept |
| It is not open | Refused, "no such pane lead". The line does not start it |
| You want the answer | Nothing comes back. `ph wait lead --state done` and then `ph read lead` shows its screen |

**What is missing, in the order it would bother you:**

1. **A mark for your own words.** What you type in ph's own box could be marked as yours.
2. **There is no box for it.** The quick prompt starts a new agent each time and cannot be pointed at the global session.
3. **The answer does not come back to you.**
4. **It does not start by itself.**

**Recommended:** the quick prompt gets the global session as one more choice beside Claude, Codex and a shell. What you type in ph's own box could be marked as yours. The answer opens in the same popup, or as a notice if you have left. **The simpler option** is what exists: `C-a g`, type, `C-a g` back. It is enough for the first version if the 2 keys do not disturb you. Not built, and not sized.

## B. Memory, in the others and in ours

Read in our [knowledge base](../../../../../kb/index.md), which was brought up to date on 25 December, and in the pages linked below.

| | Loaded always | Opened on demand | Who writes | How it is kept small |
|---|---|---|---|---|
| **Hermes** | Who it is (`SOUL.md`), `MEMORY.md` (2,200 letters), `USER.md` (1,375), one project file | Search in all past talks, skills | You the first. The agent the two memory files | A hard limit. A full file refuses the write, and the agent has to shorten it |
| **OpenClaw** | Rules, voice, name, `USER.md` (4,000 letters), `MEMORY.md` | Notes of each day, by search | You and the agent | Cut when loaded, at 20,000 letters a file. It took its nightly clean-up out again |
| **Claude Code** | `CLAUDE.md` (advice: under 200 lines), the index of its own memory (200 lines or 25 KB) | One file for each remembered thing, the body of a skill | You the first, Claude the second | It is told to shorten the index. What is over is not loaded |
| **Codex** | `AGENTS.md`, 32 KiB in all, and a summary of its memories if switched on | The rest of its memories | You the first. A model in the background the second | What is not used drops out. The background step used up plan limits for some people |
| **Honcho** | What your program puts in | It answers questions about you | A model that infers | It goes over its own conclusions |
| **Karpathy's wiki** | Not said. The file with the rules of the wiki | `index.md` first, then its pages. `log.md` for what happened when | The agent writes all of it. You bring the sources and ask | A check now and then for contradictions, old claims and lone pages. The index does for about 100 sources |

**What they share:** little is loaded, a limit is stated, rules that you wrote stand apart from what the agent noticed, and the rest is found through an index or a search.

### Where the 5 files of version B come from

The names and the set are ours.

| File | Who has the like | Loaded by version B | Does it hold up |
|---|---|---|---|
| `CLAUDE.md` | All of them | Always | Yes |
| `rules.md` | Hermes and OpenClaw have `USER.md` | Always, with the state | Yes. It got both rules in the trial |
| `tasks.md` | Not in what I read as a loaded file. Hermes has a board, Gas Town a ledger | Always, with the state | Yes. It carried 4 of the 15 facts into a fresh session |
| `learned.md` | Claude Code and Hermes keep lessons, as memory or as skills | **Never,** though the design says all files are read at the start | Not as a file of its own. A lesson is a rule with a reason |
| `days/DATE.md` | OpenClaw has day notes, Karpathy one `log.md` | The last 12 lines of today | Not as it is. Nobody wrote it in the trial |

There is also a sixth, unnamed: Claude Code's own memory is on in that folder unless it is switched off. Then the same fact can stand in 2 places.

### Recommended: 3 files and a map

```mermaid
flowchart LR
    subgraph start[Loaded at the start and after a compaction, about 16 KB]
        A[CLAUDE.md, 8.6 KB<br/>what it is, and the map of your bases]
        R[rules.md, 2 KB at most<br/>your rules, and lessons with their reason]
        T[tasks.md, 3 KB at most<br/>now, next, waits for you, promises]
        S[The sessions, from ph, about 2.5 KB]
    end
    subgraph demand[Opened when a question needs it]
        L[log.md<br/>one dated line for each thing that happened or was said]
        B[briefs/NAME.md]
        K[Your knowledge bases, index first]
        P[STATUS.md of a project]
    end
    A -.-> K
    start -.-> demand
```

- **In bytes:** 16 KB is about 6,000 tokens, on top of the 19,000 of Claude Code itself. Our text runs at 2.7 bytes for a token (measured). 5,000 tokens more at the start would cost 0.25 to 0.50 dollars a day on Opus (worked out). So the limit is there to keep the rules followed, not to save money.
- **Limits as in Hermes:** over the limit it shortens the file. ph says so with the state and never cuts silently.
- **`learned.md` goes into `rules.md`,** and `days/` becomes one `log.md` that is searched and never loaded.
- **Claude Code's own memory is switched off in this folder,** so that there is one place, which you can open.
- **The simplest option of all** is no files of ours: `CLAUDE.md` and Claude Code's own memory. It would be less to keep. It was not enough for me because a list of open tasks that you also edit has no place in it. It was not tried.

## C. Other models

All read, nothing run.

| | Without a screen | On which plan | The catch |
|---|---|---|---|
| **Claude** (`claude -p`) | Yes | A subscription plan. The notice of 7 October says it still draws from the plan's limits | A later version may start in a bare mode, which cannot use the plan |
| **Codex** (`codex exec`) | Yes, resumable, reads only unless told more, answers in a given form | It uses the saved ChatGPT login. The price page lists it for Plus, Pro and Business | OpenAI calls an API key "the right default for automation". Limits are shared with other Codex use |
| **Copilot** (`copilot -p`) | Yes | AI credits of a Copilot plan, by tokens | Each use counts against the credits |
| **A local model** (Ollama) | Through Copilot's own setting for another provider | None, it runs on the Mac | Loads the Mac. It must be able to call tools |
| **An OpenAI-compatible endpoint** | The same setting in Copilot, or a small program | Whoever runs the endpoint | Claude Code does not support models that are not Claude, by its own documentation |

**Recommended: Claude only for the first version.** The cheap place is taken: Haiku 5.5 costs 0.10 dollars for a million tokens, so another maker's small model could save cents a day and would bring a second login, a second way to fail and a second place that sees your screens.

**The one place where another model is worth it later:** a second opinion on finished work. Codex reads the change of a worker and says what is wrong. A model of another maker does not share the blind spots of the first, 8 of 10 tools believed a worker that said "done", and `codex exec` cannot write unless told to. It needs no code: the global session starts it as it starts any session.

## What remains to be run

Runs 1 and 3 of the first version of this page are done. These 3 were left out on purpose. Nothing here starts without a word from you.

| | What | Runs | What it would answer |
|---|---|---|---|
| 1 | One turn, 65 minutes of nothing, one turn | 2 on Sonnet | Whether a pause really writes everything again, which the documentation says |
| 2 | The rest of the 12 turns in both arrangements | 13 on Sonnet | Firmer numbers for a turn. The least useful |
| 3 | A real Claude in the place of the global session gets a line by `ph tell` that quotes you | 2 on Sonnet, in a ph of its own | Partly answered since: a worker refused an answer that came by `ph tell`, until its sender explained itself. See [q2-q3-holding-sessions.md](q2-q3-holding-sessions.md) |

I would run none of them now. A real day with the global session tells more.

## For you to decide

1. **3 files in place of 5** (`rules.md`, `tasks.md`, `log.md`)? I recommend yes.
2. **A helper on Haiku for screens,** and compaction at 100,000 tokens? I recommend yes to both.
3. **Claude only in the first version?** I recommend yes.

## Sources

Read on 26 December 2026 by plain fetch. No page needed a browser.

- Claude Code: [prompt caching](https://code.claude.com/docs/en/prompt-caching), [memory](https://code.claude.com/docs/en/memory), [running without a screen](https://code.claude.com/docs/en/headless), [subagents](https://code.claude.com/docs/en/sub-agents), [gateways](https://code.claude.com/docs/en/llm-gateway).
- Anthropic: [prices](https://platform.claude.com/docs/en/about-claude/pricing), [`claude -p` on a plan](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan).
- [Karpathy's note on a wiki kept by a model](https://gist.github.com/karpathy/442a6bf555914893e9891c11519de94f).
- Codex: [without a screen](https://learn.chatgpt.com/docs/non-interactive-mode), [login for automation](https://learn.chatgpt.com/docs/auth/ci-cd-auth), [plans](https://learn.chatgpt.com/docs/pricing). For `AGENTS.md` and its limit only a search summary of [the page](https://learn.chatgpt.com/docs/agent-configuration/agents-md) was read.
- [Copilot in the terminal](https://docs.github.com/en/copilot/concepts/agents/copilot-cli/about-copilot-cli).
- Hermes, OpenClaw, Honcho and Codex's memories: our pages in `kb/projects/`, read on 25 December, not read again at the source.
- Ours: `src/lead.md`, `src/lead.rs`, `features.md`, `research/desk-research.md`.

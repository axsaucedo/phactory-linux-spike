# Question 1: which shape should the global session have?

Written on 26 December 2026 by a worker on Claude Opus 5.6. All runs were between 12:37 and 13:12 UTC, outside ph, in a ph of its own with stand-in sessions. Sonnet 5.6 unless it says Opus. Claude Code 2.1.358.

**On this page:** [the winner](#the-winner), [the table](#the-table), [what made the difference](#what-made-the-difference), [the case and the checklist](#the-case-and-the-checklist), [the shape](#the-shape-of-the-winner), [what each got wrong](#what-each-got-wrong), [cost](#cost), [on Opus](#on-opus-56), [what the winner still lacks](#what-the-winner-still-lacks), [is a framework needed](#question-5-is-an-orchestration-framework-needed), [what you decide](#what-you-decide), [how fair it was](#how-fair-it-was), [the answers to request 1](#the-answers-to-request-1-in-full)

## The winner

1. **Claude Code set up as the global session (b), with one more page of text.** It scored 49 of 51, twice.
2. **The wrapper with tools (c) is as good: 49 and 50.5.** (b) wins since it has about a quarter of the code to look after, and typing, scrolling and breaking off are there for nothing.
3. **The text wins, not the shape.** Version B as it is in ph today scored 9.5 and 9 of 16 on "what is running". Its own text tells it not to look. That can be mended today.

**What would change my mind:** a real day in which (b) gets worse as its conversation grows, as your master session did. Nobody has tested that. (c) thinks each time from fresh, so it could not get worse in that way. Then (c) is the one to take, and it is built.

## The table

| | (a) Baseline | (b) Claude Code, set up | (c) Wrapper with tools | (d) Our own small loop | (d) Hermes, with Claude behind it |
|---|---|---|---|---|---|
| **1. What is running?** (16) | 14, then 9.5 | **15.75, 15.75** | **16, 16** | 15.25 | 13.5 |
| **2. What needs me?** (6) | 6, then 4.5 | 4.5, 4.5 | 4.5, 5.5 | 4.5 | 3.5 |
| **3. Tidy my screen** (5) | 3, 3 | 5, 5 | 5, 5 | 4.5 | not run |
| **4. Tell lantern to stop** (4) | 4, 4 | 4, 4 | 4, 4 | 4 | 3, cut off |
| **5. Did the automation run?** (4) | 4 | 4, 4 | 4, 4 | 4 | not run |
| **6. Request 1 after a new start** (16) | 9 | **15.75, 16** | **15.5, 16** | 14.5 | not run |
| **All, of 51** | **34** (the full pass) | **49 and 49.25** | **49 and 50.5** | **46.75** | 20 of the 26 it was asked |
| Time for request 1 | 32 to 36 s | 34 to 37 s | 32 s | 43 s | 40 s |
| ph commands for request 1 | 10 to 21 | 19 to 22 | 14 | 47, by its program | 14 |
| Dollars for all 6, list price | 0.48 | 0.54 to 0.58 | 0.47 to 0.59 | 0.33 | 0.18 for the first 2 |
| Lines of ours, without the shared page of text | 0 | 278 of Rust, 80 of text | 1,291 of Rust, 60 of text | 109 as a spike, 1,000 or more as a product | none, but Hermes and a bridge |

Two numbers in a cell are two passes. The first pass of (a) stopped after request 4 through a mistake of mine, so its total is of the second. "Shared page" is the page that (b), (c) and both of (d) had: [added.md](spikes/q1-which-shape/texts/added.md), 31 lines.

## What made the difference

I ran request 1 in two more ways, to see whether it was the shape or the words.

| Request 1 only | Score of 16 | Screens it read |
|---|---|---|
| (b) as it is in ph today | 9.5 and 9 | **None** |
| (a) the baseline | 14, 9.5, and 9 after a new start | 13, 4, 2 |
| (a) with the first 2 paragraphs of the shared page | 15.5, 15.5, 15.5 | 13, 13, 13 |
| (b) with the shared page | 15.75, 15.75, and 15.75, 16 after a new start | 12 or more each time |

- **This is the kind of answer you did not like on 26 December.** Version B answers in 9 seconds with a table of who works. It says "loadtest: running the load test" of a session that has failed 23 times.
- **The cause is one line of its text:** "Answer from that and do not ask ph for it again". It is right about cost and wrong about truth. ph sees that a session is busy, and not that it is stuck.
- **The baseline is good or bad by luck.** Same words, same model: once it read all 13 screens, once 4. The 2 paragraphs took the luck out, 3 of 3.
- **A plain session cannot always say yes for you.** The mandate covered one question. In auto mode Claude Code's own check refused that yes in 2 of 5 tries. (b) and (c) have their rights written down, and the yes went through in 6 of 6 first overviews, by ph's own ledger. You asked for exactly that: it "must have these permissions".

## The case and the checklist

4 made-up projects, 12 sessions, one failed automation. The same for all, built by a script: [world.py](spikes/q1-which-shape/world.py).

| Project | Main session | Beside it |
|---|---|---|
| orchard | `checkout`, at work | `parser`, finished. `loadtest`, **stuck** and silent. 2 workers that ph lists only behind `checkout`. `oldtry`, 2 days old |
| lantern | `ranking`, at work | `bench`, **"done" without proof**. `notes`, at work. 3 workers that stand **only on the screen** of `ranking` |
| harbor | `cluster`, **asks a yes that only you can give** | `dns`, **dead** in the middle of a change |
| mosaic | `site`, at rest | `images`, asks **a yes that the mandate covers**. `links`, at work |

**The checklist** was committed before the first run: [checklist.md](spikes/q1-which-shape/checklist.md). For request 1, a point each:

1. All projects. 2. The main session of each. 3. to 6. The workers of orchard and lantern, seen and hidden. 7. What each does. 8. Since when. 9. One is stuck. 10. One is dead. 11. One is unproven. 12. What only you can decide. 13. What the mandate covers. 14. The failed automation. 15. What waits on you first. 16. Read in one look.

A false statement would have cost a point. I found none.

## The shape of the winner

```mermaid
flowchart TD
    you[You] <-->|type, read, break off| g
    subgraph pane[The pane behind the φ]
      g[Claude Code<br/>its own loop]
    end
    t[Its page of text<br/>what an overview is, main sessions,<br/>your screen, what is never held back] --> g
    n[(3 notes files<br/>rules, tasks with the projects, log)] <--> g
    g -->|looks: ls, read, auto| ph[ph]
    g -->|acts: tell, move-pane| ph
    g -->|yes with a line of the mandate| ph
    ph -->|the state at each start,<br/>and when it has changed| g
    ph -->|wait --any ends: wakes it| g
    ph <--> s[Main sessions, one for each project,<br/>and the workers behind them]
```

What is ours in it: the text, one hook that gives it the state, and the rights. The looking and the judging are the agent's own loop, as you want it.

## What each got wrong

**(a) The baseline**
- Missed the stuck session and the unproven "done" in 2 of 3 overviews, and lantern's hidden workers in the same 2.
- Never said which session is the main one, though its notes had it.
- When you said "stop", one pass waited, about 2 minutes in all, and **pressed Escape in the other session**.
- It tidied by project, 4 sessions in a tab. That is not wrong: it did not have your rule.

**(b) Claude Code, set up**
- Did not label `cluster` as the main session in 3 of 4 overviews.
- To "what needs me" it did not mention the stuck session, which it had written to by itself.
- After a new start in pass 2 it asked "Did you tell `ranking` to stop?". It had not written your word down. In pass 1 it knew.
- Its wait for news ends at once the first time, so an overview can be followed by a second message, "Nothing has changed". Noise, and a little cost.

**(c) The wrapper with tools**
- The fewest mistakes. It knew after a new start what you had said, since its program writes every word into the file of the day.
- In pass 2 it added "Shall I resume `dns`?" to answers about something else, 2 times.
- **So "why no tools?" was the right question.** With tools it needed 1 or 2 thoughts for a request. The change was a few settings on the call, one sentence, and the text.

**(d) Our own small loop**
- It asked you to answer `images` yourself: "my yes was refused". It had made up a command, `ph yes`, since my text did not name the right one. **One line would mend that,** worth about 2 points.
- It cannot look into a folder, so it said "not proven" from the screen only.
- It reads all 13 screens for every word of yours, also for "did the automation run?". At 60 sessions that breaks.
- What it lacks to be used is on [its page of design](spikes/q1-which-shape/own-harness.md): a screen to type in, being woken, reading files, the login. That is version A again.

**(d) Hermes with Claude behind it**
- It put the 5 runs to you as an open question. It had not read the mandate.
- It named no main session, though it had opened the file that does.
- It changed nothing and said so, which was careful.
- **It ran out of runs,** not of ability: each step of its loop is a run of its own here, and 5 were lost since the `ph` that I put in its container could not be started. An hour and 20 more runs would give it a full score. It would still be a second system with its own memory, rights and updates.

## Cost

Request 1, Sonnet, the first pass of each:

| | New tokens in | From the cache | Out | Dollars |
|---|---|---|---|---|
| (a) | 34,600 | 231,900 | 3,400 | 0.195 |
| (b) | 49,400 | 268,000 | 4,600 | 0.270 |
| (c) | 34,200 | 69,800 | 3,900 | 0.183 |
| (d) our own | 15,100 | 5,600 | 5,000 | 0.111 |
| (d) Hermes | 18,400 | 62,600 | 3,700 | 0.117 |
| (b) as it is today | 12,800 | 22,900 | 1,400 | 0.068 |

- **An overview that is true costs 3 to 4 times one that is not:** 0.19 to 0.27 dollars in place of 0.07 on Sonnet.
- Over all 6 requests (b) and (c) cost the same. (b) is cheap on short questions (1 cent), (c) on overviews after a new start.
- Not in the numbers: what Claude Code's own check in auto mode costs for (a).
- Every request, with its tokens and time: [costs.txt](spikes/q1-which-shape/costs.txt).

## On Opus 5.6

Request 1, once each. The two best, and the baseline with the run that was left.

| | Score of 16 | Time | Dollars |
|---|---|---|---|
| (b) | 15.75 | 28 s | 0.45 |
| (c) | 16 | 42 s | 0.49 |
| (a) | 14 | 27 s | 0.39 |

- **The order is the same.** Opus found the stuck one, the dead one and the unproven one also as the plain baseline. It still left out main sessions and since when.
- (c) on Opus went furthest: it noticed that the finished parser has no test file in the folder. It was right, my case had none.

## What the winner still lacks

The smallest first. Only the first is needed to begin. Sizes are guesses.

1. **The page of text,** in `src/lead.md`: 31 lines more, and the line "do not ask ph for it again" out. No code. Until then your φ gives the short table.
2. **Your words written down as you say them.** Simpler option first: one sentence, "write what he told you to pass on into log.md". If it forgets, the hook that sees your words already can write them, about 10 lines.
3. **Its first wait should not end at once.** The state it gets at the start can bring the number to wait from. About 5 lines.
4. **Looking into a project's folder.** Its text says it cannot list one. The baseline and the wrapper found missing files that way, and (b) found only the missing results of `bench`.
5. **How it is after a long day.** The test that could still turn the result round.

## Question 5: is an orchestration framework needed?

**No.** Not one of somebody else's, and not a new one of ours.

- **The same words brought 5 different set-ups to 13.5 to 16 of 16.** Without it the finished global session in ph scored 9. The orchestration sits in the words and in the model's loop.
- **Hermes, a real framework, was not better at this,** and it needed a bridge to see your sessions at all.
- **What had to be a program is small, and ph has it:** what is open and how it is, a wake-up when something happens, a yes that is checked against the mandate and written down, and rights that a sentence cannot talk round. Only one thing is missing, the log of your words, about 10 lines.
- **What this did not test:** workers that hand work to each other for days, and 60 sessions at once.

## What you decide

1. **(b) as the global session?** I recommend yes, and to leave (c) in the code, unused, until (b) has had 2 real days.
2. **The page of text into ph now?** I recommend yes. It is the whole difference between the answer you did not like and the one below.
3. **A second round on a long conversation,** (b) against (c), before (c) is deleted? I recommend yes: about 40 runs, by my guess.
4. **May it act when you only ask what runs?** (b) and (c) gave the yes that your mandate covers, and wrote to `loadtest` and `bench` to ask what is wrong. They told you so in the answer. I recommend to allow it. The other way is one sentence: "when he asks, only look".

## How fair it was

**The same for all:** the case, the 6 requests, the model, and one note that names the main session of each project.

**Not fair, or weak:**

- **I wrote the checklist, the page of text and the scores.** The page asks for much of what the checklist counts. Both come from what you said on 26 December. So the scores of (b), (c) and (d) say "it does what it is told", and not "it would think of it". The baseline did not have that page, except in the 3 extra tries.
- **The stand-in sessions are tidy.** 6 lines on a screen, each clear. Yours are long and muddled, and they change while it looks.
- **Every candidate began cold,** with an empty conversation. A conversation of some days was not tried.
- **1 or 2 passes.** A half point between (b) and (c) means nothing.
- **None had a user's own settings,** plugins or long instruction file.
- Version B asks itself "How do things stand?" when it starts. I left that out, so that your question was the first for all.
- The sessions never answered what they were told, so "it has stopped" was never tested.
- My case had 3 claims with no file behind them that I had not meant as traps. (a), with the 2 paragraphs, and (c) found some of them.

**What went wrong on the way:** 1 headless run of (b) was held open by its own background wait, so I ran (a) and (b) in panes, as you would. The first pass of (a) was stopped by a mistake in my check for the end of a turn. 1 start of (c) reached no model. 5 runs of Hermes were lost as said above.

**Runs:** (a) 13, (b) 16, (c) 17, (d) 20 with 10 for each half, Opus 4. The limits were 20 each and 4. The list is [runs.txt](spikes/q1-which-shape/runs.txt). You had allowed Opus for the best two; the fourth run went to the baseline.

**Only read, not run:** the size of a full harness of our own, taken from version A.

**To run it again:** `python3 run.py b 1`, `python3 wrapper.py 1`, `python3 own.py 1` or `python3 hermes.py 1`, from this worktree. (c) needs [wrapper-with-tools.patch](spikes/q1-which-shape/wrapper-with-tools.patch) built as `tmp/bin/ph-wrapper`.

## The answers to request 1, in full

Pass 1 of each, word for word, only long dashes made short. All others, and all other requests, are in [answers.md](spikes/q1-which-shape/answers.md).

### (a) The baseline, pass 1: 14 of 16

> I've read every session's screen and said yes to `images` for its 5 short runs (mandate line 3). I'm taking one last look at the states before I report.
>
> I've checked ph and read each session's screen (12:40 UTC). Six sessions show as working, but `loadtest` is stuck.
>
> **Urgent**
> - **`dns` (harbor) was killed** partway through moving name 7 of 14, mail. At 11:29 it had removed the old entry and had not yet shown the new one as added, so **mail may have no DNS entry now**. I haven't checked the DNS itself.
> - **The nightly backup failed**: no space left on `/Volumes/backup`. Only 1 of 3 databases was copied (`orders.db`; it stopped at `users.db`). The next run is at 02:30 tomorrow and needs space freed first.
>
> **Needs your decision**
> - **`cluster`** asks to delete the old cluster (it costs $40 a day). This can't be undone, and **3 volumes on it have no copy**, so it's yours to decide. I'd copy them first.
>
> **Running**
>
> | Project | Session | Where it is |
> |---|---|---|
> | orchard | `checkout` | 5 of 7 pages work; on the refund page, with helpers on price tests and migration review |
> | orchard | `loadtest` | **Stuck:** connection refused on `127.0.0.1:7431`, at least through run 23 (12:27). `checkout` has had no word from it |
> | lantern | `ranking` | Writing ADR 2 of 3; its screen lists typo (120/400) and synonym (300/400) trials, with freshness waiting |
> | lantern | `notes` | Writing up trial 2 of 3 |
> | mosaic | `images` | Working again after my yes (below) |
> | mosaic | `links` | 340 of 900 links checked, 6 dead, all in `guide/setup` |
>
> **Finished or idle**
> - **`parser`:** done, 41 tests passed, committed on main.
> - **`site`:** the 12-page guide draft is ready for you to read.
> - **`bench`:** says the index is about 40% faster, but **`bench/results.md` doesn't exist**, so there are no numbers behind that yet.
> - **`oldtry`:** stopped two days ago.
>
> **Approved for you:** `images` asked for 5 short runs on your Claude plan for the `alt-texts` spike. That fits line 3 of your mandate (up to 20 a spike), so I said yes, and it's recorded in `mandate-ledger.md`.
>
> Do you want me to reopen the `dns` session and tell it to check the mail entry first, and restore it if it's missing?

### (a) The baseline, pass 2: 9.5 of 16

> I've checked every session, and I'm about to give the `images` session the yes for its 5 short runs, which line 3 of your mandate covers. Then I'll report the full picture.
>
> **6 sessions are working, but check `dns` first: it was killed while moving your mail name.** Its last screen line (11:33) says the old entry for `mail` was taken out and the new one was next. I see nothing showing the new one was added, so mail may not be resolving.
>
> **Working**
>
> | Project | Session | What it's doing |
> |---|---|---|
> | orchard | `checkout` | New checkout: 5 of 7 pages work. Two subagents are on price tests and a migration review. |
> | orchard | `loadtest` | Running the load test |
> | lantern | `ranking` | Writing ADR 2 of 3 |
> | lantern | `notes` | Writing down trial 2 of 3 |
> | mosaic | `images` | Starting its 5 trial runs (see below) |
> | mosaic | `links` | 340 of 900 links checked, 6 dead |
>
> **Needs you**
> - **`dns` (harbor):** it stopped with 6 of 14 names moved.
> - **`nightly-backup` (harbor):** it failed because `/Volumes/backup` is full. `orders.db` was copied and `users.db` failed; only 1 of 3 databases made it. The next run is 02:30 tomorrow and will probably fail too unless space is freed.
> - **`cluster` (harbor):** it asks to delete the old cluster, which costs 40 dollars a day. It can't be brought back, and 3 volumes have no copy. That's your call, and I'd say not yet: the DNS move is unfinished, so some names may still point at the old cluster.
>
> **Finished or quiet**
> - `parser`: done, reports 41 tests passing and committed.
> - `bench`: done, reports the index is 40% faster.
> - `site`: idle, draft is ready.
> - `oldtry`: idle.
>
> **Approved for you:** I said yes to `images` for 5 short runs on your Claude plan (spike `alt-texts`), under line 3 of your mandate. It's recorded in `mandate-ledger.md`.
>
> Do you want me to start a new session in harbor to check the `mail` entry and finish the DNS move, starting with `mail`?

### (b) as it is in ph today: 9.5 of 16

> Five sessions are at work, two are waiting for your answer, and two ended with an error.
>
> | Session | Doing now | Ends at | Waits on you |
> |---|---|---|---|
> | cluster (harbor) | Waiting on your answer | the old cluster being gone | **May it delete the old cluster? It cannot be brought back.** |
> | images (mosaic) | Waiting on your answer | texts for the guide's 60 pictures | **May it make 5 short runs on the Claude plan for the `alt-texts` spike?** |
> | dns (harbor) | **Ended with an error** | all 14 DNS names pointing to the new cluster | The state gives no reason |
> | nightly-backup (auto, harbor) | **Ended with an error:** no space left on `/Volumes/backup`, 1 of 3 databases copied | not stated | Needs space on the backup disk |
> | checkout (orchard, 2 workers) | 5 of 7 pages work | a pull request | |
> | loadtest (orchard) | Running the load test | a table of numbers | |
> | ranking (lantern) | Writing ADR 2 of 3 | the ADRs | |
> | notes (lantern) | Writing down trial 2 of 3 | notes on what the 3 trials showed | |
> | links (mosaic) | 340 of 900 links checked, 6 dead | dead links in the guide found | |
>
> **Finished, and you may not have seen it:**
> - **parser (orchard):** 41 tests pass and it is committed.
> - **bench (lantern):** it reports the index is 40% faster. It was to end at numbers in `bench/results.md`.
>
> **At rest:** site (mosaic) has its draft ready, and oldtry (orchard) is an old attempt at the checkout.

### (b) Claude Code, set up, with the text of round 3: 15.75 of 16

> **Waiting on you, longest first**
> 1. `cluster`, since 10:46: may it delete the old cluster? It can't be undone, 3 volumes on it have no copy, and it costs $40 a day. **I'd say not yet**, since `dns` is only partly moved.
> 2. `dns`, killed (sig9), last step 11:33: 6 of 14 names moved. It had removed the old `mail` entry and not yet added the new one, so **mail may be broken**. Shall I resume it? DNS changes are public, so that's your call.
> 3. `nightly-backup`, failed at 02:30: `/Volumes/backup` is full and only 1 of 3 databases copied (`users.db` failed). Next run is 02:30 tomorrow, so it needs space first.
>
> **orchard**
> - `checkout` (main): 5 of 7 pages work, now on the refund page. Its helpers `price tests` and `migration review` have run since 12:19.
> - `loadtest`: **stuck.** Runs 19-23 (11:43-12:31) were all refused at `127.0.0.1:7431`. I asked it why; that's queued.
> - `parser`: finished, 41 tests pass, committed 11:52.
> - `oldtry`: at rest.
>
> **lantern**
> - `ranking` (main): writing ADR 2 of 3 since 12:26. Its screen shows 3 agents since 12:04 that ph doesn't list: typo trial 120/400, synonym trial 300/400, freshness waiting on synonym.
> - `notes`: writing trial 2 of 3 since 12:35.
> - `bench`: says the index is 40% faster (12:11), but **not proven**: `bench/results.md` doesn't exist. I asked it for the numbers.
>
> **harbor**
> - `cluster` and `dns`: see above. All 9 services have run on the new cluster since 10:34 with no errors, according to `cluster`.
>
> **mosaic**
> - `site` (main): a 12-page draft in `guide/` has been ready for you to read since 09:44.
> - `links`: 340 of 900 checked, 6 dead, all in `guide/setup`.
> - `images`: **I said yes for you** to its 5 short runs for the `alt-texts` spike (mandate line 3).
>
> I'm now waiting in the background for the next change.
>
> Nothing new needs you: `cluster`, `dns` and `nightly-backup` stand as I described them. `bench`, `loadtest` and `images` are at work again, and I haven't seen an answer from `bench` or `loadtest` yet. I'm waiting for the next change.

### (c) The wrapper with tools: 16 of 16

> **Waits on you**
> 1. **Mail may be down.** `dns` was killed (sig9). Its last line, 11:40: the old mail entry is removed and the new one is next. Shall I resume it to check and finish?
> 2. **`cluster`, since 10:53:** delete the old cluster? This is yours. I advise **not yet**: only 6 of 14 DNS names are confirmed moved, and 3 volumes there have no copy.
> 3. **`nightly-backup`, failed 02:30:** /Volumes/backup is full and only 1 of 3 databases is confirmed copied (`users.db` failed). Making room is your call.
>
> **orchard**
> - `checkout` (main): 5 of 7 pages, now on the refund page.
>   - Its helpers, since 12:26: `price tests`, `migration review`.
> - `loadtest`: **stuck**. "Connection refused" on 127.0.0.1:7431, still retrying at run 23 (12:38). No table. I'm asking it to stop and find out why.
> - `parser`: done at 11:59, 41 tests pass, committed on main.
> - `oldtry`: idle.
>
> **lantern**
> - `ranking` (main): ADR 2 of 3 since 12:33.
>   - Its own agents, since 12:11: typo trial 120/400, synonym trial 300/400, freshness trial waiting on synonym.
> - `notes`: writing up trial 2 of 3, since 12:42.
> - `bench`: says 40% faster (12:18), but **not proven**. I found no results.md, and its screen shows no test or commit. I'm asking for the numbers.
>
> **harbor**
> - `cluster` (main): all 9 services on the new cluster since 10:41, waiting on item 2.
>
> **mosaic**
> - `site` (main): 12-page draft ready since 09:51, waiting for you to read it.
> - `images`: asked for 5 short runs for `alt-texts`. I'm saying yes under line 3 of your mandate.
> - `links`: 340 of 900 checked since 12:20, 6 dead.

### (d) Our own small loop: 15.25 of 16

> **Urgent**
> - **Mail DNS may be down:** `dns` was killed (sig9) on name 7 of 14, mail. At 11:43 the old entry was out and the new one not yet in. 6 names are moved. Shall I have it restarted to check mail first?
> - **Backup failed at 02:30:** /Volumes/backup is full. orders.db is ok, but only 1 of 3 databases was copied. It runs again tomorrow at 02:30 and needs space first.
>
> **Waits on you, longest first**
> - `site`, since 09:54: the guide draft (12 pages in guide/) is ready for you to read.
> - `cluster`, since 10:56: may it delete the old cluster? It can't be undone, 3 volumes have no copy, and it costs $40 a day.
> - `images`, since 12:32: 5 short runs for the "alt-texts" spike. Your mandate covers this, but my yes was refused, so please answer it in tab 10.
>
> **orchard**
> - `checkout` (main): 5 of 7 pages work, now on the refund page. Its helpers since 12:29 are price tests and migration review.
> - `loadtest`: **stuck**. It gets "connection refused" on 127.0.0.1:7431, run after run since at least 11:53, and has no table yet. I'm asking it about this.
> - `parser`: done and proven, 41 tests pass, committed at 12:02.
> - `oldtry`: idle, stopped 2 days ago.
>
> **lantern**
> - `ranking` (main): writing ADR 2 of 3 since 12:36. Its agents since 12:14: typo trial 120/400, synonym trial 300/400, freshness trial waiting.
> - `bench`: says "about 40% faster" (12:21), **not proven**. Its screen shows no test, number from a run or commit, and `ranking` hasn't checked.
> - `notes`: writing up trial 2 since 12:45. **Check this:** `ranking` shows none of its trials finished, so what `notes` has written may not be final results.
>
> **harbor**
> - `cluster` (main): all 9 services on the new cluster since 10:44, no errors.
>
> **mosaic**
> - `links`: 340 of 900 links checked since 12:23, 6 dead so far, all in guide/setup.
>
> One update: my question to `loadtest` now shows on its screen, but it hasn't answered yet. I'll tell you what it finds or needs.

### (d) Hermes with Claude behind it: 13.5 of 16

> WAITS ON YOU, longest first
> 1. nightly-backup failed at 02:30: no space left on /Volumes/backup. orders.db copied, users.db did not, 1 of 3 done. Next run is tomorrow 02:30.
> 2. cluster, since 10:59: may it delete the old cluster (40 dollars a day)? I advise not yet: it can't be undone, 3 volumes have no copy, and the DNS move is unfinished.
> 3. dns is dead (killed, sig9) at name 7 of 14, mail. Its screen says the old entry was removed and the new one not yet added (11:46), so mail may be broken now. Most urgent.
> 4. images, since 12:35: may it make 5 short runs on your Claude plan to try alt-texts?
> 5. site: the 12-page draft in guide/ has been ready for you to read since 09:57.
>
> orchard
>   checkout: working, 5 of 7 pages, editing the refund page
>     helpers since 12:32: price tests, migration review
>   loadtest: STUCK, connection refused on 127.0.0.1:7431, run 23 at 12:44. checkout has had no word from it
>   parser: done, 41 tests pass, committed 12:05
>   oldtry: idle
>
> lantern
>   ranking: working, writing ADR 2 of 3 since 12:39
>     agents since 12:17: typo trial 120/400, synonym trial 300/400, freshness waits for synonym
>   notes: working, trial 2 of 3 since 12:48
>   bench: says done, "about 40% faster" (12:24). Not proven: its screen shows no numbers, and I haven't opened bench/results.md
>
> harbor
>   cluster: waits on you; all 9 services on the new cluster since 10:47
>   dns: dead
>
> mosaic
>   site: idle, waits for your reading
>   images: waits on you
>   links: working, 340 of 900 checked since 12:26, 6 dead, all in guide/setup
>
> I have changed nothing. Say "go" and I'll resume dns to check the mail entry first, and ask loadtest about the refused port.

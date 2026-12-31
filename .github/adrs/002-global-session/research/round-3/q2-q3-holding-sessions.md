# Questions 2 and 3: how sessions are held, and what happens to idle ones

Written on 26 December 2026 by a worker on Claude Opus 5.6. All runs were on Sonnet 5.6, between 11:47 and 12:14 UTC, outside ph, with a ph of its own and throwaway repositories. Claude Code 2.1.358.

**On this page:** [the answer](#the-answer), [the rule](#the-rule-6-lines), [the 6 ways side by side](#the-6-ways-side-by-side), [what each showed](#what-each-showed), [idle sessions](#idle-sessions), [what a stopped session leaves running](#what-a-stopped-session-leaves-running), [the simpler option](#the-simpler-option), [what to mend in ph](#what-to-mend-in-ph), [what you decide](#what-you-decide), [what was run and what was only read](#what-was-run-and-what-was-only-read)

## The answer

1. **A main session: in a pane.** It was the only way in which you see it, are asked with the question on the screen, can answer from another session, and have it back by itself after a restart of ph.
2. **A worker: in a pane too,** on the `background` tab. The exception is work that must go on through a restart of ph: that goes into Claude's own background (`claude --bg`), started inside a worktree and told not to push. Headless (`claude -p`) is only for one question with one answer.
3. **An idle session is left alone, and later stopped and resumed.** Left idle and resumed both knew 8 of 8. A fresh one with a handover knew 7 of 8. So a handover is for a new start, not for a stop.

```mermaid
flowchart TD
    G[Global session] -->|starts or resumes, in a pane| M[Main session of a project]
    M --> Q{Must it go on through<br/>a restart of ph?}
    Q -->|no, the normal case| P[Worker in a pane,<br/>on the background tab]
    Q -->|yes| B[Worker in Claude's background,<br/>inside a worktree, told not to push]
    M -->|one question, one answer| H[claude -p]
    P -->|ph wait ends: done or asks| M
    B -->|its list says blocked or done| M
    M -->|ph wait --any| G
    M -->|idle for days, nothing behind it| S[Stopped]
    S -->|you go on: same conversation| M
    S -->|new work: reads the handover| N[Fresh main session]
```

## The rule, 6 lines

For the instructions of the global session. It takes the rule of question 10 and changes what the runs showed.

```markdown
1. A project has one main session, in a pane. `projects.md` names it.
2. He says something about a project: go to its main session. If it is stopped, resume the same conversation.
3. Start a new one only for new work, or if the old one cannot be resumed. If something is open, the old one first writes HANDOVER.md, 25 lines at most, with what he said that stands nowhere else.
4. Idle is: its turn is over, he has seen the result, it needs nobody. ph shows it, nothing is marked.
5. Stop it after 3 days idle, and only if no worker and no command runs behind it. Else name what runs, and ask him.
6. After a restart of ph, each session first looks what became of its workers and commands. Those in its own shell have ended.
```

## The 6 ways side by side

The job: 2 small changes with a commit each, a clock left running in the background, a suite of 1 minute, and one thing that it had to ask about. The main sessions got it from me, in your place. The workers got theirs from a real main session on Sonnet in a pane, which wrote the briefs and answered the questions itself.

| | Seen from another session | Asks | Answered from another session | Its starter ends | ph restarts |
|---|---|---|---|---|---|
| **Main, pane** | Yes, `ph ls`, `ph read` | `blocked`, with the question and its choices | Yes, by keys. `ph tell` refuses an open question | I started it from outside, so not tried | Back by itself, same conversation. Its clock had ended |
| **Main, headless** | No. Its pane says `none` | The turn ends, the question is in the answer file | Yes, with a second command | **Ended with it,** in spite of `nohup` | Not reached |
| **Main, background** | Yes, `claude agents`, `claude logs` | `blocked`, "input needed" | Yes, after opening it in a pane | Goes on | Goes on, its question still open |
| **Worker, pane** | Yes | In plain words, so ph said `done` | Yes, but **it did not accept the first answer** | Not tried | Not tried while it worked |
| **Worker, headless** | Only as a process | As above | Yes | **Ended with it, 2 of 2** | **Ended, 2 of 2, nothing committed** |
| **Worker, background** | Yes | In plain words, and the list said `blocked` | Yes, in a pane | Goes on | **Goes on, finished 1 minute later** |

For the headless and the background worker, the last two columns are one event: I stopped ph, and their starter lived in it.

| | Stop it | Memory | Tokens before the first word | The job at list prices | How the starter learned |
|---|---|---|---|---|---|
| **Main, pane** | `ph close` | 68 MB at the start, 85 to 95 later | 29,600 | 0.09 dollars | `ph wait` |
| **Main, headless** | A signal (not tried) | 50 to 55 MB, and none between turns | 19,200 | 0.10, not finished | The command ends |
| **Main, background** | `claude stop` | 85 MB, and 20 for its helper program. 34 more while open in a pane | 31,300 | 0.12 | By asking the list again and again |
| **Worker, pane** | `ph close` | 93 MB | 37,200 | 0.14, with the misunderstanding | `ph wait` in the background woke it, 3 of 3 |
| **Worker, headless** | A signal (not tried) | Not measured | 19,300 | 0.08, not finished | The command ended and woke it |
| **Worker, background** | `claude stop` | Not measured | 30,100 | 0.12 | It wrote itself a loop that asked every 3 seconds |

Headless starts with 10,000 tokens less. In dollars that is 4 cents once on Sonnet, and nothing to decide on.

## What each showed

**In a pane, the main session did all of it.** The question stood in `ph ls` with its text and the 3 choices it proposed. The answer went in by keys. A new folder first asks whether you trust it, and ph shows that as `blocked` too.

A worker may refuse an answer that did not come from the person; the brief should say who started it.

**A question in plain words looks finished in ph.** With Claude's question tool a pane is `blocked`. If it simply writes the question and ends its turn, ph says `done`. The main session noticed since it read the screen. You would see green.

**`nohup` does not protect Claude.** I closed a pane with 3 programs in it: a plain `sleep` under `nohup` went on, a Claude under `nohup` ended, a Claude cut loose from the terminal completely (`setsid`) went on. The earlier record said that a `nohup claude -p` outlives its pane. That holds only if it is cut loose. Claude started with `nohup` as a background command was cut by a restart, 2 of 2.

**The main session repaired that by itself.** After the restart I asked how the headless worker had ended. It read the files and the record, found that the suite was cut, and resumed it without being told to. Conversations are safe in all 3 ways. What is lost is the turn.

**A background session has its own ideas about git.** Both times it made a worktree under `.claude/worktrees/`, committed on a new branch there, and **pushed that branch without being asked**. My "origin" was a folder on this Mac. This is not a mood of the model: Claude Code tells it so. By the documentation it stays where it is if it is started inside a worktree, and your word on git goes first. So: start it in `.github/worktrees/NAME`, and write "do not push" in the brief. I did not run that. And `claude rm`, which clears it from the list, deleted the worktree and the local branch with it.

**Both headless and background stumble over a new folder.** Headless ignores the permissions of the project and says so only in the error output. Background refuses to start. Each needs the folder opened once in a pane.

**The row in ph for a background session is now real.** A script of 23 lines reads Claude's list and writes the file that the plugin `detached` reads. Both sessions stood in `ph ls` with their result in a sentence. It ran once by hand. For daily use it has to be asked for every few seconds, inside the plugin. The words come from an internal file of Claude Code, which may change.

## Idle sessions

One main session, after 3 jobs handed out and a context of 70,000 tokens. The same 8 questions, about things said in passing, what went wrong, and what is open.

| | Right | Time to answer | Tokens sent for the answer | Dollars for the answer | Context it goes on with |
|---|---|---|---|---|---|
| **Left idle 10 minutes** | 8 of 8 | 9 s | 142,000, of which 1,400 new | 0.030 | 71,500 |
| **Stopped and resumed** | 8 of 8 | 2.5 s to come back, 8 s to answer | 154,000, of which 1,800 new | 0.032 | 77,300 |
| **Stopped, and a fresh one with a handover** | 7 of 8 | 8 s | 61,000, of which 10,300 new | 0.056, and 0.075 to write the handover | 30,800 |

- **The one that was missed** was not in the handover: what the worker in the pane had not accepted. It said "not known" and did not guess.
- **The handover was good.** 23 lines, where I had asked for 25 at most. Before writing it, the session looked what was still true. It found that the background worker had finished meanwhile, that it had pushed unasked, and that the shop's clock was dead, and started that again. It is kept as [handover-it-wrote.md](spikes/q2-q3-holding-sessions/handover-it-wrote.md). It wrote it before it saw the questions.
- **After more than an hour the picture turns** (worked out, not run): the cache is gone, and idle and resumed both send the whole 71,500 tokens new, 0.29 dollars on Sonnet and twice that on Opus. The fresh one sends 31,000, about 0.12. So for a very long conversation a fresh start is cheaper, and a compaction in the evening does the same without a new session.
- **Idle costs no tokens,** only 85 MB. Nothing was asked of the model in the 10 minutes. 10 idle main sessions are under 1 GB. So stopping is for order, as question 10 said.

## What a stopped session leaves running

| How it ended | The clock that it had started |
|---|---|
| Its pane was closed, or ph restarted, and the clock was a background command of the session | Ended with it, 3 of 3. After a resume Claude says that it did not finish |
| The same, but the session had cut the clock loose with `nohup ... &` | **Runs on, and belongs to nobody,** 2 of 2 |
| `claude stop` of a background session | **Runs on,** 2 of 2 |

So "nothing runs behind it" cannot be read from the session alone. ph shows the first kind as "1 thing still running" and does not see the second. The session itself knew all of them when asked, with their numbers. That is why line 5 of the rule asks it, and why the handover has a line for it.

## The simpler option

- **Everything in panes, no exception.** This is what I would start with. It is one way to see, answer, stop and wait, and all of it is in ph today. It is not enough on one point: a restart of ph cuts the turn that runs. ph restarts seldom, the conversation comes back, and a session that follows line 6 goes on by itself. So take the background way only when a job of hours would be lost.
- **Everything in Claude's background,** which is tempting since it survives. It is not enough: only Claude Code has it, it is marked as a research preview, answering still takes a pane, nothing wakes the starter, and its habits with git are not yours.
- **Everything headless.** The cheapest by a little. Not enough: nobody sees it, and it was the one that lost work.
- **No tool of ours for idle sessions.** The rule is text, and `projects.md` is one line for each project. I see no need for more. A program that stops idle sessions would have to know what runs behind them, and the session knows that better.

**Not compared:** Claude's built-in subagents, which question 4 ran. They fit work whose result is needed in the same turn and that you need not see.

## What to mend in ph

By use, the smallest first. None is needed to begin.

1. **`ph tell` from the pane that opened a session says so:** "From claude (pane main), which started you, not typed by the owner". ph knows who opened whom. A sentence in the brief does the same. A few lines.
2. **A turn that ends with a question in words** could show as a question and not as `done`. Claude's own list manages it, by letting a model read the last words. The simpler way is a sentence in the brief: ask with your question tool, or say `ph needs`.
3. **The source for `detached`,** if you want the exception in your sidebar: the 23 lines, asked every few seconds.

## What you decide

1. **Panes for main sessions and for workers,** and Claude's background only for work that must outlive ph? I recommend yes.
2. **The 6 lines** into the instructions of the global session, with 3 days as the limit? I recommend yes.

## What was run and what was only read

**Run with a real model: 20 prompts on Sonnet, the limit.** A prompt is one message to a model, from me or from the main session to a worker. When a session was woken by the end of its own command, I did not count that. The list is in `count.txt`. One of the 20 was not planned: the main session resumed the cut worker by itself.

**Run without a model:** the 3 programs in a closed pane, the rows in ph, what is left running, memory (`footprint`, one process at a time).

**Only read:** the documentation of [background sessions](https://code.claude.com/docs/en/agent-view) and of [headless runs](https://code.claude.com/docs/en/headless). From there: a background session that is started in a worktree stays in it, and one that has been idle for an hour may be stopped by Claude Code itself and comes back when opened.

**Nobody ran:**

- A worker in a pane that is cut in the middle of its turn. That its conversation comes back is known from question 10 with fake agents, and here from the main session, which was idle or waiting.
- A stuck worker. None got stuck.
- A pause of more than an hour, Opus in any of these places, and a headless worker that is really cut loose, on a whole job.
- The background way inside a worktree and with "do not push".
- More than one try of each. **Every cell of the tables is one run,** where no count stands beside it.

**What was not clean:**

- The first headless run was held up by the question of trust, and the background run by a refusal. I opened the other folders once before the runs went on.
- My first try at the second headless prompt was never sent, because of a mistake in my script. It restarted my ph for nothing, and is not counted.
- The lock for real models was free twice while a worker still worked: about 90 seconds with the worker in the pane, because my script took the waiting of its starter for the end, and about 60 with the one in the background, which outlived the restart. Runs of question 8 fell into the first gap, and the other worker of today could start in the second.
- The main session noticed that the suite only prints its result. That is so: it is a stand-in that takes a minute.

Scripts, the words that were sent and the counts: [spikes/q2-q3-holding-sessions](spikes/q2-q3-holding-sessions).

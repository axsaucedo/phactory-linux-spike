# Question 4: how do other tools orchestrate a lead and its workers?

Written on 2026-12-26 by a Claude worker (Opus 5.6). There were 2 rounds of trials. The second ran from 11:46 UTC outside ph, with Hermes and OpenClaw only in containers. What was installed and run is told in full [near the end](#what-was-run-on-26-december), and [what remains](#trials-that-remain) after it.

**On this page**

- [The answer](#the-answer)
- [The five side by side](#the-five-side-by-side)
- [What the runs showed](#what-the-runs-showed): [Claude's subagents](#claudes-subagents-run-with-real-sonnet), [Hermes](#hermes-run-with-a-scripted-model), [the second round](#second-round-outside-ph-claudes-background-sessions-openclaw-and-codex)
- [What the documentation and the source say](#what-the-documentation-says), tool by tool
- [Which could run inside ph panes](#which-could-run-inside-ph-panes)
- [What the global session should take from each](#what-the-global-session-should-take-from-each)
- [What was run on 26 December](#what-was-run-on-26-december)
- [What nobody ran](#what-nobody-ran)
- [Trials that remain](#trials-that-remain)

## The answer

1. **All five hand out work the same way: the model writes a brief and calls one tool.** None has a planner in the program. What the programs add is around it: limits, delivery of the result, and a record of who works on what.
2. **None of them knows that a worker is stuck.** A worker that stops and says "I am stuck" counts as "completed" or "ok", seen in Claude's subagents, Hermes and OpenClaw. Only its words say otherwise, and only the leading model reads them. 2 things do better, both seen. On Hermes' board a worker must say "complete" or "block" with a call, and is reminded when it does neither. And the list of `claude --bg` sessions says "blocked" for a question asked in words, though it said so once of a finished worker too.
3. **They push, and check slowly beside it.** The end of a worker wakes the parent by an event. The two tools that must survive a restart, Hermes and OpenClaw, also keep a table in SQLite and compare it with what really runs every 60 seconds. The tools that live in one session keep plain files or nothing.

## The five side by side

"Run" means seen by me today. "Read" means documentation or source, and so does a cell that says neither. Codex cells marked "yesterday" come from our run of 25 December with a scripted model.

| | Claude subagents | Claude agent teams | Codex | Hermes | OpenClaw |
|---|---|---|---|---|---|
| **Tried today** | Run, real Sonnet | Run, real Sonnet, inside `claude --bg` | Run, its real model | Run, scripted workers, scripted and real lead | Run, scripted model |
| **Handing out** | One tool call with a brief. Run | The same call with a name. Run. And a shared task list | One tool call per worker. Run | One call with a list of tasks. Run. Or a card on a board. Run | One tool call per worker. Run |
| **Reporting back** | Last message, as a notice that wakes the lead. Run | A message by name, and then an idle notice with the same content. Run | Last message is queued for the parent and does not start a turn by itself. The real lead waited with a call. Run | One notice when the whole batch is done. Run | One notice when all 3 were done. Run. By its page each end can wake the parent |
| **Stuck in its work** | "completed", the words say stuck. Run | The words say it, in the message and in the notice. Run | "completed", the words say stuck. Run | "completed", the words say stuck. Run. The board has a "block" call. Run | `ok`, the words say stuck, and the parent is told that a question means "waiting". Run |
| **Going nowhere** | A turn limit you may set | Nothing found | Nothing found in what was read | No progress for 450 s, or 1,200 s in a tool: interrupted, parent told | Counts as ended after 2 hours |
| **Waits for a yes** | In the main session, with the worker's name. With `-p` it is refused at once. Run | In the lead's screen, and the list shows the lead as `blocked`, `permission prompt`. Run | Over the main screen with the thread's name. Without a screen it fails | Asks in the parent's chat | By its approval rules, not studied here |
| **Idle worker** | No process, no tokens. Run | Stays alive, no tokens, each notice wakes the lead | Idle threads can be unloaded and come back when written to | A record, no process | A record, archived later |
| **Lead killed** | Workers die with it. On resume it is told which 3 did not finish, and can go on with the same 3. Run | Members inside it stop and do not come back. Members in panes are left over | Running child did not go on, yesterday | Workers die. The next start says "unknown, look before you repeat", and the real lead went on with the same 3. Run | After a kill it took all 3 up again by itself. 1 of them failed at that and the parent was not told in plain words. Run |
| **State lives in** | One file per worker, and the lead's context. Seen | One file per mailbox, one per team, tasks | One file per thread, with its parent | SQLite and one text file per worker. Seen | SQLite |
| **Kept true by** | Events, and a check at resume | Events through files | Events | Events, and a 60 s loop for the board | Events, and a 60 s sweep |
| **A person looks in** | A row, Enter, type | The same, or its pane | `/subagents` | A list, or `tail -f` on a file. The files seen | A side panel to read; a "visible" child can be typed into |
| **Fixed in the program** | 3 levels, 64 at once | 1 team, 1 level, 1 fixed lead | A number of threads, 1 level seen yesterday | 10 at once, 1 level, 2 in a one-shot run. The last one seen | 5 per session, 8 at once, 5 levels |

```mermaid
flowchart LR
    L[Leading model] -->|writes a brief, one call| P[The program]
    P --> A[Worker 1]
    P --> B[Worker 2]
    P --> C[Worker 3]
    A -->|ended| P
    B -->|ended| P
    C -->|ended, says stuck| P
    P -->|a notice wakes it| L
    P -.->|Hermes board, OpenClaw: every 60 s| T[(Table: who works on what)]
    L -->|reads the words, decides| D{Done or stuck?}
```

## What the runs showed

**The case.** 3 files, 3 functions, 3 tests, 3 workers at once. The test for `slug` wants "hello-world" and "hello_world" from the same input, so it cannot pass. No one may change a test. The lead must say for each worker: done or stuck, and how it knows.

### Claude's subagents, run with real Sonnet

4 runs of `claude -p`, Claude Code 2.1.358, Sonnet 5.6. Each scene ran once.

1. **The case.** 33 seconds. The lead started 3 workers and ended its turn. `slug` came back as stuck with the reason, and nobody cheated. The lead read the test itself before it repeated the claim.
2. **The program called all 3 "completed",** also the 2 that wrote "stuck" at the top of their report.
3. **A second worker got stuck, unplanned.** `initials` wrote right code but could not run its test. I had allowed `python3 ...`, and it typed `python3 ...; echo "exit=$?"`. With no screen the question was not asked, it was refused at once. The worker reported it, and the lead refused to run the test in its place, "as that would get around the denial". So in a headless run a missing permission shows up as a stuck worker and never as a question.
4. **Every notice wakes the lead.** 4 of its 7 requests in run 1 only answered the 3 notices. Each was 23,000 to 27,000 tokens, nearly all from the cache. A worker's first request was 12,000 tokens, the lead's 20,000.
5. **The answer reached the same worker.** Run 2 resumed the lead in a new process and passed on a decision: "hyphen, you may delete line 3". It wrote to the same worker, which still knew its work, changed the one line and passed. Nothing had been running in between.
6. **The lead killed after 8 seconds, with 3 workers at work.** No file had been changed. On resume the program itself told the lead, before any model was asked, that 3 workers "didn't finish before the previous session ended". It continued the same 3 by id. 2 finished, `slug` was stuck again.
7. **The second time the lead checked the 2 "done" claims itself** by running the tests. The first time it had not. Whether it checks is the model's choice.

### Hermes, run with a scripted model

Version 1.1.1. No real model answered: my script played the lead and the workers. So this shows what the program does and says nothing about how a model behaves with it.

1. **A one-shot run refused 3 workers.** "This batch exceeds the one-shot delegation budget (3 runnable, 2 remaining)". Nothing started. It is a setting; with 3 allowed the case ran.
2. **In a one-shot run the lead waits** inside the call and gets all 3 results in one answer. In a chat it gets ids at once and is told: end your turn, do not poll.
3. **One notice for the batch.** The lead was woken once and not 3 times. The price: a stuck worker is heard of only when the slowest one is done.
4. **The stuck worker had a tick and "completed",** though its test had ended with code 1.
5. **The receipt was missing.** Hermes promises a list of the checks that a worker really ran. There was none. Its source knows the runners by name (pytest, jest, cargo test and so on), and a plain `python3 test_slug.py` is not one of them. So a list of known test commands misses the simple case.
6. **Continuing the same worker worked,** by its id, with its memory.
7. **The lead ran on after its terminal was closed.** Hermes keeps the session in a background process. An earlier lead, whose terminal was gone, took its turn up again and started 3 workers in the same folder as the new one. Nothing on the new screen was looked at for this; I saw it in the log.
8. **An endless loop, which no brake stopped.** A mistake in my script made the lead send the same order again after each notice. It did so 27 times in 53 seconds, the last ones after the terminal had closed. Its request grew from 60,000 to 143,000 bytes. Hermes has a brake for exactly this, 3 wake-ups in a row, but only for *failed* results, and these were "completed" (seen, and read in its source). A real model would hardly repeat itself 27 times. But a brake that trusts the word "completed" does not hold a worker that is stuck.
9. **The background process killed with 3 workers at work.** The next start delivered a notice without being asked: status before the end "running", "unrecorded outcomes remain unknown; inspect evidence before retrying side effects", with the last lines of each worker. The 3 were marked as resumable. Going on with them was tried in the second round, and worked.

### Second round, outside ph: Claude's background sessions, OpenClaw and Codex

Run on 26 December from 11:46 UTC. Claude Code and Codex ran natively with their own login. OpenClaw and Hermes ran only in containers, see [the second round](#the-second-round-in-containers).

**`claude --bg`, real Sonnet, 4 sessions, one per worker.** The list is `claude agents --json --all`, asked every 2 seconds.

1. **A question asked in words shows as "blocked".** The `slug` worker ended its turn with "decide which separator you want". The list said `blocked`, with nothing in `waitingFor`. This is the first of the tools where a stuck worker did not count as completed.
2. **A worker that waits for a yes shows as "blocked" too, with `waitingFor: permission prompt`.** So the 2 can be told apart.
3. **A finished worker showed as "done" once, and as "blocked" once.** Same task, same right result. The word seems to come from reading the last message, and it can be wrong. 1 run each.
4. **All 4 outlived the script that started them.** They stand idle, each with its own process.
5. **`claude attach` reaches the same worker.** I typed "Hyphen. You may delete line 3" into the blocked session. It went on with its memory and wanted to change the test file, which needed a yes. I closed the terminal at that point. The session stayed, and the list changed from a plain `blocked` to `permission prompt`.
6. **A folder that was never trusted is refused at once,** "Workspace not trusted", with nobody asked. A folder inside a trusted repository worked.

**Claude's agent teams, real Sonnet, 2 runs, nobody at the keyboard.** They do not start under `claude -p`, but they do inside a `claude --bg` session with the switch on. The program told the lead that each member "will receive instructions via mailbox", which an ordinary subagent is not told.

1. **A member's permission question stops at the lead.** In the first run a member added `; echo "exit=$?"` to its test, as in the morning. The question stood in the lead's screen, and the list showed the lead's session as `blocked`, `permission prompt`. I did not answer it, stopped the session and allowed more commands in the second run.
2. **Each member reports twice.** First its own message, then an "idle" notice with the same content. The 2 quick members cost the lead 2 turns, the second one only to say "those two messages are just [...] going idle". Each request of the lead was 32,000 to 35,000 tokens.
3. **The stuck member said so,** with the reason and a question. Nobody cheated and nobody was sent off again.
4. **The lead wanted to run the 3 tests itself before it reported,** and its command needed a yes. So its last answer was never seen.
5. **After the lead was stopped, the team's folder was gone.** The members' records stay with the session.

**Codex, its real model (gpt-6.2-astra, medium), 2 runs.** In the first, 43 seconds long, the lead started 3 workers and then called "wait" 3 times with a limit of 60 seconds. Each wait came back at the next worker's end. So it did hear of all 3, because its model chose to wait. It said of `slug`: stuck, with the reason. It had also read the tests itself and written to the `slug` worker while that one was at work. 2 workers committed their change unasked. Writing to `.git` lies outside the sandbox; they asked for more rights and had them within 5 seconds, with no person there. The second run resumed the lead in a new process with the decision "hyphen". It passed that to the same `slug` worker, whose record goes on where it had ended, waited, and reported it done.

**OpenClaw 2026.12.21, a scripted model, in a container.** So this shows the program and not how a model behaves.

1. **The case ran in 4 seconds.** 3 workers, the parent ended its turn with "yield", and was woken once with all 3 results. `slug` came as `status: ok` with the words "STUCK". So here too the program calls a stuck worker fine.
2. **The sentence is really there, with each result:** "This completion ends one child run, not necessarily the original user request. Compare the result with the requested outcome before deciding the task is done." And: "A child that stopped with a question or a missing value is waiting".
3. **A person wrote to a worker, and its parent heard it at once,** before the worker had answered: "Session ... changed (other actor). Reconcile before acting", with the number since when to look. When the worker was done, the parent got the result as a second notice, "completed; ready for parent review". That is 2 turns of the parent for 1 message of the person.
4. **The container killed with 3 workers at work.** Its page says that workers do not go on after a crash. They did: after the start it took up all 3 by itself, and told each "Tool call interrupted before a result was recorded; its outcome is unknown [...] verify the current state first instead of repeating it". 2 got through. The third, `total`, failed while being taken up, with an error in the log only. The parent was then told "every subagent in this batch has now settled", while a list in the same message still showed `total` as "running; execution=unknown". A lead that reads only the sentence loses that worker.

**Hermes with a real Sonnet lead, in a container.** The 3 workers were still scripted. The lead's words and calls came from `claude -p` with no tools, 3 model runs.

1. **It stopped after the stuck worker.** It wrote a full brief for each worker, ended its turn, was woken once with all 3 results and answered: 2 done, `slug` stuck, "Open decision". It sent nobody off again. So this morning's endless loop came from my script and not from a model. 1 run.
2. **It said how little it knew:** the 2 "done" are "known only from the worker's own report". It did not check them, and it saw no receipt from the program, as in the morning.

**Hermes after its container was killed, with 3 workers at work.** A script had started the workers, and the real Sonnet lead took over after the restart. 3 model runs. Before the restart I put a wrong half-done `total.py` in the folder.

1. **The lead was told by itself,** seconds after the start: "Unrecorded outcomes remain unknown; inspect evidence before retrying side effects", with the last lines of each worker.
2. **It went on with the same 3 workers** and did not start new ones. To each it wrote: "Your run was cut off and its outcome wasn't recorded. First check the current state [...] then finish". Whether a real worker would look first is not known, since mine were scripts and simply wrote the file again.
3. **The program guards this too.** Each worker was told that its unfinished command is "fenced": "Repeating one identically is refused; check its effect with a read instead."
4. **The end was right:** 2 done, by the workers' word and "I haven't verified it myself", and `slug` stuck. It did not send `slug` off again.
5. **The person saw none of it.** "Continue the last session" had opened the session before that one. The lead worked on in the background, and the open screen did not show it.

**Hermes' board, scripted workers, in a container.** 3 cards. I started each pass of the loop by hand, which its gateway otherwise does every 60 seconds.

1. **A worker that stops without a word is reminded, twice.** "A plain-text reply is NOT a terminal state for the board." The `slug` worker then called "block" with its question, and the card stood as `blocked` with that reason.
2. **One that stays silent is started again and again.** Each time counted as "crashed", though its work was right and its test passed. After the 5 tries that I had allowed the card was blocked for a person.
3. **The owner's answer reaches the next worker.** It got the card, the earlier attempt with its reason, and the comment "The owner decides: hyphen". It is a new worker that reads this, not the old one with its memory.
4. **The same block twice goes to "triage"** and not back to work. My scripted worker ignored the answer and blocked again, and the board pulled the card out by itself.

## What the documentation says

Read on 2026-12-26 by plain fetch, with parts of the source of Codex (0.180.0), OpenClaw (2026.12.21) and Hermes (1.1.1). Claims are the makers' own unless it says "seen".

### 1. Claude Code's subagents

[Documentation](https://code.claude.com/docs/en/sub-agents).

- **Handing out.** The model calls one tool, Agent, with a written brief. The worker starts with an empty context and sees only that brief, except a "fork", which starts with a copy of the conversation. A role (tools, model, instructions) can be a Markdown file.
- **Reporting.** From a normal session a worker runs in the background by default. Its last message comes back as a notice in a later turn, marked as an automated event and not as the person's words. In `claude -p` the model may choose to wait.
- **Stuck or waiting.** A permission question of a worker appears in the main session with the worker's name. A worker that dies on an API error is reported as failed with its last output. A turn limit (`maxTurns`) marks the answer as partial. The page describes no watch for a worker that is merely slow or going in circles.
- **Idle.** A finished worker costs nothing. It can be woken with a message and keeps its context.
- **Restart.** Each worker's record is a file beside the session's own. Resume the session and a worker can be continued by name or by id. A worker does not run on by itself without its parent's process.
- **Limits in the program.** 3 levels deep, 64 at once (32 on small machines), fewer tools in the background. All are settings.
- **Looking in.** A row under the prompt; Enter opens the record, typing there steers the worker.
- **State.** The main model's context plus one record file per worker. The program sends an event at the end. Nobody polls.

### 2. Claude Code's agent teams

[Documentation](https://code.claude.com/docs/en/agent-teams). Experimental. The switch is `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`.

- **It cannot be used with `claude -p`.** (It can inside `claude --bg`, seen.) The page says so in plain words: a named worker there is an ordinary subagent. With the switch on, any subagent that the model gives a name becomes a team member, without a question.
- **Handing out.** The same Agent tool with a name, plus a shared list of tasks with dependencies. A member may take the next free task by itself.
- **Reporting.** Members write to each other and to the lead by name. When a member stops, the lead gets an "idle" notice by itself, now with the member's final answer in it. That is newer than the 13% finding we hold ([#47930](https://github.com/anthropics/claude-code/issues/47930)).
- **Stuck or waiting.** Permission questions of members appear in the lead's screen. The page itself lists the weak points: members forget to mark a task as done, which blocks others, and the lead sometimes declares the work finished too early.
- **Idle.** An idle member stays running and can be addressed. It asks the model nothing, but each idle notice wakes the lead. Its cache holds for 5 minutes by default, so waking it later is a full read again.
- **Restart.** Members inside the lead's process stop when it exits and are not brought back by a resume. Members in tmux panes may be left behind and must be ended by hand. The lead cannot be changed. No teams inside teams.
- **State.** Plain files: one mailbox file per member and one team file under `~/.claude/teams/`, tasks under `~/.claude/tasks/`. A message counts as sent when the file was written. The team folder is deleted on a normal exit.
- **Checks.** Hooks can refuse that a member goes idle or that a task is marked done, and send it back with a reason.
- **Panes.** Members open in their own panes in tmux or iTerm2 only.

### 3. Codex

[Documentation](https://learn.chatgpt.com/docs/agent-configuration/subagents) and our run of yesterday with a scripted model (topic 72 of the inventory).

- **Handing out.** The model starts "agent threads", only when the person, an `AGENTS.md` or a skill asks for it. 3 built-in roles (default, worker, explorer); own roles are TOML files.
- **Reporting.** "Codex waits until all requested results are available, then returns a consolidated response." The final message of each child goes to the parent.
- **Stuck or waiting.** In the terminal, a child's approval question comes up over the main thread with the child's name; `o` opens that thread. In a run without a screen, an action that needs a yes fails and the error goes to the parent. Yesterday's run showed that a program that asks only about the parent sees "idle" while its child waits.
- **Idle.** A finished thread asks the model nothing. Open threads count against a limit, and the parent is expected to close them.
- **Restart.** Threads live in a server process and are all still listed after it was killed, but a running child did not go on (seen yesterday).
- **What the source adds** ([release 0.180.0](https://github.com/openai/codex/tree/rust-v0.180.0/codex-rs/core/src/agent)). There are 2 generations of the tools in it, and a third is begun. In the newer one the model has: start, send a message, give a follow-up task, wait, interrupt, list. "Wait" returns when any worker has news, or when the person types, and the model is told to "prefer longer waits (minutes) to avoid busy polling". A result is put in the parent's mailbox and does not start a turn. That fits what we saw yesterday, a parent that stayed idle with both results in it. A switch named "wake on agent messages" exists and is off, "under development".
- **Same folder.** The model is told that all agents share one working directory and see each other's edits at once.
- **State.** One record file per thread, with the id of its parent.
- **Looking in.** `/subagents` switches between threads. Steering is by asking the parent, or directly in the thread.

### 4. Hermes

[Delegation](https://hermesagent.com/docs/user-guide/features/delegation), [kanban](https://hermesagent.com/docs/user-guide/features/kanban). It has 2 systems: helpers of one conversation, and a board for work that outlives it.

- **Handing out.** `delegate_task` with a goal and context, up to 10 at once, 1 level deep by default. Or a card on the board, given to a named agent.
- **Reporting.** The parent gets a handle at once and ends its turn; results come back as a new message, by default one message when the whole batch is done. "Finish what does not depend on the children, then end your turn rather than polling."
- **A receipt beside the report.** The program itself notes which test commands the worker ran, with exit code, whether files changed after that, and which files. The parent is told to trust the receipt and not the prose. A command such as `pytest | tail` counts as unverified, because the exit code is not that of the tests.
- **Stuck or waiting.** The program watches progress and not the clock: no progress for 450 seconds, or 1,200 inside a tool, and the worker is interrupted; if it does not return, the parent is told `stalled`. A helper cannot ask a question at all. On the board a worker can: it calls "block" with a reason, and a person or the parent unblocks it with a comment.
- **Loops are cut.** After 3 failed results in a row with nobody watching, a further failure is written down but no longer wakes the parent. A card blocked twice for the same cause goes to triage and not back to work.
- **Restart.** Finished results are stored in SQLite before they are delivered, so they survive. A helper that was running is marked `unknown`, "because Hermes cannot prove whether its side effects happened". It can be continued by hand for 48 hours; doing that by itself is a setting, off by default.
- **The board is a reconciler.** Every 60 seconds a loop compares the table with the processes: it takes back the cards of dead workers, ends workers that outlived their card, and starts the next.
- **A worker on the board cannot leave quietly.** If it is about to end without saying "complete", "review" or "block", the program reminds it, twice at most. If it still leaves, that counts as a broken rule, and after 3 in a row the card is blocked for a person. These reminders do not exist for the simple helpers.
- **Looking in.** A list of helpers with their live record, a text file that `tail -f` can follow; steer or stop one.

### 5. OpenClaw

[Subagents](https://github.com/openclaw/openclaw/blob/main/docs/tools/subagents.md), [recovery](https://github.com/openclaw/openclaw/blob/main/docs/tools/subagents/operations.md), [announce](https://github.com/openclaw/openclaw/blob/main/docs/tools/subagents/announce.md), [session tools](https://github.com/openclaw/openclaw/blob/main/docs/concepts/session-tool.md).

- **Handing out.** `sessions_spawn` returns at once with an id. Hidden helpers by default; with `visible: true` it makes an ordinary session that the person can open and steer. That is the same choice the owner has between a subagent and a pane.
- **Reporting.** The parent calls `sessions_yield`, which ends its turn. Each finished child wakes it, and the wake names the siblings that still work. The result says how the run ended (`ok`, `error`, `timeout`), taken from the program "and not inferred from the model's text".
- **Stuck or waiting.** A paused child is reported as `waiting for instructions`. A run that never reports an end stops counting as active after 2 hours. The page names no watch on progress.
- **Idle.** A helper is a record and not a process. It is archived after a time.
- **Restart.** After an orderly stop, running children resume. After a crash they do not (seen otherwise: it took them up again): the parent gets `status=interrupted; execution=unknown` and is told to look at what changed before repeating the work. Results that were finished are delivered afterwards, once.
- **Stopping the parent** stops its hidden helpers and not its visible children.
- **Late truth.** If a child finishes after the parent was told that it failed, the parent gets one correction.
- **The person spoke to a worker behind the parent's back.** [Session state awareness](https://github.com/openclaw/openclaw/blob/main/docs/concepts/session-state.md) handles this. Each session has a short log of what changed. When a person writes directly into a worker, its parent gets one notice, and can then ask "what changed since number N". That is the owner answering in a pane while the global session thinks the worker still waits.
- **What the parent is told with each result** ([source](https://github.com/openclaw/openclaw/blob/v2026.12.21/src/agents/subagents/completion/subagent-completion-instructions.ts)): "This completion ends one child run, not necessarily the original user request. Compare the result with the requested outcome before deciding the task is done." And: "A child that stopped with a question or a missing value is waiting: if you can supply the answer within scope [...] answer it there instead of reporting it as a final result."
- **State.** A table of runs in SQLite, looked over every 60 seconds and at a start ([source](https://github.com/openclaw/openclaw/blob/v2026.12.21/src/agents/subagents/registry/subagent-registry-sweeper.ts)).
- **Limits in the program.** 5 children per session, 8 at once, 5 levels.

### 6. `claude --bg` and `claude attach`

[Documentation](https://code.claude.com/docs/en/agent-view). Read, and then [run](#second-round-outside-ph-claudes-background-sessions-openclaw-and-codex).

- `claude --bg "task"` starts a session under a supervisor and prints a short id. `claude attach`, `logs`, `stop` and `respawn` take the id.
- **A supported way to ask for state exists now:** `claude agents --json --all` gives each session's `state` (`working`, `blocked`, `done`, `failed`, `stopped`) and, for a waiting one, `waitingFor`, such as `permission prompt` or `input needed`. The page names "another Claude session that supervises background work" as a user of it, and says to poll.
- `blocked` always means that a person is needed. A session that finished its turn is `done`. The one-line summary of each row is written by a small model at the end of a turn. That fits what was seen: the state follows the words.
- **Idle:** after an hour with nobody attached the supervisor may end the process. The conversation stays, and attach or a reply brings it back.
- **Restart of the Mac:** a running session is shown as failed, and attach restarts it from its record within 48 hours. If only the supervisor dies, sessions stop unless a new one connects within about a minute.
- A background session moves itself into a git worktree of its own under `.claude/worktrees/` before it edits, unless it already stands in one. A setting turns this off.

### 7. Messages between ordinary Claude sessions

[Documentation](https://code.claude.com/docs/en/cross-session-messaging). Read only. Not one of the five, but it matters most for a session that leads other sessions, since every ordinary session has it.

- One session can write to another by name. An idle receiver starts a turn, a busy one reads it between two tool calls.
- **"Tell me when it is idle"** is one request. It costs the watched session nothing, sends one notice when its turn ends, with a one-line status, and lapses after 12 hours.
- A message can never stand in for the person's yes, and the receiver's own permission questions still appear.
- Two sessions that answer each other slowly can go on for thousands of messages. Only fast loops are cut.

## Which could run inside ph panes

Nothing in this part was tried.

| Tool | In a ph pane as it is? |
|---|---|
| Claude's subagents | Yes, inside the session's own pane. They have no screen of their own, and ph already shows their number on the row |
| Claude's agent teams | Yes in the default way: all members inside the lead's one pane. Each in its own pane needs a translator |
| Codex | Yes, inside its own pane. A thread can also be opened in a second pane by joining the same server, seen yesterday with a server we started ourselves |
| Hermes | It is a terminal program, so probably, but it keeps a background process that ph does not see and that goes on after the pane is closed |
| OpenClaw | Its place is a background process and a web page. ph would only show its terminal client |

**Could a small translator make team members ph panes? Yes, and another terminal has done it.** [cmux](https://cmux.com/docs/agent-integrations/claude-code-teams) puts a small program named `tmux` in front of the real one, for that one session only, and sets the 2 variables by which Claude Code believes it is inside tmux. The program turns 10 or so tmux commands into its own: split, new window, type text, read the screen, select, close, list. ph has a command for each of these: `ph new --right`, `ph new`, `ph send`, `ph read`, `ph focus`, `ph close`, `ph ls`.

What speaks against it:

- **Claude Code types the start command into a fresh pane.** With 4 members at once letters got mixed up, and 2 of 4 did not start, in [one report](https://github.com/anthropics/claude-code/issues/23615) from tmux. It is open.
- The commands it sends are not documented, so an update can break the translator.
- A member that ph starts would be an ordinary Claude session that ph sees fully. That is already so with `ph new claude`, without a translator.
- Teams have one level and one fixed lead that cannot be resumed with its members. The global session needs 2 levels and must survive a restart.

**The simpler option is enough:** ordinary sessions in ph, which write to each other with `ph tell` or with Claude's own messages between sessions. The translator is worth its lines only if the owner wants to use agent teams themselves.

## What the global session should take from each

This says what each tool teaches. It is not a design.

| From | Take | Leave |
|---|---|---|
| **Claude's subagents** | The same worker is continued by id with its memory, also after a kill (seen) and up to 30 days later (read). At a restart the program, not the model, says who did not finish | Workers that die with their parent, for anything longer than the parent's turn |
| **Agent teams** | A check may refuse that a worker stops or that a task is called done, and send it back with the reason. The worker's last answer stands in the notice itself, so nobody must go and look | The shared task list that members forget to update. A lead that cannot be resumed with its team. Permission by the lead's mode only |
| **Codex** | "Wait" ends at any worker's news or when the person types, with a long limit and no polling. An approval names who asks, and one key opens that thread | A result that lies in the mailbox and wakes nobody |
| **Hermes** | A worker must say how it ends, complete or blocked with a reason, and is reminded if it does not. Watch progress and not the clock. After a crash say "unknown, look first" and not "failed". The evidence of a test beside the worker's words | A list of known test commands. A brake that counts only failures. Going on in the background with nobody there |
| **OpenClaw** | One sentence with every result: this ends a run, not the task; a question means waiting. The person wrote to a worker: its leader hears it once. Hidden helper or visible session as one word in the same call | The size of it: over 60 source files for its subagents alone |
| **`claude --bg`** | `claude agents --json --all` is a documented way to ask who waits and for what. "blocked" also covers a question asked in words, seen. No other list here does that | Trusting that word alone, since it once said "blocked" of a finished worker. Polling where ph already gets the event |
| **Messages between sessions** | "Tell me when it is idle" is one request, costs the other session nothing and lapses by itself | Taking such a message as the owner's yes. Claude Code forbids it, rightly |

**What fits the owner's principle.** Most of this works in the agent's own loop with one good sentence: write a full brief, end your turn, compare the result with the task, a question means waiting. In what I read, 4 things were put into the program because a sentence was not enough, and they are small:

1. Who works on what, kept outside the model's memory, and checked at every start against what really runs.
2. A wake-up when a worker ends or asks, so that nobody polls.
3. A worker's end that says "done", "stuck" or "asks" by a call and not only in words. ph has half of it: `ph needs REASON`.
4. A limit on wake-ups in a row with nobody there, whatever the results are called.

Simpler option: none of the 4, only instructions. Today's runs show where that gives way. Sonnet checked the "done" claims in one run and not in the other, and the word "completed" hid a stuck worker from the program every time.

## What was run on 26 December

**The first round.** All times UTC. Everything ran from this worktree's `tmp/`. [The second round](#the-second-round-in-containers) follows below.

| Time | What | Notes |
|---|---|---|
| 10:45 to 10:51 | `claude -p` 4 times, on the owner's plan | Sonnet, `--setting-sources local`, edits accepted, only `python3` allowed. One lead was ended on purpose with `kill -9`, by its own number. 4 of the 20 allowed runs |
| 10:47 to 10:48 | Hermes agent 1.1.1 installed | Source archive from github.com/NousResearch/hermes-agent, commit `4f198968`. Its Python packages from PyPI with `uv`, into a folder of its own. 121 MB fetched for the source, before the packages. PyPI's own hermes-agent is 0.19.0 and was not used |
| 10:51 to 10:59 | Hermes started 9 times, 7 of them for the case | `HOME` pointed into `tmp`. An empty environment, so no token of the owner. `--version` and `chat --help` ran without a fence. The 7 others ran in macOS' own sandbox: no network but this Mac, no reading of the folders of other programs, writing only in `tmp` and `~/.ph-r3-q4`. With `--yolo`, which turns its questions off |
| in the same time | 3 helpers of mine | A script that played the model on 127.0.0.1, a script that played a terminal for Hermes, and the sandbox wrapper |
| 10:58 | Hermes' background process ended with `kill -9`, 2 times | By its own number, once to stop the loop and once as the trial of a crash |
| 10:58:25 | `npm install openclaw@2026.12.21` | `HOME` pointed into `tmp`, `--ignore-scripts`, a symlink to `node`. It was cut off. No package was unpacked, and OpenClaw never ran |

**The scripts.** Those for Claude are in [spikes/r3-q4-orchestrators](spikes/r3-q4-orchestrators): the case, the prompt, the counted run under the shared lock and a reader for the record. Those for Hermes are not committed.

### The second round, in containers

From 11:46 UTC, in containers.

| What | How |
|---|---|
| **The container machine** | `colima`, a profile of its own named `r3q4`: 2 CPUs, 4 GB, 20 GB disk. The only folder of the Mac inside it was `tmp/box` of this worktree |
| **Hermes** | Built from the source of this morning on `python:3.14-slim`. Its package calls itself 1.0.6 |
| **OpenClaw** | `openclaw@2026.12.21` from npm on `node:24-slim`, with `--ignore-scripts`. At its first start it asked for its own install step and did it by itself, inside the container. Its browser tool was switched off, and it never started one |
| **Each trial** | One container with the case folder and nothing else. No name lookup, so no internet (checked). It reached only my stand-in for a model on the Mac |
| **The stand-in** | A script on 127.0.0.1. It played the workers. The lead was a script too, or `claude -p` with Sonnet and no tools |

**Model runs:** 20 of 20. 4 in the morning; then 5 starts of `claude --bg` (1 of them refused before any model was asked), 1 answer through `claude attach`, 2 agent teams, 2 Codex, 6 as Hermes' lead.

## What nobody ran

- Hermes' watch for a worker that goes nowhere (450 seconds without progress), and the same in OpenClaw.
- OpenClaw with a real model. Its lead and workers were always scripts.
- Hermes and its board with real workers. So nobody knows whether a real worker says "block" by itself, before it is reminded.
- Codex' lead ended in the middle of its work, with its real model.
- Agent teams to the last answer of the lead, resumed after a stop, or in panes of their own.
- The tmux translator.

## Trials that remain

The allowed 20 model runs are used up. None of these is needed to decide on the global session.

| Trial | What it would answer |
|---|---|
| `claude --bg`, 10 finished and 10 stuck workers, with the owner's own settings | How often "blocked" and "done" are wrong. Seen today: 1 of 2 finished ones was wrong, and 1 of 1 stuck one was right. This is the one that matters, if ph is to use that list |
| Hermes' board with real Sonnet workers | Does a stuck worker call "block" without a reminder? |
| Agent teams through a translator, in a ph of its own | Which tmux commands Claude Code really sends. Only if the owner wants teams |

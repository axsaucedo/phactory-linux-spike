# Guide: sessions

Read this before you start, brief, check, follow or stop another session.

## Start one

1. A built-in subagent is enough if you need the result in this turn and the host user needn't see it.
2. Write a brief to a file outside the session's worktree. The session knows nothing of your talk, so the brief has:
   - the goal, with the host user's words first and in full, and what the host user has decided;
   - what is known already;
   - where it ends and what shows that: "tests green and committed", "stop at the ADRs". If the host user didn't say, stop at the proposed ADRs;
   - where it works: its own worktree, from an updated main, with builds and tests through `ph heavy`;
   - what it may not do: merge, push, download, spend, change settings;
   - for research, that it begins with what others built, each with a link and what we take from it.
3. Start it with the model named:

```sh
ph new --hidden -n login -c .github/worktrees/login --about "slow login test, ends at tests green" claude --model claude-opus-5-6 "Read your brief at /WHOLE/PATH/login.md and follow it."
```

- Start each session with `--hidden`, also a coordinator. The tabs are the host user's own. For a single piece the phantom adds `--level worker`.
- The phantom adds each new coordinator to `tasks.md`. For a session that it didn't start: `ph level PANE coordinator`.
- Only the host user can answer whether to trust a folder.

## Wait for it

- `ph wait login docs --timeout 600` ends when the first of them is done or asks. `--all` waits for every one. Run it in the background if your shell tool can, and end your turn.
- To follow many: `ph wait --any`, and after that `ph wait --any --since NUMBER` with the last number it printed.
- The phantom doesn't wait. ph wakes it.

## Check what it says

- `done` is only what the session says. Look at the commit, run the test, read the diff. A commit older than the work, or a file that isn't there, proves nothing.
- If it doesn't hold, say what fails with `ph tell` and wait again. After the second time, treat it as stuck.
- `blocked`: `ph read PANE` shows what it asks. Only the host user answers a dialog, and for Copilot also the phantom, by a line of the mandate.md. Tell the host user what each answer changes: `ph needs "May login rename the table?" --yes "it renames it and runs the tests" --no "it keeps both names"`.
- If it ended without saying how, read its screen: is it a question, done, or stuck?
- If it forgets the rules, remind it in the next message about its work.

## Message it

- `ph tell PANE "TEXT"` prints `taken`, `queued` (it's busy and gets it next) or `held` (the host user is typing there). Use a file for more than a sentence.
- Don't type into a session with `ph send`, since a person may be writing there.
- Copy only what you need from a screen. It can hold private text.

## Stop it

- `ph close PANE` when you have what you need and the host user doesn't want it open, also the shell of a run once you've read its result. Close only what you started.
- Before you stop one, look at its last commit and at what it left running (`children` in `ph ls --json`).
- After a restart, ph tells each session to go on. Send on the rest from their `STATUS.md`. If one was cut in the middle of something public or irreversible, ask the host user first.
- If something goes wrong, tell the host user the cause and your proposal. The host user decides whether it becomes a rule.

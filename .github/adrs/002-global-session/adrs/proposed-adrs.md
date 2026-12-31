# Proposed ADR: the global session

One ADR. Eight decisions, each with my recommendation. A "yes to all" starts tonight's build; change any by its number.

## What it is

One session behind the φ mark that you talk to. It sees every pane, hands work out, follows it, and comes to you only for what is yours.

## Decisions

1. **What the lead is.** *Your installed Claude Code, on your plan, with standing instructions and a thin program around it (recommended).* Not a loop of our own on the API: the measurements say a configured session costs nothing idle and resumes in 0.25 s, and you said "using my plan".
2. **Where its code lives.** *It stays in a repository of its own for now, and ph gets only the door (recommended).* ph learns one setting, the command that starts the lead. Moving it into ph, as a plugin or in Rust, is decided after you have used it.
3. **How you reach it.** *A click on φ, and `C-a g`, open or go to the pane `lead` in a tab of its own; the same again takes you back (recommended).*
4. **How it runs work.** *Built-in subagents by default, shown as `+N` on the row. A pane of ph for work that must outlive the lead or that you want to step into. Never a headless run in the background (recommended).*
5. **How it acts for you.** *The mandate at `~/.ph/mandate.md` and its ledger, as in force tonight (recommended).* For workers it started, a hook answers what a line names and leaves the rest on screen. One place that answers every session's prompts comes later, from the proposal under way.
6. **What reaches you.** *ph's own rules plus a session saying "needs you: reason" (recommended): all six changes of card 76.* Tonight's spikes back it: 57 banners become 9, and 8 of 8 waiting sessions said it.
7. **What it knows.** *A one-page picture of who waits, who works and what finished, given at every start and after a compaction, and one notes file (recommended).* No memory system.
8. **Not in 0.1.** *The 0.1 release goes out without it (recommended).* It lands in main, after the release branch.

## What would be built tonight, on your yes

| Where | What | Verified by |
|---|---|---|
| ph, main | The door: the φ click, `C-a g`, the setting, `ph lead` | Workflows that fail before and pass after |
| ph, main | The six notification changes, with a command a session calls to say "needs you" | Workflows; a replay of the 25 December log |
| harness session | The lead hardened: it notices a dead login, and a first real run on your plan, at most 20 short runs | Its own checks, and the real run's record |

Each through the load wrapper, one worker per row. Nothing reaches your installed ph until you upgrade.

## What we give up

- A lead of our own that could run on any model.
- An answer button in ph for a subagent's question: it stays in the pane.
- Memory beyond one notes file.

# Gas Town

Last read: 2026-12-25, the README and `internal/templates/roles/mayor.md.tmpl` at `c781c1204` (2026-12-18). Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

**Why it is here:** the plan for the research asks for one open orchestrator of coding agents, and its **Mayor** is the best-documented session above all others. The reference for question 6. It has no memory or profile of the user that we found, so questions 2 and 3 are answered by "none".

## What it is

Steve Yegge's workspace for 20 to 30 coding agents on tmux. He now calls it retired; its successor Gas City contains the same roles as a pack. Source: https://github.com/gastownhall/gastown, https://github.com/gastownhall/gascity.

## The Mayor

- **An ordinary Claude Code session** with a role in its instructions: "start here", says the README. `gt mayor attach` leads to it. `[docs]`
- **Its context is printed by a command.** The first line of its instructions is to run `gt prime` after a compaction, a clear or a new session. Nothing has to survive in the conversation. `[src]`
- **What is going on is in a ledger, not in its head:** work items in beads, a list of the running bundles (`gt convoy list`) as the first view, a mailbox it reads at the start. `[src]`
- **It gives work away.** Coordination it does itself; a change of code becomes an item and goes to a worker; only something trivial it does at once. The reason given is its context: each file it reads is room it lacks for steering. `[src]`
- **It does not watch workers.** Three other roles do that: one per project looks for stuck ones, one goes round all, and helpers clean up. A blocker is escalated with a severity. `[docs]`
- **Messages wait for a pause:** `gt nudge` delivers when the agent is idle, and "never" by typing into the terminal. `[src]`
- **Asking a predecessor:** `gt seance` puts a question to an earlier session. `[docs]`

## Standing context and size

The Mayor's template alone is several pages, with rules, a role and all commands. A measured token count is not stated.

## What it costs, and where it broke

1. **It broke with a new model.** Yegge writes that it worked through Opus 4.6 and not with 4.7, which never called the work ready, and that it had been used only to build itself. Quoted by [Simon Willison](https://simonwillison.net/2026/Aug/4/steve-yegge/), 2026-08-04. `[press]`
2. **Watchers need watching.** Issues tell of patrols that wake for nothing or leave their own work items open ([#2067](https://github.com/gastownhall/gastown/issues/2067), [#4958](https://github.com/gastownhall/gastown/issues/4958), both open). `[issue]`
3. **Too many ideas at once** is the usual criticism, for example by [Maggie Appleton](https://maggieappleton.com/gastown). `[press]`
4. **Cost:** "thousands of dollars a month", says Appleton; we found no measurement.

## For ph

**Take:** `gt prime`, one command that says all of it again; the rule to give work away, with its reason; and a view of bundles of work and not of agents. **Do not take:** the roles, the patrols, or orders in capital letters: instructions fitted that closely to one model broke with the next.

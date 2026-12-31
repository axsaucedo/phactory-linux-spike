# The 5 standing rules and the skill, for your review

- **The rules** are below, word for word as `ph setup` will write them into your three instruction files. Nothing is written until you run `make upgrade`.
- **The skill** is `src/skill.md`. It says only how to do 7 jobs, and an agent reads it when it needs one of them.
- **To decide:** whether rule 4 is as you want it.

Written on 26 December 2026 by a worker on Claude Opus 5.6.

## The rules

They take the place of today's paragraph in `~/.claude/CLAUDE.md`, `~/.codex/AGENTS.md` (or `AGENTS.override.md` if you have one) and `~/.copilot/copilot-instructions.md`, between the same two marks. Your other lines stay byte for byte, and a second run changes nothing. `ph setup --undo agents` takes them out.

```
<!-- Added by `ph setup --agents`. `ph setup --undo agents` takes it out again. -->
When the environment variable PH_PANE is set, you run in a pane of ph. The owner has many sessions open and sees each as one line in a list, so in every session there:

1. As soon as you know what the work is, say it: `ph about "WHAT, ends at WHERE"`. Say it again when the work changes.
2. Begin the last message of each piece of work with Done and the proof, Stuck and the reason, or Question.
3. Before you end a turn on Stuck or Question: `ph needs "THE QUESTION IN ONE LINE"`. Without it the turn looks finished to him. Leave it out if you ask with your own question tool.
4. Before you run a program from a stranger, install a package you do not know, or drive a browser from here: ask how and where it should run (`ph needs`), if he has not said.
5. Before you open a pane, run something beside you, start or ask another agent, or show him a file, run `ph skill`: it says how.
<!-- /ph -->
```

**Rule 4 is no ban.** It asks how and where, and not even that if you have said it already in your own instruction file. An agent may still ask once too often.

**They cost 318 tokens** in every session, measured. The page of the follow-ups said about 210, which was worked out at 4 letters a token and too low.

**Not tried:** these exact words with a real session. Rules 1 to 4 of the draft were, 3 of 3. Codex and Copilot only read them, by their documentation.

## The skill

Read it with `ph view src/skill.md` in the worktree, or after an upgrade with `ph skill`. The first lines, `name` and `description`, are for the agent's program: they say when to load it, and `ph view` shows them as text.

| | Before | Now |
|---|---|---|
| Letters | 38,360 | 11,360 |
| Tokens, measured | 14,156 | 4,345 |

- **What left it:** how a session behaves (now the rules), and the list of all commands. That is `ph help`, under headings now, and `ph help COMMAND` is one in full. The skill sends there.
- **What is new since the draft you read:** `ph apply --dry`, `ph done`, `ph needs --yes --no`, `ph waiting --history`, and who the phantom is.
- **Your notes on the draft:** the comment at the top is gone. "Names never change" is now "the id of a pane never changes, the numbers of tabs do". Who keeps the line of what a session is about current is rule 1: the agent.
- **Not tried:** this last text with a blind agent. The draft it comes from did 8 small tasks right, 12 of 12 runs.

# Telling agents about a tool

Last read: 2026-12-24, in the tools' repositories and the agents' documentation. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are). `[docs]` is the agent's own documentation on that day.

How does an agent that runs in a tool learn that the tool is there and how to use it? Four places are in use, and most tools combine two: a skill folder, a marked section in the file that the agent reads at every start, a hook that prints something at the start of a session, and a command of the tool that prints its guide.

## What the agents read

- **Claude Code** has the description of every skill in its context, cut at 1,536 characters, and drops some when there are too many. The text of a skill is loaded when it is used. `~/.claude/CLAUDE.md` is read at the start of every session; under 200 lines is the advice, and comments (`<!-- -->`) are taken out. A SessionStart hook's output is added to the context. `[docs]` [skills](https://code.claude.com/docs/en/skills), [memory](https://code.claude.com/docs/en/memory), [hooks](https://code.claude.com/docs/en/hooks)
- **Codex** looks for a person's skills in `~/.agents/skills`, and still in the older `~/.codex/skills` ([host_roots.rs](https://github.com/openai/codex/blob/main/codex-rs/ext/skills/src/host_roots.rs) `[src]`). Since 0.176.0 the list it starts with has only names and places, no descriptions: a skill called `ph` tells it nothing. `~/.codex/AGENTS.md` is read once per run, or `AGENTS.override.md` in its place if there is one. `[docs]` [skills](https://learn.chatgpt.com/docs/build-skills), [AGENTS.md](https://developers.openai.com/codex/guides/agents-md)
- **Copilot CLI** looks in `~/.copilot/skills` and `~/.agents/skills`, and reads `~/.copilot/copilot-instructions.md` (`COPILOT_HOME`). `[docs]` [skills](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-skills), [instructions](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-custom-instructions)

## What the tools do

| Tool | Where the text is | Who puts it there | Global or project | How it stays current | Undo |
|---|---|---|---|---|---|
| [cmux](https://cmux.com/docs/skills) | skill folders; cmux-tui also prints a guide that begins with the caller's own ids | the user, `npx skills add` | both | install again; the printed one is the binary's | `npx skills remove` |
| [herdr](https://github.com/herdrdev/herdr/blob/master/docs/next/website/src/content/docs/agent-skill.mdx) | a skill, and `herdr --skill` prints it | the user | both | by hand, and it drifts ([#2847](https://github.com/herdrdev/herdr/issues/2847)) | `npx skills remove` |
| [Zellij](https://zellij.dev/agents/) | none found in the repository or on the site | - | - | - | - |
| [tuios](https://github.com/Gaurav-Gosain/tuios/blob/main/internal/integration/skill.go) | a stub of a skill that says to run `tuios --skill`, and a SessionStart hook with a few lines | `tuios integration install` | global | the text is the binary's; the stub has a version and a checksum | `integration uninstall` |
| [beads](https://github.com/gastownhall/beads/blob/main/docs/integrations/claude-code.md) | a hook that runs `bd prime`, and a marked section | `bd setup claude`, `codex`, `copilot` | both | the binary's; a hash in the mark, `--check` | `--remove` |
| [Backlog.md](https://github.com/MrLesk/Backlog.md/blob/main/src/guidelines/cli-agent-nudge.md) | a marked section of 5 lines: run `backlog agent-instructions` | `backlog init`, which asks | project | the binary's; an old section is renewed | by hand |
| [OpenSpec](https://github.com/Fission-AI/OpenSpec/blob/main/docs-lab/start/setup.md) | skill folders | `openspec init` | global by default | `openspec update` | not checked |
| [agent-browser](https://github.com/vercel-labs/agent-browser/blob/main/docs/content/docs/skills.mdx) | a stub of a skill; the text comes from `agent-browser skills get` | the user, `npx skills add` | both | the binary's | `npx skills remove` |
| [playwright-cli](https://github.com/microsoft/playwright-cli) | a full skill folder | `playwright-cli install --skills` | both | copied again; its check missed stale files ([#463](https://github.com/microsoft/playwright-cli/issues/463)) | by hand |
| [Next.js](https://nextjs.org/docs/app/guides/ai-agents) | a marked section in `AGENTS.md` that points to docs in the package | `next dev`, at start | project | with the package | a setting |

`[src]` and `[docs]`, except Zellij, which is an absence.

## What they learned

- **A skill alone is often not opened.** Vercel's measurements: 53% of their tasks solved with a skill, 79% with a line in the instructions that says to use it, 100% with an index in `AGENTS.md`; in 56% of the cases the skill was never invoked. That is about looking things up in documentation, not about a command. [their post](https://vercel.com/blog/agents-md-outperforms-skills-in-our-agent-evals) `[issue]`. OpenSpec has an open issue that its skills do not trigger unless named ([#2043](https://github.com/Fission-AI/OpenSpec/issues/2043)).
- **Text that is printed by the tool is never stale.** What is on disk should only point to it. Every tool that copies the full text has reports of old copies.
- **Long or bossy text gets complaints.** beads told agents to commit and push ([#3451](https://github.com/gastownhall/beads/issues/3451)), tuios to rename panes ([#2038](https://github.com/Gaurav-Gosain/tuios/issues/2038)).
- **Writing into a file of the user's needs care with links.** beads damaged a `CLAUDE.md` that was a symlink ([#3722](https://github.com/gastownhall/beads/issues/3722)).
- **A variable of the pane is not always there.** Codex with a shared daemon process loses variables that differ per pane ([herdr #4649](https://github.com/herdrdev/herdr/issues/4649), open). ph tells an agent where it is with `PH_PANE`, so this would hit it too. We have not tried it.
- **An MCP server is on its way out for this.** Backlog.md 2.0 took theirs away for the command line and says that results got better; beads advises against it for its cost in context.

## In phactory

`ph setup --agents`: a marked paragraph in the three files that are always read, which points to `ph skill`, and `ph skill` is made from the table of commands in the binary. It writes through a link, keeps to its marks, says when they are damaged and gives the file back byte for byte. The decision is in [adrs/agents.md](../../adrs/agents.md). How well the text itself works, and tmux beside it, is in `research/agent-skill-eval.md` in the design record.

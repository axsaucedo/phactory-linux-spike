# Knowledge base

What we know about the tools and protocols around phactory, kept so that we can come back to it. Agents and people read a page before they build something another tool already has, and correct it when they learn more. What phactory itself does and why is in [adrs/](../adrs/README.md), and the raw studies behind these pages are in the design record, which is kept apart from this tree. A name that starts with `research/` is a file in it.

## How to use it

- **Before you build a feature,** read the matching concept page and the "Worth taking" and "Fixed after users hit it" parts of the project pages.
- **After you read a tool's source or learn something that lasts,** change the page and its "Last read" line in the same pull request. Change its column in the [comparison](projects/comparison.md) too.
- **A page says what is true and where we saw it.** It is not a history: replace what is out of date. When an item has been dealt with in phactory, say so or remove it.
- **Keep pages short** and link to the source for detail. Add a page only when there is something to put in it, and list it here.
- **Write nothing about anyone's machine or setup.**

To read a tool again, clone it into `./tmp`, start with its changelog since the commit on the page, and then look at its most discussed closed issues.

## How sure we are

| Tag | Meaning |
|---|---|
| `[src]` | Read in the tool's source, at the commit and date on the page. |
| `[issue]` | Read in its issues, pull requests or changelog, on the date on the page. We trust the report and did not repeat it. |
| `[study]` | Taken from our studies of 2026-12-20 and not checked again. |
| `[docs]` | The tool's own documentation or posts, on the date on the page. |
| `[press]` | A report by somebody else, linked. We did not check it ourselves. |
| `[run]` | We ran it against phactory at `5c862f1`, on the date on the page. |
| `[spike]` | Seen in a spike of ours, with a scripted model. The page has the version and the date. |

The parts "What we already took" and "What we do differently" are about phactory and come from `adrs/`. "Took" includes things we arrived at ourselves.

## Projects

One page per tool.

### Multiplexers

The same sections on each.

- [comparison](projects/comparison.md): all of them side by side, and phactory.
- [tmux](projects/tmux.md): the reference for keys and behaviour. Many fixes for half-read input and synchronised output.
- [Zellij](projects/zellij.md): a mature multiplexer with an inbox for agents. Two kinds of output from one server.
- [herdr](projects/herdr.md): tmux rebuilt around agents, and herdr-core, the daemon most like ours.
- [cmux](projects/cmux.md): a native Mac terminal with the best notifications, moving onto a daemon.
- [tuios](projects/tuios.md): the most complete inbox and agent state, and a warning about size.
- [Boo and zmx](projects/boo-and-zmx.md): the smallest daemons on Ghostty's library.

### Agents with a memory or a main session

Read on 2026-12-25 for the global session, one lasting agent that leads the others (`002-global-session` in the design record). These pages answer the same eight questions: the main agent, memory, profile, knowledge it builds, standing context, orchestration, cost and failures, and what ph could take. Four more, on OpenClaw, Muse, Instinct and Grok, are in `projects/` too.

- [Hermes agent](projects/hermes-agent.md): two small files with a hard limit, a searched archive, and skills it writes for itself.
- [Claude Code](projects/claude-code.md): what a long-lived session has already, and what survives a compaction.
- [Codex](projects/codex.md): memory made in the background, under git. Also OpenAI's dot.
- [GitHub Copilot](projects/copilot.md): facts with a citation that is checked before use, and a coordinator in the app.
- [Honcho](projects/honcho.md): a model of the user that is inferred.
- [Gas Town](projects/gas-town.md): the Mayor, a session above the others whose context a command prints.

### Libraries to build an agent of our own

Read on 2026-12-25 for the second round of the global session: what comes with each, who pays, which model endpoints, and what is left to us.

- [Pydantic AI Harness and Pax](projects/pydantic-ai-harness.md): building blocks for an agent on any endpoint, and a terminal interface for it that reports its state as ph reads it.
- [Claude Agent SDK](projects/claude-agent-sdk.md): Claude Code without its face, as a library.
- [OpenAI Agents SDK](projects/openai-agents-sdk.md): a small loop, with no interface.
- [mini-swe-agent](projects/mini-swe-agent.md): the least code that is a real coding agent.

## Concepts

What several tools learned about one subject, and what phactory does today.

- [agent status](concepts/agent-status.md): OSC 7501 and 7577, and why nobody should read the screen.
- [input](concepts/input.md): sequences in pieces, pastes that pause, stray replies, the clipboard.
- [past sessions](concepts/past-sessions.md): where agents keep them, what is in a transcript, and what resuming needs.
- [drawing](concepts/drawing.md): a limit on frames, and synchronised output.
- [links](concepts/links.md): OSC 8, what to check before passing one on, and which click opens one in Ghostty.
- [kitty graphics](concepts/kitty-graphics.md): how a program sends a picture, and how it gets through a multiplexer.
- [banners on macOS](concepts/banners-on-macos.md): what an app needs to show one, the permission, and how others keep the number down.
- [telling agents about a tool](concepts/telling-agents.md): skills, marked sections, hooks and printed guides, and which of them agents really look at.
- [a daemon on macOS](concepts/daemon-on-macos.md): permissions, environment, signals, limits, one daemon per socket.

## Not written yet

The studies have material on these. Write the page when a feature needs it.

- **tty7, sesh:** grouping by project, and pickers. See `research/codebases/small-and-adjacent.md`.
- **agentsview, agent-deck, kwt:** finding and resuming old sessions. See the same page.
- **T3 Code:** temporary sessions that can be kept. See the same page.
- **What Claude Code and Codex offer a wrapper.** See `research/harnesses.md`.
- **Choosing an emulator.** See `research/engine-options.md`.

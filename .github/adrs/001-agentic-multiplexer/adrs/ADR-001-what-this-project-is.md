# ADR-001: What this project is

Status: **decided for phase 0** by the owner on 2026-12-21. We revisit it as we learn, phase by phase. What is still open is listed at the end and in `TODO.md`.

## What it is

phactory, the phantom factory, replaces tmux. It is built around agent sessions instead of shells. The command is `ph`.

## The words

- **Session:** one agent conversation, live or past. It is the unit.
- **Project:** a folder he works in, usually a git repository root. Worktrees belong to their repository's project.
- **Domain:** one level of grouping above projects. Kept light; whether it stays is open.
- **Profile:** a named way of launching an agent. It belongs to the session.
- **Temporary session:** one that is wiped unless he keeps it. It can sit inside a project or outside any.

## How it is cut

One program made of modules, each with something trustworthy to check it against. Finding sessions and projects is one of those modules, not a separate product. The cut follows how well each part can be verified, not which part can be used soonest.

## How he moves

Tabs hold panes. Every pane carries a status mark, and a tab shows the most urgent state inside it. One popup for finding things arrives in phase 2. The usual tmux keys are kept for now; a scheme without a leader key is designed later.

## The phases

Each phase ends with a build he uses, and he accepts or rejects each feature in `TODO.md`.

| Phase | He can | Contents |
|---|---|---|
| 0. Sit in it | run real work in it | Tabs, splits and his keys inside Ghostty. Detach and attach. Correct input in a split. A status mark per pane. Layout restored and agents resumed after a crash or reboot. Moving between panes and Neovim splits with the same keys. Basic `ph` commands. The skill for agents. The workflow tests. |
| 1. Switch | stop using tmux | Copy mode to the clipboard, the next-needs-me key, zoom, moving tabs and panes, the scratch popup, scrollback, usage across providers, the waiting-on-him view, keys shown on screen, the glow shader. |
| 2. Find | find any session or project | The finder popup, the project list, opening a result where he chooses, the agent fallback. |
| 3. Attention | be told when an agent needs him | The helper app and the banner rule, after a week of logging only. |
| 4. Temporary work | start throwaways and keep the good ones | The quick prompt, promote, how sessions relate. |
| 5. Agents drive it | let agents operate it | The full command set, grants between panes, the event stream. |

Restore sits in phase 0 because nobody moves to a tool that forgets on a reboot, and the daemon already restores.

## What waits, with one hook each

| Later project | The hook |
|---|---|
| A slow brain that reads what sessions did | An append-only file of commands and state changes |
| Machines, sources and sinks | A host field, always local for now |
| Knowledge bases, and a notes app beyond a pinned pane | A list of extra places the finder also searches |
| Built-in workflows | The command line |
| A native window, or our own build of Ghostty | "Attach to one pane", and animation state kept in the daemon |

## Left out on purpose

No telemetry. macOS first. No plugin system, no board view, no built-in browser, no web or phone client. The owner has not yet confirmed this list.

## Still open

Tab groups. Whether domains stay. The quick prompt's exact shape. How session relationships are shown. Where usage across providers sits. Our own popup or fzf for the finder. The new key scheme. How far editor integration goes. Each is decided when its phase starts.

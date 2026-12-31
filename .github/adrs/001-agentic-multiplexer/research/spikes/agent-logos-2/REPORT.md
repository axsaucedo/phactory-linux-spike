# An agent's state on the logo of its tool

Date: 2026-12-23. By claude-opus-5-6. Ghostty 1.4.0, MesloLGS NF 13, a cell of 16 by 33 pixels. A spike build on `spike/agent-logos-2`, not for merging as is. It follows `../agent-logos/`. Claims are **measured**, **seen** in a capture, or **reasoned**.

This is the second round. In the first a tab had one logo at its left. The owner liked both sets of logos but not that place: a tab often has several harnesses. The first round is in the history of this file.

## My ranking

1. **a, tint: the logo in the colour of the state.** Each agent in a tab says what it is and how it is, at one glance. It is the only one that still reads at 1 cell. I would build this one.
2. **b, dot: its own colours, and a small dot for the state.** Prettier logos. But the dot is 7 pixels wide, amber and red are close at that size, and Claude's coral beside an amber or red dot looks like news when it is none.
3. **c, glow: its own colours, and the light of the tab.** A tab has one light. With three agents you see that one of them waits, not which. In the sidebar only the word and the time on the right say it.

What **a** gives up: today a state in the tab bar is a shape as well as a colour. With tint it is only a colour there, and green against red is hard for some people. The titles and the overview keep the word, titles the face too. That rule is written at the top of `src/draw.rs`, so choosing **a** changes a decision.

## Play it

In a terminal of your own:

```sh
cd .github/worktrees/logos2
.github/adrs/001-agentic-multiplexer/research/spikes/agent-logos-2/play.sh
```

One Ghostty window opens in front. The agents are fakes. Your `~/.ph` and your daemon are not touched.

- In the terminal you started it from: `a` tint, `b` dot, `c` glow. `f` official logos, `o` our own, `n` the small marks of today. `s` the shader on or off, `p` a popup, `q` close.
- In the window: `C-a v` goes through a, b and c. `C-a 5` is a tab with 8 agents. Type `work`, `ask`, `finish`, `fail` or `y` to an agent to change its state.
- `play.sh tmux` shows it inside a tmux of its own, `play.sh here` in the terminal you are in.

| Picture | What |
|---|---|
| `media/contact-sheet.png` | Our own logos: today, then a, b and c, each with the shader, with another tab in front, and in cells |
| `tmp/contact-sheet-official.png` in this worktree | The same with the official logos. Not committed |
| `tmp/shots/window-on-tint-many.png` in this worktree | 8 agents in one tab. Official, not committed |
| `tmp/tight-official.png` in this worktree | The same bar in 80 columns, so 1 cell for each. Official, not committed |

## How it works now

- **Which logos.** The official one if its file is in ph's folder (`~/.ph/logos/claude.pam`, `codex.pam`, `copilot.pam`), else ours, tool by tool. Where the terminal has no pictures, a character: `◆` `▣` `⇑`. That is on by default. `ph look tools=off` brings the marks of today back, `tools=own` forces ours.
- **Where.** Exactly where the small mark was: after the tab's name, in the pane's title before the word, in front of the program in the sidebar and the overview. The logo at the left of a tab is gone.
- **The colours.** Idle is grey, waiting for you amber, done green until you have seen it, failed red, working blue. Unknown is violet.
- **Working moves.** With the shader a light runs over the logo, in the tab and in the title. In cells its brightness steps. In the sidebar and the overview it stands still while the shader is on, as the mark does today.
- **A plain shell** has nothing, as today. A program that is no known agent but tells ph a state has a small prompt in that colour.
- **Size.** 2 cells with the gap in them, 23 pixels of logo. A tab is 1 cell wider than today, whatever the number of agents. In titles and lists nothing moves. When the tabs have no room, each logo has 1 cell, 15 pixels. The colour reads well then, the shape just about. **seen**
- **More than 6 agents in a tab.** 6 logos and a number, `+2`. Those left out need you least: idle ones first, then working ones. The 6 stay in the order of the panes. **seen** with 8

## What works, place by place

| Place | With the shader | In cells | tmux |
|---|---|---|---|
| Tab bar | a, b, c **seen** | a, b, c **seen** | Characters in the state's colour **seen** |
| Pane titles | **seen** | **seen** | **seen** |
| Sidebar | **seen** | **seen** | **seen** |
| Other font sizes | 13, 19 and 22, changed while open **seen** | **reasoned** | Not needed |

Where there are only characters, a, b and c look the same: the colour is always the state's. A terminal without Unicode keeps the marks of today.

## What it costs

A picture goes out with the first frame that shows it, and not again: 5.7 KB for a logo of 2 cells at font size 13, 2.9 KB for 1 cell. **reasoned** from the pixels. The first round sent all of them at attach, 68 KB. In cells a working logo needs 3 pictures. After a change of the font size or the theme they are sent again.

The daemon reads the logo's file each time it makes a picture. That is on the path of a frame, once per picture. A real build should keep it in memory. I did not time it.

## Checks

- `make lint`: clean, module graph included.
- `make test` as it is, with logos on: 141 of 155 pass. 14 fail, and I changed none of them. 9 look for a mark of today, for a tab as narrow as today's or for a screen that is the same in two terminals (`d06`, `d07`, `d16`, `l01`, `l08`, `l12`, `l19`, `o01`, `o02`). 4 stop because the test runner counts the accents on a placeholder character as columns and so looks for a pane's corner in the wrong place (`l04`, `l05`, `l10`, `l13`); the runner needs a fix for that. The last is `l14`, below.
- The 154 workflows of main with `tools=off` as the default: 153 pass. So with logos off nothing else changed. `l14-palette-after-kill` fails either way: `ph look` prints 4 lines more, and what it looks for has left a screen of 30 rows. **measured**
- `l27-tool-marks` is new. It is the workflow of this feature.
- `make bench` and the shader check were run in the first round only.

## What the real build would be

- **The size.** On this branch 11 files change, 10 in `src/` and the shader, 342 lines added, 205 of them in the new `src/marks.rs`. With only tint left, the dot, the logos' own colours, `states` and its key go: about 40 lines less. No new crate.
- **One setting**, `tools`, on or off. `own` costs a few lines; I would drop it, since taking the files away does the same.
- **Workflows.** The 9 above have to look for the logo, or start with `tools=off`. That changes what they pin, so it needs your yes.
- **Files.** Read PNG in place of PAM if you want to drop in your own. That needs a crate. The logos stay out of the repository, and `ph setup` must not fetch them: that is each person's own doing.
- **Keep the pictures' source in memory**, and untangle `draw.rs` and `marks.rs`, which use each other.
- **The decision about shape and colour**, above, goes into `adrs/client.md`.

## Not tried

- iTerm2, kitty, ssh, a screen that is not Retina, a light theme.
- Our window in front: it was captured in the background, told that it has the focus.
- The real agents. One started by a script may show as `node`; it then has the small prompt if it reports a state. **reasoned**
- More than 9 left out: the number stops at `+9`.
- Typing speed with logos on, `make battery`.

## Files

`play.sh` runs it. `shots.py` drives `play.sh` with its window in the background and captures it by its id; `shots.py sheet` makes the sheets (needs Pillow, and `tmp/winid` built from `../looks-cells/winid.swift`). `official.sh` makes the logo files in `tmp/agent-logos/official` (needs `rsvg-convert` and `magick`).

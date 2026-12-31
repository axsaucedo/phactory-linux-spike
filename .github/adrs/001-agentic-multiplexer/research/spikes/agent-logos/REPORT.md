# Logos for the agent tools

Date: 2026-12-23. By claude-opus-5-6. Ghostty 1.4.0, MesloLGS NF 13, a cell of 16 by 33 pixels. Nothing here is merged into `src/`. Each claim is **measured**, **seen** (in a capture), **read** (in code or a document) or **reasoned**.

## Verdict

1. **Use a picture, sent once through the kitty graphics protocol and tied to two characters in the row.** It is as sharp as the text, it works with our shader and in a Ghostty without it, and it can show any logo. **seen**
2. The trick is the protocol's placeholder character, U+10EEEE. ph writes two of them where the mark goes and Ghostty draws the picture there. So a mark is text to ph: scrolling, popups, moving tabs and the diffing of rows work with no code of their own. **seen**
3. The shader can draw the same shapes just as well. But every tool needs its shape written in shader code, and without the shader there is nothing.
4. The font has a logo only for Copilot. Marks made of cells look like a broken game sprite. Neither meets your bar.
5. To build it: about 120 lines, no new crate, half a day to a day of work for a person. That is a guess from the size of the patch. **reasoned**

## See it

| Picture | What |
|---|---|
| `tmp/contact-sheet-all.png` in this worktree | **Start here.** Every way, in the tab bar and the sidebar, in front and not, and 4 times as large |
| `tmp/contact-sheet-official-logos.png` in this worktree | The real logos beside ours. Local only |
| `media/contact-sheet.png` | The first one without the font's rows: the font's glyph for Copilot is GitHub's own mark, so it is not committed |
| `media/overview.png` | The overview with pictures, over blurred panes that have them too |
| `media/scrolled-and-moving.png` | The sidebar scrolled by the wheel, and 0.1 s after a tab closed and a pane opened |

The files in `tmp/` go when the worktree is removed.

## The ways

| | Sharp, 1 row high | Cost | Without our shader | Risk |
|---|---|---|---|---|
| 1. Font glyph | Crisp, but thin and small. Only Copilot has one (U+F4B8, and U+EC1E). A star and a hexagon stand in for the others | None | The same in Ghostty, which carries an icon font of its own. Your Meslo has no Copilot glyph, so other terminals may show a box | Low |
| 2. Cells, blocks or braille | 4 by 3 or 4 by 4 dots. The tools can be told apart by colour, hardly by shape | None | The same | Low |
| **3. Picture** | As sharp as the letters when it is sent at the exact size | 5.9 KB for 8 pictures at attach, compressed. Then about 40 bytes in a row that is drawn again. Nothing per frame | **As sharp in any Ghostty.** Elsewhere it needs a fallback | Medium: see below |
| 4. Shader | The same as 3 | GPU time of a frame goes from 0.056 to 0.065 ms in one run and from 0.062 to 0.074 in another, off screen, 120 by 32 cells | None | Medium: a key colour, and a shape in GLSL for every tool |

The sizes and the GPU times are **measured**, the 40 bytes are **reasoned** from the characters. The GPU difference is about 0.01 ms, near the noise.

All use 2 cells and a blank. Two cells are 32 by 33 pixels, so nearly a square. A tab gets 3 cells wider.

## What we learned about pictures

- **The shader's tab bar recolours what it finds.** Without a rule it would turn the picture into the name's turning colours. One spare bit per tab tells it to leave those two cells alone. The sidebar, the overview and the titles needed no rule. **seen**, the first sentence **read**.
- **The glow and the neon do not touch it.** Another shader before ours leaves it as it is too. **seen**
- **A popup covers it and blurs it** with the pane it is in. **seen**
- **Send it at the exact size.** A picture made for font size 13 is a little soft at 17. One sent 4 times too large is rougher than an exact one. So ph sends them again when the size of a cell changes. **seen**
- **The alternate screen has its own pictures** in Ghostty, so they must be sent after ph switches to it. The patch sends them with a client's first frame. **reasoned** from how Ghostty works, and that order works. **seen**
- **Dimming needs a second picture.** Each mark is sent twice, bright and at 72%.
- **An underline takes the wrong colour.** The number of the picture is carried by the text colour. In the look in cells the line under the tabs is dark olive under a mark. Setting the underline's colour should fix it. **seen**, the fix not tried.

## What building it takes

- A mask per tool in the repository, for example 128 by 132 pixels, made smaller to the size of a cell by the daemon.
- The upload with a client's first frame and when its cell size changes. Only to a terminal that says it can: ask at attach, as the client already asks for kitty keys. In tmux and iTerm2 use a fallback.
- `tool` in the row, the tab and the title, and the one bit for the shader (`docs/protocol.md` section 10).
- The fallback: a coloured character from Unicode that Meslo has. We suggest `✻` for Claude and `❂` for Codex; `⚇` for Copilot. Not drawn here.
- A tab shows the tool of its pane in front, or the first agent in it. A tab with two tools shows one. The patch does this; the sidebar has every pane.

## Which tools ph can tell apart today

By the name of the processes in a pane's foreground job (`agents::kind`): `claude`, `claude.exe` and `codex`. **read**

- **Copilot is not known.** Its process is called `copilot`, so one line in `agents::kind` is enough to know it. Today it gets a state only if something reports one for it. Resuming its sessions is a separate piece of work, already in `TODO.md`. **seen** with a fake of that name, not with the real one in a pane.
- One started by a script may show as `node`. Then there is no mark. **reasoned**
- A shell is known by its name (`zsh`, `bash`, `fish`, `sh`). This is only in the patch.
- A tool inside ssh or a container is not seen. **reasoned**

## Official logos

They are as sharp as ours at this size. **seen** For your own machine they work from a local folder that is not in the repository. Shipping them to others is another matter:

- **Anthropic**: you may say in plain text that a product runs Claude Code. Other use of the names or logos needs written permission. [Legal page](https://code.claude.com/docs/en/legal-and-compliance)
- **OpenAI**: the logo only within their terms or with permission, not changed, not in other colours, and no similar logo of your own. [Brand page](https://openai.com/brand/)
- **GitHub**: Copilot has had no logo of its own since 2025, and the mascot's head is retired. The page has no rule for others who want to show it. [Brand page](https://brand.github.com/brand-identity/copilot)

**Our own marks are not free of this either.** Our knot and our starburst are drawn to remind of theirs, and OpenAI's page speaks against similar logos. Before ph ships these marks to others, someone should decide between plainer shapes and asking for permission. This is what the pages say, not legal advice.

## Not tried

- Resizing a window or changing the font size while it is open. We opened new windows of other sizes instead.
- iTerm2, kitty, tmux, ssh, and a screen that is not Retina.
- The real agents: the sessions are the repository's fake agent under their names.
- Typing speed with the marks on. The earlier spike measured no change with far more pictures.
- The new palette, more than 9 tabs, `make test` on the patch.
- A light theme.

## Files

`build.sh` makes a patched copy of ph in `tmp/`. `shots.py` captures one window (`shots.py main`, `shots.py plain --plain`), `sheet.py` makes the sheets (it needs all the captures), `off.py` draws without a window, `gpu.py` times the shader, `marks.py` makes the pictures. `ph.patch` is the patch. 5 windows were opened in the background, one at a time, and closed. A watcher saw only your own Ghostty and one other app in front, never ours.

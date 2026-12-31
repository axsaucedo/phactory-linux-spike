# Spike: open a file here, to read and to review

24 December 2026. A file that an agent opens for review opens in an external editor today. The owner wants it here, in a popup of ph over what he is doing, and if possible with the Markdown rendered.

**Answer: yes, and it works with the ph he has.** `view FILE` in this folder opens a file in a popup, with Markdown rendered, tables included, in about half a second. He reads, leaves notes on lines, and closes it with `q`. The agent gets the notes. To try it, run this in a pane of ph, from the repository:

```sh
.github/adrs/001-agentic-multiplexer/research/spikes/file-view/play.sh
```

**Real HTML in a popup also works, but not with today's ph.** ph does not pass a program's pictures on to Ghostty. With a patch of about 35 lines it does, and a page looks as it does in a browser.

Open these three first:

1. `1-markdown.png`: `adrs/features.md` in the popup, as it works today.
2. `2-note.png`: a note left on a line.
3. `6-html-as-pictures.png`: the same file as real HTML in a popup, with the patched ph.

All captures are of a real Ghostty window with ph's shader.

## Recommendation

| Kind of file | What shows it | Why |
|---|---|---|
| Markdown | Neovim with `render-markdown.nvim`, in a private setup | It wraps inside the cells of a table. The buffer is still the file, so search, line numbers and notes are those of the file. |
| Code | the same Neovim, with line numbers and a colour scheme of your own | One set of keys for everything. |
| A diff | the same Neovim on `git diff REF` | As above. Long lines wrap. |
| HTML, pictures, PDF | `open`, so his browser or Preview | A popup can show them as pictures only after ph passes pictures on, and then he can only look. |

`ph view FILE` should do this by default: a popup of 90 by 92 percent, titled with the path, that returns at once. `--wait` returns when he closes it, with his notes. We would build it as `view` is here, about 45 lines around `ph popup` and 95 of Neovim setup that ph carries like `shell/nvim.lua`. The one thing to install is the plugin, which `ph setup` could fetch. Without it Markdown shows as coloured source.

Passing pictures on is a feature of its own and worth a decision, since it also brings image viewers, plots and image previews to every pane. We would not build a renderer for HTML first.

## What we compared, on `adrs/features.md`

Time is from the command to text on the screen, measured by asking ph for the pane's text. It is one run each and rough.

| Viewer | Wide tables | Search | Headings, links | Notes | Time | To install |
|---|---|---|---|---|---|---|
| Neovim with render-markdown.nvim | wraps in the cells, with borders | yes | yes, with a few lines of our own | yes | 0.2 to 0.6 s | 1 plugin |
| Neovim with markview.nvim | cuts them at the edge | yes | yes | yes | 0.4 s | 1 plugin |
| Neovim with a config of one's own | source, rows run together; a spell check marks half the names | yes | by hand | by hand | 0.7 s | nothing |
| `glow` | wraps in the cells, no line between rows | in its pager | no | no | 0.6 s | 1 program |
| `frogmouth` | wraps, but gives the first column the least room | no | yes | no | over 2 s | Python program |
| `bat`, `less` | source, rows run together | yes | no | no | 0.3 s, 0.05 s | nothing |
| `mdcat`, `pandoc`, `rich` | too wide, or no table at all | in `less` | no | no | up to 3 s | 1 program each |

`8-other-viewers.png` has Neovim with a config of one's own, `glow`, `bat` and `mdcat`. `headlines.nvim` and `vim-markdown` do not draw tables.

**What is not perfect in the one we picked:**

- The row that the cursor is on shows as source, if it is a row that wraps. The plugin has to do that, because a wrapped row has no cells of its own for a cursor.
- Every column gets the same width, so a short column wastes room.
- The plugin need not be installed. `view` loads it from `tmp/` of the repository, and reads the scheme and the parsers that are there, and writes nothing there.

## How it is asked for

- **An agent:** he says "open X for me to review", and the agent runs `ph view X --wait` in the background. `skill.md` is the text it would get.
- **Himself:** `ph view FILE` in any shell. In the palette, Enter on a file after `/` opens `$EDITOR` in a new tab today. A second key there, or Enter itself, could be `ph view`. We would try the second key first.
- **Popup, split or tab:** the popup is right for reading something once, since nothing under it moves. Beside the conversation is better when he wants to talk about the file, but at 150 columns a table gets narrow (`3-split.png`). One key does it: `s` in the reader moves the file to a split on the right, `i` below, at the same line, and `--wait` goes on waiting for it.
- **A popup takes the keys.** One that an agent opens while he types gets what he types. The reader can't change a file, but a `q` closes it and a `c` starts a note. So an agent opens one only when he asked. ph refuses a second popup, and `view` says so.

## Review, and not only reading

`c` on a line, or on lines selected with `V`, asks for a note. It shows under the line and goes to a file, with the line quoted. When he closes the reader, `view --wait` prints them:

```
adrs/features.md:60: the click is not proven, say so here
    > | Go back to the pane you were in, in the same tab. | `C-\` | `e01` |
```

That was small, so it is built. Moved to a split, the notes made before are kept but not drawn again.

## How rich can a popup get

### 1. Text

What `view` does. It has headings in colour, bold, code on a ground, real table borders and links. It has one font and one size of letters.

### 2. HTML as pictures

**ph passes no pictures on today.** A program's picture ends in the pane's emulator, and `draw::diff` replaces a placeholder that is not one of ph's logos with a blank. So the popup stays empty (`9-pictures-today.png`, left). Drawn with characters by `chafa`, a page is not readable (right).

`pictures.patch` changes 3 files: a pane's output is searched for commands of the kitty protocol, they go to the attached window ahead of the next frame, and placeholders are drawn as they come. With it, `render.py` (pandoc, a stylesheet, a headless Firefox) makes PNG strips and `pics.py` scrolls through them by moving placeholder characters:

- **Sharpness:** a pixel of the picture is a pixel of the screen, so it is as sharp as a browser.
- **Place:** it stays inside the popup, moves and scrolls with it, and is gone when it closes (seen in a capture after closing).
- **Time:** 5 s to the first strip with Firefox, of which about 4 are Firefox starting, and 7.6 s for all 23. A headless Chromium made the whole page in 2.0 s. Once the strips are there, the popup had its picture in the first capture, 1.5 s later; we did not measure it closer.
- **Memory:** Ghostty went from 180 MB to 546 MB with the whole page looked at, and was at 395 MB just after closing.
- **He can only look:** no search, no copying, no links, no notes.

**What passing pictures on would take for real,** beyond the patch:

- Only commands that use placeholders may pass. Others place a picture at the cursor of the window and not of the pane. `timg`, `viu` and `kitten icat` do that unless told otherwise.
- The numbers of pictures must be made ph's own for each pane, or two programs overwrite each other's.
- A window that attaches later needs them sent again, and a pane that closes needs them taken away.
- A picture's number is the colour of its characters, so ph must not dim or correct that colour in a pane that is not in front.
- Terminals without pictures, and limits: a program can send any amount.

We guess 150 to 250 lines with workflows. The emulator library can already hold a program's pictures (`kitty_graphics.h`), which would help with sending them again.

### 3. A browser drawn into the terminal

None is an answer today.

- **awrit** draws Chromium with the kitty protocol. Its author has stopped and advises against using it. It needs a Node build, and ph would show nothing of it. Not run.
- **carbonyl** draws Chromium with characters. Its last build is from February 2023, so it is an old Chromium with known holes. Not run.
- **browsh** 1.8.3 did start, with Playwright's Firefox and a home of its own. After 22 s it still said "Waiting for Firefox to connect".

So links, scrolling and a form field in such a browser are not tried.

### 4. Quick Look

`qlmanage -p FILE` opens macOS's floating panel. On this macOS it shows Markdown as source and HTML as a page (`10-quick-look.png`). We rendered the same previews to files with `qlmanage -t` and did not open the panel, because it would have come up on his screen. It is a window of its own, so it should take the focus from Ghostty and close with Escape or with its process. That part is not tried.

## His review page stays in the browser

`docs/review.html` has ticks, boxes, a copy button, and keeps his answers in the storage of his browser. Pictures in a popup can't carry it, because nothing in them can be clicked or typed in. Quick Look is a preview and has not the storage of his browser. A real browser in the terminal could in principle, but it would have a storage of its own, without the answers he has given, and there is none we would use. For a document, the notes of `view` do the same job more simply.

## Not checked

- `y` in the reader copies to the Mac's clipboard through ph. We didn't press it, since it would have changed his clipboard.
- His own running ph: `play.sh` ran on a ph of our own, with this branch's build.
- An agent using `skill.md`.
- The wheel in `pics.py`, and pictures with 2 windows attached.

## Files

| File | What it is |
|---|---|
| `view`, `view.lua` | The command, and the Neovim it opens. |
| `play.sh` | 3 examples in popups, with his ph. Fetches the plugin into `tmp/` the first time. |
| `skill.md` | What an agent would be told. |
| `render.py`, `style.css`, `pics.py`, `pictures.patch` | HTML as pictures: to strips, the look, the pager, and the change to ph. |

# The brand of the Phantom Factory

![φactory](wordmark/phactory-banner.png)

The mascot is ghost A, which you chose: it glides to the right. It is the phantom, the one session that is always there. Its letter is the φ. Your words are in [NOTES-owner.md](NOTES-owner.md). The first round, with B, C, D and the other mermaids, is in [candidates/](candidates/README.md).

Nothing in ph draws the ghost yet. Your open choices are [at the end](#your-choices).

## The logo

![From 16 to 192 pixels, on dark](sheets/sizes-dark.png)

![From 16 to 192 pixels, on light](sheets/sizes-light.png)

The first three are enlarged from 16, 32 and 64 pixels. The last is the full drawing.

- **The eyes are new.** They were holes and vanished on a dark page. Now they are dark ink with a light in each, so they read the same on any ground.
- **At 16 pixels it is a drawing of its own.** It keeps one long corner behind, one foot in front, and a front eye that sits a pixel lower.
- **In one colour** the eyes are holes with the light left standing: `phantom-mono.svg`, which takes the colour of the text around it.

![One colour on light](sheets/mono-light.png)

It glides, in a loop of 2 seconds: ![The ghost gliding](motion/glide-256.gif) ![The same, small](motion/glide-64.gif)

### Next to Pac-Man's ghosts

This is from memory: I looked at no picture of them. Nobody has done a trademark search.

| | Pac-Man's | Ours |
| --- | --- | --- |
| Stance | Upright, the same left and right | Leans, front and back differ |
| Hem | A row of even teeth | One long corner behind, one foot in front |
| Eyes | White, with a blue pupil that looks around | Dark, taller than wide, with a point of light |

In a row of state colours at true size, the corner behind is what tells them apart:

![The states on dark: rainbow, idle, working, waiting, done, failed](sheets/small-dark.png)

## The φ in the words

![Three ways, on dark](sheets/phi-in-words-dark.png)

![Three ways, on light](sheets/phi-in-words-light.png)

1. **The ghost beside a φ in its rainbow. I recommend this one, and it is used everywhere here.** Both words read at once, and the φ is the same letter as in ph's tab row.
2. **The ghost stands where the φ is,** with the stem behind it. It looks like a ghost on a stick, and the word reads "actory".
3. **The φ has the eyes of the ghost,** where a φ has its two holes. It is charming and a real φ, but it is a second creature beside the ghost you chose.

The files are in [wordmark/](wordmark) (1) and [phi/](phi) (2 and 3).

## The φ on the ghost

![Four places, on dark](sheets/phi-on-ghost-dark.png)

![Four places, on light](sheets/phi-on-ghost-light.png)

**I left the logo without it.** Faint on the body it looks like a mouth, and it is gone when small. As eyes it makes the ghost look dazed. As a stem it is a lollipop. Only the fourth is still a friendly ghost and no puzzle: it holds the φ up, as the other ghost holds its mermaid. I keep that one as an extra for places with no words beside it, such as a sticker: [on-ghost-4-hand.svg](phi/on-ghost-4-hand.svg).

## In a terminal

![One line](terminal/line.png)

![Five lines](terminal/banner.png)

![Eleven lines](terminal/first-screen.png)

- [line.txt](terminal/line.txt), for a status line. The tilde is the corner behind.
- [banner.txt](terminal/banner.txt), 5 lines.
- [first-screen.txt](terminal/first-screen.txt), 11 lines and under 80 columns.

The pictures are the text files set in Menlo, line by line, and the columns line up. I set the lines close, because Menlo's blocks are lower than its lines. I have not tried them in Ghostty.

Colours: the ghost turns from blue over purple to pink, from the top left to the bottom right, one colour for each cell. The φ is purple. The other letters have the colour of the text. Without colours all three still read.

## micro-mermaid

![micro-mermaid](wordmark/micro-mermaid-banner.png)

![On dark: full, then 64 and 32 pixels enlarged and at true size](sheets/micro-mermaid-dark.png)

![The same on light](sheets/micro-mermaid-light.png)

She is new: her fin stands up behind her, so she reads as a mermaid at 64 pixels. Below 128 pixels she is drawn larger and with less detail. At 32 the fin and the hair still show, and her face is gone. The ghost keeps white eyes here, because it has to look at her. There is no φ.

## Colours

| | Hex | From |
| --- | --- | --- |
| Purple | `#a870ff` | the first colour of the theme `purple`, `src/look.rs` |
| Blue | `#00b0ff` | the second |
| Pink | `#ff5e87` | the third |
| Night, the dark ground | `#0e0a16` | made for the logo |
| Ink, the eyes and dark letters | `#22182f` | made for the logo |
| Snow, the light letters | `#f4efff` | made for the logo |
| Idle, working | `#8a8a8a`, `#4fa3ff` | the states in ph, `src/draw.rs` |
| Waiting, done, failed | `#ffd648`, `#6cff9e`, `#ff8080` | the same, at the light end of their range |

The rainbow runs blue, purple, pink. ph's headings run purple, blue, pink, which goes through grey on a surface.

## What to use where

| Place | File |
| --- | --- |
| Top of a README | `wordmark/phactory-banner.png`, `wordmark/micro-mermaid-banner.png` |
| A page, with words | `wordmark/phactory-dark.svg` or `-light.svg`; the same for `phantom` and `micro-mermaid` |
| A page, the ghost alone | `phantom/phantom.svg`, no ground; `-dark.svg` and `-light.svg` have a tile |
| A set size, 16 to 1024 pixels | `phantom/phantom-256.png` and so on; the same in `micro-mermaid/` |
| The icon of an app | `phantom/app-icon.icns`, `.png`, `.svg`; the same in `micro-mermaid/` |
| A state, small | `phantom/phantom-16-waiting.svg` and so on |
| A terminal | `terminal/*.txt` |

## Proposed, not built: the tab row and the notification

- **Keep the φ in the tab row.** It is one cell, and nearly every font has it.
- The terminal ghost, `~(••)`, takes 5 cells for no more meaning, and the tabs need the room.
- Both only where ph shows pictures: the 16 pixel ghost stands over the φ in the colour of its state, as the logos of the tools do, and every other terminal keeps the φ.
- **The notification gets the ghost:** `phantom/app-icon.svg` in place of `helper/icon.svg`, the φ of today. A face is easier to know in a corner of the screen.
- **I recommend:** φ in the tab row now, the ghost in the notification next, and the ghost over the φ only after you have seen it in the staging copy.

## Your choices

1. **The φ in the words:** 1, 2 or 3. I recommend 1.
2. **The ghost that holds a φ:** keep it as an extra, or drop it. I recommend keeping it.
3. **The tab row and the notification:** as proposed above, or not.

## Not happy with yet

- micro-mermaid at 16 pixels is coloured dots. Use the plain ghost there.
- The one line ghost is a face with a tail more than our shape. One row of cells has no room for the lean.
- On white, the blue and pink ends of the φ are paler than the dark letters beside it.

## Build

`python3 branding/build.py` writes every picture on this page, and `python3 branding/build.py candidates` those of the first round. All of it is drawn from numbers in those two files, with nothing traced and nothing fetched.

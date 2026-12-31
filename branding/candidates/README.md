# The first round: candidates for the mascot

This is the page as it was when you chose A. The chosen brand is in [branding/](../README.md).

Everything here is a draft for you to choose from. Nothing in ph uses it yet.

**Read first: two readings of mine that you can correct.** You asked for the rainbow theme: I took that to mean the colours of ph's headings and neon selection, so that is the main look of every ghost. You asked for "the video, perhaps as gif": I took that to mean a moving ghost, and made two. If you meant a video that exists already, tell me which one (question 5 below).

## In motion

A glides to the right, B to the left. Each loop is 2 seconds: a soft bob, a wave that runs back through the hem, and colours that drift a little and return. The step from the last frame to the first is as small as any other step.

| | 256 pixels | 64 pixels |
| --- | --- | --- |
| **A** | ![A gliding to the right](motion/glide-a-256.gif) | ![A, small](motion/glide-a-64.gif) |
| **B** | ![B gliding to the left](motion/glide-b-256.gif) | ![B, small](motion/glide-b-64.gif) |

The same as MP4, about an eighth of the size: [A 256](motion/glide-a-256.mp4), [A 64](motion/glide-a-64.mp4), [B 256](motion/glide-b-256.mp4), [B 64](motion/glide-b-64.mp4). They have ph's dark ground, not a transparent one. Single frames: [A](sheets/glide-a.png), [B](sheets/glide-b.png).

## The four candidates

From left to right A, B, C, D. The rows are rainbow, one flat colour, and outline. The eyes are holes, so the page shows through them.

![All four on light](sheets/mascots-light.png)

![All four on dark](sheets/mascots-dark.png)

### A, the glider (to the right). My first choice.

![A](png/phantom-a-dark.png)

- **Works:** it is the ghost you described, a dome, two tall eyes and three soft waves. The lean and the pulled-out back corner say "moving" without any extra line.
- **Does not:** it is the least surprising of the four. The face is calm, so its charm comes from the movement.

### B, the swoop (to the left). My second choice.

![B](png/phantom-b-dark.png)

- **Works:** the clearest direction and the most own shape: head first, all of it running out into one tail. The tail still shows at 16 pixels.
- **Does not:** it is wide, so it leaves empty space in a square icon. With the hem covered it could be a tadpole.

### C, the waver (to the left)

![C](png/phantom-c-dark.png)

- **Works:** the friendliest, with two small arms and a smile. Good for a welcome page or a sticker.
- **Does not:** it says hello more than it glides, and arms and smile are gone below 32 pixels. The outline is tight under the arms.

### D, the puff (to the right)

![D](png/phantom-d-dark.png)

- **Works:** round, with the biggest eyes, so it is cute at once. The two drops behind it are a simple sign of speed.
- **Does not:** the squat shape is the nearest of the four to an arcade ghost, and the drops turn to dust when small.

## Which rainbow

ph's three colours are purple `#a870ff`, blue `#00b0ff` and hot pink `#ff5e87` (`src/look.rs`). All three pictures use them.

![Three rainbows on light](sheets/rainbows-light.png)

![Three rainbows on dark](sheets/rainbows-dark.png)

- **Left, soft: blue, purple, pink.** My choice, and used on this page. It is a change of order from the headings.
- **Middle, the exact order of the headings: purple, blue, pink.** In a line of text it is fine. On a surface the way from blue to pink goes through grey.
- **Right, soft with a warm yellow at the hem.** Nearest to your first picture. But ph keeps amber for "waiting for you", so I left it out of the main look.

## Small sizes

A and B at 16, 32 and 64 pixels, true size, in rainbow and in one colour:

![True size on dark](sheets/small-true-dark.png)

![True size on light](sheets/small-true-light.png)

The same pixels enlarged:

![Enlarged on dark](sheets/small-enlarged-dark.png)

![Enlarged on light](sheets/small-enlarged-light.png)

- 16 and 32 are drawings of their own: two waves for three, square eyes that sit on whole pixels, and a lean made by the tail and not by tilting.
- **At 16 pixels the dome, both eyes, the tail and so the direction still read.** The waves are down to one notch. On dark the rainbow survives as "blue to pink". On light it goes pale.
- **I propose one flat colour at 16 and the rainbow from 32 up.** One colour is also what ph needs in the tab row, where the colour tells the state.
- `phantom-a-16-mono.svg` and the like have no colour of their own (`currentColor`), for a place that gives one.

The states of ph, on the 16 pixel drawing shown at 32: idle, working, waiting, done, failed.

![States](sheets/states-dark.png)

## micro-mermaid

![micro-mermaid on light](sheets/micro-mermaid-light.png)

![micro-mermaid on dark](sheets/micro-mermaid-dark.png)

- **A, the visitor.** The ghost bends over a minute mermaid on its hand, and she waves.
  - Works: the joke is only the size, and that is the point of the project. It is also the calmest as a logo.
  - Does not: it is sweet more than funny.
- **B, the tow. My favourite.** She drags the whole ghost along on a rope, and it is delighted.
  - Works: the funniest, and it says what micro-mermaid does: something tiny pulls all of the weight.
  - Does not: the rope is thin and she is close to the edge, so it needs 64 pixels or more.
- **C, the costume.** The ghost has come as a mermaid, with shells. The real one is not amused.
  - Works: the loudest joke, and its shape is unlike all the others.
  - Does not: it is hardly our ghost any more, and a big mermaid takes away from the tiny one.

At 64 pixels she is a few coloured dots in all three:

![micro-mermaid at 64 on light](sheets/micro-mermaid-small-light.png) ![micro-mermaid at 64 on dark](sheets/micro-mermaid-small-dark.png)

Below that, use the plain ghost.

## Wordmark

![Wordmarks on light](sheets/wordmarks-light.png)

![Wordmarks on dark](sheets/wordmarks-dark.png)

The letters are drawn as lines with round ends, so no font is needed. "ph" has the leading colour, since that is what you type. A looks towards the name. B looks away from it, so B would go better behind the name.

## In a terminal

Half blocks, two pixels to a cell. These work in any terminal that has block characters: 7 rows for a banner, 3 rows for a small one. Picture of how they look:

![The ghosts in characters](png/terminal.png)

The text is in `terminal-a.txt`, `terminal-b.txt`, `terminal-a-mini.txt` and `terminal-b-mini.txt`. The small A:

```
  ▄█████▄
  ██▄█▄██
▄██▀███▀
```

**Can one character stand for it in the tab row today? Not well.** Half blocks give 2 pixels in a cell, and a ghost needs about 9 by 6.

- `ᗣ` (U+15E3) is one cell wide and has a dome and a hem, but no eyes and no direction. On this Mac it comes from the font Euphemia UCAS. Another machine may show a box.
- The ghost emoji is two cells wide, has its own colours, so it cannot show a state, and is Apple's drawing and not ours.
- The ghost of the Nerd Fonts needs such a font, and is not our drawing either.

**What I propose:** keep `φ` as the character, and let the shader draw our ghost over it, as it draws the φ and the tools' logos now. Then everyone with Ghostty sees the real ghost in the colour of its state, and every other terminal still has the φ. I have not built or tried this.

## Our own, and how it differs

All of it was drawn for this page from numbers, with nothing traced and nothing fetched. A dome with two eyes and a wavy hem is common property, so these are the differences. They are from memory: I did not lay the pictures side by side, and nobody has done a trademark search.

- **Ghostty:** its ghost stands upright, and its face is a terminal prompt. Ours lean, have two plain oval eyes, and an uneven hem that trails to one side.
- **Pac-Man:** those are upright and even, with pupils that look around and a hem of equal teeth. Ours have no pupils, uneven round waves and a tail. My first 16 pixel drawing did look like one, so I drew it again with the tail. In one flat colour with square eyes D and the small sizes still come nearest, and in a row of state colours that is worth a second look.
- **Snapchat:** that one is upright, even, with arms and no face in the logo. C is the only one of ours with arms, and it has a face, a lean and a tail.
- **Emoji:** those pull a face, with the tongue out and arms up. Ours do not.

## Recommendation

**A as the mascot, in the soft rainbow, one flat purple at 16 pixels, with the tow (B) for micro-mermaid.** A is nearest to what you described, it fits a square, it looks towards the name, and it holds at every size. Take B if you want the shape that is most its own.

## What I would do next

1. The ghost in the tab row, drawn by the shader over the φ, gliding only while the phantom works and still at rest.
2. An app icon: A on the dark tile, a little larger, checked in the Dock. `phantom-a-dark.svg` is the start of it.
3. The engine's own ghost. My idea is A in outline with the points of its curves showing, as if it is being drawn. Not made yet.
4. If you like the movement: a blink now and then, and a glide across the whole window as the start screen.

## Your choices

1. **Which ghost:** A, B, C or D. I recommend A.
2. **Which way it goes:** any of them can be mirrored. I recommend to the right, towards the name.
3. **Which rainbow:** soft, the exact order of the headings, or with yellow. I recommend soft.
4. **Which micro-mermaid:** the visitor, the tow or the costume. I recommend the tow.
5. **"The video":** did you mean an existing one, and which? The design record has many recordings of ph's look, for example `title-rainbow.mp4` in `research/spikes/looks-shader-2/media/`. I used none of them.

## What I am not happy with

- The small mermaid in the tow does not visibly hold the rope: it goes behind her hair.
- On a dark ground the eyes are dark holes. It is friendly enough, but light eyes would be softer. That is a small change if you want it.
- In the 16 pixel versions the eyes are square.

## Files

Each ghost is `phantom-a.svg` (rainbow), `phantom-a-flat.svg` and `phantom-a-outline.svg`, and each of these with `-dark`. For A and B there are also `-16`, `-32` and `-64`, each also `-flat` and `-mono`, and the states. `build.py` holds all the drawings and writes every SVG, PNG, sheet, GIF and MP4 again: `python3 branding/build.py candidates`, about 15 seconds.

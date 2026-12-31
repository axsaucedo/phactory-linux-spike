# The look: how it is made, and how to change it

For whoever changes how ph looks. What the owner can set is in `docs/guide.md`; why it is built this way is in `adrs/client.md`; the numbers between the daemon and the shader are in `docs/protocol.md` section 10.

## Getting it into Ghostty

`ph setup --ghostty` (`src/setup.rs`) writes `phactory-<id>.glsl`, `phactory-<id>-bars.glsl` and `ghostty.conf` to `~/.ph/`, deletes the shaders it wrote before, and adds `config-file = ?~/.ph/ghostty.conf` to the end of the owner's Ghostty config, under a comment that says who added it. It says everything it did. If the line is there in any spelling, not a byte changes. `ph setup --undo ghostty shader` takes out the line with its comment and the files, which leaves the config as it was. `ph setup --shader` writes only the files.

Ghostty 1.4 reads four files, in this order: `config` and `config.ghostty` in `$XDG_CONFIG_HOME/ghostty/` (`~/.config/ghostty/` if that is not set), then the same two names in `~/Library/Application Support/com.mitchellh.ghostty/`. It skips a missing or empty one. The line goes into the last that it reads, or into a new `~/.config/ghostty/config` if there is none. Files named with `config-file` are read after all of these, in the order of their lines, so ours runs after the owner's own shaders.

The id is made from the shader's contents (`fx::shader_id`), and `ghostty.conf` sets `PH_SHADER` to it. So after every change of the shader, and after an upgrade that changed it: `ph setup --shader`, then start `ph` again in the window (`ph restart`). Windows that were open before keep the old `PH_SHADER`, so ph has their Ghostty read its config again and notes that in `ghostty.told` (`setup::renew_shader`). Where that cannot be, ph draws in cells, says on the status line to run `ph setup`, and `ph look` says what to do. There is nothing to raise by hand unless the numbers of section 10 changed.

To try a change to this, set `HOME` to a throwaway folder and `XDG_CONFIG_HOME` and `PH_DIR` to nothing, as `s02` does. Every place above follows from those.

The staging copy (`make dev-reinstall`, `ph --dev`) has its own shader in `~/.ph-dev`, and a Ghostty of its own that loads it: the quickest way to see a changed shader in a real window without touching the real one.

## Three places

- `src/look.rs`: the settings, the themes, and the timing and curve of everything that moves.
- `src/draw.rs`: the look in cells, for iTerm2, tmux and a Ghostty without the shader. It is complete by itself.
- `shader/phactory.glsl`: the look in Ghostty. `src/fx.rs` tells it what is where and what changed when. Ghostty runs it twice for every picture, as two files that differ in one line (`PART`): the panes first, then the bars over what that drew.

## What it costs

Ghostty runs all of the shader for every pixel of every picture, and draws a picture for every number that changes. So to slow one light down saves nothing. A cheaper picture does, and fewer of them:

- Keep the way of a pixel that has only text short. It ends as soon as its pane is found, unless neon, a line, a selection or a popup is near.
- A read of the picture (`src`) in a loop is what costs most. An entry of `iPalette` at a computed index (`W(i)`) comes next: one at an index the compiler knows is several times cheaper.
- Code that a pixel never reaches still slows it, which is why there are two parts. Put new things in the part where they are drawn.
- Time a picture with a pass of its own for each. Many in one pass come out 20 times too fast.

`make shader-check` runs the shader off screen. It fails if the shader does not compile, or hides a pane when its numbers are missing or do not fit. `tmp/venv/bin/python tools/shadercheck.py draw tmp/shots` draws the look, and its paddings, themes and glows, without opening a window. After a change, `ph setup --shader` and a reload of Ghostty's config (cmd+shift+,) show it live, with ph still attached.

## Motion

Everything goes from where it was to where it goes in 200 ms, fast at first and then settling. Both sides have the same number and the same curve (`MOVE`, `ease`). What leads arrives at 70% of the time and what trails at the end, which gives the light in front its stretch. The light of a copy takes 300 ms. A new thing that moves needs its place before, its place now and a time in the numbers, never a timer in the shader. The state changes first and the drawing follows; no key waits for it.

Longer things say that something goes on or has just come: a blocked agent breathes for 6 s, a green light runs round a finished pane in 1.2 s, an error blinks twice in 0.6 s.

## Getting the palette back by hand

The numbers for the shader sit in the window's colours 16 to 255. ph gives them back whenever it leaves, but a client killed with `kill -9` cannot. The next `ph` or `ph look` in that window does it first. By hand:

```sh
printf '\e]104\e\\'
```

## Logos

`src/marks.rs` makes the pictures: 70% of a cell's height, at the left of two cells, so that what they have to spare is the blank before the next thing. At a common font size that is 23 pixels, and 15 where the tabs leave each logo one cell. A mark of our own is a function that says how far a pixel is from the figure (`own`): a diamond for Claude Code, a square in a square for Codex, two chevrons for Copilot, a prompt for any other program that tells ph a state. They are plain on purpose and remind of no company's logo.

An official one is `~/.ph/logos/claude.pam`, `codex.pam` or `copilot.pam`: a PAM file of 8 bits with an alpha channel (`RGB_ALPHA` or `GRAYSCALE_ALPHA`), square, 64 pixels or more. Only its alpha is used, so the ground has to be clear and holes in the logo have to be holes in it. `magick logo.png claude.pam` makes one from a PNG. ph reads them when a window attaches. Never commit one, nor a picture that shows one.

A picture is 5.7 KB for 2 cells at font size 13 and goes out once for each tool, state and brightness that is seen. To add a tool: its name in `agents::ALL` and `marks::TOOLS`, its figure in `own`, its character in `rows::icon`. The number of a picture has 2 bits for the tool, so a fifth needs a bit from green (`Mark::number`).

## Neon in a pane

A program that wants the look draws in `draw::NEON` or, for a ground under it, `draw::NEON_DEEP`. The daemon passes those two on and marks the pane; the shader (`neon`) gives every pixel of that hue the colour for its place, two turns over a pane's line's one, and in the pane in front a light round it. In other panes it is at half and still. The daemon halves every other colour that stands in a line with neon there (`draw::Rest`), so the amber and red pieces of a status line rest with it; it leaves out the cells with the deep form, which the shader halves itself. Without the shader it halves the flat purple as well. When the front moves, one pane lets go while the other lights up, over `MOVE` (`lit` in `neon`). `screenshots/neon.png` shows a prompt in front and not, and a program that is no prompt.

How it finds them. The edge of a letter is a mix of the letter and what is behind it, so on black it is the same hue, only darker. The shader measures how far a pixel is from the line between black and the neon colour, for its brightness. Ghostty on macOS hands over the picture in Display P3, or as it was with other settings, so it looks for both forms of the hue. The daemon sees every colour a program uses and moves those off that come within 10 of 255 (`near_neon`; none of xterm's 256 is that close, nor the usual purples of themes), so no text is taken for neon by mistake. It asks for the hue and not for a place, so it goes along with panes that move, and it costs nothing in a pane without neon.

A ground in the deep form is a segment: the shader treats everything in its cells as one (`onDeep`). It finds such a cell by its two sides, not by the pixel, because another shader that runs before ours can change the pixel. A shader for an old screen may put light round every letter for a second or two after the cursor moves, so at every change of pane. That took the ground off the hue near the letters, and it stayed the dark purple it was sent in: a dark aura round every letter. Letters of other colours on a deep ground are dimmed with it at rest, and no light falls on it, neither ours nor that of the other shader. Purple light that another shader leaves outside a neon segment is taken back, but for a faint rest.

A resting deep ground is a pale tint and not a dim colour. A ground is an opaque cell, so the wallpaper under it is not in the picture and no shader can show it. A dim colour has nothing in the channels it lacks and looks darker than a faint wallpaper, as a dark box; the pale tint is as bright as the brightest such wallpaper. `make shader-check` holds all of this, at rest and at four moments of the change (`rests`).

What it cannot do. A program's own ground that is nearly the deep one (within about 0.1 in green, a little more above it in red and blue) in a pane with neon is taken for it. A picture, or the blend of two other colours at the edge of a letter, can hit the hue for a pixel. Neon letters on a ground that is neither black nor the deep one keep a purple fringe, since their edges are a mix with that. Another shader that tints bright letters before ours takes them off the hue, and they are the plain purple there. Dark backgrounds only, as everything here.

`shell/prompt.zsh`, which `ph setup --prompt` writes out, uses it for powerlevel10k. It sets colours by the names of segments and their states and nothing else. To try a change without touching a real `.zshrc`, give zsh a `ZDOTDIR` with a `.zshrc` that loads powerlevel10k and then this file.

## A selection

One function draws every selection (`chosen` in the shader): a ground at 0.32 of the colour of its place, moved nearly halfway to the theme's first colour, a line of 2 pixels just inside its edge, corners of 5 pixels, light for 6 pixels outside, and letters that are nearly white. In a pane that is not in front the line is at half. `make shader-check` pins the ground at one place, and measures the contrast of the letters with it as the WCAG does, every sixteenth of a turn and every two cells: 11 to 1 at the least, where 7 is the best mark for text. The line's hue is compared with the ones of blocked, done and error in the same places.

Two ways lead to it. ph's own is told in numbers and drawn from the largest boxes that fit in it (`picks`, `ours`). A program's is found by its ground (`theirs`, in the second file): a pixel is in it if it has that colour, or is brighter and has it on both sides. That is why the colour has to be exact, why letters are sent white, and why a page can have a selection at any pixel. A stroke that fills its cell from edge to edge, as a full block, is not found and stays white. The outer corners of its light are square, those of ph's own are round.

## Rest and power

Every light rests when the owner is idle: with `colours=auto`, the default, a minute after his last act and on battery 5 s after it, with `active` 5 s after it on both, with `always` never. `off` stops the turning of the colours for good and rests like `auto`. The colours' own turn (`DRIFT` in the shader) sinks to its rest over 1.5 s; the clock (`NOW`), which only what shows a working agent uses, then stops where it is and goes on from the time it is when he comes back, so what uses it must look right at any moment. A daemon started with `PH_POWER_FILE` reads the power from that file, to try either.

The mark at the right end of the status line (`powerMark`) is a battery, as high as the pieces beside it and nearly three cells wide. On mains power a bolt stands in it. On battery there is a light in it in the turning colours, which wanes to a grey crescent moon as they come to rest, so it says that too. The daemon sends one number for it, 0 to 255, already eased. Cells have `ϟ` and `▯`, ASCII `ac` and `bat`. A Mac without a battery shows the bolt.

## Colours

A theme is three colours in `src/look.rs`, the first of which leads. Every line in the window takes its colour from the place it is at (`field` in the shader): `(x + y) / SPAN` turns, so lines that meet agree and none has a seam. `SPAN` in `src/look.rs` is one number for all themes, the cells that one turn takes: 56. A smaller number brings the colours closer together.

This follows an example that the owner sent. Measured in it: a line of 2 pixels, sharp, with a tenth of its light on the pixel beside it and nothing after that; 900 pixels from blue to blue; blue (0,176,255), hot pink (254,94,136), purple (176,135,255), in that order going down; and in one part exactly half as bright as at its brightest. So a line is 2 whole pixels (`HAIR`), the stops are his (the purple a little deeper, since it is also the logo's), the pane in front has them in full with a faint light (`halo`), and every other pane has the same line at half (`DIMMED`).

Amber, green and red mean blocked, done and error, and no theme uses them. They drift too, each within its own range: amber between deep orange and gold, green between emerald and mint, red between crimson and coral. A state is a word in a title and a shape in the status line as well, but on a tab only the colour of a logo (`adrs/client.md` says why).

## The tab bar

What is drawn there is shapes, not characters, as on a web page: whole pixels for lines, exact curves with soft edges, one centre line. The daemon's letters stay under them for every other terminal.

- `rise` is the line under the tabs: two quarter circles up, two down, and the true distance to them, so that it has the same weight everywhere.
- The logo is a word mark of its own (`sdPhi`, `sdWord`): every round letter is the same ring, every stroke has one weight, and the φ is that ring with a stem, open at the top left as in the letter he chose (φ, not ϕ).
- The logo of an agent's tool is a picture and no shape of the shader's. The shader takes it out of its two cells, or one, and puts it back over what it draws there. Only over a working one it lets a light run (`logoOf`). "Logos" below says the rest.
- The marks before the counts of the status line (`markOf`) have one size and sit on one line (`MARKY`) with the logo of ph. A font has them in three sizes.
- The strings at the right (`strings`, placed by `piece`) start at the last tab and take the rest of the row, at most 64 cells. They are anchored in cells from their start, so when a tab opens they are pushed aside with the same ease as the tabs, and under 12 cells they fade out before they are a stub. They get two numbers, how many agents work and how many wait, already on their way from what they were (`Fx::counted`), so nothing jumps. Those make them a little livelier and warmer and nobody can read them off the strings: the logos on the tabs count.
- Their clock (`FLOW`) is made by the daemon: it adds up the time, slower as the colours come to rest and faster while agents work. A speed that is multiplied with a clock in the shader would make everything jump when it changes.
- The ground of the logo stands on the line under the tabs, as a folder does. The row is one cell high and the y reaches down to that line, so a ground with a bottom edge of its own would cut through it.
- What shows work moves by the clock at one steady speed, 20 times a second (`ph look lights`; with `60`, 60 on mains power and 30 on battery). A light that crosses the window in seconds shows its steps at 30, so at 20 it goes a third as fast.
- A faint light over many pixels gets a grain of half a step (`grain`), or one sees rings in it.

What a web page has and this cannot: names and titles are in the terminal's font, at its one size and on its cells, so there is no smaller or lighter text, and no spacing finer than a cell. The bar is one row high, so nothing has air above and below it.

## Icons

`icon` draws one over the cells of its character: a sign (`sdIcon`), which is lines in a box from -1 to 1 that it fills evenly to both sides, as a hole in a soft tile; a pin is alone. A new one is a line there and a number in `fx::Icon`. `folder` draws the one of a heading, open or closed, with a number cut out of its front. `sheet.py` in `research/spikes/keycap-icons/` of the design record draws them all, and measures whether each is in the middle. At 23 pixels a sign has 14 on its tile and 18 alone, so a line is 2 of them and a gap no less than 2. `sideIcons` finds those of the sidebar by their row and `tabBar` those of the tabs. They are in the second file of the shader, because the first is what every pixel of a pane pays for.

## The line round a pane, and a working agent

Every pane has one thin line all the way round, which gives way to its title. It has the turning colours: at half for a pane that has nothing to say, in full with a faint light for the pane in front, where the light flies to when he moves. A pane that needs him has it in the colour of its state. 

A working agent shows as something that goes on: a light with a white head runs round its pane's line (`workLine`), and another over its logo on the tab (`logoOf`). On the pane in front the light goes over the ring, which is drawn last, or the ring would hide it on the one agent he watches. `make shader-check` looks for both on a pane in front, on one behind it and on their tab. `docs/guide.md` has a table of what every state looks like.

## The cursor

`cursorLight` draws a smear behind the cursor as it moves, and a glow with nine sparks as he types, with the place of the cursor, the one before and the time of the change that Ghostty hands to every shader (`iCurrentCursor`, `iPreviousCursor`, `iTimeCursorChange`). In cells there is nothing.

- The daemon says by two bits for how long there is something to draw, 250 ms for the smear and 450 for the glow and the sparks, and sends the clock for that long, or no new picture would come. It starts them in the frame that shows the cursor at its new place (`Fx::cursor_moved`), so nothing is sent ahead of an echo. Measured with a client that has the shader: 0.16 ms for a key with the light and 0.17 without.
- Only what the owner did lights it: a key, a click, a change of pane less than a second before. Without that rule a program that prints would keep the clock going, and its last frame would leave half a smear standing.
- The smear is the shape that the cursor's box covers on its way. The cursor is at its new place at once, as Ghostty draws it, and the tail comes after it. All of it is light behind the letters: a pixel takes as much of it as it has no letter in it.

The flare and the sparks come from an icon too, for 0.45 s after he pressed it. `lightFrom` says where the light is and how it goes, the same for every pixel, and `cursorLight` draws it without knowing which it is.

## Space

The size of the letters is the terminal's, so room comes from two places.

Inside the cells there are, for nothing: `lineOf` in the shader says where in its border cells a pane's line runs, `base` and `ridge` in `tabBar` where the line of the tabs and the top of a folder are, `statusBar` how far a capsule reaches out of its row, and `edge` keeps a pane's light off its text. In cells, `draw::pane_box` keeps a blank between a title and the line.

With blank cells: `pad`. `layout::inner` is the only place that knows what it takes, and the shader has the same limits in `textOf`; change them together. Level 0 is the default: the owner tried all three and chose it. There is no blank row under the tab bar or above the status line at any level: with one, the owner found the gap massive. The shader makes that room inside the cells. From level 1 the tabs' line runs a little into the row below (`SHELF`), and the panes right under the tab bar have their title and top line lower, in the blank row under the title (`dropOf`). The look in cells cannot do that, so it is tighter there. For cells of 16 by 33 pixels, from line to letters (measured in a real window):

| Pixels between | before | `pad=0` | `pad=1` | `pad=2` |
|---|---|---|---|---|
| a tab's name and the line over it | 0 | 6 | 7 | 7 |
| the tails of a tab's name and the line under it | on it | 4 | 6 | 6 |
| the tabs' line and the title of the top panes | 9 | 6 | 15 | 15 |
| a title and the first row of text, in the top panes | 8 | 8 | 28 | 28 |
| the same in the panes below them | 8 | 8 | 41 | 41 |
| text and the left, the right line | 9 | 12 | 25 | 25 |
| the last row of text and the bottom line | 15 | 20 | 17 | 50 |
| the lines of two panes side by side | 14 | 7 | 14 | 14 |
| the lines of two panes, one above the other | 30 | 25 | 29 | 29 |
| the bottom line and the status line's capsules | 18 | 10 | 14 | 14 |

Without blank cells every pixel given to the text comes from the space between two panes.

What a level costs a program, in columns and rows, for 1 pane and for 3 by 2 (the first split a little to the left, so one column is wider than the other two):

| Window | | `pad=0` | `pad=1` | `pad=2` |
|---|---|---|---|---|
| 120x40 | 1 pane | 118x36 | 116x35 | 116x34 |
| | 3 by 2 | 46x17, 34x17 | 44x16, 32x16 | 44x15, 32x15 |
| 200x60 | 1 pane | 198x56 | 196x55 | 196x54 |
| | 3 by 2 | 78x27, 58x27 | 76x26, 56x26 | 76x25, 56x25 |

How it looks, drawn off screen by `tools/shadercheck.py draw`: `screenshots/pad-0.png`, `pad-1.png`, `pad-2.png`.

## The overview

`src/core/list.rs` draws it in cells: a tab's name bold, in the theme's leading colour if it is in front; the marks and the time of one that waits in its state's colour; the words of one that waits bright and all else dim; the selected pane on a wash of the leading colour (34%) with a bar at its left, the one in front on a faint one (14%). With the shader the wash is a tile with round corners and a line round it (`litRow`), which glides from row to row over `MOVE`, and the line between the list and the pane beside it is a hairline like every other. The letters and marks stay the font's there. The box of the sidebar is a pane's to the shader (`side` in `mainImage`), so it slides in from the left while the panes make room, and out under them.

## The popup: lift

The owner picked "lift" from the gallery. In the shader it is `soft` and `popup`, told by entries 236 to 238; the part it covers is not in the picture, because the cells of the popup are there from its first frame on.

- With `lift` going from 0 to 1 over `MOVE`: the panes behind go out of focus (12 samples on a spiral, up to 5 pixels out, none of them from the popup) and fade half way to the background, 80% of the way right beside the popup, which is its shadow.
- The popup grows from 86% to its full size while it rises by 1.2 rows. Its cells move by whole pixels, so letters stay sharp, and fade in over the first 60%. Its title and the gap for it in the line come in the last fifth, when the line is in its place.
- Its line is the one of a pane in front, bright and with the same faint light (inside only for half a cell, off the text), and a wide, weak light outside lifts it off the rest (`fall(sd, 20.0) * 0.10`). Neon in the panes under it stays neon, dimmed as elsewhere.
- Closing runs the same way back, but its own text is gone at once: a shader sees only the present picture.

A zoomed pane that floats is drawn the same way. The sidebar is neither dimmed nor out of focus when the floating box does not touch it, which a zoomed pane never does.

In cells it is there at once, over panes at 45% (`draw::dimmed`). `tools/shadercheck.py draw` puts its opening and closing on one picture, `all-popup.png`.

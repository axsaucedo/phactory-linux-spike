# Spike: how good can phactory look, in stock Ghostty and in our own build

Date: 2026-12-21. Machine: a Mac (Apple M1 Max, macOS 27.2, Ghostty 1.4.0 stable, not 1.3.1 as the brief assumed). Code: `research/spikes/visual/` (demo client `demo.py`, shader `phactory.glsl`, tier B page `tierb/index.html`, capture and measuring tools). Media: `research/spikes/visual/media/`.

**Summary for the design**

- **Most of the look you asked for works in stock Ghostty today.** We built a cell-drawn phactory screen and a custom shader that recolours and glows only the chrome. A thin line around the active pane on all 4 sides (the thing tmux 3.4 couldn't do), a colour-cycling active tab, a breathing blocked mark, a popup that scales in over a blurred backdrop, and a pane frame that travels and overshoots when focus moves all ran in our own Ghostty window. **measured**
- **The client can send numbers to the shader without drawing a single pixel.** Ghostty passes the terminal's live 256-colour palette to shaders as `iPalette`, so we put the old and new pane rects, a popup rect and a duration into palette entries 248-254 with OSC 4, and started the shader's clock by nudging the cursor colour. This is the key result: it's what makes moving frames, zoom with real content scaling, and popup animations possible in stock Ghostty. **measured**
- **Colour keying works, but you have to key on Display P3 numbers, not the colour you printed.** On macOS Ghostty hands shaders colours in Display P3, so `#02c83e` arrives as (90, 197, 83). Because phactory redraws every pane cell itself, it can nudge any program colour that lands near a key, so keys never false-match. **measured**
- **Cost is the real limit, and it has a clean answer.** With Ghostty's animation loop always on, our shader used about 38% of the M1 Max GPU and 10% CPU for one window, forever. With `custom-shader-animation = false` and the client asking for frames only while something animates, the GPU sat at 0% at rest and animations still played. **measured**
- **Our own build (tier B) is a clear step up in motion, not in colour.** The layered mock gets springy panes that keep their content intact while they move, a ring that lags and smears like a cursor with a trail, real backdrop blur and shared-element moves (a session row flying into a pane). Stock Ghostty can fake most of it for one pane at a time, but content scaling smears text and nothing can move two layers independently. **measured** (both built and recorded), the cost side is **read** from earlier spikes.
- **Recommendation:** ship tier A in this order: cells that look complete with no shader, then our shader as an opt-in enhancement with the loop off and animations on change. Keep the palette channel and key colours as a tiny documented protocol, so a future own build reads the same signals from the daemon instead of from pixels.

## What the look has to do

- Glow on structure and motion, not on text. A bloom that is always on makes text hard to read; one that follows new text and focus, then fades, does not.
- Thin and fast: a fast rise on activity and a long fade. A pulse that restarts on every key reads as flicker, so the level tops up instead.
- Slow colour: a drift through blue, pink and purple on the active border.
- Nothing that costs battery at rest.

**What tmux blocks**: a border on all 4 sides of the active pane including the window edges (tmux 3.4 draws no line where a pane touches the window edge), a look for each pane, and any way to tell a shader where the pane is without rewriting the shader file and reloading Ghostty on every switch.

## What Ghostty gives a shader

All **read** from the Ghostty source at main (5123a91, 2026-12-20): `src/renderer/shaders/shadertoy_prefix.glsl`, `src/config/Config.zig` (custom-shader docs from line 3200), `src/renderer/generic.zig` lines 2340-2560.

| Input | What it is | Since |
|---|---|---|
| `iResolution`, `iTime`, `iTimeDelta`, `iFrame` | Standard Shadertoy values | always |
| `iChannel0` | The finished terminal frame as a texture. The shader sees only pixels: no cells, no panes | always |
| `iCurrentCursor`, `iPreviousCursor` | Cursor rect in pixels, current and previous | 2025-06 |
| `iCurrentCursorColor`, `iPreviousCursorColor`, `iCursorVisible`, cursor style | | 2025-06 / 2025-12 |
| `iTimeCursorChange` | When the cursor last moved **or changed colour**. This is what makes the cursor smear work, and it's our animation clock | 2025-06 |
| `iTimeFocus`, `iFocus` | When the surface last gained focus, and whether it has it | 2026-01 |
| `iPalette[256]` | The terminal's **live** palette, updated when a program changes it with OSC 4 | 2025-11 |
| `iBackgroundColor`, `iForegroundColor`, cursor and selection colours | | 2025-11 |

Facts that matter for us:

- **Chaining.** `custom-shader` can repeat; shaders run in the order listed, each seeing the previous one's output. **read**
- **Colour space.** "Custom shaders will receive colors in the configured space" of `alpha-blending`; on macOS the default `native` is Display P3, and `linear` would hand the shader linear values. **read**, and the P3 part **measured** with `probe.glsl`.
- **Coordinates.** On Metal the shader's y axis points down and `iCurrentCursor.xy` is the cursor's left, bottom corner (`custom_shader_y_is_down = true` in `src/renderer/Metal.zig`). **read** and **measured**: our first frames were drawn 2 rows too high until we flipped this.
- **Animation loop.** `custom-shader-animation = true` (default) renders continuously while the surface is focused, `always` also when unfocused, `false` only when the terminal changes. **read**
- **No other inputs.** A shader can't read files, OSC strings, or per-pane data. Its only inputs from the program are pixels it draws, the palette, the cursor (position, colour, style, visibility) and the colours above. **read**
- **Reload.** Changing `custom-shader` takes effect on config reload for all open terminals. There's no escape sequence a program can send to change Ghostty config. **read**

## What we built

`demo.py` is a standalone Python program (no daemon) that draws a believable phactory screen in cells: a tab bar with a thin line under it and the active tab's span in a key colour, 2 or 3 panes each with a full 4-sided rounded border (active in a key colour, others grey), a status line, and a popup. It plays a scripted timeline with no keyboard input: focus moves right and back, a new pane splits off, zoom and unzoom, close, the finder opens and closes, the session finder (see Sessions below), and a tab going from working to blocked to done. It has 3 modes:

- `none`: jumps, no signals. This is what iTerm2 or plain Ghostty shows.
- `cells`: the client animates layout changes itself, in whole cells at up to 60 Hz with an eased overshoot, inside synchronized output.
- `shader`: the client jumps in one frame and tells the shader what moved through the palette.

`phactory.glsl` is the shader. It keys on 4 reserved colours (active, blocked, done, popup frame), recolours them, gathers a halo from nearby keyed pixels only, and reads the palette channel for motion and popups. `launch.sh` starts our own Ghostty process with `--config-default-files=false` and our config, running an explicit command (never a shell). `wincap.swift` records only our window through ScreenCaptureKit, `measure.sh` samples CPU and GPU.

Stills and clips (all from our own window only):

- `media/a0-no-shader.jpg`: the screen as any terminal shows it.
- `media/a1-shader-static.jpg`: the same screen with the shader. The active pane line drifts from blue to pink to purple, the active tab line glows, the `!` on the blocked tab breathes. The blue line of text inside the pane was printed in the exact active-border colour and the shader ignores it because the client nudged it.
- `media/a1-shader-focus-move.jpg`: 8 consecutive frames (about 20 ms apart) of focus moving from the left pane to the right: the frame travels, overshoots slightly and settles, with a fading ghost left behind.
- `media/a1-shader-unzoom.jpg`: 12 frames of unzoom. The pane's real content shrinks with the frame, and the other panes fade in around it.
- `media/a1-shader-popup.jpg`: the finder scaling in over a blurred, dimmed backdrop with a soft lilac edge.
- `media/a0-cells-unzoom.jpg`: the same unzoom done in cells: the divider slides in whole-cell steps and text is clipped, not scaled.
- `media/a-shader-timeline.mp4`, `media/a-cells-timeline.mp4`: the full 17 s timelines.
- `media/compare-same-actions.jpg`: 4 actions side by side in cells only, stock Ghostty with our shader, and tier B.

## The signal-pixels experiment, done without pixels

The brief proposed a strip of signal pixels in a reserved row. We found a better channel and used it instead.

**How it works.** The client writes 7 palette entries with OSC 4 in the same synchronized update as the frame:

| Entry | R, G, B carry |
|---|---|
| 248 | magic `P`, `H`, version 1, so the shader knows a phactory client is talking |
| 249 | the cell (column, row) where the client parked the cursor, plus flags |
| 250-252 | old rect x, y, w, h and new rect x, y, w, h of the focused pane, in cells, plus the kind of move |
| 253-254 | popup rect, popup open or closing, and the duration in hundredths of a second |

The shader recovers the exact cell grid from the cursor: `iCurrentCursor` gives the cursor cell's pixel rect, and entry 249 says which cell that is, so cell size and origin come out exact, including window padding. To start an animation the client changes the cursor colour by one step (`OSC 12`), which sets `iTimeCursorChange` to "now" in Ghostty's clock. After the animation the client writes old = new, so a later cursor move from typing doesn't replay it.

**Result.** It worked on the first run once we fixed the y axis. Focus moves, splits, zoom with content scaling, close and popups all animated in stock Ghostty 1.4.0 (`media/a1-shader-*.jpg`). The palette change reached the shader within the same frame (`probe.py` cycled entry 250 every second and the shader's swatch followed it, measured by reading the screenshot pixel: (0, 0, 255) then (255, 255, 255)).

**Why this beats pixels.** It costs no screen space, it's exact (the palette is 8-bit sRGB numbers, no colour conversion), and it's invisible in every other terminal because phactory never draws with those 7 indices. A real client re-emits any pane cell that uses index 248-254 as true colour, so programs can't disturb the channel either.

**Limits we hit.** The shader has no memory, so one animation at a time per signal set; the cursor stamp is shared with typing, so typing during a 150 ms animation restarts it; and a shader only sees the final image, so a closing popup can't fade out its own content (the cells are already gone) and we fall back to a shrinking empty frame. In one recorded frame a popup's first scale-in frame was drawn offset; we didn't chase it.

## Every effect, where it can be done and what it costs

Grades: all rows **measured** in our own window unless marked.

| # | Effect | Cells only (any terminal) | Stock Ghostty + our shader | Own build | State it carries |
|---|---|---|---|---|---|
| 1 | Thin line around the active pane, all 4 sides, colour cycling | Line yes, in a fixed colour: phactory draws its own borders, so the window-edge sides are free | **Works.** Keyed recolour, drifting gradient, thin halo | Works, smoother gradient, real blur | Which pane gets your keys |
| 2 | Active tab glow, blocked tab pulse | Line and marks yes; pulse only by redrawing | **Works.** Blocked `!` breathes every 2 s | Works, plus one-time "attention" burst then rest | Where you are; which agent waits on you |
| 3 | Glow on chrome only, text crisp | n/a | **Works.** Halo is gathered only from key colours, so text never blooms | Works | Separates structure from content |
| 4a | Pane motion in whole cells | **Works.** Mean 20 ms between frames, worst 37 ms, 2 ms to build a frame, about 8 KB per frame | n/a | n/a | What moved and where |
| 4b | Pane motion by the shader | n/a | **Works** for the focused pane: travelling frame with overshoot and ghost; zoom scales real content (text smears while it moves) | n/a | Same |
| 4c | Pane motion with real layers | n/a | n/a | **Works in the mock**: every pane springs independently with intact content | Same, clearer |
| 5 | Popup snap in, dimmed and blurred backdrop | Dim yes, grow in cell steps | **Works**: scale and fade in, backdrop blur, soft edge glow; dismiss is frame-only | Works fully, both ways | "This is modal" |
| 6 | State marks: blocked, done settling, one-time highlight | **Works**: we faded a promoted session row from green to the popup colour by animating palette 247 with 13 OSC 4 writes, which works in iTerm2 too | Works (pulse) | Works (pulse once, settle) | Agent state changes |
| 7 | Dim unfocused panes | Works (client darkens text colours) | Works (built as `FOCUS_DIM`, off by default) | Works (layer opacity) | Which pane is live |

**Keying reliability.** We checked 3 risks. False matches: our demo prints a line in the exact active-border colour, and the client's sanitiser nudges it by 3 steps so the shader never touches it; phactory can always do this because it redraws every pane cell. Colour space: keys must be compared after converting to Display P3; with `alpha-blending = linear` or `window-colorspace = display-p3` the conversion changes, so the shader needs a switch (`KEY_SPACE`). Precision: values one step apart in very dark channels came back merged (sRGB 2 and 3 in red both matched), so we picked keys with no channel under 30 and a tolerance of 1.6 steps. True colour is required: keys only work if the client emits 24-bit colour; Ghostty always supports it.

## Cost

All **measured** with `measure.sh` on our own window (about 1760 x 1066 pixels), 12-15 s windows: CPU from `ps` cputime of our Ghostty process, GPU from `ioreg` "Device Utilization %" for the whole machine (no sudo). The first runs overlapped a heavy test run elsewhere on the machine, so we repeated the idle numbers once it had finished.

| Setup | At rest, CPU | At rest, GPU | Running the timeline, CPU | Running, GPU |
|---|---|---|---|---|
| No shader | 0.6% | 0-2% | 1.5% | 0-3% |
| Our shader, loop always on | 10% | 38% (42% before we precomputed the P3 keys) | 8.6% | 43% |
| Same shader without the halo | 10% | 11% | not run | not run |
| Our shader, loop off, client pokes frames only while animating | 0.3% | 0% | 1.6% | 5-17% |

What this means:

- **An always-animating shader never lets the screen rest.** At 38% GPU for one window, a colour cycle that runs forever is a real battery cost. The halo's 16 texture reads per pixel at 60 Hz are most of it.
- **"Animate on change, then rest" works in stock Ghostty.** With `custom-shader-animation = false`, Ghostty renders only when the terminal changes. During an animation the client rewrites one status cell every 16 ms (`PH_POKE=1`), so Ghostty renders 60 frames a second only then. We recorded it and the motion played normally. The price: the colour drift and the blocked pulse freeze between changes. It is glow on motion, then rest, so we recommend it as the default, with the drifting colour as the "full" setting.
- **Unfocused windows.** Our window was never focused during these runs (the cursor shows hollow in every still), and with `always` and with poking it animated normally. With the default `true` an unfocused window would freeze its shader animation until content changes. **measured** for the first part, **read** for the second.
- **Frame pacing.** The window recorder got about 50 frames a second of our window in both modes. Cell animation ran at a mean of 20 ms per frame with a worst case of 37 ms, on a machine under heavy load at the time.
- **Cheaper geometry later.** Because the shader already knows the focused pane's rect from the palette, it could draw that ring and its glow analytically with no texture reads at all, and keep keying only for small marks. We didn't build this.
- Not measured: external display, battery drain in watts (needs `powermetrics`, which needs sudo).

## Tier B: the ceiling, as a showpiece

`tierb/index.html` is a self-contained page (open it in any browser; `?loop=1` repeats). It isn't limited to a grid: each pane is its own layer, which is what an own build would give us with one Core Animation layer or Metal surface per pane. Every effect in it maps to something a native compositor does: spring animations, layer shadows, backdrop blur, masks. We recorded it headless with Python Playwright.

It plays the same actions as the tier A demo: panes spring into place, the active ring lags behind the pane and smears with 3 fading trails while it travels, a thin gradient line rotates around the active pane with soft bloom, the active tab's line slides through the same colours, inactive panes dim, the blocked tab mark bursts twice and then rests, the finder snaps in over a blurred backdrop, a temporary session gets promoted with a single green sweep, and an ended session flies from its finder row into a new pane.

Media: `media/b-timeline.mp4`, stills `media/b-*.jpg`, and `media/compare-same-actions.jpg` for the side-by-side.

**The visible gap between tier A shader and tier B**, from the comparison image:

- In tier B every pane moves with its content intact and sharp, several at once. In stock Ghostty only the focused pane's frame moves; content scaling during zoom smears text for about 200 ms.
- In tier B the popup fades out as well as in, and the session row can fly into a pane, because layers outlive the cells that drew them. In stock Ghostty the shader only has the current frame.
- Colour, glow and the thin line look about the same in both. The look of the chrome doesn't need our own build; the motion does.

**What our own build would cost.** From earlier spikes: a native window that views daemon-owned panes was about 680 lines of Swift on SwiftTerm (`research/spikes/native-client.md`, **measured** there). Using full libghostty to get your Ghostty rendering needs a host-fed IO mode; a public prebuilt has one but we were not allowed to run it, and cmux carries about 50 patches on its Ghostty fork for this and an external presenter (`research/codebases/cmux.md`, **read** there). So tier B means owning the native window and either a fork or a third-party prebuilt, and that's a large upkeep commitment for one person.

## Sessions, in both tiers

We applied the same rules to how sessions show up. In tier A (`media/a1-shader-sessions.jpg`) the session finder rows are cells, so they work in any terminal, and the shader adds only the breathing mark and popup glow:

- **Needs you**: amber `!`, the name bright, and the reason in amber ("needs you: approve rm -rf build/"), sorted first. With the shader the mark breathes; in tier B a bar on the row's left edge flares once when the popup opens, then holds.
- **Live**: a spinner at 4 Hz (it means "running right now") and a dim line of what it's doing ("claude · working 12m · 2 workers").
- **Parent with workers**: children indented under it with `├` and `└`, each with its own state mark, so a done worker shows a green check while its sibling still spins.
- **Temporary**: a `~` mark, dim text, and "temp · 4m"; in tier B italic with a dashed underline, so it reads as "not filed yet".
- **Promoted from temporary to a project**: the row changes to `project/name` with a green `✦`, and the row background fades once from green to normal over about 400 ms. In tier A we did that fade by animating palette entry 247, so it needs no shader and works in iTerm2 too. Tier B adds a single sweep of light across the row.
- **Past**: grey, with "ended 2h ago · ⏎ resume".
- **Resumed into a pane**: in tier A it's the "new pane" animation (the frame travels to the new pane). In tier B the row itself flies into the new pane's place and becomes it, which is the one effect only layers can do.
- **What's waiting on you**: the same rows filtered to "needs you", in the same popup.

## Keeping every effect meaningful

Your rule is that everything shown must carry meaning. Each effect is tied to one piece of state, and each has a restrained default and a full setting:

| Effect | State it carries | Default | Full |
|---|---|---|---|
| Active pane line | Where your keys go | Static key colour plus halo, brightens on focus change, then rests | Slow colour drift |
| Travelling frame | Focus moved, and from where | On, 160 ms | Plus ghost trail |
| Active tab line | Which tab you're in | Static | Drifts with the pane line |
| Blocked mark | An agent waits on you | Bursts twice when it becomes blocked, then holds steady | Keeps breathing every 2 s |
| Done mark | An agent finished | Settles once | Same |
| Working spinner | Running right now | 4 Hz | Same |
| Popup backdrop | Modal, keys go to the popup | Dim (cells), blur with shader | Plus scale in and out |
| Dim unfocused panes | Which pane is live | Off | On |
| Text bloom | Something new appeared | Off | A bloom on motion in another shader |
| One-time highlight | This just changed (promotion, new session) | On, once | Same |

Nothing animates at rest in the default: the screen only moves when state changes, which is also what keeps the GPU at 0%.

## Recommended visual direction, in 3 tiers

**Tier 0, works everywhere with no shader.** phactory draws complete chrome in cells: a full rounded border around every pane on all 4 sides, a thin line under the tab bar with the active span marked, state marks with fixed meanings, the popup with a dimmed backdrop, one-time highlights by palette animation. Layout changes animate in whole cells over 120-200 ms when the terminal keeps up. Chrome uses the reserved key colours, which are simply pleasant colours here. It must look finished in iTerm2 and plain Ghostty.

**Tier 1, stock Ghostty with our shader.** The same cells, plus `phactory.glsl` as the first shader in the chain: keyed recolour, chrome-only glow, the travelling frame, zoom and popup animations through the palette channel. Loop off by default, frames requested only while animating. The client always sends the palette signals (they're harmless elsewhere), so it never needs to know whether the shader is installed.

**Tier 2, our own build, later.** Per-pane layers fed by the daemon, so panes move with content intact, popups fade both ways, and shared-element moves become possible. It reads the same state the shader reads today, but from the daemon directly.

**Making shaders optional.** The client must never rely on the shader for meaning: every state is visible in cells (mark, colour, position). It can't detect the shader, so it sends signals unconditionally and they do nothing without it. It sanitises pane colours near the keys and re-emits any pane cell using palette 248-254 as true colour.

**When your own theme or shaders are in the chain.** If our shader runs after one with a bloom, that has already changed the key pixels and matching fails, so phactory's shader must be listed first. A theme only changes pane colours, so keys are unaffected. Your `alpha-blending` or `window-colorspace` setting changes the numbers keys arrive as, which the shader handles with one switch. A shader that keys on another colour does not interfere.

**Shipping and switching.** A script can edit files and send SIGUSR2 to every Ghostty process. A cleaner way: `ph setup` adds a single `config-file = ?~/.config/phactory/ghostty.conf` line to your Ghostty config (the `?` makes it optional, **read** in `Config.zig`), and that file holds the `custom-shader` lines. After that, phactory turns effects on and off at runtime through the flags byte in palette entry 249, with no file edits and no reload. We read the flags in the shader but didn't wire them to the features yet; today they're compile-time switches.

**What to design now so tier 2 is cheap.** Put the visual state in the daemon's model, not in the client's drawing code: focused pane rect before and after, the kind of change, popup state, per-session state, and the time of each change. The tier 1 client serialises that state into palette entries; a tier 2 build reads the same fields and animates real layers. Keep the key colours and the 7-entry palette layout as a small versioned protocol (the magic byte already carries a version).

## What this means for the design

- Draw all chrome in cells and make it complete without any shader. Borders on all 4 sides cost one cell per side and solve the thing tmux couldn't.
- Reserve 4 key colours and palette entries 247-254, and sanitise pane output against them. That's a few lines in the compositor.
- Ship one shader, first in the chain, with the loop off and frames requested only during animations. Default to rest; make the drift and pulse a "full" setting.
- Use the palette channel for anything geometric (rects, durations, flags), and key colours only for small marks.
- Keep animation state (what changed, from where, when) in the daemon model, so the same state drives cells, the shader and a later native build.
- Don't build our own Ghostty for colour or glow; build it only if springy multi-pane motion and shared-element moves turn out to matter in daily use.

## Not done / could not read

- No external display test, and no watt-level battery numbers (powermetrics needs sudo). GPU numbers are machine-wide and taken while other work ran for part of the session.
- We never focused our window (we don't send synthetic keys), so focused-only behaviour of `custom-shader-animation = true` is read, not measured.
- Runtime flags in palette entry 249 are read by the shader but not wired to features.
- The analytic (no texture read) ring and glow wasn't built, so its cost saving is an estimate.
- A first-frame offset in the popup scale-in, seen once, wasn't chased.
- The done-mark "settle" exists only in tier B; tier A shows a static green mark.
- Tier B is a browser mock of a native compositor. It shows what's possible, but we didn't build it in Swift or Metal, and its cost estimate comes from earlier spikes.

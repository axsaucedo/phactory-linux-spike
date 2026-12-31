# The ghost as a plugin

A small ghost floats over the panes of ph. When a session waits for you it says who and what in a speech bubble, and you can drag it out of the way. You named it a use case for plugins on 2026-12-26 (your words).

**It is a plugin now, by a detour.** Its session wrote it the same evening: it brings a macOS window of its own and lays that over Ghostty. The line for the list of plugins:

> `mascot`: a ghost over the window that says who waits for you. `ph mascot "words"`, `C-a G`. Needs macOS, Ghostty and Apple's command line tools.

It lies in `plugins/mascot`, and is not among the plugins that come with ph. This page is made from what that session found, in `WHAT-PLUGINS-LACK.md`. I have not run the ghost myself.

## Why it is a good use case

Every plugin so far has a place that is its own: a pane, a popup, a line in the sidebar, a row. The ghost has none. It lies over the panes of everybody else, and wants the mouse before they get it. So it stretches the one rule that all others live with: a plugin draws only in its own pane, and gives ph words for the rest.

## What works today

Tried by its session, in a ph and a window of its own:

- **It says who waits,** about 0.1 seconds after an agent has asked.
- **ph starts and ends it,** as the feed of any plugin. `1 waiting` stands in the sidebar.
- **`ph mascot "words"`** lets it say something, unless somebody waits.
- **`C-a G`** opens a popup with who waits, and Enter goes there.

**What the detour costs:** about 200 lines of Swift for the window, 1 to 2% of a processor core at rest, since it looks ten times a second where Ghostty is, and it works only over Ghostty on a Mac.

**Not tried by anyone:** your hand on it, your own ph, several Ghostty windows, and a real Claude or Codex that asks.

## The four pieces that are missing

| Piece | What happens today | Worth adding for all plugins? |
|---|---|---|
| **1. A picture that floats over all panes** | ph refuses it. A plugin can draw in its own pane and say words elsewhere | **Yes, in a small form,** if you want floating things at all. The plugin gives pictures and words. ph draws them, and keeps hold of the size, the place and a way to hide it |
| **2. The mouse comes to it first, and a click counts as yours** | A click goes to the pane under the ghost. And a plugin may move you only after you typed in its own pane. The ghost has none, so ph refuses to take you to the session that waits | **Yes, with the first.** ph does the dragging and tells the plugin only "it was pressed". That press allows it to move you once, as the key that opens a view does today |
| **3. The shader knows where it is.** The shader is the small program in Ghostty that draws ph's lights. It would cut the ghost where two panes meet | The macOS window lies above all that, so it is not cut | **No, it stays inside ph,** and comes with the first. The numbers that ph can tell the shader are all in use, so some must be freed |
| **4. Who waits, as news from ph** | A feed hears that a pane asks, but not the whole list in its order. The plugin asks for that after each event, and once a minute | **Yes, in any case.** It needs no floating layer, and any plugin that shows who waits would use it |

**The fourth stands alone.** It is small, and touches no decision. The first three belong together, and are one decision of yours.

## What the first three would look like

One more kind of line for a feed. **It does not exist:**

```
{"op":"float","pictures":["/path/00.png","/path/02.png"],"rows":5,"text":"release needs you: may I push?","move":6}
```

`pictures` are the frames of its motion, `rows` is its height in lines of text, `text` is the bubble, and `move` says for how many seconds it moves. An empty list of pictures takes it away, and so does the end of the feed. When you press it, the plugin gets `{"event":"pressed"}`.

- **It is the first exception to a decision.** So far a plugin gives only words for what stands outside its pane. ph would still do all the drawing, so a faulty plugin cannot cover your screen or see your other clicks.
- **Who else would use it?** A timer, or the progress of a long build. Nobody has asked for those. So today it is one feature for one use, and that is the honest argument against it.
- **One for each plugin, or one in all?** The ghost's session says one for each plugin. I would begin with one in all of ph, since each needs room in the shader's numbers, which are used up.

**The option that I would not take** is a free layer, where any plugin draws anywhere and gets the mouse.

**The other options** are to leave the ghost as it is, with its own window, or to build it into ph. Building it in needs the same work on the layer, the mouse and the shader.

## What I had wrong before

- I wrote that a plugin should name beforehand where a click leads. Letting the press count as your own act is simpler, and it follows a rule that is there already.
- I called the list of who waits a "perhaps". The ghost has to ask for it after each event, so it is a real gap.

## Faults found on the way

- **A program that a feed had started could not be stopped in the ordinary way.** The ghost stayed on the screen until it was killed by force. It was true, and in two more places: the check that an automation runs first, and the command that opens the phantom. It is mended.
- **If you drag something inside a pane and let go over another pane, the program never hears it.** It concerns the views of the 2D engine too. It is not mended yet, whatever becomes of the ghost.

## In which order

1. The dragging fault, for all views.
2. The news of who waits, for all plugins.
3. You decide on the floating thing. It touches the shader and the mouse of ph, so it is work for the session that builds ph.

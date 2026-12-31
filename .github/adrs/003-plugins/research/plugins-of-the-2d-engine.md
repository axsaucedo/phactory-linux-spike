# The projects of the 2D engine as plugins

Run on 2026-12-26 with the build of `feat/plugins-feed` and the first version of engine-2d, on made-up data, in a stand-in for Ghostty that kept the pictures. Nothing was changed in ph or in the engine. Each is one file, `~/.ph/plugins/NAME/plugin.conf`, with `e2d` on the `PATH` and ENGINE for the folder of engine-2d. A program there that `plugin.conf` names needs its whole path.

```
# home/plugin.conf
about = the orb and the map of your agents
run = e2d ENGINE/apps/home/home.js
view = e2d ENGINE/apps/home/home.js
key = O
place = tab

# timeline/plugin.conf
about = what the agents did over hours and days
run = e2d ENGINE/apps/timeline/timeline.js
view = e2d ENGINE/apps/timeline/timeline.js
key = T
place = tab

# blocks/plugin.conf (the project is called disk, which ph's own example has as its name)
about = where the space of a folder went, as blocks
run = e2d ENGINE/apps/disk/disk.js
view = e2d ENGINE/apps/disk/disk.js
key = B

# build/plugin.conf: only a command, since a view runs again after a restart of ph, and the build with it
about = a run of make as it happens
run = python3 ENGINE/apps/monitor/monitor.py
```

What was seen: the map, the timeline and the build monitor in a tab and a split, the blocks in a popup, all by key; the ones in tabs and the split again after `ph restart`. In the map, Tab and Enter on a session that has no pane yet, a row of the plugin `detached`, opened it in a tab, and it was answered there.

What was not: real Ghostty, the owner's real sessions in the timeline, the mouse.

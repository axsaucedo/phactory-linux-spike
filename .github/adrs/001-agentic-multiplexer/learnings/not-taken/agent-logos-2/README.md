# The playable spike for tool logos (not taken as it was)

**What it was.** A build of ph the owner could sit in front of, to judge a mark for each agent tool: our own marks against the official logos, and three ways to show an agent's state on its logo (the logo tinted with the state's colour, a small dot beside it, the tab's glow). It came with `play.sh`, which opened a private ph with stand-in agents.

**Why it was not taken.** It did its job: the owner picked from it ("the official and own logos are good, official by default but if not supported we can use own", no single logo at the left of a tab, and the tint), and the feature was then built afresh on main as `ph look tools`. This branch was deleted without a merge on 2026-12-23 and brought back from its last commit a day later, so that the spike itself is not lost.

**What it taught.**
- A picture through the kitty graphics protocol, tied to placeholder characters, is as sharp as the letters and costs nothing per frame; to ph a mark is then text.
- In those placeholder characters the underline's colour is read as the picture's placement number.
- A setting that was pruned leaves its name pinned by workflows: the spike could not call its setting `marks`.
- Tint is the only one of the three that still reads at one cell. With it, a state on a tab is a colour only, which the owner accepted.
- The official logos are trademarks: they are read from a folder on his Mac and never shipped or fetched.

## Its commits

Branch `spike/agent-logos-2`, from `6c41ce2`. They are in main's history through the merge of this folder.

- `9126a3f` feat: spike, the mark of a session's tool before its name
- `cb3fa37` feat: play.sh, to sit in front of the marks of the agent tools
- `2a7ed1d` docs: module graph with marks, which draw, core and list use
- `aaa98f0` fix: a mark in the tab bar has no piece of a wallpaper round it, and the sheets
- `8f6800f` docs: report on the marks of the agent tools, and two learnings
- `69b3a44` feat: spike, an agent's state on the logo of its tool
- `55cc46c` docs: report on states as logos, with the folder called logos

## The code

`code.patch` is everything the branch changed outside its own spike folder, against `6c41ce2`: 868 lines. Read it, or try `git apply --3way code.patch` on a branch from that commit.

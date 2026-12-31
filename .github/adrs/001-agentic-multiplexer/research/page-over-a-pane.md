# Proposal: a page opens over one pane, not over everything

Written 26 December 2026. Nothing is built. It waits for the owner's yes, and then it is sized before anyone builds it.

## What he said

"the ph show on popup is quite jarring and interrupting. I want to explore, is there a way in which we could have it that the popup opens not for the full screen but it opens as a popup on the current pane. And then if I want I can hit c-a z to make it the full screen. This would help because often i've wanted to do other stuff."

## Today

`ph view FILE` puts a popup over the whole tab, in front of whatever he was doing. When an agent calls it, the page lands in front of him wherever he is. Until this morning any key after `C-a` ended it.

## The proposal

A page belongs to one pane. It covers that pane's place and nothing else.

- **His other panes stay visible and alive.** `C-h`, `C-j`, `C-k` and `C-l` move to them as always, and the page stays on its pane.
- **`C-a z` gives the page the whole window,** and the same again puts it back on its pane. Built this morning for the popup.
- **`C-a s` and `C-a i` split it out** into a pane of its own, and `C-a c` puts it aside in a tab. Built this morning.
- **Closing it** gives the pane back as it was. The pane's program ran on underneath all the while.
- **Notes** work as now.

## The part that takes the interruption away

When an agent opens a page for him, it opens over **that agent's own pane**. If he is in another tab, nothing appears in front of him. The agent's row says that a page waits for him, in the way a session that needs him does, and `C-a N` takes him there. When he runs `ph view` himself, the page opens over the pane he is in.

So a page becomes something that waits for him, where today it is put in front of him.

## Two questions

| Question | With yes | With no |
|---|---|---|
| Over the agent's own pane, and never in front of him? | He is never interrupted, and goes to the page when he chooses | It opens over the pane he is in: smaller than now, still in front |
| Is this how every `ph view` behaves? | Every page is like this, and a flag asks for the old popup over the tab | The old popup stays, and a flag asks for the new way |

Recommended: yes to both.

## Limits that are known now

- **A narrow pane makes a narrow page.** Under about 60 columns a page is not readable, so there it would open over the tab as today.
- **A page over a pane is a new idea in the layout.** Today a popup is one thing that floats over a tab. How many lines this takes is not known, and a worker reads the code and says so before anything is built.
- **Pictures in a page** are drawn at the size of its place, so a page that moves between a pane and the whole window is drawn again each time.

## What it does not change

`ph view --split` and `--tab` stay as they are. Other popups of ph (the finder, the keys, the quick prompt) stay over the tab.

## What he answered, 26 December 2026

He read this page in ph view and left notes.

- Over the agent's own pane, and never in front of him: **"yes"**.
- This is how every `ph view` behaves: **"yes"**.
- On `--split` and `--tab`: "ok i see they split and tab. i mean yes that makes sense. and also as i had stated if in the popup i run the shortcuts it would open it in the other respective location. I should also have a --fullscreen or --full option that has this behaviour of global. then i should also be able to run c-a z to full screen the pane (which includes the popup."

So, added to the proposal: an option, `--full`, opens a page over the whole tab as it does today; and `C-a z` on a pane that has a page over it gives the pane with its page the whole window, as zoom does for any pane. The keys that move a page to a split or a tab stay as built this morning. Next: a worker reads the code and says what it takes, in lines, before it is built.

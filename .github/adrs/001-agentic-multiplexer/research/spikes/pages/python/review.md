<review-page name="φactory" key="phactory-review-2" old="phactory-review" round="2">

# φactory, your review

Everything that waits on you is on this page, in the order we'd do it. Your ticks, picks and comments stay in this browser. When you're through, or halfway, copy your review and paste it back to us. Last updated 23 December 2026.

> **What changed since you last looked.** What you wrote before now stands in a box you can't edit, with an empty one under it for anything new.

<review-section id="try" tick="I've tried it">

## To try

Our tests drive the real ph, but with stand-ins for the agents and the terminal unless a card says something else.

<review-card id="try-overview">

### 6. The overview

> Try it and say if it works.

A popup with every tab and pane: what runs there, its state, since when, and what it asks. Whoever waits for you comes first in its tab.

#### How to try it

1. Press [[C-a w]] with a few agents open.
2. Type to filter, move with the arrows or [[C-j]] and [[C-k]], and press [[Enter]] to go there.
3. Close it with [[Escape]].

#### What to look for

- The pane that has waited longest is selected already, so [[Enter]] goes straight to it.
- On the right is the end of the selected pane's screen.
- We only tried it with stand-in agents.

</review-card>

<review-card id="try-sidebar">

### 7. The sidebar

> Use both for a few days, then pick one.

The same list as the overview, always in view at the left. You wanted to feel which of the two is better.

#### How to try it

1. Press [[C-a g]] to open it and go into it, and again from inside to close it. Card 23 has all its keys.
2. In it, [[j]] and [[k]] or the arrows move, [[Enter]] goes to the pane, [[Escape]] goes back.
3. Make it wider or narrower, from 26 to 56 columns:
   ```sh
   ph look width=40
   ```

#### What to look for

- The panes make room for it and get it back.
- In a window under 110 columns there's no room, and [[C-a g]] opens the popup instead.
- We only tried it with stand-in agents.

#### Your pick

- [both] Keep both
- [popup] Only the overview, [[C-a w]]
- [sidebar] Only the sidebar, [[C-a g]]

We recommend nothing here. Use both for a few days first.

</review-card>

</review-section>

<review-section id="decide" tick="Decided">

## Decisions

Pick one, and the item is ticked. A comment works as an answer too.

<review-card id="dec-banners">

### B. Do the banners from ph stay on?

> Pick one.

They're on after `ph setup full`. You can leave them on and adjust as they annoy you, or go back to only the list from card 13 until you've read it.

#### Good to know

- An example: we expect about 25 a day. If 15 of those turn out to be jobs you didn't care about, the list shows it without interrupting you.
- To have only the list again:
  ```sh
  ph notify mode=log
  ```

#### Your pick

- [now] Leave them on
- [week] Only the list for a week, then I decide
- [never] I don't want banners from ph

</review-card>

</review-section>

<review-section id="yours" tick="Done">

## Yours to do

One-time steps outside ph that only you can take.

<review-card id="do-upstream">

### Y5. Three contributions to libghostty-rs

> Do this once, when you have the time. Only you can send them.

We found three things worth sending upstream. You send them yourself, and ph doesn't depend on any of them.

#### How

1. Read what each of the three changes, and why.
2. Start with the smallest, a one-line fix of the minimum Rust version. Run its checks yourself before you send it.
3. Replace the author in the patch files with your GitHub no-reply address.

#### Good to know

- The second is a soundness issue (#102). For the third, additions for version 1.1.0, we'd hold or ask first, since the maintainer has a branch of their own.

</review-card>

</review-section>

<review-section id="info" closed>

## For your information

<review-row id="try-quick">

### 9. The quick prompt

It's being rebuilt the way you settled it (T). You get a card to try when it's there.

</review-row>

</review-section>

<review-section id="answered" closed>

## Answered

<review-row id="settle-quick" round="2">

### T. The quick prompt

**You:** A popup with one line, and a project selector on a key of its own.

**We:** Being built now. [[Tab]] goes through the agent tools. [[ctrl+o]] opens the project selector: temporary first, then the current folder, the folders of open sessions, and search. [[Enter]] starts it in the popup, the split keys move it out, and closing discards it. (23 December 2026)

</review-row>

</review-section>

</review-page>

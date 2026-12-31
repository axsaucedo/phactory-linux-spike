# Plan: a page stands over one pane

Written 26 December 2026, from reading the code at `0e002fe1`. Nothing is built, compiled or run. The line counts come from going through each function that changes, not from a trial. The proposal and the owner's yes are in `page-over-a-pane.md`.

## How it works today

1. A tab is a tree of splits. Each leaf of the tree is the number of one pane, and the tree says which box on screen that pane has.
2. Each tab remembers which of its panes is in front. That pane gets the keys.
3. The popup is one more pane that is in no tree. ph has room for exactly one, whatever tab is in front.
4. While there is a popup it gets all keys, before any pane of a tab. `C-h`, `C-j`, `C-k` and `C-l` do nothing of ph's then.
5. Its box is a share of the window. It is drawn last, over the finished picture, and all under it is dimmed.
6. A zoomed pane stays in the tree, and its tab notes its number. It is drawn over the others in a box of 94 by 92 percent of the panes' place, and only its own program is told a new size.
7. A page of `ph view` is a popup with a file for notes. `C-a z` gives it 100 percent of the window. This is not the zoom of line 6.
8. When any pane closes, ph finishes its notes file first and then says that the pane is closed.

## The design: the page stands on a pane

The page is an ordinary pane that is in no tree, as the popup is. It has one new fact: the pane it stands on. The tree keeps the pane under it, and ph asks two small questions where it matters: "what stands on this pane?" and "what does this one stand on?".

```mermaid
flowchart LR
  T[tab: tree of splits] --> A[pane A, the agent]
  T --> B[pane B]
  P[the page] -- stands on --> A
```

- **Who is drawn, clicked and typed into:** the page, wherever the pane under it would have been.
- **Who is in the tree, the sidebar, the tab's marks, the saved layout and `C-a N`:** the pane under it, as if nothing had happened.
- **Both have the same size.** So the program under the page is told a new size only when its place changes, and closing the page shows it at once.

### The others, and why they lost

| | (a) page stands on a pane | (b) today's popup with a box and a pane | (c) page takes the pane's leaf, the pane is hidden |
|---|---|---|---|
| New machinery | 1 fact on a pane, 3 small lookups | The one popup becomes a list, and "has the keys" is no longer "is open": 42 lines use the popup and each must be looked at | A hidden pane that is in no tab: 8 walks through the tree and 40 questions "which tab is it in?" lose the agent |
| Focus | Follows from the pane in front | A new rule beside the old one | Free |
| `C-a N` and the row | Work, as the agent never left its tab | Work | Must be taught, or the agent's row is gone from the sidebar |
| `ph restart` | The page goes, the pane comes back | The same | The saved tree has the page in it, so it must be put back before each save |
| Pictures when the size changes | The page draws itself again, as today | The same | The same |
| Mouse | The page has the pane's box, borders can still be dragged | Clicks outside must stop closing it | Free |

(a) is the least. (b) looks smaller, but only one popup can exist, and 2 agents with a page each need 2.

### What each point becomes

- **1, whose place.** As above. `C-h/j/k/l` leave the page and come back to it. A click on another pane goes there and no longer closes the page.
- **2, which pane.** The caller's pane. A call from outside of ph takes the pane in front. No rule is needed for "agent or owner": the page has the focus if the pane under it had it. If he is elsewhere, the pane is marked as `ph needs "read plan.md"` would mark it. That gives the row, the count, `C-a N` and the notification, all built already. The mark goes when the page closes, as a need stays until it is answered.
- **3, `C-a z`.** The tab's zoom, on the pane under it, so both get the size. With a page the box is the whole window, as his `C-a z` does since this morning, and not the 94 by 92 of other panes. It also works for a pane that is alone in its tab, where zoom does nothing today: there it covers the sidebar.
- **4, `--full`.** Today's popup, untouched.
- **5, `C-a s`, `i`, `c`, `!`.** The code of this morning carries over: the page is put into the tree and keeps its place, its notes and an open note. It now needs to be told which page and which pane, where it took "the popup" and "the pane in front". `ph move-pane` and `ph zoom` too.
- **6, under 60 columns.** See below: this one is changed a little.
- **7, closing.** `q`, `C-a x`, and Escape where the program has no use for it. A zoom that began with the page ends with it. The notes file needs no change.
- **8.** `--split`, `--tab` and the other popups are not touched.

### Four cases that the proposal does not name

- **A narrow pane while he is elsewhere.** Point 6 says "over the tab", point 2 says "never in front of him". Today's popup is always over the tab he is in, so it cannot do both. So the page stands on its narrow pane and waits, and is zoomed at the moment he comes to it. When he runs `ph view` himself that moment is at once, so he sees the same as with `--full`, a little larger.
- **The agent's pane closes while he reads.** The page takes its place in the tree and he reads on. It would be bad to lose a page because an agent has ended.
- **A second page on the same pane** is refused, with the name of the first. Today a second is refused in all of ph, so this is less strict.
- **An agent that itself runs in a popup** (the quick prompt) is in no tab. `ph view` from there is refused as today.

### After `ph restart`

Today a page in the popup does not come back, and its notes file ends with `closed early: ph stopped`. A page on a pane does the same, and the pane under it comes back like any other. If ph dies, the page's program is found by the saved list of programs and ended, with no new code. The page is only left out when the tabs are put back, which already looks at the tree alone.

## The numbers

| File | + | - | What changes |
|---|---|---|---|
| `src/core/popup.rs` | 90 | 16 | New: `Over` (the pane it stands on, its title, whether that was zoomed), `page_on`, `top`, `under`, `request_page`. Changed: `leaves`, `take_out`, `escape_closes`, `zoom_box` |
| `src/core.rs` | 47 | 10 | `focus`, `open`, `pane_output`, `close_pane`, `sees`, `mark_seen`, `focus_pane`, `tab_of`, `rects`, `boxes`, `relayout`, `next_to` |
| `src/core/requests.rs` | 24 | 12 | `request`: a new op `page`, and `resize-pane`, `swap-pane`, `move-pane`; `tab_panes`, `zoom`, `snapshot` |
| `src/core/keys.rs` | 12 | 9 | `input_events` (Escape), `root_binding_do` (into the sidebar ends the zoom), `binding`, `mouse` |
| `src/core/pane.rs` | 7 | 1 | 2 fields: what it stands on, and the page that waits on it |
| `src/core/children.rs` | 6 | 0 | `settle`: a page that waits counts as a need |
| `src/view.rs` | 6 | 3 | `asked`, `view`: `--full`, and the new op as the default |
| `src/fx.rs` | 5 | 1 | `update_panes`: a page that covers a pane does not slide in like a split |
| `src/core/render.rs` | 4 | 3 | `compose`: the page's title, and which box floats |
| `src/rows.rs`, `src/proto.rs` | 4 | 3 | the help of `view` and `page`; comments |
| `src/main.rs`, `src/core/list.rs` | 2 | 2 | `panes` (`over` in `ph ls --json`), `list_mouse` |
| **ph** | **207** | **60** | |
| test runner | 8 | 5 | `SPane`, `flatten`, `invariants` (two panes may share a box), `same_layout` (a page does not come back) |

Expect 200 to 260 added lines. `src/layout.rs`, `src/draw.rs`, `src/core/saved.rs`, the shader and `ph-view` are not touched. For comparison, this morning's change of the popup's keys was 41 lines added and 9 removed under `src/`. Beside the code: `docs/protocol.md`, `docs/guide.md`, `adrs/client.md`, `adrs/features.md` and `src/skill.md`, which tells agents today that a page takes his keys.

### Workflows that exist: 11 change

9 of them are about the page itself (scroll, select, notes, clicks at exact places). They get `--full` on the command and keep every expectation. That is 16 lines, and it keeps the old way tested.

| Workflow | Lines that get `--full` |
|---|---|
| `g04-view-page` | 16 |
| `g05-view-notes` | 15, 34, 42 |
| `g08-view-swipe` | 13 |
| `g09-view-select` | 10 |
| `g10-view-notes-ends` | 49, 58, 70 |
| `g12-view-clicks` | 19 |
| `g13-view-note-keys` | 13 |
| `g14-view-to-a-pane` | 15, 45, 51, 61 |
| `g15-view-beside-sidebar` | 16 |

2 take the new default, so what they expect changes, 9 lines in all, with his words of 26 December 2026 at the top of each:

- `g06-view-others`: lines 21 and 30, `popup=p3` and `popup=p5` become an empty `popup=` with the focus on that pane over S.
- `pl06-opens`: lines 15, 28, 32, 35 and 48 in the same way, and lines 51 and 52, where Escape closed a popup that is a page on S now.

`g07` and `g11` stay as they are (`--print`, `--tab`), and so does `pl05`, where `ph view` is refused.

### New workflows: 5

- `g16-page-on-a-pane`: covers only its pane, the keys and the mouse go in and out, the program under it runs on, close, restart, crash.
- `g17-page-waits`: an agent in another tab opens a page. Nothing moves in front of him. The row, the count, the notification, `C-a N`, and the notes file only at the end. A second page is refused.
- `g18-page-zoom`: `C-a z` there and back, with a pane alone in its tab, with the sidebar, and `ph zoom`.
- `g19-page-moves`: `C-a s`, `i`, `c`, `!` from a pane that is not the last one, the agent's pane closes under the page, `ph close-tab`.
- `g20-page-narrow`: under 60 columns, by himself and by an agent while he is elsewhere.

## What is uncertain

1. **How it looks when the page appears.** To the shader one pane goes and another comes in the same box, which it draws today as a split that slides in. And nothing is dimmed any more, so only the title says that a pane is under the page. The 5 lines in `src/fx.rs` are the least sure of the table. First thing to try: step 2 in the staging copy (`ph --dev`), and the owner looks.
2. **Typing at the agent that opens the page.** He asks an agent for a page and types on in the same pane: the page comes in front and takes the keys. That is as today, and as approved, but it is the one interruption left. The way out would be that a page waits also there if he typed in the last 2 seconds. Not in this plan.
3. **The mark until the page closes.** This is how a need works. If it nags, it can go when he has first seen the page: 1 condition.
4. **Reading at 60 to 80 columns.** The page lays itself out anew for each size and stays at the same line, which `g04` checks for one change of the window. Nobody has read a table or a wide picture at 60 columns. First thing to try: `ph view --split` in a window of 130 columns, which needs no code.
5. **How long a page takes to draw again** on `C-a z`. It drops all its pictures and makes them new. Not measured here. The same split and a long document show it.

## Steps

Each can be merged alone, and each has a workflow that fails before it and passes after.

1. **`--full`.** It means what `ph view` does today, and the 9 workflows say it. `g04` with `--full` fails before: no such option.
2. **A page over the pane he is in.** The new default when he runs it, or an agent whose pane has the focus. Focus, keys, mouse, Escape, closing, restart, and the keys to a split or a tab, since a page has those today. If the caller is elsewhere it is still today's popup. `g16`, `g19`, and the changed `g06` and `pl06`.
3. **A page that waits.** The caller is elsewhere: the page stands on its pane, and the row, the notification and `C-a N` say so. This is the step that ends the interruption. `g17`.
4. **`C-a z` on a page.** The whole window and back. Between step 2 and here it is the zoom of any pane. `g18`.
5. **The narrow pane.** `g20`.
6. **The look, and the words.** What he says of step 2 in the staging copy, then the guide, the decisions and the skill for agents as a last read. The files for a step change with that step. A check of the shader's numbers, as `z03` does for zoom, that a page does not slide in.

Steps 1 to 3 give him what he asked for. Nothing waits for an answer from him before step 1. The three choices to tell him are the whole window for `C-a z` on a page, the narrow pane that waits, and the mark that stays until the page closes.

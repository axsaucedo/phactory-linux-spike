# What the first trial found, and what was done, 26 December 2026

For your review, on the branch `fix/the-interface-after-the-first-trial`.

**Not done or not seen:**

- Nobody has seen the phantom's colour in a real Ghostty. The pictures below are the real shader, run off screen.
- The time that the colour costs the graphics card was not measured. It is only drawn with the phantom in front, and for half a second after.
- The bench and the battery did not run.
- The phantom's own row "1 thing still running" under TO READ is as it was: it comes each time the phantom ends a turn while its own wait goes on. That is noise, and you did not ask for it to go. To decide.

**How the causes were found.** From a log, which was only read, and by running the same demo in a ph of its own.

## Your 13 points

1. The phantom's colour. **ph.** All of the window between the two bars has one deep tone of the theme with the phantom, and with no tab else. It rises from the foot in half a second and runs out as you leave.
2. History and hidden in the sidebar. **ph.** History is an entry under what waits, to search in. The hidden sessions are at the end of the tabs, which Tab shows.
3. Nothing more was added. **The demo.** The stand-in could not run `ph needs`, so `engine` and `water` never asked, and `harness` took its row along as it died. What you saw as holding up work was `cart`, left over from an older plugin test, and the phantom's question about its folder. The demo is mended.
4. Red, and long text. **ph.** What holds up work is amber, what broke off red, what is done green. A row begins with the name of the session, bold, its age at the right, and the words under it.
5. The tabs at the left. **ph.** Tab in the sidebar shows them. Each session has one line, which does not move when something is ready. ph keeps which list you had.
6. `C-a w`. **ph.** The cursor is in the search.
7. `sound` was gone. **Both.** It was there, under the name `phfake`. The demo ran the stand-in under that name, and ph showed the program. A row now has the session's name whatever the program is, and a finished one stays under `hidden` until you close it.
8. Hidden and history within reach. **ph.** As you said: hidden with the tabs, history with what waits.
9. `C-a b` led to the phantom. **ph.** You had been with the phantom last. Now it leads to the tab you were in before, and to the phantom only when no tab is left.
10. `C-a !`. **ph.** You pressed it in a tab with one pane, where it did nothing useful and said nothing. It is no key for hiding any more, and where there is nothing to do it says so. `C-a b` in a hidden session gives it its tab again.
11. `water`, the banner and `C-a N`. **The demo, and the settings of the staging copy.** `water` never asked, so `C-a N` had nowhere to go. A new ph only writes notifications down (`mode=log`), so no banner could come. The way itself works, with a real `ph needs` from a hidden pane, and is a test now. The banner says `water` and not `engine`. The key is `C-a n`.
12. `C-a o` and `C-a O`. Nothing done.
13. The history command. Nothing done.

## The keys now

| Key | What it does |
|---|---|
| `C-a n` | the next session that waits for you. `C-a N` still does it, for one version, in no list |
| ctrl+tab, `C-a 1`..`9`, `alt-1`..`9` | the next tab, or one by its number. `C-a n` was the next tab, and got no other key: these are quicker |
| `C-a b` | hide the tab. In a hidden session: give it its tab again |
| `C-a !` | take a pane out of a split, to a tab of its own |
| `C-a w` | the overview, in its search. Down leads into the list, where `j`, `k`, `m`, `p` and `e` are keys |
| Tab in the sidebar | what waits, or the tabs. A click on its title too |

## The sidebar at 20 columns

Captured as text from a ph of its own with stand-ins. `✻` stands for the logo. At the left what waits, at the right the tabs, after Tab.

```
╭─ waiting ────────╮    ╭─ tabs ───── Tab ─╮
│ /  search        │    │ /  search        │
│ +  New           │    │ +  New           │
│ @  Automations   │    │ @  Automations   │
│ #  Projects      │    │ #  Projects      │
│ ──────────────── │    │ ──────────────── │
│ HOLDS UP       2 │    │ φ ✻ phantom      │
│ ✻ engine     now │    │ 1 ✻ phactory     │
│  May round 2     │    │ 2 ✻ engine   now │
│  start as        │    │ 3 ✻ shop         │
│  proposed? It d… │    │ 4 ✻ harness  now │
│ ✻ water      now │    │ 5   docs         │
│  The water       │    │                  │
│  shader needs a  │    │ hidden         2 │
│  40 MB texture…  │    │   ✻ sound    now │
│                  │    │   ✻ water    now │
│ BROKE OFF      1 │    │                  │
│ ✻ harness    now │    │                  │
│  ended with an   │    │                  │
│  error           │    │                  │
│                  │    │                  │
│ TO READ        1 │    │                  │
│ ✻ sound      now │    │                  │
│  finished        │    │                  │
│                  │    │                  │
│ ──────────────── │    │                  │
│ !  History       │    │ ──────────────── │
│ 2 hidden         │    │ 2 hidden         │
│ 2 work, 2 idle   │    │ 2 work, 2 idle   │
│ =  Settings      │    │ =  Settings      │
│ ?  Keys          │    │ ?  Keys          │
╰──────────────────╯    ╰──────────────────╯
```

No question stands in the tabs: a row that grew would move the others.

## The phantom's colour

Two looks were thought of. **Built:** the whole window is filled. **Not built:** only the sidebar is filled, from the φ down; with the sidebar closed nothing would tell the phantom from a tab.

## To try it again

After this is merged, in the main checkout:

```sh
make tools dev-reinstall
tools/demo/setup.sh
ph --dev
```

`setup.sh` says what to try, and that it turned notifications on in the staging copy. While you watch, run `tools/demo/later.sh` in another terminal: `water` asks, `harness` breaks off, `sound` finishes. If no banner comes, `ph --dev notify` says why.

## Tests

New: `hd06`, `hd07`, `sv01`, `sv02`, `o36`, `k39`, `dm01`, and a part of `make shader-check`.

Changed with your words, since they pinned what you wanted otherwise:

- The names in the rows and the amber: `j04`, `k01`, `k03`, `l28`, `o01`, `o02`, `o05`, `o07`, `o10`, `o18`, `o20`, `o22`, `wl01`.
- The search in `C-a w`: `b04`, `k03`, `o01`, `o08`, `o09`, `o13`, `o14`, `o18`, `o21`, `o22`, `o23`, `o24`, `o33`, `o34`.
- The sidebar's title, its row for the history, and Tab: `o02`, `o04`, `o05`, `o06`, `o10`, `o11`, `o12`, `o14`, `wl01`, `wl03`.
- `C-a b`: `hd02`, `hd05`.
- `C-a n`: `a12`, `b02`, `g17`, `g20`, `hd03`, `hd05`, `k05`, `pl09`, `pl10`, `pl17`, `w01`, `w09`, `w15`, `w16`; and ctrl+tab for the next tab in `f2b`, `hd02`, `k08`, `w12`.
- One setting more, and the version of the shader's numbers: `l14`, `y04`, `l01`, `p05`.

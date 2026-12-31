/* ======================================================================
   The scenarios. Each step presses real keys in the mock or changes what
   the agents do, so what you see is the same code as the mock above.
   ====================================================================== */
const pk = (w, key) => Object.values(w.panes).find(p => p.key === key);
const add = (w, s, tab, key) => { const p = w.agent(key), t = w.tab(s, tab, p); w.panes[p].born = performance.now(); return t; };
const quiet = w => { for (const p of Object.values(w.panes)) if (RANK[p.st] >= 4) { p.st = "working"; p.at = clock() - 200; p.msg = ""; } return w; };

const SCENES = [
  { id: "day", name: "Starting the day", world: () => { const w = WORLDS.day(); for (const p of Object.values(w.panes)) { if (isAgent(p)) { p.st = "idle"; p.msg = ""; p.resumed = true; p.acts = []; p.at = clock() - 5; } else { p.body = null; p.run = false; p.prog = "sh"; } } return w; },
    steps: [
      ["You restarted the Mac last night. You open Ghostty, type <code>ph</code>, and the window comes back in the space you left. Tabs, splits and resumed agents come back like this today. We'd add the spaces and which one your window was in."],
      ["The dev server and the editor didn't come back, as today: their panes are shells in the right folder. The sidebar says nobody waits on you, so you can pick where to start.", null, w => { w.goTab(w.sp().tabs[2]); }],
      ["You look at the next line of work. <kbd>C-a )</kbd> and <kbd>C-a (</kbd> go through the spaces, the same keys tmux uses for sessions.", ["C-a", ")"]],
      ["You tell stock-sync to carry on, and it starts. Its mark changes in the pane, the tab and the sidebar at once.", ["Enter"], (w, wd) => { pk(wd, "stock").typed = "carry on with the batch import"; }],
      ["Then back to checkout. Inside the sidebar you could also press <kbd>1</kbd>.", ["C-a", "("]],
    ] },
  { id: "three", name: "Three lines of work", two: true, world: () => WORLDS.day(), start: (w, wd, w2) => { w2.goSpace(wd.spaces[1].id); w2.open = false; },
    steps: [
      ["You have checkout, search and ops going. The upper window shows checkout and a second Ghostty window shows search, for example on your other monitor. Today both windows would show the same screen."],
      ["You change tab in the upper window and the lower one stays where it is. Each window remembers its own space and tab.", ["C-a", "2"]],
      ["In the lower window you move on to ops. The sidebar is folded there, because each window keeps its own.", ["C-a", ")"], null, 2],
      ["Both windows list the same people waiting, because it's one daemon. When you handle one in either window, it leaves both lists.", ["C-a", "N"], null, 2],
      ["The lower window went to search and you answer stock-sync there. The list in the upper window gets shorter too.", ["1"], null, 2],
    ] },
  { id: "blocked", name: "Blocked in another space", world: () => { const w = quiet(WORLDS.day()); return w; }, start: w => { w.open = false; },
    steps: [
      ["You work in checkout with the sidebar folded. The strip on the left has one number per space and one mark per agent, and everybody's busy."],
      ["stock-sync, over in search, wants to run a migration. The strip counts it at the top, the tab bar says <b>search ▲1</b> at its right end, and the status line counts it as it does today.", null, (w, wd) => { wd.set(pk(wd, "stock"), "blocked", "run make migrate?"); }],
      ["<kbd>C-a w</kbd> asks who's waiting. The sidebar opens over your panes, so no program is resized, and the selection is on whoever has waited longest.", ["C-a", "w"]],
      ["Enter takes you to the pane and the sidebar goes away. <kbd>C-a N</kbd> does both steps in one when you don't need to read first.", ["Enter"]],
      ["You read the command and answer it in the agent's own prompt.", ["1"]],
      ["And back to checkout, where your tab and pane are as you left them.", ["C-a", "("]],
    ] },
  { id: "park", name: "Parking a line of work", world: () => { const w = WORLDS.day(); w.set(pk(w, "stock"), "idle"); return w; },
    steps: [
      ["The search work has to wait until next week, but 3 agents and a shell are open there."],
      ["You go into the sidebar and down to search.", ["C-a", "w"], w => { }, 1, w => { w.sel = "s:" + w.world.spaces[1].id; }],
      ["<kbd>p</kbd> parks it. 2 agents are still working, so we ask first.", ["p"]],
      ["Parked means that its programs are stopped and the layout and agent sessions are kept. It drops to the bottom of the list, stops asking for you, and gives its memory back.", ["Enter"]],
      ["Next week you press Enter on it. It comes back the way everything does after a restart: agents resumed, shells in their folders, but no scrollback and no running programs.", ["Enter"]],
    ] },
  { id: "lead", name: "A space for an orchestrator", world: () => quiet(WORLDS.day()),
    steps: [
      ["You want one agent to run the 4.2 release, with room to start others. You stay in checkout."],
      ["You make a space called release and start the lead agent in it.", ["C-a", "S"], null, 1, (w, wd) => { w.prompt = null; const s = wd.space("release"); add(wd, s, "lead", "lead"); w.goSpace(s.id); }],
      ["Then you go back to your own work. The spaces wrap around, so the next one is checkout.", ["C-a", ")"]],
      ["The lead starts 2 agents with <code>ph new</code>. They land in its space, because a command from a pane opens in that pane's space. Your focus doesn't move, as today.", null, (w, wd) => { const s = wd.spaces[3]; add(wd, s, "changelog", "change"); add(wd, s, "smoke", "smoke"); w.unfold.add(s.id); }],
      ["One of them needs a permission. The lead can see that it's blocked, but it isn't allowed to answer for you, so it comes to your list.", null, (w, wd) => { wd.set(pk(wd, "smoke"), "blocked", "run make reset-staging?"); }],
      ["You jump there, answer, and leave the rest to the lead. A space is also an easy thing to grant to an agent.", ["C-a", "N"]],
      ["When the release is out you go to the space in the sidebar and close all of it with <kbd>x</kbd>.", ["x"], (w, wd) => { const s = wd.spaces[3]; for (const p of wd.panesOf(s)) wd.set(p, "idle"); w.goSpace(s.id); w.enter(true); w.sel = "s:" + s.id; }],
    ] },
  { id: "temp", name: "A throwaway space", world: () => quiet(WORLDS.day()),
    steps: [
      ["A question comes up that has nothing to do with checkout."],
      ["<kbd>C-a T</kbd> opens a throwaway space with one shell. Its name starts with ~ and it's lilac everywhere, so you can't mistake it for real work.", ["C-a", "T"]],
      ["You ask your question. You can split and open tabs here like anywhere else.", null, (w, wd) => { const s = w.sp(), old = w.tab(); s.tabs = []; delete wd.tabs[old.id]; w.at[s.id] = add(wd, s, "claude", "regex"); }],
      ["You close it, and because it's the last pane we ask: wipe it, or keep it?", ["C-a", "x"], (w, wd) => { wd.set(pk(wd, "regex"), "idle"); }],
      ["This one turned out useful, so you keep it.", ["2"]],
      ["You give it a name and it's a normal space from here on. The agent in it never stopped.", ["Enter"], w => { w.prompt.text = "hostnames"; }],
      ["The next one isn't worth keeping.", ["C-a", "T"]],
      ["Close, Enter, and it's gone.", ["Enter"], w => { w.closePane(); }],
    ] },
  { id: "narrow", name: "A narrow window", cols: 84, world: () => WORLDS.day(),
    steps: [
      ["This window is 84 columns wide, about half a laptop screen. An open sidebar would leave the agents 50 columns, so under 110 columns we always fold it to the strip."],
      ["<kbd>C-a b</kbd> still opens the sidebar, but it lies over the panes.", ["C-a", "b"]],
      ["You pick a tab and it gets out of the way.", ["Enter"], w => { w.sel = "t:" + w.sp().tabs[1]; }],
      ["Zoom works with it: one pane, the strip and nothing else.", ["C-a", "z"]],
    ] },
  { id: "floor", name: "22 panes, 4 spaces", world: () => WORLDS.floor(),
    steps: [
      ["A full floor: 22 panes in 4 spaces, 17 of them agents. Only the space you're in is unfolded, and the others are one line each with their counts."],
      ["The row marked <kbd>C-a N</kbd> is where that key takes you next: blocked agents first, then finished ones and errors you haven't seen, oldest first. That's the order the key has today.", ["C-a", "N"]],
      ["You answer stock-sync. The sidebar has unfolded search, because that's where you are now.", ["1"]],
      ["Again, and you're in ops with the terraform plan.", ["C-a", "N"]],
      ["Yes, apply it.", ["1"]],
      ["You go into the tree to look at ops and search side by side, so you unfold search too. It scrolls when it runs out of rows.", ["C-a", "w"], null, 1, (w, wd) => { w.unfold.add(wd.spaces[1].id); w.enter(true); }],
      ["Folded, all 17 agents still fit in 6 columns.", ["C-a", "b"], w => { w.leave(); }],
    ] },
];

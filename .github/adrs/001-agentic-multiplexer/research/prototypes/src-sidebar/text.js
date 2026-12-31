/* ======================================================================
   What the page says about each option, the needs, the scores, the questions.
   ====================================================================== */
const INFO = {
  today: { short: "Today", name: "Today", line: "What <code>ph</code> draws now, to compare with.", rows: [
    ["Shows", "Every tab with one mark per agent, the agent's words on its own pane, and how many agents need you at the bottom right."],
    ["Misses", "You can't read what an agent in another tab wants, or how long it has waited. When the tab row is full, the last tabs run off the edge."],
    ["Keys", "<kbd>C-a N</kbd> goes to whoever waits longest. With 3 waiting it only goes back and forth between the 2 oldest."]] },
  A: { short: "A. Popup list", name: "A. No sidebar: better tabs and titles, and a list on a key", line: "Nothing takes room. <kbd>C-a w</kbd> opens a popup with everyone in it, whoever waits first.", rows: [
    ["Shows", "Tabs with their name, their most urgent mark and how long it has waited. The list has every pane, and under it the last rows of the one you're on, so you can read what you'd be approving."],
    ["Opens, closes", "<kbd>C-a w</kbd> opens it, <kbd>Esc</kbd> closes it, and going somewhere closes it too."],
    ["Keyboard", "Type to find, arrows or <kbd>^j</kbd> <kbd>^k</kbd> to pick, <kbd>Enter</kbd> to go there."],
    ["Mouse", "Click a row to go there, click outside to close, click a tab as today."],
    ["Motion", "The popup rises over a dimmed screen, and the light under the tabs slides to the one you pick. The shader spike showed both."],
    ["Adds", "With 4 waiting in 4 tabs you read all 4 with one key, where today it takes a visit to each. You still have to think of pressing it."]] },
  B: { short: "B. Tabs move in", name: "B. Your idea: tabs in the sidebar while it's open, on the top row while it's closed", line: "Each tab is drawn once, and beside its name there's room for what its agent says. Closed means gone, with no compact strip.", rows: [
    ["Shows", "Number, name, mark and time for each tab, and a second line with the words of its most urgent agent. When rows run out, the second lines of working agents go first."],
    ["Opens, closes", "<kbd>C-a b</kbd>. Every program in front is resized once each time, and your tabs move from one place to the other."],
    ["Keyboard", "<kbd>C-a w</kbd> goes in, <kbd>j</kbd> <kbd>k</kbd> pick, <kbd>Enter</kbd> goes there. <kbd>M-1</kbd> to <kbd>M-9</kbd> work as always."],
    ["Mouse", "Click a tab."],
    ["Motion", "It slides in and the panes make room, as in the sidebar clip of the shader spike. The active tab's light runs down its left edge."],
    ["Adds", "It's the best sidebar of the 3, since nothing is shown twice. About 25 letters fit beside a name, so longer questions are cut, and a tab with 2 waiting agents only says one of them. Later, spaces would have the right end of the top row, or a place above the tabs."]] },
  C: { short: "C. Queue", name: "C. A sidebar with only who waits and who's working", line: "Your tabs stay on top, and the right side is a live queue.", rows: [
    ["Shows", "Who waits, with 2 lines of what they ask, and below that who's working and on what."],
    ["Opens, closes", "<kbd>C-a b</kbd>, with one resize each time."],
    ["Keyboard", "<kbd>C-a w</kbd> goes in, <kbd>j</kbd> <kbd>k</kbd> pick, <kbd>Enter</kbd> goes there."],
    ["Mouse", "Click a row."],
    ["Motion", "A blocked agent climbs to the top of the list, and its row leaves when you've answered."],
    ["Adds", "It's the clearest view of the queue without a key. On a quiet day the top is empty and the rest is a list of agents that don't need you. Codex sends no words with its state, so its rows only have a name and a time."]] },
  D: { short: "D. Tree and detail", name: "D. A sidebar with all tabs and panes, and detail for the one you're in", line: "The one most tools have. Your tabs stay on top, so they're shown twice.", rows: [
    ["Shows", "Each tab with its panes and marks, and at the bottom the title, state, branch and context of the pane you're in."],
    ["Opens, closes", "<kbd>C-a b</kbd>, with one resize each time."],
    ["Keyboard", "<kbd>C-a w</kbd> goes in, <kbd>j</kbd> <kbd>k</kbd> pick, <kbd>Enter</kbd> goes there."],
    ["Mouse", "Click a tab or a pane."],
    ["Motion", "Slides in, and otherwise stays still."],
    ["Adds", "You can point at any pane. It tells you where things are, but you'd have to go there to read what they want. Branch and context are already on the agent's own last line, and context only reaches us through a statusline script."]] },
  E: { short: "E. Row that speaks", name: "E. The bottom row says who needs you, and a list rises from it", line: "The better tabs and titles of A, and the row you already have tells you who waits and what for. No columns and no new rows.", rows: [
    ["Shows", "While somebody waits, the left of the bottom row has the name, the words and the time of whoever waited longest, with the 2 keys that matter beside it. When nobody waits it has your key hints, as today."],
    ["Opens, closes", "The row changes by itself, over 120 ms. <kbd>C-a w</kbd> raises the list over the lower part of the screen and <kbd>Esc</kbd> drops it. Your panes keep their size."],
    ["Keyboard", "<kbd>C-a N</kbd> goes to the one in the row, and again to the next one, round and round. In the list you type to find, pick with the arrows, and <kbd>Enter</kbd> goes there."],
    ["Mouse", "Click the row to go to that agent, or the counts at the right to raise the list."],
    ["Motion", "Amber breathes for 6 seconds when somebody new gets blocked and then stays still. The list rises in 160 ms. Both are in the shader spike's clips."],
    ["Adds", "You read the oldest question from any tab without pressing anything, and the full width fits questions that a sidebar cuts. The price is that most key hints go away while somebody waits, and only one agent is in the row at a time."]] },
  F: { short: "F. Card by itself", name: "F. A card that comes when somebody needs you and leaves when nobody does", line: "Nothing on a quiet day, and up to 3 agents with their words when they wait.", rows: [
    ["Shows", "Who waits, what for and how long, in the top right corner."],
    ["Opens, closes", "By itself. We tried it over the panes, because taking columns would resize your programs each time an agent asks something."],
    ["Keyboard", "<kbd>C-a N</kbd> goes to the first, <kbd>C-a w</kbd> goes into the card."],
    ["Mouse", "Click an agent."],
    ["Motion", "It slides in from the right edge."],
    ["Adds", "You can't miss it, but it covers the pane on the right at a moment you didn't choose, for as long as somebody waits. With many panes somebody nearly always does."]] },
};
const ORDER = ["today", "A", "B", "C", "D", "E", "F"];

// [id, weight, need, scores in the order of ORDER, 0 to 3]
const NEEDS = [
  ["notice", 3, "Notice that somebody waits", [2, 2, 3, 3, 2, 3, 3]],
  ["read", 3, "Read what each one wants, and pick who's first", [0, 2, 2, 3, 1, 3, 2]],
  ["go", 2, "Get there, answer and go on", [1, 3, 2, 3, 2, 3, 3]],
  ["back", 2, "Catch up after an hour away", [1, 3, 2, 3, 1, 3, 2]],
  ["find", 2, "Find a pane or tab among many", [1, 3, 2, 1, 3, 3, 1]],
  ["doing", 1, "See what working agents do", [0, 1, 2, 2, 0, 1, 0]],
  ["where", 1, "Know what the panes in front are about", [1, 3, 3, 3, 3, 3, 3]],
  ["keys", 1, "Have the shortcuts on screen", [2, 2, 2, 2, 2, 1, 2]],
  ["room", 3, "Leave the width to the agents", [3, 3, 1, 1, 1, 3, 2]],
  ["still", 2, "Stay still: nothing covers or resizes your work by itself", [3, 3, 3, 2, 3, 3, 0]],
  ["small", 2, "Stay small to build and to learn", [3, 2, 1, 1, 1, 2, 1]],
];

const DECS = [
  { id: "first", q: "What do we build?", opts: [["E", "E: the row that speaks, the list on <kbd>C-a w</kbd>, better tabs and pane titles"], ["A", "A: the same without the row"], ["B", "B: your idea, tabs in the sidebar"], ["C", "C: the queue in a sidebar"], ["D", "D: the tree in a sidebar"], ["F", "F: the card that comes by itself"]], rec: "E", why: "If you like parts of 2 options, pick the closest one and say so in the comment." },
  { id: "side", q: "And the sidebar?", opts: [["later", "Not now. We look again after you've used the list for 2 weeks"], ["both", "Build B too, for wide windows"], ["never", "Drop it"]], rec: "later", why: "The log would tell us how often you open the list and leave it without going anywhere, which is the sign that you want it in view all the time." },
  { id: "row", q: "When somebody waits, what happens to the key hints?", opts: [["share", "The agent has the left of the row, and the hints get what's left"], ["two", "Use a second row, so both stay"], ["count", "Leave the hints alone, only the counts as today"]], rec: "share", why: "A second row would come and go, and resize every program each time." },
  { id: "list", q: "What does <kbd>C-a w</kbd> show?", opts: [["all", "Everyone, with whoever waits on top, and you can type to find"], ["wait", "Only who waits"]], rec: "all", why: "It's the same list with more rows, and then it's also how you find a tab." },
  { id: "place", q: "In the quick prompt, where does <kbd>Enter</kbd> run it?", opts: [["right", "In a split to the right, with <kbd>^x</kbd> for below and <kbd>^t</kbd> for a new tab"], ["tab", "In a new tab, with keys for the splits"], ["last", "Wherever the last one went"]], rec: "right", why: "You see the answer next to your work. If you have 2 panes side by side in a narrow window, a split only gets about 30 columns, which is too little to read. The popup shows that number, and you'd press <kbd>^t</kbd> there." },
  { id: "wipe", q: "What goes away when you close a throwaway?", opts: [["both", "Its conversation and its own folder, and we ask first if there are files in the folder"], ["folder", "Only the folder. The conversation can still be found"], ["week", "Nothing at once. Both go after 7 days"]], rec: "both", why: "We'd never delete files in a project's folder, whichever you pick." },
];

/* the quick prompt, step by step */
const ASK = "why would a fetch hang only behind a proxy?";
const STEPS = [
  ["You're working in evals and something else comes to mind."],
  ["<b>You press <kbd>C-t</kbd>.</b> The popup opens with the cursor in it, and nothing behind it moves.", ["C-t"]],
  ["<b>You write the prompt.</b> It works in an empty folder unless you press <kbd>Tab</kbd>, which gives it the folder of the pane you came from.", null, w => { w.quick.text = ASK; }],
  ["<b>You pick where it runs, and that starts it.</b> <kbd>Enter</kbd> is a split to the right, <kbd>^x</kbd> is below and <kbd>^t</kbd> is a new tab. Each one says how much room it would get.", ["Enter"]],
  ["<b>It answers beside your work.</b> The purple ~ says it's a throwaway. In every other way it's a normal pane.", null, w => { const p = w.pane(); p.until = 0; p.acts = ["The proxy ends idle connections after 60 s.", "Your client keeps them open for 90 s.", "Set keepAlive to 55 s and it should stop."]; w.world.set(p, "done"); w.see(); }],
  ["<b>You close it with <kbd>C-a x</kbd> and it's gone,</b> with its conversation and its folder. If there are files in that folder, it asks first.", ["C-a", "x"]],
  ["<b>Or you keep it with <kbd>C-a K</kbd></b> and give it a name. The ~ goes away, its folder moves in with your projects, and it comes back after a restart as other sessions do.", null, w => { w.quick = { text: ASK, here: false }; w.quickKey("Enter"); const p = w.pane(); p.until = 0; p.acts = ["The proxy ends idle connections after 60 s.", "Your client keeps them open for 90 s.", "Set keepAlive to 55 s and it should stop."]; w.world.set(p, "idle"); w.key("C-a"); w.key("K"); for (const c of "proxy-notes") w.key(c); }],
  ["<b>Now it's a session like the others.</b>", ["Enter"]],
];

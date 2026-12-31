/* ---------------------------------------------------------------------
   Scene 6: Projects, domains and groups
   --------------------------------------------------------------------- */
const DOM = { "price-svc": "shop", "webshop-ui": "shop", "basket-api": "shop", "shop-search": "shop", "infra-tf": "ops", "ci-cache": "ops", "deploy-bot": "ops", "notes": "personal", "tide-app": "personal", "tide-api": "personal", "paper-scan": "research", "reading-list": "research", "eval-suite": "research", "ledger-sync": "money", "budget-sheet": "money", "sailing-log": "personal" };
scene((() => {
  const OPTS = [
    { id: "none", label: "No groups, just tabs", rec: true,
      gain: "There's nothing new to learn, as tabs work like they do today. You see the domain where you search (the popup's filter and column), and as a faint label on each tab if you want it.",
      lose: "With many panes the tab bar gets long, so you rely on the popup to get around.",
      from: "Tabs as in tmux, and the A plus D layout from the navigation spike." },
    { id: "auto", label: "Grouped by project, automatically",
      gain: "There's no setup. Tabs line up under their repository, and worktrees under their repo.",
      lose: "A split tab can hold 2 projects, so a tab has to pick one. Here it follows the focused pane, so the tab jumps to another group when you change pane.",
      from: "tty7 works out the groups from each tab's folder every time it draws them, and you can pin a group to keep it." },
    { id: "autodom", label: "Grouped by domain, automatically",
      gain: "There's no setup, and a mixed tab stays put, as webshop's 2 panes are different projects in the same domain. It also gives the domain a place on screen.",
      lose: "It's only as good as the domain rule, which gets about half right until you tag them. It also adds one more heading to the tab bar.",
      from: "We came up with this one by keying tty7's automatic grouping on the domain instead of the repository." },
    { id: "named", label: "Named groups you switch between",
      gain: "You get separate groups (work, side projects, reading), each with a short tab bar, and the switcher still shows the marks of the hidden groups.",
      lose: "It adds one more level above a tab, and you have to assign tabs to groups yourself.",
      from: "herdr's spaces, Zellij sessions, and tab groups in Ghostty and in browsers." },
  ];
  const TG = [
    { id: "size", label: "Load", values: [{ id: "9", label: "an example: 5 tabs, 9 panes" }, { id: "22", label: "a larger example: 7 tabs, 22 panes" }] },
    { id: "dom", label: "Domain on tabs", short: "Domain", values: [{ id: "off", label: "only in the popup" }, { id: "on", label: "faint label on each tab", note: "We show the domain of the tab's focused pane in small dim text before the name. It takes about 6 columns per tab." }] },
  ];
  function init(o, tg) {
    const S = {
      tabs: [
        { name: "webshop", panes: ["a1", "a2"], g: "work" }, { name: "infra", panes: ["a3", "a4"], g: "work" }, { name: "notes", panes: ["a5"], g: "side" },
        { name: "research", panes: ["a6", "a7"], g: "reading" }, { name: "tide", panes: ["a8", "a9"], g: "side" },
      ],
      at: 0, focus: "a1", log: [], sess: "main",
      P: {
        a1: { agent: "claude", proj: "price-svc", st: "working", body: K.cWork("add cache metrics", ["⏺ Update(src/price/metrics.ts)"]) },
        a2: { agent: "claude", proj: "webshop-ui", st: "idle", body: K.cIdle() },
        a3: { agent: "claude", proj: "infra-tf", st: "working", body: K.cWork("tidy the modules", ["⏺ Read(main.tf)"]) },
        a4: { agent: "shell", proj: "infra-tf", body: K.shell([]) },
        a5: { agent: "shell", proj: "notes", body: K.shell(["dim|notes app running on :3000"]) },
        a6: { agent: "codex", proj: "paper-scan", st: "done", since: 0, body: K.xIdle() },
        a7: { agent: "claude", proj: "reading-list", st: "idle", body: K.cIdle() },
        a8: { agent: "claude", proj: "tide-app", st: "working", body: K.cWork("draw the tide chart", ["⏺ Update(src/chart.tsx)"]) },
        a9: { agent: "claude", proj: "tide-api", st: "idle", body: K.cIdle() },
      },
    };
    if (tg.size === "22") {
      const more = [["webshop", ["basket-api", "shop-search"]], ["infra", ["ci-cache", "deploy-bot"]], ["research", ["eval-suite"]], ["tide", ["sailing-log"]]];
      let k = 0;
      for (const [tn, projs] of more) { const tab = S.tabs.find(t => t.name === tn); for (const pr of projs) { const id = "b" + k++; S.P[id] = { agent: "claude", proj: pr, st: k % 3 ? "working" : "idle", body: K.cWork("keep going", []) }; tab.panes.push(id); } }
      S.tabs.push({ name: "ledger", panes: [], g: "side" }, { name: "evals", panes: [], g: "reading" });
      for (const [tn, projs] of [["ledger", ["ledger-sync", "budget-sheet", "ledger-sync"]], ["evals", ["eval-suite", "eval-suite", "paper-scan"]]]) { const tab = S.tabs.find(t => t.name === tn); for (const pr of projs) { const id = "b" + k++; S.P[id] = { agent: "claude", proj: pr, st: "working", body: K.cWork("keep going", []) }; tab.panes.push(id); } }
      S.P.b9 = Object.assign(S.P.b9 || {}, {});
    }
    return S;
  }
  const projRows = (filter, sel) => {
    const list = [["price-svc", "shop", "folder ~/Programming/shop", "3 live · 41 past", "2m"], ["webshop-ui", "shop", "folder ~/Programming/shop", "1 live · 28 past", "1h"], ["basket-api", "shop", "folder ~/Programming/shop", "0 live · 19 past", "4d"], ["shop-search", "shop", "folder ~/Programming/shop", "0 live · 6 past", "3w"],
      ["infra-tf", "ops", "remote: ops-team", "1 live · 22 past", "5m"], ["tide-app", "personal", "remote: you", "1 live · 9 past", "10m"], ["tide-api", "personal", "remote: you", "1 live · 3 past", "2h"], ["paper-scan", "research", "folder ~/Programming/research", "1 live · 7 past", "1h"]];
    return list.filter(r => !filter || r[1] === filter).map(r => ({ sel: r[0] === sel, cols: [col("▸", "dim", 1), col(esc(r[0]), "", 13), col("@" + esc(r[1] === "personal" && sel === "tide-api*" ? "sailing" : r[1]), "dom", 10), col(esc(r[2]), "dim", 28), col(esc(r[3]), "dim", 17), col(esc(r[4]), "dim", 4)] }));
  };
  function build(o, tg) {
    const steps = []; const at = (t, fn, cap) => steps.push({ t, fn, cap });
    at(0, null, { none: "This is the example with plain tabs. The domain isn't on screen unless you turn on the tab label.", auto: "We group tabs under a project heading, which we work out from the focused pane's folder.", autodom: "We group tabs under their domain, which we work out from the focused pane's project.", named: "You have 3 named groups. You see the 'work' tabs, and the switcher on the left shows the others and their marks." }[o]);
    at(2.0, S => { S.popup = { title: "ᗣ go", rows: [{ sec: "needs you (0) · done, not seen (1)" }, { cols: [col(mark("done"), "", 2), col("paper-scan", "", 13), col("@research", "dom", 10), col("codex · summarised 3 papers", "dim")] }, { sec: "recent projects" }, ...projRows(null, "price-svc").slice(0, 7)], count: "12 projects · 80 sessions" }; },
      "<b>^a g</b> opens the popup. Before you type anything it shows who needs you and then your recent projects. <b>This is where you see the domain</b>, as a column next to how we worked it out (folder or git remote).");
    const q = "@shop";
    for (let i = 1; i <= q.length; i++) at(4 + i * 0.1, S => { S.popup.query = q.slice(0, i); });
    at(4.7, S => { S.popup.rows = [{ sec: "projects in @shop (4)" }, ...projRows("shop", "price-svc")]; S.popup.count = "4 projects"; }, "You type <b>@shop</b> and the domain works as a filter. It shows everything in the domain, and nothing moves on disk.");
    const q2 = "@shop cache";
    for (let i = q.length + 1; i <= q2.length; i++) at(6.5 + (i - q.length) * 0.08, S => { S.popup.query = q2.slice(0, i); });
    at(7.2, S => { S.popup.rows = [{ sec: "sessions in @shop matching 'cache' (3)" },
      { sel: true, cols: [col(mark("working"), "", 2), col("price-svc", "", 13), col("add cache metrics", ""), col("live, tab 1", "dim", 12)] },
      { cols: [col(mark("idle"), "", 2), col("price-svc", "", 13), col("add a cache to the price lookup", ""), col("yesterday", "dim", 12)] },
      { cols: [col(GL.none, "dim", 2), col("basket-api", "", 13), col("why the basket cache goes stale on deploy", ""), col("9 Dec", "dim", 12)] }];
      S.popup.count = "3 sessions"; }, "If you add words, it searches sessions inside the domain.");
    at(9.0, S => { S.popup.query = "tide"; S.popup.rows = [{ sec: "projects" }, ...projRows("personal", "tide-api")]; S.popup.count = ""; }, "We filed tide-api under 'personal' because of its git remote, which is the half of the rule that gets it wrong.");
    at(10.2, S => { S.popup.foot = 'move <b>tide-api</b> to domain: <span style="color:var(--s-unknown)">@sailing</span><span class="caret">▌</span> · <span class="k">enter</span> save · existing: shop ops personal research money'; }, "You press <b>m</b> and type the domain. phactory stores it as a tag, so folders never move.");
    at(11.5, S => { S.popup.rows = [{ sec: "projects" }, ...projRows("personal", "tide-api*")]; S.popup.foot = null; S.toast = "tide-api → @sailing (was @personal, from its git remote)"; });
    at(13.0, S => { S.popup = null; S.toast = null; });
    if (o === "autodom") {
      at(14.0, S => { S.focus = "a2"; }, "You move to the right-hand pane in the webshop tab. Its project is webshop-ui, but its domain is still shop, so the tab stays where it is.");
      at(17.0, S => { S.focus = "a1"; }, "The group headings are domains (shop, ops, personal, research). We work them out the same way as in the popup, and you fix them with the same one-key tag.");
    } else if (o === "auto") {
      at(14.0, S => { S.focus = "a2"; }, "Now you move to the right-hand pane in the webshop tab. Its project is webshop-ui instead of price-svc, so the tab jumps to another group.");
      at(17.0, S => { S.focus = "a1"; }, "You move back. tty7 does this with one folder per tab, but a tab can hold 2 projects. If we grouped by domain instead, this tab would stay still.");
    } else if (o === "named") {
      at(14.0, S => { S.P.a8.body = K.cQ("draw the tide chart", [], "Chart", "Curve or table?", ["Curve", "Table"]); setSt(S, "a8", "blocked", { kind: "question", msg: "Curve or table?", since: S.now }); notify(S, "a8"); }, "tide-app, in the hidden 'side' group, asks a question, and the switcher shows the triangle next to 'side'.");
      at(16.0, S => { S.grp = "side"; goTab(S, 4, "a8"); }, "<b>^a n</b> works across groups, so you land in 'side' on tide-app. The tab bar now only shows side's tabs.");
    } else {
      at(14.0, S => { S.P.a8.body = K.cQ("draw the tide chart", [], "Chart", "Curve or table?", ["Curve", "Table"]); setSt(S, "a8", "blocked", { kind: "question", msg: "Curve or table?", since: S.now }); notify(S, "a8"); }, "tide-app asks a question, and it's just another tab with a mark.");
      at(16.0, S => goTab(S, 4, "a8"), "You press <b>^a n</b> and you're there.");
    }
    return { dur: 19, init: () => init(o, tg), steps };
  }
  function render(S, o, tg) {
    const S2 = Object.assign({}, S);
    S2.tabs = S.tabs.map(t => {
      const fp = S.P[t.panes.includes(S.focus) ? S.focus : t.panes[0]];
      return Object.assign({}, t, { dom: fp ? DOM[fp.proj] || "" : "", head: fp ? (o === "autodom" ? "@" + (DOM[fp.proj] || "other") : fp.proj) : "", group: t.g });
    });
    let cfg = { mode: "ph", domOnTabs: tg.dom === "on", maxTabs: 99 };
    if (o === "auto" || o === "autodom") {
      const order = S2.tabs.map((t, i) => ({ t, i })).sort((a, b) => a.t.head.localeCompare(b.t.head) || a.i - b.i);
      const map = order.map(x => x.i); S2.tabs = order.map(x => x.t); S2.at = map.indexOf(S.at);
      cfg.autoGroups = true;
    }
    if (o === "named") {
      const g = S.grp || "work";
      cfg.group = g;
      const roll = name => { let best = "none"; S.tabs.filter(t => t.g === name).forEach(t => { const r = rollup(S, t); if (RANK[r] > RANK[best]) best = r; }); return best; };
      cfg.groupSwitch = ["work", "side", "reading"].map(n => ({ n, st: n !== g && ["blocked", "error", "done"].includes(roll(n)) ? roll(n) : null }));
    }
    return desk(term(S2, cfg), S);
  }
  return {
    id: "s6", short: "Projects, domains, groups", title: "Projects, domains and groups", adr: "ADR-001 sections 2 to 4",
    lede: "This scene shows where you'd actually see a domain, and 3 ways to group tabs. The smaller example has 5 tabs and 9 panes, the larger one 22 panes, and in several split tabs the 2 panes belong to different projects.",
    optLabel: "Group tabs", options: OPTS, toggles: TG, build, render,
    notes: `<ul><li><b>Examples</b>: the loads and the mix of projects in the tabs. A rule that works out the domain from the folder is often wrong, so you can set it by a tag.</li>
      <li><b>Read</b>: tty7's automatic repo groups (codebases/small-and-adjacent.md) and herdr's spaces (your trial notes).</li>
      <li><b>Made up</b>: the project and domain names, the session titles and the keys (<code>@</code> filter, <code>m</code> to move).</li></ul>`,
  };
})());

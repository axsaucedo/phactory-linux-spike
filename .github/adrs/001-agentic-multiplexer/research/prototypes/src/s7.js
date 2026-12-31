/* ---------------------------------------------------------------------
   Scene 7: Temporary sessions and how sessions relate
   --------------------------------------------------------------------- */
scene((() => {
  const OPTS = [
    { id: "indent", label: "Indented in the popup list", rec: true,
      gain: "You see relations where you already look, with children under their parent and a promoted brainstorm at the top of its project. There's nothing extra on screen while you work.",
      lose: "You only see the relation when you open the popup, and deep chains get indented a lot.",
      from: "T3 Code's thread list, Claude Code's agent view (which shows subagents under their session) and tuios's fan groups." },
    { id: "tree", label: "A small tree in the preview",
      gain: "The list stays flat and quick to scan, and when you select a session its whole family shows up on the right.",
      lose: "It takes one more step to see it, and the preview takes width away from the list.",
      from: "A preview pane beside a list, and tty7's Search Everywhere preview." },
    { id: "crumb", label: "A breadcrumb on the pane",
      gain: "It's always on screen, as the pane border says where the pane came from (project › brainstorm › worker).",
      lose: "It takes the border space we use for state and message, and it doesn't tell you anything about siblings.",
      from: "Breadcrumbs in editors, and cmux shows the workspace path in its title. Nobody does it for sessions yet." },
  ];
  const TG = [{ id: "where", label: "Temporary sessions", short: "Temporary", values: [
    { id: "both", label: "outside a project, or inside one", note: "Inside a project it runs in the project's folder like any other session, but we mark it as temporary and wipe it from the index 7 days after you last use it, unless you keep it. We only remove the session record and leave its files alone. This is your 'incognito' idea." },
    { id: "out", label: "only outside, in a scratch folder", note: "This is the simplest version. A session inside a project is always a normal one, and you can prune it later if you want. It's how T3 Code works, as it only has scratch threads outside projects." }] }];
  function init() {
    return {
      tabs: [{ name: "webshop", panes: ["p1"] }, { name: "infra", panes: ["p3"] }],
      at: 0, focus: "p1", log: [], sess: "main",
      P: {
        p1: { agent: "claude", proj: "price-svc", st: "idle", crumb: "price-svc › add cache metrics", body: K.cIdle(["dim|⏺ Cache metrics added.", ""]) },
        p3: { agent: "claude", proj: "infra-tf", st: "working", crumb: "infra-tf › tidy the modules", body: K.cWork("tidy the modules", ["⏺ Read(main.tf)"]) },
      },
    };
  }
  function family(S, o) {
    // rows for the go popup after promotion
    const promoted = S.promoted;
    const rows = [];
    const r = (st, name, what, when, depth, sel) => rows.push({ sel, cols: [col(mark(st), "", 2), col((depth ? "  ".repeat(depth - 1) + "└ " : "") + esc(name), "", o === "indent" ? 40 : 34), col(esc(what), "dim"), col(esc(when), "dim", 9)] });
    if (o === "indent") {
      rows.push({ sec: promoted ? "tide-tables · new project, from a brainstorm" : "temporary · outside any project" });
      r(S.P.t1.st, promoted ? "brainstorm: tide app for sailors" : "~ brainstorm: tide app for sailors", promoted ? "was temporary, promoted 10:51" : "wiped 28 Dec unless kept", "live", 1, true);
      r("done", "worker: compare tide data sources", "background, started by brainstorm", "finished", 2);
      r(S.P.t2.st, "draft the data model", "pane started by brainstorm", "live", 2);
      rows.push({ sec: "tide-app" });
      r("idle", "chart screen", "", "2 days", 1);
      if (S.P.t3) { rows.push({ sec: "temporary in price-svc" }); r(S.P.t3.st, "~ find the retry-bug session", "wiped 28 Dec unless kept · k keep · x wipe now", "live", 1); }
    } else {
      rows.push({ sec: "sessions matching 'tide'" });
      r(S.P.t1.st, "brainstorm: tide app for sailors", promoted ? "tide-tables" : "temporary", "live", 0, true);
      r("done", "worker: compare tide data sources", promoted ? "tide-tables" : "temporary", "finished", 0);
      r(S.P.t2.st, "draft the data model", promoted ? "tide-tables" : "temporary", "live", 0);
      r("idle", "chart screen", "tide-app", "2 days", 0);
      if (S.P.t3) r(S.P.t3.st, "~ find the retry-bug session", "temporary in price-svc", "live", 0);
    }
    return rows;
  }
  function treePreview(S) {
    const pr = S.promoted ? "tide-tables" : "~ scratch 1221-a";
    return `<div style="color:var(--t-dim);font-size:10.5px;text-transform:uppercase;letter-spacing:.06em">family</div>
<div class="ln">${esc(pr)}${S.promoted ? ' <span style="color:var(--t-dim)">(project since 10:51)</span>' : ""}</div>
<div class="ln">└ ${mark(S.P.t1.st)} brainstorm <span style="color:var(--t-focus)">◀ you are here</span></div>
<div class="ln">   ├ ${mark("done")} worker: compare tide data</div>
<div class="ln">   └ ${mark(S.P.t2.st)} draft the data model</div>
<div class="ln dim"> </div><div class="ln dim">started 10:44 from the popup</div><div class="ln dim">${S.promoted ? "promoted 10:51, folder moved to" : "folder"}</div><div class="ln dim">  ${S.promoted ? "~/Programming/tide-tables" : "~/.local/share/phactory/scratch/1221-a"}</div>`;
  }
  function build(o, tg) {
    const steps = []; const at = (t, fn, cap) => steps.push({ t, fn, cap });
    const both = tg.where === "both";
    at(0, null, "You have 2 tabs open and want to think through an idea that doesn't have a project yet.");
    at(1.5, S => { S.popup = { noQuery: true, title: "ᗣ new temporary session", rows: [{ sec: "where" }, { sel: true, cols: [col("▸", "dim", 1), col("outside any project", "", 26), col("a fresh scratch folder", "dim")] }].concat(both ? [{ cols: [col("▸", "dim", 1), col("inside price-svc", "", 26), col("this pane's project, marked temporary", "dim")] }] : []), foot: 'temporary sessions are wiped 7 days after last use unless you keep them · <span class="k">enter</span> start' }; }, "<b>^a t</b> starts a temporary session" + (both ? ", either outside any project or inside the current one." : ", always in a fresh scratch folder."));
    at(3.0, S => {
      S.popup = null;
      S.tabs.push({ name: "~ brainstorm", panes: ["t1"] }); goTab(S, 2, "t1");
      S.P.t1 = { agent: "claude", proj: "scratch 1221-a", temp: "wiped 28 Dec unless kept", crumb: "~ scratch 1221-a › brainstorm", st: "working", body: K.cWork("help me think through a tide-table app for sailors", ["⏺ Let me start with who would use it and when."], "Brainstorming") };
    }, "You get a new tab whose name starts with <b>~</b>, with a dashed border and a <b>temp</b> badge showing the date we'll wipe it. Its folder lives under phactory's scratch folder instead of /tmp, because macOS clears /tmp.");
    at(6.0, S => {
      S.P.t1.body = K.cWork("help me think through a tide-table app for sailors", ["⏺ Agent(compare tide data sources) · running in background", "⏺ Bash(ph spawn --split right -- claude \"draft the data model\")"], "Brainstorming");
      S.tabs[2].panes.push("t2");
      S.P.t2 = { agent: "claude", proj: "scratch 1221-a", temp: "with its parent", crumb: "~ scratch 1221-a › brainstorm › data model", st: "working", body: K.cWork("draft the data model", ["⏺ Write(model.md)"], "Modelling") };
    }, "The brainstorm starts a background worker and opens a second pane with ph spawn. phactory records who started whom, so both are its children.");
    if (both) {
      at(9.0, S => { goTab(S, 0, "p1"); S.tabs[0].panes.push("t3"); S.focus = "t3"; S.P.t3 = { agent: "claude", proj: "price-svc", temp: "in price-svc · wiped 28 Dec", crumb: "price-svc › ~ find the retry-bug session", st: "working", body: K.cWork("find the session where we fixed the flaky retry", ["⏺ Bash(ph find \"flaky retry\" --json)"], "Searching") }; },
        "Back in webshop you open a temporary session <b>inside price-svc</b>, just to find an old conversation. It runs in the project's folder, but it's marked as temporary so it won't clutter price-svc's history.");
      at(11.0, S => { S.P.t3.body = K.cDone("find the session where we fixed the flaky retry", ["⏺ Bash(ph find \"flaky retry\" --json)"], "It is basket-api, 17 Dec: 'the retry in checkout is flaky because…'. Resume it with ph resume 4f2a."); setSt(S, "t3", "idle"); }, "It finds it, and you resume the old session somewhere else. This one has done its job, so we'll just wipe it.");
    }
    const tp = both ? 13 : 9.5;
    at(tp, S => { goTab(S, 2, "t1"); S.popup = { noQuery: true, title: "ᗣ promote ~ brainstorm", rows: [{ sec: "keep it as" }, { sel: true, cols: [col("▸", "dim", 1), col("a new project: tide-tables", "", 30), col("moves the folder to ~/Programming/tide-tables", "dim")] }, { cols: [col("▸", "dim", 1), col("part of an existing project…", "", 30), col("pick one; the session is filed there", "dim")] }, { cols: [col("▸", "dim", 1), col("just keep it", "", 30), col("no project, never wiped", "dim")] }], foot: '<span class="k">enter</span> promote · the agent must be idle for the move; Claude\'s /cd carries the history' }; }, "The idea is worth keeping, so you press <b>p</b> to promote it. You can make it a new project, add it to an existing one or just keep it.");
    at(tp + 2, S => {
      S.popup = null; S.promoted = true;
      S.tabs[2].name = "tide-tables";
      for (const id of ["t1", "t2"]) { S.P[id].temp = null; S.P[id].proj = "tide-tables"; S.P[id].crumb = S.P[id].crumb.replace("~ scratch 1221-a", "tide-tables"); }
      S.toast = "moved scratch/1221-a → ~/Programming/tide-tables · 2 sessions and 1 worker now belong to tide-tables";
    }, "Once you promote it, we move the folder into your projects folder and rename the tab. The border turns solid and the children come along.");
    at(tp + 4.5, S => { S.toast = null; S.popup = { title: "ᗣ go", query: "tide", rows: family(S, o), preview: o === "tree" ? treePreview(S) : null, count: "" }; },
      { indent: "Now you press <b>^a g</b> and type 'tide'. We show relations as indentation, with the brainstorm at the top of its new project and its worker and the pane it started under it.", tree: "Now you press <b>^a g</b> and type 'tide'. The list is flat, and the preview on the right draws the selected session's family as a small tree.", crumb: "The popup list is flat here, as the relation is on the pane border instead. Look at the bottom of each pane." }[o]);
    if (o === "crumb") at(tp + 7, S => { S.popup = null; }, "Each pane's border shows its path, for example tide-tables › brainstorm › data model.");
    if (both) at(tp + 9, S => { S.popup = { title: "ᗣ go", rows: family(S, "indent").slice(-2).concat([{ sec: "the rule" }, { cols: [col("Wiped 7 days after last use unless kept. Wiping removes the session record and, for a scratch folder, the folder. ph prune shows the list first.", "dim")] }]), foot: '<span class="k">k</span> keep · <span class="k">x</span> wipe now · <span class="k">p</span> promote' }; }, "The temporary session in price-svc is still waiting to be wiped. <b>k</b> keeps it and <b>x</b> wipes it now.");
    return { dur: both ? 25 : 18, init, steps };
  }
  return {
    id: "s7", short: "Temporary sessions, relations", title: "Temporary sessions and how sessions relate", adr: "ADR-001 sections 2 and 5",
    lede: "We wipe a temporary session unless you keep it, and it can sit outside any project or inside one. Some of them become projects. You can watch one start, spawn helpers and get promoted, and then compare 3 ways to see which session came from which.",
    optLabel: "Show relations", options: OPTS, toggles: TG, build,
    render: (S, o) => desk(term(S, { mode: "ph", crumbs: o === "crumb" }), S),
    notes: `<ul><li><b>Why</b>: a new idea often starts in a /tmp folder, macOS clears that folder, and some of those sessions grow into real work.</li>
      <li><b>Read</b> (codebases/small-and-adjacent.md, ADR-001 section 5): T3 Code's scratch threads and promote, Claude Code's /cd carrying the history over, and tty7's grouping.</li>
      <li><b>Made up</b>: the 7-day rule, the keys (<code>^a t</code>, <code>p</code>, <code>k</code>, <code>x</code>), the paths and the names. The parent link needs one field per session record, as ADR-001 section 6 already says.</li></ul>`,
  };
})());

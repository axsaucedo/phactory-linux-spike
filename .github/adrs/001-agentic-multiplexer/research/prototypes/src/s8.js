/* ---------------------------------------------------------------------
   Scene 8: A day in phactory (the recommended defaults strung together)
   --------------------------------------------------------------------- */
scene((() => {
  function init() {
    return {
      plain: ["dim|Last login: Mon Dec 21 08:57:12 on ttys000"], clock: "08:58",
      tabs: [{ name: "webshop", panes: ["p1", "p2"] }, { name: "infra", panes: ["p3", "p4"] }, { name: "notes", panes: ["p5"] }, { name: "research", panes: ["p6", "p7"] }, { name: "tide", panes: ["p8", "p9"] }],
      at: 0, focus: "p1", log: [], sess: "main",
      P: {
        p1: { agent: "claude", proj: "price-svc" }, p2: { agent: "claude", proj: "webshop-ui" }, p3: { agent: "claude", proj: "infra-tf" }, p4: { agent: "shell", proj: "infra-tf", body: K.shell([]) },
        p5: { agent: "shell", proj: "notes", body: K.shell(["dim|notes app running on :3000"]) }, p6: { agent: "codex", proj: "paper-scan" }, p7: { agent: "claude", proj: "reading-list" },
        p8: { agent: "claude", proj: "tide-app" }, p9: { agent: "claude", proj: "tide-api" },
      },
    };
  }
  function build() {
    const steps = []; const at = (t, fn, cap) => steps.push({ t, fn, cap });
    const type = (t0, id, text, done) => { for (let i = 1; i <= text.length; i++) at(t0 + i * 0.05, S => { S.P[id].typing = text.slice(0, i); }); at(t0 + text.length * 0.05 + 0.3, S => { S.P[id].typing = ""; done(S); }); return t0 + text.length * 0.05 + 0.3; };
    const agents = ["p1", "p2", "p3", "p6", "p7", "p8", "p9"];
    at(0, null, "<b>Morning.</b> The laptop restarted overnight for an update, so you start with a fresh Ghostty window and a plain shell.");
    const cmd = "ph attach";
    for (let i = 1; i <= cmd.length; i++) at(1 + i * 0.12, S => { S.plain = ["dim|Last login: Mon Dec 21 08:57:12 on ttys000", "~ ❯ " + cmd.slice(0, i)]; });
    at(2.6, S => {
      S.plain = null;
      for (const id of agents) { const p = S.P[id]; p.st = "unknown"; p.body = ["dim|resuming: " + (p.agent === "codex" ? "codex resume 019b…" : "claude --resume " + id.replace("p", "a") + "1f…")]; }
      S.toast = "restored 5 tabs, 9 panes · resuming 7 agents";
    }, "You run <b>ph attach</b>. The daemon has restored the layout and is resuming each agent by its session id. Until an agent reports back, its mark is a question mark instead of idle.");
    agents.forEach((id, k) => at(3.4 + k * 0.45, S => { const p = S.P[id]; p.st = "idle"; p.body = p.agent === "codex" ? K.xIdle() : K.cIdle(["dim|⏺ (resumed) Last time: " + ["cache added, 14 tests pass", "drawer focus fixed", "plan written to tf.plan", "", "3 papers summarised", "reading list sorted", "chart sketch done", "API stubs in place"][k] + ".", ""]); }));
    at(7.5, S => { S.toast = null; S.clock = "09:00"; }, "They answer one by one, and everything is where it was yesterday.");
    // work
    let t = type(10, "p1", "add metrics for the cache hit rate", S => { S.P.p1.body = K.cWork("add metrics for the cache hit rate", ["⏺ Read(src/price/cache.ts)"], "Brewing"); S.P.p1.st = "working"; });
    at(10, null, "<b>Work.</b> You give price-svc its next task.");
    at(14, S => { goTab(S, 1, "p3"); }, "Then you do the same in infra-tf.");
    t = type(14.5, "p3", "apply the bucket plan", S => { S.P.p3.body = K.cWork("apply the bucket plan", ["⏺ Read(tf.plan)"], "Moseying"); S.P.p3.st = "working"; });
    at(18, S => { goTab(S, 0, "p2"); S.clock = "09:40"; }, "And then in webshop-ui, back in the first tab.");
    type(18.5, "p2", "make the cart drawer keyboard friendly", S => { S.P.p2.body = K.cWork("make the cart drawer keyboard friendly", ["⏺ Read(src/cart/Drawer.tsx)"], "Refactoring"); S.P.p2.st = "working"; });
    // interruption
    at(30, S => { S.clock = "10:12"; S.P.p3.body = K.cPerm("apply the bucket plan", ["⏺ Read(tf.plan)"], "Bash command", "terraform apply tf.plan", "Apply the bucket plan"); setSt(S, "p3", "blocked", { kind: "permission", msg: "approve Bash: terraform apply tf.plan", since: S.now }); notify(S, "p3"); }, "<b>An interruption.</b> infra-tf asks to apply, so tab 2 gets an amber mark and you get one quiet banner.");
    at(34, S => { S.focus = "p1"; }, "You finish your thought first. The mark just waits and nothing else nags you.");
    at(38, S => { goTab(S, 1, "p3"); S.hint = '<span class="k">^a n</span> → infra-tf, waiting 0:08 (1 of 1)'; }, "<b>^a n</b> takes you there.");
    at(41, S => { S.hint = ""; S.P.p3.body = K.cWork("apply the bucket plan", ["⏺ Bash(terraform apply tf.plan)", "dim|  ⎿ Apply complete! Resources: 2 added, 1 changed"], "Wrapping up"); setSt(S, "p3", "working"); }, "You read the plan in the pane and approve it.");
    at(44, S => { goTab(S, 0, "p1"); S.hint = '<span class="k">^a -</span> back to where you were'; }, "<b>^a -</b> returns you to where you were.");
    at(46, S => { S.hint = ""; });
    at(52, S => { S.clock = "11:05"; S.P.p8.body = K.cDone("sketch the tide chart screen", ["⏺ Write(src/chart.tsx)"], "Chart sketched: a curve with the next high water marked."); setSt(S, "p8", "done", { since: S.now }); notify(S, "p8"); }, "tide-app finishes in tab 5 and gets a green dot. It doesn't count as needing you, so ^a n skips it.");
    // find an old session
    at(62, S => { S.clock = "11:30"; S.popup = { title: "ᗣ go", rows: [{ sec: "done, not seen (1)" }, { cols: [col(mark("done"), "", 2), col("tide-app", "", 13), col("chart sketched", "dim")] }, { sec: "recent projects" }, { cols: [col("▸", "dim", 2), col("price-svc", "", 13), col("@shop", "dom", 9), col("live, tab 1", "dim")] }, { cols: [col("▸", "dim", 2), col("infra-tf", "", 13), col("@ops", "dom", 9), col("live, tab 2", "dim")] }] }; }, "<b>Finding an old session.</b> You remember fixing a flaky retry somewhere a few days ago, so you press <b>^a g</b>.");
    const q = "flaky retry";
    for (let i = 1; i <= q.length; i++) at(64 + i * 0.12, S => { S.popup.query = q.slice(0, i); });
    at(65.6, S => { S.popup.count = "3 of 80 sessions · 4 ms"; S.popup.rows = [{ sec: "sessions" },
      { sel: true, cols: [col(GL.none, "dim", 2), col("basket-api", "", 12), col("why the checkout retry is flaky", "", 34), col("17 Dec", "dim", 7)] },
      { cols: [col("", "", 2), col("", "", 12), col('… "the retry is <b>flaky</b> because the timeout is shorter than…"', "dim")] },
      { cols: [col(GL.none, "dim", 2), col("price-svc", "", 12), col("retry budget for the price client", "", 34), col("2 Dec", "dim", 7)] },
      { cols: [col(GL.none, "dim", 2), col("~ temp", "", 12), col("look for the flaky retry session", "", 34), col("wiped", "dim", 7)] }];
      S.popup.preview = '<div class="ln dim">basket-api · claude · 17 Dec · 2 h 10 m</div><div class="ln user">&gt; the checkout retry fails one run in ten</div><div class="ln">⏺ The retry is flaky because the timeout</div><div class="ln">  is shorter than the backoff…</div><div class="ln dim">⏺ Fixed: timeout now 2× backoff. Merged.</div>'; }, "It searches by what the session was about, across every project, and shows the matching line. It finds it in milliseconds.");
    at(70, S => { S.popup = null; S.tabs.push({ name: "basket-api", panes: ["r1"] }); S.P.r1 = { agent: "claude", proj: "basket-api", st: "unknown", body: ["dim|resuming: claude --resume 4f2a…"] }; goTab(S, 5, "r1"); }, "<b>enter</b> resumes it in a new tab, in its own folder.");
    at(71.2, S => { S.P.r1.st = "idle"; S.P.r1.body = K.cIdle(["dim|⏺ (resumed) Fixed: the timeout is now twice the backoff. Merged.", ""]); });
    type(73, "r1", "same bug in price-svc's client? check and tell me", S => { S.P.r1.body = K.cWork("same bug in price-svc's client? check and tell me", ["⏺ Read(../price-svc/src/client.ts)"], "Comparing"); S.P.r1.st = "working"; });
    at(84, S => { S.P.r1.body = K.cDone("same bug in price-svc's client? check and tell me", ["⏺ Read(../price-svc/src/client.ts)"], "Same pattern there; a two-line fix. Want me to make it?"); setSt(S, "r1", "idle"); }, "It answers while you watch.");
    // temp session
    at(95, S => { S.clock = "14:20"; S.popup = { noQuery: true, title: "ᗣ new temporary session", rows: [{ sec: "where" }, { sel: true, cols: [col("▸", "dim", 1), col("outside any project", "", 26), col("a fresh scratch folder", "dim")] }, { cols: [col("▸", "dim", 1), col("inside basket-api", "", 26), col("marked temporary", "dim")] }] }; }, "<b>An idea.</b> You press <b>^a t</b> to start a temporary session outside any project.");
    at(97, S => { S.popup = null; S.tabs.push({ name: "~ idea", panes: ["s1"] }); S.P.s1 = { agent: "claude", proj: "scratch 1221-b", temp: "wiped 28 Dec unless kept", st: "idle", caret: true, body: K.cIdle() }; goTab(S, 6, "s1"); });
    type(98, "s1", "a small app to log sailing trips: what is the smallest useful version?", S => { S.P.s1.body = K.cWork("a small app to log sailing trips: what is the smallest useful version?", ["⏺ Thinking about who logs a trip, and when."], "Brainstorming"); S.P.s1.st = "working"; });
    at(108, S => { S.P.s1.body = K.cDone("a small app to log sailing trips: what is the smallest useful version?", ["⏺ Write(idea.md)"], "Smallest version: one screen, start and stop a trip, a GPX file per trip."); setSt(S, "s1", "idle"); }, "It comes back with a plan worth keeping.");
    at(114, S => { S.popup = { noQuery: true, title: "ᗣ promote ~ idea", rows: [{ sec: "keep it as" }, { sel: true, cols: [col("▸", "dim", 1), col("a new project: sail-log", "", 28), col("moves the folder to ~/Programming/sail-log", "dim")] }, { cols: [col("▸", "dim", 1), col("part of an existing project…", "", 28)] }] }; }, "You press <b>p</b> to promote it to a new project.");
    at(117, S => { S.popup = null; S.tabs[6].name = "sail-log"; S.P.s1.temp = null; S.P.s1.proj = "sail-log"; S.toast = "moved scratch/1221-b → ~/Programming/sail-log"; }, "Now it's a project like any other, and its first session is the brainstorm.");
    at(121, S => { S.toast = null; });
    at(128, S => { S.clock = "15:05"; goTab(S, 4, "p8"); }, "Later you visit tide, and the green dot turns grey as you've now seen it.");
    at(140, S => { S.clock = "18:25"; S.P.p6.body = K.xWork("summarise today's papers", ["• Read papers/2026-12-21-*.pdf"]); S.P.p6.st = "working"; S.P.p9.body = K.cWork("write the API docs", ["⏺ Read(src/routes.ts)"], "Documenting"); S.P.p9.st = "working"; }, "<b>Evening.</b> You leave 2 agents working overnight.");
    at(150, S => { S.popup = { title: "ᗣ go", rows: [{ sec: "today" }, { cols: [col(mark("idle"), "", 2), col("sail-log", "", 13), col("brainstorm: sailing trip app", ""), col("promoted 14:25", "dim", 15)] }, { cols: [col(mark("idle"), "", 2), col("basket-api", "", 13), col("why the checkout retry is flaky", ""), col("resumed 11:31", "dim", 15)] }, { cols: [col(mark("working"), "", 2), col("paper-scan", "", 13), col("summarise today's papers", ""), col("working", "dim", 15)] }, { cols: [col(mark("working"), "", 2), col("tide-api", "", 13), col("write the API docs", ""), col("working", "dim", 15)] }] }; }, "You take a last look at the day in the popup.");
    at(158, S => { S.popup = null; S.plain = ["dim|Last login: Mon Dec 21 08:57:12 on ttys000", "~ ❯ ph attach", "", "dim|[detached from main]  2 agents still working · 0 need you", "dim|they keep running; ph attach to come back", "~ ❯ "]; }, "<b>^a d</b> detaches. The agents keep going in the daemon, and tomorrow you start with ph attach again.");
    return { dur: 170, init, steps, hint: "It's about 3 minutes at 1×, so use 2× or the beat buttons to skim through it." };
  }
  function render(S) {
    if (S.plain) return `<div class="win"><div class="chrome"><i></i><i></i><i></i><span>Ghostty</span></div><div class="term" style="padding:10px 12px;justify-content:flex-start">${S.plain.map(x => rItem(x)).join("")}<span class="caret">▌</span></div></div>`;
    return desk(term(S, { mode: "ph" }), S);
  }
  return {
    id: "s8", short: "A day in phactory", title: "A day in phactory", adr: "the recommended defaults together",
    lede: "We strung the defaults this page recommends into one day, from attaching in the morning to detaching in the evening. Status comes from the agents' own reports, and you get marks and one key to who needs you, a quiet terminal-notifier banner, no groups with domains in the popup, temporary sessions you can promote and relations shown as indentation.",
    build, render,
    notes: `<p>This is the same mock as the scenes above, with the clock compressed. The restore and resume step follows the design in ADR-002 section 6 (one daemon that resumes each agent by session id), and the search speed comes from the sessions spike (hundreds of sessions, searched in milliseconds).</p>`,
  };
})());

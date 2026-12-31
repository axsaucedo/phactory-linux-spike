/* ---------------------------------------------------------------------
   Scene 1: An agent needs me (where status comes from, and the states)
   --------------------------------------------------------------------- */
scene((() => {
  const OPTS = [
    { id: "osc", label: "The agent's own report (OSC 7501)", rec: true,
      gain: "In the spike the agent's own record arrived first or tied on every state change. Claude's records carry the text of the question or permission, and we don't install anything in your agent settings.",
      lose: "Codex's records are pretty thin (no message and no tool name), and the records don't carry a session id. We never saw an API error in the spike, so one may show up as done.",
      from: "Using it as the main source is new in phactory. Zellij reads only OSC 7501, and tuios and cmux read it as one input among several." },
    { id: "hooks", label: "+ hooks we install",
      gain: "Our hooks add the tool name, the Codex command text, the session id and API errors (StopFailure) on top of the same instant states.",
      lose: "We'd put an entry of ours in your ~/.claude/settings.json and ~/.codex/hooks.json, and Codex asks you to trust it again every time it changes.",
      from: "tuios writes 14 hook events into your settings and herdr has a built-in hook integration." },
    { id: "hooksfirst", label: "Hooks first",
      gain: "You get the most detail, and it works the same way for 20 agents.",
      lose: "Working shows up 0.3 to 1.7 s late (3 s for Codex's first prompt). It's also the option where we install the most, and it breaks silently when an agent renames an event.",
      from: "cmux gets its status from hooks it injects through a wrapper on PATH, and only uses OSC 7501 to unstick a row." },
    { id: "screen", label: "Reading the screen",
      gain: "It works for any program, and the program doesn't have to cooperate.",
      lose: "A dialog shape it hasn't seen before reads as idle, a quiet pane reads as done and a crashed agent reads as an idle shell.",
      from: "herdr has screen rules per agent and about a dozen open issues where a blocked agent shows as idle or done. agent-deck reads the screen too." },
    { id: "tmux", label: "tmux with hooks",
      gain: "It already works, so we don't have to build anything.",
      lose: "You get one glyph per window instead of one per pane. The permission notice arrives 6 s late, a question shows as a permission, Codex mostly shows nothing and a crashed agent looks like it's working forever.",
      from: "A tmux setup with status scripts on hooks." },
  ];
  const SID = { p1: "a41f…", p2: "019b…", p3: "7c1e…", p4: "e09d…" };
  function init(o) {
    const S = {
      tabs: [
        { name: "webshop", panes: ["p1", "p2"], dom: "shop" },
        { name: "infra", panes: ["p3"], dom: "ops" },
        { name: "notes", panes: ["p4", "p5"], dom: "personal" },
      ],
      at: 0, focus: "p1", log: [], sess: "main", clock: "10:42",
      P: {
        p1: { agent: "claude", proj: "price-svc", st: "idle", caret: true, body: K.cIdle(["dim|⏺ Added the price lookup endpoint. 12 tests pass.", "dim|"]) },
        p2: { agent: "codex", proj: "basket-api", st: "working", body: K.xWork("make the basket tests pass", ["• Ran npm test", "dim|  └ 46 passed, 2 failed", "• Edited src/basket/total.ts (+6 -2)"]) },
        p3: { agent: "claude", proj: "infra-tf", st: "working", body: K.cWork("plan the move of the image bucket to eu-west", ["⏺ Read(modules/storage/main.tf)", "dim|  ⎿ Read 88 lines", "⏺ Update(modules/storage/main.tf)", "dim|  ⎿ Updated with 4 additions"], "Moseying") },
        p4: { agent: "claude", proj: "notes-site", st: "working", body: K.cWork("publish the draft about tide tables", ["⏺ Read(drafts/tides.md)", "⏺ Bash(make build)", "dim|  ⎿ built 41 pages"], "Publishing") },
        p5: { agent: "aider", proj: "recipe-bot", st: "unknown", body: ["dim|aider v0.86 · main model: some-model", "dim|repo-map: using 1024 tokens", "user|> refactor the ingredient parser", "Applied edit to parser.py", "dim|Commit 3f2a1c9 refactor: split parser", "> "] },
      },
    };
    if (o !== "osc") for (const k in SID) S.P[k].sid = SID[k];
    if (o === "osc") { S.P.p2.sid = null; }
    if (o === "screen") S.P.p5.st = "idle";
    if (o === "tmux") { for (const id in S.P) S.P[id].st = "none"; S.tabs[1].glyph = "⚙"; S.tabs[2].glyph = "⚙"; }
    return S;
  }
  function build(o) {
    const steps = []; const at = (t, fn, cap) => steps.push({ t, fn, cap });
    const ph = o === "osc" || o === "hooks" || o === "hooksfirst";
    const b64 = s => btoa(unescape(encodeURIComponent(s))).slice(0, 14) + "…";
    const oscTxt = (st, kind, app, msg) => `state=${st}${kind ? ":kind=" + kind : ""}:app=${app}${msg ? ":msg=" + b64(msg) + ` <span style="opacity:.7">"${esc(msg)}"</span>` : ""}`;
    const appOf = id => id === "p2" ? "codex" : "claude-code";
    function ev(t, id, spec) {
      if (spec.content) at(t, spec.content, typeof spec.cap === "object" ? (spec.cap[o] || spec.cap.ph && ph && spec.cap.ph || spec.cap.all) : spec.cap);
      else if (spec.cap) at(t, null, typeof spec.cap === "object" ? (spec.cap[o] || (ph && spec.cap.ph) || spec.cap.all) : spec.cap);
      const codex = id === "p2";
      if (ph && spec.proc) {
        at(t + 0.05, S => { setSt(S, id, "error", { msg: "process exited (" + spec.proc + ")" }); logE(S, "proc", `${id} ${S.P[id].agent} exited with code ${spec.proc}: phactory owns the process, so it knows at once`); notify(S, id); });
        if (o !== "osc" && false) {}
        return;
      }
      if ((o === "osc" || o === "hooks") && spec.osc) {
        const x = spec.osc;
        at(t + (x.d || 0), S => {
          setSt(S, id, x.st, { kind: x.kind || null, msg: codex ? null : (x.msg || null) });
          logE(S, "osc", oscTxt(x.st, x.kind, appOf(id), codex ? null : x.msg) + (x.note ? ` <i>${x.note}</i>` : ""), x.bad ? "bad" : "");
          if (x.st === "blocked" || x.st === "done" || x.st === "error") notify(S, id);
        });
      }
      if (o === "hooks" && spec.hook) {
        const h = spec.hook;
        at(t + Math.max(h.d || 0, (spec.osc && spec.osc.d) || 0) + 0.06, S => {
          const p = S.P[id];
          if (h.err) { setSt(S, id, "error", { msg: h.err }); notify(S, id); }
          if (h.tool !== undefined) p.tool = h.tool;
          if (codex && h.msg) p.msg = h.msg;
          logE(S, "hook", `${h.name}${h.tool ? " tool=" + h.tool : ""}${h.msg && codex ? ' "' + esc(h.msg) + '"' : ""}${h.err ? " " + esc(h.err) : ""} session=${SID[id]}`);
        });
      }
      if (o === "hooksfirst" && (spec.hook || spec.osc)) {
        const h = spec.hook || {}; const x = spec.osc || {};
        const d = h.hf !== undefined ? h.hf : (h.d || 0);
        at(t + d, S => {
          const st = h.err ? "error" : (h.st || x.st);
          setSt(S, id, st, { kind: x.kind || null, msg: h.err || (codex ? h.msg : x.msg) || null, tool: h.tool || null });
          logE(S, "hook", `${h.name || "?"}${h.tool ? " tool=" + h.tool : ""} → ${st}${d > 0.25 ? ` <i>(+${d.toFixed(1)} s after the screen)</i>` : ""}`);
          if (st === "blocked" || st === "done" || st === "error") notify(S, id);
        });
      }
      if (o === "screen" && spec.screen) {
        for (const sc of [].concat(spec.screen)) {
          at(t + sc.d, S => {
            setSt(S, id, sc.st, { kind: sc.kind || null, msg: sc.msg || null });
            logE(S, "screen", sc.note, sc.bad ? "bad" : "");
            if (sc.sound) S.banner = { at: S.now, icon: "gh", app: "herdr", title: "♪ " + S.P[id].proj + " is done", body: "read from the screen: the pane went quiet" };
            else if (sc.st === "blocked") notify(S, id, { app: "herdr", icon: "gh" });
          });
        }
      }
      if (o === "tmux" && spec.tmux) {
        const x = spec.tmux;
        at(t + x.d, S => {
          const ti = S.tabs.findIndex(tb => tb.panes.includes(id));
          if (x.glyph !== undefined) S.tabs[ti].glyph = x.glyph;
          logE(S, "tmux", x.note, x.bad ? "bad" : "");
          if (x.banner) S.banner = { at: S.now, icon: "tn", app: "terminal-notifier", title: x.banner, sub: S.tabs[ti].name, body: x.body || "" };
        });
      }
    }
    // t0: what each source knows at the start
    at(0, S => {
      if (ph) logE(S, "ph", "p5 runs aider: no 7501 record, no hook. Shown as <b>unknown</b>, never idle.");
      if (o === "screen") logE(S, "screen", "p5 aider: no rule for this program, guessed idle", "bad");
      if (o === "tmux") logE(S, "tmux", "codex in tab 1 and aider in tab 3 have no status path", "bad");
      if (o === "hooks") logE(S, "hook", "SessionStart events gave a session id for every Claude and Codex pane");
    }, { ph: "You have 4 agents in 3 tabs, and 3 of them are working. You're in price-svc and about to type. The fifth pane runs a program that never reports its state, so it shows a question mark.", screen: "You have 4 agents in 3 tabs. The screen reader has no rule for the aider pane, so it has already guessed that it's idle.", tmux: "This is tmux 3.4 with hooks that set one glyph per window. The Codex pane and the aider pane have no way to report their status." }[ph ? "ph" : o]);
    // E1: typing a prompt in p1
    const prompt = "add a cache to the price lookup";
    for (let i = 1; i <= prompt.length; i++) at(0.6 + i * 0.045, S => { S.P.p1.typing = prompt.slice(0, i); });
    ev(2.2, "p1", {
      content: S => { S.P.p1.typing = ""; S.P.p1.body = K.cWork(prompt, ["⏺ Read(src/price/lookup.ts)", "dim|  ⎿ Read 142 lines"], "Brewing"); },
      cap: { all: "You send a prompt. Watch how quickly each source says <b>working</b>.", hooksfirst: "You send a prompt, and we measured the UserPromptSubmit hook arriving about 0.7 s after the screen changed.", tmux: "You send a prompt, and UserPromptSubmit sets the window glyph about 0.7 s later." },
      osc: { st: "working", d: 0.05, msg: "Reading src/price/lookup.ts" },
      hook: { name: "UserPromptSubmit", d: 0.15, hf: 0.7 },
      screen: { d: 0.5, st: "working", note: 'p1: spinner text "Brewing…" matched → working' },
      tmux: { d: 0.7, glyph: "⚙", note: "UserPromptSubmit → @agent_status working → window glyph ⚙" },
    });
    // E2: p3 permission
    ev(4.0, "p3", {
      content: S => { S.P.p3.body = K.cPerm("plan the move of the image bucket to eu-west", ["⏺ Update(modules/storage/main.tf)", "dim|  ⎿ Updated with 4 additions"], "Bash command", "terraform plan -out=tf.plan", "Plan the bucket move"); },
      cap: { ph: "infra-tf asks to run a command in a tab you're not looking at. Its mark turns into an amber triangle, the tab gets an amber underline and you get one banner.", screen: "infra-tf asks to run a command. herdr knows this dialog shape, so it reads it as blocked about a second later.", tmux: "infra-tf asks to run a command. Nothing changes yet, because your hook waits for Claude's permission_prompt notification." },
      osc: { st: "blocked", kind: "permission", msg: "approve Bash: terraform plan -out=tf.plan" },
      hook: { name: "PermissionRequest", d: 0.05, hf: 0.5, tool: "Bash" },
      screen: { d: 0.8, st: "blocked", kind: "permission", note: 'p3: matched "Do you want to proceed?" → blocked' },
      tmux: { d: 6.05, glyph: "🔹", note: "Notification permission_prompt arrived 6 s after the prompt (measured) → 🔹", banner: "Claude Code needs your permission", body: "Claude needs your permission to use Bash" },
    });
    // E3: p4 done while away
    ev(6.5, "p4", {
      content: S => { S.P.p4.body = K.cDone("publish the draft about tide tables", ["⏺ Bash(make build)", "dim|  ⎿ built 41 pages", "⏺ Bash(make publish)", "dim|  ⎿ uploaded 3 changed files"], "Published. The tide tables draft is live; 3 files changed."); },
      cap: { ph: "notes-site finishes while you're in another tab. We mark it as <b>done, not yet seen</b>, which is a green dot that stays until you look at it.", screen: "notes-site finishes. herdr waits for the screen to go quiet, then calls it done and plays a sound.", tmux: "notes-site finishes. The Stop hook sets the window back to plain, as such hooks only know idle and no 'done and not seen'." },
      osc: { st: "done" },
      hook: { name: "Stop", d: 0 },
      screen: { d: 1.2, st: "done", note: "p4: no spinner, prompt back, quiet → done ♪", sound: true },
      tmux: { d: 0.05, glyph: "", note: "Stop → auto → idle (no done-and-not-seen state)" },
    });
    // E4: p1 question
    ev(9.0, "p1", {
      content: S => { S.P.p1.body = K.cQ(prompt, ["⏺ Read(src/price/lookup.ts)", "dim|  ⎿ Read 142 lines", "⏺ Read(config/cache.example.yml)"], "Cache store", "Which store should the cache use?", ["Redis (shared, survives restarts)", "SQLite (a local file, simplest)"]); S.P.p1.caret = false; },
      cap: { ph: "price-svc, the pane you're in, asks you a question. It goes to <b>blocked, kind question</b>, with the question itself as the message. You don't get a banner because you're already looking at it.", hooksfirst: "price-svc asks a question. We measured that the PreToolUse hook for AskUserQuestion catches it as a question, but only because we add a special case that maps that one tool to 'question'.", screen: "price-svc asks a question in a dialog shape herdr has no rule for, so it reads as idle. A few seconds later it gets it wrong a second time.", tmux: "price-svc asks a question. Nothing happens for 5 s, and then your hook shows it as a permission, because Claude fires permission_prompt for questions too." },
      osc: { st: "blocked", kind: "question", msg: "answer: Which store should the cache use? (Redis · SQLite)" },
      hook: { name: "PreToolUse", d: 0, hf: 0, tool: "AskUserQuestion", st: "blocked" },
      screen: [{ d: 1.0, st: "idle", note: "p1: new dialog shape, no rule matches → idle", bad: true }, { d: 4.2, st: "done", note: "p1: quiet for 3 s → done ♪ (it is waiting for you)", bad: true, sound: true }],
      tmux: { d: 5.5, glyph: "🔹", note: "permission_prompt also fires for a question → shown as a permission", bad: true, banner: "Claude Code needs your permission", body: "Claude needs your permission" },
    });
    // E5: p2 codex permission
    ev(11.0, "p2", {
      content: S => { S.P.p2.body = K.xPerm("make the basket tests pass", ["• Edited src/basket/total.ts (+6 -2)"], "npm test -- --runInBand"); },
      cap: { osc: "Codex, in the pane next to you, asks to run a command. Its record just says blocked, kind permission, with no message and no command.", hooks: "Codex asks to run a command. 7501 says blocked, and the PermissionRequest hook adds the command text and the tool name.", hooksfirst: "Codex asks to run a command. Its PermissionRequest hook carries the command, and we measured it arriving 0.07 s before the screen changed.", screen: "Codex asks to run a command. Its newer footer row confuses the rule, so herdr reads it as idle.", tmux: "Codex asks to run a command. Nothing changes, because the hook for Codex doesn't reach this pane." },
      osc: { st: "blocked", kind: "permission" },
      hook: { name: "PermissionRequest", d: 0, hf: 0, tool: "shell", msg: "npm test -- --runInBand" },
      screen: { d: 1.0, st: "idle", note: "p2: Codex footer has an extra row → prompt box read as idle", bad: true },
      tmux: { d: 0.5, note: "no change: the Codex hook has no pane to write to", bad: true },
    });
    // E6: answer p1
    ev(13.5, "p1", {
      content: S => { S.P.p1.body = K.cWork(prompt, ["⏺ User answered: Redis (shared, survives restarts)", "⏺ Update(src/price/cache.ts)", "dim|  ⎿ Added 18 lines"], "Caching"); S.P.p1.caret = true; },
      cap: "You answer Redis and it goes back to working.",
      osc: { st: "working", msg: "Updating src/price/cache.ts" },
      hook: { name: "PostToolUse", d: 0.2, hf: 0.3, tool: "Edit" },
      screen: { d: 0.5, st: "working", note: "p1: spinner matched → working" },
      tmux: { d: 0.4, glyph: "⚙", note: "PostToolUse → working" },
    });
    // E7: jump to the next agent that needs him
    at(15.0, S => { goTab(S, 1, "p3"); S.hint = ph ? '<span class="k">^a n</span> → infra-tf, waiting since 0:04 (1 of 2)' : ""; logE(S, "you", ph ? "^a n: next that needs you, oldest first" : "prefix 2: you go to the window yourself"); },
      { ph: "You press <b>^a n</b>, which takes you to the agent that has waited longest, infra-tf. If you press it again it takes you to Codex.", screen: "You go to infra-tf. herdr's list shows it as blocked, but it also shows price-svc as done, which was wrong.", tmux: "You switch to window 2 by hand, as the 🔹 has finally appeared." }[ph ? "ph" : o]);
    at(16.0, S => { S.hint = ""; });
    ev(16.5, "p3", {
      content: S => { S.P.p3.body = K.cWork("plan the move of the image bucket to eu-west", ["⏺ Bash(terraform plan -out=tf.plan)", "dim|  ⎿ Plan: 2 to add, 1 to change, 0 to destroy."], "Moseying"); },
      cap: "You approve and infra-tf goes back to work.",
      osc: { st: "working", msg: "Running terraform plan" },
      hook: { name: "PostToolUse", d: 0.2, hf: 0.3, tool: "Bash" },
      screen: { d: 0.5, st: "working", note: "p3: spinner matched → working" },
      tmux: { d: 0.4, glyph: "⚙", note: "PostToolUse → working" },
    });
    // E8: codex crashes
    ev(18.0, "p2", {
      content: S => { S.P.p2.body = K.crash(["user|› make the basket tests pass", "• Edited src/basket/total.ts (+6 -2)"], 101); },
      cap: { ph: "Codex crashes. In the spike no agent reported its own crash, but phactory started the process, so it sees the exit right away and shows <b>error</b> with a red cross.", screen: "Codex crashes. The screen now shows a shell prompt, so herdr reads it as idle.", tmux: "Codex crashes and nothing reports it. If it had been Claude, the window would say working forever." },
      proc: 101,
      screen: { d: 1.0, st: "idle", note: "p2: shell prompt visible → idle (it crashed)", bad: true },
      tmux: { d: 0.5, note: "no event: a killed agent sends nothing", bad: true },
    });
    // E9: p3 API error
    ev(20.0, "p3", {
      content: S => { S.P.p3.body = K.cErr("plan the move of the image bucket to eu-west", ["⏺ Bash(terraform plan -out=tf.plan)", "dim|  ⎿ Plan: 2 to add, 1 to change, 0 to destroy."], "overloaded (529)"); },
      cap: { osc: "infra-tf hits an API error and gives up. We never triggered this in the spike, so we don't know what Claude's record says. We draw it here as done, which may be wrong.", hooks: "infra-tf hits an API error. The StopFailure hook reports it, so the pane shows <b>error</b> with the reason.", hooksfirst: "infra-tf hits an API error, and the StopFailure hook reports it.", screen: "infra-tf hits an API error. A rule can match the text 'API Error', so herdr gets this one right.", tmux: "infra-tf hits an API error. You don't hook StopFailure, so the window keeps saying working." },
      osc: { st: "done", note: "(not measured: may be error)", bad: true },
      hook: { name: "StopFailure", d: 0, hf: 0, err: "API error: overloaded (529)" },
      screen: { d: 1.2, st: "error", msg: "API Error: overloaded", note: 'p3: matched "API Error" → error' },
      tmux: { d: 0.5, note: "no StopFailure hook: still ⚙ working", bad: true },
    });
    // E10: go to notes
    at(22.0, S => { goTab(S, 2, "p4"); logE(S, "you", "prefix 3"); },
      { ph: "You go to tab 3, and notes-site's green dot turns into a grey circle as you've now seen it. The aider pane still shows a question mark, because nothing has ever told us what it's doing.", screen: "You go to tab 3. herdr shows aider as idle, but that's just a guess.", tmux: "You go to tab 3 and read the screens yourself to find out what happened." }[ph ? "ph" : o]);
    return { dur: 25, init: () => init(o), steps, hint: "We replay the same 25 seconds under each option." };
  }
  const HOOKJSON = `"hooks": {
  "PermissionRequest": [{ "hooks": [{ "type": "command",
     "command": "~/.local/share/phactory/hook claude" }] }],
  "PreToolUse":  [ …same line… ],
  "Stop":        [ …same line… ],
  "StopFailure": [ …same line… ],
  "SessionStart":[ …same line… ]
}`;
  return {
    id: "s1", short: "An agent needs me", title: "An agent needs me", adr: "ADR-003 sections 1 and 2: where status comes from, and the states",
    lede: "You have 4 agents in 3 tabs. Over 25 seconds one starts working, one asks for a permission, one asks a question, one finishes while you're in another tab, Codex crashes and one hits an API error. A fifth pane runs a program that never reports its state. When you switch the source and replay, the panes show exactly the same thing and only what the tool understands changes. The log on the right shows what it heard and when.",
    optLabel: "Status from", options: OPTS, build,
    render: (S, o) => desk(term(S, { mode: o === "tmux" ? "tmux" : "ph" }), S),
    side: (S, o) => sideLog(S, "What the tool heard", o === "hooks" || o === "hooksfirst"
      ? `<h4>Added to ~/.claude/settings.json</h4><pre>${esc(o === "hooks" ? HOOKJSON : HOOKJSON.replace("SessionStart", "UserPromptSubmit, PostToolUse,\n  SubagentStart, SubagentStop, SessionEnd,\n  Interrupt, Notification, SessionStart"))}</pre><p style="margin:4px 0;color:var(--muted)">We install one script file and add one line per event. Codex gets the same in ~/.codex/hooks.json and asks you to trust it once.</p>`
      : o === "osc" ? `<p style="margin:0;color:var(--muted)">We don't install anything. phactory answers Claude's <code>OSC 7501 ; ?</code> probe, and Codex sends its records without being asked. We get the session id by launching the agent with an id we choose.</p>`
      : o === "tmux" ? `<p style="margin:0;color:var(--muted)">The glyphs stand in the window names. A restore loses the status.</p>` : ""),
    notes: `<ul><li><b>Measured</b> (spikes/agent-state.md): OSC 7501 arrived first or tied on every transition. Claude's records carry the message and Codex's don't, and Claude needs us to answer its probe. We measured the hook delays (UserPromptSubmit +0.07 to +0.26 s, PermissionRequest +0.05 s, Codex working +0.4 to +1.2 s, first prompt up to 3 s). permission_prompt arrived 6 s late and also fired for a question, and no agent reported its own crash.</li>
      <li><b>Read</b> (notifications.md, codebases/herdr.md): herdr reads the screen and has open issues where blocked shows as idle or done. tuios misread a Codex footer change in #1588.</li>
      <li><b>Made up</b>: the projects, the prompts and the exact screen-reader mistakes in this run (each is a kind of mistake people have reported, but we didn't reproduce them). We also made up what Claude's record says on an API error, as we didn't trigger one in the spike.</li></ul>`,
  };
})());

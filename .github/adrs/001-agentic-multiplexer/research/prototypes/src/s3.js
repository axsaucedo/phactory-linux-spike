/* ---------------------------------------------------------------------
   Scene 3: How a notification reaches me
   --------------------------------------------------------------------- */
scene((() => {
  const OPTS = [
    { id: "tn", label: "terminal-notifier", rec: true,
      gain: "It works wherever it's authorised to show banners. A click runs a command, so it can run ph focus and bring Ghostty forward on the right pane.",
      lose: "The banner shows terminal-notifier's icon and name instead of ours. We haven't tried the click-to-pane path yet, and a process outside your login session may not be able to reach notifications (herdr#5905).",
      from: "It's a common choice, and herdr and a bunch of small tools shell out to it in the same way." },
    { id: "app", label: "A small signed helper app",
      gain: "The banner shows our name and icon with buttons we control. The click arrives inside our own code, so we can be sure it focuses the pane, and later we could add a menu bar list or a dock count.",
      lose: "We'd need an Apple Developer ID (a yearly fee) and to sign every build, and it's one more program to keep running.",
      from: "cmux has its own app. If phactory ever gets a native window, it would get this for free." },
    { id: "mark", label: "In-terminal mark only",
      gain: "There's nothing to install or allow, it works over ssh and it never interrupts you.",
      lose: "If you're in another app you only find out when you come back, unless you set Ghostty to bounce its dock icon on a bell.",
      from: "tuios writes its alerts into the terminal stream and never raises a desktop notification, and Zellij does the same." },
    { id: "phone", label: "A phone message",
      gain: "It reaches you when you're away from the desk. We only send it after a quiet spell (no keys for 60 s), so it never fires while you're typing.",
      lose: "It's a third place to look. Claude's own app already pushes for Claude, so it's easy to get 2 messages for one event.",
      from: "ntfy-based approvers (hookline waits 20 s), Claude Code's Remote Control push and a chat webhook." },
  ];
  function init() {
    return {
      tabs: [{ name: "webshop", panes: ["p1", "p2"] }, { name: "infra", panes: ["p3"] }, { name: "notes", panes: ["p5"] }],
      at: 0, focus: "p1", log: [], sess: "main", front: "browser",
      P: {
        p1: { agent: "claude", proj: "price-svc", st: "working", body: K.cWork("add cache metrics", ["⏺ Update(src/price/metrics.ts)"], "Brewing") },
        p2: { agent: "claude", proj: "webshop-ui", st: "idle", body: K.cIdle() },
        p3: { agent: "claude", proj: "infra-tf", st: "working", body: K.cWork("apply the bucket plan", ["⏺ Read(tf.plan)"], "Moseying") },
        p5: { agent: "claude", proj: "notes-site", st: "idle", body: K.cIdle() },
      },
    };
  }
  function build(o) {
    const steps = []; const at = (t, fn, cap) => steps.push({ t, fn, cap });
    at(0, null, "You're reading something in the browser, and phactory is in the Ghostty window behind it.");
    at(1.5, S => {
      S.P.p3.body = K.cPerm("apply the bucket plan", ["⏺ Read(tf.plan)"], "Bash command", "terraform apply tf.plan", "Apply the bucket plan");
      setSt(S, "p3", "blocked", { kind: "permission", msg: "approve Bash: terraform apply tf.plan", since: S.now });
      if (o === "tn") S.banner = { at: S.now, dur: 4, icon: "tn", app: "terminal-notifier", title: "infra-tf needs a permission", sub: "phactory · tab 2 · claude", body: "approve Bash: terraform apply tf.plan" };
      if (o === "app") S.banner = { at: S.now, dur: 4, icon: "ph", app: "phactory", title: "infra-tf needs a permission", sub: "tab 2 · claude · waiting since 10:42", body: "approve Bash: terraform apply tf.plan", acts: ["Show", "Snooze 1 h"] };
      if (o === "mark") S.bounce = S.now;
    }, { tn: "infra-tf asks for a permission and terminal-notifier shows a banner. phactory sets the title and message, but the icon and the app name are terminal-notifier's.", app: "infra-tf asks for a permission, and phactory's own small app shows a banner with our icon, our name and our buttons.", mark: "infra-tf asks for a permission, but nothing shows up over the browser. If you set Ghostty's bell to ask for attention, its dock icon bounces once.", phone: "infra-tf asks for a permission. You typed something 10 s ago, so we don't send anything to the phone yet and you only get the marks in the terminal." }[o]);
    if (o === "phone") {
      at(4.0, S => { S.phone = { title: "infra-tf needs a permission", body: "approve Bash: terraform apply tf.plan", at: S.now }; }, "You haven't pressed a key for 60 s (we compressed the clock here), so we send one message to the phone. It has no buttons, as you answer a permission at the desk or in the Claude app through Remote Control.");
      at(7.0, S => { S.front = "ghostty"; goTab(S, 1, "p3"); }, "You come back to the desk and press <b>^a n</b>.");
      at(8.5, S => { S.P.p3.body = K.cWork("apply the bucket plan", ["⏺ Bash(terraform apply tf.plan)"], "Applying"); setSt(S, "p3", "working"); S.phone.gone = S.now; }, "You approve and phactory withdraws its phone message. Claude's own push isn't withdrawn when you answer somewhere else, which is an open issue.");
      return { dur: 11, init, steps };
    }
    at(3.8, S => { S.cursor = o === "mark" ? "dock" : "banner"; }, o === "mark" ? "You notice the dock icon and click Ghostty." : "You click the banner.");
    at(4.4, S => { S.click = S.now; });
    at(5.0, S => { S.click = false; S.cursor = null; S.front = "ghostty"; if (o !== "mark") goTab(S, 1, "p3"); S.bounce = false; S.banner = null; },
      { tn: "terminal-notifier runs <code>ph focus p3</code> and brings Ghostty forward, so you land on infra-tf. This is the 'more work' the ADR mentions, as it's one command on click that we haven't tried for real yet.", app: "The click arrives inside the helper, which tells phactory to focus the pane, so you land on infra-tf.", mark: "Ghostty comes forward on whatever tab you left it on, and the amber mark on tab 2 tells you where to go." }[o]);
    if (o === "mark") at(6.5, S => { goTab(S, 1, "p3"); S.hint = '<span class="k">^a n</span> → infra-tf'; }, "You press one more key, <b>^a n</b>, and you're there.");
    at(8.0, S => { S.hint = ""; S.P.p3.body = K.cWork("apply the bucket plan", ["⏺ Bash(terraform apply tf.plan)"], "Applying"); setSt(S, "p3", "working"); }, "You read the prompt in the pane and approve it.");
    return { dur: 10, init, steps };
  }
  function render(S, o) {
    const front = S.front === "ghostty";
    const other = `<div class="otherapp" style="${front ? "z-index:1;opacity:.0" : ""}"><div class="bar">◀ ▶ &nbsp; a long article about tides and harbours</div><div class="pg"><b style="color:var(--fg)">Why the tide is late in narrow harbours</b><div style="width:92%"></div><div style="width:85%"></div><div style="width:88%"></div><div style="width:60%"></div><div style="width:90%"></div><div style="width:76%"></div></div></div>`;
    const dock = `<div class="dock"><i style="background:#3b7ddd">◎</i><i class="${S.bounce ? "bounce" : ""}" style="background:#222;${S.bounce ? "animation-delay:-" + (S.T - S.bounce).toFixed(2) + "s" : ""}">👻${S.bounce ? '<span class="bd">1</span>' : ""}</i><i style="background:#999">✉</i>${o === "app" ? '<i style="background:#0a7fc0">ᗣ</i>' : ""}</div>`;
    let cur = "";
    if (S.cursor === "banner") cur = `<div class="cursor ${S.click ? "click" : ""}" style="right:180px;top:44px;--d:-${S.click ? (S.T - S.click).toFixed(2) : 0}s"></div>`;
    if (S.cursor === "dock") cur = `<div class="cursor ${S.click ? "click" : ""}" style="left:50%;bottom:20px;--d:-${S.click ? (S.T - S.click).toFixed(2) : 0}s"></div>`;
    let phone = "";
    if (o === "phone") phone = `<div class="phone"><div class="scr"><div class="clock">10:43</div>${S.phone && !S.phone.gone ? `<div class="note" style="animation-delay:-${(S.T - S.phone.at).toFixed(2)}s"><div class="a">ntfy · phactory</div><b>${esc(S.phone.title)}</b><div>${esc(S.phone.body)}</div></div>` : S.phone && S.phone.gone ? '<div class="note" style="opacity:.6"><div class="a">ntfy · phactory</div>withdrawn: you answered at the desk</div>' : ""}</div></div>`;
    return desk(`<div style="position:relative;z-index:${front ? 5 : 2}">${term(S, { mode: "ph" })}</div>` + other + dock + cur + phone, S);
  }
  return {
    id: "s3", short: "How a notification reaches me", title: "How a notification reaches me", adr: "ADR-003 section 4",
    lede: "An agent asks for a permission while you're in another app. We show 4 ways you could hear about it and what a click on each does. We draw the banners in the page, so nothing is actually sent.",
    optLabel: "Delivered by", options: OPTS, build, render,
    notes: `<ul><li><b>Measured</b> (notifications.md): terminal-notifier 3.1.0 has <code>-group</code> to replace a banner instead of stacking it and <code>-execute</code> to run a command on click, but it's an unsigned wrapper and can't show our icon.</li>
      <li><b>Read</b>: tuios never raises a desktop notification itself, and cmux has its own app with buttons. herdr#5905 covers processes outside the login session, and anthropics/claude-code#76900 covers the Claude push not being withdrawn.</li>
      <li><b>Not tried</b>: we haven't tried click-to-pane through <code>-execute ph focus</code>, a signed helper or Ghostty's bell bouncing the dock yet. We'll spike these as you asked.</li></ul>`,
  };
})());

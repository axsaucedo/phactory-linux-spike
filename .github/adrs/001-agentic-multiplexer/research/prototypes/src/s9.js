/* ---------------------------------------------------------------------
   My picks: one answer per scene question, a comment each, copy as text
   --------------------------------------------------------------------- */
const PICKS = [
  { id: "1", scene: "s1", title: "1. An agent needs me (ADR-003 sections 1 and 2)", qs: [
    { id: "src", q: "Status comes from", opts: ["The agent's own report (OSC 7501)", "+ hooks we install", "Hooks first", "Reading the screen", "Keep today's tmux setup"], rec: 0 },
    { id: "states", q: "The 6 states and the roll-up", opts: ["They look right", "Something is missing or wrong (say what)"], rec: 0 }] },
  { id: "2", scene: "s2", title: "2. What interrupts me (ADR-003 section 3)", qs: [
    { id: "how", q: "Interrupt by", opts: ["Mark always, interrupt rarely", "Inbox, answering in place", "Persistent sidebar"], rec: 0 },
    { id: "life", q: "Active / paused / dormant", opts: ["Derived, shown in the popup", "Not needed"], rec: 0 },
    { id: "acts", q: "Snooze / settle / quiet", opts: ["Later, when I run more sessions", "In the first version", "Never"], rec: 0 }] },
  { id: "3", scene: "s3", title: "3. How a notification reaches me (ADR-003 section 4)", qs: [
    { id: "how", q: "Delivered by", opts: ["terminal-notifier", "A small signed helper app", "In-terminal mark only", "A phone message", "A combination (say which)"], rec: 0 }] },
  { id: "4", scene: "s4", title: "4. An agent drives phactory (ADR-003 sections 5 and 6)", qs: [
    { id: "surface", q: "Agents learn it by", opts: ["A skill + the ph command; a tool server later", "A tool server first", "Both from the start"], rec: 0 }] },
  { id: "5", scene: "s5", title: "5. What gets installed (ADR-003 section 7)", qs: [
    { id: "install", q: "Install", opts: ["Nothing in agent settings", "Hooks, as one script file", "A wrapper on PATH"], rec: 0 }] },
  { id: "6", scene: "s6", title: "6. Projects, domains and groups (ADR-001 sections 2 to 4)", qs: [
    { id: "groups", q: "Group tabs", opts: ["No groups, just tabs", "Grouped by project, automatically", "Grouped by domain, automatically", "Named groups I switch between"], rec: 0 },
    { id: "dom", q: "Domain on tabs", opts: ["Only in the popup", "Faint label on each tab"], rec: 0 }] },
  { id: "7", scene: "s7", title: "7. Temporary sessions and relations (ADR-001 sections 2 and 5)", qs: [
    { id: "where", q: "Temporary sessions", opts: ["Outside a project, or inside one", "Only outside, in a scratch folder"], rec: 0 },
    { id: "rel", q: "Show relations as", opts: ["Indented in the popup list", "A small tree in the preview", "A breadcrumb on the pane", "Indentation plus the breadcrumb"], rec: 0 }] },
  { id: "8", scene: "s8", title: "8. A day in phactory", qs: [
    { id: "day", q: "The day as a whole", opts: ["It feels right", "Something is off (say what)"], rec: 0 }] },
];
const PKEY = "phactory-experience-picks";
let pstate = {};
function initPicks() {
  try { pstate = JSON.parse(localStorage.getItem(PKEY) || "{}"); } catch (e) { pstate = {}; }
  const save = () => { try { localStorage.setItem(PKEY, JSON.stringify(pstate)); } catch (e) {} };
  const host = document.getElementById("picks");
  host.innerHTML = PICKS.map(p => `<div class="pick" data-p="${p.id}"><div class="q">${esc(p.title)}<small><a href="#${p.scene}">replay the scene</a></small></div><div>` +
    p.qs.map(q => `<div style="margin-bottom:4px"><span style="color:var(--muted);font-size:13px;margin-right:8px">${esc(q.q)}:</span>` +
      q.opts.map((o, i) => `<label><input type="radio" name="pk-${p.id}-${q.id}" value="${i}" ${pstate[p.id + "." + q.id] === i ? "checked" : ""}>${esc(o)}${i === q.rec ? ' <span style="color:var(--accent);font-size:11px">sea.</span>' : ""}</label>`).join("") + `</div>`).join("") +
    `<textarea placeholder="Comment (optional): why, what's missing, what you'd change" data-c="${p.id}">${esc(pstate[p.id + ".comment"] || "")}</textarea></div></div>`).join("");
  host.querySelectorAll("input[type=radio]").forEach(r => r.onchange = () => { const [, pid, qid] = r.name.split("-"); pstate[pid + "." + qid] = +r.value; save(); updatePicks(); });
  host.querySelectorAll("textarea").forEach(t => t.oninput = () => { pstate[t.dataset.c + ".comment"] = t.value; save(); updatePicks(); });
  document.getElementById("copy").onclick = () => {
    const text = picksText();
    const done = () => toastPage("Copied. Paste it into the Claude session.");
    const fallback = () => { const ta = document.createElement("textarea"); ta.value = text; document.body.append(ta); ta.select(); try { document.execCommand("copy"); } catch (e) {} ta.remove(); done(); };
    if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(text).then(done, fallback); else fallback();
  };
  updatePicks();
}
function picksText() {
  const lines = ["# phactory experience picks", ""];
  for (const p of PICKS) {
    lines.push("## " + p.title);
    for (const q of p.qs) {
      const v = pstate[p.id + "." + q.id];
      lines.push("- " + q.q + ": " + (typeof v === "number" ? q.opts[v] + (v === q.rec ? " [as recommended]" : " [NOT the recommendation]") : "OPEN"));
    }
    const c = (pstate[p.id + ".comment"] || "").trim();
    if (c) lines.push("  - Comment: " + c.replace(/\n+/g, " "));
    lines.push("");
  }
  return lines.join("\n");
}
function updatePicks() {
  const total = PICKS.reduce((n, p) => n + p.qs.length, 0);
  const done = PICKS.reduce((n, p) => n + p.qs.filter(q => typeof pstate[p.id + "." + q.id] === "number").length, 0);
  document.getElementById("pickcount").textContent = done + " of " + total + " answered";
  document.getElementById("out").textContent = picksText();
}
function toastPage(msg) { const t = document.getElementById("toastpage"); t.textContent = msg; t.classList.add("on"); setTimeout(() => t.classList.remove("on"), 1600); }

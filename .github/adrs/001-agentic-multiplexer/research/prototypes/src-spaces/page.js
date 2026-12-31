/* ======================================================================
   The page: stages with windows in them, controls, choices and answers.
   ====================================================================== */
const $ = s => document.querySelector(s), el = (tag, cls, html) => { const e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; return e; };
const store = { get: (k, d) => { try { return localStorage.getItem("phactory-spaces-" + k) ?? d; } catch (e) { return d; } }, set: (k, v) => { try { localStorage.setItem("phactory-spaces-" + k, v); } catch (e) { } } };
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));

/* a stage holds one or two windows on one world */
class Stage {
  constructor(host, live) { this.host = host; this.live = live; this.wins = []; this.active = 0; }
  show(world, opts) {
    this.host.innerHTML = ""; this.world = world; this.wins = []; this.opts = opts; this.active = 0; this.pend = null;
    for (let i = VIEWS.length - 1; i >= 0; i--) if (!VIEWS[i].cv.isConnected) VIEWS.splice(i, 1);
    opts.forEach((o, i) => {
      const box = el("div", "win"); box.append(el("div", "chrome", `<i></i><i></i><i></i><span></span>`)); const scr = el("div", "scr"); box.append(scr); this.host.append(box); box.style.width = "100%";
      const w = new Win(world, { ...o }), v = new View(scr, { compose: () => { box.querySelector(".chrome span").textContent = "ph · " + w.sp().name + " · " + w.tab().name; return w.compose(); }, moving: n => w.busy(n), focused: () => this.active === i && (!this.live || document.activeElement === v.cv) });
      w.view = v; w.boxEl = box; this.wins.push(w); w.want = o.cols || 0;
      v.cv.setAttribute("role", "img"); v.cv.setAttribute("aria-label", "A mock of a phactory window. The keys are listed on the page.");
      if (this.live) this.wire(v, w, i);
    });
    this.size(); this.focus(0);
  }
  size() { for (const w of this.wins) { const v = w.view; w.boxEl.style.width = "100%"; v.fs = 12.2; let c = v.fitCols(); if (w.want) { if (w.want > c) { v.fs *= c / w.want; } c = w.want; } else if (c < 118) { v.fs *= Math.max(.8, c / 118); c = v.fitCols(); } w.cols = Math.min(c, 180); w.w = null; v.measure(); w.boxEl.style.width = Math.ceil(w.cols * v.cw) + "px"; v.draw(performance.now()); } }
  focus(i) { this.active = i; this.wins.forEach((w, j) => { w.focused = i === j; w.boxEl.classList.toggle("dimmed", this.wins.length > 1 && i !== j); }); this.dirty(); }
  dirty() { this.wins.forEach(w => w.view.dirty = true); }
  press(k, w) { w = w || this.wins[this.active]; const was = w.prefix && !w.prompt, what = w.key(k); if (what && (was || k.length > 1 || w.inside)) this.cap(was ? ["C-a", k] : [k], what, w); this.dirty(); return what; }
  cap(keys, what, w) { this.host.querySelectorAll(".keycap").forEach(e => e.remove()); const e = el("div", "keycap", keys.map(k => `<kbd>${esc(k)}</kbd>`).join("") + (what ? `<span>${esc(what)}</span>` : "")); this.host.append(e); e.addEventListener("animationend", () => e.remove()); }
  wire(v, w, i) {
    const cv = v.cv; cv.tabIndex = 0; cv.setAttribute("role", "application");
    const cell = e => { const r = cv.getBoundingClientRect(); return [Math.floor((e.clientX - r.left) / v.cw), Math.floor((e.clientY - r.top) / v.ch)]; };
    let down = null;
    cv.addEventListener("focus", () => this.focus(i)); cv.addEventListener("blur", () => this.dirty());
    cv.addEventListener("pointerdown", e => { down = v.grid && v.grid.hit(...cell(e)); cv.setPointerCapture(e.pointerId); });
    cv.addEventListener("pointermove", e => { const z = v.grid && v.grid.hit(...cell(e)); cv.style.cursor = down && down.tab ? (z && z.space ? "copy" : "grabbing") : z ? "pointer" : "default"; });
    cv.addEventListener("pointerup", e => { const z = v.grid && v.grid.hit(...cell(e)), d = down; down = null; if (!d || !z) return; if (d.tab && z.space && z.space !== this.world.spaceOf(d.tab) && !z.space.parked) w.moveTab(d.tab, z.space); else if (d.x === z.x && d.y === z.y) z.fn(); this.dirty(); });
    cv.addEventListener("keydown", e => {
      if (e.metaKey || e.key === "Tab" || ["Shift", "Control", "Alt", "Meta", "Dead"].includes(e.key)) return;
      const d = /^Digit(\d)$/.exec(e.code), k = e.altKey && d ? "M-" + d[1] : e.ctrlKey ? "C-" + e.key.toLowerCase() : e.key; e.preventDefault(); this.press(k, w);
    });
  }
}

/* ---------- the choices, used by the switches, the drawings and the answers ---------- */
const CHOICES = [
  { id: "rest", short: "sidebar", q: "How should the sidebar stand when you're not using it?", cols: 3, crop: [0, 0, 62, 26], opts: [
    ["open", "open", "Open, folds to a strip", "You see every name and message without pressing anything, and it costs 34 of your columns. <kbd>C-a b</kbd> folds it when you want the room.", { open: true }],
    ["strip", "strip", "Always a strip, opens over the panes", "You keep almost all of your width and still see each agent's mark. Names and messages are one key away.", { open: false }],
    ["hidden", "hidden", "Hidden until you ask", "Nothing takes room, and the tab bar has to tell you that another space needs you.", {}]] },
  { id: "content", short: "shows", q: "What should it show?", cols: 3, crop: [0, 0, 44, 36], opts: [
    ["both", "both", "Who's waiting, then the spaces", "The list you act on is at the top. When somebody new gets blocked it grows by 2 rows and the tree moves down.", {}],
    ["tree", "tree", "Only the spaces", "Rows stay in place, and you look for the amber marks yourself.", {}],
    ["queue", "waiting", "Only who's waiting", "It's the calmest one, and it's nearly empty when all is well. You move between spaces with keys or the tab bar.", {}]] },
  { id: "side", short: "side", q: "Left or right?", cols: 2, crop: null, w: 118, h: 26, opts: [
    ["left", "left", "Left", "The space's name, its tabs and the tree all start in the same corner. Your panes move right when it opens.", {}],
    ["right", "right", "Right", "The left edge of your panes stays where it is when it opens, but the list is far from the tab bar.", {}]] },
  { id: "tabs", short: "tab bar", q: "Does the tab bar stay?", cols: 2, crop: null, w: 118, h: 26, opts: [
    ["keep", "stays", "Stays, beside the sidebar", "The numbers for <kbd>M-1</kbd> to <kbd>M-9</kbd> are always in view, also when the sidebar is folded. The tabs of this space are shown twice while it's open.", {}],
    ["replace", "goes", "The sidebar replaces it", "You get a row back and see each tab once. With the sidebar folded you can't read any tab name.", {}]] },
  { id: "closed", short: "folded", q: "With the sidebar folded, how do you see the other spaces?", cols: 1, crop: [0, 0, 118, 5], w: 118, h: 26, force: { open: false }, opts: [
    ["chip", "this one", "This space on the left, the others only when they need you", "The bar is quiet on a normal day, and a name at the right end means that somebody there is waiting.", {}],
    ["all", "all names", "All spaces, always", "You can click any space from the bar. With 4 spaces the names take about 40 columns away from your tabs.", {}],
    ["count", "counts", "Only the counts in the bottom row", "The tab bar stays as it is today, without the name of the space you're in. The strip or <kbd>C-a w</kbd> tells you where somebody waits.", {}]] },
];
const DECS = [
  { id: "spaces", q: "Do we go ahead with spaces?", opts: [["yes", "Yes, as described here, with the sidebar, in phase 1"], ["side", "The sidebar first with one space, and spaces once we've lived with it"], ["no", "No spaces, one list of tabs is enough"]], rec: "yes", why: "We'd do them together, because without spaces the tree in the sidebar is a second tab bar." },
  ...CHOICES.map(c => ({ id: c.id, q: c.q, opts: c.opts.map(o => [o[0], o[2]]), rec: PICKS[c.id], drawn: true })),
  { id: "park", q: "What should parking a space do?", opts: [["stop", "Stop its programs, keep the layout, and resume the agents when it's opened again"], ["fold", "Only fold it away and leave everything running"], ["none", "No parking, spaces are open or closed"]], rec: "stop", why: "Leaving everything running is what you get by looking at another space. The price of stopping is that scrollback, editors and servers in it are gone, as after a reboot." },
  { id: "usage", q: "Do the plan and context numbers go in the sidebar?", opts: [["line", "Yes, and I'll add one line to my statusline script to pass them on"], ["later", "Leave room for them, but build the sidebar without them first"], ["no", "Not in the sidebar"]], rec: "later", why: "The numbers come from outside the daemon, and we don't want the sidebar to wait for them." },
];

/* ---------- the main mock ---------- */
const main = new Stage($("#mainstage"), true), SET = { ...PICKS }; let size = "day", two = false, vtick = null;
function openFor() { return SET.rest === "open"; }
function reset() { const world = WORLDS[size](); main.show(world, two ? [{ cfg: SET, rows: 28, open: openFor() }, { cfg: SET, rows: 24, open: false, space: (world.live()[1] || world.live()[0]).id }] : [{ cfg: SET, rows: 40, open: openFor() }]); }
function setCfg(k, v) { SET[k] = v; if (k === "rest") main.wins.forEach(w => { w.open = openFor(); w.leave(); }); main.wins.forEach(w => { if (w.inside) w.leave(); }); main.dirty(); controls(); }
const seg = (name, opts, cur, fn) => { const s = el("span", "seg", `<b>${name}</b>`); opts.forEach(([v, t]) => { const b = el("button", v === cur ? "on" : "", t); b.setAttribute("aria-pressed", v === cur); b.onclick = () => fn(v); s.append(b); }); return s; };
function controls() {
  const c = $("#ctl"); c.innerHTML = "";
  c.append(seg("panes", [["one", "3"], ["day", "13"], ["floor", "22"]], size, v => { size = v; reset(); controls(); }), ...CHOICES.map(x => seg(x.short, x.opts.map(o => [o[0], o[1]]), SET[x.id], v => setCfg(x.id, v))), seg("windows", [[false, "1"], [true, "2"]], two, v => { two = v; reset(); controls(); }));
}
function askSomething() {
  const w = main.wins[main.active], ps = Object.values(main.world.panes).filter(p => { const t = main.world.tabOf(p.id), s = t && main.world.spaceOf(t.id); return s && !s.parked && isAgent(p) && (p.st === "working" || p.st === "idle") && p !== w.pane(); });
  const far = ps.filter(p => main.world.spaceOf(main.world.tabOf(p.id).id) !== w.sp()), p = (far.length ? far : ps)[0]; if (!p) return w.say("everybody is waiting already"); p.until = 0; p.cmd = p.cmd || "git push origin " + p.branch; main.world.set(p, "blocked", "run " + p.cmd + "?"); main.dirty();
}
function keyButtons() {
  const k = $("#keys"), mk = (keys, t) => { const b = el("button", "", keys.map(x => `<kbd>${esc(x)}</kbd>`).join("") + t); b.onclick = () => { const i = main.active; keys.forEach(x => main.press(x)); main.wins[i].view.cv.focus({ preventScroll: true }); }; k.append(b); };
  const ev = el("button", "main", "Let an agent ask you something"); ev.onclick = askSomething; k.append(ev);
  [[["C-a", "N"], "next waiting"], [["C-a", "w"], "who's waiting"], [["C-a", "b"], "sidebar"], [["C-a", ")"], "next space"], [["C-a", "S"], "new space"], [["C-a", "T"], "throwaway"], [["C-a", "m"], "move tab"], [["C-a", "x"], "close"], [["C-a", "s"], "split"], [["C-a", "z"], "zoom"], [["j"], "down"], [["k"], "up"], [["Enter"], "go, yes"], [["p"], "park"], [["Escape"], "back"]].forEach(a => mk(...a));
  const r = el("button", "", "Start over"); r.id = "reset"; r.onclick = reset; k.append(r);
}

/* ---------- the scenarios ---------- */
const sc = new Stage($("#scenestage"), false); let cur = null, at = 0;
function openScene(i) { cur = SCENES[i]; at = 0; $("#scenepick").querySelectorAll("button").forEach((b, j) => { b.classList.toggle("on", i === j); b.setAttribute("aria-pressed", i === j); }); $("#steps").innerHTML = cur.steps.map(s => `<li tabindex="0">${s[0]}</li>`).join(""); $("#steps").querySelectorAll("li").forEach((li, j) => { li.onclick = () => goStep(j); li.onkeydown = e => { if (e.key === "Enter") goStep(j); }; }); build(); mark(); }
function build() { const w = cur.world(); sc.show(w, cur.two ? [{ rows: 27 }, { rows: 22 }] : [{ rows: 36, cols: cur.cols }]); if (cur.start) cur.start(sc.wins[0], w, sc.wins[1]); }
function doStep(i, quiet) { const [, keys, pre, n, post] = cur.steps[i], w = sc.wins[(n || 1) - 1], wd = sc.world; sc.host.querySelectorAll(".keycap").forEach(e => e.remove()); if (sc.wins.length > 1) sc.focus((n || 1) - 1); if (pre) pre(w, wd); if (keys) keys.forEach(k => w.key(k)); if (post) post(w, wd); if (keys && !quiet) sc.cap(keys, "", w); sc.dirty(); }
function goStep(i) { if (i < at) { build(); at = 0; } while (at < i) { at++; doStep(at, at < i); } mark(); }
function mark() { $("#steps").querySelectorAll("li").forEach((li, j) => { li.classList.toggle("cur", j === at); }); $("#prev").disabled = at === 0; $("#next").disabled = at === cur.steps.length - 1; $("#stepn").textContent = (at + 1) + " of " + cur.steps.length; }

/* ---------- the drawn choices ---------- */
const SMALL = [];
function choices() {
  for (const c of CHOICES) {
    const g = el("div", "vgroup", `<h3>${c.q}</h3>`), set = el("div", "vset"); set.style.gridTemplateColumns = `repeat(${c.cols}, minmax(0,1fr))`; g.append(set); $("#vgroups").append(g);
    for (const [v, , name, text, o] of c.opts) {
      const card = el("div", "v"); card.dataset.d = c.id; card.dataset.v = v; const s = el("div", "vs"); card.append(s, el("h4", "", name + (PICKS[c.id] === v ? ' <span class="rec">we\'d pick this</span>' : "")), el("p", "", text)); const a = el("div", "acts"); const t = el("button", "", "Try it"), p = el("button", "", "Pick it"); a.append(t, p); card.append(a); set.append(card);
      const cols = c.w || 122, w = new Win(WORLDS.day(), { cfg: { ...PICKS, [c.id]: v }, cols, rows: c.h || (c.crop ? c.crop[3] : 30), ...(c.force || {}), ...o });
      if (c.id === "tabs") w.open = true;
      const crop = c.crop || [0, 0, cols, c.h], vw = new View(s, { compose: () => w.compose(), crop, still: true }); SMALL.push(() => { vw.fs = 12; vw.measure(); vw.fs = Math.min(12, 12 * s.clientWidth / (crop[2] * vw.cw) * .995); vw.draw(performance.now()); });
      t.onclick = () => { setCfg(c.id, v); if (c.id === "closed" && SET.rest === "open") main.wins.forEach(x => x.open = false); $("#mock").scrollIntoView(); }; p.onclick = () => { A[c.id] = A[c.id] === v ? "" : v; save(); };
    }
  }
}

/* ---------- answers ---------- */
let A = {}; try { A = JSON.parse(store.get("answers", "{}")); } catch (e) { A = {}; }
function decisions() {
  $("#decs").innerHTML = DECS.map((d, i) => `<div class="dec"><h3>${i + 1}. ${d.q}</h3>${d.why ? `<div class="muted" style="font-size:14px">${d.why}</div>` : ""}<div class="opts">${d.opts.map(([v, t]) => `<label><input type="radio" name="d-${d.id}" value="${v}"><span>${t}${v === d.rec ? ' <span class="rec">we\'d pick this</span>' : ""}</span></label>`).join("")}</div><textarea data-c="${d.id}" aria-label="Comment on question ${i + 1}" placeholder="Comment (optional)"></textarea></div>`).join("");
  document.querySelectorAll("#decs input").forEach(r => r.onchange = () => { A[r.name.slice(2)] = r.value; save(); });
  document.querySelectorAll("textarea[data-c]").forEach(t => t.oninput = () => { A["c:" + t.dataset.c] = t.value; save(); });
}
function save() { store.set("answers", JSON.stringify(A)); showAnswers(); }
const flat = s => (s || "").trim().replace(/\s*\n\s*/g, " ");
function answersText() {
  const L = ["# phactory spaces and sidebar: my answers", ""];
  DECS.forEach((d, i) => { const o = d.opts.find(x => x[0] === A[d.id]); L.push(`${i + 1}. ${d.q}`, "   " + (o ? o[1] + (o[0] === d.rec ? " (as recommended)" : " (recommended was: " + d.opts.find(x => x[0] === d.rec)[1] + ")") : "OPEN")); const c = flat(A["c:" + d.id]); if (c) L.push("   Comment: " + c); });
  L.push("", "Anything else: " + (flat(A["c:other"]) || "nothing")); return L.join("\n");
}
function showAnswers() {
  document.querySelectorAll("#decs input").forEach(r => r.checked = A[r.name.slice(2)] === r.value); document.querySelectorAll("textarea[data-c]").forEach(t => { const v = A["c:" + t.dataset.c] || ""; if (t.value !== v) t.value = v; });
  document.querySelectorAll(".v").forEach(c => c.classList.toggle("on", A[c.dataset.d] === c.dataset.v)); $("#out").textContent = answersText(); $("#cnt").textContent = DECS.filter(d => A[d.id]).length + " of " + DECS.length + " answered";
}
function toast(t) { const e = $("#toast"); e.textContent = t; e.classList.add("on"); setTimeout(() => e.classList.remove("on"), 1800); }

/* ---------- start ---------- */
(function boot() {
  const look = (k, v) => { LOOK[k] = k === "glow" ? +v : v === "1"; store.set(k, v); document.querySelectorAll(`[data-look="${k}"] button`).forEach(b => b.classList.toggle("on", b.dataset.v === v)); VIEWS.forEach(x => x.dirty = true); };
  for (const k of ["glow", "motion"]) { look(k, store.get(k, "1")); document.querySelectorAll(`[data-look="${k}"] button`).forEach(b => b.onclick = () => look(k, b.dataset.v)); }
  const themes = ["auto", "light", "dark"]; let th = store.get("theme", "auto"); const theme = () => { document.documentElement.dataset.theme = th; $("#themebtn").textContent = "◐ theme: " + th; }; $("#themebtn").onclick = () => { th = themes[(themes.indexOf(th) + 1) % 3]; store.set("theme", th); theme(); }; theme();
  controls(); reset(); keyButtons(); choices(); decisions(); showAnswers();
  SCENES.forEach((s, i) => { const b = el("button", "", s.name); b.onclick = () => openScene(i); $("#scenepick").append(b); }); openScene(0);
  $("#prev").onclick = () => goStep(at - 1); $("#next").onclick = () => goStep(at + 1);
  const fit = () => { main.size(); sc.size(); SMALL.forEach(f => f()); }; let rt; addEventListener("resize", () => { clearTimeout(rt); rt = setTimeout(fit, 120); }); fit();
  setInterval(() => { tick(main.world, main.wins); }, 500);
  $("#copy").onclick = () => { const t = answersText(), ok = () => toast("Copied. Paste it into the Claude session."), old = () => { const a = el("textarea"); a.value = t; document.body.append(a); a.select(); let done = false; try { done = document.execCommand("copy"); } catch (e) { } a.remove(); if (done) ok(); else toast("The browser didn't let us copy. The text is under the button."); }; if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(t).then(ok, old); else old(); };
  $("#clear").onclick = () => { if (confirm("Clear every answer and comment on this page?")) { A = {}; save(); } };
  const links = [...document.querySelectorAll("#toc a")], io = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) links.forEach(a => a.classList.toggle("on", a.hash === "#" + e.target.id)); }), { rootMargin: "-40% 0px -55% 0px" }); links.forEach(a => io.observe($(a.hash)));
  requestAnimationFrame(loop);
})();

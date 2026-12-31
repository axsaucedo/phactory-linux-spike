/* ======================================================================
   The page: the stages, the switches, the drawings, the scores, the answers.
   ====================================================================== */
const $ = s => document.querySelector(s), el = (tag, cls, html) => { const e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; return e; };
const store = { get: (k, d) => { try { return localStorage.getItem("phactory-sidebar-" + k) ?? d; } catch (e) { return d; } }, set: (k, v) => { try { localStorage.setItem("phactory-sidebar-" + k, v); } catch (e) { } } };
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c])), plain = s => el("i", "", s).textContent;
const WIN = { narrow: ["narrow", 120, 34], wide: ["wide", 200, 46] };

class Stage {
  constructor(host, live) { this.host = host; this.live = live; }
  show(world, o) {
    this.host.innerHTML = ""; this.world = world; for (let i = VIEWS.length - 1; i >= 0; i--) if (!VIEWS[i].cv.isConnected) VIEWS.splice(i, 1);
    const box = el("div", "win"); box.append(el("div", "chrome", "<i></i><i></i><i></i><span></span>")); const scr = el("div", "scr"); box.append(scr); this.host.append(box);
    const w = this.win = new Desk(world, o), v = this.view = new LookView(scr, { compose: () => { box.querySelector(".chrome span").textContent = "ph · " + w.tab().name; return w.compose(); }, moving: n => w.busy(n), focused: () => !this.live || document.activeElement === v.cv }); w.focused = true; this.box = box;
    v.cv.setAttribute("role", "img"); v.cv.setAttribute("aria-label", "A mock of a phactory window. The keys are listed on the page."); if (this.live) this.wire(v, w); this.size();
  }
  size() { const v = this.view, w = this.win; this.box.style.width = "100%"; v.fs = 12.6; const c = v.fitCols(); if (w.cols > c) v.fs *= c / w.cols; v.measure(); while (v.cw * w.cols > v.host.clientWidth) { v.fs -= .02; v.measure(); } this.box.style.width = Math.ceil(w.cols * v.cw) + "px"; v.draw(performance.now()); }
  dirty() { this.view.dirty = true; if (this.onpress) this.onpress(); }
  press(k) { const w = this.win, was = w.prefix && !w.prompt && !w.quick, what = w.key(k); if (what && (was || k.length > 1 || w.inside)) this.cap(was ? ["C-a", k] : [k], what); this.dirty(); }
  cap(keys, what) { this.host.querySelectorAll(".keycap").forEach(e => e.remove()); const e = el("div", "keycap", keys.map(k => `<kbd>${esc(k)}</kbd>`).join("") + (what ? `<span>${esc(what)}</span>` : "")); this.host.append(e); e.addEventListener("animationend", () => e.remove()); }
  wire(v, w) {
    const cv = v.cv; cv.tabIndex = 0; cv.setAttribute("role", "application"); const hit = e => { const r = cv.getBoundingClientRect(); return v.grid && v.grid.hit(Math.floor((e.clientX - r.left) / v.cw), Math.floor((e.clientY - r.top) / v.ch)); };
    cv.addEventListener("focus", () => this.dirty()); cv.addEventListener("blur", () => this.dirty());
    cv.addEventListener("pointermove", e => { cv.style.cursor = hit(e) ? "pointer" : "default"; }); cv.addEventListener("click", e => { const z = hit(e); if (z) z.fn(); this.dirty(); });
    cv.addEventListener("keydown", e => { if (e.metaKey || e.key === "Tab" && !w.quick || ["Shift", "Control", "Alt", "Meta", "Dead"].includes(e.key)) return; const d = /^Digit(\d)$/.exec(e.code), k = e.altKey && d ? "M-" + d[1] : e.ctrlKey ? "C-" + e.key.toLowerCase() : e.key; e.preventDefault(); this.press(k); });
  }
}

/* ---------- the main mock ---------- */
const main = new Stage($("#mainstage"), true), S = { opt: "E", size: "nine", win: "narrow", moment: "many" };
const seg = (name, opts, cur, fn) => { const s = el("span", "seg", `<b>${name}</b>`); opts.forEach(([v, t]) => { const b = el("button", v === cur ? "on" : "", t); b.dataset.v = v; b.setAttribute("aria-pressed", v === cur); b.onclick = () => fn(v); s.append(b); }); return s; };
function reset() { main.show(makeWorld(S.size, S.moment), { opt: S.opt, cols: WIN[S.win][1], rows: WIN[S.win][2] }); cost(); }
function set(o) { Object.assign(S, o); if (Object.keys(o).join() === "opt") { const w = main.win; w.leave(); w.opt = S.opt; w.open = true; w.quick = w.prompt = w.note = null; w.eases = {}; main.dirty(); } else reset(); controls(); }
function controls() {
  const b = $("#optbar"); b.innerHTML = ""; for (const k of ORDER) { const x = el("button", k === S.opt ? "on" : "", INFO[k].short); x.dataset.v = k; x.setAttribute("aria-pressed", k === S.opt); x.onclick = () => set({ opt: k }); b.append(x); }
  const c = $("#ctl"); c.innerHTML = ""; c.append(seg("running", Object.entries(SIZES).map(([k, v]) => [k, v[0]]), S.size, v => set({ size: v })), seg("window", Object.entries(WIN).map(([k, v]) => [k, v[0] + ", " + v[1] + " columns"]), S.win, v => set({ win: v })), seg("moment", Object.entries(MOMENTS).map(([k, v]) => [k, v[0]]), S.moment, v => set({ moment: v })));
  const i = INFO[S.opt]; $("#info").innerHTML = `<div><span class="${S.opt === "today" ? "now" : "new"}">${S.opt === "today" ? "exists today" : "proposed"}</span>${S.opt === "E" ? ' <span class="rec">what we\'d build</span>' : ""}<h3>${i.name}</h3><p>${i.line}</p><div class="costline" id="cost"></div></div><dl>${i.rows.map(([a, t]) => `<dt>${a}</dt><dd>${t}</dd>`).join("")}</dl>`; cost();
}
// text columns of the panes of the first tab, with a panel of `sw` columns
const widths = (cols, sw) => { const w = makeWorld("nine", "quiet"), t = w.tabs[w.spaces[0].tabs[0]], r = rects(t.root, 0, 1, cols - sw, 30, {}), l = leaves(t.root); return [r[l[0]].w - 2, r[l[1]].w - 2]; };
function cost() {
  const e = $("#cost"); if (!e) return; const w = main.win, P = PANEL[S.opt], W = w.cols; if (!P) { e.textContent = { today: "Takes 1 row for the tabs and 1 at the bottom.", F: "Takes no columns, but the card covers up to 48 columns and 9 rows of your right pane." }[S.opt] || "Takes no columns and no rows on top of today's."; return; }
  if (!w.open) { e.textContent = "Closed it takes nothing."; return; } const t = w.tab(), a = rects(t.root, 0, 0, W, 30, {})[t.focus].w - 2, b = rects(t.root, 0, 0, W - P.w, 30, {})[t.focus].w - 2; e.textContent = `Takes ${P.w} of ${W} columns${S.opt === "B" ? " and gives 1 row back" : ""}. The pane you're in goes from ${a} to ${b} columns.`;
}
function askSomething() { const ps = main.world.panesOf(main.win.sp()).filter(p => isAgent(p) && !p.temp && (p.st === "working" || p.st === "idle") && p !== main.win.pane()), far = ps.filter(p => main.world.tabOf(p.id) !== main.win.tab()), p = (far.length ? far : ps)[0]; if (!p) { main.win.say("everybody waits already"); return main.dirty(); } p.until = 0; p.cmd = "git push origin " + p.branch; main.world.set(p, "blocked", p.prog === "claude" ? "approve Bash: " + p.cmd : ""); main.dirty(); }
function keyButtons() {
  const k = $("#keys"), ev = el("button", "main", "Let an agent ask you something"); ev.id = "ask"; ev.onclick = askSomething; k.append(ev);
  [[["C-a", "N"], "next waiting"], [["C-a", "w"], "the list, or into the sidebar"], [["C-a", "b"], "sidebar"], [["C-t"], "quick prompt"], [["C-a", "n"], "next tab"], [["C-a", "s"], "split"], [["C-a", "z"], "zoom"], [["C-a", "x"], "close"], [["ArrowDown"], "down"], [["ArrowUp"], "up"], [["Enter"], "go, yes"], [["Escape"], "back"]].forEach(([keys, t]) => { const b = el("button", "", keys.map(x => `<kbd>${esc(x.replace("Arrow", ""))}</kbd>`).join("") + t); b.onclick = () => { keys.forEach(x => main.press(x)); main.view.cv.focus({ preventScroll: true }); }; k.append(b); });
  const r = el("button", "", "Start over"); r.id = "reset"; r.onclick = reset; k.append(r);
}

/* ---------- all of them at once ---------- */
let SHEET = [], shWin = "narrow", shKey = "rest";
function sheet() {
  const c = $("#sheetctl"); c.innerHTML = ""; c.append(seg("window", [["narrow", "narrow"], ["wide", "wide"]], shWin, v => { shWin = v; sheet(); }), seg("drawn", [["rest", "at rest"], ["key", "after C-a w"]], shKey, v => { shKey = v; sheet(); }));
  const g = $("#sheet"); g.innerHTML = ""; SHEET = []; for (let i = VIEWS.length - 1; i >= 0; i--) if (!VIEWS[i].cv.isConnected) VIEWS.splice(i, 1);
  g.append(el("div", "h", ""), ...Object.values(SIZES).map(s => el("div", "h", s[0])));
  for (const o of ORDER) { g.append(el("div", "l", INFO[o].short)); for (const s in SIZES) { const b = el("button", "thumb"); b.setAttribute("aria-label", "Open " + INFO[o].short + " with " + SIZES[s][0] + " in the mock"); g.append(b); const w = new Desk(makeWorld(s, "many"), { opt: o, cols: WIN[shWin][1], rows: WIN[shWin][2], still: true }); if (shKey === "key" && o !== "today") w.enter(); const v = new LookView(b, { compose: () => w.compose(), still: true, minDpr: 2 }); SHEET.push(() => { v.fs = 12; v.measure(); v.fs = 12 * b.clientWidth / (w.cols * v.cw) * .998; v.draw(performance.now()); }); b.onclick = () => { set({ opt: o, size: s, win: shWin, moment: "many" }); $("#try").scrollIntoView(); }; } }
  SHEET.forEach(f => f());
}

/* ---------- the quick prompt ---------- */
const sc = new Stage($("#popstage"), false); let at = 0;
function build() { sc.show(makeWorld("nine", "normal"), { opt: "E", cols: 132, rows: 34 }); sc.win.goTab(sc.win.sp().tabs[5]); sc.dirty(); }
function doStep(i, quiet) { const [, keys, pre] = STEPS[i]; sc.host.querySelectorAll(".keycap").forEach(e => e.remove()); if (pre) pre(sc.win); if (keys) { keys.forEach(k => sc.win.key(k)); if (!quiet) sc.cap(keys, ""); } sc.dirty(); }
function goStep(i) { if (i < at) { build(); at = 0; } while (at < i) { at++; doStep(at, at < i); } $("#steps").querySelectorAll("li").forEach((li, j) => li.classList.toggle("cur", j === at)); $("#prev").disabled = !at; $("#next").disabled = at === STEPS.length - 1; $("#stepn").textContent = at + 1 + " of " + STEPS.length; }

/* ---------- widths and scores ---------- */
function tables() {
  $("#widths").innerHTML = `<tr><th>Window</th><th>Today, and with A, E or F</th><th>With B open</th><th>With C or D open</th></tr>` + Object.values(WIN).map(([n, c]) => `<tr><td>${n}, ${c} columns</td>` + [0, PANEL.B.w, PANEL.C.w].map(s => `<td>${widths(c, s).join(" and ")}</td>`).join("") + "</tr>").join("");
  const sum = skip => ORDER.map((_, i) => NEEDS.reduce((a, n, j) => a + (j === skip ? 0 : n[1] * n[3][i]), 0)), T = sum(-1), max = NEEDS.reduce((a, n) => a + n[1] * 3, 0), best = T.indexOf(Math.max(...T));
  const dots = n => `<span class="dots" aria-label="${n} of 3">${"●".repeat(n)}<i>${"●".repeat(3 - n)}</i></span>`, cls = i => i === best ? ' class="best"' : "";
  $("#score").innerHTML = `<tr><th></th><th>weight</th>${ORDER.map((o, i) => `<th${cls(i)}>${o === "today" ? "today" : o}</th>`).join("")}</tr>` + NEEDS.map(([id, w, t, s]) => `<tr${["room", "still", "small"].includes(id) ? ' class="cost"' : ""}><td>${t}</td><td>×${w}</td>${s.map((n, i) => `<td${cls(i)}>${dots(n)}</td>`).join("")}</tr>`).join("") + `<tr class="sum"><td>Out of ${max}</td><td></td>${T.map((n, i) => `<td${cls(i)}>${n}</td>`).join("")}</tr>`;
  window.SCORES = { T, best: ORDER[best], alwaysFirst: NEEDS.every((_, j) => { const s = sum(j); return s[best] === Math.max(...s); }), flat: ORDER.map((_, i) => NEEDS.reduce((a, n) => a + n[3][i], 0)) };
}

/* ---------- answers ---------- */
let A = {}; try { A = JSON.parse(store.get("answers", "{}")); } catch (e) { A = {}; }
function decisions() {
  $("#decs").innerHTML = DECS.map((d, i) => `<div class="dec"><h3>${i + 1}. ${d.q}</h3><div class="muted" style="font-size:14px">${d.why}</div><div class="opts">${d.opts.map(([v, t]) => `<label><input type="radio" name="d-${d.id}" value="${v}"><span>${t}${v === d.rec ? ' <span class="rec">we\'d pick this</span>' : ""}</span></label>`).join("")}</div><textarea data-c="${d.id}" aria-label="Comment on question ${i + 1}" placeholder="Comment (optional)"></textarea></div>`).join("");
  document.querySelectorAll("#decs input").forEach(r => r.onchange = () => { A[r.name.slice(2)] = r.value; save(); }); document.querySelectorAll("textarea[data-c]").forEach(t => t.oninput = () => { A["c:" + t.dataset.c] = t.value; save(); });
}
function save() { store.set("answers", JSON.stringify(A)); showAnswers(); }
const flat = s => (s || "").trim().replace(/\s*\n\s*/g, " ");
function answersText() {
  const L = ["# phactory, does a sidebar earn its place: my answers", ""];
  DECS.forEach((d, i) => { const o = d.opts.find(x => x[0] === A[d.id]), rec = d.opts.find(x => x[0] === d.rec); L.push(`${i + 1}. ${plain(d.q)}`, "   " + (o ? plain(o[1]) + (o === rec ? " (as recommended)" : " (recommended was: " + plain(rec[1]) + ")") : "OPEN")); const c = flat(A["c:" + d.id]); if (c) L.push("   Comment: " + c); });
  L.push("", "Anything else: " + (flat(A["c:other"]) || "nothing")); return L.join("\n");
}
function showAnswers() {
  document.querySelectorAll("#decs input").forEach(r => r.checked = A[r.name.slice(2)] === r.value); document.querySelectorAll("textarea[data-c]").forEach(t => { const v = A["c:" + t.dataset.c] || ""; if (t.value !== v) t.value = v; });
  $("#out").textContent = answersText(); $("#cnt").textContent = DECS.filter(d => A[d.id]).length + " of " + DECS.length + " answered";
}
function toast(t) { const e = $("#toast"); e.textContent = t; e.classList.add("on"); setTimeout(() => e.classList.remove("on"), 1800); }

/* ---------- start ---------- */
(function boot() {
  const look = (k, v) => { LOOK[k] = k === "glow" ? +v : v === "1"; store.set(k, v); document.querySelectorAll(`[data-look="${k}"] button`).forEach(b => b.classList.toggle("on", b.dataset.v === v)); VIEWS.forEach(x => x.dirty = true); };
  for (const k of ["glow", "motion"]) { look(k, store.get(k, "1")); document.querySelectorAll(`[data-look="${k}"] button`).forEach(b => b.onclick = () => look(k, b.dataset.v)); }
  const themes = ["auto", "light", "dark"]; let th = store.get("theme", "auto"); const theme = () => { document.documentElement.dataset.theme = th; $("#themebtn").textContent = "◐ theme: " + th; }; $("#themebtn").onclick = () => { th = themes[(themes.indexOf(th) + 1) % 3]; store.set("theme", th); theme(); }; theme();
  reset(); controls(); keyButtons(); main.onpress = cost; tables(); sheet(); decisions(); showAnswers();
  $("#steps").innerHTML = STEPS.map(s => `<li tabindex="0">${s[0]}</li>`).join(""); $("#steps").querySelectorAll("li").forEach((li, j) => { li.onclick = () => goStep(j); li.onkeydown = e => { if (e.key === "Enter") goStep(j); }; }); build(); goStep(0); $("#prev").onclick = () => goStep(at - 1); $("#next").onclick = () => goStep(at + 1);
  document.querySelectorAll("[data-go]").forEach(a => a.onclick = () => set(JSON.parse(a.dataset.go)));
  let rt; addEventListener("resize", () => { clearTimeout(rt); rt = setTimeout(() => { main.size(); sc.size(); SHEET.forEach(f => f()); }, 120); });
  setInterval(() => { for (const s of [main, sc]) { const n = Object.values(s.world.panes).filter(p => p.until && clock() > p.until).length; if (n) { tick(s.world, [s.win]); s.dirty(); } } }, 500);
  $("#copy").onclick = () => { const t = answersText(), ok = () => toast("Copied. Paste it into the Claude session."), old = () => { const a = el("textarea"); a.value = t; document.body.append(a); a.select(); let done = false; try { done = document.execCommand("copy"); } catch (e) { } a.remove(); if (done) ok(); else toast("The browser didn't let us copy. The text is under the button."); }; if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(t).then(ok, old); else old(); };
  $("#clear").onclick = () => { if (confirm("Clear every answer and comment on this page?")) { A = {}; save(); } };
  const links = [...document.querySelectorAll("#toc a")], io = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) links.forEach(a => a.classList.toggle("on", a.hash === "#" + e.target.id)); }), { rootMargin: "-40% 0px -55% 0px" }); links.forEach(a => io.observe($(a.hash)));
  requestAnimationFrame(loop);
})();

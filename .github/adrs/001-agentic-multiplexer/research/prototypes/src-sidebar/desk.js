/* ======================================================================
   One window under one of the options. Keys, splits and the drawing of a
   pane come from the earlier page's Win. What is new here is the tab bar,
   the pane titles, the bottom row, the panels, the list and the popup.
   ====================================================================== */
const PANEL = { B: { w: 32, left: true }, C: { w: 36, left: false }, D: { w: 36, left: true } };
const PBG = "#131319", PSEL = "#1f2a36", HOT = "#2b2211", GOOD = "#12251b";
const HINTS = { old: [["C-a s", "split"], ["C-a i", "split below"], ["C-a c", "new tab"], ["C-a d", "detach"], ["C-h/j/k/l", "move"], ["M-1..9", "tab"], ["C-a x", "close"]], tail: [["C-t", "quick prompt"], ["C-a s", "split"], ["C-a i", "split below"], ["C-a c", "new tab"], ["C-a z", "zoom"], ["C-a d", "detach"]] };
function wrap(s, n, max) { const out = [""]; for (const w of s.split(" ")) { const l = out[out.length - 1]; if (!l) out[out.length - 1] = w; else if (l.length + 1 + w.length <= n) out[out.length - 1] += " " + w; else out.push(w); } if (out.length > max) { out.length = max; out[max - 1] = out[max - 1].slice(0, n - 1) + "…"; } return out; }

class Desk extends Win {
  constructor(world, o) { super(world, { cfg: PICKS, find: "", quick: null, eases: {}, ...o }); }
  // a number on its way to `to`; the first call is there at once
  ease(k, to, now, ms = 170) {
    let e = this.eases[k]; if (!e || calm() || this.still) { this.eases[k] = { from: to, to, at: -1e9, ms }; return to; }
    const v = t => { const u = Math.min(1, (t - e.at) / e.ms); return e.from + (e.to - e.from) * (1 - Math.pow(1 - u, 3)); };
    if (e.to !== to) e = this.eases[k] = { from: v(now), to, at: now, ms }; return v(now);
  }
  busy(now) { return Object.values(this.eases).some(e => now - e.at < e.ms + 40) || super.busy(now); }
  sleeve() { return this.opt === "A" || this.opt === "E"; } // the options with a list on a key
  others() { return this.world.waiting().filter(p => p.id !== this.pane().id); }
  leave() { super.leave(); this.find = ""; }
  answer(p) { super.answer(p); p.now = p.cmd ? "Running " + p.cmd : "Going on"; p.msg = ""; }
  meter(g, x, y, w, pc) { const n = Math.round(w * pc / 100); g.put(x, y, "━".repeat(n), { fg: C.dim }); g.put(x + n, y, "━".repeat(w - n), { fg: "#2c2c34" }); }

  /* ---------- keys ---------- */
  next() {
    if (this.opt === "today") return super.next();
    const w = this.world.waiting(), i = w.findIndex(p => p.id === this.pane().id); if (!w.length || w.length === 1 && i === 0) return this.say("nobody else is waiting on you"); this.go(w[(i + 1) % w.length].id);
  }
  enter() {
    const none = { today: "there is no list today", F: "nobody is waiting on you" }[this.opt]; if (none && !(this.opt === "F" && this.others().length)) return this.say(none);
    if (PANEL[this.opt]) this.open = true; this.inside = true; this.find = ""; const l = this.list().filter(r => r.key), cur = this.others()[0]; this.sel = (l.find(r => cur && (r.pane === cur.id || r.tab === this.world.tabOf(cur.id).id)) || l[0] || {}).key;
  }
  toggle() { if (!PANEL[this.opt]) return this.say("this option has no sidebar"); this.open = !this.open; this.leave(); }
  key(k) {
    if (this.quick) return this.quickKey(k);
    if (k === "C-t" && !this.prompt && this.opt !== "today") { this.leave(); this.quick = { text: "", here: false }; return "quick prompt"; }
    return super.key(k);
  }
  prefixKey(k) {
    if (k === "K") { this.prefix = false; const p = this.pane(); if (!p.temp) { this.say("this one is kept already"); return "keep"; } this.askKeep(p); return "keep it"; }
    if ("()STm".includes(k)) { this.prefix = false; return null; }
    return super.prefixKey(k);
  }
  askKeep(p) { this.prompt = { kind: "name", title: "keep it as", text: "", rename: { set name(v) { const t = p.home; p.dir = v; p.temp = false; if (t && t.name[0] === "~") t.name = v; } } }; }
  closePane() { const p = this.pane(); if (p.temp) { const s = p.here ? "wiped: the conversation. The folder is your project's, so it stays" : "wiped: the conversation and its empty folder"; super.closePane(); this.say(s); } else super.closePane(); }
  insideKey(k) {
    const rows = this.list().filter(r => r.key), i = Math.max(0, rows.findIndex(r => r.key === this.sel)), r = rows[i], typing = this.sleeve(), to = j => { this.sel = (rows[Math.max(0, Math.min(rows.length - 1, j))] || {}).key; };
    if (k === "ArrowDown" || k === "C-j" || !typing && k === "j") { to(i + 1); return "down"; }
    if (k === "ArrowUp" || k === "C-k" || !typing && k === "k") { to(i - 1); return "up"; }
    if (k === "Escape" || !typing && k === "q") { this.leave(); return "back to the pane"; }
    if (k === "Enter") { if (!r) return null; if (r.pane) this.go(r.pane); else this.goTab(r.tab); return "go"; }
    if (typing && (k === "Backspace" || k.length === 1)) { this.find = k === "Backspace" ? this.find.slice(0, -1) : this.find + k; this.sel = (this.list().find(x => x.key) || {}).key; return ""; }
    return null;
  }
  quickKey(k) {
    const q = this.quick, at = { Enter: "right", "C-x": "below", "C-t": "tab" }[k];
    if (k === "Escape") { this.quick = null; return "never mind"; }
    if (k === "Tab" || k === "C-p") { q.here = !q.here; return "where it works"; }
    if (k === "Backspace") { q.text = q.text.slice(0, -1); return ""; }
    if (at) { if (!q.text.trim()) return null; this.run(q, at); return { right: "run it to the right", below: "run it below", tab: "run it in a new tab" }[at]; }
    if (k.length === 1) { q.text = (q.text + k).slice(0, 220); return ""; } return null;
  }
  run(q, at) {
    const w = this.world, dir = q.here ? this.pane().dir : "scratch"; if (at === "tab") this.newTab(); else this.split(at === "right" ? "h" : "v");
    const p = this.pane(), t = this.tab(); Object.assign(p, { key: "regex", prog: "claude", dir, temp: true, here: q.here, ask: q.text.trim(), acts: [], ctx: 2, branch: q.here ? "main" : "wiped when you close it", now: "Thinking", msg: "", until: clock() + 9 }); if (at === "tab") { t.name = "~" + dir; p.home = t; } w.set(p, "working"); this.quick = null;
  }

  /* ---------- the rows of a panel or list, for drawing and for the keys ---------- */
  list() {
    const w = this.world, all = this.sp().tabs.flatMap(t => leaves(w.tabs[t].root)).map(p => w.panes[p]), row = p => ({ key: "p:" + p.id, pane: p.id }), wait = w.waiting(), old = (a, b) => a.at - b.at;
    if (this.opt === "B") return this.sp().tabs.map(t => ({ key: "t:" + t, tab: t }));
    if (this.opt === "D") return this.tree();
    if (this.opt === "F") return wait.filter(p => p.id !== this.pane().id).slice(0, 3).map(row);
    const f = this.find.toLowerCase(), hit = p => !f || [p.dir, p.prog, p.branch, words(p), topic(p), w.tabOf(p.id).name].join(" ").toLowerCase().includes(f), busy = all.filter(p => p.st === "working").sort(old), rest = all.filter(p => !wait.includes(p) && !busy.includes(p));
    return [["waiting on you", wait], ["working", busy], ["quiet", rest]].flatMap(([t, ps]) => { ps = ps.filter(hit); return ps.length && !(this.opt === "C" && t === "quiet") ? [{ head: t, n: ps.length }, ...ps.map(row)] : []; });
  }
  tree() { const w = this.world; return this.sp().tabs.flatMap(t => { const ls = leaves(w.tabs[t].root); return [{ key: "t:" + t, tab: t }, ...(ls.length > 1 ? ls.map(p => ({ key: "p:" + p, pane: p })) : [])]; }); }

  /* ---------- drawing ---------- */
  compose() {
    const now = performance.now(), W = this.cols, H = this.rows, g = new Grid(W, H), o = this.opt, P = PANEL[o]; g.glows = []; g.bars = [];
    if (this.note && now - this.note.at > 4000) this.note = null;
    const sw = P ? Math.round(this.ease("side", this.open ? P.w : 0, now)) : 0, vert = o === "B" && this.open, top = vert ? 0 : 1, h = H - 1 - top, px = P && P.left ? sw : 0, pw = W - sw, t = this.tab();
    if (!vert) if (o === "today") this.tabBar(g, 0); else this.newBar(g);
    const rs = t.zoom ? { [t.zoom]: { x: px, y: top, w: pw, h } } : rects(t.root, px, top, pw, h, {});
    for (const id in rs) { this.lab = this.world.panes[id]; this.drawPane(g, this.lab, rs[id], id === t.focus); this.lab = null; }
    if (!this.inside && !this.quick && !this.prompt && rs[t.focus]) g.frames = [{ ...rs[t.focus], id: "" }];
    if (this.quick) g.cursor = null;
    if (sw > 4) { const x = P.left ? 0 : W - sw; g.fill(x, top, sw, h, PBG); g.zones = g.zones.filter(z => z.y < top || z.x < x || z.x >= x + sw); this[{ B: "tabsPanel", C: "queuePanel", D: "treePanel" }[o]](g, x, top, sw, h); }
    if (this.inside && this.sleeve()) this.overlay(g, now); else delete this.eases.rise;
    if (o === "F") this.card(g, now);
    this.statusLine(g);
    if (this.quick) this.quickPopup(g, now); else delete this.eases.pop;
    if (this.prompt) this.popup(g);
    return g;
  }

  /* No tab ever falls off: when the row is full, tabs shrink to their number and mark, the quiet ones first. */
  newBar(g) {
    const w = this.world, W = this.cols, act = this.sp().tabs.indexOf(this.tab().id); g.fill(0, 0, W, 1, C.bar);
    const T = this.sp().tabs.map((id, i) => {
      const t = w.tabs[id], ps = leaves(t.root).map(p => w.panes[p]).filter(isAgent), wait = ps.filter(p => RANK[p.st] >= 4 && !p.seen).sort((a, b) => RANK[b.st] - RANK[a.st] || a.at - b.at), busy = ps.filter(p => p.st === "working").length, st = wait[0] ? wait[0].st : busy ? "working" : "";
      const n = wait.length || busy, badge = st ? MARK[st] + (n > 1 ? n : "") : "", time = wait[0] ? " " + ago(clock() - wait[0].at) : ""; return { id, i, on: i === act, st, name: t.name + (t.zoom ? " Z" : ""), badge, time, wait: wait.length, dist: Math.abs(i - act), short: false };
    });
    const len = t => (t.short ? 3 + String(t.i + 1).length + [...t.badge].length - (t.badge ? 0 : 1) : 4 + String(t.i + 1).length + t.name.length + (t.badge ? 1 + [...t.badge].length + t.time.length : 0) - 1) + 1, sum = () => T.reduce((a, t) => a + len(t), 0);
    for (const t of [...T].filter(t => !t.on).sort((a, b) => !!a.wait - !!b.wait || !!a.st - !!b.st || b.dist - a.dist)) { if (sum() <= W) break; t.short = true; }
    let x = 0;
    for (const t of T) {
      const bg = t.on ? C.tab : t.wait ? (t.st === "done" ? GOOD : HOT) : C.bar, st = { bg, b: t.on }, x0 = x;
      x = g.put(x, 0, " " + (t.i + 1), { fg: t.on ? C.active : C.dim, ...st }); if (!t.short) x = g.put(x, 0, " " + t.name, { fg: t.wait && !t.on ? C[t.st] : t.on ? C.bright : C.text, ...st });
      if (t.badge) x = g.put(x, 0, (t.short ? "" : " ") + t.badge, { fg: C[t.st], ...st, g: t.st === "blocked" }); if (!t.short) x = g.put(x, 0, t.time, { fg: C[t.st], ...st, b: false }); x = g.put(x, 0, " ", st);
      if (t.on) g.glows.push({ x: x0, y: 0, w: x - x0, c: C.active, on: true }); else if (t.st === "blocked") g.glows.push({ x: x0, y: 0, w: x - x0, c: C.blocked });
      g.zone(x0, 0, x - x0, 1, () => this.goTab(t.id)); x++;
    }
  }

  // a pane says who it is and what it's about first, and the program and the time stand at the right end
  title(g, x, y, w, parts) {
    const p = this.lab; if (!p || this.opt === "today") return super.title(g, x, y, w, parts);
    const on = p.id === this.pane().id, a = isAgent(p), hot = RANK[p.st] >= 4, right = a ? p.prog + " " + ago(clock() - p.at) : p.prog, room = w > right.length + 30, say = words(p), about = hot ? say : topic(p) || say;
    super.title(g, x, y, room ? w - right.length - 3 : w, [...(a ? [[FACE[p.st] + " " + MARK[p.st] + " ", { fg: C[p.st], g: p.st === "blocked" }]] : []), ...(p.temp ? [["~", { fg: C.popup, b: true }]] : []), [p.dir, { fg: on ? C.bright : C.text, b: true }], [about ? " · " + about : "", { fg: hot ? C[p.st] : C.dim }]]);
    if (room) g.put(x + w - right.length - 4, y, " " + right + " ", { fg: C.dim, cut: true }, x + w - 2);
  }

  statusLine(g) {
    const W = this.cols, y = this.rows - 1, bg = C.bar, o = this.opt; g.fill(0, y, W, 1, bg); let x = 0, hints;
    const c = this.tally(this.world.panesOf(this.sp()).filter(p => !p.seen), ["blocked", "error", "done"]), rw = c.reduce((a, [s, n]) => a + s.length + String(n).length + 5, 0), P = PANEL[o];
    const q = this.others(), find = [["C-a N", "next waiting"], ...(this.sleeve() ? [["C-a w", "everyone"]] : P ? [["C-a w", "into the sidebar"], ["C-a b", this.open ? "close it" : "sidebar"]] : [])];
    if (this.quick) hints = [["enter", "right"], ["^x", "below"], ["^t", "new tab"], ["tab", "where it works"], ["esc", "back"]];
    else if (this.prompt) hints = this.prompt.kind === "name" ? [["type", "a name"], ["enter", "ok"], ["esc", "back"]] : [["j k", "pick"], ["enter", "ok"], ["esc", "back"]];
    else if (this.prefix) { x = g.put(x, y, " C-a ", { fg: "#0a0a0c", bg: C.active, b: true }); hints = [["N", "next waiting"], ...(o === "today" ? [] : [["w", this.sleeve() ? "everyone" : "into it"]]), ...(P ? [["b", "sidebar"]] : []), ["s", "split right"], ["i", "split below"], ["c", "new tab"], ["x", "close"], ["z", "zoom"], ["K", "keep"], ["d", "detach"]]; }
    else if (this.inside) hints = this.sleeve() ? [["type", "to find"], ["up down", "pick"], ["enter", "go there"], ["esc", "back"]] : [["j k", "pick"], ["enter", "go there"], ["esc", "back"]];
    else if (this.note) { g.fit(1, y, this.note.t, { fg: C.bright, bg }, W - rw - 1); hints = []; }
    else if (o === "today") hints = HINTS.old;
    else if (o === "E" && q.length) {
      // the row speaks for whoever waits longest, and the keys that matter now stand beside it
      const p = q[0], hot = p.st !== "done", b = hot ? HOT : GOOD, t = ago(clock() - p.at), keys = [["C-a N", "go"], ["C-a w", q.length > 1 ? "all " + q.length : "everyone"]], kl = keys.reduce((a, [k, d]) => a + k.length + d.length + 3, 0), max = Math.min(W - rw - kl - 1, 100);
      x = g.put(0, y, " " + MARK[p.st] + " ", { fg: C[p.st], bg: b, b: true, g: hot }); x = g.fit(x, y, p.dir, { fg: C.bright, bg: b, b: true }, max); x = g.fit(x, y, "  " + words(p), { fg: C[p.st], bg: b }, max - t.length - 3); x = g.put(x, y, "  " + t + " ", { fg: C.dim, bg: b }, max); g.zone(0, y, x, 1, () => this.go(p.id)); hints = [...keys, ...HINTS.tail];
    } else hints = [...find, ...HINTS.tail];
    for (const [k, d] of hints) { if (x + k.length + d.length + 3 > W - rw) break; x = g.put(x, y, " " + k, { fg: C.bright, bg }); x = g.put(x, y, " " + d + " ", { fg: C.dim, bg }); }
    x = W - rw; for (const [s, n] of c) x = g.put(x, y, " " + MARK[s] + " " + n + " " + s + " ", { fg: C[s], bg }); if (rw && this.sleeve()) g.zone(W - rw, y, rw, 1, () => this.enter());
  }

  /* ---------- the panels ---------- */
  pick(g, x, y, w, r, n = 1) { const on = this.inside && this.sel === r.key; if (on) for (let i = 0; i < n; i++) g.tint(x, y + i, w, PSEL); g.zone(x, y, w, n, () => r.pane ? this.go(r.pane) : this.goTab(r.tab)); return on; }
  mark(g, xr, y, p, keep) { const t = RANK[p.st] >= 4 ? " " + ago(clock() - p.at) : "", x = xr - 1 - t.length; g.put(x, y, MARK[p.st], { fg: C[p.st], g: p.st === "blocked", ...keep }); g.put(x + 1, y, t, { fg: C[p.st], ...keep }); return x; }

  tabsPanel(g, x, y, w, h) {
    const wd = this.world, k = { keep: true }, xr = x + w - 2, tabs = this.sp().tabs.map(id => { const t = wd.tabs[id], ps = leaves(t.root).map(p => wd.panes[p]), ag = ps.filter(isAgent).sort((a, b) => (b.seen ? 0 : RANK[b.st]) - (a.seen ? 0 : RANK[a.st]) || a.at - b.at), p = ag[0], hot = p && RANK[p.st] >= 4 && !p.seen, two = p && words(p) && p.st !== "idle" ? words(p) : ""; return { id, t, ps, p, hot, two }; });
    const n = tabs.length; let gap = 1, sub = 2; const need = () => 1 + n * (1 + gap) + (sub === 2 ? tabs.filter(t => t.two).length : tabs.filter(t => t.hot).length); if (need() > h) gap = 0; if (need() > h) sub = 1;
    let yy = y + 1;
    tabs.forEach(({ id, t, ps, p, hot, two }, i) => {
      if (yy >= y + h) return; const on = t === this.tab(), lines = two && (sub === 2 || hot) ? 2 : 1; if (on) for (let j = 0; j < lines; j++) g.tint(x, yy + j, w, C.tab); this.pick(g, x, yy, w, { key: "t:" + id, tab: id }, lines);
      if (on) g.bars.push({ x, y: yy, h: lines });
      g.put(x + 2, yy, String(i + 1), { fg: on ? C.active : C.faint, b: on, ...k }); let m = xr; if (hot) m = this.mark(g, xr, yy, p, k); else { const b = ps.filter(a => a.st === "working").length; if (b) { const s = MARK.working + (b > 1 ? b : ""); m = xr - [...s].length; g.put(m, yy, s, { fg: C.working, ...k }); } }
      g.fit(x + 5, yy, t.name + (t.zoom ? " Z" : ""), { fg: on ? C.bright : hot ? C[p.st] : C.text, b: on || hot, ...k }, m - 1); if (lines === 2) g.fit(x + 5, yy + 1, two, { fg: hot ? C[p.st] : C.dim, ...k }, xr); yy += lines + gap;
    });
  }

  queuePanel(g, x, y, w, h) {
    const wd = this.world, k = { keep: true }, x0 = x + 2, xr = x + w - 2, rows = this.list(), end = y + h - 1; let yy = y + 1, left = 0; const tall = r => r.head ? 1 : 1 + (words(wd.panes[r.pane]) ? wrap(words(wd.panes[r.pane]), w - 7, RANK[wd.panes[r.pane].st] >= 4 ? 2 : 1).length : 0), air = rows.reduce((a, r) => a + tall(r) + 1, 4) < h ? 1 : 0;
    if (!wd.waiting().length) { g.put(x0, yy, "waiting on you", { fg: C.faint, ...k }); g.put(x0, yy + 1, "nobody", { fg: C.dim, ...k }); yy += 3; }
    for (const r of rows) {
      if (r.head) { if (yy > y + 1 && r.head === "working" && !air) yy++; if (yy >= end - 1) { left = 1; break; } g.put(x0, yy, r.head, { fg: r.head === "working" ? C.dim : C.bright, b: true, ...k }); g.put(xr - String(r.n).length, yy, String(r.n), { fg: r.head === "working" ? C.dim : C.blocked, b: true, ...k }); yy += 1 + air; continue; }
      const p = wd.panes[r.pane], hot = RANK[p.st] >= 4, l = words(p) ? wrap(words(p), w - 7, hot ? 2 : 1) : [], n = 1 + l.length; if (yy + n > end) { left++; continue; }
      this.pick(g, x, yy, w, r, n); g.put(x0, yy, MARK[p.st], { fg: C[p.st], g: p.st === "blocked", ...k }); const t = ago(clock() - p.at); g.fit(x0 + 2, yy, p.dir, { fg: hot ? C.bright : C.text, b: hot, ...k }, xr - 5); g.put(xr - t.length, yy, t, { fg: C.dim, ...k }); l.forEach((s, i) => g.put(x0 + 2, yy + 1 + i, s, { fg: hot ? C[p.st] : C.dim, ...k }, xr)); yy += n + air;
    }
    if (left) g.put(x0, y + h - 1, "more below", { fg: C.faint, ...k });
    else if (yy + 1 < end) { const q = wd.panesOf(this.sp()).filter(p => isAgent(p) && p.st === "idle").length; if (q) g.put(x0, yy + 1, q + " idle", { fg: C.faint, ...k }); }
  }

  treePanel(g, x, y, w, h) {
    const wd = this.world, k = { keep: true }, x0 = x + 2, xr = x + w - 2, rows = this.list(), dh = h > 24 ? 8 : 0, room = h - dh - 1, cur = Math.max(0, rows.findIndex(r => this.inside ? r.key === this.sel : r.pane === this.pane().id || r.tab === this.tab().id)), from = Math.max(0, Math.min(rows.length - room, cur - (room >> 1)));
    rows.slice(from, from + room).forEach((r, i) => {
      const yy = y + 1 + i; if (r.tab) { const t = wd.tabs[r.tab], on = t === this.tab(), ls = leaves(t.root), p = wd.panes[ls[0]]; if (on) { g.tint(x, yy, w, C.tab); g.bars.push({ x, y: yy, h: 1 }); } this.pick(g, x, yy, w, r); g.put(x0, yy, String(this.sp().tabs.indexOf(r.tab) + 1), { fg: on ? C.active : C.faint, ...k }); g.fit(x0 + 3, yy, t.name, { fg: on ? C.bright : C.text, b: true, ...k }, xr - 5); if (ls.length === 1 && isAgent(p)) this.mark(g, xr, yy, p, k); return; }
      const p = wd.panes[r.pane]; this.pick(g, x, yy, w, r); const f = r.pane === this.pane().id; let m = xr; if (isAgent(p)) m = this.mark(g, xr, yy, p, k); const c = g.fit(x0 + 5, yy, p.dir, { fg: f ? C.active : C.dim, ...k }, m - 1); g.fit(c + 1, yy, p.prog, { fg: C.faint, ...k }, m - 1);
    });
    if (from + room < rows.length) g.put(x0 + 5, y + room, "+" + (rows.length - from - room + 1) + " more" + " ".repeat(30), { fg: C.faint, ...k }, xr + 1);
    if (!dh) return; const p = this.pane(), a = isAgent(p); let yy = y + h - dh + 1; g.put(x, yy - 1, "─".repeat(w), { fg: "#2a2a33", ...k }); g.fit(x0, yy, p.dir, { fg: C.bright, b: true, ...k }, xr - 8); g.put(xr - p.prog.length, yy, p.prog, { fg: C.dim, ...k }); yy += 1; if (!a) return;
    if (topic(p)) g.fit(x0, yy, topic(p), { fg: C.text, ...k }, xr); yy += 2; for (const [n, v] of [["state", p.st + ", " + ago(clock() - p.at)], ["branch", p.branch], ["context", ""]]) { g.put(x0, yy, n, { fg: C.faint, ...k }); if (n === "context") { this.meter(g, x0 + 9, yy, 14, p.ctx); g.put(x0 + 25, yy, p.ctx + "%", { fg: C.text, ...k }); } else g.fit(x0 + 9, yy, v, { fg: C.text, ...k }, xr); yy++; }
  }

  /* ---------- the list on a key: a popup in A, a drawer in E ---------- */
  overlay(g, now) {
    const W = this.cols, H = this.rows, A = this.opt === "A", rows = this.list(), wide = W >= 150;
    const w = A ? Math.min(118, W - 8) : W, ph = wide && !A ? 0 : 8, full = Math.min(Math.floor((H - 2) * (A ? .82 : .66)), Math.max(wide ? 16 : 8, rows.length + 3) + ph), h = Math.round(this.rise(now, full)), x = (W - w) >> 1, y = A ? Math.max(1, (H - full) >> 1) : H - 1 - h;
    if (!A) g.fade(0, 1, W, Math.max(0, y - 1)); else g.fade(0, 0, W, H - 1); g.cursor = null; g.frames = []; g.glows = g.glows.filter(() => !A); g.zone(0, 0, W, H - 1, () => this.leave()); g.fill(x, y, w, A ? full : h, C.pop); g.zone(x, y, w, full, () => { });
    if (A) g.box(x, y, w, full, { fg: C.popup, g: true, bg: C.pop }); else g.put(0, y, "─".repeat(W), { fg: C.popup, g: true, bg: C.pop });
    const k = { keep: true }, lw = ph ? w : Math.floor(w * .56), lh = full - 2 - ph - (A ? 1 : 0); let c = g.put(x + 2, y, " › ", { fg: C.popup, b: true, cut: true, bg: C.pop }); c = g.put(c, y, this.find, { fg: C.bright, b: true, cut: true, bg: C.pop }); g.cursor = [c, y]; g.put(c, y, " ", { cut: true, bg: C.pop }); if (!this.find) g.put(c + 1, y, " type to find ", { fg: C.dim, cut: true, bg: C.pop }); else g.put(c + 1, y, " ", { cut: true, bg: C.pop });
    const cur = Math.max(0, rows.findIndex(r => r.key === this.sel)), from = Math.max(0, Math.min(rows.length - lh, cur - (lh >> 1))); if (!rows.length) g.put(x + 4, y + 2, "nothing here has that in it", { fg: C.dim, ...k });
    rows.slice(from, from + lh).forEach((r, i) => {
      const yy = y + 1 + i, xr = x + lw - 2; if (yy >= H - 1) return; if (r.head) { g.put(x + 3, yy, r.head, { fg: C.faint, ...k }); return; }
      const p = this.world.panes[r.pane], hot = RANK[p.st] >= 4 && !p.seen, on = this.pick(g, x + 1, yy, lw - 2, r), t = isAgent(p) ? ago(clock() - p.at) : "", n = this.sp().tabs.indexOf(this.world.tabOf(p.id).id) + 1; if (on) g.put(x + 1, yy, "▌", { fg: C.popup, ...k });
      g.put(x + 3, yy, MARK[p.st], { fg: C[p.st], g: p.st === "blocked", ...k }); g.put(x + 5, yy, String(n), { fg: C.faint, ...k }); g.fit(x + 8, yy, (p.temp ? "~" : "") + p.dir, { fg: hot || on ? C.bright : C.text, b: hot, ...k }, x + 20); g.fit(x + 21, yy, p.prog, { fg: C.faint, ...k }, x + 28);
      let e = g.fit(x + 29, yy, hot ? words(p) : words(p) || topic(p), { fg: hot ? C[p.st] : C.dim, ...k }, xr - 5); if (words(p) && topic(p) && e + 12 < xr - 5) g.fit(e + 2, yy, topic(p), { fg: C.faint, ...k }, xr - 5); g.put(xr - t.length, yy, t, { fg: C.dim, ...k });
    });
    const r = rows.find(z => z.key === this.sel); if (!r) return; // when nothing is picked there is nothing to show. Else: the last rows of that pane, as they are on its screen
    const vx = ph ? x + 1 : x + lw, vy = ph ? y + full - ph - (A ? 1 : 0) : y + 1, vw = ph ? w - 2 : w - lw, vh = ph ? ph : full - 2; if (ph) g.put(x + 1, vy, "─".repeat(w - 2), { fg: "#33333d", ...k }); else for (let j = y + 1; j < Math.min(H - 1, y + full); j++) g.put(vx, j, "│", { fg: "#33333d", ...k });
    const tmp = new Grid(vw + 2, 60); super.drawPane(tmp, this.world.panes[r.pane], { x: 0, y: 0, w: vw + 2, h: 60 }, false); let last = 58; while (last > 0 && tmp.rows[last].slice(1, vw).every(c => !c || c.c === " ")) last--; const show = ph ? vh - 1 : vh;
    for (let j = 0; j < show; j++) { const s = tmp.rows[last - show + 1 + j]; if (!s || last - show + 1 + j < 1 || vy + 1 + j >= H - 1) continue; for (let i = 2; i < vw - 1; i++) if (s[i] && s[i].c !== " ") g.put(vx + i, vy + (ph ? 1 : 0) + j, s[i].c, { ...s[i], bg: C.pop }); }
    if (rows.length > from + lh) g.put(x + 3, y + lh + 1 - (ph ? 0 : 1), " " + (rows.length - from - lh) + " more below ", { fg: C.dim, bg: C.pop });
  }
  rise(now, to) { if (!this.eases.rise) this.eases.rise = { from: 2, to, at: this.still ? -1e9 : now, ms: 160 }; return this.ease("rise", to, now, 160); }

  /* F: a card that comes when somebody waits and leaves when nobody does */
  card(g, now) {
    const q = this.others(), l = q.slice(0, 3), n = l.length; if (!n) { this.eases.card = { from: 0, to: 0, at: -1e9, ms: 200 }; return; }
    const w = 48, more = q.length > 3 ? 1 : 0, h = n * 2 + 2 + more, x = this.cols - Math.round((w + 1) * this.ease("card", 1, now, 200)), y = 2, k = { keep: true }, hot = q[0].st !== "done", c = hot ? C.blocked : C.done, wd = this.world;
    g.fill(x, y, w, h, C.pop); g.box(x, y, w, h, { fg: c, g: true, bg: C.pop }); g.put(x + 2, y, " " + count(q.length, "agent") + (q.length === 1 ? " waits " : " wait "), { fg: c, b: true, cut: true, bg: C.pop }); g.put(x + w - 16, y, " C-a N goes ", { fg: C.dim, cut: true, bg: C.pop }, x + w - 2);
    if (g.cursor && g.cursor[0] >= x && g.cursor[1] >= y && g.cursor[1] < y + h) g.cursor = null;
    l.forEach((p, i) => { const yy = y + 1 + i * 2, r = { key: "p:" + p.id, pane: p.id }, t = ago(clock() - p.at); this.pick(g, x + 1, yy, w - 2, r, 2); g.put(x + 2, yy, MARK[p.st], { fg: C[p.st], g: p.st === "blocked", ...k }); g.put(x + 4, yy, p.dir, { fg: C.bright, b: true, ...k }); g.put(x + w - 2 - t.length, yy, t, { fg: C.dim, ...k }); g.fit(x + 4, yy + 1, words(p), { fg: C[p.st], ...k }, x + w - 2); });
    if (more) g.put(x + 4, y + h - 2, "and " + (q.length - 3) + " more", { fg: C.dim, ...k });
  }

  /* ---------- the quick prompt ---------- */
  quickPopup(g, now) {
    const q = this.quick, W = this.cols, H = this.rows, w = Math.min(80, W - 6), h = 16, x = (W - w) >> 1, y = Math.max(1, Math.round((H - h) * .4) + Math.round(this.eases.pop ? this.ease("pop", 0, now, 150) : (this.eases.pop = { from: this.still ? 0 : 3, to: 0, at: now, ms: 150 }).from)), k = { keep: true }, xr = x + w - 3;
    g.fade(0, 0, W, H - 1); g.frames = []; g.glows = []; g.zone(0, 0, W, H, () => { this.quick = null; }); g.fill(x, y, w, h, C.pop); g.box(x, y, w, h, { fg: C.popup, g: true, bg: C.pop }); g.zone(x, y, w, h, () => { }); g.put(x + 2, y, " quick prompt ", { fg: C.popup, b: true, cut: true, bg: C.pop });
    const L = wrap(q.text || "", w - 9, 4), typed = q.text.endsWith(" ") ? 1 : 0; g.put(x + 3, y + 2, "›", { fg: C.popup, b: true, ...k }); L.forEach((s, i) => g.put(x + 5, y + 2 + i, s, { fg: C.bright, ...k })); if (!q.text) g.put(x + 7, y + 2, "ask something, or say what to do", { fg: C.faint, ...k }); g.cursor = [Math.min(xr, x + 5 + L[L.length - 1].length + typed), y + 1 + L.length];
    g.put(x + 3, y + 7, "works in", { fg: C.faint, ...k }); const chip = (cx, s, on) => { const e = g.put(cx, y + 7, " " + s + " ", on ? { fg: C.bright, bg: "#3a2a4d", b: true } : { fg: C.dim, ...k }); g.zone(cx, y + 7, e - cx, 1, () => { q.here = s !== "an empty folder"; }); return e + 1; }; let cx = chip(x + 12, "an empty folder", !q.here); cx = chip(cx, this.pane().dir, q.here); g.put(xr - 11, y + 7, "tab switches", { fg: C.faint, ...k });
    const t = this.tab(), r = rects(t.root, 0, 1, W, H - 2, {})[t.focus], tw = Math.floor((w - 6) / 3);
    [["enter", "right", "Enter", (r.w - Math.round(r.w / 2)) - 2 + " columns"], ["^x", "below", "C-x", (r.h - Math.round(r.h / 2)) - 2 + " rows"], ["^t", "new tab", "C-t", W - 2 + " columns"]].forEach(([key, name, press, size], i) => {
      const bx = x + 3 + i * tw, by = y + 9; g.box(bx, by, 11, 5, { fg: C.dim, bg: C.pop }); const f = [[5, 1, 5, 3], [1, 2, 9, 2], [1, 1, 9, 3]][i]; g.fill(bx + f[0], by + f[1], f[2], f[3], "#6b4a8f"); if (i === 2) g.put(bx + 1, by, "▂▂", { fg: C.popup, ...k });
      g.put(bx + 13, by + 1, key, { fg: C.bright, b: true, ...k }); g.put(bx + 13, by + 2, name, { fg: C.text, ...k }); g.put(bx + 13, by + 3, size, { fg: C.faint, ...k }, bx + tw); g.zone(bx, by, tw - 1, 5, () => this.quickKey(press));
    });
  }
}

/* The thin lights along the tab bar, which the looks spike draws in a shader. The active one slides. */
class LookView extends View {
  draw(now) {
    super.draw(now); const g = this.grid, { ctx, cw, ch } = this; if (!g || !g.glows) return;
    for (const b of g.bars) { ctx.save(); ctx.fillStyle = C.active; if (LOOK.glow) { ctx.shadowColor = C.active; ctx.shadowBlur = 9 * (window.devicePixelRatio || 1); } ctx.fillRect(b.x * cw, b.y * ch, 3, b.h * ch); ctx.restore(); }
    for (const l of g.glows) {
      let x = l.x * cw, w = l.w * cw; if (l.on) { const m = this.slide; if (!m || calm() || this.opt.still) this.slide = { x, w, fx: x, fw: w, at: -1e9 }; else { const at = t => { const u = 1 - Math.pow(1 - Math.min(1, (t - m.at) / 190), 3); return [m.fx + (m.x - m.fx) * u, m.fw + (m.w - m.fw) * u]; }; if (m.x !== x || m.w !== w) { const [fx, fw] = at(now); this.slide = { x, w, fx, fw, at: now }; } else [x, w] = at(now); if (this.slide.at === now) { x = this.slide.fx; w = this.slide.fw; } } }
      ctx.save(); ctx.fillStyle = l.c; ctx.globalAlpha = l.on || calm() ? 1 : .7 + .3 * Math.sin(now / 480); if (LOOK.glow) { ctx.shadowColor = l.c; ctx.shadowBlur = 9 * (window.devicePixelRatio || 1); } ctx.fillRect(x, (l.y + 1) * ch - 2, w, 2); ctx.restore();
    }
  }
}

/* ======================================================================
   One window: which space and tab it shows, how its sidebar stands, the
   keys, and compose(), which draws all of it into a grid.
   ====================================================================== */
const PICKS = { side: "left", rest: "open", tabs: "keep", content: "both", closed: "chip" }; // our recommendation
const SIDE_W = 34, STRIP_W = 6, NARROW = 110;
const count = (n, one) => n + " " + one + (n === 1 ? "" : "s");

class Win {
  constructor(world, o) {
    Object.assign(this, { world, cfg: PICKS, cols: 160, rows: 40, open: true, over: false, inside: false, prefix: false, prompt: null, note: null, sel: null, unfold: new Set(), fold: new Set(), at: {}, last: null, w: null }, o);
    this.space = this.space || world.live()[0].id;
  }
  sp() { return this.world.sp(this.space); }
  tab() { const s = this.sp(); if (!s.tabs.includes(this.at[s.id])) this.at[s.id] = s.tabs[0]; return this.world.tabs[this.at[s.id]]; }
  pane() { return this.world.panes[this.tab().focus]; }
  form() { return this.cfg.rest === "hidden" ? "none" : this.open && this.cols >= NARROW ? "open" : "strip"; }
  say(t) { this.note = { t, at: performance.now() }; }

  /* ---------- moving around ---------- */
  // with one space the level isn't drawn at all, so nothing changes for somebody who never makes a second
  alone() { return this.world.spaces.length === 1; }
  see() { const p = this.pane(); if (p && (p.st === "done" || p.st === "error") && !this.inside) { if (p.st === "done") p.st = "idle"; else p.seen = true; } }
  go(paneId) { const t = this.world.tabOf(paneId), s = t && this.world.spaceOf(t.id); if (!s) return; this.space = s.id; this.at[s.id] = t.id; if (t.zoom && t.zoom !== paneId) t.zoom = null; t.focus = paneId; this.leave(); this.see(); }
  goTab(id) { const s = this.world.spaceOf(id); this.space = s.id; this.at[s.id] = id; this.leave(); this.see(); }
  goSpace(id) { const s = this.world.sp(id); if (s.parked) return this.unpark(s); this.space = id; this.leave(); this.see(); }
  leave() { this.inside = false; this.over = false; this.prefix = false; }
  enter(toTree) {
    if (this.form() !== "open") this.over = true;
    this.inside = true; const w = this.world.waiting(), q = this.cfg.content !== "tree" && w.length && !toTree;
    this.sel = q ? "q:" + (w.find(p => p.id !== this.pane().id) || w[0]).id : this.cfg.content === "queue" ? null : "t:" + this.tab().id;
  }
  toggle() { if (this.cfg.rest === "hidden" || this.cols < NARROW) { if (this.over) this.leave(); else this.enter(true); } else { this.open = !this.open; this.leave(); } }
  next() { const w = this.world.waiting().filter(p => p.id !== this.pane().id); if (!w.length) return this.say("nobody else is waiting on you"); this.go(w[0].id); }
  cycle(d) { const l = this.world.live(), i = l.findIndex(s => s.id === this.space); this.goSpace(l[(i + d + l.length) % l.length].id); }
  move(dir) {
    const t = this.tab(); if (t.zoom) return; const r = rects(t.root, 0, 0, 1000, 1000, {}), f = r[t.focus]; let best = null;
    for (const id in r) { if (id === t.focus) continue; const b = r[id], ov = dir === "h" || dir === "l" ? Math.min(b.y + b.h, f.y + f.h) - Math.max(b.y, f.y) : Math.min(b.x + b.w, f.x + f.w) - Math.max(b.x, f.x); const near = { h: b.x + b.w === f.x, l: f.x + f.w === b.x, k: b.y + b.h === f.y, j: f.y + f.h === b.y }[dir]; if (near && ov > 0 && (!best || ov > best[1])) best = [id, ov]; }
    if (best) { t.focus = best[0]; this.see(); }
  }

  /* ---------- changing things ---------- */
  split(d) { const t = this.tab(), id = this.world.fresh(this.pane().dir); t.zoom = null; t.root = swapLeaf(t.root, t.focus, [d, .5, t.focus, id]); t.focus = id; }
  newTab() { const s = this.sp(), dir = this.pane().dir, t = this.world.tab(s, dir, this.world.fresh(dir)); this.at[s.id] = t; }
  newSpace(name, temp) { const w = this.world, s = w.space(name, { temp }), dir = temp ? "~" : this.pane().dir; const t = w.tab(s, temp ? "shell" : dir, w.fresh(dir)); this.space = s.id; this.at[s.id] = t; this.leave(); return s; }
  closePane() { const t = this.tab(), s = this.sp(), id = t.focus; if (leaves(t.root).length === 1 && s.tabs.length === 1) return this.askClose(s); this.world.panes[id].gone = true; const root = dropLeaf(t.root, id); if (root) { t.root = root; t.focus = leaves(root)[0]; t.zoom = null; } else s.tabs = s.tabs.filter(x => x !== t.id); delete this.world.panes[id]; this.see(); }
  askClose(s) {
    if (this.world.live().length === 1 && !s.parked) return this.say("this is the last space, so it stays");
    this.prompt = s.temp ? { kind: "ask", title: "close " + s.name, id: s.id, lines: ["This space is temporary. Wipe it, or keep it?"], sel: 0, opts: [["wipe it", () => this.drop(s)], ["keep it as a space", () => { this.prompt = { kind: "name", title: "keep it as", text: "", keep: s }; }], ["go back", () => { }]] }
      : { kind: "ask", title: "close " + s.name, lines: [this.what(s) + " will be stopped."], sel: 0, opts: [["close it", () => this.drop(s)], ["park it instead", () => this.park(s)], ["go back", () => { }]] };
  }
  what(s) { const ps = this.world.panesOf(s), c = this.world.counts(ps); return count(ps.length, "pane") + (c.working ? ", " + c.working + " still working," : ""); }
  drop(s) { const w = this.world; for (const t of s.tabs) { for (const p of leaves(w.tabs[t].root)) delete w.panes[p]; delete w.tabs[t]; } w.spaces = w.spaces.filter(x => x !== s); if (this.space === s.id) { this.space = w.live()[0].id; } this.leave(); this.say(s.name + (s.temp ? " wiped" : " closed")); }
  park(s) {
    const w = this.world, busy = w.counts(w.panesOf(s)).working;
    if (w.live().length === 1) return this.say("this is the last space, so it stays");
    const doit = () => { s.parked = true; w.spaces = [...w.spaces.filter(x => x !== s), s]; if (this.space === s.id) this.space = w.live()[0].id; if (this.inside) this.sel = "s:" + s.id; this.say(s.name + " parked: its programs are stopped, its layout is kept"); };
    if (!busy) return doit();
    this.prompt = { kind: "ask", title: "park " + s.name, lines: [count(busy, "agent") + (busy === 1 ? " is" : " are") + " still working here."], sel: 0, opts: [["stop and park, resume later", doit], ["go back", () => { }]] };
  }
  unpark(s) { const w = this.world; s.parked = false; w.spaces = [...w.spaces.filter(x => !x.parked && x !== s), s, ...w.spaces.filter(x => x.parked)]; for (const p of w.panesOf(s)) { p.st = isAgent(p) ? "idle" : "none"; p.at = clock(); if (isAgent(p)) p.resumed = true; else { p.body = null; p.run = false; p.prog = "sh"; } } this.space = s.id; this.leave(); this.say(s.name + " is back: agents resumed, shells in their folders"); }
  moveTab(tabId, to) {
    const w = this.world, from = w.spaceOf(tabId), t = w.tabs[tabId]; if (from === to) return; const last = from.tabs.length === 1;
    from.tabs = from.tabs.filter(x => x !== tabId); to.tabs.push(tabId);
    if (last) { w.spaces = w.spaces.filter(x => x !== from); if (this.space === from.id) { this.space = to.id; this.at[to.id] = tabId; } }
    this.say(t.name + " moved to " + to.name); if (this.inside) this.sel = "t:" + tabId, this.unfold.add(to.id);
  }
  askMove(tabId) { const from = this.world.spaceOf(tabId); this.prompt = { kind: "ask", title: "move " + this.world.tabs[tabId].name + " to", lines: [], sel: 0, opts: [...this.world.live().filter(s => s !== from).map(s => [s.name, () => this.moveTab(tabId, s)]), ["a new space", () => { this.prompt = { kind: "name", title: "new space", text: "", tab: tabId }; }]] }; }
  answer(p) { this.world.set(p, "working"); p.acts = [...p.acts, p.cmd ? "Ran " + p.cmd : "Went on"]; p.until = clock() + 9; }

  /* ---------- keys. Returns what the key did, or null when it did nothing. ---------- */
  key(k) {
    const pr = this.prompt;
    if (pr) {
      if (k === "Escape") { this.prompt = null; return "go back"; }
      if (pr.kind === "name") {
        if (k === "Enter") { const name = pr.text.trim() || this.pane().dir.replace("~", "home"); this.prompt = null; if (pr.keep) { pr.keep.temp = false; pr.keep.name = name; this.say("kept as " + name); } else if (pr.rename) pr.rename.name = name; else if (pr.tab) this.moveTab(pr.tab, this.world.space(name)); else this.newSpace(name, false); return "ok"; }
        if (k === "Backspace") pr.text = pr.text.slice(0, -1); else if (k.length === 1) pr.text = (pr.text + k).slice(0, 18); return "";
      }
      const n = pr.opts.length;
      if (k === "j" || k === "ArrowDown") { pr.sel = (pr.sel + 1) % n; return "down"; } if (k === "k" || k === "ArrowUp") { pr.sel = (pr.sel + n - 1) % n; return "up"; }
      const i = k === "Enter" ? pr.sel : /^[1-9]$/.test(k) && +k <= n ? +k - 1 : -1;
      if (i >= 0) { this.prompt = null; pr.opts[i][1](); return pr.opts[i][0]; } return null;
    }
    if (k === "C-a") { if (this.prefix) { this.prefix = false; return "a literal C-a"; } this.prefix = true; return ""; }
    if (this.prefix) return this.prefixKey(k);
    const alt = /^M-([1-9])$/.exec(k); if (alt) return this.nth(+alt[1]);
    if (this.inside) return this.insideKey(k);
    if (/^C-[hjkl]$/.test(k)) { this.move(k[2]); return "move"; }
    const p = this.pane();
    if (p.st === "blocked") { if (k === "Enter" || k === "1") { this.answer(p); return "yes"; } return null; }
    if (k === "Enter") { if (isAgent(p) && p.typed) { p.ask = p.typed; p.acts = []; p.resumed = false; this.world.set(p, "working"); p.until = clock() + 9; } else if (p.typed) p.body = [...(p.body || []), "dim|" + (p.dir === "~" ? "~" : "~/" + p.dir) + " ❯ " + p.typed]; p.typed = ""; return ""; }
    if (k === "Backspace") { p.typed = p.typed.slice(0, -1); return ""; }
    if (k.length === 1 && p.prog !== "nvim") { p.typed = (p.typed + k).slice(-60); return ""; }
    return null;
  }
  nth(n) { const t = this.sp().tabs[n - 1]; if (t) this.goTab(t); return "tab " + n; }
  prefixKey(k) {
    this.prefix = false; const t = this.tab();
    if (/^[1-9]$/.test(k)) return this.nth(+k);
    const step = d => { const l = this.sp().tabs, i = l.indexOf(t.id); this.goTab(l[(i + d + l.length) % l.length]); };
    const K = {
      s: ["split right", () => this.split("h")], i: ["split below", () => this.split("v")], c: ["new tab", () => this.newTab()], x: ["close the pane", () => this.closePane()],
      z: ["zoom", () => { t.zoom = t.zoom ? null : t.focus; }], n: ["next tab", () => step(1)], p: ["previous tab", () => step(-1)], N: ["next that needs you", () => this.next()], d: ["detach", () => this.say("detached: in the real thing you'd be back in your shell")],
      b: ["sidebar", () => this.toggle()], w: ["who's waiting", () => this.enter()], ")": ["next space", () => this.cycle(1)], "(": ["previous space", () => this.cycle(-1)],
      S: ["new space", () => { this.leave(); this.prompt = { kind: "name", title: "new space", text: "" }; }], T: ["throwaway space", () => { const n = this.world.spaces.filter(s => s.temp).length + 1; this.newSpace("~scratch" + (n > 1 ? n : ""), true); }], m: ["move this tab", () => this.askMove(t.id)],
    };
    if (!K[k]) return null; K[k][1](); return K[k][0];
  }
  insideKey(k) {
    const rows = this.list().filter(r => r.key), i = rows.findIndex(r => r.key === this.sel), r = rows[i];
    const s = r && (r.space || (r.tab ? this.world.spaceOf(r.tab) : this.world.spaceOf(this.world.tabOf(r.pane).id))), tab = r && (r.tab || r.pane && this.world.tabOf(r.pane).id);
    if (k === "j" || k === "ArrowDown") { this.sel = (rows[Math.min(rows.length - 1, i + 1)] || {}).key; return "down"; }
    if (k === "k" || k === "ArrowUp") { this.sel = (rows[Math.max(0, i - 1)] || {}).key; return "up"; }
    if (k === "Escape" || k === "q") { this.leave(); return "back to the pane"; }
    if (/^[1-9]$/.test(k)) { const x = this.world.live()[+k - 1]; if (x) this.goSpace(x.id); return "space " + k; }
    if (k === "n") { this.prompt = { kind: "name", title: "new space", text: "" }; return "new space"; }
    if (!r) return null;
    if (k === "Enter") { if (r.pane) this.go(r.pane); else if (r.tab) this.goTab(r.tab); else this.goSpace(r.space.id); return "go"; }
    if (k === "l" || k === "ArrowRight") { const id = r.tab || r.space && r.space.id; if (id) { this.unfold.add(id); this.fold.delete(id); } return "open"; }
    if (k === "h" || k === "ArrowLeft") { const id = r.pane && r.key[0] === "p" ? tab : r.tab && !this.shown(r.tab) ? s.id : r.tab || r.space && r.space.id; if (id) { this.unfold.delete(id); this.fold.add(id); this.sel = (this.world.tabs[id] ? "t:" : "s:") + id; } return "fold"; }
    if (k === "m" && tab) { this.askMove(tab); return "move the tab"; }
    if (k === "p") { if (s.parked) this.unpark(s); else this.park(s); return "park"; }
    if (k === "r") { this.prompt = { kind: "name", title: "rename " + s.name, text: "", rename: s }; return "rename"; }
    if (k === "x") { this.askClose(s); return "close"; }
    return null;
  }

  /* ---------- the sidebar's rows, used for drawing and for the keys ---------- */
  shown(id) { if (this.fold.has(id)) return false; if (this.unfold.has(id)) return true; return id === this.space || id === this.tab().id && this.world.spaceOf(id) === this.sp(); }
  queue() { const q = this.world.waiting(), max = this.cfg.content === "queue" ? 9 : this.rows < 30 ? 2 : 4; return { q: q.slice(0, max), more: q.length - Math.min(max, q.length) }; }
  tree() {
    const out = [], w = this.world;
    const one = this.alone(); w.spaces.forEach(s => { if (!one) out.push({ key: "s:" + s.id, space: s }); if (!s.parked && (one || this.shown(s.id))) for (const t of s.tabs) { out.push({ key: "t:" + t, tab: t }); const ls = leaves(w.tabs[t].root); if (this.shown(t) && ls.length > 1) for (const p of ls) out.push({ key: "p:" + p, pane: p }); } });
    return out;
  }
  list() { const a = this.cfg.content === "tree" ? [] : this.queue().q.map(p => ({ key: "q:" + p.id, pane: p.id })); return this.cfg.content === "queue" ? a : [...a, ...this.tree()]; }

  /* ---------- drawing ---------- */
  sideCols(now) {
    const to = { open: SIDE_W, strip: STRIP_W, none: 0 }[this.form()];
    if (this.w == null || calm()) { this.w = to; this.wf = null; }
    if (this.wf ? this.wf.to !== to : this.w !== to) this.wf = { from: this.w, to, at: now };
    if (this.wf) { const t = Math.min(1, (now - this.wf.at) / 170), e = 1 - Math.pow(1 - t, 3); this.w = Math.round(this.wf.from + (to - this.wf.from) * e); if (t === 1) this.wf = null; }
    return this.w;
  }
  busy(now) { return !!this.wf || this.note && now - this.note.at < 4200; }
  compose() {
    const now = performance.now(), g = new Grid(this.cols, this.rows), cfg = this.cfg, W = this.cols, H = this.rows, left = cfg.side === "left";
    if (this.note && now - this.note.at > 4000) this.note = null;
    if (!this.world.sp(this.space) || this.sp().parked) this.space = this.world.live()[0].id;
    const sw = this.sideCols(now), bar = cfg.tabs === "keep" ? 1 : 0, top = bar, h = H - 1 - bar;
    const px = left ? sw : 0, pw = W - sw;
    if (bar) this.tabBar(g, sw);
    const t = this.tab(), rs = t.zoom ? { [t.zoom]: { x: px, y: top, w: pw, h } } : rects(t.root, px, top, pw, h, {});
    for (const id in rs) this.drawPane(g, this.world.panes[id], rs[id], id === t.focus);
    if (!this.inside && rs[t.focus]) g.frames = [{ ...rs[t.focus], id: "" }];
    if (sw) { const x = left ? 0 : W - sw; if (sw > SIDE_W / 2 || this.form() === "open" && sw > STRIP_W) this.sidebar(g, x, top, sw, h); else this.strip(g, x, top, sw, h); }
    if (this.over) { g.fade(0, top, W, h); g.cursor = null; const sx = left ? 0 : W - SIDE_W; g.fill(sx, top, SIDE_W, h, C.bg); g.zones = g.zones.filter(z => z.y < top); this.zoneAll(g, 0, top, W, h); this.sidebar(g, sx, top, SIDE_W, h); }
    this.statusLine(g);
    if (this.prompt) this.popup(g);
    return g;
  }
  zoneAll(g, x, y, w, h) { g.zone(x, y, w, h, () => this.leave()); }
  marks(g, x, y, ps, st, max) { for (const p of ps) if (isAgent(p)) x = g.put(x, y, MARK[p.st], { fg: C[p.st], ...st, g: p.st === "blocked" }, max); return x; }
  // "▲1 ●2 ◐3"; returns the text's width so it can be set flush right
  tally(ps, only) { const c = this.world.counts(ps); return ["blocked", "error", "done", "working"].filter(s => c[s] && (!only || only.includes(s))).map(s => [s, c[s]]); }
  putTally(g, xr, y, tl, st) { let w = tl.reduce((a, [, n]) => a + String(n).length + 2, -1), x = xr - Math.max(0, w); const x0 = x; for (const [s, n] of tl) { x = g.put(x, y, MARK[s], { fg: C[s], ...st, g: s === "blocked" }); x = g.put(x, y, String(n) + " ", { fg: s === "working" ? C.dim : C[s], ...st }, xr); } return x0; }

  tabBar(g, sw) {
    const w = this.world, s = this.sp(), cfg = this.cfg, W = this.cols; g.fill(0, 0, W, 1, C.bar);
    const open = sw > STRIP_W && cfg.side === "left"; let x = 0;
    const chip = (sp, on) => { const x0 = x; x = g.put(x, 0, " " + sp.name + " ", on ? { fg: "#0a0a0c", bg: sp.temp ? C.popup : C.active, b: true, cut: true } : { fg: C.dim, bg: C.bar }); if (!on) { const tl = this.tally(w.panesOf(sp), ["blocked", "error", "done"]); for (const [st, n] of tl) x = g.put(x, 0, MARK[st] + n + " ", { fg: C[st], bg: C.bar }); } g.zone(x0, 0, x - x0, 1, () => on ? this.enter(true) : this.goSpace(sp.id), { space: sp }); };
    if (this.alone()) { if (open) x = sw + 1; }
    else if (cfg.closed === "all" && this.form() !== "open") { for (const sp of w.live()) chip(sp, sp === s); x = g.put(x, 0, "│ ", { fg: C.grey, bg: C.bar }); }
    else if (cfg.closed !== "count" || open) { chip(s, true); if (open) x = Math.max(x, sw); x++; }
    s.tabs.forEach((id, i) => {
      const t = w.tabs[id], ps = leaves(t.root).map(p => w.panes[p]), on = t === this.tab(), bg = on ? C.tab : C.bar, r = ps.filter(isAgent).reduce((a, p) => RANK[p.st] > RANK[a] ? p.st : a, "none"), x0 = x, st = { bg, b: on };
      x = g.put(x, 0, " " + (i + 1) + " ", { fg: on ? C.active : C.faint, ...st }); x = g.put(x, 0, t.name, { fg: RANK[r] >= 4 ? C[r] : on ? C.bright : C.dim, ...st }); if (t.zoom) x = g.put(x, 0, " Z", { fg: C.mode, ...st }); x = g.put(x, 0, " ", st); const x1 = x; x = this.marks(g, x, 0, ps, st); if (x > x1) x = g.put(x, 0, " ", st);
      g.zone(x0, 0, x - x0, 1, () => this.goTab(id), { tab: id }); x++;
    });
    // other spaces that need you, at the right end, only while the sidebar isn't there to say it
    if (cfg.closed === "chip" && this.form() !== "open") {
      let xr = W - 1; for (const sp of w.live().filter(o => o !== s).reverse()) { const tl = this.tally(w.panesOf(sp), ["blocked", "error", "done"]); if (!tl.length) continue; const len = sp.name.length + 1 + tl.reduce((a, [, n]) => a + String(n).length + 2, 0); if (xr - len < x) break; const x0 = xr - len; let y = g.put(x0, 0, sp.name + " ", { fg: C.dim, bg: C.bar }); for (const [st, n] of tl) y = g.put(y, 0, MARK[st] + n + " ", { fg: C[st], bg: C.bar, g: st === "blocked" }); g.zone(x0, 0, len, 1, () => this.goSpace(sp.id), { space: sp }); xr = x0 - 2; }
    }
  }

  title(g, x, y, w, parts) { let i = g.put(x + 2, y, " ", { cut: true }); for (const [s, st] of parts) i = g.fit(i, y, s, { cut: true, ...st }, x + w - 3); g.put(i, y, " ", { cut: true }); }
  drawPane(g, p, r, on) {
    if (!p) return; const line = { fg: C.grey }; g.box(r.x, r.y, r.w, r.h, line);
    const txt = { fg: on ? C.bright : C.dim }, st = { fg: C[p.st] };
    const lab = isAgent(p) ? [[FACE[p.st] + " " + MARK[p.st] + " " + p.st, { ...st, g: p.st === "blocked" }], [" · " + p.prog + (p.msg && RANK[p.st] >= 4 ? " · " + p.msg : "") + " · " + p.dir, txt]] : [[p.prog + " · " + p.dir, txt]];
    this.title(g, r.x, r.y, r.w, lab);
    g.zone(r.x, r.y, r.w, r.h, () => this.go(p.id));
    const x = r.x + 2, mx = r.x + r.w - 2, y0 = r.y + 1, yb = r.y + r.h - 2, L = [];
    const put = (y, s) => { let c = "text"; const m = /^(\w+)\|/.exec(s); if (m) { c = m[1]; s = s.slice(m[0].length); } const col = { dim: C.faint, ok: C.done, warn: C.error, acc: p.prog === "codex" ? C.codex : C.claude, user: C.bright, mode: C.mode, sel: C.active, text: C.text, rule: C.grey }[c] || C.text; if (c === "user") g.tint(x - 1, y, mx - x + 2, "#1b1b20"); g.fit(x, y, s, { fg: col, keep: true, b: c === "mode" }, mx); };
    let cur = null;
    if (isAgent(p)) {
      const cx = p.prog === "codex", ar = cx ? "› " : "> ", dot = cx ? "• " : "⏺ ";
      if (p.resumed) L.push("dim|resumed with " + (cx ? "codex resume" : "claude --resume"), "", ...past(p), ""); else L.push("dim|" + (cx ? ">_ Codex" : "✻ Claude Code") + "  ~/" + p.dir, "", ...past(p), "");
      L.push("user|" + ar + p.ask); for (const a of p.acts) L.push(dot + a); L.push("");
      if (p.st === "working") L.push("acc|" + (cx ? "◦ Working" : "✻ Brewing…") + " (" + ago(clock() - p.at).replace("now", Math.floor(clock() - p.at) + "s") + " · esc to interrupt)", "");
      if (p.st === "error") L.push("warn|⎿ " + (p.msg || "API error, retried 10 times"), "");
      if (p.st === "blocked") { L.push("acc|" + (p.cmd ? "Run this command?" : "A question for you")); if (p.cmd) L.push("  $ " + p.cmd); L.push("", "sel|❯ 1. Yes", "  2. Yes, and don't ask again", "  3. No, do something else"); if (on) cur = null; }
      else { L.push("rule|" + "─".repeat(Math.max(0, mx - x)), ar + p.typed, "rule|" + "─".repeat(Math.max(0, mx - x)), "dim|" + (p.ctx ? p.ctx + "% context · " : "") + p.branch); cur = [x + 2 + [...p.typed].length, -2]; }
      const n = Math.min(L.length, yb - y0 + 1), l = L.slice(L.length - n), y1 = yb - n + 1; l.forEach((s, i) => put(y1 + i, s)); if (cur && on) g.cursor = [Math.min(cur[0], mx - 1), yb - 2];
      if (n < 4) g.cursor = null;
    } else {
      const b = [...(p.body || [])], pr = p.dir === "~" ? "~" : "~/" + p.dir; if (p.prog === "sh" && !p.run) { b.push("dim|" + pr + " ❯ " + p.typed); if (on) cur = 1; }
      const l = b.slice(-(yb - y0 + 1)); l.forEach((s, i) => put(y0 + i, s)); if (cur) g.cursor = [Math.min(mx - 1, x + [...l[l.length - 1]].length - 4), y0 + l.length - 1];
    }
    if (this.inside || this.prompt) g.cursor = null;
  }

  /* the open sidebar: what waits, the spaces, this pane, the plans. Lower boxes go first when rows run out. */
  sidebar(g, x, y, w, h) {
    const cfg = this.cfg, wd = this.world, inner = x + 2, xr = x + w - 2, sel = k => this.inside && this.sel === k;
    const bot = y + h, p = this.pane(); let yb = bot;
    const plans = [["plan A", 71, "3d"], ["plan B", null, "$18 today"], ["plan C", 38, "5d"]];
    if (h >= 34) { yb -= 5; g.box(x, yb, w, 5, { fg: C.grey }); this.title(g, x, yb, w, [["plans", { fg: C.dim }]]); plans.forEach(([n, pc, r], i) => { g.put(inner, yb + 1 + i, n, { fg: C.dim }); if (pc != null) { this.meter(g, inner + 12, yb + 1 + i, 8, pc); g.put(inner + 21, yb + 1 + i, pc + "%", { fg: C.text }, xr); } g.put(xr - r.length, yb + 1 + i, r, { fg: C.faint }, xr); }); }
    if (h >= 26) {
      const s = isAgent(p), n = s ? 5 : 3; yb -= n; g.box(x, yb, w, n, { fg: C.grey }); this.title(g, x, yb, w, [["this pane", { fg: C.dim }]]);
      g.fit(inner, yb + 1, (s ? { claude: "claude opus", codex: "codex" }[p.prog] : p.prog) + " · " + p.dir, { fg: C.text }, xr);
      if (s) { g.put(inner, yb + 2, "context", { fg: C.dim }); this.meter(g, inner + 9, yb + 2, 14, p.ctx); g.put(xr - String(p.ctx).length - 1, yb + 2, p.ctx + "%", { fg: C.text }, xr); g.fit(inner, yb + 3, p.st + " " + ago(clock() - p.at) + " · " + p.branch, { fg: C.dim }, xr); }
    }
    let y0 = y;
    if (cfg.content !== "tree") {
      const { q, more } = this.queue(), n = cfg.content === "queue" ? yb - y : (q.length ? q.length * 2 + (more ? 1 : 0) : 1) + 2, hot = q.some(a => a.st === "blocked"), nx = wd.waiting().find(a => a.id !== p.id);
      g.box(x, y, w, n, { fg: hot ? C.blocked : C.grey, g: hot }); this.title(g, x, y, w, [["waiting on you", { fg: q.length ? C.bright : C.dim, b: q.length }], q.length ? [" " + (q.length + more), { fg: C.blocked, b: true }] : ["", {}]]);
      if (!q.length) g.put(inner, y + 1, "nobody, all quiet", { fg: C.faint });
      q.forEach((a, i) => {
        const yy = y + 1 + i * 2, k = "q:" + a.id; if (sel(k)) { g.tint(x + 1, yy, w - 2, C.sel); g.tint(x + 1, yy + 1, w - 2, C.sel); } const keep = { keep: true }, t = ago(clock() - a.at), sp = wd.spaceOf(wd.tabOf(a.id).id);
        g.put(inner, yy, MARK[a.st], { fg: C[a.st], g: a.st === "blocked", ...keep }); let c = g.put(inner + 2, yy, a.dir, { fg: C.bright, b: true, ...keep }, xr - 5); g.fit(c + 1, yy, sp.name, { fg: C.faint, ...keep }, xr - 4); g.put(xr - t.length, yy, t, { fg: C.dim, ...keep }, xr);
        const jump = a === nx ? "C-a N" : ""; g.fit(inner + 2, yy + 1, a.msg, { fg: C[a.st], ...keep }, xr - (jump ? 6 : 0)); if (jump) g.put(xr - 5, yy + 1, jump, { fg: C.active, ...keep }, xr);
        g.zone(x, yy, w, 2, () => this.go(a.id));
      });
      if (more && cfg.content === "both") g.put(inner + 2, y + n - 2, "and " + more + " more", { fg: C.faint });
      if (this.inside && String(this.sel)[0] === "q") g.frames = [{ x, y, w, h: n, id: "side" }]; y0 = y + n;
    }
    if (cfg.content !== "queue") {
      const n = yb - y0; g.box(x, y0, w, n, { fg: C.grey }); this.title(g, x, y0, w, [[this.alone() ? "tabs" : "spaces", { fg: C.dim }]]);
      const rows = this.tree(), room = n - 2; let from = 0; if (rows.length > room) { const i = Math.max(0, rows.findIndex(r => this.inside ? r.key === this.sel : r.key === "t:" + this.tab().id)); from = Math.max(0, Math.min(rows.length - room, i - Math.floor(room / 2))); }
      rows.slice(from, from + room).forEach((r, i) => {
        const yy = y0 + 1 + i; if (sel(r.key)) g.tint(x + 1, yy, w - 2, C.sel); const keep = { keep: true };
        if (r.space) {
          const s = r.space, on = s === this.sp(), num = s.parked ? MARK.parked : wd.live().indexOf(s) + 1;
          if (on) g.put(x + 1, yy, "▌", { fg: C.active, g: true, ...keep });
          g.put(inner, yy, String(num), { fg: on ? C.active : C.faint, b: on, ...keep }); const ps = wd.panesOf(s), tl = s.parked ? [] : this.tally(ps); const xt = this.putTally(g, xr, yy, tl, keep);
          const c = g.fit(inner + 2, yy, s.name, { fg: s.parked ? C.faint : s.temp ? C.popup : on ? C.bright : C.text, b: !s.parked, ...keep }, xt - 1); if (s.parked) g.put(xr - 6, yy, "parked", { fg: C.faint, ...keep }); else if (s.temp) g.fit(c + 1, yy, "wiped on close", { fg: C.faint, ...keep }, xt - 1);
          g.zone(x, yy, w, 1, () => this.goSpace(s.id), { space: s });
        } else if (r.tab) {
          const t = wd.tabs[r.tab], s = wd.spaceOf(r.tab), on = s === this.sp() && t === this.tab(), ps = leaves(t.root).map(a => wd.panes[a]); g.put(inner + 2, yy, String(s.tabs.indexOf(r.tab) + 1), { fg: on ? C.active : C.faint, ...keep });
          const m = ps.filter(isAgent).length; g.fit(inner + 4, yy, t.name, { fg: on ? C.bright : C.dim, b: on, ...keep }, xr - m - 1); this.marks(g, xr - m, yy, ps, keep, xr);
          g.zone(x, yy, w, 1, () => this.goTab(r.tab), { tab: r.tab, space: s });
        } else {
          const a = wd.panes[r.pane], t = isAgent(a) ? ago(clock() - a.at) : "", f = wd.tabOf(a.id) === this.tab() && a.id === this.tab().focus; g.put(inner + 4, yy, isAgent(a) ? MARK[a.st] : "·", { fg: C[a.st], g: a.st === "blocked", ...keep });
          const c = g.fit(inner + 6, yy, a.dir, { fg: f ? C.active : C.dim, ...keep }, xr - 4); g.fit(c + 1, yy, a.prog, { fg: C.faint, ...keep }, xr - 4); g.put(xr - t.length, yy, t, { fg: C.faint, ...keep }, xr);
          g.zone(x, yy, w, 1, () => this.go(a.id), { tab: wd.tabOf(a.id).id, space: wd.spaceOf(wd.tabOf(a.id).id) });
        }
      });
      if (from + room < rows.length) this.foot(g, x, y0 + n - 1, w, "+" + (rows.length - from - room) + " more");
      if (this.inside && !g.frames.some(f => f.id === "side")) g.frames = [{ x, y: y0, w, h: n, id: "side" }];
    } else if (this.inside && !g.frames.length) g.frames = [{ x, y, w, h: yb - y, id: "side" }];
  }
  foot(g, x, y, w, s) { g.put(x + w - s.length - 4, y, " " + s + " ", { fg: C.faint, cut: true }); }
  meter(g, x, y, w, pc) { const n = Math.round(w * pc / 100); g.put(x, y, "━".repeat(n), { fg: pc >= 85 ? C.error : pc >= 60 ? C.unknown : C.done }); g.put(x + n, y, "━".repeat(w - n), { fg: "#2c2c32" }); }

  /* the sidebar folded: one number per space and one mark per agent */
  strip(g, x, y, w, h) {
    const wd = this.world, edge = this.cfg.side === "left" ? x + w - 1 : x, x0 = this.cfg.side === "left" ? x : x + 1; for (let j = y; j < y + h; j++) g.put(edge, j, "│", { fg: C.grey });
    const q = wd.waiting(); let yy = y; g.zone(x, y, w, h, () => this.toggle());
    g.put(x0, yy, q.length ? " " + MARK[q[0].st] + q.length : " · ", { fg: q.length ? C[q[0].st] : C.faint, b: true, g: q.length && q[0].st === "blocked" }); g.zone(x, yy, w, 1, () => this.enter()); yy += 2;
    for (const s of wd.spaces) {
      const y1 = yy; if (yy >= y + h - 1) break; const on = s === this.sp(), ps = s.parked ? [] : wd.panesOf(s).filter(isAgent);
      if (!this.alone()) { if (on) g.put(x0, yy, "▌", { fg: C.active, g: true }); g.put(x0 + 1, yy, s.parked ? MARK.parked : s.temp ? "~" : String(wd.live().indexOf(s) + 1), { fg: on ? C.bright : s.temp ? C.popup : C.dim, b: on }); }
      ps.forEach((p, i) => { const cx = x0 + 1 + i % 3, cy = yy + 1 + Math.floor(i / 3); if (cy < y + h) { g.put(cx, cy, MARK[p.st], { fg: C[p.st], g: p.st === "blocked" }); } });
      yy += 1 + Math.ceil(ps.length / 3); g.zone(x, y1, w, yy - y1, () => this.goSpace(s.id), { space: s }); yy++;
    }
  }

  statusLine(g) {
    const W = this.cols, y = this.rows - 1; g.fill(0, y, W, 1, C.bar); const bg = C.bar; let x = 0;
    const c = this.tally(Object.values(this.world.panes).filter(p => { const t = this.world.tabOf(p.id), s = t && this.world.spaceOf(t.id); return s && !s.parked; }), ["blocked", "error", "done"]);
    const rw = c.reduce((a, [s, n]) => a + s.length + String(n).length + 5, 0); let hints;
    if (this.prefix) { x = g.put(x, y, " C-a ", { fg: "#0a0a0c", bg: C.active, b: true }); hints = [["N", "next waiting"], ["w", "who's waiting"], ["b", "sidebar"], [")", "next space"], ["m", "move tab"], ["S", "new space"], ["T", "throwaway"], ["s", "split right"], ["i", "split below"], ["c", "new tab"], ["x", "close"], ["z", "zoom"], ["d", "detach"]]; }
    else if (this.prompt) hints = this.prompt.kind === "name" ? [["type", "a name"], ["enter", "ok"], ["esc", "back"]] : [["j k", "pick"], ["enter", "ok"], ["esc", "back"]];
    else if (this.inside) hints = [["j k", "move"], ["enter", "go"], ["h l", "fold, open"], ["m", "move tab"], ["p", "park"], ["x", "close"], ["n", "new space"], ["r", "rename"], ["esc", "back"]];
    else if (this.note) { g.fit(1, y, this.note.t, { fg: C.bright, bg }, W - rw - 1); hints = []; }
    else hints = [["C-a N", "next waiting"], ["C-a w", "who's waiting"], ["C-a b", "sidebar"], ...(this.alone() ? [] : [["C-a )", "next space"]]), ["C-a T", "throwaway"], ["C-a s", "split"], ["C-a d", "detach"]];
    for (const [k, d] of hints) { if (x + k.length + d.length + 3 > W - rw) break; x = g.put(x, y, " " + k, { fg: C.bright, bg }); x = g.put(x, y, " " + d + " ", { fg: C.dim, bg }); }
    x = W - rw; for (const [s, n] of c) x = g.put(x, y, " " + MARK[s] + " " + n + " " + s + " ", { fg: C[s], bg });
  }
  popup(g) {
    const p = this.prompt, w = Math.min(this.cols - 4, Math.max(46, ...(p.lines || []).map(l => l.length + 6))), h = p.kind === "name" ? 5 : p.lines.length + p.opts.length + 3 + (p.lines.length ? 1 : 0), x = Math.floor((this.cols - w) / 2), y = Math.max(2, Math.floor(this.rows * .28));
    g.fade(0, 0, this.cols, this.rows - 1); g.frames = []; g.cursor = null; g.zone(0, 0, this.cols, this.rows, () => { this.prompt = null; }); g.fill(x, y, w, h, C.pop); g.box(x, y, w, h, { fg: C.popup, g: true, bg: C.pop }); this.title(g, x, y, w, [[p.title, { fg: C.popup, b: true, bg: C.pop }]]); g.zone(x, y, w, h, () => { });
    if (p.kind === "name") { const e = g.put(x + 3, y + 2, "› " + p.text, { fg: C.bright, bg: C.pop }); g.cursor = [e, y + 2]; if (!p.text) g.put(e + 2, y + 2, "type a name, or enter for the folder's", { fg: C.faint, bg: C.pop }, x + w - 2); return; }
    let yy = y + 1; for (const l of p.lines) g.fit(x + 3, yy++, l, { fg: C.text, bg: C.pop }, x + w - 2); if (p.lines.length) yy++;
    p.opts.forEach(([s, fn], i) => { const on = i === p.sel; g.tint(x + 1, yy, w - 2, on ? C.sel : C.pop); g.put(x + 3, yy, (on ? "❯ " : "  ") + (i + 1) + "  " + s, { fg: on ? C.bright : C.dim, keep: true, b: on }, x + w - 2); g.zone(x, yy, w, 1, () => { this.prompt = null; fn(); }); yy++; });
  }
}
/* Work the window's owner started comes to an end by itself, as it would. */
function tick(world, wins) { for (const p of Object.values(world.panes)) if (p.until && clock() > p.until) { p.until = 0; world.set(p, "done", "Finished"); p.acts = [...p.acts, "Finished."]; wins.forEach(w => { if (w.focused && w.pane() === p) w.see(); }); } }

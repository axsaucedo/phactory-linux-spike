/* ======================================================================
   A grid of character cells and the code that paints it on a canvas, the
   way Ghostty paints what the daemon sends. Everything on the mocks goes
   through put(), so nothing here can be drawn that a terminal can't draw.
   ====================================================================== */
const C = {
  active: "#2bb7fd", blocked: "#fbb729", done: "#29c979", popup: "#c58dfb", // the 4 colours reserved for the shader
  working: "#4fa3ff", idle: "#8a8a8a", error: "#ff5c5c", unknown: "#b48cff", none: "#6c6c6c",
  grey: "#4a4a50", dim: "#969696", faint: "#66666c", bright: "#ececec", text: "#c9c9ce",
  bg: "#0a0a0c", bar: "#1c1c22", tab: "#2c2c34", sel: "#17303f", claude: "#e8875a", codex: "#5cc2d1", mode: "#f0c85a", pop: "#121217",
};
const MARK = { working: "◐", blocked: "▲", done: "●", idle: "○", error: "✕", unknown: "?", none: "·", parked: "‖" };
const FACE = { working: "(•ᴗ•)", blocked: "(°□°)", done: "(^ᴗ^)", idle: "(-ᴗ-)", error: "(×_×)", unknown: "(•_•)?" };
const FONT = '"JetBrains Mono", "SF Mono", ui-monospace, Menlo, Consolas, monospace';
const LOOK = { glow: 1, motion: true };
const calm = () => !LOOK.motion || matchMedia("(prefers-reduced-motion: reduce)").matches;

class Grid {
  constructor(w, h) { this.w = w; this.h = h; this.rows = Array.from({ length: h }, () => Array(w).fill(null)); this.zones = []; this.frames = []; this.cursor = null; }
  // s at x,y in style {fg,bg,b,g}; clipped at max. Returns the column after it.
  put(x, y, s, st, max) {
    max = Math.min(max == null ? this.w : max, this.w);
    const row = this.rows[y];
    for (const c of s) { if (x >= max) break; if (row && x >= 0) row[x] = { c, ...st, bg: st.bg || (st.keep && row[x] ? row[x].bg : null) }; x++; }
    return x;
  }
  // text that ends with … when it doesn't fit
  fit(x, y, s, st, max) { const a = [...s], n = max - x; if (n <= 0) return x; return this.put(x, y, a.length > n ? a.slice(0, Math.max(0, n - 1)).join("") + "…" : s, st, max); }
  fill(x, y, w, h, bg) { for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) if (this.rows[j] && i >= 0 && i < this.w) this.rows[j][i] = { c: " ", bg }; }
  tint(x, y, w, bg) { for (let i = x; i < x + w; i++) { const r = this.rows[y]; if (r && i < this.w) r[i] = { ...(r[i] || { c: " " }), bg }; } }
  fade(x, y, w, h) { for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) { const c = this.rows[j] && this.rows[j][i]; if (c) { c.o = .38; c.g = false; } } }
  box(x, y, w, h, st) {
    if (w < 2 || h < 2) return;
    this.put(x, y, "╭" + "─".repeat(w - 2) + "╮", st); this.put(x, y + h - 1, "╰" + "─".repeat(w - 2) + "╯", st);
    for (let j = y + 1; j < y + h - 1; j++) { this.put(x, j, "│", st); this.put(x + w - 1, j, "│", st); }
  }
  zone(x, y, w, h, fn, data) { this.zones.push({ x, y, w, h, fn, ...data }); }
  hit(x, y) { for (let i = this.zones.length - 1; i >= 0; i--) { const z = this.zones[i]; if (x >= z.x && x < z.x + z.w && y >= z.y && y < z.y + z.h) return z; } return null; }
  text() { return this.rows.map(r => r.map(c => c ? c.c : " ").join("").trimEnd()).join("\n"); }
}

const BOX = { "─": [1, 0, 1, 0], "│": [0, 1, 0, 1], "╭": "tl", "╮": "tr", "╰": "bl", "╯": "br", "├": [0, 1, 1, 1], "┤": [1, 1, 0, 1], "━": "bar" };
function strokePath(ctx, c, x, y, w, h) {
  const mx = x + w / 2, my = y + h / 2, k = BOX[c], r = Math.min(w, h) / 2;
  if (k === "tl") { ctx.moveTo(mx, y + h); ctx.lineTo(mx, my + r); ctx.quadraticCurveTo(mx, my, mx + r, my); ctx.lineTo(x + w, my); }
  else if (k === "tr") { ctx.moveTo(mx, y + h); ctx.lineTo(mx, my + r); ctx.quadraticCurveTo(mx, my, mx - r, my); ctx.lineTo(x, my); }
  else if (k === "bl") { ctx.moveTo(mx, y); ctx.lineTo(mx, my - r); ctx.quadraticCurveTo(mx, my, mx + r, my); ctx.lineTo(x + w, my); }
  else if (k === "br") { ctx.moveTo(mx, y); ctx.lineTo(mx, my - r); ctx.quadraticCurveTo(mx, my, mx - r, my); ctx.lineTo(x, my); }
  else { if (k[0]) { ctx.moveTo(x, my); ctx.lineTo(mx, my); } if (k[1]) { ctx.moveTo(mx, y); ctx.lineTo(mx, my); } if (k[2]) { ctx.moveTo(mx, my); ctx.lineTo(x + w, my); } if (k[3]) { ctx.moveTo(mx, my); ctx.lineTo(mx, y + h); } }
}

/* One canvas that shows a grid. compose() is asked for a fresh grid on every frame that needs one. */
const VIEWS = [];
class View {
  constructor(host, opt) {
    this.opt = opt; this.fs = opt.fs || 12.2;
    this.cv = document.createElement("canvas"); host.append(this.cv); this.ctx = this.cv.getContext("2d");
    this.host = host; this.dirty = true; this.seen = false; this.frame = null;
    VIEWS.push(this);
    View.io.observe(this.cv); this.cv._view = this;
  }
  measure() {
    this.ctx.font = this.fs + "px " + FONT;
    this.cw = this.ctx.measureText("MMMMMMMMMM").width / 10; this.ch = Math.round(this.fs * 1.42);
  }
  // how many columns fit the host at this font size
  fitCols() { this.measure(); return Math.floor(this.host.clientWidth / this.cw); }
  draw(now) {
    const g = this.grid = this.opt.compose(); if (!g) return;
    this.measure();
    const crop = this.opt.crop || [0, 0, g.w, g.h], dpr = Math.max(window.devicePixelRatio || 1, this.opt.minDpr || 1);
    const W = crop[2] * this.cw, H = crop[3] * this.ch, ctx = this.ctx, { cw, ch } = this;
    if (this.cv.width !== Math.round(W * dpr) || this.cv.height !== Math.round(H * dpr)) { this.cv.width = Math.round(W * dpr); this.cv.height = Math.round(H * dpr); this.cv.style.width = W + "px"; this.cv.style.height = H + "px"; }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0); ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H);
    ctx.translate(-crop[0] * cw, -crop[1] * ch);
    // backgrounds, one rectangle per run
    for (let y = 0; y < g.h; y++) { const r = g.rows[y]; let x = 0; while (x < g.w) { const b = r[x] && r[x].bg; if (!b) { x++; continue; } let e = x + 1; while (e < g.w && r[e] && r[e].bg === b) e++; ctx.fillStyle = b; ctx.fillRect(x * cw, y * ch, (e - x) * cw + .4, ch + .4); x = e; } }
    // lines, joined into one path per colour, so the glow is drawn once per colour
    const paths = new Map(), breathe = calm() ? 1 : .72 + .28 * Math.sin(now / 480);
    for (let y = 0; y < g.h; y++) for (let x = 0; x < g.w; x++) {
      const c = g.rows[y][x]; if (!c || !BOX[c.c]) continue;
      if (c.c === "━") { ctx.globalAlpha = c.o || 1; ctx.fillStyle = c.fg; ctx.fillRect(x * cw, y * ch + ch * .36, cw + .3, ch * .28); ctx.globalAlpha = 1; continue; }
      const k = c.fg + (c.g ? "|g" : "") + (c.o ? "|o" : ""); let p = paths.get(k); if (!p) paths.set(k, p = { c, cells: [] }); p.cells.push([c.c, x, y]);
    }
    for (const { c, cells } of paths.values()) {
      ctx.beginPath(); for (const [s, x, y] of cells) strokePath(ctx, s, x * cw, y * ch, cw, ch);
      ctx.strokeStyle = c.fg; ctx.lineWidth = Math.max(1, this.fs / 11); ctx.globalAlpha = c.o || 1;
      if (c.g && LOOK.glow) { ctx.shadowColor = c.fg; ctx.shadowBlur = 9 * LOOK.glow * breathe * dpr; ctx.stroke(); }
      ctx.stroke(); ctx.shadowBlur = 0; ctx.globalAlpha = 1;
    }
    this.drawFrame(g.frames[0], now, dpr);
    // labels sit on top of the lines, then the text itself, which never glows
    for (let y = 0; y < g.h; y++) {
      const r = g.rows[y]; let x = 0;
      while (x < g.w) {
        const c = r[x]; if (!c || c.c === " " && !c.cut || BOX[c.c]) { x++; continue; }
        if (c.cut) { ctx.fillStyle = c.bg || C.bg; ctx.fillRect(x * cw, y * ch + 1, cw + .4, ch - 2); }
        if (c.c === " ") { x++; continue; }
        let s = c.c, e = x + 1;
        if (c.c < "\x7f" && !c.cut) while (e < g.w && r[e] && r[e].c < "\x7f" && !r[e].cut && r[e].fg === c.fg && !!r[e].b === !!c.b && r[e].o === c.o && !r[e].g === !c.g) { s += r[e].c; e++; }
        ctx.font = (c.b ? "700 " : "") + this.fs + "px " + FONT; ctx.fillStyle = c.fg || C.text; ctx.globalAlpha = c.o || 1; ctx.textBaseline = "middle";
        if (c.g && LOOK.glow) { ctx.shadowColor = c.fg; ctx.shadowBlur = 8 * LOOK.glow * breathe * dpr; }
        if (s.length > 1 || c.c < "\x7f") { ctx.textAlign = "left"; ctx.fillText(s, x * cw, y * ch + ch / 2 + .5); }
        else { ctx.textAlign = "center"; ctx.fillText(s, x * cw + cw / 2, y * ch + ch / 2 + .5); }
        ctx.shadowBlur = 0; ctx.globalAlpha = 1; x = e;
      }
    }
    if (g.cursor) { ctx.fillStyle = this.opt.focused && !this.opt.focused() ? "rgba(236,236,236,.35)" : "#ececec"; ctx.fillRect(g.cursor[0] * cw, g.cursor[1] * ch + 1, Math.max(2, cw * .9), ch - 2); }
  }
  // the one bright frame: it travels to wherever the focus goes
  drawFrame(f, now, dpr) {
    if (!f) { this.frame = null; return; }
    const { cw, ch, ctx } = this, to = [(f.x + .5) * cw, (f.y + .5) * ch, (f.w - 1) * cw, (f.h - 1) * ch], key = to.map(Math.round).join() + f.id;
    if (!this.frame || calm() || this.opt.still) this.frame = { key, to, from: to, at: -1e9 };
    else if (this.frame.key !== key) this.frame = { key, to, from: this.at(now), at: now };
    const [x, y, w, h] = this.at(now), t = calm() || this.opt.still ? .9 : now / 10000 * Math.PI * 2;
    const gr = ctx.createConicGradient(t, x + w / 2, y + h / 2);
    if (LOOK.glow) for (const [o, c] of [[0, "#00b0ff"], [.33, "#ff5e87"], [.66, "#b087ff"], [1, "#00b0ff"]]) gr.addColorStop(o, c); else { gr.addColorStop(0, C.active); gr.addColorStop(1, C.active); }
    ctx.beginPath(); ctx.roundRect(x, y, w, h, 5); ctx.strokeStyle = gr; ctx.lineWidth = Math.max(1.4, this.fs / 8);
    if (LOOK.glow) { ctx.save(); ctx.globalAlpha = .3 * LOOK.glow; ctx.lineWidth = 7 * this.fs / 12; ctx.filter = "blur(" + 4 * this.fs / 12 * dpr + "px)"; ctx.stroke(); ctx.restore(); }
    ctx.stroke();
  }
  at(now) { const f = this.frame, t = Math.min(1, (now - f.at) / 190), e = 1 - Math.pow(1 - t, 3); return f.to.map((v, i) => f.from[i] + (v - f.from[i]) * e); }
}
View.io = new IntersectionObserver(es => es.forEach(e => { e.target._view.seen = e.isIntersecting; e.target._view.dirty = true; }), { rootMargin: "120px" });
function loop(now) {
  for (const v of VIEWS) {
    if (!v.seen || !v.cv.isConnected) continue;
    const moving = v.opt.moving && v.opt.moving(now) || v.frame && now - v.frame.at < 220;
    if (v.dirty || moving || (!v.opt.still && !calm() && now - (v.last || 0) > 60) || (!v.opt.still && now - (v.last || 0) > 1000)) { v.dirty = false; v.last = now; v.draw(now); }
  }
  requestAnimationFrame(loop);
}

// phactory's chrome, drawn by stock Ghostty (spike looks-shader).
//
// The daemon writes numbers into palette entries 16 to 255 (OSC 4): the box of every pane now and
// before, its state, the tab spans, a popup, a sidebar, and when each of them changed. Ghostty hands
// the live palette to shaders as iPalette. Nothing here looks for colours in the picture, so your
// theme, other shaders and what programs print cannot confuse it. Without the magic in entry 16
// (any other window) the picture passes through untouched.
//
// Layout of the entries: src/fx.rs in ph.patch, Fx::words.

#define BASE 16
#define TABS 20
#define PANES 60
const float GEO = 220.0, RING = 260.0, POP = 170.0, SWITCH = 180.0;   // ms, as in fx.rs

int W(int i) { vec3 c = floor(iPalette[BASE + i] * 255.0 + 0.5); return (int(c.r) << 16) | (int(c.g) << 8) | int(c.b); }
float hi12(int w) { return float((w >> 12) & 0xfff); }
float lo12(int w) { return float(w & 0xfff); }
vec4 rectOf(int a, int b) { return vec4(hi12(a), lo12(a), hi12(b), float(b & 0x3ff)); }  // x y w h, in cells

float NOW;                      // the daemon's clock, ms
vec2 CELL, ORG;                 // pixels
bool LIVE, FOCUSED, DARK;
vec3 PAPER;

// ms since a time stamped by the daemon; huge when it is settled (0).
float age(int e16) { return e16 == 0 ? 1e6 : mod(NOW - float(e16 * 4), 262144.0); }
float ease(float a, float d) { float u = 1.0 - clamp(a / d, 0.0, 1.0); return 1.0 - u * u * u * u; }
float easeLate(float a, float d) { float u = 1.0 - clamp((a / d - 0.16) / 0.84, 0.0, 1.0); return 1.0 - u * u * u; }

// Cells to pixels: left, top, right, bottom.
vec4 px(vec4 r) { return vec4(ORG + r.xy * CELL, ORG + (r.xy + r.zw) * CELL); }
// The line of a box runs through the middle of its border cells.
vec4 lineOf(vec4 e) { return e + vec4(CELL * 0.5, -CELL * 0.5); }
bool inside(vec2 p, vec4 e) { return p.x >= e.x && p.y >= e.y && p.x < e.z && p.y < e.w; }
float sdRound(vec2 p, vec4 e, float r) {
    vec2 c = (e.xy + e.zw) * 0.5, h = max((e.zw - e.xy) * 0.5, vec2(0.0));
    r = min(r, min(h.x, h.y));
    vec2 d = abs(p - c) - h + r;
    return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - r;
}
// How far round the box the nearest point of its edge is, 0..1 clockwise from the top left.
float around(vec2 p, vec4 e) {
    vec2 s = max(e.zw - e.xy, vec2(1.0)), q = clamp(p - e.xy, vec2(0.0), s);
    float l = q.x, r = s.x - q.x, t = q.y, b = s.y - q.y, m = min(min(l, r), min(t, b)), a;
    if (m == t) a = q.x;
    else if (m == r) a = s.x + q.y;
    else if (m == b) a = s.x + s.y + (s.x - q.x);
    else a = 2.0 * s.x + s.y + (s.y - q.y);
    return a / (2.0 * (s.x + s.y));
}

vec3 cycle(float k) {           // blue, pink, purple
    vec3 a = vec3(0.10, 0.70, 1.0), b = vec3(1.0, 0.36, 0.56), c = vec3(0.66, 0.50, 1.0);
    k = fract(k) * 3.0;
    if (k < 1.0) return mix(a, b, smoothstep(0.0, 1.0, k));
    if (k < 2.0) return mix(b, c, smoothstep(0.0, 1.0, k - 1.0));
    return mix(c, a, smoothstep(0.0, 1.0, k - 2.0));
}
const vec3 AMBER = vec3(1.0, 0.70, 0.20), GREEN = vec3(0.25, 0.86, 0.50), RED = vec3(1.0, 0.36, 0.36), BLUE = vec3(0.36, 0.66, 1.0);
vec3 stateColor(int s) { return s == 3 ? AMBER : s == 4 ? GREEN : s == 5 ? RED : BLUE; }

// Light on a dark theme adds; on a light theme it becomes ink.
vec3 shine(vec3 base, vec3 c, float a) {
    a = clamp(a, 0.0, 1.0);
    return DARK ? base + c * a * (1.0 - base * 0.6) : mix(base, base * mix(vec3(1.0), c * 0.75, 0.9), a);
}
vec3 ink(vec3 base, vec3 c, float a) { return mix(base, DARK ? c : c * 0.72, clamp(a, 0.0, 1.0)); }

float breathe(float a) {        // 6 s of slow breaths, then steady
    float env = 1.0 - smoothstep(4500.0, 6000.0, a);
    return 1.0 - 0.6 * env * (0.5 + 0.5 * cos(a / 1000.0 * 6.2832 / 1.5 + 3.1416));
}

vec3 src(vec2 p) { return texture(iChannel0, p / iResolution.xy).rgb; }

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec4 rawA = texture(iChannel0, fragCoord / iResolution.xy);
    fragColor = rawA;
    if (W(0) != 0x504802) return;

    vec2 p = fragCoord;
    int hdr = W(2), flags = hdr & 0xff;
    CELL = vec2(float((hdr >> 16) & 0xff), float((hdr >> 8) & 0xff));
    if (CELL.x < 1.0 || CELL.y < 1.0) return;
    bool stamped = (flags & 1) != 0;
    FOCUSED = (flags & 2) != 0;
    LIVE = (flags & 16) != 0;
    bool prefix = (flags & 4) != 0, moving = (flags & 8) != 0;
    NOW = float(W(1)) + (stamped ? (iTime - iTimeCursorChange) * 1000.0 : 0.0);
    vec2 grid = vec2(hi12(W(3)), lo12(W(3)));
    // Where cell 0,0 starts: the window's spare pixels, exact from the cursor when it is a full cell.
    vec2 spare = max(iResolution.xy - grid * CELL, vec2(0.0));
    ORG = vec2(floor(spare.x * 0.5), floor(min(spare.y * 0.5, CELL.x * 0.5)));
    if (abs(iCurrentCursor.z - CELL.x) < 1.5 && abs(iCurrentCursor.w - CELL.y) < 1.5) {
        vec2 c = vec2(iCurrentCursor.x, iCurrentCursor.y - iCurrentCursor.w);
        vec2 o = c - vec2(hi12(W(19)), lo12(W(19))) * CELL;           // the daemon says which cell it is in
        ORG = o.x >= -0.5 && o.y >= -0.5 && o.x <= spare.x + 0.5 && o.y <= spare.y + 0.5 ? o : c - floor((c - ORG) / CELL + 0.5) * CELL;
    }
    PAPER = iBackgroundColor;
    DARK = dot(iBackgroundColor, vec3(0.3, 0.6, 0.1)) < 0.5;
    float drift = float(W(18) >> 8) / 65535.0 + (stamped ? iTime / 9.0 : 0.0);

    int counts = W(4), nPanes = (counts >> 16) & 0xff, nTabs = (counts >> 8) & 0xff;
    int actI = counts & 0xff;
    vec3 col = rawA.rgb;
    float bodyTop = ORG.y + CELL.y, bodyBottom = ORG.y + CELL.y * (grid.y - 1.0);
    bool body = p.y >= bodyTop && p.y < bodyBottom;

    // ---- the popup's backdrop: soft focus behind it ------------------------------------------
    int popw = W(13);
    bool popOpen = (popw & 1) != 0;
    float popAge = age(popw >> 8);
    float popU = popOpen ? ease(popAge, POP) : 1.0 - ease(popAge, POP);
    vec4 popE = px(rectOf(W(11), W(12)));
    bool blurred = popU > 0.01;

    // ---- which pane is here, and which pixel of it -------------------------------------------
    if (body) {
        int sw = W(17);
        float swA = age(sw >> 8);
        vec2 slide = vec2(0.0);
        float fade = 1.0;
        if (swA < SWITCH) {     // a tab switch: the new tab's panes glide in from its side
            float u = ease(swA, SWITCH);
            slide.x = floor((1.0 - u) * 5.0 * CELL.x) * ((sw & 0xff) == 2 ? 1.0 : -1.0);
            fade = mix(0.15, 1.0, u);
        }
        vec2 q = p - slide;
        int hit = -1;
        bool ghost = false;
        vec4 now = vec4(0.0), fin = vec4(0.0);
        ivec2 qc = ivec2(floor((q - ORG) / CELL));
        for (int i = 0; i < 30; i++) {
            if (i >= nPanes) break;
            int o = PANES + i * 6, at = W(o);
            if (!moving && (qc.x < (at >> 12) || qc.y < (at & 0xfff))) continue;   // most panes stop here
            int wh = W(o + 1);
            vec4 n = px(rectOf(at, wh)), r = n;
            float a = moving ? age(W(o + 4) >> 8) : 1e6;
            if (a < GEO) r = floor(mix(px(rectOf(W(o + 2), W(o + 3))), n, ease(a, GEO)) + 0.5);
            if (inside(q, r)) { hit = i; now = r; fin = n; ghost = (wh & 0x800) != 0; break; }
        }
        // the sidebar slides in from the left, its text moving with it
        int sdw = W(16);
        float sdA = age(sdw >> 8);
        vec4 sdE = px(rectOf(W(14), W(15)));
        float sdU = (sdw & 1) != 0 ? ease(sdA, GEO) : 1.0 - ease(sdA, GEO);
        float sdRight = mix(sdE.x, sdE.z, sdU);
        bool sideHere = sdE.z > sdE.x && sdU > 0.0 && p.x < sdRight && hit < 0;

        vec3 paper = PAPER;
        if (sideHere) {
            vec2 s = vec2(p.x + (sdE.z - sdRight), p.y);
            col = (sdw & 1) != 0 ? src(s) : paper;
            float edge = sdRight - p.x;
            col = shine(col, vec3(0.30, 0.34, 0.60), 0.10);           // a faint raised panel
            vec3 ec = cycle(drift + p.y / iResolution.y * 0.5);
            col = ink(col, ec, (1.0 - smoothstep(0.8, 1.8, abs(edge - 2.0))) * 0.55);
            col = shine(col, ec, exp(-edge / 9.0) * 0.14 + (1.0 - sdU) * exp(-edge / 40.0) * 0.5);
        } else if (hit < 0) {
            col = paper;                                             // uncovered while things move
        } else {
            int o = PANES + hit * 6;
            vec2 s = q - now.xy + fin.xy;                             // same pixel of the settled pane
            bool shown = inside(s, fin) && !ghost;
            int label = W(o + 5) & 0xff;
            vec2 c = floor((s - fin.xy) / CELL), n = floor((fin.zw - fin.xy) / CELL + 0.5);
            bool top = c.y < 0.5, bot = c.y > n.y - 1.5, lef = c.x < 0.5, rig = c.x > n.x - 1.5;
            bool lab = top && c.x >= 2.0 && c.x < 2.0 + float(label) && c.x < n.x - 2.0;
            if (!shown) col = paper;
            else if ((top || bot || lef || rig) && !lab) {
                // the cell-drawn line gives way to ours: take the empty part of the same cell
                vec2 f = (s - fin.xy) / CELL - c, g = f;
                if (lef) g.x = f.x * 0.3; else if (rig) g.x = 1.0 - (1.0 - f.x) * 0.3;
                if (top) g.y = f.y * 0.35; else if (bot) g.y = 1.0 - (1.0 - f.y) * 0.35;
                col = src(fin.xy + (c + g) * CELL);
            } else if (blurred) {
                col = vec3(0.0);
                for (int k = 0; k < 12; k++) {
                    float t = float(k) * 2.39996, rr = sqrt(float(k) + 0.5) * 1.5 * popU;
                    col += src(s + vec2(cos(t), sin(t)) * rr);
                }
                col /= 12.0;
            } else col = src(s);
            col = mix(paper, col, fade);
        }

        // ---- lines ---------------------------------------------------------------------------
        // Well inside a pane that stands still only its own light can reach, and deeper than 60
        // pixels none does. Most of the screen stops here, whatever the number of panes.
        vec2 into = hit >= 0 ? min(q - now.xy, now.zw - q) : vec2(0.0);
        float deep = min(into.x, into.y);
        int from_ = 0, to_ = nPanes;
        if (!moving && deep > 12.0) { from_ = hit; to_ = deep > 60.0 + CELL.y ? hit : hit + 1; }
        for (int i = from_; i < 30; i++) {
            if (i >= to_) break;
            int o = PANES + i * 6, at = W(o);
            if (!moving && (qc.x + 1 < (at >> 12) || qc.y + 1 < (at & 0xfff))) continue;
            int nw = W(o + 1);
            if (!moving && (qc.x > (at >> 12) + (nw >> 12) || qc.y > (at & 0xfff) + (nw & 0x3ff))) continue;
            int g = W(o + 4), sv = W(o + 5);
            vec4 r = px(rectOf(at, nw));
            float a = moving ? age(g >> 8) : 1e6;
            if (a < GEO) r = mix(px(rectOf(W(o + 2), W(o + 3))), r, ease(a, GEO));
            if (!inside(q, r + vec4(-10.0, -10.0, 10.0, 10.0))) continue;
            vec4 L = lineOf(r);
            float sd = sdRound(q, L, CELL.x * 0.8), d = abs(sd);
            bool isGhost = (nw & 0x800) != 0;
            if (d > 60.0 && !isGhost) continue;
            bool act = i == actI && FOCUSED;
            int st = (g >> 4) & 0xf, was = g & 0xf;
            float sa = age(sv >> 8);
            vec2 c = floor((q - r.xy) / CELL);
            float open = (c.y < 0.5 && c.x >= 2.0 && c.x < 2.0 + float(sv & 0xff)) && c.x < floor((r.z - r.x) / CELL.x) - 2.0 ? 0.0 : 1.0;
            float hid = hit >= 0 && hit != i ? 0.0 : 1.0;             // under another pane
            open *= hid;
            float quiet = mix(0.15, 1.0, open);                      // light steps back where a label is
            if (isGhost) {                                           // a closing pane: its light goes out
                float u = 1.0 - ease(a, GEO);
                vec3 gc = mix(vec3(0.5, 0.5, 0.62), cycle(drift), 0.5);
                col = shine(col, gc, u * u * ((sd < 0.0 ? 0.10 : 0.0) + exp(-d / 6.0) * 0.6) * hid);
                continue;
            }
            // the quiet line of a pane that is not in front
            if (!act) col = ink(col, DARK ? vec3(0.23, 0.23, 0.29) : vec3(0.75, 0.75, 0.80), (1.0 - smoothstep(0.5, 1.4, d)) * open * fade);
            float per = around(q, L);
            if (st == 3) {                                           // blocked: amber, breathing, leaning in
                float b = breathe(sa), hitA = 1.0 - ease(sa, 700.0);
                col = ink(col, AMBER, (1.0 - smoothstep(0.7, 1.7, d)) * b * open * (act ? 0.0 : 1.0));
                col = shine(col, AMBER, (exp(-d / 5.0) * 0.30 * quiet + exp(-d / 18.0) * 0.12) * b * hid);
                float rip = abs(sdRound(q, L, CELL.x) + hitA * 0.0 + (1.0 - hitA) * 46.0);  // one ripple inward on arrival
                col = shine(col, AMBER, exp(-rip / 5.0) * hitA * 0.45 * hid);
            } else if (st == 4) {                                    // done: a green light runs the edge once
                float u = clamp(sa / 1000.0, 0.0, 1.0), head = u * u * (3.0 - 2.0 * u);
                float lit = sa < 1400.0 ? smoothstep(0.0, 0.02, head - per) * (1.0 - smoothstep(1000.0, 1400.0, sa) * 0.65) : 0.35;
                col = ink(col, GREEN, (1.0 - smoothstep(0.6, 1.6, d)) * lit * open * (act ? 0.0 : 1.0));
                col = shine(col, GREEN, exp(-d / 5.0) * 0.35 * lit * quiet * hid);
                if (sa < 1100.0) { float h = abs(fract(per - head + 0.5) - 0.5); col = shine(col, GREEN, exp(-h * 60.0) * exp(-d / 8.0) * 1.2 * quiet * (1.0 - u * u * u) * hid); }
            } else if (st == 5) {                                    // error: red, two hard blinks
                float k = sa < 600.0 ? 0.5 + 0.5 * cos(sa / 600.0 * 12.566) : 1.0;
                col = ink(col, RED, (1.0 - smoothstep(0.7, 1.7, d)) * k * open * (act ? 0.0 : 1.0));
                col = shine(col, RED, exp(-d / 6.0) * 0.32 * k * quiet * hid);
            } else if (st == 2) {                                    // working: a small light travels the edge
                bool run = LIVE || sa < 900.0;
                if (run) {
                    float h = fract(NOW / 5200.0 - per), t = exp(-h * 14.0);
                    float k = LIVE ? 1.0 : 1.0 - smoothstep(600.0, 900.0, sa);
                    col = shine(col, BLUE, t * exp(-d / 3.5) * 0.85 * k * quiet * hid);
                }
            }
        }

        // ---- the ring round the pane in front, smearing from the last one ----------------------
        if (actI < 30 && FOCUSED && (hit == actI || moving || deep < 30.0 || age(W(7) >> 8) < RING)) {
            int o = PANES + actI * 6;
            vec4 to = px(rectOf(W(o), W(o + 1)));
            float a = age(W(o + 4) >> 8);
            if (a < GEO) to = mix(px(rectOf(W(o + 2), W(o + 3))), to, ease(a, GEO));
            float ra = age(W(7) >> 8);
            vec4 r = to;
            float smear = 0.0;
            if (ra < RING) {
                vec4 from = px(rectOf(W(5), W(6)));
                // edges that lead get there fast, edges that trail catch up: that stretch is the smear
                float f = ease(ra, RING * 0.7), l = easeLate(ra, RING);
                vec4 k = vec4(to.x < from.x ? f : l, to.y < from.y ? f : l, to.z > from.z ? f : l, to.w > from.w ? f : l);
                r = mix(from, to, k);
                smear = 1.0 - easeLate(ra, RING);
            }
            vec4 L = lineOf(r);
            float sd = sdRound(q, L, CELL.x * 0.8), d = abs(sd);
            vec3 rc = cycle(drift + around(q, L));
            int lab = W(o + 5) & 0xff;
            vec2 c = floor((q - to.xy) / CELL);
            float open = ra >= RING * 0.7 && c.y == 0.0 && c.x >= 2.0 && c.x < 2.0 + float(lab) && c.x < floor((to.z - to.x) / CELL.x) - 2.0 ? 0.0 : 1.0;
            float up = prefix ? 1.6 : 1.0;                            // C-a pressed: the ring wakes up
            col = ink(col, rc, (1.0 - smoothstep(0.7 * up, 1.7 * up, d)) * open * fade);
            col = shine(col, rc, (exp(-d / 4.0) * 0.38 * mix(0.15, 1.0, open) + exp(-d / 13.0) * 0.13 * up) * fade);
            if (sd < 0.0) col = shine(col, cycle(drift + (q.x + q.y) / 2600.0), smear * 0.10);   // the travelling pane of light
        }
    } else if (blurred) {
        col = mix(col, col * 0.8, popU);
    }

    // ---- the tab bar -------------------------------------------------------------------------
    if (p.y < bodyTop + 14.0) {
        float base = ORG.y + CELL.y - 1.5;                           // the thin line under the tabs
        bool row = p.y < bodyTop;
        vec4 nw = vec4(hi12(W(8)), 0.0, lo12(W(8)), 1.0), od = vec4(hi12(W(9)), 0.0, lo12(W(9)), 1.0);
        vec4 a = px(nw), b = px(od);
        float ta = age(W(10) >> 8), smear = 0.0;
        if (ta < RING) {
            float f = ease(ta, RING * 0.7), l = easeLate(ta, RING);
            smear = 1.0 - l;
            a = vec4(mix(b.x, a.x, a.x < b.x ? f : l), a.y, mix(b.z, a.z, a.z > b.z ? f : l), a.w);
        }
        for (int i = 0; i < 20; i++) {
            if (i >= nTabs) break;
            vec4 t = px(vec4(hi12(W(TABS + i * 2)), 0.0, lo12(W(TABS + i * 2)), 1.0));
            if (p.x < t.x - 24.0 || p.x > t.z + 24.0) continue;
            int s = W(TABS + i * 2 + 1), st = (s >> 4) & 0xf;
            float sa = age(s >> 8), mid = (t.x + t.z) * 0.5, half_ = (t.z - t.x) * 0.5 - CELL.x;
            float dx = max(abs(p.x - mid) - half_, 0.0), d = length(vec2(dx, p.y - base));
            if (st >= 3 && st <= 5) {
                vec3 sc = stateColor(st);
                float k = st == 3 ? breathe(sa) : 0.75;
                float grow = ease(sa, 420.0);                        // the line opens from the middle
                float dg = length(vec2(max(abs(p.x - mid) - half_ * grow, 0.0), p.y - base));
                col = ink(col, sc, (1.0 - smoothstep(0.8, 1.8, dg)) * k);
                col = shine(col, sc, (exp(-dg / 4.0) * 0.40 + exp(-dg / 11.0) * 0.16) * k);
                if (row) col = shine(col, sc, exp(-sa / 260.0) * 0.55 * step(dx, 0.5));   // one flash
            } else if (st == 2 && LIVE) {
                float h = fract(NOW / 1700.0) * 2.4 - 1.2, x = (p.x - mid) / max(half_, 1.0);
                col = shine(col, BLUE, exp(-abs(x - h) * 5.0) * exp(-abs(p.y - base) / 2.0) * 0.8 * step(abs(x), 1.0));
            }
        }
        vec4 pill = vec4(a.x + 1.0, a.y + 2.0, a.z - 1.0, a.w + 10.0);
        float sp = sdRound(p, pill, 7.0);
        vec3 tc = cycle(drift + (p.x - a.x) / max(a.z - a.x, 1.0) * 0.45);
        if (row) {
            float fill = 1.0 - smoothstep(-0.7, 0.7, sp);
            float v = clamp((p.y - a.y) / CELL.y, 0.0, 1.0);
            col = shine(col, tc, fill * (0.07 + 0.17 * v * v + smear * 0.25));
        }
        float w = max(abs(p.x - (a.x + a.z) * 0.5) - (a.z - a.x) * 0.5 + 6.0, 0.0), d = length(vec2(w, p.y - base));
        float on = FOCUSED ? 1.0 : 0.45;
        col = ink(col, tc, (1.0 - smoothstep(0.8, 1.9, d)) * on);
        col = shine(col, tc, (exp(-d / 3.5) * 0.45 + exp(-d / 12.0) * 0.20 + smear * exp(-d / 20.0) * 0.4) * on);
    }

    // ---- the prefix: a light under the status line -------------------------------------------
    if (prefix && !body && p.y > bodyBottom) col = shine(col, cycle(drift + p.x / iResolution.x), exp(-(p.y - bodyBottom) / 4.0) * 0.5);

    // ---- the popup ---------------------------------------------------------------------------
    if (blurred) {
        col = mix(col, PAPER, 0.50 * popU);
        vec4 full = lineOf(popE);
        vec2 mid = (full.xy + full.zw) * 0.5;
        vec4 e = vec4(mix(mid, full.xy, 0.86 + 0.14 * popU), mix(mid, full.zw, 0.86 + 0.14 * popU));
        float sd = sdRound(p, e, CELL.x * 1.2), d = abs(sd);
        vec3 pc = cycle(drift + 0.33 + around(p, e) * 0.7);
        if (sd < 0.0) {
            vec2 s = p + vec2(0.0, floor((popU - 1.0) * CELL.y * 1.2 + 0.5));   // rises into place, pixels stay sharp
            vec3 inner = PAPER;
            vec4 face = px(rectOf(W(11), W(12)) + vec4(1.0, 1.0, -2.0, -2.0));
            if (popOpen) inner = inside(s, face) ? src(s) : src(face.xy + 2.0);
            else inner = mix(PAPER, pc, 0.06);
            col = mix(col, inner, popOpen ? smoothstep(0.0, 0.6, popU) : popU * 0.8);
        } else {
            if (popOpen && inside(p, popE)) col = PAPER;                // what the popup covers is not in the picture
            col *= DARK ? 1.0 : 1.0 - exp(-sd / 24.0) * 0.18 * popU;
        }
        col = ink(col, pc, (1.0 - smoothstep(0.7, 1.7, d)) * popU);
        col = shine(col, pc, (exp(-d / 5.0) * 0.45 + exp(-max(sd, 0.0) / 26.0) * step(0.0, sd) * 0.22) * popU);
    }
    fragColor = vec4(col, rawA.a);
}

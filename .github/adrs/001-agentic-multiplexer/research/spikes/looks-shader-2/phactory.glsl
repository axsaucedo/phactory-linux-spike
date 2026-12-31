// phactory's chrome, drawn by stock Ghostty (spike looks-shader-2). Dark only.
//
// The daemon writes numbers into palette entries 16 to 255 (OSC 4): the box of every pane now and
// before, its state, the tabs, a popup, the status line, and when each of them changed. Ghostty hands
// the live palette to shaders as iPalette. Nothing here looks for colours in the picture, so your theme,
// other shaders and what programs print cannot confuse it. Without the magic in entry 16 (any other
// window, or ph with the shader switched off) the picture passes through untouched.
//
// Layout of the entries: src/fx.rs in ph.patch, Fx::words. The many styles are here to be compared;
// a real build keeps one of each.

#define BASE 16
#define TABS 24
#define PANES 88
#define SEGS 232
const float GEO = 220.0, RING = 260.0, POP = 170.0, SWITCH = 180.0;   // ms, as in fx.rs
const float TAU = 6.28318;

int W(int i) { vec3 c = floor(iPalette[BASE + i] * 255.0 + 0.5); return (int(c.r) << 16) | (int(c.g) << 8) | int(c.b); }
float hi12(int w) { return float((w >> 12) & 0xfff); }
float lo12(int w) { return float(w & 0xfff); }
vec4 rectOf(int a, int b) { return vec4(hi12(a), lo12(a), hi12(b), float(b & 0x3ff)); }  // x y w h, in cells

float NOW, DRIFT, BARH;         // the daemon's clock, ms; where the colours are in their turn; the tab bar's height
vec2 CELL, ORG;                 // pixels
bool FOCUSED;
vec3 PAPER;
int STYLE, WORK, TITLE, BORDER, STATUS, POPUP;
float LEVEL;                    // the light round what is in front: full while he is active, less at rest
float GLOW, REACH;              // how strong the light round a line is, and how far it goes
vec4 NAME; float NAMEAGE;       // the focused pane's name in its title, in pixels, and since when it is in front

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
float sdSeg(vec2 p, vec2 a, vec2 b) { vec2 d = b - a; return length(p - a - d * clamp(dot(p - a, d) / max(dot(d, d), 1e-4), 0.0, 1.0)); }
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
float aa(float d, float w) { return 1.0 - smoothstep(w - 0.55, w + 0.55, d); }   // a stroke or an edge, one pixel soft
float fall(float d, float s) { return exp(-d / (s * REACH)) * GLOW; }            // light round a line

vec3 cycle(float k) {           // blue, pink, purple
    vec3 a = vec3(0.10, 0.70, 1.0), b = vec3(1.0, 0.36, 0.56), c = vec3(0.66, 0.50, 1.0);
    k = fract(k) * 3.0;
    if (k < 1.0) return mix(a, b, smoothstep(0.0, 1.0, k));
    if (k < 2.0) return mix(b, c, smoothstep(0.0, 1.0, k - 1.0));
    return mix(c, a, smoothstep(0.0, 1.0, k - 2.0));
}
vec3 rainbow(float k) { return 0.70 + 0.30 * cos(TAU * (fract(k) + vec3(0.0, 0.67, 0.33))); }   // every hue, soft
vec3 turning(float x, float wide) { float k = x / wide - DRIFT * 2.0; return TITLE == 1 ? rainbow(k * 0.85) : cycle(k); }
const vec3 AMBER = vec3(1.0, 0.70, 0.20), GREEN = vec3(0.25, 0.86, 0.50), RED = vec3(1.0, 0.36, 0.36), BLUE = vec3(0.36, 0.66, 1.0), HAZE = vec3(0.8, 0.85, 1.0), DARK = vec3(0.03, 0.03, 0.06);
vec3 stateColor(int s) { return s == 3 ? AMBER : s == 4 ? GREEN : s == 5 ? RED : s == 2 ? BLUE : s == 6 ? vec3(0.70, 0.55, 1.0) : vec3(0.54); }

vec3 shine(vec3 base, vec3 c, float a) { a = clamp(a, 0.0, 1.0); return base + c * a * (1.0 - base * 0.6); }
vec3 ink(vec3 base, vec3 c, float a) { return mix(base, c, clamp(a, 0.0, 1.0)); }

float breathe(float a) {        // 6 s of slow breaths, then steady
    float env = 1.0 - smoothstep(4500.0, 6000.0, a);
    return 1.0 - 0.6 * env * (0.5 + 0.5 * cos(a / 1000.0 * TAU / 1.5 + 3.1416));
}
float hash(vec2 p) { return fract(sin(dot(p, vec2(41.3, 289.1))) * 43758.5); }
float noise(float x) { float i = floor(x), f = fract(x); f = f * f * (3.0 - 2.0 * f); return mix(hash(vec2(i, 7.0)), hash(vec2(i + 1.0, 7.0)), f); }

vec3 src(vec2 p) { return texture(iChannel0, p / iResolution.xy).rgb; }
float ink_(vec3 c) { return max(c.r, max(c.g, c.b)); }
// The picture, with the name of the pane in front in the turning colours. The letters keep their shape:
// the daemon draws them at full brightness, so how bright a pixel is says how much letter is in it.
vec3 pane(vec2 s) {
    vec3 c = src(s);
    if (!inside(s, NAME)) return c;
    float on = smoothstep(0.0, 60.0, ease(NAMEAGE, 420.0) * (NAME.z - NAME.x + 60.0) - (s.x - NAME.x));   // it lights up from the left
    return mix(PAPER, mix(vec3(0.72), turning(s.x - NAME.x, CELL.x * 26.0), on), clamp(ink_(c - PAPER) / max(1.0 - ink_(PAPER), 0.1), 0.0, 1.0));
}

// ---- state marks -------------------------------------------------------------------------------------
// The set that draws its own (3): a turning ring, a triangle, a disc with a tick, an empty ring, a cross.
// The other (2) has one dot for all, told apart by colour and by how it moves.
vec3 mark(vec3 col, vec2 p, vec2 mid, float r, int st, float sa, bool dark) {
    vec2 v = p - mid;
    float l = length(v);
    vec3 c = dark ? DARK : stateColor(st);
    if (WORK == 2) {
        float b = 0.5 - 0.5 * cos(NOW / 1700.0 * TAU);
        if (st == 1 || st == 0) return ink(col, c, aa(l, r * 0.34));
        if (st == 2) return shine(ink(col, c, aa(l, r * (0.42 + 0.22 * b)) * (0.55 + 0.45 * b)), c, exp(-max(l - r * 0.5, 0.0) / 3.0) * 0.45 * b);
        if (st == 3 && sa < 6000.0) { float h = fract(sa / 1500.0); col = ink(col, c, aa(abs(l - r * (0.6 + 1.1 * h)), 0.9) * (1.0 - h)); }
        return shine(ink(col, c, aa(l, r * 0.66)), c, exp(-max(l - r * 0.66, 0.0) / 2.5) * 0.35);
    }
    if (st == 2) {
        float d = abs(l - r), t = fract(atan(v.y, v.x) / TAU - NOW / 1300.0);
        col = ink(col, c, aa(d, 1.3) * (0.16 + 0.84 * t * t));
        vec2 h = mid + r * vec2(cos(NOW / 1300.0 * TAU), sin(NOW / 1300.0 * TAU));
        return shine(ink(col, mix(c, dark ? c : vec3(1.0), 0.35), aa(length(p - h), 1.5)), c, exp(-length(p - h) / 3.0) * 0.5);
    }
    float pop = 1.0 + 0.7 * exp(-sa / 130.0) * cos(sa / 60.0);        // it lands with a small bounce
    v /= pop; l /= pop;
    if (st == 3) {
        vec2 q = vec2(abs(v.x), v.y + r * 0.10);
        float d = max(dot(q, vec2(0.866, -0.5)), q.y) - r * 0.36;     // a triangle, its corners rounded
        col = ink(col, c, aa(d, r * 0.16 + 0.6));
        col = ink(col, dark ? vec3(1.0) : vec3(0.10, 0.06, 0.0), aa(sdSeg(v, vec2(0.0, -r * 0.42), vec2(0.0, r * 0.02)), 0.75) + aa(length(v - vec2(0.0, r * 0.32)), 0.85));
        return shine(col, c, exp(-max(d - r * 0.3, 0.0) / 3.5) * 0.35 * breathe(sa));
    }
    if (st == 4) {
        col = ink(col, c, aa(l, r * 1.02));
        return ink(col, dark ? vec3(1.0) : vec3(0.0, 0.12, 0.05), aa(min(sdSeg(v, vec2(-0.42, 0.04) * r, vec2(-0.10, 0.36) * r), sdSeg(v, vec2(-0.10, 0.36) * r, vec2(0.46, -0.32) * r)), 0.85));
    }
    if (st == 5) { vec2 q = abs(v); return ink(col, c, aa(sdSeg(q, vec2(0.0), vec2(r * 0.68)), 1.3)); }
    if (st == 1) return ink(col, c, aa(abs(l - r * 0.72), 0.8));
    return ink(ink(col, c, aa(abs(l - r * 0.9), 0.8)), c, aa(l, 1.4));
}

// ---- the line round a pane ------------------------------------------------------------------------------
// Distance from q to the pane's line in the chosen style. `free` is 1 where its light may fall: never
// in the row of a title, nor past the pane. A title is a gap in the line, not a dimmer piece of it: the
// line ends in two round points, and the light falls off from those.
float edge(vec2 q, vec4 r, vec4 L, vec2 gap, vec2 gap2, out float free) {
    float sd = sdRound(q, L, CELL.x * 0.8), d = abs(sd);
    bool row = q.y < r.y + CELL.y;
    free = sd > 0.0 ? 1.0 - smoothstep(CELL.x * 0.15, CELL.x * 0.5, sd) : 1.0;
    if (BORDER == 4) {          // the line climbs over the title, which sits in a tab of its own
        float b = smoothstep(gap.x - 8.0, gap.x + 8.0, q.x) * (1.0 - smoothstep(gap.y - 8.0, gap.y + 8.0, q.x));
        float b2 = smoothstep(gap.x - 8.0, gap.x + 8.0, q.x + 1.0) * (1.0 - smoothstep(gap.y - 8.0, gap.y + 8.0, q.x + 1.0));
        float up = CELL.y * 0.5 - 2.0, y = L.y - b * up, slope = (b2 - b) * up;
        if (b > 0.0 && q.y < r.y + CELL.y * 2.0) {
            d = min(abs(q.y - y) / sqrt(1.0 + slope * slope), min(abs(L.w - q.y), min(abs(q.x - L.x), abs(L.z - q.x))));
            free = q.y > y + 5.0 && row ? 1.0 - smoothstep(0.0, 3.0, q.y - y - 5.0) * b : 1.0;
        }
        gap = vec2(0.0);
    }
    if (BORDER == 3) d = length(vec2(max(max(L.x - q.x, q.x - L.z), 0.0), q.y - L.y));
    if (BORDER == 2) {          // corners only: how far along from the nearest one
        vec2 k = min(abs(q - L.xy), abs(q - L.zw));
        float arm = CELL.x * 1.5;
        vec2 far = max(k - arm, vec2(0.0));
        d = min(length(vec2(k.x, far.y)), length(vec2(far.x, k.y)));
        if (max(k.x, k.y) < CELL.x * 0.8) d = abs(sd);
    }
    for (int i = 0; i < 2; i++) {
        vec2 g = i == 0 ? gap : gap2;
        if (g.y <= g.x || q.x <= g.x || q.x >= g.y) continue;
        if (abs(q.y - L.y) <= d + 0.5) d = max(d, min(length(q - vec2(g.x, L.y)), length(q - vec2(g.y, L.y))));
        if (row) free *= 1.0 - smoothstep(0.0, CELL.x * 0.8, min(q.x - g.x, g.y - q.x));
    }
    return d;
}
vec2 gapOf(vec4 r, int label) { return vec2(r.x + 2.0 * CELL.x, min(r.x + (2.0 + float(label & 0xff)) * CELL.x, r.z - 2.0 * CELL.x)); }
vec2 noteOf(vec4 r, int note) { return vec2(r.z - (2.0 + float(note & 0xf) * 2.0) * CELL.x, r.z - 2.0 * CELL.x); }

// ---- tab styles --------------------------------------------------------------------------------------
// Each draws one tab that is lit, for the tab in front (the turning colours), and in the state's colour
// for a tab that has news. a: its box in pixels; k: how bright; sm: 1 while it flies from tab to tab, 0
// at rest; on: ms since it arrived. `lead` says it is the one in front.
vec3 tone(bool lead, int st, float u) { return lead ? cycle(DRIFT + u * 0.45) : stateColor(st); }

// The one line of the wave style: how high it stands at x over a tab's box.
float bump(float x, vec4 a) { return smoothstep(a.x - 9.0, a.x + 13.0, x) * (1.0 - smoothstep(a.z - 13.0, a.z + 9.0, x)); }

vec3 tabLit(vec3 col, vec2 p, vec4 a, float k, float sm, float on, bool lead, int st) {
    float w = max(a.z - a.x, 1.0), u = (p.x - a.x) / w, v = clamp((p.y - a.y) / (a.w - a.y), 0.0, 1.0), base = a.w - 4.0;
    vec3 c = tone(lead, st, u);
    if (STYLE == 1) {           // line: a raised tile and a thin line under it
        if (lead) col = shine(col, vec3(1.0), aa(sdRound(p, a + vec4(3.0, 3.0, -3.0, -7.0), 6.0), 0.0) * 0.10);
        float d = length(vec2(max(abs(p.x - (a.x + a.z) * 0.5) - w * 0.5 + 10.0, 0.0), p.y - base));
        col = ink(col, c, aa(d, 1.3) * k);
        return shine(col, c, (fall(d, 3.0) * 0.45 + fall(d, 9.0) * (0.14 + sm * 0.4)) * k);
    }
    if (STYLE == 2) {           // pill: a capsule with the line all round
        vec4 e = a + vec4(3.0, 3.0 + sm * 4.0, -3.0, -3.0 - sm * 4.0);
        float sd = sdRound(p, e, 40.0), d = abs(sd);
        c = tone(lead, st, around(p, e) * 2.2);
        col = shine(col, c, aa(sd, 0.0) * (0.08 + sm * 0.25) * k);
        col = ink(col, c, aa(d, 1.0) * k);
        return shine(col, c, (fall(d, 2.6) * 0.40 + fall(d, 8.0) * 0.12) * k);
    }
    if (STYLE == 3) {           // slant: leaning blocks
        float sk = (p.y - (a.y + a.w) * 0.5) * 0.42;
        vec2 q = vec2(p.x + sk, p.y);
        float e = max(max(a.x + 7.0 - q.x, q.x - a.z + 7.0) * 0.92, max(a.y - q.y, q.y - a.w + 1.0));
        float fill = aa(e, 0.0);
        col = shine(col, c, fill * (lead ? 0.30 + sm * 0.3 : 0.16) * k);
        return ink(col, c, fill * step(a.w - 4.0, p.y) * k);
    }
    if (STYLE == 5) {           // liquid: a filled drop that stretches and thins as it flows
        float thin = sm * 0.34 * (a.w - a.y) * smoothstep(0.0, 0.3, u) * smoothstep(1.0, 0.7, u);
        float boing = on < 520.0 ? sin(on / 520.0 * 9.42) * exp(-on / 160.0) * 2.0 : 0.0;
        vec4 e = a + vec4(3.0 - boing, 3.0 + thin + boing, -3.0 + boing, -3.0 - thin - boing);
        float sd = sdRound(p, e, 40.0);
        col = ink(col, mix(c, vec3(1.0), 0.16 * (1.0 - v)), aa(sd, 0.0) * (lead ? 1.0 : 0.82 * k));
        return shine(col, c, fall(max(sd, 0.0), 4.0) * step(0.0, sd) * 0.35 * k);
    }
    if (STYLE == 6) {           // aurora: a curtain of light that stands on the line and sways
        float rays = 0.35 + 0.65 * noise(p.x / 7.0 + NOW / 900.0) * (0.5 + 0.5 * noise(p.x / 19.0 - NOW / 1500.0 + 40.0)) * 1.6;
        float side = smoothstep(a.x - 4.0, a.x + 18.0, p.x) * (1.0 - smoothstep(a.z - 18.0, a.z + 4.0, p.x));
        col = shine(col, c, side * rays * pow(v, 1.7) * (lead ? 0.75 + sm * 0.5 : 0.5) * k);
        return ink(col, c, side * aa(abs(p.y - a.w + 2.0), 1.0) * k);
    }
    if (STYLE == 7) {           // glass: a tile with a lit upper edge, and a glint when it arrives
        vec4 e = a + vec4(1.0, 2.0, -1.0, -2.0);
        float sd = sdRound(p, e, 8.0), in_ = aa(sd, 0.0);
        col = shine(col, c, in_ * mix(0.34, 0.10, v) * (lead ? 1.0 : 0.7) * k);
        col = shine(col, mix(c, vec3(1.0), 0.45), aa(abs(sd + 0.8), 0.7) * mix(0.95, 0.12, smoothstep(0.0, 0.8, v)) * k);
        float g = (p.x - a.x) + (p.y - a.y) * 0.7 - on / 480.0 * (w + 60.0) + 20.0;
        if (lead && on < 700.0) col = shine(col, vec3(1.0), in_ * exp(-g * g / 130.0) * 0.55);
        return shine(col, c, fall(max(sd, 0.0), 3.0) * step(0.0, sd) * 0.16 * k);
    }
    if (STYLE == 8) {           // lamp: a small bar above the tab and the light it throws down
        float mid = (a.x + a.z) * 0.5, x = abs(p.x - mid), hw = w * 0.27 * (1.0 + sm * 0.8);
        float d = length(vec2(max(x - hw, 0.0), p.y - a.y - 2.5));
        float cone = 1.0 - smoothstep(0.75, 1.05, x / (hw + v * w * 0.20));
        col = shine(col, c, cone * (1.0 - v * 0.85) * 0.42 * k);
        col = ink(col, mix(c, vec3(1.0), 0.25), aa(d, 1.6) * k);
        return shine(col, c, (fall(d, 3.5) * 0.55 + fall(d, 11.0) * 0.25) * k);
    }
    if (STYLE == 9) {           // neon: the letters are the light; the halo comes from their own shape
        if (!inside(p, a)) return col;
        float g = 0.0;
        for (int i = 0; i < 32; i++) { float t = float(i) * 2.39996, r = sqrt(float(i) + 0.5) * 1.6; g += ink_(src(p + vec2(cos(t), sin(t)) * r)) * exp(-r / 7.0); }
        float fl = lead && on < 420.0 ? step(0.35, hash(vec2(floor(on / 42.0), 3.0))) * 0.8 + 0.2 : 1.0;   // it catches, like a tube
        return shine(col, c, g * 0.13 * k * fl);
    }
    if (STYLE == 10) {          // pixels: a little screen of round pixels
        vec2 q = vec2(p.x - a.x, a.w - 2.0 - p.y), id = floor(q / 6.0);
        if (q.y < 0.0 || p.y < a.y + 1.0) return col;
        float dot_ = aa(sdRound(mod(q, 6.0), vec4(0.7, 0.7, 5.3, 5.3), 1.6), 0.0);
        float n = floor(w / 6.0), rim = smoothstep(-1.0, 2.5, min(id.x, n - 1.0 - id.x) + hash(id) * 1.5 - sm * 5.0 * hash(id + 9.0));
        float tw = 0.65 + 0.35 * sin(NOW / 900.0 * (0.6 + hash(id)) + hash(id + 3.0) * TAU);
        float rise = id.y < 0.5 ? 1.0 : id.y < 1.5 ? 0.46 : 0.30 / (id.y * 0.9);
        return ink(col, tone(lead, st, id.x / max(n, 1.0)), dot_ * rim * (id.y < 0.5 ? 1.0 : tw) * rise * k);
    }
    // island: one dark capsule holds all tabs, the one in front is a lit key inside it
    vec4 e = a + vec4(5.0, 10.0, -5.0, -10.0);
    float sd = sdRound(p, e, 40.0), d = abs(sd);
    if (!lead) {
        float x = length(vec2(max(abs(p.x - (a.x + a.z) * 0.5) - w * 0.22, 0.0), p.y - e.w + 3.0));
        return shine(ink(col, c, aa(x, 1.2) * k), c, fall(x, 4.0) * 0.45 * k);
    }
    col = shine(col, c, aa(sd, 0.0) * mix(0.36, 0.16, v) * k);
    col = ink(col, c, aa(d, 0.9) * k);
    return shine(col, c, (fall(d, 3.5) * 0.35 + fall(d, 10.0) * 0.12) * k);
}

vec3 tabBar(vec2 p, int nTabs) {
    float top = ORG.y, bot = ORG.y + BARH;
    vec4 a = vec4(ORG.x + hi12(W(8)) * CELL.x, top, 0.0, bot), b = vec4(ORG.x + hi12(W(9)) * CELL.x, top, 0.0, bot);
    a.z = a.x + lo12(W(8)) * CELL.x; b.z = b.x + lo12(W(9)) * CELL.x;
    float ta = age(W(10) >> 8), sm = 0.0;
    if (ta < RING) {            // the leading edge gets there first, the trailing one catches up
        float f = ease(ta, RING * 0.7), l = easeLate(ta, RING);
        a.x = mix(b.x, a.x, a.x < b.x ? f : l); a.z = mix(b.z, a.z, a.z > b.z ? f : l);
        sm = 1.0 - l;
    }
    int actI = W(10) & 0xff;
    float ga = age(W(16) >> 8), gu = ease(ga, GEO);
    vec3 col = PAPER, text = vec3(0.0);
    float cov = 0.0, wave = 0.0, last = 0.0;
    vec3 waveC = vec3(0.0);
    float up = (BARH - CELL.y) * 0.5;                                // letters stand in the middle of a taller bar
    vec4 markAt = vec4(0.0); float markAge = 1e6; bool markDark = false;
    // which tab is here, and the light of every tab that is not in front
    for (int i = 0; i < 16; i++) {
        if (i >= nTabs) break;
        int nw = W(TABS + i * 4), ow = W(TABS + i * 4 + 1), s = W(TABS + i * 4 + 2), marks = W(TABS + i * 4 + 3), st = (s >> 4) & 0xf;
        vec2 n = vec2(hi12(nw), lo12(nw)), r = ga < GEO ? mix(vec2(hi12(ow), lo12(ow)), n, gu) : n;
        vec4 t = vec4(ORG.x + r.x * CELL.x, top, ORG.x + (r.x + r.y) * CELL.x, bot);
        last = max(last, t.z);
        float sa = age(s >> 8);
        bool news = st >= 3 && st <= 5;
        float k = st == 3 ? breathe(sa) : st == 5 && sa < 600.0 ? 0.5 + 0.5 * cos(sa / 600.0 * 12.566) : 0.8;
        if (news && i != actI && STYLE == 4) { float h = bump(p.x, t) * 0.17 * (st == 3 ? 0.55 + 0.45 * k : 1.0) * ease(sa, 420.0); wave += h; waveC += stateColor(st) * h * 6.0 * k; }
        if (p.x < t.x - 24.0 || p.x > t.z + 24.0) continue;
        if (i != actI) {        // what a tab at rest looks like
            float e = sdRound(p, t + vec4(2.0, 3.0, -2.0, -3.0), 7.0);
            if (STYLE == 2) col = ink(col, vec3(0.17, 0.17, 0.21), aa(abs(sdRound(p, t + vec4(3.0, 3.0, -3.0, -3.0), 40.0)), 0.7));
            if (STYLE == 3) { float x = p.x + (p.y - (top + bot) * 0.5) * 0.42; col = shine(col, vec3(1.0), aa(max(max(t.x + 7.0 - x, x - t.z + 7.0) * 0.92, p.y - bot + 1.0), 0.0) * 0.07); }
            if (STYLE == 7) { col = shine(col, HAZE, aa(e, 0.0) * 0.07); col = shine(col, HAZE, aa(abs(e + 0.8), 0.6) * 0.16 * (1.0 - smoothstep(0.1, 0.7, (p.y - top) / BARH))); }
            if (STYLE == 10) { vec2 q = vec2(p.x - t.x, bot - 2.0 - p.y); if (inside(p, t) && q.y >= 0.0 && q.y < 6.0) col = ink(col, vec3(0.15, 0.15, 0.19), aa(sdRound(mod(q, 6.0), vec4(0.7, 0.7, 5.3, 5.3), 1.6), 0.0)); }
            if (news && STYLE != 4) {
                vec4 grow = t; float g = ease(sa, 420.0), m = (t.x + t.z) * 0.5;      // it opens from the middle
                grow.x = mix(m, t.x, g); grow.z = mix(m, t.z, g);
                col = tabLit(col, p, grow, k, 0.0, 1e6, false, st);
                if (sa < 900.0) col = shine(col, stateColor(st), aa(sdRound(p, t + vec4(3.0, 3.0, -3.0, -3.0), 40.0), 0.0) * exp(-sa / 220.0) * 0.45);   // one flash
            }
        }
        if (!inside(p, t)) continue;
        vec2 q = vec2(p.x - t.x + ORG.x + n.x * CELL.x, p.y - up);    // this tab's letters, moving with it
        if (q.y < top || q.y >= top + CELL.y) continue;
        vec3 c = src(q);
        cov = clamp(ink_(c - PAPER) * 1.12, 0.0, 1.0);
        text = c / max(ink_(c), 0.05) * min(ink_(c) * 1.4, 1.0);
        float x = (q.x - ORG.x) / CELL.x;
        bool dark = STYLE == 5 && (i == actI || news);
        if (dark) text = DARK;
        else if (i == actI && x >= hi12(W(21)) && x < lo12(W(21))) {
            text = turning(q.x - ORG.x - hi12(W(21)) * CELL.x, CELL.x * 14.0);
            if (STYLE == 9) text = mix(text, vec3(1.0), 0.55);
        } else if (WORK == 5 && st == 2) {                            // working, on the tab only: a sheen over its name
            float h = fract(NOW / 2100.0) * 2.0 - 0.5, y = (p.x - t.x) / (t.z - t.x);
            text = mix(text, vec3(0.75, 0.90, 1.0), exp(-(y - h) * (y - h) * 22.0));
        }
        float from = n.x + n.y - 3.0 - floor(x);                      // cells from the last mark
        int m = from >= 0.0 && from < 8.0 ? (marks >> (3 * int(from))) & 7 : 0;
        if (m != 0 && (WORK == 2 || WORK == 3)) {
            cov = 0.0;
            markAt = vec4(t.x + (floor(x) + 0.5 - n.x) * CELL.x, (top + bot) * 0.5, float(m), 0.0); markAge = m == st ? sa : 1e6; markDark = dark;
        }
    }
    int gw = W(20);
    if (gw != 0) {              // a tab that closed: its light goes out while the others move up
        vec4 t = vec4(ORG.x + hi12(gw) * CELL.x, top, 0.0, bot); t.z = t.x + lo12(gw) * CELL.x * (1.0 - gu);
        col = shine(col, mix(vec3(0.6), cycle(DRIFT), 0.6), aa(sdRound(p, t + vec4(2.0, 3.0, -2.0, -3.0), 7.0), 0.0) * (1.0 - gu) * 0.5);
    }
    if (STYLE == 11) {          // the capsule the island's keys sit in
        float sd = sdRound(p, vec4(ORG.x + CELL.x * 0.6, top + 5.0, last + CELL.x * 0.4, bot - 5.0), 40.0);
        col = shine(col, HAZE, aa(sd, 0.0) * 0.075);
        col = shine(col, HAZE, aa(abs(sd), 0.7) * 0.16);
    }
    float on = FOCUSED ? 1.0 : 0.45;
    GLOW *= LEVEL;
    if (STYLE == 4) {           // wave: one line under all tabs that rises over the one in front
        float h = bump(p.x, a) * (1.0 - sm * 0.25), hh = bump(p.x + 1.0, a) * (1.0 - sm * 0.25), u = (p.x - a.x) / (a.z - a.x);
        vec3 c = cycle(DRIFT + u * 0.45);
        float w = clamp(wave * 8.0, 0.0, 1.0), all = max(h, wave), slope = abs(hh - h) * (BARH - 7.0);
        float y = bot - 3.0 - all * (BARH - 7.0), d = abs(p.y - y) / sqrt(1.0 + slope * slope);
        float near = exp(-max(abs(p.x - (a.x + a.z) * 0.5) - (a.z - a.x) * 0.5, 0.0) / 46.0);
        waveC /= max(wave * 6.0, 0.01);
        vec3 lc = mix(mix(vec3(0.20, 0.20, 0.25), c, near * on), waveC, w * (1.0 - h));
        if (p.y > y) col = shine(col, mix(c, waveC, w * (1.0 - h)), max(h, w * 0.7) * mix(0.22, 0.04, (p.y - y) / BARH) * on);
        col = ink(col, lc, aa(d, 1.1));
        col = shine(col, lc, (fall(d, 3.0) * 0.40 + fall(d, 9.0) * 0.12) * max(near * on, w));
    } else col = tabLit(col, p, a, on, sm, ta, true, 0);
    col = mix(col, text, cov);
    if (markAt.z > 0.0) col = mark(col, p, markAt.xy, CELL.x * 0.34, int(markAt.z), markAge, markDark);
    return col;
}

// ---- the status line ------------------------------------------------------------------------------------
vec3 statusBar(vec3 raw, vec2 p, float top) {
    float bot = top + CELL.y;
    if (STATUS == 1) return raw;
    float cov = clamp(ink_(raw - PAPER) * 1.1, 0.0, 1.0);
    vec3 under = PAPER;
    for (int i = 0; i < 8; i++) {
        int s = W(SEGS + i), kind = (s >> 4) & 7;
        if (kind == 0) break;
        float x = ORG.x + float((s >> 14) & 0x3ff) * CELL.x, w = float((s >> 7) & 0x7f) * CELL.x, val = float(s & 0xf) / 15.0;
        vec4 e = vec4(x + 3.0, top + 4.0, x + w - 3.0, bot - 4.0);
        float sd = sdRound(p, e, 9.0);
        vec3 c = kind == 6 ? cycle(DRIFT + (p.x - x) / w * 0.4) : stateColor(kind);
        if (STATUS == 3) {      // almost hidden: only news gets a light, on the window's lower edge
            float d = length(vec2(max(abs(p.x - x - w * 0.5) - w * 0.5 + 8.0, 0.0), p.y - bot + 2.0));
            if (kind >= 3) under = shine(ink(under, c, aa(d, 1.2)), c, fall(d, 4.0) * 0.5);
            continue;
        }
        if (kind == 1) {        // a key cap: lit from above, a lip below
            under = shine(under, HAZE, aa(sd, 0.0) * mix(0.17, 0.09, (p.y - top) / CELL.y));
            under = ink(under, vec3(0.04, 0.04, 0.05), aa(abs(sd), 0.7) * smoothstep(bot - 9.0, bot - 5.0, p.y) * 0.9);
        } else if (kind == 2) { // usage: the capsule fills up
            vec3 f = mix(vec3(0.36, 0.62, 0.95), AMBER, smoothstep(0.6, 0.95, val));
            under = shine(under, HAZE, aa(sd, 0.0) * 0.09);
            under = ink(under, f * 0.42, aa(sd, 0.0) * (1.0 - smoothstep(-0.8, 0.8, p.x - e.x - (e.z - e.x) * val)));
        } else {
            under = ink(under, c * 0.26, aa(sd, 0.0));
            under = ink(under, c, aa(abs(sd), 0.7) * 0.55);
            under = shine(under, c, fall(max(sd, 0.0), 3.0) * step(0.0, sd) * 0.25);
        }
    }
    return mix(under, raw / max(cov, 0.05), cov);
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec4 rawA = texture(iChannel0, fragCoord / iResolution.xy);
    fragColor = rawA;
    if (W(0) != 0x504803) return;

    vec2 p = fragCoord;
    int hdr = W(2), flags = hdr & 0xff, knobs = W(15), more = W(23), counts = W(4);
    CELL = vec2(float((hdr >> 16) & 0xff), float((hdr >> 8) & 0xff));
    vec2 grid = vec2(hi12(W(3)), lo12(W(3))), win = vec2(hi12(W(22)), lo12(W(22)));
    int nPanes = (counts >> 16) & 0xff, nTabs = (counts >> 8) & 0xff, actI = counts & 0xff;
    vec2 spare = iResolution.xy - win * CELL;
    // Numbers that do not fit this window (not all here yet, or a font just changed): show the plain
    // picture rather than hide a pane behind a wrong guess.
    if (CELL.x < 4.0 || CELL.y < 4.0 || nPanes < 1 || nTabs < 1 || spare.x < -0.4 * iResolution.x || spare.y < -0.4 * iResolution.y || spare.x > 200.0 + CELL.x || spare.y > 200.0 + CELL.y) return;
    spare = max(spare, vec2(0.0));   // a window just made smaller still shows the old layout, cut off, until ph draws again
    FOCUSED = (flags & 2) != 0;
    bool prefix = (flags & 4) != 0, moving = (flags & 8) != 0;
    NOW = float(W(1));
    DRIFT = float(W(18) >> 8) / 65535.0; LEVEL = mix(0.55, 1.0, float(W(18) & 0xff) / 255.0);
    STYLE = (knobs >> 12) & 0xf; WORK = (knobs >> 8) & 0xf; TITLE = (knobs >> 4) & 0xf;
    BORDER = (more >> 20) & 0xf; STATUS = (more >> 16) & 0xf; POPUP = (more >> 12) & 0xf;
    int gl = (more >> 8) & 0xf;
    GLOW = gl == 0 ? 0.0 : gl == 1 ? 0.5 : gl == 2 ? 1.0 : 1.8; REACH = gl == 1 ? 0.7 : gl == 3 ? 1.7 : 1.0;
    BARH = float(knobs & 0xf) * CELL.y;
    // Where cell 0,0 starts: the window's spare pixels, exact from the cursor when it is a full cell.
    ORG = vec2(floor(spare.x * 0.5), floor(min(spare.y * 0.5, CELL.x * 0.5)));
    if (abs(iCurrentCursor.z - CELL.x) < 1.5 && abs(iCurrentCursor.w - CELL.y) < 1.5) {
        vec2 c = vec2(iCurrentCursor.x, iCurrentCursor.y - iCurrentCursor.w);
        vec2 o = c - vec2(hi12(W(19)), lo12(W(19))) * CELL;           // the daemon says which cell it is in
        ORG = o.x >= -0.5 && o.y >= -0.5 && o.x <= spare.x + 0.5 && o.y <= spare.y + 0.5 ? o : c - floor((c - ORG) / CELL + 0.5) * CELL;
    }
    PAPER = iBackgroundColor;

    vec3 col = rawA.rgb;
    float bodyTop = ORG.y + BARH, bodyBottom = ORG.y + CELL.y * (grid.y - 1.0);
    bool wide = p.x >= ORG.x && p.x < ORG.x + grid.x * CELL.x, body = p.y >= bodyTop && p.y < bodyBottom && wide;
    NAME = vec4(0.0); NAMEAGE = 1e6;
    if (actI < 24 && FOCUSED && lo12(W(14)) > hi12(W(14))) {
        float y = ORG.y + lo12(W(PANES + actI * 6)) * CELL.y;
        NAME = vec4(ORG.x + hi12(W(14)) * CELL.x, y, ORG.x + lo12(W(14)) * CELL.x, y + CELL.y);
        NAMEAGE = age(W(7) >> 8);
    }

    // ---- the popup's backdrop: soft focus behind it, or only dark, or nothing -------------------
    int popw = W(13);
    bool popOpen = (popw & 1) != 0;
    float popAge = age(popw >> 8);
    float popU = popOpen ? ease(popAge, POP) : 1.0 - ease(popAge, POP);
    vec4 popE = px(rectOf(W(11), W(12)));
    bool popup = popU > 0.01, blurred = popup && POPUP == 1;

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
        for (int i = 0; i < 24; i++) {
            if (i >= nPanes) break;
            int o = PANES + i * 6, at = W(o);
            if (!moving && (qc.x < (at >> 12) || qc.y < (at & 0xfff))) continue;   // most panes stop here
            int wh = W(o + 1);
            vec4 n = px(rectOf(at, wh)), r = n;
            float a = moving ? age(W(o + 4) >> 8) : 1e6;
            if (a < GEO) r = floor(mix(px(rectOf(W(o + 2), W(o + 3))), n, ease(a, GEO)) + 0.5);
            if (inside(q, r)) { hit = i; now = r; fin = n; ghost = (wh & 0x800) != 0; break; }
        }
        if (hit < 0) col = moving ? PAPER : rawA.rgb;                // uncovered while things move; at rest, never hide a cell
        else {
            int o = PANES + hit * 6, sb = W(o + 4), sv = W(o + 5), st = (sb >> 4) & 0xf;
            vec2 s = q - now.xy + fin.xy;                             // same pixel of the settled pane
            bool shown = inside(s, fin) && !ghost;
            float label = float(sv & 0xff), note = float(sb & 0xf) * 2.0;
            vec2 c = floor((s - fin.xy) / CELL), n = floor((fin.zw - fin.xy) / CELL + 0.5);
            bool top = c.y < 0.5, rim = top || c.y > n.y - 1.5 || c.x < 0.5 || c.x > n.x - 1.5;
            bool lab = top && c.x < n.x - 2.0 && ((c.x >= 2.0 && c.x < 2.0 + label) || c.x >= n.x - 2.0 - note);
            if (!shown || (rim && !lab)) col = PAPER;                 // the cell-drawn line gives way to ours
            else if (blurred) {
                col = vec3(0.0);
                for (int k = 0; k < 12; k++) {
                    float t = float(k) * 2.39996, rr = sqrt(float(k) + 0.5) * 1.5 * popU;
                    col += src(s + vec2(cos(t), sin(t)) * rr);
                }
                col /= 12.0;
            } else col = pane(s);
            if (shown && lab && !blurred && st >= 1 && st <= 5 && label > 16.0) {   // the state, in the title
                float sa = age(sv >> 8);
                if ((WORK == 2 || WORK == 3) && c.x >= 8.0 && c.x < 11.0) {
                    if (c.x == 9.0) col = PAPER;
                    col = mark(col, s, fin.xy + vec2(9.5, 0.5) * CELL, CELL.x * 0.44, st, sa, false);
                }
                if (WORK == 4 && c.x >= 8.0) {                        // a badge round the mark and the word
                    float word = st == 1 || st == 4 ? 4.0 : st == 5 ? 5.0 : 7.0;
                    vec4 e = vec4(fin.xy + vec2(8.35, 0.0) * CELL + vec2(0.0, 3.0), fin.xy + vec2(11.6 + word, 1.0) * CELL - vec2(0.0, 3.0));
                    float sd = sdRound(s, e, 40.0), cv = ink_(col);
                    vec3 sc = stateColor(st), bg = ink(PAPER, sc * (st == 3 ? 0.30 * breathe(sa) + 0.05 : st == 1 ? 0.14 : 0.24), aa(sd, 0.0));
                    if (st == 2) { float h = fract(NOW / 2300.0 + float(hit) * 0.21) * 2.2 - 0.6, x = (s.x - e.x) / (e.z - e.x) + (s.y - e.y) * 0.006; bg = shine(bg, sc, aa(sd, 0.0) * exp(-(x - h) * (x - h) * 24.0) * 0.42); }
                    if (sd < 1.0) col = mix(bg, col / max(cv, 0.05), cv);
                }
            }
            col = mix(PAPER, col, fade);
        }

        // ---- lines ---------------------------------------------------------------------------
        // Well inside a pane that stands still only its own light can reach, and deeper than 60
        // pixels none does. Most of the screen stops here, whatever the number of panes.
        vec2 into = hit >= 0 ? min(q - now.xy, now.zw - q) : vec2(0.0);
        float deep = min(into.x, into.y), free;
        int from_ = 0, to_ = nPanes;
        if (hit >= 0) { from_ = hit; to_ = deep > 60.0 + CELL.y ? hit : hit + 1; }   // light stays in its own pane
        for (int i = from_; i < 24; i++) {
            if (i >= to_) break;
            int o = PANES + i * 6, nw = W(o + 1), g = W(o + 4), sv = W(o + 5);
            vec4 r = px(rectOf(W(o), nw));
            float a = moving ? age(g >> 8) : 1e6;
            if (a < GEO) r = mix(px(rectOf(W(o + 2), W(o + 3))), r, ease(a, GEO));
            if (!inside(q, r)) continue;
            vec4 L = lineOf(r);
            float d = edge(q, r, L, gapOf(r, sv), noteOf(r, g), free), sd = sdRound(q, L, CELL.x * 0.8);
            if ((nw & 0x800) != 0) {                                 // a closing pane: its light goes out
                float u = 1.0 - ease(a, GEO);
                vec3 gc = mix(vec3(0.5, 0.5, 0.62), cycle(DRIFT), 0.5);
                col = shine(col, gc, u * u * ((sd < 0.0 ? 0.10 : 0.0) + exp(-d / 6.0) * 0.6));
                continue;
            }
            if (d > 60.0) continue;
            bool act = i == actI && FOCUSED;
            int st = (g >> 4) & 0xf;
            float sa = age(sv >> 8);
            if (!act && BORDER != 5) col = ink(col, vec3(0.23, 0.23, 0.29), aa(d, 0.95) * free * fade);   // the quiet line
            float per = around(q, L), mine = act ? 0.0 : 1.0, calm = act ? 0.2 : 1.0;   // in front, the ring has the line; the title says the state
            if (st == 3) {                                           // blocked: amber, breathing, leaning in
                float b = breathe(sa), hitA = 1.0 - ease(sa, 700.0);
                col = ink(col, AMBER, aa(d, 1.2) * b * mine * free);
                col = shine(col, AMBER, (fall(d, 5.0) * 0.30 + fall(d, 18.0) * 0.10) * b * free * calm);
                float rip = abs(sd + (1.0 - hitA) * 46.0);           // one ripple inward on arrival
                col = shine(col, AMBER, exp(-rip / 5.0) * hitA * 0.45 * free);
            } else if (st == 4) {                                    // done: a green light runs the edge once
                float u = clamp(sa / 1200.0, 0.0, 1.0), head = u * u * (3.0 - 2.0 * u);
                float lit = sa < 1600.0 ? smoothstep(0.0, 0.02, head - per) * (1.0 - smoothstep(1200.0, 1600.0, sa) * 0.45) : 0.55;
                col = ink(col, GREEN, aa(d, 1.05) * lit * mine * free);
                col = shine(col, GREEN, fall(d, 5.0) * 0.28 * lit * free * calm);
                if (sa < 1300.0) { float h = abs(fract(per - head + 0.5) - 0.5); col = shine(col, GREEN, exp(-h * 60.0) * exp(-d / 8.0) * 1.2 * (1.0 - u * u * u) * free); }
            } else if (st == 5) {                                    // error: red, two hard blinks
                float k = sa < 600.0 ? 0.5 + 0.5 * cos(sa / 600.0 * 12.566) : 1.0;
                col = ink(col, RED, aa(d, 1.2) * k * mine * free);
                col = shine(col, RED, fall(d, 6.0) * 0.32 * k * free * calm);
            } else if (st == 2 && WORK == 1) {                       // working, a light going round and round
                float h = fract(NOW / 5200.0 - per + float(i) * 0.37), t = exp(-h * 9.0);
                col = ink(col, BLUE, aa(d, 1.1) * t * mine * free);
                col = shine(col, BLUE, t * exp(-d / 4.5) * 0.75 * free);
            } else if (st == 2 && WORK == 2) {                       // working, the line breathes with the dot
                float b = 0.5 - 0.5 * cos(NOW / 3400.0 * TAU);
                col = ink(col, BLUE, aa(d, 1.0) * (0.10 + 0.70 * b) * mine * free);
                col = shine(col, BLUE, fall(d, 6.0) * 0.24 * b * free);
            }
        }

        // ---- the ring round the pane in front, smearing from the last one ----------------------
        float ra = age(W(7) >> 8);
        if (actI < 24 && FOCUSED && (moving || ra < RING || (hit == actI && deep < 60.0 + CELL.y))) {
            int o = PANES + actI * 6;
            vec4 to = px(rectOf(W(o), W(o + 1)));
            float a = age(W(o + 4) >> 8);
            if (a < GEO) to = mix(px(rectOf(W(o + 2), W(o + 3))), to, ease(a, GEO));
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
            float d = edge(q, r, L, gapOf(to, W(o + 5)), noteOf(to, W(o + 4)), free);
            // while it flies over other panes, their titles stay clear too
            if (hit >= 0 && hit != actI && q.y < now.y + CELL.y) { vec2 g = gapOf(now, W(PANES + hit * 6 + 5)); free *= 1.0 - smoothstep(0.0, CELL.x * 0.8, min(q.x - g.x, g.y - q.x)); }
            vec3 rc = cycle(DRIFT + around(q, L));
            float up = prefix ? 1.6 : 1.0;                            // C-a pressed: the ring wakes up
            col = ink(col, rc, aa(d, (BORDER == 2 || BORDER == 3 ? 1.5 : 1.2) * up) * free * fade);
            col = shine(col, rc, (fall(d, 4.0) * 0.38 + fall(d, 13.0) * 0.13 * up) * free * fade * LEVEL);
            if (inside(q, L)) col = shine(col, cycle(DRIFT + (q.x + q.y) / 2600.0), smear * 0.10);   // the travelling pane of light
        }
    } else if (wide && p.y >= ORG.y && p.y < bodyTop) col = tabBar(p, nTabs);
    else if (wide && p.y >= bodyBottom && p.y < bodyBottom + CELL.y) col = statusBar(col, p, bodyBottom);

    // ---- the prefix: a light under the status line -------------------------------------------
    if (prefix && p.y > bodyBottom) col = shine(col, cycle(DRIFT + p.x / iResolution.x), exp(-(p.y - bodyBottom) / 4.0) * 0.5);

    // ---- the popup ---------------------------------------------------------------------------
    if (popup) {
        if (POPUP == 1) col = mix(col, PAPER, 0.50 * popU);
        if (POPUP == 3) col = mix(col, PAPER, 0.72 * popU);
        vec4 full = lineOf(popE), e = full;
        vec2 mid = (full.xy + full.zw) * 0.5, s = p;
        if (POPUP == 1) {                                             // lift: it rises into place and settles
            e = vec4(mix(mid, full.xy, 0.86 + 0.14 * popU), mix(mid, full.zw, 0.86 + 0.14 * popU));
            s.y += floor((popU - 1.0) * CELL.y * 1.2 + 0.5);          // whole pixels, so letters stay sharp
        } else if (POPUP == 2) {                                      // sheet: it unrolls from its upper edge
            e.w = floor(mix(full.y + 6.0, full.w, popU) + 0.5);
            s.y += floor(full.w + 0.5) - e.w;
        } else {                                                      // spot: a point of light that opens
            float w = popOpen ? ease(popAge, POP * 0.8) : popU;
            e = vec4(mix(mid.x, full.x, w), mix(mid.y - 2.0, full.y, popU * popU), mix(mid.x, full.z, w), mix(mid.y + 2.0, full.w, popU * popU));
        }
        float sd = sdRound(p, e, CELL.x * (POPUP == 2 ? 0.6 : 1.2)), d = abs(sd);
        vec3 pc = cycle(DRIFT + 0.33 + around(p, e) * 0.7), face0 = vec3(0.070, 0.070, 0.102);
        vec4 face = px(rectOf(W(11), W(12)) + vec4(1.0, 1.0, -2.0, -2.0));
        if (sd < 0.0) {
            vec3 inner = popOpen && inside(s, face) ? src(s) : popOpen ? face0 : mix(PAPER, pc, 0.06);
            col = mix(col, inner, POPUP == 1 ? (popOpen ? smoothstep(0.0, 0.6, popU) : popU * 0.8) : 1.0);
            if (POPUP == 3) col = shine(col, pc, (1.0 - popU) * 0.5);
        } else if (popOpen && inside(p, popE)) col = PAPER;           // what the popup covers is not in the picture
        if (POPUP == 1) {
            col = ink(col, pc, aa(d, 1.2) * popU);
            col = shine(col, pc, (fall(d, 5.0) * 0.45 + fall(max(sd, 0.0), 26.0) * step(0.0, sd) * 0.22) * popU);
        } else if (POPUP == 2) {                                      // one bright line where it hangs, a grey hairline round the rest
            col = ink(col, vec3(0.30, 0.30, 0.38), aa(d, 0.8));
            float t = length(vec2(max(abs(p.x - mid.x) - (full.z - full.x) * 0.5 + 8.0, 0.0), p.y - full.y));
            col = shine(ink(col, pc, aa(t, 1.6)), pc, fall(t, 6.0) * 0.4 * popU);
        } else col = shine(col, pc, step(0.0, sd) * (fall(max(sd, 0.0), 34.0) * 0.42 + fall(max(sd, 0.0), 7.0) * 0.25) * popU);   // no line, only its light on the screen behind
    }
    fragColor = vec4(col, rawA.a);
}

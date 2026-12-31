// phactory chrome shader for stock Ghostty (spike).
//
// Two inputs from the client, both invisible without this shader:
//  1. Key colours. The client draws chrome (active border, tab marks, popup frame) in reserved
//     true colours and sanitises pane text so it never uses them. We find them by exact colour.
//  2. Palette entries 248-254 (set with OSC 4) carry numbers: where the cursor is parked, the old
//     and new rect of the focused pane, a popup rect, a duration. Ghostty exposes the live palette
//     as iPalette. The animation clock is iTimeCursorChange: the client nudges the cursor colour
//     (OSC 12) at the moment of a change, which stamps that time.

const vec3 K_ACTIVE  = vec3(43.0, 183.0, 253.0);
const vec3 K_BLOCKED = vec3(251.0, 183.0, 41.0);
const vec3 K_DONE    = vec3(41.0, 201.0, 121.0);
const vec3 K_POPUP   = vec3(197.0, 141.0, 251.0);
const vec3 GREY      = vec3(88.0, 88.0, 92.0) / 255.0;

// Feature switches, so one file can be measured piece by piece.
#define GLOW 1          // halo around keyed chrome only (text stays crisp)
#define CYCLE 1         // active border colour drifts blue -> pink -> purple
#define PULSE 1         // blocked mark breathes
#define MOTION 1        // animated frame between old and new pane rect (palette channel)
#define POPUP_FX 1      // popup scale-in, backdrop blur
#define FOCUS_DIM 0     // dim everything outside the focused pane
// #define DEBUG_GRID    // draw the cursor corner, grid origin and focused rect

vec3 P(int i) { return floor(iPalette[i] * 255.0 + 0.5); }
// Ghostty hands the shader colours in its blending space: on macOS (alpha-blending = native) that
// is Display P3, so a program's sRGB #2bb7fd arrives as different numbers. Convert our keys the same
// way. Set KEY_SPACE 0 on Linux or with window-colorspace = display-p3.
#define KEY_SPACE 1
float lin(float x) { return x <= 0.04045 ? x / 12.92 : pow((x + 0.055) / 1.055, 2.4); }
float enc(float x) { return x <= 0.0031308 ? 12.92 * x : 1.055 * pow(x, 1.0 / 2.4) - 0.055; }
vec3 keyToTexture(vec3 srgb255) {
#if KEY_SPACE == 1
    vec3 c = vec3(lin(srgb255.r / 255.0), lin(srgb255.g / 255.0), lin(srgb255.b / 255.0));
    vec3 p3 = mat3(0.8225, 0.0332, 0.0171, 0.1774, 0.9669, 0.0724, 0.0, 0.0, 0.9108) * c;
    return vec3(enc(p3.r), enc(p3.g), enc(p3.b)) * 255.0;
#else
    return srgb255;
#endif
}
bool near(vec3 c, vec3 k) { vec3 d = abs(c * 255.0 - k); return max(d.x, max(d.y, d.z)) < 1.6; }
bool isKey(vec3 c, vec3 k) { return near(c, keyToTexture(k)); }
// The same keys already converted (Display P3), so the 16-tap halo loop does no pow() calls.
#if KEY_SPACE == 1
const vec3 T_ACTIVE = vec3(90.7, 180.4, 246.9), T_BLOCKED = vec3(240.7, 185.8, 75.3), T_DONE = vec3(97.9, 198.1, 128.3), T_POPUP = vec3(188.6, 143.3, 244.3);
#else
const vec3 T_ACTIVE = K_ACTIVE, T_BLOCKED = K_BLOCKED, T_DONE = K_DONE, T_POPUP = K_POPUP;
#endif

vec3 cycle(float phase) {
    vec3 a = vec3(0.17, 0.72, 1.0), b = vec3(1.0, 0.37, 0.53), c = vec3(0.69, 0.53, 1.0);
    float k = fract(phase) * 3.0;
    if (k < 1.0) return mix(a, b, smoothstep(0.0, 1.0, k));
    if (k < 2.0) return mix(b, c, smoothstep(0.0, 1.0, k - 1.0));
    return mix(c, a, smoothstep(0.0, 1.0, k - 2.0));
}

vec3 activeColor(vec2 p) {
#if CYCLE
    return cycle(iTime * 0.08 + (p.x + p.y) / 1400.0);
#else
    return K_ACTIVE / 255.0;
#endif
}

float pulse() {
#if PULSE
    return 0.45 + 0.55 * (0.5 + 0.5 * sin(iTime * 3.14159));   // one breath every 2 s
#else
    return 1.0;
#endif
}

// What a keyed pixel should become, and how much halo it throws (0 = not chrome).
vec4 chrome(vec3 raw, vec2 p) {
    if (near(raw, T_ACTIVE))  return vec4(activeColor(p), 1.0);
    if (near(raw, T_BLOCKED)) return vec4(K_BLOCKED / 255.0 * pulse(), 1.3 * pulse());
    if (near(raw, T_DONE))    return vec4(K_DONE / 255.0, 0.5);
    if (near(raw, T_POPUP))   return vec4(K_POPUP / 255.0, 0.7);
    return vec4(0.0);
}

// Cell grid from the parked cursor: the client says which cell it parked the cursor in.
struct Grid { vec2 org; vec2 cell; bool live; };
Grid grid() {
    Grid g;
    g.live = P(248) == vec3(80.0, 72.0, 1.0);
    vec3 a = P(249);
    g.cell = iCurrentCursor.zw;
    // On macOS (Metal) fragCoord is y-down and iCurrentCursor.xy is the cursor's left, bottom corner.
    g.org = vec2(iCurrentCursor.x - a.x * g.cell.x, iCurrentCursor.y - g.cell.y - a.y * g.cell.y); // left, top of cell 0,0
    return g;
}
// Rect in cells -> centre and half size in pixels, measured on the border line (cell centres).
vec4 rectPx(Grid g, vec4 r) {
    vec2 tl = g.org + (r.xy + 0.5) * g.cell;
    vec2 br = g.org + (r.xy + r.zw - 0.5) * g.cell;
    return vec4((tl + br) * 0.5, abs(br - tl) * 0.5);
}
float sdBox(vec2 p, vec2 c, vec2 h) { vec2 d = abs(p - c) - h; return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0); }

float springy(float u) {          // ease-out with a small overshoot, like the cursor smear
    u = clamp(u, 0.0, 1.0);
    float c1 = 1.2;
    return 1.0 + (c1 + 1.0) * pow(u - 1.0, 3.0) + c1 * pow(u - 1.0, 2.0);
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 res = iResolution.xy;
    vec2 uv = fragCoord / res;
    vec2 p = fragCoord;
    vec3 raw = texture(iChannel0, uv).rgb;
    vec3 col = raw;

    Grid g = grid();
    float t = iTime - iTimeCursorChange;
    vec3 r1 = P(250), r2 = P(251), r3 = P(252), q1 = P(253), q2 = P(254);
    vec4 oldR = vec4(r1.x, r1.y, r1.z, r2.x);
    vec4 newR = vec4(r2.y, r2.z, r3.x, r3.y);
    float kind = floor(r3.z / 16.0);
    float dur = max(q2.z / 100.0, 0.001);
    bool moving = MOTION == 1 && g.live && kind > 0.0 && t < dur && oldR != newR;
    float u = springy(t / dur);

    // --- zoom: squeeze the new frame's pane content into the moving rect ----------------------
    vec4 cur = mix(rectPx(g, oldR), rectPx(g, newR), u);
    if (moving && kind == 2.0) {
        vec4 nr = rectPx(g, newR);
        vec2 local = (p - cur.xy) / max(cur.zw, vec2(1.0));
        if (all(lessThan(abs(local), vec2(1.06)))) {
            vec2 src = nr.xy + local * nr.zw;
            raw = texture(iChannel0, src / res).rgb;
            col = raw;
        } else {
            col *= mix(0.25, 1.0, u);
        }
    }

    // --- keyed chrome: recolour, plus a halo gathered from nearby keyed pixels ----------------
    vec4 ck = chrome(raw, p);
    bool belowTabs = p.y > g.org.y + 2.0 * g.cell.y;
    if (ck.w > 0.0) {
        col = ck.rgb;
        if (moving && near(raw, T_ACTIVE) && belowTabs) col = GREY;  // the travelling frame replaces it
    }
#if GLOW
    else {
        vec3 halo = vec3(0.0);
        for (int i = 0; i < 16; i++) {
            float a = float(i) * 0.3927 + 0.2;
            float rr = (i % 2 == 0) ? 3.0 : 7.0;
            vec2 q = p + vec2(cos(a), sin(a)) * rr;
            vec3 sraw = texture(iChannel0, q / res).rgb;
            vec4 s = chrome(sraw, q);
            if (s.w > 0.0 && !(moving && near(sraw, T_ACTIVE) && belowTabs))
                halo += s.rgb * s.w * ((i % 2 == 0) ? 0.11 : 0.05);
        }
        col += halo;
    }
#endif

    // --- the travelling frame for focus moves, splits, zooms ----------------------------------
    if (moving) {
        float d = abs(sdBox(p, cur.xy, cur.zw));
        vec3 fc = activeColor(p);
        float core = 1.0 - smoothstep(0.6, 1.8, d);
        float halo = exp(-d / 5.0) * 0.45;
        col = mix(col, fc, core) + fc * halo * (1.0 - core);
        // a fading ghost where the pane came from, the "sticky" smear
        vec4 o = rectPx(g, oldR);
        float dg = abs(sdBox(p, o.xy, o.zw));
        col += fc * (1.0 - smoothstep(0.5, 2.0, dg)) * (1.0 - u) * 0.6;
    }

#if FOCUS_DIM
    if (g.live && belowTabs && p.y < res.y - g.cell.y) {
        vec4 a = rectPx(g, newR);
        if (sdBox(p, a.xy, a.zw + g.cell * 0.5) > 0.0) col *= 0.72;
    }
#endif

#if POPUP_FX
    // --- popup: backdrop blur while open, scale and fade in after the stamp --------------------
    vec4 pr = vec4(q1.x, q1.y, q1.z, q2.x);
    if (g.live && pr.z > 0.0) {
        vec4 pp = rectPx(g, pr);
        pp.zw += g.cell * 0.5;                       // to the outer edge of the frame cells
        float pu = q2.y > 0.5 ? springy(t / dur) : 1.0 - clamp(t / dur, 0.0, 1.0);
        vec4 sp = vec4(pp.xy, pp.zw * mix(0.9, 1.0, pu));
        bool inside = sdBox(p, sp.xy, sp.zw) < 0.0;
        if (q2.y > 0.5 && inside) {
            vec2 local = (p - sp.xy) / sp.zw;
            vec3 c = texture(iChannel0, (pp.xy + local * pp.zw) / res).rgb;
            vec4 k = chrome(c, p);
            if (k.w > 0.0) c = k.rgb;
            col = mix(col * 0.4, c, pu);
        } else if (q2.y > 0.5 || pu > 0.0) {
            vec3 b = vec3(0.0);
            for (int i = 0; i < 8; i++) {
                float a = float(i) * 0.785;
                b += texture(iChannel0, (p + vec2(cos(a), sin(a)) * 3.0 * pu) / res).rgb;
            }
            col = mix(col, b / 8.0 * 0.85, pu);
            float d = abs(sdBox(p, sp.xy, sp.zw));     // soft lilac glow around the popup
            col += K_POPUP / 255.0 * exp(-d / 8.0) * 0.25 * pu;
        }
    }
#endif
#ifdef DEBUG_GRID
    if (length(p - iCurrentCursor.xy) < 6.0) col = vec3(1, 0, 0);
    if (length(p - g.org) < 6.0) col = vec3(0, 1, 0);
    vec4 dbg = rectPx(g, newR);
    if (abs(sdBox(p, dbg.xy, dbg.zw)) < 1.0) col = vec3(1, 1, 0);
#endif
    fragColor = vec4(col, 1.0);
}

// The bright parts of the picture behind the terminal, brought to life. Second iteration; the first is
// wallpaper-1.glsl. Runs after any other shaders and before phactory.glsl. bright.py fills in the constants
// from the picture, with no hand work.
//
// Behind the text the frame IS the picture, at background-image-opacity: nothing of it is brighter than that and
// any letter is. So the frame brings the detail and the colours, and the constants only what one pixel cannot
// know: how bright its surroundings are, the light its neighbours throw (HALO), and how far along its line it is
// (ALONG). Light that follows ALONG stays on its own line, so nothing runs across the picture.
//
// A shader remembers nothing, so everything that has to ease in and out is eased by the daemon (fx.patch) and comes
// as a level: entries 236 to 238. Without them, in any other window, the frame passes through.
@CONSTANTS@

#define BASE 16
const float TAU = 6.28318;
int W(int i) { vec3 c = floor(iPalette[BASE + i] * 255.0 + 0.5); return (int(c.r) << 16) | (int(c.g) << 8) | int(c.b); }
float hi12(int w) { return float((w >> 12) & 0xfff); }
float lo12(int w) { return float(w & 0xfff); }
float byteOf(int w, int n) { return float((w >> (8 * n)) & 0xff) / 255.0; }
float inkOf(vec3 c) { return max(c.r, max(c.g, c.b)); }
vec3 src(vec2 p) { return texture(iChannel0, p / iResolution.xy).rgb; }
// 1 where the frame shows the picture: no letter, no ground of a program's own (those are greys, or brighter).
const float TOP = OPACITY + 0.012;
float bare(vec3 c) { float k = inkOf(c), low = min(c.r, min(c.g, c.b)); return k > TOP || (k > 0.045 && k - low < k * 0.08) ? 0.0 : 1.0; }

vec4 haloAt(ivec2 a) { a = clamp(a, ivec2(0), HN - 1); uint v = HALO_(a.y * HN.x + a.x); return vec4(v & 255u, (v >> 8) & 255u, (v >> 16) & 255u, v >> 24) / 255.0; }
vec4 halo(vec2 u) {             // a soft curve through 9 points: straight steps between them show as a grid
    vec2 g = u * vec2(HN), c = floor(g), f = g - c; ivec2 a = ivec2(c);
    vec2 l = 0.5 * (1.0 - f) * (1.0 - f), r = 0.5 * f * f, m = 1.0 - l - r; vec4 s = vec4(0.0);
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) s += haloAt(a + ivec2(x, y)) * (x < 0 ? l.x : x > 0 ? r.x : m.x) * (y < 0 ? l.y : y > 0 ? r.y : m.y);
    return s;
}
float along(vec2 u) { ivec2 a = clamp(ivec2(u * vec2(PN)), ivec2(0), PN - 1); int i = a.y * PN.x + a.x; return float((ALONG_(i / 4) >> uint((i % 4) * 8)) & 255u) / 256.0; }
// How much a pixel of the picture is one of its lights: brighter than what is round it (bright.py, find).
float brightOf(vec3 pic, float near) {
    float top = inkOf(pic), v = 0.7 * top + 0.3 * dot(pic, vec3(0.2126, 0.7152, 0.0722));
    return smoothstep(CUT - 0.03, CUT + 0.07, (v - 0.85 * near) * (0.5 + 0.5 * top)) * smoothstep(0.25, 0.5, top);
}
float wave(float x) { return 0.5 + 0.5 * cos(TAU * x); }
float hash(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
float dice(vec2 p) { vec3 a = fract(vec3(p.xyx) * 0.1031); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
// Slow weather over the whole picture: three long waves that never line up. TIDE's round is 72 s, so whole numbers of it.
float weather(vec2 u, float t) { return (wave(u.x * 0.9 + u.y * 0.5 - t * 4.0) + wave(u.y * 1.3 - u.x * 0.6 + t * 3.0) + wave(u.x * 1.7 + u.y * 1.1 + t * 5.0 + 0.3)) / 3.0; }

// ---- the picture in characters ------------------------------------------------------------------------------
// TREAT 4: characters. 5: dots, as braille has them. No cell holds any of it: a pane's cells belong to its program. The grid has two columns and three rows to a cell of the text, so nobody reads it as text.
float glyph(int n, ivec2 a) {
    if (any(lessThan(a, ivec2(0))) || a.x > 7 || a.y > 10) return 0.0;
    int i = n * 88 + a.y * 8 + a.x; return float((GLYPH_(i / 8) >> uint((i % 8) * 4)) & 15u) / 15.0;
}
vec3 ink4(vec2 p, inout float n) { vec3 c = src(p); float k = bare(c); n += k; return c * k; }
// The colour of the characters here, and in .a how much of a stroke this pixel is.
vec4 typed(vec2 p, vec2 org, vec2 gc, float tide, bool still, float zoom, vec2 off, out float lvl) {
    vec2 id = floor((p - org) / gc), o = org + id * gc, m = o + gc * 0.5, u = (m - off) / zoom / SIZE; float n = 0.001, k;
    vec3 l = ink4(o + gc * vec2(0.2, 0.5), n), t = ink4(o + gc * vec2(0.5, 0.2), n), r = ink4(o + gc * vec2(0.8, 0.5), n), b = ink4(o + gc * vec2(0.5, 0.8), n);
    if (n < 3.5) return vec4(0.0);
    vec3 c = (l + t + r + b) / n / OPACITY; vec2 g = vec2(inkOf(r) - inkOf(l), inkOf(b) - inkOf(t)) / OPACITY;
    // A new window develops it: the characters come one by one, from the middle outward.
    float mine = dice(id), born = still ? 1.0 : smoothstep(0.0, 0.3, iTime / 3.5 - mine * 0.45 - length(u - 0.5) * 0.35);
    float x = fract(tide * 7.0 - along(u)), head = smoothstep(0.0, 0.18, x) * exp(-x * 4.2) * 1.9, bright = brightOf(c, halo(u).a);
    lvl = head * bright;
    // What stands out keeps its strength and the ground goes empty: with every shade in it, it was mud.
    float tone = clamp(0.62 * bright + 0.75 * inkOf(c) - 0.36, 0.0, 1.0), flat_ = tone; tone = (tone + 0.22 * lvl) * born; int top = NRAMP - 1, i = -1;
    if (TREAT == 5) {
        float w = sqrt(clamp(tone, 0.0, 1.0)) * 0.62 * gc.x, d = length(p - m);
        return vec4(c, smoothstep(w + 0.7, w - 0.7, d) * smoothstep(0.02, 0.12, tone));
    }
    if (length(g) > 0.42 && flat_ > 0.12) { float a = fract(atan(g.x, -g.y * 0.7) / 3.14159 + 1.125); i = NRAMP + (a < 0.25 ? 0 : a < 0.5 ? 1 : a < 0.75 ? 2 : 3); }   // along the edge, not across it
    ivec2 a = ivec2(floor(p) - floor(o));
    if (i >= 0) return vec4(c, glyph(i, a) * born);
    // Between two of the ramp it is some of both, so a character never snaps into the next. Bright ones also trade
    // places with a neighbour now and then, each at its own time, one fading into the other.
    float w = still ? 0.0 : tide * 18.0 + mine * 18.0, turn = floor(w), f = smoothstep(0.6, 1.0, fract(w)), much = still ? 0.0 : 3.0 * smoothstep(0.3, 0.7, bright);
    float at = clamp(tone, 0.0, 1.0) * float(top) + much * (mix(dice(id + turn * 7.0), dice(id + (turn + 1.0) * 7.0), f) - 0.7);
    at = clamp(at, 0.0, float(top)); i = int(at);
    k = mix(glyph(i, a), glyph(min(i + 1, top), a), smoothstep(0.25, 0.75, at - float(i)));
    return vec4(c, k);
}

void mainImage(out vec4 fragColor, in vec2 p) {
    fragColor = texture(iChannel0, p / iResolution.xy);
    vec3 raw = fragColor.rgb;
    if (TREAT == 0 || (W(0) >> 8) != 0x5048 || W(239) != (W(0) ^ W(2) ^ W(3) ^ W(4) ^ W(15) ^ W(22))) return;
    int gl = W(15) & 0xf;
    if (gl == 0 || bare(raw) < 0.5 || (W(235) & 3) != 0) return;   // glow=off; a letter; a selection, which looks for letters itself

    // Only where a pane has its text: titles, lines, tabs and the status line are phactory's. No hard end there.
    int hdr = W(2), counts = W(4), nPanes = (counts >> 16) & 0xff;
    vec2 cell = vec2(float((hdr >> 16) & 0xff), float((hdr >> 8) & 0xff)), win = vec2(hi12(W(22)), lo12(W(22)));
    vec2 spare = max(iResolution.xy - win * cell, vec2(0.0)), org = vec2(floor(spare.x * 0.5), floor(min(spare.y * 0.5, cell.x * 0.5)));
    if (cell.x < 4.0 || nPanes < 1 || nPanes > 20) return;
    float room = 0.0;
    for (int i = 0; i < nPanes; i++) {
        int xy = W(88 + i * 6), wh = W(89 + i * 6);
        vec4 e = vec4(org + (vec2(hi12(xy), lo12(xy)) + 1.0) * cell, org + (vec2(hi12(xy), lo12(xy)) + vec2(float((wh >> 14) & 0x3ff), float((wh >> 4) & 0x3ff)) - 1.0) * cell);
        vec2 d = min(p - e.xy, e.zw - p);
        if ((wh & 1) == 0 && min(d.x, d.y) > 0.0) room = smoothstep(0.0, cell.y * 0.8, min(d.x, d.y));
    }
    if (room <= 0.0) return;

    // background-image-fit = cover, centred: the same sum as Ghostty's bg_image_vertex.
    float zoom = max(iResolution.x / SIZE.x, iResolution.y / SIZE.y);
    vec2 off = (iResolution.xy - SIZE * zoom) * 0.5, u = (p - off) / zoom / SIZE;

    // ---- the levels, all of them eased by the daemon
    int m0 = W(236), m1 = W(237), m2 = W(238); bool still = (hdr & 1) != 0;
    float tide = still ? 0.2 : float(m0 >> 10) / 16384.0, energy = still ? 0.3 : float(m0 & 0x3ff) / 1023.0;
    float power = (gl == 1 ? 0.65 : gl == 2 ? 1.0 : 1.5) * LIFT;
    vec2 to = (p / iResolution.xy - vec2(byteOf(m1, 1), byteOf(m1, 0))) * vec2(iResolution.x / iResolution.y, 1.0);
    float high = smoothstep(0.12, 0.0, byteOf(m1, 0)), reach = mix(0.34, 0.60, high);         // a tab is at the edge, so its light has to reach further
    // It spreads from the pane that waits, with a short way from the picture's colour to amber: half way between cyan and amber is grey.
    float amber = smoothstep(0.0, 1.0, byteOf(m1, 2) * 2.0 - length(to) / reach) * smoothstep(0.0, 0.5, byteOf(m1, 2)), green = byteOf(m2, 2);

    vec3 pic = raw / OPACITY, base = raw, light; vec4 h = halo(u);
    float b = brightOf(pic, h.a), slow = weather(u, tide), lvl = 0.5, far = slow;
    if (TREAT == 1) lvl = slow;                                                                    // breath: one slow weather over all
    else if (TREAT == 2) lvl = wave(along(u) * 2.0 - tide * 7.0);                                  // embers: every part in its own time
    else if (TREAT == 3) { float x = fract(tide * 7.0 - along(u)), head = smoothstep(0.0, 0.18, x) * exp(-x * 4.2) * 1.9; lvl = 0.14 + 0.28 * slow + 0.95 * head * mix(0.5, 1.0, energy); }   // current: light runs along the lines
    // Neon needs its glow close by as well: the bright pixels within 6 of the picture's own.
    vec3 near = vec3(0.0); float sum = 0.0;
    for (int i = 0; i < 14; i++) {
        float a = float(i) * 2.39996, s = sqrt((float(i) + 0.5) / 14.0), k = exp(-2.2 * s * s); vec3 c = src(p + vec2(cos(a), sin(a)) * s * 6.0 * zoom);
        sum += k; if (bare(c) > 0.5) { c /= OPACITY; near += c * brightOf(c, h.a) * k; }
    }
    near /= sum;
    float more = mix(0.55, 1.0, energy);
    light = (pic * b * (0.05 + 0.16 * lvl) + near * (0.02 + 0.10 * lvl) + h.rgb * (0.03 + 0.06 * slow)) * more;

    if (EYES) for (int i = 0; i < 2; i++) {      // TRIAL: no iris. What an eye really does with a light: a small soft reflection, and a trace of it on the dark
        vec2 q = u * SIZE, to = (vec2(byteOf(m2, 1), byteOf(m2, 0)) * iResolution.xy - off) / zoom - (EYE[0].xy + EYE[1].xy) * 0.5; to /= sqrt(dot(to, to) + 250.0 * 250.0);
        vec2 v = q - EYE[i].xy; if (length(v / EYE[i].zw) > 1.3) continue;
        vec3 c = mix(h.rgb / max(inkOf(h.rgb), 0.05), vec3(1.0), 0.30); float dark = 1.0 - smoothstep(0.04, 0.20, inkOf(pic));
        vec2 g = v - to * vec2(5.0, 2.5) + vec2(0.0, 1.5), far = v + to * vec2(4.0, 2.0) - vec2(0.0, 2.5);
        light += c * dark * (exp(-dot(g, g) / 3.4) * 0.30 + exp(-dot(far * vec2(0.6, 1.0), far * vec2(0.6, 1.0)) / 14.0) * 0.07) * more;
    }
    if (TREAT >= 4) {
        float run; vec2 here = (p / iResolution.xy - vec2(byteOf(m2, 1), byteOf(m2, 0))) * vec2(iResolution.x / iResolution.y, 1.0); vec4 c = typed(p, org, TREAT == 5 ? vec2(cell.x * 0.5) : cell / vec2(2.0, 3.0), tide, still, zoom, off, run); run += 0.5 * exp(-dot(here, here) * 40.0) * smoothstep(0.2, 0.4, energy);      // and it is lighter where he types
        base = raw * 0.12; light = c.rgb * c.a * (0.26 + 0.10 * slow + 0.30 * run * more) + h.rgb * (0.03 + 0.04 * slow) * more;
    }

    // ---- what the factory says: the same light in another colour, as strong as before
    vec3 AMBER = vec3(1.0, 0.50, 0.08), GREEN = vec3(0.10, 0.95, 0.48);
    light = mix(light, inkOf(light) * AMBER * 1.35, amber * 0.9); base = mix(base, inkOf(base) * AMBER * 0.9, amber * 0.75);
    float dim = 1.0 - 1.2 * amber * (1.0 - amber); light *= dim; base *= dim;      // the grey half way between two colours is better dark
    light += inkOf(light) * GREEN * 0.55 * green;        // added, not mixed: mixed, everything warm went grey
    light *= power * room;

    // ---- letters first: the light gives way round them. Asked cell by cell, at three places of each where strokes
    // are, and drawn as one soft shape: asked pixel by pixel the light came out in blotches.
    float give = 1.0;
    if (GUARD) {
        vec2 g = (p - org) / cell, c0 = floor(g); float letters = 0.0;
        for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
            vec2 c = c0 + vec2(x, y), d = abs(g - c - 0.5); d = max(1.0 - d / vec2(2.5), 0.0);
            float w = d.x * d.x * (3.0 - 2.0 * d.x) * d.y * d.y * (3.0 - 2.0 * d.y); if (w < 0.01) continue;
            vec2 o = org + c * cell; float on = 0.0;
            for (int j = 0; j < 3; j++) on = max(on, 1.0 - bare(src(o + cell * (j == 0 ? vec2(0.5, 0.52) : j == 1 ? vec2(0.22, 0.60) : vec2(0.78, 0.46)))));
            letters += w * on;
        }
        give = 1.0 - 0.97 * smoothstep(0.0, 1.4, letters); light *= TREAT >= 4 ? max(give, 0.0) : give;
    }
    if (TREAT >= 4) room = 1.0;
    fragColor.rgb = clamp(mix(raw, base, room) + light + (hash(p) - 0.5) / 255.0, 0.0, 1.0);
}

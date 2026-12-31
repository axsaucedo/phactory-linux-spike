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
float bare(vec3 c) { float k = inkOf(c), low = min(c.r, min(c.g, c.b)); return k > TOP || (k > 0.045 && k - low < k * 0.18) ? 0.0 : 1.0; }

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
    float high = smoothstep(0.12, 0.0, byteOf(m1, 0)), reach = mix(0.42, 0.72, high);         // a tab is at the edge, so its light has to reach further
    // It spreads from the pane that waits, with a short way from the picture's colour to amber: half way between cyan and amber is grey.
    float amber = smoothstep(0.0, 0.45, byteOf(m1, 2) * 1.45 - length(to) / reach) * smoothstep(0.0, 0.5, byteOf(m1, 2)), green = byteOf(m2, 2);

    vec3 pic = raw / OPACITY, base = raw, light; vec4 h = halo(u);
    float b = brightOf(pic, h.a), slow = weather(u, tide), lvl = 0.5, far = slow;
    if (TREAT == 1) lvl = slow;                                                                    // breath: one slow weather over all
    else if (TREAT == 2) lvl = wave(along(u) * 2.0 - tide * 7.0);                                  // embers: every part in its own time
    else if (TREAT == 3) { float x = fract(along(u) - tide * 6.0); lvl = 0.25 + 0.35 * slow + 0.75 * exp(-pow((x - 0.5) * 5.0, 2.0)); }   // current: light runs along the lines
    // Neon needs its glow close by as well: the bright pixels within 6 of the picture's own.
    vec3 near = vec3(0.0); float sum = 0.0;
    for (int i = 0; i < 14; i++) {
        float a = float(i) * 2.39996, s = sqrt((float(i) + 0.5) / 14.0), k = exp(-2.2 * s * s); vec3 c = src(p + vec2(cos(a), sin(a)) * s * 6.0 * zoom);
        sum += k; if (bare(c) > 0.5) { c /= OPACITY; near += c * brightOf(c, h.a) * k; }
    }
    near /= sum;
    float more = mix(0.55, 1.0, energy);
    light = (pic * b * (0.05 + 0.16 * lvl) + near * (0.02 + 0.10 * lvl) + h.rgb * (0.03 + 0.06 * slow)) * more;

    // ---- what the factory says: the same light in another colour, as strong as before
    vec3 AMBER = vec3(1.0, 0.50, 0.08), GREEN = vec3(0.10, 0.95, 0.48);
    light = mix(light, inkOf(light) * AMBER * 1.15, amber * 0.9); base = mix(base, inkOf(raw) * AMBER * 0.9, amber * 0.75);
    light += inkOf(light) * GREEN * 0.55 * green;        // added, not mixed: mixed, everything warm went grey
    light *= power * room;

    // ---- letters first: the light gives way round them. Asked cell by cell, at five places of each where strokes
    // are, and drawn as one soft shape: asked pixel by pixel the light came out in blotches.
    if (GUARD) {
        vec2 g = (p - org) / cell, c0 = floor(g); float letters = 0.0;
        for (int y = -1; y <= 1; y++) for (int x = -2; x <= 2; x++) {
            vec2 c = c0 + vec2(x, y), d = abs(g - c - 0.5); d = max(1.0 - d / vec2(2.5, 1.5), 0.0);
            float w = d.x * d.x * (3.0 - 2.0 * d.x) * d.y * d.y * (3.0 - 2.0 * d.y); if (w < 0.01) continue;
            vec2 o = org + c * cell; float on = 0.0;
            for (int j = 0; j < 5; j++) on = max(on, 1.0 - bare(src(o + cell * (j == 0 ? vec2(0.5, 0.52) : j == 1 ? vec2(0.22, 0.55) : j == 2 ? vec2(0.78, 0.55) : j == 3 ? vec2(0.5, 0.36) : vec2(0.5, 0.74)))));
            letters += w * on;
        }
        light *= 1.0 - 0.94 * smoothstep(0.0, 0.9, letters);
    }
    fragColor.rgb = clamp(mix(raw, base, room) + light + (hash(p) - 0.5) / 255.0, 0.0, 1.0);
}

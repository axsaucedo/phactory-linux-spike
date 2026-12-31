// Light and motion in the picture behind the terminal. Runs after any other shaders and before
// phactory.glsl, so it sees letters over the bare picture, and phactory's lines cover what they cover.
// make-shader.py fills in the constants below from a list of regions.
//
// It has no second texture and needs none: behind the text the frame IS the picture, at the opacity of
// background-image-opacity, so nothing of the picture is ever brighter than that and any letter is. That
// tells them apart, and turning the picture's own lines up again is the glow. A region only says where.
//
// When: the daemon's numbers (docs/protocol.md section 10), so it rests when the look rests. Without them,
// in any other window, the frame passes through.
@CONSTANTS@

#define BASE 16
const float TAU = 6.28318;
int W(int i) { vec3 c = floor(iPalette[BASE + i] * 255.0 + 0.5); return (int(c.r) << 16) | (int(c.g) << 8) | int(c.b); }
float hi12(int w) { return float((w >> 12) & 0xfff); }
float lo12(int w) { return float(w & 0xfff); }
float inkOf(vec3 c) { return max(c.r, max(c.g, c.b)); }
vec3 src(vec2 p) { return texture(iChannel0, p / iResolution.xy).rgb; }
// 1 where the frame shows the picture: no letter, no ground of a program's own (those are greys, or brighter).
const float TOP = OPACITY + 0.012;
float bare(vec3 c) {
    float k = inkOf(c), low = min(c.r, min(c.g, c.b));
    return k > TOP || (k > 0.045 && k - low < k * 0.18) ? 0.0 : 1.0;
}
vec3 C1, C2, C3, C4;
vec3 cycle(float k) {
    k = fract(k) * 4.0; float u = smoothstep(0.0, 1.0, fract(k));
    return k < 1.0 ? mix(C1, C2, u) : k < 2.0 ? mix(C2, C3, u) : k < 3.0 ? mix(C3, C4, u) : mix(C4, C1, u);
}
float oval(vec2 q, vec4 e) { return length((q - e.xy) / e.zw); }   // 1 on the edge

void mainImage(out vec4 fragColor, in vec2 p) {
    fragColor = texture(iChannel0, p / iResolution.xy);
    vec3 raw = fragColor.rgb;
    if ((W(0) >> 8) != 0x5048 || W(239) != (W(0) ^ W(2) ^ W(3) ^ W(4) ^ W(15) ^ W(22))) return;
    int gl = W(15) & 0xf;
    if (gl == 0 || bare(raw) < 0.5 || (W(235) & 3) != 0) return;   // glow=off; a letter; a selection, which looks for letters itself

    // background-image-fit = cover, centred: the same sum as Ghostty's bg_image_vertex.
    float zoom = max(iResolution.x / SIZE.x, iResolution.y / SIZE.y);
    vec2 off = (iResolution.xy - SIZE * zoom) * 0.5, q = (p - off) / zoom;

    // ---- which region is here; most of the screen is in none and stops
    int disc = -1; float od = 9.0, oe = 9.0; vec4 eye = vec4(0.0);
    if (DO_EYES) for (int i = 0; i < NEYE; i++) { float o = oval(q, EYE[i]); if (o < oe) { oe = o; eye = EYE[i]; } }
    if (DO_DISCS) for (int i = 0; i < NDISC; i++) { float o = oval(q, DISC[i]); if (o < 1.0) { disc = i; od = o; } }
    float rad = DO_WAVE ? length(q - WAVE.xy) : 0.0;
    bool wave = DO_WAVE && rad > WAVE.z && rad < WAVE.w && disc < 0, pad = false;
    if (DO_PADS) for (int i = 0; i < NPADS; i++) pad = pad || (all(greaterThan(q, PADS[i].xy)) && all(lessThan(q, PADS[i].zw)));
    if (oe > 4.0 && disc < 0 && !wave && !pad) return;

    // ---- only where a pane has its text: titles, lines, tabs and the status line are phactory's
    int hdr = W(2), counts = W(4), nPanes = (counts >> 16) & 0xff, nTabs = (counts >> 8) & 0xff, front = counts & 0xff;
    vec2 cell = vec2(float((hdr >> 16) & 0xff), float((hdr >> 8) & 0xff)), win = vec2(hi12(W(22)), lo12(W(22)));
    vec2 spare = max(iResolution.xy - win * cell, vec2(0.0)), org = vec2(floor(spare.x * 0.5), floor(min(spare.y * 0.5, cell.x * 0.5)));
    if (cell.x < 4.0 || nPanes < 1 || nPanes > 20 || nTabs > 16) return;
    vec2 at = (p - org) / cell, look = vec2(-1.0), focus = vec2(-1.0); bool in_ = false; int seen = 0;
    for (int i = 0; i < nPanes; i++) {
        int xy = W(88 + i * 6), wh = W(89 + i * 6);
        vec2 a = vec2(hi12(xy), lo12(xy)), s = vec2(float((wh >> 14) & 0x3ff), float((wh >> 4) & 0x3ff));
        if ((wh & 1) == 0 && all(greaterThan(at, a + vec2(1.0, 2.0))) && all(lessThan(at, a + s - 1.0))) in_ = true;
        if (((W(92 + i * 6) >> 4) & 0xf) == 3) look = a + s * 0.5;                  // the one that waits for him
        if (i == front) focus = a + s * 0.5;
    }
    if (!in_) return;

    // ---- what goes on
    float now = float(W(1)), drift = float(W(18) >> 8) / 65535.0, awake = float(W(18) & 0xff) / 255.0;
    float power = (gl == 1 ? 0.6 : gl == 2 ? 1.0 : 1.5) * mix(0.55, 1.0, awake), breath = 0.5 + 0.5 * cos(TAU * drift * 2.0);
    C1 = iPalette[BASE + 11]; C2 = iPalette[BASE + 12]; C3 = iPalette[BASE + 13]; C4 = iPalette[BASE + 23];
    int working = 0, waits = 0, broke = 0; float done = 1e6, asked = 1e6;
    if (FACTORY) for (int i = 0; i < nTabs; i++) {
        int s = W(26 + i * 4), m = W(27 + i * 4), st = (s >> 4) & 0xf, t = s >> 8;
        float age = t == 0 ? 1e6 : mod(now - float(t * 4), 262144.0);
        for (int j = 0; j < 8; j++) { int k = (m >> (3 * j)) & 7; if (k == 2) working++; if (k == 3) waits++; if (k == 5) broke++; }
        if (st == 4) done = min(done, age);
        if (st == 3) asked = min(asked, age);
    }

    vec3 light = vec3(0.0);                 // what is added, before the letters nearby are given their room
    vec3 pic = raw / OPACITY;               // the picture as it was drawn
    // Discs turn: each pixel comes from further round. A letter found there leaves the picture as it is.
    if (disc >= 0) {
        bool on = !FACTORY || disc < working;
        if (on) {
            vec4 d = DISC[disc]; vec2 u = (q - d.xy) / d.zw; float a = TAU * (FACTORY ? now / 5000.0 : drift * 2.0);
            if (TURN) {
                vec2 from = (d.xy + mat2(cos(a), -sin(a), sin(a), cos(a)) * u * d.zw) * zoom + off;   // wrong for a tilted disc, but nobody sees it
                vec3 c = src(from);
                if (bare(c) > 0.5 && all(greaterThan(from, vec2(0.0))) && all(lessThan(from, iResolution.xy))) { light += (c - raw) * smoothstep(1.0, 0.94, od); pic = mix(pic, c / OPACITY, smoothstep(1.0, 0.94, od)); }
            }
            float beam = 0.5 + 0.5 * cos(2.0 * (atan(u.y, u.x) - a));               // the sheen of a record
            light += pic * power * (0.14 + 0.30 * beam * beam * beam) * smoothstep(1.0, 0.9, od);
        }
    }
    // The lines behind the dog carry waves outward. Something done sends one green one.
    if (wave) {
        vec3 lines = pic * smoothstep(0.30, 0.75, inkOf(pic));                          // not the ground between them
        float edge = smoothstep(WAVE.z, WAVE.z + 30.0, rad) * smoothstep(WAVE.w, WAVE.w - 200.0, rad);
        float h = fract(rad / 230.0 - drift * 4.0), k = pow(h, 5.0) * smoothstep(1.0, 0.93, h);
        light += lines * k * edge * power * (FACTORY ? (working > 0 ? 0.42 : 0.0) : 0.45) * awake;
        if (done < 1600.0) { float x = (rad - WAVE.z - done * 0.42) / 60.0; light += (lines * 0.25 + inkOf(lines) * vec3(0.05, 1.0, 0.45) * 0.75) * exp(-x * x) * 0.55 * power * smoothstep(1600.0, 1000.0, done); }
    }
    if (pad) {                              // lamps are the only saturated bright things on the desk, so colour picks them out
        float k = sin(q.x * 0.11 + TAU * drift * 5.0) * sin(q.x * 0.043 - q.y * 0.09 - TAU * drift * 3.0);
        light += pic * smoothstep(0.62, 0.85, inkOf(pic)) * power * 0.55 * smoothstep(-0.1, 0.9, k) * awake;
    }
    // Eyes: the picture has them black, which leaves room for an iris of ours that looks at things.
    if (oe < 4.0) {
        vec2 mid = (EYE[0].xy + EYE[NEYE - 1].xy) * 0.5, goal = look.x >= 0.0 && FACTORY ? look : W(19) != 0xffffff ? vec2(hi12(W(19)), lo12(W(19))) + 0.5 : focus;
        vec2 to = (org + goal * cell - off) / zoom - mid; to = goal.x < 0.0 ? vec2(0.0) : to / max(length(to), 90.0);
        vec3 c = mix(cycle(drift), vec3(1.0), 0.1); float k = mix(0.45, 1.0, breath);
        if (FACTORY && broke > 0) { c = vec3(1.0, 0.20, 0.28); k = 1.0; }
        if (FACTORY && waits > 0) { c = vec3(1.0, 0.68, 0.12); k = 1.15 - 0.6 * smoothstep(6000.0, 4500.0, asked) * (0.5 - 0.5 * cos(asked / 1500.0 * TAU)); }
        else if (FACTORY && done < 1600.0) c = mix(vec3(0.2, 1.0, 0.55), c, smoothstep(900.0, 1600.0, done));
        float blink = FACTORY || !BLINK ? 1.0 : smoothstep(0.0, 0.02, abs(drift - 0.63));   // once a turn of the colours
        vec2 v = (q - eye.xy - to * eye.zw * vec2(0.42, 0.30)) / vec2(1.0, max(blink, 0.05));
        float l = length(v), r = eye.w * 0.62;
        float hole = 1.0 - smoothstep(0.02, 0.14, inkOf(pic));                              // the black of the eye
        float iris = smoothstep(r + 0.8, r - 0.8, l) * mix(0.45, 1.0, smoothstep(r * 0.35, r, l)) * smoothstep(r * 0.28, r * 0.42, l);
        light += c * iris * hole * k * power * 0.95 * smoothstep(1.25, 1.0, oe);
        light += c * exp(-max(l - r, 0.0) / 5.0) * 0.16 * k * power * smoothstep(4.0, 1.5, oe);   // light on the lids
        light += (pic * 0.6 + c * inkOf(pic) * 0.4) * smoothstep(2.6, 1.0, oe) * k * power * 0.34;
    }
    if (inkOf(abs(light)) < 0.004) return;

    // ---- letters first: hardly any light within a few pixels of one, and all of it only two thirds of a row away
    float letters = 0.0;
    if (GUARD) for (int i = 0; i < 24; i++) {
        float a = float(i) * 2.39996, r = sqrt((float(i) + 0.5) / 24.0);
        letters += (1.0 - bare(src(p + vec2(cos(a), sin(a)) * cell.y * 0.7 * r))) * (1.3 - r);
    }
    fragColor.rgb = clamp(raw + min(light, vec3(0.55)) / (1.0 + letters * letters * 6.0), 0.0, 1.0);
}

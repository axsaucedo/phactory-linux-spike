// The picture behind the terminal, breathing. Third iteration; wallpaper.glsl is the second. Runs after any other
// shaders and before phactory.glsl. bright.py fills in the constants from the picture; regions-dj.txt has the few places
// that no script can find (muzzle, eyes, records), and without them the rest works.
//
// The second one lit the lines and left the ground dark, so every line stood out three times as much as it does in the
// picture. Here nothing is lit by itself: the light is a smooth field over the whole picture that turns up a line and its
// ground together, as if the picture's own opacity rose and fell. All sums are in linear light, the brightest rolls off
// under a ceiling, and the last step down to 8 bits is dithered.
//
// A shader remembers nothing, so what eases is eased by the daemon (fx.patch) and comes as levels: entries 196 to 204.
@CONSTANTS@

#define BASE 16
#define MOOD 196
const float TAU = 6.28318;
int W(int i) { vec3 c = floor(iPalette[BASE + i] * 255.0 + 0.5); return (int(c.r) << 16) | (int(c.g) << 8) | int(c.b); }
float hi12(int w) { return float((w >> 12) & 0xfff); }
float lo12(int w) { return float(w & 0xfff); }
float byteOf(int w, int n) { return float((w >> (8 * n)) & 0xff) / 255.0; }
float inkOf(vec3 c) { return max(c.r, max(c.g, c.b)); }
vec3 lin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }      // Display P3 has the curve of sRGB
vec3 enc(vec3 c) { c = max(c, 0.0); return mix(c * 12.92, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c)); }
vec3 src(vec2 p) { return texture(iChannel0, p / iResolution.xy).rgb; }
// 1 where the frame shows the picture, 0 on a letter or a ground of a program's own (those are greys, or brighter).
// Soft on both sides: a glow shader that runs before lifts the picture round a letter a little over the picture's top.
float bare(vec3 c) {
    float k = inkOf(c), low = min(c.r, min(c.g, c.b));
    return (1.0 - smoothstep(OPACITY + 0.012, OPACITY + 0.07, k)) * (1.0 - smoothstep(0.04, 0.06, k) * (1.0 - smoothstep(0.05, 0.12, (k - low) / max(k, 0.001))));
}

// What the light of the picture is round here: its glow (rgb), and where in the slow wave this place is, as a direction,
// so that between two lines that are at different places in it the wave is calm and has no edge.
void field(vec2 u, out vec3 glow, out vec2 along) {
    vec2 g = u * vec2(FN) - 0.5, c = floor(g + 0.5), f = g - c + 0.5; ivec2 a = ivec2(c);
    vec2 l = 0.5 * (1.0 - f) * (1.0 - f), r = 0.5 * f * f, m = 1.0 - l - r; glow = vec3(0.0); along = vec2(0.0);
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        ivec2 b = clamp(a + ivec2(x, y), ivec2(0), FN - 1); int i = b.y * FN.x + b.x; uint v = GLOW_(i), w = ALONG_(i / 2) >> uint((i % 2) * 16);
        float k = (x < 0 ? l.x : x > 0 ? r.x : m.x) * (y < 0 ? l.y : y > 0 ? r.y : m.y);
        glow += k * vec3(v & 255u, (v >> 8) & 255u, (v >> 16) & 255u) / 255.0; along += k * (vec2(w & 255u, (w >> 8) & 255u) / 127.5 - 1.0);
    }
}
float dice(vec2 p) { vec3 a = fract(vec3(p.xyx) * 0.1031); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
float wave(float x) { return 0.5 + 0.5 * cos(TAU * x); }
// Slow weather over the whole picture: three long waves that never line up. The tide goes round, so whole numbers of it.
float weather(vec2 u, float t) { return (wave(u.x * 0.9 + u.y * 0.5 - t * 4.0) + wave(u.y * 1.3 - u.x * 0.6 + t * 3.0) + wave(u.x * 1.7 + u.y * 1.1 + t * 5.0 + 0.3)) / 3.0; }

// ---- the breath -------------------------------------------------------------------------------------------------
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p); f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(dice(i), dice(i + vec2(1, 0)), f.x), mix(dice(i + vec2(0, 1)), dice(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) { float s = 0.0, a = 0.5; for (int i = 0; i < 4; i++) { s += a * noise(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p + 17.3; a *= 0.5; } return s / 0.94; }
// One exhale, `t` seconds after it began: out of both nostrils as a jet that slows down, then it spreads, turns, rises and
// thins. A jet is five parcels let go one after the other. q: a place in the picture's own pixels.
float puff(vec2 q, float t, float seed, float slow) {
    float sum = 0.0, w0 = dice(vec2(seed, 3.0)) * 2.0 - 1.0, wind = sign(w0) * (0.35 + 0.65 * abs(w0)) * 11.0, reach = 0.85 + 0.35 * dice(vec2(seed, 9.0));
    if (length(q - NOSE - vec2(wind * t * 0.8, 20.0 - 1.5 * t * t)) > 42.0 + 26.0 * min(t, 5.0)) return 0.0;       // most of the screen stops here
    // The air it goes into is not still: the same slow eddies for all of it, a little further on every moment.
    vec2 e = vec2(fbm(q / 42.0 + vec2(seed * 7.1, t * 0.22)), fbm(q / 42.0 + vec2(t * 0.19, seed * 5.3 + 40.0))) - 0.5;
    vec2 at = q + e * (5.0 + min(t, 5.0) * 17.0);
    for (int j = 0; j < 5; j++) {
        float a = t - float(j) * 0.30 * slow; if (a <= 0.0) break;
        float much = (j == 0 ? 0.55 : j == 1 ? 1.0 : j == 2 ? 0.95 : j == 3 ? 0.7 : 0.4) * smoothstep(0.0, 0.35, a) * exp(-a / 2.3);
        float out_ = 40.0 * reach * (1.0 - exp(-a / 0.8)), r = 4.0 + 13.0 * sqrt(a) + 4.0 * a;
        for (int s = 0; s < 2; s++) {
            float side = s == 0 ? -1.0 : 1.0;
            vec2 c = NOSE + vec2(side * NOSTRIL, 0.0) + vec2(side * 0.46, 0.89) * out_ + vec2(side * 7.0 * a + wind * a, 3.0 * a - 2.9 * a * a), d = at - c;
            sum += much * exp(-dot(d, d) / (r * r));
        }
    }
    if (sum < 0.004) return 0.0;
    // Wisps, which grow with it and move with it. It does not fade as a whole: more and more of it has gone, and threads are left.
    vec2 m = (at - NOSE - vec2(wind * t, 3.0 * t - 2.9 * t * t)) / (11.0 + 4.0 * t); float n = fbm(m * vec2(1.25, 0.85) + seed * 11.7 - vec2(0.0, t * 0.25)), gone = 0.24 + 0.055 * t;
    return sum * smoothstep(gone, gone + 0.45, n + 0.12 * sum) * (1.0 - smoothstep(5.2, 7.6, t));
}

void mainImage(out vec4 fragColor, in vec2 p) {
    fragColor = texture(iChannel0, p / iResolution.xy);
    vec3 raw = fragColor.rgb;
    if ((W(0) >> 8) != 0x5048 || W(239) != (W(0) ^ W(2) ^ W(3) ^ W(4) ^ W(15) ^ W(22))) return;
    int m0 = W(MOOD), m1 = W(MOOD + 1), m2 = W(MOOD + 2), m3 = W(MOOD + 3), m4 = W(MOOD + 4), m5 = W(MOOD + 5), m6 = W(MOOD + 6);
    // A new window fades from the picture as it is into the light, so there is nothing to flash.
    float on = byteOf(m5, 0) * smoothstep(0.0, 2.5, iTime), mine = bare(raw);
    if (on <= 0.0 || mine <= 0.0) return;

    int hdr = W(2), counts = W(4), nPanes = (counts >> 16) & 0xff;
    vec2 cell = vec2(float((hdr >> 16) & 0xff), float((hdr >> 8) & 0xff)), win = vec2(hi12(W(22)), lo12(W(22)));
    vec2 spare = max(iResolution.xy - win * cell, vec2(0.0)), org = vec2(floor(spare.x * 0.5), floor(min(spare.y * 0.5, cell.x * 0.5)));
    if (cell.x < 4.0 || nPanes < 1 || nPanes > 18) return;
    // phactory.glsl reads letters in titles, tabs and the status line by how bright they are. The light goes out over
    // those rows and nowhere else: it goes on from pane to pane, so a pane that moves only uncovers it.
    vec2 g = (p - org) / cell; float room = smoothstep(1.0, 1.8, g.y) * (1.0 - smoothstep(lo12(W(3)) - 1.8, lo12(W(3)) - 1.0, g.y));
    for (int i = 0; i <= nPanes; i++) {      // the last one is what floats, if anything does
        bool over = i == nPanes; if (over && (W(238) & 128) == 0) break;
        int xy = W(over ? 236 : 88 + i * 6), wh = W(over ? 237 : 89 + i * 6); vec2 a = g - vec2(hi12(xy), lo12(xy));
        if ((over || (wh & 1) == 0) && a.x > 0.0 && a.x < float((wh >> 14) & 0x3ff) && a.y > -0.7) room = min(room, smoothstep(0.5, 1.1, abs(a.y - 0.5)));
    }

    // background-image-fit = cover, centred: the same sum as Ghostty's bg_image_vertex.
    float zoom = max(iResolution.x / SIZE.x, iResolution.y / SIZE.y), wide = iResolution.x / iResolution.y;
    vec2 off = (iResolution.xy - SIZE * zoom) * 0.5, u = (p - off) / zoom / SIZE, here = p / iResolution.xy;

    // ---- the levels
    bool still = (hdr & 1) != 0;
    float tide = still ? 0.2 : float(m0 >> 10) / 16384.0, energy = float(m0 & 0x3ff) / 1023.0, work = float(m6 >> 14) / 1023.0 * 4.0, spin = float(m6 & 0x3fff) / 16384.0;

    // The picture itself, a little smoother than 8 bits have it: at this opacity it has 36 steps, and five of them averaged have more.
    vec3 pic = vec3(0.0); float sum = 0.0;
    for (int i = 0; i < 5; i++) {
        vec3 c = i == 0 ? raw : src(p + (i == 1 ? vec2(1.6, 0.6) : i == 2 ? vec2(-0.6, 1.6) : i == 3 ? vec2(-1.6, -0.6) : vec2(0.6, -1.6)));
        float k = i == 0 ? 1.0 : bare(c); pic += c * k; sum += k;
    }
    pic = lin(pic / sum);
    vec3 glow; vec2 along; field(u, glow, along); glow *= glow;
    float slow = weather(u, tide), turn = TAU * 7.0 * tide, run = 0.5 + 0.5 * dot(along, vec2(cos(turn), sin(turn))); run *= run;
    float more = mix(0.60, 1.0, energy), up = (0.20 + 0.45 * slow + 1.5 * run * mix(0.7, 1.0, energy)) * more;

    // A record for each agent at work, up to four: the light goes round on it, as it does on grooves.
    for (int i = 0; i < DISCS; i++) {
        float mineR = clamp(work - float(i), 0.0, 1.0); if (mineR <= 0.0) break;
        vec2 q = (u * SIZE - DISC[i].xy) / DISC[i].zw; float l = length(q); if (l > 1.15) continue;
        float a = dot(q / max(l, 0.05), vec2(cos(TAU * spin), sin(TAU * spin))), s = a * a; s *= s;                    // two fans of light, opposite each other
        up += mineR * (0.15 + 3.0 * s * smoothstep(0.05, 0.4, l)) * (1.0 - smoothstep(0.85, 1.15, l));
    }

    float strong = on * LIFT, full = min(on * 1.7, 1.0);         // the breath and the states are all there from medium on
    vec3 col = pic * (1.0 + strong * up) + glow * strong * (0.0035 + 0.0075 * up);

    if (EYES) for (int i = 0; i < 2; i++) {      // what an eye really does with a light: a small soft reflection, towards where he types
        vec2 q = u * SIZE, to = (vec2(byteOf(m2, 1), byteOf(m2, 0)) * iResolution.xy - off) / zoom - (EYE[0].xy + EYE[1].xy) * 0.5; to /= sqrt(dot(to, to) + 250.0 * 250.0);
        vec2 v = q - EYE[i].xy; if (length(v / EYE[i].zw) > 1.3) continue;
        vec2 h = v - to * vec2(5.0, 2.5) + vec2(0.0, 1.5);
        col += mix(glow / max(inkOf(glow), 0.02), vec3(1.0), 0.35) * (1.0 - smoothstep(0.0006, 0.004, inkOf(pic))) * exp(-dot(h, h) / 3.6) * 0.028 * strong;
    }

    // ---- letters first: the light gives way round them, asked cell by cell and drawn as one wide soft shape, so that one
    // more line of text changes a little everywhere instead of all in one place.
    float letters = 0.0; vec2 c0 = floor(g);
    for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
        vec2 c = c0 + vec2(x, y), d = max(1.0 - abs(g - c - 0.5) / 2.5, 0.0); d = d * d * (3.0 - 2.0 * d); float w = d.x * d.y; if (w < 0.02) continue;
        vec2 o = org + c * cell; letters += w * (1.0 - min(bare(src(o + cell * vec2(0.36, 0.56))), min(bare(src(o + cell * vec2(0.52, 0.42))), bare(src(o + cell * vec2(0.70, 0.62))))));
    }
    letters = smoothstep(0.0, 2.6, letters);

    // ---- the breath, lit by the picture's light
    float fog = 0.0;
    if (BREATH) for (int i = 0; i < 3; i++) {
        int b = i == 0 ? W(MOOD + 7) >> 8 : i == 1 ? ((W(MOOD + 7) & 0xff) << 8) | (W(MOOD + 8) >> 16) : W(MOOD + 8) & 0xffff;
        if ((b >> 6) > 0) fog += puff(u * SIZE, float(b >> 6) / 128.0, float((b >> 1) & 31), (b & 1) != 0 ? 1.9 : 1.0);
    }
    fog = (1.0 - exp(-1.1 * fog)) * full * (1.0 - 0.90 * letters);
    vec3 mist = mix(glow / max(inkOf(glow), 0.03), vec3(0.80, 0.88, 1.0), 0.55) * 0.064;
    col = mix(col, mist, fog * 0.58);

    // ---- what the factory says: the same light in another colour, gathering where it happened. Red goes before amber and
    // amber before green, each only where it is.
    float amber = byteOf(m1, 2), green = byteOf(m3, 2), red = byteOf(m4, 2), wG = byteOf(m5, 2), wR = byteOf(m5, 1);
    vec2 dA = (here - vec2(byteOf(m1, 1), byteOf(m1, 0))) * vec2(wide, 1.0), dG = (here - vec2(byteOf(m3, 1), byteOf(m3, 0))) * vec2(wide, 1.0), dR = (here - vec2(byteOf(m4, 1), byteOf(m4, 0))) * vec2(wide, 1.0);
    float top = 1.0 - smoothstep(0.0, 0.12, byteOf(m1, 0)), breathes = still ? 1.0 : 0.86 + 0.14 * wave(tide * 18.0);
    float fA = amber * exp(-dot(dA, dA) / pow(mix(0.50, 0.74, top) * (0.35 + 0.65 * amber), 2.0)) * breathes;
    // Something finished: a soft wave of green goes out once from there. Afterwards a trace stays there until he looks.
    float lG = length(dG), front = wG * 1.9, fG = green * 0.42 * exp(-lG * lG / 0.10) + (wG > 0.0 ? exp(-pow((lG - front) / 0.30, 2.0)) * smoothstep(0.0, 0.12, wG) * pow(1.0 - wG, 1.2) * 1.5 : 0.0);
    // Something failed: one soft swell from there, and then only the edge of the window keeps a dim red on its side.
    vec2 rim = min(here, 1.0 - here) * vec2(wide, 1.0); float edge = exp(-min(rim.x, rim.y) / 0.07);
    float fR = red * edge * exp(-dot(dR, dR) / 0.9) + (wR > 0.0 ? sin(3.14159 * sqrt(wR)) * exp(-dot(dR, dR) / 0.16) * 0.9 : 0.0);
    fR = min(fR, 1.0); fA *= 1.0 - fR; fG *= (1.0 - min(fA * 1.3, 1.0)) * (1.0 - fR);
    fR *= full; fA *= full; fG *= full;
    vec3 AMBER = vec3(1.0, 0.36, 0.045), DUSK = vec3(0.90, 0.12, 0.62), GREEN = vec3(0.03, 1.0, 0.27), RED = vec3(1.0, 0.045, 0.06);      // in linear light
    // From blue to amber the short way is grey. The picture itself goes from one to the other through pink, and so do we,
    // and what is half way gets its colour back.
    float bright = 0.6 * inkOf(col) + 0.4 * dot(col, vec3(0.23, 0.69, 0.08)) + 0.0006;
    bright *= 1.3 * bright / (bright + 0.007);      // in one colour all shades lie closer together, so the ground goes a little deeper
    col = mix(mix(col, bright * 1.35 * DUSK, fA), mix(bright * 1.35 * DUSK, bright * 2.0 * AMBER, smoothstep(0.1, 0.65, fA)), fA) + AMBER * 0.0026 * fA;
    fG = min(fG, 1.0); col = mix(col, bright * 1.45 * GREEN, fG * 0.85) + GREEN * 0.0022 * fG;
    col = mix(col, bright * 1.8 * RED, fR * 0.9) + RED * 0.010 * fR;
    float half_ = fA * (1.0 - fA) + fG * (1.0 - fG) + fR * (1.0 - fR), grey = dot(col, vec3(0.23, 0.69, 0.08)); col = max(mix(vec3(grey), col, 1.0 + 2.4 * half_), 0.0);

    // ---- under the ceiling: up to what the picture has itself nothing changes, above it the light rolls off
    // Round letters the colour stays and only the brightness goes back to what the picture has there, so no dark hole follows the text.
    float have = dot(pic, vec3(0.23, 0.69, 0.08)) + 0.0004, now = dot(col, vec3(0.23, 0.69, 0.08)) + 0.0004;
    col = enc(col * mix(1.0, min(have / now, 1.0), GUARD * letters));
    float k = inkOf(col), low = OPACITY, high = TOP - OPACITY;
    if (k > low) col *= (low + high * (1.0 - exp(-(k - low) / high))) / k;
    // Two dice make a noise that hides a step completely; it stands still, so it is never seen as noise.
    float grain = (dice(p) + dice(p + 71.7) - 1.0) / 255.0;
    fragColor.rgb = clamp(mix(raw, col + grain, room * mine), 0.0, 1.0);
}

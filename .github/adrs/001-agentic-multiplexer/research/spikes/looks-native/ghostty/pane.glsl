// One shader per real Ghostty split: every ph pane is its own surface, so the
// surface's edge IS the pane's edge and nothing has to be found by colour.
// Palette 248 is a marker, 249 says focused / state, and the cursor colour is
// the clock, all sent to that one split (each split has its own palette).
const vec3 A = vec3(.17,.72,.99), B = vec3(1.,.37,.78), C = vec3(.59,.35,1.);
float box(vec2 p, vec2 h, float r) { vec2 q = abs(p) - h + r; return min(max(q.x,q.y),0.) + length(max(q,0.)) - r; }
void mainImage(out vec4 o, in vec2 f) {
    o = texture(iChannel0, f / iResolution.xy);
    vec3 m = iPalette[248] * 255.;
    if (abs(m.r - 80.) > .5 || abs(m.g - 72.) > .5) return;
    vec3 s = iPalette[249] * 255.;
    bool on = s.r > 127.;
    int st = int(s.g + .5);                       // 0 none, 1 working, 2 blocked, 3 done
    float t = iTime - iTimeCursorChange, px = iResolution.y / 700.;
    vec2 h = iResolution.xy * .5, p = f - h;
    float grow = on ? 1. - exp(-14. * t) : 1.;    // the line snaps out to the edge
    float d = box(p, h - mix(26., 3., grow) * px, 14. * px);
    float ang = atan(p.y, p.x) / 6.2831853 + .5;
    float turn = fract(ang + .5 * (1. - exp(-2.5 * t)));
    vec3 c = mix(mix(A, B, smoothstep(0., .33, turn)), mix(C, A, smoothstep(.66, 1., turn)), smoothstep(.33, .66, turn));
    float line = smoothstep(1.6 * px, .4 * px, abs(d)), halo = exp(-abs(d) / (6. * px)) * .35;
    float a = 0.;
    if (on) a = line + halo * (1. + 1.6 * exp(-3. * t));
    if (st == 2) { c = vec3(.98,.72,.16); float beat = t < 1. ? .5 - .5 * cos(t * 12.566) : .75; a = max(a, line * .8 + halo * (.4 + 2. * beat * step(t, 1.))); }
    if (st == 3 && t < 1.2) { float w = smoothstep(t * 1.4 - .1, t * 1.4 - .16, ang) * smoothstep(1.2, .8, t); c = mix(c, vec3(.16,.79,.47), w); a = max(a, w * (line + halo * 2.)); }
    if (st == 1) { float w = smoothstep(.10, 0., fract(ang - iTime * .3)); c = mix(c, vec3(.31,.64,1.), on ? 0. : 1.); a = max(a, w * line); }
    if (!on && st == 0) o.rgb *= .72;             // the others step back
    o.rgb = mix(o.rgb, c, clamp(a, 0., 1.));
}

#!/usr/bin/env python3
"""A mask as numbers in the shader: mask.py mask.png WIDTH HEIGHT out.glsl [opacity=0.14]
White in mask.png is lit. 4 bits a point, 8 points a uint, read with smooth steps between points. An
experiment beside wallpaper.glsl: the light climbs through the masked part of the picture."""
import pathlib, sys
from PIL import Image
CODE = """const int MW = %d, MH = %d; const float OPACITY = %.3f; const vec2 SIZE = vec2(%.1f, %.1f);
const uint MASK[%d] = uint[%d](%s);
int W(int i) { vec3 c = floor(iPalette[16 + i] * 255.0 + 0.5); return (int(c.r) << 16) | (int(c.g) << 8) | int(c.b); }
float bit4(ivec2 a) { a = clamp(a, ivec2(0), ivec2(MW, MH) - 1); int i = a.y * MW + a.x; return float((MASK[i / 8] >> uint((i %% 8) * 4)) & 15u) / 15.0; }
float mask(vec2 u) {
    vec2 g = u * vec2(MW, MH) - 0.5, f = fract(g); ivec2 a = ivec2(floor(g));
    return mix(mix(bit4(a), bit4(a + ivec2(1, 0)), f.x), mix(bit4(a + ivec2(0, 1)), bit4(a + ivec2(1, 1)), f.x), f.y);
}
void mainImage(out vec4 o, in vec2 p) {
    o = texture(iChannel0, p / iResolution.xy);
    if ((W(0) >> 8) != 0x5048 || max(o.r, max(o.g, o.b)) > OPACITY + 0.012) return;
    float zoom = max(iResolution.x / SIZE.x, iResolution.y / SIZE.y), drift = float(W(18) >> 8) / 65535.0, m;
    vec2 q = (p - (iResolution.xy - SIZE * zoom) * 0.5) / zoom;
    if (any(lessThan(q, vec2(0.0))) || any(greaterThan(q, SIZE)) || (m = mask(q / SIZE)) <= 0.0) return;
    vec3 pic = o.rgb / OPACITY; float ink = max(pic.r, max(pic.g, pic.b));
    o.rgb += pic * smoothstep(0.35, 0.8, ink) * m * (0.12 + 0.40 * pow(0.5 + 0.5 * cos(6.28318 * (q.y / 260.0 + drift * 3.0)), 4.0));
}
"""
def build(png, w, h, size, opacity=0.14):
    v = [x * 15 // 255 for x in Image.open(png).convert("L").resize((w, h), Image.BOX).tobytes()]
    v += [0] * (-len(v) % 8); n = [sum(x << (4 * j) for j, x in enumerate(v[i:i + 8])) for i in range(0, len(v), 8)]
    return CODE % (w, h, opacity, *size, len(n), len(n), ",".join(f"{x}u" for x in n))
if __name__ == "__main__":
    if len(sys.argv) < 5: sys.exit(__doc__)
    pathlib.Path(sys.argv[4]).write_text(build(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), Image.open(sys.argv[1]).size, float(dict(a.split("=") for a in sys.argv[5:]).get("opacity", 0.14))))

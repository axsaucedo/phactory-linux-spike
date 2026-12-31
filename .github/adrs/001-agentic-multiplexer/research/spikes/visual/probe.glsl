// Probe: does the colour a program prints reach the shader exactly, and does OSC 4 reach iPalette?
// Pixels exactly equal (within half a step) to one of the test keys turn magenta; within 3 steps, yellow.
// The top-right 120x40 px block shows iPalette[250] so we can see palette changes arrive.
const vec3 KEYS[4] = vec3[4](vec3(2.0,200.0,62.0), vec3(90.0,197.0,83.0), vec3(255.0,0.0,255.0), vec3(17.0,34.0,51.0));
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec4 c = texture(iChannel0, uv);
    vec3 v = c.rgb * 255.0;
    float best = 1e9;
    for (int i = 0; i < 4; i++) { vec3 d = abs(v - KEYS[i]); best = min(best, max(d.x, max(d.y, d.z))); }
    if (best < 0.5) c.rgb = vec3(1.0, 0.0, 1.0);
    else if (best < 3.0) c.rgb = vec3(1.0, 1.0, 0.0);
    if (fragCoord.x > iResolution.x - 120.0 && fragCoord.y < 40.0) c.rgb = iPalette[250];
    fragColor = c;
}

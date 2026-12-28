// The clouds of the 2.0 graphics: heaps with a flat foot, walked through ray by ray on a smaller picture. Placed after common.glsl. The colour is already multiplied by how thick the cloud is.
out vec4 Out; in vec2 uv; uniform sampler2D Texture;
void main() {
    vec2 s = floor(uv * Grid.xy) + 0.5; float D = dither(s), per = Grid.x / 640.0, jump = 0.5 + D * 0.7 + (h2(s) - 0.5) * 0.25; vec3 ray = normalize(Fwd.xyz + (s.x / per - 320.0) / 440.0 * Right.xyz - (s.y / per - 128.0) / 440.0 * Up.xyz), l = lamp(); Out = vec4(0.0);
    if (abs(ray.z) < 1e-4) ray.z = 1e-4; float a = (Air.w - Eye.z) / ray.z, b = (Air.w + DEEP - Eye.z) / ray.z, t0 = max(min(a, b), 0.0), t1 = min(max(a, b), 42000.0); if (t1 <= t0 || Air.y < 0.05) return;
    float step_ = 1.0, t = t0, left = 1.0, back = pow(max(dot(ray, l), 0.0), 10.0) * (1.0 - Air.z); vec3 sum = vec3(0.0), sun = lit(mix(vec3(1.02, 0.99, 0.93), vec3(1.0, 0.74, 0.52), WARM)) * (1.0 - 0.34 * Air.z), dark = lit(mix(vec3(0.49, 0.56, 0.69), vec3(0.45, 0.42, 0.56), WARM)) * (1.0 - 0.25 * Air.z); float most = (t1 - t0) / 13.0;
    for (int i = 0; i < 38; i++) {
        float dt = min(110.0 + t * 0.12, most) * step_; if (t > t1 || left < 0.04) break; float at = t + dt * jump; vec3 p = Eye.xyz + ray * at; float h = (p.z - Air.w) / DEEP; vec2 q = drift(p.xy); float broad = fbm(q), d = broad - Air.x;
        if (d > -0.11) {
            d += (fbm(q * 4.3 + vec2(h * 2.3, h * -1.7)) - 0.5) * (0.2 + 0.16 * h); float high = pow(clamp(d * 4.2, 0.0, 1.0), 0.42), bite = at < 16000.0 ? vn(q * 17.0 + vec2(h * 7.5, -h * 6.0)) : 0.5, thick = d < 0.0 ? 0.0 : clamp((high - h - (bite - 0.2) * 0.42 * h) * 5.0, 0.0, 1.0) * smoothstep(0.0, 0.05, h + d * 0.2);
            if (thick > 0.0 && step_ > 0.9) { step_ = 0.34; t = max(t0, t - dt * 0.7); continue; }      // the edge is near: go back a little and on in small steps
            if (thick > 0.01) {
                float shine = clamp(0.30 + (broad - fbm(q + l.xy * 0.13)) * 7.0 + h * 0.75 - (high - h) * 0.22 + (bite - 0.5) * 0.35, 0.0, 1.0); vec3 c = mix(dark, sun, floor(shine * 7.0 + 0.5 + D * 0.7) / 7.0) + sunny() * back * 0.22 * left * Sun.w; if (GOGGLES) c = vec3(0.18 + 0.30 * shine);
                float f = max(1.0 - exp(-pow(at / ((13500.0 + Eye.z * 3.0) * Air.y), 1.25)), smoothstep(26000.0, 41000.0, at)); c = mix(c, veil(ray), f); float hide = (1.0 - exp(-thick * dt * 0.0085)) * (1.0 - smoothstep(30000.0, 42000.0, at)); sum += c * hide * left; left *= 1.0 - hide;
            }
        }
        t += dt;
    }
    float full = 1.0 - left, step8 = clamp(floor(smoothstep(0.06, 0.90, full) * 8.0 + 0.5 + D * 0.7) / 8.0, 0.0, 1.0); Out = full < 0.01 ? vec4(0.0) : vec4(min(sum / full, vec3(0.92)) * step8, step8);
}

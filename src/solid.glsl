// Everything with a shape: aircraft, ships, vehicles, houses, trees. Placed after common.glsl; the first half is the vertex part.
#ifdef VERTEX
in vec3 position; in vec3 normal; in vec2 look; in vec4 ax; in vec4 ay; in vec4 az; in vec4 at;
uniform vec4 Size; out vec3 local; out vec3 dir; out vec3 to; out float z; flat out vec4 mark; flat out vec2 paint;
void main() {
    vec3 w = ax.xyz * position.x + ay.xyz * position.y + az.xyz * position.z + at.xyz; if (ax.w > 2.5) { float h = w.z - at.w; vec3 b = RICH ? lamp() : vec3(-0.387, 0.560, 0.733); w = vec3(w.xy - b.xy / b.z * h, at.w + 0.12); }      // 3: its shadow, laid flat on the ground at height at.w
    local = position; dir = ax.xyz * normal.x + ay.xyz * normal.y + az.xyz * normal.z; to = w; z = dot(w, Fwd.xyz); mark = vec4(ax.w, ay.w, az.w, ax.w > 2.5 ? 0.0 : at.w); paint = look;
    gl_Position = vec4(dot(w, Right.xyz) * 1.375, z * (1.0 - 128.0 / 180.0) + dot(w, Up.xyz) * 440.0 / 180.0, 0.0, z);
#ifdef EARLY
    // the nearest any part of this thing can be, so that the chip need not paint what is hidden: see EARLY below
    float reach = length(vec3(max(abs(Size.y), abs(Size.z)), Size.x, Size.w)) * 1.1 * max(length(ax.xyz), max(length(ay.xyz), length(az.xyz))) + 5.0; gl_Position.z = (ax.w > 2.5 ? -0.999 : deep(max(dot(at.xyz, Fwd.xyz) - reach, 0.3)) * 1.998 - 0.999) * z;
#endif
}
#else
#ifdef EARLY
layout(depth_greater) out float gl_FragDepth;
#endif
out vec4 Out; in vec3 local; in vec3 dir; in vec3 to; in float z; flat in vec4 mark; flat in vec2 paint; uniform sampler2D Ramps; uniform sampler2D Mist; uniform vec4 Size;
float px; float vis(float s) { return clamp(s / px * 0.5 - 0.5, 0.0, 1.0); }
vec3 tone(float row, float v) { if (RICH) { float k = floor(clamp(v, 0.0, 7.0) * 2.0 + 0.5) * 0.5, i = floor(k); return mix(texture(Ramps, vec2((i + 0.5) / 8.0, (row + 0.5) / 256.0)).rgb, texture(Ramps, vec2((min(i + 1.0, 7.0) + 0.5) / 8.0, (row + 0.5) / 256.0)).rgb, k - i); } return texture(Ramps, vec2((clamp(floor(v + 0.5), 0.0, 7.0) + 0.5) / 8.0, (row + 0.5) / 256.0)).rgb; }
vec3 pane(float v) { return rp(vec3(18, 26, 44), vec3(42, 66, 88), vec3(85, 121, 138), vec3(169, 207, 208), v); }
float gap(float v, float size, float wide) { return step(fract(v / size) * size, max(wide, px * 0.8)) * vis(size * 0.5); }      // the line between two boards, plates or bricks
float part(float k) { return mod(floor(abs(mark.w) / exp2(k * 3.0) + 0.001), 8.0); }      // damage of one section, 0 to 7: see harm.rs
/// How far a point is inside a torn edge; below 0 it has come off.
float torn(vec3 l) {
    float side = l.y > 0.0 ? part(1.0) : part(0.0), rag = (h2(floor(l.xz * 3.0) + 7.0) - 0.5) * 0.5 + (h2(floor(l.xz * 1.1)) - 0.5) * 0.6, in_ = 9.0; if (side > 4.5) in_ = Size.x * (side > 6.5 ? 0.56 : 0.86) + rag - abs(l.y);
    if (part(4.0) > 6.5 && l.x < Size.z * 0.35) in_ = min(in_, Size.w * 0.52 + rag * 0.6 - l.z + (l.y < -0.4 ? 9.0 : 0.0)); return in_;
}
/// Holes, soot and scorched edges.
float wounds(vec3 l) {
    float v = 0.0, in_ = torn(l), wing = l.y > 0.0 ? part(1.0) : part(0.0), k = h2(floor(l.xy * 2.6) + floor(l.z * 1.5)); if (in_ < 0.45) v -= 4.5 * (1.0 - in_ / 0.45); if (abs(l.y) > Size.x * 0.16 && k < wing * 0.022) v -= 5.0;
    float eng = l.y > 0.0 && part(3.0) > 0.0 ? part(3.0) : part(2.0); if (eng > 2.5 && l.x < Size.z * 0.25 && abs(l.y) < Size.x * 0.35) v -= (vn(l.xz * 1.5) + 0.3) * eng * 0.6; if (l.x < Size.z * 0.45 && k < max(part(4.0), part(5.0)) * 0.025) v -= 5.0;
    if (l.x > Size.y * 0.3 && k < part(7.0) * 0.03) v -= 5.0; if (part(6.0) > 0.5 && abs(l.y) < Size.x * 0.2 && l.x < Size.y * 0.3 && vn(vec2(l.y * 5.0, l.x * 0.4)) > 0.6) v -= 1.6; return v;
}
/// The skin of an aircraft from close by: plates, rivets, hatches and wear, all in metres on the aircraft. x: steps of light, y: how much bare metal shows, z: the gloss of this plate. See finish() in scene.rs for `kind`.
vec3 skin(vec3 l, vec3 a, float kind) {
    float near = 1.0 - smoothstep(0.05, 0.16, px); if (near <= 0.0 || kind > 3.5) return vec3(0.0, 0.0, 0.5); bool top = a.z > 0.72, old = kind > 0.5 && kind < 2.5, coat = kind > 2.5;
    float H = coat ? 1.5 : old ? 0.62 : 0.86, L = H * 2.1, y = top ? abs(l.y) + 0.2 : l.z + 5.31, r = floor(y / H), x = l.x + 40.0 + h2(vec2(r, top ? 3.0 : 5.0)) * L; if (coat) x += abs(fract(y / 0.5) - 0.5) * 0.32;      // the sawtooth seams of a stealth jet
    vec2 cell = vec2(floor(x / L), r), f = vec2(x, y) - cell * vec2(L, H), far_ = vec2(L, H) - f, m = f - vec2(L, H) * 0.5; float id = h2(cell + (top ? 17.0 : 41.0)), gloss = h2(cell * 1.7 + 9.0), w = max(0.012, px * 0.62), e = min(min(f.x, far_.x), min(f.y, far_.y)), first = min(f.x, f.y);
    float v = (gloss - 0.5) * (kind == 1.0 ? 2.0 : coat ? 0.6 : 0.8), fine = 1.0 - smoothstep(0.035, 0.10, px), bare = 0.0; v += (first < w ? (coat ? -1.0 : -1.6) : coat ? (e < 0.07 + w ? 0.7 : 0.0) : first < w * 2.0 ? 0.6 : 0.0) * fine;
    if (id > 0.70) { float d = max(abs(m.x) - 0.24, abs(m.y) - 0.13); v += abs(d) < w * 0.5 ? -1.2 * fine : d < 0.0 ? (id - 0.85) * 4.0 : 0.0; } else if (id < 0.16) v -= abs(length(m) - 0.10) < w * 0.5 ? 1.2 * fine : 0.0;      // hatches and round caps
    if (!coat && px < 0.05) { float along = min(f.x, far_.x) < min(f.y, far_.y) ? f.y : f.x, step_ = old ? 0.11 : 0.19; if ((abs(e - 0.055) < px * 0.5 || old && abs(m.y) < px * 0.5) && fract(along / step_) * step_ < max(px, 0.016)) v -= old ? 0.8 : 0.6; }
    if (kind == 0.0) { float k = h2(floor(vec2(l.x + l.z * 0.2, top ? l.y : l.z) / vec2(0.62, 0.31) + vec2(vn(l.xy * 3.0) * 0.35)) + 5.0); v += k > 0.88 ? 0.7 : k < 0.09 ? -0.6 : 0.0; }      // touched up again and again, as at sea
    if (kind == 2.0) { v += top ? (vn(l.xy * 0.9 + 3.0) - 0.45) * 1.1 : 0.0; float root = top ? 1.0 - smoothstep(0.3, 1.0, abs(abs(l.y) - 1.1)) : 0.0; bare = step(0.88, vn(l.xy * 8.0 + l.z * 5.0) * 0.62 + vn(l.xy * 2.3 + 5.0) * 0.38 + root * 0.10 + (e < 0.05 ? 0.09 : 0.0)); }      // bleached by the sun and trodden down to the metal
    v -= vn(vec2(l.x * 0.8, y * 9.0)) * smoothstep(0.35, 0.0, f.x / L) * (coat ? 0.2 : 0.7); return vec3(v * near, bare * near, gloss);
}
/// The finish of 2.0: sunlight against shade, the sky mirrored in paint and glass, and light through leaves. `day` is how much sun falls here.
vec3 finish(vec3 c, vec3 n, float pat, float day, float D, float kind, float gloss) {
    vec3 ray = normalize(to), b = lamp(), back = reflect(ray, n), h = normalize(b - ray); float ndv = clamp(-dot(n, ray), 0.0, 1.0), edge = pow(1.0 - ndv, 4.0), shine = max(dot(n, h), 0.0);
    c = lit(c * mix(shady(), sunny(), day) * (1.0 + 0.10 * n.z)); if (GOGGLES || pat < 24.0 && edge < 0.08) return min(c, vec3(0.95)); vec3 round_ = back.z > 0.0 ? heaven(back) : mix(veil(vec3(back.xy, 0.0)), lit(vec3(0.20, 0.27, 0.24)), clamp(-back.z * 4.0, 0.0, 1.0));
    if (pat == 25.0) c = mix(c, round_, kind == 1.0 ? 0.16 + 0.22 * gloss + 0.40 * edge : kind > 1.5 ? 0.03 + 0.22 * edge : 0.05 + 0.42 * edge) + sunny() * floor(pow(shine, kind == 1.0 ? 30.0 + 50.0 * gloss : 48.0) * day * 6.0 + 0.5 + D * 0.5) / 6.0 * (kind == 1.0 ? 0.75 : kind > 1.5 ? 0.18 : 0.50) * Sun.w;
    else if (pat == 26.0) c = mix(c * 0.8, round_, 0.30 + 0.60 * edge) + sunny() * step(0.5 + D * 0.4, pow(shine, 160.0)) * day * Sun.w;
    else if (pat == 24.0) c += sunny() * vec3(0.20, 0.24, 0.05) * pow(max(dot(ray, b), 0.0), 3.0) * Sun.w * (0.4 + 0.6 * day);
    else c = mix(c, round_, 0.14 * edge); return pat == 26.0 ? c : min(c, vec3(0.95));
}
void main() {
    if (dot(to, to) < 9.0) discard; if (mark.w != 0.0 && (torn(local) < 0.0) != (mark.w < 0.0)) discard;      // your own cockpit and canopy, which are drawn as a picture
    vec2 s = floor(gl_FragCoord.xy) + 0.5; float D = dither(s); gl_FragDepth = deep(z); if (mark.x > 2.5) { gl_FragDepth = deep(z) - 0.0006; Out = vec4(0.03, 0.03, 0.10, 0.42 * clamp(0.25 + Sun.w, 0.0, 1.0)); if (RICH) Out.a = 0.56 * clamp(0.25 + Sun.w, 0.0, 1.0) * (1.0 - 0.8 * Air.z) * open(Eye.xyz + to); return; }
    px = max(z / FOCAL, 0.004); vec3 g = cross(dFdx(to), dFdy(to)); g *= dot(g, to) > 0.0 ? -1.0 : 1.0; vec3 n = normalize(dir); if (dot(n, g) < 0.0) n = -n; vec3 l = local; float t = length(to), pat = floor(paint.y), row = paint.x, kind = floor((paint.y - pat) * 10.0 + 0.5); vec3 wear = vec3(0.0, 0.0, 0.5);
    vec3 a = abs(normalize(cross(dFdx(l), dFdy(l)) + vec3(1e-9))); vec2 w = a.z > 0.72 ? l.xy : a.y > a.x ? l.xz : l.yz;      // metres along the face, and up it
    float v = (0.30 + 0.09 * n.z + 0.62 * max(dot(n, vec3(-0.387, 0.560, 0.733)), 0.0)) * 7.2 + D * 0.8, glow = 0.0; bool wall = a.z <= 0.72; vec3 c = vec3(-1.0); float day = 0.0;
    if (RICH) {
        day = max(dot(n, lamp()), 0.0); if (day > 0.0) day *= open(Eye.xyz + to); v = (0.31 + 0.10 * n.z + 0.54 * day) * 7.2 + D * 0.5; day = clamp(floor(day * 5.0 + 0.5 + D * 0.7) / 5.0, 0.0, 1.0);
        if (mark.x > 0.5) v -= clamp(1.0 - l.z / 1.6, 0.0, 1.0) * 1.1 * vis(0.8);      // darker where a thing meets the ground
        if (pat == 24.0) v += (clamp(l.z / max(Size.w, 1.0), 0.0, 1.0) - 0.55) * 2.6;
        if (pat == 25.0) { wear = skin(l, a, kind); v += wear.x - max(v - 4.2, 0.0) * (kind == 2.0 ? 0.55 : 0.40); v -= smoothstep(Size.z * 0.55, Size.z, l.x) * vn(vec2(l.x * 1.3, (l.y + l.z) * 4.0)) * 1.3 * step(l.x, 0.0); }      // soot behind the engines
    }
    if (mark.x > 1.5) { Out = vec4(seen(tone(row, 5.5 + D * 3.0), s), 1.0); return; }                    // 2: flame, brighter than any daylight
    if (pat == 1.0 || pat == 2.0 || pat == 8.0 || pat == 9.0) {            // walls with windows
        if (wall) { vec2 size = pat == 2.0 ? vec2(3.3, 3.4) : pat == 8.0 ? vec2(4.4, 3.0) : pat == 9.0 ? vec2(3.0, 3.6) : vec2(2.6, 3.1), k = w / size, i = floor(k), f = fract(k); float id = h2(i + floor(mark.y * 91.0) + a.xy * 7.0), see = vis(size.x * 0.4);
            bool glass = pat == 2.0 ? f.x > 0.12 && f.x < 0.9 && f.y < 0.74 : pat == 8.0 ? f.x > 0.1 && f.y > 0.32 && f.y < 0.92 : pat == 9.0 ? f.x > 0.22 && f.y > 0.24 && f.y < 0.84 : f.x > 0.28 && f.x < 0.76 && f.y > 0.34 && f.y < 0.80;
            v += (vn(w / vec2(0.8, 3.0)) - 0.5) * 1.3 * vis(0.8) - 0.5 * step(f.y, 0.08); if (pat == 8.0 && f.y <= 0.32) v += 1.0; if (pat == 2.0 && f.y >= 0.74) { c = rp(vec3(80, 24, 30), vec3(150, 52, 44), vec3(200, 140, 70), vec3(240, 220, 170), id * 7.0); c *= 0.6 + v * 0.09; }
            if (glass) { if (see > 0.15) { c = pane(v * 0.55 + id * 2.2 + (f.y - 0.5) * 2.0); if (pat == 2.0) c *= 0.55; if (pat == 8.0 && f.y < 0.55 && f.x > 0.3) c = tone(row, v + 0.8); if (px < 0.12 && abs(f.x - 0.52) < 0.03) c = tone(row, v); glow = step(0.52, id) * see; } else v -= 1.3; } }
        else v += (vn(w / 2.0) - 0.5) * 1.2 * vis(2.0) + 0.3;
    }
    else if (pat == 3.0) v += (h2(floor(w / vec2(0.3, 0.45))) - 0.5) * 4.5 * vis(0.3);                              // a shop's sign
    else if (pat == 4.0) v += (sin(w.x * 18.0) * 0.8 - gap(w.y, 0.42, 0.08) * 1.4) * vis(0.35) + (vn(w / 1.7) - 0.5) * 1.6 * vis(1.7) + (h2(floor(w / vec2(0.35, 0.42))) - 0.5) * 1.2 * vis(0.35);      // roof tiles
    else if (pat == 5.0) v += sin((wall ? w.x : w.y) * 10.0) * 1.1 * vis(0.3) - gap(w.x, 3.0, 0.05) * 0.8 + (vn(w / vec2(1.2, 4.0)) - 0.5) * 1.2 * vis(1.2);      // ribbed sheet
    else if (pat == 6.0) v += (vn(w / 2.2) - 0.5) * 1.5 * vis(2.2) + (vn(w / 0.4) - 0.5) * 0.9 * vis(0.4) - gap(w.x, 3.0, 0.05) - (wall ? gap(w.y, 2.4, 0.05) : 0.0);
    else if (pat == 7.0) v += (h2(floor(w / vec2(0.5, 0.2) + vec2(mod(floor(w.y / 0.2), 2.0) * 0.5, 0.0))) - 0.5) * 1.8 * vis(0.22) - gap(w.y, 0.2, 0.03);
    else if (pat == 10.0) { v += 1.0 + (w.y - floor(w.y)) - D; if (gap(w.x, 1.1, 0.10) > 0.5) c = tone(row, v - 3.0); glow = 0.3; }      // big panes in a frame
    else if (pat == 11.0) v += -gap(w.y, 0.24, 0.03) * 1.3 + (h2(vec2(floor(w.x / 1.4), floor(w.y / 0.24))) - 0.5) * 1.4 * vis(0.24);
    else if (pat == 12.0) v += (sin(w.x * 4.2) * 0.7 + (vn(w / 0.5) - 0.5) * 1.4) * vis(0.5);                           // canvas over its hoops
    else if (pat == 13.0) { v -= gap(w.x + 0.3, 1.1, 0.03) * 1.6; if (wall && fract((w.x + 0.3) / 1.1) > 0.75 && fract(w.y) > 0.5 && fract(w.y) < 0.6) v += 2.0 * vis(0.1); }
    else if (pat == 14.0) { float k = vn(l.xy * 0.85 + l.z * 0.6 + mark.y * 40.0) * 0.6 + vn(l.xz * 1.7 + 9.0) * 0.4; v += (k > 0.56 ? -1.7 : k < 0.40 ? 0.9 : 0.0) * vis(0.9) + (vn(l.xy * 6.0 + l.z * 5.0) - 0.5) * vis(0.16) - gap(w.x, 1.3, 0.02) * 0.7 - (l.z < 1.0 ? (1.0 - l.z) * (vn(l.xz * 3.0) + 0.2) : 0.0); }      // camouflage, joints and mud
    else if (pat == 15.0) v += -gap(w.x, 0.9, 0.02) - gap(w.y, 0.8, 0.02) + (h2(floor(w / vec2(0.9, 0.8))) - 0.5) * 0.7 * vis(0.8);
    else if (pat == 16.0) v += (fract(w.x / 0.16) < 0.45 ? 1.6 : -0.6) * vis(0.16) + (vn(w * 2.0) - 0.5);                // track links
    else if (pat == 17.0) v += (h2(floor(w / vec2(0.55, 0.25) + vec2(mod(floor(w.y / 0.25), 2.0) * 0.5, 0.0))) - 0.5) * 1.5 * vis(0.25) - gap(w.y, 0.25, 0.04) * 1.3;
    else if (pat == 18.0) v += (vn(vec2(w.x / 0.7, w.y / 6.0)) - 0.5) * 2.0 * vis(0.7) - gap(w.y, 2.25, 0.05);
    else if (pat == 19.0) { v += -gap(w.x, 7.0, 0.06) * 0.6 - gap(w.y, 2.3, 0.05) * 0.5 + (vn(w / vec2(3.0, 1.5)) - 0.5) * 0.9 * vis(2.0); if (vn(vec2(w.x / 0.7, w.y / 5.0)) > 0.80 && px < 0.7) c = rp(vec3(60, 40, 40), vec3(110, 70, 56), vec3(150, 110, 90), vec3(190, 160, 130), v); }     // plates and streaks of rust
    else if (pat == 20.0 || pat == 21.0) {                                            // a ship's upper works; 21 has a row of bridge windows
        if (wall) { float y = pat == 21.0 ? fract(l.z / 3.9) * 3.9 : fract(l.z / 2.7) * 2.7; v += (vn(w / 1.8) - 0.5) * vis(1.8) - gap(w.x, 5.0, 0.05) * 0.6; float id = h2(vec2(floor(w.x / 2.4), floor(l.z / 2.7)));
            if (pat == 21.0 && y > 1.5 && y < 2.7) { c = gap(w.x, 1.3, 0.16) > 0.5 ? tone(row, v) : pane(v * 0.6 + 1.0 + D); glow = 0.35; } else if (pat == 20.0 && id > 0.72 && fract(w.x / 2.4) > 0.3 && fract(w.x / 2.4) < 0.7 && y < 2.0) v -= 1.8 * vis(0.9); else if (pat == 20.0 && length(vec2(fract(w.x / 2.4) - 0.5, (y - 1.5) / 2.4)) < 0.10) { c = pane(2.0); glow = id > 0.4 ? vis(0.3) : 0.0; } }
        else v += 0.2 - gap(w.x, 4.0, 0.06) * 0.6; }
    else if (pat == 22.0) v += -1.4 + (vn(w / 1.1) - 0.5) * 1.2 * vis(1.1) - gap(w.x, 6.0, 0.07) * 0.7;                       // a ship's deck
    else if (pat == 23.0) { v += (vn(w / 1.4) - 0.5) * vis(1.4); if (abs(w.y) < 0.3 || abs(abs(w.y) - 4.4) < 0.22) c = vec3(0.86, 0.85, 0.78); }
    else if (pat == 24.0) { float q = max(0.42, px * 1.2), k = h2(floor(w / q) + floor(mark.y * 50.0)), face = abs(dot(n, normalize(to))); if (face < 0.42 && k > face * 2.0 + 0.12 && px < 0.8) discard; v += (k - 0.5) * 2.8 + (vn(l.xy + l.z) - 0.5) * 1.4 - 1.1 + n.z * 1.2 + (mark.y - 0.5) * 1.4; }        // leaves, ragged at the edge
    else if (pat == 25.0 && RICH) v += (vn(vec2(l.x * 0.9, (l.y + l.z) * 6.0)) - 0.5) * 0.9 * vis(0.17) + (vn(l.xy * 0.6 + l.z) - 0.5) * 0.7 * vis(1.0);
    else if (pat == 26.0 && RICH) v += 0.4;
    else if (pat == 25.0) { v += (vn(vec2(l.x * 0.9, (l.y + l.z) * 6.0)) - 0.5) * 0.9 * vis(0.17) + (vn(l.xy * 0.6 + l.z) - 0.5) * 0.7 * vis(1.0); vec3 h = normalize(vec3(-0.387, 0.560, 0.733) - normalize(to)); v += pow(max(dot(n, h), 0.0), 34.0) * 2.4 * Sun.w; }      // an aircraft's painted skin: grime along the airflow and a little shine
    else if (pat == 26.0) { vec3 h = normalize(vec3(-0.387, 0.560, 0.733) - normalize(to)); v += pow(max(dot(n, h), 0.0), 60.0) * 6.0 * Sun.w + (1.0 - abs(dot(n, normalize(to)))) * 2.2; }      // canopy
    if (mark.w != 0.0) v += wounds(l); if (c.x < 0.0) c = tone(row, v); if (wear.y > 0.5) c = rp(vec3(62, 66, 74), vec3(112, 118, 124), vec3(162, 168, 170), vec3(214, 218, 212), v - 0.7); if (mark.x < 0.5 || CHAN) glow = 0.0; c = RICH ? finish(c, n, pat, day, D, kind, wear.z) : lit(c); if (NIGHT && glow > 0.25 && c.r >= 0.0) c = glow > 0.5 || h2(floor(w / 1.3)) > 0.4 ? vec3(1.0, 0.80, 0.44) : c;
    if (mark.z < 0.9) c = min(c * 1.10 + 0.02, vec3(1.0)); Out = vec4(seen(RICH ? far(c, t * mark.z, D, normalize(to), texture(Mist, gl_FragCoord.xy / Grid.xy)) : hazed(c, t * mark.z, D), s), 0.9 * deep(z));      // the last number lets the outline be drawn later
}
#endif

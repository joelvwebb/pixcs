#version 130
// What the land and everything that stands on it share: noise, colours, light, haze and distance. scene.rs has the same noise.
uniform vec4 Eye; uniform vec4 Fwd; uniform vec4 Right; uniform vec4 Up; uniform vec4 Sun; uniform vec4 Air; uniform vec4 Grid;     // where the sun is and how light it is; cloud gaps, sight, gloom below the cloud, and its height; the size of the picture in pixels and its focal length
#define FOCAL Grid.z
#define GOGGLES (Eye.w > 1.5)
#define NIGHT (!GOGGLES && Sun.w < 0.35)
#define STORM (Air.z * (1.0 - smoothstep(0.30, 0.55, Air.y)))
#define WARM (GOGGLES ? 0.0 : Sun.w * (1.0 - Sun.w) * 4.0)
vec3 lit(vec3 c) { if (GOGGLES) return c; return (c * mix(ARC ? vec3(0.21, 0.28, 0.45) : vec3(0.17, 0.22, 0.36), vec3(1.0), Sun.w) * mix(vec3(1.0), vec3(1.16, 0.90, 0.78), WARM) + vec3(3.0, 5.0, 14.0) / 255.0 * (1.0 - Sun.w)) * (1.0 - 0.32 * Air.z - 0.26 * STORM); }
float h2(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), f.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), f.x), f.y); }
float fbm(vec2 p) { return vn(p) * 0.6 + vn(p * 2.1 + 17.0) * 0.4; }
vec3 rp(vec3 a, vec3 b, vec3 c, vec3 d, float v) { float t = clamp(floor(v + 0.5), 0.0, 7.0) / 7.0 * 3.0; return (t < 1.0 ? mix(a, b, t) : t < 2.0 ? mix(b, c, t - 1.0) : mix(c, d, t - 2.0)) / 255.0; }
vec3 grass(float v) { return rp(vec3(31, 58, 42), vec3(53, 89, 47), vec3(95, 127, 60), vec3(147, 165, 82), v); }
vec3 snow(float v) { return rp(vec3(88, 106, 142), vec3(146, 166, 194), vec3(206, 217, 226), vec3(248, 249, 246), v); }
vec3 wheat(float v) { return rp(vec3(90, 63, 34), vec3(148, 112, 47), vec3(201, 161, 70), vec3(236, 209, 131), v); }
vec3 beet(float v) { return rp(vec3(26, 51, 38), vec3(44, 82, 48), vec3(71, 118, 59), vec3(122, 156, 80), v); }
vec3 soil(float v) { return rp(vec3(42, 29, 32), vec3(82, 58, 48), vec3(125, 93, 66), vec3(165, 132, 92), v); }
vec3 rice(float v) { return rp(vec3(35, 66, 44), vec3(64, 108, 50), vec3(112, 150, 62), vec3(171, 190, 98), v); }
vec3 shoal(float v) { return rp(vec3(34, 74, 92), vec3(52, 116, 128), vec3(104, 168, 162), vec3(190, 220, 206), v); }
vec3 sheet(float v) { return rp(vec3(30, 48, 66), vec3(54, 88, 108), vec3(92, 136, 146), vec3(168, 200, 196), v); }
vec3 wood(float v) { return rp(vec3(16, 35, 31), vec3(29, 58, 42), vec3(47, 85, 51), vec3(86, 121, 63), v); }
vec3 water(float v) { return rp(vec3(28, 51, 71), vec3(47, 90, 114), vec3(95, 141, 156), vec3(179, 207, 203), v); }
vec3 road(float v) { return rp(vec3(52, 52, 60), vec3(92, 91, 96), vec3(141, 138, 134), vec3(189, 183, 168), v); }
vec3 town(float v) { return rp(vec3(74, 58, 56), vec3(127, 102, 90), vec3(169, 148, 128), vec3(207, 192, 164), v); }
vec3 roof(float v) { return rp(vec3(46, 23, 32), vec3(106, 47, 44), vec3(163, 85, 60), vec3(207, 138, 92), v); }
vec3 sky(float v) { return rp(vec3(44, 79, 134), vec3(77, 124, 173), vec3(143, 180, 200), vec3(220, 220, 203), v); }
vec3 cloud(float v) { return rp(vec3(127, 139, 166), vec3(170, 179, 192), vec3(220, 220, 212), vec3(251, 247, 232), v); }
vec3 haze() { vec3 h = GOGGLES ? vec3(0.30) : mix(mix(vec3(0.10, 0.14, 0.24), vec3(0.71, 0.78, 0.80), Sun.w), vec3(0.80, 0.60, 0.52), WARM * 0.55); return mix(h, vec3(dot(h, vec3(0.33))) * vec3(0.74, 0.78, 0.82), Air.z) * (1.0 - 0.34 * STORM); }
float reach() { return min(26000.0 + Eye.z * 6.0, 70000.0); }
vec3 hazed(vec3 c, float t, float D) { float f = max(1.0 - exp(-pow(t / ((11500.0 + Eye.z * 3.0) * Air.y), 1.25)), smoothstep(reach() * 0.75, reach(), t)); return mix(c, haze(), clamp(floor((f + D * 0.06) * 18.0 + 0.5) / 18.0, 0.0, 1.0)); }
vec3 seen(vec3 c, vec2 s) { if (!GOGGLES) return c; float l = 0.10 + 0.85 * dot(c, vec3(0.30, 0.59, 0.11)) + (h2(floor(s) + floor(Fwd.w * 24.0) * 7.0) - 0.5) * 0.11; return vec3(l * 0.35, l, l * 0.42); }     // night vision: day light in one colour, with grain
float dither(vec2 s) { vec2 m = mod(floor(s), 2.0); return (m.y < 0.5 ? m.x * 2.0 : 3.0 - m.x * 2.0) / 4.0 - 0.375; }
float deep(float z) { return clamp(log2(max(z, 0.25) * 4.0) / 19.0, 0.0, 1.0); }      // the same small part of the distance at any range

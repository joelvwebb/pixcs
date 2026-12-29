//COARSE
out vec4 Out; in vec2 uv; uniform sampler2D Texture; uniform sampler2D Relief; uniform sampler2D Cover; uniform sampler2D Fine; uniform vec4 Field; uniform vec4 Ship;
#ifndef COARSE
uniform sampler2D Coarse; uniform sampler2D Mist;
#endif
vec2 cell(vec2 p) { return ((p - MID) / CELL + SIDE * 0.5 + 0.5) / SIDE; }
float along(vec2 p, vec2 a, vec2 b) { vec2 d = b - a; return distance(p, a + d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0)); }
float chalky(vec2 p) { float d = 1e9; d = min(d, along(p, vec2(100798.0, 4338.0), vec2(95821.0, -22357.0))); d = min(d, along(p, vec2(95821.0, -22357.0), vec2(81599.0, -28475.0))); d = min(d, along(p, vec2(-9422.0, -57951.0), vec2(-889.0, -60732.0))); d = min(d, along(p, vec2(-889.0, -60732.0), vec2(18311.0, -64625.0))); d = min(d, along(p, vec2(110043.0, -51277.0), vec2(115732.0, -45716.0))); d = min(d, along(p, vec2(3378.0, -200325.0), vec2(13333.0, -178079.0))); d = min(d, along(p, vec2(13333.0, -178079.0), vec2(65243.0, -155833.0))); d = min(d, along(p, vec2(65243.0, -155833.0), vec2(95821.0, -139149.0))); d = min(d, along(p, vec2(-117509.0, -74635.0), vec2(-86221.0, -82978.0))); d = min(d, along(p, vec2(-148087.0, -80197.0), vec2(-139553.0, -76860.0))); return 1.0 - clamp((d - 3500.0) / 1500.0, 0.0, 1.0); }
float timber(float y) { return ARC ? 420.0 - max(y, 0.0) * 0.0022 : BARE ? -1.0 : 3000.0; }
float wet(vec2 p) { return DUST && !GULF && (p.x > 60000.0 || p.x > -60000.0 && p.y > -24400.0 - min((p.x - 26532.0) * (p.x - 26532.0) / 600.0, 90.0)) ? 175.0 + clamp((p.x - 92088.0) / 169214.0, 0.0, 1.0) * 370.0 : 0.0; }      // where water stands, as in land.rs
float cliff(vec2 p, float shore) { return GULF ? 0.35 : DUST ? 1.3 + 4.7 * (1.0 - smoothstep(700.0, 1800.0, distance(p, vec2(26532.0, -24400.0)))) : ARC ? 0.4 + shore * 0.0016 : !COAST ? 0.35 : shore > 700.0 ? 3.0 : 0.35 + 2.65 * chalky(p); }
// the finer map of the Thames and of the cliffs of Dover, as in land.rs: height, way to the water, how far it counts, and 1 for Dover
vec4 close(vec2 p) {
    if (!COAST) return vec4(0.0); vec2 q = (p - vec2(-46500.0, 5500.0)) / 25.0, size = vec2(2048.0, 656.0); float row = 0.0, dover = 0.0;
    if (p.x > 60000.0) { q = (p - vec2(80300.0, -29900.0)) / 25.0; size.x = 768.0; row = 656.0; dover = 1.0; } if (min(q.x, q.y) < 1.0 || q.x >= size.x - 1.0 || q.y >= size.y - 1.0) return vec4(0.0);
    q += vec2(-0.5, row - 0.5); ivec2 i = ivec2(floor(q)); q = fract(q); vec4 t = mix(mix(texelFetch(Fine, i, 0), texelFetch(Fine, i + ivec2(1, 0), 0), q.x), mix(texelFetch(Fine, i + ivec2(0, 1), 0), texelFetch(Fine, i + ivec2(1, 1), 0), q.x), q.y);      // blended here, because some graphics chips round the steep places into steps
    return vec4((t.r * 65280.0 + t.g * 255.0) / 16.0, (t.b - 0.5) * 500.0, t.a, dover);
}
float chalkcap(float shore) { return 1.5 + max(shore - 8.0, 0.0) * 6.0; }
// the heights are blended here for the same reason: in the two bytes of one a rounding step is sixteen metres
vec4 sharp(vec2 p) { vec2 q = cell(p) * SIDE - 0.5; ivec2 i = ivec2(floor(q)), n = ivec2(int(SIDE) - 1); q = fract(q); ivec2 a = clamp(i, ivec2(0), n), b = clamp(i + 1, ivec2(0), n); return mix(mix(texelFetch(Texture, a, 0), texelFetch(Texture, ivec2(b.x, a.y), 0), q.x), mix(texelFetch(Texture, ivec2(a.x, b.y), 0), texelFetch(Texture, b, 0), q.x), q.y); }
bool exact = false;      // for the slope of the ground in the 2.0 graphics: a chip blends the two bytes of a height too roughly, which leaves stripes
vec4 relief(vec2 p) { vec2 q = (p / 40.0 + 0.5); if (!exact) return texture(Relief, q / 512.0); q -= 0.5; ivec2 i = ivec2(floor(q)), n = ivec2(511); q = fract(q); return mix(mix(texelFetch(Relief, i & n, 0), texelFetch(Relief, (i + ivec2(1, 0)) & n, 0), q.x), mix(texelFetch(Relief, (i + ivec2(0, 1)) & n, 0), texelFetch(Relief, (i + ivec2(1, 1)) & n, 0), q.x), q.y); }
vec3 raw(vec2 p) {
    vec4 m = sharp(p), r = relief(p), f = close(p); float shore = (m.b - 0.5) * 2000.0, bump = (r.r * 65280.0 + r.g * 255.0) / 65535.0 - 0.5, h = (m.r * 65280.0 + m.g * 255.0) / 16.0 + bump * m.a * 480.0 + (ARC ? (0.15 - abs(bump)) * m.a * m.a * 2400.0 : 0.0);      // where the relief changes sign the ice has left a sharp ridge
   
    if (f.z > 0.0) { float s = abs(f.y) > 245.0 ? sign(f.y) * max(abs(f.y), abs(shore)) : f.y; shore = mix(shore, s, f.z) + (r.a - 0.5) * mix(260.0, f.w > 0.5 ? 40.0 : 8.0, f.z); h = mix(h, f.x + bump * 2.0, f.z); } else shore += (r.a - 0.5) * (DUST ? 90.0 : 260.0);
    float low = wet(p); if (shore <= 0.0) return vec3(low, shore, 0.0); bool chalk = f.w > 0.5 && f.z > 0.5; float cap = low + (chalk ? chalkcap(shore) : f.z > 0.5 ? 2.0 + shore * 0.5 : 2.0 + shore * cliff(p, shore));
    return vec3(min(max(h, low + 1.0), cap + smoothstep(700.0, 950.0, shore) * 5000.0), shore, m.a > 0.01 && !(chalk && shore < 300.0) ? r.b + m.a * 0.5 - 0.05 + (PAC ? 0.14 : 0.0) : 0.0);
}
float tall(vec3 l) { return l.z > 0.40 && !(DUST && l.x < 1400.0) ? 22.0 : 3.0; }      // how high to keep a ray that feels its way: over the trees, or just over bare ground
bool park(vec2 p, vec4 g) { vec2 q = (p - g.xy) / g.zw; q *= q; return dot(q, q) < 1.0; }
vec3 land(vec2 p) { vec3 l = raw(p); if (l.z > 0.56 && (l.x > timber(p.y) || DUST && l.x < 1450.0 || ARC && l.y < 70.0 || texture(Cover, cell(p)).r > 0.4)) l.z = 0.0; return l; }
// tree crowns: how far the leaves here stay below the top of the wood, 0 to 1, and a number for the tree
vec2 crown(vec2 p) { vec2 q = p / 11.0, i = floor(q); float near = 9.0, id = 0.0; for (int k = 0; k < 4; k++) { vec2 c = i + vec2(mod(float(k), 2.0), floor(float(k) / 2.0)) - step(fract(q), vec2(0.5)); vec2 d = q - c - 0.5 - (vec2(h2(c), h2(c + 71.0)) - 0.5) * 0.5; float e = dot(d, d) * (1.1 + h2(c + 9.0)); if (e < near) { near = e; id = h2(c + 33.0); } } return vec2(min(near, 1.0), id); }
float top(vec2 p, float t) { vec3 l = land(p); return l.x + (l.z > 0.56 ? t < 1800.0 ? 16.0 - (ARC ? 15.0 * sqrt(crown(p).x) : 9.0 * crown(p).x) : 14.0 : 0.0); }
vec2 turn(vec2 d, vec2 f) { return vec2(d.x * f.y - d.y * f.x, dot(d, f)); }
float edge(vec2 l) { float y = l.y, a = y < -150.0 ? 30.0 : y < 60.0 ? 37.0 : 37.0 - 21.0 * (y - 60.0) / 106.0, b = y < -130.0 ? 28.0 : y < 80.0 ? 42.0 : y < 100.0 ? 42.0 - (y - 80.0) : 22.0 - 6.0 * (y - 100.0) / 66.0; return min(min(a - l.x, l.x + b), 166.0 - abs(y)); }
bool hull(vec3 l) { return l.z > 14.0 ? edge(l.xy) > 0.0 : abs(l.x) < 20.0 * clamp((170.0 - l.y) / 70.0, 0.0, 1.0) && l.y > -158.0 && l.y < 150.0; }
vec3 deck(vec3 l, float t, float D) {
    float grain = (vn(l.xy / 0.7) - 0.5) + (vn(l.xy / vec2(5.0, 11.0)) - 0.5), px = max(0.2, t / FOCAL * 0.5), e = edge(l.xy); if (l.z < 19.9) return l.z > 14.0 ? road(2.0 + D) : l.z < 2.5 ? roof(1.5 + D) : road(3.2 + D + l.z * 0.08);
    vec2 s = turn(l.xy - vec2(8.0, -166.0), vec2(-0.15643, 0.98769)); vec3 c = road(1.7 + grain * 0.9 + D * 0.7 - (abs(s.x) < 7.0 && s.y < 160.0 ? 0.8 : 0.0)), white = vec3(0.90, 0.89, 0.83); bool on = s.y > 4.0 && s.y < 236.0;
    if (on && (abs(abs(s.x) - 13.0) < px || (abs(s.x) < px && fract(s.y / 14.0) < 0.6))) c = abs(s.x) < 5.0 ? vec3(0.93, 0.76, 0.32) : white; if (on && abs(s.x - 17.0) < px && fract(s.y / 5.0) < 0.5) c = roof(5.0);
    for (int i = 0; i < 4; i++) { float w = abs(s.y - 55.0 - 12.0 * float(i)); if (w < max(0.25, px * 0.6) && abs(s.x) < 17.0) c = road(6.0); }
    if (l.y > 60.0 && l.y < 160.0 && min(abs(l.x - 13.0), abs(l.x + 9.0)) < max(0.5, px)) c = road(4.8); if (abs(l.x - 26.0) < 11.0 && (abs(l.y - 35.0) < 13.0 || abs(l.y + 85.0) < 13.0) && (abs(l.x - 16.0) < px || abs(abs(abs(l.y + 25.0) - 60.0) - 12.5) < px)) c = road(4.0);
    if (e < 1.2 + px) c = white; c = lit(c); if (NIGHT) { if ((e < 1.2 + px && fract(l.y / 12.0) < 0.12) || (on && abs(abs(s.x) - 13.0) < px * 1.5 && fract(s.y / 12.0) < 0.15) || (on && abs(s.x) < px && fract(s.y / 14.0) < 0.2)) c = vec3(1.0, 0.84, 0.48); } return c;
}

float px;                                     // metres that one pixel covers here, a little more where the ground is seen at a flat angle
float vis(float size) { return clamp(size / px * 0.5 - 0.5, 0.0, 1.0); }      // whether something of this size can be made out
float grains(vec2 p) { float g = 0.0; if (px < 0.4) g += (vn(p / 0.45) - 0.5) * 1.5 * vis(0.45); if (px < 2.2) g += (vn(p / 2.3 + 9.0) - 0.5) * 1.5 * vis(2.3); if (px < 12.0) g += (vn(p / 13.0 + 31.0) - 0.5) * 1.4 * vis(13.0); return g; }      // what is too small to see is not worked out
// roofs of the houses seen from above, their shadows, and the streets between them. Near by scene.rs puts real houses on the same plots
vec3 sands(float v) { return rp(vec3(94, 66, 48), vec3(156, 120, 84), vec3(202, 170, 126), vec3(238, 216, 176), v); }
vec3 streets(vec2 p, float lum, float t, float grain, out float glow) {
    vec2 k = p / 27.0, i = floor(k), f = fract(k), b = floor(k / vec2(4.0, 3.0)), g = mod(i, vec2(4.0, 3.0)); float r = h2(i + 7.0), far = smoothstep(4.0, 11.0, px), block = h2(b + 3.0); glow = 0.0;
    vec3 yard = GULF ? sands(lum + 0.6 + grain * 1.2) : town(lum - 0.6 + grain * 1.4), mean = town(lum + (GULF ? 0.7 : 0.0) + (block - 0.5) * 2.2 + (h2(floor(p / 54.0)) - 0.5) * 2.4 * (1.0 - smoothstep(18.0, 45.0, px))), c = yard;
    vec2 e = vec2(g.x + f.x, g.y + f.y) * 27.0; bool lane = e.x < 7.0 || e.y < 6.0, park = block > 0.93;
    if (park) c = grass(lum + grain * 2.0 + (vn(p / 9.0) - 0.5) * 3.0);
    else if (r > 0.12 && t > 1500.0) {
        vec2 lo = vec2(g.x < 0.5 ? 9.5 : 2.0, g.y < 0.5 ? 8.5 : 2.0) / 27.0, hi = vec2(25.5, 24.5) / 27.0; float kind = fract(r * 37.0);
        if (f.x > lo.x && f.x < hi.x && f.y > lo.y && f.y < hi.y) c = GULF ? (kind < 0.62 ? sands(lum + 1.9 + r * 1.2 + (f.y > 0.55 ? 0.5 : 0.0)) : kind < 0.88 ? road(lum + 2.6 + r) : town(lum + 3.2)) : kind < 0.38 ? roof(lum + (f.y > 0.55 ? 1.6 : -0.6) + r) : kind < 0.72 ? road(lum + 1.7 + r * 1.5) : kind < 0.88 ? sheet(lum + 0.6 + (f.y > 0.55 ? 1.0 : 0.0)) : town(lum + 3.0);
        else if (f.x > lo.x + 0.12 && f.y < hi.y - 0.12 && !lane) c = yard * 0.62;
    }
    if (lane) { c = road(lum - 0.3 + grain); if (abs(e.x - 3.5) < 0.25 && fract(p.y / 9.0) < 0.5 && px < 0.8) c = road(7.0); }
    if (!CHAN && r > 0.5 && length(f - vec2(0.55)) < max(0.12, px / 27.0)) glow = 1.0;
    if (park) mean = grass(lum + 0.4); if (GULF && !park) mean = mix(mean, sands(lum + 1.5 + (block - 0.5) * 2.2 + (h2(floor(p / 54.0)) - 0.5) * 1.6 * (1.0 - smoothstep(18.0, 45.0, px))), 0.75); if (min(e.x, e.y) < px * 0.7 && px > 7.0) mean *= 0.90; return mix(c, mean, floor(far * 4.0 + 0.5) / 4.0);
}
// one paddy or vegetable plot. `f` runs over the plot in metres
vec3 plot(vec2 at, vec2 f, float lum, float grain, float t) {
    float kind = h2(at + 5.0), tone = (h2(at + 19.0) - 0.5) * 1.3, rows = sin(f.y * 6.2832 / 3.4) * 0.8 * vis(1.7) + sin(f.x * 6.2832 / 0.9) * 0.6 * vis(0.45); lum += tone;
    if (kind < 0.42) return rice(lum + 0.5 + grain * 0.9 + rows * 0.5);
    if (kind < 0.56) return wheat(lum + 0.9 + grain * 0.9 + rows * 0.5);
    if (kind < 0.62) { float w = vn(f / vec2(30.0, 14.0) + Fwd.w * 0.1); return mix(water(lum + 1.4 + w * 1.6), rice(lum), step(0.45, fract(f.x / 1.8)) * 0.5 * vis(0.9)); }      // flooded, the young plants just above the water
    if (kind < 0.80) return beet(lum + 0.4 + grain + rows * 1.3);
    if (kind < 0.90) return soil(lum + 0.8 + grain * 0.8 + rows); return grass(lum + grain * 1.5 + (vn(f / 6.0) - 0.5) * 2.0);
}
vec3 fields(vec2 p, vec2 q, float lum, float grain, float t) {
    vec2 b = floor(q / vec2(320.0, 300.0)), e = q - b * vec2(320.0, 300.0), size = h2(b + 2.0) < 0.5 ? vec2(80.0, 50.0) : vec2(40.0, 100.0); vec2 i = floor(e / size), f = e - i * size; float edge = min(min(f.x, size.x - f.x), min(f.y, size.y - f.y)), lane = min(min(e.x, 320.0 - e.x), min(e.y, 300.0 - e.y));
    vec3 c = plot(b * 8.0 + (px > 14.0 ? floor(i / 2.0) * 2.0 : i), f, lum, grain, t);
    if (edge < max(0.9, px * 0.5) && px < 5.0) c = mix(c, grass(lum - 0.6 + grain * 2.0), px < 2.0 ? 1.0 : 0.5);
    if (lane < max(3.2, px * 0.5) && px < 22.0) { c = mix(c, lane < 1.8 && lane > 0.5 && px < 2.0 ? soil(lum + 1.5 + grain) : grass(lum - 0.3 + grain * 1.6), px < 8.0 ? 1.0 : 0.5); if (e.x > 8.0 && e.x < 11.0 && px < 3.0) c = water(lum + 0.5); }
    // rows of trees along the lanes, with the shadow they throw
    vec2 tree = floor(q / 13.0), o = q / 13.0 - tree - 0.5; if (t > 1500.0 && px < 16.0 && lane < 13.0 && h2(b + (e.x < 13.0 ? 40.0 : e.y < 13.0 ? 60.0 : 80.0)) > 0.5 && h2(tree + 11.0) > 0.35) { float d = length(o); if (d < 0.40) c = wood(lum + 1.2 - (o.x - o.y) * 5.0); else if (d < 0.62 && o.x - o.y > 0.0) c *= 0.66; }
    return c;
}
// the fields of England and France: pasture, corn and roots behind hedges, small and deep between the hedges of Normandy
vec3 hedged(vec2 p, vec2 q, float lum, float grain, float t) {
    bool bocage = !STEPPE && p.x < 7000.0 + 9000.0 * vn(p / 21000.0) && p.y < -198000.0; vec2 size = bocage ? vec2(125.0, 95.0) : STEPPE ? vec2(1150.0, 760.0) : vec2(260.0, 190.0); float bent = floor(q.y / size.y); q.x += h2(vec2(bent, 3.0)) * size.x; vec2 i = floor(q / size), f = q - i * size;
    if (h2(i + 51.0) < 0.35) { size.x *= 0.5; i.x = i.x * 2.0 + step(size.x, f.x); f.x = mod(f.x, size.x); } float edge = min(min(f.x, size.x - f.x), min(f.y, size.y - f.y)), kind = h2(i + 5.0), rows = sin((h2(i + 8.0) < 0.5 ? f.x : f.y) * 6.2832 / 3.4) * 0.8 * vis(1.7); lum += (h2(i + 19.0) - 0.5) * 1.2; vec3 c;
    if (kind < (bocage ? 0.66 : 0.36)) c = grass(lum + 0.5 + grain * 1.3 + (vn(f / 9.0) - 0.5) * 1.6 * vis(9.0));
    else if (kind < 0.74) c = HARVEST ? wheat(lum + (kind < 0.55 ? 0.9 : 1.7) + grain * 0.8 + rows * (kind < 0.55 ? 0.3 : 0.9)) : mix(rice(lum + 0.8 + grain * 0.8 + rows * 0.3), wheat(lum + 0.6), 0.25);
    else if (STEPPE && kind < 0.82) c = mix(wheat(lum + 2.6 + grain), vec3(0.93, 0.70, 0.12) * (0.62 + 0.06 * lum), 0.55 + 0.25 * rows * vis(3.4));       // sunflowers
    else if (kind < 0.88) c = beet(lum + 0.6 + grain + rows * 1.1); else c = soil(lum + (HARVEST ? 1.3 : 0.8) + grain * 0.8 + rows);
    float wide = bocage ? 3.4 : 1.9; if (edge < max(wide, px * 0.6) && px < 26.0 && h2(i + 27.0) > 0.12) { float leaf = h2(floor(p / max(1.4, px * 1.3))); c = mix(c, wood(lum + 0.2 + leaf * 1.6), px < 9.0 ? 1.0 : 0.55); }
    else if (edge < wide * 2.2 && px < 3.0 && f.x < size.x * 0.5) c *= 0.78;
    vec2 tree = floor(q / 15.0), o = q / 15.0 - tree - 0.5; if (t > 1500.0 && px < 16.0 && edge < 10.0 && h2(tree + 11.0) > (bocage ? 0.45 : 0.72)) { float d = length(o); if (d < 0.38) c = wood(lum + 0.9 - (o.x - o.y) * 4.0); else if (d < 0.58 && o.x - o.y > 0.0) c *= 0.7; }
    vec2 way = abs(fract(q / vec2(1900.0, 1500.0) + 0.013 * sin(q.yx / 240.0)) - 0.5) * vec2(1900.0, 1500.0); float lane = min(950.0 - way.x, 750.0 - way.y); if (lane < max(2.6, px * 0.5) && px < 14.0) c = mix(c, road(lum + 0.8 + grain), px < 6.0 ? 1.0 : 0.5);
    return c;
}
vec3 sea(vec2 p, float shore, float lum, float broad, float D, vec3 ray) {
    float deepness = smoothstep(-20.0, 900.0, -shore), time = Fwd.w; vec2 w = turn(p, vec2(0.5, 0.866));
    float swell = 0.0, chop = 0.0; if (px < 27.0) swell = (vn(w / vec2(95.0, 28.0) + vec2(0.0, time * 0.12)) - 0.5) * 1.9 * vis(28.0); if (px < 6.3) chop = (vn(w / vec2(21.0, 6.5) + vec2(time * 0.11, time * 0.35)) - 0.5) * 1.7 * vis(6.5); if (px < 1.6) chop += (vn(w / vec2(5.0, 1.7) + vec2(0.0, time * 0.8)) - 0.5) * 1.3 * vis(1.7);
    float v = 3.4 - deepness * 1.9 + swell + chop + broad * 1.3 + D * 0.8; vec3 c = mix(ARC ? mix(shoal(v), water(v + 0.3), 0.72) : shoal(v + 1.0), water(v), clamp(floor(deepness * 5.0 + 0.5 + D) / 5.0, 0.0, 1.0));
    if (px < 3.6) { float cap = vn(w / vec2(11.0, 2.6) + vec2(time * 0.1, time * 0.3)) * vn(w / 130.0 + 7.0); if (cap > 0.66 - Air.z * 0.10) c = water(7.0); }
    vec3 h = normalize(Sun.xyz - ray); float shine = pow(clamp(h.z, 0.0, 1.0), 90.0) + (swell + chop) * 0.09; if (!GOGGLES && Sun.w > 0.15 && shine > 0.72 - D * 0.3) c = mix(c, vec3(1.0, 0.93, 0.75), 0.55 * (1.0 - Air.z));
    if (shore > -80.0) { float wave = vn(p / 34.0), roll = -shore + wave * 9.0; if (roll < 5.0 + 2.5 * sin(time * 0.6 + wave * 6.0) || (roll < 62.0 && fract(roll / 21.0 + time * 0.09) < 0.17 * vis(9.0) && vn(p / 11.0 + 5.0) > 0.4)) c = water(7.0); }     // surf coming in
    return c;
}
// the pack: floes of many sizes with dark water between them, tight in the middle and loose at the edge; on lakes one white sheet with the marks of the wind
vec3 ice(vec2 p, float thick, float lum, float grain, vec3 open) {
    float d = 1.0, id = 0.0; vec2 q = p + (vec2(vn(p / 190.0), vn(p / 190.0 + 40.0)) - 0.5) * 150.0; float big = px > 60.0 ? 900.0 : 260.0; q /= big; vec2 i = floor(q); float a = 9.0, b = 9.0;
    for (int k = 0; k < 9; k++) { vec2 c = i + vec2(mod(float(k), 3.0), floor(float(k) / 3.0)) - 1.0; vec2 e = q - c - vec2(h2(c), h2(c + 71.0)); float s = dot(e, e); if (s < a) { b = a; a = s; id = h2(c + 33.0); } else b = min(b, s); }
    d = (sqrt(b) - sqrt(a)) * big; float lead = mix(90.0, 5.0, thick); vec3 floe = snow(lum + 0.9 + (id - 0.5) * 1.1 + grain * 0.7 + (vn(p / vec2(60.0, 14.0)) - 0.5) * 1.1 * vis(14.0));
    if (id > thick * 1.6) return open; if (d < max(lead, px * 0.4)) return mix(open, floe, clamp(px / 90.0, 0.0, 0.75) * thick); if (d < lead + max(3.0, px * 0.5)) return snow(lum + 2.3); return floe;
}
// tundra in winter: wind has swept the ridges and filled the hollows, birch scrub shows through, rock stands bare where it is steep
vec3 fell(vec2 p, vec3 l, float lum, float broad, float grain, float steep) {
    float drift = (vn(vec2(p.x * 0.8 + p.y * 0.6, p.y * 0.8 - p.x * 0.6) / vec2(46.0, 9.0)) - 0.5) * 1.0 * vis(9.0) + (vn(p / 150.0) - 0.5) * 1.1 * vis(150.0); vec3 c = snow(lum + 0.7 + drift + grain * 0.5 + broad * 0.7);
    float bare = steep + (vn(p / 75.0) - 0.5) * 0.16 + (vn(p / 19.0) - 0.5) * 0.09 * vis(19.0); if (bare > 0.25) c = mix(road(lum - 0.9 + grain * 1.3 + sin(l.x * 0.22 + broad * 24.0) * 0.9 * vis(12.0)), soil(lum - 0.4 + grain), 0.35); else if (bare > 0.20) c = mix(c, road(lum - 0.3 + grain), 0.45);
    if (l.x < timber(p.y) + 90.0 && steep < 0.2) { float scrub = vn(p / 230.0 + 9.0) * 0.6 + vn(p / 37.0) * 0.4; float k = smoothstep(0.52, 0.72, scrub + broad * 0.2); if (px < 7.0) { if ((RICH ? vn(p / 1.7) * 0.55 + vn(p / 0.6 + 7.0) * 0.45 + 0.12 : h2(floor(p / max(0.9, px * 1.2)))) < k * 0.30 + (RICH ? 0.13 : 0.0)) c = mix(c, mix(soil(lum - 0.6 + grain), wood(lum), 0.4), 0.7); } else c = mix(c, soil(lum - 0.2), k * 0.24); }
    return c;
}
// the desert: pale fans of gravel with bushes, washes, dark lava, and bare rock in bands on the steep faces, buff in Nevada and red in Utah and Arizona
vec3 redrock(float v) { return rp(vec3(78, 34, 30), vec3(142, 70, 48), vec3(196, 112, 74), vec3(236, 178, 130), v); }
vec3 desert(vec2 p, vec3 l, float lum, float broad, float grain, float steep, float salt, float t) {
    float red = GULF ? 0.0 : smoothstep(45000.0, 135000.0, p.x + (vn(p / 26000.0) - 0.5) * 80000.0); if (!GULF && p.x < -196000.0 && p.y < 60000.0) red = max(red, 0.45);
    if (salt > 0.5) { vec2 q = p / 7.0 + (vec2(vn(p / 5.0), vn(p / 5.0 + 9.0)) - 0.5) * 0.7, f = abs(fract(q) - 0.5); vec3 c = mix(sands(lum + 2.6 + grain * 0.4 + broad), vec3(0.95, 0.92, 0.85), 0.55); if (max(f.x, f.y) > 0.46) c *= 1.0 - 0.16 * vis(5.0); return mix(sands(lum + 1.8), c, smoothstep(0.5, 0.62, salt + (vn(p / 60.0) - 0.5) * 0.2)); }
    float fan = (vn(p / 420.0) - 0.5) * 1.1 + broad * 1.3; vec3 c = mix(sands(lum + 0.9 + fan + grain * 1.1), redrock(lum + 1.3 + fan + grain * 1.1), red);
    float wash = abs(vn(p / vec2(210.0, 260.0) + 31.0) - 0.5) + abs(vn(p / 70.0 + 3.0) - 0.5) * 0.25; if (wash < 0.045 && steep < 0.12) c = mix(c, sands(lum + 2.5 + grain), 0.75 * vis(16.0) + 0.1);
    if (steep < 0.2) { float cover = smoothstep(0.30, 0.75, vn(p / 330.0 + 5.0)); vec2 i = floor(p / 3.4), o = p / 3.4 - i - 0.5 - (vec2(h2(i), h2(i + 7.0)) - 0.5) * 0.6; float d = length(o); if (px < 3.0 && h2(i + 3.0) < 0.16 + cover * 0.4) { if (d < 0.25) c = mix(c, rp(vec3(38, 48, 31), vec3(76, 90, 56), vec3(124, 135, 90), vec3(176, 178, 132), lum + grain), 0.9); else if (d < 0.42 && o.x - o.y > 0.0) c *= 0.80; } else if (px >= 3.0) c = mix(c, rp(vec3(38, 48, 31), vec3(96, 96, 66), vec3(140, 136, 96), vec3(186, 180, 136), lum + 0.4), 0.10 + cover * 0.16 + smoothstep(1100.0, 1500.0, l.x) * 0.2); }
    float bare = steep + (vn(p / 75.0) - 0.5) * 0.12 + (vn(p / 19.0) - 0.5) * 0.08 * vis(19.0); if (bare > 0.10) {
        float z = l.x + (vn(p / 900.0) - 0.5) * 60.0 + (vn(p / 40.0) - 0.5) * 5.0, bed = vn(vec2(z / 34.0, 3.0)), thin = (vn(vec2(z / 6.0, 11.0)) - 0.5) * 1.6 * vis(6.0) + (vn(vec2(z / 1.6, 17.0)) - 0.5) * 1.0 * vis(1.6), crack = (vn(vec2((p.x + p.y) / 9.0, z / 60.0)) - 0.5) * 1.3 * vis(9.0);
        vec3 buff = mix(sands(lum + (bed - 0.5) * 2.6 + thin + crack), soil(lum + 0.8 + thin + crack), step(0.62, vn(p / 5200.0 + 40.0)) * 0.6), rust = bed > 0.66 ? sands(lum + 0.9 + thin + crack) : bed < 0.30 ? redrock(lum - 0.9 + thin + crack) : redrock(lum + 0.4 + thin + crack);
        c = mix(c, mix(buff, rust, step(0.5, red + (bed - 0.5) * 0.3)), smoothstep(0.10, 0.19, bare)); if (steep < 0.34 && thin < -0.35) c = mix(c, soil(lum - 0.5), 0.25); }
    return c;
}
/// The sea of 2.0: waves with a slope, which mirror the sky and glitter under the sun.
vec3 ocean(vec2 p, float shore, float broad, float D, vec3 ray, float open) {
    float time = Fwd.w, deepness = smoothstep(-20.0, 900.0, -shore), rough = 0.0; vec2 w = turn(p, vec2(0.5, 0.866)), g = vec2(0.0);
    for (int i = 0; i < 4; i++) { vec2 size = i == 0 ? vec2(150.0, 46.0) : i == 1 ? vec2(37.0, 13.0) : i == 2 ? vec2(9.0, 3.6) : vec2(2.6, 1.1); float tall = i == 0 ? 0.20 : i == 1 ? 0.24 : i == 2 ? 0.26 : 0.22, see = vis(size.y); if (see > 0.02) { vec2 q = w / size + vec2(time * 0.05 * float(i + 1), time * (0.10 + 0.17 * float(i))); float a = vn(q); g += (vec2(vn(q + vec2(0.35, 0.0)), vn(q + vec2(0.0, 0.35))) - a) * tall * see; } rough += tall * (1.0 - see) * 0.16; }
    g *= 0.8 + 0.9 * Air.z; vec2 tilt = turn(g, vec2(-0.5, 0.866)); vec3 n = normalize(vec3(-tilt, 1.0)), back = reflect(ray, n); back.z = abs(back.z) + rough * 0.6; back = normalize(back); float look = clamp(-dot(ray, n), 0.0, 1.0), mirror = 0.02 + 0.98 * pow(1.0 - max(look, rough * 1.3), 5.0);
    vec3 deepc = ARC ? vec3(0.035, 0.125, 0.165) : vec3(0.030, 0.150, 0.235), pale = ARC ? vec3(0.13, 0.31, 0.33) : CHAN ? vec3(0.17, 0.33, 0.33) : vec3(0.14, 0.42, 0.44), body = lit(mix(pale, deepc, clamp(floor(deepness * 7.0 + 0.5 + D) / 7.0, 0.0, 1.0)) * (0.92 + broad * 0.5 + g.y * 2.2)) * mix(0.72, 1.0, open);
    vec3 c = mix(body, heaven(back) * mix(0.80, 1.0, open), clamp(mirror, 0.0, 0.92)); vec3 l = Sun.w > 0.12 ? normalize(vec3(Sun.xy, max(Sun.z, 0.05))) : lamp(); float hot = pow(max(dot(back, l), 0.0), mix(420.0, 26.0, clamp(rough * 7.0, 0.0, 1.0))) * (1.0 - Air.z) * open * (Sun.w > 0.12 ? 1.0 : 0.25); c += sunny() * floor(hot * 5.0 + 0.5 + D * 1.3) / 5.0 * mix(0.95, 0.42, clamp(rough * 7.0, 0.0, 1.0));
    float foam = 0.0; if (px < 4.5) foam = smoothstep(0.80 - Air.z * 0.16, 0.90 - Air.z * 0.16, vn(w / vec2(13.0, 3.0) + vec2(time * 0.1, time * 0.3)) * (0.35 + 0.9 * vn(w / 140.0 + 7.0)) + g.y * 0.5) * vis(3.0) * smoothstep(0.30, 0.62, vn(w / vec2(2.6, 0.9) + time * 0.2) * 0.6 + vn(w / vec2(0.8, 0.35)) * 0.4 + 0.12 * (1.0 - vis(0.9))); if (shore > -95.0) { float wave = vn(p / 34.0), roll = -shore + wave * 9.0, beach = smoothstep(0.45, 0.85, length(vec2(raw(p + vec2(25.0, 0.0)).y - shore, raw(p + vec2(0.0, 25.0)).y - shore)) / 25.0) * smoothstep(0.22, 0.60, vn(w / vec2(2.6, 0.9) + time * 0.2) * 0.6 + vn(w / vec2(0.8, 0.35)) * 0.4 + 0.2 * (1.0 - vis(0.9)));      // no surf in the middle of a river, where the way to the shore hardly changes
        foam = max(foam, max(1.0 - smoothstep(3.0, 8.0, roll + 2.5 * sin(time * 0.6 + wave * 6.0)), (1.0 - smoothstep(0.10, 0.20, fract(roll / 21.0 + time * 0.09))) * vis(9.0) * beach * smoothstep(0.32, 0.60, vn(p / 11.0 + 5.0)) * (1.0 - smoothstep(50.0, 90.0, roll)))); }
    if (CHAN && shore > -95.0) foam *= 0.45; return fewer(mix(c, lit(vec3(0.90, 0.95, 0.96)) * mix(0.75, 1.0, open), clamp(foam + D * 0.25, 0.0, 1.0) * 0.9), 40.0, D);
}
/// Hills between here and a low sun.
float hidden(vec2 p, float z, float t, float D) { vec3 l = lamp(); if (l.z > 0.72 || t > 26000.0) return 1.0; float k = 1.0, s = 60.0 * (1.0 + D * 0.5) + px * 4.0; for (int i = 0; i < 6; i++) { float over = z + 3.0 + s * l.z / length(l.xy) - raw(p + normalize(l.xy) * s).x; k = min(k, 0.5 + over / (s * 0.07 + 6.0)); if (k < 0.0) break; s *= 2.15; } return clamp(k, 0.0, 1.0); }
vec3 ground(vec2 p, float t, float D, vec3 ray) {
    px = t / FOCAL * clamp(sqrt(0.35 / max(abs(ray.z), 0.02)), 1.0, 2.6);
    exact = RICH; vec3 l = land(p), n = vec3(0.0, 0.0, 1.0), cover = vec3(0.0); if (RICH && l.y <= 0.0 && Eye.z + ray.z * t > wet(p) + 1.0 + t * 0.0005) l.y = 0.1;      // the foot of a steep bank is not water
    if (l.y > 0.0) { cover = texture(Cover, cell(p)).rgb; float s = max(30.0, px * 2.0); n = normalize(vec3(l.x - raw(p + vec2(s, 0.0)).x, l.x - raw(p + vec2(0.0, s)).x, s)); }
    float grain = grains(p), broad = fbm(p / 700.0) - 0.5, lum = 3.7 + (dot(n, vec3(-0.387, 0.560, 0.733)) - 0.733) * 9.0 + D * 0.8, sun = 1.0, glow = 0.0; vec3 c; vec2 a0 = p - Field.xy, r = turn(a0, Field.zw);
    if (RICH) { vec3 b = lamp(); sun = open(vec3(p, l.x)); float bare = max(dot(n, b), 0.0); if (l.y > 0.0) sun = min(sun, hidden(p, l.x, t, D)) * smoothstep(-0.02, 0.16, bare); lum = 3.75 + (bare - b.z) * 8.5 + D * 0.8 + (sun - 1.0) * 0.9; if (px < 7.0 && l.y > 0.0) lum += (vn(p / 5.0) - vn((p + b.xy * 2.2) / 5.0)) * 2.4 * vis(5.0) + (vn(p / 19.0) - vn((p + b.xy * 7.0) / 19.0)) * 2.0 * vis(19.0); }
    if (l.y <= 0.0) {
        c = RICH ? ocean(p, l.y, broad, D, ray, sun) : sea(p, l.y, lum, broad, D, ray); if (ARC) { float thick = texture(Cover, cell(p)).b + broad * 0.25; if (thick > 0.25) c = ice(p, clamp(thick, 0.0, 1.0), lum, grain, c); }
        vec2 s = Ship.xy + turn(p - Eye.xy, Ship.zw); float wide = 22.0 + max(-s.y - 150.0, 0.0) * 0.06, foam = vn(p / 7.0) * 0.6 + vn(p / 2.5) * 0.4 - 0.5; if (s.y < 175.0 && s.y > -2600.0 && abs(s.x) < wide * (0.8 + foam * 0.7) && (s.y < -140.0 || abs(s.x) > 13.0) && foam > clamp((-s.y - 900.0) / 1700.0, 0.0, 1.0) - 0.55) { float v = 6.6 + foam * 3.5 - clamp((-s.y - 150.0) / 700.0, 0.0, 3.4) - (abs(s.x) < wide * 0.6 ? 0.0 : 1.2 * vis(8.0)); c = RICH ? lit(vec3(0.86, 0.93, 0.96)) * clamp(v / 7.0 + 0.15, 0.3, 1.0) * mix(0.75, 1.0, sun) : water(v); }
    } else if (abs(r.x) < 400.0 && abs(r.y) < 1700.0) {                 // the airfield
        p = r; float x = abs(p.x), y = abs(p.y); vec2 slab = fract(p / 6.0); float joint = (min(slab.x, slab.y) < max(0.02, px / 9.0) ? 1.0 : 0.0) * vis(3.0), stain = (vn(p / vec2(9.0, 26.0)) - 0.5) * 1.8; vec3 paint = vec3(0.90, 0.89, 0.83), yellow = vec3(0.90, 0.70, 0.24);
        c = ARC ? snow(lum + 0.9 + broad + grain * 0.6) : DUST ? desert(p, l, lum, broad, grain, 0.0, 0.0, t) : grass(lum + broad * 1.2 + grain * 1.3 + (fract(p.x / 24.0) < 0.5 ? 0.5 : 0.0) * vis(12.0)); bool apron = p.x > 70.0 && p.x < 330.0 && y < 420.0, taxi = p.x > 20.0 && p.x < 80.0 && (abs(y - 390.0) < 14.0 || y < 14.0);
        if (apron || taxi) { c = road(4.4 + grain * 0.7 + stain * 0.8 - joint * 0.9 + D * 0.8); if (taxi && abs(y < 200.0 ? p.y : y - 390.0) < max(0.25, px * 0.5) || apron && abs(p.x - 100.0) < max(0.25, px * 0.5)) c = yellow; if (apron && px < 1.2 && p.x > 118.0 && p.x < 190.0 && p.y < -160.0 && abs(fract(p.y / 24.0) - 0.5) * 24.0 < max(0.18, px * 0.5)) c = yellow; }
        else if ((p.x > 66.0 && p.x < 334.0 && y < 424.0) || (p.x > 16.0 && p.x < 84.0 && (abs(y - 390.0) < 17.0 || y < 17.0)) || (x < 28.0 && y < 1360.0 && x >= 24.0)) c = ARC ? snow(lum + 2.2 + grain) : soil(lum + 1.4 + grain);
        if (x < 24.0 && y < 1350.0) { float rubber = smoothstep(1240.0, 1080.0, y) * smoothstep(760.0, 960.0, y) * smoothstep(11.0, 3.0, x) * (0.6 + vn(p / vec2(0.8, 60.0))); c = road(1.9 + grain * 0.8 + stain * 0.7 + D * 0.8 - rubber * 2.0 - joint * 0.4); float q = max(0.5, px * 0.45), side = abs(x - 9.0);
            if ((x < q && fract(p.y / 60.0) < 0.55 && y < 1240.0) || abs(x - 22.5) < q || (y > 1285.0 && y < 1325.0 && x > 2.0 && x < 21.0 && fract(x / 4.0) < 0.55) || (abs(y - 1010.0) < 22.0 && side < 2.5) || (abs(y - 860.0) < 11.0 && side < 3.5 && fract((side + 0.6) / 2.4) < 0.6)) c = paint * (1.0 - 0.10 * step(0.55, vn(p / 1.3)) - rubber * 0.25); }
        if (abs(x - 26.0) < max(0.8, px * 0.6) && y < 1370.0 && fract(p.y / 60.0) < max(0.03, px / 60.0)) glow = 1.0; p = Field.xy + a0;
    } else {
        vec2 bend = (vec2(vn(p / 900.0 + 40.0), vn(p / 900.0 + 90.0)) - 0.5) * 420.0, q = vec2(p.x * 0.94 + p.y * 0.34, -p.x * 0.34 + p.y * 0.94) + bend; float near = 0.5 - cover.r + broad * 0.2, high = l.x + broad * 500.0, steep = 1.0 - n.z;
        if (COAST && p.x > 80300.0 && p.x < 99500.0 && p.y < -14000.0 && p.y > -29900.0 && l.x > 42.0) near = max(near, 0.1);      // the houses of Dover keep to their valley
        if (near < 0.0 && PAC) c = mix(soil(lum + 1.1 + grain * 1.3), grass(lum + 0.2 + grain * 1.5), clamp((vn(p / 34.0) - 0.42) * 4.0, 0.0, 0.9));
        else if (near < 0.0 && COAST && p.x < 0.0 && p.y > 5000.0 && (GREEN(p))) {      // the parks of London: mown grass, gravel walks and trees
            c = grass(lum + 0.7 + grain * 1.2 + (vn(p / 40.0) - 0.5) * 1.4); vec2 way = abs(fract(q / vec2(310.0, 260.0)) - 0.5) * vec2(310.0, 260.0); if (min(way.x, way.y) < max(2.2, px * 0.4) && px < 12.0) c = mix(c, vec3(0.70, 0.62, 0.48), 0.6);
            if (t > 1500.0) { vec2 i = floor(p / 27.0), o = p / 27.0 - i - 0.5 - (vec2(h2(i + 81.0), h2(i + 91.0)) - 0.5) * 0.5; float d = length(o); if (h2(i + 81.0) > 0.72) { if (d < 0.22) c = wood(lum + 1.0 - (o.x - o.y) * 6.0); else if (d < 0.34 && o.x - o.y > 0.0) c *= 0.7; } } }
        else if (near < 0.0) { c = streets(p, lum - 0.1, t, grain, glow); if (ARC) c = mix(c, snow(lum + 0.6 + grain * 0.8), px > 4.0 ? 0.78 : 0.66); }
        else if (ARC) c = fell(p, l, lum, broad, grain, steep);
        else if (GULF) { float wet = cover.b + (vn(p / 700.0) - 0.5) * 0.35 + (vn(p / 90.0) - 0.5) * 0.12; c = wet > 0.42 && steep < 0.1 ? fields(p, q, lum + broad * 0.8, grain, t) : desert(p, l, lum, broad, grain, steep, 0.0, t); if (wet > 0.42 && wet < 0.55) c = mix(c, sands(lum + 1.4 + grain), 0.35); else if (wet > 0.42) { float fallow = h2(floor(q / 300.0) + 77.0); if (fallow > 0.55) c = mix(c, sands(lum + 1.2 + grain), 0.55); }
            if (ISLE) { float far = distance(p, vec2(46895.0, 210583.0)) + (vn(p / 2300.0) - 0.5) * 9000.0; float lava = smoothstep(17000.0, 9000.0, far) * 0.9 + smoothstep(0.60, 0.66, vn(p / 1900.0 + 40.0)) * step(far, 24000.0) * 0.6; c = mix(c, soil(lum - 2.6 + grain * 1.6), clamp(lava, 0.0, 0.9)); }      // Etna: black at the top, black tongues lower down
            else if (distance(p, vec2(232000.0, 117400.0)) < 26000.0) c *= mix(0.42, 1.0, smoothstep(9000.0, 26000.0, distance(p, vec2(232000.0, 117400.0)) + (vn(p / 1800.0) - 0.5) * 9000.0)); }      // canals and fallow land between the rivers; soot and oil lie round the burning wells
        else if (DUST) c = desert(p, l, lum, broad, grain, steep, cover.b, t);
        else if (BARE) {      // white grass, dark heath, wet peat and grey runs of stone; the steppe of the mainland is yellow and dry
            float heath = vn(p / 260.0 + 3.0) * 0.55 + vn(p / 61.0) * 0.3 + vn(p / 13.0) * 0.15 * vis(13.0), dry = smoothstep(-330000.0, -350000.0, p.x), stone = vn(vec2(q.x / 55.0, q.y / 420.0) + 5.0) * 0.6 + vn(p / 17.0 + 2.0) * 0.4;
            c = mix(wheat(lum - 1.5 + grain * 1.5 + broad), grass(lum - 0.9 + broad * 1.6 + grain * 1.4), 0.5 - 0.3 * dry); if (heath > 0.56) c = mix(c, soil(lum - 0.7 + grain * 1.4), 0.55 - 0.25 * dry); if (heath < 0.30 && dry < 0.5) c = mix(c, soil(lum - 2.0 + grain), 0.6);
            if (dry > 0.5) c = mix(c, sands(lum - 0.4 + grain * 1.3), 0.35); else if (high > 60.0 && stone > 0.66 - high * 0.0002 || steep > 0.13 + broad * 0.1) c = mix(road(lum + 1.4 + grain * 2.0 + (vn(p / 3.0) - 0.5) * 2.0 * vis(3.0)), c, 0.15); }
        else if (cover.g > 0.05) { c = high > 2700.0 ? mix(soil(lum + 1.4 + grain * 1.6), road(lum + 1.4 + grain * 1.6), 0.6) : grass(lum - 0.4 + broad * 2.0 + grain * 1.6 + (vn(p / 60.0) - 0.5) * 1.8 * vis(60.0)); if (steep > 0.17 + broad * 0.12) c = mix(soil(lum + 1.0 + grain), road(lum + 0.6 + grain + sin(l.x * 0.35 + broad * 30.0) * 1.2 * vis(9.0)), 0.5); }
        else if (PAC) {                                                  // kunai grass, and coconut palms in rows near the coast
            c = mix(grass(lum + 0.2 + broad * 1.5 + grain * 1.5), wheat(lum - 0.6 + grain * 1.4), clamp((vn(p / 210.0) - 0.45) * 1.6 + broad, 0.0, 0.55));
            if (l.y < 5000.0 && vn(p / 1300.0 + 11.0) > 0.52) { vec2 o = q / 10.0, d = fract(o) - 0.5 + (vec2(h2(floor(o)), h2(floor(o) + 7.0)) - 0.5) * 0.25; float palm = px < 5.0 ? 1.0 - smoothstep(0.30, 0.42, length(d)) : 0.45; vec2 way = abs(fract(q / 620.0) - 0.5) * 620.0; if (max(way.x, way.y) > 306.0) c = soil(lum + 1.4 + grain); else c = mix(c, wood(lum + 0.9 + grain * 1.4 - length(d) * 2.0), palm); }
        }
        else if (CHAN) c = hedged(p, q, lum + broad * 0.8, grain, t);
        else c = fields(p, q, lum + broad * 0.8, grain, t);
        if (!CHAN && !ARC && !DUST && !BARE && abs(p.x) < 13000.0) { float d = abs(p.y - 5200.0 - p.x * 0.12 - 90.0 * sin(p.x / 700.0)); if (d < max(6.0, px) && t < 12000.0) c = d < max(0.2, px * 0.4) && fract(p.x / 12.0) < 0.5 && px < 1.5 ? road(7.0) : road(lum - 0.8 + grain * 0.7 + (d > 5.2 ? 2.5 : 0.0)); else if (d < 9.5 && px < 3.0) c = soil(lum + 1.2 + grain * 1.4); }
        if (l.z > 0.56) { vec2 k = px > 5.0 ? vec2(0.35, h2(floor(p / max(11.0, px * 1.6)) + 3.0)) : crown(p); float leaf = grain * 1.1 + (h2(floor(p / max(0.8, px * 1.4))) - 0.5) * 1.5; if (px > 5.0) { float m = max(11.0, px * 1.6); leaf = (h2(floor(p / m)) - 0.5) * 2.2; }
            if (px < 1.8) { vec2 k1 = vec2(crown(p + vec2(1.6, 0.0)).x, crown(p + vec2(0.0, 1.6)).x); leaf += clamp(dot(k1 - k.x, vec2(-0.387, 0.560)) * -7.0, -2.4, 2.4) * -1.0; }
            float v = lum + 0.3 + leaf - k.x * 2.6 + broad * 1.2; c = k.y < 0.55 ? wood(v) : k.y < 0.85 ? beet(v - 0.6) : grass(v - 0.7); if (ARC) { c = k.y < 0.86 ? wood(v - 1.3) : mix(soil(v - 1.3), road(v - 0.9), 0.6); if (k.y < 0.62 ? leaf > 0.45 : leaf > 1.0) c = snow(v + 0.9); } if (px < 9.0 && raw(p + vec2(-22.0, 30.0)).z < 0.56) c *= 1.12; }
        else if (px < 9.0 && l.z > 0.40 && raw(p + vec2(-16.0, 23.0)).z > 0.56 && cover.r < 0.4) c *= 0.68;       // the shadow at the edge of a wood
        // the border between the two Germanies: a lane cut through the woods, two fences, a road of concrete plates and a strip of raked earth
        if (WIRE) { float d = (cover.b - 0.5) * 2000.0; if (abs(d) < 70.0 + px) { c = mix(c, grass(lum + 0.9 + grain * 1.3), 0.75 * clamp((70.0 + px - abs(d)) / max(px, 1.0), 0.0, 1.0)); float e = -d; if (e > 6.0 && e < 6.0 + max(16.0, px)) c = soil(lum + 2.4 + grain); else if (e > 30.0 && e < 30.0 + max(4.0, px)) c = road(lum + 2.2 + grain); else if ((abs(e - 2.0) < max(0.5, px * 0.4) || abs(e - 55.0) < max(0.4, px * 0.3)) && px < 6.0) c = road(lum - 1.4); } }
        // chalk: flutes and gullies, thin lines of flint, grass on the ledges, weed and fallen blocks at the foot; short turf along the edge
        vec4 f = close(p); bool dover = f.w > 0.5 && f.z > 0.5; float cap = dover ? chalkcap(l.y) : 2.0 + l.y * cliff(p, l.y), wall = COAST && l.y < 80.0 && (dover ? f.x > 9.0 : chalky(p) > 0.3) ? cap - l.x : 9.0;
        if (dover && l.y < 260.0 && near > 0.0 && l.x > 12.0) c = mix(grass(lum + 0.8 + grain * 1.2 + (vn(p / 26.0) - 0.5) * 1.4), c, smoothstep(150.0, 260.0, l.y + broad * 90.0));
        if (dover && wall > 1.0 && l.x > 14.0 && abs(l.y - 46.0 - broad * 30.0) < max(0.9, px * 0.4) && px < 4.0) c = mix(c, vec3(0.80, 0.78, 0.68), 0.7);
        if (wall < 1.0 && l.x > 2.5) {
            float z = l.x, s = p.x * 0.8 + p.y * 0.6, low = 1.0 - smoothstep(1.0, 5.0 + 22.0 * vn(vec2(s / 31.0, 4.0)), z + (vn(p / 1.7) - 0.5) * 4.0 * vis(1.7));      // `s` runs along the coast
            float face = 0.60 + dot(n.xy, vec2(-0.387, 0.560)) * 0.5 + (vn(vec2(s / 8.0, z / 40.0)) - 0.5) * 0.34 * vis(8.0) + (vn(vec2(s / 27.0 + z / 160.0, z / 80.0)) - 0.5) * 0.80 + (vn(vec2(s / 110.0, 7.0)) - 0.5) * 0.45 + (vn(vec2(s / 160.0, z / 3.1)) - 0.5) * 0.20 * vis(3.1) + (vn(vec2(s / 2.1, z / 1.3)) - 0.5) * 0.22 * vis(1.3) + D * 0.07;
            c = mix(vec3(0.60, 0.61, 0.61), vec3(0.975, 0.965, 0.905), clamp(floor(face * 12.0 + 0.5) / 12.0, 0.0, 1.0)); float bed = abs(fract((z + vn(vec2(s / 90.0, 2.0)) * 5.0) / 5.2) - 0.5) * 5.2; if (bed < max(0.22, px * 0.35)) c = mix(c, vec3(0.46, 0.48, 0.52), 0.42 * vis(2.6) * smoothstep(0.30, 0.55, vn(vec2(s / 6.0, floor(z / 5.2) * 9.0))));
            float moss = vn(vec2(s / 19.0, z / 6.0)) * 0.55 + vn(vec2(s / 5.0, z / 2.6 + 40.0)) * 0.45 + D * 0.05; if (moss > 0.76) c = mix(c, grass(lum + 1.8 + grain), 0.45); float slump = vn(vec2(s / 230.0, 12.0)) * 1.3 - 0.55 + (vn(vec2(s / 24.0, z / 14.0)) - 0.5) * 0.5 - z / 130.0; if (slump > 0.12) c = mix(c, mix(grass(lum + 1.0 + grain * 1.4), vec3(0.72, 0.70, 0.60), step(0.62, vn(vec2(s / 7.0, z / 5.0)))), 0.85); c = mix(c, vec3(0.80, 0.78, 0.71) * (0.88 + 0.2 * vn(p / 2.6)), low * 0.7); if (z < 5.0) c = mix(c, vec3(0.40, 0.45, 0.37), 0.55);
        } else if (dover && l.y < 16.0 && l.x < 5.0) c = mix(road(lum + 1.8 + grain * 1.4), vec3(0.88, 0.87, 0.80), step(0.72, h2(floor(p / 1.9))) * vis(1.9));       // shingle and lumps of chalk

        else if (f.z > 0.5 && !dover) { if (p.x < -22000.0 || GREEN(p)) { if (l.y < 3.0) c = grass(lum - 0.4 + grain); } else if (l.y < 14.0) c = l.y < 4.0 ? soil(lum + 1.0 + grain) : road(lum + 1.6 + grain * 0.8); }      // mud and an embankment along the Thames
        else if (ARC && l.y < 60.0 && l.x < 40.0) { if (texture(Cover, cell(p)).b < 0.3 && l.y < 16.0 + 22.0 * vn(p / 23.0)) c = mix(road(lum - 1.4 + grain * 1.5 + (vn(p / 4.0) - 0.5) * 2.0 * vis(4.0)), soil(lum - 1.0), 0.35); }       // black rock washed clean by the tide
        else if (DUST) { float over = l.x - wet(p); if (l.y < 130.0 && over < 44.0 && p.x < 82000.0 && over > 0.0 && wet(p) > 100.0) c = mix(c, over < 3.0 ? soil(lum + 0.6 + grain) : vec3(0.86, 0.81, 0.72) * (0.82 + 0.05 * lum), 0.85); else if (l.y < 26.0 && over < 12.0 && !GULF) c = mix(soil(lum + 1.2 + grain), grass(lum - 0.6 + grain * 1.6), step(0.45, vn(p / 9.0))); }      // the white band that the falling lake has left, and tamarisk along the river
        else if (l.y < 60.0 && l.x < 16.0) c = l.y < 13.0 + 5.0 * sin(Fwd.w * 0.6 + vn(p / 34.0) * 6.0) ? soil(lum + 2.2 + grain * 0.6) : wheat(lum + 2.2 + grain * 1.1 + (vn(p / 5.0) - 0.5) * 1.2 * vis(5.0));
        float ring = RINGS(p); if (ring < 460.0) { c = ring < 300.0 ? soil(lum + 1.6 + grain * 1.6 + broad) : DUST ? c : grass(lum + grain * 1.3); float wide = max(2.0, px * 0.7); if (abs(ring - 40.0) < wide || abs(ring - 120.0) < wide || abs(ring - 220.0) < wide) c = vec3(0.88, 0.86, 0.78); vec2 pit = floor(p / 23.0), o = p / 23.0 - pit - 0.5; if (ring < 280.0 && h2(pit) > 0.8 && length(o) < 0.24) c = soil(lum + (o.x - o.y) * 11.0); }
    }
    if (RICH) { if (l.y <= 0.0 && !(ARC && texture(Cover, cell(p)).b + broad * 0.25 > 0.25)) return c; c = mix(vec3(dot(c, vec3(0.30, 0.59, 0.11))), c, ARC ? 1.0 : 0.70) * (ARC ? 1.0 : 1.04); c = min(lit(c * mix(shady() * 0.74, sunny(), floor(sun * 6.0 + 0.5 + D * 0.8) / 6.0)), vec3(0.92)); }
    else { if (fbm(p / 1900.0 + 5.0) > 0.62) c *= vec3(0.66, 0.69, 0.82); c = lit(c); } if (NIGHT && glow > 0.5) c = vec3(1.0, 0.84, 0.48);
    return c;
}
vec3 aurora(vec3 ray, float el, float D) {
    if (ray.z <= 0.05) return vec3(0.0); vec2 q = ray.xy / (ray.z + 0.16); float w = 0.0; for (int k = 0; k < 2; k++) { float line = q.y - 2.1 - float(k) * 1.0 + 0.55 * sin(q.x * 0.9 + Fwd.w * 0.03 + float(k) * 2.0) + (vn(vec2(q.x * 1.7 + Fwd.w * 0.05, float(k) * 7.0)) - 0.5) * 0.9; w += (line > 0.0 ? exp(-line * 1.5) : exp(line * 9.0)) * (0.35 + 0.65 * vn(vec2(q.x * 9.0 + Fwd.w * 0.2, float(k)))) * smoothstep(0.35, 0.7, vn(vec2(q.x * 0.5 - Fwd.w * 0.01, 3.0 + float(k)))); }
                w = floor(clamp(w * (1.0 - Sun.w * 2.5), 0.0, 1.0) * 9.0 + D) / 9.0; return mix(vec3(0.10, 0.50, 0.30), vec3(0.34, 0.20, 0.46), smoothstep(18.0, 46.0, el)) * w * (1.0 - Air.z);
}
void main() {
    vec2 s = floor(uv * Grid.xy) + 0.5; float D = dither(s), per = Grid.x / 640.0; bool night = NIGHT;
    vec3 ray = normalize(Fwd.xyz + (s.x / per - 320.0) / 440.0 * Right.xyz - (s.y / per - 128.0) / 440.0 * Up.xyz), c;
    float t = 3.0, back = 0.0, under = 0.0, FAR = reach(); bool hit = false, none = false;
#ifdef COARSE
    // one ray for sixteen pixels: how far all of them are clear of the ground, written as a colour
    for (int i = 0; i < 90; i++) { vec3 p = Eye.xyz + ray * t; none = t > FAR || (ray.z > 0.0 && p.z > 4100.0 + t * 0.01); if (none) break; vec3 l = raw(p.xy); float over = p.z - t * 0.012 - l.x - tall(l); if (over < 2.0) break; back = t; t += max(1.5 + t * 0.03, over * 0.6); }
    float v = none ? 1.0 : clamp(log2(back + 1.0) / 18.0, 0.0, 0.99) ; vec3 k = fract(v * vec3(1.0, 255.0, 65025.0)); Out = vec4(k.x - k.y / 255.0, k.y - k.z / 255.0, k.z, 1.0); if (none) Out = vec4(1.0); return;
#else
    vec4 k = texture(Coarse, vec2(uv.x, 1.0 - uv.y)); none = k.x > 0.995; if (!none) { back = max(exp2(dot(k.xyz, vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0)) * 18.0) * 0.985 - 1.0, 0.0); t = max(back, 3.0); }
    if (!none) for (int i = 0; i < 260; i++) { vec3 p = Eye.xyz + ray * t; if (t > FAR || (ray.z > 0.0 && p.z > 4100.0)) break; vec3 l = raw(p.xy); under = l.x; float over = p.z - l.x - tall(l); bool leaves = l.z > 0.40 && over < 0.0 && t < 1200.0; if (over < 6.0 && p.z < top(p.xy, t)) { hit = true; break; } back = t; t += max((leaves ? 0.7 : 1.5) + t * (leaves ? 0.012 : 0.03), over * (t < 4000.0 ? 0.6 : 1.0)); }
    if (hit) { for (int i = 0; i < 7; i++) { float k = (back + t) * 0.5; vec3 p = Eye.xyz + ray * k; if (p.z < top(p.xy, k)) t = k; else back = k; } }
    if (!hit && ray.z < -0.002) { hit = true; t = min(FAR, max(t, (Eye.z - under) / -ray.z)); }      // out of steps: go on level from the last ground seen, not down to the sea
#endif
#ifndef COARSE
    // the nearest carrier, in its own frame
    vec3 so = vec3(Ship.xy, Eye.z), sd = vec3(turn(ray.xy, Ship.zw), ray.z), lo = (vec3(-44.0, -168.0, 0.0) - so) / sd, hi = (vec3(44.0, 168.0, 20.0) - so) / sd, n1 = min(lo, hi), n2 = max(lo, hi); float in0 = max(max(n1.x, n1.y), max(n1.z, 0.5)), out0 = min(n2.x, min(n2.y, n2.z)); bool aboard = false; float dt = 0.0;
    if (Grid.w < 0.5 && dot(Ship.xy, Ship.xy) < 9.0e8 && in0 < out0) { float dk = (out0 - in0) / 40.0, a = in0; for (int i = 0; i < 41; i++) { float k = in0 + dk * float(i); if (hull(so + sd * (k + 0.01))) { aboard = true; dt = k; break; } a = k; } if (aboard) { for (int i = 0; i < 6; i++) { float k = (a + dt) * 0.5; if (hull(so + sd * (k + 0.01))) dt = k; else a = k; } if (hit && t < dt) aboard = false; } }
    float el = degrees(asin(clamp(ray.z, -1.0, 1.0)));
    if (aboard) { hit = true; t = dt; }
    if (RICH) {
        vec4 m = texture(Mist, vec2(uv.x, 1.0 - uv.y)); if (hit) c = far(aboard ? min(deck(so + sd * t, t, D) * (GOGGLES ? vec3(1.0) : sunny()), vec3(0.92)) : ground(Eye.xy + ray.xy * t, t, D, ray), t, D, ray, m);
        else { c = heaven(ray); if (night) { vec3 g = floor(ray * 300.0); float star = h2(g.xy + g.z * 31.0); if (el > 2.0 && star > 0.9975) c += vec3(0.75, 0.80, 0.95) * (star - 0.9975) * 400.0 * (0.8 + 0.2 * sin(Fwd.w * 3.0 + star * 9e4)) * (1.0 - Air.z); vec3 b = -Sun.xyz; float k = max(dot(ray, b), 0.0); c += vec3(0.62, 0.70, 0.86) * (1.0 - Air.z) * (smoothstep(0.99990, 0.99994, k) * (0.7 + 0.3 * vn(ray.xz * 900.0)) + pow(k, 220.0) * 0.16); } if (ARC && night) c += aurora(ray, el, D); c = far(fewer(c, 48.0, D), 1e7 * 0.0, D, ray, vec4(0.0)); c = c * (1.0 - m.a) + m.rgb; }
    } else if (hit) c = hazed(aboard ? deck(so + sd * t, t, D) : ground(Eye.xy + ray.xy * t, t, D, ray), t, D);
    else {
        c = sky(7.0 - pow(clamp(el, 0.0, 60.0), 0.72) * 0.62 + D * 0.8); if (!GOGGLES) c = lit(c); if (night) { vec3 g = floor(ray * 300.0); if (el > 4.0 && h2(g.xy + g.z * 31.0) > 0.9985) c = mix(c, vec3(0.8, 0.84, 0.92), 1.0 - Air.z);
            // northern lights: curtains that hang along an arch in the north and wave slowly
            if (ARC) c += aurora(ray, el, D); }
        else if (GOGGLES) { c = vec3(mix(0.30, 0.12, clamp(el / 25.0, 0.0, 1.0))); vec3 g = floor(ray * 170.0); if (el > 1.0 && h2(g.xy + g.z * 31.0) > 0.982) c = vec3(0.95); }
        else { float k = clamp(dot(ray, Sun.xyz), 0.0, 1.0); float side = clamp(dot(normalize(ray.xy + 1e-5), normalize(Sun.xy + 1e-5)) * 0.5 + 0.5, 0.0, 1.0); c = mix(c, vec3(0.98, 0.56, 0.30), clamp(floor((WARM * side * side * exp(-max(el, 0.0) / 11.0) + D * 0.12) * 10.0 + 0.5) / 10.0, 0.0, 0.9)); c = mix(c, mix(vec3(1.0, 0.965, 0.84), vec3(1.0, 0.70, 0.36), WARM), (1.0 - Air.z) * clamp(floor((pow(k, 260.0) * 0.9 + D * 0.08) * 8.0 + 0.5) / 8.0, 0.0, 1.0)); }
        c = mix(c, haze(), clamp(floor(((1.0 - smoothstep(0.35, 1.0, Air.y)) * exp(-max(el, 0.0) / 14.0) + D * 0.09) * 11.0 + 0.5) / 11.0, 0.0, 1.0));
    }
    float tc = (Air.w - Eye.z) / ray.z;                         // a broken deck of cloud, seen from below or above
    if (!RICH && tc > 0.0 && tc < 30000.0 && (!hit || tc < t)) {
        vec2 p = (Eye.xy + ray.xy * tc) / 1700.0, wind = vec2(Fwd.w * 0.004, 0.0); p += wind; float q = 1.0 - smoothstep(9000.0, 26000.0, tc), fine = 1.0 - smoothstep(3000.0, 12000.0, tc); vec2 lit2 = vec2(-0.1, 0.14);
        float puff = (fbm(p * 4.3) - 0.5) * 0.2 + (fbm(p * 17.0 + 3.0) - 0.5) * 0.07 * fine, d = fbm(p) + puff, e = fbm(p + lit2) + (fbm((p + lit2 * 0.6) * 4.3) - 0.5) * 0.2 + (fbm(p * 17.0 + 3.6) - 0.5) * 0.07 * fine;
        if (d > Air.x) { vec3 k = lit(cloud(4.6 - 3.0 * Air.z + (d - e) * 22.0 + min(d - Air.x, 0.2) * 9.0 + D * 0.8)); k = mix(haze(), k, clamp(Air.y * 1.6, 0.0, 1.0)); if (GOGGLES) k *= 0.45; float a = clamp(floor((q * 1.3 * smoothstep(0.0, 0.03, d - Air.x + 0.012) + D * 0.2) * 6.0 + 0.5) / 6.0, 0.0, 1.0); c = mix(c, k, a); }
    }
    Out = vec4(seen(c, s), 1.0); gl_FragDepth = hit ? deep(t * dot(ray, Fwd.xyz)) : 1.0;
#endif
}

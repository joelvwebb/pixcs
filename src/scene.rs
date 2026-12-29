//! Solid things on the graphics chip: every model once, and a list of places for each picture. Also the houses and trees that stand on the land near by.
//! The noise and the plots are those of common.glsl and world.glsl, so that what is painted far off is what stands there close up.
use crate::land::{h2, here, Base, Land};
use macroquad::miniquad::*;
use macroquad::prelude::{vec2, vec3, Vec2, Vec3, Vec4};
use std::collections::HashMap;

use crate::{looks::LOOKS, paint::Face};
#[derive(serde::Deserialize)] struct Models { ramps: HashMap<String, Vec<[f32; 3]>>, models: HashMap<String, Vec<Face>> }
const SKIN: f32 = 25.;      // where "skin" stands in PATTERNS
const PATTERNS: [&str; 27] = ["", "win", "shop", "sign", "tiles", "rib", "conc", "brick", "balcony", "tower", "panes", "board", "cloth", "door", "camo", "panel", "track", "bags", "drum", "plate", "ports", "bridge", "deck", "pad", "leaf", "skin", "canopy"];
#[repr(C)] #[derive(Clone, Copy)] struct Corner { at: [f32; 3], n: [f32; 3], look: [f32; 2] }
/// Where one copy stands, relative to the eye: its three axes with what it is, a number for its looks and how much haze it takes, then its place and the ground under its shadow.
#[repr(C)] #[derive(Clone, Copy)] pub struct Copy1 { x: Vec4, y: Vec4, z: Vec4, at: Vec4 }
#[repr(C)] #[derive(Clone, Copy)] pub struct Common { pub eye: [f32; 4], pub fwd: [f32; 4], pub right: [f32; 4], pub up: [f32; 4], pub sun: [f32; 4], pub air: [f32; 4], pub grid: [f32; 4] }
#[repr(C)] struct Each { common: Common, size: [f32; 4] }
#[derive(Clone, Copy, PartialEq)] pub enum Kind { Plain = 0, Lit = 1, Flame = 2, Shadow = 3 }
struct Stand { name: usize, at: Vec3, x: Vec2, size: Vec3, seed: f32 }
struct Mesh { size: [f32; 4], tip: Vec3, tail: Vec3, from: i32, n: i32, few: (i32, i32), lots: [Lot; 4] }
/// Copies of one shape: all of it, or only its large faces (`few`), and the shadows of both.
struct Lot { buffer: BufferId, room: usize, list: Vec<Copy1> }
const WHOLE: usize = 0; const AWAY: usize = 1; const DARK: usize = 2; const DARK_AWAY: usize = 3;
fn lots(ctx: &mut dyn RenderingBackend) -> [Lot; 4] { std::array::from_fn(|_| Lot { buffer: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<Copy1>(1)), room: 1, list: vec![] }) }
/// The largest faces that make up 95 of 100 parts of a surface.
fn few(faces: &[Face]) -> Vec<usize> { let area = |f: &Face| { let p: Vec<Vec3> = f.p.iter().map(|q| Vec3::from(*q)).collect(); (1..p.len() - 1).map(|i| (p[i] - p[0]).cross(p[i + 1] - p[0])).sum::<Vec3>().length() }; let mut v: Vec<(f32, usize)> = faces.iter().map(area).zip(0..).collect(); v.sort_by(|a, b| b.0.total_cmp(&a.0)); let all: f32 = v.iter().map(|q| q.0).sum(); let mut sum = 0.; v.into_iter().take_while(|q| { let more = sum < all * 0.95; sum += q.0; more }).map(|q| q.1).collect() }
pub struct Scene { /// The clouds, as a picture of the whole view.
    pub mist: TextureId, corners: BufferId, order: BufferId, ramps: TextureId, solid: Pipeline, shade: Pipeline, names: HashMap<String, usize>, /// The paint of what is put next, 0 for none.
    pub wear: u16, /// Its damage, as harm.rs codes it, 0 for none; below 0 only the part that came off is drawn.
    pub torn: f32, /// The outline of each modern aircraft from above for its damage page: see `plan`.
    pub plans: HashMap<usize, Vec<u8>>, meshes: Vec<Mesh>, plots: HashMap<(i32, i32), Vec<Stand>> }

/// Squares across and along a damage page, and nothing there.
pub const PLAN: (usize, usize) = (74, 54); pub const BARE: u8 = 255;
/// An aircraft from above, nose up: for every square the part of harm.rs that it shows. Where the tail, the engines and the nose begin goes by the length, which is near enough for a picture this small.
fn plan(models: &HashMap<String, Vec<Face>>, make: usize) -> Vec<u8> {
    use crate::harm::*; let mut all: Vec<Vec<Vec2>> = models[LOOKS[make].body].iter().map(|f| f.p.iter().map(|p| vec2(p[1], p[0])).collect()).collect();
    if let Some((parts, q, ..)) = crate::looks::swing(make) { for (part, k) in parts.into_iter().zip([1., -1.]) { all.extend(models[part].iter().map(|f| f.p.iter().map(|p| vec2(p[1] + q.y * k, p[0] + q.x)).collect())) } }
    let (lo, hi) = all.iter().flatten().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p))); let (w, h) = PLAN; let size = hi - lo; let step = (size.x / w as f32).max(size.y / h as f32); let mid = (lo + hi) / 2.; let two = engines(make) == 2; let body = size.x * 0.09 + 0.3;
    let mut out = vec![BARE; w * h]; let mut end = None; for r in (0..h).rev() { for c in 0..w { let at = mid + vec2(c as f32 + 0.5 - w as f32 / 2., h as f32 / 2. - r as f32 - 0.5) * step;
        let hit = all.iter().any(|p| { let mut turns = 0; for i in 0..p.len() { let (a, b) = (p[i] - at, p[(i + 1) % p.len()] - at); if (a.y > 0.) != (b.y > 0.) && a.x + (b.x - a.x) * a.y / (a.y - b.y) > 0. { turns += 1 } } turns % 2 == 1 }); if !hit { continue }
        let (x, t) = (at.x, (at.y - lo.y) / size.y); out[r * w + c] = (if x.abs() > body { if t < 0.2 { STICK } else if x < 0. { LEFT } else { RIGHT } } else if t > 0.72 { NOSE } else if t > 0.42 { TANK } else if t > *end.get_or_insert(t) + 0.09 { if two && x > 0. { ENGINE2 } else { ENGINE } } else { FIN }) as u8 } } out
}

fn vn(p: Vec2) -> f32 { let i = p.floor(); let f = p - i; let f = f * f * (Vec2::splat(3.) - 2. * f); let m = |a: f32, b: f32, k: f32| a + (b - a) * k; m(m(h2(i), h2(i + vec2(1., 0.)), f.x), m(h2(i + vec2(0., 1.)), h2(i + vec2(1., 1.)), f.x), f.y) }
fn fbm(p: Vec2) -> f32 { vn(p) * 0.6 + vn(p * 2.1 + 17.) * 0.4 }
/// The country's own grid of lanes, which bends gently: see `ground` in world.glsl.
fn lanes(p: Vec2) -> Vec2 { vec2(p.x * 0.94 + p.y * 0.34, -p.x * 0.34 + p.y * 0.94) + (vec2(vn(p / 900. + 40.), vn(p / 900. + 90.)) - 0.5) * 420. }
const RIVETS: &str = " rlm02 rlm65 rlm70 rlm71 rlm74 rlm75 rlm76 drab armygrey darkearth darkgreen skyduck oceangrey medsea yellownose seablue midblue navynight n1green n1metal kiolive kigrey navywhite ijngreen ijngrey nkgreen nkblue nightblk deckblue suesky suegrey ";
/// Whether an aircraft, or the one these doors belong to, is of the propeller age: it has such a paint somewhere. The two jets here only borrow one for a detail.
fn aged(all: &Models, name: &str) -> bool { let body = name.split('_').next().unwrap(); !["kf21", "lansen"].contains(&body) && all.models.get(body).or(all.models.get(name)).is_some_and(|v| v.iter().any(|f| RIVETS.split(' ').any(|k| k == f.m))) }
/// What a skin is made of, added to the pattern "skin" as tenths: painted plates, 1 bare metal, 2 riveted plates of the propeller age, 3 a stealth coat, 4 nothing to see.
fn finish(body: &str, old: bool, paint: &str) -> f32 {
    const METAL: [&str; 4] = ["silver", "sabre", "pvosilver", "norgesilver"]; const STEALTH: [&str; 9] = ["f117", "f35a", "f35b", "f35c", "f22", "j20", "j35ch", "su57", "b2"];
    if ["store", "ballsilver"].contains(&paint) { 0.4 } else if STEALTH.contains(&body.split('_').next().unwrap()) { 0.3 } else if METAL.contains(&paint) { 0.1 } else if paint != "navygloss" && old { 0.2 } else { 0. }
}
fn size(faces: &[Face]) -> [f32; 4] { faces.iter().flat_map(|f| &f.p).fold([0., f32::MIN, f32::MAX, f32::MIN], |s, p| [s[0].max(p[1].abs()), s[1].max(p[0]), s[2].min(p[0]), s[3].max(p[2])]) }
/// The middle of what lies furthest out one way: a wingtip, or the end of the tail.
fn edge(faces: &[Face], out: impl Fn(&[f32; 3]) -> f32) -> Vec3 { let all = || faces.iter().flat_map(|f| &f.p); let far = all().map(&out).fold(f32::MIN, f32::max); let (lo, hi) = all().filter(|p| out(p) > far - far.abs() * 0.02).map(|p| vec3(p[0], p[1].abs(), p[2])).fold((Vec3::MAX, Vec3::MIN), |s, p| (s.0.min(p), s.1.max(p))); (lo + hi) / 2. }
const PLOT: f32 = 270.;
/// Houses and trees are worked out this far from the eye. Beyond it they are painted on the ground.
const NEAR: f32 = 1650.;
/// What stands on one square of land. The same square always gives the same.
fn plot(land: &Land, key: (i32, i32), names: &HashMap<String, usize>) -> Vec<Stand> {
    let from = vec2(key.0 as f32, key.1 as f32) * PLOT; let mut v = vec![]; let mut put = |name: &str, p: Vec2, turn: f32, size: Vec3, seed: f32| { let l = land.look(p.x, p.y); if l.2 > 25. { v.push(Stand { name: names[name], at: p.extend(l.0), x: Vec2::from_angle(turn), size, seed }) } };
    let sand = crate::land::here().sand(); let gulf = crate::land::here().gulf(); let farm = |p: Vec2| land.farm(p.x, p.y) + (vn(p / 700.) - 0.5) * 0.35 + (vn(p / 90.) - 0.5) * 0.12 > 0.42; let clear = |p: Vec2| { let b = Base::near(p.extend(0.)); let q = b.local(p.extend(0.)); (q.x.abs() > 440. || q.y.abs() > 1760.) && crate::land::rings().iter().all(|r| p.distance(*r) > 470.) && (sand || p.x.abs() > 13000. || (p.y - crate::land::road(p.x)).abs() > 15.) };
    let pac = crate::land::here().pac(); let chan = crate::land::here().chan(); let old = crate::land::here().year == 1951 || crate::land::here().japan(); let mild = chan || crate::land::here().kor() || crate::land::here().japan(); let viet = crate::land::here().map == 1; let falk = crate::land::here().falk(); let cold = crate::land::here().cold() || falk; let town = |p: Vec2| land.town(p.x, p.y) - (fbm(p / 700.) - 0.5) * 0.2;
    for n in 0..100 { let i = (from / 27.).round() + vec2((n % 10) as f32, (n / 10) as f32); let p = (i + 0.52) * 27.; let dense = town(p); if dense < 0.5 || !clear(p) || crate::london::taken(p) || chan && (80300. ..99500.).contains(&p.x) && (-29900. ..-14000.).contains(&p.y) && land.height(p.x, p.y) > 42. { continue }
        if chan && crate::london::green(p) { let q = vec2(h2(i + 81.), h2(i + 91.)); if q.x > 0.72 { put(if q.y > 0.5 { "elm" } else { "oak" }, p + (q - 0.5) * 16., q.x * 60., Vec3::splat(0.8 + q.y * 0.4), q.y) } continue }
        let (g, b) = (vec2(i.x.rem_euclid(4.), i.y.rem_euclid(3.)), vec2((i.x / 4.).floor(), (i.y / 3.).floor())); let r = h2(i + 7.); let kind = (r * 37.).fract(); let p = p + vec2(if g.x < 0.5 { 3. } else { 0. }, if g.y < 0.5 { 2.5 } else { 0. }); let turn = [0., std::f32::consts::PI][(h2(i + 55.) > 0.5) as usize];
        if h2(b + 3.) > 0.93 { for k in 0..3 { let q = vec2(h2(i + 81. + k as f32), h2(i + 91. + k as f32)); put(if pac || sand || gulf { "palm" } else if cold { "spruce" } else if mild { ["oak", "elm", "oak"][k] } else { ["oak", "camphor", "palm"][k] }, p + (q - 0.5) * 22., q.x * 6., Vec3::splat(0.7 + q.y * 0.4), q.x) } continue }
        if r <= 0.12 { if r > 0.05 { put(if cold { "spruce" } else if sand || gulf { "palm" } else if mild { "oak" } else { "camphor" }, p, r * 60., Vec3::splat(0.8), r) } continue } let tall = 0.8 + ((dense - 0.6) * 2.).clamp(0., 0.8) + h2(i + 23.) * 0.3;
        if pac && h2(i + 31.) > 0.5 { if r > 0.45 { put("palm", p + 6. * r, r * 60., Vec3::splat(0.8 + r * 0.4), r) } continue } let p = if pac { p + (vec2(h2(i + 61.), h2(i + 67.)) - 0.5) * 13. } else { p }; let turn = if pac { h2(i + 71.) * 6.28 } else { turn }; let (name, size) = if gulf { (if kind < 0.5 { "mudhouse" } else { "mudhouse2" }, vec3(1., 1., 0.9 + r * 0.9)) } else if sand { (if kind < 0.6 { "ranch" } else { "ranch2" }, Vec3::splat(0.9 + r * 0.2)) } else if cold { (if !falk && crate::arctic::soviet(p) { ["izba", "izba", "timberhouse2", "timberhouse"][(kind * 4.) as usize % 4] } else { ["timberhouse", "timberhouse2", "timberhouse3"][(kind * 3.) as usize % 3] }, Vec3::splat(0.85 + r * 0.3)) } else if pac { if dense > 0.85 && kind > 0.8 { ("shed", vec3(0.8, 1., 1.)) } else { ("palmhut", Vec3::splat(0.85 + r * 0.4)) } } else if chan { if h2(b + 13.) > 0.97 && g.x == 1. && g.y == 1. { ("church", Vec3::ONE) } else if crate::london::gaul(p) { ("maison", vec3(1., 1., 0.85 + r * 0.35)) } else if here().reich() && p.x > 28000. { if kind > 0.95 { ("barn", vec3(0.9, 0.8, 1.)) } else { (if dense > 0.62 && kind < 0.3 { "hausruine" } else { "haus" }, vec3(1., 1., 0.85 + r * 0.3)) } } else if dense > 0.62 && kind < 0.7 { ("terrace", vec3(0.8, 1., 0.85 + dense * 0.3)) } else if kind > 0.94 && p.distance(vec2(-10000., 19000.)) > 17000. { ("barn", vec3(0.9, 0.8, 1.)) } else { ("cottage", vec3(1., 1., 0.9 + r * 0.2)) } } else if old { if kind < 0.72 { ("house", vec3(0.95, 1.05, 0.8 + r * 0.2)) } else if kind < 0.9 { ("palmhut", Vec3::splat(0.9 + r * 0.3)) } else { ("shed", vec3(0.8, 1., 1.)) } } else if viet { if kind < 0.40 { ("tubehouse", vec3(1., 1., 0.85 + r * 0.4)) } else if kind < 0.70 { ("house", vec3(0.95, 1.05, 1.)) } else if kind < 0.86 { ("villa", Vec3::ONE) } else if kind < 0.95 { ("shed", vec3(0.8, 1., 1.)) } else { ("tubehouse", vec3(1., 1., 1.3)) } } else if kind < 0.38 { ("house", vec3(0.95, 1.05, 1.)) } else if kind < 0.72 { ("flat", vec3(0.98, 1., tall)) } else if kind < 0.88 { ("shed", vec3(0.8, 1., 1.)) } else if dense > 0.72 { ("flats", vec3(0.95, 1., tall)) } else if kind < 0.89 { ("temple", vec3(0.8, 0.8, 0.9)) } else { ("flat", vec3(0.98, 1., tall)) }; put(name, p, turn, size, r); if kind < 0.3 && !cold { put("bush", p + vec2(-9., 9.), 0., Vec3::ONE, r) }
    }
    if pac {        // coconut palms in rows, every second one of those that world.glsl paints
        let mut done = std::collections::HashSet::new(); for n in 0..400 { let p = from + vec2((n % 20) as f32, (n / 20) as f32) * 13.5 + 1.; let q = lanes(p); let c = (q / 20.).floor(); let d = c * 20. + 5. - q; let p = p + vec2(d.x * 0.94 - d.y * 0.34, d.x * 0.34 + d.y * 0.94); let l = land.look(p.x, p.y);
            if p.x < from.x || p.y < from.y || p.x >= from.x + PLOT || p.y >= from.y + PLOT || l.1 > 0. || l.2 > 5000. || vn(p / 1300. + 11.) < 0.53 || land.hills(p.x, p.y) > 0.05 || town(p) > 0.47 || !clear(p) || !done.insert(c.as_ivec2()) { continue } let r = h2(c); put("palm", p, r * 60., Vec3::splat(0.9 + r * 0.35), r) } return v }
    if sand {       // creosote bushes everywhere below the pines, Joshua trees in the high valleys, nothing on the dry lakes
        for n in 0..400 { let c = (from / 13.5).round() + vec2((n % 20) as f32, (n / 20) as f32); let r = h2(c + 5.); let p = (c + vec2(h2(c + 11.), h2(c + 17.))) * 13.5; let l = land.look(p.x, p.y); if l.0 > 1900. || l.1 > 0. || land.salt(p.x, p.y) || town(p) > 0.47 || !clear(p) { continue } let k = vn(p / 230. + 9.) * 0.6 + vn(p / 37.) * 0.4; let high = crate::land::smooth(850., 1100., l.0); if r < (k - 0.35) * 0.9 * high { put("joshua", p, r * 60., Vec3::splat(0.7 + h2(c + 23.) * 0.6), r) } else if r > 0.42 { put("creosote", p, r * 60., Vec3::splat(0.7 + h2(c + 23.) * 0.7), r) } } return v }
    if gulf && !farm(from + PLOT / 2.) {      // bushes in the dry valleys, and now and then the black tents of a family with its goats
        for n in 0..100 { let c = (from / 27.).round() + vec2((n % 10) as f32, (n / 10) as f32); let r = h2(c + 5.); let p = (c + vec2(h2(c + 11.), h2(c + 17.))) * 27.; let l = land.look(p.x, p.y); if l.0 > 1900. || town(p) > 0.47 || !clear(p) || farm(p) { continue } if r > 0.62 { put("creosote", p, r * 60., Vec3::splat(0.6 + h2(c + 23.) * 0.5), r) } }
        let c = (from / PLOT).round(); let r = h2(c + 41.); let p = from + PLOT * 0.5; if r > 0.985 && land.hills(p.x, p.y) < 0.05 && town(p) < 0.3 && clear(p) { for k in 0..3 { put("tent", p + vec2(k as f32 * 21., (k % 2) as f32 * 14.), r * 90. + k as f32 * 0.2, Vec3::ONE, r) } } return v }
    if falk { return v }      // only what people planted round their houses
    if cold {       // spruce below the tree line, thick in places and nowhere on the fells
        for n in 0..400 { let c = (from / 13.5).round() + vec2((n % 20) as f32, (n / 20) as f32); let r = h2(c + 5.); let p = (c + vec2(h2(c + 11.), h2(c + 17.))) * 13.5; let l = land.look(p.x, p.y); if l.0 > crate::land::timber(p.y) - 30. || l.2 > 9e8 || town(p) > 0.47 || !clear(p) { continue } let k = vn(p / 230. + 9.) * 0.6 + vn(p / 37.) * 0.4; if r < (k - 0.42) * 1.8 { put("spruce", p, r * 60., Vec3::splat(0.55 + h2(c + 23.) * 0.7), r) } } return v }
    // country lanes: rows of trees, and a farm where two lanes meet
    let mut farms = vec![]; for n in 0..441 { let p = from + vec2((n % 21) as f32, (n / 21) as f32) * 13. + 0.5; if p.x >= from.x + PLOT || p.y >= from.y + PLOT { continue } let q = lanes(p); let b = vec2((q.x / 320.).floor(), (q.y / 300.).floor()); let e = q - b * vec2(320., 300.); let lane = e.x.min(320. - e.x).min(e.y).min(300. - e.y); if lane > 45. || town(p) > 0.47 || !clear(p) { continue } let l = land.look(p.x, p.y); if l.1 > 0. || l.0 > 260. || land.hills(p.x, p.y) > 0.05 { continue }
        let r = h2(b + 2.); if e.x > 14. && e.x < 40. && e.y > 14. && e.y < 40. && r > 0.45 { if !farms.contains(&b.as_ivec2()) { farms.push(b.as_ivec2()); put(if chan { "barn" } else if gulf { "mudhouse" } else if r > 0.62 { "farm" } else { "house" }, p, -0.347, Vec3::ONE, r); for (k, d) in [vec2(-15., -9.), vec2(16., -8.), vec2(-14., 12.)].into_iter().enumerate() { if chan && k == 0 { put("cottage", p + d * 1.4, r * 7., Vec3::ONE, r); continue } put(if gulf { "palm" } else if mild { ["poplar", "elm", "oak"][k] } else { ["bamboo", "camphor", "palm"][k] }, p + d, r * 20., Vec3::splat(0.9), r) } } }
        else if lane < 13. && lane > 4. { let row = h2(b + if e.x < 13. { 40. } else if e.y < 13. { 60. } else { 80. }); let id = h2((q / 13.).floor() + 11.); if row > 0.5 && id > 0.35 { put(if gulf { "palm" } else if mild { if row > 0.9 { "poplar" } else if id > 0.62 { "elm" } else { "oak" } } else if row > 0.86 { "palm" } else if row > 0.74 { "bamboo" } else if id > 0.7 { "camphor" } else { "oak" }, p, id * 40., Vec3::splat(0.6 + id * 0.45), (id * 7.).fract()) } else if id > 0.25 && id < 0.35 { put("bush", p, id * 90., Vec3::ONE, (id * 9.).fract()) } }
    }
    v
}

/// The two halves of the shader for everything with a shape.
pub fn source(rich: bool) -> (String, String) { let common = &include_str!("common.glsl").replacen("#version 130", &format!("#version 130\n#define RICH {rich}\n#define CHAN {}\n#define ARC {}", crate::land::here().chan(), crate::land::here().cold()), 1); let body = include_str!("solid.glsl"); (format!("{}#define VERTEX\n{body}", common), format!("{common}{body}")) }
impl Scene {
    pub fn new(ctx: &mut dyn RenderingBackend, mist: TextureId, rich: bool) -> Scene {
        let all: Models = serde_json::from_str(include_str!("../assets/models.json")).expect("models.json"); crate::looks::measure(|n| all.models[n].iter().map(|f| f.p.iter().map(|p| Vec3::from_array(*p)).collect()).collect()); let mut rows: Vec<&String> = all.ramps.keys().collect(); rows.sort(); assert!(rows.len() <= 512); let mut dots = vec![255u8; 8 * 512 * 4]; for (r, k) in rows.iter().enumerate() { for (i, c) in all.ramps[*k].iter().enumerate() { for q in 0..3 { dots[(r * 8 + i) * 4 + q] = c[q] as u8 } } }
        let ramps = ctx.new_texture_from_data_and_format(&dots, TextureParams { width: 8, height: 512, min_filter: FilterMode::Nearest, mag_filter: FilterMode::Nearest, ..Default::default() });
        let (mut corners, mut order, mut names, mut meshes): (Vec<Corner>, Vec<u32>, _, _) = (vec![], vec![], HashMap::new(), vec![]); let mut list: Vec<_> = all.models.iter().collect(); list.sort_by_key(|q| q.0);
        let row = |m: &str| rows.iter().position(|r| *r == m).unwrap() as f32; let mut first: HashMap<&str, Vec<u32>> = HashMap::new();
        for (name, faces) in list {
            let begin = corners.len() as u32; first.insert(name, faces.iter().scan(begin, |n, f| { let at = *n; *n += f.p.len() as u32; Some(at) }).collect());
            // faces that meet at a shallow angle share their light, so round things look round
            let flat: Vec<Vec3> = faces.iter().map(|f| { let p: Vec<Vec3> = f.p.iter().map(|q| Vec3::from(*q)).collect(); (1..p.len() - 1).map(|i| (p[i] - p[0]).cross(p[i + 1] - p[0])).fold(Vec3::ZERO, |a, b| a + b).normalize_or(Vec3::Z) }).collect(); let spot = |p: &[f32; 3]| p.map(|v| (v * 200.).round() as i32); let mut meet: HashMap<([i32; 3], &str), Vec<usize>> = HashMap::new(); for (i, f) in faces.iter().enumerate() { for p in &f.p { meet.entry((spot(p), f.m.as_str())).or_default().push(i) } }
            let from = order.len(); let old = aged(&all, name);
            for (i, f) in faces.iter().enumerate() { let first = corners.len() as u32; let row = rows.iter().position(|r| **r == f.m).unwrap() as f32; let pat = match f.t.as_str() { "skin2" if !rich => 0., "skin" | "skin2" => SKIN + finish(name, old, &f.m), t => PATTERNS.iter().position(|p| *p == t).unwrap_or_else(|| panic!("pattern {t}")) as f32 };
                for p in &f.p { let at = Vec3::from(*p); let n = match f.c { Some(c) => at - Vec3::from(c), None => meet[&(spot(p), f.m.as_str())].iter().map(|k| flat[*k]).filter(|n| n.dot(flat[i]).abs() > if name == "f117" { 0.9999 } else { 0.74 }).fold(Vec3::ZERO, |a, n| a + n * n.dot(flat[i]).signum()) }.normalize_or(flat[i]); corners.push(Corner { at: *p, n: n.into(), look: [row, pat] }) }
                for k in 1..f.p.len() as u32 - 1 { order.extend([first, first + k, first + k + 1]) } }
            names.insert(name.clone(), meshes.len()); let n = order.len() - from; let part = order.len(); for i in few(faces) { for k in 1..faces[i].p.len() as u32 - 1 { let c = first[name.as_str()][i]; order.extend([c, c + k, c + k + 1]) } }
            meshes.push(Mesh { size: size(faces), tip: edge(faces, |p| p[1].abs()), tail: edge(faces, |p| -p[0]), from: from as i32, n: n as i32, few: (part as i32, (order.len() - part) as i32), lots: lots(ctx) })
        }
        // the same shapes in the paint of a squadron: the corners again with other colours, and the new markings
        for (n, coat) in crate::paint::all().iter().enumerate() { let doors = ["_r", "_l"].map(|d| format!("{}{d}", coat.body)); for name in coat.parts.keys().chain(&doors) { let Some(faces) = all.models.get(name) else { continue }; let part = coat.parts.get(name); let aged = aged(&all, name); let from = order.len();
            let fan = |order: &mut Vec<u32>, first: u32, n: usize| for k in 1..n as u32 - 1 { order.extend([first, first + k, first + k + 1]) };
            for (i, f) in faces.iter().enumerate() { if part.is_some_and(|p| p.gone.contains(&i)) { continue } let old = first[name.as_str()][i]; let Some(c) = coat.swap.get(&f.m) else { fan(&mut order, old, f.p.len()); continue }; let now = corners.len() as u32; for k in 0..f.p.len() { let mut q = corners[old as usize + k]; q.look[0] = row(c); if q.look[1].floor() == SKIN { q.look[1] = SKIN + finish(name, aged, c) } corners.push(q) } fan(&mut order, now, f.p.len()) }
            for f in part.iter().flat_map(|p| &p.new) { let now = corners.len() as u32; let p: Vec<Vec3> = f.p.iter().map(|q| Vec3::from(*q)).collect(); let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Z); corners.extend(f.p.iter().map(|at| Corner { at: *at, n: n.into(), look: [row(&f.m), 0.] })); fan(&mut order, now, f.p.len()) }
            names.insert(format!("{name}#{}", n + 1), meshes.len()); let (from, n) = (from as i32, (order.len() - from) as i32); let q = &all.models[name]; meshes.push(Mesh { size: size(q), tip: Vec3::ZERO, tail: Vec3::ZERO, from, n, few: (from, n), lots: lots(ctx) }) } }
        let four = |n: &str| UniformDesc::new(n, UniformType::Float4);
        // a chip that knows EARLY need not paint what is hidden behind something nearer; the others get the shader without it
        let mut make = |early: bool| { let [vertex, fragment] = <[String; 2]>::from(source(rich)).map(|s| { let s = crate::view::glsl(&s); if early { let (first, rest) = s.split_once('\n').unwrap(); format!("{first}\n#extension {} : require\n#define EARLY\n{rest}", if cfg!(target_os = "android") { "GL_EXT_conservative_depth" } else { "GL_ARB_conservative_depth" }) } else { s } });
            ctx.new_shader(ShaderSource::Glsl { vertex: &vertex, fragment: &fragment }, ShaderMeta { images: vec!["Ramps".into(), "Mist".into()], uniforms: UniformBlockLayout { uniforms: ["Eye", "Fwd", "Right", "Up", "Sun", "Air", "Grid", "Size"].map(four).to_vec() } }) };
        let shader = make(!crate::crash::plain()).or_else(|_| make(false)).expect("solid shader");
        let layout = [BufferLayout::default(), BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() }]; let at = VertexAttribute::with_buffer; let parts = [at("position", VertexFormat::Float3, 0), at("normal", VertexFormat::Float3, 0), at("look", VertexFormat::Float2, 0), at("ax", VertexFormat::Float4, 1), at("ay", VertexFormat::Float4, 1), at("az", VertexFormat::Float4, 1), at("at", VertexFormat::Float4, 1)];
        let solid = ctx.new_pipeline(&layout, &parts, shader, PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() }); let mix = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha)); let shade = ctx.new_pipeline(&layout, &parts, shader, PipelineParams { depth_test: Comparison::Less, depth_write: true, color_blend: Some(mix), alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)), ..Default::default() });
        let plans = (0..crate::sim::AIR.len()).filter(|k| crate::sim::modes(*k)).map(|k| (k, plan(&all.models, k))).collect();
        Scene { mist, plans, corners: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&corners)), order: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&order)), ramps, solid, shade, names, wear: 0, torn: 0., meshes, plots: HashMap::new() }
    }
    /// One more thing in the next picture. `at` is relative to the eye; `floor` is the height of the ground under it, if it throws a shadow there.
    pub fn put(&mut self, name: &str, at: Vec3, (x, y, z): (Vec3, Vec3, Vec3), kind: Kind, seed: f32, haze: f32, floor: Option<f32>) { let at_name = if self.wear == 0 { None } else { self.names.get(&format!("{name}#{}", self.wear)).copied() }.unwrap_or_else(|| *self.names.get(name).unwrap_or_else(|| panic!("no model called {name}"))); let m = &mut self.meshes[at_name]; let c = Copy1 { x: x.extend(kind as u8 as f32), y: y.extend(seed), z: z.extend(haze), at: at.extend(self.torn) }; m.lots[WHOLE].list.push(c); if let Some(f) = floor { m.lots[DARK].list.push(Copy1 { x: x.extend(Kind::Shadow as u8 as f32), at: at.extend(f), ..c }) } }
    /// The right wingtip and the end of the tail of a model.
    pub fn ends(&self, name: &str) -> (Vec3, Vec3) { let m = &self.meshes[self.names[name]]; (m.tip, m.tail) }
    /// Houses and trees round the eye. A few new squares of land for each picture, the nearest first.
    pub fn stand(&mut self, land: &Land, eye: Vec3, look: Vec3, near: f32) {
        let near = near * NEAR; if eye.z - land.height(eye.x, eye.y) > near { return } let me = (eye.truncate() / PLOT).floor().as_ivec2(); let r = (near / PLOT).ceil() as i32; let far = |k: &(i32, i32)| ((vec2(k.0 as f32, k.1 as f32) + 0.5) * PLOT).distance(eye.truncate());
        if self.plots.len() > 700 { self.plots.retain(|k, _| far(k) < near * 1.6) } let mut want: Vec<(i32, i32)> = (-r..=r).flat_map(|x| (-r..=r).map(move |y| (me.x + x, me.y + y))).filter(|k| far(k) < near + PLOT * 0.7).collect(); want.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for k in want.iter().filter(|k| !self.plots.contains_key(*k)).take(if self.plots.is_empty() { 999 } else { 4 }).copied().collect::<Vec<_>>() { let v = plot(land, k, &self.names); self.plots.insert(k, v); }
        for k in want { let Some(v) = self.plots.get(&k) else { continue }; let mid = ((vec2(k.0 as f32, k.1 as f32) + 0.5) * PLOT).extend(v.first().map_or(0., |s| s.at.z)) - eye; if mid.dot(look) < mid.length() * 0.45 - PLOT * 1.1 { continue }
            for s in v { let at = s.at - eye; let d = at.length(); if d > near || d > 700. && s.size.x < 0.62 { continue } let (x, y) = (s.x.extend(0.) * s.size.x, s.x.perp().extend(0.) * s.size.y); let z = Vec3::Z * s.size.z; let m = &mut self.meshes[s.name]; let c = Copy1 { x: x.extend(Kind::Lit as u8 as f32), y: y.extend(s.seed), z: z.extend(1.), at: at.extend(0.) }; m.lots[if d < 500. { WHOLE } else { AWAY }].list.push(c); if d < near * 0.75 { m.lots[DARK_AWAY].list.push(Copy1 { x: x.extend(Kind::Shadow as u8 as f32), at: at.extend(at.z), ..c }) } } }
    }
    /// Draw all that was put, then forget it. Runs inside no other pass.
    pub fn draw(&mut self, ctx: &mut dyn RenderingBackend, onto: RenderPass, common: &Common) {
        ctx.begin_pass(Some(onto), PassAction::Nothing);
        for k in [WHOLE, AWAY, DARK, DARK_AWAY] { ctx.apply_pipeline(if k < DARK { &self.solid } else { &self.shade }); for m in &mut self.meshes { let (from, n) = if k % 2 == 0 { (m.from, m.n) } else { m.few }; let Lot { buffer, room, list } = &mut m.lots[k]; if list.is_empty() { continue }
            if list.len() > *room { ctx.delete_buffer(*buffer); *room = list.len() * 2; *buffer = ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<Copy1>(*room)) } ctx.buffer_update(*buffer, BufferSource::slice(list)); ctx.apply_bindings_from_slice(&[self.corners, *buffer], self.order, &[self.ramps, self.mist]); ctx.apply_uniforms(UniformsSource::table(&Each { common: *common, size: m.size })); ctx.draw(from, n, list.len() as i32); list.clear() } }
        ctx.end_render_pass()
    }
}

#[cfg(test)]
mod tests { use crate::land::here;
    use super::*;
    /// From far off a house is drawn with its large faces only: they come first, and make up nearly all of it.
    /// Every aircraft with a damage page shows all the parts it has, the left wing on the left and the engines behind the nose.
    #[test] fn the_damage_page_shows_every_part() { use crate::harm::*; let all: Models = serde_json::from_str(include_str!("../assets/models.json")).unwrap(); for k in (0..crate::sim::AIR.len()).filter(|k| crate::sim::modes(*k)) { let p = plan(&all.models, k); let name = crate::sim::AIR[k].name; let count = |part: usize| p.iter().filter(|q| **q == part as u8).count(); for part in 0..8 { assert!(count(part) > 5 || part == ENGINE2 && engines(k) == 1, "{name} shows {} of part {part}", count(part)) } assert!(count(LEFT).abs_diff(count(RIGHT)) < 60, "{name}"); let mean = |part: usize| { let v: Vec<_> = p.iter().enumerate().filter(|q| *q.1 == part as u8).map(|q| (q.0 % PLAN.0, q.0 / PLAN.0)).collect(); (v.iter().map(|q| q.0).sum::<usize>() / v.len(), v.iter().map(|q| q.1).sum::<usize>() / v.len()) }; assert!(mean(LEFT).0 < mean(RIGHT).0 && mean(NOSE).1 < mean(ENGINE).1, "{name}") } }
    #[test] fn every_aircraft_has_all_its_parts() { let all: Models = serde_json::from_str(include_str!("../assets/models.json")).unwrap(); let looks = crate::looks::LOOKS.iter().flat_map(|l| [l.body, l.gear, l.brake.0]); let missing: Vec<_> = looks.chain(crate::looks::BAYS.iter().flat_map(|b| b.doors)).filter(|n| !n.is_empty() && !all.models.contains_key(*n)).collect(); assert!(missing.is_empty(), "{missing:?}") }
    #[test] fn far_houses_keep_their_large_faces() { let all: Models = serde_json::from_str(include_str!("../assets/models.json")).unwrap(); let flat = &all.models["flat"]; let v = few(flat); assert!(v.len() * 2 < flat.len() && v.len() > 20); let mut seen = v.clone(); seen.sort(); seen.dedup(); assert_eq!(seen.len(), v.len()) }
    #[test] fn skins_fit_the_aircraft() {
        let all: Models = serde_json::from_str(include_str!("../assets/models.json")).unwrap(); let kind = |n: &str, paint: &str| { assert!(all.models[n].iter().any(|f| f.m == paint && f.t.starts_with("skin")), "{n} {paint}"); finish(n, aged(&all, n), paint) };
        assert_eq!([kind("f86", "sabre"), kind("f35a_l", "light2dk"), kind("f15e", "strikegrey"), kind("kf21", "koryo"), kind("shar", "snowy"), kind("spitfire1", "darkearth"), kind("zero", "ijngreen"), kind("lancaster_l", "night"), kind("f9f", "navygloss")], [0.1, 0.3, 0., 0., 0., 0.2, 0.2, 0.2, 0.]);
        let area = |f: &Face| { let p: Vec<Vec3> = f.p.iter().map(|q| Vec3::from(*q)).collect(); (1..p.len() - 1).map(|i| (p[i] - p[0]).cross(p[i + 1] - p[0])).sum::<Vec3>().length() };
        for coat in crate::paint::all() { let v = &all.models[&coat.body]; let gone = &coat.parts[&coat.body].gone; let sum = |ok: &dyn Fn(usize, &Face) -> bool| v.iter().enumerate().filter(|(i, f)| ok(*i, f)).map(|q| area(q.1)).sum::<f32>() / v.iter().map(area).sum::<f32>();
            let (skin, lost) = (sum(&|_, f| f.t.starts_with("skin")), sum(&|i, _| gone.contains(&i))); assert!(skin > 0.7 && lost < 0.2, "{}: {skin} is skin, {lost} is left out", coat.body) }
    }
    #[test] fn plots_are_sound() {
        assert_eq!(PATTERNS[SKIN as usize], "skin"); let land = crate::land::country(); let all: Models = serde_json::from_str(include_str!("../assets/models.json")).unwrap(); for (n, v) in &all.models { for f in v { assert!(f.p.len() > 2 && (f.t == "skin2" || PATTERNS.contains(&f.t.as_str())) && all.ramps.contains_key(&f.m), "{n} {} {}", f.m, f.t) } } let names: HashMap<String, usize> = all.models.keys().cloned().enumerate().map(|(i, k)| (k, i)).collect();
        let count = |p: Vec2| { let k = ((p.x / PLOT).floor() as i32, (p.y / PLOT).floor() as i32); let v = plot(&land, k, &names); assert_eq!(v.len(), plot(&land, k, &names).len()); for s in &v { assert!((s.at.z - land.height(s.at.x, s.at.y)).abs() < 0.01 && !land.sea(s.at.x, s.at.y) && !Land::paved(s.at), "{:?}", s.at) } v.len() };
        for c in here().cities { let blocks = crate::london::blocks().values().filter(|b| b.1.truncate().distance(c.at) < 400.).count(); assert!(count(c.at) + blocks * 6 > 40, "{} has no houses", c.name) } assert_eq!(count(vec2(-60000., -20000.)), 0, "nothing stands in the strait"); assert_eq!(count(Vec2::ZERO), 0, "nor on a runway"); assert!((0..40).map(|i| count(vec2(6000. + i as f32 * PLOT, -30000.))).sum::<usize>() > 60, "the country has trees");
    }
}

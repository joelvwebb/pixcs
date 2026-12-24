//! Everything you see, drawn on a 640x360 picture that is enlarged afterwards.
use crate::land::here;
use crate::land::{self, Base, Land, N};
use crate::looks::LOOKS;
use crate::sim::{store, Arm, Fight, Sky, Kind, Mission, Mode, FT, KT, NM, STORES};
use macroquad::prelude::*;
use std::collections::HashMap;
pub const W: f32 = 640.;
pub const H: f32 = 360.;
#[path = "red.rs"] mod red;
#[path = "cabs.rs"] mod cabs;
#[path = "head.rs"] pub mod head;
const FOCAL: f32 = 440.;
const MID: Vec2 = vec2(320., 128.);
const fn rgb(c: u32) -> Color { Color::new((c >> 16 & 255) as f32 / 255., (c >> 8 & 255) as f32 / 255., (c & 255) as f32 / 255., 1.) }
pub const GREEN: Color = rgb(0x8eff96);
pub const DIM: Color = rgb(0x2c844a);
pub const AMBER: Color = rgb(0xffbe48);
pub const RED: Color = rgb(0xff5c40);
pub const PALE: Color = rgb(0xefeadb);
use crate::scene::{Kind::{Flame, Lit, Plain}, Scene};
const VERT: &str = "#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; varying highp vec2 uv; uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); uv = texcoord; }";

/// Smoke and light in front of the solid things; the height in the vertex is how far away it is. Smoke is a ball of ragged puffs, lit from above.
const PAINT_VERT: &str = "#version 130
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; attribute vec4 normal; out vec2 uv; out vec4 ink; flat out vec4 how; uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position.xy, 0.0, 1.0); gl_Position.z = position.z * 2.0 - 1.0; uv = texcoord; ink = color0 / 255.0; how = normal; }";
const PAINT: &str = "#version 130
in vec2 uv; in vec4 ink; flat in vec4 how; uniform vec4 Lamp;
float h2(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), f.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), f.x), f.y); }
void main() {
    if (how.x < 0.5) { gl_FragColor = ink; return; }
    vec2 m = mod(floor(gl_FragCoord.xy), 2.0); float D = (m.y < 0.5 ? m.x * 2.0 : 3.0 - m.x * 2.0) / 4.0 - 0.375, lump = vn(uv * 2.3 + how.y) * 0.65 + vn(uv * 5.1 + how.y * 1.7) * 0.35, d = length(uv) + (0.55 - lump) * 0.75; if (d > 0.92) discard;
    float l = clamp(dot(vec3(uv, sqrt(max(1.0 - d * d, 0.0))), vec3(-0.35, -0.70, 0.45)) + (lump - 0.5) * 1.3, -0.8, 1.0), step5 = floor((l + D * 0.35) * 4.0 + 0.5) / 4.0; vec3 c = how.z > 0.5 ? mix(ink.rgb, vec3(1.0, 0.95, 0.66), clamp(0.85 - d * 1.3 + D * 0.4, 0.0, 1.0)) : ink.rgb * (0.86 + 0.24 * step5);
    float a = ink.a * clamp(floor(((0.92 - d) * 3.2 + D * 0.5) * 4.0 + 0.5) / 4.0, 0.0, 1.0); gl_FragColor = vec4(c, a);
}";
/// The small picture enlarged with sharp pixels, and the edge of every solid thing made darker. The fourth number of a pixel is how far away its thing is; 1 is the land.
const GROWN: &str = "#version 130
in vec2 uv; uniform sampler2D Texture;
void main() {
    vec2 size = vec2(textureSize(Texture, 0)), p = uv * size, i = floor(p - 0.5) + 0.5, f = clamp((p - i - 0.5) / max(fwidth(p), 0.0001) + 0.5, 0.0, 1.0); vec3 c = texture2D(Texture, (i + f) / size).rgb; vec2 q = (floor(p) + 0.5) / size, e = 1.0 / size; float a = texture2D(Texture, q).a;
    if (a < 0.95) { float far = max(max(texture2D(Texture, q + vec2(e.x, 0.0)).a, texture2D(Texture, q - vec2(e.x, 0.0)).a), max(texture2D(Texture, q + vec2(0.0, e.y)).a, texture2D(Texture, q - vec2(0.0, e.y)).a)); if (far > a + 0.014) c *= 0.70; }
    gl_FragColor = vec4(c, 1.0);
}";
fn flames(s: &mut Scene, f: &Fight, j: &crate::sim::Jet, e: &Eye) {
    let k = 0.85 + 0.15 * (f.t * 47.).sin(); for (y, back, up, wide) in LOOKS[j.make()].flames { let at = j.pos + j.r * *y + j.f * *back + j.u * *up - e.pos; let (r, u) = (j.r * *wide, j.u * *wide); s.put("flame", at + j.f * -7.3 * (1. - k), (j.f * k, r, u), Flame, 0., 1., None); s.put("core", at, (j.f, r, u), Flame, 0., 1., None) }
}
/// A jet and what is part of it. Swinging wings turn back with speed.
fn jet(s: &mut Scene, j: &crate::sim::Jet, e: &Eye, shade: Option<f32>) {
    if j.air().prop { let (sn, cs) = if j.fuel > 0. { (get_time() as f32 * (9. + 22. * j.spool)).rem_euclid(std::f32::consts::TAU) } else { 0.4 }.sin_cos(); let (blades, k, x, y) = crate::looks::props(j.make()); for side in &[1f32, -1.][..if y > 0. { 2 } else { 1 }] { let sn = sn * side; s.put(blades, j.pos - e.pos + j.f * x + j.r * y * *side, (j.f * k, (j.r * cs + j.u * sn) * k, (j.u * cs - j.r * sn) * k), Plain, 0., 1., None) } }
    let l = &LOOKS[j.make()]; let at = j.pos - e.pos; let axes = (j.f, j.r, j.u); s.put(l.body, at, axes, Plain, 0., 1., shade); if j.gear_at > 0.05 { s.put(l.gear, at + j.u * 1.2 * (1. - j.gear_at), axes, Plain, 0., 1., shade) }
    if let Some((parts, q, spread, _)) = crate::looks::swing(j.make()) { let (b, a) = (crate::looks::sweep(j.make(), j.mach()) - spread).to_radians().sin_cos(); for (part, k) in parts.into_iter().zip([1., -1.]) { s.put(part, at + j.f * q.x + j.r * q.y * k + j.u * q.z, (j.f * a + j.r * b * k, j.r * a - j.f * b * k, j.u), Plain, 0., 1., shade) } }
    if j.brake > 0. && !j.ground && !l.brake.0.is_empty() { let q = l.brake.1; s.put(l.brake.0, at + j.f * q.x + j.r * q.y + j.u * q.z, axes, Plain, 0., 1., None) }
}
/// What hangs under a jet that took off with `load`.
fn stores(s: &mut Scene, j: &crate::sim::Jet, load: &crate::sim::Load, e: &Eye, shade: Option<f32>) {
    for (k, q, pylon) in crate::looks::hung(&crate::looks::picks(load, j.make()), &j.stores, j.make()) { let at = |q: Vec3| j.pos + j.f * q.x + j.r * q.y + j.u * q.z - e.pos; s.put(match k { 3 if j.air().old => "s3w", 8 if j.air().old => "s8w", _ => ["", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "s12", "s13", "s14"][k] }, at(q), (j.f, j.r, j.u), Plain, 0., 1., shade); if pylon && !j.air().old { s.put("pylon", at(vec3(q.x + 0.2, q.y, q.z + 0.12)), (j.f, j.r, j.u), Plain, 0., 1., None) } }
}
/// Smoke, dust and thin lines, kept until everything solid is drawn, then painted from far to near. What is behind a hill or a house stays hidden.
struct Paint<'a> { e: &'a Eye, land: &'a Land, list: Vec<(f32, f32, Color, [Vertex; 4])> }
impl Paint<'_> {
    fn add(&mut self, z: f32, haze: f32, c: Color, p: [Vec2; 4], uv: [Vec2; 4], how: Vec4) { let deep = ((z.max(0.25) * 4.).log2() / 19.).clamp(0., 1.); self.list.push((z, haze, c, std::array::from_fn(|i| Vertex { position: p[i].extend(deep), uv: uv[i], color: [0; 4], normal: how }))) }
    fn puff(&mut self, at: Vec3, r: f32, c: Color, hot: f32, haze: f32) { let d = at - self.e.pos; if d.dot(self.e.f) < 6. { return } let Some((s, z)) = self.e.see(at) else { return }; let r = (r * 1.25 * FOCAL / z).clamp(0.7, 90.); let q = [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)]; self.add(z, haze, c, q.map(|q| s + q * r), q, vec4(1., (at.x * 0.37 + at.y * 0.11).fract().abs() * 60., hot, 0.)) }
    fn line(&mut self, a: Vec3, b: Vec3, w: f32, c: Color, haze: f32) { if let (Some((p, za)), Some((q, zb))) = (self.e.see(a), self.e.see(b)) { let n = (q - p).perp().normalize_or(Vec2::X) * (w * FOCAL / za.max(zb)).max(0.7) * 0.5; self.add(za.min(zb), haze, c, [p - n, p + n, q + n, q - n], [Vec2::ZERO; 4], Vec4::ZERO) } }
    /// An aircraft too far off to show its shape: a dark fleck, never smaller than a pixel and a half.
    fn speck(&mut self, at: Vec3, size: f32, night: bool) { if at.distance(self.e.pos) > 60000. { return } let Some((s, z)) = self.e.see(at) else { return }; let w = size * FOCAL / z; if w > 5. || !Rect::new(-20., -20., W + 40., H + 40.).contains(s) || !self.land.sees(self.e.pos, at) { return } let (x, y) = (w.max(1.6) / 2., (w / 3.).max(1.) / 2.); let c = if self.e.nvg { rgb(0xffffff) } else if night { rgb(0x8a94ac) } else { rgb(0x2c3038) }; self.add(z, 0.25, Color { a: ((5. - w) / 2.).clamp(0., 1.), ..c }, [vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)].map(|q| s + q), [Vec2::ZERO; 4], Vec4::ZERO) }
    fn draw(mut self, tint: impl Fn(Color, f32) -> Color) {
        self.list.sort_by(|a, b| b.0.total_cmp(&a.0));
        for part in self.list.chunks(600) { let mut m = Mesh { vertices: vec![], indices: vec![], texture: None }; for (z, haze, c, v) in part { let c: [u8; 4] = if v[0].normal.z > 0.5 { *c } else { tint(*c, z * haze) }.into(); let n = m.vertices.len() as u16; m.vertices.extend(v.iter().map(|v| Vertex { color: c, ..*v })); m.indices.extend([0, 1, 2, 0, 2, 3].map(|k| n + k)) } draw_mesh(&m) }
    }
}
/// Everything in the cockpit that can be clicked. Each has a key too, and both go through the same place in main.rs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn { Master, Air, Ground, Next, Weapon(usize), Option, Target, Prev, Scope, Flare, Chaff, Jam, Nvg, Outside, Manual, Range, Jettison, Gear, Hook, Probe, Cat, Page, Way, Zoom, Plain, Lamp, HoldSpeed, HoldHeight, HoldHeading, Time, Eject, Body, Radio }
#[derive(Clone, Copy)]
pub struct Control { pub btn: Btn, at: (f32, f32, f32, f32), pub key: KeyCode, pub label: &'static str, pub name: &'static str }
const fn ctl(btn: Btn, x: f32, y: f32, w: f32, h: f32, key: KeyCode, label: &'static str, name: &'static str) -> Control { Control { btn, at: (x, y, w, h), key, label, name } }
pub const CONTROLS: [Control; 44] = [
    ctl(Btn::Radio, 0., 0., 0., 0., KeyCode::Slash, "/", "Radio calls: tower, deck, tanker, wingmen"),
    ctl(Btn::Master, 259., 286., 29., 12., KeyCode::M, "M", "Master arm"), ctl(Btn::Air, 290., 286., 29., 12., KeyCode::Z, "Z", "Air-to-air mode"), ctl(Btn::Ground, 321., 286., 29., 12., KeyCode::X, "X", "Air-to-ground mode"), ctl(Btn::Next, 352., 286., 29., 12., KeyCode::V, "V", "Next weapon"),
    ctl(Btn::Weapon(0), 396., 243., 48., 8., KeyCode::Key1, "1", "Weapon on row 1"), ctl(Btn::Weapon(1), 396., 251., 48., 8., KeyCode::Key2, "2", "Weapon on row 2"), ctl(Btn::Weapon(2), 396., 259., 48., 8., KeyCode::Key3, "3", "Weapon on row 3"), ctl(Btn::Weapon(3), 396., 267., 48., 8., KeyCode::Key4, "4", "Weapon on row 4"),
    ctl(Btn::Weapon(4), 396., 275., 48., 8., KeyCode::Key5, "5", "Weapon on row 5"), ctl(Btn::Weapon(5), 396., 283., 48., 8., KeyCode::Key6, "6", "Weapon on row 6"), ctl(Btn::Weapon(6), 396., 291., 48., 8., KeyCode::Key7, "7", "Weapon on row 7"), ctl(Btn::Weapon(7), 396., 299., 48., 8., KeyCode::Key8, "8", "Weapon on row 8"),
    ctl(Btn::Option, 446., 290., 26., 19., KeyCode::Key9, "9", "Weapon option: bombs in a string, rockets one or many, rate of fire"), ctl(Btn::Scope, 168., 246., 76., 63., KeyCode::Unknown, "click", "Click a contact on the radar to lock it"), ctl(Btn::Target, 320., 252., 24., 9., KeyCode::T, "T", "Next target"), ctl(Btn::Prev, 295., 252., 24., 9., KeyCode::Minus, "-", "Previous target"),
    ctl(Btn::Chaff, 295., 232., 24., 9., KeyCode::C, "C", "Chaff, against radar missiles"), ctl(Btn::Flare, 320., 232., 24., 9., KeyCode::F, "F", "Flares, against heat missiles"), ctl(Btn::Jam, 295., 242., 24., 9., KeyCode::Key0, "0", "Jammer"), ctl(Btn::Nvg, 320., 242., 24., 9., KeyCode::Semicolon, ";", "Night vision goggles"), ctl(Btn::Page, 295., 262., 24., 9., KeyCode::R, "R", "Left display: status, radar, radar warning"), ctl(Btn::Range, 320., 262., 24., 9., KeyCode::O, "O", "Radar range"), ctl(Btn::Outside, 295., 272., 24., 9., KeyCode::F2, "F2", "Look at the jet from outside"), ctl(Btn::Manual, 320., 272., 24., 9., KeyCode::F1, "F1", "Flight manual"), ctl(Btn::Page, 168., 234., 44., 11., KeyCode::R, "R", "Left display: status, radar, radar warning"), ctl(Btn::Range, 212., 234., 32., 11., KeyCode::O, "O", "Radar range"),
    ctl(Btn::Flare, 92., 277., 16., 16., KeyCode::F, "F", "Flares, against heat missiles"), ctl(Btn::Jettison, 138., 244., 16., 48., KeyCode::Backspace, "Backspace", "Drop bombs, ground missiles and tanks"), ctl(Btn::Jettison, 486., 244., 16., 48., KeyCode::Backspace, "Backspace", "Drop bombs, ground missiles and tanks"), ctl(Btn::Gear, 108., 302., 24., 50., KeyCode::G, "G", "Landing gear"), ctl(Btn::Way, 268., 218., 104., 12., KeyCode::Y, "Y", "Steer to target, base, carrier or tanker"),
    ctl(Btn::HoldSpeed, 267., 232., 26., 9., KeyCode::N, "N", "Autopilot: hold speed"), ctl(Btn::HoldHeight, 267., 242., 26., 9., KeyCode::K, "K", "Autopilot: hold height"), ctl(Btn::HoldHeading, 267., 252., 26., 9., KeyCode::J, "J", "Autopilot: hold heading"), ctl(Btn::Hook, 267., 262., 26., 9., KeyCode::H, "H", "Carrier hook"), ctl(Btn::Probe, 267., 272., 26., 9., KeyCode::I, "I", "Refuelling probe"),
    ctl(Btn::Zoom, 347., 232., 26., 9., KeyCode::Comma, ",", "Map scale"), ctl(Btn::Plain, 347., 242., 26., 9., KeyCode::U, "U", "Fewer signs on the head-up display"), ctl(Btn::Lamp, 347., 252., 26., 9., KeyCode::L, "L", "Cockpit lights"), ctl(Btn::Cat, 347., 262., 26., 9., KeyCode::Enter, "Enter", "Fire the catapult"), ctl(Btn::Time, 347., 272., 26., 9., KeyCode::Period, ".", "Pass time faster on long flights"), ctl(Btn::Eject, 302., 566., 36., 24., KeyCode::F4, "F4", "Eject. Press it twice"), ctl(Btn::Body, 0., 0., 0., 0., KeyCode::F3, "F3", "Show or hide your body")];
pub fn controls(make: usize) -> &'static [Control] { if make == 0 { &CONTROLS } else { cabs::controls(make) } }
/// Name of a radar contact, how fast it is closing in knots, and which way it is facing.
fn about(f: &Fight, i: usize) -> (&'static str, f32, &'static str) { let (j, t) = (&f.jets[0], &f.jets[i]); let n = (t.pos - j.pos).normalize_or_zero(); let a = t.vel.normalize_or_zero().dot(n); (t.called(), (j.vel - t.vel).dot(n) * KT, if a < -0.5 { "nose on" } else if a > 0.5 { "tail on" } else { "side on" }) }
/// Where a place falls on the radar picture, if it is inside it.
fn scope(f: &Fight, reach: f32, p: Vec3) -> Option<Vec2> { let j = &f.jets[0]; let d = p - j.pos; let b = (d.x.atan2(d.y).to_degrees() - j.heading() + 540.).rem_euclid(360.) - 180.; let d = d.truncate().length(); (b.abs() < 58. && d < reach).then(|| { let (o, round) = match j.make() { 0 => (vec2(206., 306.), None), n => cabs::cab(n).radar().unwrap_or_default() }; (o + if let Some(k) = round { vec2(b * 0.41 * (0.35 + 0.65 * d / reach), -d / reach * 46.) * k } else { vec2(b * 0.6, -d / reach * 58.) }).round() }) }
/// The contact nearest a click on the radar picture, in whichever mode it is in.
pub fn contact(f: &Fight, panel: &Panel, at: Vec2) -> Option<usize> { let reach = panel.range.min(f.jets[0].air().radar as u32) as f32 * NM; let near = |v: Vec<(usize, Vec3)>| v.into_iter().filter_map(|(i, p)| Some((i, scope(f, reach, p)?.distance(at)))).filter(|q| q.1 < 9.).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0); if f.mode == Mode::Ground && !f.jets[0].air().easy { near(f.marks().into_iter().map(|i| (i, f.targets[i].pos)).collect()) } else { near(f.enemies().filter(|i| f.on_radar(*i)).map(|i| (i, f.jets[i].pos)).collect()) } }
/// The part of a line that lies inside a box.
fn clip(a: Vec2, b: Vec2, lo: Vec2, hi: Vec2) -> Option<(Vec2, Vec2)> {
    let d = b - a; let (mut s, mut t) = (0f32, 1f32);
    for (p, q) in [(-d.x, a.x - lo.x), (d.x, hi.x - a.x), (-d.y, a.y - lo.y), (d.y, hi.y - a.y)] { if p == 0. { if q < 0. { return None } } else if p < 0. { s = s.max(q / p) } else { t = t.min(q / p) } }
    (s < t).then(|| (a + d * s, a + d * t))
}
/// The middle of a chart in its own cells, kept so that it never runs off the edge.
fn middle(w: f32, h: f32, mid: Vec2, k: f32) -> Vec2 { let n = N as f32; let c = (mid - crate::land::here().mid) * vec2(1., -1.) / here().cell + n / 2.; let (sw, sh) = (w * k / here().cell, h * k / here().cell); vec2(if sw < n { c.x.clamp(sw / 2., n - sw / 2.) } else { n / 2. }, if sh < n { c.y.clamp(sh / 2., n - sh / 2.) } else { n / 2. }) }
impl Control { pub fn rect(&self) -> Rect { Rect::new(self.at.0, self.at.1, self.at.2, self.at.3) } }
/// How the displays are set up.
pub struct Panel { pub page: usize, pub nvg: bool, pub range: u32, pub zoom: usize, pub plain: bool, pub lamp: bool, pub warp: u32, pub body: bool }
pub const ZOOMS: [f32; 5] = [100., 250., 500., 1000., 2500.];     // metres in one pixel of the moving map
pub struct Eye { pos: Vec3, f: Vec3, r: Vec3, u: Vec3, pub nvg: bool, own: bool, wings: bool }     // `own` draws your jet with all it carries; `wings` only its body, for a look over your shoulder
impl Eye {
    /// The pilot's eyes, with the head turned this far to the right and up.
    pub fn new(f: &Fight, turn: Vec2) -> Eye { let j = &f.jets[0]; let (a, r, u) = head::axes(turn); let to = |v: Vec3| j.f * v.x + j.r * v.y + j.u * v.z; Eye { pos: j.pos + j.f * 4. + j.u, f: to(a), r: to(r), u: to(u), nvg: false, own: false, wings: turn.x.abs() > 0.95 } }
    /// From outside: `turn` swings the camera round the jet and up or down, in radians, `far` metres off.
    pub fn around(f: &Fight, turn: Vec2, far: f32) -> Eye {
        let j = &f.jets[0]; let a = j.heading().to_radians() + turn.x; let d = vec3(a.sin() * turn.y.cos(), a.cos() * turn.y.cos(), -turn.y.sin()); let r = vec3(d.y, -d.x, 0.).normalize(); let mut pos = j.pos - d * far + r.cross(d) * far * 0.12; pos.z = pos.z.max(f.land.height(pos.x, pos.y) + 1.5); if f.decks.iter().any(|d| d.over(pos)) { pos.z = pos.z.max(crate::deck::HIGH + 1.5) } Eye { pos, f: d, r, u: r.cross(d), nvg: false, own: true, wings: false }
    }
    /// Slowly round the jet from below, with the jet in the left half of the picture: for the weapons board.
    pub fn board(f: &Fight) -> Eye { let mut e = Eye::around(f, vec2(2.6 + f.t * 0.2, -0.42), 31. * match f.jets[0].make() { 15 => 1.35, 2 | 9 => 1.28, 5 | 6 | 10 | 13 => 1.17, _ => 1. }); e.pos += e.r * 160. / FOCAL * e.pos.distance(f.jets[0].pos); e }
    /// From a fixed place, looking at something that flies past.
    pub fn watch(pos: Vec3, at: Vec3) -> Eye { let f = (at - pos).normalize(); let r = vec3(f.y, -f.x, 0.).normalize(); Eye { pos, f, r, u: r.cross(f), nvg: false, own: true, wings: false } }
    /// Out of the jet, turning your head by `turn` radians.
    pub fn seat(s: &crate::sim::Seat, turn: Vec2) -> Eye { let (b, a) = turn.x.sin_cos(); let (f, r) = (s.f * a + s.r * b, s.r * a - s.f * b); let (b, a) = turn.y.sin_cos(); let d = f * a + s.u * b; Eye { pos: s.pos, f: d, r, u: r.cross(d), nvg: false, own: true, wings: false } }
    pub fn far(&self, p: Vec3) -> f32 { self.pos.distance(p) }
    pub fn see(&self, p: Vec3) -> Option<(Vec2, f32)> { let d = p - self.pos; let z = d.dot(self.f); (z > 1.).then(|| (MID + vec2(d.dot(self.r), -d.dot(self.u)) * FOCAL / z, z)) }
    fn way(&self, d: Vec3) -> Option<Vec2> { self.see(self.pos + d.normalize_or_zero() * 1000.).map(|p| p.0) }
}
/// A flat face on the screen: its corners, how far off each is, how many there are, and its colour.
type Shape = ([Vec2; 12], [f32; 12], usize, Color);
pub struct View { font: Texture2D, glyphs: HashMap<char, (f32, f32)>, body: Vec<Texture2D>, pits: std::cell::RefCell<Vec<(usize, Texture2D)>>, map: Texture2D, _kept: Vec<Texture2D>, chart: Texture2D, world: Material, rough: Material, coarse: RenderTarget, paint: Material, pub grown: Material, pub plain: Material, scene: std::cell::RefCell<Scene>, houses: Vec<(Vec3, f32, &'static str, f32)> }

const WARP: [&str; 8] = ["x1", "x2", "", "x4", "", "", "", "x8"];
/// The hand of a dial.
fn hand(x: f32, y: f32, r: f32, a: f32, c: Color) { let d = vec2(a.sin(), -a.cos()); let n = vec2(d.y, -d.x); let p = vec2(x, y); draw_triangle(p + n * r * 0.075, p - n * r * 0.075, p + d * r * 0.84, c); draw_triangle(p + n * r * 0.075, p - n * r * 0.075, p - d * r * 0.25, c); draw_circle(x, y, r * 0.13, rgb(0x3a3c42)) }
fn power(j: &crate::sim::Jet) -> String { if j.fuel <= 0. { "No fuel".into() } else if j.air().push.1 == 0. { format!("{:.0} %", j.power * 100.) } else if j.power > 0.9 { format!("AB {:.0}", (j.power - 0.9) * 1000.) } else if j.power > 0.88 { "MIL".to_string() } else if j.power < 0.02 { "IDLE".into() } else { format!("{:.0} %", j.power / 0.9 * 100.) } }
/// The state of flight of the simple aircraft in six short lines.
fn state(f: &Fight) -> [(String, Color); 6] { let j = &f.jets[0]; let (name, to) = f.onward(); let b = to.x.atan2(to.y).to_degrees().rem_euclid(360.); let ready = f.arm != Arm::Gun && f.safe().is_none() && (f.ready() || f.arm.bomb()); let (won, all) = f.goal();
        [(format!("{name} {b:03.0} {:.0}nm", to.length() / NM), GREEN), (if all > 0 { format!("Done {won}/{all}") } else { "Free flight".into() }, if all > 0 && won == all { AMBER } else { GREEN }), (if ready { "READY" } else if f.master { "ARMED" } else { "SAFE" }.into(), if ready { AMBER } else if f.master { RED } else { DIM }), (format!("Wheels {}", if j.gear { "down" } else { "up" }), if j.gear { AMBER } else { GREEN }), (format!("Chaff {}  Flares {}", j.chaff, j.flares), if j.flares.min(j.chaff) < 8 { RED } else { GREEN }), (format!("Damage {:.0}%", 100. - j.hp.max(0.)), if j.hp < 100. { AMBER } else { DIM })] }
impl View {
    pub fn new(land: &Land) -> View {
        let load = |b: &[u8]| { let t = Texture2D::from_file_with_format(b, Some(ImageFormat::Png)); t.set_filter(FilterMode::Nearest); t }; let g: HashMap<String, (f32, f32)> = serde_json::from_str(include_str!("../assets/font.json")).expect("font.json");
        let fine = |b: &[u8]| { let t = load(b); t.set_filter(FilterMode::Linear); t };
        let chart = load(land::chart());
        let (mut map, mut kept) = (None, vec![]); let u = |n: &str| UniformDesc::new(n, UniformType::Float4);
        // the land twice: roughly, to learn how far every ray can go at once, then finely from there on. The desktop kind of shader, because only that one can write how far away a pixel is
        let vert = VERT.replace("#version 100", "#version 130"); let source = |head: &str| include_str!("common.glsl").replacen("#version 130", &format!("#version 130\n#define MID vec2({:.1}, {:.1})\n#define CELL {:.1}\n#define RANGE {}\n#define PAC {}\n{head}", here().mid.x, here().mid.y, here().cell, !here().nam(), here().pac()), 1) + include_str!("world.glsl"); let names = ["Eye", "Fwd", "Right", "Up", "Field", "Ship", "Sun", "Air", "Grid"].map(u).to_vec(); let over = PipelineParams { depth_test: miniquad::Comparison::Always, depth_write: true, ..Default::default() };
        let land_shader = |head: &str, more: &[&str]| load_material(ShaderSource::Glsl { vertex: &vert, fragment: &source(head) }, MaterialParams { uniforms: names.clone(), textures: ["Relief", "Cover"].iter().chain(more).map(|s| s.to_string()).collect(), pipeline_params: over }).expect("land shader"); let (rough, world) = (land_shader("#define COARSE", &[]), land_shader("", &["Coarse"]));
        let coarse = render_target(240, 135); coarse.texture.set_filter(FilterMode::Nearest); world.set_texture("Coarse", coarse.texture.clone());
        let mixed = |k| miniquad::BlendState::new(miniquad::Equation::Add, miniquad::BlendFactor::Value(miniquad::BlendValue::SourceAlpha), k); let paint = load_material(ShaderSource::Glsl { vertex: PAINT_VERT, fragment: PAINT }, MaterialParams { uniforms: vec![u("Lamp")], pipeline_params: PipelineParams { depth_test: miniquad::Comparison::LessOrEqual, depth_write: false, color_blend: Some(mixed(miniquad::BlendFactor::OneMinusValue(miniquad::BlendValue::SourceAlpha))), color_write: (true, true, true, false), ..Default::default() }, ..Default::default() }).expect("paint shader");
        let grown = load_material(ShaderSource::Glsl { vertex: &vert, fragment: GROWN }, Default::default()).expect("outline shader");
        let plain = load_material(ShaderSource::Glsl { vertex: VERT, fragment: "#version 100\nprecision mediump float; varying highp vec2 uv; uniform sampler2D Texture; void main() { gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0); }" }, Default::default()).expect("plain shader");   // the finished picture has no see-through parts
        for (n, im, repeat) in [("Texture", &land.map, false), ("Relief", &land.relief, true), ("Cover", &land.cover, false)] { let t = Texture2D::from_image(im); t.set_filter(FilterMode::Linear); if repeat { use macroquad::miniquad::TextureWrap::Repeat; unsafe { get_internal_gl() }.quad_context.texture_set_wrap(t.raw_miniquad_id(), Repeat, Repeat) } if n == "Texture" { map = Some(t) } else { for m in [&rough, &world] { m.set_texture(n, t.clone()) } kept.push(t) } }     // the material only remembers a number, so the textures must be kept here
        let mut r = crate::sim::Rng(77); let mut houses: Vec<(Vec3, f32, &str, f32)> = vec![];
        for c in here().cities { for _ in 0..(c.size * 9.) as i32 { let p = c.at + vec2(r.s() + r.s(), r.s() + r.s()) * c.size * 320.; if !land.sea(p.x, p.y) && land.town(p.x, p.y) > 0.5 { houses.push((land.ground(p.x, p.y), r.f() * 0.4, if here().pac() { "palmhut" } else { "block" }, if here().pac() { 0.8 + r.f() * 0.5 } else if here().nam() { 0.28 + r.f() * r.f() * 0.5 } else { 0.4 + r.f() * r.f() * 1.8 })) } } } if !here().nam() { let p = here().cities[0].at + vec2(3500., -1500.); houses.push((land.ground(p.x, p.y), 0.2, "spire", 1.)) }
        View { font: load(include_bytes!("../assets/font.png")), glyphs: g.iter().filter_map(|(k, v)| Some((k.chars().next()?, *v))).collect(), pits: Default::default(), body: [&include_bytes!("../assets/legs.png")[..], include_bytes!("../assets/stick.png"), include_bytes!("../assets/arm.png"), include_bytes!("../assets/lever.png"), include_bytes!("../assets/hand.png"), include_bytes!("../assets/mate.png")].map(&fine).into(), map: map.expect("map"), _kept: kept, chart, world, rough, coarse, paint, grown, plain, scene: std::cell::RefCell::new(Scene::new(unsafe { get_internal_gl() }.quad_context)), houses }
    }
    pub fn width(&self, s: &str) -> f32 { s.chars().map(|c| if c == ' ' { 3. } else { self.glyphs.get(&c).map_or(5., |g| g.1 + 1.) }).sum::<f32>() - 1. }
    pub fn text(&self, s: &str, x: f32, y: f32, c: Color) { self.big(s, x, y, c, 1.) }
    pub fn big(&self, s: &str, x: f32, y: f32, c: Color, k: f32) { let (mut x, y) = if k < 1. { ((x * 6.).round() / 6., (y * 6.).round() / 6.) } else { (x.round(), y.round()) }; for ch in s.chars() { if ch == ' ' { x += 3. * k; continue } let Some(&(gx, gw)) = self.glyphs.get(&ch).or(self.glyphs.get(&'?')) else { continue }; draw_texture_ex(&self.font, x, y, c, DrawTextureParams { source: Some(Rect::new(gx, 0., gw, 9.)), dest_size: Some(vec2(gw, 9.) * k), ..Default::default() }); x += (gw + 1.) * k } }
    fn small(&self, s: &str, x: f32, y: f32, c: Color) { self.big(s, x - self.width(s) / 3., y, c, 2. / 3.) }
    pub fn right(&self, s: &str, x: f32, y: f32, c: Color) { self.text(s, x - self.width(s), y, c) }
    pub fn mid(&self, s: &str, x: f32, y: f32, c: Color) { self.text(s, x - self.width(s) / 2., y, c) }

    /// The land and sky, then everything on or above them.
    /// The world as seen by `e`, onto `small`: the land on the graphics chip, then everything solid, then smoke and lights.
    pub fn outside(&self, f: &Fight, e: &Eye, small: &RenderTarget) {
        let v = |v: Vec3, w: f32| [v.x, v.y, v.z, w]; let k = &f.sky; let below = k.cover() * ((k.base - e.pos.z) / 200.).clamp(0., 1.); let inside = k.cover() * (1. - (e.pos.z - k.base).abs() / 180.).max(0.); let flash = e.pos.z < k.base && k.rain > 0.6 && (f.t * 9.).floor() * 0.7391 % 1. > 0.6 && (f.t * 0.9).floor() * 0.6180 % 1. > 0.86; let light = if flash { 0.8f32.max(k.light) } else { k.light }; let sky = Sky { light, ..*k };
        let (w, h) = (small.texture.width(), small.texture.height()); let mut common = crate::scene::Common { eye: v(e.pos, if e.nvg { 2. } else { 0. }), fwd: v(e.f, f.t), right: v(e.r, 0.), up: v(e.u, 0.), sun: v(k.sun, light), air: [k.gaps, k.sight * (1. - inside * 0.96), below, k.base], grid: [w, h, w * FOCAL / W, 0.] };
        let b = Base::near(e.pos); let a = b.heading.to_radians(); let field = [b.at.x, b.at.y, a.sin(), a.cos()]; let ship = f.decks.iter().min_by(|a, b| a.pos.distance(e.pos).total_cmp(&b.pos.distance(e.pos))).unwrap(); let (q, a) = (ship.local(e.pos), ship.heading.to_radians()); let hull = [q.x, q.y, a.sin(), a.cos()]; common.grid[3] = (ship.red || crate::deck::old()) as u8 as f32;
        for (m, to) in [(&self.rough, &self.coarse), (&self.world, small)] { set_camera(&Camera2D { render_target: Some(to.clone()), ..Camera2D::from_display_rect(Rect::new(0., 0., W, H)) }); gl_use_material(m); for (n, v) in [("Eye", common.eye), ("Fwd", common.fwd), ("Right", common.right), ("Up", common.up), ("Sun", common.sun), ("Air", common.air), ("Grid", common.grid), ("Field", field), ("Ship", hull)] { m.set_uniform(n, v) }
            if to.texture == self.coarse.texture { m.set_uniform("Grid", [to.texture.width(), to.texture.height(), common.grid[2], common.grid[3]]) } draw_texture_ex(&self.map, 0., 0., WHITE, DrawTextureParams { dest_size: Some(vec2(W, H)), ..Default::default() }) }
        gl_use_default_material(); let mut scene = self.scene.borrow_mut(); let s = &mut *scene; let mut p = Paint { e, land: &f.land, list: vec![] };
        let flat = |a: f32| (vec3(a.cos(), a.sin(), 0.), vec3(-a.sin(), a.cos(), 0.)); let seen = |q: Vec3, reach: f32| { let d = q - e.pos; let l = d.length(); l < reach && d.dot(e.f) > l * 0.45 - 110. };
        s.stand(&f.land, e.pos, e.f, if w < 900. { 0.7 } else { 1. });
        for (q, a, name, k) in &self.houses { if !seen(*q, if *name == "spire" { 30000. } else { 16000. }) { continue } let (x, y) = flat(*a); let w = k.min(1.); s.put(name, *q - e.pos, (x * w, y * w, Vec3::Z * *k), Lit, a * 9., 1., (q.distance(e.pos) < 3000.).then_some(q.z - e.pos.z)) }
        if e.pos.truncate().distance(b.at) < 12000. { let (x, y) = flat(-b.heading.to_radians()); let mut stand = |name: &str, u: f32, v: f32, (p, q): (Vec3, Vec3), far: f32| { let at = b.world(u, v) + Vec3::Z * if far == 5000. { crate::sim::WHEELS } else { 0. }; if seen(at, far) { s.put(name, at - e.pos, (p, q, Vec3::Z), Lit, (v * 0.37).fract().abs(), 1., (at.distance(e.pos) < 2500.).then_some(b.world(u, v).z - e.pos.z)) } };
            for v in [-250., -190., 230.] { stand("hangar", 250., v, (x, y), 9000.) } stand("tower", 290., 20., (y, -x), 9000.); for i in 0..6 { stand("shelter", 300., -390. + i as f32 * 32. - if i > 3 { 480. } else { 0. }, (x, y), 9000.) } stand("fuel", 356., 90., (x, y), 9000.); stand("fuel", 356., 130., (x, y), 9000.); for (v, n) in [(330., "flat"), (372., "shed"), (290., "flat"), (-60., "shed")] { stand(n, 372., v, (y, -x), 6000.) }
            let truck = if b.ours { "truck_b" } else { "truck_r" }; for (u, v) in [(224., -120.), (224., -112.), (224., -104.), (212., 40.), (236., 150.)] { stand(truck, u, v, (y, -x), 3500.) } for i in 0..6 { let (l, u, v) = (&LOOKS[crate::crew::fleet(b.ours, i)], 130. + (i % 2) as f32 * 45., -330. + i as f32 * 24.); for part in [l.body, l.gear] { stand(part, u, v, (-x, y), 5000.) } } for k in 0..14 { stand(["palm", "oak"][k % 2], 345., -300. + k as f32 * 46., (x, y), 1600.) } }
        for d in f.decks.iter().filter(|d| d.pos.distance(e.pos) < 20000.) { let (y, x) = { let a = d.heading.to_radians(); (vec3(a.sin(), a.cos(), 0.), vec3(a.cos(), -a.sin(), 0.)) }; if crate::deck::old() { s.put("essex", d.pos.truncate().extend(0.) - e.pos, (y, x, Vec3::Z * crate::deck::HIGH / 17.), Plain, 0., 1., None) } else if d.red { s.put("liaoning", d.pos.truncate().extend(0.) - e.pos, (y, x, Vec3::Z), Plain, 0., 1., None) } else { let q = d.world(vec2(29., -42.)); s.put("island", q - e.pos, (y, -x, Vec3::Z), Lit, 0., 1., Some(q.z - e.pos.z)) }
            for (k, q) in crate::crew::parked(d.red) { let q = d.world(q); if seen(q, 6000.) { let l = &LOOKS[k]; let (a, b) = ((y - x * 0.8).normalize(), (x + y * 0.8).normalize()); for part in [l.body, l.gear] { s.put(part, q + Vec3::Z * crate::sim::WHEELS - e.pos, (a, b, Vec3::Z), Plain, 0., 1., Some(q.z - e.pos.z)) } if k == 5 { for (part, g) in [("f14r", 1.), ("f14l", -1.)] { let (sn, cs) = 48f32.to_radians().sin_cos(); s.put(part, q + Vec3::Z * (crate::sim::WHEELS + 0.3) + a * 0.1 + b * 2.75 * g - e.pos, (a * cs + b * sn * g, b * cs - a * sn * g, Vec3::Z), Plain, 0., 1., None) } } } } }
        for h in crate::crew::hands(f, e.pos) { if seen(h.at, if h.name.contains("_w") || h.name.contains("_s") { 700. } else { 1500. }) { s.put(h.name, h.at - e.pos, (h.f, vec3(h.f.y, -h.f.x, 0.), Vec3::Z), Plain, 0., 1., (h.at.distance(e.pos) < 400.).then_some(h.at.z - e.pos.z)) } }
        for q in f.targets.iter().filter(|q| q.hp > 0. && !q.gone && seen(q.pos, if q.kind.ship() { 45000. } else { 17000. })) { let still = matches!(q.kind, Kind::Shed | Kind::Fuel | Kind::Hangar | Kind::Depot); let (x, y) = flat(if q.drive > 0. || q.kind.ship() { 1.57 - q.heading.to_radians() } else { q.pos.x * 0.7 });
            // drawn larger the further off they are, or nobody would find them in time
            let d = q.pos.distance(e.pos); let k = if q.kind.ship() { (d / 9000.).clamp(1., 2.) } else if still { (d / 2200.).clamp(1., 3.) } else { (d / 900.).clamp(1., 5.) };
            if q.drive > 0. && !q.kind.ship() && d < 14000. { for i in 0..6 { let t = (f.t * 0.45 + i as f32 / 6. + q.pos.x.fract()).fract(); p.puff(q.pos - x * (4. + t * 42.) * (d / 4000.).clamp(1., 2.) + Vec3::Z * (1.5 + t * 5.), (1.5 + t * 5.) * (d / 4000.).clamp(1., 2.2), Color { a: 0.6 * (1. - t), ..rgb(0xd9c39a) }, 0., 0.5) } }
            let pac = here().pac(); let nam = here().nam() && !pac; if q.kind == Kind::Bridge { continue } if nam && q.kind == Kind::Launcher { let p = q.pos + x * 45.; s.put("fansong", p.truncate().extend(f.land.height(p.x, p.y)) - e.pos, (x, y, Vec3::Z), Lit, 0.4, 1., None) }
            let name = match q.kind { Kind::Launcher | Kind::Hawk if pac => "aagun", Kind::Junk if pac => "barge", Kind::Landing if pac => "maru", Kind::Destroyer if pac => if (q.pos.x * 0.0007).sin() > 0.6 { "ijn_ca" } else { "ijn_dd" }, Kind::Tank if pac => "type95", Kind::Pilot if pac => "raft", Kind::Jolly if pac => if q.drive < 20. { "pbyw" } else { "pby" }, Kind::Launcher if nam => "sa2", Kind::Tank if nam => "t54", Kind::Truck if nam => "zil", Kind::Shed | Kind::Hangar => "hangar", Kind::Fuel | Kind::Depot => "fuel", Kind::Truck => "truck_r", Kind::Lorry => "truck_b", Kind::Tank => "tank_r", Kind::Friend => "tank_b", Kind::Destroyer => "destroyer", Kind::Escort => "escort", Kind::Landing => "lst", Kind::Amphib => "amphib", Kind::Hawk => "hawk", Kind::Launcher => "sa8", Kind::Hulk => "wreck", Kind::Flak => "flak57", Kind::Bridge => "truss", Kind::Junk => "junk", Kind::Pilot => "y_stand", Kind::Jolly => "jolly" }; let up = Vec3::Z * if pac && q.kind == Kind::Jolly { 0.9 + 1.5 * (q.drive - 20.).max(0.) } else if q.kind == Kind::Jolly { 45. } else { 0. }; s.put(name, q.pos + up - e.pos, (x * k, y * k, Vec3::Z * k), Plain, (q.pos.x * 0.013).fract().abs(), 0.45, (!q.kind.ship() && d < 5000.).then_some(q.pos.z - e.pos.z)) }
        for j in f.jets.iter().skip(1).filter(|j| !j.dead) { p.speck(j.pos, if j.big.is_some() || j.raid && j.enemy { 34. } else { 21. }, f.night); if !seen(j.pos, 18000.) { continue } let axes = (j.f, j.r, j.u); let floor = j.pos.z - f.land.height(j.pos.x, j.pos.y) < 150. && j.pos.distance(e.pos) < 4000.; let shade = floor.then(|| self.floor(f, j) - e.pos.z); if let Some(k) = j.big { let b = &crate::haul::BIGS[k]; s.put(b.model, j.pos - e.pos, axes, Plain, 0., 1., shade); let turn = f.t * 31.; for (x, y, z) in b.props.0 { for side in [1., -1.] { let (sn, cs) = (turn + y * side).sin_cos(); let k = b.props.1; s.put("prop", j.pos + j.f * *x + j.r * *y * side + j.u * *z - e.pos, (j.f * k, (j.r * cs + j.u * sn) * k, (j.u * cs - j.r * sn) * k), Plain, 0., 1., None) } } continue } if j.raid && j.enemy && !here().nam() { s.put("badger", j.pos - e.pos, axes, Plain, 0., 1., shade); continue } if j.raid && j.enemy && here().pac() && j.kind == crate::pacific::KATE { s.put("betty", j.pos - e.pos, axes, Plain, 0., 1., shade); let turn = f.t * 31.; for side in [1., -1.] { let (sn, cs) = (turn + side).sin_cos(); s.put("prop3", j.pos + j.f * 3.95 + j.r * 3.25 * side - j.u * 0.1 - e.pos, (j.f * 1.7, (j.r * cs + j.u * sn) * 1.7, (j.u * cs - j.r * sn) * 1.7), Plain, 0., 1., None) } continue } jet(s, j, e, shade); if j.pos.distance(e.pos) < 700. { stores(s, j, &j.stores, e, None) } if j.spool > 0.92 { flames(s, f, j, e) } }
        // a bridge stands in the country whether anyone was sent there or not; one that was brought down has lost its middle
        for (_, at, h) in here().bridges { let mid = at.extend(f.land.height(at.x, at.y).max(0.) + 11.); if !seen(mid, 20000.) { continue } let a = h.to_radians(); let (x, y) = (vec3(a.sin(), a.cos(), 0.), vec3(-a.cos(), a.sin(), 0.)); let down = f.targets.iter().any(|q| q.kind == Kind::Bridge && q.hp <= 0. && q.pos.truncate().distance(*at) < 500.); for i in -9i32..=9 { let q = *at + x.truncate() * (i as f32 * 40. - i.signum() as f32 * 60.); if i.abs() > 3 && !f.land.sea(q.x, q.y) { continue } if i != 0 || !down { s.put("truss", mid + x * i as f32 * 40. - e.pos, (x, y, Vec3::Z), Lit, 0.3, 1., None) } } }
        for k in &f.tankers { p.speck(k.pos, 40., f.night); if seen(k.pos, 24000.) { s.put(if here().nam() { "kc135" } else { "tanker" }, k.pos - e.pos, (k.f, k.r, k.u), Plain, 0., 1., None) } if k.basket.distance(e.pos) < 3000. { p.line(k.pos - k.f * 18. - k.u * 1.5, k.basket, 0.12, rgb(0x2c2e36), 1.); let ring = |i: i32| { let t = i as f32 * 0.628; k.basket + (k.r * t.cos() + k.u * t.sin()) * 0.42 }; for i in 0..10 { p.line(ring(i), ring(i + 1), 0.11, rgb(0xe6e2d2), 1.); p.line(ring(i), k.basket + k.f * 0.7, 0.05, rgb(0x8d8f8c), 1.) } } }
        for m in f.missiles.iter().filter(|m| m.pos.distance(e.pos) < 8000.) { let d = m.vel.normalize_or(Vec3::Y); if seen(m.pos, 2500.) { let r = d.any_orthonormal_vector(); s.put(match m.arm { Arm::Aim120 => "s2", Arm::Maverick => "s6", Arm::Harm => "s7", Arm::Harpoon => "s5", _ => "s1" }, m.pos - e.pos, (d, r, d.cross(r)), Plain, 0., 1., None) } else { p.line(m.pos - d * 3., m.pos, 0.25, rgb(0xdcdfda), 1.) } }
        for b in f.bombs.iter().filter(|b| b.pos.distance(e.pos) < 5000.) { let d = b.vel.normalize_or(-Vec3::Z); if b.arm != Arm::Rocket && seen(b.pos, 2000.) { let r = d.any_orthonormal_vector(); s.put(match b.arm { Arm::Gbu12 => "s4", Arm::Small => "s12", Arm::Heavy => "s13", Arm::Torpedo => "s14", _ if f.jets[0].air().old => "s3w", _ => "s3" }, b.pos - e.pos, (d, r, d.cross(r)), Plain, 0., 1., None) } else { p.line(b.pos - d * 2.2, b.pos, if b.arm == Arm::Rocket { 0.2 } else { 0.4 }, if b.arm == Arm::Rocket { rgb(0xffd890) } else { rgb(0x39422b) }, 1.) } }
        if e.own && !f.jets[0].dead { self.outer(f, e, s, &mut p) } if e.wings { jet(s, &f.jets[0], e, None) }
        for q in &f.puffs { let age = q.t / q.life; let hot = q.hot > 0. && age < 0.35 * q.hot; let c = if hot { if age < 0.12 * q.hot { rgb(0xfff6b0) } else if age < 0.24 * q.hot { rgb(0xfbb52e) } else { rgb(0xe2571c) } } else if q.hot > 0. { rgb(0x4c4a55) } else { rgb(0xe4e4da) }; p.puff(q.pos, q.r, Color { a: ((1. - age) * 1.4).min(0.92), ..c }, if hot { 1. } else { 0. }, 1.) }
        { let mut gl = unsafe { get_internal_gl() }; gl.flush(); s.draw(gl.quad_context, small.render_pass.raw_miniquad_id(), &common) }
        drop(scene); self.paint.set_uniform("Lamp", [light, if e.nvg { 1. } else { 0. }, 0., 0.]); gl_use_material(&self.paint);
        let warm = sky.light * (1. - sky.light) * 4.; let storm = below * (1. - crate::land::smooth(0.30, 0.55, sky.sight)); let gloom = 1. - 0.32 * below - 0.26 * storm; let mix = |a: f32, b: f32, k: f32| a + (b - a) * k; let dusk = |c: Color| if e.nvg { let l = 0.10 + 0.85 * (c.r * 0.30 + c.g * 0.59 + c.b * 0.11); Color::new(l * 0.35, l, l * 0.42, c.a) } else { let n = 1. - sky.light; Color::new((c.r * mix(0.17, 1., sky.light) * mix(1., 1.16, warm) + 0.012 * n) * gloom, (c.g * mix(0.22, 1., sky.light) * mix(1., 0.90, warm) + 0.02 * n) * gloom, (c.b * mix(0.36, 1., sky.light) * mix(1., 0.78, warm) + 0.055 * n) * gloom, c.a) };
        let haze = if e.nvg { Color::new(0.12, 0.355, 0.15, 1.) } else { let q = |a: f32, b: f32, c: f32| mix(mix(a, b, sky.light), c, warm * 0.55); let (r, g, b) = (q(0.10, 0.71, 0.80), q(0.14, 0.78, 0.60), q(0.24, 0.80, 0.52)); let l = (r + g + b) * 0.33; let k = 1. - 0.34 * storm; Color::new(mix(r, l * 0.74, below) * k, mix(g, l * 0.78, below) * k, mix(b, l * 0.82, below) * k, 1.) };
        p.draw(|c, d| { let c = dusk(c); let k = 1. - (-(d / ((11500. + e.pos.z * 3.) * sky.sight * (1. - inside * 0.96))).powf(1.25)).exp(); Color::new(mix(c.r, haze.r, k), mix(c.g, haze.g, k), mix(c.b, haze.b, k), c.a) });
        if sky.rain > 0. && e.pos.z < sky.base { let j = &f.jets[0]; let mid = e.way(j.vel).filter(|_| j.speed() > 20.).unwrap_or(vec2(320., -400.)); let fast = (j.speed() / 200.).clamp(0.15, 1.); let n = (sky.rain * 200.) as i32;      // streaks out of the point the jet is flying to
            for i in 0..n { let h = |k: f32| ((i as f32 * k + (f.t * 13.).floor() * 0.754) * 1.6180).fract(); let p = vec2(h(1.31) * W, h(2.77) * H); let d = p - mid; let q = p + d * 0.17 * fast * (0.6 + h(0.37)) + vec2(0., 5. * (1. - fast)); draw_line(p.x, p.y, q.x, q.y, 1., Color { a: 0.55, ..dusk(rgb(0xe8eef2)) }) } }
        for b in &f.bullets { if let (Some((a, _)), Some((c, _))) = (e.see(b.pos), e.see(b.pos - b.vel * 0.012)) { draw_line(a.x, a.y, c.x, c.y, 1., rgb(0xffe08a)) } }
        let dot = |p: Vec3, far: f32, k: f32, c: Color| if let Some((s, z)) = e.see(p) { if z < far && (z < 300. || f.land.sees(e.pos, p + Vec3::Z * 4.)) { draw_rectangle(s.x.round(), s.y.round(), k, k, if e.nvg { rgb(0xd6ffd8) } else { c }) } };
        if f.night && b.at.distance(e.pos.truncate()) < 15000. { for i in -22i32..=22 { for x in [-26f32, 26.] { dot(b.world(x, i as f32 * 60.) + Vec3::Z, 14000., 1., if i.abs() == 22 { rgb(0x7dff9a) } else { rgb(0xffd77a) }) } } }
        if b.at.distance(e.pos.truncate()) < 12000. { let me = b.local(e.pos); for y in [-1080f32, 1080.] { for i in 0..4 {                   // glide path lights: two white and two red is right
            let p = b.world(-42. - i as f32 * 9., y) + Vec3::Z; if (me.y - y) * y.signum() < 0. { continue } let up = ((e.pos.z - p.z) / p.truncate().distance(e.pos.truncate()).max(1.)).atan().to_degrees(); let c = if up > 3.5 - i as f32 * 0.33 { rgb(0xfffbe8) } else { rgb(0xff3a28) };
            if let Some((s, z)) = e.see(p) { if z < 11000. && f.land.sees(e.pos, p + Vec3::Z * 4.) { let k = (3. * FOCAL / z).clamp(1., 4.).round(); draw_rectangle(s.x.round() - i as f32 * if z > 2200. { 2. } else { 0. }, s.y.round(), k, k, c) } } } } }
        // the way to go on the ground
        for p in f.taxi().windows(2) { let d = p[1] - p[0]; let n = (d.length() / 3.).ceil().max(1.) as usize; for i in 0..n { let (a, b) = (p[0] + d * (i as f32 / n as f32), p[0] + d * ((i as f32 + 0.62) / n as f32)); let low = |q: Vec3| Vec3::new(q.x, q.y, (f.jets[0].pos.z - crate::sim::WHEELS).min(q.z) + 0.05); if let (Some((s, z)), Some((t, _))) = (e.see(low(a)), e.see(low(b))) { if z < 700. { draw_line(s.x, s.y, t.x, t.y, (0.5 * FOCAL / z).clamp(1., 3.), rgb(0xffd23c)) } } } }
        // the ball on a carrier's port side: keep the amber light level with the green row
        let q = ship.local(e.pos); if q.y < -170. && q.y > -4500. { if let Some((s, z)) = e.see(ship.world(vec2(-46., -40.)) + Vec3::Z * 4.) { if let Some(p) = f.pad().filter(|p| p.deck.is_some()) { let up = p.off(e.pos).2; let k = (1.1 * FOCAL / z).clamp(1., 5.).round(); for i in [-4., -3., -2., 2., 3., 4.] { draw_rectangle(s.x.round() + i * k, s.y.round(), k, k, rgb(0x5dff80)) }
            let y = -(up / 0.35).clamp(-4., 4.).round() * k; if up > -1.6 || f.t % 0.5 < 0.3 { draw_rectangle(s.x.round() - k * 0.5, s.y.round() + y - k * 0.5, k * 2., k * 2., if up < -1. { RED } else { AMBER }) } } } }
        let j = &f.jets[0]; if j.probe_at > 0. && !e.own { if let (Some((a, _)), Some((b, _))) = (e.see(j.pos + j.f * 5.6 + j.r * 1.25 + j.u * 0.4), e.see(j.probe_end())) { let n = (b - a).perp().normalize_or_zero(); let c = dusk(rgb(0x8d8f8c)); draw_triangle(a - n * 13., a + n * 13., b + n * 5., c); draw_triangle(a - n * 13., b + n * 5., b - n * 5., c); draw_circle(b.x, b.y, 6., dusk(rgb(0xc6c4b8))) } }
        gl_use_default_material()
    }
    fn floor(&self, f: &Fight, j: &crate::sim::Jet) -> f32 { if f.decks.iter().any(|d| d.over(j.pos)) { crate::deck::HIGH } else { f.land.height(j.pos.x, j.pos.y) } }
    /// The player's own jet from outside: what hangs under it, its wheels, hook, probe and burner.
    fn outer(&self, f: &Fight, e: &Eye, s: &mut Scene, p: &mut Paint) {
        let j = &f.jets[0]; let floor = self.floor(f, j); let shade = (j.pos.z - floor < 150.).then_some(floor - e.pos.z); jet(s, j, e, shade); stores(s, j, &f.load, e, shade); if j.spool > 0.92 { flames(s, f, j, e) }
        let at = |q: Vec3| j.pos + j.f * q.x + j.r * q.y + j.u * q.z; if let Some((a, b)) = LOOKS[j.make()].hook.filter(|_| j.hook) { p.line(at(a), at(b), 0.12, rgb(0x3a3c42), 1.) } if j.probe_at > 0. && !matches!(j.make(), 11 | 13 | 18 | 21 | 26) { p.line(at(vec3(5.6, 1.1, 0.4)), j.probe_end(), 0.16, rgb(0x8d8f8c), 1.) }
    }

    // ---- symbols on the head-up display, kept inside its glass
    fn line(&self, a: Vec2, b: Vec2) {
        if let Some((a, b)) = clip(a, b, vec2(233., 51.), vec2(407., 206.)) { draw_line(a.x, a.y, b.x, b.y, 1., GREEN) }
    }
    fn ring(&self, c: Vec2, r: f32) { for i in 0..16 { let p = |i: i32| c + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.) * r; self.line(p(i), p(i + 1)) } }
    fn sign(&self, s: &str, p: Vec2) { if p.x > 270. && p.x < 370. && p.y > 74. && p.y < 198. { self.mid(s, p.x, p.y - 3., GREEN) } }
    pub fn hud(&self, f: &Fight, e: &Eye, plain: bool) {
        let j = &f.jets[0]; match j.make() { 3 | 23 => return self.fishbed_sight(f, e), 4 | 5 | 6 | 8 => return self.west_hud(f, e, plain), 16 => return self.early_hud(f, e), 1 | 10..=14 | 17.. => return self.iron_sight(f, e), _ => {} } if j.brake > 0. && !j.ground { self.text("BRAKE", 243., 153., AMBER) } if j.air().red { return self.flanker_hud(f, e, plain) }
        let flat = vec3(j.f.x, j.f.y, 0.).normalize_or_zero(); let side = flat.cross(Vec3::Z); let at = |az: f32, el: f32| { let (a, b) = (az.to_radians(), el.to_radians()); e.way((flat * a.cos() + side * a.sin()) * b.cos() + Vec3::Z * b.sin()) };
        for k in -17i32..=17 { if j.air().easy || plain && k != 0 { continue } let el = k as f32 * 5.; for s in [-1f32, 1.] {
            let Some(p) = at(s * 2.4, el) else { continue }; let w = if k == 0 { 9.5 } else { 5.4 }; let Some(q) = at(s * w, el) else { continue }; if (p - MID).length() > 260. { continue }
            if k < 0 { for i in 0..3 { self.line(p.lerp(q, i as f32 / 3.), p.lerp(q, (i as f32 + 0.55) / 3.)) } } else { self.line(p, q) }
            if k != 0 { if let Some(t) = at(s * w, el - 0.8 * el.signum()) { self.line(q, t) } self.sign(&(k * 5).abs().to_string(), q + (q - p).normalize_or_zero() * 8.) } } }
        if j.speed() > 15. { if let Some(p) = e.way(j.vel) { let p = p.clamp(vec2(243., 60.), vec2(397., 200.)); self.ring(p, 3.); self.line(p - vec2(9., 0.), p - vec2(3., 0.)); self.line(p + vec2(3., 0.), p + vec2(9., 0.)); self.line(p - vec2(0., 7.), p - vec2(0., 3.)) } }
        let head = j.heading();                                            // heading tape along the top
        if !j.air().easy { for i in -4..=4 { let h = (head / 10.).round() + i as f32; let x = 320. + (h * 10. - head) * 2.2; if (x - 320.).abs() < 62. { self.line(vec2(x, 64.), vec2(x, 67.)); if i32::rem_euclid(h as i32, 2) == 0 { self.mid(&format!("{:02}", (h as i32 + 35).rem_euclid(36) + 1), x, 54., GREEN) } } } }
        self.line(vec2(317., 73.), vec2(320., 69.)); self.line(vec2(320., 69.), vec2(323., 73.));
        let home = f.steer().1 - j.pos; let e1 = (home.x.atan2(home.y).to_degrees() - head + 540.).rem_euclid(360.) - 180.; let x = 320. + (e1 * 2.2).clamp(-66., 66.); draw_rectangle((x - 1.).round(), 63., 3., 5., AMBER);
        let boxed = |x: f32, w: f32, s: &str| { draw_rectangle(x, 98., w, 12., Color::new(0.03, 0.12, 0.07, 0.75)); draw_rectangle_lines(x, 98., w, 12., 2., GREEN); self.right(s, x + w - 3., 101., GREEN) };
        boxed(243., 26., &format!("{:.0}", j.ias() * KT)); let feet = (j.pos.z * FT) as i32; boxed(363., 36., &if feet > 999 { format!("{},{:03}", feet / 1000, feet % 1000) } else { feet.to_string() }); self.right(&format!("{:+.0}", (j.vel.z * FT * 0.6).round() * 100.), 398., 89., GREEN);
        if !plain { self.text(&format!("A {:.1}", j.aoa.to_degrees()), 243., 114., GREEN); self.text(&format!("M {:.2}", j.mach()), 243., 124., GREEN); self.text(&format!("G {:.1}", j.g), 243., 134., GREEN); }
        let above = ((j.pos.z - f.land.height(j.pos.x, j.pos.y) - 2.).max(0.) * FT) as i32; if above < 5000 { self.right(&format!("R {above}"), 398., 114., GREEN) }
        if j.gear_at > 0.5 && !j.ground { if let Some(p) = f.pad() { let (out, side, up) = p.off(j.pos); if out > 0. && out < 15000. {      // landing needles around the flight path marker
            let c = e.way(j.vel).unwrap_or(MID).clamp(vec2(263., 90.), vec2(377., 180.)); let (x, y) = (c.x - (side * 9.).clamp(-20., 20.), c.y + (up * 14.).clamp(-20., 20.)); self.line(vec2(x, c.y - 20.), vec2(x, c.y + 20.)); self.line(vec2(c.x - 20., y), vec2(c.x + 20., y)); if j.hook { self.text("HOOK", 243., 186., GREEN) } } } }
        if j.probe { if let Some(k) = f.tankers.iter().find(|k| k.basket.distance(j.pos) < 2000.) { let d = k.basket - j.tip(); let shut = (j.vel - k.vel()).dot(k.f) * KT; self.text(if k.linked { "CONTACT" } else { "BASKET" }, 243., 164., GREEN); self.text(&format!("{:.0} ft", d.length() * FT), 243., 175., GREEN); self.text(&format!("{shut:+.0} kt"), 243., 186., GREEN); if !k.linked { if let Some((p, _)) = e.see(k.basket) { self.ring(p, 9.) } } } }
        self.aim(f, e, true)
    }
    /// Where the cannon hits: the place on the glass and how far away it is.
    fn lead(&self, f: &Fight, e: &Eye) -> Option<(Vec2, f32)> { let j = &f.jets[0];
        let (d, v) = match f.lock { Some(l) if f.mode == Mode::Air && (f.jets[l].pos - j.pos).length() < 2500. => ((f.jets[l].pos - j.pos).length(), f.jets[l].vel), _ => { let mut d = 200.; while d < 2400. && { let p = j.pos + j.f * d; p.z > f.land.height(p.x, p.y) } { d += 40. } (d, Vec3::ZERO) } };
        let t = d / (1040. + j.speed() - v.dot(j.f)); e.see(j.pos + (j.vel - v) * t + j.f * 1040. * t - Vec3::Z * 4.9 * t * t).map(|p| (p.0, d)) }
    /// The marks for the chosen weapon and its target, with or without English words beside them.
    fn aim(&self, f: &Fight, e: &Eye, words: bool) {
        let j = &f.jets[0]; let square = |c: Vec2, n: f32, turned: bool| { let o = if turned { [vec2(0., -n), vec2(n, 0.), vec2(0., n), vec2(-n, 0.)] } else { [vec2(-n, -n), vec2(n, -n), vec2(n, n), vec2(-n, n)] }; for i in 0..4 { self.line(c + o[i], c + o[(i + 1) % 4]) } }; let far = |d: f32| if d < NM { format!("{:.0} ft", d * FT) } else { format!("{:.1} nm", d / NM) };
        let show = |p: Vec3, turned: bool| if let Some((c, _)) = e.see(p) { if c != c.clamp(vec2(241., 78.), vec2(399., 198.)) { let w = (c - MID).normalize_or_zero(); self.line(MID + w * 18., MID + w * 34.) } else { square(c, if turned { 7. } else { 8. }, turned) } };
        if j.ground || j.gear_at > 0.5 || f.mode == Mode::Nav { return } let left = if f.arm == Arm::Gun { j.rounds as u32 } else { j.stores[f.arm as usize] };
        if words { let label = format!("{} {left}", store(f.arm as usize, j.make()).1); self.right(&label, 398., 186., GREEN); if f.safe().is_some() { let w = self.width(&label); self.line(vec2(398. - w, 182.), vec2(398., 196.)); self.line(vec2(398. - w, 196.), vec2(398., 182.)) } }
        let live = words && f.safe().is_none() && f.ready();
        if f.mode == Mode::Air { if let Some(l) = f.lock { let t = &f.jets[l]; if words { let (name, shut, face) = about(f, l); self.right(&format!("{name} {}", far(t.pos.distance(j.pos))), 398., 175., GREEN); self.right(&format!("{shut:+.0} kt {face}"), 398., 164., GREEN); self.right(&format!("{:.0}k ft", t.pos.z * FT / 1000.), 398., 153., GREEN) } show(t.pos, false) } } else if let Some(m) = f.mark { let t = &f.targets[m]; if words { self.right(&far(t.pos.distance(j.pos)), 398., 175., GREEN); self.right(t.kind.name(f.red()), 398., 164., GREEN) } show(t.pos + Vec3::Z * 3., true) }
        match f.arm {
            Arm::Gun => {                                                 // put the circle on the target and fire
                let c = MID; self.line(c - vec2(5., 0.), c + vec2(5., 0.)); self.line(c - vec2(0., 5.), c + vec2(0., 5.));
                if let Some((p, d)) = self.lead(f, e) { self.ring(p, 11.); self.line(p - vec2(1., 0.), p + vec2(1., 0.)); if words && d < 900. { self.sign("IN RANGE", p + vec2(0., 20.)) } }
            }
            Arm::Aim9 => { let c = f.lock.and_then(|l| e.see(f.jets[l].pos)).filter(|p| f.tone >= 0.4 && p.0.x > 246. && p.0.x < 394. && p.0.y > 78. && p.0.y < 194.).map_or(MID, |p| p.0); self.ring(c, 14.); if live { self.mid("SHOOT", 320., 186., GREEN) } }
            Arm::Aim120 => { self.ring(MID, 38.); if live { self.mid("SHOOT", 320., 186., GREEN) } }
            Arm::Rocket | Arm::Mk82 | Arm::Rockeye | Arm::Small | Arm::Heavy | Arm::Torpedo => { let (p, t) = f.impact(); if let (Some((q, _)), Some(v)) = (e.see(p), e.way(j.vel)) { let top = q.y > 200.; let q = if top { v + (q - v) * ((200. - v.y) / (q.y - v.y)).clamp(0., 1.) } else { q }; self.line(v, q); if !top { self.ring(q, 7.); self.line(q - vec2(1., 0.), q + vec2(1., 0.)) } } if words { self.right(&format!("{t:.0} sec"), 398., 153., GREEN) } }
            _ => if live { self.mid(if f.arm.bomb() { "DROP" } else { "SHOOT" }, 320., 186., GREEN) }
        }
    }

    /// Marks round what can be hit on the ground, drawn on the world before the cockpit covers part of it, and once more on the sight glass (`glass`), which would dim them. In air mode only the targets of the task have one.
    pub fn spots(&self, f: &Fight, e: &Eye, plain: bool, glass: bool) {
        let me = &f.jets[0]; if me.dead || me.ground || f.seat.is_some() { return } let ground = f.mode == Mode::Ground; let mut near: Option<(f32, usize, Vec2)> = None;
        for (i, q) in f.targets.iter().enumerate().filter(|(_, q)| q.hp > 0.) {
            let foe = f.foe(q.kind); let d = q.pos.distance(me.pos); let must = q.must && foe; if !must && (plain || !ground) || f.lost() && d > if q.kind.ship() { 7000. } else { 2500. } || d > if q.kind.ship() { 45000. } else if must { 26000. } else if foe { 13000. } else { 6000. } { continue }
            let Some((s, z)) = e.see(q.pos + Vec3::Z * 3.) else { continue }; let (a, b) = if glass { (vec2(242., 60.), vec2(398., 200.)) } else { (Vec2::ZERO, vec2(W, H)) }; if s != s.clamp(a, b) || !f.land.sees(e.pos, q.pos + Vec3::Z * 8.) { continue }
            let (s, c) = (s.round(), if must { AMBER } else if foe { RED } else { rgb(0x7fc4ff) }); let n = (9. * FOCAL / z).clamp(5., 26.).round(); let dark = Color::new(0.05, 0.05, 0.08, 0.75);
            if !foe { for i in -3..=3i32 { let (x, y) = (s.x + i as f32, s.y - n - i.abs() as f32); draw_rectangle(x, y + 1., 1., 1., dark); draw_rectangle(x, y, 1., 1., c) } continue }       // our own: only a small tick above them
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { let p = s + vec2(x, y) * n; let l = (n * 0.5).max(3.).round(); let q = vec2(if x > 0. { p.x - l + 1. } else { p.x }, if y > 0. { p.y - l + 1. } else { p.y }); for (o, c) in [(1., dark), (0., c)] { draw_rectangle(q.x + o, p.y + o, l, 1., c); draw_rectangle(p.x + o, q.y + o, 1., l, c) } }
            let off = s.distance(MID); if near.is_none_or(|b| f.mark != Some(b.1) && (f.mark == Some(i) || off < b.0)) { near = Some((off, i, s + vec2(0., n))) } }
        if let Some((off, i, s)) = near { if off < 170. || f.mark == Some(i) { let q = &f.targets[i]; let mut t = q.kind.name(f.red()).to_string(); if !f.lost() { t += &format!(" {:.1}", q.pos.distance(me.pos) / NM) } let w = self.width(&t); draw_rectangle((s.x - w / 2.).round() - 2., s.y + 2., w + 4., 10., Color::new(0.05, 0.05, 0.08, 0.6)); self.mid(&t, s.x.round(), s.y + 3., if q.must { AMBER } else { RED }) } }
    }
    /// The other pilots of your side: a green arrow over each, with name and miles. Those outside the glass and behind you are on the map.
    pub fn pals(&self, f: &Fight, e: &Eye, glass: bool) {
        for (i, name) in &f.pals { let Some((q, z)) = f.jets.get(*i).and_then(|j| e.see(j.pos)).filter(|q| !f.lost() || q.1 < 3000.) else { continue }; let (x, y) = (q.x.round(), (q.y - 6. - 900. / z.max(60.)).round()); if glass && !Rect::new(244., 58., 152., 142.).contains(vec2(x, y)) { continue }
            let dark = Color::new(0.05, 0.05, 0.08, 0.75); for (c, o) in [(dark, 1.), (GREEN, 0.)] { for k in 0..4 { let w = 7. - k as f32 * 2.; draw_rectangle(x - (w / 2.).floor(), y - 4. + k as f32 + o, w, 1., c) } }
            let s = if z < NM { name.clone() } else { format!("{name} {:.0}", z / NM) }; let w = self.width(&s); draw_rectangle((x - w / 2.).round() - 2., y - 15., w + 4., 10., dark); self.mid(&s, x, y - 14., GREEN) }
    }
    /// The place on the ground under a point of a chart drawn with the same numbers.
    pub fn spot(&self, (x, y, w, h): (f32, f32, f32, f32), mid: Vec2, k: f32, p: Vec2) -> Vec2 { let c = middle(w, h, mid, k) + (p - vec2(x + w / 2., y + h / 2.)) * k / here().cell; (c - N as f32 / 2.) * vec2(1., -1.) * here().cell + crate::land::here().mid }
    /// Where a place falls on a chart.
    pub fn onto(&self, (x, y, w, h): (f32, f32, f32, f32), mid: Vec2, k: f32, p: Vec2) -> Vec2 { ((p - crate::land::here().mid) * vec2(1., -1.) / here().cell + N as f32 / 2. - middle(w, h, mid, k)) * here().cell / k + vec2(x + w / 2., y + h / 2.) }
    /// The chart around `mid`, `k` metres to the pixel, with everyone on it who is known about.
    pub fn chart(&self, f: &Fight, (x, y, w, h): (f32, f32, f32, f32), mid: Vec2, k: f32, names: bool) {
        let at = |p: Vec2| (p - crate::land::here().mid) * vec2(1., -1.) / here().cell + N as f32 / 2.; let c = middle(w, h, mid, k); let (sw, sh) = (w * k / here().cell, h * k / here().cell); let fine = self.chart.width() / N as f32;
        draw_texture_ex(&self.chart, x, y, WHITE, DrawTextureParams { source: Some(Rect::new((c.x - sw / 2.) * fine, (c.y - sh / 2.) * fine, sw * fine, sh * fine)), dest_size: Some(vec2(w, h)), ..Default::default() });
        let on = |p: Vec2| { let q = (at(p) - c) * here().cell / k + vec2(x + w / 2., y + h / 2.); (q.x > x + 2. && q.x < x + w - 3. && q.y > y + 2. && q.y < y + h - 3.).then_some(q.round()) };
        if names { let step = if k > 900. { 10 } else { 5 }; let half = vec2(1., 1.) * 512. * here().cell; let [a, b] = [here().mid - half, here().mid + half].map(|p| p / vec2(here().scale.0, here().scale.1) + vec2(here().zero.0, here().zero.1)); let tens = |a: f32, b: f32| (a.ceil() as i32 * 10..b.floor() as i32 * 10 + 1).step_by(step);
            for t in tens(a.x, b.x) { let u = (at(here().at(t as f32 / 10., here().zero.1)).x - c.x) * here().cell / k + x + w / 2.; if u > x + 2. && u < x + w - 12. { draw_rectangle(u.round(), y, 1., h, Color::new(0.9, 0.95, 1., 0.13)); self.text(&format!("{}", t as f32 / 10.), u + 2., y + h - 10., Color::new(0.75, 0.83, 0.86, 0.8)) } }
            for t in tens(a.y, b.y) { let v = (at(here().at(here().zero.0, t as f32 / 10.)).y - c.y) * here().cell / k + y + h / 2.; if v > y + 2. && v < y + h - 12. { draw_rectangle(x, v.round(), w, 1., Color::new(0.9, 0.95, 1., 0.13)); self.text(&format!("{}", t as f32 / 10.), x + 2., v + 2., Color::new(0.75, 0.83, 0.86, 0.8)) } }
        }
        let mut taken: Vec<Rect> = vec![]; let mut tag = |s: &str, p: Vec2, c: Color| { if !names { return } let l = self.width(s); let u = if p.x + 6. + l > x + w - 2. { p.x - 6. - l } else { p.x + 6. }; let q = Rect::new(u, (p.y - 4.).clamp(y + 1., y + h - 10.), l, 8.); if taken.iter().all(|t| !t.overlaps(&q)) { self.text(s, q.x, q.y, c); taken.push(q) } };      // a name that would cover another is left out
        let red = f.red(); let lost = f.lost(); let decks = || f.decks.iter().filter(|d| !lost || d.red == red); for d in decks() { if let Some(p) = on(d.pos.truncate()) { tag(d.name.split_once(' ').unwrap().1, p + vec2(0., 6.), if d.red { RED } else { GREEN }) } }
        for b in here().bases { let a = b.heading.to_radians(); let v = vec2(a.sin(), -a.cos()) * (1400. / k).max(3.); if let Some(p) = on(b.at) { let col = if b.ours != red { PALE } else { RED }; draw_line(p.x - v.x, p.y - v.y, p.x + v.x, p.y + v.y, 1., col); tag(b.name, p, col) } }
        for d in decks() { if let Some(p) = on(d.pos.truncate()) { draw_rectangle(p.x - 1., p.y - 2., 3., 5., if d.red { RED } else { GREEN }) } } for t in f.tankers.iter().filter(|_| !red) { if let Some(p) = on(t.pos.truncate()) { draw_circle_lines(p.x, p.y, 2., 1., GREEN); tag(t.name, p, GREEN) } }
        for q in f.targets.iter().filter(|q| q.hp > 0. && f.charted(q)) { if let Some(p) = on(q.pos.truncate()) { let c = if !f.foe(q.kind) { rgb(0x7fc4ff) } else if q.must || f.mission == Mission::Demo { AMBER } else { RED }; if f.foe(q.kind) { draw_rectangle(p.x - 2., p.y - 2., 5., 5., rgb(0x14161d)); draw_rectangle(p.x - 1., p.y - 1., 3., 3., c) } else { draw_rectangle(p.x - 1., p.y - 1., 2., 2., c) } } } for (i, c) in f.enemies().filter(|i| f.known(*i)).map(|i| (i, RED)).chain(f.friends().map(|i| (i, rgb(0x7fc4ff)))).filter(|_| !lost) { if let Some(p) = on(f.jets[i].pos.truncate()) { draw_rectangle(p.x - 1., p.y - 1., 3., 3., c) } }
        for (i, name) in f.pals.iter().filter(|_| !lost) { if let Some(p) = f.jets.get(*i).and_then(|j| on(j.pos.truncate())) { draw_rectangle(p.x - 2., p.y - 2., 5., 5., rgb(0x14161d)); draw_rectangle(p.x - 1., p.y - 1., 3., 3., GREEN); if names { self.mid(name, p.x, p.y + 4., GREEN) } } }
        // the route: a line from point to point, the leg being flown brighter, and a mark on the border for points beyond it
        let place = |p: Vec3| (at(p.truncate()) - c) * here().cell / k + vec2(x + w / 2., y + h / 2.); let (lo, hi) = (vec2(x + 2., y + 2.), vec2(x + w - 3., y + h - 3.)); let (steer, mut from) = (f.steer(), place(f.believed().extend(0.))); let route = if f.room { vec![] } else { f.route() };
        for (i, (name, p)) in route.iter().enumerate() { let to = place(*p); let live = *name == steer.0; if let Some((a, b)) = clip(from, to, lo, hi) { let c = if live { AMBER } else { Color { a: 0.55, ..PALE } }; if live || i == 0 { draw_line(a.x, a.y, b.x, b.y, 1., c) } else { let n = (a.distance(b) / 6.).ceil().max(1.); for q in 0..n as i32 { let (a, b) = (a.lerp(b, q as f32 / n), a.lerp(b, (q as f32 + 0.55) / n)); draw_line(a.x, a.y, b.x, b.y, 1., c) } } } from = to }
        if let Some((a, b)) = clip(place(f.believed().extend(0.)), place(steer.1), lo, hi).filter(|_| !f.room) { draw_line(a.x, a.y, b.x, b.y, 1., AMBER) }
        for (i, (name, p)) in route.iter().enumerate() { let q = place(*p); let inside = q == q.clamp(lo, hi); let q = q.clamp(lo + 4., hi - 4.).round(); let c = if *name == steer.0 { AMBER } else { PALE }; draw_poly(q.x, q.y, 4, 4.5, 0., rgb(0x14161d)); draw_poly_lines(q.x, q.y, 4, 4.5, 0., 1., c); if inside || names { self.mid(&(i + 1).to_string(), q.x + 1., q.y - 3., c) } if inside { tag(name, q + vec2(1., -5.), c) } }
        if k < 1300. { for t in here().cities { if here().bases.iter().any(|b| b.name == t.name) { continue } if let Some(p) = on(t.at) { tag(t.name, p, rgb(0xf0c890)) } } }
        if lost {        // the pencil line: a dot for every two minutes flown, a cross where the pilot thinks they are now and a ring for how wrong that may be
            let ink = if names { AMBER } else { rgb(0x2a1c14) }; let mut from = place(f.base_line().extend(0.)); for (i, q) in f.nav.trail.iter().chain([&f.nav.at]).enumerate() { let to = place(q.extend(0.)); if let Some((a, b)) = clip(from, to, lo, hi) { let n = (a.distance(b) / 4.).ceil().max(1.); for q in 0..n as i32 { let p = a.lerp(b, q as f32 / n).round(); draw_rectangle(p.x, p.y, 1., 1., ink) } } if i < f.nav.trail.len() && to == to.clamp(lo, hi) { let p = to.round(); draw_rectangle(p.x - 1., p.y - 1., 3., 3., ink) } from = to }
            let c = place(f.nav.at.extend(0.)); let r = f.nav.off / k; if r > 3. { let n = (r * 1.6).clamp(16., 90.) as i32; for i in 0..n { let p = c + Vec2::from_angle(i as f32 * std::f32::consts::TAU / n as f32) * r; if p == p.clamp(lo, hi) { draw_rectangle(p.x.round(), p.y.round(), 1., 1., Color { a: 0.7, ..ink }) } } }
            if c == c.clamp(lo + 3., hi - 3.) { let c = c.round(); draw_rectangle(c.x - 3., c.y, 7., 1., ink); draw_rectangle(c.x, c.y - 3., 1., 7., ink) } return }
        let j = &f.jets[0]; if let Some(p) = on(j.pos.truncate()) { let a = vec2(j.f.x, -j.f.y).normalize_or_zero(); let s = a.perp(); draw_triangle(p + a * 5., p - a * 3. + s * 3., p - a * 3. - s * 3., GREEN) }
    }

    /// Standby ball, true to the world outside.
    fn ball(&self, j: &crate::sim::Jet, c: Vec2, r: f32, l: f32) {
        let (cx, cy) = (c.x, c.y); let shade = |c: Color| Color::new(c.r * l, c.g * l, c.b * l, 1.); draw_poly(cx, cy, 40, r, 0., shade(rgb(0x4d7cad))); let down = |p: Vec2| p.x * -j.r.z + p.y * j.u.z - j.f.z.asin().to_degrees() * r * 0.043;
        let rim: Vec<Vec2> = (0..40).map(|i| Vec2::from_angle(i as f32 * 0.15708) * r).collect(); let mut low = vec![]; for i in 0..40 { let (a, b) = (rim[i], rim[(i + 1) % 40]); let (p, q) = (down(a), down(b)); if p >= 0. { low.push(a) } if (p >= 0.) != (q >= 0.) { low.push(a.lerp(b, p / (p - q))); } }
        for i in 2..low.len() { draw_triangle(c + low[0], c + low[i - 1], c + low[i], shade(rgb(0x6e3424))) } let n = vec2(-j.r.z, j.u.z); let k = n.length_squared().max(0.05); let along = vec2(-n.y, n.x) / k.sqrt(); for i in -2i32..=2 { let m = -n / k * (down(Vec2::ZERO) - i as f32 * r * 0.43); let w = if i == 0 { (r * r - m.length_squared()).max(0.).sqrt() } else { r / 4. }; if m.length() < r * 0.79 || i == 0 && m.length() < r { let (a, b) = (c + m - along * w, c + m + along * w); draw_line(a.x, a.y, b.x, b.y, 0.6, shade(PALE)) } }
        draw_line(cx - r * 0.57, cy, cx - 3., cy, 1., AMBER); draw_line(cx + 3., cy, cx + r * 0.57, cy, 1., AMBER);
    }
    /// A red arrow round the middle of the view, towards a missile that is coming. It blinks when there is little time.
    pub fn arrow(&self, eye: &Eye, p: Vec3, secs: f32) {
        if secs < 3. && get_time() * 6. % 2. < 0.8 { return } let d = p - eye.pos; let v = vec2(d.dot(eye.r), -d.dot(eye.u)).normalize_or(Vec2::Y); let (c, s) = (MID + v * 92., v.perp());
        draw_triangle(c + v * 10., c - v * 3. + s * 8., c - v * 3. - s * 8., rgb(0x14161d)); draw_triangle(c + v * 8., c - v * 2. + s * 6., c - v * 2. - s * 6., RED)
    }
    /// Threat scope: the inner ring is shooting.
    fn scope_of_threats(&self, f: &Fight, c: Vec2, flip: bool, k: f32) {
        let (cx, cy) = (c.x, c.y); draw_circle_lines(cx, cy, 5. * k, 1., DIM); draw_circle_lines(cx, cy, 10. * k, 1., DIM); draw_line(cx - 2., cy, cx + 2., cy, 1., GREEN); draw_line(cx, cy - 2., cx, cy + 2., 1., GREEN);   // threat scope: inner ring is shooting
        for (a, s, how, _) in f.threats() { if how == 2 && flip { continue } let q = vec2(cx, cy) + vec2(a.sin(), -a.cos()) * [12., 8., 4.][how as usize] * k; self.small(s, q.x, q.y - 2.7, [GREEN, AMBER, RED][how as usize]) }
    }
    /// The picture of one cockpit. Each takes 29 MB when open, so only the last two are kept.
    pub fn cabin(&self, make: usize) -> Texture2D {
        const PITS: [&[u8]; 37] = [include_bytes!("../assets/cockpit.png"), include_bytes!("../assets/cab_f104g.png"), include_bytes!("../assets/cab_j11.png"), include_bytes!("../assets/cab_mig21.png"), include_bytes!("../assets/cab_f16.png"), include_bytes!("../assets/cab_f14.png"), include_bytes!("../assets/cab_f15.png"), include_bytes!("../assets/cab_mig29.png"), include_bytes!("../assets/cab_jf17.png"), include_bytes!("../assets/cab_su33.png"), include_bytes!("../assets/cab_f4.png"), include_bytes!("../assets/cab_a4.png"), include_bytes!("../assets/cab_mig19.png"), include_bytes!("../assets/cab_a6.png"), include_bytes!("../assets/cab_mig23.png"), include_bytes!("../assets/cab_mig31.png"), include_bytes!("../assets/cab_a7.png"), include_bytes!("../assets/cab_f105.png"), include_bytes!("../assets/cab_f100.png"), include_bytes!("../assets/cab_a1.png"), include_bytes!("../assets/cab_f4c.png"), include_bytes!("../assets/cab_a6a.png"), include_bytes!("../assets/cab_mig21pf.png"), include_bytes!("../assets/cab_mig21mf.png"), include_bytes!("../assets/cab_mig19s.png"), include_bytes!("../assets/cab_mig17.png"), include_bytes!("../assets/cab_f104c.png"), include_bytes!("../assets/cab_f4u.png"), include_bytes!("../assets/cab_f6f.png"), include_bytes!("../assets/cab_f4f.png"), include_bytes!("../assets/cab_sbd.png"), include_bytes!("../assets/cab_sb2c.png"), include_bytes!("../assets/cab_tbf.png"), include_bytes!("../assets/cab_p38.png"), include_bytes!("../assets/cab_zero.png"), include_bytes!("../assets/cab_d3a.png"), include_bytes!("../assets/cab_b5n.png")];
        let mut all = self.pits.borrow_mut(); if let Some(p) = all.iter().find(|p| p.0 == make) { return p.1.clone() } if all.len() > 1 { all.remove(0); } let t = Texture2D::from_file_with_format(PITS[make], Some(ImageFormat::Png)); t.set_filter(FilterMode::Linear); all.push((make, t.clone())); t
    }
    /// The still picture of the cockpit, in the light there is. Gives how bright that was.
    fn glow(&self, f: &Fight, panel: &Panel) -> f32 { let l = f.sky.light * (1. - 0.12 * f.sky.cover()); l + (1. - l) * if panel.lamp { 0.78 } else { 0.42 } }
    fn pit(&self, f: &Fight, panel: &Panel) -> f32 { let j = &f.jets[0]; let l = self.glow(f, panel); draw_texture_ex(&self.cabin(j.make()), -240., -100., Color::new(l, l, l, 1.), DrawTextureParams { dest_size: Some(vec2(1120., 720.)), ..Default::default() }); l }
    /// The compass card turns; the broad hand points where you should go.
    fn rose(&self, f: &Fight, c: Vec2, k: f32, way: bool) { let j = &f.jets[0];
        let to = f.steer().1 - j.pos; for i in 0..36 { let a = (i as f32 * 10. - j.heading()).to_radians(); let d = vec2(a.sin(), -a.cos()); let (p, q) = (c + d * 18.2 * k, c + d * k * if i % 3 == 0 { 15.6 } else { 16.8 }); draw_line(p.x, p.y, q.x, q.y, 0.45, PALE); if i % 9 == 0 { self.small(["N", "E", "S", "W"][i / 9], c.x + d.x * 12.4 * k, c.y + d.y * 12.4 * k - 2.3, PALE) } }
        let a = to.x.atan2(to.y) - j.heading().to_radians(); let d = vec2(a.sin(), -a.cos()); let n = vec2(d.y, -d.x); if way { draw_line(c.x - d.x * 9. * k, c.y - d.y * 9. * k, c.x + d.x * 9. * k, c.y + d.y * 9. * k, 1., AMBER); draw_triangle(c + d * 15. * k, c + d * 8. * k + n * 3., c + d * 8. * k - n * 3., AMBER) } for (u, v, x, y) in [(0., -4., 0., 4.), (-4., 0., 4., 0.), (-2., 3.4, 2., 3.4)] { draw_line(c.x + u, c.y + v, c.x + x, c.y + y, 0.8, PALE) }
    }
    /// A round radar that only sees aircraft: contacts as blobs on a fan, the locked one boxed.
    fn tube(&self, f: &Fight, panel: &Panel, at: Vec2, k: f32, (grid, glow): (Color, Color)) { let j = &f.jets[0];
        let reach = panel.range.min(j.air().radar as u32) as f32 * NM; let edge = |b: f32, r: f32| at + vec2(b * 0.41 * (0.35 + 0.65 * r), -r * 46.) * k; for s in [-58., 58.] { let (p, q) = (edge(s, 0.), edge(s, 1.)); draw_line(p.x, p.y, q.x, q.y, 0.6, grid) } for r in [0.5, 1.] { let (p, q) = (edge(-58., r), edge(58., r)); draw_line(p.x, p.y, q.x, q.y, 0.6, grid) } let s = (f.t * 1.6).sin() * 56.; let (p, q) = (edge(s, 0.), edge(s, 1.)); draw_line(p.x, p.y, q.x, q.y, 0.8, Color { a: 0.55, ..glow });
        for i in f.friends().filter(|i| f.on_radar(*i)) { if let Some(p) = scope(f, reach, f.jets[i].pos) { draw_circle_lines(p.x, p.y, 2., 0.8, rgb(0xb8ecff)) } }
        for i in f.enemies().filter(|i| f.on_radar(*i)) { if let Some(p) = scope(f, reach, f.jets[i].pos) { draw_rectangle(p.x - 1.3, p.y - 1.3, 2.6, 2.6, glow); if f.lock == Some(i) { draw_rectangle_lines(p.x - 3.6, p.y - 3.6, 7.2, 7.2, 1.4, WHITE) } } }
    }
    fn wheels(&self, j: &crate::sim::Jet) { if j.make() != 0 && j.make() != 2 {
        let g = if j.gear_at > 0.95 { rgb(0x5be06a) } else if j.gear_at < 0.05 { rgb(0x23262c) } else { RED }; for (a, b) in [(113., 337.), (107., 344.), (119., 344.)] { draw_circle(a, b, 2.6, rgb(0x14161d)); draw_circle(a, b, 1.9, g) } let k = if j.gear { 328. } else { 307. }; draw_rectangle(112.6, 306., 1.8, 24., rgb(0x6a6e74)); draw_circle(113.5, k, 4., rgb(0x8f8f8b)); draw_circle(113., k - 0.6, 3., PALE);
        } else {
        let g = if j.gear_at > 0.95 { rgb(0x5be06a) } else if j.gear_at < 0.05 { rgb(0x23262c) } else { RED }; for (a, b) in [(118., 336.), (112., 344.), (124., 344.)] { draw_rectangle(a, b, 5., 5., BLACK); draw_rectangle(a + 1., b + 1., 3., 3., g) } let k = if j.gear { 326. } else { 306. }; draw_rectangle(119., 306., 3., 24., rgb(0x14161d)); draw_rectangle(116., k - 3., 9., 7., PALE); draw_rectangle(116., k + 2., 9., 2., rgb(0x8f8f8b));
        } }
    /// The left display of the Hornet and the screen of the J-11: what to do next, radar or radar warning.
    fn display(&self, f: &Fight, steps: usize, panel: &Panel, x: f32, y: f32) { let j = &f.jets[0]; let flip = f.t % 0.6 < 0.3;
        if panel.page == 2 {                                             // radar warning: who is looking at you, from where
            let c = vec2(x + 38., y + 36.); self.text("RWR", x + 2., y + 1., GREEN); for r in [10., 19., 28.] { draw_circle_lines(c.x, c.y, r, 1., DIM) } draw_line(c.x, c.y - 3., c.x, c.y + 3., 1., GREEN); draw_line(c.x - 3., c.y, c.x + 3., c.y, 1., GREEN);
            let mut seen: Vec<(Vec2, &str)> = vec![]; let mut all = f.threats(); all.sort_by_key(|t| std::cmp::Reverse(t.2)); for (a, s, how, d) in all { let q = c + vec2(a.sin(), -a.cos()) * (d / 40000. * 28.).clamp(6., 28.); if seen.iter().any(|o| o.1 == s && o.0.distance(q) < 9.) { continue } seen.push((q, s)); if how == 2 && flip { continue } let k = [GREEN, AMBER, RED][how as usize]; self.mid(s, q.x, q.y - 3., k); if how > 0 { draw_rectangle_lines((q.x - 7.).round(), (q.y - 5.).round(), 14., 11., 2., k) } }
            let shot = f.threats().iter().any(|t| t.2 == 2); if shot && !flip { self.right("MISSILE", x + 74., y + 1., RED) } self.text(&format!("C{}", j.chaff), x + 2., y + 64., if j.chaff < 8 { RED } else { GREEN }); self.mid(if j.jam { "JAM" } else { "jam off" }, x + 38., y + 64., if j.jam { AMBER } else { DIM }); self.right(&format!("F{}", j.flares), x + 74., y + 64., if j.flares < 8 { RED } else { GREEN });
        } else if panel.page == 1 { self.raw(f, panel, x, y, true);
        } else if f.mission != Mission::Demo {
            let (won, all) = f.goal(); self.mid(f.orders.first().map_or_else(|| crate::sim::brief_for(f.mission, f.red()).map_or("", |b| b.name), |o| o.task.duty.name()), x + 38., y + 2., GREEN); let on = |b: bool, s: &str, t: &str| if b { t.to_string() } else { s.to_string() };
            let rows = [(if all > 0 { format!("Done {won} of {all}") } else if f.mission == Mission::Boat { "Fly and trap".into() } else { "No orders".into() }, all > 0 && won == all), (format!("Wheels {}", on(j.gear, "up", "down")), j.gear), (format!("Hook {}", on(j.hook, "up", "down")), j.hook), (format!("Probe {}", on(j.probe, "in", "out")), j.probe), (format!("Decoys {}, {}", j.chaff, j.flares), j.flares.min(j.chaff) < 8), (format!("Damage {:.0}%", 100. - j.hp.max(0.)), j.hp < 100.)];
            for (i, (s, c)) in rows.iter().enumerate().filter(|(i, _)| j.naval() || !matches!(i, 2 | 3)).map(|(_, q)| q).enumerate() { self.text(s, x + 4., y + 13. + i as f32 * 10., if *c { AMBER } else { GREEN }) }
        } else { let pull = format!("Pull at {}", f.jets[0].air().go); self.mid("CHECKLIST", x + 38., y + 2., GREEN); for (i, s) in ["Full power", pull.as_str(), "Gear up", "Try weapons", "Gear down", "Land, stop"].iter().enumerate() { let c = if i < steps { DIM } else if i == steps { AMBER } else { GREEN }; let q = y + 13. + i as f32 * 10.; draw_rectangle_lines(x + 3., q, 7., 7., 2., c); if i < steps { draw_rectangle(x + 5., q + 2., 3., 3., c) } self.text(s, x + 14., q, c) } }
    }
    /// What the beam of the radar paints on a square screen; `words` adds the figures that the aircraft of the eighties and later write round it.
    fn raw(&self, f: &Fight, panel: &Panel, x: f32, y: f32, words: bool) { let j = &f.jets[0]; let text = |s: &str, x: f32, y: f32, c: Color| if words { self.text(s, x, y, c) }; let right = |s: &str, x: f32, y: f32, c: Color| if words { self.right(s, x, y, c) }; let mid = |s: &str, x: f32, y: f32, c: Color| if words { self.mid(s, x, y, c) };
            let reach = panel.range as f32 * NM; let ground = f.mode == Mode::Ground; text(if ground { "GROUND" } else { "AIR" }, x + 2., y + 2., GREEN); right(&format!("{} nm", panel.range), x + 74., y + 2., AMBER);
            let at = |p: Vec3| scope(f, reach, p);
            if ground {                                                  // echoes: slopes facing you and towns are bright, water and hidden ground dark
                for i in 0..36 { let a = (j.heading() + (i as f32 - 17.5) * 3.3).to_radians(); let (mut line, mut was) = (f32::MIN, f.land.height(j.pos.x, j.pos.y)); for k in 1..30 { let r = k as f32 / 29. * reach; let (u, v) = (j.pos.x + a.sin() * r, j.pos.y + a.cos() * r); let h = f.land.height(u, v); let up = (h - j.pos.z) / r; let seen = up >= line; line = line.max(up); let rise = (h - was) / reach * 900.; was = h;
                    let e = if !seen || h <= 0. { 0. } else if f.land.town(u, v) > 0.5 { 0.85 } else { (0.26 + rise * 0.05).clamp(0.14, 0.7) }; if e > 0. { draw_rectangle(x + 2. + i as f32 * 2., y + 72. - k as f32 * 2., 2., 2., Color::new(0.35 * e, e, 0.42 * e, 1.)) } } }
                for q in f.targets.iter().filter(|q| q.hp > 0. && f.land.sees(j.pos, q.pos + Vec3::Z * 8.)) { if let Some(p) = at(q.pos) { draw_rectangle(p.x - 1., p.y - 1., 3., 3., if !f.foe(q.kind) { rgb(0x7fc4ff) } else if q.kind.ship() { PALE } else if q.must { AMBER } else { RED }) } }
                if let Some((m, p)) = f.mark.and_then(|m| Some((m, at(f.targets[m].pos)?))) { draw_rectangle_lines(p.x - 4., p.y - 4., 9., 9., 2., RED); text(f.targets[m].kind.name(f.red()), x + 3., y + 13., AMBER); right(&format!("{:.1}", f.targets[m].pos.distance(j.pos) / NM), x + 73., y + 13., AMBER) }
            } else {
                for k in 1..4 { draw_line(x + 2., y + 72. - k as f32 * 14.5, x + 74., y + 72. - k as f32 * 14.5, 1., Color { a: 0.35, ..DIM }) }
                for i in f.friends().filter(|i| f.on_radar(*i)) { if let Some(p) = at(f.jets[i].pos) { draw_circle_lines(p.x, p.y, 2., 1., rgb(0x7fc4ff)) } }      // our own answer the radar and show as rings
                for i in f.enemies().filter(|i| f.on_radar(*i)) { if let Some(p) = at(f.jets[i].pos) { let t = &f.jets[i]; let a = t.f.x.atan2(t.f.y) - j.f.x.atan2(j.f.y); draw_rectangle(p.x - 1., p.y - 1., 3., 3., GREEN); draw_line(p.x + 0.5, p.y + 0.5, p.x + 0.5 + a.sin() * 6., p.y + 0.5 - a.cos() * 6., 1., GREEN);      // the tail shows which way it is heading
                    if f.lock == Some(i) { draw_rectangle_lines(p.x - 4., p.y - 4., 9., 9., 2., AMBER) } } }
                if let Some(l) = f.lock { let t = &f.jets[l]; let (name, shut, face) = about(f, l); text(&format!("{name} {:.1}", t.pos.distance(j.pos) / NM), x + 3., y + 13., AMBER); right(&format!("{:.0}k ft", t.pos.z * FT / 1000.), x + 73., y + 13., AMBER); text(face, x + 3., y + 63., AMBER); right(&format!("{shut:+.0} kt"), x + 73., y + 63., AMBER) } else { mid("no lock", x + 38., y + 13., DIM) }
            }
            let s = (f.t * 0.7).fract() * 2. - 1.; let s = x + 38. + (s.abs() * 2. - 1.) * 35.; draw_line(s, y + 14., s, y + 73., 1., Color { a: 0.45, ..GREEN }); draw_rectangle_lines(x + 1., y + 12., 74., 62., 2., DIM);
    }
    fn approach(&self, j: &crate::sim::Jet, p: crate::sim::Pad, x: f32, y: f32) {
            let (out, across, up) = p.off(j.pos); let on = if p.deck.is_some() { 0.45 } else { 0.7 };
            self.text(if p.deck.is_some() { "CARRIER" } else { "APPROACH" }, x + 2., y + 2., GREEN); let c = vec2(x + 38., y + 40.);
            for i in -2..=2 { let o = i as f32 * 12.; draw_rectangle(c.x + o - 1., c.y - 1., 2., 2., DIM); draw_rectangle(c.x - 1., c.y + o - 1., 2., 2., DIM) } let u = (c.x - (across * 9.).clamp(-26., 26.)).round(); let w = (c.y + (up * 18.).clamp(-26., 26.)).round();
            draw_line(u, c.y - 24., u, c.y + 24., 1., GREEN); draw_line(c.x - 26., w, c.x + 26., w, 1., GREEN); self.text(if out > 15000. { "Too far" } else if out < 0. { "Passed" } else if up > on { "Too high" } else if up < -on { "Too low" } else { "On path" }, x + 2., y + 64., if up < -on { RED } else { AMBER }); self.right(&format!("{:.1}", out.max(0.) / NM), x + 74., y + 64., GREEN);
    }
    pub fn cockpit(&self, f: &Fight, steps: usize, panel: &Panel) {
        match f.jets[0].make() { 0 => {} _ => return self.cab_panel(f, steps, panel) }
        let j = &f.jets[0]; let l = self.pit(f, panel);
        let flip = f.t % 0.6 < 0.3; let lit = |x: f32, y: f32, w: f32, s: &str, c: Color, on: bool| { if on { draw_rectangle(x + 1., y + 1., w - 2., 10., Color { a: 0.28, ..c }) } self.mid(s, x + w / 2., y + 2., if on { c } else { DIM }) };
        lit(259., 286., 29., if f.master { "ARM" } else { "SAFE" }, if f.master { RED } else { GREEN }, true); lit(290., 286., 29., "A/A", GREEN, f.mode == Mode::Air); lit(321., 286., 29., "A/G", GREEN, f.mode == Mode::Ground); lit(352., 286., 29., "NEXT", GREEN, false);
        let cat = j.cat.is_some(); for (i, (s, on)) in [("SPD", f.hold.speed.is_some()), ("ALT", f.hold.height.is_some()), ("HDG", f.hold.heading.is_some()), ("HOOK", j.hook), ("PRB", j.probe), ("MAP", false), ("HUD", panel.plain), ("LAMP", panel.lamp), ("CAT", cat), (WARP[panel.warp as usize - 1], panel.warp > 1)].iter().enumerate().filter(|(i, _)| j.naval() || !matches!(i, 3 | 4 | 8)) { let (a, b) = (if i < 5 { 267. } else { 347. }, 232. + (i % 5) as f32 * 10.); if *on { draw_rectangle(a + 1., b + 1., 24., 7., Color { a: 0.3, ..AMBER }) } self.mid(s, a + 13., b + 1., if *on { AMBER } else { GREEN }) }
        for (i, (s, on)) in [("CHF", false), ("FLR", false), ("JAM", j.jam), ("NVG", panel.nvg), ("TG-", false), ("TG+", false), ("PG", panel.page > 0), ("RNG", false), ("EXT", false), ("MAN", false)].iter().enumerate() { let (a, b) = (295. + (i % 2) as f32 * 25., 232. + (i / 2) as f32 * 10.); if *on { draw_rectangle(a, b, 24., 9., Color { a: 0.3, ..AMBER }) } self.mid(s, a + 12., b + 1., if *on { AMBER } else { GREEN }) }
        self.mid(&j.flares.to_string(), 100., 296., if j.flares < 8 { RED } else { AMBER });
        self.display(f, steps, panel, 168., 234.);
        let (x, y) = (396., 234.);                                                       // right display: weapons, or the approach once the wheels are down
        if let Some(p) = f.pad().filter(|_| j.gear && !j.ground) {
            self.approach(j, p, x, y);
        } else {
            self.text("STORES", x + 2., y + 1., GREEN); self.right(if f.master { "ARM" } else { "SAFE" }, x + 74., y + 1., if f.master { RED } else { GREEN });
            for (row, i) in f.shelf().into_iter().enumerate() { let s = &STORES[i]; let n = if i == 0 { j.rounds as u32 } else { j.stores[i] }; let q = y + 9. + row as f32 * 8.; let sel = f.arm == s.arm; if sel { draw_rectangle(x, q, 48., 8., Color { a: 0.28, ..AMBER }) } let c = if sel { AMBER } else if n == 0 { DIM } else { GREEN }; self.text(store(i, j.make()).1, x + 2., q, c); self.right(&n.to_string(), x + 47., q, c) }
            let note = match f.arm { Arm::Gun => if f.slow_gun { "LOW" } else { "HIGH" }.to_string(), Arm::Rocket => if f.one_rocket { "ONE" } else { "MULTI" }.to_string(), Arm::Mk82 | Arm::Rockeye | Arm::Small | Arm::Heavy => format!("x{}", f.salvo), _ => String::new() }; if !note.is_empty() { draw_rectangle_lines(x + 50., y + 57., 26., 11., 2., DIM); self.mid(&note, x + 63., y + 59., AMBER) } if f.arm != Arm::Gun && f.safe().is_none() { self.mid("RDY", x + 63., y + 13., if f.ready() { GREEN } else { DIM }) }
        }
        let (name, to) = f.steer(); let to = (to - j.pos).truncate(); let b = to.x.atan2(to.y).to_degrees().rem_euclid(360.); let b = (b.round() as i32 + 359) % 360 + 1; self.mid(&format!("{name} {b:03}  {:.1} nm", to.length() / NM), 320., 220., GREEN);   // up-front control
        self.chart(f, (277., 304., 86., 56.), j.pos.truncate(), ZOOMS[panel.zoom], false);
        // engine and fuel
        let rpm = 62. + 40. * j.spool.min(1.); for (i, (a, s)) in [("RPM", format!("{rpm:.0}")), ("FUEL", format!("{:.0}", j.fuel * 2.2046)), ("FLAP", if j.gear_at > 0.5 { "HALF".into() } else { "UP".to_string() })].iter().enumerate() { let q = 325. + i as f32 * 10.; self.text(a, 165., q, DIM); self.right(s, 216., q, if i == 1 && j.fuel < j.full() * 0.16 { RED } else { GREEN }) }
        draw_rectangle(222., 352. - 27. * j.power, 2., 27. * j.power, if j.power > 0.9 { AMBER } else { GREEN });
        // wheels handle and lamps at the left knee
        self.wheels(j);
        // standby ball, true to the world outside
        self.ball(j, vec2(408., 339.), 14., l); self.scope_of_threats(f, vec2(443., 339.), flip, 1.);
        for (x, y, t) in [(471., 330., -135. + (j.ias() * KT / 850.).min(1.) * 270.), (471., 350., (j.pos.z * FT / 1000.).fract() * 360.), (493., 340., (j.vel.z / 160.).clamp(-0.5, 0.5) * 270.)] { let t = t.to_radians(); draw_line(x - t.sin() * 1.5, y + t.cos() * 1.5, x + t.sin() * 6.4, y - t.cos() * 6.4, 0.9, PALE); draw_circle(x, y, 1.2, rgb(0x56595d)) }
    }
    /// What can be said on the radio right now: a small tag, or the numbered list once it is open.
    pub fn radio(&self, calls: &[(crate::ramp::Call, String)], open: bool, mouse: Vec2) {
        if calls.is_empty() { return } let warm = |y: f32, w: f32, h: f32| if Rect::new(8., y, w, h).contains(mouse) { draw_rectangle(8., y, w, h, Color::new(1., 0.75, 0.28, 0.2)) };
        if !open { draw_rectangle(8., 36., 56., 13., Color::new(0.05, 0.06, 0.08, 0.7)); warm(36., 56., 13.); self.text("/  Radio", 13., 39., AMBER); return }
        draw_rectangle(8., 36., 176., 17. + calls.len() as f32 * 12., Color::new(0.05, 0.06, 0.08, 0.85)); self.text("Radio", 13., 39., PALE); self.right("/ closes", 179., 39., DIM);
        for (i, (_, s)) in calls.iter().enumerate() { let y = 50. + i as f32 * 12.; warm(y, 176., 12.); self.text(&(i + 1).to_string(), 13., y + 2., AMBER); self.text(s, 24., y + 2., GREEN) }
    }
    /// Your own legs and hands, and the stick and throttle that move under them.
    pub fn body(&self, f: &Fight, stick: Vec3, panel: &Panel) {
        let l = f.sky.light * (1. - 0.12 * f.sky.cover()); let l = l + (1. - l) * if panel.lamp { 0.6 } else { 0.30 }; let put = |i: usize, x: f32, y: f32, w: f32, h: f32| draw_texture_ex(&self.body[i], x, y, Color::new(l, l, l, 1.), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        let on = panel.body as usize; if panel.body { put(0, 180., 362., 280., 258.) } let p = f.jets[0].power; put(3 + on, -150. + p * 5., 384. - p * 14., 210., 240.); put(1 + on, 290. + stick.y * 7., 380. + stick.x * 6., 330., 240.);
    }
    /// What you see on the seat and under the parachute: your legs, the lines, and the canopy when you look up.
    pub fn ride(&self, f: &Fight, e: &Eye, turn: Vec2, panel: &Panel) {
        let Some(s) = &f.seat else { return }; let l = 0.3 + 0.7 * f.sky.light; let tint = |c: Color| Color::new(c.r * l, c.g * l, c.b * l, 1.);
        if s.chute > 0.02 && !s.down { let k = land::smooth(0., 1., s.chute); let mid = s.pos + s.u * (5. + 3.5 * k); let at = |i: usize, r: f32, up: f32| { let a = i as f32 * std::f32::consts::TAU / 28.; e.see(mid + (s.f * a.cos() + s.r * a.sin()) * r * (0.12 + 0.88 * k) + s.u * up).map(|p| p.0) };
            for i in 0..28 { let c = tint([rgb(0xd8743a), rgb(0xe9e4d2), rgb(0x6f8050), rgb(0xc9b58a)][i / 7]); for (r, h, q, g, d) in [(4.2, 0., 3.2, 1.5, 1.), (3.2, 1.5, 0.3, 2.4, 0.86)] { let d = if i % 2 == 0 { d } else { d * 0.93 }; let c = Color::new(c.r * d, c.g * d, c.b * d, 1.); if let (Some(a), Some(b), Some(x), Some(y)) = (at(i, r, h), at(i + 1, r, h), at(i, q, g), at(i + 1, q, g)) { draw_triangle(a, b, x, c); draw_triangle(b, y, x, c) } }
                if let (Some(a), Some((b, _))) = (at(i, 4.2, 0.), e.see(s.pos + s.u * 1.3 + s.r * if i < 14 { 0.35 } else { -0.35 })) { draw_line(a.x, a.y, b.x, b.y, 0.7, tint(rgb(0xb9b7a6))) } } }
        if panel.body && turn.x.abs() < 1.1 { let (x, y) = (180. - turn.x * 440., (362. + turn.y * 440.).max(102.)); for (a, tilt) in [(80., -8.), (201., 8.)] { draw_ellipse(x + a, y - 5., 15., 20., tilt, tint(rgb(0x14161d))); draw_ellipse(x + a - 1., y - 7., 12., 16., tilt, tint(rgb(0x34302e))); draw_ellipse(x + a - 3., y - 12., 5., 6., tilt, tint(rgb(0x59524c))) }
            draw_texture_ex(&self.body[0], x, y, Color::new(l, l, l, 1.), DrawTextureParams { dest_size: Some(vec2(280., 258.)), ..Default::default() }) }
        if s.t < 0.7 { draw_rectangle(0., 0., W, H, Color::new(1., 0.75, 0.5, 0.75 * (1. - s.t / 0.7))) }
    }
    /// A box round every enemy near enough to matter.
    pub fn boxes(&self, f: &Fight, e: &Eye) { for i in f.enemies() { if let Some((p, _)) = e.see(f.jets[i].pos).filter(|q| !f.lost() || q.1 < 2500.) { draw_rectangle_lines(p.x.round() - 9., p.y.round() - 9., 18., 18., 2., GREEN) } } }
    /// The numbers that keep you alive, for when the panel is out of sight.
    pub fn glance(&self, f: &Fight, name: &str) {
        let j = &f.jets[0]; let s = format!("{name}{:.0} kt     {:.0} ft     G {:.1}", j.ias() * KT, j.pos.z * FT, j.g); let w = self.width(&s) + 16.; draw_rectangle((320. - w / 2.).round(), 343., w, 14., Color::new(0.05, 0.06, 0.08, 0.8)); self.mid(&s, 320., 346., GREEN);
    }
    /// Outline the control at this place of the panel.
    pub fn point(&self, make: usize, at: Vec2) -> Option<&'static Control> { let c = controls(make).iter().find(|c| c.rect().contains(at))?; let r = c.rect(); draw_rectangle_lines(r.x - 1., r.y - 1., r.w + 2., r.h + 2., 2., AMBER); Some(c) }
    /// Say what a control does, above it on the screen.
    pub fn tell(&self, c: &Control, at: Vec2) { let s = format!("{}   {}", c.name, c.label); let w = self.width(&s) + 10.; let x = (at.x - w / 2.).clamp(2., W - w - 2.).round(); let y = (at.y - 17.).clamp(2., H - 15.).round(); draw_rectangle(x, y, w, 13., Color::new(0.05, 0.06, 0.08, 0.92)); self.text(&s, x + 5., y + 3., AMBER) }
    /// Text broken into lines that fit `w`, giving back the height of the next line; an underscore is a space that must not break.
    pub fn wrap(&self, s: &str, x: f32, y: f32, w: f32, c: Color) -> f32 { let (mut line, mut y) = (String::new(), y); for word in s.split(' ').map(|w| w.replace('_', " ")) { let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") }; if self.width(&next) > w { self.text(&line, x, y, c); y += 11.; line = word } else { line = next } } self.text(&line, x, y, c); y + 11. }
    pub fn panel(&self, x: f32, y: f32, w: f32, h: f32, title: &str) { draw_rectangle(x - 3., y - 3., w + 6., h + 6., rgb(0x14161d)); draw_rectangle(x - 2., y - 2., w + 4., h + 4., rgb(0x8d8f8c)); draw_rectangle(x, y, w, h, rgb(0x33353b)); draw_rectangle(x, y, w, 14., rgb(0x7a1f22)); self.text(title, x + 6., y + 3., PALE); for (a, b) in [(x + 2., y + h - 4.), (x + w - 4., y + h - 4.)] { draw_rectangle(a, b, 2., 2., rgb(0xc6c4b8)) } }
}

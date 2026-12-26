//! Carriers and tankers: the deck's shape, its angled strip, wires and catapult, and the refuelling track.
use macroquad::math::{vec2, vec3, Vec2, Vec3};
pub const HIGH: f32 = 20.;                          // flight deck above the sea
pub const WIRES: [f32; 4] = [55., 67., 79., 91.];   // metres up the angled strip from the stern
/// The Liaoning's: shorter, with a ramp at the bow instead of catapults. art/ground.py builds the ship to the same numbers.
const RED_WIRES: [f32; 4] = [45., 57., 69., 81.];
const RED_CATS: [Vec2; 2] = [vec2(11., 46.), vec2(-11., 46.)];
/// The Essex class of 1943: a straight deck, 263 m long, that ends at both bow corners. Its hydraulic catapults push gently.
const OLD_CATS: [Vec2; 2] = [vec2(7., 30.), vec2(-7., 30.)];
const RAMP: f32 = 99.;                              // the ramp begins this far before the middle and ends at the bow
pub const CATS: [Vec2; 2] = [vec2(13., 62.), vec2(-9., 62.)];      // both bow catapults, where world.glsl paints them
pub const STROKE: f32 = 94.;
pub struct Deck { pub red: bool, pub name: &'static str, from: Vec3, pub pos: Vec3, pub moved: Vec3, pub heading: f32, pub speed: f32 }
/// Straight decks, as in the Pacific.
pub fn old() -> bool { crate::land::here().props() }
fn way(deg: f32) -> Vec2 { let a = deg.to_radians(); vec2(a.sin(), a.cos()) }
impl Deck {
    pub fn new(name: &'static str, at: Vec2, heading: f32) -> Deck { Deck { red: false, name, from: at.extend(0.), pos: at.extend(0.), moved: Vec3::ZERO, heading, speed: 13. } }
    pub fn red(name: &'static str, at: Vec2, heading: f32) -> Deck { Deck { red: true, ..Deck::new(name, at, heading) } }
    pub fn cats(&self) -> &'static [Vec2; 2] { if self.red { &RED_CATS } else if old() { &OLD_CATS } else { &CATS } }
    pub fn wires(&self) -> &'static [f32; 4] { if self.red { &RED_WIRES } else { &WIRES } }
    /// Push of the catapult in m/s2. The ramp has none: the engines do it all.
    pub fn push(&self) -> f32 { if self.red { 0. } else if old() { 10. } else { 27.5 } }
    /// How far the strip points left of the bow, in degrees, and where it begins.
    fn strip_at(&self) -> (f32, Vec2) { if self.red { (7., vec2(4., -150.)) } else if old() { (0., vec2(0., -131.)) } else { (9., vec2(8., -166.)) } }
    /// Height above the sea of a place on the deck, and how steeply it climbs towards the bow.
    pub fn high(&self, p: Vec3) -> (f32, f32) { let k = ((self.local(p).y - RAMP) / 53.).clamp(0., 1.); if self.red { (HIGH + 6.6 * k * k, 0.249 * k) } else { (HIGH, 0.) } }
    /// Worked out from the start each time, so that rounding never makes the ship slide away from under a parked jet.
    pub fn sail(&mut self, t: f32) { let p = self.from + self.vel() * t; self.moved = p - self.pos; self.pos = p }
    /// Count its way from here, for a clock that starts again.
    pub fn anew(&mut self) { self.from = self.pos }
    pub fn vel(&self) -> Vec3 { way(self.heading).extend(0.) * self.speed }
    /// Metres right of the keel, and forward of the middle.
    pub fn local(&self, p: Vec3) -> Vec2 { let (d, f) = ((p - self.pos).truncate(), way(self.heading)); vec2(d.x * f.y - d.y * f.x, d.dot(f)) }
    pub fn world(&self, q: Vec2) -> Vec3 { let f = way(self.heading); (self.pos.truncate() + vec2(f.y, -f.x) * q.x + f * q.y).extend(HIGH) }
    /// The deck's edge: world.glsl draws the same outline.
    pub fn over(&self, p: Vec3) -> bool {
        let q = self.local(p); let y = q.y; if old() && !self.red { return y.abs() < 131. && q.x.abs() < 15. } if self.red { let right = if y < -128. { 24. } else if y < 40. { 36. } else { 36. - 21. * (y - 40.) / 112. }; let left = if y < -110. { 24. } else if y < 60. { 36. } else { 36. - 21. * (y - 60.) / 92. }; return y.abs() < 152. && q.x < right && q.x > -left } let right = if y < -150. { 30. } else if y < 60. { 37. } else { 37. - 21. * (y - 60.) / 106. }; let left = if y < -130. { 28. } else if y < 80. { 42. } else if y < 100. { 42. - (y - 80.) } else { 22. - 6. * (y - 100.) / 66. };
        y.abs() < 166. && q.x < right && q.x > -left
    }
    /// Metres up the angled strip from the stern, and right of its middle line.
    pub fn strip(&self, p: Vec3) -> Vec2 { let (angle, stern) = self.strip_at(); let (d, f) = (self.local(p) - stern, way(-angle)); vec2(d.x * f.y - d.y * f.x, d.dot(f)) }
    pub fn touchdown(&self) -> Vec3 { let (angle, stern) = self.strip_at(); self.world(stern + way(-angle) * (self.wires()[2] - 8.)) }
    pub fn landing(&self) -> f32 { self.heading - self.strip_at().0 }
}
/// A tanker on a racetrack: two straight legs of 50 km joined by wide half circles.
pub struct Tanker { pub name: &'static str, mid: Vec2, heading: f32, s: f32, pub pos: Vec3, pub f: Vec3, pub r: Vec3, pub u: Vec3, pub basket: Vec3, pub linked: bool }
const LEG: f32 = 50000.; const TURN: f32 = 12000.;
impl Tanker {
    pub const SPEED: f32 = 165.;
    pub fn new(name: &'static str, mid: Vec2, heading: f32) -> Tanker { let mut t = Tanker { name, mid, heading, s: 0., pos: Vec3::ZERO, f: Vec3::Y, r: Vec3::X, u: Vec3::Z, basket: Vec3::ZERO, linked: false }; t.fly(0., 0.); t }
    pub fn vel(&self) -> Vec3 { self.f * Self::SPEED }
    /// Ease along the track to where the server's clock says it should be, so that everybody meets the same tanker.
    pub fn catch_up(&mut self, t: f32, dt: f32) { let all = 2. * (LEG + std::f32::consts::PI * TURN); let off = (Self::SPEED * t - self.s + all * 1.5).rem_euclid(all) - all / 2.; self.s = (self.s + if off.abs() > 400. { off } else { off * dt * 0.5 }).rem_euclid(all) }
    pub fn fly(&mut self, dt: f32, t: f32) {
        let half = std::f32::consts::PI * TURN; self.s = (self.s + Self::SPEED * dt) % (2. * (LEG + half)); let (back, s) = (self.s >= LEG + half, self.s % (LEG + half));
        let (p, deg, bank) = if s < LEG { (vec2(-TURN, s - LEG / 2.), 0., 0f32) } else { let a = (s - LEG) / TURN; (vec2(-TURN * a.cos(), LEG / 2. + TURN * a.sin()), a.to_degrees(), 0.227) }; let (p, deg) = if back { (-p, deg + 180.) } else { (p, deg) };
        let ease = ((s - LEG).min(LEG + half - s) / 1200.).clamp(0., 1.); let bank = bank * ease; let y = way(self.heading); self.pos = (self.mid + vec2(y.y, -y.x) * p.x + y * p.y).extend(4500.); self.f = way(self.heading + deg).extend(0.); let flat = vec3(self.f.y, -self.f.x, 0.);
        self.r = flat * bank.cos() - Vec3::Z * bank.sin(); self.u = self.r.cross(self.f); self.basket = self.pos - self.f * 38. - self.u * 7. + self.r * (t * 0.7).sin() * 0.3 + self.u * (t * 0.9).cos() * 0.3;
    }
}

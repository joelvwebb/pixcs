//! Carriers and tankers: the deck's shape, its angled strip, wires and catapult, and the refuelling track.
use macroquad::math::{vec2, vec3, Vec2, Vec3};
pub const HIGH: f32 = 20.;                          // flight deck above the sea
pub const WIRES: [f32; 4] = [55., 67., 79., 91.];   // metres up the angled strip from the stern
/// The Liaoning's: shorter, with a ramp at the bow instead of catapults. art/ground.py builds the ship to the same numbers.
const RED_WIRES: [f32; 4] = [45., 57., 69., 81.];
const RED_CATS: [Vec2; 2] = [vec2(11., 46.), vec2(-11., 46.)];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style { /// An angled deck with steam catapults. The Liaoning's angled deck with a ramp. The straight deck of the Second World War. A small deck with a ramp for Harriers, which come down on it upright.
    Super, Ramp, Straight, Ski }
/// The shape of a flight deck. `half` is half its length, and `side` how far it reaches left and right of the keel; the first two styles have their own outline.
pub struct Hull { pub style: Style, pub model: &'static str, pub half: f32, side: (f32, f32), wires: [f32; 4], cats: [Vec2; 2], /// Push of the catapult in m/s2. A ramp has none: the engines do it all.
    pub push: f32, /// How far the strip points left of the bow in degrees, where it begins, and how far up it the wheels come down.
    strip: (f32, Vec2, f32), /// Where the ramp begins, and how high it rises to the bow.
    ramp: (f32, f32), /// Parking places, and which way a nose turns on them.
    pub spots: ([Vec2; 4], f32) }
static SUPER: Hull = Hull { style: Style::Super, model: "island", half: 166., side: (42., 37.), wires: WIRES, cats: CATS, push: 27.5, strip: (9., vec2(8., -166.), 71.), ramp: (166., 0.), spots: ([vec2(26., 5.), vec2(27., 22.), vec2(27., 39.), vec2(26., -75.)], -39.) };
static LIAONING: Hull = Hull { style: Style::Ramp, model: "liaoning", half: 152., side: (36., 36.), wires: RED_WIRES, cats: RED_CATS, push: 0., strip: (7., vec2(4., -150.), 61.), ramp: (99., 6.6), spots: ([vec2(26., 38.), vec2(26., 60.), vec2(25., -58.), vec2(23., -82.)], -39.) };
/// A straight deck that ends at both bow corners. The Americans had hydraulic catapults that push gently; the Japanese ran off into the wind, for which the same push stands.
const fn straight(model: &'static str, half: f32, wide: f32) -> Hull { let k = half - 131.; Hull { style: Style::Straight, model, half, side: (wide, wide), wires: WIRES, cats: [vec2(7., 30. + k), vec2(-7., 30. + k)], push: 10., strip: (0., vec2(0., -half), 71.), ramp: (half, 0.), spots: ([vec2(7., -10. + k), vec2(7., -26. + k), vec2(7., -42. + k), vec2(7., -58. + k)], 0.) } }
/// The Royal Navy's Harrier carriers of 1982. There are no wires and no catapults.
const fn ski(model: &'static str, half: f32, left: f32, right: f32, from: f32, rise: f32) -> Hull { Hull { style: Style::Ski, model, half, side: (left, right), wires: [1e6; 4], cats: [vec2(-6., -14.), vec2(-6., -32.)], push: 0., strip: (0., vec2(-6., -half), half - 40.), ramp: (from, rise), spots: ([vec2(9., -46.), vec2(9., -62.), vec2(9., -78.), vec2(9., -94.)], 0.) } }
/// The ships that have a shape of their own, by a word of their name; art/pacific.py and art/falk.py build them to the same numbers.
static HULLS: [(&str, Hull); 9] = [("Enterprise", straight("yorktown", 122., 13.)), ("Yorktown", straight("yorktown", 122., 13.)), ("Hornet", straight("yorktown", 122., 13.)), ("Akagi", straight("akagi", 124., 14.5)), ("Kaga", straight("kaga", 124., 14.5)), ("Soryu", straight("soryu", 108., 13.)), ("Hiryu", straight("hiryu", 108., 13.)),
    ("Hermes", ski("hermes", 113., 21., 21., 75., 4.)), ("Invincible", ski("invincible", 104., 15., 17., 77., 1.7))];
static ESSEX: Hull = straight("essex", 131., 15.);
fn hull(name: &str, red: bool) -> &'static Hull { if let Some(h) = HULLS.iter().find(|h| matches!(crate::land::here().map, 9 | 10) && name.contains(h.0)) { &h.1 } else if old() { &ESSEX } else if red { &LIAONING } else { &SUPER } }
/// Which of here().decks belong to the attackers: the third, and in the Pacific of 1942 the three that sail with it. The seventh sails with the first.
pub fn red(k: usize) -> bool { (2..6).contains(&k) }
/// The ship that `k` keeps station on, and its place there.
fn lead(k: usize) -> (usize, Vec2) { match k { 3 => (2, vec2(2600., 0.)), 4 => (2, vec2(0., 2700.)), 5 => (2, vec2(2600., 2700.)), 6 => (0, vec2(-2200., 1400.)), _ => (k, Vec2::ZERO) } }
pub const CATS: [Vec2; 2] = [vec2(13., 62.), vec2(-9., 62.)];      // both bow catapults, where world.glsl paints them
pub const STROKE: f32 = 94.;
/// Where a carrier group patrols in a campaign: round a rectangle of open water, clockwise, with the corners cut round.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Beat { pub mid: Vec2, pub half: Vec2 }
/// How wide a carrier turns, and how fast it steams: 25 knots.
const HELM: f32 = 2500.; pub const STEAM: f32 = 13.;
impl Beat {
    /// The largest patrol that fits in the sea round the station of the group, with room for its escorts and clear of the other group.
    pub fn of(k: usize) -> Beat {
        type Key = (&'static str, usize); static KNOWN: std::sync::Mutex<Vec<(Key, Beat)>> = std::sync::Mutex::new(vec![]); let key = (crate::land::here().id, k); if let Some(b) = KNOWN.lock().unwrap().iter().find(|b| b.0 == key) { return b.1 }
        let b = Beat::find(k); KNOWN.lock().unwrap().push((key, b)); b
    }
    fn find(k: usize) -> Beat {
        let here = crate::land::here(); let land = crate::land::country(); let mid = if red(k) { here.north } else { here.group[k] }; let other = (k == 1).then(|| Beat::of(0));
        for (x, y) in [(30., 18.), (18., 30.), (24., 14.), (14., 24.), (18., 10.), (10., 18.), (12., 7.), (7., 12.), (8., 5.), (5., 8.), (4., 4.)] {
            let half = vec2(x, y) * 1000.; let room = Vec2::splat(here.edge - 25000.) - half; let mid = mid.clamp(here.mid - room, here.mid + room); let b = Beat { mid, half }; if other.is_some_and(|o| { let d = (o.mid - mid).abs() - o.half - half; d.x.max(d.y) < 11000. }) { continue }
            let (nx, ny) = (x as i32 / 2 + 4, y as i32 / 2 + 4); if (-nx..=nx).all(|i| (-ny..=ny).all(|j| land.sea(mid.x + i as f32 * 2000., mid.y + j as f32 * 2000.))) { return b }
        }
        Beat { mid, half: Vec2::splat(3000.) }
    }
    /// Where the group is after this many metres, counted from the west side, and its heading in degrees.
    pub fn at(&self, sailed: f64) -> (Vec2, f32) {
        let (c, round) = (self.half - HELM, HELM as f64 * std::f64::consts::FRAC_PI_2); let mut s = (sailed + c.y as f64).rem_euclid(4. * (c.x + c.y) as f64 + 4. * round); let left = |d: Vec2| vec2(-d.y, d.x);
        let (dirs, turn) = ([Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X], [vec2(-c.x, c.y), c, vec2(c.x, -c.y), -c]); let mut i = 0;
        loop {
            let (d, long) = (dirs[i], 2. * if i % 2 == 0 { c.y } else { c.x } as f64); if s < long { return (self.mid + turn[(i + 3) % 4] + left(d) * HELM + d * s as f32, i as f32 * 90.) } s -= long;
            if s < round || i == 3 { let a = (s / HELM as f64) as f32; return (self.mid + turn[i] + (left(d) * a.cos() + d * a.sin()) * HELM, i as f32 * 90. + a.to_degrees()) } s -= round; i += 1
        }
    }
}
/// `beat` and `start` are for a campaign: the patrol, and how many metres of it lay behind the ship when the clock began. In a single mission it steams straight on.
#[derive(Clone)]
pub struct Deck { pub red: bool, pub hull: &'static Hull, /// When it sank, on the clock of the flight.
    pub lost: Option<f32>, /// What is left of it, 0 to 1, as the war last heard.
    pub left: f32, off: Vec2, pub name: &'static str, from: Vec3, pub pos: Vec3, pub moved: Vec3, pub heading: f32, pub speed: f32, beat: Option<Beat>, start: f64, pub sailed: f64, was: Vec3, swung: f32 }
/// Straight decks, as in the Pacific.
pub fn old() -> bool { crate::land::here().props() }
fn way(deg: f32) -> Vec2 { let a = deg.to_radians(); vec2(a.sin(), a.cos()) }
/// Where carrier `k` is after its group has steamed this far.
pub fn place(k: usize, sailed: f64) -> Vec2 { let (first, off) = lead(k); Beat::of(first).at(sailed).0 + off }
impl Deck {
    pub fn new(name: &'static str, at: Vec2, heading: f32) -> Deck { Deck { red: false, hull: hull(name, false), lost: None, left: 1., off: Vec2::ZERO, name, from: at.extend(0.), pos: at.extend(0.), moved: Vec3::ZERO, heading, speed: STEAM, beat: None, start: 0., sailed: 0., was: at.extend(0.), swung: 0. } }
    /// Carrier `k` of this war on its patrol.
    pub fn patrol(name: &'static str, k: usize) -> Deck { let (first, off) = lead(k); let b = Beat::of(first); let (at, heading) = b.at(0.); Deck { red: red(k), hull: hull(name, red(k)), beat: Some(b), off, ..Deck::new(name, at + off, heading) } }
    pub fn red(name: &'static str, at: Vec2, heading: f32) -> Deck { Deck { red: true, hull: hull(name, true), ..Deck::new(name, at, heading) } }
    pub fn cats(&self) -> &'static [Vec2; 2] { &self.hull.cats }
    pub fn wires(&self) -> &'static [f32; 4] { &self.hull.wires }
    pub fn style(&self) -> Style { self.hull.style }
    pub fn alive(&self) -> bool { self.lost.is_none() }
    /// Height above the sea of a place on the deck, and how steeply it climbs towards the bow.
    pub fn high(&self, p: Vec3) -> (f32, f32) { let ((from, rise), half) = (self.hull.ramp, self.hull.half); if rise == 0. { return (HIGH, 0.) } let k = ((self.local(p).y - from) / (half - from)).clamp(0., 1.); (HIGH + rise * k * k, 2. * rise / (half - from) * k) }
    /// Worked out from the start each time, so that rounding never makes the ship slide away from under a parked jet.
    pub fn sail(&mut self, t: f32) {
        let (p, h) = if let Some(b) = self.beat { self.sailed = self.start + (self.speed * t) as f64; let (p, h) = b.at(self.sailed); ((p + self.off).extend(0.), h) } else { (self.from + self.vel() * t, self.heading) };
        (self.was, self.moved, self.swung) = (self.pos, p - self.pos, (h - self.heading + 540.).rem_euclid(360.) - 180.); (self.pos, self.heading) = (p, h)
    }
    /// Count its way from here, for a clock that starts again.
    pub fn anew(&mut self) { (self.from, self.start) = (self.pos, self.sailed) }
    /// How far it had come when the clock began. The same for all ships of a war, so a server only sends one.
    pub fn begun(&self) -> f64 { self.start }
    pub fn begin(&mut self, start: f64) { self.start = start }
    /// How a point that stood still on the deck was carried by the last step of the ship, and how a direction was turned.
    pub fn carry(&self, p: Vec3) -> Vec3 { let d = p - self.was; self.moved + self.swing(d) - d }
    pub fn swing(&self, v: Vec3) -> Vec3 { if self.swung == 0. { return v } let f = way(self.swung); vec3(v.x * f.y + v.y * f.x, v.y * f.y - v.x * f.x, v.z) }
    pub fn vel(&self) -> Vec3 { way(self.heading).extend(0.) * self.speed }
    /// Metres right of the keel, and forward of the middle.
    pub fn local(&self, p: Vec3) -> Vec2 { let (d, f) = ((p - self.pos).truncate(), way(self.heading)); vec2(d.x * f.y - d.y * f.x, d.dot(f)) }
    pub fn world(&self, q: Vec2) -> Vec3 { let f = way(self.heading); (self.pos.truncate() + vec2(f.y, -f.x) * q.x + f * q.y).extend(HIGH) }
    /// The deck's edge: world.glsl draws the same outline.
    pub fn over(&self, p: Vec3) -> bool {
        if !self.alive() { return false } let q = self.local(p); let y = q.y; let h = self.hull; if matches!(h.style, Style::Straight | Style::Ski) { return y.abs() < h.half && q.x < h.side.1 && q.x > -h.side.0 } if h.style == Style::Ramp { let right = if y < -128. { 24. } else if y < 40. { 36. } else { 36. - 21. * (y - 40.) / 112. }; let left = if y < -110. { 24. } else if y < 60. { 36. } else { 36. - 21. * (y - 60.) / 92. }; return y.abs() < 152. && q.x < right && q.x > -left } let right = if y < -150. { 30. } else if y < 60. { 37. } else { 37. - 21. * (y - 60.) / 106. }; let left = if y < -130. { 28. } else if y < 80. { 42. } else if y < 100. { 42. - (y - 80.) } else { 22. - 6. * (y - 100.) / 66. };
        y.abs() < 166. && q.x < right && q.x > -left
    }
    /// Metres up the angled strip from the stern, and right of its middle line.
    pub fn strip(&self, p: Vec3) -> Vec2 { let (angle, stern, _) = self.hull.strip; let (d, f) = (self.local(p) - stern, way(-angle)); vec2(d.x * f.y - d.y * f.x, d.dot(f)) }
    pub fn touchdown(&self) -> Vec3 { let (angle, stern, far) = self.hull.strip; self.world(stern + way(-angle) * far) }
    pub fn landing(&self) -> f32 { self.heading - self.hull.strip.0 }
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

#[cfg(test)]
mod tests { use super::*;
    #[test] fn every_group_has_room_to_sail() {
        for w in crate::land::WORLDS.iter().filter(|w| !w.decks.is_empty()) { crate::land::go(w.id); let land = crate::land::country();
            for k in (0..w.decks.len()).filter(|k| lead(*k).0 == *k) { let b = Beat::of(k); println!("{} {k}: {} x {} km", w.id, b.half.x / 500., b.half.y / 500.); assert!(b.half.min_element() >= 4000., "{} {k} has no room", w.id); let far = (b.mid - w.mid).abs() + b.half; assert!(far.max_element() <= w.edge - 24900., "{} {k} is near the edge of the map", w.id);
                let mut d = Deck::patrol(w.decks[k], k); let (from, mut was, mut h) = (d.pos, d.pos, d.heading); let mut far = 0f32;
                for i in 1..9000 { d.sail(i as f32 * 2.); let step = d.pos.distance(was); assert!((step - 26.).abs() < 0.5, "{} {k}: jumped {step} m", w.id); let turn = (d.heading - h + 540.).rem_euclid(360.) - 180.; assert!((-0.01..0.7).contains(&turn), "turned {turn}"); assert!((0..8).all(|a| { let p = d.pos.truncate() + way(a as f32 * 45.) * 5500.; land.sea(p.x, p.y) }), "{} {k} runs aground", w.id); (was, h) = (d.pos, d.heading); far = far.max(d.pos.distance(from)) }
                assert!(far > 7000.) }
            let (a, b) = (Deck::patrol(w.decks[0], 0), Deck::patrol(w.decks[1], 1)); let (mut a, mut b) = (a, b); for i in 0..6000 { a.sail(i as f32 * 10.); b.sail(i as f32 * 10.); assert!(a.pos.distance(b.pos) > 10000., "{} the groups meet", w.id) } }
    }
    /// A jet that stands on the deck stays on its spot through a turn, and faces the same way on it.
    #[test] fn a_parked_jet_turns_with_the_ship() {
        crate::land::go("taiwan"); let mut w = crate::war::War::new(3, 1); let b = Beat::of(0); w.sailed = (b.half.y - HELM) as f64 - 60.; let start = crate::land::here().homes;
        let t = w.own(crate::war::Duty::Roam, w.line(1), false); let mut f = crate::sim::Fight::war(&w, &t, None, start, crate::sim::LOADS[0].1, 5); f.park(start, 2); f.step(Default::default(), 1. / 60.);
        let spot = |f: &crate::sim::Fight| (f.decks[0].local(f.jets[0].pos), (f.jets[0].f.x.atan2(f.jets[0].f.y).to_degrees() - f.decks[0].heading + 720.) % 360.); let (p, h) = spot(&f); let head = f.decks[0].heading;
        for _ in 0..60 * 150 { f.step(Default::default(), 1. / 60.) } let (q, g) = spot(&f); assert!((f.decks[0].heading - head).abs() > 40., "the ship did not turn"); assert!(p.distance(q) < 0.5 && (g - h).abs() < 0.5 && !f.jets[0].dead && f.jets[0].ground, "{p} {h} became {q} {g}");
        // the escorts are still round it, and the war knows how far it has come
        assert_eq!(f.targets.iter().filter(|q| q.kind == crate::sim::Kind::Escort && q.pos.distance(f.decks[0].pos) < 5500.).count(), 3); f.muster(&mut w); let f2 = crate::sim::Fight::war(&w, &t, None, start, crate::sim::LOADS[0].1, 6); assert!(f2.decks[0].pos.distance(f.decks[0].pos) < 1. && f2.decks[0].over(f2.jets[0].pos), "the next mission starts where this one ended")
    }
}

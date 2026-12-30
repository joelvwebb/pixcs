//! The other places in a bomber: the bomb aimer behind the glass of the nose, and every gun position. The player can take one after the other while the autopilot flies; crew members work the guns that nobody has taken.
use crate::{haul::BIGS, sim::{Arm, Bullet, Fight, Jet, Mode, Snd}};
use macroquad::math::{vec2, vec3, Vec2, Vec3};

/// `at` is metres forward, right and up. The guns look `way` degrees right of the nose, turn `wide` to both sides, and reach from `up.0` to `up.1` degrees. `power` counts like `punch` in sim::AIR; without guns it is the bomb aimer.
#[derive(Clone, Copy)] pub struct Post { pub name: &'static str, at: (f32, f32, f32), way: f32, wide: f32, up: (f32, f32), pub guns: u8, power: f32 }
const fn aimer(x: f32, y: f32, z: f32) -> Post { Post { name: "Bomb aimer", at: (x, y, z), way: 0., wide: 0., up: (-89., 5.), guns: 0, power: 0. } }
const fn gun(name: &'static str, at: (f32, f32, f32), way: f32, wide: f32, up: (f32, f32), guns: u8, power: f32) -> Post { Post { name, at, way, wide, up, guns, power } }
/// One heavy machine gun, one of rifle calibre, and a German one, which fires faster than ours.
const M2: f32 = 0.14; const RIFLE: f32 = 0.05; const MG: f32 = 0.055;
const ALL: f32 = 180.;
const B17: [Post; 7] = [aimer(8.9, 0., -0.35), gun("Chin turret", (8.6, 0., -1.2), 0., 80., (-46., 27.), 2, 2. * M2), gun("Top turret", (2.9, 0., 1.75), 0., ALL, (0., 85.), 2, 2. * M2), gun("Ball turret", (-2.6, 0., -1.6), 180., ALL, (-88., 0.), 2, 2. * M2), gun("Left waist gun", (-5.1, -1.2, 0.5), -90., 50., (-55., 45.), 1, M2), gun("Right waist gun", (-5.1, 1.2, 0.5), 90., 50., (-55., 45.), 1, M2), gun("Tail gunner", (-14., 0., 0.8), 180., 40., (-40., 40.), 2, 2. * M2)];
/// The turrets of a B-29 are aimed from windows, by a computer that knows the wind and the speeds, so they hit harder than guns held by hand.
const B29: [Post; 6] = [aimer(13., 0., -0.5), gun("Upper front turret", (8., 0., 2.), 0., ALL, (0., 85.), 4, 2.6 * M2), gun("Upper rear turret", (-3.2, 0., 2.), 180., ALL, (0., 85.), 2, 2.2 * M2), gun("Lower front turret", (8.2, 0., -1.9), 0., ALL, (-85., 0.), 2, 2.2 * M2), gun("Lower rear turret", (-6.4, 0., -1.9), 180., ALL, (-85., 0.), 2, 2.2 * M2), gun("Tail gunner", (-17.8, 0., 0.8), 180., 40., (-40., 40.), 2, 2.2 * M2)];
const SILVER: [Post; 2] = [B29[0], B29[5]];
const G4M: [Post; 6] = [aimer(8.6, 0., -0.45), gun("Nose gun", (9.4, 0., -0.2), 0., 45., (-35., 45.), 1, RIFLE), gun("Top turret", (-0.8, 0., 1.9), 180., ALL, (0., 80.), 1, 2.5 * M2), gun("Left waist gun", (-3.4, -1.3, 0.4), -90., 50., (-55., 45.), 1, RIFLE), gun("Right waist gun", (-3.4, 1.3, 0.4), 90., 50., (-55., 45.), 1, RIFLE), gun("Tail gunner", (-10.7, 0., 0.45), 180., 45., (-40., 40.), 1, 2.5 * M2)];
const LANC: [Post; 4] = [aimer(8.6, 0., -0.55), gun("Front turret", (7.9, 0., 0.9), 0., 90., (-40., 60.), 2, 2. * RIFLE), gun("Mid-upper turret", (-4.4, 0., 1.75), 180., ALL, (0., 75.), 2, 2. * RIFLE), gun("Rear gunner", (-13., 0., 0.65), 180., 92., (-45., 60.), 4, 4. * RIFLE)];
const B17E: [Post; 6] = [B17[0], B17[2], B17[3], B17[4], B17[5], B17[6]];
const HALI: [Post; 4] = [aimer(9.3, 0., -0.3), gun("Nose gun", (9.4, 0., 0.1), 0., 40., (-35., 40.), 1, RIFLE), gun("Mid-upper turret", (0.4, 0., 1.75), 180., ALL, (0., 75.), 4, 4. * RIFLE), gun("Rear gunner", (-12.4, 0., 0.65), 180., 92., (-45., 60.), 4, 4. * RIFLE)];
const B24: [Post; 7] = [aimer(8.6, 0., -0.6), gun("Nose guns", (8.5, 0., 0.3), 0., 45., (-35., 45.), 2, 2. * M2), gun("Top turret", (3.3, 0., 1.85), 0., ALL, (0., 85.), 2, 2. * M2), gun("Ball turret", (-3.6, 0., -1.6), 180., ALL, (-88., 0.), 2, 2. * M2), gun("Left waist gun", (-5., -1.2, 0.5), -90., 50., (-55., 45.), 1, M2), gun("Right waist gun", (-5., 1.2, 0.5), 90., 50., (-55., 45.), 1, M2), gun("Tail gunner", (-11.7, 0., 0.9), 180., 75., (-40., 70.), 2, 2. * M2)];
const HE111: [Post; 4] = [aimer(6.6, 0.1, -0.3), gun("Nose gun", (6.8, 0., 0.), 0., 40., (-35., 35.), 1, MG), gun("Upper gun", (-2.6, 0., 1.25), 180., 75., (-3., 80.), 1, MG), gun("Lower gun", (-2.4, 0., -1.2), 180., 45., (-65., 5.), 1, MG)];
const DO17: [Post; 4] = [aimer(5.3, 0., -0.3), gun("Nose gun", (5.4, 0., 0.), 0., 40., (-35., 35.), 1, MG), gun("Upper gun", (1.1, 0., 1.1), 180., 75., (-3., 80.), 1, MG), gun("Lower gun", (0.2, 0., -0.8), 180., 40., (-60., 5.), 1, MG)];
const JU88: [Post; 3] = [aimer(5.2, 0., -0.3), gun("Upper guns", (1.6, 0., 1.35), 180., 75., (-3., 75.), 2, 2. * MG), gun("Lower gun", (0.6, 0., -1.1), 180., 40., (-60., 5.), 1, MG)];
const BLEN: [Post; 2] = [aimer(5., 0., -0.2), gun("Turret", (-2.4, 0., 1.15), 180., 120., (-3., 80.), 2, 2. * RIFLE)];
const B25: [Post; 2] = [gun("Top turret", (-3.2, 0., 1.4), 180., ALL, (0., 85.), 2, 2. * M2), gun("Tail gunner", (-10., 0., 0.55), 180., 40., (-35., 35.), 1, M2)];
const TBF: [Post; 2] = [gun("Turret", (-1.6, 0., 1.7), 180., 140., (-10., 85.), 1, M2), gun("Tunnel gun", (-3.2, 0., -0.9), 180., 25., (-50., 5.), 1, RIFLE)];
const PE2: [Post; 3] = [aimer(4., 0., -0.3), gun("Upper gun", (-0.5, 0., 1.25), 180., 75., (-3., 80.), 1, M2), gun("Lower gun", (-3.4, 0., -0.6), 180., 40., (-60., 5.), 1, M2)];
const IL2: [Post; 1] = [gun("Gunner", (-1.9, 0., 1.35), 180., 70., (-8., 75.), 1, M2)];
const REAR: [Post; 1] = [gun("Rear gunner", (-1.6, 0., 1.35), 180., 70., (-8., 75.), 2, 2. * RIFLE)];
const BEAU: [Post; 1] = [gun("Observer", (-3.0, 0., 1.15), 180., 75., (-3., 75.), 1, RIFLE)];
const SWORD: [Post; 1] = [gun("Rear gunner", (-2.2, 0., 1.05), 180., 80., (-10., 80.), 1, RIFLE)];
const SM79: [Post; 4] = [aimer(-0.9, 0., -1.2), gun("Upper gun", (-1.7, 0., 1.6), 180., 75., (-3., 80.), 1, M2), gun("Lower gun", (-3.4, 0., -1.), 180., 45., (-65., 5.), 1, M2), gun("Waist gun", (-3., -0.8, 0.4), -90., 50., (-50., 45.), 1, RIFLE)];
/// A gun in each cabin door of a helicopter, there when the pilot had them fitted.
pub const DOORS: [Post; 2] = [gun("Left door gun", (0.4, -1.3, 0.1), -90., 80., (-70., 12.), 1, 1.6 * RIFLE), gun("Right door gun", (0.4, 1.3, 0.1), 90., 80., (-70., 12.), 1, 1.6 * RIFLE)];
/// The same in a wide cabin, and the one on the ramp of an Osprey.
pub const WIDE: [Post; 2] = [gun("Left door gun", (5.2, -1.6, 0.3), -90., 80., (-70., 12.), 1, 1.6 * RIFLE), gun("Right door gun", (5.2, 1.6, 0.3), 90., 80., (-70., 12.), 1, 1.6 * RIFLE)];
pub const RAMP: [Post; 1] = [gun("Ramp gun", (-6.2, 0., 0.2), 180., 70., (-60., 15.), 1, M2)];
/// Turrets of gunships, in the hands of the gunner in front: miniguns, a Gatling of 12.7 mm, and cannons.
pub const CHIN: [Post; 1] = [gun("Gunner's turret", (3.6, 0., -1.15), 0., 110., (-50., 15.), 2, 2.2 * RIFLE)];
pub const NOSE: [Post; 1] = [gun("Gunner's turret", (5.2, 0., -1.15), 0., 60., (-60., 20.), 4, 2. * M2)];
pub const CHAIN: [Post; 1] = [gun("Gunner's cannon", (3.6, 0., -1.35), 0., 95., (-55., 12.), 1, 2.6 * M2)];
/// The places in one kind of aircraft beside the pilot's.
pub fn posts(make: usize) -> &'static [Post] { match make { 117 => &B17, 152 => &B29, 153 => &SILVER, 161 => &G4M, 150 => &B17E, 118 => &LANC, 119 => &HALI, 120 => &B24, 121 => &HE111, 122 => &DO17, 43 => &JU88, 162 => &IL2, 165 => &PE2, 170 => &BEAU, 171 => &SWORD, 174 => &SM79, 39 => &BLEN, 53 => &B25, 32 => &TBF, k if crate::helo::of(k).is_some() => crate::helo::of(k).unwrap().posts, k if crate::rio::mate(k) == Some("Gunner") => &REAR, _ => &[] } }
/// The same for an aircraft of any sort, also the big ones that follow a timetable.
fn crewed(j: &Jet) -> &'static [Post] { match j.big { Some(k) => match BIGS[k].model { "b17" => &B17, "b29" | "b29s" => &B29, "b29p" => &SILVER, "g4m2" => &G4M, "lancaster" => &LANC, "halifax" => &HALI, "b24" => &B24, "he111" => &HE111, "do17" => &DO17, _ => &[] }, None if j.rotor() && j.stores[Arm::Door as usize] == 0 && crate::sim::stations(j.kind).iter().any(|s| s.1.iter().any(|f| f.0 == Arm::Door as usize)) => &[], None => posts(j.kind) } }
/// A way in the aircraft's own metres, forward, right and up, turned into the world.
fn world(j: &Jet, v: Vec3) -> Vec3 { j.f * v.x + j.r * v.y + j.u * v.z }
fn way(turn: Vec2) -> Vec3 { let ((b, a), (d, c)) = (turn.x.sin_cos(), turn.y.sin_cos()); vec3(c * a, c * b, d) }
impl Post {
    fn place(&self, j: &Jet) -> Vec3 { j.pos + world(j, self.at.into()) }
    /// Keeps a turn, in radians right of the nose and up, inside what the mounting allows.
    fn keep(&self, t: Vec2) -> Vec2 { let mid = self.way.to_radians(); let off = (t.x - mid + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; let wide = self.wide.to_radians(); vec2(mid + if self.wide < ALL { off.clamp(-wide, wide) } else { off }, t.y.clamp(self.up.0.to_radians(), self.up.1.to_radians())) }
    fn bears(&self, j: &Jet, d: Vec3) -> bool { let d = d.normalize_or(j.f); let t = vec2(d.dot(j.r).atan2(d.dot(j.f)), d.dot(j.u).clamp(-1., 1.).asin()); let k = self.keep(t); let off = (k.x - t.x + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; off.abs() < 0.01 && (k.y - t.y).abs() < 0.01 }
}
impl Fight {
    /// Where the player sits, if it is not the pilot's seat.
    pub fn manned(&self) -> Option<&'static Post> { self.post.checked_sub(1).and_then(|k| crewed(&self.jets[0]).get(k)) }
    /// On to the next place, and at the end back to the pilot's. In the air the autopilot takes over what the pilot has not given it yet.
    pub fn move_on(&mut self) -> String {
        let all = crewed(&self.jets[0]); if all.is_empty() { return "You are alone in here.".into() } self.post = (self.post + 1) % (all.len() + 1); let Some(p) = self.manned() else { return "Pilot. The autopilot flies on until you touch the stick.".into() };
        let j = &self.jets[0]; if !j.ground { let h = &mut self.hold; h.height.get_or_insert(j.pos.z); h.heading.get_or_insert(j.heading()); h.speed.get_or_insert(j.ias()); }
        self.aim = p.keep(vec2(p.way.to_radians(), 0.)); if p.guns == 0 { self.aim.y = -0.6; if let Some(a) = [Arm::Heavy, Arm::Mk82, Arm::Small].into_iter().find(|a| self.jets[0].stores[*a as usize] > 0) { if self.mode != Mode::Ground { self.set_mode(Mode::Ground) } self.pick(a) } return "Bomb aimer. A and D turn the aircraft, Space drops.".into() } format!("{}. Aim with the mouse or W A S D, fire with Space.", p.name)
    }
    /// What the player does at that place: `turn` is radians right and up. The bomb aimer turns the aircraft instead, through the autopilot, and his eye follows the spot where a bomb would fall.
    pub fn work(&mut self, turn: Vec2, fire: bool, dt: f32) {
        let Some(p) = self.manned() else { return }; if self.jets[0].dead || self.seat.is_some() || self.over.is_some() { self.post = 0; return }
        if p.guns == 0 { if let Some(h) = &mut self.hold.heading { *h = (*h + turn.x.to_degrees() * 0.12).rem_euclid(360.) } let j = &self.jets[0]; let d = self.impact().0 - p.place(j); let to = p.keep(vec2(0., d.dot(j.u).atan2(d.dot(j.f).max(1.)) + 0.12)); self.aim += (to - self.aim) * (dt * 2.).min(1.); return }
        self.aim = p.keep(self.aim + turn); self.post_t = (self.post_t - dt).max(-0.05); if !fire || self.jets[0].ground { return }
        while self.post_t <= 0. { self.post_t += 0.05; self.shoot(0, p, way(self.aim), 0.004, p.power) }
    }
    fn shoot(&mut self, i: usize, p: &Post, way: Vec3, loose: f32, power: f32) {
        let off = vec3(self.rng.s(), self.rng.s(), self.rng.s()) * loose; let j = &self.jets[i]; let dir = world(j, way + off).normalize(); let part = power / j.air().punch.max(0.05); self.bullets.push(Bullet { pos: p.place(j) + dir * 1.5, vel: j.vel + dir * 820., t: 0., enemy: j.enemy, from: i, part }); if i == 0 { self.sounds.push(Snd::Gun) }
    }
    /// The crew fires at whoever comes close enough in front of its guns, less well than a player would.
    pub(crate) fn gunner(&mut self, i: usize, dt: f32) {
        let j = &self.jets[i]; let all = crewed(j); if all.is_empty() || j.ground || j.dead { return }
        for (k, p) in all.iter().enumerate() { if p.guns == 0 || i == 0 && self.post == k + 1 || self.rng.f() > dt * 9. { continue } let j = &self.jets[i]; let at = p.place(j); let reach = if p.guns > 1 { 600. } else { 500. };
            let Some(e) = self.jets.iter().filter(|e| e.enemy != j.enemy && !e.dead && !e.ground && e.pos.distance_squared(at) < reach * reach && p.bears(j, e.pos - at)).map(|e| (e.pos, e.vel)).min_by(|a, b| a.0.distance_squared(at).total_cmp(&b.0.distance_squared(at))).or_else(|| self.below(j, p, at)) else { continue };
            let d = e.0 - at; let t = d.length() / 820.; let d = (d + (e.1 - j.vel) * t + Vec3::Z * if j.rotor() { 4.9 * t * t } else { 0. }).normalize_or(j.f); let way = vec3(d.dot(j.f), d.dot(j.r), d.dot(j.u)); self.shoot(i, p, way, 0.022, p.power * 2.2) }
    }
    /// What a door gunner fires at on the ground: the nearest enemy he can bring the gun to bear on. The turrets of bombers leave the ground alone.
    fn below(&self, j: &Jet, p: &Post, at: Vec3) -> Option<(Vec3, Vec3)> {
        if !j.rotor() { return None } self.targets.iter().filter(|q| q.hp > 0. && q.kind.blue() == j.enemy && !matches!(q.kind, crate::sim::Kind::Pilot | crate::sim::Kind::Bridge) && !q.kind.smoke() && q.known() && q.pos.distance_squared(at) < 810000. && p.bears(j, q.pos - at)).map(|q| (q.pos, Vec3::ZERO)).min_by(|a, b| a.0.distance_squared(at).total_cmp(&b.0.distance_squared(at)))
    }
    /// From the place the player has taken: the point the eye is at, and the way it looks, right and up of the nose.
    pub fn post_eye(&self) -> Option<(Vec3, Vec2)> { let p = self.manned()?; let j = &self.jets[0]; Some((p.place(j) + world(j, way(self.aim)) * if p.guns == 0 { 0.6 } else { 0.9 } + j.u * if p.guns == 0 { 0. } else { 0.25 }, self.aim)) }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::{loads, starts, Ctl, Mission, AIR};
    fn up(make: usize) -> Fight { crate::land::go(if [32, 53, 120].contains(&make) { "pacific43" } else if crate::sim::is_red(make) { "britain40" } else { "normandy44" }); let mut f = Fight::plan(Mission::Free, false, 3, starts(make).start, loads(make)[0].1, 1).flying(make); f.jets.truncate(1); let full = f.jets[0].full(); let mut j = Jet::new(vec3(0., -60000., 3000.), 0., 90., crate::sim::is_red(make)); (j.stores, j.kind, j.fuel, j.easy) = (f.load, make, full * 0.6, true); f.jets[0] = j; f.flew = true; f.cleared = true; f.targets.clear(); f }
    /// Every gun position of every aircraft can be taken in turn, and the last step leads back to the pilot. The aircraft flies on alone.
    #[test] fn the_crew_changes_places() {
        for make in (0..AIR.len()).filter(|k| !posts(*k).is_empty()) { let mut f = up(make); let n = posts(make).len(); for k in 1..=n { f.move_on(); assert_eq!(f.post, k); let p = f.manned().unwrap(); for _ in 0..120 { let mut c = Ctl { power: f.jets[0].power, ..Default::default() }; f.assist(&mut c); f.step(c, 1. / 60.); f.work(vec2(0.05, 0.05), p.guns > 0, 1. / 60.) } assert!(f.post_eye().unwrap().0.distance(f.jets[0].pos) < 20.); assert_eq!(f.bullets.iter().any(|b| b.from == 0), p.guns > 0, "{} {}", AIR[make].name, p.name); f.bullets.clear() }
            f.move_on(); assert_eq!(f.post, 0); assert!(!f.jets[0].dead && (f.jets[0].pos.z - 3000.).abs() < 250., "{} at {:.0} m", AIR[make].name, f.jets[0].pos.z) }
    }
    /// Door guns work on the ground beside the helicopter, not on what is under its nose, and only when they are fitted.
    #[test] fn door_gunners_cover_the_landing_zone() {
        let go = |off: Vec3, guns: u32| { crate::land::go("vietnam72"); let k = crate::helo::FIRST; let mut f = Fight::plan(Mission::Free, false, 3, starts(k).start, loads(k)[0].1, 1).flying(k); f.jets.truncate(1); f.targets.clear(); f.flew = true; let p = f.jets[0].pos + Vec3::Z * 120.; let mut j = Jet::new(p, 0., 1., false); (j.kind, j.stores, j.easy) = (k, f.load, true); j.stores[Arm::Door as usize] = guns; f.jets[0] = j; let q = p + off; let mut t = crate::sim::Target::new(f.land, q.x, q.y, crate::sim::Kind::Truck, false); t.hp = 1e6; f.targets.push(t); for _ in 0..400 { f.gunner(0, 1. / 60.) } f.bullets.len() };
        assert!(go(vec3(250., 0., 0.), 2) > 20); assert!(go(vec3(-250., 0., 0.), 2) > 20); assert_eq!(go(vec3(0., 300., 0.), 2), 0); assert_eq!(go(vec3(250., 0., 0.), 0), 0);
    }
    /// A fighter dead astern is hit by the tail gun, and one that the mounting cannot reach is left alone.
    #[test] fn guns_reach_what_they_can_see() {
        let mut f = up(43); let mut put = |f: &mut Fight, off: Vec3| { f.jets.truncate(1); f.bullets.clear(); let me = f.jets[0].pos; let mut e = Jet::new(me + off, 0., 90., false); e.drone = true; f.jets.push(e); for _ in 0..400 { f.jets[1].pos = f.jets[0].pos + off; f.gunner(0, 1. / 60.) } f.bullets.len() };
        assert!(put(&mut f, vec3(0., -300., 40.)) > 20); assert_eq!(put(&mut f, vec3(0., 300., 0.)), 0); assert_eq!(put(&mut f, vec3(0., -900., 40.)), 0);
    }
}

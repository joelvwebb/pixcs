//! Damage by section. A hit wears down the whole aircraft (`hp`), and also the part it struck: a wing can lose its tip, an engine can stop or burn, a tank can leak, and the aircraft flies on with what is left.
use crate::looks::LOOKS;
use crate::sim::{Fight, Jet, Role, AIR};
use macroquad::math::{vec3, Vec3};

pub const LEFT: usize = 0; pub const RIGHT: usize = 1; pub const ENGINE: usize = 2; pub const ENGINE2: usize = 3; pub const FIN: usize = 4; pub const STICK: usize = 5; pub const TANK: usize = 6; pub const NOSE: usize = 7;
/// How much of a hit each part can take before it is gone, in points of `hp`.
const HOLDS: [f32; 8] = [55., 55., 38., 38., 42., 45., 45., 50.];
/// What of a hit goes into the airframe as a whole: all of a missile's burst, most of a bullet.
pub fn rest(by: f32) -> f32 { if by > 40. { 1. } else { 0.85 } }
/// `part` runs from 0, sound, to 1, gone. `fire` is how many seconds it still burns.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Harm { pub part: [f32; 8], pub fire: f32 }
/// What came off, on its way down.
pub struct Chunk { pub pos: Vec3, vel: Vec3, pub f: Vec3, pub u: Vec3, pub kind: usize, pub paint: u16, pub code: f32, t: f32 }

pub fn engines(kind: usize) -> usize { if LOOKS[kind].flames.len() == 2 || AIR[kind].twin || matches!(kind, 13 | 21 | 132 | 133 | 103 | 109 | 116 | 123 | 126 | 131) { 2 } else { 1 } }
/// Two on each side: the part holds them as a pair, and at half of it the outer one stops.
pub fn four(kind: usize) -> bool { matches!(kind, 117..=120 | 150 | 152 | 153 | 217 | 218 | 222) }
/// Half the span, near enough to tell a wing from the body: a propeller aircraft has long narrow wings.
pub fn half(kind: usize) -> f32 { (AIR[kind].area() * if AIR[kind].prop { 6. } else { 3. }).sqrt() / 2. }
fn spot(kind: usize, part: usize) -> Vec3 {
    let h = half(kind); let (prop, two) = (AIR[kind].prop, engines(kind) == 2); let long = h * if prop { 1.6 } else { 2.3 };
    match part { LEFT => vec3(-h * 0.6, 0., -long * 0.05), RIGHT => vec3(h * 0.6, 0., -long * 0.05), ENGINE | ENGINE2 => { let k = if part == ENGINE { -1. } else { 1. }; if prop { vec3(if two { k * h * 0.33 } else { 0. }, 0., long * if two { 0.15 } else { 0.38 }) } else { vec3(if two { k * h * 0.15 } else { 0. }, 0., -long * 0.36) } } FIN => vec3(0., h * 0.35, -long * 0.42), STICK => vec3(0., 0., -long * 0.46), TANK => vec3(0., 0., 0.), _ => vec3(0., 0.2, long * 0.36) }
}
impl Harm {
    /// Seven steps for each part in three bits, and one bit for a fire: what goes over the network, and what the shader needs.
    pub fn code(&self) -> u32 { self.part.iter().enumerate().map(|(i, p)| ((p * 7.) as u32).min(7) << (i * 3)).sum::<u32>() | ((self.fire > 0.) as u32) << 24 }
    pub fn from(code: u32) -> Harm { Harm { part: std::array::from_fn(|i| (code >> (i * 3) & 7) as f32 / 7.), fire: (code >> 24 & 1) as f32 } }
    pub fn gone(&self, part: usize) -> bool { self.part[part] >= 1. }
    /// How much of its lift each wing has lost: a little for holes, a lot when the end is off.
    fn wings(&self) -> [f32; 2] { [LEFT, RIGHT].map(|k| 0.10 * self.part[k] + if self.gone(k) { 0.20 } else { 0. }) }
    pub fn lift(&self) -> f32 { let [a, b] = self.wings(); 1. - (a + b) / 2. }
    /// The stick it takes to hold the wings level at this many G, and how much of the ailerons is left.
    pub fn list(&self, g: f32) -> f32 { let [a, b] = self.wings(); (b - a) / 0.3 * (0.14 + 0.14 * g.max(0.)) }
    pub fn ailerons(&self) -> f32 { 1. - 0.35 * self.part[LEFT].max(self.part[RIGHT]) }
    /// What each side still pushes. A single engine sits in both.
    pub fn push(&self, kind: usize) -> [f32; 2] { let p = |k: usize| if self.gone(k) { 0. } else if four(kind) { if self.part[k] >= 0.5 { 0.5 } else { 1. - 0.3 * self.part[k] } } else { 1. - 0.7 * self.part[k] }; [p(ENGINE), if engines(kind) == 2 { p(ENGINE2) } else { p(ENGINE) }] }
    /// Bad enough that a pilot with a choice turns for home.
    pub fn bad(&self) -> bool { self.fire > 0. || (0..6).any(|k| self.gone(k)) }
    pub fn names(&self, kind: usize) -> Vec<String> {
        let two = engines(kind) == 2; let name = |k: usize| match k { LEFT => "Left wing", RIGHT => "Right wing", ENGINE if four(kind) => "Left engines", ENGINE2 if four(kind) => "Right engines", ENGINE if two => "Left engine", ENGINE => "Engine", ENGINE2 => "Right engine", FIN if crate::helo::of(kind).is_some() => "Tail rotor", FIN => "Fin", STICK => "Controls", TANK => "Fuel tank", _ => if AIR[kind].radar > 5. { "Radar" } else { "Nose" } };
        let mut v: Vec<String> = self.fire.gt(&0.).then(|| "Fire".into()).into_iter().collect(); v.extend((0..8).filter(|k| self.part[*k] >= 0.15).map(|k| format!("{} {}", name(k), if self.gone(k) { "gone" } else if self.part[k] >= 0.5 { "bad" } else { "hit" }))); v
    }
}
/// What the pilot hears when a part gets worse.
fn word(kind: usize, k: usize, gone: bool) -> &'static str {
    let two = engines(kind) == 2; match (k, gone) { (LEFT, true) => "The end of the left wing is gone! Hold the stick right and pull gently.", (LEFT, _) => "The left wing is badly hit.", (RIGHT, true) => "The end of the right wing is gone! Hold the stick left and pull gently.", (RIGHT, _) => "The right wing is badly hit.", (ENGINE, true) if four(kind) => "Both engines on the left are out. Hold her straight and lose height slowly.", (ENGINE2, true) if four(kind) => "Both engines on the right are out. Hold her straight and lose height slowly.", (ENGINE, _) if four(kind) => "An engine on the left has stopped. She flies well on three.", (ENGINE2, _) if four(kind) => "An engine on the right has stopped. She flies well on three.", (ENGINE, true) if two => "The left engine is out. Hold her straight, she still flies.", (ENGINE2, true) => "The right engine is out. Hold her straight, she still flies.", (ENGINE, true) => "The engine is out! Glide for a runway, or get out.", (ENGINE, _) if two => "The left engine is losing power.", (ENGINE2, _) => "The right engine is losing power.", (ENGINE, _) => "The engine is losing power.",
        (FIN, true) => "Half the fin is gone. The nose will wander.", (FIN, _) => "The fin is badly hit.", (STICK, true) => "The controls are nearly gone. Fly her gently.", (STICK, _) => "The controls feel slack.", (TANK, _) => "Fuel is streaming out. Get home while there is some left.", (_, true) if AIR[kind].radar > 5. => "The radar is dead.", _ => "Hits in the nose." }
}
impl Jet {
    /// Parts for a hit at `at`, metres right, up and ahead of the middle. `luck` is three numbers from 0 to 1. Gives back what changed for the worse.
    pub(crate) fn strike(&mut self, at: Vec3, by: f32, luck: [f32; 3]) -> Vec<(usize, bool)> {
        let kind = self.kind; let near = |k: usize| if k == ENGINE2 && engines(kind) == 1 { 0. } else { 1. / (at.distance_squared(spot(kind, k)) + half(kind).powi(2) * 0.05).powf(1.5) };
        let pick = |luck: f32, not: usize| { let mut left = luck * (0..8).filter(|k| *k != not).map(near).sum::<f32>(); (0..8).filter(|k| *k != not).find(|k| { left -= near(*k); left <= 0. }).unwrap_or(TANK) };
        let first = pick(luck[0], 9); let mut news = vec![]; let blast = by > 40.; for (k, by) in [(first, by), (pick(luck[1], first), if blast { by * 0.3 } else { 0. })] { let was = self.harm.part[k]; let now = (was + by / HOLDS[k]).min(1.); self.harm.part[k] = now; if now >= 1. && was < 1. { news.push((k, true)) } else if now >= 0.5 && was < 0.5 { news.push((k, false)) } }
        // the Japanese aircraft of 1943 had tanks without a skin that closes itself
        let raw = matches!(kind, 34..=36 | 148 | 149 | 156 | 160 | 161); let odds = match first { TANK => if raw { 0.3 } else { 0.07 }, ENGINE | ENGINE2 => 0.08, _ => 0. } * if blast { 3. } else { 1. }; if luck[2] < odds { self.harm.fire = 25. }
        news
    }
    /// What goes on by itself: leaks, a fire, an engine that runs without oil.
    fn suffer(&mut self, dt: f32) {
        let h = &mut self.harm; if *h == Harm::default() { return } let air = &AIR[self.kind]; if h.part[TANK] > 0.1 { self.fuel = (self.fuel - h.part[TANK] * air.inside * 0.002 * dt).max(0.); if air.prop && !matches!(self.kind, 34..=36 | 148 | 149 | 156 | 160 | 161) && h.part[TANK] < 0.6 { h.part[TANK] = (h.part[TANK] - dt * 0.01).max(0.) } }
        for k in [ENGINE, ENGINE2] { if h.part[k] > 0.5 && h.part[k] < 1. && self.spool > 0.75 && !four(self.kind) { h.part[k] = (h.part[k] + dt * 0.004).min(1.) } }
        if h.fire > 0. { h.fire -= dt * if self.power < 0.3 || self.vel.length() > 170. && self.f.z < -0.3 { 4. } else { 1. }; self.hp -= dt * 1.1 }      // an idle engine or a fast dive puts it out
    }
}
impl Fight {
    /// A little of the air round the aircraft where a shot that passes at `b` comes closest, from its own point of view.
    pub(crate) fn wound(&self, k: usize, b: Vec3, step: Vec3) -> Vec3 { let Some(j) = self.jets.get(k) else { return Vec3::ZERO }; let (d, v) = (b - j.pos, step); let t = (-d.dot(v) / v.length_squared().max(1e-6)).clamp(0., 1.); j.axes(d + v * t - v.normalize_or_zero() * half(j.kind) * 0.7) }
    /// The wounded: they smoke and leak, burn, and lose what no longer holds.
    pub(crate) fn wounds(&mut self, dt: f32) {
        for i in 0..self.jets.len() { let j = &mut self.jets[i]; if j.dead { continue } let mine = !j.guest && (i == 0 || self.role != Role::Guest); if mine { j.suffer(dt) } let code = j.harm.code(); let lost = code & !j.torn; j.torn = code; if code == 0 { continue }
            let (h, kind, p) = (j.harm, j.kind, j.pos); let at = |k: usize| { let s = spot(kind, k); p + j.r * s.x + j.u * s.y + j.f * (s.z - half(kind) * 0.6) };
            // whole octets only: three bits that are all set, and were not before
            for k in [LEFT, RIGHT, FIN] { let m = 7 << (k * 3); if code & m == m && lost & m != 0 { let out = j.axes(at(k) - p); self.chunks.push(Chunk { pos: p, vel: j.vel * 0.8 + j.r * out.x.signum() * 6. + j.u * 5., f: j.f, u: j.u, kind, paint: j.paint, code: -((7 << (k * 3)) as f32), t: 0. }) } }
            let mut air = vec![]; for k in [ENGINE, ENGINE2] { if h.part[k] >= 0.5 { air.push((at(k), 0.9 + h.part[k], 0.2)) } } if h.part[TANK] > 0.1 { air.push((at(TANK), 0.5, 0.)) } if h.fire > 0. { air.extend([(at(if h.part[ENGINE2] > h.part[ENGINE] { ENGINE2 } else { ENGINE }), 1.6, 1.); 2]) }
            if self.role != Role::Host && p.distance(self.jets[0].pos) < 9000. { for (q, r, hot) in air { if self.chance(dt * 22.) { self.trail(q, r, hot) } } }
            if mine && i > 0 && self.jets[i].big.is_none() && (self.jets[i].hp <= 0. || self.jets[i].harm.push(kind) == [0., 0.] && !self.jets[i].ground) { self.lose(i, "Shot down", self.jets[i].by) } else if i == 0 && self.jets[0].hp <= 0. && self.doom.is_none() { self.fall("Burned out") }
        }
        for c in &mut self.chunks { c.t += dt; c.vel -= (Vec3::Z * 9.81 + c.vel * 0.35) * dt; c.pos += c.vel * dt; let (s, k) = (dt * 2.6).sin_cos(); let r = c.f.cross(c.u); let u = c.u * k + r * s; let (s, k) = (dt * 1.7).sin_cos(); (c.f, c.u) = ((c.f * k + u * s).normalize(), (u * k - c.f * s).normalize()) } self.chunks.retain(|c| c.t < 9. && c.pos.z > 0.)
    }
    pub(crate) fn tell_harm(&mut self, k: usize, news: &[(usize, bool)]) {
        let kind = self.jets[k].kind; for (part, gone) in news { if k == 0 { self.say(word(kind, *part, *gone)) } else if let (Some(n), true) = (self.jets[k].lead, *gone && *part < STICK) { self.tell(self.jets[k].boss, &format!("{}: I am hit, but she still flies.", crate::wing::NAMES[n.min(2)])); break } }
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::country, sim::Ctl};
    fn jet(kind: usize, v: f32) -> Jet { let mut j = Jet::new(vec3(0., 0., 3000.), 0., v, false); (j.kind, j.easy) = (kind, false); j.stores = [0; crate::sim::SLOTS]; j.fuel = AIR[kind].inside * 0.5; j }
    #[test] fn a_code_keeps_what_matters() { for c in [0u32, 7, 0o7700, 0o70000007, (1 << 24) | 0o123] { assert_eq!(Harm::from(c).code(), c) } assert!(Harm::from(0o70).gone(RIGHT) && !Harm::from(0o60).gone(RIGHT)) }
    /// Hits from the left go into the left side, and one missile seldom takes everything.
    #[test] fn a_hit_lands_where_it_came_from() {
        for kind in 0..AIR.len() { let mut sum = [0f32; 8]; for i in 0..200 { let mut j = jet(kind, 200.); let r = |k: f32| (i as f32 * k).fract(); j.strike(vec3(-half(kind) * 0.7, 0., 0.), 20., [r(0.618), r(0.37), 1.]); for k in 0..8 { sum[k] += j.harm.part[k] } } assert!(sum[LEFT] > sum[RIGHT] * 4. && sum[LEFT] > 20., "{}: {sum:?}", AIR[kind].name); if engines(kind) == 1 { assert_eq!(sum[ENGINE2], 0.) } }
    }
    /// With the end of a wing gone it rolls over by itself, and a hand on the stick still holds it.
    #[test] fn half_a_wing_still_flies() {
        for kind in [0, 6, 27, 37, 47, 67, 99] { let v = if AIR[kind].prop { 120. } else { 220. }; let run = |hold: bool| { let mut j = jet(kind, v); j.harm.part[LEFT] = 1.; let mut worst = 0f32; for _ in 0..60 * 12 { let bank = (-j.r.z).atan2(j.u.z); let roll = if hold { (j.harm.list(j.g) - bank * 1.5).clamp(-1., 1.) } else { 0. }; assert!(j.step(&Ctl { roll, power: 0.89, ..Default::default() }, country(), &[], 1. / 60.).is_none()); worst = worst.max(bank.abs()) } (worst, j.pos.z) }; let (held, z) = run(true); let (free, _) = run(false); assert!(held < 0.4 && z > 2600. && free > 1., "{}: held {held} at {z}, free {free}", AIR[kind].name) }
    }
    /// Two engines, one of them out: it keeps its height. One engine, out: it glides.
    #[test] fn one_engine_brings_it_home() {
        for kind in [0, 2, 6, 7, 33, 43, 53] { for part in [ENGINE, ENGINE2] { let v = if AIR[kind].prop { 95. } else { 200. }; let mut j = jet(kind, v); j.fuel *= 0.6; j.harm.part[part] = 1.; for _ in 0..60 * 60 { let bank = (-j.r.z).atan2(j.u.z); let b = j.vel.normalize().dot(j.r); assert!(j.step(&Ctl { roll: (-bank * 1.5).clamp(-1., 1.), yaw: (b * 8.).clamp(-1., 1.), power: 1., ..Default::default() }, country(), &[], 1. / 60.).is_none()) } assert!(j.pos.z > 2700. && j.speed() > v * 0.6, "{}: {:.0} m, {:.0} m/s", AIR[kind].name, j.pos.z, j.speed()) } }
        let mut j = jet(4, 200.); j.harm.part[ENGINE] = 1.; for _ in 0..60 * 30 { j.step(&Ctl { power: 1., ..Default::default() }, country(), &[], 1. / 60.); } assert!(j.speed() < 170.);
    }
    #[test] fn fires_go_out_and_tanks_run_dry() {
        let burn = |power: f32| { let mut j = jet(0, 200.); j.harm.fire = 25.; j.power = power; let mut t = 0.; while j.harm.fire > 0. { j.suffer(0.1); t += 0.1 } (t, j.hp) }; let (long, a) = burn(1.); let (short, b) = burn(0.); assert!(long > 20. && short < 8. && b > a && a > 60., "{long} {a} {short} {b}");
        let mut j = jet(0, 200.); let full = j.fuel; j.harm.part[TANK] = 1.; for _ in 0..60 { j.suffer(1.) } assert!(j.fuel < full * 0.85 && j.fuel > 0.);
    }
}

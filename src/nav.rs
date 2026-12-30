//! Finding the way in 1943: a wind that moves everything in the air, a place on the chart that is only worked out from compass, airspeed and clock, and a homing signal that tells the direction from home by a letter in Morse.
use crate::{land::{here, smooth, Base}, sim::{homes, Fight, Role}};
use macroquad::math::{vec2, Vec2, Vec3};

/// Letters that are easy to tell apart by ear, one for each twelfth of the circle round a station.
const LETTERS: [(char, &str); 12] = [('A', ".-"), ('D', "-.."), ('F', "..-."), ('G', "--."), ('K', "-.-"), ('L', ".-.."), ('M', "--"), ('N', "-."), ('R', ".-."), ('S', "..."), ('U', "..-"), ('W', ".--")];
const EVERY: f32 = 120.;            // seconds between two dots on the chart
/// What the pilot believes: where, how many metres that may be wrong, and the dots so far. `task` is where the target was last reported.
#[derive(Default)]
pub struct Nav { pub at: Vec2, pub off: f32, pub trail: Vec<Vec2>, pub task: Vec2, dot: f32, pub(crate) look: f32, report: f32, told: bool }

/// What the wind does to anything in the air, in m/s. It turns and freshens through the day and dies away near the ground. Everyone in a shared war works out the same one from the clock.
pub fn wind(clock: f32, z: f32) -> Vec3 { if !here().props() { return Vec3::ZERO } let t = clock * std::f32::consts::TAU / 1440.; let a = -0.8 + 0.8 * (t * 2. + 0.6).sin() + 0.4 * (t * 5.).sin(); (Vec2::from_angle(a) * (6. + 2.5 * (t * 3. + 1.).sin()) * smooth(20., 600., z)).extend(0.) }
/// What the weather officer said about it: near enough, never right.
fn forecast(f: &Fight, z: f32) -> Vec2 { let bit = |n: u32| (f.seed.wrapping_mul(2654435761).rotate_left(n) % 1000) as f32 / 500. - 1.; let w = wind(660., z).truncate(); Vec2::from_angle(bit(3) * 0.4).rotate(w) * (1. + bit(17) * 0.3) }
fn from(v: Vec2) -> f32 { ((-v.x).atan2(-v.y).to_degrees() / 10.).round().rem_euclid(36.) * 10. }

impl Fight {
    /// Whether the player has to find the way alone.
    pub fn lost(&self) -> bool { here().props() && !self.shown && !self.room }
    /// Where the charts put the player.
    pub fn believed(&self) -> Vec2 { if self.lost() { self.nav.at } else { self.seat.map_or(self.jets[0].pos, |s| s.pos).truncate() } }
    pub fn weather(&self) -> String { let w = forecast(self, 2000.); format!("Wind from {:03.0}, {:.0} knots", from(w), w.length() * crate::sim::KT) }
    /// The steering point and the way there from where the charts put the player. A target stands where it was last reported.
    pub fn onward(&self) -> (&'static str, Vec2) { let (n, p) = self.steer(); (n, p.truncate() - self.believed()) }
    pub(crate) fn told(&self, name: &str, p: Vec3) -> Vec3 { if name == "TGT" && self.lost() { self.nav.task.extend(p.z) } else { p } }
    /// Whether the charts can show a target: in such a war only what does not move.
    pub fn charted(&self, q: &crate::sim::Target) -> bool { !q.kind.sub() && (q.post.is_none_or(|p| crate::deck::red(p.0) == self.red()) || !here().midway() || self.seen[self.red() as usize] > 0.) && (!self.lost() || !q.kind.ship() && q.drive == 0.) }
    /// Keep the guess up to date.
    pub(crate) fn navigate(&mut self, dt: f32) {
        if !here().props() || self.role == Role::Host { return } let t = self.t; let j = &self.jets[0]; let p = j.pos.truncate();
        if t > self.nav.report || self.nav.task == Vec2::ZERO { let p = self.steer_to(0).1.truncate(); self.nav.task = self.orders.first().filter(|o| !o.closed && (o.task.duty == crate::war::Duty::Fleet || o.task.duty == crate::war::Duty::Defend && !crate::war::escorts(self.red()))).map(|o| o.task.at()).filter(|a| a.distance(p) > 40000.).unwrap_or(p); /* a raid is met where it is going, not where it takes off */ self.nav.report = t + 600. }
        if j.ground || j.dead { self.nav = Nav { at: p, dot: t + EVERY, task: self.nav.task, report: self.nav.report, told: self.nav.told, ..Default::default() }; if !self.nav.told && t > 4. { self.nav.told = true; let s = format!("Weather: {}.", self.weather().replacen('W', "w", 1)); self.say(&s) } return }
        if self.nav.trail.is_empty() && self.nav.at == Vec2::ZERO { self.nav.at = p }
        // in a hard turn nobody reads a compass
        let wild = j.g > 2.2 || j.g < 0.2; let v = (j.vel.truncate() + forecast(self, j.pos.z)) * if wild { 0.75 } else { 1. }; self.nav.at += v * dt; self.nav.off += dt * if wild { 25. } else { 3.2 };
        if t > self.nav.look { self.nav.look = t + 8.; if self.nav.off > 500. && self.landmark() { self.nav.at = p; self.nav.off = 250. } }
        if t > self.nav.dot { self.nav.dot = t + EVERY; let at = self.nav.at; self.nav.trail.push(at); if self.nav.trail.len() > 60 { self.nav.trail.remove(0); } }
    }
    /// Something below that is on the chart and that the pilot can see: a field, a town or the own ship.
    fn landmark(&self) -> bool {
        let p = self.jets[0].pos; let far = (p.z * 9.).clamp(2500., 14000.) * self.sky.sight.min(1.) * if self.night { 0.3 } else { 1. };
        here().bases.iter().map(|b| b.at).chain(here().cities.iter().map(|c| c.at)).chain(self.decks.iter().map(|d| d.pos.truncate())).any(|q| { let q = self.land.ground(q.x, q.y) + Vec3::Z * 20.; q.distance(p) < far && !self.sky.hides(p, q) && self.land.sees(p, q) })
    }
    /// The station listened to: the nearest home field or ship, whichever the steering is set to.
    fn station(&self) -> Option<(&'static str, Vec2)> { if !matches!(self.way, 1 | 2) { return None } let s = self.steer_to(self.way); Some((s.2, s.1.truncate())) }
    /// How well a station is heard, 0 to 1. The signal goes in a straight line, so height decides.
    fn heard(&self, at: Vec2) -> f32 { let p = self.jets[0].pos; (1. - at.distance(p.truncate()) / (4120. * (p.z.max(0.).sqrt() + 7.)).min(330000.)).max(0.) }
    pub(crate) fn letter(&self, k: usize) -> (char, &'static str) { LETTERS[(k * 5 + self.seed as usize) % 12] }
    /// The homing signal: the letter with its dots and dashes, and how strong it is.
    pub fn homing(&self) -> Option<(char, &'static str, f32)> { let (_, at) = self.station().filter(|_| (here().pac() || here().kor()) && !self.jets[0].ground && !self.red())?; let v = self.heard(at); let d = self.jets[0].pos.truncate() - at; let l = self.letter(((d.x.atan2(d.y).to_degrees() / 30.).round() as i32).rem_euclid(12) as usize); (v > 0.02).then_some((l.0, l.1, v)) }
    /// The receiver in words. The Japanese set has a loop aerial instead and only tells the side the station is on.
    pub fn receiver(&self) -> Option<String> {
        let (name, at) = self.station().filter(|_| self.lost() && !self.jets[0].ground)?; let v = self.heard(at); let name = name.split_once('-').map_or(name, |n| n.1.split_once(' ').map_or(n.1, |n| n.1)); let how = if v > 0.45 { "loud" } else if v > 0.15 { "clear" } else { "faint" };
        Some(if v <= 0.02 { format!("{name}: no signal. Climb") } else if self.red() { let d = at - self.jets[0].pos.truncate(); let a = (d.x.atan2(d.y).to_degrees() - self.jets[0].heading() + 540.).rem_euclid(360.) - 180.; format!("{name}: {}, {how}", if a.abs() < 12. { "ahead" } else if a.abs() > 160. { "behind" } else if a > 0. { "to the right" } else { "to the left" }) } else { let (c, code, _) = self.homing()?; format!("{name}: {c}  {code}  {how}") })
    }
    /// What a field or a ship can tell a lost pilot: roughly where to steer, if it hears them.
    pub(crate) fn talk_home(&self, name: &str, at: Vec2) -> Option<String> {
        if !self.lost() { return None } let d = at - self.jets[0].pos.truncate(); if d.length() < 6000. { return None } if self.heard(at) <= 0.02 { return Some("No answer. You are too low or too far away.".into()) }
        Some(format!("{name}: we hear you. Steer about {:03.0}.", (d.x.atan2(d.y).to_degrees() / 10.).round().rem_euclid(36.) * 10.))
    }
    /// Where the pencil line on the chart begins.
    pub fn base_line(&self) -> Vec2 { let at = self.nav.trail.first().copied().unwrap_or(self.nav.at); let b = homes(self.red()).iter().min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at))).map_or(at, |b: &Base| b.at); let d = self.decks.iter().filter(|d| self.jets[0].naval() && d.red == self.red()).map(|d| d.pos.truncate()); d.chain([b]).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))).unwrap_or(vec2(0., 0.)) }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::go, pacific::*, sim::{loads, Ctl, Jet, Mission}};
    /// Out over the sea on one course for `secs`.
    fn cruise(seed: u32, secs: f32) -> Fight { let mut f = Fight::plan(Mission::Free, false, seed, 0, loads(F4U)[0].1, 1).flying(F4U); f.jets.truncate(1); f.targets.clear(); f.flew = true; let p = here().at(154.0, -9.0); let mut j = Jet::new(p.extend(2500.), 0.4, 120., false); j.kind = F4U; f.jets[0] = j; f.nav.at = p; let t = f.t + secs; while f.t < t { let at = f.jets[0].pos; let mut j = Jet::new(at, 0.4, 120., false); j.kind = F4U; f.jets[0] = j; f.step(Ctl { power: 0.7, ..Default::default() }, 0.05) } f }
    #[test] fn the_guess_drifts_and_is_put_right() { go("pacific43"); let mut inside = 0; for seed in 1..13 { let mut f = cruise(seed * 97, 600.); let e = f.nav.at.distance(f.jets[0].pos.truncate()); assert!(e < 5000. && f.nav.trail.len() >= 4, "{seed}: {e} m off, {} dots", f.nav.trail.len()); inside += (e < f.nav.off) as i32; assert!(f.lost() && f.believed() == f.nav.at);
            let b = here().bases[1].at; f.jets[0] = Jet::new((b + vec2(3000., 0.)).extend(1500.), 0., 120., false); f.sky.sight = 1.; f.night = false; f.nav.look = 0.; f.step(Ctl::default(), 0.02); assert!(f.nav.off < 300. && f.nav.at.distance(f.jets[0].pos.truncate()) < 50.) } assert!(inside >= 9, "the circle was right {inside} times of 12");
        let hard = |g: f32| { let mut f = cruise(5, 0.1); f.nav.look = 1e9; f.jets[0].g = g; let was = f.nav.off; for _ in 0..100 { f.navigate(0.05) } f.nav.off - was }; assert!(hard(4.) > 3. * hard(1.)) }
    #[test] fn the_wind_is_the_same_for_all_and_dies_at_the_ground() { go("pacific43"); for h in 0..24 { let w = wind(h as f32 * 60., 2000.).length(); assert!((3. ..9.).contains(&w)); assert!(wind(h as f32 * 60., 10.).length() == 0.) } go("taiwan"); assert!(wind(600., 2000.) == Vec3::ZERO) }
    #[test] fn the_letter_tells_the_direction() { go("pacific43"); let mut f = cruise(9, 0.1); f.way = 1; let b = f.steer_to(1).1.truncate(); let mut seen = std::collections::HashSet::new(); for k in 0..12 { let a = (k as f32 * 30.).to_radians(); f.jets[0].pos = (b + vec2(a.sin(), a.cos()) * 9000.).extend(1500.); if f.steer_to(1).1.truncate() == b { let (c, code, v) = f.homing().unwrap(); assert!(v > 0.8 && !code.is_empty()); assert!(seen.insert(c)) } } assert!(seen.len() > 9);
        f.jets[0].pos = (b + vec2(-90000., -90000.)).extend(60.); f.way = 1; assert!(f.receiver().unwrap().contains("no signal")); f.jets[0].pos.z = 3500.; assert!(!f.receiver().unwrap().contains("no signal")); assert!(f.talk_home("Munda tower", b).unwrap().contains("Steer about")); f.shown = true; assert!(f.receiver().is_none() && f.talk_home("Munda tower", b).is_none()) }
}

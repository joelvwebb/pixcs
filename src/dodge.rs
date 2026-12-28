//! Missiles on their way to you: how long you have, which way to turn, who tells you, and how well a decoy or a turn works.
use crate::{rio::mate, sim::{Fight, Jet, Missile, Role}};
use macroquad::math::Vec3;

/// The missile alarm's memory: how many are coming, whether the last call was made, and how long the sky has been clear.
#[derive(Default, Clone)]
pub struct Alarm { count: usize, last: bool, clear: f32, hp: f32 }
/// The nearest missile on its way to you.
pub struct Shot { pub pos: Vec3, pub radar: bool, pub secs: f32 }

/// Speed of a jet towards a point, as a part of its whole speed: 1 is head on, 0 is side on.
fn towards(j: &Jet, p: Vec3) -> f32 { (p - j.pos).normalize_or_zero().dot(j.vel.normalize_or_zero()) }
/// How likely one flare is to draw a heat seeker away: best with the engine cooled down and the missile in front, worst with the burner lit.
pub(crate) fn flare(j: &Jet, m: Option<&Missile>) -> f32 { (if j.spool > 0.92 { 0.05 } else if j.spool < 0.55 { 0.18 } else { 0.12 }) + if m.is_some_and(|m| towards(j, m.pos) > 0.2) { 0.04 } else { 0. } }
/// The same for a bundle of chaff: best side on, and better still with the missile looking down at the ground behind you.
pub(crate) fn chaff(j: &Jet, m: Option<&Missile>) -> f32 { match m { Some(m) if towards(j, m.pos).abs() < 0.4 => if m.pos.z > j.pos.z + 150. { 0.21 } else { 0.16 }, _ => 0.05 } }
/// The most one decoy can do. The server holds everyone to it.
pub(crate) const MOST: f32 = 0.22;
/// The chance per second that a radar missile loses a jet flying across its path, which looks no faster than the ground behind it.
pub(crate) fn notch(j: &Jet, m: &Missile) -> f32 { if !m.radar || !(1200. ..8000.).contains(&m.pos.distance(j.pos)) || towards(j, m.pos).abs() > 0.17 { 0. } else if m.pos.z > j.pos.z + 150. { 0.1 } else { 0.025 } }

impl Fight {
    pub fn shot(&self) -> Option<Shot> {
        let j = &self.jets[0]; let m = self.incoming(0)?; let d = j.pos - m.pos; let secs = d.length() / (m.vel - j.vel).dot(d.normalize_or_zero()).max(60.); (secs < 40.).then_some(Shot { pos: m.pos, radar: m.radar, secs })
    }
    /// What the red line at the top says.
    pub fn duck(&self) -> Option<String> { let s = self.shot()?; let turn = self.turn(s.pos, s.radar); Some(format!("{} missile, {}, {:.0} s! {}, {}.", if s.radar { "Radar" } else { "Heat" }, self.clock_of(s.pos), s.secs.max(1.), turn, if s.radar { "hold C" } else if self.jets[0].spool > 0.92 { "burner off, hold F" } else { "hold F" })) }
    /// Someone calls each new missile, once more when it is close, and says when it is gone: the crew behind you, or a wingman who is near.
    pub(crate) fn alarm(&mut self, dt: f32) {
        if self.role == Role::Host || self.jets[0].dead || self.jets[0].ground || self.seat.is_some() || self.over.is_some() { self.alarm = Alarm::default(); return }
        let near = self.shot(); let n = if near.is_some() { self.missiles.iter().filter(|m| m.target == Some(0) && m.enemy != self.jets[0].enemy).count() } else { 0 }; let hp = self.jets[0].hp; let was = self.alarm.clone(); if was.count == 0 && n == 0 { return }
        let who = mate(self.jets[0].make()).map(String::from).or_else(|| { let me = &self.jets[0]; self.friends().map(|i| &self.jets[i]).find(|j| j.boss == 0 && j.lead.is_some() && j.pos.distance(me.pos) < 7000.).map(|j| crate::wing::NAMES[j.lead.unwrap().min(crate::wing::WING)].into()) });
        let Some(s) = near else { self.alarm.clear += dt; if self.alarm.clear > 0.6 { self.alarm = Alarm::default(); if hp >= was.hp { self.dodged += 1; let t = if self.jets[0].hp < 50. { "That one missed. You are smoking, go home." } else { "You beat it. Find your speed again." }; match who { Some(w) => self.say(&format!("{w}: {t}")), None => self.say("Missile is gone.") } } } return };
        self.alarm.clear = 0.; if was.count == 0 { self.alarm.hp = hp } self.alarm.count = n; let Some(who) = who else { return };
        if n > was.count { self.alarm.last = s.secs < 3.5; let t = format!("{who}: {}! {}! {}!", if s.radar { "Missile" } else { "Heat missile" }, self.clock_of(s.pos), self.turn(s.pos, s.radar)); self.say(&t) }
        else if s.secs < 3. && !was.last { self.alarm.last = true; self.say(&format!("{who}: {} Pull!", if s.radar { "Chaff, chaff!" } else { "Flares, flares!" })) }
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::{Arm, Ctl, Mission}; use macroquad::math::vec3;
    fn f(make: usize, seed: u32) -> Fight { let mut f = Fight::new(Mission::Demo, false, seed); f.jets.truncate(1); let mut j = Jet::new(vec3(0., 0., 2500.), 0., 240., false); j.kind = make; f.jets[0] = j; f.flew = true; f.cleared = true; f }
    fn shoot(f: &mut Fight, at: Vec3, radar: bool) { let v = (f.jets[0].pos - at).normalize() * 700.; f.missiles.push(Missile { pos: at, vel: v, target: Some(0), mark: None, arm: if radar { Arm::Aim120 } else { Arm::Aim9 }, t: 3., enemy: true, radar, by: None, from: usize::MAX }) }
    #[test] fn the_warning_says_where_and_when() {
        let mut g = f(0, 3); assert!(g.duck().is_none()); shoot(&mut g, vec3(6000., 0., 2500.), true); let s = g.duck().unwrap(); assert!(s.starts_with("Radar missile, 3 o'clock, 9 s! Hold it there, hold C"), "{s}"); g.missiles.clear(); shoot(&mut g, vec3(-2000., -2000., 2500.), false); let s = g.duck().unwrap(); assert!(s.starts_with("Heat missile, 8 o'clock") && s.contains("Break left"), "{s}");
    }
    #[test] fn the_crew_calls_a_missile_until_it_is_gone() {
        let mut g = f(5, 3); shoot(&mut g, vec3(0., 7000., 2500.), true); for _ in 0..240 { g.step(Ctl { power: 0.8, ..Default::default() }, 1. / 60.) } let heard = |g: &Fight, s: &str| g.radio.iter().any(|r| r.1.contains(s)); assert!(heard(&g, "RIO: Missile! 12 o'clock! Break "), "{:?}", g.radio); g.missiles.iter_mut().for_each(|m| m.target = None); for _ in 0..60 { g.step(Ctl { power: 0.8, ..Default::default() }, 1. / 60.) } assert!(heard(&g, "You beat it"), "{:?}", g.radio);
        let mut g = f(12, 3); shoot(&mut g, vec3(0., 7000., 2500.), true); for _ in 0..60 { g.step(Ctl::default(), 1. / 60.) } assert!(!g.radio.iter().any(|r| r.1.contains("12 o'clock")), "nobody sits behind an A-4 pilot: {:?}", g.radio);
    }
    /// Flying across the path of a radar missile helps, more so down low, even without chaff. Being cold helps against heat.
    #[test] fn good_flying_counts() {
        let j = |spool| { let mut j = Jet::new(vec3(0., 0., 3000.), 0., 240., false); j.spool = spool; j }; assert!(flare(&j(0.3), None) > flare(&j(0.8), None) && flare(&j(0.8), None) > flare(&j(1.), None));
        let mut hits = [0; 3]; for k in 0..3 { for s in 0..60u32 { let mut g = f(0, s * 7919 + 3); g.jets[0].hp = 1.; let high = if k == 2 { 4500. } else { 2000. }; let a = s as f32; shoot(&mut g, vec3(a.sin() * 9000., a.cos() * 9000., high), true); while g.t < 25. && !g.missiles.is_empty() { let c = if k == 0 { Ctl { power: 0.8, ..Default::default() } } else { let n = (g.missiles[0].pos - g.jets[0].pos).normalize(); let v = g.jets[0].vel; Ctl { power: 0.85, ..g.chase(0, v - n * v.dot(n), 1.) } }; g.step(c, 1. / 60.) } hits[k] += (g.jets[0].dead || g.doom.is_some()) as i32 } }
        println!("radar hits of 60, no chaff: straight {}, across {}, across and below {}", hits[0], hits[1], hits[2]); assert!(hits[0] > 50 && hits[1] <= hits[0] && hits[2] < hits[1] && hits[2] > 10, "{hits:?}");
    }
    #[test] fn odds_stay_within_what_the_server_takes() { for spool in [0.2, 0.7, 1.] { for x in [-3000., 0., 3000.] { for y in [-3000., 1., 3000.] { let mut g = f(0, 1); g.jets[0].spool = spool; shoot(&mut g, vec3(x, y, 4000.), true); let m = g.incoming(0); assert!(flare(&g.jets[0], m) <= MOST && chaff(&g.jets[0], m) <= MOST) } } } }
}

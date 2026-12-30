//! Starting and stopping the player's own engine on a parking place. The people round the aircraft while that goes on are in crew.rs.
//! Aircraft of the computer and of other players always count as running: only the eye of the pilot who sits in it needs more.
use crate::sim::{Ctl, Fight, Jet, AIR};
use macroquad::math::{vec2, Vec2, Vec3};

/// Where the aircraft stood when its pilot climbed in. The ground crew stays here.
#[derive(Clone)]
pub struct Stand { pub deck: Option<usize>, pub at: Vec2, pub f: Vec2, /// Directors along the yellow line of a deck: where each stands and the turn that is theirs.
    pub posts: Vec<(Vec2, Vec2)>, /// When the engine ran, by the clock of the flight.
    pub lit: Option<f32> }
/// Seconds from the switch to a running engine.
fn takes(kind: usize) -> f32 { if AIR[kind].prop { 7. } else if crate::helo::of(kind).is_some() { 11. } else { 13. } }
/// Aircraft of the days before an auxiliary power unit or a battery start: a cart beside them gives current or air.
pub fn cart(kind: usize) -> bool { let a = &AIR[kind]; crate::helo::of(kind).is_none() && !a.rocket && (a.old || ["F-104", "CF-104", "F-4", "F-5", "CF-5", "F-105", "F-100", "CF-101", "F-8", "A-4", "A-7", "A-6", "B-52", "Vulcan", "MiG-21", "MiG-19", "Mirage"].iter().any(|n| a.name.starts_with(n))) }

impl Jet {
    /// One moment of the starter. Until the engine runs the throttle does nothing.
    pub(crate) fn crank(&mut self, c: Ctl, dt: f32) -> Ctl {
        if self.turning && self.fuel > 0. { self.lit = (self.lit + dt / takes(self.kind)).min(1.) } else if !self.turning { self.lit = (self.lit - dt / 7.).max(0.) }
        if self.lit < 1. { Ctl { power: 0., ..c } } else { c }
    }
    /// Where the propeller stands while it is not up to speed.
    pub fn swung(&self) -> Option<f32> { (self.lit < 1.).then(|| 0.4 + 70. * self.lit * self.lit) }
    /// Whether the screens and lamps have current.
    pub fn powered(&self) -> bool { self.lit > 0.22 }
}
impl Fight {
    /// Climbing in: on a parking place everything is off, unless the player wants it running. Anywhere else the engine runs already.
    pub fn climb_in(&mut self, running: bool) {
        self.stand = None; if self.jets[0].cat.is_some() || !self.still() || !self.jets[0].rotor() && self.parked().is_none() { return }
        let j = &self.jets[0]; let deck = self.decks.iter().position(|d| d.over(j.pos)); let local = |p: Vec3| deck.map_or(p.truncate(), |k| self.decks[k].local(p)); let at = local(j.pos); let f = (local(j.pos + j.f * 10.) - at).normalize_or(Vec2::Y);
        let posts = if deck.is_some() { let way: Vec<Vec2> = self.taxi().into_iter().map(local).collect(); way.windows(2).map(|w| { let d = (w[1] - w[0]).normalize_or(Vec2::Y); (w[1] + d * 13. - vec2(d.y, -d.x) * 7., w[1]) }).collect() } else { vec![] };
        self.stand = Some(Stand { deck, at, f, posts, lit: running.then_some(-99.) }); if !running { let j = &mut self.jets[0]; (j.lit, j.turning, j.spool, j.power) = (0., false, 0., 0.) }
    }
    /// The switch. Gives back what to tell the pilot.
    pub fn engine(&mut self) -> &'static str {
        let still = self.still(); let j = &mut self.jets[0]; if j.turning { if !still { return "The engine stays on until you stand still on the ground." } if j.cat.is_some() { return "Not on the catapult." } j.turning = false; if let Some(s) = &mut self.stand { s.lit = None } return "Engine off." }
        if j.fuel <= 0. { return "No fuel." } j.turning = true; let plug = cart(j.kind); let two = AIR[j.kind].twin; self.say(match (plug, self.jets[0].rotor()) { (true, _) => "Ground crew: power unit is connected. Clear to start.", (_, true) => "Ground crew: rotor is clear. Clear to start.", _ => "Ground crew: all clear. Clear to start." }); if two { "Starting the engines." } else { "Starting the engine." }
    }
    /// The clock of the start, once a step, for the smoke and the words of the crew.
    pub(crate) fn starting(&mut self) {
        let j = &self.jets[0]; if j.ground && j.lit > 0.3 && j.lit < 0.7 && AIR[j.kind].prop && self.rng.f() < 0.4 { let p = j.pos + j.f * 1.5 + j.u * 0.2; self.smoke(p) }
        if self.jets[0].lit >= 1. && self.stand.as_ref().is_some_and(|s| s.lit.is_none()) { let plug = cart(self.jets[0].kind); let t = self.t; self.stand.as_mut().unwrap().lit = Some(t); self.say(if plug { "Ground crew: good start. Power unit is off and clear. Chocks are out." } else { "Ground crew: good start. Chocks are out." }) }
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::{loads, Mission};
    fn sit(make: usize, start: usize, running: bool) -> Fight { let mut f = Fight::plan(Mission::Free, false, 3, start, loads(make)[0].1, 1).flying(make); f.jets.truncate(1); f.park(start, 1); f.climb_in(running); f }
    fn go(f: &mut Fight, secs: f32, power: f32) { for _ in 0..(secs * 30.) as i32 { let mut c = Ctl { power, ..Default::default() }; f.assist(&mut c); f.step(c, 1. / 30.) } }
    #[test] fn a_parked_engine_waits_for_its_switch() {
        crate::land::go("taiwan"); let field = crate::sim::shore();
        for (make, start) in [(0, 0), (1, field), (4, field)] {
            let mut f = sit(make, start, false); let at = f.jets[0].pos; let fuel = f.jets[0].fuel; go(&mut f, 5., 1.); assert!(f.jets[0].lit == 0. && f.jets[0].spool < 0.01 && f.jets[0].fuel == fuel, "{make} runs by itself"); if start > 0 { assert!(f.jets[0].pos.distance(at) < 0.5) }
            f.engine(); go(&mut f, 3., 1.); assert!(f.jets[0].lit > 0. && f.jets[0].lit < 1. && f.jets[0].power == 0., "{make} starts at once"); go(&mut f, 12., 0.); assert!(f.jets[0].lit == 1. && f.stand.as_ref().unwrap().lit.is_some()); f.engine(); go(&mut f, 9., 0.); assert_eq!(f.jets[0].lit, 0., "{make} does not stop"); f.engine(); go(&mut f, 14., 0.); go(&mut f, 5., 1.); assert!(f.jets[0].spool > 0.8);
            if start > 0 { assert!(f.engine().contains("stand still") && f.jets[0].turning, "{make} was stopped under way") }
        }
        assert_eq!(sit(0, 0, true).jets[0].lit, 1.); let mut f = Fight::plan(Mission::Demo, false, 3, field, loads(0)[0].1, 1); f.jets[0].pos += Vec3::X * 3000.; f.climb_in(false); assert_eq!(f.jets[0].lit, 1., "away from the parking places the engine runs");
    }
    #[test] fn a_helicopter_waits_too() { crate::land::go("taiwan"); let make = crate::helo::FIRST; let start = crate::sim::starts(make).start; let mut f = sit(make, start, false); go(&mut f, 4., 1.); assert!(f.jets[0].spool < 0.05); f.engine(); go(&mut f, 32., 0.); assert!(f.jets[0].lit == 1. && f.jets[0].spool > 0.9, "{}", f.jets[0].spool) }
    #[test] fn only_the_older_aircraft_need_the_cart() { for (n, want) in [("F-104G", true), ("F-4E", true), ("F-105D", true), ("F-16C", false), ("F/A-18C", false), ("A-10A", false), ("UH-60M", false)] { if let Some(k) = (0..AIR.len()).find(|k| AIR[*k].name.starts_with(n)) { assert_eq!(cart(k), want, "{n}") } } }
}

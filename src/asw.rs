//! Submarines and what finds them: sonar on a cable, buoys that listen, the magnetic boom, radar on a periscope, and torpedoes that home.
use crate::{land::{country, here}, sim::{loads, Fight, Kind, Snd, Target, NM}, war::Duty};
use macroquad::math::{vec2, vec3, Vec2, Vec3, Vec3Swizzles};

/// Metres below the surface while it runs, while its periscope is up, and when it knows that it is hunted.
const RUN: f32 = -70.; const PEEK: f32 = -9.; const FLEE: f32 = -150.;
/// How far a sonar on a cable, a buoy, the magnetic boom and a radar notice a submarine.
const DIP: f32 = 9000.; const HEAR: f32 = 3500.; const SMELL: f32 = 450.; const RISER: f32 = 18000.;
/// A contact this sharp can be marked and attacked, in metres.
const SHARP: f32 = 300.;
/// How long a buoy sends, in seconds, and how fast and how long a torpedo runs.
pub const BATTERY: f32 = 3600.; const RUNS: f32 = 22.; const FUEL: f32 = 400.;
/// Where a submarine was heard: the place, how wrong that may be by now in metres, and how old it is in seconds.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Ping { pub at: Vec2, pub blur: f32, pub age: f32 }
#[derive(Clone, Copy)] pub struct Buoy { pub at: Vec2, pub age: f32 }
#[derive(Default)] pub struct Sea { pub buoys: Vec<Buoy>, wait: f32, deep: bool }

/// The wars with submarines.
pub fn deep() -> bool { matches!(here().id, "arctic75" | "arctic30" | "baltic84" | "falklands82" | "taiwan" | "taiwan30" | "korea30" | "bering65" | "bering30") }
fn ears(make: usize) -> u32 { loads(make).iter().map(|l| l.1[20]).max().unwrap_or(0) }
/// Can look for submarines at all: with a sonar on a cable, or with buoys.
pub fn hunts(make: usize) -> bool { ears(make) > 0 }
pub fn drops(make: usize) -> bool { ears(make) > 1 }
/// Its torpedoes find their own way.
pub fn homes(make: usize) -> bool { make >= crate::helo::FIRST }
impl Kind { pub fn sub(self) -> bool { matches!(self, Kind::Sub | Kind::Boat) } }
impl Target {
    /// A submarine is only there for the charts and the sights while somebody hears it well.
    pub fn known(&self) -> bool { !self.kind.sub() || self.ping.is_some_and(|p| p.blur < SHARP) }
}
/// Water without a coast for a good way around.
fn open(p: Vec2) -> bool { let c = country(); c.sea(p.x, p.y) && (0..8).all(|i| { let q = p + Vec2::from_angle(i as f32 * 0.785) * 7000.; c.sea(q.x, q.y) }) }
/// Where a submarine may be reported: off the ships of whoever hunts it. `a` and `b` are rolls.
pub fn place(ships: Vec2, a: f32, b: f32) -> Option<(Vec2, String)> { if !deep() { return None } (0..40).map(|i| Vec2::from_angle((a + i as f32 * 0.137) * std::f32::consts::TAU) * (18000. + b * 14000. + i as f32 * 900.)).find(|d| open(ships + *d)).map(|d| (ships + d, format!("Contact {} of the ships", ["east", "north", "west", "south"][(d.y.atan2(d.x) / 1.5708).round().rem_euclid(4.) as usize]))) }

impl Fight {
    /// One or two boats somewhere around the place where a ship heard something, and a warship that waits further off.
    pub(crate) fn dive(&mut self, p: Vec2, red: bool) {
        let n = 1 + (self.rng.f() < 0.4) as usize; for _ in 0..n { let mut q = p; for _ in 0..9 { let t = p + vec2(self.rng.s(), self.rng.s()) * 5000.; if open(t) { q = t; break } } self.put(q, if red { Kind::Boat } else { Kind::Sub }, true); let h = self.rng.f() * 360.; let t = self.targets.last_mut().unwrap(); (t.pos.z, t.drive, t.heading) = (RUN, 3., h) }
        let a = Vec2::from_angle(self.rng.f() * 6.28) * 14000.; let q = p + a; if open(q) { self.put(q, if red { Kind::Destroyer } else { Kind::Escort }, false); let t = self.targets.last_mut().unwrap(); (t.drive, t.heading) = (6., 90.) }
    }
    /// They creep about, come up for a look every few minutes, and run when somebody pings at them.
    pub(crate) fn lurk(&mut self, dt: f32) {
        let (t, land) = (self.t, self.land); for (k, q) in self.targets.iter_mut().enumerate().filter(|(_, q)| q.kind.sub() && q.hp > 0.) {
            q.track = (q.track - dt).max(0.); let hunted = q.track > 0.; let want = if hunted { FLEE } else if (t + k as f32 * 97.).rem_euclid(420.) < 70. { PEEK } else { RUN }; q.pos.z += (want - q.pos.z).clamp(-1.5 * dt, 1.5 * dt); q.drive = if hunted { 9. } else { 3. };
            let a = q.heading.to_radians(); let far = q.pos.truncate() + vec2(a.sin(), a.cos()) * 2500.; q.heading += dt * if !land.sea(far.x, far.y) { 6. } else if hunted { (t * 0.05 + k as f32).sin() * 3. } else { 0. } }
    }
    /// What the player's own crew hears, twice a second.
    pub(crate) fn listen(&mut self, dt: f32) {
        for b in &mut self.sea.buoys { b.age += dt } self.sea.buoys.retain(|b| b.age < BATTERY);
        for q in &mut self.targets { if let Some(p) = &mut q.ping { p.age += dt; p.blur += 3. * dt; if p.blur > 6000. { q.ping = None } } }
        self.sea.wait -= dt; let j = &self.jets[0]; let make = j.make(); if self.sea.wait > 0. || !hunts(make) || j.dead { return } self.sea.wait = 0.5;
        let (me, f, red, radar) = (j.pos, j.f, self.red(), j.air().radar > 0.); let dips = self.dips(); if dips && !self.sea.deep { self.say("Sonar: the dome is in the water. Hold her still.") } self.sea.deep = dips;
        let (land, buoys) = (self.land, self.sea.buoys.clone()); let mut said = None;
        for q in self.targets.iter_mut().filter(|q| q.kind.sub() && q.hp > 0. && q.kind.blue() == red) {
            let p = q.pos.truncate(); let d = p.distance(me.truncate()); let near: Vec<_> = buoys.iter().filter(|b| b.at.distance(p) < HEAR).collect();
            let new = if drops(make) && d < SMELL && me.z < 200. { Some((p, 60., "Madman, madman! Right below us.")) } else if dips && d < DIP { q.track = q.track.max(90.); Some((p, 120., "Sonar: contact!")) }
                else if radar && q.pos.z > -15. && d < RISER && (p.extend(me.z) - me).normalize_or_zero().dot(f) > 0.3 && land.sees(me, p.extend(3.)) { Some((p, 200., "Radar: a small one that comes and goes. Periscope!")) }
                else if near.len() > 1 { Some((p, 200., "Buoys: two of them hear it. We have a fix.")) } else { near.first().map(|b| (b.at, b.at.distance(p).max(SHARP + 1.), "Buoys: one of them hears something. Drop more around it.")) };
            if let Some((at, blur, s)) = new { let old = q.ping; if old.is_none_or(|o| blur <= o.blur) { q.ping = Some(Ping { at, blur, age: 0. }); if old.is_none_or(|o| o.age > 25. || o.blur > SHARP && blur < SHARP) { let v = at - me.truncate(); said = Some(format!("{s} Bearing {:03.0}, {:.1} miles.", v.x.atan2(v.y).to_degrees().rem_euclid(360.), v.length() / NM)) } } } }
        if let Some(s) = said { self.say(&s); self.sounds.push(Snd::Ping) }
    }
    /// A helicopter that hangs low over the water with a sonar on board lets it down.
    pub fn dips(&self) -> bool { let j = &self.jets[0]; j.rotor() && !j.dead && !j.ground && j.stores[20] > 0 && !drops(j.make()) && j.speed() < 4. && j.pos.z < 45. && self.land.sea(j.pos.x, j.pos.y) }
    /// A buoy goes straight into the water; nobody else needs to know of it.
    pub(crate) fn buoy(&mut self) { let j = &self.jets[0]; let p = j.pos + j.vel * (j.pos.z.max(0.) / 4.9).sqrt() * 0.7; if !self.land.sea(p.x, p.y) { return self.say("The buoy fell on land and is lost.") } self.sea.buoys.push(Buoy { at: p.truncate(), age: 0. }); let left = self.jets[0].stores[20]; self.say(&format!("Buoy {} is in the water, {left} left.", self.sea.buoys.len())) }
    /// Where the submarines of a task are, as far as anybody knows.
    pub(crate) fn datum(&self, at: Vec2, of: std::ops::Range<usize>) -> Option<Vec3> { let v: Vec<&Target> = of.filter_map(|k| self.targets.get(k)).filter(|q| q.must && q.hp > 0.).collect(); if v.is_empty() { return None } Some(v.iter().filter_map(|q| q.ping).min_by(|a, b| a.blur.total_cmp(&b.blur)).map_or(at, |p| p.at).extend(0.)) }
    /// What the crew wants before a homing torpedo goes.
    pub(crate) fn drop_advice(&self) -> &'static str { let j = &self.jets[0]; if j.pos.z > 150. { "Torpedo: go below 500 feet." } else if j.speed() > 105. { "Torpedo: slow below 200 knots." } else if self.targets.iter().any(|q| q.kind.sub() && q.hp > 0. && q.ping.is_some_and(|p| p.blur < SHARP && p.at.distance(j.pos.truncate()) < 1600.)) { "Torpedo: he is close enough. Drop!" } else { "Torpedo: drop within a mile of a good contact." } }
}
/// A homing torpedo in the water. `spot.z` counts the seconds it has run. Returns the submarine it has hit; the clock is up when `spot.z` passes the end of its fuel.
pub(crate) fn seek(pos: &mut Vec3, vel: &mut Vec3, spot: &mut Vec3, red: bool, targets: &[Target], dt: f32) -> Option<usize> {
    spot.z += dt; let me = pos.truncate(); let prey = targets.iter().enumerate().filter(|(_, q)| q.kind.sub() && q.hp > 0. && q.kind.blue() == red).map(|(k, q)| (k, q.pos.truncate())).filter(|q| q.1.distance(me) < 1800.).min_by(|a, b| a.1.distance(me).total_cmp(&b.1.distance(me)));
    if let Some((k, p)) = prey { if p.distance(me) < 16. { return Some(k) } let (w, v) = ((p - me).normalize(), vel.truncate().normalize_or(Vec2::Y)); let turn = v.perp_dot(w).atan2(v.dot(w)).clamp(-0.4 * dt, 0.4 * dt); *vel = (Vec2::from_angle(turn).rotate(v) * RUNS).extend(0.) } else { *vel = (Vec2::from_angle(0.12 * dt).rotate(vel.truncate().normalize_or(Vec2::Y)) * RUNS).extend(0.) }
    *pos += *vel * dt; None
}
pub(crate) fn spent(spot: Vec3) -> bool { spot.z > FUEL }
pub fn text(red: bool) -> &'static str { if red { "An American submarine was heard near our ships. Find it with sonar or buoys, then drop a torpedo close to it." } else { "A submarine was heard close to our ships. Find it with sonar or buoys, then drop a torpedo close to it." } }

#[cfg(test)]
mod tests {
    use super::*; use crate::{land, sim::{starts, Arm, AIR}, war::War};
    fn hunters() -> Vec<usize> { (0..AIR.len()).filter(|m| hunts(*m)).collect() }
    fn over(id: &str, make: usize) -> (Fight, usize) { land::go(id); let red = crate::sim::is_red(make); let w = War::new(5, 1); let ships = if red { w.boats(0) } else { crate::war::wet(here().group[0]) }; let (p, _) = place(ships, 0.3, 0.3).unwrap(); let t = w.own(Duty::Subs, p, red); let load = loads(make)[0].1; let mut f = Fight::war(&w, &t, None, starts(make).start, load, 5).flying(make); let k = f.orders[0].targets.clone().find(|k| f.targets[*k].kind.sub()).unwrap(); let p = f.targets[k].pos; let j = &mut f.jets[0]; (j.ground, j.gear, j.pos, j.vel, j.f, j.r, j.u, j.cat, j.wire) = (false, false, vec3(p.x, p.y - 3000., 30.), Vec3::ZERO, Vec3::Y, Vec3::X, Vec3::Z, None, None); (f, k) }
    #[test] fn every_sea_has_room_for_a_hunt() { for id in ["arctic75", "arctic30", "baltic84", "falklands82", "taiwan", "taiwan30", "korea30", "bering65", "bering30"] { land::go(id); assert!(deep()); let mut w = War::new(3, 1); for red in [false, true] { for _ in 0..20 { let t = w.task(Duty::Subs, red).unwrap_or_else(|| panic!("{id} {red}: no water")); assert!(open(t.at()), "{id} {red}") } } } land::go("vietnam72"); assert!(place(Vec2::ZERO, 0.1, 0.1).is_none()) }
    #[test] fn sonar_buoys_and_boom_find_it() {
        let (mut f, k) = over("arctic75", 186); assert!(!f.targets[k].known() && f.marks().is_empty()); for _ in 0..90 { f.jets[0].vel = Vec3::ZERO; f.jets[0].pos.z = 30.; f.listen(1. / 60.) } assert!(f.dips() && f.targets[k].known(), "sonar"); let at = f.targets[k].ping.unwrap().at; assert!(at.distance(f.targets[k].pos.truncate()) < 1.); f.lurk(1.); assert!(f.targets[k].drive > 5.);
        let (mut f, k) = over("taiwan30", 194); assert!(drops(194)); f.jets[0].pos.z = 90.; f.sea.buoys.push(Buoy { at: f.targets[k].pos.truncate() + vec2(2500., 0.), age: 0. }); f.listen(0.6); assert!(!f.targets[k].known() && f.targets[k].ping.is_some()); f.sea.buoys.push(Buoy { at: f.targets[k].pos.truncate() + vec2(0., 2000.), age: 0. }); f.listen(0.6); assert!(f.targets[k].known());
        f.targets[k].ping = None; f.sea.buoys.clear(); f.jets[0].pos = f.targets[k].pos.truncate().extend(80.); f.listen(0.6); assert!(f.targets[k].ping.unwrap().blur <= 60.) }
    #[test] fn a_torpedo_close_by_sinks_it_and_one_far_off_does_not() { for (off, dead) in [(900., true), (6000., false)] { let (mut f, k) = over("arctic75", 186); let p = f.targets[k].pos; f.targets.truncate(k + 1); let j = &mut f.jets[0]; j.pos = vec3(p.x + off, p.y, 40.); let mut j2 = crate::sim::Bomb::new(j, Arm::Torpedo, None, Vec3::ZERO); j2.vel = vec3(0., 20., 0.); f.bombs.push(j2); for _ in 0..60 * 420 { f.fall_bombs(1. / 60.); if f.bombs.is_empty() { break } } assert!(f.bombs.is_empty() && (f.targets[k].hp <= 0.) == dead, "{off}: {}", f.targets[k].hp) } }
    #[test] fn hunters_are_sent_for_submarines() { land::go("arctic75"); for m in hunters() { assert!(crate::helo::duties(m, crate::sim::is_red(m)).contains(&Duty::Subs), "{}", AIR[m].name) } land::go("gulf91"); assert!(!crate::helo::duties(194, false).contains(&Duty::Subs)) }
    #[test] fn nobody_steers_to_what_nobody_heard() { let (mut f, k) = over("arctic75", 186); let p = f.steer_to(0).1; assert!(p.truncate().distance(f.orders[0].task.at()) < 1.); f.targets[k].ping = Some(Ping { at: vec2(1., 2.), blur: 9., age: 0. }); assert!(f.steer_to(0).1.truncate() == vec2(1., 2.)); }
}

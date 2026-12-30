//! What goes on behind the menus and in the film of the website: launches, landings and attacks, each a few seconds long.
use crate::{land::here, sim::{loads, Arm, Bomb, Ctl, Fight, Jet, Kind, Missile, Mission, Target, AIR, G}, view::Eye, vietnam::crew};
use macroquad::math::{vec2, vec3, Vec3};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Deed { Launch, Trap, Decoys, Shot, Guns, Duel, Dive, Rockets }
pub const DEEDS: [Deed; 8] = [Deed::Launch, Deed::Duel, Deed::Dive, Deed::Trap, Deed::Shot, Deed::Rockets, Deed::Decoys, Deed::Guns];
/// Where an act takes place, `d` and `side` are ahead and to the right, and `v` is how fast it flies.
pub struct Act { deed: Deed, at: Vec3, d: Vec3, side: Vec3, v: f32, arm: Arm, last: Vec3 }
/// Those who can do it, and with what. Old aircraft have no decoys, and a deck without wires takes nobody back.
fn cast(deed: Deed, red: bool) -> Vec<(usize, Arm)> {
    let has = |k: usize, arm: Arm| loads(k).iter().any(|l| l.1[arm as usize] > 0); let list = |bombs| { let v = crew(red, bombs); if v.is_empty() || here().map == 7 { here().crews[0] } else { v } };
    let mut v: Vec<(usize, Arm)> = match deed {
        Deed::Launch | Deed::Trap => if red || here().decks.is_empty() { vec![] } else { here().crews[0].iter().filter(|k| if AIR[**k].jump > 0. { deed == Deed::Launch && here().falk() } else { AIR[**k].sea }).map(|k| (*k, Arm::Gun)).collect() },
        Deed::Decoys => list(false).iter().filter(|k| !AIR[**k].old && !AIR[**k].prop).map(|k| (*k, Arm::Gun)).collect(),
        Deed::Shot => list(false).iter().filter(|k| has(**k, Arm::Aim9)).map(|k| (*k, Arm::Aim9)).collect(),
        Deed::Guns | Deed::Duel => list(false).iter().filter(|k| crate::merge::flies(**k)).map(|k| (*k, Arm::Gun)).collect(),
        Deed::Dive => list(true).iter().filter_map(|k| [Arm::Mk82, Arm::Heavy, Arm::Small].into_iter().find(|a| has(*k, *a)).map(|a| (*k, a))).collect(),
        Deed::Rockets => list(true).iter().chain(list(false)).filter(|k| has(**k, Arm::Rocket)).map(|k| (*k, Arm::Rocket)).collect() };
    v.dedup(); v
}
/// Nose at `f`, wings where the lift has to point.
fn point(j: &mut Jet, f: Vec3, lift: Vec3) { j.f = f.normalize_or(j.f); j.r = j.f.cross(lift).normalize_or(j.r); j.u = j.r.cross(j.f) }
fn level(j: &Jet, climb: f32, heading: f32) -> Ctl { let e = (heading - j.heading() + 540.).rem_euclid(360.) - 180.; let bank = (e * 0.03).clamp(-0.5, 0.5); Ctl { pitch: ((climb - j.vel.z / j.speed().max(1.)) * 1.5).clamp(-0.3, 0.35), roll: ((bank + j.r.z) * 2.).clamp(-1., 1.), ..Default::default() } }
/// When the bombs go or the pull begins, how steep the dive is, and how high it ends.
const PULL: f32 = 3.4; const STEEP: f32 = 0.96; const ENDS: f32 = 430.;
const RUN: f32 = 5.4; const FLAT: f32 = 0.2; const LOW: f32 = 85.;
impl Act {
    /// Set `deed` up near `at` for the `n`th time; None where nobody in this war does such a thing.
    pub fn new(deed: Deed, n: usize, at: Vec3, h: f32, clock: f32) -> Option<(Fight, Act, String)> {
        let red = n % 2 == 1; let mut v = cast(deed, red); let red = red && !v.is_empty(); if v.is_empty() { v = cast(deed, false) } let (make, arm) = *v.get(n / 2 % v.len().max(1))?; let air = &AIR[make];
        let load = loads(make).iter().find(|l| arm == Arm::Gun || l.1[arm as usize] > 0)?.1; let d = vec3(h.sin(), h.cos(), 0.); let mut act = Act { deed, at, d, side: vec3(d.y, -d.x, 0.), v: if air.prop { 120. } else { 205. }, arm, last: at };
        let mut f = Fight::plan(if act.ship() { Mission::Boat } else { Mission::Free }, false, 9, if act.ship() { here().homes } else { 0 }, load, 1).at_time(clock, Some(0.3)).flying(make);
        if deed == Deed::Launch { f = f.lined_up(); for _ in 0..90 { f.step(Ctl { power: 1., ..Default::default() }, 1. / 30.) } for _ in 0..150 { if f.jets[0].cat.is_none_or(|d| d > 0.25) { break } act.fly(&mut f, 1., 1. / 30.) } return Some((f, act, format!("{} on the catapult", air.name).replace("on the catapult", if here().falk() { "on the ramp" } else { "on the catapult" }))) }
        if deed == Deed::Trap {
            let k = &f.decks[0]; let a = k.landing().to_radians(); let v = if air.prop { 45. } else { 72. }; let far = (v - 13.) * 8.5; let mut j = Jet::new(k.touchdown() - vec3(a.sin(), a.cos(), 0.) * far + Vec3::Z * far * 0.0612, a, v + 1., false); (j.kind, j.fuel, j.gear, j.gear_at, j.hook, j.power, j.spool, j.paint) = (make, j.full() * 0.4, true, 1., true, 0.55, 0.55, f.jets[0].paint); j.stores = [0; crate::sim::SLOTS]; f.jets[0] = j; (f.way, f.flew) = (2, true); act.v = v;
            for _ in 0..100 { act.fly(&mut f, 0., 1. / 30.) } return Some((f, act, format!("{} coming aboard", air.name)))
        }
        // somebody of the other side, and for an attack a place on the ground or a ship at sea
        let foes = { let v: Vec<(usize, Arm)> = cast(Deed::Guns, !red); if v.is_empty() { cast(Deed::Guns, red) } else { v } }; let foe = foes.get(n / 2 % foes.len().max(1))?.0; let land = f.land; let ground = matches!(deed, Deed::Dive | Deed::Rockets);
        if ground {
            let spots = (0..400).map(|i| { let (a, r) = (i as f32 * 2.4, 90. * i as f32); vec2(at.x + a.sin() * r, at.y + a.cos() * r) }); let mut spots = spots.map(|p| land.ground(p.x, p.y)); let round = |p: Vec3| [vec2(0., 0.), vec2(260., 0.), vec2(-260., 0.), vec2(0., 260.), vec2(0., -260.)].map(|o| land.ground(p.x + o.x, p.y + o.y)); let sea = deed == Deed::Dive && air.sea;
            act.at = spots.find(|p| { let v = round(*p); if sea { v.iter().all(|q| land.sea(q.x, q.y)) } else { (0..8).all(|i| { let q = *p + (act.side * 9. + act.d * 13.) * i as f32; land.look(q.x, q.y).1 == 0. }) && v.iter().all(|q| !land.sea(q.x, q.y) && land.town(q.x, q.y) < 0.2 && (q.z - p.z).abs() < 22.) } })?;
            let kinds: &[Kind] = match (sea, red) { (true, false) => &[Kind::Destroyer], (true, _) => &[Kind::Escort], (_, false) => &[Kind::Truck, Kind::Tank, Kind::Truck, Kind::Tank], _ => &[Kind::Lorry, Kind::Friend, Kind::Lorry, Kind::Friend] };
            f.targets = kinds.iter().enumerate().map(|(i, k)| { let p = act.at + act.d * (i as f32 * 24. - 24.) * !sea as u8 as f32; let mut q = Target::new(land, p.x, p.y, *k, false); q.heading = h.to_degrees() + if sea { 70. } else { 0. }; q.hp = q.hp.min(60.); q }).collect();
        }
        let cast = [Some((make, red)), if matches!(deed, Deed::Dive | Deed::Rockets) { Some((make, red)) } else { Some((foe, !red)) }]; let paint = f.jets[0].paint;
        f.jets = cast.into_iter().flatten().map(|(k, enemy)| { let mut j = Jet::new(act.at, h, act.v, enemy); (j.kind, j.power, j.spool, j.stores) = (k, 0.95, 0.95, if k == make { load } else { loads(k)[0].1 }); if k == make { j.paint = paint } j }).collect(); f.jets[1].hp = 60.; (f.missiles, f.bombs, f.bullets, f.puffs) = Default::default(); f.master = true; f.lock = Some(1); f.arm = arm;
        for i in 0..2 { act.ride(&mut f, i, 0.) } let foe = AIR[foe].name; let me = air.name;
        Some((f, act, match deed { Deed::Decoys => format!("{me} throwing flares and chaff"), Deed::Shot => format!("{me} fires at a {foe}"), Deed::Guns => format!("{me} behind a {foe}"), Deed::Duel => format!("{me} against {foe}"), Deed::Dive => format!("{me} in a dive"), _ => format!("{me} going in with rockets") }))
    }
    fn ship(&self) -> bool { matches!(self.deed, Deed::Launch | Deed::Trap) }
    /// Where aircraft `i` is at `t`: metres right, ahead and up.
    fn path(&self, i: usize, t: f32) -> Vec3 {
        let v = self.v; let on = i as f32; let down = |t: f32, pull: f32, steep: f32, high: f32, ahead: f32, load: f32| { let past = t - pull; let start = vec3(0., -ahead, high); if past < 0. { return start + vec3(0., steep.cos(), -steep.sin()) * v * past } let w = load * G / v; let up = (past * w - steep).min(0.3); let arc = start + vec3(0., up.sin() + steep.sin(), steep.cos() - up.cos()) * (v / w); arc + vec3(0., up.cos(), up.sin()) * v * (past - (up + steep) / w) };
        match self.deed {
            Deed::Decoys => { let r = v * v / (5.5 * G); let a = ((t - 1.6).max(0.) * v / r).min(2.6); vec3(r * (1. - a.cos()), v * t.min(1.6) + r * a.sin() - on * 1700., 14. * a) }
            Deed::Shot => vec3(25. * (t * 0.5).sin() + on * 40. * (t * 0.7).sin(), v * t + on * 950., on * 25.),
            Deed::Guns => { let t = t + on * 0.3; vec3(45. * (t * 0.8).sin(), v * t + on * (230. - 0.3 * v), 14. * (t * 0.6).sin()) }
            Deed::Duel => { let k = t + on * 0.62; vec3(85. * (k * 0.8).sin(), v * k, 55. * (k * 0.8).cos()) }
            Deed::Dive => { let (s, c) = STEEP.sin_cos(); let fall = (-v * s + (v * v * s * s + 2. * G * ENDS).sqrt()) / G; down(t - on * 0.9, PULL, STEEP, ENDS, v * c * fall, 5.) + Vec3::X * on * 45. }
            _ => down(t - on * 1.3, RUN, FLAT, LOW, LOW / FLAT.tan(), 4.) + Vec3::X * on * 30.,
        }
    }
    fn spot(&self, p: Vec3) -> Vec3 { self.at + self.side * p.x + self.d * p.y + Vec3::Z * p.z }
    fn ride(&self, f: &mut Fight, i: usize, t: f32) {
        if f.jets[i].dead { return } let e = 0.04; let (a, b, c) = (self.spot(self.path(i, t - e)), self.spot(self.path(i, t)), self.spot(self.path(i, t + e))); let (vel, pull) = ((c - a) / (2. * e), (a + c - b * 2.) / (e * e)); let foe = (f.jets[1].pos, f.jets[1].vel, f.jets[1].dead); let j = &mut f.jets[i]; (j.pos, j.vel) = (b, vel);
        // coordinates this far from the middle of the map are too coarse for a second difference, so it is taken before they are added
        let pull = { let (a, b, c) = (self.path(i, t - 0.15), self.path(i, t), self.path(i, t + 0.15)); let q = (a + c - b * 2.) / 0.0225; if pull.is_finite() { self.side * q.x + self.d * q.y + Vec3::Z * q.z } else { Vec3::ZERO } };
        let aim = foe.0 - b; let nose = if i == 0 && !foe.2 && matches!(self.deed, Deed::Guns | Deed::Duel) { aim + (foe.1 - vel) * if self.deed == Deed::Guns { aim.length() / 1040. } else { 0. } } else { vel }; point(j, nose, pull + Vec3::Z * G)
    }
    /// One picture further, `t` seconds into the act.
    pub fn fly(&mut self, f: &mut Fight, t: f32, dt: f32) {
        if self.ship() {
            let k = &f.decks[0]; let (way, base) = (k.landing(), k.vel()); let j = &f.jets[0];
            let c = if self.deed == Deed::Launch { if j.ground { Ctl { power: 1., cat: true, pitch: 0.5 * (j.cat.is_none() || AIR[j.kind].prop && j.cat > Some(70.)) as u8 as f32, ..Default::default() } } else { Ctl { power: 1., ..level(j, 0.12, k.heading) } } } else if j.ground { Ctl::default() } else { let (_, side, up) = f.pad().unwrap().off(j.pos); let slope = -(3.5f32 + (up * 1.5).clamp(-3., 3.)).to_radians() * (j.vel - base).length() / j.speed(); let lead = (base.dot(j.r) / j.speed()).asin().to_degrees(); Ctl { power: (0.55 + (self.v - j.speed()) * 0.06).clamp(0., 0.95), ..level(j, slope, way + lead - side * 2.5) } };
            if self.deed == Deed::Launch && !j.ground && j.pos.z > 32. { f.jets[0].gear = false } f.step(c, dt); f.sounds.clear(); return
        }
        for i in 0..f.jets.len() { self.ride(f, i, t) } let each = |a: f32, b: f32| t > a && t < b;
        let c = match self.deed { Deed::Decoys => Ctl { flare: each(1.3, 6.5), chaff: each(1.7, 6.5), ..Default::default() }, Deed::Shot => Ctl { launch: each(1.6, 1.6 + dt * 1.5), ..Default::default() }, Deed::Guns => Ctl { gun: t > 1.2 && t % 1.6 < 1. && !f.jets[1].dead, ..Default::default() }, Deed::Duel => Ctl { gun: t > 1. && t % 1.7 < 0.6, ..Default::default() }, Deed::Rockets => Ctl { gun: each(1.4, 3.), ..Default::default() }, _ => Ctl::default() };
        if self.deed == Deed::Duel { let j = &mut f.jets[1]; (j.hp, j.harm) = (900., Default::default()) }      // this one goes on
        let go = match self.deed { Deed::Dive => PULL, _ => RUN - 2.2 }; if matches!(self.deed, Deed::Dive | Deed::Rockets) { for i in 0..2 { let t = t - i as f32 * if self.deed == Deed::Dive { 0.9 } else { 1.3 }; let (gap, most) = if self.deed == Deed::Dive { (0.13, 4) } else { (0.11, 14) }; let past = |t: f32| (((t - go) / gap).ceil().max(0.) as u32).min(most); for k in past(t - dt)..past(t) { let j = &mut f.jets[i]; let n = &mut j.stores[self.arm as usize]; if *n == 0 { break } *n -= 1; let mut b = Bomb::new(j, self.arm, None, Vec3::ZERO); b.from = i; if self.arm == Arm::Rocket { b.pos += j.r * if k % 2 == 0 { 3. } else { -3. } } f.bombs.push(b) } } }
        if self.deed == Deed::Decoys { if t >= 1.5 && t - dt < 1.5 { let p = f.jets[0].pos - self.d * 750.; f.missiles.push(Missile { pos: p, vel: self.d * (self.v + 120.), target: Some(0), mark: None, arm: Arm::Aim9, t: 0., enemy: true, radar: false, by: None, from: 1 }) } let me = f.jets[0].pos; for m in &mut f.missiles { if m.pos.distance(me) < 260. { m.target = None } } }
        if self.deed == Deed::Guns && t > 6. && !f.jets[1].dead { f.lose(1, "", 1) } f.stage(&c, dt);
        if let Some(j) = f.jets.get(1).filter(|j| !j.dead) { self.last = j.pos }
    }
    pub fn eye(&self, f: &Fight, t: f32) -> Eye {
        let j = &f.jets[0]; let way = vec3(j.vel.x, j.vel.y, 0.).normalize_or(self.d); let right = vec3(way.y, -way.x, 0.); let clear = |p: Vec3| vec3(p.x, p.y, p.z.max(f.land.height(p.x, p.y) + 7.)); let up = Vec3::Z;
        let (from, to) = match self.deed {
            Deed::Launch => { let k = &f.decks[0]; let c = k.cats()[0]; (k.world(c + vec2(-17., 30.)) + up * 3.5, j.pos) }
            Deed::Trap => { let k = &f.decks[0]; let p = k.local(k.touchdown()); let slim = k.style() == crate::deck::Style::Straight; (k.world(p + if slim { vec2(-10., 34.) } else { vec2(-26., 48.) }) + up * 4., j.pos) }
            Deed::Decoys => (j.pos + way * 30. + right * 13. + up * 6., j.pos - way * 12.),
            Deed::Shot if t < 3. => (j.pos - way * 25. - right * 10. + up * 4., j.pos + way * 60.),
            Deed::Shot => (self.last + self.d * 38. + self.side * 24. + up * 6., self.last),
            Deed::Guns => (j.pos - way * 25. + right * 8. + up * 6., self.last * 0.35 + j.pos * 0.65),
            Deed::Duel if t < 4.5 => (j.pos - way * 27. - right * 9. + up * 7., self.last * 0.4 + j.pos * 0.6),
            Deed::Duel => (self.spot(vec3(115., self.v * (t + 0.3), 10.)), (self.last + j.pos) * 0.5),
            Deed::Dive if t < PULL + 0.5 => (j.pos - j.f * 25. + j.u * 8. + self.side * 7., j.pos + j.f * 20.),
            Deed::Dive => (clear(self.at + self.side * 95. + self.d * 125. + up * 14.), self.at + up * 32.),
            Deed::Rockets if t < 3.4 => (clear(j.pos - way * 24. + right * 10. + up * 6.), j.pos + j.f * 40.),
            _ => (clear(self.at + self.side * 62. + self.d * 85. + up * 11.), self.at + up * 14.),
        }; Eye::watch(from, to)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Every war shows something, nothing in it crashes, and each act does what it is for.
    #[test] fn every_act_shows_its_deed() { let mut bad = vec![]; for id in crate::land::WORLDS.iter().map(|w| w.id) { crate::land::go(id); let mut shown = 0;
        for deed in DEEDS { for n in 0..2 { let b = &here().bases[0].at; let at = vec3(b.x, b.y, 1400.); let Some((mut f, mut act, name)) = Act::new(deed, n, at, 0.6, 700.) else { continue }; shown += 1; let what = format!("{id} {deed:?} {n}: {name}"); let (mut t, mut most, mut hot, mut booms, mut high) = (0., 0, 0, 0, 0f32); let hull = f.targets.iter().map(|q| q.hp).sum::<f32>();
            while t < 9. { t += 1. / 30.; act.fly(&mut f, t, 1. / 30.); let e = act.eye(&f, t); let far = e.far(f.jets[0].pos); assert!(far.is_finite() && far > 5. && f.jets[0].f.is_finite() && f.jets[0].u.is_finite(), "{what}"); most = most.max(f.missiles.len() + f.bombs.len() + f.bullets.len()); hot = hot.max(f.puffs.iter().filter(|p| p.hot == 2.).count()); booms = booms.max(f.puffs.iter().filter(|p| p.r >= 5. && p.hot == 1.).count()); high = high.max(f.jets[0].pos.z) }
            let left = f.targets.iter().map(|q| q.hp).sum::<f32>(); let fine = !f.jets[0].dead && f.over.as_ref().is_none_or(|o| o.0) && match deed { Deed::Launch => high > 30. && !f.jets[0].ground, Deed::Trap => f.jets[0].ground && f.jets[0].speed() < 25., Deed::Decoys => hot > 4 && most > 0, Deed::Shot | Deed::Guns => most > 0 && f.jets[1].dead, Deed::Duel => most > 0, _ => booms > 0 && most > 0 && left < hull };
            if !fine { bad.push(format!("{what}: {:?}, up to {high} m, {} m/s, {hot} flares, {booms} fires, {most} in the air, targets {hull} to {left}", f.over, f.jets[0].speed())) } } }
        if shown < 6 { bad.push(format!("{id} shows {shown}")) } } assert!(bad.is_empty(), "{}", bad.join("\n")) }
}

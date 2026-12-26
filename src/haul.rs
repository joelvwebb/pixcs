//! The big aircraft behind the front: radar aircraft that watch the whole strait for their side, and transports that carry its supplies.
//! They keep to a timetable. Where one is follows from the clock alone, so a restarted server or a new flight finds them where they should be. They can be shot down.
use crate::land::here;
use crate::{deck::Deck, land::{Base, RUNWAY}, sim::{Fight, Jet, Kind, Mission, Role, FT, G, NM}};
use macroquad::math::{vec2, Vec2, Vec3, Vec3Swizzles};

/// Engines with propellers: how far forward, and right on both sides, how high, and the size of the disc in metres.
type Props = (&'static [(f32, f32, f32)], f32);
pub struct Big { pub name: &'static str, pub model: &'static str, pub red: bool, pub radar: bool, /// Middle of the fuselage above the ground when it stands on its wheels.
    sits: f32, speed: f32, high: f32, pub props: Props }
const NO: Props = (&[], 0.);
const C130: Props = (&[(6.7, 4.9, 1.9), (6.7, 10.1, 1.9)], 2.05); const AN26: Props = (&[(6., 3.9, 1.3)], 1.95);
const fn big(name: &'static str, model: &'static str, red: bool, radar: bool, sits: f32, speed: f32, high: f32, props: Props) -> Big { Big { name, model, red, radar, sits, speed, high, props } }
/// The row of one of these goes over the network, so new ones go at the end.
pub const BIGS: [Big; 18] = [big("E-2C", "e2", false, true, 1., 135., 7600., (&[(4., 3.3, 0.75)], 2.05)), big("E-3", "e3", false, true, 3.2, 185., 9000., NO), big("C-130", "c130", false, false, 2.1, 150., 6200., C130), big("C-17", "c17", false, false, 2.9, 200., 7800., NO),
    big("KJ-2000", "kj2000", true, true, 2.5, 185., 9000., NO), big("Y-7", "an26", true, false, 1.3, 125., 4800., AN26), big("Il-76", "il76", true, false, 2.5, 195., 7600., NO),
    big("E-2B", "e2", false, true, 1., 135., 7600., (&[(4., 3.3, 0.75)], 2.05)), big("An-24", "an26", true, false, 1.3, 125., 4800., AN26), big("B-52", "b52", false, false, 3., 230., 9500., NO),
    big("PBY-5A", "pby", false, false, 2.6, 60., 1500., (&[(3.25, 2.15, 2.62)], 1.8)), big("B-25D", "b25", false, false, 1.9, 100., 3500., (&[(3.8, 2.75, 0.)], 1.8)), big("G4M Betty", "betty", true, false, 2.1, 95., 3500., (&[(3.95, 3.25, -0.1)], 1.7)),
    big("He 111H", "he111", true, false, 2., 85., 4700., (&[(4.4, 2.75, 0.)], 1.75)), big("Do 17Z", "do17", true, false, 1.8, 90., 4500., (&[(3.3, 2.6, 0.1)], 1.7)), big("B-17G", "b17", false, false, 2.4, 82., 6600., (&[(4.6, 3.4, -0.3), (4., 7., 0.1)], 1.76)), big("C-47", "c47", false, false, 2.2, 72., 2300., (&[(4.6, 2.85, -0.5)], 1.75)), big("Ju 52", "ju52", true, false, 2.2, 62., 1700., (&[(3.9, 3.2, -0.2)], 1.45))];
/// Who flies where. A radar aircraft circles a place, a transport goes from one runway to another and back. The last number spreads them over the timetable.
enum Way { Circle(Vec2), Between(usize, usize, f32) }
type Route = (usize, &'static str, Way);
const TAIWAN: &[Route] = &[(0, "Screwtop", Way::Circle(vec2(118000., -20000.))), (1, "Magic", Way::Circle(vec2(95000., 92000.))), (2, "Herky 41", Way::Between(0, 5, 0.1)), (2, "Herky 52", Way::Between(4, 2, 0.45)), (2, "Taiwan 34", Way::Between(1, 7, 0.7)), (3, "Reach 07", Way::Between(5, 0, 0.6)),
    (4, "Sky Eye", Way::Circle(vec2(-150000., 175000.))), (5, "Transport 21", Way::Between(9, 11, 0.2)), (5, "Transport 35", Way::Between(12, 10, 0.55)), (6, "Transport 80", Way::Between(13, 9, 0.35)), (6, "Transport 62", Way::Between(10, 13, 0.8))];
/// Vietnam: a radar aircraft over the gulf, Herks between the fields of the South, Antonovs between those of the North. The North has no radar aircraft; its controllers sit on the ground.
const NAM: &[Route] = &[(7, "Sun King", Way::Circle(vec2(-55000., 290000.))), (2, "Klong 41", Way::Between(0, 2, 0.1)), (2, "Klong 52", Way::Between(3, 1, 0.45)), (2, "Herky 07", Way::Between(2, 3, 0.7)), (8, "Transport 21", Way::Between(6, 8, 0.2)), (8, "Transport 35", Way::Between(7, 4, 0.55)), (8, "Transport 62", Way::Between(5, 9, 0.8))];
/// The Pacific: flying boats that wait for pilots in the water, Mitchells between the strips, Bettys between the fields round Rabaul. Nobody has a radar aircraft.
const PACIFIC: &[Route] = &[(10, "Dumbo", Way::Circle(vec2(-150000., 40000.))), (10, "Dumbo 2", Way::Circle(vec2(60000., -30000.))), (11, "Mitchell 21", Way::Between(5, 1, 0.1)), (11, "Mitchell 34", Way::Between(4, 0, 0.6)), (12, "Betty 11", Way::Between(10, 9, 0.2)), (12, "Betty 26", Way::Between(12, 6, 0.7))];
/// The Channel: Aunties between the fields in France, and in 1944 Dakotas to the strips behind the beaches and Fortresses on their way to somewhere.
const CHANNEL_40: &[Route] = &[(17, "Tante 11", Way::Between(17, 13, 0.2)), (17, "Tante 26", Way::Between(19, 14, 0.7)), (13, "Kampf 53", Way::Between(13, 17, 0.4))];
const CHANNEL_44: &[Route] = &[(16, "Dakota 41", Way::Between(0, 10, 0.1)), (16, "Dakota 52", Way::Between(3, 9, 0.45)), (16, "Dakota 07", Way::Between(1, 11, 0.7)), (15, "Fortress 12", Way::Circle(vec2(75000., -212000.))), (15, "Fortress 30", Way::Circle(vec2(20000., -330000.))), (17, "Tante 11", Way::Between(15, 23, 0.2)), (17, "Tante 26", Way::Between(18, 14, 0.7))];
fn routes() -> &'static [Route] { if here().chan() { if here().britain() { CHANNEL_40 } else { CHANNEL_44 } } else if here().pac() { PACIFIC } else if here().nam() { NAM } else { TAIWAN } }
const RADIUS: f32 = 17000.; const WAIT: f32 = 100.;           // seconds on the ground at each end
const ASIDE: f32 = 90.;                                 // and off to the side of the runway while they wait, so that others can use it
const PUSH: f32 = 1.5; const UP: f32 = 78.;                  // m/s2 on the runway, and the speed at which the wheels leave it

/// A track over the ground in short straight pieces, with the length up to each point.
struct Track { p: Vec<Vec2>, s: Vec<f32> }
impl Track {
    /// From the start of one runway to the end of the other: straight out, a wide curve, straight in.
    fn between(a: &Base, b: &Base) -> Track {
        let side = |q: &Base, to: Vec2| if (q.world(0., 1.).truncate() - q.at).dot(to) >= 0. { 1f32 } else { -1. }; let d = b.at - a.at; let (u, w) = (side(a, d), side(b, d)); let at = |q: &Base, y: f32| q.world(0., y).truncate();
        let (p0, p1, p2, p3) = (at(a, -u * (RUNWAY.1 - 60.)), at(a, u * 7000.), at(b, -w * 11000.), at(b, w * (RUNWAY.1 - 60.))); let k = p1.distance(p2) * 0.4; let (c1, c2) = (p1 + (p1 - p0).normalize() * k, p2 - (p3 - p2).normalize() * k);
        let mut p = vec![p0]; for i in 0..=120 { let t = i as f32 / 120.; let n = 1. - t; p.push(p1 * n * n * n + c1 * 3. * n * n * t + c2 * 3. * n * t * t + p2 * t * t * t) } p.push(p3); let mut s = vec![0.]; for q in p.windows(2) { s.push(s[s.len() - 1] + q[0].distance(q[1])) } Track { p, s }
    }
    fn long(&self) -> f32 { self.s[self.s.len() - 1] }
    fn at(&self, s: f32) -> Vec2 { let i = self.s.partition_point(|q| *q <= s).clamp(1, self.p.len() - 1); self.p[i - 1].lerp(self.p[i], ((s - self.s[i - 1]) / (self.s[i] - self.s[i - 1])).clamp(0., 1.)) }
}
/// Seconds and metres to reach full speed.
fn run_up(v: f32) -> (f32, f32) { (v / PUSH, v * v / PUSH / 2.) }
/// Where a transport is on a track after `t` seconds: how far along, how fast, and height above the start and end of the climb.
fn along(long: f32, b: &Big, t: f32) -> (f32, f32) { let (ta, da) = run_up(b.speed); let all = 2. * ta + (long - 2. * da) / b.speed; let t = t.clamp(0., all); let k = t.min(all - t); let v = PUSH * k.min(ta); let s = if k < ta { v * k / 2. } else { da + (k - ta) * b.speed }; (if t > all / 2. { long - s } else { s }, v) }
fn lasts(long: f32, b: &Big) -> f32 { let (ta, da) = run_up(b.speed); 2. * ta + (long - 2. * da) / b.speed }

fn tracks() -> &'static Vec<Option<[Track; 2]>> { static T: [std::sync::OnceLock<Vec<Option<[Track; 2]>>>; 6] = [const { std::sync::OnceLock::new() }; 6]; T[crate::land::WORLDS.iter().position(|w| w.id == here().id).unwrap()].get_or_init(|| routes().iter().map(|r| match r.2 { Way::Between(a, b, _) => Some([Track::between(&here().bases[a], &here().bases[b]), Track::between(&here().bases[b], &here().bases[a])]), _ => None }).collect()) }
/// Place, speed, and wheels up to down at one moment.
fn place(land: &crate::land::Land, n: usize, t: f32) -> (Vec3, f32, f32) {
    let (k, _, way) = &routes()[n]; let b = &BIGS[*k]; let Way::Between(from, to, phase) = way else { let Way::Circle(mid) = way else { unreachable!() }; let a = -t * b.speed / RADIUS + n as f32; return ((*mid + Vec2::from_angle(a) * RADIUS).extend(b.high), b.speed, 0.) };
    let [out, home] = tracks()[n].as_ref().unwrap(); let (l1, l2) = (lasts(out.long(), b), lasts(home.long(), b)); let round = l1 + l2 + 2. * WAIT; let t = (t + phase * round).rem_euclid(round); let (l, u) = if t < l1 + WAIT { (l1, t) } else { (l2, t - l1 - WAIT) }; let (track, t, a, z) = if t < l1 + WAIT { (out, t, *from, *to) } else { (home, t - l1 - WAIT, *to, *from) };
    let (s, v) = along(track.long(), b, t); let p = track.at(s); let roll = UP * UP / PUSH / 2.; let off = |s: f32| (s - roll).max(0.); let (s0, s1) = (off(s), off(track.long() - s)); let rise = |s: f32| { let k = (s / 2600.).min(1.); s * 0.066 * k }; let air = rise(s0).min(rise(s1) * 0.8);
    let floor = if s0 < s1 { here().bases[a].z } else { here().bases[z].z }; let height = (floor + air).min(b.high); if u > l { let b = &here().bases[z]; let k = ((u - l) / 20.).min((WAIT + l - u) / 20.).clamp(0., 1.); let q = b.local(p.extend(0.)); return (b.world(q.x - k * ASIDE, q.y) + Vec3::Z * BIGS[routes()[n].0].sits, if k < 1. { ASIDE / 20. } else { 0. }, 1.) }
    if height > 4600. { return (p.extend(height + b.sits), v, 0.) } let clear = 400. * (air / 500.).min(1.); let height = (0..13).map(|k| { let d = k as f32 * 1500. - 9000.; let q = track.at(s + d); land.height(q.x, q.y) + clear - d.abs() * 0.08 }).fold(height, f32::max);      // over the hills, never steeper than it can climb
    (p.extend(height + b.sits), v, 1. - ((air - 90.) / 60.).clamp(0., 1.))
}

impl Fight {
    /// Put them all in the air. Only where there is a war around you to supply.
    pub(crate) fn haulers(&mut self) { self.shift = self.clock * 60. % 8000.; for (n, (k, call, _)) in routes().iter().enumerate() { let mut j = Jet::new(Vec3::ZERO, 0., 1., BIGS[*k].red); (j.big, j.raid, j.call, j.hp, j.foe, j.rounds, j.stores) = (Some(*k), true, call, 160., None, 0., [0; 15]); j.boss = n; self.jets.push(j); let i = self.jets.len() - 1; self.haul(i, 0.02) } }
    /// Carry one on. On a server one that was shot down is replaced after a while, when nobody is near to see it appear; alone it stays down, so that it counts at the end.
    pub(crate) fn haul(&mut self, i: usize, dt: f32) {
        let now = self.shift + self.t; let n = self.jets[i].boss; if n == usize::MAX { let j = &mut self.jets[i]; if j.dead { return } let v = BIGS[j.big.unwrap_or(9)].speed; let a = -now * v / 14000.; let c = Vec2::from_angle(a); (j.pos, j.f, j.r, j.u) = (j.post + (c * 14000.).extend(0.), vec2(c.y, -c.x).extend(0.), vec2(-c.x, -c.y).extend(0.), Vec3::Z); j.vel = j.f * v; return } let (p, v, wheels) = place(self.land, n, now); if self.jets[i].dead { if self.role == Role::Host && self.rng.f() < dt / 900. && self.closest(p.truncate()) > 60000. { let j = &mut self.jets[i]; (j.dead, j.gone, j.hp) = (false, false, 160.) } else { return } }
        let q = place(self.land, n, now + 1.).0; let far = place(self.land, n, now + 6.).0; let j = &mut self.jets[i]; let d = q - p; if d.length() > 1. { let f = d.normalize(); let turn = if v > 60. { let w = (far - q).normalize_or(f); f.truncate().perp_dot(w.truncate()) / 5. } else { 0. }; let bank = (turn * v / G).atan().clamp(-0.5, 0.5); let flat = f.cross(Vec3::Z).normalize_or(Vec3::X); (j.f, j.r) = (f, flat * bank.cos() + Vec3::Z * bank.sin()); j.u = j.r.cross(j.f) }
        (j.pos, j.vel, j.ground, j.gear, j.gear_at, j.spool, j.power) = (p, j.f * v, wheels == 1. && v < UP, wheels > 0.5, wheels, if v > 1. { 0.8 } else { 0.1 }, 0.8);
        if j.hp < 80. && self.rng.f() < dt * 25. { self.smoke(p) }
    }
    /// The radar aircraft watching for one side, if it still flies.
    pub fn watcher(&self, red: bool) -> Option<usize> { (1..self.jets.len()).find(|i| { let j = &self.jets[*i]; !j.dead && j.enemy == red && j.big.is_some_and(|k| BIGS[k].radar) }) }
    /// Is an enemy aircraft on the chart? With a radar aircraft up, every one is. Without, only what someone or something of ours is near to.
    pub fn known(&self, i: usize) -> bool {
        if !matches!(self.mission, Mission::War | Mission::Free) { return true } let (me, e) = (&self.jets[0], &self.jets[i]); let red = self.red(); self.watcher(red).is_some() || self.ground_eyes(red, e) || self.on_radar(i) || me.pos.distance(e.pos) < 15000. || self.lock == Some(i)
            || here().bases.iter().any(|b| b.ours != red && b.at.distance(e.pos.truncate()) < 45000. && e.pos.z > b.z + 300.) || self.decks.iter().any(|d: &Deck| d.red == red && d.pos.distance(e.pos) < 60000.) || self.friends().any(|k| self.jets[k].big.is_none() && self.jets[k].pos.distance(e.pos) < 25000.)
    }
    #[cfg(test)] pub(crate) fn hush(&mut self) { self.warn_t = 0.; self.early_warning(0.1) }
    /// What the controller aboard says from time to time: the nearest enemy that is not on your own radar yet.
    pub(crate) fn early_warning(&mut self, dt: f32) {
        self.warn_t -= dt; if self.warn_t > 0. || self.role == Role::Host || !matches!(self.mission, Mission::War | Mission::Free) || self.jets[0].ground || self.jets[0].dead || self.seat.is_some() || self.over.is_some() { return } self.warn_t = 45.; let red = self.red();
        let Some(call) = self.watcher(red).map(|w| self.jets[w].call).or(self.controller(red)) else { if std::mem::take(&mut self.watched) { self.say(if red { "Command: we have lost Sky Eye. Nobody watches the air for you now." } else if here().chan() { "Sector: the radar stations are off the air. We cannot see them coming any more." } else { "Strike: we have lost our radar aircraft. Keep your own eyes open." }) } return }; self.watched = true; let me = self.jets[0].pos;
        let near = self.enemies().filter(|i| self.jets[*i].big.is_none() && !self.jets[*i].ground && (self.watcher(red).is_some() || self.ground_eyes(red, &self.jets[*i]))).map(|i| (i, self.jets[i].pos.distance(me))).filter(|q| q.1 < 70. * NM).min_by(|a, b| a.1.total_cmp(&b.1)); let clean = std::mem::replace(&mut self.clean, near.is_none());
        let Some((i, far)) = near else { if !clean { self.say(&format!("{call}: picture is clean.")) } return }; if self.lock == Some(i) || far < 6000. { return }
        let e = &self.jets[i]; let d = (e.pos - me).xy(); let to = -d.normalize_or(Vec2::Y); let hot = to.dot(e.f.truncate().normalize_or(Vec2::Y)); let n = self.enemies().filter(|k| self.jets[*k].pos.distance(e.pos) < 6000.).count(); let what = if n > 1 { format!("{n} bandits") } else { "bandit".into() };
        let (way, high) = if here().chan() && !red { ("vector", "angels ") } else { ("bearing", "") }; self.say(&format!("{call}: {what}, {way} {:03.0}, {:.0} miles, {high}{:.0}{}, {}.", d.x.atan2(d.y).to_degrees().rem_euclid(360.), far / NM, (e.pos.z * FT / 1000.).round(), if high.is_empty() { " thousand" } else { "" }, if hot > 0.7 { "coming at you" } else if hot < -0.7 { "going away" } else { "crossing" }))
    }
    /// What the radars on the ground see for one side. Those of North Vietnam see all that flies above 600 m, so its pilots have a controller without any radar aircraft. In 1940 only the British have such stations, and each one that is bombed leaves a gap; by 1944 both sides have plenty.
    fn ground_eyes(&self, red: bool, j: &Jet) -> bool {
        if here().britain() { !red && j.pos.z > 300. && self.targets.iter().any(|q| q.kind == Kind::Radar && q.hp > 0. && q.pos.truncate().distance(j.pos.truncate()) < crate::channel::CHAIN_SEES) } else if here().chan() { j.pos.z > 300. } else { here().nam() && !here().pac() && red && j.pos.z > 600. }
    }
    fn controller(&self, red: bool) -> Option<&'static str> { if here().britain() { (!red && self.targets.iter().any(|q| q.kind == Kind::Radar && q.hp > 0.)).then_some("Sector") } else { (here().chan() || here().nam() && red && !here().pac()).then_some("Control") } }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::Land, sim::{loads, Ctl, shore}, war::{Duty, War}};
    fn land() -> &'static Land { crate::sim::country() }
    #[test] fn the_timetable_is_flyable() {
        for n in 0..routes().len() { let b = &BIGS[routes()[n].0]; let (mut ground, mut high, mut t) = (0, 0f32, 0.); let mut last = place(land(), n, 0.); while t < 9000. { t += 2.; let now = place(land(), n, t); let d = now.0 - last.0; let what = format!("{} at {t}: {:?}", routes()[n].1, now.0); assert!(now.0.is_finite(), "{what}"); assert!(d.length() < b.speed * 2.6 + 3., "{what} jumps {}", d.length()); assert!(d.z.abs() < 60. || d.z.abs() < d.length() * 0.35, "{what} climbs {}", d.z);
                let floor = land().height(now.0.x, now.0.y); assert!(now.0.z >= floor + if now.2 == 0. { 60. } else { -6. }, "{what} is in the ground, {floor}"); if now.1 == 0. { ground += 1 } high = high.max(now.0.z); last = now }
            assert!(high > 2500., "{}: {high}", routes()[n].1); assert_eq!(ground > 20, matches!(routes()[n].2, Way::Between(..)), "{} {ground}", routes()[n].1); if let Way::Between(a, c, _) = routes()[n].2 { assert!((a >= here().homes) == b.red && (c >= here().homes) == b.red) } }
    }
    #[test] fn the_north_is_led_from_the_ground() { crate::land::go("vietnam72"); let k = crate::vietnam::MIG17; let mut f = Fight::plan(crate::sim::Mission::Free, false, 9, shore(), loads(k)[0].1, 1).flying(k); let at = f.jets[0].pos + Vec3::new(0., 40000., 0.); f.jets.truncate(1); f.jets[0].ground = false; f.jets.push(Jet::new(at.with_z(4000.), 0., 200., false)); assert!(f.known(1)); f.warn_t = 0.; f.early_warning(0.1); assert!(f.radio.iter().any(|r| r.1.contains("Control: bandit")), "{:?}", f.radio); f.jets[1].pos.z = 300.; assert!(!f.known(1)) }
    #[test] fn early_warning_ends_with_the_radar_aircraft() {
        let w = War::new(9, 1); let t = w.own(Duty::Strike, w.line(1), false); let mut f = Fight::war(&w, &t, None, 0, loads(0)[0].1, 9); assert_eq!(f.jets.iter().filter(|j| j.big.is_some()).count(), routes().len()); f.jets[0].ground = false; f.jets[0].pos = Vec3::new(20000., 0., 5000.); f.warn_t = 0.; f.early_warning(0.1); assert!(f.radio.iter().any(|r| r.1.contains("bearing")), "{:?}", f.radio);
        let far = f.enemies().find(|i| f.jets[*i].big == Some(4)).unwrap(); assert!(f.known(far)); while let Some(i) = f.watcher(false) { f.hurt(i, 500., "Shot down", i) } assert!(!f.known(far)); f.warn_t = 0.; f.early_warning(0.1); assert!(f.radio.last().unwrap().1.contains("lost our radar"));
    }
    #[test] fn they_fly_on_beside_the_player() { let mut f = Fight::plan(Mission::Free, false, 3, shore(), loads(2)[0].1, 1).flying(2); let was: Vec<Vec3> = f.jets.iter().map(|j| j.pos).collect(); for _ in 0..240 { f.step(Ctl::default(), 1. / 30.) } let mut n = 0; for (i, j) in f.jets.iter().enumerate().filter(|(_, j)| j.big.is_some()) { assert!(!j.dead && (j.f.length() - 1.).abs() < 0.01 && j.f.dot(j.u).abs() < 0.01); n += (j.pos.distance(was[i]) > 500.) as usize } assert!(n > 5, "{n}") }
}

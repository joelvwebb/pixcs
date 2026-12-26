//! Wingmen: they wait on the next parking places, take off after you, hold formation, fight for you and take orders by radio.
use crate::{land::{Base, RUNWAY}, ramp::spot, sim::{Arm, Bomb, Ctl, Deed, Fight, Jet, Load, Missile, Role, WHEELS}};
use macroquad::math::{vec2, vec3, Vec3};

/// The most wingmen one pilot can take: a flight of four.
pub const WING: usize = 3;
pub const NAMES: [&str; 4] = ["One", "Two", "Three", "Four"];
/// What a wingman is told to do. Left alone they stay close and take whoever comes near.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Job { Cover, Jet(usize), Bomb(usize) }
impl Fight {
    /// Wingmen loaded like the player.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn with_wingmen(self, n: usize) -> Fight { let l = self.jets[0].stores; self.with_mates(&vec![l; n]) }
    /// Up to three wingmen in the same kind of aircraft as the player, each with a load of its own.
    pub fn with_mates(mut self, loads: &[Load]) -> Fight {
        for (k, l) in (1..=WING).zip(loads) { let me = &self.jets[0]; let mut j = Jet::new(me.pos, me.heading().to_radians(), me.speed(), me.enemy); (j.kind, j.stores, j.kit, j.lead, j.job) = (me.kind, *l, *l, Some(k), Job::Cover); j.rounds = j.air().rounds; j.look_t = 0.; j.fuel = j.full();
            if me.ground { (j.ground, j.gear, j.gear_at, j.power, j.spool) = (true, true, 1., 0., 0.) } else { j.pos += slot(me, k) } self.jets.push(j); let i = self.jets.len() - 1; self.hold_place(i, k) } self
    }
    /// Wingmen still flying or waiting to.
    pub fn wingmen(&self) -> impl Iterator<Item = usize> + '_ { (1..self.jets.len()).filter(|i| self.jets[*i].lead.is_some() && !self.jets[*i].dead) }
    /// Stand on the parking place `k` further along than the player's, also when the ship under it moves.
    fn hold_place(&mut self, i: usize, k: usize) {
        if !self.jets[i].ground { return } if self.role == Role::Host { let b = &self.jets[self.jets[i].boss]; if b.ground { self.jets[i].pos = b.pos } return } let (p, kind) = (self.jets[i].pos, self.jets[i].kind); let n = self.spot + k; let (at, h, v) = if let Some(d) = self.decks.iter().find(|d| d.over(p)) { let q = spot(Some(d.red), kind, n); (d.world(q.0), d.heading + q.1, d.vel()) } else { let b = Base::near(p); let q = spot(None, kind, n); (b.world(q.0.x, q.0.y), b.heading + q.1, Vec3::ZERO) };
        let a = h.to_radians(); let j = &mut self.jets[i]; (j.pos, j.vel, j.f, j.u) = (at + Vec3::Z * WHEELS, v, vec3(a.sin(), a.cos(), 0.), Vec3::Z); j.r = j.f.cross(j.u)
    }
    /// What wingman `i` does now. None while they wait on the ground.
    pub(crate) fn wing_way(&mut self, i: usize, dt: f32) -> Option<Ctl> {
        let k = self.jets[i].lead.unwrap(); let name = NAMES[k.min(WING)]; let boss = self.jets[i].boss;
        if self.jets[i].ground {
            if self.jets[boss].aloft < 6. * k as f32 { self.hold_place(i, k); return None }
            // shortcut: a wingman is lifted from the parking place to the end of the runway or the bow; let them taxi if someone sits and watches
            let p = self.jets[i].pos; let (at, h) = if let Some(d) = self.decks.iter().find(|d| d.over(p)) { (d.world(d.cats()[k % 2] + vec2(0., 160.)), d.heading) } else { let b = Base::near(p); let q = b.local(self.jets[boss].pos).y.signum(); (b.world(0., q * RUNWAY.1), b.heading + if q < 0. { 180. } else { 0. }) };
            let (kind, stores, kit) = (self.jets[i].kind, self.jets[i].stores, self.jets[i].kit); let mut j = Jet::new(at + Vec3::Z * 45., h.to_radians(), 115., self.jets[i].enemy); (j.kind, j.stores, j.kit, j.lead, j.job, j.boss) = (kind, stores, kit, Some(k), Job::Cover, boss); j.rounds = j.air().rounds; j.power = 1.; j.spool = 1.; self.jets[i] = j; self.tell(boss, &format!("{name}: airborne, joining on you.")); return Some(Ctl { power: 1., pitch: 0.2, ..Default::default() })
        }
        let full = self.jets[i].full(); self.jets[i].fuel = full * 0.7; let lead = &self.jets[boss]; let up = !lead.ground && !lead.dead && self.seat.is_none(); let red = lead.enemy; let (at, dir, speed) = (lead.pos, lead.vel.normalize_or(Vec3::Y), lead.speed()); let goal = at + slot(lead, k);
        let job = match self.jets[i].job { Job::Jet(t) if self.jets[t].dead => Job::Cover, Job::Bomb(t) if self.targets[t].hp <= 0. || self.fits(i, t).is_none() => Job::Cover, j => j }; self.jets[i].job = job;
        // whoever is close to the flight, looked for about once a second
        self.jets[i].look_t -= dt; if self.jets[i].look_t <= 0. { self.jets[i].look_t = 1.; self.jets[i].foe = if let Job::Jet(t) = job { Some(t) } else if job == Job::Cover && up { (1..self.jets.len()).filter(|e| self.jets[*e].enemy != red && !self.jets[*e].dead && !self.jets[*e].ground && !(self.human(*e) && self.sheltered(*e))).filter(|e| !self.jets[*e].drone && self.jets[*e].pos.distance(at) < 11000.).min_by(|a, b| self.jets[*a].pos.distance_squared(at).total_cmp(&self.jets[*b].pos.distance_squared(at))) } else { None } }
        if let Some(t) = self.jets[i].foe.filter(|t| !self.jets[*t].dead) { self.jets[i].post = self.jets[i].pos; return Some(self.pilot(i, t)) }
        let j = &self.jets[i]; let fish = matches!(job, Job::Bomb(t) if self.fits(i, t) == Some(Arm::Torpedo)); let ahead = j.pos + j.vel * 5.; let ground = self.land.top(ahead.x, ahead.y).max(self.land.top(j.pos.x, j.pos.y)); if ahead.z.min(j.pos.z) - ground < if fish { 25. } else { 120. } && !(up && at.z - ground < 300. && j.pos.z > ground + 40.) { return Some(Ctl { power: 0.95, ..self.chase(i, vec3(j.vel.x, j.vel.y, 0.).normalize_or_zero() + Vec3::Z * 0.5, 1.) }) }
        if let Job::Bomb(t) = job {
            let arm = self.fits(i, t).unwrap(); let mut q = self.targets[t].pos; if fish { let a = self.targets[t].heading.to_radians(); q += vec3(a.sin(), a.cos(), 0.) * self.targets[t].drive * (q.distance(j.pos) / 17.).min(110.) } let d = (q - j.pos).truncate(); let high = (j.pos.z - q.z).max(100.); let fall = j.speed() * (2. * high / 9.81).sqrt(); let run = d.normalize_or_zero().dot(j.vel.truncate().normalize_or_zero());
            let far = match arm { Arm::Harpoon => 38000., Arm::Harm => 22000., Arm::Maverick => 9000., Arm::Rocket => 2200., Arm::Torpedo => 1500., _ => fall };
            if d.length() < far && run > 0.96 && (fish && j.pos.z < 100. || !fish && high > if arm.bomb() { 400. } else { 50. }) && self.land.sees(j.pos, q + Vec3::Z * 8.) {
                let n = match arm { Arm::Rocket => 7, Arm::Small => 6, Arm::Mk82 | Arm::Rockeye => 2, _ => 1 }.min(j.stores[arm as usize]);
                if arm.bomb() { for k in 0..n { let mut b = Bomb::new(j, arm, (!fish).then_some(t), q); if arm == Arm::Rocket { b.vel = (q - b.pos).normalize() * 640. } b.pos -= j.f * 6. * k as f32; b.vel.z = b.vel.z.min(0.); if fish { b.vel = d.normalize().extend(0.) * 65. } b.from = boss; self.bombs.push(b) } }
                else { let m = Missile { pos: j.pos - j.u * 2. + j.f * 4., vel: j.vel + j.f * 20., target: None, mark: Some(t), arm, t: 0., enemy: j.enemy, radar: false, by: None, from: boss }; self.fire(m) }
                let j = &mut self.jets[i]; j.stores[arm as usize] -= n; j.job = Job::Cover; j.bay = 3.; self.tell(boss, &format!("{name}: {} away.", match arm { Arm::Rocket => "rockets", Arm::Harm | Arm::Maverick | Arm::Harpoon => "missile", Arm::Torpedo => "torpedo", _ => "bombs" })) }
            else { let near = d.length() < far + 900.; let climb = if fish { ((60. - j.pos.z) / 500.).clamp(-0.22, 0.2) - j.vel.z / 120. } else { ((q.z + 1500. - j.pos.z) / 3000.).clamp(-0.3, 0.35) }; let way = if d.length() < 2500. && run < 0.5 { j.vel.truncate().normalize_or_zero() } else { d.normalize_or_zero() }; if near { self.jets[i].bay = 3. } let j = &self.jets[i]; return Some(Ctl { power: (0.7 + (if fish { 90. } else { 215. } - j.speed()) * 0.02).clamp(0.3, 1.), ..self.chase(i, way.extend(climb), 0.7) }) }
        }
        if !up { let j = &mut self.jets[i]; j.post = at + Vec3::Z * (1500. + 200. * k as f32); return Some(self.orbit(i)) }
        let j = &self.jets[i]; let gap = goal - j.pos; let behind = gap.dot(dir); let want = speed + (behind * 0.12).clamp(-25., 110.); let v = j.speed(); let to = gap + dir * (speed * 4.).max(300.);
        Some(Ctl { power: (0.62 + (want - v) * 0.03).clamp(0.1, 1.), brake: ((v - want) / 25.).clamp(0., 1.), ..self.chase(i, to, 0.75) })
    }
    /// The best thing wingman `i` still carries for a target on the ground or the water.
    fn fits(&self, i: usize, t: usize) -> Option<Arm> {
        let (j, k) = (&self.jets[i], self.targets[t].kind); let of = |v: &[Arm]| v.iter().copied().find(|a| j.stores[*a as usize] > 0);
        if k.ship() { of(&[Arm::Harpoon, Arm::Torpedo, Arm::Heavy, Arm::Maverick, Arm::Gbu12, Arm::Mk82, Arm::Small, Arm::Rockeye, Arm::Rocket]) } else { of(if k.reach() > 0. { &[Arm::Harm] } else { &[] }).or_else(|| of(&[Arm::Maverick, Arm::Gbu12, Arm::Rockeye, Arm::Heavy, Arm::Mk82, Arm::Small, Arm::Rocket])) }
    }
    /// Send every wingman after what the player has picked out: the locked jet, or the marked target.
    pub fn wing_attack(&mut self) -> String {
        let job = if let (Some(m), true) = (self.mark, self.mode == crate::sim::Mode::Ground) { Job::Bomb(m) } else if let Some(l) = self.lock { Job::Jet(l) } else if let Some(m) = self.mark { Job::Bomb(m) } else { return "Two: I need a target. Lock or mark one first.".into() };
        let v: Vec<usize> = self.wingmen().filter(|i| !self.jets[*i].ground && (!matches!(job, Job::Bomb(_)) || self.role == Role::Guest || matches!(job, Job::Bomb(t) if self.fits(*i, t).is_some()))).collect(); if self.role == Role::Guest { self.deeds.push(Deed::Wing(job)) } for i in &v { (self.jets[*i].job, self.jets[*i].foe, self.jets[*i].look_t) = (job, None, 0.) }
        if v.is_empty() { "Two: we carry nothing for that.".into() } else { format!("{}: engaging your target.", NAMES[self.jets[v[0]].lead.unwrap().min(WING)]) }
    }
    /// The server passes a guest's order on to that guest's wingmen.
    pub(crate) fn send_wing(&mut self, boss: usize, job: Job) { for i in 0..self.jets.len() { let j = &self.jets[i]; if j.boss != boss || j.lead.is_none() || j.dead || j.ground || matches!(job, Job::Bomb(t) if self.fits(i, t).is_none()) { continue } let j = &mut self.jets[i]; (j.job, j.foe, j.look_t) = (job, None, if job == Job::Cover { 12. } else { 0. }) } }
    pub fn wing_join(&mut self) -> String { if self.role == Role::Guest { self.deeds.push(Deed::Wing(Job::Cover)) } let v: Vec<usize> = self.wingmen().collect(); for i in v { (self.jets[i].job, self.jets[i].foe, self.jets[i].look_t) = (Job::Cover, None, 12.) } "Two: coming back to you.".into() }
}
/// Where wingman `k` flies, seen from the leader: right and behind, left and behind, and further out on the right.
fn slot(lead: &Jet, k: usize) -> Vec3 { let d = vec3(lead.vel.x, lead.vel.y, 0.).normalize_or(Vec3::Y); d.cross(Vec3::Z) * [55., -55., 110.][(k - 1) % WING] - d * if k > 2 { 150. } else { 75. } + Vec3::Z * 8. }

#[cfg(test)]
mod tests { use crate::{land::here, sim::liaoning};
    #[test] fn wingmen_help_an_intercept() { let mut f = super::Fight::plan(crate::sim::Mission::Intercept, false, 1, 0, crate::sim::LOADS[1].1, 1).with_wingmen(2); assert_eq!(f.goal(), (0, 3)); for j in f.jets.iter_mut().skip(1).filter(|j| j.enemy) { j.dead = true } assert_eq!(f.goal(), (3, 3)); }
    use super::*; use crate::sim::{Mission, Mode, LOADS, shore};
    fn cruise(f: &mut Fight, p: Vec3, secs: f32, bank: f32) { let mut j = Jet::new(p, 0.4, 210., f.red()); j.power = 0.7; j.hp = 1e6; f.jets[0] = j; let end = f.t + secs; while f.t < end && f.over.is_none() { let j = &f.jets[0]; let c = Ctl { power: (0.65 + (210. - j.speed()) * 0.05).clamp(0., 0.9), pitch: ((3000. - j.pos.z) / 2000. - j.vel.z / 200.).clamp(-0.3, 0.3), roll: ((bank + j.r.z) * 2.).clamp(-1., 1.), ..Default::default() }; f.step(c, 1. / 60.) } }
    #[test] fn wingmen_take_off_and_keep_formation() {
        { for (start, kind) in [(0, 0), (0, 1), (here().homes, 5), (shore(), 2), (shore(), 3), (liaoning(), 9)] { let f = Fight::plan(Mission::Free, false, 3, start, LOADS[0].1, 1); let mut f = f.flying(kind).with_wingmen(3); let v: Vec<usize> = f.wingmen().collect(); assert_eq!(v.len(), 3);
            for _ in 0..600 { f.step(Ctl::default(), 1. / 60.) } assert!(v.iter().all(|i| f.jets[*i].ground && f.jets[*i].pos.distance(f.jets[0].pos) > 14.)); let p = f.jets[0].pos + vec3(0., 0., 3000.); cruise(&mut f, p, 150., 0.);
            for i in &v { let d = f.jets[*i].pos.distance(f.jets[0].pos + slot(&f.jets[0], f.jets[*i].lead.unwrap())); assert!(!f.jets[*i].dead && d < 160., "start {start} kind {kind}: {d} m off station, {:?}", f.radio.last()) } cruise(&mut f, vec3(0., 0., 3000.), 0.1, 0.); } }
    }
    #[test] fn wingmen_do_as_they_are_told() {
        // a bomb on a marked target
        let mut f = Fight::plan(Mission::Strike, false, 3, 0, LOADS[2].1, 1).with_wingmen(1); let i = f.wingmen().next().unwrap(); f.jets[1..i].iter_mut().for_each(|j| j.dead = true); f.jets[0].aloft = 30.; let q = f.targets[0].pos; let p = q + vec3(-3000., -9000., 3000.); f.jets[0].ground = false; f.jets[0].pos = p; f.step(Ctl::default(), 0.02); f.jets[i].pos = p + vec3(60., -80., 0.); f.mark = Some(0); f.mode = Mode::Ground; assert!(f.wing_attack().contains("engaging")); cruise(&mut f, p, 90., 0.3); assert!(f.targets[0].hp <= 0. && f.jets[i].stores[4] == LOADS[2].1[4] - 1, "{:?}", f.radio);
        // each weapon a wingman can carry is used on what it is for, and only then
        for (arm, k) in [(Arm::Maverick, 0), (Arm::Gbu12, 0), (Arm::Harm, 5), (Arm::Rockeye, 0), (Arm::Rocket, 0)] { let mut l = [0; 15]; l[arm as usize] = 14; let mut f = Fight::plan(Mission::Strike, false, 3, 0, LOADS[0].1, 1).with_mates(&[l]); let i = f.wingmen().next().unwrap(); f.jets[1..i].iter_mut().for_each(|j| j.dead = true); f.jets[0].aloft = 30.; let q = f.targets[k].pos; let p = q + vec3(-3000., -9000., 3000.); f.jets[0].ground = false; f.jets[0].pos = p; f.step(Ctl::default(), 0.02); f.jets[i].pos = p + vec3(60., -80., 0.); f.mark = Some(k); f.mode = Mode::Ground; assert!(f.wing_attack().contains("engaging"), "{arm:?}"); cruise(&mut f, p, 100., 0.3); assert!(f.jets[i].stores[arm as usize] < 14, "{arm:?} was never used"); assert!(f.targets[k].hp <= 0., "{arm:?} left {} of target {k}", f.targets[k].hp) }
        let mut f = Fight::plan(Mission::Strike, false, 3, 0, LOADS[2].1, 1).with_mates(&[[0; 15]]); let i = f.wingmen().next().unwrap(); f.jets[i].ground = false; f.mark = Some(0); f.mode = Mode::Ground; assert!(f.wing_attack().contains("nothing for that"));
        // and a jet that comes near, without being told
        let mut won = 0; for s in 0..8 { let mut f = Fight::plan(Mission::Duel, false, s * 77 + 3, 0, LOADS[1].1, 1).with_wingmen(1); f.jets[0].hp = 1e6; let p = f.jets[0].pos; cruise(&mut f, p, 150., 0.2); won += f.jets[1..].iter().any(|j| j.enemy && j.dead) as u32; } println!("wingmen win {won} of 8 fights on their own"); assert!(won >= 4);
    }
}

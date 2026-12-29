//! The second voice in the cockpit: the radar officer of the F-14, the back-seaters of the F-4, F-101, Tornado and MiG-31, the men on the right in the F-111 and Su-24, and the bombardier-navigator of the A-6.
//! They answer the questions of the radio menu, speak up when something happens, and can work the decoys.
use crate::{ramp::Call, sim::{store, Arm, Ctl, Fight, Kind, Mode, FT, KT, NM}};
use macroquad::math::{Vec3, Vec3Swizzles};

/// What a crew remembers between two words. `lock` and `mark` are the last ones spoken about.
#[derive(Default, Clone)]
pub struct Rio { pub open: bool, pub decoys: bool, pub hush: bool, next: f32, lock: Option<usize>, mark: Option<usize>, since: f32, ready: bool, pub(crate) stores: u32, active: bool, six: f32, fuel: u8, checks: bool, ball: bool, ridge: f32, step: usize }
/// Feet above the ground, and what the gunner calls out in a dive.
const DIVE: [(u32, &str); 7] = [(8000, "eight thousand."), (6000, "six thousand."), (5000, "five."), (4000, "four."), (3000, "three. Stand by!"), (2000, "two thousand. Drop!"), (1300, "pull out! Pull out!")];
/// Who talks, if anyone does.
pub fn mate(make: usize) -> Option<&'static str> { match make { 72 | 79 | 84 | 85 | 92 => return Some("WSO"), 88 | 91 => return Some("Navigator"), 56 | 137 => return Some("WSO"), 58 | 64 | 138 => return Some("Navigator"), 160 | 162 | 165 | 170 | 171 | 174 => return Some("Gunner"), 136 => return Some("EWO"), _ => {} } match crate::sim::base(make) { 5 => Some("RIO"), 10 | 15 => Some("WSO"), 13 => Some("BN"), 30..=32 | 35 | 36 | 39 | 41..=43 | 53 | 117..=122 | 145 | 160 => Some("Gunner"), _ => None } }

impl Fight {
    /// Degrees right of the nose, seen on the map.
    pub fn off_nose(&self, p: Vec3) -> f32 { let j = &self.jets[0]; let d = p - j.pos; (d.x.atan2(d.y).to_degrees() - j.heading() + 540.).rem_euclid(360.) - 180. }
    /// "2 o'clock high".
    pub fn clock_of(&self, p: Vec3) -> String { let d = p - self.jets[0].pos; let n = ((self.off_nose(p) + 375.) / 30.) as i32 % 12; let up = (d.z / d.xy().length().max(1.)).atan().to_degrees(); format!("{} o'clock{}", if n == 0 { 12 } else { n }, if up > 12. { " high" } else if up < -12. { " low" } else { "" }) }
    fn far(&self, p: Vec3) -> String { let m = p.distance(self.jets[0].pos) / NM; if m < 9.5 { format!("{m:.1} miles") } else { format!("{m:.0} miles") } }
    fn bearing(&self, p: Vec3) -> String { let a = self.off_nose(p); if a.abs() < 4. { "on the nose".into() } else { format!("{:.0} {}", a.abs(), if a > 0. { "right" } else { "left" }) } }
    fn closure(&self, i: usize) -> f32 { let (a, b) = (&self.jets[0], &self.jets[i]); (a.vel - b.vel).dot((b.pos - a.pos).normalize_or_zero()) * KT }
    fn contact(&self, i: usize) -> String { let e = &self.jets[i]; let up = ((e.pos.z - self.jets[0].pos.z) * FT / 1000.).round() as i32; format!("{}, {}, {}{}, closure {:.0}", e.called(), self.bearing(e.pos), self.far(e.pos), match up { 0 => ", level".into(), n if n > 0 => format!(", {n} high"), n => format!(", {} low", -n) }, (self.closure(i) / 10.).round() * 10.) }
    /// What the crew sees: the radar's contacts, and whoever is near.
    fn seen(&self) -> Vec<usize> { let near = |i: &usize| self.jets[*i].pos.distance(self.jets[0].pos); let mut v: Vec<usize> = self.enemies().filter(|i| self.on_radar(*i) || near(i) < 9000. && self.land.sees(self.jets[0].pos, self.jets[*i].pos)).collect(); v.sort_by(|a, b| near(a).total_cmp(&near(b))); v }
    /// Someone behind who could shoot.
    fn chaser(&self) -> Option<usize> { let j = &self.jets[0]; self.enemies().filter(|i| { let e = &self.jets[*i]; let d = e.pos - j.pos; !e.drone && !e.raid && d.length() < 7000. && d.normalize_or_zero().dot(j.f) < -0.3 && -d.normalize_or_zero().dot(e.f) > 0.5 && self.land.sees(j.pos, e.pos) }).min_by(|a, b| self.jets[*a].pos.distance(j.pos).total_cmp(&self.jets[*b].pos.distance(j.pos))) }
    fn mutter(&mut self, s: String) { if let Some(who) = mate(self.jets[0].make()) { self.rio.next = self.t + 2.2; self.say(&format!("{who}: {s}")) } }

    /// What can be asked, once the menu is open.
    pub(crate) fn asks(&self) -> Vec<(Call, String)> {
        let mut v = vec![]; let mut add = |c, s: &str| v.push((c, s.to_string())); if mate(self.jets[0].make()) == Some("Gunner") { add(Call::Picture, "What do you see?"); add(Call::Six, "Check six"); add(Call::Home, "Fuel, and the way home"); add(Call::Hush, if self.rio.hush { "Talk to me again" } else { "Only the important things" }); return v }
        if crate::sim::base(self.jets[0].make()) == 13 { add(Call::Mark, "Find me a target") } else { add(Call::Near, "Lock the nearest"); }
        add(Call::Picture, "What do you see?"); add(Call::Six, "Check six"); add(Call::Weapon, "Next weapon"); add(Call::Jam, if self.jets[0].jam { "Jammer off" } else { "Jammer on" }); add(Call::Decoys, if self.rio.decoys { "I work chaff and flares" } else { "You work chaff and flares" });
        add(Call::Home, "Fuel, and the way home"); add(Call::Hush, if self.rio.hush { "Talk to me again" } else { "Only the important things" }); v
    }
    pub(crate) fn ask(&mut self, c: Call) {
        let make = crate::sim::base(self.jets[0].make()); let s = match c {
            Call::Near => { let v = self.seen(); match v.iter().find(|i| self.on_radar(**i)) { Some(i) => { let i = *i; (self.lock, self.rio.lock) = (Some(i), Some(i)); if self.mode != Mode::Air { self.set_mode(Mode::Air) } format!("locked, {}.", self.contact(i)) } None => "nothing on the radar. Turn us towards them.".into() } }
            Call::Mark => { let had = self.mark; if self.mode != Mode::Ground { self.set_mode(Mode::Ground) } if self.mark.is_none() || self.mark == had { self.next_target() } self.rio.mark = self.mark; match self.mark { Some(m) => self.found(m), None => "nothing ahead of us. Try another heading.".into() } }
            Call::Picture if mate(make) == Some("Gunner") => { let v = self.seen(); match v.first() { None => "nobody up here but us.".into(), Some(i) => { let e = &self.jets[*i]; format!("{}{}, {}, {}.", if v.len() > 1 { format!("{} of them. Nearest: ", v.len()) } else { String::new() }, e.called(), self.clock_of(e.pos), self.far(e.pos)) } } }
            Call::Picture => { let v = self.seen(); let ground = if make == 13 { self.marks().len() } else { 0 }; let mut s = match v.len() { 0 => "picture is clean".to_string(), 1 => format!("one contact, {}", self.contact(v[0])), n => format!("{n} contacts, nearest {}", self.contact(v[0])) }; if ground > 0 { s += &format!(". On the ground, {ground} targets ahead") } s + "." }
            Call::Six => match self.chaser() { Some(i) => { let p = self.jets[i].pos; format!("bandit, {}, {}. {}!", self.clock_of(p), self.far(p), self.turn(p, false)) } None => "six is clear.".into() },
            Call::Weapon => { self.next_weapon(); let k = self.arm as usize; if self.arm == Arm::Gun { format!("{}, {:.0} rounds.", store(0, self.jets[0].make()).0, self.jets[0].rounds) } else { format!("{}, {} left.", store(k, self.jets[0].make()).0, self.jets[0].stores[k]) } }
            Call::Jam => { let j = &mut self.jets[0]; j.jam = !j.jam; if j.jam { "music is on." } else { "music is off." }.into() }
            Call::Decoys => { self.rio.decoys = !self.rio.decoys; if self.rio.decoys { "I have the chaff and flares. You just fly." } else { "chaff and flares are yours." }.into() }
            Call::Home => { let naval = self.afloat(); if self.way != 1 && self.way != 2 { self.way = if naval && self.jets[0].pos.distance(self.steer_to(2).1) < self.jets[0].pos.distance(self.steer_to(1).1) { 2 } else { 1 } } if self.lost() { let (_, _, name) = self.steer_to(self.way); let d = self.onward().1; let j = &self.jets[0]; let s = format!("fuel {:.0} percent. By my plot, {name} is about {:03.0}, {:.0} miles.", j.fuel / j.full() * 100., (d.x.atan2(d.y).to_degrees() / 10.).round().rem_euclid(36.) * 10., (d.length() / NM).round()); return self.mutter(s) } let (_, p, name) = self.steer_to(self.way); let d = p - self.jets[0].pos; let j = &self.jets[0]; format!("{:.0} hundred pounds, {:.0} percent. {name} is {:03.0}, {}.", j.fuel * 0.022046, j.fuel / j.full() * 100., d.x.atan2(d.y).to_degrees().rem_euclid(360.), self.far(p)) }
            Call::Hush => { self.rio.hush = !self.rio.hush; if self.rio.hush { "I will keep it short." } else { "talking." }.into() }
            _ => return };
        self.mutter(s)
    }
    fn found(&self, m: usize) -> String { let q = &self.targets[m]; let red = self.red(); format!("{}, {}, {}{}.", q.kind.name(red).to_lowercase(), self.bearing(q.pos), self.far(q.pos), if self.arm == Arm::Gbu12 { ". Laser is ready" } else if matches!(q.kind, Kind::Launcher | Kind::Hawk | Kind::Destroyer | Kind::Escort) { ". It shoots back" } else { "" }) }
    /// Which way to break: a radar missile goes on the wing, everything else means turning into it.
    pub fn turn(&self, p: Vec3, radar: bool) -> &'static str { let a = self.off_nose(p); if radar && a.abs() < 70. { if a > 0. { "Break left" } else { "Break right" } } else if radar && a.abs() < 110. { "Hold it there" } else if a > 0. { "Break right" } else { "Break left" } }
    /// The crew's hands on the decoy buttons.
    pub(crate) fn hands(&self, c: Ctl) -> Ctl { if !self.rio.decoys || mate(self.jets[0].make()).is_none() || self.seat.is_some() || self.jets[0].dead { return c } let Some(m) = self.incoming(0).filter(|m| m.pos.distance(self.jets[0].pos) < 3000.) else { return c }; Ctl { chaff: c.chaff || m.radar, flare: c.flare || !m.radar, ..c } }
    /// Once a tick: is there something worth saying? One thing at a time, the urgent ones first. Missiles are called by `alarm` in dodge.rs.
    pub(crate) fn crew_talk(&mut self) {
        let make = crate::sim::base(self.jets[0].make()); if mate(make).is_none() || self.jets[0].dead || self.seat.is_some() || self.over.is_some() || self.t < self.rio.next { return } if self.jets[0].ground { let Rio { decoys, hush, .. } = self.rio; self.rio = Rio { decoys, hush, open: self.rio.open, ..Rio::default() }; return } let quiet = self.rio.hush; let me = &self.jets[0]; let t = self.t; let low = me.pos.z - self.land.height(me.pos.x, me.pos.y);
        if t > self.rio.six { self.rio.six = t + 1.; if let Some(i) = self.chaser() { self.rio.six = t + 14.; let p = self.jets[i].pos; let s = format!("check six! Bandit, {}, {}. {}!", self.clock_of(p), self.far(p), self.turn(p, false)); return self.mutter(s) } }
        let part = me.fuel / me.full(); let level = if part < 0.14 { 2 } else { (part < 0.32) as u8 }; if level > self.rio.fuel { self.rio.fuel = level; return self.mutter(if level == 2 { "bingo fuel. We go home now." } else { "joker fuel. Finish up here." }.into()) } if level == 0 { self.rio.fuel = 0 }
        if mate(make) == Some("Gunner") {       // the pilot looks through the sight, so the gunner reads the altimeter aloud
            if me.vel.z > me.speed() * -0.5 { self.rio.step = 0; return } let n = DIVE.iter().filter(|s| low * FT < s.0 as f32).count(); if n <= self.rio.step { return } let first = self.rio.step == 0; self.rio.step = n; if first && low * FT < DIVE[n - 1].0 as f32 - 500. { return } self.mutter(DIVE[n - 1].1.into()); self.rio.next = self.t + 0.4; return }
        // the bombardier watches the ground ahead on his radar when it is dark or thick
        if make == 13 && me.gear_at < 0.5 && t > self.rio.ridge { self.rio.ridge = t + 0.5; let p = me.pos + me.vel * 9.; if self.land.top(p.x, p.y) + 60. > p.z && me.vel.length() > 80. && low < 1500. { self.rio.ridge = t + 9.; return self.mutter("terrain ahead. Pull up!".into()) } }
        let k = self.arm as usize; let left = me.stores.iter().enumerate().filter(|(k, _)| *k != 8).map(|q| q.1).sum::<u32>(); let shot = left < self.rio.stores; self.rio.stores = left;
        if shot { let s = match self.arm { Arm::Phoenix => if make == 15 { "R-33 is away. Keep him ahead of us until it hits." } else if make != 5 && make != 54 { "The long one is away. It finds its own way." } else { "Fox three, Phoenix is away." }.into(), Arm::Aim120 => "Fox one. Keep the nose on him.".to_string(), Arm::Aim9 => "Fox two!".into(), Arm::Gbu12 => format!("bomb away, {:.0} seconds. Keep it in sight.", self.impact().1), Arm::Mk82 | Arm::Rockeye => format!("bombs away, {:.0} seconds.", self.impact().1), Arm::Harpoon => "Bruiser! Harpoon away.".into(), Arm::Harm => "Magnum! HARM away.".into(), Arm::Maverick => "Rifle! Maverick away.".into(), _ => return }; self.rio.active = false; return self.mutter(s) }
        if make == 5 && !self.rio.active { if self.missiles.iter().any(|m| m.from == 0 && m.enemy == me.enemy && m.arm == Arm::Phoenix && m.target.is_some_and(|k| self.jets.get(k).is_some_and(|e| e.pos.distance(m.pos) < 15000.))) { self.rio.active = true; return self.mutter("pitbull. It finds its own way now, you can turn.".into()) } }
        // coming home
        if me.gear_at > 0.5 { let pad = self.pad(); if let Some(p) = pad { let (out, side, _) = p.off(me.pos); if !self.rio.checks && out < 14000. { self.rio.checks = true; let hook = p.deck.is_some() && !me.hook; return self.mutter(if hook { "gear is down. Hook is UP, put it down." } else { "gear down, locks good. Harness tight." }.into()) } if p.deck.is_some() && !self.rio.ball && (200. ..1500.).contains(&out) && side.abs() < 8. { self.rio.ball = true; let s = format!("{}, ball, {:.1}.", if make == 5 { "Tomcat" } else if make == 13 { "Intruder" } else { "Phantom" }, me.fuel * 2.2046 / 1000.); return self.mutter(s) } } return } (self.rio.checks, self.rio.ball) = (false, false);
        if self.mode == Mode::Ground { let ready = self.mark.is_some() && self.ready() && self.master; if self.mark != self.rio.mark { self.rio.mark = self.mark; if let Some(m) = self.mark.filter(|_| !quiet) { let s = self.found(m); return self.mutter(s) } } if ready && !self.rio.ready { self.rio.ready = true; return self.mutter(if self.arm == Arm::Gbu12 { "laser on, in range. Pickle when you like." } else { "in range. You are cleared hot." }.into()) } self.rio.ready = ready; return }
        if make == 13 { return }
        // the radar officer's fight: what is locked, and when to shoot
        if self.lock != self.rio.lock { if self.rio.since == 0. { self.rio.since = t; return } if t - self.rio.since < 0.8 { return } let had = self.rio.lock; (self.rio.lock, self.rio.since) = (self.lock, 0.); if quiet { return } return match self.lock { Some(i) => { let s = format!("locked, {}.", self.contact(i)); self.mutter(s) } None => if had.is_some_and(|i| self.jets.get(i).is_some_and(|e| !e.dead)) { self.mutter("lost him. Searching.".into()) } } } self.rio.since = 0.;
        let ready = k > 0 && me.stores[k] > 0 && self.arm.air() && self.mode == Mode::Air && self.master && self.ready(); if ready && !self.rio.ready { self.rio.ready = true; return self.mutter(if self.arm == Arm::Aim9 { "good tone. Shoot!" } else { "in range. Cleared to fire." }.into()) } self.rio.ready = ready
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::{loads, starts, Jet, Mission}; use macroquad::math::vec3;
    fn up(make: usize) -> Fight { let mut f = Fight::plan(Mission::Free, false, 3, starts(make).start, loads(make)[0].1, 1).flying(make); f.jets.truncate(1); let full = f.jets[0].full(); let mut j = Jet::new(vec3(0., -60000., 5000.), 0., 220., false); (j.stores, j.kind, j.fuel) = (f.load, make, full); f.jets[0] = j; f.flew = true; f.cleared = true; f.master = true; f }
    fn heard(f: &Fight, s: &str) -> bool { f.radio.iter().any(|r| r.1.contains(s)) }
    fn run(f: &mut Fight, secs: f32) { for _ in 0..(secs * 30.) as i32 { f.step(Ctl { power: 0.8, ..Default::default() }, 1. / 30.) } }
    #[test] fn every_crew_answers_every_question() {
        for (make, who) in [(5, "RIO: "), (10, "WSO: "), (13, "BN: "), (15, "WSO: ")] { let mut f = up(make); assert!(f.calls().iter().any(|c| c.0 == Call::Talk)); f.call(Call::Talk); let n = f.calls().len(); assert!((5..=8).contains(&n), "{n}");
            for (c, _) in f.calls() { let was = f.radio.len(); f.call(c); assert!(f.radio.len() == was + 1 && f.radio[was].1.starts_with(who) && f.radio[was].1.is_ascii(), "{make} {c:?}: {:?}", f.radio.last()) } assert!(f.calls().iter().any(|c| c.0 == Call::Tower)) }
        for make in [0, 11] { let mut f = up(make); f.call(Call::Talk); assert!(!f.calls().iter().any(|c| matches!(c.0, Call::Near | Call::Talk))) }
    }
    #[test] fn dropping_everything_is_no_shot() {
        let mut f = up(5); f.jets[0].stores[11] = 6; run(&mut f, 1.); let n = f.radio.len(); f.jettison(); assert!(f.jets[0].stores[3..].iter().all(|n| *n == 0)); run(&mut f, 1.); assert!(!f.radio[n..].iter().any(|r| r.1.contains("Fox") || r.1.contains("away")), "{:?}", f.radio);
    }
    #[test] fn the_radar_officer_speaks_up() {
        let mut f = up(5); let mut e = Jet::new(f.jets[0].pos + vec3(0., 30000., 1500.), 3.14, 200., true); e.drone = true; f.jets.push(e); f.pick(Arm::Phoenix); run(&mut f, 9.); assert!(heard(&f, "RIO: locked, Drone, on the nose, 1"), "{:?}", f.radio); assert!(heard(&f, "Cleared to fire"), "{:?}", f.radio);
        f.step(Ctl { power: 0.8, launch: true, ..Default::default() }, 1. / 30.); run(&mut f, 25.); assert!(heard(&f, "Fox three") && heard(&f, "pitbull"), "{:?}", f.radio); f.jets[0].fuel = f.jets[0].full() * 0.1; run(&mut f, 3.); assert!(heard(&f, "bingo"));
        let mut e = Jet::new(f.jets[0].pos - f.jets[0].f * 4000., 0., 220., true); e.f = f.jets[0].f; f.jets.push(e); run(&mut f, 3.); assert!(heard(&f, "check six"), "{:?}", f.radio);
    }
    #[test] fn an_r33_needs_the_radar_to_the_end() {
        for (turn, hits) in [(false, true), (true, false)] { let mut f = up(15); let mut e = Jet::new(f.jets[0].pos + vec3(0., 30000., 1500.), 3.14, 180., true); e.drone = true; f.jets.push(e); f.pick(Arm::Phoenix); run(&mut f, 3.); assert!(heard(&f, "WSO: locked, Drone"), "{:?}", f.radio); f.step(Ctl { power: 0.8, launch: true, ..Default::default() }, 1. / 30.); run(&mut f, 1.); assert!(heard(&f, "WSO: R-33 is away"), "{:?}", f.radio); if turn { let j = &mut f.jets[0]; (j.f, j.r, j.vel) = (-j.f, -j.r, -j.vel) } run(&mut f, 60.); assert_eq!(f.jets[1].hp < 100., hits, "turned away: {turn}"); assert!(!heard(&f, "pitbull")) }
    }
    #[test] fn the_bombardier_finds_the_target() { let mut f = up(13); f.targets.clear(); let p = f.jets[0].pos; f.targets.push(crate::sim::Target::new(f.land, p.x, p.y + 20000., Kind::Tank, false)); f.call(Call::Mark); assert!(f.mark == Some(0) && f.mode == Mode::Ground && heard(&f, "BN: tank, on the nose, 11 miles. Laser is ready"), "{:?}", f.radio) }
}

//! The wars whose rules are the common ones of war.rs and that are told apart by what is said, flown and aimed at: each is a table. sinai.rs, iran.rs and baltic.rs fill one in.
use crate::{haul::Route, land::{here, Land, World}, sim::{fighter, Brief, Jet, Kind, Mission, Target}, war::{dry, wet, Duty}};
use macroquad::prelude::{vec2, Vec2};
/// What belongs to a side comes in pairs: the defenders' first, then the attackers'.
pub struct Script {
    /// The pictures behind the menu: an aircraft, the time of day, its heading, where, and the words under it.
    pub show: [(usize, f32, f32, Vec2, &'static str); 4],
    /// Aircraft of other wars: who flies them here and what they are like.
    pub notes: &'static [(usize, &'static str, &'static str)],
    /// Which computer pilots come up: fighters, then those with bombs.
    pub crew: [[&'static [usize]; 2]; 2],
    /// Who flies straight for a target, seen from each side.
    pub raid: [usize; 2],
    /// The sky where the other side waits, for each front.
    pub over: [&'static str; 3], pub calls: [[&'static str; 10]; 2],
    /// What other people say on the radio. {who}, {place} and {n} are filled in; the last is a man who only checks in.
    pub talk: [&'static [&'static str]; 2], /// Who passes on the news.
    pub voice: [&'static str; 2], pub duty: [&'static [(Duty, &'static str)]; 2], pub briefs: [&'static [Brief]; 2],
    /// The six trucks of the single mission: where they start, and where they are going.
    pub trucks: [Vec2; 2], /// Where the intercepts begin.
    pub meet: [Vec2; 2], /// Rows of the bases that are raided in single missions: the attackers', then the defenders'.
    pub target: [usize; 2], /// What sails in the first lane, and whether a warship is with it.
    pub prey: (Kind, bool), /// The words that open an intercept, the trucks, the ships, the raid and free flight.
    pub open: [[&'static str; 5]; 2],
    /// Rows of the bases computer pilots take off from, for each front; the attackers' are counted from the first of theirs.
    pub rise: [[usize; 3]; 2], /// The defenders' fields that are bombed in the campaign.
    pub fields: [usize; 6], /// The transports that are escorted: a row of haul::BIGS, and their height.
    pub stream: (usize, f32), pub routes: &'static [Route], /// Pictures of the country, as in main.rs.
    pub views: [[f32; 7]; 18], /// The middle and scale of the map in the ready room.
    pub chart: (Vec2, f32), /// The missile that stands behind the attackers' front.
    pub sam: &'static str, /// How hard the attackers push: with fighters, and when the player only carries bombs.
    pub push: (f32, f32), }
impl World {
    pub fn script(&self) -> Option<&'static Script> { match self.id { "yom73" => Some(&crate::sinai::SCRIPT), "iran80" => Some(&crate::iran::SCRIPT), "baltic84" => Some(&crate::baltic::SCRIPT), "bering65" => Some(&crate::bering::SCRIPT), "bering30" => Some(&crate::bering::SCRIPT_30), _ => None } }
    /// Jets and missiles on several fronts, by the rules of Central Europe.
    pub fn fronted(&self) -> bool { self.euro() || self.script().is_some() }
    /// Launchers on tracks and later tanks stand at the front, not the SA-2 and the T-54.
    pub fn sa8(&self) -> bool { self.fronted() && self.year != 1965 }
}
impl Script {
    pub fn note(&self, make: usize) -> Option<(&'static str, &'static str)> { self.notes.iter().find(|n| n.0 == make).map(|n| (n.1, n.2)) }
    pub fn duty(&self, d: Duty, red: bool) -> &'static str { self.duty[red as usize].iter().find(|q| q.0 == d).map_or("", |q| q.1) }
    pub fn chatter(&self, red: bool, a: f32, b: f32, news: Option<String>) -> String {
        let pick = |v: f32, n: usize| (v * n as f32) as usize % n; let (r, all) = (red as usize, self.talk[red as usize]); let i = pick(a, all.len());
        if let (true, Some(s)) = (i == all.len() - 1, &news) { return format!("{}: {s}", self.voice[r]) }
        all[i].replace("{who}", self.calls[r][pick(b * 13. % 1., 10)]).replace("{place}", here().fronts[pick(b, 3)].0).replace("{n}", &(2 + pick(b * 7. % 1., 5)).to_string())
    }
    /// The single missions that are one task of the campaign, with the war going on round them, and where they are.
    pub fn job(&self, m: Mission, red: bool) -> Option<(Duty, Vec2)> { let w = here(); Some(match (m, red) { (Mission::Front, _) => (Duty::Support, w.fronts[0].1), (Mission::Sead, _) => (Duty::Sead, w.sites[0].1), (Mission::Escort, true) => (Duty::Defend, w.bases[self.target[0]].at), (Mission::Escort, _) => (Duty::Defend, w.cells[0].1), (Mission::Rescue, _) => (Duty::Rescue, w.downs[0].1), _ => return None }) }
    /// Who and what is there in a single mission, and what the radio says. The rest is as over Vietnam.
    pub fn lay(&self, m: Mission, red: bool, land: &'static Land) -> Option<(Vec<Jet>, Vec<Target>, &'static str)> {
        let on = |p: Vec2, k, must| Target::new(land, p.x, p.y, k, must); let (enemy, r, w) = (!red, red as usize, here());
        let jet = |p: Vec2, z: f32, n: usize| { let v = self.crew[enemy as usize][0]; let k = v[n % v.len()]; let mut j = Jet::new(p.extend(z), n as f32 * 3.14, 210., enemy); (j.kind, j.stores, j.rounds) = (k, fighter(k), 150.); j };
        let sail = |p: Vec2, k: Kind, must: bool, heading: f32| { let mut t = on(wet(p), k, must); (t.pos.z, t.drive, t.heading) = (0., 7., heading); t.calm(); t };
        Some(match m {
            Mission::Intercept => { let p = self.meet[r]; (if red { (0..4).map(|i| { let mut j = jet(p + vec2(i as f32 * 900., i as f32 * -700.), 1200., 0); (j.kind, j.raid) = (self.raid[1], true); j }).collect() } else { (0..3).map(|i| jet(p + vec2(i as f32 * 1500., i as f32 * 4000.), 4500. + i as f32 * 500., i)).collect() }, vec![], self.open[r][0]) }
            Mission::Convoy => { let [from, to] = self.trucks; let d = (to - from).normalize(); (vec![], (0..6).map(|i| { let mut t = on(from - d * i as f32 * 75., if i == 2 { Kind::Flak } else { Kind::Truck }, true); (t.drive, t.heading) = (from.distance(to) / 740., d.x.atan2(d.y).to_degrees()); t }).chain((0..2).map(|i| on(dry(from + Vec2::from_angle(i as f32 * 3.142 + 0.5) * 900.), Kind::Flak, false))).collect(), self.open[r][1]) }
            Mission::Fleet if red => { let p = if w.decks.is_empty() { w.group[0] } else { w.harbour }; (vec![jet(p + vec2(16000., 6000.), 4800., 0)], vec![sail(p, Kind::Amphib, true, 100.), sail(p + vec2(-900., 700.), Kind::Amphib, true, 100.), sail(p + vec2(1300., 900.), Kind::Escort, false, 100.), sail(p + vec2(-1900., -600.), Kind::Escort, false, 100.)], self.open[r][2]) }
            Mission::Fleet => { let p = w.lanes[0].1; let east = if w.map == 16 { 90. } else { 270. }; let mut v: Vec<Target> = (0..4).map(|i| sail(p + vec2(i as f32 * 600., (i % 2) as f32 * 800.), self.prey.0, true, east)).collect(); if self.prey.1 { v.push(sail(p + vec2(-900., 1900.), Kind::Destroyer, false, east)) } (vec![], v, self.open[r][2]) }
            Mission::Strike => { let b = &w.bases[self.target[r]]; let (a, d, k) = if red { (Kind::Hangar, Kind::Depot, Kind::Hawk) } else { (Kind::Shed, Kind::Fuel, Kind::Launcher) }; (vec![jet(b.at + vec2(if red { -9000. } else { 9000. }, 9000.), 4600., 0)], [(250., 330., a, true), (250., -330., a, true), (380., 80., d, true), (380., 120., d, true), (380., 160., d, true), (-500., -900., k, false), (620., 1300., k, false)].map(|(x, y, k, must)| on(b.world(x, y).truncate(), k, must)).into(), self.open[r][3]) }
            _ => return None })
    }
}
#[cfg(test)]
mod tests {
    use super::*; use crate::{land::{country, go}, sim::{Ctl, Fight}};
    const WARS: [&str; 5] = ["yom73", "iran80", "baltic84", "bering65", "bering30"];
    #[test] fn everything_lies_where_it_should_in_the_new_wars() {
        let mut bad = vec![]; for id in WARS { go(id); let (w, l) = (here(), country()); let edge = w.edge - 15000.; let s = w.script().unwrap();
            for b in w.bases { for y in [-1200., -600., 0., 600., 1200.] { let p = b.world(0., y); let h = l.height(p.x, p.y); if l.sea(p.x, p.y) || (h - b.z).abs() > 2.5 { bad.push(format!("{id}: {} at {y}: {h}, not {}", b.name, b.z)) } } }
            for (n, p) in w.lanes.iter() { if !l.sea(p.x, p.y) { bad.push(format!("{id}: {n} is dry")) } } for g in w.group { if !l.sea(g.x, g.y) { bad.push(format!("{id}: the ships at {g} are ashore")) } }
            for (n, p) in w.depots.iter().chain(w.sites).chain(w.downs) { if dry(*p).distance(*p) > 2500. { bad.push(format!("{id}: {n} is wet")) } } for (n, p, _) in w.bridges { if !(-9..10).any(|k| (-9..10).any(|m| l.sea(p.x + k as f32 * 90., p.y + m as f32 * 90.))) { bad.push(format!("{id}: {n} has no water")) } }
            for (n, p) in w.bases.iter().map(|b| (b.name, b.at)).chain(w.depots.iter().copied()).chain(w.cells.iter().copied()) { let d = p - w.mid; if d.x.abs().max(d.y.abs()) > edge { bad.push(format!("{id}: {n} is too near the edge")) } }
            for (n, p, c) in w.fronts { if w.cities[*c].at.distance(*p) > 145000. { bad.push(format!("{id}: {n} is far from {}", w.cities[*c].name)) } } for p in s.trucks { if l.sea(p.x, p.y) { bad.push(format!("{id}: the trucks swim")) } } if s.trucks[0].distance(s.trucks[1]) < 9000. { bad.push(format!("{id}: a short road")) }
            for (r, t) in s.target.iter().enumerate() { if (*t < w.homes) != (r == 1) { bad.push(format!("{id}: raid on the wrong side")) } } for (r, c) in s.crew.iter().enumerate() { for k in c.concat() { if !w.crews[r].contains(&k) { bad.push(format!("{id}: nobody can fly {}", crate::sim::AIR[k].name)) } } } }
        assert!(bad.is_empty(), "{bad:#?}")
    }
    #[test] fn the_missions_of_the_new_wars_can_be_flown() { for id in WARS { go(id); for red in [false, true] { for b in here().script().unwrap().briefs[red as usize] { for make in here().crews[red as usize] {
        assert!(b.start < crate::sim::places() && (b.start >= here().homes + here().decks.len()) == red, "{id} {}", b.name); let mut f = Fight::plan(b.mission, false, 9, b.start, crate::sim::loads(*make)[0].1, 1).flying(*make); for _ in 0..40 { f.step(Ctl::default(), 0.05) } assert!(f.over.is_none(), "{id} {} {make}", b.name);
        if matches!(b.mission, Mission::Strike | Mission::Convoy | Mission::Fleet) { assert!(f.targets.iter().filter(|t| t.must).count() > 1, "{id} {}", b.name) } } } } } }
    #[test] fn nobody_carries_weapons_of_a_later_time() { for id in WARS { go(id); for k in here().crews.concat() { for c in crate::sim::stations(k).iter().flat_map(|s| s.1.iter()) { let n = crate::sim::store(c.0, k).0; for late in ["AIM-120", "GBU-31", "GBU-38", "AIM-9X"].iter().filter(|_| !here().modern()).chain(if matches!(id, "yom73" | "bering65") { &["AGM-88", "Harpoon", "R-60", "Kh-25", "Kh-29"][..] } else { &[] }) { assert!(!n.contains(late), "{} carries {n} in {id}", crate::sim::AIR[k].name) } } } } }
}

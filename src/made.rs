//! Missions that players build themselves: what is in the file, whether it makes sense, and the flight it sets out.
use crate::{land::{self, here}, sim::{self, fighter, starts, Fight, Jet, Kind, Load, Mission, Target, AIR}, war::{dry, wet}};
use macroquad::math::{vec2, Vec2};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// What can be put on the map. The names are in the files that players share, so they must stay.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum What { Fighters, Strike, Bombers, Tanks, Trucks, Flak, Battery, Radar, Hangars, Fuel, Ammo, Bridge, Warships, Transports, Boats }
pub const WHATS: [What; 15] = [What::Fighters, What::Strike, What::Bombers, What::Tanks, What::Trucks, What::Flak, What::Battery, What::Radar, What::Hangars, What::Fuel, What::Ammo, What::Bridge, What::Warships, What::Transports, What::Boats];
impl What {
    pub fn flies(self) -> bool { matches!(self, What::Fighters | What::Strike | What::Bombers) }
    /// Goes somewhere to drop bombs, so it needs a place to go to.
    pub fn attacks(self) -> bool { matches!(self, What::Strike | What::Bombers) }
    pub fn moves(self) -> bool { self.flies() || matches!(self, What::Tanks | What::Trucks) || self.floats() }
    pub fn floats(self) -> bool { matches!(self, What::Warships | What::Transports | What::Boats) }
    /// What it is on the ground, for the attackers of a war (`red`) or its defenders. Some things only one side has.
    pub fn kind(self, red: bool) -> Option<Kind> { use Kind::*; let (r, b) = match self { What::Tanks => (Some(Tank), Some(Friend)), What::Trucks => (Some(Truck), Some(Lorry)), What::Flak => (Some(Flak), None), What::Battery => (Some(Launcher), Some(Hawk)), What::Radar => (None, Some(Radar)), What::Hangars => (Some(Shed), Some(Hangar)), What::Fuel => (Some(Fuel), Some(Depot)), What::Ammo => (Some(Ammo), Some(Stack)), What::Bridge => (Some(Bridge), None), What::Warships => (Some(Destroyer), Some(Escort)), What::Transports => (Some(Landing), Some(Amphib)), What::Boats => (Some(Junk), None), _ => return None }; if red { r } else { b } }
    pub fn fits(self, red: bool) -> bool { self.flies() || self.kind(red).is_some() }
    /// What someone of side `me` calls it.
    pub fn name(self, red: bool, me: bool) -> &'static str { match self { What::Fighters => "Fighters", What::Strike => "Fighter-bombers", What::Bombers => "Bombers", w => w.kind(red).map_or("", |k| k.name(me)) } }
}
/// A group on the map. Metres from the middle of the country, as everywhere in the game.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Thing { pub what: What, pub red: bool, pub n: u32, pub x: i32, pub y: i32, /// Where it goes, or what it attacks.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub to: Option<(i32, i32)>, /// Of the enemy: must be destroyed. Of our own: must not be lost.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub goal: bool, /// The aircraft, by its name. Empty is whatever that side flies there.
    #[serde(default, skip_serializing_if = "String::is_empty")] pub make: String }
impl Thing { pub fn at(&self) -> Vec2 { vec2(self.x as f32, self.y as f32) } pub fn goes(&self) -> Option<Vec2> { self.to.map(|t| vec2(t.0 as f32, t.1 as f32)) } }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Made { pub name: String, pub text: String, /// The country and the year, by the `id` of its World.
    pub war: String, pub make: String, pub start: usize, /// Where the player starts in the air instead.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub air: Option<(i32, i32)>, /// A standard load of that aircraft, and rows of the tables of times and weather.
    #[serde(default)] pub load: usize, pub time: usize, pub weather: usize, pub things: Vec<Thing> }
pub const TIMES: usize = 4; pub const WEATHERS: usize = 5; pub const MOST: usize = 40; const JETS: u32 = 32;
/// The row of AIR with this name.
pub fn craft(name: &str) -> Option<usize> { AIR.iter().position(|a| a.name == name) }
impl Made {
    pub fn new(make: usize) -> Made { Made { name: "New mission".into(), text: String::new(), war: here().id.into(), make: AIR[make].name.into(), start: starts(make).start, air: None, load: 0, time: 1, weather: 1, things: vec![] } }
    pub fn make(&self) -> usize { craft(&self.make).unwrap_or(0) }
    pub fn world(&self) -> &'static land::World { land::wars().iter().find(|w| w.id == self.war).unwrap_or(&land::WORLDS[land::FIRST]) }
    /// A file from somebody else is only trusted as far as this: known names, and numbers that stay on the map.
    pub fn sound(&self) -> Result<(), String> {
        let Some(w) = land::wars().iter().find(|w| w.id == self.war) else { return Err("It is set in a country this version does not have.".into()) }; let on = |x: i32, y: i32| (x as f32 - w.mid.x).abs() < w.edge && (y as f32 - w.mid.y).abs() < w.edge;
        let words = |s: &str, n: usize| s.len() <= n && s.chars().all(|c| c.is_ascii_graphic() || c == ' ');
        if self.name.trim().is_empty() || !words(&self.name, 28) || !words(&self.text, 400) { return Err("Its name or its text is too long, or has letters the game cannot show.".into()) } if craft(&self.make).is_none() || self.things.iter().any(|t| !t.make.is_empty() && craft(&t.make).is_none()) { return Err("It has an aircraft this version does not have.".into()) }
        if self.time >= TIMES || self.weather >= WEATHERS || self.load > 20 || self.start > 200 || self.air.is_some_and(|(x, y)| !on(x, y)) || self.things.len() > MOST || self.things.iter().any(|t| t.n == 0 || t.n > 8 || !on(t.x, t.y) || t.to.is_some_and(|(x, y)| !on(x, y)) || !t.what.fits(t.red)) || self.things.iter().filter(|t| t.what.flies()).map(|t| t.n).sum::<u32>() > JETS { return Err("Something in it is off the map, or there is too much of it.".into()) } Ok(())
    }
    /// Room for one more group of this size.
    pub fn room(&self, what: What, n: u32) -> bool { self.things.len() < MOST && (!what.flies() || self.things.iter().filter(|t| t.what.flies()).map(|t| t.n).sum::<u32>() + n <= JETS) }
    /// As one line of text to paste into a message, and back.
    pub fn code(&self) -> String { format!("PIXCS-{}", crate::sock::base64(serde_json::to_string(self).unwrap().as_bytes())) }
    pub fn read(s: &str) -> Result<Made, String> { let s: String = s.split_whitespace().collect(); let bad = || "There is no mission in what you copied.".to_string(); if s.len() > 60000 { return Err(bad()) } let v = if let Some(c) = s.strip_prefix("PIXCS-") { crate::sock::unbase64(c).ok_or_else(bad)? } else { return Err(bad()) }; let m: Made = serde_json::from_slice(&v).map_err(|_| "This mission is damaged, or from a newer version of the game.".to_string())?; m.sound()?; Ok(m) }
    /// The flight, without the wingmen. `here` must be its own country.
    pub fn fight(&self, seed: u32, load: Load, level: usize) -> Fight {
        let make = self.make(); let r = starts(make); let start = if r.contains(&self.start) { self.start } else { r.start }; let mut f = Fight::plan(Mission::War, false, seed, start, load, level); let red = f.red(); f.radio.clear(); let mut own = Own { title: self.name.clone(), text: if self.text.is_empty() { "No briefing.".into() } else { self.text.clone() }, ..Default::default() };
        let first = self.things.iter().find(|t| t.goal).or(self.things.first()).map(|t| t.at());
        if let Some((x, y)) = self.air { let p = vec2(x as f32, y as f32); let d = first.unwrap_or(p + Vec2::Y) - p; let old = &f.jets[0]; let mut j = Jet::new(p.extend(f.land.top(p.x, p.y).max(1200.) + 2000.), d.x.atan2(d.y), 210. * sim::haste(), red); (j.kind, j.stores, j.fuel) = (old.kind, load, old.fuel); f.jets[0] = j; f.flew = true; f.cleared = true }
        for t in &self.things { f.put_group(t, &mut own) } f.once = true; f.say(&format!("Strike: your task is {}. {}", self.name, if f.jets[0].ground { "Call when you are ready to taxi." } else { "You are cleared to go." })); f.own = Some(own); f
    }
}
/// What is special about a flight that a player set up: its name and text, the jets that must go down, those that must not, and what must not arrive.
#[derive(Default, Clone)]
pub struct Own { pub title: String, pub text: String, pub(crate) prey: Vec<usize>, keep: Vec<usize>, raiders: Vec<usize>, movers: Vec<usize> }

impl Fight {
    fn put_group(&mut self, t: &Thing, own: &mut Own) {
        let (p, red) = (t.at(), self.red()); let to = t.goes(); let way = to.map_or(Vec2::Y, |q| (q - p).normalize_or(Vec2::Y)); let turn = way.x.atan2(way.y);
        if t.what.flies() {
            let raid = t.what == What::Bombers; let kind = craft(&t.make).unwrap_or_else(|| if raid && here().props() { crate::vietnam::raid(!t.red, false) } else { self.crew_up(t.red, t.what.attacks()) }); let to = to.or_else(|| t.what.attacks().then(|| self.jets[0].pos.truncate()));
            for i in 0..t.n { let k = i as f32; let q = p - way * 260. * (k / 2.).ceil() + way.perp() * 220. * (k / 2.).ceil() * if i % 2 == 0 { 1. } else { -1. }; let z = match t.what { What::Fighters => 5000. * if here().props() { 0.7 } else { 1. }, What::Strike => 2600., _ => 6500. * sim::haste() } + k * 60.; let z = z.max(self.land.top(q.x, q.y) + 900.); let mut j = Jet::new(q.extend(z), turn, 205. * sim::haste(), t.red); (j.kind, j.foe, j.rounds, j.look_t) = (kind, None, AIR[kind].rounds.min(150.), k * 0.2);
                j.stores = [0; crate::sim::SLOTS]; if !raid { j.stores = fighter(kind) } if t.what.attacks() { j.stores[2..].fill(0); j.stores[3] = 2; j.trip = to.map(|t| (t, p)) } else { j.post = to.unwrap_or(p).extend(z) } if raid { (j.raid, j.hp) = (true, 90.) } let n = self.jets.len(); self.jets.push(j); if t.goal { if t.red != red { own.prey.push(n) } else { own.keep.push(n) } } if t.what.attacks() { own.raiders.push(n) } }
            return
        }
        let Some(kind) = t.what.kind(t.red) else { return }; let gap = match t.what { What::Tanks | What::Trucks => 60., What::Warships | What::Transports => 1700., What::Boats => 350., What::Battery => 900., What::Flak => 260., _ => 90. };
        for i in 0..t.n { let k = i as f32; let q = if to.is_some() && t.what.moves() && !t.what.floats() { p - way * gap * k } else { p + vec2((k % 3. - 1.) * (t.n > 1) as u8 as f32, -(k / 3.).floor()) * gap }; let q = if t.what.floats() { wet(q) } else { dry(q) }; let near = here().bridges.iter().filter(|b| t.what == What::Bridge && b.1.distance(p) < 15000.).min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))); let q = near.map_or(q, |b| b.1);
            let mut s = Target::new(self.land, q.x, q.y, kind, t.goal); s.heading = near.map_or(turn.to_degrees(), |b| b.2); if t.what.floats() { s.pos.z = 0.; s.calm() } if let Some(to) = to.filter(|_| t.what.moves()) { s.way = vec![if t.what.floats() { wet(to) } else { dry(to) }]; s.drive = match t.what { What::Tanks => 8., What::Trucks => 14., What::Boats => 6., _ => 9. }; if t.goal && t.red != red { own.movers.push(self.targets.len()) } } self.targets.push(s) }
    }
    /// Done and all there is to do, in a mission of a player's own.
    pub(crate) fn own_goal(&self, o: &Own) -> (usize, usize) { let must = || self.targets.iter().filter(|q| q.must && self.foe(q.kind)); let (won, all) = (must().filter(|q| q.hp <= 0.).count() + o.prey.iter().filter(|i| self.jets[**i].dead && !self.jets[**i].gone).count(), must().count() + o.prey.len()); if all > 0 { return (won, all) }
        // with nothing to destroy, it is about holding out until the last attacker is down or has turned for home
        let (red, held) = (self.red(), !o.keep.is_empty() || self.targets.iter().any(|q| q.must)); let v: Vec<&usize> = o.raiders.iter().filter(|i| held && self.jets[**i].enemy != red).collect(); (v.iter().filter(|i| self.jets[***i].dead || self.jets[***i].back).count(), v.len()) }
    /// Attackers go home once their bombs are gone, and the mission is lost when something got through or was lost.
    pub(crate) fn own_rules(&mut self) {
        let Some(o) = self.own.clone() else { return }; for i in &o.raiders { let j = &mut self.jets[*i]; if !j.dead && j.back && j.trip.is_some_and(|t| t.1.distance(j.pos.truncate()) < 3000.) { (j.dead, j.gone) = (true, true) } } let me = self.red();
        let why = if let Some(q) = o.movers.iter().map(|k| &self.targets[*k]).find(|q| q.hp > 0. && (q.way.is_empty() || q.drive == 0.)) { Some(format!("{} got through.", q.kind.name(me))) } else if let Some(q) = self.targets.iter().find(|q| q.must && q.hp <= 0. && !self.foe(q.kind)) { Some(format!("{} was lost.", q.kind.name(me))) }
            else if o.keep.iter().any(|i| self.jets[*i].dead) { Some("One of the aircraft you had to protect was lost.".into()) } else if o.prey.iter().any(|i| self.jets[*i].gone) { Some("They got away.".into()) } else { None };
        if let Some(s) = why { self.say("Strike: we lost that one. Break off."); self.over = Some((false, s)) }
    }
}
/// The missions in the player's folder with their files, by name, and how many files could not be used.
pub fn all(dir: &Path) -> (Vec<(PathBuf, Made)>, usize) { let mut bad = 0; let mut v: Vec<(PathBuf, Made)> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).filter_map(|p| { let m = std::fs::read(&p).ok().and_then(|s| serde_json::from_slice::<Made>(&s).ok()).filter(|m| m.sound().is_ok()); bad += m.is_none() as usize; Some((p, m?)) }).collect(); v.sort_by_key(|m| m.1.name.to_lowercase()); (v, bad) }
/// A file name for a new mission that no other has.
pub fn spot(dir: &Path, name: &str) -> PathBuf { let s: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect(); (1..).map(|i| dir.join(if i == 1 { format!("{s}.json") } else { format!("{s}-{i}.json") })).find(|p| !p.exists()).unwrap() }
/// The missions that come with the game, to fly, to look into and to change.
pub fn samples() -> Vec<Made> { serde_json::from_str(include_str!("../assets/missions.json")).unwrap() }

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::{loads, Ctl}; use macroquad::math::Vec3;
    fn group(what: What, red: bool, p: Vec2, to: Option<Vec2>, n: u32) -> Thing { Thing { what, red, n, x: p.x as i32, y: p.y as i32, to: to.map(|t| (t.x as i32, t.y as i32)), goal: true, make: String::new() } }
    fn set(things: Vec<Thing>) -> Fight { let mut m = Made::new(0); m.things = things; m.sound().unwrap(); m.fight(3, loads(0)[0].1, 1).flying(0) }
    fn run(f: &mut Fight, secs: f32) { let end = f.t + secs; while f.t < end && f.over.is_none() { f.step(Ctl::default(), 0.1) } }
    #[test] fn a_mission_survives_being_shared() {
        for m in samples() { m.sound().unwrap(); assert_eq!(Made::read(&format!(" {}\n", m.code())).unwrap(), m) } let m = &samples()[0]; assert!(Made::read("hello").is_err() && Made::read(&m.code()[..40]).is_err() && Made::read("PIXCS-!!!").is_err());
        let bad = |change: fn(&mut Made)| { let mut m = m.clone(); change(&mut m); Made::read(&m.code()).is_err() }; assert!(bad(|m| m.war = "moon".into()) && bad(|m| m.make = "UFO".into()) && bad(|m| m.time = 9) && bad(|m| m.name = "\u{1f600}".into()) && bad(|m| m.things[0].n = 90) && bad(|m| m.things[0].x = 9_000_000) && bad(|m| { let t = m.things[0].clone(); m.things = vec![t; 99] }));
    }
    #[test] fn files_keep_apart() { let d = std::env::temp_dir().join(format!("pixcs-made-{}", std::process::id())); assert_eq!(all(&d).0.len(), 0); let m = Made::new(0); for _ in 0..2 { crate::log::save(&m, &spot(&d, "../My: raid")).unwrap() } std::fs::write(d.join("x.json"), "{}").unwrap(); let (v, bad) = all(&d); assert_eq!((v.len(), bad), (2, 1)); assert!(v.iter().all(|(p, q)| p.parent() == Some(&d) && *q == m)); std::fs::remove_dir_all(d).unwrap() }
    #[test] fn the_samples_can_be_flown() { for m in samples() { land::go(&m.war); let mut f = m.fight(3, loads(m.make())[m.load].1, 1).flying(m.make()); assert_eq!(f.jets[0].kind, m.make()); assert!(f.goal().1 > 0, "{} has nothing to do", m.name); run(&mut f, 40.); assert!(f.over.is_none() && f.jets[0].hp == 100., "{}: {:?}", m.name, f.over) } }
    #[test] fn every_group_can_be_placed() { for w in land::wars() { land::go(w.id); let make = w.crews[0][0]; for red in [false, true] { for what in WHATS.into_iter().filter(|x| x.fits(red)) { let p = here().bases[if red { here().homes } else { 0 }.min(here().bases.len() - 1)].at + vec2(3000., 3000.); let mut m = Made::new(make); m.things = vec![group(what, red, p, what.moves().then_some(p + vec2(9000., 0.)), 4)]; let mut f = m.fight(3, loads(make)[0].1, 1).flying(make); run(&mut f, 2.); let n = f.jets.len() - 1 + f.targets.len(); assert_eq!(n, 4, "{} {what:?} {red}", w.id); assert!(f.jets.iter().all(|j| j.pos.is_finite()) && f.targets.iter().all(|q| q.pos.is_finite())) } } } }
    #[test] fn missions_are_won_and_lost() {
        let p = vec2(30000., -20000.); let mut f = set(vec![group(What::Hangars, true, p, None, 2)]); assert_eq!(f.goal(), (0, 2)); run(&mut f, 5.); for q in &mut f.targets { q.hp = 0. } run(&mut f, 1.); assert!(f.finished() && f.over.is_none()); f.jets[0].pos = here().bases[0].world(0., 0.) + Vec3::Z * sim::WHEELS; f.flew = true; run(&mut f, 3.); assert!(matches!(f.over, Some((true, _))), "{:?}", f.over);
        let mut f = set(vec![group(What::Trucks, true, p, Some(p + vec2(600., 0.)), 3)]); run(&mut f, 200.); assert!(matches!(&f.over, Some((false, s)) if s.contains("got through")), "{:?}", f.over);      // they arrive
        let base = here().bases[0].at + vec2(900., 900.); let mut f = set(vec![group(What::Fuel, false, base, None, 1), Thing { goal: false, ..group(What::Strike, true, base + vec2(0., 20000.), Some(base), 2) }]); assert_eq!(f.goal(), (0, 2)); run(&mut f, 300.); assert!(matches!(&f.over, Some((false, s)) if s.contains("lost")), "{:?} {:?}", f.over, f.targets[0].hp);      // nobody stops them
        let mut f = set(vec![group(What::Fuel, false, base, None, 1), Thing { goal: false, ..group(What::Strike, true, base + vec2(0., 20000.), Some(base), 2) }]); for j in &mut f.jets[1..] { j.dead = true } run(&mut f, 1.); assert!(f.finished());      // or somebody does
        let far = p + vec2(0., 40000.); let mut f = set(vec![group(What::Bombers, true, far, Some(p), 3)]); assert_eq!(f.goal(), (0, 3)); run(&mut f, 900.); assert!(matches!(&f.over, Some((false, s)) if s.contains("away")), "{:?}", f.over);
    }
}

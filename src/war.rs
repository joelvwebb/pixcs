//! The war for Taiwan, 1998: three beachheads, the sealift behind them, the air over the strait and the Marines on their way.
//! It moves four hours at a time. What the player does in the air is settled into it; the rest it works out alone.
use crate::land::here;
use crate::{land::{self, Base}, sim::{at_war, country, Fight, Kind, Rng, Sky, Target, AIR}};
use macroquad::math::{vec2, Vec2};
use serde::{Deserialize, Serialize};
/// What a scenario is called, also one that only a newer game knows.
pub fn scenario(id: &str) -> &str { land::WORLDS.iter().find(|s| s.id == id).map_or(id, |s| s.name) }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Duty { Support, Column, Strike, Sead, Ships, Sweep, Defend, Fleet, Bridge, Rescue, /// No task at all: the pilot goes where they like.
    Roam, /// Launchers in the desert that fire if nobody finds them: the Gulf only.
    Scud, /// Find the carriers of the other side: Midway only.
    Search }
const DUTIES: [Duty; 10] = [Duty::Support, Duty::Column, Duty::Strike, Duty::Sead, Duty::Ships, Duty::Sweep, Duty::Defend, Duty::Fleet, Duty::Bridge, Duty::Rescue];
/// The Gulf, 1991.
const GULF: [Duty; 11] = [Duty::Scud, Duty::Support, Duty::Column, Duty::Strike, Duty::Sead, Duty::Ships, Duty::Sweep, Duty::Defend, Duty::Fleet, Duty::Bridge, Duty::Rescue];
/// The islands have no bridges worth a raid.
const ISLANDS: [Duty; 9] = [Duty::Support, Duty::Column, Duty::Strike, Duty::Sead, Duty::Ships, Duty::Sweep, Duty::Defend, Duty::Fleet, Duty::Rescue];
/// Midway: nobody fights on the ground, and Japan has an airfield to bomb.
const SEA: [[Duty; 6]; 2] = [[Duty::Search, Duty::Ships, Duty::Column, Duty::Sweep, Duty::Defend, Duty::Fleet], [Duty::Search, Duty::Ships, Duty::Strike, Duty::Sweep, Duty::Defend, Duty::Fleet]];
/// What the RAF flies in 1940. Radar stations are only of interest to the other side.
const BRITAIN: [Duty; 8] = [Duty::Support, Duty::Column, Duty::Strike, Duty::Ships, Duty::Sweep, Duty::Defend, Duty::Fleet, Duty::Rescue];
/// Whether Duty::Defend means to stay with bombers of the own side, and not to stop those of the other.
pub fn escorts(red: bool) -> bool { here().nam() && red == (here().britain() || here().midway() || here().falk()) }
/// What there is to fly for one side of this war.
pub fn duties(red: bool) -> &'static [Duty] { if here().midway() { &SEA[red as usize] } else if here().britain() && !red { &BRITAIN } else if (here().pac() || here().falk()) && !red { &ISLANDS } else if here().gulf() && !red { &GULF } else if here().nam() && !red { &DUTIES } else { &DUTIES[..8] } }
impl Duty {
    /// The name in the middle of a sentence.
    pub fn said(self) -> String { self.name().to_lowercase().replace("scud", "Scud") }
    pub fn name(self) -> &'static str { match self { Duty::Roam => "Own sortie", Duty::Bridge => "Bridge strike", Duty::Rescue => "Pilot rescue", Duty::Ships if here().falk() => "Anti-ship", Duty::Sead if here().falk() => "Missile hunt", Duty::Defend if here().falk() => "Raid on the ships", Duty::Scud => "Scud hunt", Duty::Search => "Search", Duty::Ships if here().midway() => "Carrier strike", Duty::Column if here().midway() => "Landing force", _ if here().britain() && matches!(self, Duty::Ships | Duty::Sead | Duty::Defend | Duty::Fleet) => match self { Duty::Ships => "Shipping strike", Duty::Sead => "Radar station", Duty::Defend => "Bomber raid", _ => "Shipping patrol" }, Duty::Defend if here().chan() => "Bomber stream", Duty::Ships if here().chan() => "Shipping strike", Duty::Sead if here().chan() || here().year == 1951 => "Flak positions", Duty::Column if here().chan() => "Road column", Duty::Ships if here().pac() => "Convoy", Duty::Sead if here().pac() || here().japan() => "Gun positions", Duty::Column if here().pac() => "Barge hunt", Duty::Fleet if here().cold() => "Outer air battle", Duty::Defend if here().nam() => "Bomber escort", Duty::Ships if here().viet() => "Coast patrol", Duty::Sead if here().viet() => "Iron Hand", Duty::Column if here().viet() => "Trail convoy", Duty::Support => "Ground support", Duty::Column => "Road column", Duty::Strike => "Ground strike", Duty::Sead => "Missile hunt", Duty::Ships => "Anti-ship", Duty::Sweep => "Air superiority", Duty::Defend => "Air defence", Duty::Fleet => "Fleet defence" } }
    pub fn text(self, red: bool) -> &'static str { match self { Duty::Roam => "No orders. Choose your weapons and where to start, and hit whatever you find. It all counts.", _ if here().nam() => crate::vietnam::duty(self, red), Duty::Bridge | Duty::Rescue | Duty::Scud | Duty::Search => "",
        _ if red => match self { Duty::Bridge | Duty::Rescue | Duty::Roam | Duty::Scud | Duty::Search => "", Duty::Support => "Armour is holding up our line. Destroy it so that the advance can go on.", Duty::Column => "Fresh troops are driving to the front from the city. Stop them on the road.", Duty::Strike => "Destroy the hangars and fuel. Hawk batteries guard the place.", Duty::Sead => "Knock out the Hawk batteries behind the front. Below 150 feet they do not see you.",
            Duty::Ships => "Sink the supply ships on their way to Keelung. A destroyer sails with them.", Duty::Sweep => "Shoot down the patrol over the coast.", Duty::Defend => "Strike aircraft are coming for one of our airfields. Shoot them down before they reach it.", Duty::Fleet => "Strike aircraft are coming for the landing ships in the strait. Stop them." },
        Duty::Support => "Troops in contact. Destroy the armour in front of our line before the line gives way.", Duty::Column => "Reinforcements are driving up from the beach. Stop them before they reach the front.", Duty::Strike => "Destroy the hangars and fuel. Launchers guard the place.", Duty::Sead => "Knock out the missile launchers, so that others can work there. HARM is made for this.",
        Duty::Ships => "Sink the landing ships before they unload. Destroyers sail with them.", Duty::Sweep => "Shoot down the fighter patrol.", Duty::Defend => "Bombers are on their way. Shoot them down before they reach the target.", Duty::Fleet => "Bombers are coming for the carriers. Stop them before they are close enough to launch." } }
    /// The row of LOADS the squadron would hang on the jet.
    pub fn load(self) -> usize { match self { Duty::Support => 6, Duty::Column => 3, Duty::Strike | Duty::Bridge | Duty::Scud => 2, Duty::Rescue => 6, Duty::Sead => 5, Duty::Ships => 4, _ => 1 } }
}
/// Something for the player to fly. `left` is how many more hours it stays on the board.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task { pub duty: Duty, pub x: f32, pub y: f32, pub place: String, pub left: u32, pub front: usize, pub own: bool, /// For the pilots of the PLA.
    #[serde(default)] pub red: bool }
impl Task { pub fn at(&self) -> Vec2 { vec2(self.x, self.y) } }
/// The carriers move while a task to defend them waits, so its place does not count.
impl PartialEq for Task { fn eq(&self, o: &Task) -> bool { (self.duty, self.front, self.own, self.red, &self.place) == (o.duty, o.front, o.own, o.red, &o.place) && ((self.duty == Duty::Fleet && !self.red || here().midway()) || (self.x, self.y) == (o.x, o.y)) } }
/// A beachhead. `line` runs from 0 at the beach to 1 in the city.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Front { pub pla: f32, pub roc: f32, pub line: f32, pub sams: f32 }
/// A pair of computer pilots on its way: what for, its call sign, and the minute it is over the target.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Sortie { pub task: Task, pub call: String, pub due: u32 }
/// The call signs of both sides. The first four are for the flights that count in the war, the rest for the traffic around them.
pub fn calls(red: bool) -> &'static [&'static str; 10] {
    static CALLS: [[&str; 10]; 2] = [["Dagger", "Hammer", "Viper", "Tiger", "Rustler", "Knife", "Bulldog", "Saber", "Ching-Kuo", "Raven"], ["East Wind", "Long Sword", "Thunder", "Red Star", "Iron Bird", "Sea Eagle", "Blue Lance", "Dragon", "Falcon", "White Tiger"]]; if here().kor() { crate::korea::calls(red) } else if here().modern() && !(here().cold() && red) { &crate::today::CALLS[red as usize] } else if here().chan() { crate::channel::calls(red) } else if here().gulf() { &crate::gulf::CALLS[red as usize] } else if here().cold() { &crate::arctic::CALLS[red as usize] } else if here().japan() { &crate::japan::CALLS[red as usize] } else if here().midway() { &crate::midway::CALLS[red as usize] } else if here().pac() { &crate::pacific::CALLS[red as usize] } else if here().nam() { &crate::vietnam::CALLS[red as usize] } else { &CALLS[red as usize] }
}
/// What a flight of computer pilots does to the war, next to a player who does the same as well as it can be done: the defenders', and those of the attack.
const OTHERS: [f32; 2] = [0.24, 0.16];
/// A minute of the war as a day and a time.
pub fn stamp(m: u32) -> String { format!("Day {}, {:02}:{:02}", m / 1440 + 1, m / 60 % 24, m % 60) }
/// A bomb crater in a runway: which of here().bases, metres right of its middle and along it, and the hours of work it still needs.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Hole { pub base: usize, pub x: f32, pub y: f32, pub left: f32 }
/// How far a wheel may be from the middle of one and still drop in, and the hours that a gang needs to fill it.
pub const PIT: f32 = 6.; const FILL: f32 = 2.;
/// No room is left between the craters for an aircraft to get off the ground.
pub fn shut(holes: &[Hole], base: usize) -> bool { let end = land::RUNWAY.1; let mut v: Vec<f32> = holes.iter().filter(|h| h.base == base).map(|h| h.y).chain([-end, end]).collect(); v.sort_by(f32::total_cmp); v.len() > 2 && v.windows(2).all(|p| p[1] - p[0] < if here().props() { 500. } else { 950. }) }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct War { #[serde(default)] pub begun: bool, pub hour: u32, pub level: usize, pub fronts: Vec<Front>, pub ships: f32, pub fighters: f32, pub bases: Vec<f32>, pub fleet: f32, pub squadron: u32, pub marines: f32, pub ashore: Option<usize>, pub news: Vec<String>, pub board: Vec<Task>, pub sorties: Vec<Sortie>, pub flown: u32, /// How it ended, and whether the island held.
    pub over: Option<(bool, String)>, /// The aircraft the player flies, a row of AIR; saves from before 1.0 only know the simple one of the side.
    pub make: Option<usize>, taiwan: bool, /// The player flies for the PLA.
    pub red: bool, /// Pilots of both sides fly in it, as on a server.
    pub both: bool, /// Aircraft left to the pilots of the PLA.
    pub reds: u32, /// 0 when the defenders' pilots have to turn the war, 1 when those of the PLA do.
    pub tide: f32, pub(crate) mins: u32, secs: f32, /// Metres that the carrier groups have steamed on their patrols.
    #[serde(default)] pub sailed: f64, pub ready: u32, pub weather_seed: u32, /// Weather that stays as it is, set on a server's admin page.
    pub weather: Option<f32>, /// How well each radar station works, 0 to 1, and whether the Germans have landed: the war of 1940.
    pub radar: Vec<f32>, pub landed: bool, /// The runways as they are now, and where the player's aircraft stands: the place it took off from or came down at.
    pub holes: Vec<Hole>, pub at: Option<usize>, /// Supply: what lies where, what is on its way, hours until each bridge stands again, and how many hauls there have been. See supply.rs.
    pub stores: Vec<crate::supply::Stock>, pub hauls: Vec<crate::supply::Haul>, pub down: Vec<f32>, pub sent: u32, /// The neutral countries of the north. See arctic.rs.
    pub aside: crate::arctic::Aside, /// How many of the Scud launchers still work, 0 to 1. Only the Gulf has them.
    pub scuds: f32, /// Midway: what is left of each carrier, 0 to 1; how fresh each side's report of the other's is; and how far the landing force has come.
    pub carriers: Vec<f32>, pub seen: [f32; 2], pub near: f32, #[serde(skip)] fresh: Vec<String>, seed: u32 }
impl Default for War { fn default() -> War { War::new(1, 1) } }
impl War {
    pub fn new(seed: u32, level: usize) -> War {
        let front = |pla, roc, line| Front { pla, roc, line, sams: 2. }; let mut w = War { begun: false, hour: if here().gulf() { 3 } else { 30 }, level, fronts: vec![front(52., 50., 0.22), front(60., 52., 0.30), front(48., 50., 0.18)], ships: 26., fighters: 64., bases: vec![1.; here().bases.len() - here().homes], fleet: 100., squadron: 12, marines: 0., ashore: None, news: here().words.start.map(String::from).into(), board: vec![], sorties: vec![], flown: 0, over: None, make: None, taiwan: false, red: false, both: false, reds: 12, tide: 0., mins: 0, secs: 0., ready: 0, weather_seed: seed, weather: None, sailed: 0., radar: vec![], landed: false, holes: vec![], at: None, stores: vec![], hauls: vec![], down: vec![], sent: 0, aside: Default::default(), scuds: here().gulf() as u8 as f32, carriers: vec![], seen: [0.; 2], near: 0., fresh: vec![], seed: seed | 1 }; if here().midway() { crate::midway::begin(&mut w) } if here().falk() { (w.hour, w.carriers) = (8, vec![1.; here().decks.len()]) } if here().japan() { w.late_july() } if here().chan() { crate::channel::begin(&mut w) }
        w.stocked(); w.fill(); w
    }
    /// Choose the side, before the first flight.
    pub fn side(&mut self, red: bool) { if self.red != red && !self.both { (self.red, self.tide) = (red, red as u8 as f32); self.board.clear(); self.fill() } }
    /// Let pilots of both sides fly in it, with `n` aircraft each where there were none yet.
    pub fn share(&mut self, n: u32) { if !self.both { (self.both, self.red, self.squadron, self.reds) = (true, false, n, n); self.board.retain(|t| !t.red); self.fill() } }
    /// The aircraft the player signed up for.
    /// What the player flies. A save from before the JF-17 went to free flight only goes on in the side's first aircraft.
    pub fn kind(&self) -> usize { self.make.filter(|k| at_war(*k) || *k >= AIR.len()).unwrap_or(here().crews[self.red as usize][(self.taiwan && !self.red) as usize]) }
    /// Aircraft left to one side's pilots.
    pub fn hangar(&mut self, red: bool) -> &mut u32 { if red { &mut self.reds } else { &mut self.squadron } }
    pub fn left(&self) -> u32 { if self.red { self.reds } else { self.squadron } }
    /// Whether the player's side has won.
    #[cfg(test)]
    pub fn won(&self) -> Option<bool> { self.over.as_ref().map(|o| o.0 != self.red) }
    /// A save edited or cut short must not crash the game.
    pub fn sound(&self) -> bool { self.fits(here()) }
    /// The same for a war that is not the one on the table.
    pub fn fits(&self, w: &land::World) -> bool { self.fronts.len() == w.fronts.len() && self.holes.iter().all(|h| h.base < w.bases.len() && h.x.is_finite() && h.y.is_finite() && h.left.is_finite()) && (self.stores.is_empty() || self.stores.len() == crate::supply::FIELDS + w.bases.len()) && self.stores.iter().flatten().all(|s| s.is_finite()) && self.down.len() <= w.bridges.len() && self.hauls.iter().all(|h| h.to < self.stores.len() && [h.left, h.gone, h.rest].iter().chain(&h.load).all(|v| v.is_finite())) && self.bases.len() == w.bases.len() - w.homes && (0. ..=1.).contains(&self.scuds) && self.carriers.len() == if w.midway() || w.falk() { w.decks.len() } else { 0 } && self.carriers.iter().chain(&self.seen).all(|c| (0. ..=1.).contains(c)) && self.near.is_finite() && self.seed != 0 && self.level < 3 && self.aside.lean.iter().all(|l| (-1. ..=1.).contains(l)) && self.aside.side.iter().all(|s| *s < 3) && self.make.is_none_or(|k| AIR.get(k).is_some_and(|a| a.red == self.red)) && self.mins < 60 && self.secs >= 0. && self.secs < 1e5 && (0. ..=1.).contains(&self.tide) && self.board.iter().all(|t| t.front < w.fronts.len() && t.x.is_finite() && t.y.is_finite()) && self.fronts.iter().all(|f| f.pla.is_finite() && f.roc.is_finite() && f.line.is_finite()) }
    /// Minutes before a task on the board is too late.
    pub fn time_left(&self, t: &Task) -> u32 { (t.left * 60).saturating_sub(self.now() % 60) }
    pub fn sky(&self) -> Sky { let m = self.now() as f32; Sky::new(m, self.weather.unwrap_or_else(|| Sky::mood(m, self.weather_seed))) }
    /// How the war stands: a name, how full it is, and whether it is ours.
    pub fn bars(&self) -> [(&'static str, f32, bool); 4] { if here().midway() { let b = &here().words.bars; [(b[0], crate::midway::decks(self, false), !self.red), (b[1], self.marines / 100., !self.red), (b[3], crate::midway::decks(self, true), self.red), (b[4], self.ships / 26., self.red)] } else { let b = &here().words.bars; let second = if self.quiet() && here().britain() { (b[1], self.radar.iter().sum::<f32>() / self.radar.len().max(1) as f32, !self.red) } else { (b[1 + (self.ashore.is_some() || self.landed) as usize], self.marines / 100., !self.red) }; [(b[0], self.fleet / 100., !self.red), second, (b[3], self.ships / 26., self.red), (b[4], self.fighters / 64., self.red)] } }
    /// Someone has started to fly this war, so there is something to come back to.
    pub fn started(&self) -> bool { self.begun || self.flown > 0 }
    pub fn clock(&self) -> String { stamp(self.now()) }
    /// Where the two sides meet, on dry land.
    pub fn line(&self, k: usize) -> Vec2 { let (_, beach, city) = here().fronts[k]; let l = self.fronts[k].line.clamp(0., 1.); dry(beach.lerp(here().cities[city].at, if here().west() { 1. - 0.95 * (1. - l).powf(1.5) } else { 0.12 + 0.76 * l })) }
    pub fn tell(&mut self, s: String) { self.fresh.push(s.clone()); self.news.push(s); let n = self.news.len(); if n > 5 { self.news.drain(..n - 5); } }
    pub(crate) fn roll(&mut self) -> f32 { let mut r = Rng(self.seed); let v = r.f(); self.seed = r.0; v }
    /// The Battle of Britain and the summer of 1945 before anyone has landed: all of it is in the air.
    pub fn quiet(&self) -> bool { (here().britain() || here().japan()) && !self.landed || here().midway() }
    fn live(&self) -> Vec<usize> { (0..here().fronts.len()).filter(|k| self.fronts[*k].pla > 0. && self.fronts[*k].line < 1.).collect() }
    /// A task of one kind somewhere it makes sense, or None if there is nothing of that sort left to do.
    pub fn task(&mut self, duty: Duty, red: bool) -> Option<Task> {
        if here().midway() { let (r, u, v) = (self.roll(), self.roll() * 2. - 1., self.roll() * 2. - 1.); let left = 4 + (self.roll() * 7.) as u32; return crate::midway::task(self, duty, red, r, u, v).map(|(p, place, front)| Task { duty, x: p.x, y: p.y, place, left, front, own: false, red }) }
        if here().sand() { return None }      // nobody fights over the training grounds
        if duty == Duty::Column { let r = self.roll(); if let Some((h, p, place)) = self.quarry(!red, r) { let front = crate::supply::front(h.to).unwrap_or(0); return Some(Task { duty, x: p.x, y: p.y, place, left: 4, front, own: false, red }) } }
        let quiet = self.quiet(); let live = if quiet { (0..here().fronts.len()).collect() } else { self.live() }; if live.is_empty() || quiet && matches!(duty, Duty::Support | Duty::Column) { return None } let k = live[(self.roll() * live.len() as f32) as usize % live.len()]; let (u, v) = (self.roll() * 2. - 1., self.roll() * 2. - 1.); let (name, beach, city) = here().fronts[k]; let city = here().cities[city].at; let w = &here().words; let nam = here().nam(); let deal = |v: &'static [(&'static str, Vec2)], r: f32| { let q = v[(r * v.len() as f32) as usize % v.len()]; (q.1, q.0.to_string()) };
        let (p, place) = if red { let l = self.line(k); match duty { Duty::Sead if here().britain() => { let q = deal(&crate::channel::CHAIN, self.roll()); (dry(q.0), q.1) } Duty::Defend if self.rocket(true) => deal(&here().cells[1..2], 0.), Duty::Defend if escorts(true) || here().far() => deal(here().cells, self.roll()),
            Duty::Support => (dry(l + (l - beach).normalize_or_zero().perp() * v * 2500.), format!("{name} front")), Duty::Column => (dry(l.lerp(city, 0.9) + vec2(0., v * 900.)), format!("Road to {name}")), Duty::Sead => (dry(l.lerp(city, 0.35)), format!("Behind {name}")),
            Duty::Bridge | Duty::Rescue | Duty::Roam | Duty::Scud | Duty::Search => return None,
            Duty::Strike => if here().falk() { let b = &here().bases[0]; if self.barred(0) { (dry(l.lerp(city, 0.75)), format!("{name} depot")) } else { (b.at, b.name.into()) } } else if u > 0. && !quiet { (dry(l.lerp(city, 0.75)), format!("{name} depot")) } else { let b = &here().bases[if here().chan() { let n = here().homes; let (near, n) = if here().reich() { (0, 7) } else if n == 10 { (0, n) } else { (9, n) }; [(self.roll() * (n - near) as f32) as usize % (n - near) + near; 6] } else if here().kor() { if here().modern() { [0, 1, 5, 6, 0, 3] } else { [1, 0, 7, 6, 1, 0] } } else if here().japan() { [0, 1, 0, if quiet { 1 } else { 2 }, 0, 1] } else if here().gulf() { [2, 2, 0, 1, 4, 6] } else if here().cold() { [4, 4, 0, 2, 3, 1] } else if nam { [1, 1, 0, 1, 0, 1] } else { [0, 1, 2, 3, 4, 7] }[(self.roll() * 6.) as usize % 6]]; (b.at, b.name.to_string()) }, Duty::Ships => if self.ashore.is_some() && self.fleet < 20. { return None } else if let Some(k) = (0..self.carriers.len()).filter(|k| here().falk() && u > 0.2 && self.carriers[*k] > 0.).max_by_key(|k| (*k == 0) == (v > 0.)) { (crate::deck::place(k, self.sailed), crate::midway::name(k).into()) } else { (wet(here().harbour + if nam { vec2(u * 5000., v * 4000.) } else { vec2(38000. + u * 8000., 14000. + v * 6000.) }), w.port.into()) },
            Duty::Sweep if nam => (here().posts[k][0] + vec2(u * 9000., v * 9000.), if here().gulf() || here().props() || here().falk() || here().cold() || here().kor() { format!("Sky near {name}") } else { format!("Gulf, off {}", ["Vinh", "Thanh Hoa", "Haiphong"][k]) }), Duty::Sweep => (beach + vec2(9000. + u * 6000., v * 16000.), format!("Coast at {name}")), Duty::Defend => { let b = &here().bases[here().homes + if here().year == 1951 { 3 } else { 0 } + (self.roll() * 5.) as usize % 5]; (b.at, b.name.to_string()) } Duty::Fleet => if self.ships < 3. { return None } else { (self.boats(k), w.supply.into()) } }
        } else { match duty { Duty::Roam | Duty::Search => return None, Duty::Scud => { let q = deal(&crate::gulf::BOXES, self.roll()); (dry(q.0 + vec2(u, v) * 4000.), q.1) }
            Duty::Bridge => { let b = here().bridges; let b = b[(self.roll() * b.len() as f32) as usize % b.len()]; (b.1, b.0.into()) } Duty::Rescue => { let q = deal(here().downs, self.roll()); (if here().rafts() { wet(q.0 + vec2(u, v) * 5000.) } else { dry(q.0 + vec2(u, v) * 5000.) }, q.1) } Duty::Sead if nam => { let q = deal(here().sites, self.roll()); (dry(q.0), q.1) } Duty::Ships if nam => if self.ships < 1. { return None } else { let q = deal(here().lanes, self.roll()); (wet(q.0 + vec2(u, v) * 3000.), q.1) },
            Duty::Strike if nam && u > -0.3 => { let q = deal(here().depots, self.roll()); (dry(q.0), q.1) } Duty::Sweep if nam => if self.fighters < 4. { return None } else { (here().posts[k][1] + vec2(u, v) * 9000., format!("Over {}", if here().kor() { crate::korea::over(k) } else if here().chan() { crate::channel::over(k) } else if here().gulf() { crate::gulf::over(k) } else if here().japan() { crate::japan::over(k) } else if here().falk() { crate::falk::over(k) } else if here().cold() { crate::arctic::over(k) } else if here().pac() { ["Kieta", "Buin", "Choiseul"][k] } else { ["Vinh", "Thanh Hoa", "Haiphong"][k] })) }, Duty::Defend if escorts(false) => if self.fighters < 4. { return None } else { deal(here().cells, self.roll()) },
            Duty::Support => { let l = self.line(k); (dry(l + (l - beach).normalize_or_zero().perp() * v * 2500.), format!("{name} front")) } Duty::Column => (if here().pac() { crate::pacific::landing(k).0 } else { dry(beach.lerp(self.line(k), 0.1) + vec2(0., v * 1500.)) }, at_front(w.road, name)), Duty::Sead => if self.fronts[k].sams < 0.5 { return None } else { (self.line(k).lerp(beach, 0.4), at_front(w.camp, name)) },
            Duty::Strike => if u > 0. { (beach, at_front(w.depot, name)) } else { let up: Vec<usize> = (0..self.bases.len()).filter(|b| self.bases[*b] > 0.3 && (here().year != 1951 || *b > 2)).collect(); if up.is_empty() { return None } let b = &here().bases[here().homes + up[(self.roll() * up.len() as f32) as usize % up.len()]]; (b.at, b.name.to_string()) },
            Duty::Ships => if self.ships < 1. { return None } else { (wet(beach + vec2(-26000. + u * 5000., 7000. + v * 5000.)), at_front(w.sea, name)) },
            Duty::Sweep => if self.fighters < 4. { return None } else { (beach + vec2(-32000. + u * 14000., v * 16000.), at_front(w.sea, name)) }, Duty::Defend => if self.fighters < 4. { return None } else if here().falk() { return Some(Task { duty, x: 0., y: 0., place: String::new(), left: 0, front: k, own: false, red }).map(|t| { let q = deal(here().cells, self.roll()); Task { x: q.0.x, y: q.0.y, place: q.1, left: 4 + (self.roll() * 9.) as u32, ..t } }) } else { let b = if quiet { &here().bases[(self.roll() * here().homes as f32) as usize % here().homes] } else { Base::near(beach.extend(0.)) }; (b.at, b.name.to_string()) }, Duty::Fleet => if self.fighters < 4. { return None } else { (self.group(), w.group.into()) } } };
        Some(Task { duty, x: p.x, y: p.y, place, left: 4 + (self.roll() * 9.) as u32, front: k, own: false, red })
    }
    /// Any task at all, leaning towards what the war needs.
    pub fn any(&mut self, red: bool) -> Option<Task> { for _ in 0..12 { let heavy = self.heavy(red) || !red && !self.both && !self.red && here().gulf() && self.kind() == crate::gulf::NIGHTHAWK; let all = if self.rocket(red) { &[Duty::Defend] } else if heavy { &[Duty::Strike, Duty::Bridge][..] } else { duties(red) }; let d = all[(self.roll() * all.len() as f32) as usize % all.len()]; if !red && self.mover() && matches!(d, Duty::Sweep | Duty::Defend | Duty::Fleet) { continue } if self.board.iter().filter(|t| t.red == red && t.duty == d).count() > if heavy { 4 } else { 1 } { continue } if self.board.iter().any(|t| t.red == red && t.duty == d && matches!(d, Duty::Fleet | Duty::Defend)) { continue } let t = self.task(d, red); if t.as_ref().is_some_and(|t| !self.board.iter().any(|b| b.red == red && b.duty == t.duty && if heavy { b.place == t.place } else { b.front == t.front })) { return t } } None }
    pub fn fill(&mut self) { for red in [false, true] { if self.both || red == self.red { while self.board.iter().filter(|t| t.red == red).count() < 5 { match self.any(red) { Some(t) => self.board.push(t), None => break } } } } }
    /// Whoever flies a heavy bomber of 1944 or 1945 is sent for works, yards and bridges, not for tanks. So is the Nighthawk of 1991, see `any`.
    fn heavy(&self, red: bool) -> bool { here().west() && !self.both && self.red == red && crate::reich::hauls(self.kind()) }
    /// The Komet has fuel for one place only: the oil works beside its field.
    fn rocket(&self, red: bool) -> bool { here().reich() && !self.both && self.red == red && self.kind() == crate::reich::ME163 }
    /// Over Vietnam attack pilots leave the MiGs to others. All they do helps the troops, so each sortie weighs less and the North pushes harder.
    fn mover(&self) -> bool { here().nam() && !self.both && !self.red && crate::vietnam::mover(self.kind()) }
    /// The player's own idea: a duty at a point on the strategic map, moved to where there is something of that kind to do.
    pub fn own(&self, duty: Duty, p: Vec2, red: bool) -> Task {
        if here().midway() { let (q, place) = crate::midway::own(self, duty, p, red); return Task { duty, x: q.x, y: q.y, place, left: 1, front: 0, own: true, red } }
        let k = self.live().into_iter().min_by(|a, b| self.line(*a).distance(p).total_cmp(&self.line(*b).distance(p))).unwrap_or(0); let (name, beach, city) = here().fronts[k]; let w = &here().words; let (l, city) = (self.line(k), here().cities[city].at); let b = here().bases[here().homes..].iter().filter(|b| red || here().year != 1951 || !crate::korea::manchuria(b.at)).min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p))).unwrap_or(&here().bases[0]); let home = here().bases[..here().homes].iter().min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p))).unwrap();
        let near = |v: &'static [(&'static str, Vec2)]| { let q = v.iter().min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))).unwrap(); (dry(q.1), q.0.to_string()) }; let (q, place) = if red { match duty { Duty::Sead if here().britain() => near(&crate::channel::CHAIN), Duty::Defend if escorts(true) || here().far() => near(here().cells), Duty::Support => (l, format!("{name} front")), Duty::Column => (dry(l.lerp(city, 0.9)), format!("Road to {name}")), Duty::Sead => (dry(l.lerp(city, 0.35)), format!("Behind {name}")), Duty::Strike => if self.quiet() || home.at.distance(p) < city.distance(p) { (home.at, home.name.into()) } else { (dry(l.lerp(city, 0.75)), format!("{name} depot")) }, Duty::Ships => (wet(p), "Your patrol".into()), Duty::Sweep => (p, "Your patrol".into()), Duty::Defend => (b.at, b.name.into()), Duty::Fleet => (self.boats(k), here().words.supply.into()), Duty::Roam => (p, "Anywhere".into()), Duty::Bridge | Duty::Rescue | Duty::Scud | Duty::Search => (p, String::new()) } }
            else { match duty { Duty::Roam | Duty::Search => (p, "Anywhere".into()), Duty::Bridge => { let q = here().bridges.iter().min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))).unwrap(); (q.1, q.0.into()) } Duty::Rescue if here().rafts() => { let q = here().downs.iter().min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))).unwrap(); (wet(q.1), q.0.into()) } Duty::Rescue => near(here().downs), Duty::Scud => near(&crate::gulf::BOXES), Duty::Sead if here().nam() => near(here().sites), Duty::Strike if here().nam() && b.at.distance(p) > 14000. => near(here().depots), Duty::Defend if escorts(false) || here().falk() => near(here().cells),
                Duty::Support => (self.line(k), format!("{name} front")), Duty::Column => (if here().pac() { crate::pacific::landing(k).0 } else { dry(beach.lerp(self.line(k), 0.1)) }, at_front(w.road, name)), Duty::Sead => (self.line(k).lerp(beach, 0.4), at_front(w.camp, name)), Duty::Strike => if b.at.distance(p) < beach.distance(p) { (b.at, b.name.into()) } else { (beach, at_front(w.depot, name)) }, Duty::Ships => (wet(p), "Your patrol".into()), Duty::Sweep => (p, "Your patrol".into()), Duty::Defend => (home.at, home.name.into()), Duty::Fleet => (self.group(), w.group.into()) } };
        Task { duty, x: q.x, y: q.y, place, left: 1, front: k, own: true, red }
    }
    /// The sortie without a task. It has the same place for everyone, so that a server needs only one.
    pub fn roam(&self, red: bool) -> Task { self.own(Duty::Roam, here().fronts[0].1, red) }
    /// Where the supply ships of the enemy gather.
    fn boats(&self, k: usize) -> Vec2 { if here().nam() { wet(here().lanes[k].1) } else { wet(here().fronts[k].1 + vec2(-30000., 9000.)) } }
    /// What a click on the map most likely means.
    pub fn guess(&self, p: Vec2, red: bool) -> Duty {
        if here().midway() { return crate::midway::guess(self, p, red) } let near = |q: Vec2, r: f32| q.distance(p) < r; if red { return if here().britain() && crate::channel::CHAIN.iter().any(|c| near(c.1, 5000.)) { Duty::Sead } else if (0..here().fronts.len()).any(|k| self.fronts[k].pla > 0. && near(self.line(k), 9000.)) { Duty::Support } else if here().bases[..here().homes].iter().any(|b| near(b.at, 9000.)) || here().fronts.iter().any(|f| near(here().cities[f.2].at, 9000.)) { Duty::Strike } else if here().bases[here().homes..].iter().any(|b| near(b.at, 14000.)) { Duty::Defend } else if country().sea(p.x, p.y) && (p.x > 0. && !here().chan() || here().nam() && near(here().harbour, 30000.)) { Duty::Ships } else if country().sea(p.x, p.y) { Duty::Fleet } else { Duty::Sweep } } if here().gulf() && crate::gulf::BOXES.iter().any(|b| near(b.1, 14000.)) { return Duty::Scud } if here().bridges.iter().any(|b| near(b.1, 6000.)) { return Duty::Bridge } if here().sites.iter().any(|b| near(b.1, 6000.)) { return Duty::Sead } if here().depots.iter().any(|b| near(b.1, 9000.)) { return Duty::Strike }
        if (0..here().fronts.len()).any(|k| self.fronts[k].pla > 0. && near(self.line(k), 9000.)) { Duty::Support } else if here().fronts.iter().any(|f| near(f.1, 8000.)) || here().bases[here().homes..].iter().any(|b| near(b.at, 14000.)) { Duty::Strike } else if near(self.group(), 25000.) { Duty::Fleet } else if here().bases[..here().homes].iter().any(|b| near(b.at, 9000.)) { Duty::Defend } else if country().sea(p.x, p.y) && (p.x < 0. || here().nam()) { Duty::Ships } else { Duty::Sweep }
    }
    /// Bombs have hit runways. News only of a field that is closed by them.
    pub fn dig(&mut self, new: Vec<Hole>) { for h in new { let was = shut(&self.holes, h.base); if self.holes.iter().filter(|q| q.base == h.base).count() < 24 { self.holes.push(h) } if !was && shut(&self.holes, h.base) { self.tell(format!("The runway at {} is closed by craters.", here().bases[h.base].name)) } } }
    /// The same for a raid that nobody watched, if there is a runway where it went.
    fn pound(&mut self, t: &Task, n: f32) { let Some(base) = here().bases.iter().position(|b| b.at.distance(t.at()) < 100. && b.ours == t.red) else { return }; let v = (0..n.round() as usize).map(|_| Hole { base, x: (self.roll() - 0.5) * 40., y: (self.roll() - 0.5) * 2. * (land::RUNWAY.1 - 60.), left: FILL }).collect(); self.dig(v) }
    /// The gangs fill one crater after the other, at every airfield at once, and slower where the base itself is in ruins.
    fn mend(&mut self, hours: f32) { for base in 0..here().bases.len() { let was = shut(&self.holes, base); let slow = self.slow(base); let Some(k) = self.holes.iter().position(|h| h.base == base) else { continue }; self.holes[k].left -= if slow { hours * 0.5 } else { hours }; if self.holes[k].left <= 0. { self.holes.remove(k); if was && !shut(&self.holes, base) { self.tell(format!("The runway at {} is open again.", here().bases[base].name)) } } } }
    /// Repairs take twice as long where the base is in ruins or has nothing left to mend it with.
    fn slow(&self, base: usize) -> bool { base.checked_sub(here().homes).is_some_and(|b| self.bases[b] < 0.35) || self.stock(crate::supply::FIELDS + base)[crate::supply::PARTS] < 10. }
    /// When a closed runway will be open again, in minutes of the war.
    pub fn opens(&self, base: usize) -> Option<u32> { let mut w = self.holes.clone(); let mut hours = 0.; while shut(&w, base) { let k = w.iter().position(|h| h.base == base)?; hours += w.remove(k).left; } let slow = self.slow(base); (hours > 0.).then(|| self.now() + (hours * if slow { 120. } else { 60. }).ceil() as u32) }
    /// The part of a side's airfields that can send up aircraft.
    fn open(&self, red: bool) -> f32 { let v: Vec<usize> = (0..here().bases.len()).filter(|b| here().bases[*b].ours != red && !self.barred(*b)).collect(); v.iter().filter(|b| !shut(&self.holes, **b)).map(|b| self.sends(*b)).sum::<f32>() / v.len().max(1) as f32 + (here().midway() && red || here().falk() && !red) as u8 as f32 }
    /// How a task turned out changes the war: `share` is how much of it was done, 0 to 1.
    fn count(&mut self, t: &Task, share: f32) { self.weigh(t, share, false) }
    /// The same, and whether it was `seen`: whoever flew with it has already hit what was hit.
    fn weigh(&mut self, t: &Task, share: f32, seen: bool) {
        if here().midway() { return crate::midway::count(self, t, share.clamp(0., 1.), seen) }
        if here().britain() && t.red && t.duty == Duty::Sead && !self.quiet() { crate::channel::blind(self, t.at(), share) } if self.quiet() { return if here().japan() { crate::japan::count(self, t, share.clamp(0., 1.)) } else { crate::channel::count(self, t, share.clamp(0., 1.)) } }
        if here().falk() && t.red && t.duty == Duty::Ships { if let Some(k) = (0..self.carriers.len()).find(|k| crate::midway::name(*k) == t.place) { if !seen { crate::midway::hit(self, k, 0.12 * share.clamp(0., 1.)) } self.fleet -= 6. * share.clamp(0., 1.); return } }
        let mover = !t.red && self.mover(); let f = &mut self.fronts[t.front]; let s = share.clamp(0., 1.) * if mover { 0.5 } else { 1. }; if t.red { match t.duty {
            Duty::Support => { f.roc = (f.roc - 13. * s).max(5.); f.pla += 3. * s } Duty::Column => f.roc = (f.roc - 6. * s).max(5.), Duty::Sead => { f.roc = (f.roc - 5. * s).max(5.); f.pla += 4. * s } Duty::Strike => { f.roc = (f.roc - 6. * s).max(5.); self.marines = (self.marines - 2. * s).max(0.) }
            Duty::Ships => { self.marines = (self.marines - 9. * s).max(0.); self.fleet -= 4. * s } Duty::Sweep => { f.roc = (f.roc - 4. * s).max(5.); self.fighters = (self.fighters + 4. * s).min(64.) }
            Duty::Bridge | Duty::Rescue | Duty::Roam | Duty::Scud | Duty::Search => {} Duty::Defend => { self.fighters = (self.fighters - 8. * (1. - s)).max(0.); f.roc = (f.roc - 4. * s).max(5.) } Duty::Fleet => { self.ships = (self.ships - 6. * (1. - s)).max(0.); f.pla += 5. * s } } return } match t.duty { Duty::Roam | Duty::Search => {} Duty::Scud => { self.scuds = (self.scuds - 0.16 * s).max(0.); self.fleet = (self.fleet + 3. * s).min(100.) } Duty::Bridge => { if s >= 0.99 { self.broke(t.at()) } self.ships = (self.ships - 4. * s).max(0.); for f in &mut self.fronts { if f.pla > 0. { f.pla = (f.pla - 4. * s).max(1.) } } } Duty::Rescue => { self.marines = (self.marines + 5. * s).min(100.); f.roc += 3. * s; if s >= 0.99 { self.squadron += 1; self.fresh.push("The pilot is safe aboard. The squadron has someone back.".into()) } }
            Duty::Support => { f.pla = (f.pla - 16. * s).max(0.); f.roc += 3.5 * s } Duty::Column => f.pla = (f.pla - 10.5 * s).max(0.), Duty::Sead => f.sams = (f.sams - 2.5 * s).max(0.),
            Duty::Strike => match here().bases[here().homes..].iter().position(|b| b.at.distance(t.at()) < 100.) { Some(b) => { self.bases[b] = (self.bases[b] - 0.7 * s).max(0.); self.fighters = (self.fighters - 5. * s).max(0.) } None => { f.pla = (f.pla - 10.5 * s).max(0.); if here().far() { self.ships = (self.ships - 2. * s).max(0.) } } },
            Duty::Ships => self.ships = (self.ships - 3. * s).max(0.), Duty::Sweep => self.fighters = (self.fighters - 3. * s).max(0.),
            Duty::Defend => { self.fighters = (self.fighters - 3. * s).max(0.); f.roc = (f.roc - 8. * (1. - s)).max(5.) } Duty::Fleet => { self.fighters = (self.fighters - 3. * s).max(0.); self.fleet -= 16. * (1. - s); self.marines = (self.marines - 6. * (1. - s)).max(0.) } }
    }
    /// Count a task that is over, and put it in the news.
    pub fn report(&mut self, t: &Task, s: f32) { if t.duty == Duty::Roam { return } self.weigh(t, s, true); if t.duty == Duty::Defend { self.pound(&Task { red: !t.red, ..t.clone() }, 4. * (1. - s)) } let how = if s >= 0.99 { "done" } else if s >= 0.5 { "mostly done" } else if s > 0. { "partly done" } else { "not done" }; self.tell(format!("{}, {}: {how}.", t.duty.name(), t.place)) }
    /// Something was hit that was nobody's task.
    pub fn also(&mut self, q: &Target) { if q.cargo.is_some() { return } if q.kind == Kind::Radar { return crate::channel::blind(self, q.pos.truncate(), 1.) } if here().midway() { if q.kind == Kind::Landing { self.ships = (self.ships - 1.6).max(0.) } return } if self.quiet() && q.kind != Kind::Junk { if q.kind.blue() { self.fleet = (self.fleet - 0.8).max(0.) } else { self.fighters = (self.fighters - 0.4).max(0.) } return } match q.kind { Kind::Landing => self.ships = (self.ships - 1.).max(0.), Kind::Amphib => self.marines = (self.marines - 3.).max(0.), Kind::Escort => self.fleet -= 4., Kind::Junk => self.ships = (self.ships - 0.5).max(0.), Kind::Bridge => { self.broke(q.pos.truncate()); self.ships = (self.ships - 3.).max(0.); self.tell("A bridge behind the front is down.".into()) } Kind::Hulk | Kind::Destroyer | Kind::Pilot | Kind::Jolly | Kind::Carrier | Kind::Flattop => {} Kind::Scud => self.scuds = (self.scuds - 0.05).max(0.), k => { let n = (0..here().fronts.len()).min_by(|a, b| here().fronts[*a].1.distance(q.pos.truncate()).total_cmp(&here().fronts[*b].1.distance(q.pos.truncate()))).unwrap(); if k == Kind::Launcher { self.fronts[n].sams = (self.fronts[n].sams - 0.8).max(0.) } if k.blue() { self.fronts[n].roc = (self.fronts[n].roc - 1.2).max(5.) } else { self.fronts[n].pla = (self.fronts[n].pla - 1.5).max(0.) } } } }
    /// Minutes since the war began, with the seconds.
    pub fn minute(&self) -> f32 { (self.hour * 60 + self.mins) as f32 + self.secs / 60. }
    /// Bring a finished or broken-off flight home into the war. The next jet takes an hour at least.
    pub fn settle(&mut self, f: &mut Fight) {
        f.sync(self); if f.may_leave() { self.at = f.stands_at() }
        let mut all = vec![]; for (i, o) in f.orders.iter().enumerate() { let s = f.share(i); if i > 0 && s == 0. && o.leaked == 0 { continue } all.push((o.task.clone(), s)) }
        self.fleet -= f.orders.iter().filter(|o| o.task.duty == Duty::Scud).map(|o| o.leaked as f32 * 1.5).sum::<f32>(); for (t, s) in &all { self.report(t, *s) } for q in f.targets.iter().filter(|q| q.cargo.is_some() && q.hp <= 0. && !q.gone && !q.counted) { self.toll(q) } for j in f.jets.iter().skip(1).filter(|j| j.big.is_some() && !j.raid && j.dead && !j.gone) { self.airlift(j.enemy) }
        if f.roams() { let ground = f.targets.iter().filter(|q| q.hp <= 0. && !q.gone && f.foe(q.kind)).count(); self.tell(format!("Your own sortie: {ground} ground targets and {} aircraft destroyed.", f.kills)) }
        // whatever else was hit on the way
        for (i, q) in f.targets.iter().enumerate().filter(|(i, q)| q.hp <= 0. && !f.orders.iter().any(|o| o.targets.contains(i) && f.targets[*i].must)) { let _ = i; if f.foe(q.kind) { self.also(q) } }
        for i in 1..f.jets.len() { let j = &f.jets[i]; if j.enemy != f.red() && j.dead && !j.gone && j.big.is_none() && !f.orders.iter().any(|o| o.jets.contains(&i)) { self.downed(j.enemy) } } let near = f.orders.first().map_or(0, |o| o.task.front); self.friendly(near, f.blue);
        self.flown += 1; let lost = f.jets.iter().filter(|j| j.lead.is_some() && j.dead).count() as u32; let red = f.red(); let unit = if red { "regiment" } else { "squadron" }; let left = self.hangar(red); if lost > 0 { *left = left.saturating_sub(lost); let n = *left; self.tell(format!("{lost} of your wingmen did not come back. {n} aircraft left in the {unit}.")) } if f.jets[0].dead || f.seat.is_some() || f.doom.is_some() { let left = self.hangar(red); *left = left.saturating_sub(1); let n = *left; self.tell(format!("One of our {}s was lost. {n} left in the {unit}.", f.jets[0].air().name)) } self.board.retain(|b| !all.iter().any(|(t, _)| b == t)); self.ready = self.ready.max(self.now() + 60)
    }
    /// Troops hit by their own aircraft, the defenders' first.
    pub fn friendly(&mut self, k: usize, hit: [u32; 2]) { let f = &mut self.fronts[k]; f.roc = (f.roc - 2. * hit[0] as f32).max(5.); f.pla = (f.pla - 2. * hit[1] as f32).max(0.) }
    /// One jet of a side was shot down that was nobody's task.
    pub fn downed(&mut self, red: bool) { if !red && self.quiet() { self.fleet = (self.fleet - 1.2).max(0.) } else if red { self.fighters = (self.fighters - 1.).max(0.) } else { self.marines = (self.marines - 0.7).max(0.) } }
    pub fn now(&self) -> u32 { self.hour * 60 + self.mins + (self.secs / 60.) as u32 }
    /// Take these tasks off the board: you are flying them. The next jet is ready four hours after this one leaves.
    pub fn launch(&mut self, t: &Task) { self.board.retain(|b| b != t); self.ready = self.now() + 240 }
    /// When the next one of these can go: the Nighthawks of 1991 flew only in the dark, from six in the evening until half past five. shortcut: a server lets them go at any hour.
    pub fn ready_for(&self, make: usize) -> u32 { let at = self.ready.max(self.now()); let day = at % 1440; if here().gulf() && make == crate::gulf::NIGHTHAWK && (330..1080).contains(&day) { at + 1080 - day } else { self.ready } }
    /// Where the first carrier group is now, or the convoy that stands for it.
    pub fn group(&self) -> Vec2 { if here().decks.is_empty() { here().group[0] } else { crate::deck::Beat::of(0).at(self.sailed).0 } }
    /// The war goes on by this many seconds. Returns what has just been reported.
    pub fn pass(&mut self, secs: f32) -> Vec<String> {
        self.sailed += (crate::deck::STEAM * secs) as f64; let at = self.group(); for t in self.board.iter_mut().filter(|t| t.duty == Duty::Fleet && !t.red) { (t.x, t.y) = (at.x, at.y) } if here().midway() { crate::midway::follow(self) } self.stocked();
        if self.over.is_none() { self.secs += secs } while self.secs >= 600. && self.over.is_none() { self.secs -= 600.; self.mins += 10; self.mend(1. / 6.); self.haul(1. / 6.); self.others(); let turn = self.mins >= 60; if turn { self.mins = 0; self.hour += 1; self.expire(); self.trade() } self.drift(1. / 24.); self.court(1. / 24.); if self.over.is_some() { self.board.clear() } else if turn { let quiet = self.quiet(); self.board.retain(|t| t.own || quiet || matches!(t.duty, Duty::Ships | Duty::Sweep | Duty::Fleet | Duty::Defend) || self.fronts[t.front].pla > 0. && self.fronts[t.front].line < 1.); self.fill() } }
        std::mem::take(&mut self.fresh)
    }
    /// The Navy's attack squadrons hand in the Skyraider for the Skyhawk on the fifth day of the war of 1966.
    fn trade(&mut self) { use crate::vietnam::{A1, A4}; if here().id == "vietnam66" && self.make == Some(A1) && self.hour >= 96 { self.make = Some(A4); self.tell("Your squadron has handed in its Skyraiders. From now on you fly the A-4 Skyhawk.".into()) } }
    /// The aircraft the player signs up for, which decides the side and what is worth putting on the board.
    pub fn sign(&mut self, make: usize) { self.make = Some(make); self.side(AIR[make].red); if here().nam() { self.board.clear(); self.fill() } }
    /// 1972 begins with what became of 1966, where that war was fought to its end.
    pub fn after(&mut self, old: &War) { let Some((held, _)) = &old.over else { return }; let k = if *held { 1. } else { -1. }; for f in &mut self.fronts { f.roc += 4. * k } self.fighters -= 6. * k; self.tell(if *held { "The line of 1966 still stands. Our troops know this ground." } else { "The North has held the hills since 1966, and it shows." }.into()) }
    /// Whether the news is written for this side.
    fn ours(&self, red: bool) -> bool { red == (self.red && !self.both) }
    /// Both air forces fly for the war without waiting for the player: flights arrive, and new ones set out.
    fn others(&mut self) {
        let now = self.now(); let (over, up) = std::mem::take(&mut self.sorties).into_iter().partition(|s: &Sortie| s.due <= now); self.sorties = up;
        for s in over { let r = self.roll(); let share = if r < 0.3 { 0. } else if r < 0.7 { 0.5 } else { 1. }; if self.fronts[s.task.front].pla <= 0. && !self.quiet() { continue } if here().cold() && s.task.red && r > 0.8 { self.trespass((r > 0.9) as usize, true, 60.) } self.count(&s.task, share * OTHERS[s.task.red as usize]); self.cut(&s.task, share); if s.task.duty == Duty::Strike { let task = s.task.clone(); self.pound(&task, share * 3.) } let how = ["it failed", "partly done", "done"][(share * 2.) as usize];
            self.tell(if self.ours(s.task.red) { format!("{} flight, {}, {}: {how}.", s.call, s.task.duty.said(), s.task.place) } else { format!("The enemy struck: {}, {}: {how}.", s.task.duty.said(), s.task.place) }) }
        for red in [false, true] {
            if self.roll() > 0.12 * self.open(red) || red && self.fighters < 4. { continue } let Some(call) = calls(red)[..4].iter().find(|c| !self.sorties.iter().any(|s| s.call == **c)) else { continue }; let Some(task) = self.any(red).filter(|t| !matches!(t.duty, Duty::Defend | Duty::Fleet | Duty::Rescue)) else { continue };
            if self.ours(red) { self.tell(format!("{call} flight is off: {}, {}.", task.duty.said(), task.place)) } let due = now + 30 + (self.roll() * 30.) as u32; self.sorties.push(Sortie { task, call: call.to_string(), due })
        }
    }
    /// Both aircraft of a flight were shot down before they were done.
    pub fn lost(&mut self, call: &str) { let Some(k) = self.sorties.iter().position(|s| s.call == call) else { return }; let s = self.sorties.remove(k); self.tell(if self.ours(s.task.red) { format!("{call} flight did not come back.") } else { format!("An enemy raid was stopped: {}, {}.", s.task.duty.said(), s.task.place) }) }
    /// An hour is up: tasks nobody flew in time are lost.
    fn expire(&mut self) { for t in std::mem::take(&mut self.board) { if t.left > 1 { self.board.push(Task { left: t.left - 1, ..t }) } else if !t.own { match t.duty { _ if self.quiet() && matches!(t.duty, Duty::Strike | Duty::Sead | Duty::Ships | Duty::Sweep | Duty::Rescue) => {} _ if t.red => match t.duty { Duty::Defend => { self.count(&t, 0.4); self.pound(&Task { red: false, ..t.clone() }, 3.); self.tell(if escorts(true) { if here().falk() { "Sea Harriers broke into a formation of Skyhawks." } else { "Hurricanes broke into a formation of Heinkels." }.into() } else if here().far() { format!("{}: nobody stopped them.", t.place) } else { format!("{} was bombed.", t.place) }) } Duty::Fleet => { self.count(&t, 0.3); self.tell(here().words.supply_hit.into()) } Duty::Support => { let f = &mut self.fronts[t.front]; f.pla = (f.pla - 2.).max(0.); self.tell(format!("The attack at {} was thrown back.", here().fronts[t.front].0)) } _ => {} }, Duty::Defend => { self.count(&t, 0.45); self.pound(&Task { red: true, ..t.clone() }, 3.); self.tell(if escorts(false) { if here().chan() { "Focke-Wulfs broke into a formation of Fortresses." } else if here().japan() { "Shidens broke into a formation of Superfortresses." } else if here().pac() { "Zeros broke into a formation of Mitchells." } else { "MiGs broke into a bomber stream." }.into() } else { format!("{} was bombed.", t.place) }) } Duty::Rescue => self.tell(format!("The pilot at {} was taken prisoner.", t.place)), Duty::Fleet => { self.count(&t, 0.5); self.tell(here().words.fleet_hit.into()) } Duty::Support => { let f = &mut self.fronts[t.front]; f.roc = (f.roc - 4.).max(5.); self.tell(format!("The line gave ground at {}.", here().fronts[t.front].0)) } _ => {} } } } }
    /// Fighting, supply and repairs over `q` of a four-hour watch.
    fn drift(&mut self, q: f32) { if here().midway() { return crate::midway::drift(self, q) } if self.quiet() { return if here().japan() { crate::japan::aloft(self, q) } else { self.aloft(q) } }
        // the defenders lose without their player, and win when the PLA is without its own
        let hard = [0.85, 1., 1.12][self.level] * (1. - self.tide) + [0.58, 0.5, 0.44][self.level] * if here().japan() { 2. } else { 1. } * self.tide; let hard = hard * if !here().nam() || self.tide > 0.5 { 1. } else if self.heavy(false) { if here().japan() { 4. } else { 1.88 } } else if self.mover() { if here().britain() { 2.6 } else if here().gulf() { if self.kind() == crate::gulf::NIGHTHAWK { 1.33 } else { 1.52 } } else { 1.55 } } else if here().gulf() { 1.14 } else if here().britain() { 1.1 } else if here().chan() { 1.22 } else if here().pac() { 1.1 } else if here().falk() { 1.22 } else { 1.25 }; let air = (self.fighters / 64.).min(1.); let sea = (self.ships / 26.).min(1.); let mut news = vec![];
        for k in self.live() { let help = self.ashore == Some(k); use crate::supply::{AMMO, FUEL, PARTS}; let (theirs, mine) = ([FUEL, AMMO, PARTS].map(|g| self.troops(k, true, g)), [FUEL, AMMO, PARTS].map(|g| self.troops(k, false, g))); let f = &mut self.fronts[k]; let (p, r) = (f.pla, f.roc); f.pla = (p + q * (match here().year { 1943 => 1.64, 1944 | 1945 => 1.90, 1966 | 1972 => 1.73, 1975 => 1.70, 1982 => 1.60, 1991 => 1.54, _ => 1.76 } * sea * hard * theirs[PARTS] - r * 0.034 * mine[AMMO])).max(0.); f.roc = (r + q * ((1.6 + if help { 3. } else { 0. }) * mine[PARTS] - p * 0.024 * (0.7 + 0.5 * air) * hard * theirs[AMMO])).max(5.); f.sams = (f.sams + 0.35 * q * sea).min(3.); f.line = (f.line + (0.082 + 0.037 * self.tide) * if !here().west() { 1. } else if f.pla > f.roc { 0.2 } else { 1.2 } * if f.pla > f.roc { theirs[FUEL] } else { mine[FUEL] } * q * (f.pla - f.roc) / (f.pla + f.roc)).clamp(0., 1.);
            if f.pla < 6. || f.line <= 0. && f.pla < f.roc * 0.5 { f.pla = 0.; f.sams = 0.; f.line = 0.; news.push(at_front(here().words.gone, here().fronts[k].0)) } else if f.line >= 1. { news.push(format!("{} has fallen.", here().fronts[k].0)) } }
        for n in news { self.tell(n) } self.ships = (self.ships + 0.25 * q).min(26.); let up: f32 = self.bases.iter().enumerate().filter(|(b, _)| !shut(&self.holes, b + here().homes) && !self.barred(b + here().homes)).map(|q| q.1 * self.sends(q.0 + here().homes)).sum(); self.fighters = (self.fighters + 0.12 * q * up * if here().far() { 0.4 + 0.6 * sea } else { 1. }).min(64.); for b in &mut self.bases { *b = (*b + 0.05 * q).min(1.) } if here().gulf() { self.boxes(q) } self.fleet = (self.fleet + 0.6 * q).min(100.);
        if self.ashore.is_none() { self.marines += 3.6 * q * (self.fleet / 100.).max(0.); if self.marines >= 100. { let live = self.live(); if let Some(k) = live.into_iter().max_by(|a, b| self.fronts[*a].line.total_cmp(&self.fronts[*b].line)) { self.marines = 100.; self.ashore = Some(k); self.fronts[k].roc += 45.; self.tell(at_front(here().words.landed, here().fronts[k].0)) } } }
        let lost = self.fronts.iter().filter(|f| f.line >= 1.).count(); let clear = self.live().is_empty();
        self.over = if lost >= 2 { Some((false, here().words.cities.into())) } else if self.fleet <= 0. { Some((false, here().words.fleet.into())) } else if self.squadron == 0 { Some((false, "The squadron has no aircraft left.".into())) } else if self.reds == 0 { Some((true, "The regiment has no aircraft left.".into())) }
            else if clear { Some((lost == 0, if lost == 0 { here().words.won } else { here().words.half }.into())) } else { None };
    }
    /// Scuds fly at Israel and Riyadh as long as launchers work, and each one strains the coalition. New ones come out of hiding.
    fn boxes(&mut self, q: f32) {
        self.fleet -= 1.9 * (1. - 0.45 * self.tide) * q * self.scuds; self.scuds = (self.scuds + 0.03 * q).min(1.); if self.roll() < q * 0.35 * self.scuds { let n = (self.roll() * 4.) as usize % 4; self.tell(["Three Scuds have come down in Tel Aviv. Israel wants to strike back.", "A Patriot has met a Scud over Riyadh.", "A Scud has come down near Dhahran.", "Sirens in Haifa. A Scud fell in the sea."][n].into()) }
    }
    /// The same for the Battle of Britain while it is fought in the air: aircraft and pilots wear away on both sides, the barges gather, and the radar stations are mended.
    fn aloft(&mut self, q: f32) {
        let (air, eyes, us) = ((self.fighters / 64.).min(1.), self.radar.iter().sum::<f32>() / self.radar.len().max(1) as f32, self.fleet / 100.); let hard = [0.85, 1., 1.12][self.level] * (1. - self.tide) + [0.62, 0.54, 0.48][self.level] * self.tide; let hard = hard * if self.tide < 0.5 && self.mover() { 1.5 } else { 1. };
        self.fleet = (self.fleet + q * (1.74 - (3.4 + 7.5 * self.tide) * air * hard * (1.35 - 0.35 * eyes))).clamp(0., 100.); self.fighters = (self.fighters + q * ((2.2 - 0.75 * self.tide) - 1.5 * us * (0.6 + 0.4 * eyes) / hard.max(0.5))).clamp(0., 64.); self.ships = (self.ships + 0.98 * q).min(26.); for r in self.radar.iter_mut() { *r = (*r + 0.09 * q).min(1.) } for b in &mut self.bases { *b = (*b + 0.05 * q).min(1.) }
        if self.fleet <= 25. && self.ships >= 12. && self.hour >= 72 { return crate::channel::land(self) }
        self.over = if self.squadron == 0 { Some((false, "The squadron has no aircraft left.".into())) } else if self.reds == 0 { Some((true, "The wing has no aircraft left.".into())) } else if self.fighters < 8. { Some((true, "The Luftwaffe is worn out. The barges go back to the Rhine.".into())) } else if self.hour >= 240 { Some((true, "Autumn storms close the Channel. Sea Lion is put off for good.".into())) } else { None };
    }
}
fn at_front(s: &str, name: &str) -> String { s.replace("{}", name) }
/// The nearest dry, or wet, ground to a point.
fn seek(p: Vec2, sea: bool) -> Vec2 { let l: &land::Land = country(); for r in 0..60 { for a in 0..12 { let q = p + Vec2::from_angle(a as f32 * 0.5236) * r as f32 * 400.; if l.sea(q.x, q.y) == sea { return q } } } p }
/// The direction with the most open water from `p`, and how much of it, up to 20 km.
pub fn open(p: Vec2) -> (Vec2, f32) { let l = country(); (0..24).map(|i| { let d = Vec2::from_angle(i as f32 * 0.2618); (d, (1..101).take_while(|k| { let q = p + d * *k as f32 * 200.; l.sea(q.x, q.y) }).count() as f32 * 200.) }).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap() }
pub fn dry(p: Vec2) -> Vec2 { seek(p, false) }
pub fn wet(p: Vec2) -> Vec2 { seek(p, true) }

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    #[test] fn everyone_has_an_open_field_on_the_first_day() { use crate::sim::{starts, AIR};
        for w in crate::land::wars() { crate::land::go(w.id); for make in w.crews.iter().flat_map(|c| c.iter()) { let mut war = War::new(9, 1); war.side(AIR[*make].red); assert!(starts(*make).any(|s| !war.shut_out(s)), "{}: {}", w.id, AIR[*make].name) } } crate::land::go("taiwan") }
    #[test] fn a_sortie_without_a_task_counts_too() { use crate::{land::go, sim::{at_war, loads, starts, Ctl, AIR}};
        for w in crate::land::wars() { go(w.id); for red in [false, true] { let make = (0..AIR.len()).find(|k| at_war(*k) && AIR[*k].red == red).unwrap(); let mut war = War::new(9, 1); war.side(red); let t = war.roam(red); let mut f = Fight::war(&war, &t, None, starts(make).start, loads(make)[0].1, 9).flying(make); for _ in 0..200 { f.step(Ctl::default(), 0.05) }
            assert!(f.roams() && !f.finished() && f.over.is_none() && !f.orders[0].closed && f.steer_to(0).0 == "TGT", "{} {red}: {:?}", w.id, f.steer_to(0)); assert!(f.calls().iter().any(|c| c.0 == crate::ramp::Call::Task));
            let hit: Vec<usize> = (0..f.targets.len()).filter(|k| f.targets[*k].hp > 0. && f.foe(f.targets[*k].kind) && !f.targets[*k].kind.ship() && f.targets[*k].cargo.is_none()).take(4).collect(); if w.id == "midway42" || w.id == "japan45" && red { continue }      /* only water and ships */ assert!(hit.len() == 4, "{} {red}: only {} to hit", w.id, hit.len()); for k in hit { f.targets[k].hp = 0. } let men = |w: &War| if w.quiet() { if red { w.fleet } else { w.fighters } } else { w.fronts.iter().map(|q| if red { q.roc } else { q.pla }).sum::<f32>() }; let was = men(&war); war.settle(&mut f); assert!(men(&war) < was, "{} {red}", w.id); assert!(war.news.iter().any(|s| s.contains("4 ground targets")) && !war.news.iter().any(|s| s.contains("Own sortie")), "{:?}", war.news) } } go("taiwan") }
    /// Fight a whole war, flying one sortie a watch that goes well `odds` of the time.
    /// The hours that a war of Japan skips between August and the landing.
    fn summer() -> u32 { if here().japan() { 1998 } else { 0 } }
    pub fn war(seed: u32, odds: f32, make: usize) -> War {
        let mut w = War::new(seed * 7919 + 3, 1); w.sign(make); while w.over.is_none() && w.hour < 24 * 60 + summer() { w.ready = 0; if odds > 0. && w.ready_for(make) == 0 { let t = w.board.iter().max_by_key(|t| match t.duty { Duty::Search | Duty::Ships if here().midway() => 5, Duty::Fleet => 4, Duty::Defend => 3, Duty::Support => 2, _ => 1 }).cloned(); if let Some(t) = t { let s = if w.roll() < odds { 1. } else { 0.2 }; w.count(&t, s); w.cut(&t, s); w.board.retain(|b| *b != t) } } w.pass(14400.); } w
    }
    #[test] fn a_campaign_in_a_jf17_goes_on() { let mut w = War::new(5, 1); w.begun = true; w.side(true); w.make = Some(8); let w: War = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap(); assert!(!at_war(8) && w.sound() && w.kind() == 2) }
    #[test] fn the_clock_runs_with_the_player() {
        let mut w = War::new(9, 1); let mut v = w.clone(); let from = w.now(); let t = w.board[0].clone(); assert!(w.time_left(&t) >= 240); w.launch(&t); v.launch(&t); assert!(!w.board.contains(&t) && w.ready == from + 240);
        for _ in 0..108000 { w.pass(1. / 60.); } v.pass(1800.); assert!((w.now() as i32 - from as i32 - 30).abs() <= 1 && v.now() == from + 30, "{} {}", w.now(), v.now()); assert!((w.fronts[0].pla - v.fronts[0].pla).abs() < 0.2);
        v.pass(210. * 60.); assert_eq!(v.now(), from + 240); assert!(stamp(1501) == "Day 2, 01:01");
    }
    #[test] fn the_player_decides_the_war() { use crate::vietnam::*; decided(&[("taiwan", 0, false), ("taiwan", 2, true), ("vietnam66", A4, false), ("vietnam66", F4C, false), ("vietnam66", MIG17, true), ("vietnam72", A7, false), ("pacific43", crate::pacific::F4U, false), ("pacific43", crate::pacific::SBD, false), ("pacific43", crate::pacific::ZERO, true)]) }
    #[test] fn the_player_decides_the_channel() { decided(&[("britain40", crate::channel::SPIT1, false), ("britain40", crate::channel::BLEN, false), ("britain40", crate::channel::EMIL, true), ("normandy44", crate::channel::P47, false), ("normandy44", crate::channel::GUSTAV, true)]) }
    #[test] fn the_player_decides_the_north() { decided(&[("arctic75", crate::arctic::F14A, false), ("arctic75", crate::arctic::F4, false), ("arctic75", 14, true)]) }
    #[test] fn the_player_decides_the_gulf() { decided(&[("gulf91", 0, false), ("gulf91", 132, false), ("gulf91", 133, false), ("gulf91", 134, true), ("gulf91", 65, true)]) }
    #[test] fn the_player_decides_the_islands() { use crate::{falk::*, midway::{SBD, F4F, VAL, ZERO}}; decided(&[("midway42", SBD, false), ("midway42", F4F, false), ("midway42", VAL, true), ("midway42", ZERO, true), ("falklands82", SHAR, false), ("falklands82", GR3, false), ("falklands82", A4B, true), ("falklands82", DAGGER, true)]) }
    #[test] fn the_player_decides_japan() { use crate::japan::*; decided(&[("japan45", F6F5, false), ("japan45", B29, false), ("japan45", SHIDEN, true), ("japan45", SUISEI, true)]) }
    fn decided(wars: &[(&str, usize, bool)]) { for &(id, make, red) in wars { land::go(id); println!("{id}, {}", AIR[make].name); {
        let mut won = [0; 4]; let mut days = [0; 4]; for (i, odds) in [0., 0.35, 0.65, 0.9].into_iter().enumerate() { for s in 0..80 { let w = war(s, odds, make); won[i] += (w.won() == Some(true)) as i32; days[i] += w.hour.saturating_sub(summer()) / 4; assert!(w.over.is_some() && w.sound(), "no end: {w:?}") } }
        println!("red {red}: wars won of 80 with no, poor, fair and good flying: {won:?}, sorties {:?}", days.map(|d| d / 80)); if std::env::var("PIXCS_LOOK").is_ok() { continue } assert!(won[0] == 0 && won[1] <= 24 && (match id { "gulf91" => 26, "midway42" => 8, "falklands82" => 20, "japan45" => 100, _ => 36 }..=if id == "japan45" { 150 } else { 64 }).contains(&(days[2] / 80)) && (24..=68).contains(&won[2]) && won[3] >= 68); } }
    }
    #[test] fn tasks_lie_where_they_should_in_vietnam() { land::go("vietnam72"); let l = country(); for s in 1..60 { let mut w = War::new(s * 31, 1); let red = s % 2 == 0; w.side(red); assert_eq!(w.board.len(), 5); for d in duties(red).iter().copied() { let Some(t) = w.task(d, red) else { continue }; let far = (t.at() - here().mid).abs(); assert!(far.x.max(far.y) < here().edge - 10000., "{t:?}"); match d { Duty::Ships => assert!(l.sea(t.x, t.y), "{t:?}"), Duty::Support | Duty::Column | Duty::Sead | Duty::Strike | Duty::Rescue => assert!(!l.sea(t.x, t.y), "{t:?}"), _ => {} } } } for k in 0..3 { let w = War::new(5, 1); assert_eq!(w.own(Duty::Support, w.line(k), false).front, k) } }
    #[test] fn tasks_lie_where_they_should() {
        let l = country(); for s in 1..60 { let mut w = War::new(s * 31, 1); w.side(s % 2 == 0); assert_eq!(w.board.len(), 5); for d in duties(s % 2 == 0).iter().copied() { let Some(t) = w.task(d, s % 2 == 0) else { continue }; match d { Duty::Ships => assert!(l.sea(t.x, t.y), "{t:?}"), Duty::Support | Duty::Column | Duty::Sead | Duty::Strike => assert!(!l.sea(t.x, t.y), "{t:?}"), _ => {} } } }
        let w = War::new(5, 1); for k in 0..3 { for red in [false, true] { assert_eq!(w.guess(w.line(k), red), Duty::Support); assert_eq!(w.own(Duty::Support, w.line(k), red).front, k) } } assert!(w.guess(here().bases[here().homes].at, false) == Duty::Strike && w.guess(here().bases[here().homes].at, true) == Duty::Defend && w.guess(here().bases[3].at, true) == Duty::Strike);
        let s = serde_json::to_string(&w).unwrap(); assert_eq!(serde_json::from_str::<War>(&s).unwrap(), w);
    }
}


//! The places of the Arctic campaign, 1975: from Bodo to the White Sea and from Lulea to Bear Island, at true size round Bardufoss. art/world.py reads the tables: run `python world.py arctic` after changing them.
use crate::{land::{here, Base, City, Land, Words, World}, sim::{fighter, Brief, Jet, Kind, Mission, Target}, war::Duty};
use macroquad::prelude::{vec2, Vec2};
// shortcut: one width for a degree of longitude, right at 69 north; the far south of the map is a tenth too narrow. A curved map only if somebody measures it
pub const fn at(lon: f32, lat: f32) -> Vec2 { vec2((lon - 18.540) * 39890., (lat - 69.056) * 111570.) }
const fn base(name: &'static str, lon: f32, lat: f32, heading: f32, z: f32, ours: bool) -> Base { Base { name, at: at(lon, lat), heading, z, ours } }
const fn city(name: &'static str, lon: f32, lat: f32, size: f32) -> City { City { name, at: at(lon, lat), size } }
/// How many of BASES, from the front, are friendly. The last three of them are neutral when the war begins, like the last of the other side: see `flag`.
const HOMES: usize = 8;
static BASES: [Base; 17] = [
    base("Bardufoss", 18.540, 69.056, 104., 77., true), base("Bodo", 14.365, 67.269, 73., 13., true), base("Evenes", 16.678, 68.489, 176., 26., true), base("Andoya", 16.144, 69.2925, 147., 12., true), base("Banak", 24.9735, 70.0688, 171., 8., true),
    base("Jokkmokk", 20.147, 66.4962, 141., 275., true), base("Lulea", 22.122, 65.5438, 141., 17., true), base("Rovaniemi", 25.830, 66.5648, 35., 195., true),
    base("Kirkenes", 29.891, 69.7258, 64., 86., false), base("Luostari", 30.986, 69.4000, 62., 90., false), base("Kilpyavr", 32.414, 69.0944, 10., 89., false), base("Severomorsk", 33.418, 69.0317, 142., 82., false), base("Monchegorsk", 33.018, 67.9867, 24., 152., false), base("Olenegorsk", 33.463, 68.1517, 12., 214., false), base("Afrikanda", 32.787, 67.4533, 75., 165., false), base("Alakurtti", 30.345, 66.9730, 100., 172., false),
    base("Kemi", 24.582, 65.7800, 1., 19., false)];
static CITIES: [City; 32] = [
    city("Lakselv", 24.960, 70.050, 1.3), city("Skibotn", 20.270, 69.390, 0.9), city("Nordkjosbotn", 19.550, 69.220, 0.9), city("Finnsnes", 18.080, 69.205, 1.4), city("Alta", 23.270, 69.965, 2.0), city("Tromso", 18.955, 69.650, 3.0), city("Harstad", 16.540, 68.798, 2.2), city("Narvik", 17.425, 68.438, 2.2), city("Bodo", 14.420, 67.283, 2.6), city("Hammerfest", 23.690, 70.662, 1.4), city("Vardo", 31.105, 70.371, 0.9), city("Vadso", 29.750, 70.080, 1.2), city("Kirkenes", 30.045, 69.727, 1.4), city("Karasjok", 25.510, 69.470, 0.9), city("Kautokeino", 23.040, 69.010, 0.9),
    city("Setermoen", 18.350, 68.862, 1.0), city("Sortland", 15.410, 68.700, 1.1), city("Svolvaer", 14.560, 68.235, 1.0),
    city("Kiruna", 20.230, 67.855, 2.6), city("Gallivare", 20.660, 67.135, 2.0), city("Lulea", 22.150, 65.585, 3.2), city("Boden", 21.690, 65.825, 2.4), city("Rovaniemi", 25.720, 66.500, 2.8), city("Kemi", 24.500, 65.865, 2.4), city("Ivalo", 27.540, 68.655, 1.1), city("Sodankyla", 26.600, 67.415, 1.2),
    city("Murmansk", 33.085, 68.970, 6.5), city("Severomorsk", 33.420, 69.070, 2.6), city("Polyarny", 33.460, 69.200, 1.4), city("Monchegorsk", 32.930, 67.940, 2.8), city("Kandalaksha", 32.410, 67.155, 2.6), city("Apatity", 33.400, 67.567, 3.0)];
/// The ways the Soviet army comes: along the coast road through Finnmark, down the Finnish wedge to the head of the Lyngen fjord, and from the sea to the back of Bardufoss.
const FRONTS: [(&str, Vec2, usize); 3] = [("Lakselv", at(25.600, 69.560), 0), ("Skibotn", at(20.780, 69.070), 1), ("Finnsnes", at(17.250, 69.300), 3)];
const BRIDGES: [(&str, Vec2, f32); 5] = [("Tana bridge", at(28.200, 70.200), 60.), ("Neiden bridge", at(29.390, 69.695), 110.), ("Karasjok bridge", at(25.660, 69.5775), 170.), ("Kola bridge, Murmansk", at(33.060, 68.850), 85.), ("Pechenga bridge", at(31.170, 69.545), 80.)];
const DEPOTS: [(&str, Vec2); 7] = [("Kirkenes harbour stores", at(30.020, 69.700)), ("Pechenga fuel depot", at(31.080, 69.500)), ("Murmansk rail yard", at(33.060, 68.950)), ("Kandalaksha rail yard", at(32.380, 67.180)), ("Severomorsk missile store", at(33.500, 69.060)), ("Karasjok supply dump", at(25.560, 69.450)), ("Tana supply dump", at(28.120, 70.170))];
const SITES: [(&str, Vec2); 6] = [("SA-2 site, Kirkenes", at(29.96, 69.68)), ("SA-2 site, Pechenga", at(31.02, 69.46)), ("SA-2 site, Murmansk", at(32.90, 68.98)), ("SA-2 site, Severomorsk", at(33.62, 69.10)), ("SA-2 site, Olenegorsk", at(33.30, 68.18)), ("SA-2 site, Monchegorsk", at(32.86, 67.98))];
const LANES: [(&str, Vec2); 4] = [("Off Vardo", at(31.70, 70.50)), ("Off the North Cape", at(26.80, 71.30)), ("Off Soroya", at(21.60, 70.75)), ("Off Kildin", at(34.60, 69.60))];
const DOWNS: [(&str, Vec2); 5] = [("Finnmark plateau", at(24.30, 69.30)), ("Hills above Tana", at(27.30, 70.00)), ("Varanger peninsula", at(29.90, 70.35)), ("Hills west of Pechenga", at(30.50, 69.30)), ("Kautokeino valley", at(23.20, 69.12))];
const CELLS: [(&str, Vec2); 3] = [("B-52s over Kirkenes", at(29.89, 69.73)), ("B-52s over Pechenga", at(30.99, 69.40)), ("B-52s over Karasjok", at(25.56, 69.45))];
/// The carriers steam to and fro in the Vestfjord, with mountains between them and the bombers, or go out into the Norwegian Sea.
const SHIPS: [Vec2; 2] = [at(14.98, 69.374), at(14.95, 70.25)];
const TANKERS: [(&str, Vec2, f32); 2] = [("Texaco", at(16.60, 70.10), 40.), ("Shell", at(15.60, 68.05), 60.)];
pub const F14A: usize = 54; pub const F4: usize = 10;
pub const ARCTIC: World = World { id: "arctic75", name: "Arctic 1975", text: "January 1975. The Cold War has gone hot at the top of the world. Soviet divisions cross Finnmark, naval infantry has landed behind Bardufoss, and regiments of bombers look for the carriers. Hold North Norway with the US Navy, the USAF, Norway, Canada and Denmark, or fly for the Soviet Union and guard the submarines of the Kola. Sweden and Finland stand aside, for as long as they can.", year: 1975,
    crews: [&[F14A, F4, 55, 57, 58, 1, 18, 16, 13, 56], &[14, 66, 63, 62, 65, 64]], map: 4, cell: 1100., mid: vec2(364000., 71000.), edge: 552000., zero: (18.540, 69.056), scale: (39890., 111570.), homes: HOMES, bases: &BASES, cities: &CITIES, fronts: &FRONTS, harbour: at(17.15, 69.55), decks: &["CV-67 John F. Kennedy", "CV-66 America"], group: SHIPS, north: Vec2::ZERO,
    cruise: [(SHIPS[0], 50.), (SHIPS[1], 40.)], tankers: [TANKERS, TANKERS], bridges: &BRIDGES, depots: &DEPOTS, sites: &SITES, lanes: &LANES, downs: &DOWNS, cells: &CELLS,
    posts: [[at(24.20, 70.15), at(26.90, 69.75)], [at(19.90, 69.35), at(22.30, 69.10)], [at(17.70, 69.30), at(19.60, 70.45)]],
    words: Words { bars: ["Carrier group", "Marines on the way", "Marines are ashore", "Northern Fleet sealift", "Soviet fighters"], start: ["Day 2. Kirkenes has fallen. Soviet columns are on the road through Finnmark.", "Two carriers are off North Norway. Marines and Canadians are loading for Bardufoss."], gone: "The Soviet force at {} has been thrown back.", landed: "The Marines are in the line at {}.", supply_hit: "Transports of the Northern Fleet were hit.", fleet_hit: "A missile hit a ship of the carrier group.", cities: "The line is broken in two places. Bardufoss is given up, and North Norway with it.", fleet: "The carrier group is too badly hurt to stay. Norway stands alone.",
        won: "The last Soviet troops are back over the border. North Norway has held.", half: "The attack was stopped, but a town was lost.", road: "Road to {}", camp: "Missiles behind {}", depot: "Dump behind {}", sea: "Coast, off {}", port: "Malangen", group: "Carrier group", supply: "Northern Fleet transports", sides: ["Fly for the West", "Fly for the Soviet Union"], map: "North Norway, Lapland and the Kola peninsula" } };

/// Sweden and Finland as outlines, for the border that a pilot had better not cross.
const SWEDEN: [Vec2; 18] = [at(14.6, 63.5), at(14.50, 66.13), at(15.45, 66.35), at(15.60, 66.95), at(16.40, 67.05), at(16.10, 67.45), at(16.75, 67.92), at(17.28, 68.12), at(17.90, 67.97), at(18.15, 68.20), at(18.15, 68.52), at(19.95, 68.36), at(20.10, 69.04), at(20.60, 69.05), at(21.95, 68.55), at(23.65, 67.90), at(23.80, 66.80), at(24.15, 65.60)];
const FINLAND: [Vec2; 21] = [at(24.15, 65.60), at(23.80, 66.80), at(23.65, 67.90), at(21.95, 68.55), at(20.60, 69.05), at(21.05, 69.05), at(21.30, 69.30), at(22.35, 68.85), at(23.90, 68.83), at(24.95, 68.62), at(25.75, 69.00), at(25.95, 69.68), at(27.95, 70.08), at(29.10, 69.68), at(28.90, 69.05), at(28.45, 68.55), at(28.65, 68.20), at(30.00, 67.68), at(29.10, 66.95), at(30.10, 65.70), at(29.70, 63.5)];
pub fn inside(p: Vec2, v: &[Vec2]) -> bool { (0..v.len()).filter(|i| { let (a, b) = (v[*i], v[(i + 1) % v.len()]); (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1 }
/// East of the Soviet border, where the towns are built the Soviet way.
pub fn soviet(p: Vec2) -> bool { aside(p).is_none() && p.x > at(30.6, 69.5).x.min(at(28.8, 67.5).x + (p.y - at(28.8, 67.5).y).max(0.) * 0.33) }
/// Whose sky this is: 0 for Sweden, 1 for Finland.
pub fn neutral(p: Vec2) -> Option<usize> { aside(p).filter(|_| !here().modern()) }
/// In which of the two a place lies, whoever they stand with.
fn aside(p: Vec2) -> Option<usize> { [&SWEDEN[..], &FINLAND[..]].iter().position(|v| inside(p, v)) }
/// The neutral country a row of bases belongs to.
pub fn flag(base: usize) -> Option<usize> { match base { _ if !here().cold() || here().modern() => None, 5 | 6 => Some(0), 7 | 16 => Some(1), _ => None } }

/// Sweden and Finland in this war: which way each leans, from -1 against the West to 1 against the Soviet Union, and the side it has joined: 0 none, 1 the West, 2 the East.
#[derive(Clone, Copy, Default, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Aside { pub lean: [f32; 2], pub side: [u8; 2] }
const NAMES: [&str; 2] = ["Sweden", "Finland"];
impl crate::war::War {
    /// Nobody can start there now: a field that is closed to this side or not built yet, or a carrier that has sunk.
    pub fn shut_out(&self, start: usize) -> bool { if let Some(k) = crate::helo::pad(start) { return self.quiet() || self.fronts[k % 3].pla <= 0. || self.fronts[k % 3].line >= 1. } if let Some(b) = crate::sim::field(start) { here().bases.iter().position(|q| q.at == b.at).is_some_and(|b| self.barred(b)) } else { (0..self.carriers.len()).any(|k| crate::sim::start_on(k) == start && self.carriers[k] <= 0.) } }
    /// Whether an airfield belongs to a country that keeps out of the war, or fights on the other side.
    pub fn barred(&self, base: usize) -> bool { here().falk() && crate::falk::unbuilt(self, base) || here().japan() && crate::japan::unbuilt(self, base) || flag(base).is_some_and(|c| self.aside.side[c] != if here().bases[base].ours { 1 } else { 2 }) }
    /// The two countries through `q` of a four-hour watch: a Soviet army on their border drives them to the West, and one that wins has Finland on its side.
    pub fn court(&mut self, q: f32) {
        if !here().cold() || here().modern() { return } let far = self.fronts.iter().map(|f| f.line).sum::<f32>() / self.fronts.len() as f32;
        self.aside.lean[0] += q * (0.006 + 0.05 * (far - 0.35).max(0.)); self.aside.lean[1] += q * if far > 0.4 { -0.06 * (far - 0.3) } else if far < 0.15 { 0.02 } else { 0. };
        for c in 0..2 { let lean = &mut self.aside.lean[c]; *lean = lean.clamp(-1., 1.); let side = if self.aside.side[c] != 0 { continue } else if *lean >= 1. { 1 } else if *lean <= -1. && c == 1 { 2 } else { continue }; self.aside.side[c] = side;
            if side == 1 { self.fighters = (self.fighters - 8.).max(0.); for f in &mut self.fronts { if f.pla > 0. { f.roc += 8. } } } else { for f in &mut self.fronts { if f.pla > 0. { f.pla += 8. } } }
            self.tell(format!("{} has entered the war on the side of the {}. Its airfields are open.", NAMES[c], if side == 1 { "West" } else { "Soviet Union" })) }
    }
    /// Aircraft of one side were over a neutral country, for so many seconds.
    pub fn trespass(&mut self, c: usize, red: bool, secs: f32) { if here().modern() || self.aside.side[c] != 0 || secs <= 0. { return } let was = self.aside.lean[c]; let k = if red { secs } else { -secs } / 900.; self.aside.lean[c] = (was + k).clamp(-1., 1.); if (was * 5.).floor() != (self.aside.lean[c] * 5.).floor() { self.tell(format!("{} protests: {} aircraft were over its land.", NAMES[c], if red { "Soviet" } else { "Western" })) } }
}
impl crate::sim::Fight {
    /// Whoever flies over a neutral country is told to leave, and it is remembered. Whoever lands there has fought his last flight.
    pub(crate) fn stray(&mut self, dt: f32) {
        for i in 0..self.jets.len() {
            if !self.human(i) || self.jets[i].dead { continue } let (p, red, ground, slow) = { let j = &self.jets[i]; (j.pos.truncate(), j.enemy, j.ground, j.speed() < 3.) }; let Some(c) = neutral(p) else { continue };
            if i == 0 && self.t < 1. && ground { self.aside[c] = 1 + red as u8 } if self.aside[c] != 0 { continue }
            self.strayed[c][red as usize] += dt; if i > 0 { continue }
            let (was, now) = (self.astray, self.astray + dt); self.astray = now; let who = ["Swedish air defence", "Finnish air defence"][c]; if was == 0. { self.say(&format!("{who}: unknown aircraft, you are over {}. Turn back at once.", NAMES[c])) } else if (was / 60.).floor() != (now / 60.).floor() { self.say(&format!("{who}: this is a warning. You have violated our border. Leave now.")); if (now / 60.) as u32 % 3 == 2 { self.guard(c, p, red) } }
            if ground && slow && self.mission == crate::sim::Mission::War && self.over.is_none() { self.over = Some((false, format!("You are interned in {} until the war is over.", NAMES[c]))) }
        }
        if !self.jets[0].dead && neutral(self.jets[0].pos.truncate()).is_none() { self.astray = 0. }
    }
    /// Two interceptors of a neutral country come for a trespasser who stays. shortcut: there are two sides in the air, so until they leave they fight like the other one.
    fn guard(&mut self, c: usize, p: Vec2, red: bool) {
        let from = [at(20.147, 66.4962), at(25.830, 66.5648)][c]; let d = (p - from).normalize_or(Vec2::Y); let q = p - d * p.distance(from).min(35000.); let kind = [59, 61][c];
        for i in 0..2 { let o = q + d.perp() * 900. * i as f32; let z = self.land.top(o.x, o.y) + 3000.; let mut j = crate::sim::Jet::new(o.extend(z), d.x.atan2(d.y), 240., !red); (j.kind, j.stores, j.rounds, j.foe) = (kind, crate::sim::fighter(kind), crate::sim::AIR[kind].rounds, Some(0)); self.jets.push(j) }
        self.say(&format!("{}: our fighters are up. You were warned.", ["Swedish air defence", "Finnish air defence"][c]))
    }
    /// Tell the war who was where he should not be, and hear who has joined.
    pub(crate) fn borders(&mut self, w: &mut crate::war::War) { for c in 0..2 { for red in [false, true] { let s = std::mem::take(&mut self.strayed[c][red as usize]); w.trespass(c, red, s) } } self.aside = w.aside.side }
}

/// Which computer pilots come up, by side and by whether they carry bombs.
pub fn crew(red: bool, bombs: bool) -> &'static [usize] { match (red, bombs) { _ if here().modern() => crate::today::crew(red, bombs), (false, false) => &[F4, 55, F14A, 57, 58, 1], (false, _) => &[16, 13, F4, 56, 18], (true, false) => &[66, 14, 14, 63, 62], _ => &[65, 65, 64] } }
pub fn raid(red: bool, ships: bool) -> usize { match (red, ships) { _ if here().modern() => crate::today::raid(red), (true, _) => 13, _ => 14 } }
/// The sky where the other side waits, for each front.
pub fn over(k: usize) -> &'static str { ["Karasjok", "Kautokeino", "Tromso"][k] }
pub const CALLS: [[&str; 10]; 2] = [["Showtime", "Polar", "Viking", "Moose", "Gunfighter", "Hammer", "Sundance", "Trond", "Lynx", "Falcon"], ["Berkut", "Sokol", "Yastreb", "Kobalt", "Granit", "Sever", "Almaz", "Baikal", "Taifun", "Rubin"]];
/// What other people say on the radio.
pub fn chatter(red: bool, a: f32, b: f32, news: Option<String>) -> String {
    if here().modern() { return crate::today::chatter(red, a, b, news) }
    let pick = |v: f32, n: usize| (v * n as f32) as usize % n; let place = FRONTS[pick(b, 3)].0; let n = 2 + pick(b * 7. % 1., 5); let who = CALLS[red as usize][pick(b * 13. % 1., 10)];
    if red { return match pick(a, 8) { 0 => format!("Control: {n} contacts from the west, low over the plateau."), 1 => format!("{who}: fuel for ten minutes, going home."), 2 => format!("{who}: locked on. Launch is clear."), 3 => "Control: the regiment is on its way to the carriers. Keep the sky open.".into(), 4 => format!("Ground, {place}: they are bombing the road. Where are our fighters?"), 5 => format!("{who}: a Phantom, he is going down!"), 6 => "Control: stay on our side of the Finnish border.".into(), _ => news.map_or_else(|| format!("{who}: wheels up."), |s| format!("Command to all: {s}")) } }
    match pick(a, 13) { 0 => format!("{who}: off target, {place}. Two trucks burning in the snow."), 1 => format!("{who}: bingo fuel, feet wet."), 2 => format!("Hawkeye: {} Badgers north of the Cape, turning south-west.", n * 3), 3 => format!("{who}: snow shower over the field. Holding."), 4 => format!("Reitan: {n} fast movers off Vardo, going west."), 5 => format!("{who}: missile in the air, breaking left!"), 6 => format!("{who}: on the tanker, {n} thousand to go."), 7 => "Orion: surface contacts off the North Cape, course west.".into(), 8 => format!("{who}: splash one!"), 9 => format!("Ground, {place}: good hits. They are off the road."), 10 => "Saver: holding in the fjord. Call if you need us.".into(), 11 => "Reitan to all: Swedish fighters on their border. Do not go near.".into(), _ => news.map_or_else(|| format!("{who}: feet dry."), |s| format!("Strike to all: {s}")) }
}
pub fn duty(d: Duty, red: bool) -> &'static str { match (d, red) {
    (Duty::Support, true) => "Tanks and guns hold the pass in front of our troops. Destroy them, stay low, and go home fast.", (Duty::Column, true) => "Fresh troops are driving to the front from the town. There is only one road. Stop them on it.", (Duty::Strike, true) => "Destroy the hangars and fuel. Hawk batteries guard the place.", (Duty::Sead, true) => "Knock out the Hawk batteries behind the front. Below 150 feet they do not see you.",
    (Duty::Ships, true) => "Transports are bringing the Marines into the fjord. Come over the mountains and drop down on them.", (Duty::Sweep, true) => "Western fighters circle over the coast, ahead of a strike. Drive them off.", (Duty::Defend, true) => "A strike is coming for the Kola. Shoot down the bombers before they reach the target.", (Duty::Fleet, true) => "Attack aircraft are looking for our transports. Stop them.",
    (Duty::Support, _) => "Troops in contact. Destroy the guns, trucks and tanks in front of our line before it gives way.", (Duty::Column, _) => "Trucks are coming down the only road. Stop them before they reach the front. Flak rides with them.", (Duty::Strike, _) => "Destroy the buildings and the fuel. Guns all round, and a missile site that cannot see you below 1,500 feet.",
    (Duty::Sead, _) => "Kill the missile launchers. Use the hills, pop up, and do not fly straight near the guns.", (Duty::Ships, _) => "Transports of the Northern Fleet are on their way round the North Cape, with a destroyer. Sink them.", (Duty::Sweep, _) => "Enemy fighters are up. Find them and shoot them down.", (Duty::Defend, _) => "Fighters are climbing towards the B-52s. Stop them before they are close enough to shoot.",
    (Duty::Fleet, _) => "Bombers with missiles are coming for the carriers. Meet them far out, before they can launch.", (Duty::Bridge, _) => "Drop the bridge with several hits near the middle. There is no other road. Guns, a missile site and fighters guard it.", (Duty::Rescue, _) => "A pilot is down in the snow and trucks are coming. Clear them and the guns, then cover the helicopter. It is cold: do not be long.", (Duty::Lift | Duty::Supply | Duty::Medevac | Duty::Roam | Duty::Scud | Duty::Search | Duty::Subs, _) => "" } }
/// What six trucks on the coast road are on their way to.
pub const CAMP: Vec2 = at(25.40, 69.60);
const fn brief(mission: Mission, name: &'static str, start: usize, load: usize, text: &'static str) -> Brief { Brief { mission, name, start, load, text } }
const SHIP: usize = HOMES; const RED: usize = HOMES + 2;
/// The single missions in the north, for each side.
pub const BRIEFS: [&[Brief]; 2] = [&[
    brief(Mission::Boat, "Carrier landing", SHIP, 0, "Ride the catapult, fly once around the ship and catch a wire. Hook down, wheels down, 3.5 degrees, full power as you touch in case you miss. The mountains of Lofoten are close: mind them in cloud."),
    brief(Mission::Tanker, "Fill up", SHIP, 0, "You are low on fuel, four miles behind a tanker. Put the probe out, ease into the basket and hold still until the tanks are full."),
    brief(Mission::Duel, "Dogfight", 0, 1, "One Soviet fighter, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Meet the regiment", SHIP + 1, 1, "Four bombers with long-range missiles are coming round the North Cape for the carriers. Shoot them all down, then bring the jet home."),
    brief(Mission::Convoy, "The only road", 4, 3, "Six trucks are on the road from Karasjok, with a gun among them. Stop them all before they reach the front, about twelve minutes from now, then land."),
    brief(Mission::Fleet, "Round the North Cape", 0, 3, "Three transports of the Northern Fleet and a destroyer are off Soroya, on their way to the landing at Malangen. Sink the transports."),
    brief(Mission::Strike, "Tana bridge", 4, 2, "Everything that drives to the front in Finnmark comes over this bridge. Bring it down with several bombs close to the middle. Eight guns and two SA-2 launchers guard it, and fighters are near. Below 1,500 feet the missiles cannot reach you."),
    brief(Mission::Front, "Hold Lakselv", 4, 3, "The line south of Lakselv is under attack. Destroy the guns, trucks and tanks in front of it before it gives way, then come home. The battle goes on along the whole front."),
    brief(Mission::Sead, "Missile hunt", 4, 3, "Kill the SA-2 launchers near Kirkenes. Below 1,500 feet they do not see you, but the guns do. Come in low, pop up, and do not fly straight."),
    brief(Mission::Escort, "B-52 escort", 4, 1, "B-52s from over the sea are on their way to Kirkenes, and fighters are climbing towards them. Shoot them down before they are close enough to fire."),
    brief(Mission::Rescue, "Pilot rescue", 4, 3, "A pilot is down in the hills above Tana and trucks are coming for them. Clear the trucks and the guns, then cover the helicopter until the pilot is aboard."),
    brief(Mission::Free, "Free flight", 0, 0, "From Bodo to the White Sea, for as long as you like. Every Soviet field has guns and a missile site, fighters patrol over the Kola, and ships are off the coast. Stop at any home base or carrier for fuel and weapons.")], &[
    brief(Mission::Duel, "Dogfight", RED, 1, "One Western fighter, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Guard the Kola", RED + 2, 1, "Four bombers are coming in from the sea towards Severomorsk. Shoot them all down, then bring the jet home."),
    brief(Mission::Fleet, "Marines in the fjord", RED, 2, "Two transports and two destroyers lie in Malangen, behind Bardufoss. Sink the transports. The destroyers can reach you six miles out, so come over the mountains and stay low."),
    brief(Mission::Strike, "Banak airfield", RED, 2, "Bomb the airfield at Banak, at the end of the Porsanger fjord: two hangars and three fuel tanks. Two Hawk batteries guard it and a Phantom is close by."),
    brief(Mission::Front, "Take Lakselv", RED, 2, "Tanks and guns hold the line south of Lakselv. Destroy them, stay low, and go home fast."),
    brief(Mission::Escort, "Save the airfield", RED + 2, 1, "A strike is coming in from the west towards Kilpyavr. Shoot down the bombers before they reach the field."),
    brief(Mission::Free, "Free flight", RED, 0, "From Bodo to the White Sea, for as long as you like. Every Norwegian field has a Hawk battery, Phantoms patrol the coast and ships are in the fjords. Stop at any home base for fuel and weapons.")]];
/// The single missions that are one task of the campaign, with the war going on round them, and where they are.
pub fn job(m: Mission, red: bool) -> Option<(Duty, Vec2)> { Some(match (m, red) { (Mission::Front, _) => (Duty::Support, FRONTS[0].1), (Mission::Sead, _) => (Duty::Sead, SITES[0].1), (Mission::Escort, true) => (Duty::Defend, BASES[10].at), (Mission::Escort, _) => (Duty::Defend, CELLS[0].1), (Mission::Rescue, _) => (Duty::Rescue, DOWNS[1].1), _ => return None }) }
/// Who and what is there in a single mission, and what the radio says.
pub fn lay(m: Mission, red: bool, land: &'static Land) -> (Vec<Jet>, Vec<Target>, &'static str) {
    let on = |p: Vec2, k, must| Target::new(land, p.x, p.y, k, must); let dry = crate::war::dry; let enemy = !red; let jet = |p: Vec2, z: f32, n: usize| { let v = crew(enemy, false); let k = v[n % v.len()]; let mut j = Jet::new(p.extend(z), n as f32 * 3.14, 210., enemy); (j.kind, j.stores, j.rounds) = (k, fighter(k), 150.); j };
    let boat = |p: Vec2, k, must, heading: f32| { let q = crate::war::wet(p); let mut t = on(q, k, must); (t.pos.z, t.drive, t.heading) = (0., 6., heading); t }; let ring = |p: Vec2, n: usize, r: f32| (0..n).map(move |i| on(dry(p + Vec2::from_angle(i as f32 * 6.283 / n as f32 + 0.5) * (r + (i % 3) as f32 * 160.)), Kind::Flak, false));
    let field = |b: &Base, gun: Kind, shed: Kind, fuel: Kind, must: bool| [(250., 330., shed, must), (250., -330., shed, must), (380., 80., fuel, must), (380., 120., fuel, must), (380., 160., fuel, must), (-500., -900., gun, false), (620., 1300., gun, false)].map(|(x, y, k, must)| on(b.world(x, y).truncate(), k, must));
    let bombers = |p: Vec2, d: Vec2| (0..4).map(|i| { let mut j = jet(p + d * i as f32, 6800., 0); (j.kind, j.raid) = (raid(enemy, true), true); j }).collect::<Vec<_>>();
    match (m, red) {
        (Mission::Intercept, false) => (bombers(at(19.80, 71.10), vec2(1500., 1100.)), vec![], "Hawkeye: four bombers west of the North Cape, coming to the carriers. Cleared to fire."),
        (Mission::Intercept, _) => (bombers(at(32.60, 70.20), vec2(-900., 1100.)), vec![], "Control: four bombers from the sea, coming to Severomorsk. Cleared to fire."),
        (Mission::Convoy, _) => { let from = at(25.56, 69.47); let d = (CAMP - from).normalize(); (vec![], (0..6).map(|i| { let mut t = on(from - d * i as f32 * 75., if i == 2 { Kind::Flak } else { Kind::Truck }, true); (t.drive, t.heading) = (from.distance(CAMP) / 740., d.x.atan2(d.y).to_degrees()); t }).chain(ring(from, 2, 900.)).collect(), "Reitan: trucks on the road from Karasjok, going to the front. Get going.") }
        (Mission::Fleet, false) => { let p = LANES[2].1; (vec![jet(p + vec2(9000., 9000.), 5200., 0)], [(0., 0., Kind::Landing, true), (1700., 900., Kind::Landing, true), (3300., 200., Kind::Landing, true), (-1500., 2600., Kind::Destroyer, false)].map(|(x, y, k, must)| boat(p + vec2(x, y), k, must, 235.)).into(), "Orion: three transports and a destroyer off Soroya, course south-west.") }
        (Mission::Fleet, _) => { let p = here().harbour; (vec![], [(0., 0., Kind::Amphib, true), (900., 1600., Kind::Amphib, true), (-1800., 3600., Kind::Escort, false), (-3600., 1800., Kind::Escort, false)].map(|(x, y, k, must)| boat(p + vec2(x, y), k, must, 130.)).into(), "Control: ships in Malangen, behind Bardufoss. Use the mountains.") }
        (Mission::Strike, false) => { let (_, p, heading) = BRIDGES[0]; let mut v = vec![on(p, Kind::Bridge, true)]; v[0].heading = heading; v.extend(ring(p, 8, 450.)); v.extend([p + vec2(-3500., -2500.), p + vec2(3000., 2500.)].map(|q| on(dry(q), Kind::Launcher, false))); ((0..2).map(|i| jet(p + vec2(14000., 9000. + i as f32 * 900.), 3600., i)).collect(), v, "Reitan: the bridge is yours. Guns all round it, and two missile sites.") }
        (Mission::Strike, _) => { let b = &BASES[4]; (vec![jet(b.at + vec2(-9000., 9000.), 3600., 0)], field(b, Kind::Hawk, Kind::Hangar, Kind::Depot, true).into(), "Control: Banak is a hundred and ten miles west. Watch for missiles.") }
        _ => { let (gun, shed, fuel) = if red { (Kind::Hawk, Kind::Hangar, Kind::Depot) } else { (Kind::Launcher, Kind::Shed, Kind::Fuel) }; let foes = || BASES.iter().enumerate().filter(|(k, b)| *k < here().bases.len() && b.ours == red && flag(*k).is_none()).map(|q| q.1); let mut v: Vec<Target> = foes().flat_map(|b| [on(b.world(-500., -900.).truncate(), gun, false), on(b.world(250., 330.).truncate(), shed, false), on(b.world(380., 120.).truncate(), fuel, false)]).collect(); let mut up = vec![];
            if red { for i in 0..3 { v.push(boat(here().harbour + vec2(i as f32 * -1500., i as f32 * 1500.), if i == 1 { Kind::Escort } else { Kind::Amphib }, false, 130.)) } for (k, p) in here().posts.iter().enumerate() { for i in 0..2 { up.push(jet(p[0] + vec2(0., i as f32 * 900.), 5000. + k as f32 * 300., i)) } } }
            else { for b in foes() { v.extend(ring(b.at, 3, 1300.)) } for (_, p, h) in &BRIDGES { let mut t = on(*p, Kind::Bridge, false); t.heading = *h; v.push(t); v.extend(ring(*p, 4, 450.)) } for (n, (_, p)) in LANES.iter().enumerate() { for i in 0..3 { v.push(boat(*p + vec2(i as f32 * 1500., i as f32 * 700.), if i == 1 && n % 2 == 0 { Kind::Destroyer } else { Kind::Landing }, false, 260.)) } } for b in [0, 2, 4] { for i in 0..2 { up.push(jet(BASES[HOMES + b].at + vec2(-9000. + i as f32 * 1500., 7000.), 5200., i)) } } }
            (up, v, if here().modern() { "Control: the sky is yours. Expect fighters over the Kola and the coast." } else if red { "Control: the sky is yours. Expect Phantoms over the coast, and do not cross the Finnish border." } else { "Reitan: the sky is yours. Expect fighters over the Kola, and do not cross the Swedish border." }) }
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::{country, go}, sim::{Ctl, Fight, LOADS}, war::War};
    #[test] fn fields_and_ships_lie_where_they_should() {
        go("arctic75"); let l = country(); let mut bad = vec![];
        for b in &BASES { for y in [-1200., -600., 0., 600., 1200.] { let p = b.world(0., y); let h = l.height(p.x, p.y); if l.sea(p.x, p.y) || (h - b.z).abs() > 2. { bad.push(format!("{} at {y}: {h}, not {}", b.name, b.z)) } } }
        for p in SHIPS.iter().chain(LANES.iter().map(|q| &q.1)) { if !l.sea(p.x, p.y) { bad.push(format!("dry {p}")) } } for (n, p) in DEPOTS.iter().chain(&SITES).chain(&DOWNS) { if l.sea(p.x, p.y) { bad.push(format!("{n} is wet")) } }
        for (b, c) in [(5, 0), (6, 0), (7, 1), (16, 1)] { if neutral(BASES[b].at) != Some(c) { bad.push(format!("{} is not in {}", BASES[b].name, NAMES[c])) } } for b in [0, 1, 2, 3, 4, 8, 9, 10, 11, 12, 13, 14, 15] { if neutral(BASES[b].at).is_some() { bad.push(format!("{} is neutral", BASES[b].name)) } }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test] fn missiles_leave_the_bombers_far_out_and_can_be_shot_down() {
        go("arctic75"); let w = War::new(3, 1); let t = w.own(Duty::Fleet, w.line(1), false); let flying = |f: &Fight| (1..f.jets.len()).filter(|i| f.jets[*i].big == Some(crate::haul::KH22) && !f.jets[*i].dead).collect::<Vec<_>>();
        for shoot in [true, false] { let mut f = Fight::war(&w, &t, None, HOMES, LOADS[1].1, 5); let (mut seen, mut near) = (0, f32::MAX); while !f.done && f.t < 1200. { f.step(Ctl::default(), 0.1); let v = flying(&f); seen = seen.max(v.len()); for i in v { near = near.min(f.jets[i].pos.truncate().distance(f.jets[i].post.truncate())); assert!(f.jets[i].pos.z > 0.); if shoot { f.lose(i, "", 0) } } }
            println!("{shoot}: {seen} missiles, nearest {near}, share {}, leaked {}, {} s", f.share(0), f.orders[0].leaked, f.t); assert!(seen > 0 && f.done && (f.orders[0].leaked == 0) == shoot && (near > 50000.) == shoot) }
    }
    #[test] fn neutrals_warn_remember_and_join() {
        go("arctic75"); let mut w = War::new(5, 1); assert!(w.barred(5) && w.barred(16) && !w.barred(0) && w.short(5, &LOADS[0].1).is_some()); let had = w.fronts[0].roc;
        let mut f = Fight::plan(crate::sim::Mission::Free, false, 9, 0, LOADS[0].1, 1); f.jets.truncate(1); f.jets[0] = crate::sim::Jet::new(at(20., 67.5).extend(6000.), 0., 220., false); f.radio.clear(); for _ in 0..70 * 30 { f.step(Ctl { power: 0.7, ..Default::default() }, 1. / 30.) }
        assert!(f.radio.iter().any(|r| r.1.contains("Swedish air defence")), "{:?}", f.radio); f.muster(&mut w); assert!(w.aside.lean[0] < -0.05 && w.aside.lean[1] == 0., "{:?}", w.aside);
        w.trespass(0, true, 3000.); w.trespass(1, false, 3000.); w.court(0.1); assert_eq!(w.aside.side, [1, 2]); assert!(!w.barred(5) && !w.barred(16) && w.barred(7) && w.fronts[0].roc > had && w.sound());
        let s = serde_json::to_string(&w).unwrap(); assert_eq!(serde_json::from_str::<War>(&s).unwrap().aside, w.aside);
    }
}

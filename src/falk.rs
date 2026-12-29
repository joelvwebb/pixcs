//! The South Atlantic at true size, from Rio Gallegos to the carriers east of the islands: May and June 1982. The rules are those of war.rs with the two ships of midway.rs, what is said and flown is here. art/world.py reads the tables: run `python world.py falklands` after changing them.
use crate::{land::{Base, City, Land, Words, World}, sim::{fighter, Brief, Jet, Kind, Mission, Target}, war::{Duty, War}};
use macroquad::prelude::{vec2, Vec2};
pub const fn at(lon: f32, lat: f32) -> Vec2 { vec2((lon + 59.000) * 69100., (lat + 51.600) * 111270.) }
const fn base(name: &'static str, lon: f32, lat: f32, heading: f32, z: f32, ours: bool) -> Base { Base { name, at: at(lon, lat), heading, z, ours } }
const fn city(name: &'static str, lon: f32, lat: f32, size: f32) -> City { City { name, at: at(lon, lat), size } }
/// The strip of steel mats at Port San Carlos, then the fields that Argentina holds on the islands, and its own. shortcut: the strip is as long as every other of this game, the real one had 260 metres.
static BASES: [Base; 9] = [base("San Carlos", -58.940, -51.478, 90., 18., true),
    base("Stanley", -57.777, -51.686, 90., 20., false), base("Goose Green", -58.975, -51.825, 90., 15., false), base("Pebble Island", -59.590, -51.312, 97., 12., false),
    base("Rio Gallegos", -69.310, -51.610, 70., 19., false), base("Rio Grande", -67.750, -53.780, 80., 20., false), base("San Julian", -67.800, -49.310, 70., 58., false), base("Santa Cruz", -68.579, -50.017, 90., 111., false), base("Puerto Deseado", -65.900, -47.730, 90., 82., false)];
static CITIES: [City; 17] = [city("San Carlos Settlement", -59.010, -51.572, 0.5), city("Teal Inlet", -58.415, -51.572, 0.4), city("Fitzroy", -58.235, -51.795, 0.5),
    city("Port Stanley", -57.865, -51.697, 1.3), city("Goose Green Settlement", -58.955, -51.785, 0.9), city("Port San Carlos", -58.985, -51.503, 0.4), city("Port Howard", -59.515, -51.622, 0.5), city("Fox Bay", -60.060, -51.945, 0.5), city("Pebble Settlement", -59.610, -51.318, 0.4), city("North Arm", -59.370, -52.115, 0.4), city("Hill Cove", -60.150, -51.500, 0.3),
    city("Rio Gallegos City", -69.225, -51.625, 3.2), city("Rio Grande City", -67.705, -53.795, 2.6), city("Puerto San Julian", -67.735, -49.305, 1.4), city("Puerto Santa Cruz", -68.525, -50.020, 1.1), city("Deseado", -65.910, -47.752, 1.4), city("Ushuaia", -68.300, -54.805, 1.8)];
/// Where the Argentine troops stand, and the settlement behind our line.
const FRONTS: [(&str, Vec2, usize); 3] = [("Goose Green", at(-58.965, -51.770), 0), ("Mount Kent", at(-58.100, -51.675), 1), ("Mount Harriet", at(-57.960, -51.715), 2)];
const DEPOTS: [(&str, Vec2); 5] = [("Fuel at Stanley racecourse", at(-57.890, -51.700)), ("Moody Brook barracks", at(-57.925, -51.688)), ("Port Howard dump", at(-59.530, -51.630)), ("Fox Bay dump", at(-60.075, -51.935)), ("Mount Low radar", at(-57.850, -51.630))];
const SITES: [(&str, Vec2); 4] = [("Roland at Stanley", at(-57.800, -51.694)), ("Guns on Sapper Hill", at(-57.885, -51.711)), ("Guns at Goose Green", at(-58.945, -51.812)), ("Guns on Wireless Ridge", at(-57.925, -51.672))];
const LANES: [(&str, Vec2); 4] = [("Falkland Sound", at(-59.330, -51.700)), ("Off Port King", at(-59.200, -51.900)), ("Off Fox Bay", at(-59.960, -52.000)), ("Off Stanley", at(-57.560, -51.660))];
const DOWNS: [(&str, Vec2); 3] = [("Falkland Sound", at(-59.260, -51.620)), ("Choiseul Sound", at(-58.500, -51.945)), ("the sea north of Pebble Island", at(-59.500, -51.190))];
/// What the bombers from the mainland come for.
const CELLS: [(&str, Vec2); 3] = [("San Carlos Water", WATER), ("Falkland Sound", at(-59.170, -51.500)), ("Bluff Cove", at(-58.170, -51.805))];
const WATER: Vec2 = at(-59.050, -51.530); const GROUP: [Vec2; 2] = [at(-56.600, -51.100), at(-56.700, -50.550)];
pub const FALKLANDS: World = World { id: "falklands82", name: "Falklands 1982", text: "21 May 1982. Three thousand men have gone ashore in San Carlos Water, eight thousand miles from home, and every air base of southern Argentina is awake. Fly the Sea Harrier and the Harrier from the Hermes and the Invincible: twenty jets against a whole air force. Or fly the Skyhawk, the Dagger and the Super Etendard: four hundred miles of sea, one pass between the masts, and just enough fuel to get home.",
    crews: [&[SHAR, GR3], &[A4B, A4C, DAGGER, MIRAGE, ETENDARD, PUCARA]], map: 10, year: 1982, cell: 500., mid: vec2(-256000., 0.), edge: 505000., zero: (-59.000, -51.600), scale: (69100., 111270.), homes: 1, bases: &BASES, cities: &CITIES, fronts: &FRONTS, harbour: WATER, decks: &["R12 Hermes", "R05 Invincible"], group: GROUP, north: Vec2::ZERO, cruise: [(GROUP[0], 290.), (GROUP[1], 290.)],
    tankers: [[("Chancha", at(-61.900, -50.700), 280.), ("Hercules", at(-62.300, -52.300), 280.)]; 2], bridges: &[], depots: &DEPOTS, sites: &SITES, lanes: &LANES, downs: &DOWNS, cells: &CELLS, posts: [[at(-59.300, -51.350), at(-59.900, -51.550)], [at(-58.300, -51.300), at(-58.900, -51.850)], [at(-57.400, -51.500), at(-58.300, -51.950)]],
    words: Words { bars: ["The task force", "5 Brigade at sea", "5 Brigade attacks", "Supply for the garrison", "Argentine jets"], start: ["21 May, before dawn. The first boats are ashore at San Carlos. Nobody fired.", "The Hermes and the Invincible lie east of the islands, as far from the Exocets as they can."], gone: "The Argentine troops at {} have given up.", landed: "5 Brigade has come up from Fitzroy and attacks at {}.", supply_hit: "A supply ship for the garrison was set on fire.", fleet_hit: "An Exocet came close to the carriers and hit a ship of the screen.", cities: "The landing has been thrown back into the sea.", fleet: "The task force has lost too many ships. It turns north, for home.",
        won: "White flags over Stanley. The war is over.", half: "The guns are silent, but the price was terrible.", road: "Track to {}", camp: "Guns behind {}", depot: "Dump behind {}", sea: "Sea off {}", port: "San Carlos Water", group: "The carriers", supply: "Argentine supply ships", sides: ["Fly for Britain", "Fly for Argentina"], map: "The Falklands and southern Argentina" } };
pub const SHAR: usize = 94; pub const GR3: usize = 139; pub const A4C: usize = 98; pub const A4B: usize = 144; pub const DAGGER: usize = 141; pub const MIRAGE: usize = 142; pub const ETENDARD: usize = 140; pub const PUCARA: usize = 143;
/// The pictures behind the menu.
pub fn show() -> [(usize, f32, f32, Vec2, &'static str); 4] { [(SHAR, 640., 0.6, at(-59.10, -51.42), "Sea Harriers over San Carlos Water"), (A4B, 700., -0.8, at(-59.35, -51.62), "Skyhawks in Falkland Sound"), (DAGGER, 1075., 1.2, at(-59.60, -51.40), "Daggers over Pebble Island"), (PUCARA, 1060., 2.4, at(-58.80, -51.85), "Pucaras near Goose Green")] }
/// What an aircraft of this war could do, where the text for every war says something else.
pub fn note(make: usize) -> Option<&'static str> { match make { SHAR => Some("Small, slow and hard to beat: a radar for the sea, two of the newest Sidewinders and two cannons. The nozzles let it stop in the air and land on a wet deck in fog. Fuel for ninety minutes, and it lives on two ships."), A4C => Some("Short, light and older than its pilot. No radar and no missiles, three bombs and two tanks. Fill up behind the Hercules, then go down to the waves and stay there."), _ => None } }
/// Which computer pilots come up, by side and by whether they carry bombs.
pub fn crew(red: bool, bombs: bool) -> &'static [usize] { match (red, bombs) { (false, false) => &[SHAR], (false, _) => &[GR3, GR3, SHAR], (true, false) => &[MIRAGE, DAGGER, MIRAGE], _ => &[A4B, A4C, DAGGER, PUCARA] } }
/// Who flies straight for a target.
pub fn raid(red: bool, ships: bool) -> usize { match (red, ships) { (true, _) => GR3, (_, true) => ETENDARD, _ => A4B } }
pub fn mover(k: usize) -> bool { k == GR3 }
/// The sky where the other side waits, for each front.
pub fn over(k: usize) -> &'static str { ["Falkland Sound", "Goose Green", "Choiseul Sound"][k] }
/// Where the aircraft of Argentina begin: only the Pucara on the grass and the short runways of the islands, and everything else on the mainland.
pub fn homes(make: usize) -> std::ops::Range<usize> { if make == PUCARA { 3..GALLEGOS } else { GALLEGOS..crate::sim::liaoning() } }
/// The strip at San Carlos is ready on the fifth day after the landing.
pub fn unbuilt(w: &War, base: usize) -> bool { base == 0 && w.hour < 96 }
pub const CALLS: [[&str; 10]; 2] = [["Red", "Silver", "Black", "Trident", "Gold", "Vixen", "Blue", "Brilliant", "Fearless", "Junglie"], ["Nene", "Trueno", "Leo", "Cueca", "Oro", "Zeus", "Dardo", "Tigre", "Laucha", "Raton"]];
pub fn chatter(red: bool, a: f32, b: f32, news: Option<String>) -> String {
    let pick = |v: f32, n: usize| (v * n as f32) as usize % n; let place = FRONTS[pick(b, 3)].0; let n = 2 + pick(b * 7. % 1., 4); let who = CALLS[red as usize][pick(b * 13. % 1., 10)];
    if red { return match pick(a, 9) { 0 => format!("Stanley radar: {n} contacts, slow, circling west of the Sound. Harriers."), 1 => format!("{who}: on the water, two minutes out."), 2 => format!("{who}: a frigate in front of me, she is firing!"), 3 => format!("{who}: fuel is low. Where is the Hercules?"), 4 => format!("{who}: bomb went straight through her and did not explode."), 5 => format!("Ground, {place}: their guns do not stop. We need the Pucaras."), 6 => "Hercules: basket is out. Come to me, boys, slowly.".into(), 7 => format!("{who}: salt on the glass, I see nothing."), _ => news.map_or_else(|| format!("{who}: wheels up."), |s| format!("Command to all: {s}")) } }
    match pick(a, 11) { 0 => format!("Brilliant: raid of {n}, bearing two six zero, very low, thirty miles."), 1 => format!("{who}: on station over Pebble Island."), 2 => format!("{who}: tally {n} Daggers in the Sound!"), 3 => "All ships: air raid warning red. Air raid warning red.".into(), 4 => format!("{who}: he has jettisoned his bombs. He is running for home."), 5 => format!("{who}: ten minutes of fuel, going home to Mother."), 6 => format!("Ground, {place}: cluster bombs right on the trenches. Thank you."), 7 => "Fearless: four aircraft over the anchorage. All guns.".into(), 8 => format!("{who}: splash one Skyhawk."), 9 => "Junglie: two Sea Kings with guns under them, going up to Mount Kent.".into(), _ => news.map_or_else(|| format!("{who}: airborne."), |s| format!("Fearless to all: {s}")) }
}
pub fn duty(d: Duty, red: bool) -> &'static str { match (d, red) {
    (Duty::Support, false) => "Argentine trenches, guns and mortars in front of our men. Destroy them, and come in fast.", (Duty::Support, _) => "British paratroopers and marines are coming over the open moor. Stop them. Harriers will be there within minutes.",
    (Duty::Column, false) => "Trucks and guns are on the track to the front. Stop them.", (Duty::Column, _) => "Tractors and light tanks carry ammunition for the British guns. Stop them on the track.",
    (Duty::Strike, false) => "Destroy the stores and the fuel. There are 35 mm guns with radar, so stay low until the last moment or above 15,000 feet.", (Duty::Strike, _) => "Destroy the stores ashore behind the landing place. Rapier launchers stand on the hills.",
    (Duty::Sead, false) => "Knock out the guns and the Roland, so that the strike after you comes home.", (Duty::Sead, _) => "Knock out the Rapier launchers on the hills. Come in below them.",
    (Duty::Ships, false) => "The garrison lives from small ships that sail by night along the Sound. Sink them.", (Duty::Ships, _) => "The British ships. Low over the hill, one pass, and out over the Sound. The carriers far to the east are work for the Exocet.",
    (Duty::Sweep, false) => "Mirages and Daggers are up to draw you away from the ships. Send them home.", (Duty::Sweep, _) => "Sea Harriers circle over the islands. Drive them off, or keep them busy.",
    (Duty::Defend, false) => "Skyhawks are coming in at wave height for the ships. Stop them before they reach the anchorage.", (Duty::Defend, _) => "Skyhawks go in low for the ships. Stay above them and keep the Harriers away.",
    (Duty::Fleet, false) => "Super Etendards with Exocets are looking for the carriers. Meet them before they pull up to fire, twenty-five miles out.", (Duty::Fleet, _) => "Harriers hunt our supply ships in the Sound. Stop them.",
    (Duty::Rescue, _) => "One of our pilots is in the water, and it is four degrees cold. Keep them off until the Sea King has him.", _ => "" } }
/// Where the trucks of the single mission are on their way to.
pub const CAMP: Vec2 = at(-58.120, -51.720);
const fn brief(mission: Mission, name: &'static str, start: usize, load: usize, text: &'static str) -> Brief { Brief { mission, name, start, load, text } }
const HERMES: usize = 1; const PEBBLE: usize = 5; const GALLEGOS: usize = 6; const GRANDE: usize = 7; const JULIAN: usize = 8;
/// The single missions of 1982, for each side.
pub const BRIEFS: [&[Brief]; 2] = [&[
    brief(Mission::Boat, "Off the ramp", HERMES, 0, "Run up the ramp of the Hermes, fly once around the ship and come home the Harrier way: nozzles down, slow, stop beside the deck, slide over it and let it sink."),
    brief(Mission::Duel, "Dogfight", HERMES, 0, "One Mirage, head on, four miles away at your height. He is twice as fast, you turn better. The flight ends when one of you goes down."),
    brief(Mission::Escort, "Bomb Alley", HERMES, 0, "21 May. Skyhawks are on their way to the ships in San Carlos Water, low over the sea, with Daggers above. Stop as many as you can before they reach the anchorage."),
    brief(Mission::Intercept, "Combat air patrol", HERMES, 0, "Three Argentine fighters are up over West Falkland. Shoot them all down, then come home to the ship. Mind the fuel."),
    brief(Mission::Strike, "Stanley airfield", HERMES, 1, "Destroy two hangars and three fuel dumps at Stanley. Radar guns and a Roland guard it: come in low from the sea, throw your bombs and turn away."),
    brief(Mission::Front, "Goose Green", HERMES, 0, "28 May. The Second Battalion of the Parachute Regiment is pinned down north of the settlement. Destroy the guns and trenches before the attack fails."),
    brief(Mission::Sead, "Guns on Sapper Hill", HERMES, 1, "Radar guns and a launcher above Stanley shoot at everything. Knock them out."),
    brief(Mission::Convoy, "Track to Mount Kent", HERMES, 0, "Six trucks take ammunition from Stanley to Mount Kent, with a gun among them. Stop them all before they are there, about twelve minutes from now, then come home."),
    brief(Mission::Fleet, "Supply ships", HERMES, 1, "Five small ships run along Falkland Sound for Fox Bay. Sink them all."),
    brief(Mission::Free, "Free flight", HERMES, 0, "The islands, the sea and Argentina, for as long as you like. Come home to either carrier for fuel and weapons.")], &[
    brief(Mission::Tanker, "The Hercules", GALLEGOS, 0, "You are low on fuel, four miles behind the KC-130. Put the nose into the basket and hold still until the tanks are full. Without this no Skyhawk reaches the islands."),
    brief(Mission::Duel, "Dogfight", JULIAN, 1, "One Sea Harrier, head on, four miles away at your height. Stay fast and do not turn with it. The flight ends when one of you goes down."),
    brief(Mission::Escort, "San Carlos Water", GALLEGOS, 0, "Six Skyhawks go for the ships in San Carlos Water, and Sea Harriers are waiting for them. Stay with the bombers and keep the Harriers away."),
    brief(Mission::Fleet, "One pass", GALLEGOS, 0, "Three landing ships and two frigates lie in San Carlos Water. Come in over the Sound at wave height, bomb the landing ships and go. Sink them all, in as many passes as you dare."),
    brief(Mission::Sead, "Exocet", GRANDE, 0, "The Hermes has been seen east of the islands. Stay below the radar until 25 miles, pull up, look once, fire and turn for home. One Exocet will not sink her; every hit counts."),
    brief(Mission::Strike, "The strip at San Carlos", JULIAN, 0, "The British have laid a steel runway at Port San Carlos. Destroy the shelters and the fuel. Rapiers stand on the hills on both sides."),
    brief(Mission::Front, "Pucaras over Goose Green", PEBBLE, 0, "British paratroopers attack along the narrow land at Goose Green. Take off from Pebble Island and hit their guns and vehicles before the line breaks."),
    brief(Mission::Intercept, "Draw them away", JULIAN, 0, "Three Harriers circle over West Falkland. Shoot them down, and the Skyhawks behind you have a clear way."),
    brief(Mission::Free, "Free flight", GALLEGOS, 0, "The islands, the sea and Argentina, for as long as you like. Jets come home to the mainland, Pucaras to the islands. Stop on any of your fields for fuel and weapons.")]];
/// The task behind a single mission that is flown like one of the campaign.
pub fn job(m: Mission, red: bool) -> Option<(Duty, Vec2)> { Some(match (m, red) { (Mission::Escort, _) => (Duty::Defend, WATER), (Mission::Sead, true) => (Duty::Ships, crate::deck::Beat::of(0).at(0.).0), _ => return None }) }
/// Who and what is there in a single mission, and what the radio says.
pub fn lay(m: Mission, red: bool, land: &'static Land) -> (Vec<Jet>, Vec<Target>, &'static str) {
    let on = |p: Vec2, k, must| { let p = crate::war::dry(p); Target::new(land, p.x, p.y, k, must) }; let jet = |p: Vec2, z: f32, n: usize| { let v = crew(!red, false); let k = v[n % v.len()]; let mut j = Jet::new(p.extend(z), n as f32 * 2., 215., !red); (j.kind, j.stores, j.rounds) = (k, fighter(k), 150.); j };
    let boat = |p: Vec2, k, must, speed: f32, heading: f32| { let p = crate::war::wet(p); let mut t = Target::new(land, p.x, p.y, k, must); (t.pos.z, t.drive, t.heading) = (0., speed, heading); t }; let west = at(-59.9, -51.5);
    let field = |b: &Base, gun: Kind, must| [(250., 330., Kind::Hangar, must), (250., -330., Kind::Hangar, must), (380., 80., Kind::Depot, must), (380., 120., Kind::Depot, must), (380., 160., Kind::Depot, must), (-300., -900., gun, false), (420., 700., gun, false)].map(|(x, y, k, must)| on(b.world(x, y).truncate(), k, must)).to_vec();
    let ships = |must| [(0., 0., Kind::Landing), (700., -1500., Kind::Landing), (-600., 1700., Kind::Landing)].iter().map(|(x, y, _)| boat(WATER + vec2(*x, *y), Kind::Amphib, must, 0., 170.)).chain([boat(at(-59.20, -51.47), Kind::Escort, false, 5., 200.), boat(at(-59.23, -51.55), Kind::Escort, false, 5., 20.)]).collect::<Vec<_>>();
    match (m, red) {
        (Mission::Intercept, _) => ((0..3).map(|i| jet(west + vec2(i as f32 * 1300., i as f32 * -1800.), 4200. + i as f32 * 500., i)).collect(), vec![], if red { "Stanley radar: three Harriers over West Falkland, turning east." } else { "Brilliant: three bandits over West Falkland, high." }),
        (Mission::Fleet, true) => (vec![jet(at(-59.45, -51.25), 4500., 0)], ships(true), "Command: the ships are in San Carlos Water. God go with you."),
        (Mission::Fleet, _) => (vec![jet(west, 5200., 1)], (0..5).map(|i| boat(LANES[0].1.lerp(LANES[1].1, i as f32 * 0.14), if i == 0 { Kind::Destroyer } else { Kind::Landing }, true, 5., 215.)).collect(), "Fearless: five ships in the Sound, steering south-west."),
        (Mission::Strike, true) => (vec![jet(at(-59.3, -51.35), 4500., 0)], [field(&BASES[0], Kind::Hawk, true), ships(false)].concat(), "Command: the strip is east of Port San Carlos."),
        (Mission::Strike, _) => (vec![jet(at(-58.6, -51.9), 5200., 1)], [field(&BASES[1], Kind::Launcher, true), vec![on(SITES[1].1, Kind::Launcher, false)]].concat(), "Fearless: Stanley is awake. Mind the guns on Sapper Hill."),
        (Mission::Sead, _) => (vec![jet(at(-58.6, -51.9), 5200., 1)], (0..3).map(|i| on(SITES[1].1 + Vec2::from_angle(i as f32 * 2.1) * 420., Kind::Launcher, true)).chain((0..3).map(|i| on(SITES[1].1 + Vec2::from_angle(i as f32 * 2.1 + 1.) * 640., Kind::Flak, false))).collect(), "Fearless: launchers on Sapper Hill, south of the town."),
        _ => { let mut v = field(&BASES[if red { 0 } else { 1 }], if red { Kind::Hawk } else { Kind::Launcher }, false); if red { v.extend(ships(false)) } else { v.extend((0..3).map(|i| boat(LANES[0].1 + vec2(i as f32 * -500., i as f32 * -900.), Kind::Landing, false, 5., 215.))) } (crate::land::here().posts.iter().enumerate().map(|(k, p)| jet(p[!red as usize], 5000. + k as f32 * 600., k)).collect(), v, if red { "Command: the sky is yours. Harriers are up." } else { "Hermes: the sky is yours. Mind the fuel." }) }
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::{country, go}, sim::{loads, starts}, war::War};
    /// Jets from the mainland begin on the way in, everybody else at home.
    #[test] fn raiders_begin_in_the_air() { go("falklands82"); let w = War::new(9, 1); for (make, air) in [(A4B, true), (DAGGER, true), (ETENDARD, true), (PUCARA, false), (SHAR, false)] { let red = crate::sim::AIR[make].red; let t = w.own(Duty::Ships, LANES[0].1, red); let f = crate::sim::Fight::war(&w, &t, None, starts(make).start, loads(make)[0].1, 9).flying(make); let j = &f.jets[0]; assert_eq!(!j.ground, air, "{}", crate::sim::AIR[make].name); if air { let d = j.pos.truncate().distance(t.at()); assert!((d - 110000.).abs() < 9000. && j.pos.z > 2000. && j.fuel > 0.6 * j.full(), "{d} {}", j.fuel) } } }
    /// The places lie on land or in the water, as they should, with room round every strip.
    #[test] fn the_islands_are_where_the_map_says() { go("falklands82"); let l = country(); for b in &BASES { for y in [-1500., -900., 0., 900., 1500.] { let p = b.world(0., y); assert!(!l.sea(p.x, p.y) && (l.height(p.x, p.y) - b.z).abs() < 3., "{} at {y}: {}", b.name, l.height(p.x, p.y)) } }
        for c in &CITIES { assert!(!l.sea(c.at.x, c.at.y), "{} is in the sea", c.name) } for (n, p) in SITES.iter().chain(&DEPOTS) { assert!(!l.sea(p.x, p.y), "{n} is in the sea") } for f in &FRONTS { assert!(!l.sea(f.1.x, f.1.y), "{}", f.0) } for (n, p) in LANES.iter().chain(&DOWNS).chain(&CELLS[..2]) { assert!(l.sea(p.x, p.y), "{n} is on land") } for g in GROUP { assert!(l.sea(g.x, g.y)) } }
}

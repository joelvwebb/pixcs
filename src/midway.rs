//! Midway, June 1942: two carrier fleets that have to find each other first, and an atoll between them. art/world.py reads the tables: run `python world.py midway` after changing them.
use crate::{deck::{red as theirs, Beat}, land::{here, Base, City, Land, Words, World}, sim::{fighter, Brief, Fight, Jet, Kind, Mission, Role, Target}, war::{Duty, Front, Task, War}};
use macroquad::prelude::{vec2, Vec2, Vec3};
pub(crate) const fn at(lon: f32, lat: f32) -> Vec2 { vec2((lon + 177.330) * 98100., (lat - 28.212) * 110850.) }
const fn base(name: &'static str, lon: f32, lat: f32, heading: f32, z: f32, ours: bool) -> Base { Base { name, at: at(lon, lat), heading, z, ours } }
const fn city(name: &'static str, lon: f32, lat: f32, size: f32) -> City { City { name, at: at(lon, lat), size } }
/// The strip on Eastern Island is the only one within a thousand miles. shortcut: the island is drawn half as long again as it is, or the strip of this game would not fit.
static BASES: [Base; 1] = [base("Midway", -177.330, 28.212, 65., 4., true)];
static CITIES: [City; 2] = [city("Sand Island", -177.383, 28.207, 0.5), city("Green Island", -178.296, 28.393, 0.2)];
/// The sectors that both sides search. Nobody fights on the ground here.
const FRONTS: [(&str, Vec2, usize); 3] = [("Midway", at(-177.383, 28.207), 0), ("Kure Atoll", at(-178.296, 28.393), 1), ("Pearl and Hermes Reef", at(-175.82, 27.80), 0)];
const DEPOTS: [(&str, Vec2); 1] = [("Fuel on Sand Island", at(-177.383, 28.207))];
const SITES: [(&str, Vec2); 1] = [("Guns on Sand Island", at(-177.378, 28.210))];
const LANES: [(&str, Vec2); 4] = [("West of Kure", at(-179.6, 28.35)), ("South of Kure", at(-178.6, 27.90)), ("West of Midway", at(-178.0, 28.10)), ("South-west of Midway", at(-177.8, 27.80))];
const DOWNS: [(&str, Vec2); 2] = [("North of Midway", at(-177.4, 28.9)), ("Off Kure", at(-178.3, 28.7))];
const CELLS: [(&str, Vec2); 1] = [("Bombers over Midway", at(-177.330, 28.212))];
const SHIPS: [Vec2; 2] = [vec2(95000., 185000.), vec2(45000., 130000.)];
/// Where the Japanese carriers steam, and where the transports of the landing force come from. They need four days.
const NORTH: Vec2 = vec2(-125000., 105000.); const FROM: Vec2 = vec2(-440000., -60000.); const BAY: Vec2 = at(-177.40, 28.13);
pub const MIDWAY: World = World { id: "midway42", name: "Midway 1942", text: "June 1942. Four Japanese carriers are coming for the atoll of Midway, and three American ones wait north-east of it. Nobody knows where the others are: search first, then strike before they do. Fly the Dauntless, the Wildcat and the torpedo bombers from the Enterprise and the Yorktown, or the Buffalo from Midway itself. Or fly the Zero, the Val and the Kate from Nagumo's carriers.", crews: [&[SBD, F4F, TBD, F2A, TBF, B17], &[ZERO, VAL, KATE]],
    map: 9, year: 1942, cell: 500., mid: vec2(-60000., 60000.), edge: 505000., zero: (-177.330, 28.212), scale: (98100., 110850.), homes: 1, bases: &BASES, cities: &CITIES, fronts: &FRONTS, harbour: BAY, decks: &["CV-6 Enterprise", "CV-5 Yorktown", "IJN Akagi", "IJN Kaga", "IJN Soryu", "IJN Hiryu", "CV-8 Hornet"], group: SHIPS, north: NORTH,
    cruise: [(SHIPS[0], 240.), (SHIPS[1], 240.)], tankers: [[("", Vec2::ZERO, 0.); 2]; 2], bridges: &[], depots: &DEPOTS, sites: &SITES, lanes: &LANES, downs: &DOWNS, cells: &CELLS,
    posts: [[vec2(6000., 14000.), vec2(-118000., 98000.)], [vec2(48000., 124000.), vec2(-128000., 112000.)], [vec2(92000., 180000.), vec2(-104000., 88000.)]],
    words: Words { bars: ["American carriers", "Garrison of Midway", "Garrison of Midway", "Japanese carriers", "Landing force"], start: ["A Catalina has seen transports far in the west. The carriers must be under the clouds.", "Three American carriers lie north-east of the atoll. The Japanese do not know it."], gone: "{} is quiet.", landed: "{}", supply_hit: "Bombs fell close to the Japanese carriers.", fleet_hit: "Dive bombers hit one of our carriers.", cities: "Midway has fallen.", fleet: "The last of our carriers is gone. Nothing stands between Japan and Hawaii.",
        won: "The Japanese carriers are gone. The landing force turns back.", half: "", road: "Landing force", camp: "{}", depot: "{}", sea: "{}", port: "Off Midway", group: "Task Force 16", supply: "The First Air Fleet", sides: ["Fly for America", "Fly for Japan"], map: "Midway and the sea around it" } };
pub const F4F: usize = 29; pub const SBD: usize = 147; pub const TBD: usize = 145; pub const F2A: usize = 146; pub const TBF: usize = 32; pub const ZERO: usize = 148; pub const VAL: usize = 149; pub const KATE: usize = 36; pub const B17: usize = 150;
/// Hit points of a carrier: four heavy bombs or three torpedoes. And how much damage in one flight counts as a strike well done.
pub const TOUGH: f32 = 900.; pub const GOOD: f32 = 500.;
/// Which computer pilots come up, by side and by whether they carry bombs.
pub fn crew(red: bool, bombs: bool) -> &'static [usize] { match (red, bombs) { (false, false) => &[F4F, F4F, F4F, F2A], (false, true) => &[SBD, SBD, SBD, TBD], (true, false) => &[ZERO], _ => &[VAL, KATE] } }
/// Who flies straight for a target.
pub fn raid(red: bool, ships: bool) -> usize { match (red, ships) { (true, true) => TBD, (true, _) => SBD, (_, true) => VAL, _ => KATE } }
pub fn mover(k: usize) -> bool { [SBD, TBD, B17].contains(&k) }
pub const CALLS: [[&str; 10]; 2] = [["Scarlet", "Scouting Six", "Bombing Three", "Torpedo Eight", "Red Rippers", "Bombing Six", "Marine 221", "Fighting Three", "Gate", "Strawberry"], ["Akagi", "Kaga", "Soryu", "Hiryu", "Sakura", "Kiku", "Matsu", "Tsubame", "Arashi", "Taka"]];
pub fn chatter(red: bool, a: f32, b: f32, news: Option<String>) -> String {
    let pick = |v: f32, n: usize| (v * n as f32) as usize % n; let n = 3 + pick(b * 7. % 1., 9); let who = CALLS[red as usize][pick(b * 13. % 1., 10)];
    if red { return match pick(a, 6) { 0 => format!("{who}: {n} torpedo planes, low, coming for the ships."), 1 => "Scout from the Tone: nothing but sea on this line. Turning for home.".into(), 2 => format!("{who}: airborne."), 3 => "Flagship: keep a watch above. They come out of the clouds.".into(), 4 => format!("{who}: a Wildcat, burning!"), _ => news.map_or_else(|| format!("{who}: returning to the ship."), |s| format!("Flagship to all: {s}")) } }
    match pick(a, 9) { 0 => format!("{who}: pushing over. Pick your ship and stay on it."), 1 => format!("{who}: {n} Zeros, low, busy with somebody else."), 2 => "Catalina: many planes heading Midway, bearing three two zero.".into(), 3 => format!("{who}: nothing here but water. Turning north."), 4 => format!("{who}: fuel is going to be close."), 5 => "Midway: radar has bogeys, ninety miles out, angels eleven.".into(), 6 => format!("{who}: going in. Stay close to me."), 7 => format!("{who}: I can see wakes. Big ones."), _ => news.map_or_else(|| format!("{who}: on station."), |s| format!("Flag to all: {s}")) }
}
pub fn duty(d: Duty, red: bool) -> &'static str { match (d, red) {
    (Duty::Search, false) => "Find the Japanese carriers. Stay below the clouds and look for wakes. Within ten miles your radioman sends the position.", (Duty::Search, true) => "Find the American carriers. Stay below the clouds and look for wakes. Within ten miles the position goes to the flagship.",
    (Duty::Ships, false) => "The carriers are found. Dive steeply from high up, or drop a torpedo low and slow. Three or four good hits sink one.", (Duty::Ships, true) => "The enemy carriers have been found. Dive bombers from above, torpedoes from both bows. Three or four good hits sink one. Wildcats circle above.",
    (Duty::Column, _) => "The transports of the landing force are coming from the west with destroyers around them. Every one that sinks is a battalion that does not land.", (Duty::Strike, _) => "Bomb the airfield on Midway: hangars, fuel and runway. The guns are many, and the fighters will be up.",
    (Duty::Sweep, false) => "Clear the sky over the Japanese carriers before our bombers come. Do not turn with a Zero: dive, shoot and keep your speed.", (Duty::Sweep, true) => "American fighters are up. Shoot them down before our bombers arrive.",
    (Duty::Defend, false) => "Bombers from the carriers are on their way to Midway. Stop them before they reach the island.", (Duty::Defend, true) => "Our bombers are over Midway. Keep the American fighters away from them.",
    (Duty::Fleet, false) => "Dive bombers have found our carriers. Meet them as far out as you can.", (Duty::Fleet, true) => "American bombers are looking for our carriers. Torpedo planes come low, dive bombers high. Stop both.", _ => "" } }
const fn brief(mission: Mission, name: &'static str, start: usize, load: usize, text: &'static str) -> Brief { Brief { mission, name, start, load, text } }
/// The single missions of June 1942, for each side.
pub const BRIEFS: [&[Brief]; 2] = [&[
    brief(Mission::Boat, "Carrier landing", 1, 0, "Leave the deck of the Enterprise, fly once around the ship and catch a wire. Hook down, wheels down, slow, and cut the engine over the stern when it looks right."),
    brief(Mission::Duel, "Dogfight", 0, 0, "One Zero, head on, four miles away at your height. It turns inside anything you fly. The flight ends when one of you goes down."),
    brief(Mission::Escort, "Six in the morning", 0, 0, "Radar on Midway has seen them: Kates and Vals from four carriers, with Zeros above. Take off from the island and stop as many as you can."),
    brief(Mission::Sead, "Four carriers", 2, 1, "The Dauntlesses of the Yorktown have found the Akagi, the Kaga, the Soryu and the Hiryu. Dive on the Kaga. Three or four good hits sink her."),
    brief(Mission::Fleet, "Transports", 0, 1, "Three transports of the landing force and two destroyers are west of Midway. Sink the transports."),
    brief(Mission::Intercept, "Over the fleet", 1, 0, "Four Zeros circle north of the atoll. Come from above, shoot and climb away. Bring your aircraft home when all are down."),
    brief(Mission::Free, "Free flight", 0, 0, "Midway, Kure, and the sea to both sides, for as long as you like. All seven carriers are out there. Stop at Midway or on a carrier for fuel and weapons.")], &[
    brief(Mission::Boat, "Carrier landing", 3, 0, "Leave the deck of the Akagi, fly once around the ship and catch a wire. Hook down, wheels down, and slow."),
    brief(Mission::Duel, "Dogfight", 3, 0, "One American fighter, head on, four miles away at your height. The flight ends when one of you goes down."),
    brief(Mission::Strike, "Strike on Midway", 3, 1, "Bomb the airfield on Midway: two hangars and three fuel dumps. Heavy guns stand at both ends."),
    brief(Mission::Sead, "The Yorktown", 6, 1, "The Hiryu is the last carrier left, and her scouts have found the Yorktown. Sink her. Three or four good hits are enough."),
    brief(Mission::Intercept, "Torpedo planes", 3, 0, "Four Devastators are coming low for the carriers. Shoot them all down, then come home."),
    brief(Mission::Free, "Free flight", 3, 0, "Midway, Kure, and the sea to both sides, for as long as you like. All seven carriers are out there. Stop on any of your own four for fuel and weapons.")]];
pub fn job(m: Mission, red: bool) -> Option<(Duty, Vec2)> { Some(match (m, red) { (Mission::Escort, _) => (Duty::Defend, BASES[0].at), (Mission::Sead, _) => (Duty::Ships, Beat::of(if red { 1 } else { 2 }).at(0.).0 + if red { Vec2::ZERO } else { vec2(2600., 0.) }), _ => return None }) }
/// Who and what is there in a single mission, and what the radio says.
pub fn lay(m: Mission, red: bool, land: &'static Land) -> (Vec<Jet>, Vec<Target>, &'static str) {
    let on = |p: Vec2, k, must| Target::new(land, p.x, p.y, k, must); let enemy = !red; let jet = |p: Vec2, z: f32, n: usize| { let v = crew(enemy, false); let k = v[n % v.len()]; let mut j = Jet::new(p.extend(z), n as f32 * 3.14, 125., enemy); (j.kind, j.stores, j.rounds) = (k, fighter(k), 150.); j };
    let boat = |p: Vec2, k, must, heading: f32| { let mut t = on(p, k, must); (t.pos.z, t.drive, t.heading) = (0., 6., heading); t }; let b = &BASES[0]; let field = |must| [(250., 330., Kind::Hangar, must), (250., -330., Kind::Hangar, must), (380., 80., Kind::Depot, must), (380., 120., Kind::Depot, must), (380., 160., Kind::Depot, must), (-300., -900., Kind::Hawk, false), (420., 700., Kind::Hawk, false)].map(|(x, y, k, must)| on(crate::war::dry(b.world(x, y).truncate()), k, must)).to_vec();
    match (m, red) {
        (Mission::Intercept, false) => ((0..4).map(|i| jet(vec2(20000. + i as f32 * 1200., 80000. + i as f32 * 1500.), 3600. + i as f32 * 300., i)).collect(), vec![], "Strike: Zeros to the west of you, high."),
        (Mission::Intercept, _) => ((0..4).map(|i| { let mut j = jet(NORTH + vec2(45000. + i as f32 * 300., 12000. - i as f32 * 250.), 300., 0); j.kind = TBD; j }).collect(), vec![], "Flagship: torpedo planes from the east, very low."),
        (Mission::Fleet, _) => { let p = LANES[2].1; (vec![jet(p + vec2(-6000., 9000.), 3600., 0)], [(0., 0., Kind::Landing, true), (1500., 900., Kind::Landing, true), (2900., -300., Kind::Landing, true), (-1500., 2400., Kind::Destroyer, false), (3600., 2600., Kind::Destroyer, false)].map(|(x, y, k, must)| boat(p + vec2(x, y), k, must, 80.)).into(), "Catalina: three transports and two destroyers, steering for Midway.") }
        (Mission::Strike, _) => (vec![jet(b.at + vec2(9000., -6000.), 3600., 0), jet(b.at + vec2(8000., -7000.), 3300., 3)], field(true), "Flagship: Midway is a hundred miles south-east."),
        _ => { let mut v = field(false); for i in 0..3 { v.push(boat(LANES[1].1 + vec2(i as f32 * 900., i as f32 * 500.), if i == 1 { Kind::Destroyer } else { Kind::Landing }, false, 80.)) } (here().posts.iter().enumerate().flat_map(|(k, p)| [0, 1].map(|i| (p[enemy as usize] + vec2(0., i as f32 * 900.), 4000. + k as f32 * 300., i))).map(|(p, z, i)| jet(p, z, i)).collect(), v, if red { "Flagship: the sky is yours. Wildcats guard their ships." } else { "Strike: the sky is yours. Zeros guard their ships." }) }
    }
}

pub fn begin(w: &mut War) { (w.hour, w.fronts, w.carriers, w.marines, w.near) = (6, vec![Front { pla: 0., roc: 50., line: 0., sams: 0. }; 3], vec![1.; here().decks.len()], 100., 0.) }
fn afloat(w: &War, red: bool) -> Vec<usize> { (0..w.carriers.len()).filter(|k| theirs(*k) == red && w.carriers[*k] > 0.).collect() }
/// What is left of the carriers of one side, 0 to 1.
pub fn decks(w: &War, red: bool) -> f32 { let all = (0..w.carriers.len()).filter(|k| theirs(*k) == red).count().max(1); afloat(w, red).iter().map(|k| w.carriers[*k]).sum::<f32>() / all as f32 }
/// Where the carriers of one side are now, and the landing force.
fn fleet(w: &War, red: bool) -> Vec2 { Beat::of(if red { 2 } else { 0 }).at(w.sailed).0 }
pub fn landing(w: &War) -> Vec2 { FROM.lerp(BAY, w.near.min(1.)) }
/// The name of a carrier without its letters and numbers.
pub fn name(k: usize) -> &'static str { let s = here().decks[k]; s.split_once(' ').map_or(s, |q| q.1) }
pub(crate) fn hit(w: &mut War, k: usize, by: f32) { let was = w.carriers[k]; w.carriers[k] = (was - by).max(0.); if was > 0. && w.carriers[k] <= 0. { gone(w, k) } }
/// A carrier has sunk. Aircraft that lived on it move to another.
pub fn gone(w: &mut War, k: usize) { let n = name(k); w.tell(format!("The {n} is gone.")); if w.at == Some(crate::sim::start_on(k)) { w.at = None } if here().falk() { w.fleet = (w.fleet - 45.).max(0.) } else if theirs(k) { w.fighters *= 0.8 } else { w.fleet *= 0.8 } }
/// The place and the front of a task, or None if there is nothing of that sort to do now. `r` is a die.
pub fn task(w: &War, duty: Duty, red: bool, r: f32, u: f32, v: f32) -> Option<(Vec2, String, usize)> {
    let known = w.seen[red as usize] > 0.; let foes = afloat(w, !red); let k = (r * 3.) as usize % 3; let them = fleet(w, !red); let air = if red { w.fleet > 5. } else { w.fighters > 3. };
    Some(match duty {
        Duty::Search if !known && !foes.is_empty() => { let a = [vec2(0., 1.), vec2(1., -0.4), vec2(-1., -0.4)][k]; (them + a * 26000. + vec2(u, v) * 9000., format!("{} sector", if red { ["Northern", "Eastern", "Western"][k] } else { ["Northern", "Eastern", "Western"][k] }), k) }
        Duty::Ships if known && !foes.is_empty() => { let n = foes[(r * foes.len() as f32) as usize % foes.len()]; (them, name(n).into(), n % 3) }
        Duty::Column if !red && w.ships >= 1. => (landing(w), "Landing force".into(), 0),
        Duty::Strike if red => (BASES[0].at, "Midway".into(), 0),
        Duty::Sweep if known && air => (them + vec2(u, v) * 6000., if red { "Over their carriers" } else { "Over the Japanese fleet" }.into(), 1), Duty::Sweep if red && air => (BASES[0].at + vec2(u, v) * 9000., "Over Midway".into(), 0),
        Duty::Defend if air && (red || decks(w, true) > 0.) => (BASES[0].at, if red { "Bombers over Midway" } else { "Midway" }.into(), 0),
        Duty::Fleet if air && w.seen[!red as usize] > 0. && !afloat(w, red).is_empty() => (fleet(w, red), if red { here().words.supply } else { here().words.group }.into(), 2),
        _ => return None })
}
/// Tasks at sea move with the ships.
pub fn follow(w: &mut War) { let (ours, foes, land) = (fleet(w, false), fleet(w, true), landing(w)); for t in w.board.iter_mut().filter(|t| !t.own) { let p = match t.duty { Duty::Ships => if t.red { ours } else { foes }, Duty::Fleet => if t.red { foes } else { ours }, Duty::Column => land, _ => continue }; (t.x, t.y) = (p.x, p.y) } }
/// The player's own idea: the nearest thing of that kind.
pub fn own(w: &War, duty: Duty, p: Vec2, red: bool) -> (Vec2, String) { match duty { Duty::Roam => (p, "Anywhere".into()), Duty::Sweep | Duty::Search => (p, "Your patrol".into()), _ => {
    let near = |red: bool| afloat(w, red).into_iter().min_by(|a, b| spot(w, *a).distance(p).total_cmp(&spot(w, *b).distance(p))); match duty { Duty::Ships => near(!red).map_or((fleet(w, !red), "Their carriers".into()), |k| (fleet(w, !red), name(k).into())), Duty::Column => (landing(w), "Landing force".into()), Duty::Fleet => (fleet(w, red), if red { here().words.supply } else { here().words.group }.into()), _ => (BASES[0].at, "Midway".into()) } } } }
/// Where one carrier is.
pub fn spot(w: &War, k: usize) -> Vec2 { crate::deck::place(k, w.sailed) }
pub fn guess(w: &War, p: Vec2, red: bool) -> Duty { let near = |q: Vec2, r: f32| q.distance(p) < r; if near(fleet(w, !red), 25000.) { if w.seen[red as usize] > 0. { Duty::Ships } else { Duty::Search } } else if near(fleet(w, red), 25000.) { Duty::Fleet } else if near(BASES[0].at, 12000.) { if red { Duty::Strike } else { Duty::Defend } } else if !red && near(landing(w), 25000.) { Duty::Column } else if w.seen[red as usize] > 0. { Duty::Sweep } else { Duty::Search } }
/// Whoever finds the other side first can strike first. The report is good for eight hours.
pub fn sight(w: &mut War, red: bool, who: &str) { let new = w.seen[red as usize] <= 0.; w.seen[red as usize] = 1.; if new { w.tell(if red { format!("{who} found the American carriers.") } else { format!("{who} found the Japanese carriers.") }); w.board.retain(|t| t.duty != Duty::Search || t.red != red) } }
/// What a task does to the war. `s` is how much of it was done. Bombs of a flight that somebody watched have done their damage already, see `Fight::sync`.
pub fn count(w: &mut War, t: &Task, s: f32, seen: bool) {
    let less = |v: &mut f32, by: f32| *v = (*v - by).max(0.); let us = afloat(w, t.red);
    match (t.duty, t.red) {
        (Duty::Search, _) => if s >= 0.5 { sight(w, t.red, if t.red { "Our scouts" } else { "Our scouts" }) }
        (Duty::Ships, _) => if !seen { if let Some(k) = (0..w.carriers.len()).find(|k| name(*k) == t.place) { hit(w, k, 0.5 * s) } }
        (Duty::Column, _) => less(&mut w.ships, 5. * s), (Duty::Strike, _) => less(&mut w.marines, 11. * s),
        (Duty::Sweep, false) => less(&mut w.fighters, 5. * s), (Duty::Sweep, true) => { less(&mut w.fleet, 7. * s); less(&mut w.marines, 2. * s) }
        (Duty::Defend, false) => { less(&mut w.fighters, 4.5 * s); less(&mut w.marines, 13. * (1. - s)) } (Duty::Defend, true) => { less(&mut w.marines, 9. * s); less(&mut w.fighters, 6. * (1. - s)) }
        (Duty::Fleet, _) => { if t.red { less(&mut w.fleet, 6. * s) } else { less(&mut w.fighters, 4.5 * s) } if let Some(k) = us.first() { hit(w, *k, 0.32 * (1. - s)) } }
        _ => {} }
}
/// Scouts search, the landing force comes closer, crews put out fires, and the flights that nobody watches go on, over `q` of a four-hour watch.
pub fn drift(w: &mut War, q: f32) {
    let hard = [0.8, 1., 1.2][w.level]; let day = (5..19).contains(&(w.hour % 24)); let (us, them) = (decks(w, false), decks(w, true));
    for red in [false, true] { let i = red as usize; let had = w.seen[i] > 0.; w.seen[i] = (w.seen[i] - 0.5 * q).max(0.); if had && w.seen[i] <= 0. { w.tell(if red { "Contact with the American carriers is lost." } else { "Contact with the Japanese carriers is lost." }.into()) }
        if day && w.seen[i] <= 0. && w.roll() < q * if red { 0.55 * hard } else { 0.4 + 0.6 * w.tide } { sight(w, red, if red { "A scout from the Tone" } else { "A Catalina" }) } }
    // what the pilots of a side do without a player, on top of the flights on the board
    let push = [0.10 * (1. - w.tide) + 0.45 * w.tide, 0.30 * (1. - w.tide) * hard]; for red in [false, true] { let i = red as usize; let air = if red { w.fighters / 64. } else { w.fleet / 100. }; if day && w.seen[i] > 0. && w.roll() < q * 1.6 { let foes = afloat(w, !red); if !foes.is_empty() { let k = foes[(w.roll() * foes.len() as f32) as usize % foes.len()]; let by = push[i] * air * (0.5 + w.roll()); if by > 0.04 { w.tell(format!("The {} was hit by {}.", name(k), if red { "Vals" } else { "Dauntlesses" })) } hit(w, k, by) } } }
    if them > 0. && day { w.marines = (w.marines - 1.1 * q * hard * (1. - w.tide) * w.fighters / 64.).max(0.) }
    for c in w.carriers.iter_mut().filter(|c| **c > 0.) { *c = (*c + 0.05 * q).min(1.) } w.fighters = w.fighters.min(8. + 56. * them); w.fleet = w.fleet.min(15. + 85. * us); w.near += q / 23.;
    if w.near >= 1. && w.near - q / 23. < 1. { w.tell("The landing force is off Midway. The boats are going in.".into()) } if w.near >= 1. { w.marines = (w.marines - q * w.ships * 1.5 * (1. - w.tide)).max(0.); w.ships = (w.ships - q * w.marines * 0.03).max(0.) }
    let say = |s: &str| s.to_string(); w.over = if w.squadron == 0 { Some((false, say("The squadron has no aircraft left."))) } else if w.reds == 0 { Some((true, say("The air group has no aircraft left."))) } else if them <= 0. { Some((true, say(here().words.won))) } else if us <= 0. { Some((false, say(here().words.fleet))) } else if w.marines <= 0. { Some((false, say(here().words.cities))) }
        else if w.ships < 3. { Some((true, say("The landing force has lost too many ships. Yamamoto calls off the operation."))) } else if w.hour >= 168 { Some((true, say("The Japanese fleet has no oil left to stay. It turns for home, and Midway holds."))) } else { None };
}
/// The carriers in a flight: what can be hit, who sees them, and what the war hears of it.
impl Fight {
    /// The carriers as targets, with what is left of each, and the ships round those that have no other escort.
    pub(crate) fn flattops(&mut self, left: &[f32]) {
        if here().map < 9 || self.targets.iter().any(|q| q.kind.flat()) { return }
        for k in 0..self.decks.len() { let (p, red) = (self.decks[k].pos, self.decks[k].red); let part = left.get(k).copied().unwrap_or(1.); let mut add = |x: f32, y: f32, kind, hp: Option<f32>| { let mut t = Target::new(self.land, p.x + x, p.y + y, kind, false); (t.pos.z, t.post) = (0., Some((k, vec2(x, y)))); if let Some(h) = hp { (t.hp, t.gone) = (h, h <= 0.) } self.targets.push(t) };
            add(0., 0., if red { Kind::Flattop } else { Kind::Carrier }, Some(part * TOUGH)); if k > 1 && part > 0. { for (x, y) in [(-1500., 1700.), (1300., -1900.)] { add(x, y, if red { Kind::Destroyer } else { Kind::Escort }, None) } }
            let d = &mut self.decks[k]; d.left = part; if part <= 0. { d.lost = Some(-1e6) } }
    }
    /// What was hit since the last time goes into the war, and what the war did to the ships is seen here.
    pub(crate) fn sync(&mut self, w: &mut War) {
        if w.carriers.is_empty() { return } for q in self.targets.iter_mut().filter(|q| q.kind.flat()) { let Some((k, _)) = q.post else { continue }; let d = &mut self.decks[k]; if w.carriers[k] > 0. { hit(w, k, (d.left - q.hp.max(0.) / TOUGH).max(0.)) } d.left = w.carriers[k]; q.hp = d.left * TOUGH }
        for red in [false, true] { if self.seen[red as usize] > w.seen[red as usize] + 0.01 { sight(w, red, "Our pilots") } } self.seen = w.seen
    }
    /// A carrier that has taken all it can goes down.
    pub(crate) fn founder(&mut self) { let gone: Vec<usize> = self.targets.iter().filter(|q| q.kind.flat() && q.hp <= 0.).filter_map(|q| q.post).map(|p| p.0).filter(|k| self.decks[*k].alive()).collect(); for k in gone { self.decks[k].lost = Some(self.t); let s = format!("Strike: the {} is on fire from end to end. She is going down.", name(k)); self.say(&s) } }
    /// Whoever comes close to the other side's carriers, with no cloud between, sends their position.
    pub(crate) fn look_out(&mut self) {
        if !here().midway() { return } for i in self.people().collect::<Vec<_>>() { let (p, red) = (self.jets[i].pos, self.jets[i].enemy); if self.jets[i].ground || !self.decks.iter().any(|d| d.red != red && d.alive() && d.pos.distance(p) < SIGHT && !self.sky.hides(p, d.pos + Vec3::Z * 30.)) { continue }
            if self.seen[red as usize] <= 0. { self.say("Radio: enemy carriers in sight! The position has gone out. Now get us home.") } self.seen[red as usize] = 1.;
            for k in 0..self.orders.len() { if self.orders[k].task.duty == Duty::Search && self.orders[k].task.red == red && !self.orders[k].closed { self.orders[k].closed = true; if k == 0 && self.role == Role::Solo { self.finish("Strike: position received. Well done, come home.") } } } }
    }
    /// The carrier that a task names, or another of that side.
    pub(crate) fn flattop(&mut self, t: &Task) -> Option<std::ops::Range<usize>> { let left: Vec<usize> = (0..self.targets.len()).filter(|n| { let q = &self.targets[*n]; q.kind.flat() && q.kind.blue() == t.red && q.hp > 0. }).collect(); let n = left.iter().copied().find(|n| self.targets[*n].post.is_some_and(|p| name(p.0) == t.place)).or(left.first().copied())?; self.targets[n].must = true; Some(n..n + 1) }
    /// The carrier an order is about.
    pub(crate) fn hunts(&self, o: &crate::sim::Order) -> Option<usize> { (o.task.duty == Duty::Ships && o.targets.len() == 1).then_some(o.targets.start).filter(|n| self.targets.get(*n).is_some_and(|q| q.kind.flat())) }
    /// Whether a ship is on the chart.
    pub fn sees_deck(&self, d: &crate::deck::Deck) -> bool { d.alive() && (d.red == self.red() || !self.lost() && (!here().midway() || self.seen[self.red() as usize] > 0.)) }
}
/// How near a pilot must come to know a ship for a carrier.
const SIGHT: f32 = 18000.;

#[cfg(test)]
mod tests {
    use super::*; use macroquad::prelude::vec3; use crate::{land::{country, go}, sim::{loads, starts, Ctl, AIR}, war::duties};
    fn flight(w: &War, d: Duty, make: usize) -> Fight { let red = crate::sim::is_red(make); let t = w.own(d, crate::land::here().north, red); Fight::war(w, &t, None, starts(make).start, loads(make)[0].1, 9).flying(make) }
    #[test] fn the_atoll_is_where_the_map_says() { go("midway42"); let l = country(); for y in [-1200., -600., 0., 600., 1200.] { let p = BASES[0].world(0., y); assert!(!l.sea(p.x, p.y) && (l.height(p.x, p.y) - 4.).abs() < 2.5, "{y}: {}", l.height(p.x, p.y)) } for (x, y) in [(250., 330.), (380., 160.), (-300., -900.)] { let p = BASES[0].world(x, y); assert!(!l.sea(p.x, p.y), "{x} {y} is in the sea") } for k in 0..7 { let p = spot(&War::new(5, 1), k); assert!(l.sea(p.x, p.y)) } }
    /// Nobody strikes a fleet that has not been found, and finding it opens the way for everybody.
    #[test] fn first_search_then_strike() { go("midway42"); let mut w = War::new(77, 1); for _ in 0..40 { for red in [false, true] { assert!(w.task(Duty::Ships, red).is_none() && duties(red).contains(&Duty::Search)) } }
        let mut f = flight(&w, Duty::Search, SBD); assert!(f.share(0) == 0. && !f.sees_deck(&f.decks[2])); for _ in 0..20 { f.step(Ctl::default(), 0.05) } assert!(f.share(0) == 0.); let p = f.decks[2].pos; let j = &mut f.jets[0]; (j.ground, j.pos) = (false, p + vec3(-9000., 0., 400.)); f.step(Ctl::default(), 0.05); assert!(f.share(0) == 1. && f.finished(), "{:?}", f.radio); f.sync(&mut w); assert!(w.seen[0] == 1. && w.task(Duty::Ships, false).is_some() && w.task(Duty::Ships, true).is_none()) }
    /// A strike hurts the ship it hits, in the flight and in the war, and a sunk carrier stays sunk.
    #[test] fn a_carrier_can_be_sunk() { go("midway42"); let mut w = War::new(77, 1); w.seen = [1.; 2]; let t = Task { place: "Kaga".into(), ..w.own(Duty::Ships, NORTH, false) }; let mut f = Fight::war(&w, &t, None, starts(SBD).start, loads(SBD)[0].1, 9).flying(SBD); let n = f.orders[0].targets.start; assert!(f.targets[n].post.unwrap().0 == 3 && f.targets[n].must);
        f.targets[n].hp -= 250.; assert_eq!(f.share(0), 0.5); f.sync(&mut w); assert!((w.carriers[3] - (1. - 250. / TOUGH)).abs() < 1e-3); hit(&mut w, 3, 0.1); f.sync(&mut w); assert!((f.targets[n].hp - (TOUGH * 0.9 - 250.)).abs() < 1.); f.targets[n].hp = 0.; f.step(Ctl::default(), 0.05); f.sync(&mut w); assert!(!f.decks[3].alive() && w.carriers[3] == 0. && w.news.iter().any(|s| s.contains("Kaga")) && f.share(0) == 1.);
        assert!((0..60).all(|_| w.task(Duty::Ships, false).is_none_or(|t| t.place != "Kaga"))); let g = Fight::war(&w, &w.own(Duty::Ships, NORTH, false), None, starts(SBD).start, loads(SBD)[0].1, 9); assert!(!g.decks[3].alive() && g.decks[2].alive() && !g.decks[3].over(g.decks[3].world(vec2(0., 0.)))); let s = serde_json::to_string(&w).unwrap(); assert!(serde_json::from_str::<War>(&s).unwrap().sound()) }
    /// All seven ships launch and take back what lives on them, from every parking place.
    #[test] fn every_deck_has_its_way() { go("midway42"); for red in [false, true] { for make in here().crews[red as usize] { for s in starts(*make) { let mut f = Fight::plan(Mission::Free, false, 9, s, loads(*make)[0].1, 1).flying(*make); f.park(s, 1); assert_eq!(f.stands_at(), Some(s), "{} at {s}", AIR[*make].name); for way in 0..5 { f.way = way; f.steer(); f.route(); f.calls(); f.pad(); f.next_way(); } } } } }
}

//! The wars of 2030: over the Taiwan Strait and in the far north. The maps are those of 1998 and 1975; the aircraft, the missiles and who stands with whom are not.
use crate::{arctic::{at, ARCTIC}, land::{here, Words, World, TAIWAN}, sim::{fighter, Brief, Jet, Mission}};
use macroquad::prelude::vec2;

const TAIWAN_30: Words = Words { bars: ["Carrier group", "Marines ready to land", "Marines are ashore", "PLA sealift", "PLA fighters"], start: ["Day 2. The first wave is ashore at three places. Missiles hit the airfields.", "Two carriers are far out, east of the island. The Marines are loading."], fleet_hit: "An anti-ship missile hit a ship of the carrier group.", fleet: "The carrier group is too badly hurt to stay. The island stands alone.", group: "Carrier group", ..TAIWAN.words };
pub const STRAIT: World = World { id: "taiwan30", name: "Taiwan Strait 2030", year: 2030, text: "Spring 2030. After a week of missiles the PLA has landed on Taiwan. Stealth fighters pass each other unseen over the strait, and launchers reach fifty miles. Hold the island with the US Navy, Marines and Air Force or Taiwan's own squadrons, or fly the newest aircraft of the PLA and take it.",
    crews: [&[70, 71, 72, 69, 76, 67, 68, 73, 74, 75], &[77, 78, 79, 80, 81]], decks: &["CVN-73 George Washington", "CVN-70 Carl Vinson", "17 Shandong"], words: TAIWAN_30, ..TAIWAN };
/// Without Kemi, the last of the fields the neutrals had: Sweden and Finland are in the war from the first day.
const FIELDS: &[crate::land::Base] = ARCTIC.bases.split_at(ARCTIC.bases.len() - 1).0;
pub const NORTH: World = World { id: "arctic30", name: "Arctic 2030", year: 2030, bases: FIELDS, text: "January 2030. Russian divisions have crossed into Finnmark and Lapland, and brigades have landed behind Bardufoss. This time Sweden and Finland are allies, and the whole north is one front. Fly for NATO from the carriers or the fields of Norway, Sweden and Finland, or fly for Russia and keep the sky over the Kola.",
    crews: [&[70, 71, 72, 68, 69, 67, 84, 82, 83, 86, 87], &[89, 90, 92, 93, 91]], sites: &[("S-300 site, Kirkenes", at(29.96, 69.68)), ("S-300 site, Pechenga", at(31.02, 69.46)), ("S-400 site, Murmansk", at(32.90, 68.98)), ("S-400 site, Severomorsk", at(33.62, 69.10)), ("S-400 site, Olenegorsk", at(33.30, 68.18)), ("S-300 site, Monchegorsk", at(32.86, 67.98))], decks: &["CVN-78 Gerald R. Ford", "CVN-75 Harry S. Truman"], words: Words { bars: ["Carrier group", "Marines on the way", "Marines are ashore", "Northern Fleet sealift", "Russian fighters"], start: ["Day 2. Kirkenes has fallen. Russian columns are on the road through Finnmark.", "Two carriers are off North Norway. Allied squadrons have landed at Bodo."], gone: "The Russian force at {} has been thrown back.", won: "The last Russian troops are back over the border. The north has held.", sides: ["Fly for NATO", "Fly for Russia"], ..ARCTIC.words }, ..ARCTIC };

/// Which computer pilots come up, by side and by whether they carry bombs.
pub fn crew(red: bool, bombs: bool) -> &'static [usize] { match (here().cold(), red, bombs) {
    (false, false, false) => &[67, 70, 71, 73, 73, 74, 75, 68], (false, false, _) => &[71, 72, 69, 73, 76, 84], (false, true, false) => &[77, 78, 80, 80, 79, 79], (false, ..) => &[79, 79, 80, 81],
    (_, false, false) => &[68, 68, 83, 86, 87, 82, 71], (_, false, _) => &[68, 72, 84, 83, 71], (_, true, false) => &[89, 89, 92, 93, 90], _ => &[91, 91, 92] } }
pub fn raid(red: bool) -> usize { if red { 84 } else if here().cold() { 91 } else { 79 } }
/// The model of a heavy bomber on its raid, for the eye.
pub fn bomber() -> &'static str { if here().cold() { "tu22m" } else { "h6k" } }
pub fn bomber_name() -> &'static str { if here().cold() { "Tu-22M3" } else { "H-6K" } }
/// The aircraft of 1998 that a single mission puts in the air, changed for those that fly now.
pub fn renew(v: &mut [Jet]) { for (i, j) in v.iter_mut().enumerate().filter(|(_, j)| !j.drone && !j.raid && j.big.is_none()) { j.kind = if j.enemy { [80, 79, 77][i % 3] } else { [73, 71, 74, 75][i % 4] }; j.stores = fighter(j.kind); j.rounds = j.rounds.min(150.) } }
pub const CALLS: [[&str; 10]; 2] = [["Dagger", "Chippy", "Viper", "Raptor", "Bat", "Knight", "Eagle", "Trond", "Lynx", "Raven"], ["Dragon", "Long Sword", "Thunder", "Red Star", "Iron Bird", "Sea Eagle", "Blue Lance", "Sky Wolf", "Falcon", "White Tiger"]];
/// What other people say on the radio.
pub fn chatter(red: bool, a: f32, b: f32, news: Option<String>) -> String {
    let pick = |v: f32, n: usize| (v * n as f32) as usize % n; let place = here().fronts[pick(b, 3)].0; let n = 2 + pick(b * 7. % 1., 5); let who = crate::war::calls(red)[pick(b * 13. % 1., 10)];
    if red { return match pick(a, 8) { 0 => format!("{who}: launch from far out, turning away."), 1 => format!("{who}: fuel for ten minutes, going home."), 2 => format!("Control: {n} contacts, then nothing. They are stealthy. Trust your eyes."), 3 => "Control: the bombers have launched at the carriers.".into(), 4 => format!("Ground, {place}: drones over us, keep the fighters off."), 5 => format!("{who}: jamming on all channels."), 6 => format!("{who}: missile warning, going low!"), _ => news.map_or_else(|| format!("{who}: wheels up."), |s| format!("Command to all: {s}")) } }
    match pick(a, 11) { 0 => format!("{who}: off target, {place}. Two launchers burning."), 1 => format!("{who}: bingo fuel, coming off station."), 2 => format!("Hawkeye: {n} faint contacts near {place}. Could be stealth."), 3 => format!("{who}: Fox three, sixty miles."), 4 => format!("Zapper: music on. Their radars see snow."), 5 => format!("{who}: missile in the air, breaking left!"), 6 => format!("{who}: on the tanker, {n} thousand to go."), 7 => "Poseidon: surface contacts, sending you the picture.".into(), 8 => format!("{who}: splash one!"), 9 => format!("Ground, {place}: good hits. They are pulling back a little."), _ => news.map_or_else(|| format!("{who}: checking in with bombs."), |s| format!("Strike to all: {s}")) }
}
const fn brief(mission: Mission, name: &'static str, start: usize, load: usize, text: &'static str) -> Brief { Brief { mission, name, start, load, text } }
const STRAIT_BRIEFS: [&[Brief]; 2] = [&[
    brief(Mission::Demo, "First flight", 0, 0, "Take off, try the weapons on the range east of the strip and on the drones to the north, then land. Nothing shoots back."),
    brief(Mission::Boat, "Carrier landing", 9, 0, "Ride the catapult, fly once around the ship and catch a wire. A Harrier or an F-35B needs no wire: nozzles down with H, slow to a hover beside the deck, slide over it and let it sink."),
    brief(Mission::Tanker, "Fill up", 9, 0, "You are low on fuel, four miles behind a tanker. Put the probe out, ease into the basket and hold still until the tanks are full."),
    brief(Mission::Duel, "Dogfight", 0, 1, "One enemy of your own age, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Unseen", 1, 1, "Three fighters are over the strait, west of Hsinchu, and one of them is a J-20. Your radar finds it late. Shoot them all down, then bring the jet home."),
    brief(Mission::Convoy, "Beachhead", 0, 3, "Six vehicles have broken out of the beach west of Ching Chuan Kang, a missile launcher among them. Stop them all before they reach the town, about ten minutes from now, then land."),
    brief(Mission::Fleet, "Landing fleet", 0, 4, "Three landing ships are crossing the strait towards Taichung with two destroyers. Sink the landing ships. Stay low: the destroyers see far, but not below the horizon."),
    brief(Mission::Strike, "Longtian airfield", 1, 2, "Bomb the airfield at Longtian on the Fujian coast: two hangars and three fuel tanks. Two launchers guard it that reach over seven miles, and a fighter is close by. A tanker is waiting north of Taoyuan."),
    brief(Mission::Free, "Free flight", 0, 0, "The whole map, for as long as you like. Every base across the strait has a launcher, stealth fighters patrol the coast and ships are in the strait. Stop at any home base or carrier for fuel and weapons.")], &[
    brief(Mission::Duel, "Dogfight", 11, 1, "One enemy of your own age, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Intercept", 12, 1, "Three fighters are circling over the strait, east of Longtian. Shoot them all down, then bring the jet home."),
    brief(Mission::Fleet, "Relief convoy", 14, 2, "Three Marine ships are crossing the strait towards Kinmen with two destroyers. Sink the Marine ships. Come in low, below 150 feet."),
    brief(Mission::Strike, "Magong airfield", 14, 2, "Bomb the airfield at Magong, in the middle of the strait: two hangars and three fuel tanks. Two Patriot batteries guard it and a fighter is close by."),
    brief(Mission::Free, "Free flight", 12, 0, "The whole map, for as long as you like. Every base on Taiwan has a missile battery, fighters patrol the coast and ships are at sea. Stop at any home base for fuel and weapons.")]];
const HOME: usize = ARCTIC.homes; const RED: usize = HOME + 2;
const NORTH_BRIEFS: [&[Brief]; 2] = [&[
    brief(Mission::Boat, "Carrier landing", HOME, 0, "Ride the catapult, fly once around the ship and catch a wire. An F-35B needs none: nozzles down with H, slow to a hover, slide over the deck and let it sink. The mountains of Lofoten are close."),
    brief(Mission::Tanker, "Fill up", HOME, 0, "You are low on fuel, four miles behind a tanker. Put the probe out, ease into the basket and hold still until the tanks are full."),
    brief(Mission::Duel, "Dogfight", 0, 1, "One Russian fighter, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Meet the regiment", HOME + 1, 1, "Four Tu-22M3s with missiles for the carriers are coming round the North Cape. Shoot them all down, then bring the jet home."),
    brief(Mission::Convoy, "The only road", 4, 3, "Six trucks are on the road from Karasjok, with a gun among them. Stop them all before they reach the front, about twelve minutes from now, then land."),
    brief(Mission::Fleet, "Round the North Cape", 0, 3, "Three transports of the Northern Fleet and a destroyer are off Soroya, on their way to the landing at Malangen. Sink the transports."),
    brief(Mission::Strike, "Tana bridge", 4, 2, "Everything that drives to the front in Finnmark comes over this bridge. Bring it down with bombs close to the middle. Guns and two launchers guard it, and fighters are near."),
    brief(Mission::Front, "Hold Lakselv", 4, 3, "The line south of Lakselv is under attack. Destroy the guns, trucks and tanks in front of it before it gives way, then come home."),
    brief(Mission::Sead, "Missile hunt", 4, 3, "Kill the launchers near Kirkenes. Below 1,500 feet they do not see you, but the guns do. An F-35 can come much closer before they find it."),
    brief(Mission::Escort, "Bomber escort", 4, 1, "B-52s from over the sea are on their way to Kirkenes, and fighters are climbing towards them. Shoot them down before they are close enough to fire."),
    brief(Mission::Rescue, "Pilot rescue", 4, 3, "A pilot is down in the hills above Tana and trucks are coming for them. Clear the trucks and the guns, then cover the helicopter until the pilot is aboard."),
    brief(Mission::Free, "Free flight", 0, 0, "From Bodo to the White Sea, for as long as you like. Every Russian field has guns and a missile site, fighters patrol over the Kola, and ships are off the coast. Fields in Sweden and Finland are open to you.")], &[
    brief(Mission::Duel, "Dogfight", RED, 1, "One NATO fighter, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Guard the Kola", RED + 2, 1, "Four strike aircraft are coming in from the sea towards Severomorsk. Shoot them all down, then bring the jet home."),
    brief(Mission::Fleet, "Marines in the fjord", RED, 2, "Two transports and two destroyers lie in Malangen, behind Bardufoss. Sink the transports. Come over the mountains and stay low."),
    brief(Mission::Strike, "Banak airfield", RED, 2, "Bomb the airfield at Banak, at the end of the Porsanger fjord: two hangars and three fuel tanks. Two missile batteries guard it and a fighter is close by."),
    brief(Mission::Front, "Take Lakselv", RED, 2, "Tanks and guns hold the line south of Lakselv. Destroy them, stay low, and go home fast."),
    brief(Mission::Escort, "Save the airfield", RED + 2, 1, "A strike is coming in from the west towards Kilpyavr. Shoot down the bombers before they reach the field."),
    brief(Mission::Free, "Free flight", RED, 0, "From Bodo to the White Sea, for as long as you like. Every NATO field has a missile battery, fighters patrol the coast and ships are in the fjords. Stop at any home base for fuel and weapons.")]];
pub fn briefs(red: bool) -> &'static [Brief] { if here().cold() { NORTH_BRIEFS[red as usize] } else { STRAIT_BRIEFS[red as usize] } }
/// What flies past behind the first screen: aircraft, minute of the day, heading, place, words.
pub fn show() -> [(usize, f32, f32, macroquad::prelude::Vec2, &'static str); 4] { let (g, at) = (here().group[0], |x, y| here().at(x, y)); if here().cold() { [(68, 700., 0.9, at(20.2, 69.75), "F-35A Lightnings over the Lyngen Alps"), (83, 640., -0.6, at(20.1, 66.6), "Gripens over Lapland"), (71, 1075., 2.4, g, "Super Hornets over the Vestfjord"), (89, 1080., 2.0, at(33.3, 69.2), "Su-35s over the Kola fjord")] } else { [(70, 700., 2.4, g, "F-35C Lightnings over the carriers"), (73, 640., -0.9, vec2(25000., -20000.), "F-16Vs over the mountains"), (77, 1080., 2.2, vec2(-112000., 140000.), "J-20s along the coast"), (75, 1075., 1.2, vec2(5000., 60000.), "Mirages out of Hsinchu")] } }

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::go, sim::{loads, missions, starts, Ctl, Fight, AIR}, war::{Duty, War}};
    /// Every aircraft of both wars belongs to its side, every mission can be set up, and nobody from another age turns up.
    #[test] fn the_wars_of_today_are_complete() { for id in ["taiwan30", "arctic30"] { go(id); assert!(here().modern() && here().bases.iter().filter(|b| b.ours).count() == here().homes); for red in [false, true] {
        for k in here().crews[red as usize] { assert!(AIR[*k].red == red && !starts(*k).is_empty(), "{}", AIR[*k].name) }
        for b in missions(red) { let make = here().crews[red as usize][0]; let start = if starts(make).contains(&b.start) { b.start } else { starts(make).start }; let mut f = Fight::plan(b.mission, false, 3, start, loads(make)[0].1, 1).flying(make); for _ in 0..200 { f.step(Ctl::default(), 0.05) } for j in f.jets.iter().filter(|j| j.big.is_none() && !j.drone) { assert!(j.kind >= 67, "{id} {}: {}", b.name, AIR[j.kind].name) } assert!(f.over.is_none(), "{id} {}: {:?}", b.name, f.over) }
        let w = War::new(9, 1); for k in 0..3 { for d in [Duty::Support, Duty::Column, Duty::Strike, Duty::Sead, Duty::Ships, Duty::Sweep, Duty::Defend, Duty::Fleet] { let t = w.own(d, w.line(k), red); let make = here().crews[red as usize][k]; let mut f = Fight::war(&w, &t, None, starts(make).start, loads(make)[0].1, 9).flying(make); assert!(f.goal().1 > 0, "{id} {d:?}"); for _ in 0..300 { f.step(Ctl::default(), 0.05) } for j in f.jets.iter().filter(|j| j.big.is_none()) { assert!(j.kind >= 67, "{id} {d:?}: {}", AIR[j.kind].name) } } } } } }
    /// While a jammer of ours flies, the launchers of the enemy see less far.
    #[test] fn growlers_help() { go("taiwan30"); let mut f = Fight::plan(Mission::Free, false, 3, 9, loads(71)[0].1, 1).flying(71); assert!(f.jammed(true) < 1. && f.jammed(false) < 1.); for j in &mut f.jets { if j.big.is_some() && !j.enemy { j.dead = true } } assert_eq!(f.jammed(true), 1.) }
    /// Eighty wars flown by the rules, by how well the player does:  cargo test balance_of_today -- --ignored --nocapture
    #[test] #[ignore] fn balance_of_today() { for (id, make, red) in [("taiwan30", 71, false), ("taiwan30", 77, true), ("arctic30", 71, false), ("arctic30", 89, true)] { go(id); let won = [0., 0.35, 0.65, 0.9].map(|odds| (0..80).filter(|s| crate::war::tests::war(*s, odds, make).won() == Some(true)).count()); println!("{id} red {red}: {won:?}") } }
}

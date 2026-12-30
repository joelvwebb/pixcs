//! Supply, by the same rules for both sides: what lies in the depots, in the dumps behind the front and at the airfields, what is on its way there, and what the troops use up.
//! Everything that moves is a haul with a route and a load. The computer drives them all today; a haul knows nothing of who drives it, so that players can one day.
use crate::{land::{here, Land, WORLDS}, sim::{country, Fight, Kind, Role, Target}, war::{dry, wet, Duty, Task, War}};
use macroquad::math::{vec2, Vec2};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Fuel, ammunition, and parts with everything needed for repairs; each from 0 to 100.
pub type Stock = [f32; 3];
pub const FUEL: usize = 0; pub const AMMO: usize = 1; pub const PARTS: usize = 2;
/// Places come in this order: for each front a depot and the dump behind the line, the defenders' first, then every row of here().bases.
pub const FIELDS: usize = 12;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Means { Truck, Train, Ship, Barge, Air, Helo }
impl Means {
    /// Metres a second, vehicles in one haul, and how much of each good they carry together.
    fn of(self) -> (f32, usize, f32) { match self { Means::Truck => (8., 6, 25.), Means::Train => (13., 8, 45.), Means::Ship => (8., 3, 45.), Means::Barge => (5., 5, 36.), Means::Air => (90., 1, 16.), Means::Helo => (45., 3, 20.) } }
}
/// A load on its way to place `to`: how much of it is left, metres gone, and hours it stands still first.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Haul { pub id: u32, pub to: usize, pub load: Stock, pub left: f32, pub gone: f32, pub rest: f32 }
/// What a target on the ground means for supply: part of a haul, or some of a good lying at a place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cargo { Haul(u32), Lies(usize, usize) }

const fn at(lon: f32, lat: f32) -> Vec2 { vec2((lon - 0.0325) * 71110., (lat - 51.331) * 111230.) }
const fn nam(lon: f32, lat: f32) -> Vec2 { vec2((lon - 108.199) * 105443., (lat - 16.044) * 110650.) }
const fn rei(lon: f32, lat: f32) -> Vec2 { crate::reich::at(lon, lat) }
const fn jap(lon: f32, lat: f32) -> Vec2 { crate::japan::at(lon, lat) }
const fn kor(lon: f32, lat: f32) -> Vec2 { crate::korea::at(lon, lat) }
const fn ost(lon: f32, lat: f32) -> Vec2 { crate::ost::at(lon, lat) }
const fn arc(lon: f32, lat: f32) -> Vec2 { vec2((lon - 18.540) * 39890., (lat - 69.056) * 111570.) }
/// The main lines of northern France and southern England, by the towns they join, and the lines of North Vietnam from the Chinese border by way of the great bridges.
const TOWNS: [Vec2; 234] = [at(2.34, 48.88), at(1.70, 48.99), at(1.48, 49.09), at(1.09, 49.44), at(1.15, 49.02), at(0.23, 49.14), at(-0.35, 49.17), at(2.47, 49.26), at(2.30, 49.89), at(1.83, 50.10), at(1.86, 50.94), at(1.64, 50.72), at(2.78, 50.29), at(3.07, 50.63), at(1.48, 48.45), at(0.19, 47.995), at(0.09, 48.43), at(-0.02, 48.75), at(0.15, 49.50), at(2.09, 49.43), at(4.02, 49.26), at(3.62, 49.57), at(-1.62, 49.62), at(1.37, 48.73), at(2.25, 50.75), at(-1.67, 48.10), at(4.35, 50.84), at(1.91, 47.91),
    at(-0.97, 51.46), at(-0.11, 51.50), at(0.27, 51.19), at(0.87, 51.15), at(1.29, 51.14), at(1.40, 51.35), at(0.53, 51.37), at(0.57, 50.87), at(-0.14, 50.84), at(-0.78, 50.84), at(-1.08, 50.83), at(-1.40, 50.92), at(-1.87, 50.74), at(-2.45, 50.64), at(-1.80, 51.07), at(-1.09, 51.27), at(0.17, 51.87), at(0.14, 52.19), at(0.89, 51.90), at(1.15, 52.05),
    nam(106.45, 21.60), nam(106.190, 21.290), nam(105.8526, 21.0516), nam(105.978, 20.262), nam(105.7968, 19.8461), nam(105.68, 18.69), nam(106.3964, 20.9281), nam(106.66, 20.86), nam(105.60, 21.27), nam(106.165, 20.43), nam(105.91, 20.54), nam(105.62, 19.20), nam(105.56, 18.95), nam(105.85, 21.14),
    // bends that keep the lines of the Channel off the sea
    at(-0.70, 49.28), at(-1.05, 49.25), at(-1.25, 49.29), at(-1.47, 49.51), at(0.75, 49.62), at(0.40, 49.62), at(0.22, 49.53), at(0.73, 51.33), at(0.89, 51.30), at(1.12, 51.33), at(-0.98, 50.86), at(-1.10, 50.885), at(-1.30, 50.90), at(-1.50, 50.93), at(-1.58, 50.82), at(-1.78, 50.765), at(-1.98, 50.75), at(-2.12, 50.69),
    // the Murmansk railway with its branch to Pechenga, and the Nordland line to Bodo
    arc(34.60, 64.95), arc(32.30, 66.90), arc(32.41, 67.155), arc(33.40, 67.567), arc(33.25, 68.14), arc(33.06, 68.95), arc(31.17, 69.50), arc(14.15, 66.31), arc(15.39, 67.26), arc(14.42, 67.283),
    // Korea: from the Yalu bridges down the west coast with the lines across to Wonsan and Hungnam, and from Pusan up to Seoul and Wonju
    kor(124.41, 40.09), kor(124.90, 39.86), kor(125.22, 39.72), kor(125.61, 39.62), kor(125.90, 39.40), kor(125.75, 39.03), kor(125.76, 38.51), kor(126.20, 38.36), kor(126.55, 37.98), kor(126.65, 39.21), kor(127.22, 39.20), kor(127.40, 39.12), kor(127.38, 38.70), kor(127.30, 38.42), kor(127.24, 39.44), kor(127.52, 39.90),
    kor(129.03, 35.16), kor(128.99, 35.33), kor(128.61, 35.86), kor(128.10, 36.13), kor(127.43, 36.32), kor(127.15, 36.81), kor(127.01, 37.27), kor(126.96, 37.52), kor(127.05, 37.73), kor(128.73, 36.55), kor(127.95, 37.35), kor(127.72, 37.87),
    // Germany from Berlin outward, and the lines from Antwerp to the front
    rei(13.37, 52.53), rei(11.63, 52.13), rei(10.53, 52.25), rei(9.74, 52.38), rei(8.93, 52.29), rei(8.06, 52.27), rei(7.44, 52.28), rei(8.53, 52.03), rei(7.81, 51.68), rei(7.63, 51.96), rei(11.97, 51.48), rei(12.38, 51.35), rei(11.04, 50.97), rei(9.79, 50.97), rei(9.49, 51.31), rei(9.93, 51.54), rei(9.68, 50.55), rei(9.94, 49.8), rei(11.08, 49.45), rei(10.88, 48.37), rei(11.56, 48.14), rei(10.01, 53.55), rei(8.81, 53.08), rei(9.98, 54.07), rei(9.44, 54.77), rei(11.49, 53.32), rei(8.66, 50.58), rei(12.34, 52.6), rei(11.75, 52.99), rei(12.8, 53.36), rei(4.42, 51.22), rei(4.36, 50.84), rei(5.57, 50.62), rei(5.33, 50.93), rei(5.5, 50.97), rei(5.48, 51.44), rei(5.08, 51.56), rei(5.29, 51.69), rei(5.85, 51.84), rei(4.86, 50.47), rei(6.09, 50.77), rei(6.13, 49.6), rei(6.18, 49.11), rei(5.81, 49.68), rei(4.55, 50.19), rei(5.73, 51.66), rei(6.02, 49.36),
    // Japan from Osaka to Kagoshima; Shikoku lives by barge
    jap(135.50, 34.700), jap(134.69, 34.830), jap(133.92, 34.660), jap(133.37, 34.490), jap(132.47, 34.400), jap(132.22, 34.170), jap(131.81, 34.060), jap(130.94, 33.965), jap(130.88, 33.870), jap(130.42, 33.580), jap(130.52, 33.310), jap(130.45, 33.030), jap(130.70, 32.790), jap(130.60, 32.500), jap(130.31, 31.820), jap(130.56, 31.600), jap(130.76, 31.740), jap(131.06, 31.720), jap(131.41, 31.910), jap(131.66, 32.580), jap(131.61, 33.230), jap(129.96, 32.930), jap(130.30, 33.260), jap(131.00, 34.023), jap(130.97, 33.977), jap(130.98, 33.954), jap(132.320, 34.390), jap(132.225, 34.260), jap(130.95, 33.874), jap(130.65, 31.724), jap(131.02, 33.713), jap(130.13, 33.126),
    // Russia: from Moscow round by Yelets and Stary Oskol to Kursk; and what the Germans hold, from Kiev to Kharkov and Orel
    ost(37.62, 55.755), ost(37.41, 54.91), ost(37.61, 54.19), ost(38.11, 53.15), ost(38.5, 52.62), ost(39.6, 52.61), ost(39.2, 51.67), ost(37.84, 51.3), ost(36.19, 51.73), ost(36.3, 52.315), ost(36.275, 51.21), ost(35.265, 51.69), ost(37.6, 52.425), ost(36.26, 54.515), ost(34.3, 55.21), ost(36.57, 53.28), ost(30.52, 50.45), ost(31.89, 51.045), ost(33.2, 51.24), ost(34.8, 50.91), ost(36.24, 49.99), ost(36.59, 50.595), ost(34.55, 49.59), ost(32.99, 50.02), ost(32.42, 50.12), ost(33.94, 52.05), ost(34.5, 52.83), ost(34.37, 53.245), ost(34.985, 53.125), ost(36.07, 52.97), ost(32.86, 53.95), ost(32.05, 54.78), ost(32.68, 52.85), ost(30.985, 52.43), ost(33.91, 51.68), ost(37.26, 49.21), ost(37.56, 48.74)];
const LINES: [(usize, usize); 238] = [(0, 1), (1, 2), (2, 3), (1, 4), (4, 5), (5, 6), (6, 62), (62, 63), (63, 64), (64, 65), (65, 22), (3, 66), (66, 67), (67, 68), (68, 18), (0, 7), (7, 8), (8, 9), (9, 11), (11, 10), (8, 12), (12, 13), (13, 24), (24, 10), (0, 14), (14, 15), (15, 25), (15, 16), (16, 17), (17, 6), (0, 19), (0, 20), (20, 21), (21, 8), (0, 23), (23, 17), (13, 26), (3, 8), (27, 0),
    (28, 29), (29, 30), (30, 31), (31, 32), (32, 33), (29, 34), (34, 69), (69, 70), (70, 71), (71, 33), (30, 35), (29, 36), (36, 37), (37, 72), (72, 38), (38, 73), (73, 74), (74, 39), (39, 75), (75, 76), (76, 77), (77, 40), (40, 78), (78, 79), (79, 41), (39, 42), (42, 43), (43, 28), (29, 44), (44, 45), (29, 46), (46, 47),
    (48, 49), (49, 50), (50, 58), (58, 57), (57, 51), (51, 52), (52, 59), (59, 60), (60, 53), (50, 54), (54, 55), (50, 61), (61, 56),
    (80, 81), (81, 82), (82, 83), (83, 84), (84, 85), (85, 86), (87, 88), (88, 89),
    (90, 91), (91, 92), (92, 93), (93, 94), (94, 95), (95, 96), (96, 97), (97, 98), (94, 99), (99, 100), (100, 101), (101, 102), (102, 103), (100, 104), (104, 105),
    (106, 107), (107, 108), (108, 109), (109, 110), (110, 111), (111, 112), (112, 113), (113, 114), (108, 115), (115, 116), (116, 117),
    (118, 145), (145, 121), (118, 119), (119, 120), (120, 121), (121, 122), (122, 123), (123, 124), (122, 125), (125, 126), (126, 127), (127, 124), (119, 128), (128, 129), (128, 130), (130, 131), (131, 132), (132, 133), (133, 121), (131, 134), (134, 135), (135, 136), (136, 137), (137, 138), (126, 132), (121, 140), (140, 139), (139, 141), (141, 142), (118, 146), (146, 143), (143, 139), (132, 144), (118, 147), (148, 149), (148, 154), (154, 155), (154, 153), (155, 163), (163, 156), (148, 151), (151, 152), (151, 150), (150, 158), (149, 157), (157, 150), (157, 161), (161, 159), (159, 164), (164, 160), (157, 162), (153, 155),
    (165, 166), (166, 167), (167, 168), (168, 169), (169, 191), (191, 192), (192, 170), (170, 171), (171, 188), (188, 172), (172, 189), (189, 190), (190, 193), (193, 173), (173, 174), (174, 175), (175, 176), (176, 177), (177, 178), (178, 179), (179, 180), (180, 194), (194, 181), (181, 182), (182, 183), (183, 184), (184, 185), (185, 195), (195, 173), (186, 196), (196, 187), (187, 175),
    (197, 198), (198, 199), (199, 200), (200, 201), (201, 202), (202, 203), (203, 204), (204, 205), (205, 206), (205, 207), (205, 208), (201, 209), (197, 210), (197, 211), (199, 212), (213, 214), (214, 215), (215, 216), (216, 217), (217, 218), (217, 219), (219, 220), (220, 221), (221, 213), (215, 222), (222, 223), (223, 224), (224, 225), (225, 226), (224, 227), (227, 228), (224, 229), (229, 230), (215, 231), (217, 232), (232, 233)];
const FRANCE: usize = 28; const ENGLAND: usize = 48; const VIETNAM: usize = 62; const KOLA: usize = 80; const NORDLAND: usize = 87; const YALU: usize = 90; const PUSAN: usize = 106; const BERLIN: usize = 118; const ANTWERP: usize = 148; const OSAKA: usize = 165; const MOSCOW: usize = 197; const KIEV: usize = 213;
/// The towns with a station on this map, for one side.
fn stations(red: bool) -> std::ops::Range<usize> { if here().cold() { return if red { KOLA..NORDLAND } else { NORDLAND..YALU } } if here().kor() { return if red { YALU..PUSAN } else { PUSAN..BERLIN } } if here().map == 16 { return 0..0 } if here().map == 6 { return if red { BERLIN..ANTWERP } else { ANTWERP..OSAKA } } if here().japan() { return if red { OSAKA..MOSCOW } else { 0..0 } } if here().malta() { return 0..0 } if here().ost() { return if red { KIEV..TOWNS.len() } else { MOSCOW..KIEV } } match (here().chan(), here().map == 1, red) { (true, _, true) => 0..FRANCE, (true, ..) => FRANCE..ENGLAND, (_, true, true) => ENGLAND..VIETNAM, _ => 0..0 } }
/// The rails on this map: the ends of each stretch.
pub fn rails() -> impl Iterator<Item = (Vec2, Vec2)> { LINES.iter().filter(|l| [true, false].iter().any(|r| stations(*r).contains(&l.0)) || here().map == 3 && (VIETNAM..KOLA).contains(&l.0)).map(|(a, b)| (TOWNS[*a], TOWNS[*b])) }
/// The shortest way by rail between two of TOWNS.
fn rail(from: usize, to: usize) -> Vec<Vec2> {
    let mut far = [f32::MAX; TOWNS.len()]; let mut back = [from; TOWNS.len()]; far[from] = 0.;
    for _ in 0..TOWNS.len() { for (a, b) in LINES.iter().flat_map(|(a, b)| [(*a, *b), (*b, *a)]) { let d = far[a] + TOWNS[a].distance(TOWNS[b]); if d < far[b] { (far[b], back[b]) = (d, a) } } }
    let mut v = vec![TOWNS[to]]; let mut k = to; while k != from { k = back[k]; v.push(TOWNS[k]) } v.reverse(); v
}
pub fn length(way: &[Vec2]) -> f32 { way.windows(2).map(|w| w[0].distance(w[1])).sum() }
/// The point `gone` metres along a way, and the corners still ahead of it.
pub fn along(way: &[Vec2], mut gone: f32) -> (Vec2, Vec<Vec2>) {
    for (i, w) in way.windows(2).enumerate() { let d = w[0].distance(w[1]); if gone < d { return (w[0].lerp(w[1], (gone / d).max(0.)), way[i + 1..].to_vec()) } gone -= d } (*way.last().unwrap(), vec![])
}
/// Whether a straight line stays on land, or at sea, for nearly all of its length.
fn clear(l: &Land, a: Vec2, b: Vec2, sea: bool) -> bool { (0..=40).filter(|i| { let p = a.lerp(b, *i as f32 / 40.); l.sea(p.x, p.y) != sea }).count() <= if sea { 0 } else { 3 } }
/// Whether a place belongs to the attackers.
pub fn red(to: usize) -> bool { if to < FIELDS { to >= 6 } else { !here().bases[to - FIELDS].ours } }
/// The front a depot or a dump serves.
pub fn front(to: usize) -> Option<usize> { (to < FIELDS).then_some(to % 6 / 2) }
/// A dump behind the line, not a depot.
fn dump(to: usize) -> bool { to < FIELDS && to % 2 == 1 }
pub fn place(to: usize) -> String { match front(to) { Some(k) => format!("{} {}", here().fronts[k].0, if dump(to) { match (here().map == 1, red(to)) { _ if here().year < 1952 => "dump", (true, false) => "firebase", (true, _) => "staging area", _ => "forward base" } } else { "depot" }), None => here().bases[to - FIELDS].name.into() } }
/// A way by sea between two points, round the islands, or nothing if there is none.
fn sail(l: &Land, sea: &[bool], a: Vec2, b: Vec2) -> Option<Vec<Vec2>> {
    let step = here().edge / GRID as f32; let n = GRID * 2 + 1; let at = |c: usize| here().mid + (vec2((c % n) as f32, (c / n) as f32) - GRID as f32) * step; let cell = |p: Vec2| { let q = ((p - here().mid) / step + GRID as f32).round(); let mut v: Vec<usize> = (0..49).map(|k| (q.x as isize + k % 7 - 3, q.y as isize + k / 7 - 3)).filter(|c| c.0 >= 0 && c.1 >= 0 && c.0 < n as isize && c.1 < n as isize).map(|c| c.0 as usize + c.1 as usize * n).filter(|c| sea[*c]).collect(); v.sort_by(|a, b| at(*a).distance(p).total_cmp(&at(*b).distance(p))); v.iter().copied().find(|c| clear(l, at(*c), p, true)).or(v.first().copied()) };
    let (from, to) = (cell(a)?, cell(b)?); let mut back = vec![usize::MAX; n * n]; back[to] = to; let mut line = std::collections::VecDeque::from([to]);
    while let Some(c) = line.pop_front() { if c == from { break } for d in [1, -1, n as isize, -(n as isize), n as isize + 1, n as isize - 1, 1 - n as isize, -1 - n as isize] { let q = c as isize + d; if q < 0 || q >= (n * n) as isize || (q as usize % n).abs_diff(c % n) > 1 { continue } let q = q as usize; if sea[q] && back[q] == usize::MAX && [0.25, 0.5, 0.75].iter().all(|t| { let p = at(c).lerp(at(q), *t); l.sea(p.x, p.y) }) { back[q] = c; line.push_back(q) } } }
    if back[from] == usize::MAX { return None } let mut all = vec![a]; let mut c = from; while c != to { all.push(at(c)); c = back[c] } all.extend([at(to), b]);
    // cut the corners where there is water between them
    let mut v = vec![all[0]]; let mut i = 0; while i + 1 < all.len() { let k = (i + 1..all.len()).rev().find(|k| clear(l, all[i], all[*k], true)).unwrap_or(i + 1); v.push(all[k]); i = k } Some(v)
}
const GRID: usize = 110;
/// How the places that do not depend on the front are supplied, worked out once for each war, by what each country had: rail in England, France and North Vietnam, coasters, landing ships over the Strait, barges and destroyers in the Solomons, and roads for the rest.
fn trips() -> &'static Vec<(Means, Vec<Vec2>)> {
    static T: [OnceLock<Vec<(Means, Vec<Vec2>)>>; WORLDS.len()] = [const { OnceLock::new() }; WORLDS.len()];
    T[WORLDS.iter().position(|w| w.id == here().id).unwrap()].get_or_init(|| { let (l, w) = (country(), here()); let n = GRID * 2 + 1; let step = w.edge / GRID as f32; let sea: Vec<bool> = (0..n * n).map(|c| { let p = w.mid + (vec2((c % n) as f32, (c / n) as f32) - GRID as f32) * step; l.sea(p.x, p.y) }).collect(); (0..FIELDS + w.bases.len()).map(|to| {
        let red = red(to); let base = to.checked_sub(FIELDS); let p = base.map_or_else(|| rear(to), |b| yard(b, 0)); let town = |k: usize| w.cities[k].at; let own = |q: Vec2| w.bases.iter().min_by(|a, b| a.at.distance(q).total_cmp(&b.at.distance(q))).is_some_and(|b| b.ours != red); let k = to % 6 / 2;
        // by sea: from where, and with what
        let ship = match (w.map, red, base) {
            (0, true, None) => Some((Means::Ship, w.at([119.75, 118.95, 118.95][k], [25.35, 24.70, 24.70][k]))), (0, false, Some(5)) => Some((Means::Ship, w.at(121.80, 25.22))), (0, false, Some(6 | 7)) => Some((Means::Ship, w.at(120.20, 22.55))),
            (1, false, Some(0)) => Some((Means::Ship, w.at(109.2, 16.6))), (1, false, Some(1)) => Some((Means::Ship, w.at(108.25, 16.20))),
            // barges and landing ships before the ice, and cutters round Alaska
            // Kotzebue Sound is frozen, and no ship lies safely off Wales
            (16, _, None) if k == 1 => None, (16, true, None) => Some((Means::Ship, w.at(-173.30, 64.24))), (16, true, Some(b)) if b != 16 => Some((Means::Ship, w.at(-182.1, 64.55))), (16, false, None) => Some((Means::Ship, w.at(-166.8, 59.6))), (16, false, Some(b)) if b != 1 && b != 4 => Some((Means::Ship, w.at(-166.8, 59.6))),
            (10, false, None | Some(0)) => Some((Means::Ship, w.at(-58.0, -50.95))), (10, true, Some(2)) => Some((Means::Ship, w.at(-60.20, -52.25))),
            (11, false, None | Some(2)) => Some((Means::Ship, w.at(131.90, 31.10))), (11, false, Some(0)) => Some((Means::Ship, w.at(127.30, 25.95))), (11, false, Some(1)) => Some((Means::Ship, w.at(127.45, 26.95))), (11, true, Some(14)) => Some((Means::Barge, w.at(132.62, 34.02))), (11, true, Some(15)) => Some((Means::Ship, w.at(135.20, 34.40))),
            (9, false, Some(0)) => Some((Means::Ship, w.at(-173.5, 27.3))),
            (2, true, None) => Some((Means::Barge, town(15))), (2, false, None) => Some((Means::Ship, town(5))), (2, false, Some(4 | 5)) => Some((Means::Ship, w.at(160.7, -10.2))), (2, false, _) => Some((Means::Ship, town(6))), (2, _, Some(6..=9)) => Some((Means::Ship, town(8))), (2, _, Some(13)) => Some((Means::Barge, town(8))), (2, ..) => Some((Means::Ship, w.at(153.9, -3.3))),
            // everything heavy comes to North Norway by sea, and the landing at Malangen lives by it
            (4, false, None) => Some((Means::Ship, w.at(13.75, 66.95))), (4, false, Some(3 | 4)) => Some((Means::Ship, w.at(13.75, 66.95))), (4, true, None) if k == 2 => Some((Means::Ship, w.at(33.80, 69.50))), (4, true, Some(8)) => Some((Means::Ship, w.at(33.80, 69.50))),
            // Bahrain is an island, and the ports of the east coast took in what a whole army needs
            (8, false, Some(2..=4)) => Some((Means::Ship, w.at(50.95, 27.75))),
            (5, false, Some(6)) => Some((Means::Ship, w.at(129.55, 35.30))), (5, false, Some(4 | 8)) if (w.year == 1951) == (base == Some(4)) => Some((Means::Ship, w.at(129.55, 35.10))), (5, false, None) if k == 2 && w.modern() => Some((Means::Ship, w.at(129.55, 35.30))),
            // the island lives on what the convoys and the fast minelayers bring; Africa on what gets past it
            (13, false, _) => Some((Means::Ship, w.at(16.9, 35.15))), (13, true, None) => Some((Means::Ship, w.at(15.60, 37.70))), (13, true, Some(14..=17)) => Some((Means::Ship, w.at(15.60, 37.70))), (13, true, Some(11 | 12)) => Some((Means::Ship, w.at(12.40, 37.75))),
            (3, false, Some(2 | 8)) if w.year == 1940 => Some((Means::Ship, w.at(1.60, 51.42))), (3, true, None) if w.year == 1940 => Some((Means::Barge, w.at([1.80, 1.52, 1.05][k], [50.99, 50.74, 49.98][k]))), (3, false, None) if w.year == 1944 => Some((Means::Ship, w.at(-1.20, 50.62))), _ => None };
        // the artificial harbours and beaches lie in front of the towns, not in the rivers behind them
        let goal = if w.year == 1944 && to < FIELDS { w.at([-0.87, -0.55, -0.30][k], [49.40, 49.37, 49.33][k]) } else if w.cold() && base.is_none() && k == 2 { if red { w.harbour } else { w.at(17.05, 68.98) } } else { p };      // Finnsnes is served from the outer coast: the enemy has the fjord
        if let Some((m, from)) = ship { if let Some(way) = sail(l, &sea, wet(from), wet(goal)) { return (m, way) } }
        // by rail to the nearest station
        if !(w.year == 1944 && matches!(base, Some(9..=11))) { if let Some(near) = stations(red).filter(|t| *t != stations(red).start).min_by(|a, b| TOWNS[*a].distance(p).total_cmp(&TOWNS[*b].distance(p))) { if TOWNS[near].distance(p) < 45000. { return (Means::Train, rail(if red && w.year == 1940 { 26 } else if red && w.map == 3 { 20 } else { stations(red).start }, near)) } } }
        let most = if (w.map == 1 || w.kor()) && red || w.snowy() { 110000. } else { 60000. }; let land = w.cities.iter().map(|c| c.at).chain(w.depots.iter().map(|d| d.1)).filter(|q| (8000. ..most).contains(&q.distance(p)) && own(*q) && clear(l, *q, p, false)).max_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
        if let Some(q) = land { return (Means::Truck, vec![dry(q), p]) }
        let back = w.bases.iter().filter(|b| b.ours != red).map(|b| b.at).max_by(|a, b| a.distance(p).min(150000.).total_cmp(&b.distance(p).min(150000.))).unwrap_or(p); (Means::Air, vec![back, p])
    }).collect() })
}
/// The nearest open ground to a point, out of the streets and the woods, where a store can be laid out; at most six kilometres off, or sixteen in the jungle.
fn field(p: Vec2) -> Vec2 {
    // asked for at every step of the war, so each square of 200 m is searched only once
    thread_local! { static KNOWN: std::cell::RefCell<std::collections::HashMap<(usize, (i32, i32)), Vec2>> = Default::default() }
    let c = (p / 200.).round().as_ivec2(); let key = (here().map, (c.x, c.y)); if let Some(q) = KNOWN.with_borrow(|k| k.get(&key).copied()) { return q } let q = open_ground(c.as_vec2() * 200.); KNOWN.with_borrow_mut(|k| k.insert(key, q)); q
}
fn open_ground(p: Vec2) -> Vec2 { let l = country(); let good = |q: Vec2| [vec2(0., 0.), vec2(180., 60.), vec2(80., 140.), vec2(-260., 180.)].iter().all(|o| { let q = q + *o; let (_, wood, shore) = l.look(q.x, q.y); shore > 30. && wood == 0. && l.town(q.x, q.y) < 0.3 }); for r in 0..if here().pac() { 40 } else { 15 } { for a in 0..12 { let q = p + Vec2::from_angle(a as f32 * 0.5236) * r as f32 * 400.; if good(q) { return q } } } dry(p) }
/// Where a front's depot lies: beside the town, or the beach, that its side comes from.
fn rear(to: usize) -> Vec2 { let (_, beach, city) = here().fronts[to % 6 / 2]; let city = here().cities[city].at; let (a, b) = if to >= 6 { (beach, city) } else { (city, beach) }; field(a + (b - a).normalize_or(Vec2::X).perp() * 1800.) }
/// The stores of an airfield, behind the hangars; `n` numbers the stacks.
fn yard(base: usize, n: usize) -> Vec2 { here().bases[base].world(470. + (n % 3) as f32 * 55., 380. + (n / 3) as f32 * 60.).truncate() }

impl War {
/// A new war, and one saved before there was supply, starts with full stores and with loads already on every road.
    pub(crate) fn stocked(&mut self) { if self.down.len() != here().bridges.len() { self.down = vec![0.; here().bridges.len()] } let n = FIELDS + here().bases.len(); if self.stores.len() == n { return }
        (self.stores, self.hauls) = (vec![[70.; 3]; n], vec![]); self.haul(0.); for i in 0..self.hauls.len() { let long = length(&self.way(self.hauls[i].to)); let h = &mut self.hauls[i]; h.rest = 0.; h.gone = long * (i as f32 * 0.618).fract() * 0.9 } }
    /// Where a depot, a dump or an airfield's stores are now. The dumps move with the front.
    pub fn spot(&self, to: usize) -> Vec2 { if to >= FIELDS { return yard(to - FIELDS, 0) } if !dump(to) { return rear(to) } let k = to % 6 / 2; let (_, beach, city) = here().fronts[k]; let back = if to >= 6 { beach } else { here().cities[city].at }; let l = self.line(k); let d = back - l; field(l + d.clamp_length_max((d.length() * 0.5).min(5500.)) + d.normalize_or(Vec2::X).perp() * 700.) }
    /// Whether anyone still sends things there.
    pub fn fed(&self, to: usize) -> bool { front(to).is_none_or(|k| !self.quiet() && self.fronts[k].pla > 0. && self.fronts[k].line < 1.) }
    pub fn means(to: usize) -> Means { if dump(to) { if matches!(here().map, 1 | 16) && !red(to) { Means::Helo } else { Means::Truck } } else { trips()[to].0 } }
    /// What people call the traffic to a place.
    pub fn called(to: usize) -> &'static str { let w = here(); match (Self::means(to), red(to)) { (Means::Truck, true) if w.map == 1 => "Trail convoy", (Means::Truck, _) => "Truck convoy", (Means::Train, _) => "Supply train", (Means::Ship, true) if w.pac() => if matches!(to.saturating_sub(FIELDS), 6..=9) { "Tokyo Express" } else { "Convoy from Truk" }, (Means::Ship, false) if w.pac() => "Landing ships", (Means::Ship, true) if w.map == 0 => "Strait convoy", (Means::Ship, _) if w.year == 1944 => "Beach convoy", (Means::Ship, _) => "Coastal convoy", (Means::Barge, _) => "Barges", (Means::Air, _) => "Airlift", (Means::Helo, _) => "Helicopters" } }
    /// Metres a second: destroyers carry the Tokyo Express, and the ships that cross the Taiwan Strait are quicker than coasters.
    pub fn speed(to: usize) -> f32 { match (Self::means(to), red(to), here().map) { (Means::Ship, true, 2) => 14., (Means::Ship, _, 0) => 10., (m, ..) => m.of().0 } }
    /// The same with the weather in it: in the Arctic every road is ice, and in a snowfall the lorries crawl and transports wait for a gap.
    pub fn pace(&self, to: usize) -> f32 { let snow = here().snowy() && self.sky().rain > 0.; Self::speed(to) * match Self::means(to) { Means::Truck if here().cold() => if snow { 0.4 } else { 0.8 }, Means::Air if snow => 0.5, _ => 1. } }
    /// Whoever has lost the sky moves by night: the Ho Chi Minh trail and the Japanese in the Solomons always, German lorries in 1944 too. By day lorries stand under the trees and boats do not set out, unless the troops are running short.
    fn hides(&self, to: usize) -> bool { let w = here(); let who = red(to) && (w.map == 1 || w.pac() || matches!(w.year, 1944 | 1945 | 1951)) && (Self::means(to) == Means::Truck || w.map == 1 || w.pac()); let hour = self.minute() / 60. % 24.; who && (6. ..19.).contains(&hour) && self.stock(to).iter().all(|s| *s >= 45.) }
    /// Whether a haul stands still at this moment.
    pub fn waits(&self, h: &Haul) -> bool { h.rest > 0. || self.hides(h.to) && (h.gone == 0. || matches!(Self::means(h.to), Means::Truck | Means::Train)) }
    pub fn way(&self, to: usize) -> Vec<Vec2> { if dump(to) { let (a, b) = (self.spot(to - 1), self.spot(to)); vec![if here().map == 6 { dry(b + (a - b).clamp_length_max(90000.)) } else { a }, b] } else      /* in Germany the railway goes on to a railhead behind the front */ { trips()[to].1.clone() } }
    pub fn stock(&self, to: usize) -> Stock { self.stores.get(to).copied().unwrap_or([80.; 3]) }
    /// How well a place can work with what it has of one good: 1 with a third of a full store or more, and 0.3 with nothing.
    pub fn ration(&self, to: usize, good: usize) -> f32 { 0.3 + 0.7 * (self.stock(to)[good] / 35.).clamp(0., 1.) }
    /// What an airfield can still send up.
    pub fn sends(&self, base: usize) -> f32 { self.ration(FIELDS + base, FUEL).min(self.ration(FIELDS + base, AMMO)) }
    /// The troops at a front, the defenders' or the attackers'.
    pub fn troops(&self, k: usize, red: bool, good: usize) -> f32 { self.ration(red as usize * 6 + k * 2 + 1, good) }
    /// Everything on the roads, rails and water goes on for `h` hours, arrives, is used up, and sets out again.
    pub fn haul(&mut self, h: f32) {
        self.stocked(); for d in &mut self.down { *d = (*d - h).max(0.) } let broken = self.down.iter().filter(|d| **d > 0.).count().min(3) as f32;
        for mut q in std::mem::take(&mut self.hauls) {
            if !self.fed(q.to) || q.left <= 0.02 { continue } if q.rest > 0. { q.rest -= h; self.hauls.push(q); continue } if self.waits(&q) { self.hauls.push(q); continue }
            // with bridges down the enemy's loads go the long way round
            q.gone += self.pace(q.to) * 3600. * h / if red(q.to) && Self::means(q.to) != Means::Air { 1. + 0.35 * broken } else { 1. };
            if q.gone < length(&self.way(q.to)) { self.hauls.push(q) } else { for g in 0..3 { let s = &mut self.stores[q.to][g]; *s = (*s + q.load[g] * q.left).min(100.) } }
        }
        for to in 0..self.stores.len() {
            if !self.fed(to) { continue } let was = self.stock(to); if dump(to) || to >= FIELDS { let use_up = if dump(to) { [4., 5., 3.] } else { [1.3, 1.3, 0.8] }; for g in 0..3 { self.stores[to][g] = (self.stores[to][g] - use_up[g] * h).max(0.) } }
            if dump(to) { let now = self.stock(to); for (g, what) in ["fuel", "ammunition"].into_iter().enumerate() { if was[g] >= 15. && now[g] < 15. { let k = to % 6 / 2; let who = if red(to) == self.red { "Our troops" } else { "The enemy" }; self.tell(format!("{who} at {} {} short of {what}.", here().fronts[k].0, if red(to) == self.red { "are" } else { "is" })) } } }
            let out = self.hauls.iter().filter(|q| q.to == to).count(); if out > 1 || out == 1 && !(dump(to) && self.spot(to).distance(self.spot(to - 1)) > 80000.) { continue }      // a second convoy where the road is long
            // a longer way takes more vehicles
            let most = Self::means(to).of().2 * (1. + length(&self.way(to)) / Self::speed(to) / 7200.); let mut load = [most; 3]; if dump(to) { for g in 0..3 { load[g] = most.min(self.stores[to - 1][g]).min(115. - self.stores[to][g]); self.stores[to - 1][g] -= load[g] } } else if to < FIELDS { let k = if red(to) { self.ships / 26. } else if here().west() { self.fleet / 100. } else { 1. }; load = [most * (0.3 + 0.7 * k.clamp(0., 1.)); 3] }
            // what each country was short of: petrol in Germany in 1944 and on the trail, parts in the Solomons
            if red(to) { match here().year { 1944 | 1945 | 1966 | 1972 => load[FUEL] *= 0.8, 1943 => load[PARTS] *= 0.8, _ => {} } }
            self.sent = self.sent.wrapping_add(1); self.hauls.push(Haul { id: self.sent, to, load, left: 1., gone: 0., rest: 2. });
        }
    }
    /// A bridge has come down. It takes ten hours to mend.
    pub fn broke(&mut self, p: Vec2) { self.stocked(); if let Some(k) = (0..self.down.len()).min_by(|a, b| here().bridges[*a].1.distance(p).total_cmp(&here().bridges[*b].1.distance(p))) { self.down[k] = 10. } }
    /// Something that carried or held supplies was destroyed.
    pub fn toll(&mut self, q: &Target) { self.stocked(); match q.cargo { None => {}
        Some(Cargo::Haul(id)) => if let Some(h) = self.hauls.iter_mut().find(|h| h.id == id) { h.left -= 1. / Self::means(h.to).of().1 as f32; if matches!(q.kind, Kind::Loco | Kind::Engine) { h.rest = h.rest.max(6.) } if h.left <= 0.02 { let to = h.to; let s = format!("{} for {}: nothing came through.", Self::called(to), place(to)); self.tell(s) } }
        Some(Cargo::Lies(to, good)) => if let Some(s) = self.stores.get_mut(to) { s[good] = (s[good] - HEAP).max(0.) } } }
    /// A transport aircraft was shot down, with what it carried.
    pub fn airlift(&mut self, side: bool) { if let Some(h) = self.hauls.iter_mut().find(|h| red(h.to) == side && Self::means(h.to) == Means::Air) { h.left = 0. } }
    /// What a flight that nobody watched did to the other side's supply; `share` as in `count`.
    pub fn cut(&mut self, t: &Task, share: f32) {
        self.stocked(); let foe = !t.red; let first = foe as usize * 6 + t.front * 2;
        match t.duty { Duty::Bridge => if share > 0.9 { self.broke(t.at()) },
            Duty::Column | Duty::Ships => { let sea = t.duty == Duty::Ships; if let Some(h) = self.hauls.iter_mut().filter(|h| red(h.to) == foe && sea == matches!(Self::means(h.to), Means::Ship | Means::Barge)).min_by_key(|h| (h.to != first + 1, h.to != first)) { h.left = (h.left - 0.7 * share).max(0.) } }
            Duty::Strike => { let to = here().bases.iter().position(|b| b.at.distance(t.at()) < 100.).map_or_else(|| if self.spot(first).distance(t.at()) < self.spot(first + 1).distance(t.at()) { first } else { first + 1 }, |b| FIELDS + b); if red(to) == foe { for s in &mut self.stores[to] { *s *= 1. - 0.6 * share } } } _ => {} }
    }
    /// Why an airfield cannot give a pilot this load, if it cannot. A light one is always there.
    pub fn short(&self, base: usize, load: &crate::sim::Load) -> Option<&'static str> { if self.barred(base) { return Some(if here().falk() { "The strip at San Carlos is not laid yet. Start from a carrier." } else if here().japan() { "Nobody has landed at Shibushi yet. Start from Okinawa or a carrier." } else { "That airfield belongs to a country that keeps out of the war. Choose another base." }) } let s = self.stock(FIELDS + base); if s[AMMO] < 10. && crate::sim::weight(load, 0) > 700. { Some("The bomb dump there is empty until a convoy comes in. Take a light load, or another base.") } else { None } }
    /// Every place that is supplied: its name, whether it is the attackers', what it holds, and what is coming.
    pub fn ledger(&self) -> Vec<(String, bool, Stock, String)> { (0..self.stores.len()).filter(|to| self.fed(*to)).map(|to| { let long = length(&self.way(to)); (place(to), red(to), self.stock(to), self.hauls.iter().find(|h| h.to == to).map_or(String::new(), |h| { let left = (long - h.gone).max(0.); let what = Self::called(to); if h.rest > 0. && h.gone == 0. { format!("{what} loading") } else if h.rest > 0. { format!("{what} stopped, {:.0} km away", left / 1000.) } else if self.waits(h) { format!("{what} waits for dark") } else { format!("{what} {:.0} km away{}", left / 1000., if h.left < 0.99 { format!(", {:.0}% left", h.left * 100.) } else { String::new() }) } })) }).collect() }
    /// The stretch of a haul that is worth a flight: which of them, where it will be about, and what to call it.
    pub fn quarry(&self, foe: bool, r: f32) -> Option<(&Haul, Vec2, String)> { let v: Vec<&Haul> = self.hauls.iter().filter(|h| red(h.to) == foe && h.rest <= 0. && matches!(Self::means(h.to), Means::Truck | Means::Train) && length(&self.way(h.to)) - h.gone > 22000. && { let p = along(&self.way(h.to), h.gone).0; !country().sea(p.x, p.y) }).collect(); let h = *v.get((r * v.len() as f32) as usize)?; let p = along(&self.way(h.to), h.gone).0; Some((h, p, format!("{} to {}", Self::called(h.to), place(h.to).trim_end_matches(" depot")))) }
}
/// How much of a good one stack on the ground stands for.
const HEAP: f32 = 34.;

impl Fight {
    /// Set out what the war has on its way and in store, and take away what has arrived. Called again and again; it only does what is new.
    pub fn supply(&mut self, w: &War) {
        if self.role == Role::Guest { return } let gone: Vec<u32> = self.hauls.iter().copied().filter(|id| !w.hauls.iter().any(|h| h.id == *id)).collect();
        if !gone.is_empty() { self.hauls.retain(|id| !gone.contains(id)); for q in &mut self.targets { if let Some(Cargo::Haul(id)) = q.cargo { if gone.contains(&id) && q.hp > 0. { q.drive = 0.; if !q.must { (q.hp, q.gone) = (0., true) } } } } }
        for h in &w.hauls { if h.gone == 0. && w.waits(h) || self.hauls.contains(&h.id) { continue } self.hauls.push(h.id); self.roll_out(w, h) }
        for q in self.targets.iter_mut().filter(|q| q.hp > 0. && !q.way.is_empty()) { if let Some(Cargo::Haul(id)) = q.cargo { if let Some(h) = w.hauls.iter().find(|h| h.id == id) { q.drive = if w.waits(h) { 0. } else { w.pace(h.to) } } } }
        // shortcut: what arrives later is not added to the stacks until the world is set out anew, every three hours of the war
        if self.stored || w.stores.is_empty() { return } self.stored = true;
        for (to, s) in w.stores.iter().enumerate() { if !w.fed(to) { continue } let p = w.spot(to); for g in 0..3 { for i in 0..(s[g] / HEAP).ceil() as usize { let q = if to >= FIELDS { yard(to - FIELDS, g * 3 + i) } else { p + vec2(g as f32 * 75., i as f32 * 48.) }; if self.land.sea(q.x, q.y) { continue }
            let kind = match (g, red(to)) { (FUEL, true) => Kind::Fuel, (FUEL, _) => Kind::Depot, (AMMO, true) => Kind::Ammo, (AMMO, _) => Kind::Stack, (_, true) => Kind::Shed, _ => Kind::Hangar }; let mut t = Target::new(self.land, q.x, q.y, kind, false); t.hp = 60.; t.cargo = Some(Cargo::Lies(to, g)); self.targets.push(t) } }
            if to < FIELDS && here().map != 1 { let q = dry(p + vec2(-260., 180.)); self.targets.push(Target::new(self.land, q.x, q.y, if red(to) { Kind::Launcher } else { Kind::Hawk }, false)) } else if to < FIELDS { let q = dry(p + vec2(-260., 180.)); self.targets.push(Target::new(self.land, q.x, q.y, if red(to) { Kind::Flak } else { Kind::Hawk }, false)) } }
        for (k, _) in w.down.iter().enumerate().filter(|d| *d.1 > 0.) { let (_, p, heading) = here().bridges[k]; let mut t = Target::new(self.land, p.x, p.y, Kind::Bridge, false); (t.heading, t.hp, t.gone, t.cargo) = (heading, 0., true, Some(Cargo::Lies(usize::MAX, 0))); self.targets.push(t) }
    }
    /// The vehicles of one haul, nose to tail on its way.
    fn roll_out(&mut self, w: &War, h: &Haul) {
        let (means, way, foe) = (War::means(h.to), w.way(h.to), red(h.to)); let n = means.of().1; let alive = (h.left * n as f32).round() as usize; let gap = match means { Means::Air => return, Means::Truck => 65., Means::Train => 13.5, Means::Ship => 1500., Means::Barge => 160., Means::Helo => 220. };
        for i in 0..alive { let (p, ahead) = along(&way, h.gone - i as f32 * gap); let first = ahead.first().copied().unwrap_or(p + Vec2::X); let d = (first - p).normalize_or(Vec2::X); let p = p - d * if h.gone < i as f32 * gap { i as f32 * gap - h.gone } else { 0. };
            let kind = match (means, foe) { (Means::Truck, true) => if i == 3 && here().map == 1 { Kind::Flak } else { Kind::Truck }, (Means::Truck, _) => Kind::Lorry, (Means::Helo, _) => Kind::Jolly, (Means::Train, false) => if i == 0 { Kind::Engine } else { Kind::Goods }, (Means::Train, _) => if i == 0 { Kind::Loco } else if i + 1 == alive { Kind::Flatcar } else { Kind::Wagon }, (Means::Barge, _) => Kind::Junk, (_, true) if here().pac() => if i == 1 { Kind::Landing } else { Kind::Destroyer }, (_, true) => if here().map == 1 { Kind::Junk } else { Kind::Landing }, _ => Kind::Amphib };
            let mut t = Target::new(self.land, p.x, p.y, kind, false); if matches!(kind, Kind::Wagon | Kind::Goods) { t.eye = i } if means == Means::Train { t.pos = self.land.ground(p.x, p.y) } if kind.ship() { t.pos = p.extend(0.) } (t.drive, t.heading, t.cargo) = (if w.waits(h) { 0. } else { w.pace(h.to) }, d.x.atan2(d.y).to_degrees(), Some(Cargo::Haul(h.id))); t.way = ahead; t.way.reverse(); self.targets.push(t) }
    }
    /// Tell the war what became of its supplies.
    pub fn tolls(&mut self, w: &mut War) { for q in self.targets.iter_mut().filter(|q| q.cargo.is_some() && q.hp <= 0. && !q.gone && !q.counted) { q.counted = true; w.toll(q) } }
    /// The same for the stacks of a depot, a dump or an airfield.
    pub(crate) fn stacks(&mut self, p: Vec2, by: bool) -> Vec<Target> { let at = here().bases.iter().position(|b| b.at.distance(p) < 100.).map(|b| FIELDS + b); self.targets.iter_mut().filter(|q| q.hp > 0. && !q.must && q.kind.blue() == by && matches!(q.cargo, Some(Cargo::Lies(to, _)) if at.map_or(q.pos.truncate().distance(p) < 900., |a| a == to))).map(|q| { let mut t = q.clone(); t.must = true; (q.hp, q.gone) = (0., true); t }).collect() }
    /// The vehicles near a point that carry the other side's supplies, taken out of the world to be set out again as a task.
    pub(crate) fn seize(&mut self, p: Vec2, foe: bool) -> Vec<Target> { let near = |q: &Target| q.hp > 0. && !q.must && q.kind.blue() != foe && !q.kind.ship() && matches!(q.cargo, Some(Cargo::Haul(_))); let Some(id) = self.targets.iter().filter(|q| near(q) && q.pos.truncate().distance(p) < 6000.).min_by(|a, b| a.pos.truncate().distance(p).total_cmp(&b.pos.truncate().distance(p))).map(|q| q.cargo) else { return vec![] };
        self.targets.iter_mut().filter(|q| q.cargo == id && q.hp > 0.).map(|q| { let mut t = q.clone(); t.must = true; (q.hp, q.gone) = (0., true); t }).collect() }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::go;
    /// Every place in every war is supplied by something that can get there, and an undisturbed war never runs short.
    #[test] fn supply_reaches_every_place() { for w in crate::land::wars() { go(w.id); let l = country(); let mut war = War::new(9, 1); let under = war.hauls.iter().filter(|h| h.gone > 0.).count(); assert!(war.stores.len() == FIELDS + here().bases.len() && (w.id == "midway42" || under > if w.id == "falklands82" { 2 } else { 6 }), "{}: {under} on the way, {} stores", w.id, war.stores.len()); let mut old = war.clone(); (old.stores, old.hauls) = (vec![], vec![]); old.pass(1.); assert!(old.stores == war.stores); for to in 0..war.stores.len() { if !war.fed(to) { continue } let (m, way) = (War::means(to), war.way(to)); println!("{} {} {:28} {:16} {:4.0} km", w.id, if red(to) { 'R' } else { 'B' }, place(to), War::called(to), length(&way) / 1000.); assert!(way.len() > 1 && length(&way) > 300., "{} {}", w.id, place(to)); let p = war.spot(to); assert!(!l.sea(p.x, p.y), "{} {} is in the water", w.id, place(to)); if matches!(m, Means::Ship | Means::Barge) { let dry: usize = way.windows(2).map(|s| (0..=40).filter(|i| { let p = s[0].lerp(s[1], *i as f32 / 40.); !l.sea(p.x, p.y) }).count()).sum(); assert!(dry < 6, "{} {}: a ship on land, {dry}", w.id, place(to)); } }
        // trains cross rivers and lakes, but no bays
        for (a, b) in rails() { let mut wet = 0; for i in 0..=(a.distance(b) / 100.) as usize { let p = a + (b - a).normalize() * i as f32 * 100.; wet = if l.sea(p.x, p.y) { wet + 1 } else { 0 }; assert!(wet < 30, "{}: a train at sea near {p}, between {a} and {b}", w.id) } }
        for i in 0..600 { war.hour = i / 6; war.haul(1. / 6.); } let bad: Vec<String> = (0..war.stores.len()).filter(|to| war.fed(*to) && (*to >= FIELDS || dump(*to)) && war.stock(*to).iter().any(|s| *s <= 35.))      /* a depot only passes things on */.map(|to| format!("{} {:?}", place(to), war.stock(to))).collect(); println!("{} short: {bad:?}", w.id); assert!(bad.is_empty()); } go("taiwan") }
    /// What is destroyed on the way does not arrive, and a front without deliveries can neither fight nor move.
    #[test] fn what_burns_never_arrives() { go("taiwan"); let mut w = War::new(9, 1); for _ in 0..180 { w.haul(1. / 6.); w.hauls.retain(|h| h.to != 7) } assert!(w.stock(7)[AMMO] == 0. && w.troops(0, true, AMMO) < 0.31 && w.troops(0, false, AMMO) == 1., "{:?}", w.stock(7));
        let feel = |cut: bool| { let mut w = War::new(9, 1); for _ in 0..48 { w.pass(3600.); if cut { for h in w.hauls.iter_mut().filter(|h| red(h.to) && h.to < FIELDS) { h.left = 0. } } } w.fronts.iter().map(|f| f.pla - f.roc).sum::<f32>() }; let (a, b) = (feel(false), feel(true)); println!("strength of the attack after two days: {a:.0} with supply, {b:.0} without"); assert!(b < a - 12., "{a} {b}") }
    /// In flight: the vehicles are there, follow their road, stop when the engine is hit, and what is shot up is missing from the war at once.
    #[test] fn hauls_drive_and_can_be_hit() { use crate::sim::Ctl; for id in ["normandy44", "taiwan", "britain40", "vietnam72", "arctic75", "germany45", "gulf91", "kursk43", "europe85"] { go(id); let mut w = War::new(9, 1); w.hour = 21; for _ in 0..30 { w.haul(1. / 6.) } let mut f = Fight::front(&w, 5); f.jets[0].dead = true; let part = |f: &Fight| (0..f.targets.len()).filter(|k| matches!(f.targets[*k].cargo, Some(Cargo::Haul(_))) && f.targets[*k].drive > 0.).collect::<Vec<_>>(); let all = part(&f); assert!(all.len() > 8, "{id}: {}", all.len()); let was: Vec<Vec2> = all.iter().map(|k| f.targets[*k].pos.truncate()).collect();
        for _ in 0..600 { f.step(Ctl::default(), 0.1) } let moved = all.iter().zip(&was).filter(|(k, p)| f.targets[**k].pos.truncate().distance(**p) > 150.).count(); println!("{id}: {moved} of {} vehicles moved", all.len()); assert!(moved * 10 >= all.len() * 8, "{id}: only {moved} of {}", all.len());
        let k = all.into_iter().find(|k| f.targets[*k].hp > 0. && f.targets[*k].kind == if id == "normandy44" { Kind::Loco } else { f.targets[*k].kind }).unwrap(); let Some(Cargo::Haul(n)) = f.targets[k].cargo else { panic!() }; f.targets[k].hp = 0.; f.step(Ctl::default(), 0.1); f.muster(&mut w); f.muster(&mut w); let h = w.hauls.iter().find(|h| h.id == n).unwrap(); assert!((h.left - (1. - 1. / War::means(h.to).of().1 as f32)).abs() < 0.01, "{id}: {}", h.left);
        if id == "normandy44" { assert!(h.rest >= 6. && f.targets.iter().filter(|q| q.hp > 0. && q.cargo == Some(Cargo::Haul(n))).all(|q| q.drive == 0.)) }
        let d = f.targets.iter().position(|q| q.cargo == Some(Cargo::Lies(FIELDS, FUEL))).unwrap(); let was = w.stock(FIELDS)[FUEL]; f.targets[d].hp = 0.; f.muster(&mut w); assert!(w.stock(FIELDS)[FUEL] < was - 20.) } go("taiwan") }
}

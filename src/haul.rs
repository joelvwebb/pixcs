//! The big aircraft behind the front: radar aircraft that watch the whole strait for their side, and transports that carry its supplies.
//! They keep to a timetable. Where one is follows from the clock alone, so a restarted server or a new flight finds them where they should be. They can be shot down.
use crate::land::here;
use crate::{deck::Deck, land::{Base, RUNWAY}, sim::{Arm, Bomb, Fight, Jet, Kind, Mission, Role, FT, G, NM}};
use macroquad::math::{vec2, Vec2, Vec3, Vec3Swizzles};

/// Engines with propellers: how far forward, and right on both sides, how high, and the size of the disc in metres.
type Props = (&'static [(f32, f32, f32)], f32);
pub struct Big { pub name: &'static str, pub model: &'static str, pub red: bool, pub radar: bool, /// Middle of the fuselage above the ground when it stands on its wheels.
    sits: f32, speed: f32, high: f32, pub props: Props }
const NO: Props = (&[], 0.);
const C130: Props = (&[(6.7, 4.9, 1.9), (6.7, 10.1, 1.9)], 2.05); const AN26: Props = (&[(6., 3.9, 1.3)], 1.95);
const fn big(name: &'static str, model: &'static str, red: bool, radar: bool, sits: f32, speed: f32, high: f32, props: Props) -> Big { Big { name, model, red, radar, sits, speed, high, props } }
/// The row of one of these goes over the network, so new ones go at the end.
pub const BIGS: [Big; 56] = [big("E-2C", "e2", false, true, 1., 135., 7600., (&[(4., 3.3, 0.75)], 2.05)), big("E-3", "e3", false, true, 3.2, 185., 9000., NO), big("C-130", "c130", false, false, 2.1, 150., 6200., C130), big("C-17", "c17", false, false, 2.9, 200., 7800., NO),
    big("KJ-2000", "kj2000", true, true, 2.5, 185., 9000., NO), big("Y-7", "an26", true, false, 1.3, 125., 4800., AN26), big("Il-76", "il76", true, false, 2.5, 195., 7600., NO),
    big("E-2B", "e2", false, true, 1., 135., 7600., (&[(4., 3.3, 0.75)], 2.05)), big("An-24", "an26", true, false, 1.3, 125., 4800., AN26), big("B-52", "b52", false, false, 3., 230., 9500., NO),
    big("PBY-5A", "pby", false, false, 2.6, 60., 1500., (&[(3.25, 2.15, 2.62)], 1.8)), big("B-25D", "b25", false, false, 1.9, 100., 3500., (&[(3.8, 2.75, 0.)], 1.8)), big("G4M Betty", "betty", true, false, 2.1, 95., 3500., (&[(3.95, 3.25, -0.1)], 1.7)),
    big("He 111H", "he111", true, false, 2., 85., 4700., (&[(4.4, 2.75, 0.)], 1.75)), big("Do 17Z", "do17", true, false, 1.8, 90., 4500., (&[(3.3, 2.6, 0.1)], 1.7)), big("B-17G", "b17", false, false, 2.4, 82., 6600., (&[(4.6, 3.4, -0.3), (4., 7., 0.1)], 1.76)), big("C-47", "c47", false, false, 2.2, 72., 2300., (&[(4.6, 2.85, -0.5)], 1.75)), big("Ju 52", "ju52", true, false, 2.2, 62., 1700., (&[(3.9, 3.2, -0.2)], 1.45)),
    big("Lancaster", "lancaster", false, false, 2.6, 96., 5200., (&[(5.05, 3.55, -0.35), (4.35, 7.2, 0.1)], 1.98)), big("Halifax", "halifax", false, false, 2.6, 96., 5000., (&[(5.15, 3.6, -0.1), (4.65, 7.6, 0.25)], 1.98)), big("B-24D", "b24", false, false, 2.4, 95., 6000., (&[(4.55, 3.7, 0.95), (4.15, 7.5, 1.1)], 1.76)), big("B-52H", "b52h", false, false, 3., 230., 10500., NO), big("H-6", "badger", true, false, 2.2, 205., 9000., NO),
    big("P-3C", "p3", false, false, 2.6, 130., 3000., (&[(8.1, 4.8, 0.), (7.2, 9.9, 0.4)], 2.05)), big("CP-107 Argus", "argus", false, false, 2.8, 95., 2000., (&[(8.1, 5.4, -0.1), (7.2, 11.2, 0.4)], 2.3)), big("SR-71", "sr71", false, false, 1.8, 880., 24000., NO), big("A 32 Lansen", "lansen", false, false, 1.4, 230., 7000., NO),
    big("Tu-22", "tu22", true, false, 2.4, 250., 10500., NO), big("Tu-95", "tu95", true, false, 2.8, 200., 10000., (&[(9.5, 6.4, 0.3), (5.1, 12.6, 0.2)], 2.8)), big("Tu-126", "tu126", true, true, 3.4, 180., 9500., (&[(9.5, 6.4, 0.3), (5.1, 12.6, 0.2)], 2.8)), big("Tu-128", "tu128", true, false, 2.1, 240., 9500., NO), big("Yak-28P", "yak28", true, false, 1.6, 235., 8000., NO), big("Il-38", "il38", true, false, 2.6, 130., 3500., (&[(13.3, 5., 0.3), (12.5, 10.4, 0.6)], 2.1)),
    big("Kh-22", "kh22", true, false, 1., 650., 11000., NO),
    big("EA-18G", "growler", false, false, 1.4, 225., 8200., NO), big("P-8A", "p8", false, false, 2.6, 180., 4500., NO), big("B-1B", "b1b", false, false, 2., 250., 8500., NO), big("H-6K", "h6k", true, false, 2.2, 215., 9000., NO), big("J-16D", "j16d", true, false, 1.8, 225., 8600., NO), big("KJ-500", "kj500", true, true, 2.4, 150., 7800., (&[(7.6, 4.8, 1.4), (6.8, 9.8, 1.4)], 2.05)), big("Y-20", "y20", true, false, 2.9, 200., 7800., NO),
    big("B-2A", "b2", false, false, 1.4, 220., 11500., NO), big("Tu-22M3", "tu22m", true, false, 2., 260., 10500., NO), big("Tu-160", "tu160", true, false, 2.2, 260., 11000., NO), big("A-50", "a50", true, true, 2.5, 185., 9000., NO), big("E-2D", "e2", false, true, 1., 135., 7600., (&[(4., 3.3, 0.75)], 2.05)), big("An-26", "an26s", true, false, 1.3, 125., 4800., AN26), big("Il-76", "il76s", true, false, 2.5, 195., 7600., NO),
    big("B-29", "b29", false, false, 2.6, 105., 6400., (&[(8.6, 4.4, 0.), (7.6, 9., 0.4)], 2.5)), big("B-26 Invader", "b26", false, false, 1.7, 115., 2600., (&[(6., 3., 0.12)], 1.9)), big("Tu-2", "tu2", true, false, 1.8, 110., 3000., (&[(5.7, 2.7, 0.)], 1.9)), big("Po-2", "po2", true, false, 1.6, 34., 700., (&[(2.6, 0., 0.)], 1.2)),
    big("E-737", "e737", false, true, 2.4, 190., 9500., NO), big("KC-330", "kc330", false, false, 3.6, 210., 8000., NO), big("An-2", "an2", true, false, 1.9, 50., 600., (&[(5.5, 0., 0.)], 1.7)), big("Il-28", "il28", true, false, 1.8, 190., 6000., NO)];
/// The jammers.
const JAMMERS: [usize; 2] = [34, 38];
/// The missile that the bombers of the Northern Fleet carry, and how far from the ships they let it go.
pub const KH22: usize = 33; pub const LETS_GO: f32 = 55000.;
/// Who flies where. A radar aircraft circles a place, a transport goes from one runway to another and back. The last number spreads them over the timetable.
/// A raid comes from the side of its first base to bomb the second, and goes round again with fresh aircraft; the last number is the place in the formation.
enum Way { Circle(Vec2), Between(usize, usize, f32), Raid(usize, usize, f32, usize) }
type Route = (usize, &'static str, Way);
const TAIWAN: &[Route] = &[(0, "Screwtop", Way::Circle(vec2(118000., -20000.))), (1, "Magic", Way::Circle(vec2(95000., 92000.))), (2, "Herky 41", Way::Between(0, 5, 0.1)), (2, "Herky 52", Way::Between(4, 2, 0.45)), (2, "Taiwan 34", Way::Between(1, 7, 0.7)), (3, "Reach 07", Way::Between(5, 0, 0.6)),
    (4, "Sky Eye", Way::Circle(vec2(-150000., 175000.))), (5, "Transport 21", Way::Between(9, 11, 0.2)), (5, "Transport 35", Way::Between(12, 10, 0.55)), (6, "Transport 80", Way::Between(13, 9, 0.35)), (6, "Transport 62", Way::Between(10, 13, 0.8)),
    (21, "Doom 1", Way::Raid(0, 9, 0.3, 0)), (21, "Doom 2", Way::Raid(0, 9, 0.3, 1)), (21, "Doom 3", Way::Raid(0, 9, 0.3, 2)), (22, "Bomber 36 1", Way::Raid(9, 0, 0.75, 0)), (22, "Bomber 36 2", Way::Raid(9, 0, 0.75, 1))];
/// Vietnam: a radar aircraft over the gulf, Herks between the fields of the South, Antonovs between those of the North. The North has no radar aircraft; its controllers sit on the ground.
const NAM: &[Route] = &[(7, "Sun King", Way::Circle(vec2(-55000., 290000.))), (2, "Klong 41", Way::Between(0, 2, 0.1)), (2, "Klong 52", Way::Between(3, 1, 0.45)), (2, "Herky 07", Way::Between(2, 3, 0.7)), (8, "Transport 21", Way::Between(6, 8, 0.2)), (8, "Transport 35", Way::Between(7, 4, 0.55)), (8, "Transport 62", Way::Between(5, 9, 0.8)),
    (9, "Cobalt 1", Way::Raid(0, 10, 0.2, 0)), (9, "Cobalt 2", Way::Raid(0, 10, 0.2, 1)), (9, "Cobalt 3", Way::Raid(0, 10, 0.2, 2)), (9, "Orange 1", Way::Raid(2, 9, 0.7, 0)), (9, "Orange 2", Way::Raid(2, 9, 0.7, 1)), (9, "Orange 3", Way::Raid(2, 9, 0.7, 2))];
/// The Pacific: flying boats that wait for pilots in the water, Mitchells between the strips, Bettys between the fields round Rabaul. Nobody has a radar aircraft.
const PACIFIC: &[Route] = &[(10, "Dumbo", Way::Circle(vec2(-150000., 40000.))), (10, "Dumbo 2", Way::Circle(vec2(60000., -30000.))), (11, "Mitchell 21", Way::Between(5, 1, 0.1)), (11, "Mitchell 34", Way::Between(4, 0, 0.6)), (12, "Betty 11", Way::Between(10, 9, 0.2)), (12, "Betty 26", Way::Between(12, 6, 0.7)),
    (20, "Liberator 1", Way::Raid(1, 6, 0.15, 0)), (20, "Liberator 2", Way::Raid(1, 6, 0.15, 1)), (20, "Liberator 3", Way::Raid(1, 6, 0.15, 2)), (11, "Crusader 1", Way::Raid(3, 8, 0.6, 0)), (11, "Crusader 2", Way::Raid(3, 8, 0.6, 1)), (11, "Crusader 3", Way::Raid(3, 8, 0.6, 2)), (12, "Rikko 1", Way::Raid(9, 3, 0.85, 0)), (12, "Rikko 2", Way::Raid(9, 3, 0.85, 1)), (12, "Rikko 3", Way::Raid(9, 3, 0.85, 2))];
/// The Channel: Aunties between the fields in France, and in 1944 Dakotas to the strips behind the beaches and Fortresses on their way to somewhere.
const CHANNEL_40: &[Route] = &[(17, "Tante 11", Way::Between(17, 13, 0.2)), (17, "Tante 26", Way::Between(19, 14, 0.7)), (13, "Kampf 53", Way::Between(13, 17, 0.4)),
    (13, "Greif 1", Way::Raid(12, 0, 0.2, 0)), (13, "Greif 2", Way::Raid(12, 0, 0.2, 1)), (13, "Greif 3", Way::Raid(12, 0, 0.2, 2)), (14, "Holzhammer 1", Way::Raid(11, 6, 0.7, 0)), (14, "Holzhammer 2", Way::Raid(11, 6, 0.7, 1)), (14, "Holzhammer 3", Way::Raid(11, 6, 0.7, 2))];
const CHANNEL_44: &[Route] = &[(16, "Dakota 41", Way::Between(0, 10, 0.1)), (16, "Dakota 52", Way::Between(3, 9, 0.45)), (16, "Dakota 07", Way::Between(1, 11, 0.7)), (15, "Fortress 12", Way::Circle(vec2(75000., -212000.))), (15, "Fortress 30", Way::Circle(vec2(20000., -330000.))), (17, "Tante 11", Way::Between(15, 23, 0.2)), (17, "Tante 26", Way::Between(18, 14, 0.7)),
    (15, "Swordfish 1", Way::Raid(8, 12, 0.1, 0)), (15, "Swordfish 2", Way::Raid(8, 12, 0.1, 1)), (15, "Swordfish 3", Way::Raid(8, 12, 0.1, 2)), (15, "Swordfish 4", Way::Raid(8, 12, 0.1, 3)), (15, "Swordfish 5", Way::Raid(8, 12, 0.1, 4)), (15, "Swordfish 6", Way::Raid(8, 12, 0.1, 5)), (18, "Pathfinder 1", Way::Raid(0, 16, 0.4, 0)), (18, "Pathfinder 2", Way::Raid(0, 16, 0.4, 1)), (18, "Pathfinder 3", Way::Raid(0, 16, 0.4, 2)), (19, "Goose 1", Way::Raid(6, 21, 0.65, 0)), (19, "Goose 2", Way::Raid(6, 21, 0.65, 1)), (19, "Goose 3", Way::Raid(6, 21, 0.65, 2)), (15, "Vampire 1", Way::Raid(7, 22, 0.85, 0)), (15, "Vampire 2", Way::Raid(7, 22, 0.85, 1)), (15, "Vampire 3", Way::Raid(7, 22, 0.85, 2))];
/// The Arctic: radar aircraft over the Norwegian Sea and the White Sea, transports up and down both sides of the front, B-52s for the Kola and Badgers for the airfields.
const ARCTIC: &[Route] = &[(0, "Hawkeye", Way::Circle(vec2(-120000., 90000.))), (2, "Herky 41", Way::Between(1, 0, 0.1)), (2, "Oslo 52", Way::Between(2, 4, 0.45)), (2, "Canuck 07", Way::Between(3, 0, 0.7)), (23, "Orion", Way::Circle(vec2(138000., 245000.))), (24, "Canuck 22", Way::Circle(vec2(-60000., 170000.))), (25, "Habu", Way::Circle(vec2(420000., 230000.))), (26, "Filip", Way::Circle(vec2(70000., -190000.))),
    (29, "Granit", Way::Circle(vec2(700000., -60000.))), (28, "Bort 40", Way::Circle(vec2(330000., 430000.))), (30, "Skripka", Way::Circle(vec2(640000., 240000.))), (31, "Nara", Way::Circle(vec2(600000., -110000.))), (32, "Morzh", Way::Circle(vec2(440000., 330000.))), (8, "Transport 21", Way::Between(12, 8, 0.2)), (8, "Transport 35", Way::Between(14, 9, 0.55)), (8, "Transport 62", Way::Between(11, 10, 0.8)),
    (9, "Doom 1", Way::Raid(1, 9, 0.25, 0)), (9, "Doom 2", Way::Raid(1, 9, 0.25, 1)), (9, "Doom 3", Way::Raid(1, 9, 0.25, 2)), (22, "Sever 1", Way::Raid(11, 4, 0.7, 0)), (22, "Sever 2", Way::Raid(11, 4, 0.7, 1)), (22, "Sever 3", Way::Raid(11, 4, 0.7, 2)), (27, "Shilo 1", Way::Raid(10, 3, 0.45, 0)), (27, "Shilo 2", Way::Raid(10, 3, 0.45, 1)), (27, "Shilo 3", Way::Raid(10, 3, 0.45, 2))];
/// The strait in 2030: jammers behind the front on both sides, bombers that go for the airfields.
const STRAIT_30: &[Route] = &[(45, "Hawkeye", Way::Circle(vec2(118000., -20000.))), (45, "Magic", Way::Circle(vec2(75000., 72000.))), (34, "Zapper", Way::Circle(vec2(42000., 26000.))), (35, "Poseidon", Way::Circle(vec2(150000., 60000.))), (2, "Herky 41", Way::Between(0, 5, 0.1)), (2, "Taiwan 34", Way::Between(1, 7, 0.7)), (3, "Reach 07", Way::Between(5, 6, 0.6)),
    (39, "Sky Eye", Way::Circle(vec2(-150000., 175000.))), (38, "Shadow", Way::Circle(vec2(-88000., 62000.))), (40, "Transport 21", Way::Between(9, 11, 0.2)), (40, "Transport 80", Way::Between(13, 9, 0.35)), (5, "Transport 35", Way::Between(12, 10, 0.55)),
    (36, "Bone 1", Way::Raid(0, 9, 0.3, 0)), (36, "Bone 2", Way::Raid(0, 9, 0.3, 1)), (21, "Doom 1", Way::Raid(4, 13, 0.6, 0)), (21, "Doom 2", Way::Raid(4, 13, 0.6, 1)), (37, "Bomber 36 1", Way::Raid(9, 0, 0.75, 0)), (37, "Bomber 36 2", Way::Raid(9, 0, 0.75, 1)), (37, "Bomber 36 3", Way::Raid(9, 0, 0.75, 2)), (37, "Bomber 8 1", Way::Raid(11, 4, 0.15, 0)), (37, "Bomber 8 2", Way::Raid(11, 4, 0.15, 1))];
/// The north in 2030: a B-2 on its own at night heights, Backfires for the airfields, a Bear far out and a Blackjack behind it.
const ARCTIC_30: &[Route] = &[(45, "Hawkeye", Way::Circle(vec2(-120000., 90000.))), (1, "Magic", Way::Circle(vec2(-20000., -170000.))), (34, "Zapper", Way::Circle(vec2(110000., 60000.))), (35, "Poseidon", Way::Circle(vec2(138000., 245000.))), (2, "Herky 41", Way::Between(1, 0, 0.1)), (2, "Oslo 52", Way::Between(2, 4, 0.45)), (3, "Reach 07", Way::Between(6, 7, 0.7)), (2, "Svea 22", Way::Between(5, 0, 0.3)),
    (44, "Granit", Way::Circle(vec2(620000., -60000.))), (42, "Bort 40", Way::Circle(vec2(560000., 330000.))), (28, "Medved", Way::Circle(vec2(330000., 430000.))), (43, "Bely", Way::Circle(vec2(690000., 180000.))), (32, "Morzh", Way::Circle(vec2(440000., 330000.))), (47, "Transport 21", Way::Between(12, 8, 0.2)), (46, "Transport 35", Way::Between(14, 9, 0.55)), (47, "Transport 62", Way::Between(11, 10, 0.8)),
    (21, "Doom 1", Way::Raid(1, 9, 0.25, 0)), (21, "Doom 2", Way::Raid(1, 9, 0.25, 1)), (21, "Doom 3", Way::Raid(1, 9, 0.25, 2)), (41, "Spirit", Way::Raid(6, 11, 0.6, 0)), (42, "Sever 1", Way::Raid(11, 4, 0.7, 0)), (42, "Sever 2", Way::Raid(11, 4, 0.7, 1)), (42, "Sever 3", Way::Raid(11, 4, 0.7, 2)), (42, "Shilo 1", Way::Raid(10, 7, 0.45, 0)), (42, "Shilo 2", Way::Raid(10, 7, 0.45, 1))];
/// Korea in 1951: Superforts by day and Invaders by night for the railways, Tu-2s and slow Po-2s for the airfields round Seoul, Gooney Birds between the strips.
const KOREA_51: &[Route] = &[(16, "Gypsy 41", Way::Between(0, 3, 0.1)), (16, "Gypsy 52", Way::Between(2, 7, 0.45)), (16, "Gypsy 07", Way::Between(4, 6, 0.7)), (16, "Mocking Bird", Way::Circle(crate::korea::at(127.3, 37.75))), (51, "Pilbo", Way::Between(13, 11, 0.3)),
    (48, "Hammer 1", Way::Raid(5, 13, 0.1, 0)), (48, "Hammer 2", Way::Raid(5, 13, 0.1, 1)), (48, "Hammer 3", Way::Raid(5, 13, 0.1, 2)), (48, "Fox 1", Way::Raid(3, 14, 0.6, 0)), (48, "Fox 2", Way::Raid(3, 14, 0.6, 1)), (48, "Fox 3", Way::Raid(3, 14, 0.6, 2)), (49, "Willy 1", Way::Raid(5, 15, 0.35, 0)), (49, "Willy 2", Way::Raid(5, 15, 0.35, 1)), (49, "Nightmare 1", Way::Raid(0, 12, 0.85, 0)), (49, "Nightmare 2", Way::Raid(0, 12, 0.85, 1)),
    (50, "Hongqi 1", Way::Raid(11, 1, 0.5, 0)), (50, "Hongqi 2", Way::Raid(11, 1, 0.5, 1)), (50, "Hongqi 3", Way::Raid(11, 1, 0.5, 2)), (51, "Charlie 1", Way::Raid(13, 0, 0.75, 0)), (51, "Charlie 2", Way::Raid(14, 6, 0.4, 0))];
/// Korea in 2030: Peace Eye and the tankers behind the front, bombers from Guam, and on the other side whatever still flies.
const KOREA_30: &[Route] = &[(52, "Peace Eye", Way::Circle(crate::korea::at(127.6, 36.9))), (45, "Hawkeye", Way::Circle(crate::korea::at(129.6, 38.0))), (53, "Cygnus", Way::Circle(crate::korea::at(128.3, 36.4))), (34, "Zapper", Way::Circle(crate::korea::at(127.2, 37.7))), (35, "Poseidon", Way::Circle(crate::korea::at(125.0, 36.9))), (2, "Herky 41", Way::Between(7, 4, 0.1)), (2, "Herky 52", Way::Between(3, 5, 0.45)), (3, "Reach 07", Way::Between(1, 7, 0.7)),
    (46, "Transport 21", Way::Between(9, 15, 0.2)), (47, "Transport 35", Way::Between(12, 9, 0.55)), (54, "Kolkhoz 3", Way::Between(13, 11, 0.8)),
    (36, "Bone 1", Way::Raid(3, 12, 0.3, 0)), (36, "Bone 2", Way::Raid(3, 12, 0.3, 1)), (21, "Doom 1", Way::Raid(8, 16, 0.6, 0)), (21, "Doom 2", Way::Raid(8, 16, 0.6, 1)), (55, "Taedong 1", Way::Raid(15, 6, 0.75, 0)), (55, "Taedong 2", Way::Raid(15, 6, 0.75, 1)), (55, "Taedong 3", Way::Raid(12, 0, 0.15, 0)), (54, "Songun 1", Way::Raid(14, 2, 0.45, 0)), (54, "Songun 2", Way::Raid(14, 2, 0.45, 1)), (54, "Songun 3", Way::Raid(14, 2, 0.45, 2))];
fn routes() -> &'static [Route] { if here().kor() { if here().modern() { KOREA_30 } else { KOREA_51 } } else if here().modern() { if here().cold() { ARCTIC_30 } else { STRAIT_30 } } else if here().chan() { if here().britain() { CHANNEL_40 } else { CHANNEL_44 } } else if here().cold() { ARCTIC } else if here().pac() { PACIFIC } else if here().nam() { NAM } else { TAIWAN } }
const RADIUS: f32 = 17000.; const WAIT: f32 = 100.;           // seconds on the ground at each end
const ASIDE: f32 = 90.;                                 // and off to the side of the runway while they wait, so that others can use it
const PUSH: f32 = 1.5; const UP: f32 = 78.;                  // m/s2 on the runway, and the speed at which the wheels leave it

/// A track over the ground in short straight pieces, with the length up to each point.
struct Track { p: Vec<Vec2>, s: Vec<f32> }
impl Track {
    /// From the start of one runway to the end of the other: straight out, a wide curve, straight in.
    fn between(a: &Base, b: &Base) -> Track {
        let side = |q: &Base, to: Vec2| if (q.world(0., 1.).truncate() - q.at).dot(to) >= 0. { 1f32 } else { -1. }; let d = b.at - a.at; let (u, w) = (side(a, d), side(b, d)); let at = |q: &Base, y: f32| q.world(0., y).truncate();
        let (p0, p1, p2, p3) = (at(a, -u * (RUNWAY.1 - 60.)), at(a, u * 7000.), at(b, -w * 11000.), at(b, w * (RUNWAY.1 - 60.))); let k = p1.distance(p2) * 0.4; let (c1, c2) = (p1 + (p1 - p0).normalize() * k, p2 - (p3 - p2).normalize() * k);
        let mut p = vec![p0]; for i in 0..=120 { let t = i as f32 / 120.; let n = 1. - t; p.push(p1 * n * n * n + c1 * 3. * n * n * t + c2 * 3. * n * t * t + p2 * t * t * t) } p.push(p3); let mut s = vec![0.]; for q in p.windows(2) { s.push(s[s.len() - 1] + q[0].distance(q[1])) } Track { p, s }
    }
    fn long(&self) -> f32 { self.s[self.s.len() - 1] }
    fn at(&self, s: f32) -> Vec2 { let i = self.s.partition_point(|q| *q <= s).clamp(1, self.p.len() - 1); self.p[i - 1].lerp(self.p[i], ((s - self.s[i - 1]) / (self.s[i] - self.s[i - 1])).clamp(0., 1.)) }
}
/// Seconds and metres to reach full speed.
fn run_up(v: f32) -> (f32, f32) { (v / PUSH, v * v / PUSH / 2.) }
/// Where a transport is on a track after `t` seconds: how far along, how fast, and height above the start and end of the climb.
fn along(long: f32, b: &Big, t: f32) -> (f32, f32) { let (ta, da) = run_up(b.speed); let all = 2. * ta + (long - 2. * da) / b.speed; let t = t.clamp(0., all); let k = t.min(all - t); let v = PUSH * k.min(ta); let s = if k < ta { v * k / 2. } else { da + (k - ta) * b.speed }; (if t > all / 2. { long - s } else { s }, v) }
fn lasts(long: f32, b: &Big) -> f32 { let (ta, da) = run_up(b.speed); 2. * ta + (long - 2. * da) / b.speed }

fn tracks() -> &'static Vec<Option<[Track; 2]>> { static T: [std::sync::OnceLock<Vec<Option<[Track; 2]>>>; crate::land::WORLDS.len()] = [const { std::sync::OnceLock::new() }; crate::land::WORLDS.len()]; T[crate::land::WORLDS.iter().position(|w| w.id == here().id).unwrap()].get_or_init(|| routes().iter().map(|r| match r.2 { Way::Between(a, b, _) => Some([Track::between(&here().bases[a], &here().bases[b]), Track::between(&here().bases[b], &here().bases[a])]), _ => None }).collect()) }
/// Place, speed, and wheels up to down at one moment.
fn place(land: &crate::land::Land, n: usize, t: f32) -> (Vec3, f32, f32) {
    if let (k, _, Way::Raid(..)) = &routes()[n] { return (raider(n, t), BIGS[*k].speed, 0.) }
    let (k, _, way) = &routes()[n]; let b = &BIGS[*k]; let Way::Between(from, to, phase) = way else { let Way::Circle(mid) = way else { unreachable!() }; let a = -t * b.speed / RADIUS + n as f32; return ((*mid + Vec2::from_angle(a) * RADIUS).extend(b.high), b.speed, 0.) };
    let [out, home] = tracks()[n].as_ref().unwrap(); let (l1, l2) = (lasts(out.long(), b), lasts(home.long(), b)); let round = l1 + l2 + 2. * WAIT; let t = (t + phase * round).rem_euclid(round); let (l, u) = if t < l1 + WAIT { (l1, t) } else { (l2, t - l1 - WAIT) }; let (track, t, a, z) = if t < l1 + WAIT { (out, t, *from, *to) } else { (home, t - l1 - WAIT, *to, *from) };
    let (s, v) = along(track.long(), b, t); let p = track.at(s); let roll = UP * UP / PUSH / 2.; let off = |s: f32| (s - roll).max(0.); let (s0, s1) = (off(s), off(track.long() - s)); let rise = |s: f32| { let k = (s / 2600.).min(1.); s * 0.066 * k }; let air = rise(s0).min(rise(s1) * 0.8);
    let floor = if s0 < s1 { here().bases[a].z } else { here().bases[z].z }; let height = (floor + air).min(b.high); if u > l { let b = &here().bases[z]; let k = ((u - l) / 20.).min((WAIT + l - u) / 20.).clamp(0., 1.); let q = b.local(p.extend(0.)); return (b.world(q.x - k * ASIDE, q.y) + Vec3::Z * BIGS[routes()[n].0].sits, if k < 1. { ASIDE / 20. } else { 0. }, 1.) }
    if height > 4600. { return (p.extend(height + b.sits), v, 0.) } let clear = 400. * (air / 500.).min(1.); let height = (0..13).map(|k| { let d = k as f32 * 1500. - 9000.; let q = track.at(s + d); land.height(q.x, q.y) + clear - d.abs() * 0.08 }).fold(height, f32::max);      // over the hills, never steeper than it can climb
    (p.extend(height + b.sits), v, 1. - ((air - 90.) / 60.).clamp(0., 1.))
}

const TURN: f32 = 9000.; const PAST: f32 = 8000.;          // how wide a raid turns, and how far beyond the target
/// Metres round, and from the start to the target. A raid forms up at most 110 km out.
fn lap(from: usize, to: usize) -> (Vec2, Vec2, f32, f32) { let b = here().bases[to].at; let d = (b - here().bases[from].at).clamp_length_max(110000.); let far = d.length(); (b - d, d / far, far, 2. * (far + PAST + std::f32::consts::PI * TURN)) }
/// How far a formation has come on its round at a moment.
fn come(n: usize, t: f32) -> f32 { let (k, _, Way::Raid(a, b, phase, _)) = &routes()[n] else { return 0. }; let long = lap(*a, *b).3; (t * BIGS[*k].speed + phase * long).rem_euclid(long) }
fn raider(n: usize, t: f32) -> Vec3 {
    let (k, _, Way::Raid(a, b, _, slot)) = &routes()[n] else { unreachable!() }; let (o, u, far, _) = lap(*a, *b); let w = u.perp(); let (leg, half) = (far + PAST, std::f32::consts::PI * TURN); let s = come(n, t);
    let (p, f) = if s < leg { (o + u * s, u) } else if s < leg + half { let (sn, cs) = ((s - leg) / TURN).sin_cos(); (o + u * (leg + TURN * sn) + w * TURN * (1. - cs), u * cs + w * sn) } else if s < 2. * leg + half { (o + u * (2. * leg + half - s) + w * 2. * TURN, -u) } else { let (sn, cs) = ((s - 2. * leg - half) / TURN).sin_cos(); (o - u * TURN * sn + w * TURN * (1. + cs), -u * cs - w * sn) };
    let (row, side) = ((slot / 3) as f32, [0f32, 1., -1.][slot % 3]); (p - f * (row * 420. + side.abs() * 70.) + f.perp() * side * 75.).extend(BIGS[*k].high - row * 60. - side.abs() * 12.)
}
/// How far before the target the bombs must leave, for each kind of aircraft from its own height.
static LEAD: std::sync::LazyLock<[f32; BIGS.len()]> = std::sync::LazyLock::new(|| BIGS.map(|b| { let (mut v, mut x, mut z) = (vec2(b.speed, 0.), 0., b.high); while z > 60. { v -= (v * v.length() * 0.00006 + vec2(0., G)) * 0.05; x += v.x * 0.05; z += v.y * 0.05 } x }));
const STICK: f32 = 38.;          // metres of ground between two bombs

impl Fight {
    /// Put them all in the air. Only where there is a war around you to supply.
    pub(crate) fn haulers(&mut self) { self.shift = self.clock * 60. % 8000.; for (n, (k, call, _)) in routes().iter().enumerate() { let mut j = Jet::new(Vec3::ZERO, 0., 1., BIGS[*k].red); (j.big, j.raid, j.call, j.hp, j.foe, j.rounds, j.stores) = (Some(*k), true, call, 160., None, 0., [0; 15]); j.boss = n; self.jets.push(j); let i = self.jets.len() - 1; self.haul(i, 0.02) } }
    /// Turn the timetable to the moment a raid opens its doors, for tests and pictures: the jet that leads it, how many seconds the run and the fall take, and the base it bombs.
    pub fn on_the_run(&mut self, nth: usize) -> Option<(usize, f32, usize)> {
        let (n, k, a, b) = routes().iter().enumerate().filter_map(|(n, r)| if let Way::Raid(a, b, _, 0) = r.2 { Some((n, r.0, a, b)) } else { None }).nth(nth)?; let v = BIGS[k].speed; let (.., far, long) = lap(a, b); self.shift = (far - LEAD[k] - v * 20. - come(n, 0.)).rem_euclid(long) / v - self.t; Some((self.jets.iter().position(|j| j.big.is_some() && j.boss == n)?, 20. + LEAD[k] / v * 1.4 + 1500. / v, b))
    }
    /// Carry one on. On a server one that was shot down is replaced after a while, when nobody is near to see it appear; alone it stays down, so that it counts at the end.
    pub(crate) fn haul(&mut self, i: usize, dt: f32) {
        let now = self.shift + self.t; let n = self.jets[i].boss; if n == usize::MAX { let j = &mut self.jets[i]; if j.dead { return }
            if j.big == Some(KH22) {        // up to where the air is thin, then down on the ship
                let to = (j.post - j.pos).truncate(); let d = to.length(); let slope = ((BIGS[KH22].high * (d / 30000.).min(1.) - j.pos.z) / 2500.).clamp(-0.6, 0.4); let f = to.normalize_or(Vec2::Y).extend(slope).normalize(); let v = (j.vel.length() + 25. * dt).min(BIGS[KH22].speed); j.f = f; j.r = f.cross(Vec3::Z).normalize(); j.u = j.r.cross(f); j.vel = f * v; j.pos += j.vel * dt; let p = j.pos; if self.rng.f() < dt * 12. { self.smoke(p) } return
            }
             let v = BIGS[j.big.unwrap_or(9)].speed; let a = -now * v / 14000.; let c = Vec2::from_angle(a); (j.pos, j.f, j.r, j.u) = (j.post + (c * 14000.).extend(0.), vec2(c.y, -c.x).extend(0.), vec2(-c.x, -c.y).extend(0.), Vec3::Z); j.vel = j.f * v; return } let (p, v, wheels) = place(self.land, n, now); if self.jets[i].dead { if self.role == Role::Host && self.rng.f() < dt / 900. && self.closest(p.truncate()) > 60000. { let j = &mut self.jets[i]; (j.dead, j.gone, j.hp) = (false, false, 160.) } else { return } }
        let q = place(self.land, n, now + 1.).0; let far = place(self.land, n, now + 6.).0; let j = &mut self.jets[i]; let d = q - p; if d.length() > 1. { let f = d.normalize(); let turn = if v > 60. { let w = (far - q).normalize_or(f); f.truncate().perp_dot(w.truncate()) / 5. } else { 0. }; let bank = (turn * v / G).atan().clamp(-0.5, 0.5); let flat = f.cross(Vec3::Z).normalize_or(Vec3::X); (j.f, j.r) = (f, flat * bank.cos() + Vec3::Z * bank.sin()); j.u = j.r.cross(j.f) }
        (j.pos, j.vel, j.ground, j.gear, j.gear_at, j.spool, j.power) = (p, j.f * v, wheels == 1. && v < UP, wheels > 0.5, wheels, if v > 1. { 0.8 } else { 0.1 }, 0.8);
        if j.hp < 80. && self.rng.f() < dt * 25. { self.smoke(p) }
        if let (k, call, Way::Raid(a, b, _, slot)) = &routes()[n] {          // doors open well before, a long string across the target, doors shut
            let count = if BIGS[*k].speed > 200. { 30 } else { 12 }; let first = lap(*a, *b).2 - LEAD[*k] - STICK * count as f32 / 2.; let s = come(n, now) - first; if (-BIGS[*k].speed * 15. ..STICK * count as f32).contains(&s) { self.jets[i].bay = 2. }
            let step = |s: f32| (s / STICK).floor().clamp(-1., count as f32 - 1.) as i32; let gone = step(s) - step(s - BIGS[*k].speed * dt); if gone > 0 { let j = &self.jets[i]; let (red, drop) = (j.enemy, (0..gone).map(|_| { let mut b = Bomb::new(j, Arm::Mk82, None, Vec3::ZERO); b.from = i; b }).collect::<Vec<_>>()); self.bombs.extend(drop); if *slot == 0 && step(s - BIGS[*k].speed * dt) < 0 { self.hail(red, &format!("{call}: bombs away over {}.", here().bases[*b].name)) } }
        }
    }
    /// How much of their reach the launchers of one side have left: a jammer of the other side blinds their radars a little for as long as it flies.
    pub fn jammed(&self, red: bool) -> f32 { if self.jets.iter().any(|j| !j.dead && j.enemy != red && j.big.is_some_and(|k| JAMMERS.contains(&k))) { 0.8 } else { 1. } }
    /// The radar aircraft watching for one side, if it still flies.
    pub fn watcher(&self, red: bool) -> Option<usize> { (1..self.jets.len()).find(|i| { let j = &self.jets[*i]; !j.dead && j.enemy == red && j.big.is_some_and(|k| BIGS[k].radar) }) }
    /// Is an enemy aircraft on the chart? With a radar aircraft up, every one is. Without, only what someone or something of ours is near to.
    pub fn known(&self, i: usize) -> bool {
        if !matches!(self.mission, Mission::War | Mission::Free) { return true } let (me, e) = (&self.jets[0], &self.jets[i]); let red = self.red(); self.watcher(red).is_some() || self.ground_eyes(red, e) || self.on_radar(i) || me.pos.distance(e.pos) < 15000. || self.lock == Some(i)
            || here().bases.iter().any(|b| b.ours != red && b.at.distance(e.pos.truncate()) < 45000. && e.pos.z > b.z + 300.) || self.decks.iter().any(|d: &Deck| d.red == red && d.pos.distance(e.pos) < 60000.) || self.friends().any(|k| self.jets[k].big.is_none() && self.jets[k].pos.distance(e.pos) < 25000.)
    }
    #[cfg(test)] pub(crate) fn hush(&mut self) { self.warn_t = 0.; self.early_warning(0.1) }
    /// What the controller aboard says from time to time: the nearest enemy that is not on your own radar yet.
    pub(crate) fn early_warning(&mut self, dt: f32) {
        self.warn_t -= dt; if self.warn_t > 0. || self.role == Role::Host || !matches!(self.mission, Mission::War | Mission::Free) || self.jets[0].ground || self.jets[0].dead || self.seat.is_some() || self.over.is_some() { return } self.warn_t = 45.; let red = self.red();
        let Some(call) = self.watcher(red).map(|w| self.jets[w].call).or(self.controller(red)) else { if std::mem::take(&mut self.watched) { self.say(if red { "Command: we have lost Sky Eye. Nobody watches the air for you now." } else if here().chan() { "Sector: the radar stations are off the air. We cannot see them coming any more." } else { "Strike: we have lost our radar aircraft. Keep your own eyes open." }) } return }; self.watched = true; let me = self.jets[0].pos;
        let near = self.enemies().filter(|i| self.jets[*i].big.is_none() && !self.jets[*i].ground && (self.watcher(red).is_some() || self.ground_eyes(red, &self.jets[*i]))).map(|i| (i, self.jets[i].pos.distance(me))).filter(|q| q.1 < 70. * NM).min_by(|a, b| a.1.total_cmp(&b.1)); let clean = std::mem::replace(&mut self.clean, near.is_none());
        let Some((i, far)) = near else { if !clean { self.say(&format!("{call}: picture is clean.")) } return }; if self.lock == Some(i) || far < 6000. { return }
        let e = &self.jets[i]; let d = (e.pos - me).xy(); let to = -d.normalize_or(Vec2::Y); let hot = to.dot(e.f.truncate().normalize_or(Vec2::Y)); let n = self.enemies().filter(|k| self.jets[*k].pos.distance(e.pos) < 6000.).count(); let what = if n > 1 { format!("{n} bandits") } else { "bandit".into() };
        let (way, high) = if here().chan() && !red { ("vector", "angels ") } else { ("bearing", "") }; self.say(&format!("{call}: {what}, {way} {:03.0}, {:.0} miles, {high}{:.0}{}, {}.", d.x.atan2(d.y).to_degrees().rem_euclid(360.), far / NM, (e.pos.z * FT / 1000.).round(), if high.is_empty() { " thousand" } else { "" }, if hot > 0.7 { "coming at you" } else if hot < -0.7 { "going away" } else { "crossing" }))
    }
    /// What the radars on the ground see for one side. Those of North Vietnam see all that flies above 600 m, so its pilots have a controller without any radar aircraft. In 1940 only the British have such stations, and each one that is bombed leaves a gap; by 1944 both sides have plenty.
    fn ground_eyes(&self, red: bool, j: &Jet) -> bool {
        if here().britain() { !red && j.pos.z > 300. && self.targets.iter().any(|q| q.kind == Kind::Radar && q.hp > 0. && q.pos.truncate().distance(j.pos.truncate()) < crate::channel::CHAIN_SEES) } else if here().chan() || here().kor() { j.pos.z > 300. } else { here().nam() && !here().pac() && red && j.pos.z > 600. }
    }
    fn controller(&self, red: bool) -> Option<&'static str> { if here().britain() { (!red && self.targets.iter().any(|q| q.kind == Kind::Radar && q.hp > 0.)).then_some("Sector") } else if here().kor() && !red { Some(if here().modern() { "MCRC" } else { "Dentist" }) } else { (here().chan() || here().nam() && red && !here().pac()).then_some("Control") } }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::Land, sim::{loads, Ctl, shore}, war::{Duty, War}};
    fn land() -> &'static Land { crate::sim::country() }
    #[test] fn the_timetable_is_flyable() {
        for n in 0..routes().len() { let b = &BIGS[routes()[n].0]; let (mut ground, mut high, mut t) = (0, 0f32, 0.); let mut last = place(land(), n, 0.); while t < 9000. { t += 2.; let now = place(land(), n, t); let d = now.0 - last.0; let what = format!("{} at {t}: {:?}", routes()[n].1, now.0); assert!(now.0.is_finite(), "{what}"); assert!(d.length() < b.speed * 2.6 + 3., "{what} jumps {}", d.length()); assert!(d.z.abs() < 60. || d.z.abs() < d.length() * 0.35, "{what} climbs {}", d.z);
                let floor = land().height(now.0.x, now.0.y); assert!(now.0.z >= floor + if now.2 == 0. { 60. } else { -6. }, "{what} is in the ground, {floor}"); if now.1 == 0. { ground += 1 } high = high.max(now.0.z); last = now }
            assert!(high > 2500., "{}: {high}", routes()[n].1); assert_eq!(ground > 20, matches!(routes()[n].2, Way::Between(..)), "{} {ground}", routes()[n].1); if let Way::Raid(a, c, ..) = routes()[n].2 { assert!((a >= here().homes) == b.red && (c >= here().homes) != b.red) } if let Way::Between(a, c, _) = routes()[n].2 { assert!((a >= here().homes) == b.red && (c >= here().homes) == b.red) } }
    }
    /// Every raid opens its doors, bombs the place it was sent to and shuts them, in every war; nobody is credited, and what a pilot was sent to destroy stays.
    #[test] fn heavy_raids_bomb_and_go_home() { for w in &crate::land::WORLDS { crate::land::go(w.id); let make = w.crews[0][0]; for n in 0..9 { let mut f = Fight::plan(Mission::Free, false, 3, crate::sim::starts(make).start, loads(make)[0].1, 1).flying(make); let Some((i, secs, b)) = f.on_the_run(n) else { break }; let (k, call) = (f.jets[i].big.unwrap(), f.jets[i].call);
        let on = here().bases[b].at; let mark = |f: &mut Fight, must| { let kind = if BIGS[k].red { Kind::Hawk } else { Kind::Launcher }; let q = crate::sim::Target::new(f.land, on.x, on.y, kind, must); f.targets.push(q); f.targets.len() - 1 }; let (soft, kept) = (mark(&mut f, false), mark(&mut f, true)); let (mut open, mut most, mut miss) = (0f32, 0, f32::MAX);
        f.jets[0].ground = true; for _ in 0..(20. * secs) as usize { let was: Vec<Vec3> = f.bombs.iter().filter(|b| b.from == i).map(|b| b.pos).collect(); f.jets[0].hp = 100.; f.jets[i].hp = 160.; f.jets[i].dead = false; f.step(Ctl::default(), 0.05); let now = f.bombs.iter().filter(|b| b.from == i).count(); if now < was.len() { miss = was.iter().map(|p| p.truncate().distance(on)).fold(miss, f32::min) } if now > 0 && most == 0 { assert!(f.jets[i].bay_at == 1., "{call} drops through closed doors") } most = most.max(now); open = open.max(f.jets[i].bay_at) }
        println!("{} {call}: {most} bombs, nearest {miss:.0} m, target {:.0}", w.id, f.targets[soft].hp); assert!(most >= 10 && open == 1. && f.jets[i].bay_at == 0. && miss < 250. && f.bombs.iter().all(|b| b.from != i) && f.targets[kept].hp == f.targets[kept].hp.max(1.) && f.kills == 0, "{} {call}: {most} {open} {miss}", w.id) } } }
    #[test] fn the_north_is_led_from_the_ground() { crate::land::go("vietnam72"); let k = crate::vietnam::MIG17; let mut f = Fight::plan(crate::sim::Mission::Free, false, 9, shore(), loads(k)[0].1, 1).flying(k); let at = f.jets[0].pos + Vec3::new(0., 40000., 0.); f.jets.truncate(1); f.jets[0].ground = false; f.jets.push(Jet::new(at.with_z(4000.), 0., 200., false)); assert!(f.known(1)); f.warn_t = 0.; f.early_warning(0.1); assert!(f.radio.iter().any(|r| r.1.contains("Control: bandit")), "{:?}", f.radio); f.jets[1].pos.z = 300.; assert!(!f.known(1)) }
    #[test] fn early_warning_ends_with_the_radar_aircraft() {
        let w = War::new(9, 1); let t = w.own(Duty::Strike, w.line(1), false); let mut f = Fight::war(&w, &t, None, 0, loads(0)[0].1, 9); assert_eq!(f.jets.iter().filter(|j| j.big.is_some()).count(), routes().len()); f.jets[0].ground = false; f.jets[0].pos = Vec3::new(20000., 0., 5000.); f.warn_t = 0.; f.early_warning(0.1); assert!(f.radio.iter().any(|r| r.1.contains("bearing")), "{:?}", f.radio);
        let far = f.enemies().find(|i| f.jets[*i].big == Some(4)).unwrap(); assert!(f.known(far)); while let Some(i) = f.watcher(false) { f.hurt(i, 500., "Shot down", i) } assert!(!f.known(far)); f.warn_t = 0.; f.early_warning(0.1); assert!(f.radio.last().unwrap().1.contains("lost our radar"));
    }
    #[test] fn they_fly_on_beside_the_player() { let mut f = Fight::plan(Mission::Free, false, 3, shore(), loads(2)[0].1, 1).flying(2); let was: Vec<Vec3> = f.jets.iter().map(|j| j.pos).collect(); for _ in 0..240 { f.step(Ctl::default(), 1. / 30.) } let mut n = 0; for (i, j) in f.jets.iter().enumerate().filter(|(_, j)| j.big.is_some()) { assert!(!j.dead && (j.f.length() - 1.).abs() < 0.01 && j.f.dot(j.u).abs() < 0.01); n += (j.pos.distance(was[i]) > 500.) as usize } assert!(n > 5, "{n}") }
}

//! The pilot the player makes: one person, and for every air force and time the things its pilots wore. Drawn from the layers of art/pilots.py.
use crate::{land::World, log::Log, sim::AIR};
use macroquad::prelude::*;
use std::sync::OnceLock;

/// Colours from dark to light.
const RAMPS: [[u32; 4]; 29] = [
    [0x1d2318, 0x3a4430, 0x5f6b4c, 0x8f9a74], [0x2a2c26, 0x565a4c, 0x868a74, 0xb8baa0], [0x141828, 0x26304a, 0x445274, 0x7c8aa6], [0x1e2632, 0x3c4a5c, 0x65788c, 0x9cacb8], [0x22262a, 0x454c50, 0x737c7e, 0xa8b0ac],
    [0x0c0b0e, 0x201e22, 0x3e3a3c, 0x767070], [0x1e120e, 0x452a1c, 0x74492e, 0xb0805a], [0x3a2a1a, 0x74563a, 0xa88660, 0xdac096], [0x4a1c10, 0x983c18, 0xd8682a, 0xf4a860], [0x5a5a60, 0x96989a, 0xcccbc2, 0xf4f0e4],
    [0x3e3624, 0x746a4c, 0xa89c76, 0xd8cca4], [0x26282e, 0x4e5258, 0x80868a, 0xb8bcbc], [0x3a4c62, 0x6888a4, 0x96b6c8, 0xd0e4e4], [0x380e14, 0x7c1c20, 0xbc3430, 0xe8786a], [0x4c3410, 0x96701c, 0xd8ac30, 0xf6e07c],
    [0x26101c, 0x521e30, 0x823a4a, 0xb87a80], [0x0c2a2c, 0x1c5052, 0x3c7e7a, 0x84b8ac], [0x101c44, 0x203a80, 0x4064b4, 0x8cacdc], [0x12141a, 0x282c34, 0x484e56, 0x7e868c],
    // skin, from 19
    [0x7a4a40, 0xc08a72, 0xe8bc9c, 0xfce4cc], [0x6e4034, 0xb07858, 0xdca880, 0xf6d6b0], [0x5e3628, 0x9c6844, 0xc8966a, 0xecc498], [0x4a2a20, 0x845434, 0xb07e54, 0xdcae80], [0x381e18, 0x683e28, 0x92623e, 0xc49266], [0x28150f, 0x4c2c20, 0x744a34, 0xa67a58], [0x1a0d0c, 0x35201a, 0x573a2c, 0x886450],
    // hair that is no cloth, from 26
    [0x4a3418, 0x8a6630, 0xc09a54, 0xecd092], [0x3a160c, 0x74301a, 0xa85630, 0xd8905c], [0x2e2018, 0x5a4028, 0x84623e, 0xb49068]];
/// Names for the rows above, `AS` for a layer that has its own colours and `HULL` for the paint of a helmet that the player chooses.
const OLIVE: u8 = 0; const SAGE: u8 = 1; const NAVY: u8 = 2; const RAF: u8 = 3; const FIELD: u8 = 4; const BLACK: u8 = 5; const BROWN: u8 = 6; const TAN: u8 = 7; const ORANGE: u8 = 8; const WHITE: u8 = 9; const SAND: u8 = 10; const GREY: u8 = 11; const SKY: u8 = 12; const RED: u8 = 13; const YELLOW: u8 = 14; const MAROON: u8 = 15; const TEAL: u8 = 16; const BLUE: u8 = 17; const DARK: u8 = 18; const AS: u8 = 254; const HULL: u8 = 253; const BARE: u8 = 252;
type Item = (&'static str, &'static [(&'static str, u8)]);
/// What one air force wore at one time. `flown` names the wars, with the aircraft it flies there, or none when it is the first of its side; `nats` are the countries of paint.rs that wear it too.
pub struct Kit { pub id: &'static str, pub name: &'static str, red: bool, flown: &'static [(&'static str, &'static [usize])], nats: &'static [&'static str], hats: &'static [Item], hulls: &'static [(&'static str, u8)], eyes: &'static [Item], masks: &'static [Item], suits: &'static [Item], over: &'static [Item], gloves: &'static [(&'static str, u8)], scarves: &'static [Item], patches: &'static [(&'static str, u8)] }
const NONE: Item = ("None", &[]);
const SHELL: Item = ("Helmet", &[("hat_shell", HULL), ("cover", HULL)]); const BALL: Item = ("Ball cap", &[("cap_ball", NAVY)]);
const GOGGLES: &[Item] = &[("Goggles up", &[("goggles_up", AS)]), ("Goggles down", &[("goggles_down", AS)]), NONE, ("Sunglasses", &[("glasses", AS)])];
const VISOR: &[Item] = &[("Visor up", &[]), ("Dark visor", &[("visor", DARK)]), ("Gold visor", &[("visor", YELLOW)]), ("Sunglasses", &[("glasses", AS)])];
const RUBBER: &[Item] = &[("On one strap", &[("mask_loose", AS)]), ("On the face", &[("mask_rubber", AS)]), NONE];
const CLOTH: &[Item] = &[NONE, ("On one strap", &[("mask_loose", AS)]), ("Cloth mask", &[("mask_cloth", FIELD)]), ("Rubber mask", &[("mask_rubber", AS)])];
const GEAR: &[Item] = &[("Survival vest and harness", &[("vest_gear", OLIVE), ("harness", AS)]), ("Harness", &[("harness", AS)]), NONE];
const PAINTS: &[(&str, u8)] = &[("White", WHITE), ("Light grey", GREY), ("Olive", OLIVE), ("Black", BLACK), ("Navy blue", NAVY), ("Red", RED), ("Yellow", YELLOW), ("Orange", ORANGE), ("Sky blue", SKY)];
const PLAIN: &[(&str, u8)] = &[("White", WHITE)]; const TODAY: &[(&str, u8)] = &[("Light grey", GREY), ("Dark grey", DARK), ("White", WHITE)];
const BADGES: &[(&str, u8)] = &[("Red", RED), ("Blue", BLUE), ("Yellow", YELLOW), ("Black", BLACK), ("Green", TEAL), ("White", WHITE), ("Maroon", MAROON), ("None", AS)];
const NO_PATCH: &[(&str, u8)] = &[("None", AS)];
const GREENS: &[(&str, u8)] = &[("Green", OLIVE), ("Black", BLACK), ("Bare hands", BARE)]; const BROWNS: &[(&str, u8)] = &[("Brown leather", BROWN), ("Tan leather", TAN), ("Black leather", BLACK), ("Bare hands", BARE)];
const COLOURS: &[Item] = &[NONE, ("Red", &[("scarf", RED)]), ("Blue", &[("scarf", BLUE)]), ("Yellow", &[("scarf", YELLOW)]), ("Black", &[("scarf", BLACK)]), ("White", &[("scarf", WHITE)])];
const SILK: &[Item] = &[NONE, ("White silk", &[("scarf", WHITE)]), ("Blue with dots", &[("scarf", NAVY), ("dots", AS)]), ("Maroon with dots", &[("scarf", MAROON), ("dots", AS)])];
const WINTER: &[Item] = &[("Orange sea suit", &[("suit_flight", ORANGE)]), ("Olive flight suit", &[("suit_flight", OLIVE)]), ("Winter jacket", &[("suit_leather", SAGE), ("collar_fur", AS)])];
const SOVIET: &[Item] = &[("Height suit, green", &[("suit_laced", OLIVE)]), ("Height suit, grey", &[("suit_laced", FIELD)]), ("Blue flight suit", &[("suit_flight", RAF)]), ("Brown leather jacket", &[("suit_leather", BROWN)]), ("Orange sea suit", &[("suit_flight", ORANGE)])];
const DOMES: &[Item] = &[("Shell over leather", &[("hat_leather", BROWN), ("hat_dome", HULL)]), ("Leather helmet", &[("hat_leather", BROWN)]), ("Peaked cap", &[("cap_peak", FIELD)])];
const JETS: &[Item] = &[SHELL, ("F-35 helmet", &[("hat_jet35", DARK)]), BALL];
pub const KITS: &[Kit] = &[
    Kit { id: "us98", name: "United States, 1990s", red: false, flown: &[("taiwan", &[])], nats: &["usa98"], hats: &[SHELL, BALL], hulls: TODAY, eyes: VISOR, masks: RUBBER, suits: &[("Sage flight suit", &[("suit_flight", SAGE)]), ("Tan flight suit", &[("suit_flight", SAND)]), ("Leather jacket", &[("suit_leather", BROWN)])], over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "roc98", name: "Taiwan, 1990s", red: false, flown: &[("taiwan", &[1])], nats: &["taiwan"], hats: &[SHELL, BALL], hulls: TODAY, eyes: VISOR, masks: RUBBER, suits: &[("Olive flight suit", &[("suit_flight", OLIVE)]), ("Orange flight suit", &[("suit_flight", ORANGE)]), ("Leather jacket", &[("suit_leather", BROWN)])], over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "pla98", name: "China, 1990s", red: true, flown: &[("taiwan", &[])], nats: &["china"], hats: &[SHELL, ("Leather helmet", &[("hat_leather", BROWN)]), ("Peaked cap", &[("cap_peak", RAF)])], hulls: PLAIN, eyes: VISOR, masks: RUBBER, suits: &[("Height suit, green", &[("suit_laced", OLIVE)]), ("Blue flight suit", &[("suit_flight", RAF)]), ("Brown leather jacket", &[("suit_leather", BROWN)])], over: &[("Harness", &[("harness", AS)]), ("Orange life vest", &[("vest_kapok", ORANGE)]), NONE], gloves: &[("Brown leather", BROWN), ("White", WHITE), ("Bare hands", BARE)], scarves: &[NONE, ("White silk", &[("scarf", WHITE)])], patches: &[("None", AS), ("Red", RED), ("Blue", BLUE)] },
    Kit { id: "us70", name: "United States, 1960s and 70s", red: false, flown: &[("vietnam66", &[]), ("vietnam72", &[]), ("arctic75", &[])], nats: &["usa", "southviet"], hats: &[SHELL, BALL], hulls: PAINTS, eyes: VISOR, masks: RUBBER, suits: &[("Olive flight suit", &[("suit_flight", OLIVE)]), ("Orange flight suit", &[("suit_flight", ORANGE)]), ("Khaki flight suit", &[("suit_flight", SAND)]), ("Leather jacket", &[("suit_leather", BROWN), ("collar_fur", AS)])], over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "nva70", name: "North Vietnam", red: true, flown: &[("vietnam66", &[]), ("vietnam72", &[])], nats: &["northviet"], hats: DOMES, hulls: PLAIN, eyes: GOGGLES, masks: CLOTH, suits: &[("Height suit, green", &[("suit_laced", OLIVE)]), ("Blue flight suit", &[("suit_flight", RAF)]), ("Brown leather jacket", &[("suit_leather", BROWN)])], over: &[("Harness", &[("harness", AS)]), NONE], gloves: BROWNS, scarves: &[NONE, ("White silk", &[("scarf", WHITE)])], patches: NO_PATCH },
    Kit { id: "canada75", name: "Canada, 1970s", red: false, flown: &[("arctic75", &[58])], nats: &["canada"], hats: &[SHELL, ("Side cap", &[("cap_side", OLIVE)])], hulls: PAINTS, eyes: VISOR, masks: RUBBER, suits: WINTER, over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "nordic75", name: "Norway and Denmark, 1970s", red: false, flown: &[("arctic75", &[57, 1, 18])], nats: &["norway", "denmark", "britain"], hats: &[SHELL, ("Side cap", &[("cap_side", RAF)])], hulls: &[("White", WHITE), ("Olive", OLIVE), ("Yellow", YELLOW), ("Light grey", GREY)], eyes: VISOR, masks: RUBBER, suits: WINTER, over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "sweden75", name: "Sweden, 1970s", red: false, flown: &[("arctic75", &[59, 60])], nats: &["sweden"], hats: &[SHELL, ("Side cap", &[("cap_side", NAVY)])], hulls: &[("White", WHITE), ("Orange", ORANGE)], eyes: VISOR, masks: RUBBER, suits: &[("Olive flight suit", &[("suit_flight", OLIVE)]), ("Orange flight suit", &[("suit_flight", ORANGE)]), ("Leather jacket", &[("suit_leather", BLACK)])], over: &[("Orange life vest", &[("vest_kapok", ORANGE), ("harness", AS)]), ("Harness", &[("harness", AS)]), NONE], gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "finland75", name: "Finland, 1970s", red: false, flown: &[("arctic75", &[61])], nats: &["finland"], hats: DOMES, hulls: PLAIN, eyes: VISOR, masks: RUBBER, suits: &[("Height suit, grey", &[("suit_laced", FIELD)]), ("Blue flight suit", &[("suit_flight", RAF)]), ("Winter jacket", &[("suit_leather", SAGE), ("collar_fur", AS)])], over: &[("Harness", &[("harness", AS)]), NONE], gloves: BROWNS, scarves: COLOURS, patches: BADGES },
    Kit { id: "ussr75", name: "Soviet Union, 1970s", red: true, flown: &[("arctic75", &[])], nats: &["ussr"], hats: &[DOMES[0], DOMES[1], ("Sealed height helmet", &[("hat_full", WHITE)]), DOMES[2]], hulls: PLAIN, eyes: VISOR, masks: RUBBER, suits: SOVIET, over: &[("Harness", &[("harness", AS)]), ("Orange life vest", &[("vest_kapok", ORANGE)]), NONE], gloves: BROWNS, scarves: &[NONE, ("White silk", &[("scarf", WHITE)])], patches: NO_PATCH },
    Kit { id: "us30", name: "United States, 2030", red: false, flown: &[("taiwan30", &[]), ("arctic30", &[]), ("korea30", &[])], nats: &["usa", "usalow"], hats: JETS, hulls: TODAY, eyes: VISOR, masks: RUBBER, suits: &[("Green flight suit", &[("suit_flight", SAGE)]), ("Tan flight suit", &[("suit_flight", SAND)]), ("Navy blue flight suit", &[("suit_flight", NAVY)]), ("Orange sea suit", &[("suit_flight", ORANGE)]), ("Leather jacket", &[("suit_leather", BROWN)])], over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "roc30", name: "Taiwan, 2030", red: false, flown: &[("taiwan30", &[73, 74, 75])], nats: &["taiwan", "taiwanlow"], hats: &[SHELL, BALL], hulls: TODAY, eyes: VISOR, masks: RUBBER, suits: &[("Green flight suit", &[("suit_flight", SAGE)]), ("Orange flight suit", &[("suit_flight", ORANGE)]), ("Leather jacket", &[("suit_leather", BROWN)])], over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "pla30", name: "China, 2030", red: true, flown: &[("taiwan30", &[])], nats: &["china"], hats: &[SHELL, ("Digital helmet", &[("hat_jet35", DARK)]), ("Peaked cap", &[("cap_peak", RAF)])], hulls: TODAY, eyes: VISOR, masks: RUBBER, suits: &[("Blue flight suit", &[("suit_flight", RAF)]), ("Green flight suit", &[("suit_flight", SAGE)]), ("Brown leather jacket", &[("suit_leather", BROWN)])], over: &[("Harness", &[("harness", AS)]), ("Survival vest and harness", &[("vest_gear", FIELD), ("harness", AS)]), ("Orange life vest", &[("vest_kapok", ORANGE)]), NONE], gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "rus30", name: "Russia, 2030", red: true, flown: &[("arctic30", &[])], nats: &["russia"], hats: &[SHELL, ("Sealed height helmet", &[("hat_full", WHITE)]), ("Peaked cap", &[("cap_peak", RAF)])], hulls: TODAY, eyes: VISOR, masks: RUBBER, suits: &[("Blue flight suit", &[("suit_flight", RAF)]), ("Height suit, green", &[("suit_laced", OLIVE)]), ("Orange sea suit", &[("suit_flight", ORANGE)]), ("Black leather jacket", &[("suit_leather", BLACK)])], over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "europe30", name: "NATO in Europe, 2030", red: false, flown: &[("arctic30", &[82, 83, 86, 87])], nats: &["norwaylow", "denmarklow", "finlandlow", "swedenlow", "hollandlow", "britainlow", "germany", "francelow", "france", "canadalow", "italy", "italylow", "spain", "spainlow", "greece", "holland", "belgium", "czech"], hats: JETS, hulls: TODAY, eyes: VISOR, masks: RUBBER, suits: &[("Green flight suit", &[("suit_flight", SAGE)]), ("Orange sea suit", &[("suit_flight", ORANGE)]), ("Blue flight suit", &[("suit_flight", NAVY)]), ("Leather jacket", &[("suit_leather", BROWN)])], over: GEAR, gloves: GREENS, scarves: COLOURS, patches: BADGES },
    Kit { id: "usn43", name: "US Navy and Marines, 1943", red: false, flown: &[("pacific43", &[])], nats: &["anzac44"], hats: &[("Cloth helmet", &[("hat_leather", TAN)]), ("Leather helmet", &[("hat_leather", BROWN)]), ("Ball cap", &[("cap_ball", SAND)]), ("Side cap", &[("cap_side", SAND)])], hulls: PLAIN, eyes: GOGGLES, masks: CLOTH, suits: &[("Khaki flight suit", &[("suit_flight", SAND)]), ("Leather jacket", &[("suit_leather", BROWN), ("collar_fur", AS)]), ("Green flight suit", &[("suit_flight", SAGE)])], over: &[("Yellow life vest", &[("vest_yellow", AS)]), ("Vest and harness", &[("vest_yellow", AS), ("harness", AS)]), NONE], gloves: &[("Bare hands", BARE), ("Tan leather", TAN), ("Brown leather", BROWN)], scarves: SILK, patches: BADGES },
    Kit { id: "ijn43", name: "Japanese Navy, 1943", red: true, flown: &[("pacific43", &[])], nats: &[], hats: &[("Leather helmet", &[("hat_leather", BROWN)]), ("Helmet and headband", &[("hat_leather", BROWN), ("band", AS)]), ("Field cap", &[("cap_ball", OLIVE)])], hulls: PLAIN, eyes: GOGGLES, masks: &[NONE, ("Rubber mask", &[("mask_rubber", AS)])], suits: &[("Brown flight suit", &[("suit_flight", BROWN)]), ("Green flight suit", &[("suit_flight", OLIVE)]), ("Fur collar", &[("suit_leather", BROWN), ("collar_fur", AS)])], over: &[("Kapok life vest", &[("vest_kapok", SAGE)]), ("Harness", &[("harness", AS)]), NONE], gloves: BROWNS, scarves: &[("White silk", &[("scarf", WHITE)]), NONE, ("Purple silk", &[("scarf", MAROON)])], patches: NO_PATCH },
    Kit { id: "raf40", name: "Royal Air Force, 1940", red: false, flown: &[("britain40", &[])], nats: &[], hats: &[("Leather helmet", &[("hat_leather", BROWN)]), ("Peaked cap", &[("cap_peak", RAF)]), ("Side cap", &[("cap_side", RAF)])], hulls: PLAIN, eyes: GOGGLES, masks: CLOTH, suits: &[("Blue tunic", &[("suit_tunic", RAF), ("shirt", RAF), ("wings", AS)]), ("Sheepskin jacket", &[("suit_leather", BROWN), ("collar_fur", AS)]), ("White overalls", &[("suit_flight", WHITE)])], over: &[("Yellow life vest", &[("vest_yellow", AS)]), ("Vest and harness", &[("vest_yellow", AS), ("harness", AS)]), NONE], gloves: BROWNS, scarves: SILK, patches: NO_PATCH },
    Kit { id: "raf44", name: "Royal Air Force, 1944", red: false, flown: &[("normandy44", &[])], nats: &[], hats: &[("Leather helmet", &[("hat_leather", BROWN)]), ("Peaked cap", &[("cap_peak", RAF)]), ("Side cap", &[("cap_side", RAF)])], hulls: PLAIN, eyes: GOGGLES, masks: RUBBER, suits: &[("Blue battledress", &[("suit_tunic", RAF), ("shirt", RAF), ("wings", AS)]), ("Khaki battledress", &[("suit_tunic", SAND), ("shirt", SAND), ("wings", AS)]), ("Sheepskin jacket", &[("suit_leather", BROWN), ("collar_fur", AS)])], over: &[("Yellow life vest", &[("vest_yellow", AS)]), ("Vest and harness", &[("vest_yellow", AS), ("harness", AS)]), NONE], gloves: BROWNS, scarves: SILK, patches: NO_PATCH },
    Kit { id: "aaf44", name: "US Army Air Forces, 1943 and 44", red: false, flown: &[("normandy44", &[P51, P47, P38J]), ("pacific43", &[P38, B25])], nats: &[], hats: &[("Leather helmet", &[("hat_leather", BROWN)]), ("Cloth helmet", &[("hat_leather", TAN)]), ("Peaked cap", &[("cap_peak", OLIVE)]), ("Side cap", &[("cap_side", OLIVE)])], hulls: PLAIN, eyes: GOGGLES, masks: RUBBER, suits: &[("Leather jacket", &[("suit_leather", BROWN)]), ("Sheepskin jacket", &[("suit_leather", BROWN), ("collar_fur", AS)]), ("Olive flight suit", &[("suit_flight", OLIVE)]), ("Khaki shirt and tie", &[("suit_tunic", SAND), ("shirt", SAND), ("wings", AS)])], over: &[("Yellow life vest", &[("vest_yellow", AS)]), ("Vest and harness", &[("vest_yellow", AS), ("harness", AS)]), NONE], gloves: BROWNS, scarves: SILK, patches: BADGES },
    Kit { id: "luft", name: "Luftwaffe, 1940 to 1944", red: true, flown: &[("britain40", &[]), ("normandy44", &[])], nats: &[], hats: &[("Net helmet", &[("hat_net", TAN)]), ("Leather helmet", &[("hat_leather", BROWN)]), ("Peaked cap", &[("cap_peak", FIELD)]), ("Side cap", &[("cap_side", FIELD)])], hulls: PLAIN, eyes: GOGGLES, masks: CLOTH, suits: &[("Grey blue tunic", &[("suit_tunic", FIELD), ("shirt", WHITE)]), ("Black leather jacket", &[("suit_leather", BLACK)]), ("Brown leather jacket", &[("suit_leather", BROWN)]), ("Tan flight suit", &[("suit_flight", TAN)])], over: &[("Kapok life vest", &[("vest_kapok", SAND)]), ("Yellow life vest", &[("vest_yellow", AS)]), ("Harness", &[("harness", AS)]), NONE], gloves: BROWNS, scarves: SILK, patches: NO_PATCH },
];
use crate::{channel::{P38J, P47, P51}, pacific::{B25, P38}};
/// The person: the same in every uniform.
const FACES: [&str; 6] = ["Oval", "Square", "Narrow", "Oval, softer", "Square, softer", "Narrow, softer"];
const SKINS: [&str; 7] = ["Fair", "Light", "Medium", "Olive", "Tan", "Brown", "Deep brown"];
const EYES: [(&str, u8); 5] = [("Brown", BROWN), ("Blue", BLUE), ("Grey", GREY), ("Green", TEAL), ("Hazel", TAN)];
const HAIR: [(&str, &str); 7] = [("Short", "hair_short"), ("Crew cut", "hair_crew"), ("Parted", "hair_part"), ("Wavy", "hair_wavy"), ("Tied back", "hair_tied"), ("Curly", "hair_afro"), ("None", "")];
const SHADES: [(&str, u8); 6] = [("Dark brown", BROWN), ("Black", BLACK), ("Brown", 28), ("Blond", 26), ("Red", 27), ("Grey", GREY)];
const BEARDS: [(&str, &str); 5] = [("None", ""), ("Stubble", "beard_stubble"), ("Moustache", "beard_moustache"), ("Handlebar", "beard_handlebar"), ("Full beard", "beard_full")];
const MARKS: [(&str, &str); 6] = [("None", ""), ("Stripe", "mark_stripe"), ("Star", "mark_star"), ("Lightning", "mark_bolts"), ("Checks", "mark_checks"), ("Flames", "mark_flames")];
const INKS: [(&str, u8); 7] = [("Red", RED), ("Blue", BLUE), ("Yellow", YELLOW), ("Black", BLACK), ("White", WHITE), ("Green", TEAL), ("Orange", ORANGE)];
pub const PERSON: usize = 6; pub const GEARS: usize = 11;
/// The rows of the page under name, callsign and uniform: first the person, then what they wear.
pub const ROWS: [&str; PERSON + GEARS] = ["Face", "Skin", "Eyes", "Hair", "Hair colour", "Beard", "Headgear", "Helmet paint", "Helmet badge", "Badge colour", "Eyewear", "Oxygen mask", "Clothing", "Over it", "Gloves", "Scarf", "Squadron patch"];
/// A pilot as they are saved: numbers of choices, of which any is allowed because each is counted round.
#[derive(Clone, PartialEq, Default)]
pub struct Look { pub kit: usize, who: [u8; PERSON], gear: [u8; GEARS] }
fn at<T>(v: &[T], n: u8) -> &T { &v[n as usize % v.len()] }
/// The uniform for an aircraft in this war, by the country of its paint, then by what it is, then by its side.
pub fn wears(w: &World, make: usize, nat: &str) -> usize {
    let here = |k: &Kit| k.flown.iter().find(|f| f.0 == w.id).map(|f| f.1); let red = if w.crews.concat().contains(&make) { w.crews[1].contains(&make) } else { AIR[make].red };
    KITS.iter().position(|k| here(k).is_some() && k.nats.contains(&nat)).or_else(|| KITS.iter().position(|k| here(k).is_some_and(|m| m.contains(&make)))).or_else(|| KITS.iter().position(|k| k.red == red && here(k).is_some_and(|m| m.is_empty()))).unwrap_or(0)
}
impl Look {
    pub fn of(book: &Log, kit: usize) -> Look { let mut l = Look { kit, ..Default::default() }; for (a, b) in l.who.iter_mut().zip(&book.person) { *a = *b } for (a, b) in l.gear.iter_mut().zip(book.gear.get(KITS[kit].id).into_iter().flatten()) { *a = *b } l }
    fn hat(&self) -> &Item { at(KITS[self.kit].hats, self.gear[0]) }
    /// A cap leaves the hair free and holds no visor or mask; a hard shell takes paint and a badge.
    fn soft(&self) -> bool { self.hat().1[0].0.starts_with("cap") }
    fn hard(&self) -> bool { self.hat().1.iter().any(|l| l.1 == HULL) }
    fn sealed(&self) -> bool { self.hat().1[0].0 == "hat_full" }
    /// How many choices a row has now; one with a single choice is not shown.
    pub fn choices(&self, row: usize) -> usize {
        let k = &KITS[self.kit]; match row { 0 => FACES.len(), 1 => SKINS.len(), 2 => EYES.len(), 3 => HAIR.len(), 4 => SHADES.len(), 5 => BEARDS.len(), 6 => k.hats.len(), 7 if self.hard() => k.hulls.len(), 8 if self.hard() => MARKS.len(), 9 if self.hard() && self.gear[2] as usize % MARKS.len() > 0 => INKS.len(), 10 if !self.sealed() => k.eyes.len(), 11 if !self.soft() && !self.sealed() => k.masks.len(), 12 => k.suits.len(), 13 => k.over.len(), 14 => k.gloves.len(), 15 => k.scarves.len(), 16 => k.patches.len(), _ => 1 }
    }
    pub fn word(&self, row: usize) -> &'static str {
        let (k, g, w) = (&KITS[self.kit], &self.gear, &self.who); match row { 0 => at(&FACES, w[0]), 1 => at(&SKINS, w[1]), 2 => at(&EYES, w[2]).0, 3 => at(&HAIR, w[3]).0, 4 => at(&SHADES, w[4]).0, 5 => at(&BEARDS, w[5]).0, 6 => at(k.hats, g[0]).0, 7 => at(k.hulls, g[1]).0, 8 => at(&MARKS, g[2]).0, 9 => at(&INKS, g[3]).0, 10 => at(k.eyes, g[4]).0, 11 => at(k.masks, g[5]).0, 12 => at(k.suits, g[6]).0, 13 => at(k.over, g[7]).0, 14 => at(k.gloves, g[8]).0, 15 => at(k.scarves, g[9]).0, _ => at(k.patches, g[10]).0 }
    }
    /// One step along a row, and into the log.
    pub fn turn(&mut self, book: &mut Log, row: usize, by: i32) {
        let n = self.choices(row) as i32; let v = if row < PERSON { &mut self.who[row] } else { &mut self.gear[row - PERSON] }; *v = (*v as i32 % n + by).rem_euclid(n) as u8; book.person = self.who.to_vec(); book.gear.insert(KITS[self.kit].id.into(), self.gear.to_vec());
    }
    /// The layers from the back to the front, each with its colour.
    fn layers(&self) -> Vec<(&'static str, u8)> {
        let (k, g, w) = (&KITS[self.kit], &self.gear, &self.who); let skin = 19 + w[1] % SKINS.len() as u8; let hair = at(&SHADES, w[4]).1; let hull = at(k.hulls, g[1]).1; let face = w[0] % FACES.len() as u8; let mut v = vec![("neck", skin)];
        v.extend(at(k.suits, g[6]).1); v.extend(at(k.scarves, g[9]).1); v.extend(at(k.over, g[7]).1); if let (c, true) = (at(k.patches, g[10]).1, k.patches.len() > 1) { if c != AS { v.push(("patch", c)) } }
        v.extend([(["head0", "head1", "head2"][face as usize % 3], skin), ("eyes", AS), ("iris", at(&EYES, w[2]).1), ("pupil", AS), (if face > 2 { "lash" } else { "brows" }, hair)]); let mut some = |n: &'static str, c: u8| if !n.is_empty() { v.push((n, c)) };
        some(at(&BEARDS, w[5]).1, hair); if self.soft() { some(at(&HAIR, w[3]).1, hair) } let mark = at(&MARKS, g[2]).1; let hat: Vec<_> = self.hat().1.iter().map(|l| (l.0, if l.1 == HULL { hull } else { l.1 })).collect(); for l in hat { some(l.0, l.1) } if self.hard() { some(mark, at(&INKS, g[3]).1) }
        if !self.sealed() { for l in at(k.eyes, g[4]).1 { some(l.0, l.1) } } if !self.soft() && !self.sealed() { for l in at(k.masks, g[5]).1 { some(l.0, l.1) } } v
    }
    /// The portrait, three dots to a unit.
    pub fn draw(&self) -> Image { let (sheet, names) = sheet(); let mut out = Image::gen_image_color(WIDE as u16, TALL as u16, Color::new(0., 0., 0., 0.)); for (n, c) in self.layers() { let i = names.iter().position(|s| s == n).unwrap_or_else(|| panic!("no layer {n}")); lay(&mut out, sheet, (i % 9 * WIDE, i / 9 * TALL), (c != AS).then(|| ramp(c))) } out }
    /// What the arms in the cockpit wear: sleeves and gloves.
    pub fn sleeves(&self) -> [[[f32; 3]; 8]; 2] { let k = &KITS[self.kit]; let g = at(k.gloves, self.gear[8]).1; [ramp(at(k.suits, self.gear[6]).1[0].1), ramp(if g == BARE { 19 + self.who[1] % SKINS.len() as u8 } else { g })] }
}
const WIDE: usize = 312; const TALL: usize = 384;
fn sheet() -> &'static (Image, Vec<String>) { static S: OnceLock<(Image, Vec<String>)> = OnceLock::new(); S.get_or_init(|| (Image::from_file_with_format(include_bytes!("../assets/pilot.png"), Some(ImageFormat::Png)).expect("pilot.png"), serde_json::from_str(include_str!("../assets/pilot.json")).expect("pilot.json"))) }
fn steps(c: [u32; 4]) -> [[f32; 3]; 8] { std::array::from_fn(|i| { let t = i as f32 * 3. / 7.; let a = (t as usize).min(2); std::array::from_fn(|k| { let of = |n: usize| (c[n] >> (16 - 8 * k) & 255) as f32; of(a) + (of(a + 1) - of(a)) * (t - a as f32) }) }) }
fn ramp(c: u8) -> [[f32; 3]; 8] { steps(RAMPS[c as usize]) }
/// One layer over the picture. What is grey in it takes its colour from the ramp.
fn lay(out: &mut Image, from: &Image, (x0, y0): (usize, usize), ramp: Option<[[f32; 3]; 8]>) {
    let w = from.width as usize; for y in 0..TALL { for x in 0..WIDE { let i = ((y + y0) * w + x + x0) * 4; let p = &from.bytes[i..i + 4]; if p[3] == 0 { continue } let mut c = [p[0] as f32, p[1] as f32, p[2] as f32];
        if let Some(r) = ramp.filter(|_| p[0].abs_diff(p[1]) < 3 && p[1].abs_diff(p[2]) < 3) { let t = ((c[0] - 24.) / 32.).clamp(0., 7.); let a = (t as usize).min(6); c = std::array::from_fn(|k| r[a][k] + (r[a + 1][k] - r[a][k]) * (t - a as f32)) }
        let q = &mut out.bytes[(y * WIDE + x) * 4..][..4]; let a = p[3] as f32 / 255.; let b = q[3] as f32 / 255. * (1. - a); for k in 0..3 { q[k] = ((c[k] * a + q[k] as f32 * b) / (a + b)).round() as u8 } q[3] = ((a + b) * 255.).round() as u8 } }
}
/// A picture of the pilot's body in other clothes: the green of the suit and the gloves of art/pit.py give way to these.
pub fn dye(png: &[u8], [sleeve, glove]: [[[f32; 3]; 8]; 2]) -> Image {
    let mut im = Image::from_file_with_format(png, Some(ImageFormat::Png)).expect("body"); let from = [steps([0x1d2318, 0x3a4430, 0x5f6b4c, 0x8f9a74]), steps([0x23261f, 0x4a4f42, 0x7b7f6c, 0xadae97])];
    for p in im.bytes.chunks_exact_mut(4).filter(|p| p[3] > 0) { let c = [p[0] as f32, p[1] as f32, p[2] as f32]; let (mut best, mut to) = (90., None);
        for (f, t) in from.iter().zip([&sleeve, &glove]) { for (a, b) in f.iter().zip(t) { let d: f32 = a.iter().zip(&c).map(|(a, b)| (a - b).powi(2)).sum(); if d < best { (best, to) = (d, Some(b)) } } } if let Some(t) = to { for k in 0..3 { p[k] = t[k].round() as u8 } } } im
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_pilot_can_be_dressed() {
        for w in &crate::land::WORLDS { for make in w.crews.concat() { let k = &KITS[wears(w, make, "")]; assert!(k.flown.iter().any(|f| f.0 == w.id) && k.red == w.crews[1].contains(&make), "{} {}", w.id, AIR[make].name) } }
        let (_, names) = sheet(); let mut book = Log::default();
        for (n, k) in KITS.iter().enumerate() { let mut l = Look::of(&book, n); for row in 0..ROWS.len() { for _ in 0..l.choices(row) { l.turn(&mut book, row, 1); assert!(l.layers().iter().all(|(s, _)| names.iter().any(|n| n == s)), "{} {}", k.name, l.word(row)); l.sleeves(); } l.turn(&mut book, row, -1); l.turn(&mut book, row, 1) }
            assert!(l == Look::of(&book, n)) }
        // numbers from another version are counted round
        book.person = vec![250; 9]; book.gear.insert("raf40".into(), vec![251; 20]); let n = KITS.iter().position(|k| k.id == "raf40").unwrap(); let l = Look::of(&book, n); for r in 0..ROWS.len() { assert!(!l.word(r).is_empty()) } assert!(l.draw().bytes.iter().any(|b| *b > 0));
    }
}

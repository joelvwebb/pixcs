//! Helicopters: how they fly, and what rides in the cabin. One row per helicopter, in the order of sim::AIR from `FIRST` on.
use crate::{aboard::{self, Post}, deck::Deck, harm::FIN, land::{here, Land}, sim::{homes, load, loads, Loads, Places, places, shore, starts, surface, Ctl, Fight, Jet, Role, AIR, G, WHEELS}, war::Duty};
use macroquad::math::{vec2, vec3, Vec2, Vec3};

pub const FIRST: usize = 181;
/// The most it can lift standing still at sea level in kilos, its top speed in m/s, how quickly it leans and turns, and half the width of its rotor.
/// `cab` is the row of view::ROTORPITS, `glass` has screens and a sight, `tilts` turns its engines forward, `posts` are the guns of the crew, `fit` is what it can carry, and `own` its own names for that with the weight of each, 0 for the usual one.
pub struct Helo { pub lifts: f32, pub top: f32, pub quick: f32, pub reach: f32, pub cab: usize, pub glass: bool, pub tilts: bool, pub posts: &'static [Post], pub fit: (Places, Loads), pub own: &'static [(usize, &'static str, &'static str, f32)], /// What turns on it: the model, where, and how fast in radians a second. Below zero it turns the other way, and `true` stands upright at the tail.
    pub turns: &'static [(&'static str, Vec3, f32, bool)] }
pub const HELOS: [Helo; 36] = [
    Helo { lifts: 4950., top: 57., quick: 1., reach: 7.3, cab: 0, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 11), (16, 7), (17, 6), (18, 6)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 11), (15, 2)])), ("Supplies", load(&[(18, 6), (15, 2)])), ("Medevac", load(&[(17, 6), (15, 2)])), ("Rescue", load(&[(17, 6), (19, 1), (15, 2)]))]),
        own: &[], turns: &[("hueyrotor", vec3(0., 0., 1.95), 33.9, false), ("hueytail", vec3(-9.05, -0.36, 1.72), 173., true)] },
    Helo { lifts: 4750., top: 62., quick: 1.1, reach: 6.7, cab: 0, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Pods", &[(0, 0), (9, 14), (9, 38)]), ("Doors", &[(0, 0), (15, 2)])],
        &[("Rockets", load(&[(9, 14), (15, 2)])), ("Guns only", load(&[(15, 2)])), ("Hog, 38 rockets", load(&[(9, 38)]))]),
        own: &[(0, "miniguns and grenades", "GUNS", 0.), (9, "70 mm rocket", "RKT", 9.5)], turns: &[("hueyrotor", vec3(0., 0., 1.95), 33.9, false), ("hueytail", vec3(-9.05, -0.36, 1.72), 173., true)] },
    Helo { lifts: 4800., top: 75., quick: 1.35, reach: 6.7, cab: 8, glass: false, tilts: false, posts: &aboard::CHIN, fit: (&[("Outer wings", &[(0, 0), (9, 14), (9, 38)]), ("Inner wings", &[(0, 0), (9, 14), (9, 38)])],
        &[("Escort", load(&[(9, 28)])), ("Heavy Hog", load(&[(9, 52)])), ("Guns only", load(&[]))]),
        own: &[(0, "minigun and grenades", "GUNS", 0.), (9, "70 mm rocket", "RKT", 9.5)], turns: &[("cobrarotor", vec3(0., 0., 1.95), 33.9, false), ("hueytail", vec3(-9.05, 0.36, 1.72), 173., true)] },
    Helo { lifts: 23500., top: 79., quick: 0.7, reach: 9.1, cab: 5, glass: false, tilts: false, posts: &aboard::WIDE, fit: (&[("Cabin", &[(0, 0), (16, 33), (16, 22), (17, 24), (18, 36)]), ("Doors", &[(0, 0), (15, 2)])],
        &[("Troops", load(&[(16, 33), (15, 2)])), ("Supplies", load(&[(18, 36), (15, 2)])), ("Medevac", load(&[(17, 24), (15, 2)]))]),
        own: &[], turns: &[("chinookrotor", vec3(5.95, 0., 2.42), 23.6, false), ("chinookrotor", vec3(-6.2, 0., 3.78), -23.6, false)] },
    Helo { lifts: 10800., top: 72., quick: 0.8, reach: 9.4, cab: 12, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 25), (16, 16), (17, 15), (18, 10)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 25), (15, 2)])), ("Supplies", load(&[(18, 10), (15, 2)])), ("Medevac", load(&[(17, 15), (15, 2)])), ("Rescue", load(&[(17, 15), (19, 1), (15, 2)]))]),
        own: &[], turns: &[("s61rotor", vec3(0., 0., 2.55), 21.3, false), ("s61tail", vec3(-10.55, -0.4, 2.75), 130., true)] },
    Helo { lifts: 10200., top: 74., quick: 0.8, reach: 9.4, cab: 12, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (20, 1), (16, 15), (18, 4)]), ("Hoist", &[(0, 0), (19, 1)]), ("Sides", &[(0, 0), (14, 4)])],
        &[("Submarine hunt", load(&[(20, 1), (14, 4)])), ("Rescue", load(&[(19, 1)])), ("Supplies", load(&[(18, 4)])), ("Troops", load(&[(16, 15)]))]),
        own: &[(14, "Mk 46 homing torpedo", "MK46", 231.), (20, "dipping sonar", "SONAR", 160.)], turns: &[("s61rotor", vec3(0., 0., 2.55), 21.3, false), ("s61tail", vec3(-10.55, -0.4, 2.75), 130., true)] },
    Helo { lifts: 1330., top: 41., quick: 1.2, reach: 5.4, cab: 1, glass: false, tilts: false, posts: &[], fit: (&[("Skids", &[(0, 0), (17, 2), (18, 1)]), ("Seat", &[(0, 0), (16, 1)])],
        &[("Medevac", load(&[(17, 2)])), ("Supplies", load(&[(18, 1)])), ("Troops", load(&[(16, 1)]))]),
        own: &[], turns: &[("siouxrotor", vec3(0., 0., 1.), 35., false), ("siouxtail", vec3(-6.7, -0.2, 0.12), 200., true)] },
    Helo { lifts: 3950., top: 46., quick: 0.8, reach: 8.1, cab: 2, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (16, 10), (16, 6), (17, 6), (18, 4)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 10)])), ("Supplies", load(&[(18, 4)])), ("Medevac", load(&[(17, 6)])), ("Rescue", load(&[(17, 6), (19, 1)]))]),
        own: &[], turns: &[("h19rotor", vec3(0., 0., 1.62), 23., false), ("h19tail", vec3(-8.55, -0.36, 1.6), 140., true)] },
    Helo { lifts: 10300., top: 82., quick: 1.1, reach: 8.2, cab: 13, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 14), (16, 9), (17, 6), (18, 12)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)]), ("Wing tanks", &[(0, 0), (8, 2)])],
        &[("Troops", load(&[(16, 14), (15, 2)])), ("Supplies", load(&[(18, 12), (15, 2)])), ("Medevac", load(&[(17, 6), (15, 2)])), ("Rescue", load(&[(17, 6), (19, 1), (15, 2)])), ("Long range", load(&[(16, 9), (15, 2), (8, 2)]))]),
        own: &[(8, "230 gal tank", "TANK", 90.)], turns: &[("hawkrotor", vec3(0., 0., 1.62), 27., false), ("hawktail", vec3(-9.75, 0.5, 2.45), 124., true)] },
    Helo { lifts: 10400., top: 81., quick: 1.3, reach: 7.3, cab: 10, glass: true, tilts: false, posts: &aboard::CHAIN, fit: (&[("Outer wings", &[(0, 0), (6, 8), (9, 38), (8, 2)]), ("Inner wings", &[(0, 0), (6, 8), (9, 38), (8, 2)])],
        &[("Mixed", load(&[(6, 8), (9, 38)])), ("Tank killer", load(&[(6, 16)])), ("Rockets", load(&[(9, 76)])), ("Long range", load(&[(6, 8), (8, 2)]))]),
        own: &[(0, "30 mm chain gun", "30MM", 0.), (6, "AGM-114 Hellfire", "HELL", 48.), (9, "Hydra 70 mm rocket", "RKT", 14.), (1, "Stinger heat missile", "STNG", 16.), (8, "230 gal tank", "TANK", 90.)], turns: &[("apacherotor", vec3(0., 0., 1.88), 30.3, false), ("apachetail", vec3(-9., -0.42, 1.55), 147., true)] },
    Helo { lifts: 7600., top: 87., quick: 1.35, reach: 7.3, cab: 9, glass: true, tilts: false, posts: &aboard::CHAIN, fit: (&[("Wing tips", &[(0, 0), (1, 2)]), ("Outer wings", &[(0, 0), (6, 8), (9, 14), (9, 38)]), ("Inner wings", &[(0, 0), (9, 14), (9, 38)])],
        &[("Mixed", load(&[(6, 8), (9, 14), (1, 2)])), ("Rockets", load(&[(9, 76)])), ("Escort", load(&[(1, 2), (9, 28)]))]),
        own: &[(0, "20 mm turret gun", "20MM", 0.), (6, "AGM-114 Hellfire", "HELL", 48.), (9, "Hydra 70 mm rocket", "RKT", 14.), (1, "AIM-9L heat missile", "9L", 86.)], turns: &[("cobrarotor", vec3(0., 0., 1.95), 33.9, false), ("hueytail", vec3(-9.05, 0.36, 1.72), 173., true)] },
    Helo { lifts: 5500., top: 62., quick: 1., reach: 7.3, cab: 0, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 10), (16, 6), (17, 6), (18, 6)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)]), ("Pods", &[(0, 0), (9, 14)])],
        &[("Troops", load(&[(16, 10), (15, 2)])), ("Supplies", load(&[(18, 6), (15, 2)])), ("Medevac", load(&[(17, 6), (15, 2)])), ("Rescue", load(&[(17, 6), (19, 1), (15, 2)])), ("Gunship", load(&[(9, 14), (15, 2)]))]),
        own: &[], turns: &[("hueyrotor", vec3(0., 0., 1.95), 33.9, false), ("hueytail", vec3(-9.05, -0.36, 1.72), 173., true)] },
    Helo { lifts: 25500., top: 82., quick: 0.75, reach: 9.1, cab: 6, glass: false, tilts: false, posts: &aboard::WIDE, fit: (&[("Cabin", &[(0, 0), (16, 33), (16, 22), (17, 24), (18, 40)]), ("Doors", &[(0, 0), (15, 2)])],
        &[("Troops", load(&[(16, 33), (15, 2)])), ("Supplies", load(&[(18, 40), (15, 2)])), ("Medevac", load(&[(17, 24), (15, 2)]))]),
        own: &[], turns: &[("chinookrotor", vec3(5.95, 0., 2.42), 23.6, false), ("chinookrotor", vec3(-6.2, 0., 3.78), -23.6, false)] },
    Helo { lifts: 10700., top: 76., quick: 1., reach: 8.2, cab: 14, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (20, 25), (16, 8), (18, 4)]), ("Hoist", &[(0, 0), (19, 1)]), ("Sides", &[(0, 0), (14, 2), (5, 1)])],
        &[("Submarine hunt", load(&[(20, 25), (14, 2)])), ("Ship attack", load(&[(5, 1)])), ("Rescue", load(&[(19, 1)])), ("Supplies", load(&[(18, 4)])), ("Troops", load(&[(16, 8)]))]),
        own: &[(14, "Mk 46 homing torpedo", "MK46", 231.), (20, "sonobuoy", "BUOY", 12.), (5, "AGM-119 Penguin", "PENG", 385.)], turns: &[("hawkrotor", vec3(0., 0., 1.62), 27., false), ("hawktail", vec3(-9.75, 0.5, 2.45), 124., true)] },
    Helo { lifts: 11400., top: 82., quick: 1.05, reach: 8.2, cab: 13, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 10), (16, 6), (17, 6), (18, 8)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 10), (15, 2)])), ("Supplies", load(&[(18, 8), (15, 2)])), ("Medevac", load(&[(17, 6), (15, 2)])), ("Rescue", load(&[(17, 6), (19, 1), (15, 2)]))]),
        own: &[], turns: &[("hawkrotor", vec3(0., 0., 1.62), 27., false), ("hawktail", vec3(-9.75, 0.5, 2.45), 124., true)] },
    Helo { lifts: 11500., top: 82., quick: 1.15, reach: 8.2, cab: 15, glass: true, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 14), (16, 9), (17, 6), (18, 14)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)]), ("Wing pylons", &[(0, 0), (8, 2), (6, 16), (9, 38)])],
        &[("Troops", load(&[(16, 14), (15, 2)])), ("Supplies", load(&[(18, 14), (15, 2)])), ("Medevac", load(&[(17, 6), (15, 2)])), ("Rescue", load(&[(17, 6), (19, 1), (15, 2)])), ("Long range", load(&[(16, 9), (15, 2), (8, 2)])), ("Armed", load(&[(6, 16), (15, 2)]))]),
        own: &[(6, "AGM-114 Hellfire", "HELL", 48.), (9, "Hydra 70 mm rocket", "RKT", 14.), (1, "Stinger heat missile", "STNG", 16.), (8, "230 gal tank", "TANK", 90.)], turns: &[("hawkrotor", vec3(0., 0., 1.62), 27., false), ("hawktail", vec3(-9.75, 0.5, 2.45), 124., true)] },
    Helo { lifts: 11800., top: 82., quick: 1.35, reach: 7.3, cab: 11, glass: true, tilts: false, posts: &aboard::CHAIN, fit: (&[("Outer wings", &[(0, 0), (6, 8), (9, 38), (8, 2)]), ("Inner wings", &[(0, 0), (6, 8), (9, 38), (8, 2)]), ("Wing tips", &[(0, 0), (1, 4)])],
        &[("Mixed", load(&[(6, 8), (9, 38), (1, 4)])), ("Tank killer", load(&[(6, 16)])), ("Rockets", load(&[(9, 76)])), ("Long range", load(&[(6, 8), (8, 2)]))]),
        own: &[(0, "30 mm chain gun", "30MM", 0.), (6, "AGM-114 Hellfire", "HELL", 48.), (9, "Hydra 70 mm rocket", "RKT", 14.), (1, "Stinger heat missile", "STNG", 16.), (8, "230 gal tank", "TANK", 90.)], turns: &[("apacherotor", vec3(0., 0., 1.88), 30.3, false), ("apachetail", vec3(-9., -0.42, 1.55), 147., true)] },
    Helo { lifts: 26500., top: 84., quick: 0.8, reach: 9.1, cab: 7, glass: true, tilts: false, posts: &aboard::WIDE, fit: (&[("Cabin", &[(0, 0), (16, 33), (16, 22), (17, 24), (18, 40)]), ("Doors", &[(0, 0), (15, 2)])],
        &[("Troops", load(&[(16, 33), (15, 2)])), ("Supplies", load(&[(18, 40), (15, 2)])), ("Medevac", load(&[(17, 24), (15, 2)]))]),
        own: &[], turns: &[("chinookrotor", vec3(5.95, 0., 2.42), 23.6, false), ("chinookrotor", vec3(-6.2, 0., 3.78), -23.6, false)] },
    Helo { lifts: 11600., top: 75., quick: 1.05, reach: 8.2, cab: 15, glass: true, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (20, 1), (16, 5), (18, 4)]), ("Hoist", &[(0, 0), (19, 1)]), ("Sides", &[(0, 0), (14, 2), (6, 8)])],
        &[("Submarine hunt", load(&[(20, 1), (14, 2)])), ("Ship attack", load(&[(6, 8)])), ("Rescue", load(&[(19, 1)])), ("Supplies", load(&[(18, 4)])), ("Troops", load(&[(16, 5)]))]),
        own: &[(14, "Mk 54 homing torpedo", "MK54", 276.), (20, "dipping sonar", "SONAR", 240.), (6, "AGM-114 Hellfire", "HELL", 48.)], turns: &[("hawkrotor", vec3(0., 0., 1.62), 27., false), ("hawktail", vec3(-9.75, 0.5, 2.45), 124., true)] },
    Helo { lifts: 28500., top: 140., quick: 0.75, reach: 8.5, cab: 26, glass: true, tilts: true, posts: &aboard::RAMP, fit: (&[("Cabin", &[(0, 0), (16, 24), (16, 16), (17, 12), (18, 36)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 24), (15, 2)])), ("Supplies", load(&[(18, 36), (15, 2)])), ("Medevac", load(&[(17, 12), (15, 2)])), ("Rescue", load(&[(17, 12), (19, 1), (15, 2)]))]),
        own: &[], turns: &[] },
    Helo { lifts: 6700., top: 59., quick: 0.85, reach: 8.5, cab: 4, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 16), (16, 10), (17, 8), (18, 7)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)]), ("Pods", &[(0, 0), (9, 28), (6, 4)])],
        &[("Troops", load(&[(16, 16), (15, 2)])), ("Supplies", load(&[(18, 7), (15, 2)])), ("Medevac", load(&[(17, 8), (15, 2)])), ("Rescue", load(&[(17, 8), (19, 1), (15, 2)])), ("Rockets", load(&[(9, 28)])), ("Missiles", load(&[(6, 4)]))]),
        own: &[(6, "AS.12 wire missile", "AS12", 76.), (9, "2 in rocket", "2IN", 5.)], turns: &[("wessexrotor", vec3(0., 0., 1.95), 23., false), ("wessextail", vec3(-9.55, -0.36, 2.05), 130., true)] },
    Helo { lifts: 5300., top: 78., quick: 1.4, reach: 6.4, cab: 16, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (20, 1), (16, 8), (18, 4)]), ("Hoist", &[(0, 0), (19, 1)]), ("Sides", &[(0, 0), (14, 2), (5, 4)])],
        &[("Submarine hunt", load(&[(20, 1), (14, 2)])), ("Ship attack", load(&[(5, 4)])), ("Rescue", load(&[(19, 1)])), ("Supplies", load(&[(18, 4)])), ("Troops", load(&[(16, 8)]))]),
        own: &[(14, "Mk 46 homing torpedo", "MK46", 231.), (20, "dipping sonar", "SONAR", 160.), (5, "Sea Skua", "SKUA", 145.)], turns: &[("lynxrotor", vec3(0., 0., 1.4), 33., false), ("lynxtail", vec3(-7.75, -0.38, 1.4), 180., true)] },
    Helo { lifts: 10500., top: 63., quick: 0.8, reach: 9.4, cab: 12, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 27), (16, 18), (17, 9), (18, 12)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 27), (15, 2)])), ("Supplies", load(&[(18, 12), (15, 2)])), ("Medevac", load(&[(17, 9), (15, 2)])), ("Rescue", load(&[(17, 9), (19, 1), (15, 2)]))]),
        own: &[], turns: &[("s61rotor", vec3(0., 0., 2.55), 21.3, false), ("s61tail", vec3(-10.55, -0.4, 2.75), 130., true)] },
    Helo { lifts: 8000., top: 72., quick: 1.05, reach: 7.5, cab: 17, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 16), (16, 10), (17, 6), (18, 10)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 16), (15, 2)])), ("Supplies", load(&[(18, 10), (15, 2)])), ("Medevac", load(&[(17, 6), (15, 2)])), ("Rescue", load(&[(17, 6), (19, 1), (15, 2)]))]),
        own: &[], turns: &[("pumarotor", vec3(0., 0., 1.95), -28., false), ("pumatail", vec3(-9.35, 0.4, 1.85), 134., true)] },
    Helo { lifts: 2150., top: 74., quick: 1.6, reach: 5.2, cab: 18, glass: false, tilts: false, posts: &[], fit: (&[("Outriggers", &[(0, 0), (6, 4), (9, 14)]), ("Seats", &[(0, 0), (16, 3)])],
        &[("HOT missiles", load(&[(6, 4)])), ("Rockets", load(&[(9, 14)])), ("Scout", load(&[(16, 3)]))]),
        own: &[(6, "HOT wire missile", "HOT", 24.), (9, "68 mm rocket", "SNEB", 6.)], turns: &[("gazellerotor", vec3(0., 0., 1.45), -40., false)] },
    Helo { lifts: 8300., top: 51., quick: 0.7, reach: 10.5, cab: 3, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (16, 12), (16, 8), (17, 8), (18, 6)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 12)])), ("Supplies", load(&[(18, 6)])), ("Medevac", load(&[(17, 8)])), ("Rescue", load(&[(17, 8), (19, 1)]))]),
        own: &[], turns: &[("mi4rotor", vec3(0., 0., 2.2), -20., false), ("mi4tail", vec3(-10.6, -0.36, 2.45), 120., true)] },
    Helo { lifts: 12900., top: 69., quick: 0.8, reach: 10.6, cab: 19, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (16, 24), (16, 16), (17, 12), (18, 16)]), ("Hoist", &[(0, 0), (19, 1)]), ("Racks", &[(0, 0), (9, 32), (9, 64)])],
        &[("Troops", load(&[(16, 24)])), ("Supplies", load(&[(18, 16)])), ("Medevac", load(&[(17, 12)])), ("Rescue", load(&[(17, 12), (19, 1)])), ("Rockets", load(&[(9, 64)])), ("Armed assault", load(&[(16, 16), (9, 32)]))]),
        own: &[(9, "57 mm S-5 rocket", "S-5", 5.)], turns: &[("mi8rotor", vec3(0., 0., 2.35), -20.1, false), ("mi8tail", vec3(-12.15, 0.42, 2.55), 118., true)] },
    Helo { lifts: 14300., top: 69., quick: 0.85, reach: 10.6, cab: 20, glass: false, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 24), (16, 16), (17, 12), (18, 16)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)]), ("Racks", &[(0, 0), (9, 40), (9, 80), (1, 4)])],
        &[("Troops", load(&[(16, 24), (15, 2)])), ("Supplies", load(&[(18, 16), (15, 2)])), ("Medevac", load(&[(17, 12), (15, 2)])), ("Rescue", load(&[(17, 12), (19, 1), (15, 2)])), ("Rockets", load(&[(9, 80), (15, 2)])), ("Armed assault", load(&[(16, 16), (9, 40), (15, 2)]))]),
        own: &[(9, "80 mm S-8 rocket", "S-8", 15.), (1, "Igla heat missile", "IGLA", 14.)], turns: &[("mi8rotor", vec3(0., 0., 2.35), -20.1, false), ("mi8tail", vec3(-12.15, -0.42, 2.55), 118., true)] },
    Helo { lifts: 12200., top: 89., quick: 1.1, reach: 8.6, cab: 21, glass: false, tilts: false, posts: &aboard::NOSE, fit: (&[("Cabin", &[(0, 0), (16, 8), (17, 4)]), ("Outer wings", &[(0, 0), (9, 64)]), ("Inner wings", &[(0, 0), (9, 64), (3, 2)]), ("Wing tips", &[(0, 0), (6, 4)])],
        &[("Assault", load(&[(9, 128), (6, 4), (16, 8)])), ("Bombs", load(&[(3, 2), (6, 4), (9, 64)])), ("Troops", load(&[(16, 8), (6, 4)]))]),
        own: &[(0, "12.7 mm turret gun", "12.7", 0.), (9, "57 mm S-5 rocket", "S-5", 5.), (6, "9M17 Falanga", "FALN", 32.), (3, "250 kg bomb", "250", 250.)], turns: &[("hindrotor", vec3(0., 0., 2.15), -25.1, false), ("mi8tail", vec3(-11.25, -0.42, 2.4), 118., true)] },
    Helo { lifts: 12500., top: 89., quick: 1.1, reach: 8.6, cab: 21, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (16, 8), (17, 4)]), ("Outer wings", &[(0, 0), (9, 40), (6, 4)]), ("Inner wings", &[(0, 0), (9, 40), (3, 2)]), ("Wing tips", &[(0, 0), (6, 4), (1, 4)])],
        &[("Tank killer", load(&[(6, 8), (9, 40)])), ("Rockets", load(&[(9, 80), (6, 4)])), ("Troops", load(&[(16, 8), (6, 4)]))]),
        own: &[(0, "two 30 mm cannons", "30MM", 0.), (9, "80 mm S-8 rocket", "S-8", 15.), (1, "Igla heat missile", "IGLA", 14.), (6, "9M114 Shturm", "SHTU", 46.), (3, "250 kg bomb", "250", 250.)], turns: &[("hindrotor", vec3(0., 0., 2.15), -25.1, false), ("mi8tail", vec3(-11.25, -0.42, 2.4), 118., true)] },
    Helo { lifts: 14800., top: 64., quick: 0.75, reach: 10.6, cab: 19, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (20, 1), (16, 10), (18, 4)]), ("Hoist", &[(0, 0), (19, 1)]), ("Sides", &[(0, 0), (14, 1)])],
        &[("Submarine hunt", load(&[(20, 1), (14, 1)])), ("Rescue", load(&[(19, 1)])), ("Supplies", load(&[(18, 4)])), ("Troops", load(&[(16, 10)]))]),
        own: &[(14, "AT-1M homing torpedo", "AT1", 560.), (20, "dipping sonar", "SONAR", 300.)], turns: &[("mi8rotor", vec3(0., 0., 2.35), -20.1, false), ("mi8tail", vec3(-12.15, -0.42, 2.55), 118., true)] },
    Helo { lifts: 12800., top: 75., quick: 1.1, reach: 7.9, cab: 22, glass: false, tilts: false, posts: &[], fit: (&[("Cabin", &[(0, 0), (20, 1), (16, 8), (18, 4)]), ("Hoist", &[(0, 0), (19, 1)]), ("Sides", &[(0, 0), (14, 1)])],
        &[("Submarine hunt", load(&[(20, 1), (14, 1)])), ("Rescue", load(&[(19, 1)])), ("Supplies", load(&[(18, 4)])), ("Troops", load(&[(16, 8)]))]),
        own: &[(14, "APR-2 homing torpedo", "APR2", 575.), (20, "dipping sonar", "SONAR", 300.)], turns: &[("kamov", vec3(0., 0., 2.), 29., false), ("kamov", vec3(0., 0., 3.25), -29., false)] },
    Helo { lifts: 11900., top: 83., quick: 1.4, reach: 7.2, cab: 23, glass: true, tilts: false, posts: &[], fit: (&[("Outer wings", &[(0, 0), (6, 12), (9, 40), (1, 4)]), ("Inner wings", &[(0, 0), (6, 12), (9, 40), (8, 2)])],
        &[("Mixed", load(&[(6, 12), (9, 40)])), ("Rockets", load(&[(9, 80)])), ("Escort", load(&[(1, 4), (6, 12)]))]),
        own: &[(0, "30 mm cannon", "30MM", 0.), (9, "80 mm S-8 rocket", "S-8", 15.), (1, "Igla heat missile", "IGLA", 14.), (6, "9K121 Vikhr", "VIKH", 45.), (8, "fuel tank", "TANK", 60.)], turns: &[("ka52rotor", vec3(0., 0., 1.9), 30., false), ("ka52rotor", vec3(0., 0., 3.05), -30., false)] },
    Helo { lifts: 13200., top: 83., quick: 1.2, reach: 8.6, cab: 24, glass: true, tilts: false, posts: &aboard::CHAIN, fit: (&[("Outer wings", &[(0, 0), (6, 16), (1, 4)]), ("Inner wings", &[(0, 0), (9, 40), (8, 2)])],
        &[("Mixed", load(&[(6, 16), (9, 40)])), ("Escort", load(&[(1, 4), (9, 40)])), ("Rockets", load(&[(9, 40)]))]),
        own: &[(0, "30 mm cannon", "30MM", 0.), (9, "80 mm S-8 rocket", "S-8", 15.), (1, "Igla heat missile", "IGLA", 14.), (6, "9M120 Ataka", "ATAK", 50.), (8, "fuel tank", "TANK", 60.)], turns: &[("mi28rotor", vec3(0., 0., 2.), -25., false), ("mi28tail", vec3(-10.6, 0.42, 2.25), 110., true)] },
    Helo { lifts: 7700., top: 75., quick: 1.35, reach: 6.5, cab: 25, glass: true, tilts: false, posts: &aboard::CHAIN, fit: (&[("Outer wings", &[(0, 0), (6, 8), (1, 4)]), ("Inner wings", &[(0, 0), (6, 8), (9, 14)])],
        &[("Mixed", load(&[(6, 8), (9, 14)])), ("Tank killer", load(&[(6, 16)])), ("Escort", load(&[(1, 4), (9, 14)]))]),
        own: &[(0, "23 mm turret gun", "23MM", 0.), (6, "AKD-10", "AKD", 46.), (1, "TY-90 heat missile", "TY90", 20.), (9, "90 mm rocket", "RKT", 14.)], turns: &[("z10rotor", vec3(0., 0., 1.8), 33., false), ("z10tail", vec3(-9.33, -0.42, 1.98), 150., true)] },
    Helo { lifts: 11300., top: 82., quick: 1.1, reach: 8.2, cab: 15, glass: true, tilts: false, posts: &aboard::DOORS, fit: (&[("Cabin", &[(0, 0), (16, 14), (16, 9), (17, 6), (18, 14)]), ("Doors", &[(0, 0), (15, 2)]), ("Hoist", &[(0, 0), (19, 1)])],
        &[("Troops", load(&[(16, 14), (15, 2)])), ("Supplies", load(&[(18, 14), (15, 2)])), ("Medevac", load(&[(17, 6), (15, 2)])), ("Rescue", load(&[(17, 6), (19, 1), (15, 2)]))]),
        own: &[], turns: &[("hawkrotor", vec3(0., 0., 1.62), 27., false), ("hawktail", vec3(-9.75, 0.5, 2.45), 124., true)] }];
pub fn of(kind: usize) -> Option<&'static Helo> { HELOS.get(kind.checked_sub(FIRST)?) }

/// Forward bases: the supply dump behind each front has room for helicopters. As places to start they are counted after all fields and ships, three for the defenders and three for the attackers.
pub const PADS: usize = 6;
pub fn pad(start: usize) -> Option<usize> { start.checked_sub(places()).filter(|k| *k < PADS) }
pub fn pad_red(k: usize) -> bool { k >= PADS / 2 }
fn dump(k: usize) -> usize { k / 3 * 6 + k % 3 * 2 + 1 }
pub fn pad_name(k: usize) -> &'static str { static N: std::sync::Mutex<std::collections::BTreeMap<String, &'static str>> = std::sync::Mutex::new(std::collections::BTreeMap::new()); let s = crate::supply::place(dump(k)); N.lock().unwrap().entry(s.clone()).or_insert_with(|| Box::leak(s.into_boxed_str())) }
/// Where they lie now: they move with the front.
pub fn pads(w: &crate::war::War) -> [Vec2; PADS] { std::array::from_fn(|k| clear(w.spot(dump(k)) + vec2(-90., 0.))) }
/// The nearest place to `p` where a few helicopters can land.
pub fn clear(p: Vec2) -> Vec2 { let l = crate::sim::country(); (0..4000).map(|i| p + Vec2::from_angle(i as f32 * 2.4) * (i as f32).sqrt() * 40.).find(|q| open(l, *q)).unwrap_or(p) }
/// Level, dry and clear of trees and roofs, at every parking place and between them.
fn open(l: &Land, p: Vec2) -> bool { (0..9).all(|i| [-40., -12., 0., 12., 40.].iter().all(|x| { let q = p + vec2(*x, i as f32 * 18. - 72.); !l.sea(q.x, q.y) && l.top(q.x, q.y) - l.height(q.x, q.y) < 0.5 && steep(l, q.x, q.y) < 0.15 })) }
/// Whose side a place to start is on.
pub fn red(start: usize) -> bool { pad(start).map_or(start >= shore(), pad_red) }
/// Where an aircraft can start: its fields and ships, and for a helicopter the forward bases of its side as well.
pub fn places_for(make: usize) -> Vec<usize> { let mut v: Vec<usize> = starts(make).collect(); if of(make).is_some() && !here().sand() { let r = crate::sim::is_red(make) as usize * 3; v.extend((r..r + 3).map(|k| places() + k)) } v }

/// Falls faster than this, slides faster than this, or stands on ground steeper than this, and it breaks: m/s, m/s, rise over run.
const HARD: f32 = 5.; const SKID: f32 = 7.; const STEEP: f32 = 0.27;
fn ramp(a: f32, b: f32, x: f32) -> f32 { crate::land::smooth(a, b, x) }

/// The helicopters each side has in this war. They fly errands by themselves too; the squadrons of the war are in `crews`.
pub fn fleet(red: bool) -> &'static [usize] { match (here().id, red) {
    ("korea51", false) => &[188, 187], ("bering65", false) => &[181, 188, 186, 184, 220, 218], ("bering65", true) => &[206, 207, 223], ("bering30", false) => &[196, 198, 200, 197, 199, 195, 221, 217], ("bering30", true) => &[208, 213, 214, 212, 222], ("vietnam66", false) => &[181, 182, 184, 185, 186], ("vietnam66", true) => &[206], ("vietnam72", false) => &[181, 182, 183, 184, 185, 186], ("vietnam72", true) => &[206, 207], ("yom73", false) => &[181], ("yom73", true) => &[207, 206], ("arctic75", false) => &[181, 184, 186, 217, 218, 219, 220], ("arctic75", true) => &[207, 211, 222, 223],
    ("iran80", false) => &[181, 184, 183], ("iran80", true) => &[207, 209, 205], ("falklands82", false) => &[203, 201, 202], ("falklands82", true) => &[204, 220], ("baltic84", false) => &[181, 202, 217], ("baltic84", true) => &[207, 210, 211, 212, 222, 223],
    ("europe85", false) => &[189, 193, 190, 183, 202], ("europe85", true) => &[208, 210, 209, 212], ("gulf91", false) => &[189, 193, 190, 191, 192, 195, 194], ("gulf91", true) => &[207, 209, 205], ("taiwan", false) => &[193, 181, 191, 195, 194, 219, 217, 220], ("taiwan", true) => &[208],
    ("korea30", false) => &[196, 198, 197, 200, 199, 195, 221, 217], ("korea30", true) => &[208, 209], ("taiwan30", false) => &[196, 198, 197, 200, 199, 195, 221, 217], ("taiwan30", true) => &[216, 215, 208, 212], ("arctic30", false) => &[196, 198, 200, 197, 199, 195, 221, 217], ("arctic30", true) => &[208, 213, 214, 212, 222], _ => &[] } }
/// Helicopters and patrol aircraft have work of their own, and nothing of what the squadrons of fighters do.
pub fn own_way(make: usize) -> bool { of(make).is_some() || crate::asw::hunts(make) }
/// What a helicopter is sent to do: the jobs its cabin is made for, and those its weapons are made for, as far as this war has them.
pub fn duties(make: usize, red: bool) -> Vec<Duty> { let v = crate::war::duties(red); let arms = |k: usize| loads(make).iter().any(|l| l.1[k] > 0); crate::war::jobs(red).iter().copied().filter(|d| fits(*d, make).is_some()).chain(v.iter().copied().filter(|d| match d { Duty::Support | Duty::Column => arms(6) || arms(9), Duty::Strike => arms(6), Duty::Ships => arms(5), _ => false })).chain((crate::asw::deep() && crate::asw::hunts(make)).then_some(Duty::Subs)).collect() }
/// Who meets it in a fight: a machine of the other side with weapons like its own.
pub fn rival(make: usize) -> usize { let armed = |k: usize| AIR[k].rounds > 0.; let far = |k: usize| (HELOS[k - FIRST].top - HELOS[make - FIRST].top).abs() + (AIR[k].old != AIR[make].old) as u8 as f32 * 40. + (armed(k) != armed(make)) as u8 as f32 * 99.; (FIRST..FIRST + HELOS.len()).filter(|k| crate::sim::is_red(*k) != crate::sim::is_red(make)).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap() }
const CALLS: [[&str; PADS / 2]; 2] = [["Dustoff 64", "Rattler 21", "Muleskinner 7"], ["Transport 12", "Transport 27", "Transport 41"]];

impl Jet {
    /// The stick and the lever for a computer pilot: towards `to` at `want` m/s, `high` metres over the treetops. Standing still over the place needs `want` to go down with the distance.
    pub(crate) fn guide(&self, land: &Land, to: Vec3, want: f32, high: f32) -> Ctl {
        let d = (to - self.pos).truncate(); let flat = self.f.truncate().normalize_or(Vec2::Y); let ahead = self.vel.truncate().dot(flat); let far = d.length(); let u = if far > 4. { d / far } else { flat }; let off = flat.perp_dot(u).atan2(flat.dot(u));
        let want = if off.abs() > 0.7 && ahead < 14. && far > 4. { 0. } else { want.min(AIR[self.kind].dive.min(of(self.kind).map_or(50., |h| h.top * 0.95))) }; let c = Ctl { pitch: ((ahead - want) * 0.09).clamp(-1., 1.), ..Default::default() };
        // the ground on the way, so that it climbs in time
        let top = [0f32, 3., 6., 10.].iter().map(|t| { let p = self.pos.truncate() + self.vel.truncate() * *t; land.top(p.x, p.y) }).fold(f32::MIN, f32::max); let rise = ((top + high - self.pos.z) * 0.35).clamp(-6., 7.); let c = Ctl { power: lever(rise), ..c };
        if ahead < 12. { Ctl { yaw: (-off * 1.6).clamp(-1., 1.), ..c } } else { Ctl { roll: (-off * 1.4).clamp(-0.8, 0.8), ..c } }
    }
}
/// Where the collective goes to climb or sink this fast, in m/s. Within half a metre a second it holds the height.
fn lever(rise: f32) -> f32 { 0.6 + if rise > 0.5 { (rise / 27.).max(0.045) } else if rise < -0.4 { (rise / 14.).min(-0.045) } else { 0. } }
impl Fight {
    /// The autopilot of a helicopter works the lever for the height, and the stick for speed and heading.
    pub(crate) fn hover(&self, c: &mut Ctl) {
        let j = &self.jets[0]; let v = j.vel.truncate().dot(j.f.truncate().normalize_or(Vec2::Y)); if let Some(z) = self.hold.height { c.power = lever(((z - j.pos.z) * 0.4).clamp(-4., 5.)) } if let Some(s) = self.hold.speed { if c.pitch == 0. && s > 12. { c.pitch = ((v - s) * 0.06).clamp(-0.6, 0.6) } }
        if let Some(h) = self.hold.heading { let off = (h - j.heading() + 540.).rem_euclid(360.) - 180.; if v < 12. { if c.yaw == 0. { c.yaw = (off * 0.04).clamp(-0.6, 0.6) } } else { c.roll = (off * 0.03).clamp(-0.5, 0.5) } }
    }
    /// Which forward base an aircraft stands on or near.
    fn near_pad(&self, p: Vec3, red: bool) -> Option<usize> { (0..PADS).find(|k| pad_red(*k) == red && self.pads[*k].distance(p.truncate()) < 150.) }
    /// The place of wingman `k` on the forward base where he stands.
    pub(crate) fn beside(&self, i: usize, k: usize) -> Option<Vec3> { let j = &self.jets[i]; let n = self.near_pad(j.pos, j.enemy)?; Some(self.stand(n, self.spot + k)) }
    fn stand(&self, n: usize, spot: usize) -> Vec3 { let q = self.pads[n] + crate::ramp::spot(None, FIRST, spot).0 - crate::ramp::PAD; self.land.ground(q.x, q.y) + Vec3::Z * WHEELS }
    /// A wingman goes when the leader has gone.
    pub(crate) fn lift_off(&mut self, i: usize, k: usize, slot: Vec3) -> Option<Ctl> {
        let boss = self.jets[i].boss; if self.jets[boss].aloft < 2.5 * k as f32 { self.hold_place(i, k); self.jets[i].spool = self.jets[boss].spool; return None } let host = self.role == crate::sim::Role::Host; self.airborne(i); let j = &mut self.jets[i]; if host { j.pos += slot + Vec3::Z * 15. } j.pos.z += 0.4; j.vel = Vec3::Z * 2.; Some(Ctl { power: 0.75, ..Default::default() })
    }
    /// Helicopters of both sides that carry people and boxes between their fields and the forward bases, all day long.
    pub(crate) fn errands(&mut self) { if self.pads[0] == Vec2::ZERO { return } for red in [false, true] { let v: Vec<usize> = fleet(red).iter().copied().filter(|k| fits(Duty::Lift, *k).is_some() && !crate::asw::hunts(*k)).take(2).collect(); for k in 0..if v.is_empty() { 0 } else { PADS / 2 } {
        let mut j = Jet::new(Vec3::ZERO, 0., 0., red); j.kind = v[k % v.len()]; (j.call, j.foe, j.spool, j.power) = (CALLS[red as usize][k], None, 1., 0.6); (j.fuel, j.rounds) = (j.full(), j.air().rounds); self.jets.push(j); let i = self.jets.len() - 1; let t = 0.15 + 0.7 * self.rng.f(); self.set_out(i, t);
    } } }
    /// Put one on its way to the front, `t` of the way there.
    fn set_out(&mut self, i: usize, t: f32) { let red = self.jets[i].enemy; let (a, b) = (self.field_of(i), self.dump_of(i)); let p = a.lerp(b, t); let high = self.land.top(p.x, p.y) + 90.; let j = &mut self.jets[i]; let f = (b - a).truncate().normalize_or(Vec2::Y); (j.pos, j.f, j.r, j.u, j.vel, j.ground, j.post, j.enemy) = (p.truncate().extend(high), f.extend(0.), vec3(f.y, -f.x, 0.), Vec3::Z, (f * 40.).extend(0.), false, b, red) }
    /// The forward base it flies to, and the field behind it.
    fn dump_of(&self, i: usize) -> Vec3 { let j = &self.jets[i]; let k = CALLS[j.enemy as usize].iter().position(|c| *c == j.call).unwrap_or(0) + j.enemy as usize * PADS / 2; self.stand(k, 5 + k % 3) }
    fn field_of(&self, i: usize) -> Vec3 { let (p, red) = (self.dump_of(i), self.jets[i].enemy); homes(red).iter().min_by(|a, b| a.at.distance(p.truncate()).total_cmp(&b.at.distance(p.truncate()))).map_or(p, |b| b.world(300., 420.) + Vec3::Z * WHEELS) }
    /// One errand after another: over the trees to the place, down on it, a minute with the doors open, and back.
    pub(crate) fn errand(&mut self, i: usize, dt: f32) -> Ctl {
        let full = self.jets[i].full(); let there = self.jets[i].post; let j = &mut self.jets[i]; j.fuel = full * 0.7; let d = (there - j.pos).truncate().length(); let v = j.vel.truncate().length();
        if j.ground { let was = j.busy; j.busy += dt; if was < 0. { return Ctl { power: 0.8, ..Default::default() } } if j.busy < 60. { return Ctl { power: 0.1, brake: 1., ..Default::default() } } j.busy = -9.; let (a, b) = (self.field_of(i), self.dump_of(i)); let p = self.jets[i].pos; self.jets[i].post = if p.distance(b) < p.distance(a) { a } else { b }; return Ctl { power: 0.8, ..Default::default() } }
        j.busy = 0.; let high = j.pos.z - self.land.height(j.pos.x, j.pos.y) - WHEELS; let mut c = j.guide(self.land, there, if high < 22. && d > 40. { 0. } else { (d * 1.6).sqrt().min(52.) }, if d < 400. { 28. } else { 60. }); if d < 10. && v < 3.5 { c.power = lever(if high > 9. { -2.5 } else { -1.2 }) } c
    }
    /// On a server the errands go on: a lost helicopter is replaced after a while, far from every player.
    pub(crate) fn refit(&mut self, dt: f32) { if self.role != crate::sim::Role::Host { return } for i in 1..self.jets.len() { let j = &self.jets[i]; if j.dead && j.rotor() && j.lead.is_none() && !self.human(i) && CALLS[j.enemy as usize].contains(&j.call) && self.rng.f() < dt / 900. && self.closest(self.field_of(i).truncate()) > 20000. { let old = &self.jets[i]; let (kind, call, red) = (old.kind, old.call, old.enemy); let mut j = Jet::new(Vec3::ZERO, 0., 0., red); (j.kind, j.call, j.spool, j.power) = (kind, call, 1., 0.6); self.jets[i] = j; self.set_out(i, 0.02) } } }
}

/// The standard load for a job, if the helicopter has one that fits.
pub fn fits(d: Duty, make: usize) -> Option<usize> {
    let worth = |l: &crate::sim::Load| if let Some(w) = need(d) { (l[w] > 0) as u32 } else if !own_way(make) { 0 } else { match d { Duty::Support | Duty::Column | Duty::Strike => l[6] as u32 * 10 + l[9] as u32, Duty::Ships => l[5] as u32, Duty::Subs => l[14] as u32, _ => 0 } };
    let v = loads(make); let best = v.iter().map(|l| worth(&l.1)).max().filter(|w| *w > 0)?; v.iter().position(|l| worth(&l.1) == best)
}
/// Only a helicopter can do it. Pilots are also saved by covering them, so that one is not among them.
pub fn cabin_job(d: Duty) -> bool { need(d).is_some() && d != Duty::Rescue }
/// The row of STORES a job cannot do without.
pub(crate) fn need(d: Duty) -> Option<usize> { Some(match d { Duty::Lift => 16, Duty::Supply => 18, Duty::Medevac => 17, Duty::Rescue => 19, _ => return None }) }
impl Fight {
    /// Whoever stands with a helicopter at the smoke of a landing zone lets people in or out. With a hoist the wounded and the lost also come up while it hovers.
    pub(crate) fn cabin(&mut self, dt: f32) { for i in 0..self.jets.len() {
        let j = &self.jets[i]; if !j.rotor() || j.dead || !self.human(i) { continue } let (at, slow, hoist) = (j.pos, j.speed() < 3., j.stores[19] > 0); let high = at.z - self.land.height(at.x, at.y); let hangs = hoist && !j.ground && high < 40. && slow;
        // what there is to do right here: the task, which of its places this is, and the row of the target
        let job = self.orders.iter().enumerate().filter(|(_, o)| !o.closed && o.task.red == j.enemy && need(o.task.duty).is_some()).find_map(|(n, o)| o.targets.clone().enumerate().take(if o.task.duty == Duty::Rescue { 1 } else { 2 }).find(|(_, t)| { let q = &self.targets[*t]; q.hp > 0. && !q.gone && q.pos.truncate().distance(at.truncate()) < if hangs { 35. } else { 70. } }).map(|(k, t)| (n, o.task.duty, k, t)));
        let j = &mut self.jets[i]; let Some((n, duty, k, t)) = job.filter(|_| j.ground && slow || hangs) else { j.busy = 0.; continue }; let first = j.busy == 0.; let was = j.busy; j.busy += dt; let row = need(duty).unwrap();
        let picks = duty == Duty::Rescue || duty == Duty::Medevac && k == 0; if hangs && !picks { j.busy = 0.; continue } let fits = match duty { Duty::Rescue => true, Duty::Medevac if k == 0 => j.stores[17] > j.hurt, Duty::Medevac => j.hurt > 0, _ => j.stores[row] > 0 };
        if !fits { if first { self.tell(i, match duty { Duty::Lift => "Crew chief: we have no soldiers aboard.", Duty::Supply => "Crew chief: there is nothing left to unload.", _ if k == 0 => "Crew chief: we have no stretchers for them.", _ => "Hospital: nobody aboard for us? Fetch them at the smoke first." }) } continue }
        if first { self.tell(i, match duty { Duty::Lift => "Crew chief: go, go, go! Hold her still.", Duty::Supply => "Crew chief: unloading. Hold her still.", _ if hangs => "Crew chief: hoist is going down. Hold the hover.", _ if picks => "Crew chief: they are coming aboard. Hold her still.", _ => "Hospital: we have them. Hold still." }) }
        let long = match duty { Duty::Lift => 7., Duty::Supply => 15., _ if hangs => 20., _ => 10. }; let j = &mut self.jets[i]; if j.busy < long || was >= long { continue }
        // whoever is left at the second place gets the rest
        let left = self.orders[n].targets.clone().take(2).filter(|t| self.targets[*t].hp > 0.).count().max(1) as u32; match duty { Duty::Lift | Duty::Supply => j.stores[row] -= j.stores[row].div_ceil(left), Duty::Medevac if k == 0 => j.hurt = j.stores[17].min(6), Duty::Medevac => j.hurt = 0, _ => {} }
        if self.role != Role::Guest { (self.targets[t].hp, self.targets[t].gone) = (0., true) }
        self.tell(i, match duty { Duty::Lift => "Crew chief: all out. Clear to lift!", Duty::Supply => "Crew chief: that is their share. Clear to lift!", Duty::Rescue => "Crew chief: we have him! Clear to go. Take him home.", _ if picks => "Crew chief: wounded aboard. To the hospital, and be gentle.", _ => "Hospital: all of them made it. Thank you." })
    } }
}

impl Jet {
    pub fn rotor(&self) -> bool { of(self.kind).is_some() }
    /// Sinking into its own downwash: straight down, fast, with power on. The way out is forward.
    pub fn settling(&self) -> bool { self.rotor() && !self.ground && self.vel.z < -5.5 && self.vel.truncate().length() < 9. && self.fuel > 0. }
    /// One step of a helicopter. The throttle is the collective: 0.6 holds the height, more climbs, less sinks. The stick leans it, and let go of it stops in a hover or keeps its speed when it is under way.
    /// `spool` is the speed of the rotor, from 0 to a little over 1. Gives back why it crashed, if it did.
    pub(crate) fn whirl(&mut self, h: &Helo, c: &Ctl, land: &Land, decks: &[Deck], dt: f32) -> Option<&'static str> {
        self.turned += self.spool * dt; (self.gear, self.gear_at, self.power) = (true, 1., c.power); let rho = (-self.pos.z / 9000.).exp(); let m = self.mass(); let [left, right] = self.harm.push(self.kind); let engine = if self.fuel > 0. && self.lit >= 1. { (left + right) / 2. } else { 0. };
        let (floor, base, moved, deck) = surface(land, decks, self.pos); let high = self.pos.z - floor - WHEELS; let near = decks.iter().find(|d| d.pos.truncate().distance(self.pos.truncate()) < 500.).map_or(Vec3::ZERO, |d| d.vel());
        let v = self.vel - near; let flat = self.f.with_z(0.).normalize_or(Vec3::Y); let side = flat.cross(Vec3::Z); let (ahead, across) = (v.dot(flat), v.dot(side)); let along = ahead.hypot(across); let fast = ahead.abs() / h.top;

        // the rotor: the engine drives it, and without one the air from below does, for as long as the collective is down
        if engine > 0. { self.spool += (1. - self.spool).clamp(-dt * 0.5, dt / 8.) * (self.power > 0.02 || self.spool > 0.1) as u8 as f32; self.fuel = (self.fuel - AIR[self.kind].burn * (0.45 + 0.55 * c.power) * dt).max(0.) }
        else if self.turning && self.fuel > 0. { self.spool = (self.spool + if self.lit > 0.35 { dt / 30. } else { 0. }).min(0.3) }
        else { let wind = (-self.vel.z / 9.).clamp(0., 1.4) * 0.13 + ramp(8., 30., along) * 0.03; self.spool = (self.spool + (wind - 0.035 - 0.30 * (c.power - 0.12).max(0.)) * dt * if self.ground { 0. } else { 1. } - if self.ground { self.spool * dt * 0.1 } else { 0. }).clamp(0., 1.12) }

        // what it can lift: thin air, a slow rotor and damage take from it, moving air and the ground close below add to it
        let cushion = 1. + 0.18 * (-high.max(0.) / h.reach).exp() * (1. - ramp(8., 20., along)); let sink = if self.settling() { ramp(5., 7., -self.vel.z) * (1. - ramp(12., 18., -self.vel.z)) * (1. - ramp(5., 9., along)) * 0.75 } else { 0. };
        let most = h.lifts * G / m * rho.powf(0.8) * self.spool.powi(2) * cushion * (1. + 0.22 * ramp(6., 22., along)) * (1. - sink) * if engine > 0. { 0.35 + 0.65 * engine } else { 1. };
        let up = c.power - 0.6; let climb = if up.abs() < 0.04 { 0. } else if up > 0. { up * 27. } else if engine > 0. { up * 14. } else { up * 26. }; let tilt = if h.tilts { self.nod * 0.75 } else { 0. }; let axis = self.u * tilt.cos() - self.f * tilt.sin(); let need = ((G + (climb - self.vel.z) * 1.4) / axis.z.max(0.5)).max(0.); let lift = if self.ground && (up <= 0.02 || self.spool < 0.9) { 0. } else { need.min(most) };

        // how it leans. Level flight at speed takes a lowered nose, and nobody can lower it past the top speed for long
        let still = (1. - ramp(9., 15., along)) * (1. - ramp(0.05, 0.3, c.pitch.abs().max(c.roll.abs()))); let nose = -0.15 * fast * fast * ahead.signum(); let push = if c.pitch < 0. { 0.34 * (1. - ramp(0.8, 1.05, fast)) } else { 0.36 };
        let pitch = (nose + c.pitch * push) * (1. - still) + (ahead * 0.055).clamp(-0.2, 0.2) * still; let bank = c.roll * 0.85 * (0.45 + 0.55 * ramp(5., 25., along)) * (1. - still) - (across * 0.055).clamp(-0.2, 0.2) * still;
        let (mut p, mut b) = (if h.tilts { self.nod } else { self.f.z.clamp(-1., 1.).asin() }, (-self.r.z).atan2(self.u.z)); let firm = 1. - 0.6 * self.harm.part[crate::harm::STICK]; let t = (dt * 2.6 * h.quick * firm).min(1.); if self.ground { (p, b) = (p * (1. - dt * 4.), b * (1. - dt * 4.)) } else { p += (pitch - p) * t; b += (bank - b) * t }
        // without its tail rotor the body turns the other way, and only speed holds it straight
        let tail = self.harm.gone(FIN); let spin = if tail { 2.2 * lift / G * (1. - ramp(14., 28., along)) } else { c.yaw * (0.9 - 0.65 * ramp(10., 30., along)) }; // a tiltrotor leans its engines where a helicopter leans itself, so the cabin stays nearly level
        if h.tilts { self.nod = p; p *= 0.25; self.vert_at = 1. - ramp(12., 80., along) } let turn = spin + b.tan() * G / along.max(14.) * ramp(8., 22., along); self.spin += (turn - self.spin) * (dt * 3. * h.quick).min(1.); if self.ground { self.spin = 0. }
        let a = self.f.x.atan2(self.f.y) + self.spin * dt; let flat = vec3(a.sin(), a.cos(), 0.); let (sp, cp) = p.sin_cos(); let (sb, cb) = b.sin_cos(); self.f = flat * cp + Vec3::Z * sp; let r = flat.cross(Vec3::Z); let u = r.cross(self.f); (self.r, self.u) = (r * cb - u * sb, u * cb + r * sb);

        let drag = G * 0.151 / (h.top * h.top); let slip = v.dot(r) * ramp(10., 24., along); let acc = axis * lift - v * v.length() * drag - r * slip * 0.9 - Vec3::Z * self.vel.z * 0.05; self.g = acc.dot(self.u) / G; self.aoa = 0.;
        if self.ground { let slide = self.vel - base; self.vel = base + slide * (1. - dt * (1. + 6. * c.brake.max(1. - c.power))).max(0.) } self.vel += (acc - Vec3::Z * G) * dt; if self.ground { self.vel.z = self.vel.z.max(0.) }
        let was = self.pos; let step = self.rest + if self.ground { if let Some(d) = deck.map(|k| &decks[k]) { let old = self.vel; (self.f, self.r, self.u, self.vel) = (d.swing(self.f), d.swing(self.r), d.swing(self.u), d.swing(old)) } (self.vel - base) * dt + moved } else { self.vel * dt }; self.pos += step; self.rest = step - (self.pos - was);

        let (floor, base, _, deck) = surface(land, decks, self.pos); let rest = floor + WHEELS; let (x, y) = (self.pos.x, self.pos.y); let v = self.vel - base;
        if self.ground { if self.pos.z > rest + 0.15 || v.z > 0.2 { self.ground = false } else { self.pos.z = rest; if deck.is_none() && land.sea(x, y) { return Some("Rolled off into the sea") } } return None }
        if deck.is_none() && crate::london::hit(self.pos) { return Some("Flew into a building") }
        // the blades reach further than the body, so trees and roofs beside a clearing count too
        if deck.is_none() && self.pos.z < rest + 40. && !Land::paved(self.pos) { let k = h.reach * 0.8; if [vec2(0., 0.), vec2(k, 0.), vec2(-k, 0.), vec2(0., k), vec2(0., -k)].iter().any(|o| { let (x, y) = (x + o.x, y + o.y); let top = land.top(x, y); top - land.height(x, y) > 2.5 && self.pos.z + 1.5 < top }) { return Some("The rotor hit something") } }
        if self.pos.z > rest || v.z > 0. { return None }
        if deck.is_some() && self.pos.z < rest - 1.5 { return Some("Flew into the ship") } if deck.is_none() && land.sea(x, y) { return Some("Went into the sea") }
        if v.z < -HARD { return Some("Came down too hard") } if v.truncate().length() > SKID + if self.f.z > -0.05 && (deck.is_some() || Land::paved(self.pos)) { 14. } else { 0. } { return Some("Touched down with too much speed") } if self.r.z.abs() > 0.3 || self.f.z < -0.25 { return Some("Hit the ground out of balance") }
        if deck.is_none() && steep(land, x, y) > STEEP { return Some("Rolled over on the slope") }
        (self.ground, self.pos.z, self.vel.z) = (true, rest, base.z); None
    }
}
/// Rise over run of the ground here.
pub fn steep(land: &Land, x: f32, y: f32) -> f32 { let h = |a: f32, b: f32| land.height(x + a, y + b); vec2(h(4., 0.) - h(-4., 0.), h(0., 4.) - h(0., -4.)).length() / 8. }

/// Every aircraft with wings, for the checks that ask about wings.
#[cfg(test)] pub fn winged() -> impl Iterator<Item = usize> + Clone { (0..AIR.len()).filter(|k| of(*k).is_none()) }
#[cfg(test)]
mod tests {
    use super::*; use crate::land;
    const DT: f32 = 1. / 60.;
    fn up(kind: usize, high: f32) -> (Jet, &'static Land) { land::go("taiwan"); let b = &land::here().bases[0]; let l: &'static Land = crate::sim::country(); let p = b.world(0., 0.); let mut j = Jet::new(p + Vec3::Z * (WHEELS + high), 0., 0., false); (j.kind, j.fuel, j.stores, j.ground) = (kind, AIR[kind].inside, [0; crate::sim::SLOTS], high == 0.); if high > 0. { j.spool = 1. } (j, l) }
    fn fly(j: &mut Jet, l: &Land, secs: f32, c: Ctl) -> Option<&'static str> { let h = of(j.kind).unwrap(); for _ in 0..(secs / DT) as usize { if let Some(w) = j.whirl(h, &c, l, &[], DT) { return Some(w) } } None }
    fn all() -> std::ops::Range<usize> { FIRST..FIRST + HELOS.len() }

    #[test] fn a_helicopter_lifts_off_hovers_and_lands() { for k in all() { let (mut j, l) = up(k, 0.); let z = j.pos.z; let n = AIR[k].name;
        assert!(fly(&mut j, l, 2., Ctl { power: 0.8, ..Default::default() }).is_none()); assert!(j.ground, "{n} jumped up before its rotor turned"); assert!(fly(&mut j, l, 14., Ctl { power: 0.8, ..Default::default() }).is_none()); assert!(j.pos.z > z + 15., "{n}: {}", j.pos.z - z);
        fly(&mut j, l, 3., Ctl { power: 0.6, ..Default::default() }); let q = j.pos; fly(&mut j, l, 10., Ctl { power: 0.6, ..Default::default() }); assert!(j.pos.distance(q) < 2., "{n} drifts {}", j.pos.distance(q));
        for _ in 0..60 { if j.ground { break } let low = j.pos.z - z < 12.; assert_eq!(fly(&mut j, l, 1., Ctl { power: if low { 0.48 } else { 0.3 }, ..Default::default() }), None, "{n}") } assert!(j.ground, "{n} never came down") } }
    #[test] fn the_stick_let_go_stops_a_hover_and_keeps_a_cruise() { for k in all() { let (mut j, l) = up(k, 300.); let n = AIR[k].name; let go = |j: &mut Jet, s: f32, pitch: f32| { assert_eq!(fly(j, l, s, Ctl { power: 0.6, pitch, ..Default::default() }), None) };
        go(&mut j, 1.2, -0.5); go(&mut j, 14., 0.); assert!(j.speed() < 1., "{n} still does {}", j.speed()); go(&mut j, 40., -1.); let v = j.speed(); let top = of(k).unwrap().top; assert!((0.85..1.15).contains(&(v / top)), "{n} does {v}, not {top}"); go(&mut j, 10., 0.); assert!(j.speed() > v * 0.8, "{n} lost its speed"); } }
    /// Pads on dry level ground, a flight from each, back down on it, and a crew that comes.
    #[test] fn helicopters_work_from_forward_bases() { for id in ["taiwan", "vietnam72", "korea51", "gulf91"] { land::go(id); let w = crate::war::War::new(3, 1); let v = places_for(FIRST); assert!(v.len() > starts(FIRST).len(), "{id}");
        for s in v.into_iter().filter(|s| pad(*s).is_some()) { let mut f = crate::sim::Fight::war(&w, &w.roam(false), None, s, [0; crate::sim::SLOTS], 5).flying(FIRST); f.park(s, 1); let who = format!("{id} {}", crate::sim::start_name(s)); let p = f.jets[0].pos; assert!(!f.land.sea(p.x, p.y), "{who} in the sea"); for n in 0..4 { f.park(s, n); let q = f.jets[0].pos; assert!(steep(f.land, q.x, q.y) < STEEP && f.land.top(q.x, q.y) - f.land.height(q.x, q.y) < 1., "{who}, place {n}, slope {}", steep(f.land, q.x, q.y)) } f.park(s, 1);
            assert_eq!((f.stands_at(), f.parked()), (Some(s), Some(1)), "{who}"); assert!(!f.calls().iter().any(|c| c.0 == crate::ramp::Call::Taxi)); f.jets.truncate(1); f.targets.clear(); for (secs, power) in [(16, 0.75), (40, 0.49)] { for _ in 0..secs * 30 { f.step(Ctl { power, ..Default::default() }, 1. / 30.); if f.flew && f.jets[0].ground { break } } }
            assert!(f.jets[0].ground && !f.jets[0].dead && f.flew, "{who}: {:?}", f.over); assert_eq!(f.parked(), Some(1), "{who}"); f.jets[0].fuel = 50.; f.call(crate::ramp::Call::Service); for _ in 0..60 * 20 { f.step(Ctl::default(), 1. / 20.) } assert!(f.jets[0].fuel > 500., "{who}") } } }
    /// Every job from the forward base to its end, by a helicopter that is set down at each smoke in turn.
    #[test] fn cabin_jobs_can_be_done() { for id in ["vietnam72", "korea51", "gulf91"] { land::go(id); let w = crate::war::War::new(3, 1); for d in crate::war::jobs(false).iter().copied() {
        let t = w.own(d, w.line(1), false); let s = places() + 1; let mut f = Fight::war(&w, &t, None, s, loads(FIRST)[fits(d, FIRST).unwrap()].1, 5).flying(FIRST); f.jets.truncate(1); let r = f.orders[0].targets.clone(); let who = format!("{id} {d:?}"); assert!(f.goal() == (0, r.clone().filter(|k| f.targets[*k].must).count()), "{who} {:?}", f.goal());
        for k in r.clone().skip(2) { let q = &mut f.targets[k]; if d != Duty::Rescue { assert!(!q.must && q.pos.distance(f.targets[r.start].pos) > 900., "{who}") } else { q.hp = 0. } let _ = k; }
        for k in r.clone().take(if d == Duty::Rescue { 1 } else { 2 }) { let p = f.targets[k].pos; assert!(steep(f.land, p.x, p.y) < STEEP && !f.land.sea(p.x, p.y), "{who}: no place to land"); if d == Duty::Medevac { assert_eq!(f.steer_to(0).1.truncate(), p.truncate(), "{who} steers elsewhere"); } let hangs = d == Duty::Rescue; let hover = p + Vec3::Z * 20.; f.flew = true; for _ in 0..30 * 24 { let j = &mut f.jets[0]; (j.pos, j.vel, j.ground, j.fuel, j.hp) = (if hangs { hover } else { p + Vec3::Z * WHEELS }, Vec3::ZERO, !hangs, 500., 100.); f.cabin(1. / 30.) } assert!(f.targets[k].hp <= 0., "{who}, place {}: {:?}", k - r.start, f.radio.last()) }
        assert_eq!(f.share(0), 1., "{who}"); let mut after = crate::war::War::new(3, 1); let was = after.fronts[t.front].roc; after.report(&t, 1.); assert!(after.fronts[t.front].roc > was, "{who} changes nothing");
        if d != Duty::Rescue { let mut f = Fight::war(&w, &t, None, s, [0; crate::sim::SLOTS], 5).flying(FIRST); let p = f.targets[r.start].pos; for _ in 0..30 * 24 { let j = &mut f.jets[0]; (j.pos, j.vel, j.ground) = (p + Vec3::Z * WHEELS, Vec3::ZERO, true); f.cabin(1. / 30.) } assert!(f.targets[r.start].hp > 0., "{who} with an empty cabin") } } } }
    /// In every war from Korea on, wherever the front may be: no base in the woods.
    #[test] fn no_forward_base_lies_in_the_woods() { let mut bad = vec![]; for w in crate::land::wars().iter().filter(|w| w.year > 1950) { land::go(w.id); for s in 1..7 { let mut q = crate::war::War::new(s * 13, 1); for f in &mut q.fronts { f.line = s as f32 / 7. } for (k, p) in pads(&q).into_iter().enumerate() { if !open(crate::sim::country(), p) { bad.push(format!("{} {} {p}", w.id, pad_name(k))) } } } } assert!(bad.is_empty(), "{} of them: {bad:#?}", bad.len()) }
    /// Computer pilots land at the forward base, unload and get back, and wingmen stay with a leader who lifts off, flies, stops and flies on.
    #[test] fn a_low_helicopter_is_hard_to_find() {
        land::go("taiwan"); let w = crate::war::War::new(9, 1); let mut f = Fight::war(&w, &w.roam(false), None, places() + 1, loads(FIRST)[0].1, 1).flying(FIRST); let far = |f: &mut Fight, up: f32, d: f32| { let p = vec2(0., 30000.); f.jets.truncate(1); let mut m = Jet::new(vec3(p.x + d, p.y, f.land.top(p.x + d, p.y) + 2500.), 0., 200., true); m.foe = None; f.jets.push(m); let g = f.land.height(p.x, p.y); let j = &mut f.jets[0]; (j.pos, j.ground, j.aloft) = (p.extend(g + up), false, 500.); f.nearest_foe(1) };
        assert_eq!((far(&mut f, 80., 9000.), far(&mut f, 80., 3000.), far(&mut f, 1500., 9000.)), (None, Some(0), Some(0)));
    }
    #[test] fn errands_and_wingmen_get_there() {
        land::go("vietnam72"); let w = crate::war::War::new(9, 1); let mut f = Fight::war(&w, &w.roam(false), None, places() + 1, loads(FIRST)[0].1, 1).flying(FIRST); let v: Vec<usize> = (1..f.jets.len()).filter(|i| f.jets[*i].rotor() && !f.jets[*i].enemy).collect(); assert_eq!(v.len(), 3);
        for i in &v { let (a, b) = (f.field_of(*i), f.dump_of(*i)); let p = b.lerp(a, 0.04); let high = f.land.top(p.x, p.y) + 60.; f.jets[*i].pos = p.truncate().extend(high) } let mut stood = [0f32; 3]; for _ in 0..500 * 20 { for i in &v { let c = f.errand(*i, 0.05); let l = f.land; if let Some(why) = f.jets[*i].step(&c, l, &[], 0.05) { panic!("{}: {why} {:?}", f.jets[*i].call, f.jets[*i].pos) } } for (n, i) in v.iter().enumerate() { if f.jets[*i].ground { stood[n] += 0.05 } } }
        for (n, i) in v.iter().enumerate() { let j = &f.jets[*i]; assert!((55. ..140.).contains(&stood[n]) && !j.ground && j.post.distance(f.field_of(*i)) < 5., "{} stood {} s, now at {:?} for {:?}", j.call, stood[n], j.pos, j.post) }
        let mut f = f.with_wingmen(2); f.targets.clear(); let v: Vec<usize> = f.wingmen().collect(); let fly = |f: &mut Fight, secs: i32, c: Ctl| { for _ in 0..secs * 20 { let j = &f.jets[0]; let g = j.guide(f.land, j.pos + j.f * 900., 0., 70.); f.step(if c.power == 0.6 { Ctl { power: g.power, ..c } } else { c }, 0.05); let j = &f.jets[0]; if f.over.is_some() { panic!("{:?} at {:.1} s, {:?} v {:?} ground {} trees {} up {}", f.over, f.t, j.pos, j.vel, f.land.height(j.pos.x, j.pos.y), f.land.top(j.pos.x, j.pos.y), j.u) } } }; f.cleared = true; assert!(v.iter().all(|i| f.jets[*i].pos.distance(f.jets[0].pos) > 15.));
        fly(&mut f, 12, Ctl { power: 0.1, ..Default::default() }); fly(&mut f, 50, Ctl { power: 0.85, ..Default::default() }); fly(&mut f, 60, Ctl { power: 0.6, pitch: -0.5, ..Default::default() }); for (what, c, secs) in [("under way", Ctl { power: 0.6, ..Default::default() }, 30), ("in a hover", Ctl { power: 0.6, brake: 1., pitch: 0.4, ..Default::default() }, 40), ("again", Ctl { power: 0.6, pitch: -0.4, ..Default::default() }, 60)] {
            fly(&mut f, secs, c); assert!(f.over.is_none(), "{what}: {:?}", f.over); for i in &v { let far = f.jets[*i].pos.distance(f.jets[0].pos); assert!(!f.jets[*i].dead && far < 320., "{what}: wingman {far} m away, {:?}", f.jets[*i].vel) } }
    }
    #[test] fn a_dead_engine_is_not_the_end() { for k in all() { let (mut j, l) = up(k, 250.); j.fuel = 0.; let n = AIR[k].name; let mut why = None; for _ in 0..90 * 60 { let high = j.pos.z - l.height(j.pos.x, j.pos.y) - WHEELS; let c = if high > 25. { Ctl { power: 0.12, pitch: if j.speed() < 28. { -0.3 } else { 0. }, ..Default::default() } } else { Ctl { power: if high < 9. { 0.53 } else { 0.35 }, pitch: 0.6, ..Default::default() } };
            why = j.whirl(of(k).unwrap(), &c, l, &[], DT); if why.is_some() || j.ground { break } } assert!(!matches!(why, Some("Came down too hard")), "{n}: {why:?} at {:?}", j.vel);
        let (mut j, l) = up(k, 250.); j.fuel = 0.; assert_eq!(fly(&mut j, l, 60., Ctl { power: 0.8, ..Default::default() }), Some("Came down too hard"), "{n} floats without an engine") } }
    #[test] fn straight_down_too_fast_is_a_trap() { let (mut j, l) = up(FIRST, 400.); j.vel.z = -7.; let z = j.pos.z; fly(&mut j, l, 5., Ctl { power: 0.75, ..Default::default() }); println!("lost {} m, sinking {}", z - j.pos.z, j.vel.z); let (mut k, l) = up(FIRST, 400.); fly(&mut k, l, 5., Ctl { power: 0.75, ..Default::default() }); assert!(j.pos.z < k.pos.z - 15.); }
    #[test] fn a_helicopter_without_its_tail_spins_until_it_flies() { let (mut j, l) = up(FIRST, 300.); j.harm.part[FIN] = 1.; fly(&mut j, l, 3., Ctl { power: 0.6, ..Default::default() }); assert!(j.spin.abs() > 1.); let (mut j, l) = up(FIRST, 300.); j.vel = j.f * 40.; j.harm.part[FIN] = 1.; fly(&mut j, l, 3., Ctl { power: 0.6, ..Default::default() }); assert!(j.spin.abs() < 0.3); }
}

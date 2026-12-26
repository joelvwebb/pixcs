//! Flight, weapons and pilots. Metres, seconds, kilograms; x east, y north, z up. Draws nothing, so tests can fly it.
use crate::nav::wind;
use crate::land::here;
use crate::dodge;
use crate::{deck::{Deck, Tanker, STROKE}, land::{self, road, smooth, Base, Land, RANGE, RUNWAY}};
use crate::war::{Duty, Hole, Task, War};
use macroquad::math::{vec2, vec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::ops::Range;
pub const G: f32 = 9.81;
pub const KT: f32 = 1.944;
pub const FT: f32 = 3.281;
pub const NM: f32 = 1852.;
pub const WHEELS: f32 = 2.;
pub const TANK: f32 = 4900.;                       // full inside, kg
pub const EXTRA: f32 = 1020.;                      // in each tank hung outside
/// What sets one aircraft apart from another. Weights in kg, thrust in newtons, `go` is when to pull in knots, `see` how far it finds things on the ground, in metres.
/// `short` is what a warning receiver calls it, `easy` flies more simply for a player, `sea` works from ships, `probe` takes fuel from a basket, `semi` has to keep its radar on the target of a radar missile, `later` waits for a campaign of its own.
/// `old` flew in the Second World War: no decoys, no ejection seat, nothing that works by radar. `twin` has two propellers that turn opposite ways and a nose wheel. `dive` is the speed in m/s, as the wing feels it, that the airframe can take, `punch` how hard its bullets hit against those of the Hornet, `tough` how much it takes itself.
/// `prop` has a propeller and a tail wheel, `stiff` is the speed in m/s from which the stick gets heavy, `rate` how fast the cannon eats its rounds against the six barrels of the Hornet.
/// `thin` is how fast a propeller loses its pull with height, `tuck` the Mach number from which the air holds the stick fast, `cuts` an engine whose float carburettor starves as soon as it is pushed below zero G.
pub struct Air { pub name: &'static str, pub short: &'static str, pub red: bool, pub easy: bool, pub sea: bool, pub probe: bool, pub semi: bool, pub later: bool, pub empty: f32, pub inside: f32, pub outside: f32, pub heavy: f32, pub rounds: f32, pub radar: f32, pub see: f32, pub go: u32, wing: (f32, f32), pub push: (f32, f32), burn: f32, drag: (f32, f32, f32), most: f32, aoa: (f32, f32), nod: (f32, f32), quick: f32, spin: (f32, f32), strain: f32, sink: f32, tilt: f32, pub slow: f32, pub prop: bool, stiff: f32, rate: f32, pub old: bool, pub twin: bool, pub dive: f32, punch: f32, tough: f32, thin: f32, tuck: f32, pub cuts: bool }
const NONE: Air = Air { name: "", short: "", red: false, easy: false, sea: false, probe: false, semi: false, later: false, empty: 0., inside: 0., outside: 0., heavy: 0., rounds: 0., radar: 0., see: 0., go: 145, wing: (0., 0.), push: (0., 0.), burn: 1., drag: (0., 0., 0.), most: 7.5, aoa: (0.5, 0.3), nod: (4., 17.), quick: 4., spin: (11., 8.), strain: 6.8, sink: -7.5, tilt: 0.3, slow: 0.1, prop: false, stiff: 1e4, rate: 1., old: false, twin: false, dive: 1e4, punch: 1., tough: 1., thin: 0.6, tuck: 9., cuts: false };
const OLD: Air = Air { prop: true, old: true, ..NONE };
/// Everything a player can fly. The number of a row goes into saved games and over the network, so new ones go at the end. A radar of five miles is only a pair of eyes.
pub fn modes(make: usize) -> bool { matches!(make, 0 | 2 | 4..=9 | 15) }
pub const AIR: [Air; 54] = [
    Air { name: "F/A-18C", short: "18", sea: true, probe: true, empty: 10900., inside: TANK, outside: EXTRA, heavy: 23500., rounds: 575., radar: 40., see: 46000., go: 145, wing: (37.2, 0.), push: (88e3, 54e3), burn: 1., drag: (0.019, 0.115, 0.03), most: 7.5, aoa: (0.55, 0.34), nod: (4., 18.), quick: 4.4, spin: (13., 9.), strain: 6.8, sink: -6.5, tilt: 0.26, ..NONE },
    Air { name: "F-104G", short: "04", easy: true, empty: 6500., inside: 2640., outside: 540., heavy: 13200., rounds: 725., radar: 20., see: 9000., go: 165, wing: (18., 11.), push: (54e3, 74e3), burn: 0.55, drag: (0.034, 0.13, 0.012), most: 6., aoa: (0.36, 0.13), nod: (2.6, 12.), quick: 2.7, spin: (6., 6.), strain: 9., sink: -8.5, tilt: 0.4, ..NONE },
    Air { name: "J-11", short: "11", red: true, semi: true, empty: 16400., inside: 8200., heavy: 32000., rounds: 150., radar: 40., see: 16000., go: 145, wing: (54., 0.), push: (132e3, 82e3), burn: 1.5, drag: (0.020, 0.112, 0.024), most: 7.5, aoa: (0.57, 0.34), nod: (3.8, 17.), quick: 3.7, spin: (11., 8.), strain: 6.8, sink: -7., tilt: 0.28, ..NONE },
    Air { name: "MiG-21", short: "21", red: true, easy: true, empty: 5900., inside: 2250., outside: 390., heavy: 10400., rounds: 200., radar: 15., see: 9000., go: 160, wing: (21., 6.), push: (45e3, 62e3), burn: 0.42, drag: (0.024, 0.17, 0.018), most: 6.5, aoa: (0.44, 0.17), nod: (3., 13.), quick: 3.5, spin: (7., 7.), strain: 8., sink: -8., tilt: 0.36, ..NONE },
    Air { name: "F-16C", short: "16", empty: 8600., inside: 3200., outside: 1100., heavy: 19200., rounds: 510., radar: 40., see: 28000., go: 145, wing: (27.9, 4.), push: (70e3, 48e3), burn: 0.82, drag: (0.019, 0.106, 0.018), most: 8.8, aoa: (0.5, 0.26), nod: (3.5, 14.), quick: 4.4, spin: (9.5, 8.), strain: 7.6, sink: -7., ..NONE },
    Air { name: "F-14B", short: "14", sea: true, probe: true, semi: true, empty: 19800., inside: 7350., outside: 800., heavy: 33700., rounds: 675., radar: 90., see: 20000., go: 135, wing: (52.5, 12.), push: (118e3, 84e3), burn: 1.4, drag: (0.021, 0.108, 0.013), most: 6.8, aoa: (0.6, 0.36), nod: (3., 13.), quick: 2.9, spin: (8., 6.5), sink: -7.5, tilt: 0.25, ..NONE },
    Air { name: "F-15C", short: "15", empty: 13000., inside: 6100., outside: 1800., heavy: 30800., rounds: 940., radar: 65., see: 9000., go: 140, wing: (56.5, 0.), push: (117e3, 78e3), burn: 1.3, drag: (0.020, 0.108, 0.010), most: 8.6, aoa: (0.52, 0.3), nod: (3.9, 16.), quick: 3.8, spin: (10., 8.), strain: 7.4, tilt: 0.28, ..NONE },
    Air { name: "MiG-29", short: "29", red: true, semi: true, empty: 11000., inside: 3500., outside: 900., heavy: 18100., rounds: 150., radar: 35., see: 14000., go: 140, wing: (38., 0.), push: (88e3, 60e3), burn: 1.05, drag: (0.021, 0.112, 0.02), most: 8.4, aoa: (0.54, 0.3), nod: (3.8, 15.), quick: 3.9, spin: (10., 8.), strain: 7.1, sink: -8., ..NONE },
    Air { name: "JF-17", short: "17", red: true, later: true, empty: 6600., inside: 2330., outside: 830., heavy: 12700., rounds: 180., radar: 40., see: 30000., go: 140, wing: (24.4, 3.), push: (45e3, 32e3), burn: 0.55, drag: (0.021, 0.12, 0.018), most: 7.8, aoa: (0.47, 0.24), nod: (4.1, 17.), quick: 4.4, spin: (12., 9.), strain: 7., ..NONE },
    Air { name: "Su-33", short: "33", red: true, sea: true, semi: true, empty: 18400., inside: 9500., heavy: 33000., rounds: 150., radar: 45., see: 16000., go: 135, wing: (67.8, 10.), push: (140e3, 98e3), burn: 1.6, drag: (0.022, 0.112, 0.016), most: 7.4, aoa: (0.6, 0.3), nod: (3.3, 15.), quick: 3.2, spin: (10., 7.5), sink: -8., tilt: 0.28, ..NONE },
    Air { name: "F-4E", short: "4", semi: true, later: true, empty: 13800., inside: 5880., outside: 1150., heavy: 28000., rounds: 640., radar: 30., see: 12000., go: 170, wing: (49.2, 6.), push: (95e3, 52e3), burn: 1.35, drag: (0.023, 0.152, 0.002), most: 7., aoa: (0.4, 0.2), nod: (2.8, 11.), quick: 3.1, spin: (7., 6.), strain: 6.6, sink: -8., tilt: 0.32, ..NONE },
    Air { name: "A-4E", short: "A4", easy: true, sea: true, probe: true, later: true, empty: 4700., inside: 2450., outside: 880., heavy: 11100., rounds: 200., radar: 5., see: 9000., go: 155, wing: (24., 5.), push: (37e3, 0.), burn: 0.4, drag: (0.020, 0.13, 0.075), most: 7., aoa: (0.48, 0.24), nod: (3.9, 16.), quick: 5.4, spin: (11., 9.), strain: 7., sink: -8., ..NONE },
    Air { name: "MiG-19P", short: "19", red: true, easy: true, later: true, empty: 5500., inside: 1450., outside: 600., heavy: 8900., rounds: 150., radar: 5., see: 9000., go: 155, wing: (25., 5.), push: (46e3, 16e3), burn: 0.46, drag: (0.021, 0.13, 0.016), most: 7.6, aoa: (0.42, 0.2), nod: (3.3, 14.), quick: 3.6, spin: (8., 7.), strain: 7.2, sink: -8., tilt: 0.34, ..NONE },
    Air { name: "A-6E", short: "A6", sea: true, probe: true, empty: 12500., inside: 7230., outside: 900., heavy: 27400., rounds: 0., radar: 5., see: 46000., go: 165, wing: (49.1, 16.), push: (83e3, 0.), burn: 0.95, drag: (0.020, 0.08, 0.09), most: 6.5, aoa: (0.5, 0.26), nod: (3.2, 13.), quick: 3.2, spin: (8., 7.), strain: 6.8, sink: -8., tilt: 0.25, ..NONE },
    Air { name: "MiG-23", short: "23", red: true, semi: true, later: true, empty: 10200., inside: 3700., outside: 620., heavy: 18000., rounds: 200., radar: 35., see: 12000., go: 155, wing: (37.3, 10.), push: (68e3, 36e3), burn: 0.8, drag: (0.020, 0.125, 0.012), most: 7.4, aoa: (0.48, 0.24), nod: (3.2, 13.), quick: 3.3, spin: (8., 7.), strain: 7., sink: -8.5, tilt: 0.32, ..NONE },
    Air { name: "MiG-31", short: "31", red: true, semi: true, later: true, empty: 21800., inside: 15500., outside: 2000., heavy: 46200., rounds: 260., radar: 105., see: 14000., go: 170, wing: (61.6, 16.), push: (155e3, 95e3), burn: 1.9, drag: (0.022, 0.13, 0.008), most: 5., aoa: (0.42, 0.22), nod: (2.4, 10.), quick: 2.4, spin: (5.5, 5.5), strain: 7., sink: -8.5, tilt: 0.34, ..NONE },
    Air { name: "A-7E", short: "A7", sea: true, probe: true, later: true, empty: 8700., inside: 4760., outside: 900., heavy: 19050., rounds: 1030., radar: 5., see: 28000., go: 165, wing: (34.8, 12.), push: (64e3, 0.), burn: 0.55, drag: (0.020, 0.10, 0.07), most: 7., aoa: (0.48, 0.25), nod: (3.4, 14.), quick: 3.8, spin: (9., 7.5), strain: 6.8, sink: -8., tilt: 0.3, ..NONE },
    Air { name: "F-105D", short: "05", probe: true, later: true, empty: 12500., inside: 4640., outside: 1340., heavy: 23800., rounds: 1028., radar: 25., see: 28000., go: 180, wing: (35.8, 12.), push: (76e3, 42e3), burn: 1.05, drag: (0.0215, 0.15, 0.004), most: 6.6, aoa: (0.42, 0.2), nod: (2.8, 11.), quick: 3.3, spin: (7., 6.5), strain: 7.6, sink: -8.5, tilt: 0.34, ..NONE },
    Air { name: "F-100D", short: "F1", easy: true, probe: true, later: true, empty: 9500., inside: 3600., outside: 830., heavy: 17200., rounds: 800., radar: 5., see: 9000., go: 165, wing: (37.2, 9.), push: (45e3, 26e3), burn: 0.62, drag: (0.0175, 0.125, 0.012), most: 7.2, aoa: (0.45, 0.22), nod: (3.2, 13.), quick: 3.3, spin: (8., 7.), strain: 7.2, sink: -8.5, tilt: 0.32, rate: 0.6, ..NONE },
    Air { name: "A-1H", short: "A1", easy: true, sea: true, later: true, empty: 5430., inside: 1040., outside: 820., heavy: 11340., rounds: 800., radar: 5., see: 9000., go: 98, wing: (58., 22.), push: (57e3, 0.), burn: 0.12, drag: (0.0168, 0.05, 0.3), most: 5.6, aoa: (0.42, 0.1), nod: (3.6, 14.), quick: 3.6, spin: (9., 8.), strain: 7., sink: -8., tilt: 0.3, prop: true, stiff: 150., rate: 0.5, ..NONE },
    Air { name: "F-4C", short: "4C", semi: true, later: true, empty: 12900., inside: 5990., outside: 1150., heavy: 27000., rounds: 0., radar: 30., see: 12000., go: 165, wing: (49.2, 6.), push: (95e3, 52e3), burn: 1.35, drag: (0.022, 0.155, 0.002), most: 6.9, aoa: (0.4, 0.2), nod: (2.8, 11.), quick: 3.1, spin: (7., 6.), strain: 6.6, sink: -8., tilt: 0.32, ..NONE },
    Air { name: "A-6A", short: "6A", sea: true, probe: true, later: true, empty: 11700., inside: 7230., outside: 900., heavy: 27400., rounds: 0., radar: 5., see: 40000., go: 165, wing: (49.1, 16.), push: (76e3, 0.), burn: 0.9, drag: (0.020, 0.08, 0.09), most: 6.3, aoa: (0.5, 0.26), nod: (3.2, 13.), quick: 3.1, spin: (8., 7.), strain: 6.8, sink: -8., tilt: 0.25, ..NONE },
    Air { name: "MiG-21PF", short: "2P", red: true, easy: true, later: true, empty: 5350., inside: 2280., outside: 390., heavy: 9100., rounds: 0., radar: 11., see: 9000., go: 160, wing: (21., 6.), push: (40e3, 54e3), burn: 0.4, drag: (0.022, 0.165, 0.018), most: 6.6, aoa: (0.44, 0.17), nod: (3.1, 13.), quick: 3.5, spin: (7., 7.), strain: 7.8, sink: -8., tilt: 0.36, ..NONE },
    Air { name: "MiG-21MF", short: "2M", red: true, easy: true, later: true, empty: 5900., inside: 2200., outside: 390., heavy: 10100., rounds: 200., radar: 15., see: 9000., go: 160, wing: (21., 6.), push: (42e3, 58e3), burn: 0.42, drag: (0.0235, 0.17, 0.018), most: 6.6, aoa: (0.44, 0.17), nod: (3., 13.), quick: 3.5, spin: (7., 7.), strain: 7.9, sink: -8., tilt: 0.36, rate: 0.55, ..NONE },
    Air { name: "MiG-19S", short: "J6", red: true, easy: true, later: true, empty: 5450., inside: 1450., outside: 600., heavy: 9400., rounds: 201., radar: 5., see: 9000., go: 150, wing: (25., 5.), push: (46e3, 17e3), burn: 0.46, drag: (0.0205, 0.125, 0.016), most: 7.7, aoa: (0.43, 0.2), nod: (3.3, 14.), quick: 3.7, spin: (8., 7.), strain: 7.3, sink: -8., tilt: 0.34, rate: 0.4, ..NONE },
    Air { name: "MiG-17F", short: "M7", red: true, easy: true, later: true, empty: 3940., inside: 1170., outside: 330., heavy: 6100., rounds: 200., radar: 5., see: 9000., go: 130, wing: (22.6, 5.), push: (26.5e3, 7e3), burn: 0.27, drag: (0.0185, 0.105, 0.06), most: 7.9, aoa: (0.5, 0.24), nod: (3.6, 15.), quick: 3.6, spin: (9., 8.), strain: 7.6, sink: -8., tilt: 0.34, stiff: 222., rate: 0.35, ..NONE },
    Air { name: "F-104C", short: "4S", easy: true, probe: true, later: true, empty: 5950., inside: 2640., outside: 540., heavy: 12700., rounds: 725., radar: 20., see: 9000., go: 160, wing: (18., 11.), push: (51e3, 71e3), burn: 0.54, drag: (0.033, 0.13, 0.012), most: 6.1, aoa: (0.36, 0.13), nod: (2.7, 12.), quick: 2.8, spin: (6., 6.), strain: 9., sink: -8.5, tilt: 0.4, ..NONE },
    // The Pacific, 1943. Empty means ready to fly without fuel: the crew, the oil and the ammunition are in it.
    Air { name: "F4U-1A", short: "4U", easy: true, later: true, empty: 4815., inside: 645., outside: 460., heavy: 6350., rounds: 2350., radar: 5., see: 9000., go: 85, wing: (29.2, 7.3), push: (41.4e3, 0.), burn: 0.096, drag: (0.0175, 0.074, 0.3), most: 6.6, aoa: (0.35, 0.09), nod: (3.5, 14.), quick: 3.4, spin: (9., 8.), strain: 7.4, sink: -8., stiff: 190., rate: 0.8, dive: 230., slow: 0.05, punch: 0.8, tough: 1.2, ..OLD },
    Air { name: "F6F-3", short: "6F", easy: true, sea: true, later: true, empty: 4960., inside: 680., outside: 408., heavy: 7000., rounds: 2400., radar: 5., see: 9000., go: 80, wing: (31., 7.8), push: (37.6e3, 0.), burn: 0.085, drag: (0.0197, 0.072, 0.3), most: 6.5, aoa: (0.36, 0.09), nod: (3.7, 14.), quick: 2.8, spin: (9., 8.), strain: 7.4, sink: -8.5, stiff: 175., rate: 0.8, dive: 215., slow: 0.02, punch: 0.8, tough: 1.3, ..OLD },
    Air { name: "F4F-4", short: "4F", easy: true, sea: true, later: true, empty: 3215., inside: 392., outside: 158., heavy: 4300., rounds: 1440., radar: 5., see: 9000., go: 75, wing: (24.2, 6.), push: (23.4e3, 0.), burn: 0.051, drag: (0.0243, 0.067, 0.3), most: 6.4, aoa: (0.36, 0.09), nod: (3.6, 14.), quick: 2.6, spin: (9., 8.), strain: 7.4, sink: -8.5, stiff: 165., rate: 0.8, dive: 214., slow: 0.02, punch: 0.8, tough: 1.2, ..OLD },
    Air { name: "SBD-5", short: "SB", easy: true, sea: true, later: true, empty: 3370., inside: 707., heavy: 4850., rounds: 720., radar: 5., see: 9000., go: 78, wing: (30.2, 7.5), push: (24.6e3, 0.), burn: 0.051, drag: (0.033, 0.075, 0.3), most: 5.6, aoa: (0.36, 0.09), nod: (3.3, 13.), quick: 2.3, spin: (8., 7.5), strain: 7., sink: -8.5, stiff: 160., rate: 0.2, dive: 190., slow: 0.11, punch: 0.35, ..OLD },
    Air { name: "SB2C-1C", short: "2C", easy: true, sea: true, later: true, empty: 5150., inside: 870., outside: 158., heavy: 7550., rounds: 800., radar: 5., see: 9000., go: 85, wing: (39.2, 9.8), push: (33.6e3, 0.), burn: 0.072, drag: (0.0238, 0.071, 0.3), most: 5.2, aoa: (0.35, 0.09), nod: (2.7, 11.), quick: 2.1, spin: (7., 7.), strain: 7., sink: -8.5, stiff: 155., rate: 0.21, dive: 183., slow: 0.08, punch: 0.7, tough: 1.1, ..OLD },
    Air { name: "TBF-1C", short: "TB", easy: true, sea: true, later: true, empty: 5400., inside: 911., outside: 158., heavy: 7870., rounds: 600., radar: 5., see: 9000., go: 80, wing: (45.5, 11.4), push: (34e3, 0.), burn: 0.072, drag: (0.0238, 0.066, 0.3), most: 4.6, aoa: (0.36, 0.09), nod: (2.4, 10.), quick: 1.8, spin: (6., 6.), strain: 6.6, sink: -8.5, stiff: 145., rate: 0.26, dive: 162., slow: 0.04, punch: 0.4, tough: 1.3, ..OLD },
    Air { name: "P-38G", short: "38", easy: true, later: true, empty: 6300., inside: 816., outside: 449., heavy: 8980., rounds: 2150., radar: 5., see: 9000., go: 95, wing: (30.4, 7.6), push: (49.1e3, 0.), burn: 0.113, drag: (0.0222, 0.048, 0.3), most: 6.2, aoa: (0.36, 0.09), nod: (3.1, 12.), quick: 2.4, spin: (6.5, 7.), strain: 7.2, sink: -8., tilt: 0.25, twin: true, stiff: 170., rate: 0.63, dive: 205., slow: 0.02, punch: 0.9, tough: 1.1, ..OLD },
    Air { name: "A6M3", short: "0", red: true, easy: true, sea: true, later: true, empty: 2250., inside: 410., outside: 240., heavy: 3150., rounds: 1400., radar: 5., see: 9000., go: 68, wing: (22.4, 5.6), push: (21.8e3, 0.), burn: 0.048, drag: (0.0222, 0.062, 0.3), most: 6.8, aoa: (0.38, 0.09), nod: (4.3, 16.), quick: 4.1, spin: (11., 9.), strain: 7.4, sink: -7.5, stiff: 108., rate: 0.48, dive: 176., slow: 0.02, punch: 0.7, tough: 0.6, ..OLD },
    Air { name: "D3A2", short: "D3", red: true, easy: true, sea: true, later: true, empty: 2870., inside: 780., heavy: 4120., rounds: 1000., radar: 5., see: 9000., go: 70, wing: (34.9, 8.7), push: (26.4e3, 0.), burn: 0.055, drag: (0.0286, 0.067, 0.3), most: 6., aoa: (0.37, 0.09), nod: (3.6, 14.), quick: 2.7, spin: (8.5, 8.), strain: 7.2, sink: -8., stiff: 140., rate: 0.3, dive: 178., slow: 0.07, punch: 0.2, tough: 0.7, ..OLD },
    Air { name: "B5N2", short: "B5", red: true, easy: true, sea: true, later: true, empty: 2480., inside: 700., heavy: 4100., rounds: 0., radar: 5., see: 9000., go: 70, wing: (37.7, 9.4), push: (20.9e3, 0.), burn: 0.043, drag: (0.0284, 0.062, 0.3), most: 4.4, aoa: (0.37, 0.09), nod: (2.8, 11.), quick: 1.9, spin: (6.5, 6.5), strain: 6.4, sink: -8., stiff: 120., dive: 150., slow: 0.02, tough: 0.6, ..OLD },
    // The Channel, 1940 and 1944. Push and drag are worked out from the speed at sea level, the climb and the top speed that each one really had.
    Air { name: "Spitfire Mk IA", short: "S1", easy: true, later: true, empty: 2523., inside: 277., heavy: 2950., rounds: 2400., radar: 5., see: 9000., go: 75, wing: (22.5, 5.6), push: (20.9e3, 0.), burn: 0.05, drag: (0.0205, 0.068, 0.3), thin: 0.15, most: 6.6, aoa: (0.38, 0.09), nod: (3.9, 15.), quick: 3.3, spin: (9., 8.), strain: 7.4, sink: -8., stiff: 150., rate: 1.5, dive: 201., slow: 0.05, punch: 0.5, tough: 0.8, cuts: true, ..OLD },
    Air { name: "Hurricane Mk I", short: "HU", easy: true, later: true, empty: 2673., inside: 317., heavy: 3200., rounds: 2664., radar: 5., see: 9000., go: 75, wing: (23.9, 6.), push: (20.4e3, 0.), burn: 0.05, drag: (0.0244, 0.062, 0.3), thin: 0.15, most: 6.5, aoa: (0.38, 0.09), nod: (3.7, 14.), quick: 2.8, spin: (9., 8.), strain: 7.4, sink: -8.5, stiff: 160., rate: 1.5, dive: 182., slow: 0.05, punch: 0.52, tough: 1., cuts: true, ..OLD },
    Air { name: "Blenheim Mk IV", short: "BL", easy: true, later: true, empty: 4550., inside: 1530., heavy: 7100., rounds: 400., radar: 5., see: 9000., go: 80, wing: (43.6, 10.9), push: (31.8e3, 0.), burn: 0.088, drag: (0.0276, 0.056, 0.3), thin: 0.15, most: 4.2, aoa: (0.36, 0.09), nod: (2.6, 11.), quick: 1.7, spin: (6.5, 6.5), strain: 6.4, sink: -8.5, stiff: 120., rate: 0.2, dive: 142., slow: 0.03, punch: 0.1, tough: 1., tilt: 0.25, twin: true, cuts: true, ..OLD },
    Air { name: "Bf 109E-4", short: "9E", red: true, easy: true, later: true, empty: 2318., inside: 292., heavy: 2900., rounds: 1200., radar: 5., see: 9000., go: 80, wing: (16.2, 4.), push: (21.8e3, 0.), burn: 0.075, drag: (0.0302, 0.063, 0.3), thin: 0.15, most: 6.6, aoa: (0.38, 0.09), nod: (3.7, 14.), quick: 3.2, spin: (9., 8.), strain: 7.4, sink: -7.5, stiff: 125., rate: 0.6, dive: 212., slow: 0.04, punch: 0.75, tough: 0.8, ..OLD },
    Air { name: "Bf 110C-4", short: "10", red: true, easy: true, later: true, empty: 5173., inside: 927., outside: 219., heavy: 7100., rounds: 2000., radar: 5., see: 9000., go: 85, wing: (38.4, 9.6), push: (36.2e3, 0.), burn: 0.105, drag: (0.0254, 0.056, 0.3), thin: 0.15, most: 5.4, aoa: (0.36, 0.09), nod: (2.8, 11.), quick: 1.9, spin: (6.5, 6.5), strain: 7., sink: -8., stiff: 125., rate: 0.85, dive: 190., slow: 0.03, punch: 1., tough: 1.1, tilt: 0.25, twin: true, ..OLD },
    Air { name: "Ju 87B-2", short: "87", red: true, easy: true, later: true, empty: 3450., inside: 350., heavy: 4500., rounds: 1000., radar: 5., see: 9000., go: 80, wing: (31.9, 8.), push: (16.7e3, 0.), burn: 0.057, drag: (0.0251, 0.064, 0.3), thin: 0.22, most: 5.8, aoa: (0.37, 0.09), nod: (3.3, 13.), quick: 2.1, spin: (8., 7.5), strain: 7.2, sink: -8.5, stiff: 130., rate: 0.35, dive: 176., slow: 0.14, punch: 0.15, tough: 0.8, ..OLD },
    Air { name: "Ju 88A-4", short: "88", red: true, easy: true, later: true, empty: 8000., inside: 1700., heavy: 12600., rounds: 750., radar: 5., see: 9000., go: 95, wing: (54.5, 13.6), push: (42.1e3, 0.), burn: 0.115, drag: (0.0233, 0.052, 0.3), thin: 0.23, most: 4., aoa: (0.35, 0.09), nod: (2.3, 10.), quick: 1.5, spin: (6., 6.), strain: 6.4, sink: -8.5, stiff: 125., rate: 0.2, dive: 190., slow: 0.08, punch: 0.15, tough: 1.3, tilt: 0.25, twin: true, ..OLD },
    Air { name: "Spitfire Mk IX", short: "S9", easy: true, later: true, empty: 3123., inside: 277., outside: 294., heavy: 4310., rounds: 1640., radar: 5., see: 9000., go: 80, wing: (22.5, 5.6), push: (34.5e3, 0.), burn: 0.076, drag: (0.0235, 0.068, 0.3), thin: 0.30, most: 6.6, aoa: (0.38, 0.09), nod: (3.8, 15.), quick: 3.4, spin: (9., 8.), strain: 7.4, sink: -8., stiff: 160., rate: 0.95, dive: 205., slow: 0.05, punch: 1., tough: 0.85, tuck: 0.82, ..OLD },
    Air { name: "Typhoon Mk IB", short: "TY", easy: true, later: true, empty: 4667., inside: 503., outside: 163., heavy: 6350., rounds: 560., radar: 5., see: 9000., go: 95, wing: (25.9, 6.5), push: (38.4e3, 0.), burn: 0.105, drag: (0.0171, 0.066, 0.3), thin: 0.40, most: 6.4, aoa: (0.35, 0.09), nod: (3.3, 13.), quick: 2.8, spin: (8., 7.5), strain: 7.4, sink: -8.5, stiff: 180., rate: 0.42, dive: 236., slow: 0.05, punch: 1.4, tough: 1.2, tuck: 0.73, ..OLD },
    Air { name: "Mosquito FB Mk VI", short: "MO", easy: true, later: true, empty: 7420., inside: 1480., outside: 163., heavy: 10200., rounds: 1600., radar: 5., see: 9000., go: 98, wing: (42.2, 10.6), push: (59.6e3, 0.), burn: 0.155, drag: (0.0219, 0.059, 0.3), thin: 0.15, most: 5.2, aoa: (0.35, 0.09), nod: (2.7, 11.), quick: 2.1, spin: (6.5, 6.5), strain: 7., sink: -8., stiff: 150., rate: 1.2, dive: 192., slow: 0.03, punch: 1.6, tough: 1.1, tilt: 0.25, twin: true, ..OLD },
    Air { name: "P-51D Mustang", short: "51", easy: true, later: true, empty: 4040., inside: 730., outside: 204., heavy: 5700., rounds: 1880., radar: 5., see: 9000., go: 95, wing: (21.6, 5.4), push: (36.3e3, 0.), burn: 0.077, drag: (0.0201, 0.065, 0.3), thin: 0.30, most: 6.6, aoa: (0.35, 0.09), nod: (3.5, 14.), quick: 3.2, spin: (9., 8.), strain: 7.4, sink: -8., stiff: 195., rate: 0.8, dive: 226., slow: 0.04, punch: 0.85, tough: 0.85, tuck: 0.77, ..OLD },
    Air { name: "P-47D Thunderbolt", short: "47", easy: true, later: true, empty: 5590., inside: 1010., outside: 408., heavy: 7950., rounds: 3400., radar: 5., see: 9000., go: 98, wing: (27.9, 7.), push: (49.5e3, 0.), burn: 0.11, drag: (0.0244, 0.068, 0.3), thin: 0.26, most: 6.5, aoa: (0.35, 0.09), nod: (3.2, 13.), quick: 3., spin: (8., 7.5), strain: 7.4, sink: -8.5, stiff: 185., rate: 1.07, dive: 226., slow: 0.05, punch: 1.1, tough: 1.5, tuck: 0.74, ..OLD },
    Air { name: "P-38J Lightning", short: "3J", easy: true, later: true, empty: 6780., inside: 1120., outside: 449., heavy: 9800., rounds: 2150., radar: 5., see: 9000., go: 95, wing: (30.4, 7.6), push: (70.2e3, 0.), burn: 0.137, drag: (0.0326, 0.047, 0.3), thin: 0.31, most: 6.2, aoa: (0.36, 0.09), nod: (3.1, 12.), quick: 2.5, spin: (6.5, 7.), strain: 7.2, sink: -8., stiff: 165., rate: 0.63, dive: 192., slow: 0.06, punch: 0.9, tough: 1.1, tilt: 0.25, twin: true, tuck: 0.66, ..OLD },
    Air { name: "Bf 109G-6", short: "9G", red: true, easy: true, later: true, empty: 2858., inside: 292., outside: 219., heavy: 3500., rounds: 750., radar: 5., see: 9000., go: 85, wing: (16.05, 4.), push: (28.1e3, 0.), burn: 0.07, drag: (0.0286, 0.063, 0.3), thin: 0.31, most: 6.5, aoa: (0.37, 0.09), nod: (3.6, 14.), quick: 3.2, spin: (9., 8.), strain: 7.4, sink: -7.5, stiff: 135., rate: 0.4, dive: 215., slow: 0.04, punch: 0.75, tough: 0.85, tuck: 0.75, ..OLD },
    Air { name: "Fw 190A-8", short: "90", red: true, easy: true, later: true, empty: 3933., inside: 467., outside: 219., heavy: 5000., rounds: 1440., radar: 5., see: 9000., go: 98, wing: (18.3, 4.6), push: (35.3e3, 0.), burn: 0.082, drag: (0.0258, 0.064, 0.3), thin: 0.31, most: 6.6, aoa: (0.33, 0.09), nod: (3.7, 14.), quick: 4.4, spin: (7.6, 6.6), strain: 7.4, sink: -8.5, stiff: 190., rate: 0.75, dive: 232., slow: 0.04, punch: 1.5, tough: 1.15, tuck: 0.76, ..OLD },
    Air { name: "Fw 190F-8", short: "9F", red: true, easy: true, later: true, empty: 3983., inside: 467., outside: 219., heavy: 5250., rounds: 1000., radar: 5., see: 9000., go: 98, wing: (18.3, 4.6), push: (32.6e3, 0.), burn: 0.082, drag: (0.0264, 0.064, 0.3), thin: 0.26, most: 6.4, aoa: (0.33, 0.09), nod: (3.6, 14.), quick: 4.2, spin: (7.6, 6.6), strain: 7.4, sink: -8.5, stiff: 190., rate: 0.5, dive: 232., slow: 0.04, punch: 0.95, tough: 1.35, tuck: 0.76, ..OLD },
    Air { name: "B-25D Mitchell", short: "25", easy: true, later: true, empty: 9750., inside: 2640., heavy: 15900., rounds: 3200., radar: 5., see: 9000., go: 100, wing: (56.7, 14.2), push: (58e3, 0.), burn: 0.15, drag: (0.0262, 0.054, 0.3), thin: 0.4, most: 3.8, aoa: (0.35, 0.09), nod: (2.2, 10.), quick: 1.5, spin: (6., 6.), strain: 6.2, sink: -8.5, stiff: 135., rate: 1., dive: 152., slow: 0.03, punch: 1.1, tough: 1.5, tilt: 0.25, twin: true, ..OLD }];
/// The older model whose shape, crew and habits a later row shares, for everything that does not differ between the two.
pub const fn base(kind: usize) -> usize { match kind { 20 => 10, 21 => 13, 22 | 23 => 3, 24 => 12, 26 => 1, k => k } }
/// The aircraft of one side, those of today first.
pub fn makes(red: bool) -> impl Iterator<Item = usize> { let row = move |k: &usize| AIR[*k].red == red; (0..AIR.len()).filter(row).filter(|k| at_war(*k)).chain((0..AIR.len()).filter(row).filter(|k| !at_war(*k))) }
/// Whether an aircraft flies in this war. The others are for free flight.
pub fn at_war(k: usize) -> bool { here().crews.iter().any(|c| c.contains(&k)) }
/// The muzzles of an aircraft in metres forward, right and up, where art/ draws them, and whether the other side has the same. Every gun has an equal share of the rounds.
const fn muzzles(kind: usize) -> (&'static [(f32, f32, f32)], bool) { match kind {
    0 => (&[(8., 0., 0.3)], false), 1 | 26 => (&[(5.5, -0.6, -0.25)], false), 2 | 9 => (&[(4.5, 1.2, 0.35)], false), 3 | 23 => (&[(3.6, 0.12, -0.75)], true), 4 => (&[(3.2, -0.9, 0.3)], false), 5 => (&[(8., -0.55, -0.35)], false), 6 => (&[(3.5, 1.9, 0.35)], false), 7 => (&[(4.6, -1., 0.3)], false), 8 => (&[(4., 0.12, -0.75)], true),
    10 => (&[(8.6, 0., -0.75)], false), 11 => (&[(2.6, 0.75, -0.45)], true), 12 => (&[(3., 0.85, -0.05)], true), 14 => (&[(4.2, 0.12, -0.85)], true), 15 => (&[(3., 1.7, -0.6)], false), 16 => (&[(6., -0.8, -0.4)], false), 17 => (&[(8., -0.56, -0.13)], false), 18 => (&[(5.2, 0.35, -0.75), (5.2, 0.6, -0.6)], true),
    19 => (&[(2.3, 2.6, -0.4), (2.3, 3.3, -0.3)], true), 24 => (&[(5.3, 0.3, -0.5), (3., 0.85, -0.05), (3., -0.85, -0.05)], false), 25 => (&[(5.3, 0.3, -0.52), (4.9, -0.3, -0.44), (4.9, -0.3, -0.62)], false),
    27 => (&[(1.2, 2.9, -0.78), (1.2, 3.15, -0.745), (1.2, 3.4, -0.71)], true), 28 => (&[(1.32, 2.75, -0.47), (1.32, 3., -0.435), (1.32, 3.25, -0.4)], true), 29 => (&[(1.56, 2.3, 0.16), (1.56, 2.55, 0.185), (1.56, 3.55, 0.21)], true),
    30 => (&[(2.85, 0.2, 0.64)], true), 31 => (&[(1.95, 2.6, -0.38)], true), 32 => (&[(2.05, 2.75, -0.1)], true), 33 => (&[(3.95, 0., -0.2), (3.75, 0.12, 0.1), (3.75, -0.12, 0.1), (3.75, 0.22, -0.02), (3.75, -0.22, -0.02)], false), 34 => (&[(1.45, 2.35, -0.32), (2.1, 0.14, 0.6)], true), 35 => (&[(2.6, 0.2, 0.66)], true),
    37 => (&[(0.95, 2.3, -0.36), (0.95, 2.72, -0.32), (0.95, 3.22, -0.27), (0.7, 4.35, -0.15)], true), 38 => (&[(1.1, 2.5, -0.38), (1.1, 2.65, -0.37), (1.1, 2.8, -0.35), (1.1, 2.95, -0.34)], true), 39 => (&[(1.6, -3.4, 0.1)], false), 40 => (&[(1.7, 0.09, 0.5), (1.25, 2.55, -0.2)], true), 41 => (&[(4.05, 0.07, 0.16), (4.05, 0.2, 0.16), (3.9, 0.14, -0.2)], true),
    42 => (&[(1.6, 2.7, -0.62)], true), 43 => (&[(4.8, -0.3, 0.5)], false), 44 => (&[(1.65, 2.05, -0.4), (0.9, 3.2, -0.27), (0.9, 3.5, -0.24)], true), 45 => (&[(2.3, 2.45, -0.46), (2.3, 2.75, -0.44)], true), 46 => (&[(4.75, 0.09, 0.08), (4.75, 0.26, 0.08), (3.5, 0.14, -0.66), (3.5, 0.36, -0.66)], true), 47 => (&[(0.96, 2.25, -0.4), (0.96, 2.45, -0.38), (0.96, 2.65, -0.36)], true),
    48 => (&[(1.75, 2.6, -0.3), (1.75, 2.8, -0.28), (1.75, 3., -0.26), (1.75, 3.2, -0.24)], true), 49 => (&[(3.95, 0., -0.2), (3.75, 0.12, 0.1), (3.75, -0.12, 0.1), (3.75, 0.22, -0.02), (3.75, -0.22, -0.02)], false), 50 => (&[(3.1, 0., -0.02), (1.7, 0.09, 0.5), (1.7, -0.09, 0.5)], false), 51 => (&[(1.6, 0.12, 0.62), (1.55, 0.95, -0.36), (1.55, 2.4, -0.25)], true), 52 => (&[(1.6, 0.12, 0.62), (1.55, 0.95, -0.36)], true),
    53 => (&[(6.75, 0.16, -0.05), (6.75, 0.16, -0.38), (3.9, 0.9, -0.18), (3.9, 0.92, -0.46)], true), _ => (&[(6., 0., 0.)], false) } }
/// Every muzzle, both sides.
pub fn guns(kind: usize) -> impl Iterator<Item = Vec3> { let (v, both) = muzzles(kind); v.iter().flat_map(move |&(x, y, z)| [Some(vec3(x, y, z)), both.then(|| vec3(x, -y, z))]).flatten() }
/// Where guns out in the wings are set to meet, in metres. The barrels in a nose point straight ahead.
const MEET: f32 = 300.;
/// What hangs on the jet, counted in the order of STORES.
pub type Load = [u32; 15];

pub struct Rng(pub u32);
impl Rng { pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216. } pub fn s(&mut self) -> f32 { self.f() * 2. - 1. } }

/// What a pilot, human or not, is doing with the controls. Pitch is positive for a pull, roll and yaw for right.
#[derive(Clone, Copy, Default)]
pub struct Ctl { pub pitch: f32, pub roll: f32, pub yaw: f32, pub power: f32, pub brake: f32, pub gun: bool, pub launch: bool, pub drop: bool, pub flare: bool, pub chaff: bool, pub long: bool, pub cat: bool }

/// Keys are all or nothing, so they push a stick (pitch, roll, yaw) that takes a moment to travel out and springs back quickly.
pub fn keys(stick: Vec3, want: Vec3, dt: f32) -> Vec3 { let go = |s: f32, w: f32, out: f32| { let r = if w == 0. || w * s < 0. { 10. } else { out } * dt; s + (w - s).clamp(-r, r) }; vec3(go(stick.x, want.x, 2.8), go(stick.y, want.y, 4.), go(stick.z, want.z, 3.)) }
/// Gentle near the middle, full at the ends.
pub fn soft(stick: Vec3) -> Vec3 { stick * (Vec3::splat(0.7) + stick * stick * 0.3) }

/// Who works the world out: this computer alone, a server for everyone, or a server while this computer flies one aircraft in it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role { Solo, Host, Guest }
/// Rows of `jets` a server keeps for people, after row 0, which on a server is nobody.
pub const CREW: usize = 24;
/// Pilots who may fly for one side at a time.
pub const SIDE: usize = CREW / 2;
/// What a guest has done that the server must work out.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Deed { Missile { arm: Arm, target: Option<usize>, mark: Option<usize> }, Bomb { arm: Arm, mark: Option<usize>, pos: [f32; 3], vel: [f32; 3] }, Decoy { radar: bool, odds: f32 }, Shot { jet: bool, at: usize, by: f32 }, Wing(crate::wing::Job), Rearm }
/// What the server has to tell one pilot.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum News { Say(String), Hurt { by: f32, why: String, from: usize }, Jet(usize), Ground(usize) }

pub struct Jet {
    pub pos: Vec3, /// What the last step was more than `pos` can hold; see Target::next.
    rest: Vec3, pub vel: Vec3, pub f: Vec3, pub r: Vec3, pub u: Vec3, spin: f32, nod: f32, /// Where the rudders and flaps are on their way to what the stick asks, and how far a wing still hangs after a landing.
    hand: Vec3, lean: f32, /// What a wingman gets again when it is rearmed.
    pub kit: Load, pub lead: Option<usize>, pub job: crate::wing::Job, pub power: f32, pub spool: f32, pub gear: bool, pub gear_at: f32, pub fuel: f32, pub hp: f32, pub g: f32, pub aoa: f32,
    pub ground: bool, pub rounds: f32, pub stores: Load, pub chaff: u32, chaff_t: f32, pub jam: bool, pub raid: bool, pub gone: bool, pub hook: bool, pub probe: bool, pub probe_at: f32, pub cat: Option<f32>, wire: Option<f32>, trap: usize, pub drone: bool, /// Its row in AIR.
    pub kind: usize, easy: bool, pub(crate) foe: Option<usize>, pub(crate) look_t: f32, trip: Option<(Vec2, Vec2)>, back: bool, /// What a flight of the war is called on the radio.
    pub call: &'static str, pub(crate) post: Vec3, awake: bool, pub flares: u32, pub strain: f32, gun_t: f32, shot_t: f32, flare_t: f32, pub enemy: bool, pub dead: bool, pub brake: f32,
    /// Flown by a person somewhere else; `slip` and `to` are how far off it is drawn and which way it should point, `boss` is whose wingman it is.
    pub guest: bool, pub gun: bool, pub(crate) aloft: f32, pub(crate) flak_t: f32, /// A row of haul::BIGS, for the aircraft behind the front.
    pub big: Option<usize>, pub boss: usize, pub(crate) slip: Vec3, pub(crate) to: [Vec3; 2], pub(crate) told: bool, /// Seconds the bomb doors stay open, without end when the pilot opened them, and how far open they are.
    pub bay: f32, pub bay_at: f32,
}
impl Jet {
    pub fn new(pos: Vec3, heading: f32, speed: f32, enemy: bool) -> Jet {
        let f = vec3(heading.sin(), heading.cos(), 0.); let on = speed == 0.;
        Jet { pos, rest: Vec3::ZERO, vel: f * speed, f, r: f.cross(Vec3::Z), u: Vec3::Z, spin: 0., nod: 0., hand: Vec3::ZERO, lean: 0., kit: [0; 15], lead: None, job: crate::wing::Job::Cover, power: if on { 0. } else { 0.8 }, spool: if on { 0. } else { 0.8 }, gear: on, gear_at: on as u8 as f32, fuel: 3300., hp: 100., g: 1., aoa: 0., ground: on,
            rounds: if enemy { 150. } else { 575. }, stores: if enemy { FIGHTER } else { LOADS[0].1 }, chaff: 30, chaff_t: 0., jam: false, raid: false, gone: false, hook: false, probe: false, probe_at: 0., cat: None, wire: None, trap: 0, drone: false, kind: enemy as usize * 2, easy: false, foe: Some(0), look_t: 0., trip: None, back: false, call: "", post: pos, awake: false, flares: 30, strain: 0., gun_t: 0., shot_t: 0., flare_t: 0., enemy, dead: false, brake: 0., guest: false, gun: false, aloft: 0., flak_t: 0., big: None, boss: 0, slip: Vec3::ZERO, to: [f, Vec3::Z], told: false, bay: 0., bay_at: 0. }
    }
    /// Bomb doors take two seconds, and close by themselves unless the pilot holds them open.
    fn doors(&mut self, dt: f32) { self.bay = (self.bay - dt).max(0.); let to = (self.bay > 0.) as u8 as f32; self.bay_at += (to - self.bay_at).clamp(-dt / 2., dt / 2.) }
    pub fn has_bay(&self) -> bool { crate::looks::bay(crate::looks::LOOKS[self.kind].body).is_some() }
    pub fn make(&self) -> usize { self.kind }
    /// The jets of the seventies and later have a computer with an air and a ground mode. In the older ones a switch picks the guns or the bombs, and the sight does no more than that.
    pub fn modes(&self) -> bool { modes(self.kind) }
    pub fn air(&self) -> &'static Air { &AIR[self.kind] }
    /// Has to keep its radar on the target until this missile arrives: the older radar missiles, and the R-33 of the MiG-31.
    pub fn leads(&self, arm: Arm) -> bool { self.air().semi && arm == Arm::Aim120 || self.kind == 15 && arm == Arm::Phoenix }
    /// What a pilot who meets it calls it.
    pub fn called(&self) -> &'static str { if self.drone { "Drone" } else if let Some(k) = self.big { crate::haul::BIGS[k].name } else if self.raid && self.enemy { "H-6" } else { self.air().name } }
    /// Works from ships, so it has a hook.
    /// The fastest a torpedo may go into the water, in m/s: the Type 91 was the stronger one.
    fn fish_speed(&self) -> f32 { if self.air().red { 90. } else { 80. } }
    pub fn naval(&self) -> bool { self.air().sea }
    /// Not held by a catapult or a wire.
    pub fn free(&self) -> bool { self.cat.is_none() && self.wire.is_none() }
    pub fn mass(&self) -> f32 { self.air().empty + self.fuel + self.stores.iter().zip(&STORES).map(|(n, s)| *n as f32 * s.kg).sum::<f32>() }
    /// Fuel it can hold, with whatever tanks hang outside.
    pub fn full(&self) -> f32 { self.air().inside + self.air().outside * self.stores[8] as f32 }
    /// The end of the refuelling probe on its way out: it hinges behind the nose and swings up and forward.
    pub fn probe_end(&self) -> Vec3 { let a = (1. - smooth(0., 1., self.probe_at)) * 2.9; let (s, c) = a.sin_cos(); let root = self.pos + self.f * 5.6 + self.r * 1.1 + self.u * 0.4; let d = self.tip() - root; let (x, z) = (d.dot(self.f), d.dot(self.u)); root + self.f * (x * c - z * s) + self.u * (x * s * 0.5 + z * c) + self.r * (0.2 + 0.5 * s) }
    pub fn tip(&self) -> Vec3 { self.pos + self.f * 9. + self.r * 1.3 + self.u * 1.4 }
    pub fn speed(&self) -> f32 { self.vel.length() }
    /// Indicated airspeed, which is what the wing feels.
    pub fn ias(&self) -> f32 { self.speed() * (-self.pos.z / 18000.).exp() }
    pub fn mach(&self) -> f32 { self.speed() / (340. - self.pos.z.min(11000.) * 0.0041) }
    pub fn heading(&self) -> f32 { self.f.x.atan2(self.f.y).to_degrees().rem_euclid(360.) }
    pub fn axes(&self, d: Vec3) -> Vec3 { vec3(d.dot(self.r), d.dot(self.u), d.dot(self.f)) }
    fn frame(&mut self) { self.f = self.f.normalize(); self.r = self.f.cross(self.u).normalize(); self.u = self.r.cross(self.f) }

    /// A Stuka with its brakes out and its bomb gone pulls itself out of the dive, whether the pilot can still see or not.
    pub fn recovers(&self) -> bool { self.kind == 42 && self.brake > 0.5 && !self.ground && self.f.z < 0.1 && self.vel.z < -12. && self.stores[3] + self.stores[13] == 0 }
    /// One step of a fly-by-wire jet: the stick asks for G and roll rate, the wing gives what the air allows. Returns why it crashed, if it did.
    pub fn step(&mut self, c: &Ctl, land: &Land, decks: &[Deck], dt: f32) -> Option<&'static str> {
        // nothing on an aircraft moves at once: without this every key starts and ends with a jolt
        let want = vec3(c.pitch, c.roll, c.yaw); for i in 0..3 { self.hand[i] += (want[i] - self.hand[i]) * (dt * if i == 1 && want[i].abs() < self.hand[i].abs() { 28. } else { 20. }).min(1.) } let k = dt * if AIR[self.kind].prop { 2. } else { 3. }; self.brake += (c.brake - self.brake).clamp(-k, k); let c = &Ctl { pitch: if self.recovers() { 0.8 } else { self.hand.x }, roll: self.hand.y, yaw: self.hand.z, brake: self.brake, ..*c };
        self.power = c.power; let dry = AIR[self.kind].cuts && !self.ground && self.g < 0.; self.spool += if dry { -self.spool * dt * 5. } else { (c.power - self.spool) * dt * 0.7 }; self.probe_at = (self.probe_at + if self.probe { dt } else { -dt } / 2.2).clamp(0., 1.); self.gear_at = (self.gear_at + if self.gear { dt } else { -dt } / 3.).clamp(0., 1.);
        let rho = (-self.pos.z / 9000.).exp(); let v = self.speed(); let dir = if v > 1. { self.vel / v } else { self.f }; let air = self.air(); let qs = (0.6125 * rho * v * v * (air.wing.0 + air.wing.1 * self.gear_at)).max(1.); let m = self.mass(); let mach = self.mach();
        let burn = self.fuel > 0.; let hurt = if self.hp < 50. { 0.75 } else { 1. }; let mil = (self.spool / 0.9).min(1.); let (dry, wet) = air.push; let ab = if wet > 0. { ((self.spool - 0.9) / 0.1).clamp(0., 1.) } else { 0. }; let gain = if air.prop { rho.powf(air.thin) * 42. / (42. + v) } else { rho.powf(0.75) * (0.9 + 0.3 * mach.min(1.6)) }; let thrust = if burn { (dry * mil * mil.max(0.05) + wet * ab) * gain * hurt } else { 0. };      // a propeller pulls hardest standing still
        if burn { self.fuel = (self.fuel - (0.15 + 1.9 * mil * mil + 5.8 * ab) * air.burn * (0.3 + 0.7 * rho) * dt).max(0.) }
        self.aoa = (-dir.dot(self.u)).atan2(dir.dot(self.f)); let beta = dir.dot(self.r).clamp(-1., 1.).asin();
        let lift0 = 0.12 + 0.48 * self.gear_at; let stall = 1. - smooth(0.6, 0.95, self.aoa.abs()) * 0.7; let cl = (lift0 + 4.3 * self.aoa.clamp(-0.6, 0.7)) * stall;
        let hung = (self.stores[3..9].iter().sum::<u32>() + self.stores[9].div_ceil(19) * 2 + self.stores[10] + self.stores[12..].iter().sum::<u32>()) as f32; let hung = hung.min(12.) + (hung - 12.).max(0.) * 0.3;      // past a dozen they hang behind each other
        let cd = air.drag.0 + air.drag.1 * cl * cl + air.drag.2 * smooth(0.9, 1.1, mach) + 0.025 * self.gear_at + air.slow * self.brake + 0.006 * self.bay_at + 0.0012 * hung + 0.9 * smooth(0.6, 1.3, self.aoa.abs());
        let side = self.r.cross(dir).normalize_or_zero(); let acc = (side * cl * qs - dir * cd * qs - self.r * beta * 1.1 * qs + self.f * thrust) / m; self.g = acc.dot(self.u) / G;
        self.vel += (acc - Vec3::Z * G) * dt;
        if self.ground { let deck = decks.iter().find(|d| d.over(self.pos)); self.roll_out(c, surface(land, decks, self.pos).1, deck.map_or((0., 0.), |d| (d.high(self.pos).1, d.push())), dt) } else {
            // hands off, the jet holds its path, adding the G a turn needs up to about 45 degrees of bank
            let heavy = (1. - 0.6 * smooth(air.stiff, air.stiff * 1.3, self.ias())) * (1. - 0.75 * smooth(air.tuck, air.tuck + 0.08, mach)); let level = self.u.z / self.u.z.hypot(self.r.z).max(0.01); let (least, a, b) = if self.easy { (0.25, 0.1, 0.25) } else { (0.6, 0.6, 0.72) }; let hold = self.u.z + (dir.truncate().length() / level.max(least) - self.u.z) * smooth(a, b, level);
            // the simple aircraft are easy for a player: let go of everything and it rolls level, pull and it keeps the bank it has
            let bank = (-self.r.z).atan2(self.u.z); let roll = if !self.easy || self.u.z < 0. || self.f.z.abs() > 0.85 { c.roll } else { c.roll + (-bank * 1.2).clamp(-0.45, 0.45) * (1. - smooth(0.02, 0.3, c.roll.abs())) * (1. - smooth(0.05, 0.3, c.pitch)) * smooth(0., 0.35, self.u.z) }; let want = if c.pitch > 0. { hold + c.pitch * (air.most - hold) * heavy } else { hold + c.pitch * (3. + hold) };
            let aim = ((want * m * G / qs - lift0) / 4.3).clamp(-0.2, air.aoa.0 - air.aoa.1 * self.gear_at); let vv = v.max(35.); let path = acc - Vec3::Z * G;
            let nod = ((aim - self.aoa) * air.nod.0).clamp(-0.9, 0.9); self.nod += (nod - self.nod) * (dt * air.nod.1).min(1.); let pitch = self.nod + path.dot(side) / vv; let yaw = beta * 2.5 + c.yaw * 0.25 + path.dot(self.r) / vv - if air.prop && !air.twin { 0.03 * mil * (1. - smooth(40., 110., v)) } else { 0. };      // the propeller pulls a slow Skyraider a little to the left
            let quick = air.quick * heavy * (self.ias() / 170.).clamp(0.12, 1.) * (1. - 0.6 * smooth(0.25, 0.44, self.aoa)); self.spin += (roll * quick - self.spin) * (dt * if (roll * quick).abs() < self.spin.abs() { air.spin.0 } else { air.spin.1 }).min(1.);
            let (f, r, u) = (self.f, self.r, self.u); self.f = f + (u * pitch + r * yaw) * dt; self.u = u + (r * self.spin - f * pitch) * dt; self.frame();
        }
        let over = self.ias() - air.dive; if over > 0. { self.hp = (self.hp - over * dt).max(1.); if over > air.dive * 0.15 { return Some("Came apart in the dive") } }      // too fast for the airframe: first it is damaged, then it breaks
        let was = self.pos; let step = self.rest + if self.ground { let (_, base, moved, _) = surface(land, decks, self.pos); (self.vel - base) * dt + moved } else { self.vel * dt }; self.pos += step; self.rest = step - (self.pos - was);
        self.strain = (self.strain + ((self.g - air.strain).max(0.) * 0.09 - 0.16 * (self.g < 6.) as u8 as f32) * dt).clamp(0., 1.);
        let low = self.pos.z - self.f.z.abs() * 2.; let (floor, base, _, deck) = surface(land, decks, self.pos); let floor = floor + WHEELS; let paved = deck.is_some() || Land::paved(self.pos);
        if self.ground { if self.pos.z > floor + 0.4 && (self.vel.z > 0. || self.pos.z > floor + 3.) && !deck.is_some_and(|d| decks[d].high(self.pos).1 > 0.) { self.ground = false; self.spin = 0.; self.cat = None } else if self.vel.z <= 0. || self.pos.z < floor { self.pos.z = floor; self.vel.z = self.vel.z.max(0.) } }        // rising wheels are left alone, or they would never leave the runway
        else if self.pos.z <= floor {
            if deck.is_some() && self.pos.z < floor - 1.5 { return Some("Flew into the ship") } if deck.is_none() && land.sea(self.pos.x, self.pos.y) { return Some("Went into the sea") }
            if self.gear_at < 0.95 { return Some("Hit the ground with the gear up") } if self.vel.z < if deck.is_some() { -8.5 } else { air.sink } { return Some("Came down too hard") } if self.r.z.abs() > air.tilt || self.f.z < -0.07 { return Some("Hit the ground out of balance") }
            if !paved { return Some("Came down off the runway") }
            self.ground = true; self.pos.z = floor; self.vel.z = 0.; self.lean = (-self.r.z).atan2(self.u.z);
        } else if crate::london::hit(self.pos) { return Some("Flew into a building")
        } else if low < land.top(self.pos.x, self.pos.y) && !paved { return Some(if land.sea(self.pos.x, self.pos.y) { "Went into the sea" } else { "Flew into the ground" }) }
        let v = (self.vel - base).length(); if self.ground && !paved && v > 30. { return Some("Ran off the runway at speed") }
        if let Some(d) = deck.filter(|_| self.ground && self.hook && self.wire.is_none() && v > 20.) {     // the hook trails eight metres behind the wheels
            let d = &decks[d]; let (a, b) = (d.strip(was - self.f * 8. + d.moved), d.strip(self.pos - self.f * 8.)); if let Some(n) = d.wires().iter().position(|w| a.y < *w && b.y >= *w && b.x.abs() < 18.) { self.wire = Some(v * v / 190.); self.trap = n + 1 }
        }
        None
    }
    /// Rolling on a runway or a moving deck, whose own speed is `base`.
    fn roll_out(&mut self, c: &Ctl, base: Vec3, (slope, push): (f32, f32), dt: f32) {
        self.vel -= base; let v = self.speed(); let nose = self.f.z.asin() - slope; let air = self.air(); let tail = air.prop && !air.twin; let lift = c.pitch > 0.1 && v > if air.prop { 30. } else { 58. }; self.nod += (if lift { 0.11 * c.pitch } else { -0.09 } - self.nod) * (dt * 5.).min(1.); let rest = if tail { 0.19 * (1. - smooth(16., 34., v)) } else { 0. }; let least = (nose + 0.15 * dt).min(rest); let nose = nose + self.nod * dt; if nose < least || nose > 0.23 { self.nod = 0. } let nose = nose.clamp(least, 0.23);
        let a = self.f.x.atan2(self.f.y) + (c.yaw + c.roll).clamp(-1., 1.) * dt * if self.cat.is_some() || self.wire.is_some() { 0. } else { let t = smooth(10., 22., v); (v / 1.5).min(1.) * (0.45 * (1. - t) + 4. / v.max(9.) * t) }; let flat = vec3(a.sin(), a.cos(), 0.);
        let nose = nose + slope; let up = if slope > 0. { v * slope } else { self.vel.z }; let mut along = self.vel.dot(flat); let grip = (0.25 + 4.4 * c.brake) * dt; along = if along.abs() < grip && self.spool < 0.15 { 0. } else { along - grip * along.signum() };
        if let Some(d) = self.cat { if d == 0. && !(c.cat && self.spool > 0.8) { along = 0. } else { if push > 0. { along *= d.max(0.01).min(1.) } along += push * dt; let d = d + along * dt; self.cat = (d < STROKE).then_some(d) } }
        if let Some(pull) = self.wire { along = (along - pull * dt).max(0.); if along < 0.5 { along = 0.; if self.power < 0.15 { self.wire = None; self.hook = false } } }
        self.vel = flat * along + Vec3::Z * up + base; self.f = flat * nose.cos() + Vec3::Z * nose.sin(); self.r = flat.cross(Vec3::Z); self.u = self.r.cross(self.f);
        self.lean *= (1. - dt * 5.).max(0.); let (s, c) = self.lean.sin_cos(); (self.r, self.u) = (self.r * c - self.u * s, self.u * c + self.r * s);
    }
}

/// Height, speed and last move of whatever is underneath: a carrier's deck, or the ground.
fn surface(land: &Land, decks: &[Deck], p: Vec3) -> (f32, Vec3, Vec3, Option<usize>) { match decks.iter().position(|d| d.over(p)) { Some(k) => (decks[k].high(p).0, decks[k].vel(), decks[k].moved, Some(k)), None => (land.height(p.x, p.y), Vec3::ZERO, Vec3::ZERO, None) } }

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Arm { Gun, Aim9, Aim120, Mk82, Gbu12, Harpoon, Maverick, Harm, Tank, Rocket, Rockeye, Phoenix, Small, Heavy, Torpedo }
pub struct Store { pub arm: Arm, pub name: &'static str, pub short: &'static str, kg: f32 }
pub const STORES: [Store; 15] = [
    Store { arm: Arm::Gun, name: "20 mm cannon", short: "GUN", kg: 0. }, Store { arm: Arm::Aim9, name: "AIM-9M heat missile", short: "9M", kg: 86. }, Store { arm: Arm::Aim120, name: "AIM-120 radar missile", short: "120", kg: 160. }, Store { arm: Arm::Mk82, name: "Mk 82 dumb bomb", short: "MK82", kg: 240. },
    Store { arm: Arm::Gbu12, name: "GBU-12 laser bomb", short: "GB12", kg: 275. }, Store { arm: Arm::Harpoon, name: "AGM-84 Harpoon", short: "HARP", kg: 526. }, Store { arm: Arm::Maverick, name: "AGM-65 Maverick", short: "MAV", kg: 300. }, Store { arm: Arm::Harm, name: "AGM-88 HARM anti-radar", short: "HARM", kg: 360. },
    Store { arm: Arm::Tank, name: "fuel tank", short: "TANK", kg: 130. }, Store { arm: Arm::Rocket, name: "70 mm rocket", short: "RKT", kg: 14. }, Store { arm: Arm::Rockeye, name: "Mk 20 Rockeye", short: "MK20", kg: 222. }, Store { arm: Arm::Phoenix, name: "AIM-54 Phoenix", short: "54", kg: 460. },
    Store { arm: Arm::Small, name: "100 lb bomb", short: "100", kg: 49. }, Store { arm: Arm::Heavy, name: "1,000 lb bomb", short: "1000", kg: 454. }, Store { arm: Arm::Torpedo, name: "Mk 13 torpedo", short: "TORP", kg: 900. }];
pub const LOADS: [(&str, Load); 7] = [("All-round", [0, 2, 2, 4, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0]), ("Air to air", [0, 2, 6, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Laser bombs", [0, 2, 2, 0, 6, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Tank killer", [0, 2, 2, 0, 0, 0, 4, 0, 0, 0, 2, 0, 0, 0, 0]), ("Ship killer", [0, 2, 2, 0, 0, 4, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("HARM, anti-radar", [0, 2, 2, 4, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0]), ("Close support", [0, 2, 2, 0, 0, 0, 2, 0, 0, 38, 2, 0, 0, 0, 0])];
/// Weapons that go by another name on some aircraft: the rows of AIR, the column, and its long and short name.
const OWN: &[(&[usize], usize, &str, &str)] = &[
    (&[5], 2, "AIM-7 Sparrow", "7M"), (&[10, 20], 2, "AIM-7E Sparrow", "7E"), (&[11, 17, 18, 20, 21, 26], 1, "AIM-9B heat missile", "9B"), (&[10], 1, "AIM-9E heat missile", "9E"), (&[16], 1, "AIM-9G heat missile", "9G"), (&[16, 21], 7, "AGM-45 Shrike", "SHRK"), (&[16], 6, "AGM-62 Walleye", "WALL"), (&[10, 16], 4, "Paveway laser bomb", "PAVE"),
    (&[18, 19], 0, "four 20 mm cannons", "GUN"), (&[20, 21, 22], 0, "no cannon", "NONE"), (&[23], 0, "23 mm cannon", "GUN"), (&[24], 0, "three 30 mm cannons", "GUN"), (&[25], 0, "37 and 23 mm cannons", "GUN"), (&[22, 23, 25], 1, "K-13 heat missile", "K13"), (&[22, 23, 24, 25], 3, "250 kg dumb bomb", "FAB"), (&[22, 23, 24, 25], 9, "57 mm rocket", "S5"), (&[11], 7, "AGM-45 Shrike", "SHRK"), (&[2, 7, 9], 0, "30 mm cannon", "GUN"), (&[3, 8, 14, 15], 0, "23 mm cannon", "GUN"), (&[12], 0, "30 mm cannons", "GUN"), (&[13], 0, "no cannon", "NONE"),
    (&[2, 7, 9], 1, "R-73 heat missile", "R73"), (&[3, 8, 12], 1, "PL-5 heat missile", "PL5"), (&[2, 7, 9], 2, "R-27 radar missile", "R27"), (&[14, 15], 1, "R-60 heat missile", "R60"), (&[14], 2, "R-24 radar missile", "R24"), (&[15], 2, "R-40 radar missile", "R40"), (&[15], 11, "R-33 long-range missile", "R33"), (&[8], 2, "SD-10 radar missile", "SD10"), (&[2, 3, 7, 8, 9, 12, 14], 3, "250 kg dumb bomb", "FAB"), (&[8], 4, "LT-2 laser bomb", "LT2"), (&[8], 5, "C-802 ship killer", "C802"), (&[8], 7, "LD-10 anti-radar", "LD10"),
    (&[7, 9, 14], 9, "80 mm rocket", "S8"), (&[2, 3, 12], 9, "57 mm rocket", "S5"), (&[8], 9, "90 mm rocket", "RKT"), (&[2, 7, 8, 9, 14], 10, "250 kg cluster bomb", "RBK"),
    (&[27, 28, 29], 0, "six .50 machine guns", "GUNS"), (&[30, 32], 0, "two .50 machine guns", "GUNS"), (&[31], 0, "two 20 mm cannons", "GUNS"), (&[33], 0, "20 mm and four .50s", "GUNS"), (&[34], 0, "20 mm and 7.7 mm guns", "GUNS"), (&[35], 0, "two 7.7 mm guns", "GUNS"), (&[36], 0, "no guns", "NONE"),
    (&[37, 38], 0, "eight .303 machine guns", "GUNS"), (&[39], 0, ".303 machine gun", "GUN"), (&[40], 0, "two 20 mm and two 7.9 mm", "GUNS"), (&[41], 0, "two 20 mm and four 7.9 mm", "GUNS"), (&[42], 0, "two 7.9 mm machine guns", "GUNS"), (&[43], 0, "7.9 mm machine gun", "GUN"), (&[44], 0, "two 20 mm and four .303s", "GUNS"), (&[45], 0, "four 20 mm cannons", "GUNS"), (&[46], 0, "four 20 mm and four .303s", "GUNS"), (&[47], 0, "six .50 machine guns", "GUNS"), (&[48], 0, "eight .50 machine guns", "GUNS"), (&[49], 0, "20 mm and four .50s", "GUNS"), (&[50], 0, "20 mm and two 13 mm", "GUNS"), (&[51], 0, "four 20 mm and two 13 mm", "GUNS"), (&[52], 0, "two 20 mm and two 13 mm", "GUNS"),
    (&[39, 44, 45, 46, 47, 48, 49], 3, "500 lb bomb", "500"), (&[40, 41, 42, 43, 50, 51, 52], 3, "250 kg bomb", "250"), (&[40, 42, 43, 52], 12, "50 kg bomb", "50"), (&[42, 43, 51, 52], 13, "500 kg bomb", "500"), (&[45, 46], 9, "60 lb rocket", "RP3"), (&[48], 9, "5 in rocket", "HVAR"), (&[41, 44, 45, 46, 47, 48, 49, 50, 51, 52], 8, "drop tank", "TANK"),
    (&[53], 0, "eight .50 machine guns", "GUNS"), (&[27, 28, 29, 30, 31, 32, 33, 53], 3, "500 lb bomb", "500"), (&[34, 35, 36], 3, "250 kg bomb", "250"), (&[27, 28, 29, 30, 31, 32, 33, 34, 35, 36], 8, "drop tank", "TANK"), (&[34, 35, 36], 12, "60 kg bomb", "60"), (&[34, 35, 36], 14, "Type 91 torpedo", "TORP")];
/// The long and the short name of a row of STORES on one aircraft.
pub fn store(k: usize, make: usize) -> (&'static str, &'static str) { OWN.iter().find(|o| o.1 == k && o.0.contains(&make)).map_or((STORES[k].name, STORES[k].short), |o| (o.2, o.3)) }
/// What a computer pilot who only fights other jets carries.
const FIGHTER: Load = [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/// The same for one kind of aircraft: the old ones have heat missiles only.
pub fn fighter(kind: usize) -> Load { let mut l = FIGHTER; if loads(kind)[0].1[2] == 0 { l[2] = 0 } l[1] = l[1].min(stations(kind).iter().map(|s| s.1.iter().filter(|o| o.0 == 1).map(|o| o.1).max().unwrap_or(0)).sum()); l }
/// Where things hang, and what each place takes: a column of Load and how many. The first choice is nothing. Body sides are the two wells under the intakes.
pub const STATIONS: [(&str, &[(usize, u32)]); 5] = [("Wing tips", &[(0, 0), (1, 2)]), ("Outer wings", &[(0, 0), (1, 4), (2, 4), (3, 4), (4, 4), (5, 2), (6, 2), (7, 2), (9, 38), (10, 4)]), ("Inner wings", &[(0, 0), (8, 2), (2, 4), (3, 4), (4, 2), (5, 2), (6, 2), (7, 2), (9, 38), (10, 4)]), ("Body sides", &[(0, 0), (2, 2)]), ("Belly", &[(0, 0), (8, 1), (3, 2), (4, 1), (10, 2)])];
/// The F-104 carries Sidewinders, plain bombs, rockets and tanks, and nothing cleverer.
pub const STAR_STATIONS: [(&str, &[(usize, u32)]); 3] = [("Wing tips", &[(0, 0), (1, 2), (8, 2)]), ("Under the wings", &[(0, 0), (3, 2), (9, 38), (8, 2)]), ("Belly", &[(0, 0), (1, 2), (3, 1)])];
pub const STAR_LOADS: [(&str, Load); 5] = [("Air defence", [0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 4, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 2, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 4, 0, 0, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0]), ("Long strike", [0, 2, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0])];
/// The J-11 has room for ten things and no outside tanks: it holds enough inside.
const J11_STATIONS: [(&str, &[(usize, u32)]); 5] = [("Wing tips", &[(0, 0), (1, 2)]), ("Outer wings", &[(0, 0), (1, 2), (3, 2), (9, 32), (10, 2)]), ("Inner wings", &[(0, 0), (2, 2), (3, 4), (9, 32), (10, 4)]), ("Under intakes", &[(0, 0), (2, 2), (3, 2), (10, 2)]), ("Belly", &[(0, 0), (2, 2), (3, 2), (10, 2)])];
const J11_LOADS: [(&str, Load); 5] = [("Air to air", [0, 4, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Light", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 4, 2, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Cluster bombs", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0]), ("Close support", [0, 2, 2, 2, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0])];
const MIG_STATIONS: [(&str, &[(usize, u32)]); 3] = [("Outer wings", &[(0, 0), (1, 2), (3, 2), (8, 2)]), ("Inner wings", &[(0, 0), (1, 2), (3, 2), (9, 32)]), ("Belly", &[(0, 0), (8, 1), (3, 1)])];
const MIG_LOADS: [(&str, Load); 5] = [("Air defence", [0, 4, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 2, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 2, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 2, 0, 0, 0, 0, 0, 0, 1, 32, 0, 0, 0, 0, 0]), ("Long strike", [0, 0, 0, 2, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0])];
type Places = &'static [(&'static str, &'static [(usize, u32)])];
type Loads = &'static [(&'static str, Load)];
const F16: (Places, Loads) = (&[("Wing tips", &[(0, 0), (1, 2), (2, 2)]), ("Outer wings", &[(0, 0), (1, 2), (2, 2)]), ("Middle wings", &[(0, 0), (1, 2), (2, 2), (3, 4), (4, 4), (6, 4), (7, 2), (9, 38), (10, 4)]), ("Inner wings", &[(0, 0), (8, 2), (3, 4), (10, 4)]), ("Belly", &[(0, 0), (8, 1)])],
    &[("Air to air", [0, 2, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 2, 2, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Laser bombs", [0, 2, 2, 0, 4, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Tank killer", [0, 2, 2, 0, 0, 0, 4, 0, 1, 0, 4, 0, 0, 0, 0]), ("HARM, anti-radar", [0, 2, 2, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 0, 0])]);
const F14: (Places, Loads) = (&[("Gloves, outer", &[(0, 0), (1, 2)]), ("Gloves, inner", &[(0, 0), (1, 2), (2, 2), (11, 2)]), ("Tunnel, front", &[(0, 0), (11, 2), (2, 2), (3, 2), (4, 2), (10, 2)]), ("Tunnel, rear", &[(0, 0), (11, 2), (2, 2), (3, 2), (4, 2), (10, 2)]), ("Under intakes", &[(0, 0), (8, 2)])],
    &[("Fleet defence", [0, 2, 4, 0, 0, 0, 0, 0, 2, 0, 0, 2, 0, 0, 0]), ("Six Phoenix", [0, 2, 0, 0, 0, 0, 0, 0, 2, 0, 0, 6, 0, 0, 0]), ("Laser bombs", [0, 2, 2, 0, 4, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 4, 0, 2, 0, 0, 0, 0, 2, 0, 2, 0, 0, 0, 0]), ("Dogfight", [0, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
const F15: (Places, Loads) = (&[("Outer rails", &[(0, 0), (1, 2), (2, 2)]), ("Inner rails", &[(0, 0), (1, 2), (2, 2)]), ("Body", &[(0, 0), (2, 4)]), ("Wing tanks", &[(0, 0), (8, 2)]), ("Belly", &[(0, 0), (8, 1)])],
    &[("Air to air", [0, 4, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 2, 6, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Wing tanks", [0, 4, 4, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Dogfight", [0, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Eight AIM-120", [0, 0, 8, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0])]);
const MIG29: (Places, Loads) = (&[("Outer wings", &[(0, 0), (1, 2)]), ("Middle wings", &[(0, 0), (1, 2), (3, 2), (9, 40), (10, 2)]), ("Inner wings", &[(0, 0), (2, 2), (3, 2), (8, 2), (9, 40), (10, 2)]), ("Belly", &[(0, 0), (8, 1)])],
    &[("Air to air", [0, 4, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Light", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 2, 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 2, 2, 0, 0, 0, 0, 0, 1, 40, 0, 0, 0, 0, 0]), ("Long patrol", [0, 2, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0])]);
const JF17: (Places, Loads) = (&[("Wing tips", &[(0, 0), (1, 2)]), ("Outer wings", &[(0, 0), (1, 2), (2, 4), (3, 2), (9, 32)]), ("Inner wings", &[(0, 0), (8, 2), (3, 2), (4, 2), (5, 2), (7, 2), (10, 2)]), ("Belly", &[(0, 0), (8, 1), (3, 2), (4, 1)])],
    &[("Air to air", [0, 2, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 2, 4, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Laser bombs", [0, 2, 4, 0, 2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Anti-radar", [0, 2, 4, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0]), ("Ship killer", [0, 2, 4, 0, 0, 2, 0, 0, 1, 0, 0, 0, 0, 0, 0])]);
const SU33: (Places, Loads) = (&[("Wing tips", &[(0, 0), (1, 2)]), ("Outer wings", &[(0, 0), (1, 2), (3, 2), (9, 40), (10, 2)]), ("Inner wings", &[(0, 0), (2, 4), (3, 4), (9, 40), (10, 4)]), ("Under intakes", &[(0, 0), (2, 2), (3, 2), (10, 2)]), ("Belly", &[(0, 0), (2, 2), (3, 2), (10, 2)])],
    &[("Air to air", [0, 4, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Light, for the ramp", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 4, 2, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Cluster bombs", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0]), ("Rockets", [0, 2, 4, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0])]);
const F4: (Places, Loads) = (&[("Outer wings", &[(0, 0), (8, 2), (3, 6)]), ("Inner wings", &[(0, 0), (1, 4), (3, 6), (4, 4), (6, 4), (9, 38), (10, 6)]), ("Body wells", &[(0, 0), (2, 4)]), ("Belly", &[(0, 0), (8, 1), (3, 6), (10, 6)])],
    &[("Air to air", [0, 4, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 4, 4, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 0, 4, 12, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Mavericks", [0, 0, 4, 0, 0, 0, 4, 0, 3, 0, 0, 0, 0, 0, 0]), ("Laser bombs", [0, 0, 4, 0, 4, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0])]);
const A4: (Places, Loads) = (&[("Outer wings", &[(0, 0), (3, 2), (7, 2), (9, 38)]), ("Inner wings", &[(0, 0), (1, 2), (8, 2), (3, 6), (7, 2), (9, 38), (10, 4)]), ("Belly", &[(0, 0), (8, 1), (3, 6), (10, 2)])],
    &[("Bombs", [0, 0, 0, 8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long strike", [0, 0, 0, 6, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Cluster bombs", [0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 4, 0, 0, 0, 0]), ("Rockets", [0, 2, 0, 0, 0, 0, 0, 0, 1, 38, 0, 0, 0, 0, 0]), ("Shrike, anti-radar", [0, 0, 0, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 0, 0])]);
const MIG19: (Places, Loads) = (&[("Outer wings", &[(0, 0), (1, 2), (3, 2), (9, 32)]), ("Inner wings", &[(0, 0), (8, 2)])],
    &[("Air defence", [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 2, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 0, 0, 0, 0, 0, 0, 0, 2, 32, 0, 0, 0, 0, 0])]);
/// The Intruder has no cannon and no afterburner, and carries more than anyone.
const A6: (Places, Loads) = (&[("Outer wings", &[(0, 0), (1, 2), (3, 12), (4, 2), (5, 2), (6, 2), (7, 2), (9, 38), (10, 6)]), ("Inner wings", &[(0, 0), (8, 2), (1, 2), (3, 12), (4, 2), (5, 2), (6, 2), (7, 2), (10, 6)]), ("Belly", &[(0, 0), (8, 1), (3, 4), (4, 1), (10, 4)])],
    &[("Laser bombs", [0, 0, 0, 0, 4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long strike", [0, 0, 0, 12, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Two dozen bombs", [0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Tank killer", [0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 6, 0, 0, 0, 0]), ("Ship killer", [0, 0, 0, 0, 0, 4, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("HARM, anti-radar", [0, 0, 0, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 0, 0]), ("Sidewinders", [0, 4, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0])]);
const MIG23: (Places, Loads) = (&[("Wing gloves", &[(0, 0), (2, 2), (3, 2), (9, 40), (10, 2)]), ("Under intakes", &[(0, 0), (1, 4), (3, 2), (10, 2)]), ("Belly", &[(0, 0), (8, 1)])],
    &[("Air to air", [0, 4, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Light", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 0, 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 4, 0, 0, 0, 0, 0, 0, 1, 40, 0, 0, 0, 0, 0]), ("Cluster bombs", [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 4, 0, 0, 0, 0])]);
/// The MiG-31 is an interceptor and nothing else: it cannot carry a bomb.
const MIG31: (Places, Loads) = (&[("Outer wings", &[(0, 0), (1, 4), (8, 2)]), ("Inner wings", &[(0, 0), (2, 2), (1, 4)]), ("Belly, front", &[(0, 0), (11, 2)]), ("Belly, rear", &[(0, 0), (11, 2)])],
    &[("Interceptor", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0]), ("Long patrol", [0, 0, 2, 0, 0, 0, 0, 0, 2, 0, 0, 4, 0, 0, 0]), ("Two R-33", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0]), ("Light", [0, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Heat missiles", [0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
const A7: (Places, Loads) = (&[("Cheeks", &[(0, 0), (1, 2)]), ("Outer wings", &[(0, 0), (3, 4), (4, 2), (6, 2), (7, 2), (9, 38), (10, 4)]), ("Middle wings", &[(0, 0), (3, 6), (4, 2), (6, 2), (7, 2), (9, 38), (10, 4)]), ("Inner wings", &[(0, 0), (8, 2), (3, 4), (4, 2), (10, 2)])],
    &[("Bombs", [0, 2, 0, 10, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Long strike", [0, 2, 0, 6, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Laser bombs", [0, 2, 0, 0, 4, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Close support", [0, 2, 0, 0, 0, 0, 2, 0, 2, 38, 0, 0, 0, 0, 0]), ("Shrike, anti-radar", [0, 2, 0, 0, 0, 0, 0, 4, 2, 0, 0, 0, 0, 0, 0])]);
const F105: (Places, Loads) = (&[("Outer wings", &[(0, 0), (1, 2), (3, 2), (9, 38)]), ("Inner wings", &[(0, 0), (8, 2), (3, 4), (9, 38)]), ("Belly", &[(0, 0), (8, 1), (3, 6)])],
    &[("MiG patrol", [0, 2, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Long strike", [0, 0, 0, 2, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 2, 0, 6, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 0, 0, 0, 0, 0, 0, 0, 3, 38, 0, 0, 0, 0, 0]), ("Twelve bombs", [0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
const F100: (Places, Loads) = (&[("Outer wings", &[(0, 0), (3, 2), (9, 38)]), ("Middle wings", &[(0, 0), (8, 2), (3, 2)]), ("Inner wings", &[(0, 0), (1, 4), (3, 2), (9, 38)])],
    &[("Escort", [0, 4, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Long strike", [0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 0, 0, 4, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Close support", [0, 0, 0, 2, 0, 0, 0, 0, 2, 38, 0, 0, 0, 0, 0]), ("Six bombs", [0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
/// The Skyraider carries its own weight, but never a missile.
const A1: (Places, Loads) = (&[("Outer wings", &[(0, 0), (3, 6), (9, 38)]), ("Inner wings", &[(0, 0), (8, 2), (3, 2), (9, 38)]), ("Belly", &[(0, 0), (8, 1), (3, 1)])],
    &[("Rescue escort", [0, 0, 0, 0, 0, 0, 0, 0, 3, 38, 0, 0, 0, 0, 0]), ("Long strike", [0, 0, 0, 6, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 0, 0, 8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Close support", [0, 0, 0, 6, 0, 0, 0, 0, 1, 38, 0, 0, 0, 0, 0]), ("Nine bombs", [0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
const F4C: (Places, Loads) = (&[("Outer wings", &[(0, 0), (8, 2), (3, 6)]), ("Inner wings", &[(0, 0), (1, 4), (3, 6), (9, 38)]), ("Body wells", &[(0, 0), (2, 4)]), ("Belly", &[(0, 0), (8, 1), (3, 6)])],
    &[("MiG patrol", [0, 4, 4, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Light", [0, 4, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 0, 4, 12, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Close support", [0, 0, 4, 6, 0, 0, 0, 0, 2, 38, 0, 0, 0, 0, 0])]);
const A6A: (Places, Loads) = (&[("Outer wings", &[(0, 0), (1, 2), (3, 12), (7, 2), (9, 38), (10, 6)]), ("Inner wings", &[(0, 0), (8, 2), (3, 12), (7, 2), (10, 6)]), ("Belly", &[(0, 0), (8, 1), (3, 4), (10, 4)])],
    &[("Sidewinders", [0, 2, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Two dozen bombs", [0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Long strike", [0, 0, 0, 12, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Close support", [0, 0, 0, 12, 0, 0, 0, 0, 1, 38, 0, 0, 0, 0, 0]), ("Cluster bombs", [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 12, 0, 0, 0, 0]), ("Shrike, anti-radar", [0, 0, 0, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 0, 0])]);
/// Two rails and a tank, no cannon.
const MIG21PF: (Places, Loads) = (&[("Wings", &[(0, 0), (1, 2), (3, 2), (9, 32)]), ("Belly", &[(0, 0), (8, 1)])],
    &[("Air defence", [0, 2, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Light", [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 0, 0, 0, 0, 0, 0, 0, 1, 32, 0, 0, 0, 0, 0])]);
const MIG21MF: (Places, Loads) = (&[("Outer wings", &[(0, 0), (1, 2), (8, 2)]), ("Inner wings", &[(0, 0), (1, 2), (3, 2), (9, 32)]), ("Belly", &[(0, 0), (8, 1)])],
    &[("Air defence", [0, 4, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Long patrol", [0, 2, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 2, 0, 2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 2, 0, 0, 0, 0, 0, 0, 1, 32, 0, 0, 0, 0, 0])]);
/// Cannons first: the day fighter has no missiles.
const MIG19S: (Places, Loads) = (&[("Outer wings", &[(0, 0), (3, 2), (9, 32)]), ("Inner wings", &[(0, 0), (8, 2)])],
    &[("Air defence", [0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Light", [0; 15]), ("Bombs", [0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 0, 0, 0, 0, 0, 0, 0, 2, 32, 0, 0, 0, 0, 0])]);
const MIG17: (Places, Loads) = (&[("Wings", &[(0, 0), (8, 2), (1, 2), (3, 2), (9, 32)])],
    &[("Air defence", [0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Light", [0; 15]), ("Bombs", [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0, 0, 0]), ("Two K-13, late ones", [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
/// The same places as on the F-104G; over the North they flew with four Sidewinders and tanks under the wings.
const F104C: Loads = &[("MiG patrol", [0, 4, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Light", [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Bombs", [0, 2, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Rockets", [0, 2, 0, 0, 0, 0, 0, 0, 2, 38, 0, 0, 0, 0, 0]), ("Four tanks", [0, 2, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0])];
/// The Pacific of 1943: guns, tanks, bombs and torpedoes. Rockets came a year later.
const F4U: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1), (3, 1), (13, 1)])],
    &[("Fighter sweep", [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Light", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("1,000 lb bomb", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]), ("500 lb bomb", [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
const F6F: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1)]), ("Inner wings", &[(0, 0), (3, 2), (13, 2)])],
    &[("Fleet patrol", [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Light", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Two 500 lb bombs", [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Bombs and tank", [0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0])]);
const F4F: (Places, Loads) = (&[("Inner wings", &[(0, 0), (8, 2)]), ("Outer wings", &[(0, 0), (12, 2)])],
    &[("Fleet patrol", [0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Light", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Two 100 lb bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0]), ("Bombs and tanks", [0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0])]);
const SBD: (Places, Loads) = (&[("Belly", &[(0, 0), (3, 1), (13, 1)]), ("Outer wings", &[(0, 0), (12, 2)])],
    &[("Scout, no bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("500 lb bomb", [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("1,000 lb bomb", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]), ("500 lb and two 100 lb", [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0])]);
const SB2C: (Places, Loads) = (&[("Bomb bay", &[(0, 0), (3, 2), (13, 1)]), ("Outer wings", &[(0, 0), (12, 2), (8, 2)])],
    &[("Scout, two tanks", [0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("1,000 lb bomb", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]), ("Two 500 lb bombs", [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("1,000 lb and two 100 lb", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0])]);
const TBF: (Places, Loads) = (&[("Bomb bay", &[(0, 0), (14, 1), (3, 4), (12, 8)]), ("Outer wings", &[(0, 0), (8, 2)])],
    &[("Patrol, two tanks", [0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Torpedo", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]), ("Four 500 lb bombs", [0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Eight 100 lb bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0])]);
const MITCHELL: (Places, Loads) = (&[("Bomb bay", &[(0, 0), (3, 6), (13, 2), (12, 12)])], &[("Strafer, guns only", [0; 15]), ("Twelve 100 lb bombs", load(&[(12, 12)])), ("Six 500 lb bombs", load(&[(3, 6)])), ("Two 1,000 lb bombs", load(&[(13, 2)]))]);
const P38: (Places, Loads) = (&[("Inner wings", &[(0, 0), (8, 2), (3, 2), (13, 2)])],
    &[("Long escort", [0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]), ("Light", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Two 1,000 lb bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0]), ("Two 500 lb bombs", [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
const ZERO: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1)]), ("Outer wings", &[(0, 0), (12, 2)])],
    &[("Long patrol", [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]), ("Light", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Two 60 kg bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0]), ("Bombs and tank", [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0])]);
const VAL: (Places, Loads) = (&[("Belly", &[(0, 0), (3, 1)]), ("Outer wings", &[(0, 0), (12, 2)])],
    &[("Scout, no bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("250 kg bomb", [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("250 kg and two 60 kg", [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0]), ("Two 60 kg bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0])]);
const KATE: (Places, Loads) = (&[("Belly", &[(0, 0), (14, 1), (3, 2), (12, 6)])],
    &[("Scout, no bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Torpedo", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]), ("Two 250 kg bombs", [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), ("Six 60 kg bombs", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0])]);
/// A load written as pairs: the row of STORES and how many.
const fn load(v: &[(usize, u32)]) -> Load { let mut l = [0; 15]; let mut i = 0; while i < v.len() { l[v[i].0] = v[i].1; i += 1 } l }
/// Fighters of 1940 carried guns and nothing else, so a pilot of Fighter Command has nothing to choose.
const SPIT1: (Places, Loads) = (&[], &[("Eight machine guns", [0; 15])]);
const BLENHEIM: (Places, Loads) = (&[("Bomb bay", &[(0, 0), (3, 2), (12, 8)])], &[("Scout, no bombs", [0; 15]), ("Eight 100 lb bombs", load(&[(12, 8)])), ("Two 500 lb bombs", load(&[(3, 2)]))]);
const BF109E: (Places, Loads) = (&[("Belly", &[(0, 0), (3, 1), (12, 4)])], &[("Fighter sweep", [0; 15]), ("Four 50 kg bombs", load(&[(12, 4)])), ("250 kg bomb", load(&[(3, 1)]))]);
const BF110: (Places, Loads) = (&[("Belly", &[(0, 0), (3, 2)]), ("Outer wings", &[(0, 0), (8, 2)])], &[("Escort", [0; 15]), ("Long escort, two tanks", load(&[(8, 2)])), ("Two 250 kg bombs", load(&[(3, 2)]))]);
const JU87: (Places, Loads) = (&[("Belly", &[(0, 0), (3, 1), (13, 1)]), ("Outer wings", &[(0, 0), (12, 4)])], &[("Scout, no bombs", [0; 15]), ("250 kg bomb", load(&[(3, 1)])), ("500 kg bomb", load(&[(13, 1)])), ("250 kg and four 50 kg", load(&[(3, 1), (12, 4)]))]);
const JU88: (Places, Loads) = (&[("Bomb bay", &[(0, 0), (12, 10)]), ("Inner wings", &[(0, 0), (3, 4), (13, 2)])], &[("Scout, no bombs", [0; 15]), ("Ten 50 kg bombs", load(&[(12, 10)])), ("Four 250 kg bombs", load(&[(3, 4)])), ("Four 250 kg and ten 50 kg", load(&[(3, 4), (12, 10)])), ("Two 500 kg and ten 50 kg", load(&[(13, 2), (12, 10)]))]);
const SPIT9: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1), (3, 1)])], &[("Fighter sweep", [0; 15]), ("Long patrol, one tank", load(&[(8, 1)])), ("500 lb bomb", load(&[(3, 1)]))]);
const TYPHOON: (Places, Loads) = (&[("Wings", &[(0, 0), (9, 8), (3, 2), (13, 2), (8, 2)])], &[("Light", [0; 15]), ("Long patrol, two tanks", load(&[(8, 2)])), ("Two 500 lb bombs", load(&[(3, 2)])), ("Eight rockets", load(&[(9, 8)])), ("Two 1,000 lb bombs", load(&[(13, 2)]))]);
const MOSQUITO: (Places, Loads) = (&[("Bomb bay", &[(0, 0), (3, 2)]), ("Wings", &[(0, 0), (3, 2), (9, 8), (8, 2)])], &[("Long patrol, two tanks", load(&[(8, 2)])), ("Light", [0; 15]), ("Four 500 lb bombs", load(&[(3, 4)])), ("Rockets and two bombs", load(&[(3, 2), (9, 8)]))]);
const P51: (Places, Loads) = (&[("Wings", &[(0, 0), (8, 2), (3, 2), (13, 2)])], &[("Long escort, two tanks", load(&[(8, 2)])), ("Light", [0; 15]), ("Two 500 lb bombs", load(&[(3, 2)])), ("Two 1,000 lb bombs", load(&[(13, 2)]))]);
const P47: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1), (3, 1)]), ("Inner wings", &[(0, 0), (8, 2), (3, 2), (13, 2)]), ("Outer wings", &[(0, 0), (9, 8)])], &[("Escort, belly tank", load(&[(8, 1)])), ("Light", [0; 15]), ("Three 500 lb bombs", load(&[(3, 3)])), ("Rockets and two 500 lb bombs", load(&[(3, 2), (9, 8)])), ("Two 1,000 lb bombs", load(&[(13, 2)]))]);
const BF109G: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1), (3, 1)])], &[("Air defence", [0; 15]), ("Long patrol, one tank", load(&[(8, 1)])), ("250 kg bomb", load(&[(3, 1)]))]);
const FW190A: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1), (3, 1), (13, 1)])], &[("Air defence", [0; 15]), ("Long patrol, one tank", load(&[(8, 1)])), ("250 kg bomb", load(&[(3, 1)])), ("500 kg bomb", load(&[(13, 1)]))]);
const FW190F: (Places, Loads) = (&[("Belly", &[(0, 0), (8, 1), (3, 1), (13, 1)]), ("Outer wings", &[(0, 0), (12, 4)])], &[("Light", [0; 15]), ("Four 50 kg bombs", load(&[(12, 4)])), ("250 kg and four 50 kg", load(&[(3, 1), (12, 4)])), ("500 kg bomb", load(&[(13, 1)]))]);
pub fn stations(make: usize) -> Places { [&STATIONS[..], &STAR_STATIONS, &J11_STATIONS, &MIG_STATIONS, F16.0, F14.0, F15.0, MIG29.0, JF17.0, SU33.0, F4.0, A4.0, MIG19.0, A6.0, MIG23.0, MIG31.0, A7.0, F105.0, F100.0, A1.0, F4C.0, A6A.0, MIG21PF.0, MIG21MF.0, MIG19S.0, MIG17.0, &STAR_STATIONS, F4U.0, F6F.0, F4F.0, SBD.0, SB2C.0, TBF.0, P38.0, ZERO.0, VAL.0, KATE.0, SPIT1.0, SPIT1.0, BLENHEIM.0, BF109E.0, BF110.0, JU87.0, JU88.0, SPIT9.0, TYPHOON.0, MOSQUITO.0, P51.0, P47.0, P38.0, BF109G.0, FW190A.0, FW190F.0, MITCHELL.0][make] }
pub fn loads(make: usize) -> Loads { [&LOADS[..], &STAR_LOADS, &J11_LOADS, &MIG_LOADS, F16.1, F14.1, F15.1, MIG29.1, JF17.1, SU33.1, F4.1, A4.1, MIG19.1, A6.1, MIG23.1, MIG31.1, A7.1, F105.1, F100.1, A1.1, F4C.1, A6A.1, MIG21PF.1, MIG21MF.1, MIG19S.1, MIG17.1, F104C, F4U.1, F6F.1, F4F.1, SBD.1, SB2C.1, TBF.1, P38.1, ZERO.1, VAL.1, KATE.1, SPIT1.1, SPIT1.1, BLENHEIM.1, BF109E.1, BF110.1, JU87.1, JU88.1, SPIT9.1, TYPHOON.1, MOSQUITO.1, P51.1, P47.1, P38.1, BF109G.1, FW190A.1, FW190F.1, MITCHELL.1][make] }
/// The load of another aircraft that does the job of a Hornet load: the first row is for the air, the third drops bombs, the fourth supports troops.
pub fn like(hornet: usize, make: usize) -> usize { let last = loads(make).len() - 1; let n = match (make, hornet) { (0, n) => n, (13, 1) => 6, (13, 4 | 5) => hornet, (_, 0 | 1) => 0, (2, 6) => 4, (8, 4) => 4, (8, 3 | 6) => 2, (4, 5) => 4, (_, 3 | 5 | 6) => 3, _ => 2 }; n.min(last) }
/// Add up a choice for every station.
pub fn hang(picks: &[usize; 5], make: usize) -> Load { let mut l = [0; 15]; for (p, s) in picks.iter().zip(stations(make)) { let (k, n) = s.1[*p % s.1.len()]; l[k] += n } l }
pub fn weight(l: &Load) -> f32 { l.iter().zip(&STORES).map(|(n, s)| *n as f32 * s.kg).sum::<f32>() + l[8] as f32 * EXTRA }
impl Arm {
    pub fn air(self) -> bool { matches!(self, Arm::Aim9 | Arm::Aim120 | Arm::Phoenix) }
    /// Guided by radar, so it needs a lock.
    pub fn radar(self) -> bool { matches!(self, Arm::Aim120 | Arm::Phoenix) }
    pub fn bomb(self) -> bool { matches!(self, Arm::Mk82 | Arm::Gbu12 | Arm::Rocket | Arm::Rockeye | Arm::Small | Arm::Heavy | Arm::Torpedo) }
    /// Harm at the middle, metres of full harm, and metres over which it fades to nothing.
    fn burst(self) -> (f32, f32, f32) { match self { Arm::Rocket => (40., 8., 14.), Arm::Rockeye => (85., 45., 35.), Arm::Small => (60., 8., 22.), Arm::Heavy => (260., 18., 60.), Arm::Torpedo => (420., 20., 20.), _ => (130., 12., 40.) } }
    /// Needs a target marked on the ground.
    pub fn smart(self) -> bool { matches!(self, Arm::Gbu12 | Arm::Harpoon | Arm::Maverick | Arm::Harm) }
    /// Push in m/s2, seconds of burn, seconds of flight, drag and the hardest turn in G.
    fn motor(self) -> (f32, f32, f32, f32, f32) { match self { Arm::Aim120 => (230., 6., 60., 0.00011, 35.), Arm::Phoenix => (62., 27., 130., 0.00008, 20.), Arm::Maverick => (110., 3.5, 45., 0.00012, 14.), Arm::Harm => (150., 7., 80., 0.00012, 14.), Arm::Harpoon => (17.3, 400., 400., 0.0003, 8.), _ => (225., 2.7, 16., 0.00024, 38.) } }
}
/// `target` is a jet, `mark` something on the ground.
pub struct Missile { pub pos: Vec3, pub vel: Vec3, pub target: Option<usize>, pub mark: Option<usize>, pub arm: Arm, pub t: f32, pub enemy: bool, pub radar: bool, pub(crate) by: Option<usize>, pub from: usize }                      // `by` is the jet that must keep its radar on the target
pub struct Bomb { pub pos: Vec3, pub vel: Vec3, pub arm: Arm, pub(crate) mark: Option<usize>, spot: Vec3, pub(crate) from: usize }
pub struct Bullet { pub pos: Vec3, pub vel: Vec3, t: f32, pub enemy: bool, from: usize, /// Its share of what all the guns do together.
    part: f32 }
pub struct Puff { pub pos: Vec3, pub vel: Vec3, pub r: f32, pub grow: f32, pub t: f32, pub life: f32, pub hot: f32 }
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kind { Shed, Fuel, Truck, Tank, Launcher, Hulk, Destroyer, Landing, Friend, Lorry, Escort, Amphib, Hawk, Hangar, Depot, Flak, Bridge, Junk, Pilot, Jolly, Radar }
impl Kind {
    /// Belongs to the defenders of the island.
    pub fn blue(self) -> bool { matches!(self, Kind::Friend | Kind::Lorry | Kind::Escort | Kind::Amphib | Kind::Hawk | Kind::Hangar | Kind::Depot | Kind::Pilot | Kind::Jolly | Kind::Radar) }
    pub fn ship(self) -> bool { matches!(self, Kind::Destroyer | Kind::Landing | Kind::Escort | Kind::Amphib | Kind::Junk) }
    /// What a pilot of one side calls it.
    pub fn name(self, red: bool) -> &'static str { match (self, self.blue() != red) { (Kind::Radar, _) => "Radar station", (Kind::Junk, _) if here().chan() && !here().britain() => "Coaster", (Kind::Launcher, false) if here().chan() => "88 mm gun", (Kind::Landing | Kind::Amphib, _) if here().britain() => "Merchant ship", (Kind::Launcher | Kind::Hawk, _) if here().props() => "Heavy gun", (Kind::Junk, _) if here().props() => "Barge", (Kind::Landing | Kind::Amphib, _) if here().props() => "Transport", (Kind::Jolly, _) if here().props() => "Flying boat", (Kind::Tank | Kind::Friend, true) => "Our tank", (Kind::Truck | Kind::Lorry, true) => "Our truck", (Kind::Destroyer | Kind::Escort, true) => "Our escort", (Kind::Launcher | Kind::Hawk, true) => "Our battery", (Kind::Shed | Kind::Hangar, _) => "Hangar", (Kind::Fuel | Kind::Depot, _) => "Fuel tank", (Kind::Truck | Kind::Lorry, _) => "Truck", (Kind::Tank | Kind::Friend, _) => "Tank", (Kind::Flak, _) => "Flak gun", (Kind::Bridge, _) => "Bridge", (Kind::Junk, _) => "Supply boat", (Kind::Pilot, _) => "Our pilot", (Kind::Jolly, _) => "Rescue helicopter", (Kind::Launcher, _) if here().nam() => "SA-2 site", (Kind::Launcher, _) => "Launcher", (Kind::Hawk, _) => "Hawk battery", (Kind::Hulk, _) => "Old wreck", (Kind::Destroyer | Kind::Escort, _) => "Destroyer", (Kind::Landing, _) => "Landing ship", (Kind::Amphib, _) => "Marine ship" } }
    /// Shoots at whatever flies near. In 1943 batteries and warships do it with guns as well.
    pub(crate) fn gun(self) -> bool { self == Kind::Flak || here().props() && matches!(self, Kind::Launcher | Kind::Hawk | Kind::Destroyer | Kind::Escort) }
    /// Furthest a missile battery fires, or 0 if it is not one. The SA-2 reaches far, but not down low.
    pub(crate) fn reach(self) -> f32 { match self { _ if here().props() => 0., Kind::Launcher if here().nam() => 18000., Kind::Launcher | Kind::Hawk => 7500., Kind::Destroyer | Kind::Escort => 12000., _ => 0. } }
}
/// Something on the ground or the sea. `must` marks the ones the mission is about; `drive` is its speed in m/s.
pub struct Target { pub pos: Vec3, pub hp: f32, pub kind: Kind, pub must: bool, pub drive: f32, pub heading: f32, pub track: f32, pub(crate) cool: f32, left: u32, path: Option<(Vec2, Vec2)>, rest: Vec2, pub(crate) eye: usize, pub gone: bool }                     // `path` is a round trip it keeps making, from the first point to the second
impl Target { /// A ship that has fired nothing yet has eight missiles.
    pub(crate) fn calm(&mut self) { self.left = 8 }
    /// Where it is `dt` later. Far from the middle of the map a slow step is smaller than a coordinate can hold, so what was lost is carried on in `rest`.
    fn next(&mut self, dt: f32) -> Vec2 { let a = self.heading.to_radians(); let step = vec2(a.sin(), a.cos()) * self.drive * dt + self.rest; let p = self.pos.truncate(); let to = p + step; self.rest = step - (to - p); to }
    pub(crate) fn new(land: &Land, x: f32, y: f32, kind: Kind, must: bool) -> Target { let p = if kind == Kind::Bridge { vec2(x, y) } else { crate::london::lane(vec2(x, y)) }; Target { pos: land.ground(p.x, p.y), hp: match kind { Kind::Destroyer | Kind::Escort => 260., Kind::Landing | Kind::Amphib => 200., Kind::Bridge => 380., Kind::Junk => 60., _ => 100. }, kind, must, drive: 0., heading: 0., track: 0., cool: 0., left: 6, path: None, rest: Vec2::ZERO, eye: 0, gone: false } } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mission { Demo, Boat, Tanker, Duel, Intercept, Convoy, Fleet, Strike, Free, War, Front, Sead, Escort, Rescue }
/// `start` counts the home bases first and then the carriers; `load` is a row of LOADS.
pub struct Brief { pub mission: Mission, pub name: &'static str, pub start: usize, pub load: usize, pub text: &'static str }
const fn brief(mission: Mission, name: &'static str, start: usize, load: usize, text: &'static str) -> Brief { Brief { mission, name, start, load, text } }
pub const MISSIONS: [Brief; 9] = [
    brief(Mission::Demo, "First flight", 0, 0, "Take off, try the weapons on the range east of the strip and on the drones to the north, then land. Nothing shoots back."),
    brief(Mission::Boat, "Carrier landing", 9, 0, "Ride the catapult, fly once around the ship and catch a wire. Hook down, wheels down, 3.5 degrees, full power as you touch in case you miss."),
    brief(Mission::Tanker, "Fill up", 9, 0, "You are low on fuel, four miles behind a tanker. Put the probe out, ease into the basket and hold still until the tanks are full."),
    brief(Mission::Duel, "Dogfight", 0, 1, "One J-11, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Intercept", 1, 1, "Three J-11s are circling over the strait, west of Hsinchu. Shoot them all down, then bring the jet home."),
    brief(Mission::Convoy, "Beachhead", 0, 3, "Six vehicles have broken out of the beach west of Ching Chuan Kang, a missile launcher among them. Stop them all before they reach the town, about ten minutes from now, then land. Stop on a runway or trap on a carrier to rearm."),
    brief(Mission::Fleet, "Landing fleet", 0, 4, "Three landing ships are crossing the strait towards Taichung with two destroyers. Sink the landing ships. The destroyers can reach you six miles out, so stay low or use HARMs on them first."),
    brief(Mission::Strike, "Longtian airfield", 1, 2, "Bomb the airfield at Longtian on the Fujian coast: two hangars and three fuel tanks. Two launchers guard it and a J-11 is close by. A tanker is waiting north of Taoyuan."),
    brief(Mission::Free, "Free flight", 0, 0, "The whole map, for as long as you like. Every base across the strait has a launcher, fighters patrol the coast and ships are in the strait. Stop at any home base or carrier for fuel and weapons.")];
/// The single missions a pilot of the PLA can fly.
const RED_MISSIONS: [Brief; 5] = [
    brief(Mission::Duel, "Dogfight", 11, 1, "One enemy of your own class, head on, four miles away at your height. You start in the air. The flight ends when one of you goes down."),
    brief(Mission::Intercept, "Intercept", 12, 1, "Three Taiwanese Starfighters are circling over the strait, east of Longtian. Shoot them all down, then bring the jet home."),
    brief(Mission::Fleet, "Relief convoy", 14, 2, "Three Marine ships are crossing the strait towards Kinmen with two destroyers. Sink the Marine ships. The destroyers can reach you six miles out, so come in low, below 150 feet."),
    brief(Mission::Strike, "Magong airfield", 14, 2, "Bomb the airfield at Magong, in the middle of the strait: two hangars and three fuel tanks. Two Hawk batteries guard it and a Hornet is close by."),
    brief(Mission::Free, "Free flight", 12, 0, "The whole map, for as long as you like. Every base on Taiwan has a Hawk battery, fighters patrol the coast and ships are at sea. Stop at any home base for fuel and weapons.")];
/// The single missions of one side in the war being flown.
pub fn missions(red: bool) -> &'static [Brief] { if here().chan() { crate::channel::briefs(red) } else if here().pac() { crate::pacific::BRIEFS[red as usize] } else if here().nam() { crate::vietnam::BRIEFS[red as usize] } else if red { &RED_MISSIONS } else { &MISSIONS } }
/// What a mission is like for one side. `None` where that side has no part in it.
pub fn brief_for(m: Mission, red: bool) -> Option<&'static Brief> { missions(red).iter().find(|b| b.mission == m) }
/// Places to start are counted: the defenders' fields, their two carriers, and from here on the fields of the PLA.
pub fn shore() -> usize { here().homes + here().decks.len().min(2) }
/// After those comes the carrier of the PLA.
pub fn liaoning() -> usize { shore() + here().bases.len() - here().homes }
pub fn places() -> usize { liaoning() + (here().decks.len() > 2) as usize }
/// The carrier of a place to start, counted as in here().decks, and back.
pub fn deck_of(start: usize) -> usize { if start == liaoning() { 2 } else { start - here().homes } }
pub fn start_on(deck: usize) -> usize { if deck == 2 { liaoning() } else { here().homes + deck } }
/// The airfield of a place to start, or None for a ship.
pub fn field(start: usize) -> Option<&'static Base> { if start < here().homes { Some(&here().bases[start]) } else { here().bases.get(here().homes + start.checked_sub(shore())?) } }
/// The field that computer pilots of one side take off from to reach a front.
fn rise(enemy: bool, k: usize) -> Vec2 { let n = here().homes; here().bases[match (here().nam(), enemy) { _ if here().chan() => crate::channel::rise(enemy, k), _ if here().pac() => if enemy { n + [4, 0, 1][k] } else { [1, 0, 0][k] }, (true, true) => n + [5, 4, 3][k], (true, false) => 0, (_, true) => n + 1 + k, _ => 5 }].at }
/// What flies the fighter patrol over the carriers.
/// Aircraft with propellers cover the same ground in more time.
fn haste() -> f32 { if here().props() { 0.58 } else { 1. } }
fn cap() -> usize { if here().nam() { crate::vietnam::crew(false, false)[0] } else { 5 } }
/// The place to start that is this airfield.
pub fn start_at(b: &Base) -> usize { let i = here().bases.iter().position(|q| q.at == b.at).unwrap(); if i < here().homes { i } else { i - here().homes + shore() } }
pub fn homes(red: bool) -> &'static [Base] { if red { &here().bases[here().homes..] } else { &here().bases[..here().homes] } }
/// Where one kind of aircraft can start.
pub fn starts(make: usize) -> Range<usize> { match (AIR[make].red, AIR[make].sea) { (false, true) => 0..shore(), (false, false) => 0..here().homes, (true, false) => shore()..liaoning(), (true, true) => shore()..places() } }
/// Where to land: the touchdown point, the way in, how fast it is moving, and the glide path in degrees.
pub struct Pad { pub pos: Vec3, pub heading: f32, pub slope: f32, pub deck: Option<usize> }
impl Pad {
    fn dir(&self) -> Vec3 { let a = self.heading.to_radians(); vec3(a.sin(), a.cos(), 0.) }
    /// Metres still to go, and how many degrees right of the line and above the path.
    pub fn off(&self, p: Vec3) -> (f32, f32, f32) { let (d, f) = (p - self.pos, self.dir()); let out = -d.dot(f); let far = out.max(1.); (out, (d.dot(vec3(f.y, -f.x, 0.)) / (far + if self.deck.is_some() { 150. } else { 1500. })).atan().to_degrees(), ((d.z - WHEELS) / far).atan().to_degrees() - self.slope) }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode { Nav, Air, Ground }
/// What the autopilot is holding: height in metres, heading in degrees, indicated speed in m/s.
#[derive(Clone, Copy, Default)]
pub struct Hold { pub height: Option<f32>, pub heading: Option<f32>, pub speed: Option<f32> }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Snd { Gun, Launch, Boom, Radio, Good, Drop, Hit }

/// What a pair of computer pilots is sent up for in the campaign.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Errand { Patrol, Strike, Escort, Hunt, Bombers }
/// A task of the campaign as it is flown: which jets and targets belong to it, and how many bombers got through.
pub struct Order { pub task: Task, pub jets: Range<usize>, pub targets: Range<usize>, pub leaked: u32, pub closed: bool, pub(crate) told: bool, pub(crate) idle: f32 }
pub struct Fight {
    pub land: &'static Land, pub mission: Mission, pub night: bool, pub t: f32, pub jets: Vec<Jet>, pub targets: Vec<Target>, pub bombs: Vec<Bomb>, pub missiles: Vec<Missile>, pub bullets: Vec<Bullet>, pub puffs: Vec<Puff>, pub radio: Vec<(f32, String)>,
    /// The other pilots of your side on a server: their row in `jets` and their name.
    pub pals: Vec<(usize, String)>, pub decks: Vec<Deck>, pub tankers: Vec<Tanker>, pub mark: Option<usize>, pub way: usize, pub load: Load, pub orders: Vec<Order>, pub popup: Option<(f32, Task)>, pub blue: [u32; 2], pub(crate) lines: [Vec2; 3], /// The Battle of Britain while nobody has landed: there is no fighting on the ground.
    quiet: bool, stirs: Vec<String>, chat_t: f32, talk_t: f32, pub lock: Option<usize>, pub arm: Arm, pub mode: Mode, pub master: bool, pub salvo: u32, pub slow_gun: bool, pub one_rocket: bool, pub hold: Hold, pub(crate) ripple: u32, last_ias: f32, pub tone: f32, pub flew: bool, pub kills: u32, pub level: usize, pub landing: Option<(&'static str, u32)>, done: bool, pub spot: usize, pub inbound: bool, pub cleared: bool, pub rolling: bool, pub crew: f32, pub role: Role, pub deeds: Vec<Deed>, pub news: Vec<(usize, News)>, pub flashes: Vec<Vec3>, gust: Vec3, pub(crate) shift: f32, fresh_t: f32, pub seat: Option<Seat>, pub doom: Option<(f32, &'static str)>, pub clock: f32, pub mood: Option<f32>, pub seed: u32, pub sky: Sky, pub over: Option<(bool, String)>, pub sounds: Vec<Snd>, pub rng: Rng, smoke_t: f32, pub rio: crate::rio::Rio, pub(crate) warn_t: f32, pub(crate) watched: bool, pub(crate) once: bool, pub room: bool, pub nav: crate::nav::Nav, /// Charts show where the player is even in a war without such charts.
    pub shown: bool, /// Craters in the runways, and those that the war has not heard of yet.
    pub holes: Vec<Hole>, dug: Vec<Hole>, up: Vec<&'static str>, pub(crate) clean: bool, pub(crate) alarm: crate::dodge::Alarm,
}
pub fn start_name(i: usize) -> &'static str { field(i).map_or_else(|| here().decks[deck_of(i)], |b| b.name) }
pub use crate::land::country;
impl Bomb {
    /// A rocket is a bomb with a push: its motor burns out so soon that it may as well leave at full speed.
    pub(crate) fn new(j: &Jet, arm: Arm, mark: Option<usize>, spot: Vec3) -> Bomb { Bomb { pos: j.pos - j.u * 2., vel: j.vel + if arm == Arm::Rocket { j.f * 480. } else { Vec3::ZERO }, arm, mark, spot, from: 0 } }
    /// A torpedo in the water: `spot` is where it went in.
    pub fn runs(&self) -> bool { self.arm == Arm::Torpedo && self.vel.z == 0. && self.pos.z <= 0. }
    fn fall(&mut self, dt: f32, clock: f32) { if self.runs() { self.pos += self.vel * dt; return } let v = self.vel.length(); self.vel -= (self.vel * v * 0.00006 + Vec3::Z * G) * dt; self.pos += (self.vel + wind(clock, self.pos.z)) * dt }
}
fn near(a: Vec3, step: Vec3, b: Vec3, bstep: Vec3) -> f32 { let (d, v) = (b - a, bstep - step); let t = (-d.dot(v) / v.length_squared().max(1e-6)).clamp(0., 1.); (d + v * t).length() }

/// The pilot after pulling the handle: rocket seat, then small parachute, then the big one.
#[derive(Clone, Copy, Debug)]
pub struct Seat { pub pos: Vec3, pub vel: Vec3, pub f: Vec3, pub r: Vec3, pub u: Vec3, pub t: f32, pub chute: f32, pub down: bool }

/// Light and weather at one moment. shortcut: the same over the whole map, until flights are long enough to cross a front.
#[derive(Clone, Copy, Debug)]
pub struct Sky { pub sun: Vec3, pub light: f32, pub bad: f32, pub gaps: f32, pub sight: f32, pub base: f32, pub rain: f32 }
impl Sky {
    /// `minute` counts from midnight. `bad` runs from 0, a clear day, to 1, a storm.
    pub fn new(minute: f32, bad: f32) -> Sky {
        let h = (minute / 60.).rem_euclid(24.); let up = (h - 5.6).min(18.4 - h); let a = (h - 6.) / 12. * std::f32::consts::PI; let bad = bad.clamp(0., 1.);
        Sky { sun: vec3(a.cos() * 0.9, -0.42, (a.sin() * 0.95).max(-0.2)).normalize(), light: smooth(-0.6, 0.8, up), bad, gaps: 0.78 - 0.47 * bad - 0.2 * smooth(0.4, 0.75, bad), sight: 1.12 - 0.12 * smooth(0., 0.3, bad) - 0.72 * smooth(0.4, 1., bad), base: 3300. - 1700. * smooth(0.35, 0.9, bad), rain: smooth(0.7, 0.92, bad) }
    }
    /// Weather drifts between a new mood every five hours.
    pub fn mood(minute: f32, seed: u32) -> f32 { let k = (minute / 300.).floor(); let at = |k: f32| { let mut r = Rng((k as u32).wrapping_mul(2654435761).wrapping_add(seed.wrapping_mul(40503)) | 1); r.f(); r.f(); r.f() }; let (a, b) = (at(k), at(k + 1.)); a + (b - a) * smooth(0., 1., minute / 300. - k) }
    /// How closed the cloud is, 0 to 1.
    pub fn cover(&self) -> f32 { ((0.56 - self.gaps) / 0.2).clamp(0., 1.) }
    pub fn name(&self) -> &'static str { if self.rain > 0.6 { "storm" } else if self.rain > 0. { "rain" } else if self.cover() > 0.5 { "overcast" } else if self.bad > 0.2 { "broken cloud" } else { "clear" } }
    /// Closed cloud between two places: heat seekers, lasers, cameras and eyes do not see through it.
    pub fn hides(&self, a: Vec3, b: Vec3) -> bool { self.cover() > 0.6 && (a.z - self.base) * (b.z - self.base) < 0. }
}

/// Fuelled, armed and ready to go at a home base, or hooked to a carrier's catapult.
fn at_home(decks: &[Deck], start: usize, load: Load) -> Jet {
    let (p, h, deck) = match field(start) { None => { let k = deck_of(start); (decks[k].world(decks[k].cats()[0]) + Vec3::Z * WHEELS, decks[k].heading, Some(&decks[k])) } Some(b) => (b.world(0., -RUNWAY.1 + 60.) + Vec3::Z * WHEELS, b.heading, None) };
    let mut j = Jet { vel: deck.map_or(Vec3::ZERO, |d| d.vel()), cat: deck.map(|_| 0.), stores: load, ..Jet::new(p, h.to_radians(), 0., start >= shore()) }; j.fuel = j.full(); j.rounds = j.air().rounds; j
}
impl Fight {
    /// A mission as the briefing sets it up.
    #[cfg(test)] pub fn new(mission: Mission, night: bool, seed: u32) -> Fight { let b = MISSIONS.iter().find(|b| b.mission == mission).unwrap(); Fight::plan(mission, night, seed, b.start, LOADS[b.load].1, 1).lined_up() }
    pub fn plan(mission: Mission, night: bool, seed: u32, start: usize, load: Load, level: usize) -> Fight {
        let red = start >= shore(); if let Some((duty, p)) = crate::vietnam::job(mission, red) { let mut w = War::new(seed, level); if w.quiet() && duty == Duty::Support { crate::channel::land(&mut w) } let mut f = Fight::war(&w, &w.own(duty, p, red), None, start, load, seed); f.once = true; return f } let land = country(); let on = |x: f32, y: f32, k, must| Target::new(land, x, y, k, must); let mig = |x, y, z, h, v| Jet::new(vec3(x, y, z), h, v, true); let south = std::f32::consts::PI; let mut start = start;
        let fleet = |at: [(Vec2, f32); 2]| -> Vec<Deck> { here().decks.iter().enumerate().map(|(k, n)| if k == 2 { Deck::red(n, here().north, 150.) } else { Deck::new(n, at[k].0, at[k].1) }).collect() };
        let sail = |x: f32, y: f32, k, must, heading: f32| Target { pos: vec3(x, y, 0.), drive: 8., heading, left: 8, ..on(x, y, k, must) };
        let (decks, tankers): (Vec<Deck>, Vec<Tanker>) = (fleet(here().cruise), here().tankers[0].map(|t| Tanker::new(t.0, t.1, t.2)).into());
        let (others, targets, say): (Vec<Jet>, Vec<Target>, &str) = match mission {
            Mission::Demo => { let drone = |x, h| Jet { drone: true, rounds: 0., stores: [0; 15], flares: 0, hp: 40., ..mig(x, 7000., 1900., h, 170.) };
                (vec![drone(-3000., 0.), drone(3000., south)], [(0., 0.), (-130., 90.), (140., 60.), (60., -150.)].iter().enumerate().map(|(i, o)| on(RANGE.0 + o.0, RANGE.1 + o.1, if i == 0 { Kind::Shed } else { Kind::Hulk }, false)).collect(), "Tower: good morning. The slash key opens your radio. Call for taxi when you are ready.") }
            Mission::Boat => { start = start.max(here().homes); (vec![], vec![], "Boss: good morning. Taxi to a catapult, then call for hook-up on the radio.") }
            Mission::Tanker => (vec![], vec![], "Texaco: basket is out, we are flying straight. Come on in."),
            Mission::Intercept | Mission::Convoy | Mission::Fleet | Mission::Strike | Mission::Free if here().nam() => crate::vietnam::lay(mission, red, land),
            Mission::Intercept if red => ([(-75000., 90000., 5000., 0.), (-72000., 90600., 5300., south), (-77000., 103000., 6500., south)].map(|(x, y, z, h)| Jet { kind: 1, stores: fighter(1), ..Jet::new(vec3(x, y, z), h, 220., false) }).into(), vec![], "Control: three Starfighters over the strait, thirty-five miles south-east. Cleared to fire."),
            Mission::Fleet if red => (vec![], vec![sail(-150000., 10000., Kind::Amphib, true, 276.), sail(-148500., 11500., Kind::Amphib, true, 276.), sail(-147500., 9000., Kind::Amphib, true, 276.), sail(-154000., 13500., Kind::Escort, false, 276.), sail(-150500., 6000., Kind::Escort, false, 276.)], "Control: Marine ships forty miles south-east, steaming for Kinmen."),
            Mission::Strike if red => { let b = &here().bases[7]; let d = |x: f32, y: f32, k, must| { let p = b.world(x, y); on(p.x, p.y, k, must) };
                (vec![Jet { stores: FIGHTER, ..Jet::new(vec3(b.at.x + 5000., b.at.y + 9000., 3600.), 0., 200., false) }], vec![d(250., 330., Kind::Hangar, true), d(250., -330., Kind::Hangar, true), d(380., 80., Kind::Depot, true), d(380., 120., Kind::Depot, true), d(380., 160., Kind::Depot, true), d(-500., -900., Kind::Hawk, false), d(620., 1300., Kind::Hawk, false), d(180., 60., Kind::Lorry, false)], "Control: Magong is ninety miles south-east, over water all the way. Watch for missiles.") }
            Mission::Intercept => (vec![mig(-40000., 58000., 5000., 0., 220.), mig(-37000., 58600., 5300., south, 220.), mig(-42000., 71000., 6500., south, 220.)], vec![], "Control: three bandits over the strait, thirty-five miles west. Cleared to fire."),
            Mission::Convoy => (vec![], (0..6).map(|i| { let x = -6200. - i as f32 * 75.; Target { drive: 14., ..on(x, road(x), match i { 2 => Kind::Launcher, 0 | 3 => Kind::Tank, _ => Kind::Truck }, true) } }).collect(), "Tower: enemy column on the road from the beach. Get going."),
            Mission::Fleet => (vec![], vec![sail(-66000., 26000., Kind::Landing, true, 115.), sail(-67500., 24500., Kind::Landing, true, 115.), sail(-68500., 27000., Kind::Landing, true, 115.), sail(-62000., 22500., Kind::Destroyer, false, 115.), sail(-65500., 30000., Kind::Destroyer, false, 115.)], "Control: landing ships thirty-five miles west, coming your way."),
            Mission::Strike => { let b = &here().bases[10]; let d = |x: f32, y: f32, k, must| { let p = b.world(x, y); on(p.x, p.y, k, must) };
                (vec![mig(b.at.x - 5000., b.at.y + 9000., 3600., 0., 200.)], vec![d(250., 330., Kind::Shed, true), d(250., -330., Kind::Shed, true), d(380., 80., Kind::Fuel, true), d(380., 120., Kind::Fuel, true), d(380., 160., Kind::Fuel, true), d(-500., -900., Kind::Launcher, false), d(620., 1300., Kind::Launcher, false), d(180., 60., Kind::Truck, false)], "Control: Longtian is across the strait, ninety miles north-west. Watch for missiles.") }
            Mission::Duel => (vec![Jet { stores: FIGHTER, rounds: 150., ..Jet::new(vec3(500., 4500., 2700.), south, 230. * haste(), !red) }], vec![], "Control: bandit, twelve o'clock, four miles, same height."),
            Mission::War | Mission::Front | Mission::Sead | Mission::Escort | Mission::Rescue => (vec![], vec![], if red { "Command: check in when you are ready." } else { "Strike: good launch. Check in when you are ready." }),
            Mission::Free if red => { let mut q: Vec<Target> = here().bases[..here().homes].iter().flat_map(|b| [(-500., -900., Kind::Hawk), (250., 330., Kind::Hangar), (380., 120., Kind::Depot)].map(|(x, y, k)| { let p = b.world(x, y); on(p.x, p.y, k, false) })).collect(); q.extend([sail(-15000., 60000., Kind::Amphib, false, 200.), sail(-13000., 61500., Kind::Escort, false, 200.)]);
                ([0, 1, 3, 4].iter().flat_map(|k| [0., 1.].map(|n| { let b = &here().bases[*k]; Jet { kind: [1, 4, 0, 6, 1][*k], stores: fighter([1, 4, 0, 6, 1][*k]), rounds: 150., ..Jet::new(vec3(b.at.x - 9000. - n * 2000., b.at.y - 7000. - n * 600., 5500. + n * 200.), n * south, 220., false) } })).collect(), q, "Control: the sky is yours. Expect fighters over the coast of Taiwan.") }
            Mission::Free => { let mut q: Vec<Target> = here().bases[here().homes..].iter().flat_map(|b| [(-500., -900., Kind::Launcher), (250., 330., Kind::Shed), (380., 120., Kind::Fuel)].map(|(x, y, k)| { let p = b.world(x, y); on(p.x, p.y, k, false) })).collect(); q.extend([sail(-75000., 38000., Kind::Landing, false, 200.), sail(-73000., 39500., Kind::Destroyer, false, 200.)]);
                (here().bases[here().homes..].iter().step_by(2).flat_map(|b| [mig(b.at.x + 9000., b.at.y - 7000., 5500., 0., 220.), mig(b.at.x + 11000., b.at.y - 7600., 5700., south, 220.)]).collect(), q, "Control: the sky is yours. Expect fighters near the far coast.") }
        };
        let (decks, tankers) = if mission == Mission::War { (fleet(here().group.map(|p| (p, 10.))), here().tankers[1].map(|t| Tanker::new(t.0, t.1, t.2)).into()) } else { (decks, tankers) };
        let tankers = if here().props() { vec![] } else { tankers };      // nobody refuels in the air yet
        let me = match mission { Mission::Duel => { let j = Jet::new(vec3(0., -3000., 2600.), 0., 230. * haste(), red); Jet { stores: load, fuel: j.full() * 0.67, rounds: j.air().rounds, ..j } } Mission::Tanker => { let t = &tankers[0]; Jet { stores: load, fuel: 700., ..Jet::new(t.pos - t.f * 7000. - Vec3::Z * 60., t.f.x.atan2(t.f.y), 180., false) } }, _ => { let j = at_home(&decks, start, load); Jet { fuel: if mission == Mission::Demo { 3300. } else { j.fuel }, ..j } } };
        let mut jets = vec![me]; jets.extend(others); if mission == Mission::Duel { jets[1].awake = true; jets[1].stores[2] = 0; jets[0].stores[3..].fill(0) } let flew = !jets[0].ground;
        let mut f = Fight { land, mission, night, t: 0., jets, targets, bombs: vec![], missiles: vec![], bullets: vec![], puffs: vec![], radio: vec![(0., say.into())], pals: vec![], decks, tankers, mark: None, way: match mission { Mission::Tanker => 3, Mission::Boat => 2, Mission::Demo => 1, _ => 0 }, load, orders: vec![], popup: None, blue: [0; 2], lines: [Vec2::ZERO; 3], quiet: false, stirs: vec![], chat_t: 45., talk_t: 0., lock: None, arm: Arm::Gun, mode: Mode::Nav, master: false, salvo: 1, slow_gun: false, one_rocket: false, hold: Hold::default(), ripple: 0, last_ias: 0., tone: 0., flew, kills: 0, level, landing: None, done: false, spot: 0, inbound: false, cleared: false, rolling: false, crew: 0., role: Role::Solo, deeds: vec![], news: vec![], flashes: vec![], gust: Vec3::ZERO, shift: 0., fresh_t: 0., seat: None, doom: None, clock: if night { 1380. } else { 660. }, mood: Some(0.3), seed, sky: Sky::new(if night { 1380. } else { 660. }, 0.3), over: None, sounds: vec![Snd::Radio], rng: Rng(seed | 1), smoke_t: 0., rio: Default::default(), warn_t: 12., watched: false, clean: true, once: false, room: false, up: vec![], alarm: Default::default(), nav: Default::default(), shown: false, holes: vec![], dug: vec![] }; if mission == Mission::Free { f.haulers() } if !f.flew { f.park(start, 0) } f
    }
    /// Put the player in another aircraft of the same side, for the flight just set up.
    pub fn flying(mut self, kind: usize) -> Fight {
        if self.mission == Mission::Duel { let k = [2, 3, 0, 1, 7, 9, 2, 4, 4, 5, 23, 25, 10, 12, 10, 5, 23, 25, 25, 25, 22, 25, 20, 10, 10, 18, 22, 34, 34, 34, 34, 34, 34, 34, 27, 29, 29, 40, 40, 40, 37, 38, 38, 38, 51, 50, 50, 50, 51, 50, 47, 44, 48, 34][kind]; (self.jets[1].kind, self.jets[1].stores) = (k, { let mut l = [0; 15]; l[1] = fighter(k)[1]; l }) }        // someone of about the same age
        let j = &mut self.jets[0]; let part = (j.fuel / j.full()).min(1.); (j.kind, j.easy) = (kind, AIR[kind].easy); let own = loads(kind); for (k, n) in j.stores.iter_mut().enumerate() { if !own.iter().any(|l| l.1[k] > 0) && !stations(kind).iter().any(|s| s.1.iter().any(|o| o.0 == k && o.1 > 0)) { *n = 0 } } if self.mission == Mission::Duel && j.stores[1] + j.stores[2] == 0 { j.stores[1] = fighter(kind)[1].min(2) } self.load = j.stores; j.fuel = j.full() * part; j.rounds = j.air().rounds; if j.air().old { (j.flares, j.chaff) = (0, 0) } if j.rounds == 0. { self.arm = self.suits(Mode::Nav)[0] }
        if let Some(b) = here().bases.iter().find(|b| b.at.distance(self.jets[0].pos.truncate()) < 500.).map(start_at).filter(|_| self.parked().is_none() && self.jets[0].ground && self.jets[0].cat.is_none() && !self.cleared) { self.park(b, self.spot) } self
    }
    /// Start at another time of day, with weather that stays (`mood`) or drifts.
    pub fn at_time(mut self, clock: f32, mood: Option<f32>) -> Fight { (self.clock, self.mood) = (clock, mood); self.look_up(); self }
    /// Take the time and the weather from the war, which goes on by itself.
    pub fn under(&mut self, w: &War) { (self.clock, self.mood, self.seed, self.level) = (w.minute() - self.t / 60., w.weather, w.weather_seed, w.level); self.holes.clone_from(&w.holes) }
    fn look_up(&mut self) { let m = self.clock + self.t / 60.; self.sky = Sky::new(m, self.mood.unwrap_or_else(|| Sky::mood(m, self.seed))); self.night = self.sky.light < 0.35 }
    pub fn say(&mut self, s: &str) { let s = match s.strip_prefix("Strike") { Some(rest) if self.red() => format!("Command{rest}"), Some(rest) if here().chan() => format!("{}{rest}", if here().britain() { "Sector" } else { "Control" }), _ => s.into() }; self.radio.push((self.t, s)); self.sounds.push(Snd::Radio) }
    /// Which side the player is on. A server has people on both and sits with the defenders itself.
    pub fn red(&self) -> bool { self.jets[0].enemy }
    /// Something this player may shoot at.
    pub fn foe(&self, k: Kind) -> bool { k.blue() == self.red() }
    /// A computer pilot or a launcher the player's settings hold back: those of the PLA, and whoever goes for a person.
    fn dull(&self, i: usize, at: Option<usize>) -> bool { !self.human(i) && (self.jets.get(i).is_none_or(|j| j.enemy) || at.is_some_and(|k| self.human(k))) }
    /// Say something to everyone on one side.
    pub(crate) fn hail(&mut self, red: bool, s: &str) { if self.role != Role::Host || self.room { if self.red() == red { self.say(s) } } else { let v: Vec<usize> = self.people().filter(|i| self.jets[*i].enemy == red).collect(); for i in v { self.tell(i, s) } } }
    /// Is a person flying it, as far as this computer has to work out?
    pub fn human(&self, i: usize) -> bool { if self.role == Role::Host { self.jets.get(i).is_some_and(|j| j.guest) } else { i == 0 } }
    pub fn people(&self) -> impl Iterator<Item = usize> + '_ { (0..self.jets.len().min(CREW + 1)).filter(|i| self.human(*i) && !self.jets[*i].dead) }
    /// How far the nearest person is.
    pub(crate) fn closest(&self, p: Vec2) -> f32 { self.people().map(|i| self.jets[i].pos.truncate().distance(p)).fold(f32::MAX, f32::min) }
    /// Say something to one pilot only.
    pub(crate) fn tell(&mut self, i: usize, s: &str) { if self.role != Role::Host { self.say(s) } else if self.human(i) { self.news.push((i, News::Say(s.into()))) } }
    pub fn enemies(&self) -> impl Iterator<Item = usize> + '_ { (1..self.jets.len()).filter(|i| self.jets[*i].enemy != self.red() && !self.jets[*i].dead) }
    /// Everybody else on our side who is in the air.
    pub fn friends(&self) -> impl Iterator<Item = usize> + '_ { (1..self.jets.len()).filter(|i| self.jets[*i].enemy == self.red() && !self.jets[*i].dead) }
    /// Radar: 60 degrees either side of the nose, 40 miles, and it cannot see through hills.
    pub fn on_radar(&self, i: usize) -> bool { let (a, b) = (&self.jets[0], &self.jets[i]); let d = b.pos - a.pos; !b.dead && d.length() < a.air().radar * NM && d.normalize().dot(a.f) > 0.5 && self.land.sees(a.pos, b.pos) }
    pub fn next_lock(&mut self) { self.step_lock(true) }
    /// Go through the radar contacts from near to far, or back again.
    fn contacts(&self) -> Vec<usize> { let mut v: Vec<usize> = self.enemies().filter(|i| self.on_radar(*i)).collect(); let p = self.jets[0].pos; v.sort_by(|a, b| (self.jets[*a].pos - p).length().total_cmp(&(self.jets[*b].pos - p).length())); v }
    pub fn step_lock(&mut self, on: bool) {
        let v = self.contacts();
        self.lock = match self.lock.and_then(|l| v.iter().position(|i| *i == l)) { Some(k) if v.len() > 1 => Some(v[(k + if on { 1 } else { v.len() - 1 }) % v.len()]), _ => v.first().copied() };
    }
    /// Ground targets the sight can mark: ahead, in plain view, within 25 miles. HARM only hears radars.
    pub fn marks(&self) -> Vec<usize> {
        let j = &self.jets[0]; let mut v: Vec<(f32, usize)> = self.targets.iter().enumerate().filter_map(|(i, q)| { let d = q.pos - j.pos; let far = d.length(); (q.hp > 0. && self.foe(q.kind) && (j.air().see > 25000. || !self.sky.hides(j.pos, q.pos)) && far < j.air().see * if j.air().see > 25000. { 1. } else { self.sky.sight.min(1.) } && d.dot(j.f) > far * 0.5 && self.takes(q.kind) && self.land.sees(j.pos, q.pos + Vec3::Z * 8.)).then_some((if self.arm == Arm::Harm && q.track > 1. { far * 0.1 } else { far }, i)) }).collect();      // for the HARM, a radar that looks at you comes before a nearer one that does not
        v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.into_iter().map(|q| q.1).collect()
    }
    /// HARM needs a radar to hear and Harpoon needs a ship; the rest take anything.
    fn takes(&self, k: Kind) -> bool { match self.arm { Arm::Harm => k.reach() > 0., Arm::Harpoon => k.ship(), _ => true } }
    /// The next radar contact in air mode, the next thing on the ground otherwise.
    pub fn next_target(&mut self) { self.step_target(true) }
    pub fn step_target(&mut self, on: bool) {
        // guns without a mode take aircraft first and then what stands on the ground, and start again after the last
        if !self.jets[0].modes() && self.arm == Arm::Gun { let (air, ground) = (self.contacts(), self.marks()); let n = air.len() + ground.len(); if n == 0 { (self.lock, self.mark) = (None, None); return } let at = if self.mode == Mode::Ground { self.mark.and_then(|m| ground.iter().position(|i| *i == m)).map(|k| k + air.len()) } else { self.lock.and_then(|l| air.iter().position(|i| *i == l)) }; let k = at.map_or(0, |k| (k + if on { 1 } else { n - 1 }) % n); if k < air.len() { (self.mode, self.lock) = (Mode::Air, Some(air[k])) } else { (self.mode, self.mark) = (Mode::Ground, Some(ground[k - air.len()])) } return }
        if self.mode != Mode::Ground { return self.step_lock(on) } let v = self.marks(); self.mark = match self.mark.and_then(|m| v.iter().position(|i| *i == m)) { Some(k) => Some(v[(k + if on { 1 } else { v.len() - 1 }) % v.len()]), None => v.first().copied() } }
    /// The two switches beside the master arm: the modes of a newer jet, or the guns and the bombs of an older aircraft.
    pub fn switch(&mut self, m: Mode) { if self.jets[0].modes() { return self.set_mode(m) } let v = self.suits(m); if m == Mode::Ground && v[0] == Arm::Gun && v.len() == 1 { return self.say("Nothing to drop.") } let v: Vec<Arm> = if m == Mode::Ground { v.into_iter().filter(|a| *a != Arm::Gun).collect() } else { v }; let k = v.iter().position(|a| *a == self.arm).map_or(0, |k| (k + 1) % v.len()); self.pick(v[k]) }
    /// A wheel in a crater: slow taxiing only bends something, a take-off run ends there.
    fn rut(&mut self) -> Option<&'static str> { let j = &mut self.jets[0]; let v = j.speed(); if !j.ground || v < 7. || self.holes.is_empty() || !self.holes.iter().any(|h| here().bases[h.base].world(h.x, h.y).distance(j.pos) < crate::war::PIT) { return None } if v > 25. { return Some("Ran into a bomb crater") } j.vel *= 0.3; j.hp -= 10.; self.say("A wheel is in a crater. Go round them."); None }
    /// Pick a weapon; the mode follows it.
    pub fn pick(&mut self, arm: Arm) { self.arm = arm; self.ripple = 0; self.mode = if arm.air() { Mode::Air } else if arm != Arm::Gun { Mode::Ground } else if self.mode == Mode::Nav { Mode::Air } else { self.mode }; if self.mark.is_some_and(|m| !self.takes(self.targets[m].kind)) { self.mark = None } if arm.smart() && self.mark.is_none() { self.next_target() } }
    /// Weapons still on the jet that suit a mode; the cannon always does.
    fn suits(&self, m: Mode) -> Vec<Arm> { let gun = self.jets[0].air().rounds > 0.; let mut v: Vec<Arm> = STORES.iter().filter(|s| s.arm == Arm::Gun && gun || s.arm != Arm::Gun && s.arm != Arm::Tank && self.jets[0].stores[s.arm as usize] > 0 && (m == Mode::Nav || s.arm.air() == (m == Mode::Air))).map(|s| s.arm).collect(); if v.is_empty() { v.push(Arm::Gun) } v }
    /// Air or ground mode with its first weapon; the same button again goes back to plain navigation.
    pub fn set_mode(&mut self, m: Mode) { if self.mode == m { self.mode = Mode::Nav } else { self.mode = m; let v = self.suits(m); self.pick(*v.iter().find(|a| **a != Arm::Gun).unwrap_or(&v[0])) } }
    /// The rows of the weapons display: the gun and whatever this flight set out with or still has.
    pub fn shelf(&self) -> Vec<usize> { (0..STORES.len()).filter(|i| if *i == 0 { self.jets[0].air().rounds > 0. } else { *i != 8 && self.load[*i] + self.jets[0].stores[*i] > 0 }).take(8).collect() }
    pub fn next_weapon(&mut self) { let v = self.suits(self.mode); let k = v.iter().position(|a| *a == self.arm).map_or(0, |k| (k + 1) % v.len()); self.pick(v[k]) }
    /// The selected weapon's option: bombs in a string, or the cannon's rate of fire.
    pub fn next_option(&mut self) { match self.arm { Arm::Mk82 | Arm::Rockeye | Arm::Small | Arm::Heavy => self.salvo = if self.salvo == 4 { 1 } else { self.salvo * 2 }, Arm::Gun => self.slow_gun = !self.slow_gun, Arm::Rocket => self.one_rocket = !self.one_rocket, _ => {} } }
    /// Whether holding the trigger keeps firing.
    pub fn repeats(&self) -> bool { self.arm == Arm::Gun || self.arm == Arm::Rocket && !self.one_rocket }
    /// Why the trigger would do nothing, or None if it is live.
    pub fn safe(&self) -> Option<&'static str> {
        let j = &self.jets[0]; if j.ground || j.gear_at > 0.5 { Some("Weapons are locked while the wheels are down.") } else if !self.master { Some("Master arm is safe. Press F6.") } else if self.mode == Mode::Nav { Some(if j.modes() { "Pick a mode first: Z for air, X for ground." } else { "Pick a weapon first: Z for guns, X for bombs, V for the next." }) }
        else if if self.arm == Arm::Gun { j.rounds <= 0. } else { j.stores[self.arm as usize] == 0 } { Some("None left. V picks another weapon.") } else if self.arm.smart() && self.mark.is_none() { Some(if self.arm == Arm::Harm { "No radar in view. T looks for one." } else if self.arm == Arm::Harpoon { "Harpoon needs a ship. T looks for one." } else { "Nothing marked. T marks a target ahead." }) } else if self.arm.radar() && self.lock.is_none() { Some("That missile needs a radar lock.") } else { None }
    }
    /// Would the selected weapon reach what it is pointed at?
    pub fn ready(&self) -> bool {
        let j = &self.jets[0]; let far = |p: Vec3| (p - j.pos).length(); match self.arm {
            Arm::Gun => self.lock.is_some_and(|l| far(self.jets[l].pos) < 900.), Arm::Aim9 => self.tone >= 0.4,
            Arm::Aim120 | Arm::Phoenix => self.lock.is_some_and(|l| { let d = self.jets[l].pos - j.pos; let r = self.reach(l); d.normalize_or_zero().dot(j.f) > 0.6 && d.length() > r.0 && d.length() < r.1 }),
            Arm::Maverick | Arm::Harm | Arm::Harpoon => self.mark.is_some_and(|m| { let q = self.targets[m].pos; far(q) > if self.arm == Arm::Harpoon { 4000. } else { 1200. } && far(q) < match self.arm { Arm::Harm => 30000., Arm::Harpoon => 46000., _ => 11000. } && !(self.arm == Arm::Maverick && self.sky.hides(j.pos, q)) && (q - j.pos).normalize_or_zero().dot(j.f) > 0.8 }),
            Arm::Gbu12 => self.mark.is_some_and(|m| { let (p, t) = self.impact(); let d = (p - self.targets[m].pos).truncate().length(); t > 5. && d < (2.6 * t * t).min(4500.) }), _ => false }
    }
    /// What Tab looks at: the marked target, the locked jet, or the next place to go.
    pub fn watched(&self) -> Vec3 { match (self.mode, self.lock, self.mark) { (Mode::Ground, _, Some(m)) => self.targets[m].pos, (_, Some(l), _) => self.jets[l].pos, _ if self.lost() => self.jets[0].pos + self.onward().1.extend(0.), _ => self.steer().1 } }
    /// From how near to how far the chosen radar missile can hit this jet: farther from high up, and when it comes towards you.
    pub fn reach(&self, l: usize) -> (f32, f32) { let (j, e) = (&self.jets[0], &self.jets[l]); let n = (e.pos - j.pos).normalize_or_zero(); let k = if self.arm == Arm::Phoenix { 2.6 } else { 1. }; (900. * k, (12000. + 20000. * (0.5 - n.dot(e.f) * 0.5)) * (0.6 + j.pos.z / 14000.) * k * if j.air().semi && self.arm == Arm::Aim120 { 0.75 } else { 1. }) }
    /// Drop everything that is not an air-to-air missile, fuel tanks too, to save weight.
    pub fn jettison(&mut self) { let j = &mut self.jets[0]; if !j.ground && j.stores[3..].iter().any(|n| *n > 0) { j.stores[3..].fill(0); j.bay = j.bay.max(3.); self.rio.stores = 0; j.fuel = j.fuel.min(j.full()); self.ripple = 0; self.sounds.push(Snd::Drop); self.say("Stores jettisoned.") } }
    /// The lever for the bomb doors. What it did, in words.
    pub fn doors(&mut self) -> &'static str { let j = &mut self.jets[0]; if !j.has_bay() { return "No bomb bay on this aircraft." } j.bay = if j.bay > 0. { 0. } else { f32::INFINITY }; if j.bay > 0. { "Bomb doors opening." } else { "Bomb doors closing." } }
    fn steady(&self) -> bool { let j = &self.jets[0]; !j.ground && j.u.z > 0.5 }
    pub fn hold_height(&mut self) { self.hold.height = if self.hold.height.is_none() && self.steady() { Some(self.jets[0].pos.z) } else { None } }
    pub fn hold_heading(&mut self) { self.hold.heading = if self.hold.heading.is_none() && self.steady() { Some(self.jets[0].heading()) } else { None } }
    pub fn hold_speed(&mut self) { self.hold.speed = if self.hold.speed.is_none() && !self.jets[0].ground { Some(self.jets[0].ias()) } else { None } }
    /// Let the autopilot fill in what the pilot leaves alone. Touching the stick switches the matching hold off.
    pub fn assist(&mut self, c: &mut Ctl) {
        if self.jets[0].ground { self.hold = Hold::default() } if c.pitch != 0. { self.hold.height = None } if c.roll != 0. { self.hold.heading = None } let j = &self.jets[0]; let v = j.speed().max(1.);
        // with the probe out behind a tanker, whatever is held follows the basket instead
        if let Some(k) = self.tankers.iter().find(|k| j.probe && (k.basket - j.pos).length() < 900.) { let d = k.basket - j.tip(); let flat = vec3(k.f.y, -k.f.x, 0.);
            if let Some(z) = &mut self.hold.height { *z = j.pos.z + d.z } if let Some(h) = &mut self.hold.heading { *h = k.f.x.atan2(k.f.y).to_degrees() + (d.dot(flat) * 0.25).clamp(-6., 6.) }
            if let Some(s) = &mut self.hold.speed { let near = d.truncate().dot(flat.truncate()).abs() < 2. && d.z.abs() < 2.; *s = (Tanker::SPEED + (d.dot(k.f) * 0.08).clamp(-4., if near || d.dot(k.f) > 40. { 6. } else { 0. })) * (-j.pos.z / 18000.).exp() } }
        if let Some(z) = self.hold.height { let climb = ((z - j.pos.z) / (v * 5.)).clamp(-0.12, 0.12); c.pitch = ((climb - j.vel.z / v) * 3.).clamp(-0.3, 0.4) }
        if let Some(h) = self.hold.heading { let off = (h - j.heading() + 540.).rem_euclid(360.) - 180.; let bank = (off * 0.03).clamp(-0.5, 0.5); c.roll = ((bank + j.r.z) * 1.5).clamp(-0.5, 0.5) }
        if let Some(s) = self.hold.speed { c.power = (c.power + ((s - j.ias()) * 0.05 - (j.ias() - self.last_ias) * 1.5).clamp(-0.5, 0.5) * 0.016).clamp(0., 0.89) } self.last_ias = self.last_ias * 0.9 + j.ias() * 0.1;
    }
    /// Where a bomb let go now would land, and how long it would fall.
    pub fn impact(&self) -> (Vec3, f32) { let mut b = Bomb::new(&self.jets[0], self.arm, None, Vec3::ZERO); let mut t = 0.; while t < 60. && b.pos.z > self.land.height(b.pos.x, b.pos.y) { b.fall(0.04, self.clock); t += 0.04 } (b.pos, t) }
    /// How well a heat seeker on jet `i` hears jet `j`: 0 is silence, above 0.4 it will guide. A hot tailpipe is heard much further off, and the R-73 sees 40 degrees to the side where the others see 30.
    pub fn seeker(&self, i: usize, j: usize) -> f32 {
        let (a, b) = (&self.jets[i], &self.jets[j]); if b.dead { return 0. } let d = b.pos - a.pos; let far = d.length(); let n = d / far; if n.dot(a.f) < if self.dull(i, Some(j)) { 0.93 } else if matches!(a.make(), 2 | 7 | 9) { 0.77 } else { 0.86 } || far < 300. || self.sky.hides(a.pos, b.pos) || !self.land.sees(a.pos, b.pos) { return 0. }
        let reach = (2400. + 4600. * (n.dot(b.f) * 0.5 + 0.5)) * if self.level == 0 && self.dull(i, Some(j)) { 1. } else { 1.4 } * if b.spool > 0.92 { 1.3 } else { 1. }; (1. - far / reach).max(0.) * 0.6 + if far < reach { 0.4 } else { 0. }
    }
    pub fn incoming(&self, i: usize) -> Option<&Missile> { self.missiles.iter().filter(|m| m.target == Some(i) && m.enemy != self.jets[i].enemy).min_by(|a, b| (a.pos - self.jets[i].pos).length().total_cmp(&(b.pos - self.jets[i].pos).length())) }
    pub(crate) fn smoke(&mut self, p: Vec3) { self.puff(p, 1.5, 3., 3., 0.2) }
    fn puff(&mut self, pos: Vec3, r: f32, grow: f32, life: f32, hot: f32) { if self.puffs.len() < 900 { let vel = vec3(self.rng.s(), self.rng.s(), self.rng.s()) * r * 0.3; self.puffs.push(Puff { pos, vel, r, grow, t: 0., life, hot }) } }
    pub(crate) fn boom(&mut self, p: Vec3) { if self.role == Role::Host { return self.flashes.push(p) } for _ in 0..14 { let o = vec3(self.rng.s(), self.rng.s(), self.rng.s()) * 7.; let l = 1.5 + self.rng.f() * 3.; self.puff(p + o, 5., 5., l, 1.) } self.near_sound(p, Snd::Boom) }
    /// What happens far away makes no noise in this cockpit.
    fn near_sound(&mut self, p: Vec3, s: Snd) { if p.distance(self.jets[0].pos) < 9000. { self.sounds.push(s) } }

    /// Fly the nose towards a direction: roll to put it above the canopy, then pull.
    pub(crate) fn chase(&self, i: usize, want: Vec3, hard: f32) -> Ctl {
        let j = &self.jets[i]; let b = j.axes(want.normalize_or_zero()); let off = b.z.clamp(-1., 1.).acos();
        if off > 2.3 { let right = vec3(j.f.y, -j.f.x, 0.).normalize_or_zero(); return self.chase(i, right * if want.dot(right) < 0. { -1. } else { 1. } + j.f * 0.2 + Vec3::Z * 0.1, hard) } // dead astern: pick a side and turn
        if off < 0.07 { return Ctl { pitch: (b.y * 9. / hard.max(0.3)).clamp(-0.4, 0.7), roll: (b.x * 14. - j.r.z * -0.2).clamp(-1., 1.), ..Default::default() } }
        let roll = b.x.atan2(b.y); Ctl { pitch: if roll.abs() < 0.8 { (off * 4.).min(1.) * hard } else { 0.12 }, roll: (roll * 1.8).clamp(-1., 1.), ..Default::default() }
    }
    /// A MiG on patrol turns to fight once it finds you: close by and in plain view, or shooting at it.
    fn wake(&mut self, i: usize) -> bool { if !self.jets[i].awake && !self.jets[0].ground { let (a, b) = (self.jets[i].pos, self.jets[0].pos); self.jets[i].awake = (b - a).length() < if self.jets[0].jam { 40000. } else { 22000. } && self.land.sees(a, b) || self.incoming(i).is_some(); } self.jets[i].awake }
    /// In the war every pilot has a job of their own: fight whoever is near, or fly a strike, or keep the patrol.
    fn own_way(&mut self, i: usize, dt: f32) -> Ctl {
        self.jets[i].look_t -= dt; if self.jets[i].look_t <= 0. { self.jets[i].look_t = 0.7 + self.rng.f() * 0.6; self.jets[i].foe = self.nearest_foe(i) } self.jets[i].fuel = 3300.; let j = &self.jets[i];
        if let Some(foe) = j.foe.filter(|k| !self.jets[*k].dead) { return self.pilot(i, foe) }
        let j = &self.jets[i]; let Some((job, home)) = j.trip else { return self.orbit(i) }; let to = if j.back { home } else { job }; let d = to - j.pos.truncate(); let far = d.length(); let way = d.normalize_or(Vec2::Y);
        let ground = [0., 2500., 6000.].map(|k| { let p = j.pos.truncate() + way * k; self.land.top(p.x, p.y) }).into_iter().fold(0., f32::max); let want = ground + if !j.back && far < 11000. { 700. } else { 2600. };
        let want = if j.raid { 6500. * haste() } else { want }; if far < 4000. && !j.back && j.stores[3] > 0 { self.jets[i].bay = 4. } let j = &self.jets[i]; if far < 1300. { let (p, enemy, armed, call, first) = (j.pos, j.enemy, j.stores[3] > 0, j.call, j.lead.is_none() && i > 0 && self.jets[i - 1].call != j.call); if j.back { let j = &mut self.jets[i]; (j.back, j.hp, j.stores[1], j.stores[2], j.rounds) = (false, 100., 2, 0, j.air().rounds.min(150.)) } else { self.jets[i].back = true; if armed { self.near_sound(p, Snd::Drop); for _ in 0..if self.jets[i].raid { 3 } else { 1 } { self.release(p, enemy) } if first && !call.is_empty() { self.hail(enemy, &format!("{call}: bombs gone, coming home.")) } } } }
        let j = &self.jets[i]; Ctl { power: (0.62 + (205. - j.ias()) * 0.02).clamp(0.3, 0.89), ..self.chase(i, way.extend(((want - j.pos.z) / 2500.).clamp(-0.25, 0.4)), 0.5) }
    }
    /// The closest jet of the other side this one can see. Strike pilots only turn on what is close; the player's jammer is seen from further off.
    /// In the campaign our own guns cover the home airfields, and a jet that has just taken off is not on anyone's scope yet.
    pub fn sheltered(&self, i: usize) -> bool { let p = self.jets[i].pos.truncate(); self.mission == Mission::War && (self.jets[i].aloft < 90. || homes(self.jets[i].enemy).iter().any(|b| b.at.distance(p) < 5000.)) }
    fn nearest_foe(&self, i: usize) -> Option<usize> {
        let a = &self.jets[i]; let reach = if a.raid { return None } else if a.trip.is_none() { 30000. } else if a.stores[3] > 0 { 6000. } else { 14000. }; let kept = a.foe.filter(|k| !self.jets[*k].dead && !self.jets[*k].ground && !(self.human(*k) && self.sheltered(*k)) && self.jets[*k].pos.distance(a.pos) < reach * 1.5);
        (0..self.jets.len()).filter(|k| { let b = &self.jets[*k]; b.enemy != a.enemy && !b.dead && !b.ground && !(self.human(*k) && self.sheltered(*k)) }).map(|k| (k, self.jets[k].pos.distance(a.pos))).filter(|(k, d)| *d < if !self.human(*k) { reach } else if self.jets[*k].jam { 40000. } else { reach.min(22000.) }).min_by(|p, q| p.1.total_cmp(&q.1)).map(|q| q.0).filter(|k| self.land.sees(a.pos, self.jets[*k].pos)).or(kept)
    }
    /// A strike pilot's bombs, on whatever of the other side is nearest. They leave the player's own targets, and those of a call, alone.
    fn release(&mut self, p: Vec3, enemy: bool) {
        let hit = (0..self.targets.len()).filter(|k| { let q = &self.targets[*k]; q.hp > 0. && q.kind.blue() == enemy && !q.kind.ship() && q.kind != Kind::Hulk && !self.orders.iter().any(|o| o.targets.contains(k)) }).map(|k| (k, self.targets[k].pos.truncate().distance(p.truncate()))).filter(|q| q.1 < 3500.).min_by(|a, b| a.1.total_cmp(&b.1));
        let at = if let Some((k, _)) = hit { self.targets[k].hp -= 90.; self.targets[k].pos } else { self.land.ground(p.x, p.y) }; for _ in 0..3 { let o = vec3(self.rng.s(), self.rng.s(), 0.2) * 20.; self.boom(at + o) }
    }
    /// What a new flight of one side flies. Bombs are for those that carry them.
    fn crew_up(&mut self, enemy: bool, bombs: bool) -> usize { let v: &[usize] = if here().nam() { crate::vietnam::crew(enemy, bombs) } else { match (enemy, bombs) { (false, false) => &[0, 0, 1, 4, 4, 6, 6], (false, true) => &[0, 0, 1, 1, 4, 13, 13], (true, false) => &[2, 2, 3, 7, 7], (true, true) => &[2, 3, 3] } }; v[(self.rng.f() * v.len() as f32) as usize % v.len()] }
    /// Send a pair of computer pilots on an errand at front `k`, `part` of the way there. Taking off in the middle of a flight, they are announced to their own side.
    fn send(&mut self, enemy: bool, what: Errand, k: usize, part: f32, aloud: bool) {
        let what = if enemy && here().nam() && !here().props() { Errand::Patrol } else { what };     // the North keeps its MiGs over its own country
        let (name, beach, city) = here().fronts[k]; let (line, city) = (self.lines[k], here().cities[city].at); let kind = self.crew_up(enemy, matches!(what, Errand::Strike | Errand::Hunt));
        let nam = here().nam(); let home = rise(enemy, k) + if enemy || nam || kind == 1 { Vec2::ZERO } else { vec2(if aloud { 0. } else { 30000. }, 0.) }; let home = if kind == 1 && !nam { here().bases[6].at } else { home }; let north = if self.quiet && enemy && matches!(what, Errand::Strike | Errand::Hunt | Errand::Bombers) { let n = (self.rng.f() * here().homes as f32) as usize % here().homes; let b = &here().bases[n]; Some((b.name, b.at)) } else if nam && !enemy && (what == Errand::Strike && self.rng.f() < 0.5 || self.quiet && matches!(what, Errand::Strike | Errand::Hunt)) { let d = here().depots; Some(d[(self.rng.f() * d.len() as f32) as usize % d.len()]) } else { None }; let prey = self.targets.iter().filter(|q| q.hp > 0. && q.kind == if enemy { Kind::Hawk } else { Kind::Launcher }).map(|q| q.pos.truncate()).filter(|p| p.distance(line) < 15000.).min_by(|a, b| a.distance(line).total_cmp(&b.distance(line)));
        let job = match what { Errand::Patrol => None, _ if north.is_some() => north.map(|d| d.1), Errand::Hunt => Some(prey.unwrap_or(line)), Errand::Bombers => Some(line.lerp(city, 0.7)), _ => Some(if enemy { line + (beach - line).normalize_or_zero() * -900. } else { line }) }; let post = here().posts[k][enemy as usize]; let name = north.map_or(if nam && what == Errand::Patrol { if here().chan() { crate::channel::over(k) } else { (if here().pac() { ["Kieta", "Buin", "Choiseul"] } else { ["Vinh", "Thanh Hoa", "Haiphong"] })[k] } } else { name }, |d| d.0);
        let free: Vec<&str> = crate::war::calls(enemy)[4..].iter().copied().filter(|c| !self.jets.iter().any(|j| j.call == *c && !j.dead)).collect(); let call = if free.is_empty() { "" } else { free[(self.rng.f() * free.len() as f32) as usize % free.len()] };
        let (from, part) = if job.is_none() && !aloud { (post, 0.) } else { (home, part) }; for i in 0..2 {
            let p = job.map_or(from, |t| from.lerp(t, part)) + vec2(500., -700.) * i as f32; let z = self.land.top(p.x, p.y).max(1200.) + if job.is_none() { 3600. } else if what == Errand::Escort { 3500. } else { 2600. } + i as f32 * 200.; let d = job.unwrap_or(post) - home;
            let mut j = Jet::new(p.extend(if what == Errand::Bombers { 6500. * haste() } else { z }), d.x.atan2(d.y), 200. * haste(), enemy); (j.kind, j.trip, j.foe, j.look_t, j.call, j.rounds) = (kind, job.map(|t| (t + vec2(400., 0.) * i as f32, home)), None, self.rng.f(), call, AIR[kind].rounds.min(150.)); if job.is_none() { j.post = (post + vec2(400., 0.) * i as f32).extend(5000.) }
            j.stores = match what { Errand::Patrol | Errand::Escort => fighter(kind), Errand::Bombers => { (j.raid, j.hp) = (true, 90.); if here().props() { j.kind = crate::vietnam::raid(false, !here().britain()) } [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] } _ => [0, fighter(kind)[1], 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }; self.jets.push(j) }
        if aloud && !call.is_empty() { let kind = if what == Errand::Bombers { if here().chan() { "bomber" } else if here().pac() { "Betty" } else { "H-6" } } else { self.jets[self.jets.len() - 1].air().name }; self.hail(enemy, &format!("Strike: {call} flight, two {kind}s, {} {name}.", match what { Errand::Patrol => "will patrol over", _ if north.is_some() => "is off to bomb", Errand::Strike => "is off to bomb the front at", Errand::Escort => "covers the strike at", Errand::Hunt => "hunts missile launchers at", Errand::Bombers => "is off to bomb the roads behind" })) }
    }
    /// Put the flights that count in the war in the air, as far on their way as they are, and tell the war which of them are lost.
    pub fn muster(&mut self, w: &mut War) {
        w.dig(std::mem::take(&mut self.dug)); self.holes.clone_from(&w.holes);
        for call in self.up.clone() { let flying = w.sorties.iter().any(|s| s.call == call); if flying && self.jets.iter().any(|j| j.call == call && !j.dead) { continue } if flying { w.lost(call) } self.up.retain(|c| *c != call); for j in self.jets.iter_mut().filter(|j| j.call == call) { j.call = "" } }
        for s in &w.sorties {
            let (t, red) = (&s.task, s.task.red); let Some(call) = crate::war::calls(red).iter().copied().find(|c| *c == s.call && !self.up.contains(c)) else { continue }; let fight = t.duty == Duty::Sweep; if red && here().nam() && !here().props() && !fight { continue }      // the troops of the North do their own work
            let (kind, home, to) = (self.crew_up(red, !fight), rise(red, t.front), t.at()); let left = (s.due as f32 - w.minute()).max(2.) * 60. * 190. * haste(); let way = home - to; let from = to + way.clamp_length_max(left); let d = -way; self.up.push(call);
            for i in 0..2 { let o = vec2(500., -700.) * i as f32; let p = from + o; let z = self.land.top(p.x, p.y).max(1200.) + 2600. + i as f32 * 200.; let mut j = Jet::new(p.extend(z), d.x.atan2(d.y), 200. * haste(), red); (j.kind, j.foe, j.look_t, j.call, j.rounds) = (kind, None, self.rng.f(), call, AIR[kind].rounds.min(150.)); if fight { (j.stores, j.post) = (fighter(kind), (to + o).extend(5000.)) } else { j.trip = Some((to + o, home)); (j.stores[1], j.stores[3]) = (fighter(kind)[1], 2) } self.jets.push(j) }
        }
    }
    /// Everyone else in the air when the flight begins. Fewer PLA fighters left in the war means fewer of them here.
    fn sky(&mut self, w: &War) {
        let live: Vec<usize> = (0..here().fronts.len()).filter(|k| w.fronts[*k].pla > 0. || w.quiet()).collect(); if live.is_empty() { return } let at = |n: usize| live[n % live.len()]; for (n, what) in [Errand::Patrol, Errand::Strike, Errand::Escort, Errand::Strike, Errand::Hunt].into_iter().enumerate() { let part = if what == Errand::Escort { continue } else { self.rng.f() * 0.8 }; self.send(false, what, at(n), part, false); if n == 1 { self.send(false, Errand::Escort, at(n), part, false) } }
        let near = here().group[0] + vec2(-26000., 9000.); self.send(false, Errand::Patrol, at(0), 0., false); let n = self.jets.len(); for (i, j) in self.jets[n - 2..].iter_mut().enumerate() { let p = near + vec2(500., -700.) * i as f32; j.pos = p.extend(4800.); j.post = near.extend(5000.); (j.kind, j.stores) = (cap(), fighter(cap())) }
        for (n, what) in [Errand::Strike, Errand::Patrol, Errand::Hunt, Errand::Bombers].into_iter().enumerate() { if w.fighters < 10. + n as f32 * 12. { break } let part = self.rng.f() * 0.8; self.send(true, what, at(live.len() * 4 - 1 - n), part, false); if n == 0 && w.fighters > 30. { self.send(true, Errand::Escort, at(live.len() * 4 - 1), part, false) } }
        self.haulers(); self.fresh_t = 90.
    }
    /// The war sends new flights all the time, more where one was lost.
    fn replace(&mut self, dt: f32) {
        self.fresh_t -= dt; if self.fresh_t > 0. { return } self.fresh_t = 100. + self.rng.f() * 60.; let live: Vec<usize> = (0..here().fronts.len()).filter(|k| self.lines[*k].distance(here().fronts[*k].1) > 1.).collect(); if live.is_empty() { return } for enemy in [false, true] {
            let up = self.jets.iter().skip(1).filter(|j| j.enemy == enemy && !j.dead && !j.guest && j.big.is_none()).count(); if up > if enemy { 7 } else { 9 } { continue } let (k, dice) = (live[(self.rng.f() * live.len() as f32) as usize % live.len()], self.rng.f()); if self.closest(rise(enemy, k)) < 40000. { continue }
            let what = if dice < 0.3 { Errand::Patrol } else if dice < 0.7 { Errand::Strike } else if dice < 0.85 || !enemy { Errand::Hunt } else { Errand::Bombers }; self.send(enemy, what, k, 0., true); if what == Errand::Bombers || what == Errand::Strike && up < 5 { self.send(enemy, Errand::Escort, k, 0., true) } }
    }
    /// Drones, and MiGs with nothing to chase, fly a wide circle.
    pub(crate) fn orbit(&self, i: usize) -> Ctl { let j = &self.jets[i]; let (mid, high) = if j.drone { (vec3(0., 7000., 0.), 1900.) } else { (j.post, j.post.z) }; let o = vec3(j.pos.x - mid.x, j.pos.y - mid.y, 0.); let n = o.normalize_or_zero(); Ctl { power: (0.6 + (170. - j.speed()) * 0.02).clamp(0.2, 0.89), ..self.chase(i, vec3(-n.y, n.x, 0.) * -1. - n * ((o.length() - 3000.) / 1500. + 0.12) + Vec3::Z * (high - j.pos.z) / 1500., 0.5) } }
    /// A computer pilot, for either side.
    pub fn pilot(&mut self, i: usize, foe: usize) -> Ctl {
        let j = &self.jets[i]; let e = &self.jets[foe]; let to = e.pos - j.pos; let far = to.length(); let skill = if self.dull(i, Some(foe)) { [0.38, 0.6, 0.85][self.level] } else { 0.85 }; let threat = self.incoming(i).map(|m| (m.pos - j.pos, (m.pos - j.pos).length(), m.radar)); let (see, act) = if self.dull(i, None) { [(3000., 1800.), (4500., 2600.), (6500., 3200.)][self.level] } else { (4500., 2600.) };
        let ahead = j.pos + j.vel * 5.; let clear = ahead.z.min(j.pos.z) - self.land.top(ahead.x, ahead.y).max(self.land.top(j.pos.x, j.pos.y));
        let t = far / (if far < 1500. { 1040. } else { 600. }); let aim = to + (e.vel - j.vel) * t + Vec3::Z * if far < 1500. { 4.9 * t * t } else { 0. };
        let brisk = if j.air().old { 0.5 } else { 1. }; let mut c = if clear < 260. { let up = vec3(j.vel.x, j.vel.y, 0.).normalize_or_zero() + Vec3::Z * 0.6; self.chase(i, up, 1.) }
            else if let Some((d, _, radar)) = threat.filter(|t| t.1 < see) { let n = d.normalize(); self.chase(i, (j.vel - n * j.vel.dot(n)).normalize_or_zero() - Vec3::Z * if radar && clear > 900. { 0.35 } else { 0.15 }, 1.) }
            else if j.pos.distance(j.post) > if self.mission == Mission::Duel { 13000. } else { 60000. } && far > 900. { self.chase(i, (j.post - j.pos) * vec3(1., 1., 0.), 0.8) } // stay in the area
            else if j.ias() < 130. * brisk { self.chase(i, vec3(j.vel.x, j.vel.y, 0.).normalize_or_zero() - Vec3::Z * 0.3, 0.4) } else { self.chase(i, aim, skill) };
        let on = aim.normalize().dot(j.f); c.power = if j.ias() < 215. * brisk { 1. } else if far < 1200. { 0.8 } else { 0.89 }; c.gun = far < 850. && on > 0.9996; c.launch = far > 700. && self.seeker(i, foe) > 0.52; c.flare = threat.is_some_and(|t| t.1 < act && !t.2); c.chaff = threat.is_some_and(|t| t.1 < act && t.2); if c.flare { c.power = c.power.min(0.5) }
        c.long = (j.stores[2] > 0 || j.lead.is_some() && j.stores[11] > 0) && (7000. ..if e.jam { 12000. } else { [12000., 15000., 18000.][self.level] }).contains(&far) && to.dot(j.f) > far * 0.97 && !self.missiles.iter().any(|m| m.from == i) && self.land.sees(j.pos, e.pos); c
    }
    pub fn step(&mut self, c: Ctl, dt: f32) { if c.drop { self.ripple = if matches!(self.arm, Arm::Mk82 | Arm::Rockeye) { self.salvo } else { 1 } } if self.master && self.mode == Mode::Nav && !self.jets[0].modes() { let v = self.suits(Mode::Nav); self.pick(if v.contains(&self.arm) { self.arm } else { v[0] }) } self.look_up(); if self.sky.rain > 0. && !self.jets[0].ground && self.jets[0].pos.z < self.sky.base { let o = vec3(self.rng.s(), self.rng.s(), self.rng.s()) * self.sky.rain * 22. * dt.sqrt(); self.gust += o - self.gust * (1.6 * dt).min(1.); let g = self.gust; self.jets[0].vel += g * dt }      let n = (dt * 120.).ceil().clamp(1., 24.); for _ in 0..n as i32 { self.tick(self.hands(c), dt / n) } }
    fn tick(&mut self, c: Ctl, dt: f32) {
        self.t += dt; for d in &mut self.decks { d.sail(self.t) } for k in &mut self.tankers { k.fly(dt, self.t); if self.role == Role::Guest { k.catch_up(self.t, dt) } }
        for i in 0..self.jets.len() {
            self.jets[i].doors(dt); if self.jets[i].big.is_some() && self.role != Role::Guest { self.haul(i, dt); continue } if self.jets[i].dead { continue } let j = &mut self.jets[i]; j.aloft = if j.ground { 0. } else { j.aloft + dt }; j.flak_t -= dt; if j.guest || self.role == Role::Guest && i > 0 { self.glide(i, dt); continue } let was = (self.jets[i].ground, self.jets[i].vel.z);
            let c = if i == 0 && (self.seat.is_some() || self.doom.is_some()) { Ctl { roll: 0.35, pitch: -0.12, ..Default::default() } } else if i == 0 { c } else if self.jets[i].lead.is_some() { let Some(c) = self.wing_way(i, dt) else { continue }; c } else if self.jets[i].raid && self.jets[i].trip.is_none() { let j = &self.jets[i]; let d = j.post - j.pos; Ctl { power: 0.75, ..self.chase(i, vec3(d.x, d.y, 0.).normalize_or_zero() + Vec3::Z * ((j.post.z - j.pos.z) / 4000.).clamp(-0.1, 0.1), 0.5) } } else if self.mission == Mission::War { self.own_way(i, dt) } else if self.jets[i].drone || !self.wake(i) { self.jets[i].fuel = 3300.; self.orbit(i) } else { self.pilot(i, 0) }; let land = self.land;
            if !self.jets[i].ground { let w = wind(self.clock, self.jets[i].pos.z) * dt; self.jets[i].rest += w } if let Some(why) = self.jets[i].step(&c, land, &self.decks, dt).or_else(|| if i == 0 { self.rut() } else { None }) { self.lose(i, why, if self.jets[i].lead.is_some() { i } else if self.mission != Mission::War { 0 } else { self.jets[i].foe.filter(|f| self.human(*f)).unwrap_or(i) }); continue }
            if i == 0 && !was.0 && self.jets[0].ground { self.inbound = true; self.cleared = false; self.grade(was.1) } if i == 0 && was.0 && !self.jets[0].ground && !self.cleared && !std::mem::replace(&mut self.cleared, true) && self.jets[0].hp > 0. { self.say("Tower: you had no clearance for that. Call first next time.") } if i == 0 && self.jets[0].trap > 0 { self.trap() }
            self.weapons(i, &c, dt); self.gunner(i, dt);
            if self.jets[i].hp < 50. && self.rng.f() < dt * 25. { let p = self.jets[i].pos; self.puff(p, 1.5, 3., 3., 0.2) }
        }
        if self.role == Role::Host { self.fly_missiles(dt); self.fly_bullets(dt); self.fall_bombs(dt); self.ground(dt); self.campaign(dt); self.puffs.clear(); self.sounds.clear(); return }
        self.ride(dt); self.ground_crew(dt); if let Some((_, why)) = self.doom.filter(|d| self.t - d.0 > 14. && !self.jets[0].dead) { self.lose(0, why, 0) }
        if self.role == Role::Guest { self.follow(dt); self.fly_bullets(dt) } else { self.fly_missiles(dt); self.fly_bullets(dt); self.fall_bombs(dt); self.ground(dt) } self.refuel(dt); self.navigate(dt); self.paddles(dt); self.campaign(dt);
        for p in &mut self.puffs { p.t += dt; p.pos += p.vel * dt; p.r += p.grow * dt } self.puffs.retain(|p| p.t < p.life);
        if self.lock.is_some_and(|l| !self.on_radar(l)) { self.lock = None } if self.lock.is_none() { self.next_lock() } if self.mark.is_some_and(|m| self.targets[m].hp <= 0.) { self.mark = None; if self.arm.smart() { self.next_target() } }
        let best = self.lock.map_or(0., |l| self.seeker(0, l)); self.tone = if self.jets[0].stores[1] > 0 && self.arm == Arm::Aim9 && self.mode == Mode::Air { best } else { 0. };
        self.alarm(dt); self.crew_talk(); self.early_warning(dt); self.judge();
    }
    /// An aircraft someone else works out: carry it on between two reports, and slide it to where the last one put it.
    fn glide(&mut self, i: usize, dt: f32) {
        let j = &mut self.jets[i]; let k = (dt * 6.).min(1.); let s = j.slip * k; j.slip -= s; j.pos += j.vel * dt + s; j.f = j.f.lerp(j.to[0], k * 1.5); j.u = j.u.lerp(j.to[1], k * 1.5); j.frame();
        if self.role == Role::Guest { let (gun, p, hurt) = (j.gun, j.pos, j.hp < 50.); if gun { self.weapons(i, &Ctl { gun: true, ..Default::default() }, dt) } if hurt && self.rng.f() < dt * 25. { self.puff(p, 1.5, 3., 3., 0.2) } }
    }
    /// A guest only carries on what the server last said about weapons in the air and whatever drives or sails.
    fn follow(&mut self, dt: f32) {
        self.smoke_t -= dt; let smoke = self.smoke_t <= 0.; if smoke { self.smoke_t = 0.03 } let mut trail = vec![]; let land = self.land;
        for m in &mut self.missiles { m.t += dt; m.pos += m.vel * dt; let burn = m.arm.motor().1; if smoke && m.t < burn.min(6.) + 1. { trail.push((m.pos, m.t < burn)) } } for (p, lit) in trail { self.puff(p, 0.8, 0.9, if lit { 6. } else { 3. }, 0.) }
        let clock = self.clock; self.bombs.retain_mut(|b| { b.fall(dt, clock); b.runs() || b.pos.z > land.height(b.pos.x, b.pos.y) }); self.wakes(dt);
        for q in self.targets.iter_mut().filter(|q| q.hp > 0. && q.drive > 0.) { let a = q.heading.to_radians(); let p = q.pos + vec3(a.sin(), a.cos(), 0.) * q.drive * dt; q.pos = if q.kind.ship() { p } else { land.ground(p.x, p.y) } }
    }
    /// Let a missile go, or ask the server to.
    pub(crate) fn fire(&mut self, m: Missile) { if self.role == Role::Guest { self.deeds.push(Deed::Missile { arm: m.arm, target: m.target, mark: m.mark }) } else { self.missiles.push(m) } }
    /// The server does what a guest says they did. Whatever makes no sense is left out.
    pub fn heed(&mut self, i: usize, d: Deed) {
        let sane = |v: [f32; 3], most: f32| v.iter().all(|x| x.is_finite() && x.abs() < most); if !self.human(i) || self.jets[i].dead { return } let j = &self.jets[i]; let aim = |t: Option<usize>| t.filter(|t| self.jets.get(*t).is_some_and(|t| t.enemy != j.enemy && !t.dead)); let spot = |m: Option<usize>| m.filter(|m| *m < self.targets.len());
        match d {
            Deed::Missile { arm, target, mark } if matches!(arm, Arm::Aim9 | Arm::Aim120 | Arm::Phoenix | Arm::Maverick | Arm::Harm | Arm::Harpoon) && self.missiles.iter().filter(|m| m.from == i).count() < 16 => { let m = Missile { pos: j.pos - j.u * 2. + j.f * 4., vel: j.vel + j.f * 20., target: aim(target), mark: spot(mark), arm, t: 0., enemy: j.enemy, radar: arm.radar(), by: j.leads(arm).then_some(i), from: i }; self.missiles.push(m) }
            Deed::Bomb { arm, mark, pos, vel } if arm.bomb() && self.bombs.iter().filter(|b| b.from == i).count() < 80 && sane(pos, 1e6) && sane(vel, 2000.) && Vec3::from(pos).distance(j.pos) < 2000. => { let mark = spot(mark); let at = mark.map_or(Vec3::ZERO, |m| self.targets[m].pos); self.bombs.push(Bomb { pos: pos.into(), vel: vel.into(), arm, mark, spot: at, from: i }) }
            Deed::Decoy { radar, odds } => { let p = j.pos; self.decoy(i, p, radar, odds.clamp(0., dodge::MOST)) }
            Deed::Shot { jet: true, at, by } => if aim(Some(at)).is_some_and(|t| self.jets[t].pos.distance(j.pos) < 4000.) { self.hurt(at, by.clamp(0., 11.), "Shot down", i) },
            Deed::Shot { jet: false, at, by } => if spot(Some(at)).is_some_and(|t| self.targets[t].hp > 0. && self.targets[t].kind.blue() == j.enemy && self.targets[t].pos.distance(j.pos) < 4000.) { let q = &mut self.targets[at]; q.hp -= by.clamp(0., 25.); let (p, dead) = (q.pos, q.hp <= 0.); if dead { self.boom(p); self.scored(i, at) } },
            Deed::Wing(job) => { let fits = match job { crate::wing::Job::Jet(t) => aim(Some(t)).is_some(), crate::wing::Job::Bomb(m) => spot(Some(m)).is_some(), _ => true }; if fits { self.send_wing(i, job) } }
            Deed::Rearm => { let load = j.stores; for j in self.jets.iter_mut().filter(|j| j.boss == i && j.lead.is_some() && !j.dead) { (j.hp, j.rounds) = (100., j.air().rounds); j.stores = load; j.stores[3] = 2 } },
            _ => {}
        }
    }
    fn weapons(&mut self, i: usize, c: &Ctl, dt: f32) {
        let j = &mut self.jets[i]; j.gun_t -= dt; j.shot_t -= dt; j.flare_t -= dt; j.chaff_t -= dt; j.gun = c.gun && j.rounds > 0. && !j.ground; if j.ground { return } let enemy = j.enemy;
        if c.gun && j.rounds > 0. && j.gun_t <= 0. {
            j.gun_t = if i == 0 && self.slow_gun { 0.075 } else { 0.05 }; j.rounds = (j.rounds - 5. * AIR[j.kind].rate).max(0.); let (p, v, r, u, f, kind) = (j.pos, j.vel, j.r, j.u, j.f, j.kind); let (a, b) = (self.rng.s() * 0.0025, self.rng.s() * 0.0025);
            let part = 1. / guns(kind).count() as f32; for q in guns(kind) { let far = if q.y.abs() > 1.5 { MEET } else { 1500. }; let aim = f + r * (a - q.y / far) + u * (b - q.z / far); self.bullets.push(Bullet { pos: p + f * q.x + r * q.y + u * q.z, vel: v + aim.normalize() * 1040., t: 0., enemy, from: i, part }) } if i == 0 { self.sounds.push(Snd::Gun) }
        }
        let arm = if i == 0 && matches!(self.arm, Arm::Phoenix | Arm::Aim120 | Arm::Maverick | Arm::Harm | Arm::Harpoon) { self.arm } else if i != 0 && c.long { if self.jets[i].stores[2] > 0 { Arm::Aim120 } else { Arm::Phoenix } } else { Arm::Aim9 };
        if (c.launch || i != 0 && c.long) && self.jets[i].stores[arm as usize] > 0 && self.jets[i].shot_t <= 0. {
            let (foe, mark) = match arm { Arm::Aim120 | Arm::Phoenix => (if i == 0 { self.lock } else { self.jets[i].foe }, None), Arm::Aim9 => (if i == 0 { self.lock } else { self.jets[i].foe }.filter(|f| self.seeker(i, *f) >= 0.4), None), _ => (None, self.mark) }; if foe.is_none() && mark.is_none() && (i != 0 || arm != Arm::Aim9) { return }
            let j = &mut self.jets[i]; j.stores[arm as usize] -= 1; j.shot_t = if i > 0 { 9. } else { 0.8 }; let by = j.leads(arm).then_some(i); let m = Missile { pos: j.pos - j.u * 2. + j.f * 4., vel: j.vel + j.f * 20., target: foe, mark, arm, t: 0., enemy, radar: arm.radar(), by, from: i }; let p = m.pos; self.fire(m); self.near_sound(p, Snd::Launch);
        }
        if i == 0 && self.jets[0].stores[self.arm as usize] == 0 { self.ripple = 0 }      // a short string must not go on with the next kind of bomb
        let shut = i == 0 && self.ripple > 0 && crate::looks::inside(self.jets[0].kind, self.arm as usize) && { let j = &mut self.jets[0]; j.bay = j.bay.max(2.5); j.bay_at < 1. };      // what hangs inside waits for the doors
        if i == 0 && self.ripple > 0 && !shut && self.arm.bomb() && self.jets[0].stores[self.arm as usize] > 0 && self.jets[0].shot_t <= 0. {
            let mark = self.mark.filter(|_| self.arm.smart()); let spot = mark.map_or(Vec3::ZERO, |m| self.targets[m].pos); if self.arm.smart() && mark.is_none() { return }
            let j = &mut self.jets[0]; self.ripple -= 1; j.stores[self.arm as usize] -= 1; j.shot_t = 0.14; let mut b = Bomb::new(j, self.arm, mark, spot);
            if self.arm == Arm::Rocket { let side = if j.stores[9] % 2 == 0 { 3. } else { -3. }; j.shot_t = 0.07; b.pos += j.r * side; b.vel += (j.r * (self.rng.f() - 0.5) + j.u * (self.rng.f() - 0.5)) * 2.5; for k in 0..3 { self.puffs.push(Puff { pos: b.pos + j.f * k as f32 * 5., vel: j.vel * 0.7, r: 0.4, grow: 2., t: 0., life: 0.9, hot: if k == 0 { 0.6 } else { 0. } }) } self.sounds.push(Snd::Launch) } else { self.sounds.push(Snd::Drop) }
            if self.role == Role::Guest { self.deeds.push(Deed::Bomb { arm: b.arm, mark: b.mark, pos: b.pos.into(), vel: b.vel.into() }) } else { self.bombs.push(b) }
        }
        let j = &mut self.jets[i];
        if c.flare && j.flares > 0 && j.flare_t <= 0. {
            j.flares -= 1; j.flare_t = 0.45; let (p, v) = (j.pos - j.u * 2., j.vel); self.puffs.push(Puff { pos: p, vel: v * 0.55 - Vec3::Z * 25., r: 1.2, grow: 0., t: 0., life: 3., hot: 2. });
            let odds = dodge::flare(&self.jets[i], self.incoming(i)) * if self.human(i) { 1. } else { 0.6 }; self.decoy(i, p, false, odds);
        }
        let j = &mut self.jets[i];
        if c.chaff && j.chaff > 0 && j.chaff_t <= 0. { j.chaff -= 1; j.chaff_t = 0.45; let (p, v) = (j.pos - j.u * 2., j.vel); for _ in 0..3 { let o = vec3(self.rng.s(), self.rng.s(), self.rng.s()) * 3.; self.puffs.push(Puff { pos: p + o, vel: v * 0.2, r: 1., grow: 2.5, t: 0., life: 3., hot: 0. }) } if i == 0 { self.sounds.push(Snd::Drop) }
            let odds = if self.dull(i, None) { 0.04 } else { dodge::chaff(&self.jets[i], self.incoming(i)) }; self.decoy(i, p, true, odds) }
    }
    /// A flare or a bundle of chaff has gone out: missiles of that kind close by may take it.
    fn decoy(&mut self, i: usize, p: Vec3, radar: bool, odds: f32) { if self.role == Role::Guest { return self.deeds.push(Deed::Decoy { radar, odds }) } for k in 0..self.missiles.len() { let m = &self.missiles[k]; if m.target == Some(i) && m.radar == radar && (m.pos - p).length() < 3500. && self.rng.f() < odds { self.missiles[k].target = None } } }
    fn fly_missiles(&mut self, dt: f32) {
        self.smoke_t -= dt; let smoke = self.smoke_t <= 0.; if smoke { self.smoke_t = 0.03 } let mut hits = vec![]; let mut trail = vec![];
        let soft: Vec<bool> = self.missiles.iter().map(|m| self.dull(m.from, m.target)).collect(); let lock = self.lock; let mut struck = vec![];
        for k in 0..self.missiles.len() { let m = &self.missiles[k]; let lost = m.by.zip(m.target).is_some_and(|(a, b)| { let (a, b) = (&self.jets[a], &self.jets[b]); a.dead || (b.pos - a.pos).normalize_or_zero().dot(a.f) < 0.45 || !self.land.sees(a.pos, b.pos) }); if lost || soft[k] && m.radar && m.target.is_some_and(|t| self.jets[t].jam) && self.rng.f() < dt * 0.03 || m.target.is_some_and(|t| { let odds = dodge::notch(&self.jets[t], m); odds > 0. && self.rng.f() < dt * odds }) { self.missiles[k].target = None } }
        for (m, soft) in self.missiles.iter_mut().zip(soft) {
            m.t += dt; let v = m.vel.length().max(1.); let dir = m.vel.normalize_or(Vec3::Z); let (push, burn, life, drag, most) = m.arm.motor(); let rho = (-m.pos.z / 9000.).exp();
            let mut a = dir * if m.t < burn { push } else { 0. } - dir * v * v * drag * rho * if m.radar && m.arm == Arm::Aim9 { 0.5 } else { 1. }; let steer = |d: Vec3, w: Vec3, most: f32| { let turn = w.cross(dir) * 4. * v + Vec3::Z * G; let pull = (turn - dir * turn.dot(dir)).clamp_length_max(most * G * (v / 600.).min(1.) * if d.length() < 1. { 0. } else { 1. }); pull - dir * pull.length_squared() * 0.3 / (most * G) };      // turning costs speed, so a late break leaves it short
            if let Some(k) = m.target {
                let j = &self.jets[k]; let d = j.pos - m.pos; let r = d.length().max(1.); let n = d / r; if j.dead || !(m.radar && m.t < 1.5) && n.dot(dir) < if soft { 0.45 } else { 0. } || (m.radar && r < 15000. && !self.land.sees(m.pos, j.pos)) { m.target = None }
                else { if soft || m.by.is_some() || !m.radar || r < 15000. || if m.from == 0 { lock } else { self.jets[m.from].foe } == Some(k) { a += steer(d, d.cross(j.vel - m.vel) / (r * r), if soft { if m.radar { 22. } else { 28. } } else { most }) } if near(m.pos, m.vel * dt, j.pos, j.vel * dt) < 9. { hits.push((k, m.pos, m.from)); m.t = f32::INFINITY } }
            }
            if let Some(k) = m.mark {
                let q = &self.targets[k]; let d = q.pos + Vec3::Z * if q.kind.ship() { 6. } else { 2. } - m.pos; let r = d.length().max(1.); if q.hp <= 0. || d.dot(dir) < 0. { m.mark = None } else { let flat = vec3(d.x, d.y, 0.); if m.arm == Arm::Harpoon && flat.length() > 3000. { let want = flat.normalize() + Vec3::Z * ((35. - m.pos.z) / 900.).clamp(-0.5, 0.3); a += ((want.normalize() - dir) * v * 1.5).clamp_length_max(most * G) + Vec3::Z * G } else { a += steer(d, d.cross(-m.vel) / (r * r), most) } if near(m.pos, m.vel * dt, m.pos + d, Vec3::ZERO) < if q.kind.ship() { 18. } else { 8. } { struck.push((k, m.pos, if m.arm == Arm::Harpoon { 230. } else { 115. }, m.from)); m.t = f32::INFINITY } }
            }
            m.vel += a * dt; m.pos += m.vel * dt; if smoke && m.t < burn.min(6.) + 1. { trail.push((m.pos, m.t < burn)) } if m.t > life || m.pos.z < self.land.height(m.pos.x, m.pos.y) { m.t = f32::INFINITY }
        }
        self.missiles.retain(|m| m.t.is_finite()); for (p, lit) in trail { self.puff(p, 0.8, 0.9, if lit { 6. } else { 3. }, 0.) }
        for (k, p, by, from) in struck { self.boom(p); self.boom(p); self.strike(k, by, from) }
        for (k, p, by) in hits { self.boom(p); let d = 65. + self.rng.f() * 60.; self.hurt(k, d, "Hit by a missile", by) }
    }
    fn fly_bullets(&mut self, dt: f32) {
        let mut hits = vec![]; let mut dust = vec![]; let guest = self.role == Role::Guest;
        for b in &mut self.bullets {
            b.t += dt; let s = b.vel * dt; for (k, j) in self.jets.iter().enumerate() { if (!guest || b.from == 0) && j.enemy != b.enemy && !j.dead && near(b.pos, s, j.pos, j.vel * dt) < 6. { hits.push((k, b.pos, b.from, b.part)); b.t = 9. } }
            if b.from == 0 { for (n, q) in self.targets.iter_mut().enumerate().filter(|(_, q)| q.hp > 0. && q.kind.blue() == b.enemy) { if near(b.pos, s, q.pos + Vec3::Z * 2., Vec3::ZERO) < if q.kind.ship() { 45. } else { 11. } { let by = b.part * self.jets[0].air().punch * if q.kind.ship() { 3. } else { 25. }; if guest { self.deeds.push(Deed::Shot { jet: false, at: n, by }) } else { q.hp -= by } b.t = 9.; dust.push((b.pos, (q.hp <= 0.).then_some(n))) } } }
            b.pos += s + wind(self.clock, b.pos.z) * dt; b.vel.z -= G * dt; if b.t < 5. && b.pos.z < self.land.height(b.pos.x, b.pos.y) { b.t = 9.; dust.push((b.pos, None)) }
        }
        self.bullets.retain(|b| b.t < 2.6); for (k, p, by, part) in hits { self.puff(p, part.sqrt(), 3., 0.4, 1.); let d = 11. * part * self.jets.get(by).map_or(1., |j| j.air().punch); self.hurt(k, d, "Shot down", by) }
        for (p, big) in dust { if let Some(n) = big { self.boom(p); self.scored(0, n) } else { self.puff(p, 1.5, 4., 1.2, 0.) } }
    }
    /// Vehicles drive, ships sail and launchers hunt. A launcher needs some seconds of clear view, and cannot see a jet hugging the ground.
    fn ground(&mut self, dt: f32) {
        let land = self.land; let nam = here().nam(); let mut bursts = vec![]; let mut shots = vec![]; let war = self.mission == Mission::War; let mut through = false; let slow = if war { [14., 10., 7.] } else { [9., 6., 4.5] }[self.level];
        let mut seen: Vec<(usize, Vec3, f32, f32, f32, bool)> = self.people().filter(|i| !self.jets[*i].ground && !self.sheltered(*i)).map(|i| { let j = &self.jets[i]; (i, j.pos, j.pos.z - land.height(j.pos.x, j.pos.y), if j.jam { slow * 1.7 } else { slow }, j.flak_t, j.enemy) }).collect();       // whoever a launcher may look at
        // a crew that sees a HARM coming switches its radar off, which does not save it but does save you
        let hunted: Vec<usize> = self.missiles.iter().filter(|m| m.arm == Arm::Harm).filter_map(|m| m.mark).collect();
        for (k, q) in self.targets.iter_mut().enumerate().filter(|(_, q)| q.hp > 0.) {
            if let Some((_, to)) = q.path { let d = to - q.pos.truncate(); if d.length() < 60. || q.kind.ship() && !land.sea(q.pos.x + d.normalize().x * 1200., q.pos.y + d.normalize().y * 1200.) { q.path = q.path.map(|(a, b)| (b, a)) } q.heading = d.x.atan2(d.y).to_degrees() }
            else if self.mission == Mission::War && matches!(q.kind, Kind::Tank | Kind::Friend) && q.drive == 3. { q.heading += dt * 1.6 }     // tanks in the line circle slowly to stay hard to hit
            if q.drive > 0. { if q.kind.ship() { let a = q.heading.to_radians(); let to = q.next(dt); let room = if q.kind == Kind::Junk { 120. } else { 900. }; if land.sea(to.x + a.sin() * room, to.y + a.cos() * room) { q.pos = to.extend(q.pos.z) } else { q.drive = 0.; through |= q.must && self.mission == Mission::Convoy } } else if self.mission == Mission::War || nam { through |= q.must && self.mission == Mission::Convoy && q.pos.truncate().distance(if here().chan() { crate::channel::CAMP } else { crate::vietnam::CAMP }) < 400.; let to = q.next(dt); q.pos = land.ground(to.x, to.y) } else { q.pos.x += q.drive * dt; q.pos = land.ground(q.pos.x, road(q.pos.x)); q.heading = 83.; through |= q.must && q.pos.x > 2300. } }
            // guns: they follow whoever flies straight and lose whoever turns
            if q.kind.gun() { q.cool -= dt; if let Some((who, far)) = seen.iter().filter(|s| s.5 == q.kind.blue() && s.2 > 40. && s.2 < 4500.).map(|s| (s, s.1.distance(q.pos))).filter(|s| s.1 < 5200.).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|(s, _)| land.sees(q.pos + Vec3::Z * 6., s.1)).map(|(s, d)| (s.0, d)) { q.track = (q.track + if self.jets[who].r.z.abs() < 0.35 { dt } else { -dt * 1.5 }).clamp(0., 3.); if q.cool <= 0. { q.cool = 0.4 + self.rng.f() * 0.3; bursts.push((who, far, q.track)) } } else { q.track = 0. } continue }
            let reach = q.kind.reach(); if reach > 0. && hunted.contains(&k) { q.track = 0.; q.cool = q.cool.max(15.) } else if reach > 0. { let near = seen.iter_mut().filter(|s| s.5 == q.kind.blue() && s.1.distance(q.pos) < reach * 1.2 && s.2 > if nam && q.kind == Kind::Launcher { 450. } else { 45. } && land.sees(q.pos + Vec3::Z * 6., s.1)).min_by(|a, b| a.1.distance_squared(q.pos).total_cmp(&b.1.distance_squared(q.pos))); let sees = near.is_some(); let slow = near.as_ref().map_or(slow, |s| s.3); q.cool -= dt; if let Some(s) = &near { if q.eye != s.0 { (q.eye, q.track) = (s.0, 0.) } } q.track = (q.track + if sees { dt } else { -dt * 2. }).clamp(0., slow + 1.);
                if let Some(s) = near.filter(|s| q.track > slow && q.cool <= 0. && q.left > 0 && s.1.distance(q.pos) < reach && !(war && s.4 > 0.)) { q.cool = if war { [40., 30., 20.][self.level] } else { 12. }; s.4 = [25., 18., 12.][self.level]; self.jets[s.0].flak_t = s.4; q.left -= 1; shots.push((q.pos + Vec3::Z * 8., if q.kind.ship() || nam && q.kind == Kind::Launcher { Arm::Aim120 } else { Arm::Aim9 }, s.0, s.1, !q.kind.blue())) } }
        }
        for (s, arm, who, p, enemy) in shots { let v = ((p - s).normalize() + Vec3::Z * 0.3).normalize() * 60.; self.missiles.push(Missile { pos: s, vel: v, target: Some(who), mark: None, arm, t: 0., enemy, radar: true, by: None, from: usize::MAX }); self.sounds.push(Snd::Launch); self.tell(who, "Missile launch from the ground!") }
        for (who, far, aim) in bursts { let j = &self.jets[who]; let wide = 130. - aim * 30.; let p = j.pos + j.vel * (0.1 + self.rng.f() * 0.25) + vec3(self.rng.s(), self.rng.s(), self.rng.s()) * wide; if who == 0 { self.puff(p, 2.5, 3., 3.5, 0.12); if self.rng.f() < 0.25 { self.near_sound(p, Snd::Boom) } } if self.rng.f() < if here().chan() { 0.02 } else { 0.014 } * (0.25 + aim / 3.) * (1. - far / 6000.) { let by = 9. + self.rng.f() * 12.; self.hurt(who, by, "Hit by flak", usize::MAX) } }
        if through && self.mission == Mission::Convoy { self.over.get_or_insert((false, if here().pac() { "The barges landed their troops." } else { "The column reached the town." }.into())); }
    }
    /// Contact with a tanker's basket, and the fuel that follows. The hose gives a few metres before it lets go.
    fn refuel(&mut self, dt: f32) {
        let j = &self.jets[0]; let (tip, vel, at) = (j.tip(), j.vel, j.pos); let out = j.probe_at >= 1. && !j.dead; let mut said = None; let catch = [3.2, 2.2, 1.5][self.level]; let mut hit = false;
        for k in &mut self.tankers {
            let gap = (k.basket - tip).length(); let closing = (vel - k.vel()).length(); hit |= (k.pos - at).length() < 15.;
            if k.linked { if !out || gap > 9. { k.linked = false; said = Some(if self.jets[0].fuel > self.jets[0].full() - 20. { "full tanks, disconnect. Good day." } else { "disconnect." }.to_string()) } } else if out && gap < catch && closing < 6. { k.linked = true; said = Some("contact, fuel is flowing.".into()) }
            if k.linked { k.basket = tip; let j = &mut self.jets[0]; let full = j.full(); if j.fuel < full { j.fuel += 45. * dt; if j.fuel >= full { j.fuel = full; said = Some("tanks are full. Ease back and bring the probe in.".into()) } } } if let Some(s) = said.take() { let s = format!("{}: {s}", k.name); self.radio.push((self.t, s)); self.sounds.push(Snd::Radio) }
        }
        if hit { self.lose(0, "Flew into the tanker", 0) }
    }
    /// The landing signal officer talks a jet down to the deck.
    fn paddles(&mut self, dt: f32) {
        self.talk_t -= dt; let j = &self.jets[0]; if self.talk_t > 0. || j.ground || j.gear_at < 0.95 { return } let Some(pad) = self.pad().filter(|p| p.deck.is_some()) else { return }; let (out, side, up) = pad.off(j.pos); if !(80. ..2600.).contains(&out) || side.abs() > 12. { return }
        self.talk_t = 2.6; let s = if out < 500. && (up < -1.2 || side.abs() > 3.5) { "wave off, wave off!" } else if !j.hook { "hook! Your hook is up." } else if up < -0.6 { "you are low. Power." } else if up > 0.8 { "you are high." } else if side > 1.2 { "come left." } else if side < -1.2 { "right for line-up." } else if j.ias() < 66. { "you are slow." } else { "on the ball, looking good." }; self.say(&format!("Paddles: {s}"))
    }
    /// The nearest place to land, or of the kind the steering points to.
    pub fn pad(&self) -> Option<Pad> {
        let p = self.jets[0].pos; let mut v: Vec<Pad> = vec![]; let naval = self.afloat(); if self.way != 2 || !naval { let b = homes(self.red()).iter().min_by(|a, b| a.at.distance_squared(p.truncate()).total_cmp(&b.at.distance_squared(p.truncate())))?; let s = if b.local(p).y > 0. { 1. } else { -1. }; v.push(Pad { pos: b.world(0., s * (RUNWAY.1 - 250.)), heading: b.heading + if s > 0. { 180. } else { 0. }, slope: 3., deck: None }) }
        if self.way != 1 && naval { v.extend(self.decks.iter().enumerate().filter(|(_, d)| d.red == self.red()).map(|(k, d)| Pad { pos: d.touchdown(), heading: d.landing(), slope: 3.5, deck: Some(k) })) } v.into_iter().min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
    }
    /// What the threat scope shows: bearing off the nose in radians, a short name, and 0 looking, 1 tracking, 2 shooting.
    pub fn threats(&self) -> Vec<(f32, &'static str, u8, f32)> {
        let j = &self.jets[0]; let way = |p: Vec3| { let d = p - j.pos; (d.x.atan2(d.y).to_degrees() - j.heading()).to_radians() }; let shot = self.missiles.iter().any(|m| m.enemy != j.enemy && m.radar && m.target == Some(0));
        let mut v: Vec<_> = self.targets.iter().filter(|q| q.kind.reach() > 0. && q.hp > 0. && self.foe(q.kind) && (q.pos - j.pos).length() < q.kind.reach() * 1.8 && self.land.sees(q.pos + Vec3::Z * 6., j.pos)).map(|q| (way(q.pos), if q.kind.ship() { "S" } else if q.kind == Kind::Hawk { "H" } else { "7" }, if shot && q.cool > 0. { 2 } else { (q.track > 1.) as u8 }, q.pos.distance(j.pos))).collect();
        for i in self.enemies().filter(|i| !self.jets[*i].drone) { let m = &self.jets[i]; if !m.raid && (m.pos - j.pos).length() < 40000. && self.land.sees(m.pos, j.pos) { let on = match (self.mission, self.role) { (Mission::War, Role::Guest) => m.pos.distance(j.pos) < 22000., (Mission::War, _) => m.foe == Some(0), _ => m.awake } && (j.pos - m.pos).normalize().dot(m.f) > 0.8; v.push((way(m.pos), m.air().short, if self.missiles.iter().any(|q| q.radar && (q.from == i || q.by == Some(i)) && q.target == Some(0)) { 2 } else { on as u8 }, m.pos.distance(j.pos))) } }
        for m in self.missiles.iter().filter(|m| m.enemy != j.enemy && m.radar && m.target == Some(0)) { v.push((way(m.pos), "M", 2, m.pos.distance(j.pos))) }
        v
    }
    /// Done and total for the mission's own targets.
    pub fn goal(&self) -> (usize, usize) { if self.mission == Mission::War { return self.orders.first().map_or((0, 0), |o| self.tally(o)) } let air = matches!(self.mission, Mission::Duel | Mission::Intercept); let them = || self.jets.iter().skip(1).filter(|j| j.enemy != self.red()); let must = self.targets.iter().filter(|q| q.must).count(); (self.targets.iter().filter(|q| q.must && q.hp <= 0.).count() + if air { them().filter(|j| j.dead).count() } else { 0 } + (self.mission == Mission::Tanker && self.jets[0].fuel > self.jets[0].full() - 60.) as usize, must + if air { them().count() } else { 0 } + (self.mission == Mission::Tanker) as usize) }
    /// Where the steering cue points: the nearest job left, base, carrier or tanker.
    pub fn steer(&self) -> (&'static str, Vec3) { let p = self.steer_to(self.way); (p.0, self.told(p.0, p.1)) }
    /// The points of this flight in the order you would fly them: the job, a call for help, the tanker if you are steering to it, and home.
    pub fn route(&self) -> Vec<(&'static str, Vec3)> { let home = if self.way == 1 || self.way != 2 && self.jets[0].pos.distance(self.steer_to(2).1) >= self.jets[0].pos.distance(self.steer_to(1).1) { 1 } else { 2 }; let at = |w| { let p = self.steer_to(w); (p.0, self.told(p.0, p.1)) }; let mut v: Vec<_> = [0, 4].into_iter().map(at).filter(|p| matches!(p.0, "TGT" | "CALL")).collect(); if self.way == 3 { v.push(at(3)) } v.push(at(home)); v }
    /// The player can land on a ship, and has one.
    pub(crate) fn afloat(&self) -> bool { self.jets[0].naval() && self.decks.iter().any(|d| d.red == self.red()) }
    /// A short cue, where it is, and the name of the place.
    pub fn steer_to(&self, way: usize) -> (&'static str, Vec3, &'static str) {
        let naval = self.afloat(); let way = if way == 2 && !naval || way == 3 && (!self.jets[0].air().probe || self.tankers.is_empty()) { 1 } else { way };
        let me = self.jets[0].pos; let close = |v: Vec<Vec3>| v.into_iter().min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)));
        let of = |o: &Order| close(o.targets.clone().filter(|k| self.targets[*k].must && self.targets[*k].hp > 0.).map(|k| self.targets[k].pos).chain(self.need(o).filter(|i| !self.jets[*i].dead).map(|i| self.jets[i].pos)).collect());
        let ship = || { let d = self.decks.iter().filter(|d| d.red == self.red()).min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me))).unwrap(); ("BOAT", d.pos, d.name) };
        if self.mission == Mission::War { if let Some(p) = match way { 0 => self.orders.first().and_then(of), 4 => self.orders.iter().skip(1).find_map(of), _ => None } { return (if way == 0 { "TGT" } else { "CALL" }, p, "") } if way == 0 && naval && !self.roams() { return ship() } }
        let job = || close(self.targets.iter().filter(|q| q.hp > 0. && self.foe(q.kind) && (q.must || self.roams() && q.kind != Kind::Hulk || matches!(self.mission, Mission::Demo | Mission::Free))).map(|q| q.pos).collect()).or_else(|| close(self.enemies().map(|i| self.jets[i].pos).collect()));
        match way { 0 => if let Some(p) = job() { return ("TGT", p, "") }, 2 => return ship(), 3 => { let k = self.tankers.iter().min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me))).unwrap(); return ("TANK", k.basket, k.name) } _ => {} }
        let b = homes(self.red()).iter().min_by(|a, b| a.at.distance(me.truncate()).total_cmp(&b.at.distance(me.truncate()))).unwrap(); ("BASE", b.world(0., 0.), b.name)
    }
    pub fn next_way(&mut self) { self.way = (self.way + 1) % 5; if !self.afloat() && self.way == 2 { self.way = 3 } if (!self.jets[0].air().probe || self.tankers.is_empty()) && self.way == 3 { self.way = 4 } if self.way == 4 && self.steer().0 != "CALL" { self.way = 0 } if self.way == 0 && self.steer().0 == "BASE" { self.way = 1 } }
    /// Something is going on that should not be hurried past.
    pub fn busy(&self) -> bool { let j = &self.jets[0]; j.ground || j.gear || j.probe || j.pos.z - self.land.height(j.pos.x, j.pos.y) < 250. || !self.missiles.is_empty() || self.bombs.iter().any(|b| b.from == 0) || self.threats().iter().any(|t| t.2 > 0) || self.way == 0 && self.steer_to(0).1.distance(j.pos) < 22000. || self.enemies().any(|i| !self.jets[i].drone && self.jets[i].pos.distance(j.pos) < 25000.) }
    /// Name the caller that suits the mission.
    fn scored(&mut self, from: usize, at: usize) { if self.role == Role::Host && self.human(from) { self.news.push((from, News::Ground(at))) } self.tell(from, if self.mission == Mission::Demo { "Range: target destroyed." } else { "Control: good hit, target destroyed." }) }
    fn strike(&mut self, k: usize, by: f32, from: usize) { let q = &mut self.targets[k]; if q.hp > 0. { q.hp -= by; let p = q.pos; if q.hp <= 0. { self.boom(p); self.scored(from, k) } else { self.tell(from, "Control: hit, but it is still there.") } } }
    pub fn score(&self) -> u32 { let ground: u32 = self.targets.iter().filter(|q| q.hp <= 0. && !q.gone && self.foe(q.kind)).map(|q| match q.kind { Kind::Destroyer | Kind::Escort => 200, Kind::Landing | Kind::Amphib => 150, Kind::Launcher | Kind::Hawk => 80, Kind::Hulk => 20, _ => 50 }).sum(); let air: u32 = self.jets.iter().skip(1).filter(|j| j.enemy != self.red() && j.dead && !j.gone).map(|j| if j.drone { 30 } else { 150 }).sum(); ((ground + air + self.landing.map_or(0, |l| l.1)).saturating_sub(self.blue[self.red() as usize] * 100) as f32 * [0.7, 1., 1.4][self.level]) as u32 }
    /// The line of bubbles a torpedo leaves.
    fn wakes(&mut self, dt: f32) { if !self.bombs.iter().any(|b| b.runs()) || self.rng.f() > dt * 5. { return } let v: Vec<Vec3> = self.bombs.iter().filter(|b| b.runs()).map(|b| b.pos).collect(); for p in v { self.puff(p + Vec3::Z * 0.4, 1.3, 0.25, 14., 0.) } }
    /// The gunner in the back seat fires at whoever comes close behind, above the tail.
    fn gunner(&mut self, i: usize, dt: f32) {
        let j = &self.jets[i]; if crate::rio::mate(j.kind) != Some("Gunner") || j.ground || j.dead || self.rng.f() > dt * 9. { return } let (p, up, f, v, enemy) = (j.pos, j.u, j.f, j.vel, j.enemy);
        let Some(e) = self.jets.iter().filter(|e| e.enemy != enemy && !e.dead && !e.ground).filter(|e| { let d = e.pos - p; let far = d.length(); far < 500. && d.dot(f) < far * -0.3 && d.dot(up) > far * -0.3 }).min_by(|a, b| a.pos.distance_squared(p).total_cmp(&b.pos.distance_squared(p))) else { return };
        let d = e.pos - p; let dir = d + (e.vel - v) * (d.length() / 820.); let off = vec3(self.rng.s(), self.rng.s(), self.rng.s()) * 0.022; self.bullets.push(Bullet { pos: p - f * 3. + up * 1.5, vel: v + (dir.normalize_or(-f) + off).normalize() * 820., t: 0., enemy, from: i, part: 1. }); if i == 0 { self.sounds.push(Snd::Gun) }
    }
    /// Why a torpedo dropped now would break up, if it would.
    pub fn too_wild(&self) -> Option<&'static str> { let j = &self.jets[0]; if self.arm != Arm::Torpedo || self.mode != Mode::Ground || j.ground || j.stores[14] == 0 { None } else if j.pos.z > if j.air().red { 90. } else { 75. } { Some(if j.air().red { "Torpedo: go below 300 feet." } else { "Torpedo: go below 250 feet." }) } else if j.speed() > j.fish_speed() { Some(if j.air().red { "Torpedo: slow below 175 knots." } else { "Torpedo: slow below 155 knots." }) } else { Some("Torpedo: wings level, aim ahead of the bow, drop at half a mile.") } }
    fn fall_bombs(&mut self, dt: f32) {
        let mut down = vec![]; let land = self.land; let jets = &self.jets; let targets = &self.targets; let sky = self.sky;
        let (mut broke, mut spent) = (vec![], vec![]); let wind = self.clock;
        self.bombs.retain_mut(|b| {
            if b.runs() {       // straight on, as it was pointed: it needs 250 metres to arm and has fuel for two miles and a half
                b.fall(dt, wind); let run = b.pos.distance(b.spot); let hit = run > 250. && targets.iter().any(|q| { let a = q.heading.to_radians(); let (d, way) = ((b.pos - q.pos).truncate(), vec2(a.sin(), a.cos())); q.hp > 0. && q.kind.ship() && d.dot(way).abs() < 62. && d.perp_dot(way).abs() < 11. });
                if hit { down.push((b.pos, b.arm, b.from)); return false } if run > 4500. || !land.sea(b.pos.x, b.pos.y) { spent.push(b.from); return false } return true
            }
            if let Some(q) = b.mark.map(|m| &targets[m]) { let (eye, up) = (jets[b.from].pos, !jets[b.from].dead);          // steer the fall onto the spot; the laser bomb follows its target while you can see it
                let lit = up && (q.pos - eye).length() < 28000. && !sky.hides(eye, q.pos) && land.sees(eye, q.pos + Vec3::Z * 8.); if lit { b.spot = q.pos }
                let h = b.pos.z - b.spot.z; let t = (b.vel.z + (b.vel.z * b.vel.z + 2. * G * h.max(0.)).sqrt()) / G; if lit && t > 0.25 { let lead = if q.drive > 0. { let a = q.heading.to_radians(); vec3(a.sin(), a.cos(), 0.) * q.drive * t } else { Vec3::ZERO }; let e = b.spot + lead - b.pos - b.vel * t; b.vel += (vec3(e.x, e.y, 0.) * 3. / (t * t)).clamp_length_max(13.) * dt }
            }
            b.fall(dt, self.clock); let hit = b.pos.z <= land.height(b.pos.x, b.pos.y); if hit && b.arm == Arm::Torpedo && land.sea(b.pos.x, b.pos.y) {
                let flat = vec3(b.vel.x, b.vel.y, 0.); if b.vel.z < -40. || flat.length() > jets[b.from].fish_speed() { broke.push((b.pos, b.from)); return false } b.pos.z = 0.; b.spot = b.pos; b.vel = flat.normalize_or(Vec3::Y) * if jets[b.from].air().red { 21. } else { 17. }; return true }
            if hit { down.push((b.pos, b.arm, b.from)) } !hit });
        for (p, from) in broke { self.puff(p, 3., 4., 2., 0.); self.tell(from, "The torpedo broke up when it hit the water. Lower and slower.") } for from in spent { self.tell(from, "The torpedo ran past and sank.") } self.wakes(dt);
        for (p, arm, from) in down {
            if self.role != Role::Guest && !matches!(arm, Arm::Rocket | Arm::Rockeye | Arm::Torpedo) { let k = Base::near(p); let q = k.local(p); if q.x.abs() < RUNWAY.0 && q.y.abs() < RUNWAY.1 && !self.decks.iter().any(|d| d.over(p)) { let h = Hole { base: here().bases.iter().position(|b| b.at == k.at).unwrap(), x: q.x, y: q.y, left: 2. }; self.holes.push(h); self.dug.push(h) } }
            let Some(by) = self.jets.get(from) else { continue }; if by.big.is_some() {      // a stick from a heavy bomber spares what a pilot was sent to destroy, and wins nobody anything
                let red = by.enemy; let (harm, full, fade) = arm.burst(); self.boom(p + Vec3::Z * 4.); let kept: Vec<usize> = self.orders.iter().flat_map(|o| o.targets.clone()).collect(); for (n, q) in self.targets.iter_mut().enumerate() { if q.hp > 0. && q.kind.blue() == red && !q.must && !kept.contains(&n) { q.hp -= harm * (1. - (q.pos.distance(p) - full).max(0.) / fade).max(0.) } } continue }
            let (harm, full, fade) = if arm == Arm::Rocket && self.jets.get(from).is_some_and(|j| j.air().old) { (95., 9., 16.) } else { arm.burst() }; let (n, wide) = match arm { Arm::Rocket => (1, 0.), Arm::Rockeye => (7, 90.), _ => (3, 0.) }; for _ in 0..n { let q = p + vec3(self.rng.f() - 0.5, self.rng.f() - 0.5, 0.) * wide; self.boom(q + Vec3::Z * 4.) } let mut best = f32::MAX; let mut won = None; let mut ours = 0; let red = self.jets[from].enemy;
            for (n, q) in self.targets.iter_mut().enumerate().filter(|(_, q)| q.hp > 0.) { let d = ((q.pos - p).length() - if q.kind.ship() { 45. } else if q.kind == Kind::Bridge { 22. } else { 0. }).max(0.); let by = harm * (1. - (d - full).max(0.) / fade).max(0.); q.hp -= by; if q.kind.blue() != red { ours += (by > 5.) as u32 } else { best = best.min(d); if q.hp <= 0. { if won.is_some() && self.role == Role::Host { self.news.push((from, News::Ground(n))) } won = Some(n) } } }
            if ours > 0 { self.blue[red as usize] += ours; self.tell(from, "Check fire, check fire! Those are our own people.") }
            if let Some(n) = won { self.scored(from, n) } else if best < 2000. && arm != Arm::Rocket { let s = if best < full + fade { "Control: hit, but it is still there.".into() } else { format!("Control: missed by {best:.0} metres.") }; self.tell(from, &s) }
        }
    }
    pub(crate) fn hurt(&mut self, k: usize, by: f32, why: &'static str, from: usize) { if self.role == Role::Host && self.human(k) { return self.news.push((k, News::Hurt { by, why: why.into(), from })) } if self.role == Role::Guest && k > 0 { return self.deeds.push(Deed::Shot { jet: true, at: k, by }) } let by = if k == 0 { by * [0.5, 0.9, 1.1][self.level] } else { by }; self.jets[k].hp -= by / self.jets[k].air().tough; if k == 0 { self.sounds.push(Snd::Hit) } if self.jets[k].hp <= 0. && !self.jets[k].dead {
        if k == 0 && self.doom.is_none() && self.seat.is_none() && !self.jets[0].ground { self.doom = Some((self.t, why)); self.sounds.push(Snd::Boom); self.say("Mayday! She is going down. Eject!") } else { self.lose(k, why, from) } } }
    /// Works at any height and speed, even standing still. What it cannot do is stop a fall that is too fast and too low.
    pub fn eject(&mut self) {
        let j = &self.jets[0]; if self.seat.is_some() || self.over.is_some() || j.dead { return } self.seat = Some(Seat { pos: j.pos + j.f * 4. + j.u, vel: j.vel, f: j.f, r: j.r, u: j.u, t: 0., chute: 0., down: false }); (self.lock, self.mark) = (None, None); if !j.air().old { self.sounds.extend([Snd::Boom, Snd::Launch]) }
    }
    fn ride(&mut self, dt: f32) {
        let Some(mut s) = self.seat.filter(|s| !s.down) else { return }; s.t += dt; let floor = self.land.height(s.pos.x, s.pos.y).max(0.); let rocket = s.t < 0.5 && !self.jets[0].air().old;      // an old aircraft has no rocket: you climb over the side
        if s.t > 1.8 && s.pos.z - floor < 4300. { s.chute = (s.chute + dt / 2.).min(1.) }          // above that you fall first, where there is too little air to breathe
        let fall = if rocket { 90. } else { 55. + (6.5 - 55.) * land::smooth(0., 1., s.chute) }; s.vel += (if rocket { s.u * 55. } else { Vec3::ZERO } - Vec3::Z * 9.81) * dt; s.vel /= 1. + 9.81 / (fall * fall) * s.vel.length() * dt; s.pos += s.vel * dt;
        if s.chute < 0.05 { let (b, a) = (0.7 * (-s.t).exp() * dt).sin_cos(); (s.f, s.u) = (s.f * a + s.u * b, s.u * a - s.f * b) } else { let up = (Vec3::Z + s.r * 0.10 * (s.t * 0.9).sin()).normalize(); s.u = s.u.lerp(up, (dt * 1.6).min(1.)).normalize(); s.f = (s.f - s.u * s.f.dot(s.u)).normalize() } s.r = s.f.cross(s.u);
        if rocket && self.rng.f() < dt * 60. { self.puff(s.pos - s.u * 2., 0.6, 3., 2., 0.6) } self.seat = Some(s); if s.pos.z <= floor + 1. { self.touch(s.chute > 0.6 && s.vel.z > -14.) }
    }
    /// The end of the ride. `ok` is false when the parachute had no time to open.
    pub fn touch(&mut self, ok: bool) {
        let Some(s) = &mut self.seat else { return }; let p = s.pos; s.pos.z = self.land.height(p.x, p.y).max(0.) + 1.; (s.down, s.vel) = (true, Vec3::ZERO);
        self.over.get_or_insert((false, if !ok { "Too low. The parachute had no time to open." } else if self.land.height(p.x, p.y) <= 0. { "You ejected. A helicopter picks you up from the sea." } else if Base::near(p).ours != self.jets[0].enemy { "You ejected and came down safely." } else { "You ejected and were taken prisoner." }.into()));
    }
    /// `from` is the jet that did it. Only the player's own are counted and called out as such.
    pub(crate) fn lose(&mut self, k: usize, why: &str, from: usize) {
        if k > 0 && !self.human(from) { let (p, enemy) = (self.jets[k].pos, self.jets[k].enemy); self.jets[k].dead = true; self.boom(p); let wing = self.jets.get(from).and_then(|j| Some((j.boss, j.lead?))); if let Some(n) = self.jets[k].lead { return self.tell(self.jets[k].boss, &format!("{} is hit and going down! Get out!", crate::wing::NAMES[n.min(2)])) } if let Some((boss, n)) = wing { return self.tell(boss, &format!("{}: splash one!", crate::wing::NAMES[n.min(2)])) } if !self.orders.iter().any(|o| o.jets.contains(&k)) { self.jets[k].gone = true }
            if self.radio.last().is_none_or(|r| self.t - r.0 > 5.) { let (at, by) = (self.jets[k].call, self.jets.get(from).map_or("", |j| j.call)); let name = |c: &'static str, red: bool| if c.is_empty() { (if red { ["612", "703", "815", "924"] } else { ["Tiger 3", "Viper 11", "Rustler 21", "Saber 31"] })[k % 4] } else { c }; self.hail(!enemy, &format!("{}: splash one!", name(by, !enemy))); self.hail(enemy, &format!("Mayday, {} is hit. Getting out.", name(at, enemy))) } return }
        self.jets[k].dead = true; let p = self.jets[k].pos; self.boom(p); if self.role == Role::Host { self.news.push((from, News::Jet(k))); return self.tell(from, "Control: splash one!") }
        if k == 0 { if self.seat.is_none() { self.over.get_or_insert((false, format!("{why}."))); } } else { self.kills += 1; self.sounds.push(Snd::Good); self.say(if self.enemies().next().is_none() { if self.mission == Mission::Demo { "Range: both drones down. Good shooting." } else { "Control: splash! Sky is clear." } } else { if self.mission == Mission::Demo { "Range: drone destroyed. One left." } else { "Control: splash one!" } }) }
    }
    /// Judge a touchdown on a runway by how gently, how near the middle and how near the painted blocks it was. A deck is judged by its wire.
    fn grade(&mut self, fall: f32) {
        let j = &self.jets[0]; if self.decks.iter().any(|d| d.over(j.pos)) { return } let b = Base::near(j.pos); let q = b.local(j.pos); let way = if j.f.truncate().dot((b.world(0., 1.) - b.world(0., 0.)).truncate()) > 0. { 1. } else { -1. };
        let along = RUNWAY.1 - 340. + q.y * way; let marks = (-fall * 9.).min(40.) + q.x.abs() * 1.6 + along.abs() * 0.045; let g = if marks < 38. { ("Perfect", 100) } else if marks < 60. { ("Good", 75) } else if marks < 85. { ("Fair", 50) } else { ("Rough", 25) };
        self.landing = Some(g); self.say(&format!("Tower: {} landing, {:.0} feet a minute.", g.0.to_lowercase(), -fall * FT * 60.))
    }
    /// The hook has caught a wire.
    fn trap(&mut self) {
        let n = std::mem::take(&mut self.jets[0].trap); let p = self.jets[0].pos; let off = self.decks.iter().map(|d| d.strip(p).x.abs()).fold(f32::MAX, f32::min);
        let g = match n { 3 if off < 4. => ("Perfect", 150), 2 | 3 => ("Good", 120), 4 => ("Fair", 90), _ => ("Rough", 60) }; self.landing = Some(g); self.sounds.push(Snd::Hit); self.say(&format!("Paddles: {} pass, wire {n}. Throttle back.", g.0.to_lowercase()))
    }
    fn judge(&mut self) {
        let j = &self.jets[0]; if self.over.is_some() || self.seat.is_some() || self.doom.is_some() { return } if !j.ground && !self.flew { self.flew = true } let clear = self.enemies().next().is_none();
        let far = (j.pos.truncate() - crate::land::here().mid).abs(); if far.x.max(far.y) > here().edge { self.over = Some((false, "Left the map.".into())); return }
        if self.mission == Mission::Duel { if clear { self.over = Some((true, format!("{} destroyed.", self.jets[1].air().name))) } return }
        let hits = self.kills as usize + self.targets.iter().filter(|q| q.hp <= 0. && self.foe(q.kind)).count(); let (won, all) = self.goal();
        if all > 0 && won >= all && !self.done { self.done = true; if self.mission == Mission::Tanker { self.over = Some((true, "Tanks full.".into())); return } self.way = if self.afloat() && self.jets[0].pos.distance(self.steer_to(2).1) < self.jets[0].pos.distance(self.steer_to(1).1) { 2 } else { 1 }; self.say("Control: that is all of them. Come home."); return }
        // stopped at home: a single mission that is done is over. Otherwise a parking place gives fuel and weapons, and the pilot says when it is enough
        if !self.home() { return } if self.once && self.done { self.leave(); return } if self.mission == Mission::War || !(self.done || matches!(self.mission, Mission::Demo | Mission::Boat)) { return }
        let how = if self.decks.iter().any(|d| d.over(self.jets[0].pos)) { "Safe on deck" } else { "A safe landing" }; self.over = Some((true, match hits { 0 => format!("{how}."), 1 => format!("{how}, and one target destroyed."), n => format!("{how}, and {n} targets destroyed.") }))
    }
    /// The pilot climbs out: the flight ends here, stopped at home.
    pub fn leave(&mut self) {
        if self.over.is_some() || !self.home() { return } if self.mission != Mission::War { self.over = Some((self.done, "Back home.".into())); return }
        if self.roams() { let any = self.kills > 0 || self.targets.iter().any(|q| q.hp <= 0. && !q.gone && self.foe(q.kind)); self.over = Some((any, "Back home from your own sortie.".into())); return }
        let won = self.share(0) >= 0.5; self.over = Some((won, if won { "Back home, and the job is done." } else { "Back home. The job was not done." }.into()))
    }
    /// The task of this flight is done or lost, so there is room for another.
    pub fn finished(&self) -> bool { self.done }
    pub fn reopen(&mut self) { self.done = false; self.way = 0 }
}

// The campaign: one flight in it, with the battles going on below whether or not they are your task.
impl Fight {
    pub fn war(w: &War, task: &Task, call: Option<Task>, start: usize, load: Load, seed: u32) -> Fight {
        let mut f = Fight::plan(Mission::War, false, seed, start, load, w.level); f.seed = w.weather_seed; f = f.at_time(w.now() as f32, w.weather); f.place(task, w); for k in 0..here().fronts.len() { if w.fronts[k].pla > 0. && !(task.front == k && task.duty == Duty::Support) { f.battle(w.line(k), here().fronts[k].1, w.fronts[k].sams, false, 5, false) } } f.traffic(w); f.sky(w);
        f.brief(w, task, call); f
    }
    /// What the start of a task adds to the war around it.
    fn brief(&mut self, w: &War, task: &Task, call: Option<Task>) {
        let f = self;
        // the fleet's own patrol is on the wrong side when the bombers come, or there would be nothing left for the player
        if task.duty == Duty::Fleet && !task.red { let far = here().group[0] + vec2(0., -75000.); for j in f.jets.iter_mut().skip(1).filter(|j| j.kind == cap() && !j.enemy && j.post.truncate().distance(here().group[0]) < 40000.) { j.pos = far.extend(4800.) + (j.pos - j.post) * Vec3::new(1., 1., 0.); j.post = far.extend(5000.) } }
        if (task.red || w.fighters > 12.) && !matches!(task.duty, Duty::Sweep | Duty::Fleet | Duty::Defend) { let p = if here().nam() { here().posts[task.front][!task.red as usize] } else { here().fronts[task.front].1 + if task.red { vec2(16000., -9000.) } else { vec2(-24000., 6000.) } }; f.patrol(p, 1 + (w.fighters > 30.) as usize, !task.red) }
        let at = f.rng.f() * 240. + 150.; f.popup = call.filter(|c| c != task).map(|c| (at, c)); f.radio.clear(); if task.duty == Duty::Roam { return f.say("Strike: no orders today. Go where you like, and call if you want a task.") } f.say(&format!("Strike: your task is {}, {}.", task.duty.name().to_lowercase(), task.place))
    }
    /// The war as it goes on around the ready room: `old` is what a flight left behind, or it is set out afresh. Nobody sits in the player's aircraft.
    pub fn watch(w: &War, old: Option<Fight>) -> Fight { let mut f = Fight::front(w, w.now() + 1); if let Some(o) = old { f.take_over(o) } f.room = true; f }
    /// The aircraft that waits for the player in the ready room.
    pub fn sit(&mut self, start: usize, kind: usize, load: Load) { let j = at_home(&self.decks, start, load); self.jets[0] = Jet { kind, dead: true, ..j }; self.load = load }
    /// Leave the ready room for a flight in the war that is going on.
    pub fn join(self, w: &War, task: &Task, call: Option<Task>, start: usize, load: Load, kind: usize, seed: u32) -> Fight {
        let mut f = Fight::plan(Mission::War, false, seed, start, load, w.level).flying(kind); f.seed = w.weather_seed; f = f.at_time(w.minute(), w.weather); f.take_over(self); f.park(start, 0); f.place(task, w); f.brief(w, task, call); f
    }
    /// Carry on the world of another fight: all but its pilot, the wingmen, what is lost, and what belonged to its tasks. The clock starts again.
    fn take_over(&mut self, mut o: Fight) {
        for k in o.orders { for i in k.jets { o.jets[i].dead = true } for i in k.targets { o.targets[i].hp = 0. } }
        // rows move up, so nobody keeps an eye on anyone; pilots look around again at once
        self.jets.truncate(1); self.jets.extend(o.jets.into_iter().skip(1).filter(|j| !j.dead && !j.guest && j.lead.is_none() && j.call != "Peach").map(|j| Jet { foe: None, ..j })); o.targets.retain(|q| q.hp > 0.); self.targets = o.targets;
        for d in &mut o.decks { d.anew() } (self.decks, self.tankers, self.lines, self.quiet, self.fresh_t, self.shift, self.up) = (o.decks, o.tankers, o.lines, o.quiet, o.fresh_t, o.shift + o.t, o.up); for k in &mut self.tankers { k.linked = false }
    }
    /// The front has moved on since the troops were set out.
    pub fn stale(&self, w: &War) -> bool { self.quiet != w.quiet() || (0..here().fronts.len()).any(|k| self.lines[k].distance(w.line(k)) > 1500.) }
    /// The whole theatre for a server: every front, all traffic and both air forces, with empty rows for the pilots who join. Their tasks are laid as they come.
    pub fn front(w: &War, seed: u32) -> Fight {
        let mut f = Fight::plan(Mission::War, false, seed, 0, LOADS[0].1, w.level); (f.role, f.seed) = (Role::Host, w.weather_seed); f = f.at_time(w.now() as f32, w.weather); f.radio.clear(); f.lines = std::array::from_fn(|k| w.line(k)); f.quiet = w.quiet(); f.jets[0].dead = true;
        for _ in 0..CREW { let mut j = Jet::new(Vec3::ZERO, 0., 0., false); j.dead = true; f.jets.push(j) } for k in 0..here().fronts.len() { if w.fronts[k].pla > 0. { f.battle(w.line(k), here().fronts[k].1, w.fronts[k].sams, false, 5, false) } } f.traffic(w); f.sky(w); f
    }
    /// The same theatre for one pilot in it, still empty: what is there comes from the server.
    pub fn visit(w: &War, start: usize, load: Load, seed: u32) -> Fight { let mut f = Fight::plan(Mission::War, false, seed, start, load, w.level); (f.role, f.seed) = (Role::Guest, w.weather_seed); f = f.at_time(w.now() as f32, w.weather); f.radio.clear(); f.lines = std::array::from_fn(|k| w.line(k)); f.quiet = w.quiet(); f.stirs = w.news.clone(); f }
    fn put(&mut self, p: Vec2, kind: Kind, must: bool) { let t = Target::new(self.land, p.x, p.y, kind, must); self.targets.push(t) }
    fn patrol(&mut self, p: Vec2, n: usize, enemy: bool) { let kind = self.crew_up(enemy, false); for i in 0..n { let z = 5000. + i as f32 * 500.; self.jets.push(Jet { kind, stores: fighter(kind), rounds: 150., ..Jet::new(vec3(p.x + i as f32 * 1300., p.y - i as f32 * 900., z), i as f32 * 3.1, 220. * haste(), enemy) }) } }
    fn convoy(&mut self, p: Vec2, to: Vec2, must: bool, n: usize, red: bool) { let (guard, ship) = if red { (Kind::Escort, Kind::Amphib) } else { (Kind::Destroyer, Kind::Landing) }; let d = (to - p).normalize_or_zero(); let heading = d.x.atan2(d.y).to_degrees(); for i in 0..n + 1 + must as usize { let warship = i >= n; let q = crate::war::wet(p + d.perp() * (i as f32 - 1.5) * 1900. - d * (i % 2) as f32 * 1500. + d * if warship { 2600. } else { 0. }); let t = Target { pos: vec3(q.x, q.y, 0.), drive: 8., heading, left: 8, ..Target::new(self.land, q.x, q.y, if warship { guard } else { ship }, must && !warship) }; self.targets.push(t) } }
    /// Armour on both sides of a line. The defenders are on the far side from the beach, and they are the targets of a `red` task.
    fn battle(&mut self, p: Vec2, beach: Vec2, sams: f32, must: bool, n: usize, red: bool) {
        let (turn, tank, truck, battery, own) = if red { (-1., Kind::Friend, Kind::Lorry, Kind::Hawk, Kind::Tank) } else { (1., if here().year < 1970 && !here().chan() { Kind::Flak } else { Kind::Tank }, Kind::Truck, Kind::Launcher, Kind::Friend) }; let away = (p - beach).normalize_or(Vec2::X) * turn; let side = away.perp(); let dry = crate::war::dry;
        for i in 0..n { let q = dry(p - away * (350. + (i % 2) as f32 * 160.) + side * (i as f32 - n as f32 / 2.) * 190.); self.put(q, if i % 3 == 2 || tank == Kind::Flak && i % 2 == 1 { truck } else { tank }, must); if tank != Kind::Flak { self.roam() } }
        if here().nam() && !red { for i in 0..2 { let q = dry(p - away * 750. + side * (i as f32 * 900. - 450.)); self.put(q, Kind::Flak, false) } }
        for i in 0..sams.round() as usize { let q = dry(p - away * (1500. + i as f32 * 900.) + side * (i as f32 * 1700. - 900.)); self.put(q, battery, false) }
        for i in 0..if must { 4 } else { 3 } { let q = dry(p + away * 550. + side * (i as f32 - 1.5) * 230.); self.put(q, own, false); self.roam() }
    }
    fn roam(&mut self) { let h = self.rng.f() * 360.; let t = self.targets.last_mut().unwrap(); if !matches!(t.kind, Kind::Truck | Kind::Lorry) { (t.drive, t.heading) = (3., h) } }
    /// Something that goes back and forth between two points for as long as the flight lasts, starting `k` of the way along.
    fn shuttle(&mut self, a: Vec2, b: Vec2, k: f32, kind: Kind, drive: f32) { self.put(a.lerp(b, k), kind, false); let t = self.targets.last_mut().unwrap(); t.path = Some((a, b)); t.drive = drive; if kind.ship() { t.pos.z = 0. } }
    /// The rest of the war: supply on the roads of both sides, the sealift and its escorts, and the battle group with the Marines.
    fn traffic(&mut self, w: &War) {
        for k in 0..here().fronts.len() { let (beach, city, line) = (crate::war::dry(here().fronts[k].1), here().cities[here().fronts[k].2].at, w.line(k)); if w.fronts[k].pla <= 0. { continue } let gone = line.distance(beach).max(1.); let near = line.lerp(beach, (900. / gone).min(0.4)); let back = line.lerp(city, 900. / line.distance(city).max(2000.));
            for i in 0..4 { let k = (i as f32 + self.rng.f() * 0.6) / 4.; self.shuttle(beach, near, k, if i == 3 { Kind::Tank } else { Kind::Truck }, 9. + i as f32) } for i in 0..4 { let k = (i as f32 + self.rng.f() * 0.6) / 4.; self.shuttle(back, city, k, Kind::Lorry, 10. + i as f32) } self.put(crate::war::dry(line + (city - line).normalize_or(Vec2::X) * 2600.), Kind::Hawk, false);
            let nam = here().nam(); let sea = if nam { crate::war::wet(here().lanes[k].1) } else { crate::war::wet(here().fronts[k].1 + vec2(-9000., 3500.)) }; let far = if here().chan() { crate::war::wet(if here().britain() { beach } else { sea + vec2(-3000., 9000.) }) } else if nam { crate::war::wet(here().lanes[k + 1].1) } else { crate::war::wet(sea + vec2(-85000., 32000.)) }; for i in 0..((w.ships / 7.).ceil() as usize).min(4) { let k = self.rng.f(); let o = vec2(0., i as f32 * 1400.); self.shuttle(sea + o, far + o, k, if nam { Kind::Junk } else if i == 3 { Kind::Destroyer } else { Kind::Landing }, 8.) } }
        if here().nam() { self.north() }
        for k in 0..2 { let g = here().group[k]; for (x, y) in [(-3200., 1500.), (3400., 900.), (300., -4800.)] { self.put(g + vec2(x, y), Kind::Escort, false); let t = self.targets.last_mut().unwrap(); (t.drive, t.heading, t.pos.z) = (13., 10., 0.) } }
        let sea = if here().props() { here().harbour } else if here().nam() { here().at(108.42, 16.30) } else if w.ashore.is_some() { crate::war::wet(here().bases[5].at + vec2(9000., 0.)) } else { here().group[1] + vec2(-9000., 14000.) }; for i in 0..3 { let o = vec2(i as f32 * 1300., i as f32 * 900.); self.shuttle(sea + o, sea + o + vec2(1500., 14000.), 0.2 * i as f32, Kind::Amphib, 7.) }
        if here().chan() { self.targets.extend(crate::channel::about(self.land, w)) } self.stirs = w.news.clone();
    }
    /// What guards the North: guns and missiles at its fields, its bridges and its towns.
    fn north(&mut self) {
        for b in &here().bases[here().homes..] { for (x, y) in [(-450., -700.), (500., 900.)] { let q = b.world(x, y).truncate(); self.put(q, Kind::Flak, false) } } for (_, p, _) in here().bridges { for o in [vec2(420., 350.), vec2(-380., -420.)] { self.put(crate::war::dry(*p + o), Kind::Flak, false) } }
        for (_, p) in here().sites { self.put(crate::war::dry(*p), Kind::Launcher, false); self.put(crate::war::dry(*p + vec2(300., 700.)), Kind::Flak, false) }
    }
    /// Set out a task's own jets and targets, now or in the middle of a flight.
    fn place(&mut self, t: &Task, w: &War) { self.holes.clone_from(&w.holes); self.lines = std::array::from_fn(|k| w.line(k)); self.quiet = w.quiet(); self.lay(t, w.fronts[t.front].sams) }
    pub fn lay(&mut self, t: &Task, sams: f32) {
        let line = self.lines[t.front];
        let (mut start, t0, p) = (self.jets.len(), self.targets.len(), t.at()); let (dry, beach) = (crate::war::dry, here().fronts[t.front].1); let ace = self.level; let red = t.red; let (tank, truck, battery, hangar, fuel) = if red { (Kind::Friend, Kind::Lorry, Kind::Hawk, Kind::Hangar, Kind::Depot) } else { (if here().year < 1970 && !here().chan() { Kind::Truck } else { Kind::Tank }, Kind::Truck, Kind::Launcher, Kind::Shed, Kind::Fuel) }; let guns = here().nam() && !red;
        match t.duty {
            Duty::Roam => {}
            Duty::Bridge => { let b = here().bridges.iter().min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))).unwrap(); self.put(b.1, Kind::Bridge, true); self.targets.last_mut().unwrap().heading = b.2; for a in 0..4 { self.put(dry(b.1 + Vec2::from_angle(a as f32 * 1.57 + 0.6) * (500. + a as f32 * 130.)), Kind::Flak, false) } self.put(dry(b.1 + vec2(-2600., 1800.)), battery, false); self.patrol(here().posts[1][1], 1 + (ace > 0) as usize, true) }
            Duty::Rescue if here().props() => { // a raft, the flying boat that waits out of reach, and barges coming out from the shore
                self.put(p, Kind::Pilot, true); let home = homes(false).iter().min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p))).unwrap().at; self.put(crate::war::wet(p + (home - p).normalize_or(Vec2::Y) * 9000.), Kind::Jolly, false); let pace = 4500. / (self.jets[0].pos.truncate().distance(p) / 115. + 700.);
                let shore = crate::war::open(p).0; for q in &mut self.targets[t0..] { q.pos.z = 0. }
                for i in 0..3 + ace { let q = p + shore * (4500. + i as f32 * 120.) + shore.perp() * (i as f32 - 1.) * 260.; let d = p - q; self.put(q, Kind::Junk, true); let t = self.targets.last_mut().unwrap(); (t.drive, t.heading, t.pos.z) = (pace.clamp(1.5, 6.), d.x.atan2(d.y).to_degrees(), 0.) } }
            Duty::Rescue => { // the pilot, the helicopter that waits out of reach, and those who are after him
                self.put(p, Kind::Pilot, true); let home = homes(false).iter().min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p))).unwrap().at; self.put(p + (home - p).normalize_or(Vec2::Y) * 9000., Kind::Jolly, false); let a = self.rng.f() * 6.28; let pace = 3300. / (self.jets[0].pos.truncate().distance(p) / 200. + 600.);
                for i in 0..3 + ace { let q = dry(p + Vec2::from_angle(a + i as f32 * 0.5) * (3300. + i as f32 * 120.)); let d = p - q; self.put(q, Kind::Truck, true); let t = self.targets.last_mut().unwrap(); (t.drive, t.heading) = (pace.clamp(1.5, 8.), d.x.atan2(d.y).to_degrees()) } for i in 0..2 { self.put(dry(p + Vec2::from_angle(a + 0.4 + i as f32 * 2.) * 1700.), Kind::Flak, true) } }
            Duty::Support => { let n = 4 + (self.rng.f() * 4.) as usize; self.battle(p, beach, if red { 1. } else { sams.min(1.) }, true, n, red) }
            Duty::Column if here().pac() && !red => { let n = 4 + (self.rng.f() * 3.) as usize; self.targets.extend(crate::pacific::barges(self.land, t.front, n)) }
            Duty::Column => { let n = 4 + (self.rng.f() * 4.) as usize; let d = (line - p).normalize_or(Vec2::X); let heading = d.x.atan2(d.y).to_degrees(); let pace = (line.distance(p) / (self.jets[0].pos.truncate().distance(p) / 240. + 540.)).clamp(2., 14.); let aa = (self.rng.f() * n as f32) as usize;
                for i in 0..n { let q = p - d * i as f32 * 60.; let kind = if i == aa && guns { Kind::Flak } else if i == aa && (red || sams >= 0.5) { battery } else if self.rng.f() < 0.4 { tank } else { truck }; self.put(q, kind, true); let t = self.targets.last_mut().unwrap(); t.drive = pace; t.heading = heading } }
            Duty::Ships if guns && !here().pac() => { for i in 0..3 + (self.rng.f() * 3.) as usize { let q = crate::war::wet(p + vec2(i as f32 * 420., (i % 2) as f32 * 700.)); self.put(q, Kind::Junk, true); let t = self.targets.last_mut().unwrap(); (t.drive, t.heading, t.pos.z) = (if here().britain() { 0. } else { 6. }, 160., 0.) } }
            Duty::Ships => { let n = 2 + (self.rng.f() * 3.) as usize; let to = if red { here().harbour } else if p.distance(beach) > 3000. { beach } else { p + Vec2::X }; self.convoy(p, to, true, n, red) }
            Duty::Sead if here().britain() && red => { self.put(dry(p), Kind::Radar, true); for (x, y) in [(500., 300.), (-450., 500.), (100., -650.)] { self.put(dry(p + vec2(x, y)), Kind::Hawk, false) } for i in 0..2 { self.put(dry(p + vec2(-90., 40. + i as f32 * 25.)), Kind::Lorry, true) } }
            Duty::Sead => { for (x, y) in [(0., 0.), (1500., 1100.), (-1300., 1600.), (2600., -900.)].into_iter().take(2 + (self.rng.f() * 3.) as usize) { let o = vec2(self.rng.s(), self.rng.s()) * 500.; self.put(dry(p + o + vec2(x, y)), battery, true) } self.put(dry(p + vec2(200., 150.)), truck, false); if guns { for o in [vec2(-700., 300.), vec2(900., -600.), vec2(100., 1500.)] { self.put(dry(p + o), Kind::Flak, false) } } }
            Duty::Strike => { if let Some(b) = here().bases.iter().find(|b| b.at.distance(p) < 100.) { for (x, y, k, must) in [(250., 330., hangar, true), (250., -330., hangar, true), (380., 80., fuel, true), (380., 140., fuel, true), (-500., -900., battery, false), (620., 1300., battery, false)] { let q = b.world(x, y).truncate(); self.put(q, k, must) } self.patrol(p + vec2(if red { 5000. } else { -5000. }, 9000.), 1 + (ace > 1) as usize, !red) }
                else { for (x, y, k, must) in [(0., 0., fuel, true), (60., 20., fuel, true), (0., 140., hangar, true), (180., 60., truck, true), (210., 90., truck, true), (700., -500., battery, false)] { self.put(dry(p + vec2(x, y)), k, must) } } if guns { for o in [vec2(-500., 400.), vec2(700., 650.), vec2(300., -800.)] { self.put(dry(p + o), Kind::Flak, false) } } }
            Duty::Sweep => { let n = 2 + (self.rng.f() * (1.3 + ace as f32 * 0.7)) as usize; self.patrol(p, n, !red) }
            Duty::Defend | Duty::Fleet => { // far enough off that a jet starting now gets there first, but only just
                let far = (self.jets[0].pos.truncate().distance(p) / 270. / haste() + 250.) * 215. * haste(); let far = far.clamp(75000. * haste(), 160000. * haste()); let nam = here().nam(); let chan = here().chan(); let (big, up) = if chan { crate::channel::stream() } else if here().pac() { (11, 3500.) } else { (9, 9500.) }; if crate::war::escorts(red) && t.duty == Duty::Defend { for i in 0..if chan { 6 } else { 3 } { let mut j = Jet::new((p + vec2(i as f32 * 900., i as f32 * -700.)).extend(up), 0., 220. * haste(), red); (j.big, j.raid, j.boss, j.hp, j.foe, j.rounds, j.stores, j.post) = (Some(big), true, usize::MAX, 300., None, 0., [0; 15], j.pos); j.call = "Peach"; self.jets.push(j) } }
                let j0 = self.jets.len(); let from = match (t.duty, red) { (_, true) if chan => vec2(-0.3, 0.95), _ if chan => vec2(0.55, -0.83), (_, false) if nam => vec2(-0.42, 0.90), (Duty::Fleet, false) => vec2(-0.25, 0.97), (_, false) => vec2(-0.93, 0.37), (Duty::Fleet, true) => vec2(0.8, -0.6), _ => vec2(0.9, -0.43) };
                for i in 0..if chan { 4 } else { 2 } + (self.rng.f() * (2. + ace as f32 * 0.5)) as usize { let q = p + from * far + from.perp() * (i as f32 - 1.) * 700.; let h = (p - q).x.atan2((p - q).y); let high = if chan { if t.duty == Duty::Fleet { 2600. } else if crate::war::escorts(red) { up - 700. } else { up } } else if here().pac() { if t.duty == Duty::Fleet { 1200. } else { 3500. } } else { 6500. }; let mut j = Jet::new(vec3(q.x, q.y, high), h, 215. * haste(), !red); j.raid = true; j.stores = [0; 15]; j.post = p.extend(high); j.hp = 90.; if nam { j.kind = crate::vietnam::raid(red, t.duty == Duty::Fleet); j.rounds = 0. } self.jets.push(j) }
                let n = self.jets.len(); self.patrol(p + from * (far - 6000.), 1 + chan as usize + (ace > 0) as usize, !red); for j in &mut self.jets[n..] { j.post = (p + from * 30000.).extend(6000.) } start = j0 }
        }
        self.orders.push(Order { task: t.clone(), jets: start..self.jets.len(), targets: t0..self.targets.len(), leaked: 0, closed: false, told: false, idle: 0. });
    }
    /// The jets that count for a task: the bombers of a raid, or the whole of a patrol. Escorts are extra.
    fn need<'a>(&'a self, o: &'a Order) -> impl Iterator<Item = usize> + 'a { let raid = matches!(o.task.duty, Duty::Defend | Duty::Fleet); o.jets.clone().filter(move |i| self.jets[*i].raid == raid && (raid || o.task.duty == Duty::Sweep)) }
    fn tally(&self, o: &Order) -> (usize, usize) { let must = || o.targets.clone().filter(|k| self.targets[*k].must); (must().filter(|k| self.targets[*k].hp <= 0.).count() + self.need(o).filter(|i| self.jets[*i].dead && !self.jets[*i].gone).count(), must().count() + self.need(o).count()) }
    /// Flying without a task.
    pub fn roams(&self) -> bool { self.orders.first().is_some_and(|o| o.task.duty == Duty::Roam) }
    /// How much of a task is done, 0 to 1.
    pub fn share(&self, k: usize) -> f32 { let Some(o) = self.orders.get(k) else { return 0. }; let (a, b) = self.tally(o); a as f32 / b.max(1) as f32 }
    fn campaign(&mut self, dt: f32) {
        if self.mission != Mission::War || self.over.is_some() { return } let me = self.jets[0].pos; if self.role != Role::Host { self.noise(dt, me) } if self.role == Role::Guest { return } self.replace(dt); let solo = self.role == Role::Solo; let group = self.decks.first().map_or(here().group[0].extend(0.), |d| d.pos);
        if self.popup.as_ref().is_some_and(|p| self.t > p.0) { let (_, t) = self.popup.take().unwrap(); self.say(&format!("Strike to any aircraft: {} wanted, {}. Y steers to it.", t.duty.name().to_lowercase(), t.place)); self.sounds.push(Snd::Good); self.lay(&t, 1.) }
        // bombers let go of their missiles nine kilometres out and are gone
        for k in 0..self.orders.len() { let ids: Vec<usize> = self.orders[k].jets.clone().filter(|i| self.jets[*i].raid && !self.jets[*i].dead).collect(); for i in ids { if self.orders[k].task.duty == Duty::Fleet && !self.orders[k].task.red { self.jets[i].post = vec3(group.x, group.y, self.jets[i].post.z) } let j = &mut self.jets[i]; if (j.post - j.pos).truncate().length() < 9000. { (j.dead, j.gone) = (true, true); self.orders[k].leaked += 1; self.say(if here().nam() { "Strike: one of them got through." } else { "Strike: a bomber got through and has released." }) } } }
        // tanks trade fire while you are near enough to matter
        for k in 0..self.orders.len() { if self.orders[k].closed || self.orders[k].task.duty != Duty::Support || self.closest(self.orders[k].task.at()) > 25000. { continue }
            let r = self.orders[k].targets.clone(); let foes = r.clone().filter(|i| self.targets[*i].must && self.targets[*i].hp > 0.).count() as f32; if foes == 0. { continue } if let Some(i) = r.clone().find(|i| self.targets[*i].kind == if self.orders[k].task.red { Kind::Tank } else { Kind::Friend } && self.targets[*i].hp > 0.) { self.targets[i].hp -= dt * 0.12 * foes * [0.7, 1., 1.3][self.level]; if self.targets[i].hp <= 0. { let p = self.targets[i].pos; self.boom(p); self.say("Ground: we are losing tanks down here. Hurry.") } } else { self.orders[k].closed = true; self.say("Ground: the line is broken. We are pulling back."); if k == 0 && solo { self.finish("Strike: too late for that one. Come home.") } } }
        if solo && self.orders[0].leaked > 0 && !self.done { let (a, b) = self.tally(&self.orders[0]); if a + self.orders[0].leaked as usize >= b { self.finish("Strike: that is the last of them, but some got through. Come home.") } }
        for k in 0..self.orders.len() { let o = &self.orders[k]; if o.closed || o.task.duty != Duty::Column { continue } let to = self.lines[o.task.front]; if o.targets.clone().any(|i| self.targets[i].hp > 0. && (self.targets[i].pos.truncate().distance(to) < 350. || self.targets[i].kind.ship() && self.targets[i].drive == 0.)) { self.orders[k].closed = true; for i in self.orders[k].targets.clone() { self.targets[i].drive = 0. } self.say(if here().pac() { "Coastwatcher: the barges have landed their troops." } else { "Ground: the column has reached the front." }); if k == 0 && solo { self.finish("Strike: they got there first. Come home.") } } }
        for k in 0..self.orders.len() { if !self.orders[k].closed && self.orders[k].task.duty == Duty::Rescue { self.rescue(k, dt); if self.orders[k].closed && k == 0 && solo { self.finish("Strike: they have him. Come home.") } } }
        for k in solo as usize..self.orders.len() { if !self.orders[k].closed && self.orders[k].task.duty != Duty::Roam { let (a, b) = self.tally(&self.orders[k]); if a + if solo { 0 } else { self.orders[k].leaked as usize } >= b { self.orders[k].closed = true; if self.way == 4 { self.way = 0 } self.say(&format!("Strike: {} done. Good work.", self.orders[k].task.duty.name().to_lowercase())) } } }
    }
    /// A pilot is down: hold off those who want him, and the helicopter goes in when nobody near him can shoot at it any more.
    fn rescue(&mut self, k: usize, dt: f32) {
        let r = self.orders[k].targets.clone(); let (man, jolly) = (r.start, r.start + 1); if self.targets[man].gone { return } let at = self.targets[man].pos; let foes = r.clone().skip(2).filter(|i| self.targets[*i].hp > 0.); let near = foes.clone().map(|i| self.targets[i].pos.distance(at)).fold(f32::MAX, f32::min); let left = foes.count();
        if near < 250. || self.targets[man].hp <= 0. || self.targets[jolly].hp <= 0. { (self.targets[man].hp, self.targets[man].gone) = (1., true); self.orders[k].closed = true; for i in r { self.targets[i].drive = 0. } self.say(if here().chan() { "Rescue: their boats got there first. We lost them." } else if here().pac() { "Dumbo: the barges got there first. We lost them." } else { "Sandy: they got to him first. We lost him." }); return }
        let q = &mut self.targets[jolly]; let d = at - q.pos; if left > 0 { return } if q.drive == 0. { self.say(if here().chan() { "Rescue: we see the dinghy. Going down to the water. Keep them off us." } else if here().pac() { "Dumbo: we see the raft. Going down to the water. Keep them off us." } else { "Jolly Green: it looks quiet down there. We are going in. Keep them off us." }) } let q = &mut self.targets[jolly]; q.drive = (q.drive + dt * 6.).min(58.); q.heading = d.x.atan2(d.y).to_degrees();
        if d.truncate().length() < 60. { q.heading += 180.; (self.targets[man].hp, self.targets[man].gone) = (0., true); self.say(if here().chan() { "Rescue: pilot aboard, cold and wet and very glad. Thank you." } else if here().pac() { "Dumbo: pilot aboard, cold and wet and very glad. Thank you." } else { "Jolly Green: we have him aboard. Thank you, and good night." }) }
    }
    /// Chatter, and shells falling where the lines meet. It changes nothing, so every guest makes their own.
    fn noise(&mut self, dt: f32, me: Vec3) {
        if self.t > self.chat_t { self.chat_t = self.t + 35. + self.rng.f() * 50.; if self.radio.last().is_none_or(|r| self.t - r.0 > 8.) && !self.jets[0].dead { let s = self.chatter(); self.say(&s) } }
        if self.rng.f() < dt * 6. { let near: Vec<Vec3> = self.targets.iter().filter(|q| q.hp > 0. && q.drive == 3. && q.pos.distance(me) < 18000.).map(|q| q.pos).collect(); if !near.is_empty() { let p = near[(self.rng.f() * near.len() as f32) as usize % near.len()]; let o = vec3(self.rng.s(), self.rng.s(), 0.) * 60.; if self.rng.f() < 0.35 { self.puff(p + o * 3. + Vec3::Z * 5., 5., 6., 14., 0.2); if let Some(q) = self.puffs.last_mut() { q.vel = vec3(3., 1., 5.) } } else { self.puff(p + o + Vec3::Z * 3., 3.5, 4., 2.5, 1.) } } }
    }
    /// What other people are saying on the radio.
    fn chatter(&mut self) -> String {
        let nam = here().nam();        let calls: Vec<usize> = self.friends().filter(|i| !self.lost() && !self.jets[*i].call.is_empty() && self.jets[*i].pos.distance(self.jets[0].pos) < 90000.).collect(); if !calls.is_empty() && self.rng.f() < 0.4 { let j = &self.jets[calls[(self.rng.f() * calls.len() as f32) as usize % calls.len()]]; let d = (j.pos - self.jets[0].pos).truncate(); let way = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][((d.x.atan2(d.y).to_degrees() + 382.5) / 45.) as usize % 8];
            return format!("{}: {}, {:.0} miles {way} of you.", j.call, if j.foe.is_some() { "engaged" } else if j.trip.is_none() { "on patrol" } else if j.back { "on the way home" } else if j.stores[3] > 0 { "inbound with bombs" } else { "covering the strike" }, d.length() / NM) }
        if nam { let (a, b, news) = (self.rng.f(), self.rng.f(), self.stirs.last().cloned()); return crate::vietnam::chatter(self.red(), a, b, news) }
        if self.red() { let n = 2 + (self.rng.f() * 4.) as usize; let place = here().fronts[(self.rng.f() * 3.) as usize % 3].0; let who = ["612", "703", "815", "924", "538"][(self.rng.f() * 5.) as usize % 5]; return match (self.rng.f() * 7.) as usize { 0 => format!("{who}: off target, {place}. Two trucks burning."), 1 => format!("{who}: low on fuel, going home."), 2 => format!("Radar: {n} contacts east of {place}, medium height."), 3 => format!("{who}: Hawk battery behind {place}. Stay low."), 4 => format!("Ground, {place}: shells coming in, keep them off us."), 5 => format!("{who}: launch warning, turning away!"), _ => self.stirs.last().map_or_else(|| format!("{who}: checking in with bombs."), |s| format!("Command to all: {s}")) } }
        const WHO: [&str; 8] = ["Rustler 21", "Viper 11", "Tiger 3", "Hammer 41", "Ching-Kuo 7", "Knife 12", "Bulldog 5", "Saber 31"]; let pick = |v: f32, n: usize| (v * n as f32) as usize % n; let (a, b, c) = (self.rng.f(), self.rng.f(), self.rng.f()); let who = WHO[pick(a, 8)]; let place = here().fronts[pick(b, 3)].0; let n = 2 + pick(c * 7. % 1., 4);
        match pick(c, 11) { 0 => format!("{who}: off target, {place}. Two trucks burning."), 1 => format!("{who}: bingo fuel, coming off station."), 2 => format!("Hawkeye: picture, {n} contacts west of {place}, medium height."), 3 => format!("{who}: tally launcher north of {place}. Stay clear of it."), 4 => format!("Ground, {place}: shells coming in, keep them off us."),
            5 => format!("{who}: on the tanker, {n} thousand to go."), 6 => format!("Hawkeye: landing ships moving off {place}."), 7 => format!("{who}: splash one, he is in the water."), 8 => format!("{who}: spiked, defending!"), 9 => format!("Ground, {place}: good hits. They are pulling back a little."), _ => self.stirs.last().map_or_else(|| format!("{who}: checking in with bombs."), |s| format!("Strike to all: {s}")) }
    }
    fn finish(&mut self, s: &str) { if !self.done { self.done = true; self.way = 2; self.say(s) } }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::land::FIELD;
    fn level(j: &Jet, climb: f32, heading: f32) -> Ctl { let e = (heading - j.heading() + 540.).rem_euclid(360.) - 180.; let bank = (e * 0.03).clamp(-0.5, 0.5); Ctl { pitch: ((climb - j.vel.z / j.speed().max(1.)) * 1.5).clamp(-0.3, 0.35), roll: ((bank + j.r.z) * 2.).clamp(-1., 1.), ..Default::default() } }

    #[test] fn takes_off_and_lands() {
        let mut f = Fight::new(Mission::Demo, false, 1);
        while f.t < 60. && f.jets[0].pos.z < 400. { let j = &mut f.jets[0]; if j.pos.z > 100. { j.gear = false } let c = Ctl { power: 1., pitch: if j.ground { (j.speed() > 65.) as u8 as f32 } else if f.t < 34. { 1. } else { level(j, 0.2, 0.).pitch }, ..Default::default() }; f.step(c, 1. / 60.) }
        assert!(f.over.is_none() && f.jets[0].pos.z >= 400., "no take-off: {:?} at {} m, {} m/s", f.over, f.jets[0].pos.z, f.jets[0].speed()); assert!(f.flew);
        // put it on a three-mile final and fly the glide path by hand
        let mut j = Jet::new(vec3(0., -RUNWAY.1 - 5000., FIELD + 280.), 0., 85., false); j.gear = true; j.gear_at = 1.; j.fuel = 1200.; f.jets[0] = j;
        while f.t < 300. && f.over.is_none() {
            let j = &f.jets[0]; let left = -RUNWAY.1 + 250. - j.pos.y; let high = j.pos.z - FIELD - WHEELS;
            let c = if j.ground { Ctl { brake: 1., ..Default::default() } } else { let slope = if high < 12. { -0.012 } else { ((left * 0.052 - high) * 0.002 - 0.052).clamp(-0.1, 0.02) }; Ctl { power: (0.55 + (76. - j.speed()) * 0.06).clamp(0., 0.9), ..level(j, slope, 0.) } }; f.step(c, 1. / 60.);
        }
        assert_eq!(f.over, Some((true, "A safe landing.".into())), "y {} speed {}", f.jets[0].pos.y, f.jets[0].speed());
    }
    #[test] fn rockets_and_cluster_bombs_work() {
        let mut f = Fight::new(Mission::Demo, false, 6); f.load = LOADS[6].1; f.jets[0].stores = f.load; f.arm = Arm::Rocket; assert!(f.repeats()); f.next_option(); assert!(!f.repeats()); assert_eq!(f.shelf(), [0, 1, 2, 6, 9, 10]); assert!((f.jets[0].mass() - 10900. - f.jets[0].fuel - weight(&f.load)).abs() < 1.);
        let q = f.targets[0].pos; let from = q + vec3(0., -1900., 520.); let d = (q + Vec3::Z * 14. - from).normalize(); f.jets[0] = Jet { stores: f.load, f: d, r: Vec3::X, u: Vec3::X.cross(d), vel: d * 200., ..Jet::new(from, 0., 200., false) }; f.master = true; f.pick(Arm::Rocket); assert!(f.safe().is_none());
        while f.t < 3.5 && f.targets[0].hp > 0. { let miss = f.impact().0.y - q.y; f.step(Ctl { power: 0.6, pitch: (-miss * 0.01).clamp(-0.3, 0.3), drop: miss.abs() < 15., ..Default::default() }, 1. / 60.) } let landed = 38 - f.jets[0].stores[9] as usize - f.bombs.len(); println!("the target died after {landed} rockets landed"); assert!((3..20).contains(&landed) && f.targets[0].hp <= 0.);
        let mut f = Fight::new(Mission::Demo, false, 6); f.jets[0] = Jet::new(vec3(RANGE.0, RANGE.1 - 5000., 500.), 0., 200., false); f.jets[0].stores = LOADS[6].1; f.arm = Arm::Rockeye; f.salvo = 2; let mut gone = false; let near = f.targets.iter().filter(|q| q.pos.distance(f.targets[0].pos) < 45.).count();
        while f.t < 50. { let drop = !gone && f.impact().0.y >= RANGE.1; gone |= drop; f.step(Ctl { power: 0.6, drop, ..Default::default() }, 1. / 60.) } let down = f.targets.iter().filter(|q| q.hp <= 0.).count(); println!("a pair of Rockeyes destroyed {down}, {near} stood close together"); assert!(down >= near.max(1) && f.jets[0].stores[10] == 0);
    }
    #[test] fn ejecting_saves_the_pilot() {
        let ride = |pos: Vec3, up: f32, dive: f32, ground: bool| { let mut f = Fight::new(Mission::Free, false, 3); if !ground { f.jets[0] = Jet::new(pos, 0., 200., false); let a = dive.to_radians(); let j = &mut f.jets[0]; j.f = vec3(0., a.cos(), -a.sin()); j.vel = j.f * 200.; j.u = vec3(0., a.sin(), a.cos()) * up; j.r = j.f.cross(j.u) } let z = f.jets[0].pos.z; f.eject(); let (mut top, mut fast) = (0f32, 0f32); while f.over.is_none() && f.t < 1500. { f.step(Ctl::default(), 1. / 30.); let s = f.seat.unwrap(); top = top.max(s.pos.z - z); if s.chute == 1. && !s.down { fast = fast.max(-s.vel.z * (s.t > 12.) as u8 as f32) } } (f, top, fast) };
        let sea = Vec3::new(crate::land::here().mid.x, crate::land::here().mid.y, 0.); let sea = (0..400).map(|i| sea + vec3(-(i as f32) * 500., 0., 0.)).find(|p| country().height(p.x, p.y) <= 0. && country().height(p.x, p.y + 6000.) <= 0.).unwrap();
        let (f, top, _) = ride(Vec3::ZERO, 1., 0., true); println!("from the runway: {top:.0} m up, {:?} after {:.0} s", f.over, f.t); assert!(top > 25. && f.over.as_ref().unwrap().1.contains("safely"));
        let (f, _, fast) = ride(sea + Vec3::Z * 3000., 1., 0., false); println!("{fast:.1} m/s under the parachute"); assert!((5. ..8.).contains(&fast) && f.over.as_ref().unwrap().1.contains("sea") && f.jets[0].dead && f.seat.unwrap().down, "{:?}", f.over);
        let (f, ..) = ride(sea + Vec3::Z * 120., 1., 45., false); assert!(f.over.as_ref().unwrap().1.starts_with("Too low"), "{:?}", f.over);
        // a jet shot to pieces gives you a few seconds, and goes on without you
        let mut f = Fight::new(Mission::Free, false, 3); f.jets[0] = Jet::new(sea + Vec3::Z * 3000., 0., 200., false); f.hurt(0, 1000., "Hit by a missile", 1); assert!(f.over.is_none() && f.doom.is_some()); let mut g = 0.; while f.over.is_none() { f.step(Ctl::default(), 1. / 30.); g += 1. / 30. } assert!((5. ..15.).contains(&g) && f.jets[0].dead, "{g}");
    }
    #[test] fn a_short_string_ends_with_the_last_bomb() {
        let mut f = Fight::plan(Mission::Free, false, 3, 0, LOADS[0].1, 1); f.flew = true; f.master = true; let mut j = Jet::new(vec3(0., -60000., 3000.), 0., 220., false); j.stores = [0, 0, 0, 2, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0]; f.jets[0] = j; f.jets.truncate(1); f.salvo = 4; f.pick(Arm::Mk82); let all = |f: &Fight| f.jets[0].stores[3..].iter().sum::<u32>(); assert_eq!(all(&f), 6);
        f.step(Ctl { power: 0.8, drop: true, ..Default::default() }, 0.03); for _ in 0..60 { f.step(Ctl { power: 0.8, ..Default::default() }, 0.03) } assert_eq!(all(&f), 4); assert_eq!(f.ripple, 0);
    }
    #[test] fn long_missiles_live_long_enough() {
        // a Harpoon flies for minutes; nothing may take it away while its motor burns
        let mut f = Fight::plan(Mission::Fleet, false, 3, 0, LOADS[0].1, 1); f.jets.truncate(1); let k = f.targets.iter().position(|q| q.must).unwrap(); let hp = f.targets[k].hp; let p = f.targets[k].pos + vec3(8000., 39000., 1500.); let v = (f.targets[k].pos - p).normalize() * 220.;
        f.missiles.push(Missile { pos: p, vel: v, target: None, mark: Some(k), arm: Arm::Harpoon, t: 0., enemy: false, radar: true, by: None, from: 0 }); let mut t = 0.; while t < 300. && !f.missiles.is_empty() { f.fly_missiles(0.05); t += 0.05 } println!("forty kilometres in {t:.0} s"); assert!(t > 100. && f.targets[k].hp < hp, "{t} {}", f.targets[k].hp);
    }
    #[test] fn day_night_and_weather() {
        let l = |h: f32| Sky::new(h * 60., 0.3).light; assert!(l(12.) == 1. && l(0.) == 0. && l(5.7) > 0.05 && l(5.7) < 0.95 && l(18.4) > 0.05 && l(18.4) < 0.95); assert!(Sky::new(420., 0.).sun.x > 0.5 && Sky::new(1050., 0.).sun.x < -0.5);
        let mut seen = std::collections::BTreeMap::new(); let mut last = Sky::mood(0., 9); for m in 0..14400 { let b = Sky::mood(m as f32, 9); assert!((b - last).abs() < 0.02, "weather jumped"); last = b; *seen.entry(Sky::new(m as f32, b).name()).or_insert(0) += 1 } println!("ten days of weather, minutes of each: {seen:?}"); assert!(seen.len() == 5);
        let s = Sky::new(600., 0.9); assert!(s.hides(vec3(0., 0., 4000.), Vec3::ZERO) && !s.hides(vec3(0., 0., 900.), Vec3::ZERO) && !Sky::new(600., 0.3).hides(vec3(0., 0., 4000.), Vec3::ZERO));
        let mut f = Fight::plan(Mission::Free, false, 3, 0, LOADS[0].1, 1).at_time(1080., Some(0.)); assert!(!f.night); while f.t < 3600. { f.t += 60.; f.step(Ctl::default(), 0.01) } assert!(f.night, "the sun did not set");
    }
    #[test] fn free_flight_aircraft_stay_out_of_the_war() { let mut f = Fight::new(Mission::Demo, false, 1); for i in 0..400 { let k = f.crew_up(i % 2 == 0, i % 4 < 2); assert!(at_war(k), "{}", AIR[k].name) } }
    #[test] fn the_sky_is_busy_without_the_player() {
        let w = War::new(9, 1); let (mut lost, mut trips, mut booms) = ([0, 0], 0, 0); let clock = std::time::Instant::now(); for seed in 1..5 {
            let t = w.own(Duty::Sweep, vec2(-60000., 90000.), false); let mut f = Fight::war(&w, &t, None, here().homes, LOADS[1].1, seed); let ours = f.friends().count(); assert!(ours >= 6 && f.enemies().count() >= 4); assert!(f.friends().all(|i| f.lock != Some(i)));
            let kills = f.kills; let mut had = 0; while f.t < 420. { f.step(Ctl::default(), 1. / 30.); let home = f.jets.iter().filter(|j| j.back && j.stores[3] > 0).count(); if home > had { booms += 1 } had = home; f.sounds.clear() } assert_eq!(f.kills, kills); trips += f.jets.iter().filter(|j| j.back).count(); for j in f.jets.iter().skip(1).filter(|j| j.dead) { lost[j.enemy as usize] += 1 } assert!(f.over.is_none(), "{:?}", f.over); assert!(f.friends().count() + f.enemies().count() > 4); }
        println!("four flights of seven minutes, player on deck: friends lost {}, enemies lost {}, bomb runs {booms}, on the way home {trips}, {:.1} s to run", lost[0], lost[1], clock.elapsed().as_secs_f32()); assert!(lost[0] > 0 && lost[1] > 0 && booms > 0 && lost[0] < lost[1] * 3 && lost[1] < lost[0] * 3);
    }
    #[test] fn the_starfighter_flies_itself_level() {
        for (name, load) in STAR_LOADS { assert!((0..36).any(|i| hang(&[i % 3, i / 3 % 4, i / 12, 0, 0], 1) == load), "{name} cannot be hung"); assert_eq!(load[2] + load[4..8].iter().sum::<u32>() + load[10], 0) }
        // off the runway with every load, wheels up, then a long turn: roll in, let the roll key go and pull
        for (name, load) in STAR_LOADS { let mut f = Fight::plan(Mission::Free, false, 1, 0, load, 1).flying(1).lined_up(); assert_eq!(f.jets[0].fuel, 2640. + 540. * load[8] as f32); let mut off = 0.; while f.t < 60. { let j = &mut f.jets[0]; if !j.ground && off == 0. { off = j.ias() * KT; } if j.pos.z > 60. { j.gear = false } let pitch = if j.ground { (j.ias() * KT > 150.) as u8 as f32 } else { ((0.2 - j.f.z) * 4.).clamp(-0.5, 0.6) }; f.step(Ctl { power: 1., pitch, ..Default::default() }, 1. / 60.) } let j = &f.jets[0]; println!("{name}: off at {off:.0} kt, after a minute {:.0} kt and {:.0} ft", j.ias() * KT, j.pos.z * FT); assert!(!j.dead && j.pos.z > 800. && off < 205., "{name}: {:?}", f.over) }
        let mut f = Fight::plan(Mission::Free, false, 1, 0, STAR_LOADS[0].1, 1).flying(1); f.jets[0] = Jet { kind: 1, easy: true, stores: STAR_LOADS[0].1, ..Jet::new(vec3(0., 0., 3000.), 0., 260., false) }; let run = |f: &mut Fight, secs: f32, roll: f32, power: f32| { let end = f.t + secs; while f.t < end { f.step(Ctl { roll, power, ..Default::default() }, 1. / 60.) } };
        while f.jets[0].r.z > -0.7 { f.step(Ctl { roll: 1., power: 1., ..Default::default() }, 1. / 60.) } let end = f.t + 10.; while f.t < end { f.step(Ctl { pitch: 0.35, power: 1., ..Default::default() }, 1. / 60.) } let j = &f.jets[0]; println!("turning: {:.1} G, {:.0} degrees round in 10 s, bank {:.2}, height {:.0} m, {:.0} kt", j.g, j.heading(), j.r.z, j.pos.z, j.ias() * KT); assert!(j.g > 2.5 && j.r.z < -0.7 && (j.pos.z - 3000.).abs() < 1200. && !j.dead);
        run(&mut f, 7., 0., 1.); let j = &f.jets[0]; assert!(j.u.z > 0.98, "not level: {}", j.u.z); f.way = 2; assert_eq!(f.steer().0, "BASE"); f.way = 1; f.next_way(); assert!(f.way == 0 || f.way == 4); assert!(f.pad().unwrap().deck.is_none());
        f.jets[0] = Jet { kind: 1, easy: true, stores: STAR_LOADS[0].1, ..Jet::new(vec3(0., 0., 10000.), 0., 280., false) }; run(&mut f, 110., 0., 1.); let m = f.jets[0].mach(); println!("top speed at 33,000 ft: mach {m:.2}"); assert!(m > 1.7 && m < 2.4);
    }
    #[test] fn the_air_brake_slows_the_jet() {
        let slow = |brake: f32| { let mut f = Fight::new(Mission::Free, false, 3); f.jets[0] = Jet::new(vec3(0., 0., 4000.), 0., 205., false); for _ in 0..600 { let c = Ctl { brake, power: 0., ..level(&f.jets[0], 0., 0.) }; f.step(c, 1. / 60.) } assert!(!f.jets[0].dead); f.jets[0].speed() * KT };
        let (off, on) = (slow(0.), slow(1.)); println!("from 398 kt, ten seconds at idle: {off:.0} kt without the brake, {on:.0} kt with it"); assert!(on < off - 45.);
    }
    #[test] fn every_runway_and_load_gets_airborne() {
        // the way a person does it: full power, pull at the advised speed, hold the pull gently, wheels up
        let mut bad = vec![]; for start in 0..here().homes { for load in 0..LOADS.len() {
            let mut f = Fight::plan(Mission::Intercept, false, 1, start, LOADS[load].1, 1).lined_up(); f.jets.truncate(1); let mut stick = Vec3::ZERO; let mut off = 0.; while f.over.is_none() && f.t < 70. { let j = &f.jets[0]; if !j.ground && off == 0. { off = here().bases[start].local(j.pos).y } let up = j.f.z.asin().to_degrees(); let want = (j.ias() * KT > 145. && up < 9.) as u8 as f32; stick = keys(stick, vec3(want, 0., 0.), 1. / 60.); if !j.ground && j.vel.z > 2. { f.jets[0].gear = false } f.step(Ctl { pitch: soft(stick).x, power: (f.t * 0.5).min(1.), ..Default::default() }, 1. / 60.) }
            let j = &f.jets[0]; println!("{} {}: off at {off:.0}, {:?}, {:.0} m up, {:.0} kt", here().bases[start].name, LOADS[load].0, f.over, j.pos.z - here().bases[start].z, j.ias() * KT); if f.over.is_some() || j.pos.z < here().bases[start].z + 150. || off > RUNWAY.1 - 200. { bad.push((here().bases[start].name, LOADS[load].0)) }
        } } assert!(bad.is_empty(), "{bad:?}");
    }
    /// Every load can be hung on the aircraft it belongs to, leaves room under its weight limit, and takes it off its own runway or ramp.
    #[test] fn every_aircraft_takes_off_with_every_load() {
        let ship = Deck::red(here().decks[2], here().north, 150.); for y in [-150., 0., 150., 40000.] { let p = ship.world(vec2(0., y)); assert!(country().sea(p.x, p.y), "the Liaoning would run aground at {y}") }
        let mut bad = vec![]; for make in 0..AIR.len() { let st = stations(make); assert!(st.len() <= 5); for (name, load) in loads(make) {
            let n: usize = st.iter().map(|s| s.1.len()).product(); let fits = (0..n).any(|mut i| { let mut p = [0; 5]; for (k, s) in st.iter().enumerate() { p[k] = i % s.1.len(); i /= s.1.len() } hang(&p, make) == *load }); let a = &AIR[make]; let all = a.empty + a.inside + weight(load) + (a.outside - EXTRA) * load[8] as f32;
            let start = if make == 9 { liaoning() } else { starts(make).start }; let mut f = Fight::plan(Mission::Free, false, 1, start, *load, 1).flying(make).lined_up(); f.jets.truncate(1); let (mut stick, mut off, ship) = (Vec3::ZERO, 0., start == liaoning()); let mut low = 99f32;
            while f.over.is_none() && f.t < 75. { let j = &f.jets[0]; if !j.ground && off == 0. { off = j.ias() * KT } if ship && off > 0. { low = low.min(j.pos.z) } let up = j.f.z.asin().to_degrees(); let want = if j.ground { (!ship && j.ias() * KT > a.go as f32) as u8 as f32 } else if a.old { (6. - j.vel.z) * 0.2 } else { (if a.push.1 == 0. { 8. } else { 9. } - up) * 0.3 }; stick = keys(stick, vec3(want, 0., 0.), 1. / 60.); if !j.ground && j.vel.z > 2. { f.jets[0].gear = false } let power = (f.t * 0.5).min(1.); f.step(Ctl { pitch: soft(stick).x, power, cat: ship && f.t > 6., ..Default::default() }, 1. / 60.) }
            let j = &f.jets[0]; println!("{} {name}: {:.0} of {:.0} kg, off at {off:.0} kt, lowest {low:.0} m, {:?}, {:.0} m up, {:.0} kt", a.name, all, a.heavy, f.over, j.pos.z, j.ias() * KT); if !fits || all > a.heavy || f.over.is_some() || j.pos.z < 180. || low < 8. || ship && low < 20. { bad.push((a.name, *name, fits, all > a.heavy)) }
        } } assert!(bad.is_empty(), "{bad:?}");
    }
    #[test] fn flies_like_a_hornet() {
        let land = country(); let run = |z: f32, v: f32, secs: f32, c: Ctl| { let mut j = Jet::new(vec3(0., 0., z), 0., v, false); let mut g = 0f32; let mut t = 0.; while t < secs { j.step(&c, land, &[], 1. / 120.); g = g.max(j.g); t += 1. / 120. } (j, g) };
        let (fast, _) = run(3000., 250., 90., Ctl { power: 1., ..Default::default() }); assert!((1.0..1.7).contains(&fast.mach()), "top speed Mach {}", fast.mach()); assert!((fast.pos.z - 3000.).abs() < 400., "hands off it drifted to {} m", fast.pos.z);
        let (_, g) = run(3000., 250., 4., Ctl { power: 1., pitch: 1., ..Default::default() }); assert!((6.5..8.2).contains(&g), "{g} G at a full pull");
        let (slow, g) = run(3000., 75., 3., Ctl { power: 0.3, pitch: 1., ..Default::default() }); assert!(g < 2. && slow.aoa < 0.7, "slow jet pulled {g} G at {} aoa", slow.aoa);
        let (cruise, _) = run(3000., 220., 60., Ctl { power: 0.6, ..Default::default() }); assert!(cruise.speed() > 140., "{} m/s at cruise power", cruise.speed());
        let mut j = Jet::new(vec3(0., 0., 3000.), 0., 200., false); for _ in 0..60 { j.step(&Ctl { roll: 1., power: 0.8, ..Default::default() }, land, &[], 1. / 120.); } assert!(j.r.z < -0.5, "right stick must drop the right wing, r.z {}", j.r.z);
    }
    /// What each jet can do, and how evenly it does it.
    #[test] fn the_jets_fly_differently() {
        let make = |kind: usize, z: f32, v: f32| { let mut j = Jet::new(vec3(0., 0., z), 0., v, AIR[kind].red); (j.kind, j.easy) = (kind, AIR[kind].easy); j.stores = [0; 15]; if !AIR[kind].old { j.stores[1] = 2 } j.fuel = if AIR[kind].old { AIR[kind].inside * 0.7 } else { 2200. }; j }; let dt = 1. / 120.; let fly = |j: &mut Jet, c: &Ctl, secs: f32| { for _ in 0..(secs / dt) as i32 { j.step(c, country(), &[], dt); } };
        let both: Vec<_> = (0..AIR.len()).map(|star| {
            let mach = |z: f32| { let mut j = make(star, z, 260.); fly(&mut j, &Ctl { power: 1., ..Default::default() }, 150.); j.mach() };
            let mut j = make(star, 3000., 180.); let t0 = { let mut t = 0.; while j.speed() < 300. && t < 90. { fly(&mut j, &Ctl { power: 1., ..Default::default() }, 0.25); t += 0.25 } t };
            let turn = |v: f32| { let mut j = make(star, 3000., v); let b = 1.3f32; j.r = vec3(b.cos(), 0., -b.sin()); j.u = vec3(b.sin(), 0., b.cos()); let (mut at, mut sum) = (j.f, 0.); for _ in 0..(6. / dt) as i32 { let roll = ((1.3 - (-j.r.z).atan2(j.u.z)) * 2.).clamp(-0.6, 0.6); j.step(&Ctl { power: 1., pitch: 1., roll, ..Default::default() }, country(), &[], dt); sum += at.angle_between(j.f).to_degrees(); at = j.f } sum / 6. };
            let mut j = make(star, 3000., 200.); let mut roll = 0f32; for _ in 0..240 { j.step(&Ctl { power: 0.8, roll: 1., ..Default::default() }, country(), &[], dt); roll = roll.max(j.spin) }
            // press and let go of each key, and look for the biggest jump in how fast the nose moves from one picture to the next
            let jolt = |key: Vec3| { let mut j = make(star, 3000., 200.); let (mut s, mut worst, mut rate, mut at) = (Vec3::ZERO, 0f32, 0., (j.f, j.u)); for i in 0..180 { s = keys(s, if (20..60).contains(&i) { key } else { Vec3::ZERO }, 1. / 60.); let c = soft(s); for _ in 0..2 { j.step(&Ctl { pitch: c.x, roll: c.y, power: 0.8, ..Default::default() }, country(), &[], dt); } let r = (at.0.angle_between(j.f) + at.1.angle_between(j.u)).to_degrees() * 60.; if i > 5 { worst = worst.max((r - rate).abs()) } rate = r; at = (j.f, j.u) } worst };
            (mach(0.) , mach(10000.), t0, turn(130.), turn(200.), roll.to_degrees(), jolt(Vec3::X), jolt(Vec3::Y)) }).collect();
        for (n, b) in AIR.iter().map(|a| a.name).zip(&both) { println!("{n}: Mach {:.2} low, {:.2} high; 350 to 583 kt in {:.0} s; turns {:.0} deg/s at 250 kt, {:.0} at 390 kt; rolls {:.0} deg/s; jolt pull {:.1}, roll {:.1}", b.0, b.1, b.2, b.3, b.4, b.5, b.6, b.7) }
        let (h, s, f, m) = (both[0], both[1], both[2], both[3]); assert!(f.2 < h.2 && f.1 > h.1 && f.4 > h.4 * 0.85 && f.5 < h.5, "the J-11 should be stronger and roll slower"); assert!(m.1 > h.1 && m.1 < s.1 && m.3 > s.3 * 1.1 && m.4 > s.4 * 1.05 && m.4 < h.4, "the MiG-21 should lie between the two"); assert!(s.1 > h.1 + 0.3 && s.2 < h.2 * 0.8, "the Starfighter should run away from the Hornet"); assert!(h.3 > s.3 * 1.5 && h.4 > s.4 * 1.3 && h.5 > s.5 * 1.3, "the Hornet should turn and roll better"); assert!(both.iter().all(|b| b.6 < 20. && b.7 < 33.), "it jerks");
    }
    /// Fly with keys held for `held` seconds, then hands off until `secs`.
    fn press(mut j: Jet, key: Vec3, held: f32, secs: f32, power: f32) -> Jet { let mut s = Vec3::ZERO; let dt = 1. / 60.; for i in 0..(secs / dt) as i32 { s = keys(s, if (i as f32 + 0.5) * dt < held { key } else { Vec3::ZERO }, dt); let c = soft(s); for _ in 0..2 { assert!(j.step(&Ctl { pitch: c.x, roll: c.y, yaw: c.z, power, ..Default::default() }, country(), &[], dt / 2.).is_none()) } } j }
    fn bank(j: &Jet) -> f32 { (-j.r.z).atan2(j.u.z).to_degrees() }
    /// Every aircraft through the same pushes on the stick: how hard the nose, the wings and the seat are jerked from one picture to the next.
    #[test] fn how_smooth() {
        for make in 0..AIR.len() { for (what, key, held, v) in [("roll", Vec3::Y, 0.5, 200.), ("pull", Vec3::X, 1., 200.), ("push", -Vec3::X, 0.6, 200.), ("yaw", Vec3::Z, 0.5, 200.), ("slow roll", Vec3::Y, 0.5, 95.), ("slow pull", Vec3::X, 1., 95.), ("brake", Vec3::ZERO, 1., 200.)] {
            let mut j = Jet::new(vec3(0., 0., 1500.), 0., v, false); j.kind = make; j.easy = AIR[make].easy; j.fuel = AIR[make].inside * 0.6; let (mut s, dt) = (Vec3::ZERO, 1. / 60.); let (mut turn, mut g, mut worst) = (vec![], vec![], (0f32, 0f32, 0f32)); for i in 0..240 { let t = i as f32 * dt; let on = t > 1. && t < 1. + held; s = keys(s, if on { key } else { Vec3::ZERO }, dt); let c = soft(s); let (f, r, was) = (j.f, j.r, j.vel); for _ in 0..2 { j.step(&Ctl { pitch: c.x, roll: c.y, yaw: c.z, power: 0.7, brake: (what == "brake" && on) as u8 as f32, ..Default::default() }, country(), &[], dt / 2.); } turn.push(vec3(j.f.dot(j.u) - f.dot(j.u), j.f.dot(r) - f.dot(r), j.r.dot(j.u) - r.dot(j.u)) / dt); g.push((j.vel - was) / dt / G) }
            for i in 50..239 { worst.0 = worst.0.max((turn[i + 1] - turn[i]).length().to_degrees() / dt); worst.1 = worst.1.max((turn[i + 1] - 2. * turn[i] + turn[i - 1]).length().to_degrees() / dt); worst.2 = worst.2.max((g[i + 1] - g[i]).length()) } println!("{:8} {what:9} turn {:5.0} deg/s2, kink {:5.0}, seat {:.2} G a frame", AIR[make].name, worst.0, worst.1, worst.2); assert!(worst.0 < 1700. && worst.1 < 430. && worst.2 < if what == "brake" { 0.06 } else { 0.4 }, "{} jerks in a {what}: {worst:?}", AIR[make].name) } }
    }
    #[test] fn keys_feel_right() {
        let (d, a) = (Vec3::Y, Vec3::X); let fast = || Jet::new(vec3(0., 0., 1500.), 0., 200., false); let slow = || { let mut j = Jet::new(vec3(0., 0., 600.), 0., 74., false); j.gear = true; j.gear_at = 1.; j.fuel = 1500.; j };
        let tap = bank(&press(fast(), d, 0.1, 1., 0.7)); let push = bank(&press(fast(), d, 0.3, 1.3, 0.7)); let low = bank(&press(slow(), d, 0.1, 1., 0.6));
        let mut t = 0.; while { t += 0.05; let b = bank(&press(fast(), d, t, t, 0.7)); (0. ..90.).contains(&b) } {} let stop = { let b = bank(&press(fast(), d, 0.3, 0.3, 0.7)); push - b };
        let climb = |j: Jet| (j.vel.z / j.speed()).asin().to_degrees(); let settled = climb(press(slow(), a, 0., 3., 0.6)); let nose = climb(press(slow(), a, 0.1, 3., 0.6)) - settled; let nose_fast = climb(press(fast(), a, 0.1, 1.5, 0.7)) - climb(press(fast(), a, 0., 1.5, 0.7));
        let turn = |deg: f32, secs: f32| { let mut j = fast(); let b = deg.to_radians(); j.r = vec3(b.cos(), 0., -b.sin()); j.u = vec3(b.sin(), 0., b.cos()); let j = press(j, a, 0., secs, 0.75); (j.pos.z - 1500., j.heading(), bank(&j)) };
        println!("tap rolls {tap:.1}, on approach {low:.1}; 0.3 s rolls {push:.1}, runs on {stop:.1} after letting go; 90 degrees in {t:.2} s"); println!("tap pull: approach {nose:.2}, fast {nose_fast:.2} degrees; hands-off approach path {settled:.1}"); println!("10 s hands off: at 30 bank {:.0?}, at 45 bank {:.0?}", turn(30., 10.), turn(45., 10.));
        assert!((2.0..6.).contains(&tap) && (1.0..4.).contains(&low), "a tap should nudge the wings"); assert!(push < 48. && stop < 26., "it should stop rolling when the key comes up"); assert!(t < 0.9, "full roll is sluggish");
        assert!((0.1..0.6).contains(&nose) && settled.abs() < 0.5); assert!(turn(30., 10.).0.abs() < 30. && turn(45., 10.).0.abs() < 40., "it sinks in turns");
    }
    #[test] fn every_aircraft_rolls_right_round() {
        let f = Fight::plan(Mission::Free, false, 1, 0, LOADS[0].1, 1);
        for make in 0..AIR.len() { for high in [false, true] {
            let mut j = Jet::new(vec3(0., 0., if high && !AIR[make].prop { 10500. } else { 2500. }), 0., if AIR[make].prop { 110. } else { 240. }, false); j.kind = make; j.easy = AIR[make].easy; j.fuel = j.full() * 0.6; let (mut t, mut under) = (0., false);
            while t < 14. && !(under && j.u.z > 0.95) { j.step(&Ctl { power: 0.9, roll: 1., ..Default::default() }, f.land, &[], 0.02); under |= j.u.z < -0.9; t += 0.02 } println!("{} {high}: {t:.1} s", AIR[make].name); assert!(t < if AIR[make].prop { 13. } else { 9. }, "{} does not roll, high {high}", AIR[make].name);
            if AIR[make].easy { let bank = |pitch: f32| { let mut j = Jet::new(vec3(0., 0., 2500.), 0., if AIR[make].prop { 110. } else { 200. }, false); j.kind = make; j.easy = true; j.fuel = j.full() * 0.6; (j.r, j.u) = (vec3(0.5, 0., -0.866), vec3(0.866, 0., 0.5)); for _ in 0..150 { j.step(&Ctl { power: 0.9, pitch, ..Default::default() }, f.land, &[], 0.02); } j.r.z }; let (pull, off) = (bank(0.5), bank(0.)); assert!(pull < -0.6 && off > -0.35, "{}: a pull holds the bank and hands off lets it go, {pull:.2} {off:.2}", AIR[make].name) } } }
    }
    #[test] fn older_aircraft_have_guns_and_bombs_and_no_modes() {
        for make in 0..AIR.len() { for (_, load) in loads(make) {
            let mut f = Fight::plan(Mission::Strike, false, 3, starts(make).start, *load, 1).flying(make); let gun = AIR[make].rounds > 0.; let j = &mut f.jets[0]; (j.ground, j.gear, j.gear_at) = (false, false, 0.); j.pos.z = 2000.; j.vel = j.f * 150.; f.master = true; f.step(Ctl { power: 0.8, ..Default::default() }, 0.02);
            if f.jets[0].modes() { assert!(f.mode == Mode::Nav && f.safe().unwrap().contains("mode")); continue } assert!(f.mode != Mode::Nav && f.safe().is_none_or(|s| !s.contains("mode")), "{} {:?}", AIR[make].name, f.safe());
            f.switch(Mode::Air); f.switch(Mode::Air); assert!(f.mode != Mode::Nav); if gun { f.pick(Arm::Mk82); f.switch(Mode::Air); assert!(f.arm == Arm::Gun) } let bombs = STORES.iter().any(|s| s.arm != Arm::Gun && s.arm != Arm::Tank && !s.arm.air() && f.jets[0].stores[s.arm as usize] > 0); f.switch(Mode::Ground); assert_eq!(bombs, f.mode == Mode::Ground && f.arm != Arm::Gun, "{}", AIR[make].name)
        } }
        // one key takes the guns from the aircraft in sight to the targets below and round again
        let mut f = Fight::plan(Mission::Strike, false, 3, starts(1).start, loads(1)[0].1, 1).flying(1); let p = f.targets[0].pos + vec3(0., -6000., 1500.); let j = &mut f.jets[0]; (j.pos, j.f, j.u, j.r, j.ground, j.gear, j.gear_at) = (p, Vec3::Y, Vec3::Z, Vec3::X, false, false, 0.); let i = f.enemies().next().unwrap(); f.jets[i].pos = p + vec3(0., 2500., 0.); f.pick(Arm::Gun); let mut seen = [0; 2];
        for _ in 0..30 { f.next_target(); seen[(f.mode == Mode::Ground) as usize] += 1 } assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
    }
    #[test] fn bombs_break_a_runway_and_wheels_find_the_holes() {
        let base = &here().bases[here().homes]; let mut f = Fight::plan(Mission::Free, false, 3, 0, LOADS[0].1, 1); let bomb = |f: &mut Fight, x: f32, y: f32| { let p = base.world(x, y) + Vec3::Z * 60.; f.bombs.push(Bomb { pos: p, vel: Vec3::NEG_Z * 80., spot: p, arm: Arm::Mk82, from: 0, mark: None }); for _ in 0..60 { f.step(Ctl::default(), 0.02) } };
        bomb(&mut f, 200., 0.); assert!(f.holes.is_empty(), "grass is no runway"); for y in [-900., -300., 300., 900.] { bomb(&mut f, 3., y) } assert_eq!(f.holes.len(), 4); assert!(crate::war::shut(&f.holes, here().homes) && !crate::war::shut(&f.holes, 0));
        // the war hears of it, closes the field, and fills one crater after the other
        let mut w = War::new(9, 1); f.muster(&mut w); assert!(w.holes.len() == 4 && f.dug.is_empty()); f.muster(&mut w); assert_eq!(w.holes.len(), 4); let t = w.opens(here().homes).unwrap(); assert!((110..=490).contains(&(t - w.now())), "{t}"); let mut open = 0; for _ in 0..60 { w.pass(600.); if open == 0 && !w.holes.iter().any(|h| h.base == here().homes && h.left > 0. && crate::war::shut(&w.holes, here().homes)) { open = w.now() } } assert!(open >= t.saturating_sub(20), "{open} {t}");
        // rolling into one: slowly it bends something, fast it is the end
        for (v, dead) in [(3., false), (15., false), (60., true)] { let mut f = Fight::plan(Mission::Free, false, 3, 0, LOADS[0].1, 1).lined_up(); f.holes = vec![Hole { base: 0, x: 0., y: -1000., left: 2. }]; let j = &mut f.jets[0]; let hp = j.hp; j.pos = here().bases[0].world(0., -1012.) + Vec3::Z * WHEELS; j.vel = j.f * v; for _ in 0..100 { f.step(Ctl { power: 0.3, ..Default::default() }, 0.02) } assert_eq!(f.jets[0].dead, dead, "{v}"); assert_eq!(!dead && f.jets[0].hp < hp, v == 15., "{v}") }
    }
    #[test] fn the_next_flight_starts_where_the_last_one_ended() {
        let mut w = War::new(9, 1); let t = w.roam(false); w.at = Some(0); let mut f = Fight::war(&w, &t, None, 0, LOADS[0].1, 9); f.park(3, 1); f.flew = true; assert_eq!(f.stands_at(), Some(3)); w.settle(&f); assert_eq!(w.at, Some(3));
        let mut f = Fight::war(&w, &t, None, 3, LOADS[0].1, 9); f.park(here().homes + 1, 0); f.flew = true; w.settle(&f); assert_eq!(w.at, Some(here().homes + 1)); f.jets[0].ground = false; f.jets[0].pos.z += 900.; w.at = Some(3); w.settle(&f); assert_eq!(w.at, Some(3), "a flight broken off in the air leaves you where you took off");
    }
    #[test] fn switches_do_their_jobs() {
        let mut f = Fight::new(Mission::Demo, false, 4); f.jets[0] = Jet::new(vec3(0., -3000., 1200.), 0.4, 200., false); f.jets[0].stores[3] = 4;
        assert!(f.safe().unwrap().contains("Master arm")); f.master = true; assert!(f.safe().unwrap().contains("mode")); f.set_mode(Mode::Ground); assert!(f.arm == Arm::Mk82 && f.safe().is_none());
        f.next_option(); assert_eq!(f.salvo, 2); let go = Ctl { power: 0.7, drop: true, ..Default::default() }; f.step(go, 0.02); for _ in 0..60 { f.step(Ctl { drop: false, ..go }, 0.02) } assert_eq!(f.jets[0].stores[3], 2, "a pair should leave two");
        f.next_weapon(); assert!(f.arm == Arm::Gbu12 && f.mode == Mode::Ground); f.pick(Arm::Aim9); assert!(f.mode == Mode::Air); f.set_mode(Mode::Air); assert!(f.mode == Mode::Nav && f.safe().is_some()); f.jettison(); assert_eq!(f.jets[0].stores, [0, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        f.jets[0].gear = true; f.jets[0].gear_at = 1.; assert!(f.safe().unwrap().contains("wheels")); f.jets[0].gear = false; f.jets[0].gear_at = 0.;
        // the autopilot keeps what it was given, from a bank and a wrong power setting, and lets go when the stick moves
        f.hold_height(); f.hold_heading(); f.hold_speed(); let (z, h, s) = (f.jets[0].pos.z, f.jets[0].heading(), f.jets[0].ias()); let mut p = 0.3; for _ in 0..60 * 60 { let mut c = Ctl { power: p, ..Default::default() }; f.assist(&mut c); p = c.power; f.step(c, 1. / 60.) }
        let j = &f.jets[0]; assert!((j.pos.z - z).abs() < 25. && (j.heading() - h).abs() < 2. && (j.ias() - s).abs() < 6., "drifted to {} m, {} degrees, {} m/s from {z} {h} {s}", j.pos.z, j.heading(), j.ias());
        let mut c = Ctl { pitch: 0.5, roll: 0.2, power: p, ..Default::default() }; f.assist(&mut c); assert!(f.hold.height.is_none() && f.hold.heading.is_none() && f.hold.speed.is_some() && c.pitch == 0.5);
    }
    #[test] fn missions_can_be_won_and_lost() {
        // patrols hold their circle until they find you
        for m in [Mission::Intercept, Mission::Strike] { let mut f = Fight::new(m, false, 3); for _ in 0..6000 { f.step(Ctl::default(), 0.1) } assert!(f.over.is_none() && f.enemies().count() == f.jets.len() - 1); for i in f.enemies() { let p = f.jets[i].pos; assert!(p.distance(f.jets[i].post) < 9000. && !f.jets[i].awake, "{m:?} {i} at {p}") } }
        // the convoy gets through if left alone
        let mut f = Fight::new(Mission::Convoy, false, 3); while f.over.is_none() && f.t < 900. { f.step(Ctl::default(), 0.1) } assert!(matches!(f.over, Some((false, _))) && f.t > 420., "{} s", f.t);
        // a launcher fires at a jet in the open, not at one down low
        for (high, shoots) in [(900., true), (30., false)] { let mut f = Fight::new(Mission::Strike, false, 3); f.jets.truncate(1); let p = f.targets[5].pos; let g = f.land.height(p.x, p.y - 3500.); let mut fired = false; for _ in 0..200 { f.jets[0] = Jet::new(vec3(p.x, p.y - 3500., g + high), 0., 200., false); f.jets[0].hp = 1e6; f.step(Ctl { power: 0.7, ..Default::default() }, 0.05); fired |= f.missiles.iter().any(|m| m.radar) } assert_eq!(fired, shoots, "at {high} m") }
        // finish the job, stop on the strip, and it is won; stop early and you are rearmed instead
        let mut f = Fight::new(Mission::Strike, false, 3); f.jets.truncate(1); f.jets[0].stores = [0; 15]; f.park(0, 0); f.flew = true; f.inbound = true; f.step(Ctl::default(), 0.1); assert!(f.over.is_none() && f.jets[0].stores == [0; 15]); for _ in 0..60 { f.step(Ctl::default(), 0.1) } assert!(f.over.is_none() && f.jets[0].stores == LOADS[2].1); f.flew = true; for q in &mut f.targets { q.hp = 0. } f.step(Ctl::default(), 0.1); f.step(Ctl::default(), 0.1); assert!(matches!(f.over, Some((true, _)))); assert!(f.score() > 300);
    }
    #[test] fn flares_and_turns_beat_some_missiles() {
        let mut hit = [0, 0]; for k in 0..2 { for s in 0..40u32 {
            let mut f = Fight::new(Mission::Demo, false, s * 7919 + 3); f.jets[0] = Jet::new(vec3(0., 0., 2500.), s as f32, 240., false); f.jets[0].hp = 1.; let a = s as f32 * 2.4;
            let p = vec3(a.sin() * 3000., a.cos() * 3000., 2300.); let v = (f.jets[0].pos - p).normalize() * 300.; f.missiles.push(Missile { pos: p, vel: v, target: Some(0), mark: None, arm: Arm::Aim9, t: 0., enemy: true, radar: false, by: None, from: 1 });
            while f.t < 16. && !f.missiles.is_empty() { let c = if k == 0 { Ctl { power: 0.8, ..Default::default() } } else { let m = f.missiles[0].pos; let n = (m - f.jets[0].pos).normalize(); let j = &f.jets[0]; let w = j.vel - n * j.vel.dot(n); let c = f.chase(0, w, 1.); Ctl { power: 0.8, flare: true, ..c } }; f.step(c, 1. / 60.) }
            hit[k] += (f.jets[0].dead || f.doom.is_some()) as i32;
        } }
        println!("hits of 40: straight {}, defending {}", hit[0], hit[1]); assert!(hit[0] >= 34, "a straight flyer survives: {hit:?}"); assert!((2..=20).contains(&hit[1]), "defending: {hit:?}");
    }
    #[test] fn chaff_and_the_jammer_beat_radar_missiles() {
        // fired from below, by a launcher: fly straight, turn abeam with chaff, or do that with the jammer on
        let mut hit = [0; 3]; for k in 0..3 { for s in 0..100u32 {
            let mut f = Fight::new(Mission::Demo, false, s * 7919 + 3); f.jets.truncate(1); f.jets[0] = Jet::new(vec3(0., 0., 3000.), s as f32, 240., false); f.jets[0].hp = 1.; f.jets[0].jam = k == 2; let a = s as f32 * 2.4; let p = vec3(a.sin() * 3800., a.cos() * 3800., 1200.); let v = (f.jets[0].pos - p).normalize() * 100.;
            f.missiles.push(Missile { pos: p, vel: v, target: Some(0), mark: None, arm: Arm::Aim9, t: 0., enemy: true, radar: true, by: None, from: usize::MAX }); while f.t < 20. && !f.missiles.is_empty() { let c = if k == 0 { Ctl { power: 0.8, ..Default::default() } } else { let m = f.missiles[0].pos; let n = (m - f.jets[0].pos).normalize(); let j = &f.jets[0]; let w = j.vel - n * j.vel.dot(n); Ctl { power: 0.85, chaff: (m - j.pos).length() < 3200., ..f.chase(0, w, 1.) } }; f.step(c, 1. / 60.) } hit[k] += (f.jets[0].dead || f.doom.is_some()) as i32;
        } } println!("radar hits of 100: straight {}, chaff {}, chaff and jammer {}", hit[0], hit[1], hit[2]); assert!(hit[0] >= 65 && (8..=50).contains(&hit[1]) && hit[2] <= hit[1] + 2, "{hit:?}");
        // a radar missile from a jet dies with the jet that guides it
        let mut f = Fight::new(Mission::Intercept, false, 3); f.jets.truncate(2); let p = f.jets[1].pos; f.jets[1].f = -Vec3::Y; f.jets[1].r = -Vec3::X; f.jets[1].vel = Vec3::Y * -220.; f.jets[1].awake = true; f.jets[0] = Jet::new(p - Vec3::Y * 14000., 0., 240., false); while f.t < 6. && f.missiles.is_empty() { f.step(Ctl { power: 0.7, ..Default::default() }, 1. / 60.) }
        assert!(f.missiles.iter().any(|m| m.by == Some(1) && m.radar), "it never fired"); assert!(f.threats().iter().any(|t| t.1 == "M" && t.2 == 2)); f.jets[1].dead = true; f.step(Ctl::default(), 0.02); assert!(f.missiles[0].target.is_none());
    }
    #[test] fn stations_make_a_load() {
        assert_eq!(hang(&[0; 5], 0), [0; 15]); let l = hang(&[1, 2, 1, 1, 1], 0); assert_eq!(l, [0, 2, 6, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]); let mut f = Fight::plan(Mission::Free, false, 1, 0, l, 1); assert_eq!(f.jets[0].fuel, TANK + 3. * EXTRA); assert!((f.jets[0].mass() - 10900. - weight(&l) - TANK).abs() < 1.);
        f.jets[0].ground = false; f.jettison(); assert_eq!((f.jets[0].stores[8], f.jets[0].stores[2], f.jets[0].fuel), (0, 6, TANK));
        for (make, (name, load)) in (0..4).flat_map(|m| loads(m).iter().map(move |l| (m, *l))) { let n: Vec<usize> = stations(make).iter().map(|s| s.1.len()).collect(); let fits = (0..n.iter().product()).any(|i| { let mut i: usize = i; let picks: Vec<usize> = n.iter().map(|n| { let p = i % n; i /= n; p }).collect(); { let mut p = [0; 5]; p[..picks.len()].copy_from_slice(&picks); hang(&p, make) == load } }); assert!(fits, "{name} cannot be hung: {load:?}") }
    }
    #[test] #[ignore] fn raids_left_alone() {
        use crate::war::War; let w = War::new(3, 1); for (red, duty) in [(false, Duty::Fleet)] { let mut r = War::new(3, 1); if red { r.side(true) } let w = if red { &r } else { &w }; let mut v = vec![]; for s in 1..13 { let mut f = Fight::war(w, &w.own(duty, w.line(1), red), None, if red { shore() + 3 } else { here().homes }, loads(2 * red as usize)[1].1, s); while !f.done && f.t < 900. { f.step(Ctl::default(), 0.1) } v.push((f.share(0) * 100.) as u32) } println!("{red} {duty:?} stopped without the player, percent: {v:?}") }
    }
    #[test] fn campaign_flights_count() {
        use crate::war::War; let w = War::new(3, 1); let task = |duty| w.own(duty, w.line(1), false);
        // left alone, a raid gets through and the flight is lost; shot down, it is won
        for alone in [true, false] { let mut f = Fight::war(&w, &task(Duty::Fleet), None, here().homes, LOADS[1].1, 5); assert!(f.goal().0 == 0 && f.goal().1 >= 2); let all = f.goal().1 as u32; while !f.done && f.t < 900. { if !alone && f.t > 30. { let ids: Vec<usize> = f.enemies().filter(|i| f.jets[*i].raid).collect(); for i in ids { f.lose(i, "", 0) } } f.step(Ctl::default(), 0.1) } assert!(f.done && f.t < 800. && (f.share(0) < 1.) == alone && (f.orders[0].leaked > 0) == alone, "alone {alone}: {} at {} s", f.share(0), f.t) }
        // friends hold out while you are far away, and give way in time if you only watch
        let mut f = Fight::war(&w, &task(Duty::Support), Some(task(Duty::Sead)), 0, LOADS[3].1, 5); let p = f.orders[0].task.at(); assert!((4..8).contains(&f.goal().1)); let mut gone = 0.; while f.t < 1500. && !f.done { f.jets[0] = Jet::new(vec3(p.x + 9000., p.y, 9000.), 0., 200., false); f.jets[0].hp = 1e9; f.missiles.clear(); f.jets.truncate(1); f.step(Ctl::default(), 0.1); gone = f.t } assert!((250. ..1200.).contains(&gone), "the line held {gone} s");
        assert!(f.orders.len() == 2 && f.popup.is_none()); f.way = 4; assert_eq!(f.steer().0, "CALL"); let names: Vec<_> = f.route().iter().map(|p| p.0).collect(); assert!(names.len() == 3 && names[..2] == ["TGT", "CALL"], "{names:?}"); for k in f.orders[1].targets.clone() { f.targets[k].hp = 0. } f.step(Ctl::default(), 0.1); assert!(f.share(1) == 1. && f.way == 0); let mut v = w.clone(); let sams = v.fronts[1].sams; v.settle(&f); assert!(v.fronts[1].sams < sams && v.flown == 1 && v.now() == w.now() && v.ready == w.now() + 60, "{v:?}");
        let mut f = Fight::war(&w, &task(Duty::Column), None, 0, LOADS[3].1, 5); while !f.done && f.t < 1500. { f.step(Ctl::default(), 0.1) } assert!(f.done && f.t > 300., "column at {} s", f.t);
        // every kind of task can be flown, and its things stand where they should
        for d in crate::war::duties(false).iter().copied() { for k in 0..3 { for red in [false, true] { let t = w.own(d, w.line(k), red); let f = Fight::war(&w, &t, None, if red { shore() + 3 } else { here().homes }, loads(red as usize * 2)[like(d.load(), red as usize * 2)].1, 9); assert!(f.red() == red && f.orders[0].targets.clone().all(|k| !f.targets[k].must || f.foe(f.targets[k].kind)) && f.orders[0].jets.clone().all(|i| f.jets[i].enemy != red)); let (a, b) = f.goal(); assert!(a == 0 && b >= 2, "{d:?} {b}"); assert!(f.steer().0 == "TGT"); for q in &f.targets { assert_eq!(f.land.sea(q.pos.x, q.pos.y), q.kind.ship(), "{d:?} {:?} at {}", q.kind, q.pos) } } } }
        // the rest of the war keeps moving: after five minutes nearly everything with an engine is somewhere else, and nothing has driven into the sea
        let mut f = Fight::war(&w, &task(Duty::Sweep), None, here().homes, LOADS[1].1, 9); let was: Vec<Vec3> = f.targets.iter().map(|q| q.pos).collect(); let clock = std::time::Instant::now(); while f.t < 300. { f.step(Ctl::default(), 1. / 30.) } let took = clock.elapsed().as_secs_f32(); let moved = f.targets.iter().zip(&was).filter(|(q, p)| q.pos.distance(**p) > 40.).count(); println!("{moved} of {} on the move; five minutes took {took:.2} s", was.len()); assert!(moved * 10 > was.len() * 6 && was.len() > 40); for q in &f.targets { assert_eq!(f.land.sea(q.pos.x, q.pos.y), q.kind.ship(), "{:?} at {}", q.kind, q.pos) } assert!(f.radio.len() > 2);
    }
    /// What the PLA's pilots can fly, and that the world takes them for what they are.
    #[test] fn the_red_side_can_be_played() {
        for b in &RED_MISSIONS { for kind in [2, 3, 7, 8, 9] { let f = Fight::plan(b.mission, false, 3, b.start, loads(2)[b.load].1, 1).flying(kind); assert!(f.red() && f.jets[0].make() == kind && (f.jets[0].ground || b.mission == Mission::Duel) && f.jets[0].fuel > 1400. && f.enemies().all(|i| !f.jets[i].enemy) && f.targets.iter().all(|q| !q.must || f.foe(q.kind)), "{} kind {kind}: make {} ground {} fuel {} others {:?}", b.name, f.jets[0].make(), f.jets[0].ground, f.jets[0].fuel, f.jets.iter().map(|j| (j.enemy, j.kind)).collect::<Vec<_>>()); assert_eq!(f.goal().1 > 0, b.mission != Mission::Free, "{}", b.name); assert!(!f.route().iter().any(|p| p.0 == "BOAT" && !AIR[kind].sea || p.0 == "TANK")) } }
        // a Hawk battery tracks a red pilot and lets a blue one pass, and the other way round for a launcher
        for (kind, red, shoots) in [(Kind::Hawk, true, true), (Kind::Hawk, false, false), (Kind::Launcher, true, false), (Kind::Launcher, false, true)] { let mut f = Fight::plan(Mission::Strike, false, 3, if red { shore() } else { 0 }, LOADS[0].1, 1); f.jets.truncate(1); let q = f.targets[5].pos; f.targets.truncate(1); f.targets[0] = Target::new(f.land, q.x, q.y, kind, false); let mut fired = false; for _ in 0..300 { f.jets[0] = Jet::new(q + vec3(0., -3500., 900.), 0., 200., red); f.jets[0].hp = 1e6; (f.jets[0].aloft, f.jets[0].flak_t) = (200., 0.); f.step(Ctl { power: 0.7, ..Default::default() }, 0.05); fired |= f.missiles.iter().any(|m| m.radar) } assert_eq!(fired, shoots, "{kind:?} against red {red}") }
        // the R-27 of a player flies while the nose stays on the target, and is lost when it turns away
        let mut hits = [0; 2]; for (n, turn) in [false, true].into_iter().enumerate() { for s in 0..36 { let mut f = Fight::plan(Mission::Intercept, false, s * 77 + 5, shore() + 1, loads(2)[0].1, 1); f.jets.truncate(2); let p = f.jets[1].pos; f.jets[0] = Jet { stores: loads(2)[0].1, ..Jet::new(p - Vec3::Y * 15000., 0., 260., true) }; let e = &mut f.jets[1]; (e.f, e.r, e.vel, e.flares, e.chaff) = (-Vec3::Y, -Vec3::X, Vec3::Y * -220., 0, 0); f.master = true; f.pick(Arm::Aim120); f.lock = Some(1); f.step(Ctl::default(), 0.02); assert!(f.safe().is_none() && f.ready(), "{:?}", f.safe()); f.step(Ctl { launch: true, ..Default::default() }, 0.02); assert!(f.missiles.iter().any(|m| m.by == Some(0) && m.enemy)); for i in 0..1200 { let me = &mut f.jets[0]; if turn && i > 60 { me.f = -Vec3::Y; me.r = -Vec3::X } else { me.f = Vec3::Y; me.r = Vec3::X } me.u = Vec3::Z; me.vel = me.f * 240.; me.hp = 1e6; f.step(Ctl { power: 0.7, ..Default::default() }, 1. / 60.) } hits[n] += f.jets[1].dead as u32 } } println!("R-27 hits of 36: guided {}, turned away {}", hits[0], hits[1]); assert!(hits[0] >= 14 && hits[1] == 0);
    }
    /// The PLA's campaign tasks can be won and lost like the others.
    #[test] fn red_campaign_flights_count() {
        use crate::war::War; let mut w = War::new(3, 1); w.side(true); let task = |duty| w.own(duty, w.line(1), true);
        for alone in [true, false] { let mut f = Fight::war(&w, &task(Duty::Defend), None, shore() + 3, loads(2)[0].1, 5); let all = f.goal(); assert!(all.0 == 0 && all.1 >= 2); while !f.done && f.t < 900. { if !alone && f.t > 30. { let ids: Vec<usize> = f.enemies().filter(|i| f.orders[0].jets.contains(i)).collect(); for i in ids { f.lose(i, "", 0) } } f.step(Ctl::default(), 0.1) } assert!(f.done && (f.share(0) < 1.) == alone, "alone {alone}: {} at {} s", f.share(0), f.t) }
        let mut f = Fight::war(&w, &task(Duty::Support), None, shore() + 3, loads(2)[2].1, 5); for k in f.orders[0].targets.clone() { if f.targets[k].must { f.targets[k].hp = 0. } } f.step(Ctl::default(), 0.1); assert!(f.share(0) == 1. && f.radio.iter().all(|r| !r.1.starts_with("Strike")), "{:?}", f.radio); let mut v = w.clone(); let roc = v.fronts[1].roc; v.settle(&f); assert!(v.fronts[1].roc < roc && v.board.iter().all(|t| t.red) && v.reds == w.reds);
    }
    /// The float carburettor of the Merlin: a push starves it, and a Messerschmitt with its injectors dives away.
    #[test] fn a_pushed_spitfire_coughs() { let run = |kind: usize, pitch: f32| { let mut j = Jet::new(vec3(0., 0., 3000.), 0., 130., AIR[kind].red); (j.kind, j.easy, j.stores, j.fuel) = (kind, true, [0; 15], 200.); let mut low = 1f32; for i in 0..360 { j.step(&Ctl { power: 1., pitch: if i < 120 { pitch } else { 0. }, ..Default::default() }, country(), &[], 1. / 120.); low = low.min(j.spool) } (low, j.spool) };
        for k in [37, 38] { let (low, after) = run(k, -1.); assert!(low < 0.35 && after > 0.6, "{} {low} {after}", AIR[k].name); assert!(run(k, 0.6).0 > 0.6) } for k in [40, 44, 50] { assert!(run(k, -1.).0 > 0.6, "{}", AIR[k].name) } }
    /// The Stuka comes out of its dive by itself once the bomb is gone, and not before.
    #[test] fn the_stuka_pulls_out() { let low = |bombs: u32| { let mut j = Jet::new(vec3(0., 0., 2500.), 0., 120., true); (j.kind, j.easy, j.stores, j.fuel, j.brake) = (42, true, [0; 15], 200., 1.); j.stores[3] = bombs; let a = -1.2f32; j.f = vec3(0., a.cos(), a.sin()); j.u = vec3(0., -a.sin(), a.cos()); j.vel = j.f * 120.; let mut low = 9e9f32; for _ in 0..1800 { if j.step(&Ctl { power: 0.3, brake: 1., ..Default::default() }, country(), &[], 1. / 120.).is_some() { return 0. } low = low.min(j.pos.z) } low }; let free = low(0); assert!((1200. ..2300.).contains(&free) && low(1) < free, "{free} {}", low(1)); }
    /// Rounds leave every barrel at its own place, all barrels run dry together, and wing guns meet ahead of the nose.
    #[test] fn every_gun_fires() { for k in 0..AIR.len() { if AIR[k].rounds == 0. { continue } let mut f = Fight::plan(Mission::Free, false, 5, starts(k).start, loads(k)[0].1, 1).flying(k); f.jets.truncate(1); f.targets.clear(); let s = f.jets[0].stores; let mut j = Jet::new(vec3(0., 0., 5000.), 0., 150., AIR[k].red); (j.kind, j.stores, j.rounds) = (k, s, AIR[k].rounds); f.jets[0] = j; f.master = true; f.weapons(0, &Ctl { gun: true, ..Default::default() }, 0.01);
        let n = guns(k).count(); assert_eq!(f.bullets.len(), n, "{}", AIR[k].name); assert!((f.bullets.iter().map(|b| b.part).sum::<f32>() - 1.).abs() < 1e-3); let j = &f.jets[0]; let wide = |t: f32| f.bullets.iter().map(|b| (b.pos + (b.vel - j.vel) * t - j.pos).dot(j.r).abs()).fold(0., f32::max); if AIR[k].old && ![30, 33, 35, 39, 41, 43, 46, 49, 50, 52, 53].contains(&k) { assert!(n > 1 && wide(0.) > 2. && wide(MEET / 1040.) < 1.6, "{}: {} {}", AIR[k].name, wide(0.), wide(MEET / 1040.)) } } }
    /// The Mitchell keeps to the figures in its handbook, and open bomb doors cost it speed.
    #[test] fn the_mitchell_flies_by_the_book() { let level = |high: f32, power: f32, bay: f32| { let mut j = Jet::new(vec3(150000., -150000., high), 0., 100., false); (j.kind, j.easy, j.fuel, j.stores, j.bay) = (53, true, 1300., [0; 15], bay); for _ in 0..(400 * 60) { let up = ((high - j.pos.z) * 0.1 - j.vel.z) * 0.25; j.doors(1. / 60.); j.step(&Ctl { power, pitch: up.clamp(-0.6, 0.6), ..Default::default() }, country(), &[], 1. / 60.); j.fuel = 1300. } (j.vel.length() * 2.237, j.pos.z - high) };
        let (low, high, open, cruise) = (level(150., 1., 0.), level(4570., 1., 0.), level(150., 1., f32::INFINITY), level(3000., 0.6, 0.));
        let mut j = Jet::new(vec3(150000., -150000., 300.), 0., 75., false); (j.kind, j.easy, j.fuel) = (53, true, 1300.); j.stores = [0; 15]; for _ in 0..(60 * 60) { let slow = (j.vel.length() - 73.) * 0.08; j.step(&Ctl { power: 1., pitch: slow.clamp(-0.5, 0.5), ..Default::default() }, country(), &[], 1. / 60.); } let climb = (j.pos.z - 300.) * 3.281;
        println!("mph: low {low:?}, at 15,000 ft {high:?}, doors open {open:?}, cruise {cruise:?}, climb {climb:.0} ft/min"); assert!((255. ..285.).contains(&low.0) && (268. ..298.).contains(&high.0) && open.0 < low.0 - 6. && (1000. ..1800.).contains(&climb)) }
    /// Bombs from inside wait for the doors, which open by themselves and close again; opened by hand they stay open and nothing waits.
    #[test] fn bombs_wait_for_the_doors() { for make in (0..AIR.len()).filter(|k| Jet { kind: *k, ..Jet::new(Vec3::ZERO, 0., 90., false) }.has_bay()) { crate::land::go(if [31, 32, 53].contains(&make) { "pacific43" } else { "normandy44" }); let load = loads(make).iter().find(|l| l.1[3] > 0 || l.1[12] > 0).unwrap().1; let arm = if load[3] > 0 { Arm::Mk82 } else { Arm::Small };
        for early in [false, true] { let mut f = Fight::plan(Mission::Free, false, 1, starts(make).start, load, 1).flying(make); f.jets.truncate(1); let j = &mut f.jets[0]; (j.ground, j.gear, j.gear_at, j.pos.z, j.vel) = (false, false, 0., 3000., j.f * 95.); f.master = true; f.pick(arm); assert!(f.safe().is_none(), "{:?}", f.safe()); let mut wait = 0.; let c = Ctl { power: 0.7, ..Default::default() };
            if early { f.doors(); for _ in 0..25 { f.step(c, 0.1) } } f.step(Ctl { drop: true, ..c }, 0.02); while f.bombs.is_empty() && wait < 5. { f.step(c, 0.02); wait += 0.02 } assert!(if early { wait < 0.1 } else { (1.8..2.2).contains(&wait) }, "{}: {wait}", AIR[make].name); for _ in 0..60 { f.step(c, 0.1) } assert_eq!(f.jets[0].bay_at, early as u8 as f32, "{}", AIR[make].name); if early { f.doors(); for _ in 0..25 { f.step(c, 0.1) } assert_eq!(f.jets[0].bay_at, 0.) } } } }
    #[test] fn weapons_hit_what_they_aim_at() {
        // a drone 25 degrees off the nose, two miles out: the AIM-9M should turn and take it
        let mut f = Fight::new(Mission::Demo, false, 5); f.jets[0] = Jet::new(vec3(0., 3000., 1900.), 0., 220., false); f.jets[1].pos = vec3(-1450., 6000., 1900.); f.jets[2].pos.y = 15000.; f.pick(Arm::Aim9); f.step(Ctl { power: 0.8, ..Default::default() }, 0.02);
        assert!(f.tone > 0.4, "no tone: {}", f.tone); f.step(Ctl { power: 0.8, launch: true, ..Default::default() }, 0.02); while f.t < 15. { f.step(Ctl { power: 0.8, ..Default::default() }, 1. / 60.) } assert_eq!((f.kills, f.jets[0].stores[1]), (1, 1));
        // fly level at the range and let go when the bomb cross reaches the middle target
        let mut f = Fight::new(Mission::Demo, false, 6); f.jets[0] = Jet::new(vec3(RANGE.0, RANGE.1 - 5000., 500.), 0., 200., false); f.arm = Arm::Mk82; let mut let_go = false;
        while f.t < 50. && f.targets[0].hp > 0. { let drop = !let_go && f.impact().0.y >= RANGE.1; let_go |= drop; f.step(Ctl { power: 0.6, drop, ..Default::default() }, 1. / 60.) } assert!(let_go && f.targets[0].hp <= 0., "bomb missed: {:?}", f.radio);
        // the cannon, from half a mile behind a drone
        let mut f = Fight::new(Mission::Demo, false, 7); f.jets[1].pos = vec3(0., 3000., 1500.); f.jets[1].f = Vec3::Y; f.jets[1].vel = Vec3::Y * 170.; f.jets[1].r = Vec3::X; f.jets[0] = Jet::new(vec3(0., 2300., 1500.), 0., 190., false);
        while f.t < 60. && f.kills == 0 { let c = f.pilot(0, 1); f.step(Ctl { launch: false, ..c }, 1. / 60.) } assert!(f.kills == 1 && f.jets[0].rounds < 575. && f.over.is_none(), "cannon: {} rounds left, {:?}", f.jets[0].rounds, f.over);
        // drones keep to their circle
        let mut f = Fight::new(Mission::Demo, false, 8); for _ in 0..3000 { f.step(Ctl::default(), 0.1) } for i in 1..3 { let p = f.jets[i].pos; assert!(!f.jets[i].dead && (p.x.hypot(p.y - 7000.) - 3000.).abs() < 1200. && (p.z - 1900.).abs() < 400., "drone {i} at {p}") }
    }
    #[test] fn duel_is_a_fair_fight() {
        let (mut won, mut lost, mut open, mut crashed) = (0, 0, 0, 0);
        for s in 0..24u32 {
            let mut f = Fight::new(Mission::Duel, false, s * 104729 + 11); f.jets[1].pos.x += s as f32 * 90. - 1000.;
            while f.over.is_none() && f.doom.is_none() && f.t < 300. { let c = f.pilot(0, 1); f.step(c, 1. / 60.) } if let Some((_, why)) = f.doom { f.over = Some((false, why.into())) }
            match &f.over { Some((true, _)) => won += 1, Some((false, w)) => { lost += 1; if !w.contains("missile") && !w.contains("Shot") { crashed += 1; println!("{w} at {:.0} s", f.t) } } None => open += 1 }
        }
        println!("won {won} lost {lost} unfinished {open} crashed {crashed}"); assert!(won >= 6 && lost >= 2 && crashed <= 3 && open <= 11);
    }
    #[test] fn smart_weapons_find_their_marks() {
        for (arm, near, high) in [(Arm::Gbu12, 6000., 4000.), (Arm::Maverick, 8000., 1500.), (Arm::Harm, 15000., 3000.)] {
            let mut f = Fight::new(Mission::Strike, false, 3); f.jets.truncate(1); let q = f.targets[5].pos; f.jets[0] = Jet::new(q + vec3(300., -near, high), 0., 220., false); f.jets[0].stores = [1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0]; f.jets[0].hp = 1e6; f.master = true; f.pick(arm); while f.mark != Some(5) { f.next_target() }
            let mut shot = false; while f.t < 90. && f.targets[5].hp > 0. { let go = !shot && f.ready() && f.safe().is_none(); shot |= go; f.step(Ctl { power: 0.7, launch: go && !arm.bomb(), drop: go && arm.bomb(), ..Default::default() }, 1. / 60.) } assert!(shot && f.targets[5].hp <= 0. && f.jets[0].stores[arm as usize] == 0, "{arm:?} fired {shot}: {:?}", f.radio);
        }
        // a launcher that has you on its radar is the HARM's first choice, and it stops looking while one is on its way
        let mut f = Fight::new(Mission::Strike, false, 3); f.jets.truncate(1); let q = f.targets[5].pos; f.jets[0] = Jet::new(q + vec3(300., -6000., 2500.), 0., 220., false); f.jets[0].stores[7] = 1; f.jets[0].hp = 1e6; f.master = true; let mut near = Target::new(f.land, q.x, q.y - 1500., Kind::Launcher, false); near.left = 0; near.kind = Kind::Launcher; f.targets.push(near); while f.targets[5].track < 2. { f.step(Ctl { power: 0.7, ..Default::default() }, 0.02); f.targets.last_mut().unwrap().track = 0. } f.pick(Arm::Harm); assert_eq!(f.mark, Some(5)); f.step(Ctl { power: 0.7, launch: true, ..Default::default() }, 0.02); f.step(Ctl::default(), 0.02); assert!(f.targets[5].track == 0. && f.targets[5].hp > 0.);
        // AIM-120 on a fighter that is closing at twenty kilometres
        let mut f = Fight::new(Mission::Intercept, false, 3); f.jets.truncate(2); let p = f.jets[1].pos; f.jets[1].hp = 40.; f.jets[1].f = -Vec3::Y; f.jets[1].r = -Vec3::X; f.jets[1].vel = Vec3::Y * -220.; f.jets[0] = Jet::new(p - Vec3::Y * 19000., 0., 260., false); f.pick(Arm::Aim120); f.master = true; f.step(Ctl::default(), 0.02); assert!(f.ready() && f.safe().is_none());
        f.jets[0].stores[2] = 6; let mut n = 0.; while f.t < 80. && f.kills == 0 { let launch = f.t > n; if launch { n += 8. } f.step(Ctl { power: 0.7, launch, ..Default::default() }, 1. / 60.) } assert_eq!(f.kills, 1, "AIM-120s left: {}", f.jets[0].stores[2]);
    }
    #[test] fn the_tanker_fills_you_up() {
        let mut f = Fight::new(Mission::Tanker, false, 3); let k = &f.tankers[0]; let p = k.basket - k.f * 250. - Vec3::Z * 12. + k.r * 10.; f.jets[0].pos = p; f.jets[0].vel = k.vel(); f.jets[0].probe = true; f.hold_height(); f.hold_heading(); f.hold_speed(); assert!(f.hold.height.is_some() && f.hold.heading.is_some());
        let mut power = 0.6; let mut first = 0.; while f.t < 400. && f.over.is_none() { let mut c = Ctl { power, ..Default::default() }; f.assist(&mut c); power = c.power; f.step(c, 1. / 60.); if f.tankers[0].linked && first == 0. { first = f.t } } println!("basket caught after {first:.0} s, full after {:.0} s", f.t); assert_eq!(f.over, Some((true, "Tanks full.".into())), "{:.0} kg", f.jets[0].fuel);
    }
    #[test] fn big_missions_are_winnable() {
        // two Mavericks sink a landing ship under way
        let mut f = Fight::new(Mission::Fleet, false, 3); f.targets.truncate(1); let q = f.targets[0].pos; f.jets[0] = Jet::new(q + vec3(0., -9000., 1200.), 0., 210., false); f.jets[0].stores[6] = 2; f.master = true; f.pick(Arm::Maverick); while f.t < 70. && f.targets[0].hp > 0. { let launch = f.ready() && f.safe().is_none(); f.step(Ctl { power: 0.5, launch, ..Default::default() }, 1. / 60.) } assert!(f.targets[0].hp <= 0. && q.distance(f.targets[0].pos) > 100., "ship has {}", f.targets[0].hp);
        // a computer pilot against three J-11s
        let wins = [(0, 0..24u32), (1, 0..24), (2, 0..48), (2, 48..96)].map(|(level, seeds)| std::thread::spawn(move || { let mut won = 0; for seed in seeds {
            let mut f = Fight::plan(Mission::Intercept, false, seed * 7919 + 5, 1, LOADS[1].1, level); let p = f.jets[1].pos; f.jets[0] = Jet { stores: LOADS[1].1, fuel: TANK, ..Jet::new(p + vec3(28000., seed as f32 * 900. - 5000., 1000.), -1.57, 240., false) };
            while f.over.is_none() && f.t < 500. && f.goal().0 < 3 { let me = f.jets[0].pos; let foe = f.enemies().min_by(|a, b| f.jets[*a].pos.distance(me).total_cmp(&f.jets[*b].pos.distance(me))).unwrap(); if f.on_radar(foe) { f.lock = Some(foe) } f.arm = if f.jets[0].stores[2] > 0 && f.jets[foe].pos.distance(me) > 5000. { Arm::Aim120 } else { Arm::Aim9 }; f.mode = Mode::Air; let mut c = f.pilot(0, foe); if f.arm == Arm::Aim120 { c.launch = f.ready() && !f.missiles.iter().any(|m| !m.enemy && m.target == f.lock) } f.step(c, 1. / 60.) }
            won += (f.goal().0 == 3) as i32;
        } won })).map(|t| t.join().unwrap()); let ace = wins[2] + wins[3]; println!("intercepts won: trainee {} of 24, regular {} of 24, ace {ace} of 96", wins[0], wins[1]); assert!(wins[0] >= 12 && wins[1] >= 10 && (10..60).contains(&ace));      // one in five for the ace: 24 flights gave anything from 0 to 8
    }
    /// Fly a pass at the carrier; returns the fight once it has stopped, crashed or flown on.
    fn pass(hook: bool) -> Fight { pass_in(0, 72., hook) }
    fn pass_in(kind: usize, v: f32, hook: bool) -> Fight {
        let mut f = Fight::new(Mission::Boat, false, 3); f.flew = true; let d = f.decks[0].landing().to_radians(); let from = f.decks[0].touchdown() - vec3(d.sin(), d.cos(), 0.) * 4000. + Vec3::Z * 245.; let mut j = Jet::new(from, d, v + 2., false); j.kind = kind; j.gear = true; j.gear_at = 1.; j.hook = hook; j.fuel = if kind == 0 { 2000. } else { j.full() * 0.5 }; j.stores = [0; 15]; f.jets[0] = j; f.way = 2;
        let slow = 59. / (v - 13.); while f.t < 90. * slow && f.over.is_none() && !(f.jets[0].pos.z > 60. && f.t > 75. * slow) {
            let (out, side, up) = f.pad().unwrap().off(f.jets[0].pos); let j = &f.jets[0]; let base = f.decks[0].vel(); let c = if j.ground { Ctl { power: if j.wire.is_some() || j.trap > 0 { 0. } else { 1. }, ..Default::default() } } else if out < -60. { Ctl { power: 1., ..level(j, 0.1, f.decks[0].landing()) } }
                else { let slope = -(3.5f32 + (up * 1.5).clamp(-3., 3.)).to_radians() * (j.vel - base).length() / j.speed(); let lead = (base.dot(j.r) / j.speed()).asin().to_degrees(); Ctl { power: (0.55 + (v - j.speed()) * 0.06).clamp(0., 0.95), ..level(j, slope, f.decks[0].landing() + lead - side * 2.5) } }; f.step(c, 1. / 60.);
        } f
    }
    /// The straight deck of 1943 takes every carrier type back, slowly.
    #[test] fn the_straight_deck_takes_them_back() { crate::land::go("pacific43"); for (k, v) in [(28, 46.), (29, 44.), (30, 43.), (31, 45.), (32, 42.)] { let f = pass_in(k, v, true); assert!(f.over == Some((true, "Safe on deck.".into())), "{}: {:?} at {} from the deck, {} kt", AIR[k].name, f.over, f.decks[0].local(f.jets[0].pos), f.jets[0].speed() * KT) } }
    #[test] fn carrier_launches_traps_and_bolters() {
        // the parked jet stays put on a moving ship until the shot, which flies it away
        for k in 0..2 { let mut f = Fight::plan(Mission::Boat, false, 1, here().homes + k, LOADS[1].1, 1).lined_up(); for _ in 0..3000 { f.step(Ctl { power: 1., ..Default::default() }, 1. / 60.) } let q = f.decks[k].local(f.jets[0].pos); assert!(f.over.is_none() && q.distance(f.decks[0].cats()[0]) < 0.1, "slid to {q}");
            for _ in 0..600 { f.step(Ctl { power: 1., cat: true, ..Default::default() }, 1. / 60.) } assert!(f.over.is_none() && !f.jets[0].ground && f.jets[0].pos.z > crate::deck::HIGH - 6., "shot {:?} at {} m", f.over, f.jets[0].pos.z) }
        let f = pass(true); println!("trap: {:?}", f.radio.iter().map(|r| &r.1).collect::<Vec<_>>()); assert_eq!(f.over, Some((true, "Safe on deck.".into()))); assert!(f.landing.unwrap().1 >= 60);
        let f = pass(false); assert!(f.over.is_none() && f.jets[0].pos.z > 60. && f.landing.is_none(), "bolter: {:?} at {}", f.over, f.jets[0].pos);
    }
}

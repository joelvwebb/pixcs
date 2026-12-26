//! What each aircraft looks like from outside: its parts, its flames and the place of everything that hangs under it. One row per aircraft, in the order of sim::AIR.
//! Places are metres forward, right and up from the middle of the jet; art/f18.py, f104.py, red.py and fleet.py draw the parts.
use crate::sim::{self, Load};
use macroquad::prelude::*;

/// The middle of a station (its twin is mirrored) and the step to the next thing on the same side: forward and right.
struct At(f32, f32, f32, f32, f32);
pub struct Look { pub body: &'static str, pub gear: &'static str, pub brake: (&'static str, Vec3), /// Right, forward, up and thickness; the flame model starts 7.3 m behind the middle.
    pub flames: &'static [(f32, f32, f32, f32)], pub hook: Option<(Vec3, Vec3)>, hang: &'static [At] }
const fn look(body: &'static str, gear: &'static str, brake: (&'static str, Vec3), flames: &'static [(f32, f32, f32, f32)], hook: Option<(Vec3, Vec3)>, hang: &'static [At]) -> Look { Look { body, gear, brake, flames, hook, hang } }
const Z: Vec3 = Vec3::ZERO;
const fn hook(x: f32, z: f32) -> Option<(Vec3, Vec3)> { Some((vec3(x, 0., z), vec3(x - 2.3, 0., -1.9))) }
const FLANKER: &[At] = &[At(-2.6, 7.3, 0.1, 0., 0.), At(-1.6, 6.1, -0.35, 0., 0.), At(-0.6, 4.7, -0.4, 0., 0.6), At(0.6, 1.25, -1.35, 0., 0.), At(1.2, 0., -0.75, -4.2, 0.)];
pub const LOOKS: [Look; 53] = [
    look("f18", "gear", ("brake", Z), &[(0.62, 0., 0.02, 1.), (-0.62, 0., 0.02, 1.)], hook(-5.5, -0.6), &[At(-1.2, 5.84, 0.15, 0., 0.), At(-0.8, 4.55, -0.4, 0., 0.5), At(-0.7, 2.95, -0.55, 0., 0.6), At(-2.4, 1.42, -0.62, 0., 0.), At(0.2, 0., -1.2, 0., 0.7)]),
    look("f104", "gear104", ("brake", vec3(-1.6, 0., -0.15)), &[(0., 0., 0.1, 1.15)], None, &[At(-1.5, 3.42, -0.48, 0., 0.), At(-1.2, 1.9, -0.95, 0., 0.), At(0.3, 0., -0.82, 0., 0.68)]),
    look("j11", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.2), (-1.25, -1.4, -0.1, 1.2)], None, FLANKER),
    look("f21", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.15)], None, &[At(-0.9, 2.9, -0.5, 0., 0.), At(-0.9, 2., -0.55, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
    look("f16", "gear16", ("brake", vec3(-1.4, 0., -0.1)), &[(0., 0.2, 0.04, 1.2)], None, &[At(-1.6, 4.9, 0.08, 0., 0.), At(-1.6, 3.9, -0.25, 0., 0.), At(-1.1, 3., -0.4, 0., 0.5), At(-0.6, 1.85, -0.45, 0., 0.45), At(0.3, 0., -1.4, 0., 0.)]),
    look("f14", "gear14", ("brake", vec3(-1.6, 0., -0.4)), &[(1.4, -0.9, -0.04, 1.2), (-1.4, -0.9, -0.04, 1.2)], hook(-7.4, -0.3), &[At(-0.4, 2.85, -0.1, 0., 0.), At(-0.2, 2.4, -0.45, 0., 0.), At(2.2, 0.45, -0.65, 0., 0.), At(-2.2, 0.45, -0.55, 0., 0.), At(0.8, 1.45, -1.05, 0., 0.)]),
    look("f15", "gear15", ("brakej11", vec3(1.2, 0., 0.)), &[(0.7, -1.3, 0.02, 1.2), (-0.7, -1.3, 0.02, 1.2)], None, &[At(-0.9, 3.37, -0.15, 0., 0.), At(-0.9, 2.53, -0.15, 0., 0.), At(1.4, 1.55, -0.85, -4., 0.), At(-0.6, 2.95, -0.4, 0., 0.), At(0., 0., -0.8, 0., 0.)]),
    look("mig29", "gear29", ("brake", vec3(-0.8, 0., -0.2)), &[(1.06, -0.2, -0.08, 1.1), (-1.06, -0.2, -0.08, 1.1)], None, &[At(-1.9, 4.6, -0.25, 0., 0.), At(-1.3, 3.75, -0.3, 0., 0.), At(-0.7, 2.9, -0.4, 0., 0.), At(-0.5, 0., -0.7, 0., 0.)]),
    look("jf17", "gear17", ("brake", vec3(-0.8, 0., -0.1)), &[(0., 0.3, 0.06, 1.1)], None, &[At(-1.9, 4.6, 0.1, 0., 0.), At(-1.1, 3., -0.2, 0., 0.5), At(-0.6, 1.95, -0.35, 0., 0.), At(0., 0., -0.85, 0., 0.5)]),
    look("su33", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.2), (-1.25, -1.4, -0.1, 1.2)], hook(-7.6, -0.2), FLANKER),
    look("f4", "gear4", ("brake", vec3(-1., 0., 0.)), &[(0.68, 1.2, -0.44, 1.1), (-0.68, 1.2, -0.44, 1.1)], None, &[At(-1.7, 4., -0.85, 0., 0.38), At(-0.4, 2.3, -0.95, 0., 0.42), At(2.2, 0.75, -0.85, -4.4, 0.), At(0., 0., -1., 0., 0.42)]),
    look("a4", "geara4", ("brake", vec3(1., 0., -0.1)), &[], hook(-3.6, -0.2), &[At(-0.9, 2.9, -0.65, 0., 0.), At(-0.3, 1.75, -0.8, 0., 0.38), At(0., 0., -0.8, 0., 0.42)]),
    look("mig19", "gear19", ("brake", vec3(-0.8, 0., -0.2)), &[(0.36, 0.6, 0.04, 0.9), (-0.36, 0.6, 0.04, 0.9)], None, &[At(-1.6, 3.1, -0.5, 0., 0.), At(-1.2, 1.75, -0.6, 0., 0.)]),
    look("a6", "geara6", ("brake", vec3(-3., 0., -0.1)), &[], hook(-6.6, -0.1), &[At(-0.6, 4.9, -0.65, 0., 0.4), At(0.2, 3.1, -0.75, 0., 0.4), At(0.2, 0., -1.15, 0., 0.42)]),
    look("mig23", "gear23", ("brake", vec3(-1.4, 0., 0.)), &[(0., -0.7, 0.05, 1.25)], None, &[At(0.2, 1.75, 0.05, 0., 0.), At(-0.2, 0.75, -0.85, 0., 0.42), At(0.2, 0., -1.05, 0., 0.)]),
    look("mig31", "gear31", ("brakej11", vec3(1., 0., 0.)), &[(1., -2.7, 0., 1.5), (-1., -2.7, 0., 1.5)], None, &[At(-1.9, 5.3, 0., 0., 0.42), At(-1.2, 3.6, -0.05, 0., 0.42), At(2.4, 0.45, -1.05, 0., 0.), At(-2., 0.45, -1.05, 0., 0.)]),
    look("a7", "geara7", ("brake", vec3(1., 0., -0.5)), &[], hook(-5.2, -0.4), &[At(1.4, 1.1, -0.05, 0., 0.), At(-1.4, 4.7, 0.05, 0., 0.42), At(-1., 3.4, 0.1, 0., 0.4), At(-0.6, 2.05, 0.1, 0., 0.42)]),
    look("f105", "gear105", ("brake", vec3(-1.6, 0., 0.)), &[(0., -2., 0.14, 1.35)], None, &[At(-1.9, 3.9, -0.4, 0., 0.), At(-0.6, 1.9, -0.45, 0., 0.42), At(0.6, 0., -1.12, 0., 0.42)]),
    look("f100", "gear100", ("brake", vec3(0.4, 0., -1.2)), &[(0., -0.4, 0.2, 1.1)], None, &[At(-1.6, 4.5, -0.75, 0., 0.), At(-0.7, 3.1, -0.78, 0., 0.), At(0.1, 1.35, -0.85, 0., 0.42)]),
    look("a1", "geara1", ("brake", vec3(-1.4, 0., -0.1)), &[], hook(-4.2, 0.), &[At(0.4, 4.6, -0.62, 0., 0.62), At(0.3, 1.5, -0.95, 0., 0.), At(0.2, 0., -1.12, 0., 0.)]),
    look("f4c", "gear4", ("brake", vec3(-1., 0., 0.)), &[(0.68, 1.2, -0.44, 1.1), (-0.68, 1.2, -0.44, 1.1)], None, &[At(-1.7, 4., -0.85, 0., 0.38), At(-0.4, 2.3, -0.95, 0., 0.42), At(2.2, 0.75, -0.85, -4.4, 0.), At(0., 0., -1., 0., 0.42)]),
    look("a6a", "geara6a", ("brake", vec3(-3., 0., -0.1)), &[], hook(-6.6, -0.1), &[At(-0.6, 4.9, -0.65, 0., 0.4), At(0.2, 3.1, -0.75, 0., 0.4), At(0.2, 0., -1.15, 0., 0.42)]),
    look("mig21pf", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.15)], None, &[At(-0.9, 2.2, -0.52, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
    look("mig21mf", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.15)], None, &[At(-0.9, 2.9, -0.5, 0., 0.), At(-0.9, 2., -0.55, 0., 0.), At(-0.4, 0., -1.15, 0., 0.)]),
    look("mig19s", "gear19", ("brake", vec3(-0.8, 0., -0.2)), &[(0.36, 0.6, 0.04, 0.9), (-0.36, 0.6, 0.04, 0.9)], None, &[At(-1.6, 3.1, -0.5, 0., 0.), At(-1.2, 1.75, -0.6, 0., 0.)]),
    look("mig17", "gearmig17", ("brake", vec3(0.2, 0., -0.1)), &[(0., 1.6, 0.14, 0.7)], None, &[At(-1.1, 2.9, -0.5, 0., 0.)]),
    look("f104c", "gear104", ("brake", vec3(-1.6, 0., -0.15)), &[(0., 0., 0.1, 1.15)], None, &[At(-1.5, 3.42, -0.48, 0., 0.), At(-1.2, 1.9, -0.95, 0., 0.), At(0.3, 0., -0.82, 0., 0.68)]),
    look("f4u", "gearf4u", ("gearf4u", Z), &[], None, &[At(0.3, 0., -0.95, 0., 0.)]),
    look("f6f", "gearf6f", ("", Z), &[], hook(-5.2, -0.1), &[At(0.2, 0., -1.08, 0., 0.), At(0.3, 1.2, -1.04, 0., 0.)]),
    look("f4f", "gearf4f", ("", Z), &[], hook(-4.4, 0.), &[At(0.4, 1.6, -0.22, 0., 0.), At(0.3, 3.2, -0.04, 0., 0.)]),
    look("sbd", "gearsbd", ("brakesbd", Z), &[], hook(-4., -0.3), &[At(0.4, 0., -0.96, 0., 0.), At(0.3, 3.1, -0.67, 0., 0.)]),
    look("sb2c", "gearsb2c", ("brakesb2c", Z), &[], hook(-5.2, -0.2), &[At(0.4, 0., -0.55, 0., 0.42), At(0.4, 3.4, -0.68, 0., 0.)]),
    look("tbf", "geartbf", ("geartbf", Z), &[], hook(-5.6, -0.2), &[At(0.8, 0., -0.7, 0., 0.42), At(0.4, 3.3, -0.46, 0., 0.)]),
    look("p38", "gear38", ("", Z), &[], None, &[At(0.4, 1.3, -0.45, 0., 0.)]),
    look("zero", "gearzero", ("", Z), &[], hook(-3.2, -0.35), &[At(0.2, 0., -0.78, 0., 0.), At(0.2, 3., -0.48, 0., 0.)]),
    look("d3a", "flapsval", ("brakeval", Z), &[], hook(-3.8, -0.4), &[At(0.2, 0., -0.92, 0., 0.), At(0.3, 3.3, -0.68, 0., 0.)]),
    look("b5n", "gearb5n", ("", Z), &[], hook(-4., -0.4), &[At(0.6, 0., -0.88, 0., 0.42)]),
    look("spitfire1", "gearspit", ("", Z), &[], None, &[]), look("hurricane", "gearhurri", ("", Z), &[], None, &[]),
    look("blenheim", "gearblen", ("", Z), &[], None, &[At(0.6, 0., -0.6, 0., 0.36)]),
    look("bf109e", "gear109", ("", Z), &[], None, &[At(0.1, 0., -0.85, 0., 0.36)]),
    look("bf110", "gear110", ("", Z), &[], None, &[At(0.5, 0., -0.75, 0., 0.5), At(0.2, 4.6, -0.2, 0., 0.)]),
    look("ju87", "gearju87", ("brakeju", Z), &[], None, &[At(0.4, 0., -1., 0., 0.), At(-0.1, 4., -0.75, 0., 0.4)]),
    look("ju88", "gearju88", ("", Z), &[], None, &[At(0.6, 0., -0.65, 0., 0.34), At(0.6, 1.45, -0.75, 0., 0.5)]),
    look("spitfire9", "gearspit", ("", Z), &[], None, &[At(0.3, 0., -0.95, 0., 0.)]),
    look("typhoon", "geartyph", ("", Z), &[], None, &[At(0.3, 3.5, -0.62, 0., 0.42)]),
    look("mosquito", "gearmoss", ("", Z), &[], None, &[At(-0.2, 0., -0.75, 0., 0.4), At(0.4, 4.6, -0.1, 0., 0.42)]),
    look("p51d", "gear51", ("", Z), &[], None, &[At(0.3, 2., -0.75, 0., 0.)]),
    look("p47d", "gear47", ("", Z), &[], None, &[At(0.2, 0., -1.15, 0., 0.), At(0.3, 2.4, -0.75, 0., 0.), At(0.3, 4.4, -0.38, 0., 0.42)]),
    look("p38j", "gear38", ("", Z), &[], None, &[At(0.4, 1.3, -0.45, 0., 0.)]),
    look("bf109g", "gear109", ("", Z), &[], None, &[At(0.1, 0., -0.85, 0., 0.)]),
    look("fw190a", "gear190", ("", Z), &[], None, &[At(0.1, 0., -0.95, 0., 0.)]),
    look("fw190f", "gear190", ("", Z), &[], None, &[At(0.1, 0., -0.95, 0., 0.), At(0., 3.5, -0.5, 0., 0.45)])];
/// The propeller: its model, the length of a blade, how far forward it turns, and how far out if there are two.
pub fn props(make: usize) -> (&'static str, f32, f32, f32) {
    let (blade, x, y) = match make { 27 => (2.02, 3.42, 0.), 28 => (2., 3.55, 0.), 29 => (1.49, 3., 0.), 30 => (1.65, 3.25, 0.), 31 => (1.85, 3.55, 0.), 32 => (1.98, 3.85, 0.), 33 => (1.75, 2.7, 2.44), 34 => (1.52, 3., 0.), 35 => (1.6, 3.35, 0.), 36 => (1.6, 3.45, 0.), 37 => (1.63, 2.75, 0.), 38 => (1.7, 2.75, 0.), 39 => (1.64, 3.25, 2.3), 40 => (1.55, 2.7, 0.), 41 => (1.55, 3.15, 2.2), 42 => (1.7, 3.2, 0.), 43 => (1.8, 4.4, 2.75), 44 => (1.64, 3.07, 0.), 45 => (2.13, 3.2, 0.), 46 => (1.83, 3.55, 2.45), 47 => (1.7, 3.05, 0.), 48 => (1.98, 3.45, 0.), 49 => (1.75, 2.9, 2.44), 50 => (1.5, 2.7, 0.), 51 | 52 => (1.65, 2.6, 0.), _ => return ("prop", 2.05, 4.7, 0.) }; (if matches!(make, 44 | 45 | 47 | 48) { "prop4" } else { "prop3" }, blade, x, y)
}
/// Wings that swing: the right and left one, the pivot of the right one, and the sweep spread and folded, in degrees.
pub fn swing(make: usize) -> Option<([&'static str; 2], Vec3, f32, f32)> { match make { 5 => Some((["f14r", "f14l"], vec3(0.1, 2.75, 0.3), 20., 68.)), 14 => Some((["f23r", "f23l"], vec3(0.1, 1.75, 0.45), 16., 72.)), _ => None } }
/// How far such a wing is swept, in degrees. It folds back by itself with speed.
pub fn sweep(make: usize, mach: f32) -> f32 { swing(make).map_or(0., |w| w.2 + (w.3 - w.2) * crate::land::smooth(0.6, 1., mach)) }

/// The choice at each station that comes closest to a load.
pub fn picks(load: &Load, make: usize) -> [usize; 5] {
    let st = sim::stations(make); let mut best = ([0; 5], u32::MAX); let mut p = [0; 5];
    loop {
        let l = sim::hang(&p, make); let off = (0..15).map(|k| if l[k] < load[k] { (load[k] - l[k]) * 3 } else { l[k] - load[k] }).sum(); if off < best.1 { best = (p, off) } if off == 0 { return p }
        let mut i = 0; loop { if i == st.len() { return best.0 } p[i] += 1; if p[i] < st[i].1.len() { break } p[i] = 0; i += 1 }
    }
}
/// Where a station is, on both sides.
pub fn places(make: usize, station: usize) -> Vec<Vec3> { let At(x, y, z, _, _) = LOOKS[make].hang[station]; if y == 0. { vec![vec3(x, 0., z)] } else { vec![vec3(x, y, z), vec3(x, -y, z)] } }
/// Everything still hanging: the row of STORES, the place, and whether it needs a pylon. What hangs furthest out goes first.
pub fn hung(picks: &[usize; 5], left: &Load, make: usize) -> Vec<(usize, Vec3, bool)> {
    let mut all = vec![];
    for (i, (name, fits)) in sim::stations(make).iter().enumerate() {
        let (k, n) = fits[picks[i]]; let At(x, y, z, dx, dy) = LOOKS[make].hang[i]; let n = if k == 9 && !sim::AIR[make].old { 2 } else { n }; let z = if k == 8 { z - 0.15 } else { z };
        for m in 0..n { let at = if y == 0. { let wide = if n > 3 { n / 2 } else { n }; let (row, col) = (m / wide, m % wide); if dx != 0. { vec3(x + dx * m as f32, 0., z) } else { vec3(x - 2.4 * row as f32, (col as f32 - (wide - 1) as f32 / 2.) * dy, z) } } else { let (s, m, each) = (if m % 2 == 0 { 1. } else { -1. }, (m / 2) as f32, (n / 2) as f32); { let wide = if each > 3. && k != 9 { 3. } else { each }; vec3(x + dx * m - 2.4 * (m / wide).floor(), s * (y + dy * (m % wide - (wide - 1.) / 2.)), z) } }; all.push((k, at, y != 0. && (name.to_lowercase().contains("wings") || name.contains("Under the") || name.contains("Gloves") || name.contains("tanks")))) }
    }
    let load = sim::hang(picks, make); let mut skip: [u32; 15] = std::array::from_fn(|k| if k == 9 { let pods = all.iter().filter(|a| a.0 == 9).count() as u32; let each = (load[9] / pods.max(1)).max(1); pods.saturating_sub(left[9].div_ceil(each)) } else { load[k].saturating_sub(left[k]) });
    all.retain(|a| if skip[a.0] > 0 { skip[a.0] -= 1; false } else { true }); all
}

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::AIR;
    #[test] fn every_load_finds_its_place() {
        for make in 0..AIR.len() { assert_eq!(LOOKS[make].hang.len(), sim::stations(make).len(), "{}", AIR[make].name);
            for (name, load) in sim::loads(make) { let p = picks(load, make); assert_eq!(sim::hang(&p, make), *load, "{} {name}", AIR[make].name); let all = hung(&p, load, make); let pods = all.iter().filter(|a| a.0 == 9).count();
                for k in (1..15).filter(|k| *k != 9) { assert_eq!(all.iter().filter(|a| a.0 == k).count() as u32, load[k]) } assert_eq!(pods > 0, load[9] > 0);
                for (i, a) in all.iter().enumerate() { for b in &all[i + 1..] { let d = a.1 - b.1; assert!(d.yz().length() > 0.3 || d.x.abs() > 1.9, "{} {name}: {a:?} and {b:?} are in the same place", AIR[make].name) } }
                assert!(hung(&p, &[0; 15], make).is_empty()) } }
    }
}

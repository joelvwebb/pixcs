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
const FLANKER: &[At] = &[At(-2.6, 7.3, 0.1, 0., 0.), At(-1.6, 6.1, -0.35, 0., 0.), At(-0.6, 4.7, -0.4, 0., 0.6), At(0.6, 1.25, -1.62, 0., 0.), At(1.2, 0., -0.75, -4.2, 0.)];
pub const LOOKS: [Look; 169] = [
    look("f18", "gear", ("brake", Z), &[(0.62, 0., 0.02, 1.), (-0.62, 0., 0.02, 1.)], hook(-5.5, -0.6), &[At(-1.2, 5.84, 0.15, 0., 0.), At(-0.8, 4.55, -0.4, 0., 0.5), At(-0.7, 2.95, -0.55, 0., 0.6), At(-2.4, 1.42, -0.62, 0., 0.), At(0.2, 0., -1.2, 0., 0.7)]),
    look("f104", "gear104", ("brake", vec3(-1.6, 0., -0.15)), &[(0., 0., 0.1, 1.15)], None, &[At(-1.5, 3.42, -0.48, 0., 0.), At(-1.2, 1.9, -0.95, 0., 0.), At(0.3, 0., -0.82, 0., 0.68)]),
    look("j11", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.2), (-1.25, -1.4, -0.1, 1.2)], None, FLANKER),
    look("f21", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.15)], None, &[At(-2.4, 2.6, -0.7, 0., 0.), At(-1.5, 2., -0.72, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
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
    look("mig23", "gear23", ("brake", vec3(-1.4, 0., 0.)), &[(0., -0.7, 0.05, 1.25)], None, &[At(0.2, 1.75, -0.27, 0., 0.), At(-0.2, 0.75, -0.85, 0., 0.42), At(0.2, 0., -1.05, 0., 0.)]),
    look("mig31", "gear31", ("brakej11", vec3(1., 0., 0.)), &[(1., -2.7, 0., 1.5), (-1., -2.7, 0., 1.5)], None, &[At(-1.9, 5.3, 0., 0., 0.42), At(-1.2, 3.6, -0.05, 0., 0.42), At(2.4, 0.45, -1.05, 0., 0.), At(-2., 0.45, -1.05, 0., 0.)]),
    look("a7", "geara7", ("brake", vec3(1., 0., -0.5)), &[], hook(-5.2, -0.4), &[At(1.4, 1.1, -0.05, 0., 0.), At(-1.4, 4.7, 0.05, 0., 0.42), At(-1., 3.4, 0.1, 0., 0.4), At(-0.6, 2.05, 0.1, 0., 0.42)]),
    look("f105", "gear105", ("brake", vec3(-1.6, 0., 0.)), &[(0., -2., 0.14, 1.35)], None, &[At(-1.9, 3.9, -0.4, 0., 0.), At(-0.6, 1.9, -0.45, 0., 0.42), At(0.6, 0., -1.12, 0., 0.42)]),
    look("f100", "gear100", ("brake", vec3(0.4, 0., -1.2)), &[(0., -0.4, 0.2, 1.1)], None, &[At(-1.6, 4.5, -0.75, 0., 0.), At(-0.7, 3.1, -0.78, 0., 0.), At(0.1, 1.35, -0.85, 0., 0.42)]),
    look("a1", "geara1", ("brake", vec3(-1.4, 0., -0.1)), &[], hook(-4.2, 0.), &[At(0.4, 4.74, -0.78, 0., 0.62), At(0.3, 1.5, -0.95, 0., 0.), At(0.2, 0., -1.12, 0., 0.), At(0.6, 6.6, -0.83, 0., 0.)]),
    look("f4c", "gear4", ("brake", vec3(-1., 0., 0.)), &[(0.68, 1.2, -0.44, 1.1), (-0.68, 1.2, -0.44, 1.1)], None, &[At(-1.7, 4., -0.85, 0., 0.38), At(-0.4, 2.3, -0.95, 0., 0.42), At(2.2, 0.75, -0.85, -4.4, 0.), At(0., 0., -1., 0., 0.42)]),
    look("a6a", "geara6a", ("brake", vec3(-3., 0., -0.1)), &[], hook(-6.6, -0.1), &[At(-0.6, 4.9, -0.65, 0., 0.4), At(0.2, 3.1, -0.75, 0., 0.4), At(0.2, 0., -1.15, 0., 0.42)]),
    look("mig21pf", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.15)], None, &[At(-1.8, 2.2, -0.72, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
    look("mig21mf", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.15)], None, &[At(-2.4, 2.6, -0.7, 0., 0.), At(-1.5, 2., -0.72, 0., 0.), At(-0.4, 0., -1.15, 0., 0.)]),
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
    look("fw190f", "gear190", ("", Z), &[], None, &[At(0.1, 0., -0.95, 0., 0.), At(0., 3.5, -0.5, 0., 0.45)]),
    look("b25s", "gearb25", ("", Z), &[], None, &[At(-0.3, 0., -0.6, 0., 0.4)]),
    look("f14a", "gear14", ("brake", vec3(-1.6, 0., -0.4)), &[(1.4, -0.9, -0.04, 1.2), (-1.4, -0.9, -0.04, 1.2)], hook(-7.4, -0.3), &[At(-0.4, 2.85, -0.1, 0., 0.), At(-0.2, 2.4, -0.45, 0., 0.), At(2.2, 0.45, -0.65, 0., 0.), At(-2.2, 0.45, -0.55, 0., 0.), At(0.8, 1.45, -1.05, 0., 0.)]),
    look("f4j", "gear4", ("brake", vec3(-1., 0., 0.)), &[(0.68, 1.2, -0.44, 1.1), (-0.68, 1.2, -0.44, 1.1)], hook(-5.9, -0.5), &[At(-1.7, 4., -0.85, 0., 0.38), At(-0.4, 2.3, -0.95, 0., 0.42), At(2.2, 0.75, -0.85, -4.4, 0.), At(0., 0., -1., 0., 0.42)]),
    look("f111", "gear111", ("brake", vec3(0., 0., -0.2)), &[(0.78, -2.3, -0.1, 1.25), (-0.78, -2.3, -0.1, 1.25)], None, &[At(-0.6, 5.6, 0.1, 0., 0.42), At(-0.2, 3.9, 0.15, 0., 0.42)]),
    look("f5", "gear5", ("brake", vec3(-0.4, 0., -0.1)), &[(0.3, 0.8, 0.04, 0.7), (-0.3, 0.8, 0.04, 0.7)], None, &[At(-1.2, 3.85, -0.36, 0., 0.), At(-0.9, 2.8, -0.75, 0., 0.), At(-0.7, 1.8, -0.8, 0., 0.), At(0., 0., -0.85, 0., 0.)]),
    look("voodoo", "gear101", ("brake", vec3(-2.6, 0., 0.)), &[(0.56, 1.2, -0.18, 1.1), (-0.56, 1.2, -0.18, 1.1)], None, &[At(2.6, 0.32, -0.95, 0., 0.), At(4.8, 0.32, -0.9, 0., 0.), At(-0.6, 0.95, -1.1, 0., 0.)]),
    look("draken", "gear35", ("brake", vec3(-1.4, 0., 0.)), &[(0., -0.2, 0.1, 1.15)], None, &[At(-1.6, 2.6, -0.4, 0., 0.), At(0.6, 1.15, -0.8, 0., 0.), At(-2., 0.42, -0.95, 0., 0.)]),
    look("viggen", "gear37", ("brake", vec3(-1.2, 0., 0.)), &[(0., -0.4, 0.14, 1.5)], None, &[At(-3., 4., -0.75, 0., 0.), At(-1.8, 2.6, -0.95, 0., 0.42), At(1.8, 1.25, -1.05, 0., 0.42), At(0., 0., -1.15, 0., 0.)]),
    look("f13", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.1)], None, &[At(-0.9, 2.4, -0.5, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
    look("mig25", "gear25", ("brakej11", vec3(1., 0., 0.)), &[(0.88, -2.1, 0.1, 1.5), (-0.88, -2.1, 0.1, 1.5)], None, &[At(-2., 5.2, -0.25, 0., 0.), At(-1., 3.7, -0.2, 0., 0.)]),
    look("su15", "gear15s", ("brake", vec3(-1.6, 0., 0.)), &[(0.4, -1.4, 0.08, 0.95), (-0.4, -1.4, 0.08, 0.95)], None, &[At(-2.7, 2.85, -0.9, 0., 0.), At(-0.9, 2., -0.9, 0., 0.)]),
    look("su24", "gear24", ("brake", vec3(0., 0., -0.2)), &[(0.74, -1.5, 0.1, 1.25), (-0.74, -1.5, 0.1, 1.25)], None, &[At(-0.6, 4.3, -0.32, 0., 0.42), At(0.4, 2.3, -0.26, 0., 0.42), At(-0.8, 0., -1.1, 0., 0.42)]),
    look("su17", "gear17s", ("brake", vec3(-0.6, 0., 0.)), &[(0., -1.1, 0.1, 1.3)], None, &[At(-0.6, 2.9, -0.65, 0., 0.), At(0.2, 1.75, -0.7, 0., 0.42), At(0., 0., -1.05, 0., 0.42)]),
    look("bis21", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.2)], None, &[At(-2.4, 2.6, -0.7, 0., 0.), At(-1.5, 2., -0.72, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
    look("f22", "gear22", ("brake", vec3(-1., 0., -0.1)), &[(0.74, 0.4, -0.02, 1.0), (-0.74, 0.4, -0.02, 1.0)], None, &[At(1.0, 0.0, -0.5, 0.0, 0.0), At(0.6, 0.62, -0.4, 0.0, 0.0), At(2.2, 1.6, -0.1, 0.0, 0.0), At(-0.8, 3.6, -0.35, 0.0, 0.5)]),
    look("f35a", "gear35x", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.95, -0.2, 1.3)], None, &[At(0.6, 0.0, -0.6, 0.0, 0.0), At(-0.2, 0.72, -0.5, 0.0, 0.0), At(-0.9, 4.3, -0.3, 0.0, 0.0), At(-0.6, 2.8, -0.4, 0.0, 0.5)]),
    look("f35b", "gear35x", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.95, -0.2, 1.3)], None, &[At(0.6, 0.0, -0.6, 0.0, 0.0), At(-0.2, 0.72, -0.5, 0.0, 0.0), At(-0.9, 4.3, -0.3, 0.0, 0.0), At(-0.6, 2.8, -0.4, 0.0, 0.5)]),
    look("f35c", "gear35x", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.95, -0.2, 1.3)], hook(-4.4, -0.8), &[At(0.6, 0.0, -0.6, 0.0, 0.0), At(-0.2, 0.72, -0.5, 0.0, 0.0), At(-0.9, 5.0, -0.3, 0.0, 0.0), At(-0.6, 3.0, -0.4, 0.0, 0.5)]),
    look("f18e", "gear18e", ("brake", vec3(-1., 0., -0.1)), &[(0.5, -0.55, 0.02, 0.95), (-0.5, -0.55, 0.02, 0.95)], hook(-6., -0.6), &[At(-1.4, 6.55, 0.12, 0.0, 0.0), At(-0.9, 5.2, -0.25, 0.0, 0.0), At(-0.7, 3.4, -0.4, 0.0, 0.55), At(-2.2, 1.4, -0.7, 0.0, 0.0), At(0.2, 0.0, -1.2, 0.0, 0.0)]),
    look("f18f", "gear18e", ("brake", vec3(-1., 0., -0.1)), &[(0.5, -0.55, 0.02, 0.95), (-0.5, -0.55, 0.02, 0.95)], hook(-6., -0.6), &[At(-1.4, 6.55, 0.12, 0.0, 0.0), At(-0.9, 5.2, -0.25, 0.0, 0.0), At(-0.7, 3.4, -0.4, 0.0, 0.55), At(-2.2, 1.4, -0.7, 0.0, 0.0), At(0.2, 0.0, -1.2, 0.0, 0.0)]),
    look("f16v", "gear16", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.2, 0.04, 1.2)], None, &[At(-1.6, 4.9, 0.08, 0.0, 0.0), At(-1.6, 3.9, -0.25, 0.0, 0.0), At(-1.1, 3.0, -0.4, 0.0, 0.5), At(-0.6, 1.85, -0.45, 0.0, 0.45), At(0.3, 0.0, -1.4, 0.0, 0.0)]),
    look("fck1", "gearfck", ("brake", vec3(-1., 0., -0.1)), &[(0.4, 0.5, 0.04, 0.75), (-0.4, 0.5, 0.04, 0.75)], None, &[At(-1.2, 4.5, 0.1, 0.0, 0.0), At(-0.8, 2.7, -0.25, 0.0, 0.0), At(0.2, 0.0, -0.85, 0.0, 0.5)]),
    look("mirage", "gearmir", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.1, 0.08, 1.2)], None, &[At(-3.6, 3.6, -0.7, 0.0, 0.0), At(-2.2, 2.2, -0.75, 0.0, 0.0), At(1.0, 0.85, -0.85, -4.2, 0.0), At(-0.4, 0.0, -0.95, 0.0, 0.0)]),
    look("av8b", "gearhar", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(-1.0, 4.0, 0.1, 0.0, 0.0), At(-0.6, 3.2, 0.15, 0.0, 0.5), At(-0.4, 1.9, 0.3, 0.0, 0.5)]),
    look("j20", "gear20", ("brake", vec3(-1., 0., -0.1)), &[(0.8, -1.4, -0.02, 1.2), (-0.8, -1.4, -0.02, 1.2)], None, &[At(0.8, 0.0, -0.5, 0.0, 0.0), At(3.2, 1.55, -0.1, 0.0, 0.0), At(-2.0, 3.6, -0.35, 0.0, 0.0)]),
    look("j35ch", "gear35c", ("brake", vec3(-1., 0., -0.1)), &[(0.64, -0.2, -0.02, 1.), (-0.64, -0.2, -0.02, 1.)], hook(-5.4, -0.4), &[At(0.5, 0.0, -0.5, 0.0, 0.0), At(2.4, 1.3, -0.1, 0.0, 0.0), At(-0.6, 3.1, -0.35, 0.0, 0.5)]),
    look("j16", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.2), (-1.25, -1.4, -0.1, 1.2)], None, FLANKER),
    look("j10", "gear10", ("brake", vec3(-1., 0., -0.1)), &[(0., -0.5, 0.04, 1.2)], None, &[At(-2.6, 4.1, -0.45, 0.0, 0.0), At(-2.0, 3.0, -0.5, 0.0, 0.5), At(-1.6, 1.9, -0.55, 0.0, 0.5), At(-0.4, 0.0, -1.2, 0.0, 0.0)]),
    look("j15t", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.2), (-1.25, -1.4, -0.1, 1.2)], hook(-7.6, -0.2), FLANKER),
    look("f18a", "gear", ("brake", vec3(-1., 0., -0.1)), &[(0.62, 0., 0.02, 1.), (-0.62, 0., 0.02, 1.)], hook(-5.5, -0.6), &[At(-1.2, 5.84, 0.15, 0.0, 0.0), At(-0.8, 4.55, -0.4, 0.0, 0.5), At(-0.7, 2.95, -0.55, 0.0, 0.6), At(-2.4, 1.42, -0.62, 0.0, 0.0), At(0.2, 0.0, -1.2, 0.0, 0.7)]),
    look("gripen", "geargrip", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.2, 0.06, 1.1)], None, &[At(-2.6, 4.3, -0.04, 0.0, 0.0), At(-1.8, 3.1, -0.35, 0.0, 0.5), At(-1.0, 2.0, -0.4, 0.0, 0.5), At(1.4, 0.55, -0.85, 0.0, 0.0), At(-0.6, 0.0, -0.95, 0.0, 0.0)]),
    look("f15e", "gear15", ("brakej11", Z), &[(0.7, -1.3, 0.02, 1.2), (-0.7, -1.3, 0.02, 1.2)], None, &[At(-0.9, 3.37, -0.15, 0.0, 0.0), At(-0.9, 2.53, -0.15, 0.0, 0.0), At(1.4, 1.8, -0.95, -4.0, 0.4), At(-0.6, 2.95, -0.4, 0.0, 0.0), At(0.0, 0.0, -0.8, 0.0, 0.5)]),
    look("f16d", "gear16", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.2, 0.04, 1.2)], None, &[At(-1.6, 4.9, 0.08, 0.0, 0.0), At(-1.6, 3.9, -0.25, 0.0, 0.0), At(-1.1, 3.0, -0.4, 0.0, 0.5), At(-0.6, 1.85, -0.45, 0.0, 0.45), At(0.3, 0.0, -1.4, 0.0, 0.0)]),
    look("eurofighter", "gearef", ("brake", vec3(-1., 0., -0.1)), &[(0.46, -0.1, 0.06, 0.85), (-0.46, -0.1, 0.06, 0.85)], None, &[At(-3.0, 4.7, -0.6, 0.0, 0.0), At(-2.2, 3.6, -0.6, 0.0, 0.5), At(-1.4, 2.4, -0.6, 0.0, 0.5), At(1.0, 0.8, -1.05, -4.2, 0.0), At(-0.4, 0.0, -1.25, 0.0, 0.0)]),
    look("rafale", "gearraf", ("brake", vec3(-1., 0., -0.1)), &[(0.46, 0.1, 0.06, 0.85), (-0.46, 0.1, 0.06, 0.85)], None, &[At(-3.0, 5.45, 0.06, 0.0, 0.0), At(-2.4, 3.8, -0.25, 0.0, 0.0), At(-1.6, 2.5, -0.3, 0.0, 0.5), At(-3.0, 0.95, -0.8, 0.0, 0.0), At(0.2, 0.0, -0.85, 0.0, 0.5)]),
    look("tornado", "geartor", ("brake", vec3(-1., 0., -0.1)), &[(0.46, -0.1, 0.06, 0.95), (-0.46, -0.1, 0.06, 0.95)], None, &[At(-0.3, 2.6, -0.26, 0.0, 0.0), At(-0.6, 3.2, -0.05, 0.0, 0.0), At(0.4, 0.78, -0.95, 0.0, 0.42)]),
    look("su35", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.25), (-1.25, -1.4, -0.1, 1.25)], None, FLANKER),
    look("su57", "gear57", ("brake", vec3(-1., 0., -0.1)), &[(1.6, -1.3, -0.02, 1.25), (-1.6, -1.3, -0.02, 1.25)], None, &[At(0.6, 0.0, -0.3, 0.0, 0.0), At(1.2, 0.95, -0.05, 0.0, 0.0), At(-1.4, 4.2, -0.2, 0.0, 0.5)]),
    look("su34", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.2), (-1.25, -1.4, -0.1, 1.2)], None, &[At(-2.6, 7.3, 0.1, 0.0, 0.0), At(-1.6, 6.1, -0.35, 0.0, 0.0), At(-0.6, 4.7, -0.4, 0.0, 0.6), At(0.6, 1.25, -1.35, 0.0, 0.5), At(0.4, 0.0, -0.75, 0.0, 0.42)]),
    look("su30", "gearj11", ("brakej11", Z), &[(1.25, -1.4, -0.1, 1.2), (-1.25, -1.4, -0.1, 1.2)], None, FLANKER),
    look("mig31", "gear31", ("brakej11", Z), &[(1., -2.7, 0., 1.5), (-1., -2.7, 0., 1.5)], None, &[At(-1.9, 5.3, 0.0, 0.0, 0.42), At(-1.2, 3.6, -0.05, 0.0, 0.42), At(2.4, 0.45, -1.05, 0.0, 0.0), At(-2.0, 0.45, -1.05, 0.0, 0.0)]),
    look("shar", "gearhar", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(-0.8, 3.2, 0.0, 0.0, 0.5), At(-0.4, 2.1, 0.1, 0.0, 0.0), At(0.2, 0.0, -0.95, 0.0, 0.0)]),
    look("a4f", "geara4", ("brake", vec3(1., 0., -0.1)), &[], hook(-3.6, -0.2), &[At(-0.9, 2.9, -0.65, 0.0, 0.0), At(-0.3, 1.75, -0.8, 0.0, 0.38), At(0.0, 0.0, -0.8, 0.0, 0.42)]),
    look("a4m", "geara4", ("brake", vec3(1., 0., -0.1)), &[], hook(-3.6, -0.2), &[At(-0.9, 2.9, -0.65, 0.0, 0.0), At(-0.3, 1.75, -0.8, 0.0, 0.38), At(0.0, 0.0, -0.8, 0.0, 0.42)]),
    look("a4k", "geara4", ("brake", vec3(1., 0., -0.1)), &[], None, &[At(-0.9, 2.9, -0.65, 0.0, 0.0), At(-0.3, 1.75, -0.8, 0.0, 0.38), At(0.0, 0.0, -0.8, 0.0, 0.42)]),
    look("a4", "geara4", ("brake", vec3(1., 0., -0.1)), &[], hook(-3.6, -0.2), &[At(-0.3, 1.75, -0.8, 0.0, 0.38), At(0.0, 0.0, -0.8, 0.0, 0.42)]),
    look("f86", "gearf86", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(-0.4, 2.6, -0.62, 0.0, 0.0)]),
    look("f80", "gearf80", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(0.1, 5.8, -0.36, 0.0, 0.0), At(-0.2, 2.2, -0.6, 0.0, 0.5)]),
    look("f84", "gearf84", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(0.05, 5.6, 0.12, 0.0, 0.0), At(0.0, 1.7, -0.5, 0.0, 0.5), At(0.2, 3.0, -0.3, 0.0, 0.45)]),
    look("f9f", "gearnavy", ("brake", vec3(-1., 0., -0.1)), &[], hook(-4.6, -0.3), &[At(0.0, 2.4, -0.3, 0.0, 0.5), At(0.0, 3.6, -0.28, 0.0, 0.5)]),
    look("f2h", "gearnavy", ("brake", vec3(-1., 0., -0.1)), &[], hook(-5.2, -0.1), &[At(0.0, 2.6, -0.3, 0.0, 0.5), At(0.0, 3.9, -0.3, 0.0, 0.5)]),
    look("f51", "gear51", ("", Z), &[], None, &[At(0.3, 2.95, -0.62, 0.0, 0.0), At(0.3, 3.6, -0.5, 0.0, 0.36)]),
    look("f4u4", "gearf4u", ("gearf4u", Z), &[], hook(-5.2, -0.1), &[At(0.6, 0.0, -0.95, 0.0, 0.0), At(0.6, 1.1, -0.98, 0.0, 0.4), At(0.3, 3.4, -1.06, 0.0, 0.4)]),
    look("ad4", "geara1", ("brake", vec3(-1.4, 0., -0.1)), &[], hook(-5.6, -0.1), &[At(0.5, 0.0, -1.1, 0.0, 0.0), At(0.5, 1.9, -0.95, 0.0, 0.5), At(0.4, 5.05, -0.74, 0.0, 0.62)]),
    look("f82", "gear82", ("", Z), &[], None, &[At(0.4, 1.0, -0.85, 0.0, 0.0), At(0.3, 3.6, -0.82, 0.0, 0.4)]),
    look("seafury", "gearfury", ("", Z), &[], hook(-5.6, 0.), &[At(0.3, 2.1, -0.62, 0.0, 0.0), At(0.3, 3.2, -0.45, 0.0, 0.32)]),
    look("meteor", "gearmet", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(0.2, 0.0, -0.85, 0.0, 0.0), At(0.1, 3.6, -0.2, 0.0, 0.33)]),
    look("mig15", "gearmig15", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(-0.6, 2.6, -0.4, 0.0, 0.0)]),
    look("yak9", "gearyak", ("", Z), &[], None, &[At(0.2, 1.8, -0.55, 0.0, 0.0)]),
    look("la11", "gearla", ("", Z), &[], None, &[At(0.2, 1.8, -0.55, 0.0, 0.0)]),
    look("il10", "gearil", ("", Z), &[], None, &[At(0.3, 1.2, -0.75, 0.0, 0.36), At(0.3, 3.4, -0.64, 0.0, 0.35)]),
    look("kf21", "gearkf", ("brake", vec3(-1., 0., -0.1)), &[(0.6, -0.6, 0.06, 0.95), (-0.6, -0.6, 0.06, 0.95)], None, &[At(-1.3, 4.8, -0.2, 0.0, 0.0), At(-1.0, 3.8, -0.25, 0.0, 0.5), At(-0.6, 2.5, -0.3, 0.0, 0.5), At(0.4, 0.42, -0.62, -3.8, 0.0)]),
    look("fa50", "gearfa", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.8, 0.12, 0.95)], None, &[At(-1.3, 4.66, 0.1, 0.0, 0.0), At(-0.8, 3.2, -0.2, 0.0, 0.4), At(-0.5, 2.0, -0.25, 0.0, 0.5), At(0.2, 0.0, -0.75, 0.0, 0.0)]),
    look("su25", "gear25", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(-0.4, 5.8, -0.18, 0.0, 0.0), At(-0.2, 4.4, -0.12, 0.0, 0.5), At(-0.1, 3.1, -0.06, 0.0, 0.5), At(0.0, 2.2, 0.0, 0.0, 0.4)]),
    look("b17", "gearb17", ("", Z), &[], None, &[At(2.3, 0., -0.4, -0.55, 0.42)]), look("lancaster", "gearlanc", ("", Z), &[], None, &[At(2.3, 0., -0.4, -0.75, 0.42)]), look("halifax", "gearhali", ("", Z), &[], None, &[At(2.8, 0., -0.4, -0.7, 0.42), At(0.4, 1.9, -0.3, 0., 0.45)]),
    look("b24", "gearb24", ("", Z), &[], None, &[At(1.8, 0., -0.5, -0.55, 0.42)]), look("he111", "gearhe", ("", Z), &[], None, &[At(2.9, 0., -0.35, -0.3, 0.3)]), look("do17", "geardo", ("", Z), &[], None, &[At(0., 0., -0.2, -0.3, 0.2)]),
    look("me262", "gear262", ("", Z), &[], None, &[At(2.4, 0.42, -0.82, 0., 0.), At(0.3, 3.6, -0.47, 0., 0.09)]), look("me163", "gear163", ("", Z), &[(0., 4.05, 0.02, 0.42)], None, &[]), look("he162", "gear162", ("", Z), &[], None, &[]), look("ar234", "gear234", ("", Z), &[], None, &[At(0.2, 0., -0.95, 0., 0.), At(0.1, 2.55, -0.78, 0., 0.)]),
    look("fw190d", "gear190d", ("", Z), &[], None, &[At(0.1, 0., -0.95, 0., 0.)]), look("bf109k", "gear109", ("", Z), &[], None, &[At(0.1, 0., -0.85, 0., 0.)]), look("tempest", "geartemp", ("", Z), &[], None, &[At(0.2, 3.3, -0.62, 0., 0.)]), look("spitfire14", "gearspit", ("", Z), &[], None, &[At(0.3, 0., -0.95, 0., 0.)]), look("meteor3", "gearmet3", ("", Z), &[], None, &[At(0.2, 0., -0.85, 0., 0.)]),
    // the Gulf War
    look("a10", "geara10", ("", Z), &[], None, &[At(-0.3, 5.9, -0.32, 0., 0.45), At(-0.3, 4.7, -0.45, 0., 0.45), At(-0.2, 3.7, -0.56, 0., 0.45), At(0., 1.5, -0.95, 0., 0.45)]), look("f117", "gear117", ("", Z), &[], None, &[At(0., 0.45, -0.5, 0., 0.)]), look("miragef1", "gearf1", ("brake", vec3(0., 0., 0.)), &[(0., -0.2, 0.1, 1.15)], None, &[At(-1.6, 4.28, 0.4, 0., 0.), At(-1.2, 3.1, 0.2, 0., 0.42), At(-0.8, 1.9, 0.1, 0., 0.42), At(0.2, 0., -0.7, 0., 0.42)]),
    look("av8b91", "gearhar", ("", Z), &[], None, &[At(-1.0, 4.0, 0.1, 0., 0.), At(-0.6, 3.2, 0.15, 0., 0.5), At(-0.4, 1.9, 0.3, 0., 0.5)]), look("f4g", "gear4", ("brake", vec3(-1., 0., 0.)), &[(0.68, 1.2, -0.44, 1.1), (-0.68, 1.2, -0.44, 1.1)], None, &[At(-1.7, 4., -0.85, 0., 0.38), At(-0.4, 2.3, -0.95, 0., 0.42), At(2.2, 0.75, -0.85, -4.4, 0.), At(0., 0., -1., 0., 0.42)]), look("f111f", "gear111", ("brake", vec3(0., 0., -0.2)), &[(0.78, -2.3, -0.1, 1.25), (-0.78, -2.3, -0.1, 1.25)], None, &[At(-0.6, 5.6, 0.1, 0., 0.42), At(-0.2, 3.9, 0.15, 0., 0.42)]), look("tornado", "geartor", ("brake", vec3(-1., 0., -0.1)), &[(0.46, -0.1, 0.06, 0.95), (-0.46, -0.1, 0.06, 0.95)], None, &[At(-0.3, 2.6, -0.26, 0.0, 0.0), At(-0.6, 3.2, -0.05, 0.0, 0.0), At(0.4, 0.78, -0.95, 0.0, 0.42)]),
    look("gr3", "gearhar", ("brake", vec3(-1., 0., -0.1)), &[], None, &[At(-0.8, 3.2, 0., 0., 0.5), At(-0.4, 2.1, 0.1, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
    look("etendard", "gearsem", ("brake", vec3(0., 0., -0.1)), &[], hook(-5.6, -0.4), &[At(-1.8, 3.3, -0.35, 0., 0.45), At(-0.7, 2.1, -0.5, 0., 0.), At(-0.7, -2.1, -0.5, 0., 0.), At(0., 0., -0.85, 0., 0.42)]),
    look("dagger", "geardelta", ("brake", vec3(0., 0., 0.)), &[(0., 0.1, 0.1, 1.1)], None, &[At(-3.3, 3.2, -0.55, 0., 0.), At(-2.2, 2.1, -0.65, 0., 0.42), At(-0.6, 0., -0.85, 0., 0.42)]),
    look("mirage3", "geardelta", ("brake", vec3(0., 0., 0.)), &[(0., 0.1, 0.1, 1.1)], None, &[At(-3.3, 3.2, -0.55, 0., 0.), At(-2.2, 2.1, -0.65, 0., 0.42), At(-0.6, 0., -0.85, 0., 0.42)]),
    look("pucara", "gearpucara", ("", Z), &[], None, &[At(0.1, 3.7, -0.55, 0., 0.4), At(0.2, 0., -0.85, 0., 0.42)]),
    look("a4b", "geara4", ("brake", vec3(1., 0., -0.1)), &[], None, &[At(-0.3, 1.75, -0.8, 0., 0.38), At(0., 0., -0.8, 0., 0.42)]),
    look("tbd", "geartbd", ("", Z), &[], hook(-4.6, -0.2), &[At(0.3, 0., -0.95, 0., 0.42), At(0.2, 3.4, -0.7, 0., 0.5)]),
    look("f2a", "gearf2a", ("", Z), &[], hook(-3.8, -0.1), &[At(0.2, 3., -0.3, 0., 0.)]),
    look("sbd3", "gearsbd", ("brakesbd", Z), &[], hook(-4., -0.3), &[At(0.4, 0., -0.96, 0., 0.), At(0.3, 3.1, -0.67, 0., 0.)]),
    look("zero21", "gearzero", ("", Z), &[], hook(-3.2, -0.35), &[At(0.2, 0., -0.78, 0., 0.), At(0.2, 3., -0.48, 0., 0.)]),
    look("d3a1", "flapsval", ("brakeval", Z), &[], hook(-3.8, -0.4), &[At(0.2, 0., -0.92, 0., 0.), At(0.3, 3.3, -0.68, 0., 0.)]),
    look("b17e", "gearb17", ("", Z), &[], None, &[At(2.3, 0., -0.4, -0.55, 0.42)]),
    look("f5e", "gear5", ("brake", vec3(-0.4, 0., -0.1)), &[(0.32, 0.8, 0.04, 0.72), (-0.32, 0.8, 0.04, 0.72)], None, &[At(-0.9, 4.24, -0.36, 0., 0.), At(-0.9, 2.9, -0.75, 0., 0.), At(-0.7, 1.9, -0.8, 0., 0.), At(0., 0., -0.85, 0., 0.)]),
    look("b29s", "gearb29", ("", Z), &[], None, &[At(2.5, 0., -0.6, 0., 0.3)]), look("b29p", "gearb29", ("", Z), &[], None, &[At(2.5, 0., -0.6, 0., 0.)]),
    look("p47n", "gear47", ("", Z), &[], None, &[At(0.2, 0., -1.15, 0., 0.), At(0.3, 2.4, -0.75, 0., 0.), At(0.3, 4.4, -0.38, 0., 0.42)]),
    look("f6f5", "gearf6f", ("", Z), &[], hook(-5.2, -0.1), &[At(0.2, 0., -1.08, 0., 0.), At(0.3, 1.2, -1.04, 0., 0.), At(0.3, 3.7, -0.5, 0., 0.42)]),
    look("a6m5", "gearzero", ("", Z), &[], hook(-3.2, -0.35), &[At(0.2, 0., -0.78, 0., 0.), At(0.2, 3., -0.48, 0., 0.)]), look("n1k2", "gearn1k", ("", Z), &[], None, &[At(0.2, 0., -0.85, 0., 0.), At(0.2, 3.5, -0.5, 0., 0.)]),
    look("ki84", "gearki", ("", Z), &[], None, &[At(0.2, 2.6, -0.6, 0., 0.)]), look("j2m3", "gearj2m", ("", Z), &[], None, &[At(0.2, 0., -0.95, 0., 0.), At(0.2, 3.2, -0.45, 0., 0.)]),
    look("d4y3", "geard4y", ("", Z), &[], hook(-4.8, -0.1), &[At(0.2, 0., -0.5, 0., 0.), At(0.2, 3.1, -0.5, 0., 0.)]), look("g4m2", "gearg4m", ("", Z), &[], None, &[At(-0.3, 0., -0.7, 0., 0.4), At(0.4, 0., -1.75, 0., 0.)]),
    look("il2", "gearil2", ("", Z), &[], None, &[At(0.3, 1.15, -0.8, 0., 0.36), At(0.3, 3.9, -0.58, 0., 0.35)]), look("yak9w", "gearyak", ("", Z), &[], None, &[At(0.2, 1.8, -0.55, 0., 0.)]), look("la5", "gearla5", ("", Z), &[], None, &[At(0.2, 2., -0.58, 0., 0.)]),
    look("pe2", "gearpe2", ("", Z), &[], None, &[At(0.2, 0., -0.35, 0., 0.3), At(0.3, 1.2, -0.62, 0., 0.45)]), look("p39", "gearp39", ("", Z), &[], None, &[At(0.2, 0., -0.76, 0., 0.)]),
    look("ju87g", "", ("", Z), &[], None, &[]), look("hs129", "gearhs", ("", Z), &[], None, &[At(0.2, 3.7, -0.36, 0., 0.)])];
/// A bomb bay: the aircraft model it is cut into, its right and left door, how far back and forward it reaches, its roof, and the hinge of the right door. art/bombers.py cuts them and prints the hinges.
pub struct Bay { model: &'static str, pub doors: [&'static str; 2], pub x: (f32, f32), pub top: f32, pub hinge: Vec2 }
const fn bay_(model: &'static str, r: &'static str, l: &'static str, x0: f32, x1: f32, top: f32, w: f32, z: f32) -> Bay { Bay { model, doors: [r, l], x: (x0, x1), top, hinge: vec2(w, z) } }
pub const BAYS: [Bay; 33] = [bay_("pe2", "pe2_r", "pe2_l", -1.5, 1.5, -0.05, 0.42, -0.42), bay_("f117", "f117_r", "f117_l", -2.6, 2.4, -0.3, 0.9, -0.82), bay_("b1b", "b1b_r", "b1b_l", 0.6, 5.6, -0.2, 0.9, -0.95), bay_("h6k", "h6k_r", "h6k_l", -4., 2.6, -0.2, 0.8, -0.92), bay_("tu22m", "tu22m_r", "tu22m_l", -3.6, 2.6, -0.2, 0.8, -0.79), bay_("blenheim", "blenheim_r", "blenheim_l", -2.4, 1.7, -0.02, 0.5, -0.26), bay_("tbf", "tbf_r", "tbf_l", -2.2, 2.75, -0.1, 0.72, -0.49), bay_("sb2c", "sb2c_r", "sb2c_l", -1.3, 1.9, -0.1, 0.5, -0.67), bay_("ju88", "ju88_r", "ju88_l", -2.7, 1.45, -0.05, 0.56, -0.38), bay_("mosquito", "mosquito_r", "mosquito_l", -1.7, 1.3, -0.05, 0.46, -0.45), bay_("b25s", "b25s_r", "b25s_l", -2.5, 1.9, -0.05, 0.68, -0.48), bay_("b25", "b25_r", "b25_l", -2.5, 1.9, -0.05, 0.68, -0.48), bay_("b17", "b17_r", "b17_l", -0.9, 3.1, -0.1, 0.6, -0.92), bay_("b17e", "b17_r", "b17_l", -0.9, 3.1, -0.1, 0.6, -0.92), bay_("he111", "he111_r", "he111_l", 1.3, 3.3, -0.1, 0.6, -0.53), bay_("do17", "do17_r", "do17_l", -2.5, 0.4, -0.02, 0.36, -0.31), bay_("lancaster", "lancaster_r", "lancaster_l", -5.0, 5.2, -0.1, 0.72, -0.74), bay_("halifax", "halifax_r", "halifax_l", -3.4, 3.6, -0.1, 0.74, -0.78), bay_("b24", "b24_r", "b24_l", -2.6, 2.6, -0.1, 0.72, -1.15), bay_("b52", "b52_r", "b52_l", -4.4, 4.2, -0.3, 1.2, -1.44), bay_("b52h", "b52h_r", "b52h_l", -4.4, 4.2, -0.3, 1.2, -1.44), bay_("badger", "badger_r", "badger_l", -4.0, 2.6, -0.2, 0.8, -0.85), bay_("f22", "f22_r", "f22_l", -1.3, 3.0, -0.2, 0.95, -0.96), bay_("f35a", "f35a_r", "f35a_l", -1.7, 2.4, -0.3, 0.9, -1.1), bay_("f35b", "f35b_r", "f35b_l", -1.7, 2.4, -0.3, 0.9, -1.1), bay_("f35c", "f35c_r", "f35c_l", -1.7, 2.4, -0.3, 0.9, -1.1), bay_("j20", "j20_r", "j20_l", -1.4, 3.2, -0.2, 1.0, -1.16), bay_("j35ch", "j35ch_r", "j35ch_l", -1.6, 2.5, -0.25, 0.9, -0.97), bay_("su57", "su57_r", "su57_l", -1.5, 2.6, 0.05, 0.7, -0.29), bay_("b29s", "b29s_r", "b29s_l", 0.4, 4.6, 0.3, 0.8, -1.19), bay_("b29p", "b29p_r", "b29p_l", 0.4, 4.6, 0.3, 0.8, -1.19), bay_("d4y3", "d4y3_r", "d4y3_l", -1.2, 1.3, -0.1, 0.34, -0.58), bay_("g4m2", "g4m2_r", "g4m2_l", -3.0, 2.2, 0., 0.8, -0.77)];
pub fn bay(model: &str) -> Option<&'static Bay> { BAYS.iter().find(|b| b.model == model) }
/// Whether this kind of store hangs behind the doors. shortcut: the same bomb under the wing waits for them too, until a drop knows which one it takes.
pub fn inside(make: usize, store: usize) -> bool { bay(LOOKS[make].body).is_some() && sim::stations(make).iter().enumerate().filter(|(i, p)| *i == 0 || p.0.contains("bay")).any(|(_, p)| p.1.iter().any(|q| q.0 == store && q.1 > 0)) }
/// The propeller: its model, the length of a blade, how far forward it turns, and how far out if there are two.
pub fn props(make: usize) -> (&'static str, f32, f32, f32) {
    let (blade, x, y) = match if make > 146 { sim::base(make) } else { make } { _ if make > 153 => match make { 154 => (1.98, 3.45, 0.), 155 => (2., 3.55, 0.), 156 => (1.52, 3., 0.), 157 => (1.65, 3.2, 0.), 158 => (1.55, 3.4, 0.), 159 => (1.65, 3.25, 0.), 162 => (1.7, 4.15, 0.), 163 => (1.5, 2.75, 0.), 164 => (1.55, 3.1, 0.), 165 => (1.5, 3.45, 2.35), 166 => (1.55, 3.85, 0.), 167 => (1.7, 3.35, 0.), 168 => (1.3, 2.85, 2.2), _ => (1.6, 3.45, 0.) }, 143 => (1.3, 3.1, 2.4), 145 => (1.6, 3.2, 0.), 146 => (1.52, 2.85, 0.), 27 => (2.02, 3.42, 0.), 28 => (2., 3.55, 0.), 29 => (1.49, 3., 0.), 30 => (1.65, 3.25, 0.), 31 => (1.85, 3.55, 0.), 32 => (1.98, 3.85, 0.), 33 => (1.75, 2.7, 2.44), 34 => (1.52, 3., 0.), 35 => (1.6, 3.35, 0.), 36 => (1.6, 3.45, 0.), 37 => (1.63, 2.75, 0.), 38 => (1.7, 2.75, 0.), 39 => (1.64, 3.25, 2.3), 40 => (1.55, 2.7, 0.), 41 => (1.55, 3.15, 2.2), 42 => (1.7, 3.2, 0.), 43 => (1.8, 4.4, 2.75), 44 => (1.64, 3.07, 0.), 45 => (2.13, 3.2, 0.), 46 => (1.83, 3.55, 2.45), 47 => (1.7, 3.05, 0.), 48 => (1.98, 3.45, 0.), 49 => (1.75, 2.9, 2.44), 50 => (1.5, 2.7, 0.), 51 | 52 => (1.65, 2.6, 0.), 53 => (1.92, 3.8, 2.75), 104 => (1.7, 3.05, 0.), 105 => (2., 3.42, 0.), 107 => (1.68, 3.55, 2.2), 108 => (1.94, 2.85, 0.), 111 => (1.55, 2.75, 0.), 112 => (1.55, 2.55, 0.), 113 => (1.8, 3.85, 0.), 127 => (1.75, 3.3, 0.), 128 => (1.5, 2.7, 0.), 129 => (2.13, 3.75, 0.), 130 => (1.59, 3.5, 0.), _ => return ("prop", 2.05, 4.7, 0.) }; (if make == 108 || make == 130 { "prop5" } else if matches!(make, 44 | 45 | 47 | 48 | 104 | 105 | 107 | 113 | 129 | 154 | 157..=159) { "prop4" } else { "prop3" }, blade, x, y)
}
/// Wings that swing: the right and left one, the pivot of the right one, and the sweep spread and folded, in degrees.
pub fn swing(make: usize) -> Option<([&'static str; 2], Vec3, f32, f32)> { match make { 5 => Some((["f14r", "f14l"], vec3(0.1, 2.75, 0.3), 20., 68.)), 14 => Some((["f23r", "f23l"], vec3(0.1, 1.75, 0.45), 16., 72.)), 54 => Some((["f14ar", "f14al"], vec3(0.1, 2.75, 0.3), 20., 68.)), 56 | 137 => Some((["f111r", "f111l"], vec3(0.4, 2.5, 0.76), 16., 72.)), 64 => Some((["su24r", "su24l"], vec3(0.2, 2.6, 0.78), 16., 69.)), 65 => Some((["su17r", "su17l"], vec3(-1., 3., -0.2), 28., 63.)), 88 | 138 => Some((["torr", "torl"], vec3(0.3, 1.7, 0.55), 25., 67.)), _ => None } }
/// Where a store hangs once the wing has swung: outside the pivot it goes back with it.
pub fn swung(make: usize, mach: f32, q: Vec3) -> Vec3 { let Some((_, p, lo, _)) = swing(make).filter(|w| q.y.abs() > w.1.y + 0.2) else { return q }; let s = q.y.signum(); let d = Vec2::from_angle(-(sweep(make, mach) - lo).to_radians()).rotate(vec2(q.x - p.x, q.y.abs() - p.y)); vec3(p.x + d.x, s * (p.y + d.y), q.z) }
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
/// Where a station is, on both sides. The row with the paint, below the stations, is nowhere.
pub fn places(make: usize, station: usize) -> Vec<Vec3> { let Some(&At(x, y, z, _, _)) = LOOKS[make].hang.get(station) else { return vec![] }; if y == 0. { vec![vec3(x, 0., z)] } else { vec![vec3(x, y, z), vec3(x, -y, z)] } }
/// The lower and the upper skin of every aircraft right of the middle, in squares of ten centimetres from five metres behind to three before the middle.
static SKIN: std::sync::OnceLock<Vec<Vec<(f32, f32)>>> = std::sync::OnceLock::new(); const SQUARE: f32 = 0.1; const ALONG: usize = 80; const OUT: usize = 80;
/// The model of a store as it hangs on this aircraft.
pub fn hanger(k: usize, make: usize) -> &'static str { let old = sim::AIR[make].old; match k { 12 if make == 19 => "toilet", 5 if make == 161 => "ohka", 3 if make == 153 => "pumpkin", 13 if make == 153 => "littleboy", 3 if old => "s3w", 8 if old => "s8w", 9 if old => "s9w", _ => ["", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "s12", "s13", "s14"][k] } }
/// Measure the wings once, when the models are read: `faces` gives those of a model.
pub fn measure(faces: impl Fn(&str) -> Vec<Vec<Vec3>>) { TOPS.get_or_init(|| [0, 28].map(|make| std::array::from_fn(|k| if k == 0 { 0. } else { faces(hanger(k, make)).iter().flatten().map(|p| p.z).fold(0., f32::max) }))); SKIN.get_or_init(|| (0..LOOKS.len()).map(|make| { let mut v = vec![(f32::MAX, f32::MIN); ALONG * OUT];
    for f in std::iter::once(LOOKS[make].body).chain(swing(make).map(|s| s.0).into_iter().flatten()).flat_map(&faces) { for j in 1..f.len().saturating_sub(1) { let t = [f[0], f[j], f[j + 1]]; let [a, b, c] = t.map(|p| (p.truncate() + vec2(5., 0.)) / SQUARE); let area = (b - a).perp_dot(c - a); if area.abs() < 1e-5 { continue }
        let (lo, hi) = (a.min(b).min(c).floor().max(Vec2::ZERO).as_uvec2(), a.max(b).max(c).ceil().min(vec2(ALONG as f32, OUT as f32)).max(Vec2::ZERO).as_uvec2());
        for x in lo.x..hi.x { for y in lo.y..hi.y { let d = vec2(x as f32 + 0.5, y as f32 + 0.5) - a; let (u, w) = (d.perp_dot(c - a) / area, (b - a).perp_dot(d) / area); if u >= 0. && w >= 0. && u + w <= 1. { let z = t[0].z + (t[1].z - t[0].z) * u + (t[2].z - t[0].z) * w; let q = &mut v[x as usize * OUT + y as usize]; *q = (q.0.min(z), q.1.max(z)) } } } } } v }).collect()); }
/// How far the top of each store stands above its middle, for jets and for older aircraft.
static TOPS: std::sync::OnceLock<[[f32; 15]; 2]> = std::sync::OnceLock::new();
/// Something that hangs without a pylon under the wing: close up a small gap to the skin above it, and give a modern aircraft a pylon for a large one. The second number is how tall that is, 0 for none.
pub fn snug(make: usize, k: usize, q: Vec3) -> (Vec3, f32) {
    let (Some(skin), Some(tops)) = (SKIN.get().map(|s| &s[make]), TOPS.get()) else { return (q, 0.) }; let y = (q.y.abs() / SQUARE) as usize; if y >= OUT { return (q, 0.) } let old = sim::AIR[make].old;
    let (least, most) = (0..13).map(|i| ((q.x - 0.6 + i as f32 * SQUARE + 5.) / SQUARE) as usize).filter(|x| *x < ALONG).map(|x| skin[x * OUT + y]).filter(|s| s.0 < s.1 + 0.01).fold((f32::MAX, f32::MIN), |m, s| (m.0.min(s.0), m.1.max(s.0))); if least == f32::MAX { return (q, 0.) }
    let gap = least - q.z - tops[old as usize][k]; if gap < 0.03 { (q, 0.) } else if gap < 0.12 || old { (q + Vec3::Z * (gap - 0.01), 0.) } else { (q, most + 0.03 - q.z - 0.12) }
}
/// Something on a pylon in its true place, clear of the wing by a hand, and how tall the pylon is that ends inside the wing.
pub fn settle(make: usize, q: Vec3) -> (Vec3, f32) {
    let Some(skin) = SKIN.get().map(|s| &s[make]) else { return (q, 0.5) }; let y = (q.y.abs() / SQUARE) as usize; if y >= OUT { return (q, 0.5) }
    let (low, high) = (0..19).map(|i| ((q.x - 0.9 + i as f32 * SQUARE + 5.) / SQUARE) as usize).filter(|x| *x < ALONG).map(|x| skin[x * OUT + y]).filter(|s| s.0 < s.1 + 0.01).fold((f32::MIN, f32::MAX), |m, s| (m.0.max(s.0), m.1.min(s.1))); if high == f32::MAX { return (q, 0.5) }
    let top = (low + 0.03).min(high - 0.04); let z = q.z.min(top - 0.42); (vec3(q.x, q.y, z), top - z - 0.12)
}
/// Everything still hanging: the row of STORES, the place, and whether it needs a pylon. What hangs furthest out goes first.
pub fn hung(picks: &[usize; 5], left: &Load, make: usize) -> Vec<(usize, Vec3, bool)> {
    let mut all = vec![];
    for (i, (name, fits)) in sim::stations(make).iter().enumerate() {
        let (k, n) = sim::choice(fits, picks[i]); let At(x, y, z, dx, dy) = LOOKS[make].hang[i]; let n = if k == 9 && !sim::AIR[make].old { 2 } else { n }; let z = if k == 8 { z - 0.15 } else { z };
        if let Some(b) = bay(LOOKS[make].body).filter(|_| i == 0) {       // side by side on racks above each other, in a long bay in more rows; the lowest goes first. What does not fit under the roof is behind it, so nothing hangs out of the belly
            let (long, wide, high) = match k { 12 => (1.1, 0.31, 0.31), 3 | 6 | 10 | 13 => (2., 0.42, 0.31), _ => (3.7, 0.42, 0.42) }; let cols = if sim::stations(make).iter().skip(1).any(|s| s.0.contains("bay")) { 2 } else { (b.hinge.x * 1.9 / wide) as u32 }.clamp(1, n.max(1)); let rows = if n > cols { ((b.x.1 - b.x.0) / long).clamp(1., 4.) as u32 } else { 1 };
            let deep = n.div_ceil(cols * rows).min((((b.top - b.hinge.y) / high) as u32).max(1)); let mid = (b.x.0 + b.x.1) / 2.;
            for m in 0..n { let (row, col, up) = (m / cols % rows, m % cols, m / (cols * rows)); all.push((k, vec3(mid + (row as f32 - (rows - 1) as f32 / 2.) * long, (col as f32 - (cols - 1) as f32 / 2.) * wide, (b.top - 0.25 + (up as f32 - (deep - 1) as f32) * high).min(b.top + 0.3)), false)) } continue
        }
        for m in 0..n { let at = if y == 0. { let wide = if n > 3 { n / 2 } else { n }; let (row, col) = (m / wide, m % wide); if dx != 0. { vec3(x + dx * m as f32, 0., z) } else { vec3(x - 2.4 * row as f32, (col as f32 - (wide - 1) as f32 / 2.) * dy, z) } } else { let (s, m, each) = (if m % 2 == 0 { 1. } else { -1. }, m / 2, n.div_ceil(2));
            // nose to tail under the body, more than two in two lines; under a wing side by side, more than three in two rows about the pylon, unless there is a pylon for each. The pylons of the Skyraiders follow the wing up
            let (row, col, cols, step, x) = if dx != 0. { let long = if each > 2 { each.div_ceil(2) } else { each }; (m % long, m / long, each.div_ceil(long), dx / (long.max(2) - 1) as f32, x) } else { let wide = if each > 3 && k != 9 && dy < 0.5 { each.div_ceil(2) } else { each }; let long = if k == 12 { 1.2 } else { 2.4 }; (m / wide, m % wide, wide, -long, x + long / 2. * ((each - 1) / wide) as f32) };
            let off = dy * (col as f32 - (cols - 1) as f32 / 2.); vec3(x + step * row as f32, s * (y + off), z + if LOOKS[make].gear == "geara1" { off * 0.08 } else { 0. }) }; all.push((k, at, y != 0. && (name.to_lowercase().contains("wings") || name.contains("Under the") || name.contains("Gloves") || name.contains("tanks")))) }
    }
    let load = sim::hang(picks, make); let mut skip: [u32; 15] = std::array::from_fn(|k| if k == 9 { let pods = all.iter().filter(|a| a.0 == 9).count() as u32; let each = (load[9] / pods.max(1)).max(1); pods.saturating_sub(left[9].div_ceil(each)) } else { load[k].saturating_sub(left[k]) });
    all.retain(|a| if skip[a.0] > 0 { skip[a.0] -= 1; false } else { true }); all
}

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::AIR;
    #[test] fn every_load_finds_its_place() {
        for make in 0..AIR.len() { assert_eq!(LOOKS[make].hang.len(), sim::stations(make).len(), "{}", AIR[make].name); assert!(places(make, sim::stations(make).len()).is_empty());
            for (name, load) in sim::loads(make) { let p = picks(load, make); assert_eq!(sim::hang(&p, make), *load, "{} {name}", AIR[make].name); let all = hung(&p, load, make); let pods = all.iter().filter(|a| a.0 == 9).count();
                for k in (1..15).filter(|k| *k != 9) { assert_eq!(all.iter().filter(|a| a.0 == k).count() as u32, load[k]) } assert_eq!(pods > 0, load[9] > 0);
                for (i, a) in all.iter().enumerate() { for b in &all[i + 1..] { let d = a.1 - b.1; let near = if a.0 == 9 && b.0 == 9 { 0.08 } else { 0.3 }; assert!(d.yz().length() > near || d.x.abs() > if a.0 == 12 { 1. } else { 1.9 } || bay(LOOKS[make].body).is_some_and(|q| a.1.z.max(b.1.z) > q.top + 0.2), "{} {name}: {a:?} and {b:?} are in the same place", AIR[make].name) } }
                assert!(hung(&p, &[0; 15], make).is_empty()) } }
    }
    /// The player's own load is kept from war to war, and some aircraft have fewer weapons in an earlier one.
    #[test] fn a_load_from_another_war_still_hangs() { for w in &crate::land::WORLDS { crate::land::go(w.id); for make in 0..AIR.len() { for c in 0..12 { let p = [c; 5]; hung(&p, &sim::hang(&p, make), make); } } } }
    /// A pylon ends inside the wing and what hangs from it stays below, so nothing comes out on top. Rails at the tip and on the sides of the body hold theirs level with the wing.
    #[test] fn nothing_comes_through_the_wings() {
        let all: serde_json::Value = serde_json::from_str(include_str!("../assets/models.json")).unwrap(); let faces = |n: &str| -> Vec<Vec<Vec3>> { all["models"][n].as_array().unwrap().iter().map(|f| f["p"].as_array().unwrap().iter().map(|q| Vec3::from_array(std::array::from_fn(|i| q[i].as_f64().unwrap() as f32))).collect()).collect() };
        measure(faces); let mut bad = std::collections::BTreeMap::<(usize, usize), (f32, String)>::new(); let mut done = std::collections::HashSet::new();
        for w in &crate::land::WORLDS { crate::land::go(w.id); for make in 0..AIR.len() { let body = LOOKS[make].body; let mut skin: Vec<[Vec3; 3]> = vec![];
            for (i, st) in sim::stations(make).iter().enumerate() { if i == 0 && bay(body).is_some() || st.0.to_lowercase().contains("tip") { continue } for c in 0..st.1.len() { let mut p = [0; 5]; p[i] = c; for (k, q, pylon) in hung(&p, &sim::hang(&p, make), make) {
                if st.0.contains("bay") || !done.insert((make, k, (q * 100.).as_ivec3(), pylon)) { continue }
                if q.z < -0.3 && !pylon { let s = snug(make, k, q); if s != (q, 0.) { println!("{} {body} {} {k} at {q}: {:.2} up, pylon {:.2}", AIR[make].name, st.0, s.0.z - q.z, s.1) } }
                if skin.is_empty() { for n in std::iter::once(body).chain(swing(make).map(|s| s.0).into_iter().flatten()) { for f in faces(n) { for j in 1..f.len() - 1 { skin.push([f[0], f[j], f[j + 1]]) } } } }
                let stem = pylon && !AIR[make].old; let (q, tall) = if stem { settle(make, q) } else { snug(make, k, q) }; let stem = tall > 0.; let name = hanger(k, make); let mut dots = vec![]; for (n, off) in [(name, Vec3::ZERO)].into_iter().chain(stem.then_some(("pylon", vec3(0.2, 0., 0.12)))) { for mut f in faces(n) { if n == "pylon" { assert!((0.05..if q.y < 0.3 || q.z < -0.9 { 1.6 } else { 1.2 }).contains(&tall), "{} {q}: a pylon of {tall}", AIR[make].name); for p in &mut f { p.z *= tall / 0.5 } } for j in 0..f.len() { for t in 0..4 { dots.push((q + off + f[j].lerp(f[(j + 1) % f.len()], t as f32 / 4.), n == "pylon")) } } } }
                let near: Vec<_> = skin.iter().filter(|t| t.iter().any(|v| v.y > q.y - 0.6) && t.iter().any(|v| v.y < q.y + 0.6)).collect();
                for (d, stem) in dots { let mut top = f32::MIN; for t in &near { let (a, b, c) = (t[0].truncate(), t[1].truncate(), t[2].truncate()); let area = (b - a).perp_dot(c - a); if area.abs() < 1e-7 { continue } let (u, v) = ((d.truncate() - a).perp_dot(c - a) / area, (b - a).perp_dot(d.truncate() - a) / area); if u >= 0. && v >= 0. && u + v <= 1. { top = top.max(t[0].z + (t[1].z - t[0].z) * u + (t[2].z - t[0].z) * v) } }
                    if top > f32::MIN && d.z > top + 0.005 { let e = bad.entry((make, i)).or_default(); if d.z - top > e.0 { *e = (d.z - top, format!("{} {body} {} {k}{} at {q}", AIR[make].name, st.0, if stem { " pylon" } else { "" })) } } }
            } } }
        } }
        for ((make, i), (d, s)) in &bad { println!("{make} {i} {d:.2} {s}") } assert!(bad.is_empty(), "{} places", bad.len());
    }
    #[test] fn nothing_hangs_in_the_open_air() {
        for w in ["taiwan", "gulf91"] { crate::land::go(w); for make in 0..AIR.len() { for (i, st) in sim::stations(make).iter().enumerate() { for c in 0..st.1.len() { let mut p = [0; 5]; p[i] = c; let At(x, _, z, dx, _) = LOOKS[make].hang[i];
            for (k, q, _) in hung(&p, &sim::hang(&p, make), make) { if let Some(b) = bay(LOOKS[make].body).filter(|_| i == 0) { assert!(q.z > b.hinge.y - 0.4 && q.x > b.x.0 && q.x < b.x.1, "{} {k} {q}", AIR[make].name) } else { assert!(q.x < x + 1.3 && q.x > x + dx - 2.5 && q.z > z - 0.2, "{} {} {k} {q}", AIR[make].name, st.0) } } } } } }
    }
}

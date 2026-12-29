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
pub const LOOKS: [Look; 139] = [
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
    look("mig23", "gear23", ("brake", vec3(-1.4, 0., 0.)), &[(0., -0.7, 0.05, 1.25)], None, &[At(0.2, 1.75, 0.05, 0., 0.), At(-0.2, 0.75, -0.85, 0., 0.42), At(0.2, 0., -1.05, 0., 0.)]),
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
    look("su24", "gear24", ("brake", vec3(0., 0., -0.2)), &[(0.74, -1.5, 0.1, 1.25), (-0.74, -1.5, 0.1, 1.25)], None, &[At(-0.6, 4.3, 0.15, 0., 0.42), At(0.4, 2.3, 0.05, 0., 0.42), At(-0.8, 0., -1.1, 0., 0.42)]),
    look("su17", "gear17s", ("brake", vec3(-0.6, 0., 0.)), &[(0., -1.1, 0.1, 1.3)], None, &[At(-0.6, 2.9, -0.65, 0., 0.), At(0.2, 1.75, -0.7, 0., 0.42), At(0., 0., -1.05, 0., 0.42)]),
    look("bis21", "gear21", ("brake", vec3(-0.6, 0., -0.1)), &[(0., 0.75, 0.1, 1.2)], None, &[At(-2.4, 2.6, -0.7, 0., 0.), At(-1.5, 2., -0.72, 0., 0.), At(0.2, 0., -0.95, 0., 0.)]),
    look("f22", "gear22", ("brake", vec3(-1., 0., -0.1)), &[(0.74, 0.4, -0.02, 1.0), (-0.74, 0.4, -0.02, 1.0)], None, &[At(1.0, 0.0, -0.5, 0.0, 0.0), At(0.6, 0.62, -0.4, 0.0, 0.0), At(2.2, 1.6, -0.1, 0.0, 0.0), At(-0.8, 3.6, -0.35, 0.0, 0.5)]),
    look("f35a", "gear35x", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.95, -0.2, 1.3)], None, &[At(0.6, 0.0, -0.6, 0.0, 0.0), At(-0.2, 0.72, -0.5, 0.0, 0.0), At(-0.9, 4.3, -0.3, 0.0, 0.0), At(-0.6, 2.8, -0.4, 0.0, 0.5)]),
    look("f35b", "gear35x", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.95, -0.2, 1.3)], None, &[At(0.6, 0.0, -0.6, 0.0, 0.0), At(-0.2, 0.72, -0.5, 0.0, 0.0), At(-0.9, 4.3, -0.3, 0.0, 0.0), At(-0.6, 2.8, -0.4, 0.0, 0.5)]),
    look("f35c", "gear35x", ("brake", vec3(-1., 0., -0.1)), &[(0., 0.95, -0.2, 1.3)], hook(-4.4, -0.8), &[At(0.6, 0.0, -0.6, 0.0, 0.0), At(-0.2, 0.72, -0.5, 0.0, 0.0), At(-0.9, 5.0, -0.3, 0.0, 0.0), At(-0.6, 3.0, -0.4, 0.0, 0.5)]),
    look("f18e", "gear18e", ("brake", vec3(-1., 0., -0.1)), &[(0.68, -0.8, 0.02, 1.1), (-0.68, -0.8, 0.02, 1.1)], hook(-6., -0.6), &[At(-1.4, 6.55, 0.12, 0.0, 0.0), At(-0.9, 5.2, -0.25, 0.0, 0.0), At(-0.7, 3.4, -0.4, 0.0, 0.55), At(-2.2, 1.4, -0.7, 0.0, 0.0), At(0.2, 0.0, -1.2, 0.0, 0.0)]),
    look("f18f", "gear18e", ("brake", vec3(-1., 0., -0.1)), &[(0.68, -0.8, 0.02, 1.1), (-0.68, -0.8, 0.02, 1.1)], hook(-6., -0.6), &[At(-1.4, 6.55, 0.12, 0.0, 0.0), At(-0.9, 5.2, -0.25, 0.0, 0.0), At(-0.7, 3.4, -0.4, 0.0, 0.55), At(-2.2, 1.4, -0.7, 0.0, 0.0), At(0.2, 0.0, -1.2, 0.0, 0.0)]),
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
    look("tornado", "geartor", ("brake", vec3(-1., 0., -0.1)), &[(0.46, -0.1, 0.06, 0.95), (-0.46, -0.1, 0.06, 0.95)], None, &[At(-0.3, 2.6, 0.1, 0.0, 0.0), At(-0.6, 3.2, -0.05, 0.0, 0.0), At(0.4, 0.78, -0.95, 0.0, 0.42)]),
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
    look("av8b91", "gearhar", ("", Z), &[], None, &[At(-1.0, 4.0, 0.1, 0., 0.), At(-0.6, 3.2, 0.15, 0., 0.5), At(-0.4, 1.9, 0.3, 0., 0.5)]), look("f4g", "gear4", ("brake", vec3(-1., 0., 0.)), &[(0.68, 1.2, -0.44, 1.1), (-0.68, 1.2, -0.44, 1.1)], None, &[At(-1.7, 4., -0.85, 0., 0.38), At(-0.4, 2.3, -0.95, 0., 0.42), At(2.2, 0.75, -0.85, -4.4, 0.), At(0., 0., -1., 0., 0.42)]), look("f111f", "gear111", ("brake", vec3(0., 0., -0.2)), &[(0.78, -2.3, -0.1, 1.25), (-0.78, -2.3, -0.1, 1.25)], None, &[At(-0.6, 5.6, 0.1, 0., 0.42), At(-0.2, 3.9, 0.15, 0., 0.42)]), look("tornado", "geartor", ("brake", vec3(-1., 0., -0.1)), &[(0.46, -0.1, 0.06, 0.95), (-0.46, -0.1, 0.06, 0.95)], None, &[At(-0.3, 2.6, 0.1, 0.0, 0.0), At(-0.6, 3.2, -0.05, 0.0, 0.0), At(0.4, 0.78, -0.95, 0.0, 0.42)])];
/// A bomb bay: the aircraft model it is cut into, its right and left door, how far back and forward it reaches, its roof, and the hinge of the right door. art/bombers.py cuts them and prints the hinges.
pub struct Bay { model: &'static str, pub doors: [&'static str; 2], pub x: (f32, f32), pub top: f32, pub hinge: Vec2 }
const fn bay_(model: &'static str, r: &'static str, l: &'static str, x0: f32, x1: f32, top: f32, w: f32, z: f32) -> Bay { Bay { model, doors: [r, l], x: (x0, x1), top, hinge: vec2(w, z) } }
pub const BAYS: [Bay; 27] = [bay_("f117", "f117_r", "f117_l", -2.6, 2.4, -0.3, 0.9, -0.82), bay_("b1b", "b1b_r", "b1b_l", 0.6, 5.6, -0.2, 0.9, -0.95), bay_("h6k", "h6k_r", "h6k_l", -4., 2.6, -0.2, 0.8, -0.92), bay_("tu22m", "tu22m_r", "tu22m_l", -3.6, 2.6, -0.2, 0.8, -0.79), bay_("blenheim", "blenheim_r", "blenheim_l", -2.4, 1.7, -0.02, 0.5, -0.26), bay_("tbf", "tbf_r", "tbf_l", -2.2, 2.75, -0.1, 0.72, -0.49), bay_("sb2c", "sb2c_r", "sb2c_l", -1.3, 1.9, -0.1, 0.5, -0.67), bay_("ju88", "ju88_r", "ju88_l", -2.7, 1.45, -0.05, 0.56, -0.38), bay_("mosquito", "mosquito_r", "mosquito_l", -1.7, 1.3, -0.05, 0.46, -0.45), bay_("b25s", "b25s_r", "b25s_l", -2.5, 1.9, -0.05, 0.68, -0.48), bay_("b25", "b25_r", "b25_l", -2.5, 1.9, -0.05, 0.68, -0.48), bay_("b17", "b17_r", "b17_l", -0.9, 3.1, -0.1, 0.6, -0.92), bay_("he111", "he111_r", "he111_l", 1.3, 3.3, -0.1, 0.6, -0.53), bay_("do17", "do17_r", "do17_l", -2.5, 0.4, -0.02, 0.36, -0.31), bay_("lancaster", "lancaster_r", "lancaster_l", -5.0, 5.2, -0.1, 0.72, -0.74), bay_("halifax", "halifax_r", "halifax_l", -3.4, 3.6, -0.1, 0.74, -0.78), bay_("b24", "b24_r", "b24_l", -2.6, 2.6, -0.1, 0.72, -1.15), bay_("b52", "b52_r", "b52_l", -4.4, 4.2, -0.3, 1.2, -1.44), bay_("b52h", "b52h_r", "b52h_l", -4.4, 4.2, -0.3, 1.2, -1.44), bay_("badger", "badger_r", "badger_l", -4.0, 2.6, -0.2, 0.8, -0.85), bay_("f22", "f22_r", "f22_l", -1.3, 3.0, -0.2, 0.95, -0.96), bay_("f35a", "f35a_r", "f35a_l", -1.7, 2.4, -0.3, 0.9, -1.1), bay_("f35b", "f35b_r", "f35b_l", -1.7, 2.4, -0.3, 0.9, -1.1), bay_("f35c", "f35c_r", "f35c_l", -1.7, 2.4, -0.3, 0.9, -1.1), bay_("j20", "j20_r", "j20_l", -1.4, 3.2, -0.2, 1.0, -1.16), bay_("j35ch", "j35ch_r", "j35ch_l", -1.6, 2.5, -0.25, 0.9, -0.97), bay_("su57", "su57_r", "su57_l", -1.5, 2.6, 0.05, 0.7, -0.29)];
pub fn bay(model: &str) -> Option<&'static Bay> { BAYS.iter().find(|b| b.model == model) }
/// Whether this kind of store hangs behind the doors. shortcut: the same bomb under the wing waits for them too, until a drop knows which one it takes.
pub fn inside(make: usize, store: usize) -> bool { bay(LOOKS[make].body).is_some() && sim::stations(make).iter().enumerate().filter(|(i, p)| *i == 0 || p.0.contains("bay")).any(|(_, p)| p.1.iter().any(|q| q.0 == store && q.1 > 0)) }
/// The propeller: its model, the length of a blade, how far forward it turns, and how far out if there are two.
pub fn props(make: usize) -> (&'static str, f32, f32, f32) {
    let (blade, x, y) = match make { 27 => (2.02, 3.42, 0.), 28 => (2., 3.55, 0.), 29 => (1.49, 3., 0.), 30 => (1.65, 3.25, 0.), 31 => (1.85, 3.55, 0.), 32 => (1.98, 3.85, 0.), 33 => (1.75, 2.7, 2.44), 34 => (1.52, 3., 0.), 35 => (1.6, 3.35, 0.), 36 => (1.6, 3.45, 0.), 37 => (1.63, 2.75, 0.), 38 => (1.7, 2.75, 0.), 39 => (1.64, 3.25, 2.3), 40 => (1.55, 2.7, 0.), 41 => (1.55, 3.15, 2.2), 42 => (1.7, 3.2, 0.), 43 => (1.8, 4.4, 2.75), 44 => (1.64, 3.07, 0.), 45 => (2.13, 3.2, 0.), 46 => (1.83, 3.55, 2.45), 47 => (1.7, 3.05, 0.), 48 => (1.98, 3.45, 0.), 49 => (1.75, 2.9, 2.44), 50 => (1.5, 2.7, 0.), 51 | 52 => (1.65, 2.6, 0.), 53 => (1.92, 3.8, 2.75), 104 => (1.7, 3.05, 0.), 105 => (2., 3.42, 0.), 107 => (1.68, 3.55, 2.2), 108 => (1.94, 2.85, 0.), 111 => (1.55, 2.75, 0.), 112 => (1.55, 2.55, 0.), 113 => (1.8, 3.85, 0.), 127 => (1.75, 3.3, 0.), 128 => (1.5, 2.7, 0.), 129 => (2.13, 3.75, 0.), 130 => (1.59, 3.5, 0.), _ => return ("prop", 2.05, 4.7, 0.) }; (if make == 108 || make == 130 { "prop5" } else if matches!(make, 44 | 45 | 47 | 48 | 104 | 105 | 107 | 113 | 129) { "prop4" } else { "prop3" }, blade, x, y)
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
    #[test] fn nothing_hangs_in_the_open_air() {
        for w in ["taiwan", "gulf91"] { crate::land::go(w); for make in 0..AIR.len() { for (i, st) in sim::stations(make).iter().enumerate() { for c in 0..st.1.len() { let mut p = [0; 5]; p[i] = c; let At(x, _, z, dx, _) = LOOKS[make].hang[i];
            for (k, q, _) in hung(&p, &sim::hang(&p, make), make) { if let Some(b) = bay(LOOKS[make].body).filter(|_| i == 0) { assert!(q.z > b.hinge.y - 0.4 && q.x > b.x.0 && q.x < b.x.1, "{} {k} {q}", AIR[make].name) } else { assert!(q.x < x + 1.3 && q.x > x + dx - 2.5 && q.z > z - 0.2, "{} {} {k} {q}", AIR[make].name, st.0) } } } } } }
    }
}

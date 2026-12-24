//! Turning your head. The cockpit is a flat picture one metre in front of the eye, seen in true perspective, so that sight, world and switches stay in line whichever way you look;
//! the side walls, the seat and the frame behind you are plain surfaces round it. Directions are (yaw to the right, pitch up) in radians.
use super::*;

/// Where you look: `want` is where the head is asked to go and `now` gets there without a jerk.
#[derive(Default, Clone, Copy)] pub struct Head { pub now: Vec2, pub want: Vec2, speed: Vec2 }
impl Head {
    pub fn at(v: Vec2) -> Head { Head { now: v, want: v, speed: Vec2::ZERO } }
    /// A spring that never overshoots, worked out exactly so that a slow frame cannot upset it.
    pub fn step(&mut self, to: Vec2, dt: f32) { let w = 11.; let d = self.now - to; let c = self.speed + d * w; let e = (-w * dt).exp(); self.now = to + (d + c * dt) * e; self.speed = (self.speed - c * w * dt) * e }
    /// As far as a neck goes: over the shoulder, and down no further than there is a cockpit to see.
    pub fn keep(&mut self) { self.want = vec2(self.want.x.clamp(-2.75, 2.75), self.want.y.clamp(-0.5, 1.25)) }
}
/// Forward, right and up of the head, in the jet's own forward, right and up.
pub(super) fn axes(turn: Vec2) -> (Vec3, Vec3, Vec3) { let ((b, a), (d, c)) = (turn.x.sin_cos(), turn.y.sin_cos()); (vec3(c * a, c * b, d), vec3(-b, a, 0.), vec3(-d * a, -d * b, c)) }
/// The way to turn your head to see a point.
pub fn towards(j: &crate::sim::Jet, p: Vec3) -> Vec2 { let d = (p - j.pos).normalize_or(j.f); vec2(d.dot(j.r).atan2(d.dot(j.f)), d.dot(j.u).clamp(-1., 1.).asin()) }
/// The place on the cockpit picture under a place on the screen, unless you look away from it.
pub fn under(turn: Vec2, s: Vec2) -> Option<Vec2> { let (f, r, u) = axes(turn); let d = f + r * (s.x - MID.x) / FOCAL - u * (s.y - MID.y) / FOCAL; (d.x > 0.1).then(|| MID + vec2(d.y, -d.z) / d.x * FOCAL) }
/// The other way round: where a point of the picture is on the screen.
pub fn over(turn: Vec2, p: Vec2) -> Option<Vec2> { let (f, r, u) = axes(turn); let d = vec3(1., (p.x - MID.x) / FOCAL, -(p.y - MID.y) / FOCAL); let z = d.dot(f); (z > 0.1).then(|| MID + vec2(d.dot(r), -d.dot(u)) / z * FOCAL) }

struct Lens { m: Mat4, to: RenderTarget }
impl Camera for Lens { fn matrix(&self) -> Mat4 { self.m } fn depth_enabled(&self) -> bool { false } fn render_pass(&self) -> Option<RenderPass> { Some(self.to.render_pass.clone()) } fn viewport(&self) -> Option<(i32, i32, i32, i32)> { None } }
/// Draw what follows on a surface in the cockpit: its corner and the steps of one unit across and down, in metres forward, right and up of the eye.
fn surface(to: &RenderTarget, turn: Vec2, o: Vec3, a: Vec3, b: Vec3) {
    let (f, r, u) = axes(turn); let screen = |v: Vec3| { let z = v.dot(f); vec4(MID.x * z + FOCAL * v.dot(r), MID.y * z - FOCAL * v.dot(u), 0., z) };
    let flat = Camera2D { render_target: Some(to.clone()), ..Camera2D::from_display_rect(Rect::new(0., 0., W, H)) }.matrix(); set_camera(&Lens { m: flat * Mat4::from_cols(screen(a), screen(b), Vec4::ZERO, screen(o)), to: to.clone() })
}
/// The cockpit picture itself, in its own 640x360 units.
pub fn front(to: &RenderTarget, turn: Vec2) { surface(to, turn, vec3(1., -MID.x / FOCAL, MID.y / FOCAL), vec3(0., 1. / FOCAL, 0.), vec3(0., 0., -1. / FOCAL)) }

const SIDE: f32 = 560. / FOCAL;      // half the width of the picture
const SILL: f32 = -160. / FOCAL; const SHELF: f32 = -361. / FOCAL;
impl View {
    /// What there is of the cockpit beside and behind you. The walls carry on the colours at the edge of the picture.
    pub fn behind(&self, f: &Fight, panel: &Panel, to: &RenderTarget, turn: Vec2) {
        if turn.x.abs() < 0.2 && turn.y > -0.4 { return } let l = self.glow(f, panel); let shade = |k: f32| Color::new(0.23 * k * l, 0.245 * k * l, 0.27 * k * l, 1.); let pit = self.cabin(f.jets[0].make()); let back = -1.05;
        let part = |(x, y, w, h): (f32, f32, f32, f32), (a, b, c, d): (f32, f32, f32, f32), k: f32| draw_texture_ex(&pit, a, b, Color::new((l * k).min(1.), (l * k).min(1.), (l * k).min(1.), 1.), DrawTextureParams { source: Some(Rect::new((x + 240.) * 3., (y + 100.) * 3., w * 3., h * 3.)), dest_size: Some(vec2(c, d)), ..Default::default() });
        let plate = |x: f32, y: f32, w: f32, h: f32, k: f32| part((767., 498., 2., 2.), (x, y, w, h), k);      // bare metal in the colour of this cockpit
        // the floor, the deck behind the seat and the frame the canopy closes on
        surface(to, turn, vec3(1., -0.72, -1.118), Vec3::Y, Vec3::NEG_X); draw_rectangle(0., 0., 1.44, 1. - back, shade(0.22));
        surface(to, turn, vec3(back, 0., 0.), Vec3::Y, Vec3::NEG_Z); plate(-SIDE, -SILL - 0.06, SIDE * 2., 1.2, 0.5); plate(-SIDE, -SILL - 0.06, SIDE * 2., 0.02, 1.3); for i in 0..6 { plate(-SIDE + 0.1 + i as f32 * 0.42, -SILL + 0.02, 0.36, 0.3, 0.38) }
        for (r, w, k) in [(1., 0.05, 0.6), (0.98, 0.018, 1.), (0.955, 0.012, 0.35)] { let at = |i: i32, r: f32| { let a = i as f32 / 40. * std::f32::consts::PI; vec2(-a.cos() * SIDE * r, -SILL - 0.05 - a.sin() * 1.3 * r) }; for i in 0..40 { let (a, b, c, d) = (at(i, r + w), at(i + 1, r + w), at(i, r - w), at(i + 1, r - w)); draw_triangle(a, b, c, shade(k)); draw_triangle(b, d, c, shade(k)) } }
        let beside = crate::sim::base(f.jets[0].make()) == 13;      // the A-6 seats two next to each other
        for s in [-1f32, 1.] {
            let two = beside && s > 0.; let x = if s < 0. || two { -238. } else { 872. }; let shelf = if two { 1.08 } else { 0.69 };
            surface(to, turn, vec3(1., s * SIDE, 0.), Vec3::NEG_X, Vec3::NEG_Z); part((x, 288., 6., 201.), (0., -SILL, 1. - back, SILL - SHELF), 1.); for i in 0..5 { let x = 0.25 + i as f32 * 0.42; draw_rectangle(x, -SILL + 0.09, 0.012, 0.36, shade(0.55)); for y in [0.13, 0.4] { draw_circle(x + 0.03, -SILL + y, 0.006, shade(1.4)) } }
            surface(to, turn, vec3(1., s * shelf, SHELF), Vec3::NEG_X, Vec3::Y * s); plate(0., 0., 1. - back, SIDE - shelf, 1.); plate(0., 0., 1. - back, 0.015, 1.5);
            if !two { for i in 0..4 { let x = 0.42 + i as f32 * 0.36; for y in [0.05, 0.31] { draw_rectangle(x, y, 0.33, 0.22, shade(0.45)); draw_rectangle(x, y, 0.33, 0.008, shade(1.2)); for k in 0..3 { let q = vec2(x + 0.07 + k as f32 * 0.09, y + 0.12); draw_circle(q.x, q.y, 0.028, shade(0.9)); draw_circle(q.x - 0.004, q.y - 0.004, 0.018, shade(if (i + k) % 3 == 0 { 2.6 } else { 1.5 })) } } } }
            surface(to, turn, vec3(1., s * shelf, SHELF), Vec3::NEG_X, Vec3::NEG_Z); draw_rectangle(0., 0., 1. - back, 0.6, shade(0.4));
        }
        if beside {      // the bombardier, and the console between you
            surface(to, turn, vec3(0.6, 0.66, 0.3), Vec3::NEG_X, Vec3::NEG_Z); draw_texture_ex(&self.body[5], 0., 0., Color::new(l, l, l, 1.), DrawTextureParams { dest_size: Some(vec2(1.2, 1.25)), ..Default::default() });
            surface(to, turn, vec3(1., 0.31, -0.373), Vec3::NEG_X, Vec3::Y); plate(0., 0., 1.6, 0.15, 1.); for i in 0..4 { let x = 0.72 + i as f32 * 0.21; draw_rectangle(x, 0.012, 0.19, 0.126, shade(0.4)); for k in 0..3 { draw_circle(x + 0.04 + k as f32 * 0.055, 0.075, 0.014, shade(1.6)) } }
            surface(to, turn, vec3(1., 0.31, -0.373), Vec3::NEG_X, Vec3::NEG_Z); plate(0., 0., 1.6, 0.75, 0.45);
        }
        // the seat: its back, the head box and the two handles on top, which a seat without rockets does not have
        surface(to, turn, vec3(-0.8, 0., 0.), Vec3::Y, Vec3::NEG_Z); draw_rectangle(-0.36, 0.2, 0.72, 1., shade(0.55)); draw_rectangle(-0.36, 0.2, 0.72, 0.015, shade(1.2)); draw_rectangle(-0.17, -0.1, 0.34, 0.32, shade(0.7)); draw_rectangle(-0.17, -0.1, 0.34, 0.015, shade(1.5)); draw_rectangle(-0.145, -0.06, 0.29, 0.2, Color::new(0.20 * l, 0.23 * l, 0.16 * l, 1.)); draw_rectangle(-0.145, 0.035, 0.29, 0.008, shade(0.4));
        for s in [-1f32, 1.] { if !f.jets[0].air().old { for i in 0..6 { draw_rectangle(s * 0.09 - 0.05 + i as f32 * 0.0167, -0.135, 0.0168, 0.035, if i % 2 == 0 { Color::new(0.85 * l, 0.68 * l, 0.15 * l, 1.) } else { shade(0.2) }) } } draw_rectangle(s * 0.27 - 0.025, 0.2, 0.05, 1., shade(0.9)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_head_turns_smoothly() {
        let mut h = Head::default(); let to = vec2(1.5, 0.3); let mut last = 0.; for _ in 0..60 { h.step(to, 1. / 60.); assert!(h.now.x >= last && h.now.x <= to.x + 1e-4, "{:?}", h.now); last = h.now.x } assert!(h.now.distance(to) < 0.02, "a second is enough: {:?}", h.now);
        let mut slow = Head::default(); for _ in 0..20 { slow.step(to, 0.05) } assert!(slow.now.distance(h.now) < 0.01, "the same at 20 frames a second");
    }
    #[test] fn a_click_finds_the_switch_you_see() {
        for turn in [vec2(0., 0.), vec2(0.4, -0.3), vec2(-0.7, 0.2)] { for p in [vec2(320., 128.), vec2(200., 300.), vec2(480., 330.)] { let s = over(turn, p).unwrap(); assert!(under(turn, s).unwrap().distance(p) < 0.05, "{turn} {p}") } }
        assert!(under(vec2(2.5, 0.), MID).is_none(), "nothing to press behind you");
    }
}

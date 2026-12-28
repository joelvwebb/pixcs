//! The sights of the J-11 and the MiG-21.
use super::*;

const KMH: f32 = 3.6;
/// How far a needle of the landing aid stands from the middle, -1 to 1: across and up.
pub(super) fn needles(f: &Fight) -> Option<Vec2> { let j = &f.jets[0]; if j.gear_at <= 0.5 || j.ground { return None } let (out, side, up) = f.pad()?.off(j.pos); (out > 0. && out < 15000.).then(|| vec2(-side * 0.45, up * 0.7).clamp(Vec2::NEG_ONE, Vec2::ONE)) }

impl View {
    pub(super) fn stroke(&self, a: Vec2, b: Vec2, w: f32, c: Color) { if let Some((a, b)) = clip(a, b, vec2(236., 54.), vec2(404., 206.)) { draw_line(a.x, a.y, b.x, b.y, w, c) } }
    /// The sight of the J-11, after the real one: metric, with the horizon always level and the little aircraft banking.
    pub(super) fn flanker_hud(&self, f: &Fight, e: &Eye, plain: bool) {
        let j = &f.jets[0]; let head = j.heading(); let at = |x: f32, y: f32| vec2(x, y); let tri = |x: f32, y: f32| { self.line(at(x - 3., y + 5.), at(x, y)); self.line(at(x, y), at(x + 3., y + 5.)); self.line(at(x - 3., y + 5.), at(x + 3., y + 5.)) };
        self.line(at(284., 69.), at(356., 69.)); for i in -4..=4 { let h = (head / 10.).round() as i32 + i; let x = 320. + (h as f32 * 10. - head) * 2.; for (x, l) in [(x, 4.), (x + 10., 2.)] { if (x - 320.).abs() <= 36. { self.line(at(x, 69. - l), at(x, 69.)) } } if (x - 320.).abs() <= 33. { self.mid(&format!("{:02}", h.rem_euclid(36)), x, 56., GREEN) } } tri(320., 70.);
        let to = f.steer().1 - j.pos; let e1 = (to.x.atan2(to.y).to_degrees() - head + 540.).rem_euclid(360.) - 180.; draw_rectangle((320. + (e1 * 2.).clamp(-36., 36.) - 1.).round(), 70., 3., 3., GREEN);
        self.right(&format!("{:.0}", j.ias() * KMH), 276., 58., GREEN); self.line(at(246., 69.), at(277., 69.)); tri(264. + ((j.power - j.spool) * 24.).clamp(-12., 10.), 70.); let above = j.pos.z - f.land.height(j.pos.x, j.pos.y) - 2.; self.text(&if above < 1500. { format!("{:.0}P", above.max(0.)) } else { format!("{:.0}", j.pos.z) }, 364., 58., GREEN);      // speed over its trend, height above the sea or, with a P, above the ground
        let landing = j.gear_at > 0.5; let air = f.mode == Mode::Air && !landing && !j.ground; let ground = f.mode == Mode::Ground && !landing && !j.ground;
        let (b, a) = (-j.r.z).atan2(j.u.z).sin_cos(); let turned = |x: f32, y: f32| MID + vec2(x * a - y * b, x * b + y * a);
        if !plain { let up = j.f.z.asin().to_degrees(); let y = (128. + (up * 1.1).clamp(-40., 40.)).round(); self.line(at(272., y), at(300., y)); self.line(at(340., y), at(368., y)); self.text(&format!("{up:.0}"), 371., y - 3., GREEN);
            if !air { for k in [15f32, 30., 45., 60.] { for s in [-1., 1.] { let d = vec2(s * k.to_radians().cos(), k.to_radians().sin()); self.line(MID + d * 27., MID + d * if k == 30. || k == 60. { 34. } else { 31. }) } } } }
        for (p, q) in [((-23., 0.), (-7., 0.)), ((7., 0.), (23., 0.)), ((0., -7.), (0., -17.))] { self.line(turned(p.0, p.1), turned(q.0, q.1)) }
        if j.speed() > 15. { if let Some(p) = e.way(j.vel) { self.ring(p.clamp(at(243., 80.), at(397., 200.)), 4.) } }
        let near = f.lock.map(|l| f.jets[l].pos.distance(j.pos)); let arrow = |x: f32, y: f32, s: f32| { self.line(at(x, y), at(x + 9. * s, y)); self.line(at(x, y), at(x + 3. * s, y - 3.)); self.line(at(x, y), at(x + 3. * s, y + 3.)) };
        if air {
            self.line(at(250., 90.), at(250., 154.)); for i in 0..6 { self.line(at(250., 90. + i as f32 * 12.8), at(if i % 5 == 0 { 255. } else { 253. }, 90. + i as f32 * 12.8)) } let far = [10., 25., 50., 80.].into_iter().find(|k| near.unwrap_or(j.air().radar * NM) < k * 1000.).unwrap_or(80.); self.text(&format!("{far:.0}"), 240., 80., GREEN); if let Some(d) = near { arrow(252., 154. - (d / far / 1000.).min(1.) * 64., 1.); self.text(&format!("{:.1}", d / 1000.), 263., (150. - (d / far / 1000.).min(1.) * 64.).round(), GREEN) }
            if let Some(w) = f.window() { let y = |d: f32| 154. - (d / far / 1000.).min(1.) * 64.; self.line(at(246., y(w.sure)), at(250., y(w.sure))); self.line(at(244., y(w.far)), at(250., y(w.far))) }      // the far limit, and the short mark of a good shot
            self.line(at(390., 90.), at(390., 154.)); self.line(at(390., 154.), at(396., 154.)); if let Some(l) = f.lock { let shut = about(f, l).1 / KT * KMH; arrow(388., 154. - (shut / 3000.).clamp(0., 1.) * 64., -1.) }
            if let Some(t) = f.missiles.iter().filter(|m| m.from == 0 && !m.enemy == !j.enemy).filter_map(|m| { let t = &f.jets[m.target?]; let d = t.pos - m.pos; Some(d.length() / (m.vel - t.vel).dot(d.normalize_or_zero()).max(50.)) }).min_by(f32::total_cmp) { self.line(at(296., 80.), at(296. + (t * 2.4).min(48.), 80.)) }
            self.mid("ИЗЛ", 320., 193., GREEN);
        } else if !ground { self.line(at(390., 96.), at(390., 160.)); for y in [96., 112., 128., 144., 160.] { self.line(at(390., y), at(if y == 128. { 396. } else { 393. }, y)) } arrow(388., 128. - (j.vel.z / 60.).clamp(-1., 1.) * 32., -1.); if !j.ground { self.mid(&format!("{:.1}", to.truncate().length() / 1000.), 320., 193., GREEN) } }
        if let Some(n) = needles(f) { let c = MID; self.line(c + vec2(n.x * 24., -22.), c + vec2(n.x * 24., 22.)); self.line(c + vec2(-22., n.y * 22.), c + vec2(22., n.y * 22.)) }
        if f.hold.speed.is_some() || f.hold.height.is_some() || f.hold.heading.is_some() { self.text("A", 242., 169., GREEN) } if air && f.lock.is_some() || ground && f.mark.is_some() { self.text("ATK", 242., 179., GREEN) }
        self.text(if landing { "ПOC" } else if air { if near.is_none_or(|d| d > 8000.) && f.arm.radar() { "ДBБ" } else { "БBБ" } } else if ground { "ЗEMЛЯ" } else { "MPШ" }, 242., 189., GREEN);
        if air || ground { let left = if f.arm == Arm::Gun { j.rounds as u32 } else { j.stores[f.arm as usize] }; let s = format!("{} {left}", match f.arm { Arm::Gun => "BПY", Arm::Aim9 => if j.make() > 88 { "74" } else if j.make() == 15 { "60" } else { "73" }, Arm::Aim120 => if j.make() > 88 { "77" } else if j.make() == 15 { "40P" } else { "27P" }, Arm::Phoenix => if j.make() > 88 { "37" } else { "33" }, Arm::Rocket => "HP", Arm::Rockeye => "PБK", _ => "AБ" }); self.right(&s, 398., 189., GREEN); if f.safe().is_some() { let w = self.width(&s); self.line(at(398. - w, 185.), at(398., 199.)); self.line(at(398. - w, 199.), at(398., 185.)) } else if f.ready() { self.mid("ПP", 320., 181., GREEN) } }
        self.aim(f, e, false);
    }
    /// The MiG-21 has no numbers in its sight: a net engraved for every weapon, and a yellow mark that moves.
    pub(super) fn fishbed_sight(&self, f: &Fight, e: &Eye) {
        let j = &f.jets[0]; let net = Color { a: 0.85, ..rgb(0xb4c653) }; let line = |a: f32, b: f32, c: f32, d: f32| self.stroke(MID + vec2(a, b), MID + vec2(c, d), 0.8, net); let polar = |r: f32, t: f32| { let t = t.to_radians(); (t.sin() * r, t.cos() * r) };
        line(0., -32., 0., -4.); for y in [-28., -14.] { line(-2.5, y, 2.5, y) } for s in [-1., 1.] { line(4. * s, 0., 8. * s, 0.); line(10. * s, 0., 14. * s, 0.); line(14.5 * s, -3., 14.5 * s, 3.); line(29. * s, -2.5, 29. * s, 2.5);
            for y in [7., 14., 21.] { line(1.5 * s, y, 4. * s, y) } line(15. * s, 15., 54. * s, 54.); for k in [20., 25., 41., 50.] { line((k - 1.3) * s, k + 1.3, (k + 1.3) * s, k - 1.3) } line(50. * s, 58., 58. * s, 50.); line(19. * s, 46., 14. * s, 33.); line(29. * s, 71., 24. * s, 60.); }
        for y in [8., 17.] { line(-2., y - 2., 2., y + 2.); line(-2., y + 2., 2., y - 2.) } line(0., 21., 0., 75.); for i in 0..7 { let w = if i % 2 == 0 { 4. } else { 2.4 }; line(-w, 28.5 + i as f32 * 7.1, w, 28.5 + i as f32 * 7.1) }
        for (r, ends, step) in [(43.5, 96, 18), (71., 52, 15)] { for t in (-ends..=ends).filter(|t| (t + ends) % step < step / 2) { let (p, q) = (polar(r, t as f32), polar(r, t as f32 + 1.)); line(p.0, p.1, q.0, q.1) } }
        let busy = f.mode != Mode::Nav && !j.ground && j.gear_at <= 0.5; let near = f.lock.map(|l| (f.jets[l].pos.distance(j.pos), l)).filter(|_| f.mode == Mode::Air); let (lo, hi) = (vec2(246., 66.), vec2(394., 196.));
        let p = if !busy { MID } else { match f.arm { Arm::Gun => self.lead(f, e).map_or(MID, |q| q.0), Arm::Aim9 => near.filter(|_| f.tone >= 0.4).and_then(|(_, l)| e.see(f.jets[l].pos)).map_or(MID, |q| q.0), _ => e.see(f.impact().0).map_or(MID, |q| q.0) } }.clamp(lo, hi);
        let r = near.filter(|_| busy).map_or(9., |(d, _)| (5. * FOCAL / d.max(1.)).clamp(5., 22.)); let glow = rgb(0xffdf52); draw_circle(p.x, p.y, 1.1, glow);      // the ring of diamonds shrinks and grows with the distance, to fit round the wings
        for i in 0..8 { let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4 + 0.39); let n = d.perp() * 0.9; let c = p + d * (r + 1.8); draw_triangle(c - d * 2., c + n, c + d * 2., glow); draw_triangle(c - d * 2., c - n, c + d * 2., glow) }
    }
}

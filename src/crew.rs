//! The people, trucks and parked aircraft of the flight decks and airfields. Only for the eye: where everyone is follows from the time alone, so nothing has to be stored or sent to other players.
//! Shirts tell the job, as on the real ships: yellow directs, green runs catapults and hooks, red arms, purple fuels, blue moves aircraft, brown looks after them, white keeps watch.
use crate::{deck::{Deck, Style}, land::Base, ramp::spot, sim::{field, Fight, Jet, AIR}, start::cart};
use macroquad::math::{vec2, Vec2, Vec3};

/// Something to draw: the model, where, and which way it faces.
pub struct Extra { pub name: &'static str, pub at: Vec3, pub f: Vec3 }
enum Job { /// Between two places, with a rest at both ends.
    Walk(char, Vec2, Vec2), Push(char, Vec2, Vec2), Drive(&'static str, Vec2, Vec2), /// Stays, looking towards the second place.
    Stand(&'static str, Vec2, Vec2) }
use Job::*;
const fn v(x: f32, y: f32) -> Vec2 { vec2(x, y) }
const US: &[Job] = &[Walk('p', v(17., -72.), v(17., -104.)), Walk('b', v(16., -120.), v(14., -84.)), Walk('n', v(19., 2.), v(19., 34.)), Walk('w', v(21., -28.), v(21., -56.)), Walk('g', v(5., 36.), v(3., 58.)), Walk('y', v(15., -62.), v(11., -34.)), Walk('r', v(20., -20.), v(18., 12.)), Walk('n', v(34., 44.), v(33., 12.)), Push('r', v(17., -26.), v(17., 30.)), Push('b', v(13., -76.), v(12., -48.)), Drive("tug", v(10., -72.), v(10., -18.)), Drive("lift", v(18., -64.), v(18., -36.)),
    Stand("w_stand", v(-21., -128.), v(8., -166.)), Stand("w_stand", v(-22.5, -126.), v(8., -166.)), Stand("g_stand", v(-21.5, -124.), v(8., -166.)), Stand("g_stand", v(20.5, -46.), v(0., -40.)), Stand("p_stand", v(20.6, -44.2), v(20., -60.)), Stand("r_stand", v(19.2, -45.), v(30., -45.)), Stand("n_stand", v(20., -98.), v(25., -92.)), Stand("b_stand", v(19., -117.), v(23., -110.)), Stand("tug", v(20.5, -34.), v(20.5, 0.)), Stand("cart", v(20., -51.), v(20., 0.)), Stand("cart", v(20., -54.5), v(20., 0.))];
const RED: &[Job] = &[Walk('p', v(17., -66.), v(17., -96.)), Walk('b', v(16., -112.), v(17., -78.)), Walk('n', v(18., 14.), v(18., 34.)), Walk('w', v(21., -12.), v(21., -48.)), Walk('g', v(2., 24.), v(2., 42.)), Walk('y', v(12., -56.), v(12., -30.)), Walk('r', v(18., -14.), v(16., 8.)), Walk('n', v(32., 30.), v(31., 4.)), Push('r', v(14., -20.), v(17., 26.)), Push('b', v(15., -78.), v(14., -50.)), Drive("tug", v(13., -88.), v(8., -20.)), Drive("lift", v(18., -52.), v(18., -20.)),
    Stand("w_stand", v(-23., -104.), v(4., -150.)), Stand("w_stand", v(-24.5, -102.), v(4., -150.)), Stand("g_stand", v(-23.5, -100.), v(4., -150.)), Stand("g_stand", v(22., -28.), v(0., -28.)), Stand("p_stand", v(22.1, -26.2), v(20., -40.)), Stand("n_stand", v(20., -110.), v(27., -106.)), Stand("tug", v(21.5, -6.), v(21.5, 20.)), Stand("cart", v(21., -36.), v(21., 0.)), Stand("cart", v(21., -40.), v(21., 0.))];
const FIELD: &[Job] = &[Walk('n', v(142., -140.), v(142., -70.)), Walk('p', v(150., 60.), v(188., 84.)), Walk('r', v(146., 30.), v(146., 130.)), Walk('g', v(186., -120.), v(150., -40.)), Walk('w', v(230., 10.), v(160., 6.)), Walk('b', v(196., -240.), v(152., -236.)), Walk('n', v(158., -318.), v(158., -270.)), Walk('g', v(228., 210.), v(170., 150.)), Push('r', v(196., -60.), v(150., -100.)), Push('r', v(190., 70.), v(148., 104.)), Push('b', v(200., 160.), v(150., 170.)),
    Drive("bowser", v(205., -200.), v(205., 170.)), Drive("tug", v(192., -320.), v(192., -20.)), Drive("lift", v(222., -84.), v(222., -20.)), Drive("tug", v(180., 200.), v(180., 30.)), Stand("bowser", v(214., 60.), v(214., 100.)), Stand("pallet", v(228., -30.), v(300., -30.)), Stand("pallet", v(228., -26.), v(300., -26.)), Stand("pallet", v(232., -28.), v(300., -28.)), Stand("cart", v(150., -124.), v(120., -124.)), Stand("cart", v(150., 118.), v(120., 118.)), Stand("n_stand", v(148., -120.), v(120., -110.)), Stand("r_stand", v(149., -127.), v(150., -124.)), Stand("g_stand", v(226., -33.), v(228., -30.)), Stand("w_stand", v(284., 12.), v(120., 0.))];
/// Aircraft that never leave: where they stand on a deck, and what they are.
pub fn parked(d: &Deck) -> Vec<(usize, Vec2)> {
    use crate::{land::here, vietnam::*}; let k = if here().modern() { [70, 71, 72] } else if here().gulf() { [54, 13, 16] } else if here().cold() { [crate::arctic::F14A, 13, 16] } else if !here().nam() { [0, 5, 13] } else if here().year < 1970 { [A4, A6A, A1] } else { [A4, A6A, A7] };
    if d.style() == Style::Straight { vec![] } else if d.style() == Style::Ski { let k = if d.name.contains("Hermes") { crate::falk::GR3 } else { 94 }; vec![(94, v(12., 52.)), (k, v(12., 66.))] } else if d.red { { let k = if here().modern() { 81 } else { 9 }; vec![(k, v(27., 12.)), (k, v(27., -106.))] } } else { k.into_iter().zip([v(25., -92.), v(23., -110.), v(21., -129.)]).collect() }
}

fn step(who: char, t: f32) -> &'static str { let k = ((t * 1.8) as i32 & 1) as usize; let v = match who { 'y' => ["y_walk", "y_walk2"], 'g' => ["g_walk", "g_walk2"], 'r' => ["r_walk", "r_walk2"], 'p' => ["p_walk", "p_walk2"], 'b' => ["b_walk", "b_walk2"], 'n' => ["n_walk", "n_walk2"], _ => ["w_walk", "w_walk2"] }; v[k] }
fn still(who: char) -> &'static str { match who { 'y' => "y_stand", 'g' => "g_stand", 'r' => "r_stand", 'p' => "p_stand", 'b' => "b_stand", 'n' => "n_stand", _ => "w_stand" } }
/// Where someone is who goes to and fro: the place, the direction, and whether they are under way.
fn to_and_fro(a: Vec2, b: Vec2, speed: f32, rest: f32, t: f32) -> (Vec2, Vec2, bool) { let (d, go) = ((b - a).normalize(), a.distance(b) / speed); let s = t.rem_euclid(2. * (go + rest)); let (back, s) = (s >= go + rest, s % (go + rest)); let k = (s / go).min(1.); (if back { b.lerp(a, k) } else { a.lerp(b, k) }, if back { -d } else { d }, s < go) }
/// Everyone in a list, in metres from the middle of the ship or runway. `jets` are the aircraft on the ground there: people step out of their way.
fn work(jobs: &[Job], t: f32, jets: &[(Vec2, Vec2)], ours: bool, out: &mut dyn FnMut(&'static str, Vec2, Vec2)) {
    for (i, job) in jobs.iter().enumerate() {
        let t = t + i as f32 * 17.3; // people step aside, across the way of an aircraft, so nobody is ever driven along in front of one
        let clear = |p: Vec2| jets.iter().fold(p, |p, (j, f)| { let r = vec2(f.y, -f.x); let d = p - *j; let (a, l) = (d.dot(*f), d.dot(r)); let need = 12. * (1. - (a / 17.).powi(2)).max(0.).sqrt(); if l.abs() < need { p + r * (need.copysign(l) - l) } else { p } });
        match job {
            Walk(who, a, b) => { let (p, d, go) = to_and_fro(*a, *b, 1.5, 7., t); out(if go { step(*who, t) } else { still(*who) }, clear(p), d) }
            Push(who, a, b) => { let (p, d, go) = to_and_fro(*a, *b, 1.1, 14., t); let q = clear(p); out("cart", q + d * 2.4, d); out(if !go { still(*who) } else if *who == 'r' { "r_push" } else { "b_push" }, q, d) }
            Drive(name, a, b) => { let (p, d, _) = to_and_fro(*a, *b, 4., 16., t); if clear(p) == p { out(truck(name, ours), p, d) } }
            Stand(name, a, b) => { let p = clear(*a); if p == *a || name.contains('_') { out(truck(name, ours), p, (*b - *a).normalize()) } }
        }
    }
}
fn truck(name: &'static str, ours: bool) -> &'static str { match (name, ours) { ("bowser", true) => "bowser_b", ("bowser", false) => "bowser_r", _ => name } }

/// Everyone at work near `eye`.
pub fn hands(f: &Fight, eye: Vec3) -> Vec<Extra> {
    let mut all = vec![]; let me = &f.jets[0];
    for d in f.decks.iter().filter(|d| d.pos.distance(eye) < 1500.) {
        let jets: Vec<&Jet> = f.jets.iter().filter(|j| j.ground && !j.dead && d.over(j.pos)).collect(); let near: Vec<(Vec2, Vec2)> = jets.iter().map(|j| { let q = d.local(j.pos); (q, (d.local(j.pos + j.f * 9.) - q).normalize_or(Vec2::Y)) }).chain(parked(d).iter().map(|p| (p.1, Vec2::Y))).collect();
        let at = |q: Vec2| { let p = d.world(q); p.truncate().extend(p.z + d.high(p).0 - crate::deck::HIGH) }; let mut put = |name, p: Vec2, w: Vec2| if d.over(d.world(p)) { all.push(Extra { name, at: at(p), f: d.world(p + w) - d.world(p) }) };
        work(if d.style() == Style::Ramp { RED } else { US }, f.t, &near, !d.red, &mut put); launch(d, &jets, f.t, &mut put);
        // someone runs in to free the hook, and before the days of the mirror a landing officer held up his paddles
        for j in jets.iter().filter(|j| j.wire.is_some()) { let q = d.local(j.pos); put("g_walk", q + vec2(3. + j.speed().min(20.) * 0.7, -8.), vec2(-1., 0.)) }
        if !d.red && crate::land::here().year < 1955 { let mut q = vec2(-30., -84.); while q.x < -4. && !d.over(d.world(q - vec2(1.5, 0.))) { q.x += 1. } put(if f.t % 3. < 2. { "y_out" } else { "y_up" }, q, vec2(0.15, -1.).normalize()) }
    }
    let b = Base::near(eye); if b.at.distance(eye.truncate()) < 1800. {
        let near: Vec<(Vec2, Vec2)> = f.jets.iter().filter(|j| j.ground && !j.dead).map(|j| { let q = b.local(j.pos); (q, (b.local(j.pos + j.f * 9.) - q).normalize_or(Vec2::Y)) }).filter(|q| q.0.length() < 1500.).collect(); let mut put = |name: &'static str, p: Vec2, w: Vec2| { let at = b.world(p.x, p.y); /* overalls before the days of coloured jerseys */ let name = match name.split_once('_') { Some(("g" | "r" | "p" | "b" | "w", pose)) if crate::land::here().props() => match pose { "stand" => "n_stand", "walk" => "n_walk", "walk2" => "n_walk2", _ => name }, _ => name }; all.push(Extra { name, at, f: b.world(p.x + w.x, p.y + w.y) - at }) }; work(FIELD, f.t, &near, b.ours, &mut put)
    }
    if !me.dead && f.over.is_none() && me.pos.distance(eye) < 1500. { f.round_the_stand(&mut all) }
    all
}
/// Round a catapult or launch position with someone on it: one checks the nose wheel, two stay clear of the wing, and the shooter kneels and points when the engines are up.
fn launch(d: &Deck, jets: &[&Jet], t: f32, put: &mut dyn FnMut(&'static str, Vec2, Vec2)) {
    for (i, c) in d.cats().iter().enumerate() {
        let on = jets.iter().find(|j| d.local(j.pos).distance(*c) < 9.); let out = if i == 0 { 1. } else { -1. }; let run = on.is_some_and(|j| j.spool > 0.8); let shooter = *c + vec2(out * 11., 13.); let to = (*c - shooter).normalize();
        put(match on { Some(_) if run => "y_kneel", Some(_) if t % 1.6 < 0.8 => "y_up", Some(_) => "y_out", None => "y_stand" }, shooter, if run { vec2(0., 1.) } else { to });
        if on.is_some() && !run { put("g_kneel", *c + vec2(out * 2.2, 5.5), vec2(-out, 0.)) } else { put("g_stand", *c + vec2(out * 11.5, 6.), vec2(-out, 0.)) } put("w_stand", *c + vec2(out * 11., -9.), vec2(-out, 0.3).normalize()); put("g_stand", *c + vec2(out * 10., 2.), vec2(-out, 0.))
    }
}
impl Fight {
    /// The crew of this aircraft: a chief in front, one at the wheels, the power unit with its cable, and on a deck the directors, each at a fixed place.
    pub(crate) fn round_the_stand(&self, all: &mut Vec<Extra>) {
        let me = &self.jets[0]; let mut put = |deck: Option<usize>, name: &'static str, q: Vec2, w: Vec2| { let (at, to) = match deck { Some(k) => { let d = &self.decks[k]; if !d.over(d.world(q)) { return } let p = d.world(q); (p.truncate().extend(p.z + d.high(p).0 - crate::deck::HIGH), d.world(q + w) - p) } None => (q.extend(self.land.height(q.x, q.y)), w.extend(0.)) }; all.push(Extra { name, at, f: to.normalize_or(Vec3::Y) }) };
        let side = |f: Vec2| vec2(f.y, -f.x); let here = |deck: Option<usize>| deck.map_or(me.pos.truncate(), |k| self.decks[k].local(me.pos));
        if let Some(s) = &self.stand {
            let (f, r) = (s.f, side(s.f)); let p = here(s.deck); let away = p.distance(s.at); let wide = AIR[me.kind].area().sqrt() * 0.9; let nose = s.at + f * (9. + wide * 0.8) - r * 3.; let gone = s.lit.map_or(0., |t| ((self.t - t) / 9.).clamp(0., 1.));
            let c = |jersey: &'static str, plain: &'static str| if s.deck.is_some() { jersey } else { plain };
            // the chief watches the start, waves the aircraft out, salutes, and stays where it stood
            let pose = if !me.turning && me.lit < 1. { c("y_stand", "n_stand") } else if me.lit < 1. { if self.t % 0.9 < 0.45 { c("y_up", "n_up") } else { c("y_stand", "n_stand") } } else if away < 12. { if self.t % 1.4 < 0.7 { c("y_up", "n_up") } else { c("y_out", "n_out") } } else if away < 70. { "n_salute" } else { c("y_stand", "n_stand") }; put(s.deck, pose, nose, (p - nose).normalize_or(-f));
            // one takes the chocks away and walks clear of the wing
            let wheel = s.at - f * 0.6 + r * 2.4; let clear = s.at - f * 5. + r * (wide + 5.); let q = wheel.lerp(clear, gone); let (name, w) = if gone == 0. { (c("b_kneel", "n_kneel"), -r) } else if gone < 1. { (if self.t % 1. < 0.5 { c("b_walk", "n_walk") } else { c("b_walk2", "n_walk2") }, clear - wheel) } else { (c("b_stand", "n_stand"), f) }; if away < 3. || gone >= 1. { put(s.deck, name, q, w) }
            if cart(me.kind) { let near = s.at - r * (4.5 + wide * 0.35) + f * 2.; let far = near - r * 6. - f * 9.; let q = near.lerp(far, ((gone - 0.3) / 0.7).max(0.)); put(s.deck, if gone < 0.25 { "power_on" } else { "power" }, q, r); put(s.deck, if gone > 0.3 && gone < 1. { c("g_push", "n_push") } else { c("g_stand", "n_stand") }, q - r * 2.2 - f * 0.5, if gone > 0.3 && gone < 1. { far - near } else { r }) }
            // on a deck one yellow shirt hands you on to the next
            if !self.inbound { let next = s.posts.iter().position(|(_, goal)| p.distance(*goal) > 7. && !s.posts.iter().any(|(_, g)| g != goal && p.distance(*g) < 7. && s.posts.iter().position(|q| q.1 == *g) > s.posts.iter().position(|q| q.1 == *goal))); if away > 12. || next.is_some() { for (i, (at, goal)) in s.posts.iter().enumerate() { let near = p.distance(*goal); let w = (p - *at).normalize_or(-f); put(s.deck, if near < 9. { "y_out" } else if Some(i) == next && near < 90. && me.lit >= 1. && self.t % 1.4 < 0.7 { "y_up" } else { "y_stand" }, *at, w) } } }
        }
        // coming home: one person at the parking place brings you in
        if self.inbound && me.ground && me.cat.is_none() { if let Some(z) = self.taxi().last().copied() { let deck = self.decks.iter().position(|d| d.over(z)); let goal = deck.map_or(z.truncate(), |k| self.decks[k].local(z)); let p = here(deck); let f = if let (Some(b), None) = (self.stands_at().and_then(field), deck) { let (_, turn) = spot(None, me.kind, 0); let a = (b.heading + turn).to_radians(); vec2(a.sin(), a.cos()) } else { (goal - p).normalize_or(Vec2::Y) };
            let from = if deck.is_some() { goal + vec2(3., 12.) } else { goal + f * 13. }; if p.distance(goal) < 220. { let c = |j: &'static str, n: &'static str| if deck.is_some() { j } else { n }; put(deck, if p.distance(goal) < 5. { c("y_out", "n_out") } else if self.t % 1.4 < 0.7 { c("y_up", "n_up") } else { c("y_stand", "n_stand") }, from, (p - from).normalize_or(-f)) } } }
    }
}
/// Which aircraft stand about on an airfield.
pub fn fleet(ours: bool, i: usize) -> usize { let v: Vec<usize> = (0..AIR.len()).filter(|k| crate::sim::is_red(*k) != ours && crate::sim::at_war(*k) && (!AIR[*k].sea || crate::land::here().decks.is_empty() || !ours && crate::land::here().pac() || crate::land::here().falk()) && !crate::japan::hauls(*k) && crate::helo::of(*k).is_none()).collect(); v[i / 2 % v.len()] }

#[cfg(test)]
mod tests { use crate::land::here;
    use super::*; use crate::sim::{self, Ctl, Mission, liaoning, shore};
    #[test] fn everyone_stays_on_deck_and_out_of_the_way() {
        for (jobs, d) in [(US, Deck::new("a b", vec2(0., 0.), 20.)), (RED, Deck::red("a b", here().north, 150.))] { for i in 0..600 { let mut n = 0; work(jobs, i as f32 * 0.7, &[(vec2(18., 6.), Vec2::Y)], true, &mut |name, p, w| { n += 1; assert!(d.over(d.world(p)), "{name} at {p} is over the side"); assert!(p.distance(vec2(18., 6.)) > 7. && (w.length() - 1.).abs() < 0.01, "{name} at {p}"); let s = d.strip(d.world(p)); assert!(s.x.abs() > 12. || s.y > 200., "{name} at {p} stands on the landing strip") }); assert!(n > 15) } }
    }
    #[test] fn someone_meets_the_player() {
        for (make, start) in [(0, shore() - 1), (0, 0), (9, liaoning()), (2, shore())] { let mut f = Fight::plan(Mission::Free, false, 3, start, sim::loads(make)[0].1, 1).flying(make); f.jets.truncate(1); f.climb_in(false); f.step(Ctl::default(), 0.03); let v = hands(&f, f.jets[0].pos); assert!(v.len() > 20, "{}", v.len()); assert!(v.iter().any(|e| (e.name.starts_with("y_") || e.name.starts_with("n_")) && e.at.distance(f.jets[0].pos) < 40.)); for e in &v { assert!(e.at.is_finite() && (e.f.length() - 1.).abs() < 0.02, "{} {:?}", e.name, e.f) } }
    }
    #[test] fn the_crew_stays_where_the_aircraft_stood() {
        crate::land::go("taiwan"); for (make, start) in [(0, 0), (1, shore())] { let mut f = Fight::plan(Mission::Free, false, 3, start, sim::loads(make)[0].1, 1).flying(make); f.jets.truncate(1); f.park(start, 1); f.climb_in(false); let home = f.jets[0].pos; let near = |f: &Fight| { let mut v = vec![]; f.round_the_stand(&mut v); v }; let v = near(&f); assert!(v.len() > 1); if make == 1 { assert!(v.iter().any(|e| e.name == "power_on")) }
            f.jets[0].lit = 1.; f.jets[0].turning = true; f.stand.as_mut().unwrap().lit = Some(-99.); let before: Vec<Vec3> = near(&f).iter().map(|e| e.at).collect(); let to = f.taxi(); for p in to { f.jets[0].pos = p + Vec3::Z * 2.; let v = near(&f); for e in &v { assert!(before.iter().any(|b| b.distance(e.at) < 0.1), "{} came along", e.name) } if start != 0 { assert!(v.iter().all(|e| e.at.distance(home) < 40.), "someone stands by the runway") } } }
    }
}

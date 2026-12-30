//! The people, trucks and parked aircraft of the flight decks and airfields. Only for the eye: where everyone is follows from the time alone, so nothing has to be stored or sent to other players.
//! Shirts tell the job, as on the real ships: yellow directs, green runs catapults and hooks, red arms, purple fuels, blue moves aircraft, brown looks after them, white keeps watch.
use crate::{deck::{Deck, Style}, land::Base, sim::{Fight, Jet, AIR}};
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
const FIELD: &[Job] = &[Walk('n', v(142., -140.), v(142., -70.)), Walk('p', v(150., 60.), v(188., 84.)), Walk('r', v(146., 30.), v(146., 130.)), Walk('g', v(186., -120.), v(150., -40.)), Walk('w', v(230., 10.), v(160., 6.)), Walk('b', v(196., -240.), v(152., -236.)), Walk('y', v(110., -290.), v(110., -230.)), Walk('n', v(158., -318.), v(158., -270.)), Walk('g', v(228., 210.), v(170., 150.)), Push('r', v(196., -60.), v(150., -100.)), Push('r', v(190., 70.), v(148., 104.)), Push('b', v(200., 160.), v(150., 170.)),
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
fn work(jobs: &[Job], t: f32, jets: &[Vec2], ours: bool, out: &mut dyn FnMut(&'static str, Vec2, Vec2)) {
    for (i, job) in jobs.iter().enumerate() {
        let t = t + i as f32 * 17.3; let clear = |p: Vec2| jets.iter().fold(p, |p, j| { let d = p - *j; if d.length() < 11. { *j + d.normalize_or(vec2(1., 0.)) * 11. } else { p } });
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
        let jets: Vec<&Jet> = f.jets.iter().filter(|j| j.ground && !j.dead && d.over(j.pos)).collect(); let near: Vec<Vec2> = jets.iter().map(|j| d.local(j.pos)).chain(parked(d).iter().map(|p| p.1)).collect();
        let at = |q: Vec2| { let p = d.world(q); p.truncate().extend(p.z + d.high(p).0 - crate::deck::HIGH) }; let mut put = |name, p: Vec2, w: Vec2| if d.over(d.world(p)) { all.push(Extra { name, at: at(p), f: d.world(p + w) - d.world(p) }) };
        work(if d.style() == Style::Ramp { RED } else { US }, f.t, &near, !d.red, &mut put); launch(d, &jets, f.t, &mut put)
    }
    let b = Base::near(eye); if b.at.distance(eye.truncate()) < 1800. {
        let near: Vec<Vec2> = f.jets.iter().filter(|j| j.ground && !j.dead).map(|j| b.local(j.pos)).filter(|q| q.length() < 1500.).collect(); let mut put = |name: &'static str, p: Vec2, w: Vec2| { let at = b.world(p.x, p.y); /* overalls before the days of coloured jerseys */ let name = match name.split_once('_') { Some(("g" | "r" | "p" | "b" | "w", pose)) if crate::land::here().props() => match pose { "stand" => "n_stand", "walk" => "n_walk", "walk2" => "n_walk2", _ => name }, _ => name }; all.push(Extra { name, at, f: b.world(p.x + w.x, p.y + w.y) - at }) }; work(FIELD, f.t, &near, b.ours, &mut put)
    }
    // the director shows the player the next turn
    if me.ground && !me.dead && me.cat.is_none() && f.over.is_none() { let way = f.taxi(); if let [.., a, z] = way[..] { let goal = if way.len() > 2 && way[1].distance(me.pos) > 25. { way[1] } else { z }; let from = if goal == z { a } else { me.pos }; let w = (goal - from).truncate().normalize_or(me.f.truncate()).extend(0.); let side = me.r.truncate().normalize_or(Vec2::X).extend(0.); let p = goal + w * 15. - side * 5.; let deck = f.decks.iter().find(|d| d.over(goal)); let z = if let Some(d) = deck { if !d.over(p) { return all } d.high(p).0 } else { f.land.height(p.x, p.y) }; if goal.distance(me.pos) < 160. { all.push(Extra { name: if me.pos.distance(goal) < 6. { "y_out" } else if f.t % 1.4 < 0.7 { "y_up" } else { "y_stand" }, at: p.truncate().extend(z), f: (me.pos - p).truncate().normalize_or(Vec2::Y).extend(0.) }) } } }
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
/// Which aircraft stand about on an airfield.
pub fn fleet(ours: bool, i: usize) -> usize { let v: Vec<usize> = (0..AIR.len()).filter(|k| crate::sim::is_red(*k) != ours && crate::sim::at_war(*k) && (!AIR[*k].sea || crate::land::here().decks.is_empty() || !ours && crate::land::here().pac() || crate::land::here().falk()) && !crate::japan::hauls(*k) && crate::helo::of(*k).is_none()).collect(); v[i / 2 % v.len()] }

#[cfg(test)]
mod tests { use crate::land::here;
    use super::*; use crate::sim::{self, Ctl, Mission, liaoning, shore};
    #[test] fn everyone_stays_on_deck_and_out_of_the_way() {
        for (jobs, d) in [(US, Deck::new("a b", vec2(0., 0.), 20.)), (RED, Deck::red("a b", here().north, 150.))] { for i in 0..600 { let mut n = 0; work(jobs, i as f32 * 0.7, &[vec2(18., 6.)], true, &mut |name, p, w| { n += 1; assert!(d.over(d.world(p)), "{name} at {p} is over the side"); assert!(p.distance(vec2(18., 6.)) > 8. && (w.length() - 1.).abs() < 0.01, "{name} at {p}"); let s = d.strip(d.world(p)); assert!(s.x.abs() > 12. || s.y > 200., "{name} at {p} stands on the landing strip") }); assert!(n > 15) } }
    }
    #[test] fn someone_meets_the_player() {
        for (make, start) in [(0, shore() - 1), (0, 0), (9, liaoning()), (2, shore())] { let mut f = Fight::plan(Mission::Free, false, 3, start, sim::loads(make)[0].1, 1).flying(make); f.jets.truncate(1); f.step(Ctl::default(), 0.03); let v = hands(&f, f.jets[0].pos); assert!(v.len() > 20, "{}", v.len()); assert!(v.iter().any(|e| e.name.starts_with("y_") && e.at.distance(f.jets[0].pos) < 200.)); for e in &v { assert!(e.at.is_finite() && (e.f.length() - 1.).abs() < 0.02, "{} {:?}", e.name, e.f) } }
    }
}

//! Into the Merge: guns only, one against one or two against two, several matches side by side over one country. Everybody starts in the air, a few miles apart and nose to nose.
use crate::{land::{here, Land}, sim::{Fight, Jet, Mission, Role, AIR, CREW}, war::War};
use macroquad::math::{vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// Matches on a server: the first ones are duels, the others two against two. Together they have a place for everybody.
pub const BOUTS: usize = 9;
const DUELS: usize = 6;
pub const WINS: u32 = 3;
/// Guns are cold until the first pass, or for this long if somebody will not come.
pub const COLD: f32 = 60.;
/// A round that nobody wins is over after five minutes.
pub const LIMIT: f32 = 300.;
const APART: f32 = 6400.;
const GRID: f32 = 45000.;               // from one match to the next, too far to meddle
/// Whoever goes further from the middle than the second is out, and is told so from the first.
pub const FAR: (f32, f32) = (13000., 20000.);
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seat { pub name: String, pub kind: usize, pub ai: bool }
/// A match. `round` is 0 until it begins, `wait` the seconds to the next round. The rest is for the server.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bout { pub seats: Vec<Option<Seat>>, pub score: [u32; 2], pub round: u32, pub wait: f32, /// The two sides have met and the guns may fire.
    pub hot: bool, #[serde(skip)] pub t: f32, #[serde(skip)] pub end: f32 }
/// The aircraft of match `b`. Every place has its own row, and the sides take turns.
pub fn rows(b: usize) -> Range<usize> { if b < DUELS { let a = 1 + b * 2; a..a + 2 } else { let a = 1 + DUELS * 2 + (b - DUELS) * 4; a..a + 4 } }
pub fn bout(row: usize) -> usize { (0..BOUTS).find(|b| rows(*b).contains(&row)).unwrap_or(0) }
pub fn side(row: usize) -> bool { (row - rows(bout(row)).start) % 2 == 1 }
pub fn fresh() -> Vec<Bout> { (0..BOUTS).map(|b| Bout { seats: vec![None; rows(b).len()], ..Default::default() }).collect() }
/// Whatever has a gun of its own to aim. The heavy bombers have only gunners.
pub fn flies(kind: usize) -> bool { kind < AIR.len() && AIR[kind].rounds > 0. && crate::reich::beside(kind).is_none() }
/// The aircraft in place `row` at the start of a round.
pub fn jet(land: &Land, row: usize, kind: usize, enemy: bool) -> Jet {
    let b = bout(row); let n = row - rows(b).start; let away = if side(row) { 1. } else { -1. }; let mid = here().mid + vec2((b % 3) as f32 - 1., (b / 3) as f32 - 1.) * GRID; let z = (land.top(mid.x, mid.y) + 2500.).max(4000.); let p = mid + vec2((n / 2) as f32 * 150., away * APART / 2.); let a = &AIR[kind];
    let mut j = Jet::new(p.extend(z), if side(row) { std::f32::consts::PI } else { 0. }, if a.prop { 120. } else { 230. }, enemy); (j.kind, j.easy, j.stores, j.rounds, j.post, j.foe) = (kind, a.easy, [0; crate::sim::SLOTS], a.rounds, mid.extend(z), None); j.fuel = j.full() * 0.6; if a.old { (j.flares, j.chaff) = (0, 0) } j
}
impl Bout {
    pub fn full(&self) -> bool { self.seats.iter().all(|s| s.is_some()) }
    /// What the lobby says about it.
    pub fn says(&self) -> String { let free = self.seats.iter().filter(|s| s.is_none()).count(); if self.round > 0 { format!("Round {}, {} to {}", self.round, self.score[0], self.score[1]) } else if free == 0 { format!("Begins in {:.0}", self.wait.ceil()) } else if free == self.seats.len() { "Empty".into() } else { format!("Needs {free} more") } }
}
impl Fight {
    /// The sky for it: this country with nobody in it, at the hour and in the weather of `w`.
    pub fn arena(w: &War, role: Role) -> Fight {
        let mut f = Fight::plan(Mission::War, false, 1, 0, [0; crate::sim::SLOTS], w.level).at_time(w.now() as f32, w.weather); (f.role, f.merge, f.range) = (role, true, None); f.targets.clear(); f.orders.clear(); f.tankers.clear(); f.decks.clear(); f.radio.clear(); f.jets.clear();
        for _ in 0..=CREW { let mut j = Jet::new(Vec3::ZERO, 0., 0., false); (j.dead, j.gone) = (true, true); f.jets.push(j) } f
    }
    /// Whether two in match `b` have just passed each other.
    pub(crate) fn met(&self, b: usize) -> bool { rows(b).any(|i| rows(b).any(|k| { let (a, e) = (&self.jets[i], &self.jets[k]); let d = e.pos - a.pos; side(i) != side(k) && !a.dead && !e.dead && d.length() < 2500. && d.dot(e.vel - a.vel) > 0. })) }
    /// Whom a computer pilot goes for: the nearest one against them in the same match.
    pub(crate) fn against(&self, i: usize) -> Option<usize> { let j = &self.jets[i]; rows(bout(i)).filter(|k| self.jets[*k].enemy != j.enemy && !self.jets[*k].dead).min_by(|a, b| self.jets[*a].pos.distance(j.pos).total_cmp(&self.jets[*b].pos.distance(j.pos))) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn every_place_belongs_to_one_match() { let v: Vec<usize> = (0..BOUTS).flat_map(rows).collect(); assert_eq!(v, (1..=CREW).collect::<Vec<_>>()); assert!((0..BOUTS).all(|b| rows(b).filter(|r| side(*r)).count() * 2 == rows(b).len())) }
    #[test] fn every_country_has_room_for_all_matches() { for w in &crate::land::WORLDS { crate::land::go(w.id); let f = Fight::arena(&War::new(3, 1), Role::Host); for r in 1..=CREW { let j = jet(f.land, r, 1, side(r)); let off = (j.pos.truncate() - w.mid).abs(); assert!(off.max_element() + FAR.1 < w.edge, "{}", w.id); assert!(j.pos.z > f.land.top(j.pos.x, j.pos.y) + 1000., "{}: place {r}", w.id) } } }
}

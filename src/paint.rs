//! The colours of other air forces and of real squadrons. art/paint.py works them out for each model; here they are chosen.
use crate::{land::here, looks::LOOKS};
use std::{collections::HashMap, sync::OnceLock};

/// The part of a model that is left out, by face, and what is painted on instead.
#[derive(serde::Deserialize)] pub struct Part { pub gone: Vec<usize>, pub new: Vec<crate::paint::Face> }
#[derive(serde::Deserialize)] pub struct Face { pub m: String, #[serde(default)] pub t: String, pub p: Vec<[f32; 3]>, pub c: Option<[f32; 3]> }
#[derive(serde::Deserialize)] pub struct Paint { pub body: String, pub nat: String, unit: String, wars: Vec<String>, pub swap: HashMap<String, String>, pub parts: HashMap<String, Part> }

/// A jet carries the number of its paint, one more than its place in this list. None yet is 0, and `PLAIN` is the paint of the model itself.
pub const PLAIN: u16 = u16::MAX;
pub fn all() -> &'static [Paint] { static ALL: OnceLock<Vec<Paint>> = OnceLock::new(); ALL.get_or_init(|| serde_json::from_str(include_str!("../assets/paints.json")).expect("paints.json")) }
/// What an aircraft can wear, anywhere or only in the war of this map.
pub fn choices(make: usize, anywhere: bool) -> Vec<u16> { all().iter().enumerate().filter(|(_, p)| p.body == LOOKS[make].body && (p.body != "blackhawk" || (p.nat == "china") == crate::sim::is_red(make)) && (anywhere || p.wars.iter().any(|w| w == here().id))).map(|(i, _)| i as u16 + 1).collect() }
/// Whether the paint of the model itself belongs to the war of this map. The Starfighter in the shop is Taiwan's.
pub fn at_home(make: usize) -> bool { LOOKS[make].body != "f104" || here().id == "taiwan" }
/// The squadron of a flight that has not been told: aircraft with the same `salt` belong together.
pub fn pick(make: usize, salt: usize) -> u16 { let v = choices(make, false); if v.is_empty() { if make >= 67 || !at_home(make) { choices(make, true).first().copied().unwrap_or(PLAIN) } else { PLAIN } } else { v[salt % v.len()] } }
pub fn get(paint: u16) -> Option<&'static Paint> { (paint != PLAIN).then(|| all().get((paint as usize).checked_sub(1)?)).flatten() }
impl Paint {
    /// What its own air force called the aircraft, where that was something else.
    pub fn name(&self) -> Option<&'static str> { match (self.body.as_str(), self.nat.as_str()) { ("f5", "canada") => Some("CF-5A"), ("f104", "canada") => Some("CF-104"), ("voodoo", "usa") => Some("F-101B"), _ => None } }
    /// Whose it is, for the player.
    pub fn title(&self) -> String { let nat = match self.nat.trim_end_matches("44").trim_end_matches("low") { "" => return self.unit.clone(), "usa" => return self.unit.clone(), "holland" => "Netherlands", "swiss" => "Switzerland", "newzealand" | "anzac" => "New Zealand", "ussr" => "Soviet Union", "gdr" => "East Germany", "southviet" => "South Vietnam", "korea" => "South Korea", "nkorea" => "North Korea", n => return format!("{}{}: {}", n[..1].to_uppercase(), &n[1..], self.unit) }; format!("{nat}: {}", self.unit) }
    /// How the choice is kept in the log, where it still holds when the list grows.
    pub fn key(&self) -> String { format!("{}/{}", self.body, self.unit) }
}
/// The numbers of the paints in the log.
pub fn from_log(log: &std::collections::BTreeSet<String>) -> [u16; crate::sim::AIR.len()] { std::array::from_fn(|make| choices(make, true).into_iter().find(|p| log.contains(&get(*p).unwrap().key())).unwrap_or(0)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_paint_fits() {
        assert!(!all().is_empty()); let mut seen = std::collections::HashSet::new();
        for p in all() { assert!(LOOKS.iter().any(|l| l.body == p.body), "{} is not flown", p.body); assert!(seen.insert(p.key()), "{} twice", p.key()); assert!(p.title().len() < 58, "{} is too long", p.title()); for w in &p.wars { assert!(crate::land::WORLDS.iter().any(|q| q.id == w) || w == "korea30", "{w}") } assert!(!p.swap.is_empty() || p.parts.values().any(|q| !q.new.is_empty()), "{} changes nothing", p.key()) }
        // the faces a paint takes away are counted in the models, so both files must come from the same export
        let m: serde_json::Value = serde_json::from_str(include_str!("../assets/models.json")).unwrap();
        for p in all().iter().filter(|p| !p.nat.is_empty() && !p.nat.starts_with("usa")) { for (part, q) in &p.parts { for (i, f) in m["models"][part].as_array().unwrap().iter().enumerate() { assert!(f["m"] != "starlow" || q.gone.contains(&i), "an American star is left on {}", p.key()) } } }
        crate::land::go("arctic75"); let v = choices(1, false); assert!(v.len() > 2 && v.len() < choices(1, true).len() && v.contains(&pick(1, 7)) && pick(25, 0) == PLAIN && get(PLAIN).is_none() && get(0).is_none());
        let log = [get(v[1]).unwrap().key()].into(); assert_eq!(from_log(&log)[1], v[1]); assert_eq!(from_log(&log)[2], 0)
    }
    #[test] fn nobody_flies_for_a_country_that_is_not_there() {
        let there: [(&str, &[&str]); 6] = [("taiwan", &["", "usa", "taiwan", "china"]), ("arctic75", &["", "usa", "norway", "canada", "denmark", "ussr", "britain", "uk"]), ("europe85", &["", "usa", "germany", "canada", "holland", "belgium", "britain", "uk", "denmark", "ussr", "gdr", "poland"]), ("bering65", &["", "usa", "canada", "ussr"]), ("vietnam66", &["", "usa", "southviet", "vietnam", "nvaf", "australia"]), ("sinai73", &["", "israel", "egypt", "syria"])];
        let mut bad = std::collections::BTreeSet::new(); for (id, who) in there { if !crate::land::WORLDS.iter().any(|w| w.id == id) { continue } crate::land::go(id); for make in (0..crate::sim::AIR.len()).filter(|k| crate::sim::at_war(*k)) { for salt in 0..6 { let p = pick(make, salt); if p == PLAIN { assert!(at_home(make), "{} on {id} wears the paint of Taiwan", crate::sim::AIR[make].name) } else { let q = get(p).unwrap(); let nat = q.nat.trim_end_matches("44").trim_end_matches("low"); if !who.contains(&nat) { bad.insert(format!("{id}: {} of {}", crate::sim::AIR[make].name, q.title())); } } } } }
        assert!(bad.is_empty(), "{bad:?}");
    }
}

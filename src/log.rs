//! What is kept between games: the pilot's log and the campaign, as small JSON files in the user's data folder.
use crate::sim::{Fight, Mission, AIR};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};
/// What the player has hung at each place, for every aircraft in AIR.
pub type Picks = [[usize; 5]; AIR.len()];
/// Where a push comes from: a button, or an axis pushed to one of its ends.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum In { Button(u8), Plus(u8), Minus(u8) }
/// What each device does, by its name and then by the names in `axes` and `acts`. A device that is not in here has the standard set.
// shortcut: two devices of the same name share one set, add the port when someone flies with twin sticks.
pub type Binds = BTreeMap<String, Vec<(In, String)>>;
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Log { pub flights: u32, pub won: u32, pub minutes: f32, pub jets: u32, pub ground: u32, pub landings: u32, pub traps: u32, pub picks: [usize; 5], pub star_picks: [usize; 5], pub red_picks: [usize; 5], pub red_star_picks: [usize; 5], pub more_picks: Vec<[usize; 5]>, pub best: BTreeMap<String, u32>, pub link: bool, pub code: u32, pub name: String, pub server: String, pub key: String, pub volume: Option<u32>, pub full: bool, pub hide_body: bool, pub no_check: bool, /// Controllers are left alone after a start that failed, until the player opens their page.
    pub no_pads: bool, pub show_me: bool, pub wing: Option<usize>, pub mates: Mates, pub level: Option<usize>, pub detail: Option<usize>, /// The look of 1.6 and before, for a slow computer.
    pub classic: Option<bool>, pub coats: std::collections::BTreeSet<String>, pub callsign: String, /// The person of pilot.rs, and what they wear in each uniform.
    pub person: Vec<u8>, pub gear: BTreeMap<String, Vec<u8>>, pub pads: Binds }
pub fn place() -> Option<PathBuf> { let dir = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| if cfg!(windows) { std::env::var_os("APPDATA").map(PathBuf::from) } else { Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")) })?; Some(dir.join("pixcs/log.json")) }
/// A file that cannot be read or understood, or that `sound` turns down, is put aside, never overwritten.
pub fn load<T: Default + serde::de::DeserializeOwned>(p: &Path, sound: impl Fn(&T) -> bool) -> T { let s = match fs::read(p) { Err(e) if e.kind() == std::io::ErrorKind::NotFound => return T::default(), s => s.ok() }; s.and_then(|s| serde_json::from_slice(&s).ok()).filter(sound).unwrap_or_else(|| { let _ = fs::rename(p, p.with_extension("bad")); T::default() }) }
pub fn save<T: serde::Serialize>(it: &T, p: &Path) -> std::io::Result<()> { if let Some(d) = p.parent() { fs::create_dir_all(d)? } let t = p.with_extension("new"); fs::write(&t, serde_json::to_string_pretty(it)?)?; fs::rename(t, p) }
/// The own load of each wingman, with the aircraft it was made for. None flies with the player's load.
pub type Mates = [Option<(usize, [usize; 5])>; crate::wing::WING];
impl Log {
    /// Choices from an edited file must still point at something.
    pub fn sound(&self) -> bool { self.volume.unwrap_or(0) <= 10 && self.level.unwrap_or(0) < 3 && self.detail.unwrap_or(0) < 3 && self.wing.unwrap_or(0) <= crate::wing::WING && self.mates.iter().flatten().all(|(make, v)| *make < AIR.len() && v.iter().zip(crate::sim::stations(*make)).all(|(p, s)| *p < s.1.len())) && self.all_picks().iter().enumerate().all(|(make, v)| v.iter().zip(crate::sim::stations(make)).all(|(p, s)| *p < s.1.len())) }
    /// The own load of each aircraft, in the order of `sim::AIR`.
    pub fn all_picks(&self) -> Picks { let mut v = [[0; 5]; AIR.len()]; (v[0], v[1], v[2], v[3]) = (self.picks, self.star_picks, self.red_picks, self.red_star_picks); for (a, b) in v[4..].iter_mut().zip(&self.more_picks) { *a = *b } v }
    pub fn keep_picks(&mut self, v: &Picks) { [self.picks, self.star_picks, self.red_picks, self.red_star_picks] = [v[0], v[1], v[2], v[3]]; self.more_picks = v[4..].to_vec() }
    pub fn add(&mut self, f: &Fight, name: &str) {
        let won = matches!(f.over, Some((true, _))); self.flights += 1; self.won += won as u32; self.minutes += f.t / 60.; self.jets += f.jets.iter().skip(1).filter(|j| j.dead && !j.drone && !j.gone).count() as u32; self.ground += f.targets.iter().filter(|q| q.hp <= 0. && !q.gone && f.foe(q.kind)).count() as u32;
        if let Some((_, _)) = f.landing { if f.decks.iter().any(|d| d.over(f.jets[0].pos)) { self.traps += 1 } else { self.landings += 1 } } if won || f.mission == Mission::Free { let b = self.best.entry(name.into()).or_default(); *b = f.score().max(*b) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_log_survives() {
        let d = std::env::temp_dir().join(format!("pixcs-log-{}", std::process::id())); let p = d.join("a/log.json"); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); let mut f = Fight::new(Mission::Demo, false, 1); f.over = Some((true, "Done.".into())); let mut l = Log::default(); l.add(&f, "First flight"); save(&l, &p).unwrap(); assert_eq!(load::<Log>(&p, Log::sound), l); assert_eq!(l.won, 1);
        fs::write(&p, "{broken").unwrap(); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); assert_eq!(fs::read_to_string(p.with_extension("bad")).unwrap(), "{broken"); fs::write(&p, "{\"picks\": [9, 9, 9, 9, 9]}").unwrap(); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); fs::write(&p, [0xff, b'{']).unwrap(); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); assert!(!p.exists() && fs::read(p.with_extension("bad")).unwrap()[0] == 0xff); fs::remove_dir_all(d).unwrap();
    }
}

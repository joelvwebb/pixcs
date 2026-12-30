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
pub struct Log { pub flights: u32, pub won: u32, pub minutes: f32, pub jets: u32, pub ground: u32, pub landings: u32, pub traps: u32, pub picks: [usize; 5], pub star_picks: [usize; 5], pub red_picks: [usize; 5], pub red_star_picks: [usize; 5], pub more_picks: Vec<[usize; 5]>, pub best: BTreeMap<String, u32>, pub link: bool, pub code: u32, pub name: String, pub server: String, /// Servers that the player has kept, for the list of servers.
    pub servers: Vec<Kept>, pub key: String, pub volume: Option<u32>, pub full: bool, pub hide_body: bool, pub no_check: bool, /// Controllers are left alone after a start that failed, until the player opens their page.
    pub no_pads: bool, pub show_me: bool, /// The engine runs already when the player climbs in.
    pub running: bool, pub wing: Option<usize>, pub mates: Mates, pub level: Option<usize>, pub detail: Option<usize>, /// The look of 1.6 and before, for a slow computer.
    pub classic: Option<bool>, pub coats: std::collections::BTreeSet<String>, pub callsign: String, /// The person of pilot.rs, and what they wear in each uniform.
    pub person: Vec<u8>, pub gear: BTreeMap<String, Vec<u8>>, pub pads: Binds, /// Since version 2.1: what was done in each aircraft, by its name, and the last flights, the newest at the end.
    pub craft: BTreeMap<String, Craft>, pub diary: Vec<Entry>, pub lost: u32, /// How often each thing was done that a feat or a medal is given for, and the campaigns served to the end, as "war uniform", with whether they were won.
    pub counts: BTreeMap<String, u32>, pub fought: BTreeMap<String, bool> }
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Craft { pub flights: u32, pub minutes: f32, pub jets: u32, pub ground: u32 }
/// A server that the player typed in or starred. The password is only here if the player asked for that.
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Kept { pub at: String, pub name: String, pub star: bool, pub word: String }
/// One line of the logbook. `day` counts from 1 January 1970.
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Entry { pub day: u32, pub war: String, pub make: String, pub task: String, pub minutes: f32, pub jets: u32, pub ground: u32, pub landing: String, pub won: bool, pub score: u32, pub end: String }
pub const LINES: usize = 60;
/// What `Log::count` knows, beside "flights", "won" and "jets" with an aircraft or a uniform behind them.
pub const COUNTS: [&str; 38] = ["hours", "won", "jets", "landings", "traps", "lessons", "types", "wars", "nations", "large", "guns", "gunner", "dodged", "vehicles", "trains", "ships", "bridges", "batteries", "stores", "perfect", "night traps", "night", "weather", "tanker", "shepherd", "support", "guard", "rescue", "jumps", "hurt", "reckoned", "jump jet", "campaign", "own", "online", "landed", "carried", "subs"];
pub fn place() -> Option<PathBuf> { let dir = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| if cfg!(windows) { std::env::var_os("APPDATA").map(PathBuf::from) } else { Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")) })?; Some(dir.join("pixcs/log.json")) }
/// A file that cannot be read or understood, or that `sound` turns down, is put aside, never overwritten.
pub fn load<T: Default + serde::de::DeserializeOwned>(p: &Path, sound: impl Fn(&T) -> bool) -> T { let s = match fs::read(p) { Err(e) if e.kind() == std::io::ErrorKind::NotFound => return T::default(), s => s.ok() }; s.and_then(|s| serde_json::from_slice(&s).ok()).filter(sound).unwrap_or_else(|| { let _ = fs::rename(p, p.with_extension("bad")); T::default() }) }
pub fn save<T: serde::Serialize>(it: &T, p: &Path) -> std::io::Result<()> { if let Some(d) = p.parent() { fs::create_dir_all(d)? } let t = p.with_extension("new"); fs::write(&t, serde_json::to_string_pretty(it)?)?; fs::rename(t, p) }
/// The own load of each wingman, with the aircraft it was made for. None flies with the player's load.
pub type Mates = [Option<(usize, [usize; 5])>; crate::wing::WING];
impl Log {
    /// Choices from an edited file must still point at something.
    pub fn sound(&self) -> bool { self.volume.unwrap_or(0) <= 10 && self.level.unwrap_or(0) < 3 && self.detail.unwrap_or(0) < 3 && self.wing.unwrap_or(0) <= crate::wing::WING && self.mates.iter().flatten().all(|(make, v)| *make < AIR.len() && v.iter().zip(crate::sim::stations(*make)).all(|(p, s)| *p < s.1.len())) && self.all_picks().iter().enumerate().all(|(make, v)| v.iter().zip(crate::sim::stations(make)).all(|(p, s)| *p < s.1.len())) }
    /// What the rank goes by: victories in the air and flights that end well count most.
    pub fn merit(&self) -> u32 { self.won * 3 + self.jets * 3 + self.ground + self.traps * 2 + self.landings + self.lessons() as u32 * 2 }
    /// Lessons of the flight school that were passed, and the stars for them.
    pub fn lessons(&self) -> usize { crate::school::LESSONS.iter().filter(|l| self.stars(l.name) > 0).count() }
    pub fn stars(&self, lesson: &str) -> usize { self.best.get(&format!("School: {lesson}")).map_or(0, |n| crate::school::stars(*n)) }
    /// How often something was done. Types, wars and air forces are counted from the flights in them.
    pub fn count(&self, key: &str) -> u32 { let kinds = |of: &dyn Fn(&str) -> bool| self.counts.keys().filter_map(|k| k.strip_prefix("flights ")).filter(|k| of(k)).count() as u32; match key { "hours" => (self.minutes / 60.) as u32, "won" => self.won, "jets" => self.jets, "landings" => self.landings, "traps" => self.traps, "lessons" => self.lessons() as u32, "types" => self.craft.len() as u32, "wars" => kinds(&|k| crate::land::WORLDS.iter().any(|w| w.id == k)), "nations" => kinds(&|k| !crate::land::WORLDS.iter().any(|w| w.id == k) && !AIR.iter().any(|a| a.name == k)), _ => self.counts.get(key).copied().unwrap_or(0) } }
    /// The campaign on the ready room's wall is over. True the first time, for whoever flew in it.
    pub fn served(&mut self, war: &str, kit: &str, won: bool) -> bool { let k = format!("{war} {kit}"); let new = self.fought.get(&k).is_none_or(|w| won && !w); if new { self.fought.insert(k, won); } new }
    /// The own load of each aircraft, in the order of `sim::AIR`.
    pub fn all_picks(&self) -> Picks { let mut v = [[0; 5]; AIR.len()]; (v[0], v[1], v[2], v[3]) = (self.picks, self.star_picks, self.red_picks, self.red_star_picks); for (a, b) in v[4..].iter_mut().zip(&self.more_picks) { *a = *b } v }
    pub fn keep_picks(&mut self, v: &Picks) { [self.picks, self.star_picks, self.red_picks, self.red_star_picks] = [v[0], v[1], v[2], v[3]]; self.more_picks = v[4..].to_vec() }
    /// Write down a flight in the uniform `kit`.
    pub fn add(&mut self, f: &Fight, name: &str, kit: &str) {
        let lesson = f.school.is_some() || f.range.is_some(); let won = matches!(f.over, Some((true, _))); let jets = if lesson { 0 } else { (f.jets.iter().skip(1).filter(|j| j.dead && !j.drone && !j.gone && j.enemy != f.red()).count() as u32).min(f.kills) }; let ground = if lesson { 0 } else { f.targets.iter().filter(|q| q.hp <= 0. && !q.gone && f.foe(q.kind)).count() as u32 };
        let me = &f.jets[0]; let lost = !lesson && (me.dead || f.seat.is_some()); self.flights += 1; self.won += (won && !lesson) as u32; self.minutes += f.t / 60.; self.jets += jets; self.ground += ground; self.lost += lost as u32; let c = self.craft.entry(me.air().name.into()).or_default(); c.flights += 1; c.minutes += f.t / 60.; c.jets += jets; c.ground += ground;
        self.diary.push(Entry { day: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86400) as u32), war: crate::land::here().id.into(), make: me.air().name.into(), task: name.into(), minutes: f.t / 60., jets, ground, landing: f.landing.map_or(String::new(), |l| l.0.into()), won, score: f.score(), end: f.over.as_ref().map_or(String::new(), |o| o.1.clone()) }); let n = self.diary.len(); self.diary.drain(..n.saturating_sub(LINES));
        if !lesson { for (k, n) in Self::done(f, name, won, jets) { if n > 0 { *self.counts.entry(k.into()).or_default() += n } } for of in [kit, me.air().name, crate::land::here().id] { for (what, n) in [("flights", 1), ("won", won as u32), ("jets", jets)] { if n > 0 { *self.counts.entry(format!("{what} {of}")).or_default() += n } } } }
        for (canyon, n) in f.range.iter().flat_map(|r| r.runs()) { let b = self.best.entry(canyon.into()).or_default(); *b = n.max(*b) } if let Some((_, _)) = f.landing { if f.decks.iter().any(|d| d.over(f.jets[0].pos)) { self.traps += 1 } else { self.landings += 1 } } if won || f.mission == Mission::Free { let b = self.best.entry(name.into()).or_default(); *b = f.score().max(*b) }
    }
    /// What this flight adds to the counts.
    fn done(f: &Fight, name: &str, won: bool, jets: u32) -> [(&'static str, u32); 29] {
        use crate::{sim::Kind::*, war::Duty}; let me = &f.jets[0]; let hit = |of: fn(crate::sim::Kind) -> bool| f.targets.iter().filter(|q| q.hp <= 0. && !q.gone && f.foe(q.kind) && of(q.kind)).count() as u32; let yes = |b: bool| b as u32; let down = f.landing.is_some() && !me.dead; let deck = f.decks.iter().any(|d| d.over(me.pos)); let dark = f.sky.light < 0.3;
        let duty = f.orders.first().map(|o| o.task.duty).filter(|_| won); let wing: Vec<_> = f.jets.iter().skip(1).filter(|j| j.lead.is_some() && j.boss == 0).collect(); let missiles = [1, 2, 11].iter().any(|i| me.stores[*i] < f.load[*i]);
        [("large", jets.min(f.jets.iter().skip(1).filter(|j| j.dead && !j.drone && !j.gone && j.enemy != f.red() && (j.big.is_some() || j.raid)).count() as u32)), ("guns", if missiles { 0 } else { jets }), ("ace day", yes(jets >= 5)), ("gunner", f.gunned.min(jets)), ("dodged", f.dodged), ("vehicles", hit(|k| matches!(k, Tank | Truck | Flak | Friend | Lorry))), ("trains", hit(|k| matches!(k, Loco | Wagon | Flatcar | Engine | Goods))), ("ships", hit(|k| k.ship())), ("bridges", hit(|k| k == Bridge)), ("batteries", hit(|k| matches!(k, Launcher | Hawk | Radar))), ("stores", hit(|k| matches!(k, Fuel | Shed | Hangar | Depot | Ammo | Stack))),
            ("perfect", yes(f.landing.is_some_and(|l| l.0 == "Perfect"))), ("night traps", yes(down && deck && dark)), ("night", yes(won && dark)), ("weather", yes(down && f.sky.rain > 0.)), ("tanker", yes(f.drank)), ("shepherd", yes(won && !wing.is_empty() && wing.iter().all(|j| !j.dead))), ("support", yes(matches!(duty, Some(Duty::Support | Duty::Column)))), ("guard", yes(matches!(duty, Some(Duty::Defend | Duty::Fleet)) || won && matches!(f.mission, Mission::Escort | Mission::Intercept))), ("landed", yes(duty == Some(Duty::Lift))), ("carried", yes(matches!(duty, Some(Duty::Supply | Duty::Medevac)))), ("subs", hit(|k| k.sub())), ("rescue", yes(duty == Some(Duty::Rescue) || won && f.mission == Mission::Rescue)),
            ("jumps", yes(f.seat.as_ref().is_some_and(|s| s.down && s.chute > 0.5))), ("hurt", yes(down && me.hp <= 50.)), ("reckoned", yes(down && f.lost())), ("jump jet", yes(down && matches!(me.make(), 69 | 76 | 94 | 135 | 139))), ("campaign", yes(name == "Campaign")), if f.own.is_some() { ("own", 1) } else { ("online", yes(name == "Multiplayer")) }]
    }
}
/// What needs this much merit for each rank.
pub const MERIT: [u32; 6] = [0, 25, 80, 200, 450, 1000];
pub fn rank(merit: u32) -> usize { MERIT.iter().rposition(|m| merit >= *m).unwrap_or(0) }
/// A day since 1970 as people write it.
pub fn date(day: u32) -> String { let z = day as i64 + 719468; let era = z / 146097; let doe = z % 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let (d, m) = (doy - (153 * mp + 2) / 5 + 1, (mp + 2) % 12); format!("{d} {} {}", ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][m as usize], yoe + era * 400 + (m < 2) as i64) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn days_ranks_and_awards() {
        assert_eq!([0, 11016, 11017, 20815].map(date), ["1 Jan 1970", "29 Feb 2000", "1 Mar 2000", "28 Dec 2026"]); assert_eq!([0, 24, 25, 5000].map(rank), [0, 0, 1, 5]);
        // drones and lessons do not make an ace, and friends shot down do not either
        let mut f = Fight::new(Mission::Demo, false, 1); for j in &mut f.jets[1..] { j.dead = true } f.kills = 2; let mut l = Log::default(); l.add(&f, "Range", "us98"); assert_eq!(l.jets, 0);
        // a good flight: a tank and an enemy with the guns, at night, with a landing in a wreck; then the war is won
        let mut f = Fight::new(Mission::Duel, false, 1); f.jets.truncate(2); f.jets[1].dead = true; assert!(f.jets[1].enemy); f.kills = 1; f.gunned = 1; f.dodged = 3; f.drank = true; f.jets[0].hp = 30.; f.sky.light = 0.1; f.landing = Some(("Perfect", 100)); f.over = Some((true, "Home.".into())); let mut l = Log::default(); l.add(&f, "Campaign", "us98");
        for (k, n) in [("jets", 1), ("guns", 1), ("gunner", 1), ("dodged", 3), ("tanker", 1), ("hurt", 1), ("perfect", 1), ("night", 1), ("campaign", 1), ("types", 1), ("wars", 1), ("nations", 1), ("jets us98", 1), ("jets F/A-18C", 1), ("won us98", 1), ("own", 0), ("reckoned", 0)] { assert_eq!(l.count(k), n, "{k}") } let all = Log::done(&f, "", true, 1); assert!(COUNTS.iter().all(|k| ["own", "online"].contains(k) || all.iter().any(|a| a.0 == *k) || ["hours", "won", "jets", "landings", "traps", "lessons", "types", "wars", "nations"].contains(k)));
        assert!(l.served("taiwan", "us98", false) && !l.served("taiwan", "us98", false) && l.served("taiwan", "us98", true) && !l.served("taiwan", "us98", false) && l.fought["taiwan us98"]);
    }
    #[test] fn the_log_survives() {
        let d = std::env::temp_dir().join(format!("pixcs-log-{}", std::process::id())); let p = d.join("a/log.json"); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); let mut f = Fight::new(Mission::Demo, false, 1); f.over = Some((true, "Done.".into())); let mut l = Log::default(); l.add(&f, "First flight", "us98"); save(&l, &p).unwrap(); assert_eq!(load::<Log>(&p, Log::sound), l); assert_eq!((l.won, l.craft["F/A-18C"].flights, l.diary.len()), (1, 1, 1)); for _ in 0..99 { l.add(&f, "Again", "us98") } assert!(l.diary.len() == LINES && l.flights == 100);
        fs::write(&p, "{broken").unwrap(); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); assert_eq!(fs::read_to_string(p.with_extension("bad")).unwrap(), "{broken"); fs::write(&p, "{\"picks\": [9, 9, 9, 9, 9]}").unwrap(); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); fs::write(&p, [0xff, b'{']).unwrap(); assert_eq!(load::<Log>(&p, Log::sound), Log::default()); assert!(!p.exists() && fs::read(p.with_extension("bad")).unwrap()[0] == 0xff); fs::remove_dir_all(d).unwrap();
    }
}

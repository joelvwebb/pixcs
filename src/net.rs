//! What a game and a multiplayer server say to each other, one JSON message a line, and the game's end of that line.
//! The server owns the war, the computer pilots, everything on the ground and every missile and bomb. Each game flies its own aircraft.
use crate::sim::places;
use crate::{land::{here, WORLDS}, sock, sim::{Arm, Deed, Fight, Jet, Kind, Load, Missile, Bomb, News, Order, Snd, Target, AIR, CREW}, war::{Task, War}, wing::Job, merge::{self, Bout}, sim::{Mode, Role}};
use macroquad::math::{vec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::{io::ErrorKind, net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket}, ops::Range, sync::mpsc, time::{Duration, Instant}};

pub const PORT: u16 = 19981;
/// What a game calls out on its own network to find others.
pub const ASK: &[u8] = b"PIXCS?";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Where someone starts, which tells the side as well, the aircraft as a row of sim::AIR, and which parking place.
pub type Place = (usize, usize, usize);
/// An aircraft: its row, position, speed, nose and top, power, health, what it does (see `flags`), whose wingman it is and which one, and what it is.
pub type Row = (usize, [f32; 12], f32, f32, u16, usize, usize, usize);
/// A missile or bomb: kind, position and speed, aircraft and ground target, age, whether it is theirs and by radar, and the jet guiding it.
pub type Flying = (Arm, [f32; 6], Option<usize>, Option<usize>, f32, bool, bool, Option<usize>, Option<usize>);     // the last is who fired it, if that was an aircraft
/// Something on the ground or at sea: kind, position, health, whether a task wants it, speed, heading, and whom it watches, how long and whether it has just fired.
pub type Mark = (Kind, [f32; 3], f32, bool, f32, f32, usize, f32, bool);
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hello { pub game: String, pub version: String, pub name: String, pub key: String, pub password: String }
/// From a pilot to the server.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Up { Here, /// Take a place in a match of Into the Merge, or change the aircraft there; and put a computer pilot into a free place of the same match, or send it away.
    Sit { row: usize, kind: usize }, Rival { row: usize, kind: Option<usize> }, Join { start: usize, kind: usize, load: Load, mates: Vec<Load>, task: Task }, Me(Row, Option<usize>), Deed(Deed), Another, Lost(String), Leave }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pilot { pub name: String, pub place: Option<Place>, pub row: usize }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Work { pub task: Task, pub jets: Range<usize>, pub targets: Range<usize>, pub leaked: u32, #[serde(default)] pub was: f32, pub closed: bool }
/// From the server to a pilot. `No` closes the line and says why, `Out` only ends the flight.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Down { No(String), Out(String), Air { t: f32, #[serde(default)] sea: f64, n: usize, jets: Vec<Row>, missiles: Vec<Flying>, bombs: Vec<Flying>, booms: Vec<[f32; 3]> }, Ground(Vec<Mark>), War { server: String, scenario: String, war: War, crew: Vec<Pilot>, work: Vec<Work>, /// The matches, if the server plays Into the Merge.
    #[serde(default)] bouts: Vec<Bout> }, /// Your place in the lobby, a new round for you in this aircraft, and how a round ended.
    Sat(usize), Round { row: usize, kind: usize, say: String }, Over(bool, String), Seat { row: usize, place: Place, order: usize }, Order(usize), News(News) }

fn cut(v: f32, k: f32) -> f32 { (v * k).round() / k }
fn three(v: Vec3, k: f32) -> [f32; 3] { [cut(v.x, k), cut(v.y, k), cut(v.z, k)] }
fn six(a: Vec3, b: Vec3) -> [f32; 6] { let (a, b) = (three(a, 100.), three(b, 100.)); [a[0], a[1], a[2], b[0], b[1], b[2]] }
fn vec(v: &[f32], i: usize) -> Vec3 { vec3(v[i * 3], v[i * 3 + 1], v[i * 3 + 2]) }
/// Letters, digits and marks people can read, and not too many of them.
pub fn clean(s: &str, most: usize) -> String { s.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(most).collect::<String>().trim().into() }
/// A secret nobody can foresee: the standard hasher is seeded by the operating system.
pub fn secret() -> String { use std::hash::{BuildHasher, Hasher}; (0..2).map(|_| format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish())).collect() }
pub fn row(i: usize, j: &Jet) -> Row {
    let (p, v, f, u) = (three(j.pos, 100.), three(j.vel, 100.), three(j.f, 1000.), three(j.u, 1000.)); let mut a = [0.; 12]; for (k, x) in [p, v, f, u].concat().into_iter().enumerate() { a[k] = x }
    let flags = [j.enemy, j.probe, j.raid, j.ground, j.gear, j.gun, j.jam, j.guest].iter().enumerate().map(|(k, on)| (*on as u16) << k).sum::<u16>() | (j.big.map_or(0, |k| k as u16 + 1) << 8) | (((j.bay > 0.) as u16) << 15); (i, a, cut(j.spool, 100.), cut(j.hp, 10.), flags, j.boss, j.lead.unwrap_or(0), j.kind | (j.paint as usize) << 8 | (j.harm.code() as usize) << 24)
}
/// Numbers from the other side that make a real aircraft somewhere near the map.
pub fn sound(r: &Row) -> bool { r.7 & 255 < AIR.len() && (r.4 >> 8 & 127) as usize <= crate::haul::BIGS.len() && r.1.iter().all(|v| v.is_finite()) && vec(&r.1, 0).length() < 1e6 && vec(&r.1, 1).length() < 1500. && (vec(&r.1, 2).length() - 1.).abs() < 0.1 && (vec(&r.1, 3).length() - 1.).abs() < 0.1 && vec(&r.1, 2).dot(vec(&r.1, 3)).abs() < 0.1 && (0. ..=2.).contains(&r.2) && r.3.abs() <= 1000. }
/// Take over what a report says. An aircraft that was already there slides to its new place.
pub fn heed(j: &mut Jet, r: &Row) {
    j.paint = (r.7 >> 8) as u16; j.harm = crate::harm::Harm::from((r.7 >> 24) as u32 & 0x1ffffff); let (p, f, u) = (vec(&r.1, 0), vec(&r.1, 2), vec(&r.1, 3)); let on = |k: u16| r.4 >> k & 1 == 1; if j.dead || j.pos.distance(p) > 400. { (j.pos, j.slip, j.f, j.u) = (p, Vec3::ZERO, f, u); j.r = f.cross(u) } else { j.slip = p - j.pos }
    (j.vel, j.to, j.spool, j.power, j.hp, j.dead) = (vec(&r.1, 1), [f, u], r.2, r.2, r.3, false); (j.ground, j.gear, j.gun, j.jam) = (on(3), on(4), on(5), on(6)); j.bay = if on(15) { f32::INFINITY } else { 0. }; if j.gear != (j.gear_at > 0.5) { j.gear_at = j.gear as u8 as f32 }
}
/// Everything that flies, in a server's fight. Wingmen still waiting on the ground are left out.
pub fn air(f: &mut Fight) -> Down {
    let n = f.jets.len(); let fly = |m: &Missile| (m.arm, six(m.pos, m.vel), m.target, m.mark, cut(m.t, 100.), m.enemy, m.radar, m.by, Some(m.from).filter(|i| *i < n)); let drop = |b: &Bomb| (b.arm, six(b.pos, b.vel), None, b.mark, 0., false, false, None, Some(b.from));
    Down::Air { t: f.t, sea: f.decks.first().map_or(0., |d| d.begun()), n: f.jets.len(), jets: f.jets.iter().enumerate().filter(|(_, j)| !j.dead && !(j.ground && j.lead.is_some())).map(|(i, j)| row(i, j)).collect(), missiles: f.missiles.iter().filter(|m| m.pos.is_finite() && m.vel.is_finite()).map(fly).collect(), bombs: f.bombs.iter().filter(|b| b.pos.is_finite() && b.vel.is_finite()).map(drop).collect(), booms: std::mem::take(&mut f.flashes).into_iter().map(|p| three(p, 1.)).collect() }
}
pub fn ground(f: &Fight) -> Down { Down::Ground(f.targets.iter().map(|q| (q.kind, three(q.pos, 10.), cut(q.hp, 10.), q.must, cut(q.drive, 100.), cut(q.heading, 10.), q.eye, cut(q.track, 10.), q.cool > 0.)).collect()) }

/// A game that answered on this network. `at` is the port when it is sent, and the whole address after `read`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Found { pub version: String, pub name: String, pub scenario: String, #[serde(default)] pub merge: bool, pub pilots: usize, pub at: String }
impl Found {
    pub fn read(s: &[u8], who: SocketAddr) -> Option<Found> { let f: Found = serde_json::from_slice(s).ok()?; let port: u16 = f.at.parse().ok()?; WORLDS.iter().find(|w| w.id == f.scenario)?; Some(Found { version: clean(&f.version, 12), name: clean(&f.name, 24), at: format!("{}:{port}", who.ip()), ..f }) }
}
/// A server in the list on the website.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Listed { /// The day and hour of the war, and a few words by the host. Only the server itself tells them.
    #[serde(default)] pub day: String, #[serde(default)] pub about: String, #[serde(default)] pub place: String, pub version: String, pub name: String, pub scenario: String, pub merge: bool, pub pilots: usize, pub most: usize, pub locked: bool, pub at: String }
/// The list as it came, without anything this game cannot show or join.
#[allow(dead_code)]
pub fn list(s: &str) -> Vec<Listed> { let v: Vec<serde_json::Value> = serde_json::from_str(s).unwrap_or_default(); v.into_iter().filter_map(|q| serde_json::from_value::<Listed>(q).ok()).filter(|q| WORLDS.iter().any(|w| w.id == q.scenario) && crate::sock::public(&q.at).as_ref() == Some(&q.at)).map(Listed::tidy).collect() }
impl Listed { fn tidy(self) -> Listed { Listed { name: clean(&self.name, 40), version: clean(&self.version, 12), day: clean(&self.day, 20), about: clean(&self.about, 200), place: clean(&self.place, 40), most: self.most.min(CREW), pilots: self.pilots.min(CREW), ..self } } }
/// How a server answers: with what it plays, without telling, or not at all. The number is the way there and back in milliseconds.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pip { Asking, Up(u32), Quiet(u32), Down }
#[allow(dead_code)]
pub enum Tell { List(Result<Vec<Listed>, String>), One(String, Pip, Option<Listed>) }
fn look(at: &str) -> (Pip, Option<Listed>) { let Ok((_, s, ms)) = crate::sock::fetch(at, "/info", 8192) else { return (Pip::Down, None) }; if !s.starts_with("HTTP/1.1 200") { return if s.starts_with("HTTP/1.1 404") { (Pip::Quiet(ms), None) } else { (Pip::Down, None) } } match s.split_once("\r\n\r\n").and_then(|p| serde_json::from_str::<Listed>(p.1).ok()).filter(|q| WORLDS.iter().any(|w| w.id == q.scenario)) { Some(q) => (Pip::Up(ms), Some(q.tidy())), None => (Pip::Quiet(ms), None) } }
/// Fetch the list without holding up the picture.
#[allow(dead_code)]
pub fn browse(kept: Vec<String>) -> mpsc::Receiver<Tell> { let (tx, rx) = mpsc::channel(); let ask = |at: String, tx: &mpsc::Sender<Tell>| { let tx = tx.clone(); std::thread::spawn(move || { let (pip, q) = look(&at); let _ = tx.send(Tell::One(at, pip, q)); }); }; for at in &kept { ask(at.clone(), &tx) }
    std::thread::spawn(move || { let v = crate::sock::listed().map(|s| list(&s)); let more: Vec<String> = v.iter().flatten().map(|q| q.at.clone()).collect(); let _ = tx.send(Tell::List(v)); for at in more { ask(at, &tx) } }); rx }
/// The call-everyone address of the network round `home`, for every size a home network has: most have 256 addresses, some routers give 1024 or more.
// shortcut: also asks a few addresses that are not for everyone, read the real size from the system if that ever bothers a network
fn calls(home: &str) -> Vec<Ipv4Addr> { let mut v: Vec<Ipv4Addr> = home.parse::<Ipv4Addr>().map_or(vec![Ipv4Addr::LOCALHOST], |a| (16..=24).map(|n| (u32::from(a) | u32::MAX >> n).into()).collect()); v.dedup(); v.push(Ipv4Addr::BROADCAST); v }
/// Ask around on this network every two seconds, for as long as somebody holds the other end. Nothing means a new round.
// A VPN may keep the general call for itself, so the network of `home` is called as well.
#[allow(dead_code)]
pub fn seek(home: &str) -> mpsc::Receiver<Option<Found>> {
    let near = calls(home); let (tx, rx) = mpsc::channel(); std::thread::spawn(move || { let Ok(s) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else { return }; let _ = (s.set_broadcast(true), s.set_read_timeout(Some(Duration::from_millis(200)))); let mut b = [0; 512];
        while tx.send(None).is_ok() { for to in &near { let _ = s.send_to(ASK, (*to, PORT)); } let t = Instant::now(); while t.elapsed().as_secs() < 2 { if let Some(f) = s.recv_from(&mut b).ok().and_then(|(n, who)| Found::read(&b[..n], who)) { let _ = tx.send(Some(f)); } } } }); rx
}

/// A game's line to a server.
pub struct Client { rx: mpsc::Receiver<Down>, tx: mpsc::Sender<String>, line: TcpStream, pub server: String, pub scenario: &'static str, pub war: Option<War>, pub crew: Vec<Pilot>, pub work: Vec<Work>, pub bouts: Vec<Bout>, /// The place taken in the lobby, 0 for none.
    pub mine: usize, /// Round, score and opponents, as the server called them.
    call: String, sky: Option<Down>, land: Vec<Mark>, pub row: usize, order: usize, lost: bool, sent: Instant }
impl Drop for Client { fn drop(&mut self) { let _ = self.line.shutdown(std::net::Shutdown::Both); } }
/// What the main program must act on.
pub enum Event { War, Seat(Place), Round(usize), Order, Out(String), Gone(String) }
/// Carry messages both ways until the line closes on either side. One thread does both, because an encrypted line cannot be shared.
fn carry(mut line: Box<dyn sock::Pipe>, tx: mpsc::Sender<Down>, mail: mpsc::Receiver<String>) {
    let (mut lines, mut b, mut heard) = (sock::Lines::default(), vec![0; 1 << 16], Instant::now()); loop {
        loop { match mail.try_recv() { Ok(s) => if line.write_all(&sock::frame(s.as_bytes(), true)).is_err() { return }, Err(mpsc::TryRecvError::Empty) => break, Err(_) => return } }
        match line.read(&mut b) { Ok(0) => return, Ok(n) => { heard = Instant::now(); let Some(v) = lines.take(&b[..n], 4 << 20) else { return }; for s in v { let Ok(m) = serde_json::from_slice(&s) else { let _ = tx.send(Down::No("The server said something this version does not understand.".into())); return }; if tx.send(m).is_err() { return } } } Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => if heard.elapsed() > Duration::from_secs(20) { return }, Err(_) => return }
    }
}
impl Client {
    /// Call a server without holding up the picture: the answer comes through the receiver.
    pub fn call(at: &str, name: &str, key: &str, password: &str) -> mpsc::Receiver<Result<Client, String>> {
        let (tx, rx) = mpsc::channel(); let at = at.to_string(); let hello = Hello { game: "PIXCS".into(), version: VERSION.into(), name: name.into(), key: key.into(), password: password.into() };
        std::thread::spawn(move || { let _ = tx.send(Client::dial(&at, &hello)); }); rx
    }
    fn dial(at: &str, hello: &Hello) -> Result<Client, String> {
        let (pipe, line) = sock::dial(at)?; let (tx, rx) = mpsc::channel(); let (out, mail) = mpsc::channel(); let _ = out.send(serde_json::to_string(hello).unwrap() + "\n"); std::thread::spawn(move || carry(pipe, tx, mail));
        let mut c = Client { rx, tx: out, line, server: String::new(), scenario: "", war: None, crew: vec![], work: vec![], bouts: vec![], mine: 0, call: String::new(), sky: None, land: vec![], row: 0, order: 0, lost: false, sent: Instant::now() };
        // the first news is the war, or the reason why not
        loop { match c.rx.recv_timeout(Duration::from_secs(8)) { Ok(Down::No(s)) => return Err(s), Ok(m) => { if let Some(Event::Gone(s)) = c.take(m, None) { return Err(s) } if c.war.is_some() { return Ok(c) } } Err(_) => return Err(format!("{at} does not answer like a PixCS server.")) } }
    }
    pub fn send(&self, m: &Up) { let _ = self.tx.send(serde_json::to_string(m).unwrap() + "\n"); }
    /// This aircraft is row 0 here and row `row` on the server; everyone else has the same row.
    fn swap(&self, i: usize) -> usize { if i == self.row { 0 } else if i == 0 { self.row } else { i } }
    /// Take in everything that has come, and keep `f` up to date with it.
    pub fn hear(&mut self, f: &mut Fight) -> Vec<Event> { let mut v = vec![]; loop { match self.rx.try_recv() { Ok(m) => v.extend(self.take(m, Some(f))), Err(mpsc::TryRecvError::Empty) => return v, Err(_) => { v.push(Event::Gone("The line to the server is gone.".into())); return v } } } }
    fn take(&mut self, m: Down, f: Option<&mut Fight>) -> Option<Event> {
        match m {
            Down::No(s) => return Some(Event::Gone(s)), Down::Out(s) => { (self.row, self.mine) = (0, 0); return Some(Event::Out(s)) }
            Down::Air { .. } => { if let Some(f) = f { self.fill_air(f, &m); if let Down::Air { booms, .. } = &m { for b in booms { let p = Vec3::from(*b); f.boom(p); if p.distance(f.jets[0].pos) > 9000. { f.sounds.pop(); } } } } self.sky = Some(m) }
            Down::Ground(v) => { self.land = v; if let Some(f) = f { self.fill_ground(f) } }
            Down::Sat(row) => self.mine = row, Down::Over(won, s) => if let Some(f) = f { f.over = Some((won, clean(&s, 120))) }, Down::Round { row, kind, say } => { if !(1..=CREW).contains(&row) || !merge::flies(kind) { return None } (self.row, self.mine, self.lost, self.call) = (row, row, false, clean(&say, 160)); return Some(Event::Round(kind)) }
            Down::War { server, scenario, war, crew, work, bouts } => { let Some(w) = WORLDS.iter().find(|w| w.id == scenario && war.fits(w)) else { return Some(Event::Gone("The server sent a war that makes no sense.".into())) }; if f.is_some() && w.id != here().id { return Some(Event::Gone("The server has changed to another war. Join again.".into())) } self.scenario = w.id; (self.server, self.crew, self.work, self.bouts) = (server, crew, work, bouts); if let Some(f) = f { f.under(&war); self.fill_work(f); if f.merge { f.hot = if self.row > 0 && self.bouts.get(merge::bout(self.row)).is_some_and(|b| b.hot) { 1 } else { 0 } } } self.war = Some(war); return Some(Event::War) }
            Down::Seat { row, place, order } => { if row == 0 || row > CREW || place.0 >= places() + crate::helo::PADS || place.1 >= AIR.len() { return None } (self.row, self.order, self.lost) = (row, order, false); return Some(Event::Seat(place)) }
            Down::Order(k) => { self.order = k; if let Some(f) = f { self.fill_work(f); f.reopen() } return Some(Event::Order) }
            Down::News(n) => if let Some(f) = f { match n {
                News::Say(s) => f.say(&s), News::Hurt { by, why, at, .. } => { let at = Vec3::from(at); f.hurt_at(0, by.clamp(0., 1000.), if why == "Shot down" { "Shot down" } else { "Hit by a missile" }, 1, if at.is_finite() { at.clamp_length_max(20.) } else { Vec3::ZERO }) },
                News::Jet(k) => if k > 0 && k != self.row { if let Some(j) = f.jets.get_mut(k) { (j.dead, j.gone) = (true, false); f.kills += 1; f.sounds.push(Snd::Good) } }, News::Ground(k) => if let Some(q) = f.targets.get_mut(k) { (q.hp, q.gone) = (0., false) } } }
        } None
    }
    /// The flight this pilot has been given a place for, in the world as last heard.
    pub fn seat(&self, (start, kind, n): Place, load: Load) -> Fight {
        let mut f = Fight::visit(self.war.as_ref().unwrap(), start, load, self.row as u32 * 77 + 1).flying(kind); if let Some(Down::Air { t, sea, .. }) = &self.sky { f.t = *t; for d in &mut f.decks { d.begin(*sea); d.sail(*t); d.sail(*t) } } f.park(start, n); f.under(self.war.as_ref().unwrap()); self.fill(&mut f); f
    }
    /// A round of Into the Merge, for this pilot in the aircraft `kind`.
    pub fn round(&self, kind: usize) -> Fight { let mut f = Fight::arena(self.war.as_ref().unwrap(), Role::Guest); f.jets[0] = merge::jet(f.land, self.row, kind, crate::sim::is_red(kind)); (f.flew, f.cleared, f.master, f.mode, f.arm) = (true, true, true, Mode::Air, Arm::Gun); f.say(&self.call); self.fill(&mut f); f }
    /// Put the world as last heard into a fight that was just set up.
    pub fn fill(&self, f: &mut Fight) { self.fill_ground(f); if let Some(m) = &self.sky { self.fill_air(f, m) } self.fill_work(f) }
    fn fill_air(&self, f: &mut Fight, m: &Down) {
        let Down::Air { t, sea, n, jets, missiles, bombs, .. } = m else { return }; let n = (*n).clamp(CREW + 1, 5000); if f.jets.len() > n { f.jets.truncate(n); (f.lock, f.orders) = (None, vec![]) } while f.jets.len() < n { let mut j = Jet::new(Vec3::ZERO, 0., 200., false); (j.dead, j.gone) = (true, true); f.jets.push(j) }
        for d in &mut f.decks { d.begin(*sea) } let off = t - f.t; if off.abs() > 0.5 { f.t = *t; for d in &mut f.decks { d.sail(*t); d.sail(*t) } } else { f.t += off * 0.1 }       // a clock that is only a little off is eased along, so that decks do not jerk
        let mine = f.jets[0].enemy; let mut seen = vec![false; n]; seen[0] = true; for r in jets { if r.0 == self.row || r.0 == 0 || r.0 >= n || !sound(r) || f.merge && merge::bout(r.0) != merge::bout(self.row.max(1)) { continue } let k = r.0; seen[k] = true; let j = &mut f.jets[k]; let on = |b: u16| r.4 >> b & 1 == 1; heed(j, r); j.big = ((r.4 >> 8 & 127) as usize).checked_sub(1); (j.enemy, j.kind, j.probe, j.raid, j.guest, j.gone, j.rounds) = (on(0), r.7 & 255, on(1), on(2), on(7), false, 500.); if f.merge { j.enemy = (merge::side(k) == merge::side(self.row.max(1))) == mine } (j.boss, j.lead) = (0, (self.row > 0 && r.5 == self.row && r.6 > 0).then_some(r.6)) }
        for (k, j) in f.jets.iter_mut().enumerate() { if !seen[k] && !j.dead { (j.dead, j.gone) = (true, true) } }
        let real = |a: &[f32; 6]| a.iter().all(|v| v.is_finite()); let jet = |t: &Option<usize>| t.map(|t| self.swap(t)).filter(|t| *t < n); let spot = |m: &Option<usize>| m.filter(|m| *m < f.targets.len());
        let v: Vec<Missile> = missiles.iter().filter(|m| real(&m.1)).map(|m| Missile { arm: m.0, pos: vec(&m.1, 0), vel: vec(&m.1, 1), target: jet(&m.2), mark: spot(&m.3), t: m.4, enemy: m.5, radar: m.6, by: m.7.map(|b| self.swap(b)), from: jet(&m.8).unwrap_or(usize::MAX) }).collect();
        let b: Vec<Bomb> = bombs.iter().filter(|m| real(&m.1)).map(|m| { let mut b = Bomb::new(&f.jets[0], m.0, spot(&m.3), Vec3::ZERO); (b.pos, b.vel, b.from) = (vec(&m.1, 0), vec(&m.1, 1), jet(&m.8).unwrap_or(1).min(n - 1)); b }).collect(); (f.missiles, f.bombs) = (v, b);
        f.pals = self.crew.iter().filter(|p| p.row > 0 && p.row != self.row && f.jets.get(p.row).is_some_and(|j| !j.dead && j.enemy == f.red())).map(|p| (p.row, p.name.clone())).collect();
    }
    fn fill_ground(&self, f: &mut Fight) {
        if self.land.len() < f.targets.len() { f.targets.clear(); f.orders.clear(); f.mark = None } for (k, m) in self.land.iter().enumerate() {
            if !m.1.iter().chain([&m.2, &m.4, &m.5, &m.7]).all(|v| v.is_finite()) { continue } if k >= f.targets.len() { let mut q = Target::new(f.land, m.1[0], m.1[1], m.0, m.3); q.gone = true; f.targets.push(q) }
            let q = &mut f.targets[k]; if m.2 <= 0. && q.hp > 0. { q.gone = true } (q.kind, q.pos, q.must, q.drive, q.heading) = (m.0, m.1.into(), m.3, m.4, m.5); q.hp = m.2; (q.eye, q.track, q.cool) = (m.6, if self.row > 0 && m.6 == self.row { m.7 } else { 0. }, m.8 as u8 as f32) }
        if f.mark.is_some_and(|m| m >= f.targets.len()) { f.mark = None } for (k, q) in f.targets.iter_mut().filter(|q| q.kind.flat()).enumerate() { if let Some(d) = f.decks.get_mut(k) { q.post = Some((k, Vec2::ZERO)); d.left = q.hp.max(0.) / crate::midway::TOUGH } }      // the server lists the carriers in the order of their decks
    }
    /// The task of this pilot comes first, as in a flight alone.
    fn fill_work(&self, f: &mut Fight) {
        let fits = |w: &Work| w.jets.end <= f.jets.len() && w.targets.end <= f.targets.len(); let mut v: Vec<(usize, Order)> = self.work.iter().enumerate().filter(|(_, w)| fits(w)).map(|(i, w)| (i, Order { task: w.task.clone(), jets: w.jets.clone(), targets: w.targets.clone(), leaked: w.leaked, was: w.was, closed: w.closed, told: false, idle: 0. })).collect();
        if self.row > 0 { v.sort_by_key(|(i, o)| (*i != self.order, o.closed)); if v.first().is_some_and(|q| q.0 != self.order) { v.clear() } } f.orders = v.into_iter().map(|q| q.1).collect()
    }
    /// Report this aircraft fifteen times a second and what its pilot did at once.
    pub fn talk(&mut self, f: &mut Fight) {
        if self.row == 0 || self.lost { f.deeds.clear(); if self.sent.elapsed() > Duration::from_secs(4) { self.sent = Instant::now(); self.send(&Up::Here) } return }
        for d in std::mem::take(&mut f.deeds) { self.send(&Up::Deed(match d { Deed::Missile { arm, target, mark } => Deed::Missile { arm, target: target.map(|t| self.swap(t)), mark }, Deed::Shot { jet: true, at, by } => Deed::Shot { jet: true, at: self.swap(at), by }, Deed::Wing(Job::Jet(t)) => Deed::Wing(Job::Jet(self.swap(t))), d => d })) }
        if !self.lost && (f.jets[0].dead || f.seat.is_some()) { self.lost = true; self.send(&Up::Lost(f.over.as_ref().map_or("Ejected".into(), |o| clean(o.1.trim_end_matches('.'), 60)))) } if self.sent.elapsed() < Duration::from_millis(66) { return }
        self.sent = Instant::now(); self.send(&Up::Me(row(self.row, &f.jets[0]), f.lock.map(|l| self.swap(l))))
    }
    pub fn leave(&mut self) { self.row = 0; self.send(&Up::Leave) }
    /// Free parking places for an aircraft at a base.
    pub fn free(&self, start: usize, kind: usize) -> usize { crate::ramp::SPOTS - self.crew.iter().filter(|p| p.place.is_some_and(|q| q.0 == start && crate::ramp::shared(start, q.1, kind))).count().min(crate::ramp::SPOTS) }
    pub fn name(&self, row: usize) -> &str { self.crew.iter().find(|p| p.row == row).map_or("", |p| &p.name) }
}
#[cfg(test)]
mod calls { use super::*;
    #[test] fn every_size_of_home_network_is_called() { for (home, all) in [("192.168.0.42", "192.168.0.255"), ("192.168.4.9", "192.168.7.255"), ("10.0.3.9", "10.0.255.255")] { let v = calls(home); assert!(v.contains(&all.parse().unwrap()) && v.contains(&Ipv4Addr::BROADCAST) && v.len() <= 10, "{v:?}") } assert_eq!(calls("?").len(), 2) }
}

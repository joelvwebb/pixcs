//! The phone link: a tiny web server on the home network that the companion app talks to.
//! It is off until the player switches it on, and nothing but the pages and pictures is given out without the code.
use crate::land::here;
use crate::http;
use crate::land::side;
use crate::sim::{store, Arm, Fight, Mission, Mode, FT, KT, NM, STORES};
use crate::view::{controls, Btn, Panel, ZOOMS};
use macroquad::math::Vec2;
use serde_json::{json, Value};
use std::io::BufReader;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

pub const PORT: u16 = 19980;
const CROWD: usize = 24;                       // connections at once
struct Shared { code: u32, state: Mutex<(String, Option<Instant>)>, stop: AtomicBool, guess: Mutex<()>, crowd: AtomicUsize }
pub struct Link { shared: Arc<Shared>, taps: mpsc::Receiver<String>, at: SocketAddr, threads: Vec<std::thread::JoinHandle<()>> }
/// Six digits nobody can foresee: the standard hasher is seeded by the operating system.
pub fn new_code() -> u32 { use std::hash::{BuildHasher, Hasher}; 100_000 + (std::collections::hash_map::RandomState::new().build_hasher().finish() % 900_000) as u32 }
/// This computer's address at home. Nothing is sent: it only asks which way out a message would take.
pub fn home() -> String {
        // towards the home router, because a VPN would answer for anything further away
        let router = std::fs::read_to_string("/proc/net/route").ok().and_then(|s| s.lines().filter_map(|l| { let w: Vec<&str> = l.split_whitespace().collect(); (w.get(1) == Some(&"00000000")).then(|| u32::from_str_radix(w.get(2)?, 16).ok())? }).find(|g| *g != 0)).map_or(Ipv4Addr::new(192, 0, 2, 1), |g| Ipv4Addr::from(g.to_le_bytes()));
        UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect((router, 9))?; s.local_addr() }).map_or("no network".into(), |a| a.ip().to_string())
}
impl Link {
    pub fn open(code: u32, port: u16) -> std::io::Result<Link> {
        let door = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?; let at = door.local_addr()?; let (tx, taps) = mpsc::channel(); let shared = Arc::new(Shared { code, state: Mutex::new(("{}".into(), None)), stop: false.into(), guess: Mutex::new(()), crowd: 0.into() });
        let s = shared.clone(); let mut threads = vec![std::thread::spawn(move || for c in door.incoming() { if s.stop.load(SeqCst) { break } let Ok(c) = c else { std::thread::sleep(Duration::from_millis(50)); continue }; if s.crowd.fetch_add(1, SeqCst) >= CROWD { s.crowd.fetch_sub(1, SeqCst); continue } let (s, tx) = (s.clone(), tx.clone()); std::thread::spawn(move || { let _ = serve(c, &s, &tx); s.crowd.fetch_sub(1, SeqCst); }); })];
        // the app shouts "PIXCS?" to the whole network and this answers, so nobody has to type an address
        if let Ok(ear) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, at.port())) { ear.set_read_timeout(Some(Duration::from_millis(100)))?; let s = shared.clone(); threads.push(std::thread::spawn(move || { let mut b = [0; 16]; while !s.stop.load(SeqCst) { if let Ok((n, who)) = ear.recv_from(&mut b) { if &b[..n] == b"PIXCS?" { let _ = ear.send_to(b"PIXCS!", who); } } } })) }
        Ok(Link { shared, taps, at, threads })
    }
    pub fn address(&self) -> String { format!("{}:{}", home(), self.at.port()) }
    /// Is a phone looking right now?
    pub fn wanted(&self) -> bool { self.shared.state.lock().unwrap().1.is_some_and(|t| t.elapsed().as_secs() < 3) }
    pub fn show(&self, v: Value) { self.shared.state.lock().unwrap().0 = v.to_string() }
    pub fn taps(&self) -> Vec<String> { self.taps.try_iter().collect() }
}
impl Drop for Link { fn drop(&mut self) { self.shared.stop.store(true, SeqCst); let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, self.at.port())); for t in self.threads.drain(..) { let _ = t.join(); } } }

macro_rules! figs { ($($n:literal),*) => { [$( ($n, include_bytes!(concat!("../assets/fig/", $n, ".png"))) ),*] } }
static FIGS: [(&str, &[u8]); 188] = figs!("Panel", "Cab1", "Cab2", "Cab3", "Cab4", "Cab5", "Cab6", "Cab7", "Cab8", "Cab9", "Cab10", "Cab13", "Cab15", "Cab17", "Cab18", "Cab19", "Cab20", "Cab21", "Cab22", "Cab23", "Cab24", "Cab25", "Cab26", "Cab27", "Cab28", "Cab29", "Cab30", "Cab31", "Cab32", "Cab33", "Cab34", "Cab35", "Cab36", "Cab37", "Cab38", "Cab39", "Cab40", "Cab41", "Cab42", "Cab43", "Cab44", "Cab45", "Cab46", "Cab47", "Cab48", "Cab49", "Cab50", "Cab51", "Cab52", "Cab53", "Cab54", "Cab55", "Cab56", "Cab57", "Cab58", "Cab59", "Cab60", "Cab61", "Cab62", "Cab63", "Cab64", "Cab65", "Cab66", "Cab67", "Cab68", "Cab69", "Cab70", "Cab71", "Cab72", "Cab73", "Cab74", "Cab75", "Cab76", "Cab77", "Cab78", "Cab79", "Cab80", "Cab81", "Cab82", "Cab83", "Cab84", "Cab85", "Cab86", "Cab87", "Cab88", "Cab89", "Cab90", "Cab91", "Cab92", "Cab93", "Cab94", "Cab95", "Cab96", "Cab97", "Cab98", "Cab99", "Cab100", "Cab101", "Cab102", "Cab103", "Cab104", "Cab105", "Cab106", "Cab107", "Cab108", "Cab109", "Cab110", "Cab111", "Cab112", "Cab113", "Cab114", "Cab115", "Cab116", "Cab117", "Cab118", "Cab119", "Cab120", "Cab121", "Cab122", "Cab123", "Cab124", "Cab125", "Cab126", "Cab127", "Cab128", "Cab129", "Cab130", "Cab131", "Cab132", "Cab133", "Cab134", "Cab135", "Cab136", "Cab137", "Cab138", "Runway", "Lights", "Circuit", "Boat", "Hud", "Rwr", "Beam", "Scope", "Stations", "Basket", "Keys", "Cab139", "Cab140", "Cab141", "Cab142", "Cab143", "Cab144", "Cab145", "Cab146", "Cab147", "Cab148", "Cab149", "Cab150", "Cab151", "Cab152", "Cab153", "Cab154", "Cab155", "Cab156", "Cab157", "Cab158", "Cab159", "Cab160", "Cab161", "Cab162", "Cab163", "Cab164", "Cab165", "Cab166", "Cab167", "Cab168", "Cab169", "Cab170", "Cab171", "Cab172", "Cab173", "Cab174", "Cab175", "Cab176", "Cab177", "Cab178", "Cab179", "Cab180");
/// What the phone needs only once: the manual, and the places that never move.
fn book() -> String {
    let pages: Vec<Value> = crate::room::PAGES.iter().map(|p| json!({ "part": p.part, "title": p.title, "fig": p.fig.name(), "text": p.text })).collect();
    json!({ "version": env!("CARGO_PKG_VERSION"), "world": here().id, "parts": crate::room::PARTS, "pages": pages, "span": side() as f32 * here().cell / NM, "bases": here().bases.iter().map(|b| json!([spot(b.at), b.name, b.heading, b.ours])).collect::<Vec<_>>(), "cities": here().cities.iter().filter(|t| here().bases.iter().all(|b| b.name != t.name)).map(|t| json!([spot(t.at), t.name])).collect::<Vec<_>>() }).to_string()
}
fn serve(c: TcpStream, s: &Shared, tx: &mpsc::Sender<String>) -> std::io::Result<()> {
    c.set_read_timeout(Some(Duration::from_secs(20)))?; c.set_write_timeout(Some(Duration::from_secs(20)))?; c.set_nodelay(true)?; let mut out = c.try_clone()?; let mut r = BufReader::new(c);
    while !s.stop.load(SeqCst) {
        let Some(q) = http::ask(&mut r, 64)? else { return Ok(()) }; let known = q.field("X-Code") == Some(s.code.to_string().as_str());
        let text = "application/json"; let png = "image/png";
        let (code, kind, data): (&str, &str, Vec<u8>) = match (q.what.0.as_str(), q.what.1.as_str()) {
            ("GET", "/") => ("200 OK", "text/html; charset=utf-8", include_bytes!("../phone/index.html").to_vec()), ("GET", "/book") => ("200 OK", text, book().into()), ("GET", w) if w.split('?').next() == Some("/chart.png") => ("200 OK", png, crate::land::chart().to_vec()),
            ("GET", p) if p.starts_with("/fig/") => FIGS.iter().find(|q| q.0 == &p[5..]).map_or(("404 Not Found", text, vec![]), |q| ("200 OK", png, q.1.to_vec())),
            ("GET", "/state") | ("POST", "/tap") if !known => { let _one = s.guess.lock().unwrap(); std::thread::sleep(Duration::from_secs(1)); ("403 Forbidden", text, vec![]) }      // one guess a second for everybody together: 900,000 codes take ten days
            ("GET", "/state") => { let mut q = s.state.lock().unwrap(); q.1 = Some(Instant::now()); ("200 OK", text, q.0.clone().into()) }
            ("POST", "/tap") => { let _ = tx.send(String::from_utf8_lossy(&q.body).into_owned()); ("200 OK", text, b"{}".to_vec()) }
            _ => ("404 Not Found", text, vec![]) };
        http::answer(&mut out, code, kind, &data)?; if q.last() { break }
    } Ok(())
}

/// A place on the chart as parts of its width and height, from the top left.
fn spot(p: Vec2) -> [f32; 2] { let q = (p - here().mid) / here().cell / side() as f32; [(q.x + 0.5, 1e4), (0.5 - q.y, 1e4)].map(|(v, k)| (v * k).round() / k) }
/// The name a switch goes by on the wire.
pub fn id(b: Btn) -> String { format!("{b:?}") }
/// Whether a switch is on, and what it is set to.
fn tells(b: Btn, f: &Fight, p: &Panel) -> (bool, String) {
    let j = &f.jets[0]; let on = |v: bool| (v, if v { "On" } else { "Off" }.to_string()); let way = |v: bool, a: &str, b: &str| (v, if v { a } else { b }.to_string());
    match b {
        Btn::Start => way(j.turning, if j.lit < 1. { "Starting" } else { "Running" }, "Off"), Btn::Master => way(f.master, "Armed", "Safe"), Btn::Air => on(if j.modes() { f.mode == Mode::Air } else { f.arm.air() || f.arm == Arm::Gun }), Btn::Ground => on(if j.modes() { f.mode == Mode::Ground } else { !f.arm.air() && f.arm != Arm::Gun }), Btn::Jam => on(j.jam), Btn::Nvg => on(p.nvg), Btn::Gear => way(j.gear, "Down", "Up"), Btn::Hook => way(j.hook, "Down", "Up"), Btn::Probe => way(j.probe, "Out", "In"), Btn::Doors => way(j.bay > 0., "Open", "Closed"), Btn::Lamp => on(p.lamp), Btn::Plain => on(p.plain), Btn::Body => on(p.body), Btn::Knee => on(p.knee), Btn::Post => (f.post > 0, f.manned().map_or("Pilot", |q| q.name).into()),
        Btn::HoldSpeed => on(f.hold.speed.is_some()), Btn::HoldHeight => on(f.hold.height.is_some()), Btn::HoldHeading => on(f.hold.heading.is_some()), Btn::Page => (false, [if matches!(j.make(), 4 | 5 | 54) { "Compass" } else if matches!(j.make(), 2 | 6 | 7 | 9 | 15) { "Radar" } else { "Status" }, "Radar", "Warning", "Damage"][p.page].into()), Btn::Range => (false, format!("{} nm", p.range.min(j.air().radar as u32))), Btn::Zoom => (false, format!("{} of {}", p.zoom + 1, ZOOMS.len())), Btn::Time => (p.warp > 1, format!("x{}", p.warp)), Btn::Way => (false, f.steer().0.into()), Btn::Chaff => (false, j.chaff.to_string()), Btn::Flare => (false, j.flares.to_string()),
        Btn::Option => (false, match f.arm { Arm::Gun => if f.slow_gun { "Low rate" } else { "High rate" }.into(), Arm::Rocket => if f.one_rocket { "One" } else { "Many" }.into(), a if a.bomb() => format!("String of {}", f.salvo), _ => "None".into() }),
        Btn::Weapon(n) => f.shelf().get(n).map_or((false, String::new()), |i| (f.arm == STORES[*i].arm, if *i == 0 { j.rounds as u32 } else { j.stores[*i] }.to_string())), _ => (false, String::new()) }
}
/// The locked jet or the marked target: its name, bearing, nautical miles, height in feet above the sea, and knots of closing.
pub fn aim(f: &Fight) -> Option<(String, [f32; 4])> {
    if f.lost() { return None } let j = &f.jets[0]; let (name, p, v) = if let Some(k) = f.lock.filter(|_| f.mode != Mode::Ground).and_then(|l| f.jets.get(l)) { (k.air().name, k.pos, k.vel) } else { let q = f.mark.and_then(|m| f.targets.get(m))?; (q.kind.name(f.red()), q.pos, macroquad::prelude::Vec3::ZERO) };
    let d = p - j.pos; Some((name.into(), [d.x.atan2(d.y).to_degrees().rem_euclid(360.), d.length() / NM, p.z * FT, (j.vel - v).dot(d.normalize_or_zero()) * KT]))
}
/// Every weapon on board and how many are left: its name, and whether it is the chosen one.
pub fn arms(f: &Fight) -> Vec<(&'static str, u32, bool)> { let j = &f.jets[0]; f.shelf().into_iter().map(|i| (store(i, j.make()).0, if i == 0 { j.rounds as u32 } else { j.stores[i] }, f.arm == STORES[i].arm)).collect() }
/// Everything about the flight that the phone shows. `radio` stays readable after it has left the screen.
pub fn flight(f: &Fight, p: &Panel) -> Value {
    let j = &f.jets[0]; let mut seen = vec![]; let shelf = f.shelf();
    let buttons: Vec<Value> = controls(j.make()).iter().filter_map(|c| {
        if matches!(c.btn, Btn::Manual | Btn::Scope | Btn::Radio) || seen.contains(&c.btn) || c.btn == Btn::Doors && !j.has_bay() { return None } seen.push(c.btn); let (on, set) = tells(c.btn, f, p);
        let part = match c.btn { Btn::Weapon(_) | Btn::Master | Btn::Air | Btn::Ground | Btn::Next | Btn::Option | Btn::Target | Btn::Prev | Btn::Jettison | Btn::Doors => "Weapons", Btn::Chaff | Btn::Flare | Btn::Jam | Btn::Eject => "Survival", Btn::Gear | Btn::Hook | Btn::Probe | Btn::Cat | Btn::HoldSpeed | Btn::HoldHeight | Btn::HoldHeading | Btn::Way | Btn::Time | Btn::Start => "Flying", _ => "Displays" };
        let name = match c.btn { Btn::Weapon(n) => store(*shelf.get(n)?, j.make()).0, Btn::Option => "Weapon option", Btn::Jettison => "Drop stores", Btn::Eject => "Eject", Btn::Start => "Engine", Btn::Way => "Steer to", Btn::Page => if matches!(j.make(), 2 | 9) { "Screen" } else { "Left display" }, Btn::Outside => "Outside view", Btn::Chase => "Missile view", Btn::Time => "Pass time faster", Btn::Plain => "Simple head-up", Btn::Body => "Your body", Btn::HoldSpeed => "Hold speed", Btn::HoldHeight => "Hold height", Btn::HoldHeading => "Hold heading", _ => c.name.split(',').next().unwrap() };
        Some(json!({ "id": id(c.btn), "name": name, "part": part, "on": on, "set": set })) }).collect();
    let red = f.red(); let lost = f.lost(); let mut marks: Vec<Value> = f.decks.iter().filter(|d| f.sees_deck(d)).map(|d| json!([spot(d.pos.truncate()), if red != d.red { "foe" } else { "deck" }, d.name.split_once(' ').unwrap().1])).chain(f.tankers.iter().filter(|_| red == crate::land::here().falk()).map(|t| json!([spot(t.pos.truncate()), "tanker", t.name]))).collect();
    marks.extend(f.targets.iter().filter(|q| q.hp > 0. && f.foe(q.kind)).filter_map(|q| q.ping).map(|p| json!([spot(p.at), "job", if p.blur < 300. { "Submarine" } else { "Submarine, somewhere here" }]))); marks.extend(f.targets.iter().filter(|q| q.hp > 0. && f.charted(q)).map(|q| json!([spot(q.pos.truncate()), if !f.foe(q.kind) { "ours" } else if q.must || f.mission == Mission::Demo { "job" } else { "foe" }, q.kind.name(red)]))); marks.extend(f.enemies().map(|i| (i, "bandit")).chain(f.friends().map(|i| (i, "friend"))).filter(|_| !lost).map(|(i, k)| { let pal = f.pals.iter().find(|p| p.0 == i); json!([spot(f.jets[i].pos.truncate()), if pal.is_some() { "pal" } else { k }, pal.map_or("", |p| &p.1), f.jets[i].heading().round()]) }));
    let (name, d) = f.onward(); let me = f.believed(); let trail = lost.then(|| json!([std::iter::once(f.base_line()).chain(f.nav.trail.iter().copied()).map(spot).collect::<Vec<_>>(), f.nav.off / here().cell / side() as f32, f.receiver()])); let r = |v: f32| v.round();
    json!({ "world": here().id, "red": red, "jet": j.air().name, "buttons": buttons, "marks": marks, "me": [spot(me), r(j.heading())], "trail": trail, "route": f.route().iter().map(|(n, p)| json!([spot(p.truncate()), n, *n == name])).collect::<Vec<_>>(),
        "steer": [name, r(d.x.atan2(d.y).to_degrees().rem_euclid(360.)), d.length() / NM], "goal": f.goal(), "aim": aim(f).map(|(n, q)| json!([n, r(q[0]), (q[1] * 10.).round() / 10., r(q[2]), r(q[3])])), "arms": arms(f), "radio": f.radio.iter().rev().take(12).map(|q| &q.1).collect::<Vec<_>>(), "alert": f.incoming(0).is_some() || f.doom.is_some(),
        "dials": [if red { json!(["Speed", r(j.ias() * 3.6), "km/h"]) } else { json!(["Speed", r(j.ias() * KT), "kt"]) }, if red { json!(["Height", r(j.pos.z), "m"]) } else { json!(["Height", r(j.pos.z * FT), "ft"]) }, ["Heading", r(j.heading().rem_euclid(360.)), "deg"], if red { json!(["Fuel", r(j.fuel), "kg"]) } else { json!(["Fuel", r(j.fuel * 2.2046), "lb"]) }, ["G", r(j.g * 10.) / 10., ""], ["Damage", r(100. - j.hp.clamp(0., 100.)), "%"]], "hurt": j.harm.names(j.make()) })
}
#[cfg(test)]
mod tests {
    use super::*; use crate::sim::{loads, starts, AIR, LOADS}; use std::io::{Read, Write};
    fn ask(at: SocketAddr, what: &str, code: &str, body: &str) -> (u32, String) { let mut c = TcpStream::connect((Ipv4Addr::LOCALHOST, at.port())).unwrap(); write!(c, "{what} HTTP/1.1\r\nX-Code: {code}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap(); let mut s = vec![]; c.read_to_end(&mut s).unwrap(); let s = String::from_utf8_lossy(&s).into_owned(); (s.split(' ').nth(1).unwrap().parse().unwrap(), s.split_once("\r\n\r\n").unwrap().1.into()) }
    #[test] fn only_a_phone_with_the_code_gets_in() {
        let l = Link::open(new_code(), 0).unwrap(); let code = l.shared.code.to_string(); assert_eq!(code.len(), 6); l.show(json!({ "a": 1 })); assert!(!l.wanted());
        assert_eq!(ask(l.at, "GET /state", "1", "").0, 403); assert_eq!(ask(l.at, "POST /tap", "", "Master").0, 403); assert!(!l.wanted() && l.taps().is_empty());
        assert_eq!(ask(l.at, "GET /state", &code, ""), (200, "{\"a\":1}".into())); assert_eq!(ask(l.at, "POST /tap", &code, "Weapon(2)").0, 200); assert!(l.wanted()); assert_eq!(l.taps(), ["Weapon(2)"]);
        assert_eq!(ask(l.at, "GET /../log.json", &code, "").0, 404); assert!(ask(l.at, "GET /", "", "").1.contains("PixCS")); for p in &crate::room::PAGES { let n = p.fig.name(); assert!(["None", "Cover"].contains(&n.as_str()) || ask(l.at, &format!("GET /fig/{n}"), "", "").0 == 200, "{n}") }
        let u = UdpSocket::bind("127.0.0.1:0").unwrap(); u.set_read_timeout(Some(Duration::from_secs(2))).unwrap(); u.send_to(b"PIXCS?", (Ipv4Addr::LOCALHOST, l.at.port())).unwrap(); let mut b = [0; 16]; assert_eq!(u.recv(&mut b).unwrap(), 6);
        let port = l.at.port(); drop(l); assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err()); drop(Link::open(1, port).unwrap());       // off means closed, and on again at once
    }
    #[test] fn the_phone_sees_every_aircraft_in_every_mission() {
        let p = Panel { page: 0, nvg: false, range: 20, zoom: 1, plain: false, lamp: false, warp: 1, body: true, knee: false };
        for m in crate::sim::MISSIONS { for make in (0..AIR.len()).filter(|k| !crate::sim::is_red(*k) || crate::sim::brief_for(m.mission, true).is_some()) { let f = Fight::plan(m.mission, false, 3, if crate::sim::is_red(make) || !starts(make).contains(&m.start) { starts(make).start } else { m.start }, loads(make)[0].1, 1); let f = f.flying(make); assert_eq!(f.jets[0].make(), make); let v = flight(&f, &p); assert!(v["war"].is_null()); let b = v["buttons"].as_array().unwrap(); assert!(b.len() > 17 && b.iter().any(|b| b["id"] == "Hook") == ((AIR[make].sea || AIR[make].jump > 0.) && crate::helo::of(make).is_none()), "{} {}", m.name, AIR[make].name); for b in b { assert!(controls(make).iter().any(|c| b["id"] == id(c.btn).as_str())) } assert!(v["me"][0].as_array().unwrap().iter().all(|n| (0. ..1.).contains(&n.as_f64().unwrap()))) } }
        let w = crate::war::War::new(9, 1); let f = Fight::war(&w, &w.board[0], None, 0, LOADS[0].1, 5); assert!(!flight(&f, &p)["marks"].as_array().unwrap().is_empty()); assert_eq!(spot(here().mid), [0.5, 0.5]);
    }
}

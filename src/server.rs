//! The multiplayer server: one war that goes on, the pilots who come and go in it, and the admin page.
use crate::{http, log, net::{self, clean, secret, Down, Found, Hello, Pilot, Place, Up, Work, VERSION}, ramp::SPOTS, sock::{self, Lines}, land::here, sim::{field, starts, Fight, Jet, Load, News, AIR, CREW, shore, SIDE}, war::{scenario, Task, War}, wing::{Job, WING}, merge::{self, Bout}, sim::Role};
use macroquad::math::Vec3;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{io::{BufReader, Read, Write}, net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket}, path::PathBuf, sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, mpsc, Arc, Mutex}, time::{Duration, Instant}};

const CROWD: usize = 64;                // lines open at once, the admin page's too
const WAIT: Duration = Duration::from_secs(10);
const TASKS: usize = 200;               // tasks laid out in one watch; the pilots' own stop there
const SQUADRON: u32 = 24;               // aircraft each side has on hand; one more arrives every hour of the war
const LONG: f32 = 10800.;               // after three hours the ships have sailed far enough: the watch changes as soon as nobody is in the air
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules { pub name: String, pub password: String, pub admin: String, pub most: usize, pub level: usize, pub always: bool, pub pace: f32, pub scenario: String, /// Into the Merge instead of the war.
    pub merge: bool, /// The address under which it stands in the server browser; empty when it does not.
    pub public: String, /// A few words for the list of servers.
    pub about: String, pub place: String, pub bans: Vec<(String, String)> }
impl Default for Rules { fn default() -> Rules { Rules { name: "PixCS server".into(), password: String::new(), admin: String::new(), most: CREW, level: 1, always: true, pace: 1., scenario: crate::land::WORLDS[crate::land::FIRST].id.into(), merge: false, public: String::new(), about: String::new(), place: String::new(), bans: vec![] } } }
impl Rules { fn sound(&self) -> bool { self.most <= CREW && self.level < 3 && (0.25..=20.).contains(&self.pace) && crate::land::WORLDS.iter().any(|s| s.id == self.scenario && (self.merge || !s.sand())) } }
/// What the admin page can ask for.
#[derive(Debug, Deserialize)]
enum Do { Look, Show(String), Rules { name: String, password: String, most: usize, level: usize, always: bool, pace: f32, scenario: String, #[serde(default)] merge: bool, #[serde(default)] about: String, #[serde(default)] place: String }, Restart, Time(u32), Weather(Option<f32>), Updates, Kick(u64), Ban(u64), Unban(String), Say(String), NewWar }
type Mail = mpsc::SyncSender<Arc<[u8]>>;
enum In { New(u64, Hello, Mail, TcpStream), Up(u64, Up), Gone(u64), Admin(Do, mpsc::Sender<String>) }
struct Guest { id: u64, name: String, key: String, mail: Mail, line: TcpStream, place: Option<Place>, row: usize, order: usize, lost: bool, silent: f32, asked: f32, /// Whoever hit this pilot last.
    by: usize }
/// What the threads that hold the lines share with the one that runs the war. `playing` is the scenario that runs now; the one in the rules takes over at the next restart.
struct Door { /// Lines that have not shown a password yet. They get a few seconds, so that nobody can fill the house by saying nothing.
     rules: Mutex<Rules>, playing: Mutex<(String, bool)>, guess: Mutex<()>, waiting: Mutex<Vec<(usize, Instant, TcpStream)>>, crowd: AtomicUsize, next: AtomicUsize, pilots: AtomicUsize, clock: AtomicUsize, shut: AtomicBool }
pub struct Server { rx: mpsc::Receiver<In>, door: Arc<Door>, dir: PathBuf, pub at: SocketAddr, pub war: War, pub f: Fight, guests: Vec<Guest>, bouts: Vec<Bout>, log: Vec<String>, t: f32, sent: [f32; 4], empty: f32, over: f32, hour: u32, /* what the website said last */ site: Arc<Mutex<String>> }

fn same(a: &str, b: &str) -> bool { a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |s, (x, y)| s | (x ^ y)) == 0 }
/// One line from beginning to end: a game that says hello, or a browser on the admin page.
fn serve(me: usize, c: TcpStream, door: &Door, tx: &mpsc::SyncSender<In>) -> std::io::Result<()> {
    c.set_read_timeout(Some(Duration::from_secs(20)))?; c.set_write_timeout(Some(Duration::from_secs(10)))?; c.set_nodelay(true)?; let mut out = c.try_clone()?; let mut r = BufReader::new(c);
    let wrong = || { let _one = door.guess.lock().unwrap(); std::thread::sleep(Duration::from_secs(1)) };       // one guess a second for everybody together
    loop { let Some(q) = http::ask(&mut r, 4096)? else { return Ok(()) };
        if let ("/play", Some(key)) = (q.what.1.as_str(), q.field("Sec-WebSocket-Key")) { write!(out, "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n", sock::accept(key))?; break }
        let text = "application/json"; let (code, kind, data): (&str, &str, Vec<u8>) = match (q.what.0.as_str(), q.what.1.as_str()) {
            ("GET", "/" | "/admin") => ("200 OK", "text/html; charset=utf-8", include_bytes!("admin.html").to_vec()), ("GET", "/icon.png") => ("200 OK", "image/png", include_bytes!("../pkg/pixcs.png").to_vec()),
            ("POST", "/do") => { let known = same(q.field("X-Admin").unwrap_or(""), &door.rules.lock().unwrap().admin); if !known { wrong(); ("403 Forbidden", text, vec![]) } else { for w in door.waiting.lock().unwrap().iter_mut().filter(|w| w.0 == me) { w.1 = Instant::now() } match serde_json::from_slice::<Do>(&q.body) { Ok(d) => { let (back, rx) = mpsc::channel(); let _ = tx.send(In::Admin(d, back)); match rx.recv_timeout(Duration::from_secs(5)) { Ok(s) => ("200 OK", text, s.into()), Err(_) => ("503 Service Unavailable", text, vec![]) } } Err(e) => ("400 Bad Request", text, json!({ "error": e.to_string() }).to_string().into()) } } }
            // what the website asks a server that wants to be in the list
            ("GET", "/info") => { let r = door.rules.lock().unwrap().clone(); if r.public.is_empty() { ("404 Not Found", text, vec![]) } else { let (scenario, merge) = door.playing.lock().unwrap().clone(); ("200 OK", text, serde_json::to_vec(&net::Listed { version: VERSION.into(), name: r.name, scenario, merge, pilots: door.pilots.load(SeqCst), most: r.most, locked: !r.password.is_empty(), day: if merge { String::new() } else { crate::war::stamp(door.clock.load(SeqCst) as u32) }, about: r.about, place: r.place, at: r.public }).unwrap()) } }
            _ => ("404 Not Found", text, vec![]) };
        http::answer(&mut out, code, kind, &data)?; if q.last() { return Ok(()) } }
    let (mut lines, mut b, mut post) = (Lines::default(), vec![0; 1 << 14], std::collections::VecDeque::new()); let mut next = || -> Option<Vec<u8>> { loop { if let Some(s) = post.pop_front() { return Some(s) } let n = r.read(&mut b).ok().filter(|n| *n > 0)?; post.extend(lines.take(&b[..n], 8192)?) } };
    let Some(Ok(h)) = next().map(|s| serde_json::from_slice::<Hello>(&s)) else { return Ok(()) }; let mut no = |why: &str| out.write_all(&line(&Down::No(why.into())));
    if h.version != VERSION { return no(&format!("This server runs PixCS {VERSION} and you have {}. Both must be the same.", clean(&h.version, 12))) } let rules = door.rules.lock().unwrap().clone(); if !same(&h.password, &rules.password) { wrong(); return no(if h.password.is_empty() { "This server needs a password." } else { "That password is not right." }) }
    let (key, name) = (clean(&h.key, 64), clean(&h.name, 16)); if key.len() < 16 || name.is_empty() { return no("Choose a pilot name first.") } if rules.bans.iter().any(|b| b.0 == key) { return no("You are not allowed on this server.") }
    let id = door.next.fetch_add(1, SeqCst) as u64; let (mail, post) = mpsc::sync_channel::<Arc<[u8]>>(400); let mut w = out.try_clone()?; std::thread::spawn(move || { let mut end = Duration::from_secs(2); for s in post { if w.write_all(&s).is_err() { end = Duration::ZERO; break } } /* closing at once would throw away a last word that the game has not read yet */ let _ = w.shutdown(std::net::Shutdown::Write); std::thread::sleep(end); let _ = w.shutdown(std::net::Shutdown::Both); });      // once nobody posts any more, the last words are sent and the line is closed
    if tx.send(In::New(id, Hello { name, key, ..h }, mail, out)).is_err() { return Ok(()) }
    door.waiting.lock().unwrap().retain(|w| w.0 != me);
    // about six times what an honest game sends; more than that has to wait
    let (mut from, mut count) = (std::time::Instant::now(), 0); while let Some(s) = next() { count += 1; if count > 400 { let left = Duration::from_secs(1).saturating_sub(from.elapsed()); std::thread::sleep(left); (from, count) = (std::time::Instant::now(), 0) } let Ok(m) = serde_json::from_slice(&s) else { break }; if tx.send(In::Up(id, m)).is_err() { break } }
    let _ = tx.send(In::Gone(id)); Ok(())
}
fn line(m: &Down) -> Arc<[u8]> { sock::frame((serde_json::to_string(m).unwrap() + "\n").as_bytes(), false).into() }
fn new_war(level: usize, merge: bool) -> War { let seed = u32::from_str_radix(&secret()[..8], 16).unwrap(); let mut w = War::new(seed, level); w.begun = true; w.share(SQUADRON); if merge { (w.hour, w.weather) = (36, Some(0.3)) } w }       // matches begin at noon with a few clouds, and the clock stands still

/// Every scenario has its own file, so that switching back finds its war as it was left.
fn war_file(dir: &std::path::Path, id: &str, merge: bool) -> PathBuf { dir.join(format!("{}-{id}.json", if merge { "merge" } else { "war" })) }
/// The world outside: the war with everything in it, or an empty sky for the matches.
fn stage(w: &War, merge: bool, seed: u32) -> Fight { if merge { Fight::arena(w, Role::Host) } else { Fight::front(w, seed) } }
fn pick_up(dir: &std::path::Path, rules: &Rules) -> War { crate::land::go(&rules.scenario); let mut war = log::load(&war_file(dir, &rules.scenario, rules.merge), War::sound); if !war.begun || war.over.is_some() { let had = war.weather; war = new_war(rules.level, rules.merge); if !rules.merge { war.weather = had } } war.level = rules.level; war.share(SQUADRON); war }

/// Tell a game at home that asks around which war is played here. Anybody further away gets no answer, so that nobody can be flooded with them.
fn listen(door: Arc<Door>, port: u16) {
    let Ok(ear) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)) else { return }; let _ = ear.set_read_timeout(Some(Duration::from_millis(200)));
    std::thread::spawn(move || { let mut b = [0; 16]; while !door.shut.load(SeqCst) { let Ok((n, who)) = ear.recv_from(&mut b) else { continue }; let IpAddr::V4(ip) = who.ip() else { continue };
        if &b[..n] == net::ASK && (ip.is_private() || ip.is_loopback() || ip.is_link_local()) { let r = door.rules.lock().unwrap().clone(); let (scenario, merge) = door.playing.lock().unwrap().clone(); let f = Found { version: VERSION.into(), name: r.name, scenario, merge, pilots: door.pilots.load(SeqCst), at: port.to_string() }; let _ = ear.send_to(&serde_json::to_vec(&f).unwrap(), who); } } });
}
// the thread that waits for calls only looks up when somebody calls
impl Drop for Server { fn drop(&mut self) { self.door.shut.store(true, SeqCst); let _ = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, self.at.port()).into(), Duration::from_millis(200)); } }

/// A server inside the game, for the others on the same network. It plays the war that the game has on the table, and that must not change before this is dropped.
#[allow(dead_code)]
pub struct Host { pub at: SocketAddr, stop: Arc<AtomicBool>, work: Option<std::thread::JoinHandle<()>> }
#[allow(dead_code)]
impl Host {
    pub fn open(dir: PathBuf, port: u16, name: &str, password: &str, level: usize, merge: bool) -> Result<Host, String> {
        let file = dir.join("server.json"); let rules = Rules { name: format!("{name}'s game"), password: clean(password, 60), level, always: false, scenario: here().id.into(), merge, ..log::load(&file, Rules::sound) };
        let mut s = log::save(&rules, &file).and_then(|_| Server::open(dir, port, None)).map_err(|e| if e.kind() == std::io::ErrorKind::AddrInUse { "A PixCS server already runs on this computer. Join it at 127.0.0.1.".into() } else { format!("The game could not be opened to others: {e}") })?;
        let (at, stop) = (s.at, Arc::new(AtomicBool::new(false))); let end = stop.clone(); let work = std::thread::spawn(move || { let mut last = Instant::now(); while !end.load(SeqCst) { std::thread::sleep(Duration::from_millis(33).saturating_sub(last.elapsed())); let dt = last.elapsed().as_secs_f32().min(0.2); last = Instant::now(); s.turn(dt) } s.all(&Down::No("The host has closed the game.".into())); let _ = s.save(); });
        Ok(Host { at, stop, work: Some(work) })
    }
}
impl Drop for Host { fn drop(&mut self) { self.stop.store(true, SeqCst); if let Some(w) = self.work.take() { let _ = w.join(); } } }

impl Server {
    /// Open the door and pick up the war where it was. `admin` sets the admin password; without it one is made up the first time.
    pub fn open(dir: PathBuf, port: u16, admin: Option<String>) -> std::io::Result<Server> {
        let file = dir.join("server.json"); let mut rules = log::load(&file, Rules::sound); if !file.exists() && file.with_extension("bad").exists() { return Err(std::io::Error::other("server.json is damaged and was put aside as server.bad. Without it the server would have no password and no bans, so it does not start. Repair it and name it server.json again, or delete server.bad to begin afresh.")) } if let Some(a) = admin.filter(|a| !a.is_empty()) { rules.admin = a } else if rules.admin.is_empty() { rules.admin = secret()[..12].into() } log::save(&rules, &dir.join("server.json"))?;
        let war = pick_up(&dir, &rules); let merge = rules.merge;
        let door = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?; let at = door.local_addr()?; let (tx, rx) = mpsc::sync_channel(1000); let shared = Arc::new(Door { playing: Mutex::new((rules.scenario.clone(), rules.merge)), rules: Mutex::new(rules), guess: Mutex::new(()), waiting: Mutex::new(vec![]), crowd: 0.into(), next: 1.into(), pilots: 0.into(), clock: 0.into(), shut: false.into() }); listen(shared.clone(), at.port());
        let d = shared.clone(); std::thread::spawn(move || for c in door.incoming() { if d.shut.load(SeqCst) { break } let Ok(c) = c else { std::thread::sleep(Duration::from_millis(50)); continue }; let mut late = false; d.waiting.lock().unwrap().retain(|w| { let old = w.1.elapsed() > WAIT; if old { late = true; let _ = w.2.shutdown(std::net::Shutdown::Both); } !old }); for _ in 0..50 { if !late || d.crowd.load(SeqCst) < CROWD { break } std::thread::sleep(Duration::from_millis(10)) } if d.crowd.fetch_add(1, SeqCst) >= CROWD { d.crowd.fetch_sub(1, SeqCst); continue } let (d, tx) = (d.clone(), tx.clone()); let me = d.next.fetch_add(1, SeqCst); if let Ok(w) = c.try_clone() { d.waiting.lock().unwrap().push((me, Instant::now(), w)) } std::thread::spawn(move || { let _ = serve(me, c, &d, &tx); d.waiting.lock().unwrap().retain(|w| w.0 != me); d.crowd.fetch_sub(1, SeqCst); }); });
        let f = stage(&war, merge, 9); let hour = war.hour; Ok(Server { rx, door: shared, dir, at, war, f, guests: vec![], bouts: merge::fresh(), log: vec![], t: 0., sent: [0.; 4], empty: 0., over: 0., hour, site: Default::default() })
    }
    pub fn admin(&self) -> String { self.door.rules.lock().unwrap().admin.clone() }
    fn rules(&self) -> Rules { self.door.rules.lock().unwrap().clone() }
    fn playing(&self) -> String { self.door.playing.lock().unwrap().0.clone() }
    fn merging(&self) -> bool { self.f.merge }
    fn note(&mut self, s: String) { println!("{}  {s}", self.war.clock()); self.log.push(format!("{}  {s}", self.war.clock())); if self.log.len() > 100 { self.log.remove(0); } }
    pub fn save(&self) -> std::io::Result<()> { log::save(&self.war, &war_file(&self.dir, &self.playing(), self.merging()))?; log::save(&self.rules(), &self.dir.join("server.json")) }
    /// Ask the website for a newer release, without holding up the war.
    pub fn ask_site(&self) { let site = self.site.clone(); *site.lock().unwrap() = "Asking the website".into(); std::thread::spawn(move || { let s = match sock::newer() { Ok(Some(v)) => { println!("PixCS {v} is out. Get it from {}/download.html", sock::SITE); format!("PixCS {v} is out.") } Ok(None) => "This is the newest release.".into(), Err(e) => e }; *site.lock().unwrap() = s; }); }
    /// A line that cannot keep up is closed; it is found gone when its reader stops.
    fn post(g: &Guest, s: &Arc<[u8]>) { if g.mail.try_send(s.clone()).is_err() { let _ = g.line.shutdown(std::net::Shutdown::Both); } }
    fn all(&self, m: &Down) { let s = line(m); for g in &self.guests { Server::post(g, &s) } }
    fn to(&self, id: u64, m: &Down) { if let Some(g) = self.guests.iter().find(|g| g.id == id) { Server::post(g, &line(m)) } }
    fn radio(&self, s: &str) { let s = line(&Down::News(News::Say(s.into()))); for g in self.guests.iter().filter(|g| g.row > 0) { Server::post(g, &s) } }
    fn state(&self) -> Down { Down::War { server: self.rules().name, scenario: self.playing(), war: self.war.clone(), crew: self.guests.iter().map(|g| Pilot { name: g.name.clone(), place: g.place, row: g.row }).collect(), work: self.f.orders.iter().map(|o| Work { task: o.task.clone(), jets: o.jets.clone(), targets: o.targets.clone(), leaked: o.leaked, was: o.was, closed: o.closed }).collect(), bouts: if self.merging() { self.bouts.clone() } else { vec![] } } }
    /// Everything, for someone who has just come or when much has changed.
    fn whole(&mut self) -> [Down; 3] { [net::ground(&self.f), net::air(&mut self.f), self.state()] }
    fn tell_all(&mut self) { for m in self.whole() { self.all(&m) } }
    /// Take a pilot's aircraft out of the world.
    fn unseat(&mut self, k: usize) { if self.merging() { return self.stand(k) } let g = &mut self.guests[k]; let row = std::mem::take(&mut g.row); g.place = None; if row > 0 { let j = &mut self.f.jets[row]; (j.dead, j.gone, j.guest) = (true, true, false); for j in self.f.jets.iter_mut().filter(|j| j.boss == row && j.lead.is_some() && !j.dead) { (j.dead, j.gone) = (true, true) } } }
    /// End every flight and set the world out afresh from the war.
    fn renew(&mut self, why: &str) {
        if self.merging() { for b in 0..merge::BOUTS { self.end(b, why) } } for i in 0..self.f.orders.len() { self.close(i) } for k in 0..self.guests.len() { if self.guests[k].row > 0 { self.unseat(k); let id = self.guests[k].id; self.to(id, &Down::Out(why.into())) } } let seed = (self.t * 1000.) as u32 ^ self.war.hour; self.f = stage(&self.war, self.merging(), seed); self.tell_all()
    }
    /// Settle a task that is over, or that nobody flies any more. One that nobody began goes back on the board.
    fn close(&mut self, i: usize) { let s = self.f.share(i); let o = &mut self.f.orders[i]; if o.told { return } let over = o.closed; (o.closed, o.told) = (true, true); let t = o.task.clone(); if over || s > 0. { self.war.report(&t, s); if let Some(n) = self.war.news.last().cloned() { self.note(n) } } else if !t.own { self.war.board.push(t) } }
    /// The order for a task: one that is being flown already, or a new one laid out as seen from `p`.
    fn order(&mut self, t: &Task, p: Vec3) -> Option<usize> {
        if let Some(k) = self.f.orders.iter().position(|o| !o.closed && (&o.task == t || o.task.own && t.own && o.task.red == t.red && o.task.duty == t.duty && o.task.at().distance(t.at()) < 100.)) { return Some(k) }
        let t = if t.own { if self.f.orders.len() >= TASKS || !(t.x.is_finite() && t.y.is_finite() && t.x.hypot(t.y) < 1e6) { return None } self.war.own(t.duty, t.at(), t.red) } else { self.war.board.iter().find(|b| *b == t)?.clone() };
        self.war.board.retain(|b| *b != t); self.f.jets[0].pos = p; let sams = self.war.fronts[t.front].sams; self.f.lay(&t, sams); Some(self.f.orders.len() - 1)
    }
    fn join(&mut self, k: usize, start: usize, kind: usize, load: Load, mates: Vec<Load>, task: Task) -> Result<(), &'static str> {
        if self.merging() { return Err("This server plays Into the Merge. Choose a match in the lobby.") } if self.guests[k].row > 0 { return Err("You are flying already.") } let red = crate::helo::red(start); if kind >= AIR.len() || !crate::sim::at_war(kind) || crate::sim::is_red(kind) != red || !crate::helo::places_for(kind).contains(&start) || task.red != red || self.war.shut_out(start) { return Err("That aircraft cannot start there.") } if crate::helo::cabin_job(task.duty) && crate::helo::fits(task.duty, kind).is_none() { return Err("That is a job for a helicopter with room in its cabin.") } if field(start).is_some_and(|b| crate::war::shut(&self.war.holes, here().bases.iter().position(|q| q.at == b.at).unwrap())) { return Err("The runway there is closed by craters. Choose another base, or wait for the repairs.") } if let Some(s) = field(start).and_then(|b| self.war.short(here().bases.iter().position(|q| q.at == b.at).unwrap(), &load)) { return Err(s) } if self.war.over.is_some() { return Err("This war is over. A new one begins soon.") }
        if self.guests.iter().filter(|g| g.place.is_some_and(|p| crate::helo::red(p.0) == red)).count() >= SIDE { return Err("Twelve pilots fly for this side already, and that is the most. Try the other side, or wait for a place.") } if *self.war.hangar(red) == 0 { return Err("There is no aircraft left. A new one arrives every hour of the war.") } if mates.iter().take(WING).chain([&load]).any(|l| l.iter().any(|n| *n > 40) || crate::sim::weight(l, kind) > 9000.) { return Err("That load is too heavy.") }
        let taken = |n: usize| self.guests.iter().any(|g| g.place.is_some_and(|p| (p.0, p.2) == (start, n) && crate::ramp::shared(start, p.1, kind))); let Some(n) = (0..SPOTS).find(|n| !taken(*n)) else { return Err("Every parking place there is taken. Choose another base.") }; let Some(row) = (1..=CREW).find(|r| self.guests.iter().all(|g| g.row != *r)) else { return Err("Every aircraft is taken.") };
        // stand on the parking place the way a flight alone does, and copy it
        let mut mine = Fight::visit(&self.war, start, load, 1).flying(kind); mine.t = self.f.t; mine.decks.clone_from(&self.f.decks); mine.park(start, n); let p = mine.jets[0].pos; let Some(order) = self.order(&task, p) else { return Err("That task is gone. Choose another one.") };
        let mut me = std::mem::replace(&mut mine.jets[0], Jet::new(p, 0., 0., red)); (me.guest, me.foe) = (true, None); self.f.jets[row] = me;
        for (w, l) in (1..=WING.min(*self.war.hangar(red) as usize - 1)).zip(mates) { let mut j = Jet::new(p, 0., 0., red); (j.kind, j.stores, j.kit, j.lead, j.job, j.boss) = (kind, l, l, Some(w), Job::Cover, row); self.f.jets.push(j) }
        let g = &mut self.guests[k]; (g.row, g.place, g.order, g.lost, g.by) = (row, Some((start, kind, n)), order, false, 0); let (id, name) = (g.id, g.name.clone()); let o = &self.f.orders[order].task; let s = format!("{name} flies the {} from {}: {}, {}.", AIR[kind].name, crate::sim::start_name(start), o.duty.said(), o.place);
        self.note(s); self.tell_all(); self.to(id, &Down::Seat { row, place: (start, kind, n), order }); Ok(())
    }
    fn pilot(&mut self, k: usize, m: Up) {
        let (id, row) = (self.guests[k].id, self.guests[k].row); self.guests[k].silent = 0.; let up = row > 0 && !self.guests[k].lost;
        if matches!(m, Up::Join { .. } | Up::Another) { if self.t - self.guests[k].asked < 0.3 { return } self.guests[k].asked = self.t }      // laying out a task is work for everybody
        match m {
            Up::Here => {} Up::Leave => { self.settle(k); self.unseat(k); let s = self.state(); self.all(&s) }
            Up::Join { start, kind, load, mates, task } => if let Err(why) = self.join(k, start, kind, load, mates, task) { self.to(id, &Down::Out(why.into())) },
            Up::Me(r, lock) if up && net::sound(&r) => { let n = self.f.jets.len(); let j = &mut self.f.jets[row]; net::heed(j, &r); j.foe = lock.filter(|l| *l < n) }
            Up::Deed(d) if up => self.f.heed(row, d),
            Up::Sit { row, kind } if self.merging() => if let Err(why) = self.sit(k, row, kind) { self.to(id, &Down::News(News::Say(why.into()))) }, Up::Rival { row, kind } if self.merging() => if let Err(why) = self.opponent(k, row, kind) { self.to(id, &Down::News(News::Say(why.into()))) },
            Up::Another if up && !self.merging() => { let (p, red) = (self.f.jets[row].pos, self.f.jets[row].enemy); let t = self.war.board.iter().filter(|t| t.red == red).min_by_key(|t| self.war.time_left(t)).cloned(); match t.and_then(|t| Some((self.order(&t, p)?, t))) { Some((o, t)) => { self.guests[k].order = o; self.tell_all(); self.to(id, &Down::Order(o)); self.to(id, &Down::News(News::Say(format!("Strike: new task for you. {}, {}.", t.duty.name(), t.place)))) } None => self.to(id, &Down::News(News::Say("Strike: nothing for you right now. Come home when you like.".into()))) } }
            Up::Lost(why) if up => self.lost(k, &why),
            _ => {}
        }
    }
    /// Going home or hanging up on the way down does not save the aircraft.
    fn settle(&mut self, k: usize) { let g = &self.guests[k]; if g.row > 0 && !g.lost && self.f.jets[g.row].hp <= 0. { self.lost(k, "Shot down") } }
    fn lost(&mut self, k: usize, why: &str) {
        if self.merging() { return self.fell(k, why) }
        let row = self.guests[k].row; self.guests[k].lost = true; let red = self.f.jets[row].enemy; let left = self.war.hangar(red); *left = left.saturating_sub(1); let left = *left; let by = self.guests[k].by; if let Some(g) = self.guests.iter().find(|g| g.row == by && by > 0 && self.f.jets[by].enemy != red) { Server::post(g, &line(&Down::News(News::Jet(row)))) } let p = self.f.jets[row].pos; self.f.boom(p); let name = self.guests[k].name.clone(); let j = &mut self.f.jets[row]; (j.dead, j.guest) = (true, false); let s = format!("{name} is down. {}. {left} aircraft left on that side.", clean(why, 60)); self.radio(&format!("Mayday, {s}")); self.note(s)
    }
    /// The people in match `b`.
    fn inside(&self, b: usize) -> Vec<usize> { (0..self.guests.len()).filter(|k| merge::rows(b).contains(&self.guests[*k].row)).collect() }
    fn tell(&self, b: usize, s: &str) { for k in self.inside(b) { Server::post(&self.guests[k], &line(&Down::News(News::Say(s.into())))) } }
    /// Take a place in a match, or another aircraft in the one you have.
    fn sit(&mut self, k: usize, row: usize, kind: usize) -> Result<(), &'static str> {
        if !(1..=CREW).contains(&row) { return Err("There is no such place.") } if !merge::flies(kind) { return Err("That aircraft has no gun to aim. Choose another one.") } let (b, was) = (merge::bout(row), self.guests[k].row); let n = row - merge::rows(b).start;
        if was > 0 && self.bouts[merge::bout(was)].round > 0 { return Err("Your match is under way.") } if self.bouts[b].round > 0 { return Err("That match is under way. Choose another one, or wait for it to end.") } if was != row && self.bouts[b].seats[n].is_some() { return Err("That place is taken.") }
        if was > 0 && was != row { self.stand(k) } let g = &mut self.guests[k]; (g.row, g.lost, g.by) = (row, true, 0); self.bouts[b].seats[n] = Some(merge::Seat { name: g.name.clone(), kind, ai: false }); let id = g.id; self.to(id, &Down::Sat(row)); let s = self.state(); self.all(&s); Ok(())
    }
    /// A computer pilot for a free place, or away with it. Only for those who wait in the same match.
    fn opponent(&mut self, k: usize, row: usize, kind: Option<usize>) -> Result<(), &'static str> {
        let mine = self.guests[k].row; if !(1..=CREW).contains(&row) || mine == 0 || merge::bout(mine) != merge::bout(row) { return Err("Take a place in that match first.") } let b = &mut self.bouts[merge::bout(row)]; let q = &mut b.seats[row - merge::rows(merge::bout(row)).start]; if b.round > 0 { return Err("The match is under way.") } if q.as_ref().is_some_and(|s| !s.ai) { return Err("Somebody sits there.") } if kind.is_some_and(|k| !merge::flies(k)) { return Err("That aircraft has no gun to aim. Choose another one.") }
        *q = kind.map(|kind| merge::Seat { name: "AI pilot".into(), kind, ai: true }); if kind.is_none() { b.wait = 0. } let s = self.state(); self.all(&s); Ok(())
    }
    /// Give up the place. A match that has begun is over with that.
    fn stand(&mut self, k: usize) {
        let g = &mut self.guests[k]; let row = std::mem::take(&mut g.row); if row == 0 { return } let (id, name, b) = (g.id, g.name.clone(), merge::bout(row)); self.to(id, &Down::Sat(0)); let j = &mut self.f.jets[row]; (j.dead, j.gone, j.guest) = (true, true, false); self.bouts[b].seats[row - merge::rows(b).start] = None; self.bouts[b].wait = 0.;
        if self.bouts[b].round > 0 || self.inside(b).is_empty() { self.end(b, &format!("{name} has left. The match is over.")) }
    }
    /// Everybody in match `b` goes back to the lobby.
    fn end(&mut self, b: usize, why: &str) {
        for k in self.inside(b) { let g = &mut self.guests[k]; g.row = 0; Server::post(g, &line(&Down::Out(why.into()))) } for r in merge::rows(b) { let j = &mut self.f.jets[r]; (j.dead, j.gone, j.guest) = (true, true, false) }
        self.bouts[b] = Bout { seats: vec![None; merge::rows(b).len()], ..Default::default() }; let s = self.state(); self.all(&s)
    }
    /// A pilot in a match is down.
    fn fell(&mut self, k: usize, why: &str) {
        let g = &mut self.guests[k]; g.lost = true; let (row, by, name) = (g.row, std::mem::take(&mut g.by), g.name.clone()); let j = &mut self.f.jets[row]; if j.dead { return } (j.dead, j.guest) = (true, false); let p = j.pos; self.f.boom(p); if let Some(g) = self.guests.iter().find(|g| g.row == by && by > 0 && merge::side(by) != merge::side(row)) { Server::post(g, &line(&Down::News(News::Jet(row)))) } self.tell(merge::bout(row), &format!("{name} is down. {}.", clean(why, 60)))
    }
    /// The matches go on: count down, set out a round, see who is left, and count the score.
    fn matches(&mut self, dt: f32) {
        for b in 0..merge::BOUTS {
            if !self.bouts[b].full() { continue } let rows = merge::rows(b); let m = &mut self.bouts[b];
            if m.round == 0 && m.wait == 0. { m.wait = 6.; let s = self.state(); self.all(&s); continue }
            if m.wait > 0. {
                m.wait -= dt; if m.wait > 0. { continue } m.wait = 0.; if let Some(w) = m.score.iter().position(|n| *n >= merge::WINS) { let who: Vec<&str> = m.seats.iter().skip(w).step_by(2).flatten().map(|s| s.name.as_str()).collect(); let s = format!("{} won the match, {} to {}.", who.join(" and "), m.score[w], m.score[1 - w]); self.note(s.clone()); self.end(b, &s); continue }
                m.round += 1; (m.t, m.end, m.hot) = (0., 0., false); self.f.hot &= !(1 << b); let (seats, round, score) = (m.seats.clone(), m.round, m.score); for (r, s) in rows.clone().zip(seats.iter().flatten()) { let mut j = merge::jet(self.f.land, r, s.kind, merge::side(r)); j.guest = !s.ai; self.f.jets[r] = j }
                let s = self.state(); self.all(&s); for k in self.inside(b) { let g = &mut self.guests[k]; (g.lost, g.by) = (false, 0); let (row, n) = (g.row, g.row - rows.start); let mine = n % 2; let they: Vec<String> = seats.iter().skip(1 - mine).step_by(2).flatten().map(|s| format!("{} in the {}", s.name, AIR[s.kind].name)).collect(); let kind = seats[n].as_ref().map_or(0, |s| s.kind); Server::post(g, &line(&Down::Round { row, kind, say: format!("Round {round}, {} to {}. Against {}.", score[mine], score[1 - mine], they.join(" and ")) })) } continue
            }
            m.t += dt; if !m.hot && (self.f.met(b) || m.t > merge::COLD) { m.hot = true; self.f.hot |= 1 << b; let s = self.state(); self.all(&s); self.tell(b, "Fight's on!") } let mid = merge::jet(self.f.land, rows.start, 0, false).post.truncate(); for k in self.inside(b) { let r = self.guests[k].row; if !self.guests[k].lost && self.f.jets[r].pos.truncate().distance(mid) > merge::FAR.1 { let id = self.guests[k].id; self.to(id, &Down::Over(false, "You left the fight.".into())); self.fell(k, "Left the fight") } }
            let up = [0, 1].map(|s| rows.clone().any(|r| merge::side(r) as usize == s && !self.f.jets[r].dead)); let m = &mut self.bouts[b]; let late = m.t > merge::LIMIT; if up[0] && up[1] && !late { continue }
            // whoever is hit in the same moment still counts
            m.end += dt; if m.end < 1.5 && !late { continue } let won = if up[0] == up[1] { None } else { Some(up[1] as usize) }; if let Some(w) = won { m.score[w] += 1 } m.wait = 6.; let score = m.score; for r in rows.clone() { let j = &mut self.f.jets[r]; (j.dead, j.gone, j.guest) = (true, true, false) }
            for k in self.inside(b) { let g = &mut self.guests[k]; g.lost = true; let mine = (g.row - rows.start) % 2; let s = format!("{} {} to {}.", match won { Some(w) if w == mine => "Your round!", Some(_) => "They take the round.", None if late => "Out of time, nobody wins.", None => "Nobody is left, nobody wins." }, score[mine], score[1 - mine]); Server::post(g, &line(&Down::Over(won == Some(mine), s))) } let s = self.state(); self.all(&s)
        }
    }
    fn part(&mut self, k: usize, how: &str) { self.settle(k); self.unseat(k); let g = self.guests.remove(k); self.note(format!("{} {how}.", g.name)); let s = self.state(); self.all(&s) }
    fn command(&mut self, d: Do) -> Result<(), &'static str> {
        let find = |s: &Server, id: u64| s.guests.iter().position(|g| g.id == id).ok_or("That pilot has left.");
        match d {
            Do::Look => return Ok(()),
            Do::Show(at) => { let at = if at.trim().is_empty() { String::new() } else { sock::public(&at).ok_or("Players from outside cannot use that address. It looks like https://pixcs.example.com")? }; self.note(if at.is_empty() { "No longer in the server browser.".into() } else { format!("Shown in the server browser as {at}.") }); self.door.rules.lock().unwrap().public = at }
            Do::Rules { name, password, most, level, always, pace, scenario, merge, about, place } => { let r = Rules { scenario, merge, about: clean(&about, 200), place: clean(&place, 40), name: clean(&name, 40), password: clean(&password, 60), most, level, always, pace, ..self.rules() }; if !r.sound() || most == 0 || r.name.is_empty() { return Err(if merge { "Those settings do not make sense." } else { "Those settings do not make sense. Nevada has no war, only Into the Merge." }) } if password != r.password { return Err("Use plain letters, digits and signs in the password, 60 at most.") } *self.door.rules.lock().unwrap() = r; self.war.level = level; self.note("Settings changed.".into()) }
            // the clock only ever goes forward, so that tasks and turns of the war keep their order
            Do::Time(m) => { let now = self.war.now() % 1440; self.war.hour += ((m % 1440 + 1440 - now) % 1440).div_ceil(60) % 24; self.hour = self.war.hour; self.note("Time of day changed.".into()) }
            Do::Weather(w) => { if w.is_some_and(|w| !(0. ..=1.).contains(&w)) { return Err("There is no such weather.") } self.war.weather = w; self.note("Weather changed.".into()) }
            Do::Kick(id) => { let k = find(self, id)?; self.to(id, &Down::No("You were sent home by the server's admin.".into())); self.part(k, "was sent home") }
            Do::Ban(id) => { let k = find(self, id)?; let b = (self.guests[k].key.clone(), self.guests[k].name.clone()); self.door.rules.lock().unwrap().bans.push(b); self.to(id, &Down::No("You are not allowed on this server any more.".into())); self.part(k, "was banned") }
            Do::Unban(key) => self.door.rules.lock().unwrap().bans.retain(|b| b.0 != key),
            Do::Say(s) => { let s = clean(&s, 120); if s.is_empty() { return Err("There is nothing to say.") } self.war.tell(format!("Admin: {s}")); self.radio(&format!("Admin: {s}")); self.note(format!("Admin: {s}")) }
            // everything a restart of the program would do, without needing somebody at the computer
            Do::Updates => self.ask_site(),
            Do::Restart => { self.save().map_err(|_| "The war could not be saved, so the server goes on as it is. Is the data folder full or read-only?")?; for i in 0..self.f.orders.len() { self.close(i) } let _ = self.save(); let r = self.rules(); self.all(&Down::No(format!("The server has restarted. It now plays {}{}. Join again.", if r.merge { "Into the Merge over " } else { "" }, scenario(&r.scenario)))); self.guests.clear(); *self.door.playing.lock().unwrap() = (r.scenario.clone(), r.merge); self.bouts = merge::fresh(); self.war = pick_up(&self.dir, &r); (self.hour, self.over, self.empty) = (self.war.hour, 0., 0.); self.f = stage(&self.war, r.merge, (self.t * 1000.) as u32); self.note(format!("The server restarted with {}{}.", if r.merge { "Into the Merge over " } else { "" }, scenario(&r.scenario))) }
            Do::NewWar => { let (l, w) = (self.war.level, self.war.weather); self.war = new_war(l, self.merging()); self.war.weather = w; self.hour = self.war.hour; self.over = 0.; self.f.orders.clear(); self.note("A new war begins.".into()); self.renew("A new war begins. Choose your task.") }
        }
        let s = self.state(); self.all(&s); self.save().map_err(|_| "That is set, but it could not be saved. Is the data folder full or read-only?")
    }
    /// What the admin page shows.
    fn page(&self, bad: Option<&str>) -> String {
        let (r, w) = (self.rules(), &self.war); json!({ "error": bad, "version": VERSION, "site": *self.site.lock().unwrap(), "page": format!("{}/download.html", sock::SITE), "rules": { "name": r.name, "password": r.password, "most": r.most, "level": r.level, "always": r.always, "pace": r.pace, "scenario": r.scenario, "merge": r.merge, "public": r.public, "about": r.about, "place": r.place }, "list": format!("{}/servers.php", sock::SITE), "scenarios": crate::land::WORLDS.iter().map(|s| (s.id, s.name)).collect::<Vec<_>>(), "playing": format!("{}{}", if self.merging() { "Into the Merge over " } else { "" }, scenario(&self.playing())), "merging": self.merging(), "matches": self.bouts.iter().enumerate().map(|(i, b)| (format!("Match {}: {}", i + 1, b.says()), b.seats.iter().flatten().map(|s| format!("{} ({})", s.name, AIR[s.kind].name)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>(), "waiting": r.scenario != self.playing() || r.merge != self.merging(), "bans": r.bans, "clock": w.clock(), "minute": w.now() % 1440, "sky": w.sky().name(), "weather": w.weather, "bars": w.bars().map(|b| (b.0, b.1.clamp(0., 1.), b.2)), "supply": w.ledger(), "squadron": w.squadron, "reds": w.reds, "over": w.over, "news": w.news, "tasks": w.board.iter().map(|t| (t.duty.name(), format!("{}{}", t.place, if t.red { " (red side)" } else { "" }))).collect::<Vec<_>>(), "log": self.log.iter().rev().take(40).collect::<Vec<_>>(),
            "pilots": self.guests.iter().map(|g| json!({ "id": g.id, "name": g.name, "from": g.place.map(|p| format!("{} from {}, place {}", AIR[p.1].name, crate::sim::start_name(p.0), p.2 + 1)), "doing": if self.merging() { if g.row == 0 { "In the lobby".into() } else { format!("In match {}, {}", merge::bout(g.row) + 1, AIR[self.bouts[merge::bout(g.row)].seats[g.row - merge::rows(merge::bout(g.row)).start].as_ref().map_or(0, |s| s.kind)].name) } } else if g.row == 0 { "In the ready room".into() } else if g.lost { "Down".into() } else if self.f.jets[g.row].ground { "On the ground".to_string() } else { self.f.orders.get(g.order).map_or("Flying".into(), |o| format!("Flying: {}, {}", o.task.duty.said(), o.task.place)) } })).collect::<Vec<_>>() }).to_string()
    }
    /// One step of the server's life. The world only turns while somebody is there to see it.
    pub fn turn(&mut self, dt: f32) {
        self.door.pilots.store(self.guests.len(), SeqCst); self.door.clock.store(self.war.now() as usize, SeqCst); self.t += dt; while let Ok(m) = self.rx.try_recv() { match m {
            In::New(id, h, mail, l) => {
                if let Some(k) = self.guests.iter().position(|g| g.key == h.key) { self.part(k, "called again") } if self.guests.len() >= self.rules().most { let _ = mail.try_send(line(&Down::No("The server is full.".into()))); continue }      // the same pilot from a new line: the old one is dead
                let mut name = h.name.clone(); let mut n = 2; while self.guests.iter().any(|g| g.name == name) { name = format!("{} {n}", h.name); n += 1 } self.guests.push(Guest { id, name: name.clone(), key: h.key, mail, line: l, place: None, row: 0, order: 0, lost: false, silent: 0., asked: -9., by: 0 }); self.note(format!("{name} has come in.")); for m in self.whole() { self.to(id, &m) } let s = self.state(); self.all(&s) }
            In::Up(id, m) => if let Some(k) = self.guests.iter().position(|g| g.id == id) { self.pilot(k, m) }, In::Gone(id) => if let Some(k) = self.guests.iter().position(|g| g.id == id) { self.part(k, "has left") },
            In::Admin(d, back) => { let r = self.command(d); let _ = back.send(self.page(r.err())); } } }
        for k in (0..self.guests.len()).rev() { self.guests[k].silent += dt; if self.guests[k].silent > 20. { self.part(k, "went silent") } }
        let rules = self.rules(); let flying = self.guests.iter().any(|g| g.row > 0); if self.guests.is_empty() && !rules.always { return self.keep() }
        if self.merging() { if self.guests.is_empty() { if self.f.t > 600. { self.f = stage(&self.war, true, 0) } } else { self.f.under(&self.war); self.f.step(Default::default(), dt); self.matches(dt); self.world(dt) } return self.keep() }
        let up: Vec<bool> = self.f.people().map(|i| self.f.jets[i].enemy).collect(); if !up.is_empty() { self.war.tide = up.iter().filter(|r| **r).count() as f32 / up.len() as f32 }       // whichever side has pilots finds a war it can turn
        for s in self.war.pass(dt * rules.pace) { self.radio(&format!("Strike: {s}")); self.note(s) } if self.war.hour > self.hour { for red in [false, true] { let more = self.war.hour - self.hour; let n = self.war.hangar(red); *n = (*n + more).min(SQUADRON).max(*n) } self.hour = self.war.hour }
        if self.war.over.is_some() { if self.over == 0. { let s = self.war.over.clone().unwrap().1; self.radio(&format!("Strike to all: {s}")); self.note(s) } self.over += dt; if self.over > 600. { let _ = self.command(Do::NewWar); } }
        if !self.guests.is_empty() { self.f.muster(&mut self.war); self.f.under(&self.war); self.f.step(Default::default(), dt); self.world(dt) }
        // the watch changes when nobody is in the air to notice
        if flying { self.empty = 0. } else { self.empty += dt } let up = self.f.people().any(|i| !self.f.jets[i].ground); if self.f.t > LONG && !up || self.f.t > 600. && self.empty > 120. { self.renew("The watch changes and the ships turn back. Choose your place again.") }
        self.keep()
    }
    /// Pass on what happened in the world, count it in the war, and send everyone the new picture.
    fn world(&mut self, dt: f32) {
        for (_, s) in std::mem::take(&mut self.f.radio) { if !self.merging() { self.radio(&s) } }
        for (i, n) in std::mem::take(&mut self.f.news) { match n { News::Ground(at) if !self.f.orders.iter().any(|o| o.targets.contains(&at) && self.f.targets[at].must) => self.war.also(&self.f.targets[at]), News::Jet(k) if !self.f.orders.iter().any(|o| o.jets.contains(&k)) => if self.f.jets[k].big.is_none() { self.war.downed(self.f.jets[k].enemy) }, News::Hurt { from, .. } => if let Some(g) = self.guests.iter_mut().find(|g| g.row == i && i > 0) { g.by = from }, _ => {} } if let Some(g) = self.guests.iter().find(|g| g.row == i && i > 0) { Server::post(g, &line(&Down::News(n))) } }
        let mut lost = [0; 2]; for j in self.f.jets.iter_mut().filter(|j| j.lead.is_some() && j.dead && !j.gone && !j.told) { j.told = true; lost[j.enemy as usize] += 1 } for red in [false, true] { let n = self.war.hangar(red); *n = n.saturating_sub(lost[red as usize]) } let hit = std::mem::take(&mut self.f.blue); for q in &mut self.war.fronts { q.roc = (q.roc - hit[0] as f32 * 0.7).max(5.); q.pla = (q.pla - hit[1] as f32 * 0.7).max(0.) }
        for i in 0..self.f.orders.len() { let flown = self.guests.iter().any(|g| g.row > 0 && !g.lost && g.order == i); let o = &mut self.f.orders[i]; if o.told { continue } o.idle = if flown { 0. } else { o.idle + dt }; if o.closed || o.idle > 120. { self.close(i) } }
        if self.t - self.sent[0] > 0.08 { self.sent[0] = self.t; let m = net::air(&mut self.f); self.all(&m) } if self.t - self.sent[1] > 1. { self.sent[1] = self.t; let m = net::ground(&self.f); self.all(&m) } if self.t - self.sent[2] > 2. { self.sent[2] = self.t; let m = self.state(); self.all(&m) }
    }
    fn keep(&mut self) { if self.t - self.sent[3] > 15. { self.sent[3] = self.t; if let Err(e) = self.save() { self.note(format!("The war could not be saved: {e}")) } } }
}
#[cfg(test)]
mod tests {
    use super::*; use crate::{land::here, sim::places}; use crate::{net::{Client, Event}, sim::{Arm, Ctl, Deed, Mode, LOADS}, war::Duty};
    fn open(name: &str) -> (Server, PathBuf) { let d = std::env::temp_dir().join(format!("pixcs-{name}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); (Server::open(d.clone(), 0, Some("boss".into())).unwrap(), d) }
    fn call(s: &mut Server, name: &str, key: &str, password: &str) -> Result<Client, String> { let rx = Client::call(&format!("http://127.0.0.1:{}/", s.at.port()), name, key, password); loop { if let Ok(c) = rx.try_recv() { return c } s.turn(0.02); std::thread::sleep(Duration::from_millis(2)) } }
    /// Let the server and every game run on together for a while.
    fn run(s: &mut Server, all: &mut [(&mut Client, &mut Fight)], secs: f32) -> Vec<Event> { let mut v = vec![]; for _ in 0..(secs / 0.03) as usize { s.turn(0.03); std::thread::sleep(Duration::from_millis(8)); for (c, f) in all.iter_mut() { v.extend(c.hear(f)); if v.iter().any(|e| matches!(e, Event::Seat(_))) { return v } f.step(Ctl { power: f.jets[0].power, ..Default::default() }, 0.03); c.talk(f) } } v }
    fn sit(s: &mut Server, c: &mut Client, task: &Task, start: usize, kind: usize, wing: usize) -> Fight { c.send(&Up::Join { start, kind, load: LOADS[0].1, mates: vec![LOADS[0].1; wing], task: task.clone() }); let mut f = Fight::visit(&s.war, start, LOADS[0].1, 1); for e in run(s, &mut [(c, &mut f)], 1.5) { match e { Event::Seat(p) => return c.seat(p, LOADS[0].1), Event::Out(w) => panic!("{w}"), _ => {} } } panic!("no seat") }
    fn fly(f: &mut Fight, p: Vec3) { let mut j = Jet::new(p, 0., 200., f.red()); j.power = 0.75; j.stores = LOADS[0].1; f.jets[0] = j; f.flew = true }
    const A: &str = "aaaaaaaaaaaaaaaaaaaa"; const B: &str = "bbbbbbbbbbbbbbbbbbbb";

    #[test] fn wingmen_bring_their_own_loads() {
        let (mut s, d) = open("mates"); let _c = call(&mut s, "Pilot", &"7".repeat(20), "").unwrap(); let t = s.war.board.iter().find(|t| !t.red).unwrap().clone(); let l = [LOADS[1].1, LOADS[2].1, LOADS[3].1, LOADS[0].1]; let mut heavy = LOADS[0].1; heavy[3] = 41;
        assert!(s.join(0, 0, 0, LOADS[0].1, vec![LOADS[0].1, heavy], t.clone()).is_err()); s.join(0, 0, 0, LOADS[0].1, l.to_vec(), t).unwrap(); let v: Vec<_> = s.f.jets.iter().filter(|j| j.boss == 1 && j.lead.is_some()).map(|j| (j.stores, j.kit)).collect(); assert_eq!(v, [(l[0], l[0]), (l[1], l[1]), (l[2], l[2])]); std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn pilots_may_fly_without_a_task() {
        for w in crate::land::wars() { for side in [false, true] { let (s, d) = open("roam"); { let r = Rules { scenario: w.id.into(), ..s.rules() }; *s.door.rules.lock().unwrap() = r; s.save().unwrap() } drop(s); std::fs::remove_file(d.join(format!("war-{}.json", w.id))).ok(); let mut s = Server::open(d.clone(), 0, None).unwrap(); assert!(here().id == w.id); let make = |r: bool| (0..AIR.len()).find(|k| crate::sim::at_war(*k) && crate::sim::is_red(*k) == r).unwrap(); let mut c = call(&mut s, "Ann", A, "").unwrap(); let t = s.war.roam(side); let kind = make(side); let start = starts(kind).find(|q| !s.war.shut_out(*q)).unwrap_or_else(|| panic!("{}: {} has no field: {:?} {:?}", w.id, AIR[kind].name, starts(kind), s.war.carriers)); let mut f = sit(&mut s, &mut c, &t, start, kind, 0); run(&mut s, &mut [(&mut c, &mut f)], 3.);
            assert!(f.roams() && !s.f.orders[0].closed && f.steer_to(0).0 == "TGT" && f.calls().iter().any(|c| c.0 == crate::ramp::Call::Task), "{:?}", f.steer_to(0)); let n = s.f.orders.len(); assert!(s.order(&t, Vec3::ZERO) == Some(0) && s.f.orders.len() == n);
            if w.id != "midway42" && !(w.id == "japan45" && side) { let k = s.f.targets.iter().position(|q| q.hp > 0. && q.cargo.is_none() && q.kind.blue() == side && !q.kind.ship() && !matches!(q.kind, crate::sim::Kind::Hulk | crate::sim::Kind::Bridge | crate::sim::Kind::Pilot | crate::sim::Kind::Jolly | crate::sim::Kind::Junk)).unwrap(); let quiet = s.war.quiet(); let men = |s: &Server| if quiet { if side { s.war.fleet } else { s.war.fighters } } else { s.war.fronts.iter().map(|q| if side { q.roc } else { q.pla }).sum::<f32>() }; let was = men(&s); s.f.news.push((1, News::Ground(k))); s.world(0.); assert!(men(&s) < was - if w.id == "japan45" { 0.02 } else if quiet { 0.3 } else { 1. }, "{} {side}: {was} to {}", w.id, men(&s)); }      // there only ships stand on the other side
            c.send(&Up::Another); run(&mut s, &mut [(&mut c, &mut f)], 1.5); assert!(!f.roams() && f.goal().1 > 0, "{} {side}: {:?} {:?}", w.id, f.goal(), f.orders.first().map(|o| (&o.task, o.targets.clone(), o.jets.clone()))); drop(c); std::fs::remove_dir_all(d).unwrap() } } crate::land::go("taiwan") }
    #[test] fn only_welcome_guests_get_in() {
        let (mut s, d) = open("door"); let web = |s: &mut Server, pass: &str, body: &str| { let mut c = TcpStream::connect(("127.0.0.1", s.at.port())).unwrap(); write!(c, "POST /do HTTP/1.1\r\nX-Admin: {pass}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap(); let t = std::thread::spawn(move || { let mut v = String::new(); let _ = c.read_to_string(&mut v); v }); while !t.is_finished() { s.turn(0.02); std::thread::sleep(Duration::from_millis(2)) } t.join().unwrap() };
        assert!(web(&mut s, "wrong", "\"Look\"").contains("403")); assert!(web(&mut s, "boss", "{\"Nonsense\":1}").contains("400")); assert!(web(&mut s, "boss", "{\"Rules\":{\"name\":\"Den\",\"password\":\"tiger\",\"most\":2,\"level\":1,\"always\":false,\"pace\":1,\"scenario\":\"taiwan\"}}").contains("\"tiger\"")); assert!(web(&mut s, "boss", "{\"Rules\":{\"name\":\"Den\",\"password\":\"\",\"most\":99,\"level\":1,\"always\":false,\"pace\":1,\"scenario\":\"taiwan\"}}").contains("do not make sense"));
        assert!(call(&mut s, "Ann", A, "").err().unwrap().contains("needs a password")); assert!(call(&mut s, "Ann", A, "lion").err().unwrap().contains("not right")); let mut a = call(&mut s, "Ann", A, "tiger").unwrap(); let b = call(&mut s, "Ann", B, "tiger").unwrap(); assert!(call(&mut s, "Cy", "cccccccccccccccccccc", "tiger").err().unwrap().contains("full")); assert_eq!(s.guests[1].name, "Ann 2");
        for junk in ["\n", "{\n", "{\"game\":1}\n", "GET /../server.json HTTP/1.1\r\n\r\n", "\u{0}\u{1}\n"] { let mut c = TcpStream::connect(("127.0.0.1", s.at.port())).unwrap(); let _ = c.write_all(junk.as_bytes()); s.turn(0.02) }
        let (id, now) = (s.guests[0].id, s.war.now()); web(&mut s, "boss", "{\"Weather\":1.0}"); web(&mut s, "boss", "{\"Time\":1380}"); assert!(s.war.weather == Some(1.) && s.war.now() >= now && (s.war.now() % 1440).abs_diff(1380) < 60, "{}", s.war.clock()); web(&mut s, "boss", &format!("{{\"Ban\":{id}}}")); assert_eq!(s.guests.len(), 1);
        let mut f = Fight::visit(&s.war, 0, LOADS[0].1, 1); std::thread::sleep(Duration::from_millis(50)); assert!(a.hear(&mut f).iter().any(|e| matches!(e, Event::Gone(w) if w.contains("not allowed")))); assert!(call(&mut s, "Ann", A, "tiger").err().unwrap().contains("not allowed")); drop(b); for _ in 0..50 { s.turn(0.02); std::thread::sleep(Duration::from_millis(4)) } assert!(s.guests.is_empty());
        // the war is still there after a restart, and so are the settings
        s.war.fronts[0].pla = 33.; s.save().unwrap(); let t = Server::open(d.clone(), 0, None).unwrap(); assert!(t.war.fronts[0].pla == 33. && t.rules().password == "tiger" && t.rules().bans.len() == 1 && t.admin() == "boss"); std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn bad_guests_do_no_harm() {
        let (mut s, d) = open("harm"); let mut a = call(&mut s, "Ann", A, "").unwrap(); let t = s.war.own(Duty::Strike, s.war.line(1), false); let mut f = sit(&mut s, &mut a, &t, 0, 0, 0); let row = a.row;
        // numbers that are none, or would become none on the way to the others
        let mut r = net::row(row, &s.f.jets[row]); assert!(net::sound(&r)); r.3 = 3e38; assert!(!net::sound(&r)); (r.3, r.2) = (100., 3e38); assert!(!net::sound(&r));
        (s.f.jets[row].f, s.f.jets[row].u, s.f.jets[row].vel) = (Vec3::Y, Vec3::Z, Vec3::new(0., -20., 0.)); for _ in 0..40 { s.f.heed(row, Deed::Missile { arm: Arm::Aim120, target: None, mark: None }) } assert_eq!(s.f.missiles.len(), 16); s.f.step(Default::default(), 0.03); let sky = serde_json::to_string(&net::air(&mut s.f)).unwrap(); assert!(serde_json::from_str::<Down>(&sky).is_ok(), "{sky}");
        // hanging up on the way down costs the aircraft
        let had = s.war.squadron; s.f.jets[row].hp = -5.; s.pilot(0, Up::Leave); assert!(s.war.squadron == had - 1 && s.guests[0].row == 0); run(&mut s, &mut [(&mut a, &mut f)], 0.1); drop(a);
        // lines that say nothing make room for one that does; the server runs on Linux, and on Windows closing a line does not wake whoever reads it
        if cfg!(unix) { let quiet: Vec<_> = (0..CROWD).map(|_| { let mut c = TcpStream::connect(("127.0.0.1", s.at.port())).unwrap(); c.write_all(b"GET /play HTTP/1.1\r\nSec-WebSocket-Key: x\r\n\r\n").unwrap(); c }).collect(); std::thread::sleep(Duration::from_millis(300)); for w in s.door.waiting.lock().unwrap().iter_mut() { w.1 -= WAIT * 2 } assert!(call(&mut s, "Bo", B, "").is_ok()); drop(quiet) }
        // a damaged settings file must not open the door to everyone
        std::fs::write(d.join("server.json"), "{\"password\": \"tiger\",}").unwrap(); for _ in 0..2 { assert!(Server::open(d.clone(), 0, None).err().unwrap().to_string().contains("damaged")) } std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn another_scenario_waits_for_a_restart() {
        let (mut s, d) = open("scenario"); let mut a = call(&mut s, "Ann", A, "").unwrap(); s.war.fronts[0].pla = 33.; s.door.rules.lock().unwrap().scenario = "vietnam72".into(); assert!(call(&mut s, "Bo", B, "").is_ok() && s.page(None).contains("\"waiting\":true"));
        s.command(Do::Restart).unwrap(); std::thread::sleep(Duration::from_millis(50)); let mut f = Fight::visit(&s.war, 0, LOADS[0].1, 1); assert!(a.hear(&mut f).iter().any(|e| matches!(e, Event::Gone(w) if w.contains("now plays Vietnam 1972"))) && s.guests.is_empty() && s.war.fronts[0].pla != 33.); assert!(call(&mut s, "Ann", A, "").unwrap().scenario == "vietnam72");
        assert!(here().id == "vietnam72" && s.war.sound()); for _ in 0..300 { s.f.step(Default::default(), 1. / 30.) } assert!(s.f.jets.iter().all(|j| crate::sim::at_war(j.kind) || j.big.is_some() || j.kind == j.enemy as usize * 2));
        assert!(s.command(Do::Rules { name: "Den".into(), password: "".into(), most: 9, level: 1, always: false, pace: 1., scenario: "mars".into(), merge: false, about: String::new(), place: String::new() }).is_err()); s.command(Do::Rules { name: "Den".into(), password: "".into(), most: 9, level: 1, always: false, pace: 1., scenario: "taiwan".into(), merge: false, about: String::new(), place: " Toronto, Canada ".into() }).unwrap(); assert_eq!(s.rules().place.trim(), "Toronto, Canada"); s.command(Do::Restart).unwrap(); assert!(s.war.fronts[0].pla == 33. && call(&mut s, "Ann", A, "").is_ok()); std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn two_pilots_fight_the_same_war() {
        let (mut s, d) = open("two"); let (mut a, mut b) = (call(&mut s, "Ann", A, "").unwrap(), call(&mut s, "Bo", B, "").unwrap()); let t = s.war.own(Duty::Strike, s.war.line(1), false); let mut fa = sit(&mut s, &mut a, &t, 0, 0, 1); let mut fb = sit(&mut s, &mut b, &t, 0, 0, 0);
        // the same task, places side by side, and each sees the other
        assert!(s.guests[0].order == s.guests[1].order && fa.orders[0].task == fb.orders[0].task && fa.spot != fb.spot && a.row != b.row); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.6); let gap = fa.jets[b.row].pos.distance(fb.jets[0].pos); assert!(!fa.jets[b.row].dead && gap < 1. && fa.jets[b.row].pos.distance(fa.jets[0].pos) < 45., "{gap}"); assert_eq!(a.name(b.row), "Bo"); assert_eq!(a.free(0, 0), SPOTS - 2);
        // in the air they still agree, the wingman follows, and a bomb of one is seen and counted by both
        let k = fa.orders[0].targets.start; let q = fa.targets[k].pos; fly(&mut fa, q + Vec3::new(0., -6000., 3000.)); fly(&mut fb, q + Vec3::new(300., -6200., 3000.)); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 9.); let gap = fa.jets[b.row].pos.distance(fb.jets[0].pos); println!("they disagree by {gap:.1} m at 200 m/s"); assert!(gap < 60. && fa.wingmen().count() == 1 && fb.wingmen().count() == 0, "{gap}");
        fa.mode = Mode::Ground; fa.deeds.push(Deed::Bomb { arm: Arm::Gbu12, mark: Some(k), pos: (fa.jets[0].pos).into(), vel: [0., 150., 0.] }); fly(&mut fa, q + Vec3::new(0., -2500., 3000.)); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 1.); s.f.targets[k].hp = 1.; s.f.heed(a.row, Deed::Shot { jet: false, at: k, by: 25. }); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 1.5); assert!(fa.targets[k].hp <= 0. && fb.targets[k].hp <= 0. && !fa.targets[k].gone && fb.targets[k].gone);
        // a jet shot down by one counts for that one only
        let e = (CREW + 1..s.f.jets.len()).find(|i| s.f.jets[*i].enemy && !s.f.jets[*i].dead).unwrap(); let p = s.f.jets[e].pos; fly(&mut fb, p + Vec3::new(0., -900., 0.)); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.3); for _ in 0..12 { fb.deeds.push(Deed::Shot { jet: true, at: e, by: 11. }) } run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.6); assert!(fa.jets[e].dead && fb.jets[e].dead && fb.kills == 1 && fa.kills == 0 && !fb.jets[e].gone && fa.jets[e].gone);
        // what the server hits is felt, a lost aircraft leaves the squadron, and the pilot may go again
        let had = s.war.squadron; s.f.news.push((b.row, News::Hurt { by: 1000., why: "Shot down".into(), from: 0, at: [0.; 3] })); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.4); assert!(fb.doom.is_some()); fb.eject(); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.4); assert!(s.war.squadron == had - 1 && fa.jets[b.row].dead); b.leave(); let fb = sit(&mut s, &mut b, &t, here().homes, 0, 0); assert!(fb.parked().is_some() && fb.decks[0].over(fb.jets[0].pos));
        // rubbish does no harm
        let (n, row) = (s.f.missiles.len(), a.row); for d in [Deed::Missile { arm: Arm::Aim120, target: Some(99999), mark: Some(99999) }, Deed::Bomb { arm: Arm::Mk82, mark: None, pos: [1e30, 0., 0.], vel: [0.; 3] }, Deed::Shot { jet: true, at: 99999, by: 1e9 }, Deed::Shot { jet: false, at: 99999, by: 1. }, Deed::Decoy { radar: true, odds: 1e9 }, Deed::Wing(Job::Jet(99999)), Deed::Wing(Job::Bomb(99999)), Deed::Missile { arm: Arm::Tank, target: None, mark: None }] { s.f.heed(row, d) } assert!(s.f.missiles.len() == n + 1); run(&mut s, &mut [(&mut a, &mut fa)], 0.5); std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn both_sides_meet_in_one_war() {
        let (mut s, d) = open("sides"); let (mut a, mut b) = (call(&mut s, "Ann", A, "").unwrap(), call(&mut s, "Bo", B, "").unwrap()); let (ta, tb) = (s.war.own(Duty::Support, s.war.line(1), false), s.war.own(Duty::Support, s.war.line(1), true)); let mut fa = sit(&mut s, &mut a, &ta, 0, 0, 0); let mut fb = sit(&mut s, &mut b, &tb, shore(), 2, 1);
        // the same field of battle from two sides: each has the other's armour as the task, and sees the other as an enemy
        run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.5); assert!(!fa.red() && fb.red() && fb.jets[0].make() == 2 && fa.jets[b.row].enemy && !fb.jets[a.row].enemy && s.f.orders.len() == 2); for f in [&fa, &fb] { assert!(f.orders[0].targets.clone().any(|k| f.targets[k].must) && f.orders[0].targets.clone().all(|k| !f.targets[k].must || f.foe(f.targets[k].kind))) } assert!(s.war.board.iter().filter(|t| t.red).count() == 5 && s.war.board.iter().filter(|t| !t.red).count() == 5);
        // everyone knows whose missile it is, for the view that goes along with your own
        let p = s.f.jets[a.row].pos + Vec3::Z * 3000.; s.f.missiles.push(crate::sim::Missile { pos: p, vel: Vec3::X * 300., target: None, mark: None, arm: Arm::Aim9, t: 0., enemy: false, radar: false, by: None, from: a.row }); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.4); assert_eq!((fa.missiles[0].from, fb.missiles[0].from), (0, a.row));
        // a red pilot cannot take a blue task or a blue field
        for (start, kind, t) in [(shore(), 2, &ta), (shore(), 0, &ta), (0, 0, &tb), (here().homes, 4, &ta), (0, 10, &ta), (0, 99, &ta), (places(), 2, &tb)] { assert!(s.join(1, start, kind, LOADS[0].1, vec![], t.clone()).is_err()) }
        // Ann shoots Bo down: it is felt, credited, and paid for by the PLA's side only
        let p = s.war.line(1).extend(4000.); fly(&mut fa, p); fly(&mut fb, p + Vec3::new(0., 900., 0.)); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.4); let had = (s.war.squadron, s.war.reds); for _ in 0..40 { fa.deeds.push(Deed::Shot { jet: true, at: b.row, by: 11. }) } run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.6); assert!(fb.doom.is_some(), "{}", fb.jets[0].hp); fb.eject(); run(&mut s, &mut [(&mut a, &mut fa), (&mut b, &mut fb)], 0.5);
        assert!((s.war.squadron, s.war.reds) == (had.0, had.1 - 1) && fa.kills == 1 && fa.jets[b.row].dead, "{} {:?}", fa.kills, (s.war.squadron, s.war.reds)); std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn nobody_starts_inside_another() {
        let (mut s, d) = open("mixed"); let _v: Vec<Client> = (0..5).map(|i| call(&mut s, "Pilot", &format!("{i}").repeat(20), "").unwrap()).collect(); let t = s.war.board.iter().find(|t| !t.red).unwrap().clone(); let field = here().decks.len().min(2);
        for (k, (start, kind)) in [(0, 0), (0, 5), (0, 0), (field, 1), (field, 4)].into_iter().enumerate() { assert!(s.join(k, start, kind, crate::sim::loads(kind)[0].1, vec![], t.clone()).is_ok(), "{k}") }
        let p: Vec<_> = s.guests.iter().map(|g| s.f.jets[g.row].pos).collect(); for a in 0..5 { for b in 0..a { assert!(p[a].distance(p[b]) > 14., "{a} and {b}: {} m", p[a].distance(p[b])) } } let _ = std::fs::remove_dir_all(d);
    }
    #[test] fn places_fill_up_and_the_watch_changes() {
        let (mut s, d) = open("places"); let mut v: Vec<Client> = (0..5).map(|i| call(&mut s, "Pilot", &format!("{i}").repeat(20), "").unwrap()).collect(); let t = s.war.board.iter().find(|t| !t.red && t.duty != crate::war::Duty::Fleet).unwrap().clone(); /* escorts shoot by themselves, so a fleet defence can end half done with nobody there */ for c in v.iter_mut().take(4) { sit(&mut s, c, &t, 2, 1, 0); } assert!(!s.war.board.contains(&t) && s.f.orders.len() == 1); let c = &mut v[4]; let mut f = Fight::visit(&s.war, 2, LOADS[0].1, 1);
        c.send(&Up::Join { start: 2, kind: 1, load: LOADS[0].1, mates: vec![], task: t.clone() }); assert!(run(&mut s, &mut [(c, &mut f)], 0.6).iter().any(|e| matches!(e, Event::Out(w) if w.contains("taken")))); c.send(&Up::Join { start: here().homes, kind: 1, load: LOADS[0].1, mates: vec![], task: t.clone() }); assert!(run(&mut s, &mut [(c, &mut f)], 0.6).iter().any(|e| matches!(e, Event::Out(w) if w.contains("cannot start"))));
        // nobody flew it, so it goes back on the board when they leave, and the world starts afresh
        for c in &mut v { c.leave() } run(&mut s, &mut [(&mut v[4], &mut f)], 0.5); assert!(s.f.people().count() == 0); for q in &mut s.guests { q.silent = -1e6 } for _ in 0..1300 { s.turn(0.1) } assert!(s.f.orders[0].told && s.war.board.contains(&t), "{:?} {} {}", t.duty, s.f.share(0), s.f.orders[0].closed); s.f.t = LONG + 1.; s.turn(0.1); assert!(s.f.t < 1. && s.f.orders.is_empty()); std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn a_server_is_listed_only_when_the_host_wants() {
        use std::io::{Read, Write}; let d = std::env::temp_dir().join(format!("pixcs-listed-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut s = Server::open(d.clone(), 0, None).unwrap(); let port = s.at.port();
        let info = || { let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap(); write!(c, "GET /info HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").unwrap(); let mut a = String::new(); let _ = c.read_to_string(&mut a); a };
        assert!(info().contains("404") && s.command(Do::Show("192.168.1.4".into())).is_err() && info().contains("404")); s.command(Do::Show("pixcs.example.com".into())).unwrap(); let a = info(); let body = a.split_once("\r\n\r\n").unwrap().1; let v = net::list(&format!("[{body}, {{\"name\": 3}}]")); assert!(v.len() == 1 && v[0].at == "https://pixcs.example.com" && !v[0].locked && !a.contains("admin"), "{a}");
        s.command(Do::Show("".into())).unwrap(); assert!(info().contains("404")); let _ = std::fs::remove_dir_all(&d);
    }
    #[test] fn twelve_to_a_side() {
        let (mut s, _d) = open("side"); s.command(Do::Rules { name: "Den".into(), password: "".into(), most: 24, level: 1, always: false, pace: 1., scenario: "taiwan".into(), merge: false, about: String::new(), place: String::new() }).unwrap(); let mut v = vec![];
        for i in 0..14 { v.push(call(&mut s, &format!("P{i}"), &format!("{i:020}"), "").unwrap()) } let blue = s.war.board.iter().find(|t| !t.red && crate::helo::need(t.duty).is_none() && t.duty != crate::war::Duty::Subs).unwrap().clone(); let red = s.war.board.iter().find(|t| t.red && crate::helo::need(t.duty).is_none() && t.duty != crate::war::Duty::Subs).unwrap().clone(); let own = |t: &Task| Task { own: true, ..t.clone() };
        for k in 0..12 { assert_eq!(s.join(k, k % 3, 1, LOADS[0].1, vec![], own(&blue)), Ok(()), "pilot {k}") } assert!(s.join(12, 3, 1, LOADS[0].1, vec![], own(&blue)).unwrap_err().contains("Twelve")); assert_eq!(s.join(13, shore() + 2, 3, LOADS[0].1, vec![], own(&red)), Ok(()));
        // everyone of your side is marked for you, and nobody of the other
        let mut f = v[0].seat((0, 1, 0), LOADS[0].1); for _ in 0..40 { s.turn(0.05); std::thread::sleep(Duration::from_millis(4)); v[0].hear(&mut f); } assert_eq!(f.pals.len(), 11); assert!(f.pals.iter().all(|p| p.1 != "P0" && p.1 != "P13"));
    }
    /// How much a busy hour costs the computer it runs on, and the line of each pilot.
    #[test] fn a_full_server_keeps_up() {
        let mut f = Fight::front(&War::new(9, 1), 9); for i in 1..=12 { let mut j = Jet::new(Vec3::new(i as f32 * 900., i as f32 * 700., 3000.), 0., 200., false); j.guest = true; f.jets[i] = j } let from = std::time::Instant::now(); for _ in 0..300 { f.step(Default::default(), 1. / 30.); f.radio.clear(); f.news.clear() }
        let cost = from.elapsed().as_secs_f32() / 10.; let (a, g) = (line(&net::air(&mut f)).len(), line(&net::ground(&f)).len()); let rate = (a as f32 / 0.08 + g as f32) / 1000.; println!("{:.0} % of one core, {a} and {g} bytes, {rate:.0} kB a second for each pilot", cost * 100.); assert!(cost < 0.5 && rate < 120.);
    }
    #[test] fn a_game_can_be_hosted_without_a_server() {
        let d = std::env::temp_dir().join(format!("pixcs-lan-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let h = Host::open(d.clone(), 0, "Ann", "tea", 1, false).unwrap(); let port = h.at.port();
        let u = UdpSocket::bind("127.0.0.1:0").unwrap(); u.set_read_timeout(Some(Duration::from_secs(3))).unwrap(); u.send_to(net::ASK, (Ipv4Addr::LOCALHOST, port)).unwrap(); let mut b = [0; 512]; let (n, who) = u.recv_from(&mut b).unwrap(); let f = Found::read(&b[..n], who).unwrap(); assert_eq!((f.name.as_str(), f.at.as_str()), ("Ann's game", format!("127.0.0.1:{port}").as_str()));
        assert!(Found::read(b"{}", who).is_none() && Found::read(&b[..n / 2], who).is_none()); assert!(Client::call(&f.at, "Bob", B, "coffee").recv().unwrap().is_err()); let mut c = Client::call(&f.at, "Bob", B, "tea").recv().unwrap().unwrap(); assert_eq!(c.server, "Ann's game");
        drop(h); let mut f = Fight::visit(c.war.as_ref().unwrap(), 0, LOADS[0].1, 1); std::thread::sleep(Duration::from_millis(300)); assert!(c.hear(&mut f).iter().any(|e| matches!(e, Event::Gone(s) if s.contains("host")))); drop(Host::open(d.clone(), port, "Ann", "", 1, false).unwrap()); let _ = std::fs::remove_dir_all(&d);      // the door is really shut: it opens again
    }
    /// Two people and a computer pilot in the lobby, a match to the end, and somebody who walks out.
    #[test] fn into_the_merge() {
        let d = std::env::temp_dir().join(format!("pixcs-merge-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let r = Rules { scenario: "nevada".into(), merge: true, ..Default::default() }; assert!(r.sound() && !Rules { merge: false, ..r.clone() }.sound()); std::fs::create_dir_all(&d).unwrap(); log::save(&r, &d.join("server.json")).unwrap();
        let mut s = Server::open(d.clone(), 0, None).unwrap(); let (mut a, mut b) = (call(&mut s, "Merlin", A, "").unwrap(), call(&mut s, "Tully", B, "").unwrap()); let (mut f, mut g) = (Fight::arena(&s.war, Role::Guest), Fight::arena(&s.war, Role::Guest)); assert_eq!(a.bouts.len(), merge::BOUTS);
        // rounds are waited for here, and what each side is told comes back
        fn go(s: &mut Server, v: &mut [(&mut Client, &mut Fight)], secs: f32) -> Vec<String> { let mut said = vec![]; for _ in 0..(secs / 0.03) as usize { s.turn(0.03); std::thread::sleep(Duration::from_millis(1)); for (c, f) in v.iter_mut() { for e in c.hear(f) { match e { Event::Round(kind) => **f = c.round(kind), Event::Out(w) => said.push(w), _ => {} } } if f.over.is_none() { f.step(Ctl { power: 0.8, ..Default::default() }, 0.03) } c.talk(f) } } said }
        a.send(&Up::Sit { row: 1, kind: 0 }); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 0.6); b.send(&Up::Sit { row: 1, kind: 3 }); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 0.6); assert_eq!((a.mine, b.mine), (1, 0)); b.send(&Up::Join { start: 0, kind: 0, load: LOADS[0].1, mates: vec![], task: s.war.roam(false) }); b.send(&Up::Sit { row: 2, kind: 2 }); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 1.); assert_eq!(b.mine, 2); assert_eq!(a.bouts[0].seats[1].as_ref().unwrap().kind, 2);
        go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 6.5); assert_eq!((a.row, b.row), (1, 2)); for (me, k) in [(&f, 2), (&g, 1)] { assert!(!me.jets[k].dead && me.jets[k].enemy != me.red() && me.jets[0].stores == [0; crate::sim::SLOTS] && me.jets[0].rounds > 0., "{:?}", me.radio); assert!((5000. ..6500.).contains(&me.jets[k].pos.distance(me.jets[0].pos)), "{}", me.jets[k].pos.distance(me.jets[0].pos)) } assert!(f.radio.iter().any(|r| r.1.contains("Against Tully in the J-11")), "{:?}", f.radio);
        // guns only, whatever a game says, and those stay cold until the first pass
        assert!(f.safe().is_some_and(|s| s.contains("cold"))); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 17.); assert!(f.safe().is_none() && g.safe().is_none(), "{:?} {:?}", f.safe(), f.radio);
        a.send(&Up::Deed(Deed::Missile { arm: Arm::Aim9, target: Some(2), mark: None })); a.send(&Up::Deed(Deed::Bomb { arm: Arm::Mk82, mark: None, pos: f.jets[0].pos.into(), vel: [0.; 3] })); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 0.3); assert!(s.f.missiles.is_empty() && s.f.bombs.is_empty());
        for n in 1..=merge::WINS { g.over = Some((false, "Shot down".into())); g.jets[0].dead = true; go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 3.); assert_eq!(s.bouts[0].score, [n, 0]); assert!(f.over.as_ref().is_some_and(|o| o.0) && g.over.as_ref().is_some_and(|o| !o.0)); if n < merge::WINS { go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 5.5); assert!(f.over.is_none() && g.over.is_none()) } }
        let said = go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 6.); assert!(said.len() == 2 && said[0].contains("Merlin won the match, 3 to 0"), "{said:?}"); assert_eq!((a.mine, b.mine, s.bouts[0].round), (0, 0, 0));
        // two against two with a computer pilot on each side; nobody else can put one there, and the match ends when a person leaves
        a.send(&Up::Sit { row: 13, kind: 0 }); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 0.5); b.send(&Up::Rival { row: 14, kind: Some(0) }); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 0.5); assert!(s.bouts[6].seats[1].is_none()); b.send(&Up::Sit { row: 14, kind: 27 }); a.send(&Up::Rival { row: 15, kind: Some(0) }); a.send(&Up::Rival { row: 16, kind: Some(2) }); go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 9.); assert_eq!(s.bouts[6].round, 1); assert!(f.jets[15].enemy == f.red() && f.jets[14].enemy != f.red() && f.jets[16].enemy != f.red()); assert!(s.page(None).contains("Merlin"));
        b.leave(); let said = go(&mut s, &mut [(&mut a, &mut f), (&mut b, &mut g)], 1.); assert!(said.iter().any(|t| t.contains("Tully has left")), "{said:?}"); assert!(s.bouts[6].seats.iter().all(|q| q.is_none()) && s.f.jets[1..=CREW].iter().all(|j| j.dead)); drop(s); let _ = std::fs::remove_dir_all(&d);
    }
    /// Company for a picture of the lobby: a few made-up pilots join the server at PIXCS_DIAL, take places and stay for a while.
    #[test] #[ignore] fn company() {
        let at = std::env::var("PIXCS_DIAL").unwrap(); crate::land::go("nevada"); let mut v: Vec<Client> = [("Merlin", 3, 1), ("Tully", 4, 6), ("Rook", 5, 28), ("Saber", 13, 0), ("Juno", 14, 7), ("Doc", 16, 3)].into_iter().map(|(n, row, kind)| { let c = Client::call(&at, n, &format!("{n}-{}", secret()), "").recv().unwrap().unwrap(); c.send(&Up::Sit { row, kind }); c }).collect(); let mut f = Fight::arena(v[0].war.as_ref().unwrap(), Role::Guest);
        for _ in 0..600 { std::thread::sleep(Duration::from_millis(50)); for c in &mut v { for e in c.hear(&mut f) { if let Event::Gone(w) = e { println!("{w}"); return } } let _ = c.talk(&mut f); } }
    }
    /// Computer pilots shoot each other down with guns alone, in jets and in propeller aircraft.
    #[test] fn computer_pilots_settle_it_with_guns() {
        let hit = std::thread::scope(|z| { let v: Vec<_> = [(0, 2), (1, 3), (27, 33), (4, 5)].into_iter().flat_map(|k| [1, 2].map(|n| (k, n))).map(|((x, y), n)| z.spawn(move || { crate::land::go("nevada"); let mut f = Fight::arena(&new_war(1, true), Role::Host); for (r, k) in [(1, x), (2, y)] { f.jets[r] = merge::jet(f.land, r, k, merge::side(r)); f.jets[r].pos.x += n as f32 * 70. * r as f32 } let mut t = 0.; while t < merge::LIMIT && f.jets[1..3].iter().all(|j| !j.dead) { if f.met(0) { f.hot = 1 } f.step(Default::default(), 1. / 30.); t += 1. / 30. } println!("{} against {}: {:?} after {t:.0} s, missiles {}", AIR[x].name, AIR[y].name, f.jets[1..3].iter().map(|j| !j.dead).collect::<Vec<_>>(), f.missiles.len()); assert!(f.missiles.is_empty()); (t < merge::LIMIT) as u32 })).collect(); v.into_iter().map(|h| h.join().unwrap()).sum::<u32>() }); assert!(hit >= 4, "{hit} of 8");
    }
}

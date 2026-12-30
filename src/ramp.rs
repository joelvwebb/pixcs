//! On the ground and on the deck: parking places, the way to the runway or the catapult, the ground crew, and the calls a pilot can make.
use crate::{deck::{Deck, Style}, land::{here, Base, RUNWAY}, sim::{deck_of, field, start_at, start_on, Fight, Mission, Order, Snd, FT, KT, NM, WHEELS}};
use macroquad::math::{vec2, vec3, Vec2, Vec3};

/// Places for each kind of aircraft at an airfield, and for Hornets on a ship.
pub const SPOTS: usize = 4;
const LANE: f32 = 95.;              // the lane in front of the parked aircraft
const EXIT: f32 = 390.;             // the taxiways join the runway here, at the middle, and at the other side
pub(crate) const PAD: Vec2 = vec2(120., 100.); // the middle of the parking places, which is the middle of a forward base
const CREW: f32 = 50.;               // seconds to refuel and rearm: chocks, fuel, weapons one by one, and the turn
/// What can be said on the radio. What is on offer depends on where the aircraft is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Call { Taxi, Takeoff, Hook, Park, Service, Tower, Ship, Tanker, Task, Attack, Join, Out, /// The crew, and what can be asked of them; see rio.rs.
    Talk, Near, Mark, Picture, Six, Weapon, Jam, Decoys, Home, Hush }
/// A parking place in metres from the middle of the runway or the ship, and which way it faces from there.
pub fn spot(ship: Option<&Deck>, kind: usize, n: usize) -> (Vec2, f32) { let n = n % SPOTS; if let Some(d) = ship { let (at, turn) = d.hull.spots; (at[n], turn) } else { (vec2(120., if crate::sim::AIR[kind].easy { 40. } else { -150. } + n as f32 * 40.), -90.) } }
/// Whether two types share the parking places there: all do on a ship, and on a field those that `spot` puts in the same row.
pub fn shared(start: usize, a: usize, b: usize) -> bool { field(start).is_none() || crate::sim::AIR[a].easy == crate::sim::AIR[b].easy }
/// The yellow line from `q` to the launch position `c` of a ship, or out to the runway.
pub(crate) fn way_out(ship: Option<&Deck>, q: Vec2, c: Vec2) -> Vec<Vec2> {
    let mut v = vec![q]; let Some(d) = ship else { return if q.x < 75. && (q.y + EXIT).abs() < 20. { vec![q, vec2(0., -EXIT), vec2(0., -EXIT + 80.)] } else if q.y < -EXIT + 25. { vec![q, vec2(LANE - 20., -EXIT), vec2(0., -EXIT), vec2(0., -EXIT + 80.)] } else { vec![q, vec2(LANE, q.y - 20.), vec2(LANE, -EXIT), vec2(0., -EXIT), vec2(0., -EXIT + 80.)] } };
    if d.style() == Style::Ramp { if q.y < -40. { v.push(vec2(6., -52.)) } if q.y < c.y - 30. { v.push(c - vec2(0., 24.)) } else if (q.x - c.x).abs() > 3. { v.push(vec2(16., 20.)); v.push(c - vec2(0., 14.)) } v.push(c); return v }
    if d.style() == Style::Super { if q.y < -52. { v.push(vec2(6., -45.)) } if q.y < 0. { v.push(vec2(6., 10.)) } } if q.y < c.y - 30. { v.push(c - vec2(0., 24.)) } else if q.y < c.y - 12. && (q.x - c.x).abs() > 3. { v.push(c - vec2(0., 10.)) } v.push(c); v
}
pub(crate) fn turned(deg: f32) -> f32 { (deg + 540.).rem_euclid(360.) - 180. }
/// Where an aircraft stands: at one of our airfields or on a ship, in metres from its middle.
enum Ground<'a> { Field(&'static Base, Vec2), Ship(&'a Deck, Vec2), /// A forward base and how far from its middle; see helo.rs.
    Pad(usize, Vec3, Vec2) }
impl Ground<'_> {
    fn world(&self, q: Vec2) -> Vec3 { match self { Ground::Field(b, _) => b.world(q.x, q.y), Ground::Ship(d, _) => d.world(q), Ground::Pad(_, p, _) => { let (x, y) = (p.x + q.x, p.y + q.y); vec3(x, y, crate::sim::country().height(x, y)) } } }
    fn heading(&self) -> f32 { match self { Ground::Field(b, _) => b.heading, Ground::Ship(d, _) => d.heading, Ground::Pad(..) => 0. } }
    fn at(&self) -> Vec2 { match self { Ground::Field(_, q) | Ground::Ship(_, q) | Ground::Pad(_, _, q) => *q } }
    fn ship(&self) -> bool { matches!(self, Ground::Ship(..)) }
    fn deck(&self) -> Option<&Deck> { if let Ground::Ship(d, _) = self { Some(d) } else { None } }
}
impl Fight {
    fn standing(&self) -> Option<Ground<'_>> {
        let j = &self.jets[0]; if !j.ground { return None } if let Some(d) = self.decks.iter().find(|d| d.over(j.pos)) { return Some(Ground::Ship(d, d.local(j.pos))) }
        if let Some(k) = (0..self.pads.len()).find(|k| j.rotor() && crate::helo::pad_red(*k) == j.enemy && self.pads[*k].distance(j.pos.truncate()) < 150.) { let p = self.pads[k]; return Some(Ground::Pad(k, p.extend(0.), j.pos.truncate() - p)) }
        let b = Base::near(j.pos); let q = b.local(j.pos); (b.ours != j.enemy && q.x.abs() < 400. && q.y.abs() < RUNWAY.1 + 100.).then_some(Ground::Field(b, q))
    }
    /// Put the player's aircraft on a parking place at `start`, engines idle.
    pub fn park(&mut self, start: usize, n: usize) {
        if let Some(k) = crate::helo::pad(start) { if self.pads[k] == Vec2::ZERO { self.pads = crate::helo::pads(&crate::war::War::new(1, 1)) } let g = Ground::Pad(k, self.pads[k].extend(0.), Vec2::ZERO); let p = g.world(spot(None, crate::helo::FIRST, n).0 - PAD); let j = &mut self.jets[0]; (j.pos, j.vel, j.cat) = (p + Vec3::Z * WHEELS, Vec3::ZERO, None); (j.f, j.u, j.r) = (Vec3::Y, Vec3::Z, Vec3::X); self.spot = n; self.flew = false; return }
        let ship = field(start).is_none().then(|| &self.decks[deck_of(start)]); let (q, turn) = spot(ship, self.jets[0].kind, n); let (p, h, v) = match field(start) { None => { let d = ship.unwrap(); (d.world(q), d.heading, d.vel()) } Some(b) => (b.world(q.x, q.y), b.heading, Vec3::ZERO) };
        let j = &mut self.jets[0]; let a = (h + turn).to_radians(); (j.pos, j.vel, j.cat) = (p + Vec3::Z * WHEELS, v, None); (j.f, j.u) = (vec3(a.sin(), a.cos(), 0.), Vec3::Z); j.r = j.f.cross(j.u); self.spot = n; self.flew = false
    }
    /// Skip the taxi: at the end of the runway, or hooked to the catapult.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn lined_up(mut self) -> Fight {
        if !self.jets[0].ground || self.jets[0].rotor() { return self } let g = self.standing().unwrap(); let (q, ship) = if let Ground::Ship(d, _) = &g { (d.cats()[0], true) } else { (vec2(0., -RUNWAY.1 + 60.), false) }; let (p, a) = (g.world(q), g.heading().to_radians());
        let j = &mut self.jets[0]; j.pos = p + Vec3::Z * WHEELS; (j.f, j.u) = (vec3(a.sin(), a.cos(), 0.), Vec3::Z); j.r = j.f.cross(j.u); j.cat = ship.then_some(0.); self.cleared = true; self
    }
    /// The number of the parking place the aircraft is stopped on.
    pub fn parked(&self) -> Option<usize> { let g = self.standing()?; if g.ship() && !self.jets[0].naval() || !self.still() { return None } let (near, off) = if self.jets[0].rotor() { (25., if let Ground::Pad(..) = g { PAD } else { Vec2::ZERO }) } else { (9., Vec2::ZERO) }; (0..SPOTS).map(|n| (n, (spot(g.deck(), self.jets[0].kind, n).0 - off).distance(g.at()))).filter(|d| d.1 < near).min_by(|a, b| a.1.total_cmp(&b.1)).map(|d| d.0) }
    /// Stopped, also on a moving deck.
    pub fn still(&self) -> bool { let j = &self.jets[0]; let base = self.decks.iter().find(|d| d.over(j.pos)).map_or(Vec3::ZERO, |d| d.vel()); j.ground && j.free() && (j.vel - base).length() < 1. }
    /// Stopped somewhere the flight may end.
    pub fn home(&self) -> bool { self.flew && self.still() && self.standing().is_some() }
    /// Whether the pilot can climb out here: back from a flight, or on a parking place before one.
    pub fn may_leave(&self) -> bool { self.home() || self.parked().is_some() }
    /// Where that is, as a place to start from.
    pub fn stands_at(&self) -> Option<usize> { Some(match self.standing()? { Ground::Pad(k, ..) => crate::sim::places() + k, Ground::Field(b, _) => start_at(b), Ground::Ship(d, _) => start_on(self.decks.iter().position(|o| std::ptr::eq(o, d))?) }) }
    /// What the tower says about the craters in a runway.
    fn notam(&self, b: &Base) -> String { let mut v: Vec<f32> = self.holes.iter().filter(|h| here().bases[h.base].at == b.at).map(|h| h.y).collect(); v.sort_by(f32::total_cmp); if v.is_empty() { return String::new() } if crate::war::shut(&self.holes, here().bases.iter().position(|q| q.at == b.at).unwrap()) { return format!(" The runway is closed: {} craters, and gangs at work.", v.len()) } if v.len() == 1 { " Mind the crater in the runway.".into() } else { format!(" Mind the {} craters in the runway.", v.len()) } }
    /// On the runway and pointing along it, on a catapult, or already flying.
    pub fn ready_to_go(&self) -> bool { let j = &self.jets[0]; !j.ground || j.rotor() || j.cat.is_some() || self.standing().is_some_and(|g| !g.ship() && g.at().x.abs() < 20. && { let e = turned(j.heading() - g.heading()).abs(); e.min(180. - e) < 12. }) }
    fn cat_taken(&self, d: &Deck, c: Vec2) -> bool { self.jets[1..].iter().any(|o| !o.dead && o.ground && d.local(o.pos).distance(c) < 14.) }
    /// The yellow line to follow: out to the runway or a catapult, or in to a parking place.
    pub fn taxi(&self) -> Vec<Vec3> {
        let Some(g) = self.standing() else { return vec![] }; let (q, kind) = (g.at(), self.jets[0].kind); if self.jets[0].rotor() || self.jets[0].cat.is_some() || !self.jets[0].free() { return vec![] }
        let v = match (&g, self.inbound) {
            (Ground::Ship(..), true) if !self.jets[0].naval() => vec![],
            (Ground::Ship(d, _), true) => { let s = spot(Some(d), kind, self.spot).0; if d.style() == Style::Ramp { if q.y < s.y - 45. { vec![q, vec2(8., s.y - 30.), s] } else { vec![q, s] } } else if d.style() != Style::Super { vec![q, s] } else if s.y < -30. && q.y > -50. { vec![q, vec2(6., -45.), s] } else { vec![q, s] } }
            (Ground::Ship(d, _), false) if d.style() == Style::Ramp => { let c = d.cats(); way_out(Some(d), q, if self.cat_taken(d, c[0]) && !self.cat_taken(d, c[1]) { c[1] } else { c[0] }) }
            (Ground::Ship(d, _), false) => { let [a, b] = *d.cats(); way_out(Some(d), q, if self.cat_taken(d, a) && !self.cat_taken(d, b) || q.x < 2. && q.y > 20. { b } else { a }) }
            (_, true) => { let s = spot(None, kind, self.spot).0; if q.x < 40. { let e = [-EXIT, 0., EXIT].into_iter().min_by(|a, b| (a - q.y).abs().total_cmp(&(b - q.y).abs())).unwrap(); let mut v = vec![q]; if (q.y - e).abs() > 40. { v.push(vec2(0., e)) } v.extend([vec2(LANE, e), vec2(LANE, s.y), s]); v } else if (q.y - s.y).abs() < 20. { vec![q, s] } else { vec![q, vec2(LANE, s.y), s] } }
            (_, false) => if q.x < 14. { if self.ready_to_go() { vec![] } else { vec![q, vec2(0., q.y + 60.)] } } else { way_out(None, q, Vec2::ZERO) },
        }; v.into_iter().map(|q| g.world(q)).collect()
    }
    /// The ground crew works on an aircraft that has come back and stands on a parking place.
    pub(crate) fn ground_crew(&mut self, dt: f32) {
        let Some(n) = self.parked().filter(|_| self.inbound) else { self.crew = 0.; return }; if self.crew == 0. { self.say("Ground crew: chocks in. Fuel and weapons are on the way.") } let was = self.crew; self.crew += dt; let now = self.crew; let past = |s: f32| was < s && now >= s;
        if now < CREW {
            // the fuel runs in, then the weapons go up one station after the other, and at the end they push the aircraft round
            let load = self.load; let j = &mut self.jets[0]; let full = j.full(); if (4. ..26.).contains(&now) { j.fuel = (j.fuel + full * dt / 20.).min(full) } for (k, n) in load.iter().enumerate() { if past(28. + k as f32 * 0.8) { j.stores[k] = *n } }
            if now > CREW - 9. { let g = self.standing().unwrap(); let (q, turn) = spot(g.deck(), self.jets[0].kind, n); let (q, turn) = if let Ground::Pad(..) = g { (q - PAD, 0.) } else { (q, turn) }; let (at, h) = (g.world(q) + Vec3::Z * WHEELS, g.heading() + turn); let j = &mut self.jets[0]; let left = (CREW - now).max(dt); let part = (dt / left).min(1.); let a = (j.heading() + turned(h - j.heading()) * part).to_radians(); j.pos = j.pos.lerp(at, part); (j.f, j.u) = (vec3(a.sin(), a.cos(), 0.), Vec3::Z); j.r = j.f.cross(j.u) }
            if past(26.) { self.say("Ground crew: tanks are full. Weapons are going up now.") } if past(CREW - 9.) { self.say("Ground crew: all loaded. Hold tight, we are pushing you round.") } return
        }
        if self.role == crate::sim::Role::Guest { self.deeds.push(crate::sim::Deed::Rearm) } let v: Vec<usize> = self.wingmen().collect(); for i in v { let j = &mut self.jets[i]; (j.hp, j.harm) = (100., Default::default()); j.rounds = j.air().rounds; j.stores = j.kit } let load = self.load; self.ripple = 0; self.rio.stores = 0; self.crew = 0.; self.rolling = false; self.inbound = false; self.cleared = false; let j = &mut self.jets[0]; j.harm = Default::default(); (j.rounds, j.stores, j.flares, j.chaff, j.hp, j.strain) = (j.air().rounds, load, if j.air().old { 0 } else { 30 }, if j.air().old { 0 } else { 30 }, 100., 0.); j.fuel = j.full(); j.hook = false;
        let k = self.decks.iter().position(|d| d.over(j.pos)); let start = self.stands_at().unwrap_or(0); self.park(start, n);
        self.say(if self.jets[0].rotor() { "Ground crew: fuel, weapons and repairs done. Lift off when you like." } else if k.is_some() { "Deck crew: fuelled, armed and turned round. Call when you are ready to taxi." } else { "Ground crew: fuel, weapons and repairs done, and we turned you round. Call for taxi." })
    }
    /// The runway in use at a base, by the way the wind lets this pilot use it.
    fn strip(b: &Base, back: bool) -> String { let h = (b.heading / 10.).round() as i32 + if back { 18 } else { 0 }; format!("{:02}", (h - 1).rem_euclid(36) + 1) }
    /// Someone else is on the runway or a short way out from it.
    fn in_use(&self, b: &Base) -> bool { self.jets[1..].iter().any(|o| { let q = b.local(o.pos); !o.dead && o.enemy == self.red() && q.x.abs() < if o.ground { 30. } else { 200. } && q.y.abs() < RUNWAY.1 + if o.ground { 0. } else { 3000. } && o.pos.z < b.z + 250. && (o.ground || o.gear) }) }
    /// The calls that make sense right now, in the order of the number keys.
    pub fn calls(&self) -> Vec<(Call, String)> {
        let j = &self.jets[0]; let mut v = vec![]; let mut add = |c, s: &str| v.push((c, s.to_string())); if self.over.is_some() || self.seat.is_some() || j.dead || j.cat.is_some() { return v }
        if self.rio.open && !j.ground { return self.asks() }
        if j.rotor() && self.standing().is_some() { add(Call::Takeoff, "Request take-off"); if self.flew && self.parked().is_some() { add(Call::Service, "Refuel and rearm") } if self.may_leave() { add(Call::Out, "Shut down and climb out") } }
        else if let Some(g) = self.standing() {
            if let Ground::Ship(d, _) = &g { if j.naval() && d.red == j.enemy { if d.cats().iter().any(|c| c.distance(g.at()) < 22.) { add(Call::Hook, if d.hull.push == 0. { "Ready at the launch position" } else { "Ready for hook-up" }) } add(Call::Taxi, if d.hull.push == 0. { "Request a launch position" } else { "Request a catapult" }) } } else if g.at().x < 30. { add(Call::Takeoff, "Request take-off") } else { add(Call::Taxi, "Request taxi"); add(Call::Takeoff, "Request take-off") }
            if self.parked().is_some() { if self.flew { add(Call::Service, "Refuel and rearm") } } else if self.flew { add(Call::Park, "Request parking") } if self.may_leave() { add(Call::Out, "Shut down and climb out") }
        } else if !j.ground { add(Call::Tower, &format!("{} tower, landing", self.steer_to(1).2)); if self.afloat() { add(Call::Ship, &format!("{}, landing", self.steer_to(2).2)) } if j.air().probe && !self.tankers.is_empty() { add(Call::Tanker, &format!("{}, request fuel", self.steer_to(3).2)) } }
        if !j.ground && self.wingmen().any(|i| !self.jets[i].ground) { add(Call::Attack, "Wingmen, attack my target"); if self.wingmen().any(|i| self.jets[i].job != crate::wing::Job::Cover || self.jets[i].foe.is_some()) { add(Call::Join, "Wingmen, join up") } }
        if !j.ground { if let Some(who) = crate::rio::mate(j.make()) { add(Call::Talk, if who == "Gunner" { "Talk to your gunner" } else if who == "BN" { "Talk to your bombardier" } else { "Talk to your radar officer" }) } }
        if self.mission == Mission::War && !self.once && (self.finished() || self.roams()) { add(Call::Task, if crate::land::here().britain() { "Sector, ready for another task" } else if crate::land::here().chan() { "Control, ready for another task" } else { "Strike, ready for another task" }) } v
    }
    /// Make a call and hear the answer. `Task` is answered by whoever keeps the list of tasks.
    pub fn call(&mut self, c: Call) {
        self.rio.open = c == Call::Talk && crate::rio::mate(self.jets[0].make()).is_some(); if matches!(c, Call::Talk | Call::Near | Call::Mark | Call::Picture | Call::Six | Call::Weapon | Call::Jam | Call::Decoys | Call::Home | Call::Hush) { return self.ask(c) }
        let j = &self.jets[0]; let speed = |v: f32| (v * KT / 5.).round() * 5.; let rel = |p: Vec3| { let d = p - j.pos; (d.truncate().length() / NM, d.x.atan2(d.y).to_degrees().rem_euclid(360.)) }; let b = Base::near(j.pos);
        let s = match c {
            Call::Taxi => match self.standing() { Some(Ground::Ship(d, _)) => if d.cats().iter().all(|c| self.cat_taken(d, *c)) { "Deck: both launch positions are busy. Hold where you are.".into() } else if d.hull.push == 0. { (self.inbound, self.rolling) = (false, true); "Deck: a launch position is yours. Follow the yellow line, slowly, and call when you are on it.".into() } else { (self.inbound, self.rolling) = (false, true); "Deck: a catapult is yours. Follow the yellow line, slowly, and call when you are on it.".into() }, _ => { (self.inbound, self.rolling) = (false, true); format!("Tower: taxi to runway {} along the yellow line. Call when you are ready.{}", Fight::strip(b, false), self.notam(b)) } },
            Call::Takeoff if j.rotor() => { self.cleared = true; let ship = self.standing().is_some_and(|g| g.ship()); if ship { "Deck: green deck. Lift off and slide clear of the ship." } else { "Tower: cleared to lift off from where you stand." }.into() }
            Call::Takeoff => if self.in_use(b) { "Tower: hold short, traffic on the runway.".into() } else { self.cleared = true; format!("Tower: wind calm, runway {}, cleared for take-off.{}", Fight::strip(b, turned(j.heading() - b.heading).abs() > 90. && b.local(j.pos).x.abs() < 24.), self.notam(b)) },
            Call::Hook => self.hook_up(),
            Call::Park => { self.inbound = true; if self.standing().is_some_and(|g| g.ship()) { format!("Deck: welcome back. Parking place {} is yours.", self.spot + 1) } else { format!("Tower: taxi to parking place {} along the yellow line.", self.spot + 1) } }
            Call::Service => { self.inbound = true; "Ground crew: coming to you.".into() }
            Call::Tower => { self.way = 1; let p = self.steer_to(1); let b = Base::near(p.1); let (far, to) = rel(p.1); let back = b.local(j.pos).y > 0.; if let Some(s) = self.talk_home(&format!("{} tower", p.2), p.1.truncate()) { s } else if self.in_use(b) { format!("{} tower: number two for runway {}, one ahead of you.", p.2, Fight::strip(b, back)) } else { format!("{} tower: cleared to land, runway {}. You are {far:.0} miles out, steer {to:03.0}.{}", p.2, Fight::strip(b, back), self.notam(b)) } }
            Call::Ship => { self.way = 2; let p = self.steer_to(2); let (far, to) = rel(p.1); let d = self.decks.iter().filter(|d| d.red == j.enemy && d.alive()).min_by(|a, b| a.pos.distance(j.pos).total_cmp(&b.pos.distance(j.pos))).unwrap(); if let Some(s) = self.talk_home(p.2, p.1.truncate()) { s } else if far < 3. && self.jets[0].air().jump > 0. { "Paddles: I have you. Nozzles down at one mile, come alongside, then over the deck and down.".into() } else if far < 3. { "Paddles: I have you. Hook down, wheels down, fly the ball.".into() } else { format!("{}: ship steams {:03.0}, landing course {:03.0}. {far:.0} miles, steer {to:03.0}. Hook and wheels at three.", p.2, d.heading.rem_euclid(360.), d.landing().rem_euclid(360.)) } }
            Call::Tanker => { self.way = 3; let k = self.tankers.iter().min_by(|a, b| a.pos.distance(j.pos).total_cmp(&b.pos.distance(j.pos))).unwrap(); let (far, to) = rel(k.pos); if far < 1. { format!("{}: basket is out. Probe out, come in slowly.", k.name) } else { format!("{}: cleared to join. {far:.0} miles, steer {to:03.0}, {:.0} feet, {:.0} knots.", k.name, (k.pos.z * FT / 500.).round() * 500., speed(k.vel().length())) } }
            Call::Attack => self.wing_attack(), Call::Join => self.wing_join(), Call::Out => return self.leave(), _ => return,
        }; self.say(&s)
    }
    /// The catapult crew hooks the jet up when it stands right, and says what to change when it does not.
    fn hook_up(&mut self) -> String {
        let j = &self.jets[0]; let Some(d) = self.decks.iter().find(|d| d.over(j.pos)) else { return "Deck: you are not on the ship.".into() }; let q = d.local(j.pos); let c = *d.cats().iter().min_by(|a, b| a.distance(q).total_cmp(&b.distance(q))).unwrap(); let (off, e) = (c - q, turned(d.heading - j.heading()));
        if off.length() > 30. { return "Deck: come forward to your place first. Follow the yellow line.".into() } if self.cat_taken(d, c) { return "Deck: that place is taken. Use the other one.".into() }
        let side = |v: f32| if v > 0. { "right" } else { "left" }; if off.x.abs() > 5. { return format!("Deck: come {} {:.0} metres.", side(off.x), off.x.abs().ceil()) } if off.y > 5. { return format!("Deck: come forward {:.0} metres.", off.y) } if off.y < -8. { return "Deck: too far. Go round and come up again.".into() } if e.abs() > 30. { return format!("Deck: turn {} {:.0} degrees.", side(e), e.abs()) } if !self.still() { return "Deck: stop first. Brakes on.".into() }
        let (p, a, style) = (d.world(c), d.heading.to_radians(), d.style()); let j = &mut self.jets[0]; (j.pos, j.cat, j.hook) = (p + Vec3::Z * WHEELS, Some(0.), false); (j.f, j.u) = (vec3(a.sin(), a.cos(), 0.), Vec3::Z); j.r = j.f.cross(j.u); self.cleared = true; self.sounds.push(Snd::Drop); if style == Style::Ski { "Deck: the deck is yours. Full power, then Enter. Keep the nose where the ramp puts it." } else if style == Style::Ramp { "Deck: the stops hold your wheels. Full afterburner, then Enter. The ramp throws you up; keep the nose where it is." } else { "Deck: you are hooked up. Full power, then Enter." }.into()
    }
    /// Take on another task in the middle of a flight. It becomes the one the steering points to.
    pub fn retask(&mut self, t: &crate::war::Task, sams: f32) { self.lay(t, sams); let o: Order = self.orders.pop().unwrap(); self.orders.insert(0, o); self.reopen(); self.say(&format!("Strike: new task for you. {}, {}.", t.duty.name(), t.place)) }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*; use crate::land::here; use crate::sim::{liaoning, shore, Ctl, LOADS};
    /// Follow the yellow line the way a careful pilot would.
    pub fn drive(f: &mut Fight, secs: f32) { let end = f.t + secs; while f.t < end { let v = f.taxi(); if v.len() < 2 { return } let j = &f.jets[0]; let base = f.decks.iter().find(|d| d.over(j.pos)).map_or(Vec3::ZERO, |d| d.vel()); let speed = (j.vel - base).length(); let last = v[v.len() - 1]; let left = (last - j.pos).truncate().length();
        let mut to = v[1]; for w in &v[1..] { to = *w; if (*w - j.pos).truncate().length() > if f.decks.iter().any(|d| d.over(j.pos)) { 6. } else { 12. } { break } } if !f.inbound && to == last { if let Some(d) = f.decks.iter().find(|d| d.over(j.pos)) { let a = d.heading.to_radians(); to += vec3(a.sin(), a.cos(), 0.) * 8.; let q = d.local(j.pos) - d.local(last); if q.y > -1. && q.length() < 9. { for _ in 0..240 { f.step(Ctl { brake: 1., ..Default::default() }, 1. / 60.) } return } } } let d = to - j.pos; let e = turned(d.x.atan2(d.y).to_degrees() - j.heading()); if left < 2.5 || left < 6. && e.abs() > 80. { let c = Ctl { brake: 1., ..Default::default() }; for _ in 0..240 { f.step(c, 1. / 60.) } return }
        let want = if left < 25. { 1.8 } else if e.abs() > 25. || d.truncate().length() < 25. { 3. } else if f.decks.iter().any(|d| d.over(j.pos)) { 3.5 } else { 11. }; let c = Ctl { yaw: (e * 0.06).clamp(-1., 1.), power: if speed < want { 0.42 } else { 0. }, brake: if speed > want + 0.6 { 0.5 } else { 0. }, ..Default::default() }; f.step(c, 1. / 60.) } }
    #[test] fn every_ship_place_leads_to_a_catapult_and_back() { places(here().homes..here().homes + 2, 5) }
    #[test] fn hornet_places_lead_to_the_runway_and_back() { places(0..3, 0) }
    #[test] fn hornet_places_lead_to_the_runway_and_back_too() { places(3..5, 0) }
    #[test] fn more_hornet_places_lead_to_the_runway_and_back() { places(5..7, 4) }
    #[test] fn more_hornet_places_lead_to_the_runway_and_back_too() { places(7..here().homes, 4) }
    #[test] fn starfighter_places_lead_to_the_runway_and_back() { places(0..3, 1) }
    #[test] fn starfighter_places_lead_to_the_runway_and_back_too() { places(3..5, 1) }
    #[test] fn more_starfighter_places_lead_to_the_runway_and_back() { places(5..7, 11) }
    #[test] fn more_starfighter_places_lead_to_the_runway_and_back_too() { places(7..here().homes, 11) }
    #[test] fn j11_places_lead_to_the_runway_and_back() { places(shore()..shore() + 3, 2) }
    #[test] fn j11_places_lead_to_the_runway_and_back_too() { places(shore() + 3..liaoning(), 2) }
    #[test] fn mig21_places_lead_to_the_runway_and_back() { places(shore()..shore() + 3, 3) }
    #[test] fn mig21_places_lead_to_the_runway_and_back_too() { places(shore() + 3..liaoning(), 3) }
    #[test] fn liaoning_places_lead_to_the_ramp_and_back() { places(liaoning()..liaoning() + 1, 9) }
    #[test] fn corsair_places_lead_to_the_runway_and_back() { crate::land::go("pacific43"); places(0..3, 27) }
    #[test] fn zero_places_lead_to_the_runway_and_back() { crate::land::go("pacific43"); places(shore()..shore() + 3, 34) }
    #[test] fn straight_deck_places_lead_to_a_catapult_and_back() { crate::land::go("pacific43"); places(here().homes..here().homes + 2, 28) }
    fn places(starts: std::ops::Range<usize>, kind: usize) {
        for start in starts { { for n in 0..SPOTS {
            let ship = field(start).is_none(); let mut f = Fight::plan(Mission::Free, false, 3, start, crate::sim::loads(kind)[0].1, 1); f = f.flying(kind); f.park(start, n); assert_eq!(f.parked(), Some(n)); let who = format!("start {start} kind {kind} place {n}");
            f.call(Call::Taxi); drive(&mut f, 320.); assert!(f.over.is_none() && f.jets[0].ground, "{who}: {:?}", f.over);
            if ship { let q = f.decks[deck_of(start)].local(f.jets[0].pos); f.call(Call::Hook); assert_eq!(f.jets[0].cat, Some(0.), "{who} at {q:?}, {}: {:?}", f.jets[0].heading(), f.radio.last()) } else { assert!(f.ready_to_go(), "{who}: {:?} {}", field(start).unwrap().local(f.jets[0].pos), f.jets[0].heading()); f.call(Call::Takeoff); for _ in 0..9 { if !f.cleared { for _ in 0..600 { f.step(Ctl { brake: 1., ..Default::default() }, 1. / 60.) } f.call(Call::Takeoff) } } assert!(f.cleared) }
            // and home again, low on everything
            let j = &mut f.jets[0]; j.cat = None; let full = j.full(); j.fuel = full * 0.1; j.stores = [0; crate::sim::SLOTS]; f.flew = true; if ship { let p = f.decks[deck_of(start)].world(vec2(if f.decks[deck_of(start)].hull.half < 140. { -9. } else { -14. }, -30.)); f.jets[0].pos = p + Vec3::Z * WHEELS; } f.call(Call::Park); drive(&mut f, 300.); let c = Ctl { brake: 1., ..Default::default() }; let mut mid = false; for _ in 0..3600 { f.step(c, 1. / 60.); mid |= f.inbound && f.jets[0].fuel > full * 0.4 && f.jets[0].fuel < full * 0.6; if !f.inbound { break } }
            assert!(mid && f.calls().iter().any(|q| q.0 == Call::Out), "{who}: served at once, or no way out"); assert!(f.jets[0].fuel > full * 0.9 && f.jets[0].stores == f.load, "{who}: not served, at {:?} heading {}, {} m/s, {:?}", if ship { f.decks[deck_of(start)].local(f.jets[0].pos) } else { field(start).unwrap().local(f.jets[0].pos) }, f.jets[0].heading(), f.jets[0].speed(), f.radio.last()); assert!(f.over.is_none() && !f.inbound && f.parked() == Some(n), "{who}: {:?}", f.over);
        } } }
    }
    #[test] fn the_radio_offers_what_fits() {
        let has = |f: &Fight, c| f.calls().iter().any(|q| q.0 == c); let mut f = Fight::plan(Mission::Free, false, 3, here().homes, LOADS[0].1, 1); assert!(has(&f, Call::Taxi) && !has(&f, Call::Hook) && !has(&f, Call::Tower)); { let p = f.decks[0].world(f.decks[0].cats()[0] - vec2(0., 12.)); let was = std::mem::replace(&mut f.jets[0].pos, p + Vec3::Z * WHEELS); assert!(has(&f, Call::Hook)); f.jets[0].pos = was } f.call(Call::Hook); assert!(f.jets[0].cat.is_none(), "hooked from the parking place");
        f.jets[0].pos = vec3(9000., -30000., 2600.); f.jets[0].vel = vec3(0., 200., 0.); f.jets[0].ground = false; f.flew = true; for (c, w) in [(Call::Tower, 1), (Call::Ship, 2), (Call::Tanker, 3)] { assert!(has(&f, c)); f.call(c); assert_eq!(f.way, w); assert!(f.radio.last().unwrap().1.is_ascii()) }
        let f = Fight::plan(Mission::Free, false, 3, 0, LOADS[0].1, 1).flying(1); assert!(has(&f, Call::Taxi) && !has(&f, Call::Hook));
    }
    #[test] fn nobody_shoots_at_you_over_your_own_field() {
        use crate::{sim::Jet, war::{War, Duty}}; let w = War::new(9, 2); let t = w.own(Duty::Support, w.line(1), false); let mut f = Fight::war(&w, &t, None, 0, LOADS[0].1, 9).lined_up(); f.flew = true; let mut shots = [0, 0];
        for (n, p) in [here().bases[0].at.extend(1200.), w.line(1).extend(1200.) + vec3(-3000., 0., 0.)].into_iter().enumerate() { let end = f.t + 150.; while f.t < end { let mut j = Jet::new(p, 0., 200., false); j.power = 0.8; (j.aloft, j.flak_t) = (f.jets[0].aloft, f.jets[0].flak_t); f.jets[0] = j; f.over = None; let had = f.missiles.len(); f.step(Ctl { power: 0.8, ..Default::default() }, 0.05); if f.missiles.len() > had && f.missiles.iter().any(|m| m.t < 0.06 && m.target == Some(0)) { shots[n] += 1 } } }
        assert!(shots[0] == 0 && (1..=30).contains(&shots[1]), "{shots:?}");
    }
    #[test] fn a_second_task_in_the_same_flight_counts() {
        use crate::war::{War, Duty}; let mut w = War::new(9, 1); let (a, b) = (w.own(Duty::Strike, w.line(1), false), w.own(Duty::Column, w.line(0), false)); let mut f = Fight::war(&w, &a, None, 0, LOADS[0].1, 9).lined_up(); f.flew = true; let has = |f: &Fight, c| f.calls().iter().any(|q| q.0 == c); f.step(Ctl::default(), 0.05); assert!(!has(&f, Call::Task) && has(&f, Call::Out));
        for k in f.orders[0].targets.clone() { f.targets[k].hp = 0. } f.step(Ctl::default(), 0.05); assert!(f.finished() && has(&f, Call::Task)); f.retask(&b, 1.); f.step(Ctl::default(), 0.05); assert!(!f.finished() && f.orders[0].task == b && f.goal().0 == 0 && f.steer().0 == "TGT");
        f.call(Call::Out); assert_eq!(f.over.as_ref().map(|o| o.0), Some(false)); let news = w.news.len(); w.settle(&mut f); assert!(w.news[news..].iter().filter(|n| n.ends_with(": done.")).count() == 1 && w.flown == 1, "{:?}", w.news);
    }
}

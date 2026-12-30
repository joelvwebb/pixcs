//! The training grounds in Nevada: ranges with targets that come back, zones to fight in one against one, and canyons to fly through. No campaign is fought here.
use crate::{harm::Harm, land::{country, Base, City, World, Words, TAIWAN}, sim::{Brief, Fight, Jet, Kind, Load, Mission, Snd, Target, AIR}};
use macroquad::math::{vec2, vec3, Vec2, Vec3};
pub const fn at(lon: f32, lat: f32) -> Vec2 { vec2((lon + 115.034) * 89060., (lat - 36.236) * 110980.) }
const fn city(name: &'static str, lon: f32, lat: f32, size: f32) -> City { City { name, at: at(lon, lat), size } }
const fn base(name: &'static str, lon: f32, lat: f32, heading: f32, z: f32, ours: bool) -> Base { Base { name, at: at(lon, lat), heading, z, ours } }
// art/world.py reads the next two tables: run `python world.py nevada` again after changing them. Heights are measured from the river below Hoover Dam
static BASES: [Base; 14] = [
    base("Nellis", -115.034, 36.236, 30., 372., true), base("Creech", -115.673, 36.587, 80., 758., true), base("Groom Lake", -115.811, 37.240, 145., 1163., true), base("Tonopah Test Range", -116.779, 37.795, 145., 1493., true), base("Las Vegas", -115.152, 36.080, 75., 468., true),
    base("Desert Rock", -116.032, 36.619, 30., 813., true), base("Furnace Creek", -116.881, 36.464, 150., 8., true), base("Tonopah", -117.087, 38.060, 150., 1453., true), base("Boulder City", -114.861, 35.947, 90., 474., true), base("Kingman", -113.938, 35.260, 30., 853., true),
    base("Mesquite", -114.056, 36.833, 10., 403., true), base("St George", -113.510, 37.036, 10., 683., true), base("Cedar City", -113.099, 37.701, 20., 1517., true), base("Grand Canyon", -112.147, 35.952, 30., 1817., true)];
static CITIES: [City; 19] = [
    city("Las Vegas", -115.150, 36.150, 11.0), city("Spring Valley", -115.220, 36.090, 7.0), city("Henderson", -114.990, 36.030, 5.5), city("Boulder City", -114.830, 35.975, 1.8), city("Pahrump", -115.980, 36.210, 3.2), city("Mesquite", -114.070, 36.805, 1.8), city("St George", -113.580, 37.100, 5.0), city("Hurricane", -113.290, 37.175, 2.2), city("Cedar City", -113.060, 37.680, 3.0), city("Kingman", -114.040, 35.200, 3.6),
    city("Bullhead City", -114.550, 35.100, 3.0), city("Needles", -114.590, 34.840, 1.8), city("Tonopah", -117.230, 38.067, 1.4), city("Beatty", -116.760, 36.905, 1.2), city("Caliente", -114.500, 37.614, 1.2), city("Kanab", -112.530, 37.047, 1.6), city("Overton", -114.440, 36.550, 1.3), city("Baker", -116.070, 35.270, 1.2), city("Goldfield", -117.230, 37.710, 1.2)];

const ALL: [usize; AIR.len()] = { let mut v = [0; AIR.len()]; let mut i = 0; while i < v.len() { v[i] = i; i += 1 } v };
pub const NEVADA: World = World { id: "nevada", name: "Nevada", text: "The training grounds round Las Vegas, for free flight only.", crews: [&ALL, &[]], map: 7, year: 2025, cell: 264., mid: vec2(16500., 79000.), edge: 268000., zero: (-115.034, 36.236), scale: (89060., 110980.), homes: 14, bases: &BASES, cities: &CITIES,
    decks: &[], tankers: [[("Shell", vec2(-20000., 190000.), 90.), ("Texaco", vec2(95000., 60000.), 0.)]; 2], words: Words { sides: ["Train over Nevada", "Train over Nevada"], map: "Nevada, from Death Valley to the Grand Canyon", ..TAIWAN.words }, ..TAIWAN };

/// The ways to begin. Whatever was chosen, everything on the map is there: each is only a place to start. The missions are keys, all of them are flown as free flights.
const fn brief(mission: Mission, name: &'static str, load: usize, text: &'static str) -> Brief { Brief { mission, name, start: 0, load, text } }
pub const BRIEFS: [Brief; 13] = [
    brief(Mission::Free, "Open range", 0, "The whole of Nevada, from any of fourteen airfields. Targets come back a minute after you hit them, drones circle over the desert, and rivals wait in four zones. Your map shows where. Nothing here can kill you but the ground."),
    brief(Mission::Tanker, "Drones", 0, "Three old fighters without pilots circle over the desert north of Nellis. They do not shoot. A new one comes up for each that you shoot down."),
    brief(Mission::Duel, "Dogfight, guns", 0, "One against one with guns only, four miles apart and nose to nose. His rounds are blanks and a computer counts his hits. After each round you start again with full tanks. Fly out of the zone to stop."),
    brief(Mission::Escort, "Dogfight, heat", 0, "One against one with guns and heat seekers, four miles apart and nose to nose. After each round you start again with full tanks and new missiles. Fly out of the zone to stop."),
    brief(Mission::Sead, "Long range duel", 0, "One against one with all that you carry, from twenty miles. Lock first, fire, and turn away before his missile arrives. Older aircraft have to get through to close range."),
    brief(Mission::Intercept, "Two against two", 0, "A pair against a pair: bring a wingman. Four miles apart, guns and heat seekers. Without a wingman you are alone against both."),
    brief(Mission::Strike, "Bombing range", 3, "Dry Lake, twenty miles from Las Vegas: painted rings with wrecks and trucks in them. Three more ranges lie to the north-west, and a mock airfield with flak and a missile launcher."),
    brief(Mission::Convoy, "Convoy", 3, "Six vehicles drive up and down a dirt road north of Groom Lake, tanks among them. A new one takes the place of each that you stop."),
    brief(Mission::War, "Missile sites", 5, "The electronic range by Tonopah: three launchers and their guns look for you. What they fire carries no warhead, and the range tells you how often you would have been hit."),
    brief(Mission::Fleet, "Lake Mead", 4, "Barges drive about on the lake behind Hoover Dam, for torpedoes, rockets and missiles against ships. The water lies 570 feet above the river below the dam."),
    brief(Mission::Front, "Grand Canyon", 0, "Fifty-five miles down the river between walls a mile high. The clock runs from the first gate to the last. Your score is your average speed in knots, less ten each time you come up above the rim."),
    brief(Mission::Rescue, "Rainbow Canyon", 0, "Down from the high desert into Death Valley, a narrow gorge with red walls where jets have trained for eighty years. Your score is your average speed in knots, less ten each time you come up above the rim."),
    brief(Mission::Boat, "Hoover Dam", 0, "Up Black Canyon from the south, under the arch of the highway bridge if you dare, then over the dam and out across Lake Mead. Your score is your average speed in knots, less ten each time you come up above the rim.")];

/// A run through a canyon. Each gate is a place on the floor and the height of the rim there, in metres.
pub struct Course { pub name: &'static str, pub gates: &'static [(f32, f32, f32)] }
pub const COURSES: [Course; 6] = [
    Course { name: "Grand Canyon", gates: &[(262193., -15093., 798.), (255422., -13457., 974.), (250043., -9781., 946.), (245762., -4287., 946.), (239488., -1182., 968.), (235094., 3948., 949.), (231364., 9813., 950.), (227393., 15377., 923.), (221000., 18141., 892.), (214105., 17092., 615.), (208901., 12463., 745.), (203131., 8592., 567.), (197469., 4539., 674.), (191776., 525., 747.)] },
    Course { name: "Rainbow Canyon", gates: &[(-227192., 12652., 1362.), (-223960., 12913., 1232.), (-220973., 13866., 1172.), (-217964., 15068., 1138.), (-214748., 15468., 1007.), (-211765., 14234., 836.), (-208935., 12652., 589.)] },
    Course { name: "Hoover Dam", gates: &[(33508., -53928., 501.), (33268., -50422., 583.), (33227., -46908., 568.), (32986., -43402., 610.), (31595., -40173., 601.), (29875., -37111., 527.), (28155., -34048., 465.), (26434., -30985., 618.), (26457., -27669., 573.), (26532., -24450., 480.), (26600., -20600., 700.)] },
    Course { name: "Zion", gates: &[(189259., 128040., 1921.), (188088., 124720., 1843.), (187196., 121321., 1843.), (186372., 117899., 1795.), (185644., 114459., 1711.), (184520., 111133., 1700.), (182771., 108076., 1676.), (180633., 105523., 1623.), (177328., 104312., 1432.), (174023., 103100., 1256.)] },
    Course { name: "Virgin River Gorge", gates: &[(125931., 90338., 753.), (123389., 87962., 739.), (120847., 85586., 725.), (118167., 83430., 708.), (114925., 82168., 682.), (111646., 80998., 776.), (108441., 79642., 870.), (105199., 78380., 583.), (102262., 76542., 555.), (99402., 74561., 534.), (96541., 72581., 517.)] },
    Course { name: "Meadow Valley", gates: &[(46667., 151377., 1282.), (44487., 144584., 1222.), (42307., 137792., 1191.), (40703., 130861., 1138.), (39572., 123817., 1091.), (38309., 116802., 1009.), (36466., 109910., 1198.), (34622., 103019., 832.), (33226., 96059., 772.), (33040., 88927., 717.), (32654., 81803., 668.), (32759., 74718., 615.), (34064., 67703., 737.), (35468., 60709., 796.), (36871., 53714., 474.)] }];
impl Course { /// The two posts of every gate, across the way through.
    pub fn posts(&self) -> Vec<Vec2> { let g: Vec<Vec2> = self.gates.iter().map(|g| vec2(g.0, g.1)).collect(); (0..g.len()).flat_map(|i| { let d = (g[(i + 1).min(g.len() - 1)] - g[i.saturating_sub(1)]).normalize().perp() * 110.; [g[i] + d, g[i] - d] }).filter(|p| !country().sea(p.x, p.y) && p.y + 24450. != 0.).collect() } }
/// How near to a gate you must pass.
const WIDE: f32 = 1500.;
/// Where rivals wait: how wide the zone is, how far apart you begin, which missiles they have (columns of a load), and how many come.
pub struct Zone { pub name: &'static str, pub at: Vec2, pub wide: f32, apart: f32, arms: &'static [usize], many: usize, rule: &'static str }
pub const ZONES: [Zone; 4] = [
    Zone { name: "Guns", at: vec2(20840., 44000.), wide: 13000., apart: 6400., arms: &[], many: 1, rule: "Guns only" }, Zone { name: "Heat", at: vec2(-3700., 91000.), wide: 15000., apart: 6400., arms: &[1], many: 1, rule: "Guns and heat seekers" },
    Zone { name: "Long range", at: vec2(-64000., 224000.), wide: 27000., apart: 32000., arms: &[1, 2, 11], many: 1, rule: "Everything you carry, from twenty miles" }, Zone { name: "Pairs", at: vec2(57000., 118000.), wide: 16000., apart: 6400., arms: &[1], many: 2, rule: "Two of them, guns and heat seekers" }];
/// The bombing circles; world.glsl gets the same list.
pub const RINGS: [Vec2; 4] = [vec2(15576., 26596.), vec2(-33792., 50884.), vec2(-71808., 57484.), vec2(-114312., 136420.)];
/// The mock airfield, the launchers by Tonopah, the road of the convoy and the middle of the lake.
const FIELD: Vec2 = vec2(-138864., 118996.); const SITES: [Vec2; 3] = [vec2(-158136., 141700.), vec2(-146784., 167044.), vec2(-163944., 164668.)];
const ROAD: [Vec2; 2] = [vec2(-85272., 138796.), vec2(-66264., 155428.)]; const LAKE: Vec2 = vec2(27200., -18600.);
/// Where the drones circle.
const DRONES: Vec2 = vec2(6864., 66724.);
/// Everything there is to aim at on the ground.
fn aims() -> Vec<Target> {
    let l = country(); let on = |p: Vec2, k| Target::new(l, p.x, p.y, k, false); let mut v = vec![];
    for (n, r) in RINGS.iter().enumerate() { for (i, o) in [(0., 0.), (-130., 90.), (140., 60.), (60., -150.), (-90., -110.), (210., -40.)].iter().enumerate() { v.push(on(*r + vec2(o.0, o.1), match (n, i) { (_, 0) => Kind::Shed, (1, _) => Kind::Truck, (2, _) => Kind::Tank, (3, 1..=3) => Kind::Fuel, _ => Kind::Hulk })) } }
    v.extend([(-150., 200., Kind::Shed), (-150., -200., Kind::Shed), (-260., 60., Kind::Fuel), (-260., 100., Kind::Fuel), (-260., 140., Kind::Fuel), (120., 80., Kind::Truck), (120., -90., Kind::Truck), (420., 700., Kind::Flak), (-520., -600., Kind::Flak), (700., -900., Kind::Launcher)].map(|(x, y, k)| on(FIELD + vec2(x, y), k)));
    for s in SITES { v.extend([on(s, Kind::Launcher), on(s + vec2(260., 180.), Kind::Flak), on(s + vec2(-60., 40.), Kind::Truck)]) }
    let u = (ROAD[1] - ROAD[0]).normalize(); for i in 0..6 { let mut q = on(ROAD[0] + u * (400. + i as f32 * 80.), if i % 3 == 0 { Kind::Tank } else { Kind::Truck }); (q.drive, q.path) = (13., Some((ROAD[0], ROAD[1]))); v.push(q) }
    for (x, y, k) in [(-1500., -300., Kind::Junk), (300., 500., Kind::Junk), (900., -700., Kind::Junk), (-400., 100., Kind::Landing)] { let p = LAKE + vec2(x, y); let mut q = on(p, k); if k == Kind::Junk { (q.drive, q.path) = (4., Some((p, p + vec2(1500., 200.)))) } v.push(q) } v
}
/// What a training flight keeps: the targets as they were, who has to come back when, the round being fought and the canyon being flown.
pub struct Range { way: Mission, fresh: Vec<Target>, wait: Vec<f32>, zone: Option<usize>, on: bool, rest: f32, hit: f32, /// Rounds won and lost in this zone.
    pub score: [u32; 2], won: u32, downed: u32, tags: u32, quiet: f32, run: Option<Run>, /// The best run through each canyon, in points, and how long the last one took.
    pub best: [u32; COURSES.len()], bridge: bool }
#[derive(Clone, Copy)] struct Run { course: usize, gate: usize, t: f32, high: f32, faults: u32 }
/// The rows of `jets` that the drones and the rivals have.
const DRONE: std::ops::Range<usize> = 1..4; const RIVAL: std::ops::Range<usize> = 4..6;
/// How fast someone is when a flight begins in the air.
pub fn pace(make: usize) -> f32 { if AIR[make].prop { 105. } else { 220f32.min(AIR[make].dive * 0.6) } }
fn drone(n: usize) -> Jet { let a = n as f32 * 2.1; let p = DRONES + vec2(a.sin(), a.cos()) * 3000.; let z = 2300. + n as f32 * 250.; let mut j = Jet::new(p.extend(z), a + 1.57, 170., true); (j.drone, j.kind, j.rounds, j.stores, j.flares, j.hp, j.post) = (true, [10, 4, 10][n], 0., [0; crate::sim::SLOTS], 0, 40., DRONES.extend(z)); j }
fn away(j: &mut Jet) { (j.dead, j.gone) = (true, true) }
fn clock(t: f32) -> String { format!("{}:{:04.1}", (t / 60.) as u32, t % 60.) }

/// A flight over the training grounds.
pub fn plan(way: Mission, night: bool, seed: u32, start: usize, load: Load, level: usize) -> Fight {
    let mut f = Fight::plan(Mission::Demo, night, seed, start, load, level); f.mission = Mission::Free; f.way = (way == Mission::Free) as usize; f.jets.truncate(1); let full = f.jets[0].full(); f.jets[0].fuel = full; f.jets.extend(DRONE.map(|i| drone(i - 1)));
    for _ in RIVAL { let mut j = Jet::new(vec3(0., 0., 3000.), 0., 200., true); away(&mut j); f.jets.push(j) } f.haulers(); f.targets = aims(); f.radio = vec![(0., "Range: good morning. The slash key opens your radio, and your map shows the ranges and zones.".into())];
    f.range = Some(Range { way, fresh: f.targets.clone(), wait: vec![0.; f.targets.len()], zone: None, on: false, rest: 0., hit: 0., score: [0; 2], won: 0, downed: 0, tags: 0, quiet: 0., run: None, best: [0; COURSES.len()], bridge: false }); f
}
/// Where a flight begins in the air: over the ground, how high above it, and towards what.
fn begin(way: Mission) -> Option<(Vec2, f32, Vec2)> { let zone = |n: usize| { let z = &ZONES[n]; (z.at - vec2(0., z.wide * 0.6), 3200., z.at) }; let run = |n: usize| { let g = COURSES[n].gates; let (a, b) = (vec2(g[0].0, g[0].1), vec2(g[1].0, g[1].1)); (a - (b - a).normalize() * 6000., 0., a) };
    Some(match way { Mission::Duel => zone(0), Mission::Escort => zone(1), Mission::Sead => zone(2), Mission::Intercept => zone(3), Mission::Tanker => (DRONES - vec2(0., 11000.), 1700., DRONES), Mission::Strike => (RINGS[0] - vec2(3000., 9000.), 1500., RINGS[0]), Mission::Convoy => (ROAD[0] - vec2(6000., 12000.), 1500., ROAD[0]), Mission::War => (SITES[0] - vec2(-9000., 24000.), 1200., SITES[0]), Mission::Fleet => (LAKE + vec2(12000., -2000.), 700., LAKE), Mission::Front => run(0), Mission::Rescue => run(1), Mission::Boat => run(2), _ => return None }) }
/// Whether wingmen come along.
pub fn alone(way: Mission) -> bool { !matches!(way, Mission::Free | Mission::Intercept | Mission::Strike | Mission::Convoy | Mission::War | Mission::Fleet) }

impl Fight {
    /// Up into the air, where the chosen flight begins.
    pub(crate) fn at_range(&mut self) {
        let Some((p, up, to)) = self.range.as_ref().and_then(|r| begin(r.way)) else { return }; if !self.jets[0].ground { return } let d = to - p; let canyon = up == 0.; let ground = (0..20).map(|i| { let q = p + d * i as f32 * 0.05; self.land.top(q.x, q.y) }).fold(0., f32::max);
        let o = &self.jets[0]; let mut j = Jet::new(p.extend(ground + if canyon { 350. } else { up }), d.x.atan2(d.y), pace(o.kind), false); (j.kind, j.easy, j.stores, j.rounds, j.flares, j.chaff, j.paint, j.fuel) = (o.kind, o.easy, o.stores, o.rounds, o.flares, o.chaff, o.paint, o.fuel * 0.8); (j.power, j.spool) = (0.8, 0.8); self.jets[0] = j; (self.cleared, self.rolling, self.inbound, self.flew, self.way) = (true, true, false, true, 0); self.nav = Default::default()
    }
    /// Someone of about the player's age and strength comes up, nose to nose.
    fn rival(&mut self, z: &Zone, n: usize) {
        let me = &self.jets[0]; let kind = crate::sim::peer(me.kind); let d = vec2(me.f.x, me.f.y).normalize_or(Vec2::Y); let p = me.pos.truncate() + d * z.apart + d.perp() * n as f32 * 500.; let floor = (0..8).map(|i| { let q = p - d * i as f32 * 500.; self.land.top(q.x, q.y) }).fold(0., f32::max) + 900.;
        let mut j = Jet::new(p.extend(me.pos.z.max(floor)), (-d.x).atan2(-d.y), pace(kind), true); (j.kind, j.easy, j.awake, j.rounds, j.post) = (kind, false, true, AIR[kind].rounds.min(200.), z.at.extend(5000.)); let arms = crate::sim::fighter(kind); j.stores = [0; crate::sim::SLOTS]; for k in z.arms { j.stores[*k] = arms[*k] } if AIR[kind].old { (j.flares, j.chaff) = (0, 0) } j.fuel = j.full(); self.jets[RIVAL.start + n] = j
    }
    /// Damage made good, tanks and racks filled. `arms` are the missiles that are allowed.
    fn mend(&mut self, arms: Option<&[usize]>) {
        let load = self.load; let spare = Jet::new(Vec3::ZERO, 0., 1., false); let j = &mut self.jets[0]; (j.hp, j.harm, j.stores, j.rounds, j.fuel) = (100., Harm::default(), load, j.air().rounds, j.fuel.max(j.full() * 0.7)); if !j.air().old { (j.flares, j.chaff) = (spare.flares, spare.chaff) } if let Some(a) = arms { for k in [1, 2, 11] { if !a.contains(&k) { j.stores[k] = 0 } } } self.doom = None
    }
    /// What hits the player here is counted and does no harm.
    pub(crate) fn tagged(&mut self, by: f32, why: &str) { let Some(r) = &mut self.range else { return }; if r.on { r.hit += if why == "Hit by a missile" { 1. } else { by / 45. } } else if r.quiet <= 0. { r.tags += 1; r.quiet = 4.; let n = r.tags; self.say(&format!("Range: that one had you. Hits on you today: {n}.")) } self.sounds.push(Snd::Hit) }
    /// The range at work: targets that come back, the rounds in the zones, and the clock in the canyons.
    pub(crate) fn practice(&mut self, dt: f32) {
        let Some(mut r) = self.range.take() else { return }; if self.over.is_some() || self.seat.is_some() || self.jets[0].dead { self.range = Some(r); return } r.quiet -= dt; let me = self.jets[0].pos; let p = me.truncate();
        for (k, q) in self.targets.iter_mut().enumerate() { if q.hp > 0. { if q.kind == Kind::Launcher && self.t % 90. < dt { q.calm() } continue } if r.wait[k] == 0. { r.downed += 1 } r.wait[k] += dt; if r.wait[k] > 60. && q.pos.distance(me) > 1500. { *q = r.fresh[k].clone(); r.wait[k] = 0. } }
        for i in DRONE { let j = &mut self.jets[i]; if j.dead { if j.look_t < 1e6 { r.downed += 1; j.look_t = 1e6 } j.look_t += dt * 1e4; if j.look_t > 1.4e6 { *j = drone(i - 1) } } }
        self.rounds(&mut r, dt); self.canyon(&mut r, dt);
        if p.distance(vec2(26532., -24940.)) < 130. { if me.z < 250. && !r.bridge { r.bridge = true; r.downed += 2; self.say("Range: under the bridge. We did not see that.") } } else if me.z > 400. { r.bridge = false }
        self.range = Some(r)
    }
    fn rounds(&mut self, r: &mut Range, dt: f32) {
        let j = &self.jets[0]; let p = j.pos.truncate(); let zone = if j.ground { None } else { r.zone.filter(|z| ZONES[*z].at.distance(p) < ZONES[*z].wide * 1.25).or_else(|| ZONES.iter().position(|z| z.at.distance(p) < z.wide)) };
        if zone != r.zone {
            if let Some(z) = r.zone { for i in RIVAL { away(&mut self.jets[i]) } r.on = false; self.mend(None); let [a, b] = r.score; self.say(&format!("Range: you have left {}. You won {a} and lost {b}.", ZONES[z].name.to_lowercase())) }
            (r.zone, r.score, r.rest) = (zone, [0; 2], 5.); if let Some(z) = zone { let z = &ZONES[z]; self.say(&format!("Range: this is the zone {}. {}. Get ready.", z.name.to_lowercase(), z.rule)) }
        }
        let Some(z) = zone.map(|z| &ZONES[z]) else { return }; if !r.on {
            r.rest -= dt; if r.rest > 0. || p.distance(z.at) > z.wide { return } self.mend(Some(z.arms)); self.missiles.clear(); for n in 0..z.many { self.rival(z, n) } (r.on, r.hit) = (true, 0.); let name = self.jets[RIVAL.start].air().name; self.say(&format!("Range: {name}, on your nose. Fight's on!")); return }
        let lost = r.hit >= 1.; if !lost && RIVAL.clone().any(|i| !self.jets[i].dead) { return } r.score[lost as usize] += 1; r.won += !lost as u32; (r.on, r.rest) = (false, 12.); for i in RIVAL { if !self.jets[i].dead { away(&mut self.jets[i]) } } self.missiles.clear(); self.lock = None; let [a, b] = r.score; self.sounds.push(if lost { Snd::Radio } else { Snd::Good });
        self.say(&format!("Range: knock it off, {}. {a} to {b}. Climb and turn back to the middle.", if lost { "that hit had you" } else { "you have won" }))
    }
    fn canyon(&mut self, r: &mut Range, dt: f32) {
        let j = &self.jets[0]; let p = j.pos.truncate(); let high = |c: &Course, g: usize| { let (a, b) = (c.gates[g.saturating_sub(1)], c.gates[g]); let t = (p.distance(vec2(b.0, b.1)) / vec2(a.0 - b.0, a.1 - b.1).length().max(1.)).clamp(0., 1.); b.2 + (a.2 - b.2) * t };
        let Some(u) = &mut r.run else { if j.ground { return } let Some(n) = COURSES.iter().position(|c| { let (a, b) = (c.gates[0], c.gates[1]); p.distance(vec2(a.0, a.1)) < 1200. && j.pos.z < a.2 && (vec2(b.0 - a.0, b.1 - a.1)).dot(j.vel.truncate()) > 0. }) else { return }; r.run = Some(Run { course: n, gate: 1, t: 0., high: 0., faults: 0 }); return self.say(&format!("Range: {}, the clock is running. Stay below the rim.", COURSES[n].name)) };
        let c = &COURSES[u.course]; u.t += dt; let g = c.gates[u.gate]; let rim = high(c, u.gate); u.high = if j.pos.z > rim { u.high + dt } else { u.high.min(0.) }; let far = p.distance(vec2(g.0, g.1));
        if u.high > 2. { u.high = -5.; u.faults += 1; self.sounds.push(Snd::Hit); return self.say("Range: you are above the rim. Get down.") }
        if far < WIDE && j.pos.z < g.2 + 150. { u.gate += 1; self.sounds.push(Snd::Good); if u.gate == c.gates.len() {
            let long: f32 = c.gates.windows(2).map(|w| vec2(w[0].0 - w[1].0, w[0].1 - w[1].1).length()).sum(); let points = (long / u.t * crate::sim::KT - 10. * u.faults as f32).max(0.) as u32; let (t, faults, best) = (u.t, u.faults, &mut r.best[u.course]); let record = points > *best && *best > 0; *best = points.max(*best); r.run = None; let s = format!("Range: {} in {}, {points} points{}.{}", c.name, clock(t), match faults { 0 => ", never above the rim".into(), 1 => ", once above the rim".into(), n => format!(", {n} times above the rim") }, if record { " Your best today." } else { "" }); return self.say(&s) } }
        else if far > 14000. || j.ground { r.run = None; self.say("Range: you have left the canyon. The clock is stopped.") }
    }
    /// The line at the top of the screen.
    pub fn range_cue(&self) -> Option<String> {
        let r = self.range.as_ref()?; if let Some(u) = &r.run { let c = &COURSES[u.course]; let high = self.jets[0].pos.z > c.gates[u.gate].2; return Some(format!("{}   gate {} of {}   {}{}", c.name, u.gate, c.gates.len() - 1, clock(u.t), if high { "   down, below the rim" } else { "" })) }
        let z = &ZONES[r.zone?]; Some(if r.on { format!("{}   you {}, them {}", z.rule, r.score[0], r.score[1]) } else { format!("Next round in {:.0}   you {}, them {}", r.rest.max(0.).ceil(), r.score[0], r.score[1]) })
    }
    /// Where the steering cue points: the next gate, the rival, or what the flight began with.
    pub(crate) fn range_way(&self) -> Option<(&'static str, Vec3, &'static str)> {
        let r = self.range.as_ref()?; let me = self.jets[0].pos; let gate = |c: usize, n: usize| { let g = COURSES[c].gates[n]; ("GATE", vec3(g.0, g.1, self.land.height(g.0, g.1) + 120.), COURSES[c].name) }; if let Some(u) = &r.run { return Some(gate(u.course, u.gate)) } let near = |v: &mut dyn Iterator<Item = Vec3>| v.min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)));
        if let Some(z) = r.zone { return Some(match near(&mut RIVAL.filter(|i| !self.jets[*i].dead).map(|i| self.jets[i].pos)) { Some(p) => ("TGT", p, ""), None => ("ZONE", ZONES[z].at.extend(me.z), ZONES[z].name) }) }
        let zone = |n: usize| ("ZONE", ZONES[n].at.extend(me.z), ZONES[n].name); let aim = |p: Vec2, far: f32| near(&mut self.targets.iter().filter(|q| q.hp > 0. && q.pos.truncate().distance(p) < far).map(|q| q.pos)).map_or(("TGT", p.extend(0.), ""), |p| ("TGT", p, ""));
        Some(match r.way { Mission::Duel => zone(0), Mission::Escort => zone(1), Mission::Sead => zone(2), Mission::Intercept => zone(3), Mission::Tanker => ("TGT", near(&mut DRONE.filter(|i| !self.jets[*i].dead).map(|i| self.jets[i].pos)).unwrap_or(DRONES.extend(2300.)), ""), Mission::Strike => aim(RINGS[0], 900.), Mission::Convoy => aim((ROAD[0] + ROAD[1]) / 2., 16000.), Mission::War => aim(SITES[1], 30000.), Mission::Fleet => aim(LAKE, 6000.), Mission::Front => gate(0, 0), Mission::Rescue => gate(1, 0), Mission::Boat => gate(2, 0), _ => aim(me.truncate(), 1e9) })
    }
    /// The score of a training flight: the best run where it was one, otherwise what was hit and won.
    pub(crate) fn range_score(&self) -> Option<u32> { let r = self.range.as_ref()?; Some(match r.way { Mission::Front => r.best[0], Mission::Rescue => r.best[1], Mission::Boat => r.best[2], _ => r.downed * 50 + r.won * 150 }) }
}
impl Range { /// The best runs of this flight by the name of the canyon.
    pub fn runs(&self) -> impl Iterator<Item = (&'static str, u32)> + '_ { COURSES.iter().zip(self.best).filter(|b| b.1 > 0).map(|(c, n)| (c.name, n)) } }

#[cfg(test)]
mod tests {
    use super::*; use crate::{land::go, sim::{loads, missions, starts, Ctl}};
    #[test] fn nevada_is_where_the_map_says() { go("nevada"); let (l, h) = (country(), crate::land::here()); let mut bad = vec![];
        for b in h.bases { for y in [-1200., -600., 0., 600., 1200.] { let p = b.world(0., y); let z = l.height(p.x, p.y); if l.sea(p.x, p.y) || (z - b.z).abs() > 2. { bad.push(format!("{} at {y}: {z}, not {}", b.name, b.z)) } } }
        for c in h.cities { if l.sea(c.at.x, c.at.y) { bad.push(format!("{} is in the water", c.name)) } } for r in RINGS { if l.sea(r.x, r.y) { bad.push(format!("ring {r} is wet")) } } if !l.sea(LAKE.x, LAKE.y) { bad.push("no lake".into()) }
        for c in &COURSES { for (i, g) in c.gates.iter().enumerate() { let z = l.top(g.0, g.1).max(crate::land::level(g.0, g.1)); if g.2 - z < 60. { bad.push(format!("{} gate {i}: floor {z}, rim {}", c.name, g.2)) } } } assert!(bad.is_empty(), "{bad:#?}") }
    /// Whichever way a flight begins, it begins well above the ground and can go on for a while.
    #[test] fn every_way_to_begin_works() { go("nevada"); let mut bad = vec![]; for b in missions(false) { for make in [0, 1, 9, 27, 40, 54, 80, 100, 120] { for start in [0, 6, 13] { if !starts(make).contains(&start) { continue }
        let mut f = Fight::plan(b.mission, false, 3, start, loads(make)[b.load.min(loads(make).len() - 1)].1, 1).flying(make); f.at_range(); let j = &f.jets[0]; let z = j.pos.z - f.land.top(j.pos.x, j.pos.y); let up = b.mission != Mission::Free;
        if up == j.ground || up && !(40. ..5000.).contains(&z) { bad.push(format!("{} in {} from {start}: {z:.0} m up, ground {}", b.name, AIR[make].name, j.ground)); continue }
        for _ in 0..if up { 90 } else { 30 } { f.step(Ctl { power: 0.8, ..Ctl::default() }, 1. / 30.) } if f.over.is_some() { bad.push(format!("{} in {} from {start} is over at once", b.name, AIR[make].name)) } } } } assert!(bad.is_empty(), "{bad:#?}") }
    #[test] fn what_you_hit_comes_back_and_nothing_here_kills_you() { go("nevada"); let mut f = Fight::plan(Mission::Strike, false, 3, 0, loads(0)[3].1, 1); f.at_range(); f.targets[2].hp = 0.; f.jets[DRONE.start].hp = 0.; f.jets[DRONE.start].dead = true; for _ in 0..4000 { f.jets[0].pos = (RINGS[0] - vec2(0., 9000.)).extend(3000.); f.jets[0].hp = 50.; f.step(Ctl::default(), 1. / 30.) } assert!(f.targets[2].hp > 0. && !f.jets[DRONE.start].dead && f.over.is_none()); let r = f.range.as_ref().unwrap(); assert_eq!(r.downed, 2);
        f.jets[0].pos = (SITES[0] - vec2(0., 5000.)).extend(SITES[0].y.max(2500.)); for _ in 0..1500 { f.jets[0].pos = (SITES[0] - vec2(0., 6000.)).extend(3500.); f.step(Ctl::default(), 1. / 30.) } assert!(f.over.is_none() && !f.jets[0].dead) }
    /// A duel in a zone is won when the rival is down, lost when he has hit you, and then begins again.
    #[test] fn rivals_in_the_desert_are_a_fair_match() { for (k, a) in AIR.iter().enumerate() { let b = &AIR[crate::sim::peer(k)]; println!("{k} {} -> {}{}", a.name, b.name, if crate::sim::rival(k) == crate::sim::peer(k) { "" } else { " *" }); assert!(a.name != b.name && a.prop == b.prop && (b.rounds > 0. || k >= crate::helo::FIRST), "{} meets {}", a.name, b.name) }
        for (a, b) in [("Spitfire Mk IA", "Bf 109E-4"), ("F-86E Sabre", "MiG-15bis"), ("F-16C", "MiG-29"), ("AD-4 Skyraider", "Il-10"), ("F-22A", "Su-57"), ("B-25D Mitchell", "Ju 88A-4")] { let row = |n: &str| AIR.iter().position(|q| q.name == n).unwrap(); assert_eq!(AIR[crate::sim::peer(row(a))].name, b, "for the {a}") }
        go("nevada"); for make in [19, 30, 110, 11, 117] { let mut f = Fight::plan(Mission::Duel, false, 3, 0, loads(make)[0].1, 1).flying(make); f.at_range(); for _ in 0..600 { if !f.jets[RIVAL.start].dead && !f.jets[RIVAL.start].gone { break } f.step(Ctl::default(), 1. / 30.) } assert_eq!(f.jets[RIVAL.start].kind, crate::sim::peer(make), "{}", AIR[make].name) } }
    #[test] fn rounds_are_counted() { go("nevada"); let mut f = Fight::plan(Mission::Duel, false, 3, 0, loads(0)[0].1, 1); f.at_range(); let run = |f: &mut Fight, s: f32| for _ in 0..(s * 30.) as u32 { f.jets[0].pos = ZONES[0].at.extend(4000.); f.step(Ctl::default(), 1. / 30.) };
        run(&mut f, 7.); assert!(f.range.as_ref().unwrap().on && !f.jets[RIVAL.start].dead); f.jets[RIVAL.start].dead = true; run(&mut f, 1.); assert_eq!(f.range.as_ref().unwrap().score, [1, 0]); run(&mut f, 14.); assert!(f.range.as_ref().unwrap().on); f.tagged(60., "Shot down"); run(&mut f, 1.); assert_eq!(f.range.as_ref().unwrap().score, [1, 1]); assert!(f.over.is_none()) }
    /// Every canyon can be flown from gate to gate, and the score is the average speed.
    #[test] fn canyons_are_timed() { go("nevada"); for (n, c) in COURSES.iter().enumerate() { let mut f = Fight::plan(Mission::Free, false, 3, 0, loads(0)[0].1, 1).flying(0); let v = 200.; let (a, b) = (vec2(c.gates[0].0, c.gates[0].1), vec2(c.gates[1].0, c.gates[1].1)); let mut p = a - (b - a).normalize() * 1500.;
        for (i, g) in c.gates.iter().enumerate() { let z = c.gates[i.saturating_sub(1)..(i + 2).min(c.gates.len())].iter().fold(1e9, |a: f32, g| a.min(g.2)); let to = vec2(g.0, g.1); while p.distance(to) > v / 10. { let d = (to - p).normalize(); p += d * v / 10.; f.jets[0].pos = p.extend(z - 40.); f.jets[0].vel = (d * v).extend(0.); f.jets[0].ground = false; f.practice(0.1) } } let r = f.range.as_ref().unwrap(); let want = v * crate::sim::KT; assert!((r.best[n] as f32 - want).abs() < want * 0.12, "{}: {} points, {want:.0} expected, gate {:?}", c.name, r.best[n], r.run.map(|u| u.gate)) } }
}

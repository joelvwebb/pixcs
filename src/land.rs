//! The countries the wars are fought over, at true size. One height function, shared by the flight model and the terrain shader. `WORLDS` has a row for every war, `here` is the one being flown.
use macroquad::prelude::{vec2, vec3, Image, ImageFormat, Vec2, Vec3};
/// Pixels along one side of this war's map.
pub fn side() -> usize { if here().map == 6 || here().sand() || here().map > 7 { 2048 } else { 1024 } }
/// What a war is called in the news and on the board. `{}` is the name of a front.
pub struct Words { /// The four bars of the ready room; the second has another name once the reserves are in the line.
    pub bars: [&'static str; 5], pub start: [&'static str; 2], pub gone: &'static str, pub landed: &'static str, pub supply_hit: &'static str, pub fleet_hit: &'static str, pub cities: &'static str, pub fleet: &'static str, pub won: &'static str, pub half: &'static str,
    /// The places of tasks.
    pub road: &'static str, pub camp: &'static str, pub depot: &'static str, pub sea: &'static str, pub port: &'static str, pub group: &'static str, pub supply: &'static str, /// The heads of the two lists of aircraft, and the title over the map.
    pub sides: [&'static str; 2], pub map: &'static str }
/// One war's country and what stands in it. The runway of the first base is the origin.
pub struct World { pub id: &'static str, pub name: &'static str, pub text: &'static str, pub words: Words, /// The aircraft it is fought in, rows of AIR: the defenders' first.
    pub crews: [&'static [usize]; 2], /// Which of MAPS it is drawn on.
    pub map: usize, /// The first year of the war.
    pub year: u32, /// Metres to a pixel of the map.
    pub cell: f32, /// The middle of the map.
    pub mid: Vec2, /// Fly further than this from the middle and the mission is over.
    pub edge: f32, /// Longitude and latitude of the origin, and metres to a degree of each.
    pub zero: (f32, f32), pub scale: (f32, f32), /// How many of `bases`, from the front, belong to the defenders. The rest are the enemy's.
    pub homes: usize, pub bases: &'static [Base], pub cities: &'static [City], /// Name, where the enemy comes from, and row of `cities` behind it.
    pub fronts: &'static [(&'static str, Vec2, usize)], /// Where the supply ships unload.
    pub harbour: Vec2, /// The carriers. The third, where there is one, is the enemy's.
    pub decks: &'static [&'static str], /// Where our two keep station in the campaign, and the enemy's.
    pub group: [Vec2; 2], pub north: Vec2, /// The same in single missions, with the way they steam, and the tankers there and in the campaign.
    pub cruise: [(Vec2, f32); 2], pub tankers: [[(&'static str, Vec2, f32); 2]; 2],
    /// Where the enemy is hit behind the front, where such a war has it: bridges with their heading, depots, missile sites, sea lanes, places to pick up a pilot, bombers on their way.
    pub bridges: &'static [(&'static str, Vec2, f32)], pub depots: &'static [(&'static str, Vec2)], pub sites: &'static [(&'static str, Vec2)], pub lanes: &'static [(&'static str, Vec2)], pub downs: &'static [(&'static str, Vec2)], pub cells: &'static [(&'static str, Vec2)],
    /// Where fighters of the defenders and of the enemy wait, for each front.
    pub posts: [[Vec2; 2]; 3] }
impl World { /// A war with depots, sea lanes and pilots to pick up behind the front: Vietnam and the Pacific.
    pub fn nam(&self) -> bool { self.map != 0 }
    /// Vietnam, where the North keeps its fighters at home.
    pub fn viet(&self) -> bool { self.map == 1 }
    /// The Pacific, 1943: propellers and guns, no missiles, and no map that knows where you are.
    pub fn pac(&self) -> bool { matches!(self.map, 2 | 9) }
    /// The sea round Midway in 1942: no front, no enemy field, and fleets that must be found.
    pub fn midway(&self) -> bool { self.map == 9 }
    /// Any war of guns alone, where the pilot finds the way: the Pacific, the Channel and Korea in 1951.
    pub fn props(&self) -> bool { matches!(self.map, 2 | 3 | 9 | 11 | 12 | 13) || self.reich() || self.year == 1951 }
    /// Where whoever bails out comes down in the sea, and barges and flying boats are about: the Pacific and the Channel.
    pub fn rafts(&self) -> bool { matches!(self.map, 2 | 3 | 9 | 10 | 11 | 13) || self.reich() }
    /// Korea, 1951 or 2030.
    pub fn kor(&self) -> bool { self.map == 5 }
    /// Western Europe with its hedges and its flak: the Channel in 1940 and 1944, Germany in 1945, and what goes by the same rules: the Eastern Front and Malta.
    pub fn chan(&self) -> bool { self.map == 3 || self.reich() || self.ost() || self.malta() }
    /// Kursk in 1943, where no water is.
    pub fn ost(&self) -> bool { self.map == 12 }
    /// Malta in 1942: stone, dust and clear water.
    pub fn malta(&self) -> bool { self.map == 13 }
    /// Dry country where only what is watered is green.
    pub fn arid(&self) -> bool { self.gulf() || self.malta() }
    pub fn reich(&self) -> bool { self.map == 6 && !self.euro() }
    /// Germany in 1985, on the same land.
    pub fn euro(&self) -> bool { self.year == 1985 }
    /// The fields, hedges and houses of Europe, in any year.
    pub fn tilled(&self) -> bool { self.chan() && !self.malta() || self.euro() }
    /// The Allies come from the west, so that the towns behind the front are theirs.
    pub fn west(&self) -> bool { matches!(self.year, 1944 | 1945) }
    /// Nevada: the desert, where people only train.
    pub fn sand(&self) -> bool { self.map == 7 }
    /// Iraq, the Gulf and Sinai: desert, but with rivers and palms.
    pub fn gulf(&self) -> bool { matches!(self.map, 8 | 14) }
    /// The war of 1991, with what only it had: Scuds, the Nighthawk, burning wells.
    pub fn storm(&self) -> bool { self.id == "gulf91" }
    /// The far north: snow, ice and mountains that stand in the sea.
    pub fn cold(&self) -> bool { self.map == 4 }
    /// Snow on the ground and ice on the sea: the Arctic and the Bering Strait.
    pub fn snowy(&self) -> bool { self.cold() || self.map == 16 }
    /// The South Atlantic: open moor, no trees, and carriers whose fate counts.
    pub fn falk(&self) -> bool { self.map == 10 }
    /// Southern Japan in the summer of 1945.
    pub fn japan(&self) -> bool { self.map == 11 }
    /// Where streams of heavy bombers come over to be met or guarded, and most targets lie hours away: Germany and Japan in 1945.
    pub fn far(&self) -> bool { self.reich() || self.japan() }
    /// Before AMRAAM: 1980 to 1991.
    pub fn eighties(&self) -> bool { matches!(self.year, 1980 | 1984 | 1985 | 1991) }
    /// A war of today: stealth, missiles that reach far, launchers that do too.
    pub fn modern(&self) -> bool { self.year >= 2020 }
    /// An island under siege, fought over in the air until one side can land or gives up: Britain in 1940 and Malta.
    pub fn britain(&self) -> bool { self.map == 3 && self.year == 1940 || self.malta() }
     pub fn at(&self, lon: f32, lat: f32) -> Vec2 { vec2((lon - self.zero.0) * self.scale.0, (lat - self.zero.1) * self.scale.1) } }
pub const TAIWAN: World = World { id: "taiwan", name: "Taiwan Strait 1998", text: "The PLA has landed on Taiwan. Hold the island with the US Navy or the Republic of China Air Force until the Marines arrive, or fly for the PLA and take it.", crews: [&[0, 1, 4, 5, 6, 13, 75, 151], &[2, 3, 7, 9]],
        words: Words { bars: ["Battle group", "Marines ready to land", "Marines are ashore", "PLA sealift", "PLA fighters"], start: ["Day 2. PLA forces hold three beachheads on the west coast.", "The battle group is on station east of the island. The Marines are loading."], gone: "The beachhead at {} is gone.", landed: "The Marines are ashore and moving up to {}.", supply_hit: "Landing ships were hit in the strait.", fleet_hit: "Missiles hit a ship of the battle group.", cities: "Two cities have fallen, and the island with them.", fleet: "The battle group is too badly hurt to stay. The island stands alone.", won: "The last beachhead is gone. Taiwan has held.", half: "The landings were stopped, but a city was lost.",
            road: "{} beach road", camp: "{} beachhead", depot: "{} beach depot", sea: "Strait, off {}", port: "Off Keelung", group: "Battle group", supply: "Landing fleet", sides: ["Defend Taiwan", "Attack Taiwan"], map: "Taiwan and the Fujian coast" }, map: 0, year: 1998, cell: 500., mid: vec2(-63000., -29000.), edge: 252000., zero: (120.620, 24.264), scale: (101616., 110770.), homes: 9, bases: &BASES, cities: &CITIES,
        fronts: &[("Taoyuan", at(121.22, 25.06), 2), ("Taichung", at(120.56, 24.285), 4), ("Tainan", at(120.13, 23.07), 7)], harbour: at(121.76, 25.17), decks: &["CV-63 Kitty Hawk", "CVN-72 Lincoln", "16 Liaoning"], group: [vec2(165000., -40000.), vec2(150000., -104000.)], north: vec2(20000., 172000.),
        cruise: [(vec2(145000., -40000.), 10.), (vec2(-73000., -206000.), 285.)], tankers: [[("Texaco", vec2(48000., 128000.), 90.), ("Shell", vec2(-70000., -165000.), 0.)], [("Texaco", vec2(125000., -30000.), 0.), ("Shell", vec2(20000., 105000.), 90.)]], bridges: &[], depots: &[], sites: &[], lanes: &[], downs: &[], cells: &[],
        posts: { const fn p(a: Vec2) -> [Vec2; 2] { [vec2(a.x + 7000., a.y), vec2(a.x - 14000., a.y)] } [p(at(121.22, 25.06)), p(at(120.56, 24.285)), p(at(120.13, 23.07))] } };
/// Those that are fought over: all but the training grounds, which come last.
pub fn wars() -> &'static [World] { &WORLDS[..WORLDS.len() - 1] }
/// In the order of their dates, which is how every list in the game shows them.
pub static WORLDS: [World; 25] = [crate::channel::BRITAIN, crate::midway::MIDWAY, crate::malta::MALTA, crate::pacific::SOLOMONS, crate::ost::OST, crate::channel::NORMANDY, crate::reich::REICH, crate::japan::JAPAN, crate::korea::YALU, crate::bering::WAR, crate::vietnam::ROLLING, crate::vietnam::LINEBACKER, crate::sinai::YOM, crate::arctic::ARCTIC, crate::iran::WAR, crate::falk::FALKLANDS, crate::baltic::WAR, crate::europe::EUROPE, crate::gulf::STORM, TAIWAN, crate::today::STRAIT, crate::today::NORTH, crate::korea::PENINSULA, crate::bering::WAR_30, crate::nevada::NEVADA];
/// Taiwan 1998, where the game began and where it opens.
pub const FIRST: usize = 19;
/// The chalk coasts of the Channel as lines with their ends in metres; `chalky` in world.glsl has the same.
const CHALK: [[f32; 4]; 10] = [[100798., 4338., 95821., -22357.], [95821., -22357., 81599., -28475.], [-9422., -57951., -889., -60732.], [-889., -60732., 18311., -64625.], [110043., -51277., 115732., -45716.], [3378., -200325., 13333., -178079.], [13333., -178079., 65243., -155833.], [65243., -155833., 95821., -139149.], [-117509., -74635., -86221., -82978.], [-148087., -80197., -139553., -76860.]];
/// How steeply the land rises from the sea: white cliffs where the chalk ends at the water, low shores elsewhere.
fn cliff(p: Vec2, shore: f32) -> f32 { if here().sand() { return 1.3 + 4.7 * smooth(1800., 700., p.distance(vec2(26532., -24400.))) } if here().map != 3 || shore > 700. { return if here().map == 3 { 3. } else if here().snowy() { 0.4 + shore * 0.0016 } else { 0.35 } } let d = CHALK.iter().map(|c| { let (a, b) = (vec2(c[0], c[1]), vec2(c[2], c[3])); p.distance(a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.)) }).fold(1e9, f32::min); 0.35 + 2.65 * (1. - ((d - 3500.) / 1500.).clamp(0., 1.)) }
/// Land, cover and chart of each country.
pub(crate) const MAPS: [[&[u8]; 3]; 17] = [[include_bytes!("../assets/land.png"), include_bytes!("../assets/cover.png"), include_bytes!("../assets/chart.png")], [include_bytes!("../assets/nam_land.png"), include_bytes!("../assets/nam_cover.png"), include_bytes!("../assets/nam_chart.png")], [include_bytes!("../assets/pac_land.png"), include_bytes!("../assets/pac_cover.png"), include_bytes!("../assets/pac_chart.png")], [include_bytes!("../assets/chan_land.png"), include_bytes!("../assets/chan_cover.png"), include_bytes!("../assets/chan_chart.png")], [include_bytes!("../assets/arc_land.png"), include_bytes!("../assets/arc_cover.png"), include_bytes!("../assets/arc_chart.png")], [include_bytes!("../assets/kor_land.png"), include_bytes!("../assets/kor_cover.png"), include_bytes!("../assets/kor_chart.png")], [include_bytes!("../assets/rei_land.png"), include_bytes!("../assets/rei_cover.png"), include_bytes!("../assets/rei_chart.png")], [include_bytes!("../assets/nev_land.png"), include_bytes!("../assets/nev_cover.png"), include_bytes!("../assets/nev_chart.png")], [include_bytes!("../assets/gulf_land.png"), include_bytes!("../assets/gulf_cover.png"), include_bytes!("../assets/gulf_chart.png")], [include_bytes!("../assets/mid_land.png"), include_bytes!("../assets/mid_cover.png"), include_bytes!("../assets/mid_chart.png")], [include_bytes!("../assets/falk_land.png"), include_bytes!("../assets/falk_cover.png"), include_bytes!("../assets/falk_chart.png")], [include_bytes!("../assets/jap_land.png"), include_bytes!("../assets/jap_cover.png"), include_bytes!("../assets/jap_chart.png")], [include_bytes!("../assets/ost_land.png"), include_bytes!("../assets/ost_cover.png"), include_bytes!("../assets/ost_chart.png")], [include_bytes!("../assets/mal_land.png"), include_bytes!("../assets/mal_cover.png"), include_bytes!("../assets/mal_chart.png")], [include_bytes!("../assets/sin_land.png"), include_bytes!("../assets/sin_cover.png"), include_bytes!("../assets/sin_chart.png")], [include_bytes!("../assets/bal_land.png"), include_bytes!("../assets/bal_cover.png"), include_bytes!("../assets/bal_chart.png")], [include_bytes!("../assets/ber_land.png"), include_bytes!("../assets/ber_cover.png"), include_bytes!("../assets/ber_chart.png")]];
#[cfg(not(test))] static HERE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(FIRST);
#[cfg(test)] thread_local! { static HERE: std::cell::Cell<usize> = const { std::cell::Cell::new(FIRST) } }     // tests of different wars run side by side
#[cfg(not(test))] pub fn row() -> usize { HERE.load(std::sync::atomic::Ordering::Relaxed) }
#[cfg(test)] pub fn row() -> usize { HERE.get() }
/// The war being flown. A game or a server is in one at a time.
pub fn here() -> &'static World { &WORLDS[row()] }
/// Go to another war. Everything that was set up for the last one must be set up again.
#[cfg(not(test))] pub fn go(id: &str) { if let Some(n) = WORLDS.iter().position(|w| w.id == id) { HERE.store(n, std::sync::atomic::Ordering::Relaxed) } }
#[cfg(test)] pub fn go(id: &str) { if let Some(n) = WORLDS.iter().position(|w| w.id == id) { HERE.set(n) } }
/// The chart of this country, as it goes to the phone.
pub fn chart() -> &'static [u8] { if here().euro() { include_bytes!("../assets/rei_chart85.png") } else { MAPS[here().map][2] } }
/// This war's land. Each country is read once.
pub fn country() -> &'static Land { static L: [std::sync::OnceLock<Land>; MAPS.len()] = [const { std::sync::OnceLock::new() }; MAPS.len()]; let n = here().map; L[n].get_or_init(|| Land::new(n)) }
/// Where water stands. The sea is at zero; in Nevada that is the river below Hoover Dam, with Lake Mead 175 m higher behind it and the Colorado coming down to the lake. world.glsl and art/nevada_land.py have the same.
pub fn level(x: f32, y: f32) -> f32 { if here().sand() && (x > 60000. || x > -60000. && y > -24400. - ((x - 26532.).powi(2) / 600.).min(90.)) { 175. + ((x - 92088.) / 169214.).clamp(0., 1.) * 370. } else { 0. } }
/// Above this no trees grow; in the far north the line comes down to the sea. world.glsl has the same.
pub fn timber(y: f32) -> f32 { if here().snowy() { 420. - y.max(0.) * 0.0022 } else if here().falk() { -1. } else { 3000. } }
const FINE: f32 = 40.;                         // cell of the fine relief, which repeats every 20 km
/// The pieces of the Channel that art/fine.py bakes at 25 m: the Thames, then the cliffs of Dover. South-west corner, size in cells and first row in the picture; world.glsl has the same.
const CLOSE: [(Vec2, Vec2, f32); 2] = [(vec2(-46500., 5500.), vec2(2048., 656.), 0.), (vec2(80300., -29900.), vec2(768., 656.), 656.)];
const AMP: f32 = 480.;                         // height of the fine relief in the roughest country
pub const RUNWAY: (f32, f32) = (24., 1350.);   // half width and half length of every runway
pub const RANGE: (f32, f32) = (3900., 900.);   // bombing range beside the home strip: cleared ground with painted rings
/// Every bombing circle of this map.
pub fn rings() -> &'static [Vec2] { const HOME: [Vec2; 1] = [vec2(RANGE.0, RANGE.1)]; if here().sand() { &crate::nevada::RINGS } else if here().nam() { &[] } else { &HOME } }
pub const FIELD: f32 = 60.;                    // height of the home strip
/// An airfield. Its own frame has y along the runway and x to the right; the apron is on the right.
pub struct Base { pub name: &'static str, pub at: Vec2, pub heading: f32, pub z: f32, pub ours: bool }
#[derive(Clone, Copy)] pub struct City { pub name: &'static str, pub at: Vec2, pub size: f32 }
const fn at(lon: f32, lat: f32) -> Vec2 { vec2((lon - 120.620) * 101616., (lat - 24.264) * 110770.) }
const fn base(name: &'static str, lon: f32, lat: f32, heading: f32, z: f32, ours: bool) -> Base { Base { name, at: at(lon, lat), heading, z, ours } }
const fn city(name: &'static str, lon: f32, lat: f32, size: f32) -> City { City { name, at: at(lon, lat), size } }
// art/world.py reads the next two tables: run it again after changing them
static BASES: [Base; 14] = [
    base("Ching Chuan Kang", 120.620, 24.264, 0., 60., true), base("Hsinchu", 120.939, 24.818, 50., 12., true), base("Taoyuan", 121.233, 25.078, 53., 34., true), base("Chiayi", 120.393, 23.462, 0., 26., true), base("Tainan", 120.206, 22.950, 0., 20., true),
    base("Hualien", 121.605, 24.030, 26., 18., true), base("Taitung", 121.182, 22.793, 38., 38., true), base("Magong", 119.628, 23.569, 20., 30., true), base("Kinmen", 118.360, 24.430, 60., 28., true),
    base("Fuzhou", 119.660, 25.932, 27., 14., false), base("Longtian", 119.460, 25.573, 48., 16., false), base("Huian", 118.830, 25.020, 30., 30., false), base("Jinjiang", 118.590, 24.796, 27., 20., false), base("Zhangzhou", 117.880, 24.560, 85., 22., false)];
static CITIES: [City; 22] = [
    city("Taipei", 121.53, 25.05, 9.0), city("Keelung", 121.73, 25.12, 3.0), city("Taoyuan", 121.30, 24.98, 6.0), city("Hsinchu", 120.98, 24.79, 4.5), city("Taichung", 120.67, 24.15, 8.0), city("Changhua", 120.54, 24.08, 3.5), city("Chiayi", 120.45, 23.48, 4.0),
    city("Tainan", 120.21, 23.00, 6.0), city("Kaohsiung", 120.32, 22.64, 9.0), city("Pingtung", 120.49, 22.67, 3.5), city("Taitung", 121.14, 22.75, 2.6), city("Hualien", 121.60, 23.98, 3.2), city("Yilan", 121.75, 24.74, 3.5), city("Magong", 119.57, 23.57, 1.8),
    city("Fuzhou", 119.30, 26.07, 11.0), city("Changle", 119.52, 25.95, 4.0), city("Fuqing", 119.37, 25.72, 5.0), city("Putian", 119.01, 25.43, 6.0), city("Quanzhou", 118.60, 24.90, 8.0), city("Shishi", 118.66, 24.73, 4.0), city("Xiamen", 118.12, 24.49, 8.0), city("Zhangzhou", 117.66, 24.51, 6.0)];
impl Base {
    fn dir(&self) -> Vec2 { let a = self.heading.to_radians(); vec2(a.sin(), a.cos()) }
    /// Metres to the right of the runway's middle, and along it.
    pub fn local(&self, p: Vec3) -> Vec2 { let (d, f) = (p.truncate() - self.at, self.dir()); vec2(d.x * f.y - d.y * f.x, d.dot(f)) }
    pub fn world(&self, x: f32, y: f32) -> Vec3 { let f = self.dir(); (self.at + vec2(f.y, -f.x) * x + f * y).extend(self.z) }
    pub fn near(p: Vec3) -> &'static Base { here().bases.iter().min_by(|a, b| a.at.distance_squared(p.truncate()).total_cmp(&b.at.distance_squared(p.truncate()))).unwrap() }
}
pub struct Land { pub map: Image, pub relief: Image, pub cover: Image, pub fine: Option<Image>, cell: f32, mid: Vec2 }

/// The noise of common.glsl: a number from 0 to 1 for each place.
pub fn h2(p: Vec2) -> f32 { let f = |v: f32| v - v.floor(); let mut q = vec3(f(p.x * 0.1031), f(p.y * 0.1031), f(p.x * 0.1031)); q += q.dot(vec3(q.y, q.z, q.x) + 33.33); f((q.x + q.y) * q.z) }
pub fn smooth(a: f32, b: f32, v: f32) -> f32 { let t = ((v - a) / (b - a)).clamp(0., 1.); t * t * (3. - 2. * t) }
/// The road east from the landing beach past the home strip.
pub fn road(x: f32) -> f32 { 5200. + x * 0.12 + 90. * (x / 700.).sin() }
/// Blend the four pixels around a point; `wrap` for the repeating tile.
fn tap(im: &Image, u: f32, v: f32, wrap: bool) -> [f32; 4] {
    let n = im.width as i32; let (i, j) = (u.floor(), v.floor()); let (a, b) = (u - i, v - j); let (i, j) = (i as i32, j as i32); let at = |x: i32, n: i32| if wrap { x.rem_euclid(n) } else { x.clamp(0, n - 1) } as usize;
    let p = |x: i32, y: i32, c: usize| im.bytes[(at(y, im.height as i32) * n as usize + at(x, n)) * 4 + c] as f32; std::array::from_fn(|c| (p(i, j, c) * (1. - a) + p(i + 1, j, c) * a) * (1. - b) + (p(i, j + 1, c) * (1. - a) + p(i + 1, j + 1, c) * a) * b)
}

impl Land {
    fn cell(&self, x: f32, y: f32) -> (f32, f32) { ((x - self.mid.x) / self.cell + self.map.width as f32 / 2., (y - self.mid.y) / self.cell + self.map.width as f32 / 2.) }
    fn new(n: usize) -> Land { let w = WORLDS.iter().find(|w| w.map == n).unwrap(); let load = |b: &[u8]| Image::from_file_with_format(b, Some(ImageFormat::Png)).expect("map"); Land { map: load(MAPS[n][0]), relief: load(include_bytes!("../assets/relief.png")), cover: load(MAPS[n][1]), fine: (n == 3).then(|| load(include_bytes!("../assets/chan_fine.png"))), cell: w.cell, mid: w.mid } }
    /// Height, height of the treetops above it, and metres inland from the shore. world.glsl has the same sum.
    pub fn look(&self, x: f32, y: f32) -> (f32, f32, f32) {
        let (u, v) = self.cell(x, y); let m = tap(&self.map, u, v, false); let r = tap(&self.relief, x / FINE, y / FINE, true); let (mut shore, wild, bump, rough) = ((m[2] / 255. - 0.5) * 2000., r[3] / 255. - 0.5, (r[0] * 256. + r[1]) / 65535. - 0.5, m[3] / 255.); let mut h = (m[0] * 256. + m[1]) / 16. + bump * rough * AMP + if here().snowy() { (0.15 - bump.abs()) * rough * rough * 2400. } else { 0. }; let close = self.close(x, y); let mut chalk = 0.;
        if let Some((z, s, w, dover)) = close { let mix = |a: f32, b: f32| a + (b - a) * w; let s = if s.abs() > 245. { s.abs().max(shore.abs()).copysign(s) } else { s }; shore = mix(shore, s) + wild * mix(260., if dover { 40. } else { 8. }); h = mix(h, z + bump * 2.); if dover { chalk = w } } else { shore += wild * if here().sand() || here().gulf() { 90. } else { 260. } } let low = level(x, y); if shore <= 0. { return (low, 0., shore) }
        let cap = low + if chalk > 0.5 { 1.5 + (shore - 8.).max(0.) * 6. } else if matches!(close, Some((_, _, w, _)) if w > 0.5) { 2. + shore * 0.5 } else { 2. + shore * cliff(vec2(x, y), shore) }; let h = h.max(low + 1.).min(cap + smooth(700., 950., shore) * 5000.);
        if chalk > 0.5 && shore < 300. { return (h, 0., shore) } let wood = r[2] / 255. + rough * 0.5 - 0.05 + if here().pac() { 0.14 } else { 0. }; (h, if wood > 0.56 && rough > 0.01 && h < timber(y) && (h > 1450. || !here().sand() && !here().gulf()) && !(here().euro() && self.wire(x, y).abs() < 75.) && !(here().snowy() && shore < 70.) && self.town(x, y) < 0.4 { 16. } else { 0. }, shore)
    }
    /// The finer map here: height, way to the water, how far it counts, and whether it is Dover's.
    fn close(&self, x: f32, y: f32) -> Option<(f32, f32, f32, bool)> { let im = self.fine.as_ref()?; let n = CLOSE.iter().position(|(a, s, _)| { let q = (vec2(x, y) - *a) / 25.; q.cmpge(Vec2::ONE).all() && q.cmplt(*s - 1.).all() })?; let q = (vec2(x, y) - CLOSE[n].0) / 25. - 0.5; let t = tap(im, q.x, q.y + CLOSE[n].2, false); Some(((t[0] * 256. + t[1]) / 16., (t[2] / 255. - 0.5) * 500., t[3] / 255., n == 1)) }
    pub fn town(&self, x: f32, y: f32) -> f32 { let (u, v) = self.cell(x, y); tap(&self.cover, u, v, false)[0] / 255. }
    /// How far it is to the fence between the two Germanies, below nothing in the east. The map knows it to a kilometre; world.glsl has the same.
    pub fn wire(&self, x: f32, y: f32) -> f32 { let (u, v) = self.cell(x, y); (tap(&self.cover, u, v, false)[2] / 255. - 0.5) * 2000. }
    /// A dry lake, white and flat.
    pub fn salt(&self, x: f32, y: f32) -> bool { let (u, v) = self.cell(x, y); here().sand() && tap(&self.cover, u, v, false)[2] > 128. }
    /// How much of the land is watered, 0 to 1: Iraq and Egypt only.
    pub fn farm(&self, x: f32, y: f32) -> f32 { let (u, v) = self.cell(x, y); if here().gulf() { tap(&self.cover, u, v, false)[2] / 255. } else { 0. } }
    /// How mountainous it is here, 0 to 1.
    pub fn hills(&self, x: f32, y: f32) -> f32 { let (u, v) = self.cell(x, y); tap(&self.cover, u, v, false)[1] / 255. }
    pub fn height(&self, x: f32, y: f32) -> f32 { self.look(x, y).0 }
    pub fn sea(&self, x: f32, y: f32) -> bool { self.look(x, y).2 <= 0. }
    /// Ground plus treetops: what a jet hits and what hides one thing from another.
    pub fn top(&self, x: f32, y: f32) -> f32 { let l = self.look(x, y); l.0 + l.1 }
    pub fn sees(&self, a: Vec3, b: Vec3) -> bool { let n = ((b - a).length() / 120.).clamp(2., 90.) as i32; (1..n).all(|i| { let p = a.lerp(b, i as f32 / n as f32); p.z > 4200. || p.z > self.top(p.x, p.y) }) }
    pub fn paved(p: Vec3) -> bool { let q = Base::near(p).local(p); q.x.abs() < RUNWAY.0 + 4. && q.y.abs() < RUNWAY.1 + 60. || (q.x > 0. && q.x < 330. && q.y.abs() < 420.) }
    pub fn ground(&self, x: f32, y: f32) -> Vec3 { vec3(x, y, self.height(x, y)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_map_is_right() {
        let l = country();
        for b in &BASES { for y in [-1400., 0., 1400.] { for x in [-200., 0., 330.] { let p = b.world(x, y); assert!((l.top(p.x, p.y) - b.z).abs() < 0.1, "{} is not flat: {} m", b.name, l.top(p.x, p.y)) } } let q = b.local(b.world(120., 900.)); assert!((q - vec2(120., 900.)).length() < 0.2) }
        for (lon, lat, wet) in [(119.9, 24.6, true), (121.9, 23.5, true), (118.9, 23.9, true), (120.5, 22.0, true), (120.7, 24.0, false), (119.3, 26.05, false), (120.3, 23.2, false)] { let p = at(lon, lat); assert_eq!(l.sea(p.x, p.y), wet, "{lon} {lat}") }
        let peak = (0..200).flat_map(|i| (0..400).map(move |j| (i, j))).map(|(i, j)| l.height(20000. + i as f32 * 400., -200000. + j as f32 * 700.)).fold(0., f32::max); assert!((3300. ..4190.).contains(&peak), "highest peak {peak}");
    }
}

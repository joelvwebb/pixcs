//! What stands in the towns of every map: landmarks at their true size, and the blocks that fill the middles. art/london.py (London, Windsor, Dover) and art/cities.py (everywhere else) draw the models; london.py writes their places and solid shapes into assets/london.json.
use crate::land::{country, h2, here, row, Base, City, WORLDS};
use macroquad::prelude::{vec2, Vec2, Vec3};
use std::{collections::HashMap, sync::{LazyLock, OnceLock}};

#[derive(serde::Deserialize, Clone)] pub struct Mark { map: usize, pub name: String, at: [f32; 2], pub turn: f32, /// How much longer than its model: bridges fit their river.
    pub long: f32, /// The one year in which it stood, or 0.
    year: u32, /// The height of its ground.
    #[serde(skip)] z: f32 }
/// For each square of 8 m the storeys of 4 m with something in them.
#[derive(serde::Deserialize)] struct Solid { x: i32, y: i32, w: i32, bits: Vec<u32>, /// Metres to a storey: 4, or more for what is taller than 128 m.
    tall: f32 }
#[derive(serde::Deserialize)] struct Table { marks: Vec<Mark>, /// Those that move to the nearest good ground: the maps are coarser than the world.
    loose: Vec<Mark>, far: HashMap<String, String>, solids: HashMap<String, Solid> }
static TABLE: LazyLock<Table> = LazyLock::new(|| serde_json::from_str(include_str!("../assets/london.json")).expect("london.json"));
/// One block of the street grid that `streets` in world.glsl paints: 108 m by 81, of which a lane takes 7 and 6.
const BLOCK: Vec2 = vec2(108., 81.);
/// No landmark is larger than this, squared: a seaside pier of 500 m.
const REACH: f32 = 302500.;
/// The nearest lane, for what drives and would stand inside a building.
pub fn lane(p: Vec2) -> Vec2 { if taken(p) { vec2((p.x / BLOCK.x).round() * BLOCK.x + 3.5, p.y) } else { p } }
/// The parks: middle and half size in metres. world.glsl gets the same list.
pub const GREENS: [[f32; 4]; 12] = [[-14400., 19580., 1230., 470.], [-13400., 22130., 700., 780.], [-12420., 19340., 330., 250.], [-11870., 19080., 400., 190.], [-12850., 18830., 260., 200.], [-13400., 16420., 640., 330.], [-2240., 16280., 480., 620.], [-5150., 22860., 850., 380.], [-23350., 16250., 520., 900.], [-21870., 12400., 1800., 1700.], [-26000., 8700., 1500., 1000.], [-43300., 15800., 1300., 900.]];
pub fn green(p: Vec2) -> bool { GREENS.iter().any(|g| { let q = (p - vec2(g[0], g[1])) / vec2(g[2], g[3]); let q = q * q; q.dot(q) < 1. }) }
impl Mark {
    fn loose_gap(&self, p: Vec2) -> f32 { Vec2::from(self.at).distance(p) }
    /// A place in the frame of its model.
    fn local(&self, p: Vec2) -> Vec2 { let q = Vec2::from_angle(-self.turn).rotate(p - Vec2::from(self.at)); vec2(q.x / self.long, q.y) }
    fn covers(&self, p: Vec2, by: f32) -> bool { let s = &TABLE.solids[&self.name]; let q = self.local(p); let (lo, n) = (vec2(s.x as f32, s.y as f32) * 8. - by, vec2(s.w as f32, (s.bits.len() as i32 / s.w) as f32) * 8. + 2. * by); let q = q - lo; q.x > 0. && q.y > 0. && q.x < n.x && q.y < n.y }
    /// Half its length and width, and its corners on the ground.
    fn half(&self) -> Vec2 { let s = &TABLE.solids[&self.name]; vec2(s.w as f32, (s.bits.len() as i32 / s.w) as f32) * 4. }
    fn afloat(&self) -> bool { matches!(self.name.as_str(), "pier" | "quay" | "brygge" | "montmichel" | "hooverdam" | "torii") }
    /// Its middle, the way it looks, half its length and width, and its height.
    pub fn shape(&self) -> (Vec3, f32, Vec2, f32) { (self.foot(), self.turn, self.half(), TABLE.solids[&self.name].bits.iter().map(|b| (32 - b.leading_zeros()) as f32 * TABLE.solids[&self.name].tall).fold(0., f32::max)) }
    pub fn foot(&self) -> Vec3 { Vec2::from(self.at).extend(self.z) }
    /// High enough that the ground does not come up through its lawns and pavements, not so high that the foundations show.
    fn stand(&self) -> f32 { let (land, at, d, h) = (country(), Vec2::from(self.at), Vec2::from_angle(self.turn), self.half()); let mid = land.height(at.x, at.y); if self.name.ends_with("bridge") || self.afloat() { 0. } else if matches!(self.name.as_str(), "docks" | "wharf") { mid.max(8.) } else { level(at, d * h.x, d.perp() * h.y) } }
}
/// Every landmark of this year.
pub fn marks() -> impl Iterator<Item = &'static Mark> { static M: [OnceLock<Vec<Mark>>; WORLDS.len()] = [const { OnceLock::new() }; WORLDS.len()]; let w = here(); M[row()].get_or_init(settle).iter().filter(move |m| m.year == 0 || m.year == w.year) }
/// Whether this is clear of runways, by a margin on either side, and of everything that somebody may be sent to bomb.
fn free(p: Vec2, by: f32) -> bool { let w = here(); let q = Base::near(p.extend(0.)).local(p.extend(0.)); (q.x.abs() > 500. + by || q.y.abs() > 2100. + by) && !w.depots.iter().chain(w.sites).any(|d| d.1.distance(p) < 230. + by) && !w.bridges.iter().any(|d| d.1.distance(p) < 230. + by) }
/// The landmarks of this map. Those outside London go to the nearest dry, fairly level and free place; piers go to where the water begins.
fn settle() -> Vec<Mark> {
    let (land, w) = (country(), here()); let mut all: Vec<Mark> = TABLE.marks.iter().filter(|m| m.map == w.map).cloned().collect(); let shore = |p: Vec2| land.look(p.x, p.y).2;
    for m in TABLE.loose.iter().filter(|m| m.map == w.map) {
        let mut m = m.clone(); let (at, half, dir) = (Vec2::from(m.at), m.half(), Vec2::from_angle(m.turn)); let good = |p: Vec2, level: f32| { let z: Vec<_> = [(0., 0.), (1., 1.), (1., -1.), (-1., 1.), (-1., -1.)].iter().map(|q| { let q = p + dir * half.x * q.0 + dir.perp() * half.y * q.1; land.look(q.x, q.y) }).collect(); z.iter().all(|z| z.2 > 20.) && z.iter().map(|z| z.0).fold(0., f32::max) - z.iter().map(|z| z.0).fold(9e9, f32::min) < level };
        let spot = if m.name == "montmichel" { (0..200).flat_map(|r| (0..36).map(move |i| at + Vec2::from_angle(i as f32 * 0.1745) * r as f32 * 50.)).find(|p| (0..12).all(|i| { let q = *p + Vec2::from_angle(i as f32 * 0.524) * 190.; shore(q) <= 0. }) && shore(*p) <= 0.) } else if m.afloat() { (0..900).flat_map(|i| (0..18).map(move |k| (k, if i % 2 == 0 { i / 2 } else { -(i + 1) / 2 }))).find_map(|(k, i)| { let a = m.turn + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.35 } else { -0.35 }; let d = Vec2::from_angle(a); let p = at + d * i as f32 * 12.; (shore(p) <= 0. && shore(p - d * 12.) > 0. && (1..9).all(|k| shore(p + d * k as f32 * 16.) <= 0.) && free(p, 0.) && all.iter().all(|o| o.name != m.name || o.loose_gap(p) > 130.)).then_some((p, a)) }).map(|(p, a)| { m.turn = a; p }) }
            else if matches!(m.name.as_str(), "rampart" | "walltower" | "mauer") { Some(at).filter(|p| good(*p, 30.) && free(*p, 0.)) }
            else { let round = |level: f32| (0..60).flat_map(|r| (0..(r * 5).max(1)).map(move |i| at + Vec2::from_angle(i as f32 / (r * 5).max(1) as f32 * std::f32::consts::TAU) * r as f32 * 45.)).find(|p| free(*p, half.max_element()) && good(*p, level) && all.iter().all(|o| o.loose_gap(*p) > (half.min_element() + o.half().min_element()) * 0.9)); round(7.).or_else(|| round(25.)) };
        if let Some(p) = spot { m.at = p.into(); all.push(m) }
    } for m in &mut all { m.z = m.stand() } all
}
/// The height to build at, for a floor that reaches this far either way.
fn level(at: Vec2, a: Vec2, b: Vec2) -> f32 { let land = country(); let z = |i: i32| { let p = at + a * ((i % 5 - 2) as f32 * 0.5) + b * ((i / 5 - 2) as f32 * 0.5); land.height(p.x, p.y) }; let (lo, hi) = (0..25).map(z).fold((f32::MAX, f32::MIN), |q, z| (q.0.min(z), q.1.max(z))); hi.min(lo + 4.6).max(z(12)) }
/// France and Belgium, on the Channel map.
pub fn gaul(p: Vec2) -> bool { if here().ost() || here().malta() { return false } if here().map == 6 { return p.x > -240000. && p.x < 45000. && p.y < 28000. } p.y < -126000. || p.x > 104000. && p.y < 8000. }
/// What fills the blocks of a town, by country: the middle, then the outskirts. Each name with the share of blocks up to and with it; the first of the outskirts is low enough to stand below an approach.
fn manner(c: &City, p: Vec2) -> [&'static [(&'static str, f32)]; 2] { let w = here(); match w.map {
    0 if c.at.x > -110000. => [if c.size > 3.6 { &[("glasstower", 0.09), ("condos", 0.24), ("shoprow", 0.62), ("walkups", 0.88), ("templeblock", 0.93), ("school", 1.)] } else { &[("condos", 0.06), ("shoprow", 0.6), ("walkups", 0.86), ("templeblock", 0.94), ("school", 1.)] }, &[("walkups", 0.42), ("shoprow", 0.68), ("plant", 0.84), ("school", 0.90), ("templeblock", 0.94), ("condos", 1.)]],
    0 => [&[("danwei", 0.38), ("shoprow", 0.76), ("condos", 0.84), ("glasstower", 0.88), ("school", 0.94), ("templeblock", 1.)], &[("danwei", 0.55), ("shoprow", 0.75), ("plant", 0.93), ("school", 1.)]],
    1 => [if c.size > 3.5 { &[("tubes", 0.48), ("villas", 0.72), ("bureau", 0.90), ("bazaar", 0.95), ("pagodayard", 1.)] } else { &[("tubes", 0.62), ("villas", 0.80), ("bureau", 0.88), ("bazaar", 0.94), ("pagodayard", 1.)] }, if p.y > 105000. { &[("tubes", 0.36), ("ktt", 0.74), ("works", 0.88), ("pagodayard", 1.)] } else { &[("tubes", 0.55), ("villas", 0.84), ("bazaar", 0.90), ("pagodayard", 1.)] }],
    2 if Base::near(p.extend(0.)).ours => [&[("quonsets", 0.55), ("stores", 0.70), ("bungalows", 0.88), ("copra", 1.)], &[("quonsets", 0.50), ("bungalows", 0.75), ("copra", 1.)]], 2 => [&[("stores", 0.55), ("bungalows", 0.88), ("copra", 1.)], &[("bungalows", 0.62), ("copra", 1.)]],
    5 if !w.modern() => [&[("hanok", 0.66), ("stores", 0.80), ("chambers", 0.90), ("school", 0.95), ("works", 1.)], &[("hanok", 0.82), ("bungalows", 0.90), ("works", 1.)]],
    5 if p.y > 82000. => [&[("khrush", 0.40), ("danwei", 0.68), ("stalinka", 0.88), ("condos", 0.95), ("school", 1.)], &[("hanok", 0.40), ("danwei", 0.76), ("plant", 0.92), ("school", 1.)]],
    5 => [if c.size > 3.6 { &[("glasstower", 0.10), ("condos", 0.55), ("shoprow", 0.76), ("walkups", 0.93), ("school", 1.)] } else { &[("condos", 0.38), ("shoprow", 0.66), ("walkups", 0.92), ("school", 1.)] }, &[("walkups", 0.34), ("condos", 0.70), ("plant", 0.88), ("school", 0.94), ("shoprow", 1.)]],
    7 => [if c.size > 6. { &[("glasstower", 0.12), ("motel", 0.36), ("stripmall", 0.74), ("condos", 0.86), ("school", 1.)] } else { &[("stripmall", 0.46), ("motel", 0.66), ("suburb", 0.94), ("school", 1.)] }, &[("suburb", 0.74), ("stripmall", 0.90), ("motel", 1.)]],
    8 | 14 => [if c.size > 6. { &[("ministry", 0.16), ("saddamflats", 0.52), ("oldtown", 0.78), ("mosqueblock", 0.86), ("villablock", 1.)] } else { &[("oldtown", 0.46), ("mosqueblock", 0.56), ("saddamflats", 0.76), ("villablock", 1.)] }, &[("villablock", 0.56), ("oldtown", 0.86), ("mosqueblock", 0.92), ("saddamflats", 1.)]],
    15 if crate::baltic::soviet(p) => [if c.size > 3.4 { &[("balstalin", 0.34), ("balkhrush", 0.78), ("kaserne", 0.92), ("balkombinat", 1.)] } else { &[("balkhrush", 0.44), ("balstalin", 0.58), ("svhus", 0.92), ("balkombinat", 1.)] }, &[("balkhrush", 0.46), ("svhus", 0.82), ("balkombinat", 1.)]],
    15 => [if c.size > 3.4 { &[("kaserne", 0.62), ("svkontor", 0.86), ("glasstower", 0.88), ("school", 0.94), ("svkirke", 1.)] } else { &[("svkontor", 0.36), ("svhus", 0.94), ("svkirke", 1.)] }, &[("svhus", 0.78), ("kaserne", 0.90), ("svkontor", 0.97), ("svkirke", 1.)]],
    // the front has been through every town from Voronezh to Kiev, and through some of them four times
    12 if c.size > 3.4 && c.name != "Moscow" => [if matches!(c.name, "Kharkov" | "Voronezh" | "Orel" | "Smolensk") { &[("trummer", 0.34), ("prospekt", 0.52), ("kupets", 0.90), ("tserkov", 0.94), ("zavod", 1.)] } else { &[("trummer", 0.12), ("prospekt", 0.30), ("kupets", 0.88), ("tserkov", 0.93), ("zavod", 1.)] }, &[("izbas", 0.72), ("kupets", 0.82), ("zavod", 0.96), ("tserkov", 1.)]],
    12 if c.size > 3.4 => [&[("prospekt", 0.50), ("kupets", 0.90), ("tserkov", 0.93), ("zavod", 1.)], &[("izbas", 0.46), ("prospekt", 0.66), ("zavod", 0.96), ("tserkov", 1.)]],
    12 => [&[("izbas", 0.46), ("kupets", 0.90), ("tserkov", 0.96), ("zavod", 1.)], &[("izbas", 0.94), ("tserkov", 0.98), ("zavod", 1.)]],
    13 if crate::malta::africa(p) => [if c.size > 3. { &[("medina", 0.44), ("palazzi", 0.80), ("mosqueblock", 0.88), ("stores", 1.)] } else { &[("medina", 0.78), ("mosqueblock", 0.90), ("palazzi", 1.)] }, &[("medina", 0.92), ("mosqueblock", 1.)]],
    13 if p.length() < 45000. => [&[("maltablock", 0.86), ("maltachurch", 0.91), ("rubble", 1.)], &[("maltablock", 0.80), ("rubble", 0.95), ("maltachurch", 1.)]],
    13 => [if c.size > 3. { &[("palazzi", 0.56), ("borgo", 0.88), ("chiesa", 0.94), ("rubble", 1.)] } else { &[("borgo", 0.74), ("palazzi", 0.90), ("chiesa", 1.)] }, &[("borgo", 0.90), ("chiesa", 0.94), ("works", 1.)]],
    11 => [if c.size > 3.4 { &[("trummer", 0.30), ("machiya", 0.76), ("chambers", 0.90), ("school", 0.95), ("works", 1.)] } else { &[("machiya", 0.80), ("chambers", 0.88), ("school", 0.95), ("works", 1.)] }, &[("machiya", 0.84), ("bungalows", 0.90), ("works", 1.)]],
    10 if c.at.x < -300000. => [&[("stores", 0.40), ("bungalows", 0.74), ("walkups", 0.90), ("school", 0.95), ("works", 1.)], &[("bungalows", 0.80), ("works", 1.)]], 10 => [&[("nordhus", 0.93), ("nordkirke", 1.)], &[("nordhus", 1.)]],
    4 | 16 if (if w.map == 4 { crate::arctic::soviet(p) } else { crate::bering::soviet(p) }) => [if c.size > 2.5 { &[("stalinka", 0.42), ("khrush", 0.90), ("kombinat", 1.)] } else { &[("khrush", 0.72), ("stalinka", 0.86), ("kombinat", 1.)] }, &[("khrush", 0.66), ("nordhus", 0.80), ("kombinat", 1.)]],
    4 | 16 => [if c.size > 1.8 { &[("nordkontor", 0.46), ("nordhus", 0.96), ("nordkirke", 1.)] } else { &[("nordhus", 0.80), ("nordkontor", 0.95), ("nordkirke", 1.)] }, &[("nordhus", 0.95), ("nordkirke", 1.)]],
    // 1985: what was built in the gaps, glass and flats in the west, slabs in the east
    6 if w.euro() && crate::europe::east(p) && !gaul(c.at) => [if c.size > 3.4 { &[("khrush", 0.34), ("stalinka", 0.52), ("kaserne", 0.86), ("school", 0.91), ("eglise", 0.94), ("works", 1.)] } else { &[("fachwerk", 0.52), ("kaserne", 0.74), ("khrush", 0.94), ("eglise", 1.)] }, &[("khrush", 0.46), ("fachwerk", 0.68), ("kaserne", 0.78), ("kombinat", 0.96), ("eglise", 1.)]],
    6 if w.euro() && c.at.x > 28000. && !gaul(c.at) => [if c.size > 3.4 { if c.name == "Frankfurt" { &[("glasstower", 0.16), ("offices", 0.36), ("kaserne", 0.82), ("condos", 0.90), ("eglise", 0.94), ("works", 1.)] } else { &[("glasstower", 0.02), ("offices", 0.20), ("kaserne", 0.78), ("condos", 0.88), ("eglise", 0.93), ("works", 1.)] } } else { &[("fachwerk", 0.58), ("kaserne", 0.86), ("offices", 0.94), ("eglise", 1.)] }, &[("fachwerk", 0.44), ("kaserne", 0.66), ("condos", 0.76), ("school", 0.82), ("works", 0.97), ("eglise", 1.)]],
    6 if c.at.x > 28000. && !gaul(c.at) => [if c.size > 3.4 { &[("trummer", 0.44), ("kaserne", 0.93), ("eglise", 0.97), ("works", 1.)] } else { &[("fachwerk", 0.66), ("kaserne", 0.82), ("trummer", 0.95), ("eglise", 1.)] }, &[("fachwerk", 0.52), ("trummer", 0.66), ("kaserne", 0.80), ("works", 0.96), ("eglise", 1.)]],
    _ if gaul(c.at) => [if c.size > 4.2 { &[("haussmann", 0.88), ("ilots", 0.97), ("eglise", 1.)] } else { &[("ilots", 0.70), ("haussmann", 0.94), ("eglise", 1.)] }, &[("ilots", 0.82), ("works", 0.96), ("eglise", 1.)]],
    _ => [&[("chambers", 0.44), ("squares", 0.70), ("offices", 0.80), ("mansions", 0.92), ("steeple", 0.97), ("works", 1.)], &[("squares", 0.52), ("chambers", 0.78), ("works", 0.96), ("steeple2", 1.)]] } }
/// The blocks of every town but London.
fn towns(all: &mut Blocks) {
    let (land, w) = (country(), here()); let marks: Vec<&Mark> = marks().collect(); for c in w.cities.iter().filter(|c| c.name != "London") { let r = if w.pac() { c.size * 430. } else { (c.size * 330.).min(3300.) }.max(600.);
        // the maps are coarse: a town whose middle lies in the sea or in a field is built round the nearest ground that will do
        let flat = |p: Vec2| { let z = [(0., 0.), (-50., -36.), (50., -36.), (50., 36.), (-50., 36.)].map(|q| land.look(p.x + q.0, p.y + q.1)); z.iter().all(|q| q.2 > 34. && (q.0 - z[0].0).abs() < 4.5) }; let near = |town: f32| (0..70).flat_map(|k| (0..(k * 5).max(1)).map(move |i| c.at + Vec2::from_angle(i as f32 / (k * 5).max(1) as f32 * std::f32::consts::TAU) * k as f32 * 90.)).find(|p| land.town(p.x, p.y) >= town && free(*p, 60.) && [(0., 0.), (108., 0.), (-108., 0.), (0., 81.), (0., -81.)].iter().filter(|q| flat(*p + vec2(q.0, q.1))).count() > 2);
        let (mid, least) = near(0.5).map(|p| (p, 0.5)).or_else(|| near(0.).map(|p| (p, 0.))).unwrap_or((c.at, 0.5)); let (lo, hi) = (((mid - r) / BLOCK).floor(), ((mid + r) / BLOCK).floor()); let marks: Vec<_> = marks.iter().filter(|m| Vec2::from(m.at).distance(mid) < r + 600.).collect();
        for x in lo.x as i32..=hi.x as i32 { for y in lo.y as i32..=hi.y as i32 { let b = vec2(x as f32, y as f32); let p = b * BLOCK + vec2(57.5, 43.5); let t = 1. - p.distance(mid) / r; if t <= 0. || h2(b + 3.) > 0.93 || h2(b + 113.) > (t * 1.6).min(0.74) || all.contains_key(&(x, y)) || land.town(p.x, p.y) < least || !free(p, 60.) { continue }
            if !flat(p) || marks.iter().any(|m| (0..25).any(|i| m.covers(p + vec2((i % 5 - 2) as f32 * 24., (i / 5 - 2) as f32 * 17.), 4.))) { continue }
            let [core, edge] = manner(c, p); let s = h2(b + 171.); let mut name = if t > 0.5 { core } else { edge }.iter().find(|n| s <= n.1).unwrap().0; let q = Base::near(p.extend(0.)).local(p.extend(0.)); if q.x.abs() < 900. && q.y.abs() < 8000. && matches!(name, "glasstower" | "condos" | "steeple" | "steeple2" | "eglise" | "works" | "plant") { name = edge[0].0 }
            all.insert((x, y), (name, p.extend(level(p, Vec2::X * 46., Vec2::Y * 33.)), 0.85 + h2(b + 57.) * 0.35)); } } }
}
type Blocks = HashMap<(i32, i32), (&'static str, Vec3, f32)>;
/// The large buildings that fill whole blocks in the middle of a town: what stands on each, where, and how high it is built.
pub fn blocks() -> &'static Blocks {
    static B: [OnceLock<Blocks>; WORLDS.len()] = [const { OnceLock::new() }; WORLDS.len()];
    B[row()].get_or_init(|| { let (land, mut all) = (country(), HashMap::new()); if here().map != 3 { towns(&mut all); return all } let [city, west, court, docks] = [vec2(-8500., 20300.), vec2(-12000., 20400.), vec2(-13200., 17900.), vec2(-3400., 18900.)];
        for x in -190..0 { for y in 170..310 { let b = vec2(x as f32, y as f32); let p = b * BLOCK + vec2(57.5, 43.5); let near = |a: Vec2, r: f32| 1. - p.distance(a) / r; let (c, w, k, d) = (near(city, 2600.), near(west, 3600.), near(court, 3200.), near(docks, 4200.)); let full = (c * 1.6).max(w * 1.5).max(k).max(d * 0.55); let (r, s) = (h2(b + 113.), h2(b + 171.));
            if h2(b + 3.) > 0.93 || r > full.min(0.92) || green(p) || [(0., 0.), (-50., -36.), (50., -36.), (50., 36.), (-50., 36.)].iter().any(|q| { let q = p + vec2(q.0, q.1); land.look(q.x, q.y).2 < 34. }) { continue }
            if TABLE.marks.iter().any(|m| m.year == 0 && { let (a, q) = ((Vec2::from(m.at) - p).abs(), |i: i32| p + vec2((i % 5 - 2) as f32 * 24., (i / 5 - 2) as f32 * 17.)); a.x < 60. && a.y < 46. || a.x.max(a.y) < 420. && (0..25).any(|i| m.covers(q(i), 4.)) }) { continue }
            let name = if c > 0. && c >= w { if s < 0.17 { "steeple" } else if s < 0.27 { "steeple2" } else if s < 0.62 { "chambers" } else { "offices" } } else if d > w.max(k) { if s < 0.45 { "works" } else { "chambers" } } else if w > 0.35 { if s < 0.04 { "steeple" } else if s < 0.40 { "offices" } else if s < 0.72 { "chambers" } else { "squares" } } else if s < 0.40 { "mansions" } else if s < 0.70 { "squares" } else if s < 0.74 { "steeple2" } else { "chambers" };
            all.insert((x, y), (name, p.extend(level(p, Vec2::X * 46., Vec2::Y * 33.)), 0.85 + h2(b + 57.) * 0.35)); } } towns(&mut all); all })
}
/// The same block with a few faces, for beyond four and a half kilometres.
pub fn far(name: &str) -> &'static str { &TABLE.far[name] }
/// Whether something larger than a house stands on this spot, so that no house can.
pub fn taken(p: Vec2) -> bool { let b = (p / BLOCK).floor(); blocks().contains_key(&(b.x as i32, b.y as i32)) || marks().any(|m| p.distance_squared(m.at.into()) < REACH && m.covers(p, 10.)) }
/// Whether an aircraft here has flown into a building. Between the towers of Tower Bridge there is room.
pub fn hit(p: Vec3) -> bool {
    if p.z > if here().sand() { 2100. } else { 460. } { return false } let at = p.truncate(); let full = |name: &str, q: Vec2, z: f32| { let s = &TABLE.solids[name]; let (i, j) = ((q.x / 8.).floor() as i32 - s.x, (q.y / 8.).floor() as i32 - s.y); z >= 0. && i >= 0 && j >= 0 && i < s.w && s.bits.get((j * s.w + i) as usize).is_some_and(|b| b.checked_shr((z / s.tall) as u32).unwrap_or(0) & 1 == 1) };
    if marks().any(|m| at.distance_squared(m.at.into()) < REACH && full(&m.name, m.local(at), p.z - m.foot().z)) { return true }
    let b = (at / BLOCK).floor(); blocks().get(&(b.x as i32, b.y as i32)).is_some_and(|(n, q, k)| full(n, at - q.truncate(), (p.z - q.z) / k))
}
#[cfg(test)]
mod tests {
    use super::*;
    /// In every war each landmark found its place near where it belongs, no town is without its own buildings, and nothing stands on a runway, in the water, or over a target.
    #[test] fn every_town_has_its_buildings() { let mut all = 0; for w in &crate::land::WORLDS { crate::land::go(w.id); let l = country(); let mut bad = vec![]; let wanted = TABLE.loose.iter().filter(|m| m.map == w.map && (m.year == 0 || m.year == w.year)).count(); let got = marks().filter(|m| TABLE.loose.iter().any(|o| o.map == w.map && o.name == m.name)).count();
        for o in TABLE.loose.iter().filter(|m| m.map == w.map && (m.year == 0 || m.year == w.year)) { let d = marks().filter(|m| m.name == o.name).map(|m| Vec2::from(m.at).distance(o.at.into())).fold(f32::MAX, f32::min); if d > if w.pac() || matches!(o.name.as_str(), "montmichel" | "brygge") { 6000. } else { 2700. } && !matches!(o.name.as_str(), "rampart" | "walltower" | "mauer") { bad.push(format!("{} moved {d:.0} m from {:?}", o.name, o.at)) } }
        for m in marks() { let p = Vec2::from(m.at); if !m.name.ends_with("bridge") && !m.afloat() && l.sea(p.x, p.y) { bad.push(format!("{} in the water", m.name)) } }
        let b = blocks(); for ((x, y), (n, p, _)) in b { if l.sea(p.x, p.y) || crate::land::Land::paved(*p) { bad.push(format!("{n} at {x} {y}")) } }
        for c in w.cities { let n = b.values().filter(|q| q.1.truncate().distance(c.at) < c.size * 430. + 6500.).count(); if n < 3 { bad.push(format!("{} has {n} blocks", c.name)) } }
        println!("{}: {} blocks, {got} of {wanted} landmarks; {bad:#?}", w.id, b.len()); all += bad.len() } assert_eq!(all, 0) }
    #[test] fn every_landmark_has_a_model() { let all: serde_json::Value = serde_json::from_str(include_str!("../assets/models.json")).unwrap(); let gone: Vec<_> = TABLE.marks.iter().chain(&TABLE.loose).map(|m| &m.name).chain(TABLE.far.keys()).chain(TABLE.far.values()).filter(|n| all["models"].get(n.as_str()).is_none()).collect(); assert!(gone.is_empty(), "{gone:?}") }
    /// Landmarks stand on dry land, bridges reach both banks, and Tower Bridge can be flown through but not flown into.
    #[test] fn london_stands_where_it_should() {
        crate::land::go("britain40"); let l = country(); let find = |n: &str| marks().find(|m| m.name == n).unwrap(); let mut bad = vec![];
        for m in marks() { let at = Vec2::from(m.at); let along = Vec2::from_angle(m.turn); if m.name.ends_with("bridge") { let half = 125. * m.long + 8.; if !l.sea(at.x, at.y) || [-1., 1.].iter().any(|s| { let p = at + along * *s * half; l.sea(p.x, p.y) }) { bad.push(format!("{} at {at}", m.name)) } } else if !m.afloat() && l.sea(at.x, at.y) { bad.push(format!("{} at {at} is in the water", m.name)) } } assert!(bad.is_empty(), "{bad:#?}");
        let t = find("towerbridge"); let at = |x: f32, z: f32| (Vec2::from(t.at) + Vec2::from_angle(t.turn) * x).extend(z); assert!(!hit(at(0., 26.)), "no way through"); assert!(hit(at(0., 44.)) && (0..20).any(|i| hit(at(60. - 2. * i as f32, 30.))) && hit(at(0., 8.5)), "it is not solid"); assert!(!hit(at(0., 90.)));
        let p = find("parliament"); let clock = Vec2::from(p.at) + Vec2::from_angle(p.turn).rotate(vec2(126., 34.)); assert!(hit(clock.extend(p.foot().z + 40.)) && !hit(clock.extend(p.foot().z + 130.)));
        let b = blocks(); println!("{} blocks, {} landmarks", b.len(), marks().count()); assert!(b.len() > 400 && b.values().all(|(_, p, _)| !l.sea(p.x, p.y))); let (_, p, _) = b.values().find(|b| b.0 == "chambers").unwrap(); assert!(taken(p.truncate()));
        crate::land::go("normandy44"); assert!(marks().all(|m| m.name != "crystal")); crate::land::go("taiwan"); assert!(marks().all(|m| m.name != "parliament") && !hit(vec2(-7673., 19410.).extend(20.)));
    }
}

//! Pages from the first screen that are not about a war: the logbook, the flight school, the player's own missions and their editor.
use crate::{land::{here, World}, honours::{self, Feat, Ink, Medal, Shape}, log::{self, Log}, made::{Made, Thing, What, WHATS}, merge, pilot, room::{button, plate, shade}, school::LESSONS, sim::{self, AIR}, view::{View, AMBER, GREEN, PALE, RED}};
use macroquad::prelude::*;
use std::path::PathBuf;
fn c(v: u32) -> Color { Color::from_hex(v) }
const WARM: Color = Color::new(1., 0.75, 0.28, 0.12); const PICKED: Color = Color::new(1., 0.75, 0.28, 0.26); const DIM: Color = Color::new(0.45, 0.46, 0.46, 1.);
fn row(r: Rect, on: bool, mouse: Vec2) { if on { draw_rectangle(r.x, r.y, r.w, r.h, PICKED) } else if r.contains(mouse) { draw_rectangle(r.x, r.y, r.w, r.h, WARM) } }
/// As much of a text as there is room for.
fn cut(v: &View, s: &str, w: f32) -> String { if v.width(s) <= w { return s.into() } let mut s = s.to_string(); while v.width(&s) > w - 8. { s.pop(); } s + ".." }
/// The first line of a long list to show, so that the chosen one is in view.
fn first(pick: usize, all: usize, most: usize) -> usize { pick.saturating_sub(most / 2).min(all.saturating_sub(most)) }
fn star(x: f32, y: f32, on: bool) { let p = |i: i32| { let a = i as f32 * 0.628 - 1.571; vec2(x, y) + vec2(a.cos(), a.sin()) * if i % 2 == 0 { 4.6 } else { 1.9 } }; for i in 0..10 { draw_triangle(vec2(x, y), p(i), p(i + 1), if on { AMBER } else { c(0x55575d) }) } }
fn stars(x: f32, y: f32, n: usize) { for i in 0..3 { star(x + i as f32 * 10., y, i < n) } }
fn name_of(war: &str) -> &'static str { crate::land::WORLDS.iter().find(|w| w.id == war).map_or("", |w| w.name) }
/// The buttons along the foot of a page. Seven fit.
pub fn foot(i: usize) -> Rect { Rect::new(36. + i as f32 * 82., 326., 78., 15.) }
fn buttons(v: &View, names: &[&str], mouse: Vec2) { for (i, s) in names.iter().enumerate().filter(|s| !s.1.is_empty()) { let r = foot(i); button(v, r.x, r.y, r.w, s, mouse) } }

pub const TABS: [&str; 5] = ["Flights", "Aircraft", "Medals", "Feats", "Nations"];
pub fn book_tab(i: usize) -> Rect { Rect::new(318. + i as f32 * 60., 48., 57., 15.) }
/// How many things a page of the book has to choose from.
pub fn book_len(book: &Log, kit: usize, tab: usize) -> usize { match tab { 0 => book.diary.len(), 1 => book.craft.len(), 2 => honours::medals(book, pilot::KITS[kit].id).len(), 3 => honours::feats(book).len(), _ => honours::national(book).len() } }
/// Where medal or feat `i` hangs.
pub fn book_cell(tab: usize, i: usize) -> Rect { let (n, w, h) = if tab == 3 { (7, 42., 30.) } else { (9, 32.6, 26.) }; Rect::new(319.5 + (i % n) as f32 * w, 84. + (i / n) as f32 * h, w - 1., h - 1.) }
const FLIGHTS: usize = 17;
/// Where line `i` of the list stands, and which flight that is: the newest comes first.
pub fn book_row(i: usize) -> Rect { Rect::new(318., 68. + i as f32 * 11., 296., 11.) }
pub fn book_at(pick: usize, all: usize, i: usize) -> Option<usize> { let n = first(pick, all, FLIGHTS) + i; (i < FLIGHTS && n < all).then_some(n) }
pub fn logbook(v: &View, look: &pilot::Look, book: &Log, tab: usize, pick: usize, mouse: Vec2) {
    shade(v, "Pilot's logbook"); let kit = pilot::KITS[look.kit].id; let ranks = honours::ranks(kit); let merit = book.merit(); let rank = log::rank(merit); v.panel(36., 48., 270., 264., pilot::KITS[look.kit].name); plate(v, look, book, 46., 72., 1.);
    v.text(ranks[rank], 162., 70., AMBER); if let Some(m) = log::MERIT.get(rank + 1) { let t = (merit - log::MERIT[rank]) as f32 / (m - log::MERIT[rank]) as f32; draw_rectangle(162., 82., 134., 4., c(0x14161d)); draw_rectangle(162., 82., (134. * t).round(), 4., AMBER); v.text(&format!("{} in {} points", ranks[rank + 1], m - merit), 162., 90., PALE) }
    let mut y = 108.; let hours = |m: f32| format!("{}:{:02}", m as u32 / 60, m as u32 % 60); for (a, n) in [("Hours", hours(book.minutes)), ("Flights", book.flights.to_string()), ("Ended well", book.won.to_string()), ("Aircraft shot down", book.jets.to_string()), ("Ground targets", book.ground.to_string()), ("Landings", book.landings.to_string()), ("Carrier traps", book.traps.to_string()), ("Aircraft lost", book.lost.to_string()), ("Lessons passed", format!("{} of {}", book.lessons(), LESSONS.len()))] { v.text(a, 162., y, PALE); v.right(&n, 296., y, GREEN); y += 11. }
    let worn: Vec<_> = honours::medals(book, kit).into_iter().filter(Medal::got).collect(); for (i, m) in worn.iter().take(36).enumerate() { ribbon(46. + (i % 9) as f32 * 28., 240. + (i / 9) as f32 * 11., m.ink, 1.); if m.star { star(57.5 + (i % 9) as f32 * 28., 244. + (i / 9) as f32 * 11., true) } } if worn.is_empty() { v.wrap("No medals yet. The pages on the right say what they are given for.", 46., 242., 250., PALE); } v.wrap("The uniform chosen under Your pilot decides which country's ranks and medals you see.", 46., 288., 250., DIM);
    v.panel(316., 66., 300., 246., ""); draw_rectangle(316., 66., 300., 15., c(0x33353b)); for (i, s) in TABS.iter().enumerate() { let r = book_tab(i); draw_rectangle(r.x, r.y, r.w, r.h, c(0x191c23)); row(r, i == tab, mouse); v.mid(s, r.x + r.w / 2., r.y + 4., if i == tab { AMBER } else { PALE }) }
    match tab {
        0 => { let n = book.diary.len(); for i in 0..FLIGHTS { let Some(k) = book_at(pick, n, i) else { break }; let (e, r) = (&book.diary[n - 1 - k], book_row(i)); row(r, k == pick, mouse); let y = r.y + 2.; v.text(&log::date(e.day), 322., y, PALE); v.text(&cut(v, &e.make, 84.), 380., y, PALE); v.text(&cut(v, &e.task, 104.), 468., y, PALE); v.right(&if e.won { e.score.to_string() } else { "Lost".into() }, 610., y, if e.won { GREEN } else { RED }) }
            if let Some(e) = n.checked_sub(1 + pick).map(|k| &book.diary[k]) { draw_rectangle(320., 260., 292., 1., DIM); let y = v.wrap(&format!("{}. {} minutes, {} shot down, {} ground targets{}.", name_of(&e.war), e.minutes.ceil(), e.jets, e.ground, if e.landing.is_empty() { String::new() } else { format!(", {} landing", e.landing.to_lowercase()) }), 322., 265., 286., PALE); v.wrap(&e.end, 322., y + 1., 286., AMBER); } else { v.wrap("Your flights will stand here, the newest first. The book keeps the last sixty.", 322., 74., 286., PALE); } }
        1 => { let mut w: Vec<_> = book.craft.iter().collect(); w.sort_by(|a, b| b.1.minutes.total_cmp(&a.1.minutes)); let cols = [("Flights", 456.), ("Hours", 502.), ("Air", 540.), ("Ground", 610.)]; for (s, x) in cols { v.right(s, x, 70., AMBER) } v.text("Since version 2.1", 322., 70., AMBER); for i in 0..20 { let Some(k) = Some(first(pick, w.len(), 20) + i).filter(|k| *k < w.len()) else { break }; let y = 84. + i as f32 * 11.; let (name, a) = w[k]; v.text(&cut(v, name, 100.), 322., y, PALE); for (s, (_, x)) in [a.flights.to_string(), hours(a.minutes), a.jets.to_string(), a.ground.to_string()].iter().zip(cols) { v.right(s, x, y, GREEN) } } }
        2 => { let all = honours::medals(book, kit); v.text(&format!("{} of {} awarded", worn.len(), all.len()), 322., 71., AMBER); for (i, m) in all.iter().enumerate() { let q = book_cell(tab, i); row(q, i == pick, mouse); medal(q.x + (q.w - 23.) / 2., q.y + 1.5, m, 1.) } if let Some(m) = all.get(pick) { draw_rectangle(320., 246., 292., 1., DIM); medal(324., 252., m, 2.); told(v, m.name, "", &m.what, if m.got() { "Awarded.".into() } else { format!("{} of {}", m.have.min(m.need), m.need) }, m.got()) } }
        _ => { let all = if tab == 3 { honours::feats(book) } else { honours::national(book) }; v.text(&format!("{} of {} earned", all.iter().filter(|f| f.grade() > 0).count(), all.len()), 322., 71., AMBER); if tab == 3 { v.right(&format!("{} gold", all.iter().filter(|f| f.grade() == 3).count()), 610., 71., AMBER) } for (i, f) in all.iter().enumerate() { let q = book_cell(tab, i); row(q, i == pick, mouse); badge(q.center(), f, 1.) } if let Some(f) = all.get(pick) { let g = f.grade(); draw_rectangle(320., 246., 292., 1., DIM); badge(vec2(346., 276.), f, 2.); let end = match (g, f.of) { (3, "") => format!("Gold. {} so far", f.have), (3, _) => "Yours.".into(), (0, _) => format!("{} of {}", f.have, f.steps[0]), _ => format!("{}, {} of {} for {}", ["", "Bronze", "Silver"][g], f.have, f.steps[g], honours::GRADES[g + 1]) }; told(v, f.name, f.of, f.what, end, g > 0) } }
    }
    buttons(v, &["Esc  Back"], mouse); v.text("Left and right turn the page, up and down or the mouse go through it", 130., 330., PALE)
}
/// What the chosen medal or feat is, whose, what for, and how far the pilot has come.
fn told(v: &View, name: &str, of: &str, what: &str, end: String, got: bool) { v.text(name, 384., 252., if got { AMBER } else { PALE }); let mut y = 263.; if !of.is_empty() { v.text(of, 384., y, DIM); y += 11. } y = v.wrap(what, 384., y, 226., PALE); v.text(&end, 384., y + 2., if got { GREEN } else { DIM }) }
const METALS: [u32; 3] = [0xb0743c, 0xb9bdc0, 0xe0b848];
/// A medal under its ribbon, `k` times as large as on a chest. One that is still to be won hangs in the dark.
fn medal(x: f32, y: f32, m: &Medal, k: f32) {
    let ink: Ink = m.ink; ribbon(x, y, ink, k); let (o, r) = (vec2(x + 11.5 * k, y + 15.5 * k), 6. * k); let (edge, metal) = (c(0x14161d), c(METALS[m.metal])); let shine = c([0xd49a5c, 0xe4e6e4, 0xf8de88][m.metal]); draw_rectangle(o.x - k, y + 8. * k, 2. * k, 3. * k, metal);
    let spikes = |n: i32, r: f32, inner: f32, c: Color| { let p = |i: i32| { let a = i as f32 * std::f32::consts::PI / n as f32 - 1.5708; o + Vec2::from_angle(a) * if i % 2 == 0 { r } else { inner } }; for i in 0..2 * n { draw_triangle(o, p(i), p(i + 1), c) } };
    match m.shape {
        Shape::Star => { spikes(5, r + k * 1.6, r * 0.62, edge); spikes(5, r + k * 0.4, r * 0.5, metal); draw_circle(o.x, o.y, r * 0.3, c(ink[0])) }
        Shape::Cross => { for (grow, c) in [(k * 0.7, edge), (0., metal)] { for i in 0..4 { let d = Vec2::from_angle(i as f32 * 1.5708); let (a, w) = (o + d * (r + grow), d.perp() * (r * 0.62 + grow)); draw_triangle(o - d * r * 0.2, a + w, a - w, c) } } draw_circle(o.x, o.y, r * 0.34, c(ink[0])) }
        Shape::Wings => { for s in [-1., 1.] { draw_triangle(o + vec2(0., -r * 0.5), o + vec2(0., r * 0.4), o + vec2(s * r * 1.9, -r * 0.55), edge); draw_triangle(o + vec2(0., -r * 0.3), o + vec2(0., r * 0.25), o + vec2(s * r * 1.6, -r * 0.42), metal) } draw_circle(o.x, o.y, r * 0.5, edge); draw_circle(o.x, o.y, r * 0.36, shine) }
        Shape::Heart => { for (g, c) in [(k * 0.7, edge), (0., metal), (-k * 1.2, c(0x6a2f86))] { let q = r * 0.52 + g; for s in [-1., 1.] { draw_circle(o.x + s * r * 0.45, o.y - r * 0.3, q, c) } draw_triangle(o + vec2(-r * 0.92 - g, -r * 0.1), o + vec2(r * 0.92 + g, -r * 0.1), o + vec2(0., r + g), c) } }
        Shape::Disc => { draw_circle(o.x, o.y, r + k * 0.6, edge); draw_circle(o.x, o.y, r - k * 0.2, metal); draw_circle(o.x, o.y, r * 0.66, shine); spikes(5, r * 0.55, r * 0.24, metal) }
    }
    if m.star { let at = vec2(x + 11.5 * k, y + 4. * k); star(at.x, at.y, true) } if !m.got() { draw_rectangle(x - 2. * k, y - k, 27. * k, 25. * k, Color::new(0.16, 0.17, 0.19, 0.78)) }
}
/// A round badge in bronze, silver or gold with a picture of what it is for, in a ring of the colours of its air force if it belongs to one.
fn badge(o: Vec2, f: &Feat, k: f32) {
    let g = f.grade(); let (face, ink) = if g == 0 { (c(0x2a2c32), c(0x5c5f66)) } else { (c(METALS[g - 1]), c(0x2a1c14)) }; draw_circle(o.x, o.y, 11.5 * k, c(0x14161d)); if let Some(q) = f.ink { let dim = |v: u32| { let v = c(v); let t = if g == 0 { 0.4 } else { 1. }; Color::new(v.r * t, v.g * t, v.b * t, 1.) }; draw_circle(o.x, o.y, 11. * k, dim(q[0])); draw_circle(o.x, o.y, 9.8 * k, dim(q[1])) } draw_circle(o.x, o.y, if f.ink.is_some() { 8.6 } else { 10.6 } * k, face);
    for (j, r) in f.icon.split('|').enumerate() { for (i, _) in r.bytes().enumerate().filter(|b| b.1 == b'#') { draw_rectangle(o.x + (i as f32 - 4.5) * k, o.y + (j as f32 - 4.5) * k, k, k, ink) } }
}
/// A ribbon as it is worn over the pocket: stripes that mirror each other about the middle.
fn ribbon(x: f32, y: f32, ink: [u32; 4], k: f32) { draw_rectangle(x - 1., y - 1., 23. * k + 2., 8. * k + 2., c(0x14161d)); let w = [4., 4., 3., 1.]; let mut at = 0.; for i in 0..4 { draw_rectangle(x + at * k, y, (23. - 2. * at) * k, 8. * k, c(ink[i])); at += w[i] } draw_rectangle(x, y + 7. * k, 23. * k, k, Color::new(0., 0., 0., 0.2)) }

pub fn lesson_row(i: usize) -> Rect { Rect::new(38., 66. + i as f32 * 19. + if LESSONS[i].hard { 18. } else { 0. }, 206., 18.) }
pub fn school(v: &View, book: &Log, pick: usize, mouse: Vec2) {
    shade(v, "Flight school"); v.panel(36., 48., 210., 264., "Basics"); let mut hard = false; for (i, l) in LESSONS.iter().enumerate() { let r = lesson_row(i); if l.hard && !hard { hard = true; draw_rectangle(36., r.y - 15., 210., 13., c(0x191c23)); v.text("Advanced", 42., r.y - 12., AMBER) } row(r, i == pick, mouse); v.text(l.name, r.x + 6., r.y + 5., if i == pick { AMBER } else { PALE }); stars(r.right() - 28., r.y + 9., book.stars(l.name)) }
    let l = &LESSONS[pick]; v.panel(258., 48., 358., 264., l.name); v.text(&format!("{}, {}", AIR[l.make].name, name_of(l.war)), 268., 70., GREEN); let mut y = 90.; for s in l.text.split('|') { y = v.wrap(s, 268., y, 338., PALE) + 6. }
    y = v.wrap("The line at the top of the screen says what to do next. The bar has a number for each step. You can take all the time you need: only a very slow lesson costs a few points.", 268., y + 6., 338., PALE) + 12.; let best = book.best.get(&format!("School: {}", l.name)); v.text(&best.map_or("Not passed yet".into(), |n| format!("Your best: {n} of 100")), 268., y, AMBER); if best.is_some() { stars(400., y + 4., book.stars(l.name)) } v.text("One star for passing, two from 70, three from 90", 268., y + 14., DIM);
    v.text(&format!("{} of {} lessons passed", book.lessons(), LESSONS.len()), 268., 298., GREEN); buttons(v, &["Enter  Start", "Esc  Back"], mouse)
}

/// The missions to choose from: the player's own with their files, then those that came with the game.
pub struct Shelf { pub list: Vec<(Option<PathBuf>, Made)>, pub bad: usize, pub pick: usize, /// Asked whether to throw the chosen one away.
    pub sure: bool }
const SHOWN: usize = 17;
impl Shelf {
    pub fn read(dir: Option<PathBuf>, pick: usize) -> Shelf { let (own, bad) = dir.map_or((vec![], 0), |d| crate::made::all(&d)); let list: Vec<_> = own.into_iter().map(|(p, m)| (Some(p), m)).chain(crate::made::samples().into_iter().map(|m| (None, m))).collect(); let pick = pick.min(list.len() - 1); Shelf { list, bad, pick, sure: false } }
    pub fn row(i: usize) -> Rect { Rect::new(38., 65. + i as f32 * 14., 226., 14.) }
    pub fn at(&self, i: usize) -> Option<usize> { let n = first(self.pick, self.list.len(), SHOWN) + i; (i < SHOWN && n < self.list.len()).then_some(n) }
    pub fn show(&self, v: &View, book: &Log, note: &str, mouse: Vec2) {
        shade(v, "Own missions"); v.panel(36., 48., 230., 264., "Yours first, then the examples"); for i in 0..SHOWN { let Some(k) = self.at(i) else { break }; let ((p, m), r) = (&self.list[k], Shelf::row(i)); row(r, k == self.pick, mouse); v.text(&m.name, r.x + 6., r.y + 3., if k == self.pick { AMBER } else { PALE }); if let Some(n) = book.best.get(&format!("Own: {}", m.name)) { v.right(&n.to_string(), r.right() - 6., r.y + 3., GREEN) } else if p.is_none() { v.right("Example", r.right() - 6., r.y + 3., DIM) } }
        let (p, m) = &self.list[self.pick]; v.panel(278., 48., 338., 264., &m.name); v.text(name_of(&m.war), 288., 70., GREEN); v.right(&m.make, 606., 70., GREEN); let y = v.wrap(if m.text.is_empty() { "No briefing." } else { &m.text }, 288., 86., 318., PALE) + 8.; let me = crate::sim::is_red(m.make());
        let mut y = y; for (title, own) in [("Against you", false), ("On your side", true)] { let s: Vec<String> = m.things.iter().filter(|t| (t.red == me) == own).map(|t| format!("{}{}{}", if t.goal { "*" } else { "" }, t.what.name(t.red, me).to_lowercase().replace(' ', "_"), if t.n > 1 { format!("_x{}", t.n) } else { String::new() })).collect(); if s.is_empty() { continue } v.text(title, 288., y, AMBER); y = v.wrap(&s.join(", "), 288., y + 11., 318., PALE) + 6. } if m.things.iter().any(|t| t.goal) { v.wrap("* is what it is about: destroy the enemy's, keep your own.", 288., y, 318., DIM); }
        let s = if !note.is_empty() { note.to_string() } else if self.bad > 0 { format!("{} files in the missions folder could not be used.", self.bad) } else { "Copy puts a mission in the clipboard as text. Send it to a friend, who copies it and presses Paste here.".into() }; v.wrap(&s, 288., 288., 318., if note.is_empty() { DIM } else { AMBER });
        buttons(v, &["Enter  Fly", if p.is_some() { "E  Edit" } else { "E  Edit a copy" }, "N  New", "C  Copy", "V  Paste", if p.is_some() { "Del  Delete" } else { "" }, "Esc  Back"], mouse); if self.sure { crate::room::ask(v, "Delete this mission?", &format!("{} is removed from this computer. This cannot be undone.", m.name), &["Enter  Delete", "Esc  Keep it"], mouse) }
    }
}

/// What the next click on the map does.
#[derive(Clone, Copy, PartialEq)]
pub enum Hand { Free, Place(What), To(usize), Start }
/// The editor with the mission on it.
pub struct Desk { pub made: Made, pub path: Option<PathBuf>, pub row: usize, /// The palette shows the player's own side.
    pub ours: bool, pub hand: Hand, pub pick: Option<usize>, pub map: (Vec2, f32) }
pub const CHART: (f32, f32, f32, f32) = (214., 40., 418., 262.);
pub const LINES: [&str; 8] = ["Name", "Briefing", "Country", "Aircraft", "Start", "Weapons", "Time", "Weather"];
pub fn line_row(i: usize) -> Rect { Rect::new(8., 41. + i as f32 * 12., 196., 12.) }
pub fn side_tab(i: usize) -> Rect { Rect::new(8. + i as f32 * 98., 142., 98., 13.) }
pub fn tool_row(i: usize) -> Rect { Rect::new(8. + (i % 2) as f32 * 98., 157. + (i / 2) as f32 * 11., 98., 11.) }
pub fn part_row(i: usize) -> Rect { Rect::new(8., 266. + i as f32 * 12., 196., 12.) }
impl Desk {
    pub fn new(made: Made, path: Option<PathBuf>) -> Desk { let w = crate::room::whole(); let mid = if made.things.is_empty() { w } else { let n = made.things.len() as f32; (made.things.iter().map(|t| t.at()).sum::<Vec2>() / n, 500.) }; Desk { made, path, row: 0, ours: false, hand: Hand::Free, pick: None, map: mid } }
    pub fn red(&self) -> bool { crate::sim::is_red(self.made.make()) }
    /// The side whose things the palette offers.
    fn side(&self) -> bool { self.red() == self.ours }
    pub fn tools(&self) -> Vec<What> { WHATS.into_iter().filter(|w| w.fits(self.side())).collect() }
    /// The empty country with the player where the flight begins, to draw the chart from.
    pub fn stage(&self) -> sim::Fight { let make = self.made.make(); let mut f = Made { things: vec![], ..self.made.clone() }.fight(1, [0; crate::sim::SLOTS], 1).flying(make); f.room = true; f }
    /// Turn line `row` one further. Tells the country to go to, if that was the line.
    pub fn turn(&mut self, by: i32, times: usize) -> Result<Option<&'static str>, String> {
        let m = &mut self.made; let on = |n: usize, all: usize| (n as i32 + by).rem_euclid(all as i32) as usize; let make = m.make();
        match self.row {
            2 => { if !m.things.is_empty() || m.air.is_some() { return Err("Another country needs an empty map. Remove everything first, or make a new mission.".into()) } let w = &crate::land::wars()[on(crate::land::wars().iter().position(|w| w.id == m.war).unwrap_or(0), crate::land::wars().len())]; (m.war, m.make, m.start, m.load) = (w.id.into(), AIR[w.crews[0][0]].name.into(), 0, 0); return Ok(Some(w.id)) }
            3 => { let all = crews(m.world()); let red = crate::sim::is_red(make); let at = all.iter().position(|k| *k == make).unwrap_or(0); let k = all[on(at, all.len())]; (m.make, m.load) = (AIR[k].name.into(), 0); if crate::sim::is_red(k) != red { m.start = sim::starts(k).start } else if !sim::starts(k).contains(&m.start) { m.start = sim::starts(k).start } }
            4 => { let r = sim::starts(make); let n = r.len() + 1; let at = if m.air.is_some() { n - 1 } else { m.start.clamp(r.start, r.end - 1) - r.start }; let k = on(at, n); if k == n - 1 { let p = self.map.0; m.air = Some((p.x as i32, p.y as i32)); self.hand = Hand::Start } else { (m.air, m.start) = (None, r.start + k); self.hand = Hand::Free } }
            5 => m.load = on(m.load, sim::loads(make).len() + 1), 6 => m.time = on(m.time, times), 7 => m.weather = on(m.weather, crate::made::WEATHERS), _ => {}
        } Ok(None)
    }
    /// A click on the map at this place, `near` the thing under the mouse.
    pub fn click(&mut self, p: Vec2, near: Option<usize>) -> Result<(), String> {
        let snap = |w: What, p: Vec2| if w.flies() { p } else if w.floats() { crate::war::wet(p) } else { crate::war::dry(p) }; let whole = |p: Vec2| (p.x as i32, p.y as i32);
        let w = here(); if (p - w.mid).abs().max_element() >= w.edge { return Err("That is off the map.".into()) }
        match self.hand {
            Hand::Free => self.pick = near, Hand::Start => { self.made.air = Some(whole(p)); self.hand = Hand::Free } Hand::To(i) => { let t = &mut self.made.things[i]; t.to = Some(whole(snap(t.what, p))); self.hand = Hand::Free }
            Hand::Place(what) => { let n = if matches!(what, What::Battery | What::Radar | What::Bridge) { 1 } else { 2 }; if !self.made.room(what, n) { return Err("There is no room for more.".into()) } let q = snap(what, p); if !what.flies() && crate::land::country().sea(q.x, q.y) != what.floats() { return Err(if what.floats() { "There is no water near enough." } else { "There is no land near enough." }.into()) } let q = whole(q); let red = self.side(); self.made.things.push(Thing { what, red, n, x: q.0, y: q.1, to: None, goal: false, make: String::new() }); let i = self.made.things.len() - 1; self.pick = Some(i); if what.moves() { self.hand = Hand::To(i) } }
        } Ok(())
    }
    /// The lines about the chosen thing: how many, what it is for, which aircraft, where to.
    pub fn parts(&self) -> Vec<(&'static str, String)> {
        let Some(t) = self.pick.and_then(|i| self.made.things.get(i)) else { return vec![] }; let enemy = t.red != self.red(); let mut v = vec![("How many", t.n.to_string()), (if enemy { "Must be destroyed" } else { "Must not be lost" }, if t.goal { "Yes" } else { "No" }.to_string())];
        if t.what.moves() { v.push((if t.what.attacks() { "Attacks" } else if t.what.flies() { "Keeps watch" } else { "Goes to" }, if t.to.is_some() { "Click to move it" } else if t.what.attacks() { "The player" } else { "Stays here" }.into())) } if t.what.flies() { v.push(("Aircraft", if t.make.is_empty() { "Usual ones".into() } else { t.make.clone() })) } v
    }
    pub fn change(&mut self, i: usize, by: i32) -> Result<(), String> {
        let Some(k) = self.pick else { return Ok(()) }; let name = self.parts().get(i).map_or("", |p| p.0); let all = crews(self.made.world()); let t = self.made.things[k].clone();
        match name { "How many" => { let n = (t.n as i32 + by).clamp(1, 8) as u32; if n > t.n && t.what.flies() && !self.made.room(t.what, n - t.n) { return Err("There is no room for more aircraft.".into()) } self.made.things[k].n = n }
            "Aircraft" => { let v: Vec<&str> = [""].into_iter().chain(all.iter().filter(|m| crate::sim::is_red(**m) == t.red).map(|m| AIR[*m].name)).collect(); let at = v.iter().position(|n| *n == t.make).unwrap_or(0) as i32; self.made.things[k].make = v[(at + by).rem_euclid(v.len() as i32) as usize].into() } "Must be destroyed" | "Must not be lost" => self.made.things[k].goal = !t.goal, "" => {} _ => self.hand = Hand::To(k) } Ok(())
    }
    pub fn remove(&mut self) { if let Some(i) = self.pick.take() { self.made.things.remove(i); self.hand = Hand::Free } }
    pub fn show(&self, v: &View, f: &sim::Fight, times: &[&str], weather: &[&str], note: &str, mouse: Vec2) {
        let (x, y, w, h) = CHART; let (m, me) = (&self.made, self.red()); clear_background(c(0x14161d)); v.big("Mission editor", 8., 8., c(0xf4efe2), 2.); v.panel(6., 26., 200., 288., "Up and down pick a line"); v.panel(x - 2., 26., w + 4., h + 16., here().name); v.chart(f, CHART, self.map.0, self.map.1, true);
        for (i, s) in LINES.iter().enumerate() { let r = line_row(i); let on = i == self.row; row(r, on, mouse); v.text(s, r.x + 4., r.y + 2., if on { AMBER } else { PALE }); let make = m.make();
            let s = match i { 0 => m.name.clone(), 1 => m.text.clone(), 2 => m.world().name.into(), 3 => m.make.clone(), 4 => if m.air.is_some() { "In the air".into() } else { sim::start_name(m.start).to_string() }, 5 => sim::loads(make).get(m.load).map_or("The pilot's own", |l| l.0).to_string(), 6 => times[m.time].into(), _ => weather[m.weather].into() };
            if i < 2 { draw_rectangle(r.x + 52., r.y + 1., 142., 10., c(0x0a0b10)); let mut s = s; while v.width(&s) > 134. { s.remove(0); } v.text(&s, r.x + 55., r.y + 2., GREEN); if on && get_time() % 1. < 0.6 { draw_rectangle(r.x + 56. + if s.is_empty() { 0. } else { v.width(&s) + 1. }, r.y + 2., 1., 8., AMBER) } } else { v.text("<", r.x + 52., r.y + 2., AMBER); v.mid(&cut(v, &s, 124.), r.x + 123., r.y + 2., GREEN); v.right(">", r.x + 194., r.y + 2., AMBER) } }
        for (i, s) in ["Against you", "On your side"].iter().enumerate() { let r = side_tab(i); let on = (i == 1) == self.ours; draw_rectangle(r.x, r.y, r.w - 1., r.h, c(0x191c23)); row(r, on, mouse); v.mid(s, r.x + r.w / 2., r.y + 3., if on { AMBER } else { PALE }) } for (i, t) in self.tools().iter().enumerate() { let r = tool_row(i); let on = self.hand == Hand::Place(*t); row(r, on, mouse); v.text(&cut(v, t.name(self.side(), me), 90.), r.x + 4., r.y + 2., if on { AMBER } else { PALE }) }
        let blue = c(0x7fc4ff); let spot = |p: Vec2| v.onto(CHART, self.map.0, self.map.1, p); let area = Rect::new(x + 3., y + 3., w - 6., h - 6.);
        for (i, t) in m.things.iter().enumerate() { let on = self.pick == Some(i); let col = if t.red == me { blue } else { RED }; let p = spot(t.at()).round(); if let Some(q) = t.goes().map(spot) { let n = (p.distance(q) / 7.).ceil().clamp(1., 90.); for k in 0..n as i32 { let (a, b) = (p.lerp(q, k as f32 / n), p.lerp(q, (k as f32 + 0.5) / n)); if area.contains(a) && area.contains(b) { draw_line(a.x, a.y, b.x, b.y, 1., if on { AMBER } else { col }) } } if area.contains(q) { draw_circle_lines(q.x, q.y, 3., 1., if on { AMBER } else { col }) } }
            if !area.contains(p) { continue } if t.goal { draw_rectangle(p.x - 6., p.y - 6., 13., 13., AMBER) } draw_rectangle(p.x - 5., p.y - 5., 11., 11., c(0x14161d)); draw_rectangle(p.x - 4., p.y - 4., 9., 9., col); v.mid(&t.n.to_string(), p.x + 1., p.y - 3., c(0x14161d)); if on { draw_rectangle_lines(p.x - 8., p.y - 8., 17., 17., 2., PALE) } let s = t.what.name(t.red, me); if on || self.map.1 < 700. { let l = v.width(s); let u = if p.x + 10. + l > x + w - 3. { p.x - 9. - l } else { p.x + 9. }; v.text(s, u + 1., p.y - 2., c(0x14161d)); v.text(s, u, p.y - 3., if on { AMBER } else { col }) } }
        match self.pick.and_then(|i| m.things.get(i)) { Some(t) => { v.text(t.what.name(t.red, me), 12., 254., AMBER); v.right("Del removes it", 202., 254., DIM); for (i, (a, b)) in self.parts().iter().enumerate() { let r = part_row(i); row(r, false, mouse); v.text(a, r.x + 4., r.y + 2., PALE); v.right(&cut(v, b, 104.), r.right() - 4., r.y + 2., GREEN) } } None => { v.wrap("Pick something from the list above and click on the map. Click on something there to change it.", 12., 256., 188., DIM); } }
        let say = if !note.is_empty() { note.into() } else { match self.hand { Hand::Free if m.things.iter().all(|t| !t.goal) => "Give at least one thing a task: must be destroyed, or must not be lost.".to_string(), Hand::Free => "Drag to move the map, the wheel zooms. A mark with a yellow frame is what the mission is about.".into(), Hand::Place(t) => format!("Click where to place: {}. Esc puts it away.", t.name(self.side(), me).to_lowercase()), Hand::To(i) => format!("Click where they {}. Esc leaves it as it is.", if m.things[i].what.attacks() { "attack" } else if m.things[i].what.flies() { "keep watch" } else { "go to" }), Hand::Start => "Click where the player starts in the air.".into() } }; v.text(&cut(v, &say, 414.), 214., 306., if note.is_empty() { PALE } else { AMBER });
        buttons(v, &["F5  Fly it", "Esc  Save, back"], mouse)
    }
}
/// Everything that can fly into the merge, the aircraft of this country first.
pub fn fighters() -> Vec<usize> { crews(here()).into_iter().filter(|k| merge::flies(*k)).collect() }
/// Where place `row` of the lobby stands. A match of four has two lines.
pub fn seat_cell(row: usize) -> Rect { let b = merge::bout(row); let n = row - merge::rows(b).start; let line = (0..b).map(|b| merge::rows(b).len() / 2).sum::<usize>() + n / 2; Rect::new(44. + (n % 2) as f32 * 176., 70. + line as f32 * 13. + b as f32 * 4., 158., 12.) }
/// Which aircraft line `i` of the lobby's list shows, and where it stands.
pub fn craft_row(i: usize) -> Rect { Rect::new(474., 70. + i as f32 * 11., 150., 11.) }
pub fn craft_at(pick: usize, all: usize, i: usize) -> Option<usize> { let n = first(pick, all, FLIGHTS) + i; (i < FLIGHTS && n < all).then_some(n) }
/// Into the Merge: the matches on the server and who sits where. `pick` is the place the keys are on, `mine` the one taken.
pub fn lobby(v: &View, line: &crate::net::Client, pick: usize, kind: usize, note: &str, mouse: Vec2) {
    shade(v, "Into the Merge"); v.right(&cut(v, &format!("{}, {} in the lobby. Guns only, first to {} rounds", line.server, line.crew.len(), merge::WINS), 420.), 626., 36., GREEN); v.panel(14., 52., 448., 212., "Choose a match and a place"); v.panel(470., 52., 156., 212., "Your aircraft"); let mine = line.mine;
    for (b, m) in line.bouts.iter().enumerate() { let rows = merge::rows(b); let r = seat_cell(rows.start); let ours = mine > 0 && merge::bout(mine) == b; let col = if ours { AMBER } else { PALE }; v.text(if m.seats.len() == 2 { "1v1" } else { "2v2" }, 22., r.y + 3., col); v.right(&m.says(), 456., r.y + 3., if m.round > 0 { DIM } else { col });
        for (row, s) in rows.zip(&m.seats) { let r = seat_cell(row); draw_rectangle(r.x, r.y, r.w, r.h, c(0x0a0b10)); draw_rectangle(r.x, r.y, 2., r.h, if merge::side(row) { RED } else { c(0x7fc4ff) }); if row == mine { draw_rectangle(r.x, r.y, r.w, r.h, PICKED) } else if r.contains(mouse) { draw_rectangle(r.x, r.y, r.w, r.h, WARM) } if row == pick { draw_rectangle_lines(r.x - 1., r.y - 1., r.w + 2., r.h + 2., 2., AMBER) } match s { Some(s) => { let p = cut(v, AIR[s.kind].name, 84.); v.right(&p, r.right() - 4., r.y + 3., if s.ai { DIM } else { GREEN }); v.text(&cut(v, &s.name, r.w - 16. - v.width(&p)), r.x + 6., r.y + 3., if s.ai { DIM } else { PALE }) } None => v.text("Free", r.x + 6., r.y + 3., DIM) } if !merge::side(row) { v.mid("vs", r.right() + 9., r.y + 3., DIM) } } }
    let all = fighters(); let at = all.iter().position(|k| *k == kind).unwrap_or(0); for i in 0..FLIGHTS { let Some(n) = craft_at(at, all.len(), i) else { break }; let r = craft_row(i); row(r, n == at, mouse); v.text(&cut(v, AIR[all[n]].name, 142.), r.x + 4., r.y + 2., if n == at { AMBER } else { PALE }) }
    v.panel(14., 269., 612., 50., AIR[kind].name); v.wrap(if note.is_empty() { crate::room::ABOUT[kind].1 } else { note }, 22., 286., 596., if note.is_empty() { PALE } else { AMBER });
    let there = line.bouts.get(merge::bout(pick)).and_then(|m| m.seats.get(pick - merge::rows(merge::bout(pick)).start)).and_then(|s| s.as_ref()); let near = mine > 0 && merge::bout(mine) == merge::bout(pick); buttons(v, &[if pick == mine { "Enter  Change" } else { "Enter  Sit here" }, if !near || pick == mine { "" } else if there.is_some_and(|s| s.ai) { "I  Remove AI" } else if there.is_none() { "I  Add an AI" } else { "" }, "A  Aircraft", if mine > 0 { "Esc  Stand up" } else { "Esc  Leave" }], mouse)
}
/// The aircraft of a war, both sides, and after them all the others.
fn crews(w: &World) -> Vec<usize> { let mut v = w.crews.concat(); for k in sim::makes(false).chain(sim::makes(true)) { if !v.contains(&k) { v.push(k) } } v }

#[cfg(test)]
mod tests {
    use super::*;
    /// A mission made with clicks alone can be flown, and shared.
    #[test] fn a_mission_is_built() {
        crate::land::go("taiwan"); let mut d = Desk::new(Made::new(0), None); let base = here().bases[here().homes].at; let k = d.tools().iter().position(|w| *w == What::Hangars).unwrap(); d.hand = Hand::Place(d.tools()[k]); d.click(base, None).unwrap(); d.change(0, 1).unwrap(); d.change(1, 1).unwrap(); assert_eq!((d.made.things[0].n, d.made.things[0].goal, d.made.things[0].red), (3, true, true));
        d.hand = Hand::Place(What::Strike); d.click(base + vec2(0., 9000.), None).unwrap(); assert!(d.hand == Hand::To(1)); d.click(base, None).unwrap(); assert!(d.hand == Hand::Free && d.made.things[1].to.is_some()); assert_eq!(d.parts().len(), 4); d.change(3, 1).unwrap(); assert_eq!(d.made.things[1].make, "J-11");
        assert!(d.click(vec2(9e6, 0.), None).is_err()); d.row = 2; assert!(d.turn(1, 4).is_err()); d.row = 4; d.turn(-1, 4).unwrap(); assert!(d.made.air.is_some() && d.hand == Hand::Start); d.row = 3; for _ in 0..200 { d.turn(1, 4).unwrap(); d.made.sound().unwrap(); assert!(sim::starts(d.made.make()).contains(&d.made.start)) }
        let m = Made::read(&d.made.code()).unwrap(); assert!(m == d.made && d.stage().room); d.pick = Some(0); d.remove(); assert_eq!(d.made.things.len(), 1); d.pick = Some(0); d.remove(); (d.made.air, d.row) = (None, 2); assert_eq!(d.turn(1, 4), Ok(Some("taiwan30")));
        for _ in 0..60 { d.hand = Hand::Place(What::Fighters); d.ours = true; if d.click(base, None).is_err() { break } d.made.things.last_mut().unwrap().n = 2 } assert!(d.made.things.len() == 16 && d.made.sound().is_ok());
    }
    #[test] fn lists_keep_the_choice_in_view() { for all in [1, 17, 18, 60] { for pick in 0..all { let v: Vec<usize> = (0..FLIGHTS).filter_map(|i| book_at(pick, all, i)).collect(); assert!(v.contains(&pick) && v.len() == all.min(FLIGHTS)) } } }
}

//! The list of servers, the first page of Multiplayer: what the website lists and what the player has kept, with a light for each.
use crate::{log::{Kept, Log}, net::{self, Listed, Pip, Tell}, room::{answer, ask, button, foot, shade}, sock::address, view::{View, W}};
use macroquad::prelude::*;
use std::sync::mpsc::Receiver;

const SHOWN: usize = 12;
/// What can be shown alone or hidden, one key or click after the other: keys 1 to 6.
const PICKS: [&str; 6] = ["Password", "Full", "Empty", "Offline", "Outdated", "Merge"];
fn pick(i: usize) -> Rect { Rect::new(20. + i as f32 * 100.8, 68., 96., 15.) }
/// Where a heading starts, and its name. The numbers and the players stand to the right of their place.
const COLS: [(f32, &str); 8] = [(24., ""), (36., ""), (48., "Status"), (100., "Ping"), (136., "Server"), (274., "War"), (404., "Location"), (500., "Day and time")];
const PLAYERS: f32 = 612.;
#[derive(Default)]
pub struct Hall { open: Vec<Listed>, seen: Vec<(String, Pip, Option<Listed>)>, asking: Option<Receiver<Tell>>, pub find: String, finding: bool, stars: bool, free: bool, /// For each of PICKS: 0 shows all, 1 only these, 2 hides them.
    picks: [u8; 6], sort: usize, war: usize, row: usize, pub wrong: String, pub calling: bool, /// The locked server whose password is being typed, and the letters so far.
    word: Option<(String, String)> }
pub struct Line { pub q: Listed, pip: Pip, pub kept: Option<Kept> }
/// What the player wants from here.
pub enum Go { Stay, Back, Lan, Type(Option<Kept>), /// The address and the password, if it wants one.
    Join(String, String), Star(Kept), Drop(String) }
fn same(a: &str, b: &str) -> bool { address(a) == address(b) }
fn cell(i: usize) -> Rect { Rect::new(20., 102. + i as f32 * 12., 600., 12.) }
const FIND: Rect = Rect { x: 20., y: 50., w: 150., h: 15. }; const WAR: Rect = Rect { x: 178., y: 50., w: 150., h: 15. }; const FREE: Rect = Rect { x: 336., y: 50., w: 92., h: 15. }; const STARS: Rect = Rect { x: 436., y: 50., w: 92., h: 15. }; const AGAIN: Rect = Rect { x: 536., y: 50., w: 84., h: 15. };
impl Line {
    fn full(&self) -> bool { self.q.most > 0 && self.q.pilots >= self.q.most }
    /// The answers to PICKS.
    fn is(&self) -> [bool; 6] { let up = matches!(self.pip, Pip::Up(_)); [self.q.locked, self.full(), up && self.q.pilots == 0, matches!(self.pip, Pip::Down), up && self.q.version != net::VERSION, self.q.merge] }
    /// One word and a colour: green can be joined, yellow answers but something is in the way.
    fn state(&self) -> (&'static str, u32) { match self.pip { Pip::Asking => ("Asking", 0x8d8f8c), Pip::Down => ("Offline", 0xd9534a), Pip::Quiet(_) => ("Online", 0x6fd08c), Pip::Up(_) => if self.q.version != net::VERSION { ("Version", 0xf0c24a) } else if self.full() { ("Full", 0xf0c24a) } else if self.q.locked { ("Locked", 0xf0c24a) } else { ("Open", 0x6fd08c) } } }
    fn ping(&self) -> Option<u32> { match self.pip { Pip::Up(ms) | Pip::Quiet(ms) => Some(ms), _ => None } }
    fn war(&self) -> &'static str { crate::land::WORLDS.iter().find(|w| w.id == self.q.scenario).map_or("", |w| w.name) }
}
impl Hall {
    /// Ask the website and every server once more.
    pub fn ask(&mut self, b: &Log) { self.seen.clear(); self.wrong.clear(); self.asking = Some(net::browse(b.servers.iter().map(|k| k.at.clone()).collect())) }
    fn hear(&mut self) { while let Some(m) = self.asking.as_ref().and_then(|a| a.try_recv().ok()) { match m { Tell::List(Ok(v)) => self.open = v, Tell::List(Err(e)) => self.wrong = e, Tell::One(at, pip, q) => { self.seen.retain(|s| s.0 != at); self.seen.push((at, pip, q)) } } } }
    /// Everything that passes the filters: what is starred, what is kept, and then the rest, each in the chosen order.
    pub fn lines(&self, b: &Log) -> Vec<Line> {
        let line = |at: &str, listed: Option<&Listed>, kept: Option<&Kept>| { let s = self.seen.iter().find(|s| s.0 == at); let mut q = s.and_then(|s| s.2.clone()).or(listed.cloned()).unwrap_or(Listed { name: at.into(), at: at.into(), ..Default::default() }); q.at = at.into(); if let Some(k) = kept { if !k.name.is_empty() { q.name = k.name.clone() } } Line { q, pip: s.map_or(Pip::Asking, |s| s.1), kept: kept.cloned() } };
        let mut v: Vec<Line> = b.servers.iter().map(|k| line(&k.at, self.open.iter().find(|q| same(&q.at, &k.at)), Some(k))).chain(self.open.iter().filter(|q| !b.servers.iter().any(|k| same(&q.at, &k.at))).map(|q| line(&q.at, Some(q), None))).collect();
        let find = self.find.trim().to_lowercase(); v.retain(|l| (find.is_empty() || format!("{} {} {} {}", l.q.name, l.war(), l.q.place, l.q.at).to_lowercase().contains(&find)) && (!self.stars || l.kept.as_ref().is_some_and(|k| k.star)) && (!self.free || matches!(l.pip, Pip::Up(_)) && !l.q.locked && !l.full()) && l.is().iter().zip(self.picks).all(|(is, p)| p == 0 || *is == (p == 1)) && (self.war == 0 || crate::land::WORLDS[self.war - 1].id == l.q.scenario));
        let own = |l: &Line| l.kept.as_ref().map_or(2, |k| !k.star as usize); v.sort_by(|a, b| own(a).cmp(&own(b)).then_with(|| match self.sort { 1 => a.ping().unwrap_or(u32::MAX).cmp(&b.ping().unwrap_or(u32::MAX)), 2 => a.q.name.to_lowercase().cmp(&b.q.name.to_lowercase()), 3 => a.war().cmp(b.war()), 4 => (a.q.place.is_empty(), a.q.place.to_lowercase()).cmp(&(b.q.place.is_empty(), b.q.place.to_lowercase())), _ => b.q.pilots.cmp(&a.q.pilots) })); v
    }
    pub fn step(&mut self, b: &Log, hit: &dyn Fn(KeyCode) -> bool, click: bool, mouse: Vec2, typing: &dyn Fn(&mut String, usize) -> bool) -> Go {
        self.hear(); let v = self.lines(b); let n = v.len().max(1); self.row = self.row.min(n - 1); let on = |r: Rect| click && r.contains(mouse); let foot = |i: usize| on(Rect::new(foot(i), 326., 100., 15.));
        if let Some((at, w)) = &mut self.word { typing(w, 60); let yes = (hit(KeyCode::Enter) || click && answer(0).contains(mouse)) && !w.is_empty(); if yes { let go = Go::Join(at.clone(), w.clone()); self.word = None; return go } if hit(KeyCode::Escape) || click && answer(1).contains(mouse) { self.word = None } return Go::Stay }
        if self.calling { return if hit(KeyCode::Escape) || foot(0) { Go::Back } else { Go::Stay } }
        if click { self.finding = FIND.contains(mouse) } if self.finding { if typing(&mut self.find, 30) { self.row = 0 } if hit(KeyCode::Enter) || hit(KeyCode::Escape) { self.finding = false } return Go::Stay }
        let key = |k| hit(k); let from = self.row / SHOWN * SHOWN; let wheel = mouse_wheel().1;
        if key(KeyCode::Down) || wheel < 0. { self.row = (self.row + 1) % n } if key(KeyCode::Up) || wheel > 0. { self.row = (self.row + n - 1) % n } if key(KeyCode::PageDown) { self.row = (self.row + SHOWN).min(n - 1) } if key(KeyCode::PageUp) { self.row = self.row.saturating_sub(SHOWN) }
        if key(KeyCode::Slash) { while get_char_pressed().is_some() {} self.finding = true; return Go::Stay } let worlds = crate::land::WORLDS.len() + 1; if on(WAR) || key(KeyCode::Right) { self.war = (self.war + 1) % worlds } if key(KeyCode::Left) { self.war = (self.war + worlds - 1) % worlds } for (i, k) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6].into_iter().enumerate() { if on(pick(i)) || key(k) { self.picks[i] = (self.picks[i] + 1) % 3 } } if on(FREE) { self.free = !self.free } if on(STARS) { self.stars = !self.stars }
        if on(AGAIN) || key(KeyCode::F5) { self.ask(b) } if on(Rect::new(20., 88., 600., 13.)) { self.sort = match mouse.x { ..98. => self.sort, ..134. => 1, ..272. => 2, ..402. => 3, ..498. => 4, _ => 0 } }
        let picked = (0..SHOWN).map(|i| from + i).find(|i| *i < v.len() && on(cell(i - from))); if let Some(i) = picked { self.row = i }
        if key(KeyCode::Escape) || foot(0) { return Go::Back } if key(KeyCode::L) || foot(1) { return Go::Lan } let Some(l) = v.get(self.row) else { return if key(KeyCode::A) || foot(2) { Go::Type(None) } else { Go::Stay } };
        if key(KeyCode::A) || foot(2) { return Go::Type(l.kept.clone()) }
        if key(KeyCode::F) || foot(3) || picked.is_some() && mouse.x < 35. { let mut k = l.kept.clone().unwrap_or(Kept { at: l.q.at.clone(), ..Default::default() }); k.star = !k.star; if k.star && k.name.is_empty() && l.kept.is_none() { k.name = l.q.name.clone() } return Go::Star(k) }
        if key(KeyCode::Delete) && l.kept.is_some() { return Go::Drop(l.q.at.clone()) }
        if key(KeyCode::Enter) || foot(4) || picked.is_some() { self.wrong.clear(); let word = l.kept.as_ref().map_or(String::new(), |k| k.word.clone()); if l.q.locked && word.is_empty() { while get_char_pressed().is_some() {} self.word = Some((l.q.at.clone(), word)); return Go::Stay } return Go::Join(l.q.at.clone(), word) } Go::Stay
    }
    pub fn show(&self, v: &View, b: &Log, caret: usize, mouse: Vec2) {
        let c = |h: u32| Color::from_hex(h); let (amber, pale, green) = (c(0xffc048), c(0xd9d5c7), c(0x9fe3a8)); let all = self.lines(b); shade(v, "Multiplayer"); let near = |r: Rect| r.contains(mouse);
        draw_rectangle(16., 46., 608., 274., Color::new(0.05, 0.06, 0.1, 0.72)); draw_rectangle(FIND.x, FIND.y, FIND.w, FIND.h, c(0x0a0b10)); draw_rectangle_lines(FIND.x, FIND.y, FIND.w, FIND.h, 2., if self.finding { amber } else { c(0x8d8f8c) }); if self.find.is_empty() && !self.finding { v.text("/  Search", 26., 54., c(0x8d8f8c)) } else { v.text(&self.find, 26., 54., green); if self.finding && get_time() % 1. < 0.6 { let s = &self.find[..self.find.len().saturating_sub(caret)]; draw_rectangle(27. + if s.is_empty() { 0. } else { v.width(s) + 1. }, 52., 1., 10., amber) } }
        for (r, s, on) in [(WAR, if self.war == 0 { "<  Every war  >" } else { crate::land::WORLDS[self.war - 1].name }, self.war > 0), (FREE, "Open to join", self.free), (STARS, "Favourites", self.stars), (AGAIN, "F5  Refresh", false)] { button(v, r.x, r.y, r.w, s, mouse); if on { draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.4, 0.9, 0.5, 0.22)) } }
        for (i, n) in PICKS.iter().enumerate() { let r = pick(i); let p = self.picks[i]; button(v, r.x, r.y, r.w, &format!("{n}: {}", ["all", "only", "hide"][p as usize]), mouse); if p > 0 { draw_rectangle(r.x, r.y, r.w, r.h, if p == 1 { Color::new(0.4, 0.9, 0.5, 0.22) } else { Color::new(0.9, 0.35, 0.3, 0.25) }) } }
        for (i, (x, s)) in COLS.iter().enumerate() { v.text(s, *x, 91., if near(Rect::new(20., 88., 600., 13.)) || i > 2 && i - 2 == self.sort { amber } else { pale }) } v.right("Players", PLAYERS, 91., if self.sort == 0 { amber } else { pale }); draw_rectangle(20., 100., 600., 1., c(0x8d8f8c));
        let row = self.row.min(all.len().max(1) - 1); let from = row / SHOWN * SHOWN;
        for (i, l) in all.iter().enumerate().skip(from).take(SHOWN) { let r = cell(i - from); if i == row { draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1., 0.75, 0.28, 0.2)) } else if near(r) { draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1., 0.75, 0.28, 0.1)) } else if i % 2 == 1 { draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1., 1., 1., 0.03)) }
            let y = r.y + 3.; let (state, tint) = l.state(); let ink = if matches!(l.pip, Pip::Down | Pip::Asking) { c(0x8d8f8c) } else { pale }; bits(24., y, &[0x08, 0x08, 0x7f, 0x3e, 0x1c, 0x36, 0x22], if l.kept.as_ref().is_some_and(|k| k.star) { amber } else { c(0x4a4d55) }); if l.q.locked { bits(36., y, &[0x1c, 0x22, 0x22, 0x7f, 0x7f, 0x7f, 0x7f], amber) }
            draw_rectangle(48., y + 1., 5., 5., c(tint)); v.text(state, 57., y, ink); v.text(&l.ping().map_or(String::new(), |p| p.to_string()), 100., y, ink); v.text(cut(v, &l.q.name, 132.), 136., y, ink); v.text(cut(v, &if l.q.merge { format!("Merge: {}", l.war()) } else { l.war().into() }, 126.), 274., y, ink); v.text(cut(v, &l.q.place, 92.), 404., y, ink); v.text(cut(v, &l.q.day, 64.), 500., y, ink); if l.q.most > 0 { v.right(&format!("{} / {}", l.q.pilots, l.q.most), PLAYERS, y, ink) } }
        draw_rectangle(20., 256., 600., 1., c(0x8d8f8c)); let y = 262.;
        let row = (from..(from + SHOWN).min(all.len())).find(|i| near(cell(i - from))).unwrap_or(row); if let Some(l) = all.get(row) { v.text(cut(v, &l.q.name, 380.), 24., y, amber); v.right(cut(v, &l.q.at, 210.), PLAYERS, y, pale); let what = match l.pip { Pip::Asking => "Asking this server.".into(), Pip::Down => "No answer. The server is off, or its address has changed.".into(), Pip::Quiet(_) => "It answers, but its host has not made it public, so what it plays is not told. You can still join.".into(), Pip::Up(_) if l.q.version != net::VERSION => format!("It runs version {}, you have {}. Both must be the same.", l.q.version, net::VERSION), Pip::Up(_) => format!("{}{}{}", if l.q.merge { "Into the Merge: guns only, one against one or two against two." } else { "One war that goes on, for either side." }, if l.q.locked { " It needs a password." } else { "" }, if l.full() { " It is full at the moment." } else { "" }) }; let what = if l.q.place.is_empty() { what } else { format!("{}. {what}", l.q.place) }; v.wrap(&what, 24., y + 13., 588., pale); v.wrap(&l.q.about, 24., y + 26., 588., green); if l.kept.is_some() { v.right("Del  Take it off your list", PLAYERS, 308., c(0x8d8f8c)) } }
        else { v.wrap(if self.asking.is_some() && self.wrong.is_empty() && self.open.is_empty() { "No server here yet. Press A to type the address of one, or L to play on this network. To show your own server, open its admin page and look for Server browser." } else { "Nothing passes the filters above." }, 24., y, 588., amber); }
        if self.calling { v.text("Calling the server", 24., 308., amber) } else if !self.wrong.is_empty() { v.text(cut(v, &self.wrong, 420.), 24., 308., c(0xd9534a)) } else if all.len() > SHOWN { v.text(&format!("Page {} of {}", from / SHOWN + 1, all.len().div_ceil(SHOWN)), 24., 308., pale) }
        for (i, s) in ["Esc  Back", "L  LAN", "A  Address", "F  Favourite", "Enter  Join"].iter().enumerate() { button(v, foot(i), 326., 100., s, mouse) }
        if let Some((at, w)) = &self.word { let name = all.iter().find(|l| l.q.at == *at).map_or(at.as_str(), |l| &l.q.name); ask(v, "Password", &format!("{name} needs a password."), &["Enter  Join", "Esc  Back"], mouse); draw_rectangle(162., 172., 316., 15., c(0x0a0b10)); let s = "*".repeat(w.len()); v.text(&s, 168., 176., green); if get_time() % 1. < 0.6 { let s = &s[..s.len().saturating_sub(caret)]; draw_rectangle(169. + if s.is_empty() { 0. } else { v.width(s) + 1. }, 174., 1., 10., amber) } }
    }
}
/// As much of a text as fits, whatever is in it.
fn cut<'a>(v: &View, mut s: &'a str, w: f32) -> &'a str { while v.width(s) > w { let Some((i, _)) = s.char_indices().last() else { break }; s = &s[..i] } s }
/// A sign of seven by seven points, one byte for each line.
fn bits(x: f32, y: f32, rows: &[u8; 7], c: Color) { for (i, r) in rows.iter().enumerate() { for k in 0..7 { if r >> (6 - k) & 1 == 1 { draw_rectangle(x + k as f32, y + i as f32, 1., 1., c) } } } }

#[cfg(test)]
mod tests { use super::*;
    fn q(at: &str, name: &str, pilots: usize) -> Listed { Listed { version: net::VERSION.into(), name: name.into(), scenario: "taiwan".into(), pilots, most: 24, at: at.into(), ..Default::default() } }
    #[test] fn kept_servers_come_first_and_stay_when_they_are_off() {
        let mut b = Log::default(); b.servers = vec![Kept { at: "10.0.0.5:19981".into(), name: "Home".into(), ..Default::default() }, Kept { at: "two.example.com".into(), star: true, ..Default::default() }];
        let mut h = Hall { open: vec![q("https://one.example.com", "One", 9), q("https://two.example.com", "Two", 1)], ..Default::default() }; h.seen = vec![("10.0.0.5:19981".into(), Pip::Down, None), ("https://one.example.com".into(), Pip::Up(20), Some(q("https://one.example.com", "One", 9)))];
        let names = |h: &Hall| h.lines(&b).iter().map(|l| l.q.name.clone()).collect::<Vec<_>>(); assert_eq!(names(&h), ["Two", "Home", "One"]); assert_eq!(h.lines(&b)[1].state().0, "Offline"); assert_eq!(h.lines(&b)[2].state().0, "Open");
        h.stars = true; assert_eq!(names(&h), ["Two"]); h.stars = false; h.free = true; assert_eq!(names(&h), ["One"]); h.free = false; h.find = "home".into(); assert_eq!(names(&h), ["Home"]); h.find.clear();
        // a locked and full one, shown alone and hidden
        let mut l = q("https://one.example.com", "One", 24); l.locked = true; h.seen[1].2 = Some(l); for i in [0, 1] { h.picks[i] = 1; assert_eq!(names(&h), ["One"]); h.picks[i] = 2; assert_eq!(names(&h), ["Two", "Home"]); h.picks[i] = 0 } h.picks[3] = 2; assert_eq!(names(&h), ["Two", "One"]);
    }
}

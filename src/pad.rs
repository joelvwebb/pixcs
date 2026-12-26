//! Game pads, joysticks, throttles and pedals, several at once. Buttons press the keys of the keyboard, so everything a key does they do too; axes go to the stick, the rudder, the throttle and the head.
use crate::view::{Btn, CONTROLS};
use macroquad::prelude::KeyCode;

pub use crate::log::{Binds, In};
/// What an axis can do, and what to ask for when it is chosen: the way the player then moves it is the way it counts.
pub const AXES: [(&str, &str); 6] = [("Pitch", "Pull the stick all the way back."), ("Roll", "Push the stick all the way right."), ("Rudder", "Twist right, or push the right pedal."), ("Throttle", "Push the throttle to full power."), ("Look across", "Move it all the way right."), ("Look up", "Move it all the way up.")];
/// What a button can do: its name in the log, for people, and the key it presses.
pub fn acts() -> &'static [(&'static str, &'static str, KeyCode)] {
    static ALL: std::sync::OnceLock<Vec<(&'static str, &'static str, KeyCode)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| { let mut v = vec![("Space", "Fire or drop", KeyCode::Space), ("B", "Brakes", KeyCode::B), ("Shift", "More power", KeyCode::LeftShift), ("Ctrl", "Less power", KeyCode::LeftControl), ("Q", "Rudder left", KeyCode::Q), ("E", "Rudder right", KeyCode::E), ("Esc", "Pause", KeyCode::Escape), ("Tab", "Look at the target", KeyCode::Tab), ("Kp5", "Look ahead", KeyCode::Kp5), ("Left", "Look left", KeyCode::Left), ("Right", "Look right", KeyCode::Right), ("Up", "Look up, key", KeyCode::Up), ("Down", "Look behind", KeyCode::Down)];
        // M was the master arm until 1.4.1, and the buttons that people chose are kept under that name
        for c in CONTROLS.iter().filter(|c| c.key != KeyCode::Unknown) { let id = match c.btn { Btn::Master => "M", Btn::Knee => "Knee", _ => c.label }; if !v.iter().any(|a| a.0 == id) { v.push((id, c.name, c.key)) } } v })
}

/// One device. `codes` and `names` are the numbers Linux gives to its axes and buttons; `live` tells the axes that have really moved.
pub struct Dev { id: u8, name: String, game: bool, axes: Vec<f32>, live: Vec<bool>, codes: Vec<u16>, keys: Vec<bool>, names: Vec<u16>, port: port::Port }
const HAT: [u16; 2] = [16, 17];
impl Dev {
    fn on(&self, i: In) -> bool { let a = |n: u8| self.axes.get(n as usize).copied().unwrap_or(0.); match i { In::Button(n) => self.keys.get(n as usize) == Some(&true), In::Plus(n) => a(n) > 0.3, In::Minus(n) => a(n) < -0.3 } }
    fn axis(&self, i: In) -> Option<f32> { let (n, s) = match i { In::Plus(n) => (n as usize, 1.), In::Minus(n) => (n as usize, -1.), _ => return None }; self.live.get(n).filter(|l| **l).map(|_| self.axes[n] * s) }
    fn hat(&self, i: In) -> bool { match i { In::Plus(n) | In::Minus(n) => self.codes.get(n as usize).is_some_and(|c| HAT.contains(c)), _ => false } }
    /// The standard set. A pad has all of them; a throttle or a pair of pedals leaves the stick alone.
    fn standard(&self) -> Vec<(In, String)> {
        let mut v = vec![]; let ax = |code: u16| self.codes.iter().position(|c| *c == code).map(|n| n as u8); let low = self.name.to_lowercase(); let mut put = |i: Option<In>, s: &str| if let Some(i) = i { v.push((i, s.to_string())) };
        if self.game {
            put(ax(1).map(In::Plus), "Pitch"); put(ax(0).map(In::Plus), "Roll"); put(ax(3).map(In::Plus), "Look across"); put(ax(4).map(In::Minus), "Look up"); put(ax(2).map(In::Plus), "Ctrl"); put(ax(5).map(In::Plus).or(ax(2).map(In::Minus)), "Shift");
            for (code, s) in [(0x130, "Space"), (0x131, "B"), (0x133, "V"), (0x134, "T"), (0x136, "F"), (0x137, "C"), (0x13a, "/"), (0x13b, "Esc"), (0x13d, "Enter"), (0x13e, "Tab")] { put(self.names.iter().position(|c| *c == code).map(|n| In::Button(n as u8)), s) }
            for (code, a, b) in [(16, "M", "X"), (17, "Z", "G")] { put(ax(code).map(In::Minus), a); put(ax(code).map(In::Plus), b) }
        } else {
            let (lever, feet) = (low.contains("throttle") || low.contains("twcs"), low.contains("pedal") || low.contains("rudder")); if !lever && !feet { put(ax(1).map(In::Plus), "Pitch"); put(ax(0).map(In::Plus), "Roll") }
            put(ax(5).or(ax(7)).map(In::Plus), "Rudder"); if !feet { put(ax(2).or(ax(6)).map(In::Minus), "Throttle") }
            if !lever && !feet { for (n, s) in ["Space", "V", "T", "F", "C", "B", "/", "G", "M", "Z", "X", "Esc"].iter().enumerate().take(self.keys.len()) { put(Some(In::Button(n as u8)), s) } for (code, a, b) in [(16, "Left", "Right"), (17, "Up", "Down")] { put(ax(code).map(In::Minus), a); put(ax(code).map(In::Plus), b) } }
        } v
    }
    fn label(&self, i: In) -> String {
        let end = |n: u8, s: &str| match self.codes.get(n as usize) { Some(16) => if s == "+" { "Hat right" } else { "Hat left" }.into(), Some(17) => if s == "+" { "Hat down" } else { "Hat up" }.into(), Some(c) if self.game && *c < 6 => ["Left stick, sideways", "Left stick, up and down", if s == "+" { "Left trigger" } else { "Right trigger" }, "Right stick, sideways", "Right stick, up and down", "Right trigger"][*c as usize].into(), _ => format!("{} axis {}", self.short(), n + 1) };
        match i { In::Button(n) => { let s = self.names.get(n as usize).filter(|_| self.game).and_then(|c| [(0x130, "A"), (0x131, "B"), (0x133, "X"), (0x134, "Y"), (0x136, "LB"), (0x137, "RB"), (0x13a, "Back"), (0x13b, "Start"), (0x13c, "Guide"), (0x13d, "Left stick press"), (0x13e, "Right stick press")].iter().find(|b| b.0 == *c)); s.map_or_else(|| format!("{} button {}", self.short(), n + 1), |b| b.1.into()) } In::Plus(n) => end(n, "+"), In::Minus(n) => end(n, "-") }
    }
    fn short(&self) -> String { self.name.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(20).collect::<String>().trim().into() }
}
/// Nothing near the middle, and everything from there to the end.
fn dead(v: f32, d: f32) -> f32 { v.signum() * ((v.abs() - d) / (1. - d)).clamp(0., 1.) }

/// What the buttons mean just now. With the radio list open the hat and two buttons work the list and the rest goes on flying.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Mode { Menu, Fly, Radio, Paused, Ask }
#[derive(Default)]
pub struct Pads { devs: Vec<Dev>, scan: f64, next: u8, pub binds: Binds, mode: Option<Mode>, keys: Vec<KeyCode>, lists: Vec<KeyCode>, pub down: Vec<KeyCode>, pub fresh: Vec<KeyCode>, /// Steps through the radio list.
    pub list: Vec<KeyCode>, last: Option<f32>, /// Where the throttle stands, when it has just been moved.
    pub lever: Option<f32>, rest: Vec<(u8, Vec<f32>, Vec<bool>)> }
impl Pads {
    fn set(&self, d: &Dev) -> Vec<(In, String)> { self.binds.get(&d.name).cloned().unwrap_or_else(|| d.standard()) }
    /// Once a frame. Looks for one new device twice a second, because asking for one that is not there can take a while.
    pub fn read(&mut self, now: f64, mode: Mode) {
        self.devs.retain_mut(|d| d.poll()); if now > self.scan { self.scan = now + 0.5; for _ in 0..if cfg!(windows) { 1 } else { 16 } { self.next = (self.next + 1) % 16; let id = self.next; if !self.devs.iter().any(|d| d.id == id) { if let Some(d) = port::open(id) { self.devs.push(d); break } } } }
        self.settle(mode)
    }
    fn settle(&mut self, mode: Mode) {
        let (mut keys, mut nav) = (vec![], vec![]);
        for d in &self.devs { for (i, act) in self.set(d) { if !d.on(i) { continue } let hat = d.hat(i); if mode != Mode::Fly { match act.as_str() { "Space" => nav.push(KeyCode::Enter), "B" => nav.push(KeyCode::Escape), "Esc" if mode == Mode::Paused => nav.push(KeyCode::P), "/" if mode == Mode::Paused => nav.push(KeyCode::F12), _ => {} } } if mode == Mode::Radio && (hat || act == "Space" || act == "B") { continue } if let Some(a) = acts().iter().find(|a| a.0 == act) { keys.push(a.2) } }
            for (code, k) in [(16, [KeyCode::Left, KeyCode::Right]), (17, [KeyCode::Up, KeyCode::Down])] { for (n, c) in d.codes.iter().enumerate() { if *c == code || d.game && *c == code - 16 { if d.axes[n] < -0.6 { nav.push(k[0]) } else if d.axes[n] > 0.6 { nav.push(k[1]) } } } } }
        // leaving a flight must not happen by the button that goes back everywhere else
        if mode == Mode::Paused { for k in &mut nav { *k = match *k { KeyCode::Escape | KeyCode::Enter => KeyCode::P, KeyCode::F12 => KeyCode::Escape, k => k } } }
        let flying = matches!(mode, Mode::Fly | Mode::Radio); let new = |now: &[KeyCode], was: &[KeyCode]| now.iter().filter(|k| !was.contains(k)).copied().collect::<Vec<_>>(); let same = self.mode.is_some_and(|m| m == mode || flying && matches!(m, Mode::Fly | Mode::Radio)); let steps = if self.mode == Some(mode) { new(&nav, &self.lists) } else { vec![] };
        self.fresh = if !same || mode == Mode::Ask { vec![] } else if flying { new(&keys, &self.keys) } else { steps.clone() }; self.list = if mode == Mode::Radio { steps } else { vec![] }; self.down = if flying { keys.clone() } else { vec![] }; (self.keys, self.lists, self.mode) = (keys, nav, Some(mode));
        let at = self.raw("Throttle"); self.lever = at.filter(|v| self.last.is_some_and(|l| (v - l).abs() > 0.015)).map(|v| ((v + 1.) / 2. * 1.06 - 0.03).clamp(0., 1.)); if self.last.is_none() || self.lever.is_some() { self.last = at }
    }
    fn raw(&self, act: &str) -> Option<f32> { self.each(act).map(|q| q.0).max_by(|a, b| a.abs().total_cmp(&b.abs())) }
    fn each<'a>(&'a self, act: &'a str) -> impl Iterator<Item = (f32, bool)> + 'a { self.devs.iter().flat_map(move |d| self.set(d).into_iter().filter(move |b| b.1 == act).filter_map(|b| d.axis(b.0).map(|v| (v, d.game)))) }
    /// An axis, from -1 to 1. Zero while nobody touches it.
    pub fn axis(&self, act: &str) -> f32 { self.each(act).map(|(v, game)| dead(v, if game { 0.14 } else { 0.04 })).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.) }
    /// The name of everything that is plugged in.
    pub fn found(&self) -> String { self.devs.iter().map(|d| d.short()).collect::<Vec<_>>().join(", ") }
    /// What does this now.
    pub fn shown(&self, act: &str) -> String { self.devs.iter().flat_map(|d| self.set(d).into_iter().filter(|b| b.1 == act).map(|b| d.label(b.0)).collect::<Vec<_>>()).collect::<Vec<_>>().join(" or ") }
    /// Remember how everything stands, to see what the player moves next.
    pub fn listen(&mut self) { self.rest = self.devs.iter().map(|d| (d.id, d.axes.clone(), d.keys.clone())).collect() }
    /// The first thing that was moved since: an axis when `axis`, otherwise a button too.
    pub fn caught(&self, axis: bool) -> Option<(String, In)> {
        self.devs.iter().find_map(|d| { let (_, a, k) = self.rest.iter().find(|r| r.0 == d.id)?; let key = (0..d.keys.len()).find(|n| !axis && d.keys[*n] && !k[*n]).map(|n| In::Button(n as u8));
            key.or_else(|| (0..d.axes.len()).filter(|n| d.live[*n]).find_map(|n| { let m = d.axes[n] - a[n]; let trigger = d.game && matches!(d.codes[n], 2 | 5) && a[n] == 0. && !axis; if m > 0.6 { Some(In::Plus(n as u8)) } else if m < -0.6 && !trigger { Some(In::Minus(n as u8)) } else { None } })).map(|i| (d.name.clone(), i)) })
    }
    /// One thing does one job, and one job has one thing.
    pub fn bind(&mut self, act: &str, to: Option<(String, In)>) {
        for d in &self.devs { let v = self.set(d); self.binds.insert(d.name.clone(), v); } let axis = AXES.iter().any(|a| a.0 == act); let n = |i: In| match i { In::Button(n) => (true, n), In::Plus(n) | In::Minus(n) => (false, n) };
        for (name, v) in &mut self.binds { v.retain(|b| b.1 != act && !to.as_ref().is_some_and(|t| t.0 == *name && (b.0 == t.1 || n(b.0) == n(t.1) && (axis || AXES.iter().any(|a| a.0 == b.1))))) } if let Some((name, i)) = to { self.binds.entry(name).or_default().push((i, act.into())) } self.last = None
    }
}

#[cfg(unix)]
mod port {
    //! The joystick interface of Linux: one file for each device, which gives eight bytes for every change.
    use super::*; use std::{fs::File, io::Read, os::{fd::AsRawFd, unix::fs::OpenOptionsExt}};
    pub type Port = File;
    extern "C" { fn ioctl(fd: i32, what: u64, ...) -> i32; }
    pub fn open(id: u8) -> Option<Dev> {
        let f = File::options().read(true).custom_flags(0x800).open(format!("/dev/input/js{id}")).ok()?; let fd = f.as_raw_fd(); let (mut a, mut k) = (0u8, 0u8); let mut name = [0u8; 128]; let mut codes = [0u8; 64]; let mut names = [0u16; 512];
        // SAFETY: each call writes at most as many bytes as its number says, and that is the size of what it is given
        unsafe { if ioctl(fd, 0x8001_6a11, &mut a) < 0 || ioctl(fd, 0x8001_6a12, &mut k) < 0 { return None } ioctl(fd, 0x8080_6a13, name.as_mut_ptr()); ioctl(fd, 0x8040_6a32, codes.as_mut_ptr()); ioctl(fd, 0x8400_6a34, names.as_mut_ptr()); }
        let name = String::from_utf8_lossy(name.split(|b| *b == 0).next().unwrap_or(&[])).into_owned(); if name.contains("Motion Sensors") { return None }      // the tilt of a pad, which would fly the jet by itself
        let (a, k) = (a.min(64) as usize, k as usize); Some(Dev { id, name, game: names[..k].contains(&0x130), axes: vec![0.; a], live: vec![false; a], codes: codes[..a].iter().map(|c| *c as u16).collect(), keys: vec![false; k], names: names[..k].to_vec(), port: f })
    }
    impl Dev {
        /// False once it has been unplugged.
        pub fn poll(&mut self) -> bool { let mut b = [0u8; 8]; loop { match self.port.read(&mut b) { Ok(8) => self.event(b), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return true, Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {} _ => return false } } }
        pub(super) fn event(&mut self, b: [u8; 8]) { let (v, n) = (i16::from_le_bytes([b[4], b[5]]) as f32 / 32767., b[7] as usize); match b[6] & 0x7f { 1 => if let Some(k) = self.keys.get_mut(n) { *k = v != 0. } 2 => if let Some(a) = self.axes.get_mut(n) { *a = v.max(-1.); self.live[n] |= b[6] & 0x80 == 0 } _ => {} } }
    }
}
#[cfg(windows)]
mod port {
    //! The joystick calls of winmm.
    // shortcut: 32 buttons, one hat and six axes a device, and the triggers of an Xbox pad share one; use XInput and raw input when someone's HOTAS has more.
    use super::*;
    pub type Port = Caps;
    #[repr(C)] pub struct Caps { maker: u16, kind: u16, name: [u16; 32], x: [u32; 2], y: [u32; 2], z: [u32; 2], buttons: u32, period: [u32; 2], r: [u32; 2], u: [u32; 2], v: [u32; 2], has: u32, most_axes: u32, axes: u32, most: u32, key: [u16; 32], oem: [u16; 260] }
    #[repr(C)] #[derive(Default)] struct Info { size: u32, flags: u32, at: [u32; 6], buttons: u32, count: u32, pov: u32, more: [u32; 2] }
    #[link(name = "winmm")] extern "system" { fn joyGetPosEx(id: u32, i: *mut Info) -> u32; fn joyGetDevCapsW(id: usize, c: *mut Caps, n: u32) -> u32; }
    fn ask(id: u8) -> Option<Info> { let mut i = Info { size: std::mem::size_of::<Info>() as u32, flags: 0xff, ..Default::default() }; (unsafe { joyGetPosEx(id as u32, &mut i) } == 0).then_some(i) }
    pub fn open(id: u8) -> Option<Dev> {
        ask(id)?; let mut c: Caps = unsafe { std::mem::zeroed() }; if unsafe { joyGetDevCapsW(id as usize, &mut c, std::mem::size_of::<Caps>() as u32) } != 0 { return None } let game = c.maker == 0x45e && c.buttons >= 10; let k = c.buttons.min(32) as usize;
        let xbox = [0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13d, 0x13e]; let mut d = Dev { id, name: format!("Controller {:04x}:{:04x}", c.maker, c.kind), game, axes: vec![0.; 8], live: vec![false; 8], codes: vec![0, 1, 2, if game { 4 } else { 5 }, 3, if game { 9 } else { 4 }, 16, 17], keys: vec![false; k], names: (0..k).map(|n| if game { xbox.get(n).copied().unwrap_or(0) } else { 0x120 + n as u16 }).collect(), port: c }; d.poll(); d.live = vec![false; 8]; Some(d)
    }
    impl Dev {
        /// False once it has been unplugged.
        pub fn poll(&mut self) -> bool {
            let Some(i) = ask(self.id) else { return false }; let c = &self.port; let has = [true, true, c.has & 1 != 0, c.has & 2 != 0, c.has & 4 != 0, c.has & 8 != 0]; let pov = if c.has & 16 != 0 && i.pov < 36000 { Some(i.pov as f32 / 100.) } else { None };
            for (n, r) in [c.x, c.y, c.z, c.r, c.u, c.v].into_iter().enumerate() { if has[n] && r[1] > r[0] { let v = ((i.at[n].saturating_sub(r[0])) as f32 / (r[1] - r[0]) as f32 * 2. - 1.).clamp(-1., 1.); self.live[n] |= (v - self.axes[n]).abs() > 0.01; self.axes[n] = v } }
            let (x, y) = pov.map_or((0., 0.), |a| { let (s, c) = a.to_radians().sin_cos(); (if s.abs() > 0.4 { s.signum() } else { 0. }, if c.abs() > 0.4 { -c.signum() } else { 0. }) }); (self.axes[6], self.axes[7]) = (x, y); for (n, k) in self.keys.iter_mut().enumerate() { *k = i.buttons >> n & 1 != 0 } true
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    fn dev(name: &str, game: bool, codes: &[u16], names: &[u16]) -> Dev { Dev { id: 0, name: name.into(), game, axes: vec![0.; codes.len()], live: vec![false; codes.len()], codes: codes.to_vec(), keys: vec![false; names.len()], names: names.to_vec(), port: std::fs::File::open("/dev/null").unwrap() } }
    fn pad() -> Dev { dev("Pad", true, &[0, 1, 2, 3, 4, 5, 16, 17], &[0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e]) }
    fn stick() -> Dev { dev("Stick", false, &[0, 1, 5, 6, 16, 17], &[0x120, 0x121, 0x122, 0x123]) }
    fn event(d: &mut Dev, kind: u8, n: u8, v: i16) { let v = v.to_le_bytes(); d.event([0, 0, 0, 0, v[0], v[1], kind, n]) }
    fn with(d: Vec<Dev>) -> Pads { Pads { devs: d, ..Default::default() } }
    #[test] fn buttons_press_keys_and_axes_fly() {
        let mut p = with(vec![pad()]); p.settle(Mode::Fly); event(&mut p.devs[0], 1, 0, 1); event(&mut p.devs[0], 2, 1, 32767); event(&mut p.devs[0], 2, 5, 32767); p.settle(Mode::Fly); assert!(p.fresh == [KeyCode::LeftShift, KeyCode::Space] || p.fresh == [KeyCode::Space, KeyCode::LeftShift], "{:?}", p.fresh); assert_eq!(p.axis("Pitch"), 1.); assert_eq!(p.axis("Roll"), 0.);
        p.settle(Mode::Fly); assert!(p.fresh.is_empty() && p.down.contains(&KeyCode::Space)); event(&mut p.devs[0], 2, 0, 3000); p.settle(Mode::Fly); assert_eq!(p.axis("Roll"), 0., "a worn stick does not roll the jet");
        // in a menu the same button says yes, but not while it is still held from the flight
        p.settle(Mode::Menu); assert!(p.fresh.is_empty() && p.down.is_empty()); event(&mut p.devs[0], 1, 0, 0); event(&mut p.devs[0], 2, 1, 0); p.settle(Mode::Menu); event(&mut p.devs[0], 1, 0, 1); event(&mut p.devs[0], 2, 7, -32767); p.settle(Mode::Menu); assert!(p.fresh.contains(&KeyCode::Enter) && p.fresh.contains(&KeyCode::Up), "{:?}", p.fresh);
        // what an axis says before anyone touched it does not count
        let mut p = with(vec![stick()]); event(&mut p.devs[0], 0x82, 0, 32767); p.settle(Mode::Fly); assert_eq!(p.axis("Roll"), 0.);
    }
    #[test] fn a_pause_is_not_left_by_accident() { let mut p = with(vec![pad()]); p.settle(Mode::Paused); event(&mut p.devs[0], 1, 1, 1); p.settle(Mode::Paused); assert_eq!(p.fresh, [KeyCode::P]); event(&mut p.devs[0], 1, 1, 0); event(&mut p.devs[0], 1, 6, 1); p.settle(Mode::Paused); assert_eq!(p.fresh, [KeyCode::Escape]) }
    #[test] fn the_radio_list_borrows_the_hat() { let mut p = with(vec![pad()]); p.settle(Mode::Radio); event(&mut p.devs[0], 2, 7, 32767); event(&mut p.devs[0], 1, 4, 1); p.settle(Mode::Radio); assert!(p.list == [KeyCode::Down] && p.fresh == [KeyCode::F], "{:?} {:?}", p.list, p.fresh) }
    #[test] fn the_throttle_waits_to_be_moved() {
        let mut p = with(vec![stick()]); let mut go = |p: &mut Pads, v: i16| { event(&mut p.devs[0], 2, 3, v); p.settle(Mode::Fly); p.lever }; assert_eq!(go(&mut p, 32767), None); assert_eq!(go(&mut p, 32700), None, "a tremble"); assert_eq!(go(&mut p, -32767), Some(1.)); assert_eq!(go(&mut p, 32767), Some(0.)); assert!((go(&mut p, 0).unwrap() - 0.5).abs() < 0.01);
    }
    #[test] fn anything_can_be_bound() {
        let mut p = with(vec![stick(), dev("TWCS Throttle", false, &[0, 1, 2, 5], &[0x120, 0x121])]); p.devs[1].id = 1; assert_eq!(p.shown("Roll"), "Stick axis 1"); assert_eq!(p.shown("Throttle"), "Stick axis 4 or TWCS Throttle axis 3");
        p.listen(); event(&mut p.devs[1], 2, 2, -32767); let c = p.caught(true).unwrap(); assert_eq!(c, ("TWCS Throttle".into(), In::Minus(2))); p.bind("Throttle", Some(c)); assert_eq!(p.shown("Throttle"), "TWCS Throttle axis 3");
        p.listen(); event(&mut p.devs[0], 1, 1, 1); let c = p.caught(false).unwrap(); p.bind("G", Some(c)); assert!(p.shown("G") == "Stick button 2" && p.shown("V").is_empty() && p.shown("Space") == "Stick button 1"); p.bind("G", None); assert!(p.shown("G").is_empty());
        let s = serde_json::to_string(&p.binds).unwrap(); assert_eq!(serde_json::from_str::<Binds>(&s).unwrap(), p.binds); for (_, act) in p.binds.values().flatten().chain(&pad().standard()) { assert!(acts().iter().any(|a| a.0 == act) || AXES.iter().any(|a| a.0 == act), "{act}") }
    }
    /// A real device through the kernel: `python3 pkg/uinput.py` makes one.
    #[test] #[ignore] fn a_device_is_found() { let mut p = Pads::default(); let mut seen = std::collections::BTreeSet::new(); let (mut most, mut name) = (0f32, String::new()); for i in 0..300 { p.read(i as f64 * 0.1, Mode::Fly); if !p.found().is_empty() { name = p.found() } seen.extend(p.fresh.iter().map(|k| format!("{k:?}"))); most = most.max(p.axis("Pitch")); std::thread::sleep(std::time::Duration::from_millis(20)) } println!("{name}: {seen:?} pitch {most}"); assert!(!name.is_empty() && seen.contains("Space") && most > 0.9) }
}
#[cfg(all(test, windows))]
mod tests {
    /// What Windows says about a real device, each time it changes: `python3 pkg/uinput.py` makes one for Wine.
    #[test] #[ignore] fn a_device_is_seen() { use super::*; let mut p = Pads::default(); let mut was = String::new(); for i in 0..450 { p.read(i as f64 * 0.1, Mode::Menu); let s = p.devs.iter().map(|d| format!("{} {} game {} {:.2?} {:?} {:?}", d.id, d.name, d.game, d.axes, d.live, d.keys.iter().enumerate().filter(|k| *k.1).map(|k| k.0).collect::<Vec<_>>())).collect::<Vec<_>>().join(" | ") + &format!(" {:?}", p.fresh); if s != was { println!("{i}: {s}"); was = s } std::thread::sleep(std::time::Duration::from_millis(20)) } }
}

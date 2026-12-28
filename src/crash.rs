//! What is known about a crash. While the game runs, a small locked file says what it is doing, and it is emptied when the game is closed. So a start that finds something in it knows that the last game ended suddenly, even when the graphics driver took it down without a word.
//! Nothing is sent by itself: the player's browser opens a filled-in report on GitHub, and the player sends it or not.
use std::{fs::File, io::{Read, Seek, Write}, path::Path, sync::{atomic::{AtomicBool, AtomicU8, Ordering::Relaxed}, Mutex, MutexGuard, OnceLock}, thread::ThreadId};

pub const ISSUES: &str = "https://github.com/joelvwebb/pixcs/issues/new";
struct Run { file: File, head: String, place: String, fault: String }
impl Run {
    fn text(&self) -> String { format!("{}\nDoing: {}\n{}", self.head, self.place, self.fault) }
    fn write(&mut self) { let s = self.text(); let f = &mut self.file; let _ = f.set_len(0).and_then(|_| f.rewind()).and_then(|_| f.write_all(s.as_bytes())).and_then(|_| f.flush()); }
    /// None if another PixCS is running, which then keeps the file to itself. Also what the last game left behind.
    fn open(at: &Path) -> Option<(Run, String)> { if let Some(d) = at.parent() { let _ = std::fs::create_dir_all(d); } let mut file = File::options().read(true).write(true).create(true).truncate(false).open(at).ok()?; file.try_lock().ok()?; let mut old = vec![]; let _ = file.read_to_end(&mut old); Some((Run { file, head: head("not known yet"), place: "starting".into(), fault: String::new() }, String::from_utf8_lossy(&old).into_owned())) }
}
static RUN: Mutex<Option<Run>> = Mutex::new(None);
static LAST: Mutex<String> = Mutex::new(String::new());
static MAIN: OnceLock<ThreadId> = OnceLock::new();
/// How many ways to open the graphics there are, see `kinds` in vendor/miniquad/src/native/windows/wgl.rs.
const WAYS: u8 = 5;
/// The way this start goes; 0 is the usual one. `PLAIN`: the last start failed, so nothing that could have been to blame is used.
static WAY: AtomicU8 = AtomicU8::new(0);
static PLAIN: AtomicBool = AtomicBool::new(false);
static TRYING: AtomicBool = AtomicBool::new(false);
/// From what start.txt says, the way to go and whether the last start failed. A way that worked is kept.
fn way(said: &str) -> (u8, bool) { let mut s = said.split_whitespace(); let n = s.next().and_then(|n| n.parse().ok()).unwrap_or(0u8) % WAYS; if s.next() == Some("trying") { ((n + 1) % WAYS, true) } else { (n, false) } }
fn start_file() -> Option<std::path::PathBuf> { crate::log::place().map(|p| p.with_file_name("start.txt")) }
pub fn plain() -> bool { PLAIN.load(Relaxed) }
/// The game has been open for a while, or was closed as it should be: this way works.
pub fn started() { if TRYING.swap(false, Relaxed) { if let Some(p) = start_file() { let n = WAY.load(Relaxed); let _ = if n == 0 { std::fs::remove_file(p) } else { std::fs::write(p, format!("{n} good")) }; } } }
fn run() -> MutexGuard<'static, Option<Run>> { RUN.lock().unwrap_or_else(|e| e.into_inner()) }
fn head(card: &str) -> String { format!("PixCS {} on {} {}\nGraphics: {card}", crate::net::VERSION, std::env::consts::OS, std::env::consts::ARCH) }

/// Start to watch, before there is a window: a computer without the right graphics driver never gets further than that.
pub fn watch() {
    let Some(at) = crate::log::place().map(|p| p.with_file_name("last-run.txt")) else { return }; let Some((mut r, old)) = Run::open(&at) else { return };
    if !old.trim().is_empty() { let old = if old.contains("\nFault: ") { old } else { format!("{old}Fault: it ended without a word\n") }; let _ = std::fs::write(at.with_file_name("crash.txt"), &old); *LAST.lock().unwrap() = old }
    if let Some(p) = start_file().filter(|_| cfg!(not(target_os = "android"))) { let (n, bad) = way(&std::fs::read_to_string(&p).unwrap_or_default()); WAY.store(n, Relaxed); PLAIN.store(bad, Relaxed); TRYING.store(std::fs::write(p, format!("{n} trying")).is_ok(), Relaxed); if n > 0 && std::env::var_os("PIXCS_GL").is_none() { std::env::set_var("PIXCS_GL", n.to_string()) } r.place = format!("Starting, way {n}, the window") }
    r.write(); *run() = Some(r); #[cfg(not(target_os = "android"))] let _ = MAIN.set(std::thread::current().id());
    let usual = std::panic::take_hook(); std::panic::set_hook(Box::new(move |p| {
        usual(p); let what = p.payload().downcast_ref::<String>().cloned().or_else(|| p.payload().downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(); let at = p.location().map_or(String::new(), |l| format!(" at {}:{}", l.file(), l.line()));
        fault(&format!("{what}{at}\n{}", std::backtrace::Backtrace::force_capture()), MAIN.get() == Some(&std::thread::current().id()))
    }));
    #[cfg(windows)] win::listen();
}
/// The window is open: which graphics card and driver it uses.
pub fn card() {
    use macroquad::miniquad::gl::*; #[cfg(target_os = "android")] let _ = MAIN.set(std::thread::current().id());
    // SAFETY: the texts belong to the driver and stay; a null is caught
    let say = |n| unsafe { let p = glGetString(n); if p.is_null() { "?".into() } else { std::ffi::CStr::from_ptr(p as *const _).to_string_lossy().into_owned() } }; if let Some(r) = run().as_mut() { r.head = head(&format!("{}, {}, OpenGL {}", say(0x1f01), say(0x1f00), say(GL_VERSION))); r.write() }
}
/// What the player is doing now. Nothing at all: the game is off the screen, where Android may end it without a word.
pub fn doing(what: String) { if let Some(r) = run().as_mut().filter(|r| r.place != what) { r.place = what; if r.place.is_empty() && r.fault.is_empty() { let _ = r.file.set_len(0); } else { r.write() } } }
/// The game was closed as it should be. A fault in one of its helpers is still told at the next start.
pub fn over() { started(); if let Some(r) = run().take().filter(|r| r.fault.is_empty()) { let _ = r.file.set_len(0); } }
/// A step of the start, for the report.
pub fn step(what: &str) { doing(format!("Starting, way {}, {what}", WAY.load(Relaxed))) }
/// The report about the last game, once, if that ended suddenly.
pub fn last() -> Option<String> { let s = std::mem::take(&mut *LAST.lock().unwrap()); (!s.is_empty()).then_some(s) }
/// What anyone who reports something else would be asked about first.
pub fn about() -> String { run().as_ref().map_or_else(|| head("not known"), |r| format!("{}\nDoing: {}", r.head, r.place)) }

/// Whether a fault smells of the graphics driver: its own words, or the files of Intel, NVIDIA, AMD and Microsoft.
fn drivers(s: &str) -> bool { let s = s.to_lowercase(); ["wgl:", "graphics driver", "opengl32", "load shader", "compilationerror", "linkerror"].iter().any(|w| s.contains(w)) || s.split_once("windows error ").and_then(|(_, r)| r.split_once(" in ")).is_some_and(|(_, m)| ["ig", "nvogl", "ati", "amd"].iter().any(|w| m.starts_with(w))) }
fn fault(what: &str, all_over: bool) {
    let mut s = what.to_string(); for home in ["HOME", "USERPROFILE"].iter().filter_map(|n| std::env::var(n).ok()).filter(|h| h.len() > 3) { s = s.replace(&home, "~") }
    // a fault while the file is being written must not wait for itself
    let Some(text) = RUN.try_lock().ok().and_then(|mut r| r.as_mut().map(|r| { if r.fault.is_empty() { r.fault = format!("Fault: {s}\n"); r.write() } r.text() })) else { return }; if !all_over { return }
    #[cfg(target_os = "android")] { let _ = text; std::process::abort() }
    #[cfg(not(target_os = "android"))] { let kept = crate::log::place().map(|p| std::fs::write(p.with_file_name("crash.txt"), &text)); let _ = kept;
        let first = s.lines().next().unwrap_or(""); let ask = format!("PixCS has stopped because of an error:\n\n{}\n\n{}Shall your browser open a filled-in report for the makers? You can read it before you send it. The whole report is in the file {}.", first.chars().take(300).collect::<String>(), if drivers(&s) { "This comes from the graphics driver. The newest one from the website of Intel, AMD or NVIDIA often cures it. PixCS will also try another way at the next start.\n\n" } else { "" }, place());
        // another thread, because the window of this one would go on asking the broken game to draw
        if std::thread::spawn(move || yes(&ask)).join().unwrap_or(false) { crate::browse(&page(&text)); if let Some(r) = RUN.try_lock().ok().and_then(|mut r| r.take()) { let _ = r.file.set_len(0); } } }
}
pub fn place() -> &'static str { if cfg!(windows) { "%APPDATA%\\pixcs\\crash.txt" } else if cfg!(target_os = "android") { "crash.txt of the game" } else { "~/.local/share/pixcs/crash.txt" } }
#[cfg(all(unix, not(target_os = "android")))]
fn yes(ask: &str) -> bool { let to = |c: &str, a: &[&str]| std::process::Command::new(c).args(a).arg(ask).status().map(|s| s.success()); to("zenity", &["--question", "--no-markup", "--title=PixCS", "--text"]).or_else(|_| to("kdialog", &["--title", "PixCS", "--yesno"])).unwrap_or(false) }
#[cfg(windows)] use win::yes;

/// A page on GitHub with the report filled in. An address can hold about 2000 letters, so the list of calls is cut to those of the game itself and to what fits; the file has the rest.
pub fn page(report: &str) -> String {
    let code = |s: &str| s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>();
    let fault = report.lines().find_map(|l| l.strip_prefix("Fault: ")); let title: String = fault.map_or("Problem: ".into(), |f| format!("Crash: {}", f.chars().take(90).collect::<String>()));
    let mut url = format!("{ISSUES}?title={}&body={}", code(&title), code(&format!("What were you doing when it happened?\n\n\n{}```\n", if fault.is_some() { format!("The whole report is in {}. Please drag that file in here.\n\n", place()) } else { String::new() })));
    let (mut calls, end) = (false, code("```\n")); for l in report.lines() { let l = l.trim_end(); if l.trim() == "0: std::backtrace::Backtrace::create" || l.trim_start().starts_with("0: ") { calls = true } if l.is_empty() || calls && !l.contains("pixcs") { continue } let l = code(&format!("{}\n", l.chars().take(240).collect::<String>())); if url.len() + l.len() + end.len() > 2000 { break } url += &l } url + &end
}

#[cfg(windows)]
mod win {
    //! A message box, and the faults that no Rust code sees, such as one inside the graphics driver.
    use std::ffi::c_void;
    #[repr(C)] struct Record { code: u32, flags: u32, next: *const Record, at: *const c_void }
    #[repr(C)] struct Pointers { record: *const Record, state: *const c_void }
    #[link(name = "user32")] extern "system" { fn MessageBoxW(over: *const c_void, text: *const u16, title: *const u16, kind: u32) -> i32; }
    #[link(name = "kernel32")] extern "system" { fn SetUnhandledExceptionFilter(f: extern "system" fn(*const Pointers) -> i32) -> *const c_void; fn GetModuleHandleExW(flags: u32, at: *const c_void, m: *mut *const c_void) -> i32; fn GetModuleFileNameW(m: *const c_void, name: *mut u16, n: u32) -> u32; }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
    /// Yes or no, with the picture of an error and in front of everything else.
    pub fn yes(ask: &str) -> bool { unsafe { MessageBoxW(std::ptr::null(), wide(ask).as_ptr(), wide("PixCS").as_ptr(), 0x4 | 0x10 | 0x1_0000 | 0x4_0000) == 6 } }
    extern "system" fn hear(p: *const Pointers) -> i32 {
        // SAFETY: Windows gives a valid record, and the name is cut to the room there is
        let (code, at, name) = unsafe { let r = &*(*p).record; let (mut m, mut n) = (std::ptr::null(), [0u16; 260]); GetModuleHandleExW(6, r.at, &mut m); let k = GetModuleFileNameW(m, n.as_mut_ptr(), 260) as usize; (r.code, (r.at as usize).wrapping_sub(m as usize), String::from_utf16_lossy(&n[..k.min(260)])) };
        super::fault(&format!("Windows error {code:08X} in {} at {at:X}\n{}", name.rsplit('\\').next().unwrap_or(""), std::backtrace::Backtrace::force_capture()), true); 1
    }
    pub fn listen() { unsafe { SetUnhandledExceptionFilter(hear); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_sudden_end_is_noticed_and_a_good_one_is_not() {
        let d = std::env::temp_dir().join(format!("pixcs-crash-{}", std::process::id())); let at = d.join("last-run.txt"); let (mut r, old) = Run::open(&at).unwrap(); assert!(old.is_empty()); (r.place, r.fault) = ("flying".into(), "Fault: too bad\n".into()); r.write(); r.place = "x".into(); r.write(); assert!(Run::open(&at).is_none(), "two games share one file");
        drop(r); let (r, old) = Run::open(&at).unwrap(); assert!(old.ends_with("Doing: x\nFault: too bad\n"), "{old}"); r.file.set_len(0).unwrap(); drop(r); assert!(Run::open(&at).unwrap().1.is_empty()); std::fs::remove_dir_all(d).unwrap()
    }
    #[test] fn a_start_that_fails_is_not_repeated() { assert_eq!(["", "0 trying", "1 good", "4 trying", "9 good", "what?"].map(way), [(0, false), (1, true), (1, false), (0, true), (4, false), (0, false)]) }
    #[test] fn a_driver_is_known_by_its_words() { for s in ["WGL: this graphics driver has no OpenGL 3", "Failed to load shader: x", "Windows error C0000005 in igxelpicd64.dll at 4F", "Windows error C0000005 in nvoglv64.dll at 1"] { assert!(drivers(s), "{s}") } for s in ["index 5 out of 3 at src/sim.rs", "Windows error C0000005 in PixCS.exe at 4F"] { assert!(!drivers(s), "{s}") } }
    #[test] fn a_report_fits_in_an_address() {
        let calls: String = (0..90).map(|i| format!("  {i}: {}::some::place{i}\n             at src/x.rs:{i}\n", if i % 2 == 0 { "pixcs" } else { "core" })).collect(); let s = page(&format!("{}\nDoing: Fly & <fight>\nFault: index 5 out of 3 at src/sim.rs:9\n{calls}", head("Some Card")));
        assert!(s.len() <= 2000 && s.starts_with(ISSUES) && s.contains("title=Crash%3A%20index%205") && s.contains("Some%20Card") && s.contains("Fly%20%26%20%3Cfight%3E") && s.contains("place2%0A") && !s.contains("core") && s.ends_with("%60%60%60%0A"), "{s}"); assert!(page(&about()).contains("title=Problem"))
    }
}

//! Android: what only its Java side can do is asked for at a door on this device: https, opening a page, and leaving. The key keeps other apps out. See pkg/android/Door.java.
use std::{io::{Read, Write}, net::TcpStream, time::Duration};
/// Ask for something. The answer is one line, and after "tls <name> <port>" the encrypted line itself follows.
pub fn door(what: &str) -> Result<TcpStream, String> {
    let bad = |e: std::io::Error| format!("Android did not answer. {e}"); let at = std::env::var("PIXCS_DOOR").map_err(|_| "Android did not answer.")?; let (port, key) = at.split_once(' ').ok_or("Android did not answer.")?;
    let mut l = TcpStream::connect(("127.0.0.1", port.parse().map_err(|_| "Android did not answer.")?)).map_err(bad)?; l.set_read_timeout(Some(Duration::from_secs(20))).map_err(bad)?; l.write_all(format!("{key} {what}\n").as_bytes()).map_err(bad)?;
    let (mut s, mut b) = (vec![], [0]); while s.len() < 400 { l.read_exact(&mut b).map_err(bad)?; if b[0] == b'\n' { break } s.push(b[0]) } let s = String::from_utf8_lossy(&s).into_owned(); if s == "ok" { Ok(l) } else { Err(s) }
}
pub fn line(l: TcpStream) -> TcpStream { l }
/// The line is encrypted already when it comes out of the door.
pub struct Tls; impl Tls { pub fn new(l: TcpStream, _: &str) -> Result<TcpStream, String> { Ok(l) } }

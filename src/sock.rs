//! The line between a game and a server: a WebSocket, because that passes through web proxies such as a Cloudflare tunnel, and encrypted by the system's own library when the address is https.
use std::{io::{Error, Read, Write}, net::{TcpStream, ToSocketAddrs}, time::Duration};

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0]; let mut v = data.to_vec(); v.push(128); while v.len() % 64 != 56 { v.push(0) } v.extend((data.len() as u64 * 8).to_be_bytes());
    for block in v.chunks(64) {
        let mut w = [0u32; 80]; for i in 0..80 { w[i] = if i < 16 { u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap()) } else { (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1) } } let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, w) in w.iter().enumerate() { let (f, k) = match i / 20 { 0 => (b & c | !b & d, 0x5a827999), 1 => (b ^ c ^ d, 0x6ed9eba1), 2 => (b & c | b & d | c & d, 0x8f1bbcdc), _ => (b ^ c ^ d, 0xca62c1d6u32) }; let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*w); (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t) }
        for (h, x) in h.iter_mut().zip([a, b, c, d, e]) { *h = h.wrapping_add(x) }
    } let mut out = [0; 20]; for (i, x) in h.iter().enumerate() { out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes()) } out
}
pub(crate) fn base64(v: &[u8]) -> String { const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; v.chunks(3).flat_map(|c| { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; (0..4).map(move |i| if i > c.len() { '=' } else { A[(n >> (18 - 6 * i) & 63) as usize] as char }) }).collect() }
pub(crate) fn unbase64(s: &str) -> Option<Vec<u8>> { let s = s.trim_end_matches('='); let v: Vec<u32> = s.bytes().map(|b| Some(match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' => 62, b'/' => 63, _ => return None } as u32)).collect::<Option<_>>()?; Some(v.chunks(4).flat_map(|c| { let n = c.iter().enumerate().fold(0, |n, (i, x)| n | x << (18 - 6 * i)); (0..c.len() - 1).map(move |i| (n >> (16 - 8 * i)) as u8) }).collect()) }
/// The answer that proves a server knows what a WebSocket is.
pub fn accept(key: &str) -> String { base64(&sha1(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes())) }
/// One message as it goes over the line. What a game sends has to be masked, by the rules of the protocol.
pub fn frame(s: &[u8], game: bool) -> Vec<u8> {
    let m = if game { 128 } else { 0 }; let mut v = vec![0x81]; match s.len() { n @ 0..=125 => v.push(n as u8 | m), n @ 126..=65535 => { v.push(126 | m); v.extend((n as u16).to_be_bytes()) } n => { v.push(127 | m); v.extend((n as u64).to_be_bytes()) } }
    if game { let k: [u8; 4] = crate::net::secret().as_bytes()[..4].try_into().unwrap(); v.extend(k); v.extend(s.iter().enumerate().map(|(i, b)| b ^ k[i % 4])) } else { v.extend(s) } v
}
/// Puts the lines back together from whatever pieces come in.
#[derive(Default)]
pub struct Lines { raw: Vec<u8>, text: Vec<u8> }
impl Lines {
    /// The lines that are complete now, or None when the other side has said goodbye or sends more than `most` bytes at once.
    pub fn take(&mut self, got: &[u8], most: usize) -> Option<Vec<Vec<u8>>> {
        self.raw.extend(got); let mut at = 0; loop {
            let v = &self.raw[at..]; if v.len() < 2 { break } let masked = v[1] & 128 != 0; let (n, head) = match v[1] & 127 { 126 if v.len() >= 4 => (u16::from_be_bytes([v[2], v[3]]) as usize, 4), 127 if v.len() >= 10 => (usize::try_from(u64::from_be_bytes(v[2..10].try_into().unwrap())).ok()?, 10), 126 | 127 => break, n => (n as usize, 2) };
            if n > most { return None } let from = head + if masked { 4 } else { 0 }; if v.len() < from + n { break } match v[0] & 15 { 0..=2 => for i in 0..n { self.text.push(v[from + i] ^ if masked { v[head + i % 4] } else { 0 }) }, 8 => return None, _ => {} } at += from + n        // pings need no answer: both sides talk every few seconds anyway
        } self.raw.drain(..at); let end = self.text.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1); let lines = self.text[..end].split(|b| *b == b'\n').filter(|l| !l.is_empty()).map(|l| l.to_vec()).collect(); self.text.drain(..end); (self.text.len() <= most).then_some(lines)
    }
}

/// Where an address leads: encrypted or not, name and port. A name out on the internet means https; a number or a name at home means the server's own port.
pub fn address(s: &str) -> (bool, String, u16) {
    let s = s.trim(); let (scheme, rest) = s.split_once("://").map_or(("", s), |p| (p.0, p.1)); let rest = rest.split(['/', '?']).next().unwrap_or(""); let (name, port) = match rest.rsplit_once(':').and_then(|p| Some((p.0, p.1.parse().ok()?))) { Some((n, p)) => (n, Some(p)), None => (rest, None) };
    let home = !name.contains('.') || name.parse::<std::net::IpAddr>().is_ok() || [".local", ".lan", ".home"].iter().any(|e| name.ends_with(e)); let safe = scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("wss") || scheme.is_empty() && port.is_none() && !home; (safe, name.into(), port.unwrap_or(if safe { 443 } else { crate::net::PORT }))
}
/// An address for everybody, written in one way, as the list on the website keeps it. None when it only leads somewhere at home.
pub fn public(s: &str) -> Option<String> {
    let (safe, name, port) = address(s); let name = name.to_lowercase(); let ok = name.contains('.') && !name.starts_with(['.', '-']) && !name.ends_with(['.', '-']) && name.len() < 250 && name.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c)) && ![".local", ".lan", ".home"].iter().any(|e| name.ends_with(e));
    if !ok || name.parse::<std::net::Ipv4Addr>().is_ok_and(|a| a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified()) || port < 1024 && port != 80 && port != 443 { return None } Some(match (safe, port) { (true, 443) => format!("https://{name}"), (true, _) => format!("https://{name}:{port}"), _ => format!("http://{name}:{port}") })
}
// The encryption that the system brings along.
#[cfg(all(unix, not(target_os = "android")))] #[path = "sock_unix.rs"] mod tls;
#[cfg(target_os = "android")] #[path = "sock_android.rs"] mod tls;
#[cfg(target_os = "android")] pub use tls::door;
#[cfg(windows)] #[path = "sock_win.rs"] mod tls;
pub trait Pipe: Read + Write + Send {} impl<T: Read + Write + Send> Pipe for T {}

/// Open a line to a server: connect, encrypt if asked to, and turn the web request into a WebSocket. Also gives the bare line, to close it with.
fn open(at: &str) -> std::result::Result<(Box<dyn Pipe>, TcpStream, String), String> {
    let (safe, name, port) = address(at); let bad = |e: Error| format!("No answer from {name}. {e}"); let none = format!("There is no server called {name}."); if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c)) { return Err("Type the address of the server first, such as https://pixcs.example.com".into()) }
    let mut line = Err(none.clone()); for a in (name.as_str(), port).to_socket_addrs().map_err(|_| none)? { line = TcpStream::connect_timeout(&a, Duration::from_secs(5)).map_err(bad); if line.is_ok() { break } } let line = line?; #[cfg(target_os = "android")] let line = if safe { tls::door(&format!("tls {name} {port}"))? } else { line };
    let wait = Some(Duration::from_secs(8)); line.set_nodelay(true).and(line.set_read_timeout(wait)).and(line.set_write_timeout(wait)).map_err(bad)?; let bare = line.try_clone().map_err(bad)?; let line = tls::line(line); let pipe: Box<dyn Pipe> = if safe { Box::new(tls::Tls::new(line, &name)?) } else { Box::new(line) }; Ok((pipe, bare, name))
}
/// The website of the game. It has the number of the newest release in a small file.
pub const SITE: &str = "https://pixcs.joelvwebb.com";
fn parts(v: &str) -> Option<[u32; 3]> { let v: Vec<u32> = v.trim().split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?; v.try_into().ok() }
/// Fetch a small file from the website: its name and the whole answer. Nothing is sent but the version of this program.
pub fn fetch(at: &str, path: &str, most: usize) -> std::result::Result<(String, String, u32), String> {
    let (mut pipe, _, name) = open(at)?; let t = std::time::Instant::now(); let mut ms = 0; write!(pipe, "GET {path} HTTP/1.1\r\nHost: {name}\r\nUser-Agent: PixCS/{}\r\nConnection: close\r\n\r\n", crate::net::VERSION).map_err(|_| format!("{name} did not answer."))?;
    let (mut got, mut b) = (vec![], [0; 1024]); while got.len() < most { match pipe.read(&mut b) { Ok(n) if n > 0 => { if got.is_empty() { ms = t.elapsed().as_millis() as u32 } got.extend(&b[..n]) }, _ => break } } Ok((name, String::from_utf8_lossy(&got).into(), ms))
}
/// The servers that want to be seen, as website/servers.php tells them.
pub fn listed() -> std::result::Result<String, String> { let (name, s, _) = fetch(SITE, "/servers.php", 1 << 18)?; s.split_once("\r\n\r\n").filter(|p| p.0.split(' ').nth(1) == Some("200")).map(|p| p.1.into()).ok_or(format!("{name} has no list of servers at the moment.")) }
/// What the website says is the newest release, if that is newer than this one. Nothing is sent but the version of this program.
pub fn newer() -> std::result::Result<Option<String>, String> {
    let (name, got, _) = fetch(SITE, "/version.txt", 8192)?; newest(&got, crate::net::VERSION).ok_or(format!("{name} did not say which release is the newest."))
}
fn newest(answer: &str, mine: &str) -> Option<Option<String>> { let (head, body) = answer.split_once("\r\n\r\n")?; let v = parts(body).filter(|_| head.split(' ').nth(1) == Some("200"))?; Some((v > parts(mine)?).then(|| body.trim().into())) }
/// Call a server of the game.
pub fn dial(at: &str) -> std::result::Result<(Box<dyn Pipe>, TcpStream), String> {
    let (mut pipe, bare, name) = open(at)?; let safe = address(at).0; let bad = |e: Error| format!("No answer from {name}. {e}");
    let key = base64(&crate::net::secret().as_bytes()[..16]); write!(pipe, "GET /play HTTP/1.1\r\nHost: {name}\r\nUser-Agent: PixCS/{}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: {key}\r\n\r\n", crate::net::VERSION).map_err(bad)?;
    let (mut head, mut b) = (vec![], [0]); while !head.ends_with(b"\r\n\r\n") { if head.len() > 16000 || pipe.read(&mut b).map_err(bad)? == 0 { return Err(format!("{name} does not answer like a PixCS server.")) } head.push(b[0]) } let head = String::from_utf8_lossy(&head);
    match head.split(' ').nth(1).unwrap_or("") { "101" if head.contains(&accept(&key)) => {} "502" | "503" | "504" | "521" | "522" | "523" | "530" => return Err(format!("{name} is there, but the PixCS server behind it is not running.")), "301" | "302" | "307" | "308" if !safe => return Err(format!("{name} wants a safe line. Type https:// in front of it.")), "302" | "403" => return Err(format!("{name} does not let the game through. Something in front of the server asks for a login or a check.")), _ => return Err(format!("{name} does not answer like a PixCS server.")) }
    bare.set_read_timeout(Some(Duration::from_millis(8))).map_err(bad)?; Ok((pipe, bare))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn a_newer_release_is_seen() {
        let say = |v: &str| newest(&format!("HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\n{v}\n"), "1.2.9"); assert_eq!(say("1.10.0"), Some(Some("1.10.0".into()))); assert_eq!(say("1.2.9"), Some(None)); assert_eq!(say("1.2.0"), Some(None));
        for v in ["", "soon", "1.3", "1.3.0.1", "<html>"] { assert_eq!(say(v), None, "{v}") } assert_eq!(newest("HTTP/1.1 404 Not Found\r\n\r\n9.9.9", "1.2.9"), None);
    }
    #[test] fn only_public_addresses_are_listed() {
        for (s, w) in [("pixcs.Example.com", "https://pixcs.example.com"), ("https://a.b/", "https://a.b"), ("8.8.8.8", "http://8.8.8.8:19981"), ("http://a.b:4000", "http://a.b:4000")] { assert_eq!(public(s).as_deref(), Some(w)) } for s in ["", "server", "192.168.1.20", "10.0.0.1:19981", "127.0.0.1", "box.local", "a.b:22", "a b.c", "<x>.y"] { assert_eq!(public(s), None, "{s}") }
    }
    #[test] #[ignore] fn the_site_answers() { println!("{:?}", newer()) }
    #[test] fn the_line_speaks_websocket() {
        assert_eq!(accept("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");      // the example in RFC 6455
        for game in [true, false] { for n in [1, 125, 126, 70000] { let mut s = vec![b'x'; n]; s.push(b'\n'); let all: Vec<u8> = [frame(&s, game), vec![0x89, 0], frame(b"end\n", game)].concat(); let mut l = Lines::default(); let mut got = vec![]; for c in all.chunks(997) { got.extend(l.take(c, 80000).unwrap()) } assert!(got.len() == 2 && got[0].len() == n && got[1] == b"end"); assert!(n < 1000 || Lines::default().take(&all, 1000).is_none()) } } assert!(Lines::default().take(&[0x88, 0], 99).is_none());
        for (s, safe, name, port) in [("https://pixcs.example.com/", true, "pixcs.example.com", 443), ("pixcs.example.com", true, "pixcs.example.com", 443), ("wss://a.b:8443/play", true, "a.b", 8443), ("192.168.0.5", false, "192.168.0.5", 19981), ("http://192.168.0.5:81/admin", false, "192.168.0.5", 81), ("casa", false, "casa", 19981), ("casa.local", false, "casa.local", 19981), ("pc.example.com:19981", false, "pc.example.com", 19981)] { assert_eq!(address(s), (safe, name.to_string(), port), "{s}") } assert!(dial("not a name").is_err());
    }
    /// The system's encryption against real web servers:  PIXCS_TLS=example.com,expired.badssl.com cargo test safe_lines -- --ignored --nocapture
    #[test] #[ignore] fn safe_lines() { for name in std::env::var("PIXCS_TLS").unwrap().split(',') {
        let line = TcpStream::connect((name, 443)).unwrap(); line.set_read_timeout(Some(Duration::from_secs(8))).unwrap(); let bare = line.try_clone().unwrap(); let mut t = match tls::Tls::new(tls::line(line), name) { Ok(t) => t, Err(e) => { println!("{name}: {e}"); continue } }; bare.set_read_timeout(Some(Duration::from_millis(8))).unwrap();
        write!(t, "GET / HTTP/1.1\r\nHost: {name}\r\nConnection: close\r\n\r\n").unwrap(); let (mut n, mut waits, mut b, from) = (0, 0, [0; 5000], std::time::Instant::now()); loop { match t.read(&mut b) { Ok(0) => break, Ok(k) => n += k, Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) && from.elapsed().as_secs() < 9 => waits += 1, Err(e) => { println!("{name}: {e}"); break } } } println!("{name}: {n} bytes, {waits} short waits in {} ms", from.elapsed().as_millis());
    } }
    /// To see what the game makes of an address:  PIXCS_DIAL=https://... cargo test the_address -- --ignored --nocapture
    #[test] #[ignore] fn the_address() { for a in std::env::var("PIXCS_DIAL").unwrap().split(',') { println!("{a}: {}", dial(a).err().unwrap_or("joined".into())) } }
}

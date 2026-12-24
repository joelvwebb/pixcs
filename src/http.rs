//! As much of a web server as the phone link and the game server's admin page need.
use std::io::{BufRead, BufReader, Read, Result, Write};
use std::net::TcpStream;
pub struct Ask { pub what: (String, String), head: Vec<String>, pub body: Vec<u8> }
impl Ask {
    pub fn field(&self, k: &str) -> Option<&str> { self.head.iter().skip(1).filter_map(|h| h.split_once(':')).find(|h| h.0.eq_ignore_ascii_case(k)).map(|h| h.1.trim()) }
    /// The other side wants the line closed after the answer.
    pub fn last(&self) -> bool { self.field("Connection").is_some_and(|c| c.eq_ignore_ascii_case("close")) }
}
/// The next request, or None when the line is closed or what comes is no request with at most `most` bytes in it.
pub fn ask(r: &mut BufReader<TcpStream>, most: usize) -> Result<Option<Ask>> {
    let mut head = vec![]; let mut line = String::new(); let mut room = r.take(8192); loop { line.clear(); if room.read_line(&mut line)? == 0 { return Ok(None) } if line.trim_end().is_empty() { break } head.push(line.trim_end().to_string()) }
    let mut words = head.first().map_or("", |h| h.as_str()).split(' '); let what = (words.next().unwrap_or("").into(), words.next().unwrap_or("").into()); let mut q = Ask { what, head, body: vec![] };
    let n = q.field("Content-Length").and_then(|n| n.parse::<usize>().ok()).unwrap_or(0); if n > most || q.field("Transfer-Encoding").is_some() { return Ok(None) } q.body = vec![0; n]; r.read_exact(&mut q.body)?; Ok(Some(q))
}
pub fn answer(out: &mut TcpStream, code: &str, kind: &str, data: &[u8]) -> Result<()> {
    write!(out, "HTTP/1.1 {code}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: {}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\n\r\n", data.len(), if kind == "image/png" { "max-age=3600" } else { "no-store" })?; out.write_all(data)
}

//! https on Windows: Schannel. The certificate and the name on it are checked here once more, because not every Schannel does it by itself (the one in Wine does not).
// shortcut: speaks TLS 1.2 only, move to SCH_CREDENTIALS when a server insists on 1.3.
use std::{ffi::c_void, io::{Error, ErrorKind, Read, Result, Write}, net::TcpStream, os::windows::io::AsRawSocket, mem::size_of, ptr::{null, null_mut}};

#[repr(C)] #[derive(Clone, Copy)] struct Handle(usize, usize);
#[repr(C)] struct Buf { n: u32, kind: u32, p: *mut c_void }
#[repr(C)] struct Bufs { version: u32, n: u32, p: *mut Buf }
#[repr(C)] #[derive(Default)] struct Sizes { head: u32, tail: u32, most: u32, bufs: u32, block: u32 }
#[repr(C)] struct Cred { version: u32, creds: u32, cred: *mut c_void, root: *mut c_void, mappers: u32, mapper: *mut c_void, algs: u32, alg: *mut c_void, protocols: u32, weakest: u32, strongest: u32, lifespan: u32, flags: u32, format: u32 }
#[repr(C)] struct Poll { socket: usize, events: i16, got: i16 }
#[link(name = "secur32")] extern "system" {
    fn AcquireCredentialsHandleW(who: *const u16, package: *const u16, usage: u32, id: *const c_void, auth: *const Cred, f: *const c_void, arg: *const c_void, cred: *mut Handle, until: *mut i64) -> i32;
    fn InitializeSecurityContextW(cred: *const Handle, ctx: *const Handle, name: *const u16, req: u32, r1: u32, rep: u32, input: *const Bufs, r2: u32, new: *mut Handle, out: *mut Bufs, attr: *mut u32, until: *mut i64) -> i32;
    fn QueryContextAttributesW(ctx: *const Handle, what: u32, to: *mut c_void) -> i32;
    fn EncryptMessage(ctx: *const Handle, qop: u32, b: *mut Bufs, seq: u32) -> i32;
    fn DecryptMessage(ctx: *const Handle, b: *mut Bufs, seq: u32, qop: *mut u32) -> i32;
    fn FreeContextBuffer(p: *mut c_void) -> i32; fn DeleteSecurityContext(ctx: *const Handle) -> i32; fn FreeCredentialsHandle(cred: *const Handle) -> i32;
}
#[repr(C)] struct Cert { kind: u32, code: *const u8, n: u32, info: *const c_void, store: *mut c_void }
#[repr(C)] struct Chain { size: u32, want: Use }
#[repr(C)] struct Use { kind: u32, list: Uses }
#[repr(C)] struct Uses { n: u32, ids: *const *const u8 }
#[repr(C)] struct Https { size: u32, who: u32, skip: u32, name: *const u16 }
#[repr(C)] struct Ask { size: u32, flags: u32, extra: *const Https }
#[repr(C)] struct Verdict { size: u32, error: u32, chain: i32, link: i32, extra: *mut c_void }
#[link(name = "crypt32")] extern "system" {
    fn CertGetCertificateChain(engine: *const c_void, cert: *const Cert, time: *const c_void, more: *mut c_void, how: *const Chain, flags: u32, r: *const c_void, to: *mut *mut c_void) -> i32;
    fn CertVerifyCertificateChainPolicy(policy: usize, chain: *const c_void, ask: *const Ask, says: *mut Verdict) -> i32;
    fn CertFreeCertificateChain(chain: *const c_void); fn CertFreeCertificateContext(cert: *const Cert) -> i32;
}
/// Nothing, or the number of what is wrong: with the chain of signatures up to a root that Windows trusts, the dates, the purpose or the name.
unsafe fn distrust(ctx: &Handle, host: &[u16]) -> Option<u32> {
    let mut cert: *mut Cert = null_mut(); if QueryContextAttributesW(ctx, 0x53, &mut cert as *mut _ as *mut c_void) != 0 || cert.is_null() { return Some(0x80090322) }
    let server = [b"1.3.6.1.5.5.7.3.1\0".as_ptr()]; let how = Chain { size: size_of::<Chain>() as u32, want: Use { kind: 0, list: Uses { n: 1, ids: server.as_ptr() } } }; let mut chain = null_mut(); let mut says = Verdict { size: size_of::<Verdict>() as u32, error: 0x800b0109, chain: 0, link: 0, extra: null_mut() };
    if CertGetCertificateChain(null(), cert, null(), (*cert).store, &how, 0, null(), &mut chain) != 0 {
        let https = Https { size: size_of::<Https>() as u32, who: 2, skip: 0, name: host.as_ptr() }; let ask = Ask { size: size_of::<Ask>() as u32, flags: 0, extra: &https };
        if CertVerifyCertificateChainPolicy(4, chain, &ask, &mut says) == 0 { says.error = 0x800b0109 } CertFreeCertificateChain(chain) }
    CertFreeCertificateContext(cert); (says.error != 0).then_some(says.error)
}
#[link(name = "ws2_32")] extern "system" { fn WSAPoll(p: *mut Poll, n: u32, ms: i32) -> i32; }
const EMPTY: u32 = 0; const DATA: u32 = 1; const TOKEN: u32 = 2; const EXTRA: u32 = 5; const TAIL: u32 = 6; const HEAD: u32 = 7;
const INCOMPLETE: i32 = 0x80090318u32 as i32; const CONTINUE: i32 = 0x90312; const GOODBYE: i32 = 0x90317;

/// Windows rounds short read timeouts up to half a second, and a socket that ran into one is not to be used again. So ask first whether anything has come.
pub struct Line(TcpStream);
pub fn line(l: TcpStream) -> Line { Line(l) }
impl Read for Line { fn read(&mut self, b: &mut [u8]) -> Result<usize> {
    let ms = self.0.read_timeout()?.map_or(-1, |t| t.as_millis() as i32); let mut p = Poll { socket: self.0.as_raw_socket() as usize, events: 0x100, got: 0 };
    match unsafe { WSAPoll(&mut p, 1, ms) } { 0 => Err(ErrorKind::TimedOut.into()), n if n < 0 => Err(Error::last_os_error()), _ => self.0.read(b) }
} }
impl Write for Line { fn write(&mut self, b: &[u8]) -> Result<usize> { self.0.write(b) } fn flush(&mut self) -> Result<()> { Ok(()) } }

/// `raw` came in and still has to be decrypted, `plain` is decrypted and not yet read.
pub struct Tls { line: Line, cred: Handle, ctx: Option<Handle>, sizes: Sizes, raw: Vec<u8>, plain: Vec<u8> }
impl Drop for Tls { fn drop(&mut self) { unsafe { if let Some(c) = &self.ctx { DeleteSecurityContext(c); } FreeCredentialsHandle(&self.cred); } } }
fn buf(kind: u32, b: &mut [u8]) -> Buf { Buf { n: b.len() as u32, kind, p: b.as_mut_ptr() as *mut c_void } }
fn bufs(b: &mut [Buf]) -> Bufs { Bufs { version: 0, n: b.len() as u32, p: b.as_mut_ptr() } }
impl Tls {
    /// Shake hands and make sure that the server is who the address says.
    pub fn new(line: Line, name: &str) -> std::result::Result<Tls, String> { unsafe {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>(); let (host, package) = (wide(name), wide("Microsoft Unified Security Protocol Provider")); let none = null_mut(); let silent = || format!("{name} does not answer with https.");
        let how = Cred { version: 4, creds: 0, cred: none, root: none, mappers: 0, mapper: none, algs: 0, alg: none, protocols: 0x800, weakest: 0, strongest: 0, lifespan: 0, flags: 0x400030, format: 0 };      // TLS 1.2; strong ciphers, check the certificate, send none of ours
        let (mut cred, mut until) = (Handle(0, 0), 0); let e = AcquireCredentialsHandleW(null(), package.as_ptr(), 2, null(), &how, null(), null(), &mut cred, &mut until); if e != 0 { return Err(format!("Windows could not start a safe line (error {e:08x}).")) }
        let mut t = Tls { line, cred, ctx: None, sizes: Sizes::default(), raw: vec![], plain: vec![] }; let mut hungry = false; loop {
            if hungry { t.fill().ok().filter(|n| *n > 0).ok_or_else(silent)?; }
            let mut input = [buf(TOKEN, &mut t.raw), buf(EMPTY, &mut [])]; let mut out = [buf(TOKEN, &mut [])]; out[0].p = none; let (first, mut new, mut attr) = (t.ctx.is_none(), t.ctx.unwrap_or(Handle(0, 0)), 0); let (i, mut o) = (bufs(&mut input), bufs(&mut out));
            let e = InitializeSecurityContextW(&t.cred, t.ctx.as_ref().map_or(null(), |c| c), host.as_ptr(), 0x811c, 0, 0, if first { null() } else { &i }, 0, &mut new, &mut o, &mut attr, &mut until);      // 0x811c: a stream, encrypted, in order, with memory from Windows
            if first && e >= 0 { t.ctx = Some(new) }
            if !out[0].p.is_null() { let sent = t.line.write_all(std::slice::from_raw_parts(out[0].p as *const u8, out[0].n as usize)); FreeContextBuffer(out[0].p); sent.map_err(|_| silent())? }
            if e == INCOMPLETE { hungry = true; continue } if e != 0 && e != CONTINUE { return Err(match e as u32 { 0x80090322 | 0x80090325 | 0x80090327 | 0x80090328 | 0x80090349 | 0x800b0100..=0x800b01ff => format!("The certificate of {name} is not valid, so the game does not trust it (Windows error {e:08x})."), _ => silent() }) }
            if !first { let rest = if input[1].kind == EXTRA { input[1].n as usize } else { 0 }; t.raw.drain(..t.raw.len() - rest); } hungry = t.raw.is_empty(); if e == 0 { break }
        }
        if let Some(e) = distrust(t.ctx.as_ref().unwrap(), &host) { return Err(format!("The certificate of {name} is not valid, so the game does not trust it (Windows error {e:08x}).")) }
        if QueryContextAttributesW(t.ctx.as_ref().unwrap(), 4, &mut t.sizes as *mut _ as *mut c_void) != 0 { return Err(silent()) } Ok(t)
    } }
    fn fill(&mut self) -> Result<usize> { let mut b = [0; 1 << 14]; let n = self.line.read(&mut b)?; self.raw.extend(&b[..n]); Ok(n) }
}
impl Read for Tls { fn read(&mut self, b: &mut [u8]) -> Result<usize> { loop {
    if !self.plain.is_empty() { let n = b.len().min(self.plain.len()); b[..n].copy_from_slice(&self.plain[..n]); self.plain.drain(..n); return Ok(n) }
    if self.raw.is_empty() { if self.fill()? == 0 { return Ok(0) } }
    let mut v = [buf(DATA, &mut self.raw), buf(EMPTY, &mut []), buf(EMPTY, &mut []), buf(EMPTY, &mut [])]; let mut all = bufs(&mut v);
    match unsafe { DecryptMessage(self.ctx.as_ref().unwrap(), &mut all, 0, null_mut()) } {
        0 => { for q in v.iter().filter(|q| q.kind == DATA) { self.plain.extend(unsafe { std::slice::from_raw_parts(q.p as *const u8, q.n as usize) }) } let rest = v.iter().find(|q| q.kind == EXTRA).map_or(0, |q| q.n as usize); self.raw.drain(..self.raw.len() - rest); }
        INCOMPLETE => if self.fill()? == 0 { return Ok(0) }, GOODBYE => return Ok(0), _ => return Err(Error::other("the encrypted line broke")) }
} } }
impl Write for Tls {
    fn write(&mut self, b: &[u8]) -> Result<usize> {
        if b.is_empty() { return Ok(0) } let n = b.len().min(self.sizes.most as usize); let (h, t) = (self.sizes.head as usize, self.sizes.tail as usize); let mut m = vec![0; h + n + t]; m[h..h + n].copy_from_slice(&b[..n]); let (head, rest) = m.split_at_mut(h); let (data, tail) = rest.split_at_mut(n);
        let mut v = [buf(HEAD, head), buf(DATA, data), buf(TAIL, tail), buf(EMPTY, &mut [])]; let mut all = bufs(&mut v); if unsafe { EncryptMessage(self.ctx.as_ref().unwrap(), 0, &mut all, 0) } != 0 { return Err(Error::other("the encrypted line broke")) }
        let full = v[..3].iter().map(|q| q.n as usize).sum::<usize>(); self.line.write_all(&m[..full])?; Ok(n)
    }
    fn flush(&mut self) -> Result<()> { Ok(()) }
}

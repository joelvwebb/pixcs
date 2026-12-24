//! https on Linux: OpenSSL.
use std::{ffi::{c_char, c_int, c_long, c_void, CString}, io::{Error, ErrorKind, Read, Result, Write}, net::TcpStream, os::fd::AsRawFd};

pub fn line(l: TcpStream) -> TcpStream { l }
extern "C" { fn dlopen(name: *const c_char, how: c_int) -> *mut c_void; fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void; }
macro_rules! openssl { ($($name:ident($($t:ty),*) -> $r:ty;)*) => {
    #[allow(non_snake_case)] #[derive(Clone, Copy)] struct OpenSsl { $($name: unsafe extern "C" fn($($t),*) -> $r),* }
    /// OpenSSL is looked up when it is needed, so the server and a game at home do without it.
    fn openssl() -> Option<&'static OpenSsl> { static L: std::sync::OnceLock<Option<OpenSsl>> = std::sync::OnceLock::new(); L.get_or_init(|| unsafe { let lib = dlopen(c"libssl.so.3".as_ptr(), 2); if lib.is_null() { return None } Some(OpenSsl { $($name: { let p = dlsym(lib, CString::new(stringify!($name)).unwrap().as_ptr()); if p.is_null() { return None } std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($t),*) -> $r>(p) }),* }) }).as_ref() }
} }
type P = *mut c_void;
openssl! { TLS_client_method() -> P; SSL_CTX_new(P) -> P; SSL_CTX_ctrl(P, c_int, c_long, P) -> c_long; SSL_CTX_set_default_verify_paths(P) -> c_int; SSL_CTX_set_verify(P, c_int, P) -> (); SSL_CTX_free(P) -> (); SSL_new(P) -> P; SSL_set1_host(P, *const c_char) -> c_int; SSL_ctrl(P, c_int, c_long, P) -> c_long; SSL_set_fd(P, c_int) -> c_int; SSL_connect(P) -> c_int; SSL_get_verify_result(P) -> c_long; SSL_read(P, P, c_int) -> c_int; SSL_write(P, *const c_void, c_int) -> c_int; SSL_get_error(P, c_int) -> c_int; SSL_free(P) -> (); ERR_clear_error() -> (); }
pub struct Tls { api: &'static OpenSsl, ssl: P, _line: TcpStream }
unsafe impl Send for Tls {}       // only ever used by one thread at a time
impl Drop for Tls { fn drop(&mut self) { unsafe { (self.api.SSL_free)(self.ssl) } } }
impl Tls {
    /// Shake hands and make sure that the server is who the address says.
    pub fn new(line: TcpStream, name: &str) -> std::result::Result<Tls, String> { unsafe {
        let api = openssl().ok_or("An https address needs OpenSSL 3 (the package libssl3) on this computer.")?; let host = CString::new(name).map_err(|_| "That address makes no sense.")?; let bad = || "OpenSSL could not start.".to_string();
        let ctx = (api.SSL_CTX_new)((api.TLS_client_method)()); if ctx.is_null() { return Err(bad()) } (api.SSL_CTX_ctrl)(ctx, 123, 0x303, std::ptr::null_mut()); (api.SSL_CTX_set_verify)(ctx, 1, std::ptr::null_mut()); let paths = (api.SSL_CTX_set_default_verify_paths)(ctx); let ssl = (api.SSL_new)(ctx); (api.SSL_CTX_free)(ctx); if ssl.is_null() { return Err(bad()) }       // 123: nothing older than TLS 1.2; verify 1: a wrong certificate ends it
        let t = Tls { api, ssl, _line: line }; if paths != 1 || (api.SSL_set1_host)(ssl, host.as_ptr()) != 1 || (api.SSL_ctrl)(ssl, 55, 0, host.as_ptr() as P) != 1 || (api.SSL_set_fd)(ssl, t._line.as_raw_fd()) != 1 { return Err(bad()) } (api.ERR_clear_error)();
        if (api.SSL_connect)(ssl) == 1 { return Ok(t) } Err(match (api.SSL_get_verify_result)(ssl) { 0 => format!("{name} does not answer with https."), n => format!("The certificate of {name} is not valid, so the game does not trust it (OpenSSL error {n}).") })
    } }
    fn end(&self, n: c_int) -> Result<usize> { match unsafe { (self.api.SSL_get_error)(self.ssl, n) } { 2 | 3 => Err(ErrorKind::WouldBlock.into()), 6 => Ok(0), _ => Err(Error::other("the encrypted line broke")) } }
}
impl Read for Tls { fn read(&mut self, b: &mut [u8]) -> Result<usize> { let n = unsafe { (self.api.ERR_clear_error)(); (self.api.SSL_read)(self.ssl, b.as_mut_ptr() as P, b.len().min(1 << 20) as c_int) }; if n > 0 { Ok(n as usize) } else { self.end(n) } } }
impl Write for Tls { fn write(&mut self, b: &[u8]) -> Result<usize> { let n = unsafe { (self.api.ERR_clear_error)(); (self.api.SSL_write)(self.ssl, b.as_ptr() as *const c_void, b.len().min(1 << 20) as c_int) }; if n > 0 { Ok(n as usize) } else { self.end(n) } } fn flush(&mut self) -> Result<()> { Ok(()) } }

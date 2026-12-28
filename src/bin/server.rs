//! pixcs-server: the multiplayer war without a picture. Settings: PIXCS_DATA (folder), PIXCS_PORT, PIXCS_ADMIN (admin password).
#![allow(dead_code)]
#[path = "../deck.rs"] mod deck; #[path = "../harm.rs"] mod harm; #[path = "../http.rs"] mod http; #[path = "../land.rs"] mod land; #[path = "../london.rs"] #[allow(dead_code)] mod london; #[path = "../paint.rs"] #[allow(dead_code)] mod paint; #[path = "../looks.rs"] #[allow(dead_code)] mod looks; #[path = "../vietnam.rs"] mod vietnam;
#[path = "../pacific.rs"] mod pacific; #[path = "../channel.rs"] mod channel; #[path = "../arctic.rs"] mod arctic; #[path = "../today.rs"] mod today; #[path = "../korea.rs"] mod korea; #[path = "../nav.rs"] mod nav; #[path = "../log.rs"] mod log; #[path = "../net.rs"] mod net; #[path = "../ramp.rs"] mod ramp; #[path = "../haul.rs"] mod haul; #[path = "../rio.rs"] mod rio; #[path = "../dodge.rs"] mod dodge; #[path = "../server.rs"] mod server; #[path = "../sim.rs"] mod sim; #[path = "../sock.rs"] mod sock; #[path = "../war.rs"] mod war; #[path = "../supply.rs"] mod supply; #[path = "../wing.rs"] mod wing;
use std::time::{Duration, Instant};
fn main() {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty()); let dir = var("PIXCS_DATA").unwrap_or("pixcs-data".into()); let port = var("PIXCS_PORT").and_then(|p| p.parse().ok()).unwrap_or(net::PORT); let told = var("PIXCS_ADMIN");
    let mut s = match server::Server::open(dir.clone().into(), port, told.clone()) { Ok(s) => s, Err(e) => { eprintln!("The server could not start on port {port} with data in {dir}: {e}"); std::process::exit(1) } };
    println!("PixCS server {} on port {port}. Admin page: http://<this computer>:{port}/", net::VERSION); if told.is_none() { println!("Admin password: {}", s.admin()) }
    // a server runs for weeks, so it asks once a day and not only now
    s.ask_site(); let mut asked = Instant::now(); let mut last = Instant::now(); loop { if asked.elapsed() > Duration::from_secs(86400) { asked = Instant::now(); s.ask_site() } std::thread::sleep(Duration::from_millis(33).saturating_sub(last.elapsed())); let dt = last.elapsed().as_secs_f32().min(0.2); last = Instant::now(); s.turn(dt) }
}

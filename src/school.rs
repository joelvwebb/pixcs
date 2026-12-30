//! The flight school: short lessons in the cockpit. Each is a list of things to do, with a line that says what to do now, and a score at the end.
use crate::{harm::Harm, land::{Land, RANGE}, sim::{Arm, Fight, Jet, Load, Mission, Missile, Mode, Snd, FT, KT}};
use macroquad::math::{vec3, Vec3};

pub struct Lesson { pub name: &'static str, pub hard: bool, pub war: &'static str, /// A row of AIR.
    pub make: usize, pub text: &'static str, mission: Mission, start: usize, set: fn(&mut Fight), steps: &'static [Step], /// The seconds a careful pilot needs. Whoever takes longer loses a few points.
    par: f32 }
/// Something to do, when it is done, and for how many seconds it has to stay so. `{go}` in the text is the speed to lift off at.
pub struct Step { say: &'static str, done: fn(&Fight, &Pupil) -> bool, hold: f32, /// What the step brings along, such as a missile.
    begin: fn(&mut Fight) }
const fn step(say: &'static str, hold: f32, done: fn(&Fight, &Pupil) -> bool) -> Step { Step { say, done, hold, begin: |_| {} } }
const fn shot(say: &'static str, begin: fn(&mut Fight)) -> Step { Step { say, done: |f, _| f.missiles.is_empty(), hold: 1.5, begin } }

impl Lesson { pub fn steps(&self) -> usize { self.steps.len() } }
/// How far a lesson has come.
#[derive(Clone)]
pub struct Pupil { lesson: usize, pub step: usize, held: f32, time: f32, /// Kills and targets when the step began, and how far the nose has turned since, in degrees.
    kills: usize, turned: f32, nose: f32, pub faults: Vec<&'static str>, quiet: f32, was: (bool, bool) }

fn me(f: &Fight) -> &Jet { &f.jets[0] }
fn feet(f: &Fight) -> f32 { me(f).pos.z * FT }
fn knots(f: &Fight) -> f32 { me(f).ias() * KT }
/// Degrees of bank, right wing down is positive.
fn bank(f: &Fight) -> f32 { (-me(f).r.z).atan2(me(f).u.z).to_degrees() }
fn flat(f: &Fight) -> bool { me(f).vel.z.abs() < 6. && bank(f).abs() < 12. }
fn points_to(f: &Fight, deg: f32) -> bool { ((me(f).heading() - deg + 540.).rem_euclid(360.) - 180.).abs() < 9. }
fn hits(f: &Fight) -> usize { f.kills as usize + f.targets.iter().filter(|q| q.hp <= 0.).count() }
/// Put the player in the air, in trim.
fn aloft(f: &mut Fight, pos: Vec3, heading: f32, speed: f32) { let old = &f.jets[0]; let mut j = Jet::new(pos, heading.to_radians(), speed, old.enemy); (j.kind, j.easy, j.stores, j.fuel, j.rounds) = (old.kind, old.easy, old.stores, old.fuel, old.rounds); f.jets[0] = j; f.flew = true; f.cleared = true }
fn arm(f: &mut Fight, l: Load) { f.load = l; f.jets[0].stores = l }
/// On the way in to the pad that the steering points to, `out` metres from it and on its slope.
fn inbound(f: &mut Fight, out: f32, speed: f32) { let p = f.pad().unwrap(); let a = p.heading.to_radians(); aloft(f, p.pos - vec3(a.sin(), a.cos(), 0.) * out + Vec3::Z * out * p.slope.to_radians().tan(), p.heading, speed) }
/// A missile that comes for the player: from how far, from where on the clock, and by radar or by heat.
fn threat(f: &mut Fight, far: f32, side: f32, radar: bool) { let j = &f.jets[0]; let d = (j.f * side.cos() + j.r * side.sin()) * vec3(1., 1., 0.); let pos = j.pos + d.normalize_or(Vec3::Y) * far; let vel = (j.pos - pos).normalize() * 500.; f.missiles.push(Missile { pos, vel, target: Some(0), mark: None, arm: if radar { Arm::Aim120 } else { Arm::Aim9 }, t: 0., enemy: !j.enemy, radar, by: None, from: usize::MAX }); f.sounds.push(Snd::Launch) }

const HOLD: fn(&Fight, &Pupil) -> bool = |f, _| flat(f);
pub const LESSONS: [Lesson; 12] = [
    Lesson { name: "Handling", hard: false, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 190., set: |f| aloft(f, vec3(-30000., -20000., 2400.), 0., 190.),
        text: "Up, down, left, right, faster and slower. You start in the air over the strait, with nobody about.|You learn to climb and level off, to turn onto a heading, to use the throttle and the air brake, to roll, and to let the autopilot fly.", steps: &[
        step("S pulls the nose up, W pushes it down. Climb to 10,000 feet.", 0., |f, _| feet(f) > 10000.), step("Now fly level. Let go when the nose is on the horizon: the jet keeps its path.", 4., HOLD),
        step("D rolls to the right, A to the left. Lean about 45 degrees to the right.", 1.5, |f, _| (30. ..62.).contains(&bank(f))), step("Keep that lean and pull gently with S. Turn right until the heading says 090.", 0., |f, _| points_to(f, 90.)),
        step("Roll back with A and fly straight and level.", 3., HOLD), step("Shift gives more power. Reach 400 knots.", 0., |f, _| knots(f) > 400.), step("Ctrl takes power away, and B holds the air brake out. Slow down to 250 knots.", 0., |f, _| knots(f) < 253.),
        step("Hold D until you are upside down.", 0., |f, _| me(f).u.z < -0.6), step("Keep rolling the same way, and stop with the wings level.", 1.5, |f, _| bank(f).abs() < 14.),
        step("Let the autopilot help: N holds the height, K the heading, J the speed. Switch all three on.", 2., |f, _| f.hold.height.is_some() && f.hold.heading.is_some() && f.hold.speed.is_some())] },
    Lesson { name: "Taxi", hard: false, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 170., set: |_| {},
        text: "From the parking place to the runway, with the tower's leave.|You learn to talk on the radio, to steer on the ground and to line up. A big jet on small wheels wants to be slow in the corners.", steps: &[
        step("The slash key / opens the radio. Press it, then 1 to ask for taxi.", 0., |f, _| f.rolling || me(f).speed() > 3.), step("A little Shift until she rolls. Follow the yellow line, steer with A and D, and stay below 25 knots.", 0.5, |f, _| f.ready_to_go()),
        step("You are lined up. Ctrl cuts the power, B brakes. Stop here.", 1.5, |f, _| f.still()), step("The radio again: ask for take-off.", 0., |f, _| f.cleared)] },
    Lesson { name: "Take-off", hard: false, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 130., set: |f| { let g = std::mem::replace(f, Fight::plan(Mission::Demo, false, 1, 0, f.load, 1)); *f = g.lined_up() },
        text: "You stand on the runway, cleared to go.|You learn to keep straight, to lift off at the right speed, to clean up the aircraft and to climb out to 4,000 feet.", steps: &[
        step("Hold Shift for full power.", 0., |f, _| me(f).power > 0.95), step("Keep in the middle with A and D. At {go} knots hold S gently, until she flies.", 0., |f, _| !me(f).ground && me(f).pos.z > crate::land::FIELD + 12.),
        step("G raises the wheels, before you pass 250 knots.", 0., |f, _| me(f).gear_at < 0.1), step("Climb straight ahead to 3,000 feet, the nose about 10 degrees above the horizon.", 0., |f, _| feet(f) > 3000.),
        step("Turn left onto heading 270. Lean, pull, and roll out just before.", 1., |f, _| points_to(f, 270.)), step("Level off between 4,000 and 5,000 feet, with less power.", 5., |f, _| flat(f) && (3900. ..5100.).contains(&feet(f)))] },
    Lesson { name: "Landing", hard: false, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 160., set: |f| inbound(f, 9000., 125.),
        text: "You are five miles out, in line with the runway, and still fast.|You learn to slow down, to come down on the right path and to set her down where the blocks are painted. The touchdown is half of your score.", steps: &[
        step("Ctrl for less power, B for the brake. Slow down below 200 knots.", 0., |f, _| knots(f) < 200.), step("G puts the wheels down. The nose drops a little: hold it with S.", 0., |f, _| me(f).gear_at > 0.95),
        step("Hold 140 knots, needles in the middle. Two white and two red lights beside the strip: right path.", 0., |f, _| me(f).ground || f.pad().is_some_and(|p| p.off(me(f).pos).0 < 1200.)), step("Aim for the painted blocks. Do not dive at them, and leave the power on until you touch.", 0., |f, _| me(f).ground),
        step("Down! Ctrl for no power, and hold B until she stands still.", 1., |f, _| f.still())] },
    Lesson { name: "Guns and heat missiles", hard: false, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 200., set: |f| { arm(f, [0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); aloft(f, vec3(0., -5000., 1900.), 0., 200.) },
        text: "Two drones circle north of the airfield. They do not shoot.|You learn to arm the weapons, to pick one, to lock a target, and to use the two weapons for close range. You get more missiles when you run out, but it costs points.", steps: &[
        step("F6 is the master arm switch. Nothing leaves the jet without it.", 0., |f, _| f.master), step("Z sets everything up for the air.", 0., |f, _| f.mode == Mode::Air), step("V goes through the weapons. Pick the AIM-9 heat missile.", 0., |f, _| f.arm == Arm::Aim9),
        step("The drones are ahead. T takes the next target, and a box shows where it is.", 0.5, |f, _| f.lock.is_some()), step("Get behind one, within two miles. When it growls loud, Space fires.", 0., |f, p| hits(f) > p.kills),
        step("Now the cannon: press V until it shows.", 0., |f, _| f.arm == Arm::Gun), step("Close in to half a mile behind the other, put the sight on it and hold Space.", 0., |f, p| hits(f) > p.kills)] },
    Lesson { name: "Bombs and rockets", hard: false, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 260., set: |f| { arm(f, [0, 2, 0, 6, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); aloft(f, vec3(RANGE.0, RANGE.1 - 11000., 1900.), 0., 180.) },
        text: "The practice range lies east of the airfield, with old wrecks in painted rings.|You learn to aim plain bombs and rockets with the mark that shows where they will fall. When you miss, fly round and try again.", steps: &[
        step("F6, the master arm switch.", 0., |f, _| f.master), step("X sets everything up for the ground. The range is straight ahead.", 0., |f, _| f.mode == Mode::Ground), step("V goes through the weapons. Pick the Mk 82 bomb.", 0., |f, _| f.arm == Arm::Mk82),
        step("Dive gently at the rings. When the mark lies on a wreck, Space lets one bomb go.", 0., |f, p| hits(f) > p.kills), step("Pull out! Never go below 1,000 feet here. Climb back to 4,000.", 0., |f, _| feet(f) > 4000.), step("Now press V until the rockets show.", 0., |f, _| f.arm == Arm::Rocket),
        step("Turn back and dive again. Fire rockets from less than a mile and a half: hold Space.", 0., |f, p| hits(f) > p.kills), step("Climb away to 4,000 feet.", 0., |f, _| feet(f) > 4000.)] },
    Lesson { name: "Radar", hard: true, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 220., set: |f| { arm(f, [0, 2, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); aloft(f, vec3(0., -34000., 5000.), 0., 220.) },
        text: "The same two drones, more than twenty miles away, and radar missiles.|You learn to read the radar page, to lock from far away and to judge when a missile will get there.", steps: &[
        step("F6 to arm, Z for the air. The radar page opens: you are at its foot, the drones are marks further up.", 0., |f, _| f.master && f.mode == Mode::Air), step("V until the AIM-120 radar missile shows.", 0., |f, _| f.arm == Arm::Aim120),
        step("Point the nose at the marks and press T. The radar holds on to that one.", 0.5, |f, _| f.lock.is_some()), step("Fly on. When it says you are in range, fire with Space, and keep the nose near the target.", 0., |f, p| hits(f) > p.kills),
        step("T for the other one, and the same again.", 0., |f, p| hits(f) > p.kills)] },
    Lesson { name: "Dodging missiles", hard: true, war: "taiwan", make: 0, mission: Mission::Demo, start: 0, par: 150., set: |f| { f.jets.truncate(1); arm(f, [0; crate::sim::SLOTS]); aloft(f, vec3(-20000., 0., 4500.), 0., 230.) },
        text: "Someone shoots at you, five times. The damage is made good each time, but every hit costs points.|You learn to tell heat from radar, to turn until a missile is beside you, and when to use flares and chaff. The line at the top says what to do and how long you have.", steps: &[
        step("The arrow shows where a missile comes from. Flares F are against heat, chaff C is against radar. Get ready.", 6., |_, _| true), shot("Heat, from behind! Less power, hold F, and turn hard across it.", |f| threat(f, 6500., 2.9, false)), shot("Radar, from ahead! Turn until it is beside you, nose down a little, and hold C.", |f| threat(f, 14000., 0.3, true)),
        shot("Heat again, from the right.", |f| threat(f, 6000., 1.9, false)), shot("Radar, from behind.", |f| threat(f, 12000., 3.3, true)), shot("One of each. Take the nearer one first.", |f| { threat(f, 6500., 4.2, false); threat(f, 15000., 0.6, true) })] },
    Lesson { name: "Fuel in the air", hard: true, war: "taiwan", make: 0, mission: Mission::Tanker, start: 9, par: 240., set: |f| { let k = &f.tankers[0]; let (p, v) = (k.basket - k.f * 1800. - Vec3::Z * 60., k.vel()); let full = f.jets[0].full(); aloft(f, p, v.x.atan2(v.y).to_degrees().rem_euclid(360.), v.length() + 8.); f.jets[0].fuel = full * 0.6 },
        text: "A tanker flies straight and level, a mile ahead, with its hose out.|You learn to close in slowly and to hold still beside something big. Small moves, and wait to see what they do.", steps: &[
        step("I puts the probe out.", 0., |f, _| me(f).probe_at >= 1.), step("Close in on the tanker, never more than 40 knots faster. Get within 200 yards.", 0., |f, _| f.tankers.iter().any(|t| t.basket.distance(me(f).tip()) < 180.)),
        step("Slowly now. Bring the probe into the basket, a walking pace faster than the tanker.", 0., |f, _| f.tankers.iter().any(|t| t.linked)), step("Contact! Hold still until the tanks are full. N, K and J can help.", 0., |f, _| me(f).fuel > me(f).full() - 25.),
        step("Full. A touch of Ctrl to back out, then I brings the probe in.", 0., |f, _| !f.tankers.iter().any(|t| t.linked) && me(f).probe_at < 0.1)] },
    Lesson { name: "Carrier landing", hard: true, war: "taiwan", make: 0, mission: Mission::Boat, start: 9, par: 170., set: |f| inbound(f, 8000., 110.),
        text: "The hardest thing in flying: a runway of 200 yards that sails away from you.|You learn to fly one speed and one path all the way into the deck, without a flare, and with full power as you touch. Miss the wires and you simply go round again. The wire you catch is half of your score.", steps: &[
        step("H lowers the hook.", 0., |f, _| me(f).hook), step("Slow down, and put the wheels down with G.", 0., |f, _| me(f).gear_at > 0.95), step("Hold 140 knots, needles in the middle. Correct early and little.", 0., |f, _| me(f).ground || f.pad().is_some_and(|p| p.off(me(f).pos).0 < 900.)),
        step("Keep the path into the deck. Full power as you touch! If you miss, climb and come round again.", 0.6, |f, _| f.landing.is_some()), step("Caught! Ctrl, throttle back.", 0.5, |f, _| f.still() && me(f).power < 0.3)] },
    Lesson { name: "Stick and rudder", hard: true, war: "britain40", make: 37, mission: Mission::Demo, start: 0, par: 330., set: |f| { let g = std::mem::replace(f, Fight::plan(Mission::Demo, false, 1, 0, f.load, 1)); *f = g.lined_up(); f.jets.truncate(1); f.targets.clear() },
        text: "Biggin Hill, summer 1940. No computer helps you in a Spitfire Mk I.|You learn to hold her against the pull of the propeller, to turn on the edge of the stall, why her engine cuts out when you push, and to fly a loop.", steps: &[
        step("Shift, slowly. The propeller pulls her to the left: hold her straight with A and D.", 0., |f, _| me(f).speed() > 22.), step("Hold S gently at {go} knots, and let her fly herself off.", 0., |f, _| !me(f).ground && me(f).aloft > 1.5), step("G raises the wheels.", 0., |f, _| me(f).gear_at < 0.1),
        step("Climb to 6,000 feet. She climbs best at about 160 knots.", 0., |f, _| feet(f) > 6000.), step("Lean 60 degrees and pull. Turn a full circle, but ease off when she shakes.", 0., |_, p| p.turned.abs() > 350.), step("Level, then push hard with W. Hear the engine cut: her carburettor hates that.", 0.4, |f, _| me(f).g < 0.),
        step("So this is how to dive: roll upside down first.", 0., |f, _| me(f).u.z < -0.6), step("Now pull with S, until she points at the ground.", 0., |f, _| me(f).f.z < -0.55), step("Roll upright and ease out of the dive. Never pull with all your strength at this speed.", 1., |f, _| me(f).vel.z > -8. && me(f).u.z > 0.7),
        step("A loop. Full power, gather 260 knots, then pull until you are over the top.", 0., |f, _| me(f).u.z < -0.7 && me(f).f.z.abs() < 0.5), step("Keep pulling, down the other side, and out level.", 1., |f, _| me(f).u.z > 0.8 && me(f).vel.z > -10.)] },
    Lesson { name: "Helicopter", hard: true, war: "taiwan", make: 189, mission: Mission::Demo, start: 0, par: 200., set: |f| { let g = std::mem::replace(f, Fight::plan(Mission::Demo, false, 1, 0, f.load, 1)); *f = g.lined_up(); f.jets.truncate(1) },
        text: "A Black Hawk stands on the runway with its rotor still.|You learn to rise, to stand still in the air, to turn on the spot, to fly off, and the hardest part: to stop again and come down softly.", steps: &[
        step("Shift, to about 75 on the lever. When the rotor is up to speed she rises. Climb to 60 feet.", 0., |f, _| over(f) > 18.), step("Back to 60 with Ctrl: that holds the height. Hands off the stick, and she stands still.", 4., |f, _| me(f).speed() < 3.),
        step("Q and E turn her on the spot. Turn until the heading says 090.", 1., |f, _| points_to(f, 90.)), step("W lowers the nose and she goes forward. Reach 80 knots, and keep the height with the lever.", 0., |f, _| me(f).speed() * KT > 80.),
        step("Now stop: hold S gently until she is down to 20 knots, then let go. Stand still again.", 2., |f, _| me(f).speed() < 3.), step("The lever to 50 and no lower. Sink straight down until you stand on the ground.", 1., |f, _| me(f).ground)] },
];
/// Metres above the ground.
fn over(f: &Fight) -> f32 { let j = me(f); j.pos.z - f.land.height(j.pos.x, j.pos.y) - crate::sim::WHEELS }

/// Something that costs points. Each lesson looks out for what matters in it.
fn fault(f: &Fight, p: &Pupil) -> Option<&'static str> {
    let (j, l) = (me(f), &LESSONS[p.lesson]); let high = j.pos.z - f.land.height(j.pos.x, j.pos.y); let out = f.pad().map_or(0., |p| p.off(j.pos).0); let near = |a: f32| f.tankers.iter().any(|t| t.basket.distance(j.tip()) < a && (j.vel - t.vel()).length() > a / 8. + 8.);
    if j.strain > 0.55 { return Some("Too much G. Ease off, or you black out.") } if j.ground { return if l.name == "Taxi" && j.speed() > 15.5 { Some("Too fast for the taxiway.") } else if !Land::paved(j.pos) && !f.decks.iter().any(|d| d.over(j.pos)) && j.speed() > 3. { Some("You are off the pavement.") } else { None } }
    match l.name {
        "Landing" | "Carrier landing" => if out > 900. && out < 4000. && knots(f) > 172. { Some("Too fast on the approach. 140 knots.") } else if out > 700. && out < 5000. && high < out * 0.025 { Some("Far too low. Power!") } else if j.gear_at > 0.1 && knots(f) < 112. { Some("Too slow. Power!") } else { None },
        "Take-off" => if j.gear_at > 0.6 && knots(f) > 262. { Some("Too fast for the wheels.") } else if high < 600. && bank(f).abs() > 50. { Some("Too much lean so near the ground.") } else { None },
        "Helicopter" => if j.settling() { Some("Straight down too fast. Nose down, fly out of it.") } else if over(f) < 25. && j.vel.z < -3.5 { Some("Too fast down. A little more on the lever.") } else { None }, "Bombs and rockets" => (high < 230.).then_some("Too low. Pull up!"), "Fuel in the air" => near(150.).then_some("Too fast near the tanker."),
        _ => if p.was.0 && !j.dead && j.aoa > j.air().aoa.0 * 0.985 && j.air().prop { Some("She is stalling. Ease off.") } else if high < 300. && j.gear_at < 0.1 && j.vel.z < 0. { Some("Too low.") } else { None } }
}

impl Pupil {
    pub fn lesson(&self) -> &'static Lesson { &LESSONS[self.lesson] }
    pub fn number(&self) -> usize { self.lesson }
    fn at(&self) -> &'static Step { let v = LESSONS[self.lesson].steps; &v[self.step.min(v.len() - 1)] }
    /// What to do now, with how far along it is.
    pub fn say(&self, f: &Fight) -> String { format!("{} of {}   {}", self.step + 1, LESSONS[self.lesson].steps.len(), self.at().say.replace("{go}", &me(f).air().go.to_string())) }
    fn begin(&mut self, f: &mut Fight) { (self.held, self.kills, self.turned, self.nose) = (0., hits(f), 0., me(f).heading()); (self.at().begin)(f) }
    /// A hundred, less eight for each fault and up to twenty for being slow. Where there is a touchdown it counts for half.
    pub fn mark(&self, f: &Fight) -> u32 {
        let late = ((self.time - LESSONS[self.lesson].par) / 6.).clamp(0., 20.); let flown = (100. - self.faults.len() as f32 * 8. - late).max(30.); let deck = f.decks.iter().any(|d| d.over(me(f).pos));
        match f.landing.filter(|_| matches!(LESSONS[self.lesson].name, "Landing" | "Carrier landing")) { Some((_, n)) => (flown + if deck { n as f32 / 1.5 } else { n as f32 }) / 2., None => flown }.round() as u32
    }
}
/// The lesson set out, with the pupil in the seat. Its country must be the one on the table.
pub fn begin(n: usize) -> Fight {
    let l = &LESSONS[n]; let mut f = Fight::plan(l.mission, false, 1 + n as u32, l.start, crate::sim::loads(l.make)[0].1, 1).flying(l.make).at_time(if l.name == "Fuel in the air" { 600. } else { 660. }, Some(0.05)); (l.set)(&mut f); if f.jets[0].kind != l.make { f = f.flying(l.make) }
    let mut p = Pupil { lesson: n, step: 0, held: 0., time: 0., kills: 0, turned: 0., nose: 0., faults: vec![], quiet: 0., was: (false, false) }; p.begin(&mut f); f.shown = true; f.radio = vec![(0., format!("Instructor: {}.", l.name.to_lowercase()))]; f.school = Some(p); f
}
/// One to three stars for a mark, none for a lesson that was not finished.
pub fn stars(mark: u32) -> usize { match mark { 0 => 0, 1..=69 => 1, 70..=89 => 2, _ => 3 } }

impl Fight {
    /// The instructor watches: moves on to the next step, notes faults, and makes good what was lost.
    pub(crate) fn teach(&mut self, dt: f32) {
        let Some(mut p) = self.school.take() else { return }; if self.over.is_none() && self.seat.is_none() {
            let l = &LESSONS[p.lesson]; p.time += dt; p.quiet -= dt; let h = me(self).heading(); p.turned += (h - p.nose + 540.).rem_euclid(360.) - 180.; p.nose = h; p.was.0 |= me(self).aloft > 5.;
            let mut wrong = fault(self, &p).filter(|_| p.quiet <= 0.);
            if self.jets[0].hp < 100. && l.name == "Dodging missiles" { let j = &mut self.jets[0]; (j.hp, j.harm, self.doom) = (100., Harm::default(), None); wrong = Some("It hit you. I have mended the damage, watch the next one.") }
            if let Some(k) = (1..crate::sim::SLOTS).find(|k| self.load[*k] > 0 && self.jets[0].stores[*k] == 0) { self.jets[0].stores[k] = self.load[k]; wrong = Some("You are out of those. Here are some more.") } if self.jets[0].rounds < 1. && self.jets[0].air().rounds > 0. { self.jets[0].rounds = self.jets[0].air().rounds; wrong = Some("No rounds left. Here are some more.") }
            let linked = self.tankers.iter().any(|t| t.linked); if p.was.1 && !linked && self.jets[0].fuel < self.jets[0].full() - 60. { wrong = Some("You lost the basket. Ease back and try again.") } p.was.1 = linked;
            if let Some(s) = wrong { p.faults.push(s); p.quiet = 12.; self.say(&format!("Instructor: {s}")) }
            // there is always something left to aim at
            if self.jets.len() > 1 && self.jets[1..].iter().all(|j| j.dead && j.drone) { for (i, j) in self.jets[1..].iter_mut().enumerate() { (j.dead, j.hp, j.harm, j.pos) = (false, 40., Harm::default(), vec3(0., 10000. - i as f32 * 6000., 1900.)); (j.f, j.r, j.u) = (Vec3::X, -Vec3::Y, Vec3::Z); j.vel = j.f * 170. } }
            if self.targets.iter().all(|q| q.hp <= 0.) { for q in &mut self.targets { q.hp = 100. } }
            p.held = if (p.at().done)(self, &p) { p.held + dt } else { 0. };
            if p.held > p.at().hold { p.step += 1; self.sounds.push(Snd::Good); if p.step < l.steps.len() { p.begin(self) } else { self.over = Some((true, match p.faults.len() { 0 => "Well flown, without a fault.".into(), 1 => "Lesson passed, with one fault.".into(), n => format!("Lesson passed, with {n} faults.") })) } }
        } self.school = Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::sim::Ctl;
    #[test] fn every_lesson_starts_well() {
        for (n, l) in LESSONS.iter().enumerate() { crate::land::go(l.war); let mut f = begin(n); assert_eq!(f.jets[0].kind, l.make, "{}", l.name); let first = f.school.as_ref().unwrap().say(&f); assert!(first.len() < 140, "{first}"); for s in l.steps { assert!(s.say.is_ascii() && s.say.len() < 118, "{} is too long: {}", s.say, s.say.len()) }
            let still = f.jets[0].ground; for _ in 0..240 { f.step(Ctl { power: if still { 0. } else { 0.7 }, ..Default::default() }, 1. / 60.) } assert!(f.over.is_none() && f.jets[0].hp == 100., "{}: {:?}", l.name, f.over); assert!(f.school.as_ref().unwrap().faults.is_empty(), "{}: {:?}", l.name, f.school.as_ref().unwrap().faults) }
    }
    /// Someone who does as they are told gets through, and gets good marks.
    #[test] fn a_pupil_passes_handling() {
        let mut f = begin(0); let mut t = 0.; while f.over.is_none() && t < 400. { t += 1. / 60.; let j = &f.jets[0]; let b = bank(&f); let step = f.school.as_ref().unwrap().step; let to = |deg: f32| ((deg - b) * 0.03).clamp(-1., 1.); let level = (-j.vel.z * 0.02).clamp(-0.5, 0.5);
            let (pitch, roll, power, brake) = match step { 0 => (((0.25 - j.f.z) * 3.).clamp(-0.5, 0.5), to(0.), 0.9, 0.), 1 | 4 => (level, to(0.), 0.6, 0.), 2 => (level, to(45.), 0.7, 0.), 3 => (0.25 + level, to(45.), 0.8, 0.), 5 => (level, to(0.), 1., 0.), 6 => (level, to(0.), 0., 1.), 7 | 8 if step == 7 || b.abs() > 40. => (0., 1., 0.8, 0.), _ => (level, to(0.), 0.7, 0.) };
            if step == 9 { if f.hold.height.is_none() { f.hold_height() } if f.hold.heading.is_none() { f.hold_heading() } if f.hold.speed.is_none() { f.hold_speed() } } f.step(Ctl { pitch, roll, power, brake, ..Default::default() }, 1. / 60.) }
        assert!(matches!(f.over, Some((true, _))), "stopped at step {}, {:?}", f.school.as_ref().unwrap().step, f.over); let m = f.score(); assert!(m >= 80, "{m} {:?}", f.school.as_ref().unwrap().faults); assert_eq!(stars(m).max(2), stars(m));
    }
    fn level(j: &Jet, climb: f32, heading: f32) -> Ctl { let e = (heading - j.heading() + 540.).rem_euclid(360.) - 180.; let bank = (e * 0.03).clamp(-0.7, 0.7); Ctl { pitch: ((climb - j.vel.z / j.speed().max(1.)) * 1.5).clamp(-0.3, 0.45), roll: ((bank + j.r.z) * 2.).clamp(-1., 1.), power: 0.75, ..Default::default() } }
    /// Fly a lesson with `hand` on the stick. It has to end well, within the time and with this many points at least.
    fn passes(name: &str, secs: f32, least: u32, mut hand: impl FnMut(&mut Fight, usize) -> Ctl) {
        let n = LESSONS.iter().position(|l| l.name == name).unwrap(); crate::land::go(LESSONS[n].war); let mut f = begin(n); while f.over.is_none() && f.t < secs { let step = f.school.as_ref().unwrap().step; let c = hand(&mut f, step); f.step(c, 1. / 60.) }
        let p = f.school.as_ref().unwrap(); let j = &f.jets[0]; assert!(matches!(f.over, Some((true, _))), "{name} stopped at step {} after {:.0} s: {:?} {:?}, at {} with {:.0} kt, {:?}", p.step + 1, f.t, f.over, p.faults, j.pos, knots(&f), f.radio.last()); println!("{name}: {} points in {:.0} s, {:?}", f.score(), f.t, p.faults); assert!(f.score() >= least, "{name}: {} {:?}", f.score(), p.faults)
    }
    #[test] fn pupils_pass_on_the_ground_and_near_it() {
        use crate::ramp::Call; passes("Taxi", 400., 75, |f, step| { match step { 0 => f.call(Call::Taxi), 1 => crate::ramp::tests::drive(f, 300.), 3 => f.call(Call::Takeoff), _ => {} } Ctl { brake: 1., ..Default::default() } });
        passes("Take-off", 200., 85, |f, step| { let j = &mut f.jets[0]; if step == 2 { j.gear = false } if j.ground { Ctl { power: 1., pitch: (j.ias() * KT > 146.) as u8 as f32 * 0.7, ..Default::default() } } else if step < 4 { Ctl { power: if j.gear_at > 0.1 { 0.7 } else { 0.9 }, ..level(j, 0.17, 0.) } } else { level(j, ((1370. - j.pos.z) * 0.001).clamp(-0.1, 0.1), 270.) } });
        passes("Landing", 260., 70, |f, step| { let (_, side, up) = f.pad().unwrap().off(f.jets[0].pos); let j = &mut f.jets[0]; if step == 1 { j.gear = true } if j.ground { return Ctl { brake: 1., ..Default::default() } } let high = j.pos.z - crate::land::FIELD; Ctl { power: if step == 0 { 0. } else { (0.55 + (73. - j.speed()) * 0.06).clamp(0., 0.95) }, brake: (step == 0) as u8 as f32, ..level(j, if high < 14. { -0.015 } else { -0.052 - up * 0.02 }, -side * 2.) } });
    }
    #[test] fn a_pupil_passes_the_helicopter() {
        passes("Helicopter", 300., 85, |f, step| { let j = &f.jets[0]; let up = |v: f32| (0.6 + (v - j.vel.z) * 0.03).clamp(0.3, 0.85); match step { 0 => Ctl { power: 0.75, ..Default::default() }, 1 => Ctl { power: 0.6, ..Default::default() }, 2 => Ctl { power: 0.6, yaw: ((90. - j.heading()) * 0.03).clamp(-1., 1.), ..Default::default() }, 3 => Ctl { power: up((30. - over(f)) * 0.1), pitch: -0.7, ..Default::default() },
            4 => Ctl { power: up((30. - over(f)) * 0.1), pitch: if j.speed() > 10. { 0.6 } else { 0. }, ..Default::default() }, _ => Ctl { power: if over(f) > 15. { 0.45 } else { 0.5 }, ..Default::default() } } });
    }
    #[test] fn pupils_pass_with_weapons() {
        for name in ["Guns and heat missiles", "Radar"] { passes(name, 420., 60, |f, _| { f.master = true; if f.mode != Mode::Air { f.switch(Mode::Air) } let far = name == "Radar"; f.pick(if far { Arm::Aim120 } else if f.kills == 0 { Arm::Aim9 } else { Arm::Gun }); let me = f.jets[0].pos; let Some(foe) = f.enemies().min_by(|a, b| f.jets[*a].pos.distance(me).total_cmp(&f.jets[*b].pos.distance(me))) else { return Ctl { power: 0.7, ..Default::default() } }; if f.on_radar(foe) { f.lock = Some(foe) } let c = f.pilot(0, foe); let near = f.missiles.is_empty(); Ctl { launch: if far { f.ready() && near } else { c.launch && near }, ..c } }) }
        // round and round the range: away from it, then in along the line of the rings
        let (mut away, mut wait) = (false, 0.); passes("Bombs and rockets", 700., 40, |f, step| { f.master = true; if f.mode != Mode::Ground { f.switch(Mode::Ground) } f.pick(if step < 5 { Arm::Mk82 } else { Arm::Rocket }); let p = f.jets[0].pos; let me = p.truncate(); let q = f.targets.iter().filter(|q| q.hp > 0.).map(|q| q.pos).next().unwrap(); let d = q - p; let out = d.truncate().length(); let hot = step == 3 || step >= 6 && step < 7; if out > 9000. { away = false } if !hot || d.y < 1500. { away = true }
            let j = &f.jets[0]; let up = if step == 4 || step == 7 { 1300. } else { 900. }; if away || !hot { return Ctl { power: 0.8, ..level(j, ((up - p.z) * 0.001).clamp(-0.1, 0.25), if me.y > q.y - 8000. { 180. } else { 0. }) } } let aim = f.impact().0; let miss = aim.y - q.y; let to = d.x.atan2(d.y).to_degrees() + ((q.x - aim.x) * 0.03).clamp(-8., 8.); wait -= 1. / 60.; let bomb = f.arm == Arm::Mk82; let on = miss.abs() < 14. && (aim.x - q.x).abs() < if bomb { 14. } else { 30. } && out < if bomb { 5500. } else { 2600. }; let drop = on && (!bomb || wait <= 0.); if drop && bomb { wait = 2. }
            let c = level(j, ((900. - p.z) * 0.001).clamp(-0.1, 0.1), to); if !bomb && out < 4200. { if p.z < 330. { away = true } return Ctl { power: 0.5, drop, pitch: (-miss * 0.006).clamp(-0.6, 0.4), ..c } } Ctl { power: 0.6, drop, ..c } });
    }
    #[test] fn pupils_pass_in_the_air() {
        let mut power = 0.6; passes("Fuel in the air", 500., 60, |f, step| { let k = &f.tankers[0]; let (b, v, a) = (k.basket, k.vel(), k.f); f.jets[0].probe = step < 4; if step < 3 { let tip = f.jets[0].tip(); let d = b - tip; let j = &f.jets[0]; let ahead = d.dot(a); let want = v.length() + (ahead * 0.05).clamp(-1., if ahead > 400. { 14. } else { 2.2 }); if ahead < 700. { if f.hold.height.is_none() { f.hold_height() } if f.hold.heading.is_none() { f.hold_heading() } if f.hold.speed.is_none() { f.hold_speed() } } else { power = (0.5 + (want - j.speed()) * 0.08).clamp(0., 1.); let side = d.dot(j.r); return Ctl { power, ..level(j, (d.z / 1500.).clamp(-0.05, 0.05), a.x.atan2(a.y).to_degrees() + (side * 0.02).clamp(-8., 8.)) } } } if step == 4 { f.hold.speed = None; power = 0.2 } let mut c = Ctl { power, ..Default::default() }; f.assist(&mut c); power = c.power; c });
        passes("Carrier landing", 260., 65, |f, step| { let (out, side, up) = f.pad().unwrap().off(f.jets[0].pos); let d = f.decks[0].landing(); let base = f.decks[0].vel(); let j = &mut f.jets[0]; if step == 0 { j.hook = true } if step == 1 && j.ias() * KT < 230. { j.gear = true } if j.ground { return Ctl { power: if j.wire.is_some() || step > 3 { 0. } else { 1. }, ..Default::default() } } if out < -60. { return Ctl { power: 1., ..level(j, 0.1, d) } } let slope = -(3.5f32 + (up * 1.5).clamp(-3., 3.)).to_radians() * (j.vel - base).length() / j.speed(); let lead = (base.dot(j.r) / j.speed()).asin().to_degrees(); Ctl { power: (0.55 + (72. - j.speed()) * 0.06).clamp(0., 0.95), brake: (j.speed() > 90.) as u8 as f32, ..level(j, slope, d + lead - side * 2.5) } });
        let mut dir = 0.; passes("Stick and rudder", 600., 60, |f, step| { let j = &mut f.jets[0]; if step == 0 { dir = j.heading() } if step == 2 { j.gear = false } let b = (-j.r.z).atan2(j.u.z).to_degrees(); let to = |deg: f32| ((deg - b) * 0.03).clamp(-1., 1.);
            match step { 0 | 1 if j.ground => { let e = (dir - j.heading() + 540.).rem_euclid(360.) - 180.; Ctl { power: 1., yaw: (e * 0.3).clamp(-1., 1.), pitch: if j.ias() * KT > 72. { 0.5 } else { 0. }, ..Default::default() } } 0..=2 => Ctl { power: 1., ..level(j, 0.1, dir) }, 3 => Ctl { power: 1., ..level(j, ((j.ias() * KT - 150.) * 0.006).clamp(0.02, 0.2), dir) }, 4 => Ctl { power: 1., roll: to(58.), pitch: (0.35 - j.vel.z * 0.01).clamp(0.1, 0.45), ..Default::default() }, 5 => Ctl { power: 0.8, roll: to(0.), pitch: if b.abs() < 10. { -1. } else { 0.1 }, ..Default::default() }, 6 => Ctl { power: 0.7, roll: 1., ..Default::default() }, 7 => Ctl { power: 0.4, pitch: 0.6, ..Default::default() }, 8 => Ctl { power: 0.4, roll: if b.abs() > 8. { to(0.) } else { 0. }, pitch: if b.abs() < 40. { 0.45 } else { 0. }, ..Default::default() }, 9 => Ctl { power: 1., roll: if j.f.z.abs() < 0.3 && j.u.z > 0. { to(0.) } else { 0. }, pitch: if j.ias() * KT > 262. || j.f.z > 0.3 || j.u.z < 0. { 0.75 } else { (-0.12 - j.f.z).clamp(-0.3, 0.3) }, ..Default::default() }, _ => Ctl { power: 0.5, pitch: 0.55, roll: if j.u.z > 0. && j.f.z > -0.4 { to(0.) } else { 0. }, ..Default::default() } } });
    }
    #[test] fn a_hit_is_made_good_but_counts() {
        let n = LESSONS.iter().position(|l| l.name == "Dodging missiles").unwrap(); let mut f = begin(n); for _ in 0..60 * 120 { if f.over.is_some() { break } let j = &f.jets[0]; let c = Ctl { power: 0.7, pitch: (-j.vel.z * 0.02).clamp(-0.5, 0.5), ..Default::default() }; f.step(c, 1. / 60.) }
        let p = f.school.as_ref().unwrap(); assert!(matches!(f.over, Some((true, _))), "step {} {:?}", p.step, f.over); assert!(!p.faults.is_empty() && f.score() < 100 && f.jets[0].hp > 0., "{:?}", p.faults);
    }
}

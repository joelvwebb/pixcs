# PixCS, Pixel Combat Simulator

A combat flight simulator in pixels, for Windows and Linux. Start your engines on a carrier in the Gulf of Tonkin, a Taiwanese airfield or a field outside Hanoi, and fly in a war that carries on without you.

![F/A-18C cockpit at dusk](website/shots/44.png)

**[Download the game](https://pixcs.joelvwebb.com/download.html)** | **[Website and video](https://pixcs.joelvwebb.com)** | **[Flight manual](https://pixcs.joelvwebb.com/manual.html)** | **[Changes](https://pixcs.joelvwebb.com/changes.html)**

This is version 1.2.1. PixCS is free, plays offline, and is written in Rust.

- **27 aircraft**, from the A-1 Skyraider to the F-15C and the MiG-31, each with its own cockpit and its own way of flying
- **3 campaigns** in real time: Taiwan 1998, Vietnam 1966 and Vietnam 1972, from either side
- **Full-size maps** with airfields, carriers, weather, and day and night
- **Multiplayer** on your own server, up to 24 pilots in one lasting war
- **A companion app** that puts the switches, the map and the manual on your phone or tablet

## Contents

- [In the cockpit](#in-the-cockpit)
- [The campaigns](#the-campaigns)
- [Weapons and defence](#weapons-and-defence)
- [Carriers, airfields and tankers](#carriers-airfields-and-tankers)
- [The aircraft](#the-aircraft)
- [Multiplayer](#multiplayer)
- [The companion app](#the-companion-app)
- [Install and play](#install-and-play)
- [Build it yourself](#build-it-yourself)
- [How the code is laid out](#how-the-code-is-laid-out)
- [What comes next](#what-comes-next)

## In the cockpit

Every cockpit is drawn after the real one, and the instruments are right for their year. The switches work with the mouse or a key. Look round with the mouse, over your shoulder too. In two-seaters, a crew member watches the radar, warns you and answers your questions.

<table><tr>
<td width="50%"><img src="website/shots/pit-f14.png" alt="F-14B Tomcat"><br><sub>F-14B Tomcat</sub></td>
<td width="50%"><img src="website/shots/79.png" alt="MiG-21, with its turquoise panel"><br><sub>MiG-21, with its turquoise panel</sub></td>
</tr></table>

<table><tr>
<td width="50%"><img src="website/shots/pit-a1.png" alt="A-1H Skyraider"><br><sub>A-1H Skyraider</sub></td>
<td width="50%"><img src="website/shots/nam-pit.png" alt="F-4 Phantom on the way north in 1972"><br><sub>F-4 Phantom on the way north in 1972</sub></td>
</tr></table>

Fly with the keyboard, a game pad, a joystick, or a full HOTAS with pedals. Every axis and button can be set as you like. You can also step outside and look at the aircraft from all sides, put on night vision goggles, and eject when it all goes wrong.

<table><tr>
<td width="50%"><img src="website/shots/20.png" alt="Night vision goggles over the front"><br><sub>Night vision goggles over the front</sub></td>
<td width="50%"><img src="website/shots/56.png" alt="Ejecting"><br><sub>Ejecting</sub></td>
</tr></table>

## The campaigns

The war runs in real time. Trucks drive to the front, ships cross the water, and both air forces send patrols, strikes and bombers of their own. What you destroy stays destroyed. Pick a task from the board in the ready room, or click on the map and set your own.

<table><tr>
<td width="50%"><img src="website/shots/37.png" alt="Taiwan 1998: the ready room map"><br><sub>Taiwan 1998: the ready room map</sub></td>
<td width="50%"><img src="website/shots/nam-map.png" alt="Vietnam: the map with the trail and the front"><br><sub>Vietnam: the map with the trail and the front</sub></td>
</tr></table>

**Taiwan Strait 1998.** PLA forces hold three beachheads on the west coast. The American battle group stands off the east coast while the Marines prepare to land. Fly as an American naval aviator, a Taiwanese fighter pilot, or for the PLA from Fujian or the carrier Liaoning. Taiwan holds when every beachhead is gone or the Chinese regiment has no aircraft left. It falls with two of its cities, the battle group, or your last aircraft.

**Vietnam 1966.** Rolling Thunder. The North sends men and guns down the trail and over the demilitarised zone. Cut the bridges, hunt the trucks, bring back pilots who were shot down, and hold the line at Quang Tri, Dong Ha and Hue. Or defend Hanoi in a MiG, led by controllers on the ground.

**Vietnam 1972.** Linebacker, on the same map six years later: laser bombs, better MiGs, and missiles nearly everywhere. Escort the B-52s, or stop them. If you have fought the war of 1966 to its end, this one begins with what became of it.

<table><tr>
<td width="50%"><img src="website/shots/nam-bridge.png" alt="Over the bridge at Thanh Hoa"><br><sub>Over the bridge at Thanh Hoa</sub></td>
<td width="50%"><img src="website/shots/nam-rescue.png" alt="Covering a rescue in the A Shau valley"><br><sub>Covering a rescue in the A Shau valley</sub></td>
</tr></table>

Tasks come up as the war needs them: ground support, road columns, depots and airfields, missile sites, ships, enemy fighters, escorts, rescues, and the defence of bases and the fleet. You can take up to two wingmen. Every war also has single missions for both sides, and free flight over its whole map.

The wars in PixCS are invented, and a few of the aircraft in the 1998 war were not really there.

## Weapons and defence

Choose what hangs under each wing: heat and radar missiles, Maverick, HARM and Shrike, Harpoon, laser bombs, plain and cluster bombs, rocket pods, and fuel tanks that cost you weight and drag. Each aircraft carries only what suits it and its year.

<table><tr>
<td width="50%"><img src="website/shots/board.png" alt="Choosing what hangs under the wings"><br><sub>Choosing what hangs under the wings</sub></td>
<td width="50%"><img src="website/shots/missile.png" alt="A missile is coming: which side, how long, what to do"><br><sub>A missile is coming: which side, how long, what to do</sub></td>
</tr></table>

The other side shoots back with fighters, flak and missiles. A warning set shows who is looking at you. Chaff, flares, jammers, a hard turn at the right moment and the hills between you and the radar keep you alive.

## Carriers, airfields and tankers

You begin parked. Call the tower, taxi out, and take off. On a carrier, the deck crew brings you to the catapult. Afterwards come back to the wire, or to your own parking place, and let the ground crew refuel and rearm the aircraft without leaving the war. In between, there is a tanker to find.

<table><tr>
<td width="50%"><img src="website/shots/25.png" alt="Parked on the carrier, waiting for a catapult"><br><sub>Parked on the carrier, waiting for a catapult</sub></td>
<td width="50%"><img src="website/shots/09.png" alt="On approach to the carrier"><br><sub>On approach to the carrier</sub></td>
</tr></table>

<table><tr>
<td width="50%"><img src="website/shots/10.png" alt="Behind the tanker with the probe out"><br><sub>Behind the tanker with the probe out</sub></td>
<td width="50%"><img src="website/shots/field.png" alt="An airfield with its crews and neighbours"><br><sub>An airfield with its crews and neighbours</sub></td>
</tr></table>

<table><tr>
<td width="50%"><img src="website/shots/liaoning.png" alt="The Liaoning, China's carrier"><br><sub>The Liaoning, China's carrier</sub></td>
<td width="50%"><img src="website/shots/awacs.png" alt="A radar aircraft behind the front"><br><sub>A radar aircraft behind the front</sub></td>
</tr></table>

## The aircraft

### Taiwan Strait 1998

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-f18.png" width="150" alt="F/A-18C Hornet"> | **F/A-18C Hornet** | US Navy | Does everything, and forgives a lot. The best aircraft to start with. | Sidewinder, AIM-120, Maverick, HARM, Harpoon, laser bombs, bombs, rockets, cannon |
| <img src="website/shots/jet-f14.png" width="150" alt="F-14B Tomcat"> | **F-14B Tomcat** | US Navy | Swings its wings and shoots further than anyone. A radar officer sits behind you and talks to you. | Up to six Phoenix, Sidewinder, Sparrow, laser bombs, bombs, cannon |
| <img src="website/shots/jet-a6.png" width="150" alt="A-6E Intruder"> | **A-6E Intruder** | US Navy | A night bomber with no gun and no afterburner. Your bombardier finds the target. | Up to 24 bombs, laser bombs, HARM, Harpoon |
| <img src="website/shots/jet-f104.png" width="150" alt="F-104G Starfighter"> | **F-104G Starfighter** | Taiwan | Tiny wings, and hardly anything outruns it. Dive in, shoot, and leave. | Sidewinder, bombs, rockets, cannon |
| <img src="website/shots/jet-f16.png" width="150" alt="F-16C"> | **F-16C** | Taiwan | Small, light and quick to turn. Fights in the air and hits the ground well. | Sidewinder, AIM-120, Maverick, HARM, laser bombs, bombs, rockets, cannon |
| <img src="website/shots/jet-f15.png" width="150" alt="F-15C Eagle"> | **F-15C Eagle** | Taiwan | Strong engines and a strong radar, made only to win in the air. | Up to eight missiles, Sidewinder and AIM-120, cannon |
| <img src="website/shots/jet-j11.png" width="150" alt="J-11"> | **J-11** | China | The heavy Chinese fighter, a Su-27 built under licence. Fuel for the whole strait inside. | R-73, R-27, bombs, cluster bombs, rockets, cannon |
| <img src="website/shots/jet-mig21.png" width="150" alt="MiG-21"> | **MiG-21** | China | Small, simple and fast, with a short radar. Get close unseen. | Up to four PL-5, bombs, rockets, cannon |
| <img src="website/shots/jet-mig29.png" width="150" alt="MiG-29"> | **MiG-29** | China | The one to have in a close turning fight. Watch the fuel. | R-73, R-27, bombs, rockets, cannon |
| <img src="website/shots/jet-su33.png" width="150" alt="Su-33"> | **Su-33** | China, carrier | Leaves China's carrier over a ramp, without a catapult, and comes back to a wire. | R-73, R-27, bombs, cluster bombs, rockets, cannon |

### Vietnam 1966

Rolling Thunder. Period paint, period weapons, and cockpits full of dials.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-a1.png" width="150" alt="A-1H Skyraider"> | **A-1H Skyraider** | US Navy | A propeller, a tail wheel and hours of fuel. You begin the campaign in it, and hand it in for the Skyhawk on the fifth day. | Bombs, rockets, four cannons |
| <img src="website/shots/jet-a4.png" width="150" alt="A-4E Skyhawk"> | **A-4E Skyhawk** | US Navy | Tiny and nimble, with no afterburner. It flies in 1972 as well. | Shrike, Sidewinder, bombs, rockets, cannon |
| <img src="website/shots/jet-a6a.png" width="150" alt="A-6A Intruder"> | **A-6A Intruder** | US Navy | Finds its target in cloud and at night. The bombardier sits beside you. It flies in 1972 as well. | Up to 24 bombs, Shrike, cluster bombs, Sidewinder |
| <img src="website/shots/jet-f100.png" width="150" alt="F-100D Super Sabre"> | **F-100D Super Sabre** | US Air Force | The first fighter that was supersonic in level flight, and by now a hard-working bomber. | Sidewinder, bombs, rockets, four cannons |
| <img src="website/shots/jet-f105.png" width="150" alt="F-105D Thunderchief"> | **F-105D Thunderchief** | US Air Force | Big, heavy and very fast down low. It carried most of the bombs that went north. | Bombs, Sidewinder, rockets, cannon |
| <img src="website/shots/jet-f4c.png" width="150" alt="F-4C Phantom"> | **F-4C Phantom** | US Air Force | Two engines, two seats, eight missiles and no gun. | Sparrow, Sidewinder, bombs, rockets |
| <img src="website/shots/jet-f104c.png" width="150" alt="F-104C Starfighter"> | **F-104C Starfighter** | US Air Force | Escort from Da Nang. It climbs like nothing else and turns like nothing you want. | Sidewinder, bombs, rockets, cannon |
| <img src="website/shots/jet-mig17.png" width="150" alt="MiG-17F"> | **MiG-17F** | North Vietnam | Slow, with three big cannons, and it turns inside everyone. It flies in 1972 as well. | Three cannons, bombs, rockets |
| <img src="website/shots/jet-mig21pf.png" width="150" alt="MiG-21PF"> | **MiG-21PF** | North Vietnam | Up fast, one pass with two missiles, and home. It has no gun. | Two K-13 heat missiles, bombs, rockets |

### Vietnam 1972

Linebacker. The Skyhawk, the Intruder and the MiG-17 of 1966 are still here, and these four join them.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-a7.png" width="150" alt="A-7E Corsair II"> | **A-7E Corsair II** | United States | One seat, hours of fuel, and an early, plain head-up display that works out where the bombs will fall. | Shrike, Walleye, Sidewinder, laser bombs, bombs, rockets, cannon |
| <img src="website/shots/jet-f4.png" width="150" alt="F-4E Phantom"> | **F-4E Phantom** | United States | The Phantom with a gun in its nose, and laser bombs under its wings. | Sparrow, Sidewinder, laser bombs, bombs, cannon |
| <img src="website/shots/jet-mig19s.png" width="150" alt="MiG-19S"> | **MiG-19S** | North Vietnam | The Chinese-built J-6. Climbs well and hits hard with three cannons. | Three cannons, bombs, rockets |
| <img src="website/shots/jet-mig21mf.png" width="150" alt="MiG-21MF"> | **MiG-21MF** | North Vietnam | More missiles than the older one, and a gun at last. | Up to four K-13 heat missiles, cannon, bombs, rockets |

### Free flight only

These four wait for campaigns of their own. Take them up in free flight over either map.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-jf17.png" width="150" alt="JF-17"> | **JF-17** | Free flight | A light fighter with modern screens and guided weapons. | PL-5, SD-10, laser bombs, anti-radar and anti-ship missiles, cannon |
| <img src="website/shots/jet-mig19.png" width="150" alt="MiG-19P"> | **MiG-19P** | Free flight | The radar version. Climbs well and hits hard with two cannons. | Heat missiles, bombs, rockets, cannon |
| <img src="website/shots/jet-mig23.png" width="150" alt="MiG-23"> | **MiG-23** | Free flight | Swings its wings back and runs. Hit once and leave. | R-60, R-24, bombs, rockets, cannon |
| <img src="website/shots/jet-mig31.png" width="150" alt="MiG-31"> | **MiG-31** | Free flight | Huge, very fast, and made to shoot from far away. A weapons officer sits behind you. | Four R-33, R-40, R-60, cannon |

## Multiplayer

Run the PixCS server at home, and your friends can join the same war on either side, leave, and find it further along next time. Up to twelve pilots fly for each side. A web page controls the weather, the time of day, the scenario, passwords, and who may stay. Friends are marked in green, with their names.

<table><tr>
<td width="50%"><img src="website/shots/mates.png" alt="Friends on a server, marked in green"><br><sub>Friends on a server, marked in green</sub></td>
<td width="50%"><img src="website/shots/75.png" alt="Joining a server from the game"><br><sub>Joining a server from the game</sub></td>
</tr></table>

The server runs on any 64-bit Linux computer, with Docker, on CasaOS, or by itself. See [server/README.md](server/README.md) or the [set-up page](https://pixcs.joelvwebb.com/setup.html).

## The companion app

An Android app puts the switches, the moving map, the mission and the flight manual beside you. It finds the game on your home network by itself. Other devices can open the same page in a browser.

<p><img src="website/shots/app-tablet.png" width="66%" alt="Map and controls side by side on a tablet"> <img src="website/shots/app-phone-controls.png" width="19%" alt="Aircraft switches on a phone"></p>

## Install and play

| | You need | How |
|---|---|---|
| Windows | 64-bit Windows 10 or 11 | [Download](https://pixcs.joelvwebb.com/download.html) the one file and open it. Windows may warn you, because the file has no paid signature: choose More info, then Run anyway |
| Linux | 64-bit Ubuntu 22.04, Linux Mint 21, Zorin OS 17, Debian 12 or newer | [Download](https://pixcs.joelvwebb.com/download.html) the `.deb` file and open it |

For your first flight, choose Single missions, then First flight. The game tells you what to do, step by step.

| Key | What it does |
|---|---|
| S / W | Pull up / push down |
| A / D | Roll, and steer on the ground |
| Q / E | Rudder |
| Shift, Ctrl | More power, less power |
| G, H, B | Wheels, hook, brakes |
| M, V, T, Space | Arm the weapons, choose one, choose a target, fire |
| / | Radio: tower, deck, tanker and crew |
| F2 | Outside view |
| P | Pause and large map |
| F1 | Flight manual, with all the other keys |

## Build it yourself

You need Rust. On Linux you also need the ALSA development package (`libasound2-dev` on Debian and Ubuntu).

```bash
cargo run --release
```

The server for shared wars:

```bash
cargo run --release --bin pixcs-server
```

The tests fly real missions, so they take a few minutes:

```bash
cargo test
```

## How the code is laid out

| Folder | What is in it |
|---|---|
| `src` | The game, and the server in `src/bin` |
| `assets` | Pictures, models, maps and sounds that are built into the game |
| `art` | Python that draws the cockpits, models and maps |
| `phone` | The companion app |
| `server` | Docker and CasaOS files, with instructions |
| `website` | The website and its builder |
| `pkg` | Scripts that make the packages. They use the author's own toolchain folder, see `pkg/env.sh` |

The game is written with [macroquad](https://macroquad.rs). `src/sim.rs` holds the flight and the fighting, `src/war.rs` the campaigns, `src/view.rs` and `src/cabs.rs` the cockpits, and `src/net.rs` and `src/server.rs` multiplayer.

## What comes next

Version 1.3 goes to the Solomon Islands in 1943, with a Corsair squadron on an island strip, carrier fighters, dive bombers and torpedo bombers, and a paper chart instead of a moving map. After that come the Gulf War and Korea. Nothing here has a date.

## Licence

PixCS is under the [MIT licence](LICENSE). The website's Roboto Condensed font has [its own licence](website/media/LICENSE-roboto.txt).

PixCS is not connected with any armed force or aircraft maker.

# PixCS, Pixel Combat Simulator

A combat flight simulator in pixels, for Windows and Linux. Start your engines on an airfield in Kent, an island strip in the Solomons or a carrier in the Gulf of Tonkin, and fly in a war that carries on without you.

![F/A-18C cockpit at dusk](website/shots/44.png)

**[Download the game](https://pixcs.joelvwebb.com/download.html)** | **[Website and video](https://pixcs.joelvwebb.com)** | **[Flight manual](https://pixcs.joelvwebb.com/manual.html)** | **[Changes](https://pixcs.joelvwebb.com/changes.html)**

This is version 1.4.1. PixCS is free, plays offline, and is written in Rust.

- **54 aircraft**, from the Spitfire and the Bf 109 to the F-15C and the MiG-31, each with its own cockpit and its own way of flying
- **6 campaigns** in real time: Battle of Britain 1940, Solomons 1943, Normandy 1944, Vietnam 1966, Vietnam 1972 and Taiwan 1998, from either side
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
- [Report a problem](#report-a-problem)

## In the cockpit

Press M for the kneeboard: a chart with your route, the course, the distance and the time to go.

Every cockpit is drawn after the real one, and the instruments are right for their year. The switches work with the mouse or a key. Look round with the mouse, over your shoulder too. In two-seaters, a crew member watches the radar, warns you and answers your questions.

<table><tr>
<td width="50%"><img src="website/shots/pit-f14.png" alt="F-14B Tomcat"><br><sub>F-14B Tomcat</sub></td>
<td width="50%"><img src="website/shots/79.png" alt="MiG-21, with its turquoise panel"><br><sub>MiG-21, with its turquoise panel</sub></td>
</tr></table>

<table><tr>
<td width="50%"><img src="website/shots/pit-a1.png" alt="A-1H Skyraider"><br><sub>A-1H Skyraider</sub></td>
<td width="50%"><img src="website/shots/nam-pit.png" alt="F-4 Phantom on the way north in 1972"><br><sub>F-4 Phantom on the way north in 1972</sub></td>
</tr></table>

<table><tr>
<td width="50%"><img src="website/shots/pit-f4u.png" alt="F4U-1A Corsair, 1943"><br><sub>F4U-1A Corsair, 1943</sub></td>
<td width="50%"><img src="website/shots/pit-kate.png" alt="B5N Kate: a bar with pegs for a sight"><br><sub>B5N Kate: a bar with pegs for a sight</sub></td>
</tr></table>

<table><tr>
<td width="50%"><img src="website/shots/pit-spit1.png" alt="Spitfire Mk I, 1940"><br><sub>Spitfire Mk I, 1940</sub></td>
<td width="50%"><img src="website/shots/pit-fw190a.png" alt="Fw 190A, 1944"><br><sub>Fw 190A, 1944</sub></td>
</tr></table>

Fly with the keyboard, a game pad, a joystick, or a full HOTAS with pedals. Every axis and button can be set as you like. You can also step outside and look at the aircraft from all sides, put on night vision goggles, and eject when it all goes wrong.

<table><tr>
<td width="50%"><img src="website/shots/20.png" alt="Night vision goggles over the front"><br><sub>Night vision goggles over the front</sub></td>
<td width="50%"><img src="website/shots/56.png" alt="Ejecting"><br><sub>Ejecting</sub></td>
</tr><tr>
<td width="50%"><img src="website/shots/knee.png" alt="The kneeboard map, on M"><br><sub>The kneeboard map, on M</sub></td>
<td width="50%"><img src="website/shots/pit-b25.png" alt="B-25D Mitchell, 1943"><br><sub>B-25D Mitchell, 1943</sub></td>
</tr></table>

## The campaigns

The war runs in real time. Trucks drive to the front, ships cross the water, and both air forces send patrols, strikes and bombers of their own. What you destroy stays destroyed. The war goes on while you sit in the ready room, and you can make time run faster there.

Pick a task from the board, or click on the map and set your own. Or take no orders at all: choose your aircraft, your base and your weapons, go out, and hit what you find. It all counts.

<table><tr>
<td width="50%"><img src="website/shots/37.png" alt="Taiwan 1998: the ready room map"><br><sub>Taiwan 1998: the ready room map</sub></td>
<td width="50%"><img src="website/shots/nam-map.png" alt="Vietnam: the map with the trail and the front"><br><sub>Vietnam: the map with the trail and the front</sub></td>
</tr></table>

**Battle of Britain 1940.** The Luftwaffe tries to break Fighter Command, and barges gather in the French ports. Radar stations on the coast see the raids coming, and Sector tells you where to meet them. If the RAF is worn down and enough barges are ready, the invasion comes and the war goes on in front of London. Fly for either side.

<table><tr>
<td width="50%"><img src="website/shots/chan-stuka.png" alt="Stukas on their way to a convoy"><br><sub>Stukas on their way to a convoy</sub></td>
<td width="50%"><img src="website/shots/chan-balloon.png" alt="Barrage balloons over London"><br><sub>Barrage balloons over London</sub></td>
</tr><tr>
<td width="50%"><img src="website/shots/city-london.png" alt="London: Parliament and Westminster Bridge"><br><sub>London: Parliament and Westminster Bridge</sub></td>
<td width="50%"><img src="website/shots/chan-raid.png" alt="Heavy bombers on their way to a target"><br><sub>Heavy bombers on their way to a target</sub></td>
</tr></table>

**Normandy 1944.** D-Day, over the same map four years later. Break the tanks in front of Saint-Lo, Caen and Lisieux, cut the bridges over the Seine, hunt columns and trains, guard the Fortresses, and open the road to Paris. Or fly for the Luftwaffe and throw the landing back into the sea.

<table><tr>
<td width="50%"><img src="website/shots/chan-dday.png" alt="The Normandy map in the ready room"><br><sub>The Normandy map in the ready room</sub></td>
<td width="50%"><img src="website/shots/chan-bocage.png" alt="A Spitfire IX over the hedgerows"><br><sub>A Spitfire IX over the hedgerows</sub></td>
</tr></table>

**Solomons 1943.** The Marines hold a beach on Bougainville, and Rabaul lies two hundred miles beyond. Fly the Corsair or the Lightning from island strips, or Hellcats, Wildcats, dive bombers and torpedo bombers from the carriers. Or fly the Zero, the Val and the Kate for Japan. There are no missiles and no radar.

<table><tr>
<td width="50%"><img src="website/shots/pac-dive.png" alt="A steep dive on a transport. The gunner reads out the height"><br><sub>A steep dive on a transport. The gunner reads out the height</sub></td>
<td width="50%"><img src="website/shots/pac-torpedo.png" alt="A torpedo run: low, slow and straight"><br><sub>A torpedo run: low, slow and straight</sub></td>
</tr></table>

There is no moving map either. You have a compass, a clock and a paper chart. Every two minutes the pilot pencils in a dot where you should be by now, and the wind sees to it that you are not quite there. Find an island you know, listen for the homing signal in Morse, or ask a tower for a steer. A switch in the settings shows your true place.

<table><tr>
<td width="50%"><img src="website/shots/pac-chart.png" alt="Where am I? The chart of 1943"><br><sub>Where am I? The chart of 1943</sub></td>
<td width="50%"><img src="website/shots/pac-rescue.png" alt="The flying boat comes for a pilot in the water"><br><sub>The flying boat comes for a pilot in the water</sub></td>
</tr></table>

**Taiwan Strait 1998.** PLA forces hold three beachheads on the west coast. The American battle group stands off the east coast while the Marines prepare to land. Fly as an American naval aviator, a Taiwanese fighter pilot, or for the PLA from Fujian or the carrier Liaoning. Taiwan holds when every beachhead is gone or the Chinese regiment has no aircraft left. It falls with two of its cities, the battle group, or your last aircraft.

**Vietnam 1966.** Rolling Thunder. The North sends men and guns down the trail and over the demilitarised zone. Cut the bridges, hunt the trucks, bring back pilots who were shot down, and hold the line at Quang Tri, Dong Ha and Hue. Or defend Hanoi in a MiG, led by controllers on the ground.

**Vietnam 1972.** Linebacker, on the same map six years later: laser bombs, better MiGs, and missiles nearly everywhere. Escort the B-52s, or stop them. If you have fought the war of 1966 to its end, this one begins with what became of it.

<table><tr>
<td width="50%"><img src="website/shots/nam-bridge.png" alt="Over the bridge at Thanh Hoa"><br><sub>Over the bridge at Thanh Hoa</sub></td>
<td width="50%"><img src="website/shots/nam-rescue.png" alt="Covering a rescue in the A Shau valley"><br><sub>Covering a rescue in the A Shau valley</sub></td>
</tr></table>

Tasks come up as the war needs them: ground support, road columns, depots and airfields, missile sites, ships, enemy fighters, escorts, rescues, and the defence of bases and the fleet. You can take up to three wingmen, and choose the weapons of each. Every war also has single missions for both sides, and free flight over its whole map.

The wars in PixCS are invented. A few of the aircraft in the 1998 war were not really there, and of the battles in the Solomons only the one for Torokina is as it was.

## Weapons and defence

Choose what hangs under each wing, for yourself and for each wingman: heat and radar missiles, torpedoes, Maverick, HARM and Shrike, Harpoon, laser bombs, plain and cluster bombs, rocket pods, and fuel tanks that cost you weight and drag. Each aircraft carries only what suits it and its year.

<table><tr>
<td width="50%"><img src="website/shots/wing-arms.png" alt="Choosing the weapons of a wingman"><br><sub>Choosing the weapons of a wingman</sub></td>
<td width="50%"><img src="website/shots/missile.png" alt="A missile is coming: which side, how long, what to do"><br><sub>A missile is coming: which side, how long, what to do</sub></td>
</tr></table>

The other side shoots back with fighters, flak and missiles. A warning set shows who is looking at you. Chaff, flares, jammers, a hard turn at the right moment and the hills between you and the radar keep you alive.

## Carriers, airfields and tankers

Bombs leave craters in a runway, on both sides. A wheel in one at speed ends the flight, enough of them close the field, and gangs fill them one by one. In a campaign you take off from where you last landed.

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

### Battle of Britain 1940

The first Spitfire against the first 109s. Guns, small bombs, and an engine that may cut out when you push the nose down.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-spit1.png" width="150" alt="Spitfire Mk I"> | **Spitfire Mk I** | Britain | Turns inside a 109 and answers at a touch. Its engine cuts out below zero G, so roll over before you dive. | Eight machine guns |
| <img src="website/shots/jet-hurr.png" width="150" alt="Hurricane Mk I"> | **Hurricane Mk I** | Britain | Slower, sturdier and very steady to shoot from. It turns best of all. The engine cuts out as well. | Eight machine guns |
| <img src="website/shots/jet-blen.png" width="150" alt="Blenheim Mk IV"> | **Blenheim Mk IV** | Britain | A light bomber with a gunner in the turret. It goes for the invasion barges, low and in a hurry. | Eight small bombs or two 500 lb bombs, two guns |
| <img src="website/shots/jet-emil.png" width="150" alt="Bf 109E"> | **Bf 109E** | Germany | Climbs best, and its engine never cuts out: push the nose down and you are gone. Watch the fuel over London. | Two cannons, two machine guns, one 250 kg or four 50 kg bombs |
| <img src="website/shots/jet-bf110.png" width="150" alt="Bf 110C"> | **Bf 110C** | Germany | Two engines, long legs, and all its guns in the nose. Do not turn with a Spitfire. | Two cannons, four machine guns, bombs, drop tanks |
| <img src="website/shots/jet-stuka.png" width="150" alt="Ju 87B Stuka"> | **Ju 87B Stuka** | Germany | Dive brakes, a siren, and a pull-out that works by itself. Fighters eat it alive. | 250 kg or 500 kg bomb, four 50 kg bombs, machine guns |
| <img src="website/shots/jet-ju88.png" width="150" alt="Ju 88A"> | **Ju 88A** | Germany | A fast bomber with four men in one glass nose. It can dive too. It flies in 1944 as well. | Ten 50 kg bombs, four 250 kg or two 500 kg bombs |

### Normandy 1944

The same Channel four years later. Everything is faster and heavier, and most of it carries bombs.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-spit9.png" width="150" alt="Spitfire Mk IX"> | **Spitfire Mk IX** | Britain | The Spitfire grown up: cannons, a supercharger with two speeds, and an engine that runs at any G. | Two cannons, four machine guns, 500 lb bomb, drop tank |
| <img src="website/shots/jet-typh.png" width="150" alt="Typhoon Mk IB"> | **Typhoon Mk IB** | Britain | The fastest thing near the ground, with rockets that tanks fear. Poor up high. | Four cannons, eight rockets, two bombs up to 1,000 lb |
| <img src="website/shots/jet-moss.png" width="150" alt="Mosquito Mk VI"> | **Mosquito Mk VI** | Britain | Two Merlins and a body of wood. It goes far, low and alone, and runs from fighters. | Four cannons, four machine guns, four 500 lb bombs, rockets |
| <img src="website/shots/jet-p51.png" width="150" alt="P-51D Mustang"> | **P-51D Mustang** | US Army | Goes to the target and back with the bombers, and is fast at every height. | Six machine guns, bombs, drop tanks |
| <img src="website/shots/jet-p47.png" width="150" alt="P-47D Thunderbolt"> | **P-47D Thunderbolt** | US Army | Eight guns and seven tons. Nothing gets away from it downhill, and it comes home with holes. | Eight machine guns, three bombs, rockets, drop tanks |
| <img src="website/shots/jet-p38j.png" width="150" alt="P-38J Lightning"> | **P-38J Lightning** | US Army | The late Lightning, with stronger engines. From high up, a steep dive sets the stick in stone. | One cannon, four machine guns, two bombs up to 1,000 lb, drop tanks |
| <img src="website/shots/jet-gustav.png" width="150" alt="Bf 109G"> | **Bf 109G** | Germany | Stronger and heavier than the Emil. It climbs with anyone, but the stick sets hard at speed. | One cannon, two heavy machine guns, bomb, drop tank |
| <img src="website/shots/jet-fw190a.png" width="150" alt="Fw 190A"> | **Fw 190A** | Germany | Rolls faster than anything. Bank one way, then the other, and dive. | Four cannons, two heavy machine guns, bomb, drop tank |
| <img src="website/shots/jet-fw190f.png" width="150" alt="Fw 190F"> | **Fw 190F** | Germany | The one for the front: more armour, and bombs under belly and wings. | Two cannons, two heavy machine guns, bombs up to 500 kg |

### Solomons 1943

Propellers, guns, bombs and torpedoes. No radar and no missiles.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-f4u.png" width="150" alt="F4U-1A Corsair"> | **F4U-1A Corsair** | US Marines | The fastest thing in the Solomons, with a long nose that hides the runway. Dive, shoot, climb away. | Six machine guns, bombs, drop tank |
| <img src="website/shots/jet-p38.png" width="150" alt="P-38G Lightning"> | **P-38G Lightning** | US Army | Two engines, and all its guns in the nose, so they hit at any distance. Climbs away from everything. | One cannon, four machine guns, bombs, drop tanks |
| <img src="website/shots/jet-f6f.png" width="150" alt="F6F-3 Hellcat"> | **F6F-3 Hellcat** | US Navy | Nearly as fast as the Corsair and much kinder on a deck. The best one to start with. | Six machine guns, bombs, drop tank |
| <img src="website/shots/jet-f4f.png" width="150" alt="F4F-4 Wildcat"> | **F4F-4 Wildcat** | US Navy | The fighter of the hard first year. Slower than a Zero, but it holds together. | Six machine guns, two small bombs, drop tanks |
| <img src="website/shots/jet-sbd.png" width="150" alt="SBD-5 Dauntless"> | **SBD-5 Dauntless** | US Navy | Slow and steady, with holes in its brakes, and a bomb that goes where you point. A gunner sits behind you. | One 1,000 lb bomb, small bombs, two machine guns |
| <img src="website/shots/jet-sb2c.png" width="150" alt="SB2C-1C Helldiver"> | **SB2C-1C Helldiver** | US Navy | The bigger, faster dive bomber that took over from the Dauntless. Heavy in the hands. | Bomb bay for 1,000 lb, two cannons |
| <img src="website/shots/jet-tbf.png" width="150" alt="TBF-1C Avenger"> | **TBF-1C Avenger** | US Navy | The torpedo bomber. Go in low and slow, aim ahead of the bow, and turn away behind the ship. | Mk 13 torpedo or four 500 lb bombs, two machine guns |
| <img src="website/shots/jet-b25.png" width="150" alt="B-25D Mitchell"> | **B-25D Mitchell** | US Army | The medium bomber with a nose full of guns. Open the bay before the run, not over the target. | Eight machine guns ahead, up to 3,000 lb of bombs inside |
| <img src="website/shots/jet-zero.png" width="150" alt="A6M Zero"> | **A6M Zero** | Japan | Turns inside everything and flies for hours. No armour, and tanks that burn. | Two cannons, two machine guns, small bombs, drop tank |
| <img src="website/shots/jet-val.png" width="150" alt="D3A Val"> | **D3A Val** | Japan | Fixed wheels, a very steady dive, and light enough to fight once the bomb is gone. | One 250 kg bomb, small bombs, two machine guns |
| <img src="website/shots/jet-kate.png" width="150" alt="B5N Kate"> | **B5N Kate** | Japan | Carries the best torpedo of the war, and no gun for the pilot. Go in low and leave low. | Type 91 torpedo or two 250 kg bombs |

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

These four wait for campaigns of their own. Take them up in free flight over any map.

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
| Linux with Snap (new, still being tested) | 64-bit Ubuntu or another system with Snap | [Download](https://pixcs.joelvwebb.com/download.html) the `.snap` file and follow [these steps](https://pixcs.joelvwebb.com/setup.html#snap). To build it yourself, see [pkg/SNAP.md](pkg/SNAP.md) |

For your first flight, choose Single missions, then First flight. The game tells you what to do, step by step.

| Key | What it does |
|---|---|
| S / W | Pull up / push down |
| A / D | Roll, and steer on the ground |
| Q / E | Rudder |
| Shift, Ctrl | More power, less power |
| G, H, B | Wheels, hook, brakes |
| F6, V, T, Space | Arm the weapons, choose one, choose a target, fire |
| Z, X | Guns and missiles, bombs and rockets (air and ground mode in the newer jets) |
| M | Kneeboard map |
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

The Arctic in the middle 1970s comes next, the cold war turned hot, then Taiwan in 2027 and the Arctic of today with modern aircraft. The Gulf War and Korea are planned after them. Nothing here has a date.

## Report a problem

Found a bug, or something that does not work in the game, the app or the server? [Open an issue](https://github.com/joelvwebb/pixcs/issues). Say which version you have (it is at the bottom left of the first screen), Windows or Linux, the aircraft and mission, what you did, and what happened. A picture helps.

## Licence

PixCS is under the [MIT licence](LICENSE). The website's Roboto Condensed font has [its own licence](website/media/LICENSE-roboto.txt).

PixCS is not connected with any armed force or aircraft maker.

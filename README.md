# PixCS, Pixel Combat Simulator

A combat flight simulator in pixels, for Windows, Linux and Android tablets. Start your engines on an airfield in Kent, an island strip in the Solomons or a carrier in the Gulf of Tonkin, and fly in a war that carries on without you.

![F/A-18C cockpit at dusk](website/shots/44.png)

**[Download the game](https://pixcs.joelvwebb.com/download.html)** | **[Website and video](https://pixcs.joelvwebb.com)** | **[Flight manual](https://pixcs.joelvwebb.com/manual.html)** | **[Changes](https://pixcs.joelvwebb.com/changes.html)**

This is version 3.0.1. PixCS is free, plays offline, and is written in Rust.

- **224 aircraft and helicopters**, from the Spitfire and the Bf 109 to the F-35 and the J-20, each with its own cockpit and its own way of flying
- **24 campaigns** in real time: Battle of Britain 1940, Midway 1942, Malta 1942, Solomons and Kursk 1943, Normandy 1944, Germany and Japan 1945, Korea 1951, the Bering Strait 1965, Vietnam 1966 and 1972, Arctic 1975, Yom Kippur 1973, Iran and Iraq 1980, Falklands 1982, the Baltic 1984, Central Europe 1985, Gulf War 1991, Taiwan 1998, and Taiwan, the Arctic, the Bering Strait and Korea in 2030, from either side
- **Your own pilot and paint**, for every air force and time, with the markings of real squadrons
- **Helicopters** from the Huey to the Apache, the Ka-52 and the Osprey: land troops, bring supplies, fly out the wounded, lift pilots out of the sea, hunt tanks and submarines
- **Full-size maps** with airfields, carrier groups that sail, weather, and day and night
- **A new look, still in pixels**: deep clouds that throw shadows, sun and shade on everything that flies, floats or drives, vapour trails and wakes, and aircraft with plates, rivets, hatches and worn paint. One switch goes back to the classic look
- **Heavy bombers**, with a bomb aimer's sight and gun positions you can sit in
- **A pilot's logbook** with ranks, campaign medals, 35 feats in bronze, silver and gold, and accomplishments for each air force
- **A flight school**, and an editor for missions of your own
- **Damage by section**: a wing can lose its end, one of two engines can stop, a tank can leak, and the aircraft flies on as well as it can
- **Into the Merge**, a dogfight mode: one against one or two against two, guns only, against friends or AI pilots, nine matches at once on any map
- **Helmet displays and a data link** in the modern jets: look around with your figures before your eyes, and see and shoot at what your friends see
- **Training grounds in Nevada**, with bombing ranges, drones, dogfight zones, Las Vegas, Hoover Dam and a run through the Grand Canyon
- **Multiplayer** on your home network without any server, or on your own server with up to 24 pilots in one lasting war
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

Press M for the kneeboard: a chart with your route, the course, the distance and the time to go. Aircraft without screens have no other map in the cockpit, as it was.

Every cockpit is drawn after the real one, and the instruments are right for their year. The switches work with the mouse or a key. Look round with the mouse, over your shoulder too. In two-seaters, a crew member watches the radar, warns you and answers your questions.

<table><tr>
<td width="50%"><img src="website/shots/pit-f14.png" alt="F-14B Tomcat"><br><sub>F-14B Tomcat</sub></td>
<td width="50%"><img src="website/shots/79.png" alt="MiG-21, with its turquoise panel"><br><sub>MiG-21, with its turquoise panel</sub></td>
</tr></table>

<table><tr>
<td width="50%"><img src="website/shots/pit-a1.png" alt="A-1H Skyraider"><br><sub>A-1H Skyraider</sub></td>
<td width="50%"><img src="website/shots/nam-pit.png" alt="A-7E Corsair II on the way north in 1972"><br><sub>A-7E Corsair II on the way north in 1972</sub></td>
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

**Midway 1942.** Four Japanese carriers against three American ones. Find them before they find you. A carrier can be sunk, and then her aircraft have no deck to come home to.

**Bering Strait 1965 and 2030.** Fifty-five miles of ice and water between Alaska and Siberia, bombers over the ice and submarines under it. Americans and Canadians against the Soviet Union, and again against Russia in our own time.

**Yom Kippur 1973.** Egypt comes over the canal and Syria over the Golan in the same hour. Hold two fronts with too few aircraft, under the thickest belt of missiles there was, or keep the bridges standing for the other side.

<table><tr>
<td width="50%"><img src="website/shots/yom-giza.png" alt="The pyramids"><br><sub>The pyramids of Giza</sub></td>
<td width="50%"><img src="website/shots/yom-jerusalem.png" alt="Jerusalem"><br><sub>The old city of Jerusalem</sub></td>
</tr></table>

**Iran and Iraq 1980.** Tomcats and Phantoms against MiGs, Sukhois and the first Mirages, from the marshes to the Zagros.

**The Baltic 1984.** A Soviet landing in Sweden that never was. Viggens and Drakens from roads, landing ships in the skerries, and nobody coming to help.

<table><tr>
<td width="50%"><img src="website/shots/bal-visby.png" alt="Visby"><br><sub>The walls of Visby</sub></td>
<td width="50%"><img src="website/shots/bal-stockholm.png" alt="Stockholm"><br><sub>The old town of Stockholm</sub></td>
</tr></table>

**Malta 1942.** An island with three airfields in the middle of somebody else's sea. Meet the raids in a Spitfire, sink what sails to Tripoli in a Beaufighter or a Swordfish, or fly for Germany and Italy from Sicily and try to starve the place out.

<table><tr>
<td width="50%"><img src="website/shots/mal-valletta.png" alt="Valletta"><br><sub>Valletta and the Grand Harbour</sub></td>
<td width="50%"><img src="website/shots/mal-map.png" alt="The map of the campaign"><br><sub>The map of the campaign</sub></td>
</tr></table>

**Central Europe 1985.** The war everyone trained for. Three Soviet armies come through the inner German border, and NATO has to hold until the divisions from America have landed.

<table><tr>
<td width="50%"><img src="website/shots/eur-berlin.png" alt="Berlin"><br><sub>Berlin in 1985</sub></td>
<td width="50%"><img src="website/shots/eur-a10.png" alt="An A-10"><br><sub>An A-10 over the hills of Hesse</sub></td>
</tr></table>

**Kursk 1943.** July on the steppe, from Orel to Kharkov, with Moscow on the northern edge of the map. The largest tank battle of the war goes on below you. Hunt tanks in a Shturmovik with a gunner behind you, keep the fighters off the Pe-2s, and hold the line until the counterattack. Or fly the cannon Stuka and the Hs 129 for the Luftwaffe and try to close the pocket.

<table><tr>
<td width="50%"><img src="website/shots/ost-kursk.png" alt="Kursk"><br><sub>The town of Kursk</sub></td>
<td width="50%"><img src="website/shots/ost-map.png" alt="The map of the campaign"><br><sub>The map of the campaign</sub></td>
</tr></table>

**Japan 1945.** The last summer of the war, from Okinawa to Osaka. Escort Superfortresses, strike railways and the fleet at Kure, and stop the kamikazes before they reach the ships. In August the American player has to decide about the atomic bomb: fly the Enola Gay to Hiroshima, for which the game gives no points and no medal, or refuse, and then the landing on Kyushu begins in November.

<table><tr>
<td width="50%"><img src="website/shots/mid-map.png" alt="The map of Midway in the ready room"><br><sub>The map of Midway in the ready room</sub></td>
<td width="50%"><img src="website/shots/jap-map.png" alt="The map of Japan in the ready room"><br><sub>The map of Japan in the ready room</sub></td>
</tr></table>

**Falklands 1982.** Harriers from Hermes and Invincible guard the landing in San Carlos Water. Skyhawks and Daggers come over the hills at a hundred feet, and the Super Etendards look for the carriers with the last Exocets. The islands are at full size, and the mainland is 400 miles away.

<table><tr>
<td width="50%"><img src="website/shots/falk-map.png" alt="The map of the Falklands in the ready room"><br><sub>The map of the Falklands in the ready room</sub></td>
<td width="50%"><img src="website/shots/jet-gr3.png" alt="Harrier GR.3"><br><sub>Harrier GR.3</sub></td>
</tr></table>

**Germany 1945.** February, from the fields of Norfolk to Berlin, Munich and Prague. A thousand bombers at a time go for the oil and the railways while the armies stand before the Rhine. Sit in a Fortress, Liberator, Lancaster or Halifax with nine others round you, or guard them in a Mustang, a Tempest or the first Meteors. Or fly the last fighters of the Luftwaffe, the Me 262, and the rocket that guards Leuna.

<table><tr>
<td width="50%"><img src="website/shots/ger-stream.png" alt="In a Fortress on the way to Berlin"><br><sub>In a Fortress on the way to Berlin</sub></td>
<td width="50%"><img src="website/shots/ger-jet.png" alt="An Me 262 over Germany"><br><sub>An Me 262 over Germany</sub></td>
</tr><tr>
<td width="50%"><img src="website/shots/ger-gate.png" alt="The Brandenburg Gate"><br><sub>The Brandenburg Gate</sub></td>
<td width="50%"><img src="website/shots/ger-map.png" alt="The map of the campaign"><br><sub>The map of the campaign</sub></td>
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

**Arctic 1975.** The Cold War turns hot in the north of Norway, over a map from Bodo to the White Sea. Fly for the US, Norway, Canada or Denmark, or for the Soviet Union. Sweden and Finland are neutral and guard their borders.

**Gulf War 1991.** The first night over Baghdad, Scud launchers that hide in the western desert, the Republican Guard on the road to Kuwait, and oil wells that burn under black smoke. Fly one of fourteen aircraft for the coalition, from the Hornet to the A-10 and the F-117. Or fly the Mirage F1 and the MiGs of Iraq against far too many.

<table><tr>
<td width="50%"><img src="website/shots/gulf-night.png" alt="In the Nighthawk over Baghdad"><br><sub>In the Nighthawk over Baghdad</sub></td>
<td width="50%"><img src="website/shots/gulf-scud.png" alt="A Scud leaves its launcher at dusk"><br><sub>A Scud leaves its launcher at dusk</sub></td>
</tr><tr>
<td width="50%"><img src="website/shots/gulf-wells.png" alt="The burning oil wells of Kuwait"><br><sub>The burning oil wells of Kuwait</sub></td>
<td width="50%"><img src="website/shots/gulf-a10.png" alt="An A-10 finds trucks on the road"><br><sub>An A-10 finds trucks on the road</sub></td>
</tr></table>

**Korea 1951.** The Chinese army attacks towards Seoul. Sabres and MiG-15s meet over the Yalu, where the MiGs have fields nobody may bomb, while Mustangs, Corsairs and the first jets hunt trains and trucks behind the front. Guns only.

<img src="website/shots/kor51-alley.png" alt="Sabres in MiG Alley, 1951">

**Korea 2030.** The guns north of Seoul have opened fire. The KF-21, the F-15K and the F-35 meet hundreds of old MiGs, and the clock runs for the city.

**Taiwan Strait 2030 and Arctic 2030.** The same maps in our own time: stealth, long missiles, jammers, jets that land upright, and air forces from Taiwan to Finland.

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

A hit does not have to be the end. Damage has a place: the end of a wing, one engine, a fuel tank, the tail, the controls, the radar. Each changes how the aircraft flies, everyone can see it from outside, and the same holds for whoever you shoot at. A fire can often be put out, and a tired aircraft can be nursed home.

## Carriers, airfields and tankers

Bombs leave craters in a runway, on both sides. A wheel in one at speed ends the flight, enough of them close the field, and gangs fill them one by one. In a campaign you take off from where you last landed.

You begin parked. Call the tower, taxi out, and take off. On a carrier, the deck crew brings you to the catapult. The ship keeps sailing while you are away, so look for it on the chart. Afterwards come back to the wire, or to your own parking place, and let the ground crew refuel and rearm the aircraft without leaving the war. In between, there is a tanker to find.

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
| <img src="website/shots/jet-he111.png" width="150" alt="He 111H"> | **He 111H** | Germany | The bomber of the Blitz, with a nose all of glass and wide round wings. Steady, slow, and glad of an escort. | Eight 250 kg bombs, six guns worked by the crew |
| <img src="website/shots/jet-do17.png" width="150" alt="Do 17Z"> | **Do 17Z** | Germany | The thin bomber they called the flying pencil. Quicker than the Heinkel in a shallow dive, with half the load. | Twenty 50 kg or four 250 kg bombs, six guns worked by the crew |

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

### Germany 1945

The heavy bombers, the fighters that guard them, and the first jets. The Mustang, Thunderbolt, Lightning, Typhoon, Mosquito, Bf 109G and Fw 190 of 1944 fly here too, and the four heavies also fly over Normandy.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-b17.png" width="150" alt="B-17G Flying Fortress"> | **B-17G Flying Fortress** | US Army | The Fortress of the Eighth Air Force. High, steady and full of guns, and it comes home on two engines. | Up to 6,000 lb of bombs, ten guns worked by the crew |
| <img src="website/shots/jet-b24.png" width="150" alt="B-24D Liberator"> | **B-24D Liberator** | US Army | Faster and farther than the Fortress, and harder work at the wheel. The wing is long and thin. | Up to 8,000 lb of bombs, guns worked by the crew |
| <img src="website/shots/jet-lancaster.png" width="150" alt="Lancaster B.I"> | **Lancaster B.I** | Britain | One bay 33 feet long, and four Merlins. It carries what no other bomber can. | Up to 14,000 lb of bombs, three gun turrets |
| <img src="website/shots/jet-halifax.png" width="150" alt="Halifax B.III"> | **Halifax B.III** | Britain | The other half of Bomber Command, with four Hercules engines and a square, roomy body. | Up to 9,000 lb of bombs, eight guns in two turrets |
| <img src="website/shots/jet-tempest.png" width="150" alt="Tempest V"> | **Tempest V** | Britain | The Typhoon with a thin wing. Nothing with a propeller is faster low down. It waits for jets near their fields. | Four 20 mm cannons, two bombs up to 1,000 lb, drop tanks |
| <img src="website/shots/jet-spitfire14.png" width="150" alt="Spitfire XIV"> | **Spitfire XIV** | Britain | A Griffon engine and five blades. It climbs like nothing else, and swings the other way at take-off. | Two cannons, two machine guns, 500 lb bomb, drop tank |
| <img src="website/shots/jet-meteor3.png" width="150" alt="Meteor F.3"> | **Meteor F.3** | Britain | The first British jet squadron, painted white for the winter. Quiet, smooth, and kind to its pilot. | Four 20 mm cannons, belly tank |
| <img src="website/shots/jet-me262.png" width="150" alt="Me 262A"> | **Me 262A** | Germany | The jet the escorts feared. One fast pass through the formation, and away. Move the throttle slowly. | Four 30 mm cannons, 24 R4M rockets, two 250 kg bombs |
| <img src="website/shots/jet-me163.png" width="150" alt="Me 163B Komet"> | **Me 163B Komet** | Germany | A rocket for seven and a half minutes, then a glider on a skid. It guards the oil works at Leuna. | Two 30 mm cannons |
| <img src="website/shots/jet-he162.png" width="150" alt="He 162A"> | **He 162A** | Germany | A small wooden jet with the engine on its back. It rolls faster than anything in this war, and has fuel for half an hour. | Two 20 mm cannons |
| <img src="website/shots/jet-ar234.png" width="150" alt="Ar 234B Blitz"> | **Ar 234B Blitz** | Germany | A jet bomber with nothing in front of you but glass. A shallow dive, drop, and gone. | Three bombs up to 500 kg. No guns |
| <img src="website/shots/jet-fw190d.png" width="150" alt="Fw 190D-9"> | **Fw 190D-9** | Germany | The long-nosed 190. As fast as a Mustang, and it guards the jets while they land. | Two cannons, two heavy machine guns, bomb or drop tank |
| <img src="website/shots/jet-bf109k.png" width="150" alt="Bf 109K-4"> | **Bf 109K-4** | Germany | The last and fastest 109. It climbs away from trouble, but the stick is set in cement at speed. | One 30 mm cannon, two heavy machine guns, bomb or drop tank |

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

### Midway 1942

Three days in June. The carriers find each other or they do not, and everything else follows from that. The F4F Wildcat and the TBF Avenger fly for America too, and the B5N2 for Japan. These seven are new.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-sbd3.png" width="150" alt="SBD-3 Dauntless"> | **SBD-3 Dauntless** | United States | Slow, tough and dead straight in a dive. Come over at 14,000 feet, open the brakes and point it at the deck. | 1,000 lb bomb, small bombs, two guns, rear gunner |
| <img src="website/shots/jet-tbd.png" width="150" alt="TBD-1 Devastator"> | **TBD-1 Devastator** | United States | The oldest aircraft on the deck. It has to fly low, straight and slow to let its torpedo go. | Torpedo, bombs, one gun, rear gunner |
| <img src="website/shots/jet-f2a.png" width="150" alt="F2A-3 Buffalo"> | **F2A-3 Buffalo** | United States | What the Marines on Midway had to fight with. One dive from above, then away. | Four heavy machine guns, small bombs |
| <img src="website/shots/jet-b17e.png" width="150" alt="B-17E Flying Fortress"> | **B-17E Flying Fortress** | United States | Ten men and eleven guns. It searches all day, and bombs ships from high up. | Eight 500 lb or four 1,000 lb bombs, gunners |
| <img src="website/shots/jet-zero21.png" width="150" alt="A6M2 Zero"> | **A6M2 Zero** | Japan | The light Zero of 1941. Nothing at Midway can turn with it, and one short burst sets it on fire. | Two 20 mm cannons, two machine guns, small bombs |
| <img src="website/shots/jet-d3a1.png" width="150" alt="Aichi D3A1"> | **Aichi D3A1** | Japan | The dive bomber that Japan began the war with. Fixed wheels, very exact, and nimble once the bomb is gone. | 550 lb bomb, two small bombs, two guns, rear gunner |

### Kursk 1943

The largest tank battle of the war, seen from just above the tanks. The Bf 109G, the Fw 190A and F and the Ju 88 fly for Germany too. These seven are new.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-il2.png" width="150" alt="Il-2 Shturmovik"> | **Il-2 Shturmovik** | Red Air Force | Engine and crew sit in a tub of armour steel. Slow, very hard to kill, and it goes for tanks with small bombs, rockets and cannon. | Two 23 mm cannons, two machine guns, bombs, rockets, rear gunner |
| <img src="website/shots/jet-yak9t.png" width="150" alt="Yak-9"> | **Yak-9** | Red Air Force | Light, simple and quick to turn. Best below 13,000 feet, and the choice of the French pilots of the Normandie squadron. | One 20 mm cannon, one machine gun |
| <img src="website/shots/jet-la5.png" width="150" alt="La-5FN"> | **La-5FN** | Red Air Force | A big engine on a small wooden airframe. Near the ground it is as fast as a Focke-Wulf. | Two 20 mm cannons, two small bombs |
| <img src="website/shots/jet-pe2.png" width="150" alt="Pe-2"> | **Pe-2** | Red Air Force | A dive bomber that began as a fighter. It is quick, and it lands fast too. | Bombs up to 250 kg, five machine guns, crew of three |
| <img src="website/shots/jet-p39.png" width="150" alt="P-39N Airacobra"> | **P-39N Airacobra** | Red Air Force | From America, with the engine behind the pilot and a 37 mm cannon in the nose. Do not let it spin. | 37 mm cannon, two heavy machine guns, a bomb or a tank |
| <img src="website/shots/jet-ju87g.png" width="150" alt="Ju 87G"> | **Ju 87G** | Luftwaffe | The last Stuka carries two 37 mm guns with twelve rounds each. One hit through the engine deck stops a tank. | Two 37 mm guns, two machine guns, rear gunner |
| <img src="website/shots/jet-hs129.png" width="150" alt="Hs 129B"> | **Hs 129B** | Luftwaffe | A small armoured cabin between two captured French engines, built to hunt tanks. | 30 mm gun, two 20 mm cannons, two machine guns, bombs |

### Japan 1945

The last summer of the war, from Okinawa to Osaka. The Mustang, the Corsair, the Helldiver and the Avenger fly for America too. These ten are new.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-b29.png" width="150" alt="B-29 Superfortress"> | **B-29 Superfortress** | United States | Pressurised, fast and high, with gun turrets that a computer aims. It begins in the air on the way in from Tinian. | 500 lb bombs, 1,000 lb bombs or fire clusters |
| <img src="website/shots/jet-silver.png" width="150" alt="B-29 Silverplate"> | **B-29 Silverplate** | United States | The version of the 509th Group: no turrets, one very large bomb bay. The Enola Gay was one of them. | One 10,000 lb pumpkin bomb |
| <img src="website/shots/jet-p47n.png" width="150" alt="P-47N Thunderbolt"> | **P-47N Thunderbolt** | United States | The long-range Thunderbolt, from Ie Shima to Kyushu and back. | Eight heavy machine guns, rockets, bombs, tanks |
| <img src="website/shots/jet-f6f5.png" width="150" alt="F6F-5 Hellcat"> | **F6F-5 Hellcat** | United States | The backbone of the carriers, with a gyro sight that shows how far to lead. | Six heavy machine guns, rockets, bombs |
| <img src="website/shots/jet-zero52.png" width="150" alt="A6M5 Zero"> | **A6M5 Zero** | Japan | The Zero of the end. Still light, still without armour. | Two 20 mm cannons, two machine guns, a bomb |
| <img src="website/shots/jet-shiden.png" width="150" alt="N1K2-J Shiden-Kai"> | **N1K2-J Shiden-Kai** | Japan | Flaps that move by themselves in a turn, and the best pilots who were left. | Four 20 mm cannons, bombs |
| <img src="website/shots/jet-hayate.png" width="150" alt="Ki-84 Hayate"> | **Ki-84 Hayate** | Japan | Fast, strong and armoured: the best fighter that Japan built in numbers. | Two 20 mm cannons, two heavy machine guns, bombs |
| <img src="website/shots/jet-raiden.png" width="150" alt="J2M3 Raiden"> | **J2M3 Raiden** | Japan | A barrel of an engine, made to climb at bombers. | Four 20 mm cannons |
| <img src="website/shots/jet-suisei.png" width="150" alt="D4Y3 Suisei"> | **D4Y3 Suisei** | Japan | A slim dive bomber with its bomb inside. | One 500 kg bomb, two machine guns |
| <img src="website/shots/jet-betty.png" width="150" alt="G4M2 Betty"> | **G4M2 Betty** | Japan | A torpedo bomber that can carry the Ohka, a rocket with a pilot in it. | Torpedo, bombs or the Ohka |

### Taiwan Strait 1998

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-f18.png" width="150" alt="F/A-18C Hornet"> | **F/A-18C Hornet** | US Navy | Does everything, and forgives a lot. The best aircraft to start with. | Sidewinder, AIM-120, Maverick, HARM, Harpoon, laser bombs, bombs, rockets, cannon |
| <img src="website/shots/jet-f14.png" width="150" alt="F-14B Tomcat"> | **F-14B Tomcat** | US Navy | Swings its wings and shoots further than anyone. A radar officer sits behind you and talks to you. | Up to six Phoenix, Sidewinder, Sparrow, laser bombs, bombs, cannon |
| <img src="website/shots/jet-a6.png" width="150" alt="A-6E Intruder"> | **A-6E Intruder** | US Navy | A night bomber with no gun and no afterburner. Your bombardier finds the target. | Up to 24 bombs, laser bombs, HARM, Harpoon |
| <img src="website/shots/jet-f104.png" width="150" alt="F-104G Starfighter"> | **F-104G Starfighter** | Taiwan | Tiny wings, and hardly anything outruns it. Dive in, shoot, and leave. | Sidewinder, bombs, rockets, cannon |
| <img src="website/shots/jet-f16.png" width="150" alt="F-16C"> | **F-16C** | Taiwan | Small, light and quick to turn. Fights in the air and hits the ground well. | Sidewinder, AIM-120, Maverick, HARM, laser bombs, bombs, rockets, cannon |
| <img src="website/shots/jet-f15.png" width="150" alt="F-15C Eagle"> | **F-15C Eagle** | Taiwan | Strong engines and a strong radar, made only to win in the air. | Up to eight missiles, Sidewinder and AIM-120, cannon |
| <img src="website/shots/jet-mirage98.png" width="150" alt="Mirage 2000-5"> | **Mirage 2000-5** | Taiwan | Brand new at Hsinchu. The French delta climbs like nothing else on the island and turns superbly once. | MICA, Magic 2, bombs, two cannons |
| <img src="website/shots/jet-f5e.png" width="150" alt="F-5E Tiger II"> | **F-5E Tiger II** | Taiwan | Built on the island in hundreds. Small, quick to turn and hard to see, with a short radar. | Sidewinder, Maverick, bombs, rockets, two cannons |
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

### Arctic 1975

The Cold War turns hot in the north of Norway. The Phantom, the Corsair, the Intruder, the Starfighter and the MiG-23 fly here too, in the paint of their squadrons.

| | Aircraft | For | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-f14a.png" width="150" alt="F-14A Tomcat"> | **F-14A Tomcat** | the West | The first Tomcat: Phoenix missiles that reach 60 miles and wings that sweep by themselves. Its engines are weaker than those of the later one, so keep your speed up. | Phoenix, Sparrow, Sidewinder, cannon |
| <img src="website/shots/jet-f4j.png" width="150" alt="F-4J Phantom"> | **F-4J Phantom** | the West | The Navy Phantom, with a hook and a probe. Sparrows and Sidewinders, no cannon, a radar officer behind you. Fast, smoky and heavy. | Sparrow, Sidewinder, bombs, rockets |
| <img src="website/shots/jet-f111.png" width="150" alt="F-111E"> | **F-111E** | the West | The Aardvark: a night bomber that flies low through any weather. Its wings swing, 24 bombs hang under them, and the officer beside you runs the attack radar. No cannon. | Up to 24 bombs, cluster bombs, Sidewinder |
| <img src="website/shots/jet-f5a.png" width="150" alt="F-5A Freedom Fighter"> | **F-5A Freedom Fighter** | the West | The Freedom Fighter: tiny, light and honest, with two cannons and two Sidewinders. No radar at all. Canada flew the same aircraft as the CF-5. | Sidewinder, bombs, rockets, two cannons |
| <img src="website/shots/jet-cf101.png" width="150" alt="CF-101B Voodoo"> | **CF-101B Voodoo** | the West | The Voodoo: very fast in a straight line, with four Falcons on a door that turns over and a navigator who works the radar. Pull too hard and the nose pitches up. | Falcon missiles behind a turning door |
| <img src="website/shots/jet-draken.png" width="150" alt="J 35F Draken"> | **J 35F Draken** | Sweden and finland | The Draken: a double delta that climbs like a rocket and lands on roads. Radar and heat Falcons and one big cannon. Denmark and Finland flew it too. For free flight: Sweden is neutral. | Falcon missiles, rockets, cannon |
| <img src="website/shots/jet-viggen.png" width="150" alt="AJ 37 Viggen"> | **AJ 37 Viggen** | Sweden and finland | The Viggen: small wings in front, a computer sight, ship killers, and an engine that blows backwards after touchdown to stop on 500 metres of road. For free flight: Sweden is neutral. | Missiles against ships and tanks, rockets, bombs, Sidewinder |
| <img src="website/shots/jet-mig21f.png" width="150" alt="MiG-21F-13"> | **MiG-21F-13** | Sweden and finland | The first MiG-21: light, simple and quick, with one big cannon, two heat missiles and no radar. Finland bought it from Moscow. For free flight: Finland is neutral. | Two K-13 heat missiles, bombs, rockets, cannon |
| <img src="website/shots/jet-mig25.png" width="150" alt="MiG-25P"> | **MiG-25P** | the Soviet Union | The Foxbat: nearly three times the speed of sound, a radar no jammer can blind and four huge missiles. It cannot turn. Go up, go fast, fire, go home. | Four R-40 missiles |
| <img src="website/shots/jet-su15.png" width="150" alt="Su-15TM"> | **Su-15TM** | the Soviet Union | The Flagon: fast, with two engines and hot at landing. Two big radar missiles, two small heat missiles and two gun pods. | R-98, R-60, gun pods |
| <img src="website/shots/jet-su24.png" width="150" alt="Su-24"> | **Su-24** | the Soviet Union | The Fencer: the Soviet answer to the F-111. Swinging wings, bombs, guided missiles and a cannon with six barrels, and a navigator beside you. | Up to 20 bombs, guided missiles, R-60, cannon |
| <img src="website/shots/jet-su17.png" width="150" alt="Su-17M"> | **Su-17M** | the Soviet Union | The Fitter: a tough bomber for the front, with two 30 mm cannons, rockets and guided missiles. Only the outer wings swing. It has no radar. | Guided missiles, bombs, rockets, two cannons |
| <img src="website/shots/jet-mig21bis.png" width="150" alt="MiG-21bis"> | **MiG-21bis** | the Soviet Union | The last and best MiG-21: a stronger engine, a better radar, and radar missiles as well as heat missiles. Still short on fuel. | K-13, R-3R, bombs, rockets, cannon |

### Falklands 1982

Harriers against Skyhawks and Daggers, 8,000 miles from Britain and 400 from Argentina. The Sea Harrier FRS.1 and the A-4C fly here too.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-shar.png" width="150" alt="Sea Harrier FRS.1"> | **Sea Harrier FRS.1** | Britain | Two Sidewinders, two cannons and twenty minutes over the Sound. H turns the nozzles down. It takes off over a ski ramp and lands like a helicopter. | AIM-9L, bombs, rockets, two cannons |
| <img src="website/shots/jet-gr3.png" width="150" alt="Harrier GR.3"> | **Harrier GR.3** | Britain | The bomb truck. No radar, a moving map, and nothing but height to save you from the rifles below. | Bombs, cluster bombs, laser bombs, rockets, two cannons |
| <img src="website/shots/jet-a4b.png" width="150" alt="A-4B Skyhawk"> | **A-4B Skyhawk** | Argentina | Bought used and flown harder than anyone planned. A tanker on the way, a hill to hide behind, one pass. | Bombs, two cannons |
| <img src="website/shots/jet-a4c.png" width="150" alt="A-4C Skyhawk"> | **A-4C Skyhawk** | Argentina | The next Skyhawk, with a bit more engine and a small radar for the ground. | Bombs, two cannons |
| <img src="website/shots/jet-dagger.png" width="150" alt="IAI Dagger"> | **IAI Dagger** | Argentina | A Mirage from Israel without a radar. Fast and straight, with five minutes of fuel over the islands. | Bombs, Shafrir, two cannons |
| <img src="website/shots/jet-mirage3.png" width="150" alt="Mirage IIIEA"> | **Mirage IIIEA** | Argentina | The fighter that should clear the way. Strong up high, thirsty down low. | R.530, Magic, two cannons |
| <img src="website/shots/jet-etendard.png" width="150" alt="Super Etendard"> | **Super Etendard** | Argentina | One Exocet, one chance. Climb, look, fire, turn for home. | Exocet, Magic, bombs, two cannons |
| <img src="website/shots/jet-pucara.png" width="150" alt="IA-58 Pucara"> | **IA-58 Pucara** | Argentina | Two propellers and a grass field on the islands. It hunts helicopters and trucks between the hills. | Two cannons, four machine guns, bombs, rockets |

### Gulf War 1991

The Hornet, Tomcat, Intruder, Corsair, Eagle, Strike Eagle and Falcon fly here in the paint and with the weapons of 1991, and for Iraq the MiG-29, MiG-25, MiG-23, MiG-21, Su-17, Su-24 and Su-25. These seven are new.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-a10.png" width="150" alt="A-10A Thunderbolt II"> | **A-10A Thunderbolt II** | US Air Force | The Warthog: an armoured cannon with wings. Slow, patient and very hard to bring down. A television screen shows what its Mavericks see. | 30 mm cannon, Maverick, bombs, cluster bombs, rockets, AIM-9M |
| <img src="website/shots/jet-f117.png" width="150" alt="F-117A Nighthawk"> | **F-117A Nighthawk** | US Air Force | Radar hardly sees it, so it goes alone, over the middle of Baghdad, and only in the dark. | Two 2,000 lb laser bombs. No gun |
| <img src="website/shots/jet-f111f.png" width="150" alt="F-111F"> | **F-111F** | US Air Force | The strongest Aardvark, with an infrared camera under its belly. At night it picks tanks out of the sand, one bomb for each. | Laser bombs, bombs, cluster bombs, AIM-9 |
| <img src="website/shots/jet-f4g.png" width="150" alt="F-4G Wild Weasel"> | **F-4G Wild Weasel** | US Air Force | A Phantom without a gun and with ears for every radar. It goes in first and keeps the missiles quiet. | HARM, Maverick, AIM-7, AIM-9 |
| <img src="website/shots/jet-av8b91.png" width="150" alt="AV-8B Harrier II"> | **AV-8B Harrier II** | US Marines | The first Harrier of the Marines, with a television eye in the nose. It flies from short strips close to the front. | 25 mm cannon, bombs, cluster bombs, Maverick, rockets, AIM-9M |
| <img src="website/shots/jet-tornado1.png" width="150" alt="Tornado GR.1"> | **Tornado GR.1** | Britain | In the pink paint of the desert. Two hundred feet over the runway in the dark, or laser bombs from higher up. | JP233, bombs, laser bombs, ALARM, AIM-9L, two cannons |
| <img src="website/shots/jet-miragef1.png" width="150" alt="Mirage F1EQ"> | **Mirage F1EQ** | Iraq | Iraq's best: quick, easy to land, with radar missiles for the bombers and an Exocet for the ships. | Super 530, Magic, Exocet, AS-30L, bombs, rockets, two cannons |

### Korea 1951

Guns only. The first jets meet over the Yalu, and the last fighters with propellers work in the valleys.

| | Aircraft | For | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-f86.png" width="150" alt="F-86E Sabre"> | **F-86E Sabre** | the United Nations | The one that meets the MiGs. A tail that stays in your hand near the speed of sound, and a small radar that measures the distance for the sight. | Six machine guns, drop tanks, two bombs |
| <img src="website/shots/jet-f80.png" width="150" alt="F-80C Shooting Star"> | **F-80C Shooting Star** | the United Nations | Straight wings and an honest nature. Too slow for MiGs, good for everything on the ground. | Six machine guns, bombs, rockets, tip tanks |
| <img src="website/shots/jet-f84.png" width="150" alt="F-84E Thunderjet"> | **F-84E Thunderjet** | the United Nations | Needs all of the runway, then carries a load far and keeps it steady. | Six machine guns, bombs, rockets, tip tanks |
| <img src="website/shots/jet-f51.png" width="150" alt="F-51D Mustang"> | **F-51D Mustang** | the United Nations | The Mustang of 1944 with bombs and rockets, on rough strips near the front. A hole in the cooler ends the day. | Six machine guns, bombs, rockets |
| <img src="website/shots/jet-f82.png" width="150" alt="F-82G Twin Mustang"> | **F-82G Twin Mustang** | the United Nations | Two Mustangs on one wing, for the night. It flies for hours. | Six machine guns, bombs, rockets, drop tanks |
| <img src="website/shots/jet-seafury.png" width="150" alt="Sea Fury FB.11"> | **Sea Fury FB.11** | the United Nations | The last word in propeller fighters. In 1952 one shot down a MiG. | Four cannons, bombs, rockets, drop tanks |
| <img src="website/shots/jet-meteor.png" width="150" alt="Meteor F.8"> | **Meteor F.8** | the United Nations | Two engines and four cannons in the nose. The Australians flew it against MiGs, then against trucks, which went better. | Four cannons, rockets, belly tank |
| <img src="website/shots/jet-f9f.png" width="150" alt="F9F-2 Panther"> | **F9F-2 Panther** | the carriers | Slow for a jet, strong, and easy on the deck. It guards the others and hits bridges. | Four cannons, bombs, rockets |
| <img src="website/shots/jet-f2h.png" width="150" alt="F2H-2 Banshee"> | **F2H-2 Banshee** | the carriers | Two small engines, and at home very high up. | Four cannons, bombs, rockets |
| <img src="website/shots/jet-f4u4.png" width="150" alt="F4U-4 Corsair"> | **F4U-4 Corsair** | the carriers | The Corsair with a stronger engine and four blades, over the front every day. | Six machine guns, bombs, rockets, drop tank |
| <img src="website/shots/jet-ad4.png" width="150" alt="AD-4 Skyraider"> | **AD-4 Skyraider** | the carriers | Carries more than a Fortress did, and dives like a rock with its brakes out. | Two cannons, up to fifteen bombs or rockets, torpedo |
| <img src="website/shots/jet-mig15.png" width="150" alt="MiG-15bis"> | **MiG-15bis** | the North | Climbs away from everything. Three heavy cannons that end a fight in one hit, if they hit. It shakes and pulls near the speed of sound. | One 37 mm and two 23 mm cannons, drop tanks |
| <img src="website/shots/jet-yak9.png" width="150" alt="Yak-9P"> | **Yak-9P** | the North | Small, light and quick to turn. The fighter the North began the war with. | One cannon through the propeller, two more over the engine |
| <img src="website/shots/jet-la11.png" width="150" alt="La-11"> | **La-11** | the North | A big round engine, long legs and three cannons. It goes for the bombers at night. | Three 23 mm cannons |
| <img src="website/shots/jet-il10.png" width="150" alt="Il-10"> | **Il-10** | the North | The last Sturmovik: armour round the crew, a gunner behind, and bombs for the airfields round Seoul. | Cannons, bombs, rockets |

### Korea 2030

Some of the newest fighters in the world on one side of the line, some of the oldest on the other. The F-35s, the F-16 and the Super Hornets fly here as well, and for the North the MiG-29, MiG-23 and MiG-21.

| | Aircraft | For | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-kf21.png" width="150" alt="KF-21 Boramae"> | **KF-21 Boramae** | South Korea | South Korea's own fighter. It looks like a small Raptor and carries its long missiles half sunk in the belly. | Meteor, IRIS-T, guided bombs, cannon |
| <img src="website/shots/jet-fa50.png" width="150" alt="FA-50 Golden Eagle"> | **FA-50 Golden Eagle** | South Korea | Small, cheap and nimble, with one engine and a full set of screens. Close to the front it is always there first. | AIM-9, Maverick, guided bombs, rockets, cannon |
| <img src="website/shots/jet-su25.png" width="150" alt="Su-25"> | **Su-25** | the North | Slow, armoured, and hard to bring down. It comes low between the hills and carries whatever is left. | Bombs, rockets, guided missiles, heat missiles, cannon |

### Taiwan Strait 2030

Stealth, screens from side to side, and missiles that reach fifty miles.

| | Aircraft | For | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-f22.png" width="150" alt="F-22A Raptor"> | **F-22A Raptor** | the United States | The Raptor: almost unseen by radar, faster than sound without the afterburner, and more agile than anything it meets. Everything hangs inside. The doors open for a moment when you fire. | AIM-120D, AIM-9X, GBU-32, cannon |
| <img src="website/shots/jet-f35a.png" width="150" alt="F-35A Lightning II"> | **F-35A Lightning II** | the United States | The Lightning II. Radar sees it late, and its own sensors see everything. There is no glass before you: the sight is in the helmet. Keep the weapons inside to stay hidden. | AIM-120D, GBU-32, JSM, cannon |
| <img src="website/shots/jet-f35b.png" width="150" alt="F-35B Lightning II"> | **F-35B Lightning II** | the United States | The Lightning II of the Marines. H turns the nozzle down and opens the fan behind your seat: under 250 knots it can hang in the air and land on a parking spot. Less fuel than the others. | AIM-120D, guided bombs, gun pod |
| <img src="website/shots/jet-f35c.png" width="150" alt="F-35C Lightning II"> | **F-35C Lightning II** | the United States | The Lightning II for carriers: bigger wings, a stronger hook and the most fuel of the three. The first stealth jet to go to sea. | AIM-120D, GBU-32, JSM, gun pod |
| <img src="website/shots/jet-f18e.png" width="150" alt="F/A-18E Super Hornet"> | **F/A-18E Super Hornet** | the United States | The Super Hornet: a third bigger than the old one, with eleven places for weapons, a strong radar and missiles for every target. Slow when loaded, and very gentle to land. | AIM-9X, AIM-120D, AIM-174B, JDAM, Maverick, HARM, Harpoon, cannon |
| <img src="website/shots/jet-f18f.png" width="150" alt="F/A-18F Super Hornet"> | **F/A-18F Super Hornet** | the United States | The Super Hornet with two seats. The officer behind you works the radar and calls out what they see. | As the F/A-18E, with an officer behind you |
| <img src="website/shots/jet-av8b.png" width="150" alt="AV-8B+ Harrier II"> | **AV-8B+ Harrier II** | the United States | The Harrier II Plus: H turns the four nozzles down, and it stands still in the air. No afterburner and not fast, but it lives beside the troops and carries Mavericks, guided bombs and rockets. | AIM-9X, AIM-120, Maverick, JDAM, rockets, cannon |
| <img src="website/shots/jet-f16v.png" width="150" alt="F-16V Viper"> | **F-16V Viper** | Taiwan's airfields | The Viper: the Falcon you know with a new radar that tracks twenty targets, a big screen between your knees, and the latest missiles. | AIM-9X, AIM-120, JDAM, Maverick, HARM, Harpoon, cannon |
| <img src="website/shots/jet-fck1.png" width="150" alt="F-CK-1 Ching-kuo"> | **F-CK-1 Ching-kuo** | Taiwan's airfields | The Ching-kuo, built on the island. Small, quick to turn and easy to fly. Sky Sword missiles against aircraft and Wan Chien glide weapons against airfields. | TC-1, TC-2, Wan Chien, Hsiung Feng, cannon |
| <img src="website/shots/jet-mirage.png" width="150" alt="Mirage 2000-5"> | **Mirage 2000-5** | Taiwan's airfields | The French delta. Superb at height, with MICA missiles that are quick off the rail. A tight turn costs a lot of speed, so do not turn for long. | MICA, Magic 2, bombs, two cannons |
| <img src="website/shots/jet-j20.png" width="150" alt="J-20"> | **J-20** | the PLA | The Mighty Dragon: big, fast and hard to see, with six missiles inside and much fuel. It has no cannon. Hunt the tankers and radar aircraft. | PL-15, PL-10 |
| <img src="website/shots/jet-j35.png" width="150" alt="J-35"> | **J-35** | the PLA | The new stealth fighter of the Chinese carriers. Six missiles inside, or two big bombs. It has no cannon. | PL-15, PL-10, guided bombs, ship killers |
| <img src="website/shots/jet-j16.png" width="150" alt="J-16"> | **J-16** | the PLA | The Chinese two-seat Flanker. It carries more than anything else here: ten missiles to the air, ship killers, or the PL-17 that reaches the tankers. | PL-15, PL-10, PL-17, guided bombs, ship killers, cannon |
| <img src="website/shots/jet-j10.png" width="150" alt="J-10C"> | **J-10C** | the PLA | The Vigorous Dragon: a light delta with small wings in front, quick into every turn, with a modern radar and the same long missiles as the big ones. | PL-15, PL-10, guided bombs, cannon |
| <img src="website/shots/jet-j15t.png" width="150" alt="J-15T"> | **J-15T** | the PLA | The carrier Flanker with new engines, a new radar and a bar for the catapult. Heavy to land, strong in a fight. | PL-15, PL-10, guided bombs, ship killers, cannon |

### Arctic 2030

NATO and Russia over the same fjords. The F-22, the F-35s and the Super Hornets fly here as well.

| | Aircraft | For | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-f15e.png" width="150" alt="F-15E Strike Eagle"> | **F-15E Strike Eagle** | NATO | The Strike Eagle: an Eagle for the night and the deep, with a weapons officer behind you and room for twelve bombs. Heavy, and very fast when light. | AIM-120D, AIM-9X, JDAM, JASSM, HARM, bombs, cannon |
| <img src="website/shots/jet-f18a.png" width="150" alt="F/A-18A Hornet"> | **F/A-18A Hornet** | NATO | The first Hornet, plainer than the F/A-18C: round dials for the engines, a film map in the middle, and Sparrows that need your radar until they hit. Canada flies it as the CF-18. | AIM-9L, Sparrow, Maverick, bombs, rockets, cannon |
| <img src="website/shots/jet-gripen.png" width="150" alt="JAS 39E Gripen"> | **JAS 39E Gripen** | NATO | The small one with the long arm. A canard delta that lands on roads, turns in minutes on the ground, and carries seven Meteors. | Meteor, IRIS-T, guided bombs, RBS 15, cannon |
| <img src="website/shots/jet-typhoon2.png" width="150" alt="Eurofighter Typhoon"> | **Eurofighter Typhoon** | NATO | The Typhoon: a canard delta with more push than weight. It climbs and turns like nothing else in Europe. Meteors, Paveways and Brimstones. | Meteor, ASRAAM, Paveway IV, Brimstone, cannon |
| <img src="website/shots/jet-rafale.png" width="150" alt="Rafale C"> | **Rafale C** | NATO | The Rafale does everything in one flight: MICA and Meteor against aircraft, Hammers on the ground, Exocet at sea. | Meteor, MICA, Hammer, Exocet, cannon |
| <img src="website/shots/jet-su35.png" width="150" alt="Su-35S"> | **Su-35S** | Russia | The last single-seat Flanker. Its nozzles turn, so it can point where it does not fly. The strongest radar here, and the R-37M for targets far away. | R-77-1, R-74M, R-37M, guided bombs, cannon |
| <img src="website/shots/jet-su57.png" width="150" alt="Su-57"> | **Su-57** | Russia | The Felon: Russian stealth, though less than the American kind. It holds its missiles inside and is as agile as the Su-35. | R-77-1, R-74M, R-37M, guided bombs, cannon |
| <img src="website/shots/jet-su34.png" width="150" alt="Su-34"> | **Su-34** | Russia | The Fullback: a Flanker with the seats side by side behind armour. Guided bombs, missiles against ships and radars, and enough fuel for the whole map. | Guided bombs, bombs, missiles against ships and radars, R-77-1, cannon |
| <img src="website/shots/jet-su30.png" width="150" alt="Su-30SM"> | **Su-30SM** | Russia | The two-seat Flanker with canards and turning nozzles. The navy uses it for everything, from ships to fighters. | R-77-1, R-74M, guided bombs, ship killers, cannon |
| <img src="website/shots/jet-mig31bm.png" width="150" alt="MiG-31BM"> | **MiG-31BM** | Russia | The Foxhound made new: a stronger radar and R-37M missiles for targets a hundred miles away. Very fast, very heavy, no fighter for turning. | R-37M, R-77-1, R-74M, cannon |

### Helicopters

From Korea on they fly from airfields, from forward bases behind the front and from ships.

| | Aircraft | | It can carry |
|---|---|---|---|
| <img src="website/shots/jet-r181.png" width="150" alt="UH-1H Huey"> | **UH-1H Huey** | The Huey, and the sound of the war. Eleven soldiers, or six stretchers, or a ton and a half of anything, two gunners in the doors, and it lands wherever it fits. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r182.png" width="150" alt="UH-1C Gunship"> | **UH-1C Gunship** | A Huey turned into a gunship: fixed miniguns, rockets on both sides, a grenade launcher in the nose, and two gunners who lean out of the doors. Heavy, so it slides along the ground before it flies. | Rockets, Guns only, Hog, 38 rockets |
| <img src="website/shots/jet-r183.png" width="150" alt="AH-1G Cobra"> | **AH-1G Cobra** | The first helicopter built only to fight, one metre wide. The gunner sits in front and works the turret under the nose, you have the rockets behind him. | Escort, Heavy Hog, Guns only |
| <img src="website/shots/jet-r184.png" width="150" alt="CH-47C Chinook"> | **CH-47C Chinook** | Two rotors, no tail rotor, and a hold you can drive a jeep into. Thirty-three soldiers or nine tons of shells. It is as fast as the gunships, but a very large target when it stands. | Troops, Supplies, Medevac |
| <img src="website/shots/jet-r185.png" width="150" alt="HH-3E Jolly Green"> | **HH-3E Jolly Green** | The Jolly Green Giant goes where a parachute came down. Armour, tanks, two gunners and a hoist with a steel seat that goes down through the trees. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r186.png" width="150" alt="SH-3D Sea King"> | **SH-3D Sea King** | The carrier helicopter that hunts submarines. It hovers low, lets its sonar down on a cable, listens, and moves on. Four torpedoes that find their own way, and a hoist for pilots who went swimming. | Submarine hunt, Rescue, Supplies, Troops |
| <img src="website/shots/jet-r187.png" width="150" alt="H-13 Sioux"> | **H-13 Sioux** | A glass ball, a ladder for a tail and a stretcher on each skid. Four out of five wounded who were flown out in Korea lay on one of these. It lifts very little, less on a hot day, and nothing in the mountains. | Medevac, Supplies, Troops |
| <img src="website/shots/jet-r188.png" width="150" alt="H-19 Chickasaw"> | **H-19 Chickasaw** | The first helicopter that could carry a squad. The engine sits in the nose, you sit high above it, and ten Marines sit behind. In 1951 a whole battalion went up a mountain this way for the first time. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r189.png" width="150" alt="UH-60A Black Hawk"> | **UH-60A Black Hawk** | What came after the Huey: two engines, armour round the crew, wheels that take a hard landing, and a whole squad in one lift. In 1991 three hundred of them went over the border on one morning. | Troops, Supplies, Medevac, Rescue, Long range |
| <img src="website/shots/jet-r190.png" width="150" alt="AH-64A Apache"> | **AH-64A Apache** | Sixteen Hellfires, a cannon that looks where the gunner looks, and eyes for the night. Apaches fired the first shots of the war in the Gulf. Stay behind a hill, rise, fire, sink. | Mixed, Tank killer, Rockets, Long range |
| <img src="website/shots/jet-r191.png" width="150" alt="AH-1W SuperCobra"> | **AH-1W SuperCobra** | The Cobra of the Marines: two engines for the sea, a real cannon under the chin, Hellfires for tanks and Sidewinders for whoever comes too close. | Mixed, Rockets, Escort |
| <img src="website/shots/jet-r192.png" width="150" alt="UH-1N Twin Huey"> | **UH-1N Twin Huey** | A Huey with two engines, for Marines who have to fly it home over water. It carries a squad, wounded, a command post or rockets. | Troops, Supplies, Medevac, Rescue, Gunship |
| <img src="website/shots/jet-r193.png" width="150" alt="CH-47D Chinook"> | **CH-47D Chinook** | The Chinook rebuilt with stronger engines and new blades. Ten tons on the hook or in the hold. In the Gulf it carried the fuel for a whole division across the desert in a day. | Troops, Supplies, Medevac |
| <img src="website/shots/jet-r194.png" width="150" alt="SH-60B Seahawk"> | **SH-60B Seahawk** | The eyes of a destroyer: a radar under the nose, twenty-five sonobuoys in the side, a magnetic bird on a cable, two torpedoes, and a Penguin for ships. | Submarine hunt, Ship attack, Rescue, Supplies, Troops |
| <img src="website/shots/jet-r195.png" width="150" alt="HH-60G Pave Hawk"> | **HH-60G Pave Hawk** | The Black Hawk of the rescue squadrons. More fuel, a hoist, a radar for bad weather and two guns in the windows. It comes by night, a few metres above the ground, to fetch one man. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r196.png" width="150" alt="UH-60M Black Hawk"> | **UH-60M Black Hawk** | The Black Hawk of today: screens in place of dials, wider blades, stronger engines and warners all round. Taiwan, Korea and half of Europe fly it. | Troops, Supplies, Medevac, Rescue, Long range, Armed |
| <img src="website/shots/jet-r197.png" width="150" alt="AH-64E Apache"> | **AH-64E Apache** | The Guardian. The drum above the rotor is a radar that sees tanks through dust and rain while the rest of the aircraft stays behind the trees. Stingers on the wing tips. | Mixed, Tank killer, Rockets, Long range |
| <img src="website/shots/jet-r198.png" width="150" alt="CH-47F Chinook"> | **CH-47F Chinook** | Sixty years after the first one they still build it, now with five screens and a computer that holds the hover in dust. Nothing else the Army has lifts as much. | Troops, Supplies, Medevac |
| <img src="website/shots/jet-r199.png" width="150" alt="MH-60R Seahawk"> | **MH-60R Seahawk** | The best submarine hunter that flies from a destroyer: a dipping sonar that hears for many miles, torpedoes, Hellfires, and a radar that finds a periscope between waves. | Submarine hunt, Ship attack, Rescue, Supplies, Troops |
| <img src="website/shots/jet-r200.png" width="150" alt="MV-22B Osprey"> | **MV-22B Osprey** | It takes off like a helicopter, turns its engines forward and flies like an airplane, twice as fast and three times as far. Slow down in time: the engines need a while to come up again, and it lands hard if you fall into your own wash. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r201.png" width="150" alt="Wessex HU.5"> | **Wessex HU.5** | Junglies. A nose full of turbine, the pilots in a box on top, sixteen Royal Marines behind. One of them put a wire missile through the window of the police station in Stanley. | Troops, Supplies, Medevac, Rescue, Rockets, Missiles |
| <img src="website/shots/jet-r202.png" width="150" alt="Lynx HAS.2"> | **Lynx HAS.2** | Small, quick and at home on a deck that rolls. The Seaspray radar finds a patrol boat, a Sea Skua stops it. No helicopter of its size turns harder. | Submarine hunt, Ship attack, Rescue, Supplies, Troops |
| <img src="website/shots/jet-r203.png" width="150" alt="Sea King HC.4"> | **Sea King HC.4** | The Commando: a Sea King with the sonar taken out and seats put in. By night, with the first goggles the Navy had, they flew the SAS in and out of the islands. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r204.png" width="150" alt="SA 330 Puma"> | **SA 330 Puma** | A French transport, fast and clean, with wheels that fold away. The Argentine army moves its commandos and its supplies between the hills with it, and hides it from the Harriers by day. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r205.png" width="150" alt="SA 342 Gazelle"> | **SA 342 Gazelle** | An egg of glass with a fan in its tail. Four HOT missiles make it a tank hunter as long as nobody sees it, because nothing on it is armoured at all. | HOT missiles, Rockets, Scout |
| <img src="website/shots/jet-r206.png" width="150" alt="Mi-4 Hound"> | **Mi-4 Hound** | The Soviet answer to Korea, built in a year. A radial engine in the nose, clam doors behind, a gondola for the observer below. Slow, strong and everywhere. | Troops, Supplies, Medevac, Rescue |
| <img src="website/shots/jet-r207.png" width="150" alt="Mi-8T Hip"> | **Mi-8T Hip** | More of them were built than of any other helicopter with two engines. Twenty-four soldiers, round windows, and racks for rockets if the landing place is not friendly. | Troops, Supplies, Medevac, Rescue, Rockets, Armed assault |
| <img src="website/shots/jet-r208.png" width="150" alt="Mi-8MTV Hip"> | **Mi-8MTV Hip** | The same bus with the engines of the naval one: armour beside the crew, dust covers over the intakes, flares, and a gun in the door. China bought hundreds of them. | Troops, Supplies, Medevac, Rescue, Rockets, Armed assault |
| <img src="website/shots/jet-r209.png" width="150" alt="Mi-24D Hind"> | **Mi-24D Hind** | The flying tank: eight soldiers behind, a gun in the nose, wings full of rockets, and armour that shrugs off rifles. Fast and heavy. Do not try to hover with a full load, it needs a run. | Assault, Bombs, Troops |
| <img src="website/shots/jet-r210.png" width="150" alt="Mi-24P Hind-F"> | **Mi-24P Hind-F** | The turret made way for two 30 mm cannons on the side, so you point the whole aircraft at what you want to hit. One second of fire is enough for any vehicle that is not a tank. | Tank killer, Rockets, Troops |
| <img src="website/shots/jet-r211.png" width="150" alt="Mi-14PL Haze"> | **Mi-14PL Haze** | A Mi-8 with the hull of a boat. From shore bases it hunts submarines with a sonar on a cable, buoys and one big torpedo in the belly, and if it must it can sit on the water. | Submarine hunt, Rescue, Supplies, Troops |
| <img src="website/shots/jet-r212.png" width="150" alt="Ka-27PL Helix"> | **Ka-27PL Helix** | Two rotors that turn against each other and no tail rotor, so it fits on any deck and does not care where the wind comes from. Sonar, radar and a rocket torpedo. | Submarine hunt, Rescue, Supplies, Troops |
| <img src="website/shots/jet-r213.png" width="150" alt="Ka-52 Alligator"> | **Ka-52 Alligator** | Two pilots side by side in ejection seats, two rotors one above the other, and it can fly sideways as fast as others fly forward. Vikhr missiles reach further than the guns that guard a tank column. | Mixed, Rockets, Escort |
| <img src="website/shots/jet-r214.png" width="150" alt="Mi-28N Havoc"> | **Mi-28N Havoc** | The Russian Apache, and the most heavily armoured helicopter there is: the glass stops a machine gun. Sixteen Atakas, a tank cannon under the nose and a radar ball above the rotor. | Mixed, Escort, Rockets |
| <img src="website/shots/jet-r215.png" width="150" alt="Z-10"> | **Z-10** | The first attack helicopter China drew itself, slim and light. Eight or sixteen AKD-10 missiles, and the TY-90, the only missile ever made for shooting at other helicopters. | Mixed, Tank killer, Escort |
| <img src="website/shots/jet-r216.png" width="150" alt="Z-20"> | **Z-20** | China flew American Black Hawks in Tibet and could not buy more, so it built its own. Five blades, new engines, and a squad on every flight over the strait. | Troops, Supplies, Medevac, Rescue |

### Submarine hunters

| | Aircraft | | It can carry |
|---|---|---|---|
| <img src="website/shots/jet-r217.png" width="150" alt="P-3C Orion"> | **P-3C Orion** | An airliner that became the best submarine hunter there is. Ten hours in the air, 84 buoys, eight torpedoes in the belly and four Harpoons outside. Two engines are often stopped to stay out longer. | Submarine hunt, Ship attack, Both |
| <img src="website/shots/jet-r218.png" width="150" alt="CP-107 Argus"> | **CP-107 Argus** | Canada took the wing of the Britannia airliner, gave it piston engines that sip fuel at low height, and filled the body with sonar people. It stays out for a day and a night, and nobody hurries it. | Submarine hunt, Depth charges, Long watch |
| <img src="website/shots/jet-r219.png" width="150" alt="S-3B Viking"> | **S-3B Viking** | Four people and a computer in a small fat jet. It guards the carrier against submarines, carries Harpoons as well, and hums like a vacuum cleaner, which is what the crews call it: the Hoover. | Submarine hunt, Ship attack, Long watch, Bombs |
| <img src="website/shots/jet-r220.png" width="150" alt="S-2E Tracker"> | **S-2E Tracker** | The first aircraft that could both find a submarine and sink it. Two radials, a searchlight, rockets under the wings, and wings that fold over its back. Argentina still flew it in 1982. | Submarine hunt, Hunt with rockets, Hunt with depth charges |
| <img src="website/shots/jet-r221.png" width="150" alt="P-8A Poseidon"> | **P-8A Poseidon** | A Boeing 737 with a bomb bay. It drops its buoys from high up and listens to 120 of them at a time, where the Orion had to go down to the waves. | Submarine hunt, Ship attack, Both |
| <img src="website/shots/jet-r222.png" width="150" alt="Il-38"> | **Il-38** | The Il-18 airliner with the wing moved forward, a radar in a dome under the chin and a computer that places the buoys itself. The Soviet Orion, flown from the far north and the Pacific coast. | Submarine hunt, Depth charges |
| <img src="website/shots/jet-r223.png" width="150" alt="Be-12 Chaika"> | **Be-12 Chaika** | The Seagull: a flying boat with wheels. The wings are bent to hold the propellers out of the spray. It works near its own coast, where the submarines of the enemy wait for those of the fleet. | Submarine hunt, Depth charges |

### Free flight only

These wait for campaigns of their own. Take them up in free flight over any map.

| | Aircraft | Flies for | What it is like | Weapons |
|---|---|---|---|---|
| <img src="website/shots/jet-jf17.png" width="150" alt="JF-17"> | **JF-17** | Free flight | A light fighter with modern screens and guided weapons. | PL-5, SD-10, laser bombs, anti-radar and anti-ship missiles, cannon |
| <img src="website/shots/jet-mig19.png" width="150" alt="MiG-19P"> | **MiG-19P** | Free flight | The radar version. Climbs well and hits hard with two cannons. | Heat missiles, bombs, rockets, cannon |
| <img src="website/shots/jet-mig23.png" width="150" alt="MiG-23"> | **MiG-23** | Free flight | Swings its wings back and runs. Hit once and leave. | R-60, R-24, bombs, rockets, cannon |
| <img src="website/shots/jet-mig31.png" width="150" alt="MiG-31"> | **MiG-31** | Free flight | Huge, very fast, and made to shoot from far away. A weapons officer sits behind you. | Four R-33, R-40, R-60, cannon |
| <img src="website/shots/jet-tornado.png" width="150" alt="Tornado GR4"> | **Tornado GR4** | | The Tornado: made to go in low, fast and at night. Swinging wings, two seats, Paveways, Brimstones, and ALARM against radars. No match for a fighter in a turn. | Paveway, Brimstone, ALARM, AIM-9L, cannon |
| <img src="website/shots/jet-f16d.png" width="150" alt="F-16D"> | **F-16D** | | The Falcon with two seats. A little heavier, and an officer behind who works the weapons. | AIM-9M, AIM-120, guided bombs, Maverick, HARM, cannon |
| <img src="website/shots/jet-a4f.png" width="150" alt="A-4F Skyhawk"> | **A-4F Skyhawk** | | The Skyhawk with a stronger engine and a hump of new electronics. Light, small and nimble. Gravity and a good eye are the computer. | AIM-9G, bombs, rockets, two cannons |
| <img src="website/shots/jet-a4m.png" width="150" alt="A-4M Skyhawk"> | **A-4M Skyhawk** | | The last new Skyhawk, for the Marines: the strongest engine, a real head-up display, Mavericks, and twice the shells. | AIM-9L, Maverick, bombs, rockets, two cannons |
| <img src="website/shots/jet-a4k.png" width="150" alt="A-4K Kahu"> | **A-4K Kahu** | | New Zealand's Kahu: a Skyhawk with the radar of an F-16, two screens and a head-up display. The best A-4 there ever was. | AIM-9L, Maverick, guided bombs, rockets, two cannons |

## Multiplayer

At home you need no server: one of you chooses Host a LAN game on the Multiplayer page, and the others find it in their list.

For a war that goes on day and night, run the PixCS server at home. Then your friends can join the same war on either side, leave, and find it further along next time. Up to twelve pilots fly for each side. A web page controls the weather, the time of day, the scenario, passwords, and who may stay. Friends are marked in green, with their names.

<table><tr>
<td width="50%"><img src="website/shots/mates.png" alt="Friends on a server, marked in green"><br><sub>Friends on a server, marked in green</sub></td>
<td width="50%"><img src="website/shots/75.png" alt="Joining a server from the game"><br><sub>Joining a server from the game</sub></td>
</tr></table>

**Into the Merge** is for dogfights: one against one or two against two, with guns only. A lobby takes the place of the ready room. Pick one of nine matches and an aircraft, see what the others fly, or put an AI pilot in the empty place. Choose it as the LAN game mode, or on the server's admin page, on any map.

<table><tr>
<td width="50%"><img src="website/shots/merge-lobby.png" alt="The lobby of Into the Merge"><br><sub>The lobby of Into the Merge</sub></td>
<td width="50%"><img src="website/shots/merge-fight.png" alt="A MiG-29 behind an F-16 over Nevada"><br><sub>A MiG-29 behind an F-16 over Nevada</sub></td>
</tr><tr>
<td width="50%"><img src="website/shots/nev-strip.png" alt="Las Vegas from the south"><br><sub>Las Vegas from the south</sub></td>
<td width="50%"><img src="website/shots/nev-canyon.png" alt="The Colorado in the Grand Canyon"><br><sub>The Colorado in the Grand Canyon</sub></td>
</tr></table>

The server runs on 64-bit Linux computers, with Docker, on CasaOS, or by itself. There are packages for the Raspberry Pi and other ARM computers, and an Android app (`phone/server`) that makes a phone the server for its Wi-Fi network. A host can show the server to everybody in the server browser of the game (Multiplayer, Servers). The list behind it is [website/servers.php](website/servers.php). See [server/README.md](server/README.md) or the [set-up page](https://pixcs.joelvwebb.com/setup.html).

## The companion app

An Android app puts the switches, the moving map, the mission and the flight manual beside you. It finds the game on your home network by itself. Other devices can open the same page in a browser.

<p><img src="website/shots/app-tablet.png" width="66%" alt="Map and controls side by side on a tablet"> <img src="website/shots/app-phone-controls.png" width="19%" alt="Aircraft switches on a phone"></p>

## Install and play

| | You need | How |
|---|---|---|
| Windows | 64-bit Windows 10 or 11 | [Download](https://pixcs.joelvwebb.com/download.html) the installer and open it. Windows may warn you, because the file has no paid signature: choose More info, then Run anyway |
| Linux | 64-bit Ubuntu 22.04, Linux Mint 21, Zorin OS 17, Debian 12 or newer | [Download](https://pixcs.joelvwebb.com/download.html) the `.deb` file and open it |
| Linux with Snap (new, still being tested) | 64-bit Ubuntu or another system with Snap | [Download](https://pixcs.joelvwebb.com/download.html) the `.snap` file and follow [these steps](https://pixcs.joelvwebb.com/setup.html#snap). To build it yourself, see [pkg/SNAP.md](pkg/SNAP.md) |
| Android tablet (new) | Android 7 or newer on a 64-bit device, with a mouse and a keyboard | [Download](https://pixcs.joelvwebb.com/download.html) the `.apk` file and follow [these steps](https://pixcs.joelvwebb.com/setup.html#tablet) |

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
| F8 | Missile view: go along with your last missile or bomb |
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

The next releases, in this order. The plan can still change, and nothing here has a date.

**3.1: Start-up, ground crews and Canada**

- Start the engine yourself when you begin on a parking place, with an external power unit beside the aircraft that needed one.
- Ground crews that work differently on a carrier and on an airfield.
- The Canadian CF-5 for Arctic 1975, and bare metal or camouflage for the CF-5 and the CF-104.
- The right Starfighter squadrons on every map.
- A question before Esc leaves a mission or a campaign.
- Multiplayer opens with the list of servers, with a star for your favourites and separate buttons for the local network and for typing an address.
- Repairs to the look of the Huey, the Chickasaw, the Apache, the F-100 and the Starfighter, and a better A-10 cockpit.

**3.2: North Atlantic, Israel and Sinai**

- North Atlantic, a new map from Scotland to Iceland and Norway: the Battle of the Atlantic in 1943, the Iceland Gap in 1991 and an invented crisis in 2030.
- The High Arctic, a second map for 1991 and 2030, with CFB Alert, Thule and the North Pole.
- Three more campaigns on the map of Israel and Sinai: 1948, 1967 and an invented one in 2030.
- New landmarks there, among them Masada and the Old City of Jerusalem.

**3.3: Cockpits and large aircraft**

- Look around the whole cockpit, also behind you.
- More detail in every cockpit, the largest aircraft first, and both seats in bombers with two pilots.
- The helmet of the F-35 shows what is below the aircraft.
- Better models of the helicopters, the bombers and the other large aircraft.

**3.4: The Balkans and Korea 1994**

- The Balkans, a new map: Bosnia in 1995, Kosovo in 1999 and an invented crisis in 2030.
- Korea in 1994, where the talks about the reactor at Yongbyon fail.

## Report a problem

Found a bug, or something that does not work in the game, the app or the server? If the game stops by itself, it offers to open a filled-in report in your browser. For anything else choose Report a problem in its Settings, or [open an issue](https://github.com/joelvwebb/pixcs/issues) here. Say which version you have (it is at the bottom left of the first screen), Windows, Linux or Android, the aircraft and mission, what you did, and what happened. A picture helps.

If the game cannot start, start it once more: it then tries other graphics settings by itself, in a window and without controllers. If that does not help, install the newest graphics driver from Intel, AMD or NVIDIA. PixCS needs OpenGL 3.0 or newer. If it runs but not smoothly, set Graphics to Classic or World detail to Fast in the Settings.

## Licence

PixCS is under the [MIT licence](LICENSE). The website's Roboto Condensed font has [its own licence](website/media/LICENSE-roboto.txt).

PixCS is not connected with any armed force or aircraft maker.

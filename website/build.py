#!/usr/bin/env python3
"""Builds the website into website/site. Run after a release: python3 website/build.py, or with zip for dist/pixcs-website-<version>.zip as well
The manual comes from src/room.rs, the drawings from assets/fig, and the downloads of this version from dist."""
import hashlib, html, os, re, shutil, sys, zipfile
from pathlib import Path
from PIL import Image
HERE = Path(__file__).resolve().parent; ROOT = HERE.parent; SITE = HERE/'site'; sys.path.insert(0, str(ROOT.parent/'game-store'))  # the same letters as art/font.py, without numpy
import font
from changes import log
esc = html.escape
V = re.search(r'^version = "(.*)"', (ROOT/'Cargo.toml').read_text(), re.M)[1]
FILES = {'game': f'pixcs_{V}_amd64.deb', 'snap': f'pixcs_{V}_amd64.snap', 'windows': f'pixcs-{V}-windows-setup.exe', 'android': f'pixcs-{V}-android.apk', 'app': f'pixcs-companion-{V}.apk', 'server': f'pixcs-server-{V}.tar.gz'}

def px(s):
    """Words in the game's own pixel face, as one path; screen readers get the text."""
    d, x = [], 0
    for ch in s:
        if ch == ' ': x += 3; continue
        g = font.G[ch]; d += [f'M{x+i} {y}h1v1h-1z' for y, row in enumerate(g) for i, on in enumerate(row) if on]; x += len(g[0])+1
    return f'<svg class="px" viewBox="0 0 {x-1} 9" role="img" aria-label="{esc(s)}"><path d="{"".join(d)}"/></svg>'

def pic(name):
    im = Image.open(HERE/'shots'/f'{name}.png').convert('RGB'); out = SITE/'img'/f'{name}.webp'
    if not out.exists(): im.save(out, quality=88, method=6)
    return f'img/{name}.webp', im.size
def big(name, alt, caption=False, eager=False):
    src, (w, h) = pic(name)
    return f'<button data-big="{src}"><img src="{src}" width="{w}" height="{h}" alt="{esc(alt)}"{"" if eager else " loading=lazy"}>{f"<span>{esc(alt)}</span>" if caption else ""}</button>'
def size(k): n = (ROOT/'dist'/FILES[k]).stat().st_size; return f'{n/1e6:.1f} MB' if n > 1e5 else f'{n/1e3:.0f} KB'
def link(k, text, cls='go'): return f'<a class="{cls}" href="downloads/{FILES[k]}" download>{text}</a>'

NAV = [('index.html', 'The game'), ('campaigns.html', 'Campaigns'), ('hangar.html', 'Aircraft'), ('merge.html', 'Into the Merge'), ('manual.html', 'Flight manual'), ('setup.html', 'Set-up'), ('changes.html', 'Changes'), ('download.html', 'Download')]
def write(name, title, desc, body):
    nav = ''.join(f'<a href="{h}"{" aria-current=page" if h == name else ""}>{t}</a>' for h, t in NAV)
    (SITE/name).write_text(f'''<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(title)}</title><meta name="description" content="{esc(desc)}">
<meta property="og:title" content="{esc(title)}"><meta property="og:description" content="{esc(desc)}">
<link rel="icon" href="img/logo.png"><link rel="stylesheet" href="style.css?{V}"></head><body>
<a class="skip" href="#main">Skip to the page</a>
<header class="top"><a href="index.html">{px('PixCS')}</a><nav aria-label="Pages">{nav}</nav></header>
<main id="main">
{body}
</main>
<footer><p>PixCS {V}. The war in it is invented. PixCS is not connected with any armed force or aircraft maker.</p><p>PixCS is open source under the MIT licence. <a href="{GIT}">See the code on GitHub</a></p><p>Found a bug, or something that does not work? <a href="{GIT}/issues">Report a problem on GitHub</a></p><p>This site sets no cookies and counts no visitors.</p></footer>
<dialog aria-label="Picture"><form method="dialog"><button>Close</button></form><img src="data:," alt=""><p></p></dialog>
<script src="site.js?{V}"></script></body></html>''')
GIT = 'https://github.com/joelvwebb/pixcs'
def head(t, p): return f'<section class="head"><h1>{px(t)}</h1><p>{p}</p></section>'

GERMANY = ('Germany 1945', 'The heavy bombers, the fighters that guard them, and the first jets. The Mustang, Thunderbolt, Lightning, Typhoon, Mosquito, Bf 109G and Fw 190 of 1944 fly here too, and the four heavies also fly over Normandy.', [('Heavy bombers', 'F7 takes you to the bomb aimer and to each gun.', [
        ('jet-b17', 'B-17G Flying Fortress', 'The Fortress of the Eighth Air Force. High, steady and full of guns, and it comes home on two engines.', 'Up to 6,000 lb of bombs, ten guns worked by the crew'),
        ('jet-b24', 'B-24D Liberator', 'Faster and farther than the Fortress, and harder work at the wheel. The wing is long and thin.', 'Up to 8,000 lb of bombs, guns worked by the crew'),
        ('jet-lancaster', 'Lancaster B.I', 'One bay 33 feet long, and four Merlins. It carries what no other bomber can.', 'Up to 14,000 lb of bombs, three gun turrets'),
        ('jet-halifax', 'Halifax B.III', 'The other half of Bomber Command, with four Hercules engines and a square, roomy body.', 'Up to 9,000 lb of bombs, eight guns in two turrets')]),
    ('Escort and front', '', [
        ('jet-tempest', 'Tempest V', 'The Typhoon with a thin wing. Nothing with a propeller is faster low down. It waits for jets near their fields.', 'Four 20 mm cannons, two bombs up to 1,000 lb, drop tanks'),
        ('jet-spitfire14', 'Spitfire XIV', 'A Griffon engine and five blades. It climbs like nothing else, and swings the other way at take-off.', 'Two cannons, two machine guns, 500 lb bomb, drop tank'),
        ('jet-meteor3', 'Meteor F.3', 'The first British jet squadron, painted white for the winter. Quiet, smooth, and kind to its pilot.', 'Four 20 mm cannons, belly tank')]),
    ('For the Luftwaffe', '', [
        ('jet-me262', 'Me 262A', 'The jet the escorts feared. One fast pass through the formation, and away. Move the throttle slowly.', 'Four 30 mm cannons, 24 R4M rockets, two 250 kg bombs'),
        ('jet-me163', 'Me 163B Komet', 'A rocket for seven and a half minutes, then a glider on a skid. It guards the oil works at Leuna.', 'Two 30 mm cannons'),
        ('jet-he162', 'He 162A', 'A small wooden jet with the engine on its back. It rolls faster than anything in this war, and has fuel for half an hour.', 'Two 20 mm cannons'),
        ('jet-ar234', 'Ar 234B Blitz', 'A jet bomber with nothing in front of you but glass. A shallow dive, drop, and gone.', 'Three bombs up to 500 kg. No guns'),
        ('jet-fw190d', 'Fw 190D-9', 'The long-nosed 190. As fast as a Mustang, and it guards the jets while they land.', 'Two cannons, two heavy machine guns, bomb or drop tank'),
        ('jet-bf109k', 'Bf 109K-4', 'The last and fastest 109. It climbs away from trouble, but the stick is set in cement at speed.', 'One 30 mm cannon, two heavy machine guns, bomb or drop tank')])])
GULF = ('Gulf War 1991', 'The Hornet, Tomcat, Intruder, Corsair, Eagle, Strike Eagle and Falcon fly here in the paint and with the weapons of 1991, and for Iraq the MiG-29, MiG-25, MiG-23, MiG-21, Su-17, Su-24 and Su-25. These seven are new.', [('For the coalition', '', [
        ('jet-a10', 'A-10A Thunderbolt II', 'The Warthog: an armoured cannon with wings. Slow, patient and very hard to bring down. A television screen shows what its Mavericks see.', '30 mm cannon, Maverick, bombs, cluster bombs, rockets, AIM-9M'),
        ('jet-f117', 'F-117A Nighthawk', 'Radar hardly sees it, so it goes alone, over the middle of Baghdad, and only in the dark.', 'Two 2,000 lb laser bombs. No gun'),
        ('jet-f111f', 'F-111F', 'The strongest Aardvark, with an infrared camera under its belly. At night it picks tanks out of the sand, one bomb for each.', 'Laser bombs, bombs, cluster bombs, AIM-9'),
        ('jet-f4g', 'F-4G Wild Weasel', 'A Phantom without a gun and with ears for every radar. It goes in first and keeps the missiles quiet.', 'HARM, Maverick, AIM-7, AIM-9'),
        ('jet-av8b91', 'AV-8B Harrier II', 'The first Harrier of the Marines, with a television eye in the nose. It flies from short strips close to the front.', '25 mm cannon, bombs, cluster bombs, Maverick, rockets, AIM-9M'),
        ('jet-tornado1', 'Tornado GR.1', "In the pink paint of the desert. Two hundred feet over the runway in the dark, or laser bombs from higher up.", 'JP233, bombs, laser bombs, ALARM, AIM-9L, two cannons')]),
    ('For Iraq', '', [('jet-miragef1', 'Mirage F1EQ', "Iraq's best: quick, easy to land, with radar missiles for the bombers and an Exocet for the ships.", 'Super 530, Magic, Exocet, AS-30L, bombs, rockets, two cannons')])])
JAPAN = ('Japan 1945', 'The last summer of the war, from Okinawa to Osaka. The Mustang, the Corsair, the Helldiver and the Avenger fly for America too. These ten are new.', [('For the United States', '', [
        ('jet-b29', 'B-29 Superfortress', 'Pressurised, fast and high, with gun turrets that a computer aims. It begins in the air on the way in from Tinian.', '500 lb bombs, 1,000 lb bombs or fire clusters'),
        ('jet-silver', 'B-29 Silverplate', 'The version of the 509th Group: no turrets, one very large bomb bay. The Enola Gay was one of them.', 'One 10,000 lb pumpkin bomb'),
        ('jet-p47n', 'P-47N Thunderbolt', 'The long-range Thunderbolt, from Ie Shima to Kyushu and back.', 'Eight heavy machine guns, rockets, bombs, tanks'),
        ('jet-f6f5', 'F6F-5 Hellcat', 'The backbone of the carriers, with a gyro sight that shows how far to lead.', 'Six heavy machine guns, rockets, bombs')]),
    ('For Japan', '', [('jet-zero52', 'A6M5 Zero', 'The Zero of the end. Still light, still without armour.', 'Two 20 mm cannons, two machine guns, a bomb'),
        ('jet-shiden', 'N1K2-J Shiden-Kai', 'Flaps that move by themselves in a turn, and the best pilots who were left.', 'Four 20 mm cannons, bombs'),
        ('jet-hayate', 'Ki-84 Hayate', 'Fast, strong and armoured: the best fighter that Japan built in numbers.', 'Two 20 mm cannons, two heavy machine guns, bombs'),
        ('jet-raiden', 'J2M3 Raiden', 'A barrel of an engine, made to climb at bombers.', 'Four 20 mm cannons'),
        ('jet-suisei', 'D4Y3 Suisei', 'A slim dive bomber with its bomb inside.', 'One 500 kg bomb, two machine guns'),
        ('jet-betty', 'G4M2 Betty', 'A torpedo bomber that can carry the Ohka, a rocket with a pilot in it.', 'Torpedo, bombs or the Ohka')])])
YOM = ('The Cold War, 1973 to 1984', 'Six new aircraft for three wars: October 1973 over Sinai and the Golan, Iran and Iraq from 1980, and a war over the Baltic that never was. Many aircraft from the other campaigns fly in them too, in the paint of these air forces.', [('Israel and Sweden', '', [
        ('jet-shahak', 'Mirage IIICJ Shahak', 'A pure fighter, and the best scores of the war. One hard turn, then speed. Its pilots trusted the cannon.', 'Two 30 mm cannons, two Shafrir 2'),
        ('jet-saar', "Sa'ar", 'A French Super Mystere with the engine of an American Skyhawk. The long exhaust brought many of them home.', 'Two 30 mm cannons, Shafrir 2, bombs, rockets'),
        ('jet-ayit', 'A-4N Skyhawk', 'The strong Skyhawk with a sight that computes. It went to the front three times a day.', 'Two 30 mm cannons, up to fourteen bombs, rockets'),
        ('jet-ja37', 'JA 37 Viggen', 'The fighter Viggen. Its radar looks down over the waves, and 500 metres of road are enough to land.', '30 mm cannon, Skyflash, AIM-9L')]),
    ('Egypt, Syria and Iraq', '', [('jet-su7', 'Su-7BMK', 'The biggest engine Sukhoi could find, with a wing and a seat. One fast, low pass, then home.', 'Two 30 mm cannons, bombs, rockets'),
        ('jet-hunter', 'Hunter F.59', 'Old, beautiful, and honest in every turn. Four cannons under the seat end every argument.', 'Four 30 mm cannons, rockets, bombs')])])
MALTA = ('Malta 1942', 'An island with three airfields, 60 miles from Sicily. The Hurricane and the Blenheim fly for the island too, and the Ju 88, the Ju 87 and the Bf 110 for the Axis. These six are new.', [('For the island', '', [
        ('jet-spit5', 'Spitfire Mk Vc', 'Flown in from the deck of a carrier, with a sand filter under its chin that costs it some speed.', 'Two 20 mm cannons, four machine guns'),
        ('jet-beau', 'Beaufighter Mk VI', 'Two big engines, four cannons in the nose, and no patience with ships. It reaches Tripoli and comes back.', 'Four 20 mm cannons, six machine guns, torpedo or bombs'),
        ('jet-sword', 'Swordfish Mk I', 'A biplane with open seats that does 90 knots with a torpedo under it. It has sunk more ships than aircraft half its age.', 'Torpedo or bombs, two machine guns')]),
    ('For the Axis', '', [('jet-bf109f', 'Bf 109F-4', 'Many pilots called it the best of all Messerschmitts. One cannon through the propeller, and it hits where you point it.', 'One 20 mm cannon, two machine guns, a bomb'),
        ('jet-mc202', 'MC.202 Folgore', 'An Italian airframe round a German engine. It turns with a Spitfire and climbs away from a Hurricane. It would like bigger guns.', 'Four machine guns, two small bombs'),
        ('jet-sm79', 'SM.79 Sparviero', 'Three engines, a hump on its back and two pilots side by side. The torpedo bomber the convoys feared.', 'Torpedo or twelve bombs, machine guns')])])
KURSK = ('Kursk 1943', 'The largest tank battle of the war, seen from just above the tanks. The Bf 109G, the Fw 190A and F and the Ju 88 fly for Germany too. These seven are new.', [('For the Red Air Force', '', [
        ('jet-il2', 'Il-2 Shturmovik', 'Engine and crew sit in a tub of armour steel. Slow, very hard to kill, and it goes for tanks with small bombs, rockets and cannon.', 'Two 23 mm cannons, two machine guns, bombs, rockets, rear gunner'),
        ('jet-yak9t', 'Yak-9', 'Light, simple and quick to turn. Best below 13,000 feet, and the choice of the French pilots of the Normandie squadron.', 'One 20 mm cannon, one machine gun'),
        ('jet-la5', 'La-5FN', 'A big engine on a small wooden airframe. Near the ground it is as fast as a Focke-Wulf.', 'Two 20 mm cannons, two small bombs'),
        ('jet-pe2', 'Pe-2', 'A dive bomber that began as a fighter. It is quick, and it lands fast too.', 'Bombs up to 250 kg, five machine guns, crew of three'),
        ('jet-p39', 'P-39N Airacobra', 'From America, with the engine behind the pilot and a 37 mm cannon in the nose. Do not let it spin.', '37 mm cannon, two heavy machine guns, a bomb or a tank')]),
    ('For the Luftwaffe', '', [('jet-ju87g', 'Ju 87G', 'The last Stuka carries two 37 mm guns with twelve rounds each. One hit through the engine deck stops a tank.', 'Two 37 mm guns, two machine guns, rear gunner'),
        ('jet-hs129', 'Hs 129B', 'A small armoured cabin between two captured French engines, built to hunt tanks.', '30 mm gun, two 20 mm cannons, two machine guns, bombs')])])
MIDWAY = ('Midway 1942', 'Three days in June. The carriers find each other or they do not, and everything else follows from that. The F4F Wildcat and the TBF Avenger fly for America too, and the B5N2 for Japan. These seven are new.', [('For the United States', '', [
        ('jet-sbd3', 'SBD-3 Dauntless', 'Slow, tough and dead straight in a dive. Come over at 14,000 feet, open the brakes and point it at the deck.', '1,000 lb bomb, small bombs, two guns, rear gunner'),
        ('jet-tbd', 'TBD-1 Devastator', 'The oldest aircraft on the deck. It has to fly low, straight and slow to let its torpedo go.', 'Torpedo, bombs, one gun, rear gunner'),
        ('jet-f2a', 'F2A-3 Buffalo', 'What the Marines on Midway had to fight with. One dive from above, then away.', 'Four heavy machine guns, small bombs'),
        ('jet-b17e', 'B-17E Flying Fortress', 'Ten men and eleven guns. It searches all day, and bombs ships from high up.', 'Eight 500 lb or four 1,000 lb bombs, gunners')]),
    ('For Japan', '', [('jet-zero21', 'A6M2 Zero', 'The light Zero of 1941. Nothing at Midway can turn with it, and one short burst sets it on fire.', 'Two 20 mm cannons, two machine guns, small bombs'),
        ('jet-d3a1', 'Aichi D3A1', 'The dive bomber that Japan began the war with. Fixed wheels, very exact, and nimble once the bomb is gone.', '550 lb bomb, two small bombs, two guns, rear gunner')])])
SOUTH = ('Falklands 1982', 'Harriers against Skyhawks and Daggers, 8,000 miles from Britain and 400 from Argentina. The Sea Harrier FRS.1 and the A-4C fly here too.', [('For Britain', '', [
        ('jet-shar', 'Sea Harrier FRS.1', 'Two Sidewinders, two cannons and twenty minutes over the Sound. H turns the nozzles down. It takes off over a ski ramp and lands like a helicopter.', 'AIM-9L, bombs, rockets, two cannons'),
        ('jet-gr3', 'Harrier GR.3', 'The bomb truck. No radar, a moving map, and nothing but height to save you from the rifles below.', 'Bombs, cluster bombs, laser bombs, rockets, two cannons')]),
    ('For Argentina', '', [('jet-a4b', 'A-4B Skyhawk', 'Bought used and flown harder than anyone planned. A tanker on the way, a hill to hide behind, one pass.', 'Bombs, two cannons'),
        ('jet-a4c', 'A-4C Skyhawk', 'The next Skyhawk, with a bit more engine and a small radar for the ground.', 'Bombs, two cannons'),
        ('jet-dagger', 'IAI Dagger', 'A Mirage from Israel without a radar. Fast and straight, with five minutes of fuel over the islands.', 'Bombs, Shafrir, two cannons'),
        ('jet-mirage3', 'Mirage IIIEA', 'The fighter that should clear the way. Strong up high, thirsty down low.', 'R.530, Magic, two cannons'),
        ('jet-etendard', 'Super Etendard', 'One Exocet, one chance. Climb, look, fire, turn for home.', 'Exocet, Magic, bombs, two cannons'),
        ('jet-pucara', 'IA-58 Pucara', 'Two propellers and a grass field on the islands. It hunts helicopters and trucks between the hills.', 'Two cannons, four machine guns, bombs, rockets')])])
# campaign, a line about it, and who flies what in it: picture, name, what it is, weapons
HANGAR = [('Battle of Britain 1940', 'The first Spitfire against the first 109s. Guns, small bombs, and an engine that may cut out when you push the nose down.', [('For the RAF', '', [
        ('jet-spit1', 'Spitfire Mk I', 'Turns inside a 109 and answers at a touch. Its engine cuts out below zero G, so roll over before you dive.', 'Eight machine guns'),
        ('jet-hurr', 'Hurricane Mk I', 'Slower, sturdier and very steady to shoot from. It turns best of all. The engine cuts out as well.', 'Eight machine guns'),
        ('jet-blen', 'Blenheim Mk IV', 'A light bomber with a gunner in the turret. It goes for the invasion barges, low and in a hurry.', 'Eight small bombs or two 500 lb bombs, two guns')]),
    ('For the Luftwaffe', '', [
        ('jet-emil', 'Bf 109E', 'Climbs best, and its engine never cuts out: push the nose down and you are gone. Watch the fuel over London.', 'Two cannons, two machine guns, one 250 kg or four 50 kg bombs'),
        ('jet-bf110', 'Bf 110C', 'Two engines, long legs, and all its guns in the nose. Do not turn with a Spitfire.', 'Two cannons, four machine guns, bombs, drop tanks'),
        ('jet-stuka', 'Ju 87B Stuka', 'Dive brakes, a siren, and a pull-out that works by itself. Fighters eat it alive.', '250 kg or 500 kg bomb, four 50 kg bombs, machine guns'),
        ('jet-ju88', 'Ju 88A', 'A fast bomber with four men in one glass nose. It can dive too. It flies in 1944 as well.', 'Ten 50 kg bombs, four 250 kg or two 500 kg bombs'),
        ('jet-he111', 'He 111H', 'The bomber of the Blitz, with a nose all of glass and wide round wings. Steady, slow, and glad of an escort.', 'Eight 250 kg bombs, six guns worked by the crew'),
        ('jet-do17', 'Do 17Z', 'The thin bomber they called the flying pencil. Quicker than the Heinkel in a shallow dive, with half the load.', 'Twenty 50 kg or four 250 kg bombs, six guns worked by the crew')])]),
    ('Normandy 1944', 'The same Channel four years later. Everything is faster and heavier, and most of it carries bombs.', [('For the RAF', '', [
        ('jet-spit9', 'Spitfire Mk IX', 'The Spitfire grown up: cannons, a supercharger with two speeds, and an engine that runs at any G.', 'Two cannons, four machine guns, 500 lb bomb, drop tank'),
        ('jet-typh', 'Typhoon Mk IB', 'The fastest thing near the ground, with rockets that tanks fear. Poor up high.', 'Four cannons, eight rockets, two bombs up to 1,000 lb'),
        ('jet-moss', 'Mosquito Mk VI', 'Two Merlins and a body of wood. It goes far, low and alone, and runs from fighters.', 'Four cannons, four machine guns, four 500 lb bombs, rockets')]),
    ('For the US Army Air Forces', '', [
        ('jet-p51', 'P-51D Mustang', 'Goes to the target and back with the bombers, and is fast at every height.', 'Six machine guns, bombs, drop tanks'),
        ('jet-p47', 'P-47D Thunderbolt', 'Eight guns and seven tons. Nothing gets away from it downhill, and it comes home with holes.', 'Eight machine guns, three bombs, rockets, drop tanks'),
        ('jet-p38j', 'P-38J Lightning', 'The late Lightning, with stronger engines. From high up, a steep dive sets the stick in stone.', 'One cannon, four machine guns, two bombs up to 1,000 lb, drop tanks')]),
    ('For the Luftwaffe', '', [
        ('jet-gustav', 'Bf 109G', 'Stronger and heavier than the Emil. It climbs with anyone, but the stick sets hard at speed.', 'One cannon, two heavy machine guns, bomb, drop tank'),
        ('jet-fw190a', 'Fw 190A', 'Rolls faster than anything. Bank one way, then the other, and dive.', 'Four cannons, two heavy machine guns, bomb, drop tank'),
        ('jet-fw190f', 'Fw 190F', 'The one for the front: more armour, and bombs under belly and wings.', 'Two cannons, two heavy machine guns, bombs up to 500 kg')])]),
    GERMANY, ('Solomons 1943', 'Propellers, guns, bombs and torpedoes. No radar and no missiles.', [('From the island strips', '', [
        ('jet-f4u', 'F4U-1A Corsair', 'The fastest thing in the Solomons, with a long nose that hides the runway. Dive, shoot, climb away.', 'Six machine guns, bombs, drop tank'),
        ('jet-p38', 'P-38G Lightning', 'Two engines, and all its guns in the nose, so they hit at any distance. Climbs away from everything.', 'One cannon, four machine guns, bombs, drop tanks')]),
    ('From the carriers', '', [
        ('jet-f6f', 'F6F-3 Hellcat', 'Nearly as fast as the Corsair and much kinder on a deck. The best one to start with.', 'Six machine guns, bombs, drop tank'),
        ('jet-f4f', 'F4F-4 Wildcat', 'The fighter of the hard first year. Slower than a Zero, but it holds together.', 'Six machine guns, two small bombs, drop tanks'),
        ('jet-sbd', 'SBD-5 Dauntless', 'Slow and steady, with holes in its brakes, and a bomb that goes where you point. A gunner sits behind you.', 'One 1,000 lb bomb, small bombs, two machine guns'),
        ('jet-sb2c', 'SB2C-1C Helldiver', 'The bigger, faster dive bomber that took over from the Dauntless. Heavy in the hands.', 'Bomb bay for 1,000 lb, two cannons'),
        ('jet-tbf', 'TBF-1C Avenger', 'The torpedo bomber. Go in low and slow, aim ahead of the bow, and turn away behind the ship.', 'Mk 13 torpedo or four 500 lb bombs, two machine guns'),
        ('jet-b25', 'B-25D Mitchell', 'The medium bomber of the Army groups, with a nose full of guns. Open the bay before the run, not over the target.', 'Eight machine guns ahead, up to 3,000 lb of bombs inside')]),
    ('For Japan', '', [
        ('jet-zero', 'A6M Zero', 'Turns inside everything and flies for hours. No armour, and tanks that burn.', 'Two cannons, two machine guns, small bombs, drop tank'),
        ('jet-val', 'D3A Val', 'Fixed wheels, a very steady dive, and light enough to fight once the bomb is gone.', 'One 250 kg bomb, small bombs, two machine guns'),
        ('jet-kate', 'B5N Kate', 'Carries the best torpedo of the war, and no gun for the pilot. Go in low and leave low.', 'Type 91 torpedo or two 250 kg bombs')])]),
    GULF, MIDWAY, MALTA, KURSK, SOUTH, JAPAN, YOM, ('Taiwan Strait 1998', 'Choose a side, and then one of these twelve.', [('From the American carriers', '', [
        ('jet-f18', 'F/A-18C Hornet', 'Does everything, and forgives a lot. The best aircraft to start with.', 'Sidewinder, AIM-120, Maverick, HARM, Harpoon, laser bombs, bombs, rockets, cannon'),
        ('jet-f14', 'F-14B Tomcat', 'Swings its wings and shoots further than anyone. A radar officer sits behind you and talks to you.', 'Up to six Phoenix, Sidewinder, Sparrow, laser bombs, bombs, cannon'),
        ('jet-a6', 'A-6E Intruder', 'A night bomber with no gun and no afterburner. Your bombardier finds the target.', 'Up to 24 bombs, laser bombs, HARM, Harpoon')]),
    ("From Taiwan's airfields", '', [
        ('jet-f104', 'F-104G Starfighter', 'Tiny wings, and hardly anything outruns it. Dive in, shoot, and leave.', 'Sidewinder, bombs, rockets, cannon'),
        ('jet-f16', 'F-16C', 'Small, light and quick to turn. Fights in the air and hits the ground well.', 'Sidewinder, AIM-120, Maverick, HARM, laser bombs, bombs, rockets, cannon'),
        ('jet-f15', 'F-15C Eagle', 'Strong engines and a strong radar, made only to win in the air.', 'Up to eight missiles, Sidewinder and AIM-120, cannon'),
        ('jet-mirage98', 'Mirage 2000-5', 'Brand new at Hsinchu. The French delta climbs like nothing else on the island and turns superbly once.', 'MICA, Magic 2, bombs, two cannons'),
        ('jet-f5e', 'F-5E Tiger II', 'Built on the island in hundreds. Small, quick to turn and hard to see, with a short radar.', 'Sidewinder, Maverick, bombs, rockets, two cannons')]),
    ('From the coast of Fujian', '', [
        ('jet-j11', 'J-11', 'The heavy Chinese fighter, a Su-27 built under licence. Fuel for the whole strait inside.', 'R-73, R-27, bombs, cluster bombs, rockets, cannon'),
        ('jet-mig21', 'MiG-21', 'Small, simple and fast, with a short radar. Get close unseen.', 'Up to four PL-5, bombs, rockets, cannon'),
        ('jet-mig29', 'MiG-29', 'The one to have in a close turning fight. Watch the fuel.', 'R-73, R-27, bombs, rockets, cannon')]),
    ('From the Liaoning', '', [('jet-su33', 'Su-33', "Leaves China's carrier over a ramp, without a catapult, and comes back to a wire.", 'R-73, R-27, bombs, cluster bombs, rockets, cannon')]),
    ]), ('Vietnam 1966', 'Rolling Thunder. Period paint, period weapons, and cockpits full of dials.', [('From the carriers', '', [
        ('jet-a1', 'A-1H Skyraider', 'A propeller, a tail wheel and hours of fuel. You begin the campaign in it, and hand it in for the Skyhawk on the fifth day.', 'Bombs, rockets, four cannons'),
        ('jet-a4', 'A-4E Skyhawk', 'Tiny and nimble, with no afterburner. It flies in 1972 as well.', 'Shrike, Sidewinder, bombs, rockets, cannon'),
        ('jet-a6a', 'A-6A Intruder', 'Finds its target in cloud and at night. The bombardier sits beside you. It flies in 1972 as well.', 'Up to 24 bombs, Shrike, cluster bombs, Sidewinder')]),
    ('From the airfields', '', [
        ('jet-f100', 'F-100D Super Sabre', 'The first fighter that was supersonic in level flight, and by now a hard-working bomber.', 'Sidewinder, bombs, rockets, four cannons'),
        ('jet-f105', 'F-105D Thunderchief', 'Big, heavy and very fast down low. It carried most of the bombs that went north.', 'Bombs, Sidewinder, rockets, cannon'),
        ('jet-f4c', 'F-4C Phantom', 'Two engines, two seats, eight missiles and no gun.', 'Sparrow, Sidewinder, bombs, rockets'),
        ('jet-f104c', 'F-104C Starfighter', 'Escort from Da Nang. It climbs like nothing else and turns like nothing you want.', 'Sidewinder, bombs, rockets, cannon')]),
    ('For the North', '', [
        ('jet-mig17', 'MiG-17F', 'Slow, with three big cannons, and it turns inside everyone. It flies in 1972 as well.', 'Three cannons, bombs, rockets'),
        ('jet-mig21pf', 'MiG-21PF', 'Up fast, one pass with two missiles, and home. It has no gun.', 'Two K-13 heat missiles, bombs, rockets')])]),
    ('Vietnam 1972', 'Linebacker. The Skyhawk, the Intruder and the MiG-17 of 1966 are still here, and these four join them.', [('For the South', '', [
        ('jet-a7', 'A-7E Corsair II', 'One seat, hours of fuel, and an early, plain head-up display that works out where the bombs will fall.', 'Shrike, Walleye, Sidewinder, laser bombs, bombs, rockets, cannon'),
        ('jet-f4', 'F-4E Phantom', 'The Phantom with a gun in its nose, and laser bombs under its wings.', 'Sparrow, Sidewinder, laser bombs, bombs, cannon')]),
    ('For the North', '', [
        ('jet-mig19s', 'MiG-19S', 'The Chinese-built J-6. Climbs well and hits hard with three cannons.', 'Three cannons, bombs, rockets'),
        ('jet-mig21mf', 'MiG-21MF', 'More missiles than the older one, and a gun at last.', 'Up to four K-13 heat missiles, cannon, bombs, rockets')])]),
    ('Arctic 1975', 'The Cold War turns hot in the north of Norway. The Phantom, the Corsair, the Intruder, the Starfighter and the MiG-23 fly here too, in the paint of their squadrons.', [('For the West', '', [('jet-f14a', 'F-14A Tomcat', 'The first Tomcat: Phoenix missiles that reach 60 miles and wings that sweep by themselves. Its engines are weaker than those of the later one, so keep your speed up.', 'Phoenix, Sparrow, Sidewinder, cannon'),
        ('jet-f4j', 'F-4J Phantom', 'The Navy Phantom, with a hook and a probe. Sparrows and Sidewinders, no cannon, a radar officer behind you. Fast, smoky and heavy.', 'Sparrow, Sidewinder, bombs, rockets'),
        ('jet-f111', 'F-111E', 'The Aardvark: a night bomber that flies low through any weather. Its wings swing, 24 bombs hang under them, and the officer beside you runs the attack radar. No cannon.', 'Up to 24 bombs, cluster bombs, Sidewinder'),
        ('jet-f5a', 'F-5A Freedom Fighter', 'The Freedom Fighter: tiny, light and honest, with two cannons and two Sidewinders. No radar at all. Canada flew the same aircraft as the CF-5.', 'Sidewinder, bombs, rockets, two cannons'),
        ('jet-cf101', 'CF-101B Voodoo', 'The Voodoo: very fast in a straight line, with four Falcons on a door that turns over and a navigator who works the radar. Pull too hard and the nose pitches up.', 'Falcon missiles behind a turning door')]),
    ('From Sweden and Finland', '', [('jet-draken', 'J 35F Draken', 'The Draken: a double delta that climbs like a rocket and lands on roads. Radar and heat Falcons and one big cannon. Denmark and Finland flew it too. For free flight: Sweden is neutral.', 'Falcon missiles, rockets, cannon'),
        ('jet-viggen', 'AJ 37 Viggen', 'The Viggen: small wings in front, a computer sight, ship killers, and an engine that blows backwards after touchdown to stop on 500 metres of road. For free flight: Sweden is neutral.', 'Missiles against ships and tanks, rockets, bombs, Sidewinder'),
        ('jet-mig21f', 'MiG-21F-13', 'The first MiG-21: light, simple and quick, with one big cannon, two heat missiles and no radar. Finland bought it from Moscow. For free flight: Finland is neutral.', 'Two K-13 heat missiles, bombs, rockets, cannon')]),
    ('For the Soviet Union', '', [('jet-mig25', 'MiG-25P', 'The Foxbat: nearly three times the speed of sound, a radar no jammer can blind and four huge missiles. It cannot turn. Go up, go fast, fire, go home.', 'Four R-40 missiles'),
        ('jet-su15', 'Su-15TM', 'The Flagon: fast, with two engines and hot at landing. Two big radar missiles, two small heat missiles and two gun pods.', 'R-98, R-60, gun pods'),
        ('jet-su24', 'Su-24', 'The Fencer: the Soviet answer to the F-111. Swinging wings, bombs, guided missiles and a cannon with six barrels, and a navigator beside you.', 'Up to 20 bombs, guided missiles, R-60, cannon'),
        ('jet-su17', 'Su-17M', 'The Fitter: a tough bomber for the front, with two 30 mm cannons, rockets and guided missiles. Only the outer wings swing. It has no radar.', 'Guided missiles, bombs, rockets, two cannons'),
        ('jet-mig21bis', 'MiG-21bis', 'The last and best MiG-21: a stronger engine, a better radar, and radar missiles as well as heat missiles. Still short on fuel.', 'K-13, R-3R, bombs, rockets, cannon')])]),
    ('Korea 1951', 'Guns only. The first jets meet over the Yalu, and the last fighters with propellers work in the valleys.', [('For the United Nations', '', [
        ('jet-f86', 'F-86E Sabre', 'The one that meets the MiGs. A tail that stays in your hand near the speed of sound, and a small radar that measures the distance for the sight.', 'Six machine guns, drop tanks, two bombs'),
        ('jet-f80', 'F-80C Shooting Star', 'Straight wings and an honest nature. Too slow for MiGs, good for everything on the ground.', 'Six machine guns, bombs, rockets, tip tanks'),
        ('jet-f84', 'F-84E Thunderjet', 'Needs all of the runway, then carries a load far and keeps it steady.', 'Six machine guns, bombs, rockets, tip tanks'),
        ('jet-f51', 'F-51D Mustang', 'The Mustang of 1944 with bombs and rockets, on rough strips near the front. A hole in the cooler ends the day.', 'Six machine guns, bombs, rockets'),
        ('jet-f82', 'F-82G Twin Mustang', 'Two Mustangs on one wing, for the night. It flies for hours.', 'Six machine guns, bombs, rockets, drop tanks'),
        ('jet-seafury', 'Sea Fury FB.11', 'The last word in propeller fighters. In 1952 one shot down a MiG.', 'Four cannons, bombs, rockets, drop tanks'),
        ('jet-meteor', 'Meteor F.8', "Two engines and four cannons in the nose. The Australians flew it against MiGs, then against trucks, which went better.", 'Four cannons, rockets, belly tank')]),
    ('From the carriers', '', [
        ('jet-f9f', 'F9F-2 Panther', 'Slow for a jet, strong, and easy on the deck. It guards the others and hits bridges.', 'Four cannons, bombs, rockets'),
        ('jet-f2h', 'F2H-2 Banshee', 'Two small engines, and at home very high up.', 'Four cannons, bombs, rockets'),
        ('jet-f4u4', 'F4U-4 Corsair', 'The Corsair with a stronger engine and four blades, over the front every day.', 'Six machine guns, bombs, rockets, drop tank'),
        ('jet-ad4', 'AD-4 Skyraider', 'Carries more than a Fortress did, and dives like a rock with its brakes out.', 'Two cannons, up to fifteen bombs or rockets, torpedo')]),
    ('For the North', '', [
        ('jet-mig15', 'MiG-15bis', 'Climbs away from everything. Three heavy cannons that end a fight in one hit, if they hit. It shakes and pulls near the speed of sound.', 'One 37 mm and two 23 mm cannons, drop tanks'),
        ('jet-yak9', 'Yak-9P', 'Small, light and quick to turn. The fighter the North began the war with.', 'One cannon through the propeller, two more over the engine'),
        ('jet-la11', 'La-11', 'A big round engine, long legs and three cannons. It goes for the bombers at night.', 'Three 23 mm cannons'),
        ('jet-il10', 'Il-10', 'The last Sturmovik: armour round the crew, a gunner behind, and bombs for the airfields round Seoul.', 'Cannons, bombs, rockets')])]),
    ('Korea 2030', 'Some of the newest fighters in the world on one side of the line, some of the oldest on the other. The F-35s, the F-16 and the Super Hornets fly here as well, and for the North the MiG-29, MiG-23 and MiG-21.', [('For South Korea', '', [
        ('jet-kf21', 'KF-21 Boramae', "South Korea's own fighter. It looks like a small Raptor and carries its long missiles half sunk in the belly.", 'Meteor, IRIS-T, guided bombs, cannon'),
        ('jet-fa50', 'FA-50 Golden Eagle', 'Small, cheap and nimble, with one engine and a full set of screens. Close to the front it is always there first.', 'AIM-9, Maverick, guided bombs, rockets, cannon')]),
    ('For the North', '', [
        ('jet-su25', 'Su-25', 'Slow, armoured, and hard to bring down. It comes low between the hills and carries whatever is left.', 'Bombs, rockets, guided missiles, heat missiles, cannon')])]),
    ('Taiwan Strait 2030', 'Stealth, screens from side to side, and missiles that reach fifty miles.', [('For the United States', '', [('jet-f22', 'F-22A Raptor', 'The Raptor: almost unseen by radar, faster than sound without the afterburner, and more agile than anything it meets. Everything hangs inside. The doors open for a moment when you fire.', 'AIM-120D, AIM-9X, GBU-32, cannon'),
        ('jet-f35a', 'F-35A Lightning II', 'The Lightning II. Radar sees it late, and its own sensors see everything. There is no glass before you: the sight is in the helmet. Keep the weapons inside to stay hidden.', 'AIM-120D, GBU-32, JSM, cannon'),
        ('jet-f35b', 'F-35B Lightning II', 'The Lightning II of the Marines. H turns the nozzle down and opens the fan behind your seat: under 250 knots it can hang in the air and land on a parking spot. Less fuel than the others.', 'AIM-120D, guided bombs, gun pod'),
        ('jet-f35c', 'F-35C Lightning II', 'The Lightning II for carriers: bigger wings, a stronger hook and the most fuel of the three. The first stealth jet to go to sea.', 'AIM-120D, GBU-32, JSM, gun pod'),
        ('jet-f18e', 'F/A-18E Super Hornet', 'The Super Hornet: a third bigger than the old one, with eleven places for weapons, a strong radar and missiles for every target. Slow when loaded, and very gentle to land.', 'AIM-9X, AIM-120D, AIM-174B, JDAM, Maverick, HARM, Harpoon, cannon'),
        ('jet-f18f', 'F/A-18F Super Hornet', 'The Super Hornet with two seats. The officer behind you works the radar and calls out what they see.', 'As the F/A-18E, with an officer behind you'),
        ('jet-av8b', 'AV-8B+ Harrier II', 'The Harrier II Plus: H turns the four nozzles down, and it stands still in the air. No afterburner and not fast, but it lives beside the troops and carries Mavericks, guided bombs and rockets.', 'AIM-9X, AIM-120, Maverick, JDAM, rockets, cannon')]),
    ('From Taiwan\'s airfields', '', [('jet-f16v', 'F-16V Viper', 'The Viper: the Falcon you know with a new radar that tracks twenty targets, a big screen between your knees, and the latest missiles.', 'AIM-9X, AIM-120, JDAM, Maverick, HARM, Harpoon, cannon'),
        ('jet-fck1', 'F-CK-1 Ching-kuo', 'The Ching-kuo, built on the island. Small, quick to turn and easy to fly. Sky Sword missiles against aircraft and Wan Chien glide weapons against airfields.', 'TC-1, TC-2, Wan Chien, Hsiung Feng, cannon'),
        ('jet-mirage', 'Mirage 2000-5', 'The French delta. Superb at height, with MICA missiles that are quick off the rail. A tight turn costs a lot of speed, so do not turn for long.', 'MICA, Magic 2, bombs, two cannons')]),
    ('For the PLA', '', [('jet-j20', 'J-20', 'The Mighty Dragon: big, fast and hard to see, with six missiles inside and much fuel. It has no cannon. Hunt the tankers and radar aircraft.', 'PL-15, PL-10'),
        ('jet-j35', 'J-35', 'The new stealth fighter of the Chinese carriers. Six missiles inside, or two big bombs. It has no cannon.', 'PL-15, PL-10, guided bombs, ship killers'),
        ('jet-j16', 'J-16', 'The Chinese two-seat Flanker. It carries more than anything else here: ten missiles to the air, ship killers, or the PL-17 that reaches the tankers.', 'PL-15, PL-10, PL-17, guided bombs, ship killers, cannon'),
        ('jet-j10', 'J-10C', 'The Vigorous Dragon: a light delta with small wings in front, quick into every turn, with a modern radar and the same long missiles as the big ones.', 'PL-15, PL-10, guided bombs, cannon'),
        ('jet-j15t', 'J-15T', 'The carrier Flanker with new engines, a new radar and a bar for the catapult. Heavy to land, strong in a fight.', 'PL-15, PL-10, guided bombs, ship killers, cannon')])]),
    ('Arctic 2030', 'NATO and Russia over the same fjords. The F-22, the F-35s and the Super Hornets fly here as well.', [('For NATO', '', [('jet-f15e', 'F-15E Strike Eagle', 'The Strike Eagle: an Eagle for the night and the deep, with a weapons officer behind you and room for twelve bombs. Heavy, and very fast when light.', 'AIM-120D, AIM-9X, JDAM, JASSM, HARM, bombs, cannon'),
        ('jet-f18a', 'F/A-18A Hornet', 'The first Hornet, plainer than the F/A-18C: round dials for the engines, a film map in the middle, and Sparrows that need your radar until they hit. Canada flies it as the CF-18.', 'AIM-9L, Sparrow, Maverick, bombs, rockets, cannon'),
        ('jet-gripen', 'JAS 39E Gripen', 'The small one with the long arm. A canard delta that lands on roads, turns in minutes on the ground, and carries seven Meteors.', 'Meteor, IRIS-T, guided bombs, RBS 15, cannon'),
        ('jet-typhoon2', 'Eurofighter Typhoon', 'The Typhoon: a canard delta with more push than weight. It climbs and turns like nothing else in Europe. Meteors, Paveways and Brimstones.', 'Meteor, ASRAAM, Paveway IV, Brimstone, cannon'),
        ('jet-rafale', 'Rafale C', 'The Rafale does everything in one flight: MICA and Meteor against aircraft, Hammers on the ground, Exocet at sea.', 'Meteor, MICA, Hammer, Exocet, cannon')]),
    ('For Russia', '', [('jet-su35', 'Su-35S', 'The last single-seat Flanker. Its nozzles turn, so it can point where it does not fly. The strongest radar here, and the R-37M for targets far away.', 'R-77-1, R-74M, R-37M, guided bombs, cannon'),
        ('jet-su57', 'Su-57', 'The Felon: Russian stealth, though less than the American kind. It holds its missiles inside and is as agile as the Su-35.', 'R-77-1, R-74M, R-37M, guided bombs, cannon'),
        ('jet-su34', 'Su-34', 'The Fullback: a Flanker with the seats side by side behind armour. Guided bombs, missiles against ships and radars, and enough fuel for the whole map.', 'Guided bombs, bombs, missiles against ships and radars, R-77-1, cannon'),
        ('jet-su30', 'Su-30SM', 'The two-seat Flanker with canards and turning nozzles. The navy uses it for everything, from ships to fighters.', 'R-77-1, R-74M, guided bombs, ship killers, cannon'),
        ('jet-mig31bm', 'MiG-31BM', 'The Foxhound made new: a stronger radar and R-37M missiles for targets a hundred miles away. Very fast, very heavy, no fighter for turning.', 'R-37M, R-77-1, R-74M, cannon')])]),
    ('Free flight only', 'These wait for campaigns of their own. Until then you can take them up in Free flight, over any map.', [('', '', [
        ('jet-jf17', 'JF-17', 'A light fighter with modern screens and guided weapons.', 'PL-5, SD-10, laser bombs, anti-radar and anti-ship missiles, cannon'),
        ('jet-mig19', 'MiG-19P', 'The radar version. Climbs well and hits hard with two cannons.', 'Heat missiles, bombs, rockets, cannon'),
        ('jet-mig23', 'MiG-23', 'Swings its wings back and runs. Hit once and leave.', 'R-60, R-24, bombs, rockets, cannon'),
        ('jet-mig31', 'MiG-31', 'Huge, very fast, and made to shoot from far away. A weapons officer sits behind you.', 'Four R-33, R-40, R-60, cannon')]),
    ('Newer ones, and more Skyhawks', '', [('jet-tornado', 'Tornado GR4', 'The Tornado: made to go in low, fast and at night. Swinging wings, two seats, Paveways, Brimstones, and ALARM against radars. No match for a fighter in a turn.', 'Paveway, Brimstone, ALARM, AIM-9L, cannon'),
        ('jet-f16d', 'F-16D', 'The Falcon with two seats. A little heavier, and an officer behind who works the weapons.', 'AIM-9M, AIM-120, guided bombs, Maverick, HARM, cannon'),
        ('jet-a4f', 'A-4F Skyhawk', 'The Skyhawk with a stronger engine and a hump of new electronics. Light, small and nimble. Gravity and a good eye are the computer.', 'AIM-9G, bombs, rockets, two cannons'),
        ('jet-a4m', 'A-4M Skyhawk', 'The last new Skyhawk, for the Marines: the strongest engine, a real head-up display, Mavericks, and twice the shells.', 'AIM-9L, Maverick, bombs, rockets, two cannons'),
        ('jet-a4k', 'A-4K Kahu', "New Zealand's Kahu: a Skyhawk with the radar of an F-16, two screens and a head-up display. The best A-4 there ever was.", 'AIM-9L, Maverick, guided bombs, rockets, two cannons')])])]
HANGAR.sort(key=lambda g: g[0][-4:] if g[0][-4:].isdigit() else '9999')     # by date, what waits for a campaign last
# the cockpit that goes with each outside picture, where it is not the same name with pit- in front
PITS = {'jet-f18': '44', 'jet-f104': '40', 'jet-j11': '78', 'jet-mig21': '79', 'jet-mirage98': 'pit-mirage'}
def index():
    shots = [('missile-view', 'The missile view: an AIM-120 closes in on a J-11'), ('missile-hit', 'The missile view, a moment later'), ('kor51-alley', 'Sabres in MiG Alley, 1951'), ('kor51-mig', 'A MiG-15 over the Yalu'), ('pit-f86', 'The cockpit of the Sabre'), ('kor30-seoul', 'Over Seoul in 2030'), ('strait-fly', 'F-16Vs of Taiwan in 2030'), ('north-fly', 'F-35As over the Lyngen Alps'), ('pit-viggen', 'The cockpit of the Viggen'), ('jet-cf101', 'A Canadian Voodoo in the Arctic of 1975'), ('pilot-page', 'Your own pilot'), ('city-taipei', 'Over Taipei in 1998'), ('knee', 'The kneeboard: your route, the course and the time to go'), ('crater', 'A bombed runway, until the gangs have filled it'), ('city-hanoi', 'The opera house in Hanoi, 1972'), ('city-paris', 'Notre-Dame and the roofs of Paris'), ('city-london', 'Westminster in 1944'), ('city-mont', 'Mont Saint-Michel'), ('ger-stream', 'In a Fortress on the way to Berlin, 1945'), ('ger-jet', 'An Me 262 over Germany'), ('ger-rocket', 'The rocket fighter on its way up'), ('gulf-night', 'In the Nighthawk over Baghdad, 1991'), ('gulf-wells', 'The burning oil wells of Kuwait'), ('gulf-a10', 'An A-10 finds trucks on the road from Safwan'), ('gulf-scud', 'A Scud leaves its launcher'), ('ger-escort', 'A Mustang above the clouds, beside the bombers'), ('ger-cologne', 'Cologne in 1945'), ('ger-gate', 'The Brandenburg Gate'), ('helmet', 'Looking right through the helmet: a friend and enemies as small dots'), ('nev-strip', 'Las Vegas from the south'), ('nev-canyon', 'The Colorado in the Grand Canyon'), ('nev-dam', 'Hoover Dam and the highway bridge'), ('logbook', 'Your logbook, with rank, medals and feats'), ('school', 'The flight school'), ('editor', 'Building a mission of your own'), ('chan-raid', 'Lancasters with their bomb doors open'), ('chan-stuka', 'Stukas on their way to a convoy'), ('chan-balloon', 'Barrage balloons over London'), ('chan-radar', 'A radar station near Dover'), ('chan-fort', 'Fortresses on their way to France'), ('chan-bocage', 'A Spitfire IX over the hedgerows of Normandy'), ('chan-bridge', 'A bridge over the Seine'), ('pac-low', 'A Corsair along the shore near Rabaul'), ('pac-dive', 'A steep dive on a transport'), ('pac-torpedo', 'A torpedo run under fire'), ('pac-chart', 'Where am I? The chart of 1943, with your own guess in pencil'), ('pac-rescue', 'The flying boat comes for a pilot in the water'), ('nam-bridge', 'Over the bridge at Thanh Hoa'), ('nam-rescue', 'Covering a rescue in the A Shau valley'), ('nam-escort', 'B-52s on their way north'), ('25', 'Parked on the carrier, waiting for a catapult'), ('deck', 'The deck crew at work'), ('09', 'On approach to the carrier'), ('10', 'Behind the tanker with the probe out'), ('20', 'Night vision goggles over the front'), ('liaoning', "The Liaoning, China's carrier"), ('field', 'An airfield with its crews and neighbours'), ('awacs', 'A radar aircraft behind the front'),
        ('missile', 'A missile is coming: which side, how long, what to do'), ('86', 'Marked targets at the front'), ('90', 'The same war from the other side'), ('37', 'The ready room map, where you choose a task'), ('wing-arms', 'Choosing what each wingman carries'), ('56', 'Ejecting'), ('mates', 'Friends on a server, marked in green'), ('59', 'Under the parachute')]
    write('index.html', 'PixCS, Pixel Combat Simulator', 'A free pixel-art combat flight simulator for Windows, Linux and Android tablets. A hundred and eighty-one aircraft and twenty-two campaigns, from the Battle of Britain to Korea in 2030, on either side, alone or with others.', f'''
<section class="hero" style="padding:0"><video muted loop playsinline poster="img/flyby.webp" aria-label="Scenes from the wars in the game: launches from a carrier and landings on the wire, dogfights, dive bombing, missiles, guns, rockets, flares and chaff, bombers in formation and cockpits"><source src="flyby.mp4" type="video/mp4"></video>
<div><h1>{px('PixCS')}</h1><p>A combat flight simulator in pixels. Start the engines on an airfield in Kent, an island strip in the Solomons or a carrier in the Gulf of Tonkin, and fly in a war that carries on without you.</p>
<a class="go" href="download.html">Download PixCS {V}</a><a class="go quiet" href="setup.html">How to install it</a><button class="still" hidden></button></div></section>
<section class="craft">{big('44', 'F/A-18C cockpit at dusk', eager=True)}<div class="plate"><div><h2>{px('Your own cockpit')}</h2>
<p>Every aircraft has its own cockpit, drawn from the real one, and its own way of flying. The switches work with the mouse or a key. Look round with the mouse, over your shoulder too.</p></div><div><p>Fly with the keyboard, a game pad, a joystick or a full HOTAS with pedals, and set every axis and button as you like.</p><p>Two-seaters come with a crew member who watches the radar, warns you and answers your questions.</p><p><a href="manual.html">Read the flight manual</a></p></div></div></section>
<section class="paint" id="aircraft"><a class="door" href="hangar.html"><img src="{pic('field')[0]}" width="{pic('field')[1][0]}" height="{pic('field')[1][1]}" alt="" loading="lazy"><span><strong>{px('Aircraft Hangar')}</strong><span>A hundred and eighty-one aircraft, each with its own cockpit and its own way of flying. See which ones fly in which campaign.</span><b>Open the hangar</b></span></a></section>
<section class="sea"><div class="two"><div><h2>{px('The war runs in real time')}</h2><p>The Channel in 1940 and 1944, Germany and Japan in 1945, Midway and Malta in 1942, the Solomons and Kursk in 1943, Vietnam in 1966 and 1972, the Arctic in 1975, the Yom Kippur War in 1973, Iran and Iraq in 1980, the Falklands in 1982, the Baltic in 1984, Germany in 1985, the Gulf in 1991, Taiwan in 1998, or both of them again in 2030. Trucks drive to the front, ships cross the water and both air forces send patrols, strikes and bombers of their own, whether you are in the air or in the ready room. What you destroy stays destroyed. Alone, you can make time run faster.</p>
<p>Controllers watch the sky and warn you. Transports carry supplies between the airfields. On the ground and on the carriers, crews guide you out and back in.</p>
<p>Pick a task from the board in the ready room, click on the map and set your own, or take no orders at all: choose your weapons and your base, go out and hit what you find. It all counts for the war.</p><p> The sun rises and sets, and the weather changes over hours.</p><p>All eleven maps are full size, with air bases and carriers to fly from.</p><p><a href="campaigns.html">Read about the campaigns</a></p></div>{big('37', 'The ready room map with the front and the tasks')}</div></section>
<section><h2>{px('Pictures from the game')}</h2><div class="shots">{''.join(big(n, a, True) for n, a in shots)}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Your phone in the cockpit')}</h2><p>The PixCS Companion app puts the switches, the moving map, the mission and the flight manual on an Android phone or tablet beside you. It finds the game on your home network by itself.</p><p><a href="setup.html#companion">Set up the companion app</a></p></div>
<div class="phones">{''.join(big(n, a) for n, a in (('app-phone-controls', 'Aircraft switches on a phone'), ('app-phone-manual', 'The flight manual on a phone'), ('app-tablet', 'Map and controls side by side on a tablet')))}</div></div></section>
<section><div class="two"><div><h2>{px('One war, up to 24 pilots')}</h2><p>Run the PixCS server at home and your friends can join the same war on either side, leave, and find it further along next time. You control it from a web page: weather, time of day, scenario, passwords and who may stay.</p><p><a href="setup.html#server">Set up a server</a></p><p>Up to twelve pilots fly for each side. Your friends are marked in green, with their names, on the glass and on every map.</p></div>{big('75', 'Joining a server from the game')}</div></section>
<section class="paint" id="merge"><a class="door" href="merge.html"><img src="{pic('merge-fight')[0]}" width="{pic('merge-fight')[1][0]}" height="{pic('merge-fight')[1][1]}" alt="" loading="lazy"><span><strong>{px('Into the Merge')}</strong><span>Dogfights with guns only, one against one or two against two. Nine matches at once on one server or at home, against friends or AI pilots, on any map.</span><b>See the dogfight mode</b></span></a></section>
<section class="sea"><div class="two"><div><h2>{px('Learn it, log it, build it')}</h2><p>The flight school has eleven lessons, from your first turn to the carrier landing, with an instructor who watches what you do.</p><p>The logbook keeps your flights, hours and victories. Earn ranks, medals for every campaign, feats in bronze, silver and gold, and accomplishments that belong to one air force alone.</p><p>The mission editor lets you put your own mission on any of the maps. Send it to a friend as a line of text.</p></div>{big('school', 'The page of the flight school')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Your wingmen, your choice')}</h2><p>Take none, one, two or three wingmen, in every war and on a server. Give each of them their own weapons: one with missiles to cover you, one with bombs, one with a torpedo. Call them on to a target and each picks the best thing they have for it.</p></div>{big('wing-arms', 'Choosing the weapons of a wingman')}</div></section>
<section class="sea"><h2>{px('Ready to fly?')}</h2><p>PixCS is free. It needs a 64-bit computer with Windows or Linux, or an Android tablet with a mouse and a keyboard, and plays offline unless you join a server.</p><a class="go" href="download.html">Download PixCS {V}</a><a class="go quiet" href="{GIT}">See the code on GitHub</a></section>''')

def hangar():
    def plane(n, name, what, arms): return f'<article>{big(n, name)}{big(PITS.get(n, n.replace("jet-", "pit-")), name+" cockpit")}<h4>{esc(name)}</h4><p>{esc(what)}</p><p class="small">{esc(arms)}</p></article>'
    write('hangar.html', 'PixCS aircraft hangar', 'Every aircraft you can fly in PixCS, sorted by campaign, with its cockpit and its weapons.', head('Aircraft Hangar', 'Every aircraft you can fly, sorted by campaign. Click a picture to see it large.')
        + ''.join(f'<section{" class=paint" if i % 2 else ""}><h2>{px(war)}</h2><p>{esc(line)}</p>'+''.join((f'<h3>{esc(t)}</h3>' if t else '')+(f'<p>{esc(p)}</p>' if p else '')+f'<div class="hangar">{"".join(plane(*a) for a in v)}</div>' for t, p, v in groups)+'</section>' for i, (war, line, groups) in enumerate(HANGAR)))

def campaigns():
    ideas = [('1958', 'Second Strait Crisis', 'The islands of Kinmen are under fire. Small jets with guns, early Sidewinders and no radar missiles, turning over a narrow strait.', 'MiG-19P, F-104G', 'an early Sabre and older opponents'),
        ('1986', 'Gulf of Sidra', 'Libya draws a line across the sea. Short, tense carrier flights against missile sites on the coast, with MiG-23s sent out to look.', 'F/A-18C, A-7E, A-6E, F-14B, MiG-23', 'a map of the Libyan coast'),
        ('1987', 'The Fulda Gap', 'Two armies on one German front, and hundreds of aircraft over it. The busiest sky of them all.', 'F-15C, F-16C, F-4E, MiG-29, MiG-23, MiG-21', 'a map of central Germany and armies on the move'),
        ('1995', 'Bosnia', 'Deliberate Force, flown from the Adriatic. Mountains, bad weather, small targets and strict rules about what may be hit.', 'F/A-18C, F-16C, F-15C, F-14B', 'a mountain map and rules of engagement'),
        ('2010s', 'Border patrol', 'An invented modern crisis in the high mountains, with long radar missiles and jammers on both sides.', 'JF-17, F-16C, MiG-29', 'a mountain map and newer air defence')]
    write('campaigns.html', 'PixCS campaigns', 'The twenty-two campaigns in PixCS, from the Battle of Britain to the Arctic, Taiwan and Korea in 2030, and ideas for campaigns that may follow.', head('Campaigns', 'Twenty-two campaigns are in the game today. Each keeps its own war, so you can leave one and go on with another.')+f'''
<section><div class="two"><div><h2>{px('Battle of Britain 1940')}</h2><p>August 1940. The Luftwaffe tries to break Fighter Command, and barges gather in the French ports. Most of it is fought in the air: meet the raids before they reach the airfields, or bring your bombers there and back.</p>
<h3>Sea Lion</h3><p>If the RAF is worn down and enough barges are ready, the invasion comes. German troops land at Hythe, Pevensey and Brighton, and the war moves to the ground in front of London. Fly well for the RAF and it never happens. Fly well for Germany and it does.</p><h3>The RAF wins</h3><p>when the Luftwaffe is worn out, or when the autumn storms come and Fighter Command is still flying.</p></div>{big('chan-map', 'The map of the Battle of Britain in the ready room')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Radar and flak')}</h2><p>Nine radar stations watch the English coast. While they work, Sector tells you how many are coming, where to fly and how high. A station that is bombed goes silent, and leaves a gap for about a day.</p><p>Heavy guns stand round the ports, the airfields and London, under barrage balloons. They aim at whoever flies straight.</p></div>{big('chan-radar', 'A radar station on the cliffs near Dover')}</div></section>
<section><div class="two"><div><h2>{px('Midway 1942')}</h2><p>Four Japanese carriers are coming for a small island, and three American ones wait north-east of it. Between them lie 250 miles of water, and nobody knows where the other is.</p>
<h3>Search, then strike</h3><p>A strike appears on the board only when somebody has seen the enemy. Take a scout and look for wakes. A report is good for some hours, and the other side is looking too.</p>
<h3>A carrier can sink</h3><p>She takes her aircraft with her. Those in the air have to find another deck, the island, or a raft.</p></div>{big('mid-map', 'The map of Midway in the ready room')}</div></section>
<section class="sea"><div class="two"><div><h2>{px('Solomons 1943')}</h2><p>December 1943. The Marines hold a beach on Bougainville, and Rabaul lies two hundred miles beyond. Hunt barges, sink convoys, bomb airfields, escort Mitchells and guard the carriers, over a map that runs from Rabaul to Guadalcanal.</p>
<h3>Choose who you are</h3><p>Marines fly the Corsair from the island strips, and the Army flies the Lightning. The Navy flies Hellcats, Wildcats, dive bombers and torpedo bombers from Bunker Hill and Essex. Or fly the Zero, the Val and the Kate for Japan.</p><p>The fight for Torokina is as it was. The battles for the Treasury Islands and Choiseul Bay are made up.</p></div>{big('pac-map', 'The Solomons campaign map in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Find your own way')}</h2><p>There is no moving map in the wars of the forties. You have a compass, a clock and a paper chart. Every two minutes the pilot pencils in a dot where you should be by now, and the wind sees to it that you are not quite there.</p><p>Find an island you know, listen for the homing signal in Morse, or ask a tower for a steer. If that is too much, a switch in the settings shows your true place.</p></div>{big('pac-chart', 'The chart with the dotted line of your guess')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Normandy 1944')}</h2><p>D-Day, six in the morning, over the same map four years later. The Allies are ashore. Break the tanks in front of Saint-Lo, Caen and Lisieux, cut the bridges over the Seine, hunt columns and trains, guard the Fortresses, and open the road to Paris.</p>
<h3>Choose who you are</h3><p>The RAF flies the Spitfire IX, the Typhoon and the Mosquito, and the Americans the Mustang, the Thunderbolt and the Lightning, from England or from steel strips behind the beaches. Or fly for the Luftwaffe, few against many, and try to throw the landing back into the sea.</p></div>{big('chan-dday', 'The map of the Normandy campaign in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Germany 1945')}</h2><p>February 1945, over a map of its own, from the airfields of Norfolk to Berlin, Munich and Prague. The Allied armies stand before the Rhine, and a thousand bombers at a time go for the oil and the railways behind it.</p>
<h3>Choose who you are</h3><p>Sit in a Fortress, a Liberator, a Lancaster or a Halifax, with nine others in formation round you, and bring your crew home. Guard them in a Mustang, a Tempest or the first Meteors. Or fly the last fighters of the Luftwaffe and its jets, with too little fuel and far too many opponents.</p><p>Flights deep into Germany begin in the air, on the last part of the way in. The distances are real.</p></div>{big('ger-map', 'The map of the campaign over Germany in the ready room')}</div></section>
<section class="sea"><div class="two"><div>{big('ger-stream', 'In a Fortress on the way to Berlin')}</div><div>{big('ger-gate', 'The Brandenburg Gate among the ruins of Berlin')}</div></div></section>
<section><div class="two"><div><h2>{px('Malta 1942')}</h2><p>June. Rommel needs what comes over the sea to Tripoli, and Malta sits in the middle of the way. So the island is bombed until it falls, or until the aircraft over it are needed somewhere else. The map runs from Messina to Tripoli and from Tunis to the Ionian Sea, at full size.</p>
<h3>Three small fields</h3><p>Climb to meet the raids from Luqa, Takali and Hal Far, go for the ships with a torpedo, and bring a convoy through. Or fly for Germany or Italy from Sicily. If the island has no fighters left, gliders come down on Takali.</p></div>{big('mal-map', 'The map of Malta and Sicily in the ready room')}</div></section>
<section class="sea"><div class="two"><div>{big('mal-valletta', 'Valletta and the Grand Harbour')}</div><div>{big('mal-gozo', 'The citadel of Gozo')}</div></div></section>
<section><div class="two"><div><h2>{px('Kursk 1943')}</h2><p>July on the steppe. Germany wants to cut off the bulge in the front round Kursk, with one army from the north and one from the south. The Soviet side has dug in for three months and waits. The map runs from Smolensk and Moscow to the bend of the Dnieper, at full size.</p>
<h3>Low over the tanks</h3><p>Most of it happens below 10,000 feet. Take a Shturmovik along a column of Tigers, hunt Heinkels in a Yak or a Lavochkin, or fly for Germany from Belgorod and Orel. Everything both armies need comes by rail, so trains and bridges count for as much as tanks.</p></div>{big('ost-map', 'The map of the Kursk front in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Japan 1945')}</h2><p>Late July. The carriers lie off Kyushu, Superfortresses come over every day, and Japan saves its last aircraft for the landing. Escort the bombers, cut the railways, sink what still sails, and keep the kamikazes away from the picket ships. Or fly for Japan, with little fuel and no reserves.</p>
<h3>August</h3><p>On the eleventh day the American player is asked whether the atomic bomb is used. If it is, you fly the Enola Gay to Hiroshima. The game gives no points and no medal for it. If it is not, the landing on Kyushu begins in November, which in the real war never happened, and the campaign goes on.</p></div>{big('jap-map', 'The map of Japan in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Korea 1951')}</h2><p>April 1951. The Chinese army attacks towards Seoul for the third time. Sabres meet MiG-15s over the Yalu, where the MiGs have fields nobody may bomb. South of there propeller aircraft and the first straight-winged jets hunt trains by night and trucks by day.</p>
<h3>Choose who you are</h3><p>Fly from the fields round Seoul or from two carriers off the east coast, in eleven types from the Mustang to the Sabre. Or cross the river from Antung in a MiG-15.</p><p>There are no missiles in this war, on either side.</p></div>{big('kor51-map', 'The map of the Korean War in the ready room')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Vietnam 1966')}</h2><p>Rolling Thunder. The North sends men and guns down the trail and over the demilitarised zone. Cut the bridges, hunt the trucks, bring back pilots who were shot down, and hold the line at Quang Tri, Dong Ha and Hue.</p>
<h3>Choose who you are</h3><p>Navy attack pilots begin in the Skyraider and change to the Skyhawk on the fifth day, or fly the Intruder. The Air Force flies the Super Sabre, the Thunderchief, the Phantom and the Starfighter from land. Or defend Hanoi in a MiG-17 or an early MiG-21, led by controllers on the ground.</p><p>Flak is the great danger. It aims at whoever flies straight.</p></div>{big('nam-map', 'The Vietnam campaign map in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Vietnam 1972')}</h2><p>Linebacker, on the same map six years later. Laser bombs, a computing sight in the Corsair, better MiGs, and missiles nearly everywhere. Escort the B-52s, or stop them.</p><p>If you have fought the war of 1966 to its end, this one begins with what became of it.</p><p>Below 1,500 feet the SA-2 cannot reach you. The guns can.</p></div>{big('nam-pit', 'On the way north in 1972')}</div></section>
<section class="sea"><div class="two"><div><h2>{px('Arctic 1975')}</h2><p>January 1975. Soviet divisions cross Finnmark and land behind Bardufoss. The map runs from Bodo to the White Sea at full size, with fjords, snow, short days and northern lights.</p>
<h3>Choose who you are</h3><p>Fly for the US Navy, the US Air Force, Norway, Canada or Denmark, or for the Soviet Union. Sweden and Finland stand aside. Cross their border and they send fighters; do it too often and they join the other side.</p><p>Soviet bombers come in regiments and fire from thirty miles. The sea is two degrees warm.</p></div>{big('arc-map', 'The map of the Arctic campaign in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Falklands 1982')}</h2><p>21 May. Three thousand men have gone ashore in San Carlos Water, and every air base of southern Argentina knows it. The real islands stand in the middle of the map, the carriers to the east, the mainland 400 miles to the west.</p>
<h3>Over the Sound</h3><p>Take a Sea Harrier off the ramp of Hermes and wait for the raid that comes under the radar. Or take a Harrier to the guns on Sapper Hill. The army goes no faster than you clear its way.</p>
<h3>Bomb Alley</h3><p>Or drink from the Hercules, fly the last hundred miles below the mast heads and pick one ship. You have ten seconds.</p></div>{big('falk-map', 'The map of the Falklands in the ready room')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Gulf War 1991')}</h2><p>17 January, three in the morning. Baghdad fires blind into the dark, and somewhere above it the first Nighthawks are already on their way home. The map runs from the Syrian border to Bahrain at full size, with burning oil wells over Kuwait.</p>
<h3>Choose who you are</h3><p>Fly from two carriers or eight desert fields in one of fourteen aircraft, American, British or Saudi, in the paint of real squadrons. Or fly for Iraq, against far too many, and make every raid cost something.</p>
<h3>Hunting Scuds</h3><p>Launchers hide in the western desert and fire at Israel. Each one that lands strains the coalition, and if it breaks, the war is lost. Find them before the missile stands upright.</p></div>{big('gulf-map', 'The map of the Gulf campaign in the ready room')}</div></section>
<section><div class="two"><div>{big('gulf-night', 'In the Nighthawk over Baghdad')}</div><div>{big('gulf-scud', 'A Scud leaves its launcher at dusk')}</div></div></section>
<section class="sea"><div class="two"><div><h2>{px('Taiwan Strait 1998')}</h2><p>PLA forces hold three beachheads on the west coast. The American battle group stands off the east coast while the Marines prepare to land. Expect 40 to 50 flights.</p>
<h3>Choose who you are</h3><p>An American naval aviator flies the Hornet, the Tomcat or the Intruder from Kitty Hawk or Lincoln. A Taiwanese fighter pilot flies the Starfighter, the F-16, the F-15, the Mirage 2000 or the F-5E Tiger II, minutes from the front. Or fly for the PLA: the J-11, MiG-21 or MiG-29 from the coast of Fujian, or the Su-33 from the carrier Liaoning.</p><p>A few of these were not really there in 1998. In this war they are.</p></div>{big('37', 'The campaign map in the ready room')}</div></section>
<section><h2>{px('How it is won and lost')}</h2><p><b>Taiwan holds</b> when every beachhead is gone, or the Chinese regiment has no aircraft left.</p><p><b>Taiwan falls</b> when two cities fall, the American battle group is broken, or your squadron has no aircraft left.</p>
<p>Tasks come up as the war needs them: ground support, road columns, depots and airfields, missile launchers, ships, enemy fighters, and the defence of bases and the fleet. You can take up to three wingmen and choose their weapons.</p><p>Every war also has its own single missions, for both sides, from a landing on the carrier to a pilot rescue, and free flight over its whole map.</p></section>
<section class="paint"><div class="two"><div><h2>{px('Taiwan Strait 2030')}</h2><p>The PLA lands again after a week of missiles. Stealth fighters pass each other unseen, radar missiles reach fifty miles, and jammers circle behind both fronts.</p>
<h3>Choose who you are</h3><p>The US Navy, Marines and Air Force fly the F-22, all three F-35s, the Super Hornet and the Harrier. Taiwan flies the F-16V, the F-CK-1 and the Mirage 2000. The PLA has the J-20, J-35, J-16, J-10C and J-15T.</p></div>{big('strait-map', 'The map of the strait in 2030')}</div></section>
<section><div class="two"><div><h2>{px('Arctic 2030')}</h2><p>The same road through Finnmark, but this time Sweden and Finland are allies and the whole north is one front. American squadrons, European ones and Canada's old Hornets meet the Su-35, Su-57, Su-34, Su-30 and MiG-31BM.</p></div>{big('north-fly', 'F-35As over the Lyngen Alps')}</div></section>
<section class="sea"><div class="two"><div><h2>{px('Korea 2030')}</h2><p>The guns north of Seoul have opened fire and the North is over the line at three places. The South has the KF-21, the F-15K, the KF-16 and the FA-50, with American wings and two carriers beside them. The North has hundreds of MiGs older than their pilots, guns in caves, and no fuel to waste.</p></div>{big('kor30-fly', 'KF-21s over Seoul')}</div></section>
<section class="sea"><div class="two"><div><h2>{px('Supplies')}</h2><p>Every front eats. Depots, dumps, trains, trucks, barges and transports bring fuel and ammunition forward, in the way of each country and time. Stop them and the line behind them gives way. The enemy knows this too. Press T on the campaign map to see it all.</p></div><div><h2>{px('Your pilot')}</h2><p>Give your pilot a name, a callsign and a face, and dress them for each air force and time, from the sheepskin of 1940 to the helmet of the F-35. Pick the paint of a real squadron for your aircraft.</p></div></div>{big('pilot-page', 'The page where you make your pilot')}</section>
<section><div class="two"><div><h2>{px('Yom Kippur 1973')}</h2><p>Six October, two in the afternoon. Egypt comes over the canal and Syria over the Golan in the same hour. The new map runs from the pyramids to Homs and from Cyprus to Sharm el-Sheikh, at full size.</p>
<h3>Under the missiles</h3><p>For Israel, hold two fronts with too few aircraft until the reserves arrive, and take the missile belt apart. For Egypt and Syria, keep the bridges standing and the Phantoms away from them.</p></div>{big('yom-map', 'The map of Sinai and the Golan in the ready room')}</div></section>
<section class="sea"><div class="two"><div>{big('yom-giza', 'The pyramids of Giza')}</div><div>{big('yom-jerusalem', 'The old city of Jerusalem')}</div></div></section>
<section><div class="two"><div><h2>{px('Iran and Iraq 1980')}</h2><p>September 1980. Iraq has bombed the airfields and missed the shelters. The next morning the Phantoms fly back, all the way to Baghdad.</p>
<h3>Tomcats in the desert</h3><p>Fly the F-14A, the F-4E or the F-5E for Iran, or MiGs, Sukhois, Hunters and the first Mirages for Iraq. Three fronts on the big map of the Gulf, from the marshes to the Zagros.</p></div>{big('irn-map', 'The map of the front in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('The Baltic 1984')}</h2><p>A war that never was. The Baltic Fleet lands at three places in Sweden, and nobody else has decided what to do. The new map runs from Goteborg to Tallinn and from Szczecin to Turku.</p>
<h3>Alone</h3><p>Fly Viggens and Drakens from fields and roads, sink the landing ships before they reach the beach, and hold until the brigades from the north arrive. Or fly for the Soviet Union from Estonia, Latvia and Kaliningrad.</p></div>{big('bal-map', 'The map of the Baltic in the ready room')}</div></section>
<section class="sea"><div class="two"><div>{big('bal-visby', 'The walls of Visby')}</div><div>{big('bal-stockholm', 'The old town of Stockholm')}</div></div></section>
<section><div class="two"><div><h2>{px('Central Europe 1985')}</h2><p>May 1985, and the war everyone trained for. Three Soviet armies come through the inner German border: over the plain to Hannover, through the Fulda Gap to Frankfurt, and from Hof to Nuremberg. The divisions from America are still at sea.</p>
<h3>Low, among the hills</h3><p>Fly an A-10 out of the valleys, a Tornado against the airfields, or an Eagle over all of it. For the Soviet side there are the MiG-29, the Su-24, the Su-25 and others. The Wall stands in Berlin, and the television tower beside it can be seen from both sides.</p></div>{big('eur-map', 'The map of Central Europe in the ready room')}</div></section>
<section class="sea"><div class="two"><div>{big('eur-berlin', 'Berlin in 1985')}</div><div>{big('eur-a10', 'An A-10 over the hills of Hesse')}</div></div></section>
<section><h2>{px('What could come next')}</h2><p>These are ideas, not promises. Most of the later aircraft are in the game already, and you can try them in Free flight. Nothing here has a date.</p>{''.join(f'<div class="war"><div class="year">{y}</div><div><h3>{t}</h3><p>{d}</p></div><div><p><b>You could fly:</b> {f}</p><p><b>It would need:</b> {n}</p></div></div>' for y, t, d, f, n in ideas)}</section>''')

def manual():
    src = (ROOT/'src/room.rs').read_text(); q = r'"((?:[^"\\]|\\.)*)"'; un = lambda s: s.replace('\\"', '"').replace('\\\\', '\\')
    pages = re.findall(rf'^    page\({q}, {q}, Fig::([\w()]+), {q}\)(?:,|\];)?$', src, re.M); assert len(pages) == int(re.search(r'PAGES: \[Page; (\d+)\]', src)[1])
    row = next(l for l in src.split('\n') if 'Fig::Keys => {' in l); keys = [(un(a), un(b)) for a, b in re.findall(rf'\({q}, {q}\)', row[:row.index(']')+1])]
    view = (ROOT/'src/view.rs').read_text(); block = view[view.index('pub const CONTROLS'):view.index('pub fn controls(')]
    for a, b in re.findall(rf'KeyCode::\w+, {q}, {q}\)', block):
        if un(a) not in dict(keys) and not b.startswith('Weapon on row'): keys.append((un(a), un(b)))
    keys.append(('1 to 8', 'Weapon on that row')); assert len(keys) > 35
    alts = dict(Panel='Cockpit with its parts numbered', Hud='Head-up display', **{f'Cab{n}': f'{a} cockpit' for n, a in enumerate(re.findall(r'Air \{ name: "([^"]+)"', (ROOT/'src/sim.rs').read_text().split('pub const AIR')[1]))}, Runway='Runway seen from above', Lights='Lights beside the runway: too high, right, too low', Circuit='The path round the airfield', Boat='The approach to the carrier', Basket='The probe and the basket', Stations='Weapon stations', Scope='Radar picture', Rwr='Radar warning display', Beam='Turning a missile to one side')
    nav = out = part = ''
    for n, (p, t, fig, body) in enumerate(pages):
        fig = re.sub(r'[()]', '', fig)      # Fig::Cab(4) is drawn in Cab4.png
        if not t: continue
        if p != part: nav += f'<b>{esc({"Contents": "Start here"}.get(p, p.split(" ", 1)[-1]))}</b>'; part = p
        id = re.sub(r'\W+', '-', t.lower()); nav += f'<a href="#{id}">{esc(t)}</a>'; out += f'<article class="leaf" id="{id}"><h2>{esc(t)}</h2>'
        if fig == 'Keys': out += '<div class="keys"><table>'+''.join(f'<tr><th scope="row">{esc(a)}</th><td>{esc(b)}</td></tr>' for a, b in keys)+'</table></div>'
        elif fig != 'None':
            im = Image.open(ROOT/f'assets/fig/{fig}.png'); im.save(SITE/f'img/{fig}.png', optimize=True); out += f'<img src="img/{fig}.png" width="{im.width}" height="{im.height}" alt="{alts[fig]}" loading="lazy">'
        now = ''
        def to(k):
            nonlocal now, out
            if k != now: out += {'li': '</ol>', 'tr': '</table>'}.get(now, '')+{'li': '<ol>', 'tr': '<table>'}.get(k, ''); now = k
        for l in filter(None, un(body).split('|')):
            two = re.split(r'\s{2,}', l.lstrip('#'), maxsplit=1)
            if len(two) == 2: to('tr'); out += f'<tr><th scope="row">{esc(two[0])}</th><td>{esc(two[1])}</td></tr>'
            elif l[0] == '-': to('li'); out += f'<li>{esc(l[1:])}</li>'
            else: to(''); out += f'<h3>{esc(l[1:])}</h3>' if l[0] == '#' else f'<p class="note">{esc(l[1:])}</p>' if l[0] == '!' else f'<p>{esc(l)}</p>'
        to(''); out += '</article>'
    write('manual.html', 'PixCS flight manual', 'The complete PixCS flight manual: cockpit, keys, take-off, carrier landing, radar, weapons, missile defence and the campaign.', head('Flight manual', 'The same book you open with F1 in the game. To keep a copy, print this page or save it as a PDF from your browser.')+f'<section class="book"><nav aria-label="Manual pages">{nav}</nav><div>{out}</div></section>')

def merge():
    write('merge.html', 'Into the Merge, dogfights in PixCS', 'Into the Merge is the dogfight mode of PixCS: one against one or two against two, guns only, on any map, against friends or AI pilots.', head('Into the Merge', 'One against one, or two against two. No missiles, no radar shots, no help. You pass each other nose to nose, and then the turning starts.')+f'''
<section class="craft">{big('merge-fight', 'An F-16 with a MiG-29 close behind it over Nevada', eager=True)}<div class="plate"><div><h2>{px('Guns only')}</h2>
<p>You start in the air, four miles apart and nose to nose. The guns stay cold until you have passed each other. From then on it is speed, height and who turns better.</p></div><div><p>The first side to win three rounds has the match. If nobody wins a round in five minutes, it is flown again.</p><p>Fly away and you lose the round: the fight stays within eleven miles.</p></div></div></section>
<section class="sea"><div class="two"><div><h2>{px('The lobby')}</h2><p>One server runs nine matches at the same time: six duels and three fights of two against two. That is room for 24 pilots.</p><p>Pick a match, take a free place and choose your aircraft. You see who sits opposite and what they fly, so you can pick something to match it. Or something that should not stand a chance.</p><p>Nobody there? Put an AI pilot in the empty place, in the aircraft you want to fight.</p></div>{big('merge-lobby', 'The lobby with its matches, pilots and aircraft')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Any map, any age')}</h2><p>Every aircraft with a gun can fly against every other: a Spitfire against a Messerschmitt, a Sabre against a MiG-15, an F-22 against a Su-57, or a Corsair against all of them.</p><p>Every map of the game can be the arena. New in 2.1 are the training grounds of Nevada, with Las Vegas, Hoover Dam and the Grand Canyon below you.</p></div>{big('nev-canyon', 'The Colorado in the Grand Canyon')}</div></section>
<section id="play"><h2>{px('How to play it')}</h2>
<h3>At home, without a server</h3><ol><li>One player opens Multiplayer and sets <b>LAN game mode</b> to Into the Merge.</li><li>On <b>Host a LAN game</b>, choose the map with left and right, then press Enter.</li><li>The others open Multiplayer and find the game in their list.</li></ol>
<h3>On your server</h3><ol><li>Open the admin page and find Scenario.</li><li>Set the mode to Into the Merge, choose the map and restart the server from that page.</li><li>Players join as always and arrive in the lobby. The war of that map is kept for when you switch back.</li></ol>
<p>To practise alone, host a LAN game and add AI pilots. <a href="setup.html#server">Set up a server</a>, or <a href="manual.html#into-the-merge">read the page in the flight manual</a>.</p></section>
<section class="sea"><h2>{px('Fight is on')}</h2><p>It is part of the game, for Windows, Linux and Android tablets.</p><a class="go" href="download.html">Download PixCS {V}</a></section>''')

def setup():
    write('setup.html', 'Set up PixCS', 'Install PixCS on Windows, Linux or an Android tablet, fly for the first time, connect the companion app and run a server.', head('Set-up', 'Install the game, make your first flight, then add the phone app or a server if you want them.')+f'''
<section id="windows"><h2>{px('Install on Windows')}</h2><p>You need a 64-bit PC with Windows 10 or 11.</p>
<ol><li><a href="download.html#game">Download the game</a>. </li><li>Open the file. Windows may say that it protected your PC, because the file has no paid signature. Choose <b>More info</b>, then <b>Run anyway</b>. To be sure that the file is the right one, compare its checksum with the one on the download page.</li><li>The installer asks where to put the game, then puts PixCS on the desktop and in the Start menu. It needs no administrator.</li><li>If you switch on the phone link later, Windows asks about the network. Allow private networks.</li></ol>
<p>To update, run the newer installer. Your campaigns and settings are kept in <code>%APPDATA%\\pixcs</code>. To remove PixCS, open Settings, Apps in Windows. If you had version 1.6.1 or older, which was a single file, delete that file.</p></section>
<section class="paint" id="game"><h2>{px('Install on Linux')}</h2><p>You need a 64-bit PC with Ubuntu 22.04, Linux Mint 21, Zorin OS 17, Debian 12 or newer. There is no Mac version.</p>
<ol><li><a href="download.html">Download the game</a>.</li><li>Open the file and choose Install. Or open a terminal and run this:</li></ol><pre>sudo apt install ~/Downloads/{FILES['game']}</pre>
<p>PixCS is then in your applications menu. To update, install the newer file the same way. Your campaign and settings are kept.</p><p>To remove it:</p><pre>sudo apt remove pixcs</pre>
<h3 id="snap">Or install the Snap</h3><p>The Snap is new and still being tested. Run these one after another. The word dangerous only means that the file comes from here and not from the Snap Store.</p><pre>sudo snap install mesa-2404</pre><pre>sudo snap install --dangerous ~/Downloads/{FILES['snap']}</pre><pre>sudo snap connect pixcs:gpu-2404 mesa-2404:gpu-2404</pre><pre>sudo snap connect pixcs:joystick</pre><p>The Snap keeps its own saved games. A Snap from this page does not update itself. The game tells you when there is a new one: install the next one the same way.</p></section>
<section id="tablet"><h2>{px('Install on an Android tablet')}</h2><p>You need Android 7 or newer on a 64-bit device, and a mouse and a keyboard, by USB or Bluetooth. The game has no buttons for fingers. A tablet with a fast graphics chip is best.</p>
<ol><li><a href="download.html#tablet">Download the game for Android</a> on the tablet and open the file. Android asks once if your browser may install apps. Allow it for this.</li><li>Connect the mouse and the keyboard, then open PixCS.</li><li>If flying is not smooth, or if it is and you want finer pixels, change World detail in the game's Settings.</li></ol>
<p>All keys are the same as on a computer. Joysticks and game pads do not work on Android yet. To update, install the newer file over it.</p></section>
<section class="paint" id="first"><h2>{px('Your first flight')}</h2><ol><li>Choose Single missions, then First flight.</li><li>Press <b>/</b> and ask for taxi. Follow the yellow line. A little <b>Shift</b> rolls, <b>A</b> and <b>D</b> steer, <b>B</b> brakes.</li><li>On the runway, press <b>/</b> and ask for take-off.</li><li>Hold <b>Shift</b> until the power is full. At 145 knots in the Hornet, hold <b>S</b> gently. The game tells you the speed for each aircraft.</li><li>When you are climbing, press <b>G</b> to bring the wheels up.</li></ol>
<p>Press <b>F1</b> for the manual at any time. Alone, the flight waits while you read.</p><p><a href="manual.html#keys">All the keys</a>, <a href="manual.html#landing">how to land</a></p></section>
<section id="companion"><h2>{px('Connect the companion app')}</h2><p>You need Android 7 or newer, on the same home network as the computer.</p>
<ol><li><a href="download.html">Download the app</a> on the phone and open the file. Android asks once if your browser may install apps. Allow it for this, and switch it off again afterwards if you like.</li><li>In the game, open Settings and switch on the phone link. A six-digit code appears.</li><li>Open PixCS Companion on the phone. It looks for the game by itself.</li><li>Type the code. The app remembers it.</li></ol>
<p>On an iPhone or another computer, type the address from the game's Settings into a web browser instead.</p></section>
<section id="lan"><h2>{px('Play together at home')}</h2><p>Computers and tablets on the same network need no server. All of them need the same version of the game.</p>
<ol><li>One player opens Multiplayer, picks <b>Host a LAN game</b>, chooses the war with left and right, and presses Enter.</li><li>The others open Multiplayer. The game appears in the list by itself. Pick it and press Enter.</li></ol><p>For dogfights instead of the war, set LAN game mode to <a href="merge.html">Into the Merge</a> first.</p>
<p>If it does not appear, type the address that the host sees on that page. Windows asks once whether PixCS may use the network. Allow it for private networks. The game closes when the host leaves, and the war goes on the next time.</p></section>
<section class="paint" id="server"><h2>{px('Run a server')}</h2><p>The server runs on any 64-bit Linux computer. Players need the same version of the game.</p>
<h3>Unpack it</h3><pre>tar xzf {FILES['server']} && cd pixcs-server</pre>
<h3>With Docker</h3><pre>docker compose up -d --build</pre>
<h3>On CasaOS</h3><p>Build the image in the unpacked folder first. Then open App Store, Custom Install, Import, and paste the contents of <code>casaos-app.yml</code>.</p><pre>sh casaos-redeploy.sh build</pre>
<h3>Without Docker</h3><pre>./pixcs-server</pre>
<h3>Open the admin page</h3><p>Go to <code>http://your-server:19981</code> in a browser. The admin password is made up at the first start. With Docker or CasaOS, this shows it:</p><pre>docker logs pixcs-server</pre>
<h3>Let friends in from outside</h3><p>First set a join password on the admin page. The simplest safe way in is a Cloudflare tunnel:</p><ol><li>Add a public hostname, such as <code>pixcs.example.com</code>.</li><li>Set the service to HTTP and the address to your server with port 19981, such as <code>192.168.1.20:19981</code>.</li><li>Give your friends the address <code>https://pixcs.example.com</code>. They choose Multiplayer in the game and type it there.</li></ol><p>Do not put a Cloudflare login or browser check in front of that name. The game cannot get past it.</p></section>
<section class="faq"><h2>{px('If something goes wrong')}</h2>
<h3>The app finds no game</h3><p>Check that the phone link is on in the game's Settings and that both are on the same network. A guest network often keeps devices apart. You can also type the address shown in the game.</p>
<h3>The game says the version is different</h3><p>The game and the server must have the same version. Install the same version on both. Which war you join is chosen on the server's admin page.</p>
<h3>Android will not update the app</h3><p>It only accepts an update from the same maker. If you have a copy from somewhere else, remove it and install the one from this site.</p>
<h3>Is my campaign saved?</h3><p>Yes, by itself. Choose Campaign to go on where you left it.</p></section>''')

def download():
    sha = lambda k: hashlib.sha256((ROOT/'dist'/FILES[k]).read_bytes()).hexdigest()
    def get(k, id, title, text, needs, button, more):
        return f'<div class="get" id="{id}"><div><h2>{px(title)}</h2>{link(k, button)}<p class="small">{size(k)}, version {V}</p></div><div><p>{text}</p><p><b>Needs:</b> {needs}</p><p>{more}</p><details><summary>Checksum (SHA-256)</summary><p class="small"><code>{sha(k)}</code></p></details></div></div>'
    write('download.html', 'Download PixCS', f'Download PixCS {V} for Windows, Linux and Android tablets, the companion app and the multiplayer server.', head('Download', f'Version {V} of everything. The game is all you need to fly. The app and the server are extras.')+'<section>'
        + f'''<div class="get" id="game"><div><h2>{px('The game')}</h2><p>{link('windows', 'Download for Windows')}<br><span class="small">{size('windows')}, version {V}</span></p><p>{link('game', 'Download for Linux')}<br><span class="small">{size('game')}, version {V}</span></p><p>{link('snap', 'Snap for Linux', 'go quiet')}<br><span class="small">{size('snap')}, version {V}, new and still being tested</span></p></div><div><p>139 aircraft, thirteen campaigns, single missions, multiplayer and the manual, all in one file.</p>
<p><b>Windows needs:</b> a 64-bit PC with Windows 10 or 11. It may warn you the first time. <a href="setup.html#windows">How to install it</a></p><p><b>Linux needs:</b> a 64-bit PC with Ubuntu 22.04, Linux Mint 21, Zorin OS 17, Debian 12 or newer. <a href="setup.html#game">How to install it</a></p><p><b>The Snap</b> is the same game for systems with Snap, such as Ubuntu. If you are not sure, take the other Linux download. <a href="setup.html#snap">How to install the Snap</a></p>
<details><summary>Checksums (SHA-256)</summary><p class="small">Windows: <code>{sha('windows')}</code></p><p class="small">Linux: <code>{sha('game')}</code></p><p class="small">Snap: <code>{sha('snap')}</code></p></details></div></div>'''
        + get('android', 'tablet', 'The game on a tablet', 'The whole game for Android: every aircraft, campaign and server, with the same keys as on a computer.', 'Android 7 or newer on a 64-bit device, with a mouse and a keyboard connected', 'Download for Android', 'New in this version. <a href="setup.html#tablet">How to install it on a tablet</a>')
        + get('app', 'app', 'Companion app', 'Switches, map, mission and manual on a phone or tablet beside the computer.', 'Android 7 or newer, and the game running on the same network', 'Download the app', '<a href="setup.html#companion">How to connect the app</a>')
        + get('server', 'server', 'Server', 'One lasting war for up to 24 pilots, twelve on each side, with a web page to control it.', 'a 64-bit Linux computer. Docker or CasaOS makes it easier', 'Download the server', '<a href="setup.html#server">How to run a server</a>')
        + f'''<div class="get" id="code"><div><h2>{px('The code')}</h2><a class="go" href="{GIT}">Open it on GitHub</a><p class="small">MIT licence</p></div><div><p>PixCS is open source. Read it, build it yourself, or change it.</p></div></div>
<div class="get" id="problem"><div><h2>{px('Report a problem')}</h2><a class="go" href="{GIT}/issues">Report it on GitHub</a><p class="small">Needs a free GitHub account</p></div><div><p>If the game ever stops by itself, it offers to open a filled-in report in your browser, at once or at the next start. You read it and choose whether to send it. For anything else, choose Report a problem in the game's Settings.</p><p>If you find a bug, an error, or anything that does not work, in the game, the app or the server, please tell us on GitHub. First see if somebody has reported it already. If not, choose New issue and write:</p><ul><li>the version, which is at the bottom left of the first screen</li><li>Windows, Linux or Android, and the aircraft and campaign or mission</li><li>what you did, what happened, and what you expected</li></ul><p>A picture of the screen helps.</p></div></div></section>''')

def changes():
    """What each release brought, newest first. Add the next one at the top."""
    write('changes.html', 'PixCS changes', f'What is new in PixCS {V} and in the versions before it.', head('Changes', 'What each version brought. Game and server must have the same version, so update them together.')+'<section>'+''.join(f'<div class="war" id="v{v.replace(".", "-")}"><div class="year">{v}</div><div>'+''.join(f'<h3>{t}</h3><ul>'+''.join(f'<li>{i}</li>' for i in l)+'</ul>' for t, l in parts)+'</div></div>' for v, parts in log)+'</section>'); assert log[0][0] == V

def check():
    """Every link and picture must lead somewhere, and nothing private may go out."""
    ids = {p.name: set(re.findall(r' id="([^"]+)"', p.read_text())) for p in SITE.glob('*.html')}; assert len(ids) == len(NAV)
    for p in SITE.glob('*.html'):
        t = p.read_text(); assert not re.search(r'192\.168\.(?!1\.20)|/home/|@', t), p
        for u in re.findall(r'(?:href|src|poster|data-big)="([^"]+)"', t):
            if u.startswith('data:') or u.startswith(GIT): continue
            f, _, i = u.partition('#'); f = f.partition('?')[0]; assert (SITE/(f or p.name)).exists(), (p.name, u); assert not i or i in ids[f or p.name], (p.name, u)

if __name__ == '__main__':
    shutil.rmtree(SITE, ignore_errors=True); (SITE/'img').mkdir(parents=True); (SITE/'downloads').mkdir(); (SITE/'media').mkdir()
    for f in FILES.values(): os.link(ROOT/'dist'/f, SITE/'downloads'/f)      # the same file twice, not a second copy
    for f in HERE.glob('media/*oboto*'): shutil.copy2(f, SITE/'media')
    for f in ('style.css', 'site.js', 'media/flyby.mp4'): shutil.copy2(HERE/f, SITE)
    Image.open(HERE/'media/flyby.png').convert('RGB').save(SITE/'img/flyby.webp', quality=88); shutil.copy2(ROOT/'pkg/pixcs.png', SITE/'img/logo.png')
    (SITE/'version.txt').write_text(V+'\n')      # the game, the server and the app ask for this
    index(); hangar(); campaigns(); merge(); manual(); setup(); download(); changes(); check()
    print(len(list(SITE.rglob('*.*'))), 'files, links checked')
    if 'zip' in sys.argv:
        with zipfile.ZipFile(ROOT/f'dist/pixcs-website-{V}.zip', 'w', zipfile.ZIP_DEFLATED) as z:
            for f in sorted(SITE.rglob('*')):
                if f.is_file(): z.write(f, f.relative_to(SITE))

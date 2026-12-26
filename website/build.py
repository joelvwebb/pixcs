#!/usr/bin/env python3
"""Builds the website into website/site and dist/pixcs-website-<version>.zip. Run after a release: python3 website/build.py
The manual comes from src/room.rs, the drawings from assets/fig, and the downloads of this version from dist."""
import hashlib, html, re, shutil, sys, zipfile
from pathlib import Path
from PIL import Image
HERE = Path(__file__).resolve().parent; ROOT = HERE.parent; SITE = HERE/'site'; sys.path.insert(0, str(ROOT.parent/'game-store'))  # the same letters as art/font.py, without numpy
import font
esc = html.escape
V = re.search(r'^version = "(.*)"', (ROOT/'Cargo.toml').read_text(), re.M)[1]
FILES = {'game': f'pixcs_{V}_amd64.deb', 'snap': f'pixcs_{V}_amd64.snap', 'windows': f'pixcs-{V}-windows.exe', 'app': f'pixcs-companion-{V}.apk', 'server': f'pixcs-server-{V}.tar.gz'}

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

NAV = [('index.html', 'The game'), ('campaigns.html', 'Campaigns'), ('hangar.html', 'Aircraft'), ('manual.html', 'Flight manual'), ('setup.html', 'Set-up'), ('changes.html', 'Changes'), ('download.html', 'Download')]
def write(name, title, desc, body):
    nav = ''.join(f'<a href="{h}"{" aria-current=page" if h == name else ""}>{t}</a>' for h, t in NAV)
    (SITE/name).write_text(f'''<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(title)}</title><meta name="description" content="{esc(desc)}">
<meta property="og:title" content="{esc(title)}"><meta property="og:description" content="{esc(desc)}">
<link rel="icon" href="img/logo.png"><link rel="stylesheet" href="style.css"></head><body>
<a class="skip" href="#main">Skip to the page</a>
<header class="top"><a href="index.html">{px('PixCS')}</a><nav aria-label="Pages">{nav}</nav></header>
<main id="main">
{body}
</main>
<footer><p>PixCS {V}. The war in it is invented. PixCS is not connected with any armed force or aircraft maker.</p><p>PixCS is open source under the MIT licence. <a href="{GIT}">See the code on GitHub</a></p><p>Found a bug, or something that does not work? <a href="{GIT}/issues">Report a problem on GitHub</a></p><p>This site sets no cookies and counts no visitors.</p></footer>
<dialog aria-label="Picture"><form method="dialog"><button>Close</button></form><img src="data:," alt=""><p></p></dialog>
<script src="site.js"></script></body></html>''')
GIT = 'https://github.com/joelvwebb/pixcs'
def head(t, p): return f'<section class="head"><h1>{px(t)}</h1><p>{p}</p></section>'

# campaign, a line about it, and who flies what in it: picture, name, what it is, weapons
HANGAR = [('Battle of Britain 1940', 'The first Spitfire against the first 109s. Guns, small bombs, and an engine that may cut out when you push the nose down.', [('For the RAF', '', [
        ('jet-spit1', 'Spitfire Mk I', 'Turns inside a 109 and answers at a touch. Its engine cuts out below zero G, so roll over before you dive.', 'Eight machine guns'),
        ('jet-hurr', 'Hurricane Mk I', 'Slower, sturdier and very steady to shoot from. It turns best of all. The engine cuts out as well.', 'Eight machine guns'),
        ('jet-blen', 'Blenheim Mk IV', 'A light bomber with a gunner in the turret. It goes for the invasion barges, low and in a hurry.', 'Eight small bombs or two 500 lb bombs, two guns')]),
    ('For the Luftwaffe', '', [
        ('jet-emil', 'Bf 109E', 'Climbs best, and its engine never cuts out: push the nose down and you are gone. Watch the fuel over London.', 'Two cannons, two machine guns, one 250 kg or four 50 kg bombs'),
        ('jet-bf110', 'Bf 110C', 'Two engines, long legs, and all its guns in the nose. Do not turn with a Spitfire.', 'Two cannons, four machine guns, bombs, drop tanks'),
        ('jet-stuka', 'Ju 87B Stuka', 'Dive brakes, a siren, and a pull-out that works by itself. Fighters eat it alive.', '250 kg or 500 kg bomb, four 50 kg bombs, machine guns'),
        ('jet-ju88', 'Ju 88A', 'A fast bomber with four men in one glass nose. It can dive too. It flies in 1944 as well.', 'Ten 50 kg bombs, four 250 kg or two 500 kg bombs')])]),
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
    ('Solomons 1943', 'Propellers, guns, bombs and torpedoes. No radar and no missiles.', [('From the island strips', '', [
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
    ('Taiwan Strait 1998', 'Choose a side, and then one of these ten.', [('From the American carriers', '', [
        ('jet-f18', 'F/A-18C Hornet', 'Does everything, and forgives a lot. The best aircraft to start with.', 'Sidewinder, AIM-120, Maverick, HARM, Harpoon, laser bombs, bombs, rockets, cannon'),
        ('jet-f14', 'F-14B Tomcat', 'Swings its wings and shoots further than anyone. A radar officer sits behind you and talks to you.', 'Up to six Phoenix, Sidewinder, Sparrow, laser bombs, bombs, cannon'),
        ('jet-a6', 'A-6E Intruder', 'A night bomber with no gun and no afterburner. Your bombardier finds the target.', 'Up to 24 bombs, laser bombs, HARM, Harpoon')]),
    ("From Taiwan's airfields", '', [
        ('jet-f104', 'F-104G Starfighter', 'Tiny wings, and hardly anything outruns it. Dive in, shoot, and leave.', 'Sidewinder, bombs, rockets, cannon'),
        ('jet-f16', 'F-16C', 'Small, light and quick to turn. Fights in the air and hits the ground well.', 'Sidewinder, AIM-120, Maverick, HARM, laser bombs, bombs, rockets, cannon'),
        ('jet-f15', 'F-15C Eagle', 'Strong engines and a strong radar, made only to win in the air.', 'Up to eight missiles, Sidewinder and AIM-120, cannon')]),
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
    ('Free flight only', 'These four wait for campaigns of their own. Until then you can take them up in Free flight, over any map.', [('', '', [
        ('jet-jf17', 'JF-17', 'A light fighter with modern screens and guided weapons.', 'PL-5, SD-10, laser bombs, anti-radar and anti-ship missiles, cannon'),
        ('jet-mig19', 'MiG-19P', 'The radar version. Climbs well and hits hard with two cannons.', 'Heat missiles, bombs, rockets, cannon'),
        ('jet-mig23', 'MiG-23', 'Swings its wings back and runs. Hit once and leave.', 'R-60, R-24, bombs, rockets, cannon'),
        ('jet-mig31', 'MiG-31', 'Huge, very fast, and made to shoot from far away. A weapons officer sits behind you.', 'Four R-33, R-40, R-60, cannon')])])]
# the cockpit that goes with each outside picture, where it is not the same name with pit- in front
PITS = {'jet-f18': '44', 'jet-f104': '40', 'jet-j11': '78', 'jet-mig21': '79'}
def index():
    shots = [('city-taipei', 'Over Taipei in 1998'), ('knee', 'The kneeboard: your route, the course and the time to go'), ('crater', 'A bombed runway, until the gangs have filled it'), ('city-hanoi', 'The opera house in Hanoi, 1972'), ('city-paris', 'Notre-Dame and the roofs of Paris'), ('city-london', 'Westminster in 1944'), ('city-mont', 'Mont Saint-Michel'), ('chan-raid', 'Lancasters with their bomb doors open'), ('chan-stuka', 'Stukas on their way to a convoy'), ('chan-balloon', 'Barrage balloons over London'), ('chan-radar', 'A radar station near Dover'), ('chan-fort', 'Fortresses on their way to France'), ('chan-bocage', 'A Spitfire IX over the hedgerows of Normandy'), ('chan-bridge', 'A bridge over the Seine'), ('pac-low', 'A Corsair along the shore near Rabaul'), ('pac-dive', 'A steep dive on a transport'), ('pac-torpedo', 'A torpedo run under fire'), ('pac-chart', 'Where am I? The chart of 1943, with your own guess in pencil'), ('pac-rescue', 'The flying boat comes for a pilot in the water'), ('nam-bridge', 'Over the bridge at Thanh Hoa'), ('nam-rescue', 'Covering a rescue in the A Shau valley'), ('nam-escort', 'B-52s on their way north'), ('25', 'Parked on the carrier, waiting for a catapult'), ('deck', 'The deck crew at work'), ('09', 'On approach to the carrier'), ('10', 'Behind the tanker with the probe out'), ('20', 'Night vision goggles over the front'), ('liaoning', "The Liaoning, China's carrier"), ('field', 'An airfield with its crews and neighbours'), ('awacs', 'A radar aircraft behind the front'),
        ('missile', 'A missile is coming: which side, how long, what to do'), ('86', 'Marked targets at the front'), ('90', 'The same war from the other side'), ('37', 'The ready room map, where you choose a task'), ('wing-arms', 'Choosing what each wingman carries'), ('56', 'Ejecting'), ('mates', 'Friends on a server, marked in green'), ('59', 'Under the parachute')]
    write('index.html', 'PixCS, Pixel Combat Simulator', 'A free pixel-art combat flight simulator for Windows and Linux. Fifty-four aircraft and six campaigns, from the Battle of Britain to the Taiwan Strait of 1998, on either side, alone or with others.', f'''
<section class="hero" style="padding:0"><video muted loop playsinline poster="img/flyby.webp" aria-label="Scenes from the wars over the Channel, the Solomons, Vietnam and Taiwan: fly-pasts, cockpits, a dive on a ship, a bridge attack and a dogfight"><source src="flyby.mp4" type="video/mp4"></video>
<div><h1>{px('PixCS')}</h1><p>A combat flight simulator in pixels. Start the engines on an airfield in Kent, an island strip in the Solomons or a carrier in the Gulf of Tonkin, and fly in a war that carries on without you.</p>
<a class="go" href="download.html">Download PixCS {V}</a><a class="go quiet" href="setup.html">How to install it</a><button class="still" hidden></button></div></section>
<section class="craft">{big('44', 'F/A-18C cockpit at dusk', eager=True)}<div class="plate"><div><h2>{px('Your own cockpit')}</h2>
<p>Every aircraft has its own cockpit, drawn from the real one, and its own way of flying. The switches work with the mouse or a key. Look round with the mouse, over your shoulder too.</p></div><div><p>Fly with the keyboard, a game pad, a joystick or a full HOTAS with pedals, and set every axis and button as you like.</p><p>Two-seaters come with a crew member who watches the radar, warns you and answers your questions.</p><p><a href="manual.html">Read the flight manual</a></p></div></div></section>
<section class="paint" id="aircraft"><a class="door" href="hangar.html"><img src="{pic('field')[0]}" width="{pic('field')[1][0]}" height="{pic('field')[1][1]}" alt="" loading="lazy"><span><strong>{px('Aircraft Hangar')}</strong><span>Fifty-four aircraft, each with its own cockpit and its own way of flying. See which ones fly in which campaign.</span><b>Open the hangar</b></span></a></section>
<section class="sea"><div class="two"><div><h2>{px('The war runs in real time')}</h2><p>The Channel in 1940 and 1944, the Solomons in 1943, Vietnam in 1966 and 1972, or Taiwan in 1998. Trucks drive to the front, ships cross the water and both air forces send patrols, strikes and bombers of their own, whether you are in the air or in the ready room. What you destroy stays destroyed. Alone, you can make time run faster.</p>
<p>Controllers watch the sky and warn you. Transports carry supplies between the airfields. On the ground and on the carriers, crews guide you out and back in.</p>
<p>Pick a task from the board in the ready room, click on the map and set your own, or take no orders at all: choose your weapons and your base, go out and hit what you find. It all counts for the war.</p><p> The sun rises and sets, and the weather changes over hours.</p><p>All four maps are full size, with air bases and carriers to fly from.</p><p><a href="campaigns.html">Read about the campaigns</a></p></div>{big('37', 'The ready room map with the front and the tasks')}</div></section>
<section><h2>{px('Pictures from the game')}</h2><div class="shots">{''.join(big(n, a, True) for n, a in shots)}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Your phone in the cockpit')}</h2><p>The PixCS Companion app puts the switches, the moving map, the mission and the flight manual on an Android phone or tablet beside you. It finds the game on your home network by itself.</p><p><a href="setup.html#companion">Set up the companion app</a></p></div>
<div class="phones">{''.join(big(n, a) for n, a in (('app-phone-controls', 'Aircraft switches on a phone'), ('app-phone-manual', 'The flight manual on a phone'), ('app-tablet', 'Map and controls side by side on a tablet')))}</div></div></section>
<section><div class="two"><div><h2>{px('One war, up to 24 pilots')}</h2><p>Run the PixCS server at home and your friends can join the same war on either side, leave, and find it further along next time. You control it from a web page: weather, time of day, scenario, passwords and who may stay.</p><p><a href="setup.html#server">Set up a server</a></p><p>Up to twelve pilots fly for each side. Your friends are marked in green, with their names, on the glass and on every map.</p></div>{big('75', 'Joining a server from the game')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Your wingmen, your choice')}</h2><p>Take none, one, two or three wingmen, in every war and on a server. Give each of them their own weapons: one with missiles to cover you, one with bombs, one with a torpedo. Call them on to a target and each picks the best thing they have for it.</p></div>{big('wing-arms', 'Choosing the weapons of a wingman')}</div></section>
<section class="sea"><h2>{px('Ready to fly?')}</h2><p>PixCS is free. It needs a 64-bit computer with Windows or Linux, and plays offline unless you join a server.</p><a class="go" href="download.html">Download PixCS {V}</a><a class="go quiet" href="{GIT}">See the code on GitHub</a></section>''')

def hangar():
    def plane(n, name, what, arms): return f'<article>{big(n, name)}{big(PITS.get(n, n.replace("jet-", "pit-")), name+" cockpit")}<h4>{esc(name)}</h4><p>{esc(what)}</p><p class="small">{esc(arms)}</p></article>'
    write('hangar.html', 'PixCS aircraft hangar', 'Every aircraft you can fly in PixCS, sorted by campaign, with its cockpit and its weapons.', head('Aircraft Hangar', 'Every aircraft you can fly, sorted by campaign. Click a picture to see it large.')
        + ''.join(f'<section{" class=paint" if i % 2 else ""}><h2>{px(war)}</h2><p>{esc(line)}</p>'+''.join((f'<h3>{esc(t)}</h3>' if t else '')+(f'<p>{esc(p)}</p>' if p else '')+f'<div class="hangar">{"".join(plane(*a) for a in v)}</div>' for t, p, v in groups)+'</section>' for i, (war, line, groups) in enumerate(HANGAR)))

def campaigns():
    ideas = [('1975', 'Arctic Circle', 'This one is next. The cold war turns hot in the far north. American carriers, with Canadian, Norwegian and Danish squadrons beside them and Sweden and Finland in between, against the bombers and interceptors of the Kola peninsula, over fjords, ice and the long polar night.', 'A-6, A-7, F-4E, F-104, MiG-21 and MiG-23, and new ones such as the F-14A, F-111, CF-101 Voodoo, CF-5, Draken, Viggen, MiG-25, Su-15 and Su-24', 'a map of northern Norway, the Kola and the Barents Sea, snow and ice, bomber raids, and more aircraft of the middle 1970s'),
        ('2027', 'Taiwan Strait', 'The same strait a generation later. Stealth fighters, long-range missiles and jamming on both sides, over the cities and bases you know from 1998.', 'F/A-18C, F-16C, J-11 and many new ones: F-22, all three F-35s, Super Hornet, Harrier II, F-16V, F-CK-1, Mirage 2000 and J-20, J-35, J-16, J-10C', 'stealth, vertical landings, Growlers that jam radars, helmet displays and the weapons of today'),
        ('Today', 'Arctic Circle', 'The far north again, with the aircraft of the present on both sides.', 'MiG-31, Su-33 and new ones such as the F-35A, F-15EX, CF-18, Typhoon, Gripen, Su-35S, Su-57 and Su-34', 'the map of 1975 with the bases and defences of today'),
        ('1991', 'Desert Storm', 'The first nights over Iraq and Kuwait. Long flights with tankers on the way and thick air defence at the end. The Corsair flies its last war.', 'F-15C, F-16C, F/A-18C, F-14B, A-6E, A-7E, MiG-29, MiG-23', 'a desert map, larger strike groups and the paint and weapons of 1991'),
        ('1950', 'Korea', 'The first war of the jets: Sabres and MiG-15s over the Yalu, and propeller aircraft in the valleys below.', 'F-86 Sabre, F9F Panther, F4U Corsair, A-1 Skyraider, MiG-15', 'a map of Korea and the first jets'),
        ('1958', 'Second Strait Crisis', 'The islands of Kinmen are under fire. Small jets with guns, early Sidewinders and no radar missiles, turning over a narrow strait.', 'MiG-19P, F-104G', 'an early Sabre and older opponents'),
        ('1986', 'Gulf of Sidra', 'Libya draws a line across the sea. Short, tense carrier flights against missile sites on the coast, with MiG-23s sent out to look.', 'F/A-18C, A-7E, A-6E, F-14B, MiG-23', 'a map of the Libyan coast'),
        ('1987', 'The Fulda Gap', 'Two armies on one German front, and hundreds of aircraft over it. The busiest sky of them all.', 'F-15C, F-16C, F-4E, MiG-29, MiG-23, MiG-21', 'a map of central Germany and armies on the move'),
        ('1995', 'Bosnia', 'Deliberate Force, flown from the Adriatic. Mountains, bad weather, small targets and strict rules about what may be hit.', 'F/A-18C, F-16C, F-15C, F-14B', 'a mountain map and rules of engagement'),
        ('2010s', 'Border patrol', 'An invented modern crisis in the high mountains, with long radar missiles and jammers on both sides.', 'JF-17, F-16C, MiG-29', 'a mountain map and newer air defence')]
    write('campaigns.html', 'PixCS campaigns', 'The six campaigns in PixCS, the Battle of Britain, Normandy 1944, Solomons 1943, Vietnam 1966 and 1972 and Taiwan 1998, and ideas for campaigns that may follow.', head('Campaigns', 'Six campaigns are in the game today. Each keeps its own war, so you can leave one and go on with another.')+f'''
<section><div class="two"><div><h2>{px('Battle of Britain 1940')}</h2><p>August 1940. The Luftwaffe tries to break Fighter Command, and barges gather in the French ports. Most of it is fought in the air: meet the raids before they reach the airfields, or bring your bombers there and back.</p>
<h3>Sea Lion</h3><p>If the RAF is worn down and enough barges are ready, the invasion comes. German troops land at Hythe, Pevensey and Brighton, and the war moves to the ground in front of London. Fly well for the RAF and it never happens. Fly well for Germany and it does.</p><h3>The RAF wins</h3><p>when the Luftwaffe is worn out, or when the autumn storms come and Fighter Command is still flying.</p></div>{big('chan-map', 'The map of the Battle of Britain in the ready room')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Radar and flak')}</h2><p>Nine radar stations watch the English coast. While they work, Sector tells you how many are coming, where to fly and how high. A station that is bombed goes silent, and leaves a gap for about a day.</p><p>Heavy guns stand round the ports, the airfields and London, under barrage balloons. They aim at whoever flies straight.</p></div>{big('chan-radar', 'A radar station on the cliffs near Dover')}</div></section>
<section><div class="two"><div><h2>{px('Normandy 1944')}</h2><p>D-Day, six in the morning, over the same map four years later. The Allies are ashore. Break the tanks in front of Saint-Lo, Caen and Lisieux, cut the bridges over the Seine, hunt columns and trains, guard the Fortresses, and open the road to Paris.</p>
<h3>Choose who you are</h3><p>The RAF flies the Spitfire IX, the Typhoon and the Mosquito, and the Americans the Mustang, the Thunderbolt and the Lightning, from England or from steel strips behind the beaches. Or fly for the Luftwaffe, few against many, and try to throw the landing back into the sea.</p></div>{big('chan-dday', 'The map of the Normandy campaign in the ready room')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Taiwan Strait 1998')}</h2><p>PLA forces hold three beachheads on the west coast. The American battle group stands off the east coast while the Marines prepare to land. Expect 40 to 50 flights.</p>
<h3>Choose who you are</h3><p>An American naval aviator flies the Hornet, the Tomcat or the Intruder from Kitty Hawk or Lincoln. A Taiwanese fighter pilot flies the Starfighter, the F-16 or the F-15, minutes from the front. Or fly for the PLA: the J-11, MiG-21 or MiG-29 from the coast of Fujian, or the Su-33 from the carrier Liaoning.</p><p>A few of these were not really there in 1998. In this war they are.</p></div>{big('37', 'The campaign map in the ready room')}</div></section>
<section><h2>{px('How it is won and lost')}</h2><p><b>Taiwan holds</b> when every beachhead is gone, or the Chinese regiment has no aircraft left.</p><p><b>Taiwan falls</b> when two cities fall, the American battle group is broken, or your squadron has no aircraft left.</p>
<p>Tasks come up as the war needs them: ground support, road columns, depots and airfields, missile launchers, ships, enemy fighters, and the defence of bases and the fleet. You can take up to three wingmen and choose their weapons.</p><p>Every war also has its own single missions, for both sides, from a landing on the carrier to a pilot rescue, and free flight over its whole map.</p></section>
<section class="paint"><div class="two"><div><h2>{px('Vietnam 1966')}</h2><p>Rolling Thunder. The North sends men and guns down the trail and over the demilitarised zone. Cut the bridges, hunt the trucks, bring back pilots who were shot down, and hold the line at Quang Tri, Dong Ha and Hue.</p>
<h3>Choose who you are</h3><p>Navy attack pilots begin in the Skyraider and change to the Skyhawk on the fifth day, or fly the Intruder. The Air Force flies the Super Sabre, the Thunderchief, the Phantom and the Starfighter from land. Or defend Hanoi in a MiG-17 or an early MiG-21, led by controllers on the ground.</p><p>Flak is the great danger. It aims at whoever flies straight.</p></div>{big('nam-map', 'The Vietnam campaign map in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Vietnam 1972')}</h2><p>Linebacker, on the same map six years later. Laser bombs, a computing sight in the Corsair, better MiGs, and missiles nearly everywhere. Escort the B-52s, or stop them.</p><p>If you have fought the war of 1966 to its end, this one begins with what became of it.</p><p>Below 1,500 feet the SA-2 cannot reach you. The guns can.</p></div>{big('nam-pit', 'On the way north in 1972')}</div></section>
<section class="paint"><div class="two"><div><h2>{px('Solomons 1943')}</h2><p>December 1943. The Marines hold a beach on Bougainville, and Rabaul lies two hundred miles beyond. Hunt barges, sink convoys, bomb airfields, escort Mitchells and guard the carriers, over a map that runs from Rabaul to Guadalcanal.</p>
<h3>Choose who you are</h3><p>Marines fly the Corsair from the island strips, and the Army flies the Lightning. The Navy flies Hellcats, Wildcats, dive bombers and torpedo bombers from Bunker Hill and Essex. Or fly the Zero, the Val and the Kate for Japan.</p><p>The fight for Torokina is as it was. The battles for the Treasury Islands and Choiseul Bay are made up.</p></div>{big('pac-map', 'The Solomons campaign map in the ready room')}</div></section>
<section><div class="two"><div><h2>{px('Find your own way')}</h2><p>There is no moving map in the wars of the forties. You have a compass, a clock and a paper chart. Every two minutes the pilot pencils in a dot where you should be by now, and the wind sees to it that you are not quite there.</p><p>Find an island you know, listen for the homing signal in Morse, or ask a tower for a steer. If that is too much, a switch in the settings shows your true place.</p></div>{big('pac-chart', 'The chart with the dotted line of your guess')}</div></section>
<section><h2>{px('What could come next')}</h2><p>The Arctic of 1975 comes next, then Taiwan in 2027 and the Arctic of today. The Gulf War and Korea are planned after them. The others are ideas, not promises. Most of the later aircraft are in the game already, and you can try them in Free flight. Nothing here has a date.</p>{''.join(f'<div class="war"><div class="year">{y}</div><div><h3>{t}</h3><p>{d}</p></div><div><p><b>You could fly:</b> {f}</p><p><b>It would need:</b> {n}</p></div></div>' for y, t, d, f, n in ideas)}</section>''')

def manual():
    src = (ROOT/'src/room.rs').read_text(); q = r'"((?:[^"\\]|\\.)*)"'; un = lambda s: s.replace('\\"', '"').replace('\\\\', '\\')
    pages = re.findall(rf'^    page\({q}, {q}, Fig::([\w()]+), {q}\),$', src, re.M); assert len(pages) == int(re.search(r'PAGES: \[Page; (\d+)\]', src)[1])
    row = next(l for l in src.split('\n') if 'Fig::Keys => {' in l); keys = [(un(a), un(b)) for a, b in re.findall(rf'\({q}, {q}\)', row[:row.index(']')+1])]
    view = (ROOT/'src/view.rs').read_text(); block = view[view.index('pub const CONTROLS'):view.index('pub fn controls(')]
    for a, b in re.findall(rf'KeyCode::\w+, {q}, {q}\)', block):
        if un(a) not in dict(keys) and not b.startswith('Weapon on row'): keys.append((un(a), un(b)))
    keys.append(('1 to 8', 'Weapon on that row')); assert len(keys) > 35
    alts = dict(Panel='Cockpit with its parts numbered', Hud='Head-up display', **{f'Cab{n}': f'{a} cockpit' for n, a in {1: 'F-104', 2: 'J-11', 3: 'MiG-21', 4: 'F-16', 5: 'F-14', 6: 'F-15', 7: 'MiG-29', 8: 'JF-17', 9: 'Su-33', 10: 'F-4', 13: 'A-6', 15: 'MiG-31', 17: 'F-105D', 18: 'F-100D', 19: 'A-1H', 20: 'F-4C', 21: 'A-6A', 22: 'MiG-21PF', 23: 'MiG-21MF', 24: 'MiG-19S', 25: 'MiG-17F', 26: 'F-104C', 27: 'F4U-1A', 28: 'F6F-3', 29: 'F4F-4', 30: 'SBD-5', 31: 'SB2C-1C', 32: 'TBF-1C', 33: 'P-38G', 34: 'A6M', 35: 'D3A', 36: 'B5N', 37: 'Spitfire I', 38: 'Hurricane I', 39: 'Blenheim IV', 40: 'Bf 109E', 41: 'Bf 110C', 42: 'Ju 87B', 43: 'Ju 88A', 44: 'Spitfire IX', 45: 'Typhoon IB', 46: 'Mosquito VI', 47: 'P-51D', 48: 'P-47D', 49: 'P-38J', 50: 'Bf 109G', 51: 'Fw 190A', 52: 'Fw 190F', 53: 'B-25D'}.items()}, Runway='Runway seen from above', Lights='Lights beside the runway: too high, right, too low', Circuit='The path round the airfield', Boat='The approach to the carrier', Basket='The probe and the basket', Stations='Weapon stations', Scope='Radar picture', Rwr='Radar warning display', Beam='Turning a missile to one side')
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

def setup():
    write('setup.html', 'Set up PixCS', 'Install PixCS on Windows or Linux, fly for the first time, connect the companion app and run a server.', head('Set-up', 'Install the game, make your first flight, then add the phone app or a server if you want them.')+f'''
<section id="windows"><h2>{px('Install on Windows')}</h2><p>You need a 64-bit PC with Windows 10 or 11.</p>
<ol><li><a href="download.html#game">Download the game</a>. It is one file and needs no installation. Keep it where you like.</li><li>Open it. Windows may say that it protected your PC, because the file has no paid signature. Choose <b>More info</b>, then <b>Run anyway</b>. To be sure the file is the right one, compare its checksum with the one on the download page.</li><li>If you switch on the phone link later, Windows asks about the network. Allow private networks.</li></ol>
<p>To update, replace the file with the newer one. Your campaign and settings are kept in <code>%APPDATA%\\pixcs</code>. To remove PixCS, delete the file and that folder.</p></section>
<section class="paint" id="game"><h2>{px('Install on Linux')}</h2><p>You need a 64-bit PC with Ubuntu 22.04, Linux Mint 21, Zorin OS 17, Debian 12 or newer. There is no Mac version.</p>
<ol><li><a href="download.html">Download the game</a>.</li><li>Open the file and choose Install. Or open a terminal and run this:</li></ol><pre>sudo apt install ~/Downloads/{FILES['game']}</pre>
<p>PixCS is then in your applications menu. To update, install the newer file the same way. Your campaign and settings are kept.</p><p>To remove it:</p><pre>sudo apt remove pixcs</pre>
<h3 id="snap">Or install the Snap</h3><p>The Snap is new and still being tested. Run these one after another. The word dangerous only means that the file comes from here and not from the Snap Store.</p><pre>sudo snap install mesa-2404</pre><pre>sudo snap install --dangerous ~/Downloads/{FILES['snap']}</pre><pre>sudo snap connect pixcs:gpu-2404 mesa-2404:gpu-2404</pre><pre>sudo snap connect pixcs:joystick</pre><p>The Snap keeps its own saved games. A Snap from this page does not update itself. The game tells you when there is a new one: install the next one the same way.</p></section>
<section id="first"><h2>{px('Your first flight')}</h2><ol><li>Choose Single missions, then First flight.</li><li>Press <b>/</b> and ask for taxi. Follow the yellow line. A little <b>Shift</b> rolls, <b>A</b> and <b>D</b> steer, <b>B</b> brakes.</li><li>On the runway, press <b>/</b> and ask for take-off.</li><li>Hold <b>Shift</b> until the power is full. At 145 knots in the Hornet, hold <b>S</b> gently. The game tells you the speed for each aircraft.</li><li>When you are climbing, press <b>G</b> to bring the wheels up.</li></ol>
<p>Press <b>F1</b> for the manual at any time. Alone, the flight waits while you read.</p><p><a href="manual.html#keys">All the keys</a>, <a href="manual.html#landing">how to land</a></p></section>
<section class="paint" id="companion"><h2>{px('Connect the companion app')}</h2><p>You need Android 7 or newer, on the same home network as the computer.</p>
<ol><li><a href="download.html">Download the app</a> on the phone and open the file. Android asks once if your browser may install apps. Allow it for this, and switch it off again afterwards if you like.</li><li>In the game, open Settings and switch on the phone link. A six-digit code appears.</li><li>Open PixCS Companion on the phone. It looks for the game by itself.</li><li>Type the code. The app remembers it.</li></ol>
<p>On an iPhone or another computer, type the address from the game's Settings into a web browser instead.</p></section>
<section id="server"><h2>{px('Run a server')}</h2><p>The server runs on any 64-bit Linux computer. Players need the same version of the game.</p>
<h3>Unpack it</h3><pre>tar xzf {FILES['server']} && cd pixcs-server</pre>
<h3>With Docker</h3><pre>docker compose up -d --build</pre>
<h3>On CasaOS</h3><p>Build the image in the unpacked folder first. Then open App Store, Custom Install, Import, and paste the contents of <code>casaos-app.yml</code>.</p><pre>sh casaos-redeploy.sh build</pre>
<h3>Without Docker</h3><pre>./pixcs-server</pre>
<h3>Open the admin page</h3><p>Go to <code>http://your-server:19981</code> in a browser. The admin password is made up at the first start. With Docker or CasaOS, this shows it:</p><pre>docker logs pixcs-server</pre>
<h3>Let friends in from outside</h3><p>First set a join password on the admin page. The simplest safe way in is a Cloudflare tunnel:</p><ol><li>Add a public hostname, such as <code>pixcs.example.com</code>.</li><li>Set the service to HTTP and the address to your server with port 19981, such as <code>192.168.1.20:19981</code>.</li><li>Give your friends the address <code>https://pixcs.example.com</code>. They choose Multiplayer in the game and type it there.</li></ol><p>Do not put a Cloudflare login or browser check in front of that name. The game cannot get past it.</p></section>
<section class="faq paint"><h2>{px('If something goes wrong')}</h2>
<h3>The app finds no game</h3><p>Check that the phone link is on in the game's Settings and that both are on the same network. A guest network often keeps devices apart. You can also type the address shown in the game.</p>
<h3>The game says the version is different</h3><p>The game and the server must have the same version. Install the same version on both. Which war you join is chosen on the server's admin page.</p>
<h3>Android will not update the app</h3><p>It only accepts an update from the same maker. If you have a copy from somewhere else, remove it and install the one from this site.</p>
<h3>Is my campaign saved?</h3><p>Yes, by itself. Choose Campaign to go on where you left it.</p></section>''')

def download():
    sha = lambda k: hashlib.sha256((ROOT/'dist'/FILES[k]).read_bytes()).hexdigest()
    def get(k, id, title, text, needs, button, more):
        return f'<div class="get" id="{id}"><div><h2>{px(title)}</h2>{link(k, button)}<p class="small">{size(k)}, version {V}</p></div><div><p>{text}</p><p><b>Needs:</b> {needs}</p><p>{more}</p><details><summary>Checksum (SHA-256)</summary><p class="small"><code>{sha(k)}</code></p></details></div></div>'
    write('download.html', 'Download PixCS', f'Download PixCS {V} for Windows and Linux, the companion app for Android and the multiplayer server.', head('Download', f'Version {V} of everything. The game is all you need to fly. The app and the server are extras.')+'<section>'
        + f'''<div class="get" id="game"><div><h2>{px('The game')}</h2><p>{link('windows', 'Download for Windows')}<br><span class="small">{size('windows')}, version {V}</span></p><p>{link('game', 'Download for Linux')}<br><span class="small">{size('game')}, version {V}</span></p><p>{link('snap', 'Snap for Linux', 'go quiet')}<br><span class="small">{size('snap')}, version {V}, new and still being tested</span></p></div><div><p>Thirty-seven aircraft, four campaigns, single missions, multiplayer and the manual, all in one file.</p>
<p><b>Windows needs:</b> a 64-bit PC with Windows 10 or 11. It may warn you the first time. <a href="setup.html#windows">How to start it</a></p><p><b>Linux needs:</b> a 64-bit PC with Ubuntu 22.04, Linux Mint 21, Zorin OS 17, Debian 12 or newer. <a href="setup.html#game">How to install it</a></p><p><b>The Snap</b> is the same game for systems with Snap, such as Ubuntu. If you are not sure, take the other Linux download. <a href="setup.html#snap">How to install the Snap</a></p>
<details><summary>Checksums (SHA-256)</summary><p class="small">Windows: <code>{sha('windows')}</code></p><p class="small">Linux: <code>{sha('game')}</code></p><p class="small">Snap: <code>{sha('snap')}</code></p></details></div></div>'''
        + get('app', 'app', 'Companion app', 'Switches, map, mission and manual on a phone or tablet beside the computer.', 'Android 7 or newer, and the game running on the same network', 'Download the app', '<a href="setup.html#companion">How to connect the app</a>')
        + get('server', 'server', 'Server', 'One lasting war for up to 24 pilots, twelve on each side, with a web page to control it.', 'a 64-bit Linux computer. Docker or CasaOS makes it easier', 'Download the server', '<a href="setup.html#server">How to run a server</a>')
        + f'''<div class="get" id="code"><div><h2>{px('The code')}</h2><a class="go" href="{GIT}">Open it on GitHub</a><p class="small">MIT licence</p></div><div><p>PixCS is open source. Read it, build it yourself, or change it.</p></div></div>
<div class="get" id="problem"><div><h2>{px('Report a problem')}</h2><a class="go" href="{GIT}/issues">Report it on GitHub</a><p class="small">Needs a free GitHub account</p></div><div><p>If you find a bug, an error, or anything that does not work, in the game, the app or the server, please tell us on GitHub. First see if somebody has reported it already. If not, choose New issue and write:</p><ul><li>the version, which is at the bottom left of the first screen</li><li>Windows or Linux, and the aircraft and campaign or mission</li><li>what you did, what happened, and what you expected</li></ul><p>A picture of the screen helps.</p></div></div></section>''')

def changes():
    """What each release brought, newest first. Add the next one at the top."""
    log = [('1.4.1', '25 December 2026', [('New', ['Cities on every map have real centres now: high-rise and shop streets in Taiwan, tiled old quarters and French villas in Vietnam, stores and bungalows in the Solomons, brick towns in England and stone boulevards in France.', 'More than 300 landmarks at their true size, near where they stand. London has Parliament, Tower Bridge, St Paul\'s and Buckingham Palace, with Windsor Castle up the river. Also the Eiffel Tower, Notre-Dame, Mont Saint-Michel, the cathedrals, the citadel of Hue, the opera in Hanoi and the towers of Taipei and Kaohsiung.', 'Dover has its white cliffs, its castle and its harbour.', 'The B-25D Mitchell, to fly in the Solomons.', 'Bombs leave craters in a runway, on both sides. Enough of them close the field, and gangs fill them one by one over the hours that follow. A closed field sends up no aircraft.', 'A kneeboard in every cockpit. Press M for a chart with your route, the course, the distance and the time to go.', 'Bomb bays that work, in the Blenheim, Ju 88, Mosquito, Avenger, Helldiver and Mitchell. Press F5 or use the lever, and open them before the run.', 'Heavy bombers fly raids of their own in every war: Lancasters, Halifaxes, Fortresses, Liberators, B-52s and H-6s.', 'Two new pages in the flight manual.']), ('Better', ['Only the jets with a weapons computer, from the F-14 to the Hornet and their rivals, have an air mode and a ground mode. In older aircraft Z is the gun and missile switch, X the bomb switch, and the sight follows your choice.', 'The master arm is on F6 now, since M is the kneeboard. Buttons you set on a stick still work.', 'In a campaign you take off from where you last landed. To move to another base, fly there.', 'Towns in 1940 and 1944 are blacked out at night.', 'Buildings are solid, so mind the spires.']), ('Mended', ['The Starfighter, the MiG-21, the propeller aircraft and other simple types stopped at a steep bank. They all roll right round now, and keep their bank while you pull.'])]),
        ('1.4.0', '25 December 2026', [('New', ['A map of the English Channel at full size, with southern England and northern France.', 'The Battle of Britain in 1940, for either side: raids to meet, bombers to bring home, radar stations, convoys and invasion barges. If the RAF is worn down, the invasion comes and the war goes on in England.', 'Normandy in 1944, for either side: D-Day and the push to Paris, with close support, bridges, rail yards, road columns, Fortresses to guard and steel strips behind the beaches.', 'Sixteen aircraft, each with its own cockpit: Spitfire I and IX, Hurricane, Blenheim, Typhoon, Mosquito, P-51D, P-47D, P-38J, Bf 109E and G, Bf 110, Ju 87, Ju 88, Fw 190A and F.', 'The early Merlin engines cut out below zero G. The Stuka has its siren and pulls itself out of the dive.', 'British radar and Sector control, which call out raids until their stations are bombed.', 'Heavy and light flak round ports, cities, airfields and bridges.', 'Twenty-nine single missions over the Channel, and Free flight, multiplayer and the companion app in both years.', 'Twenty-eight new pages in the flight manual.']),
        ('Better', ['The guns of propeller aircraft fire from where they stand, in the wings or the nose, and each has its own share of the ammunition.', 'Every aircraft shows its throttle in the cockpit, and a readout appears when you move it.'])]),
        ('1.3.0', '24 December 2026', [('New', ['A campaign over the Solomons in December 1943, from Rabaul to Guadalcanal, for either side, with single missions, Free flight, multiplayer and the companion app.', 'Ten aircraft: F4U-1A Corsair, P-38G Lightning, F6F-3 Hellcat, F4F-4 Wildcat, SBD-5 Dauntless, SB2C-1C Helldiver, TBF-1C Avenger, A6M Zero, D3A Val and B5N Kate, each with its own cockpit.', 'Torpedoes that run through the water when you drop them low and slow, dive bombing with brakes and a fixed sight, and gunners who guard your tail and read out the height.', 'Finding the way as in 1943: a compass, wind, a pencil line of dots where you think you are, and homing signals in Morse. A switch in the settings shows your true place.', 'Your own sortie, in every campaign and on a server: no orders, just your aircraft, your base and your weapons. Whatever you destroy counts for the war.', 'Take none, one, two or three wingmen in every war, and choose the weapons of each.', 'A new chapter in the flight manual.', 'PixCS is open source, on GitHub.']),
            ('Better', ['The war goes on while you sit in the ready room, and you can make time run faster there.', 'Flights of both sides take on missions of their own and move the war along, though less than you do.'])]),
        ('1.2.1', '24 December 2026', [('New', ['Six more single missions over Vietnam. For the South: troops in contact, a missile hunt, a B-52 escort and a pilot rescue. For the North: break the line and save the airfield. The war goes on round you while you fly them.', 'The page of single missions has a button for each map: Taiwan 1998, Vietnam 1966 and Vietnam 1972. Any aircraft can fly free over any of them.']), ('Better', ['When you change the map, you get an aircraft of that war, so its missions are open to you at once.'])]),
        ('1.2.0', '24 December 2026', [('New', ['Two campaigns over Vietnam: 1966, Rolling Thunder, and 1972, Linebacker. Each keeps its own war beside Taiwan, and 1972 begins with what became of 1966.', 'A full-size map from the Chinese border to Da Nang, with Laos, the Mekong and the Gulf of Tonkin.', 'Ten aircraft: A-1H Skyraider, F-100D, F-105D, F-4C, F-104C, A-6A, MiG-17F, MiG-19S, MiG-21PF and MiG-21MF, each with its own cockpit.', 'Tasks of that war: bridges, the trail, supply boats, pilot rescue with the Jolly Green, and escort for B-52s.', 'Flak that aims at whoever flies straight, and the SA-2.', 'Single missions, multiplayer servers and the companion app in all three wars. When you join a server, you join whichever war it is playing.', 'The game, the server and the companion app tell you when a new release is out. In the game you can switch that off under Settings.']),
            ('Better', ['The F-4E, A-4E and A-7E have the paint, the weapons and the displays of their time, and fly in the campaign now.', 'A new chapter in the flight manual.']), ('Fixed', ['Pilots who fly different aircraft from the same ship no longer start on the same parking place.'])]),
        ('1.1.1', '24 December 2026', [('Better', ['The enemy no longer flies the JF-17 in the campaign, the single missions or on a server. You can still fly it yourself in Free flight.'])]),
        ('1.1.0', '24 December 2026', [('New', ['Game pads, joysticks, throttles and pedals, several at once. Every axis and button can be set under Settings, Controllers.', 'Three aircraft for Free flight: MiG-23, MiG-31 with a weapons officer who talks to you, and A-7E Corsair II.', 'On a server the other pilots of your side are marked in green with their names, on the glass, on the maps and in the companion app.', 'A server takes twelve pilots for each side.', 'This list of changes.']),
            ('Better', ['All aircraft fly more smoothly. Rolls, rudder and air brakes build up instead of starting with a jolt, steering on the ground no longer jumps with speed, and the wings settle softly after touchdown.', 'The cockpit of the A-6E is a real side by side one, with the bombardier next to you.', 'The JF-17 is for Free flight only now. A campaign you already started in one goes on in a J-11.']),
            ('Mended', ['Runways and ground close to the aircraft no longer tear or show holes.'])]),
        ('1.0.0', '24 December 2026', [('New', ['Ten more aircraft: F-14B with a radar officer, F-16C, F-15C, A-6E with a bombardier, MiG-29, JF-17 and Su-33, and for Free flight F-4E, A-4E and MiG-19P.', "The Liaoning, China's carrier, with its ramp.", 'Deck and airfield crews at work, radar aircraft that warn you, and transports with supplies.', 'Missile warnings that say which side, how long and what to do.']),
            ('Better', ['Sharper graphics everywhere.', 'New cockpits and head-up displays for the J-11 and the MiG-21.', 'Smoother looking round.'])]),
        ('0.9.0', '24 December 2026', [('New', ['Fly for the PLA in the campaign, in Free flight and on a server, with the J-11 and the MiG-21.', 'A version for Windows.', 'More air missions flown by others during the campaign, and ground targets that are easier to see.'])]),
        ('0.8.0', '23 December 2026', [('New', ['Multiplayer: a server with one lasting war, and a web page to control it.'])]),
        ('0.6.0', '23 December 2026', [('New', ['The companion app for Android phones and tablets.'])])]
    write('changes.html', 'PixCS changes', f'What is new in PixCS {V} and in the versions before it.', head('Changes', 'What each version brought. Game and server must have the same version, so update them together.')+'<section>'+''.join(f'<div class="war" id="v{v.replace(".", "-")}"><div class="year">{v}</div><div><p>{d}</p>'+''.join(f'<h3>{t}</h3><ul>'+''.join(f'<li>{i}</li>' for i in l)+'</ul>' for t, l in parts)+'</div></div>' for v, d, parts in log)+'</section>'); assert log[0][0] == V

def check():
    """Every link and picture must lead somewhere, and nothing private may go out."""
    ids = {p.name: set(re.findall(r' id="([^"]+)"', p.read_text())) for p in SITE.glob('*.html')}; assert len(ids) == len(NAV)
    for p in SITE.glob('*.html'):
        t = p.read_text(); assert not re.search(r'192\.168\.(?!1\.20)|/home/|@', t), p
        for u in re.findall(r'(?:href|src|poster|data-big)="([^"]+)"', t):
            if u.startswith('data:') or u.startswith(GIT): continue
            f, _, i = u.partition('#'); assert (SITE/(f or p.name)).exists(), (p.name, u); assert not i or i in ids[f or p.name], (p.name, u)

if __name__ == '__main__':
    shutil.rmtree(SITE, ignore_errors=True); (SITE/'img').mkdir(parents=True); (SITE/'downloads').mkdir(); (SITE/'media').mkdir()
    for f in FILES.values(): shutil.copy2(ROOT/'dist'/f, SITE/'downloads')
    for f in HERE.glob('media/*oboto*'): shutil.copy2(f, SITE/'media')
    for f in ('style.css', 'site.js', 'media/flyby.mp4'): shutil.copy2(HERE/f, SITE)
    Image.open(HERE/'media/flyby.png').convert('RGB').save(SITE/'img/flyby.webp', quality=88); shutil.copy2(ROOT/'pkg/pixcs.png', SITE/'img/logo.png')
    (SITE/'version.txt').write_text(V+'\n')      # the game, the server and the app ask for this
    index(); hangar(); campaigns(); manual(); setup(); download(); changes(); check()
    out = ROOT/f'dist/pixcs-website-{V}.zip'
    with zipfile.ZipFile(out, 'w', zipfile.ZIP_DEFLATED) as z:
        for f in sorted(SITE.rglob('*')):
            if f.is_file(): z.write(f, f.relative_to(SITE))
    print(out.name, f'{out.stat().st_size/1e6:.1f} MB,', len(ids := list(SITE.rglob('*.*'))), 'files, links checked')

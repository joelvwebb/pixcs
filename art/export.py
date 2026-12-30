"""Writes what the game draws and plays into assets/: python export.py, or with the names of the cockpit pictures to draw again, or `models` for none of them, or `models` and the names of the only models to build again."""
import json, math, os, sys, wave
from multiprocessing import Pool
import numpy as np
from PIL import Image, ImageDraw
import hornet, jets, f18, f104, red, ground, fleet, support, early, polar, pacific, channel, london, rails, cities, bombers, late, watchers, patrol, modern, today, korea, gulf, midway, falk, nippon, steppe, siege, sinai, rotors, cabs, paint
import pit
from render import R
import font
OUT = os.path.dirname(os.path.abspath(__file__))+'/../assets/'
def airliner():
    j = jets.Jet(1, 'gull', 'belly'); j.body([(-20, .5, 1), (-12, 1.7, .3), (10, 1.9, 0), (17, 1.5, -.2), (20.5, .5, -.5)]).wing(1.6, 20, 7, -3, -7, -10, -.8, 1.5, th=.4).fin(-14, -19, -19, -22, 1.5, 7.5, tip='royal').wing(.8, 6.5, -15, -19, -19.5, -22, 1)
    for y in (7, 13): j.tube(4-y*.55, 8.5-y*.55, y, -2, 1.1, 'silver')
    j.box((17, -1.1, .4), (19.2, 1.1, .9), 'canopy'); return j.m
def badger():                                 # the H-6 bomber
    j = jets.Jet(1, 'gull', 'belly'); j.body([(-17, .4, .6), (-10, 1.1, .2), (4, 1.3, 0), (13, 1.2, 0), (16.5, .7, -.1), (17.5, .2, -.2)]).wing(1.3, 16.5, 5, -2, -7.5, -10.5, .3, -.6, th=.3).fin(-10.5, -16, -16, -18.5, 1, 6.5).wing(.6, 5.8, -13, -16.5, -17, -19, .9)
    for k in (1, -1): j.tube(-5, 11, k*1.7, .1, .85, 'gull')
    j.box((13.2, -.8, .7), (15.6, .8, 1.35), 'canopy'); return j.m
def faces(m):
    """Flat faces only: thick rods become square bars and balls become eight-sided gems."""
    skin = {'upper', 'lower', 'flank', 'flankdk', 'flankdn', 'gull', 'belly', 'ghost', 'silver', 'radome', 'dielec', 'store', 'viper', 'viperdn', 'cat', 'eagle', 'eagledn', 'fulcrum', 'fulcrumdn', 'thunder', 'sea33', 'sea33dn', 'seatan', 'seagreen', 'seadark', 'snowy', 'dove', 'lizard', 'amcgrey', 'airlift', 'nvgreen', 'nvdark', 'night', 'gulldk', 'seablue', 'midblue', 'navywhite', 'drab', 'armygrey', 'ijngreen', 'ijngrey', 'darkearth', 'darkgreen', 'skyduck', 'oceangrey', 'medsea', 'rlm71', 'rlm02', 'rlm65', 'rlm70', 'rlm74', 'rlm75', 'rlm76', 'yellownose', 'rlm81', 'rlm82', 'ballsilver', 'raptor', 'raptordk', 'light2', 'light2dn', 'rhino', 'rhinodn', 'ching', 'mirageup', 'miragedn', 'harrier', 'seaharr', 'dragon', 'dragondn', 'firebird', 'typhoongrey', 'rafalegrey', 'gripengrey', 'tonka', 'felon', 'felondn', 'felondk', 'strikegrey', 'flanker35', 'flank34', 'flank34dn', 'j16grey', 'j15grey', 'kiwi'}
    newer = set('cobragrey seagrey hazegrey hawkgreen hawkgrey sovgreen sovcamo sovblue rusgreen rusblue plagreen rngreen rnblue sandtan armyod armyodlow sabre pvosilver norgesilver nkgreen nkblue nightblk deckblue suesky suegrey navygloss navynight n1green n1metal kiolive kigrey palegrey foxgrey light2dk voodoo koryo koryolow low35 low36 swedeblue swedegreen swededark swedetan frogsky frogsand frogleaf hoggreen hogdark hoggrey stealth tile iraqsand iraqbrown iraqsky jafsand gr3green gr3grey argtan arggreen argsky armada blue42 grey42 ijnlight amtgreen amtblack amtbrown amtblue amtgrey amtdark maltablue azure eightsea rlm79 rlm78 nocciola oliva grigio isrsand isrgreen isrbrown isrblue nilsand nilgreen nilblue airgrey airlight flapwhite'.split())      # skins too, but Classic graphics leave them plain
    out = []; three = lambda q: [round(float(v), 3) for v in q]
    add = lambda mat, p, tex=None, c=None: out.append(dict(m=mat, p=[three(q) for q in p]) | ({'t': t} if (t := tex or ('skin' if mat in skin else 'skin2' if mat in newer else 'canopy' if mat == 'canopy' else '')) else {}) | ({'c': three(c)} if c else {}))
    for q in m.p:
        if q[0] == 'p': add(q[3], q[1], q[4])
        elif q[0] == 't': add(q[2], q[1], 'leaf', q[3])
        elif q[0] == 's' and q[2] > .15:
            c, r = q[1], q[2]; ring = [c+r*np.array(d) for d in ((1, 0, 0), (0, 1, 0), (-1, 0, 0), (0, -1, 0))]
            for i in range(4): add(q[3], [ring[i], ring[(i+1) % 4], c+[0, 0, r]])
        elif q[0] == 'c' and q[3] >= .1:
            a, b, r = q[1], q[2], q[3]; ring = [np.array(d)*r for d in ((0, 1, 1), (0, -1, 1), (0, -1, -1), (0, 1, -1))]; [add(q[4], [a+ring[i], b+ring[i], b+ring[(i+1) % 4], a+ring[(i+1) % 4]]) for i in range(4)]; add(q[4], [a+k for k in ring])
    return out
MODELS = dict(tanker=airliner, badger=badger)
def picture(a):
    if a[0][:4] == 'cab_': im, d = cabs.make(a[0][4:]); im.save(OUT+a[0]+'.png'); return a[0][4:], d
    im = a[1](); [i.save(OUT+n+'.png') for n, i in (im if isinstance(im, dict) else {a[0]: im}).items()]
ALL = {}
def keep(name, what):
    """Written beside the old file first, so that an export that is stopped halfway leaves it whole."""
    with open(OUT+name+'.new', 'w') as f: json.dump(what, f, separators=(',', ':'))
    os.replace(OUT+name+'.new', OUT+name)
def plain(k): return k, faces(ALL[k]())
def tone(name, secs, f):
    t = np.arange(int(22050*secs))/22050; w = wave.open(OUT+name, 'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(22050); w.writeframes((f(t)*9000).astype('<i2').tobytes()); w.close()
if __name__ == '__main__':
    if not sys.argv[1:] or 'models' in sys.argv:
        names = [n for q in list(globals().values()) if hasattr(q, 'MODELS') for n in q.MODELS]; twice = {n for n in names if names.count(n) > 1} - {'temple', 'seaking'}; assert not twice, f'two models of one name, the later would replace the other: {twice}'
        ALL.update(bombers.fitted(MODELS | ground.MODELS | f18.MODELS | f104.MODELS | red.MODELS | fleet.MODELS | support.MODELS | early.MODELS | polar.MODELS | pacific.MODELS | channel.MODELS | london.MODELS | rails.MODELS | cities.MODELS | bombers.MODELS | late.MODELS | watchers.MODELS | modern.MODELS | today.MODELS | korea.MODELS | gulf.MODELS | midway.MODELS | falk.MODELS | nippon.MODELS | steppe.MODELS | siege.MODELS | sinai.MODELS | rotors.MODELS | patrol.MODELS, sys.argv[2:]))
        some = [a for a in sys.argv[1:] if a in ALL]; m = {k: v for k, v in json.load(open(OUT+'models.json'))['models'].items() } if some else {}
        with Pool(3) as p: fresh = dict(p.map(plain, some or ALL, 4)); m |= dict(zip(fresh, p.map(paint.press, fresh.values(), 4)))
        old = json.load(open(OUT+'paints.json')); coats = paint.sheet(m, {(c['body'], c['unit']): c for c in old if some and not {c['body'], *c['parts']} & set(some)}); used = {f['m'] for v in m.values() for f in v} | {f['m'] for q in coats for v in q['parts'].values() for f in v['new']} | {c for q in coats for c in q['swap'].values()}; keep('paints.json', coats)
        keep('models.json', dict(ramps={k: np.round(R[k]).astype(int).tolist() for k in sorted(used)}, models=m))
    font.sheet(OUT); pics = dict(cockpit=hornet.draw, pilot=pit.pilot, **{'cab_'+n: None for n in cabs.SKIN}); want = [a for a in sys.argv[1:] if a in pics] if sys.argv[1:] else pics
    with Pool(3) as p: new = dict(d for d in p.map(picture, [(k, pics[k]) for k in want], 1) if d)
    if new: old = json.load(open(OUT+'cabs.json')) if os.path.exists(OUT+'cabs.json') else []; old = {o['id']: o for o in old if o and 'id' in o} | {n: dict(new[n], id=n) for n in cabs.SKIN if n in new}; keep('cabs.json', [old[n] for n in cabs.SKIN])      # the places of everything that moves, in the order of sim::AIR from the F-16 on
    tau = 2*math.pi; tone('siren.wav', 1, lambda t: (np.sign(np.sin(tau*420*t))*.35+np.sin(tau*840*t)*.3+np.sin(tau*1260*t)*.2)*(.8+.2*np.sin(tau*13*t))); tone('growl.wav', 1, lambda t: np.sign(np.sin(tau*110*t))*.35+np.sin(tau*660*t)*.4); tone('dot.wav', .1, lambda t: np.sin(tau*1020*t)*np.minimum(1, np.minimum(t, .1-t)*200)*.8); tone('dash.wav', .3, lambda t: np.sin(tau*1020*t)*np.minimum(1, np.minimum(t, .3-t)*200)*.8); tone('ping.wav', 1.4, lambda t: np.sin(tau*1180*t)*np.exp(-t*3.2)*np.minimum(1, t*120)*.7+np.sin(tau*1180*(t-.55))*np.exp(-np.abs(t-.55)*7)*(t > .55)*.16); tone('warn.wav', .5, lambda t: np.sin(tau*1400*t)*(t % .125 < .07)*.8)
    big = Image.new('RGBA', (64, 64), (0, 0, 0, 0)); g = ImageDraw.Draw(big); g.ellipse((2, 2, 61, 61), fill=(20, 22, 30, 255)); g.ellipse((5, 5, 58, 58), fill=(77, 124, 173, 255)); g.pieslice((5, 5, 58, 58), -15, 165, fill=(53, 89, 47, 255))
    for w, c in ((5, (20, 22, 30, 255)), (2, (142, 255, 150, 255))): g.line((14, 32, 25, 32, 32, 40, 39, 32, 50, 32), fill=c, width=w); g.line((32, 12, 32, 24), fill=c, width=w)
    big.resize((256, 256), 0).save(OUT+'../pkg/pixcs.png')

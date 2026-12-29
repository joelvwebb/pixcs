"""Ships and vehicles of the South Atlantic, 1982. Metres, bow along +x, +y to starboard, the water at z = 0. The two flight decks stand at 20 m with the ramps that deck.rs knows; lengths, islands and funnels are where they were."""
import math
from render import Model, ramp, add_ramps
from ground import cyl, prism, rect, hullform, mast, wheel, tracks
from pacific import dash, boats
from early import jolly
from polar import repaint
add_ramps(rngrey=ramp('2c343c', '58646e', '7f8c94', 'aeb9bd'), rndeck=ramp('23282a', '3b4346', '505a5c', '737e7e'), rfablack=ramp('16181c', '2a2e34', '3f454c', '626a72'), scorp=ramp('1c2216', '3a4428', '56613a', '7f8a58'), seaking=ramp('141c2a', '26364c', '3a4e68', '5e7690'), buff=ramp('5a4420', '96743a', 'c49c56', 'e6c98a'))
Z = 20.
def ramped(m, half, start, up, rows, mat, side, lane=-6.):
    """A flight deck from (x, port, starboard) that rises to the bow, with its painted runway."""
    rise = lambda x: Z+up*min(max((x-start)/(half-start), 0), 1)**2; xs = sorted({r[0] for r in rows} | {-half+i*12 for i in range(int(2*half/12)+1)} | {start+i*(half-start)/7 for i in range(8)})
    def wide(x):
        for (a, l, r), (b, u, v) in zip(rows, rows[1:]):
            if a <= x <= b: t = (x-a)/(b-a); return l+(u-l)*t, r+(v-r)*t
        return rows[-1][1:]
    for a, b in zip(xs, xs[1:]):
        (l0, r0), (l1, r1) = wide(a), wide(b); m.poly([(a, -l0, rise(a)), (b, -l1, rise(b)), (b, r1, rise(b)), (a, r0, rise(a))], mat, 'rib'); [m.poly([(a, p, rise(a)), (b, q, rise(b)), (b, q, rise(b)-1.6), (a, p, rise(a)-1.6)], side) for p, q in ((-l0, -l1), (r0, r1))]
    for x in (-half, half): l, r = wide(x); m.poly([(x, -l, rise(x)), (x, r, rise(x)), (x, r, rise(x)-1.6), (x, -l, rise(x)-1.6)], side)
    line = lambda x0, x1, y0, y1, c='linewhite': [m.poly([(a, y0, rise(a)+.05), (b, y0, rise(b)+.05), (b, y1, rise(b)+.05), (a, y1, rise(a)+.05)], c) for a, b in ((x0+(x1-x0)*i/n, x0+(x1-x0)*(i+1)/n) for n in [max(1, int((x1-x0)/6))] for i in range(n))]
    line(6-half, half-1, lane-.25, lane+.25); [line(x, x+7, lane+s*5.6-.12, lane+s*5.6+.12) for x in range(int(8-half), int(half-14), 14) for s in (1, -1)]
    for i, x in enumerate(range(int(24-half), int(start-20), 26)): [line(x-.3, x+.3, lane-3, lane+3), line(x-5, x+5, lane+3.4, lane+3.8, 'lineyellow'), line(x-5, x+5, lane-3.8, lane-3.4, 'lineyellow')]
    return rise
def radar(m, x, y, z, w, h, mat='rfablack'): m.box((x-.2, y-w/2, z), (x+.2, y+w/2, z+h), mat, 'rib'); cyl(m, (x, y, z-1.6), (x, y, z), .22, mat, n=6)
def dome(m, x, y, z, r, mat='white'): cyl(m, (x, y, z-r), (x, y, z), r*.86, mat, n=10, r2=r); cyl(m, (x, y, z), (x, y, z+r*.8), r, mat, n=10, r2=r*.45)
def hermes():
    """R12: an old light fleet carrier of 1944 with a huge funnel on her island, rust along the sides and a ramp on the bow."""
    M = 'rngrey'; m = Model(); hullform(m, 226, 14.5, 12, M, 1.2, 3, .82); m.box((-104, -14.2, 12), (70, 14.2, Z-1.6), M, 'ports'); prism(m, [(70, -14.2), (100, -6), (100, 6), (70, 14.2)], [(70, -14.2), (109, -10), (109, 10), (70, 14.2)], 12, Z-1.4, M, 'plate')
    ramped(m, 113, 75, 4., [(-113, 14, 15), (-96, 17, 21), (-40, 21, 21), (28, 21, 21), (60, 17, 17), (113, 12, 9)], 'rndeck', M); b = lambda x0, x1, y0, y1, z0, z1, t='ports', c=M: m.box((x0, y0, Z+z0), (x1, y1, Z+z1), c, t)
    b(-30, 30, 14.6, 20.8, -3, 4.2); b(-24, 27, 14.8, 20.6, 4.2, 7.6); b(8, 26, 14.4, 21, 7.6, 10.8, 'bridge'); b(12, 23, 15, 20.4, 10.8, 13); prism(m, [(-16, 14.8), (2, 14.8), (2, 20.6), (-16, 20.6)], [(-14, 15.6), (-1, 15.6), (-1, 19.8), (-14, 19.8)], Z+7.6, Z+16.5, M, 'plate'); b(-13.6, -1.4, 15.8, 19.6, 16.5, 17.3, 'rib', 'rfablack')
    n = len(m.p); mast(m, 5, Z+10, 18, 1.8, M); m.p[n:] = [(q[0], q[1]+[0, 17.7, 0], *q[2:]) for q in m.p[n:]]; radar(m, 5, 17.7, Z+29.5, 9, 3); radar(m, 16, 17.7, Z+15, 6, 2); dome(m, -20, 17.7, Z+9.6, 1.5); dome(m, 24, 17.7, Z+12.4, 1.2)
    [m.box((x-6, k*17.2-2.4, 15.2), (x+6, k*17.2+2.4, 16), M) for x in (-84, 52) for k in (1, -1)]; [m.box((x-1, k*18-1, 16), (x+1, k*18+1, 18.4), 'white', 'panel') for x in (-84, 52) for k in (1, -1)]; boats(m, (-60, -48, -36), 16.6, 12, 'white'); [m.box((x-4, k*14.55-.1, 3.5), (x+3, k*14.55+.1, 9), 'rust', 'rib') for x, k in ((-70, 1), (-22, -1), (38, 1), (60, -1))]; return m
def invincible():
    """R05: new in 1980. A long island with two funnels and two white domes, Sea Dart on the bow, and the ramp beside it."""
    M = 'rngrey'; m = Model(); hullform(m, 206, 13.2, 11, M, 1.25, 3, .9); m.box((-98, -13, 11), (58, 13.6, Z-1.6), M, 'ports'); prism(m, [(58, -13), (90, -6), (90, 6), (58, 13.6)], [(58, -13), (99, -10.4), (99, 6), (58, 13.6)], 11, Z-1.5, M, 'plate')
    ramped(m, 104, 77, 1.7, [(-104, 13, 14), (-92, 15, 17), (62, 15, 17), (74, 14, 9), (104, 11.5, .5)], 'rndeck', M); b = lambda x0, x1, y0, y1, z0, z1, t='ports', c=M: m.box((x0, y0, Z+z0), (x1, y1, Z+z1), c, t)
    b(-34, 46, 9.4, 16.4, -1, 4); b(-32, 42, 9.6, 16.2, 4, 7.4); b(22, 40, 9.2, 16.6, 7.4, 10.6, 'bridge'); b(-2, 14, 9.8, 16, 7.4, 10)
    for x in (12, -22): prism(m, [(x-6, 10), (x+5, 10), (x+5, 15.8), (x-6, 15.8)], [(x-5, 11), (x+2.5, 11), (x+2.5, 14.8), (x-5, 14.8)], Z+7.4, Z+16, M, 'plate'); [cyl(m, (x-3.4+i*2.4, 12.9, Z+16), (x-4+i*2.4, 12.9, Z+17.6), .8, 'rfablack', n=8) for i in range(3)]
    for x in (30, -4): prism(m, [(x-1.8, 11), (x+1.8, 11), (x+1.8, 14.6), (x-1.8, 14.6)], [(x-.6, 12.2), (x+.6, 12.2), (x+.6, 13.4), (x-.6, 13.4)], Z+10, Z+24, M, 'plate')
    dome(m, 37, 12.9, Z+13, 2.2); dome(m, -31, 12.9, Z+9.8, 2.2); radar(m, 30, 12.9, Z+25.6, 6, 2.2); radar(m, -4, 12.9, Z+25.6, 9, 2.6)
    cyl(m, (86, 6.5, 13), (86, 6.5, 15.4), 1.2, M, n=8); [cyl(m, (83.6, 6.5+s*1.1, 16), (88, 6.5+s*1.1, 17.4), .24, 'white', n=6) for s in (1, -1)]; m.box((78, 2, 12.4), (97, 9, 13), 'rndeck', 'deck'); boats(m, (-70, -58), 15.2, 12, 'white'); return m
def type42():
    """The Sheffield class: one funnel, a big square radar over the bridge, Sea Dart behind the gun, a hangar aft."""
    M = 'rngrey'; m = Model(); s = hullform(m, 125, 7.1, 6, M, 1.3, 2, .9); prism(m, rect(42, 46.5, 1.7), rect(42.4, 45.4, 1.3), s(44), s(44)+2.6, M, 'panel'); cyl(m, (45, 0, s(44)+1.6), (51, 0, s(44)+2.3), .13, 'rfablack', n=6); m.box((27, -4.4, 6), (36, 4.4, 8.4), M, 'plate'); cyl(m, (32, 0, 8.4), (32, 0, 10.6), .8, M, n=8); [cyl(m, (30, k*1, 10.8), (34.4, k*1, 12.2), .22, 'white', n=6) for k in (1, -1)]
    m.box((6, -6.6, 6), (26, 6.6, 9.4), M, 'ports'); m.box((10, -6.2, 9.4), (25, 6.2, 12.4), M, 'bridge'); m.box((11, -4.6, 12.4), (22, 4.6, 14.6), M, 'ports'); prism(m, rect(13, 17, 2), rect(14, 16, .9), 14.6, 24, M, 'plate'); radar(m, 15, 0, 25.4, 8.6, 3.4); dome(m, 21, 0, 16.6, 1.5); m.box((-28, -5.6, 6), (6, 5.6, 9), M, 'ports')
    prism(m, rect(-12, -3, 3), rect(-11, -4.5, 2.5), 9, 16, M, 'plate'); m.box((-10.8, -2.3, 16), (-4.7, 2.3, 16.9), 'rfablack', 'rib'); prism(m, rect(-20, -17, 1.2), rect(-19, -18, .5), 9, 23, M, 'plate'); radar(m, -18.5, 0, 24, 5, 1.6); m.box((-42, -5.8, 6), (-28, 5.8, 11.4), M, 'plate'); m.box((-42.1, -4, 6), (-41.9, 4, 10.6), 'rfablack', 'rib'); dome(m, -33, 0, 13.2, 1.5); m.box((-60, -6, 6.02), (-43, 6, 6.1), 'rndeck', 'pad'); boats(m, (0,), 6.2, 9, 'white'); return m
def fearless():
    """The Fearless: an assault ship with a dock in her stern, two thin funnels that stand one behind the other on opposite sides, and landing craft along her flanks."""
    M = 'rngrey'; m = Model(); hullform(m, 158, 11.8, 9, M, 1.2, 2.4, 1.); m.box((-14, -11.4, 9), (44, 11.4, 13), M, 'ports'); m.box((-10, -10, 13), (40, 10, 16.6), M, 'ports'); m.box((22, -10.4, 16.6), (38, 10.4, 20), M, 'bridge'); m.box((24, -6, 20), (35, 6, 22.4), M, 'ports'); m.box((-77, -11, 9.02), (-15, 11, 9.1), 'rndeck', 'pad'); m.box((-79.2, -8, 1), (-78.8, 8, 8.4), 'rfablack', 'rib')
    [(prism(m, [(x-3, y-1.6), (x+3, y-1.6), (x+3, y+1.6), (x-3, y+1.6)], [(x-3, y-1.2), (x+1.4, y-1.2), (x+1.4, y+1.2), (x-3, y+1.2)], 16.6, 26, M, 'plate'), m.box((x-2.7, y-1, 26), (x+1.1, y+1, 26.8), 'rfablack')) for x, y in ((14, 7), (0, -7))]; mast(m, 27, 22.4, 16, 1.5, M); mast(m, 7, 16.6, 16, 1.4, M); radar(m, 27, 0, 40, 7, 2.6)
    [m.box((x-6, k*12-1.6, 10.6), (x+6, k*12+1.6, 12.8), 'rfablack', 'rib') for x in (28, 8) for k in (1, -1)]; return m
def galahad():
    """The Sir Lancelot class: landing ships with civil crews. A high bow with doors, a long low deck, everything else far aft under a buff funnel."""
    M = 'rngrey'; m = Model(); hullform(m, 126, 9, 7.6, M, 1.15, 2, 1.); m.box((-46, -8.6, 7.6), (-14, 8.6, 11), M, 'ports'); m.box((-42, -8, 11), (-16, 8, 14), M, 'ports'); m.box((-30, -8.4, 14), (-17, 8.4, 17), M, 'bridge'); m.box((-28, -5, 17), (-19, 5, 19), M, 'ports'); prism(m, rect(-42, -34, 3), rect(-41.4, -35.5, 2.6), 14, 21.5, 'buff', 'plate'); m.box((-41.2, -2.4, 21.5), (-35.7, 2.4, 22.5), 'rfablack'); mast(m, -23, 19, 12, 1.1, M); m.box((-62, -8, 7.62), (-47, 8, 7.7), 'rndeck', 'pad'); m.box((-12, -7, 7.62), (40, 7, 7.7), 'rust', 'board')
    for x in (-6, 18): cyl(m, (x, 0, 7.6), (x, 0, 19), .7, 'buff', n=8); cyl(m, (x, 0, 18), (x+16, 0, 13), .3, 'buff', n=6)
    [m.box((x-2.4, k*3.4-1.1, 7.7), (x+2.4, k*3.4+1.1, 10), 'scorp', 'board') for x in (6, 13, 27, 34) for k in (1, -1)]; boats(m, (-24, -36), 8.8, 12, 'scarlet'); return m
def coaster():
    """The small freighters that fed the garrison: a black hull, two holds with derricks, a white house over the stern."""
    m = Model(); hullform(m, 78, 6, 5, 'rfablack', 1.12, 2, .95); m.box((-34, -5.4, 5), (-18, 5.4, 8), 'white', 'ports'); m.box((-31, -5, 8), (-19, 5, 10.6), 'white', 'bridge'); prism(m, rect(-31, -27, 1.6), rect(-30.6, -27.4, 1.4), 10.6, 15, 'buff', 'plate'); m.box((-30.4, -1.3, 15), (-27.6, 1.3, 15.6), 'rfablack'); [m.box((x-8, -4, 5), (x+8, 4, 6.4), 'rust', 'board') for x in (-6, 14)]
    for x in (4, 25): cyl(m, (x, 0, 5), (x, 0, 17), .35, 'buff', n=7); [cyl(m, (x, 0, 7), (x+d, 0, 14), .18, 'buff', n=5) for d in (-10, 9)]
    return m
def scorpion():
    """The Scorpion: eight tons of aluminium that did not sink into the peat."""
    m = Model(); M = 'scorp'; tracks(m, -2.3, 2.3, .95, .44, .95, 5, M); prism(m, rect(-2.25, 1.7, .9), rect(-2.25, .7, .85), .55, 1.35, M, 'camo'); m.poly([(1.7, -.9, .55), (2.2, -.9, .75), (2.2, .9, .75), (1.7, .9, .55)], M); m.poly([(2.2, -.9, .75), (2.2, .9, .75), (.7, .85, 1.35), (.7, -.85, 1.35)], M, 'camo'); prism(m, [(-1.5, -.7), (.2, -.8), (.7, -.4), (.7, .4), (.2, .8), (-1.5, .7)], [(-1.4, -.55), (.0, -.6), (.4, -.3), (.4, .3), (.0, .6), (-1.4, .55)], 1.36, 2.0, M, 'camo'); cyl(m, (.5, 0, 1.68), (2.5, 0, 1.74), .07, M, n=7); m.box((-2.4, -.6, 1.36), (-1.6, .6, 1.8), 'khaki', 'bags'); cyl(m, (-1.2, .5, 2), (-1.4, .5, 4), .025, 'black', n=3); return m
def panhard():
    """The AML-90 of the Argentine cavalry: four wheels and a gun that looks too big for it."""
    m = Model(); M = 'arggreen'; [wheel(m, x, s*.92, .52, .3) for x in (-1.25, 1.25) for s in (1, -1)]; prism(m, rect(-1.8, 1.8, .8), rect(-1.5, 1.1, .7), .55, 1.35, M, 'camo'); prism(m, [(-.8, -.65), (.5, -.65), (.8, -.3), (.8, .3), (.5, .65), (-.8, .65)], [(-.7, -.5), (.3, -.5), (.5, -.25), (.5, .25), (.3, .5), (-.7, .5)], 1.35, 1.95, M, 'camo'); cyl(m, (.6, 0, 1.65), (3.1, 0, 1.72), .07, M, n=7); cyl(m, (3.1, 0, 1.72), (3.3, 0, 1.73), .11, 'black', n=7); cyl(m, (-.6, .3, 1.95), (-.7, .3, 3.6), .025, 'black', n=3); return m
def rapier():
    """Four missiles on a turntable, the round dome between them, and the man with the sight a few steps away."""
    m = Model(); M = 'scorp'; m.box((-1.4, -.8, .4), (1.4, .8, .7), M, 'panel'); [wheel(m, 0, s*1.0, .42) for s in (1, -1)]; [cyl(m, (0, 0, .4), (math.cos(t)*2.2, math.sin(t)*2.2, .08), .08, M, n=5) for t in (.8, 2.4, 3.9, 5.5)]; cyl(m, (0, 0, .7), (0, 0, 2.1), .62, M, n=10); cyl(m, (0, 0, 2.1), (0, 0, 2.7), .62, M, n=10, r2=.25)
    for s in (1, -1):
        for h in (1.25, 1.85): f = lambda x: (x*.94, s*1.05, h+x*.34); cyl(m, f(-1.1), f(.9), .085, 'white', n=6); cyl(m, f(.9), f(1.25), .085, 'scarlet', n=6, r2=.01)
        m.box((-.4, min(s*.6, s*1.1), 1.5), (.3, max(s*.6, s*1.1), 1.62), M)
    m.box((-5.3, 1.2, 0), (-4.7, 1.8, 1.5), M, 'panel'); [m.box((math.cos(t)*3.4-.7, math.sin(t)*3.4-.7, 0), (math.cos(t)*3.4+.7, math.sin(t)*3.4+.7, .7), 'khaki', 'bags') for t in (.5, -.5, 1.6, -1.6)]; return m
def roland():
    """The Roland of Stanley airfield, in its shelter: a drum with a search radar on top and a tube on either arm."""
    m = Model(); M = 'arggreen'; m.box((-3.2, -1.25, 0), (3.2, 1.25, 2.1), M, 'panel'); cyl(m, (.6, 0, 2.1), (.6, 0, 3.3), .95, M, 'panel', n=12); m.box((1.3, -.4, 2.5), (1.8, .4, 3.2), 'black'); m.box((.4, -1.1, 3.6), (.8, 1.1, 4.1), M, 'rib'); cyl(m, (.6, 0, 3.3), (.6, 0, 3.7), .14, M, n=6)
    for s in (1, -1): cyl(m, (-.8, s*1.45, 3.05), (1.9, s*1.45, 3.35), .17, 'khaki', n=8); m.box((.3, min(s*.9, s*1.4), 2.9), (.8, max(s*.9, s*1.4), 3.1), M)
    [m.box((x-.7, k*2.1-.6, 0), (x+.7, k*2.1+.6, .9), 'khaki', 'bags') for x in (-2.4, -.9, .6, 2.1) for k in (1, -1)]; return m
def seaking():
    """The Sea King that fetches pilots out of the water: the boat hull of the Jolly Green Giant in the dark blue of the Navy."""
    return repaint(jolly, {k: 'seaking' for k in ('seatan', 'seagreen', 'seadark', 'snowy')}, ('starblue', 'linewhite'))
MODELS = dict(hermes=hermes, invincible=invincible, type42=type42, fearless=fearless, galahad=galahad, coaster=coaster, scorpion=scorpion, panhard=panhard, rapier=rapier, roland=roland, seaking=seaking)

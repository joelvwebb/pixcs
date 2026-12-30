"""Radar aircraft, transports, the people and carts that serve aircraft, and the Liaoning. Metres; aircraft and people look along +x, +y is right."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, star, wheel, leg
from red import pla, body
from ground import cyl, prism, rect, mast, gun
flat = lambda c: ramp(c, c)
add_ramps(lizard=ramp('20281f', '3d4a38', '63705a', '949c80'), amcgrey=ramp('363d45', '6d7880', '9da7ac', 'd0d6d4'), airlift=ramp('4a525c', '8b97a2', 'c0c8cb', 'eef0ea'), propel=ramp('20222a', '3a3e48', '5a6068', '8a9096'), seadeck=ramp('1b1f24', '2f363c', '474f55', '697177'), palegrey=ramp('4a5560', '8494a0', 'b8c3c8', 'e6eae6'), wine=ramp('300d12', '64202a', '8c3a3c', 'b96a5c'),
          jyellow=ramp('4a3410', 'a87a18', 'e6bc2c', 'ffe978'), jgreen=ramp('0e2a1a', '1f6238', '3c9a50', '86d07a'), jred=ramp('3a0c12', '92202a', 'd23a32', 'f58060'), jpurple=ramp('241238', '553080', '8450ae', 'bc90d8'), jblue=ramp('101c40', '274a90', '4276c4', '8ab4e4'), jbrown=ramp('2a1a12', '5a3a22', '8a5e36', 'bd9058'), jwhite=ramp('6a6e78', 'b4b8bc', 'e4e4de', 'fdfcf4'), face=ramp('5a3626', 'a06e4c', 'd09a70', 'f0c89a'), trouser=ramp('14203a', '2a3a58', '44587a', '6e84a4'), linewhite=flat('e8e6da'), lineyellow=flat('e8bc34'))
NAMES = dict(y='jyellow', g='jgreen', r='jred', p='jpurple', b='jblue', n='jbrown', w='jwhite')

# ---- aircraft
def engine(m, x, y, z, l, r, mat, prop=False):
    c = lambda a, q: oval(a, y, z, q, q, q, 12, 2)
    if prop: loft(m, [c(x+.7, .06), c(x+.25, r*.42), c(x, r*.62), c(x-l*.4, r), c(x-l*.8, r*.7), c(x-l, r*.3)], mat, [c(x-l, r*.3)])
    else: loft(m, [c(x, r), c(x-l*.55, r*1.02), c(x-l*.6, r*.78), c(x-l, r*.5)], mat); loft(m, [c(x, r), c(x-.02, r*.84)], 'silver'); loft(m, [c(x-.02, r*.84), c(x-l*.3, r*.7)], 'hole', [c(x-l*.3, r*.7)]); loft(m, [c(x-l, r*.5), c(x-l+.4, r*.3)], 'soot', [c(x-l+.4, r*.3)])
def big(B, top, low, wing, tail, fin, cabin, mark, sq=2.1, n=20):
    """A large aircraft from its stations and the four corners of each surface: (root front, root back, tip front, tip back, thickness)."""
    m = Model(); ring = body(m, B, n, sq, top, low); loft(m, [ring(B[0][0]), [tuple(np.mean(ring(B[0][0]), 0)+(np.array(p)-np.mean(ring(B[0][0]), 0))*.1+[B[0][2]*.7, 0, -B[0][4]*.2]) for p in ring(B[0][0])]], low)
    a, b = cabin; k = n//2; cut = sorted({a, b, *[q[0] for q in B if b < q[0] < a]}, reverse=True); r = [ring(x, .04) for x in cut]
    for p, q in zip(r, r[1:]): [m.poly([p[i], q[i], q[i+1], p[i+1]], 'canopy') for i in range(1, k-2)]
    for s in (1, -1):
        for surf, t in ((wing, top), (tail, top)):
            for p, q, u, v, h in surf: w = Surf(*[(c[0], s*c[1], c[2]) for c in (p, q, u, v)], (0, 0, 1), h); w.skin(m, t, low); w.patch(m, .03, .97, .74, .755, 'seam', lift=.03)
    for p, q, u, v, h in fin: Surf(p, q, u, v, (0, 1, 0), h).skin(m, top, top)
    for s in (1, -1): x, z, r = mark[1]; (pla if mark[0] == 'r' else star)(m, (x, s*(float(np.interp(-x, [-b[0] for b in B], [b[2] for b in B]))+.05), z), (1, 0, 0), (0, 0, 1), r)
    return m
def disc(m, x, z, r, h, mat, strip='seam', tilt=0):
    c = lambda q, dz: [(x+q*math.cos(i*math.tau/24), q*math.sin(i*math.tau/24), z+dz+q*math.cos(i*math.tau/24)*tilt) for i in range(24)]
    loft(m, [c(r*.4, h*.5), c(r*.85, h*.38), c(r, 0), c(r*.85, -h*.38), c(r*.4, -h*.5)], mat); m.poly(c(r*.4, h*.5)[::2], mat); m.poly(c(r*.4, -h*.5)[::2], mat); m.poly([(x-r*.98, -r*.09, z+h*.52), (x+r*.98, -r*.09, z+h*.52), (x+r*.98, r*.09, z+h*.52), (x-r*.98, r*.09, z+h*.52)], strip)
def e2():
    m = big([(7.4, -.25, .7, .7, .8), (6, .0, .95, 1.05, 1.05), (3, .1, 1.05, 1.15, 1.1), (-3, .1, 1.05, 1.1, 1.1), (-7, .35, .7, .7, .7), (-9.4, .6, .3, .3, .3)], 'upper', 'lower', [((2.2, .9, 1.1), (-1.2, .9, 1.1), (1.2, 12.3, 1.35), (-.6, 12.3, 1.35), (.4, .16))], [((-6.8, .3, .7), (-8.9, .3, .7), (-7, 4, 1.2), (-8.6, 4, 1.2), (.18, .1))], [((-7, 1.35, .3), (-8.9, 1.35, .3), (-7.3, 1.35, 2.2), (-8.6, 1.35, 2.2), (.12, .08)), ((-7, -1.35, .3), (-8.9, -1.35, .3), (-7.3, -1.35, 2.2), (-8.6, -1.35, 2.2), (.12, .08))], (6.9, 5.9), ('b', (-3.4, .1, .5)))
    for s in (1, -1): Surf((-6.9, s*4, .1), (-8.9, s*4, .1), (-7.3, s*4.1, 3.0), (-8.6, s*4.1, 3.0), (0, 1, 0), (.14, .08)).skin(m, 'upper', 'upper'); engine(m, 3.6, s*3.3, .75, 5, .7, 'upper', True)
    m.box((-2.6, -.18, 1.1), (.4, .18, 2.3), 'upper'); disc(m, -1.2, 2.75, 3.65, .85, 'lower'); return m
def airliner(top, low, l, r, mark, dome, fin_h=9.6, stripe=None):
    """A four-engined jet with a radar disc: the Sentry."""
    h = l/2; m = big([(h-1.2, -.35, .9, .9, 1.0), (h-3.6, 0, 1.55, 1.75, 1.7), (h-7, .1, r, r, r), (-h*.42, .1, r, r, r), (-h*.8, .7, 1.1, 1.2, 1.1), (-h, 1.1, .35, .4, .4)], top, low, [((7.6, r*.8, -.9), (-3.6, r*.8, -.9), (-9, 21.8, .7), (-11.8, 21.8, .7), (.9, .25))], [((-h*.83, .5, .9), (-h*.99, .5, .9), (-h*.98, 7, 1.3), (-h*1.06, 7, 1.3), (.3, .14))], [((-h*.7, 0, 2), (-h*.98, 0, 1.6), (-h*.95, 0, fin_h), (-h*1.07, 0, fin_h), (.4, .16))], (h-2.6, h-4.4), mark)
    for y, x, z in ((8.6, 5.4, -2.3), (14.6, .6, -1.7)):
        for s in (1, -1): engine(m, x, s*y, z, 5.6, .95, low); m.poly([(x-1, s*y, z+.8), (x-4.6, s*y, z+.8), (x-6, s*y, z+2.0), (x-3.4, s*y, z+2.0)], low)
    for s in (1, -1): Surf((-7.0, s*.9, r), (-9.4, s*.9, r), (-7.6, s*.5, 5.1), (-9, s*.5, 5.1), (0, 1, 0), (.3, .2)).skin(m, top, top)
    disc(m, -8.2, dome, 4.55, 1.8, 'black', 'linewhite'); return m
def e3(): return airliner('airlift', 'amcgrey', 44, 1.95, ('b', (4, .5, .9)), 5.6)
def ilyushin(top, low, dome):
    """The Il-76: high swept wings, four jets on pylons, a T tail and a glazed chin."""
    m = big([(21.6, -.5, 1.2, 1.2, 1.4), (19.4, .0, 2.0, 2.1, 2.2), (16, .1, 2.4, 2.4, 2.4), (-6, .1, 2.4, 2.4, 2.4), (-14, 1.1, 1.8, 1.7, 1.7), (-21, 2.2, .6, .6, .7)], top, low, [((6.8, 1.2, 2.35), (-2.6, 1.2, 2.35), (-3.4, 25.2, .9), (-6.2, 25.2, .9), (1.0, .25))], [((-20.4, .3, 9.4), (-24.2, .3, 9.4), (-24, 8.2, 9.0), (-25.8, 8.2, 9.0), (.4, .16))], [((-13.4, 0, 2.2), (-20.8, 0, 2.2), (-20, 0, 9.6), (-24.2, 0, 9.6), (.6, .3))], (20.9, 18.9), ('r', (9, .4, 1.1)))
    for y, x in ((6.4, 7.4), (10.6, 5.6)):
        for s in (1, -1): engine(m, x, s*y, .3, 5.4, .95, low); m.poly([(x-.8, s*y, 1.1), (x-4, s*y, 1.1), (x-6, s*y, 2.3), (x-3.2, s*y, 2.3)], low)
    for s in (1, -1): loft(m, [oval(x, s*2.1, -1.7, w, w, w, 10, 2.4) for x, w in ((6, .2), (4.6, .85), (-3, .85), (-5.4, .2))], low)
    m.box((21.2, -.9, -1.5), (22.2, .9, -.7), 'canopy')
    if dome: [Surf((-1.6, s*1.2, 2.3), (-4.6, s*1.2, 2.3), (-2.2, s*.9, 5.6), (-4.4, s*.9, 5.6), (0, 1, 0), (.35, .25)).skin(m, top, top) for s in (1, -1)]; disc(m, -3.4, 6.3, 7, 2.0, 'palegrey', 'seam')
    return m
def kj2000(): return ilyushin('airlift', 'airlift', True)
def il76(): return ilyushin('airlift', 'amcgrey', False)
def c130():
    m = big([(13.2, -.7, 1.0, .95, 1.0), (11.6, -.2, 1.75, 1.9, 1.8), (9.6, .0, 2.1, 2.2, 2.1), (-4, .0, 2.1, 2.2, 2.1), (-10, 1.1, 1.35, 1.2, 1.3), (-15.2, 1.9, .4, .35, .4)], 'lizard', 'lizard', [((3.6, 1, 2.15), (-1.3, 1, 2.15), (2.1, 20, 2.5), (-.4, 20, 2.5), (.7, .22))], [((-11.8, .4, 1.9), (-15, .4, 1.9), (-12.9, 8, 2.0), (-15, 8, 2.0), (.35, .14))], [((-9, 0, 2.0), (-14.8, 0, 2.0), (-13.4, 0, 9.0), (-15.6, 0, 9.0), (.5, .2))], (13.0, 11.7), ('b', (-5.6, .4, .7)))
    for y in (4.9, 10.1):
        for s in (1, -1): engine(m, 6.2, s*y, 1.9, 6, .75, 'lizard', True)
    for s in (1, -1): loft(m, [oval(x, s*2.05, -1.4, w, .6, .6, 10, 2.6) for x, w in ((4.6, .1), (3.4, .6), (-3.4, .6), (-4.8, .1))], 'lizard')
    return m
def c17():
    m = big([(24, -.5, 1.5, 1.6, 1.7), (21.5, .1, 2.7, 2.8, 2.7), (17, .2, 3.3, 3.3, 3.1), (-7, .2, 3.3, 3.3, 3.1), (-17, 2, 2.2, 1.9, 2.1), (-26, 3.6, .5, .5, .6)], 'amcgrey', 'amcgrey', [((7.6, 1.6, 3.4), (-4.6, 1.6, 3.4), (-6.2, 24.4, 1.9), (-9.4, 24.4, 1.9), (1.3, .3)), ((-6.4, 24.4, 1.9), (-9.4, 24.4, 1.9), (-9, 25.6, 4.4), (-10.6, 25.6, 4.4), (.2, .1))], [((-22.6, .4, 12.2), (-27, .4, 12.2), (-26.6, 9.6, 11.6), (-28.8, 9.6, 11.6), (.5, .2))], [((-15, 0, 3.4), (-23.4, 0, 3.4), (-22, 0, 12.4), (-27.4, 0, 12.4), (.8, .4))], (23.3, 21.2), ('b', (4, .6, 1.2)))
    for y, x in ((7.2, 8.6), (13.6, 5.6)):
        for s in (1, -1): engine(m, x, s*y, .9, 6.4, 1.35, 'airlift'); m.poly([(x-1, s*y, 2.1), (x-4.6, s*y, 2.1), (x-6.6, s*y, 3.3), (x-3.6, s*y, 3.3)], 'amcgrey')
    for s in (1, -1): loft(m, [oval(x, s*3, -1.9, w, 1, 1, 10, 2.4) for x, w in ((5, .2), (3, .9), (-6, .9), (-8, .2))], 'amcgrey')
    return m
def an26():
    m = big([(10.8, -.3, .75, .8, .85), (9.4, .05, 1.25, 1.35, 1.3), (7.4, .1, 1.45, 1.45, 1.4), (-3.4, .1, 1.45, 1.45, 1.4), (-8, .8, .9, .9, .85), (-11.8, 1.4, .3, .3, .3)], 'airlift', 'amcgrey', [((3.4, .8, 1.5), (-.4, .8, 1.5), (2.2, 14.6, 1.3), (.5, 14.6, 1.3), (.5, .16))], [((-9.2, .2, 1.4), (-11.4, .2, 1.4), (-10, 4.9, 1.9), (-11.4, 4.9, 1.9), (.25, .1))], [((-7, 0, 1.6), (-11.4, 0, 1.6), (-10.2, 0, 6.2), (-11.8, 0, 6.2), (.35, .14))], (10.5, 9.2), ('r', (-4.6, .3, .55)))
    for s in (1, -1): engine(m, 5.2, s*3.9, 1.3, 6.6, .72, 'airlift', True)
    return m
def prop():
    """Four blades, a radius of one metre: view.rs sizes and turns it."""
    m = Model()
    for i in range(4): c, s = math.cos(i*math.pi/2), math.sin(i*math.pi/2); q = lambda r, w: (0, r*c-w*s, r*s+w*c); m.poly([q(.1, -.05), q(.92, -.1), q(.92, .1), q(.1, .05)], 'propel'); m.poly([q(.92, -.1), q(1, -.09), q(1, .09), q(.92, .1)], 'lineyellow')
    return m

# ---- people: a coloured jersey and helmet, dark trousers, in the poses of their work
def person(c, pose):
    m = Model(); j = NAMES[c]; L = lambda a, b, r, mat: cyl(m, a, b, r, mat, n=5); hip, chest, z = .86, 1.38, 0
    if pose == 'kneel': hip, chest = .5, 1.02; L((.32, .12, 0), (.36, .12, .5), .085, 'trouser'); L((.36, .12, .5), (0, .1, hip), .1, 'trouser'); L((-.4, -.12, .08), (0, -.1, .1), .085, 'trouser'); L((0, -.1, .1), (0, -.1, hip), .1, 'trouser')
    else:
        s = dict(walk=.24, walk2=-.24, push=.3).get(pose, .02)
        for q, a in ((.11, s), (-.11, -s)): L((a, q, .02), (0, q, hip), .095, 'trouser'); m.box((a-.08, q-.07, 0), (a+.16, q+.07, .09), 'black')
    lean = .22 if pose == 'push' else 0; cyl(m, (0, 0, hip-.04), (lean, 0, chest), .19, j, n=7, r2=.23); cyl(m, (lean, 0, chest), (lean, 0, chest+.08), .23, j, n=7, r2=.1); cyl(m, (lean+.03, 0, chest+.08), (lean+.03, 0, chest+.22), .115, 'face', n=7); cyl(m, (lean, 0, chest+.2), (lean, 0, chest+.36), .15, j, n=7, r2=.09); [m.box((lean-.06, q*.14-.03, chest+.12), (lean+.07, q*.14+.03, chest+.26), 'black') for q in (1, -1)]
    sh = lambda q: (lean, q*.25, chest-.02)
    if pose == 'salute': L(sh(-1), (.16, -.42, chest+.02), .07, j); L((.16, -.42, chest+.02), (.1, -.13, chest+.24), .06, j); L(sh(1), (.05, .3, .84), .07, j); return m
    arms = dict(stand=((.05, .3, .84), (.05, -.3, .84)), walk=((-.24, .3, .92), (.26, -.3, .92)), walk2=((.26, .3, .92), (-.24, -.3, .92)), up=((.05, .42, chest+.62), (.05, -.42, chest+.62)), out=((.05, .86, chest+.12), (.05, -.86, chest+.12)), kneel=((.66, .3, chest+.06), (-.2, -.36, .62)), push=((.72, .2, 1.12), (.72, -.2, 1.12)))[pose]
    for q, h in zip((1, -1), arms): L(sh(q), h, .07, j)
    if pose in ('up', 'out'):
        for q, h in zip((1, -1), arms): d = np.array(h)-np.array(sh(q)); d /= np.linalg.norm(d); L(h, tuple(np.array(h)+d*.38), .035, 'lineyellow')
    return m
POSES = ('stand', 'walk', 'walk2', 'up', 'out', 'kneel', 'push')
WHO = dict(y=POSES, g=('stand', 'walk', 'walk2', 'kneel', 'push'), r=('stand', 'walk', 'walk2', 'push'), p=('stand', 'walk', 'walk2'), b=('stand', 'walk', 'walk2', 'push', 'kneel'), n=POSES+('salute',), w=('stand', 'walk', 'walk2'))
def tyre(m, x, y, r, w=.3): cyl(m, (x, y-w/2, r), (x, y+w/2, r), r, 'black', n=10)
def tug(mat='jyellow'):
    m = Model(); m.box((-1.7, -.85, .35), (1.7, .85, .95), mat, 'panel'); m.box((-.5, -.8, .95), (-.2, .8, 1.35), mat); m.box((-1.1, -.5, .95), (-.5, .5, 1.1), 'black'); cyl(m, (.1, 0, .95), (-.1, 0, 1.35), .05, 'black', n=5); [tyre(m, x, y*.85, .36) for x in (1.1, -1.1) for y in (1, -1)]; m.box((1.7, -.6, .4), (1.8, .6, .7), 'black'); cyl(m, (-.8, 0, 1.1), (-.8, 0, 1.6), .19, 'jblue', n=6); cyl(m, (-.78, 0, 1.6), (-.78, 0, 1.9), .14, 'jblue', n=6); return m
def bowser(mat):
    m = Model(); m.box((-4.2, -1.1, .7), (4, 1.1, 1.0), 'black'); m.box((2.4, -1.2, .8), (4.4, 1.2, 2.6), mat, 'panel'); m.box((3.2, -1.1, 1.7), (4.45, 1.1, 2.4), 'canopy'); cyl(m, (-4.2, 0, 2.0), (2.1, 0, 2.0), 1.15, mat, 'panel', 12); [cyl(m, (x, 0, 2.0), (x+.1, 0, 2.0), 1.18, 'lineyellow', n=12) for x in (-3.6, 1.4)]; [tyre(m, x, y*1.05, .5, .4) for x in (3.2, -2, -3.2) for y in (1, -1)]; m.box((-4.5, -1.1, .7), (-4.2, 1.1, 1.9), 'jred'); return m
def cart():
    """A weapons trolley with three bombs on it."""
    m = Model(); m.box((-1.6, -.75, .35), (1.6, .75, .5), 'jyellow'); [tyre(m, x, y*.8, .28, .2) for x in (1, -1) for y in (1, -1)]; [(cyl(m, (-1.1, y, .72), (.7, y, .72), .2, 'bomb', n=8), cyl(m, (.7, y, .72), (1.25, y, .72), .2, 'bomb', n=8, r2=.03), m.box((-1.5, y-.22, .7), (-1.1, y+.22, .74), 'bomb'), m.box((-1.5, y-.02, .5), (-1.1, y+.02, .94), 'bomb')) for y in (-.5, 0, .5)]; leg(m, (1.6, 0, .42), (2.6, 0, .3), .04, 'black'); return m
def power(on=False):
    """A ground power unit; `on` has its cable across to an aircraft in front of it."""
    m = Model(); m.box((-1.1, -.6, .35), (1.1, .6, 1.25), 'jyellow', 'panel'); m.box((-.7, -.62, .55), (.2, .62, 1.05), 'black'); m.box((.4, -.5, 1.25), (.8, .5, 1.32), 'black'); cyl(m, (-.8, .3, 1.25), (-.8, .3, 1.6), .06, 'black', n=5); [tyre(m, x, y*.65, .27, .2) for x in (.75, -.75) for y in (1, -1)]; leg(m, (-1.1, 0, .4), (-1.9, 0, .3), .04, 'black')
    P = [(1.1, 0, .8), (1.8, .1, .1), (3.2, -.2, .06), (4., 0, .1), (4.5, 0, .9)] if on else [(1.1, -.3, .9), (1.25, -.3, .5), (1.25, .3, .5), (1.1, .3, .9)]
    [leg(m, a, b, .05, 'black') for a, b in zip(P, P[1:])]; return m
def pallet(): m = Model(); m.box((-1.4, -1.1, 0), (1.4, 1.1, .15), 'bark'); m.box((-1.2, -.95, .15), (1.2, .95, 1.5), 'khaki', 'bags'); [m.box((x, -.98, .15), (x+.08, .98, 1.54), 'olive') for x in (-.7, 0, .7)]; return m
def lift():
    """The forklift that takes pallets to the transports."""
    m = Model(); m.box((-1.5, -.7, .3), (.9, .7, 1.1), 'jyellow', 'panel'); [cyl(m, (x, y*.6, 1.1), (x, y*.6, 2.3), .05, 'black', n=4) for x in (-.9, .6) for y in (1, -1)]; m.box((-1, -.68, 2.3), (.7, .68, 2.38), 'black'); [m.box((.95, y*.45-.06, .1), (1.05, y*.45+.06, 2.6), 'black') for y in (1, -1)]; m.box((1.05, -.6, .2), (2.2, -.4, .28), 'black'); m.box((1.05, .4, .2), (2.2, .6, .28), 'black'); [tyre(m, x, y*.7, .36) for x in (.5, -1) for y in (1, -1)]; return m

# ---- the Liaoning: +x is the bow. src/deck.rs has the same outline, ramp, strip and launch places
HIGH = 20.
def edge(y): return (24 if y < -128 else 36 if y < 40 else 36-21*(y-40)/112, -(24 if y < -110 else 36 if y < 60 else 36-21*(y-60)/92))
def rise(y): return HIGH+6.6*min(max((y-99)/53, 0), 1)**2
def liaoning():
    m = Model(); Y = [-152, -128.01, -128, -110.01, -110, -70, -30, 10, 40, 60, 80, 99, 108, 117, 126, 135, 144, 152]; D = 'seadeck'
    for a, b in zip(Y, Y[1:]):
        (r0, l0), (r1, l1) = edge(a), edge(b)
        for s0, s1, t0, t1 in ((l0, 0, l1, 0), (0, r0, 0, r1)): m.poly([(a, s0, rise(a)), (a, s1, rise(a)), (b, t1, rise(b)), (b, t0, rise(b))], D, 'deck')
        for e0, e1 in ((r0, r1), (l0, l1)): m.poly([(a, e0, rise(a)), (b, e1, rise(b)), (b, e1, rise(b)-3.2), (a, e0, rise(a)-3.2)], 'palegrey', 'panel')
    st = [(-150, 15, 17.5), (-120, 18.5, 21), (-40, 19, 22), (50, 18.5, 21.5), (100, 11, 16), (130, 4.5, 11), (146, .4, 8)]
    for s in (1, -1):
        for (a, w0, u0), (b, w1, u1) in zip(st, st[1:]):
            top = b+(5 if b > 140 else 0); m.poly([(a, s*w0, .6), (b, s*w1, .6), (top, s*u1, rise(top)-3.2)], 'palegrey', 'plate'); m.poly([(a, s*w0, .6), (top, s*u1, rise(top)-3.2), (a, s*u0, rise(a)-3.2)], 'palegrey', 'plate'); m.poly([(a, s*w0*.96, -2), (b, s*w1*.96, -2), (b, s*w1, .6), (a, s*w0, .6)], 'wine')
            e0, e1 = [(edge(max(-151, x))[0] if s > 0 else -edge(max(-151, x))[1]) for x in (a, b)]; m.poly([(a, s*u0, rise(a)-3.2), (b, s*u1, rise(b)-3.2), (b, s*e1, rise(b)-3.2)], 'haze'); m.poly([(a, s*u0, rise(a)-3.2), (b, s*e1, rise(b)-3.2), (a, s*e0, rise(a)-3.2)], 'haze')
    m.poly([(146, -.4, .6), (146, .4, .6), (151, 8, rise(151)-3.2), (151, -8, rise(151)-3.2)], 'palegrey', 'plate'); m.poly([(152, y, rise(152)-z) for y, z in ((15, 0), (-15, 0), (-15, 3.2), (15, 3.2))], 'palegrey', 'panel')
    for x in (-128, -110): m.poly([(x, s, HIGH-z) for s, z in (((24, 0), (36, 0), (36, 3.2), (24, 3.2)) if x == -128 else ((-24, 0), (-36, 0), (-36, 3.2), (-24, 3.2)))], 'palegrey', 'panel')
    m.poly([(-150, -15, .6), (-150, 15, .6), (-151.9, 23, HIGH-3.2), (-151.9, -23, HIGH-3.2)], 'palegrey', 'plate'); m.box((-152.2, -17, 9), (-151.6, 17, 14), 'black', 'rib')
    mark = lambda pts, mat: m.poly([(x, y, rise(x)+.05) for x, y in pts], mat); a = math.radians(7); f, r = np.array((math.cos(a), -math.sin(a))), np.array((math.sin(a), math.cos(a))); o = np.array((-150., 4.)); q = lambda u, v: tuple(o+f*u+r*v); bar = lambda u0, u1, v0, v1, mat: mark([q(u0, v0), q(u1, v0), q(u1, v1), q(u0, v1)], mat)
    bar(8, 192, -13, -12.4, 'linewhite'); bar(8, 192, 12.4, 13, 'linewhite'); bar(8, 8.8, -13, 13, 'linewhite'); [bar(u, u+9, -.35, .35, 'lineyellow') for u in range(12, 190, 14)]; [bar(w-.12, w+.12, -14, 14, 'black') for w in (45, 57, 69, 81)]
    for s in (1, -1):
        way = [(46+i*13.25, s*(11-1.0*i)) for i in range(9)]; [mark([(x0, y0-.25), (x1, y1-.25), (x1, y1+.25), (x0, y0+.25)], 'lineyellow') for (x0, y0), (x1, y1) in zip(way, way[1:])]
        mark([(33, s*11-5), (33.5, s*11-5), (33.5, s*11+5), (33, s*11+5)], 'jred'); prism(m, [(34, s*11-4.5), (36, s*11-4.5), (36, s*11+4.5), (34, s*11+4.5)], [(33.4, s*11-4.5), (33.7, s*11-4.5), (33.7, s*11+4.5), (33.4, s*11+4.5)], HIGH, HIGH+3, 'haze', 'panel'); [mark([(47, s*11+t-.5), (48.4, s*11+t-.5), (48.4, s*11+t+.5), (47, s*11+t+.5)], 'jred') for t in (2.1, -2.1)]
    for y0, y1 in ((14, 34), (-84, -64)): [mark(p, 'lineyellow') for p in ([(y0, 20), (y1, 20), (y1, 20.3), (y0, 20.3)], [(y0, 20), (y0+.3, 20), (y0+.3, 35), (y0, 35)], [(y1, 20), (y1+.3, 20), (y1+.3, 35), (y1, 35)])]
    for k, seg in enumerate(('bc', 'afedcg')):                      # the number on the ramp
        for g in seg: (u0, v0), (u1, v1) = dict(a=((1, 0), (1, 1)), b=((.5, 1), (1, 1)), c=((0, 1), (.5, 1)), d=((0, 0), (0, 1)), e=((0, 0), (.5, 0)), f=((.5, 0), (1, 0)), g=((.5, 0), (.5, 1)))[g]; X = lambda u: 118+u*15; V = lambda v: -8+k*9+v*6; mark([(X(u0)-.8, V(v0)-.8), (X(u1)+.8, V(v0)-.8), (X(u1)+.8, V(v1)+.8), (X(u0)-.8, V(v1)+.8)], 'linewhite')
    # the island, wide and stepped, with flat radars, a domed mast and the funnel behind
    b = lambda x0, x1, y0, y1, z0, z1, mat='palegrey', tex='ports': m.box((x0, y0, HIGH+z0), (x1, y1, HIGH+z1), mat, tex)
    b(-54, -8, 25, 35.5, 0, 8); b(-50, -10, 24.4, 36, 8, 12, tex='bridge'); b(-46, -14, 25, 35.5, 12, 16.5); b(-40, -13, 24.2, 36.2, 16.5, 20, tex='bridge'); b(-36, -17, 26, 34.5, 20, 24.5, tex='panel'); b(-55, -45, 26, 35, 8, 20, tex='plate'); b(-54.6, -45.4, 26.6, 34.4, 20, 21, 'black', None)
    [m.poly([(x, y, HIGH+z) for x, y, z in p], 'mark') for p in (((-16.9, 27.5, 20.8), (-16.9, 33, 20.8), (-16.9, 33, 24), (-16.9, 27.5, 24)), ((-34, 25.9, 20.8), (-20, 25.9, 20.8), (-20, 25.9, 24), (-34, 25.9, 24)))]
    prism(m, [(-32, 27), (-22, 27), (-22, 33.4), (-32, 33.4)], [(-29.5, 28.6), (-24.5, 28.6), (-24.5, 31.8), (-29.5, 31.8)], HIGH+24.5, HIGH+34, 'palegrey', 'panel'); cyl(m, (-27, 30.2, HIGH+34), (-27, 30.2, HIGH+36), 2.2, 'white', n=12); m.ball((-27, 30.2, HIGH+36.6), 2.2, 'white'); cyl(m, (-27, 30.2, HIGH+38), (-27, 30.2, HIGH+45), .22, 'haze', n=5); m.box((-30, 26.5, HIGH+30.4), (-29.6, 34, HIGH+31.4), 'black', 'rib'); cyl(m, (-41, 30, HIGH+20), (-41, 30, HIGH+22.5), 1.6, 'white', n=10)
    [m.box((-30+k*4.6, y-.06, HIGH+2.6), (-28.4+k*4.6 if k == 0 else -26.6+k*4.6, y+.06, HIGH+6.8), 'linewhite') for k in range(2) for y in (24.95, 35.55)]; cyl(m, (-12, 29, HIGH+20), (-12, 29, HIGH+27), .12, 'haze', n=4); m.box((-14, 28.95, HIGH+25), (-12, 29.05, HIGH+26.6), 'plared'); [cyl(m, (x, edge(x)[s < 0]-s*2.6, HIGH-1), (x, edge(x)[s < 0]-s*2.6, HIGH+2.6), 1.1, 'white', n=8) for x in (-122, 66) for s in (1, -1)]; return m
MODELS = dict(e2=e2, e3=e3, kj2000=kj2000, il76=il76, c130=c130, c17=c17, an26=an26, prop=prop, tug=tug, bowser_b=lambda: bowser('olive'), bowser_r=lambda: bowser('jblue'), cart=cart, power=power, power_on=lambda: power(True), pallet=pallet, lift=lift, liaoning=liaoning) | {f'{c}_{p}': (lambda c=c, p=p: person(c, p)) for c, ps in WHO.items() for p in ps}

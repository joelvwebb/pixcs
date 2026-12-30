"""The hunters of submarines a player can fly: Viking, Tracker, Chaika, and the wheels of the large ones. Metres, along +x, +y is right; the middle of the body is the origin."""
from render import Model
from f18 import oval, loft, Surf, leg
from ground import cyl
from pacific import fuse, turret
from channel import cockpit, wheel, glassnose
from fleet import lines
from support import engine
from watchers import soviet, row, plain, props
import numpy as np
from support import star
def both(m, U, D, *quads):
    """Wings and tailplanes on both sides, each from its four corners and two thicknesses."""
    for p, q, u, v, h in quads:
        for s in (1, -1): w = Surf(*[(c[0], s*c[1], c[2]) for c in (p, q, u, v)], (0, 0, 1), h); w.skin(m, U, D); w.patch(m, .05, .96, .74, .755, 'seam', lift=.02)
def fin(m, U, p, q, u, v, h): Surf(p, q, u, v, (0, 1, 0), h).skin(m, U, U); [m.box((q[0]*.62+p[0]*.38-.02, s*h[0]*.52-.01, p[2]+.4), (q[0]*.62+p[0]*.38+.02, s*h[0]*.52+.01, u[2]-.5), 'seam') for s in (1, -1)]
def stand(front, mains, h, low, mat='gulldk'):
    """Two wheels on a leg at the nose and under each side; `h` is how high the middle stands, `low` where the legs begin."""
    x, r = front; m = Model(); leg(m, (x-.3, 0, low), (x, 0, r-h), .09); leg(m, (x-1.4, 0, low), (x-.05, 0, r-h+.5), .05); [wheel(m, x, s*.22, r-h, r, .2) for s in (1, -1)]; [m.box((x-.8, min(s*.5, s*.54), low-.55), (x+.7, max(s*.5, s*.54), low+.05), mat) for s in (1, -1)]
    x, y, r, up, two = mains
    for s in (1, -1): leg(m, (x+.1, s*y, up), (x, s*y, r-h), .13); leg(m, (x+1.5, s*y, up), (x+.05, s*y, r-h+.5), .07); [wheel(m, x, s*y+d, r-h, r, .3) for d in ((.34, -.34) if two else (0,))]; [m.box((x-.9, min(s*y+d, s*y+d*1.06), up-.7), (x+.9, max(s*y+d, s*y+d*1.06), up+.05), mat) for d in (.72, -.72)]
    return m
def viking():
    """The S-3: short, deep and square-shouldered, two fat fans close under a high wing, and a fin as tall as a house."""
    U, D = 'gull', 'snowy'; m = Model(); ring = fuse(m, [(7.7, -.25, .1, .1, .1), (7.2, -.2, .5, .48, .5), (6.2, -.1, .86, .78, .85), (5.0, 0, 1.05, 1.02, 1.1), (3.0, .05, 1.12, 1.18, 1.18), (-2.6, .05, 1.12, 1.18, 1.18), (-5.6, .35, .72, .85, .85), (-8.0, .7, .25, .3, .3)], (U, U, D), sq=2.7); lines(m, ring, (6.2, 2.2, -1.6, -4.2))
    cockpit(m, [(6.1, .55, .7), (5.5, .84, 1.18), (4.4, .92, 1.34), (3.5, .7, 1.2)], .62, [], (5.4, 4.6), U); [m.box((1.6, min(s*1.1, s*1.15), .2), (2.2, max(s*1.1, s*1.15), .62), 'canopy') for s in (1, -1)]
    both(m, U, D, ((2.3, .8, 1.02), (-1.4, .8, 1.02), (.4, 10.4, 1.06), (-1.0, 10.4, 1.06), (.5, .16)), ((-5.8, .4, .75), (-7.9, .4, .75), (-7.3, 4.1, .95), (-8.3, 4.1, .95), (.22, .1))); fin(m, U, (-3.2, 0, 1.0), (-7.6, 0, .9), (-6.4, 0, 4.95), (-8.3, 0, 4.95), (.34, .16))
    for s in (1, -1): engine(m, 2.7, s*2.75, -.38, 2.9, .78, D); m.box((-.6, min(s*2.66, s*2.84), .3), (1.7, max(s*2.66, s*2.84), .98), U)
    [m.box((x-.05, -.8+i*.3, -1.16), (x+.05, -.7+i*.3, -1.13), 'seam') for x in (-3.0, -2.7, -2.4) for i in range(6)]; star(m, (-3.6, 1.06, .2), (1, 0, 0), (0, 0, 1), .42); star(m, (-3.6, -1.06, .2), (1, 0, 0), (0, 0, 1), .42); return m
def tracker():
    """The S-2: a tubby little aircraft between two large radials, with bulged windows to look straight down, a lamp under the right wing and a sting in its tail."""
    U, D = 'gull', 'snowy'; m = Model(); ring = fuse(m, [(6.0, -.35, .14, .14, .16), (5.6, -.3, .55, .5, .6), (4.6, -.15, .86, .8, .95), (3.4, 0, .98, 1.15, 1.15), (1.0, .05, 1.0, 1.3, 1.2), (-2.4, .1, .95, 1.22, 1.1), (-5.0, .4, .55, .75, .7), (-6.9, .7, .2, .28, .28)], (U, U, D), sq=2.6); lines(m, ring, (4.6, 1.8, -1.0, -3.6))
    cockpit(m, [(4.7, .55, .66), (4.2, .95, 1.15), (3.2, 1.06, 1.34), (2.4, .7, 1.26)], .5, [], (4.1, 3.3), U)
    both(m, U, D, ((1.9, .7, 1.28), (-1.3, .7, 1.28), (1.6, 3.4, 1.3), (-1.2, 3.4, 1.3), (.46, .42)), ((1.6, 3.4, 1.3), (-1.2, 3.4, 1.3), (.75, 11.0, 1.5), (-.55, 11.0, 1.5), (.42, .14)), ((-5.1, .3, .75), (-7.0, .3, .75), (-5.9, 4.1, 1.55), (-7.0, 4.1, 1.55), (.24, .1))); fin(m, U, (-3.6, 0, 1.1), (-7.1, 0, .9), (-5.4, 0, 4.05), (-7.0, 0, 4.05), (.34, .15))
    for s in (1, -1): loft(m, [oval(x, s*2.9, z, w, w*1.05, w*1.05, 14, 2.2) for x, z, w in ((4.15, .55, .56), (3.9, .55, .7), (2.6, .55, .74), (0, .5, .68), (-2.6, .6, .5), (-4.4, .85, .12))], D); m.poly(oval(4.12, s*2.9, .55, .5, .5, .5, 14, 2)[::s], 'hole'); cyl(m, (4.1, s*2.9, .55), (4.5, s*2.9, .55), .2, 'gulldk', n=8); [m.box((-3.0-i*.3, s*2.9-.3, 1.0), (-2.9-i*.3, s*2.9+.3, 1.06), 'seam') for i in range(3)]
    cyl(m, (-6.6, 0, .68), (-8.2, 0, .74), .13, 'radome', n=8); cyl(m, (1.5, 7.2, 1.02), (.3, 7.2, 1.02), .32, D, n=10); m.poly([(1.52, 7.2+.26*c, 1.02+.26*q) for c, q in ((1, 0), (.7, .7), (0, 1), (-.7, .7), (-1, 0), (-.7, -.7), (0, -1), (.7, -.7))], 'canopy'); loft(m, [oval(-3.4, 0, -.9, w, .05, h, 12, 2) for w, h in ((.55, .1), (.5, .55), (.05, .6))], 'radome')
    star(m, (-2.6, .98, .2), (1, 0, 0), (0, 0, 1), .4); star(m, (-2.6, -.98, .2), (1, 0, 0), (0, 0, 1), .4); return m
def chaika():
    """The Be-12, the Gull: a boat with bent wings that hold two turboprops out of the spray, glass in the nose, floats, two fins and a long sting."""
    U, D = 'amcgrey', 'azure'; m = Model(); ring = fuse(m, [(12.8, .35, .7, .7, .8), (11.0, .2, 1.0, 1.0, 1.25), (8.4, .1, 1.2, 1.15, 1.6), (3, 0, 1.25, 1.2, 1.75), (-1.4, 0, 1.22, 1.2, 1.75), (-1.5, 0, 1.2, 1.2, 1.4), (-6.5, .25, .95, 1.0, 1.15), (-12.0, .8, .5, .6, .6), (-14.4, 1.05, .22, .26, .26)], (U, U, D), sq=2.8); lines(m, ring, (9.6, 5.4, 1.2, -4.4, -8.6))
    glassnose(m, [(12.8, .35, .68, .72), (13.7, .3, .52, .55), (14.3, .26, .26, .28), (14.45, .25, .06, .06)], U, (12.85, 13.6)); cyl(m, (13.0, 0, 1.0), (15.6, 0, 1.0), .22, 'radome', n=10); cockpit(m, [(10.6, .6, 1.25), (9.9, .94, 1.75), (8.6, .98, 1.85), (7.6, .7, 1.5)], 1.1, [], (9.8, 8.9), U)
    both(m, U, D, ((3.4, 1.0, 1.0), (-1.6, 1.0, 1.0), (3.1, 4.5, 2.75), (-1.2, 4.5, 2.75), (.8, .62)), ((3.1, 4.5, 2.75), (-1.2, 4.5, 2.75), (1.4, 14.9, 1.95), (-.6, 14.9, 1.95), (.62, .16)), ((-10.2, .4, 1.5), (-12.8, .4, 1.5), (-10.9, 4.9, 2.7), (-12.8, 4.9, 2.7), (.34, .16)))
    for s in (1, -1):
        Surf((-10.4, s*4.9, .9), (-13.2, s*4.9, .9), (-11.6, s*4.9, 5.0), (-13.4, s*4.9, 5.0), (0, 1, 0), (.24, .12)).skin(m, U, U); loft(m, [oval(x, s*13.0, .75, w, w*.8, w, 12, 2.4) for x, w in ((2.6, .06), (1.6, .42), (-.4, .42), (-2.0, .06))], D); m.box((-.4, s*13.0-.06, 1.2), (1.2, s*13.0+.06, 2.05), U); m.poly([(13.4, s*.4, 0)]*3, D)
    props(m, ((5.6, 4.5, 3.2),), 7.0, .66, U); cyl(m, (-14.0, 0, 1.05), (-18.4, 0, 1.15), .17, 'radome', n=8); row(m, (6.2, 1.2, -3), 1.2, .5, .2); m.p = [q for q in m.p if q[0] != 'p' or np.ptp(np.array(q[1], float), 0).max() > 0]; soviet(m, -5.0, 1.12, .35, .6); return m
MODELS = dict(viking=viking, s2f=tracker, be12=chaika, gearp3=lambda: stand((10.4, .38), (.6, 4.8, .62, -.5, True), 2.9, -1.4), gearargus=lambda: stand((11.6, .45), (.4, 5.4, .75, -.6, True), 2.9, -1.5), gearil38=lambda: stand((12.6, .42), (5.0, 5.0, .55, -.4, True), 2.9, -1.4),
    gearp8=lambda: stand((13.6, .38), (-1.6, 2.86, .58, -1.1, True), 2.9, -1.5), gears3=lambda: stand((5.2, .3), (-.9, 1.5, .42, -.7, False), 1.97, -.8), gears2=lambda: stand((4.4, .28), (.1, 2.9, .5, -.1, True), 1.97, -.7), gearbe12=lambda: stand((-11.4, .35), (1.2, 1.7, .65, -.4, False), 2.9, .3))

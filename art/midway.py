"""The aircraft and carriers of Midway, June 1942. Aircraft: metres, nose along +x, +y is the right wing. Ships: metres, bow along +x, +y to starboard, the water at z = 0. Lengths, widths, islands and funnels are where they were; every flight deck stands at 20 m, the height the game lands on."""
import math
from render import Model, ramp, add_ramps
from f18 import oval, loft, leg, wheel
from red import cockpit
import fleet
from ground import cyl, prism, hullform
from pacific import shift, paint, turret, funnel, tripod, flightdeck, hangar, dash, tubs, bigdeck, fuse, radial, pair, upright, tailplane, tailwheel, stand, stacks, guns, sbd, zero, d3a
from channel import b17
from polar import repaint
add_ramps(blue42=ramp('1a2630', '384e5c', '566f7d', '8a9fa8'), grey42=ramp('3c4448', '7c868a', 'aeb6b6', 'dbdfda'), ijnlight=ramp('3a4038', '7c8476', 'aab09c', 'd4d8c4'))
SCOUT = dict(seablue='blue42', midblue='blue42', navywhite='grey42')
Z = 20.
def ring(x, y, r, n=28): return [(x+r*math.cos(math.tau*i/n), y+r*math.sin(math.tau*i/n), Z+.06) for i in range(n)]
def yorktown():
    """The Yorktown class: Enterprise, Yorktown and Hornet. An open hangar under a wooden deck stained blue, and a long island with one very wide funnel."""
    M = 'usnavy'; m = Model(); hullform(m, 246, 12.6, 9, M, 1.05, 3, .8); hangar(m, -104, 92, 12.2, 9, Z-1, M, 14); paint(m, 'conc', 'deckblue'); plan = [(-122, 11), (-116, 13.5), (100, 13.5), (122, 10.5)]; flightdeck(m, plan, Z, 'deckblue', M)
    bigdeck(m, plan, Z, [(x, 12) for x in (-104, -96, -88, -80, -72, -64)], ((66, 7), (2, 7), (-62, 7)), ''); b = lambda x0, x1, y0, y1, z0, z1, tex='ports': m.box((x0, y0, Z+z0), (x1, y1, Z+z1), M, tex)
    b(-14, 28, 13, 18.6, -3, 3.4); b(8, 27, 13.2, 18.4, 3.4, 6.8); b(14, 26, 13, 18.6, 6.8, 9.6, 'bridge'); b(16, 24, 13.8, 17.8, 9.6, 12.2, 'bridge'); s = Model(); funnel(s, -3, 0, 14.5, 9.5, 2.5, M, .04); tripod(s, 15, 12, 13, 1.9, M); m.p += shift(s, 0, 15.8, Z).p
    m.box((13.6, 13.6, Z+27), (14, 18.6, Z+32), 'cowlblack', 'rib'); cyl(m, (20, 15.8, Z+12.2), (20, 15.8, Z+14.4), 1.4, M, n=10)
    for x in (92, 82, -84, -94): [(turret(m, x, k*15.6, Z-3.2, .8, M, x < 0, 1), m.box((x-4, min(k*12, k*17.6), Z-3.9), (x+4, max(k*12, k*17.6), Z-3.2), M)) for k in (1, -1)]
    tubs(m, (52, 42, -30, -42), 14.6, Z-1.2, M); return m
def kido(length, half, wide, base, island, port, pipes, guns, disc, wood='ijndeck'):
    """A carrier of the Kido Butai: a wooden deck on posts at both ends, a hangar with closed sides, funnels bent down to starboard and a small island at `island`, to port if `port`."""
    M = 'ijnship'; m = Model(); hullform(m, length, wide*.95, base, M, 1.12, 3, .7); paint(m, 'conc', 'lino'); a, e = half-26, half-40; m.box((-a, 1.5-wide, base), (e, wide-1.5, Z-1), M, 'ports'); m.box((-a+6, .9-wide, base+3), (e-8, wide-.9, base+3.6), M)
    plan = [(-half, wide*.86), (-half+12, wide), (half-28, wide), (half, wide*.62)]; flightdeck(m, plan, Z, wood, M); [cyl(m, (x, k*y, base), (x, k*y, Z-1), .45, M, n=6) for x, y in ((half-14, wide*.45), (half-26, wide*.6), (-half+7, wide*.55), (-half+17, wide*.65)) for k in (1, -1)]
    [dash(m, 6-half, half-6, y, Z+.04, on=2*half, off=0, w=.2) for y in (-wide*.42, 0, wide*.42)]; [m.poly([(x-.1, 2-wide, Z+.06), (x+.1, 2-wide, Z+.06), (x+.1, wide-2, Z+.06), (x-.1, wide-2, Z+.06)], 'cowlblack') for x in range(int(30-half), int(100-half), 9)]
    [m.poly([(2-half+i*2.4, k*wide*.6, Z+.05), (3.2-half+i*2.4, k*wide*.6, Z+.05), (3.2-half+i*2.4, k*wide*.8, Z+.05), (2-half+i*2.4, k*wide*.8, Z+.05)], 'hino' if i % 2 else 'linewhite') for i in range(5) for k in (1, -1)]
    if disc: m.poly(ring(half-34, 0, disc), 'hino')
    for x in (half-52, 2, 48-half): m.poly([(x-6.5, -6.6, Z+.05), (x+6.5, -6.6, Z+.05), (x+6.5, -6.3, Z+.05), (x-6.5, -6.3, Z+.05)], 'cowlblack'); m.poly([(x-6.5, 6.3, Z+.05), (x+6.5, 6.3, Z+.05), (x+6.5, 6.6, Z+.05), (x-6.5, 6.6, Z+.05)], 'cowlblack'); [m.poly([(x+d-.15, -6.6, Z+.05), (x+d+.15, -6.6, Z+.05), (x+d+.15, 6.6, Z+.05), (x+d-.15, 6.6, Z+.05)], 'cowlblack') for d in (-6.5, 6.5)]
    k = -1 if port else 1; y = k*(wide+1.8); b = lambda x0, x1, w, z0, z1, tex='ports': m.box((x0, y-w, Z+z0), (x1, y+w, Z+z1), M, tex); b(island-7, island+7, 2.3, -5, 3.2); b(island-5, island+6, 2.4, 3.2, 6.2, 'bridge'); b(island-2, island+5, 1.9, 6.2, 8.8, 'bridge'); m.box((island-5, y-2.7, Z+.4), (island+6, y+2.7, Z+2), 'linewhite', 'cloth')
    s = Model(); tripod(s, island-5, 0, 8.5, 1.3, M); m.p += shift(s, 0, y, Z+3.2).p
    for x, r in pipes: cyl(m, (x, wide-1.5, Z-4), (x-2, wide+3.5, Z-4.6), r, M, 'plate', n=12); cyl(m, (x-2, wide+3.5, Z-4.6), (x-3.4, wide+6, Z-8.6), r, M, n=12); cyl(m, (x-3.4, wide+6, Z-8.6), (x-3.5, wide+6.2, Z-9), r*.92, 'cowlblack', n=12)
    [(turret(m, x, q*(wide+1.8), Z-3.6, .95, M, x < 0), m.box((x-5, min(q*(wide-2), q*(wide+3.6)), Z-4.4), (x+5, max(q*(wide-2), q*(wide+3.6)), Z-3.6), M)) for x in guns for q in (1, -1) if not (q == 1 and any(abs(x-p[0]) < 14 for p in pipes))]; tubs(m, (half-62, 62-half, 74-half), wide+.8, Z-1.5, M); return m
def akagi(): return kido(257, 124, 14.5, 10, 6, True, ((22, 4.6),), (52, 40, -50, -62), 7.5)
def kaga():
    m = kido(246, 124, 14.5, 10, 46, False, ((8, 4.2),), (66, 22, -40, -54), 7.5)
    for x in (-70, -78, -86): [m.box((x-2.5, min(k*12, k*16.4), 7.4), (x+2.5, max(k*12, k*16.4), 10), 'ijnship') for k in (1, -1)]; [cyl(m, (x, k*16, 8.8), (x-5, k*19.6, 9.4), .3, 'cowlblack', n=6) for k in (1, -1)]      # the eight-inch guns of the battleship she was meant to be
    return m
def soryu(): return kido(226, 108, 13, 8, 34, False, ((16, 2.6), (4, 2.6)), (60, 48, -44, -56), 6.5)
def hiryu(): return kido(226, 108, 13.4, 8, 4, True, ((18, 2.6), (6, 2.6)), (60, 48, -44, -56), 6.5)

def tbd():
    """The Devastator: the first all-metal monoplane of the Navy, already old. A thick wing with ribs along its back, a glasshouse for three, wheels that stay half outside."""
    m = Model(); U, D = 'blue42', 'grey42'; N = (U, U, D)
    ring = fuse(m, [(2.7, 0, .62, .62, .62), (2.2, 0, .7, .7, .7), (1.2, 0, .62, .72, .78), (-.6, .03, .56, .74, .74), (-2.6, .1, .44, .58, .56), (-4.4, .2, .26, .36, .32), (-5.7, .26, .06, .1, .1)], N); radial(m, ring, 2.7, .62, U, 3.15); fleet.lines(m, ring, (2.6, 1.7, -.4, -3.2)); m.box((1.7, -.16, -.86), (2.6, .16, -.66), U)
    cockpit(m, [(1.35, .1, .72), (1.0, .36, 1.04), (.5, .42, 1.24), (-1.6, .42, 1.24), (-2.9, .36, 1.02), (-3.3, .26, .74)], .62, [(-3.2, .28, .7), (-4.2, .2, .52)], (.95, .3, -.35, -1.0, -1.6, -2.2, -2.8), U); leg(m, (-2.9, 0, .9), (-3.9, 0, 1.1), .025, 'cowlblack'); leg(m, (.2, 0, 1.2), (.1, 0, 1.75), .022, 'store')
    for k in (1, -1):
        w = pair(m, k, [((1.7, .45, -.5), (-1.8, .45, -.5), (1.62, 2.4, -.5), (-1.7, 2.4, -.5), (.62, .56)), ((1.62, 2.4, -.5), (-1.7, 2.4, -.5), (.8, 7.0, .02), (-.85, 7.0, .02), (.56, .2)), ((.8, 7.0, .02), (-.85, 7.0, .02), (.2, 7.62, .1), (-.5, 7.62, .1), (.2, .05))], U, D)
        for s, n in ((w[0], 5), (w[1], 11)): [s.patch(m, (i+.5)/n, (i+.5)/n+.012, .08, .72, 'seam', (1,), lift=.02) for i in range(n)]
        w[1].patch(m, .02, .4, .75, .77, 'seam', lift=.02); w[1].patch(m, .44, .98, .74, .76, 'seam', lift=.02); w[0].patch(m, .97, .985, .02, .98, 'seam', lift=.02); stacks(m, k, 1.9, .66, -.3, 1); wheel(m, .55, k*2.05, -.98, .42, .2)
    leg(m, (1.6, .3, .68), (2.5, .3, .66), .03, 'cowlblack'); tailplane(m, (-3.9, .1, .42), (-5.3, .1, .42), (-4.3, 2.3, .44), (-5.2, 2.3, .44), U, D); upright(m, (-3.6, 0, .5), (-5.7, 0, .34), (-4.7, 0, 1.78), (-5.6, 0, 1.68), (.15, .05), U, .56); return m
def geartbd():
    """The wheels only come half out of the wing, so that a forgetful pilot could land on them."""
    m = Model()
    for s in (1, -1): z = stand(1.2)+.42; leg(m, (.7, s*2.2, -.7), (1.2, s*2.25, z), .09); leg(m, (-.2, s*2.2, -.7), (1.1, s*2.25, z+.2), .05); wheel(m, 1.2, s*2.42, z, .42, .22)
    tailwheel(m, -4.9, .05, .15); return m
def f2a():
    """The Buffalo: a barrel with a glasshouse, wings through its middle and wheels that fold into its sides."""
    m = Model(); U, D = 'blue42', 'grey42'; N = (U, U, D)
    ring = fuse(m, [(2.35, 0, .6, .6, .6), (1.9, 0, .7, .7, .72), (.9, .02, .7, .84, .92), (-.4, .06, .6, .82, .9), (-2.0, .16, .4, .58, .6), (-3.4, .26, .22, .34, .32), (-4.6, .34, .06, .1, .1)], N); radial(m, ring, 2.35, .6, U, 2.8, .16, rows=14); fleet.lines(m, ring, (2.25, 1.4, -1.0))
    cockpit(m, [(1.15, .1, .84), (.75, .38, 1.16), (.25, .44, 1.38), (-.8, .43, 1.36), (-1.8, .34, 1.06), (-2.4, .24, .74)], .74, [(-2.3, .26, .72), (-3.3, .18, .54)], (.7, .0, -.6, -1.2, -1.7), U); [leg(m, (1.0, y, .84), (2.2, y, .72), .03, 'cowlblack') for y in (.16, -.16)]; leg(m, (.9, 0, 1.0), (1.7, 0, 1.0), .035, 'cowlblack')
    for k in (1, -1):
        w = pair(m, k, [((1.35, .5, -.06), (-1.05, .5, -.06), (.9, 4.7, .16), (-.5, 4.7, .16), (.38, .15)), ((.9, 4.7, .16), (-.5, 4.7, .16), (.45, 5.33, .2), (-.25, 5.33, .2), (.15, .05))], U, D); w[0].patch(m, .05, .5, .74, .76, 'seam', lift=.02); w[0].patch(m, .54, .98, .74, .76, 'seam', lift=.02); guns(m, k, (2.05,), 1.2, .03); stacks(m, k, 1.4, .72, -.42, 1); m.poly([(1.15, k*.75, -.7), (.35, k*.7, -.7), (.35, k*.7, -.1), (1.15, k*.75, -.1)], 'seam')
    tailplane(m, (-3.1, .1, .5), (-4.25, .1, .5), (-3.4, 1.85, .5), (-4.15, 1.85, .5), U, D, tip=.1); upright(m, (-2.8, 0, .6), (-4.6, 0, .42), (-3.7, 0, 1.75), (-4.5, 0, 1.66), (.13, .05), U, .56); leg(m, (-1.3, 0, 1.2), (-1.4, 0, 1.75), .022, 'store'); return m
def gearf2a():
    m = Model()
    for s in (1, -1): z = stand(1.15)+.36; leg(m, (.9, s*1.55, -.2), (1.15, s*1.2, z), .08); leg(m, (.9, s*.5, -.6), (1.15, s*1.2, z+.1), .06); wheel(m, 1.15, s*1.34, z, .36, .18)
    tailwheel(m, -4.0, .1, .13); return m
def b17e():
    """The E of 1942: olive over grey, and nothing yet under its chin."""
    m = b17(); chin = lambda q: (lambda P: min(p[0] for p in P) > 7.1 and max(p[2] for p in P) < -.8)(q[1] if q[0] == 'p' else q[1:3] if q[0] == 'c' else q[1:2]); m.p = [q for q in m.p if not chin(q)]; return paint(paint(m, 'silver', 'drab'), 'bare', 'drab')
MODELS = dict(tbd=tbd, geartbd=geartbd, f2a=f2a, gearf2a=gearf2a, sbd3=lambda: repaint(sbd, SCOUT), zero21=lambda: repaint(zero, dict(ijngreen='ijnlight', ijngrey='ijnlight')), d3a1=lambda: repaint(d3a, dict(ijngreen='ijnlight', ijngrey='ijnlight')), b17e=b17e, yorktown=yorktown, akagi=akagi, kaga=kaga, soryu=soryu, hiryu=hiryu)

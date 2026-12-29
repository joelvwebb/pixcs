"""The aircraft that came with the Gulf War of 1991, for the outside view. Metres, nose along +x, +y is the right wing, the wheels touch the ground at z = -1.97. Lengths and spans are the real ones; the shapes were checked against photographs."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, leg, wheel
from red import body, cockpit
from fleet import trunk, nozzle, lines, nose, flaps, speckle, legs, f4
from polar import f111, repaint
from korea import swept
from pacific import upright
from modern import jet, harrier2
from paint import words
add_ramps(lens=ramp('0c1420', '1c3448', '3a6478', '8ab4bc'), grille=ramp('121316', '24282c', '3c4246', '646c70'), hoggreen=ramp('1a241c', '34473a', '50664f', '7d9073'), hogdark=ramp('141b1a', '2a3733', '40504a', '68786c'), hoggrey=ramp('1d2226', '3a4246', '565f62', '828b8a'),
          stealth=ramp('0b0d11', '1b1f25', '2d333a', '4d565d'), tile=ramp('2a2420', '4a4038', '6a5c4e', '948470'),
          iraqsand=ramp('4a3a28', '88704c', 'b89c6e', 'dfcaa0'), iraqbrown=ramp('2c2218', '55432e', '7a6244', 'a68c66'), iraqsky=ramp('3c5058', '708c94', '9fb8bc', 'd0dedc'), jafsand=ramp('5a4238', '9a7a66', 'c6a68c', 'e8d2b8'))
sides = (1, -1)

def a10():
    """The Warthog: a gun with an aircraft round it. A narrow body, a straight wing with the wheels in pods, and two big fans high behind it between two fins."""
    m = Model(); U = 'hoggreen'
    ring = body(m, [(6.9, -.12, .42, .42, .46), (6.0, .0, .58, .62, .58), (4.6, .06, .64, .74, .66), (2.0, .08, .66, .74, .68), (-1.6, .08, .66, .7, .64), (-4.4, .14, .56, .56, .5), (-7.0, .26, .36, .36, .32), (-8.6, .34, .16, .18, .16)], 20, 3., U, U)
    loft(m, [ring(6.9), oval(7.3, 0, -.16, .32, .3, .36, 20, 2.6), oval(7.6, 0, -.2, .14, .12, .16, 20, 2.2)], U, [oval(7.6, 0, -.2, .14, .12, .16, 20, 2.2)]); lines(m, ring, (6.86, 3.2, .4, -2.8, -5.2))
    c = lambda x, r: oval(x, .06, -.42, r, r, r, 14, 2); loft(m, [c(6.6, .3), c(7.5, .25), c(7.75, .22)], 'hoggrey', [c(7.75, .22)]); [leg(m, (7.7, .06+.12*math.cos(a), -.42+.12*math.sin(a)), (8.15, .06+.12*math.cos(a), -.42+.12*math.sin(a)), .035, 'soot') for a in (math.tau*i/7 for i in range(7))]
    cockpit(m, [(6.5, .14, .62), (6.0, .46, 1.12), (5.3, .54, 1.44), (4.4, .52, 1.5), (3.6, .38, 1.28)], .56, [(3.9, .44, 1.32), (2.2, .4, 1.0), (-1, .34, .86)], (5.7, 4.5), U)
    for k in sides:
        swept(m, k, (1.35, .5, -.38), (-1.75, .5, -.38), (1.35, 2.7, -.38), (-1.75, 2.7, -.38), (.5, .48), U, U, .94); w = swept(m, k, (1.35, 2.7, -.38), (-1.75, 2.7, -.38), (.75, 8.5, .28), (-1.15, 8.5, .28), (.48, .24), U, U, .5); w.patch(m, .55, .97, .72, .735, 'seam', lift=.02)
        t = Surf((.75, k*8.5, .28), (-1.15, k*8.5, .28), (.3, k*8.78, -.16), (-1.0, k*8.78, -.16), (0, 0, 1), (.2, .1)); t.skin(m, U, U)
        loft(m, [oval(x, k*2.7, -.62, r*.8, r, r*1.15, 14, 2.2) for x, r in ((2.6, .06), (2.2, .26), (1.2, .4), (-.8, .4), (-1.9, .24), (-2.4, .05))], U); wheel(m, .1, k*2.72, -1.02, .36, .24)
        for y in (3.7, 4.7, 5.9): z = -.62+(y-2.7)*.114; m.box((-.9, k*y-.05, z-.24), (.8, k*y+.05, z), U)
        m.box((-.9, k*1.5-.05, -.9), (.9, k*1.5+.05, -.6), U)
        E = [(-1.7, .66), (-2.2, .78), (-3.4, .78), (-4.6, .62)]; q = lambda x, r: oval(x, k*1.42, 1.34, r, r, r, 18, 2); loft(m, [q(*e) for e in E], U); inn = q(-1.76, .59); loft(m, [q(-1.7, .66), inn], U); loft(m, [inn, q(-2.3, .56)], 'hole', [q(-2.3, .56)]); loft(m, [q(-2.02, .02), q(-2.3, .22)], 'bare'); loft(m, [q(-2.9, .795), q(-2.95, .795)], 'seam')
        loft(m, [q(-4.6, .62), q(-4.62, .5)], 'soot'); nozzle(m, k*1.42, 1.34, [(-4.55, .46), (-5.0, .44), (-5.5, .36)], 'bare'); m.poly([(-2.3, k*.45, .55), (-4.3, k*.4, .55), (-4.2, k*1.0, .82), (-2.4, k*1.0, .82)], U); m.poly([(-2.3, k*.5, .3), (-4.3, k*.42, .3), (-4.2, k*1.1, .7), (-2.4, k*1.1, .7)], U); m.poly([(-2.3, k*.45, .55), (-2.4, k*1.0, .82), (-2.4, k*1.1, .7), (-2.3, k*.5, .3)], U)
        h = Surf((-6.7, k*.2, .5), (-8.3, k*.2, .5), (-6.7, k*2.8, .5), (-8.3, k*2.8, .5), (0, 0, 1), (.2, .16)); h.skin(m, U, U); flaps(h, m, U, .97)
        f = Surf((-6.5, k*2.84, .0), (-8.2, k*2.84, -.1), (-7.0, k*2.84, 2.5), (-8.4, k*2.84, 2.5), (0, 1, 0), (.15, .1)); f.skin(m, U, U); f.patch(m, .22, .86, .62, .64, 'seam', lift=.02); f.patch(m, .5, .66, .1, .5, 'mark')
        m.poly([(-1.0, k*5.9, .16), (.4, k*5.9, .16), (.4, k*6.8, .27), (-1.0, k*6.8, .27)], 'mark') if k < 0 else None
        [m.poly([(3.4, k*.72, z), (2.4, k*.72, z), (2.4, k*.72, z+.4), (3.4, k*.72, z+.4)], 'mark') for z in (-.1,)]
    m.box((3.0, -.7, -.5), (3.9, -.66, -.2), 'seam'); m.box((4.9, .62, -.55), (5.6, .82, -.35), 'store')      # the ladder door, and the laser seeker on the right of the nose
    return speckle(m, U, ('hogdark', 'hoggrey'), 1.3)

def f117():
    """The Nighthawk: nothing but flat plates, each turned so that it throws a radar beam away from the one that sent it."""
    m = Model(); U = 'stealth'
    N = (9.0, 0, -.5); X = lambda y, z=-.5: (9-y*2.414, y, z)
    def both(p, mat=U): m.poly(p, mat); m.poly([(x, -y, z) for x, y, z in p], mat)
    # rim, shoulders and ridge
    F, W, P = (6.9, 0, .02), (6.35, .62, -.02), (3.75, 0, 1.42); S1, S2 = (4.4, .86, .3), (2.6, 1.02, .86); A, B, C = (-1.4, 1.35, .84), (-4.6, 1.25, .34), (-4.9, 0, .72); D = (1.6, 0, 1.36)
    R0, R1, R2, R3 = X(1.3), X(2.35), (2.0, 2.85, -.46), (-5.0, 2.55, -.4)
    both([N, F, W]); both([N, W, R0]); both([R0, W, S1]); both([R0, S1, R1]); both([F, W, (5.55, .5, .62), (5.6, 0, .72)], 'canopy')
    both([W, S1, (4.5, .56, .98), (5.55, .5, .62)], 'canopy'); both([S1, S2, (3.6, .4, 1.3), (4.5, .56, .98)], 'canopy'); both([(5.6, 0, .72), (5.55, .5, .62), (4.5, .56, .98), (3.6, .4, 1.3), P], U)
    both([P, (3.6, .4, 1.3), S2, D]); both([D, S2, A]); both([D, A, C]); both([C, A, B])
    both([S1, R1, (3.0, 2.0, -.1), (3.1, 1.1, .56)], U); both([(3.1, 1.1, .56), (3.0, 2.0, -.1), (2.3, 2.15, .14), (2.35, 1.18, .72)], 'grille'); both([R1, R2, (2.3, 2.15, .14), (3.0, 2.0, -.1)]); both([S1, (3.1, 1.1, .56), (2.35, 1.18, .72), S2]); both([S2, (2.35, 1.18, .72), (2.3, 2.15, .14), A]); both([(2.3, 2.15, .14), R2, A]); both([R2, R3, A]); both([A, R3, B])
    both([B, R3, (-6.6, 2.1, -.46), (-6.1, .9, -.2)], 'tile'); both([C, B, (-6.1, .9, -.2), (-7.4, 0, -.16)]); both([(-7.4, 0, -.16), (-6.1, .9, -.2), (-6.6, 2.1, -.46), (-7.9, .5, -.5)], 'tile')      # the slots the jets blow out of, on tiles
    lo = -.82; K = [(7.2, 0, lo), (3.4, 1.5, lo), (-4.6, 1.7, lo), (-6.6, 0, lo-.0)]; both([N, X(1.3), K[1], K[0]]); both([X(1.3), R1, R2, K[1]]); both([R2, R3, K[2], K[1]]); both([R3, (-6.6, 2.1, -.46), (-7.9, .5, -.5), K[2]]); both([K[2], (-7.9, .5, -.5), (-7.9, 0, -.5), K[3]]); m.poly([K[0], K[1], K[2], K[3], (-4.6, -1.7, lo), (3.4, -1.5, lo)], U)
    for k in sides:
        r1, r2, t1, t2 = (2.35, k*2.75, -.46), (-4.3, k*2.6, -.42), (-6.2, k*6.3, -.5), (-7.4, k*6.6, -.5); j1, j2 = (-1.2, k*2.7, -.14), (-6.6, k*6.3, -.44)
        m.poly([r1, t1, j2, j1], U); m.poly([j1, j2, t2, r2], U); m.poly([r1, t1, t2, r2], U)
        for a, b in ((.32, .06), (.62, .06)): p = lambda u, f, h=.012: tuple(np.array(j1)*(1-u)*(1-f)+np.array(j2)*u*(1-f)+np.array(r2)*(1-u)*f+np.array(t2)*u*f+np.array((0, 0, h))); m.poly([p(a, .45), p(a+.012, .45), p(a+.012, .98), p(a, .98)], 'seam')
        a, b, c, d = np.array((-5.0, k*.3, .55)), np.array((-7.6, k*.3, .05)), np.array((-8.9, k*2.5, 1.82)), np.array((-11.1, k*2.35, 1.6)); n = np.cross(b-a, c-a); n = n/np.linalg.norm(n)*.1; mid = (a+b)/2, (c+d)/2
        for s in sides:      # the letters of Tonopah, in red
            out = n*s; tail = lambda x, y: (b*(1-y)+d*y)*(1-x)+(mid[0]*(1-y)+mid[1]*y+out*(1-.4*y))*x+out*.15; left = out[1] < 0
            for pts, mat in words('TR', 'pred')[0]: m.poly([tail(.5-x*.16*(1 if left else -1), .5+y*.13) for x, y in pts], mat)
        for s in sides: m.poly([a, c, mid[1]+n*.6*s, mid[0]+n*s], U); m.poly([mid[0]+n*s, mid[1]+n*.6*s, d, b], U)
        m.poly([a*.55+c*.45+n*1.2, a*.55+c*.45-n*1.2, b*.55+d*.45-n*1.2, b*.55+d*.45+n*1.2], 'seam')
        [leg(m, (9.0-y*2.414, k*y, -.48), (10.4-y*2.414, k*y, -.46), .03, 'store') for y in (.12, .62)]
    m.poly([(6.72, -.2, .1), (6.72, .2, .1), (6.3, .22, .26), (6.3, -.22, .26)], 'hole')      # the infrared eye under its wire mesh
    for y in (-.9, .9): m.poly([(5.0, y*.8, lo+.16), (4.4, y*.9, lo+.05), (4.4, y*.9+.3, lo+.08), (5.0, y*.8+.3, lo+.2)], 'seam')
    return m

def miragef1():
    """The Mirage F1: Dassault without the delta. A high swept wing, half cones in the mouths, two keels under the tail."""
    U, D = 'iraqsand', 'iraqsky'
    m = jet(U, D, [(5.3, -.06, .44, .44, .44), (4.2, .02, .54, .58, .54), (2.6, .08, .6, .72, .6), (.4, .1, .66, .78, .64), (-2.4, .1, .72, .68, .66), (-5, .1, .64, .6, .6), (-6.4, .1, .54, .54, .54)], (7.9, -.14), [(4.7, .1, .54), (4.1, .34, .9), (3.4, .42, 1.1), (2.6, .4, 1.1), (1.9, .32, .98)], [(2.1, .36, 1.0), (.6, .4, .96), (-1.8, .32, .86), (-4.4, .22, .78)], (3.8, 2.0), T=[(2.3, .88, .08, .34, .48), (1.3, .92, .08, .4, .54), (-1, .82, .08, .42, .54), (-3.6, .5, .1, .34, .46)], rake=0, tsq=2.4,
            wings=[(1.6, -2.0, .6, .76, -1.9, -3.1, 4.22, .4, (.26, .08), .55, U), (-5.0, -7.0, .5, .0, -6.6, -7.5, 2.4, -.05, (.12, .05))], fins=[(-3.1, -6.6, 0, .7, -5.9, -7.5, 0, 2.53, (.18, .06)), (-4.4, -6.2, .36, -.4, -5.2, -6.3, .7, -1.05, (.07, .03))], pipes=[(0, .1, [(-6.4, .5), (-6.8, .5), (-7.3, .42)])], seams=(5.27, 3.6, .2, -2.6, -4.8), tx=(.2,), pipe='bare')
    for k in sides: m.ball((2.45, k*.72, .1), .26, U); loft(m, [oval(x, k*4.28, .4, r, r, r, 8, 2) for x, r in ((-.6, .02), (-1, .06), (-3.0, .06), (-3.3, .02))], 'store')
    leg(m, (4.7, .2, .5), (6.6, .3, .74), .035, D); return speckle(m, U, ('iraqbrown', 'iraqsand'), 1.4)

def f4g():
    """The last Wild Weasel: a Phantom without its gun, with the ears of the radar hunter in the chin and on the fin."""
    m = repaint(f4, {'snowy': 'low36', 'seatan': 'strikegrey', 'seagreen': 'low35', 'seadark': 'strikegrey'}, ('full',)); m.p = [q for q in m.p if not (q[0] == 'p' and q[3] == 'hole' and min(p[0] for p in q[1]) > 9)]
    loft(m, [oval(x, 0, -.64, w, h, h, 12, 2.6) for x, w, h in ((9.75, .06, .06), (9.4, .22, .2), (7.4, .26, .27), (6.3, .1, .12))], 'black'); [loft(m, [oval(x, 0, z, r, r, r, 10, 2) for x, r in ((-7.4, .03), (-7.7, .13), (-9.1, .13), (-9.35, .04))], 'dielec') for z in (3.02,)]; [m.box((x, -.02, 1.2), (x+.3, .02, 1.45), 'black') for x in (1.6, -1.2)]; return m

def f111f():
    """The F-111F: more thrust than any before it, and the Pave Tack turret turned out of its belly."""
    m = f111(); loft(m, [oval(x, 0, z, w, h, h, 14, 2.4) for x, z, w, h in ((3.0, -.92, .2, .1), (2.6, -1.0, .36, .24), (-.2, -1.0, .36, .24), (-.7, -.92, .2, .1))], 'night'); m.ball((2.2, 0, -1.28), .3, 'night'); m.box((2.3, -.14, -1.42), (2.52, .14, -1.2), 'lens'); return m

def av8b91():
    """The first Harrier II: a slim nose with the glass eye of its bomb sight and no radar."""
    m = harrier2(radar=False); m.ball((6.72, 0, -.16), .13, 'lens'); return m

def geara10():
    """Both main wheels come down out of their pods, and the nose wheel stands off to the right, for the gun has the middle."""
    m = legs(5.4, .1, 2.6, .44, -.7, 'hoggreen', 2.7); m.p = [(q[0], [(x, y+(.36 if x > 3 else 0), z) for x, y, z in q[1]], *q[2:]) if q[0] == 'p' else q for q in m.p]; return m
MODELS = dict(a10=a10, f117=f117, miragef1=miragef1, f4g=f4g, f111f=f111f, av8b91=av8b91, geara10=geara10, gear117=lambda: legs(6.2, -.9, 1.5, .38, -.7, 'stealth', 1.3), gearf1=lambda: legs(4.0, -1.0, 1.25, .32, -.4, 'iraqsky', .8, True))

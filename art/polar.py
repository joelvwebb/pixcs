"""The aircraft of the Arctic, 1975, for the outside view. Metres, nose along +x, +y is the right wing, the wheels touch the ground at z = -1.97. Lengths and spans are the real ones."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, leg, flat
from red import body, cockpit
from fleet import full, trunk, nozzle, plate, lines, nose, flaps, speckle, legs, f14wing, f4 as fleet_f4, f14 as fleet_f14
from red import mig21
from early import SEA
add_ramps(swedegreen=ramp('18251c', '35503a', '56744f', '8a9f74'), swededark=ramp('121a18', '26352e', '3d5045', '63766a'), swedeblue=ramp('2c3a48', '566b7c', '8398a4', 'b4c3c6'), swedetan=ramp('3c2a20', '6e5038', '9c7a52', 'c8a878'), swedeyellow=flat('f0c830'), swedecrown=flat('2a56a0'),
          pvosilver=ramp('3c444c', '788289', 'aab2b5', 'dee2e0'), foxgrey=ramp('343c42', '69747b', '98a3a8', 'c8d0d0'), norgesilver=ramp('40464c', '7c858a', 'b0b7b8', 'e2e5e2'), voodoo=ramp('3a4248', '75808a', 'a6b0b6', 'd6dcdc'), acered=flat('c02a24'))

def star5(m, p, u, v, r):
    """The red star of the Soviet Union, edged in white."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n = n/np.linalg.norm(n); at = lambda k, q, h: tuple(p+(u*math.sin(k*math.pi/5)+v*math.cos(k*math.pi/5))*r*q+n*h)
    for h in (.012, -.012):
        for g, mat, z in ((1.2, 'linewhite', 1), (1, 'plared', 1.7)): [m.poly([tuple(p+n*h*z), at(k-1, .4*g, h*z), at(k, g, h*z), at(k+1, .4*g, h*z)], mat) for k in range(0, 10, 2)]
def crowns(m, p, u, v, r):
    """The Swedish roundel: three gold crowns on blue in a gold ring."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n = n/np.linalg.norm(n); q = lambda a, b, h: tuple(p+u*a*r+v*b*r+n*h); ringed = lambda a, b, s, h, k=14: [q(a+s*math.cos(i*math.tau/k), b+s*math.sin(i*math.tau/k), h) for i in range(k)]
    for h in (.012, -.012): m.poly(ringed(0, 0, 1.16, h), 'swedeyellow'); m.poly(ringed(0, 0, 1, h*1.6), 'swedecrown'); [m.poly([q(a-.26, b-.2, h*2.2), q(a+.26, b-.2, h*2.2), q(a+.32, b+.24, h*2.2), q(a, b+.08, h*2.2), q(a-.32, b+.24, h*2.2)], 'swedeyellow') for a, b in ((-.42, .3), (.42, .3), (0, -.38))]

def draken():
    """The Draken: a long flat body that is mostly wing, swept eighty degrees inside and sixty outside, with oval mouths beside the cockpit."""
    m = Model(); U, D = 'swedegreen', 'swedeblue'
    ring = body(m, [(5.7, 0, .46, .46, .46), (4.6, .04, .6, .62, .58), (3, .08, .68, .8, .66), (1, .1, .72, .84, .68), (-2, .1, .72, .76, .68), (-5, .1, .66, .68, .64), (-6.3, .1, .6, .62, .58)], 18, 2.1, U, D); nose(m, 7.7, ring, 5.7, 'soot', -.06); leg(m, (7.6, 0, -.06), (8.75, 0, -.06), .022); lines(m, ring, (5.66, 3.6, -3.4, -5.6))
    cockpit(m, [(5.3, .1, .56), (4.7, .36, .98), (3.9, .44, 1.2), (3.0, .42, 1.2), (2.3, .34, 1.06)], .5, [(2.5, .38, 1.08), (1, .4, .98), (-1, .34, .92), (-4, .24, .82)], (4.6, 3.6, 2.5), U)
    for k in (1, -1):
        trunk(m, k, [(3.5, .92, .04, .3, .4), (2.4, .98, .02, .4, .42), (0, 1.02, .0, .44, .42), (-3, .8, .02, .4, .36), (-5.2, .5, .06, .3, .28)], U, D, .2, (2.6,), 2.2)
        a = Surf((3.0, k*.9, .02), (-5.0, k*.9, .02), (-1.2, k*2.65, .0), (-5.0, k*2.65, .0), (0, 0, 1), (.62, .34)); a.skin(m, U, D); [a.patch(m, x, x+.012, .1, .97, 'seam') for x in (.5, .97)]; a.patch(m, .1, .96, .9, .985, D, (1,))
        w = Surf((-1.2, k*2.65, 0), (-5.0, k*2.65, 0), (-4.05, k*4.71, -.02), (-5.6, k*4.71, -.02), (0, 0, 1), (.34, .07)); w.skin(m, U, D); w.patch(m, .05, .95, .84, .985, D, (1,)); w.patch(m, .03, .97, .825, .84, 'seam', lift=.02)
        crowns(m, (-3.5, k*3.3, .14), (0, 1, 0), (1, 0, 0), .52); crowns(m, (3.0, k*1.34, .04), (1, 0, 0), (0, 0, 1), .26)
    v = Surf((-1.9, 0, .8), (-6.0, 0, .66), (-5.2, 0, 2.72), (-6.7, 0, 2.72), (0, 1, 0), (.22, .07)); v.skin(m, U, U); v.patch(m, .06, .86, .74, .756, 'seam', lift=.02); v.patch(m, .9, .99, .02, .98, 'dielec'); nozzle(m, 0, .1, [(-6.3, .58), (-6.9, .6), (-7.5, .52)], 'bare'); return speckle(m, U, ('swededark', U), 1.3)

def viggen():
    """The Viggen: canards on the intakes, a great double delta behind them, one huge engine with a slot round its end for the reverser."""
    m = Model(); U, D = 'swedegreen', 'swedeblue'
    ring = body(m, [(5.9, .02, .5, .5, .48), (4.6, .08, .7, .74, .7), (3, .12, .84, .92, .86), (.6, .14, .98, 1.0, .92), (-2.4, .14, .98, .98, .92), (-5, .14, .9, .9, .86), (-6.6, .14, .78, .78, .76)], 20, 2.3, U, D); nose(m, 7.9, ring, 5.9, 'soot', -.1); leg(m, (7.8, 0, -.1), (8.7, 0, -.1), .022); lines(m, ring, (5.86, 4, 1.4, -1.2, -3.6, -5.6))
    cockpit(m, [(5.5, .1, .66), (4.9, .42, 1.12), (4.1, .5, 1.36), (3.2, .48, 1.36), (2.4, .4, 1.22)], .6, [(2.6, .44, 1.24), (1, .5, 1.2), (-1.4, .44, 1.14), (-3.6, .3, 1.06)], (4.7, 3.7, 2.6), U)
    for k in (1, -1):
        trunk(m, k, [(3.3, 1.12, .12, .28, .6), (2.2, 1.14, .12, .4, .62), (0, 1.12, .1, .44, .6), (-2.8, .8, .12, .4, .5)], U, D, .15, (2.1,), 2.6)
        c = Surf((2.6, k*1.36, .56), (-.1, k*1.36, .56), (.5, k*2.72, .56), (-.35, k*2.72, .56), (0, 0, 1), (.16, .05)); c.skin(m, U, D); c.patch(m, .03, .97, .78, .985, D, (1,)); c.patch(m, .03, .97, .765, .78, 'seam', lift=.02)
        w = Surf((1.0, k*1.0, -.42), (-5.6, k*1.0, -.42), (-1.9, k*3.0, -.46), (-5.6, k*3.0, -.46), (0, 0, 1), (.42, .26)); w.skin(m, U, D); t = Surf((-1.9, k*3.0, -.46), (-5.6, k*3.0, -.46), (-4.35, k*5.3, -.5), (-5.75, k*5.3, -.5), (0, 0, 1), (.26, .07)); t.skin(m, U, D)
        for s in (w, t): s.patch(m, .03, .97, .885, .985, D, (1,)); s.patch(m, .03, .97, .87, .885, 'seam', lift=.02)
        crowns(m, (-3.7, k*3.7, -.33), (0, 1, 0), (1, 0, 0), .56); crowns(m, (1.7, k*1.56, .1), (1, 0, 0), (0, 0, 1), .3)
    v = Surf((-2.2, 0, 1.0), (-6.4, 0, .86), (-5.4, 0, 3.8), (-7.3, 0, 3.8), (0, 1, 0), (.26, .08)); v.skin(m, U, U); v.patch(m, .05, .84, .76, .776, 'seam', lift=.02); v.patch(m, .9, .99, .02, .98, 'dielec'); nozzle(m, 0, .14, [(-6.6, .76), (-7.0, .8), (-7.7, .72)], 'bare'); return speckle(m, U, ('swededark', 'swedetan'), 1.6)

def mig25(U='foxgrey', D='pvosilver'):
    """The Foxbat: two boxes of engine with huge slanted mouths, a small high wing and two fins."""
    m = Model(); ring = body(m, [(7.6, .1, .58, .58, .56), (6.0, .14, .72, .74, .7), (4.2, .18, .8, .9, .8), (2, .2, .8, .86, .8), (-2, .2, .8, .74, .8), (-7, .2, .5, .5, .6)], 20, 2.2, U, D); nose(m, 10.4, ring, 7.6, 'soot', .0); leg(m, (10.3, 0, 0), (11.6, 0, 0), .03); lines(m, ring, (7.56, 5.8, 3.2))
    cockpit(m, [(7.1, .1, .7), (6.5, .34, 1.1), (5.8, .42, 1.28), (5.0, .42, 1.28), (4.2, .36, 1.14)], .6, [(4.4, .4, 1.16), (2.6, .42, 1.1), (-1, .4, .98), (-6, .3, .86)], (6.4, 5.3, 4.3), U)
    for k in (1, -1):
        trunk(m, k, [(4.4, 1.32, .0, .5, .92), (3, 1.36, .0, .58, .92), (0, 1.32, .02, .62, .88), (-4, 1.12, .04, .68, .8), (-7.4, .92, .1, .7, .72)], U, D, .9, (2.8, -.8, -4), 5); full_ = Surf((2.6, k*1.5, .74), (-3.3, k*1.5, .74), (-2.35, k*7.0, .12), (-4.25, k*7.0, .12), (0, 0, 1), (.26, .09)); full_.skin(m, U, D); flaps(full_, m, U, .5); [full_.patch(m, a, a+.012, .04, .7, U, (1,), .16) for a in (.38, .66)]
        t = Surf((-5.4, k*1.3, -.1), (-9.0, k*1.3, -.1), (-8.0, k*4.3, -.16), (-9.7, k*4.3, -.16), (0, 0, 1), (.2, .06)); t.skin(m, U, D); v = Surf((-3.6, k*1.2, .74), (-8.8, k*1.2, .66), (-7.7, k*1.62, 3.75), (-9.3, k*1.62, 3.75), (0, k, 0), (.22, .07)); v.skin(m, U, U); v.patch(m, .1, .5, .76, .776, 'seam', lift=.02); v.patch(m, .86, .99, .02, .98, 'dielec'); f = Surf((-5.6, k*1.3, -.62), (-8.6, k*1.3, -.6), (-7.0, k*1.7, -1.4), (-8.6, k*1.7, -1.3), (0, k, 0), (.1, .05)); f.skin(m, D, D)
        star5(m, (-6.9, k*1.52, 2.0), (1, 0, 0), (0, .13*k, .99), .55); star5(m, (-1.7, k*4.4, .56), (0, 1, 0), (1, 0, .0), .62); nozzle(m, k*.88, .1, [(-7.4, .66), (-8.2, .74), (-9.4, .66)], 'bare')
    return m

def su15():
    """The Su-15TM: a slim body between two upright intakes, a cranked delta and a big nose for its radar."""
    m = Model(); U, D = 'pvosilver', 'pvosilver'
    ring = body(m, [(6.6, .04, .62, .62, .6), (5, .08, .7, .74, .7), (3, .1, .74, .84, .74), (0, .1, .74, .78, .74), (-4, .1, .8, .72, .74), (-7.6, .1, .74, .66, .68)], 20, 2.2, U, D); r = nose(m, 9.6, ring, 6.6, 'soot', -.06); leg(m, (9.5, 0, -.06), (10.9, 0, -.06), .026); lines(m, ring, (6.56, 4.8, .8, -2.4, -5.4))
    cockpit(m, [(6.0, .1, .66), (5.4, .36, 1.04), (4.6, .44, 1.24), (3.8, .43, 1.24), (3.0, .36, 1.1)], .56, [(3.2, .4, 1.12), (1.4, .4, 1.04), (-1.6, .34, .96), (-4.4, .26, .88)], (5.3, 4.1, 3.1), U)
    for k in (1, -1):
        trunk(m, k, [(3.4, 1.06, .02, .3, .66), (2.2, 1.06, .02, .4, .68), (-1, 1.0, .02, .46, .66), (-4, .74, .06, .44, .56)], U, D, .0, (1.9, -.6), 4)
        w = Surf((1.7, k*1.2, -.22), (-5.2, k*1.2, -.22), (-2.4, k*3.2, -.28), (-5.35, k*3.2, -.28), (0, 0, 1), (.32, .2)); w.skin(m, U, D); o = Surf((-2.4, k*3.2, -.28), (-5.35, k*3.2, -.28), (-3.9, k*4.67, -.32), (-5.5, k*4.67, -.32), (0, 0, 1), (.2, .07)); o.skin(m, U, D); w.patch(m, .05, .95, .84, .985, D, (1,)); o.patch(m, .05, .95, .8, .985, D, (1,))
        t = Surf((-6.0, k*.7, -.3), (-8.4, k*.7, -.3), (-8.1, k*2.95, -.36), (-9.5, k*2.95, -.36), (0, 0, 1), (.16, .05)); t.skin(m, U, D); star5(m, (-3.6, k*2.5, -.06), (0, 1, 0), (1, 0, 0), .55); nozzle(m, k*.4, .08, [(-7.5, .44), (-8.1, .44), (-8.7, .39)], 'bare')
    v = Surf((-3.4, 0, .8), (-7.8, 0, .7), (-6.9, 0, 3.05), (-8.9, 0, 3.05), (0, 1, 0), (.22, .07)); v.skin(m, U, U); v.patch(m, .06, .8, .74, .756, 'seam', lift=.02); v.patch(m, .87, .99, .02, .98, 'dielec'); star5(m, (-7.1, 0, 1.75), (1, 0, 0), (0, 0, 1), .5); [star5(m, (-7.1, s*.1, 1.75), (1, 0, 0), (0, 0, 1), .5) for s in (1, -1)]; return m

def voodoo():
    """The CF-101B Voodoo: two seats, triangular mouths in the wing roots, a cranked wing and the tailplane at the top of the fin."""
    m = Model(); U, D = 'voodoo', 'voodoo'
    ring = body(m, [(7.4, -.06, .56, .54, .54), (6, 0, .74, .78, .76), (4, .06, .86, .98, .88), (1.4, .08, .96, .94, .9), (-2, .1, .96, .86, .86), (-4.4, .26, .84, .7, .7), (-6.6, .46, .5, .5, .44), (-9.2, .58, .2, .3, .2)], 20, 2.3, U, D); nose(m, 10.3, ring, 7.4, 'soot', -.16); lines(m, ring, (7.36, 5.6, 2, -1, -3.6))
    cockpit(m, [(7.0, .1, .62), (6.3, .42, 1.06), (5.4, .52, 1.34), (4.2, .52, 1.38), (3.0, .5, 1.32), (2.2, .42, 1.2)], .62, [(2.4, .46, 1.22), (.8, .48, 1.12), (-1.6, .42, 1.02), (-4, .3, .96)], (6.2, 5.0, 3.8, 2.4), U)
    for k in (1, -1):
        trunk(m, k, [(2.6, 1.3, -.1, .44, .4), (1.4, 1.2, -.12, .54, .46), (-1, .92, -.16, .58, .54), (-3.6, .64, -.18, .56, .54), (-4.6, .58, -.18, .54, .52)], U, D, .6, (1, -2), 2.4)
        w = Surf((2.4, k*1.2, -.14), (-3.0, k*1.2, -.14), (-.1, k*3.5, -.16), (-3.1, k*3.5, -.16), (0, 0, 1), (.28, .16)); w.skin(m, U, D); o = Surf((-.1, k*3.5, -.16), (-3.1, k*3.5, -.16), (-2.25, k*6.05, -.18), (-3.85, k*6.05, -.18), (0, 0, 1), (.16, .06)); o.skin(m, U, D); w.patch(m, .05, .95, .8, .985, D, (1,)); o.patch(m, .05, .95, .76, .985, D, (1,))
        t = Surf((-7.8, k*.06, 3.05), (-9.7, k*.06, 3.05), (-9.0, k*2.75, 3.4), (-10.0, k*2.75, 3.4), (0, 0, 1), (.16, .05)); t.skin(m, U, D); nozzle(m, k*.56, -.18, [(-4.6, .52), (-5.2, .54), (-6.1, .48)], 'bare')
        m.poly([(4.6, k*.9, .1), (3.4, k*.98, .1), (3.4, k*.98, .3), (4.6, k*.9, .3)], 'acered'); m.poly([(4.6, k*.905, .16), (3.4, k*.985, .16), (3.4, k*.985, .24), (4.6, k*.905, .24)], 'linewhite')
    v = Surf((-4.0, 0, .9), (-8.2, 0, .8), (-7.7, 0, 3.55), (-9.6, 0, 3.55), (0, 1, 0), (.26, .1)); v.skin(m, U, U); v.patch(m, .05, .7, .76, .776, 'seam', lift=.02); [m.poly([(a, s*.15, z), (a-1.4, s*.15, z), (a-1.4, s*.15, z+.8), (a, s*.15, z+.8)], c) for s in (1, -1) for a, z, c in ((-6.2, 1.6, 'linewhite'),)]; [m.poly([(a, s*.16, 1.6), (a-.38, s*.16, 1.6), (a-.38, s*.16, 2.4), (a, s*.16, 2.4)], 'acered') for s in (1, -1) for a in (-6.2, -7.22)]; return m

def f5(U='norgesilver', D='norgesilver'):
    """The Freedom Fighter: a needle with short straight wings, tanks at their tips and two small engines."""
    m = Model(); ring = body(m, [(5.6, -.08, .34, .34, .34), (4.4, .0, .48, .52, .5), (2.6, .06, .54, .66, .6), (0, .06, .5, .6, .6), (-3, .08, .62, .56, .54), (-5.6, .1, .56, .44, .46)], 18, 2.4, U, D); nose(m, 7.0, ring, 5.6, U, -.2); leg(m, (6.9, 0, -.2), (7.7, 0, -.2), .02); lines(m, ring, (5.56, 4, 1.8, -1.6, -4))
    cockpit(m, [(4.9, .1, .46), (4.3, .32, .86), (3.6, .38, 1.04), (2.8, .38, 1.04), (2.0, .3, .92)], .42, [(2.2, .34, .94), (.6, .34, .86), (-1.6, .26, .78), (-3.6, .2, .7)], (4.2, 3.2, 2.1), U)
    for k in (1, -1):
        trunk(m, k, [(1.5, .66, -.02, .2, .32), (.6, .68, -.02, .26, .34), (-1.6, .64, .0, .28, .34), (-4, .44, .04, .28, .32)], U, D, .15, (.4,), 3); w = Surf((.9, k*.7, -.36), (-2.4, k*.7, -.36), (-.95, k*3.7, -.36), (-1.85, k*3.7, -.36), (0, 0, 1), (.18, .07)); w.skin(m, U, D); flaps(w, m, U, .5)
        loft(m, [oval(x, k*3.95, -.36, r, r, r, 12, 2) for x, r in ((2.9, .015), (2.4, .11), (1.7, .21), (.8, .27), (.0, .27), (-.7, .215), (-1.4, .205), (-2.1, .25), (-2.8, .20), (-3.4, .10), (-3.8, .015))], lambda i, n: U); t = Surf((-3.9, k*.6, -.1), (-5.7, k*.6, -.1), (-5.4, k*2.15, -.22), (-6.2, k*2.15, -.22), (0, 0, 1), (.12, .04)); t.skin(m, U, D); nozzle(m, k*.3, .04, [(-5.6, .3), (-6.0, .3), (-6.5, .26)], 'bare')
        m.box((4.4, k*.3-.03, .34), (5.4, k*.3+.03, .4), 'hole')
    v = Surf((-2.4, 0, .64), (-5.6, 0, .56), (-5.0, 0, 2.6), (-6.1, 0, 2.6), (0, 1, 0), (.16, .06)); v.skin(m, U, U); v.patch(m, .06, .6, .74, .756, 'seam', lift=.02); v.patch(m, .9, .99, .02, .98, 'dielec'); return m

def f5e():
    """The Tiger II, after photographs of the aircraft of Taiwan in museums: a broader body than the F-5A, a longer nose for the radar, large strakes before the wings, and rails instead of tanks at their tips."""
    m = Model(); U, D = 'seatan', 'snowy'; ring = body(m, [(5.7, -.1, .36, .34, .36), (4.6, .0, .5, .52, .52), (2.7, .06, .58, .66, .62), (0, .06, .56, .6, .62), (-3, .08, .66, .56, .56), (-5.6, .1, .6, .44, .47)], 18, 2.4, U, D); nose(m, 7.65, ring, 5.7, 'low35', -.22); leg(m, (7.55, 0, -.22), (8.2, 0, -.22), .02); lines(m, ring, (5.66, 4.1, 1.8, -1.6, -4))
    cockpit(m, [(4.95, .1, .47), (4.35, .33, .88), (3.65, .39, 1.06), (2.85, .39, 1.06), (2.05, .31, .94)], .42, [(2.25, .35, .96), (.6, .35, .88), (-1.6, .27, .79), (-3.6, .2, .7)], (4.25, 3.25, 2.15), U)
    for k in (1, -1):
        trunk(m, k, [(1.7, .74, -.02, .24, .37), (.7, .76, -.02, .3, .39), (-1.6, .71, .0, .31, .37), (-4, .48, .04, .3, .34)], U, D, .15, (.4,), 3); w = Surf((.95, k*.74, -.36), (-2.45, k*.74, -.36), (-.75, k*4.0, -.36), (-1.75, k*4.0, -.36), (0, 0, 1), (.18, .07)); w.skin(m, U, D); flaps(w, m, U, .5)
        Surf((3.0, k*.62, -.28), (.3, k*.62, -.34), (.95, k*1.45, -.36), (.3, k*1.45, -.36), (0, 0, 1), (.05, .05)).skin(m, U, D); loft(m, [oval(x, k*4.05, -.36, r, r, r, 10, 2) for x, r in ((.5, .02), (.3, .06), (-2.0, .06), (-2.1, .02))], lambda i, n: U)
        t = Surf((-3.9, k*.62, -.1), (-5.7, k*.62, -.1), (-5.4, k*2.15, -.22), (-6.2, k*2.15, -.22), (0, 0, 1), (.12, .04)); t.skin(m, U, D); nozzle(m, k*.32, .04, [(-5.6, .32), (-6.0, .32), (-6.5, .28)], 'bare'); m.box((4.5, k*.3-.03, .36), (5.4, k*.3+.03, .42), 'hole')
    v = Surf((-2.4, 0, .64), (-5.6, 0, .56), (-5.0, 0, 2.6), (-6.1, 0, 2.6), (0, 1, 0), (.16, .06)); v.skin(m, U, U); v.patch(m, .06, .6, .74, .756, 'seam', lift=.02); v.patch(m, .9, .99, .02, .98, 'dielec'); return speckle(m, U, SEA, 1.5)

def f111():
    """The Aardvark: a wide flat nose with two seats abreast, high swinging wings, quarter-round mouths tucked under them."""
    m = Model(); U, D = 'seatan', 'night'
    ring = body(m, [(8.6, -.06, .66, .6, .6), (7.2, .02, .86, .84, .78), (5.4, .08, 1.02, .98, .92), (3, .12, 1.14, .9, .92), (0, .12, 1.2, .78, .86), (-3.5, .12, 1.2, .7, .8), (-7, .12, 1.0, .6, .68), (-8.6, .12, .6, .4, .5)], 22, 2.7, U, D); nose(m, 12.3, ring, 8.6, 'night', -.2); leg(m, (12.2, 0, -.2), (13.0, 0, -.2), .022); lines(m, ring, (8.56, 7, 4.6, 1.8, -1.6, -5))
    cockpit(m, [(7.8, .16, .64), (7.0, .6, 1.02), (6.1, .8, 1.26), (5.2, .84, 1.34), (4.2, .7, 1.2)], .55, [(4.4, .74, 1.22), (3, .7, 1.12), (0, .5, .98), (-4, .3, .84)], (6.6, 4.4), U); m.box((4.5, -.03, 1.0), (7.0, .03, 1.38), U)
    for k in (1, -1):
        trunk(m, k, [(2.2, 1.35, -.34, .34, .5), (1, 1.32, -.36, .46, .56), (-2, 1.0, -.34, .66, .66), (-5.4, .84, -.22, .68, .66), (-7.8, .82, -.12, .62, .62)], U, D, .3, (0, -3), 2.6); plate(m, k, [(5.0, 1.0), (3.4, 1.7), (1.9, 2.5), (.2, 2.7), (-2.2, 2.4), (-5.8, 1.7)], U, D, .74, .9, .16)
        t = Surf((-5.4, k*1.5, .02), (-9.6, k*1.5, .02), (-9.2, k*4.4, -.04), (-11.0, k*4.4, -.04), (0, 0, 1), (.2, .06)); t.skin(m, U, D); f = Surf((-6.2, k*1.1, -.7), (-8.4, k*1.1, -.7), (-7.2, k*1.35, -1.25), (-8.4, k*1.35, -1.25), (0, k, 0), (.08, .04)); f.skin(m, D, D); nozzle(m, k*.78, -.1, [(-7.8, .6), (-8.4, .62), (-9.6, .52)], 'bare'); full(m, (3.2, k*1.17, .1), (1, 0, 0), (0, 0, 1), .32)
    v = Surf((-4.4, 0, .82), (-9.2, 0, .7), (-8.3, 0, 3.4), (-10.0, 0, 3.4), (0, 1, 0), (.26, .09)); v.skin(m, U, U); v.patch(m, .06, .74, .76, .776, 'seam', lift=.02); v.patch(m, .9, .99, .02, .98, 'dielec'); return speckle(m, U, SEA, 1.6)
def f111wing(k):
    """One wing on its pivot, spread to 16 degrees; view.rs turns it back."""
    m = Model(); w = Surf((1.0, k*-.6, 0), (-2.2, k*-.6, 0), (-1.5, k*7.2, -.14), (-2.6, k*7.2, -.14), (0, 0, 1), (.3, .09)); w.skin(m, 'seatan', 'night'); flaps(w, m, 'seatan', .86); full(m, w.at(.62, .4, 1, .03), (1, 0, 0), (0, 1, 0), .46) if k < 0 else None; return speckle(m, 'seatan', SEA, 1.4)

def su24():
    """The Fencer: two seats abreast like the Aardvark, but with upright square intakes on a slab of a body, and white underneath."""
    m = Model(); U, D = 'foxgrey', 'snowy'
    ring = body(m, [(7.8, .0, .6, .56, .56), (6.4, .06, .8, .78, .72), (4.8, .1, .94, .92, .84), (2.4, .14, 1.0, .84, .84), (0, .14, 1.0, .74, .8), (-4, .14, 1.0, .66, .76), (-7.4, .14, .8, .56, .64)], 22, 3, U, D); nose(m, 10.4, ring, 7.8, 'snowy', -.1); [leg(m, (10.3, 0, z), (12.0, 0, z*1.4), .028) for z in (-.1,)]; lines(m, ring, (7.76, 6.2, 3.8, 1, -2.4, -5.4))
    cockpit(m, [(7.0, .14, .7), (6.3, .56, 1.06), (5.4, .76, 1.3), (4.5, .78, 1.36), (3.6, .66, 1.22)], .58, [(3.8, .7, 1.24), (2.2, .66, 1.12), (-.6, .5, 1.0), (-4, .3, .88)], (5.9, 3.8), U); m.box((3.9, -.03, 1.0), (6.3, .03, 1.4), U)
    for k in (1, -1):
        trunk(m, k, [(3.4, 1.42, .06, .26, .66), (2.2, 1.44, .04, .36, .7), (-.6, 1.3, .02, .52, .72), (-4, .96, .04, .62, .68), (-7.0, .76, .1, .6, .6)], U, D, .1, (1.8, -2.4), 5); plate(m, k, [(3.0, 1.3), (1.9, 2.0), (.8, 2.7), (-.6, 2.8), (-2.6, 2.4), (-4.8, 1.6)], U, D, .76, .9, .16)
        t = Surf((-5.8, k*1.3, .06), (-9.2, k*1.3, .06), (-8.6, k*3.9, 0), (-10.2, k*3.9, 0), (0, 0, 1), (.18, .06)); t.skin(m, U, D); f = Surf((-5.4, k*1.1, -.6), (-7.8, k*1.1, -.6), (-6.4, k*1.4, -1.3), (-7.8, k*1.4, -1.3), (0, k, 0), (.08, .04)); f.skin(m, D, D); nozzle(m, k*.74, .1, [(-7.0, .58), (-7.7, .62), (-8.8, .52)], 'bare'); [m.box((x, k*1.8-.03, -.2), (x+.22, k*1.8+.03, .3), 'plared') for x in (2.7,)]
    v = Surf((-4.2, 0, .86), (-8.8, 0, .74), (-7.9, 0, 3.7), (-9.7, 0, 3.7), (0, 1, 0), (.26, .09)); v.skin(m, U, U); v.patch(m, .06, .74, .76, .776, 'seam', lift=.02); v.patch(m, .88, .99, .02, .98, 'dielec'); [star5(m, (-7.7, s*.13, 2.2), (1, 0, 0), (0, 0, 1), .62) for s in (1, -1)]; return m
def su24wing(k):
    m = Model(); w = Surf((.95, k*-.6, 0), (-1.9, k*-.6, 0), (-1.1, k*6.0, -.14), (-2.2, k*6.0, -.14), (0, 0, 1), (.28, .09)); w.skin(m, 'foxgrey', 'snowy'); flaps(w, m, 'foxgrey', .84); star5(m, w.at(.6, .42, 1, .03), (0, k, 0), (1, 0, 0), .5); return m

def su17():
    """The Fitter: a plain tube with a cone in its mouth, tubes along its back, and wings of which only the outer half swings."""
    m = Model(); U, D = 'seatan', 'flankdn'
    ring = body(m, [(7.7, 0, .52, .52, .52), (6.6, 0, .64, .64, .64), (4.6, .02, .72, .74, .72), (1.6, .04, .76, .78, .76), (-2, .06, .78, .78, .78), (-5, .08, .76, .74, .74), (-7.0, .1, .66, .66, .66)], 20, 2, U, D); lip = ring(7.7); mid = np.mean(lip, 0); inn = [tuple(mid+(np.array(q)-mid)*.86+[-.05, 0, 0]) for q in lip]; deep = [tuple(mid+(np.array(q)-mid)*.6+[-1.4, 0, 0]) for q in lip]; loft(m, [lip, inn], 'bare'); loft(m, [inn, deep], 'hole', [deep]); loft(m, [oval(x, 0, 0, r, r, r, 14, 2) for x, r in ((8.7, .02), (8.1, .2), (7.4, .33), (6.6, .36))], 'soot'); [leg(m, (7.3, s*.3, .5), (10.0, s*.3, .56), .024) for s in (1, -1)]; lines(m, ring, (6.5, 5, 2.6, -.4, -3.4, -5.6))
    cockpit(m, [(5.7, .1, .72), (5.1, .36, 1.08), (4.3, .44, 1.3), (3.5, .43, 1.3), (2.7, .36, 1.16)], .6, [(2.9, .4, 1.18), (1, .42, 1.12), (-2, .36, 1.04), (-4.6, .24, .94)], (5.0, 3.8, 2.8), U); [loft(m, [oval(x, s*.42, .72, r, r, r, 8, 2) for x, r in ((2.6, .02), (2.2, .09), (-3.4, .09), (-3.8, .02))], U) for s in (1, -1)]
    for k in (1, -1):
        w = Surf((2.2, k*.7, -.12), (-3.1, k*.7, -.12), (-1.5, k*3.2, -.2), (-3.4, k*3.2, -.2), (0, 0, 1), (.32, .22)); w.skin(m, U, D); w.patch(m, .05, .95, .78, .985, D, (1,)); [w.patch(m, a, a+.014, .0, .8, U, (1,), .2) for a in (.72, .98)]
        t = Surf((-5.2, k*.6, -.06), (-7.6, k*.6, -.06), (-7.4, k*2.6, -.1), (-8.6, k*2.6, -.1), (0, 0, 1), (.15, .05)); t.skin(m, U, D); m.box((2.4, k*.8-.05, -.28), (4.2, k*.8+.05, -.08), 'hole')
    v = Surf((-3.4, 0, .84), (-7.4, 0, .72), (-6.6, 0, 3.0), (-8.4, 0, 3.0), (0, 1, 0), (.2, .07)); v.skin(m, U, U); v.patch(m, .06, .8, .76, .776, 'seam', lift=.02); v.patch(m, .87, .99, .02, .98, 'dielec'); [star5(m, (-6.7, s*.11, 1.8), (1, 0, 0), (0, 0, 1), .5) for s in (1, -1)]; nozzle(m, 0, .1, [(-7.0, .64), (-7.6, .64), (-8.4, .56)], 'bare'); return speckle(m, U, SEA, 1.3)
def su17wing(k):
    m = Model(); w = Surf((.9, k*-.3, 0), (-1.7, k*-.3, 0), (-.7, k*3.9, -.06), (-1.8, k*3.9, -.06), (0, 0, 1), (.2, .07)); w.skin(m, 'seatan', 'flankdn'); flaps(w, m, 'flankdn', .8); star5(m, w.at(.5, .42, 1, .03), (0, k, 0), (1, 0, 0), .42); return speckle(m, 'seatan', SEA, 1.2)

def repaint(make, swap, drop=()):
    """The same aircraft in other colours, without the markings in `drop`."""
    m = Model(); m.p = [(*q[:3], swap.get(q[3], q[3]), *q[4:]) if q[0] == 'p' else q for q in make().p if q[0] != 'p' or q[3] not in drop]; return m
GULL = {k: 'gull' for k in ('seatan', 'seagreen', 'seadark')}
add_ramps(gull=ramp('3e444a', '848a8c', 'b6baba', 'dcdedc'), flapwhite=ramp('6d7078', 'b3b5b4', 'e3e2da', 'fbfaf2'), sundown=flat('d8a21c'))
def f4j():
    """The Navy Phantom in light gull grey over white, with a coloured fin."""
    m = repaint(lambda: fleet_f4(True), GULL); v = Surf((-3.6, 0, .85), (-8.6, 0, .66), (-7.6, 0, 2.95), (-9.1, 0, 2.95), (0, 1, 0), (.19, .08)); v.patch(m, .5, .88, .02, .74, 'starblue', lift=.03); v.patch(m, .62, .72, .02, .74, 'swedeyellow', lift=.04); return m
def f14a():
    """The first Tomcat in gull grey over white, black fins and gold tips, as in 1975."""
    return repaint(fleet_f14, dict(cat='gull', lower='snowy'))
def f14awing(k): return repaint(lambda: f14wing(k, 'flapwhite'), dict(cat='gull', lower='snowy'))
def f13():
    """The first MiG-21: a thin back, a small cone, a narrow fin and bare metal."""
    return mig21(lambda m, p, u, v, r: star5(m, p, u, v, r), 'pf')
def bis21(): return mig21(lambda m, p, u, v, r: star5(m, p, u, v, r), 'mf')

MODELS = dict(draken=draken, viggen=viggen, mig25=mig25, su15=su15, voodoo=voodoo, f5=f5, f5e=f5e, gear35=lambda: legs(4.6, -.9, 1.6, .36, -.4, 'swedeblue', 1.4), gear37=lambda: legs(4.3, -1.6, 2.0, .36, -.4, 'swedeblue', 1.9, True), gear25=lambda: legs(5.6, -1.3, 1.95, .55, -.5, 'pvosilver', 1.5, True), gear15s=lambda: legs(5.0, -1.8, 2.0, .44, -.4, 'pvosilver', 1.9), gear101=lambda: legs(6.0, -1.3, 3.0, .4, -.3, 'voodoo', 2.8, True), gear5=lambda: legs(3.9, -.9, 1.6, .3, -.3, 'norgesilver', 1.5),
              f111=f111, f111r=lambda: f111wing(1), f111l=lambda: f111wing(-1), su24=su24, su24r=lambda: su24wing(1), su24l=lambda: su24wing(-1), su17=su17, su17r=lambda: su17wing(1), su17l=lambda: su17wing(-1), f4j=f4j, f14a=f14a, f14ar=lambda: f14awing(1), f14al=lambda: f14awing(-1), f13=f13, bis21=bis21, gear111=lambda: legs(6.8, -.6, 1.5, .6, -.5, 'night', 1.3, True), gear24=lambda: legs(6.0, -1.6, 1.7, .46, -.5, 'snowy', 1.5, True), gear17s=lambda: legs(5.2, -.9, 1.9, .42, -.3, 'flankdn', 1.8))

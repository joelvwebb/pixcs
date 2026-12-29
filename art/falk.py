"""The aircraft and ships of the Falklands War of 1982, for the outside view. Metres, nose along +x, +y is the right wing, the wheels touch the ground at z = -1.97. Lengths and spans are the real ones; the shapes were checked against photographs."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, leg, wheel
from fleet import lines, speckle, legs, nose, trunk, a4, GROUND
from red import body, cockpit
from modern import jet
from polar import repaint
from korea import swept
from gulf import sides
add_ramps(gr3green=ramp('18201c', '35443a', '55665a', '80907e'), gr3grey=ramp('1f262b', '414d55', '616e76', '8d999d'), argtan=ramp('3c2c1e', '76593c', 'a07f58', 'cdb087'), arggreen=ramp('161d16', '333f2e', '505d42', '7b8866'), argsky=ramp('444e54', '87949a', 'b3bfc2', 'dfe6e3'),
          armada=ramp('1a2028', '363f4a', '535e6a', '7f8a94'), idyellow=ramp('5a430c', 'a98216', 'e0b428', 'f6dc72'), lens82=ramp('0c1420', '1c3448', '3a6478', '8ab4bc'))

def gr3():
    """The Harrier GR.3: the low canopy of the first Harriers, and a long flat snout with a laser behind its glass."""
    U = 'gr3green'
    m = jet(U, U, [(5.6, -.02, .34, .3, .34), (4.7, .02, .5, .5, .5), (3.4, .06, .66, .74, .62), (1.8, .06, .8, .84, .66), (-.6, .06, .8, .72, .64), (-3, .06, .58, .6, .52), (-5.4, .14, .32, .4, .32), (-7.0, .22, .14, .18, .14)], (6.3, -.04), [(4.6, .1, .5), (4.0, .4, .86), (3.3, .5, 1.12), (2.6, .5, 1.18), (1.9, .4, 1.06)], [(2.1, .46, 1.06), (.8, .5, .98), (-1.4, .42, .84), (-4, .26, .68)], (3.6,),
            T=[(2.4, 1.02, .04, .48, .74), (1.6, 1.04, .04, .52, .76), (-.2, .94, .0, .42, .66), (-2.2, .64, .04, .28, .5)], rake=.1, tsq=2.1, wings=[(1.1, -2.3, .6, .78, -1.8, -2.9, 3.87, .1, (.3, .08), .6), (-4.9, -6.5, .3, .26, -6.0, -7.1, 2.1, -.3, (.13, .04))], fins=[(-3.9, -6.2, 0, .46, -5.6, -7.0, 0, 2.3, (.17, .06))], base=.5, radome=U, tx=(.8,), pitot=False)
    f = Surf((-4.4, 0, -.2), (-5.8, 0, -.12), (-5.2, 0, -.9), (-5.9, 0, -.8), (0, 1, 0), (.06, .03)); f.skin(m, U, U)
    c = lambda x, w, h, z=-.04: oval(x, 0, z, w, h, h, 16, 3); loft(m, [c(5.55, .35, .32), c(6.6, .27, .24), c(7.12, .2, .18)], U, [c(7.12, .2, .18)]); [m.poly([(7.14, y*.02, -.16), (7.14, y*.17, -.16), (7.14, y*.17, .08), (7.14, y*.02, .08)], 'lens82') for y in sides]; leg(m, (6.4, 0, .16), (7.4, 0, .26), .02, 'store')
    loft(m, [oval(x, 0, 2.36, r, r, r, 10, 2) for x, r in ((-5.5, .04), (-5.8, .11), (-7.3, .11), (-7.5, .04))], U)      # the warning receiver on the fin
    return speckle(m, U, ('gr3grey', 'gr3green'), 1.7)

def etendard():
    """The Super Etendard: dark grey over white, a nose that droops round its radar, a cross for a tail."""
    U, D = 'armada', 'snowy'
    return jet(U, D, [(5.5, -.12, .4, .42, .42), (4.4, .0, .54, .6, .56), (2.9, .08, .62, .74, .64), (1.0, .1, .68, .72, .7), (-1.6, .1, .68, .66, .68), (-4.2, .14, .54, .56, .54), (-6.0, .16, .46, .46, .46)], (7.25, -.3), [(4.6, .1, .52), (4.0, .36, .92), (3.3, .44, 1.16), (2.5, .42, 1.18), (1.8, .32, 1.04)], [(2.0, .38, 1.04), (.6, .38, .94), (-2, .3, .82), (-4.4, .22, .72)], (3.7,),
               T=[(2.5, .78, .06, .34, .5), (1.6, .84, .06, .4, .54), (-.8, .78, .06, .36, .54), (-3.4, .5, .1, .28, .46)], rake=.12, tsq=2.3, wings=[(2.0, -2.5, .6, -.06, -2.2, -3.8, 4.8, -.24, (.26, .08), .55, U), (-4.6, -6.0, .06, 1.3, -5.9, -6.8, 1.85, 1.3, (.1, .04))], fins=[(-2.6, -6.0, 0, .66, -5.2, -6.9, 0, 2.5, (.18, .06))], pipes=[(0, .16, [(-6.0, .44), (-6.3, .42), (-6.8, .36)])], radome='seam', seams=(5.47, 3.9, .9, -1.4, -3.9), tx=(.8,), pipe='bare')

def delta(snout, U='argtan', D='argsky'):
    """The Dassault delta: half cones in the mouths, a wing like a paper dart, no tailplane. `snout` is the nose: stations, tip."""
    m = jet(U, D, snout[0]+[(2.4, .08, .56, .7, .58), (.4, .1, .62, .72, .62), (-2.6, .1, .7, .66, .66), (-5.2, .1, .62, .6, .6), (-6.3, .1, .54, .54, .54)], snout[1], [(4.7, .1, .5), (4.1, .34, .86), (3.4, .42, 1.06), (2.6, .4, 1.06), (1.9, .32, .94)], [(2.1, .36, .96), (.6, .38, .92), (-1.8, .32, .84), (-4.2, .24, .78)], (3.8, 2.1), T=[(2.5, .84, .06, .34, .5), (1.5, .9, .06, .4, .56), (-1, .82, .08, .42, .56), (-3.8, .5, .1, .3, .46)], rake=0, tsq=2.4,
            wings=[(1.9, -4.7, .7, -.34, -4.0, -4.75, 4.11, -.42, (.3, .05), .52, U)], fins=[(-1.9, -6.0, 0, .7, -5.4, -6.8, 0, 2.55, (.2, .06))], pipes=[(0, .1, [(-6.3, .5), (-6.7, .5), (-7.2, .42)])], seams=(snout[0][0][0]-.03, 3.6, .2, -2.8, -4.9), tx=(.2,), pipe='bare', radome=snout[2], pitot=False)
    for k in sides: m.ball((2.62, k*.7, .06), .26, U)
    return m
def dagger():
    """The Dagger, Israel's copy of the Mirage 5: a long thin nose with hardly a radar in it, yellow bands so that its own side holds its fire."""
    m = delta(([(5.4, -.1, .38, .36, .36), (4.0, .02, .5, .56, .52)], (8.1, -.3), 'argtan')); leg(m, (7.0, 0, -.42), (8.6, 0, -.46), .025, 'store')
    for k in sides: w = Surf((1.9, k*.7, -.34), (-4.7, k*.7, -.34), (-4.0, k*4.11, -.42), (-4.75, k*4.11, -.42), (0, 0, 1), (.3, .05)); w.patch(m, .52, .66, .02, .7, 'idyellow', (1,), lift=.03)
    return speckle(m, 'argtan', ('arggreen', 'argtan'), 1.8)
def mirage3():
    """The Mirage IIIEA: a black cone over the Cyrano radar and the Doppler blister under the nose."""
    m = delta(([(5.3, -.04, .46, .46, .46), (4.0, .02, .54, .58, .54)], (7.55, -.12), 'black')); loft(m, [oval(x, 0, -.44, w, .06, h, 12, 2.4) for x, w, h in ((5.0, .05, .03), (4.6, .2, .16), (3.6, .22, .18), (3.1, .06, .04))], 'argsky'); leg(m, (7.5, 0, -.12), (8.2, 0, -.12), .02, 'store'); return speckle(m, 'argtan', ('arggreen', 'argtan'), 1.8)

def pucara():
    """The Pucara: two seats under one long glass that slopes to the nose, two turboprops on a straight wing, and a tail like a T."""
    U, D = 'argtan', 'argsky'; m = Model()
    ring = body(m, [(5.6, -.36, .34, .34, .34), (4.6, -.24, .48, .5, .5), (3.4, -.08, .56, .66, .64), (1.6, .02, .58, .78, .72), (-.6, .06, .56, .72, .72), (-3.2, .2, .4, .5, .52), (-5.8, .42, .22, .28, .3), (-6.9, .5, .1, .12, .14)], 20, 2.3, U, D); nose(m, 6.95, ring, 5.6, U, -.5); lines(m, ring, (5.57, 4.2, .2, -2.2, -4.6))
    cockpit(m, [(4.7, .1, .2), (4.0, .4, .62), (3.2, .5, .98), (2.0, .53, 1.26), (.8, .5, 1.3), (-.1, .36, 1.08)], .4, [(.2, .42, 1.08), (-1.4, .36, .84), (-3.6, .26, .66)], (3.5, 2.3, 1.1), U)
    [leg(m, (x-.2, k*.52, -.42), (x+.7, k*.54, -.44), .03, 'soot') for k in sides for x in (3.5,)]; [m.box((2.4, min(k*.53, k*.6), z), (3.5, max(k*.53, k*.6), z+.07), 'soot') for k in sides for z in (-.1, .08)]; m.box((3.1, -.3, -.92), (4.6, .3, -.68), D)      # two cannon under the seat, four machine guns in the sides
    for k in sides:
        a = Surf((1.15, k*.45, -.42), (-1.25, k*.45, -.42), (1.05, k*2.35, -.36), (-1.2, k*2.35, -.36), (0, 0, 1), (.36, .33)); a.skin(m, U, D); w = Surf((1.05, k*2.35, -.36), (-1.2, k*2.35, -.36), (.62, k*7.1, .06), (-.72, k*7.1, .06), (0, 0, 1), (.33, .16)); w.skin(m, U, D); w.patch(m, .04, .5, .74, .76, 'seam', lift=.02); w.patch(m, .54, .98, .74, .76, 'seam', lift=.02); w.patch(m, .5, .62, .02, .7, 'idyellow', (1,), lift=.02)
        t = Surf((.62, k*7.1, .06), (-.72, k*7.1, .06), (.1, k*7.25, .1), (-.5, k*7.25, .1), (0, 0, 1), (.16, .04)); t.skin(m, U, D)
        c = lambda x, w, u, d, z=0: oval(x, k*2.4, z, w, u, d, 14, 2.3); loft(m, [c(2.85, .2, .2, .24), c(2.5, .34, .34, .46), (c(1.2, .42, .4, .56)), c(-.8, .38, .3, .56, -.1), c(-2.2, .16, .12, .2, -.26)], lambda i, n: U if i < n/2-.5 else D, [c(2.85, .2, .2, .24), c(-2.2, .16, .12, .2, -.26)]); m.poly([(2.62, k*2.4-.2, -.24), (2.62, k*2.4+.2, -.24), (2.5, k*2.4+.24, -.46), (2.5, k*2.4-.24, -.46)], 'hole'); loft(m, [oval(x, k*2.4, 0, r, r, r, 10, 2) for x, r in ((2.8, .19), (3.0, .18), (3.35, .04))], 'soot'); leg(m, (.7, k*2.86, .06), (.1, k*3.0, .08), .09, 'bare')
        s = Surf((-5.9, k*.04, 2.62), (-6.95, k*.04, 2.62), (-6.1, k*2.35, 2.62), (-6.9, k*2.35, 2.62), (0, 0, 1), (.13, .06)); s.skin(m, U, D); s.patch(m, .03, .97, .66, .68, 'seam', lift=.02)
    v = Surf((-4.2, 0, .55), (-6.9, 0, .5), (-5.8, 0, 2.6), (-7.05, 0, 2.6), (0, 1, 0), (.2, .12)); v.skin(m, U, U); v.patch(m, .06, .94, .7, .72, 'seam', lift=.02); return speckle(m, U, ('arggreen', 'argtan'), 1.7)
def a4b():
    """The A-4B of the Fifth Air Brigade, in brown and green."""
    m = repaint(a4, dict(dove='argtan', snowy='argsky'), ('starblue', 'scarlet', 'linewhite'))
    up = lambda q: q[0] == 'p' and q[3] == 'argsky' and (lambda c: abs(c[1]) > .75 and c[0] < 0 and c[2] > -.355+(abs(c[1])-.5)*.038)(np.mean(q[1], 0)); m.p = [(*q[:3], 'argtan', *q[4:]) if up(q) else q for q in m.p]      # the flaps are not white on top, as they are in the American Navy
    for k in sides: w = Surf((2.2, k*.5, -.36), (-2.35, k*.5, -.36), (-1.15, k*4.15, -.22), (-2.1, k*4.15, -.22), (0, 0, 1), (.24, .08)); w.patch(m, .5, .64, .03, .7, 'idyellow', (1,), lift=.03)
    return speckle(m, 'argtan', ('arggreen', 'argtan'), 1.5)
def gearpucara():
    m = Model(); z = GROUND+.3; leg(m, (4.3, 0, -.8), (4.5, 0, z), .08); leg(m, (3.6, 0, -.8), (4.42, 0, z+.5), .04); wheel(m, 4.5, 0, z, .3, .2)
    for s in sides: leg(m, (-.1, s*2.4, -.6), (-.3, s*2.4, z), .1); leg(m, (-1.1, s*2.4, -.6), (-.35, s*2.4, z+.4), .05); [wheel(m, -.3, s*2.4+d, z, .3, .16) for d in (.2, -.2)]; [m.box((-1.0, min(s*2.4+d, s*2.4+d*1.12), -1.05), (.5, max(s*2.4+d, s*2.4+d*1.12), -.55), 'argsky') for d in (.36, -.36)]
    return m
MODELS = dict(gr3=gr3, etendard=etendard, dagger=dagger, mirage3=mirage3, pucara=pucara, a4b=a4b, gearpucara=gearpucara, gearsem=lambda: legs(4.4, -1.2, 1.7, .36, -.4, 'snowy', 1.5), geardelta=lambda: legs(3.9, -1.5, 1.6, .36, -.4, 'argsky', 1.4))
from falk_ships import MODELS as SHIPS
MODELS |= SHIPS

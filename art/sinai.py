"""The aircraft of the Yom Kippur War of 1973, and the fighter Viggen of the 1980s, for the outside view. Metres, nose along +x, +y is the right wing, the wheels touch the ground at z = -1.97. Lengths and spans are the real ones."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, leg
from fleet import lines, speckle, legs, nose, trunk, flaps, nozzle
from red import body, cockpit
from modern import jet, hump
from polar import viggen, repaint
from falk import delta
from gulf import sides
add_ramps(isrsand=ramp('4a3a26', '8f7650', 'bfa67a', 'e2d0a8'), isrgreen=ramp('1c241a', '414f38', '66775a', '94a384'), isrbrown=ramp('2e2016', '61452e', '8d6a4a', 'b89672'), isrblue=ramp('465058', '87979c', 'b4c2c2', 'e0e8e4'), nilsand=ramp('44351f', '8a7046', 'bca06c', 'e4cf9e'), nilgreen=ramp('1a2420', '3a4c40', '5e7262', '8ca08c'), nilblue=ramp('34464e', '67838a', '98b0b2', 'cadad6'), airgrey=ramp('363e44', '69747a', '969fa2', 'c4cac8'), airlight=ramp('444c50', '7f898c', 'adb4b4', 'd8dcd8'))
ISR = ('isrgreen', 'isrbrown'); NIL = ('nilgreen', 'nilsand')

def warn(m, k, a, b, tip, tipb):
    """The yellow triangles with a black edge that kept Israeli Mirages safe from Israeli guns, for the enemy flew the same aircraft."""
    w = Surf(a, b, tip, tipb, (0, 0, 1), (.3, .05)); w.patch(m, .3, .74, .08, .9, 'soot', lift=.024); w.patch(m, .34, .7, .13, .85, 'idyellow', lift=.034)
def shahak():
    """The Mirage IIICJ: the first production Mirage, half a metre shorter than the later ones, with a black radar nose."""
    m = delta(([(5.2, -.02, .45, .46, .46), (4.0, .02, .54, .58, .54)], (7.2, -.08), 'black'), 'isrsand', 'isrblue'); leg(m, (7.1, 0, -.08), (7.9, 0, -.08), .02, 'store')
    for k in sides: warn(m, k, (1.9, k*.7, -.34), (-4.7, k*.7, -.34), (-4.0, k*4.11, -.42), (-4.75, k*4.11, -.42))
    return speckle(m, 'isrsand', ISR, 1.8)

def mouth(m, ring, x, U, cone=None, deep=1.4):
    """An open nose: a lip, a dark duct, and what stands in it."""
    lip = ring(x); mid = np.mean(lip, 0); inn = [tuple(mid+(np.array(q)-mid)*.86+[-.05, 0, 0]) for q in lip]; far = [tuple(mid+(np.array(q)-mid)*.6+[-deep, 0, 0]) for q in lip]; loft(m, [lip, inn], 'bare'); loft(m, [inn, far], 'hole', [far])
    if cone: loft(m, [oval(x+a, 0, 0, r, r, r, 14, 2) for a, r in cone], 'soot')
    else: m.box((x-1.2, -.025, mid[2]-.42), (x-.12, .025, mid[2]+.42), 'bare')
def saar():
    """The Sa'ar: a Super Mystere with the engine of a Skyhawk and a pipe that sticks out behind, so that heat-seeking missiles go for its end."""
    m = Model(); U, D = 'isrsand', 'isrblue'
    ring = body(m, [(6.7, -.1, .5, .36, .4), (5.6, -.06, .6, .54, .54), (4.0, 0, .68, .72, .66), (1.6, .04, .72, .78, .72), (-1.6, .06, .72, .76, .74), (-4.2, .1, .62, .64, .64), (-6.0, .14, .5, .52, .52)], 20, 2.3, U, D); mouth(m, ring, 6.7, U); lines(m, ring, (5.6, 3.8, .4, -2.4, -4.8)); m.box((5.6, -.12, .5), (6.72, .12, .56), 'soot')
    cockpit(m, [(4.9, .1, .62), (4.3, .36, .98), (3.5, .44, 1.2), (2.7, .43, 1.2), (1.9, .34, 1.08)], .5, [(2.1, .4, 1.08), (.4, .4, 1.0), (-2, .34, .94), (-4.4, .24, .86)], (4.1, 3.1), U); leg(m, (6.6, .3, -.4), (7.9, .3, -.42), .022, 'store')
    for k in sides:
        w = Surf((2.3, k*.66, -.18), (-2.3, k*.66, -.18), (-2.5, k*5.0, -.28), (-4.2, k*5.0, -.28), (0, 0, 1), (.36, .1)); w.skin(m, U, D); flaps(w, m, U, .55); e = Surf((-2.5, k*5.0, -.28), (-4.2, k*5.0, -.28), (-3.0, k*5.26, -.28), (-4.2, k*5.26, -.28), (0, 0, 1), (.1, .03)); e.skin(m, U, D); w.patch(m, .5, .512, .0, .5, U, (1,), .2)
        t = Surf((-4.7, k*.16, .82), (-6.4, k*.16, .82), (-6.1, k*2.1, .82), (-7.0, k*2.1, .82), (0, 0, 1), (.13, .05)); t.skin(m, U, D); m.box((3.5, k*.6-.04, -.5), (5.0, k*.6+.04, -.36), 'hole')
    v = Surf((-2.6, 0, .74), (-6.4, 0, .6), (-5.7, 0, 2.62), (-7.0, 0, 2.62), (0, 1, 0), (.22, .07)); v.skin(m, U, U); v.patch(m, .06, .8, .76, .776, 'seam', lift=.02); nozzle(m, 0, .14, [(-6.0, .48), (-6.6, .42), (-7.6, .38)], 'bare'); return speckle(m, U, ISR, 1.6)
def ayit():
    """The A-4N: the last Skyhawk of Israel, with the hump, two 30 mm cannon and a long tailpipe."""
    m = hump('f'); m.p = [(*q[:3], dict(dove='isrsand', snowy='isrblue').get(q[3], q[3]), *q[4:]) if q[0] == 'p' else q for q in m.p if q[0] != 'p' or q[3] not in ('linewhite', 'scarlet', 'starblue')]; x = min(v[0] for q in m.p if q[0] == 'p' and q[3] in ('isrsand', 'isrblue') for v in q[1] if abs(v[1]) < .5 and abs(v[2]) < .5)
    nozzle(m, 0, .1, [(x+.6, .42), (x-.1, .37), (x-.9, .33)], 'bare'); return speckle(m, 'isrsand', ISR, 1.5)

def su7():
    """The Su-7BMK: a big plain tube with a cone in its mouth, two pipes along the back, a wing swept sixty degrees, and an engine that eats it empty in half an hour."""
    m = Model(); U, D = 'nilsand', 'nilblue'
    ring = body(m, [(7.7, 0, .54, .54, .54), (6.6, 0, .66, .66, .66), (4.6, .02, .74, .76, .74), (1.6, .04, .78, .8, .78), (-2, .06, .8, .8, .8), (-5, .08, .78, .76, .76), (-7.0, .1, .68, .68, .68)], 20, 2, U, D); mouth(m, ring, 7.7, U, ((.9, .02), (.4, .2), (-.3, .33), (-1.1, .36))); leg(m, (7.4, .1, .52), (9.8, .1, .6), .026); lines(m, ring, (6.5, 5, 2.6, -.4, -3.4, -5.6))
    cockpit(m, [(5.7, .1, .74), (5.1, .36, 1.1), (4.3, .44, 1.3), (3.5, .43, 1.28), (2.7, .36, 1.14)], .6, [(2.9, .4, 1.16), (1, .38, 1.04), (-2, .3, .96), (-4.6, .2, .88)], (5.0, 3.8, 2.8), U); [loft(m, [oval(x, s*.44, .72, r, r, r, 8, 2) for x, r in ((2.6, .02), (2.2, .1), (-3.4, .1), (-3.8, .02))], U) for s in sides]
    for k in sides:
        w = Surf((2.5, k*.72, -.1), (-2.6, k*.72, -.1), (-4.0, k*4.45, -.24), (-5.2, k*4.45, -.24), (0, 0, 1), (.36, .08)); w.skin(m, U, D); flaps(w, m, U, .55); [w.patch(m, a, a+.014, .0, .7, U, (1,), .2) for a in (.5, .96)]
        t = Surf((-5.0, k*.6, -.02), (-7.3, k*.6, -.02), (-7.4, k*2.3, -.04), (-8.5, k*2.3, -.04), (0, 0, 1), (.15, .05)); t.skin(m, U, D); m.box((1.2, k*.92-.06, -.16), (3.3, k*.92+.06, .0), 'soot')
    v = Surf((-3.2, 0, .84), (-7.2, 0, .72), (-6.6, 0, 2.9), (-8.3, 0, 2.9), (0, 1, 0), (.2, .07)); v.skin(m, U, U); v.patch(m, .06, .8, .76, .776, 'seam', lift=.02); v.patch(m, .87, .99, .02, .98, 'dielec'); loft(m, [oval(x, 0, .86, r, r, r, 8, 2) for x, r in ((-6.6, .1), (-7.6, .16), (-8.0, .1))], U); nozzle(m, 0, .1, [(-7.0, .66), (-7.6, .66), (-8.3, .58)], 'bare'); return speckle(m, U, NIL, 1.9)
def hunter():
    """The Hunter: many call it the most beautiful jet of all. Mouths in the roots of the wing, four cannon in a pack under the seat, and two bulges beside it for the empty links."""
    U, D = 'nilsand', 'nilblue'
    m = jet(U, D, [(5.3, -.06, .38, .4, .4), (4.2, 0, .52, .58, .54), (2.6, .06, .62, .74, .64), (.6, .1, .7, .74, .68), (-2.0, .1, .7, .7, .68), (-4.4, .14, .56, .56, .56), (-6.4, .2, .4, .4, .4)], (6.9, -.14), [(4.5, .1, .52), (3.9, .36, .9), (3.1, .44, 1.14), (2.2, .43, 1.12), (1.3, .32, .98)], [(1.6, .38, 1.0), (.2, .38, .92), (-2.2, .3, .84), (-4.6, .22, .74)], (3.6, 2.4),
            wings=[(1.7, -2.0, .62, -.02, -1.9, -3.3, 5.1, -.1, (.36, .1), .55, U)], fins=[(-3.0, -6.0, 0, .66, -5.4, -6.9, 0, 2.6, (.2, .07))], pipes=[(0, .2, [(-6.4, .36), (-6.7, .36), (-7.0, .32)])], radome=U, seams=(5.27, 3.6, .4, -2.4, -4.6), pitot=False, pipe='bare')
    for k in sides:
        w = Surf((2.3, k*.5, .02), (1.5, k*.5, .02), (1.36, k*1.35, -.02), (.9, k*1.35, -.02), (0, 0, 1), (.42, .3)); w.skin(m, U, D); m.poly([(2.2, k*.66, -.15), (2.2, k*.66, .17), (1.5, k*1.26, .07), (1.5, k*1.26, -.1)][::k], 'hole')      # the mouths in the wing roots
        t = Surf((-5.0, k*.14, .98), (-6.6, k*.14, .98), (-6.4, k*1.8, 1.0), (-7.1, k*1.8, 1.0), (0, 0, 1), (.12, .05)); t.skin(m, U, D); m.ball((2.5, k*.42, -.48), .2, D); [m.box((3.3, k*y-.03, z), (4.6, k*y+.03, z+.06), 'hole') for y, z in ((.4, -.44), (.26, -.56))]
        dog = Surf((-.75, k*3.4, -.06), (-1.6, k*3.4, -.06), (-1.62, k*5.1, -.1), (-2.2, k*5.1, -.1), (0, 0, 1), (.16, .07)); dog.skin(m, U, D)
    loft(m, [oval(x, 0, .78, r, r, r, 8, 2) for x, r in ((-6.2, .1), (-6.9, .15), (-7.3, .08))], U); return speckle(m, U, NIL, 1.8)
def ja37():
    """The fighter Viggen: a taller fin with its tip cut off, a fatter back, a 30 mm cannon under the belly, all in two quiet greys."""
    m = repaint(viggen, dict(swedegreen='airgrey', swededark='airgrey', swedetan='airgrey', swedeblue='airlight', dielec='airgrey'))
    f = Surf((-5.15, 0, 3.4), (-7.1, 0, 3.4), (-5.5, 0, 4.0), (-7.2, 0, 4.0), (0, 1, 0), (.14, .06)); f.skin(m, 'airgrey', 'airgrey')
    loft(m, [oval(x, .1, -.86, w, .02, h, 12, 2.4) for x, w, h in ((3.2, .06, .04), (2.6, .22, .2), (.4, .26, .24), (-.6, .08, .06))], 'airlight'); leg(m, (2.8, .1, -1.0), (3.6, .1, -1.0), .035, 'soot'); return m
MODELS = dict(shahak=shahak, saar=saar, ayit=ayit, su7=su7, hunter=hunter, ja37=ja37, gearhunter=lambda: legs(3.9, -1.1, 2.2, .36, -.3, 'nilblue', 1.6), gearsaar=lambda: legs(4.2, -1.2, 1.9, .36, -.4, 'isrblue', 1.5), gear7s=lambda: legs(5.0, -1.4, 1.95, .44, -.4, 'nilblue', 1.7))

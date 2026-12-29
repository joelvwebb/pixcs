"""The aircraft of Kursk in 1943 that were not in the game yet, drawn after photographs of the ones in Monino, Poltava, Hendon and Dayton. Metres, nose along +x, +y is the right wing."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, wheel, leg, flat
from red import cockpit
import fleet, korea, channel
from fleet import speckle
from korea import reds, star5, X, Y, Z
from pacific import fuse, radial, guns, upright, mains, stand, tailwheel, nacelle, shift, usa
from channel import plan, plan_tail, spinner, pipes, duct, glassnose, nose_engine, legs2, cross, emblem, BLACKGREEN
from polar import repaint
from ground import cyl
add_ramps(noser=ramp('5a1418', '962024', 'c23a30', 'e07a5c'), amtgreen=ramp('141c12', '2e3d26', '4c5e38', '7c8c5c'), amtblack=ramp('0c1010', '1c2422', '303a36', '525e58'), amtbrown=ramp('241a12', '4c3a28', '70583e', '9c8462'), amtblue=ramp('34505e', '6c94a6', '98bcca', 'c8e0e4'), amtgrey=ramp('262e34', '4c5a62', '74848c', 'a4b2b6'), amtdark=ramp('14181c', '2a3238', '444e54', '6c767a'))
GREEN = ('amtgreen', 'amtgreen', 'amtblue'); GREY = ('amtgrey', 'amtgrey', 'amtblue')
def patches(m, a, b): return speckle(m, a, (b, a), .8)
def il2():
    """The Il-2 with its gunner: a tub of armour from the spinner to the second seat, its water cooler breathing through a hump on the nose, wheels that never quite fold, and outer wings swept back."""
    m = Model(); U, S, D = GREEN
    ring = fuse(m, [(4.0, -.08, .36, .36, .40), (3.3, -.07, .45, .48, .56), (1.6, -.02, .52, .62, .68), (0, .02, .54, .66, .66), (-2.0, .06, .46, .56, .50), (-4.6, .16, .27, .34, .30), (-6.6, .25, .08, .12, .10), (-6.9, .26, .03, .05, .05)], GREEN, sq=2.3); spinner(m, 4.0, .37, .74, 'noser', -.08); loft(m, [oval(4.0+d, 0, -.08, r, r, r, 16, 2) for d, r in ((0, .378), (.2, .356))], 'rafwhite'); fleet.lines(m, ring, (3.3, 1.9, .9, -.9, -2.6))
    loft(m, [oval(x, 0, z, w, h, .1, 12, 2.4) for x, z, w, h in ((3.05, .46, .2, .1), (2.9, .46, .25, .2), (2.1, .54, .27, .2), (1.5, .6, .2, .06))], U); m.poly(oval(3.06, 0, .46, .19, .1, .08, 12, 2.4), 'hole'); leg(m, (2.6, 0, .72), (2.62, 0, .8), .03, 'cowlblack')
    cockpit(m, [(1.35, .16, .62), (.85, .38, .98), (.4, .43, 1.16), (-.75, .43, 1.17), (-1.0, .4, 1.1)], .58, [], (.8, .35, -.35), U); cockpit(m, [(-1.0, .4, 1.08), (-1.7, .4, 1.04), (-2.15, .3, .84)], .56, [(-2.1, .3, .62), (-3.6, .18, .48)], (-1.6,), U); cyl(m, (-1.9, .1, .98), (-3.1, .1, 1.2), .045, 'cowlblack', n=6); leg(m, (-.9, 0, 1.12), (-1.0, 0, 1.72), .022, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.52, 1.75, -1.75, -.5, .52), (2.3, 1.65, -1.65, -.5, .48), (6.3, .05, -1.45, .02, .24), (7.05, -.4, -1.35, .1, .12), (7.3, -.8, -1.2, .13, .04)], U, D, (.77, 2)); reds(m, w[1], (.66, .42), .52, (-3.6, k*.37, .14), .36); guns(m, k, (2.55,), 1.6, -.44, .03, .85); guns(m, k, (2.95,), 1.45, -.42, .03, .3); pipes(m, k, 3.25, 6, .43, .16, .2)
        loft(m, [oval(x, k*1.95, -.68, r, r*.9, r*1.1, 12, 2) for x, r in ((2.3, .05), (2.0, .22), (1.2, .33), (-.4, .32), (-1.6, .16), (-2.1, .03))], D); m.box((1.5, min(k*.62, k*1.0), -.62), (1.82, max(k*.62, k*1.0), -.4), 'hole') if k > 0 else None
    duct(m, 1.5, -.1, 0, -.72, .28, .13, D); plan_tail(m, [(.08, -4.9, -6.35, .4, .17), (2.3, -5.2, -6.2, .42, .09), (2.55, -5.45, -6.0, .42, .03)], U, D); upright(m, (-4.3, 0, .46), (-6.9, 0, .1), (-5.75, 0, 1.75), (-6.7, 0, 1.68), (.17, .06), U, .58); return patches(m, 'amtgreen', 'amtblack')
def gearil2():
    m = Model()
    for s in (1, -1): z = stand(1.75)+.44; [leg(m, (1.5, s*1.95+d, -.75), (1.75, s*1.95+d, z), .06) for d in (.24, -.24)]; leg(m, (.3, s*1.95, -.8), (1.65, s*1.95, z+.1), .045); wheel(m, 1.75, s*1.95, z, .44, .3)
    tailwheel(m, -5.6, .05, .19); return m
def yak9():
    """The Yak-9 of 1943, of wood and steel tube under two greys, with a wire from its mast to the fin."""
    m = repaint(korea.yak9, dict(nkgreen='amtgrey', nvdark='amtgrey', nkblue='amtblue')); leg(m, (-1.95, 0, .72), (-2.05, 0, 1.35), .022, 'store'); leg(m, (-2.05, 0, 1.33), (-5.0, 0, 1.42), .008, 'cowlblack'); return patches(m, 'amtgrey', 'amtdark')
def la5():
    """The La-5FN: a radial in a long smooth cowling with an air trunk along its top, a cut-down back behind a clear hood, and slats along the wing."""
    m = Model(); U, S, D = GREY
    ring = fuse(m, [(2.75, 0, .54, .54, .54), (2.3, 0, .62, .62, .62), (1.2, 0, .59, .61, .61), (.2, .02, .48, .58, .58), (-1.4, .07, .38, .46, .44), (-3.5, .15, .22, .27, .26), (-5.3, .21, .05, .09, .08), (-5.6, .22, .02, .04, .04)], GREY); radial(m, ring, 2.75, .54, 'noser', 3.0, .34); fleet.lines(m, ring, (2.2, 1.0, -1.7)); loft(m, [oval(x, 0, z, w, h, .08, 10, 2.6) for x, z, w, h in ((2.72, .5, .15, .13), (1.6, .57, .16, .14), (.7, .56, .12, .05))], U); m.poly(oval(2.73, 0, .5, .13, .11, .05, 10, 2.6), 'hole'); [leg(m, (1.2, y, .63), (2.5, y, .62), .032, 'cowlblack') for y in (.26, -.26)]
    cockpit(m, [(.15, .1, .58), (-.25, .33, .9), (-.65, .37, 1.05), (-1.35, .35, 1.0), (-2.05, .18, .72)], .54, [(-1.9, .2, .66), (-3.2, .13, .45)], (-.2, -.8), U); leg(m, (-2.2, 0, .6), (-2.3, 0, 1.3), .022, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.45, 1.15, -1.3, -.44, .42), (1.6, 1.0, -1.22, -.36, .36), (4.2, .42, -.72, -.08, .18), (4.75, .2, -.52, -.02, .08), (4.92, 0, -.35, .0, .04)], U, D, (.76, 2)); reds(m, w[1], (.6, .45), .42, (-2.8, k*.31, .13), .32); w[1].patch(m, .1, .97, .0, .09, 'seam', (1,), .02); [m.box((.95, min(k*(.58+d), k*(.63+d)), z), (1.5, max(k*(.58+d), k*(.63+d)), z+.11), 'soot') for d in (0,) for z in (-.2, -.02, .14)]; m.box((.98, min(k*.55, k*.9), -.5), (1.17, max(k*.55, k*.9), -.34), 'hole')
    duct(m, .9, -.4, 0, -.6, .22, .16, D); plan_tail(m, [(.08, -4.0, -5.2, .32, .14), (1.55, -4.25, -5.1, .34, .08), (1.75, -4.45, -4.95, .34, .03)], U, D); upright(m, (-3.4, 0, .4), (-5.65, 0, .1), (-4.75, 0, 1.55), (-5.5, 0, 1.48), (.14, .05), U, .58); return patches(m, 'amtgrey', 'amtdark')
def pe2():
    """The Pe-2: slim as a fighter, two fins at the ends of a tail that bends up, a pilot under glass with the gunner's cone behind, and a floor of glass under the nose."""
    m = Model(); U, S, D = GREEN
    ring = fuse(m, [(4.6, .06, .14, .14, .16), (4.4, .05, .34, .30, .36), (3.6, .03, .47, .46, .54), (1.6, .03, .50, .58, .58), (-1.2, .08, .46, .52, .50), (-4.4, .18, .30, .34, .32), (-7.2, .28, .13, .16, .14), (-7.9, .30, .04, .05, .05)], GREEN, sq=2.2); fleet.lines(m, ring, (3.4, 1.2, -1.6, -3.4)); [leg(m, (4.3, y, .2), (4.95, y, .2), .035, 'cowlblack') for y in (.15, -.15)]
    [m.poly([np.array(ring(a, .014)[i])*(1-t)+np.array(ring(a, .014)[(i+1) % 20])*t for a, t in ((4.35-j*.42, .06), (4.35-j*.42, .94), (3.98-j*.42, .94), (3.98-j*.42, .06))], 'canopy') for j in range(3) for i in range(12, 18)]
    cockpit(m, [(2.9, .16, .56), (2.4, .38, .9), (1.95, .42, 1.08), (.7, .42, 1.1), (.3, .4, 1.04)], .54, [], (2.35, 1.9, 1.3), U); cockpit(m, [(.3, .4, 1.02), (-.2, .38, .98), (-.7, .2, .74)], .52, [(-.65, .24, .62), (-2.2, .18, .54)], (-.15,), U); cyl(m, (-.4, .06, .9), (-1.6, .06, 1.12), .045, 'cowlblack', n=6); leg(m, (.5, 0, 1.08), (.4, 0, 1.75), .024, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.48, 1.55, -1.6, -.24, .52), (2.6, 1.4, -1.5, -.16, .46), (7.6, .35, -.95, .5, .2), (8.35, .15, -.75, .6, .1), (8.55, -.1, -.5, .62, .04)], U, D, (.76, 2)); reds(m, w[1], (.62, .45), .6, (-3.6, k*.38, .16), .42); nose_engine(m, 3.35, k*2.35, -.12, .48, 5.9, U, D, 'noser'); [leg(m, (2.6-i*.2, k*2.35+s*.44, .08), (2.42-i*.2, k*2.35+s*.55, .1), .045, 'soot') for i in range(6) for s in (1, -1)]; duct(m, 2.5, 1.3, k*2.35, -.6, .2, .12, D)
        for y in (1.35, 3.4): a, b = sorted((k*y-.32, k*y+.32)); m.box((1.38, a, -.26 if y < 2 else -.1), (1.6, b, -.06 if y < 2 else .1), 'hole')
        a, b = sorted((k*3.6, k*5.6)); m.box((.35, a, -.36), (.42, b, -.3), D); plan(m, k, [(.08, -6.2, -7.6, .36, .16), (2.35, -6.45, -7.5, .66, .12)], U, D, (.62, 0)); s = Model(); q = [(-6.2, .1), (-6.6, .95), (-7.1, 1.2), (-7.75, 1.0), (-7.95, 0), (-7.7, -.7), (-7.2, -.85), (-6.6, -.55)]
        for h in (.05, -.05): s.poly([(a, h, .66+b) for a, b in q], U)
        for a, b in zip(q, q[1:]+q[:1]): s.poly([(a[0], .05, .66+a[1]), (b[0], .05, .66+b[1]), (b[0], -.05, .66+b[1]), (a[0], -.05, .66+a[1])], U)
        [s.poly([(-7.25, h, 1.75), (-7.22, h, -.1), (-7.27, h, -.1), (-7.3, h, 1.75)], 'seam') for h in (.06, -.06)]; star5(s, (-6.9, k*.07, .78), X, Z, .4); m.p += shift(s, y=k*2.35).p
    return patches(m, 'amtgreen', 'amtblack')
def p39():
    """The Airacobra that went to Russia: the engine behind the pilot, a cannon through the spinner, doors like a car and a wheel under the nose."""
    m = Model(); OD = ('drab', 'drab', 'gulldk')
    ring = fuse(m, [(3.7, -.06, .24, .24, .26), (3.0, -.05, .36, .36, .42), (1.6, -.02, .43, .48, .54), (.2, .02, .44, .56, .56), (-1.6, .06, .40, .56, .48), (-3.4, .13, .25, .34, .30), (-5.0, .2, .08, .12, .11), (-5.4, .22, .03, .05, .05)], OD, sq=2.2); spinner(m, 3.7, .25, .62, 'noser', -.06); leg(m, (4.25, 0, -.06), (4.5, 0, -.06), .035, 'cowlblack'); fleet.lines(m, ring, (3.1, 2.1, -1.4, -2.8)); [leg(m, (2.4, y, .4), (3.4, y, .3), .03, 'cowlblack') for y in (.14, -.14)]
    cockpit(m, [(1.35, .1, .46), (.95, .33, .84), (.55, .39, 1.04), (-.4, .38, 1.04), (-.95, .3, .9), (-1.45, .14, .68)], .48, [(-1.3, .24, .66), (-3.2, .13, .44)], (.9, .05, -.45), 'drab'); duct(m, -1.35, -2.3, 0, .74, .13, .12, 'drab'); leg(m, (-3.0, 0, .4), (-3.05, 0, .95), .02, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.44, 1.35, -1.15, -.42, .4), (1.5, 1.1, -1.1, -.34, .34), (4.5, .4, -.75, -.06, .16), (5.05, .2, -.55, 0, .08), (5.2, 0, -.35, .02, .04)], 'drab', 'gulldk', (.76, 2)); reds(m, w[1], (.62, .45), .44, (-2.7, k*.33, .12), .32); pipes(m, k, -.75, 6, .38, .28, .15); m.box((1.28, min(k*.6, k*1.2), -.44), (1.42, max(k*.6, k*1.2), -.3), 'hole')
        [leg(m, a, b, .008, 'seam') for a, b in (((.75, k*.445, .45), (.75, k*.462, -.3)), ((-.3, k*.445, .45), (-.3, k*.462, -.3)), ((.75, k*.462, -.3), (-.3, k*.462, -.3)))]
    plan_tail(m, [(.08, -4.1, -5.3, .3, .13), (1.75, -4.4, -5.2, .32, .08), (1.98, -4.6, -5.05, .32, .03)], 'drab', 'gulldk'); upright(m, (-3.5, 0, .36), (-5.5, 0, .1), (-4.6, 0, 1.35), (-5.35, 0, 1.3), (.13, .05), 'drab', .58); return m
LOWP39 = -1.72
def gearp39():
    m = Model(); z = LOWP39; leg(m, (2.35, 0, -.3), (2.55, 0, z+.25), .06); leg(m, (1.6, 0, -.3), (2.45, 0, z+.6), .035); wheel(m, 2.55, 0, z+.25, .25, .2)
    for s in (1, -1): leg(m, (-.45, s*1.72, -.35), (-.55, s*1.72, z+.33), .075); wheel(m, -.55, s*1.86, z+.33, .33, .22); a, b = sorted((s*1.6, s*1.64)); m.box((-.85, a, z+.45), (-.2, b, -.4), 'gulldk')
    return m
def ju87g():
    """The cannon Stuka: the smoother nose and hood of the later Ju 87, no dive brakes, no sirens, and a 37 mm gun with its box of shells outside each wheel."""
    m = Model(); U, S, D = BLACKGREEN
    ring = fuse(m, [(3.2, .0, .30, .32, .36), (2.6, -.02, .42, .44, .56), (1.2, 0, .48, .54, .66), (0, .03, .47, .58, .62), (-2, .1, .38, .48, .48), (-4.4, .2, .22, .3, .28), (-6.6, .3, .05, .08, .08)], BLACKGREEN, sq=2.3); fleet.lines(m, ring, (2.5, .9)); spinner(m, 3.2, .3, .56, 'rlm70', .02); duct(m, 2.7, 1.5, 0, -.52, .2, .14, D)
    cockpit(m, [(1.25, .14, .58), (.7, .38, 1.0), (.25, .42, 1.14), (-.9, .41, 1.12), (-1.7, .37, .98), (-2.6, .22, .7)], .56, [(-2.5, .24, .62), (-4.0, .18, .5)], (.65, .2, -.35, -.9, -1.6), U); [leg(m, (-2.2, y, .92), (-3.0, y, 1.1), .025, 'cowlblack') for y in (.05, -.05)]; leg(m, (-.6, 0, 1.12), (-.7, 0, 1.75), .025, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.48, 1.5, -1.6, -.42, .5), (1.95, 1.42, -1.5, -.8, .48), (5.6, .7, -.95, 0, .24), (6.7, .35, -.8, .2, .1), (6.9, .05, -.6, .24, .04)], U, D, (.78, 2)); emblem(m, 'lw', w[1], (.7, .4), (-3.3, k*.34, .16), .74); pipes(m, k, 2.8, 6, .41, .18, .19); w[2].patch(m, .1, .98, .02, .97, 'yellownose', (-1,), .015); m.box((1.36, min(k*1.95, k*1.99), -.9), (1.4, max(k*1.95, k*1.99), -.86), D)
        duct(m, 1.0, -.1, k*1.35, -.92, .3, .15, D); [leg(m, (-1.55, k*y, -1.0+(y-1.95)*.2), (-1.5, k*y, -.78+(y-1.95)*.2), .04, D) for y in (2.4, 3.6, 4.8)]; m.poly([(-1.35, k*2.05, -1.02), (-1.35, k*5.7, -.28), (-1.8, k*5.7, -.36), (-1.85, k*2.05, -1.1)], U)
        z = stand(1.15)+.38; loft(m, [[(1.05+l*math.cos(a), k*1.95+b*math.sin(a), z+t) for a in (i*math.tau/12 for i in range(12))] for t, l, b in ((1.05, .34, .17), (.65, .36, .17), (.3, .6, .25), (-.08, .58, .23), (-.2, .3, .1))], U); wheel(m, 1.15, k*1.95, z, .38, .24)
        y = k*2.85; cyl(m, (3.05, y, -1.08), (1.0, y, -1.08), .045, 'cowlblack', n=8); cyl(m, (3.2, y, -1.08), (3.0, y, -1.08), .07, 'cowlblack', n=8); loft(m, [oval(x, y, -1.08, r*.8, r, r, 12, 2.4) for x, r in ((1.5, .1), (1.1, .2), (-.4, .22), (-1.1, .08))], D, [oval(-1.1, y, -1.08, .064, .08, .08, 12, 2.4), oval(1.5, y, -1.08, .08, .1, .1, 12, 2.4)]); m.box((-.15, min(y-.42, y+.42), -1.14), (.35, max(y-.42, y+.42), -.98), 'cowlblack'); m.box((-.1, y-.06, -.98), (.7, y+.06, -.6), D); plan(m, k, [(.08, -5.1, -6.4, .44, .16), (2.4, -5.2, -6.3, .46, .1), (2.5, -5.35, -6.2, .46, .05)], U, D, (.62, 0)); leg(m, (-5.6, k*.1, .05), (-5.7, k*1.2, .4), .045, D)
    loft(m, [ring(-4.1, .014), ring(-4.55, .014)], 'yellownose'); upright(m, (-4.7, 0, .4), (-6.8, 0, .28), (-5.35, 0, 1.75), (-6.6, 0, 1.7), (.18, .07), U, .56); return channel.paint(m, BLACKGREEN, 'rlm70')
def hs129():
    """The Hs 129: a man in a steel tub hardly wider than his shoulders, between two French radials, with a big gun in a tray under the belly."""
    m = Model(); U, S, D = BLACKGREEN
    ring = fuse(m, [(2.9, -.12, .12, .14, .16), (2.75, -.1, .28, .26, .34), (2.1, -.06, .38, .42, .52), (1.2, 0, .43, .58, .6), (-.6, .05, .42, .62, .54), (-3.0, .14, .28, .42, .34), (-5.4, .24, .12, .2, .16), (-6.6, .28, .04, .05, .05)], BLACKGREEN, sq=2.9); fleet.lines(m, ring, (2.2, -.8, -2.6))
    cockpit(m, [(1.75, .2, .52), (1.3, .31, .86), (1.0, .33, .94), (.35, .33, .94), (.05, .3, .84)], .5, [(.1, .34, .7), (-2.4, .22, .56)], (1.28, .98), U); leg(m, (-.6, 0, .7), (-.7, 0, 1.4), .022, 'store'); m.box((1.95, -.05, .46), (2.2, .05, .56), 'cowlblack')
    loft(m, [oval(x, 0, z, w, h, h, 12, 3) for x, z, w, h in ((2.0, -.72, .1, .08), (1.6, -.74, .24, .17), (-.6, -.7, .26, .2), (-1.7, -.52, .1, .08))], D, [oval(-1.7, 0, -.52, .1, .08, .08, 12, 3), oval(2.0, 0, -.72, .1, .08, .08, 12, 3)]); cyl(m, (3.3, 0, -.74), (1.8, 0, -.74), .045, 'cowlblack', n=8); cyl(m, (3.5, 0, -.74), (3.25, 0, -.74), .075, 'cowlblack', n=8)
    for k in (1, -1):
        w = plan(m, k, [(.42, 1.3, -1.4, -.3, .48), (2.3, 1.15, -1.3, -.26, .42), (6.3, .35, -.8, .12, .18), (6.9, .15, -.6, .18, .08), (7.1, -.05, -.4, .2, .04)], U, D, (.76, 2)); emblem(m, 'lw', w[1], (.62, .45), (-3.3, k*.3, .16), .7); w[2].patch(m, .1, .98, .02, .97, 'yellownose', (-1,), .015); nacelle(m, 2.6, k*2.2, -.12, 4.3, .5, U, D); s = Model(); spinner(s, 2.72, .24, .4, 'rlm70', -.12); m.p += shift(s, y=k*2.2).p; duct(m, 1.5, .5, k*2.2, -.66, .2, .13, D); guns(m, k, (.44,), 2.0, .1, -.34, .45); [m.box((1.2, k*2.2+s*.5-.03, z), (1.75, k*2.2+s*.5+.03, z+.1), 'soot') for s in (1, -1) for z in (-.3, 0)]
    loft(m, [ring(-3.7, .014), ring(-4.1, .014)], 'yellownose'); plan_tail(m, [(.08, -5.0, -6.2, .42, .15), (2.1, -5.2, -6.1, .44, .1), (2.35, -5.4, -5.95, .44, .04)], U, D); upright(m, (-4.3, 0, .5), (-6.75, 0, .26), (-5.5, 0, 1.75), (-6.6, 0, 1.68), (.16, .06), U, .58); return channel.paint(m, BLACKGREEN, 'rlm70')
def li2():
    """The Li-2, a Dakota built in Tashkent: green over blue, stars, and no stripes of June 1944."""
    m = repaint(channel.c47, dict(drab='amtgreen', armygrey='amtblue'), ('starblue', 'linewhite', 'navywhite', 'kreuz')); [star5(m, (-5.6, k*1.02, .3), X, Z, .62) for k in (1, -1)]; [star5(m, (-.6, k*10.2, .15+z), X, (0, k*.99, .141), .8) for k in (1, -1) for z in (.25, -.2)]; return m
MODELS = dict(li2=li2, il2=il2, gearil2=gearil2, yak9w=yak9, la5=la5, pe2=pe2, p39=p39, gearp39=gearp39, ju87g=ju87g, hs129=hs129, gearla5=lambda: mains(1.25, 1.35, .33, (1.75, -.4), -4.6, 'amtblue', tz=.05), gearpe2=lambda: legs2(1.5, 2.35, .42, -.5, -6.6, .1, 'amtblue'), gearhs=lambda: legs2(1.3, 2.2, .42, -.5, -5.6, .1, 'rlm65'))

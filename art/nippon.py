"""The aircraft of 1945 over Japan, drawn after photographs of the surviving ones: the Superfortress and the last fighters and bombers of both sides. Metres, nose along +x, +y is the right wing."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, wheel, leg, flat
from red import cockpit
import fleet, korea, channel
from pacific import NAVY, IJN, fuse, radial, sun, stacks, guns, tailplane, upright, pair, mains, zero, f6f, stand
from channel import METAL, plan, plan_tail, spinner, pipes, duct, p47d
from bombers import turret, shift
from polar import repaint
from ground import cyl
add_ramps(navynight=ramp('080f1a', '122136', '1d3350', '34506f'), n1green=ramp('0e1812', '1e3022', '34493a', '637a62'), n1metal=ramp('3a3f42', '767d80', 'a6adae', 'd6dad6'), kiolive=ramp('1a1c12', '34371f', '4e5232', '7c8054'), kigrey=ramp('3a3f36', '7c826e', 'a8ad92', 'd4d6bc'), spinred=ramp('3a1210', '6e2620', '963a30', 'b86a58'), propbrown=ramp('24140e', '45281c', '64402e', '8a6450'), bombgreen=ramp('14180f', '2c3420', '464f32', '727a56'))
N1 = ('n1green', 'n1green', 'n1metal'); KI = ('kiolive', 'kiolive', 'kigrey')
gold = lambda m, w: w[0].patch(m, .05, .98, .0, .05, 'gold2', (1,), lift=.02)

def b29(turrets=True):
    """The Superfortress of 1945: bare metal all round, a nose that is one great framed window, and a fin nine metres off the ground."""
    m = korea.b29(); m.p = [(*q[:3], 'silver', *q[4:]) if q[0] == 'p' and q[3] in ('sabre', 'nightblk') else q for q in m.p]
    if not turrets:                       # the Silverplate aircraft kept only the guns in the tail, and had no blisters
        def gun(q): c = np.array(q[1], float); c = c.mean(0) if c.ndim > 1 else c; e = abs(np.array(q[1], float)).max(0) if np.array(q[1]).ndim > 1 else abs(c); return abs(c[2]) > 1.36 and e[1] < .6 and any(abs(c[0]-x) < 1.7 for x in (8.0, -3.2, -6.4)) and q[3] in ('seam', 'cowlblack') or q[0] == 'p' and q[3] == 'canopy' and -8.2 < c[0] < -7. and abs(c[1]) > 1.2
        m.p = [q for q in m.p if not gun(q)]
    ring = lambda x, g=0: (lambda t: oval(x, 0, .0+.04*t, 1.2+.22*t+g, 1.2+.25*t+g, 1.2+.25*t+g, 20, 2.05))((12.2-x)/1.7)
    for a, b in ((12.12, 11.5), (11.42, 10.92), (10.84, 10.44)):          # three rows of panes on each side behind the nose
        A, B = ring(a, .014), ring(b, .014)
        for i in (0, 1, 2, 3, 6, 7, 8, 9): t = lambda P, s: np.array(P[i])*(1-s)+np.array(P[(i+1) % 20])*s; m.poly([t(A, .07), t(A, .93), t(B, .93), t(B, .07)], 'canopy')
    for x in (12.9, 13.35): c = lambda g, d: oval(x-d, 0, -.02, *[float(np.interp(-x+d, (-13.75, -13.5, -12.9, -12.2), (.1, .66, 1.02, 1.2)))+g]*3, 20, 2.1); loft(m, [c(.016, 0), c(.016, .06)], 'silver')
    [leg(m, (-16.9, y, .8+h), (-18.0, y, .8+h), .04, 'cowlblack') for y in (.16, -.16) for h in (0,)]; loft(m, [oval(-17.0-d, 0, .8, .42*w, .48*w, .44*w, 14, 2.1) for d, w in ((0, 1), (.4, .85), (.6, .3))], 'canopy'); return m
def gearb29():
    """Two wheels to a leg, at the nose and under each inner engine."""
    m = Model(); g = fleet.GROUND-.62; leg(m, (9.6, 0, -1.2), (9.9, 0, g+.46), .11); leg(m, (8.6, 0, -1.2), (9.8, 0, g+.9), .06); [channel.wheel(m, 9.9, s*.24, g+.46, .46, .24) for s in (1, -1)]; [m.box((9.0, min(s*.5, s*.55), -2.0), (10.8, max(s*.5, s*.55), -1.3), 'silver') for s in (1, -1)]
    for s in (1, -1):
        leg(m, (-.2, s*4.4, -.3), (-.5, s*4.4, g+.72), .17); leg(m, (-2.0, s*4.4, -.2), (-.6, s*4.4, g+1.2), .08); [channel.wheel(m, -.5, s*4.4+d, g+.72, .72, .36) for d in (.42, -.42)]; [m.box((-2.2, min(s*4.4+d, s*4.4+d*1.05), -1.7), (.6, max(s*4.4+d, s*4.4+d*1.05), -.5), 'silver') for d in (.8, -.8)]
    return m
def p47n():
    """The long-range Thunderbolt of Ie Shima: a wing with cut-off tips and tanks inside, a dorsal fin and a clear bubble."""
    m = p47d(); wing = lambda q: q[0] == 'p' and abs(np.array(q[1], float)[:, 1]).max() > 5.75 and np.array(q[1], float)[:, 0].max() > -2.5; keep = []
    for q in m.p:                          # square off everything beyond 5.75 m
        if q[0] != 'p' or not wing(q): keep.append(q); continue
        P = np.array(q[1], float)
        if abs(P[:, 1]).min() < 5.7: P[:, 1] = np.sign(P[:, 1])*np.minimum(abs(P[:, 1]), 6.0); keep.append((q[0], P, *q[2:]))
    m.p = keep
    for k in (1, -1): channel.plan(m, k, [(5.7, .54, -.79, .03, .15), (6.35, .42, -.72, .07, .12)], 'silver', 'silver', (.75, 0)); m.box((-.72, min(k*6.35, k*6.37), .02), (.42, max(k*6.35, k*6.37), .12), 'silver')
    m.poly([(-1.9, 0, .84), (-4.8, 0, .5), (-5.7, 0, 1.35)], 'silver'); return repaint(lambda: m, dict(navywhite='silver', kreuz='silver'))
def f6f5(): return repaint(f6f, dict(seablue='navynight', midblue='navynight', navywhite='navynight', gulldk='navynight'))
def a6m5():
    """The Model 52: the Zero with short round wings and a row of single exhaust pipes that push."""
    m = zero(); keep = []
    for q in m.p:
        if q[0] == 'p':
            P = np.array(q[1], float)
            if P[:, 0].min() > -2 and abs(P[:, 1]).min() > 1.2: P[:, 1] *= 1-.083*np.clip((abs(P[:, 1])-1.2)/3.8, 0, 1); q = (q[0], P, *q[2:])
        keep.append(q)
    m.p = [q for q in keep if q[3] != 'soot']; [leg(m, (1.42-abs(i-2)*.06, k*(.5+.02*(i < 3)), .28-i*.17), (1.12-abs(i-2)*.06, k*.62, .25-i*.17), .05, 'soot') for k in (1, -1) for i in range(5)]; return m
def n1k2():
    """Shiden-Kai: a wide cowling with a scoop under it, a brown spinner, four cannons in a low wing and a tall fin."""
    m = Model(); U, S, D = N1
    ring = fuse(m, [(2.75, -.03, .6, .59, .62), (2.35, -.03, .66, .64, .70), (1.35, -.02, .62, .64, .74), (.3, .02, .5, .66, .72), (-1.4, .08, .41, .56, .56), (-3.6, .2, .24, .34, .3), (-5.7, .28, .04, .07, .06)], N1); radial(m, ring, 2.75, .6, U, 3.0, z=-.03); spinner(m, 2.95, .27, .52, 'propbrown', -.03); fleet.lines(m, ring, (2.2, 1.3, -1.7, -3.2)); duct(m, 2.55, 1.2, 0, -.66, .2, .13, D); m.box((1.9, -.09, .62), (2.6, .09, .74), U); [stacks(m, k, 1.45, .62, .0, 3) for k in (1, -1)]
    cockpit(m, [(.75, .1, .66), (.35, .34, 1.0), (-.05, .39, 1.16), (-.9, .37, 1.12), (-1.6, .22, .86), (-2.0, .1, .68)], .58, [(-1.7, .24, .78), (-3.2, .16, .54)], (.3, -.15, -.8), U); leg(m, (-1.9, 0, .8), (-2.0, 0, 1.5), .022, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.45, 1.35, -1.15, -.48, .4), (1.9, 1.2, -1.1, -.4, .33), (4.9, .72, -.8, .02, .15), (5.6, .45, -.55, .11, .09), (5.98, .1, -.25, .15, .04)], U, D, (.76, 2)); gold(m, w); guns(m, k, (2.15, 2.75), 1.0, -.37, .02, .6); [sun(m, w[1].at(.86, .44, s, .03), (1, 0, 0), (0, 1, 0), .5, s > 0) for s in (1, -1)]; sun(m, (-2.9, k*.31, .16), (1, 0, 0), (0, 0, 1), .42)
    tailplane(m, (-4.2, .1, .42), (-5.4, .1, .42), (-4.6, 1.95, .44), (-5.35, 1.95, .44), U, D); upright(m, (-3.7, 0, .5), (-5.85, 0, .18), (-4.85, 0, 1.75), (-5.65, 0, 1.66), (.14, .05), U, .58); m.poly([(-4.4, 0, -.02), (-5.6, 0, .22), (-5.5, 0, -.2)], U); return m
def ki84():
    """Hayate: long and slim behind a tight cowling, the exhausts in a comb along the side, a small canopy far back and a straight pointed wing."""
    m = Model(); U, S, D = KI
    ring = fuse(m, [(2.95, -.02, .56, .55, .57), (2.5, -.02, .61, .60, .63), (1.45, 0, .59, .60, .64), (.4, .02, .48, .62, .62), (-1.3, .07, .38, .52, .5), (-3.6, .16, .22, .31, .28), (-6.0, .24, .03, .06, .05)], KI); radial(m, ring, 2.95, .56, U, 3.2, z=-.02); spinner(m, 3.14, .27, .5, 'spinred', -.02); fleet.lines(m, ring, (2.45, 1.45, -1.5, -3.4)); duct(m, 2.3, 1.3, 0, -.6, .17, .12, D); m.box((2.3, -.08, .56), (2.8, .08, .66), U); [leg(m, (1.5, y, .58), (2.4, y, .6), .025, 'cowlblack') for y in (.16, -.16)]; [leg(m, (1.75-i*.02, k*.585, .3-i*.13), (1.35-i*.02, k*.66, .28-i*.13), .045, 'soot') for k in (1, -1) for i in range(5)]
    cockpit(m, [(.55, .1, .62), (.2, .32, .94), (-.15, .37, 1.08), (-.9, .35, 1.05), (-1.5, .22, .82), (-1.9, .1, .64)], .55, [(-1.6, .22, .72), (-3.0, .15, .5)], (.15, -.25, -.85), U); leg(m, (-1.7, 0, .75), (-1.8, 0, 1.4), .022, 'store'); m.poly([(2.4, -.26, .58), (2.4, .26, .58), (.7, .28, .66), (.7, -.28, .66)], 'cowlblack')
    for k in (1, -1):
        w = plan(m, k, [(.42, 1.35, -1.05, -.46, .38), (1.8, 1.05, -1.0, -.36, .3), (4.6, .5, -.72, .0, .14), (5.3, .28, -.52, .1, .08), (5.6, .02, -.28, .14, .04)], U, D, (.76, 2)); gold(m, w); guns(m, k, (2.05,), .9, -.34, 0, .6); duct(m, .55, -.35, k*1.0, -.62, .16, .1, D); [sun(m, w[1].at(.8, .44, s, .03), (1, 0, 0), (0, 1, 0), .46, s > 0) for s in (1, -1)]; sun(m, (-2.9, k*.29, .12), (1, 0, 0), (0, 0, 1), .34)
    tailplane(m, (-4.7, .1, .34), (-5.75, .1, .34), (-5.05, 1.95, .36), (-5.65, 1.95, .36), U, D); upright(m, (-4.3, 0, .42), (-6.1, 0, .22), (-5.15, 0, 1.55), (-5.9, 0, 1.46), (.13, .05), U, .58); return m
def j2m3():
    """Raiden: a barrel that is fattest behind its engine, with a tapering cowling, a big spinner and small wings."""
    m = Model(); U, S, D = N1
    ring = fuse(m, [(2.95, 0, .44, .44, .44), (2.5, 0, .58, .58, .59), (1.6, .01, .70, .70, .73), (.4, .03, .72, .74, .78), (-1.0, .07, .62, .70, .68), (-3.0, .15, .34, .46, .42), (-4.8, .22, .13, .19, .18), (-5.8, .25, .03, .05, .05)], N1); c = lambda x, r: oval(x, 0, 0, r, r, r, 20, 2); loft(m, [c(2.95, .44), c(3.0, .37)], U); loft(m, [c(3.0, .37), c(2.7, .34)], 'hole', [c(2.7, .34)]); spinner(m, 3.0, .27, .55, 'propbrown'); fleet.lines(m, ring, (2.0, 1.15, -1.4, -3.2)); [leg(m, (1.55-i*.03, k*.7, .36-i*.15), (1.15-i*.03, k*.79, .33-i*.15), .055, 'soot') for k in (1, -1) for i in range(5)]; duct(m, 1.7, .6, 0, -.76, .22, .12, D)
    cockpit(m, [(.6, .14, .78), (.2, .4, 1.14), (-.2, .45, 1.3), (-1.0, .42, 1.26), (-1.5, .32, 1.08), (-2.1, .14, .8)], .68, [(-1.6, .34, .96), (-3.4, .18, .58)], (.15, -.35, -1.0), U); leg(m, (-1.5, 0, 1.1), (-1.6, 0, 1.75), .022, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.55, 1.2, -1.2, -.5, .42), (1.9, 1.05, -1.08, -.4, .34), (4.4, .6, -.72, .0, .15), (5.05, .35, -.5, .09, .09), (5.4, .05, -.25, .13, .04)], U, D, (.76, 2)); gold(m, w); guns(m, k, (2.2, 2.6), .85, -.36, .02, .55); [sun(m, w[1].at(.82, .44, s, .03), (1, 0, 0), (0, 1, 0), .48, s > 0) for s in (1, -1)]; sun(m, (-2.5, k*.44, .14), (1, 0, 0), (0, 0, 1), .44)
    tailplane(m, (-4.4, .1, .32), (-5.5, .1, .32), (-4.75, 1.9, .34), (-5.4, 1.9, .34), U, D); upright(m, (-3.7, 0, .55), (-5.85, 0, .2), (-4.7, 0, 1.75), (-5.55, 0, 1.68), (.15, .05), U, .58); return m
def d4y3():
    """Suisei with the radial: a slim dive bomber that hides its bomb inside, under a long glasshouse with a telescope through the windscreen."""
    m = Model(); U, S, D = N1
    ring = fuse(m, [(3.0, 0, .53, .53, .55), (2.55, 0, .58, .58, .62), (1.55, .0, .54, .60, .68), (.2, .03, .46, .62, .72), (-1.8, .08, .38, .54, .58), (-4.0, .18, .22, .32, .3), (-6.4, .25, .03, .06, .05)], N1); radial(m, ring, 3.0, .53, U, 3.25); spinner(m, 3.18, .26, .5, 'propbrown'); fleet.lines(m, ring, (2.5, 1.5, -2.6)); m.box((2.2, -.1, .54), (2.9, .1, .68), U); duct(m, 2.2, 1.3, 0, -.6, .16, .1, D); [stacks(m, k, 1.65, .54, .05, 3) for k in (1, -1)]; leg(m, (.8, 0, .98), (1.6, 0, .98), .045, 'cowlblack')
    cockpit(m, [(1.15, .1, .62), (.8, .32, .94), (.35, .37, 1.08), (-1.6, .36, 1.05), (-2.3, .28, .88), (-2.8, .14, .66)], .55, [(-2.6, .2, .66), (-3.8, .16, .48)], (.75, .2, -.35, -.9, -1.5, -2.0), U)
    for k in (1, -1):
        w = plan(m, k, [(.42, 1.4, -1.3, -.44, .4), (1.8, 1.2, -1.15, -.34, .32), (4.6, .62, -.72, .02, .15), (5.4, .35, -.5, .12, .08), (5.75, .05, -.25, .16, .04)], U, D, (.76, 2)); gold(m, w); m.box((-.35, min(k*2.0, k*3.4), -.52), (-.25, max(k*2.0, k*3.4), -.36), D); [sun(m, w[1].at(.84, .44, s, .03), (1, 0, 0), (0, 1, 0), .48, s > 0) for s in (1, -1)]; sun(m, (-3.4, k*.28, .15), (1, 0, 0), (0, 0, 1), .38)
    tailplane(m, (-4.9, .1, .4), (-6.0, .1, .4), (-5.25, 2.0, .42), (-5.9, 2.0, .42), U, D); upright(m, (-4.4, 0, .45), (-6.45, 0, .22), (-5.4, 0, 1.65), (-6.2, 0, 1.56), (.13, .05), U, .58); return m
def g4m2():
    """The late Betty: a cigar with a glass nose, a turret on its back, blisters at its sides and a gun in a glass tail."""
    m = Model(); U, S, D = N1
    ring = fuse(m, [(7.9, -.12, .62, .66, .7), (6.6, -.02, .92, 1.0, 1.05), (4.6, .06, 1.08, 1.2, 1.2), (0, .12, 1.12, 1.25, 1.25), (-4.4, .22, 1.0, 1.1, 1.05), (-7.6, .36, .7, .78, .74), (-9.6, .45, .42, .46, .44)], N1); fleet.lines(m, ring, (6.4, 3.6, .4, -3.2, -6.4)); channel.glassnose(m, [(7.9, -.12, .62, .68), (8.6, -.15, .52, .56), (9.1, -.18, .3, .32), (9.3, -.18, .05, .05)], U, (7.95, 8.6)); channel.glassnose(m, [(7.88, -.12, .625, .685), (7.3, -.08, .77, .85)], U, (7.6,)); leg(m, (9.1, 0, -.18), (10.0, 0, -.24), .035, 'cowlblack')
    cockpit(m, [(5.9, .35, 1.0), (5.3, .62, 1.5), (4.2, .66, 1.62), (2.4, .6, 1.55), (1.7, .35, 1.25)], .95, [], (5.3, 4.5, 3.7, 2.9), U); turret(m, -.8, 1.3, .48, U, True, 2); [loft(m, [oval(-3.4+d, k*1.0, .35, w, .42, .42, 10, 2) for d, w in ((.55, .05), (0, .34), (-.55, .05))], 'canopy') for k in (1, -1)]; loft(m, [oval(-9.6-d, 0, .45, .42*w, .46*w, .44*w, 14, 2.1) for d, w in ((0, 1), (.6, .8), (.95, .3))], 'canopy'); leg(m, (-10.2, 0, .45), (-11.3, 0, .48), .05, 'cowlblack')
    for k in (1, -1):
        w = plan(m, k, [(1.0, 2.9, -1.9, -.32, .75), (3.2, 2.4, -1.75, -.1, .6), (9.0, 1.0, -1.15, .46, .26), (11.6, .4, -.75, .72, .12), (12.4, -.05, -.45, .8, .05)], U, D, (.76, 2)); s = Model(); channel.nacelle(s, 3.6, 0, -.08, 5.0, .74, U, D); spinner(s, 3.72, .28, .5, 'propbrown', -.08); [leg(s, (2.1, d*.7, -.3), (1.6, d*.84, -.34), .07, 'soot') for d in (1, -1)]; m.p += shift(s, y=k*3.1).p
        [sun(m, w[1].at(.86, .46, h, .03), (1, 0, 0), (0, 1, 0), .78, h > 0) for h in (1, -1)]; sun(m, (-5.6, k*.92, .28), (1, 0, 0), (0, 0, 1), .6)
    plan_tail(m, [(.1, -7.0, -9.3, .58, .3), (3.9, -7.9, -9.0, .62, .14), (4.6, -8.3, -8.8, .62, .05)], U, D); upright(m, (-6.6, 0, .95), (-9.7, 0, .7), (-8.5, 0, 3.7), (-9.6, 0, 3.55), (.28, .1), U, .62); return m
def gearg4m():
    m = Model(); low = lambda x: -2.55-.10*(x-1.4)
    for s in (1, -1): z = low(1.4)+.62; [leg(m, (1.2, s*3.1+d, -.6), (1.4, s*3.1+d, z), .09) for d in (.3, -.3)]; leg(m, (-.2, s*3.1, -.5), (1.3, s*3.1, z+.4), .05); channel.wheel(m, 1.4, s*3.1, z, .62, .4); [m.box((-.5, min(s*3.1+d, s*3.1+d*1.06), -1.35), (1.9, max(s*3.1+d, s*3.1+d*1.06), -.6), 'n1metal') for d in (.62, -.62)]
    leg(m, (-7.9, 0, .0), (-8.2, 0, low(-8.2)+.26), .06); channel.wheel(m, -8.2, 0, low(-8.2)+.26, .26, .18); return m
def ohka():
    """The rocket glider with a man in it that a Betty carried under its belly."""
    m = Model(); c = lambda x, r, z=0: oval(x, 0, z, r, r, r, 14, 2); loft(m, [c(3.1, .04), c(2.8, .22), c(2.0, .33), c(0, .36), (c(-1.8, .32)), c(-2.9, .22)], 'n1metal', [c(-2.9, .22)]); m.poly(c(-2.92, .17), 'hole'); cockpit(m, [(.6, .06, .3), (.2, .24, .56), (-.4, .24, .56), (-1.0, .06, .3)], .28, [], (.1,), 'n1metal')
    for k in (1, -1): plan(m, k, [(.3, .75, -.3, -.12, .12), (2.05, .4, -.3, -.02, .06), (2.55, .2, -.2, 0, .03)], 'n1metal', 'n1metal', (.7, 1)); plan(m, k, [(.05, -2.1, -2.75, .12, .07), (1.05, -2.2, -2.7, .14, .04)], 'n1metal', 'n1metal', (.6, 0)); m.box((-2.8, min(k*1.05, k*1.09), -.1), (-2.1, max(k*1.05, k*1.09), .75), 'n1metal'); sun(m, (1.5, k*.335, .04), (1, 0, 0), (0, 0, 1), .16)
    return m
def bigbomb(r, l, fat):
    """The two shapes of the 509th: the long one, and the egg of the practice bombs."""
    m = Model(); c = lambda x, q: oval(x, 0, 0, q, q, q, 18, 2); S = [(l*.5, r*.3), (l*.47, r*.72), (l*.4, r*.96), (l*.1, r), (-l*.16, r*.98), (-l*.24, r*.55), (-l*.34, r*.5)] if not fat else [(l*.5, r*.2), (l*.44, r*.62), (l*.3, r*.94), (l*.12, r), (-l*.08, r*.94), (-l*.24, r*.62), (-l*.3, r*.5)]
    loft(m, [c(*s) for s in S], 'bombgreen', [c(*S[-1])]); m.poly(c(*S[0]), 'bombgreen'); q = r*.72 if not fat else r*.8; a, b = -l*.5, -l*.32
    for k in (1, -1): m.box((a, min(k*q, k*(q-.03)), -q), (b, max(k*q, k*(q-.03)), q), 'bombgreen'); m.box((a, -q, min(k*q, k*(q-.03))), (b, q, max(k*q, k*(q-.03))), 'bombgreen')
    [m.poly([(b, 0, 0), (a, 0, 0), (a, s*q, t*q), (b, s*q, t*q)], 'bombgreen') for s in (1, -1) for t in (1, -1)]; return m
MODELS = dict(b29s=b29, b29p=lambda: b29(False), gearb29=gearb29, p47n=p47n, f6f5=f6f5, a6m5=a6m5, n1k2=n1k2, ki84=ki84, j2m3=j2m3, d4y3=d4y3, g4m2=g4m2, gearg4m=gearg4m, ohka=ohka, littleboy=lambda: bigbomb(.36, 3.0, False), pumpkin=lambda: bigbomb(.76, 3.25, True),
    gearn1k=lambda: mains(1.05, 1.9, .3, (1.95, -.42), -4.9, 'n1metal', tz=.05), gearki=lambda: mains(1.0, 1.75, .3, (1.8, -.4), -5.1, 'kigrey', tz=.05), gearj2m=lambda: mains(1.0, 1.75, .3, (1.8, -.45), -4.8, 'n1metal', tz=.05), geard4y=lambda: mains(1.15, 1.75, .32, (1.8, -.4), -5.4, 'n1metal', tz=.1))

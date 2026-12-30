"""The aircraft and ground pieces of the war over Vietnam, 1966 and 1972, for the outside view. Metres, nose along +x, +y is the right wing, the wheels touch the ground at z = -1.97."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, wheel, leg, flat
from red import nvaf, body, cockpit
from f104 import f104
from fleet import full, trunk, nozzle, plate, lines, nose, flaps, speckle, legs
from support import big, engine
import ground
from ground import cyl, prism, rect, tracks, tank_r
add_ramps(night=ramp('08090d', '15171c', '24272d', '3a3e46'), straw=ramp('3a2c16', '7a6234', 'b09a58', 'd8c684'), junkred=ramp('32140e', '6a3220', '96502e', 'c07c48'), bargrey=ramp('3a4046', '6d757b', '9aa3a6', 'c9cfcd'))
SEA = ('seagreen', 'seadark')

def f105():
    """The Thunderchief: long, waisted in the middle, with intakes swept forwards in the wing roots and small wings."""
    m = Model(); U, D = 'seatan', 'snowy'
    ring = body(m, [(7.9, -.12, .5, .52, .5), (6.6, 0, .66, .7, .7), (5, .08, .74, .84, .86), (3, .1, .78, .84, .92), (.8, .1, .7, .8, .9), (-1.5, .12, .68, .78, .86), (-4, .14, .76, .8, .84), (-6.6, .14, .72, .74, .74), (-8, .14, .66, .66, .66)], 20, 2.2, U, D); nose(m, 10.4, ring, 7.9, 'black', -.3); lines(m, ring, (7.88, 6.4, 2.8, .2, -2.4, -5)); leg(m, (10.35, 0, -.3), (11.4, 0, -.32), .025)
    cockpit(m, [(6.7, .1, .7), (6.2, .36, 1.02), (5.5, .45, 1.26), (4.7, .46, 1.3), (3.8, .38, 1.16)], .55, [(4.0, .42, 1.18), (2.6, .46, 1.08), (0, .4, 1), (-3, .3, .98)], (6.0, 3.95), U)
    m.box((7.2, -.62, -.2), (8.0, -.5, -.06), 'hole'); m.box((6.2, -.72, -.26), (7.3, -.6, .02), U)                # the cannon looks out on the left of the nose
    for k in (1, -1):
        trunk(m, k, [(2.0, 1.15, .02, .42, .32), (1.0, 1.12, .02, .46, .34), (-.8, .98, .04, .42, .34), (-3, .7, .06, .34, .3)], U, D, 0, (), 2.4); plate(m, k, [(2.1, .75), (2.95, 1.55), (1.2, 1.6)], U, D, .2, .7, .14)       # the lip of the intake sweeps forwards
        w = Surf((2.0, k*1.0, .06), (-2.6, k*1.0, .06), (-2.6, k*5.3, -.16), (-4.3, k*5.3, -.16), (0, 0, 1), (.3, .1)); w.skin(m, U, D); flaps(w, m, U, .55); w.patch(m, .5, .506, .1, .7, 'seam')
        t = Surf((-6.0, k*.6, -.3), (-8.3, k*.6, -.3), (-8.1, k*2.7, -.36), (-9.4, k*2.7, -.36), (0, 0, 1), (.14, .05)); t.skin(m, U, D)
        full(m, w.at(.5, .42, 1, .03), (1, 0, 0), (0, 1, 0), .4) if k < 0 else None; full(m, (-3.2, k*.76, .16), (1, 0, 0), (0, 0, 1), .32); m.box((-7.6, k*.68-.04, -.3), (-6.6, k*.68+.04, .3), 'seam')
    v = Surf((-3.6, 0, .85), (-7.9, 0, .72), (-7.2, 0, 3.9), (-8.8, 0, 3.9), (0, 1, 0), (.2, .07)); v.skin(m, U, U); v.patch(m, .06, .7, .76, .775, 'seam', lift=.02); v.patch(m, .9, .99, .01, .99, 'dielec'); v.patch(m, .62, .74, .1, .6, 'snowy', lift=.02); loft(m, [oval(x, 0, 1.06, w, w*1.5, w, 10, 2.2) for x, w in ((-2.6, .12), (-3, .16), (-5, .1))], U); m.box((-2.62, -.09, .98), (-2.56, .09, 1.24), 'hole')
    f = Surf((-5.0, 0, -.66), (-7.9, 0, -.6), (-6.3, 0, -1.4), (-7.9, 0, -1.3), (0, 1, 0), (.08, .05)); f.skin(m, D, D); nozzle(m, 0, .14, [(-8, .66), (-8.6, .72), (-9.3, .66)], 'bare'); return speckle(m, U, SEA)

def f104c():
    """The body of the F-104G in the colours of Southeast Asia, with the American star and the refuelling pipe bolted on its left side."""
    m = Model(); m.p = [q if q[0] != 'p' else (*q[:3], dict(silver='seatan', belly='snowy').get(q[3], q[3]), *q[4:]) for q in f104().p if q[0] != 'p' or q[3] not in ('rocblue', 'rocwhite')]
    leg(m, (1.6, -.86, .28), (4.7, -.8, .62), .05, 'store'); leg(m, (4.7, -.8, .62), (6.6, -.8, .66), .045, 'store'); leg(m, (4.5, -.5, .5), (4.7, -.8, .62), .04, 'store')
    speckle(m, 'seatan', SEA); [full(m, (.1, s*.92, .1), (1, 0, 0), (0, 0, 1), .3) for s in (1, -1)]; full(m, (-1.6, -1.9, -.1), (1, 0, 0), (0, .985, .17), .42); return m

def guns(m, ring, k, t):
    """One of the four cannon of the Super Sabre: a long trough in the skin, `t` steps of the body's outline below its side, with the muzzle in its front end."""
    def at(x, u, g=.012): r = ring(x, g); q = (len(r)-.5-u if k > 0 else len(r)/2-.5+u) % len(r); a = int(q); return tuple(np.array(r[a])*(1-q+a)+np.array(r[(a+1) % len(r)])*(q-a))
    m.poly([at(4.25, t-.16), at(5.35, t-.12), at(5.35, t+.12), at(4.25, t+.16)], 'hole'); leg(m, at(4.8, t, .01), at(5.3, t, .02), .03, 'bare')
def f100():
    """The Super Sabre: a flat oval mouth, a low swept wing with a kink in its back edge, and a round tailpipe."""
    m = Model(); U, D = 'seatan', 'snowy'
    ring = body(m, [(6.7, -.16, .6, .32, .32), (5.8, -.06, .72, .5, .46), (4.6, .04, .78, .68, .66), (3, .1, .8, .78, .8), (.8, .12, .8, .82, .86), (-2, .14, .78, .8, .84), (-4.6, .18, .7, .74, .7), (-6.4, .2, .6, .62, .58)], 20, 2.3, U, D); lip = ring(6.7); mid = np.mean(lip, 0); inn = [tuple(mid+(np.array(p)-mid)*.86+[-.04, 0, 0]) for p in lip]; deep = [tuple(mid+(np.array(p)-mid)*.62+[-1.2, 0, 0]) for p in lip]; loft(m, [lip, inn], 'bare'); loft(m, [inn, deep], 'hole', [deep]); lines(m, ring, (5.6, 4, .6, -1.4, -3.6))
    cockpit(m, [(5.3, .1, .56), (4.8, .36, .92), (4.1, .47, 1.2), (3.3, .47, 1.26), (2.4, .38, 1.12)], .5, [(2.6, .42, 1.14), (1.2, .44, 1.04), (-1, .36, .98), (-3.4, .24, .94)], (4.6, 2.55), U); leg(m, (6.6, 0, -.5), (9.0, 0, -.52), .035, 'store')           # the long probe for air speed under the mouth
    for k in (1, -1):
        w = Surf((2.6, k*.7, -.44), (-2.7, k*.7, -.44), (-2.0, k*5.85, -.36), (-3.9, k*5.85, -.36), (0, 0, 1), (.34, .1)); w.skin(m, U, D); flaps(w, m, U, .45); w.patch(m, .2, .98, .115, .15, 'bare', (1,)); full(m, w.at(.55, .42, 1, .03), (1, 0, 0), (0, 1, 0), .42) if k < 0 else None; full(m, (-1.4, k*.82, .3), (1, 0, 0), (0, 0, 1), .3); m.poly([(-2.6, k*.7, -.44), (-3.6, k*.7, -.44), (-3.05, k*2.4, -.42)], U)
        t = Surf((-4.6, k*.5, -.34), (-6.8, k*.5, -.34), (-7.0, k*2.85, -.36), (-8.1, k*2.85, -.36), (0, 0, 1), (.14, .05)); t.skin(m, U, D); [guns(m, ring, k, t) for t in (.82, 1.62)]
    v = Surf((-2.6, 0, .86), (-6.2, 0, .74), (-5.6, 0, 3.1), (-7.4, 0, 3.1), (0, 1, 0), (.18, .07)); v.skin(m, U, U); v.patch(m, .5, .95, .78, .795, 'seam', lift=.02); v.patch(m, .88, .99, .01, .99, 'dielec'); v.patch(m, .6, .74, .1, .6, 'snowy', lift=.02); m.box((-7.9, -.09, 2.3), (-6.6, .09, 2.55), 'dielec'); nozzle(m, 0, .2, [(-6.4, .58), (-7.0, .56), (-7.7, .5)], 'bare')
    leg(m, (-1.6, 2.35, -.5), (3.2, 2.25, -.62), .05, 'store'); leg(m, (3.2, 2.25, -.62), (3.6, 2.25, -.62), .08, 'store'); return speckle(m, U, SEA)       # the refuelling probe sits under the right wing

def a1():
    """The Skyraider: a great round engine, a deep body, a straight wing full of racks, and a wheel at the tail."""
    m = Model(); U, D = 'dove', 'snowy'
    ring = body(m, [(4.3, 0, .68, .68, .68), (3.9, 0, .78, .78, .78), (2.7, 0, .78, .8, .82), (1.6, .02, .68, .86, .9), (0, .04, .6, .84, .86), (-2, .1, .46, .66, .6), (-4.4, .2, .28, .44, .34), (-6.6, .3, .1, .16, .12)], 20, 2.05, U, D); c = lambda x, r: oval(x, 0, 0, r, r, r, 20, 2); loft(m, [ring(4.3), c(4.4, .6)], U); loft(m, [c(4.4, .6), c(3.9, .56)], 'hole', [c(3.9, .56)]); loft(m, [c(4.86, .04), c(4.74, .15), c(4.4, .24), c(4.1, .26)], 'store'); lines(m, ring, (3.8, 2.6, 1.4, -1, -3))
    for i in range(18): a = i*math.tau/18; leg(m, (4.3, math.cos(a)*.24, math.sin(a)*.24), (4.3, math.cos(a)*.54, math.sin(a)*.54), .045, 'store')
    m.poly([(3.9, -.34, .72), (3.9, .34, .72), (1.9, .3, .87), (1.9, -.3, .87)], 'black')                      # dull black ahead of the glass
    cockpit(m, [(1.95, .14, .86), (1.5, .4, 1.2), (.9, .44, 1.5), (.1, .44, 1.54), (-.8, .34, 1.28), (-1.4, .16, .96)], .74, [(-1.1, .3, .84), (-3, .2, .62)], (1.4, .5), U)
    for k in (1, -1):
        w = Surf((1.55, k*.5, -.62), (-1.35, k*.5, -.62), (.9, k*7.5, -.06), (-.55, k*7.5, -.06), (0, 0, 1), (.42, .12)); w.skin(m, U, D); flaps(w, m, D, .5); w.patch(m, .43, .436, .02, .98, 'seam', lift=.02); full(m, w.at(.62, .45, 1, .03), (1, 0, 0), (0, 1, 0), .46) if k < 0 else None; full(m, (-2.2, k*.5, .16), (1, 0, 0), (0, 0, 1), .3)
        for a in (.3, .37): q = w.at(a, .1, 1, -.05); leg(m, tuple(q), (q[0]+.85, q[1], q[2]), .045, 'black')                 # two cannons in each wing
        for i in range(6): y = 3.5+i*.62; z = -.62+(y-.5)*.08; m.box((-.1, k*y-.035, z-.3), (.8, k*y+.035, z-.12), D)          # the row of small racks outside the fold
        t = Surf((-5.0, k*.14, .5), (-6.5, k*.14, .5), (-5.5, k*2.4, .52), (-6.4, k*2.4, .52), (0, 0, 1), (.13, .06)); t.skin(m, U, D); t.patch(m, .05, .97, .6, .62, 'seam')
        [m.box((2.1-i*.16, k*.7-.03, .16-i*.13), (2.5-i*.16, k*.7+.05, .24-i*.13), 'soot') for i in range(4)]; m.poly([(2.0, k*.7, .3), (.2, k*.625, .2), (.2, k*.625, -.3), (2.0, k*.7, -.3)], 'gulldk')
    v = Surf((-4.4, 0, .5), (-6.2, 0, .4), (-5.4, 0, 2.6), (-6.5, 0, 2.5), (0, 1, 0), (.15, .06)); v.skin(m, U, U); r = Surf((-6.2, 0, .3), (-6.9, 0, .3), (-6.4, 0, 2.5), (-7.0, 0, 2.4), (0, 1, 0), (.06, .03)); r.skin(m, 'snowy', 'snowy'); v.patch(m, .76, .97, .02, .98, 'royal', lift=.02); v.patch(m, .66, .76, .02, .98, 'gold2', lift=.02); leg(m, (-5.6, 0, .1), (-7.0, 0, -.1), .04, 'store'); return m
add_ramps(gulldk=ramp('33383e', '5b6268', '868c8e', 'b0b4b2'))
def geara1():
    """The jet stands on its tail wheel with the nose 11 degrees up, so the main wheels reach lower than on the others."""
    m = Model()
    for s in (1, -1): leg(m, (1.1, s*2.2, -.55), (1.0, s*2.25, -1.78), .1); leg(m, (.4, s*2.2, -.55), (.95, s*2.25, -1.4), .05); wheel(m, 1.0, s*2.42, -1.77, .4, .24); m.box((.5, s*2.02-.02, -1.3), (1.5, s*2.02+.02, -.55), 'snowy')
    leg(m, (-5.1, 0, .1), (-5.5, 0, -.74), .06); wheel(m, -5.5, 0, -.74, .2, .12); return m

def mig17():
    """The MiG-17F: a pipe with a mouth, wings swept 45 degrees with three fences each, and the tailplane high on the fin."""
    m = Model(); U = D = 'nvgreen'
    ring = body(m, [(4.9, 0, .5, .5, .5), (4.2, .02, .6, .62, .62), (3, .04, .7, .74, .74), (1, .06, .74, .78, .78), (-1, .06, .72, .76, .74), (-3, .1, .6, .62, .58), (-5, .14, .44, .44, .42)], 20, 2.05, U, D); c = lambda x, r: oval(x, 0, 0, r, r, r, 20, 2); loft(m, [ring(4.9), c(5.05, .45)], 'bare'); loft(m, [c(5.05, .45), c(4.2, .4)], 'hole', [c(4.2, .4)]); m.box((4.3, -.03, -.42), (4.98, .03, .42), 'bare'); lines(m, ring, (4.1, 2.8, .4, -1.6, -3.4))
    leg(m, (3.9, .3, -.5), (5.3, .3, -.52), .06, 'black'); [leg(m, (3.9, -.3, z), (4.9, -.3, z-.02), .04, 'black') for z in (-.42, -.6)]; [m.box((2.6, s*.3-.09, -.76), (4.1, s*.3+.09, -.6), D) for s in (1, -1)]                    # one big cannon on the right, two smaller on the left
    cockpit(m, [(3.7, .1, .7), (3.3, .34, 1.0), (2.8, .42, 1.24), (2.1, .42, 1.28), (1.2, .3, 1.12)], .54, [(1.4, .36, 1.12), (.2, .34, 1.0), (-1.6, .24, .88)], (3.15, 1.35), U)
    for k in (1, -1):
        w = Surf((2.1, k*.66, -.06), (-1.3, k*.66, -.06), (-2.2, k*4.8, -.3), (-3.8, k*4.8, -.3), (0, 0, 1), (.24, .1)); w.skin(m, U, D); flaps(w, m, D, .55); [nvaf(m, w.at(.66, .45, s, .03), (0, k, -.05), (1, 0, 0), .36) for s in (1, -1)]
        for a in (.27, .5, .74): p, q = w.at(a, .04, 1), w.at(a, .97, 1); m.poly([tuple(p), tuple(q), (q[0], q[1], q[2]+.12), (p[0]-.2, p[1], p[2]+.2)], U); m.poly([(p[0], p[1]+.02, p[2]), (q[0], q[1]+.02, q[2]), (q[0], q[1]+.02, q[2]+.12), (p[0]-.2, p[1]+.02, p[2]+.2)], U)
        t = Surf((-4.6, k*.08, 1.5), (-5.8, k*.08, 1.5), (-6.0, k*1.6, 1.56), (-6.8, k*1.6, 1.56), (0, 0, 1), (.09, .04)); t.skin(m, U, D); m.box((-4.6, k*.5-.02, -.1), (-3.6, k*.5+.04, .5), 'seam'); [m.box((x, k*.69-.02, -.2), (x+.2, k*.69+.04, .1), 'plared') for x in (2.3, 1.98, 1.66, 1.34)]
    v = Surf((-1.9, 0, .7), (-5.0, 0, .5), (-5.0, 0, 2.6), (-6.4, 0, 2.6), (0, 1, 0), (.16, .07)); v.skin(m, U, U); v.patch(m, .1, .86, .78, .795, 'seam', lift=.02); v.patch(m, .88, .99, .01, .99, 'dielec'); nozzle(m, 0, .14, [(-5, .42), (-5.3, .42), (-5.7, .36)], 'bare'); speckle(m, U, ('nvdark', 'nvgreen'), .7); [nvaf(m, (-3.9, s*.1, 1.2), (1, 0, 0), (0, 0, 1), .26) for s in (1, -1)]; return m

# ---- the big ones
def b52(U='seatan', D='night', fin=9.8):
    """The B-52D: 48 m long and 56 across, tall fin, eight engines in four pairs, camouflage above and black below."""
    m = big([(23, -.6, .75, .8, .9), (21, -.2, 1.35, 1.6, 1.5), (18, 0, 1.6, 2.0, 1.8), (6, 0, 1.65, 2.0, 1.85), (-10, .1, 1.6, 1.9, 1.7), (-19, .5, 1.1, 1.3, 1.0), (-24, .8, .5, .6, .5)], U, D, [((9.6, 1.4, 1.5), (-1.2, 1.4, 1.5), (-9.6, 28, .4), (-12.8, 28, .4), (1.1, .3))], [((-18.4, .7, .9), (-23, .7, .9), (-22.4, 8, 1.2), (-24.4, 8, 1.2), (.4, .16))], [((-14.6, 0, 2.2), (-22.6, 0, 1.6), (-19.4, 0, fin), (-23.4, 0, fin), (.6, .24))], (21.6, 19.8), ('b', (-13, .5, .7)), 3)
    m.p = [q for q in m.p if q[3] not in ('mark',)]; [full(m, (-12, s*1.66, .4), (1, 0, 0), (0, 0, 1), .8) for s in (1, -1)]
    for y, x in ((10.6, 6.0), (18.4, .8)):
        for s in (1, -1): [engine(m, x+.6, s*(y+o), -1.1, 5.0, .68, D) for o in (-.72, .72)]; m.poly([(x-.6, s*y, -.5), (x-4, s*y, -.5), (x-6.4, s*y, .8), (x-2.6, s*y, .9)], D)
    for s in (1, -1): loft(m, [oval(x, s*23.6, .1, w, w, w, 10, 2) for x, w in ((-2.8, .06), (-4, .42), (-8.4, .42), (-10.4, .06))], D); Surf((-7.6, s*27, .5), (-8.6, s*27, .5), (-7.6, s*27.1, -1), (-8.4, s*27.1, -1), (0, 1, 0), (.1, .1)).skin(m, D, D)
    return speckle(m, U, SEA, 2.6) if U == 'seatan' else m
def kc135():
    """The KC-135A in plain silver: narrow engines, a cabin without windows, and the boom under its tail."""
    U = 'silver'; r = 1.85; m = big([(19.2, -.3, .85, .9, .95), (17, 0, 1.45, 1.65, 1.6), (13.6, .1, r, r, r), (-8, .1, r, r, r), (-15.6, .7, 1.1, 1.2, 1.1), (-19.6, 1.1, .35, .4, .4)], U, U, [((7.4, 1.5, -.9), (-3.4, 1.5, -.9), (-8.4, 19.9, .6), (-11, 19.9, .6), (.85, .24))], [((-15.8, .5, .9), (-19, .5, .9), (-18.6, 6.4, 1.3), (-20.4, 6.4, 1.3), (.3, .14))], [((-13, 0, 1.9), (-18.6, 0, 1.6), (-18, 0, 8.4), (-20.6, 0, 8.4), (.4, .16))], (17.6, 15.9), ('b', (4, .5, .9)))
    m.p = [q for q in m.p if q[3] not in ('mark',)]; [full(m, (-10, s*1.78, .4), (1, 0, 0), (0, 0, 1), .8) for s in (1, -1)]
    for y, x, z in ((8, 5.6, -2.0), (13.6, 1.2, -1.5)):
        for s in (1, -1): engine(m, x, s*y, z, 5.2, .66, U); m.poly([(x-.8, s*y, z+.55), (x-4.2, s*y, z+.55), (x-5.6, s*y, z+1.6), (x-3, s*y, z+1.6)], U)
    m.poly([(18.6, -.3, .75), (18.6, .3, .75), (16.6, .4, 1.68), (16.6, -.4, 1.68)], 'black'); m.box((-14.2, -.55, -1.25), (-11.4, .55, -.6), U); leg(m, (-13.6, 0, -1.1), (-19.4, 0, -2.6), .14, 'gulldk'); leg(m, (-19.4, 0, -2.6), (-22, 0, -3.3), .08, 'store'); [m.poly([(-17.2, 0, -2.05), (-18.2, 0, -2.3), (-18.4, s*1.3, -1.7), (-17.6, s*1.3, -1.5)], 'gulldk') for s in (1, -1)]; return m

def jolly():
    """The HH-3E rescue helicopter: a boat-like body with a ramp, side floats and five blades. The blades are part of `jolly`, and rotorless is not needed: it is seen flying."""
    m = Model(); U, D = 'seatan', 'snowy'
    ring = body(m, [(8.1, -.3, .7, .75, .7), (7, 0, 1.1, 1.2, 1.1), (5, .1, 1.15, 1.35, 1.25), (-2, .1, 1.15, 1.35, 1.25), (-4.6, .5, .8, .95, .8), (-9.6, 1.2, .3, .35, .3)], 16, 3, U, D); m.poly([(8.15, -.55, -.05), (8.15, .55, -.05), (6.9, .8, 1.2), (6.9, -.8, 1.2)], 'canopy'); [m.poly([(7.9, s*.72, -.1), (6.4, s*1.14, -.1), (6.4, s*1.0, 1.0), (7.0, s*.9, 1.0)], 'canopy') for s in (1, -1)]; lines(m, ring, (6.2, 2, -1.5))
    for s in (1, -1): loft(m, [oval(x, s*1.75, -.85, w, .42, .42, 10, 2.6) for x, w in ((.2, .1), (-.6, .5), (-2.4, .5), (-3.2, .1))], D); m.box((-2.2, min(s*1.1, s*1.7), -.7), (-1, max(s*1.1, s*1.7), -.5), U); loft(m, [oval(x, s*.55, 1.85, .42, .42, .42, 12, 2) for x in (4.2, 1.2)], U); loft(m, [oval(4.2, s*.55, 1.85, .4, .4, .4, 12, 2), oval(3.7, s*.55, 1.85, .3, .3, .3, 12, 2)], 'hole', [oval(3.7, s*.55, 1.85, .3, .3, .3, 12, 2)]); wheel(m, -1.7, s*1.8, -1.5, .36, .3); full(m, (-3.2, s*1.12, .5), (1, 0, 0), (0, 0, 1), .34); [m.box((x, s*1.12-.03, .1), (x+.5, s*1.12+.05, .6), 'canopy') for x in (3.6, 1.6)]
    m.box((3.4, 1.12, -.8), (5.0, 1.2, .9), 'hole'); m.box((-2.6, -.6, 1.3), (1.4, .6, 2.1), U); wheel(m, 5.6, 0, -1.6, .3, .3); leg(m, (.2, 0, 2.0), (.2, 0, 3.0), .16, 'gulldk')
    for i in range(5): a = i*math.tau/5+.3; c, s = math.cos(a), math.sin(a); q = lambda r, w: (.2+r*c-w*s, r*s+w*c, 3.0-.012*r*r+.1); m.poly([q(.5, -.2), q(9.4, -.23), q(9.4, .23), q(.5, .2)], 'propel')
    v = Surf((-8.0, 0, 1.3), (-9.6, 0, 1.1), (-9.7, 0, 3.6), (-10.7, 0, 3.6), (0, 1, 0), (.22, .14)); v.skin(m, U, U); Surf((-9.7, .1, 3.2), (-10.6, .1, 3.2), (-9.9, 2.4, 3.3), (-10.6, 2.4, 3.3), (0, 0, 1), (.1, .06)).skin(m, U, D)
    for i in range(5): a = i*math.tau/5; m.poly([(-10.2+r*math.cos(a)-w*math.sin(a), -.3, 3.3+r*math.sin(a)+w*math.cos(a)) for r, w in ((.1, -.09), (1.5, -.09), (1.5, .09), (.1, .09))], 'propel')
    leg(m, (7.6, .5, -.7), (10.4, .5, -.72), .05, 'store'); return speckle(m, U, SEA, 1.1)

# ---- on the ground; the origin is on the ground in the middle
def sa2():
    """A launcher with its missile raised, on the round earth bank it stands behind."""
    m = Model(); cyl(m, (0, 0, 0), (0, 0, .5), 1.7, 'olive', n=12, r2=1.5); m.box((-1.6, -.6, .5), (1.4, .6, 1.2), 'olive', 'plate'); [m.box((x-.15, y-.15, 0), (x+.15, y+.15, .3), 'olive') for x, y in ((2.8, 0), (-2.8, 0), (0, 2.8), (0, -2.8))]; [cyl(m, (0, 0, .4), (x, y, .2), .13, 'olive', n=5) for x, y in ((2.8, 0), (-2.8, 0), (0, 2.8), (0, -2.8))]
    e = math.radians(42); c, s = math.cos(e), math.sin(e); P = lambda t, w=0, h=0: (-2.2+t*c-h*s, w, 1.5+t*s+h*c); cyl(m, P(-.4), P(6.4), .17, 'olive', n=5); [cyl(m, P(3.6, y), (.6, y*1.6, 1.1), .09, 'olive', n=4) for y in (.3, -.3)]
    B = lambda a, b, r, q, mat, n=10: cyl(m, P(a, 0, .72), P(b, 0, .72), r, mat, n=n, r2=q); B(-.3, 2.5, .33, .33, 'gulldk'); B(2.5, 3.0, .33, .25, 'olive'); B(3.0, 9.0, .25, .25, 'bargrey'); B(9.0, 10.4, .25, .03, 'white')
    for i in range(4):
        a = i*math.pi/2+math.pi/4; u, v = math.cos(a), math.sin(a); F = lambda t, r: P(t, u*r, .72+v*r); m.poly([F(-.2, .3), F(1.8, .3), F(.9, 1.25), F(-.2, 1.25)], 'bargrey'); m.poly([F(4.2, .2), F(6.0, .2), F(4.6, .85), F(4.2, .85)], 'bargrey'); m.poly([F(8.2, .2), F(8.7, .2), F(8.3, .55), F(8.2, .55)], 'bargrey')
    n = 14
    for i in range(n):
        a, b = (math.tau*(k+.5)/(n+1.6)+.45 for k in (i, i+1)); q = lambda t, r, z: (-math.cos(t)*r, math.sin(t)*r, z); m.poly([q(a, 5.2, 0), q(b, 5.2, 0), q(b, 6.4, 1.6), q(a, 6.4, 1.6)], 'khaki', 'bags'); m.poly([q(a, 6.4, 1.6), q(b, 6.4, 1.6), q(b, 9, 0), q(a, 9, 0)], 'leaf2')
    return m
def fansong():
    """The van of the Fan Song radar: a cabin that turns, with a flat trough upright, one lying, and a round dish."""
    m = Model(); [ground.wheel(m, x, y, .5, .3) for x in (2.2, -2.2) for y in (1.15, -1.15)]; m.box((-3, -1.1, .7), (3, 1.1, 1.1), 'olive'); m.box((-2.5, -1.25, 1.2), (2.1, 1.25, 3.4), 'olive', 'panel'); m.box((-2.52, -.4, 1.3), (-2.48, .4, 3.0), 'black'); m.box((2.1, -.9, 1.8), (2.8, .9, 3.1), 'olive', 'rib')
    m.box((2.2, -3.7, 3.3), (2.9, 3.7, 3.85), 'olive', 'rib'); m.box((2.9, -3.6, 3.35), (2.96, 3.6, 3.8), 'gulldk'); m.box((2.2, 1.35, .9), (2.9, 1.85, 6.9), 'olive', 'rib'); m.box((2.9, 1.4, 1), (2.96, 1.8, 6.8), 'gulldk')
    for y, z, r in ((-1.6, 5.1, .95), (.2, 5.3, .55)): cyl(m, (2.4, y, z), (2.75, y, z), r*.35, 'olive', n=12, r2=r); cyl(m, (2.75, y, z), (3.2, y, z), .05, 'black', n=4); cyl(m, (2.3, y, 3.4), (2.4, y, z), .1, 'olive', n=4)
    [cyl(m, (-1.6, y, 3.4), (-1.6, y, 6.4), .04, 'black', n=4) for y in (-.8, .8)]; [m.box((x-.3, y-.2, 0), (x+.3, y+.2, .25), 'bark') for x in (2.9, -2.9) for y in (1.9, -1.9)]; [cyl(m, (x*.8, y*.55, .9), (x, y, .2), .08, 'olive', n=4) for x in (2.9, -2.9) for y in (1.9, -1.9)]; return m
def crew(m, x, y, z=0, sit=False, mat='olive'):
    h = .45 if sit else .85; [cyl(m, (x+(.45 if sit else 0), y+s*.1, z), (x, y+s*.1, z+h), .085, mat, n=4) for s in (1, -1)]; cyl(m, (x, y, z+h), (x, y, z+h+.55), .19, mat, n=6, r2=.21); cyl(m, (x, y, z+h+.55), (x, y, z+h+.78), .1, 'face', n=6); cyl(m, (x, y, z+h+.74), (x, y, z+h+.9), .24, 'straw', n=8, r2=.09); return m
def flak57():
    """The 57 mm gun in a ring of earth and sandbags, with its crew."""
    m = Model(); cyl(m, (0, 0, .25), (0, 0, .7), .8, 'olive', n=10, r2=.6); [ground.wheel(m, x, y, .42, .22) for x in (1.7, -1.7) for y in (1.0, -1.0)]; [m.box((-2.4, y-.1, .35), (2.4, y+.1, .5), 'olive') for y in (.4, -.4)]; [cyl(m, (0, 0, .4), (0, y, .15), .1, 'olive', n=4) for y in (2.1, -2.1)]
    e = math.radians(50); c, s = math.cos(e), math.sin(e); P = lambda t, y=0: (t*c-.3, y, 1.5+t*s); cyl(m, P(-1.1), P(1.2), .2, 'olive', n=6); cyl(m, P(1.2), P(4.6), .085, 'gulldk', n=6); cyl(m, P(4.5), P(4.95), .15, 'black', n=6); [m.box((-.5, y-.05, .7), (.5, y+.05, 1.75), 'olive') for y in (.32, -.32)]; m.poly([(.6, -.9, .9), (.6, -.3, .9), (.35, -.3, 2.1), (.35, -.9, 2.1)], 'olive', 'plate'); m.poly([(.6, .3, .9), (.6, .9, .9), (.35, .9, 2.1), (.35, .3, 2.1)], 'olive', 'plate')
    crew(m, -.5, .85, .4, True); crew(m, -.5, -.85, .4, True); crew(m, -1.9, .5); crew(m, -2.4, -1.1); crew(m, 1.6, 2.1, mat='khaki'); [m.box((-2.9, y, 0), (-2.0, y+.35, .3), 'bark') for y in (1.4, 1.9)]
    n = 16
    for i in range(n):
        if i == 8: continue
        a, b = (math.tau*(k)/n for k in (i, i+1)); q = lambda t, r, z: (math.cos(t)*r, math.sin(t)*r, z); m.poly([q(a, 3.9, 0), q(b, 3.9, 0), q(b, 4.0, 1.15), q(a, 4.0, 1.15)], 'khaki', 'bags'); m.poly([q(a, 4.0, 1.15), q(b, 4.0, 1.15), q(b, 4.6, 1.1), q(a, 4.6, 1.1)], 'khaki', 'bags'); m.poly([q(a, 4.6, 1.1), q(b, 4.6, 1.1), q(b, 6, 0), q(a, 6, 0)], 'leaf2')
    return m
def t54():
    """Five big wheels a side with a gap after the first, a dome for a turret and a long gun."""
    m = Model(); tracks(m, -3.1, 3.1, 1.36, .58, 1.05, 5, 'olive'); prism(m, rect(-3.0, 2.6, 1.1), rect(-3.0, 1.9, 1.1), .55, 1.3, 'olive', 'plate'); m.poly([(2.6, -1.1, .55), (3.1, -1.1, .8), (3.1, 1.1, .8), (2.6, 1.1, .55)], 'olive'); m.poly([(3.1, -1.1, .8), (3.1, 1.1, .8), (1.9, 1.1, 1.3), (1.9, -1.1, 1.3)], 'olive', 'plate'); [m.box((-3.0, s*1.4-.32, 1.06), (3.0, s*1.4+.32, 1.16), 'olive') for s in (1, -1)]; [m.box((x, s*1.42-.24, 1.16), (x+1, s*1.42+.24, 1.38), 'olive') for x in (-2.3, -1.1, .1) for s in (1, -1)]
    dome = [(1.3*math.cos(t)*(1.12 if math.cos(t) > 0 else 1), 1.12*math.sin(t)) for t in (math.tau*(i+.5)/12 for i in range(12))]; prism(m, dome, [(x*.86, y*.86) for x, y in dome], 1.3, 1.75, 'olive'); prism(m, [(x*.86, y*.86) for x, y in dome], [(x*.42-.1, y*.42) for x, y in dome], 1.75, 2.12, 'olive'); cyl(m, (1.1, 0, 1.68), (5.2, 0, 1.8), .085, 'gulldk', n=7); cyl(m, (4.9, 0, 1.79), (5.3, 0, 1.8), .13, 'gulldk', n=7); [cyl(m, (-.4, y, 2.0), (-.4, y, 2.24), .3, 'olive', n=8) for y in (.42, -.42)]; cyl(m, (-.5, .42, 2.45), (.8, .42, 2.5), .05, 'black', n=4)
    [cyl(m, (-3.3, y, 1.25), (-3.3, y*.2, 1.25), .24, 'olive', n=8) for y in (1.1, -1.1)]; m.box((.86, .42, 1.65), (1.2, .66, 1.9), 'black'); [ground.crown(m, (x, y, z), .55, 'leaf', .5, 6) for x, y, z in ((-2.2, .5, 1.3), (-1.7, -.8, 1.3))]; return m
def zil():
    """The army lorry of the Trail with branches tied over it."""
    m = Model(); m.box((-3.2, -.45, .75), (3.0, .45, 1.0), 'black'); m.box((1.2, -.6, 1.0), (2.9, .6, 1.75), 'olive', 'rib'); [m.box((1.4, s*.95-.28, .95), (2.8, s*.95+.28, 1.2), 'olive') for s in (1, -1)]; m.box((.1, -1.15, .95), (1.25, 1.15, 2.35), 'olive'); m.poly([(1.27, -1.0, 1.75), (1.27, 1.0, 1.75), (1.15, .95, 2.3), (1.15, -.95, 2.3)], 'glass'); m.box((2.9, -.55, 1.0), (2.96, .55, 1.6), 'black', 'rib'); m.box((-3.4, -1.2, 1.0), (0, 1.2, 1.7), 'olive', 'rib'); m.poly([(-3.4, -1.18, 1.7), (0, -1.18, 1.7), (0, -.8, 2.75), (-3.4, -.8, 2.75)], 'khaki', 'rib'); m.poly([(-3.4, 1.18, 1.7), (0, 1.18, 1.7), (0, .8, 2.75), (-3.4, .8, 2.75)], 'khaki', 'rib'); m.poly([(-3.4, -.8, 2.75), (0, -.8, 2.75), (0, .8, 2.75), (-3.4, .8, 2.75)], 'khaki', 'rib'); m.poly([(-3.42, -1.18, 1.7), (-3.42, 1.18, 1.7), (-3.42, .8, 2.7), (-3.42, -.8, 2.7)], 'black')
    [ground.wheel(m, x, s*1.0, .5, .3) for x in (2.1, -1.4, -2.5) for s in (1, -1)]; [ground.crown(m, c, r, k, .55, 6) for c, r, k in (((-2.6, .3, 2.5), 1.0, 'leaf'), ((-1.2, -.4, 2.5), 1.1, 'leaf2'), ((-.2, .5, 2.4), .8, 'leaf'), ((.7, -.2, 2.2), .75, 'leaf2'), ((2.0, .1, 1.6), .6, 'leaf'), ((-3.0, -.7, 1.9), .7, 'leaf'))]; return m
def truss():
    """One 40 m span of a steel railway and road bridge along +x with a pier under each end's half. The road is at z = 0; the piers go 26 m down."""
    m = Model(); W = 5.2; H = 9.5; m.box((-20, -W-1.8, -.5), (20, W+1.8, 0), 'conc', 'conc'); m.box((-20, -W, -1.5), (20, -W+.5, -.5), 'rust'); m.box((-20, W-.5, -1.5), (20, W, -.5), 'rust'); [m.box((-20, y-.06, 0), (20, y+.06, .14), 'black') for y in (.72, -.72)]; [m.box((x, -1.3, -.02), (x+.5, 1.3, .06), 'bark') for x in range(-20, 20, 2)]
    B = lambda a, b, r=.24: cyl(m, a, b, r, 'rust', n=4)
    for y in (W, -W):
        B((-20, y, H), (20, y, H), .32); B((-20, y, .1), (20, y, .1), .3)
        for i in range(5): x = -20+i*10; i < 4 and B((x, y, .1), (x+5, y, H)); i < 4 and B((x+10, y, .1), (x+5, y, H)); i < 4 and B((x+5, y, .1), (x+5, y, H), .16); B((x, y, .1), (x, y, H), .18)
        m.box((-20, y+(1.75 if y > 0 else -1.75)-.04, .9), (20, y+(1.75 if y > 0 else -1.75)+.04, 1.0), 'rust')
    for i in range(9): x = -20+i*5; B((x, -W, H), (x, W, H), .16); i < 8 and B((x, -W if i % 2 else W, H), (x+5, W if i % 2 else -W, H), .1)
    for s in (1, -1): a, b = sorted((s*20, s*17.6)); m.box((a, -6.6, -3.2), (b, 6.6, -1.5), 'conc', 'conc'); a, b = sorted((s*20, s*18.2)); m.box((a, -5.6, -26), (b, 5.6, -3.2), 'conc', 'brick')
    return m
def junk():
    """A supply boat of the coast: a wooden hull with eyes, a rounded shelter aft, sacks amidships and a brown sail with battens."""
    m = Model(); st = [(9.4, .25, 1.9), (7, 1.5, 1.35), (2, 2.3, .95), (-4, 2.3, 1.1), (-8, 1.7, 1.9)]
    for s in (1, -1):
        for (a, w, h), (b, u, g) in zip(st, st[1:]): m.poly([(a, s*w, h), (b, s*u, g), (b, s*u*.7, -.5), (a, s*w*.7, -.5)], 'junkred', 'brick')
        m.box((7.4, s*1.3-.05, 1.0), (7.9, s*1.3+.12, 1.3), 'white')
    m.poly([(-8, -1.7, 1.9), (-8, 1.7, 1.9), (-8, 1.2, -.5), (-8, -1.2, -.5)], 'junkred', 'brick'); [m.poly([(a, -w*.95, h-.35), (b, -u*.95, g-.35), (b, u*.95, g-.35), (a, w*.95, h-.35)], 'bark') for (a, w, h), (b, u, g) in zip(st, st[1:])]
    arc = [(1.7*math.cos(t), .9+1.7*math.sin(t)) for t in (math.pi*i/8 for i in range(9))]; [m.poly([(-7, *p), (-2.4, *p), (-2.4, *q), (-7, *q)], 'straw', 'rib') for p, q in zip(arc, arc[1:])]; m.poly([(-2.4, *p) for p in arc], 'black'); m.poly([(-7, *p) for p in arc], 'straw')
    [m.box((x, y-.6, .6), (x+1.1, y+.6, 1.3+(i % 2)*.4), 'khaki', 'bags') for i, (x, y) in enumerate(((-1.8, .8), (-1.8, -.8), (-.5, .7), (-.5, -.7), (.9, 0)))]; cyl(m, (2.6, 0, .5), (2.6, 0, 9.4), .14, 'bark', n=6)
    F = [(.4, 1.8, 4.4), (.1, 3.6, 4.6), (0, 5.4, 4.6), (.3, 7.2, 4.0), (1.4, 9.0, 3.0)]; [m.poly([(a-.4, .14, z), (a-.4+w+.6, .14, z+.2), (b-.4+u+.6, .14, y+.2), (b-.4, .14, y)], 'junkred', 'rib') for (a, z, w), (b, y, u) in zip(F, F[1:])]; [cyl(m, (a-.4, .2, z), (a-.4+w+.6, .2, z+.2), .06, 'straw', n=4) for a, z, w in F]; crew(m, -7.4, 0, 1.4, mat='night'); crew(m, 4.4, .4, .7, mat='night'); return m
MODELS = dict(f105=f105, f104c=f104c, f100=f100, a1=a1, mig17=mig17, geara1=geara1, gear105=lambda: legs(6.2, -.6, 2.75, .44, -.2, 'snowy', 2.65), gear100=lambda: legs(3.9, -.9, 2.0, .4, -.5, 'snowy', 1.75, True), gearmig17=lambda: legs(3.3, -.6, 1.9, .34, -.2, 'nvgreen', 1.8),
    b52=b52, kc135=kc135, jolly=jolly, sa2=sa2, fansong=fansong, flak57=flak57, t54=t54, zil=zil, truss=truss, junk=junk)

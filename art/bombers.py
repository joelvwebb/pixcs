"""Bomb bays that open, for every bomber, and the heavy bombers that only the computer flies. Metres, nose along +x, +y is the right wing."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, leg
from red import cockpit
import fleet, early, channel
from ground import cyl
from pacific import fuse, upright, shift, nacelle, ARMY, b25
from channel import plan, plan_tail, bomberwing, nose_engine, glassnose, paint, MODELS as CHANNEL
from pacific import MODELS as PACIFIC
add_ramps(baygreen=ramp('1a2018', '39442f', '5c6a4a', '8a966e'))

# ---- bomb bays
def cut(P, axis, at, below):
    """The part of a flat face on one side of a plane."""
    s = -1 if below else 1; out = []
    for a, b in zip(P, np.roll(P, -1, 0)):
        da, db = s*(a[axis]-at), s*(b[axis]-at)
        if da >= 0: out.append(a)
        if da*db < 0: out.append(a+(b-a)*da/(da-db))
    out = [p for i, p in enumerate(out) if np.linalg.norm(p-out[i-1]) > 1e-4]; return np.array(out) if len(out) > 2 else None
def within(P, c):
    """Is a point inside a face, seen from below?"""
    d = [(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]) for a, b in zip(P, np.roll(P, -1, 0))]; return min(d) >= -1e-6 or max(d) <= 1e-6
def deep(P, c):
    """How high a face is at that point."""
    n = np.cross(P[1]-P[0], P[2]-P[0]); return P[:, 2].mean() if abs(n[2]) < 1e-9 else P[0][2]-(n[0]*(c[0]-P[0][0])+n[1]*(c[1]-P[0][1]))/n[2]
def openbay(m, x0, x1, w, top):
    """Cut two doors out of the belly from x1 back to x0 and `w` to each side, and build the bay behind them up to `top`. Gives the right and left door, still where they were, and the hinge of the right one: across and up."""
    keep, inside, doors, edge = [], [], {1: Model(), -1: Model()}, []
    for q in m.p:
        P = np.asarray(q[1], float) if q[0] == 'p' else None
        if P is None or abs(q[2][2]) < .12 or P[:, 2].mean() > top or P[:, 0].max() <= x0 or P[:, 0].min() >= x1 or np.abs(P[:, 1]).min() >= w and P[:, 1].min()*P[:, 1].max() > 0: keep.append(q); continue
        for axis, lo, hi in ((0, x0, x1), (1, -w, w)):
            for part in (cut(P, axis, lo, True), cut(P, axis, hi, False)):
                if part is not None: keep.append((q[0], part, *q[2:]))
            P = cut(P, axis, lo, False); P = None if P is None else cut(P, axis, hi, True)
            if P is None: break
        if P is None: continue
        for s in (1, -1):
            H = cut(P, 1, 0, s < 0)
            if H is None: continue
            inside.append((s, H, q))
    skin = []
    for s, H, q in inside:                    # wings and spars that cross the bay make room for it: only the outermost skin becomes a door
        c = H.mean(0); low = min((deep(G, c) for t, G, _ in inside if t == s and within(G, c)), default=c[2])
        if c[2] < low+.07: skin.append((s, H, q))
    for s, H, q in skin: doors[s].p.append((q[0], H, *q[2:])); doors[s].poly(H+[0, 0, .035], 'baygreen'); edge += [p[2] for p in H if abs(p[1]) > w-.02]
    z = float(np.median(edge)); low = min(p[2] for s in doors for q in doors[s].p for p in q[1])+.06; m.p = keep; G = 'baygreen'
    m.poly([(x0, -w, top), (x1, -w, top), (x1, w, top), (x0, w, top)], G, 'panel'); [m.poly([(x0, s*w, max(edge)), (x1, s*w, max(edge)), (x1, s*w, top), (x0, s*w, top)], G, 'panel') for s in (1, -1)]; [m.poly([(x, -w, z), (x, 0, low), (x, w, z), (x, w, top), (x, -w, top)], G) for x in (x0, x1)]
    n = max(2, int((x1-x0)/.9)); [m.box((x0+(x1-x0)*i/n-.03, -w, top-.12), (x0+(x1-x0)*i/n+.03, w, top-.01), G) for i in range(1, n)]; return doors[1], doors[-1], (w, z)
# which bombers have them: from, to, half the width, height of the roof. The hinges it prints belong in BAYS of src/looks.rs
BAYS = dict(pe2=(-1.5, 1.5, .42, -.05), blenheim=(-2.4, 1.7, .5, -.02), tbf=(-2.2, 2.75, .72, -.1), sb2c=(-1.3, 1.9, .5, -.1), ju88=(-2.7, 1.45, .56, -.05), mosquito=(-1.7, 1.3, .46, -.05), b25=(-2.5, 1.9, .68, -.05), b25s=(-2.5, 1.9, .68, -.05),
    b17=(-.9, 3.1, .6, -.1), he111=(1.3, 3.3, .6, -.1), do17=(-2.5, .4, .36, -.02), lancaster=(-5.0, 5.2, .72, -.1), halifax=(-3.4, 3.6, .74, -.1), b24=(-2.6, 2.6, .72, -.1), b52=(-4.4, 4.2, 1.2, -.3), b52h=(-4.4, 4.2, 1.2, -.3), badger=(-4, 2.6, .8, -.2),
    f117=(-2.6, 2.4, .9, -.3), f22=(-1.3, 3.0, .95, -.2), f35a=(-1.7, 2.4, .9, -.3), f35b=(-1.7, 2.4, .9, -.3), f35c=(-1.7, 2.4, .9, -.3), j20=(-1.4, 3.2, 1.0, -.2), j35ch=(-1.6, 2.5, .9, -.25), su57=(-1.5, 2.6, .7, .05), b1b=(.6, 5.6, .9, -.2), h6k=(-4, 2.6, .8, -.2), tu22m=(-3.6, 2.6, .8, -.2),
    b29s=(.4, 4.6, .8, .3), b29p=(.4, 4.6, .8, .3), d4y3=(-1.2, 1.3, .34, -.1), g4m2=(-3.0, 2.2, .8, 0), sm79=(.1, 2.7, .7, -.1),
    p3=(3.2, 7.3, .9, -.45), argus=(3.2, 7.6, .9, -.45), viking=(-1.6, 2.4, .6, -.2), s2f=(-1.2, 2.6, .5, -.3), p8=(-8.0, -4.2, .8, -.7), il38=(2.6, 7.2, .85, -.4), be12=(-5.4, -1.8, .5, -.3))
def fitted(models, only=()):
    """The same models with their bays cut open, and the doors beside them."""
    out = dict(models)
    for n, b in BAYS.items():
        if only and not {n, n+'_r', n+'_l'} & set(only): continue
        m = models[n](); r, l, h = openbay(m, *b); out[n], out[n+'_r'], out[n+'_l'] = (lambda q=q: q for q in (m, r, l)); print('bay', n, 'hinge %.2f %.2f' % h)
    return out

# ---- the heavies
NIGHTRAF = ('darkearth', 'darkearth', 'night')
def turret(m, x, z, r, mat, aft=True, guns=2, down=False):
    """A round base with a glass dome and its guns."""
    k = -1 if down else 1; c = lambda h, q: [(x+q*math.cos(a), q*math.sin(a), z+k*h) for a in (i*math.tau/12 for i in range(12))]; loft(m, [c(-.2, r*1.06), c(.1, r*1.04)], mat); loft(m, [c(.1, r), c(.45*r+.1, r*.96), c(.85*r+.1, r*.6), c(r+.1, r*.12)], 'canopy', [c(r+.1, r*.12)]); d = -1 if aft else 1; [leg(m, (x+d*r*.4, y, z+k*(r*.5+.1)), (x+d*(r+1.0), y, z+k*(r*.6+.1)), .035, 'cowlblack') for y in ((.18, -.18) if guns == 2 else (.28, .12, -.12, -.28))]
def tail(m, x, z, r, U, guns=4):
    """The turret at the very end."""
    loft(m, [oval(x-d, 0, z, r*w, r*w, r*w, 14, 2.1) for d, w in ((0, 1), (.55, .98), (1.0, .6), (1.15, .1))], 'canopy'); [leg(m, (x-.8, y, z+h), (x-1.9, y, z+h), .035, 'cowlblack') for y in (.22, -.22) for h in ((.12, -.12) if guns == 4 else (0,))]
def twinfins(m, y, q, U):
    """Two fins on the ends of the tail, from the outline (x, z) of one."""
    s = Model(); [s.poly([(a, h, b) for a, b in q], U) for h in (.07, -.07)]; [s.poly([(a[0], .07, a[1]), (b[0], .07, b[1]), (b[0], -.07, b[1]), (a[0], -.07, a[1])], U) for a, b in zip(q, q[1:]+q[:1])]; x = min(a for a, _ in q); lo, hi = min(b for _, b in q), max(b for _, b in q); s.box((x+.95, -.085, lo+.25), (x+1.0, .085, hi-.25), 'seam')
    for k in (1, -1): m.p += shift(Model_of(s), y=k*y).p
def Model_of(s): m = Model(); m.p = list(s.p); return m
def lancaster():
    """The Lancaster: four Merlins, a long flat belly that is all bomb bay, a greenhouse and two round fins."""
    m = Model(); U, S, D = NIGHTRAF; ring = fuse(m, [(7.7, .0, .78, .9, .95), (6.4, .02, .86, 1.05, 1.15), (2, .05, .88, 1.1, 1.18), (-5, .12, .86, 1.0, 1.1), (-8.5, .32, .66, .78, .74), (-11.4, .52, .42, .52, .46), (-12.2, .56, .38, .46, .42)], NIGHTRAF, sq=2.6); fleet.lines(m, ring, (6.2, 2.4, -2.2, -6.4))
    glassnose(m, [(7.7, -.32, .62, .55), (8.3, -.38, .5, .44), (8.7, -.42, .24, .22), (8.8, -.43, .05, .05)], U, (7.75,)); turret(m, 7.5, .62, .5, U, False); cockpit(m, [(6.4, .4, 1.1), (5.9, .72, 1.75), (4.6, .74, 1.85), (3.2, .6, 1.75), (2.7, .4, 1.25)], 1.0, [], (5.9, 5.2, 4.5, 3.8), U); turret(m, -4.4, 1.02, .55, U); tail(m, -12.2, .56, .5, U)
    bomberwing(m, [(.8, 2.7, -2.4, -.15, .95), (4.6, 2.55, -2.2, .02, .74), (13.4, 1.0, -1.15, 1.0, .3), (15.0, .55, -.75, 1.18, .13), (15.55, .1, -.3, 1.24, .05)], U, D, 'raf', (.62, .45), (-6.6, .8, .35), 1.35)
    for k in (1, -1): [nose_engine(m, x, k*y, z, .5, l, U, D) for x, y, z, l in ((4.7, 3.55, -.35, 5.6), (4.0, 7.2, .1, 4.9))]
    plan_tail(m, [(.1, -9.4, -11.6, .62, .4), (5.0, -9.9, -11.4, .66, .2)], U, D); twinfins(m, 5.02, [(-9.3, .3), (-9.8, 1.7), (-10.6, 2.2), (-11.4, 2.1), (-12.0, 1.3), (-12.0, -.2), (-11.4, -.85), (-10.4, -.8), (-9.6, -.4)], U); return paint(m, NIGHTRAF)
def halifax():
    """The Halifax III: slab sides, a clear dome for a nose, four Hercules radials and two square fins."""
    m = Model(); U, S, D = NIGHTRAF; ring = fuse(m, [(7.6, .0, .78, .95, .95), (6.0, .02, .84, 1.2, 1.2), (0, .05, .85, 1.25, 1.22), (-5, .12, .82, 1.15, 1.1), (-9, .4, .6, .75, .7), (-11.6, .55, .42, .5, .48)], NIGHTRAF, sq=3.2); fleet.lines(m, ring, (5.6, 1.8, -2.6, -6.8))
    glassnose(m, [(7.6, 0, .74, .9), (8.6, -.04, .66, .74), (9.3, -.08, .42, .46), (9.55, -.09, .1, .1)], U, (7.65, 8.5)); cockpit(m, [(5.9, .4, 1.25), (5.3, .66, 1.8), (3.9, .68, 1.85), (3.2, .4, 1.4)], 1.1, [], (5.3, 4.6), U); turret(m, .4, 1.25, .56, U, guns=4); tail(m, -11.6, .55, .52, U)
    bomberwing(m, [(.8, 2.9, -2.6, .05, 1.0), (4.8, 2.6, -2.4, .12, .8), (14.0, .9, -1.4, .85, .3), (15.4, .4, -1.0, .98, .13), (15.85, -.1, -.6, 1.02, .05)], U, D, 'raf', (.62, .45), (-6.2, .8, .3), 1.35)
    for k in (1, -1): [nacelle(m, x, k*y, z, 5.0, .7, U, D) for x, y, z in ((4.7, 3.6, -.1), (4.2, 7.6, .25))]
    plan_tail(m, [(.1, -9.0, -11.3, .8, .4), (4.6, -9.4, -11.2, .8, .2)], U, D); twinfins(m, 4.62, [(-8.9, .1), (-9.1, 2.3), (-11.5, 2.3), (-11.7, 1.9), (-11.7, -.7), (-9.7, -.9)], U); return paint(m, NIGHTRAF)
def b24():
    """The B-24D: a deep short hull under one long narrow wing, and two big oval fins."""
    m = Model(); U, S, D = ARMY; ring = fuse(m, [(7.4, -.1, .8, .95, .95), (6.0, 0, 1.0, 1.35, 1.35), (0, 0, 1.05, 1.4, 1.4), (-4.4, .1, 1.0, 1.25, 1.2), (-8.4, .5, .7, .8, .7), (-10.8, .75, .45, .5, .45)], ARMY, sq=2.8); fleet.lines(m, ring, (5.8, 2.8, -2.9, -6.6))
    glassnose(m, [(7.4, -.1, .78, .92), (8.1, -.16, .68, .74), (8.7, -.24, .4, .42), (8.85, -.26, .1, .1)], U, (7.45, 7.9, 8.4)); [leg(m, (8.4, y, -.2), (9.3, y, -.24), .035, 'cowlblack') for y in (.2, -.2)]; cockpit(m, [(6.2, .5, 1.2), (5.6, .85, 1.75), (4.6, .86, 1.8), (3.9, .6, 1.5)], 1.15, [], (5.6, 4.9), U); turret(m, 3.3, 1.35, .55, U, False); tail(m, -10.8, .75, .5, U, 2); [m.box((-5.6, min(k*.96, k*1.08), .2), (-4.4, max(k*.96, k*1.08), .9), 'canopy') for k in (1, -1)]
    bomberwing(m, [(.9, 2.3, -2.0, 1.0, .85), (4.0, 2.2, -1.9, 1.08, .75), (14.8, .9, -.8, 1.5, .26), (16.4, .5, -.5, 1.56, .12), (16.8, .1, -.1, 1.58, .05)], U, D, 'usa', (.6, .45), (-6.4, .9, .35), 1.3)
    for k in (1, -1): [nacelle(m, x, k*y, z, 4.4, .72, U, D) for x, y, z in ((4.1, 3.7, .95), (3.7, 7.5, 1.1))]
    plan_tail(m, [(.1, -8.6, -11.0, 1.1, .36), (3.9, -8.9, -10.9, 1.1, .2)], U, D); twinfins(m, 3.92, [(-8.6, .9), (-8.9, 2.1), (-9.7, 2.8), (-10.6, 2.8), (-11.3, 2.1), (-11.4, .9), (-11.0, -.1), (-10.1, -.5), (-9.0, -.1)], U); return paint(m, ARMY, 'armygrey')
def heavygear(h, x, y, up, r, tail, tz, door, bay=True, w=.42):
    """One great wheel between two legs under each inner engine, and a small one far behind, which stands on the ground when the tail is down."""
    m = Model(); low = -h+(x-tail)*.17
    for s in (1, -1):
        z = -h+r; [leg(m, (x-.25, s*y+d, up), (x, s*y+d, z), .1) for d in (w*.85, -w*.85)]; [leg(m, (x-1.7, s*y+d, up), (x-.05, s*y+d, z+.35), .05) for d in (w*.85, -w*.85)]; leg(m, (x-.12, s*y-w*.85, (up+z)/2+.2), (x-.12, s*y+w*.85, (up+z)/2+.2), .06); channel.wheel(m, x, s*y, z, r, w); bay and [m.box((x-1.9, min(s*y+d, s*y+d*1.06), up-.85), (x+.6, max(s*y+d, s*y+d*1.06), up+.05), door) for d in (.62, -.62)]
    leg(m, (tail+.35, 0, tz), (tail, 0, low+.3), .07); channel.wheel(m, tail, 0, low+.3, .3, .2); return m
def gearb24():
    """The Liberator's nose wheel, and the main wheels that swing out into the wing."""
    m = Model(); g = fleet.GROUND; leg(m, (5.6, 0, -.6), (5.9, 0, g+.42), .09); leg(m, (4.7, 0, -.7), (5.8, 0, g+.8), .05); channel.wheel(m, 5.9, 0, g+.42, .42, .26); [m.box((5.1, min(s*.4, s*.44), -1.75), (6.6, max(s*.4, s*.44), -1.1), 'drab') for s in (1, -1)]
    for s in (1, -1): leg(m, (-.1, s*3.5, .95), (-.35, s*3.75, g+.72), .12); leg(m, (-.3, s*5.1, 1.0), (-.35, s*3.8, g+1.3), .06); leg(m, (-1.3, s*3.6, 1.0), (-.4, s*3.75, g+1.2), .05); channel.wheel(m, -.35, s*3.98, g+.72, .72, .42)
    return m
MODELS = dict(gearb17=lambda: heavygear(2.7, 3.0, 3.4, -.6, .71, -8.4, -.3, 'silver', False), gearlanc=lambda: heavygear(2.8, 2.7, 3.55, -.75, .84, -10.2, 0, 'night'), gearhali=lambda: heavygear(2.8, 2.7, 3.6, -.55, .84, -9.8, 0, 'night'), gearb24=gearb24, gearhe=lambda: channel.legs2(2.3, 2.75, .55, -.4, -7.6, .1, 'rlm65', .32), geardo=lambda: channel.legs2(1.7, 2.6, .52, -.3, -7.9, .2, 'rlm65', .3), lancaster=lancaster, halifax=halifax, b24=b24, b52h=lambda: early.b52('gulldk', 'gulldk', 7.6), gearb25=lambda: fleet.legs(4.3, -.55, 2.75, .55, -.3, 'armygrey', 0., nr=.42))

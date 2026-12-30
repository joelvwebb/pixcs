"""Helicopters, for the outside view. Metres, nose along +x, +y is the right side, the mast stands at x = 0 and the skids or wheels touch the ground at z = -1.97. Rotors are models of their own, flat about the origin, and turned by the game."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, wheel, leg
from red import body
from fleet import lines
add_ramps(armyod=ramp('1c2119', '3a4232', '55604a', '78826a'), armyodlow=ramp('191d16', '333a2c', '4a5341', '69725d'))
LOW = -1.97
rod = leg      # round bars with real sides: the renderer's own thin rods are not exported
def blades(n, long, wide, root=.35, mat='propel', tip=None, bar=0.):
    """A main rotor: n blades that hang a little at the tip, and for old Bells the bar with two weights across them."""
    m = Model()
    for i in range(n):
        a = i*math.tau/n; c, s = math.cos(a), math.sin(a); q = lambda r, w: (r*c-w*s, r*s+w*c, .02-.010*r*r*7.3/long); m.poly([q(root, -wide*.4), q(long, -wide/2), q(long, wide/2), q(root, wide*.4)], mat)
        if tip: m.poly([(x, y, z+.012) for x, y, z in (q(long-.3, -wide/2), q(long, -wide/2), q(long, wide/2), q(long-.3, wide/2))], tip)
        m.box((-.14, -.14, -.12), (.14, .14, .12), 'gulldk') if not i else None; rod(m, (0, 0, .03), q(root+.3, 0), .07, 'gulldk')
    if bar: [(rod(m, (0, 0, .2), (0, s*bar, .2), .03, 'gulldk'), rod(m, (0, s*(bar-.12), .2), (0, s*(bar+.12), .2), .075, 'store')) for s in (1, -1)]
    return m
def tail(n, long, wide):
    """A tail rotor that turns in the plane of the fin."""
    m = Model()
    for i in range(n): a = i*math.tau/n; c, s = math.cos(a), math.sin(a); q = lambda r, w: (r*c-w*s, 0, r*s+w*c); m.poly([q(.08, -wide*.4), q(long, -wide/2), q(long, wide/2), q(.08, wide*.4)], 'propel'); m.poly([(x, .012, z) for x, y, z in (q(long-.18, -wide/2), q(long, -wide/2), q(long, wide/2), q(long-.18, wide/2))], 'linewhite')
    m.box((-.09, -.12, -.09), (.09, .12, .09), 'gulldk'); return m
def skids(m, x0, x1, y, legs, belly):
    for s in (1, -1):
        rod(m, (x0, s*y, LOW+.06), (x1, s*y, LOW+.06), .055, 'gulldk'); rod(m, (x1, s*y, LOW+.06), (x1+.35, s*y, LOW+.26), .05, 'gulldk')
        for x in legs: rod(m, (x, s*y, LOW+.08), (x, s*.62, belly), .05, 'gulldk')
def huey():
    """UH-1H: the wide cabin with its big doors slid back, the hump of the engine behind the mast and the long thin boom."""
    m = Model(); U, D = 'armyod', 'armyodlow'
    # the nose is round and blunt, the big windscreen leans back from it to the roof, and the cabin is open from side to side
    N = [(3.98, -1.0, .16, .13, .13), (3.90, -1.0, .42, .28, .27), (3.66, -.97, .72, .42, .42), (3.25, -.90, .98, .50, .56), (2.86, -.84, 1.12, .54, .66)]; R_ = lambda b, g=0: oval(b[0], 0, b[1], b[2]+g, b[3]+g, b[4]+g, 24, 3.2)
    m.poly(R_(N[0]), U); loft(m, [R_(b) for b in N], lambda i, n: U if i < n/2-.5 else D)
    F, B_ = (2.86, -.84, 1.12, .54, .66), (1.98, -.62, 1.28, 1.02, .90); glass = lambda i, n: 'canopy' if 1 <= i <= n//2-3 else U if i < n/2-.5 else D; loft(m, [R_(F), R_(B_)], glass)
    loft(m, [R_(B_), R_((.98, -.60, 1.30, 1.04, .92))], lambda i, n: U if i < n/2-.5 else D); loft(m, [R_((-1.25, -.60, 1.30, 1.04, .92)), R_((-2.1, -.50, 1.12, .92, .78)), R_((-2.9, -.28, .62, .62, .52)), R_((-3.6, -.12, .40, .44, .40)), R_((-8.4, .32, .17, .20, .19))], lambda i, n: U if i < n/2-.5 else D, [R_((-8.4, .32, .17, .20, .19))])
    ring = lambda x, g=0: oval(x, 0, float(np.interp(x, [-8.4, -3.6, -2.9, -2.1, -1.25, .98], [.32, -.12, -.28, -.50, -.60, -.60])), *[float(np.interp(x, [-8.4, -3.6, -2.9, -2.1, -1.25, .98], v))+g for v in ([.17, .40, .62, 1.12, 1.30, 1.30], [.20, .44, .62, .92, 1.04, 1.04], [.19, .40, .52, .78, .92, .92])], 16, 3.2)
    # the cabin: floor, roof, the quilted wall in front of the gearbox, a bench across it and the backs of the two front seats
    m.box((-1.25, -1.29, -1.52), (.98, 1.29, -1.36), D); m.box((-1.25, -1.27, .14), (.98, 1.27, .30), U); m.box((-1.25, -1.0, .30), (.98, 1.0, .43), U); m.box((-1.25, -.55, -1.36), (-.55, .55, .14), 'khaki', 'panel'); m.box((-1.25, -1.24, -1.36), (-1.2, 1.24, .14), 'khaki', 'panel')
    m.box((-1.2, -1.2, -1.0), (-.72, 1.2, -.92), 'jred'); [m.box((.72, y-.26, -1.36), (.9, y+.26, -.28), 'gulldk') for y in (.62, -.62)]; m.box((.9, -1.2, -1.36), (.98, 1.2, -1.0), 'gulldk')
    rod(m, (2.89, 0, -.28), (1.99, 0, .42), .035, U)
    for s in (1, -1):
        # the pilots behind the glass, the posts beside it, the windows in the roof, the chin and the doors
        for z, r, q in ((-.05, .17, 'snowy'), (-.42, .27, 'khaki')): k = (z+.30)/.70; m.poly([(2.90-.88*k+.03+(.03 if q == 'snowy' else 0)-a[1]*.62, s*.56+a[0], z+a[1]*.8) for a in ((r*math.cos(t), r*math.sin(t)) for t in (i*math.tau/10 for i in range(10)))], q)
        m.poly([(1.85, s*.15, .435), (1.85, s*.95, .36), (1.25, s*.95, .39), (1.25, s*.15, .46)], 'canopy')
        m.poly([(3.93, s*.10, -1.20), (3.72, s*.60, -1.28), (3.30, s*.74, -1.47), (3.40, s*.10, -1.47)], 'canopy'); m.poly([(2.62, s*1.185, -.62), (1.18, s*1.325, -.62), (1.18, s*1.26, .16), (2.02, s*1.23, .16)], 'canopy'); rod(m, (1.72, s*1.31, -.62), (1.72, s*1.25, .18), .03, U)
        m.poly([(-1.25, s*1.345, -1.36), (-2.45, s*1.14, -1.18), (-2.45, s*1.04, .14), (-1.25, s*1.31, .20)], U); m.poly([(-1.45, s*1.33, -.62), (-2.2, s*1.20, -.56), (-2.2, s*1.14, .02), (-1.45, s*1.32, .04)], 'canopy')
        # the engine cowling with its intake, and the tailplane
        m.box((-1.0, min(s*.42, s*.555), .52), (-.55, max(s*.42, s*.555), .84), 'hole')
        Surf((-5.75, s*.25, .12), (-6.45, s*.25, .12), (-5.85, s*1.42, .12), (-6.45, s*1.42, .12), (0, 0, 1), (.12, .08)).skin(m, U, D)
    body(m, [(1.15, .40, .22, .10, .15), (.6, .55, .46, .36, .3), (-.2, .62, .52, .52, .4), (-1.7, .62, .52, .46, .4), (-2.7, .55, .36, .36, .3)], 12, 2.8, U, U); loft(m, [oval(-2.65, 0, .62, .30, .30, .30, 12, 2), oval(-3.35, 0, .72, .27, .27, .27, 12, 2)], 'soot', [oval(-3.35, 0, .72, .27, .27, .27, 12, 2)]); loft(m, [oval(-3.36, 0, .72, .2, .2, .2, 12, 2)]*2, 'hole', [oval(-3.36, 0, .72, .2, .2, .2, 12, 2)])
    rod(m, (0, 0, 1.0), (0, 0, 1.95), .09, 'gulldk'); rod(m, (-3.5, 0, .36), (-8.2, 0, .56), .06, D)
    Surf((-7.75, 0, .30), (-8.95, 0, .28), (-9.05, 0, 2.02), (-9.62, 0, 2.02), (0, 1, 0), (.18, .1)).skin(m, U, U); rod(m, (-8.4, 0, .18), (-9.35, 0, -.42), .035, 'gulldk'); rod(m, (-9.05, 0, 1.72), (-9.05, -.30, 1.72), .07, 'gulldk')
    skids(m, -1.55, 1.55, 1.30, (.95, -1.05), -1.42); rod(m, (3.45, .35, -1.30), (4.15, .35, -1.33), .025, 'store'); m.box((-.05, -.05, -1.62), (.12, .12, -1.5), 'scarlet'); lines(m, ring, (1.12, -1.35, -5.2)); return m

G = 'gulldk'
def pane(m, *q): m.poly(list(q), 'canopy')
def pod(m, x, y, z, r, long, n=19):
    """A rocket pod with its open tubes in front."""
    loft(m, [oval(x-long/2, y, z, r*.7, r*.7, r*.7, 10, 2), oval(x-long/2+.2, y, z, r, r, r, 10, 2), oval(x+long/2, y, z, r, r, r, 10, 2)], 'store'); m.poly(oval(x+long/2+.01, y, z, r*.8, r*.8, r*.8, 10, 2), 'hole')
def hubs(m, x, z0, z1, r=.12): rod(m, (x, 0, z0), (x, 0, z1), r, G)
def engine(m, x0, x1, y, z, r, mat, out=True):
    """One engine of a pair: the round body, the dark intake in front and the pipe behind."""
    for s in (1, -1): loft(m, [oval(x, s*y, z, w, w, w, 12, 2.2) for x, w in ((x0, r*.86), (x0-.25, r), (x1+.4, r), (x1, r*.72))], mat); m.poly(oval(x0+.012, s*y, z, r*.66, r*.66, r*.66, 12, 2), 'hole'); m.poly(oval(x1-.012, s*y, z, r*.55, r*.55, r*.55, 12, 2), 'hole')
def fin(m, a, b, c, d, U, th=(.18, .1)): Surf(a, b, c, d, (0, 1, 0), th).skin(m, U, U)
def planes(m, a, b, c, d, U, D, th=(.12, .08)):
    for s in (1, -1): f = lambda p: (p[0], s*p[1], p[2]); Surf(f(a), f(b), f(c), f(d), (0, 0, 1), th).skin(m, U, D)
def gunship(): m = huey(); arms(m); return m
def arms(m):
    """The outriggers of a Huey gunship: a pod each side below the doors, a machine gun on each mount, and the round grenade launcher in the nose."""
    for s in (1, -1): rod(m, (.45, s*1.2, -1.25), (.45, s*1.78, -1.2), .06, G); pod(m, .55, s*1.86, -1.22, .2, 1.5); rod(m, (.9, s*1.5, -.95), (1.9, s*1.5, -.95), .04, 'store')
    loft(m, [oval(3.55, 0, -1.02, .28, .28, .28, 12, 2), oval(3.95, 0, -1.02, .22, .22, .22, 12, 2)], 'store'); rod(m, (3.9, 0, -1.02), (4.2, 0, -1.02), .05, G)
def twin():
    """UH-1N: the Huey with two engines under a wider hump, and a longer nose."""
    m = huey(); U = 'armyod'; loft(m, [oval(x, 0, .72, w, .42, .4, 14, 2.8) for x, w in ((.5, .5), (0, .72), (-1.6, .72), (-2.3, .5))], U); [m.poly(oval(-2.312, s*.24, .74, .17, .17, .17, 10, 2), 'hole') for s in (1, -1)]; loft(m, [oval(x, 0, -1.02, w, w*.8, w*.8, 12, 2.4) for x, w in ((4.1, .08), (3.95, .22), (3.5, .34))], U); return m
def cobra(late=False):
    """AH-1: a body only a metre wide, two seats one behind the other under a long canopy, stub wings and a gun under the chin. The late one has two engines and the fatter nose of its sight."""
    m = Model(); U, D = ('cobragrey', 'cobragrey') if late else ('armyod', 'armyodlow')
    ring = body(m, [(4.6, -.72, .12, .12, .14), (4.2, -.70, .36, .30, .36), (3.4, -.62, .48, .36, .52), (.9, -.45, .50, .55, .68), (-1.6, -.30, .50, .55, .62), (-2.7, -.10, .40, .42, .44), (-5.6, .10, .24, .26, .28), (-8.2, .26, .15, .18, .18)], 14, 3, U, D)
    top = [(3.75, .02, .03), (3.1, .36, .52), (2.3, .40, .74), (1.5, .42, .92), (.8, .42, 1.0), (.3, .40, .80)]; base = -.32
    for a, b in zip(top, top[1:]):
        for s in (1, -1): q = [(a[0], s*a[1]*1.08, base), (b[0], s*b[1]*1.08, base), (b[0], s*b[1]*.72, b[2]-.28), (a[0], s*a[1]*.72, a[2]-.28)]; m.poly(q, 'canopy')
        m.poly([(a[0], -a[1]*.72, a[2]-.28), (b[0], -b[1]*.72, b[2]-.28), (b[0], b[1]*.72, b[2]-.28), (a[0], a[1]*.72, a[2]-.28)], 'canopy')
    for x, w, z in top[1:5]:
        for s in (1, -1): rod(m, (x, s*w*1.1, base), (x, s*w*.74, z-.26), .03, U)
        rod(m, (x, -w*.74, z-.26), (x, w*.74, z-.26), .03, U)
    loft(m, [oval(x, 0, .55, w, .42, .5, 12, 2.6) for x, w in ((.45, .36), (-.4, .46), (-1.9, .42), (-2.6, .3))], U)
    if late: engine(m, -.5, -2.9, .52, .62, .34, U)
    else: loft(m, [oval(-2.4, 0, .60, .30, .30, .30, 12, 2), oval(-3.1, 0, .70, .28, .28, .28, 12, 2)], 'burnt' if False else G); m.poly(oval(-3.112, 0, .70, .22, .22, .22, 12, 2), 'hole'); [m.box((-.75, min(s*.30, s*.475), .42), (-.35, max(s*.30, s*.475), .78), 'hole') for s in (1, -1)]
    hubs(m, 0, .9, 1.95); planes(m, (.35, .40, -.42), (-.65, .40, -.42), (.12, 1.62 if not late else 1.72, -.50), (-.58, 1.62 if not late else 1.72, -.50), U, D, (.18, .12))
    fin(m, (-7.7, 0, .30), (-8.8, 0, .26), (-9.0, 0, 1.95), (-9.6, 0, 1.95), U); planes(m, (-5.3, .22, .12), (-6.0, .22, .12), (-5.4, 1.05, .12), (-6.0, 1.05, .12), U, D); rod(m, (-9.05, 0, 1.72), (-9.05, .30, 1.72), .07, G); rod(m, (-8.4, 0, .10), (-9.1, 0, -.35), .03, G)
    loft(m, [oval(x, 0, -1.22, r, r*.9, r*.9, 12, 2) for x, r in ((3.85, .12), (3.7, .27), (3.35, .29), (3.1, .16))], D); [rod(m, (3.7, s*.08, -1.28), (4.75 if late else 4.35, s*.08, -1.30), .035, 'store') for s in ((0,) if late else (1, -1))]
    if late: loft(m, [oval(x, 0, -.60, r, r, r, 12, 2.2) for x, r in ((4.95, .16), (4.85, .27), (4.35, .33))], D); m.poly(oval(4.962, 0, -.60, .12, .12, .12, 10, 2), 'canopy')
    skids(m, -1.35, 1.6, 1.08, (.95, -.85), -1.05); lines(m, ring, (2.9, .6, -1.5, -4.2)); return m
def chinook(late=False):
    """CH-47: a long box with a rotor on a pylon at each end, an engine each side of the rear one, fuel in the bulges along the floor and a ramp behind. The late one has the fat tanks and the longer nose."""
    m = Model(); U, D = 'armyod', 'armyodlow'; w = 1.38
    ring = body(m, [(8.05, -.72, .30, .30, .36), (7.75, -.62, .85, .62, .72), (7.0, -.36, 1.22, 1.10, 1.06), (6.1, -.22, w, 1.40, 1.24), (-5.6, -.22, w, 1.40, 1.24), (-7.4, .22, 1.24, .98, .72), (-7.9, .40, 1.10, .80, .50)], 20, 5, U, D)
    for s in (1, -1):
        loft(m, [oval(x, s*1.52, -1.10, a, b, b, 10, 3.4) for x, a, b in ((4.5, .10, .2), (4.0, .40 if late else .30, .42), (-4.2, .40 if late else .30, .42), (-5.0, .16, .3))], D)
        pane(m, (7.42, s*.10, .56), (6.62, s*.10, 1.02), (6.62, s*.98, .86), (7.32, s*.92, .40)); pane(m, (7.28, s*1.10, .22), (6.55, s*1.33, .30), (6.55, s*1.24, .86), (6.95, s*1.12, .62)); pane(m, (7.74, s*.14, -.92), (7.72, s*.62, -.92), (7.32, s*.86, -1.22), (7.4, s*.14, -1.32))
        [m.poly(oval(0, 0, 0, .2, .2, .2, 10, 2) and [(x+.2*math.cos(t), s*(w+.012), .28+.2*math.sin(t)) for t in (i*math.tau/10 for i in range(10))], 'canopy') for x in (3.6, 1.6, -.6, -2.8, -4.6)]
        loft(m, [oval(x, s*1.62, 1.22, r, r, r, 12, 2.2) for x, r in ((-4.4, .30), (-4.7, .42), (-6.3, .42), (-6.9, .30))], U); m.poly(oval(-4.388, s*1.62, 1.22, .24, .24, .24, 12, 2), 'hole'); m.poly(oval(-6.912, s*1.62, 1.22, .24, .24, .24, 12, 2), 'hole'); rod(m, (-5.5, s*1.0, 1.1), (-5.5, s*1.4, 1.2), .12, U)
        for x in (4.0, -4.9): rod(m, (x, s*1.45, -1.3), (x, s*1.66, -1.62), .07, G); [wheel(m, x, s*(1.62+k*.30), -1.67, .30, .2) for k in ((0, 1) if x > 0 else (0,))]
    m.box((3.4, 1.36, -1.05), (4.6, 1.40, .75), 'hole'); m.poly([(-7.92, -.95, -.05), (-7.92, .95, -.05), (-7.60, .95, 1.0), (-7.60, -.95, 1.0)], D)
    loft(m, [oval(x, 0, 1.35, a, b, .4, 12, 2.8) for x, a, b in ((7.0, .3, .10), (6.3, .72, .62), (5.2, .66, .66), (3.6, .40, .20))], U); loft(m, [oval(x, 0, 1.2, a, b, .5, 12, 2.8) for x, a, b in ((-3.0, .2, .12), (-4.6, .50, .9), (-5.6, .58, 2.0), (-7.0, .52, 2.05), (-7.9, .18, 1.5))], U)
    m.box((-4.6, -.32, 1.12), (4.6, .32, 1.36), U); hubs(m, 5.95, 1.8, 2.42, .16); hubs(m, -6.2, 3.0, 3.78, .16); lines(m, ring, (5.2, 2.4, -.4, -3.2, -5.6)); return m
def s61(kind='jolly'):
    """The big Sikorskys: a boat for a hull, two engines side by side above the cabin and the wheels in floats. The Navy one has a flat back end and its sonar under the floor, the rescue one a ramp, tanks and armour."""
    m = Model(); sea = kind == 'king'; U, D = ('seagrey', 'seagrey') if sea else ('seatan', 'armyodlow'); W = 1.12
    tailx = [(-4.4, .22, .62, .72, .62), (-7.6, .62, .30, .34, .34), (-9.6, .82, .22, .25, .25)] if sea else [(-3.0, .10, 1.10, 1.08, .92), (-5.2, .50, .74, .72, .52), (-9.6, .88, .24, .28, .28)]
    ring = body(m, [(6.35, -.42, .30, .30, .34), (6.05, -.34, .74, .60, .66), (5.3, -.16, 1.02, .98, 1.06), (4.2, -.05, W, 1.18, 1.32), (-2.2, -.05, W, 1.18, 1.30)]+tailx, 18, 3.4, U, D)
    for s in (1, -1):
        pane(m, (5.92, s*.08, .10), (5.25, s*.08, .84), (5.25, s*.78, .74), (5.80, s*.66, .06)); pane(m, (5.62, s*.88, .04), (4.6, s*1.10, .12), (4.6, s*1.02, .78), (5.15, s*.94, .70)); [m.poly([(x+.17*math.cos(t), s*(W+.012), .34+.17*math.sin(t)) for t in (i*math.tau/10 for i in range(10))], 'canopy') for x in (2.2, .4, -1.4)]
        loft(m, [oval(x, s*1.62, -.98, a, b, b, 10, 2.8) for x, a, b in ((2.1, .08, .1), (1.6, .36, .36), (-.4, .36, .36), (-1.2, .1, .14))], D); rod(m, (.6, s*1.0, -.3), (.6, s*1.55, -.8), .08, U); [wheel(m, .55, s*(1.62+k*.13), -1.62, .34, .11) for k in (-1, 1)]
        loft(m, [oval(x, s*.42, 1.42, r, r, r, 12, 2) for x, r in ((3.55, .26), (3.3, .34), (1.3, .34))], U); m.poly(oval(3.562, s*.42, 1.42, .2, .2, .2, 12, 2), 'hole')
        if not sea: loft(m, [oval(x, s*2.35, -.35, r, r, r, 12, 2) for x, r in ((2.4, .05), (1.9, .3), (-.6, .3), (-1.3, .05))], U); rod(m, (.6, s*1.1, .1), (.6, s*2.3, -.15), .07, U)
    loft(m, [oval(x, 0, 1.30, a, b, .3, 12, 3) for x, a, b in ((1.9, .72, .42), (.8, .80, .72), (-1.4, .62, .62), (-2.6, .25, .2))], U); hubs(m, 0, 1.9, 2.55, .15)
    m.box((3.0, W-.03, -.95) if not sea else (.2, W-.03, -.95), (4.0, W+.035, .72) if not sea else (1.9, W+.035, .72), 'hole'); rod(m, (2.9, W+.1, 1.05), (2.9, W+.75, 1.15), .07, G); m.box((2.72, W+.55, .95), (3.08, W+.8, 1.2), 'scarlet' if sea else G)
    fin(m, (-8.6, 0, .90), (-9.9, 0, .78), (-10.3, 0, 3.05), (-11.1, 0, 3.05), U, (.26, .16)); Surf((-10.1, .0, 2.85), (-11.0, .0, 2.85), (-10.2, 2.0 if not sea else -2.0, 2.9), (-10.9, 2.0 if not sea else -2.0, 2.9), (0, 0, 1), (.1, .06)).skin(m, U, D); rod(m, (-10.55, 0, 2.75), (-10.55, -.34, 2.75), .09, G)
    wheel(m, -7.4 if sea else 5.0, 0, -1.72 if not sea else -1.70, .25, .16); rod(m, (-7.4 if sea else 5.0, 0, -1.6), (-7.3 if sea else 5.0, 0, .2 if sea else -1.1), .06, G)
    if not sea: rod(m, (5.6, .62, -.95), (9.6, .62, -.95), .055, 'store')
    lines(m, ring, (4.0, -.6, -4.9)); return m
def hawk(kind='army'):
    """The Black Hawk: low and wide, with a drooping nose, two engines beside the rotor, a leaning tail rotor and a wide tailplane that tilts. The Navy one keeps its tail wheel further forward, carries a radar under the nose and a rack of buoys; the rescue one has a probe and more tanks."""
    m = Model(); sea = kind == 'sea'; U, D = {'sea': ('hazegrey', 'hazegrey'), 'army': ('hawkgreen', 'hawkgreen'), 'pave': ('hawkgrey', 'hawkgrey')}[kind]; W = 1.12
    ring = body(m, [(4.35, -.86, .22, .16, .24), (4.05, -.78, .62, .36, .50), (3.3, -.56, .98, .72, .82), (2.5, -.46, W, .98, .92), (-1.9, -.46, W, .98, .92), (-3.3, -.22, .74, .74, .68), (-5.6, .10, .34, .40, .42), (-8.4, .36, .22, .28, .28)], 18, 3.6, U, D)
    for s in (1, -1):
        pane(m, (3.72, s*.07, -.30), (2.75, s*.07, .46), (2.75, s*.80, .36), (3.52, s*.72, -.34)); pane(m, (3.30, s*.98, -.36), (2.10, s*1.13, -.32), (2.10, s*1.04, .30), (2.72, s*.98, .26)); pane(m, (3.95, s*.20, -1.10), (3.75, s*.60, -1.10), (3.3, s*.74, -1.30), (3.4, s*.2, -1.34))
        m.box((-1.1, min(s*(W-.03), s*(W+.02)), -1.18), (.62, max(s*(W-.03), s*(W+.02)), .24), 'hole'); m.poly([(-1.12, s*(W+.04), -1.2), (-2.2, s*(W+.03), -1.12), (-2.2, s*(W-.06), .22), (-1.12, s*(W-.04), .26)], U); [pane(m, (x, s*(W+.05), -.45), (x-.42, s*(W+.05), -.45), (x-.42, s*(W+.0), .08), (x, s*(W+.0), .08)) for x in (-1.2, -1.72)]; pane(m, (1.62, s*(W+.012), -.42), (.86, s*(W+.012), -.42), (.86, s*(W-.04), .14), (1.62, s*(W-.04), .14))
        rod(m, (1.5, s*.95, -1.1), (1.35, s*1.38, -1.45), .08, G); wheel(m, 1.35, s*1.46, -1.62, .35, .24)
        if kind != 'sea': planes(m, (.35, 1.0, .20), (-.35, 1.0, .20), (.25, 2.75, .10), (-.30, 2.75, .10), U, D) if s > 0 and kind == 'pave' else None
        if kind == 'pave': loft(m, [oval(x, s*2.1, -.42, r, r, r, 12, 2) for x, r in ((1.9, .05), (1.3, .33), (-1.5, .33), (-2.2, .05))], U)
    loft(m, [oval(x, 0, .62, a, b, .3, 14, 3) for x, a, b in ((2.3, .5, .12), (1.3, .95, .50), (-.9, .95, .56), (-2.4, .45, .2))], U); engine(m, .62, -2.35, .92, .72, .33, U); hubs(m, 0, 1.0, 1.62, .15)
    fin(m, (-7.6, 0, .45), (-9.1, 0, .20), (-9.35, 0, 2.55), (-10.05, 0, 2.55), U, (.26, .16)); planes(m, (-8.35, .1, .45), (-9.35, .1, .45), (-8.5, 2.18, .45), (-9.25, 2.18, .45), U, D); rod(m, (-9.75, 0, 2.35), (-9.75, .42, 2.45), .09, G)
    x = -4.9 if sea else -8.2; rod(m, (x, 0, .0), (x-.12, 0, -1.5), .06, G); wheel(m, x-.12, 0, -1.73, .22, .16)
    if sea: loft(m, [oval(2.6, 0, -1.42, .78, .1, .1, 16, 2), oval(2.6, 0, -1.42, .78, .1, .1, 16, 2)], 'radome'); m.poly([(2.6+.8*math.cos(t), .8*math.sin(t), -1.52) for t in (i*math.tau/16 for i in range(16))], D); loft(m, [oval(x, 0, z, r, r, r, 12, 2) for x, z, r in ((4.62, -.80, .12), (4.5, -.80, .2), (4.2, -.80, .22))], 'store'); m.box((-.95, -W-.12, -1.1), (.45, -W+.02, -.1), D); [m.poly([(-.85+i*.27+.09*math.cos(t), -W-.13, -.95+j*.21+.08*math.sin(t)) for t in (k*math.tau/8 for k in range(8))], 'hole') for i in range(5) for j in range(4)]
    if kind == 'pave': rod(m, (3.6, .62, -1.12), (7.3, .62, -1.12), .05, 'store'); loft(m, [oval(x, 0, -.8, r, r, r, 12, 2) for x, r in ((4.75, .08), (4.6, .24), (4.2, .3))], U)
    if kind != 'army': rod(m, (.5, W, .62), (.5, W+.6, .72), .07, G); m.box((.32, W+.42, .52), (.68, W+.66, .8), G)
    lines(m, ring, (2.0, -2.0, -5.0)); return m
def apache(radar=False):
    """AH-64: two flat-glass seats in steps, the engines on stubs behind them, a gun on a chain under the belly and the turning eyes on the nose. The Longbow has the mushroom of its radar above the rotor."""
    m = Model(); U = D = 'hawkgreen'
    ring = body(m, [(4.6, -.62, .22, .20, .26), (4.3, -.58, .40, .32, .40), (3.0, -.52, .50, .46, .56), (.8, -.40, .54, .62, .70), (-1.7, -.30, .52, .60, .60), (-3.0, -.10, .40, .46, .46), (-6.4, .16, .26, .30, .30), (-8.6, .34, .18, .22, .22)], 14, 3.6, U, D)
    for (x0, z0, x1, z1), w in (((3.75, -.18, 2.95, .36), .40), ((2.95, .36, 2.25, .42), .42), ((2.25, .42, 1.55, .98), .44), ((1.55, .98, .55, 1.02), .44)):
        m.poly([(x0, -w, z0), (x0, w, z0), (x1, w, z1), (x1, -w, z1)], 'canopy')
        for s in (1, -1): m.poly([(x0, s*w*1.03, -.12), (x1, s*w*1.05, -.12), (x1, s*w, z1), (x0, s*w, z0)], 'canopy'); rod(m, (x1, s*w*1.06, -.12), (x1, s*w*1.02, z1), .035, U); rod(m, (x0, s*w*1.02, z0), (x1, s*w*1.02, z1), .035, U)
        rod(m, (x1, -w, z1), (x1, w, z1), .035, U)
    loft(m, [oval(x, 0, .55, a, b, .5, 12, 3) for x, a, b in ((.6, .44, .46), (-.8, .50, .56), (-2.2, .34, .30), (-3.0, .2, .1))], U); engine(m, .25, -2.5, .86, .48, .33, U); [m.box((-2.75, min(s*.58, s*1.14), .28), (-2.35, max(s*.58, s*1.14), .74), 'hole') for s in (1, -1)]
    hubs(m, 0, 1.0, 1.88, .15); planes(m, (.40, .45, -.42), (-.55, .45, -.42), (.25, 2.55, -.50), (-.45, 2.55, -.50), U, D, (.2, .12))
    for s in (1, -1): loft(m, [oval(x, s*.62, -.72, a, b, b, 10, 3) for x, a, b in ((3.0, .05, .1), (2.6, .24, .30), (-.6, .24, .30), (-1.4, .05, .1))], U); rod(m, (1.7, s*.6, -.8), (1.35, s*1.0, -1.45), .08, G); wheel(m, 1.3, s*1.08, -1.60, .37, .22)
    for z, r in ((-.42, .21), (-.88, .26)): loft(m, [oval(4.45, 0, z, r, r, r, 12, 2.4), oval(4.85, 0, z, r*.95, r*.95, r*.95, 12, 2.4)], U, [oval(4.85, 0, z, r*.95, r*.95, r*.95, 12, 2.4)]); m.poly(oval(4.862, 0, z, r*.55, r*.55, r*.55, 10, 2), 'canopy')
    m.box((2.2, -.2, -1.35), (3.0, .2, -1.08), G); rod(m, (2.6, 0, -1.40), (4.2, 0, -1.42), .05, 'store'); fin(m, (-7.9, 0, .45), (-9.2, 0, .30), (-9.0, 0, 2.35), (-9.75, 0, 2.35), U, (.24, .14)); planes(m, (-8.6, .08, .38), (-9.5, .08, .38), (-8.7, 1.7, .38), (-9.4, 1.7, .38), U, D); rod(m, (-9.0, 0, 1.55), (-9.0, -.36, 1.55), .08, G); rod(m, (-8.4, 0, .2), (-8.75, 0, -1.5), .06, G); wheel(m, -8.8, 0, -1.74, .2, .14)
    if radar: loft(m, [oval(0, 0, 2.02, .05, .1, .1, 4, 2), oval(0, 0, 2.02, .05, .1, .1, 4, 2)], G); rod(m, (0, 0, 1.88), (0, 0, 2.2), .1, G); A = lambda r, z: [(r*math.cos(t), r*math.sin(t), z) for t in (i*math.tau/16 for i in range(16))]; loft(m, [A(.3, 2.08), A(.52, 2.2), A(.52, 2.42), A(.3, 2.56)], U, [A(.3, 2.56)])
    lines(m, ring, (2.6, -.6, -4.2)); return m
def ports(m, xs, w, z, r=.2, slope=0):
    for s in (1, -1): [m.poly([(x+r*math.cos(t), s*(w-abs(math.sin(t))*slope), z+r*math.sin(t)) for t in (i*math.tau/10 for i in range(10))], 'canopy') for x in xs]
def trike(m, main, nosew=None, tailw=None, r=.34):
    """Wheels on struts: (x, y, z of the leg's root) for the pair, and one ahead or behind."""
    x, y, z = main
    for s in (1, -1): rod(m, (x, s*y*.55, z), (x, s*(y-.12), LOW+r), .07, G); wheel(m, x, s*y, LOW+r, r, .2)
    for q, k in ((nosew, .24), (tailw, .2)):
        if q: rod(m, (q[0], 0, q[1]), (q[0], 0, LOW+k), .06, G); wheel(m, q[0], 0, LOW+k, k, .18)
def sioux():
    """H-13: a bubble of glass on a bare frame, two tanks like saddles and a ladder of tubes for a tail."""
    m = Model(); U = 'armyod'; loft(m, [oval(x, 0, -.45, r, r*1.02, r*.95, 16, 2) for x, r in ((2.0, .10), (1.86, .42), (1.5, .68), (1.0, .80), (.5, .76), (.2, .62))], lambda i, n: 'canopy' if i < n*.5 or i > n*.93 or i < n*.57 else U, [oval(.2, 0, -.45, .62, .62, .6, 16, 2)]); m.box((.15, -.62, -1.2), (1.5, .62, -1.02), U); m.box((.45, -.6, -1.0), (.75, .6, -.5), 'khaki')
    m.box((-.75, -.35, -1.05), (.1, .35, -.05), G); rod(m, (0, 0, -.2), (0, 0, 1.0), .08, G); [loft(m, [oval(x, s*.55, .30, r, r, r, 12, 2) for x, r in ((.35, .08), (.2, .25), (-.65, .25), (-.8, .08))], U) for s in (1, -1)]
    a, b = [(-.6, .34, -.85), (-.6, -.34, -.85), (-.6, 0, .02)], [(-6.6, .07, .02), (-6.6, -.07, .02), (-6.6, 0, .22)]; L_ = lambda p, q, t: tuple(p[i]+(q[i]-p[i])*t for i in range(3)); [rod(m, p, q, .032, G) for p, q in zip(a, b)]
    for k in range(8): t, u = k/8, (k+1)/8; [rod(m, L_(a[i], b[i], t), L_(a[(i+1) % 3], b[(i+1) % 3], u), .02, G) for i in range(3)]
    fin(m, (-6.1, 0, -.35), (-6.6, 0, -.35), (-6.15, 0, .1), (-6.6, 0, .1), U, (.05, .05)); rod(m, (-6.6, 0, .12), (-6.75, 0, -.7), .025, G); [(rod(m, (-1.2, s*1.0, LOW+.05), (1.6, s*1.0, LOW+.05), .045, G), rod(m, (1.6, s*1.0, LOW+.05), (1.9, s*1.0, LOW+.3), .04, G), [rod(m, (x, s*1.0, LOW+.05), (x, s*.4, -1.1), .04, G) for x in (-.6, 1.1)], loft(m, [oval(x, s*1.05, -1.0, .26, .2, .16, 10, 2.4) for x in (-.9, 1.1)], U, [oval(x, s*1.05, -1.0, .26, .2, .16, 10, 2.4) for x in (-.9, 1.1)])) for s in (1, -1)]; return m
def piston(kind):
    """The helicopters with a big radial engine slanting in the nose and the pilots high above it: the H-19, the Mi-4 and, with turbines in the same place, the Wessex."""
    m = Model(); U, D = {'h19': ('armyod', 'armyod'), 'mi4': ('sovgreen', 'sovblue'), 'wessex': ('rngreen', 'rngreen')}[kind]; k = {'h19': 1., 'mi4': 1.22, 'wessex': 1.1}[kind]; q = lambda *v: [(a*k, b*(k if n else 1), c, d, e) for n, (a, b, c, d, e) in enumerate([v])]
    B = {'h19': [(3.98, -.86, .20, .20, .24), (3.92, -.85, .40, .36, .42), (3.74, -.80, .60, .54, .62), (3.4, -.66, .76, .70, .82), (2.4, -.40, .84, 1.05, 1.18), (-1.6, -.34, .84, 1.0, 1.12), (-2.7, .14, .56, .55, .50), (-8.0, .72, .18, .20, .20)],
         'mi4': [(4.6, -.60, .50, .55, .70), (4.2, -.48, .88, .78, .96), (3.0, -.22, .98, 1.20, 1.36), (-2.4, -.22, .98, 1.14, 1.32), (-3.7, .20, .92, .72, .86), (-4.3, .42, .52, .46, .50), (-9.6, .92, .20, .24, .24)],
         'wessex': [(5.35, -.78, .28, .30, .36), (4.9, -.66, .62, .52, .66), (3.6, -.42, .86, .86, 1.08), (2.6, -.28, .92, 1.10, 1.24), (-2.2, -.28, .92, 1.04, 1.20), (-3.6, .10, .60, .62, .56), (-8.2, .62, .22, .26, .26)]}[kind]
    ring = body(m, B, 16, 3.4, U, D); w = max(b[2] for b in B); x = {'h19': 2.35, 'mi4': 2.9, 'wessex': 2.65}[kind]; z = {'h19': .62, 'mi4': .92, 'wessex': .78}[kind]
    # the cockpit stands on top of the nose
    rs = [oval(x+a, 0, z, b, c, .5, 12, 3) for a, b, c in ((.62, w*.72, .06), (.30, w*.86, .52), (-.95, w*.86, .60), (-1.6, w*.6, .34))]; loft(m, rs, U)
    for s in (1, -1): pane(m, (x+.70, s*.05, z+.04), (x+.33, s*.05, z+.50), (x+.33, s*w*.62, z+.46), (x+.68, s*w*.55, z+.04)); pane(m, (x+.45, s*w*.84, z-.08), (x-.75, s*w*.90, z-.08), (x-.75, s*w*.80, z+.42), (x+.30, s*w*.78, z+.38))
    ports(m, {'h19': (.9, -.4), 'mi4': (1.3, .2, -.9, -2.0), 'wessex': (-.2, -1.4)}[kind], w+.012, .18, .17); m.box((-.2, w-.03, -1.15) if kind != 'mi4' else (-1.7, -w-.03, -1.25), (1.2, w+.035, .30) if kind != 'mi4' else (-.6, -w+.03, .5), 'hole')
    loft(m, [oval(a, 0, z+.35, b, c, .3, 12, 2.8) for a, b, c in ((x-1.0, w*.5, .3), (0, w*.62, .48), (-1.6, w*.5, .34), (-2.6, .2, .1))], U); hub = {'h19': 1.62, 'mi4': 2.2, 'wessex': 1.95}[kind]; hubs(m, 0, z+.6, hub, .12)
    if kind == 'wessex':
        for s in (1, -1): loft(m, [oval(a, s*(.80), -.62, r, r, r, 12, 2) for a, r in ((4.0, .15), (3.7, .23), (3.2, .23))], 'gulldk'); m.poly(oval(4.012, s*.80, -.62, .11, .11, .11, 10, 2), 'hole')
        m.poly([(5.36, .16*math.cos(t), -.78+.16*math.sin(t)) for t in (i*math.tau/10 for i in range(10))], 'hole'); trike(m, (1.9, 1.65, -.9), None, (-7.6, .5))
        for s in (1, -1): rod(m, (1.9, s*.8, .1), (1.9, s*1.5, -1.5), .06, G)
        fin(m, (-7.5, 0, .7), (-8.6, 0, .55), (-9.3, 0, 2.25), (-9.9, 0, 2.25), U); planes(m, (-8.0, .15, .75), (-8.7, .15, .75), (-8.3, 1.4, .85), (-8.8, 1.4, .85), U, D)
    elif kind == 'h19':
        for a in (0, 1):
            for s in (1, -1): x_ = 3.0 if a else -.6; y_ = .85 if a else 1.62; rod(m, (x_, s*.6, -1.0), (x_, s*y_, LOW+.25), .06, G); wheel(m, x_, s*y_, LOW+.27, .27, .17)
        fin(m, (-7.0, 0, .7), (-8.1, 0, .6), (-8.3, 0, 1.75), (-8.9, 0, 1.75), U); [Surf((-6.6, s*.12, .60), (-7.3, s*.12, .60), (-6.9, s*1.25, .10), (-7.4, s*1.25, .10), (0, 0, 1), (.08, .05)).skin(m, U, D) for s in (1, -1)]; rod(m, (3.99, 0, -1.10), (3.99, 0, -.66), .016, 'gulldk'); m.poly(oval(3.88, 0, -1.22, .09, .09, .09, 10, 2, .4), 'snowy'); m.poly([(3.42, -.50, .055), (3.42, .50, .055), (2.98, .56, .36), (2.98, -.56, .36)], 'hole'); [rod(m, (3.42, y, .065), (2.98, y*1.1, .37), .018, U) for y in (-.5, -.3, -.1, .1, .3, .5)]; rod(m, (3.0, -.70, -1.0), (2.5, -.95, -1.15), .09, 'soot'); [m.box((3.2, min(s*.72, s*.79), -1.0), (2.6, max(s*.72, s*.79), -.3), 'hole') for s in (1, -1)]
    else:
        for a in (0, 1):
            for s in (1, -1): x_ = 3.5 if a else -1.5; y_ = .78 if a else 1.75; rod(m, (x_, s*.6, -1.0), (x_, s*y_, LOW+.27), .07, G); wheel(m, x_, s*y_, LOW+.29, .29, .2)
        loft(m, [oval(a, 0, -1.62, r, .26, .22, 12, 2.8) for a, r in ((1.6, .1), (1.2, .3), (-.8, .3), (-1.4, .08))], D); fin(m, (-8.6, 0, .9), (-10.0, 0, .72), (-10.3, 0, 2.7), (-11.0, 0, 2.7), U); planes(m, (-8.2, .15, .95), (-9.0, .15, .95), (-8.4, 1.4, .95), (-8.9, 1.4, .95), U, D); rod(m, (-9.4, 0, .7), (-9.9, 0, -.5), .04, G)
        m.poly(oval(-4.35, 0, .3, .1, .1, .1, 8, 2), D)
    e = {'h19': (-8.55, 1.6), 'mi4': (-10.6, 2.45), 'wessex': (-9.55, 2.05)}[kind]; rod(m, (e[0], 0, e[1]), (e[0], -.3, e[1]), .07, G); lines(m, ring, (2.0*k, -1.2*k, -3.6*k)); return m
def hip(kind='mi8'):
    """The Mi-8: a rounded bus with a glass nose, two engines above the pilots and round windows. The later one has dust covers, armour, racks and its tail rotor on the other side; the Mi-14 has the hull of a boat and a radar under the chin."""
    m = Model(); U, D = {'mi8': ('sovgreen', 'sovblue'), 'mi17': ('sovcamo', 'sovblue'), 'mi14': ('seagrey', 'snowy')}[kind]; W = 1.24; boat = kind == 'mi14'
    ring = body(m, [(5.35, -.38, .34, .36, .40), (5.1, -.32, .80, .74, .76), (4.3, -.20, 1.14, 1.12, 1.14), (3.4, -.16, W, 1.24, 1.24), (-2.9, -.16, W, 1.24, 1.24), (-4.6, .14, .86, .90, .78), (-5.6, .48, .46, .48, .44), (-10.6, .92, .24, .28, .28)], 20, 2.5, U, D)
    for s in (1, -1):
        pane(m, (5.34, s*.05, -.55), (5.28, s*.05, .10), (5.14, s*.62, .10), (5.18, s*.60, -.55)); pane(m, (5.22, s*.05, .18), (4.62, s*.05, .86), (4.5, s*.74, .74), (5.08, s*.68, .16)); pane(m, (4.98, s*.86, -.12), (4.1, s*1.21, -.08), (4.0, s*1.07, .62), (4.6, s*.86, .62)); pane(m, (5.16, s*.64, -.60), (4.75, s*.96, -.68), (4.80, s*.94, -.2), (5.12, s*.72, -.2))
    ports(m, (2.5, 1.5, .5, -.5, -1.5), W+.012, .16, .2); m.box((2.5, -W-.03, -1.12), (3.35, -W+.06, .50), 'hole')
    loft(m, [oval(x, 0, 1.16, a, b, .34, 14, 3) for x, a, b in ((3.6, .60, .30), (2.4, .74, .52), (-.8, .74, .58), (-2.6, .4, .24))], U)
    for s in (1, -1):
        loft(m, [oval(x, s*.40, 1.42, r, r, r, 12, 2) for x, r in ((3.95, .24), (3.7, .32), (1.6, .32))], U)
        if kind == 'mi17': loft(m, [oval(x, s*.40, 1.42, r, r, r, 12, 2) for x, r in ((4.45, .16), (4.3, .33), (3.95, .33))], G); m.poly([(4.8, s*1.0, -.5), (4.0, s*1.29, -.5), (4.0, s*1.25, .0), (4.8, s*.98, .0)], G)
        else: m.poly(oval(3.962, s*.40, 1.42, .18, .18, .18, 12, 2), 'hole')
        m.poly([(1.1+.16*math.cos(t), s*.745, 1.45+.16*math.sin(t)) for t in (i*math.tau/10 for i in range(10))], 'hole')
        if not boat: loft(m, [oval(x, s*1.52, -.72, .30, .40, .42, 12, 2.6) for x in (1.6, -1.6)], D, [oval(x, s*1.52, -.72, .30, .40, .42, 12, 2.6) for x in (1.6, -1.6)]); rod(m, (.9, s*1.2, .05), (.9, s*2.5, -.35), .06, U); rod(m, (-.1, s*1.2, .05), (-.1, s*2.5, -.35), .06, U); m.box((-.4, min(s*2.0, s*2.55), -.44), (1.2, max(s*2.0, s*2.55), -.34), U); rod(m, (-1.2, s*1.0, -.5), (-1.2, s*2.1, -1.5), .08, G); wheel(m, -1.2, s*2.2, LOW+.42, .42, .24)
    if boat:
        loft(m, [oval(x, 0, -1.25, a, .3, b, 14, 2.6) for x, a, b in ((4.8, .2, .1), (4.0, .8, .34), (0, .95, .46), (-3.2, .7, .30), (-4.4, .2, .1))], D); loft(m, [oval(x, 0, -1.40, .55, .1, .34, 14, 2) for x in (4.2, 3.3)], 'radome', [oval(x, 0, -1.40, .55, .1, .34, 14, 2) for x in (4.2, 3.3)])
        for s in (1, -1): loft(m, [oval(x, s*1.9, -.95, a, a, a, 12, 2.4) for x, a in ((-.3, .1), (-.7, .42), (-2.4, .42), (-3.0, .12))], D); m.box((-2.2, min(s*1.1, s*1.9), -.9), (-.9, max(s*1.1, s*1.9), -.6), D); wheel(m, -1.5, s*1.7, LOW+.32, .32, .2); wheel(m, 3.4, s*.75, LOW+.26, .26, .16)
        loft(m, [oval(x, 0, .30, a, a, a, 12, 2) for x, a in ((-9.0, .05), (-9.3, .3), (-10.0, .3), (-10.3, .1))], D)
    else: [wheel(m, 4.0, s*.24, LOW+.29, .29, .18) for s in (1, -1)]; rod(m, (4.0, 0, -1.3), (4.0, 0, LOW+.29), .09, G); rod(m, (-9.6, 0, .7), (-9.9, 0, -.6), .05, G)
    hubs(m, 0, 1.6, 2.35, .17); fin(m, (-9.8, 0, .95), (-11.2, 0, .70), (-11.9, 0, 2.85), (-12.6, 0, 2.85), U, (.26, .16)); planes(m, (-9.3, .2, .95), (-10.1, .2, .95), (-9.5, 1.35, .95), (-10.0, 1.35, .95), U, D); y = -.36 if kind != 'mi8' else .36; rod(m, (-12.15, 0, 2.55), (-12.15, y, 2.55), .09, G); lines(m, ring, (3.2, .1, -2.8, -5.8)); return m
def hind(late=False):
    """The Mi-24: two round glass bubbles one above the other, a cabin for eight behind them, and wings that droop. The later one has a double cannon on the right of the nose in place of the turret."""
    m = Model(); U, D = 'sovcamo', 'sovblue'; W = .86
    ring = body(m, [(6.2, -.75, .22, .20, .22), (5.8, -.70, .46, .36, .42), (4.4, -.55, .58, .44, .62), (3.2, -.40, .74, .60, .76), (2.2, -.28, W, .96, .90), (-2.0, -.22, W, .98, .92), (-3.6, .06, .66, .74, .66), (-4.8, .30, .42, .46, .42), (-10.0, .72, .20, .24, .24)], 16, 3, U, D)
    for x0, x1, z, w, h in ((5.85, 4.35, -.42, .46, .62), (4.15, 2.75, .12, .50, .74)):
        rs = [oval(x, 0, z, a*w, b*h, .12, 14, 2) for x, a, b in ((x0, .30, .16), (x0-.22, .78, .66), ((x0+x1)/2, 1., 1.), (x1, .86, .82))]; loft(m, rs, 'canopy', [rs[-1]]); [rod(m, (x0-.3, s*.22, z+h*.62), (x1, s*.25, z+h*.74), .025, U) for s in (1, -1)]
    m.poly([(5.86, -.17, -.40), (5.86, .17, -.40), (5.62, .20, .08), (5.62, -.20, .08)], 'canopy')
    for s in (1, -1):
        [pane(m, (x, s*(W+.012), .02), (x-.42, s*(W+.012), .02), (x-.42, s*(W-.04), .40), (x, s*(W-.04), .40)) for x in (1.5, .9, -.1, -.7)]; Surf((1.05, s*.8, .30), (-.55, s*.8, .22), (.35, s*3.1, -.42), (-.55, s*3.1, -.46), (0, 0, 1), (.24, .14)).skin(m, U, D); m.box((-.6, min(s*3.05, s*3.13), -.98), (.5, max(s*3.05, s*3.13), -.40), U)
        rod(m, (-1.8, s*.7, -.7), (-1.9, s*1.45, -1.5), .08, G); wheel(m, -1.9, s*1.52, LOW+.36, .36, .22); loft(m, [oval(x, s*.38, 1.10, r, r, r, 12, 2) for x, r in ((3.35, .10), (3.1, .27), (2.8, .32), (.6, .32))], U); m.poly([(.35+.2*math.cos(t), s*.705, 1.05+.2*math.sin(t)) for t in (i*math.tau/10 for i in range(10))], 'hole')
        [wheel(m, 3.7, s*.18, LOW+.25, .25, .15) for _ in (0,)]
    rod(m, (3.7, 0, -1.0), (3.7, 0, LOW+.25), .08, G); loft(m, [oval(x, 0, .92, a, b, .34, 14, 3) for x, a, b in ((2.6, .5, .3), (1.4, .70, .58), (-1.4, .68, .60), (-3.2, .3, .2))], U); hubs(m, 0, 1.4, 2.15, .17)
    if late: m.box((2.6, .60, -1.0), (5.0, .90, -.72), U); [rod(m, (5.0, .75, z), (6.6, .75, z), .035, 'store') for z in (-.92, -.80)]
    else: loft(m, [oval(x, 0, -1.08, r, r, r, 12, 2) for x, r in ((5.65, .12), (5.45, .23), (5.1, .24), (4.9, .14))], G); [rod(m, (5.5, y, -1.14), (6.15, y, -1.16), .02, 'store') for y in (-.07, .07)]
    rod(m, (5.7, -.4, -.35), (7.0, -.4, -.35), .03, G); fin(m, (-9.0, 0, .75), (-10.6, 0, .55), (-10.9, 0, 2.75), (-11.7, 0, 2.75), U, (.26, .16)); planes(m, (-8.8, .15, .78), (-9.8, .15, .78), (-9.1, 1.6, .78), (-9.7, 1.6, .78), U, D); rod(m, (-11.25, 0, 2.4), (-11.25, -.36, 2.4), .09, G); rod(m, (-9.6, 0, .5), (-9.9, 0, -.5), .04, G); lines(m, ring, (2.1, -.2, -3.2, -6.0)); return m
def helix():
    """The Ka-27: a short stout box under two rotors that turn against each other, a tail with two fins, and no tail rotor at all."""
    m = Model(); U, D = 'seagrey', 'snowy'; W = 1.05; ring = body(m, [(4.25, -.62, .40, .40, .46), (4.0, -.52, .80, .72, .74), (3.2, -.34, 1.0, 1.06, 1.04), (2.4, -.30, W, 1.12, 1.08), (-2.2, -.30, W, 1.12, 1.08), (-3.4, -.06, .82, .86, .80), (-6.6, .18, .42, .44, .46)], 18, 3.2, U, D)
    for s in (1, -1):
        pane(m, (4.10, s*.05, -.22), (3.30, s*.05, .66), (3.30, s*.72, .58), (3.94, s*.62, -.24)); pane(m, (3.72, s*.92, -.26), (2.5, s*1.06, -.22), (2.5, s*.98, .56), (3.12, s*.90, .52)); loft(m, [oval(x, s*.44, 1.06, r, r, r, 12, 2.2) for x, r in ((2.75, .26), (2.5, .35), (.2, .35), (-.4, .24))], U); m.poly(oval(2.762, s*.44, 1.06, .2, .2, .2, 12, 2), 'hole'); m.poly([(-.05+.16*math.cos(t), s*.80, 1.06+.16*math.sin(t)) for t in (i*math.tau/10 for i in range(10))], 'hole')
        fin(m, (-5.9, 0, 0), (-5.95, 0, 0), (-5.9, 0, .05), (-5.95, 0, .05), U) if s < 0 else None; Surf((-5.7, s*.35, .22), (-6.6, s*.35, .22), (-5.8, s*1.7, .30), (-6.6, s*1.7, .30), (0, 0, 1), (.12, .1)).skin(m, U, D); Surf((-5.45, s*1.72, -.55), (-6.5, s*1.72, -.55), (-6.1, s*1.72, 1.45), (-6.85, s*1.72, 1.45), (0, 1, 0), (.12, .08)).skin(m, U, U)
        rod(m, (-.9, s*.9, -.4), (-.9, s*1.62, -1.5), .08, G); wheel(m, -.9, s*1.72, LOW+.36, .36, .2); rod(m, (3.0, s*.6, -1.0), (3.0, s*.72, -1.6), .06, G); wheel(m, 3.0, s*.78, LOW+.22, .22, .14); loft(m, [oval(x, s*1.18, -.85, a, .36, .36, 12, 3) for x, a in ((1.6, .08), (1.2, .26), (-2.2, .26), (-2.6, .08))], U)
    ports(m, (1.2, -1.5), W+.012, .16, .17); m.box((-.9, W-.03, -.95), (.35, W+.035, .5), 'hole'); loft(m, [oval(x, 0, .92, a, b, .3, 12, 3) for x, a, b in ((1.4, .5, .5), (-.9, .55, .6), (-2.2, .3, .2))], U); hubs(m, 0, 1.4, 3.25, .13); A = lambda r, z: [(3.2+r*math.cos(t), r*math.sin(t), z) for t in (i*math.tau/16 for i in range(16))]; loft(m, [A(.86, -1.28), A(.86, -1.52), A(.6, -1.62)], 'radome', [A(.6, -1.62)]); lines(m, ring, (2.2, -2.0)); return m
def alligator():
    """The Ka-52: two seats side by side in a wide flat-glassed nose, short wings with four pylons, a cannon beside the right wheel and two rotors one above the other."""
    m = Model(); U, D = 'rusgreen', 'rusblue'; W = .86; ring = body(m, [(5.6, -.55, .25, .26, .30), (5.3, -.48, .56, .46, .50), (4.2, -.36, .82, .58, .72), (2.2, -.28, W, .76, .82), (-1.6, -.22, .74, .80, .80), (-3.2, .02, .48, .54, .54), (-8.0, .38, .22, .26, .28)], 16, 3.4, U, D)
    for s in (1, -1):
        pane(m, (4.55, s*.04, .16), (3.62, s*.04, .88), (3.62, s*.60, .80), (4.42, s*.60, .14)); pane(m, (4.35, s*.66, .14), (2.35, s*.80, .20), (2.35, s*.66, .86), (3.58, s*.64, .80)); loft(m, [oval(x, s*.86, .62, r, r, r, 12, 2) for x, r in ((1.75, .14), (1.55, .30), (1.2, .36), (-1.2, .36), (-1.7, .24))], U); m.poly(oval(-1.712, s*.86, .62, .18, .18, .18, 10, 2), 'hole')
        Surf((.55, s*.7, .02), (-.75, s*.7, .02), (.25, s*3.5, -.10), (-.65, s*3.5, -.10), (0, 0, 1), (.2, .12)).skin(m, U, D); loft(m, [oval(x, s*3.6, -.10, r, r, r, 10, 2) for x, r in ((.8, .05), (.5, .15), (-1.0, .15), (-1.3, .08))], U); rod(m, (-.7, s*.6, -.7), (-.8, s*1.28, -1.5), .08, G); wheel(m, -.8, s*1.34, LOW+.37, .37, .22); Surf((-6.4, s*.2, .40), (-7.4, s*.2, .40), (-6.6, s*1.55, .40), (-7.3, s*1.55, .40), (0, 0, 1), (.1, .08)).skin(m, U, D); Surf((-6.3, s*1.56, -.25), (-7.2, s*1.56, -.25), (-6.7, s*1.56, 1.0), (-7.3, s*1.56, 1.0), (0, 1, 0), (.08, .06)).skin(m, U, U)
    m.box((3.62, -.62, .82), (2.3, .62, .92), U); loft(m, [oval(x, 0, .72, a, b, .4, 12, 3) for x, a, b in ((2.4, .60, .22), (.8, .62, .62), (-1.2, .55, .55), (-3.0, .2, .1))], U); hubs(m, 0, 1.3, 3.05, .14); rod(m, (3.6, 0, -1.0), (3.6, 0, LOW+.24), .08, G); [wheel(m, 3.6, s*.15, LOW+.24, .24, .13) for s in (1, -1)]
    m.box((-.2, .84, -.95), (1.6, 1.12, -.62), G); rod(m, (1.6, .98, -.80), (3.6, .98, -.80), .045, 'store'); loft(m, [oval(x, 0, -.98, r, r, r, 12, 2) for x, r in ((5.0, .1), (4.85, .23), (4.5, .24))], 'store'); fin(m, (-6.6, 0, .45), (-8.3, 0, .30), (-8.3, 0, 2.05), (-9.0, 0, 2.05), U, (.2, .12)); fin(m, (-7.2, 0, .3), (-8.0, 0, .3), (-7.6, 0, -.75), (-8.1, 0, -.75), U, (.12, .08)); lines(m, ring, (2.1, -1.4, -4.6)); return m
def stepped(kind):
    """The narrow two-seaters with flat glass in steps: the Russian Mi-28 with its cannon and the ball of its radar, and the lighter Chinese Z-10."""
    m = Model(); night = kind == 'mi28'; U, D = ('rusgreen', 'rusblue') if night else ('plagreen', 'plagreen'); k = 1. if night else .88
    ring = body(m, [(5.5*k, -.75, .20, .20, .26), (5.1*k, -.70, .40, .34, .42), (3.4*k, -.56, .50*k+.06, .50, .60), (1.2, -.40, .56*k, .70, .74), (-1.8, -.28, .56*k, .66, .66), (-3.4, -.02, .40, .48, .46), (-6.8*k, .28, .25, .28, .28), (-9.4*k, .52, .18, .22, .22)], 14, 3.4, U, D)
    for (x0, z0, x1, z1), w in (((4.55*k, -.28, 3.75*k, .22), .40), ((3.75*k, .22, 2.95*k, .30), .42), ((2.95*k, .30, 2.25*k, .92), .44), ((2.25*k, .92, 1.3*k, .94), .44)):
        m.poly([(x0, -w, z0), (x0, w, z0), (x1, w, z1), (x1, -w, z1)], 'canopy'); rod(m, (x1, -w, z1), (x1, w, z1), .035, U)
        for s in (1, -1): m.poly([(x0, s*w*1.03, -.24), (x1, s*w*1.05, -.20), (x1, s*w, z1), (x0, s*w, z0)], 'canopy'); rod(m, (x1, s*w*1.06, -.2), (x1, s*w*1.02, z1), .035, U); rod(m, (x0, s*w*1.02, z0), (x1, s*w*1.02, z1), .035, U)
    loft(m, [oval(x, 0, .58, a, b, .5, 12, 3) for x, a, b in ((1.3, .46, .38), (0, .50, .58), (-1.8, .36, .34), (-3.0, .2, .1))], U); engine(m, 1.1, -1.9, .78, .60, .36*k, U)
    planes(m, (.55, .45, -.10), (-.60, .45, -.10), (.25, 2.45 if night else 2.15, -.22), (-.55, 2.45 if night else 2.15, -.22), U, D, (.2, .12)); trike(m, (2.0, 1.12, -.75) if not night else (2.1, 1.18, -.75), None, (-8.6*k, .4)); hubs(m, 0, 1.1, 2.0 if night else 1.8, .15)
    m.box((3.3*k, -.18, -1.42), (4.1*k, .18, -1.16), G); rod(m, (4.0*k, 0, -1.34), (5.9*k, 0, -1.36), .045, 'store'); loft(m, [oval(x*k, 0, -.95, r, r, r, 12, 2) for x, r in ((5.35, .1), (5.2, .22), (4.8, .24))], 'store')
    if night: loft(m, [oval(0, 0, 2.38, .1, .1, .1, 4, 2)]*2, G); A = lambda r, z: [(r*math.cos(t), r*math.sin(t), z) for t in (i*math.tau/16 for i in range(16))]; loft(m, [A(.16, 2.12), A(.34, 2.24), A(.38, 2.42), A(.30, 2.60), A(.12, 2.70)], U, [A(.12, 2.70)])
    fin(m, (-8.6*k, 0, .6), (-10.0*k, 0, .4), (-10.3*k, 0, 2.55*k), (-11.0*k, 0, 2.55*k), U, (.24, .14)); y = .36 if night else -.36; rod(m, (-10.6*k, 0, 2.25*k), (-10.6*k, y, 2.25*k), .08, G); Surf((-10.2*k, 0, 2.2*k), (-10.9*k, 0, 2.2*k), (-10.3*k, -1.5 if night else 1.4, 2.2*k), (-10.8*k, -1.5 if night else 1.4, 2.2*k), (0, 0, 1), (.09, .06)).skin(m, U, D); lines(m, ring, (2.6*k, -.6, -4.2)); return m
def gazelle():
    """The SA 342: an egg of glass, a thin boom and a tail rotor inside its fin."""
    m = Model(); U, D = 'sandtan', 'sandtan'; ring = body(m, [(2.95, -.85, .16, .16, .18), (2.7, -.76, .50, .42, .42), (2.0, -.55, .86, .78, .74), (1.1, -.42, 1.0, 1.02, .90), (.2, -.42, .98, 1.02, .88), (-.8, -.35, .78, .78, .66), (-1.6, -.10, .36, .36, .32), (-6.2, .12, .14, .15, .15)], 16, 2.4, U, D)
    r2 = lambda x: ring(x, .015)
    for a, b in ((2.78, 2.45), (2.45, 2.05), (2.05, 1.6), (1.6, 1.12)): A, B_ = r2(a), r2(b); [m.poly([A[i], B_[i], B_[(i+1) % 16], A[(i+1) % 16]], 'canopy') for i in list(range(0, 8))+[15, 8]]
    for s in (1, -1): pane(m, (1.02, s*1.02, -.50), (.15, s*1.02, -.50), (.15, s*.90, .22), (1.02, s*.92, .24)); rod(m, (.55, s*.8, -.25), (.55, s*1.55, -.35), .05, G); skid = None
    loft(m, [oval(x, 0, .72, a, b, .3, 12, 2.4) for x, a, b in ((.5, .3, .2), (-.2, .36, .34), (-1.6, .30, .28), (-2.1, .22, .2))], U); m.poly(oval(-2.112, 0, .72, .16, .16, .16, 10, 2), 'hole'); hubs(m, 0, .9, 1.45, .09); skids(m, -1.2, 1.9, 1.0, (1.1, -.55), -1.1)
    m.poly([(-5.6, .10, .1), (-6.9, .10, -.1), (-7.2, .10, 1.6), (-6.6, .10, 1.6), (-5.9, .10, .9)], U); m.poly([(-5.6, -.10, .1), (-6.9, -.10, -.1), (-7.2, -.10, 1.6), (-6.6, -.10, 1.6), (-5.9, -.10, .9)], U); [m.poly([(-6.42+.36*math.cos(t), y, .38+.36*math.sin(t)) for t in (i*math.tau/14 for i in range(14))], 'hole') for y in (.112, -.112)]; planes(m, (-5.0, .1, .1), (-5.6, .1, .1), (-5.1, 1.0, .1), (-5.6, 1.0, .1), U, D); lines(m, ring, (1.08, .1)); return m
def lynx():
    """The Lynx: a flat low cabin with a sharp nose, two small engines behind the rotor head, a boom that turns up, and wheels for a frigate's deck."""
    m = Model(); U, D = 'rnblue', 'rnblue'; W = 1.0; ring = body(m, [(4.0, -.98, .14, .12, .14), (3.7, -.90, .46, .30, .34), (2.8, -.66, .84, .66, .62), (1.9, -.52, W, .88, .82), (-1.0, -.52, W, .88, .82), (-2.0, -.30, .66, .66, .58), (-3.0, -.04, .34, .38, .34), (-6.8, .22, .18, .22, .22)], 16, 3.4, U, D)
    for s in (1, -1):
        pane(m, (3.28, s*.05, -.42), (2.35, s*.05, .32), (2.35, s*.68, .24), (3.08, s*.62, -.44)); pane(m, (2.92, s*.84, -.44), (1.75, s*1.01, -.40), (1.75, s*.92, .20), (2.35, s*.86, .18)); m.box((-.85, min(s*(W-.03), s*(W+.025)), -1.18), (.95, max(s*(W-.03), s*(W+.025)), .22), 'hole'); m.poly([(-.85, s*(W+.03), -1.15), (-1.5, s*(W-.12), -1.0), (-1.5, s*(W-.2), .15), (-.85, s*(W-.04), .22)], U); rod(m, (-.6, s*.8, -.9), (-.75, s*1.2, -1.55), .07, G); wheel(m, -.75, s*1.3, LOW+.27, .27, .16); loft(m, [oval(x, s*.36, .52, r, r, r, 12, 2) for x, r in ((-.4, .22), (-.6, .28), (-1.8, .27), (-2.2, .2))], U); m.poly(oval(-2.212, s*.36, .52, .15, .15, .15, 10, 2), 'hole')
    loft(m, [oval(x, 0, .36, a, b, .3, 12, 3) for x, a, b in ((1.5, .4, .1), (.7, .60, .42), (-.7, .55, .46), (-2.0, .3, .2))], U); hubs(m, 0, .7, 1.4, .13); rod(m, (3.0, 0, -1.1), (3.0, 0, LOW+.22), .06, G); [wheel(m, 3.0, s*.12, LOW+.22, .22, .11) for s in (1, -1)]; loft(m, [oval(x, 0, -1.08, r, r*.8, r*.7, 12, 2.4) for x, r in ((4.15, .1), (4.0, .3), (3.4, .36))], 'radome')
    fin(m, (-6.1, 0, .3), (-7.4, 0, .05), (-7.6, 0, 1.75), (-8.2, 0, 1.75), U, (.2, .12)); Surf((-7.5, 0, 1.62), (-8.1, 0, 1.62), (-7.6, 1.5, 1.66), (-8.0, 1.5, 1.66), (0, 0, 1), (.08, .05)).skin(m, U, D); rod(m, (-7.75, 0, 1.4), (-7.75, -.32, 1.4), .07, G); lines(m, ring, (1.6, -1.6, -4.2)); return m
def puma():
    """The Puma: a long clean cabin, a sharp nose, two engines ahead of the rotor and wheels that fold into blisters."""
    m = Model(); U, D = 'armyod', 'armyodlow'; W = 1.0; ring = body(m, [(5.2, -.85, .16, .16, .20), (4.8, -.76, .52, .38, .46), (3.7, -.48, .90, .84, .88), (2.8, -.34, W, 1.06, 1.02), (-2.4, -.34, W, 1.06, 1.02), (-3.8, -.06, .62, .70, .62), (-8.2, .40, .22, .26, .26)], 18, 3.4, U, D)
    for s in (1, -1):
        pane(m, (4.25, s*.05, -.18), (3.35, s*.05, .62), (3.35, s*.70, .54), (4.05, s*.66, -.20)); pane(m, (3.85, s*.90, -.22), (2.75, s*1.01, -.18), (2.75, s*.92, .50), (3.3, s*.86, .46)); m.box((.2, min(s*(W-.03), s*(W+.025)), -1.2), (1.75, max(s*(W-.03), s*(W+.025)), .40), 'hole'); loft(m, [oval(x, s*.42, .94, r, r, r, 12, 2) for x, r in ((2.75, .22), (2.5, .33), (.6, .33))], U); m.poly(oval(2.762, s*.42, .94, .17, .17, .17, 10, 2), 'hole'); loft(m, [oval(x, s*1.12, -1.0, a, .3, .3, 12, 2.6) for x, a in ((-.1, .06), (-.6, .28), (-2.0, .28), (-2.6, .06))], U); wheel(m, -1.3, s*1.2, LOW+.33, .33, .2)
    ports(m, (-.7, -1.6), W+.012, .1, .2); loft(m, [oval(x, 0, .76, a, b, .3, 12, 3) for x, a, b in ((1.4, .7, .5), (-.6, .68, .62), (-2.8, .3, .2))], U); hubs(m, 0, 1.2, 1.95, .14); rod(m, (3.7, 0, -1.1), (3.7, 0, LOW+.24), .07, G); [wheel(m, 3.7, s*.14, LOW+.24, .24, .13) for s in (1, -1)]
    fin(m, (-7.3, 0, .55), (-8.9, 0, .30), (-9.1, 0, 2.2), (-9.8, 0, 2.2), U, (.24, .14)); Surf((-8.3, 0, .75), (-9.0, 0, .75), (-8.4, -2.0, .75), (-9.0, -2.0, .75), (0, 0, 1), (.1, .06)).skin(m, U, D); rod(m, (-9.35, 0, 1.85), (-9.35, .34, 1.85), .08, G); lines(m, ring, (2.6, -.4, -2.6, -5.4)); return m
def osprey():
    """MV-22: the body and the high wing. The nacelles with their proprotors are a model of their own, because they turn from up to forward."""
    m = Model(); U, D = 'hazegrey', 'hazegrey'; W = 1.22; ring = body(m, [(7.0, -.72, .22, .22, .26), (6.6, -.64, .62, .50, .54), (5.4, -.40, 1.05, .98, .96), (4.2, -.30, W, 1.16, 1.12), (-3.0, -.30, W, 1.16, 1.12), (-5.0, .16, .98, .84, .78), (-7.6, .62, .42, .44, .40)], 18, 3.4, U, D)
    for s in (1, -1):
        pane(m, (6.05, s*.06, -.14), (5.05, s*.06, .74), (5.05, s*.82, .62), (5.82, s*.76, -.18)); pane(m, (5.62, s*1.00, -.16), (4.4, s*1.22, -.12), (4.4, s*1.10, .56), (5.0, s*.98, .52)); loft(m, [oval(x, s*1.32, -1.02, a, .42, .42, 12, 2.8) for x, a in ((1.4, .08), (.8, .42), (-2.8, .42), (-3.6, .1))], D); [wheel(m, -1.6, s*(1.25+q*.16), LOW+.34, .34, .15) for q in (-1, 1)]
        Surf((.95, s*.9, 1.02), (-1.25, s*.9, 1.02), (.45, s*6.6, 1.22), (-1.55, s*6.6, 1.22), (0, 0, 1), (.62, .5)).skin(m, U, D); Surf((-6.4, s*.3, .78), (-8.0, s*.3, .78), (-6.6, s*2.75, .85), (-8.0, s*2.75, .85), (0, 0, 1), (.2, .14)).skin(m, U, D); Surf((-6.3, s*2.78, -.35), (-8.0, s*2.78, -.35), (-7.1, s*2.78, 2.35), (-8.3, s*2.78, 2.35), (0, 1, 0), (.18, .12)).skin(m, U, U)
    ports(m, (2.6, .4, -2.0), W+.012, .1, .17); m.box((3.0, W-.03, -1.2), (4.1, W+.035, .55), 'hole'); loft(m, [oval(x, 0, .86, a, b, .3, 14, 3) for x, a, b in ((2.0, .7, .1), (1.2, .98, .42), (-1.4, .98, .42), (-2.8, .4, .1))], U); rod(m, (5.0, 0, -1.2), (5.0, 0, LOW+.26), .08, G); [wheel(m, 5.0, s*.16, LOW+.26, .26, .14) for s in (1, -1)]; rod(m, (6.2, .72, -.5), (9.0, .72, -.5), .055, 'store'); m.poly([(-5.05, -.9, -.45), (-5.05, .9, -.45), (-7.4, .4, .32), (-7.4, -.4, .32)], D); lines(m, ring, (4.1, 1.8, -.6, -3.0)); return m
def nacelle():
    """One engine of the Osprey as it stands for a take-off, about its hinge in the wing tip: straight up."""
    m = Model(); U = 'hazegrey'; Z = lambda rs: [[(b, c, a) for a, b, c in oval(z, 0, 0, w, d, d, 14, 2.6)] for z, w, d in rs]; r = Z(((-1.75, .30, .34), (-1.5, .44, .52), (.2, .48, .62), (1.5, .42, .50), (2.05, .24, .26))); loft(m, r, U, [r[0], r[-1]]); m.box((.42, -.28, .9), (.66, .28, 1.35), 'hole'); return m
def proprotor(n=3, long=5.8):
    m = Model()
    for i in range(n):
        a = i*math.tau/n; c, s = math.cos(a), math.sin(a); q = lambda r, w, z: (r*c-w*s, r*s+w*c, z); m.poly([q(.45, -.36, .16), q(.45, .36, -.16), q(long*.55, .36, -.05), q(long*.55, -.40, .09)], 'propel'); m.poly([q(long*.55, -.40, .09), q(long*.55, .36, -.05), q(long, .24, .0), q(long, -.28, .02)], 'propel')
    loft(m, [[(r*math.cos(t), r*math.sin(t), z) for t in (i*math.tau/12 for i in range(12))] for r, z in ((.34, -.2), (.30, .2), (.12, .55))], 'hazegrey', [[(.12*math.cos(t), .12*math.sin(t), .55) for t in (i*math.tau/12 for i in range(12))]]); return m
add_ramps(sovgreen=ramp('1b2618', '3a4c2e', '586b43', '82906a'), sovcamo=ramp('2a2c1a', '535433', '7a7850', 'a5a17a'), sovblue=ramp('38505e', '64808e', '8ca6b0', 'b8cace'), rusgreen=ramp('161d18', '2c3830', '46544a', '6c7a6e'), rusblue=ramp('2e434f', '54707d', '7a95a0', 'a6bac0'), plagreen=ramp('16211a', '2f4030', '4b5e48', '748468'), rngreen=ramp('1a2320', '35433d', '52625a', '7c8b80'), rnblue=ramp('182130', '303e52', '4d5d74', '7a899c'), sandtan=ramp('4e4028', '8a7449', 'b69d6c', 'd8c496'))
add_ramps(cobragrey=ramp('2b3036', '4d555d', '6f7880', '98a1a8'), seagrey=ramp('343a40', '606a72', '89939a', 'b6bec2'), hazegrey=ramp('363c43', '626c75', '8a949b', 'b2babf'), hawkgreen=ramp('1a1f19', '333a2f', '4b5344', '6b7462'), hawkgrey=ramp('24282c', '42484d', '60676c', '858c90'))
def fish(long, r, mat='store', fins=.0, band='gold2', wing=0.):
    """What a helicopter carries under its stubs or beside its cabin: a slim body, fins at the end, and wings if it flies."""
    m = Model(); c = lambda x, q: oval(x, 0, 0, q, q, q, 10, 2); h = long/2; loft(m, [c(h, r*.25), c(h-r*.8, r*.8), c(h-r*2, r), c(-h+r*2, r), c(-h, r*.6)], mat, [c(h, r*.25)]); loft(m, [c(h*.55, r+.006), c(h*.55-.06, r+.006)], band)
    for a, b in ((.707, .707), (-.707, .707)):
        for s in (1, -1):
            for x, w, f in ((-h+.02, .22*long/2, fins), (-.1, .3, wing)):
                if f: m.poly([(x, s*a*r*.8, s*b*r*.8), (x+w, s*a*r*.8, s*b*r*.8), (x+w*.4, s*a*(r+f), s*b*(r+f)), (x, s*a*(r+f), s*b*(r+f))], mat)
    return m
def stub():
    m = Model(); m.box((-.16, -1, -.05), (.16, 1, .05), 'gulldk'); return m
MODELS = dict(stub=stub, atgm=lambda: fish(1.63, .089, 'armyod', .07, 'gold2', .06), stinger=lambda: fish(1.5, .045, 'armyod', .04), mk46=lambda: fish(2.6, .162, 'store', .12), skua=lambda: fish(2.6, .13, 'store', .16, 'gold2', .22), sioux=sioux, h19=lambda: piston('h19'), mi4=lambda: piston('mi4'), wessex=lambda: piston('wessex'), mi8=hip, mi17=lambda: hip('mi17'), mi14=lambda: hip('mi14'), hind=hind, hindp=lambda: hind(True), helix=helix, ka52=alligator, mi28=lambda: stepped('mi28'), z10=lambda: stepped('z10'), gazelle=gazelle, lynx=lynx, puma=puma, osprey=osprey, nacelle=nacelle, proprotor=proprotor, huey=huey, hogs=gunship, huey2=twin, cobra=cobra, cobraw=lambda: cobra(True), chinook=chinook, chinookf=lambda: chinook(True), jollyg=s61, seaking=lambda: s61('king'), blackhawk=hawk, seahawk=lambda: hawk('sea'), pavehawk=lambda: hawk('pave'), apache=apache, longbow=lambda: apache(True),
    siouxrotor=lambda: blades(2, 5.36, .28, bar=.9), siouxtail=lambda: tail(2, .86, .11), h19rotor=lambda: blades(3, 8.08, .42), h19tail=lambda: tail(2, 1.33, .19), mi4rotor=lambda: blades(4, 10.5, .5), mi4tail=lambda: tail(3, 1.8, .22), wessexrotor=lambda: blades(4, 8.53, .42), wessextail=lambda: tail(4, 1.45, .19), mi8rotor=lambda: blades(5, 10.65, .52), mi8tail=lambda: tail(3, 1.95, .27), hindrotor=lambda: blades(5, 8.65, .58), kamov=lambda: blades(3, 7.95, .48), ka52rotor=lambda: blades(3, 7.25, .53), mi28rotor=lambda: blades(5, 8.6, .67), mi28tail=lambda: tail(4, 1.92, .24), z10rotor=lambda: blades(5, 6.5, .42), z10tail=lambda: tail(4, 1.3, .2), gazellerotor=lambda: blades(3, 5.25, .3), lynxrotor=lambda: blades(4, 6.4, .4), lynxtail=lambda: tail(4, 1.18, .18), pumarotor=lambda: blades(4, 7.55, .54), pumatail=lambda: tail(5, 1.52, .18),
    hueyrotor=lambda: blades(2, 7.31, .53, bar=1.35), hueytail=lambda: tail(2, 1.3, .21), cobrarotor=lambda: blades(2, 6.71, .69), chinookrotor=lambda: blades(3, 9.14, .81), s61rotor=lambda: blades(5, 9.45, .46), s61tail=lambda: tail(5, 1.6, .19), hawkrotor=lambda: blades(4, 8.18, .53), hawktail=lambda: tail(4, 1.68, .25), apacherotor=lambda: blades(4, 7.32, .53), apachetail=lambda: tail(4, 1.4, .25))

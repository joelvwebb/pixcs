"""Everything that stands on the land or sails: houses, trees, bases, vehicles and ships. Metres, x forward, the origin on the ground in the middle.
The last word of each part is its pattern, drawn by src/solid.glsl. Good enough to stand next to: ground forces come later."""
import math
from render import Model, ramp, add_ramps
add_ramps(olive=ramp('1c2119', '39422b', '5f6a40', '8d9561'), conc=ramp('3a3b42', '66676a', '97958e', 'c6c1b2'), khaki=ramp('2c2a1e', '585535', '8b8650', 'bdb67a'), leaf=ramp('10231f', '24492f', '447038', '86a04c'), leaf2=ramp('1c2c22', '3c5a30', '6c8a3e', 'aebc5e'), bark=ramp('241a1c', '4a3630', '75594a', 'a48a70'),
          tile=ramp('2e1720', '7a352c', 'b45c3a', 'dc9a5e'), wall=ramp('4c4a52', '8d8880', 'c4bca6', 'efe8d0'), pink=ramp('4e3a42', '94706a', 'c8a390', 'ecd6bc'), mint2=ramp('33464a', '627f7c', '9ab4a4', 'd6e0c8'), sheet=ramp('1e3042', '36586c', '5c8892', 'a8c8c4'), glass=ramp('121a2c', '2a4258', '55798a', 'a9cfd0'),
          rust=ramp('241418', '4e2c22', '7c4a30', 'a8764c'), haze=ramp('28303c', '56636e', '8a979c', 'c4cbc6'), hull=ramp('3c1418', '7a2a28', 'a84a3a', 'd08a6a'), sail=ramp('1c3050', '2f5a86', '5a90b4', 'b4d6dc'), red=ramp('4a1018', '98222a', 'd23c30', 'f28a5a'), white=ramp('6a6c78', 'a2a6a8', 'd4d4c8', 'fbf7e8'), gold=ramp('5a3a1c', 'a8772a', 'e2b844', 'fae58e'))
def cyl(m, a, b, r, mat, tex=None, n=10, r2=None):
    """A round bar from a to b with closed ends."""
    d = [q-p for p, q in zip(a, b)]; L = math.sqrt(sum(v*v for v in d)) or 1; d = [v/L for v in d]; h = (0, 0, 1) if abs(d[2]) < .9 else (1, 0, 0)
    u = [d[1]*h[2]-d[2]*h[1], d[2]*h[0]-d[0]*h[2], d[0]*h[1]-d[1]*h[0]]; k = math.sqrt(sum(v*v for v in u)); u = [v/k for v in u]; w = [d[1]*u[2]-d[2]*u[1], d[2]*u[0]-d[0]*u[2], d[0]*u[1]-d[1]*u[0]]; r2 = r if r2 is None else r2
    ring = lambda c, q: [tuple(c[i]+(u[i]*math.cos(t)+w[i]*math.sin(t))*q for i in range(3)) for t in (math.tau*(j+.5)/n for j in range(n))]; p, q = ring(a, r), ring(b, max(r2, .001))
    for j in range(n): m.poly([p[j], p[(j+1) % n], q[(j+1) % n], q[j]], mat, tex)
    if r > .03: m.poly(p, mat, tex)
    if r2 > .03: m.poly(q, mat, tex)
    return m
def prism(m, low, high, z0, z1, mat, tex=None, top=None):
    """A solid between two outlines with the same number of corners."""
    n = len(low)
    for i in range(n): k = (i+1) % n; m.poly([(*low[i], z0), (*low[k], z0), (*high[k], z1), (*high[i], z1)], mat, tex)
    m.poly([(*p, z1) for p in high], top or mat, tex); return m
def rect(x0, x1, w): return [(x0, -w), (x1, -w), (x1, w), (x0, w)]
def gable(m, w, d, h, up, mat, tex='tiles', over=.6, wall='wall', sweep=0):
    for s in (1, -1):
        if sweep: m.poly([(-w-over, s*(d+over), h-.2), (w+over, s*(d+over), h-.2), (w+over*.6, s*d*.45, h+up*.42), (-w-over*.6, s*d*.45, h+up*.42)], mat, tex); m.poly([(-w-over*.6, s*d*.45, h+up*.42), (w+over*.6, s*d*.45, h+up*.42), (w+over, 0, h+up), (-w-over, 0, h+up)], mat, tex)
        else: m.poly([(-w-over, s*(d+over), h-.3), (w+over, s*(d+over), h-.3), (w+over, 0, h+up), (-w-over, 0, h+up)], mat, tex)
        m.poly([(s*w, -d, h), (s*w, d, h), (s*w, 0, h+up*.96)], wall)
    return m
def house():
    """Two floors under red tiles, with a porch and a water tank."""
    m = Model(); m.box((-6, -4.5, 0), (6, 4.5, 6.2), 'wall', 'win'); gable(m, 6, 4.5, 6.2, 2.8, 'tile'); m.box((-6, 4.5, 0), (2, 6.6, 3), 'pink', 'shop'); m.box((-6.2, 4.4, 3), (2.2, 6.8, 3.25), 'conc'); m.box((7.4, -4, 0), (11, 3, 2.8), 'conc', 'conc'); m.box((7.2, -4.2, 2.8), (11.2, 3.2, 3), 'sheet', 'rib'); return m
def flat():
    """A row of shops with flats above: four floors, tanks and huts on the roof."""
    m = Model()
    for k, (h, c) in enumerate(((12.6, 'wall'), (9.6, 'pink'), (15.6, 'mint2'))):
        x = -10+k*6.8; m.box((x, -6, 0), (x+6.6, 6, h), c, 'win', 'conc'); m.box((x, 6, 0), (x+6.6, 7.6, 3.3), c, 'shop'); m.box((x+.3, 6.05, 3.4), (x+1.1, 7.2, 7.5), ('red', 'sail', 'gold')[k], 'sign'); m.box((x+.2, -5.8, h), (x+3, -2, h+2.5), 'conc', 'conc'); cyl(m, (x+4.8, -3, h+.5), (x+4.8, -3, h+2.2), .8, 'white', n=8); m.box((x, 5.7, h), (x+6.6, 6, h+1), c)
    return m
def shed():
    m = Model(); m.box((-10, -7, 0), (10, 7, 5.5), 'sheet', 'rib'); gable(m, 10, 7, 5.5, 2, 'haze', 'rib', .4, 'sheet'); m.box((-3, 6.9, 0), (3, 7.1, 4.4), 'haze', 'rib'); m.box((10, -3, 0), (13, 3, 3), 'conc', 'conc'); [cyl(m, (x, 0, 7), (x, 0, 8.3), .7, 'haze', n=6) for x in (-5, 5)]; return m
def flats():
    m = Model(); h = 27; m.box((-9, -7, 0), (9, 7, h), 'wall', 'balcony', 'conc'); m.box((-9.6, -7.6, 0), (9.6, 7.6, 3.6), 'pink', 'shop'); m.box((-3, -4, h), (4, 3, h+3), 'conc', 'conc'); [cyl(m, (x, 4.5, h), (x, 4.5, h+2), 1, 'white', n=8) for x in (-6, -3)]; m.box((-9, 6.6, h), (9, 7, h+1), 'wall'); return m
def farm():
    """The old farmhouse with three wings round a yard."""
    m = Model(); s = Model(); s.box((-9, -3, 0), (9, 3, 3.6), 'tile', 'brick'); gable(s, 9, 3, 3.6, 2.2, 'tile', wall='tile', sweep=1); m.p += [q for q in s.p]
    for k in (1, -1): m.box((k*9-2.4, 3.4, 0), (k*9+2.4, 14, 3), 'wall', 'win'); [m.poly([(k*9+e*3, 3, 2.8), (k*9+e*3, 14.5, 2.8), (k*9, 14.5, 4.6), (k*9, 3, 4.6)], 'tile', 'tiles') for e in (1, -1)]; m.poly([(k*9-2.4, 14, 3), (k*9+2.4, 14, 3), (k*9, 14, 4.5)], 'wall')
    m.box((-6.4, 3, 0), (6.4, 14, .15), 'conc', 'conc'); return m
def temple():
    m = Model(); m.box((-10, -8, 0), (10, 10, 1), 'conc', 'conc'); m.box((-8, -6, 1), (8, 5, 5.4), 'red', 'brick'); [cyl(m, (x, 8, 1), (x, 8, 5.2), .42, 'red', n=8) for x in (-7.5, -2.8, 2.8, 7.5)]; gable(m, 8.6, 8.6, 5.4, 3.2, 'gold', wall='red', over=1.2, sweep=1); m.box((-4.5, -3, 8), (4.5, 3, 10), 'red', 'brick'); gable(m, 4.8, 3.6, 10, 2.6, 'gold', wall='red', over=1, sweep=1)
    for k in (1, -1): m.poly([(k*9, 0, 8.4), (k*11.4, 0, 10.6), (k*10, 0, 8.4)], 'mint2'); m.poly([(k*5.2, 0, 12.4), (k*7, 0, 14.2), (k*6, 0, 12.4)], 'mint2')
    return m
def block():
    m = Model(); m.box((-10, -10, 0), (10, 10, 5), 'conc', 'shop'); m.box((-9, -9, 5), (9, 9, 60), 'wall', 'tower', 'conc'); m.box((-9.2, -3, 5), (9.2, 3, 61.5), 'pink', 'balcony'); m.box((-4, -4, 60), (4, 4, 65), 'conc', 'conc'); [cyl(m, (x, 6.4, 60), (x, 6.4, 62.4), 1.2, 'white', n=8) for x in (-6, -2, 2)]; cyl(m, (0, 0, 65), (0, 0, 74), .16, 'red', n=4); return m
def spire():                                   # the Shin Kong tower, the tallest in Taipei in 1998
    m = Model(); m.box((-26, -26, 0), (26, 26, 40), 'pink', 'tower', 'conc'); m.box((-17, -17, 40), (17, 17, 200), 'pink', 'tower'); m.box((-17.5, -6, 40), (17.5, 6, 196), 'wall', 'tower'); m.box((-6, -17.5, 40), (6, 17.5, 196), 'wall', 'tower'); b = [(-17, -17, 200), (17, -17, 200), (17, 17, 200), (-17, 17, 200)]
    for k in range(4): m.poly([b[k], b[(k+1) % 4], (0, 0, 236)], 'glass', 'panel')
    return cyl(m, (0, 0, 234), (0, 0, 248), .8, 'white', n=6)
def crown(m, c, r, mat, squash=.85, n=7):
    """A lump of leaves; ground forces will hide behind it."""
    q = [(-.55, .72), (.15, 1.), (.72, .62)]; ring = [[(c[0]+math.cos(math.tau*(i+k*.5)/n)*r*w, c[1]+math.sin(math.tau*(i+k*.5)/n)*r*w, c[2]+z*r*squash) for i in range(n)] for k, (z, w) in enumerate(q)]; tip = (c[0], c[1], c[2]+r*squash)
    for a, b in zip(ring, ring[1:]): [m.p.append(('t', [a[i], a[(i+1) % n], b[(i+1) % n], b[i]], mat, c)) for i in range(n)]
    [m.p.append(('t', [ring[2][i], ring[2][(i+1) % n], tip], mat, c)) for i in range(n)]; return m
def oak(): m = Model(); cyl(m, (0, 0, 0), (0, 0, 4), .3, 'bark', n=5, r2=.2); crown(m, (0, 0, 5.2), 3.2, 'leaf'); crown(m, (1.6, 1, 7), 2.2, 'leaf2'); return crown(m, (-1.5, -.6, 6.6), 2.2, 'leaf')
def camphor(): m = Model(); cyl(m, (0, 0, 0), (0, 0, 5), .35, 'bark', n=5, r2=.2); crown(m, (0, 0, 6.4), 3.4, 'leaf2', 1.05); return crown(m, (.4, .3, 9.4), 2.2, 'leaf2', 1.)
def bamboo():
    m = Model(); [crown(m, (x, y, z), r, 'leaf2', 1.7, 5) for x, y, z, r in ((0, 0, 4.6, 1.9), (1.9, .8, 3.8, 1.5), (-1.7, 1, 4, 1.6), (.3, -1.7, 3.6, 1.5))]; return m
def palm():
    m = Model(); cyl(m, (0, 0, 0), (.3, 0, 9), .2, 'bark', n=5, r2=.12)
    for i in range(7): t = math.tau*i/7; c, s = math.cos(t), math.sin(t); a = (.3, 0, 9); b = (.3+c*1.8, s*1.8, 9.8); d = (.3+c*3.3, s*3.3, 8.3); w = (-s*.45, c*.45); [m.poly([(p[0]-w[0]*k0, p[1]-w[1]*k0, p[2]), (p[0]+w[0]*k0, p[1]+w[1]*k0, p[2]), (q[0]+w[0]*k1, q[1]+w[1]*k1, q[2]), (q[0]-w[0]*k1, q[1]-w[1]*k1, q[2])], 'leaf2') for p, q, k0, k1 in ((a, b, .4, 1), (b, d, 1, .15))]
    return m
def bush(): return crown(Model(), (0, 0, .7), 1.4, 'leaf', .8, 6)
def hangar():
    m = Model(); a = [math.pi*i/12 for i in range(13)]; q = lambda x, t, k=1: (x, 13*k*math.cos(t), 9*k*math.sin(t)); [m.poly([q(-15, t), q(15, t), q(15, u), q(-15, u)], 'olive', 'rib') for t, u in zip(a, a[1:])]
    [m.poly([q(x, t) for t in a[::2]], 'conc', 'conc') for x in (-15, 15)]; [m.poly([q(x, t, 1.04) for t in (a[i], a[i+1])]+[q(x, t, .94) for t in (a[i+1], a[i])], 'olive') for i in range(12) for x in (-15.05, 15.05)]; m.box((-15.3, -8.5, 0), (-15.1, 8.5, 6.6), 'black'); m.box((-15.5, -8.5, 0), (-15.3, -4.6, 6.6), 'haze', 'rib'); m.box((-15.5, 4.6, 0), (-15.3, 8.5, 6.6), 'haze', 'rib'); m.box((-4, 13, 0), (6, 17, 3.2), 'conc', 'win'); return m
def shelter():
    """A hardened shelter for one fighter, earth-coloured, with its doors open."""
    m = Model(); a = [math.pi*i/10 for i in range(11)]; q = lambda x, t, k=1: (x, 11*k*math.cos(t), 8.5*k*math.sin(t)**.8); [m.poly([q(-13, t), q(13, t), q(13, u), q(-13, u)], 'olive', 'camo') for t, u in zip(a, a[1:])]; m.poly([q(13, t) for t in a[::2]], 'conc', 'conc'); [m.poly([q(-13, a[i]), q(-13, a[i+1]), q(-13, a[i+1], .8), q(-13, a[i], .8)], 'conc', 'conc') for i in range(10)]; m.poly([q(-12.6, t, .81) for t in a[::2]], 'black'); [m.box((-14, s*13-2.6, 0), (-13.2, s*13+2.6, 6.4), 'conc', 'conc') for s in (1, -1)]; return m
def crater():
    """A bomb crater in a runway: scorched concrete, a broken rim of thrown-up earth, and a dark hole."""
    m = Model(); q = lambda i, r, z: (r*math.cos(i*math.pi/6)*(1+.12*math.sin(i*2.7)), r*math.sin(i*math.pi/6)*(1+.12*math.cos(i*1.9)), z); ring = range(12)
    m.poly([q(i, 8.6, .06) for i in ring], 'conc', 'conc'); m.poly([q(i, 4.6, .16) for i in ring], 'black')
    [m.poly([q(i, 7.4, .08), q(i+1, 7.4, .08), q(i+1, 5.6, .75+.25*math.sin(i*3)), q(i, 5.6, .75+.25*math.sin(i*3-3))], 'bark') for i in ring]; [m.poly([q(i, 5.6, .75+.25*math.sin(i*3-3)), q(i+1, 5.6, .75+.25*math.sin(i*3)), q(i+1, 4.2, .18), q(i, 4.2, .18)], 'rust') for i in ring]
    for a, r, s in ((.4, 9.6, .5), (2.1, 10.4, .4), (3.3, 9, .6), (4.6, 11, .35), (5.6, 9.8, .5)): m.box((r*math.cos(a)-s, r*math.sin(a)-s*.7, 0), (r*math.cos(a)+s, r*math.sin(a)+s*.7, s), 'conc', 'conc')
    return m
def tower():
    m = Model(); m.box((-4, -4, 0), (4, 4, 17), 'wall', 'win'); m.box((-5, -5, 17), (5, 5, 17.8), 'conc'); prism(m, rect(-4.6, 4.6, 4.6), rect(-5.6, 5.6, 5.6), 17.8, 21.4, 'glass', 'panes'); m.box((-6, -6, 21.4), (6, 6, 22.1), 'conc'); m.box((4, -9, 0), (18, 9, 7), 'wall', 'win', 'conc'); cyl(m, (0, 0, 22), (0, 0, 29), .14, 'red', n=4); cyl(m, (2.6, 2, 22.1), (2.6, 2, 23.6), .8, 'white', n=8); m.box((-1.6, -2.2, 22.1), (1.2, .4, 23.4), 'conc'); return m
def tankfarm():
    m = Model(); cyl(m, (0, 0, 0), (0, 0, 9), 9, 'white', 'drum', 20); cyl(m, (0, 0, 9), (0, 0, 10), 9, 'white', 'conc', 20, 1); [m.box((x, y, 0), (x2, y2, 1.5), 'conc', 'conc') for x, y, x2, y2 in ((-14, -14, 14, -13.4), (-14, 13.4, 14, 14), (-14, -14, -13.4, 14), (13.4, -14, 14, 14))]; m.box((8.8, -.6, 0), (9.6, .6, 9.6), 'haze'); return m
def wheel(m, x, y, r, w=.32): cyl(m, (x, y-w/2, r), (x, y+w/2, r), r, 'black', n=10); e = (w/2+.02)*(1 if y > 0 else -1); return cyl(m, (x, y+e*.9, r), (x, y+e*1.05, r), r*.5, 'olive', n=8)
def tracks(m, x0, x1, y, w, h, n, mat):
    """A track with its road wheels, both sides."""
    for s in (1, -1):
        a, b = sorted((s*y-w/2, s*y+w/2)); c = h/2; prof = [(x0+c*.4, 0), (x1-c*.9, 0), (x1, c*1.1), (x1-c*.3, h), (x0+c*.3, h), (x0, c)]
        for i in range(6): p, q = prof[i], prof[(i+1) % 6]; m.poly([(p[0], a, p[1]), (q[0], a, q[1]), (q[0], b, q[1]), (p[0], b, p[1])], 'black', 'track')
        for o in (a, b): m.poly([(p[0], o, p[1]) for p in prof], 'black')
        o = b if s > 0 else a
        for i in range(n): x = x0+h*.75+(x1-x0-h*1.5)*i/(n-1); cyl(m, (x, o, h*.42), (x, o+s*.06, h*.42), h*.40, mat, n=9); cyl(m, (x, o+s*.06, h*.42), (x, o+s*.09, h*.42), h*.14, 'black', n=6)
def tank_b():
    """The defenders' M48H: a rounded cast turret, tall, dark green with brown."""
    m = Model(); tracks(m, -3.35, 3.4, 1.45, .62, 1.15, 6, 'olive'); prism(m, rect(-3.2, 2.9, 1.2), rect(-3.2, 2.1, 1.2), .6, 1.55, 'olive', 'camo'); m.poly([(2.9, -1.2, .6), (3.35, -1.2, .95), (3.35, 1.2, .95), (2.9, 1.2, .6)], 'olive'); m.poly([(3.35, -1.2, .95), (3.35, 1.2, .95), (2.1, 1.2, 1.55), (2.1, -1.2, 1.55)], 'olive', 'camo')
    [m.box((-3.3, s*1.48-.36, 1.16), (3.1, s*1.48+.36, 1.3), 'olive', 'camo') for s in (1, -1)]; [m.box((x, s*1.5-.26, 1.3), (x+1.3, s*1.5+.26, 1.62), 'olive') for x in (-2.6, -.9, .8) for s in (1, -1)]
    low = [(-1.7, -.9), (-.8, -1.4), (.7, -1.35), (1.5, -.7), (1.5, .7), (.7, 1.35), (-.8, 1.4), (-1.7, .9)]; prism(m, low, [(x*.72-.05, y*.72) for x, y in low], 1.6, 2.55, 'olive', 'camo'); m.box((-2.3, -.9, 1.75), (-1.5, .9, 2.2), 'olive', 'rib')
    cyl(m, (1.3, 0, 2.0), (2.0, 0, 2.02), .3, 'olive', n=8); cyl(m, (2, 0, 2.02), (5.4, 0, 2.08), .1, 'olive', n=8); cyl(m, (3.6, 0, 2.05), (4.2, 0, 2.06), .16, 'olive', n=8); cyl(m, (5.4, 0, 2.08), (5.65, 0, 2.08), .17, 'black', n=8); cyl(m, (-.2, -.5, 2.5), (-.2, -.5, 2.95), .42, 'olive', n=8); cyl(m, (.1, -.5, 2.8), (1.1, -.5, 2.85), .06, 'black', n=5); cyl(m, (-.2, .5, 2.5), (-.2, .5, 2.64), .36, 'olive', n=8); cyl(m, (-1.4, .7, 2.2), (-1.7, .7, 4.6), .035, 'black', n=3); m.box((-3.45, -.9, .9), (-3.2, .9, 1.4), 'black', 'rib'); return m
def tank_r():
    """The landing force's Type 63: a boat-shaped hull that swims, a dome turret, light sandy green, a red star."""
    m = Model(); tracks(m, -3.3, 3.2, 1.35, .5, 1.05, 6, 'khaki'); prism(m, rect(-3.7, 2.7, 1.1), rect(-3.6, 3.0, 1.6), .5, 1.2, 'khaki', 'camo'); prism(m, rect(-3.6, 3.9, 1.6), rect(-3.6, 2.6, 1.6), 1.2, 1.75, 'khaki', 'camo'); m.poly([(2.7, -1.1, .5), (3.9, -1.6, 1.2), (3.9, 1.6, 1.2), (2.7, 1.1, .5)], 'khaki')
    [cyl(m, (-3.75, s*.95, .95), (-3.5, s*.95, .95), .34, 'black', n=9) for s in (1, -1)]; m.box((3.0, -1.4, 1.65), (3.15, 1.4, 2.0), 'khaki'); [m.box((x, s*1.42-.18, 1.75), (x+1.4, s*1.42+.18, 2.0), 'khaki') for x in (-3.0, -1.2) for s in (1, -1)]; m.box((-3.3, -.9, 1.75), (-1.9, .9, 1.9), 'khaki', 'rib')
    ring = [(math.cos(math.tau*i/10), math.sin(math.tau*i/10)) for i in range(10)]; prism(m, [(x*1.35, y*1.25) for x, y in ring], [(x*1.1, y*1.0) for x, y in ring], 1.75, 2.25, 'khaki', 'camo'); prism(m, [(x*1.1, y*1.0) for x, y in ring], [(x*.55, y*.5) for x, y in ring], 2.25, 2.6, 'khaki', 'camo')
    cyl(m, (1.1, 0, 2.1), (1.7, 0, 2.12), .24, 'khaki', n=8); cyl(m, (1.7, 0, 2.12), (4.6, 0, 2.2), .09, 'khaki', n=8); cyl(m, (3.5, 0, 2.17), (4, 0, 2.18), .15, 'khaki', n=8); cyl(m, (-.4, -.45, 2.45), (-.4, -.45, 2.72), .34, 'khaki', n=8); cyl(m, (-.4, .45, 2.45), (-.4, .45, 2.8), .34, 'khaki', n=8); cyl(m, (-.2, .45, 2.9), (.9, .45, 2.95), .06, 'black', n=5); cyl(m, (-1, .8, 2.2), (-1.3, .8, 4.4), .035, 'black', n=3)
    for s in (1, -1): star(m, (-.1, s*1.21, 2.02), .22, s)
    return m
def star(m, c, r, s, mat='red'):
    p = [(c[0]+math.sin(math.tau*i/10)*(r if i % 2 == 0 else r*.4), c[1]+s*.05, c[2]+math.cos(math.tau*i/10)*(r if i % 2 == 0 else r*.4)) for i in range(10)]; [m.poly([c[:1]+(c[1]+s*.05,)+c[2:], p[i], p[(i+1) % 10]], mat) for i in range(10)]
def cab(m, x0, x1, w, mat, hood):
    """A truck's front end: cab with windows, and an engine in front if it has a hood."""
    m.box((x0, -w, .9), (x1, w, 1.9), mat, 'door'); prism(m, rect(x0, x1, w), rect(x0+.05, x1-.35, w*.92), 1.9, 2.7, 'glass', 'panes'); m.box((x0, -w*.94, 2.68), (x1-.32, w*.94, 2.8), mat)
    if hood: m.box((x1, -w*.62, .95), (x1+1.5, w*.62, 1.85), mat, 'rib'); [m.box((x1, s*w*.8-.24, 1.0), (x1+1.4, s*w*.8+.24, 1.25), mat) for s in (1, -1)]
    f = x1+(1.5 if hood else 0); m.box((f, -w, .6), (f+.15, w, .85), 'black'); [cyl(m, (f, s*w*.72, 1.2), (f+.1, s*w*.72, 1.2), .14, 'white', n=7) for s in (1, -1)]
def truck_b():
    m = Model(); [wheel(m, x, s*1.05, .52) for x in (-2.7, -1.5, 3) for s in (1, -1)]; m.box((-3.6, -.5, .7), (4, .5, .95), 'black'); cab(m, .7, 2.2, 1.1, 'olive', True); m.box((-3.7, -1.2, 1.0), (.4, 1.2, 1.7), 'olive', 'board'); a = [math.pi*i/6 for i in range(7)]; [m.poly([(-3.7, 1.2*math.cos(t), 1.9+1.1*math.sin(t)), (.4, 1.2*math.cos(t), 1.9+1.1*math.sin(t)), (.4, 1.2*math.cos(u), 1.9+1.1*math.sin(u)), (-3.7, 1.2*math.cos(u), 1.9+1.1*math.sin(u))], 'olive', 'cloth') for t, u in zip(a, a[1:])]; [m.poly([(x, 1.2*math.cos(t), 1.9+1.1*math.sin(t)) for t in a], 'olive') for x in (-3.7, .4)]; [m.box((-3.7, s*1.2-.02, 1.7), (.4, s*1.2+.02, 1.92), 'olive', 'cloth') for s in (1, -1)]; return m
def truck_r():
    m = Model(); [wheel(m, x, s*1.05, .55) for x in (-2.4, -1.1, 2.6) for s in (1, -1)]; m.box((-3.4, -.5, .7), (3.4, .5, .95), 'black'); cab(m, 1.8, 3.5, 1.15, 'khaki', False); m.box((-3.6, -1.22, 1.0), (1.4, 1.22, 1.75), 'khaki', 'board'); m.box((-3.6, -1.2, 1.75), (1.4, 1.2, 2.9), 'khaki', 'cloth'); prism(m, rect(-3.6, 1.4, 1.2), rect(-3.6, 1.4, .7), 2.9, 3.15, 'khaki', 'cloth'); star(m, (2.5, 1.17, 1.4), .24, 1); star(m, (2.5, -1.17, 1.4), .24, -1); return m
def sa8():
    """Six wheels, a turning head with a dish, and three missile boxes each side."""
    m = Model(); [wheel(m, x, s*1.25, .62, .4) for x in (-3, 0, 3) for s in (1, -1)]; prism(m, [(-4.5, -1.1), (3.9, -1.1), (3.9, 1.1), (-4.5, 1.1)], [(-4.5, -1.4), (4.6, -1.4), (4.6, 1.4), (-4.5, 1.4)], .8, 1.6, 'khaki', 'camo'); prism(m, [(-4.5, -1.4), (4.6, -1.4), (4.6, 1.4), (-4.5, 1.4)], [(-4.4, -1.3), (3.5, -1.3), (3.5, 1.3), (-4.4, 1.3)], 1.6, 2.4, 'khaki', 'camo'); m.poly([(4.45, -1.1, 1.85), (4.45, 1.1, 1.85), (3.75, 1.1, 2.36), (3.75, -1.1, 2.36)], 'glass', 'panes')
    m.box((-2, -.9, 2.4), (.8, .9, 3.5), 'khaki', 'panel'); cyl(m, (.8, 0, 3.0), (1.05, 0, 3.0), .75, 'white', n=12, r2=.9); [cyl(m, (.8, s*.9, 2.75), (.95, s*.9, 2.75), .28, 'white', n=8) for s in (1, -1)]; cyl(m, (-1.2, 0, 3.5), (-1.2, 0, 4.0), .2, 'khaki', n=6); m.box((-1.3, -1.3, 3.9), (-1.05, 1.3, 4.7), 'haze', 'rib')
    [m.box((-2.8, s*(1.25+k*.52)-.24, 3.0), (.9, s*(1.25+k*.52)+.24, 3.55), 'khaki', 'panel') for s in (1, -1) for k in range(3)]; star(m, (-3.4, 1.38, 1.95), .3, 1); star(m, (-3.4, -1.38, 1.95), .3, -1); return m
def hawk():
    """Three white missiles on a turning launcher, its radar beside it, behind sandbags."""
    m = Model(); m.box((-1.4, -1.2, .3), (1.4, 1.2, .8), 'olive', 'panel'); [wheel(m, 0, s*1.5, .45) for s in (1, -1)]; [cyl(m, (0, 0, .3), (math.cos(t)*2.6, math.sin(t)*2.6, .1), .1, 'olive', n=5) for t in (.8, 2.4, 3.9, 5.5)]; cyl(m, (0, 0, .8), (0, 0, 1.5), .5, 'olive', n=8)
    up = .42; f = lambda x, z: (x*math.cos(up)-z*math.sin(up), x*math.sin(up)+z*math.cos(up)+1.7)
    for y in (-1.05, 0, 1.05):
        P = lambda x, z=0.: (f(x, z)[0], y, f(x, z)[1]); cyl(m, P(-2.3), P(2.1), .19, 'white', n=8); cyl(m, P(2.1), P(2.9), .19, 'red', n=8, r2=.01); [m.poly([P(-2.3, k*.15), P(-1, k*.15), P(-1.9, k*.62), P(-2.3, k*.62)], 'white') for k in (1, -1)]; [m.poly([(P(-2.3)[0], y+k*.15, P(-2.3)[2]), (P(-1)[0], y+k*.15, P(-1)[2]), (P(-1.9)[0], y+k*.48, P(-1.9)[2]), (P(-2.3)[0], y+k*.48, P(-2.3)[2])], 'white') for k in (1, -1)]; cyl(m, P(-2, -.3), P(1.4, -.3), .07, 'olive', n=4)
    m.box((-6.5, -1.1, .5), (-4, 1.1, 1.6), 'olive', 'panel'); [wheel(m, -5.2, s*1.25, .45) for s in (1, -1)]; [cyl(m, (-4.6, s*.75, 2.3), (-4.4, s*.75, 2.3), .6, 'haze', n=10, r2=.7) for s in (1, -1)]; [m.box((math.cos(t)*4-.8, math.sin(t)*4-.8, 0), (math.cos(t)*4+.8, math.sin(t)*4+.8, 1.0), 'khaki', 'bags') for t in (0, .7, -.7, 1.45, -1.45)]; return m
def wreck():
    m = Model(); tracks(m, -3.3, 3.2, 1.35, .5, .8, 6, 'rust'); prism(m, rect(-3.2, 2.9, 1.2), rect(-3.2, 2.1, 1.1), .3, 1.3, 'rust', 'camo'); low = [(-1.5, -.9), (.7, -1.2), (1.4, 0), (.7, 1.2), (-1.5, .9)]; prism(m, [(x+.5, y+.7) for x, y in low], [(x*.7+.5, y*.7+.9) for x, y in low], 1.3, 2.0, 'rust', 'camo'); return cyl(m, (1.6, .8, 1.6), (4.4, 1.6, .5), .1, 'rust', n=6)
def hullform(m, l, w, h, mat='haze', flare=1.25, draft=1.6, stern=.86, tex='plate'):
    """A ship's hull with a raked, flared bow; gives the deck's height at the bow."""
    k = l/2; st = [(-k, stern), (-k*.6, 1.), (k*.2, 1.), (k*.55, .78), (k*.8, .42), (k, .02)]; sheer = lambda x: h*(1+max(0, x/k-.1)**2*.55)
    for lo, hi, c in ((0, 1, mat), (-1, 0, 'hull')):
        for s in (1, -1):
            def at(i, top): x, b = st[i]; z = (sheer(x) if hi else .7) if top else (.7 if hi else -draft); b = b*w*(1 if top and hi else .9 if top or hi else .7)/(1 if i < 3 or not (top and hi) else 1/min(1.15, flare)); return (x-(0 if top and hi else (.055*l if i == 5 else .02*l if i == 4 else 0)), s*b, z)
            for i in range(5): m.poly([at(i, 0), at(i+1, 0), at(i+1, 1), at(i, 1)], c, tex if hi else None)
        z0, z1 = (.7, h) if hi else (-draft, .7); m.poly([(-k, -w*stern*(.9 if hi else .7), z0), (-k, w*stern*(.9 if hi else .7), z0), (-k, w*stern, z1), (-k, -w*stern, z1)], c)
    for i in range(5): (x0, b0), (x1, b1) = st[i], st[i+1]; m.poly([(x0, -b0*w, sheer(x0)), (x1, -b1*w, sheer(x1)), (x1, b1*w, sheer(x1)), (x0, b0*w, sheer(x0))], 'conc', 'deck')
    return sheer
def mast(m, x, z, h, w=1.4, mat='haze'):
    [cyl(m, (x+a*w, b*w, z), (x+a*w*.25, b*w*.25, z+h), .14, mat, n=4) for a in (1, -1) for b in (1, -1)]; [m.box((x-w*(1-.7*t), -w*(1-.7*t), z+h*t), (x+w*(1-.7*t), w*(1-.7*t), z+h*t+.25), mat) for t in (.35, .65, 1)]; m.box((x-.3, -3, z+h*.75), (x+.1, 3, z+h*.75+.9), 'black', 'rib'); cyl(m, (x, 0, z+h), (x, 0, z+h+5), .1, mat, n=4)
def gun(m, x, z, s, mat, back=False, n=2):
    d = -1 if back else 1; prism(m, rect(x-1.5*s, x+1.6*s, 1.35*s), rect(x-1.3*s, x+.7*s, 1.05*s) if d > 0 else rect(x-.7*s, x+1.3*s, 1.05*s), z, z+1.9*s, mat, 'panel'); [cyl(m, (x+d*s, y, z+1.1*s), (x+d*4.6*s, y, z+1.6*s), .11*s, 'black', n=6) for y in ((-.45*s, .45*s) if n == 2 else (0,))]
def destroyer():
    """The Luda class: two funnels, missile boxes in threes, twin gun turrets fore and aft."""
    m = Model(); s = hullform(m, 132, 6.4, 5); gun(m, 45, s(45), 1.7, 'haze'); m.box((17, -5, 5), (36, 5, 8), 'haze', 'ports'); gun(m, 32, 8, 1, 'haze'); m.box((17, -4.4, 8), (28, 4.4, 11), 'haze', 'bridge'); m.box((18, -3.4, 11), (25, 3.4, 13), 'haze', 'ports'); mast(m, 20, 13, 14)
    for x in (7, -14): prism(m, rect(x-2.6, x+3, 2.3), rect(x-3.4, x+1.6, 1.9), 5, 13.5, 'haze', 'plate'); m.box((x-3.3, -1.85, 13.5), (x+1.5, 1.85, 14.3), 'black'); m.box((x-5, -4.6, 5), (x+5, 4.6, 7.4), 'haze', 'ports')
    for x in (-3, -24): cyl(m, (x, 0, 5), (x, 0, 7.4), 2, 'haze', n=10); [cyl(m, (x-3.4, y, 8), (x+3.8, y, 9), .95, 'haze', 'panel', 8) for y in (-2.2, 0, 2.2)]
    m.box((-36, -4.4, 5), (-28, 4.4, 8), 'haze', 'ports'); mast(m, -32, 8, 9, 1); gun(m, -41, 8, 1, 'haze', True); m.box((-45, -4, 5), (-36, 4, 8), 'haze', 'ports'); gun(m, -52, 5, 1.7, 'haze', True); [m.box((x-2.6, s*6-.8, 6), (x+2.6, s*6+.8, 7.2), 'white') for x in (0, -20) for s in (1, -1)]; return m
def escort():
    """The Knox class: one gun forward, one tall funnel under the mast, a hangar and a helicopter deck aft."""
    m = Model(); s = hullform(m, 134, 7, 5); gun(m, 47, s(47), 2, 'haze', n=1); m.box((33, -3.6, s(36)), (40, 3.6, s(36)+2.6), 'haze', 'panel'); m.box((8, -6, 5), (30, 6, 9), 'haze', 'ports'); m.box((14, -5.6, 9), (27, 5.6, 12.4), 'haze', 'bridge'); m.box((15, -4.4, 12.4), (24, 4.4, 14.4), 'haze', 'ports'); cyl(m, (19, 0, 14.4), (19, 0, 17), 1.3, 'white', n=10)
    m.box((-26, -5.4, 5), (8, 5.4, 9), 'haze', 'ports'); prism(m, rect(-8, 3, 3.6), rect(-6.5, 1.5, 2.6), 9, 19, 'haze', 'plate'); m.box((-6.4, -2.5, 19), (1.4, 2.5, 20.2), 'black'); cyl(m, (-2.5, 0, 20.2), (-2.5, 0, 31), .3, 'haze', n=6); m.box((-2.8, -3.6, 25), (-2.2, 3.6, 26.6), 'black', 'rib'); m.box((-42, -5.6, 5), (-26, 5.6, 11), 'haze', 'plate'); m.box((-42.1, -4, 5), (-41.9, 4, 9.6), 'black', 'rib'); m.box((-60, -5.8, 5.02), (-43, 5.8, 5.1), 'asphalt', 'pad'); m.box((-65, -2, 5), (-61, 2, 7), 'haze'); [m.box((x-2.6, s*6.2-.8, 9), (x+2.6, s*6.2+.8, 10.2), 'white') for x in (-14,) for s in (1, -1)]; return m
def lst():
    """The Type 072 landing ship: a blunt bow with doors, a long low deck of vehicles, the bridge far aft."""
    m = Model(); hullform(m, 120, 8, 7, flare=1.1, stern=1.); m.box((-46, -7.6, 7), (-16, 7.6, 12), 'haze', 'ports'); m.box((-40, -6.8, 12), (-20, 6.8, 15), 'haze', 'ports'); m.box((-30, -6.4, 15), (-19, 6.4, 18), 'haze', 'bridge'); mast(m, -26, 18, 11); m.box((-41, -3, 15), (-34, 3, 20), 'haze', 'plate'); m.box((-40.6, -2.6, 20), (-34.4, 2.6, 20.8), 'black'); m.box((-58, -6, 7.02), (-47, 6, 7.1), 'asphalt', 'pad'); gun(m, 42, 7.8, .9, 'haze'); m.box((-14, -5, 7.02), (34, 5, 7.12), 'rust', 'board')
    for i in range(5):
        x = -8+i*9; t = truck_r() if i % 2 else tank_r()
        for q in t.p: m.p.append(('p', q[1]+[x, 1.6*(1 if i % 2 else -1), 7.1], *q[2:]))
    return m
def amphib():
    """The Newport class: horns at the bow for the ramp, a block of bridge in the middle, two funnels side by side."""
    m = Model(); hullform(m, 159, 10.5, 8, stern=1.); [cyl(m, (64, s*3.4, 10), (84, s*2.6, 13.4), .7, 'haze', n=6) for s in (1, -1)]; m.box((66, -3, 11.6), (80, 3, 12.1), 'haze', 'rib'); m.box((-18, -10, 8), (22, 10, 13), 'haze', 'ports'); m.box((-10, -9, 13), (20, 9, 17), 'haze', 'ports'); m.box((6, -9.4, 17), (18, 9.4, 20.4), 'haze', 'bridge'); mast(m, 6, 20, 15); [m.box((-12, s*5-1.5, 17), (-5, s*5+1.5, 24-(s > 0)*1.4), 'haze', 'plate') for s in (1, -1)]; [m.box((-11.8, s*5-1.3, 24-(s > 0)*1.4), (-5.2, s*5+1.3, 24.7-(s > 0)*1.4), 'black') for s in (1, -1)]; m.box((-72, -9.4, 8.02), (-30, 9.4, 8.1), 'asphalt', 'pad'); [cyl(m, (0, s*9.6, 13), (-14, s*9.6, 21), .4, 'gold', n=5) for s in (1, -1)]; [m.box((x-3, s*9.6-.9, 14), (x+3, s*9.6+.9, 15.4), 'white') for x in (12,) for s in (1, -1)]; return m
def boat():
    m = Model(); hullform(m, 18, 2.4, 1.6, 'sail', draft=.8, tex='board'); m.box((-6, -1.5, 1.6), (-1, 1.5, 4), 'white', 'bridge'); m.box((-6.3, -1.7, 4), (-.7, 1.7, 4.2), 'red'); cyl(m, (0, 0, 1.6), (0, 0, 7), .1, 'bark', n=4); cyl(m, (0, 0, 6), (6, 0, 3.4), .07, 'bark', n=4); m.box((2, -1, 1.6), (5, 1, 2.3), 'gold', 'board'); return m
def island():
    """The carrier's island: bridges with wrap-round windows, the mast, radars and the ship's number."""
    m = Model(); m.box((-17, -5, 0), (17, 5, 11), 'haze', 'ports'); m.box((-14, -6, 11), (11, 6, 15.5), 'haze', 'bridge'); m.box((-12, -6.4, 15.5), (8, 6.4, 19.5), 'haze', 'bridge'); m.box((-10, -5, 19.5), (4, 5, 23), 'haze', 'ports'); m.box((-12.6, -7, 19.4), (8.6, 7, 19.8), 'conc'); mast(m, -4, 23, 20, 2.2); m.box((-9, -5.4, 35), (2, 5.4, 35.5), 'haze'); prism(m, rect(9, 16, 3.4), rect(8, 13.5, 2.8), 11, 25, 'haze', 'plate'); m.box((8.2, -2.7, 25), (13.4, 2.7, 26), 'black'); m.box((3, -4, 23), (3.6, 4, 28), 'black', 'rib'); cyl(m, (-9, 0, 23), (-9, 0, 26), 1.8, 'white', n=10); [m.box((-4+k*3, s*5.05-.06, 4), (-2.4+k*3, s*5.05+.06, 8), 'white') for k in range(2) for s in (1, -1)]; return m
MODELS = dict(house=house, flat=flat, shed=shed, flats=flats, farm=farm, temple=temple, block=block, spire=spire, oak=oak, camphor=camphor, bamboo=bamboo, palm=palm, bush=bush, hangar=hangar, shelter=shelter, crater=crater, tower=tower, fuel=tankfarm, tank_b=tank_b, tank_r=tank_r, truck_b=truck_b, truck_r=truck_r, sa8=sa8, hawk=hawk, wreck=wreck, destroyer=destroyer, escort=escort, lst=lst, amphib=amphib, boat=boat, island=island)

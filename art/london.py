"""London as it stood in 1940, and Windsor, Hampton Court and Dover Castle: landmarks at their true size, and the blocks, steeples and gasholders of the skyline. Metres. src/london.rs says where each stands; most look along +x, and floors start below the ground because the ground is not level."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from ground import cyl, prism, rect, crown
from f18 import loft
add_ramps(portland=ramp('2f2d2b', '6b675f', '9f998b', 'd2ccbb'), soot=ramp('1f1d1d', '4a4640', '7c7568', 'b4ab98'), gothic=ramp('33291f', '776143', 'ab9163', 'dcc692'), lead=ramp('1c2228', '3d464e', '626d74', '939d9f'), copper=ramp('20382f', '43705c', '74a084', 'b0ceae'), stock=ramp('2c211a', '66503a', '937a58', 'c2a980'), gilt=ramp('5a3c10', 'a8781c', 'dcae38', 'fae486'), steelwork=ramp('171b20', '353e46', '59656e', '8a979e'), courtyard=ramp('2e3033', '5b5c5c', '87857f', 'b2aea2'), lawn=ramp('1f3a2a', '35592f', '5f7f3c', '93a552'), dial=ramp('8e8a78', 'c6c1a8', 'e8e3cc', 'fbf8ea'))
D = -5                                        # how deep walls go into the ground
def box(m, x, y, a, b, z0, z1, mat, tex='win', top=None): m.box((x-a, y-b, z0), (x+a, y+b, z1), mat, tex, top); return m
def slab(m, x, y, a, b, mat='courtyard', z=.9): return box(m, x, y, a, b, D, z, mat, 'conc')
def spike(m, x, y, a, z0, z1, mat='lead', tex='tiles', b=None): b = b or a; prism(m, [(x-a, y-b), (x+a, y-b), (x+a, y+b), (x-a, y+b)], [(x-.1, y-.1), (x+.1, y-.1), (x+.1, y+.1), (x-.1, y+.1)], z0, z1, mat, tex); return m
def roof(m, x, y, a, b, z, up, mat='slate', hip=0.):
    """A pitched roof with its ridge along the longer side; `hip` cuts its ends back."""
    if a >= b: r = [(x-a+hip, y-.15), (x+a-hip, y-.15), (x+a-hip, y+.15), (x-a+hip, y+.15)]
    else: r = [(x-.15, y-b+hip), (x+.15, y-b+hip), (x+.15, y+b-hip), (x-.15, y+b-hip)]
    prism(m, [(x-a, y-b), (x+a, y-b), (x+a, y+b), (x-a, y+b)], r, z, z+up, mat, 'tiles'); return m
def hall(m, x, y, a, b, z, up, mat, tex='win', top='slate', hip=0.): box(m, x, y, a, b, D, z, mat, tex); return roof(m, x, y, a+.4, b+.4, z, up, top, hip)
def ring(x, y, z, r, n=14, k=1.): return [(x+r*math.cos(i*math.tau/n), y+r*k*math.sin(i*math.tau/n), z) for i in range(n)]
def turned(m, x, y, steps, mat, n=14, k=1.): loft(m, [ring(x, y, z, r, n, k) for r, z in steps], mat); return m
def dome(m, x, y, z, r, h, mat='lead', n=14, k=1.): return turned(m, x, y, [(r*math.cos(t), z+h*math.sin(t)) for t in (0, .35, .7, 1.05, 1.35, 1.54)], mat, n, k)
def pillars(m, pts, r, z0, z1, mat): [cyl(m, (x, y, z0), (x, y, z1), r, mat, n=6) for x, y in pts]; return m
def square(x, y, a, b=None): b = a if b is None else b; return [(x+s*a, y+t*b) for s in (1, -1) for t in (1, -1)]
def pinnacles(m, pts, r, z0, z1, mat): [spike(m, x, y, r, z0, z1, mat, 'conc') for x, y in pts]; return m
def pediment(m, x, y, a, b, z, up, mat):
    """The low gable over a row of columns that looks along +x."""
    prism(m, [(x-a, y-b), (x+a, y-b), (x+a, y+b), (x-a, y+b)], [(x-a, y-.2), (x+a, y-.2), (x+a, y+.2), (x-a, y+.2)], z, z+up, mat, 'conc')
def court(m, x, y, a, b, w, h, mat, top='slate', up=3.):
    """Four wings round a yard."""
    for s in (1, -1): hall(m, x+s*(a-w), y, w, b, h, up, mat, top=top, hip=w); hall(m, x, y+s*(b-w), a-2*w, w, h, up, mat, top=top)

# ---- Westminster
def parliament():
    """The Palace of Westminster: +x is north, -y the river. The clock tower stands at the north end, the Victoria Tower at the south-west corner."""
    m = Model(); G = 'gothic'; slab(m, 0, 2, 136, 52); hall(m, 0, -36, 130, 8, 24, 5, G, top='steelwork'); [box(m, x, -36, 7, 10, D, 31, G) and spike(m, x, -36, 7, 31, 42, 'steelwork') for x in (-124, -52, 52, 124)]
    [hall(m, x, -4, 8, 26, 21, 5, G, top='steelwork') for x in (-108, -70, -32, 32, 70, 104)]; hall(m, -4, 18, 118, 8, 22, 5, G, top='steelwork'); hall(m, -62, 0, 22, 10, 29, 5, G, top='steelwork'); hall(m, 60, 0, 20, 9, 28, 5, G, top='steelwork'); hall(m, 62, 38, 36, 11, 15, 13, 'soot', top='steelwork')
    pinnacles(m, [(x, y) for x in range(-117, 125, 13) for y in (-45, -27)]+[(x, 27) for x in range(-110, 114, 14)], 1.1, 24, 33, G)
    box(m, 120, 34, 6.2, 6.2, D, 58, G, 'tower'); box(m, 120, 34, 7, 7, 58, 69, G, 'conc'); [m.poly([(120+u*7.08+v*3.6*math.cos(t), 34+v*7.08+u*3.6*math.cos(t), 63.5+3.6*math.sin(t)) for t in (i*math.tau/16 for i in range(16))], 'dial') for u, v in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    [cyl(m, (120+u*7.2, 34+v*7.2, 63.5), (120+u*7.2+v*a, 34+v*7.2+u*a, 63.5+b), .28, 'cowlblack', n=4) for u, v in ((1, 0), (-1, 0), (0, 1), (0, -1)) for a, b in ((0, 3.2), (1.9, .8))]; pinnacles(m, square(120, 34, 6.6), .9, 69, 76, G); prism(m, [(120+a*7, 34+b*7) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(120+a*4, 34+b*4) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], 69, 77, 'steelwork', 'tiles'); box(m, 120, 34, 3.8, 3.8, 77, 82, 'gilt', 'panes'); spike(m, 120, 34, 4.3, 82, 96, 'steelwork')
    box(m, -118, 40, 11, 11, D, 82, G, 'tower'); [cyl(m, (x, y, D), (x, y, 91), 2.2, G, 'conc', 8) and spike(m, x, y, 2.2, 91, 99, 'steelwork') for x, y in square(-118, 40, 11)]; roof(m, -118, 40, 10, 10, 82, 7, 'steelwork', 9); cyl(m, (-118, 40, 86), (-118, 40, 118), .3, 'steelwork', n=4)
    turned(m, 0, 6, [(9, D), (9, 46), (7, 50), (6.4, 62), (3.4, 68), (.1, 91)], G, 8); [cyl(m, (x, y, D), (x, y, 41), 2.6, G, 'conc', 6) and spike(m, x, y, 2.6, 41, 52, 'steelwork') for x, y in ((-36, 20), (34, 20), (-14, -18), (16, -18))]; return m
def abbey():
    """Westminster Abbey: +x is west, where the two towers are."""
    m = Model(); S = 'portland'; slab(m, 0, 0, 86, 44, 'lawn'); hall(m, 6, 0, 64, 6.5, 31, 9, S); [hall(m, 6, s*12, 62, 5, 15, 3, S) for s in (1, -1)]; hall(m, -18, 0, 7, 32, 31, 9, S); [box(m, 74, s*9, 5.5, 5.5, D, 62, S, 'tower') for s in (1, -1)]; pinnacles(m, [(74+a, s*9+b) for s in (1, -1) for a, b in square(0, 0, 4.8)], 1, 62, 69, S)
    [prism(m, [(x-.8, s*17), (x+.8, s*17), (x+.8, s*20), (x-.8, s*20)], [(x-.8, s*7), (x+.8, s*7), (x+.8, s*7.6), (x-.8, s*7.6)], 13, 28, S) for x in range(-2, 66, 9) for s in (1, -1)]; pinnacles(m, [(x, s*18.5) for x in range(-2, 66, 9) for s in (1, -1)], 1, 13, 25, S); hall(m, -70, 0, 16, 5.5, 25, 4, S, top='lead'); pinnacles(m, [(x, s*6.6) for x in (-84, -76, -68, -60) for s in (1, -1)], 1, 18, 31, S)
    box(m, -18, 0, 7.4, 7.4, 31, 42, S, 'conc'); court(m, 30, -34, 22, 17, 4, 9, S); turned(m, -44, -30, [(9, D), (9, 18), (.2, 34)], 'lead', 8); hall(m, 40, 38, 24, 7, 17, 4, S); box(m, 66, 38, 4, 4, D, 27, S); return m
def buckingham():
    """The palace looks along +x, to the Mall. The memorial stands in the middle of the road round it."""
    m = Model(); S = 'portland'; slab(m, 30, 0, 98, 62); slab(m, 128, 0, 44, 52, 'brickred', 1.1)
    hall(m, 52, 0, 8, 54, 23, 2.4, S, top='lead', hip=5); [hall(m, 0, s*46, 44, 8, 19, 2.4, S, top='lead') for s in (1, -1)]; hall(m, -46, 0, 12, 56, 20, 3, S, top='lead', hip=6); dome(m, -58, 0, 16, 9, 9, 'lead'); cyl(m, (-58, 0, D), (-58, 0, 16), 9, S, 'win', 14)
    for y, w in ((0, 11), (47, 7.5), (-47, 7.5)): box(m, 61.5, y, 1.6, w, D, 7, S, 'conc'); pillars(m, [(62.2, y+w*k) for k in (-.9, -.45, 0, .45, .9)], .8, 7, 19, S); box(m, 61.5, y, 1.8, w+.4, 19, 21.5, S, 'conc'); pediment(m, 61, y, 2.2, w+.4, 21.5, 4.5, S)
    box(m, 60, 0, 2.6, 8, 8.4, 9.4, S, 'conc'); cyl(m, (52, 0, 25), (52, 0, 42), .2, 'white', n=5); m.poly([(52, 0, 41.6), (52, 6, 41.3), (52, 6, 38.2), (52, 0, 38.4)], 'rafred')
    [cyl(m, (102, y, .8), (102, y, 4.4), .7, S, n=5) for y in range(-56, 57, 14)]; [box(m, 102, y, .15, 6.4, .9, 3.6, 'cowlblack', 'panes') for y in range(-49, 50, 14)]
    turned(m, 132, 0, [(15, 0), (15, 2.4), (9, 2.6), (9, 5), (4, 5.4), (3.2, 16), (2.2, 17), (1.2, 21)], S, 12); cyl(m, (132, 0, 21), (132, 0, 25.4), .9, 'gilt', n=6, r2=.4); [m.poly([(132, 0, 22.5), (131, s*3.4, 26), (131.5, s*1.2, 22)], 'gilt') for s in (1, -1)]; [turned(m, 132+a, b, [(7, 0), (7, 1.8)], 'chalkwall', 10) for a, b in ((0, 26), (0, -26))]; return m
def nelson():
    """Trafalgar Square, with the National Gallery behind it: +x looks down Whitehall."""
    m = Model(); S = 'portland'; slab(m, 8, 0, 60, 54); box(m, 34, 0, 6, 6, 0, 11, 'flint', 'conc'); cyl(m, (34, 0, 11), (34, 0, 43), 1.8, S, 'conc', 10, 1.6); box(m, 34, 0, 2.4, 2.4, 43, 46, 'steelwork', 'conc'); cyl(m, (34, 0, 46), (34, 0, 51.6), .9, S, n=6, r2=.5); [box(m, 34+a, b, 3, 1.4, .8, 5.6, 'cowlblack', '') for a, b in square(0, 0, 11, 9)]; [turned(m, 4, s*24, [(10, 0), (10, 1.7)], 'glass', 10) for s in (1, -1)]
    hall(m, -66, 0, 14, 70, 15, 2, S, top='lead', hip=9); box(m, -51, 0, 4, 14, D, 5, S, 'conc'); pillars(m, [(-48.5, y) for y in range(-12, 13, 4)], .9, 5, 16, S); box(m, -51, 0, 4, 14, 16, 18, S, 'conc'); pediment(m, -51, 0, 4, 14, 18, 4, S); cyl(m, (-60, 0, 15), (-60, 0, 22), 6, S, 'win', 12); dome(m, -60, 0, 22, 6.2, 7, 'lead'); [cyl(m, (-55, s*62, 15), (-55, s*62, 20), 3, S, n=8) and dome(m, -55, s*62, 20, 3.2, 4, 'lead', 8) for s in (1, -1)]
    hall(m, -40, 74, 20, 11, 19, 4, S); box(m, -20, 74, 3, 10, D, 19, S, 'conc'); pediment(m, -19, 74, 4, 11, 19, 4, S); box(m, -26, 74, 4.4, 4.4, 19, 38, S, 'tower'); spike(m, -26, 74, 4, 38, 59, S, 'conc'); return m
def countyhall():
    """The seat of the county council, across the river: +x is the river front, hollow in the middle."""
    m = Model(); S = 'portland'; slab(m, 0, 0, 50, 114); [hall(m, 36, s*78, 12, 34, 30, 9, S, top='brickred', hip=7) for s in (1, -1)]; [hall(m, 26, s*27, 9, 18, 30, 9, S, top='brickred') for s in (1, -1)]; hall(m, 14, 0, 11, 12, 31, 9, S, top='brickred', hip=5); pillars(m, [(27+2.5*abs(k)*.7, k*6) for k in range(-6, 7)], 1.2, 8, 24, S); hall(m, -34, 0, 11, 110, 29, 8, S, top='brickred', hip=7); [hall(m, 0, s*86, 24, 9, 28, 8, S, top='brickred') for s in (1, -1)]; turned(m, 14, 0, [(3.4, 38), (3.4, 48), (2.6, 49), (2.2, 55), (.1, 66)], 'copper', 8); return m
def campanile():
    """Westminster Cathedral: red brick with white bands and one slim tower."""
    m = Model(); [box(m, 46, 14, 4.8, 4.8, D if k == 0 else k*8, k*8+8, 'brickred' if k % 2 == 0 else 'chalkwall', 'brick') for k in range(10)]; box(m, 46, 14, 5.2, 5.2, 80, 82, 'chalkwall', 'conc'); dome(m, 46, 14, 82, 4, 5, 'lead', 8); hall(m, 0, 0, 52, 20, 26, 3, 'brickred', 'brick', 'lead'); [dome(m, x, 0, 29, 10, 6, 'lead', 12) for x in (-36, -12, 12, 36)]; box(m, 51, 0, 2, 22, D, 20, 'chalkwall', 'conc'); return m

# ---- the City and the river
def stpauls():
    """Wren's cathedral: +x is the west front, with its two towers."""
    m = Model(); S = 'portland'; slab(m, 0, 0, 90, 52); [hall(m, x, 0, a, 9, 30, 6, S, top='lead') for x, a in ((46, 32), (-52, 28))]; [box(m, x, s*13.5, a, 5.5, D, 31, S) for x, a in ((46, 32), (-52, 28)) for s in (1, -1)]; hall(m, 0, 0, 10, 38, 30, 6, S, top='lead'); [box(m, a, b, 7, 7, D, 31, S) for a, b in square(0, 0, 17)]; [turned(m, 0, s*38, [(8, D), (8, 14), (.4, 19)], S, 12) for s in (1, -1)]; turned(m, -80, 0, [(8, D), (8, 25), (.4, 31)], S, 12)
    turned(m, 0, 0, [(21.5, 28), (21.5, 38), (17, 38.2), (17, 54), (20.5, 54), (20.5, 56.5), (18, 57), (18, 64)], S, 20); pillars(m, [(19.7*math.cos(a), 19.7*math.sin(a)) for a in (i*math.tau/20 for i in range(20))], .9, 38, 54, S); dome(m, 0, 0, 64, 17.6, 22, 'lead', 20); turned(m, 0, 0, [(4.4, 85), (4.4, 87), (3.2, 87.4), (3, 97), (1.8, 98), (1.2, 101), (.9, 103)], S, 10); cyl(m, (0, 0, 102), (0, 0, 105.5), 1.7, 'gilt', n=8, r2=1.5); cyl(m, (0, 0, 105), (0, 0, 111), .35, 'gilt', n=4); box(m, 0, 0, .3, 1.8, 108.2, 108.9, 'gilt', '')
    for s in (1, -1): box(m, 79, s*17.5, 7, 7, D, 34, S); turned(m, 79, s*17.5, [(6.2, 34), (6.2, 46), (5, 46.4), (4.6, 54), (3, 55), (2.6, 59), (.2, 66)], S, 10)
    pillars(m, [(86, y) for y in (-11, -7, -3, 3, 7, 11)], 1, 2, 15, S); box(m, 82, 0, 4, 11.5, 15, 17, S, 'conc'); pillars(m, [(86, y) for y in (-7, -3, 3, 7)], .9, 17, 28, S); box(m, 83, 0, 3.6, 9, 28, 30, S, 'conc'); pediment(m, 83, 0, 3.6, 9, 30, 6, S); box(m, 90, 0, 4, 14, D, 2.4, S, 'conc'); return m
def towerbridge():
    """The road runs along x. In 1940 the ironwork was a dull brown; the blue came in 1977."""
    m = Model(); S, I = 'portland', 'steelwork'; [m.box((a, -9, 7.6), (b, 9, 9.4), 'courtyard', 'conc') for a, b in ((-150, -30.6), (30.6, 150))]; [m.box((a, -7.6, 7.2), (b, 7.6, 9.2), I, 'plate') for a, b in ((-30.6, -.3), (.3, 30.6))]; [m.box((-150, s*8.7-.15, 9.4), (150, s*8.7+.15, 10.8), I, 'panes') for s in (1, -1)]
    for k in (1, -1):
        prism(m, [(k*40-11, -28), (k*40+11, -28), (k*40+11, 28), (k*40-11, 28)], [(k*40-10.4, -26), (k*40+10.4, -26), (k*40+10.4, 26), (k*40-10.4, 26)], D, 8, 'flint', 'conc'); [box(m, k*40, s*8, 8, 2.6, 8, 20, S) for s in (1, -1)]; box(m, k*40, 0, 8, 10.6, 19, 47, S); [cyl(m, (k*40+a, b, 8), (k*40+a, b, 51), 2.1, S, 'conc', 8) and turned(m, k*40+a, b, [(2.4, 51), (.1, 62)], 'slate', 8) for a, b in square(0, 0, 8, 10.6)]; roof(m, k*40, 0, 7.6, 10, 47, 13, 'slate', 8.6); spike(m, k*40, 0, 1.2, 58, 65, 'gilt', '')
        prism(m, [(k*122-5, -14), (k*122+5, -14), (k*122+5, 14), (k*122-5, 14)], [(k*122-4, -13), (k*122+4, -13), (k*122+4, 13), (k*122-4, 13)], D, 7.6, 'flint', 'conc'); [box(m, k*122, s*8.2, 4, 2.4, 7, 22, S) for s in (1, -1)]; box(m, k*122, 0, 4, 10.6, 17, 22, S, 'conc'); roof(m, k*122, 0, 4, 10.6, 22, 6, 'slate', 3)
        for s in (1, -1):
            c = [(k*(48+i*7), 39*(1-i/8)**2+13-2*(i/8)) for i in range(9)]+[(k*(112+i*6), 11+i*4) for i in range(1, 2)]
            for (a, za), (b, zb) in zip(c, c[1:]): cyl(m, (a, s*8.4, za), (b, s*8.4, zb), .55, I, n=4); cyl(m, (b, s*8.4, zb), (b, s*8.4, 9), .16, I, n=4)
    [box(m, 0, s*5, 32, 1.7, 42, 46, I, 'panes') for s in (1, -1)]; return m
def londontower():
    """The Tower of London: the White Tower inside two rings of walls and a dry moat. +x is east, -y the river."""
    m = Model(); S = 'flint'; W = 'chalkwall'; slab(m, 0, 0, 108, 88, 'lawn'); box(m, 0, 0, 18, 16, D, 27, W); [box(m, x, y, 3.4, 3.4, D, 32, W, 'conc') and dome(m, x, y, 32, 3.4, 5, 'lead', 8) for x, y in square(0, 0, 17.4, 15.4)]; roof(m, 0, 0, 16, 14, 27, 3, 'lead', 10)
    for (a, b, h) in ((62, 52, 10), (88, 70, 7)):
        for s in (1, -1): box(m, 0, s*b, a, 1.6, D, h, S, 'bags'); box(m, s*a, 0, 1.6, b, D, h, S, 'bags')
        [cyl(m, (x, y, D), (x, y, h+5), 5, S, 'bags', 9) for x, y in square(0, 0, a, b)+[(0, b), (a, 0), (-a, 0), (-a*.4, -b), (a*.4, -b)]]
    hall(m, 10, 42, 48, 7, 14, 5, 'stock', 'win'); hall(m, -46, 8, 6, 26, 9, 5, 'brickred'); hall(m, 46, -4, 6, 24, 11, 5, 'stock'); [hall(m, -46+i*14, -42, 6, 6, 8, 5, 'chalkwall', 'win', 'brickred') for i in range(4)]; [(cyl(m, (x, y, 0), (x, y, 5), .3, 'bark', n=4), crown(m, (x, y, 7), 3.6, 'leaf')) for x, y in ((-24, -20), (26, -22), (-26, 24), (30, 20))]; return m
def monument(): m = Model(); box(m, 0, 0, 3.4, 3.4, D, 12, 'portland', 'conc'); cyl(m, (0, 0, 12), (0, 0, 50), 2.3, 'portland', 'conc', 10, 2.1); box(m, 0, 0, 3, 3, 50, 51.6, 'portland', 'conc'); cyl(m, (0, 0, 51.6), (0, 0, 56), 1.4, 'portland', n=8); return spike(m, 0, 0, 1.7, 56, 62, 'gilt', '')
def bailey(): m = Model(); hall(m, 0, 0, 38, 26, 22, 4, 'portland', hip=9); turned(m, 0, 0, [(8.4, 24), (8.4, 40), (9, 40.4), (8.6, 43)], 'portland', 14); dome(m, 0, 0, 43, 8.6, 11, 'lead'); turned(m, 0, 0, [(2, 53), (2, 58), (.4, 60)], 'portland', 8); cyl(m, (0, 0, 60), (0, 0, 64), .5, 'gilt', n=5); box(m, 0, 0, .25, 2.3, 62.6, 63.1, 'gilt', ''); return m
def bank():
    """The Bank of England and the Royal Exchange: +x is the portico of the Exchange, over the crossing."""
    m = Model(); S = 'portland'; box(m, -30, 24, 62, 46, D, 14, S, 'conc'); court(m, -30, 24, 46, 32, 9, 34, S); box(m, -30, 24, 14, 14, D, 38, S); hall(m, 10, -46, 46, 17, 20, 4, S, top='lead'); box(m, 58, -46, 4, 15, D, 4, S, 'conc'); pillars(m, [(60.5, -46+y) for y in (-13, -9, -5, -1.5, 1.5, 5, 9, 13)], 1, 4, 17, S); box(m, 58, -46, 4, 15, 17, 20, S, 'conc'); pediment(m, 58, -46, 4, 15, 20, 6, S); turned(m, -34, -46, [(3.6, 20), (3.6, 40), (2.4, 41), (2.2, 48), (.3, 54)], S, 8); return m
def southwark(): m = Model(); hall(m, 0, 0, 42, 7, 17, 6, 'flint'); hall(m, 0, 0, 7, 22, 17, 6, 'flint'); [box(m, 0, s*10, 40, 3.4, D, 10, 'flint') for s in (1, -1)]; box(m, 0, 0, 6, 6, D, 42, 'flint', 'tower'); return pinnacles(m, square(0, 0, 5.4), 1.1, 42, 50, 'flint')
def somerset():
    """Somerset House: -y is the river front on its arches."""
    m = Model(); S = 'portland'; slab(m, 0, 10, 80, 52); box(m, 0, -52, 100, 8, D, 8, S, 'balcony'); hall(m, 0, -44, 98, 8, 25, 3, S, top='lead'); court(m, 0, 14, 48, 50, 7, 23, S, 'lead'); dome(m, 0, -44, 28, 6, 7, 'lead', 10); [box(m, x, -51.6, 9, 1, 8, 25, S, 'conc') for x in (-70, 0, 70)]; return m
def shellmex():
    """Shell Mex House and the Savoy: the largest clock in London, over the Embankment. +x is the river."""
    m = Model(); S = 'portland'; slab(m, 0, 0, 36, 90); box(m, 0, -36, 24, 38, D, 38, S); box(m, 4, -36, 15, 22, 38, 48, S); box(m, 12, -36, 5, 11, 48, 61, S, 'conc'); m.poly([(17.1, -36+6*math.cos(t), 54+6*math.sin(t)) for t in (i*math.tau/16 for i in range(16))], 'dial'); cyl(m, (17.3, -36, 54), (17.3, -36, 59), .35, 'cowlblack', n=4); cyl(m, (17.3, -36, 54), (17.3, -39, 52.4), .35, 'cowlblack', n=4)
    hall(m, 0, 40, 26, 30, 34, 6, 'chalkwall', top='slate', hip=9); [box(m, 24, 40+y, 3, 5, D, 37, 'chalkwall', 'balcony') for y in (-22, 0, 22)]; return m
def arches(w=8., piers=5, S='portland', length=250., deck=9.):
    """A stone bridge with the road along x."""
    m = Model(); L = length/2; m.box((-L, -w, deck-1.2), (L, w, deck), 'courtyard', 'conc'); [m.box((-L, s*w-.4, deck), (L, s*w+.4, deck+1.3), S, 'conc') for s in (1, -1)]; span = length/piers
    for i in range(piers+1): x = -L+i*span; prism(m, [(x-3, -w-3), (x+3, -w-3), (x+3, w+3), (x-3, w+3)], [(x-2.4, -w-.6), (x+2.4, -w-.6), (x+2.4, w+.6), (x-2.4, w+.6)], D, deck-3, S, 'conc')
    for i in range(piers):
        a = -L+i*span+2.4; q = [(a+(span-4.8)*t, 1.4+(deck-3)*math.sqrt(max(0, 1-(2*t-1)**2))) for t in (0, .08, .22, .4, .6, .78, .92, 1)]
        for (x0, z0), (x1, z1) in zip(q, q[1:]): [m.poly([(x0, s*w, z0), (x1, s*w, z1), (x1, s*w, deck), (x0, s*w, deck)], S, 'conc') for s in (1, -1)]; m.poly([(x0, -w, z0), (x1, -w, z1), (x1, w, z1), (x0, w, z0)], S)
    return m
def ironbridge(): return arches(7, 5, 'steelwork', 250, 8.4)
def railbridge():
    """A railway bridge of lattice girders on round piers."""
    m = Model(); m.box((-125, -8, 8), (125, 8, 9), 'cowlblack', 'plate'); [cyl(m, (x, s*6, D), (x, s*6, 8), 2, 'flint', 'conc', 8) for x in (-125, -75, -25, 25, 75, 125) for s in (1, -1)]
    for s in (1, -1): [m.box((-125, s*7.6-.25, z), (125, s*7.6+.25, z+.6), 'steelwork') for z in (8.6, 14)]; [(cyl(m, (x, s*7.6, 9), (x+8, s*7.6, 14.2), .22, 'steelwork', n=4), cyl(m, (x+8, s*7.6, 9), (x, s*7.6, 14.2), .22, 'steelwork', n=4)) for x in range(-125, 124, 10)]
    return m
def chainbridge():
    """The hanging bridges of Chelsea and Hammersmith."""
    m = Model(); m.box((-125, -7, 7), (125, 7, 8.4), 'steelwork', 'plate', 'courtyard')
    for k in (1, -1):
        [box(m, k*62, s*7.4, 2, 1.6, D, 28, 'copper', 'conc') and dome(m, k*62, s*7.4, 28, 2, 3, 'gilt', 6) for s in (1, -1)]; box(m, k*62, 0, 1.6, 7, 23, 26, 'copper', 'conc'); prism(m, rect(k*62-4, k*62+4, 11), rect(k*62-3, k*62+3, 10), D, 7, 'flint', 'conc')
    for s in (1, -1):
        c = [(x, 10+17*(x/62)**2) for x in range(-62, 63, 12)]+[(62, 27)]; e = [[(k*(62+i*12), 27-3.6*i) for i in range(6)] for k in (1, -1)]; [(cyl(m, (a, s*7.4, za), (b, s*7.4, zb), .35, 'copper', n=4), cyl(m, (b, s*7.4, zb), (b, s*7.4, 8), .12, 'copper', n=4)) for l in (c, *e) for (a, za), (b, zb) in zip(l, l[1:])]
    return m

# ---- power, stations, docks
def chimney(m, x, y, z, h, r, mat='chalkwall'): turned(m, x, y, [(r*1.15, z), (r*1.1, z+(h-z)*.12), (r, z+(h-z)*.14), (r*.86, h-2), (r*.95, h-1.6), (r*.95, h)], mat, 12); m.poly(ring(x, y, h, r*.8, 12), 'cowlblack')
def battersea():
    """Battersea Power Station as it stood in 1940: the western half, with two chimneys. +x is north, the river. The other pair came after the war."""
    m = Model(); B = 'brickred'; slab(m, 0, 0, 92, 62); box(m, 0, 22, 78, 13, D, 38, B, 'brick', 'conc'); [box(m, 0, 41-i*.1, 74, 8, D, 28, B, 'win', 'conc') for i in (0,)]; box(m, 0, 4, 78, 6, D, 26, B, 'win', 'slate')
    for k in (1, -1): box(m, k*66, 28, 11, 11, D, 42, B, 'brick'); box(m, k*66, 28, 9.6, 9.6, 42, 47, B, 'conc'); box(m, k*66, 28, 8, 8, 47, 51, B, 'conc'); chimney(m, k*66, 28, 51, 103, 4.6)
    [box(m, 106, y, 3, 1.2, D, 16, 'steelwork', 'panes') and m.box((92, y-.8, 15), (126, y+.8, 17), 'steelwork', 'panes') for y in (-10, 22)]; box(m, 60, -34, 28, 16, D, 5, 'cowlblack', ''); return m
def powerhouse():
    """A river power station of the old kind: a long brick hall with four stacks, as at Lots Road and Bankside."""
    m = Model(); [hall(m, 0, y, 62, 12, 24, 7, 'stock', 'win') for y in (-12, 12)]; [chimney(m, x, -30, D, 78, 3.2, 'stock') for x in (-45, -15, 15, 45)]; box(m, 0, -30, 58, 5, D, 12, 'stock', 'brick'); return m
def gasholder():
    """Two gasholders, one full and one half down in its guide frame."""
    m = Model()
    for x, h in ((-32, 38), (32, 16)): cyl(m, (x, 0, D), (x, 0, h), 26, 'steelwork', 'plate', 18); turned(m, x, 0, [(26, h), (15, h+2.6), (.5, h+3.6)], 'steelwork', 18); p = [(x+28*math.cos(i*math.tau/14), 28*math.sin(i*math.tau/14)) for i in range(14)]; [cyl(m, (*a, D), (*a, 44), .5, 'steelwork', n=4) for a in p]; [cyl(m, (*a, z), (*b, z), .35, 'steelwork', n=4) for a, b in zip(p, p[1:]+p[:1]) for z in (16, 30, 43.6)]
    return m
def shed(front='stock', towers=0):
    """A great station: an arch of glass 200 m long. +x is the front, with its hotel."""
    m = Model(); a = [math.pi*i/10 for i in range(11)]; q = lambda x, t: (x, 36*math.cos(t), 8+22*math.sin(t))
    for i, (t, u) in enumerate(zip(a, a[1:])): m.poly([q(-130, t), q(60, t), q(60, u), q(-130, u)], 'glass' if 2 < i < 7 else 'slate', 'panes' if 2 < i < 7 else 'rib')
    [box(m, -35, s*36.5, 95, 1, D, 9, front, 'win') for s in (1, -1)]; [m.poly([q(x, t) for t in a], 'glass', 'panes') for x in (-130, 60)]; hall(m, 70, 0, 9, 42, 25, 9, front, top='slate', hip=6); [box(m, 74, s*37, 7, 7, D, 32, front) and spike(m, 74, s*37, 7.4, 32, 45, 'slate') for s in (1, -1)]
    [box(m, -132, s*39, 5, 5, D, 36, 'stock', 'brick') and dome(m, -132, s*39, 36, 4.4, 8, 'lead', 8) for s in (1, -1) if towers]; return m
def stpancras():
    """St Pancras: red spires along the Euston Road (+x), and the widest roof of its day."""
    m = shed('brickred'); hall(m, 84, 0, 8, 78, 27, 13, 'brickred', top='slate'); [box(m, 86, y, 7, 7, D, 36, 'brickred') and spike(m, 86, y, 7.6, 36, h, 'slate') for y, h in ((34, 62), (-34, 56), (-72, 58))]; box(m, 88, 80, 6, 6, D, 54, 'brickred', 'tower'); pinnacles(m, square(88, 80, 5.6), 1.4, 54, 64, 'brickred'); box(m, 88, 80, 5, 5, 54, 60, 'brickred', 'conc'); spike(m, 88, 80, 5.6, 60, 82, 'slate'); [m.poly([(88+6.1*u+v*2.6*math.cos(t), 80+6.1*v+u*2.6*math.cos(t), 49+2.6*math.sin(t)) for t in (i*math.tau/12 for i in range(12))], 'dial') for u, v in ((1, 0), (0, -1), (0, 1))]
    pinnacles(m, [(92, y) for y in range(-66, 70, 12)], 1.2, 27, 37, 'brickred'); return m
def docks():
    """Warehouses along a quay, with cranes over a ship's hatch. +y is the water."""
    m = Model(); [hall(m, x, -14, 26, 13, 17, 5, 'stock', 'win', 'slate') for x in (-84, -28, 28, 84)]; box(m, 0, 4, 114, 5, D, 1.2, 'courtyard', 'conc'); [box(m, x, 1, 24, 3, D, 6, 'steelwork', 'rib') for x in (-56, 56)]
    for x in (-90, -50, -8, 34, 76): [cyl(m, (x+a, 6+b, 1), (x+a*.5, 6+b*.5, 12), .3, 'steelwork', n=4) for a, b in square(0, 0, 2.6)]; box(m, x, 6, 2, 2, 12, 15.4, 'steelwork', 'panes'); cyl(m, (x, 7, 15), (x+4, 22, 30), .35, 'steelwork', n=4); cyl(m, (x+4, 22, 30), (x+4, 22, 9), .08, 'cowlblack', n=4)
    return m
def cranewarehouse(): m = Model(); [hall(m, x, 0, 15, 26, 24+3*(i % 2), 5, 'stock', 'win', 'slate') for i, x in enumerate((-32, 0, 32))]; [box(m, x, 27, 1.6, .8, 3, 24, 'cowlblack', 'door') for x in (-32, 0, 32)]; return m
def works():
    """A factory: saw-tooth roofs, a boiler house and a tall chimney."""
    m = Model(); box(m, -8, 0, 36, 28, D, 7, 'stock', 'win'); [prism(m, [(-44, y-7), (28, y-7), (28, y+7), (-44, y+7)], [(-44, y+5), (28, y+5), (28, y+6), (-44, y+6)], 7, 12, 'slate', 'panes') for y in (-21, -7, 7, 21)]; hall(m, 38, 6, 9, 20, 14, 4, 'brickred', 'brick'); chimney(m, 40, -22, D, 46, 2.1, 'brickred'); return m

# ---- west and north
def alberthall():
    """The Royal Albert Hall, and the memorial in the park opposite (+x)."""
    m = Model(); turned(m, 0, 0, [(37, D), (37, 27), (39, 27.4), (39, 29.4), (36, 30), (36, 33)], 'brickred', 24, .88); [turned(m, 0, 0, [(37.3, z), (37.3, z+1.6)], 'gothic', 24, .88) for z in (9, 21)]; dome(m, 0, 0, 33, 31, 10, 'glass', 24, .88); [box(m, a, b, 5, 8, D, 22, 'brickred') for a, b in ((38, 0), (-38, 0))]
    x = 150; [slab(m, x, 0, a, a, 'portland', z) for a, z in ((26, 1.4), (18, 2.8), (11, 4.2))]; [cyl(m, (x+a, b, 4), (x+a, b, 17), .9, 'flint', n=6) for a, b in square(0, 0, 6)]; [box(m, x, 0, 7, 7, 17, 20, 'gothic', 'conc')]; [spike(m, x+a, b, 3.4, 20, 28, 'gilt', '') for a, b in square(0, 0, 4)]; spike(m, x, 0, 4.4, 20, 53, 'lead'); cyl(m, (x, 0, 5), (x, 0, 11), 1.7, 'gilt', n=7, r2=.8); return m
def museum():
    """The British Museum: +x is the great portico; the round reading room stands in the court."""
    m = Model(); S = 'portland'; slab(m, 0, 0, 76, 72); court(m, -8, 0, 54, 58, 9, 20, S, 'lead', 2); turned(m, -8, 0, [(22, D), (22, 19)], S, 20); dome(m, -8, 0, 19, 22, 13, 'copper', 20); [box(m, 56, s*46, 12, 11, D, 19, S) for s in (1, -1)]; pillars(m, [(50, y) for y in range(-32, 33, 5)]+[(60, y) for y in range(-15, 16, 5)], 1.1, 2, 15, S); box(m, 48, 0, 4, 34, 15, 19, S, 'conc'); box(m, 56, 0, 6, 17, 15, 19, S, 'conc'); pediment(m, 56, 0, 6, 17, 19, 6, S); return m
def senate(): m = Model(); S = 'portland'; box(m, 0, 0, 17, 13, D, 40, S, 'tower'); box(m, 0, 0, 13, 10.5, 40, 54, S, 'tower'); box(m, 0, 0, 9, 8, 54, 64, S, 'conc'); [box(m, 0, s*26, 11, 15, D, 24, S) for s in (1, -1)]; [box(m, s*52, 0, 36, 9, D, 22, S) for s in (1, -1)]; [box(m, s*80, 0, 9, 32, D, 20, S) for s in (1, -1)]; return m
def naturalhistory(): m = Model(); G = 'gothic'; hall(m, 0, 0, 8, 100, 22, 9, G); [hall(m, 2, s*96, 13, 11, 25, 10, G, hip=6) for s in (1, -1)]; [box(m, 7, s*14, 6, 5.4, D, 46, G, 'tower') and spike(m, 7, s*14, 6, 46, 59, 'slate') for s in (1, -1)]; hall(m, -24, 0, 20, 14, 24, 8, G); [hall(m, -34, y, 26, 6, 10, 5, G) for y in (-74, -46, 46, 74)]; pinnacles(m, [(8, y) for y in range(-84, 85, 14) if abs(y) > 20], 1.4, 22, 32, G); [box(m, -120, y, 40, 30, D, 20, 'brickred', 'win', 'slate') for y in (-50, 40)]; turned(m, -84, 40, [(6, 20), (6, 38), (5, 40), (3, 46), (1, 58)], 'copper', 10); return m
def allypally():
    """Alexandra Palace on its hill, with the mast that sent the first television. +x is south, over London."""
    m = Model(); [box(m, 0, y, 28, 24, D, 18, 'stock', 'win') and roof(m, 0, y, 28, 24, 18, 9, 'glass') for y in (-90, -45, 45, 90)]; hall(m, 6, 0, 34, 18, 22, 14, 'stock'); [box(m, 28, s*118, 9, 9, D, 34, 'stock') and spike(m, 28, s*118, 8, 34, 42, 'slate') for s in (1, -1)]; [cyl(m, (28+a, 118+b, 34), (28+a*.12, 118+b*.12, 92), .35, 'steelwork', n=4) for a, b in square(0, 0, 4)]; [box(m, 28, 118, w, w, z, z+.5, 'steelwork', '') for w, z in ((3.4, 44), (2.6, 56), (1.9, 68), (5, 80), (5, 88))]; return m
def crystal():
    """What was left of the Crystal Palace after the fire of 1936: Brunel's two water towers, blown up in 1941 so as not to guide bombers."""
    m = Model(); [turned(m, 0, y, [(7, D), (7, 74), (8.4, 74.4), (8.4, 80), (7, 81), (.4, 87)], 'glass', 12) for y in (-190, 190)]; [turned(m, 0, y, [(7.3, z), (7.3, z+1)], 'steelwork', 12) for y in (-190, 190) for z in range(4, 74, 9)]; box(m, 0, 0, 24, 170, D, 4, 'courtyard', 'conc'); box(m, 40, 0, 6, 180, D, 2, 'chalkwall', 'balcony'); return m
def wembley():
    """The Empire Stadium: +x is the front with its twin towers."""
    m = Model(); n = 28; o = [(105*math.cos(i*math.tau/n), 130*math.sin(i*math.tau/n)) for i in range(n)]
    for (a, b), (c, d) in zip(o, o[1:]+o[:1]): k = .60; m.poly([(a, b, D), (c, d, D), (c, d, 23), (a, b, 23)], 'conc', 'win'); m.poly([(a, b, 23), (c, d, 23), (c*k, d*k, 2.4), (a*k, b*k, 2.4)], 'courtyard', 'rib'); (abs(a) > 60) and m.poly([(a, b, 26), (c, d, 26), (c*.76, d*.76, 28), (a*.76, b*.76, 28)], 'slate', 'rib')
    m.poly([(a*.6, b*.6, 1.6) for a, b in o], 'brickred'); m.poly([(a*.52, b*.52, 2.2) for a, b in o], 'lawn'); [box(m, 106, s*30, 9, 9, D, 32, 'chalkwall') and turned(m, 106, s*30, [(7, 32), (7, 35), (5, 38), (2, 40), (.3, 41)], 'chalkwall', 10) and cyl(m, (106, s*30, 40), (106, s*30, 50), .2, 'white', n=4) for s in (1, -1)]; box(m, 104, 0, 5, 30, D, 21, 'chalkwall'); return m
def marblearch(): m = Model(); [box(m, 0, y, 5, w, D, 9, 'portland', 'conc') for y, w in ((-8, 2), (-3.4, 1.2), (3.4, 1.2), (8, 2))]; box(m, 0, 0, 5, 10, 9, 14, 'portland', 'conc'); return m
def pagoda():
    m = Model()
    for i in range(10): r = 7.4-i*.42; turned(m, 0, 0, [(r, D if i == 0 else i*4.9), (r, i*4.9+4.2), (r+1.5, i*4.9+3.9), (r-.4, i*4.9+4.9)], 'stock' if i % 2 else 'brickred', 8)
    return spike(m, 0, 0, 2, 49, 54, 'gilt', '')
def greenwich():
    """The Royal Naval College with its two domes, the Queen's House between them, +y the river."""
    m = Model(); S = 'portland'; slab(m, 0, 8, 98, 104, 'lawn'); [court(m, s*58, 70, 26, 38, 7, 17, S, 'lead') for s in (1, -1)]; [court(m, s*50, -22, 28, 36, 7, 19, S, 'lead') for s in (1, -1)]
    for s in (1, -1): box(m, s*28, 8, 7, 7, D, 24, S); turned(m, s*28, 8, [(6, 24), (6, 33), (5.4, 34)], S, 14); dome(m, s*28, 8, 34, 5.6, 7, 'lead'); turned(m, s*28, 8, [(1.4, 40.6), (1.2, 44), (.1, 48)], S, 6)
    box(m, 0, -92, 18, 16, D, 13, 'chalkwall'); [box(m, s*62, -92, 30, 9, D, 13, 'chalkwall') for s in (1, -1)]; return m
def observatory(): m = Model(); box(m, 0, 0, 9, 7, D, 13, 'brickred'); [box(m, a, b, 2, 2, D, 16, 'brickred', 'conc') and dome(m, a, b, 16, 2, 2.6, 'lead', 6) for a, b in ((8, 6), (-8, 6))]; cyl(m, (8, 6, 18), (8, 6, 24), .15, 'cowlblack', n=4); cyl(m, (8, 6, 21), (8, 6, 22.6), .9, 'rafred', n=6); cyl(m, (24, -14, D), (24, -14, 12), 6, 'brickred', 'win', 12); dome(m, 24, -14, 12, 7, 9, 'chalkwall', 12); return m
def hampton():
    """Hampton Court: Tudor courts of red brick to the west (+x), Wren's palace to the east, and the gardens."""
    m = Model(); B = 'brickred'; slab(m, -10, 0, 118, 60, 'lawn'); [court(m, x, 0, a, b, 6, h, B, 'slate', 3) for x, a, b, h in ((66, 34, 38, 12), (14, 24, 34, 13))]; court(m, -50, 0, 44, 46, 8, 20, B, 'lead', 2); hall(m, 14, 32, 17, 7, 18, 9, B)
    [(box(m, x, 0, 6, 6, D, h, B), [cyl(m, (x+a, b, D), (x+a, b, h+4), 1.7, B, 'brick', 6) and dome(m, x+a, b, h+4, 1.8, 3, 'lead', 6) for a, b in square(0, 0, 6)]) for x, h in ((100, 20), (38, 21))]; [cyl(m, (x, y, 14), (x, y, 21), .7, B, 'brick', 6) for x in range(36, 96, 9) for y in (-32, 32)]; [m.box((x-2, y-20, .9), (x+2, y+20, 1.1), 'courtyard') for x in (-112, -122) for y in (-30, 30)]; return m
def windsor():
    """Windsor Castle: the Round Tower on its mound, the State Apartments round the Upper Ward to the east (+x), St George's Chapel in the Lower Ward to the west."""
    m = Model(); S = 'flint'; W = 'portland'; slab(m, 0, 0, 242, 54, 'lawn', 1.2); turned(m, 0, 0, [(40, D), (22, 15)], 'lawn', 18); m.poly(ring(0, 0, 15, 22, 18), 'lawn'); cyl(m, (0, 0, 13), (0, 0, 35), 16.5, W, 'win', 18); turned(m, 0, 0, [(17.6, 33), (17.6, 37), (15, 37), (15, 35)], W, 18); m.poly(ring(0, 0, 35.4, 15.4, 18), 'courtyard'); cyl(m, (0, 0, 35), (0, 0, 57), .25, 'white', n=5); m.poly([(0, 0, 56.6), (7, 0, 56), (7, 0, 52), (0, 0, 52.6)], 'rafblue')
    for y, z in ((46, 23), (-46, 19)): box(m, 138, y, 84, 8, D, z, W); pinnacles(m, [], 1, 0, 1, W)
    box(m, 224, 0, 9, 54, D, 21, W); [cyl(m, (x, y, D), (x, y, z), r, W, 'win', 10) for x, y, z, r in ((232, 50, 29, 8), (232, -50, 30, 9), (234, 16, 27, 7), (234, -16, 27, 7), (56, 48, 28, 7), (100, 56, 27, 6), (150, 56, 29, 7), (190, -52, 25, 6))]; [box(m, x, -48, 8, 11, D, 29, W) for x in (92, 150)]
    for y in (50, -50): box(m, -132, y, 104, 1.8, D, 11, S, 'bags')
    box(m, -236, 0, 1.8, 50, D, 11, S, 'bags'); [cyl(m, (x, y, D), (x, y, z), 6.5, S, 'bags', 10) for x, y, z in ((-236, 48, 20), (-236, 0, 18), (-236, -48, 18), (-176, -52, 16), (-90, -52, 17), (-90, 52, 18), (-40, 48, 17))]; turned(m, -236, 48, [(7, 20), (.2, 34)], 'slate', 10)
    hall(m, -136, 10, 36, 6, 24, 3, W, top='lead'); [box(m, -136, 10+s*10, 35, 4, D, 13, W) for s in (1, -1)]; hall(m, -136, 10, 7, 20, 22, 3, W, top='lead'); pinnacles(m, [(x, 10+s*13.6) for x in range(-170, -100, 9) for s in (1, -1)], 1.1, 13, 27, W); [cyl(m, (x, 10+s*7, D), (x, 10+s*7, 30), 2.4, W, 'conc', 8) for x in (-172,) for s in (1, -1)]; hall(m, -82, 14, 18, 5, 19, 3, W, top='lead'); [hall(m, x, -38, 20, 5, 9, 4, S, 'win', 'brickred') for x in (-200, -150, -110)]; [box(m, x, -56, 5, 6, D, 20, S) for x in (-206, -66)]
    [(cyl(m, (x, y, 0), (x, y, 5), .3, 'bark', n=4), crown(m, (x, y, 7.4), 3.8, 'leaf')) for x, y in ((-30, -34), (-34, 30), (34, -34), (-60, -24))]; return m

# ---- everywhere in the middle of the town
def offices(): m = Model(); court(m, 0, 0, 45, 32, 8, 23, 'portland', 'lead', 4); [box(m, s*38, 32.4, 5, 1, D, 26, 'portland', 'conc') for s in (1, -1)]; dome(m, 40, 27, 26, 4.2, 6, 'copper', 8); box(m, 0, 0, 12, 7, D, 17, 'soot', 'win', 'glass'); [box(m, x, -24, 1.4, .8, 25, 31, 'brickred', 'brick') for x in (-30, -10, 10, 30)]; return m
def chambers(): m = Model(); [hall(m, x, y, 14, 14.5, 17+4*((i*3) % 4), 5, ('soot', 'brickred', 'portland', 'stock', 'brickred', 'soot')[i], 'win', hip=5) for i, (x, y) in enumerate(((-30, -16), (0, -16), (30, -16), (-30, 16), (0, 16), (30, 16)))]; [box(m, x, y, 2.4, .8, 20, 33, 'brickred', 'brick') for x in (-44, -15, 15, 44) for y in (-16, 16)]; return m
def mansions(): m = Model(); [hall(m, x, 0, 15, 30, 20, 6, 'brickred', 'win', hip=6) for x in (-31, 31)]; hall(m, 0, -20, 16, 10, 20, 6, 'brickred', 'win'); [box(m, x+s*15.6, y, 1.4, 4, D, 23, 'chalkwall', 'balcony') for x in (-31, 31) for s in (1, -1) for y in (-18, 0, 18)]; [box(m, x, y, 3, .9, 22, 29, 'stock', 'brick') for x in (-31, 31) for y in (-14, 14)]; (cyl(m, (0, 14, 0), (0, 14, 5), .3, 'bark', n=4), crown(m, (0, 14, 7.4), 4, 'leaf')); return m
def squares(): m = Model(); [hall(m, x, 0, 6, 33, 14, 4, 'stock' if x > 0 else 'chalkwall', 'win') for x in (-40, 40)]; [hall(m, 0, y, 33, 5, 14, 4, 'chalkwall', 'win') for y in (-28, 28)]; slab(m, 0, 0, 26, 17, 'lawn', .5); [(cyl(m, (x, y, 0), (x, y, 5), .3, 'bark', n=4), crown(m, (x, y, 7.4), 4.2, 'leaf' if x > 0 else 'leaf2')) for x, y in ((-18, -9), (0, 8), (17, -7), (18, 10), (-16, 10))]; [box(m, s*40, y, 1, 3, 15, 21, 'brickred', 'brick') for s in (1, -1) for y in (-24, -8, 8, 24)]; return m
def steeple(z=62, dome_=False):
    """One of Wren's fifty City churches."""
    m = Model(); S = 'portland'; hall(m, -10, 0, 17, 10, 13, 5, 'soot', 'win', 'lead'); box(m, 12, 0, 4.6, 4.6, D, 27, S, 'tower'); pinnacles(m, square(12, 0, 4), .8, 27, 32, S)
    if dome_: dome(m, 12, 0, 28, 4, 6, 'lead', 8); turned(m, 12, 0, [(1.6, 33), (1.4, 39), (.1, 48)], 'lead', 6)
    else: turned(m, 12, 0, [(3.6, 27), (3.6, 35), (2.8, 35.4), (2.5, 42), (1.8, 42.4), (1.5, 48), (.1, z)], S, 8)
    [hall(m, x, y, 13, 9, 16, 4, 'stock', 'win') for x, y in ((-30, -23), (0, -24), (30, -23), (-32, 23), (0, 24), (32, 23))]; return m

def offices_far(): m = Model(); [box(m, 0, s*24, 45, 8, D, 25, 'portland', 'win', 'lead') for s in (1, -1)]; [box(m, s*37, 0, 8, 17, D, 25, 'portland', 'win', 'lead') for s in (1, -1)]; return m
def chambers_far(): m = Model(); [box(m, x, y, 22, 14.5, D, z, c, 'win', 'slate') for x, y, z, c in ((-22, -16, 21, 'soot'), (22, -16, 27, 'brickred'), (-22, 16, 30, 'portland'), (22, 16, 23, 'stock'))]; return m
def mansions_far(): m = Model(); [box(m, x, 0, 15, 30, D, 24, 'brickred', 'win', 'slate') for x in (-31, 31)]; return box(m, 0, -20, 16, 10, D, 23, 'brickred', 'win', 'slate')
def squares_far(): m = Model(); [box(m, x, 0, 6, 33, D, 17, 'stock', 'win', 'slate') for x in (-40, 40)]; [box(m, 0, y, 33, 5, D, 17, 'chalkwall', 'win', 'slate') for y in (-28, 28)]; return box(m, 0, 0, 22, 14, D, 7, 'leaf', '')
def steeple_far(): m = Model(); box(m, -10, 0, 17, 10, D, 17, 'soot', 'win', 'lead'); box(m, 12, 0, 4.6, 4.6, D, 30, 'portland', 'tower'); spike(m, 12, 0, 3.4, 30, 60, 'portland', ''); [box(m, 0, y, 44, 9, D, 19, 'stock', 'win', 'slate') for y in (-24, 24)]; return m
def works_far(): m = Model(); box(m, -8, 0, 36, 28, D, 10, 'stock', 'win', 'slate'); box(m, 38, 6, 9, 20, D, 17, 'brickred', '', 'slate'); return box(m, 40, -22, 1.9, 1.9, D, 46, 'brickred', '')

# ---- Dover
def dovercastle():
    """The keep of Henry II inside its inner wall, the outer wall round the hilltop, the Roman lighthouse and St Mary's. +x is east, -y the sea."""
    m = Model(); S = 'flint'; slab(m, 0, 0, 44, 40, 'lawn', 1.4); box(m, 0, 0, 15, 15, D, 28, S); [box(m, a, b, 4, 4, D, 31, S) for a, b in square(0, 0, 13.4)]; box(m, 17, -4, 5, 12, D, 17, S); [m.poly([(a, b, 28.2) for a, b in ((-11, -11), (11, -11), (11, 11), (-11, 11))], 'lead')]
    q = [(40*math.cos(i*math.tau/14), 37*math.sin(i*math.tau/14)) for i in range(14)]; o = [(150*math.cos(t)*(1+.12*math.sin(3*t)), 108*math.sin(t)-30) for t in (i*math.tau/22 for i in range(22))]
    for p, h, r, lo in ((q, 11, 3.6, -8), (o, 8, 5, -45)):
        for (a, b), (c, d) in zip(p, p[1:]+p[:1]): k = math.hypot(c-a, d-b); u, v = -(d-b)/k*1.3, (c-a)/k*1.3; prism(m, [(a-u, b-v), (c-u, d-v), (c+u, d+v), (a+u, b+v)], [(a-u, b-v), (c-u, d-v), (c+u, d+v), (a+u, b+v)], lo, h, S, 'bags')
        [cyl(m, (a, b, lo), (a, b, h+4), r, S, 'bags', 8) for a, b in p[::1 if lo == -8 else 2]]
    hall(m, 34, -76, 16, 5, 11, 5, S, top='brickred'); box(m, 34, -76, 4.4, 4.4, D, 21, S); turned(m, 12, -76, [(6, D), (5, 13), (4, 13.4), (3.6, 19)], S, 8); [hall(m, x, 62, 18, 5, 8, 4, 'stock') for x in (-40, 0, 40)]; return m
def lighthouse(): m = Model(); turned(m, 0, 0, [(5, D), (4.4, 15), (5.2, 15.4), (5.2, 17)], 'chalkwall', 8); cyl(m, (0, 0, 17), (0, 0, 20), 2, 'glass', 'panes', 8); dome(m, 0, 0, 20, 2.2, 2, 'steelwork', 8); box(m, -9, 0, 6, 4, D, 5, 'chalkwall', 'win', 'slate'); return m

MODELS = dict(parliament=parliament, abbey=abbey, buckingham=buckingham, nelson=nelson, countyhall=countyhall, campanile=campanile, stpauls=stpauls, towerbridge=towerbridge, londontower=londontower, monument=monument, bailey=bailey, bankofengland=bank, southwark=southwark, somerset=somerset, shellmex=shellmex, archbridge=arches, ironbridge=ironbridge, railbridge=railbridge, chainbridge=chainbridge, battersea=battersea, powerhouse=powerhouse, gasholder=gasholder, station=shed, cannonstreet=lambda: shed(towers=1), stpancras=stpancras, docks=docks, wharf=cranewarehouse, works=works, alberthall=alberthall, museum=museum, senate=senate,
    naturalhistory=naturalhistory, allypally=allypally, crystal=crystal, wembley=wembley, marblearch=marblearch, pagoda=pagoda, greenwich=greenwich, observatory=observatory, hampton=hampton, windsor=windsor, offices=offices, chambers=chambers, mansions=mansions, squares=squares, steeple=steeple, steeple2=lambda: steeple(dome_=True), offices_far=offices_far, chambers_far=chambers_far, mansions_far=mansions_far, squares_far=squares_far, steeple_far=steeple_far, works_far=works_far, dovercastle=dovercastle, lighthouse=lighthouse)

# where they stand: name, longitude, latitude, and the way +x points in degrees from east towards north; then the one year in which they stood, if not both
PLACES = [('parliament',-.1247,51.4994,80.5),('abbey',-.1277,51.4993,176),('buckingham',-.1424,51.5011,33),('nelson',-.1281,51.5082,-80),('countyhall',-.1192,51.5021,167),('campanile',-.1397,51.4961,150),('stpauls',-.0984,51.5138,192),('londontower',-.0762,51.5083,-16),('monument',-.0859,51.5101,0),('bailey',-.1019,51.5155,60),('bankofengland',-.0885,51.5138,190),('southwark',-.0899,51.5059,8),('somerset',-.1170,51.5106,20),('shellmex',-.1205,51.5085,-41),('battersea',-.1446,51.4825,90),('powerhouse',-.0993,51.5072,-6),('powerhouse',-.1815,51.4772,70),('powerhouse',-.0215,51.4836,-14),
    ('gasholder',-.1155,51.4835,30),('gasholder',-.1265,51.5358,75),('gasholder',-.0450,51.5180,10),('gasholder',-.0600,51.4842,50),('gasholder',.0050,51.4975,80),('gasholder',-.1900,51.4745,0),('gasholder',.0700,51.5140,0),('station',-.1228,51.5320,-78),('station',-.1337,51.5292,-75),('station',-.1765,51.5166,-55),('station',-.1440,51.4942,100),('station',-.1128,51.5032,150),('station',-.1245,51.5081,130),('cannonstreet',-.0905,51.5116,97),('station',-.0815,51.5187,-70),('station',-.0850,51.5043,165),('stpancras',-.1257,51.5302,-70),
    ('alberthall',-.1774,51.5009,90),('museum',-.1270,51.5194,-62),('senate',-.1292,51.5212,-62),('naturalhistory',-.1764,51.4960,-84),('allypally',-.1310,51.5942,-75),('crystal',-.0756,51.4220,-35,1940),('wembley',-.2795,51.5560,90),('marblearch',-.1589,51.5131,-60),('marblearch',-.1508,51.5025,20),('pagoda',-.2935,51.4735,0),('greenwich',-.0063,51.4826,14),('observatory',-.0015,51.4773,0),('hampton',-.3378,51.4036,175),('windsor',-.6044,51.4838,0),('dovercastle',1.3225,51.1296,-20),('lighthouse',1.3713,51.1404,20)]
BRIDGES = [('towerbridge',-.0754,51.5055),('ironbridge',-.1219,51.5008),('ironbridge',-.1236,51.4943),('ironbridge',-.1268,51.4877),('chainbridge',-.1500,51.4848),('chainbridge',-.1667,51.4823),('archbridge',-.1725,51.4808),('archbridge',-.1890,51.4610),('archbridge',-.2130,51.4668),('chainbridge',-.2305,51.4880),('railbridge',-.2525,51.4722),('archbridge',-.2690,51.4775),('archbridge',-.2870,51.4870),('archbridge',-.3075,51.4570),('archbridge',-.3085,51.4110),('archbridge',-.3425,51.4028),('archbridge',-.6035,51.4872),
    ('railbridge',-.1200,51.5060),('railbridge',-.1455,51.4848),('archbridge',-.1165,51.5086),('ironbridge',-.1045,51.5098),('railbridge',-.1025,51.5096),('ironbridge',-.0945,51.5087),('railbridge',-.0918,51.5084),('archbridge',-.0877,51.5078)]
TOWN = ['offices', 'chambers', 'mansions', 'squares', 'steeple', 'steeple2', 'works']
CELL = 8.
STEPS = {}
def solid(m):
    """What an aircraft can hit: for each square of 8 m the storeys of 4 m that have something in them, as bits. What is taller than 128 m has higher storeys."""
    got, every = {}, []; tall = max(4, math.ceil((max(p[2] for q in m.p if q[0] in 'pt' for p in q[1])+1)/32))
    for q in m.p:
        pts = q[1]
        if q[0] in 'pt':
            for b, c in zip(pts[1:], pts[2:]):
                a, b, c = (np.asarray(v, float) for v in (pts[0], b, c)); n = max(1, int(max(math.dist(a, b), math.dist(a, c), math.dist(b, c))/2))
                if n not in STEPS: i, j = np.mgrid[:n+1, :n+1]; k = i+j <= n; STEPS[n] = i[k][:, None], j[k][:, None]
                i, j = STEPS[n]; every.append(a+(b-a)*i/n+(c-a)*j/n)
    p = np.concatenate(every); p = p[p[:, 2] >= 0]
    for x, y, z in np.unique(np.column_stack((np.floor(p[:, :2]/CELL), np.minimum(p[:, 2]//tall, 31))).astype(int), axis=0).tolist(): got.setdefault((x, y), set()).add(z)
    x, y = [k[0] for k in got], [k[1] for k in got]; w, h = max(x)-min(x)+1, max(y)-min(y)+1; bits = [0]*(w*h)
    for (a, b), s in got.items(): bits[(b-min(y))*w+a-min(x)] = sum(1 << k for k in s)
    return dict(x=min(x), y=min(y), w=w, bits=bits, tall=tall)
def table():
    from fine import THAMES, DOCKS, curve
    from world import at; import cities
    r = [(*at(a, b), w) for a, b, w in curve(THAMES)]; out = []
    def bank(x, y): i = min(range(1, len(r)-1), key=lambda k: math.dist(r[k][:2], (x, y))); a, b, c = r[i-1], r[i], r[i+1]; t = math.atan2(c[1]-a[1], c[0]-a[0]); d = (x-b[0])*math.cos(t)+(y-b[1])*math.sin(t); return b[0]+d*math.cos(t), b[1]+d*math.sin(t), t, b[2]
    put = lambda n, x, y, a, long=1., year=0: out.append(dict(map=3, name=n, at=[round(x, 1), round(y, 1)], turn=round(a, 3), long=round(long, 3), year=year))
    for n, lon, lat, a, *y in PLACES: put(n, *at(lon, lat), math.radians(a), 1., *y)
    for n, lon, lat in BRIDGES: x, y, t, half = bank(*at(lon, lat)); put(n, x, y, t+math.pi/2, 1. if n == 'towerbridge' else (2*half+30)/250)
    for lon, lat, a, b in DOCKS:
        if a > 400:
            x, y = at(lon, lat)
            for i in range(int(2*a/250)):
                for s in (1, -1):
                    q = (x-a+125+i*250, y+s*(b+13))
                    if all(abs(q[0]-at(c, d)[0]) > e+20 or abs(q[1]-at(c, d)[1]) > f+4 for c, d, e, f in DOCKS) and all(math.dist(q, p[:2]) > p[2]+30 for p in r): put('docks', *q, 0 if s < 0 else math.pi)       # not in the next basin or the river
    a, b = at(-.0725, 51.5), at(-.034, 51.5); last = None
    for p, q in zip(r, r[1:]):
        if a[0] < p[0] < b[0] and (last is None or math.dist(p[:2], last) > 108):
            last = p[:2]; t = math.atan2(q[1]-p[1], q[0]-p[0])
            for s in (1, -1): put('wharf', p[0]-math.sin(t)*s*(p[2]+42), p[1]+math.cos(t)*s*(p[2]+42), t+(math.pi if s > 0 else 0))
    out += [dict(map=7, name=n, at=[x, y], turn=a, long=1., year=0) for n, x, y, a in cities.FIXED]
    import ground; loose = cities.table(); all_ = MODELS | cities.MODELS | dict(spire=ground.spire); town = TOWN+list(cities.TOWN); names = sorted({o['name'] for o in out+loose} | set(town)); far = {n: n+'_far' if n+'_far' in all_ else 'steeple_far' for n in town}
    return dict(marks=out, loose=loose, far=far, solids={n: solid(all_[n]()) for n in names})
if __name__ == '__main__':
    import json, os, sys, channel; t = table(); json.dump(t, open(os.path.dirname(os.path.abspath(__file__))+'/../assets/london.json', 'w'), separators=(',', ':')); print(len(t['marks'])+len(t['loose']), 'places')

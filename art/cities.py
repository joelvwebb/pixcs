"""Every town outside London: the blocks that fill their middles, in the manner of each country and year, and the landmarks a pilot would steer by, at their true size. Metres, +x is the front. london.py writes their places and solid shapes; src/london.rs builds the towns."""
import math
import render
from render import Model, ramp, add_ramps
from ground import cyl, prism, crown
import london
from london import box, slab, spike, roof, hall, turned, dome, pillars, square, pinnacles, pediment, court, ring, D
add_ramps(falured=ramp('2c1214', '6a2420', '9a3a2c', 'c8684c'), seablue=ramp('1c2a38', '3a5a72', '6a90a4', 'aac6cc'), jadewood=ramp('1c2c26', '3e5e4c', '6e8e70', 'b0c4a0'), fir=ramp('0c1a1a', '16302a', '274a38', '4a6a4a'), snowfall=ramp('5c6e8c', '93a7c0', 'd2dee8', 'fbfbf8'), ochre=ramp('4a3218', '9c7230', 'd2a94e', 'f2d98e'), terracotta=ramp('3c1c14', '7e3d26', 'b0633c', 'd89a68'), limestone=ramp('3a332a', '847763', 'bcae92', 'e8dfc6'), zinc=ramp('20262e', '4a545e', '76828a', 'aab4b6'), vermilion=ramp('3a1012', '86241c', 'c0412c', 'e88a58'), goldtile=ramp('4a2e10', '9a6a1c', 'd0a034', 'f0d878'), bluetile=ramp('14203c', '26457c', '4470ac', '88b0d4'), pinkwall=ramp('4a2a2c', '9a625c', 'd09a8c', 'f2d2c0'), tinroof=ramp('2a2524', '6a4c40', '94786a', 'c0b0a2'), towerglass=ramp('0f2430', '23505f', '4a8794', 'a4d0cc'), tilewall=ramp('38343a', '7c7474', 'b2aaa2', 'e4dcd0'), greywall=ramp('2c2c30', '62605e', '938f88', 'c4beb0'), ironbrown=ramp('221814', '543c2c', '806048', 'b0906c'), jungleplank=ramp('241a16', '5a4432', '8c7252', 'bca47c'))
# ---- shapes used again and again
def eaves(m, x, y, a, b, z, up, mat='goldtile', over=2.):
    """The roof of a hall in the Chinese manner: wide eaves that turn up at the corners, and a ridge."""
    o = [(x-a-over, y-b-over, z+.9), (x+a+over, y-b-over, z+.9), (x+a+over, y+b+over, z+.9), (x-a-over, y+b+over, z+.9)]; mid = [(x-a*.7, y-b*.55, z+up*.45), (x+a*.7, y-b*.55, z+up*.45), (x+a*.7, y+b*.55, z+up*.45), (x-a*.7, y+b*.55, z+up*.45)]
    r = [(x-a*.62, y, z+up), (x+a*.62, y, z+up)] if a >= b else [(x, y-b*.62, z+up), (x, y+b*.62, z+up)]
    for i in range(4):
        p, q, u, v = o[i], o[(i+1) % 4], mid[(i+1) % 4], mid[i]; c = ((p[0]+q[0])/2, (p[1]+q[1])/2, z); m.poly([p, c, u, v], mat, 'tiles'); m.poly([c, q, u], mat, 'tiles')
    A, B = r
    if a >= b: m.poly([mid[0], mid[1], B, A], mat, 'tiles'); m.poly([mid[2], mid[3], A, B], mat, 'tiles'); m.poly([mid[1], mid[2], B], mat, 'tiles'); m.poly([mid[3], mid[0], A], mat, 'tiles')
    else: m.poly([mid[1], mid[2], B, A], mat, 'tiles'); m.poly([mid[3], mid[0], A, B], mat, 'tiles'); m.poly([mid[0], mid[1], A], mat, 'tiles'); m.poly([mid[2], mid[3], B], mat, 'tiles')
    m.poly(o, 'tinroof'); return m
def pavilion(m, x, y, a, b, z, h, up, wall='vermilion', top='goldtile', base=1.5): slab(m, x, y, a+3, b+3, 'limestone', z+base); box(m, x, y, a, b, z+base, z+base+h, wall, 'win'); return eaves(m, x, y, a, b, z+base+h, up, top)
def tiers(m, x, y, r, n, h, top, wall, tile, k=8, taper=.94, eave=1.3):
    """A pagoda of n floors, each a little narrower, to a height of h without its mast."""
    z = 0
    for i in range(n): f = h/n*(1.12-.24*i/n); q = r*taper**i; cyl(m, (x, y, z if i else D), (x, y, z+f), q, wall, 'win', k); turned(m, x, y, [(q+eave, z+f-.5), (q*.8, z+f+.9)], tile, k); z += f
    turned(m, x, y, [(r*taper**n*.9, z), (.5, z+top*.35), (.1, z+top)], tile, k); return m
def tree(m, x, y, r=4., z=5., leaf='leaf'): cyl(m, (x, y, 0), (x, y, z), .3, 'bark', n=4); crown(m, (x, y, z+r*.6), r, leaf); return m
def chimney(m, x, y, r, h, mat='brickred', bands=False):
    turned(m, x, y, [(r, D), (r*.62, h)], mat, 8)
    if bands: [cyl(m, (x, y, h*q), (x, y, h*(q+.05)), r*(1-.38*q)+.15, 'vermilion', '', 8) for q in (.72, .82, .92)]
    return m
def minster(L, W, H, up, west=0, spires=0, cross=0, flash=0, tw=6., cw=6., mat='limestone', top='zinc', arms=1.55, one=False, lights=True):
    """A great church: +x is the west front. Nave and aisles, transepts, a round east end with buttresses; west towers and their spires, and what stands over the crossing."""
    m = Model(); slab(m, 0, 0, L/2+12, W*arms/2+16, 'courtyard', .8); w = W*.24; hall(m, 2, 0, L/2-4, w, H, up, mat, 'win', top); [hall(m, 4, s*(w+W*.12), L/2-8, W*.13, H*.5, 3, mat, 'win', top) for s in (1, -1)]; x = -L*.08; hall(m, x, 0, w, W*arms/2, H, up, mat, 'win', top)
    turned(m, -L/2+3, 0, [(w+4, D), (w+4, H*.5), (w, H*.55), (w, H), (.3, H+up*.8)], mat, 10); n = max(4, int(L/14)); xs = [L/2-14-i*(L-24)/n for i in range(n)]
    if lights:
        for u in xs:
            if abs(u-x) > w+2:
                for s in (1, -1): a, b = s*W/2, s*w; prism(m, [(u-.7, a-s*2), (u+.7, a-s*2), (u+.7, a+s*1.6), (u-.7, a+s*1.6)], [(u-.7, b), (u+.7, b), (u+.7, b+s*1.2), (u-.7, b+s*1.2)], H*.5, H*.92, mat, ''); spike(m, u, a+s*.6, 1., 0, H*.72, mat, '')
    if west:
        for s in (1, -1) if not one else (1,):
            y = s*(W/2-tw*.4); box(m, L/2-tw, y, tw, tw, D, west, mat, 'tower'); pinnacles(m, square(L/2-tw, y, tw-.8), .9, west, west+6, mat)
            if spires: turned(m, L/2-tw, y, [(tw*.95, west), (tw*.5, west+(spires-west)*.5), (.1, spires)], mat if spires < 130 else top, 8)
        box(m, L/2-1.5, 0, 2.4, W*.3, D, H*.95, mat, 'tower'); m.poly([(L/2+1, W*.11*math.cos(t), H*.68+W*.11*math.sin(t)) for t in (i*math.tau/12 for i in range(12))], 'glass', 'panes'); [box(m, L/2+1.2, y, .3, 2.2, D, 8, 'cowlblack', '') for y in (0, W*.28, -W*.28)]
    if cross: box(m, x, 0, cw, cw, H*.9, cross, mat, 'tower'); pinnacles(m, square(x, 0, cw-.8), .9, cross, cross+6, mat)
    if flash: z = cross or H+up-1; q = cw*.92 if cross else 2.; turned(m, x, 0, [(q, z), (q*.45, z+(flash-z)*.52), (.1, flash)], mat if cross else top, 8)
    return m
def belfry(h, mat='limestone', hallmat='brickred', wide=44, r=5.5, cap='zinc'):
    """The town hall of the north with its bell tower."""
    m = Model(); slab(m, 0, 0, 30, wide+6); hall(m, 0, 0, 13, wide, 17, 10, hallmat, 'win', 'slate', 4); [spike(m, 12, y, 3.2, 17, 27, 'slate') for y in range(-wide+8, wide, 14)]; box(m, 0, wide*.45, r, r, D, h*.68, mat, 'tower'); pinnacles(m, square(0, wide*.45, r-.4), 1.1, h*.68, h*.76, mat); turned(m, 0, wide*.45, [(r*.8, h*.68), (r*.8, h*.8), (r, h*.82), (r*.5, h*.89), (r*.4, h*.94), (.1, h)], cap, 8); return m
def tank(m, x, y, r, h, mat='white'): cyl(m, (x, y, D), (x, y, h), r, mat, 'rib', 12); return turned(m, x, y, [(r, h), (.2, h+r*.14)], mat, 12)
def gantry(m, x, y, s=1., mat='bluetile'):
    """A container crane: +y is the quay's edge."""
    [cyl(m, (x+a*9, y+b*11, 0), (x+a*9, y+b*11, 46*s), 1.1, mat, '', 4) for a, b in square(0, 0, 1)]; [m.box((x-10, y+b*11-1, 24*s), (x+10, y+b*11+1, 27*s), mat, '') for b in (1, -1)]; m.box((x-3, y-32, 44*s), (x+3, y+52, 47*s), mat, 'rib'); [cyl(m, (x+a*9, y+11, 46*s), (x, y+8, 70*s), .9, mat, '', 4) for a in (1, -1)]; cyl(m, (x, y+8, 70*s), (x, y+44, 47*s), .5, mat, '', 4); cyl(m, (x, y+8, 70*s), (x, y-28, 47*s), .5, mat, '', 4); return m
def boxes(m, x, y, nx, ny): [m.box((x+i*13, y+j*3, .3), (x+i*13+12, y+j*3+2.5, .3+2.6*(1+(i*7+j*5) % 4)), ('vermilion', 'bluetile', 'jade', 'ochre', 'greywall')[(i*3+j*2) % 5] if (i*3+j*2) % 5 != 2 else 'copper', 'rib') for i in range(nx) for j in range(ny)]; return m

# ---- blocks: Taiwan and Fujian in 1998
def walkups():
    """Five floors of flats from the 1970s: white tiles gone grey, bars at the windows, sheds of red iron and steel water tanks on the roofs."""
    m = Model()
    for i in range(5):
        for s in (1, -1): x = -37+i*18.5; h = 15+3*((i*5+s) % 3); box(m, x, s*17, 9, 13, D, h, ('tilewall', 'greywall', 'pinkwall', 'tilewall', 'greywall')[(i+s) % 5], 'balcony', 'conc'); box(m, x-2, s*17, 5, 7, h, h+3, ('vermilion', 'bluetile', 'copper')[(i+s) % 3], 'rib'); cyl(m, (x+6, s*22, h), (x+6, s*22, h+3), 1.3, 'white', n=6); box(m, x, s*30.4, 8.6, .8, 3.2, 4.4, 'vermilion', 'sign')
    return m
def shoprow():
    """Shops below, homes above, arcades along the street and signs standing out from the walls."""
    m = Model()
    for s in (1, -1):
        for i in range(8): x = -39+i*11.2; h = 10+3.2*((i*3+s) % 4); box(m, x, s*20, 5.5, 13, 3.6, h, ('greywall', 'tilewall', 'pinkwall', 'ochre')[(i*3+s) % 4], 'win', 'conc'); box(m, x, s*18, 5.5, 11, D, 3.6, 'soot', 'shop'); box(m, x+3.6, s*34, .4, 1.4, 5, 5+h*.42, ('vermilion', 'goldtile', 'bluetile')[i % 3], 'sign'); (i+s) % 3 == 0 and box(m, x, s*18, 4.6, 8, h, h+2.6, 'tinroof', 'rib')
    return m
def condos():
    """Towers of flats on a shared floor of shops."""
    m = Model(); box(m, 0, 0, 44, 31, D, 9, 'tilewall', 'shop', 'conc')
    for x, y, h, c in ((-27, -12, 58, 'pinkwall'), (0, 12, 70, 'tilewall'), (27, -12, 52, 'pinkwall')): box(m, x, y, 11, 9, 9, h, c, 'balcony', 'conc'); [box(m, x+a, y, 2, 10.4, 9, h-3, c, 'win') for a in (-7, 7)]; box(m, x, y, 4, 4, h, h+6, c, 'conc'); eaves(m, x, y, 5, 5, h+6, 4, 'copper', 1)
    [tree(m, x, 24, 3, 11) for x in (-34, -22, 24, 36)]; return m
def glasstower(h=104):
    """Banks and offices of the 1990s."""
    m = Model(); box(m, 0, 0, 40, 29, D, 14, 'tilewall', 'shop', 'conc'); box(m, -8, 0, 15, 15, 14, h, 'towerglass', 'panes', 'conc'); [box(m, -8+a*13.6, b*13.6, 2, 2, 14, h+4, 'tilewall', '') for a, b in square(0, 0, 1)]; box(m, -8, 0, 7, 7, h, h+9, 'greywall', 'rib'); cyl(m, (-8, 0, h+9), (-8, 0, h+24), .4, 'white', n=4); box(m, 26, 4, 10, 16, 14, h*.5, 'greywall', 'win', 'conc'); box(m, 26, 4, 4, 5, h*.5, h*.5+4, 'conc', 'rib'); return m
def school():
    """A school with its running track."""
    m = Model(); slab(m, 8, -6, 36, 24, 'lawn', .4); m.poly([(8+34*math.cos(i*math.tau/20), -6+22*math.sin(i*math.tau/20), .5) for i in range(20)], 'vermilion'); m.poly([(8+27*math.cos(i*math.tau/20), -6+16*math.sin(i*math.tau/20), .62) for i in range(20)], 'lawn'); box(m, 0, 27, 44, 6, D, 15, 'tilewall', 'balcony', 'conc'); box(m, -39, -4, 6, 25, D, 12, 'pinkwall', 'balcony', 'conc'); [tree(m, x, -32, 3.4, 4) for x in range(-24, 45, 11)]; return m
def plant(): m = Model(); [hall(m, x, -6, 13, 24, 9, 3, 'greywall', 'rib', 'bluetile' if x else 'copper') for x in (-29, 0, 29)]; box(m, -20, 27, 22, 6, D, 11, 'tilewall', 'win', 'conc'); chimney(m, 36, 27, 1.8, 38, 'greywall', True); tank(m, 20, 27, 5, 9); return m
def templeblock():
    """A temple of the neighbourhood behind its forecourt, with a market under iron roofs."""
    m = Model(); slab(m, 0, 0, 24, 30, 'courtyard', .6); pavilion(m, 0, 14, 13, 8, 0, 7, 6, 'vermilion', 'goldtile'); pavilion(m, 0, -12, 13, 5, 0, 5, 5, 'vermilion', 'goldtile'); [tiers(m, s*18, -20, 3, 3, 9, 4, 'vermilion', 'copper', 6) for s in (1, -1)]; [hall(m, x, y, 9, 13, 6, 2, 'greywall', 'shop', 'tinroof') for x in (-36, 36) for y in (-16, 16)]; return m
def danwei():
    """Rows of the works' own flats in the China of the 1970s and 80s: six floors, no lift, balconies full of washing."""
    m = Model(); [box(m, 0, y, 43, 5.5, D, 19, c, 'balcony', 'conc') for y, c in ((-26, 'greywall'), (0, 'tilewall'), (26, 'greywall'))]; [box(m, x, y, 2.4, 2.4, 19, 21.6, 'greywall', '') for x in (-30, 0, 30) for y in (-26, 0, 26)]; [tree(m, x, y, 2.8, 4) for x in range(-38, 40, 15) for y in (-13, 13)]; return m
# ---- Vietnam, 1966 to 1972
def tubes():
    """The tube houses of an old quarter: narrow fronts, tiled roofs one behind another, small yards within."""
    m = Model()
    for s in (1, -1):
        for i in range(11):
            x = -41+i*8.2; h = 6+2.6*((i*7+s*2) % 3); c = ('ochre', 'greywall', 'limestone', 'ochre', 'pinkwall')[(i*3+s) % 5]; box(m, x, s*28, 4, 6, D, h, c, 'shop' if i % 3 else 'win'); roof(m, x, s*28, 4.2, 6.4, h, 2.6, 'terracotta'); box(m, x, s*12.5, 4, 6, D, h-1.6, c, 'win'); roof(m, x, s*12.5, 4.2, 6.4, h-1.6, 2.6, 'terracotta' if (i+s) % 4 else 'tinroof')
    [tree(m, x, 0, 3, 4) for x in (-30, -4, 22)]; return m
def tubehouse():
    """A pair of narrow town houses, for the plots between the blocks."""
    m = Model()
    for x, h, c in ((-4.2, 7.6, 'ochre'), (4.2, 5.4, 'greywall')): box(m, x, 0, 4, 9, D, h, c, 'win'); roof(m, x, 0, 4.2, 9.4, h, 2.4, 'terracotta'); box(m, x, 9.6, 3.6, .8, 2.6, 3, 'tinroof', 'rib')
    return m
def villa(): m = Model(); hall(m, 0, 0, 7, 5.6, 7.6, 3.6, 'ochre', 'win', 'terracotta', 4); hall(m, 3.6, 4, 3.4, 4, 6, 2.6, 'ochre', 'win', 'terracotta', 2); box(m, 0, -7, 2.6, 1.6, 3.2, 3.7, 'limestone', ''); return m
def villas():
    """The French quarter: ochre villas with green shutters in walled gardens under big trees."""
    m = Model()
    for x, y in ((-30, -16), (0, -17), (30, -16), (-30, 17), (0, 16), (30, 17)): slab(m, x, y, 13.6, 15, 'lawn', .35); hall(m, x, y, 7, 6, 8.5, 4, 'ochre', 'win', 'terracotta', 4); hall(m, x+4, y+4, 4, 4.6, 6.5, 3, 'ochre', 'win', 'terracotta', 2.5); box(m, x-7.6, y, .8, 3, 3.4, 4, 'limestone', ''); tree(m, x-10, y+10, 4, 6, 'leaf2'); tree(m, x+10, y-10, 3.6, 5)
    return m
def bureau():
    """A government building of the Indochina years: yellow walls, arcades, a tiled roof round a court with palms."""
    m = Model(); court(m, 0, 0, 43, 31, 7, 13, 'ochre', 'terracotta', 4.5); box(m, 0, -31, 9, 3, D, 17, 'ochre', 'win'); pediment(m, 0, -31, 9, 3, 17, 4, 'limestone'); [box(m, x, -31.4, .7, .5, D, 12, 'limestone', '') for x in range(-40, 41, 8)]; slab(m, 0, 0, 28, 16, 'lawn', .4); [tree(m, x, y, 4, 6) for x, y in ((-18, 0), (18, 4), (0, 6))]; return m
def ktt():
    """Collective housing of the Kim Lien kind: long rows of four floors in bare plaster."""
    m = Model(); [box(m, 0, y, 41, 5, D, 13.5, c, 'balcony') and roof(m, 0, y, 41.6, 5.6, 13.5, 2.4, 'terracotta') for y, c in ((-25, 'ochre'), (0, 'greywall'), (25, 'ochre'))]; [tree(m, x, y, 2.6, 4) for x in range(-34, 40, 17) for y in (-12, 13)]; return m
def bazaar(): m = Model(); [hall(m, x, 0, 13, 30, 7, 5, 'ochre', 'shop', 'terracotta') for x in (-28, 0, 28)]; [box(m, x, -31, 6, 1.6, D, 13, 'limestone', 'win') for x in (-28, 0, 28)]; [box(m, x, 33, 5, 2, 2.2, 2.6, ('sail', 'tinroof')[i % 2], 'cloth') for i, x in enumerate(range(-38, 40, 11))]; return m
def pagodayard():
    """A village pagoda with its gate, bell house and pond under old trees."""
    m = Model(); slab(m, 0, 0, 34, 27, 'lawn', .35); pavilion(m, 6, 0, 12, 14, 0, 4.2, 5, 'ochre', 'terracotta', .8); pavilion(m, -20, 0, 4, 6, 0, 5, 3.4, 'ochre', 'terracotta', .3); tiers(m, 26, 18, 2.6, 4, 12, 3, 'ochre', 'terracotta', 6); [tree(m, x, y, 5, 6, 'leaf2') for x, y in ((-26, 20), (-8, -21), (28, -20), (-28, -18))]; [hall(m, x, 31, 6, 3, 4, 2.4, 'ochre', 'win', 'terracotta') for x in (-32, -14, 4)]; return m
# ---- the islands in 1943
def stores():
    """The Chinese stores: plank walls, verandas over the path, red iron roofs."""
    m = Model()
    for s in (1, -1):
        for i in range(5): x = -36+i*18; hall(m, x, s*18, 7.4, 9, 5+(i % 2)*2.4, 3, ('jungleplank', 'white', 'sail')[(i+s) % 3], 'shop', ('tinroof', 'zinc', 'vermilion')[(i*2+s) % 3]); box(m, x, s*29, 7.6, 2.2, 3, 3.4, 'tinroof', 'rib'); [cyl(m, (x+a, s*30.6, 0), (x+a, s*30.6, 3), .16, 'bark', n=4) for a in (-6.6, 0, 6.6)]
    return m
def bungalows():
    """Houses of planters and officials: on posts, with deep verandas, among flowers and palms."""
    m = Model()
    for x, y in ((-30, -17), (4, -16), (34, -18), (-32, 17), (0, 18), (32, 16)): m.box((x-7.5, y-6, 1.8), (x+7.5, y+6, 2.1), 'jungleplank', 'board'); [cyl(m, (x+a*6.8, y+b*5.4, D), (x+a*6.8, y+b*5.4, 5.4), .22, 'jungleplank', n=4) for a, b in square(0, 0, 1)]; box(m, x, y, 5.4, 4, 2.1, 5.4, 'white', 'win'); roof(m, x, y, 8.4, 6.8, 5.2, 3.8, 'tinroof' if (x+y) % 3 else 'thatch', 5); tree(m, x+11, y+8, 3, 6)
    return m
def copra(): m = Model(); [hall(m, x, y, 14, 8, 5, 4, 'jungleplank', 'board', 'tinroof') for x, y in ((-26, -20), (12, -20), (-26, 4))]; slab(m, 22, 8, 16, 10, 'thatch', .8); [m.box((8+i*6, 3, .8), (12+i*6, 13, 1.6), 'bark', 'board') for i in range(5)]; hall(m, 0, 27, 22, 5, 4, 3, 'jungleplank', '', 'thatch'); return m
def quonsets():
    """A supply dump of the Seabees: round iron huts, crates under canvas and drums."""
    m = Model()
    for x in range(-36, 40, 18):
        for y in (-18, 14): p = [(5*math.cos(t), 5*math.sin(t)) for t in (i*math.pi/7 for i in range(8))]; [m.poly([(x+a, y-12, b), (x+c, y-12, d), (x+c, y+12, d), (x+a, y+12, b)], 'greywall', 'rib') for (a, b), (c, d) in zip(p, p[1:])]; [m.poly([(x+a, y+s*12, b) for a, b in p], 'greywall', 'win') for s in (1, -1)]
    [m.box((x, 30, 0), (x+6, 35, 2.8), 'olive' if x % 4 else 'armygrey', 'cloth') for x in range(-40, 36, 9)]; return m
# ---- France and Belgium
def haussmann():
    """Seven floors of pale stone round a narrow court, iron balconies, and steep grey roofs full of chimneys."""
    m = Model(); court(m, 0, 0, 46, 33, 8, 19, 'limestone', 'zinc', 5.4); box(m, 0, 0, 5, 25, D, 18, 'limestone', 'win', 'zinc'); [box(m, 0, s*33.3, 45, .5, z, z+.6, 'limestone', '') for s in (1, -1) for z in (7, 15.5)]; [box(m, s*46.3, 0, .5, 32, z, z+.6, 'limestone', '') for s in (1, -1) for z in (7, 15.5)]; [box(m, x, s*25, .9, 3.4, 21, 27.5, 'terracotta', 'brick') for x in (-34, -12, 12, 34) for s in (1, -1)]; [dome(m, a, b, 19, 4.4, 9, 'zinc', 8) for a, b in square(0, 0, 41, 28)[:2]]; return m
def ilots():
    """An old French quarter: plaster and timber fronts, slate and tile, all heights, one yard."""
    m = Model()
    for i in range(6):
        for s in (1, -1): x = -38+i*15.2; h = 8+3*((i*5+s) % 3); hall(m, x, s*22, 7.4, 10, h, 6, ('limestone', 'daub', 'brickred', 'limestone', 'chalkwall')[(i*2+s) % 5], 'win', 'slate' if (i+s) % 3 else 'terracotta'); box(m, x+5.4, s*22, .8, 1.6, h, h+8.5, 'terracotta', 'brick')
    [hall(m, s*40, 0, 5, 11, 9, 4, 'limestone', 'win', 'slate') for s in (1, -1)]; tree(m, -8, 0, 4, 5); tree(m, 14, 1, 3.4, 5); return m
def maison():
    """Three French town houses in a row: plaster, shutters, steep slate and tile."""
    m = Model()
    for x, h, c, t in ((-9, 7.4, 'limestone', 'slate'), (0, 6, 'daub', 'terracotta'), (9, 8.2, 'chalkwall', 'slate')): hall(m, x, 0, 4.4, 5, h, 4.4, c, 'win', t); box(m, x+3.4, 0, .6, 1.1, h, h+6, 'terracotta', 'brick'); [box(m, x+a, s*5.1, .4, .2, 1, h-1, 'bluetile' if x else 'copper', '') for a in (-2.8, 2.8) for s in (1, -1)]
    return m
def eglise(z=46): m = Model(); hall(m, -6, 0, 20, 6, 14, 8, 'limestone', 'win', 'slate'); hall(m, -12, 0, 5, 13, 12, 7, 'limestone', 'win', 'slate'); box(m, 18, 0, 4.4, 4.4, D, 25, 'limestone', 'tower'); spike(m, 18, 0, 4.6, 25, z, 'slate'); [hall(m, x, s*27, 9, 5.6, 9, 5, ('limestone', 'daub', 'brickred')[(i+s) % 3], 'win', 'slate') for i, x in enumerate((-35, -12, 12, 35)) for s in (1, -1)]; [tree(m, 34, y, 3.6, 5) for y in (-12, 0, 12)]; return m
# ---- the far north, 1975
def spruce(m, x, y, h=9.):
    """A spruce with snow lying on its branches."""
    cyl(m, (x, y, 0), (x, y, h*.2), .16, 'bark', n=4); [turned(m, x, y, [(h*r, h*a), (h*r*.3, h*b)], c, 6) for r, a, b, c in ((.21, .12, .45, 'fir'), (.165, .36, .68, 'fir'), (.12, .58, 1., 'fir'))]; [turned(m, x, y, [(h*r, h*a), (h*r*.5, h*b)], 'snowfall', 6) for r, a, b in ((.13, .30, .40), (.10, .52, .62), (.065, .78, .88))]; return m
def timberhouse(c='falured', x=0, y=0, m=None):
    """A Norwegian house of painted boards on a stone footing, snow on its steep roof."""
    m = m or Model(); box(m, x, y, 5.6, 4.1, D, .8, 'greywall', 'conc'); box(m, x, y, 5.4, 3.9, .8, 5.6, c, 'win'); roof(m, x, y, 5.9, 4.5, 5.6, 3.4, 'snowfall'); box(m, x+1, y, .5, .5, 7, 10, 'brickred', 'brick'); box(m, x-1.5, y+4.4, 1.3, .8, D, 3, 'chalkwall', ''); return m
def nordhus():
    """A street of painted timber houses with sheds and a few birches between."""
    m = Model(); C = ('falured', 'ochre', 'chalkwall', 'seablue', 'falured', 'jadewood', 'chalkwall', 'ochre')
    for i in range(8): x = -36+(i % 4)*24; y = -20 if i < 4 else 20; timberhouse(C[i], x+(i*5 % 4)-2, y+(i*3 % 5)-2, m); i % 2 and hall(m, x+9, y+9*(1 if y > 0 else -1), 2.6, 2, 2.4, 1.4, 'falured', '', 'snowfall')
    spruce(m, -24, 2, 8); spruce(m, 25, -3, 10); return m
def nordkontor():
    """The rebuilt middle of a town burnt in 1944: plain concrete and plaster of the 1950s, shops below."""
    m = Model()
    for x, y, a, b, h, c in ((-23, -20, 19, 9, 13, 'tilewall'), (22, -20, 20, 9, 16, 'greywall'), (-24, 19, 18, 10, 16, 'ochre'), (21, 19, 20, 10, 12, 'chalkwall')): box(m, x, y, a, b, D, 3.6, 'soot', 'shop'); box(m, x, y, a, b, 3.6, h, c, 'win'); roof(m, x, y, a+.6, b+.6, h, 3, 'snowfall', 4); box(m, x+a*.4, y, 1, 1, h+1, h+4.6, 'brickred', '')
    return m
def khrush():
    """Five floors of flats without a lift, as built from Karelia to Kamchatka, round a yard with a boiler house."""
    m = Model(); [(box(m, 0, y, 43, 6, D, 15, c, 'balcony'), box(m, 0, y, 43.4, 6.4, 15, 15.7, 'snowfall', ''), [box(m, x, y, 1.6, 1.6, 15.7, 17.4, 'greywall', '') for x in (-30, -8, 14, 34)]) for y, c in ((-26, 'greywall'), (26, 'tilewall'))]
    box(m, -26, 0, 7, 6, D, 5, 'brickred', 'win', 'snowfall'); box(m, -20, 4, .9, .9, D, 24, 'brickred', 'brick'); [spruce(m, x, y, 7) for x, y in ((2, 5), (12, -6), (30, 3))]; return m
def stalinka():
    """A prospect of the 1940s and 50s: yellow and rose plaster, white cornices, an arch into the yard."""
    m = Model()
    for s, c in ((1, 'ochre'), (-1, 'pinkwall')): box(m, 0, s*24, 43, 8, D, 19, c, 'win'); box(m, 0, s*24, 43.5, 8.5, 16, 17, 'chalkwall', ''); box(m, 0, s*32.2, 3.4, .4, D, 7, 'cowlblack', ''); [box(m, x, s*32.3, .6, .4, 2, 16, 'chalkwall', '') for x in range(-40, 41, 16)]; roof(m, 0, s*24, 43.6, 8.6, 19, 4, 'snowfall', 6)
    [box(m, x, 24, 6, 8.6, 19, 25, 'ochre', 'win', 'snowfall') for x in (-37, 37)]; [spruce(m, x, 0, 8) for x in (-26, 0, 24)]; return m
def kombinat():
    """Workshops and a boiler house with its smoking chimney."""
    m = Model(); [hall(m, x, -12, 11, 17, 9, 3, 'greywall', 'rib', 'snowfall') for x in (-32, -9, 14)]; box(m, -14, 24, 28, 7, D, 13, 'brickred', 'win', 'snowfall'); chimney(m, 34, 22, 2.6, 62, 'greywall', True); box(m, 33, -8, 7, 14, D, 16, 'greywall', 'win', 'snowfall'); m.box((14, 20, 7), (33, 22, 9), 'zinc', 'rib'); return m
def nordkirke():
    """A white timber church of the north, its steeple over the door."""
    m = Model(); hall(m, -4, 0, 12, 5.4, 8, 6, 'chalkwall', 'win', 'snowfall'); box(m, 10, 0, 3.2, 3.2, D, 17, 'chalkwall', 'tower'); spike(m, 10, 0, 3.6, 17, 31, 'slate'); [timberhouse(c, x, y, m) for c, x, y in (('falured', -30, -24), ('ochre', 28, -24), ('chalkwall', -30, 24), ('falured', 28, 24), ('ochre', 0, 27))]; [spruce(m, x, y, 9) for x, y in ((-20, 6), (-6, -16), (20, 10))]; return m
# the same from afar
def flatfar(parts): m = Model(); [box(m, x, y, a, b, D, z, c, t, r) for x, y, a, b, z, c, t, r in parts]; return m
FAR = dict(nordhus=[(x, y, 5.4, 4, 8, ('falured', 'ochre', 'chalkwall', 'seablue')[(i+(y > 0)) % 4], 'win', 'snowfall') for i, x in enumerate((-36, -12, 12, 36)) for y in (-20, 20)], nordkontor=[(0, s*20, 42, 9.5, 17, c, 'win', 'snowfall') for s, c in ((1, 'chalkwall'), (-1, 'greywall'))], khrush=[(0, s*26, 43, 6, 16, 'greywall', 'balcony', 'snowfall') for s in (1, -1)], stalinka=[(0, s*24, 43, 8, 21, c, 'win', 'snowfall') for s, c in ((1, 'ochre'), (-1, 'pinkwall'))], kombinat=[(-9, -12, 34, 17, 11, 'greywall', 'rib', 'snowfall'), (-14, 24, 28, 7, 13, 'brickred', 'win', 'snowfall'), (34, 22, 2, 2, 62, 'greywall', '', 'conc')], nordkirke=[(-4, 0, 12, 5.4, 12, 'chalkwall', 'win', 'snowfall'), (10, 0, 3, 3, 24, 'chalkwall', 'tower', 'slate')]+[(x, y, 5.4, 4, 8, 'falured', 'win', 'snowfall') for x in (-30, 28) for y in (-24, 24)], walkups=[(0, s*17, 46, 13, 17, 'tilewall', 'balcony', 'greywall') for s in (1, -1)], shoprow=[(0, s*20, 44, 13, 15, 'greywall', 'win', 'tinroof') for s in (1, -1)], condos=[(0, 0, 44, 31, 9, 'tilewall', 'shop', 'conc'), (-27, -12, 11, 10, 62, 'pinkwall', 'balcony', 'copper'), (0, 12, 11, 10, 75, 'tilewall', 'balcony', 'copper'), (27, -12, 11, 10, 56, 'pinkwall', 'balcony', 'copper')], glasstower=[(0, 0, 40, 29, 14, 'tilewall', 'shop', 'conc'), (-8, 0, 15.5, 15.5, 108, 'towerglass', 'panes', 'conc'), (26, 4, 10, 16, 52, 'greywall', 'win', 'conc')],
    school=[(0, 27, 44, 6, 15, 'tilewall', 'balcony', 'conc'), (-39, -4, 6, 25, 12, 'pinkwall', 'balcony', 'conc'), (8, -6, 34, 22, .5, 'vermilion', '', 'lawn')], plant=[(0, -6, 42, 24, 11, 'greywall', 'rib', 'bluetile'), (36, 27, 1.6, 1.6, 38, 'greywall', '', 'conc')], templeblock=[(0, 14, 15, 10, 13, 'vermilion', 'win', 'goldtile'), (0, -12, 15, 7, 10, 'vermilion', 'win', 'goldtile'), (-36, 0, 9, 29, 7, 'greywall', 'shop', 'tinroof'), (36, 0, 9, 29, 7, 'greywall', 'shop', 'tinroof')], danwei=[(0, y, 43, 5.5, 19, 'greywall', 'balcony', 'conc') for y in (-26, 0, 26)],
    tubes=[(0, s*y, 45, 6, h, 'ochre', 'win', 'terracotta') for s in (1, -1) for y, h in ((28, 10), (12.5, 8.5))], villas=[(x, y, 8, 7, 10, 'ochre', 'win', 'terracotta') for x in (-30, 0, 30) for y in (-16, 17)], bureau=[(0, s*24, 43, 7, 15, 'ochre', 'win', 'terracotta') for s in (1, -1)]+[(s*36, 0, 7, 17, 15, 'ochre', 'win', 'terracotta') for s in (1, -1)], ktt=[(0, y, 41, 5, 15, 'ochre', 'balcony', 'terracotta') for y in (-25, 0, 25)], bazaar=[(0, 0, 42, 30, 10, 'ochre', 'shop', 'terracotta')], pagodayard=[(6, 0, 14, 16, 8, 'ochre', 'win', 'terracotta'), (26, 18, 2.6, 2.6, 14, 'ochre', '', 'terracotta')],
    stores=[(0, s*20, 44, 11, 7.5, 'jungleplank', 'shop', 'tinroof') for s in (1, -1)], bungalows=[(x, y, 7.5, 6, 7, 'white', 'win', 'tinroof') for x in (-30, 2, 33) for y in (-17, 17)], copra=[(-26, -8, 14, 20, 7, 'jungleplank', '', 'tinroof'), (12, -20, 14, 8, 7, 'jungleplank', '', 'tinroof')], quonsets=[(0, y, 41, 12, 4, 'greywall', 'rib', 'greywall') for y in (-18, 14)],
    haussmann=[(0, s*25, 46, 8, 23, 'limestone', 'win', 'zinc') for s in (1, -1)]+[(s*38, 0, 8, 17, 23, 'limestone', 'win', 'zinc') for s in (1, -1)], ilots=[(0, s*22, 45, 10, 14, 'limestone', 'win', 'slate') for s in (1, -1)], eglise=[(-6, 0, 20, 6, 19, 'limestone', 'win', 'slate'), (18, 0, 4, 4, 36, 'limestone', 'tower', 'slate'), (0, 27, 44, 5.6, 12, 'limestone', 'win', 'slate'), (0, -27, 44, 5.6, 12, 'limestone', 'win', 'slate')])

# ---- landmarks: Taiwan and Fujian
def sky85():
    """The Tuntex Sky Tower at Kaohsiung, new in 1997: two shoulders of 39 floors, a gap between them, and the tower over it to 348 m, the mast to 378."""
    m = Model(); G = 'towerglass'; box(m, 0, 0, 42, 34, D, 30, 'greywall', 'panes', 'conc'); [box(m, 0, s*22, 17, 11, 30, 160, G, 'panes', 'conc') for s in (1, -1)]; [prism(m, [(-17, s*11), (17, s*11), (17, s*33), (-17, s*33)][::s], [(-10, s*11), (10, s*11), (10, s*20), (-10, s*20)][::s], 160, 184, 'copper', 'panes') for s in (1, -1)]
    box(m, 0, 0, 14, 11, 92, 300, G, 'panes'); [box(m, a*13, b*10, 2, 2, 92, 306, 'greywall', '') for a, b in square(0, 0, 1)]; [box(m, 0, 0, 15, 12, z, z+2.4, 'greywall', '') for z in (130, 170, 210, 250, 290)]; prism(m, [(-14, -11), (14, -11), (14, 11), (-14, 11)], [(-6, -5), (6, -5), (6, 5), (-6, 5)], 300, 340, 'copper', 'panes'); box(m, 0, 0, 4, 4, 340, 348, 'greywall', ''); cyl(m, (0, 0, 348), (0, 0, 378), .8, 'white', n=5); return m
def tallbank(h=222):
    m = Model(); box(m, 0, 0, 30, 30, D, 22, 'greywall', 'shop', 'conc'); turned(m, 0, 0, [(21, 22), (21, h*.86), (17, h*.88), (17, h*.95), (6, h)], 'towerglass', 8); [box(m, 0, 0, 20.4, 20.4, z, z+3, 'tilewall', '') for z in (h*.3, h*.55, h*.8)]; cyl(m, (0, 0, h), (0, 0, h+18), .6, 'white', n=4); return m
def ckshall():
    """The Chiang Kai-shek Memorial Hall: white walls and blue tiles seventy metres high, the long square, the theatre and the concert hall, and the gate of five arches."""
    m = Model(); slab(m, -20, 0, 250, 120, 'lawn', .5); slab(m, 20, 0, 190, 34, 'limestone', .8); [slab(m, -165, 0, a, a, 'limestone', z) for a, z in ((56, 5), (48, 12), (40, 19))]; m.poly([(-117, -10, 19.2), (-90, -10, .9), (-90, 10, .9), (-117, 10, 19.2)], 'limestone', 'board'); box(m, -165, 0, 24, 24, 19, 45, 'white', 'conc'); box(m, -140.6, 0, .6, 7, 19, 34, 'cowlblack', '')
    p = [(-165+31*math.cos(i*math.tau/8+.39), 31*math.sin(i*math.tau/8+.39)) for i in range(8)]; turned(m, -165, 0, [(33, 45), (25, 50), (24, 55)], 'bluetile', 8); turned(m, -165, 0, [(28, 55), (15, 63), (3, 70), (2, 74), (.2, 76)], 'bluetile', 8)
    for s in (1, -1): slab(m, 70, s*78, 52, 34, 'limestone', 4); box(m, 70, s*78, 38, 23, 4, 22, 'vermilion', 'win'); eaves(m, 70, s*78, 40, 25, 22, 7, 'goldtile', 5); box(m, 70, s*78, 28, 15, 26, 33, 'vermilion', 'win'); eaves(m, 70, s*78, 30, 17, 33, 9, 'goldtile', 4)
    [box(m, 214, y, 3, 2.4, 0, h, 'white', '') for y, h in ((-36, 17), (-22, 21), (-8, 26), (8, 26), (22, 21), (36, 17))]; [eaves(m, 214, y, 3, w, h, 5, 'bluetile', 2.4) for y, w, h in ((0, 9, 26), (15, 7, 21), (-15, 7, 21), (29, 7, 17), (-29, 7, 17))]; [tree(m, x, s*110, 5, 5) for x in range(-240, 226, 32) for s in (1, -1)]; return m
def presidential():
    """The President's office in Taipei: red brick banded with white, wings round two courts, and a tower of sixty metres."""
    m = Model(); slab(m, 0, 0, 50, 76); court(m, 0, 38, 40, 30, 8, 21, 'brickred', 'zinc', 2); court(m, 0, -38, 40, 30, 8, 21, 'brickred', 'zinc', 2); box(m, 0, 0, 40, 9, D, 24, 'brickred', 'win', 'zinc'); [box(m, 40.6, 0, .6, 68, z, z+1, 'chalkwall', '') for z in (5, 10, 15, 20)]; box(m, 38, 0, 6, 6, D, 52, 'brickred', 'tower'); [box(m, 38, 0, 6.4, 6.4, z, z+1.4, 'chalkwall', '') for z in (25, 32, 39, 46, 51)]; turned(m, 38, 0, [(5, 52), (4.6, 56), (.2, 62)], 'zinc', 8); [box(m, 38, s*64, 6, 6, D, 28, 'brickred', 'tower') and dome(m, 38, s*64, 28, 5, 4, 'zinc', 8) for s in (1, -1)]; return m
def grandhotel():
    """The Grand Hotel on its hill above the river: fourteen floors of red columns under a golden roof."""
    m = Model(); slab(m, 10, 0, 62, 74, 'courtyard', 1); box(m, 0, 0, 24, 48, D, 12, 'limestone', 'win'); eaves(m, 0, 0, 25, 49, 12, 4, 'goldtile', 4); box(m, 0, 0, 20, 43, 12, 66, 'vermilion', 'balcony'); [box(m, s*20.6, y, .8, .8, 12, 66, 'vermilion', '') for y in range(-42, 43, 7) for s in (1, -1)]; eaves(m, 0, 0, 22, 45, 66, 5, 'goldtile', 5); box(m, 0, 0, 14, 36, 68, 76, 'vermilion', 'win'); eaves(m, 0, 0, 17, 40, 76, 12, 'goldtile', 5); hall(m, 44, 0, 10, 14, 9, 4, 'vermilion', 'win', 'goldtile'); return m
def sunhall(): m = Model(); slab(m, 20, 0, 90, 70, 'lawn', .5); slab(m, 0, 0, 58, 54, 'limestone', 3); box(m, 0, 0, 42, 42, 3, 19, 'tilewall', 'tower'); eaves(m, 0, 0, 44, 44, 19, 14, 'goldtile', 9); m.poly([(43, -16, 30), (57, -16, 20), (57, 16, 20), (43, 16, 30)], 'goldtile', 'tiles'); return m
def bigstation(): m = Model(); slab(m, 0, 0, 84, 66); box(m, 0, 0, 74, 54, D, 27, 'terracotta', 'tower', 'conc'); eaves(m, 0, 0, 76, 56, 27, 14, 'terracotta', 6); return m
def buddha(h=22, black='ironbrown'):
    """The Great Buddha of Baguashan, seated on a lotus over Changhua."""
    m = Model(); slab(m, 8, 0, 34, 26, 'limestone', 1.4); turned(m, 0, 0, [(11, 1.4), (11, 4), (9.6, 5)], 'limestone', 14); turned(m, 0, 0, [(9.6, 5), (9.4, 7), (6.6, 9), (6, 13), (5, 16), (2.2, 17.4)], black, 12); turned(m, .4, 0, [(2.2, 17), (2.9, 19), (2.7, 21), (1, h+1.4), (.2, h+2)], black, 10); [box(m, 24, s*20, 2, 2, 0, 6, 'limestone', '') for s in (1, -1)]; return m
def guanyin(h=22): m = Model(); slab(m, 0, 0, 16, 16, 'limestone', 1.6); turned(m, 0, 0, [(6, 1.6), (5.4, 5), (3.6, 5.4)], 'limestone', 12); turned(m, 0, 0, [(3.6, 5), (3.1, h*.45), (3.4, h*.72), (2.4, h*.8), (1, h*.84)], 'white', 10); turned(m, 0, 0, [(1, h*.83), (1.7, h*.9), (1.5, h*.97), (.2, h+1.6)], 'white', 10); return m
def rockstatue(): m = Model(); turned(m, 0, 0, [(17, -8), (14, 4), (9, 11), (5, 12)], 'flint', 9); turned(m, 0, 0, [(3, 12), (2.6, 18), (3.2, 23), (1.4, 25), (1.5, 27), (.2, 28.4)], 'limestone', 8); return m
def twinpagodas(): m = Model(); slab(m, 0, 0, 90, 112, 'lawn', .4); [tiers(m, 40, s*98, 9, 5, 40, 9, 'limestone', 'greywall', 8, .95, 2.4) for s in (1, -1)]; pavilion(m, -20, 0, 20, 30, 0, 10, 10, 'vermilion', 'terracotta'); pavilion(m, 34, 0, 7, 18, 0, 6, 5, 'vermilion', 'terracotta'); pavilion(m, -66, 0, 9, 18, 0, 7, 6, 'vermilion', 'terracotta'); [tree(m, x, y, 6, 6, 'leaf2') for x in (0, 56) for y in (-52, 52)]; return m
def blackpagoda(): return tiers(slab(Model(), 0, 0, 20, 20, 'lawn', .5), 0, 0, 6.5, 7, 31, 6, 'soot', 'steelwork', 8, .95)
def whitepagoda(): return tiers(slab(Model(), 0, 0, 20, 20, 'lawn', .5), 0, 0, 7, 7, 37, 6, 'white', 'greywall', 8, .94)
def dragontiger(): m = Model(); slab(m, 0, 0, 30, 34, 'limestone', 1); [tiers(m, 0, s*18, 6, 7, 28, 5, 'ochre', 'vermilion', 8, .97) for s in (1, -1)]; return m
def chikan(): m = Model(); slab(m, 0, 0, 34, 30, 'lawn', .5); slab(m, 0, 0, 24, 20, 'brickred', 5); [pavilion(m, x, 0, 6.5, 9, 4, 5, 4.4, 'vermilion', 'terracotta') or None for x in (-12, 12)]; [eaves(m, x, 0, 5, 7, 16, 5, 'terracotta', 2) for x in (-12, 12)]; return m
def oldgate(): m = Model(); slab(m, 0, 0, 24, 24, 'lawn', .4); box(m, 0, 0, 8, 14, D, 7, 'limestone', 'brick'); [box(m, s*8.2, 0, .3, 2.4, 0, 4.4, 'cowlblack', '') for s in (1, -1)]; pavilion(m, 0, 0, 5, 9, 7, 5, 4, 'vermilion', 'terracotta', .4); return m
def palacehall(): m = Model(); slab(m, 0, 0, 46, 40, 'courtyard', .5); pavilion(m, -10, 0, 12, 18, 0, 8, 8, 'vermilion', 'goldtile', 3); pavilion(m, 32, 0, 4, 14, 0, 5, 4, 'vermilion', 'goldtile'); [pavilion(m, 10, s*32, 16, 4, 0, 4, 3, 'vermilion', 'goldtile', .5) for s in (1, -1)]; [tree(m, 14, s*16, 4, 5, 'leaf2') for s in (1, -1)]; return m
def coalpower(n=4, h=250):
    """A great coal-fired power station of the 1990s: boiler houses in a row, the turbine hall, stacks of 250 m and the coal yard."""
    m = Model(); box(m, 46, 0, 18, n*32, D, 34, 'tilewall', 'rib', 'bluetile')
    for i in range(n): y = (i-(n-1)/2)*62; box(m, 6, y, 20, 22, D, 74, 'greywall', 'panel', 'conc'); box(m, -34, y, 14, 18, D, 30, 'greywall', 'rib'); chimney(m, -66, y, 9, h, 'white', True)
    [prism(m, [(x-16, -90), (x+16, -90), (x+16, 90), (x-16, 90)], [(x-1, -80), (x+1, -80), (x+1, 80), (x-1, 80)], 0, 13, 'soot', '') for x in (-120, -165)]; m.box((-104, -2, 14), (-20, 2, 18), 'bluetile', 'rib'); return m
def refinery():
    """Columns, flares and tanks."""
    m = Model(); [tank(m, -120+i*44, 62+j*44, 17, 14) for i in range(6) for j in range(2)]
    for i, (x, h) in enumerate(((-90, 34), (-66, 52), (-40, 40), (-12, 62), (18, 36), (44, 48), (76, 30))): turned(m, x, -30+(i % 3)*18, [(3.6, 0), (3.6, h), (.4, h+3)], 'greywall' if i % 2 else 'white', 8); m.box((x-9, -50, 0), (x+9, -40, 9+i % 3*5), 'steelwork', 'panel')
    [m.box((-110, y, 7), (96, y+3, 9), 'steelwork', 'rib') for y in (-16, 10)]; [chimney(m, x, -78, 2.2, 88, 'white', True) for x in (-100, 100)]; return m
def container(): m = Model(); slab(m, 0, -20, 190, 58, 'courtyard', 1.2); [gantry(m, x, 26, 1, c) for x, c in ((-130, 'bluetile'), (-60, 'vermilion'), (20, 'bluetile'), (90, 'white'))]; [boxes(m, x, -70, 5, 16) for x in (-180, -104, -28, 48, 118)]; return m
# ---- landmarks: Vietnam and Laos
def opera():
    """The Municipal Theatre: yellow and white, slate domes, after the Opera of Paris."""
    m = Model(); slab(m, 18, 0, 50, 34); hall(m, -14, 0, 24, 14, 20, 5, 'ochre', 'win', 'slate', 4); box(m, 14, 0, 9, 16, D, 17, 'ochre', 'win', 'slate'); box(m, 22, 0, 3, 13, D, 5, 'limestone', 'shop'); pillars(m, [(24.4, y) for y in range(-11, 12, 4)], .8, 5, 14, 'white'); box(m, 23, 0, 3, 13.4, 14, 16.4, 'limestone', ''); [cyl(m, (17, s*14, D), (17, s*14, 19), 5, 'ochre', 'win', 10) and dome(m, 17, s*14, 19, 5.4, 8, 'slate', 10) for s in (1, -1)]; turned(m, -14, 0, [(6, 24), (4, 30), (.4, 33)], 'slate', 8); [tree(m, x, s*30, 5, 6, 'leaf2') for x in (-20, 10) for s in (1, -1)]; return m
def flagtower(z=33): m = Model(); [box(m, 0, 0, a, a, lo, hi, 'brickred', 'brick', 'limestone') for a, lo, hi in ((21, D, 3), (13.5, 3, 7), (6.4, 7, 12))]; turned(m, 0, 0, [(3.4, 12), (2.7, 30), (3.4, 30.4), (3.2, z)], 'brickred', 8); cyl(m, (0, 0, z), (0, 0, z+9), .16, 'white', n=4); m.poly([(0, 0, z+9), (0, 6, z+8.6), (0, 6, z+4.8), (0, 0, z+5)], 'vermilion'); return m
def governor(): m = Model(); slab(m, 20, 0, 70, 60, 'lawn', .4); hall(m, 0, 0, 15, 32, 19, 5, 'ochre', 'win', 'slate', 6); box(m, 13, 0, 6, 11, D, 21, 'ochre', 'win', 'slate'); [box(m, 19.6, y, .7, .9, D, 17, 'limestone', '') for y in range(-10, 11, 4)]; pediment(m, 17, 0, 3, 11, 21, 4, 'limestone'); m.poly([(20, -7, 5), (36, -7, .5), (36, 7, .5), (20, 7, 5)], 'limestone', 'board'); [tree(m, x, s*48, 6, 7, 'leaf2') for x in (-20, 10, 40, 70) for s in (1, -1)]; return m
def literature():
    """The Temple of Literature: five walled courts one behind the other."""
    m = Model(); slab(m, 0, 0, 152, 36, 'lawn', .4); [box(m, 0, s*36, 152, .7, D, 3, 'brickred', 'brick', 'terracotta') for s in (1, -1)]; [box(m, x, 0, .7, 36, D, 3, 'brickred', 'brick', 'terracotta') for x in (-152, -84, -30, 26, 82, 152)]; [pavilion(m, x, 0, a, b, 0, h, u, 'ironbrown', 'terracotta', .6) for x, a, b, h, u in ((152, 4, 9, 6, 4), (82, 4, 7, 4, 3), (26, 4, 5, 6, 4), (-30, 4, 7, 4, 3), (-58, 9, 22, 6, 6), (-84, 8, 20, 6, 6), (-134, 7, 17, 8, 6))]; m.poly([(-20, -14, .6), (16, -14, .6), (16, 14, .6), (-20, 14, .6)], 'glass'); [tree(m, x, s*24, 5, 6, 'leaf2') for x in range(-140, 150, 28) for s in (1, -1)]; return m
def thermal():
    """A power station of the 1930s and 50s: brick boiler house, tall stacks, coal at the back."""
    m = Model(); hall(m, 10, 0, 18, 44, 22, 5, 'ochre', 'win', 'zinc'); box(m, -18, 0, 12, 40, D, 31, 'brickred', 'win', 'conc'); [chimney(m, -40, y, 3.6, 62, 'brickred') for y in (-26, 0, 26)]; prism(m, [(-86, -36), (-54, -36), (-54, 36), (-86, 36)], [(-71, -28), (-69, -28), (-69, 28), (-71, 28)], 0, 9, 'soot', ''); [cyl(m, (44, y, 0), (44, y, 13), 7, 'greywall', 'rib', 10, 5) for y in (-24, 0, 24)]; return m
def cement():
    """The cement works of Haiphong: kilns, silos and a white skyline of stacks."""
    m = Model(); [hall(m, 0, y, 58, 11, 17, 5, 'greywall', 'rib', 'zinc') for y in (-36, -8)]; [cyl(m, (-50+i*15, 26, D), (-50+i*15, 26, 30), 6.6, 'greywall', '', 10) for i in range(6)]; m.box((-58, 23, 30), (34, 29, 34), 'greywall', 'win'); [chimney(m, x, -60, 3.4, h, 'greywall') for x, h in ((-44, 58), (-16, 70), (12, 64), (40, 72))]; m.box((38, -4, 8), (78, 0, 26), 'greywall', 'rib'); return m
def steelworks():
    """Thai Nguyen: blast furnaces with their stoves, the casting sheds, a cooling tower."""
    m = Model()
    for x in (-60, -10, 40): turned(m, x, -20, [(8, D), (8, 9), (10, 14), (6, 34), (4, 38), (4, 46)], 'ironbrown', 10); [turned(m, x+18, -30+i*11, [(3.8, D), (3.8, 28), (.3, 32)], 'ironbrown', 8) for i in range(3)]; cyl(m, (x, -20, 46), (x+18, -40, 20), 1.4, 'ironbrown', '', 5); chimney(m, x+30, -48, 2.6, 60, 'brickred')
    [hall(m, x, 34, 34, 13, 17, 5, 'greywall', 'rib', 'zinc') for x in (-60, 12)]; hall(m, -24, 66, 74, 13, 15, 5, 'greywall', 'rib', 'zinc'); turned(m, 92, 40, [(20, D), (13.4, 32), (14.6, 46)], 'greywall', 14); return m
def rampart(): return prism_wall(250, 13, 6.4)
def prism_wall(n, w, h): m = Model(); h0 = D-3; prism(m, [(-n/2, -w), (n/2, -w), (n/2, w), (-n/2, w)], [(-n/2, -w+3), (n/2, -w+3), (n/2, w-1), (-n/2, w-1)], h0, h, 'brickred', 'brick'); m.poly([(-n/2, -w+3, h+.02), (n/2, -w+3, h+.02), (n/2, w-1, h+.02), (-n/2, w-1, h+.02)], 'lawn'); [m.box((x, -w+3, h), (x+5, -w+4, h+1.4), 'brickred', 'brick') for x in range(-n//2, n//2, 10)]; return m
def walltower(): m = Model(); box(m, 0, 0, 12, 12, D-3, 7.4, 'brickred', 'brick', 'limestone'); [box(m, 0, s*12.2, 2.4, .3, 0, 4.6, 'cowlblack', '') for s in (1, -1)]; pavilion(m, 0, 0, 7, 5, 7, 4.2, 3, 'ochre', 'terracotta', .3); eaves(m, 0, 0, 4, 3, 15.6, 2.4, 'terracotta', 1); return m
def hue():
    """The heart of the citadel of Hue: the great flag tower, the Noon Gate, the lake and the hall of Supreme Harmony, the walls of the Forbidden City. +x looks at the river."""
    m = Model(); slab(m, 0, 0, 236, 150, 'lawn', .4); [box(m, 196, 0, a, b, lo, hi, 'greywall', 'brick', 'limestone') for a, b, lo, hi in ((24, 48, D, 6), (18, 38, 6, 12), (12, 26, 12, 17.5))]; cyl(m, (196, 0, 17), (196, 0, 54), .5, 'white', n=5); m.poly([(196, 0, 53), (196, 11, 52), (196, 11, 45), (196, 0, 46)], 'goldtile')
    box(m, 90, 0, 8, 29, D, 6, 'limestone', 'brick'); [box(m, 97, s*24, 14, 5, D, 6, 'limestone', 'brick') for s in (1, -1)]; [box(m, 98.2, y, .3, 1.8, 0, 4.4, 'cowlblack', '') for y in (-10, 0, 10)]; pavilion(m, 90, 0, 6, 18, 6, 4, 3, 'vermilion', 'goldtile', .4); box(m, 90, 0, 4, 12, 12, 15, 'vermilion', 'win'); eaves(m, 90, 0, 4, 12, 15, 4, 'goldtile', 2); [pavilion(m, 99, s*24, 9, 4, 6, 3.4, 3, 'vermilion', 'copper', .3) for s in (1, -1)]
    [m.poly([(56, s*8-(s < 0)*48, .6), (76, s*8-(s < 0)*48, .6), (76, s*8+(s > 0)*48, .6), (56, s*8+(s > 0)*48, .6)], 'glass') for s in (1, -1)]; pavilion(m, 28, 0, 14, 23, 0, 6, 6, 'vermilion', 'goldtile', 2.4); [pavilion(m, x, y, a, b, 0, 5, 5, 'vermilion', 'goldtile' if y == 0 else 'copper', 1) for x, y, a, b in ((-20, 0, 9, 18), (-62, 0, 10, 20), (-104, 0, 9, 16), (-20, 38, 12, 6), (-20, -38, 12, 6), (-70, 60, 14, 8), (-70, -60, 14, 8), (30, 96, 18, 9), (30, -96, 18, 9), (-120, 80, 12, 8), (-120, -80, 12, 8))]
    [box(m, -54, s*128, 144, 1.2, D, 6, 'brickred', 'brick') for s in (1, -1)]; [box(m, x, s*(78 if x > 0 else 64), 1.2, 50 if x > 0 else 64, D, 6, 'brickred', 'brick') for x in (90, -198) for s in (1, -1)]; [tree(m, x, y, 6, 6, 'leaf2') for x in (-170, -140, -40, 8, 60) for y in (-108, 108)]; return m
def thienmu(): m = Model(); slab(m, -10, 0, 66, 26, 'lawn', .6); tiers(m, 32, 0, 5.4, 7, 19, 3, 'pinkwall', 'limestone', 8, .92, .8); [pavilion(m, 14, s*14, 4, 4, 0, 4, 3, 'ochre', 'terracotta', .4) for s in (1, -1)]; pavilion(m, -26, 0, 10, 15, 0, 5, 5, 'ironbrown', 'terracotta', .8); [tree(m, x, s*22, 5, 7, 'pine' if False else 'leaf2') for x in (-60, -40, 0) for s in (1, -1)]; return m
def thatphanom(): m = Model(); slab(m, 0, 0, 44, 44, 'limestone', .8); [box(m, 0, 0, a, a, lo, hi, 'white', '', 'goldtile') for a, lo, hi in ((26, .8, 3), (18, 3, 6), (8.4, 6, 16), (7, 16, 25))]; prism(m, [(-6, -6), (6, -6), (6, 6), (-6, 6)], [(-2.4, -2.4), (2.4, -2.4), (2.4, 2.4), (-2.4, 2.4)], 25, 36, 'white', ''); turned(m, 0, 0, [(2.4, 36), (3.4, 40), (1.2, 48), (.1, 57)], 'gilt', 4); hall(m, -36, 0, 5, 14, 6, 6, 'white', 'win', 'vermilion'); [hall(m, 0, s*40, 34, 2.6, 4, 2, 'white', 'shop', 'vermilion') for s in (1, -1)]; return m
def phatdiem(): m = Model(); slab(m, 0, 0, 110, 50, 'lawn', .4); box(m, 62, 0, 9, 12, D, 12, 'greywall', 'tower'); [eaves(m, 62, y, 4, 3.4, z, 4, 'terracotta', 1.6) for y, z in ((0, 20), (9, 13), (-9, 13))]; box(m, 62, 0, 3.6, 3.6, 12, 20, 'greywall', 'win'); hall(m, -10, 0, 38, 11, 11, 7, 'ironbrown', 'win', 'terracotta'); [box(m, 29, y, 2.4, 2.4, D, 14, 'greywall', 'tower') and eaves(m, 29, y, 2.6, 2.6, 14, 3, 'terracotta', 1.4) for y in (-9, 0, 9)]; [hall(m, x, s*32, 12, 5, 7, 4, 'greywall', 'win', 'terracotta') for x in (-34, 6) for s in (1, -1)]; return m
def colstation(): m = Model(); slab(m, 16, 0, 40, 62); hall(m, 0, 0, 9, 18, 15, 5, 'ochre', 'win', 'slate', 5); [hall(m, 0, s*37, 7, 20, 9, 4, 'ochre', 'win', 'terracotta', 4) for s in (1, -1)]; [box(m, -16, s*30, 4, 30, 4, 4.5, 'zinc', 'rib') for s in (1, -1)]; [hall(m, -26+i*-6, 10*i-20, 1.5, 32, 3, .5, 'vermilion' if i % 2 else 'copper', 'win', 'zinc') for i in range(3)]; return m
# ---- landmarks: the islands
def mission(): m = Model(); slab(m, 0, 0, 40, 30, 'lawn', .4); hall(m, -4, 0, 20, 7, 9, 6, 'white', 'win', 'vermilion'); [box(m, 17, s*7, 2.6, 2.6, D, 17, 'white', 'tower') and spike(m, 17, s*7, 2.8, 17, 24, 'vermilion') for s in (1, -1)]; [hall(m, x, s*24, 11, 4, 4.4, 3, 'white', 'win', 'tinroof') for x in (-22, 8) for s in (1, -1)]; return m
def residency():
    """Government House: a long bungalow on posts with a veranda all round, lawns and a flagstaff."""
    m = Model(); slab(m, 6, 0, 46, 36, 'lawn', .5); m.box((-13, -23, 2.6), (13, 23, 3), 'jungleplank', 'board'); [cyl(m, (x, y, D), (x, y, 7), .25, 'white', n=4) for x in (-12.4, 12.4) for y in range(-22, 23, 6)]; box(m, 0, 0, 8.4, 18, 3, 7.4, 'white', 'win'); roof(m, 0, 0, 14.5, 24.5, 7, 6.4, 'tinroof', 9); m.poly([(13, -3, 3), (20, -3, .6), (20, 3, .6), (13, 3, 3)], 'jungleplank', 'board'); cyl(m, (36, 0, 0), (36, 0, 17), .15, 'white', n=4); [tree(m, x, s*32, 4, 7) for x in (-26, 0, 28) for s in (1, -1)]; return m
def quay(): 
    """A timber wharf with its sheds: +x goes out to sea."""
    m = Model(); m.box((-30, -9, 1.8), (150, 9, 2.6), 'jungleplank', 'board'); m.box((110, -46, 1.8), (150, 46, 2.6), 'jungleplank', 'board'); [cyl(m, (x, y, -9), (x, y, 1.9), .5, 'bark', n=5) for x in range(-20, 151, 17) for y in (-8, 8)]; [cyl(m, (x, y, -9), (x, y, 1.9), .5, 'bark', n=5) for x in (112, 148) for y in (-44, -28, 28, 44)]; [m.box((116, s*26-13, 2.6), (130, s*26+13, 7), 'tinroof', 'rib') for s in (1, -1)]; [roof(m, 123, s*26, 8, 14, 7, 2.6, 'tinroof') for s in (1, -1)]; m.box((-34, -30, 0), (-14, -12, 6), 'greywall', 'rib'); roof(m, -24, -21, 11, 10, 6, 3, 'tinroof'); return m
# ---- landmarks: the far north
def ishavskirke():
    """The Arctic Cathedral at Tromso, 1965: eleven leaning frames of white concrete, tallest at the west door, a wall of glass at each end."""
    m = Model(); slab(m, 0, 0, 34, 22)
    for i in range(11): x = 22-i*4.2; h = 35-i*1.9 if i < 6 else 22+(i-6)*1.2; w = h*.42; prism(m, [(x-2.2, -w), (x+2.2, -w), (x+2.2, w), (x-2.2, w)], [(x-2.2+.6, -.3), (x+2.2+.6, -.3), (x+2.2+.6, .3), (x-2.2+.6, .3)], D, h, 'chalkwall', 'conc')
    m.poly([(24.4, -12.5, 1), (24.4, 12.5, 1), (24.9, .2, 32)], 'glass', 'panes'); m.poly([(-22.4, 10, 1), (-22.4, -10, 1), (-21.8, 0, 26)], 'glass', 'panes'); return m
def bodokirke():
    """Bodo cathedral of 1956: a long nave under one roof and a slender tower standing by itself."""
    m = Model(); slab(m, 0, 0, 36, 24); hall(m, -4, 0, 26, 10, 9, 9, 'greywall', 'win', 'snowfall'); box(m, 18, 17, 2.6, 2.6, D, 34, 'greywall', 'tower'); spike(m, 18, 17, 2.8, 34, 38, 'copper'); return m
def brygge():
    """A fishing harbour: red boathouses on piles, white houses behind, racks for drying cod. +x goes out to sea."""
    m = Model(); m.box((-14, -70, 1.8), (16, 70, 2.6), 'jungleplank', 'board'); [cyl(m, (x, y, -9), (x, y, 1.9), .4, 'bark', n=5) for x in (-2, 6, 14) for y in range(-66, 70, 12)]
    for i, y in enumerate(range(-60, 61, 20)): c = ('falured', 'falured', 'ochre', 'chalkwall')[i*3 % 4]; h = 7+(i*2 % 3); box(m, -1, y, 9, 6, 2.6, 2.6+h, c, 'win'); roof(m, -1, y, 9.6, 6.6, 2.6+h, 4, 'snowfall')
    m.box((16, -5, 1.8), (62, 5, 2.6), 'jungleplank', 'board'); [cyl(m, (x, y, -9), (x, y, 1.9), .4, 'bark', n=5) for x in range(22, 62, 9) for y in (-4, 4)]; return m
def alyosha():
    """The soldier above Murmansk, unveiled in October 1974: thirty-five metres of concrete on a base of seven, looking west."""
    m = Model(); slab(m, 8, 0, 46, 26, 'courtyard', 1); box(m, 0, 0, 9, 9, D, 7, 'greywall', 'conc'); prism(m, [(-6, -7), (6, -7), (6, 7), (-6, 7)], [(-4, -4.6), (4, -4.6), (4, 4.6), (-4, 4.6)], 7, 33, 'greywall', 'conc'); cyl(m, (0, 0, 33), (0, 0, 36), 1.5, 'greywall', n=8); dome(m, 0, 0, 36, 3.2, 4, 'greywall', 10); turned(m, 0, 0, [(3.6, 36.2), (3.4, 38)], 'greywall', 10); [cyl(m, (0, s*5, 30), (2, s*6.4, 19), 1.5, 'greywall', '', 6) for s in (1, -1)]; cyl(m, (-2, 5.6, 14), (-3, 6.4, 41), .5, 'greywall', '', 5); prism(m, [(28, -4), (36, -4), (36, 4), (28, 4)], [(34, -3), (36, -3), (36, 3), (34, 3)], .8, 9, 'greywall', 'conc'); return m
def smelter():
    """The nickel works at Monchegorsk and Nikel: black halls under tall chimneys, heaps of slag, no tree left alive round them."""
    m = Model(); [hall(m, x, 0, 26, 44, 24, 6, 'ironbrown', 'rib', 'soot') for x in (-92, -34, 24)]; box(m, 70, -20, 18, 26, D, 40, 'brickred', 'win', 'soot'); [chimney(m, x, y, 5.4, h, 'greywall', True) for x, y, h in ((-80, 66, 110), (-20, 70, 124), (40, 66, 104))]; m.box((-84, 40, 26), (44, 45, 31), 'ironbrown', 'rib'); [cyl(m, (x, 42, 28), (x, 66, 16), 2.2, 'ironbrown', '', 6) for x in (-80, -20, 40)]; [turned(m, 96, y, [(24, D), (9, 13), (.5, 15)], 'soot', 9) for y in (34, 74)]; return m
def kirunagruva():
    """The iron mine at Kiruna: the great concrete headframe on its hill and the crushing plant."""
    m = Model(); box(m, 0, 0, 13, 17, D, 72, 'tilewall', 'win', 'snowfall'); box(m, 2, 0, 14, 18, 56, 72.6, 'greywall', 'panes', 'snowfall'); box(m, -40, 10, 28, 16, D, 30, 'brickred', 'win', 'snowfall'); m.poly([(-14, -3, 60), (-90, -3, 12), (-90, 3, 12), (-14, 3, 60)], 'zinc', 'rib'); m.poly([(-14, 3, 56), (-90, 3, 8), (-90, -3, 8), (-14, -3, 56)], 'zinc', 'rib'); [m.poly([(-14, s*3, 60), (-90, s*3, 12), (-90, s*3, 8), (-14, s*3, 56)][::s], 'zinc', 'rib') for s in (1, -1)]; box(m, -102, 0, 13, 12, D, 22, 'greywall', 'rib', 'snowfall'); return m
def kirunakyrka():
    """The church at Kiruna, 1912: red shingles stepping up like a Sami hut, with its bell tower beside it."""
    m = Model(); slab(m, 0, 0, 34, 28, 'snowfall', .5); box(m, 0, 0, 18, 15, D, 5, 'falured', 'win'); roof(m, 0, 0, 19, 16, 5, 9, 'snowfall', 8); box(m, 0, 0, 9, 7, 9, 15, 'falured', 'win'); roof(m, 0, 0, 10, 8, 15, 11, 'snowfall', 3); box(m, 24, 20, 3.4, 3.4, D, 13, 'falured', ''); spike(m, 24, 20, 4, 13, 22, 'snowfall'); [spruce(m, x, y, 9) for x, y in ((-28, -20), (-28, 18), (26, -20))]; return m
def morvokzal():
    """The sea terminal and the fishing port of Murmansk: sheds, portal cranes, railway wagons on the quay."""
    m = Model(); slab(m, 0, 0, 160, 46, 'courtyard', 1); box(m, 0, 18, 26, 10, D, 14, 'tilewall', 'win', 'snowfall'); box(m, 0, 18, 6, 6, 14, 27, 'tilewall', 'win'); spike(m, 0, 18, 1.4, 27, 42, 'zinc'); [hall(m, x, 20, 28, 11, 10, 4, 'greywall', 'rib', 'snowfall') for x in (-112, -56, 60, 118)]; [m.box((x, 3, .9), (x+13, 6, 4.4), 'falured' if x % 4 else 'soot', 'rib') for x in range(-150, 150, 15)]
    for x in (-120, -72, -28, 32, 84, 134): [cyl(m, (x+a*5, -30+b*5, 1), (x+a*2, -30+b*2, 20), .6, 'steelwork', '', 4) for a, b in square(0, 0, 1)]; box(m, x, -30, 4, 4, 20, 27, 'steelwork', 'win'); cyl(m, (x+2, -32, 25), (x+16, -62, 47), .8, 'steelwork', '', 4); cyl(m, (x+16, -62, 47), (x+16, -62, 14), .15, 'cowlblack', '', 4)
    return m
# ---- landmarks: England
def keepcastle(z=34, mat='flint'):
    m = Model(); slab(m, 0, 0, 58, 50, 'lawn', 1); box(m, -18, 0, 12, 12, D, z, mat, 'win'); [box(m, -18+a, b, 3, 3, D, z+4, mat, '') for a, b in square(0, 0, 11)]; q = [(54*math.cos(i*math.tau/10), 46*math.sin(i*math.tau/10)) for i in range(10)]
    for (a, b), (c, d) in zip(q, q[1:]+q[:1]): k = math.hypot(c-a, d-b); u, v = -(d-b)/k*1.4, (c-a)/k*1.4; p = [(a-u, b-v), (c-u, d-v), (c+u, d+v), (a+u, b+v)]; prism(m, p, p, -9, 9, mat, 'bags')
    [cyl(m, (a, b, -9), (a, b, 12.5), 4, mat, 'bags', 8) for a, b in q[::2]]; return m
def exeter(): m = minster(117, 26, 21, 7, mat='portland', top='lead', arms=1.2); [box(m, -9, s*20, 6, 6, D, 40, 'portland', 'tower') and pinnacles(m, square(-9, s*20, 5), 1, 40, 46, 'portland') for s in (1, -1)]; return m
def oxford():
    """The middle of Oxford: the round Radcliffe Camera between St Mary's spire, All Souls with its twin towers and the Bodleian."""
    m = Model(); S = 'stock'; slab(m, 0, 0, 40, 58, 'lawn', .5); cyl(m, (0, 0, D), (0, 0, 22), 13.4, S, 'win', 16); [cyl(m, (12.6*math.cos(t), 12.6*math.sin(t), 7), (12.6*math.cos(t), 12.6*math.sin(t), 20), .9, S, n=5) for t in (i*math.tau/16 for i in range(16))]; dome(m, 0, 0, 22, 12.6, 14, 'lead', 16); turned(m, 0, 0, [(2.4, 35), (2.4, 39), (.2, 43)], 'lead', 8)
    hall(m, 0, -50, 26, 7, 17, 4, S, top='lead'); box(m, 0, -41, 4.4, 4.4, D, 30, S, 'tower'); pinnacles(m, square(0, -41, 4), 1.2, 30, 38, S); turned(m, 0, -41, [(3.6, 30), (.1, 57)], S, 8); court(m, 60, 0, 24, 28, 6, 13, S, 'lead', 2); [box(m, 44, s*7, 3, 3, D, 28, S, 'tower') and spike(m, 44, s*7, 3, 28, 42, S) for s in (1, -1)]; court(m, -4, 66, 27, 24, 6, 15, S, 'lead', 2); box(m, -30, 66, 4, 5, D, 26, S, 'tower'); court(m, -56, 0, 24, 28, 6, 12, S, 'lead', 2); return m
def kings():
    """King's College Chapel with the great court of Cambridge beside it."""
    m = Model(); S = 'limestone'; slab(m, 0, -40, 60, 66, 'lawn', .5); hall(m, 0, 16, 44, 7, 27, 3, S, 'tower', 'lead'); pinnacles(m, [(x, 16+s*8) for x in range(-40, 41, 8) for s in (1, -1)], 1.1, 12, 34, S); [cyl(m, (a, 16+b, D), (a, 16+b, 38), 2, S, '', 8) and spike(m, a, 16+b, 2, 38, 45, S) for a, b in square(0, 0, 44, 8)]; hall(m, -14, -44, 7, 44, 15, 3, S, top='lead'); hall(m, 20, -90, 30, 7, 14, 4, S, top='slate'); box(m, 46, -34, 3, 48, D, 9, S, 'win'); box(m, 46, -34, 5, 6, D, 14, S, 'tower'); dome(m, 46, -34, 14, 4, 7, S, 8); return m
def brighton():
    """The Royal Pavilion: onion domes and minarets on the south coast."""
    m = Model(); S = 'limestone'; slab(m, 16, 0, 40, 62, 'lawn', .4); box(m, 0, 0, 13, 48, D, 11, S, 'win', S); on = lambda x, y, z, r, h: turned(m, x, y, [(r*.7, z), (r, z+h*.22), (r*.92, z+h*.42), (r*.4, z+h*.66), (.1, z+h)], S, 12)
    cyl(m, (4, 0, 11), (4, 0, 18), 7.6, S, 'win', 12); on(4, 0, 18, 9.4, 23); [cyl(m, (4, s*22, 11), (4, s*22, 14), 5, S, 'win', 12) and on(4, s*22, 14, 6, 15) for s in (1, -1)]; [turned(m, 0, s*42, [(8, 11), (.4, 28)], S, 10) for s in (1, -1)]; [cyl(m, (x, y, D), (x, y, 22), .9, S, '', 6) and on(x, y, 22, 1.4, 5) for x in (-12, 13) for y in (-47, -34, -14, 14, 34, 47)]; [tree(m, 44, y, 4, 5) for y in (-44, 0, 44)]; return m
def pier():
    """A seaside pier: +x goes out to sea, to the pavilion at its head."""
    m = Model(); m.box((-26, -8, 5), (500, 8, 5.8), 'jungleplank', 'board'); m.box((380, -28, 5), (500, 28, 5.8), 'jungleplank', 'board'); [cyl(m, (x, y, -10), (x, y, 5), .4, 'steelwork', '', 4) for x in range(-10, 500, 20) for y in (-7, 7)]; [cyl(m, (x, y, -10), (x, y, 5), .4, 'steelwork', '', 4) for x in range(385, 500, 22) for y in (-26, 26)]; hall(m, 440, 0, 34, 17, 14, 5, 'white', 'win', 'copper', 4)
    [cyl(m, (440+a, b, 5.8), (440+a, b, 18), 4, 'white', 'win', 8) and dome(m, 440+a, b, 18, 4.4, 6, 'copper', 8) for a, b in square(0, 0, 32, 16)]; dome(m, 440, 0, 17, 9, 9, 'copper', 12); hall(m, 180, 0, 22, 6, 11, 3, 'white', 'panes', 'copper'); [box(m, -20, s*9, 4, 4, 0, 13, 'white', 'win') and dome(m, -20, s*9, 13, 4, 5, 'copper', 8) for s in (1, -1)]; m.p = [q for q in m.p]; return m
def willstower(): m = Model(); hall(m, -24, 0, 24, 14, 18, 5, 'gothic', 'win', 'lead'); box(m, 8, 0, 8, 8, D, 48, 'gothic', 'tower'); pinnacles(m, square(8, 0, 7.4), 1.4, 48, 58, 'gothic'); turned(m, 8, 0, [(6.4, 48), (6, 62), (1, 66)], 'gothic', 8); return m
def civiccentre(): m = Model(); S = 'portland'; slab(m, 0, 0, 74, 66, 'lawn', .4); court(m, 0, 0, 62, 52, 9, 13, S, 'lead', 2); box(m, 0, 30, 5, 5, D, 38, S, 'tower'); prism(m, [(-5, 25), (5, 25), (5, 35), (-5, 35)], [(-.4, 29.6), (.4, 29.6), (.4, 30.4), (-.4, 30.4)], 38, 50, 'copper', 'tiles'); pillars(m, [(63, y) for y in range(-16, 17, 5)], 1, 0, 12, S); return m
def dockyard():
    """A naval dockyard: the long storehouses, dry docks, and the great hammerhead crane."""
    m = Model(); slab(m, 0, 0, 170, 84, 'courtyard', 1); [hall(m, x, -58, 36, 9, 13, 5, 'brickred', 'win', 'slate') for x in (-120, -34, 52)]; [m.poly([(x-62, y-9, 1.1), (x+62, y-9, 1.1), (x+62, y+9, 1.1), (x-62, y+9, 1.1)], 'glass') for x, y in ((-84, 4), (-84, 40), (60, 40))]; hall(m, 60, 0, 58, 13, 20, 6, 'greywall', 'rib', 'zinc'); [cyl(m, (138+a, 40+b, 0), (138+a*.4, 40+b*.4, 52), 1., 'steelwork', '', 4) for a, b in square(0, 0, 9)]; m.box((84, 37, 52), (172, 43, 57), 'steelwork', 'panes'); m.box((166, 35, 46), (178, 45, 58), 'steelwork', 'rib'); m.box((130, 35, 57), (146, 45, 63), 'steelwork', 'win'); [cyl(m, (x, 72, 0), (x, 72, 24), 1.1, 'steelwork', '', 4) and cyl(m, (x, 72, 22), (x+15, 84, 40), .6, 'steelwork', '', 4) for x in (-130, -60, 10, 76)]; chimney(m, 4, -30, 2.6, 46); return m
# ---- landmarks: France and Belgium
def eiffel():
    m = Model(); I = 'ironbrown'; z = [(0, 62.5), (57, 33), (115, 19), (170, 9.4), (225, 5.6), (276, 4)]
    for (a, r), (b, q) in zip(z, z[1:]):
        for s, t in square(0, 0, 1):
            if b <= 115: w, v = (12.5, 8) if a == 0 else (8, 5.6); p = lambda k, u: [(s*k, t*k), (s*(k-u), t*k), (s*(k-u), t*(k-u)), (s*k, t*(k-u))][::int(s*t)]; prism(m, p(r, w), p(q, v), a-(5 if a == 0 else 0), b, I, 'panes')
        if a >= 115: prism(m, [(-r, -r), (r, -r), (r, r), (-r, r)], [(-q, -q), (q, -q), (q, q), (-q, q)], a, b, I, 'panes')
    for u, v in ((1, 0), (-1, 0), (0, 1), (0, -1)):        # the four arches
        g = [(38*math.cos(t), 14+25*math.sin(t)) for t in (i*math.pi/8 for i in range(9))]; [m.poly([(u*52+v*c, v*52+u*c, d), (u*52+v*e, v*52+u*e, f), (u*50+v*e*1.06, v*50+u*e*1.06, f+4), (u*50+v*c*1.06, v*50+u*c*1.06, d+4)], I) for (c, d), (e, f) in zip(g, g[1:])]
    box(m, 0, 0, 35, 35, 55, 60, I, 'panes'); box(m, 0, 0, 20.4, 20.4, 113, 118, I, 'panes'); box(m, 0, 0, 8, 8, 275, 280, I, 'win'); turned(m, 0, 0, [(4, 280), (3.6, 288), (1.4, 294), (.4, 300), (.2, 312)], I, 6); [slab(m, s*50, t*50, 15, 15, 'limestone', 2) for s, t in square(0, 0, 1)]; [tree(m, -110-i*22, s*44, 5, 6) for i in range(6) for s in (1, -1)]; slab(m, -160, 0, 78, 34, 'lawn', .5); return m
def triomphe(): m = Model(); S = 'limestone'; turned(m, 0, 0, [(118, 0), (118, .5), (.1, .6)], 'courtyard', 20); [box(m, a*7.5, b*16, 7, 6.4, D, 30, S, 'conc') for a, b in square(0, 0, 1)]; box(m, 0, 0, 11, 22.4, 29, 50, S, 'conc'); box(m, 0, 0, 11.8, 23.2, 39, 41, S, ''); [tree(m, 104*math.cos(t), 104*math.sin(t), 5, 6) for t in (i*math.tau/12+.26 for i in range(12))]; return m
def sacrecoeur(): m = Model(); S = 'white'; slab(m, 24, 0, 58, 34, 'lawn', .6); box(m, 0, 0, 40, 17, D, 24, S, 'win', S); box(m, 0, 0, 24, 25, D, 24, S, 'win', S); [cyl(m, (a, b, 24), (a, b, 33), 5.4, S, 'win', 10) and turned(m, a, b, [(5.6, 33), (5, 39), (3, 45), (.2, 50)], S, 10) for a, b in square(0, 0, 17)]; cyl(m, (0, 0, 24), (0, 0, 52), 9.4, S, 'win', 14); turned(m, 0, 0, [(10, 52), (9.4, 60), (6.4, 69), (2, 75), (2, 79), (.1, 83)], S, 14); box(m, -42, 0, 6.5, 6.5, D, 70, S, 'tower'); turned(m, -42, 0, [(6, 70), (4.6, 78), (.1, 91)], S, 8); box(m, 42, 0, 3, 12, D, 17, S, 'win'); return m
def louvre():
    """The Louvre: the square court, and the long wings along the river and the Rue de Rivoli. +x looks at the Tuileries."""
    m = Model(); S = 'limestone'; court(m, -200, 0, 66, 66, 9, 24, S, 'zinc', 7); [hall(m, 60, s*(74 if s > 0 else 74), 210, 9, 23, 7, S, 'win', 'zinc') for s in (1, -1)]; [hall(m, 0, s*46, 72, 20, 22, 7, S, 'win', 'zinc') for s in (1, -1)]; [box(m, x, s*74, 12, 13, D, 30, S, 'win') and roof(m, x, s*74, 12, 13, 30, 12, 'zinc', 5) for x in (-60, 80, 262) for s in (1, -1)]; [box(m, a, b, 11, 11, D, 28, S, 'win') and roof(m, a, b, 11, 11, 28, 12, 'zinc', 7) for a, b in ((-134, 0), (-266, 0), (-200, 62), (-200, -62))]; box(m, 128, 0, 5, 10, D, 18, S, 'conc'); slab(m, 180, 0, 46, 56, 'lawn', .4); return m
def invalides(): m = Model(); S = 'limestone'; [court(m, 34, y, 62, 44, 8, 17, S, 'slate', 6) for y in (-46, 46)]; hall(m, 98, 0, 8, 92, 17, 7, S, 'win', 'slate'); hall(m, -30, 0, 36, 10, 20, 6, S, 'win', 'slate'); box(m, -84, 0, 27, 27, D, 30, S, 'tower', 'lead'); cyl(m, (-84, 0, 30), (-84, 0, 55), 14, S, 'win', 16); dome(m, -84, 0, 55, 14, 27, 'gilt', 16); turned(m, -84, 0, [(3.4, 80), (3, 92), (.1, 107)], 'gilt', 8); slab(m, 180, 0, 72, 70, 'lawn', .4); return m
def garnier(): m = Model(); S = 'limestone'; slab(m, 0, 0, 84, 54); box(m, 0, 0, 66, 34, D, 24, S, 'win', 'copper'); box(m, 60, 0, 12, 36, D, 30, S, 'tower', 'zinc'); pillars(m, [(73, y) for y in range(-32, 33, 8)], 1.2, 9, 24, S); hall(m, -24, 0, 22, 20, 40, 14, S, 'win', 'copper'); cyl(m, (18, 0, 24), (18, 0, 38), 18, S, 'win', 16); dome(m, 18, 0, 38, 18.6, 13, 'copper', 16); [dome(m, 0, s*42, 18, 9, 9, 'copper', 12) or None for s in (1, -1)]; [cyl(m, (0, s*42, D), (0, s*42, 18), 9, S, 'win', 12) for s in (1, -1)]; [box(m, 66, s*32, 2, 2, 30, 38, 'gilt', '') for s in (1, -1)]; return m
def pantheon(): m = Model(); S = 'limestone'; slab(m, 8, 0, 66, 50); box(m, 0, 0, 48, 14, D, 25, S, 'conc', 'lead'); box(m, -4, 0, 14, 41, D, 25, S, 'conc', 'lead'); pillars(m, [(x, y) for x in (52, 58) for y in range(-15, 16, 6)], 1.1, 2, 21, S); box(m, 54, 0, 7, 17, 21, 24, S, ''); pediment(m, 54, 0, 7, 17, 24, 6, S); cyl(m, (-4, 0, 25), (-4, 0, 55), 11, S, 'win', 16); [cyl(m, (-4+14*math.cos(t), 14*math.sin(t), 33), (-4+14*math.cos(t), 14*math.sin(t), 46), .9, S, n=5) for t in (i*math.tau/16 for i in range(16))]; dome(m, -4, 0, 55, 11.4, 15, 'lead', 16); turned(m, -4, 0, [(2.6, 69), (2.4, 77), (.1, 83)], 'lead', 8); return m
def grandpalais(): m = Model(); hall(m, 0, 0, 20, 98, 26, 15, 'limestone', 'win', 'glass', 6); hall(m, -34, 0, 30, 18, 24, 12, 'limestone', 'win', 'glass'); box(m, 21, 0, 4, 92, D, 20, 'limestone', 'conc'); pillars(m, [(26, y) for y in range(-88, 89, 11)], 1, 2, 17, 'limestone'); dome(m, 0, 0, 36, 19, 15, 'glass', 16); cyl(m, (0, 0, 50), (0, 0, 60), .5, 'copper', n=5); return m
def obelisk(): m = Model(); slab(m, 0, 0, 100, 78, 'courtyard', .5); box(m, 0, 0, 1.8, 1.8, 0, 9, 'pinkwall', ''); prism(m, [(-1.3, -1.3), (1.3, -1.3), (1.3, 1.3), (-1.3, 1.3)], [(-.8, -.8), (.8, -.8), (.8, .8), (-.8, .8)], 9, 31, 'pinkwall', ''); spike(m, 0, 0, .8, 31, 33, 'gilt', ''); [turned(m, 0, s*44, [(8, 0), (8, 1), (3, 1.2), (3, 6), (.4, 8)], 'copper', 12) for s in (1, -1)]; return m
def montmichel():
    """Mont Saint-Michel: the rock in its bay, the village on the south side, the walls at the water, and the abbey with its spire 157 m above the sands."""
    m = Model(); g = lambda r, z, n=16: [(r*(1+.08*math.sin(3*i*math.tau/n+1))*math.cos(i*math.tau/n), r*(1+.08*math.sin(3*i*math.tau/n+1))*math.sin(i*math.tau/n), z) for i in range(n)]; s = [g(150, -6), g(146, 5), g(112, 26), g(76, 52), g(50, 74), g(42, 78)]
    for a, b, c in zip(s, s[1:], ('flint', 'leaf2', 'leaf', 'flint', 'flint')): [m.poly([a[i], a[(i+1) % 16], b[(i+1) % 16], b[i]], c, 'leaf' if c[:4] == 'leaf' else '') for i in range(16)]
    m.poly(s[-1], 'courtyard'); q = g(150, 0, 14)
    for (a, b, _), (c, d, _) in zip(q, q[1:]+q[:1]): k = math.hypot(c-a, d-b); u, v = -(d-b)/k*1.6, (c-a)/k*1.6; p = [(a-u, b-v), (c-u, d-v), (c+u, d+v), (a+u, b+v)]; a > -60 and prism(m, p, p, -6, 14, 'limestone', 'bags')
    [cyl(m, (a, b, -6), (a, b, 18), 6, 'limestone', 'bags', 8) for a, b, _ in q if a > -60]
    for i in range(26): t = -1.5+i*.12; r = 124-(i % 3)*17; hall(m, r*math.cos(t), r*math.sin(t), 5.4, 4.4, 24+(i % 3)*13, 5, ('limestone', 'daub', 'limestone')[i % 3], 'win', 'slate')
    hall(m, 0, 0, 36, 8, 98, 8, 'limestone', 'tower', 'slate'); [hall(m, 2, y, 30, 8, h, 5, 'limestone', 'tower', 'slate') for y, h in ((24, 92), (-22, 86))]; hall(m, -4, 0, 7, 20, 98, 7, 'limestone', 'win', 'slate'); box(m, -4, 0, 6, 6, 96, 118, 'limestone', 'tower'); pinnacles(m, square(-4, 0, 5.4), 1, 118, 125, 'limestone'); turned(m, -4, 0, [(5, 118), (1.6, 138), (.4, 152), (.1, 157)], 'zinc', 8); return m
def lisieux(): m = Model(); S = 'limestone'; slab(m, 20, 0, 80, 44, 'courtyard', .8); hall(m, 0, 0, 46, 13, 30, 7, S, 'win', 'zinc'); hall(m, -10, 0, 13, 29, 30, 7, S, 'win', 'zinc'); [box(m, 44, s*15, 5, 5, D, 44, S, 'tower') and dome(m, 44, s*15, 44, 5, 8, S, 8) for s in (1, -1)]; cyl(m, (-10, 0, 32), (-10, 0, 58), 14, S, 'win', 16); dome(m, -10, 0, 58, 14.4, 22, 'zinc', 16); turned(m, -10, 0, [(3.4, 79), (3, 88), (.1, 95)], S, 8); return m
def boulogne(): m = Model(); S = 'limestone'; hall(m, 8, 0, 44, 11, 24, 6, S, 'win', 'zinc'); [cyl(m, (50, s*12, D), (50, s*12, 32), 4, S, 'win', 10) and dome(m, 50, s*12, 32, 4.2, 6, 'zinc', 10) for s in (1, -1)]; cyl(m, (-42, 0, D), (-42, 0, 62), 15, S, 'win', 16); dome(m, -42, 0, 62, 14, 20, 'zinc', 16); turned(m, -42, 0, [(4, 80), (3.6, 92), (.1, 101)], S, 8); return m
def justice(): m = Model(); S = 'limestone'; slab(m, 0, 0, 92, 90); court(m, 0, 0, 78, 74, 22, 30, S, 'lead', 3); box(m, 0, 0, 40, 38, D, 38, S, 'tower', 'lead'); box(m, 74, 0, 10, 26, D, 42, S, 'conc', 'lead'); pillars(m, [(85, y) for y in range(-22, 23, 8)], 1.8, 4, 28, S); box(m, 84, 0, 4, 26, 28, 32, S, ''); pediment(m, 82, 0, 5, 26, 32, 9, S); box(m, 0, 0, 22, 22, 38, 60, S, 'tower'); cyl(m, (0, 0, 60), (0, 0, 80), 14, S, 'win', 16); dome(m, 0, 0, 80, 14, 14, 'gilt', 16); turned(m, 0, 0, [(3, 93), (2.4, 99), (.1, 104)], 'gilt', 8); return m
def grandplace():
    """The Grand-Place of Brussels: the town hall with its lace spire of 96 m, and the guild houses."""
    m = Model(); S = 'limestone'; slab(m, 40, 0, 36, 58); hall(m, -8, 0, 11, 50, 21, 13, S, 'tower', 'slate', 5); court(m, -40, 0, 24, 44, 8, 17, S, 'slate', 7); box(m, 0, 6, 5, 5, D, 46, S, 'tower'); turned(m, 0, 6, [(4.8, 46), (4.6, 62), (3, 72), (.1, 96)], S, 8); pinnacles(m, square(0, 6, 5), 1.1, 46, 56, S); [hall(m, 82, y, 9, 4.6, 19+(y % 3)*2, 7, ('limestone', 'stock', 'gothic')[y % 3], 'win', 'slate') for y in range(-46, 50, 10)]; [hall(m, x, s*62, 4.6, 8, 20+(x % 3)*2, 7, ('gothic', 'limestone', 'stock')[x % 3], 'win', 'slate') for x in range(20, 72, 10) for s in (1, -1)]; return m
def boerentoren(): m = Model(); S = 'limestone'; [box(m, 0, 0, a, b, lo, hi, S, 'win', 'conc') for a, b, lo, hi in ((24, 18, D, 36), (17, 13, 36, 58), (12, 10, 58, 80), (8, 7, 80, 95))]; return m
def twochurch(): return minster(72, 24, 17, 9, 38, 66, tw=4.6, top='slate')
CHURCH = dict(canterbury=lambda: minster(157, 24, 24, 8, 47, 0, 72, 0, 6, 7, 'limestone', 'lead'), salisbury=lambda: minster(134, 24, 25, 9, cross=68, flash=123, cw=6.4, mat='portland', top='lead'), winchester=lambda: minster(168, 25, 24, 9, cross=43, cw=8, mat='portland', top='lead'), norwich=lambda: minster(138, 22, 21, 7, cross=44, flash=96, cw=6.4, mat='limestone', top='lead'), rochester=lambda: minster(92, 20, 16, 6, cross=34, flash=48, cw=5, mat='flint', top='lead'), chichester=lambda: minster(120, 24, 19, 7, 29, 0, 40, 82, 5, 5, 'limestone', 'copper'), bristol=lambda: minster(92, 21, 16, 6, 38, 0, 41, 0, 4.6, 6, 'stock', 'lead'),
    notredame=lambda: minster(128, 40, 33, 10, 69, 0, 0, 96, 8, mat='limestone', arms=1.2), rouen=lambda: minster(137, 32, 28, 10, 78, 0, 60, 151, 7, 8, 'limestone', 'steelwork'), amiens=lambda: minster(145, 38, 42, 12, 65, 0, 0, 112, 7), beauvais=lambda: minster(72, 40, 48, 18, arms=1.45, top='slate'), chartres=lambda: minster(130, 36, 36, 11, 62, 109, tw=7, top='copper'), reims=lambda: minster(138, 34, 38, 12, 81, 0, tw=7.4), bayeux=lambda: minster(102, 24, 22, 8, 48, 75, 50, 79, 5, 6, top='slate'), lemans=lambda: minster(134, 34, 32, 10, one=True, west=30, arms=1.6), evreux=lambda: minster(108, 26, 24, 9, 42, 0, 44, 78, 6, 5, top='slate'), orleans=lambda: minster(136, 34, 32, 10, 88, 0, 0, 114, 8, top='slate'),
    abbayehommes=lambda: minster(110, 26, 22, 8, 50, 82, 38, 0, 5.4, 6, top='slate'), abbayedames=lambda: minster(84, 22, 19, 7, 32, 0, 30, 0, 5, 6, top='slate'), antwerp=lambda: minster(117, 48, 28, 12, 96, 123, tw=7, one=True, cross=40, top='slate', arms=1.4), gudula=lambda: minster(110, 30, 27, 10, 64, 0, tw=6.6, top='slate'), twochurch=twochurch,
    stjoseph=lambda: minster(64, 20, 17, 8, 31, 0, tw=4.6, mat='greywall', top='slate', arms=1.3, lights=False), vnchurch=lambda: minster(52, 16, 13, 7, 24, 34, tw=3.4, mat='ochre', top='terracotta', arms=1.2, lights=False), danangchurch=lambda: minster(56, 18, 14, 8, 32, 48, tw=4, one=True, mat='pinkwall', top='terracotta', arms=1.2, lights=False))
TOWN = dict(nordhus=nordhus, nordkontor=nordkontor, khrush=khrush, stalinka=stalinka, kombinat=kombinat, nordkirke=nordkirke, walkups=walkups, shoprow=shoprow, condos=condos, glasstower=glasstower, school=school, plant=plant, templeblock=templeblock, danwei=danwei, tubes=tubes, villas=villas, bureau=bureau, ktt=ktt, bazaar=bazaar, pagodayard=pagodayard, stores=stores, bungalows=bungalows, copra=copra, quonsets=quonsets, haussmann=haussmann, ilots=ilots, eglise=eglise)
MODELS = TOWN | dict(timberhouse=timberhouse, timberhouse2=lambda: timberhouse('ochre'), timberhouse3=lambda: timberhouse('chalkwall'), izba=lambda: timberhouse('jungleplank'), spruce=lambda: spruce(Model(), 0, 0), ishavskirke=ishavskirke, bodokirke=bodokirke, brygge=brygge, alyosha=alyosha, smelter=smelter, kirunagruva=kirunagruva, kirunakyrka=kirunakyrka, morvokzal=morvokzal, maison=maison, tubehouse=tubehouse, villa=villa) | {k+'_far': (lambda v=v: flatfar(v)) for k, v in FAR.items()} | CHURCH | dict(sky85=sky85, tallbank=tallbank, ckshall=ckshall, presidential=presidential, grandhotel=grandhotel, sunhall=sunhall, bigstation=bigstation, buddha=buddha, guanyin=guanyin, rockstatue=rockstatue, twinpagodas=twinpagodas, blackpagoda=blackpagoda, whitepagoda=whitepagoda, dragontiger=dragontiger, chikan=chikan, oldgate=oldgate, palacehall=palacehall, coalpower=coalpower, refinery=refinery, container=container, opera=opera, flagtower=flagtower, governor=governor, literature=literature, thermal=thermal, cement=cement, steelworks=steelworks, rampart=rampart, walltower=walltower, hue=hue, thienmu=thienmu, thatphanom=thatphanom, phatdiem=phatdiem, colstation=colstation, mission=mission, residency=residency, quay=quay,
    keepcastle=keepcastle, exeter=exeter, oxford=oxford, kings=kings, brighton=brighton, pier=pier, willstower=willstower, civiccentre=civiccentre, dockyard=dockyard, eiffel=eiffel, triomphe=triomphe, sacrecoeur=sacrecoeur, louvre=louvre, invalides=invalides, garnier=garnier, pantheon=pantheon, grandpalais=grandpalais, obelisk=obelisk, montmichel=montmichel, lisieux=lisieux, boulogne=boulogne, justice=justice, grandplace=grandplace, boerentoren=boerentoren, belfry=lambda: belfry(75), belfry2=lambda: belfry(104, 'brickred', 'limestone', 40, 6), belfry3=lambda: belfry(58, 'brickred', 'brickred', 30, 5))

# ---- where they stand, by map: name, longitude, latitude, degrees from east towards north; piers and quays run out from the first water on that bearing
ZERO = {0: (120.620, 24.264, 101616., 110770.), 1: (108.199, 16.044, 105443., 110650.), 2: (156.707, -7.917, 110615., 110590.), 3: (.0325, 51.331, 71110., 111230.), 4: (18.540, 69.056, 39890., 111570.)}
PLACES = {4: [('ishavskirke',18.9875,69.6480,180),('bodokirke',14.3760,67.2820,0),('alyosha',33.0700,68.9930,180),('morvokzal',33.0560,68.9750,0),('smelter',32.8600,67.9200,0),('smelter',30.2300,69.4130,0),('smelter',33.3900,67.5900,90),('kirunagruva',20.1950,67.8500,0),('kirunakyrka',20.2330,67.8530,0),('thermal',33.1000,68.9500,0),('steelworks',22.1900,65.5650,0),('nordkirke',23.2700,69.9680,0),('nordkirke',16.5400,68.8000,0),('nordkirke',25.7300,66.5000,0),('nordkirke',29.9000,69.7270,0),('nordkirke',24.9700,70.0500,0),('brygge',18.9600,69.6500,90),('brygge',14.5650,68.2320,-90),('brygge',16.5500,68.8000,90),('brygge',23.6800,70.6620,0),('brygge',25.9800,70.9820,0),('brygge',30.0600,69.7280,0),('brygge',17.9800,69.2300,180),('brygge',31.1000,70.3700,0),('brygge',14.4000,67.2850,90),('brygge',17.4200,68.4400,0),('dockyard',33.4200,69.0750,0),('dockyard',33.0700,69.0300,0)],
  0: [('spire',121.5150,25.0461,0),('ckshall',121.5196,25.0346,180),('presidential',121.5120,25.0400,0),('grandhotel',121.5263,25.0790,-90),('sunhall',121.5601,25.0400,-90),('bigstation',121.5170,25.0478,-90),('palacehall',121.5338,25.0872,-90),('palacehall',121.5000,25.0370,-90),('tallbank',121.5490,25.0410,0),('guanyin',121.7480,25.1330,-90),('container',121.7560,25.1380,180),('oldgate',120.9711,24.8040,-90),('refinery',121.2060,25.0420,0),('coalpower',121.2990,25.1190,-50),('buddha',120.5490,24.0770,150),('coalpower',120.4820,24.2130,0),('container',120.5250,24.2560,90),('tallbank',120.6640,24.1560,0),('chikan',120.2026,22.9975,-90),('palacehall',120.2043,22.9905,-90),('oldgate',120.2170,22.9850,0),
      ('sky85',120.2999,22.6119,200),('tallbank',120.3160,22.6420,0),('dragontiger',120.2960,22.6800,180),('refinery',120.3300,22.7060,20),('container',120.3130,22.5760,240),('container',120.2960,22.5900,240),('coalpower',120.1970,22.8560,180),('palacehall',120.4530,23.4760,-90),('palacehall',121.6070,23.9790,90),('palacehall',121.1500,22.7560,90),('palacehall',119.5660,23.5650,-90),('palacehall',120.4880,22.6790,-90),
      ('blackpagoda',119.2980,26.0750,0),('whitepagoda',119.3010,26.0770,0),('twinpagodas',118.5840,24.9150,-90),('rockstatue',118.0660,24.4430,90),('palacehall',118.0960,24.4400,-90),('container',118.0850,24.5060,200),('palacehall',117.6520,24.5130,-90),('palacehall',119.0170,25.4330,-90),('coalpower',119.4850,25.9850,90),('tallbank',118.0830,24.4640,0),('tallbank',119.3060,26.0850,0)],
  1: [('opera',105.8575,21.0243,-60),('stjoseph',105.8489,21.0288,200),('flagtower',105.8398,21.0322,0),('governor',105.8347,21.0382,-20),('literature',105.8356,21.0285,-75),('colstation',105.8412,21.0245,20),('thermal',105.8460,21.0450,60),('bureau',105.8385,21.0345,0),('opera',106.6825,20.8570,-90),('cement',106.6640,20.8690,0),('thermal',106.6880,20.8640,90),('stjoseph',106.6790,20.8600,180),('vnchurch',106.1750,20.4270,180),('steelworks',105.8720,21.5520,20),('thermal',105.8640,21.5480,20),('thermal',105.4270,21.3010,0),('cement',105.4330,21.3080,0),('thermal',107.0560,20.9630,0),('thermal',106.7850,21.0360,0),('phatdiem',106.0790,20.0920,-90),('vnchurch',105.7760,19.8050,180),('thermal',105.6920,18.6590,0),('cement',106.3180,20.9330,0),('vnchurch',106.2000,21.2740,180),('vnchurch',106.3400,20.4480,180),
      ('hue',107.5785,16.4680,-45),('thienmu',107.5447,16.4530,-60),('vnchurch',107.5930,16.4560,180),('danangchurch',108.2231,16.0667,90),('vnchurch',107.2010,16.7060,180),('vnchurch',106.6280,17.4760,90),('thatphanom',104.7240,16.9427,0),('vnchurch',104.7480,16.5550,90),('thatphanom',104.7820,17.4080,0),('pagodayard',108.3260,15.8770,0)],
  2: [('residency',152.1960,-4.2010,200),('quay',152.1760,-4.2090,225),('quay',152.1690,-4.2120,225),('quay',152.1600,-4.2080,225),('mission',152.1830,-4.1980,200),('mission',152.2870,-4.3560,60),('quay',152.2720,-4.3440,70),('residency',160.1500,-9.1020,180),('quay',160.1480,-9.1060,0),('mission',160.1540,-9.0980,180),('quay',160.0200,-9.4180,90),('quay',160.0450,-9.4160,90),('mission',159.9990,-9.4320,90),('mission',155.6310,-6.2180,60),('quay',155.6370,-6.2130,45),('residency',155.6330,-6.2110,45),('mission',155.6800,-6.7480,180),('quay',154.6720,-5.4350,45),('mission',154.6780,-5.4420,45),('residency',152.4350,-3.6630,240),('mission',152.4420,-3.6580,240),('quay',152.4380,-3.6600,240),('mission',156.8460,-8.1010,0),('quay',156.8420,-8.1000,180),('mission',157.2270,-8.3090,180),('quay',155.8650,-7.0670,90),('mission',155.1720,-5.8420,60),('quay',156.6920,-7.9440,90)],
  3: [('canterbury',1.0830,51.2797,180),('salisbury',-1.7975,51.0648,180),('winchester',-1.3131,51.0606,180),('exeter',-3.5297,50.7225,180),('norwich',1.3013,52.6318,180),('rochester',.5034,51.3890,180),('keepcastle',.5012,51.3897,0),('chichester',-.7808,50.8361,180),('oxford',-1.2540,51.7534,0),('kings',.1164,52.2048,180),('bristol',-2.6008,51.4517,180),('willstower',-2.6046,51.4561,0),('brighton',-.1376,50.8224,0),('pier',-.1370,50.8220,-90),('pier',-.1510,50.8230,-90),('pier',.2900,50.7680,-60),('pier',.5730,50.8560,-90),('pier',.7170,51.5420,-90),('pier',-1.8760,50.7180,-90),('pier',1.4230,51.3300,30),('civiccentre',-1.4065,50.9078,0),('dockyard',-1.1080,50.8030,0),('dockyard',-1.4130,50.8990,-40),('dockyard',.5330,51.3960,0),('belfry3',-1.0915,50.7978,0),('keepcastle',-.5534,50.8561,0),('keepcastle',1.1010,51.0730,0),('keepcastle',.5860,50.8565,0),('keepcastle',-2.4500,50.6130,0),('works',1.1560,52.0530,0),('belfry3',.8990,51.8896,0),('steeple',-.5740,51.2350,0),('steeple',.5210,51.2720,0),('steeple',-.9710,51.4560,0),
      ('eiffel',2.2945,48.8584,-45),('notredame',2.3499,48.8530,155),('triomphe',2.2950,48.8738,-26),('sacrecoeur',2.3431,48.8867,-90),('louvre',2.3330,48.8620,155),('invalides',2.3125,48.8570,90),('garnier',2.3316,48.8720,-90),('pantheon',2.3461,48.8462,160),('grandpalais',2.3125,48.8661,-20),('obelisk',2.3211,48.8656,65),('bigstationfr',2.3553,48.8809,-90),('bigstationfr',2.3590,48.8768,-60),('bigstationfr',2.3250,48.8765,-90),('bigstationfr',2.3730,48.8443,-60),
      ('rouen',1.0950,49.4402,180),('amiens',2.3022,49.8947,180),('beauvais',2.0815,49.4326,180),('chartres',1.4872,48.4478,200),('reims',4.0340,49.2539,150),('bayeux',-.7037,49.2756,180),('lemans',.1985,48.0092,180),('evreux',1.1510,49.0247,180),('orleans',1.9102,47.9018,180),('abbayehommes',-.3725,49.1817,180),('abbayedames',-.3530,49.1868,180),('keepcastle',-.3627,49.1862,0),('eglise',-.3608,49.1842,180),('lisieux',.2362,49.1400,90),('montmichel',-1.5115,48.6361,-90),('keepcastle',-.2040,48.8934,0),('twochurch',-1.0950,49.1160,180),('twochurch',.0890,48.4320,180),('eglise',-.0190,48.7450,180),('eglise',-1.3170,49.4085,180),('belfry',1.8530,50.9524,0),('belfry3',2.3767,51.0345,0),('boulogne',1.6147,50.7264,150),('belfry',2.7770,50.2910,0),('belfry2',3.0700,50.6305,0),('bigstationfr',3.0705,50.6365,180),('keepcastle',1.0690,49.9250,0),('eglise',1.0770,49.9250,180),('dockyard',-1.6200,49.6480,30),('dockyard',.1150,49.4860,0),('belfry3',.1080,49.4940,0),('twochurch',-1.6830,48.1115,180),('eglise',-1.3600,48.6850,180),
      ('justice',4.3517,50.8367,60),('grandplace',4.3525,50.8465,40),('gudula',4.3600,50.8478,160),('bigstationfr',4.3370,50.8360,60),('triomphe',4.3930,50.8405,180),('antwerp',4.4015,51.2203,170),('boerentoren',4.4066,51.2180,0),('bigstationfr',4.4213,51.2172,180),('dockyard',4.4080,51.2380,0)]}
MODELS['bigstationfr'] = lambda: london.shed(towers=0)
# the walls of the citadels: middle, half a side, and the way they are turned
FORTS = [(1, 107.5700, 16.4745, 1180, -45), (1, 107.1865, 16.7540, 250, 0), (1, 105.6650, 18.6720, 375, 0), (1, 106.6235, 17.4690, 250, 40)]
# ---- Korea: blocks of the old towns, and what stood in Seoul and Pyongyang in 1951 and stands there in 2030
def hanok():
    """Low houses round small yards, grey tiles on the better ones and straw on the rest, with walls along the lanes."""
    m = Model()
    for i, (x, y) in enumerate((x, y) for x in (-33, -11, 11, 33) for y in (-20, 6, 27)):
        t = 'slate' if (i*5) % 7 < 4 else 'straw'; w = 'chalkwall' if i % 3 else 'ochre'; s = 1 if i % 2 else -1; hall(m, x, y+5, 8.6, 2.6, 2.7, 2.2, w, 'win', t, .8); hall(m, x+s*6.2, y-2.4, 2.4, 4.6, 2.6, 2., w, 'win', t, .8); box(m, x, y-7.4, 9, .3, D, 1.9, 'limestone', 'bags'); i % 4 or tree(m, x-s*5, y-3, 2.4, 3)
    return m
def namdaemun():
    """The great south gate: a stone base with one arch and two roofs one over the other."""
    m = Model(); slab(m, 0, 0, 24, 34, 'lawn', .4); box(m, 0, 0, 9, 17, D, 8, 'limestone', 'bags'); [box(m, s*9.2, 0, .3, 2.8, 0, 5.6, 'cowlblack', '') for s in (1, -1)]; box(m, 0, 0, 5.4, 13, 8, 12, 'vermilion', 'win'); eaves(m, 0, 0, 6, 14, 12, 3.4, 'slate', 2.6); box(m, 0, 0, 4, 11.4, 14, 17, 'jadewood', 'win'); eaves(m, 0, 0, 4.6, 12, 17, 5, 'slate', 2.6); return m
def gyeongbok():
    """The palace under Bugaksan: the gate, the wide court with its throne hall on two terraces, and the pavilion in its pond."""
    m = Model(); slab(m, 0, 0, 210, 130, 'courtyard', .4); [box(m, 0, s*130, 210, 1.2, D, 5, 'limestone', 'bags', 'slate') for s in (1, -1)]; [box(m, s*210, t*72, 1.2, 58, D, 5, 'limestone', 'bags', 'slate') for s in (1, -1) for t in (1, -1)]; box(m, 210, 0, 7, 17, D, 8, 'limestone', 'bags'); pavilion(m, 210, 0, 5, 14, 8, 4, 5, 'vermilion', 'slate', .4)
    slab(m, 40, 0, 30, 30, 'limestone', 2); slab(m, 40, 0, 24, 24, 'limestone', 3.6); box(m, 40, 0, 13, 17, 3.6, 12, 'vermilion', 'win'); eaves(m, 40, 0, 13, 17, 12, 4, 'slate', 3); box(m, 40, 0, 9, 13, 14, 18, 'jadewood', 'win'); eaves(m, 40, 0, 9, 13, 18, 7, 'slate', 3); [hall(m, 60, s*52, 70, 4, 5, 3, 'vermilion', 'win', 'slate') for s in (1, -1)]; [pavilion(m, x, 0, 7, 14, 0, 5, 5, 'jadewood', 'slate') for x in (-20, -56)]
    m.poly([(-170, -100, .6), (-90, -100, .6), (-90, -40, .6), (-170, -40, .6)], 'glass'); pavilion(m, -130, -70, 12, 16, .6, 7, 7, 'vermilion', 'slate'); [pavilion(m, x, y, 9, 6, 0, 4, 4, 'vermilion', 'slate', .5) for x in (-160, -120, -70, -20) for y in (30, 70, 104)]; [tree(m, x, y, 6, 6) for x in range(-196, 0, 28) for y in (-118, 118)]; return m
def capitol():
    """The Capitol of 1926 in front of the palace, granite with a copper dome: the building every picture of September 1950 shows. Pulled down in 1995."""
    m = Model(); slab(m, 0, 0, 60, 84); S = 'greywall'; [box(m, x, 0, 9, 66, D, 22, S, 'tower', 'conc') for x in (26, -26)]; [box(m, 0, y, 30, 9, D, 22, S, 'tower', 'conc') for y in (-57, 0, 57)]; box(m, 32, 0, 8, 17, D, 27, S, 'tower', 'conc'); pillars(m, [(42, y) for y in range(-14, 15, 4)], 1, 3, 20, S); turned(m, 10, 0, [(11, 27), (11, 38)], S, 12); dome(m, 10, 0, 38, 11, 12, 'copper'); cyl(m, (10, 0, 49), (10, 0, 57), 1.4, 'copper', n=6); return m
def namsan():
    """N Seoul Tower, 236 m from its foot on Namsan to the tip of the mast."""
    m = Model(); slab(m, 0, 0, 24, 24); box(m, 0, 0, 16, 16, D, 9, 'greywall', 'panes', 'conc'); turned(m, 0, 0, [(5.4, 9), (4.4, 70), (4.2, 108)], 'chalkwall', 12); turned(m, 0, 0, [(4.4, 104), (11, 109), (12, 114), (12, 121), (9, 124), (9, 131), (5, 135)], 'greywall', 14); turned(m, 0, 0, [(12.2, 115), (12.2, 119)], 'glass', 14); [cyl(m, (0, 0, a), (0, 0, b), r, c, '', 6) for a, b, r, c in ((135, 170, 2.2, 'vermilion'), (170, 205, 1.5, 'white'), (205, 236, .7, 'vermilion'))]; return m
def gold63():
    """The 63 Building on Yeouido, 249 m, gold glass, narrowing towards the top."""
    m = Model(); slab(m, 0, 0, 60, 46); box(m, 0, 0, 46, 30, D, 15, 'greywall', 'panes', 'conc'); prism(m, [(-12, -33), (12, -33), (12, 33), (-12, 33)], [(-11, -22), (11, -22), (11, 22), (-11, 22)], 15, 249, 'gilt', 'panes'); box(m, 0, 0, 8, 14, 249, 254, 'greywall', ''); return m
def lotte():
    """The Lotte World Tower, 555 m: a slim pointed shape split at the top."""
    m = Model(); slab(m, 20, 0, 110, 80); box(m, 80, 0, 44, 66, D, 44, 'greywall', 'panes', 'conc'); turned(m, 0, 0, [(37, D), (37, 60), (35, 200), (30, 340), (22, 460), (14, 520)], 'towerglass', 16); [prism(m, [(-10, s*2), (10, s*2), (7, s*13), (-7, s*13)][::s], [(-2, s*3), (2, s*3), (2, s*6), (-2, s*6)][::s], 510, 555, 'towerglass', 'panes') for s in (1, -1)]; return m
def ryugyong():
    """The Ryugyong Hotel: 330 m and 105 floors, three wings that lean together, never opened."""
    m = Model(); slab(m, 0, 0, 100, 100)
    for i in range(3):
        a = i*math.tau/3; c, s = math.cos(a), math.sin(a); R = lambda x, y: (x*c-y*s, x*s+y*c); prism(m, [R(0, -9), R(92, -9), R(92, 9), R(0, 9)], [R(0, -7), R(9, -7), R(9, 7), R(0, 7)], D, 290, 'towerglass', 'panes')
    turned(m, 0, 0, [(17, 270), (15, 290), (11, 306), (1, 330)], 'greywall', 12); return m
def juche():
    """The Tower of the Juche Idea: 170 m of granite by the river with a red flame."""
    m = Model(); slab(m, 0, 0, 70, 50); box(m, 0, 0, 15, 15, D, 12, 'limestone', 'bags'); prism(m, [(-8, -8), (8, -8), (8, 8), (-8, 8)], [(-4, -4), (4, -4), (4, 4), (-4, 4)], 12, 148, 'limestone', 'rib'); box(m, 0, 0, 6, 6, 148, 151, 'gilt', ''); turned(m, 0, 0, [(3.5, 151), (5.4, 157), (4, 164), (.3, 171)], 'vermilion', 8); [box(m, 46, s*26, 5, 5, D, 9, 'limestone', '') for s in (1, -1)]; return m
def mayday():
    """The First of May Stadium on its island in the Taedong: sixteen arches like petals round the field."""
    m = Model(); n = 16; turned(m, 0, 0, [(120, D), (138, 40)], 'greywall', 32); turned(m, 0, 0, [(62, 1), (134, 34)], 'vermilion', 32); [m.poly([(0, 0, 1), *[(58*math.cos(t), 42*math.sin(t), 1) for t in (i*math.tau/n, (i+1)*math.tau/n)]], 'lawn') for i in range(n)]
    for i in range(n): a, b, c = ((i+q)*math.tau/n for q in (.04, .5, .96)); P = lambda t, r, z: (r*math.cos(t), r*math.sin(t), z); m.poly([P(a, 138, 36), P(b, 146, 60), P(b, 84, 42)], 'chalkwall', 'rib'); m.poly([P(b, 146, 60), P(c, 138, 36), P(b, 84, 42)], 'chalkwall', 'rib')
    return m
MODELS |= {k: globals()[k] for k in 'hanok namdaemun gyeongbok capitol namsan gold63 lotte ryugyong juche mayday'.split()}; TOWN['hanok'] = hanok
MODELS['hanok_far'] = lambda: flatfar([(x, y, 9, 6, 4, 'chalkwall', 'win', ('slate', 'straw')[(i+(y > 0)) % 2]) for i, x in enumerate((-33, -11, 11, 33)) for y in (-20, 6, 27)])
ZERO[5] = (127.007, 37.239, 87850., 110990.)
# name, longitude, latitude, turn, and the one year in which it stands
PLACES[5] = [('namdaemun',126.9753,37.5600,-90),('gyeongbok',126.9770,37.5796,-90),('capitol',126.9769,37.5757,-90,1951),('bigstationfr',126.9707,37.5547,0,1951),('namsan',126.9882,37.5512,0,2030),('gold63',126.9402,37.5198,40,2030),('lotte',127.1025,37.5125,90,2030),('tallbank',127.0590,37.5110,0,2030),('tallbank',126.9260,37.5250,0,2030),('oldgate',127.0095,37.5711,0),('oldgate',127.0157,37.2820,-90),('oldgate',127.0142,37.2885,90),
  ('container',129.0400,35.1050,-90,2030),('tallbank',129.1400,35.1600,0,2030),('dockyard',129.0600,35.1000,-90,1951),('dockyard',129.4300,35.5100,0,2030),('refinery',129.3500,35.4600,0,2030),('steelworks',129.3900,36.0050,0,2030),('dockyard',128.6900,34.8800,0,2030),
  ('ryugyong',125.7306,39.0365,0,2030),('juche',125.7632,39.0177,180,2030),('mayday',125.7752,39.0497,0,2030),('sunhall',125.7525,39.0215,90,2030),('oldgate',125.7590,39.0290,90),('thermal',125.7200,39.0150,0,2030),('steelworks',125.6300,38.7600,0,2030),('thermal',127.6000,39.8300,0),('refinery',127.4300,39.1900,0),('dockyard',127.4500,39.1700,0),('steelworks',129.7600,41.7600,0),('steelworks',129.2050,40.6750,0)]
# ---- Germany, February 1945: blocks of the bombed cities, and what still stood
def trummer():
    """What the bombs left of a block: outer walls without roofs or floors, and heaps of brick between them."""
    m = Model(); slab(m, 0, 0, 47, 34, 'stock', .4)
    for i, (x, y, a, b, h) in enumerate(((-30, -18, 13, 12, 17), (0, -20, 12, 10, 11), (29, -17, 14, 13, 19), (-31, 17, 12, 13, 13), (3, 18, 15, 11, 18), (32, 19, 11, 11, 8))):
        c = ('soot', 'stock', 'brickred', 'limestone', 'soot', 'stock')[i]
        for k, (u, v, p, q) in enumerate(((a, 0, .6, b), (-a, 0, .6, b), (0, b, a, .6), (0, -b, a, .6))): box(m, x+u, y+v, p, q, D, h*(1, .55, .8, .35)[(k+i) % 4], c, 'win', 'cowlblack')
        turned(m, x+(i % 3-1)*3, y, [(a*.8, 0), (a*.5, 2.2), (.4, 4+i % 3)], ('brickred', 'stock', 'greywall')[i % 3], 7)
    return m
def kaserne():
    """Five floors round dark yards, as Berlin built them by the mile; one corner is burnt out."""
    m = Model(); [court(m, x, 0, 22, 32, 6, 19, c, t, 4) for x, c, t in ((-23, 'ochre', 'terracotta'), (23, 'stock', 'slate'))]; [hall(m, x, 0, 12, 5, 17, 4, 'greywall', 'win', 'terracotta') for x in (-23, 23)]; box(m, 40, 27, 6.4, 6.4, 15, 25, 'soot', 'win', 'cowlblack'); [box(m, x, 12, 1, 1, 19, 25, 'brickred', 'conc') for x in (-40, -8, 8, 36)]; return m
def haus():
    """German town houses in a row: plaster in grey and ochre, steep tiled roofs with a dormer."""
    m = Model()
    for x, h, c, t in ((-9, 9.4, 'greywall', 'terracotta'), (0, 8.6, 'ochre', 'brickred'), (9, 10, 'chalkwall', 'terracotta')): hall(m, x, 0, 4.4, 5.2, h, 5, c, 'win', t, .8); box(m, x-3.2, 0, .6, 1., h, h+6.6, 'brickred', 'conc'); [box(m, x+.6, s*3.4, 1.2, 1.2, h+.4, h+2.8, c, 'win', 'slate') for s in (1, -1)]; [box(m, x, s*5.3, .6, .15, 0, 2.4, 'jungleplank', '') for s in (1, -1)]
    return m
def hausruine():
    """The same row after a raid: one house stands, one is walls, one is a heap."""
    m = Model(); hall(m, -9, 0, 4.4, 5.2, 9.4, 5, 'soot', 'win', 'slate', .8); turned(m, 9.4, 0, [(5, 0), (3.2, 1.8), (.3, 3)], 'brickred', 7); box(m, 13, 0, .4, 5, D, 5, 'soot', 'win', 'cowlblack')
    for u, v, p, q, h in ((-4, 0, .4, 5, 8), (4, 0, .4, 5, 5), (0, 5, 4.4, .4, 8.6), (0, -5, 4.4, .4, 3.4)): box(m, u, v, p, q, D, h, 'stock', 'win', 'cowlblack')
    turned(m, 0, 0, [(3.4, 0), (2, 1.2), (.3, 1.8)], 'brickred', 6); return m
def fachwerk():
    """Steep gables of an old town, white between dark beams."""
    m = Model()
    for i, (x, y) in enumerate((x, y) for x in (-36, -20, -4, 12, 28) for y in (-22, 0, 22)):
        w = ('chalkwall', 'ochre', 'chalkwall', 'pinkwall', 'limestone')[(i*3) % 5]; hall(m, x+(i % 2)*2, y, 5.4, 7.6, 7+i % 3, 7, w, 'win', 'terracotta' if i % 4 else 'slate'); box(m, x+5.5+(i % 2)*2, y, .15, 7.6, 3.2, 3.6, 'jungleplank', ''); box(m, x+3, y+2, .7, .7, 8, 15.5+i % 3, 'brickred', 'conc')
    return m
FAR3 = dict(trummer=[(x, y, 12, 12, z, c, 'win', 'cowlblack') for x, y, z, c in ((-30, -18, 13, 'soot'), (0, -20, 8, 'stock'), (29, -17, 14, 'brickred'), (-31, 17, 9, 'limestone'), (3, 18, 14, 'soot'), (32, 19, 6, 'stock'))], kaserne=[(x+u, y, a, b, 21, c, 'win', t) for x, c, t in ((-23, 'ochre', 'terracotta'), (23, 'stock', 'slate')) for u, y, a, b in ((-16, 0, 6, 32), (16, 0, 6, 32), (0, 27, 11, 5), (0, -27, 11, 5))], fachwerk=[(x, y, 6, 7.6, 10, c, 'win', 'terracotta') for x, c in ((-34, 'chalkwall'), (-12, 'ochre'), (10, 'chalkwall'), (31, 'pinkwall')) for y in (-22, 0, 22)])
def brandenburg():
    """The gate: +x looks east, down Unter den Linden. The four horses have been green for a long time."""
    m = Model(); S = 'limestone'; slab(m, 0, 0, 40, 60, 'courtyard', .5); [box(m, 0, y, 5.5, .9, D, 14, S, 'conc') for y in (-15.6, -9.4, -3.6, 3.6, 9.4, 15.6)]; pillars(m, [(s*6.2, y) for s in (1, -1) for y in (-15.6, -9.4, -3.6, 3.6, 9.4, 15.6)], .95, .5, 13.6, S); box(m, 0, 0, 7.6, 17, 13.6, 17.4, S, 'conc'); box(m, 0, 0, 5.6, 13, 17.4, 20, S, 'conc'); box(m, 0, 0, 2.4, 4, 20, 21, S, '')
    [box(m, 2.6, y, 1.5, .5, 21, 23.4, 'copper', '') for y in (-2.7, -.9, .9, 2.7)]; cyl(m, (-1.4, 0, 21), (-1.4, 0, 26), .6, 'copper', '', 6); [box(m, 0, s*24, 7, 6, D, 9, S, 'win', 'lead') and pillars(m, [(7.4, s*24+y) for y in (-4, 0, 4)], .6, .5, 8, S) for s in (1, -1)]; return m
def reichstag():
    """Burnt out since 1933: the dome is only its iron ribs. +x looks west, over the square."""
    m = Model(); S = 'soot'; slab(m, 40, 0, 110, 90, 'lawn', .4); court(m, 0, 0, 48, 68, 13, 26, S, 'cowlblack', 1); box(m, 0, 0, 12, 56, D, 26, S, 'win', 'cowlblack'); [box(m, a, b, 9, 9, D, 40, S, 'tower') and pinnacles(m, square(a, b, 8), 1., 40, 45, S) for a, b in square(0, 0, 40, 60)]
    box(m, 50, 0, 5, 16, D, 8, S, 'shop'); pillars(m, [(55, y) for y in range(-14, 15, 5)], 1.1, 8, 22, S); box(m, 51, 0, 5, 17, 22, 26, S, 'conc'); pediment(m, 50, 0, 6, 17, 26, 6, S); box(m, 0, 0, 17, 17, 26, 34, S, 'tower')
    for i in range(12): t = i*math.tau/12; q = [(17*math.cos(u), 34+30*math.sin(u)) for u in (0, .5, 1., 1.45)]; [cyl(m, (r*math.cos(t), r*math.sin(t), z), (w*math.cos(t), w*math.sin(t), v), .4, 'steelwork', '', 4) for (r, z), (w, v) in zip(q, q[1:])]
    turned(m, 0, 0, [(3, 63), (3, 70), (.2, 75)], 'steelwork', 8); return m
def siegessaeule(): m = Model(); turned(m, 0, 0, [(95, 0), (95, .5), (.1, .6)], 'courtyard', 20); turned(m, 0, 0, [(11, D), (11, 9), (8, 9.4), (8, 15)], 'pinkwall', 12); turned(m, 0, 0, [(3.6, 15), (3, 50), (4, 51), (4, 53)], 'limestone', 12); turned(m, 0, 0, [(1.4, 53), (2, 57), (.6, 61)], 'gilt', 8); [m.poly([(0, 0, 57), (s*.5, s*4.6, 63), (0, s*1.4, 58.5)], 'gilt') for s in (1, -1)]; return m
def berlindom(): m = Model(); S = 'soot'; slab(m, 40, 0, 90, 60, 'lawn', .5); box(m, 0, 0, 36, 45, D, 30, S, 'win', 'lead'); turned(m, 0, 0, [(17, 30), (17, 48), (18, 49)], S, 16); dome(m, 0, 0, 49, 17, 22, 'copper', 16); turned(m, 0, 0, [(3, 70), (3, 80), (.2, 90)], 'copper', 8); [(box(m, a, b, 7, 7, 30, 46, S, 'tower'), dome(m, a, b, 46, 6.4, 9, 'copper', 10)) for a, b in square(0, 0, 28, 37)]; box(m, 38, 0, 4, 16, D, 24, S, 'conc'); return m
def flakturm():
    """A gun tower: concrete three metres thick, four heavy twin guns on the roof and light ones on the ledges below."""
    m = Model(); S = 'conc'; box(m, 0, 0, 30, 30, D, 34, S, 'conc'); [box(m, a, b, 11, 11, D, 39, S, 'conc') for a, b in square(0, 0, 25)]; box(m, 0, 0, 37, 37, 25, 27.6, S, 'conc'); [turned(m, a, b, [(7, 39), (7, 41)], S, 10) and [cyl(m, (a, b+s, 41.6), (a+7, b+s, 47), .35, 'steelwork', '', 5) for s in (1, -1)] for a, b in square(0, 0, 25)]
    [box(m, x, s*30.2, 1.6, .3, z, z+2.2, 'cowlblack', '') for x in range(-12, 13, 8) for z in (4, 11, 18) for s in (1, -1)]; [box(m, s*30.2, y, .3, 1.6, z, z+2.2, 'cowlblack', '') for y in range(-12, 13, 8) for z in (4, 11, 18) for s in (1, -1)]; return m
def tempelhof():
    """The airport building, a quarter of a circle with its roof hung out over the field to the south-east."""
    m = Model(); at = lambda r, d: ((430+r)*math.cos(math.radians(d))-300, (430+r)*math.sin(math.radians(d)))
    for i, d in enumerate(range(-52, 52, 8)):
        for lo, hi, r, c, t in ((D, 13, 24, 'limestone', 'win'), (13, 16, 52, 'greywall', 'rib')): p = [at(-r, d), at(22, d), at(22, d+8), at(-r, d+8)]; prism(m, p, p, lo, hi, c, t)
        i % 2 and box(m, *at(26, d), 6, 6, D, 23, 'limestone', 'tower')
    slab(m, 190, 0, 46, 60, 'courtyard', .5); hall(m, 186, 0, 32, 20, 22, 2, 'limestone', 'win', 'lead'); slab(m, 66, 0, 24, 150, 'courtyard', .3); slab(m, -360, 0, 400, 470, 'lawn', .3); [slab(m, -380, y, 370, 24, 'courtyard', .5) for y in (-130, 130)]; return m
def funkturm(): m = Model(); z = [(0, 10), (30, 5.6), (55, 4), (120, 2)]; [prism(m, [(s*a, t*a) for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(s*b, t*b) for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))], y, h, 'steelwork', 'panes') for (y, a), (h, b) in zip(z, z[1:])]; box(m, 0, 0, 7.5, 7.5, 51, 58, 'greywall', 'win'); box(m, 0, 0, 3.4, 3.4, 120, 126, 'greywall', 'win'); cyl(m, (0, 0, 126), (0, 0, 147), .3, 'steelwork', '', 4); hall(m, 0, 70, 90, 24, 13, 4, 'greywall', 'win', 'zinc'); return m
def olympiastadion():
    m = Model(); S = 'limestone'; n = 28; o = lambda r, k: [(r*1.28*math.cos(i*math.tau/n), r*math.sin(i*math.tau/n)) for i in range(n)]; slab(m, 0, 0, 205, 165, 'courtyard', .3); A, B = o(115, 1), o(72, 1); m.poly([(x, y, .6) for x, y in B], 'lawn')
    for i in range(n): j = (i+1) % n; abs(i-14) > 0 and (m.poly([(*A[i], 17), (*A[j], 17), (*B[j], .8), (*B[i], .8)], 'greywall', 'rib'), m.poly([(*A[i], -2), (*A[j], -2), (*A[j], 17), (*A[i], 17)], S, 'win'))
    [box(m, -178, y, 5, 5, D, 36, S, 'conc') for y in (-14, 14)]; box(m, -330, 0, 8, 8, D, 76, S, 'tower'); return m
def kanzlei(): m = Model(); S = 'limestone'; slab(m, 0, 0, 215, 55, 'courtyard', .4); box(m, 0, 0, 205, 12, D, 18, S, 'win', 'cowlblack'); box(m, 0, -2, 72, 16, D, 22, S, 'win', 'cowlblack'); [box(m, s*150, 26, 50, 9, D, 15, 'soot', 'win', 'cowlblack') for s in (1, -1)]; pillars(m, [(x, -19) for x in range(-24, 25, 12)], 1.4, .5, 18, S); return m
def gedaechtnis(): m = minster(74, 32, 22, 8, 0, 0, 0, 0, mat='soot', top='cowlblack', arms=1.4, lights=False); box(m, 30, 0, 8, 8, D, 46, 'soot', 'tower'); prism(m, [(22, -8), (38, -8), (38, 8), (22, 8)], [(27, -2), (33, -4), (32, 3), (28, 2)], 46, 68, 'soot', 'conc'); [box(m, a, b, 3, 3, D, 38, 'soot', 'tower') and spike(m, a, b, 3, 38, 50, 'copper') for a, b in ((30, 14), (30, -14), (-24, 12), (-24, -12))]; return m
def koelnerdom(): return minster(144, 45, 43, 18, 76, 157, 0, 109, 11, 8, 'soot', 'steelwork')
def frauenkirche(): m = minster(109, 40, 31, 16, 80, 0, tw=6.2, mat='brickred', top='terracotta', arms=1.05); [turned(m, 48.3, s*17.5, [(5.4, 80), (5.8, 86), (6, 90), (4, 95), (.2, 100)], 'copper', 10) for s in (1, -1)]; return m
def ulm(): m = minster(124, 49, 41, 12, 0, 0, mat='stock', top='brickred', arms=1.05); box(m, 57, 0, 9, 9, D, 82, 'stock', 'tower'); pinnacles(m, square(57, 0, 8), 1.4, 82, 96, 'stock'); turned(m, 57, 0, [(7, 82), (6.6, 100), (3.4, 124), (.1, 161)], 'stock', 8); [box(m, -30, s*18, 4.4, 4.4, D, 62, 'stock', 'tower') and spike(m, -30, s*18, 4.4, 62, 86, 'stock') for s in (1, -1)]; return m
def michel(): m = Model(); S = 'brickred'; hall(m, -14, 0, 32, 25, 24, 14, S, 'win', 'copper', 10); hall(m, -14, 0, 14, 34, 22, 9, S, 'win', 'copper', 8); box(m, 28, 0, 9, 9, D, 60, S, 'tower'); turned(m, 28, 0, [(8.4, 60), (8.4, 72), (9, 73), (6, 77)], 'copper', 12); pillars(m, [(28+5.4*math.cos(i*math.tau/10), 5.4*math.sin(i*math.tau/10)) for i in range(10)], .6, 76, 100, 'copper'); turned(m, 28, 0, [(6.6, 100), (6, 107), (2, 113), (1.4, 124), (.2, 132)], 'copper', 10); return m
def strassburg(): return minster(112, 41, 32, 11, 66, 142, 0, 0, 8, mat='pinkwall', top='copper', arms=1.3, one=True)
def voelkerschlacht(): m = Model(); S = 'soot'; slab(m, 110, 0, 82, 40, 'glass', .4); prism(m, [(-62, -62), (62, -62), (62, 62), (-62, 62)], [(-40, -40), (40, -40), (40, 40), (-40, 40)], D, 18, S, 'conc'); prism(m, [(-30, -30), (30, -30), (30, 30), (-30, 30)], [(-22, -22), (22, -22), (22, 22), (-22, 22)], 18, 60, S, 'conc'); dome(m, 0, 0, 60, 21, 24, S, 12); box(m, 0, 0, 7, 7, 82, 91, S, 'conc'); return m
def leuna():
    """The works at Leuna: the thirteen chimneys in a row that every bomb aimer knew, boiler houses, gas holders, columns and pipes."""
    m = Model(); [chimney(m, -210+i*35, -40, 4.2, 118 if i % 3 else 96, 'brickred') for i in range(13)]; [hall(m, x, -70, 48, 18, 26, 6, 'brickred', 'win', 'cowlblack') for x in (-160, -40, 80, 190)]; [hall(m, x, 12, 40, 14, 17, 5, ('greywall', 'soot')[i % 2], 'rib', 'zinc') for i, x in enumerate((-180, -80, 20, 120))]
    for i, x in enumerate(range(-190, 191, 38)): turned(m, x, 48, [(3, 0), (3, 30+i % 4*6), (.4, 33+i % 4*6)], 'ironbrown', 8)
    [tank(m, x, 92, 19, 22, 'greywall') for x in (-170, -110, 130, 190)]; [m.box((-215, y, 7), (205, y+3, 9), 'steelwork', 'rib') for y in (-8, 34, 64)]; box(m, 20, 96, 44, 16, D, 12, 'soot', '', 'cowlblack'); return m
def veitsdom(): return minster(124, 38, 33, 12, 40, 82, 96, 0, 6, 7, 'gothic', 'copper')
MODELS |= {k: globals()[k] for k in 'haus hausruine trummer kaserne fachwerk brandenburg reichstag siegessaeule berlindom flakturm tempelhof funkturm olympiastadion kanzlei gedaechtnis koelnerdom frauenkirche ulm michel strassburg voelkerschlacht leuna veitsdom'.split()}; TOWN |= dict(trummer=trummer, kaserne=kaserne, fachwerk=fachwerk); MODELS |= {k+'_far': (lambda v=v: flatfar(v)) for k, v in FAR3.items()}
ZERO[6] = (5.590, 51.070, 69400., 111250.)
PLACES[6] = [('brandenburg',13.3777,52.5163,0),('reichstag',13.3762,52.5186,180),('siegessaeule',13.3501,52.5145,0),('berlindom',13.4010,52.5191,250),('flakturm',13.3373,52.5071,0),('flakturm',13.3850,52.5470,20),('flakturm',13.4335,52.5280,-10),('tempelhof',13.3900,52.4835,135),('funkturm',13.2782,52.5050,0),('olympiastadion',13.2395,52.5147,0),('kanzlei',13.3830,52.5112,0),('gedaechtnis',13.3350,52.5049,180),('bigstationfr',13.3820,52.5030,-60),('bigstationfr',13.3690,52.5230,-90),('bigstationfr',13.4350,52.5100,150),('justice',13.3640,52.5270,0),
  ('koelnerdom',6.9583,50.9413,180),('bigstationfr',6.9590,50.9432,110),('frauenkirche',11.5735,48.1386,180),('belfry3',11.5760,48.1373,0),('bigstationfr',11.5570,48.1405,180),('ulm',9.9925,48.3986,180),('michel',9.9787,53.5484,180),('flakturm',9.9706,53.5569,0),('flakturm',9.9895,53.5098,0),('bigstationfr',10.0067,53.5528,90),('dockyard',9.9500,53.5350,0),('dockyard',9.9100,53.5400,-20),('strassburg',7.7508,48.5818,180),('voelkerschlacht',12.4132,51.3123,60),('bigstation',12.3820,51.3455,180),('veitsdom',14.4006,50.0909,180),
  ('leuna',12.0100,51.3200,80),('refinery',11.6800,52.2000,0),('refinery',9.9600,53.4750,0),('refinery',7.0600,51.5800,20),('refinery',12.0800,49.0100,0),('works',10.2200,50.0400,0),('works',10.5200,52.2900,0),('steelworks',6.9900,51.4630,0),('steelworks',7.4900,51.5250,0),('steelworks',6.7300,51.4600,40),('steelworks',7.1800,51.4900,-20),('thermal',13.4953,52.4897,0),('dockyard',10.1560,54.3250,-60),('dockyard',8.7600,53.1200,40),('dockyard',8.1300,53.5200,0),('dockyard',8.5700,53.5600,-90),('dockyard',14.5800,53.4500,-90),
  ('twochurch',10.6850,53.8677,180),('twochurch',8.8090,53.0752,180),('twochurch',11.0785,49.4540,180),('twochurch',12.0983,49.0195,180),('twochurch',9.9320,49.7932,180),('twochurch',10.8960,48.3727,180),('twochurch',11.0210,50.9755,180),('twochurch',11.6350,52.1247,180),('eglise',9.5000,51.3150,180),('eglise',8.4730,49.4850,180),('twochurch',8.6850,50.1106,180),('eglise',9.7370,52.3720,180),('twochurch',7.6253,51.9630,180),('eglise',6.0838,50.7747,180),('eglise',6.6440,49.7560,180),
  ('antwerp',4.4015,51.2203,170),('boerentoren',4.4066,51.2180,0),('dockyard',4.4080,51.2380,0),('justice',4.3517,50.8367,60),('grandplace',4.3525,50.8465,40),('gudula',4.3600,50.8478,160),('belfry2',3.0700,50.6305,0),('reims',4.0340,49.2539,150),('amiens',2.3022,49.8947,180),('eiffel',2.2945,48.8584,-45),('notredame',2.3499,48.8530,155),('triomphe',2.2950,48.8738,-26),('sacrecoeur',2.3431,48.8867,-90),('invalides',2.3125,48.8570,90),('louvre',2.3330,48.8620,155),
  ('minsterdutch',5.1214,52.0907,0),('exeter',1.3013,52.6318,180),('keepcastle',1.2965,52.6285,0)]
MODELS['minsterdutch'] = lambda: belfry(112, 'stock', 'brickred', 10, 7, 'slate')
# ---- Nevada, 2025: the Strip, and the dam in Black Canyon
add_ramps(damstone=ramp('4a4238', '8a7c68', 'c2b498', 'eee4cc'), goldglass=ramp('4a2c12', '9a6424', 'd8a044', 'ffe49a'), bronzeglass=ramp('2a1a18', '5e3c30', '9a6c50', 'd8b088'), blackglass=ramp('0c0f16', '1c232e', '38424e', '7c8c98'), stucco=ramp('5a4232', 'a08266', 'd2b694', 'f4e4c8'), sagegreen=ramp('26301f', '4c5a38', '7c875a', 'b0b284'))
def damline(x): return -min(x*x/600, 90)       # the arch, as in land.rs
def hooverdam():
    """The dam: x along the crest, +y the lake. The river below is at height zero, the lake at 175, the road at 184."""
    m = Model(); S = 'damstone'; P = [(184, -14), (150, -19), (110, -36), (60, -78), (0, -140)]; xs = [k*20 for k in range(-13, 14)]
    for a, b in zip(xs, xs[1:]):
        u, v = damline(a), damline(b); [m.poly([(a, u+q, y), (b, v+q, y), (b, v+p, z), (a, u+p, z)], S, 'conc') for (z, p), (y, q) in zip(P, P[1:])]; m.poly([(b, v, 120), (a, u, 120), (a, u, 184), (b, v, 184)], S, 'conc'); m.poly([(a, u-14, 184), (b, v-14, 184), (b, v, 184), (a, u, 184)], 'courtyard', 'conc')
        [m.poly(q, S, 'conc') for d in (0, -14) for q in ([(a, u+d, 184), (b, v+d, 184), (b, v+d, 185.4), (a, u+d, 185.4)], [(b, v+d, 184), (a, u+d, 184), (a, u+d, 185.4), (b, v+d, 185.4)])]
    [box(m, x, damline(x)-14, 4, 4, 176, 197, S, 'win', 'damstone') for x in (-34, 34)]; [box(m, x, damline(x), 3, 3, 178, 193, S, 'win', 'damstone') for x in (-68, 68)]
    for x, y in ((-104, 22), (-88, 66), (104, 22), (88, 66)): turned(m, x, y, [(12.5, 120), (12.5, 188), (14, 188.4), (14, 191), (11, 191.4), (11, 197), (7, 197.4), (4, 205), (.3, 209)], S, 12); m.box((x-2, damline(x), 183), (x+2, y, 185), S, 'conc')
    box(m, 0, -152, 84, 12, D, 30, S, 'win', 'conc'); [box(m, s*78, -236, 11, 92, D, 30, S, 'win', 'conc') for s in (1, -1)]; [box(m, s*64, -166-k*20, 1.4, 1.4, 0, 12, 'steelwork', 'rib') for s in (1, -1) for k in range(8)]; return m
def tillmanbridge():
    """The highway over Black Canyon, x along the road, 271 m over the river."""
    m = Model(); S = 'damstone'; m.box((-310, -13.5, 266), (310, 13.5, 271), S, 'conc', 'courtyard'); [m.box((-310, s*13.5-.2, 271), (310, s*13.5+.2, 272.6), 'greywall', 'panes') for s in (1, -1)]; f = lambda x: 254-83*(x/162)**2; xs = [k*162/9 for k in range(-9, 10)]
    for s in (1, -1):
        for a, b in zip(xs, xs[1:]): [m.poly([(a, s*9+p, f(a)+q), (b, s*9+p, f(b)+q), (b, s*9+u, f(b)+v), (a, s*9+u, f(a)+v)], S, 'conc') for (p, q), (u, v) in (((-3, -2.2), (-3, 2.2)), ((-3, 2.2), (3, 2.2)), ((3, 2.2), (3, -2.2)), ((3, -2.2), (-3, -2.2)))]
        [box(m, x, s*9, 2, 2.6, f(x), 266, S, 'conc') for x in (-153, -117, -81, -45, 45, 81, 117, 153)]; [box(m, x, s*9, 2.4, 2.8, 60, 266, S, 'conc') for x in (-268, -230, -192, 192, 230, 268)]
    return m
def slabtower(m, x, y, a, b, h, glass, band='stucco', bend=0.):
    """A hotel of the Strip: a tall thin slab, curved if `bend`, with bands at the top."""
    n = 6; f = lambda t: bend*(t*t-1); [prism(m, *[[(x+a*u, y+f(u)-b), (x+a*v, y+f(v)-b), (x+a*v, y+f(v)+b), (x+a*u, y+f(u)+b)]]*2, D, h, glass, 'panes') for u, v in ((-1+2*i/n, -1+2*(i+1)/n) for i in range(n))]; [prism(m, *[[(x+a*u, y+f(u)-b-.5), (x+a*v, y+f(v)-b-.5), (x+a*v, y+f(v)+b+.5), (x+a*u, y+f(u)+b+.5)]]*2, z, z+3.4, band, 'conc') for z in (h, h*.62) for u, v in ((-1+2*i/n, -1+2*(i+1)/n) for i in range(n))]
def resort(glass='goldglass', h=145, bend=22., wing=True):
    m = Model(); box(m, 0, 0, 82, 56, D, 15, 'stucco', 'shop', 'conc'); slabtower(m, 0, 14, 64, 9, h, glass, bend=bend); wing and slabtower(m, -40, -26, 26, 8, h*.8, glass); [box(m, x, -40, 9, 9, 15, 22, 'greywall', 'rib', 'conc') for x in (20, 46)]; slab(m, 38, -66, 34, 9, 'glass', .6); cyl(m, (70, -52, D), (70, -52, 46), 1.4, 'white', n=6); box(m, 70, -52, 1, 7, 34, 50, 'vermilion', 'panes'); return m
def stratosphere():
    m = Model(); box(m, 0, 0, 60, 44, D, 16, 'stucco', 'shop', 'conc'); box(m, -36, 20, 15, 15, 16, 88, 'stucco', 'balcony', 'conc')
    for k in range(3): a = k*math.tau/3+.5; c, s = math.cos(a), math.sin(a); [cyl(m, (r*c, r*s, z), (q*c, q*s, y), 4.4, 'white', 'conc', 8) for r, z, q, y in ((26, D, 11, 80), (11, 80, 6, 160), (6, 160, 7, 245))]
    turned(m, 0, 0, [(6, 60), (5, 160), (6, 240), (24, 262), (25, 268), (22, 273), (22, 279), (16, 284), (9, 288), (4, 292), (2, 310), (.4, 350)], 'white', 18); return m
def luxor(): m = Model(); slab(m, 0, 0, 98, 98, 'courtyard', 1); prism(m, [(-92, -92), (92, -92), (92, 92), (-92, 92)], [(-1, -1), (1, -1), (1, 1), (-1, 1)], 1, 107, 'blackglass', 'panes'); box(m, 112, 0, 1.6, 1.6, D, 42, 'stucco', 'conc'); [box(m, 0, 118+k*24, 60-k*8, 8, D, 70, 'blackglass', 'panes', 'conc') for k in (0, 1)]; return m
def vegassphere(): m = Model(); turned(m, 0, 0, [(82, D), (82, 6)], 'greywall', 24); turned(m, 0, 0, [(78.5*math.cos(t), 33.5+78.5*math.sin(t)) for t in (-.42, -.2, 0, .25, .5, .75, 1.0, 1.25, 1.54)], 'bluetile', 24); return m
def highroller():
    m = Model(); n = 28; p = lambda i, r, y: (r*math.cos(i*math.tau/n), y, 88+r*math.sin(i*math.tau/n)); [cyl(m, p(i, 78, y), p(i+1, 78, y), .9, 'white', n=5) for i in range(n) for y in (-2, 2)]; [cyl(m, p(i, 78, 0), (0, 0, 88), .22, 'white', n=3) for i in range(0, n, 2)]; [m.box(tuple(c-2.4 for c in p(i, 82, 0)), tuple(c+2.4 for c in p(i, 82, 0)), 'towerglass', 'panes') for i in range(n)]
    [cyl(m, (s*34, t*20, D), (0, t*5, 88), 1.7, 'white', n=6) for s in (1, -1) for t in (1, -1)]; cyl(m, (0, -8, 88), (0, 8, 88), 4, 'white', n=10); box(m, 0, 0, 40, 14, D, 8, 'stucco', 'shop', 'conc'); return m
def ranch(wall='stucco', top='terracotta'):
    m = Model(); hall(m, 0, 0, 8.5, 5.5, 3.3, 2., wall, 'win', top, 3); hall(m, 6, -6, 4, 4.5, 3.1, 1.6, wall, 'shop', top, 2); slab(m, -6, 9, 3.4, 2, 'glass', .3); return m
def joshua():
    """A Joshua tree: a shaggy trunk that forks, with a tuft of stiff leaves on every end."""
    m = Model(); cyl(m, (0, 0, -.5), (0, 0, 2.2), .28, 'jungleplank', n=5)
    for x, y, z in ((1.3, .3, 4.2), (-1.1, .8, 4.6), (.1, -1.2, 5.2), (-.5, -.4, 3.6)): cyl(m, (0, 0, 2), (x, y, z), .2, 'jungleplank', n=4, r2=.16); turned(m, x, y, [(.1, z-.5), (.75, z), (.55, z+.5), (.05, z+1.1)], 'sagegreen', 6)
    return m
def creosote(): m = Model(); [turned(m, x, y, [(.15, -.2), (r, .5), (r*.8, h*.8), (.05, h)], 'sagegreen', 6) for x, y, r, h in ((0, 0, .75, 1.3), (.8, .4, .5, .9), (-.5, .7, .55, 1.))]; return m
def gatepost():
    """One of the two posts of a canyon gate: cloth filled with air, as at the air races."""
    m = Model(); [turned(m, 0, 0, [(3.4-k*.42, k*6-(4 if k == 0 else 0)), (3.4-(k+1)*.42, k*6+6)], 'vermilion' if k % 2 == 0 else 'white', 10) for k in range(6)]; turned(m, 0, 0, [(.9, 36), (.1, 38)], 'vermilion', 10); return m
def suburb():
    """Low houses under tiled roofs round a pool, as the desert towns are full of."""
    m = Model(); [hall(m, x, y, 9.5, 7.5, 3.6, 2.4, c, 'win', 'terracotta', 4) for x, y, c in ((-33, -18, 'stucco'), (-5, -19, 'pinkwall'), (26, -17, 'stucco'), (-32, 17, 'pinkwall'), (0, 19, 'stucco'), (31, 17, 'stucco'))]; [slab(m, x, y, 4, 2.2, 'glass', .3) for x, y in ((-18, -3), (14, 3), (40, -2))]; return m
def stripmall(): m = Model(); box(m, 0, 17, 45, 11, D, 6.5, 'stucco', 'shop', 'conc'); box(m, -36, -14, 9, 16, D, 5.5, 'stucco', 'shop', 'conc'); [box(m, x, 17, 5, 11.6, 6.5, 9, 'terracotta', '') for x in (-28, 8, 34)]; slab(m, 12, -14, 34, 15, 'courtyard', .3); cyl(m, (40, -30, D), (40, -30, 13), .4, 'white', n=5); box(m, 40, -30, .5, 3.4, 9, 14, 'vermilion', ''); return m
def motel(): m = Model(); [hall(m, x, y, a, b, 7, 2, 'stucco', 'balcony', 'conc') for x, y, a, b in ((0, 24, 44, 6), (-38, -4, 6, 21))]; slab(m, 6, -4, 10, 6, 'glass', .4); cyl(m, (34, -26, D), (34, -26, 16), .5, 'white', n=5); box(m, 34, -26, .6, 5, 9, 17, 'seablue', 'panes'); return m
TOWN |= dict(suburb=suburb, stripmall=stripmall, motel=motel); MODELS |= {k: globals()[k] for k in 'hooverdam tillmanbridge resort stratosphere luxor vegassphere highroller suburb stripmall motel ranch joshua creosote gatepost'.split()} | dict(ranch2=lambda: ranch('pinkwall', 'tinroof'), resortbronze=lambda: resort('bronzeglass', 187, 16., False), resortblue=lambda: resort('towerglass', 172, 30., True), resortwhite=lambda: resort('stucco', 120, 0., True))
MODELS |= {k+'_far': (lambda v=v: flatfar(v)) for k, v in dict(suburb=[(x, y, 10, 8, 5.4, c, 'win', 'terracotta') for x, y, c in ((-33, -18, 'stucco'), (-5, -19, 'pinkwall'), (26, -17, 'stucco'), (-32, 17, 'pinkwall'), (0, 19, 'stucco'), (31, 17, 'stucco'))], stripmall=[(0, 17, 45, 11, 7, 'stucco', 'shop', 'conc'), (-36, -14, 9, 16, 5.5, 'stucco', 'shop', 'conc')], motel=[(0, 24, 44, 6, 8, 'stucco', 'balcony', 'conc'), (-38, -4, 6, 21, 8, 'stucco', 'balcony', 'conc')]).items()}
ZERO[7] = (-115.034, 36.236, 89060., 110980.)
PLACES[7] = [('stratosphere',-115.1555,36.1475,70),('vegassphere',-115.1620,36.1209,0),('highroller',-115.1680,36.1176,20),('luxor',-115.1760,36.0955,0),('resort',-115.1745,36.0915,90),('resort',-115.1660,36.1265,60),('resortbronze',-115.1660,36.1290,60),('resortblue',-115.1765,36.1072,90),('resortblue',-115.1767,36.1126,90),('resortwhite',-115.1745,36.1162,90),('resort',-115.1730,36.1200,75),('resortbronze',-115.1730,36.1295,0),('resortblue',-115.1595,36.1375,60),('resortbronze',-115.1670,36.1340,45),('resortwhite',-115.1700,36.1024,0),('resortwhite',-115.1440,36.1700,30),('resort',-115.1470,36.1730,0)]
# ---- Iraq and the Gulf, 1991
add_ramps(adobe=ramp('4a3626', '8e6e4c', 'c2a074', 'eed8ac'), sandwall=ramp('544636', '94826a', 'c6b496', 'f2e6c8'), turquoise=ramp('123c48', '22808a', '4ab8b4', 'b4ecda'), goldleaf=ramp('5a3a10', 'b07c1c', 'e8b83c', 'fff0a4'), goathair=ramp('16141a', '2c2628', '4a4040', '7a6c64'), scudgreen=ramp('262a1e', '4a5236', '78805a', 'aeb488'))
def palms(m, pts): [(cyl(m, (x, y, 0), (x+.5, y, 9), .3, 'bark', n=4), crown(m, (x+.5, y, 9.6), 2.6, 'leaf2')) for x, y in pts]; return m
def flat_house(m, x, y, a, b, h, mat='sandwall'):
    box(m, x, y, a, b, D, h, mat, 'win', 'conc'); [box(m, x+s*(a-.2), y, .2, b, h, h+1, mat, '') for s in (1, -1)]; [box(m, x, y+s*(b-.2), a, .2, h, h+1, mat, '') for s in (1, -1)]; return box(m, x-a*.4, y+b*.3, a*.3, b*.3, h, h+2.6, mat, 'door', 'conc')
def minaret(m, x, y, h, mat='sandwall', r=1.6, cap='turquoise'): turned(m, x, y, [(r*1.3, D), (r, h*.1), (r*.9, h*.72), (r*1.7, h*.74), (r*1.7, h*.78), (r*.7, h*.79), (r*.7, h*.9)], mat, 8); return turned(m, x, y, [(r*.7, h*.9), (r*.9, h*.93), (r*.5, h*.97), (.05, h)], cap, 8)
def onion(m, x, y, z, r, mat='turquoise'): return turned(m, x, y, [(r*.92, z), (r*.95, z+r*.35), (r*1.06, z+r*.75), (r*.92, z+r*1.2), (r*.5, z+r*1.65), (.1, z+r*2.05)], mat, 14)
def mudhouse(w=5.5, d=4.5, mat='adobe', tex='win'): m = Model(); flat_house(m, 0, 0, w, d, 3.6, mat); box(m, w+3.5, -1, 3.4, d-1, D, 2.2, mat, ''); return m
def tent(): m = Model(); [m.poly([(-7, s*3.4, 1.0), (7, s*3.4, 1.0), (6, 0, 2.7), (-6, 0, 2.7)], 'goathair', 'rib') for s in (1, -1)]; [m.poly([(-7, s*3.4, 0), (7, s*3.4, 0), (7, s*3.4, 1.0), (-7, s*3.4, 1.0)], 'goathair', 'rib') for s in (-1,)]; m.poly([(-7, -3.4, 1), (-7, 3.4, 1), (-6, 0, 2.7)], 'goathair'); m.poly([(7, -3.4, 1), (7, 3.4, 1), (6, 0, 2.7)], 'goathair'); return m
OLDTOWN = [(-39+i*15.6, -26+j*17.4, 6.6, 7.4, 6+3*((i*3+j*2) % 3), ('adobe', 'sandwall', 'sandwall', 'adobe')[(i+j*3) % 4]) for i in range(6) for j in range(4)]
def oldtown():
    """Houses of two and three floors wall to wall, flat roofs with a low wall to sleep behind, and lanes hardly wide enough for a cart."""
    m = Model(); [box(m, x, y, a, b, D, h, c, 'win', 'conc') and box(m, x-2.5, y+2.5, 2.2, 2, h, h+2.6, c, 'door', 'conc') for x, y, a, b, h, c in OLDTOWN]; return m
def mosqueblock(): m = Model(); slab(m, 0, 0, 45, 32, 'courtyard'); box(m, -14, 0, 14, 16, D, 10, 'sandwall', 'tower', 'conc'); onion(m, -14, 0, 10, 8.5); minaret(m, 4, 14, 36); [box(m, 18, s*17, 20, 3, D, 5, 'sandwall', 'win', 'conc') for s in (1, -1)]; [flat_house(m, x, s*28, 7, 4, 6, 'adobe') for x in (-34, -18, 24, 38) for s in (1, -1)]; return palms(m, [(14, 0), (22, 6), (22, -6), (32, 0)])
def saddamflats():
    """The flats of the 1980s, built with oil money: slabs of six floors with deep balconies against the sun."""
    m = Model(); [box(m, x, y, 13, 7, D, h, c, 'balcony', 'conc') and box(m, x+4, y, 3, 3, h, h+3, c, '') for x, y, h, c in ((-30, -18, 21, 'sandwall'), (2, -18, 21, 'white'), (32, -18, 15, 'sandwall'), (-30, 18, 15, 'adobe'), (2, 18, 24, 'sandwall'), (32, 18, 21, 'white'))]; return palms(m, [(-14, 0), (14, 2), (30, 0), (-34, 0)])
def ministry(): m = Model(); slab(m, 0, 0, 45, 32, 'courtyard'); box(m, -8, 4, 20, 9, D, 44, 'sandwall', 'tower', 'conc'); box(m, -8, 4, 8, 4, 44, 48, 'conc', ''); box(m, 6, -18, 34, 8, D, 12, 'white', 'win', 'conc'); [box(m, 24+k*5, 14, .8, 12, D, 9, 'sandwall', '') for k in range(4)]; return palms(m, [(-38, -24), (-38, 24), (40, 26)])
def villablock():
    m = Model()
    for i, (x, y) in enumerate([(-31, -17), (0, -17), (31, -17), (-31, 17), (0, 17), (31, 17)]): flat_house(m, x-2, y, 8, 7, 7, ('sandwall', 'white', 'adobe')[(i*2+i//3) % 3]); [box(m, x+a*13.6, y, .25, 13, D, 2.4, 'sandwall', '') for a in (1, -1)]; [box(m, x, y+b*13, 13.6, .25, D, 2.4, 'sandwall', '') for b in (1, -1)]
    return palms(m, [(-20, -8), (12, -26), (42, -10), (-20, 25), (11, 8), (43, 25)])
def swords():
    """The Victory Arch: two pairs of crossed swords in fists of bronze, forty metres high, over a parade ground."""
    m = Model(); slab(m, 0, 0, 210, 30, 'sandwall', .4)
    for x in (-190, 190):
        for s in (1, -1):
            turned(m, x, s*24, [(5, D), (3.4, 3), (2.6, 8), (3.4, 11), (1.4, 13)], 'bronzeglass', 8); p = [(s*(24-26*math.sin(t)), 12+28*math.sin(t*.94)**.8) for t in [k*.18 for k in range(1, 9)]]; [cyl(m, (x+s*.7, a, b), (x+s*.7, c, d), .9-.07*k, 'white', n=5) for k, ((a, b), (c, d)) in enumerate(zip(p, p[1:]))]
    return m
def shaheed():
    """The Martyrs' Monument: an onion dome of turquoise tiles, forty metres high, cut in two halves that stand apart."""
    m = Model(); slab(m, 0, 0, 96, 96, 'white', 3); R = [(16, 3), (18, 9), (20, 17), (18.5, 25), (12, 33), (5, 39), (.4, 43)]
    for s, dx in ((1, 5), (-1, -5)):
        for (r, z), (q, w) in zip(R, R[1:]):
            for k in range(8): a, b = (s*math.pi/2+(-math.pi/2+math.pi*j/8) for j in (k, k+1)); P = lambda t, r_, z_: (dx+r_*math.cos(t), s*0+r_*math.sin(t)*1.0, z_); P = lambda t, r_, z_, dx=dx: (r_*math.cos(t), dx+r_*math.sin(t), z_); m.poly([P(a, r, z), P(b, r, z), P(b, q, w), P(a, q, w)], 'turquoise', 'tiles')
            m.poly([(-r, dx, z), (r, dx, z), (q, dx, w), (-q, dx, w)], 'white')
    return m
def soldier(): m = Model(); turned(m, 0, 0, [(125, D), (62, 6), (40, 10)], 'sandwall', 24); [m.poly([(21*math.cos(a)*r1, 21*math.sin(a)*r1, 22+21*math.sin(a)*r1*.2+z1), (21*math.cos(b)*r1, 21*math.sin(b)*r1, 22+21*math.sin(b)*r1*.2+z1), (21*math.cos(b)*r2, 21*math.sin(b)*r2, 22+21*math.sin(b)*r2*.2+z2), (21*math.cos(a)*r2, 21*math.sin(a)*r2, 22+21*math.sin(a)*r2*.2+z2)], 'copper') for a, b in ((k*math.tau/16, (k+1)*math.tau/16) for k in range(16)) for r1, z1, r2, z2 in ((1, 0, .7, 3), (.7, 3, .02, 5), (1, 0, .02, -1.5))]; [box(m, x, y, 1, 1, 8, 21, 'copper', '') for x, y in square(0, 0, 10)]; box(m, 48, 0, 2.4, 2.4, D, 44, 'white', 'panes'); return m
def shrine(domes=1, wide=60, mat='goldleaf'):
    """A shrine of gold: the court with its walls and gates, the hall, one dome or two and tall minarets."""
    m = Model(); court(m, 0, 0, wide, wide*.8, 7, 11, 'sandwall', 'conc', .5); box(m, -4, 0, 24, 20, D, 15, 'turquoise', 'tower', 'conc'); [box(m, s*wide, 0, 3, 7, D, 19, 'turquoise', 'door', 'conc') for s in (1, -1)]; [onion(m, -4, y, 15, 8.4 if domes == 1 else 7, mat) for y in ((0,) if domes == 1 else (-9, 9))]; [minaret(m, 21, s*17, 38, mat, 2, mat) for s in (1, -1)]; return m
def malwiya():
    """The great mosque of Samarra: walls of brick 240 m by 156 with nothing inside them, and beside it the minaret with a ramp that winds up fifty-two metres."""
    m = Model(); [box(m, x, 0, 1.4, 78, D, 10, 'adobe', 'tower') for x in (-120, 120)]; [box(m, 0, y, 120, 1.4, D, 10, 'adobe', 'tower') for y in (-78, 78)]; box(m, 150, 0, 16, 16, D, 3, 'adobe', ''); z = 3
    for k in range(5): r, q = 15-2.7*k, 9.6; turned(m, 150, 0, [(r, z), (r-.8, z+q-1.2), (r-1.6, z+q-1.2), (r-1.6, z+q)], 'adobe', 14); z += q
    return m
def ziggurat():
    """The Ziggurat of Ur, four thousand years old: a block of brick 62 m by 43 with three great stairs."""
    m = Model(); prism(m, [(-31, -21.5), (31, -21.5), (31, 21.5), (-31, 21.5)], [(-28.5, -19.4), (28.5, -19.4), (28.5, 19.4), (-28.5, 19.4)], D, 12, 'adobe', 'brick'); prism(m, [(-17, -12), (17, -12), (17, 12), (-17, 12)], [(-14, -9), (14, -9), (14, 9), (-14, 9)], 12, 17, 'adobe', '')
    for a, b in (((58, 0), (28, 0)), ((30, 34), (29, 0)), ((30, -34), (29, 0))): dx, dy = b[0]-a[0], b[1]-a[1]; n = math.hypot(dx, dy); u, v = -dy/n*3, dx/n*3; m.poly([(a[0]-u, a[1]-v, .4), (a[0]+u, a[1]+v, .4), (b[0]+u, b[1]+v, 12), (b[0]-u, b[1]-v, 12)], 'sandwall', 'rib'); [m.poly([(a[0]+s*u, a[1]+s*v, 0), (b[0]+s*u, b[1]+s*v, 0), (b[0]+s*u, b[1]+s*v, 12)], 'adobe') for s in (1, -1)]
    return m
def ctesiphon():
    """What is left of the palace of the Persian kings: the widest arch of brick ever built, 37 m high."""
    m = Model(); box(m, 0, 32, 3, 16, D, 30, 'adobe', 'tower'); arc = [(12.8*math.cos(t), 14+20*math.sin(t)) for t in (math.pi*i/8 for i in range(9))]; [box(m, -12, s*14.6, 20, 1.8, D, 20, 'adobe', '') for s in (1, -1)]; [m.poly([(-32, *p), (8, *p), (8, *q), (-32, *q)], 'adobe', 'brick') for p, q in zip(arc, arc[1:])]; [m.poly([(-32, p[0]*1.2, p[1]+3), (8, p[0]*1.2, p[1]+3), (8, q[0]*1.2, q[1]+3), (-32, q[0]*1.2, q[1]+3)], 'adobe', 'brick') for p, q in zip(arc, arc[1:])]; return m
def kuwaittowers():
    """The Kuwait Towers: needles of white concrete with balls covered in blue, green and grey scales, the tallest 187 m."""
    m = Model(); slab(m, 0, 0, 60, 60, 'sandwall'); ball = lambda x, y, z, r: turned(m, x, y, [(r*math.cos(t), z+r*math.sin(t)) for t in (-1.5, -1.1, -.7, -.35, 0, .35, .7, 1.1, 1.5)], 'turquoise', 14)
    turned(m, 0, 0, [(7, D), (5, 60), (3.4, 120), (1.8, 150), (.3, 187)], 'white', 10); ball(0, 0, 74, 16); ball(0, 0, 123, 8); turned(m, 26, 30, [(6, D), (4.4, 60), (2.4, 110), (.3, 147)], 'white', 10); ball(26, 30, 72, 15); turned(m, -24, 32, [(3, D), (1.6, 60), (.3, 113)], 'white', 8); return m
def watertowers(): m = Model(); [(turned(m, x, y, [(2.2, D), (1.8, 20), (3, 24), (11, 34), (12, 36), (11.6, 37.5)], c, 14)) for x, y, c in ((-18, -16, 'white'), (18, -16, 'turquoise'), (0, 0, 'white'), (-18, 16, 'turquoise'), (18, 16, 'white'))]; return m
def refinery():
    """Tanks, columns, pipes and a flare that never goes out."""
    m = Model(); [tank(m, x, y, 12, 11) for x, y in ((-70, -36), (-70, 0), (-70, 36), (-40, -36), (-40, 36))]; [cyl(m, (x, y, D), (x, y, h), r, 'silver', 'rib', 8) for x, y, h, r in ((0, -14, 44, 2.6), (8, -4, 34, 2), (0, 8, 52, 2.2), (14, 12, 28, 3), (24, -10, 38, 1.8))]; [box(m, 12, y, 22, 1.2, 6, 8, 'rust', 'rib') for y in (-20, 18)]; [box(m, x, -28, 8, 6, D, 12, 'rust', 'rib') for x in (4, 26)]; [chimney(m, x, 34, 2.4, 60, 'conc', True) for x in (4, 24)]; cyl(m, (64, 0, D), (64, 0, 70), .8, 'rust', n=5); return m
def maz():
    """The MAZ-543 with the cradle for its missile: eight wheels, and two cabins with the nose of the missile between them. The missile is `scud`."""
    from ground import wheel
    m = Model(); G = 'scudgreen'; [wheel(m, x, s*1.3, .75, .5) for x in (4.6, 2.4, -2.6, -4.8) for s in (1, -1)]; m.box((-6.6, -1.1, 1.0), (6.4, 1.1, 1.5), G)
    for s in (1, -1): y0, y1 = sorted((s*.62, s*1.55)); m.box((4.0, y0, 1.3), (6.7, y1, 2.6), G, 'plate'); m.box((4.6, y0+.04, 2.6), (6.3, y1-.04, 3.2), G); m.box((6.28, y0+.12, 2.65), (6.34, y1-.12, 3.1), 'black'); m.box((-3.4, y0, 1.5), (3.6, y1, 2.35), G, 'panel'); [m.box((x, s*1.57-.02, 1.6), (x+1.4, s*1.57+.02, 2.3), 'olive') for x in (-3.0, -1.2, .6)]
    [m.box((x-.12, -.55, 1.5), (x+.12, .55, 1.95), 'gulldk') for x in (-5.6, -1.5, 2.4)]; m.box((-6.9, -.8, .5), (-6.5, .8, 1.9), 'gulldk'); return m
def scud():
    """The R-17 from its tail, which is the pivot, along +x: 11 m long."""
    m = Model(); G = 'scudgreen'; r = .44; turn = lambda a, b, p, q, c=G: cyl(m, (a, 0, 0), (b, 0, 0), p, c, n=12, r2=q); turn(0, 1.2, .5, r); turn(1.2, 8.6, r, r); turn(8.6, 11.1, r, .04, 'gulldk')
    for i in range(4): a = i*math.pi/2+math.pi/4; u, v = math.cos(a), math.sin(a); m.poly([(0, u*.45, v*.45), (1.8, u*.42, v*.42), (.7, u*.92, v*.92), (0, u*.92, v*.92)], G)
    return m
def wellhead(): m = Model(); cyl(m, (0, 0, 0), (0, 0, 1.6), .3, 'rust', n=6); m.box((-.8, -.2, .8), (.8, .2, 1.1), 'rust'); [m.poly([(math.cos(a)*r, math.sin(a)*r*.8, .12), (math.cos(b)*r, math.sin(b)*r*.8, .12), (0, 0, .13)], 'cowlblack') for a, b, r in ((k*.785, (k+1)*.785, 15+5*(k % 3)) for k in range(8))]; return m
GULFTOWN = dict(oldtown=oldtown, mosqueblock=mosqueblock, saddamflats=saddamflats, ministry=ministry, villablock=villablock)
TOWN |= GULFTOWN; MODELS |= GULFTOWN | {k: globals()[k] for k in 'mudhouse tent swords shaheed soldier shrine malwiya ziggurat ctesiphon kuwaittowers watertowers refinery maz scud wellhead'.split()} | dict(mudhouse2=lambda: mudhouse(6.5, 5, 'sandwall'), shrine2=lambda: shrine(2, 66))
MODELS |= {k+'_far': (lambda v=v: flatfar(v)) for k, v in dict(oldtown=[(x, -26+17.4*1.5, 7, 34, 9+(i % 3), c, 'win', 'conc') for i, (x, c) in enumerate(((-39, 'adobe'), (-22, 'sandwall'), (-6, 'adobe'), (10, 'sandwall'), (25, 'sandwall'), (39, 'adobe')))], mosqueblock=[(-14, 0, 14, 16, 18, 'sandwall', 'tower', 'turquoise'), (4, 14, 1.6, 1.6, 34, 'sandwall', '', 'turquoise'), (0, 28, 45, 4, 6, 'adobe', 'win', 'conc'), (0, -28, 45, 4, 6, 'adobe', 'win', 'conc')], saddamflats=[(-30, -18, 13, 7, 21, 'sandwall', 'balcony', 'conc'), (2, -18, 13, 7, 21, 'white', 'balcony', 'conc'), (32, 0, 13, 25, 18, 'sandwall', 'balcony', 'conc'), (-14, 18, 29, 7, 20, 'sandwall', 'balcony', 'conc')], ministry=[(-8, 4, 20, 9, 46, 'sandwall', 'tower', 'conc'), (6, -18, 34, 8, 12, 'white', 'win', 'conc')], villablock=[(x-2, y, 8, 7, 7, c, 'win', 'conc') for x, y, c in ((-31, -17, 'sandwall'), (0, -17, 'white'), (31, -17, 'adobe'), (-31, 17, 'white'), (0, 17, 'adobe'), (31, 17, 'sandwall'))]).items()}
ZERO[8] = (45.528, 27.901, 95460., 110850.)
PLACES[8] = [('swords',44.3777,33.3056,60),('soldier',44.3880,33.3075,0),('shaheed',44.4467,33.3436,0),('shrine2',44.3380,33.3800,0),('malwiya',43.8800,34.2075,0),('shrine',43.8735,34.1990,0),('shrine',44.0325,32.6164,45),('shrine',44.0400,32.6180,45),('shrine',44.3146,31.9961,30),('ziggurat',46.1030,30.9630,60),('ctesiphon',44.5810,33.0937,0),('kuwaittowers',48.0030,29.3897,0),('watertowers',47.9350,29.3350,0),('watertowers',48.0800,29.1100,0),('refinery',43.4900,34.9950,30),('refinery',47.6700,30.4600,0),('refinery',48.1350,29.0450,0),('refinery',48.1300,28.9800,0),('refinery',50.0500,26.7000,0),('refinery',49.6800,27.0300,0),('refinery',44.4000,33.2600,60),('watertowers',50.2000,26.3000,0)]
# ---- Japan, summer of 1945: what still stood then. The keeps of Okayama and Nagoya had burnt already, that of Kumamoto in 1877
def machiya():
    """Wooden town houses, door to door along the lanes under dark tiles, with a shrine grove or a storehouse in between."""
    m = Model()
    for y in (-24, -8, 8, 24):
        for i, x in enumerate(range(-38, 39, 9)):
            k = (i*7+y) % 5; hall(m, x, y, 4.3, 5.4+(k == 2), 5.2+(k % 3)*.7, 2., ('jungleplank', 'ochre', 'jungleplank', 'chalkwall', 'jungleplank')[k], 'win', 'slate', .3)
    return m
def keep(m, x, y, w, d, n, z, wall='chalkwall', up=4.2):
    """The tower of a castle: a leaning stone base, then storeys that shrink under curved roofs."""
    prism(m, [(x-w-3, y-d-3), (x+w+3, y-d-3), (x+w+3, y+d+3), (x-w-3, y+d+3)], [(x-w-.6, y-d-.6), (x+w+.6, y-d-.6), (x+w+.6, y+d+.6), (x-w-.6, y+d+.6)], D, z, 'greywall', 'bags')
    for i in range(n): k = 1-.62*i/max(n-1, 1); a, b = w*k, d*k; box(m, x, y, a, b, z, z+up, wall, 'win'); eaves(m, x, y, a, b, z+up-.6, 2.2 if i < n-1 else 4.4, 'slate', 1.7); z += up+.7
    [cyl(m, (x, y+s*d*.24, z+2.6), (x, y+s*d*.3, z+4.6), .35, 'goldleaf', n=5) for s in (1, -1)]; return m
def bailey(m, r, wall='chalkwall'):
    slab(m, 0, 0, r, r*.8, 'lawn', .4); [box(m, 0, s*r*.8, r, 1.4, D, 6, 'greywall', 'bags', 'slate') for s in (1, -1)]; [box(m, s*r, 0, 1.4, r*.8, D, 6, 'greywall', 'bags', 'slate') for s in (1, -1)]; [keep(m, s*r, t*r*.8, 5, 5, 2, 6, wall, 3.4) for s, t in ((1, 1), (-1, 1), (1, -1))]; [tree(m, x, y, 7, 7) for x in range(int(-r*.8), int(r*.8), 19) for y in (-r*.62, r*.62)]; return m
def himeji(): m = bailey(Model(), 74); keep(m, 0, 0, 12.5, 9.5, 5, 14, up=4.6); [keep(m, x, y, 5.5, 5.5, 3, 12) for x, y in ((-26, 2), (-26, -20), (-2, -22))]; [box(m, x, y, a, b, D, 16, 'chalkwall', 'win', 'slate') for x, y, a, b in ((-26, -9, 3, 8), (-14, -21, 9, 3))]; return m
def osaka(): m = bailey(Model(), 92); keep(m, 0, 0, 16, 14.5, 5, 14, up=5.6); box(m, 0, 0, 7.2, 6.6, 39, 41.4, 'goldleaf', ''); return m
def shiro(): return keep(bailey(Model(), 52, 'jungleplank'), 0, 0, 10.5, 8.5, 5, 9, 'jungleplank', 3.9)
def shiro3(): return keep(bailey(Model(), 46), 0, 0, 9, 8, 3, 9)
def promotionhall():
    """The Industrial Promotion Hall in Hiroshima by the river, brick under white plaster, with the green dome that is all that was left of it."""
    m = Model(); slab(m, 0, 0, 34, 24); S = 'stucco'; box(m, 0, 12, 24, 7, D, 13, S, 'win', 'copper'); box(m, -17, 0, 7, 14, D, 13, S, 'win', 'copper'); box(m, 17, 0, 7, 14, D, 13, S, 'win', 'copper'); turned(m, 0, 3, [(8.4, D), (8.4, 17.5), (8.9, 17.6), (8.9, 18.6)], S, 12); [box(m, 8.5*math.cos(a), 3+8.5*math.sin(a), .5, .5, 1, 17, 'limestone', '') for a in (k*math.tau/12 for k in range(12))]; dome(m, 0, 3, 18.6, 7.6, 5.4, 'copper', 12); cyl(m, (0, 3, 24), (0, 3, 26.4), .7, 'copper', n=6); [tree(m, x, -20, 5, 5) for x in (-26, -14, 14, 26)]; return m
def torii(h=16.6):
    """The great gate of Miyajima, which stands in the sea at high water."""
    m = Model(); k = h/16.6; V = 'vermilion'; [cyl(m, (0, s*5.4*k, -4), (0, s*4.9*k, 13.4*k), 1.1*k, V, n=8) for s in (1, -1)]; [cyl(m, (x*3.6*k, s*5.4*k, -4), (x*3.2*k, s*5.2*k, 8*k), .55*k, V, n=6) for s in (1, -1) for x in (1, -1)]; [box(m, 0, s*5.2*k, 3.8*k, .35*k, z*k, (z+.7)*k, V, '') for s in (1, -1) for z in (2.2, 6.4)]
    box(m, 0, 0, .6*k, 8.2*k, 9.6*k, 10.9*k, V, ''); box(m, 0, 0, 1.1*k, 10.6*k, 13.2*k, 14.8*k, V, ''); eaves(m, 0, 0, 1.2*k, 11.2*k, 14.8*k, 1.5*k, 'straw', .7*k); box(m, 0, 0, .5*k, .9*k, 10.9*k, 13.2*k, V, ''); return m
def jinja():
    """A great shrine among tall cedars: the gate, the court, the hall under a heavy bark roof."""
    m = Model(); slab(m, 0, 0, 60, 30, 'sandwall', .4); [cyl(m, (46, s*3.2, D), (46, s*2.9, 7.4), .5, 'vermilion', n=6) for s in (1, -1)]; box(m, 46, 0, .4, 4.6, 5.2, 5.9, 'vermilion', ''); box(m, 46, 0, .6, 5.6, 7.2, 8.1, 'vermilion', ''); pavilion(m, 20, 0, 4, 9, .4, 5, 4, 'vermilion', 'straw', .5); box(m, -14, 0, 8, 13, .4, 7, 'vermilion', 'win'); eaves(m, -14, 0, 8, 13, 7, 6, 'straw', 3); box(m, -34, 0, 5, 7, .4, 5, 'vermilion', 'win'); eaves(m, -34, 0, 5, 7, 5, 4, 'straw', 2); [box(m, -10, s*22, 20, 2.4, .4, 4, 'vermilion', 'win', 'straw') for s in (1, -1)]
    [tree(m, x, s*(33+(x % 7)), 8, 12, 'leaf2') for x in range(-58, 60, 13) for s in (1, -1)]; return m
TOWN['machiya'] = machiya; MODELS |= {k: globals()[k] for k in 'machiya himeji osaka shiro shiro3 promotionhall torii jinja'.split()}
MODELS['machiya_far'] = lambda: flatfar([(0, y, 41, 6, 6.6, c, 'win', 'slate') for y, c in ((-24, 'jungleplank'), (-8, 'ochre'), (8, 'jungleplank'), (24, 'chalkwall'))])
ZERO[11] = (130.500, 30.300, 96130., 110860.)
PLACES[11] = [('promotionhall',132.4531,34.3955,90),('shiro',132.4590,34.4027,-90),('torii',132.3180,34.2973,150),('jinja',132.3240,34.2900,150),('himeji',134.6939,34.8394,-90),('osaka',135.5258,34.6873,-90),('shiro3',133.3611,34.4909,-90),('shiro3',132.7656,33.8456,-90),('shiro3',133.5315,33.5608,-90),('twochurch',129.8683,32.7758,200),('dockyard',129.8550,32.7400,60),('dockyard',132.5550,34.2330,0),('dockyard',129.7130,33.1650,30),('steelworks',130.8000,33.8800,0),('steelworks',131.6900,33.2500,0),('thermal',130.9600,33.9300,0),('jinja',131.3750,33.5250,90),('jinja',131.4240,31.9390,90),('jinja',130.8710,31.8850,-120),('jinja',130.5350,33.5220,-90),('bigstationfr',130.8820,33.8850,0),('bigstationfr',135.4960,34.7020,180),('tempelhof',135.4400,34.7870,0),('refinery',131.8050,34.0400,0),('refinery',132.2350,34.1500,0),('steelworks',135.4400,34.6400,0),('justice',135.5010,34.6930,90),('capitol',130.3990,33.5890,0),('capitol',130.5580,31.5960,120)]
# ---- Russia and the Ukraine, summer of 1943
add_ramps(jade=ramp('12241c', '2c5440', '5c8a68', 'a4c4a0'))      # sheet iron painted green
def izba(c='jungleplank', x=0, y=0, m=None, top='straw'):
    """A log house with carved window frames, a lean-to for the cow and a fence round its beans."""
    m = m or Model(); box(m, x, y, 5.2, 3.9, D, 3.5, c, 'win'); roof(m, x, y, 5.9, 4.7, 3.5, 3.6, top, .4); box(m, x-7.6, y, 2.6, 3, D, 2.3, 'jungleplank', 'rib', top); box(m, x+1, y, .55, .55, 5.4, 8.1, 'brickred', 'brick'); [box(m, x+u, y+4, .8, .12, 1.1, 2.5, 'chalkwall', '') for u in (-3, 0, 3)]; box(m, x, y+9, 8.5, .1, D, 1.1, 'jungleplank', ''); return m
def izbas():
    """A street of log houses among cherry trees, as every town was made of outside its few stone streets."""
    m = Model(); C = ('jungleplank', 'ochre', 'jungleplank', 'seablue', 'jungleplank', 'jungleplank', 'jadewood', 'chalkwall')
    for i in range(8): izba(C[i], -35+(i % 4)*24, -23 if i < 4 else 19, m, ('straw', 'tinroof', 'straw', 'jade')[(i*3) % 4])
    [tree(m, x, y, 3, 2.4) for x, y in ((-24, -4), (0, -7), (24, 0), (36, -3), (-38, 5), (12, 4))]; return m
def kupets():
    """The merchants' street: two storeys of brick and plaster over shops, iron roofs painted green and red, carts in the yards."""
    m = Model()
    for s in (1, -1):
        for i, x in enumerate((-33, -11, 11, 33)): k = (i*3+s) % 5; box(m, x, s*24, 10.6, 8, D, 3.8, 'soot', 'shop'); hall(m, x, s*24, 10.6, 8, 8.4+(k % 3)*1.4, 2.8, ('chalkwall', 'ochre', 'brickred', 'pinkwall', 'stucco')[k], 'win', ('jade', 'terracotta', 'tinroof')[k % 3], 2); box(m, x+5, s*24, .9, .9, 9, 14, 'brickred', '')
    [hall(m, x, 2, 7, 3.4, 3, 2, 'jungleplank', 'rib', 'tinroof') for x in (-26, 6)]; [tree(m, x, y, 4, 4) for x, y in ((-10, 2), (22, -3), (36, 5))]; return m
def prospekt():
    """The new avenues of the 1930s: six floors of plaster with cornices, an arch into the yard, lime trees in rows."""
    m = Model()
    for s, c in ((1, 'ochre'), (-1, 'stucco')): box(m, 0, s*25, 44, 8, D, 22, c, 'win'); box(m, 0, s*25, 44.6, 8.6, 18.6, 19.6, 'chalkwall', ''); roof(m, 0, s*25, 44.6, 8.6, 22, 3.4, 'tinroof', 6); box(m, 0, s*33.2, 3.6, .4, D, 8, 'cowlblack', '')
    [box(m, s*38, 0, 7, 17, D, 18, 'greywall', 'win', 'tinroof') for s in (1, -1)]; [tree(m, x, y, 4.4, 5) for x in (-22, -8, 8, 22) for y in (-8, 8)]; return m
def zavod():
    """A works with a saw-tooth roof, its boiler house, and a water tower."""
    m = Model()
    for i in range(5): x = -36+i*13; prism(m, [(x-6.4, -30), (x+6.4, -30), (x+6.4, 6), (x-6.4, 6)], [(x-6.4, -30), (x-6, -30), (x-6, 6), (x-6.4, 6)], 9, 14, 'greywall', 'panes')
    box(m, -10, -12, 33, 18, D, 9, 'brickred', 'win'); box(m, -16, 24, 26, 7, D, 13, 'brickred', 'win', 'tinroof'); chimney(m, 35, 24, 2.6, 56); chimney(m, 27, 24, 2.2, 44); turned(m, 36, -14, [(3, D), (2.4, 16), (5, 18), (5, 25), (.2, 29)], 'brickred', 10); return m
def tserkov():
    """A parish church with its bell tower over the door, green domes, the priest's garden and houses round it."""
    m = Model(); sobor(m, 0, 0, .62, 'chalkwall', 'jade'); [izba('jungleplank', x, y, m) for x, y in ((-30, -26), (30, -26), (-28, 25), (30, 25))]; [tree(m, x, y, 4, 4) for x, y in ((-28, 0), (32, 0), (4, -28))]; return m
def sobor(m, x, y, k=1., wall='chalkwall', cap='goldleaf', bell=0., five=True, tent=False):
    """A Russian cathedral: a white cube with five onion domes, three round apses to the east (-x), and a bell tower to the west if `bell` is its height."""
    a = 15*k; h = 21*k; box(m, x, y, a, a, D, h, wall, 'win'); [turned(m, x-a, y+s*a*.62, [(a*.34, D), (a*.34, h*.62), (.2, h*.74)], wall, 10) for s in (-1, 0, 1)]
    for s, t in square(0, 0, 1): [m.poly([(x+(s*a*1.01 if q else (i-1)*a*.66+a*.33*math.cos(w)), y+((i-1)*a*.66+a*.33*math.cos(w) if q else t*a*1.01), h+a*.3*math.sin(w)) for w in (0, .5, 1.05, 1.57, 2.09, 2.64, math.pi)], wall, '') for i in range(3) for q in (0, 1)]
    roof(m, x, y, a, a, h, 3*k, 'jade', a*.6)
    for u, v, r in [(0, 0, 4.6)]+([(s*9., t*9., 2.9) for s, t in square(0, 0, 1)] if five else []): top = h+(13 if r > 4 else 8)*k; turned(m, x+u*k, y+v*k, [(r*k*.9, h-1), (r*k*.9, top)], wall, 10); onion(m, x+u*k, y+v*k, top, r*k, cap); cyl(m, (x+u*k, y+v*k, top+r*2*k), (x+u*k, y+v*k, top+r*2*k+3*k), .22, 'goldleaf', n=4)
    if bell or not five or tent or k < .9:
        b = bell or 38*k; X = x+a+9*k; w = 5.2*k; hall(m, x+a+3*k, y, 5*k, 6*k, 9*k, 3*k, wall, 'win', 'jade'); z = D
        for i, q in enumerate((.34, .56, .72)): box(m, X, y, w*(1-.14*i), w*(1-.14*i), max(z, D), b*q, wall, 'tower' if i else 'win'); z = b*q
        turned(m, X, y, [(w*.72, z), (w*.5, b*.8), (w*.3, b*.86)], cap, 8); onion(m, X, y, b*.86, w*.34, cap); cyl(m, (X, y, b*.86), (X, y, b), .22, 'goldleaf', n=4)
    return m
def kreml(m, pts, h=13., tall=(), wall='brickred', roofs='jade'):
    """A town's old fortress: a battlemented wall from corner to corner, with a tower at each and more between them. `tall` numbers the gate towers with a spire."""
    n = len(pts); T = []
    for i in range(n):
        p, q = pts[i], pts[(i+1) % n]; L = math.dist(p, q); u = ((q[0]-p[0])/L, (q[1]-p[1])/L); v = (-u[1]*2.2, u[0]*2.2); prism(m, [(p[0]-v[0], p[1]-v[1]), (q[0]-v[0], q[1]-v[1]), (q[0]+v[0], q[1]+v[1]), (p[0]+v[0], p[1]+v[1])], [(p[0]-v[0]*.8, p[1]-v[1]*.8), (q[0]-v[0]*.8, q[1]-v[1]*.8), (q[0]+v[0]*.8, q[1]+v[1]*.8), (p[0]+v[0]*.8, p[1]+v[1]*.8)], D, h, wall, 'bags')
        k = max(1, round(L/130)); T += [(p[0]+(q[0]-p[0])*j/k, p[1]+(q[1]-p[1])*j/k) for j in range(k)]
    for i, (x, y) in enumerate(T):
        if i in tall: box(m, x, y, 8, 8, D, 28, wall, 'tower'); pinnacles(m, square(x, y, 7), .9, 28, 34, 'chalkwall'); box(m, x, y, 5.4, 5.4, 28, 42, wall, 'tower'); turned(m, x, y, [(5, 42), (4.6, 50), (.4, 66)], roofs, 8); turned(m, x, y, [(1.5, 66.), (.1, 71)], 'vermilion', 5)
        else: box(m, x, y, 6, 6, D, 20, wall, 'tower'); spike(m, x, y, 6.6, 20, 36, roofs)
    return m
def kremlin():
    """The Moscow Kremlin above its river: twenty towers, the white cathedrals round Ivan's bell tower, the long yellow palace, the Senate and the Arsenal."""
    m = Model(); kreml(m, [(-300, -400), (-60, -410), (210, -400), (222, -60), (40, 300), (-75, 470), (-190, 100), (-318, -230)], 14, (6, 8, 10, 12, 16)); G = 'goldleaf'; Y = 'ochre'
    slab(m, -30, -260, 210, 90, 'lawn', .5); [sobor(m, x, y, k, 'chalkwall', G) for x, y, k in ((-70, -150, 1.25), (-20, -225, 1.3), (-90, -235, .92))]
    turned(m, 10, -175, [(9, D), (8.4, 34), (7, 36), (6.6, 54), (5, 56), (4.6, 70)], 'chalkwall', 8); onion(m, 10, -175, 70, 5.4, G); cyl(m, (10, -175, 78), (10, -175, 85), .3, G, n=4); box(m, 10, -152, 8, 13, D, 26, 'chalkwall', 'tower'); onion(m, 10, -152, 27, 4, G)
    court(m, -185, -265, 62, 58, 13, 27, Y, 'jade', 6); box(m, -185, -323, 20, 3, 27, 36, 'chalkwall', 'win', 'jade'); court(m, 120, 60, 58, 48, 12, 22, Y, 'jade', 5); turned(m, 158, 60, [(12, 20), (12, 30), (8, 35), (.3, 38)], 'jade', 14); cyl(m, (158, 60, 38), (158, 60, 48), .3, 'zinc', n=4); m.box((158, 60, 44), (163, 60.2, 48), 'vermilion', '')
    court(m, -80, 270, 58, 72, 12, 20, 'stucco', 'jade', 5); hall(m, 140, -120, 26, 60, 18, 4, Y, 'win', 'jade'); [tree(m, x, y, 6, 6) for x, y in ((-240, -120), (-210, -80), (-180, -30), (60, -330), (110, -320), (160, -300), (-150, 40), (20, 150))]
    box(m, 262, 90, 8, 8, D, 6, 'vermilion', ''); box(m, 262, 90, 5, 5, 6, 10, 'soot', ''); return m
def basil():
    """St Basil's on Red Square: a tall tent among eight towers, and no two of its domes alike."""
    m = Model(); box(m, 0, 0, 21, 19, D, 7, 'brickred', 'bags', 'jade'); turned(m, 0, 0, [(7.5, 7), (7, 26), (6.4, 28), (1.4, 46)], 'brickred', 8); onion(m, 0, 0, 46, 2.2, 'goldleaf')
    for i in range(8): a = i*math.tau/8; big = i % 2 == 0; r = 14.5; x, y = r*math.cos(a), r*math.sin(a); z = 27 if big else 20; q = 4.2 if big else 3.1; turned(m, x, y, [(q, 7), (q*.94, z-4), (q*.7, z)], ('brickred', 'chalkwall')[i % 2], 8); onion(m, x, y, z, q*1.05, ('jade', 'vermilion', 'bluetile', 'ochre', 'turquoise', 'jade', 'vermilion', 'bluetile')[i]); cyl(m, (x, y, z+q*2), (x, y, z+q*2+4), .2, 'goldleaf', n=4)
    box(m, 17, -17, 4, 4, D, 18, 'chalkwall', 'tower'); spike(m, 17, -17, 4.4, 18, 30, 'jade'); return m
def gosprom():
    """The House of State Industry at Kharkov, 1928: a half ring of concrete towers joined by bridges, sixty metres high and seen from everywhere."""
    m = Model(); S = 'greywall'
    for i in range(-4, 5):
        a = i*.33; r = 115; x, y = -r*math.cos(a)+60, r*math.sin(a); h = (62, 44, 52, 36, 30)[abs(i)]; box(m, x, y, 13, 12, D, h, S, 'win', 'conc'); box(m, x, y, 6, 6, h, h+6, S, 'win', 'conc'); box(m, x-20, y*1.15, 9, 11, D, h*.7, S, 'win', 'conc')
        if i < 4: b = (i+.5)*.33; X, Y = -r*math.cos(b)+60, r*math.sin(b); box(m, X, Y, 6, 11, D, 16, S, 'win', 'conc'); box(m, X, Y, 3, 13, 24, 30, S, 'win', 'conc')
    cyl(m, (-55, 0, 68), (-55, 0, 100), .5, 'zinc', n=4); return m
def lavra():
    """The Monastery of the Caves above the Dnieper: the great bell tower, and the ruin of the cathedral blown up in 1941."""
    m = Model(); turned(m, 40, 0, [(15, D), (14.4, 26), (12.4, 28), (12, 48), (10, 50), (9.4, 66), (7, 68), (6.4, 78)], 'chalkwall', 8); [cyl(m, (40+r*math.cos(i*math.tau/16), r*math.sin(i*math.tau/16), z), (40+r*math.cos(i*math.tau/16), r*math.sin(i*math.tau/16), z+18), .8, 'chalkwall', n=5) for i in range(16) for z, r in ((29, 13), (50, 10.4))]; onion(m, 40, 0, 78, 6.6, 'goldleaf'); cyl(m, (40, 0, 88), (40, 0, 96), .3, 'goldleaf', n=4)
    box(m, -30, 0, 22, 18, D, 5, 'soot', 'bags'); box(m, -46, -14, 7, 6, D, 22, 'chalkwall', 'win'); onion(m, -46, -14, 22, 5, 'goldleaf'); prism(m, [(-40, 4), (-10, 2), (-12, 20), (-38, 18)], [(-30, 9), (-24, 9), (-24, 12), (-30, 12)], D, 10, 'soot', 'conc'); [hall(m, x, y, a, b, 9, 4, 'chalkwall', 'win', 'jade') for x, y, a, b in ((-10, 56, 44, 7), (-10, -56, 44, 7), (-78, 0, 7, 40))]; sobor(m, -40, -92, .7, 'chalkwall', 'goldleaf'); [tree(m, x, y, 6, 6) for x, y in ((66, 34), (70, -30), (10, 36), (4, -36), (-62, 30))]; return m
def sofia():
    """St Sophia in Kiev: thirteen green and gold domes behind a tall blue and white bell tower."""
    m = Model(); box(m, -20, 0, 26, 27, D, 17, 'chalkwall', 'win', 'jade')
    for x, y, r, z, c in [(-20, 0, 4.6, 29, 'goldleaf')]+[(-20+s*11, t*11, 3.2, 24, 'jade') for s, t in square(0, 0, 1)]+[(-20+s*20, t*20, 3.4, 21, 'jade') for s, t in square(0, 0, 1)]+[(-20+u, v, 2.6, 20, 'jade') for u, v in ((20, 0), (-20, 0), (0, 20), (0, -20))]: turned(m, x, y, [(r*.9, 15), (r*.9, z)], 'chalkwall', 10); onion(m, x, y, z, r, c)
    z = 0
    for q, h in ((7.4, 20), (6.6, 38), (5.6, 54), (4.6, 64)): box(m, 52, 0, q, q, z or D, h, 'seablue', 'tower'); box(m, 52, 0, q+.6, q+.6, h-1, h, 'chalkwall', ''); z = h
    onion(m, 52, 0, 64, 5, 'goldleaf'); [box(m, 0, s*60, 52, 1.2, D, 5, 'chalkwall', '') for s in (1, -1)]; [box(m, s*52, 0, 1.2, 60, D, 5, 'chalkwall', '') for s in (1, -1)]; [tree(m, x, y, 5, 5) for x in (-40, -10, 20) for y in (-44, 44)]; return m
def vokzal():
    """A railway station of the south line, plaster and green iron, a platform roof behind it and a water tower for the engines."""
    m = Model(); hall(m, 0, 0, 7, 46, 9, 4, 'ochre', 'win', 'jade', 3); [hall(m, 0, y, 9, 9, 14, 5, 'chalkwall', 'win', 'jade', 3) for y in (-42, 0, 42)]; box(m, -24, 0, 4, 52, 5, 5.5, 'jungleplank', '', 'tinroof'); [cyl(m, (-24, y, D), (-24, y, 5), .3, 'jungleplank', n=4) for y in range(-48, 49, 12)]; turned(m, -28, 66, [(4, D), (3.4, 14), (5.6, 16), (5.6, 23), (.2, 28)], 'brickred', 10); return m
def melnitsa():
    """A post mill on its hill, the tallest thing for miles."""
    m = Model(); prism(m, square(0, 0, 3.6)[:2]+square(0, 0, 3.6)[:1:-1], square(0, 0, 1.4)[:2]+square(0, 0, 1.4)[:1:-1], D, 3.4, 'jungleplank', 'rib'); box(m, 0, 0, 3, 3.4, 3, 10.6, 'jungleplank', 'rib'); roof(m, 0, 0, 3.6, 4, 10.6, 2.8, 'straw')
    for i in range(4):
        a = i*math.pi/2+.5; c, s = math.cos(a), math.sin(a); P = lambda r, w: (3.9, c*r-s*w, 9.4+s*r+c*w); m.poly([P(1, -.12), P(9, -.12), P(9, .12), P(1, .12)], 'jungleplank', ''); m.poly([P(2.4, .1), P(8.8, .1), P(8.8, 1.7), P(2.4, 1.7)], 'chalkwall', 'rib')
    return m
RUS = dict(izbas=izbas, kupets=kupets, prospekt=prospekt, zavod=zavod, tserkov=tserkov); TOWN |= RUS
MODELS |= RUS | {k: globals()[k] for k in 'kremlin basil gosprom lavra sofia vokzal melnitsa'.split()} | dict(izba43=izba, khata=lambda: izba('chalkwall'), izbatin=lambda: izba('ochre', top='tinroof'), kremltula=lambda: sobor(kreml(Model(), [(-150, -100), (150, -100), (150, 100), (-150, 100)], 10), 0, 0, 1.1, 'brickred', 'jade', 70), kremlkolomna=lambda: sobor(kreml(Model(), [(-190, -120), (120, -150), (200, 60), (-60, 150)], 15), 0, 0, 1.1, 'chalkwall', 'bluetile', 44),
    soborkursk=lambda: sobor(Model(), 0, 0, 1.25, 'ochre', 'jade', 62), soborgold=lambda: sobor(Model(), 0, 0, 1.2, 'chalkwall', 'goldleaf', 58), soborsmolensk=lambda: sobor(kreml(Model(), [(-95, -70), (95, -70), (95, 70), (-95, 70)], 6), 0, 0, 1.75, 'jade', 'goldleaf', 58), soborkharkov=lambda: sobor(Model(), 0, 0, 1.35, 'pinkwall', 'zinc', 80), soborblue=lambda: sobor(Model(), 0, 0, 1.2, 'seablue', 'goldleaf', 60))
for k, v in dict(izbas=[(x, y, 5.6, 4.4, 5.2, ('jungleplank', 'ochre')[i % 2], 'win', ('straw', 'tinroof')[(i+(y > 0)) % 2]) for i, x in enumerate((-35, -11, 13, 37)) for y in (-23, 19)], kupets=[(0, s*24, 43, 8, 11, c, 'win', t) for s, c, t in ((1, 'chalkwall', 'jade'), (-1, 'ochre', 'terracotta'))], prospekt=[(0, s*25, 44, 8, 24, c, 'win', 'tinroof') for s, c in ((1, 'ochre'), (-1, 'stucco'))]+[(s*38, 0, 7, 17, 18, 'greywall', 'win', 'tinroof') for s in (1, -1)], zavod=[(-10, -12, 33, 18, 12, 'brickred', 'win', 'greywall'), (-16, 24, 26, 7, 13, 'brickred', 'win', 'tinroof'), (35, 24, 1.8, 1.8, 56, 'brickred', '', 'soot')], tserkov=[(0, 0, 9, 9, 14, 'chalkwall', 'win', 'jade'), (0, 0, 2.6, 2.6, 25, 'chalkwall', '', 'jade'), (15, 0, 3, 3, 24, 'chalkwall', 'tower', 'jade')]).items(): MODELS[k+'_far'] = lambda v=v: flatfar(v)
ZERO[12] = (36.300, 51.750, 69400., 111250.)
PLACES[12] = [('kremlin',37.6165,55.7525,0),('basil',37.6231,55.7525,90),('bigstationfr',37.6560,55.7765,60),('bigstationfr',37.5670,55.7430,200),('thermal',37.6300,55.7430,0),('steelworks',37.7100,55.7850,20),('soborgold',37.5560,55.7260,90),
  ('soborkursk',36.1925,51.7300,180),('vokzal',36.2280,51.7520,0),('melnitsa',36.0900,51.7000,40),('melnitsa',36.7000,51.0700,80),('melnitsa',36.2700,52.2900,10),('melnitsa',36.3500,51.2500,-30),('vokzal',36.7480,51.0400,90),('vokzal',36.3040,52.3180,90),
  ('soborblue',36.0730,52.9640,180),('vokzal',36.1170,52.9450,30),('soborkharkov',36.2230,49.9900,180),('gosprom',36.2270,50.0065,90),('bigstationfr',36.2050,49.9960,0),('steelworks',36.3500,49.9400,0),('soborgold',36.2320,49.9920,180),('vokzal',36.5800,50.5950,0),('soborkursk',36.5900,50.6000,180),
  ('kremltula',37.6170,54.1955,0),('steelworks',37.6800,54.1700,0),('kremlkolomna',38.7590,55.1040,0),('soborsmolensk',32.0560,54.7890,180),('vokzal',32.0350,54.8000,90),('soborblue',34.3600,53.2480,180),('vokzal',34.3440,53.2100,0),('soborgold',36.2500,54.5070,180),
  ('lavra',30.5573,50.4347,0),('sofia',30.5143,50.4529,0),('soborblue',30.5180,50.4590,0),('soborkharkov',30.5089,50.4447,180),('bigstationfr',30.4900,50.4405,40),('soborgold',34.5520,49.5880,180),('soborblue',39.2080,51.6730,180),('steelworks',39.6300,52.5700,0),('steelworks',35.0000,48.4800,0),('soborgold',35.0650,48.4560,180),('steelworks',37.5700,48.7300,0),('soborgold',31.3080,51.4900,180),('soborkursk',34.8000,50.9080,180),('soborgold',38.5020,52.6250,180),('thermal',40.5000,52.9000,0)]
FIXED = [('hooverdam', 26532., -24400., 0), ('tillmanbridge', 26532., -24940., 0)]      # exactly on the river of the map
# ---- Germany, 1985
def fernsehturm():
    """The television tower on the Alexanderplatz, 365 m: a concrete needle with a steel ball that shows a cross in the sun."""
    m = Model(); slab(m, 0, 0, 56, 44); prism(m, [(-40, -30), (0, -14), (0, 14), (-40, 30)], [(-44, -24), (0, -14), (0, 14), (-44, 24)], 0, 9, 'chalkwall', 'panes'); turned(m, 0, 0, [(16, D), (9, 12), (7, 40), (5, 120), (4.4, 200)], 'chalkwall', 14); turned(m, 0, 0, [(4.4, 200), (11, 204), (15, 210), (16, 216), (15, 222), (11, 228), (4, 232)], 'steel', 18); turned(m, 0, 0, [(16.1, 214.6), (16.1, 217.4)], 'glass', 18); [cyl(m, (0, 0, a), (0, 0, b), r, c, '', 6) for a, b, r, c in ((232, 250, 3.2, 'chalkwall'), (250, 285, 1.8, 'vermilion'), (285, 325, 1.3, 'white'), (325, 365, .7, 'vermilion'))]; return m
def olympiaturm():
    """The tower and the tent roofs of the Munich games, 291 m."""
    m = Model(); slab(m, 0, 0, 22, 22, 'lawn', .4); turned(m, 0, 0, [(8, D), (6, 30), (4.6, 170)], 'chalkwall', 14); turned(m, 0, 0, [(4.6, 170), (10, 174), (11, 176), (11, 184), (8, 188), (9, 190), (9, 194), (4, 198)], 'greywall', 16); turned(m, 0, 0, [(11.1, 177.5), (11.1, 180.5)], 'glass', 16); [cyl(m, (0, 0, a), (0, 0, b), r, c, '', 6) for a, b, r, c in ((198, 246, 2, 'vermilion'), (246, 291, .9, 'white'))]
    for x, y in ((90, 30), (90, -40), (150, 0), (40, 90)): cyl(m, (x, y, 0), (x*1.03, y*1.03, 52), .9, 'steel', '', 6); [m.poly([(x, y, 44), (x+34*math.cos(a), y+34*math.sin(a), 12+6*(k % 2)), (x+34*math.cos(a+.785), y+34*math.sin(a+.785), 18-6*(k % 2))], 'glass', 'panes') for k in range(8) for a in [k*.785]]
    return m
def europaturm(): m = Model(); slab(m, 0, 0, 30, 30); turned(m, 0, 0, [(10, D), (8, 60), (6, 210)], 'chalkwall', 14); turned(m, 0, 0, [(6, 208), (22, 216), (29, 220), (29, 226), (24, 230), (24, 238), (8, 242)], 'greywall', 18); turned(m, 0, 0, [(29.1, 221), (29.1, 225)], 'glass', 18); [cyl(m, (0, 0, a), (0, 0, b), r, c, '', 6) for a, b, r, c in ((242, 285, 3, 'vermilion'), (285, 337, 1.4, 'white'))]; return m
def banktowers():
    """The mirrored twins of the Taunusanlage, 155 m, and the silver tower across the road."""
    m = Model(); slab(m, 0, 0, 74, 44); box(m, -34, 0, 24, 34, D, 16, 'greywall', 'panes', 'conc'); [prism(m, [(x-11, y-15), (x+11, y-15), (x+15, y-9), (x+15, y+9), (x+11, y+15), (x-11, y+15), (x-15, y+9), (x-15, y-9)], [(x-11, y-15), (x+11, y-15), (x+15, y-9), (x+15, y+9), (x+11, y+15), (x-11, y+15), (x-15, y+9), (x-15, y-9)], D, 155, 'glass', 'panes') for x, y in ((-46, -14), (-22, 16))]; box(m, 40, 0, 19, 22, D, 166, 'steel', 'panes', 'conc'); box(m, 40, 0, 12, 14, 166, 171, 'greywall', ''); return m
def mauer():
    """250 m of the Wall: the western face with its round top, the lit strip of sand with a watchtower, and the wall behind it."""
    m = Model(); box(m, 0, 0, 125, 1.2, D, 3.4, 'white', 'conc'); [m.box((x, -1.5, .5), (x+w, -1.2, 2.8), c, '') for x, w, c in ((-110, 14, 'vermilion'), (-84, 22, 'bluetile'), (-50, 9, 'ochre'), (-30, 26, 'jade'), (12, 18, 'vermilion'), (44, 30, 'bluetile'), (86, 12, 'ochre'), (104, 16, 'copper'))]; box(m, 0, 20, 125, 18, D, .35, 'sandwall', ''); box(m, 0, 34, 125, 2.6, D, .6, 'greywall', ''); box(m, 0, 42, 125, .6, D, 3, 'greywall', 'conc'); box(m, 30, 27, 2, 2, D, 8, 'greywall', 'conc'); box(m, 30, 27, 2.8, 2.8, 8, 11, 'chalkwall', 'win', 'conc'); [cyl(m, (x, 30, 0), (x, 30, 7), .15, 'steel', '', 4) for x in range(-110, 125, 44)]; return m
MODELS |= {k: globals()[k] for k in 'fernsehturm olympiaturm europaturm banktowers mauer'.split()}
PLACES[6] = [p if not (p[0] == 'kanzlei' or p[0] == 'flakturm' and p[1] > 13) else (*p, 1945) for p in PLACES[6]]+[('fernsehturm',13.4094,52.5208,250,1985),('olympiaturm',11.5535,48.1744,0,1985),('europaturm',8.6545,50.1354,0,1985),('banktowers',8.6680,50.1140,0,1985),('tallbank',8.6760,50.1120,30,1985)]
WALL = [(13.3990,52.5530),(13.3890,52.5400),(13.3730,52.5330),(13.3745,52.5210),(13.3762,52.5163),(13.3775,52.5080),(13.3910,52.5072),(13.4080,52.5030),(13.4270,52.5060),(13.4430,52.5010),(13.4540,52.4950)]

# ---- Malta, Sicily and Tripolitania, 1942
add_ramps(globigerina=ramp('5a4024', 'a8834e', 'd6b47c', 'f6e2b4'), whitewash=ramp('6a6a74', 'a8a49c', 'dcd4c4', 'fbf4e4'), coppo=ramp('4a2618', '95583a', 'c4865a', 'e6b88a'), silverleaf=ramp('222a22', '46543e', '748266', 'a8b294'), balcony=ramp('123026', '1f5a44', '3c8a68', '86c4a0'))
STONE = 'globigerina'
def cypress(): m = Model(); cyl(m, (0, 0, 0), (0, 0, 2), .22, 'bark', n=5); [m.p.extend(crown(Model(), (0, 0, z), r, 'fir', 1.5, 7).p) for z, r in ((3, 1.2), (4.8, 1.25), (6.6, 1.05), (8.2, .7))]; return m
def olive(): m = Model(); cyl(m, (0, 0, 0), (.4, .1, 1.8), .38, 'bark', n=5, r2=.24); crown(m, (.4, .1, 3.2), 2.2, 'silverleaf', .8); return crown(m, (-1, .8, 3.0), 1.6, 'silverleaf', .8)
def cubes(m, x, y, a, b, h, mat=STONE, i=0):
    """A house of the islands: yellow stone, flat roof with a low wall, a stair hut, and closed wooden balconies in green, red or blue."""
    box(m, x, y, a, b, D, h, mat, 'win', 'conc'); [box(m, x+s*(a-.2), y, .2, b, h, h+.9, mat, '') for s in (1, -1)]; [box(m, x, y+s*(b-.2), a, .2, h, h+.9, mat, '') for s in (1, -1)]; box(m, x-a*.4, y+b*.2, a*.28, b*.3, h, h+2.4, mat, 'door', 'conc')
    if h > 6: s = 1 if y < 0 or not y else -1; box(m, x+a*.3, y+s*(b+.5), 1.3, .5, 3.8, 6.6, ('balcony', 'vermilion', 'bluetile', 'balcony')[i % 4], 'win')
    return m
def maltahouse(): m = Model(); cubes(m, 0, 0, 5, 5.6, 7.2); cubes(m, 8, -1.4, 3, 4, 3.8); return m
def maltahouse2(): m = Model(); cubes(m, 0, 0, 6.4, 4.4, 3.9); box(m, 0, 9, 7, .25, D, 1.3, STONE, ''); box(m, 7, 4.6, .25, 4.6, D, 1.3, STONE, ''); box(m, -7, 4.6, .25, 4.6, D, 1.3, STONE, ''); return m
def casale(c='whitewash', w=6.4): m = Model(); hall(m, 0, 0, w, 4.4, 5.6, 1.5, c, 'win', 'coppo'); hall(m, w+3, -.8, 3, 3.4, 3.2, 1.1, c, '', 'coppo'); box(m, -w*.5, .6, .5, .5, 6, 8, c, ''); return m
def maltablock():
    """A block of the Three Cities: houses of three and four floors shoulder to shoulder round a yard, a balcony on each."""
    m = Model(); [cubes(m, x, y, 7.4, 9, 9+3*((i*3+(y > 0)*2) % 3), i=i+(y > 0)) for i, x in enumerate((-38, -22.8, -7.6, 7.6, 22.8, 38)) for y in (-22, 22)]; [cubes(m, x, 0, 6, 7, 6, i=1) for x in (-34, 30)]; return m
def church(m, x, y, k=1., wall=STONE, cap='brickred', towers=True):
    """A parish church of the south: a front with two bell towers and a dome over the crossing."""
    hall(m, x-6*k, y, 20*k, 7*k, 13*k, 2.6*k, wall, 'win', 'conc'); box(m, x-10*k, y, 6*k, 14*k, D, 12*k, wall, 'win', 'conc'); turned(m, x-10*k, y, [(6.6*k, 14*k), (6.6*k, 19*k)], wall, 12); dome(m, x-10*k, y, 19*k, 6.8*k, 7*k, cap, 12); turned(m, x-10*k, y, [(1.2*k, 26*k), (1.2*k, 29*k), (.1, 31*k)], wall, 6)
    if towers: [(box(m, x+14*k, y+s*8.6*k, 2.9*k, 2.9*k, D, 21*k, wall, 'tower'), turned(m, x+14*k, y+s*8.6*k, [(2.7*k, 21*k), (2.4*k, 23*k), (1.1*k, 25.4*k), (.1, 28*k)], cap, 8)) for s in (1, -1)]
    return m
def maltachurch(): m = Model(); church(m, 0, 0); [cubes(m, x, s*25, 9, 7, 7+3*(k % 2), i=k) for k, x in enumerate((-34, -14, 8, 32)) for s in (1, -1)]; return m
def chiesa(): m = Model(); church(m, 0, 0, .95, 'ochre', 'coppo'); [hall(m, x, s*25, 10, 7, 8+2*(k % 2), 2, ('whitewash', 'ochre', 'pinkwall', 'stucco')[k], 'win', 'coppo') for k, x in enumerate((-34, -12, 11, 34)) for s in (1, -1)]; return m
def rubble():
    """What two years of bombs left: roofless walls of yellow stone, and stones over the street."""
    m = Model()
    for i, (x, y, a, b, h) in enumerate(((-32, -19, 12, 11, 12), (-2, -21, 13, 9, 8), (30, -18, 13, 11, 14), (-31, 18, 12, 12, 9), (2, 19, 14, 10, 13), (33, 20, 10, 10, 6))):
        [box(m, x+u, y+v, p, q, D, h*(1, .5, .8, .3)[(k+i) % 4], STONE, 'win', 'conc') for k, (u, v, p, q) in enumerate(((a, 0, .5, b), (-a, 0, .5, b), (0, b, a, .5), (0, -b, a, .5)))]; turned(m, x+(i % 3-1)*3, y, [(a*.85, 0), (a*.5, 2), (.4, 3.6+i % 3)], (STONE, 'limestone')[i % 2], 7)
    return m
def borgo():
    """A Sicilian town: rows of small plastered houses under round tiles, stepping up and down, with a vine or a tree in the yard."""
    m = Model(); [hall(m, -39+i*15.6, y, 7, 7.2, 5+2.2*((i*5+j*3) % 3), 1.7, ('whitewash', 'ochre', 'stucco', 'whitewash', 'pinkwall')[(i*2+j) % 5], 'win', 'coppo') for i in range(6) for j, y in enumerate((-25, -8.6, 9, 25.4))]; return m
def palazzi():
    """The streets of Palermo and Catania: four floors of plaster and dark stone with iron balconies, shops below."""
    m = Model()
    for s in (1, -1): [(box(m, x, s*22, 14, 10.5, D, 4.6, 'limestone', 'shop'), hall(m, x, s*22, 14, 10.5, 15+3*((i+(s > 0)) % 3), 2, ('ochre', 'pinkwall', 'whitewash')[(i*2+(s > 0)) % 3], 'balcony', 'coppo', 4)) for i, x in enumerate((-31, 0, 31))]
    [tree(m, x, 0, 3.6, 4) for x in (-30, -8, 16, 36)]; return m
def medina():
    """An Arab town by the sea: white cubes, blind to the street, a small dome here and there."""
    m = Model(); [flat_house(m, -39+i*15.6+(j % 2)*2-1, -26+j*17.4, 6.8, 7.6, 4+2.6*((i*3+j*2) % 3), ('whitewash', 'whitewash', 'sandwall', 'whitewash')[(i+j*3) % 4]) for i in range(6) for j in range(4)]; [dome(m, x, y, 6.6, 2.6, 2.4, 'whitewash', 8) for x, y in ((-23, 9), (24, -9))]; return palms(m, [(-15, 1), (16, 17), (32, 0)])
def walls(m, line, h, wide=7., mat=STONE):
    """A bastioned wall along a line of corners, thicker at its foot than at its top."""
    for (x, y), (u, v) in zip(line, line[1:]):
        d = math.hypot(u-x, v-y); a, b = -(v-y)/d, (u-x)/d; q = lambda w: [(x+a*w, y+b*w), (u+a*w, v+b*w), (u-a*w, v-b*w), (x-a*w, y-b*w)]; prism(m, q(wide), q(wide*.62), D, h, mat, 'conc', 'conc')
    return m
def star(r, k, n=5, a0=0.): return [(r*(1 if i % 2 == 0 else k)*math.cos(a0+i*math.pi/n), r*(1 if i % 2 == 0 else k)*math.sin(a0+i*math.pi/n)) for i in range(2*n+1)]
def stelmo():
    """Fort St Elmo at the tip of Valletta: a star of four points, a lighthouse gone, barracks inside, and the lower ring round it."""
    m = Model(); walls(m, star(95, .55, 4), 15, 6); walls(m, [(120, -90), (150, 0), (120, 90), (-20, 125), (-110, 100)], 9, 5); [hall(m, x, y, a, b, 13, 1, STONE, 'win', 'conc') for x, y, a, b in ((-10, 30, 34, 6), (-10, -30, 34, 6), (-46, 0, 6, 24))]; return m
def castille():
    """The top of Valletta: the Auberge de Castille, two cavaliers of solid stone, the Upper Barrakka with its arches over the harbour, and the land front."""
    m = Model(); court(m, 0, 0, 27, 25, 9, 19, STONE, 'conc', .6); box(m, 27, 0, 1.4, 7, D, 22, 'whitewash', 'tower'); cyl(m, (0, 0, 19), (0, 0, 34), .25, 'white', n=5); m.poly([(0, 0, 33), (0, 6, 33), (0, 6, 29.6), (0, 0, 29.6)], 'vermilion')
    [prism(m, [(x-30, y-24), (x+30, y-24), (x+36, y+24), (x-24, y+24)], [(x-25, y-19), (x+25, y-19), (x+31, y+19), (x-19, y+19)], D, 26, STONE, 'conc', 'conc') for x, y in ((-86, 6), (-96, 118))]; [box(m, 70+i*7, -62, .9, 1.4, D, 11, STONE, '') for i in range(-6, 7)]; box(m, 70, -62, 45, 1.4, 11, 12.6, STONE, '')
    return walls(m, [(120, -90), (40, -84), (-60, -80), (-150, -110), (-165, -20), (-135, 20), (-165, 90), (-140, 150), (-165, 220)], 21, 9)
def pauls(): m = Model(); hall(m, 0, 0, 24, 10, 13, 3, STONE, 'win', 'conc'); box(m, 26, 0, 4.4, 4.4, D, 34, STONE, 'tower'); box(m, 26, 0, 3.4, 3.4, 34, 42, STONE, 'tower'); spike(m, 26, 0, 3.4, 42, 64, STONE, 'conc'); return m
def stangelo():
    """Fort St Angelo on the point of Birgu, four storeys of guns above the water."""
    m = Model()
    for r, h in ((1, 9), (.78, 17), (.55, 25)): prism(m, [(120*r, 0), (60*r, 50*r), (-110*r, 60*r), (-110*r, -60*r), (60*r, -50*r)], [(114*r, 0), (56*r, 45*r), (-108*r, 55*r), (-108*r, -55*r), (56*r, -45*r)], D, h, STONE, 'win', 'conc')
    hall(m, -30, 0, 16, 9, 34, 1, STONE, 'win', 'conc'); cyl(m, (-20, 0, 34), (-20, 0, 47), .25, 'white', n=5); return m
def mostadome():
    """The Rotunda of Mosta, one of the widest domes there are. On 9 April 1942 a bomb came through it during Mass, and did not go off."""
    m = Model(); turned(m, -8, 0, [(27, D), (27, 20), (28, 21), (28, 23)], STONE, 24); dome(m, -8, 0, 23, 26, 25, 'whitewash', 24); turned(m, -8, 0, [(3.4, 47), (3.4, 53), (4, 53.4), (.2, 59)], STONE, 10); box(m, 26, 0, 7, 19, D, 17, STONE, 'win', 'conc'); pillars(m, [(34.4, y) for y in range(-12, 13, 5)], 1.1, D, 14, STONE); pediment(m, 33, 0, 3.4, 14, 14.4, 5, STONE); box(m, 33, 0, 3.4, 14, 13.6, 14.6, STONE, ''); [(box(m, 27, s*22, 4, 4, D, 27, STONE, 'tower'), dome(m, 27, s*22, 27, 3.4, 4, STONE, 8)) for s in (1, -1)]; return m
def mdina():
    """The Silent City on its hill: walls with a dry moat, palaces, and the cathedral with its red and white dome."""
    m = Model(); walls(m, [(-150, -40), (-120, -115), (-20, -128), (70, -110), (150, -50), (165, 40), (90, 105), (-10, 128), (-110, 100), (-160, 40), (-150, -40)], 15, 6); church(m, 40, 20, 1.5, STONE, 'terracotta')
    [cubes(m, x, y, 13+(i % 3)*3, 11+(i % 2)*3, 11+3*(i % 3), i=i) for i, (x, y) in enumerate(((-110, -30), (-104, 24), (-70, -76), (-66, -20), (-70, 50), (-24, -90), (-20, -40), (-24, 88), (24, -84), (22, -40), (66, -64), (108, -20), (118, 34), (76, 70), (20, 90)))]; return m
def gozocitadel():
    m = Model(); walls(m, [(-95, -20), (-70, -70), (10, -62), (75, -40), (90, 20), (40, 66), (-40, 60), (-95, -20)], 24, 7); prism(m, [(-86, -20), (-64, -62), (72, -34), (82, 18), (36, 58), (-36, 52)], [(-86, -20), (-64, -62), (72, -34), (82, 18), (36, 58), (-36, 52)], D, 17, STONE, 'conc', 'conc'); church(m, 20, 0, 1.15, STONE, STONE); [cubes(m, x, y, 9, 8, 25, i=i) for i, (x, y) in enumerate(((-55, -30), (-50, 10), (-20, 36), (-26, -42)))]; return m
def temple(n=(6, 13), r=.75, step=3.1, h=7.6):
    """A Doric temple, as the Greeks left it: steps, columns, architrave and both gables, and no roof."""
    m = Model(); a, b = (n[1]-1)*step/2, (n[0]-1)*step/2; [box(m, 0, 0, a+2.4-i*.5, b+2.4-i*.5, D, .5*(i+1), 'ochre', '') for i in range(3)]; pts = {(-a+i*step, s*b) for i in range(n[1]) for s in (1, -1)} | {(s*a, -b+i*step) for i in range(n[0]) for s in (1, -1)}; [turned(m, x, y, [(r, 1.5), (r*.78, h), (r*1.3, h+.4)], 'ochre', 8) for x, y in sorted(pts)]
    [box(m, 0, s*b, a+1, .9, h+.4, h+2.6, 'ochre', '') for s in (1, -1)]; [box(m, s*a, 0, .9, b+1, h+.4, h+2.6, 'ochre', '') for s in (1, -1)]; [prism(m, [(s*a-.8, -b-1), (s*a+.8, -b-1), (s*a+.8, b+1), (s*a-.8, b+1)], [(s*a-.8, -.15), (s*a+.8, -.15), (s*a+.8, .15), (s*a-.8, .15)], h+2.6, h+5, 'ochre', '') for s in (1, -1)]; return m
def theatre():
    """The Greek theatre of Taormina, cut into the rock with Etna behind the stage."""
    m = Model(); t = [i*math.pi/16-math.pi/2 for i in range(17)]
    for k in range(6): r = 18+k*6; [prism(m, [(-r*math.cos(p), r*math.sin(p)), (-r*math.cos(q), r*math.sin(q)), (-(r+6)*math.cos(q), (r+6)*math.sin(q)), (-(r+6)*math.cos(p), (r+6)*math.sin(p))], [(-r*math.cos(p), r*math.sin(p)), (-r*math.cos(q), r*math.sin(q)), (-(r+6)*math.cos(q), (r+6)*math.sin(q)), (-(r+6)*math.cos(p), (r+6)*math.sin(p))], D, 1.5+k*2.6, 'limestone', 'conc', 'conc') for p, q in zip(t, t[1:])]
    [box(m, 12, y, 2.4, w, D, h, 'brickred', 'tower') for y, w, h in ((-32, 9, 16), (-13, 5, 11), (13, 5, 9), (32, 9, 17))]; pillars(m, [(8, y) for y in (-20, -16, 16, 20)], .6, D, 8, 'marble' if 'marble' in render.R else 'limestone'); return m
def palermocath():
    """The cathedral of Palermo: a Norman fortress of yellow stone, four slim towers, two arches to the bell tower and a dome added much later."""
    m = Model(); hall(m, 0, 0, 46, 13, 21, 3, 'ochre', 'win', 'conc'); [box(m, 0, s*17, 42, 5, D, 14, 'ochre', 'win', 'conc') for s in (1, -1)]; [(box(m, x, s*12, 3, 3, D, 38, 'ochre', 'tower'), spike(m, x, s*12, 2.4, 38, 46, 'ochre', 'conc')) for x in (46, -44) for s in (1, -1)]; turned(m, -28, 0, [(7.6, 22), (7.6, 31)], 'ochre', 14); dome(m, -28, 0, 31, 7.8, 9, 'zinc', 14); box(m, 74, 0, 7, 7, D, 44, 'ochre', 'tower'); [box(m, 60, s*7, 9, 1.2, 14, 18, 'ochre', '') for s in (1, -1)]; pinnacles(m, square(74, 0, 6), 1.2, 44, 52, 'ochre'); [tree(m, x, 40, 5, 9) for x in range(-40, 50, 20)]; return m
def maniace(): m = Model(); court(m, 0, 0, 26, 26, 8, 16, 'limestone', 'conc', .4); [(turned(m, x, y, [(5.4, D), (5, 20)], 'limestone', 12), dome(m, x, y, 20, 5, .6, 'conc', 12)) for x, y in square(0, 0, 25)]; walls(m, [(-60, -30), (40, -44), (70, 0), (40, 44), (-60, 30)], 7, 4, 'limestone'); return m
def stele(): m = Model(); turned(m, 0, 0, [(14, D), (13, 12), (9, 13), (2, 13.2)], 'limestone', 8); turned(m, 0, 0, [(3.4, 12), (2.8, 50), (3.6, 51), (2.2, 53)], 'whitewash', 8); turned(m, 0, 0, [(1.3, 53), (1.5, 56), (.7, 58.6), (.6, 60)], 'goldleaf', 8); return m
def redcastle():
    """Assaraya al-Hamra, the Red Castle of Tripoli, with the two columns on the sea front that carry a ship and a horseman."""
    m = Model(); prism(m, [(-62, -46), (52, -58), (66, 30), (-40, 56)], [(-57, -41), (47, -52), (61, 26), (-36, 50)], D, 19, 'terracotta', 'conc', 'conc'); [box(m, x, y, a, b, 19, h, c, 'win', 'conc') for x, y, a, b, h, c in ((-20, 0, 26, 18, 25, 'sandwall'), (28, -18, 16, 20, 28, 'terracotta'), (20, 20, 14, 8, 24, 'whitewash'))]; [cyl(m, (92, y, D), (92, y, 21), 1.1, 'whitewash', n=8, r2=.9) for y in (-14, 14)]; return palms(m, [(80, y) for y in range(-60, 61, 15)])
def tripolicath(): m = Model(); hall(m, 0, 0, 30, 9, 19, 3, 'whitewash', 'win', 'coppo'); [hall(m, 0, s*14, 28, 5, 11, 2, 'whitewash', 'win', 'coppo') for s in (1, -1)]; box(m, -20, 0, 8, 17, D, 18, 'whitewash', 'win', 'coppo'); turned(m, -20, 0, [(8.4, 18), (8.4, 27)], 'whitewash', 12); dome(m, -20, 0, 27, 8.6, 9.4, 'coppo', 12); box(m, 22, 26, 4.2, 4.2, D, 46, 'whitewash', 'tower'); spike(m, 22, 26, 4.4, 46, 56, 'coppo', 'tiles'); return palms(m, [(50, y) for y in (-24, -8, 8, 24)])
def leptis():
    """Leptis Magna: the arch, a street of columns and the theatre of an emperor's home town, half in the sand."""
    m = Model(); [box(m, x, y, 2.2, 2.2, D, 10, 'limestone', '') for x, y in square(-60, 0, 7)]; box(m, -60, 0, 9.4, 9.4, 10, 14, 'limestone', ''); [cyl(m, (-40+i*7, s*9, D), (-40+i*7, s*9, 7 if (i*5+s) % 4 else 3), .6, 'whitewash', n=6) for i in range(20) for s in (1, -1)]; walls(m, [(20, 24), (84, 24), (84, 70), (20, 70), (20, 24)], 9, 1.6, 'limestone'); [turned(m, 130, -10, [(34-k*5, D), (34-k*5, 9-k*1.7)], 'limestone', 14, .8) for k in range(4)]; return m
def amphitheatre():
    """The amphitheatre of Thysdrus, El Djem: three rows of arches 36 m high in the middle of the plain, with a gap on one side."""
    m = Model(); n = 40; E = lambda i, k: (74*k*math.cos(i*math.tau/n), 61*k*math.sin(i*math.tau/n))
    for i in range(n):
        h = 36 if i < 25 else 24 if i < 28 else 12 if i < 34 else 24; [prism(m, [E(i, a), E(i+1, a), E(i+1, b), E(i, b)], [E(i, a), E(i+1, a), E(i+1, b), E(i, b)], D, z, 'ochre', t, 'conc') for a, b, z, t in ((1, .9, h, 'tower'), (.9, .72, min(h, 22), 'conc'), (.72, .58, 9, 'conc'))]
    return m
def kairouan():
    """The Great Mosque of Kairouan: a yard as big as a field, and a minaret of three steps like a watchtower."""
    m = Model(); court(m, 0, 0, 62, 38, 9, 9, 'whitewash', 'conc', .4); box(m, -56, 0, 18, 38, D, 10, 'whitewash', 'win', 'conc'); dome(m, -64, 0, 10, 6, 6.4, 'whitewash', 12); dome(m, -38, 0, 10, 5, 5.4, 'whitewash', 12); z = 0
    for r, h in ((5.4, 19), (4, 24.5), (2.8, 28)): box(m, 62, 0, r, r, z or D, h, 'sandwall', 'tower'); z = h
    dome(m, 62, 0, 28, 2.8, 3.4, 'whitewash', 8); return m
MED = {k: globals()[k] for k in 'maltablock maltachurch rubble borgo palazzi chiesa medina'.split()}; TOWN |= MED
MODELS |= MED | {k: globals()[k] for k in 'cypress olive maltahouse maltahouse2 casale stelmo castille pauls stangelo mostadome mdina gozocitadel temple theatre palermocath maniace stele redcastle tripolicath leptis amphitheatre kairouan'.split()} | dict(casale2=lambda: casale('ochre', 5.4))
ROWS = lambda C, h, t, top='conc': [(x, y, 7.4, 9, h+3*((i+(y > 0)) % 2), C[(i+(y > 0)) % len(C)], t, top) for i, x in enumerate((-38, -22.8, -7.6, 7.6, 22.8, 38)) for y in (-22, 22)]
for k, v in dict(maltablock=ROWS((STONE,), 10, 'win'), medina=ROWS(('whitewash', 'sandwall'), 5, 'win'), borgo=ROWS(('whitewash', 'ochre', 'stucco'), 7, 'win', 'coppo'), palazzi=[(0, s*22, 45, 10.5, 18, c, 'balcony', 'coppo') for s, c in ((1, 'ochre'), (-1, 'pinkwall'))], rubble=[(x, y, 11, 9, h, STONE, 'win', 'conc') for x, y, h in ((-32, -19, 7), (0, -20, 4), (30, -18, 8), (-31, 18, 5), (2, 19, 7), (33, 20, 3))],
    maltachurch=[(-6, 0, 20, 7, 15, STONE, 'win', 'conc'), (-10, 0, 5, 5, 25, STONE, '', 'brickred'), (14, 0, 2.9, 11, 22, STONE, 'tower', 'brickred')]+[(0, s*25, 43, 7, 8, STONE, 'win', 'conc') for s in (1, -1)], chiesa=[(-6, 0, 20, 7, 15, 'ochre', 'win', 'coppo'), (-10, 0, 5, 5, 25, 'ochre', '', 'coppo'), (14, 0, 2.9, 11, 22, 'ochre', 'tower', 'coppo')]+[(0, s*25, 43, 7, 9, 'whitewash', 'win', 'coppo') for s in (1, -1)]).items(): MODELS[k+'_far'] = lambda v=v: flatfar(v)
ZERO[13] = (14.477, 35.857, 90530., 110950.)
PLACES[13] = [('stelmo',14.5190,35.9020,45),('castille',14.5110,35.8957,45),('pauls',14.5122,35.9002,-45),('stangelo',14.5183,35.8918,130),('mostadome',14.4258,35.9100,180),('mdina',14.4030,35.8863,0),('gozocitadel',14.2394,36.0465,0),('dockyard',14.5140,35.8840,30),('maltachurch',14.2445,36.0290,180),('lighthouse',14.5680,35.8210,0),
  ('palermocath',13.3562,38.1145,-15),('bigstationfr',13.3670,38.1095,-45),('dockyard',13.3680,38.1300,0),('temple',13.5925,37.2895,0),('temple',12.8325,37.9415,0),('temple',12.8350,37.5865,0),('theatre',15.2925,37.8525,200),('maniace',15.2955,37.0535,-90),('stele',15.5630,38.1960,0),('dockyard',15.2130,37.2250,90),('refinery',15.1950,37.1900,0),('dockyard',15.0930,37.4980,0),('dockyard',13.5270,37.2850,0),('lighthouse',15.6510,38.2660,0),('lighthouse',14.4910,36.7900,0),
  ('redcastle',13.1805,32.8955,60),('tripolicath',13.1870,32.8915,30),('dockyard',13.1930,32.9010,0),('leptis',14.2920,32.6380,20),('amphitheatre',10.7069,35.2964,0),('kairouan',10.1040,35.6815,100)]

# ---- Sinai, the Levant and the Nile, 1973
def quad(x, y, a): return [(x-a, y-a), (x+a, y-a), (x+a, y+a), (x-a, y+a)]
def pyramid(m, x, y, a, h, cap=0., n=14):
    """Steps of stone worn soft; `cap` is how much of the smooth casing is left at the top."""
    for i in range(n): r, q = a*(1-i/n), a*(1-(i+1)/n); mat = 'limestone' if i/n >= 1-cap else 'adobe'; prism(m, quad(x, y, r), quad(x, y, q if i/n >= 1-cap else q+a*.02), h*i/n if i else D, h*(i+1)/n, mat, '' if i/n >= 1-cap else 'brick')
    return m
def giza():
    """The three pyramids in their true places, 147, 144 and 65 metres high when new, the small ones of the queens, and the Sphinx looking east."""
    m = Model(); pyramid(m, 0, 0, 115, 139); pyramid(m, -335, -355, 107, 136, .22); pyramid(m, -575, -740, 52, 61, n=9); [pyramid(m, 160, -20-i*52, 23, 26, n=5) for i in range(3)]; [pyramid(m, -590+i*46, -850, 19, 21, n=5) for i in range(3)]
    box(m, 505, -430, 30, 6, D, 9, 'adobe', 'brick'); [box(m, 550, -430+t*7, 17, 2.4, D, 5, 'adobe', '') for t in (1, -1)]; box(m, 532, -430, 5, 4.6, 9, 14, 'adobe', ''); turned(m, 534, -430, [(5.4, 13), (5.6, 17), (3, 21)], 'adobe', 8)
    [box(m, 230+(i % 4)*34, 60-(i//4)*44, 12, 8, D, 5, 'adobe', 'brick') for i in range(12)]; box(m, 565, -350, 20, 20, D, 11, 'limestone', 'tower'); return m
def saqqara():
    """The first pyramid of all, in six great steps, and the broken wall round it."""
    m = Model(); [box(m, 0, 0, 60-i*9, 54-i*9, D if i == 0 else i*10, (i+1)*10, 'adobe', 'brick') for i in range(6)]; [box(m, x, 0, 2.4, 138, D, 7, 'adobe', 'tower') for x in (-150, 150)]; [box(m, 0, y, 150, 2.4, D, 7, 'adobe', 'tower') for y in (-138, 138)]; return m
def cairotower():
    """The Tower of Cairo on its island, 187 m, a lattice like a lotus stalk."""
    m = Model(); slab(m, 0, 0, 20, 20); turned(m, 0, 0, [(7.6, D), (6.6, 90), (6.4, 150), (8.4, 156), (9.4, 164), (8, 165), (5, 166), (4.6, 172), (.5, 173), (.3, 187)], 'terracotta', 14); return m
def cairocitadel():
    """The Citadel of Saladin with the mosque of Muhammad Ali: one great dome, half domes round it, and two minarets like pencils."""
    m = Model(); walls(m, [(-150, -60), (-60, -130), (90, -110), (160, -10), (130, 100), (-10, 135), (-130, 80), (-150, -60)], 17, 7, 'sandwall'); box(m, 0, 0, 84, 74, D, 14, 'sandwall', 'tower', 'courtyard')
    box(m, -14, 0, 21, 21, 14, 36, 'limestone', 'win', 'conc'); dome(m, -14, 0, 36, 11, 16, 'zinc', 16); [dome(m, -14+a*14, b*14, 36, 5, 5, 'zinc', 10) for a, b in square(0, 0, 1)]; [turned(m, 12, y, [(2.6, 14), (2.2, 60), (3.2, 61), (3.2, 63), (1.8, 64), (1.8, 80), (.1, 96)], 'limestone', 10) for y in (-20, 20)]; court(m, 40, 0, 26, 27, 5, 22, 'limestone', 'conc', .6); return m
def oldcairo():
    """Sultan Hassan and al-Rifa'i side by side, the tallest walls of the old city."""
    m = Model(); [(box(m, 0, y, 60, 26, D, 34, 'sandwall', 'tower'), dome(m, -48, y, 34, 11, 15, 'sandwall', 14), minaret(m, -30, y+s*20, h, 'sandwall', 3)) for y, s, h in ((-34, -1, 82), (34, 1, 66))]; return m
def oldjerusalem():
    """The old city inside its walls: the golden Dome of the Rock on its platform, al-Aqsa with its silver dome, the domes of the Holy Sepulchre and roofs upon roofs."""
    m = Model(); W = [(400, -480), (430, 20), (410, 420), (60, 455), (-230, 400), (-470, 60), (-420, -300), (-130, -470), (400, -480)]; walls(m, W, 13, 5, 'limestone'); [box(m, x, y, 6, 6, D, 17, 'limestone', 'tower') for x, y in W[:-1]]
    slab(m, 255, -40, 145, 238, 'limestone', 5); slab(m, 250, 0, 80, 85, 'chalkwall', 8); turned(m, 250, 0, [(27, 8), (27, 20), (26, 21), (11.5, 22), (11, 30)], 'turquoise', 8); dome(m, 250, 0, 30, 11.6, 15, 'goldleaf', 18); cyl(m, (250, 0, 44), (250, 0, 48), .3, 'goldleaf', n=5)
    box(m, 255, -225, 28, 40, 5, 20, 'limestone', 'win', 'conc'); dome(m, 255, -245, 20, 8, 11, 'zinc', 14); minaret(m, 150, -235, 37, 'limestone', 2, 'zinc')
    box(m, -170, 130, 38, 26, D, 17, 'limestone', 'win', 'conc'); dome(m, -186, 130, 17, 12, 13, 'zinc', 14); dome(m, -152, 130, 17, 6, 8, 'limestone', 12); box(m, -140, 150, 5, 5, D, 32, 'limestone', 'tower'); box(m, -110, 95, 5, 5, D, 46, 'limestone', 'tower', 'brickred'); box(m, -430, 0, 18, 34, D, 16, 'limestone', 'tower'); minaret(m, -430, -30, 34, 'limestone', 2, 'limestone')
    for i in range(12):
        for j in range(14):
            x, y = -370+i*42+(j % 3)*7, -380+j*56+(i % 3)*6
            if x < 85 and -(x+470)*1.16-30 < y+300 and abs(y) < 395-max(0, -x-200)*1.35 and math.hypot(x+165, y-130) > 66: h = 7+(i*7+j*5) % 4*2; box(m, x, y, 16+(i*j) % 5, 21, D, h, 'limestone' if (i+j) % 3 else 'sandwall', 'win', 'conc'); (i*5+j*3) % 4 == 0 and dome(m, x, y, h, 5, 3.6, 'limestone', 8)
    return m
def bahai():
    """The shrine on Mount Carmel, white under a dome of gilded tiles, with its garden going down to the bay."""
    m = Model(); [slab(m, 40+i*26, 0, 13, 34-i*3, 'lawn', 1-i*.2) for i in range(5)]; court(m, 0, 0, 15, 15, 3, 12, 'chalkwall', 'conc', .6); box(m, 0, 0, 11, 11, D, 21, 'chalkwall', 'win'); turned(m, 0, 0, [(8.6, 21), (8.6, 29)], 'chalkwall', 12); dome(m, 0, 0, 29, 9, 11, 'goldleaf', 16); [cypress_(m, x, y) for x in range(24, 140, 18) for y in (-9, 9)]; return m
def cypress_(m, x, y): return spike(m, x, y, 1.8, .6, 12, 'fir')
def shalom(): m = Model(); box(m, 0, 0, 40, 24, D, 14, 'chalkwall', 'shop', 'conc'); box(m, 0, 0, 30, 12, 14, 130, 'chalkwall', 'win', 'conc'); box(m, 0, 0, 8, 6, 130, 142, 'greywall', ''); return m
def umayyad():
    """The great mosque of Damascus: the long hall, the marble court, the Dome of the Eagle and three minarets, in the middle of the covered markets."""
    m = Model(); court(m, 10, 0, 50, 78, 9, 12, 'limestone', 'conc', .4); hall(m, -36, 0, 18, 78, 15, 8, 'limestone', 'win', 'zinc'); hall(m, -34, 0, 24, 9, 22, 7, 'limestone', 'win', 'zinc'); turned(m, -36, 0, [(9, 26), (9, 32)], 'limestone', 8); dome(m, -36, 0, 32, 9, 12, 'zinc', 16); [minaret(m, x, y, h, 'limestone', 3, 'zinc') for x, y, h in ((-56, 74, 77), (-56, -74, 64), (60, 0, 66))]
    [hall(m, x, y, a, b, 8, 4, 'sandwall', '', 'zinc') for x, y, a, b in ((-10, 130, 6, 46), (-70, 120, 5, 60), (30, -130, 6, 44))]; return m
def crak():
    """The Krak of the Knights, the strongest castle the crusaders built: two rings of wall with round towers, on a spur above the plain of Homs."""
    m = Model(); out = [(95, -10), (62, 58), (-20, 70), (-92, 44), (-100, -36), (-40, -66), (52, -60), (95, -10)]; walls(m, out, 18, 6, 'limestone'); [cyl(m, (x, y, D), (x, y, 23), 8, 'limestone', 'tower', 10) for x, y in out[:-1]]; prism(m, [(p*.66, q*.62) for p, q in out[:-1]], [(p*.56, q*.52) for p, q in out[:-1]], D, 32, 'limestone', 'brick', 'conc'); [cyl(m, (x, y, D), (x, y, 42), 9, 'limestone', 'tower', 10) for x, y in ((-54, 20), (-54, -18), (-30, 0))]; return m
def baalbek():
    """The temples of Baalbek: Bacchus nearly whole, and the six columns that are left of Jupiter, twenty metres of stone each."""
    m = Model(); slab(m, 0, 0, 66, 46, 'limestone', 7); [cyl(m, (-20+i*7.6, 24, 7), (-20+i*7.6, 24, 27), 1.2, 'ochre', '', 8) for i in range(6)]; box(m, -1, 24, 21, 1.4, 27, 31, 'ochre', ''); box(m, 0, -72, 24, 10, D, 22, 'ochre', '', 'conc'); [cyl(m, (-31+i*4.8, -72+s*17, 4), (-31+i*4.8, -72+s*17, 22), 1, 'ochre', '', 8) for i in range(14) for s in (1, -1)]; box(m, 0, -72, 33, 18.4, 22, 25, 'ochre', ''); slab(m, 0, -72, 36, 21, 'limestone', 4); return m
def masada():
    """Masada: the palace of Herod in three steps at the northern point of the rock, storehouses, and the wall round the top. The ramp of the Romans is on the west side."""
    m = Model(); walls(m, [(270, 0), (180, 60), (-60, 105), (-260, 60), (-290, -30), (-120, -100), (120, -80), (270, 0)], 5, 4, 'sandwall'); [box(m, 150+i*9, 20-j*30, 3, 13, D, 4, 'sandwall', '') for i in range(6) for j in range(2)]; box(m, -10, 60, 30, 24, D, 6, 'sandwall', 'tower'); [turned(m, 280+i*22, 0, [(14-i*2, D), (14-i*2, 5-i)], 'sandwall', 12) for i in range(2)]; return m
def catherine():
    """St Catherine under the mountain of Moses: walls of granite from the time of Justinian, a basilica, a white tower, and a mosque inside."""
    m = Model(); court(m, 0, 0, 42, 38, 2.6, 13, 'terracotta', 'conc', .6); hall(m, 4, -6, 20, 9, 11, 5, 'sandwall', 'win', 'zinc'); box(m, 26, -8, 3.2, 3.2, D, 24, 'chalkwall', 'tower'); box(m, -6, 18, 7, 5, D, 9, 'chalkwall', 'win', 'conc'); box(m, -24, 0, 6, 30, D, 16, 'chalkwall', 'balcony', 'conc'); [cypress_(m, 60+i*11, 14-(i % 2)*26) for i in range(6)]; return m
def canalbridge(): m = Model(); [cyl(m, (s*52, 0, D), (s*52, 0, 9), 6, 'limestone', '', 12) for s in (1, -1)]; [m.box((min(s*4, s*160), -4, 7), (max(s*4, s*160), 4, 17), 'steelwork', 'rib') for s in (1, -1)]; [box(m, s*52, 0, 3, 4.4, 17, 27, 'steelwork', 'rib') for s in (1, -1)]; return m
ZERO[14] = (33.153, 30.404, 95220., 110850.)
PLACES[14] = [('giza',31.1342,29.9792,0),('saqqara',31.2164,29.8713,0),('cairotower',31.2243,30.0459,0),('cairocitadel',31.2610,30.0295,60),('oldcairo',31.2565,30.0320,60),('bigstationfr',31.2480,30.0635,90),('mosqueblock',31.2620,30.0460,0),('steelworks',31.3300,29.7700,0),
  ('oldjerusalem',35.2325,31.7770,0),('ministry',35.2050,31.7780,0),('bahai',34.9870,32.8145,90),('refinery',35.0500,32.8000,0),('dockyard',35.0050,32.8230,0),('shalom',34.7688,32.0640,0),('thermal',34.7830,32.1020,0),('dockyard',34.6480,31.8330,0),('refinery',34.5450,31.6400,0),('masada',35.3536,31.3155,90),
  ('umayyad',36.3066,33.5117,90),('ministry',36.2790,33.5190,0),('bigstationfr',36.2930,33.5110,0),('refinery',36.6550,34.7250,0),('crak',36.2947,34.7567,0),('baalbek',36.2040,34.0070,0),('dockyard',35.5200,33.9050,0),('tallbank',35.4960,33.9010,0),('temple',35.4120,33.0000,0),
  ('catherine',33.9761,28.5558,60),('refinery',32.4900,29.9900,0),('dockyard',32.3100,31.2500,90),('lighthouse',32.3030,31.2650,0),('dockyard',29.8800,31.1900,40),('refinery',29.8500,31.1300,0),('canalbridge',32.3340,30.6560,0),('refinery',34.9700,29.5200,0),('ministry',35.9330,31.9560,0),('theatre',35.9390,31.9515,0)]
# ---- the Baltic, 1984
sommarhus, stugan, vithus = (lambda: timberhouse('falured')), (lambda: timberhouse('ochre')), (lambda: timberhouse('chalkwall'))
def thaw(name, *to):
    """A block of the far north without the snow on its roofs."""
    def f(): m = globals()[name](); m.p = [tuple(to[i//4 % len(to)] if isinstance(v, str) and v == 'snowfall' else v for v in q) for i, q in enumerate(m.p)]; return m
    return f
def thawfar(name, *to): return lambda: flatfar([tuple(to[i % len(to)] if v == 'snowfall' else v for v in q) for i, q in enumerate(FAR[name])])
def cathedral(L, W, H, towers, spires, mat='brickred', top='zinc', one=False, flash=0): return minster(L, W, H, 10, towers, spires, 0, flash, 6, 5, mat, top, 1.5, one)
def gamlastan():
    """The old town of Stockholm on its island: the royal palace, the tower of the great church, the iron spire of Riddarholmen and ochre houses to the water."""
    m = Model(); court(m, 90, 130, 58, 60, 15, 27, 'sandwall', 'zinc', 1); hall(m, 20, 90, 30, 12, 17, 6, 'ochre', 'win', 'terracotta'); box(m, 56, 90, 5.4, 5.4, D, 50, 'ochre', 'tower'); turned(m, 56, 90, [(5.6, 50), (4, 56), (2, 60), (.1, 66)], 'zinc', 8)
    hall(m, -250, 60, 28, 9, 16, 7, 'brickred', 'win', 'zinc'); box(m, -216, 60, 5, 5, D, 44, 'brickred', 'tower'); turned(m, -216, 60, [(5, 44), (2.4, 66), (.1, 90)], 'steelwork', 8); box(m, 30, -40, 5, 5, D, 46, 'brickred', 'tower'); turned(m, 30, -40, [(5, 46), (2.6, 70), (.1, 96)], 'jade', 8)
    C = ('ochre', 'terracotta', 'sandwall', 'pinkwall', 'ochre'); [hall(m, x, y, 13, 10+(i*j) % 3, 15+(i+j) % 3*2, 5, C[(i*3+j) % 5], 'win', ('terracotta', 'zinc')[(i+j) % 2]) for i, x in enumerate(range(-90, 130, 32)) for j, y in enumerate(range(-150, 60, 29)) if abs(x-30) > 18 or abs(y+40) > 16]; return m
def stadshuset():
    """The City Hall of Stockholm, red brick by the water, its tower with three crowns at 106 metres."""
    m = Model(); court(m, 0, 10, 38, 56, 13, 22, 'brickred', 'jade', 5); box(m, 32, -50, 8, 8, D, 76, 'brickred', 'tower'); box(m, 32, -50, 7, 7, 76, 80, 'jade', ''); [cyl(m, (32+a*5, -50+b*5, 80), (32+a*5, -50+b*5, 91), .7, 'jade', '', 6) for a, b in square(0, 0, 1)]; turned(m, 32, -50, [(6.6, 91), (4, 95), (1.6, 100), (.3, 103), (1, 104), (.1, 106)], 'goldleaf', 8); return m
def kaknas(): m = Model(); box(m, 0, 0, 8, 8, D, 100, 'conc', 'rib'); box(m, 0, 0, 11, 11, 100, 124, 'conc', 'win'); box(m, 0, 0, 7, 7, 124, 132, 'conc', ''); cyl(m, (0, 0, 132), (0, 0, 155), .7, 'vermilion', '', 6); return m
def visby():
    """The wall of Visby, three and a half kilometres and forty towers old: here the seaward half, the cathedral with its three black hats, and ruins of churches between the houses."""
    m = Model(); W = [(-330, -250), (-160, -380), (60, -390), (250, -300), (350, -110), (360, 110), (290, 300), (120, 400), (-90, 400)]; walls(m, W, 10, 2.6, 'limestone'); [box(m, a+(c-a)*t, b+(d-b)*t, 4.4, 4.4, D, 18, 'limestone', 'tower') for (a, b), (c, d) in zip(W, W[1:]) for t in (0, .33, .67)]
    hall(m, 60, 60, 26, 12, 15, 9, 'chalkwall', 'win', 'terracotta'); [(box(m, x, y, 5, 5, D, h, 'chalkwall', 'tower'), turned(m, x, y, [(5.4, h), (4, h+6), (2.4, h+9), (.2, h+16)], 'slate', 8)) for x, y, h in ((-18, 60, 38), (88, 74, 30), (88, 46, 30))]
    [(box(m, x, y+s*8, 15, 1.4, D, 12, 'limestone', 'tower') , box(m, x+15, y, 1.4, 9, D, 15, 'limestone', 'tower')) for x, y in ((0, -120), (-90, 170), (150, -60)) for s in (1, -1)]; C = ('chalkwall', 'ochre', 'falured', 'sandwall')
    [hall(m, x, y, 9, 6, 6, 4.4, C[(i*3+j) % 4], 'win', 'terracotta') for i, x in enumerate(range(-280, 300, 34)) for j, y in enumerate(range(-300, 350, 33)) if (i*7+j*3) % 5 and math.hypot(x-60, y-60) > 52 and x*x/300**2+y*y/360**2 < .86 and all(math.hypot(x-a, y-b) > 34 for a, b in ((0, -120), (-90, 170), (150, -60)))]; return m
def kalmarslott():
    """Kalmar castle in its moat by the sound: four ranges, round towers with green hats, and ramparts to the water."""
    m = Model(); walls(m, star(96, .72, 4, .78), 8, 8, 'limestone'); court(m, 0, 0, 34, 30, 9, 17, 'sandwall', 'terracotta', 5); [(cyl(m, (x, y, D), (x, y, 26), 7, 'sandwall', 'tower', 12), turned(m, x, y, [(7.6, 26), (6, 31), (3, 34), (2.6, 38), (.1, 46)], 'jade', 12)) for x, y in ((34, 30), (-34, 30), (34, -30))]; box(m, -34, -30, 8, 8, D, 32, 'sandwall', 'tower'); turned(m, -34, -30, [(8, 32), (5, 38), (3, 42), (.1, 54)], 'jade', 8); return m
def kronborg():
    """Kronborg at the narrowest place of the Sound, where ships paid their toll: four wings, copper spires, and the bastions round it."""
    m = Model(); walls(m, star(190, .68, 5, .3), 9, 10, 'limestone'); court(m, 0, 0, 42, 40, 9, 22, 'sandwall', 'jade', 6); box(m, -36, 34, 7, 7, D, 38, 'sandwall', 'tower'); turned(m, -36, 34, [(7, 38), (5, 43), (3, 47), (2.4, 54), (.1, 63)], 'jade', 8); box(m, 34, -40, 8, 8, D, 34, 'sandwall', 'tower', 'conc'); [turned(m, x, y, [(4, 22), (3, 32), (.1, 46)], 'jade', 8) for x, y in ((40, 36), (-40, -38))]; return m
def tallinnold():
    """The upper town of Tallinn on its rock with Tall Hermann, the onion domes of the Russian cathedral, and below them St Olaf's, once the tallest church in the world."""
    m = Model(); prism(m, [(-230, -120), (-60, -150), (-20, 0), (-60, 130), (-230, 110)], [(-215, -108), (-68, -136), (-34, 0), (-68, 118), (-216, 98)], D, 18, 'limestone', 'brick', 'courtyard'); cyl(m, (-210, -90, 18), (-210, -90, 62), 5.4, 'limestone', 'tower', 12); box(m, -170, -84, 30, 14, 18, 33, 'pinkwall', 'win', 'terracotta')
    box(m, -110, -60, 13, 13, 18, 38, 'pinkwall', 'win', 'conc'); [(turned(m, x, y, [(r, 38), (r, 38+r*2)], 'chalkwall', 10), turned(m, x, y, [(r*.95, 38+r*2), (r*1.15, 38+r*2.7), (r*.6, 38+r*3.4), (.1, 38+r*4.4)], 'slate', 10)) for x, y, r in ((-110, -60, 5), (-120, -70, 2.8), (-100, -70, 2.8), (-120, -50, 2.8), (-100, -50, 2.8))]; box(m, -140, 40, 5, 5, 18, 58, 'chalkwall', 'tower'); turned(m, -140, 40, [(5, 58), (3, 64), (2, 70), (.1, 87)], 'slate', 8)
    hall(m, 90, 190, 26, 11, 28, 9, 'limestone', 'win', 'jade'); box(m, 58, 190, 7, 7, D, 60, 'limestone', 'tower'); turned(m, 58, 190, [(7, 60), (3.4, 90), (.1, 124)], 'jade', 8); box(m, 70, -30, 3, 3, D, 40, 'limestone', 'tower'); turned(m, 70, -30, [(3, 40), (1.6, 52), (.1, 64)], 'jade', 8); hall(m, 54, -30, 15, 8, 14, 8, 'limestone', 'win', 'terracotta'); walls(m, [(-20, 150), (40, 270), (160, 280), (240, 170), (250, 0), (190, -140)], 11, 2.4, 'limestone')
    [turned(m, x, y, [(5, D), (5, 18), (5.6, 18), (.1, 29)], 'terracotta', 10) for x, y in ((40, 270), (100, 275), (160, 280), (200, 225), (240, 170), (246, 85), (250, 0))]; C = ('chalkwall', 'ochre', 'pinkwall', 'sandwall'); [hall(m, x, y, 9, 8, 11+(i+j) % 3, 7, C[(i+j*3) % 4], 'win', 'terracotta') for i, x in enumerate(range(10, 230, 31)) for j, y in enumerate(range(-120, 250, 28)) if math.hypot(x-90, y-190) > 48 and math.hypot(x-60, y+30) > 30 and y < 260-abs(x-110)*.9]; return m
def rigaold():
    """The three towers of Riga over the Daugava: St Peter's of steel and copper, the cathedral, St James's."""
    m = Model(); hall(m, 0, 0, 34, 14, 28, 9, 'brickred', 'win', 'terracotta'); box(m, 40, 0, 7, 7, D, 62, 'brickred', 'tower'); turned(m, 40, 0, [(7, 62), (6, 72), (3.6, 76), (4.4, 84), (2.6, 90), (3, 97), (1.2, 102), (.1, 123)], 'jade', 8); hall(m, -130, 130, 40, 17, 24, 10, 'brickred', 'win', 'slate'); box(m, -84, 130, 8, 8, D, 52, 'brickred', 'tower'); turned(m, -84, 130, [(8, 52), (8.4, 60), (4, 68), (4, 76), (.1, 90)], 'jade', 8); hall(m, -60, 300, 24, 9, 17, 8, 'brickred', 'win', 'terracotta'); box(m, -32, 300, 5, 5, D, 44, 'brickred', 'tower'); turned(m, -32, 300, [(5, 44), (2.4, 60), (.1, 80)], 'jade', 8)
    C = ('ochre', 'greywall', 'pinkwall', 'sandwall', 'chalkwall'); [hall(m, x, y, 13, 11, 17+(i*j) % 4, 6, C[(i*2+j) % 5], 'win', ('terracotta', 'zinc')[(i+j) % 3 == 0]) for i, x in enumerate(range(-200, 130, 34)) for j, y in enumerate(range(-90, 350, 32)) if all(abs(x-a) > d or abs(y-b) > 30 for a, b, d in ((8, 0, 56), (-120, 130, 66), (-52, 300, 46)))]; return m
def helsinkidom():
    """The white cathedral above the Senate Square, green domes with stars, seen from the sea before anything else."""
    m = Model(); [box(m, -i*2, 0, 44-i*3, 40-i*2, D if i == 0 else i*2, i*2+2, 'limestone', '') for i in range(4)]; [box(m, -8, 0, a, b, 8, 27, 'chalkwall', 'win', 'jade') for a, b in ((24, 9), (9, 24))]; turned(m, -8, 0, [(9.4, 27), (9.4, 42)], 'chalkwall', 12); dome(m, -8, 0, 42, 9.6, 12, 'jade', 14); [(box(m, -8+a*19, b*19, 4, 4, 8, 32, 'chalkwall', 'tower'), dome(m, -8+a*19, b*19, 32, 4, 5, 'jade', 10)) for a, b in square(0, 0, 1)]; [box(m, 80, s*62, 40, 11, D, 17, 'ochre', 'win', 'zinc') for s in (1, -1)]; return m
def kobenhavn():
    """The towers of Copenhagen: Christiansborg with its crown, the twisted spire of the Exchange, Our Saviour's with the stair outside, and the Town Hall."""
    m = Model(); court(m, 0, 0, 50, 58, 14, 25, 'limestone', 'jade', 4); box(m, 44, 0, 9, 9, D, 60, 'limestone', 'tower'); turned(m, 44, 0, [(9, 60), (6, 72), (4, 78), (4.4, 84), (.1, 106)], 'jade', 8); hall(m, 60, 120, 62, 10, 12, 8, 'brickred', 'win', 'jade'); turned(m, 60, 120, [(4, 18), (3, 30), (2, 40), (.1, 56)], 'jade', 6)
    hall(m, 560, 180, 24, 24, 20, 9, 'brickred', 'win', 'slate'); box(m, 590, 180, 7, 7, D, 48, 'brickred', 'tower'); turned(m, 590, 180, [(7, 48), (6.4, 58), (5, 66), (3.4, 74), (1.8, 82), (.1, 90)], 'goldleaf', 10); court(m, -560, -60, 34, 48, 11, 22, 'brickred', 'slate', 5); box(m, -530, -10, 6, 6, D, 82, 'brickred', 'tower'); turned(m, -530, -10, [(6, 82), (3, 92), (.1, 106)], 'jade', 8); return m
def malbork():
    """Malbork, the castle of the Teutonic Knights, the largest in the world and all of brick."""
    m = Model(); court(m, 0, 0, 28, 28, 9, 24, 'brickred', 'terracotta', 8); box(m, 22, 26, 5, 5, D, 58, 'brickred', 'tower', 'terracotta'); hall(m, -26, 60, 16, 24, 26, 12, 'brickred', 'win', 'terracotta'); court(m, 0, 100, 46, 40, 10, 17, 'brickred', 'terracotta', 8); walls(m, [(-70, -60), (70, -60), (80, 60), (80, 250), (-70, 250), (-70, -60)], 10, 3, 'brickred'); [box(m, x, y, 5, 5, D, 22, 'brickred', 'tower', 'terracotta') for x, y in ((70, -60), (80, 60), (80, 150), (80, 250), (-70, 250), (-70, -60))]; return m
def oldgdansk():
    """St Mary's in Gdansk, the largest church ever built of brick, the needle of the Main Town Hall and the merchants' gables, every one put up again after 1945."""
    m = minster(104, 41, 29, 9, 72, 0, 0, 0, 9, 5, 'brickred', 'terracotta', 1.6, True); box(m, 60, -120, 5, 5, D, 48, 'brickred', 'tower'); turned(m, 60, -120, [(5, 48), (4, 56), (2.6, 64), (1.4, 72), (.1, 82)], 'jade', 8); C = ('ochre', 'terracotta', 'chalkwall', 'pinkwall', 'sandwall'); [hall(m, x, y, 5, 13, 15+(i*3) % 4, 8, C[(i+j) % 5], 'win', 'terracotta') for i, x in enumerate(range(-130, 140, 11)) for j, y in enumerate((-160, -90)) if abs(x-60) > 9 or y != -90]; return m
def barseback(): m = Model(); [(box(m, x, 0, 24, 21, D, 56, 'greywall', 'rib', 'conc'), box(m, x+4, -40, 40, 18, D, 28, 'greywall', 'rib', 'conc'), cyl(m, (x-20, 26, D), (x-20, 26, 112), 2.4, 'greywall', '', 10)) for x in (-60, 60)]; return m
def olandsbron(): m = Model(); m.box((-125, -6.5, 7), (125, 6.5, 9), 'conc', ''); [box(m, x, 0, 1.6, 5, -9, 7, 'conc', '') for x in (-105, -70, -35, 0, 35, 70, 105)]; return m
def olandshog(): m = Model(); m.box((-125, -6.5, 36), (125, 6.5, 39), 'conc', ''); [box(m, x, 0, 2, 5, -9, 36, 'conc', '') for x in (-65, 65)]; return m
MODELS |= dict(sommarhus=thaw('sommarhus', 'terracotta'), stugan=thaw('stugan', 'terracotta'), vithus=thaw('vithus', 'slate'))
SVE = dict(svhus=thaw('nordhus', 'terracotta'), svkontor=thaw('nordkontor', 'zinc'), svkirke=thaw('nordkirke', 'slate'), balkhrush=thaw('khrush', 'conc'), balstalin=thaw('stalinka', 'zinc'), balkombinat=thaw('kombinat', 'conc')); TOWN |= SVE
MODELS |= SVE | {b+'_far': thawfar(a, *t) for a, b, t in (('nordhus', 'svhus', ('terracotta',)), ('nordkontor', 'svkontor', ('zinc',)), ('nordkirke', 'svkirke', ('slate',)), ('khrush', 'balkhrush', ('conc',)), ('stalinka', 'balstalin', ('zinc',)), ('kombinat', 'balkombinat', ('conc',)))}
MODELS |= {k: globals()[k] for k in 'giza saqqara cairotower cairocitadel oldcairo oldjerusalem bahai shalom umayyad crak baalbek masada catherine canalbridge gamlastan stadshuset kaknas visby kalmarslott kronborg tallinnold rigaold helsinkidom kobenhavn malbork oldgdansk barseback olandsbron olandshog'.split()} | dict(uppsala=lambda: cathedral(118, 45, 27, 58, 118), linkoping=lambda: cathedral(110, 32, 24, 60, 105, 'limestone', 'jade', True), turku=lambda: cathedral(88, 38, 24, 74, 101, 'brickred', 'jade', True))
ZERO[15] = (19.560, 57.679, 59900., 111350.)
PLACES[15] = [('gamlastan',18.0700,59.3245,0),('stadshuset',18.0545,59.3275,-90),('kaknas',18.1267,59.3350,0),('bigstationfr',18.0580,59.3310,0),('visby',18.2700,57.6410,0),('kalmarslott',16.3555,56.6580,0),('kronborg',12.6210,56.0390,0),('uppsala',17.6330,59.8581,180),('linkoping',15.6170,58.4110,180),('barseback',12.9200,55.7450,0),
  ('dockyard',11.9400,57.6930,0),('dockyard',12.9750,55.6150,60),('dockyard',15.5850,56.1580,0),('dockyard',17.0830,58.7368,0),('kobenhavn',12.5800,55.6761,0),('helsinkidom',24.9520,60.1705,-90),('turku',22.2780,60.4525,180),('tallinnold',24.7400,59.4370,0),('rigaold',24.1090,56.9475,0),('bigstationfr',24.1200,56.9465,0),
  ('dockyard',21.0000,56.5300,90),('dockyard',19.9000,54.6480,0),('refinery',21.6000,57.3950,0),('dockyard',21.1300,55.6900,90),('thermal',24.7900,59.4500,0),('malbork',19.0280,54.0397,0),('oldgdansk',18.6530,54.3498,180),('dockyard',18.6500,54.3700,30),('dockyard',18.5400,54.5300,0),('dockyard',14.5800,53.4500,60),('lighthouse',19.1960,57.9590,0),('lighthouse',16.4000,56.1970,0)]
OLAND = (16.3950, 56.6810), (16.4700, 56.6640)
# ---- landmarks: the Bering Strait
def whitealice():
    """A White Alice station: four steel billboards twenty metres high that threw telephone calls over the horizon, back to back in pairs, with their feed horns and the hall between them."""
    m = Model(); slab(m, 0, 0, 62, 46, 'snowfall', .5); hall(m, 0, 0, 14, 10, 6, 1, 'greywall', 'win', 'snowfall')
    for y in (-26, 26):
        for s in (1, -1):
            q = [(s*(14+(b/9)**2*1.6), y+b) for b in range(-9, 10, 3)]
            for (x0, y0), (x1, y1) in zip(q, q[1:]): m.poly([(x0, y0, 2), (x1, y1, 2), (x1+s*.8, y1, 14), (x0+s*.8, y0, 14)], 'zinc', 'rib'); m.poly([(x0+s*.8, y0, 14), (x1+s*.8, y1, 14), (x1+s*4.6, y1, 21), (x0+s*4.6, y0, 21)], 'zinc', 'rib')
            [cyl(m, (s*4, y+b, D), (s*14.6, y+b, 15), .3, 'steelwork', '', 4) for b in (-7, 0, 7)]; [cyl(m, (s*14, y+b, D), (s*14.6, y+b, 15), .35, 'steelwork', '', 4) for b in (-8, 8)]; cyl(m, (s*33, y, D), (s*33, y, 8), .4, 'steelwork', '', 4); box(m, s*32, y, 1, 1, 8, 10, 'vermilion', '')
    return m
def tincity():
    """The radar of an Air Force station on its hilltop: a white dome on a steel tower, the red and white mast, long huts joined by covered walks against the wind."""
    m = Model(); slab(m, 0, 0, 58, 34, 'snowfall', .5); box(m, 20, 0, 9, 9, D, 11, 'greywall', 'win', 'conc'); dome(m, 20, 0, 11, 9.5, 14, 'chalkwall', 16); [hall(m, -24, y, 22, 6, 5, 1.6, 'ochre', 'win', 'snowfall') for y in (-20, 0, 20)]; box(m, -24, 0, 1.6, 22, D, 3.4, 'greywall', ''); box(m, 0, 0, 14, 1.6, D, 3.4, 'greywall', '')
    [cyl(m, (44, -20, 6*i), (44, -20, 6*i+6), .5, 'vermilion' if i % 2 == 0 else 'white', '', 4) for i in range(6)]; [cyl(m, (46+9*(i % 2), 18+9*(i//2), D), (46+9*(i % 2), 18+9*(i//2), 7), 3.6, 'white', '', 12) for i in range(4)]; return m
def golddredge():
    """A gold dredge left where the money ran out: a tin house on a barge in its own pond, the bucket ladder in front, the stacker behind."""
    m = Model(); slab(m, 0, 0, 44, 26, 'glass', .3); box(m, 0, 0, 20, 8, -.4, 2.4, 'ironbrown', 'rib'); hall(m, -2, 0, 14, 6.6, 11, 3, 'zinc', 'rib', 'ironbrown'); box(m, 4, 0, 5, 4, 11, 17, 'zinc', 'win', 'ironbrown'); [cyl(m, (16, s*5, 2), (22, s*1, 19), .5, 'jungleplank', '', 4) for s in (1, -1)]; cyl(m, (12, 0, 9), (36, 0, .6), 1.3, 'ironbrown', 'rib', 6); [cyl(m, (22, 0, 19), (x, 0, z), .12, 'cowlblack', '', 3) for x, z in ((34, 2), (-16, 14))]; cyl(m, (-16, 0, 8), (-40, 0, 13), 1.1, 'ironbrown', 'rib', 6); return m
def nomechurch():
    """St Joseph's at Nome, 1901: white boards and a steeple that brought dog teams in from the storm by its light."""
    m = Model(); slab(m, 0, 0, 24, 14, 'snowfall', .5); hall(m, -3, 0, 14, 6, 7, 5, 'chalkwall', 'win', 'snowfall'); box(m, 12, 0, 3, 3, D, 14, 'chalkwall', 'win'); spike(m, 12, 0, 3.3, 14, 27, 'slate'); return m
def whalebones():
    """The Whale Bone Alley on Yttygran, six hundred years old: jawbones of bowheads set upright along the beach, skulls in groups before them."""
    m = Model(); [cyl(m, (x, y, D), (x+1.4, y*1.02, 5.4), .32, 'chalkwall', '', 5) for x in range(-75, 80, 15) for y in (-9, 9)]; [turned(m, x+a, 20+b, [(1.3, D), (1.1, 1.1), (.4, 1.7)], 'chalkwall', 8) for x in range(-66, 70, 22) for a, b in ((0, 0), (3, 1), (1, 3))]; return m
def dezhnev():
    """The lighthouse on the last cape of Asia, a square tower with the bust of the Cossack who first sailed round it, and a wooden cross."""
    m = Model(); slab(m, 0, 0, 16, 16, 'greywall', .8); prism(m, square(0, 0, 4.4)[:2]+square(0, 0, 4.4)[:1:-1], square(0, 0, 3)[:2]+square(0, 0, 3)[:1:-1], D, 15, 'chalkwall', 'conc'); box(m, 0, 0, 3.6, 3.6, 15, 16, 'greywall', ''); cyl(m, (0, 0, 16), (0, 0, 19.4), 1.6, 'glass', 'panes', 8); spike(m, 0, 0, 2, 19.4, 22, 'soot'); cyl(m, (18, 8, D), (18, 8, 9), .3, 'bark', '', 4); m.box((17.8, 6, 6.6), (18.2, 10, 7.1), 'bark', ''); return m
def anadyrsobor():
    """The Trinity cathedral of Anadyr, 2004: the largest church of logs on frozen ground, under dark cupolas."""
    m = Model(); slab(m, 0, 0, 30, 20, 'snowfall', .8); hall(m, 0, 0, 17, 9, 12, 7, 'jungleplank', 'board', 'zinc'); hall(m, -15, 0, 6, 6, 9, 4, 'jungleplank', 'board', 'zinc'); box(m, 15, 0, 4, 4, D, 18, 'jungleplank', 'board'); spike(m, 15, 0, 4.4, 18, 25, 'zinc')
    for x, y, z, r in ((0, 0, 19, 2.6), (-7, -5, 15, 1.6), (-7, 5, 15, 1.6), (7, -5, 15, 1.6), (7, 5, 15, 1.6), (15, 0, 25, 1.4)): cyl(m, (x, y, z-4), (x, y, z), r*.7, 'jungleplank', 'board', 8); turned(m, x, y, [(r*.7, z), (r, z+r*.9), (r*.7, z+r*1.8), (.1, z+r*3)], 'jade', 10); cyl(m, (x, y, z+r*3), (x, y, z+r*4), .12, 'gilt', '', 4)
    return m
def turbine():
    """Three of the wind turbines that spared Kotzebue and Nome a tanker of diesel a year."""
    m = Model()
    for x in (-60, 0, 60): cyl(m, (x, 0, D), (x, 0, 48), 1.2, 'white', '', 8); box(m, x+1, 0, 2.6, 1.2, 47.4, 49.8, 'white', ''); [cyl(m, (x+4, 0, 48.6), (x+4, 24*math.sin(t+x), 48.6+24*math.cos(t+x)), .5, 'white', '', 4) for t in (0, 2.094, 4.189)]
    return m
MODELS |= {k: globals()[k] for k in 'whitealice tincity golddredge nomechurch whalebones dezhnev anadyrsobor turbine'.split()}
ZERO[16] = (-169.200, 63.700, 49300., 111480.)
PLACES[16] = [('tincity',-167.9500,65.5700,0),('whitealice',-167.9000,65.5850,0),('whitealice',-168.8800,63.3000,0),('tincity',-168.9000,63.2850,0),('whitealice',-165.3700,64.5750,40),('nomechurch',-165.4060,64.4990,0),('golddredge',-165.3400,64.5300,20),('golddredge',-165.2300,64.5350,70),('golddredge',-163.7000,64.8400,0),('golddredge',-166.2200,65.1000,30),('tincity',-162.6300,66.8500,0),('whitealice',-162.5600,66.8450,90),('tincity',-166.0500,61.7900,0),('whitealice',-156.8500,64.7750,0),('whitealice',-161.9000,60.7300,0),('whitealice',-160.8000,63.8950,60),
  ('whalebones',-172.6300,64.6200,30),('dezhnev',-169.7655,66.0850,0),('lighthouse',-172.4103,64.4264,0),('lighthouse',-180.8983,62.3297,0),('morvokzal',-173.2250,64.4230,90),('morvokzal',-179.1180,66.3180,0),('morvokzal',-182.5000,64.7290,0),('thermal',-182.4700,64.7450,0),('refinery',-182.5700,64.7150,0),('smelter',-178.7500,67.8700,0),('thermal',-179.1500,66.3300,0),('anadyrsobor',-182.5130,64.7330,0,2030),('turbine',-162.5600,66.8650,0,2030),('turbine',-165.4200,64.5600,0,2030),('nordkirke',-162.5950,66.8980,0),('nordkirke',-171.7200,63.7760,0)]
def table():
    out = []; put = lambda k, n, x, y, a, year=0: out.append(dict(map=k, name=n, at=[round(x, 1), round(y, 1)], turn=round(math.radians(a), 3), long=1., year=year))
    at = lambda k, lon, lat: ((lon-ZERO[k][0])*ZERO[k][2], (lat-ZERO[k][1])*ZERO[k][3])
    for k, list_ in PLACES.items(): [put(k, n, *at(k, lon, lat), a, *when) for n, lon, lat, a, *when in list_]
    for k, lon, lat, r, a in FORTS:
        x, y = at(k, lon, lat); c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); n = round(2*r/250); world = lambda u, v: (x+u*c-v*s, y+u*s+v*c)
        for i in range(n): u = -r+(i+.5)*2*r/n; put(k, 'rampart', *world(u, -r), a); put(k, 'rampart', *world(u, r), a+180); put(k, 'rampart', *world(r, u), a+90); put(k, 'rampart', *world(-r, u), a-90)
        for u in ([-1, 0, 1] if n < 6 else [-1, -.5, 0, .5, 1]): put(k, 'walltower', *world(u*r, -r), a); put(k, 'walltower', *world(u*r, r), a); abs(u) < 1 and (put(k, 'walltower', *world(r, u*r), a+90), put(k, 'walltower', *world(-r, u*r), a+90))
    def wall(line):
        q = [at(6, *p) for p in line]
        for a, b in zip(q, q[1:]):
            d = math.dist(a, b); n = max(1, round(d/250)); t = math.degrees(math.atan2(b[1]-a[1], b[0]-a[0])); [put(6, 'mauer', a[0]+(b[0]-a[0])*(i+.5)/n, a[1]+(b[1]-a[1])*(i+.5)/n, t, 1985) for i in range(n)]
    (ax, ay), (bx, by) = (at(15, *p) for p in OLAND); n = round(math.dist((ax, ay), (bx, by))/250); t = math.degrees(math.atan2(by-ay, bx-ax)); [put(15, 'olandshog' if 3 <= i < 6 else 'olandsbron', ax+(bx-ax)*(i+.5)/n, ay+(by-ay)*(i+.5)/n, t) for i in range(n)]      # the bridge to Oland, six kilometres of it
    wall(WALL); return out

"""Who else flies in the wars of today: the Growler and its Chinese cousin, submarine hunters, radar aircraft, tankers and the heavy bombers. The computer flies them all. Metres, along +x, +y is right."""
import math
from render import Model
from f18 import oval, loft, Surf
from support import big, engine, disc, ilyushin
from ground import cyl
from polar import star5
from watchers import plain, badge, soviet, row, props, jets
import modern
def under(m, xs, y, z, l, r, mat): [cyl(m, (x, s*y, z), (x-l, s*y, z), r, mat, n=8) for x in xs for s in (1, -1)]
def jammer(m, x, y, z):
    """A jamming pod with its little propeller, under one wing and the other."""
    for s in (1, -1): loft(m, [oval(a, s*y, z, w, w*1.1, w*1.1, 10, 3) for a, w in ((x+2.3, .05), (x+1.7, .24), (x-1.7, .26), (x-2.3, .08))], 'gull'); m.box((x+2.2, s*y-.3, z-.03), (x+2.25, s*y+.3, z+.03), 'store'); m.box((x-.8, s*y-.05, z+.2), (x+.8, s*y+.05, z+.6), 'gull')
def tips(m, x, y, z, mat): [loft(m, [oval(a, s*y, z, w, w, w, 8, 2.6) for a, w in ((x+1.9, .05), (x+1.4, .2), (x-1.4, .2), (x-1.9, .06))], mat) for s in (1, -1)]
def growler():
    """The EA-18G: a two-seat Super Hornet that carries jammers instead of a gun."""
    m = modern.MODELS['f18f'](); jammer(m, -.6, 3.4, -1.15); jammer(m, -.2, 0, -1.55); tips(m, -1.6, 6.9, .1, 'gull'); return m
def j16d():
    m = modern.MODELS['j16'](); jammer(m, -.8, 4.6, -1.0); tips(m, -3.2, 7.5, .1, 'dragon'); return m
def liner(l, r, top, low, span, eng, fin=8.2, n=(5.4, 3.2, -1.5), mark='b', sweep=6.6):
    """An airliner with two jets under the wings."""
    h = l/2; m = big([(h-.5, -.35, .75, .8, .9), (h-2.6, 0, r*.82, r*.9, r*.9), (h-5.4, .1, r, r, r), (-h*.45, .1, r, r, r), (-h*.8, .7, r*.6, r*.62, r*.6), (-h, 1.2, .3, .3, .3)], top, low, [((5.4, r*.7, -r*.5), (-3.0, r*.7, -r*.5), (5.4-sweep*1.25, span/2, .9), (3.4-sweep*1.25, span/2, .9), (.85, .2))], [((-h*.83, .5, .9), (-h*1.0, .5, .9), (-h*1.0, 6.6*r/1.9, 1.4), (-h*1.08, 6.6*r/1.9, 1.4), (.3, .12))], [((-h*.68, 0, r*.8), (-h*.97, 0, r*.7), (-h*.98, 0, fin), (-h*1.1, 0, fin), (.45, .16))], (h-1.6, h-3.0), (mark, (-h*.35, .4, .8)))
    y, x, z = n
    for s in (1, -1): engine(m, x+1.6, s*y, z, 4.6*eng, .95*eng, low); m.poly([(x+.4, s*y, z+.8), (x-3, s*y, z+.8), (x-4.4, s*y, z+1.5), (x-1.6, s*y, z+1.5)], low)
    return m
def p8():
    """The Poseidon: an airliner that hunts submarines, grey all over."""
    m = liner(38, 1.9, 'amcgrey', 'amcgrey', 37.6, 1.05); loft(m, [oval(x, 0, -1.8, w, w*.6, w*.6, 10, 2.2) for x, w in ((11.6, .1), (10.6, .7), (3.4, .7), (2.0, .1))], 'gull'); row(m, (9, 2), 1.9, .5, .22); return m
def e737():
    """Korea's radar aircraft: a fixed fin of a radar on an airliner's back."""
    m = liner(33.6, 1.9, 'airlift', 'amcgrey', 35.8, 1.05); m.box((-9.6, -.22, 1.9), (-1.2, .22, 3.5), 'amcgrey'); m.box((-9.9, -.9, 3.5), (-.9, .9, 3.8), 'airlift'); return m
def kc330(): return liner(58, 2.8, 'amcgrey', 'amcgrey', 60, 1.55, 11.6, (9.4, 4.0, -2.4), sweep=10.4)
def swing(l, r, top, low, wing, tail, fin, cabin, mark, x0, chin=.0):
    h = l/2; return big([(h, -.35, .06, .06, .06), (h-2, -.2, r*.5, r*.5, r*.5), (h-6, .05, r, r*1.05, r), (h*.25, .1, r*1.05, r, r), (-h*.35, .1, r*1.0, r*.8, r*.8), (-h*.8, .25, r*.55, r*.55, r*.5), (-h, .4, .2, .2, .2)], top, low, wing, tail, fin, cabin, mark)
def bone():
    """The B-1B: a long smooth body that grows into its wings, engines in pairs beneath."""
    U, D = 'gulldk', 'gulldk'; m = swing(44, 1.35, U, D, [((9.0, 1.0, .1), (-7.4, 1.0, .1), (1.2, 5.2, .1), (-7.4, 5.2, .1), (.8, .6)), ((1.2, 5.2, .1), (-3.6, 5.2, .1), (-5.0, 18.2, .1), (-7.4, 18.2, .1), (.55, .12))], [((-14.2, .3, 2.9), (-18.6, .3, 2.9), (-19.6, 6.8, 2.9), (-21.8, 6.8, 2.9), (.36, .12))], [((-11.4, 0, .9), (-19.2, 0, .8), (-18.6, 0, 7.6), (-22, 0, 7.6), (.45, .16))], (17.9, 15.6), ('b', (8.5, .2, .55)), 0)
    for y in (2.3, 3.9):
        for s in (1, -1): engine(m, -2.4, s*y, -1.0, 7.4, .82, D)
    [m.poly([(18.6, s*.7, -.6), (17.6, s*.7, -.6), (17.2, s*1.9, -1.1), (17.8, s*1.9, -1.1)], D) for s in (1, -1)]; plain(m); return m
def backfire():
    """The Tu-22M3: great square intakes on its sides and wings that swing."""
    U, D = 'gull', 'belly'; m = swing(41, 1.25, U, D, [((3.4, 1.0, -.2), (-9.4, 1.0, -.2), (-3.4, 5.4, -.2), (-9.6, 5.4, -.2), (.6, .4)), ((-3.4, 5.4, -.2), (-8.0, 5.4, -.2), (-7.6, 16.8, -.2), (-10, 16.8, -.2), (.4, .12))], [((-14.4, 1.0, .0), (-19.4, 1.0, .0), (-20, 5.6, .0), (-22, 5.6, .0), (.3, .12))], [((-6.4, 0, 1.0), (-18.8, 0, .9), (-18.2, 0, 8.0), (-22, 0, 8.0), (.45, .16))], (15.6, 13.0), ('r', (-13, .3, .7)), 0)
    for s in (1, -1): loft(m, [oval(x, s*1.75, .1, .7, 1.05, 1.05, 14, 4) for x in (9.2, 4, -4, -12)], U); m.poly([(9.22, s*1.75-.55, -.85), (9.22, s*1.75+.55, -.85), (9.22, s*1.75+.55, 1.0), (9.22, s*1.75-.55, 1.0)], 'hole'); engine(m, -12, s*1.2, .2, 9, .95, U)
    soviet(m, -12, 1.95, .2, .7); return m
def blackjack():
    """The Tu-160: white, larger than any other bomber there has been."""
    U = 'airlift'; m = swing(54, 1.6, U, U, [((13, 1.2, .0), (-9.6, 1.2, .0), (.6, 7.0, .0), (-9.6, 7.0, .0), (.9, .6)), ((.6, 7.0, .0), (-4.6, 7.0, .0), (-9.0, 24.4, .0), (-12, 24.4, .0), (.6, .14))], [((-16.4, .3, 4.2), (-21.6, .3, 4.2), (-22.2, 6.8, 4.2), (-24.6, 6.8, 4.2), (.4, .14))], [((-11, 0, 1.1), (-22, 0, 1.0), (-22, 0, 10.6), (-26, 0, 10.6), (.55, .18))], (22.4, 19.6), ('r', (-11.6, .3, .8)), 0)
    for y in (3.0, 4.9):
        for s in (1, -1): engine(m, -2.0, s*y, -1.1, 10.4, .98, U)
    soviet(m, -11.6, 1.5, .3, .8); return m
def spirit():
    """The B-2: only a wing, with a hump for two people and a saw's edge behind."""
    U = 'strikegrey'; m = Model(); P = [(10.4, 0), (-6.2, 26.2), (-9.4, 23.8), (-2.2, 12.9), (-6.6, 7.0), (-2.6, 0)]
    for s in (1, -1):
        hi = lambda x, y: max(.12, 1.25*(1-y/24)*(1-abs(x-1.5)/13)); Q = [(x, s*y) for x, y in P]; tops = [(x, y, .0) for x, y in Q]; rib = [(3.6, 0, 1.5), (1.4, s*7.0, .95), (-2.6, s*13.6, .5)]
        q = lambda i: tops[i]
        for f in ((q(0), (6.4, s*6.3, .0), rib[1], rib[0]), ((6.4, s*6.3, .0), (0, s*16.4, .0), rib[2], rib[1]), ((0, s*16.4, .0), q(1), q(2), rib[2]), (rib[2], q(2), q(3)), (rib[1], rib[2], q(3), q(4)), (rib[0], rib[1], q(4), q(5))): m.poly(f, U)
        m.poly([(x, y, -.75 if abs(y) < 8 and -5 < x < 8 else -.02) for x, y in (Q[0], (6.4, s*6.3), Q[4], Q[5])], U); m.poly([(6.4, s*6.3, -.02), (Q[1][0], Q[1][1], -.02), (Q[2][0], Q[2][1], -.02), (Q[3][0], Q[3][1], -.02), (Q[4][0], Q[4][1], -.02)], U)
        loft(m, [oval(x, s*4.4, .9, w, .62, .3, 10, 3) for x, w in ((4.6, 1.0), (1.4, 1.2), (-2.4, .8))], U); m.poly([(4.62, s*4.4-.8, .75), (4.62, s*4.4+.8, .75), (4.5, s*4.4+.7, 1.35), (4.5, s*4.4-.7, 1.35)], 'hole')
    loft(m, [oval(x, 0, .3, w, h, .5, 16, 2.2) for x, w, h in ((9.6, .3, .2), (7.4, 1.4, 1.2), (4, 1.9, 1.75), (0, 1.7, 1.3), (-2.6, .6, .3))], U); [m.poly([(7.7, s*.05, 1.36), (7.5, s*1.0, 1.1), (6.3, s*1.4, 1.42), (6.4, s*.05, 1.78)], 'canopy') for s in (1, -1)]; return m
def h6k():
    """The H-6K: the old Badger with new engines, a radar nose and six long missiles."""
    U, D = 'gull', 'belly'; m = big([(17.6, -.2, .15, .15, .15), (15.6, -.1, .85, .8, .85), (12.6, 0, 1.2, 1.25, 1.2), (-6, .1, 1.3, 1.3, 1.3), (-13, .5, .8, .8, .8), (-17.4, .8, .4, .4, .4)], U, D, [((5.2, .9, -.2), (-2.4, .9, -.2), (-7.4, 16.6, -.5), (-10.4, 16.6, -.5), (.75, .18))], [((-13, .5, .9), (-16.4, .5, .9), (-16.6, 5.9, .9), (-18.6, 5.9, .9), (.3, .12))], [((-9.8, 0, 1.2), (-16, 0, 1.1), (-15.6, 0, 6.9), (-18.4, 0, 6.9), (.42, .16))], (15.4, 13.2), ('r', (-8, .3, .7)))
    jets(m, ((4.4, 1.9, .1),), 9.6, 1.0, U); [under(m, (3.2-y*.62,), y, -1.15, 6.6, .3, 'store') for y in (4.6, 7.2, 9.8)]; return m
def kj500():
    """The KJ-500: four propellers and a radar disc that stands still."""
    m = big([(16.6, -.4, .9, .95, 1.0), (14.6, 0, 1.7, 1.85, 1.8), (12, .1, 2.05, 2.1, 2.05), (-5, .1, 2.05, 2.1, 2.05), (-12, 1.0, 1.2, 1.1, 1.1), (-17, 1.7, .4, .4, .4)], 'airlift', 'amcgrey', [((4.4, .9, 1.9), (-1.0, .9, 1.9), (2.4, 19, 1.5), (.2, 19, 1.5), (.7, .2))], [((-13, .4, 1.7), (-16.6, .4, 1.7), (-14.6, 6.8, 1.9), (-16.6, 6.8, 1.9), (.35, .14))], [((-10, 0, 1.9), (-16.6, 0, 1.8), (-15.2, 0, 8.6), (-17.6, 0, 8.6), (.5, .18))], (16.1, 14.4), ('r', (-7, .4, .8)))
    props(m, ((7.2, 4.8, 1.4), (6.4, 9.8, 1.4)), 6.4, .75, 'airlift'); [Surf((-2.6, s*.9, 2.0), (-5.6, s*.9, 2.0), (-3.2, s*.6, 4.6), (-5.2, s*.6, 4.6), (0, 1, 0), (.3, .2)).skin(m, 'airlift', 'airlift') for s in (1, -1)]; disc(m, -4.2, 5.3, 3.9, 1.6, 'palegrey'); return m
def y20():
    """The Y-20: high wings, four fat engines, a T tail."""
    m = big([(22.4, -.5, 1.3, 1.4, 1.5), (20, .05, 2.4, 2.5, 2.4), (16, .1, 2.9, 2.9, 2.8), (-6, .1, 2.9, 2.9, 2.8), (-15, 1.4, 1.9, 1.8, 1.8), (-23, 2.8, .6, .6, .6)], 'amcgrey', 'amcgrey', [((7.6, 1.4, 2.9), (-3.4, 1.4, 2.9), (-4.4, 24.8, 1.4), (-7.4, 24.8, 1.4), (1.1, .28))], [((-21, .4, 11.2), (-25.2, .4, 11.2), (-24.8, 9, 10.7), (-27, 9, 10.7), (.45, .18))], [((-14, 0, 2.7), (-22, 0, 2.7), (-20.8, 0, 11.3), (-25.4, 0, 11.3), (.7, .35))], (21.8, 19.8), ('r', (8, .5, 1.1)))
    for y, x in ((7.0, 8.4), (12.6, 6.0)):
        for s in (1, -1): engine(m, x, s*y, .5, 5.6, 1.2, 'airlift'); m.poly([(x-1, s*y, 1.6), (x-4.2, s*y, 1.6), (x-6, s*y, 2.8), (x-3.2, s*y, 2.8)], 'amcgrey')
    for s in (1, -1): loft(m, [oval(x, s*2.6, -1.8, w, .95, .95, 10, 2.4) for x, w in ((5.6, .2), (3.6, .9), (-5, .9), (-7.4, .2))], 'amcgrey')
    return m
def a50(): m = ilyushin('airlift', 'amcgrey', True); soviet(m, 9, 2.42, .4, .9); return m
def an2():
    """The An-2: a biplane of cloth and tin that flies slower than a radar bothers to look for."""
    m = big([(5.0, 0, .75, .8, .8), (4.2, 0, .85, .9, .9), (1.8, .1, .95, 1.15, 1.0), (-1.2, .1, .9, 1.0, .9), (-5.4, .3, .4, .4, .4), (-7.0, .4, .12, .15, .15)], 'nvgreen', 'gull', [((2.3, .2, 1.55), (-.1, .2, 1.55), (2.3, 9.1, 1.85), (-.1, 9.1, 1.85), (.3, .16)), ((1.7, .8, -.75), (-.3, .8, -.75), (1.7, 7.1, -.5), (-.3, 7.1, -.5), (.26, .14))], [((-5.4, .1, .6), (-7.2, .1, .6), (-5.6, 3.6, .7), (-7.0, 3.6, .7), (.18, .1))], [((-4.8, 0, .5), (-7.2, 0, .4), (-6.4, 0, 2.9), (-7.6, 0, 2.9), (.24, .1))], (3.4, 1.4), ('r', (-3, .3, .4)))
    loft(m, [oval(x, 0, 0, w, w, w, 12, 2) for x, w in ((5.6, .05), (5.2, .3), (5.0, .5))], 'store')
    for s in (1, -1): cyl(m, (1.6, s*6.0, -.5), (1.8, s*6.2, 1.8), .06, 'store', n=6); cyl(m, (.2, s*6.0, -.5), (.3, s*6.2, 1.8), .06, 'store', n=6); cyl(m, (1.8, s*.8, -.7), (2.0, s*1.5, -1.9), .08, 'store', n=6); cyl(m, (2.0, s*1.5-.12, -1.9), (2.0, s*1.5+.12, -1.9), .42, 'black', n=12)
    return m
def il28():
    """The Il-28: a straight-winged bomber of 1950 with a glass nose and a gunner in the tail."""
    U = 'nvgreen'; m = big([(9.0, -.1, .3, .3, .35), (8.0, 0, .7, .7, .75), (5, .1, .9, .95, .9), (-3, .1, .9, .95, .9), (-7.4, .4, .6, .6, .6), (-8.8, .5, .45, .5, .5)], U, 'gull', [((1.8, .6, .3), (-1.6, .6, .3), (1.0, 10.7, .6), (-.7, 10.7, .6), (.45, .15))], [((-6.2, .4, 1.4), (-8.4, .4, 1.4), (-7.8, 3.6, 1.6), (-9.0, 3.6, 1.6), (.22, .1))], [((-4.6, 0, 1.0), (-8.2, 0, .9), (-7.8, 0, 4.4), (-9.8, 0, 4.4), (.35, .14))], (5.6, 3.2), ('r', (-4.2, .3, .5)))
    jets(m, ((3.6, 3.0, -.25),), 8.6, .72, U); loft(m, [oval(x, 0, -.05, w, w, w, 10, 2) for x, w in ((9.4, .1), (9.0, .42), (8.0, .74))], 'canopy'); m.box((-9.4, -.4, .1), (-8.7, .4, .9), 'canopy'); return m
MODELS = dict(growler=growler, p8=p8, b1b=bone, b2=spirit, h6k=h6k, j16d=j16d, kj500=kj500, y20=y20, tu22m=backfire, tu160=blackjack, a50=a50, e737=e737, kc330=kc330, an2=an2, il28=il28)

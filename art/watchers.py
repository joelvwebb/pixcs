"""Who else flies in the north: submarine hunters, spies, radar aircraft and the bombers with their missile. The computer flies them all. Metres, along +x, +y is right."""
import math
from render import Model
from f18 import oval, loft, Surf
from support import big, engine, disc
from ground import cyl
from polar import star5
import support
import channel      # its colours
def plain(m): m.p = [q for q in m.p if q[3] not in ('mark', 'markred', 'markwhite', 'markblue', 'plared', 'plagold')]; return m
def badge(m, x, y, z, r, *rings):
    """Discs on both sides, the largest first."""
    for i, (mat, k) in enumerate(rings):
        for s in (1, -1): m.poly([(x+math.cos(a*math.tau/14)*r*k, s*(y+.05+i*.03), z+math.sin(a*math.tau/14)*r*k) for a in range(14)], mat)
def soviet(m, x, y, z, r):
    plain(m); [star5(m, (x, s*(y+.06), z), (s*1., 0, 0), (0, 0, 1), r) for s in (1, -1)]
def red(m, *at): soviet(m, *at); return m
def row(m, xs, y, z, k=.16): [m.box((x-k, s*y-.05, z-k), (x+k, s*y+.05, z+k), 'canopy') for x in xs for s in (1, -1)]
def props(m, at, l, r, mat): [engine(m, x, s*y, z, l, r, mat, True) for x, y, z in at for s in (1, -1)]
def jets(m, at, l, r, mat): [engine(m, x, s*y, z, l, r, mat) for x, y, z in at for s in (1, -1)]

def p3():
    """The Orion: an airliner of the fifties with a long sting for finding submarines."""
    m = big([(16.4, -.35, .9, .95, 1.0), (14.6, 0, 1.5, 1.7, 1.6), (12, .1, 1.73, 1.8, 1.73), (-6, .1, 1.73, 1.8, 1.73), (-12, .8, 1.05, 1.1, 1.0), (-16.4, 1.4, .35, .35, .35)], 'snowy', 'gull', [((5.6, 1.4, -.7), (.2, 1.4, -.7), (3.6, 15.2, .8), (1.4, 15.2, .8), (.7, .2))], [((-12.6, .6, 1.2), (-16, .6, 1.2), (-14.2, 6.5, 2.0), (-16, 6.5, 2.0), (.32, .14))], [((-9.6, 0, 1.8), (-15.8, 0, 1.6), (-14, 0, 8.0), (-16.4, 0, 8.0), (.45, .18))], (15.9, 14.3), ('b', (-7.4, .4, .7)))
    props(m, ((7.6, 4.8, .0), (6.7, 9.9, .4)), 6.4, .66, 'gull'); cyl(m, (-16.2, 0, 1.45), (-20.4, 0, 1.7), .17, 'radome', n=8); row(m, (10, 3, -4), 1.72, .7, .24); return m
def il38():
    """The May: the wing far forward, a ball of a radar under the nose, and the same sting."""
    m = big([(19, -.3, .8, .85, .9), (17, 0, 1.45, 1.55, 1.5), (14.4, .1, 1.75, 1.75, 1.75), (-7, .1, 1.75, 1.75, 1.75), (-13.4, .7, 1.1, 1.1, 1.0), (-18.2, 1.2, .35, .35, .35)], 'airlift', 'amcgrey', [((10.8, 1.4, -.6), (5.0, 1.4, -.6), (8.4, 18.7, .7), (6.2, 18.7, .7), (.7, .2))], [((-13.6, .6, 1.1), (-17.4, .6, 1.1), (-15.4, 5.9, 1.4), (-17.3, 5.9, 1.4), (.32, .14))], [((-10.4, 0, 1.7), (-17, 0, 1.5), (-15.2, 0, 8.2), (-17.6, 0, 8.2), (.45, .18))], (18.4, 16.6), ('r', (-8.4, .4, .7)))
    props(m, ((12.8, 5.0, .3), (12.0, 10.4, .6)), 6.6, .64, 'amcgrey'); cyl(m, (-18, 0, 1.25), (-22, 0, 1.45), .16, 'radome', n=8); loft(m, [oval(x, 0, -1.9, w, w*.9, w*.9, 12, 2) for x, w in ((15.6, .15), (15, 1.0), (13.6, 1.3), (12.2, 1.0), (11.6, .15))], 'radome'); row(m, (12, 4, -3), 1.74, .7, .2); soviet(m, -8.4, 1.62, .4, .75); return m
def argus():
    """The Canadian Argus: piston engines, long straight wings, a radar under its chin."""
    m = big([(18, -.2, 1.0, 1.0, 1.2), (16, 0, 1.6, 1.7, 1.7), (13, .1, 1.8, 1.85, 1.85), (-7, .1, 1.8, 1.85, 1.85), (-14, .9, 1.1, 1.1, 1.0), (-19, 1.5, .3, .3, .3)], 'snowy', 'gull', [((5.8, 1.6, -.6), (.2, 1.6, -.6), (3.4, 21.7, 1.3), (1.2, 21.7, 1.3), (.85, .22))], [((-14.2, .6, 1.4), (-18, .6, 1.4), (-15.8, 7.4, 1.7), (-17.8, 7.4, 1.7), (.35, .15))], [((-11, 0, 1.8), (-18.4, 0, 1.7), (-15.8, 0, 9.4), (-18.6, 0, 9.4), (.5, .2))], (17.4, 15.4), ('b', (-7.4, .4, .7)))
    props(m, ((7.6, 5.4, -.1), (6.7, 11.2, .4)), 5.8, .8, 'gull'); cyl(m, (-18.8, 0, 1.5), (-23, 0, 1.6), .15, 'radome', n=8); loft(m, [oval(x, 0, -1.9, w, w*.8, w*.8, 12, 2) for x, w in ((15.4, .15), (14.8, 1.0), (13.4, 1.3), (12, 1.0), (11.4, .15))], 'radome'); m.box((17.7, -.7, -.7), (18.7, .7, .55), 'canopy'); plain(m); badge(m, -8, 1.72, .3, .75, ('jblue', 1), ('jwhite', .72), ('jred', .5)); m.box((-17.4, -.27, 5.6), (-16.2, .27, 6.6), 'jred'); return m
def sr71():
    """The Blackbird: flat, black, two great engines in the middle of the wings."""
    U = 'night'; m = Model(); loft(m, [oval(x, 0, z, w, u, d, 20, 1.6) for x, z, w, u, d in ((16.6, .1, .05, .05, .05), (13, .1, .75, .5, .35), (9.4, .1, 1.35, .75, .5), (4, .15, 1.75, .85, .6), (-4, .1, 1.5, .8, .6), (-12, .1, .7, .5, .4), (-15.6, .1, .1, .1, .1))], U)
    m.poly([(11.8, -.36, .62), (11.8, .36, .62), (10.2, .42, .98), (10.2, -.42, .98)], 'canopy'); [m.poly([(11.8, s*.38, .6), (10.2, s*.44, .96), (8.6, s*.4, .92), (8.8, s*.72, .6)], 'canopy') for s in (1, -1)]
    for s in (1, -1):
        Surf((2.4, s*1.2, .1), (-13, s*.6, .1), (-3.4, s*4.3, .1), (-12.2, s*4.3, .1), (0, 0, 1), (.5, .3)).skin(m, U, U); Surf((-4.6, s*4.6, .1), (-12, s*4.6, .1), (-9.6, s*8.4, .1), (-12.4, s*8.4, .1), (0, 0, 1), (.36, .1)).skin(m, U, U)
        loft(m, [oval(x, s*4.4, .1, r, r, r, 16, 2) for x, r in ((1.6, .85), (0, .98), (-6, 1.02), (-11.4, .92), (-13, .7))], U); loft(m, [oval(x, s*4.4, .1, r, r, r, 12, 2) for x, r in ((3.6, .03), (1.6, .52), (.6, .66))], 'black'); loft(m, [oval(x, s*4.4, .1, r, r, r, 12, 2) for x, r in ((-13, .7), (-12.2, .4))], 'soot', [oval(-12.2, s*4.4, .1, .4, .4, .4, 12, 2)])
        Surf((-7.4, s*4.5, .9), (-11.8, s*4.5, .9), (-10.2, s*3.7, 3.6), (-12.2, s*3.7, 3.6), (0, 1, .2), (.3, .1)).skin(m, U, U)
    return m
def lansen():
    """The Swedish A 32: a neat swept two-seater with a round intake on each side."""
    m = big([(7.4, -.1, .08, .08, .08), (5.6, 0, .5, .5, .5), (3.4, .05, .72, .75, .75), (0, .1, .9, .95, .85), (-4, .15, .75, .8, .75), (-7.2, .3, .42, .42, .42)], 'medsea', 'gull', [((1.9, .7, -.5), (-1.9, .7, -.5), (-1.4, 6.5, -.4), (-3.2, 6.5, -.4), (.36, .12))], [((-5.4, .3, .5), (-7, .3, .5), (-6.6, 2.4, .6), (-7.6, 2.4, .6), (.16, .08))], [((-3.6, 0, .8), (-6.8, 0, .8), (-6.6, 0, 3.4), (-7.8, 0, 3.4), (.2, .1))], (4.2, .6), ('b', (-3.4, .1, .3)))
    for s in (1, -1): loft(m, [oval(x, s*.88, .1, .32, .42, .42, 12, 2) for x in (2.3, .4, -1.2)], 'medsea'); m.poly([(2.32, s*.88+math.cos(a)*.26, .1+math.sin(a)*.34) for a in [i*math.tau/10 for i in range(10)]], 'hole')
    loft(m, [oval(-7.2, 0, .3, .42, .42, .42, 12, 2), oval(-7.4, 0, .3, .34, .34, .34, 12, 2)], 'soot', [oval(-7.4, 0, .3, .34, .34, .34, 12, 2)]); plain(m); badge(m, -3.4, .8, .2, .42, ('yellownose', 1), ('jblue', .84), ('yellownose', .4)); return m
def tu22():
    """The Blinder: a needle with two engines at the foot of its fin."""
    U, D = 'silver', 'silver'; m = big([(20, -.2, .1, .1, .1), (17, 0, .7, .7, .75), (12, .1, 1.15, 1.2, 1.2), (4, .1, 1.35, 1.35, 1.35), (-2, .1, 1.2, 1.25, 1.25), (-12, .3, 1.15, 1.1, 1.05), (-19.4, .4, .5, .5, .5)], U, D, [((5.6, 1.1, -.4), (-4.4, 1.1, -.4), (-1, 4.4, -.4), (-6.2, 4.4, -.4), (.6, .4)), ((-1, 4.4, -.4), (-6.2, 4.4, -.4), (-9.6, 11.7, -.3), (-12.2, 11.7, -.3), (.4, .12))], [((-14.4, .8, -.2), (-18, .8, -.2), (-18.6, 5.6, -.2), (-20.4, 5.6, -.2), (.28, .12))], [((-10, 0, 1.2), (-18.6, 0, 1.2), (-18, 0, 7.6), (-21, 0, 7.6), (.42, .16))], (14.6, 13.0), ('r', (-8, .4, .7)))
    jets(m, ((-9.6, 1.45, 1.9),), 9.4, .85, U); [loft(m, [oval(x, s*4.7, -.5, w, w, w, 12, 2) for x, w in ((-2, .08), (-4, .55), (-8.4, .55), (-11, .08))], D) for s in (1, -1)]; cyl(m, (20, 0, -.2), (22.4, 0, -.15), .06, 'store', n=6); soviet(m, -8, 1.18, .4, .7); return m
def bear(l, dome):
    """The Tu-95, and with a body as wide as an airliner and a disc the Tu-126: swept wings with eight propellers."""
    U = 'silver'; r = 1.45 if not dome else 2.1; h = l/2; m = big([(h, -.1, .75*r/1.45, .8, .9), (h-2.4, .05, r*.9, r*.95, r*.95), (h-6, .1, r, r, r), (-h*.45, .1, r, r, r), (-h*.8, .6, r*.65, r*.65, r*.6), (-h, 1, .5, .5, .5)], U, U, [((7.6, r*.8, .5), (.8, r*.8, .5), (-7.6, 25, .1), (-10.4, 25, .1), (.9, .22))], [((-h*.79, .5, .9), (-h*.98, .5, .9), (-h*.98, 7.2, 1.3), (-h*1.07, 7.2, 1.3), (.35, .14))], [((-h*.62, 0, 1.6), (-h*.95, 0, 1.5), (-h*.93, 0, 9.6), (-h*1.07, 0, 9.6), (.5, .18))], (h-1.0, h-3.0), ('r', (-h*.5, .4, .8)))
    props(m, ((9.0, 6.4, .3), (4.6, 12.6, .2)), 8.6, .8, U); [loft(m, [oval(x, s*6.4, -.2, w, w, w, 10, 2) for x, w in ((3, .1), (.8, .75), (-5, .75), (-8.6, .08))], U) for s in (1, -1)]
    if dome: Surf((-6.6, 0, 2), (-11, 0, 2), (-7.6, 0, 5.4), (-10, 0, 5.4), (0, 1, 0), (.5, .4)).skin(m, U, U); disc(m, -8.8, 6.2, 5.5, 1.9, 'airlift'); row(m, range(-6, 18, 4), 2.09, .8, .2)
    else: loft(m, [oval(x, 0, -1.5, w, w*.7, w*.7, 12, 2) for x, w in ((8, .1), (6.8, 1.1), (3.6, 1.1), (2.4, .1))], 'radome'); cyl(m, (h-.2, 0, .5), (h+2.6, 0, .7), .1, 'store', n=6)
    soviet(m, -h*.5, r*.96, .4, .85); return m
def tu128():
    """The Fiddler: the largest fighter ever flown, a bomber's body with four missiles as long as a car."""
    U = 'silver'; m = big([(14.6, -.1, .05, .05, .05), (11.6, 0, .75, .75, .75), (7, .1, .95, 1.05, .95), (2, .1, 1.5, 1.0, .95), (-6, .1, 1.45, .95, .95), (-12.6, .1, 1.1, .7, .7)], U, U, [((3.6, 1.2, -.1), (-4.4, 1.2, -.1), (-6.4, 8.7, -.3), (-9.4, 8.7, -.3), (.5, .16))], [((-8.8, .8, .0), (-12.2, .8, .0), (-12.2, 4.4, .0), (-14, 4.4, .0), (.28, .12))], [((-4.8, 0, .9), (-12, 0, .8), (-12, 0, 5.4), (-14.6, 0, 5.4), (.36, .14))], (9.4, 5.2), ('r', (-3.6, .3, .6)))
    for s in (1, -1):
        loft(m, [oval(x, s*1.3, .15, .5, .72, .72, 12, 2.4) for x in (4.6, 2.4, 0)], U); m.poly([(4.62, s*1.3+math.cos(a)*.4, .15+math.sin(a)*.6) for a in [i*math.tau/12 for i in range(12)]], 'hole'); loft(m, [oval(x, s*4.4, -.4, w, w, w, 10, 2) for x, w in ((-2.6, .06), (-4, .45), (-8.4, .45), (-10.2, .06))], U)
        loft(m, [oval(x, s*.55, .1, w, w, w, 12, 2) for x, w in ((-12.4, .58), (-13.6, .5))], 'soot', [oval(-13.6, s*.55, .1, .5, .5, .5, 12, 2)])
        for y in (3.4, 5.6): cyl(m, (2.2-y*.9, s*y, -.85), (-3.2-y*.9, s*y, -.85), .15, 'store', n=8); m.poly([(-1.4-y*.9, s*y-.5, -.85), (-1.4-y*.9, s*y+.5, -.85), (-2.8-y*.9, s*y+.6, -.85), (-2.8-y*.9, s*y-.6, -.85)], 'store'); m.box((-1.6-y*.9, s*y-.06, -.75), (.4-y*.9, s*y+.06, -.3), U)
    soviet(m, -3.6, 1.47, .3, .6); return m
def yak28():
    """The Firebar: engines under a high swept wing, wheels in a row under the belly, a sharp radar nose."""
    U = 'silver'; m = big([(11.4, -.1, .05, .05, .05), (8.4, 0, .55, .55, .55), (5, .1, .68, .8, .7), (-3, .1, .68, .72, .7), (-8, .3, .45, .45, .45), (-10.2, .4, .2, .2, .2)], U, U, [((2.6, .5, .5), (-3.4, .5, .5), (-3.4, 5.6, .1), (-5.6, 5.6, .1), (.36, .12))], [((-8, .2, 1.8), (-9.8, .2, 1.8), (-9.6, 2.3, 1.8), (-10.6, 2.3, 1.8), (.16, .08))], [((-5.4, 0, .6), (-9.6, 0, .6), (-9, 0, 3.6), (-10.8, 0, 3.6), (.26, .12))], (6.2, 2.6), ('r', (-5, .3, .45)))
    jets(m, ((3.4, 2.7, -.35),), 7.4, .62, U); [loft(m, [oval(x, s*2.7, -.35, r, r, r, 10, 2) for x, r in ((4.4, .02), (3.4, .3))], 'store') for s in (1, -1)]; [cyl(m, (.8, s*4.4, -.6), (-3.2, s*4.4, -.6), .13, 'store', n=8) for s in (1, -1)]; soviet(m, -5, .6, .3, .45); return m
def kh22():
    """What the bombers carry: a small aircraft without a pilot, eleven metres long."""
    m = Model(); loft(m, [oval(x, 0, 0, r, r, r, 14, 2) for x, r in ((5.8, .04), (4.4, .3), (2.6, .46), (-5, .46), (-5.7, .34))], 'silver', [oval(-5.7, 0, 0, .34, .34, .34, 14, 2)])
    for s in (1, -1): Surf((1.8, s*.4, 0), (-3, s*.4, 0), (-2.6, s*1.5, 0), (-3.3, s*1.5, 0), (0, 0, 1), (.14, .05)).skin(m, 'silver', 'silver'); Surf((-4, s*.35, 0), (-5.4, s*.35, 0), (-5, s*1.1, 0), (-5.6, s*1.1, 0), (0, 0, 1), (.1, .04)).skin(m, 'silver', 'silver')
    for s in (1, -1): Surf((-3.6, 0, s*.4), (-5.4, 0, s*.4), (-4.9, 0, s*1.4), (-5.6, 0, s*1.4), (0, 1, 0), (.1, .04)).skin(m, 'silver', 'silver')
    return m
def submarine(west):
    """A boat with its sail and its masts up: the attackers' long sail with windows, or the defenders' slim one with planes on it. The middle of the hull is the origin, so at nine metres down only the masts show."""
    m = Model(); U = 'tyre'; h = 47 if west else 45; r = 4.8 if west else 4.4
    loft(m, [oval(x*h, 0, 0, w*r, w*r, w*r, 18, 2) for x, w in ((1, .12), (.96, .5), (.86, .86), (.7, 1), (-.45, 1), (-.75, .7), (-.92, .34), (-1, .1))], U)
    a, b, top = (24, 14, 10) if west else (18, 2, 8.6); loft(m, [oval(x, 0, r*.6, w, top-r*.6, .1, 12, 4) for x, w in ((a, .15), (a-1.5, 1.1), ((a+b)/2, 1.4), (b+1, .9), (b-1, .15))], U)
    for y, z in ((0, 12.4), (.5, 11.6)): cyl(m, ((a+b)/2+y*4, y, top-1), ((a+b)/2+y*4, y, z), .16, 'gulldk', n=6)
    m.box(((a+b)/2-.5, -.3, 11.9), ((a+b)/2+.2, .3, 12.6), 'store')
    for s in (1, -1): Surf(((a+b)/2+2, s*1, top-2.6), ((a+b)/2-1.6, s*1, top-2.6), ((a+b)/2+1.2, s*6, top-2.6), ((a+b)/2-1, s*6, top-2.6), (0, 0, 1), (.4, .2)).skin(m, U, U) if west else [m.poly([(a-1.2-i*1.6, s*1.32, 7.4), (a-2.2-i*1.6, s*1.38, 7.4), (a-2.2-i*1.6, s*1.38, 8.), (a-1.2-i*1.6, s*1.32, 8.)], 'canopy') for i in range(3)]; Surf((-h*.86, s*1, 0), (-h*.97, s*1, 0), (-h*.9, s*6.5, 0), (-h*.97, s*6.5, 0), (0, 0, 1), (.4, .2)).skin(m, U, U)
    Surf((-h*.84, 0, 1), (-h*.97, 0, 1), (-h*.9, 0, 6.8), (-h*.97, 0, 6.8), (0, 1, 0), (.5, .3)).skin(m, U, U); return m
MODELS = dict(sub_r=lambda: submarine(False), sub_b=lambda: submarine(True), p3=p3, il38=il38, argus=argus, sr71=sr71, lansen=lansen, tu22=tu22, tu95=lambda: bear(46, False), tu126=lambda: bear(55, True), tu128=tu128, yak28=yak28, an26s=lambda: red(support.an26(), -4.6, 1.3, .55, .55), il76s=lambda: red(support.il76(), 9, 2.42, .4, .9), kh22=kh22)

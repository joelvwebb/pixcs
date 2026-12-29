"""The aircraft and ground pieces of the English Channel in 1940 and 1944, for the outside view. Metres, nose along +x, +y is the right wing. Those with a tail wheel stand as in pacific.py."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, wheel, leg, flat
from red import cockpit
import fleet
from ground import cyl, prism, rect, gable, tracks, crown, wheel as disc_wheel
from pacific import fuse, radial, pair, upright, tailplane, usa, stand, mains, tailwheel, guns, shift, bomb, nacelle
add_ramps(darkearth=ramp('231a14', '4f3d2c', '75603f', 'a08a62'), darkgreen=ramp('141c14', '2c3a28', '4a5638', '76815a'), skyduck=ramp('4a5648', '94a284', 'bcc8a4', 'e0e6c8'), oceangrey=ramp('1f272c', '46545a', '6c7a7e', '9caaa8'), medsea=ramp('343c40', '6c787a', '98a4a2', 'c6cec6'),
    rlm71=ramp('10180f', '26341f', '40502f', '69784e'), rlm02=ramp('262a22', '525a48', '7a8268', 'a8ae90'), rlm65=ramp('30424a', '6a8894', '96b2b8', 'c6dad8'), rlm70=ramp('0c1210', '1c2722', '303d34', '535f50'), rlm74=ramp('171b1c', '343c3a', '525c56', '7e887c'), rlm75=ramp('20202a', '464852', '6a6c74', '96989a'), rlm76=ramp('3a4650', '7a8a94', 'a6b4b8', 'd4deda'),
    rafblue=flat('24305c'), rafred=flat('8e2a26'), rafyellow=flat('d8a62c'), rafwhite=flat('e2ded0'), yellownose=ramp('5a3a0c', 'a87414', 'd8a024', 'f4cc5c'), kreuz=flat('16171c'), brickred=ramp('2c1210', '6a3228', '965244', 'c08468'), slate=ramp('1a1e28', '3a414e', '5e6874', '8e98a0'), chalkwall=ramp('5a5650', '9c968a', 'c8c2b0', 'ece6d4'), flint=ramp('2a2a2c', '58585a', '848480', 'b2b0a4'), oakbeam=ramp('1c1210', '3c2a20', '5e4634', '8a7050'), thatchgold=ramp('3a2a14', '755a2c', 'a4854a', 'd0b478'),
    grauer=ramp('181a1e', '363a40', '565c62', '80868a'), dunkelgelb=ramp('33280f', '6e5a2e', '9c8450', 'c8b27c'), ballsilver=ramp('3c4248', '7c858c', 'adb5b8', 'dfe3e0'))
RAF40, RAF44, LW40, LW44, BLACKGREEN = ('darkearth', 'darkearth', 'skyduck'), ('oceangrey', 'oceangrey', 'medsea'), ('rlm71', 'rlm65', 'rlm65'), ('rlm75', 'rlm76', 'rlm76'), ('rlm71', 'rlm71', 'rlm65')
METAL = ('silver', 'silver', 'silver')
PATCH = dict(darkearth='darkgreen', oceangrey='darkgreen', rlm71='rlm02', rlm75='rlm74')

# ---- markings
def rings(m, p, u, v, r, how):
    """A roundel from its colours, outside in: (radius, material)."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n /= np.linalg.norm(n)
    for h in (.014, -.014): [m.poly([p+(u*math.cos(i*math.tau/16)+v*math.sin(i*math.tau/16))*r*q+n*h*(k+1) for i in range(16)], c) for k, (q, c) in enumerate(how)]
A1 = ((1, 'rafyellow'), (.82, 'rafblue'), (.56, 'rafwhite'), (.3, 'rafred')); A0 = ((1, 'rafblue'), (.68, 'rafwhite'), (.36, 'rafred')); B0 = ((1, 'rafblue'), (.42, 'rafred')); C1 = ((1, 'rafyellow'), (.88, 'rafblue'), (.56, 'rafwhite'), (.44, 'rafred')); C0 = ((1, 'rafblue'), (.58, 'rafwhite'), (.42, 'rafred'))
def cross(m, p, u, v, r):
    """The Balkenkreuz, black with white edges."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n /= np.linalg.norm(n); q = lambda a, b, h: p+u*a*r+v*b*r+n*h
    for h in (.012, -.012):
        for w, c, k in ((.44, 'rafwhite', 1), (.24, 'kreuz', 2)):
            for f in (lambda a, b: (a, b), lambda a, b: (b, a)): m.poly([q(*f(a, b), h*k) for a, b in ((-1, -w), (1, -w), (1, w), (-1, w))], c)
def emblem(m, nat, w, at, body, r, late=False):
    """The national marking on both faces of a wing and on the side. `at` is where on the wing, `body` (x, y, z)."""
    X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1); s = 1 if body[1] > 0 else -1; q = r*(.62 if nat != 'raf' else .6)
    if nat == 'usa': usa(m, w.at(*at, 1 if s < 0 else -1, .03), Y, X, r*.8); usa(m, body, X, Z, q*.8)
    elif nat == 'lw': [cross(m, w.at(*at, k, .03), X, Y, r*.8) for k in (1, -1)]; cross(m, body, X, Z, q)
    else: rings(m, w.at(*at, 1, .03), X, Y, r, B0); rings(m, w.at(*at, -1, .03), X, Y, r*.8, C0 if late else A0); rings(m, body, X, Z, q, C1 if late else A1)
def bands(m, ring, x, w=.26):
    """The black and white stripes of June 1944 round the fuselage."""
    for i in range(5): loft(m, [ring(x-i*w, .012), ring(x-(i+1)*w, .012)], 'navywhite' if i % 2 == 0 else 'kreuz')
def wingbands(m, w, a, b): [w.patch(m, a+(b-a)*i/5, a+(b-a)*(i+1)/5, .0, .99, 'navywhite' if i % 2 == 0 else 'kreuz', lift=.012) for i in range(5)]

# ---- pieces
def plan(m, k, S, U, D, cut=(.74, 1)):
    """A wing or tail from stations (y, front, back, height, thickness); one long piece is worth many corners. `cut` marks the hinge line from that piece on."""
    w = pair(m, k, [((a[1], a[0], a[3]), (a[2], a[0], a[3]), (b[1], b[0], b[3]), (b[2], b[0], b[3]), (a[4], b[4])) for a, b in zip(S, S[1:])], U, D)
    [q.patch(m, .03, .97, cut[0], cut[0]+.02, 'seam', lift=.02) for q in w[:cut[1]+1]]; return w
def duct(m, x0, x1, y, z, w, h, mat, sq=3):
    """A radiator bath or an intake: open in front."""
    c = lambda x, q: oval(x, y, z, w*q, h*q, h*q, 12, sq); loft(m, [c(x0, 1), c(L(x0, x1, .6), 1.04), c(x1, .7)], mat, [c(x1, .7)]); m.poly(c(x0, .86)[::1], 'hole'); loft(m, [c(x0, 1), c(x0, .86)], mat)
L = lambda a, b, t: a+(b-a)*t
def spinner(m, x, r, l, mat, z=0): c = lambda a, q: oval(a, 0, z, q, q, q, 16, 2); loft(m, [c(x, r), c(x+l*.3, r*.9), c(x+l*.65, r*.6), c(x+l*.92, r*.24), c(x+l, .015)], mat, [c(x, r)])
def pipes(m, k, x0, n, y, z, step=.2, slope=0, mat='soot'): [leg(m, (x0-i*step, k*y, z+i*slope), (x0-i*step-.17, k*(y+.09), z+i*slope+.02), .045, mat) for i in range(n)]
def paint(m, mats, patch=None): b = mats[0]; return fleet.speckle(m, b, (patch or PATCH.get(b, b), b), .8)
def glassnose(m, S, U, frames=()):
    """Glass from stations (x, z, half-width, half-height) with hoops at `frames`."""
    c = lambda x, z, w, h, g=0: oval(x, 0, z, w+g, h+g, h+g, 16, 2.1); loft(m, [c(*s) for s in S], 'canopy', [c(*S[-1])]); at = lambda x: [float(np.interp(-x, [-s[0] for s in S], [s[i] for s in S])) for i in (1, 2, 3)]
    for x in frames: loft(m, [c(x, *at(x), .015), c(x-.05, *at(x-.05), .015)], U)
    for a in (0, 4, 8, 12): [m.poly([np.array(c(*p, .012)[a])+d for d in ((0, 0, 0),)]+[np.array(c(*q, .012)[a]), np.array(c(*q, .012)[(a+1) % 16])*.12+np.array(c(*q, .012)[a])*.88, np.array(c(*p, .012)[(a+1) % 16])*.12+np.array(c(*p, .012)[a])*.88], U) for p, q in zip(S, S[1:]) if min(p[2], q[2]) > .1]
def nose_engine(m, x, y, z, r, l, U, D, spin='cowlblack', sq=2.1):
    """An inline engine under a wing: a long narrow cowling, closing behind, with its spinner."""
    s = Model(); c = lambda a, w, h, dz=0: oval(a, 0, z+dz, w, h, h, 16, sq); loft(s, [c(x, r*.7, r*.72), c(x-.5, r*.92, r), c(x-l*.45, r, r*1.12, -.03), c(x-l*.78, r*.7, r*.7, .02), c(x-l, r*.08, r*.1, .06)], lambda i, k: U if i < k/2 else D, [c(x-l, r*.08, r*.1, .06), c(x, r*.7, r*.72)]); spinner(s, x, r*.68, r*1.3, spin, z); m.p += shift(s, y=y).p
def legs2(x, y, r, up, tail, tz, door, w=.24):
    """The gear of a twin with a tail wheel: long legs under the engines."""
    m = Model()
    for s in (1, -1): z = stand(x)+r; [leg(m, (x-.1, s*y+d, up), (x, s*y+d, z), .07) for d in (.22, -.22)]; leg(m, (x-1.1, s*y, up), (x-.05, s*y, z+.3), .045); wheel(m, x, s*y, z, r, w); [m.box((x-1.3, min(s*y+d, s*y+d*1.1), up-.65), (x+.5, max(s*y+d, s*y+d*1.1), up+.05), door) for d in (.42, -.42)]
    tailwheel(m, tail, tz, .2); return m

# ---- the Royal Air Force
SPITWING = [(.45, 1.12, -1.42, -.55, .36), (1.6, 1.1, -1.4, -.44, .33), (3.0, .96, -1.22, -.3, .27), (4.1, .74, -.92, -.18, .2), (4.95, .42, -.52, -.09, .13), (5.45, .1, -.18, -.04, .07), (5.6, -.02, -.08, -.03, .04)]
def spitfire(mats, late=False):
    """late=2 is the Mark XIV: a Griffon in a longer nose with two bulges on it, a broad fin, and no stripes any more."""
    m = Model(); U, S, D = mats; n = .75 if late == 2 else .32 if late else 0; g = late == 2
    ring = fuse(m, [(2.55+n, -.06, .3, .31, .33), (2.0+n, -.05, .36, .37, .46), (.9, -.02, .40, .47, .56), (0, 0, .42, .54, .58), (-1.2, .02, .38, .54, .52), (-2.6, .06, .29, .42, .38), (-4.4, .14, .16, .25, .22), (-6.0, .2, .03, .06, .06)], mats); fleet.lines(m, ring, (2.2+n, .55, -2.0)); spinner(m, 2.55+n, .3, .55, 'cowlblack' if not late else 'skyduck', -.06)
    cockpit(m, [(.12, .1, .5), (-.28, .29, .8), (-.6, .33, .93), (-1.15, .33, .94), (-1.55, .28, .8)], .46, [(-1.4, .28, .82), (-2.3, .22, .64), (-3.6, .13, .44)], (-.32, -1.2), U); leg(m, (-1.75, 0, .7), (-1.82, 0, 1.3), .025, 'store')
    for k in (1, -1):
        w = plan(m, k, SPITWING, U, D, (.75, 4)); emblem(m, 'raf', w[2], (.65, .45), (-3.0, k*.3, .08), .62, late); pipes(m, k, 2.1+n, 6 if late else 3, .33, .06 if g else .16, .19 if late else .3)
        if late: guns(m, k, (2.05,), 1.15, -.4, 0, .5); w[1].patch(m, .28, .36, .3, .6, U, (1,), .05); g or wingbands(m, w[1], .1, .8); duct(m, .1, -1.1, k*1.55, -.72, .36, .2 if g else .15, D); g and loft(m, [oval(x, k*.2, .34, r, r*1.1, r, 10, 2) for x, r in ((2.75, .03), (2.4, .13), (1.7, .16), (1.0, .11), (.6, .03))], U)
        elif k > 0: duct(m, .1, -1.05, 1.55, -.7, .3, .16, D)              # one square radiator to the right, a thin oil cooler to the left
        else: duct(m, .05, -.8, -1.55, -.66, .13, .12, D)
        [w[i].patch(m, a, a+.03, .0, .06, 'rafred', lift=.03) for i, a in ((1, .5), (1, .8), (2, .2), (3, .3))] if not late else None          # canvas over the muzzles
    if late and not g: bands(m, ring, -2.95, .2)
    else: loft(m, [ring(-4.05, .012), ring(-4.45, .012)], 'skyduck')
    plan_tail(m, [(.08, -4.35, -5.75, .24, .13), (1.0, -4.5, -5.7, .26, .1), (1.5, -4.75, -5.6, .27, .06), (1.62, -5.0, -5.4, .27, .03)], U, D); upright(m, (-4.0, 0, .3), (-6.05, 0, .1), (-5.1, 0, 1.42), (-6.05 if g else -5.95, 0, 1.36), (.13, .05), U, .5 if g else .6); finflash(m, -5.0, .72, late); return paint(m, mats)
def plan_tail(m, S, U, D): [plan(m, k, S, U, D, (.58, 1)) for k in (1, -1)]
def finflash(m, x, z, late=False): [m.poly([(x-i*.17, s*.085, z-.22), (x-(i+1)*.17, s*.085, z-.22), (x-(i+1)*.17, s*.075, z+.22), (x-i*.17, s*.075, z+.22)], c) for s in (1, -1) for i, c in enumerate(('rafred', 'rafwhite', 'rafblue'))]
def hurricane():
    """Humped and thick-winged, with fabric over its tail and a radiator under its belly."""
    m = Model(); U, S, D = RAF40
    ring = fuse(m, [(2.55, -.06, .3, .31, .32), (2.0, -.04, .40, .40, .50), (.8, 0, .46, .56, .62), (-.4, .02, .46, .68, .62), (-1.6, .06, .40, .64, .54), (-3.2, .12, .28, .44, .38), (-4.9, .18, .15, .24, .22), (-6.2, .22, .03, .06, .06)], RAF40); fleet.lines(m, ring, (2.15, .7, -1.1)); [loft(m, [ring(x, .01), ring(x-.03, .01)], 'seam') for x in (-2.2, -2.8, -3.4, -4.0)]; spinner(m, 2.55, .3, .6, 'cowlblack', -.06)
    cockpit(m, [(.35, .1, .62), (-.05, .32, 1.0), (-.4, .36, 1.14), (-1.05, .36, 1.12), (-1.5, .3, .92)], .56, [(-1.3, .34, .98), (-2.6, .26, .76), (-4.0, .15, .48)], (-.08, -.42, -.75, -1.08), U); leg(m, (-1.75, 0, .9), (-1.8, 0, 1.5), .025, 'store'); duct(m, -.15, -1.6, 0, -.82, .34, .26, D)
    for k in (1, -1):
        w = plan(m, k, [(.5, 1.25, -1.35, -.5, .5), (1.9, 1.2, -1.3, -.44, .44), (4.9, .72, -.92, -.14, .24), (5.7, .42, -.62, -.06, .13), (6.05, .1, -.25, -.03, .05)], U, D, (.76, 2)); emblem(m, 'raf', w[1], (.78, .45), (-3.1, k*.31, .12), .66); pipes(m, k, 1.95, 3, .4, .14, .3); [w[1].patch(m, a, a+.012, .0, .05, 'rafred', lift=.03) for a in (.2, .25, .3, .35)]; guns(m, k, (.95,), 1.2, -.42, 0, .05)
    loft(m, [ring(-4.15, .012), ring(-4.55, .012)], 'skyduck'); plan_tail(m, [(.08, -4.45, -5.95, .32, .14), (1.35, -4.6, -5.9, .33, .1), (1.7, -4.95, -5.65, .33, .04)], U, D); upright(m, (-4.1, 0, .35), (-6.3, 0, .05), (-5.05, 0, 1.5), (-6.2, 0, 1.46), (.15, .06), U, .58); finflash(m, -5.1, .82); return paint(m, RAF40)
def blenheim():
    """A light bomber with a lopsided glass nose, two radials and a turret on its back."""
    m = Model(); U, S, D = RAF40
    ring = fuse(m, [(3.7, .0, .5, .5, .55), (3.0, .02, .54, .66, .68), (1.6, .02, .56, .70, .74), (-1, .05, .52, .62, .66), (-3.5, .12, .38, .46, .46), (-6, .22, .2, .26, .26), (-8.2, .3, .04, .06, .06)], RAF40, sq=2.4); fleet.lines(m, ring, (2.4, -1.4)); glassnose(m, [(3.7, .0, .5, .52), (4.4, -.06, .48, .46), (4.95, -.12, .36, .34), (5.2, -.15, .1, .1)], U, (3.75, 4.3, 4.8))
    cockpit(m, [(3.6, .3, .5), (3.2, .46, .98), (2.6, .48, 1.08), (1.6, .46, 1.02), (1.1, .38, .8)], .5, [], (3.2, 2.65, 2.1, 1.6), U); c = lambda z, r: [(-1.9+r*math.cos(a), r*math.sin(a), z) for a in (i*math.tau/14 for i in range(14))]; cyl(m, (-1.9, 0, .6), (-1.9, 0, .74), .5, U, n=14); loft(m, [c(.74, .47), c(.98, .45), c(1.16, .28), c(1.22, .06)], 'canopy', [c(1.22, .06)]); leg(m, (-2.1, 0, .95), (-3.1, 0, 1.06), .035, 'cowlblack')
    for k in (1, -1):
        w = plan(m, k, [(.5, 1.7, -1.75, -.05, .56), (2.6, 1.55, -1.6, .02, .48), (7.0, .6, -.95, .42, .22), (8.1, .28, -.7, .52, .12), (8.6, -.1, -.4, .56, .04)], U, D, (.76, 2)); emblem(m, 'raf', w[1], (.66, .45), (-4.0, k*.37, .12), .8); nacelle(m, 3.05, k*2.3, .0, 4.6, .6, U, D)
    plan_tail(m, [(.08, -6.0, -7.9, .42, .2), (2.2, -6.35, -7.75, .45, .12), (2.75, -6.7, -7.4, .46, .04)], U, D); upright(m, (-5.9, 0, .5), (-8.3, 0, .3), (-6.95, 0, 2.05), (-8.1, 0, 1.95), (.2, .07), U, .58); finflash(m, -7.1, 1.1); return paint(m, RAF40)
def typhoon():
    """Big and blunt: the chin radiator, thick wings and four long cannon."""
    m = Model(); U, S, D = RAF44
    ring = fuse(m, [(3.0, -.05, .42, .40, .55), (2.6, -.08, .48, .45, .82), (1.6, -.05, .52, .54, .84), (.5, 0, .54, .64, .72), (-1, .04, .48, .62, .62), (-3, .1, .34, .46, .44), (-5, .18, .18, .26, .24), (-6.4, .22, .03, .07, .06)], RAF44, sq=2.3); fleet.lines(m, ring, (2.5, 1.0, -1.7)); spinner(m, 3.0, .36, .62, 'cowlblack', .0); m.poly(oval(3.02, 0, -.48, .32, .28, .28, 14, 2.4), 'hole'); m.poly(oval(3.03, 0, -.48, .12, .12, .12, 10, 2), 'store')
    cockpit(m, [(.55, .1, .62), (.1, .35, 1.0), (-.35, .39, 1.16), (-1.1, .37, 1.12), (-1.9, .22, .84), (-2.2, .12, .68)], .58, [(-2.1, .2, .68), (-3.6, .12, .5)], (.06,), U)
    for k in (1, -1):
        w = plan(m, k, [(.55, 1.45, -1.55, -.52, .56), (2.1, 1.4, -1.45, -.5, .5), (5.2, .78, -.95, -.04, .24), (6.0, .4, -.6, .06, .13), (6.35, .05, -.25, .1, .05)], U, D, (.75, 2)); emblem(m, 'raf', w[1], (.82, .45), (-3.3, k*.34, .14), .68, True); guns(m, k, (2.45, 2.75), 1.35, -.46, .03, .95); pipes(m, k, 2.45, 6, .47, .14, .2); wingbands(m, w[1], .18, .62)
    bands(m, ring, -3.75, .2); plan_tail(m, [(.08, -4.75, -6.2, .3, .16), (1.7, -5.0, -6.1, .3, .1), (2.05, -5.35, -5.9, .3, .04)], U, D); upright(m, (-4.3, 0, .4), (-6.5, 0, .1), (-5.5, 0, 1.75), (-6.4, 0, 1.68), (.17, .06), U, .58); finflash(m, -5.4, .95); return paint(m, RAF44)
def mosquito():
    """All wood and all speed: two Merlins ahead of a slim body, cannon in the belly and four guns in the nose."""
    m = Model(); U, S, D = RAF44
    ring = fuse(m, [(4.5, -.02, .04, .05, .05), (4.3, -.02, .24, .24, .26), (3.6, 0, .48, .48, .52), (2.4, .02, .6, .64, .70), (.6, .05, .62, .70, .76), (-1.6, .1, .54, .62, .62), (-4.2, .2, .34, .42, .40), (-7, .3, .1, .16, .14), (-7.8, .32, .03, .04, .04)], RAF44); fleet.lines(m, ring, (2.7, -1.2)); [leg(m, (4.1, y, .08), (4.75, y, .08), .035, 'cowlblack') for y in (.09, -.09, .26, -.26)]; [m.box((2.9, y-.05, -.72), (3.5, y+.05, -.6), 'hole') for y in (.14, -.14, .36, -.36)]
    cockpit(m, [(2.9, .22, .62), (2.35, .5, 1.02), (1.9, .54, 1.12), (1.0, .5, 1.08), (.4, .34, .84)], .58, [], (2.38, 1.6, 1.0), U)
    for k in (1, -1):
        w = plan(m, k, [(.6, 1.95, -1.95, .08, .6), (2.5, 1.9, -1.7, .18, .5), (7.2, .5, -.75, .52, .18), (8.0, .2, -.5, .58, .1), (8.25, -.05, -.25, .6, .04)], U, D, (.76, 2)); nose_engine(m, 3.35, k*2.45, .1, .5, 6.0, U, D); emblem(m, 'raf', w[1], (.62, .45), (-3.5, k*.42, .22), .78, True); wingbands(m, w[1], .1, .38); m.poly([(1.97, k*.75, -.02), (1.97, k*1.85, .04), (1.99, k*1.85, .22), (1.99, k*.75, .16)], 'hole')
        [leg(m, (2.9-i*.2, k*2.45+s*.44, .22), (2.72-i*.2, k*2.45+s*.54, .24), .05, 'soot') for i in range(5) for s in (1, -1)]
    bands(m, ring, -3.9, .24); plan_tail(m, [(.08, -5.9, -7.7, .4, .2), (2.7, -6.25, -7.5, .42, .12), (3.15, -6.6, -7.3, .42, .04)], U, D); upright(m, (-5.3, 0, .5), (-8.0, 0, .3), (-6.5, 0, 2.25), (-7.8, 0, 2.15), (.2, .07), U, .56); finflash(m, -6.6, 1.15); return paint(m, RAF44)

# ---- the Luftwaffe
def bf109(mats, late=False):
    """late=2 is the K-4: the clear Erla hood, a smoother nose; late=3 the F-4, without the bulges and with the low fin. A narrow box of a fighter: square wings and struts under the tail in 1940, bulges and round wing tips in 1944."""
    m = Model(); U, S, D = mats; n = 'yellownose' if not late else U
    ring = fuse(m, [(2.5, -.02, .32, .33, .36), (2.0, -.02, .38, .42, .52), (.9, 0, .40, .50, .54), (-.2, .02, .38, .54, .52), (-1.4, .05, .33, .50, .46), (-3.2, .12, .22, .32, .32), (-5.0, .2, .10, .16, .16), (-5.9, .24, .03, .05, .05)], mats, sq=2.3); fleet.lines(m, ring, (2.1, .5)); spinner(m, 2.5, .32, .52, 'yellownose' if not late else 'rlm70', -.02); duct(m, 2.2, 1.2, 0, -.6, .2, .12, n)
    if not late: loft(m, [ring(2.49, .012), ring(1.9, .012), ring(.62, .012)], n)
    else: loft(m, [ring(.62, .012), ring(.5, .012)], 'seam'); late == 3 or [loft(m, [oval(x, k*.27, .4, r, r, r, 10, 2) for x, r in (((1.55, .03), (1.2, .08), (.85, .09), (.45, .03)) if late == 2 else ((1.35, .04), (1.15, .13), (.85, .14), (.55, .04)))], U) for k in (1, -1)]
    [leg(m, (.6, y, .53), (1.7, y, .47), .03, 'cowlblack') for y in (.09, -.09)]; duct(m, 1.75, .95, .5 if late else -.5, .08, .14, .14, n)
    cockpit(m, [(.2, .27, .5), (-.1, .31, .86), (-.35, .33, .92), (-1.05, .33, .92), (-1.55, .28, .7)], .48, [(-1.35, .29, .8), (-2.4, .22, .56), (-3.4, .15, .44)], (-.08,) if late == 2 else (-.08, -.5, -1.02), U)
    for k in (1, -1):
        tip = [(4.75, .28, -.72, .02, .12), (4.95, -.02, -.5, .04, .05)] if late else [(4.72, .32, -.8, .02, .13), (4.93, .24, -.74, .03, .05)]; w = plan(m, k, [(.45, .95, -1.2, -.46, .34), (2.2, .78, -1.05, -.24, .28)]+tip, U, D, (.76, 1)); emblem(m, 'lw', w[1], (.5, .45), (-2.7, k*.27, .1), .62); w[1].patch(m, .3, .95, .0, .1, 'seam', (1,), .025)               # slats that open by themselves
        duct(m, -.1, -1.0, k*1.5, -.5, .42, .1, D); pipes(m, k, 1.95, 6, .37, .0, .19)
        if not late: guns(m, k, (2.55,), .85, -.2, 0, .4); leg(m, (-4.6, k*.05, -.02), (-4.7, k*1.0, .45), .04, D)
        s = plan(m, k, [(.08, -4.2, -5.2, .5, .12), (1.45, -4.45, -5.15, .5, .08), (1.52, -4.55, -5.1, .5, .04)], U, D, (.6, 0))
    upright(m, (-3.9, 0, .4), (-5.75, 0, .22), (-5.0, 0, 1.3 if late in (0, 3) else 1.5), (-5.65, 0, 1.24 if late in (0, 3) else 1.44), (.13, .05), U, .6)
    if not late: m.poly([(-5.42, .05, 1.2), (-5.42, .05, .3), (-5.78, .05, .3), (-5.72, .05, 1.2)], 'yellownose'); m.poly([(-5.42, -.05, 1.2), (-5.42, -.05, .3), (-5.78, -.05, .3), (-5.72, -.05, 1.2)], 'yellownose')
    else: loft(m, [ring(-3.3, .012), ring(-3.8, .012)], 'rafwhite' if late == 3 else 'rafred')
    return paint(m, mats)
def bf110():
    """The heavy fighter: a long glasshouse, two fins and four machine guns over two cannon in its nose."""
    m = Model(); U, S, D = LW40; mats = LW40
    ring = fuse(m, [(3.9, .0, .12, .12, .14), (3.7, .0, .3, .28, .34), (2.8, .02, .42, .44, .5), (1.2, .04, .46, .54, .56), (-1.5, .08, .42, .5, .52), (-4, .16, .28, .34, .36), (-6.6, .26, .12, .16, .16), (-7.6, .28, .04, .05, .05)], mats, sq=2.3); fleet.lines(m, ring, (2.6, .2)); [leg(m, (3.4, y, .16), (4.05, y, .16), .03, 'cowlblack') for y in (.07, -.07, .2, -.2)]
    cockpit(m, [(2.35, .26, .5), (1.9, .37, .92), (1.5, .4, 1.0), (-1.6, .39, .98), (-2.4, .34, .84), (-2.9, .22, .62)], .48, [], (1.92, 1.3, .7, 0, -.8, -1.6, -2.3), U); leg(m, (-2.6, 0, .8), (-3.4, 0, .98), .025, 'cowlblack'); leg(m, (-.9, 0, .98), (-1.0, 0, 1.6), .025, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.45, 1.5, -1.75, -.2, .5), (2.3, 1.35, -1.55, -.08, .42), (7.2, .5, -.95, .36, .18), (7.85, .4, -.8, .42, .1), (8.1, .15, -.55, .44, .04)], U, D, (.76, 2)); emblem(m, 'lw', w[1], (.62, .45), (-4.0, k*.32, .16), .78); w[1].patch(m, .5, .96, .0, .09, 'seam', (1,), .025); nose_engine(m, 2.95, k*2.2, .02, .46, 5.4, U, D, 'yellownose'); duct(m, .2, -.9, k*3.3, -.2, .36, .12, D); [leg(m, (2.5-i*.2, k*2.2+s*.42, .12), (2.32-i*.2, k*2.2+s*.52, .14), .045, 'soot') for i in range(5) for s in (1, -1)]
        plan(m, k, [(.08, -6.0, -7.4, .42, .16), (2.4, -6.15, -7.3, .42, .12)], U, D, (.62, 0)); s = Model(); q = [(-5.9, .1), (-6.4, 1.0), (-7.1, 1.18), (-7.6, .9), (-7.75, 0), (-7.4, -.45), (-6.4, -.4)]
        for h in (.05, -.05): s.poly([(a, h, .42+b) for a, b in q], U)
        for a, b in zip(q, q[1:]+q[:1]): s.poly([(a[0], .05, .42+a[1]), (b[0], .05, .42+b[1]), (b[0], -.05, .42+b[1]), (a[0], -.05, .42+a[1])], U)
        [s.poly([(-7.08, h, 1.5), (-7.05, h, .05), (-7.1, h, .05), (-7.13, h, 1.5)], 'seam') for h in (.06, -.06)]; m.p += shift(s, y=k*2.4).p
    return paint(m, mats)
def ju87():
    """The Stuka: wings bent like a gull's, spatted wheels that never fold, and a siren on each."""
    m = Model(); U, S, D = BLACKGREEN
    ring = fuse(m, [(3.0, .0, .34, .36, .5), (2.4, -.04, .44, .46, .78), (1.2, 0, .48, .56, .7), (0, .03, .47, .58, .62), (-2, .1, .38, .48, .48), (-4.4, .2, .22, .3, .28), (-6.6, .3, .05, .08, .08)], BLACKGREEN, sq=2.4); fleet.lines(m, ring, (2.35, .9)); spinner(m, 3.0, .3, .5, 'rlm70', .06); m.poly(oval(3.02, 0, -.32, .28, .16, .16, 12, 3), 'hole')
    cockpit(m, [(1.05, .3, .6), (.6, .4, 1.04), (.2, .42, 1.14), (-1.4, .41, 1.12), (-2.1, .36, .98), (-2.6, .24, .72)], .56, [], (.62, .1, -.35, -.8, -1.4, -2.0), U); leg(m, (-2.3, 0, .9), (-3.1, 0, 1.08), .025, 'cowlblack'); leg(m, (-.6, 0, 1.12), (-.7, 0, 1.75), .025, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.48, 1.5, -1.6, -.42, .5), (1.95, 1.42, -1.5, -.8, .48), (5.9, .75, -.95, -.02, .24), (6.75, .6, -.8, .14, .12), (6.9, .3, -.6, .17, .04)], U, D, (.78, 2)); emblem(m, 'lw', w[1], (.66, .4), (-3.3, k*.34, .16), .74); pipes(m, k, 2.6, 6, .43, .14, .19)
        [leg(m, (-1.55, k*y, -1.0+(y-1.95)*.2), (-1.5, k*y, -.78+(y-1.95)*.2), .04, D) for y in (2.4, 3.6, 4.8)]; m.poly([(-1.35, k*2.05, -1.02), (-1.35, k*5.7, -.28), (-1.8, k*5.7, -.36), (-1.85, k*2.05, -1.1)], U)             # the flap hangs clear of the wing
        z = stand(1.15)+.36; loft(m, [[(1.05+l*math.cos(a), k*1.95+b*math.sin(a), z+t) for a in (i*math.tau/12 for i in range(12))] for t, l, b in ((1.05, .42, .2), (.6, .46, .2), (.28, .62, .24), (-.1, .58, .22), (-.2, .3, .1))], U); wheel(m, 1.15, k*1.95, z, .36, .22); cyl(m, (1.5, k*1.95, z+.86), (1.75, k*1.95, z+.86), .05, 'cowlblack', n=6); m.box((1.72, k*1.95-.02, z+.68), (1.76, k*1.95+.02, z+1.04), 'cowlblack')
        a, b = sorted((k*2.35, k*4.3)); m.box((.95, a, -1.02), (1.03, b, -.96), D); guns(m, k, (2.7,), 1.3, -.62, 0, .3); plan(m, k, [(.08, -5.1, -6.4, .44, .16), (2.4, -5.2, -6.3, .46, .1), (2.5, -5.35, -6.2, .46, .05)], U, D, (.62, 0)); leg(m, (-5.6, k*.1, .05), (-5.7, k*1.2, .4), .045, D)
    upright(m, (-4.7, 0, .4), (-6.8, 0, .28), (-5.35, 0, 1.75), (-6.6, 0, 1.7), (.18, .07), U, .56); return paint(m, BLACKGREEN, 'rlm70')
def brakeju():
    m = Model(); [m.box((.96, min(k*2.35, k*4.3), -1.24), (1.02, max(k*2.35, k*4.3), -.78), 'rlm65') for k in (1, -1)]; return m
def gearju(): m = Model(); tailwheel(m, -5.6, .05, .17); return m
def ju88():
    """The fast bomber: everyone together in a faceted glass head, a gondola under it, and round radiators that look like radials."""
    m = Model(); U, S, D = BLACKGREEN
    ring = fuse(m, [(4.1, .05, .56, .62, .66), (3.2, .05, .6, .74, .74), (1.5, .05, .6, .72, .72), (-1.5, .1, .55, .62, .62), (-5, .22, .36, .42, .42), (-8, .34, .14, .18, .18), (-9.2, .36, .04, .05, .05)], BLACKGREEN, sq=2.2); fleet.lines(m, ring, (1.4, -2.5)); glassnose(m, [(4.1, .05, .56, .63), (4.75, -.02, .5, .52), (5.2, -.1, .34, .34), (5.4, -.14, .1, .1)], U, (4.15, 4.5, 4.85, 5.1))
    cockpit(m, [(4.2, .36, .62), (3.7, .52, 1.08), (3.2, .56, 1.24), (2.3, .54, 1.22), (1.8, .4, .92)], .6, [], (3.7, 3.2, 2.7, 2.25), U); [leg(m, (2.0, y, 1.0), (1.2, y, 1.2), .025, 'cowlblack') for y in (.2, -.2)]; loft(m, [oval(x, .22, -.72, w, h, h, 12, 2.6) for x, w, h in ((4.3, .06, .06), (3.9, .26, .26), (2.2, .28, .3), (1.6, .1, .1))], lambda i, k: 'canopy' if i % 3 else D)
    for k in (1, -1):
        w = plan(m, k, [(.55, 1.9, -2.0, -.2, .68), (2.7, 1.75, -1.8, -.1, .56), (9.0, .55, -.95, .52, .2), (9.8, .3, -.7, .6, .1), (10.05, .05, -.45, .62, .04)], U, D, (.76, 2)); emblem(m, 'lw', w[1], (.6, .45), (-4.6, k*.42, .2), .95); nacelle(m, 4.1, k*2.75, -.15, 6.6, .62, U, D); spin = Model(); spinner(spin, 4.2, .32, .5, 'rlm70', -.15); m.p += shift(spin, y=k*2.75).p; a, b = sorted((k*3.5, k*5.4)); m.box((1.0, a, -.52), (1.08, b, -.46), D)
    plan_tail(m, [(.08, -7.0, -8.9, .46, .24), (3.4, -7.3, -8.75, .5, .14), (3.95, -7.6, -8.5, .5, .05)], U, D); upright(m, (-6.6, 0, .5), (-9.3, 0, .35), (-7.8, 0, 2.5), (-9.2, 0, 2.45), (.24, .08), U, .56); return paint(m, BLACKGREEN, 'rlm70')
def fw190(low=False):
    """The Butcher Bird: a big radial wrapped tight, a sharp step to a low glass hood, wide wheels."""
    m = Model(); U, S, D = LW44
    ring = fuse(m, [(2.35, -.02, .56, .56, .57), (1.9, -.02, .63, .63, .66), (.9, 0, .58, .62, .66), (-.2, .02, .46, .60, .6), (-1.5, .06, .38, .54, .48), (-3.3, .14, .24, .34, .32), (-5.0, .2, .12, .17, .17), (-6.0, .24, .03, .05, .05)], LW44); radial(m, ring, 2.35, .56, U, 2.55, .36, z=-.02); fleet.lines(m, ring, (1.55, .75, -1.6)); m.poly(oval(1.0, 0, -.68, .3, .02, .02, 8, 2), 'soot'); [leg(m, (.7, y, .64), (1.6, y, .62), .03, 'cowlblack') for y in (.12, -.12)]
    cockpit(m, [(.35, .1, .62), (-.05, .34, .94), (-.4, .37, 1.04), (-1.2, .33, .96), (-2.1, .18, .74), (-2.5, .1, .62)], .56, [(-2.3, .18, .62), (-3.4, .13, .48)], (-.02, -.42), U)
    for k in (1, -1):
        w = plan(m, k, [(.5, 1.15, -1.15, -.44, .42), (1.8, 1.0, -1.1, -.34, .36), (4.6, .5, -.72, -.04, .18), (5.1, .3, -.55, .01, .1), (5.25, .1, -.35, .03, .04)], U, D, (.77, 2)); emblem(m, 'lw', w[1], (.72, .45), (-2.9, k*.29, .12), .62); guns(m, k, (.95,) if low else (.95, 2.4), 1.05, -.36, .05, .5); m.box((1.0, min(k*.6, k*.64), -.05), (1.5, max(k*.6, k*.64), .15), 'soot')
    loft(m, [ring(-3.55, .012), ring(-3.95, .012)], 'rafred' if not low else 'yellownose'); plan_tail(m, [(.08, -4.55, -5.75, .32, .15), (1.6, -4.7, -5.6, .34, .1), (1.83, -4.9, -5.45, .34, .04)], U, D); upright(m, (-4.1, 0, .4), (-6.1, 0, .15), (-5.1, 0, 1.6), (-5.95, 0, 1.55), (.15, .05), U, .6)
    if low: [m.box((.1, k*.34-.03, -.72), (-.9, k*.34+.03, -.6), D) for k in (1, -1)]
    return paint(m, LW44)

# ---- the Americans over France
def p51d():
    """Bare metal, a square-tipped laminar wing, a scoop under the belly and a clear bubble."""
    m = Model(); U, S, D = METAL
    ring = fuse(m, [(2.85, -.02, .34, .35, .38), (2.2, -.02, .42, .43, .52), (.8, 0, .46, .54, .58), (-.4, 0, .45, .58, .62), (-1.8, .04, .40, .54, .62), (-3.4, .1, .28, .36, .4), (-5.2, .18, .13, .19, .2), (-6.5, .22, .03, .05, .05)], METAL, sq=2.2); fleet.lines(m, ring, (2.5, 1.2, .3, -3.0)); spinner(m, 2.85, .34, .62, 'rafred', -.02); duct(m, -.45, -2.7, 0, -.76, .3, .26, D); m.poly([(2.75, -.18, .345), (2.75, .18, .345), (.55, .3, .53), (.55, -.3, .53)], 'drab'); loft(m, [ring(2.84, .012), ring(2.4, .012)], 'rafred')
    cockpit(m, [(.6, .1, .5), (.1, .32, .86), (-.35, .37, 1.02), (-1.1, .35, 1.0), (-1.9, .22, .76), (-2.3, .1, .58)], .5, [(-2.2, .16, .58), (-3.6, .1, .42)], (.06,), 'drab')
    for k in (1, -1):
        w = plan(m, k, [(.48, 1.5, -1.3, -.56, .42), (1.4, 1.05, -1.28, -.48, .36), (5.3, .34, -.94, -.06, .18), (5.64, .18, -.85, -.02, .06)], U, D, (.76, 1)); emblem(m, 'usa', w[1], (.68, .42), (-3.4, k*.31, .12), .6); guns(m, k, (2.25, 2.45, 2.65), .84, -.4, .03, .12); pipes(m, k, 2.2, 6, .41, .16, .18); wingbands(m, w[1], .08, .42)
    bands(m, ring, -3.85, .2); plan_tail(m, [(.08, -4.75, -6.0, .32, .14), (1.95, -5.0, -5.95, .34, .08), (2.02, -5.1, -5.9, .34, .04)], U, D); upright(m, (-4.3, 0, .35), (-6.6, 0, .1), (-5.55, 0, 1.6), (-6.4, 0, 1.58), (.14, .05), U, .58); m.poly([(-2.6, 0, .55), (-4.3, 0, .35), (-4.75, 0, .72)], U); return m
def p47d():
    """The Jug: seven tons behind a great oval cowling, eight guns and a clear bubble."""
    m = Model(); U, S, D = METAL
    ring = fuse(m, [(2.95, -.12, .66, .62, .82), (2.4, -.12, .72, .68, .92), (1.4, -.06, .68, .70, .88), (0, 0, .60, .72, .82), (-1.8, .04, .50, .62, .74), (-4, .14, .30, .40, .46), (-6.2, .24, .1, .16, .18), (-7.3, .28, .03, .05, .05)], METAL); radial(m, ring, 2.95, .62, 'yellownose', 3.4, z=-.06); fleet.lines(m, ring, (2.35, 1.55, -3.6)); loft(m, [ring(2.96, .012), ring(2.5, .012)], 'yellownose'); m.box((2.98, -.34, -.98), (3.08, .34, -.76), 'hole'); m.poly([(2.4, -.3, .555), (2.4, .3, .555), (.9, .34, .72), (.9, -.34, .72)], 'drab')
    cockpit(m, [(.95, .1, .68), (.45, .36, 1.08), (0, .41, 1.22), (-.8, .38, 1.18), (-1.8, .22, .86), (-2.2, .1, .7)], .62, [(-2.1, .18, .68), (-3.8, .12, .5)], (.4,), 'drab')
    for k in (1, -1):
        w = plan(m, k, [(.6, 1.5, -1.6, -.42, .5), (2.2, 1.35, -1.55, -.32, .44), (4.6, .92, -1.15, -.08, .26), (5.8, .5, -.75, .04, .14), (6.2, .1, -.4, .08, .05)], U, D, (.75, 2)); emblem(m, 'usa', w[1], (.9, .42), (-3.7, k*.35, .16), .64); guns(m, k, (2.6, 2.8, 3.0, 3.2), 1.25, -.3, .02, .5); wingbands(m, w[0], .5, .98)
    bands(m, ring, -4.5, .22); plan_tail(m, [(.08, -5.3, -6.9, .36, .18), (2.1, -5.55, -6.8, .38, .1), (2.45, -5.9, -6.6, .38, .04)], U, D); upright(m, (-4.8, 0, .4), (-7.4, 0, .15), (-6.15, 0, 1.9), (-7.2, 0, 1.85), (.17, .06), U, .56); m.poly([(-2.6, 0, .62), (-4.8, 0, .42), (-5.3, 0, .9)], U); return m
def p38j():
    """The J: the P-38 of the Solomons in bare metal, with deep chins under its engines."""
    from pacific import p38; m = p38(); m.p = [(*q[:3], dict(drab='silver', armygrey='silver').get(q[3], q[3]), *q[4:]) if q[0] == 'p' else q for q in m.p]
    for k in (1, -1): loft(m, [oval(x, k*2.44, z, w, h, h, 14, 2.6) for x, z, w, h in ((2.6, -.36, .27, .24), (2.2, -.4, .32, .3), (1.2, -.34, .32, .3), (.4, -.2, .2, .18))], 'silver'); m.poly(oval(2.62, k*2.44, -.36, .23, .2, .2, 12, 2.6), 'hole')
    m.poly([(3.2, -.18, .13), (3.2, .18, .13), (1.5, .3, .55), (1.5, -.3, .55)], 'drab'); r = lambda x: oval(x, 0, .1, .33, .36, .36, 14, 2)
    for k in (1, -1): [loft(m, [oval(-4.4-i*.24-j, k*2.44, .09, .27, .31, .31, 14, 2) for j in (0, .24)], 'rafwhite' if i % 2 == 0 else 'kreuz') for i in range(5)]
    return m

# ---- the big ones nobody flies
def bomberwing(m, S, U, D, nat, at, body, r, late=False):
    for k in (1, -1): w = plan(m, k, S, U, D, (.76, 2)); emblem(m, nat, w[1], at, (body[0], k*body[1], body[2]), r, late)
def he111():
    """The glass-nosed Heinkel, with wings like leaves."""
    m = Model(); U, S, D = BLACKGREEN
    ring = fuse(m, [(4.6, .0, .66, .7, .7), (3.6, .02, .76, .84, .84), (1, .05, .8, .9, .9), (-3, .12, .66, .74, .74), (-6.6, .28, .36, .44, .42), (-9.4, .4, .1, .14, .14)], BLACKGREEN); glassnose(m, [(4.6, 0, .66, .7), (5.6, -.02, .62, .62), (6.4, -.06, .42, .42), (6.8, -.08, .12, .12)], U, (4.65, 5.0, 5.4, 5.9, 6.3)); leg(m, (6.6, .1, -.1), (7.4, .1, -.14), .03, 'cowlblack'); fleet.lines(m, ring, (2.6, -2.4))
    cockpit(m, [(-1.6, .2, .9), (-2.0, .36, 1.2), (-2.8, .36, 1.2), (-3.2, .2, .86)], .8, [], (-2.0,), U); loft(m, [oval(x, 0, -.95, w, h, h, 12, 2.4) for x, w, h in ((1.2, .1, .1), (.6, .42, .36), (-1.6, .42, .4), (-2.4, .2, .16))], lambda i, k: 'canopy' if i in (0, 5, 6, 11) else D)
    bomberwing(m, [(.75, 2.3, -2.2, -.35, .9), (2.6, 2.25, -2.3, -.2, .74), (6.6, 1.35, -1.95, .3, .42), (9.8, .4, -1.2, .7, .2), (11.3, -.3, -.7, .88, .05)], U, D, 'lw', (.8, .45), (-5.2, .5, .25), 1.1)
    for k in (1, -1): nose_engine(m, 4.4, k*2.75, .0, .56, 5.4, U, D, 'rlm70'); duct(m, 3.4, 2.4, k*2.75, -.66, .36, .16, D)
    plan_tail(m, [(.08, -7.0, -9.0, .5, .24), (2.4, -7.3, -9.0, .52, .14), (3.7, -7.9, -8.6, .52, .04)], U, D); upright(m, (-6.8, 0, .55), (-9.5, 0, .45), (-8.2, 0, 2.7), (-9.3, 0, 2.6), (.26, .08), U, .55); return paint(m, BLACKGREEN, 'rlm70')
def do17():
    """The Flying Pencil: a bulging glass head on a thin tail with two fins."""
    m = Model(); U, S, D = BLACKGREEN
    ring = fuse(m, [(3.6, .0, .6, .62, .74), (2.4, .02, .62, .66, .8), (.6, .06, .5, .52, .54), (-4, .2, .36, .4, .38), (-8, .34, .14, .18, .18), (-9.6, .4, .04, .05, .05)], BLACKGREEN); glassnose(m, [(3.6, 0, .6, .66), (4.5, -.04, .54, .54), (5.2, -.1, .3, .3), (5.45, -.12, .08, .08)], U, (3.65, 4.1, 4.6, 5.0)); cockpit(m, [(3.7, .3, .6), (3.2, .5, 1.1), (1.6, .5, 1.12), (1.0, .34, .8)], .55, [], (3.2, 2.6, 2.0, 1.5), U)
    bomberwing(m, [(.55, 1.8, -1.9, .3, .62), (2.6, 1.7, -1.75, .34, .54), (7.6, .5, -1.15, .5, .22), (8.8, 0, -.7, .54, .08)], U, D, 'lw', (.6, .45), (-4.6, .36, .22), .95)
    for k in (1, -1):
        nacelle(m, 3.3, k*2.6, .1, 5.2, .56, U, D); plan(m, k, [(.05, -7.4, -9.1, .5, .22), (3.0, -7.5, -9.0, .52, .14)], U, D, (.62, 0)); s = Model(); q = [(-7.4, -.2), (-7.9, 1.1), (-8.9, 1.2), (-9.4, .8), (-9.4, -.5), (-8.2, -.6)]; [s.poly([(a, h, .52+b) for a, b in q], U) for h in (.06, -.06)]; [s.poly([(a[0], .06, .52+a[1]), (b[0], .06, .52+b[1]), (b[0], -.06, .52+b[1]), (a[0], -.06, .52+a[1])], U) for a, b in zip(q, q[1:]+q[:1])]; m.p += shift(s, y=k*3.0).p
    return paint(m, BLACKGREEN, 'rlm70')
def b17():
    """The Flying Fortress in bare metal: four radials, a great fin and guns all round."""
    m = Model(); U, S, D = METAL
    ring = fuse(m, [(8.2, 0, .8, .82, .84), (6.6, .05, 1.0, 1.1, 1.1), (3, .08, 1.12, 1.22, 1.2), (-3, .12, 1.08, 1.16, 1.15), (-8, .3, .72, .82, .8), (-12, .55, .34, .44, .42), (-13.8, .62, .24, .34, .3)], METAL); fleet.lines(m, ring, (6.2, 1.5, -2.4, -6.6)); glassnose(m, [(8.2, 0, .8, .83), (8.8, -.02, .66, .68), (9.2, -.03, .36, .38), (9.32, -.03, .06, .06)], U, (8.25,)); m.box((7.2, -.42, -1.32), (8.2, .42, -.86), 'silver'); [leg(m, (8.0, y, -1.1), (8.9, y, -1.12), .04, 'cowlblack') for y in (.16, -.16)]
    cockpit(m, [(6.0, .5, 1.15), (5.4, .82, 1.72), (4.5, .84, 1.8), (3.8, .7, 1.5)], 1.05, [(3.9, .66, 1.42), (1.0, .5, 1.2)], (5.4, 4.7), 'drab'); c = lambda x, z, r, u: [(x+r*math.cos(a), r*math.sin(a), z+u) for a in (i*math.tau/14 for i in range(14))]; loft(m, [c(2.9, 1.25, .6, 0), c(2.9, 1.25, .56, .3), c(2.9, 1.25, .3, .55)], 'canopy', [c(2.9, 1.25, .3, .55)]); [leg(m, (3.0, y, 1.55), (4.1, y, 1.6), .04, 'cowlblack') for y in (.2, -.2)]; loft(m, [c(-2.6, -1.0, .5, 0), c(-2.6, -1.0, .52, -.35), c(-2.6, -1.0, .3, -.65)], 'canopy', [c(-2.6, -1.0, .3, -.65)]); [leg(m, (-13.7, y, .6), (-14.7, y, .58), .04, 'cowlblack') for y in (.12, -.12)]
    bomberwing(m, [(1.0, 3.1, -3.0, -.55, 1.1), (5.0, 2.5, -2.6, -.2, .8), (13.6, .5, -1.6, .85, .3), (15.0, .0, -1.2, .98, .14), (15.75, -.4, -.8, 1.04, .05)], U, D, 'usa', (.6, .45), (-6.4, .92, .3), 1.3)
    for k in (1, -1): [nacelle(m, x, k*y, z, 4.6, .74, U, D) for x, y, z in ((4.6, 3.4, -.3), (4.0, 7.0, .1))]; m.box((-5.6, min(k*.92, k*1.06), .1), (-4.6, max(k*.92, k*1.06), .8), 'canopy')
    plan_tail(m, [(.1, -9.2, -12.6, .6, .4), (5.2, -10.2, -12.2, .66, .2), (6.5, -11.0, -11.8, .66, .05)], U, D); upright(m, (-9.4, 0, .9), (-14.0, 0, .7), (-12.3, 0, 5.0), (-14.0, 0, 4.9), (.4, .12), U, .66); m.poly([(-4.4, 0, 1.2), (-9.4, 0, .9), (-10.6, 0, 2.6)], U); return m
def c47():
    """The Dakota, with invasion stripes and a door for paratroopers."""
    m = Model(); U, S, D = 'drab', 'drab', 'armygrey'; ring = fuse(m, [(6.4, -.1, .1, .1, .12), (6.1, -.06, .55, .5, .55), (4.8, 0, 1.0, .95, 1.0), (3, .05, 1.2, 1.25, 1.2), (-3, .1, 1.2, 1.25, 1.2), (-7, .35, .8, .9, .85), (-11, .7, .3, .4, .38), (-13, .85, .08, .1, .1)], (U, S, D)); fleet.lines(m, ring, (3.2, -2.5)); cockpit(m, [(5.2, .4, .86), (4.6, .8, 1.36), (3.7, .86, 1.44), (3.2, .7, 1.24)], .78, [], (4.6, 3.9), U); [m.box((3-i*1.15, s*1.2-.03, .25), (3.45-i*1.15, s*1.2+.03, .6), 'canopy') for i in range(7) for s in (1, -1)]; m.box((-5.4, -1.12, -.6), (-3.9, -1.0, .8), 'hole')
    bomberwing(m, [(1.0, 2.8, -2.0, -.75, .9), (4.2, 2.6, -1.9, -.7, .76), (13.0, -.4, -1.9, .55, .26), (14.5, -1.1, -1.8, .7, .05)], U, D, 'usa', (.55, .5), (-6.2, .92, .35), 1.15)
    for k in (1, -1): nacelle(m, 4.6, k*2.85, -.5, 5.2, .72, U, D); w = plan(m, k, [(4.21, 2.6, -1.9, -.7, .77), (13.0, -.4, -1.9, .55, .27)], U, D, (.76, 0)); wingbands(m, w[0], .08, .36)
    bands(m, ring, -7.2, .5); plan_tail(m, [(.1, -9.6, -12.4, .85, .3), (3.4, -10.4, -12.2, .9, .16), (4.2, -11.2, -12.0, .9, .05)], U, D); upright(m, (-8.8, 0, 1.1), (-13.2, 0, .9), (-11.6, 0, 4.0), (-13.0, 0, 3.9), (.34, .1), U, .62); return m
def ju52():
    """Auntie Ju: three engines and a skin like corrugated iron."""
    m = Model(); U, S, D = BLACKGREEN; ring = fuse(m, [(5.6, -.05, .66, .66, .7), (4.4, 0, .85, .95, .95), (1, .05, .9, 1.05, 1.05), (-4, .15, .8, .9, .9), (-9, .5, .34, .42, .4), (-11, .65, .08, .1, .1)], BLACKGREEN, sq=3.2); radial(m, ring, 5.6, .66, U, 6.1); [loft(m, [ring(x, .012), ring(x-.04, .012)], 'seam') for x in np.arange(4, -8, -.7)]; cockpit(m, [(4.6, .4, .95), (4.1, .66, 1.42), (3.2, .68, 1.46), (2.8, .5, 1.1)], .9, [], (4.1, 3.6), U); [m.box((2-i*1.1, s*.92-.03, .2), (2.5-i*1.1, s*.92+.03, .6), 'canopy') for i in range(6) for s in (1, -1)]
    bomberwing(m, [(.8, 2.4, -2.2, -.6, 1.0), (3.6, 2.0, -2.0, -.4, .8), (12.6, .2, -1.4, .75, .34), (14.6, -.3, -1.2, 1.0, .1)], U, D, 'lw', (.6, .45), (-5.6, .66, .4), 1.2); [nacelle(m, 3.9, k*3.2, -.2, 4.4, .66, U, D) for k in (1, -1)]; [(leg(m, (1.4, k*1.0, -.6), (1.2, k*2.0, -2.0), .1, 'store'), wheel(m, 1.2, k*2.1, -1.9, .55, .3)) for k in (1, -1)]
    plan_tail(m, [(.1, -8.6, -10.8, .7, .26), (4.4, -8.9, -10.5, .74, .14)], U, D); upright(m, (-8.2, 0, .8), (-11.2, 0, .7), (-9.4, 0, 3.0), (-11.0, 0, 2.9), (.3, .1), U, .5); return paint(m, BLACKGREEN, 'rlm70')

def prop4(n=4):
    m = Model()
    for i in range(n): c, s = math.cos(i*math.tau/n), math.sin(i*math.tau/n); q = lambda r, w: (0, r*c-w*s, r*s+w*c); m.poly([q(.06, -.035), q(.45, -.09), q(.94, -.075), q(.94, .075), q(.45, .09), q(.06, .035)], 'propel'); m.poly([q(.94, -.075), q(1, -.05), q(1, .05), q(.94, .075)], 'lineyellow')
    return m

# ---- England and Normandy
def cottage():
    """Brick below, a tiled roof with a chimney at each end, a lean-to and a garden wall."""
    m = Model(); m.box((-5.5, -3.6, 0), (5.5, 3.6, 4.6), 'chalkwall', 'win'); gable(m, 5.5, 3.6, 4.6, 3.4, 'brickred', wall='chalkwall', over=.45); [m.box((s*4.9-.55, -.55, 6), (s*4.9+.55, .55, 9.4), 'brickred', 'brick') for s in (1, -1)]; m.box((5.5, -2.6, 0), (8.4, 2.2, 2.5), 'brickred', 'brick'); m.poly([(5.4, -2.9, 3.6), (8.8, -2.9, 2.4), (8.8, 2.5, 2.4), (5.4, 2.5, 3.6)], 'slate', 'tiles'); m.box((-.7, 3.6, 0), (.7, 4.3, 2.4), 'oakbeam', 'door'); [m.box((-8, y, 0), (8, y+.3, 1), 'flint', 'bags') for y in (8.4,)]; return m
def terrace():
    """A street of brick houses with bay windows, a chimney stack over each party wall."""
    m = Model(); m.box((-15, -4.2, 0), (15, 4.2, 6.4), 'brickred', 'win'); gable(m, 15, 4.2, 6.4, 3, 'slate', wall='brickred', over=.3); [m.box((x-.9, -.5, 7.6), (x+.9, .5, 11), 'brickred', 'brick') for x in (-15+.9, -5, 5, 15-.9)]; [m.box((x-1.5, 4.2, 0), (x+1.5, 5.2, 3), 'chalkwall', 'win') for x in (-12, -7.5, -2.5, 2.5, 7.5, 12)]; [m.box((x-2.2, -8, 0), (x+2.2, -4.2, 3.4), 'brickred', 'brick', 'slate') for x in (-10, 0, 10)]; return m
def church():
    """Flint walls, a long nave under slate and a square tower with a spire: what pilots steered by."""
    m = Model(); m.box((-13, -4.4, 0), (9, 4.4, 7), 'flint', 'win'); gable(m, 13, 4.4, 7, 5, 'slate', wall='flint', over=.3); m.box((9, -3.4, 0), (15.8, 3.4, 16), 'flint', 'bags'); prism(m, [(9, -3.4), (15.8, -3.4), (15.8, 3.4), (9, 3.4)], [(12.3, -.1), (12.5, -.1), (12.5, .1), (12.3, .1)], 16, 32, 'slate', 'tiles'); [m.box((x, s*3.45-.1, 11.4), (x+1.4, s*3.45+.1, 14.4), 'black') for x in (11.7,) for s in (1, -1)]; [m.box((x-.5, s*4.4-.5, 0), (x+.5, s*4.4+.5, 5), 'flint', 'bags') for x in (-9, -4, 1, 6) for s in (1, -1)]; m.box((-5, 4.4, 0), (-2, 7.4, 3.6), 'flint', 'bags', 'slate'); return m
def barn():
    """Black boards under a great roof, with ricks beside it."""
    m = Model(); m.box((-10, -5, 0), (10, 5, 4), 'oakbeam', 'board'); gable(m, 10, 5, 4, 5.4, 'thatchgold', 'tiles', .8, 'oakbeam'); m.box((-2, 5, 0), (2, 6.2, 5), 'oakbeam', 'door'); [(cyl(m, (x, 12, 0), (x, 12, 3.2), 2.6, 'thatchgold', None, 9, 2.9), cyl(m, (x, 12, 3.2), (x, 12, 6), 3.1, 'thatchgold', None, 9, .2)) for x in (-5, 3)]; return m
def elm():
    """The tall layered elm that stood along every lane then."""
    m = Model(); cyl(m, (0, 0, 0), (0, 0, 9), .4, 'bark', n=5, r2=.2); crown(m, (0, 0, 7), 2.6, 'leaf', 1); crown(m, (.7, .4, 11), 3.4, 'leaf', .9); crown(m, (-.6, -.3, 15.2), 2.6, 'leaf2', 1); return m
def poplar():
    m = Model(); cyl(m, (0, 0, 0), (0, 0, 4), .22, 'bark', n=5, r2=.16); crown(m, (0, 0, 6.6), 1.5, 'leaf2', 2.6, 6); return crown(m, (0, 0, 12.4), 1.1, 'leaf2', 2.8, 6)
def mast(m, x, y, h, w, mat):
    """A square lattice tower with three platforms."""
    q = lambda z, a, b: (x+a*w*(1-z/h*.86), y+b*w*(1-z/h*.86), z); n = 9; C = ((-1, -1), (1, -1), (1, 1), (-1, 1))
    for i in range(n):
        a, b = h*i/n, h*(i+1)/n
        for j in range(4): c, d = C[j], C[(j+1) % 4]; cyl(m, q(a, *c), q(b, *c), .28, mat, n=4); cyl(m, q(a, *c), q(b, *d), .14, mat, n=4); cyl(m, q(a, *d), q(b, *c), .14, mat, n=4); cyl(m, q(b, *c), q(b, *d), .14, mat, n=4)
    for z in (h*.33, h*.63, h*.94): m.box((x-9, y-1.2, z), (x+9, y+1.2, z+.6), mat)
def chainhome():
    """A Chain Home station: tall steel masts for the beam, wooden towers for the echo, and a hut that listens."""
    m = Model(); [mast(m, x, -40, 107, 7, 'grauer') for x in (-55, 0, 55)]; [mast(m, x, 60, 73, 5, 'oakbeam') for x in (-28, 28)]; m.box((-9, 14, 0), (9, 24, 3.6), 'brickred', 'brick', 'conc'); m.box((-11, 12, 0), (11, 26, 1.8), 'olive', 'bags'); [cyl(m, (-55+55*i, -40, z), (55*i, -40, z), .07, 'cowlblack', n=4) for i in (0, 1) for z in (60, 74, 88)]; [prism(m, rect(x-4, x+4, 3), rect(x-3, x+3, 2), 0, 2.6, 'olive', 'camo') for x in (-30, 34)]; return m
def balloon():
    """A barrage balloon at the end of its wire, seen from London to the ports."""
    m = Model(); z = 420; loft(m, [oval(x, 0, z, r, r, r, 12, 2) for x, r in ((9.5, .3), (8, 2.4), (4, 3.8), (-1, 3.6), (-6, 2.2), (-9, .4))], 'ballsilver', [oval(-9, 0, z, .4, .4, .4, 12, 2)]); [loft(m, [oval(x, y, z+h, r, r, r, 8, 2) for x, r in ((-4.5, .3), (-6.5, 1.3), (-10, 1.4), (-11.5, .3))], 'ballsilver') for y, h in ((2.6, -.6), (-2.6, -.6), (0, 2.8))]; cyl(m, (0, 0, 0), (2, 0, z-3), .06, 'cowlblack', n=4); m.box((-2.6, -1.1, .5), (2.6, 1.1, 1.8), 'olive', 'panel'); return m
def flak88():
    """The eighty-eight, or the 3.7-inch: a long gun in a ring of sandbags."""
    m = Model(); a = [i*math.tau/14 for i in range(15)]; [prism(m, [(4.2*math.cos(p), 4.2*math.sin(p)), (4.2*math.cos(q), 4.2*math.sin(q)), (5.2*math.cos(q), 5.2*math.sin(q)), (5.2*math.cos(p), 5.2*math.sin(p))], [(4.3*math.cos(p), 4.3*math.sin(p)), (4.3*math.cos(q), 4.3*math.sin(q)), (4.9*math.cos(q), 4.9*math.sin(q)), (4.9*math.cos(p), 4.9*math.sin(p))], 0, 1.3, 'thatchgold', 'bags') for i, (p, q) in enumerate(zip(a, a[1:])) if i != 7]
    m.box((-2.6, -.25, .2), (2.6, .25, .5), 'grauer'); m.box((-.25, -2.6, .2), (.25, 2.6, .5), 'grauer'); cyl(m, (0, 0, .4), (0, 0, 1.7), .4, 'grauer', n=8); cyl(m, (-1, 0, 1.4), (3.0, 0, 4.9), .13, 'grauer', n=7, r2=.09); cyl(m, (-1.3, 0, 1.15), (.4, 0, 2.6), .24, 'grauer', n=7); m.poly([(.7, -.9, 1), (.7, .9, 1), (.2, .9, 2.8), (.2, -.9, 2.8)], 'grauer', 'panel'); [m.box((-3.2+i*.5, 2.2, 0), (-2.8+i*.5, 3.3, .5), 'oakbeam', 'board') for i in range(3)]; return m
def sherman():
    m = Model(); M = 'olive'; tracks(m, -2.9, 2.9, 1.1, .5, 1.05, 6, M); prism(m, [(-2.9, -1.3), (2.3, -1.3), (2.3, 1.3), (-2.9, 1.3)], [(-2.7, -1.25), (1.5, -1.25), (1.5, 1.25), (-2.7, 1.25)], .9, 1.9, M, 'panel'); m.box((-2.8, -.8, .45), (2.8, .8, .95), M); cyl(m, (.1, 0, 1.9), (.1, 0, 2.7), 1.05, M, 'panel', 12, .85); m.box((-1.6, -.6, 2.0), (-.6, .6, 2.55), M); cyl(m, (1, 0, 2.32), (3.4, 0, 2.4), .09, M, n=7); m.box((.95, -.4, 2.05), (1.2, .4, 2.6), M); cyl(m, (-.2, .4, 2.7), (-.2, .4, 2.85), .3, M, n=8); [rings(m, (-.6, s*1.29, 1.45), (1, 0, 0), (0, 0, 1), .34, ((1, 'rafwhite'),)) for s in (1, -1)]; return m
def panzer(M='dunkelgelb'):
    """The Panzer IV: small wheels, a box on a box."""
    m = Model(); tracks(m, -2.9, 2.9, 1.2, .42, 1.0, 8, M); m.box((-2.9, -1.0, .4), (2.8, 1.0, 1.1), M, 'panel'); prism(m, [(-2.7, -1.4), (1.6, -1.4), (1.6, 1.4), (-2.7, 1.4)], [(-2.6, -1.4), (1.5, -1.4), (1.5, 1.4), (-2.6, 1.4)], 1.1, 1.75, M, 'panel'); prism(m, [(-1.6, -.9), (.9, -1.0), (1.3, 0), (.9, 1.0), (-1.6, .9)], [(-1.4, -.75), (.7, -.8), (1.0, 0), (.7, .8), (-1.4, .75)], 1.75, 2.45, M, 'panel'); cyl(m, (1, 0, 2.1), (3.9, 0, 2.15), .08, M, n=7); cyl(m, (3.75, 0, 2.15), (4.05, 0, 2.15), .14, M, n=7); cyl(m, (-1.0, 0, 2.45), (-1.0, 0, 2.72), .32, M, n=8); [cross(m, (-1.4, s*1.42, 1.42), (1, 0, 0), (0, 0, 1), .24) for s in (1, -1)]; return m
def lorry(M, C):
    m = Model(); m.box((-3, -1.05, .8), (.6, 1.05, 1.1), M); m.box((.7, -1, .8), (1.7, 1, 2.2), M, 'panel'); m.box((1.7, -.7, .8), (3.0, .7, 1.6), M, 'panel'); m.box((1.2, -.85, 1.65), (1.74, .85, 2.1), 'glass'); prism(m, rect(-3, .5, 1.05), rect(-2.9, .4, .8), 1.1, 2.7, C, 'cloth'); [disc_wheel(m, x, s*.9, .46) for x in (-2.2, -1.2, 2.2) for s in (1, -1)]; return m
def kahn():
    """A Rhine barge with a ramp cut in its bow and an army under canvas: what the invasion of England was to come in."""
    m = Model(); o = [(-24, -3.2), (18, -3.2), (24, -1.6), (24, 1.6), (18, 3.2), (-24, 3.2)]; prism(m, [(x*.98, y*.9) for x, y in o], o, 0, 2.2, 'cowlblack', 'plate'); prism(m, o, o, 2.2, 2.7, 'merchant', 'plate'); m.box((-16, -2.4, 2.7), (15, 2.4, 3.5), 'oakbeam', 'board'); m.box((-22, -2.2, 2.7), (-17.4, 2.2, 5), 'merchant', 'ports'); cyl(m, (-16.6, 0, 3), (-16.6, 0, 8), .14, 'oakbeam', n=5); [m.box((-12+i*6, -1.6, 3.5), (-8+i*6, 1.6, 5), 'grauer', 'cloth') for i in range(4)]; return m
def lct():
    """A tank landing craft with its ramp up."""
    m = Model(); M = 'usnavy'; o = [(-28, -4.6), (24, -4.6), (28, -3.8), (28, 3.8), (24, 4.6), (-28, 4.6)]; prism(m, o, o, 0, 1.4, M, 'plate', 'conc'); [m.box((-14, min(s*3.8, s*4.6), 1.4), (25, max(s*3.8, s*4.6), 3.6), M, 'plate') for s in (1, -1)]; m.poly([(27, -3.8, 1.2), (27, 3.8, 1.2), (30, 3.8, 5), (30, -3.8, 5)], M, 'plate'); m.box((-26, -3.4, 1.4), (-16, 3.4, 4.8), M, 'ports'); m.box((-23, -1.8, 4.8), (-18.5, 1.8, 7), M, 'bridge'); s = sherman(); [m.p.extend((q[0], np.array(q[1])+[x, 0, 1.4], *q[2:]) for q in s.p if q[0] == 'p') for x in (-6, 4, 14)]; cyl(m, (-22, 0, 7), (-22, 0, 11), .1, M, n=4); return m
def nissen():
    """A Nissen hut."""
    m = Model(); a = [math.pi*i/8 for i in range(9)]; q = lambda x, t: (x, 2.6*math.cos(t), 2.7*math.sin(t)); [m.poly([q(-6, t), q(6, t), q(6, u), q(-6, u)], 'olive', 'rib') for t, u in zip(a, a[1:])]; [m.poly([q(x, t) for t in a], 'brickred', 'brick') for x in (-6, 6)]; m.box((-6.05, -.5, 0), (-5.95, .5, 2), 'oakbeam'); return m
def watch():
    """The watch office of a fighter field: two white floors with a balcony."""
    m = Model(); m.box((-5, -4, 0), (5, 4, 7), 'chalkwall', 'win', 'conc'); m.box((-5.8, -4.8, 3.4), (5.8, 4.8, 3.6), 'conc'); [m.box((-5.8, s*4.8-.04, 3.6), (5.8, s*4.8+.04, 4.5), 'grauer', 'rib') for s in (1, -1)]; m.box((-2, -2, 7), (2, 2, 9.4), 'glass', 'panes', 'conc'); cyl(m, (4, 3, 7), (4, 3, 13), .07, 'oakbeam', n=4); m.box((3.95, 3, 11.6), (4.05, 5.2, 12.8), 'rafred'); return m
def rocket(): m = Model(); c = lambda x, r: oval(x, 0, 0, r, r, r, 8, 2); loft(m, [c(.95, .02), c(.85, .075), c(.5, .08), c(.46, .045), c(-.8, .045)], 'store', [c(.95, .02)]); [m.box((-.8, -a*.17-.012, -b*.17-.012), (-.55, a*.17+.012, b*.17+.012), 'store') for a, b in ((1, 0), (0, 1))]; return m
MODELS = dict(s9w=rocket, spitfire1=lambda: spitfire(RAF40), spitfire9=lambda: spitfire(RAF44, True), hurricane=hurricane, blenheim=blenheim, typhoon=typhoon, mosquito=mosquito, bf109e=lambda: bf109(LW40), bf109g=lambda: bf109(LW44, True), bf110=bf110, ju87=ju87, brakeju=brakeju, ju88=ju88, fw190a=fw190, fw190f=lambda: fw190(True), p51d=p51d, p47d=p47d, p38j=p38j, he111=he111, do17=do17, b17=b17, c47=c47, ju52=ju52, prop4=prop4, prop5=lambda: prop4(5),
    gearspit=lambda: mains(1.05, .85, .32, (.7, -.55), -5.0, 'skyduck', w=.18), gearhurri=lambda: mains(1.1, 1.15, .36, (1.55, -.5), -5.4, 'skyduck', w=.2), gear109=lambda: mains(1.05, 1.0, .32, (.45, -.5), -4.7, 'rlm65', w=.17), gear190=lambda: mains(1.15, 1.75, .36, (1.85, -.4), -4.9, 'rlm76', w=.2), gear51=lambda: mains(1.05, 1.75, .34, (1.85, -.5), -5.0, 'silver', w=.22), gear47=lambda: mains(1.3, 2.2, .42, (2.4, -.4), -6.0, 'silver', w=.26), geartyph=lambda: mains(1.15, 2.1, .42, (2.2, -.5), -5.5, 'medsea', w=.24), gearju87=gearju,
    gearblen=lambda: legs2(1.7, 2.3, .46, -.4, -7.2, .1, 'skyduck'), gearmoss=lambda: legs2(1.9, 2.45, .5, -.3, -7.0, .2, 'medsea'), gear110=lambda: legs2(1.5, 2.2, .44, -.4, -6.7, .15, 'rlm65'), gearju88=lambda: legs2(1.9, 2.75, .56, -.6, -8.0, .2, 'rlm65', .3),
    cottage=cottage, terrace=terrace, church=church, barn=barn, elm=elm, poplar=poplar, chainhome=chainhome, balloon=balloon, flak88=flak88, sherman=sherman, panzer=panzer, lorry=lambda: lorry('olive', 'olive'), opel=lambda: lorry('grauer', 'grauer'), kahn=kahn, lct=lct, nissen=nissen, watch=watch)

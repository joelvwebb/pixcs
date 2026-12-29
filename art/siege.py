"""The aircraft over Malta in 1942 that were not in the game yet, drawn after photographs of the ones in Washington, Trento, Vigna di Valle, Dayton and Yeovilton. Metres, nose along +x, +y is the right wing."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, wheel, leg
from red import cockpit
import fleet, channel
from pacific import fuse, radial, guns, upright, mains, stand, tailwheel, nacelle, shift
from channel import plan, plan_tail, spinner, pipes, duct, rings, emblem, finflash, legs2, paint
from ground import cyl
add_ramps(maltablue=ramp('16202c', '30445a', '50687e', '8298a8'), azure=ramp('2c4a62', '5c86a4', '8cb2c8', 'c0dae4'), midstone=ramp('3a2c18', '7a6238', 'a68c58', 'd0bc8c'), nocciola=ramp('4a3420', '94744a', 'c0a070', 'e4cca0'), segno=ramp('4a3420', '94744a', 'c0a070', 'e4cca0'), oliva=ramp('10180e', '26361c', '40542e', '6c7e50'), grigio=ramp('2e383c', '66747a', '949fa4', 'c4ccce'), eightsea=ramp('18222a', '36454e', '586a72', '8a9aa0'))
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
BLUE = ('maltablue', 'maltablue', 'azure'); COAST = ('darkearth', 'darkearth', 'azure'); FAA = ('eightsea', 'eightsea', 'skyduck'); TROP = ('rlm79', 'rlm78', 'rlm78'); SABBIA = ('nocciola', 'nocciola', 'grigio'); add_ramps(rlm79=ramp('4a3018', '8e6c3c', 'ba965c', 'dcc090'), rlm78=ramp('2c4a5c', '5e8ca4', '8eb6c8', 'c0dce4'))
def fasci(m, p, u, v, r, back='rafwhite'):
    """Three bundles of rods in a ring, on both faces."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); rings(m, p, u, v, r, ((1, 'kreuz'), (.88, back))); n = np.cross(u, v); n /= np.linalg.norm(n)
    for h in (.05, -.05): [m.poly([p+u*r*(x+a)+v*r*b+n*h for a, b in ((-.07, -.62), (.07, -.62), (.07, .62), (-.07, .62))], 'kreuz') for x in (-.36, 0, .36)]; [m.poly([p+u*r*(x+a)+v*r*b+n*h for a, b in ((.07, .2), (.2, .2), (.2, .5), (.07, .5))], 'kreuz') for x in (-.36, 0, .36)]
def savoy(m, x0, x1, z0, z1, w=.09):
    """The white cross of Savoy over the fin, with its little shield. The corners are at the fin's own width."""
    a, b, c = (x0+x1)/2, (z0+z1)/2, .24
    for s in (1, -1): [m.poly([(x, s*(w+.012), z) for x, z in q], 'rafwhite') for q in (((x0, b-c/2), (x1, b-c/2), (x1, b+c/2), (x0, b+c/2)), ((a-c/2, z0), (a+c/2, z0), (a+c/2, z1), (a-c/2, z1)))]; [m.poly([(a+d*q, s*(w+.02), b+e*q) for d, e in ((-1, 1), (1, 1), (1, -.4), (0, -1.2), (-1, -.4))], k) for q, k in ((.12, 'rafblue'), (.085, 'rafred'))]
def rods(m, P, r=.03, mat='eightsea'): [leg(m, a, b, r, mat) for a, b in P]
def spit5():
    """The Spitfire VC that flew in from the carriers: desert paint gone over with blue, a big sand filter under its chin and a cannon in each wing."""
    m = channel.spitfire(BLUE); m.p = [q if q[3] != 'skyduck' else (*q[:3], 'maltablue', *q[4:]) for q in m.p]; loft(m, [oval(x, 0, z, w, h, h, 14, 2.6) for x, z, w, h in ((2.3, -.42, .14, .1), (2.15, -.5, .27, .24), (1.5, -.58, .3, .28), (.8, -.55, .22, .18), (.35, -.5, .08, .06))], 'azure', [oval(.35, 0, -.5, .08, .06, .06, 14, 2.6)]); m.poly(oval(2.31, 0, -.42, .14, .1, .1, 14, 2.6), 'hole')
    for k in (1, -1): guns(m, k, (2.05,), 1.1, -.4, 0, .62); loft(m, [oval(x, k*2.35, -.2, .12, h, .04, 10, 2) for x, h in ((.5, .02), (.2, .1), (-.4, .1), (-.8, .02))], 'maltablue')
    return m
def beau():
    """The Beaufighter: two big Hercules engines stick out further than its short nose, four cannon under the pilot and a glass blister for the observer halfway back."""
    m = Model(); U, S, D = COAST
    ring = fuse(m, [(3.55, -.06, .16, .16, .2), (3.4, -.05, .34, .34, .42), (2.8, 0, .5, .52, .66), (1.6, .04, .58, .68, .82), (-.4, .08, .58, .74, .84), (-3, .16, .48, .6, .62), (-6, .28, .26, .34, .32), (-8.4, .38, .08, .12, .1)], COAST, sq=2.25); fleet.lines(m, ring, (2.6, .6, -1.5, -4.2)); [m.box((2.7, y-.05, -.72), (3.35, y+.05, -.58), 'hole') for y in (.14, -.14, .36, -.36)]
    cockpit(m, [(2.75, .16, .5), (2.35, .42, .86), (1.9, .5, 1.12), (1.1, .48, 1.14), (.5, .34, .86)], .52, [(.6, .34, .82), (-1.4, .3, .8)], (2.3, 1.85, 1.3), U); cockpit(m, [(-1.9, .16, .74), (-2.2, .34, 1.0), (-2.7, .37, 1.1), (-3.2, .3, .98), (-3.6, .14, .66)], .6, [], (-2.4, -2.95), U); leg(m, (-3.1, 0, .98), (-4.0, 0, 1.1), .028, 'cowlblack'); leg(m, (0, 0, .85), (-.1, 0, 1.5), .024, 'store')
    for k in (1, -1):
        w = plan(m, k, [(.55, 1.75, -1.75, -.1, .6), (2.4, 1.7, -1.6, -.08, .54), (7.4, .55, -1.0, .42, .24), (8.4, .2, -.75, .5, .13), (8.8, -.15, -.5, .52, .04)], U, D, (.76, 2)); emblem(m, 'raf', w[1], (.68, .45), (-4.4, k*.4, .2), .82); nacelle(m, 3.65, k*2.55, .0, 5.9, .66, U, D); duct(m, 2.6, 1.7, k*2.55, .66, .14, .1, U); [leg(m, (2.5, k*2.55+s*.62, -.3), (1.3, k*2.55+s*.68, -.36), .07, 'soot') for s in (1,)]
        [w[1].patch(m, a, a+.014, .0, .05, 'rafred', lift=.03) for a in ((.3, .35, .4, .45) if k > 0 else (.3, .35))]; plan(m, k, [(.08, -6.6, -8.3, .46, .2), (2.5, -6.9, -8.15, .98, .12), (3.0, -7.3, -7.95, 1.08, .04)], U, D, (.58, 1))
    upright(m, (-5.5, 0, .55), (-8.6, 0, .4), (-7.2, 0, 2.35), (-8.4, 0, 2.25), (.2, .07), U, .58); finflash(m, -7.3, 1.35); return paint(m, COAST)
def swordfish():
    """The Stringbag: two square-cut wings with a forest of struts and wires, a slow radial with a brass-coloured ring, three open seats and wheels that stay down."""
    m = Model(); U, S, D = FAA
    ring = fuse(m, [(2.9, 0, .46, .46, .46), (2.0, 0, .5, .52, .54), (.8, .03, .5, .62, .6), (-1.0, .08, .46, .66, .58), (-3.0, .14, .36, .5, .44), (-5.2, .22, .2, .28, .24), (-6.9, .3, .05, .09, .07)], FAA, sq=2.5); fleet.lines(m, ring, (1.9, .7)); [loft(m, [ring(x, .01), ring(x-.03, .01)], 'seam') for x in (-2.4, -3.2, -4.0, -4.8, -5.6)]
    c = lambda a, r: oval(a, 0, 0, r, r, r, 20, 2); loft(m, [c(3.35, .6), c(3.2, .68), c(2.75, .68), c(2.62, .62)], 'silver'); loft(m, [c(3.35, .6), c(3.3, .55), c(2.62, .56)], 'soot'); [leg(m, (2.95, math.cos(a)*.18, math.sin(a)*.18), (2.95, math.cos(a)*.56, math.sin(a)*.56), .075, 'store') for a in (i*math.tau/9+.2 for i in range(9))]; loft(m, [c(2.95, .22), c(3.3, .16), c(3.65, .09), c(3.75, .02)], 'gulldk')
    for x, l, z in ((.35, .8, .72), (-1.35, 1.9, .7)): o = [(x+l*.5*math.cos(a), .34*math.sin(a), z) for a in (i*math.tau/14 for i in range(14))]; m.poly(o, 'hole'); [leg(m, o[i], o[(i+1) % 14], .045, 'store') for i in range(14)]
    [m.poly([(.78, y0, .66), (.78, y1, .66), (.62, y1*.8, .98), (.62, y0*.8, .98)], 'canopy') for y0, y1 in ((-.3, 0), (0, .3))]; leg(m, (-2.0, 0, .8), (-2.9, 0, 1.15), .03, 'cowlblack'); cyl(m, (2.0, .56, .1), (.4, .62, .12), .09, 'soot')
    LO, UP = -.62, 1.62
    for k in (1, -1):
        a = plan(m, k, [(.44, .85, -.85, LO, .24), (5.9, .85, -.85, LO+.2, .22), (6.45, .55, -.7, LO+.22, .1), (6.65, .15, -.45, LO+.23, .03)], U, D, (.78, 0)); b = plan(m, k, [(.0, 1.05, -.65, UP, .24), (6.2, 1.05, -.65, UP+.2, .22), (6.75, .75, -.5, UP+.22, .1), (6.93, .35, -.25, UP+.23, .03)], U, D, (.78, 0)); rings(m, b[0].at(.72, .45, 1, .03), X, Y, .72, channel.B0); rings(m, a[0].at(.72, .45, -1, .03), X, Y, .6, channel.A0); rings(m, (-2.7, k*.41, .16), X, Z, .46, channel.A1)
        for y in (1.9, 5.3): zl, zu = LO+.1+y*.034, UP-.1+y*.032; rods(m, [((.55, k*y, zl), (.75, k*y, zu)), ((-.55, k*y, zl), (-.35, k*y, zu))], .045); rods(m, [((.55, k*y, zl), (-.35, k*y, zu)), ((-.55, k*y, zl), (.75, k*y, zu))], .01, 'cowlblack')
        rods(m, [((.8, k*.35, .6), (.75, k*.75, UP-.1)), ((-.3, k*.35, .7), (-.35, k*.75, UP-.1)), ((.8, k*.35, .6), (-.35, k*.75, UP-.1))], .04); rods(m, [((.55, k*1.9, LO+.2), (.75, k*5.3, UP+.05)), ((.75, k*1.9, UP-.05), (.55, k*5.3, LO+.3)), ((.6, k*.45, LO+.1), (.75, k*1.9, UP-.05)), ((-.55, k*1.9, LO+.2), (-.35, k*5.3, UP+.05)), ((-.35, k*1.9, UP-.05), (-.55, k*5.3, LO+.3))], .01, 'cowlblack')
        z = stand(1.35)+.44; rods(m, [((1.1, k*.42, -.4), (1.35, k*1.45, z+.1)), ((-.35, k*.42, -.5), (1.25, k*1.42, z)), ((1.35, k*1.45, z), (.75, k*1.75, LO))], .055); wheel(m, 1.35, k*1.55, z, .44, .22); rods(m, [((-5.6, k*.1, .02), (-5.75, k*1.4, .36))], .03)
    plan_tail(m, [(.06, -5.1, -6.7, .4, .1), (1.9, -5.3, -6.7, .4, .08), (2.25, -5.7, -6.5, .4, .03)], U, D); upright(m, (-5.0, 0, .45), (-7.2, 0, .1), (-5.9, 0, 1.75), (-7.0, 0, 1.68), (.1, .04), U, .5); finflash(m, -5.95, 1.1); tailwheel(m, -5.9, .1, .18); return paint(m, FAA, 'oceangrey')
def bf109f():
    """The F-4 of the desert: the cleanest of them all, round wing tips, sand above and sky below, a white band behind the pilot."""
    return channel.bf109(TROP, 3)
def spots(m, base, blot, size, f): return fleet.speckle(m, base, (blot, base), size, f)
def mc202():
    """The Folgore: a German engine in an Italian airframe. A hump behind the pilot, a radiator bath under the seat, small green clouds on sand, and one wing a little longer than the other."""
    m = Model(); U, S, D = SABBIA
    ring = fuse(m, [(3.05, -.06, .29, .29, .31), (2.4, -.04, .37, .38, .48), (1.2, 0, .41, .47, .56), (0, .03, .42, .58, .58), (-1.2, .08, .38, .62, .5), (-3.0, .16, .26, .38, .34), (-4.8, .24, .11, .17, .16), (-5.75, .28, .03, .05, .05)], SABBIA, sq=2.2); fleet.lines(m, ring, (2.55, .9, -1.6)); spinner(m, 3.05, .29, .62, 'rafwhite', -.06); [leg(m, (1.3, y, .5), (2.4, y, .42), .03, 'cowlblack') for y in (.12, -.12)]; duct(m, 2.5, 1.6, 0, -.52, .17, .13, D); duct(m, 2.35, 1.0, -.46, .02, .12, .12, U)
    cockpit(m, [(.45, .12, .56), (.05, .32, .92), (-.3, .35, 1.04), (-.95, .33, 1.04), (-1.15, .3, .98)], .54, [(-1.05, .32, .82), (-2.2, .24, .66), (-3.6, .15, .44)], (.02, -.38), U); leg(m, (-1.5, 0, .8), (-1.65, 0, 1.45), .022, 'store'); duct(m, .35, -1.15, 0, -.68, .36, .2, D)
    for k in (1, -1):
        t = 5.4 if k < 0 else 5.2; w = plan(m, k, [(.44, 1.15, -1.3, -.44, .42), (1.7, 1.05, -1.2, -.36, .36), (t-.8, .5, -.72, -.06, .18), (t-.25, .28, -.52, .0, .09), (t, .02, -.28, .02, .03)], U, D, (.76, 2)); pipes(m, k, 2.3, 6, .37, .06, .19); fasci(m, w[1].at(.68, .45, 1, .03), Y, X, .48, 'segno'); fasci(m, w[1].at(.68, .45, -1, .03), Y, X, .48); guns(m, k, (2.55,), .95, -.24, 0, .25)
    plan_tail(m, [(.08, -4.15, -5.35, .4, .13), (1.35, -4.4, -5.25, .42, .08), (1.6, -4.65, -5.1, .42, .03)], U, D); upright(m, (-3.75, 0, .42), (-5.8, 0, .16), (-4.75, 0, 1.55), (-5.6, 0, 1.48), (.13, .05), U, .56); m = spots(m, 'nocciola', 'oliva', .17, 10); loft(m, [ring(-2.45, .014), ring(-3.0, .014)], 'rafwhite'); savoy(m, -4.55, -5.55, .62, 1.38, .06); return m
def sm79():
    """The Hunchback: three radials, a hump for the guns behind the pilots, a bath under the belly and a tail held up by struts. Torpedoes hang below, to the left of the middle."""
    m = Model(); U, S, D = SABBIA
    ring = fuse(m, [(5.2, .1, .62, .62, .66), (4.2, .08, .74, .74, .84), (2.8, .06, .84, .92, .98), (.5, .1, .88, 1.02, 1.02), (-2.5, .2, .74, .82, .86), (-5.5, .36, .48, .56, .54), (-8.6, .54, .16, .22, .2), (-9.3, .58, .04, .06, .05)], SABBIA, sq=2.4); radial(m, lambda a: oval(a, 0, .1, .66, .66, .66, 20, 2), 5.6, .66, U, 6.05, .24, .1); c = lambda a, r: oval(a, 0, .1, r, r, r, 20, 2); loft(m, [c(5.6, .66), c(5.3, .72), c(4.6, .7), c(4.5, .64)], U); fleet.lines(m, ring, (4.1, 1.4, -1.6, -4.4))
    cockpit(m, [(3.75, .38, .72), (3.2, .66, 1.16), (2.6, .72, 1.34), (1.7, .7, 1.4), (1.0, .56, 1.42)], .78, [(1.3, .5, 1.44), (-.4, .52, 1.6), (-1.5, .44, 1.38), (-2.6, .3, .98)], (3.15, 2.55, 1.9), U); leg(m, (1.2, 0, 1.6), (2.3, 0, 1.66), .035, 'cowlblack'); leg(m, (-1.4, 0, 1.4), (-2.6, 0, 1.62), .035, 'cowlblack'); leg(m, (.2, 0, 1.6), (.1, 0, 2.2), .025, 'store')
    loft(m, [oval(x, 0, z, w, h, h, 12, 2.5) for x, z, w, h in ((-.6, -.86, .2, .12), (-1.1, -1.02, .4, .32), (-2.6, -.98, .4, .34), (-3.4, -.66, .2, .12))], lambda i, k: 'canopy' if i in (0, 5) else D, [oval(-3.4, 0, -.66, .2, .12, .12, 12, 2.5)]); m.poly(oval(-.59, 0, -.86, .2, .12, .12, 12, 2.5), D); leg(m, (-2.9, 0, -1.0), (-3.9, 0, -1.16), .035, 'cowlblack')
    for k in (1, -1):
        w = plan(m, k, [(.8, 2.6, -2.2, -.62, .86), (3.2, 2.3, -1.9, -.44, .7), (9.2, .85, -1.15, .22, .3), (10.2, .5, -.95, .33, .16), (10.6, .1, -.5, .37, .05)], U, D, (.77, 2)); fasci(m, w[1].at(.7, .45, 1, .04), Y, X, .95, 'segno'); fasci(m, w[1].at(.7, .45, -1, .04), Y, X, .95); nacelle(m, 3.95, k*3.0, -.3, 5.4, .66, U, D); s = Model(); spinner(s, 4.4, .2, .34, U, -.3); m.p += shift(s, y=k*3.0).p; [m.box((1.6+i*.0-x, min(k*.86, k*.9), .3), (1.2-x, max(k*.86, k*.9), .56), 'canopy') for i in (0,) for x in (0, 2.4)]
    for k in (1, -1): plan(m, k, [(.08, -6.9, -8.9, .72, .2), (3.0, -7.3, -8.75, .74, .12), (3.45, -7.8, -8.4, .74, .04)], U, D, (.6, 1)); leg(m, (-7.6, k*.2, .2), (-7.9, k*1.7, .68), .05, U)
    upright(m, (-6.3, 0, .8), (-9.4, 0, .4), (-8.0, 0, 2.6), (-9.2, 0, 2.5), (.22, .08), U, .56); m = spots(m, 'nocciola', 'oliva', .3, 6.5); loft(m, [ring(-4.6, .016), ring(-5.4, .016)], 'rafwhite'); savoy(m, -7.75, -9.1, 1.2, 2.35, .09); return m
MODELS = dict(spit5=spit5, beau=beau, sword=swordfish, bf109f=bf109f, mc202=mc202, sm79=sm79, gearbeau=lambda: legs2(1.6, 2.55, .5, -.45, -7.0, .2, 'azure', .28), gear202=lambda: mains(1.35, 1.25, .32, (1.2, -.42), -4.9, 'grigio', tz=.1), gear79=lambda: legs2(1.7, 3.0, .55, -.8, -8.0, .35, 'grigio', .3))

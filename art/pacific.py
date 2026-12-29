"""The aircraft, ships and ground pieces of the Solomons in 1943, for the outside view. Metres, nose along +x, +y is the right wing. Those with a tail wheel stand 11 degrees nose up, so their wheels touch the ground along a slope."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, wheel, leg, flat, store
from red import cockpit
import fleet
from support import big, engine
import ground
from ground import cyl, prism, rect, tracks, hullform
add_ramps(seablue=ramp('0f1a26', '22384c', '38526a', '6a8297'), midblue=ramp('263642', '4f6878', '7a929f', 'aebfc5'), navywhite=ramp('4a525a', '9aa3a8', 'd0d5d2', 'f2f2ea'), drab=ramp('1a1b12', '38381f', '56542f', '858259'), armygrey=ramp('30363a', '646c70', '939a9b', 'c2c6c4'),
    ijngreen=ramp('0c1a13', '1c3626', '30523a', '5f7f64'), ijngrey=ramp('363b36', '747c72', 'a3aa9c', 'd0d4c4'), cowlblack=ramp('0b0d13', '181b22', '282c34', '474c54'), hino=flat('b4261c'), hinowhite=flat('dcdcd0'),
    deckblue=ramp('18222c', '2c3d4c', '435666', '6c7f8c'), usnavy=ramp('141e2a', '293a4b', '435669', '71869a'), ijnship=ramp('1b1f23', '383f44', '555d61', '838b8c'), lino=ramp('2a1710', '4c2c1e', '6c4430', '94694c'), ijndeck=ramp('33261a', '6b5236', '97784f', 'c4a679'), merchant=ramp('20252a', '40484d', '62696b', '8f9593'), jungle=ramp('141a10', '2c3a1e', '4a5a2e', '788a50'), palmleaf=ramp('32280f', '6a5828', '97834a', 'c4b27a'))
NAVY = ('seablue', 'midblue', 'navywhite'); ARMY = ('drab', 'drab', 'armygrey'); IJN = ('ijngreen', 'ijngreen', 'ijngrey')
stand = lambda x: -2.006-.1923*x                # the ground under an aircraft that rests on its tail wheel

def fuse(m, B, mats, n=20, sq=2.05):
    """A fuselage from stations (x, z, half-width, height above, height below) in three colours: back, sides, belly. Gives back a ring at any x."""
    size = lambda x: [float(np.interp(-x, [-b[0] for b in B], [b[i] for b in B])) for i in range(1, 5)]; ring = lambda x, g=0: (lambda z, w, u, d: oval(x, 0, z, w+g, u+g, d+g, n, sq))(*size(x))
    loft(m, [ring(b[0]) for b in B], lambda i, k: (lambda s: mats[0] if s > .5 else mats[2] if s < -.42 else mats[1])(math.sin((i+1)*math.tau/k))); [m.poly(ring(B[i][0]), mats[1]) for i in (0, -1)]; return ring
def radial(m, ring, x, r, mat, hub, spin=0, z=0, rows=18):
    """The open front of a cowling with an engine in it, and the hub of the propeller, or a spinner of radius `spin`."""
    c = lambda a, q: oval(a, 0, z, q, q, q, 20, 2); loft(m, [ring(x), c(x+.09, r*.84)], mat); loft(m, [c(x+.09, r*.84), c(x-.35, r*.8)], 'hole', [c(x-.35, r*.8)])
    for i in range(rows//2): a = i*math.tau/(rows//2); leg(m, (x-.12, math.cos(a)*r*.25, z+math.sin(a)*r*.25), (x-.12, math.cos(a)*r*.76, z+math.sin(a)*r*.76), .07, 'store')
    loft(m, [c(x-.1, r*.32), c(x+.12, r*.26), c(x+.2, .1), c(hub-.1, .1)], 'gulldk'); s = spin or .13; loft(m, [c(hub-.12, s), c(hub+.1, s*.92), c(hub+.12+s*.9, s*.5), c(hub+.14+s*1.3, .02)], 'cowlblack' if not spin else mat, [c(hub-.12, s)])
def pair(m, k, segs, U, D):
    """One wing in pieces from root to tip: (root front, root back, tip front, tip back, thickness). k is the side."""
    out = []
    for a, b, c, d, th in segs: w = Surf(*[(p[0], k*p[1], p[2]) for p in (a, b, c, d)], (0, 0, 1), th); w.skin(m, U, D); out.append(w)
    return out
def upright(m, a, b, c, d, th, mat, hinge=.62):
    v = Surf(a, b, c, d, (0, 1, 0), th); v.skin(m, mat, mat); v.patch(m, .02, .97, hinge, hinge+.02, 'seam', lift=.02); c, d = np.array(c, float), np.array(d, float); m.poly([c, c*.75+d*.25+[0, .02, .11], c*.3+d*.7+[0, .02, .09], d], mat); return v
def tailplane(m, a, b, c, d, U, D, th=(.13, .05), tip=.16):
    """Both halves with rounded ends."""
    for k in (1, -1):
        e = tuple(np.array(c)*.8+np.array(d)*.2+[0, tip, 0]); f = tuple(np.array(c)*.3+np.array(d)*.7+[0, tip, 0])
        w = pair(m, k, [(a, b, c, d, th), (c, d, e, f, (th[1], .03))], U, D); w[0].patch(m, .04, .98, .6, .62, 'seam', lift=.02)
def usa(m, p, u, v, r):
    """The star with white bars and a blue edge that came in September 1943."""
    s = Model(); fleet.full(s, p, u, v, r); m.p += [q for q in s.p if q[3] != 'scarlet']
def sun(m, p, u, v, r, edge=True):
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n /= np.linalg.norm(n)
    for h in (.014, -.014):
        for q, mat, k in ((1.12, 'hinowhite', 1), (1, 'hino', 2))[0 if edge else 1:]: m.poly([p+(u*math.cos(i*math.tau/16)+v*math.sin(i*math.tau/16))*r*q+n*h*k for i in range(16)], mat)
def stars(m, wing, y, x, r, half, at=(.5, .42)): usa(m, wing[-1 if len(wing) == 1 else 1].at(*at, 1, .03), (0, 1, 0), (1, 0, 0), r) if y < 0 else usa(m, wing[-1 if len(wing) == 1 else 1].at(*at, -1, .03), (0, 1, 0), (1, 0, 0), r); usa(m, (x, (1 if y > 0 else -1)*half, .15), (1, 0, 0), (0, 0, 1), r*.72)
def stacks(m, k, x, y, z, n=3): [m.box((x-.35, k*(y-.02)-.04, z-i*.15), (x, k*(y+.03)+.04, z-i*.15+.09), 'soot') for i in range(n)]
def guns(m, k, ys, x, z, dz=0, l=.22): [leg(m, (x-.1, k*y, z+i*dz), (x+l, k*y, z+i*dz), .032, 'cowlblack') for i, y in enumerate(ys)]
def tailwheel(m, x, z=0, r=.17): leg(m, (x+.25, 0, z), (x, 0, stand(x)+r), .05); wheel(m, x, 0, stand(x)+r, r, .11)
def mains(xs, y, r, up, tail, door, lean=0, back=.6, w=.22, tz=0):
    """Two main wheels at x, y with legs from `up` = (y, z) under the wing, and a tail wheel."""
    m = Model()
    for s in (1, -1): z = stand(xs)+r; leg(m, (xs-lean, s*up[0], up[1]), (xs, s*y, z), .085); leg(m, (xs-back, s*up[0], up[1]), (xs-.05, s*y, z+.35), .04); wheel(m, xs, s*(y+.15), z, r, w); a, b = sorted((s*(y-.09), s*(y-.13))); m.box((xs-.32, a, z+.12), (xs+.32, b, up[1]), door)
    tailwheel(m, tail, tz); return m

def f4u():
    """The birdcage is gone: the raised canopy of the F4U-1A sits far back behind a long nose, over wings bent like a gull's."""
    m = Model(); U, S, D = NAVY
    ring = fuse(m, [(2.95, 0, .62, .62, .62), (2.5, 0, .70, .70, .70), (1.7, 0, .70, .71, .72), (.4, 0, .62, .76, .74), (-1.4, .02, .55, .74, .68), (-3.2, .08, .4, .58, .5), (-5, .16, .2, .34, .28), (-6.3, .22, .05, .1, .08)], NAVY); radial(m, ring, 2.95, .62, U, 3.42); fleet.lines(m, ring, (2.85, 1.65, .3, -2.9))
    cockpit(m, [(-.35, .1, .74), (-.75, .35, 1.08), (-1.2, .39, 1.25), (-2.0, .38, 1.22), (-2.6, .3, 1.02)], .62, [(-2.55, .32, 1.02), (-3.4, .24, .8), (-4.6, .12, .5)], (-.8, -1.5), U)
    for k in (1, -1):
        w = pair(m, k, [((1.25, .5, -.3), (-1.5, .5, -.38), (1.15, 2.1, -.88), (-1.45, 2.1, -.9), (.48, .42)), ((1.15, 2.1, -.88), (-1.45, 2.1, -.9), (.72, 5.7, -.38), (-.85, 5.7, -.38), (.42, .16)), ((.72, 5.7, -.38), (-.85, 5.7, -.38), (.3, 6.2, -.3), (-.45, 6.2, -.3), (.16, .06))], U, D)
        w[1].patch(m, .02, .44, .72, .74, 'seam', lift=.02); w[1].patch(m, .47, .98, .74, .76, 'seam', lift=.02); w[1].patch(m, .16, .17, .02, .98, 'seam', lift=.02); [m.poly([(1.27, k*(y), -.52-.36*(y-.75)), (1.27, k*(y+.55), -.52-.36*(y-.2)), (1.29, k*(y+.55), -.3-.36*(y-.2)), (1.29, k*y, -.3-.36*(y-.75))], 'hole') for y in (.75,)]       # the oil cooler looks out of the wing root
        guns(m, k, (2.9, 3.15, 3.4), .98, -.78, .035); stars(m, w, k, -3.1, .55, .47); stacks(m, k, 1.65, .62, -.42)
    tailplane(m, (-4.35, .1, .42), (-5.55, .1, .42), (-4.75, 2.3, .44), (-5.5, 2.3, .44), U, S); v = upright(m, (-3.75, 0, .55), (-6.1, 0, .4), (-4.75, 0, 1.75), (-5.85, 0, 1.65), (.16, .05), S, .56); leg(m, (-.3, 0, .74), (-.3, 0, 1.3), .025, 'store'); return m
def f6f():
    """Deep and square-shouldered, the pilot sits high in the middle; the wing is broad and low."""
    m = Model(); U, S, D = NAVY
    ring = fuse(m, [(3.05, -.04, .64, .62, .70), (2.55, -.06, .76, .70, .84), (1.5, -.02, .76, .80, .92), (.2, .05, .68, .92, .92), (-1.8, .1, .54, .78, .76), (-4, .2, .32, .5, .46), (-6.2, .3, .07, .14, .12)], NAVY); radial(m, ring, 3.05, .64, U, 3.55, z=-.04); fleet.lines(m, ring, (2.95, 1.75, -2.2)); m.box((2.98, -.3, -.8), (3.1, .3, -.62), 'hole')
    cockpit(m, [(.95, .1, .9), (.5, .38, 1.28), (0, .42, 1.5), (-.7, .4, 1.48), (-1.2, .3, 1.26)], .8, [(-1.0, .34, 1.36), (-2.2, .26, 1.08), (-3.8, .14, .74)], (.45, -.9), U)
    for k in (1, -1):
        w = pair(m, k, [((1.35, .6, -.62), (-1.5, .6, -.62), (1.25, 1.95, -.58), (-1.45, 1.95, -.58), (.44, .4)), ((1.25, 1.95, -.58), (-1.45, 1.95, -.58), (.8, 6.1, .0), (-.75, 6.1, .0), (.4, .15)), ((.8, 6.1, 0), (-.75, 6.1, 0), (.4, 6.5, .05), (-.45, 6.5, .05), (.15, .06))], U, D)
        w[1].patch(m, .02, .42, .72, .74, 'seam', lift=.02); w[1].patch(m, .45, .98, .74, .76, 'seam', lift=.02); w[0].patch(m, .97, .99, .02, .98, 'seam', lift=.02); guns(m, k, (2.75, 3.0, 3.25), 1.1, -.47, .035); stars(m, w, k, -2.6, .58, .52); stacks(m, k, 1.7, .74, -.3)
    tailplane(m, (-4.55, .1, .5), (-5.85, .1, .5), (-4.9, 2.6, .5), (-5.75, 2.6, .5), U, S); upright(m, (-3.9, 0, .6), (-6.2, 0, .5), (-4.95, 0, 1.95), (-6.15, 0, 1.9), (.16, .06), S, .58); leg(m, (-1.9, 0, 1.1), (-2.1, 0, 1.85), .03, 'store'); return m
def f4f():
    """A barrel with square-cut wings through its middle; the wheels fold into its sides."""
    m = Model(); U, S, D = NAVY
    ring = fuse(m, [(2.5, 0, .58, .58, .58), (2.1, 0, .66, .66, .68), (1.2, 0, .70, .74, .86), (.2, .02, .62, .82, .9), (-1.4, .1, .45, .68, .68), (-3.4, .2, .25, .4, .38), (-5.2, .28, .06, .12, .1)], NAVY); radial(m, ring, 2.5, .58, U, 3.0, rows=14); fleet.lines(m, ring, (2.4, 1.6, -1.2)); m.box((1.95, -.22, .66), (2.4, .22, .76), U)
    cockpit(m, [(.75, .1, .78), (.35, .36, 1.12), (-.1, .4, 1.3), (-.8, .38, 1.28), (-1.3, .28, 1.08)], .7, [(-1.1, .3, 1.14), (-2.2, .22, .92), (-3.6, .12, .66)], (.3, -.4, -.95), U)
    for k in (1, -1):
        w = pair(m, k, [((1.5, .55, .08), (-.95, .55, .08), (1.2, 5.45, .34), (-.42, 5.45, .34), (.38, .15)), ((1.2, 5.45, .34), (-.42, 5.45, .34), (.95, 5.72, .36), (-.3, 5.72, .36), (.15, .06))], U, D)
        w[0].patch(m, .05, .5, .74, .76, 'seam', lift=.02); w[0].patch(m, .54, .98, .74, .76, 'seam', lift=.02); w[0].patch(m, .25, .256, .02, .98, 'seam', lift=.02); guns(m, k, (2.3, 2.55, 3.55), 1.34, .16, .025); usa(m, w[0].at(.68, .42, 1 if k < 0 else -1, .03), (0, 1, 0), (1, 0, 0), .5); usa(m, (-2.1, k*.41, .16), (1, 0, 0), (0, 0, 1), .36); m.poly([(1.3, k*.73, -.62), (.65, k*.71, -.62), (.65, k*.71, -.05), (1.3, k*.73, -.05)], 'seam')
    tailplane(m, (-3.85, .1, .5), (-4.95, .1, .5), (-4.05, 1.95, .5), (-4.9, 1.95, .5), U, S, tip=.08); upright(m, (-3.35, 0, .55), (-5.3, 0, .4), (-4.2, 0, 1.72), (-5.2, 0, 1.68), (.13, .05), S, .56); leg(m, (-1.6, 0, 1.0), (-1.7, 0, 1.7), .025, 'store'); return m
def rack(m, k, y0, y1, x0, x1, z, slope=0):
    """The holes of a perforated dive brake."""
    for i in range(int((y1-y0)/.16)):
        for j in range(3): y, x = y0+i*.16+.05, x0+(x1-x0)*(j+.5)/3; [m.poly([(x-.045, k*(y-.045), z+slope*(y-y0)+h), (x+.045, k*(y-.045), z+slope*(y-y0)+h), (x+.045, k*(y+.045), z+slope*(y-y0+.09)+h), (x-.045, k*(y+.045), z+slope*(y-y0+.09)+h)], 'hole') for h in (.05, -.06)]
def sbd():
    """The Dauntless: a low wing with a kink, holes in its flaps, a long glasshouse and two guns looking back."""
    m = Model(); U, S, D = NAVY
    ring = fuse(m, [(2.75, 0, .60, .60, .60), (2.3, 0, .66, .66, .68), (1.4, 0, .60, .68, .74), (0, .02, .54, .74, .72), (-2, .08, .46, .62, .58), (-4.2, .18, .28, .38, .36), (-6.3, .28, .06, .1, .1)], NAVY); radial(m, ring, 2.75, .6, U, 3.25); fleet.lines(m, ring, (2.65, 1.75, -3)); m.box((1.9, -.16, .62), (2.7, .16, .74), U)
    cockpit(m, [(1.2, .1, .74), (.8, .35, 1.08), (.3, .39, 1.26), (-1.4, .39, 1.26), (-2.4, .36, 1.1), (-2.7, .3, .84)], .62, [(-2.7, .32, .76), (-3.6, .26, .62)], (.75, -.1, -.7, -1.3, -1.9), U); [leg(m, (-2.5, y, .95), (-3.7, y*1.3, 1.22), .025, 'cowlblack') for y in (.07, -.07)]; m.box((-2.55, -.2, .82), (-2.45, .2, 1.12), 'cowlblack')
    for k in (1, -1):
        w = pair(m, k, [((1.65, .45, -.6), (-1.35, .45, -.6), (1.4, 2.0, -.6), (-1.35, 2.0, -.6), (.4, .36)), ((1.4, 2.0, -.6), (-1.35, 2.0, -.6), (.55, 5.9, .08), (-.62, 5.9, .08), (.36, .14)), ((.55, 5.9, .08), (-.62, 5.9, .08), (.2, 6.3, .15), (-.4, 6.3, .15), (.14, .05))], U, D)
        rack(m, k, .75, 1.95, -.85, -1.3, -.58); rack(m, k, 2.05, 3.7, -.78, -1.15, -.57, .18); w[1].patch(m, .47, .98, .72, .74, 'seam', lift=.02); w[1].patch(m, .0, .45, .66, .68, 'seam', lift=.02); stars(m, w, k, -3.3, .52, .39, (.6, .42)); stacks(m, k, 1.75, .6, -.3, 1)
        leg(m, (2.2, k*.2, .62), (2.85, k*.2, .64), .03, 'cowlblack')
    tailplane(m, (-4.6, .1, .42), (-5.95, .1, .42), (-5.05, 2.15, .44), (-5.85, 2.15, .44), U, S); upright(m, (-4.2, 0, .5), (-6.3, 0, .35), (-5.25, 0, 1.72), (-6.15, 0, 1.6), (.14, .05), S, .56); m.poly([(-2.9, 0, .74), (-4.2, 0, .52), (-4.5, 0, .85)], S); return m
def brakesbd():
    """The perforated flaps split open, up and down."""
    m = Model()
    for k in (1, -1):
        for a, b, z0, z1 in ((.55, 1.98, -.6, -.6), (2.02, 3.7, -.6, -.3)):
            for u in (1, -1):
                if u > 0 and a < 1: continue                 # the middle one opens downwards only
                q = lambda y, z, t: (-.85-t*.42, k*y, z+u*(.06+t*.52)); m.poly([q(a, z0, 0), q(b, z1, 0), q(b, z1, 1), q(a, z0, 1)], 'red' if u < 0 else 'seablue'); [m.poly([tuple(np.array(q(y+e, z0+(z1-z0)*(y-a)/(b-a), t+f))+[.012*o, 0, .01*o*u]) for e, f in ((-.045, -.09), (.045, -.09), (.045, .09), (-.045, .09))], 'hole') for y in np.arange(a+.1, b-.05, .17) for t in (.2, .5, .8) for o in (1, -1)]
    return m
def sb2c():
    """The Helldiver: big, short for its size, with a great square fin and a bay for its bombs."""
    m = Model(); U, S, D = NAVY
    ring = fuse(m, [(3.05, 0, .66, .66, .66), (2.6, 0, .73, .73, .74), (1.6, 0, .70, .78, .88), (0, .02, .64, .86, .96), (-2, .08, .56, .76, .84), (-4.2, .2, .36, .5, .48), (-6.9, .34, .06, .12, .1)], NAVY, sq=2.3); radial(m, ring, 3.05, .66, U, 3.55); fleet.lines(m, ring, (2.95, 1.75, -3.6))
    cockpit(m, [(1.35, .1, .84), (.95, .37, 1.18), (.4, .42, 1.38), (-.5, .42, 1.38), (-1.0, .38, 1.24), (-2.6, .38, 1.22), (-3.3, .32, .96)], .74, [(-3.2, .34, .92), (-4.2, .26, .74)], (.9, -.15, -.75, -1.5, -2.2, -2.8), U); [leg(m, (-3.0, y, 1.0), (-4.3, y*1.3, 1.28), .025, 'cowlblack') for y in (.07, -.07)]
    m.poly([(1.2, -.02, -.955), (-1.9, -.02, -.8), (-1.9, .02, -.8), (1.2, .02, -.955)], 'seam')
    for k in (1, -1):
        w = pair(m, k, [((1.75, .55, -.48), (-1.65, .55, -.48), (1.6, 2.1, -.44), (-1.55, 2.1, -.44), (.5, .46)), ((1.6, 2.1, -.44), (-1.55, 2.1, -.44), (.7, 7.0, .14), (-.68, 7.0, .14), (.46, .16)), ((.7, 7, .14), (-.68, 7, .14), (.35, 7.5, .2), (-.45, 7.5, .2), (.16, .06))], U, D)
        rack(m, k, .8, 2.05, -.98, -1.5, -.46); rack(m, k, 2.15, 4.2, -.9, -1.3, -.42, .118); w[1].patch(m, .44, .98, .72, .74, 'seam', lift=.02); w[1].patch(m, 0, .43, .64, .66, 'seam', lift=.02); w[0].patch(m, .97, .99, .02, .98, 'seam', lift=.02); leg(m, (1.3, k*2.6, -.38), (1.95, k*2.6, -.38), .045, 'cowlblack'); stars(m, w, k, -3.9, .62, .42, (.6, .42)); stacks(m, k, 1.8, .68, -.35, 2)
    tailplane(m, (-4.9, .1, .58), (-6.45, .1, .58), (-5.3, 2.55, .58), (-6.35, 2.55, .58), U, S); upright(m, (-4.35, 0, .62), (-7.0, 0, .45), (-5.35, 0, 2.35), (-6.95, 0, 2.3), (.18, .07), S, .56); m.poly([(-3.3, 0, .8), (-4.35, 0, .62), (-4.6, 0, 1.05)], S); return m
def brakesb2c():
    m = Model()
    for k in (1, -1):
        for a, b, z0, z1 in ((.65, 2.05, -.46, -.44), (2.12, 4.2, -.44, -.2)):
            for u in (1, -1):
                if u > 0 and a < 1: continue
                q = lambda y, z, t: (-1.0-t*.45, k*y, z+u*(.07+t*.5)); m.poly([q(a, z0, 0), q(b, z1, 0), q(b, z1, 1), q(a, z0, 1)], 'red' if u < 0 else 'seablue'); [m.poly([tuple(np.array(q(y+e, z0+(z1-z0)*(y-a)/(b-a), t+f))+[.012*o, 0, .01*o*u]) for e, f in ((-.045, -.09), (.045, -.09), (.045, .09), (-.045, .09))], 'hole') for y in np.arange(a+.1, b-.05, .19) for t in (.25, .7) for o in (1, -1)]
    return m
def tbf():
    """The Avenger: the biggest of them, with a belly for a torpedo, a gun turret behind the glass and a gun underneath."""
    m = Model(); U, S, D = NAVY
    ring = fuse(m, [(3.35, 0, .66, .66, .66), (2.9, -.02, .75, .73, .80), (1.6, -.05, .78, .84, 1.08), (0, -.02, .76, .92, 1.18), (-2.2, .02, .68, .86, 1.12), (-3.3, .06, .6, .72, .98), (-4.2, .18, .46, .56, .5), (-7.4, .38, .07, .13, .12)], NAVY, sq=2.25); radial(m, ring, 3.35, .66, U, 3.85); fleet.lines(m, ring, (3.25, 2.1, -4.3)); m.poly([(1.7, -.02, -1.15), (-1.9, -.02, -1.13), (-1.9, .02, -1.13), (1.7, .02, -1.15)], 'seam')
    cockpit(m, [(1.75, .1, .88), (1.35, .4, 1.26), (.8, .46, 1.5), (-.4, .46, 1.5), (-1.7, .44, 1.42), (-2.0, .4, 1.2)], .78, [(-3.0, .34, .8), (-4.4, .24, .7)], (1.3, .45, -.3, -1.0, -1.6), U)
    cyl(m, (-2.55, 0, .78), (-2.55, 0, 1.0), .52, U, n=14); c = lambda z, r: [(-2.55+r*math.cos(a), r*math.sin(a), z) for a in (i*math.tau/14 for i in range(14))]; loft(m, [c(1.0, .5), c(1.2, .5), c(1.42, .38), c(1.54, .12)], 'canopy', [c(1.54, .12)]); [m.box((-2.62, y-.02, 1.0), (-2.48, y+.02, 1.55), U) for y in (.22, -.22)]; leg(m, (-2.7, .1, 1.18), (-3.75, .1, 1.3), .04, 'cowlblack')           # the electric turret
    leg(m, (-3.35, 0, -.6), (-4.2, 0, -.72), .03, 'cowlblack'); [m.box((-3.0, s*.62-.03, -.45), (-2.5, s*.66+.03, -.05), 'canopy') for s in (1, -1)]
    for k in (1, -1):
        w = pair(m, k, [((1.95, .65, -.2), (-1.85, .65, -.2), (1.85, 2.4, -.18), (-1.75, 2.4, -.18), (.56, .52)), ((1.85, 2.4, -.18), (-1.75, 2.4, -.18), (.95, 7.7, .62), (-.75, 7.7, .62), (.52, .18)), ((.95, 7.7, .62), (-.75, 7.7, .62), (.55, 8.2, .7), (-.5, 8.2, .7), (.18, .06))], U, D)
        w[1].patch(m, .02, .4, .72, .74, 'seam', lift=.02); w[1].patch(m, .44, .98, .74, .76, 'seam', lift=.02); w[0].patch(m, .96, .98, .02, .98, 'seam', lift=.02); w[1].patch(m, .6, .9, .05, .09, 'hole', (1,)); leg(m, (1.6, k*2.75, -.1), (2.05, k*2.75, -.1), .035, 'cowlblack'); stars(m, w, k, -4.7, .66, .42, (.55, .42)); stacks(m, k, 2.15, .76, -.35, 1)
    tailplane(m, (-5.35, .1, .62), (-6.95, .1, .62), (-5.75, 2.9, .62), (-6.85, 2.9, .62), U, S, tip=.12); upright(m, (-4.7, 0, .72), (-7.4, 0, .5), (-6.05, 0, 2.5), (-7.4, 0, 2.45), (.18, .07), S, .56); m.poly([(-3.4, 0, .82), (-4.7, 0, .72), (-5.0, 0, 1.12)], S); return m
def p38():
    """Two engines in two long booms, the pilot in a pod between them with all the guns in its nose."""
    m = Model(); U, S, D = ARMY
    ring = fuse(m, [(3.55, -.12, .05, .05, .05), (3.35, -.12, .2, .2, .2), (2.7, -.08, .38, .38, .38), (1.7, 0, .46, .52, .5), (.4, 0, .48, .6, .56), (-1, 0, .44, .56, .5), (-2.2, 0, .24, .32, .3), (-2.9, 0, .03, .05, .05)], ARMY); fleet.lines(m, ring, (2.1,)); [leg(m, (3.1, y, z), (3.75, y, z), .035, 'cowlblack') for y, z in ((.12, .1), (-.12, .1), (.22, -.02), (-.22, -.02))]; leg(m, (3.2, 0, -.2), (3.95, 0, -.2), .05, 'cowlblack')
    cockpit(m, [(1.35, .1, .56), (.95, .36, .9), (.45, .43, 1.1), (-.4, .42, 1.06), (-1.2, .3, .78), (-1.6, .1, .54)], .44, [], (.9, .1, -.5), U)
    for k in (1, -1):
        s = Model(); r = fuse(s, [(2.55, 0, .24, .24, .26), (2.2, 0, .34, .34, .42), (1.2, 0, .42, .46, .56), (-.2, 0, .42, .48, .5), (-1.8, .04, .36, .4, .4), (-3.2, .06, .3, .34, .34), (-5.2, .1, .2, .24, .24), (-7.5, .16, .07, .1, .1)], ARMY, 16); c = lambda a, q: oval(a, 0, 0, q, q, q, 16, 2); loft(s, [c(2.5, .23), c(2.68, .21), c(2.88, .12), c(3.0, .02)], U); s.box((2.1, -.2, -.52), (2.45, .2, -.3), 'hole')
        cyl(s, (-1.15, 0, .38), (-1.15, 0, .52), .3, 'bare', n=12); cyl(s, (-1.15, 0, .52), (-1.15, 0, .55), .17, 'hole', n=10); leg(s, (-.5, 0, .5), (-1.0, 0, .5), .1, 'bare')         # the turbocharger glows on top of each boom
        for y in (1, -1): loft(s, [oval(x, y*.36, .02, w, w*1.35, w*1.35, 10, 2.4) for x, w in ((-2.9, .06), (-3.4, .2), (-4.5, .2), (-5.0, .02))], U); s.box((-3.05, min(y*.3, y*.52), -.2), (-2.98, max(y*.3, y*.52), .22), 'hole')
        q = [((-6.25, .1), (-6.55, .85), (-7.0, 1.22), (-7.45, 1.2), (-7.9, .7), (-8.05, .1), (-7.8, -.4), (-7.3, -.62), (-6.8, -.5))][0]
        for h in (.045, -.045): s.poly([(a, h, b) for a, b in q], U)
        for a, b in zip(q, q[1:]+q[:1]): s.poly([(a[0], .045, a[1]), (b[0], .045, b[1]), (b[0], -.045, b[1]), (a[0], -.045, a[1])], U)
        [s.poly([(-7.32, h, .95), (-7.3, h, -.5), (-7.35, h, -.5), (-7.37, h, .95)], 'seam') for h in (.055, -.055)]; usa(s, (-5.6, k*.23, .12), (1, 0, 0), (0, 0, 1), .3)
        m.p += [(q[0], np.array(q[1])+[0, k*2.44, 0], *q[2:]) if q[0] == 'p' else q for q in s.p]
        w = pair(m, k, [((1.1, .4, -.08), (-1.7, .4, -.08), (.85, 2.44, .1), (-1.45, 2.44, .1), (.46, .4)), ((.85, 2.44, .1), (-1.45, 2.44, .1), (.12, 7.45, .56), (-.75, 7.45, .56), (.4, .12)), ((.12, 7.45, .56), (-.75, 7.45, .56), (-.15, 7.9, .6), (-.6, 7.9, .6), (.12, .05))], U, D); w[1].patch(m, .5, .98, .74, .76, 'seam', lift=.02); w[1].patch(m, .1, .48, .72, .74, 'seam', lift=.02); usa(m, w[1].at(.55, .42, 1 if k < 0 else -1, .03), (0, 1, 0), (1, 0, 0), .5)
        pair(m, k, [((-6.75, 0, .16), (-7.75, 0, .16), (-6.75, 3.1, .16), (-7.6, 3.1, .16), (.1, .06))], U, D)
    return m
def gear38():
    m = Model(); leg(m, (2.0, 0, -.3), (2.1, 0, -1.66), .07); leg(m, (1.2, 0, -.4), (2.0, 0, -1.1), .04); wheel(m, 2.1, 0, -1.67, .3, .2)
    for s in (1, -1): leg(m, (-.6, s*2.44, -.3), (-.75, s*2.36, -1.55), .09); leg(m, (-1.5, s*2.44, -.3), (-.8, s*2.38, -1.2), .04); wheel(m, -.75, s*2.56, -1.55, .42, .26); [m.box((-1.6, min(s*(2.44+y), s*(2.47+y)), -1.0), (.1, max(s*(2.44+y), s*(2.47+y)), -.4), 'armygrey') for y in (.4, -.43)]
    return m

def zero():
    """The Zero Model 22 of Rabaul: light and slim, long round wings, dark green over grey, black in front."""
    m = Model(); U, S, D = IJN
    ring = fuse(m, [(2.6, 0, .52, .52, .54), (2.2, 0, .57, .57, .60), (1.55, 0, .56, .58, .62), (1.5, 0, .53, .55, .59), (.2, .02, .48, .64, .64), (-1.6, .08, .38, .5, .5), (-3.8, .16, .2, .28, .27), (-5.8, .2, .03, .05, .05)], IJN)
    r2 = lambda x: ring(x, .012); loft(m, [r2(2.6), r2(2.2), r2(1.55)], 'cowlblack'); radial(m, ring, 2.6, .52, 'cowlblack', 3.0, .2, rows=14); m.box((2.2, -.1, .5), (2.62, .1, .62), 'cowlblack'); [leg(m, (1.2, y, .58), (2.1, y, .6), .025, 'cowlblack') for y in (.14, -.14)]
    cockpit(m, [(.75, .1, .66), (.4, .33, .96), (0, .38, 1.12), (-1.0, .37, 1.12), (-1.9, .28, .9), (-2.3, .16, .68)], .56, [(-2.2, .22, .7), (-3.4, .16, .5)], (.35, -.1, -.6, -1.05, -1.5), U); leg(m, (-1.5, 0, 1.0), (-1.6, 0, 1.75), .022, 'store')
    for k in (1, -1):
        w = pair(m, k, [((1.3, .42, -.5), (-1.25, .42, -.5), (.72, 5.3, -.02), (-.5, 5.3, -.02), (.36, .12)), ((.72, 5.3, -.02), (-.5, 5.3, -.02), (.5, 5.8, .04), (-.35, 5.8, .04), (.12, .07)), ((.5, 5.8, .04), (-.35, 5.8, .04), (.15, 6.0, .06), (-.15, 6.0, .06), (.07, .04))], U, D)
        w[0].patch(m, .02, .42, .76, .78, 'seam', lift=.02); w[0].patch(m, .45, .98, .74, .76, 'seam', lift=.02); w[0].patch(m, .05, .48, .0, .05, 'gold2', (1,), lift=.02); [sun(m, w[0].at(.76, .42, s, .03), (1, 0, 0), (0, 1, 0), .48, s > 0) for s in (1, -1)]; sun(m, (-2.7, k*.31, .14), (1, 0, 0), (0, 0, 1), .33); leg(m, (.9, k*2.35, -.32), (1.45, k*2.35, -.32), .04, 'cowlblack'); stacks(m, k, 1.45, .54, -.35, 1)
    tailplane(m, (-4.35, .1, .3), (-5.45, .1, .3), (-4.75, 1.95, .32), (-5.4, 1.95, .32), U, D); upright(m, (-3.7, 0, .4), (-5.8, 0, .25), (-4.8, 0, 1.5), (-5.6, 0, 1.4), (.13, .05), U, .58); return m
def d3a():
    """The Val: round-tipped wings and wheels in fixed spats, dark green over grey."""
    m = Model(); U, S, D = IJN
    ring = fuse(m, [(2.85, 0, .56, .56, .58), (2.4, 0, .63, .62, .66), (1.5, 0, .60, .64, .70), (0, .02, .54, .70, .72), (-2, .08, .44, .58, .58), (-4.4, .18, .24, .34, .32), (-6.4, .26, .05, .08, .08)], IJN); r2 = lambda x: ring(x, .012); loft(m, [r2(2.85), r2(2.4), r2(1.7)], 'cowlblack'); radial(m, ring, 2.85, .56, 'cowlblack', 3.35, .2, rows=14); [leg(m, (1.4, y, .62), (2.6, y, .66), .025, 'cowlblack') for y in (.2, -.2)]; leg(m, (.95, 0, 1.0), (1.8, 0, 1.0), .045, 'cowlblack')         # the telescope sticks out of the windscreen
    cockpit(m, [(1.3, .1, .72), (.9, .34, 1.02), (.4, .39, 1.2), (-1.4, .39, 1.2), (-2.4, .34, 1.02), (-2.9, .26, .78)], .6, [(-2.8, .28, .74), (-3.9, .22, .56)], (.85, .2, -.4, -1.0, -1.6, -2.1), U); leg(m, (-2.6, 0, .92), (-3.7, 0, 1.12), .025, 'cowlblack')
    for k in (1, -1):
        w = pair(m, k, [((1.6, .45, -.58), (-1.55, .45, -.58), (1.5, 1.9, -.58), (-1.45, 1.9, -.58), (.44, .4)), ((1.5, 1.9, -.58), (-1.45, 1.9, -.58), (1.05, 5.4, -.1), (-.85, 5.4, -.1), (.4, .18)), ((1.05, 5.4, -.1), (-.85, 5.4, -.1), (.62, 6.7, .08), (-.4, 6.7, .08), (.18, .09)), ((.62, 6.7, .08), (-.4, 6.7, .08), (.2, 7.15, .14), (-.1, 7.15, .14), (.09, .04))], U, D)
        w[1].patch(m, .02, .4, .74, .76, 'seam', lift=.02); w[1].patch(m, .44, .98, .76, .78, 'seam', lift=.02); w[1].patch(m, .0, .4, .0, .05, 'gold2', (1,), lift=.02); [sun(m, w[1].at(.86, .45, s, .03), (1, 0, 0), (0, 1, 0), .56, s > 0) for s in (1, -1)]; sun(m, (-3.4, k*.36, .15), (1, 0, 0), (0, 0, 1), .38); stacks(m, k, 1.65, .58, -.4, 1)
        z = stand(1.05)+.34; loft(m, [[(1.0+l*math.cos(a)-.08*(t > .5), k*1.75+b*math.sin(a), z+t) for a in (i*math.tau/12 for i in range(12))] for t, l, b in ((1.12, .34, .1), (.6, .4, .13), (.2, .58, .19), (-.12, .55, .18), (-.2, .3, .1))], D); wheel(m, 1.1, k*1.75, z, .34, .2)          # trousers over the wheels: they never fold
        a, b = sorted((k*1.95, k*4.0)); m.box((.72, a, -1.0), (.82, b, -.94), D); [leg(m, (.77, k*y, -.94), (.77, k*y, -.6), .03, D) for y in (2.1, 3.0, 3.9)]          # the dive brake lies flat under the wing
    tailplane(m, (-4.75, .1, .4), (-6.0, .1, .4), (-5.15, 2.2, .42), (-5.9, 2.2, .42), U, D); upright(m, (-4.0, 0, .5), (-6.4, 0, .32), (-5.3, 0, 1.78), (-6.2, 0, 1.68), (.14, .05), U, .58); m.poly([(-2.7, 0, .72), (-4.0, 0, .5), (-4.4, 0, .95)], U); tailwheel(m, -5.6, .05, .15); return m
def brakeval():
    """The strips under the wings turned flat against the wind."""
    m = Model(); [m.box((.74, min(k*1.95, k*4.0), -1.2), (.80, max(k*1.95, k*4.0), -.76), 'ijngrey') for k in (1, -1)]; return m
def flapsval():
    m = Model(); [m.poly([(-1.05, k*.5, -.66), (-1.05, k*3.2, -.46), (-1.5, k*3.2, -.85), (-1.6, k*.5, -1.08)], 'ijngrey') for k in (1, -1)]; return m
def b5n():
    """The Kate: long and lean, three men under one long glasshouse, nothing but a torpedo to fight with."""
    m = Model(); U, S, D = IJN
    ring = fuse(m, [(2.95, 0, .53, .53, .55), (2.5, 0, .60, .60, .62), (1.6, 0, .57, .62, .66), (0, .02, .53, .68, .68), (-2.4, .08, .44, .56, .56), (-4.6, .18, .26, .36, .34), (-6.5, .26, .05, .08, .08)], IJN); r2 = lambda x: ring(x, .012); loft(m, [r2(2.95), r2(2.5), r2(1.8)], 'cowlblack'); radial(m, ring, 2.95, .53, 'cowlblack', 3.45, .2, rows=14)
    cockpit(m, [(1.5, .1, .68), (1.1, .34, .98), (.6, .39, 1.18), (-1.2, .39, 1.18), (-2.6, .36, 1.04), (-3.2, .28, .78)], .58, [(-3.1, .3, .72), (-4.2, .22, .56)], (1.05, .4, -.2, -.8, -1.4, -2.0, -2.5), U); leg(m, (-2.9, 0, .9), (-3.9, 0, 1.08), .022, 'cowlblack'); leg(m, (-.9, 0, 1.15), (-1.0, 0, 1.8), .022, 'store')
    for k in (1, -1):
        w = pair(m, k, [((1.7, .45, -.55), (-1.75, .45, -.55), (1.55, 2.3, -.5), (-1.55, 2.3, -.5), (.46, .4)), ((1.55, 2.3, -.5), (-1.55, 2.3, -.5), (.78, 7.0, .12), (-.6, 7.0, .12), (.4, .14)), ((.78, 7, .12), (-.6, 7, .12), (.3, 7.7, .2), (-.3, 7.7, .2), (.14, .05))], U, D)
        w[1].patch(m, .0, .36, .74, .76, 'seam', lift=.02); w[1].patch(m, .4, .98, .75, .77, 'seam', lift=.02); w[0].patch(m, .97, .99, .02, .98, 'seam', lift=.02); w[1].patch(m, .0, .3, .0, .05, 'gold2', (1,), lift=.02); [sun(m, w[1].at(.72, .43, s, .03), (1, 0, 0), (0, 1, 0), .6, s > 0) for s in (1, -1)]; sun(m, (-3.7, k*.35, .16), (1, 0, 0), (0, 0, 1), .38); stacks(m, k, 1.75, .56, -.35, 1)
    tailplane(m, (-4.7, .1, .42), (-6.05, .1, .42), (-5.1, 2.7, .44), (-5.95, 2.7, .44), U, D); upright(m, (-4.3, 0, .5), (-6.5, 0, .32), (-5.35, 0, 1.85), (-6.35, 0, 1.75), (.14, .05), U, .56); m.poly([(-3.3, 0, .68), (-4.3, 0, .5), (-4.6, 0, .9)], U); return m
def prop3():
    """Three blades, a radius of one metre: view.rs sizes and turns it."""
    m = Model()
    for i in range(3): c, s = math.cos(i*math.tau/3), math.sin(i*math.tau/3); q = lambda r, w: (0, r*c-w*s, r*s+w*c); m.poly([q(.06, -.035), q(.5, -.085), q(.94, -.06), q(.94, .06), q(.5, .085), q(.06, .035)], 'propel'); m.poly([q(.94, -.06), q(1, -.03), q(1, .03), q(.94, .06)], 'lineyellow')
    return m
def bomb(l, r, mat='bomb', band=None): return store(l, r, mat, r*2.4, [(-l*.5+l*.26, l*.24, r*1.5)], .3, band=band)
def torpedo():
    """The Mark 13: a blunt steel fish with a wooden box round its tail."""
    m = Model(); c = lambda x, r: oval(x, 0, 0, r, r, r, 12, 2); loft(m, [c(2.05, .06), c(1.98, .2), c(1.8, .285), c(-1.2, .285), c(-1.75, .16), c(-2.05, .06)], 'store', [c(2.05, .06)]); loft(m, [c(.92, .292), c(.86, .292)], 'gold2')
    for a, b in ((0, 1), (1, 0)): [m.box((-2.1, min(s*a*.36-.32*b, s*a*.36+.32*b, s*a*.34), min(s*b*.36-.32*a, s*b*.36+.32*a, s*b*.34)), (-1.45, max(s*a*.36-.32*b, s*a*.36+.32*b, s*a*.34), max(s*b*.36-.32*a, s*b*.36+.32*a, s*b*.34)), 'bark') for s in (1, -1)]
    return m
def toilet():
    """What VA-25 hung on a Skyraider in 1965 to mark six million pounds dropped: a broken toilet from the ship, with a rack, tail fins and a fuse in the nose."""
    m = Model(); W = 'navywhite'; c = lambda z, x, a, b: [(x + a*np.cos(q), b*np.sin(q), z) for q in np.linspace(0, 2*np.pi, 14, endpoint=False)]
    loft(m, [c(-.38, .02, .22, .14), c(-.32, .02, .2, .13), c(-.2, .04, .13, .1), c(-.08, .1, .22, .17), c(0, .12, .27, .2), c(.04, .12, .27, .2)], W, [c(.04, .12, .27, .2)]); loft(m, [c(.042, .13, .19, .13), c(.05, .13, .19, .13)], 'seam', [c(.05, .13, .19, .13)])
    m.box((-.42, -.24, -.04), (-.2, .24, .34), W); m.box((-.44, -.26, .34), (-.18, .26, .39), W); m.box((-.2, .1, .24), (-.17, .19, .27), 'store'); m.box((.38, -.03, -.05), (.52, .03, .01), 'gold2'); [m.box(a, b, 'store') for a, b in (((-.75, -.02, -.1), (-.42, .02, .4)), ((-.75, -.28, .13), (-.42, .28, .17)))]; return m
def droptank(): m = Model(); c = lambda x, r: oval(x, 0, 0, r, r, r, 14, 2); loft(m, [c(1.35, .05), c(1.15, .2), c(.7, .32), c(-.2, .33), c(-.9, .2), c(-1.35, .04)], 'navywhite'); loft(m, [c(.31, .337), c(.27, .337)], 'seam'); return m

# ---- the big ones
def betty():
    """The G4M: a cigar with a glass nose, a gun in its tail and long pointed wings."""
    U, D = 'ijngreen', 'ijngrey'; m = big([(8.6, -.1, .5, .5, .5), (7.6, 0, .85, .85, .9), (5.6, .1, 1.05, 1.15, 1.15), (0, .15, 1.1, 1.2, 1.2), (-5, .25, .95, 1.05, 1.0), (-9, .4, .55, .62, .6), (-10.6, .45, .32, .36, .34)], U, D, [((3.0, 1.0, -.35), (-2.0, 1.0, -.35), (1.2, 7.5, .2), (-1.6, 7.5, .2), (.75, .4)), ((1.2, 7.5, .2), (-1.6, 7.5, .2), (.1, 12.1, .65), (-.9, 12.1, .65), (.4, .12))], [((-7.6, .3, .55), (-9.7, .3, .55), (-8.4, 4.4, .6), (-9.4, 4.4, .6), (.26, .1))], [((-7.0, 0, .9), (-10.0, 0, .8), (-8.9, 0, 3.7), (-10.1, 0, 3.6), (.26, .1))], (6.3, 3.4), ('b', (-5.5, .4, .8)))
    m.p = [q for q in m.p if q[3] not in ('mark', 'lower')]; c = lambda x, z, r: oval(x, 0, z, r, r, r, 20, 2.1); loft(m, [c(8.55, -.1, .52), c(9.0, -.12, .4), c(9.25, -.13, .18), c(9.32, -.13, .02)], 'canopy'); loft(m, [c(-10.55, .45, .33), c(-11.0, .45, .22)], 'canopy', [c(-11.0, .45, .22)]); leg(m, (-10.9, 0, .45), (-12.0, 0, .45), .05, 'cowlblack'); leg(m, (9.2, 0, -.13), (9.9, 0, -.2), .03, 'cowlblack'); m.box((-3.2, -.32, 1.2), (-1.6, .32, 1.62), 'canopy'); [m.box((-3.6, s*1.02-.06, .2), (-2.6, s*1.06+.06, .75), 'canopy') for s in (1, -1)]
    for s in (1, -1): engine(m, 3.6, s*3.25, -.1, 4.6, .78, U); cyl(m, (3.65, s*3.25, -.1), (3.95, s*3.25, -.1), .28, 'cowlblack', n=10, r2=.05); [sun(m, (.2, s*9.1, .42+h*.2), (1, 0, 0), (0, .995, .1), .75, h > 0) for h in (1, -1)]; sun(m, (-5.6, s*.98, .35), (1, 0, 0), (0, 0, 1), .62)
    return paint(m, 'silver', 'cowlblack')

# ---- ships: the origin is at the waterline amidships, the bow along +x
def shift(m, x=0, y=0, z=0): m.p = [(q[0], np.array(q[1])+[x, y, z], *q[2:]) for q in m.p]; return m
def paint(m, frm, to): m.p = [(*q[:3], to, *q[4:]) if q[0] == 'p' and q[3] == frm else q for q in m.p]; return m
def turret(m, x, y, z, s, mat, back=False, n=2, el=.12):
    d = -1 if back else 1; o = [(-1.5, -.8), (-1.1, -1.25), (.8, -1.25), (1.6, -.75), (1.6, .75), (.8, 1.25), (-1.1, 1.25), (-1.5, .8)]; prism(m, [(x+d*a*s, y+b*s) for a, b in o], [(x+d*a*s*.9, y+b*s*.86) for a, b in o], z, z+1.35*s, mat, 'panel'); [cyl(m, (x+d*1.4*s, y+b, z+.75*s), (x+d*5.2*s, y+b, z+.75*s+el*3.8*s), .13*s, mat, n=6) for b in ((-.45*s, .45*s) if n == 2 else (0,))]
def funnel(m, x, z, h, l, w, mat, rake=.18):
    n = 10; o = lambda a, k=1: [(a+l*k*math.cos(i*math.tau/n), w*k*math.sin(i*math.tau/n)) for i in range(n)]; prism(m, o(x), o(x-h*rake), z, z+h, mat, 'plate'); prism(m, o(x-h*rake, 1.05), o(x-h*rake-.3, 1.05), z+h, z+h+.9, 'cowlblack')
def tripod(m, x, z, h, w, mat): cyl(m, (x, 0, z), (x-.6, 0, z+h*1.35), .2, mat, n=5); [cyl(m, (x-w, s*w, z), (x-.35, 0, z+h), .14, mat, n=4) for s in (1, -1)]; m.box((x-.6, -2.4, z+h), (x-.4, 2.4, z+h+.15), mat); m.box((x-1.2, -1, z+h*.62), (x+.7, 1, z+h*.62+1.1), mat, 'ports')
def flags(m, x, z): cyl(m, (x, 0, z), (x-.6, 0, z+4.4), .06, 'cowlblack', n=4); m.box((x-3.6, -.03, z+2.6), (x-.5, .03, z+4.4), 'hinowhite'); [m.poly([(x-2+.6*math.cos(a), s*.05, z+3.5+.6*math.sin(a)) for a in (i*math.tau/10 for i in range(10))], 'hino') for s in (1, -1)]
def boats(m, xs, y, z, mat='hinowhite'): [prism(m, [(x-3, s*y-.8), (x+2.4, s*y-.8), (x+3.4, s*y), (x+2.4, s*y+.8), (x-3, s*y+.8)], [(x-3.1, s*y-1), (x+2.6, s*y-1), (x+3.8, s*y), (x+2.6, s*y+1), (x-3.1, s*y+1)], z, z+1.1, mat) for x in xs for s in (1, -1)]
def ijn_dd():
    """The Kagero class, which ran the Tokyo Express: one twin gun turret forward, two aft, two raked funnels and torpedo tubes."""
    M = 'ijnship'; m = Model(); s = hullform(m, 118, 5.4, 3.6, M, 1.12, 1.4, .8); paint(m, 'conc', 'lino'); prism(m, [(14, -4.4), (44, -3.4), (44, 3.4), (14, 4.4)], [(14, -4.4), (43, -3.2), (43, 3.2), (14, 4.4)], 3.6, 6.2, M, 'ports'); turret(m, 47, 0, s(47), 1.75, M)
    m.box((22, -3.2, 6.2), (33, 3.2, 9.2), M, 'ports'); prism(m, [(22, -2.8), (31, -2.8), (33, -1.4), (33, 1.4), (31, 2.8), (22, 2.8)], [(23, -2.6), (30.5, -2.6), (32.4, -1.3), (32.4, 1.3), (30.5, 2.6), (23, 2.6)], 9.2, 12, M, 'bridge'); cyl(m, (27, 0, 12), (27, 0, 14.2), 1.3, M, n=10); m.box((26.6, -2, 13), (27.4, 2, 13.5), M); tripod(m, 19, 6.2, 11, 1.6, M)
    funnel(m, 14, 3.6, 8.6, 2.3, 1.5, M, .22); funnel(m, -3, 3.6, 8.2, 1.9, 1.3, M, .22); [(m.box((x-1.6, -2.6, 4.3), (x+1.8, 2.6, 6.2), M, 'panel'), [cyl(m, (x-4, y, 5.2), (x+3.8, y, 5.2), .33, 'cowlblack', n=6) for y in (-1.2, -.4, .4, 1.2)], cyl(m, (x, 0, 3.6), (x, 0, 4.4), 1.6, M, n=10)) for x in (5.5, -12)]
    m.box((-34, -3.2, 3.6), (-17, 3.2, 6.1), M, 'ports'); tripod(m, -21, 6.1, 7, 1.3, M); turret(m, -30, 0, 6.1, 1.75, M, True); turret(m, -40, 0, 3.6, 1.75, M, True); [cyl(m, (-14, y, 6.2), (-13, y*1.2, 7.4), .12, 'cowlblack', n=4) for y in (3, -3)]; boats(m, (0, 9), 4.4, 4.6, M); [m.box((-56+i*1.2, 2*k-.5, 3.6), (-55.2+i*1.2, 2*k+.5, 4.6), 'cowlblack') for i in range(4) for k in (1, -1)]; flags(m, -56, 3.6); return m
def ijn_ca():
    """The Takao class: a castle of a bridge, three turrets forward and two aft, a great bent funnel and seaplanes amidships."""
    M = 'ijnship'; m = Model(); s = hullform(m, 204, 9.8, 6.2, M, 1.1, 2.6, .7); paint(m, 'conc', 'lino'); turret(m, 72, 0, s(72), 2.6, M); turret(m, 60, 0, s(60)+2.6, 2.6, M); cyl(m, (60, 0, s(60)-.3), (60, 0, s(60)+2.6), 3, M, n=12); turret(m, 48.5, 0, 6.6, 2.6, M, True)
    m.box((-42, -7.4, 6.2), (44, 7.4, 9.2), M, 'ports'); T = [(20, 42, 7.2, 9.2, 13), (21, 41, 6.6, 13, 16.5), (22, 40, 6, 16.5, 20), (24, 39, 5.4, 20, 23), (26, 37, 4.4, 23, 25.6)]
    for a, b, w, z0, z1 in T: prism(m, [(a, -w), (b-3, -w), (b, -w*.5), (b, w*.5), (b-3, w), (a, w)], [(a+.4, -w*.96), (b-3.4, -w*.96), (b-.6, -w*.48), (b-.6, w*.48), (b-3.4, w*.96), (a+.4, w*.96)], z0, z1, M, 'ports' if z0 in (9.2, 16.5) else 'bridge')
    cyl(m, (30, 0, 25.6), (30, 0, 28), 1.6, M, n=10); m.box((29.4, -4, 26.6), (30.6, 4, 27.4), M); funnel(m, 12, 9.2, 13.5, 4.6, 2.8, M, .38); funnel(m, -1, 9.2, 11.5, 2.3, 2, M, .1); tripod(m, 19, 9.2, 21, 2.4, M); tripod(m, -26, 9.2, 19, 2.4, M); cyl(m, (-24, 0, 12), (-10, 0, 21), .25, M, n=5)
    for k in (1, -1):
        [turret(m, x, k*7.2, 9.2, 1.05, M, x < 0) for x in (14, -4)]; m.box((-19, min(k*5, k*9), 9.2), (-7, max(k*5, k*9), 9.8), M); [cyl(m, (x, k*8.2, 7), (x+3, k*9.8, 7), .35, 'cowlblack', n=5) for x in (-28, -26.6)]; f = Model(); y = k*7                                    # a float plane on each catapult
        loft(f, [oval(x, 0, 1.6, w, w, w, 8) for x, w in ((3.2, .4), (1, .5), (-4, .12))], 'ijngreen'); [f.box((-.4, -5, z), (1.2, 5, z+.12), 'ijngreen') for z in (1.3, 2.6)]; f.box((-1.8, -.35, .1), (3.4, .35, .6), 'ijngrey'); f.poly([(-3, 0, 1.7), (-4.2, 0, 1.7), (-4.2, 0, 2.9), (-3.4, 0, 2.9)], 'ijngreen'); m.p += shift(f, -13, y, 9.8).p
    turret(m, -52, 0, 8.4, 2.6, M, True); cyl(m, (-52, 0, 6), (-52, 0, 8.4), 3, M, n=12); turret(m, -65, 0, 6.2, 2.6, M, True); m.box((-46, -5, 9.2), (-32, 5, 12), M, 'ports'); boats(m, (4,), 7.6, 9.4, M); flags(m, -98, 6.2); return m
def flightdeck(m, plan, z, mat, side, th=1.1):
    """A flat deck from (x, half-width) with its plates drawn across, and the edge below it."""
    for (a, w), (b, u) in zip(plan, plan[1:]):
        n = max(1, round((b-a)/14)); q = lambda t: (a+(b-a)*t, w+(u-w)*t)
        for i in range(n): (x0, w0), (x1, w1) = q(i/n), q((i+1)/n); m.poly([(x0, -w0, z), (x1, -w1, z), (x1, w1, z), (x0, w0, z)], mat, 'rib'); [m.poly([(x0, s*w0, z), (x1, s*w1, z), (x1, s*w1, z-th), (x0, s*w0, z-th)], side) for s in (1, -1)]
    [m.poly([(x, -w, z), (x, w, z), (x, w, z-th), (x, -w, z-th)], side) for x, w in (plan[0], plan[-1])]
def hangar(m, x0, x1, w, z0, z1, mat, n=9):
    """The open sides of an American hangar deck: dark gaps between the plates."""
    m.box((x0, -w, z0), (x1, w, z1), mat, 'plate'); L = (x1-x0)/n; [m.box((x0+i*L+L*.18, s*w-.06, z0+1.2), (x0+i*L+L*.82, s*w+.06, z1-1.0), 'cowlblack') for i in range(n) for s in (1, -1) if i % 3 != 1]
def dash(m, x0, x1, y, z, mat='linewhite', on=6, off=6, w=.35): [m.poly([(x, y-w, z), (min(x+on, x1), y-w, z), (min(x+on, x1), y+w, z), (x, y+w, z)], mat) for x in np.arange(x0, x1, on+off)]
def tubs(m, xs, y, z, mat): [(cyl(m, (x, s*y, z-1.4), (x, s*y, z+.2), 2.3, mat, n=10), [cyl(m, (x+o, s*y, z+.4), (x+o, s*(y+2.4), z+1.8), .1, 'cowlblack', n=4) for o in (-.4, .4)]) for x in xs for s in (1, -1)]
def bigdeck(m, plan, z, wires, lifts, num):
    dash(m, plan[0][0]+4, plan[-1][0]-4, 0, z+.04); [m.poly([(x-.1, -w, z+.06), (x+.1, -w, z+.06), (x+.1, w, z+.06), (x-.1, w, z+.06)], 'cowlblack') for x, w in wires]; [[m.poly(p, 'cowlblack') for p in ([(x-7, a, z+.05), (x+7, a, z+.05), (x+7, a+.25, z+.05), (x-7, a+.25, z+.05)], [(x-7, -a-.25, z+.05), (x+7, -a-.25, z+.05), (x+7, -a, z+.05), (x-7, -a, z+.05)], [(x-7, -a, z+.05), (x-6.8, -a, z+.05), (x-6.8, a, z+.05), (x-7, a, z+.05)], [(x+6.8, -a, z+.05), (x+7, -a, z+.05), (x+7, a, z+.05), (x+6.8, a, z+.05)])] for x, a in lifts]
    for k, ch in enumerate(num):                    # the number, read from astern
        for e in x_end(plan): [m.poly(p, 'deckmark') for p in digit(ch, e, (k-(len(num)-1)/2)*7, z+.05)]
add_ramps(deckmark=flat('8b98a0'))
x_end = lambda plan: (plan[0][0]+14, plan[-1][0]-26)
def digit(ch, x, y, z, h=9, w=4.6, t=1.1):
    seg = dict(zip('0123456789', ('abcdef', 'bc', 'abged', 'abgcd', 'fgbc', 'afgcd', 'afgedc', 'abc', 'abcdefg', 'abcdfg')))[ch]; at = dict(a=(1, 0, 1, 1), b=(.5, 1, 1, 1), c=(0, 1, .5, 1), d=(0, 0, 0, 1), e=(0, 0, .5, 0), f=(.5, 0, 1, 0), g=(.5, 0, .5, 1)); X = lambda u: x+u*h; V = lambda v: y+(v-.5)*w
    return [[(X(u0)-t/2, V(v0)-t/2, z), (X(u1)+t/2, V(v0)-t/2, z), (X(u1)+t/2, V(v1)+t/2, z), (X(u0)-t/2, V(v1)+t/2, z)] for u0, v0, u1, v1 in (at[g] for g in seg)]
def essex():
    """The Essex class as built: a straight wooden deck stained blue, 263 metres long and 17 above the water, the island on the right with one big funnel."""
    M = 'usnavy'; Z = 17.; m = Model(); hullform(m, 262, 14.2, 9.5, M, 1.05, 3, .8); hangar(m, -112, 98, 13.6, 9.5, Z-1, M, 15); paint(m, 'conc', 'deckblue'); plan = [(-131, 13.5), (-122, 16.5), (108, 16.5), (131, 12)]; flightdeck(m, plan, Z, 'deckblue', M); bigdeck(m, plan, Z, [(x, 14) for x in range(-104, -20, 9)], [(82, 7), (-70, 7)], '9')
    b = lambda x0, x1, y0, y1, z0, z1, mat=M, tex='ports': m.box((x0, y0, Z+z0), (x1, y1, Z+z1), mat, tex); b(-12, 24, 14.5, 20.5, 0, 3.4); b(-8, 20, 14.8, 20.2, 3.4, 6.6); b(4, 18, 14.6, 20.4, 6.6, 9.4, tex='bridge'); b(6, 16, 15.2, 19.8, 9.4, 12, tex='bridge'); b(-9, 3, 15.2, 19.8, 6.6, 16.5, tex='plate'); b(-8.6, 2.6, 15.6, 19.4, 16.5, 17.3, 'cowlblack', None); b(-16, -12, 16, 20, 0, 5, tex='panel')
    mst = Model(); tripod(mst, 9, 0, 13, 2, M); m.p += shift(mst, 0, 17.5, Z+12).p; m.box((6, 14.6, Z+22), (6.4, 20.4, Z+26.4), 'cowlblack', 'rib'); cyl(m, (11, 17.5, Z+12), (11, 17.5, Z+14.4), 1.5, M, n=10)
    for x in (32, 41, -22, -31): turret(m, x, 17.6, Z, 1.5, M, x < 0)                                 # five-inch guns before and behind the island
    [turret(m, x, -18.4, Z-3, 1.0, M, x < 0, 1) for x in (84, 76, -84, -92)]; tubs(m, (60, 48, -48, -60), 17.6, Z-1.2, M); [m.box((x-6, min(s*14, s*17), Z-3), (x+6, max(s*14, s*17), Z-2.4), M) for x in (80, -88) for s in (1, -1)]; return m
def cve():
    """The Sangamon class: an oil tanker given a flight deck, with openings along its sides and a small island. Two of them worked off the Solomons in 1943."""
    M = 'usnavy'; Z = 12.8; m = Model(); hullform(m, 168, 11.4, 5.6, M, 1.05, 3, .85); hangar(m, -66, 56, 10.8, 5.6, Z-1, M, 12); paint(m, 'conc', 'deckblue'); plan = [(-79, 11), (-74, 13), (68, 13), (76, 10.5)]; flightdeck(m, plan, Z, 'deckblue', M); bigdeck(m, plan, Z, [(x, 11) for x in range(-62, -14, 7)], [(44, 6), (-30, 6)], '27')
    b = lambda x0, x1, y0, y1, z0, z1, mat=M, tex='ports': m.box((x0, y0, Z+z0), (x1, y1, Z+z1), mat, tex); b(36, 46, 11.6, 15, -2, 3); b(37, 45.4, 11.4, 15.2, 3, 5.6, tex='bridge'); s = Model(); tripod(s, 40, 0, 9, 1.2, M); m.p += shift(s, 0, 13.3, Z+5.6).p
    [m.box((x-2, min(k*11, k*13.6), Z-5), (x+2, max(k*11, k*13.6), Z-3), 'cowlblack') for x in (-46, -54) for k in (1, -1)]; tubs(m, (58, 26, 12, -10, -40), 13.8, Z-1, M); turret(m, -80, 0, 6, 1.0, M, True, 1); return m
def ijn_cv():
    """The Shokaku class: a narrow wooden deck held up on posts at both ends, a small island well forward and two funnels bent down over the right side."""
    M = 'ijnship'; Z = 14.5; m = Model(); hullform(m, 250, 13, 8, M, 1.12, 3, .7); paint(m, 'conc', 'lino'); m.box((-100, -11.8, 8), (88, 11.8, Z-1), M, 'ports'); plan = [(-121, 12), (-108, 14.5), (92, 14.5), (118, 9)]; flightdeck(m, plan, Z, 'ijndeck', M); [cyl(m, (x, s*y, 8), (x, s*y, Z-1), .4, M, n=6) for x, y in ((108, 7), (98, 9), (-108, 9), (-116, 8)) for s in (1, -1)]
    [dash(m, -116, 112, y, Z+.04, on=40, off=0, w=.2) for y in (-6, 0, 6)]; [m.poly([(x-.1, -12, Z+.06), (x+.1, -12, Z+.06), (x+.1, 12, Z+.06), (x-.1, 12, Z+.06)], 'cowlblack') for x in range(-96, -24, 9)]; [m.poly([(-119+i*2.4, s*9.5, Z+.05), (-117.8+i*2.4, s*9.5, Z+.05), (-117.8+i*2.4, s*11.6, Z+.05), (-119+i*2.4, s*11.6, Z+.05)], 'hino' if i % 2 else 'linewhite') for i in range(5) for s in (1, -1)]; [[m.poly(p, 'cowlblack') for p in ([(x-6.5, a, Z+.05), (x+6.5, a, Z+.05), (x+6.5, a+.25, Z+.05), (x-6.5, a+.25, Z+.05)], [(x-.12+6.5, -7, Z+.05), (x+.12+6.5, -7, Z+.05), (x+.12+6.5, 7, Z+.05), (x-.12+6.5, 7, Z+.05)], [(x-6.6, -7, Z+.05), (x-6.4, -7, Z+.05), (x-6.4, 7, Z+.05), (x-6.6, 7, Z+.05)])] for x in (70, 0, -72) for a in (7, -7.2)]
    b = lambda x0, x1, y0, y1, z0, z1, mat=M, tex='ports': m.box((x0, y0, Z+z0), (x1, y1, Z+z1), mat, tex); b(40, 54, 13, 18, -3, 5); b(41, 53, 12.8, 18.2, 5, 8, tex='bridge'); b(44, 51, 13.6, 17.4, 8, 10.4, tex='bridge'); s = Model(); tripod(s, 41, 0, 9, 1.4, M); m.p += shift(s, 0, 15.5, Z+8).p
    for x in (18, 4): cyl(m, (x, 13, Z-4), (x-2, 19, Z-4.4), 2.4, M, 'plate', n=10); cyl(m, (x-2, 19, Z-4.4), (x-3, 21.4, Z-7.4), 2.4, M, n=10); cyl(m, (x-3, 21.4, Z-7.4), (x-3.1, 21.7, Z-7.8), 2.2, 'cowlblack', n=10)
    [turret(m, x, s*16.6, Z-3, 1.0, M, x < 0) for x in (78, 70, -62, -70) for s in (1, -1)]; [m.box((x-7, min(s*12, s*18), Z-3.8), (x+7, max(s*12, s*18), Z-3), M) for x in (74, -66) for s in (1, -1)]; tubs(m, (32, -20, -38), 15.4, Z-1.4, M); return m
def maru():
    """A cargo ship of the convoys: bridge and funnel in the middle, two holds each way, masts with derricks and a gun aft."""
    M = 'merchant'; m = Model(); hullform(m, 128, 8.6, 6.4, M, 1.05, 2, .8); paint(m, 'conc', 'ijndeck'); m.box((-60, -6.6, 6.4), (-48, 6.6, 9), M, 'ports'); m.box((46, -5.4, 7.4), (58, 5.4, 10), M, 'ports'); m.box((-12, -7.8, 6.4), (12, 7.8, 9.4), M, 'ports'); m.box((-9, -7, 9.4), (11, 7, 12.2), M, 'ports'); m.box((3, -7.4, 12.2), (10.6, 7.4, 15), M, 'bridge'); funnel(m, -3, 12.2, 8, 2, 1.7, 'cowlblack', .05); boats(m, (-5,), 7, 12.4)
    for x in (30, -31): cyl(m, (x, 0, 6.4), (x, 0, 25), .36, 'ijndeck', n=6); m.box((x-.2, -3.4, 18), (x+.2, 3.4, 18.4), 'ijndeck'); [(cyl(m, (x, k*1.2, 9), (x+d*13, k*2.4, 19), .17, 'ijndeck', n=4), m.box((min(x+d*3, x+d*13), -3.4, 6.4), (max(x+d*3, x+d*13), 3.4, 7.8), 'khaki', 'cloth')) for d in (1, -1) for k in (1, -1)]
    [m.box((x, k*4.4, 6.4), (x+4, k*4.4+k*.01+1.8 if k > 0 else k*4.4+1.8, 8.4), 'khaki', 'cloth') for x in (22, 36, -24, -42) for k in (1, -1.4)]; turret(m, -55, 0, 9, .8, M, True, 1); flags(m, -61, 9); return m
def barge():
    """The Daihatsu: a 14 metre landing boat with a ramp at its bow, a small shield for the helmsman and soldiers under a sheet."""
    M = 'jungle'; m = Model(); st = [(7.2, 1.05, 1.75), (5.4, 1.5, 1.35), (0, 1.68, 1.15), (-5, 1.6, 1.2), (-7.3, 1.2, 1.4)]
    for s in (1, -1):
        for (a, w, h), (b, u, g) in zip(st, st[1:]): m.poly([(a, s*w, h), (b, s*u, g), (b, s*u*.82, -.5), (a, s*w*.7, -.4)], M, 'plate'); m.poly([(a, s*w, h), (b, s*u, g), (b, s*(u-.16), g), (a, s*(w-.16), h)], M); m.poly([(a, s*(w-.16), h), (b, s*(u-.16), g), (b, s*(u-.36), .35), (a, s*(w-.36), .35)], 'cowlblack')
    m.poly([(7.2, -1.05, 1.75), (7.2, 1.05, 1.75), (6.3, .85, -.4), (6.3, -.85, -.4)], M, 'rib'); m.poly([(-7.3, -1.2, 1.4), (-7.3, 1.2, 1.4), (-7.0, .95, -.5), (-7.0, -.95, -.5)], M); m.poly([(6.6, -.95, .4), (6.6, .95, .4), (-3.4, 1.4, .4), (-3.4, -1.4, .4)], 'bark', 'board'); m.box((-7, -1.15, .9), (-3.4, 1.15, 1.15), M, 'panel'); m.box((-4.6, -.7, 1.15), (-4.5, .7, 2.3), M); m.box((-6.4, -.6, 1.15), (-5.2, .6, 1.6), M, 'rib')
    a = [math.pi*i/6 for i in range(7)]; [m.poly([(-3, 1.4*math.cos(t), .9+.9*math.sin(t)), (1.4, 1.4*math.cos(t), .9+.9*math.sin(t)), (1.4, 1.4*math.cos(u), .9+.9*math.sin(u)), (-3, 1.4*math.cos(u), .9+.9*math.sin(u))], 'khaki', 'cloth') for t, u in zip(a, a[1:])]; [m.box((x-.18, y-.18, .4), (x+.18, y+.18, 1.6), 'khaki') for x in (2.2, 3.1, 4, 4.9) for y in (-.7, 0, .7)]; cyl(m, (-6.9, 0, 1.4), (-7, 0, 3), .04, 'cowlblack', n=4); return m

# ---- on the ground; the origin is on the ground in the middle
def soldier(m, x, y, z=0, sit=False):
    h = .45 if sit else .85; [cyl(m, (x+(.4 if sit else 0), y+s*.1, z), (x, y+s*.1, z+h), .085, 'palmleaf', n=4) for s in (1, -1)]; cyl(m, (x, y, z+h), (x, y, z+h+.55), .19, 'khaki', n=6, r2=.2); cyl(m, (x, y, z+h+.55), (x, y, z+h+.78), .1, 'face', n=6); cyl(m, (x, y, z+h+.7), (x, y, z+h+.92), .15, 'jungle', n=8, r2=.09)
def aagun():
    """The 25 mm Type 96 with two barrels in a ring of logs and sandbags."""
    m = Model(); [m.box((-1.3*abs(c)-.12, -1.3*abs(s)-.12, 0), (1.3*abs(c)+.12, 1.3*abs(s)+.12, .22), 'ijnship') for c, s in ((1, 0), (0, 1))]; cyl(m, (0, 0, .2), (0, 0, .8), .45, 'ijnship', n=10, r2=.35); e = math.radians(48); c, s = math.cos(e), math.sin(e); P = lambda t, y=0: (t*c-.1, y, 1.25+t*s)
    for y in (.17, -.17): cyl(m, P(-.7, y), P(.5, y), .1, 'ijnship', n=6); cyl(m, P(.5, y), P(1.9, y), .045, 'cowlblack', n=6); cyl(m, P(1.85, y), P(2.05, y), .07, 'cowlblack', n=6); m.box((-.12, y-.06, 1.6), (.12, y+.06, 2.0), 'cowlblack')
    [m.box((-.35, y-.04, .7), (.3, y+.04, 1.5), 'ijnship') for y in (.36, -.36)]; m.box((-.9, .4, .75), (-.5, .75, .82), 'ijnship'); soldier(m, -.7, .57, .35, True); soldier(m, -.7, -.62, .35, True); soldier(m, .3, 1.5); soldier(m, -1.7, -1.2); [m.box((x, y, 0), (x+.6, y+.35, .35), 'bark') for x, y in ((-2.1, .9), (-2.0, 1.4), (1.2, -1.7))]; n = 14
    for i in range(n):
        if i == 6: continue
        a, b = (math.tau*k/n for k in (i, i+1)); q = lambda t, r, z: (math.cos(t)*r, math.sin(t)*r, z); m.poly([q(a, 2.9, 0), q(b, 2.9, 0), q(b, 2.95, .95), q(a, 2.95, .95)], 'bark', 'board'); m.poly([q(a, 2.95, .95), q(b, 2.95, .95), q(b, 3.6, .9), q(a, 3.6, .9)], 'khaki', 'bags'); m.poly([q(a, 3.6, .9), q(b, 3.6, .9), q(b, 4.7, 0), q(a, 4.7, 0)], 'leaf2')
    return m
def type95():
    """The Type 95 Ha-Go: small and tall, four wheels a side, a round turret with a short 37 mm gun."""
    m = Model(); tracks(m, -2.1, 2.1, .88, .28, .95, 4, 'jungle'); prism(m, rect(-1.9, 1.7, .74), rect(-1.9, 1.5, .74), .35, .95, 'jungle', 'camo'); prism(m, [(-1.95, -1.0), (1.0, -1.0), (1.5, -.6), (1.5, .6), (1.0, 1.0), (-1.95, 1.0)], [(-1.7, -.78), (.75, -.78), (1.1, -.5), (1.1, .5), (.75, .78), (-1.7, .78)], .95, 1.5, 'jungle', 'camo'); m.poly([(1.7, -.7, .4), (2.0, -.7, .7), (2.0, .7, .7), (1.7, .7, .4)], 'jungle')
    cyl(m, (-.05, .12, 1.5), (-.05, .12, 2.05), .68, 'jungle', 'camo', 12, .58); cyl(m, (-.25, .12, 2.05), (-.25, .12, 2.25), .28, 'jungle', n=10); cyl(m, (.5, .12, 1.78), (1.75, .12, 1.8), .055, 'cowlblack', n=6); cyl(m, (1.3, -.45, 1.2), (1.75, -.45, 1.2), .04, 'cowlblack', n=5); cyl(m, (-.6, -.2, 1.85), (-1.0, -.35, 1.9), .035, 'cowlblack', n=5); [cyl(m, (-1.6, s*.86, 1.15), (-.6, s*.86, 1.15), .1, 'rust', n=6) for s in (1, -1)]; ground.star(m, (1.28, .1, 1.24), .12, 1, 'gold2'); return m
def palmhut():
    """A hut of poles and palm leaves on short stilts."""
    m = Model(); [cyl(m, (x, y, 0), (x, y, 2.7), .11, 'bark', n=5) for x in (-3.4, 0, 3.4) for y in (-2.1, 2.1)]; m.box((-3.5, -2.2, .55), (3.5, 2.2, .7), 'bark', 'board'); m.box((-3.4, -2.1, .7), (3.4, 2.1, 2.5), 'palmleaf', 'tiles'); [m.box((x, s*2.1-.05, 1.2), (x+1.1, s*2.1+.05, 2.0), 'cowlblack') for x in (-2.4, 1.2) for s in (1, -1)]; m.box((3.36, -.5, .7), (3.46, .5, 2.3), 'cowlblack'); [m.box((3.5+i*.35, -.6, 0), (3.85+i*.35, .6, .5-i*.22), 'bark') for i in range(2)]
    for s in (1, -1): m.poly([(-4.2, s*3.0, 2.1), (4.2, s*3.0, 2.1), (3.9, 0, 4.5), (-3.9, 0, 4.5)], 'palmleaf', 'tiles')
    [m.poly([(s*3.4, -2.1, 2.5), (s*3.4, 2.1, 2.5), (s*3.6, 0, 4.4)], 'palmleaf', 'tiles') for s in (1, -1)]; cyl(m, (-4.1, 0, 4.5), (4.1, 0, 4.5), .14, 'bark', n=5); return m

MODELS = dict(f4u=f4u, f6f=f6f, f4f=f4f, sbd=sbd, sb2c=sb2c, tbf=tbf, p38=p38, zero=zero, d3a=d3a, b5n=b5n, prop3=prop3, brakesbd=brakesbd, brakesb2c=brakesb2c, brakeval=brakeval, flapsval=flapsval, gear38=gear38,
    gearf4u=lambda: mains(1.0, 1.85, .4, (2.0, -.95), -5.1, 'navywhite'), gearf6f=lambda: mains(1.15, 1.75, .4, (1.75, -.7), -5.4, 'navywhite'), gearsbd=lambda: mains(1.2, 1.5, .38, (1.7, -.7), -5.6, 'navywhite', back=.3), gearsb2c=lambda: mains(1.35, 1.95, .42, (1.95, -.6), -6.0, 'navywhite'), geartbf=lambda: mains(1.4, 1.65, .42, (1.9, -.4), -6.3, 'navywhite'), gearzero=lambda: mains(.95, 1.7, .3, (1.7, -.55), -5.0, 'ijngrey', w=.17), gearb5n=lambda: mains(1.2, 1.6, .38, (1.75, -.7), -5.7, 'ijngrey'),
    s3w=lambda: bomb(1.75, .18, band='gold2'), s8w=droptank, s12=lambda: bomb(1.0, .105, band='gold2'), s13=lambda: bomb(2.0, .235, band='gold2'), s14=torpedo, toilet=toilet, betty=betty, ijn_dd=ijn_dd, ijn_ca=ijn_ca, ijn_cv=ijn_cv, essex=essex, cve=cve, maru=maru, barge=barge, aagun=aagun, type95=type95, palmhut=palmhut)
def gearf4f():
    """Cranked down by hand: the wheels come out of the fuselage on bent legs, close together."""
    m = Model()
    for s in (1, -1): z = stand(1.0)+.34; leg(m, (1.05, s*.5, -.6), (1.0, s*.86, z), .06); leg(m, (.5, s*.45, -.65), (.95, s*.82, z+.1), .04); leg(m, (1.0, s*.66, -.35), (1.0, s*.85, z+.2), .045); wheel(m, 1.0, s*.98, z, .34, .19)
    tailwheel(m, -4.6); return m
MODELS['gearf4f'] = gearf4f
# ---- the rescue and the escort
SEA = ('deckblue', 'deckblue', 'navywhite')
def nacelle(m, x, y, z, l, r, mat, low):
    """A radial engine in its cowling, closing to a point behind."""
    s = Model(); c = lambda a, q, dz=0: oval(a, 0, z+dz, q, q, q, 20, 2); loft(s, [c(x, r), c(x-.5, r*1.06), c(x-1.2, r), c(x-l*.6, r*.8), c(x-l, r*.12)], lambda i, k: mat if i < k/2 else low, [c(x-l, r*.12)]); radial(s, lambda a: c(a, r), x, r, mat, x+.5, z=z); m.p += shift(s, y=y).p
def pby(down=False):
    """The PBY-5 Catalina: a boat hull with a step, one long wing on a pillar with both engines on it, and glass blisters at the waist. The floats fold up to be the wing tips; `down` is how it sits on the water."""
    U, S, D = SEA; m = Model(); ring = fuse(m, [(7.3, .15, .12, .2, .3), (6.9, .1, .62, .62, .85), (5.6, .05, 1.05, .95, 1.35), (3.6, 0, 1.5, 1.1, 1.55), (0, 0, 1.55, 1.15, 1.6), (-2.0, 0, 1.5, 1.15, 1.6), (-2.1, 0, 1.48, 1.15, 1.3), (-5.2, .15, 1.15, 1.05, 1.0), (-8.4, .55, .62, .72, .7), (-10.6, .95, .3, .42, .4), (-12.1, 1.15, .1, .2, .2)], SEA, sq=2.3); fleet.lines(m, ring, (4.6, 1.6, -3.4, -6.6))
    loft(m, [oval(x, 0, .95, w, h, .1, 16, 2.6) for x, w, h in ((5.0, .5, .1), (4.4, .85, .62), (3.2, .95, .72), (2.6, .8, .3))], 'canopy'); [m.box((x-.03, -.9, 1.0), (x+.03, .9, 1.7), U) for x in (4.35, 3.75)]; loft(m, [oval(x, 0, .55, w, h, .1, 14, 2) for x, w, h in ((6.75, .2, .1), (6.35, .42, .55), (5.85, .4, .5), (5.6, .2, .2))], 'canopy'); leg(m, (6.6, 0, 1.0), (7.5, 0, 1.15), .035, 'cowlblack')
    for k in (1, -1):
        loft(m, [oval(x, k*1.05, .5, w, h, h, 14, 2) for x, w, h in ((-3.3, .1, .15), (-3.65, .42, .55), (-4.3, .55, .74), (-4.95, .42, .58), (-5.3, .1, .15))], 'canopy'); m.box((-4.33, min(k*.6, k*1.62), .45), (-4.27, max(k*.6, k*1.62), .55), U); leg(m, (-4.3, k*1.4, .55), (-4.6, k*2.5, .5), .045, 'cowlblack')
        w = pair(m, k, [((1.7, 0, 2.55), (-2.85, 0, 2.55), (1.7, 4.6, 2.65), (-2.85, 4.6, 2.65), (.72, .7)), ((1.7, 4.6, 2.65), (-2.85, 4.6, 2.65), (.75, 14.6, 2.95), (-1.75, 14.6, 2.95), (.7, .24))], U, D); w[1].patch(m, .2, .97, .74, .755, 'seam', lift=.02); w[1].patch(m, .02, .98, .06, .09, 'cowlblack', lift=.02); usa(m, w[1].at(.52, .45, 1 if k < 0 else -1, .03), (0, 1, 0), (1, 0, 0), .85); usa(m, (-6.6, k*.98, .5), (1, 0, 0), (0, 0, 1), .55)
        nacelle(m, 2.75, k*2.15, 2.62, 4.6, .66, U, D); [leg(m, (x, k*1.2, .7), (x-.1, k*4.5, 2.45), .07, U) for x in (.9, -1.4)]                                          # struts from the hull to the wing
        hull = [oval(x, 0, 0, a, b, c, 12, 2.2) for x, a, b, c in ((1.35, .05, .1, .1), (.9, .26, .26, .34), (0, .33, .3, .42), (-.9, .26, .26, .26), (-1.7, .05, .1, .08))]
        f = Model(); loft(f, hull, lambda i, n: U if i < n/2 else D)
        if down: m.p += shift(f, -.4, k*13.0, -.62).p; [leg(m, (x, k*13.0, -.4), (x-.05, k*(13.0+d), 2.8), .06, U) for x, d in ((.2, .1), (-1.0, .1), (-.4, -2.2))]
        else: m.p += [(q[0], np.array(q[1])[:, [0, 2, 1]]*[1, -k, 1]+[-.45, k*14.85, 2.97], *q[2:]) for q in f.p]            # the keel turns outwards
        pair(m, k, [((-9.3, .05, 2.45), (-11.6, .05, 2.45), (-9.7, 4.6, 2.5), (-11.3, 4.6, 2.5), (.26, .1))], U, D)[0].patch(m, .04, .97, .6, .62, 'seam', lift=.02)
    o = [(-1.8, .42), (-2.5, 0), (-1.8, -.42), (1.0, -.3), (1.35, 0), (1.0, .3)]; prism(m, o, o, .9, 2.5, U)
    upright(m, (-8.4, 0, 1.15), (-12.0, 0, 1.25), (-10.3, 0, 4.2), (-11.9, 0, 4.2), (.3, .1), U, .55); cyl(m, (-.3, 0, 2.9), (-.5, 0, 3.9), .04, 'cowlblack', n=4); leg(m, (-.5, 0, 3.8), (-11.0, 0, 4.2), .015, 'cowlblack'); return m
def b25(strafer=False):
    """The B-25D Mitchell: a deep square body, a gull wing, two fins and a glass nose, with its gun turret towards the tail."""
    U, S, D = ARMY; m = Model(); ring = fuse(m, [(5.2, -.1, .6, .62, .72), (4.4, -.02, .68, .8, .86), (2.6, 0, .72, .95, .98), (-1.6, 0, .72, .95, 1.0), (-4.6, .08, .66, .82, .86), (-7.4, .3, .5, .58, .55), (-9.2, .45, .34, .42, .36), (-9.6, .47, .22, .3, .26)], ARMY, sq=2.7); fleet.lines(m, ring, (4.3, 1.4, -2.6, -5.6)); m.poly([(1.2, -.02, -1.0), (-1.6, -.02, -1.02), (-1.6, .02, -1.02), (1.2, .02, -1.0)], 'seam')
    c = lambda x, z, w, h: oval(x, 0, z, w, h, h*1.05, 20, 2.3); g = [c(5.2, -.12, .61, .64), c(5.8, -.16, .53, .55), c(6.25, -.2, .36, .38), c(6.45, -.22, .12, .14)]; loft(m, g, (lambda i, k: U if i < k/2 else D) if strafer else 'canopy', g[-1:])
    if strafer: [leg(m, (5.9, y, z), (6.75, y, z), .035, 'cowlblack') for y in (.16, -.16) for z in (-.05, -.38)]; [(loft(m, [oval(x, s*.86, -.32, w, h, h, 10, 2.4) for x, w, h in ((3.3, .05, .1), (3.0, .16, .3), (1.6, .16, .3), (1.1, .04, .08))], U), [leg(m, (3.1, s*.92, z), (3.9, s*.92, z), .035, 'cowlblack') for z in (-.18, -.46)]) for s in (1, -1)]      # guns in the nose and in blisters on the cheeks
    else: [loft(m, [c(x, z, w, h), c(x-.05, z, w, h)], U) for x, z, w, h in ((5.24, -.12, .63, .66), (5.82, -.16, .55, .57))]; [leg(m, (5.9, 0, z), (6.95, 0, z-.05), .035, 'cowlblack') for z in (-.2, -.42)]
    cockpit(m, [(4.55, .3, .74), (4.05, .55, 1.28), (3.3, .58, 1.36), (2.5, .5, 1.12), (2.2, .4, .96)], .7, [], (4.05, 3.35), U)
    t = lambda z, r: [(-3.9+r*math.cos(a), r*math.sin(a), z) for a in (i*math.tau/14 for i in range(14))]; cyl(m, (-3.9, 0, .8), (-3.9, 0, .98), .56, U, n=14); loft(m, [t(.98, .52), t(1.2, .5), t(1.4, .34), t(1.48, .1)], 'canopy', [t(1.48, .1)]); [leg(m, (-4.0, y, 1.16), (-5.3, y, 1.26), .04, 'cowlblack') for y in (.16, -.16)]; loft(m, [oval(x, 0, .5, r, r, r, 14, 2) for x, r in ((-9.3, .3), (-9.8, .24), (-10.0, .08))], 'canopy')
    for k in (1, -1):
        m.box((-6.3, min(k*.5, k*.62), .15), (-5.5, max(k*.5, k*.62), .62), 'canopy')
        w = pair(m, k, [((1.85, .6, -.1), (-2.1, .6, -.1), (1.6, 3.1, .22), (-1.75, 3.1, .22), (.66, .56)), ((1.6, 3.1, .22), (-1.75, 3.1, .22), (.55, 9.7, .2), (-.85, 9.7, .2), (.56, .18)), ((.55, 9.7, .2), (-.85, 9.7, .2), (.2, 10.25, .22), (-.6, 10.25, .22), (.18, .06))], U, D); w[1].patch(m, .4, .98, .74, .76, 'seam', lift=.02); w[1].patch(m, .02, .38, .72, .74, 'seam', lift=.02); usa(m, w[1].at(.6, .45, 1 if k < 0 else -1, .03), (0, 1, 0), (1, 0, 0), .72); usa(m, (-6.9, k*.57, .35), (1, 0, 0), (0, 0, 1), .42)
        nacelle(m, 3.3, k*2.75, .0, 6.6, .74, U, D); [m.box((1.9-i*.18, k*2.75-.8, .25), (2.0-i*.18, k*2.75+.8, .33), 'soot') for i in range(2)]
        pair(m, k, [((-7.7, 0, .78), (-9.3, 0, .78), (-7.75, 3.35, .82), (-9.1, 3.35, .82), (.2, .12))], U, D)[0].patch(m, .05, .95, .62, .64, 'seam', lift=.02)
        s = Model(); q = [(-7.35, .3), (-7.75, 1.7), (-8.2, 2.05), (-8.9, 2.05), (-9.45, 1.5), (-9.5, .2), (-9.0, -.25), (-7.9, -.2)]
        for h in (.055, -.055): s.poly([(a, h, b) for a, b in q], U)
        for a, b in zip(q, q[1:]+q[:1]): s.poly([(a[0], .055, a[1]), (b[0], .055, b[1]), (b[0], -.055, b[1]), (a[0], -.055, a[1])], U)
        [s.poly([(-8.72, h, 1.95), (-8.7, h, -.15), (-8.75, h, -.15), (-8.77, h, 1.95)], 'seam') for h in (.065, -.065)]; m.p += shift(s, y=k*3.4).p
    return m
def raft():
    """One man, one yellow rubber boat. The origin is on the water."""
    m = Model(); n = 16; o = lambda i, k=1.: (.92*k*math.cos(i*math.tau/n), .52*k*math.sin(i*math.tau/n)); loft(m, [[(o(i)[0]+.17*math.cos(b)*math.cos(i*math.tau/n), o(i)[1]+.17*math.cos(b)*math.sin(i*math.tau/n), .13+.17*math.sin(b)) for b in (q*math.tau/8 for q in range(8))] for i in range(n+1)], 'jyellow'); m.poly([(*o(i, .95), .07) for i in range(n)], 'jyellow'); cyl(m, (.1, -.45, .2), (.1, .45, .2), .09, 'jyellow', n=6)
    for s in (1, -1): cyl(m, (-.42, s*.12, .2), (.22, s*.16, .42), .1, 'khaki', n=6); cyl(m, (.22, s*.16, .42), (.62, s*.14, .16), .08, 'khaki', n=6); m.box((.55, s*.14-.06, .08), (.8, s*.14+.06, .26), 'brown')
    cyl(m, (-.45, 0, .15), (-.55, 0, .72), .2, 'khaki', n=8, r2=.19); m.box((-.5, -.17, .36), (-.3, .17, .7), 'jyellow'); cyl(m, (-.55, 0, .72), (-.54, 0, .8), .07, 'face', n=6); loft(m, [oval(x, 0, .92, r, r*1.1, r*1.2, 10, 2) for x, r in ((-.66, .03), (-.62, .09), (-.53, .12), (-.44, .09), (-.4, .03))], 'face'); loft(m, [oval(x, 0, .97, r, r*1.05, r*.4, 10, 2) for x, r in ((-.7, .04), (-.64, .11), (-.54, .135), (-.47, .11))], 'brown')
    cyl(m, (-.52, .2, .66), (-.42, .42, .95), .06, 'khaki', n=6); cyl(m, (-.42, .42, .95), (-.4, .4, 1.25), .05, 'khaki', n=6); m.box((-.45, .35, 1.24), (-.35, .45, 1.36), 'face'); cyl(m, (-.52, -.2, .66), (-.3, -.36, .42), .06, 'khaki', n=6); cyl(m, (-.3, -.36, .42), (-.02, -.42, .34), .05, 'khaki', n=6); return m       # he waves
MODELS.update(pby=pby, pbyw=lambda: pby(True), b25=b25, b25s=lambda: b25(True), raft=raft)

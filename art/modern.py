"""The aircraft of the modern wars, for the outside view. Metres, nose along +x, +y is the right wing, the wheels touch the ground at z = -1.97. Lengths and spans are the real ones."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, star, leg, f18 as hornet
from red import pla, body, cockpit, j11
from fleet import trunk, nozzle, plate, lines, nose, flaps, speckle, legs, f16 as viper, f15 as eagle, a4 as skyhawk, mig31
from polar import star5
add_ramps(f414=ramp('1c1a1a', '3c3835', '5d5650', '877d72'), f414b=ramp('181717', '322f2d', '4e4844', '736a62'), f414in=ramp('0c0b0c', '1a1717', '2b2624', '40362f'), raptor=ramp('2b333a', '55626b', '7d8a92', 'b4bfc3'), raptordk=ramp('20272e', '414d56', '64717a', '98a4aa'), light2=ramp('272d32', '50595e', '737d81', 'a3adae'), light2dk=ramp('22272c', '444c51', '636c71', '8f999c'), light2dn=ramp('30373c', '626d72', '88949a', 'b6c0c2'), rhino=ramp('343d45', '6d7a83', '98a5ab', 'cdd5d5'), rhinodn=ramp('3e474e', '7d8a91', 'a9b5b9', 'dbe1df'),
          ching=ramp('313a42', '63707a', '8b98a0', 'bcc7ca'), mirageup=ramp('2a3743', '516676', '7a909f', 'adbfc8'), miragedn=ramp('3d4950', '7c8b93', 'a9b7bc', 'd9e0df'), harrier=ramp('2b3134', '555f62', '7e898a', 'b0babb'), seaharr=ramp('1f2a33', '3d5060', '5c7284', '8ea2b0'), dragon=ramp('23292e', '485258', '6c777c', '9ba6a8'), dragondn=ramp('343b40', '6a757a', '929d9f', 'c0c9c8'),
          firebird=ramp('2f383e', '5f6c73', '87949a', 'b8c3c5'), typhoongrey=ramp('363e43', '717c81', '9ca7aa', 'cdd4d3'), rafalegrey=ramp('30383e', '66727a', '8f9ca3', 'c2ccce'), gripengrey=ramp('333b41', '6b777e', '95a1a6', 'c6cfd0'), tonka=ramp('2d3439', '5e696e', '868f92', 'b8bfbf'), felon=ramp('28323b', '536572', '7f93a0', 'b5c3ca'), felondn=ramp('38444c', '76868f', 'a3b1b7', 'd4dcdc'), felondk=ramp('1d252d', '3a4853', '586974', '8b9aa3'),
          strikegrey=ramp('1e252b', '3c474f', '5b6870', '8b979c'), flanker35=ramp('16222c', '2c4252', '4a6476', '7c95a4'), flank34=ramp('1d2c3a', '3a5a72', '6288a2', '9cbacb'), flank34dn=ramp('394c5a', '7395a8', 'a5c1cd', 'd5e4e7'), j16grey=ramp('252b30', '4b555b', '6f7a7f', 'a0aaac'), j15grey=ramp('363e44', '707b81', '9ba6aa', 'ccd4d3'))
PALE = lambda m, sw: setattr(m, 'p', [(*q[:3], sw.get(q[3], q[3]), *q[4:]) if q[0] == 'p' else q for q in m.p]) or m
def without(m, mats): m.p = [q for q in m.p if not (q[0] == 'p' and q[3] in mats)]; return m

def jet(U, D, B, tip, C, spine, bars=(), T=None, rake=.3, E=(), wings=(), fins=(), pipes=(), sq=2., base=.5, radome='radome', z=.24, seams=(), tsq=3., tx=(), pitot=True, pipe='petal'):
    """An aircraft from its measures: stations of the body, canopy and spine, an intake trunk, shoulders, wings and fins. Everything off the middle is mirrored."""
    m = Model(); ring = hull(m, B, U, D) if len(B[0]) == 7 else body(m, B, 20, sq, U, D); nose(m, tip[0], ring, B[0][0], radome, tip[1]); lines(m, ring, seams or (B[0][0]-.03, B[2][0]-.4)); cockpit(m, C, base, spine, bars, U)
    if pitot: leg(m, (tip[0]-.05, 0, tip[1]), (tip[0]+.8, 0, tip[1]-.01), .02)
    for k in (1, -1):
        if T and (T[0][1] or k > 0): trunk(m, k, T, U, D, rake, tx, tsq)
        for e in E: plate(m, k, e, U, D, z, .4, .1)
        for a, b, y, h, c, d, w, v, *q in wings: s = Surf((a, k*y, h), (b, k*y, h), (c, k*w, v), (d, k*w, v), (0, 0, 1), q[0] if q else (.24, .07)); s.skin(m, U, D); flaps(s, m, q[2] if len(q) > 2 else D, q[1]) if len(q) > 1 and q[1] else s.patch(m, .05, .97, .1, .118, 'seam')
        for a, b, y, h, c, d, w, v, *q in fins:
            if not y and k < 0: continue
            n = np.array([0, k*(v-h), -k*k*(w-y)]) if y else np.array([0, 1, 0]); n = n/np.linalg.norm(n); s = Surf((a, k*y, h), (b, k*y, h), (c, k*w, v), (d, k*w, v), n, q[0] if q else (.18, .06)); s.skin(m, U, U)
            if v-h > 1.2: s.patch(m, .08, .72, .74, .756, 'seam', lift=.02)
        for y, h, st in pipes:
            if y or k > 0: nozzle(m, k*y, h, st, pipe)
    return m
def flatpipe(m, k, y, z, x, w, h, L=1.4):
    """A square jet pipe with a sawtooth end."""
    a = [(x, k*(y-w), z+h), (x, k*(y+w), z+h), (x, k*(y+w), z-h), (x, k*(y-w), z-h)]; b = [(x-L, k*(y-w*.8), z+h*.3), (x-L*.8, k*(y+w*.9), z+h*.3), (x-L*.8, k*(y+w*.9), z-h*.3), (x-L, k*(y-w*.8), z-h*.3)]
    for i in range(4): j = (i+1) % 4; m.poly([a[i], a[j], b[j], b[i]], 'soot' if i % 2 else 'petal')
    m.poly(b, 'hole')

def hull(m, B, U, D):
    """One closed body with a sharp edge along its sides, from stations (x, half-width, top, edge, bottom, how full the top is, where the flat bottom starts). Gives back a ring at any x."""
    at = lambda x: [float(np.interp(-x, [-b[0] for b in B], [b[i] for b in B])) for i in range(1, 7)]
    def ring(x, g=0):
        w, t, e, l, f, b = at(x); w += g; t += g; l -= g; up = [(w*math.copysign(abs(math.cos(a))**(2/f), math.cos(a)), e+(t-e)*math.sin(a)**(2/f)) for a in (math.pi*i/12 for i in range(12))]; half = [((1+b)/2*w+.05*w, (e+l)/2), (b*w, l+.05*(e-l)), (b*w*.5, l)]
        return [(x, y, z) for y, z in up+[(-w, e)]+[(-y, z) for y, z in half]+half[::-1]]
    loft(m, [ring(b[0]) for b in B], lambda i, n: U if i < 12 else D); [m.poly(ring(B[i][0]), D) for i in (0, -1)]; return ring
def slab(m, k, P, U, D, th=.1, lift=.0):
    """A thin surface with sharp edges round a convex outline (x, y, z)."""
    P = [np.array((x, k*y, z)) for x, y, z in P]; c = sum(P)/len(P)
    for s, mat in ((1, U), (-1, D)):
        Q = [c+(p-c)*.72+(0, 0, s*th/2+lift*(s > 0)) for p in P]; m.poly(Q, mat); [m.poly([P[i], P[i-1], Q[i-1], Q[i]], mat) for i in range(len(P))]
def intake(m, k, lip, back, U, D):
    """A square intake from its lip, four corners going round, to the four corners where it runs into the body."""
    lip, back = ([np.array((x, k*y, z)) for x, y, z in q] for q in (lip, back)); c = sum(lip)/4; inn = [c+(p-c)*.88 for p in lip]; deep = [c+(p-c)*.74-(.9, 0, 0) for p in lip]
    for i in range(4): m.poly([lip[i-1], lip[i], back[i], back[i-1]], U if i == 1 else D); m.poly([lip[i-1], lip[i], inn[i], inn[i-1]], D); m.poly([inn[i-1], inn[i], deep[i], deep[i-1]], 'hole' if i else D)
    m.poly(deep, 'hole')
def f22():
    """The Raptor, measured from drawings: a nose with a sharp edge that runs into the slanted intakes, clipped diamond wings, six-sided tailplanes, two leaning fins and square pipes."""
    U, D = 'raptor', 'light2dn'
    m = jet(U, D, [(9.1, .42, .0, -.26, -.54, 1.7, .5), (8.1, .7, .22, -.18, -.74, 1.7, .5), (7.2, .8, .42, -.1, -.86, 1.7, .5), (6.2, .88, .56, -.02, -.9, 1.7, .5), (5.2, .98, .7, .04, -.93, 1.7, .5), (4.1, 1.12, .82, .05, -.95, 1.6, .5), (3.3, 1.24, .86, .06, -.96, 1.5, .5), (2.3, 2.12, .82, .05, -.97, 1.35, .57), (1.4, 2.24, .74, .04, -.98, 1.5, .6), (-2, 2.2, .68, .04, -.99, 1.7, .6), (-4.4, 2.1, .6, .04, -.9, 1.8, .6), (-6.0, 1.5, .4, .02, -.5, 2, .7)], (9.9, -.28),
        [(7.25, .05, .42), (6.75, .34, .8), (6.1, .5, 1.14), (5.5, .55, 1.3), (4.9, .5, 1.23), (4.25, .34, 1.04)], [(4.35, .36, 1.04), (3.6, .6, .95), (2.2, .62, .82), (-.6, .5, .7)], base=.3, radome='raptordk', pitot=False, seams=(9.05, 6.9, 1.2, -2.6, -4.6),
        wings=[(1.6, -5.85, 2.1, .04, -1.97, -4.65, 6.04, .0, (.26, .09), .6, U), (-1.97, -4.65, 6.04, 0, -2.64, -3.88, 6.78, -.01, (.09, .04))], fins=[(-3.3, -7.4, 1.62, .25, -4.75, -5.95, 2.86, 3.05, (.24, .07))])
    for k in (1, -1):
        intake(m, k, [(5.1, .98, .04), (4.3, 1.96, .06), (3.6, 1.24, -.94), (3.95, .55, -.95)], [(2.6, .9, .5), (1.6, 2.22, .05), (1.6, 1.34, -.98), (2.0, .5, -.97)], U, D); loft(m, [oval(x, k*y, z, w, h, h, 12, 2.6) for x, y, z, w, h in ((-4.2, 1.72, .0, .4, .3), (-6.0, 1.7, .0, .36, .2), (-7.5, 1.62, .0, .2, .08))], U, [oval(-7.5, k*1.62, 0, .2, .08, .08, 12, 2.6)])
        slab(m, k, [(-5.5, 1.6, .02), (-5.95, 3.08, .0), (-7.27, 4.55, -.02), (-8.5, 4.55, -.02), (-9.02, 2.96, 0), (-7.58, 1.4, .02)], U, D, .15); flatpipe(m, k, .74, -.02, -5.8, .52, .32, 1.15)
        star(m, (-.4, k*2.1, -.22), (1, 0, 0), (0, k*.59, .81), .22)
    loft(m, [oval(x, 0, .02, w, h, h, 8, 2) for x, w, h in ((-5.9, .24, .3), (-7.0, .16, .14), (-7.75, .05, .05))], U, [oval(-7.75, 0, .02, .05, .05, .05, 8, 2)]); star(m, (-1.8, -4.2, .19), (1, 0, 0), (0, 1, 0), .42); return speckle(m, U, ('raptordk', U), 1.7)

def f35(kind='a'):
    """The Lightning, measured from drawings: a deep body with a sharp edge, forward-swept intake lips over a bump, a short wide wing and big tailplanes on booms beside one round pipe. The B has a hump for its lift fan, the C a wing a quarter larger."""
    U, D = 'light2', 'light2dk'; big = kind == 'c'; h = .14 if kind == 'b' else 0
    wing = (.9, -4.5, 1.55, .02, -2.35, -4.0, 6.55, -.04, (.3, .08), .58, U) if big else (.55, -4.35, 1.55, .02, -1.94, -3.52, 5.35, -.02, (.28, .08), .6, U)
    m = jet(U, D, [(7.35, .3, .06, -.22, -.6, 1.8, .5), (6.7, .44, .24, -.13, -.76, 1.8, .5), (6.1, .53, .36, -.05, -.83, 1.8, .5), (5.2, .67, .46, .02, -.88, 1.7, .5), (4.2, .82, .54, .07, -.92, 1.6, .5), (3.2, 1.0, .66, .09, -.96, 1.5, .5), (2.5, 1.2, .78, .1, -1.02, 1.4, .55), (1.7, 1.7, .86, .1, -1.1, 1.4, .72), (.6, 1.76, .82+h, .08, -1.13, 1.5, .74), (-.8, 1.78, .76, .06, -1.14, 1.6, .74), (-2.4, 1.74, .72, .04, -1.17, 1.7, .72), (-3.4, 1.62, .66, .02, -1.2, 1.8, .66), (-4.5, 1.3, .54, .0, -1.0, 1.9, .6), (-5.35, .86, .4, -.08, -.8, 2, .6)], (8.05, -.26),
        [(6.2, .05, .36), (5.7, .3, .66), (5.2, .45, .92), (4.7, .52, 1.06), (4.1, .5, 1.1), (3.4, .36, 1.05)], [(3.5, .38, 1.05), (2.9, .56, 1.08), (2.0, .64, 1.04+h), (.7, .62, .92+h*1.4), (-.8, .54, .84), (-3.4, .3, .7)], (4.9,), base=.25, radome='light2dk', pitot=False, seams=(7.3, 5.6, 1.5, -.9, -3.3),
        wings=[wing], fins=[(-3.4, -5.6, 1.38, .15, -5.52, -6.85, 2.26, 2.36 if not big else 2.5, (.22, .07))], pipes=[(0, -.2, [(-5.1, .66), (-5.3, .65), (-5.35, .6)] if kind == 'b' else [(-5.3, .66), (-5.75, .64), (-6.35, .42)])])
    for k in (1, -1):
        intake(m, k, [(3.35, .98, .16), (3.85, 1.5, .14), (3.35, 1.3, -1.0), (3.0, .74, -1.02)], [(2.2, .7, .6), (1.3, 1.72, .12), (1.3, 1.28, -1.1), (1.6, .6, -1.09)], U, D)
        loft(m, [oval(x, k*y, z, w, q, q, 12, 2.6) for x, y, z, w, q in ((-3.0, 1.2, -.02, .42, .2), (-5.0, 1.12, -.03, .4, .17), (-6.6, 1.0, -.04, .22, .08))], U, [oval(-6.6, k*1.0, -.04, .22, .08, .08, 12, 2.6)])
        slab(m, k, [(-4.0, .9, -.02), (-6.12-.25*big, 3.68+.35*big, -.06), (-7.0-.25*big, 3.68+.35*big, -.06), (-7.65, 1.06, -.03), (-5.9, .72, -.02)], U, D, .14)
        loft(m, [oval(x, k*2.0, -.16, w, q, q, 10, 2) for x, w, q in ((1.0, .02, .02), (.2, .2, .2), (-2.6, .22, .22), (-4.2, .02, .02))], D); star(m, (2.5, k*1.53, -.35), (1, -k*.086, 0), (0, k*.19, .98), .2); w = Surf((wing[0], k*wing[2], wing[3]), (wing[1], k*wing[2], wing[3]), (wing[4], k*wing[6], wing[7]), (wing[5], k*wing[6], wing[7]), (0, 0, 1), wing[8]); w.patch(m, .06, .99, .0, .06, D, lift=.012)
    loft(m, [oval(x, 0, z, w, q, q, 8, 2) for x, z, w, q in ((7.0, -.68, .03, .03), (6.6, -.76, .18, .11), (6.1, -.82, .15, .08), (5.8, -.84, .03, .03))], 'canopy')
    if kind == 'b': [m.poly([(x, -.5, .97+h*1.5), (x, .5, .97+h*1.5), (x-.05, .5, .97+h*1.5), (x-.05, -.5, .97+h*1.5)], 'seam') for x in (2.3, .9)]
    star(m, (-2.1, -4.1, .17), (1, 0, 0), (0, 1, 0), .34); return m

def superbug(two=False):
    """The Super Hornet, measured from photographs: a full round nose without a spike, a long strake that begins beside the windscreen, square slanted intakes under the wing root, a sawtooth in the leading edge, and two dark nozzles that nearly touch."""
    U, D = 'rhino', 'rhinodn'; C = [(6.9, .05, .56), (6.4, .3, .88), (5.8, .45, 1.16), (5.1, .5, 1.32), (4.3, .5, 1.36)]+([(3.4, .47, 1.34), (2.6, .38, 1.2), (1.9, .2, 1.02)] if two else [(3.6, .42, 1.22), (2.8, .26, 1.02)])
    m = jet(U, D, [(9.55, -.27, .1, .1, .1), (9.25, -.25, .2, .2, .19), (8.8, -.22, .31, .31, .3), (8.2, -.17, .43, .42, .42), (7.5, -.11, .54, .52, .52), (6.6, -.05, .63, .61, .62), (5.6, 0, .7, .68, .69), (3.6, .02, .78, .68, .74), (.6, .02, .84, .7, .72), (-2.4, .02, .86, .6, .66), (-5.0, .02, .7, .44, .5), (-6.9, .02, .4, .3, .34)], (9.68, -.28), C, [(2.2 if two else 3.0, .36, 1.08), (1.2, .5, .99), (-1, .48, .88), (-5.2, .3, .56)], (5.9,)+((3.9,) if two else ()), T=[(1.75, 1.3, -.3, .44, .5), (.7, 1.3, -.28, .5, .54), (-1.4, 1.14, -.18, .6, .56), (-4.2, .74, -.03, .6, .54), (-6.9, .5, .03, .46, .46)], rake=.6, tsq=7,
        wings=[(.8, -4.0, 1.7, .32, -.72, -3.7, 4.5, .2, (.28, .16), .97), (-.5, -3.72, 4.5, .2, -1.7, -3.4, 6.45, .12, (.17, .08), .97), (-5.4, -7.5, .98, .02, -7.5, -8.85, 3.6, -.08, (.15, .05))], fins=[(-2.9, -6.2, 1.1, .42, -5.4, -7.0, 2.15, 3.1, (.2, .07))], seams=(7.75, 5.2), radome=U, pitot=False, tx=(0, -2.6, -5))
    hull(m, [(3.0, .75, .72, .36, .3, 1.8, .6), (1.6, 1.5, .8, .33, .24, 1.5, .9), (.62, 1.66, .79, .335, .2, 1.5, .9), (.55, 1.67, .79, .335, -.28, 1.5, .9), (-1.5, 1.8, .78, .34, -.3, 1.6, .9), (-4.05, 1.72, .66, .3, -.4, 1.7, .86), (-5.6, 1.14, .56, .16, -.44, 1.9, .8), (-7.0, .97, .48, .03, -.44, 2.1, .66)], U, D)
    for k in (1, -1):
        slab(m, k, [(6.3, .45, .33), (5.5, .8, .34), (4.5, 1.12, .34), (3.5, 1.4, .34), (2.5, 1.72, .34), (1.6, 2.06, .33), (.9, 2.42, .32), (.35, 2.6, .32), (.2, .5, .34)], U, D, .16)
        c = lambda x, r, g=0: oval(x, k*.5, .02, r, r, r, 18, 2.); loft(m, [c(-6.6, .44), c(-7.0, .47), c(-7.06, .455)], U); loft(m, [c(-7.06, .45), c(-7.4, .44), c(-7.9, .36)], lambda i, n: 'f414' if i % 2 else 'f414b'); loft(m, [c(-7.9, .36), c(-7.88, .33), c(-7.45, .34), c(-7.12, .27)], 'f414in'); m.poly(c(-7.12, .27), 'hole')
        leg(m, (7.2, k*.42, -.42), (7.45, k*.5, -.55), .02)
    m.poly([(8.5, -.05, .235), (8.0, -.05, .295), (8.0, .05, .295), (8.5, .05, .235)], 'hole'); [m.poly([(-4.9, k*1.66, 1.6), (-5.6, k*1.66, 1.6), (-5.6, k*1.68, 1.66), (-4.9, k*1.68, 1.66)], 'strip') for k in (1, -1)]
    star(m, (-1.4, -3.9, .42), (1, 0, 0), (0, 1, 0), .44); [star(m, (.1, k*1.81, -.24), (1, 0, 0), (0, 0, 1), .24) for k in (1, -1)]; return m
def hornet_a():
    """The F/A-18A: the same shape without the C's extra aerials, in the plain greys of the 1980s."""
    return PALE(hornet(), dict(royal='upper', gold2='upper', strip='upper'))

def fck1():
    """The Ching-kuo: a small Hornet-like body with oval intakes under long strakes and one tall fin."""
    m = jet('ching', 'viperdn', [(5.4, -.12, .42, .42, .42), (4.4, -.02, .54, .56, .52), (3, .04, .6, .66, .6), (1, .04, .7, .64, .6), (-1.6, .04, .78, .58, .56), (-4.4, .04, .7, .46, .46), (-5.8, .04, .5, .4, .4)], (7.1, -.2), [(4.7, .06, .52), (4.2, .32, .86), (3.5, .44, 1.14), (2.8, .46, 1.22), (2.0, .38, 1.06)], [(2.2, .4, 1.08), (.8, .42, .94), (-1.4, .36, .82), (-3.4, .26, .7)], (3.7, 2.1), T=[(1.6, .98, -.2, .32, .36), (.6, .98, -.18, .36, .4), (-1.6, .84, -.06, .42, .44), (-4.4, .5, .02, .42, .42)], rake=.2, tsq=2.2,
        E=[[(4.3, .5), (3.4, .8), (2.2, 1.06), (1.2, 1.4), (.6, 1.6)], [(.6, 1.3), (-2, 1.25), (-5.6, .95)]], z=.22, wings=[(1.2, -2.9, 1.1, .2, -1.2, -2.6, 4.3, .12, (.2, .06), .6), (-4.2, -6.2, .9, .02, -5.8, -6.9, 2.9, -.04, (.12, .04))], fins=[(-1.9, -5.6, 0, .56, -4.7, -6.3, 0, 2.95, (.18, .07))], pipes=[(.4, .04, [(-5.7, .4), (-6.0, .4), (-6.8, .32)])], tx=(-.6,))
    [loft(m, [oval(x, k*4.4, .12, r, r, r, 8, 2) for x, r in ((-.5, .03), (-.9, .07), (-2.7, .07))], 'viperdn') for k in (1, -1)]; return m

def mirage():
    """The Mirage 2000: a pure delta with half cones in its round mouths and a tall fin."""
    m = jet('mirageup', 'miragedn', [(5.3, -.04, .46, .46, .46), (4.2, .02, .58, .6, .56), (2.8, .06, .64, .7, .62), (.6, .08, .72, .7, .66), (-2.4, .08, .78, .68, .68), (-5, .08, .7, .64, .64), (-6.2, .08, .6, .58, .58)], (7.3, -.12), [(4.7, .1, .56), (4.1, .36, .92), (3.4, .44, 1.14), (2.6, .42, 1.14), (1.8, .32, 1.0)], [(2.0, .36, 1.02), (.6, .38, .94), (-1.8, .32, .86), (-4, .2, .8)], (3.7, 1.9), T=[(2.3, .92, .04, .36, .46), (1.2, .94, .04, .4, .5), (-1, .8, .06, .4, .5), (-3.2, .52, .08, .36, .44)], rake=.0, tsq=2.1, wings=[(1.5, -5.2, .7, -.34, -4.2, -5.3, 4.56, -.42, (.24, .05), .55)], fins=[(-1.9, -6.0, 0, .68, -5.4, -7.0, 0, 3.2, (.2, .06))], pipes=[(0, .08, [(-6.2, .58), (-6.6, .56), (-7.2, .46)])], seams=(5.27, 3.6, .2, -2.6, -4.8), tx=(.2,), pipe='bare')
    for k in (1, -1): m.ball((2.45, k*.74, .06), .26, 'mirageup'); s = Surf((2.2, k*1.24, .3), (1.2, k*1.24, .3), (1.5, k*1.7, .34), (1.1, k*1.7, .34), (0, 0, 1), (.05, .03)); s.skin(m, 'mirageup', 'miragedn')
    leg(m, (4.9, .12, .5), (6.3, .34, .84), .03); return speckle(m, 'mirageup', ('mirageup', 'rafalegrey'), 1.8)

def harrier2(radar=True):
    """The Harrier II Plus: a round radar nose, great half-round mouths, a thick wing that droops, and four nozzles."""
    m = jet('harrier', 'harrier', [(5.6, -.1, *((.44,)*3 if radar else (.34, .3, .34))), (4.8, -.02, .58, .62, .56), (3.4, .06, .68, .82, .66), (1.8, .06, .82, .9, .72), (-.6, .06, .86, .8, .7), (-3, .06, .62, .66, .56), (-5.4, .14, .36, .44, .36), (-7.2, .24, .16, .2, .16)], (6.6, -.12) if radar else (6.75, -.16), [(5.0, .1, .64), (4.4, .44, 1.12), (3.6, .56, 1.5), (2.8, .56, 1.58), (1.9, .44, 1.34)], [(2.1, .5, 1.36), (.8, .56, 1.12), (-1.4, .46, .94), (-4, .3, .74)], (3.9,), T=[(2.5, 1.06, .06, .5, .8), (1.6, 1.08, .06, .54, .82), (-.2, .98, .02, .46, .72), (-2.2, .68, .06, .3, .54)], rake=.1, tsq=2.2, wings=[(1.6, -2.5, .6, .92, -1.7, -3.0, 4.62, .28, (.34, .1), .6), (-4.8, -6.5, .3, .3, -5.8, -7.1, 2.1, -.14, (.14, .05))], fins=[(-3.8, -6.2, 0, .5, -5.6, -7.0, 0, 2.5, (.18, .06))], base=.56, tx=(.8,), pitot=False)
    for k in (1, -1):
        f = Surf((-4.4, k*.1, -.2), (-6.0, k*.1, -.1), (-5.2, k*.1, -1.0), (-6.0, k*.1, -.9), (0, 1, 0), (.06, .03)); f.skin(m, 'harrier', 'harrier'); m.box((-2.0, k*.62-.05, -.82), (1.6, k*.62+.05, -.6), 'harrier'); loft(m, [oval(x, k*2.7, .5, r, r, r, 8, 2) for x, r in ((-1.5, .03), (-2, .12), (-3.4, .1))], 'harrier')
    star(m, (-1.3, -2.9, .6), (1, 0, 0), (0, 1, 0), .3); [star(m, (.2, k*1.36, .0), (1, 0, 0), (0, 0, 1), .22) for k in (1, -1)]; return speckle(m, 'harrier', ('dragon', 'harrier'), 1.5)
def nozzles():
    """One of the four nozzles of a Harrier on its axle, pointing back; view.rs places them and turns them down."""
    m = Model(); loft(m, [oval(a, 0, 0, r, r, r, 10, 2.6) for a, r in ((.3, .2), (0, .3), (-.75, .24))], 'bare', [oval(-.7, 0, 0, .2, .2, .2, 10, 2)]); return m
def knee35(): m = Model(); c = lambda x, r: oval(x, 0, 0, r, r, r, 16, 2); loft(m, [c(.12, .6), c(0, .66), c(-.55, .65), c(-.8, .52)], lambda i, n: 'petal' if i % 2 else 'soot'); return m
def pipe35():
    """The end of the F-35B's jet pipe, on its bearing; view.rs swings it down behind knee35."""
    m = Model(); nozzle(m, 0, 0, [(.2, .5), (0, .64), (-.35, .62), (-.95, .42)]); return m
def fan35():
    """The lift fan in its well, seen when the door behind the cockpit is open."""
    m = Model(); c = lambda z, r: [(r*math.cos(i*math.tau/16), r*math.sin(i*math.tau/16), z) for i in range(16)]; loft(m, [c(-.45, .56), c(0, .56)], 'light2dk'); m.poly(c(.0, .54), 'hole'); m.poly(c(.03, .13), 'bare')
    for i in range(12): a, b = i*math.tau/12, i*math.tau/12+.2; m.poly([(.13*math.cos(a), .13*math.sin(a), .02), (.52*math.cos(a), .52*math.sin(a), .02), (.52*math.cos(b), .52*math.sin(b), .02)], 'bare')
    return m
def door35(): m = Model(); m.box((0, -.56, -.03), (1.4, .56, .03), 'light2'); return m
def shar():
    """The Sea Harrier FRS.1: smaller, with a pointed radar nose, a high canopy and a short drooping wing."""
    m = jet('seaharr', 'snowy', [(5.5, .02, .4, .4, .4), (4.6, .06, .56, .62, .54), (3.3, .08, .68, .8, .62), (1.8, .06, .8, .84, .66), (-.6, .06, .8, .72, .64), (-3, .06, .58, .6, .52), (-5.4, .14, .32, .4, .32), (-7.2, .22, .14, .18, .14)], (7.2, .02), [(4.7, .1, .66), (4.1, .42, 1.08), (3.4, .52, 1.4), (2.7, .52, 1.46), (1.9, .4, 1.22)], [(2.1, .46, 1.24), (.8, .5, 1.02), (-1.4, .42, .84), (-4, .26, .68)], (3.7,), T=[(2.4, 1.02, .04, .48, .74), (1.6, 1.04, .04, .52, .76), (-.2, .94, .0, .42, .66), (-2.2, .64, .04, .28, .5)], rake=.1, tsq=2.1, wings=[(1.1, -2.3, .6, .78, -1.8, -2.9, 3.85, .1, (.3, .08), .6), (-4.9, -6.5, .3, .26, -6.0, -7.1, 2.1, -.3, (.13, .04))], fins=[(-3.9, -6.2, 0, .46, -5.6, -7.0, 0, 2.3, (.17, .06))], base=.52, tx=(.8,))
    f = Surf((-4.4, 0, -.2), (-5.8, 0, -.12), (-5.2, 0, -.9), (-5.9, 0, -.8), (0, 1, 0), (.06, .03)); f.skin(m, 'seaharr', 'seaharr'); return m

def j20():
    """The Mighty Dragon, measured from drawings: long, with canards before a rear delta, all-moving fins on tail booms and two round pipes."""
    U, D = 'dragon', 'dragondn'
    m = jet(U, D, [(9.7, .4, .0, -.22, -.58, 1.8, .55), (8.5, .64, .24, -.12, -.86, 1.7, .55), (7.2, .86, .42, -.04, -1.0, 1.7, .55), (6.0, 1.0, .56, .04, -1.08, 1.6, .55), (5.0, 1.14, .66, .1, -1.1, 1.5, .58), (3.9, 1.4, .72, .12, -1.12, 1.4, .62), (2.8, 2.36, .74, .14, -1.15, 1.4, .7), (1, 2.46, .72, .14, -1.18, 1.5, .7), (-2.5, 2.4, .68, .1, -1.18, 1.6, .7), (-5, 2.1, .62, .08, -1.0, 1.8, .7), (-7.5, 1.66, .54, .04, -.62, 2, .7)], (10.6, -.3),
        [(8.1, .05, .34), (7.5, .4, .74), (6.9, .54, 1.03), (6.2, .55, 1.09), (5.4, .45, .98), (4.8, .34, .85)], [(4.9, .36, .86), (4, .55, .84), (2, .6, .8), (-2, .46, .72)], base=.3, radome='seam', pitot=False, seams=(9.65, 6.2, 1.2, -2.6, -5.4),
        wings=[(.75, -7.0, 2.3, .08, -5.36, -6.35, 6.5, -.04, (.3, .06), .55, U)], fins=[(-5.2, -8.1, 1.66, .2, -7.35, -8.95, 2.75, 2.1, (.2, .06)), (-6.0, -8.0, 1.5, -.3, -7.0, -8.0, 1.95, -1.15, (.1, .04))], pipes=[(.8, -.02, [(-7.4, .6), (-7.9, .58), (-8.7, .44)])])
    for k in (1, -1):
        intake(m, k, [(5.0, 1.18, .12), (4.7, 2.2, .12), (4.1, 1.74, -1.08), (4.4, 1.0, -1.1)], [(2.9, 1.1, .5), (2.3, 2.42, .14), (2.3, 1.7, -1.16), (2.6, .9, -1.15)], U, D); slab(m, k, [(5.3, 1.5, .16), (2.55, 3.85, .42), (1.7, 3.85, .42), (2.1, 2.2, .25), (2.6, 1.5, .16)], U, D, .12)
        loft(m, [oval(x, k*y, .02, w, h, h, 12, 2.6) for x, y, w, h in ((-5.0, 1.62, .5, .3), (-7.4, 1.58, .4, .22), (-8.6, 1.54, .16, .08))], U, [oval(-8.6, k*1.54, .02, .16, .08, .08, 12, 2.6)]); pla(m, (-7.0, k*2.36, 1.3), (1, 0, 0), (0, k*.42, .9), .26)
    [pla(m, (-3.9, k*4.0, s*.14+.03), (0, k, 0), (1, 0, 0), .4) for k in (1, -1) for s in (1, -1)]; return m

def j35():
    """The J-35: a two-engined cousin of the Lightning with longer lines."""
    U = D = 'firebird'
    m = jet(U, D, [(8.2, .34, .04, -.22, -.58, 1.8, .5), (7.4, .5, .26, -.12, -.76, 1.8, .5), (6.6, .62, .42, -.04, -.84, 1.8, .5), (5.4, .78, .54, .03, -.88, 1.7, .5), (4.2, .92, .64, .08, -.9, 1.6, .52), (3.2, 1.1, .72, .1, -.93, 1.5, .56), (2.5, 1.32, .76, .1, -.95, 1.4, .6), (1.7, 1.84, .78, .1, -.98, 1.4, .72), (0, 1.92, .72, .08, -1.0, 1.6, .74), (-2.5, 1.88, .66, .05, -.98, 1.7, .72), (-4.6, 1.66, .56, .02, -.8, 1.8, .7), (-6.3, 1.32, .44, .0, -.5, 2, .7)], (9.0, -.28),
        [(6.9, .05, .38), (6.3, .36, .74), (5.6, .5, 1.02), (4.9, .54, 1.12), (4.1, .48, 1.08), (3.4, .36, 1.0)], [(3.5, .38, 1.01), (2.6, .56, .98), (1.0, .6, .88), (-2, .46, .74)], base=.3, radome='seam', pitot=False, seams=(8.15, 5.8, 1.5, -1.2, -3.8),
        wings=[(1.1, -4.2, 1.7, .04, -2.3, -3.7, 5.75, .0, (.28, .07), .6, U)], fins=[(-3.0, -5.9, 1.4, .2, -5.2, -6.7, 2.4, 2.4, (.2, .06))], pipes=[(.64, -.02, [(-6.2, .5), (-6.7, .5), (-7.5, .38)])])
    for k in (1, -1):
        intake(m, k, [(3.7, 1.06, .16), (4.3, 1.62, .14), (3.6, 1.36, -.88), (3.3, .78, -.92)], [(2.3, .8, .62), (1.5, 1.84, .12), (1.5, 1.4, -.97), (1.8, .65, -.96)], U, D); slab(m, k, [(-4.6, 1.2, 0), (-6.9, 3.9, 0), (-7.8, 3.9, 0), (-8.3, 1.6, 0), (-6.6, 1.2, 0)], U, D, .14)
        loft(m, [oval(x, k*1.4, -.01, w, h, h, 12, 2.6) for x, w, h in ((-3.8, .4, .24), (-6.0, .32, .16), (-7.4, .14, .06))], U, [oval(-7.4, k*1.4, -.01, .14, .06, .06, 12, 2.6)])
    [pla(m, (-1.5, k*3.7, s*.13+.02), (0, k, 0), (1, 0, 0), .36) for k in (1, -1) for s in (1, -1)]; return m

def j10():
    """The Vigorous Dragon: canards, a delta, and the bump under the chin that feeds its one engine."""
    m = jet('j15grey', 'dragondn', [(6.6, -.06, .44, .44, .44), (5.4, .02, .56, .58, .54), (4, .06, .62, .68, .6), (2.4, .08, .7, .7, .66), (0, .06, .8, .66, .7), (-3, .04, .8, .62, .68), (-5.6, .04, .66, .6, .62), (-6.6, .04, .6, .58, .58)], (8.6, -.2), [(5.8, .08, .56), (5.2, .36, .94), (4.4, .48, 1.22), (3.5, .48, 1.28), (2.6, .36, 1.08)], [(2.8, .4, 1.1), (1.2, .44, 1.0), (-1.4, .38, .86), (-4, .24, .74)], (4.8,), wings=[(1.0, -5.0, .75, -.1, -3.8, -5.3, 4.88, -.2, (.26, .06), .55), (3.1, 1.4, .6, .3, 1.2, .6, 2.6, .42, (.12, .04))], fins=[(-1.6, -6.0, 0, .62, -4.8, -6.6, 0, 3.05, (.2, .06)), (-4.4, -6.2, .5, -.4, -5.2, -6.2, .9, -1.15, (.08, .03))], pipes=[(0, .04, [(-6.6, .57), (-7.0, .56), (-7.8, .44)])], tx=())
    trunk(m, 1, [(3.6, 0, -.84, .66, .34), (2.6, 0, -.8, .68, .38), (.8, 0, -.66, .7, .44), (-1.6, 0, -.44, .66, .42), (-3, 0, -.32, .54, .38)], 'j15grey', 'dragondn', -.3, (1.6,), 3.4); [pla(m, (-3.0, k*2.9, -.15+s*.14), (0, k, 0), (1, 0, 0), .36) for k in (1, -1) for s in (1, -1)]; [pla(m, (-5.3, s*.11, 1.7), (1, 0, 0), (0, 0, 1), .34) for s in (1, -1)]; return m

def flanker(U, D, dk, two=False, canard=False, long=0, bignose=False, mark=pla, stinger=True):
    """The later Flankers, from the one we have: a second seat, front wings, other colours."""
    m = j11(); SW = dict(flank=U, flankdn=D, flankdk=dk); own = mark is pla
    m.p = [q for q in m.p if not (q[0] == 'p' and (not own and q[3] in ('plared', 'plagold') or two and q[3] in ('canopy',)))]; PALE(m, SW)
    if two: cockpit(m, [(7.7, .1, .62), (7.15, .36, .98), (6.5, .5, 1.3), (5.7, .54, 1.48), (4.6, .54, 1.56), (3.6, .5, 1.54), (2.8, .4, 1.34)], .45, [(3.0, .44, 1.36), (1.8, .52, 1.2), (.2, .55, 1.0), (-1.5, .5, .8), (-4.5, .35, .52)], (6.75, 5.0, 3.3), U)
    for k in (1, -1):
        if canard: c = Surf((4.35, k*1.25, .26), (2.7, k*1.25, .26), (2.85, k*3.1, .18), (2.0, k*3.1, .18), (0, 0, 1), (.1, .04)); c.skin(m, U, D); c.patch(m, .04, .96, .1, .12, 'seam')
        if not own: [star5(m, (-2.3, k*4.6, .2+s*.16), (0, k, 0), (1, 0, 0), .46) for s in (1, -1)]; [star5(m, (-7.1, k*1.98+s*.14, 2.0), (1, 0, 0), (0, 0, 1), .46) for s in (1, -1)]
    return m
def su34():
    """The Su-34: a flat duck's bill of a nose with two seats side by side, front wings and a long sting."""
    m = flanker('flank34', 'flank34dn', 'flankdk', False, True, mark=star5); m.p = [q for q in m.p if not (q[0] == 'p' and np.mean(np.asarray(q[1])[:, 0]) > 3.4 and abs(np.mean(np.asarray(q[1])[:, 1])) < .95)]; U, D = 'flank34', 'flank34dn'
    ring = body(m, [(8.4, -.1, .84, .4, .4), (7, .02, 1.06, .66, .6), (5.4, .1, 1.16, .92, .74), (3.6, .15, 1.08, .92, .7), (2.4, .15, .9, .8, .66)], 22, 2.4, U, D); nose(m, 11.0, ring, 8.4, 'snowy', -.34); lines(m, ring, (8.36, 6.9, 4)); leg(m, (10.9, 0, -.34), (12.2, 0, -.36), .03)
    cockpit(m, [(7.5, .2, .74), (6.8, .7, 1.14), (6.0, .92, 1.42), (5.1, .92, 1.5), (4.3, .8, 1.36)], .62, [(4.5, .84, 1.38), (3.2, .84, 1.28), (1, .74, 1.08), (-1.5, .56, .84), (-4.5, .36, .56)], (6.5, 5.2), U); m.box((4.4, -.03, 1.1), (6.9, .03, 1.52), U)
    loft(m, [oval(x, 0, .02, r, r, r, 12, 2) for x, r in ((-9.4, .28), (-11.6, .28), (-12.2, .2))], U, [oval(-12.2, 0, .02, .2, .2, .2, 12, 2)]); return m
def su57():
    """The Felon: wide and flat, with movable shoulders before the wing, engines far apart and small leaning fins."""
    m = jet('felon', 'felondn', [(7.9, -.12, .6, .46, .46), (6.6, -.02, .78, .64, .6), (5.2, .04, .88, .8, .7), (3.6, .08, .96, .8, .66), (1.4, .1, 1.1, .64, .54), (-1.6, .1, 1.2, .5, .44), (-5, .06, 1.0, .4, .34), (-8.4, .02, .4, .24, .22), (-9.6, .02, .16, .12, .12)], (10.4, -.36), [(7.3, .1, .56), (6.6, .42, 1.0), (5.8, .56, 1.36), (4.9, .56, 1.44), (4.0, .44, 1.24)], [(4.2, .48, 1.26), (2.6, .56, 1.06), (.2, .52, .86), (-3, .4, .64)], (6.0,), T=[(2.9, 1.62, -.46, .5, .5), (1.6, 1.62, -.42, .58, .56), (-1.6, 1.62, -.26, .68, .6), (-5, 1.6, -.1, .68, .58), (-7.0, 1.6, -.04, .6, .54)], rake=.5, tsq=3.6, sq=1.7,
        wings=[(1.9, -5.2, 2.3, .16, -3.6, -5.0, 7.05, .06, (.3, .07), .56, 'felon'), (-5.0, -8.0, 2.2, .06, -7.6, -9.3, 5.2, 0, (.16, .05))], fins=[(-4.4, -7.2, 2.0, .3, -6.6, -8.2, 2.9, 2.5, (.18, .06))], pipes=[(1.6, -.02, [(-7.0, .56), (-7.5, .56), (-8.6, .44)])], base=.46, radome='felondn', tx=(.4, -3), pitot=False)
    hull(m, [(4.6, 1.1, .6, .22, .02, 1.6, .6), (3.0, 2.2, .6, .2, -.04, 1.5, .8), (.4, 2.62, .56, .18, -.12, 1.5, .85), (-3.6, 2.6, .46, .12, -.18, 1.6, .85), (-7.0, 2.24, .3, .06, -.14, 1.8, .85)], 'felon', 'felondn')
    for k in (1, -1): slab(m, k, [(7.4, .4, .18), (6.0, .98, .2), (4.7, 1.5, .2), (3.5, 2.15, .2), (2.2, 2.62, .19), (1.4, 2.5, .19), (1.4, .6, .2)], 'felon', 'felondn', .16)
    [star5(m, (-2.4, k*4.6, .14+s*.12), (0, k, 0), (1, 0, 0), .44) for k in (1, -1) for s in (1, -1)]; m.ball((7.3, .24, .52), .13, 'dielec'); return speckle(m, 'felon', ('felondk', 'felondn'), 1.5)

def typhoon():
    """The Typhoon: a smiling square mouth under the belly, small canards far forward and a big delta."""
    m = jet('typhoongrey', 'typhoongrey', [(5.9, -.02, .46, .46, .46), (4.8, .06, .58, .62, .56), (3.4, .1, .66, .74, .62), (1.4, .1, .78, .74, .66), (-1.4, .08, .94, .64, .66), (-4.4, .06, .98, .56, .6), (-6.2, .06, .86, .48, .5)], (7.9, -.14), [(5.2, .1, .62), (4.6, .4, 1.06), (3.8, .5, 1.36), (2.9, .5, 1.4), (2.0, .4, 1.2)], [(2.2, .44, 1.22), (.6, .48, 1.1), (-1.6, .42, .96), (-4.4, .26, .8)], (4.1,), wings=[(1.3, -5.2, .8, -.22, -4.4, -5.4, 5.45, -.3, (.26, .06), .55), (4.7, 3.4, .5, .14, 3.4, 2.7, 2.1, -.08, (.1, .04))], fins=[(-2.0, -5.9, 0, .66, -5.2, -6.7, 0, 3.5, (.22, .07))], pipes=[(.46, .06, [(-6.2, .44), (-6.6, .44), (-7.4, .35)])], tx=())
    [trunk(m, k, [(3.0, .46, -.78, .46, .4), (2, .46, -.76, .48, .42), (0, .48, -.6, .5, .46), (-2.4, .48, -.36, .48, .44), (-4, .46, -.2, .46, .44)], 'typhoongrey', 'typhoongrey', .45, (1.2, -1), 5) for k in (1, -1)]
    for k in (1, -1): s = Surf((2.6, k*.62, .5), (1.0, k*.62, .5), (1.6, k*.95, .5), (1.0, k*.95, .5), (0, 0, 1), (.05, .03)); s.skin(m, 'typhoongrey', 'typhoongrey'); loft(m, [oval(x, k*5.5, -.3, r, r, r, 8, 2) for x, r in ((-3.1, .03), (-3.7, .12), (-5.6, .12), (-6.0, .05))], 'typhoongrey')
    leg(m, (5.4, -.1, .5), (5.9, -.1, .66), .12, 'dielec'); return m
def rafale():
    """The Rafale: intakes tucked under rounded shoulders, canards close to a mid-set delta, and a fixed probe."""
    m = jet('rafalegrey', 'rafalegrey', [(5.7, -.08, .46, .46, .46), (4.6, .02, .6, .64, .58), (3.3, .08, .76, .78, .64), (1.4, .08, .94, .74, .64), (-1.4, .08, 1.0, .64, .62), (-4.4, .06, .96, .54, .56), (-6.0, .06, .84, .48, .5)], (7.6, -.26), [(5.0, .08, .58), (4.4, .38, 1.0), (3.6, .48, 1.3), (2.8, .48, 1.34), (1.9, .36, 1.14)], [(2.1, .4, 1.16), (.6, .44, 1.04), (-1.6, .38, .9), (-4.4, .24, .74)], (3.9,), T=[(2.7, .74, -.48, .4, .42), (1.7, .76, -.46, .44, .46), (-.6, .72, -.3, .5, .5), (-3.6, .52, -.06, .5, .5)], rake=-.3, tsq=2.4, wings=[(1.4, -5.1, .9, .14, -3.9, -5.2, 5.4, .06, (.26, .06), .55), (3.3, 1.7, .8, .42, 1.3, .8, 2.45, .44, (.12, .04))], fins=[(-2.0, -5.7, 0, .62, -5.0, -6.4, 0, 3.15, (.2, .06))], pipes=[(.46, .06, [(-6.0, .45), (-6.4, .45), (-7.2, .35)])], tx=(.8, -1.6))
    leg(m, (5.0, .22, .5), (6.6, .3, .84), .035); m.box((-5.3, -.1, 3.05), (-4.4, .1, 3.25), 'dielec'); [loft(m, [oval(x, k*5.45, .06, r, r, r, 8, 2) for x, r in ((-2.8, .03), (-3.2, .06), (-5.4, .06))], 'rafalegrey') for k in (1, -1)]; return m
def gripen():
    """The Gripen E: a small delta with canards on its box-shaped intakes and one engine."""
    m = jet('gripengrey', 'gripengrey', [(5.6, -.04, .42, .42, .42), (4.5, .02, .54, .58, .52), (3.2, .06, .62, .7, .6), (1.2, .06, .74, .68, .64), (-1.6, .06, .8, .62, .64), (-4.4, .06, .7, .58, .6), (-5.9, .06, .58, .54, .54)], (7.6, -.18), [(4.9, .08, .56), (4.3, .36, .96), (3.6, .46, 1.24), (2.8, .46, 1.28), (1.9, .34, 1.08)], [(2.1, .38, 1.1), (.6, .42, 1.0), (-1.6, .36, .86), (-4, .22, .72)], (3.8, 2.0), T=[(2.5, .94, .02, .32, .46), (1.4, .96, .02, .36, .5), (-1, .84, .02, .42, .52), (-3.6, .54, .04, .38, .46)], rake=.1, tsq=5, wings=[(.9, -4.6, .95, .0, -3.3, -4.8, 4.2, -.04, (.24, .06), .58), (2.4, .7, 1.15, .44, .9, .1, 2.6, .62, (.12, .04))], fins=[(-1.9, -5.5, 0, .6, -4.6, -6.1, 0, 2.9, (.2, .06))], pipes=[(0, .06, [(-5.9, .53), (-6.3, .52), (-7.1, .42)])], tx=(.6, -2))
    [loft(m, [oval(x, k*4.27, -.04, r, r, r, 8, 2) for x, r in ((-2.1, .03), (-2.5, .06), (-5.0, .06))], 'gripengrey') for k in (1, -1)]; return m
def tornado():
    """The Tornado: a big fin, square mouths on the shoulders, two seats and wings that swing."""
    m = jet('tonka', 'tonka', [(6.0, -.04, .52, .52, .52), (4.8, .04, .66, .7, .64), (3.2, .08, .76, .82, .72), (.8, .08, .92, .78, .74), (-2.4, .08, 1.0, .68, .72), (-5, .06, .88, .56, .6), (-6.2, .06, .8, .5, .52)], (8.2, -.16), [(5.6, .1, .64), (5.0, .42, 1.1), (4.3, .54, 1.42), (3.2, .54, 1.5), (2.2, .52, 1.48), (1.3, .4, 1.24)], [(1.5, .44, 1.26), (.4, .52, 1.1), (-2, .46, .92), (-4.4, .32, .74)], (4.6, 3.0, 1.4), T=[(2.4, 1.16, .02, .42, .56), (1.2, 1.18, .02, .46, .6), (-1.4, 1.02, .04, .54, .6), (-4.4, .66, .06, .52, .54)], rake=.4, tsq=6, E=[[(2.4, .9), (1.4, 1.6), (.6, 2.0), (-2.6, 2.0), (-4.6, 1.4)]], z=.52, wings=[(-3.9, -6.7, 1.0, .0, -6.0, -7.6, 3.4, -.06, (.16, .05))], fins=[(-1.9, -6.3, 0, .66, -5.6, -7.4, 0, 3.95, (.24, .09))], pipes=[(.46, .06, [(-6.2, .46), (-6.6, .48), (-7.4, .4)])], tx=(0, -2.6), pipe='bare')
    return m
def tornadowing(k):
    """One wing on its pivot, spread to 25 degrees; view.rs turns it back."""
    m = Model(); w = Surf((1.0, k*-.5, 0), (-1.7, k*-.5, 0), (-1.75, k*5.1, -.1), (-2.75, k*5.1, -.1), (0, 0, 1), (.24, .08)); w.skin(m, 'tonka', 'tonka'); flaps(w, m, 'tonka', .92); return m

def twoviper():
    """The F-16D: the canopy reaches over a second seat."""
    m = without(viper(), ('canopy',)); cockpit(m, [(5.35, .08, .56), (4.9, .32, .86), (4.3, .44, 1.13), (3.6, .47, 1.26), (2.6, .47, 1.32), (1.6, .45, 1.26), (.9, .34, 1.04)], .42, [(1.05, .36, 1.08), (.2, .42, .98), (-1.2, .4, .9), (-2.6, .32, .8)], (2.95, 1.3), 'viper'); return m
def viperv():
    """The F-16V of Taiwan: the block 20 body with bird-slicer aerials before the canopy and tanks on its back."""
    m = PALE(viper(), dict(viper='low36', viperdn='low36')); [m.poly([(5.75-i*.1, -.02, .5), (5.6-i*.1, -.02, .64), (5.6-i*.1, .02, .64), (5.75-i*.1, .02, .5)], 'seam') for i in range(4)]; return m
def strike():
    """The Strike Eagle: dark, two seats, and fuel tanks moulded to the sides under the wing."""
    m = PALE(without(eagle(), ('canopy',)), dict(eagle='strikegrey', eagledn='strikegrey', viper='strikegrey')); U = 'strikegrey'
    cockpit(m, [(7.5, .12, .64), (6.9, .4, 1.02), (6.1, .53, 1.38), (5.2, .55, 1.54), (4.2, .55, 1.58), (3.2, .5, 1.5), (2.5, .38, 1.26)], .5, [(2.7, .42, 1.28), (1.6, .6, 1.06), (0, .6, .88), (-2.5, .5, .68)], (6.3, 2.7), U)
    for k in (1, -1): loft(m, [oval(x, k*1.72, -.2, w, h, h, 14, 2.6) for x, w, h in ((3.0, .05, .1), (2.2, .32, .36), (-.5, .42, .46), (-3.4, .4, .42), (-5.4, .14, .18))], U); [m.box((x-.5, k*2.12-.05, -.42), (x+.5, k*2.12+.05, -.34), 'seam') for x in (.8, -1.4)]
    for k, a, b in ((1, 4.4, 2.3), (-1, 4.7, 2.2)): loft(m, [oval(x, k*1.2, -1.02, r, r, r, 12, 2.) for x, r in ((a, .07), (a-.12, .15), (a-.35, .19), (b+.3, .19), (b, .1))], U); m.ball((a-.1, k*1.2, -1.02), .13, 'seam'); m.box((2.7, k*1.2-.05, -.9), (3.7, k*1.2+.05, -.72), U)      # the two pods for flying and aiming at night, under the intakes
    return m
def hump(kind):
    """The later Skyhawks: electronics in a hump behind the canopy."""
    m = skyhawk(); up = dict(f=('dove', 'snowy'), m=('rhino', 'rhinodn'), k=('kiwi', 'kiwi'))[kind]
    loft(m, [oval(x, 0, z, w, h, h, 12, 2.2) for x, z, w, h in ((1.0, .78, .1, .1), (.4, .86, .3, .3), (-1.4, .84, .34, .32), (-3.0, .7, .24, .22), (-3.8, .6, .08, .08))], 'dove'); return m if kind == 'f' else PALE(m, dict(dove=up[0], snowy=up[1], linewhite=up[1], scarlet=up[0], starblue='mark'))
MODELS = dict(f22=f22, f35a=f35, f35b=lambda: f35('b'), f35c=lambda: f35('c'), f18e=superbug, f18f=lambda: superbug(True), f18a=hornet_a, f16v=viperv, fck1=fck1, mirage=mirage, av8b=harrier2, shar=shar, jets4=nozzles, knee35=knee35, pipe35=pipe35, fan35=fan35, door35=door35, j20=j20, j35ch=j35, j10=j10, j16=lambda: flanker('j16grey', 'j16grey', 'dragon', True), j15t=lambda: flanker('j15grey', 'j15grey', 'dragon', False, True),
    su35=lambda: flanker('flanker35', 'flank34dn', 'flanker35', mark=star5), su30=lambda: flanker('flank34', 'flank34dn', 'felondk', True, True, mark=star5), su34=su34, su57=su57, eurofighter=typhoon, rafale=rafale, gripen=gripen, tornado=tornado, torr=lambda: tornadowing(1), torl=lambda: tornadowing(-1), f16d=twoviper, f15e=strike, a4f=lambda: hump('f'), a4m=lambda: hump('m'), a4k=lambda: hump('k'),
    gear22=lambda: legs(5.0, -.9, 1.7, .46, -.4, 'light2dn', 1.4), gear35x=lambda: legs(4.0, -1.2, 1.8, .42, -.4, 'light2', 1.4), gear18e=lambda: legs(5.8, -1.3, 1.65, .42, -.3, 'rhinodn', 1.1, True), gearfck=lambda: legs(3.4, -1.0, 1.1, .34, -.4, 'viperdn', .8), gearmir=lambda: legs(3.4, -1.2, 1.7, .36, -.4, 'miragedn', 1.4, True), gearhar=lambda: legs(3.2, -1.9, .24, .4, -.5, 'harrier', .2), gear20=lambda: legs(5.8, -1.8, 1.8, .46, -.4, 'dragondn', 1.4, True), gear35c=lambda: legs(4.6, -1.4, 1.7, .42, -.4, 'firebird', 1.3, True),
    gear10=lambda: legs(3.6, -1.4, 1.3, .38, -.5, 'dragondn', .9, True), gear57=lambda: legs(5.4, -1.8, 2.6, .5, -.3, 'felondn', 2.3, True), gearef=lambda: legs(3.6, -1.6, 2.0, .38, -.4, 'typhoongrey', 1.4), gearraf=lambda: legs(3.6, -1.5, 1.4, .4, -.5, 'rafalegrey', 1.0, True), geargrip=lambda: legs(3.2, -1.4, 1.2, .34, -.4, 'gripengrey', .9, True), geartor=lambda: legs(4.0, -1.4, 1.5, .4, -.5, 'tonka', 1.0, True))

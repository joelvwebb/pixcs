"""The aircraft of the modern wars, for the outside view. Metres, nose along +x, +y is the right wing, the wheels touch the ground at z = -1.97. Lengths and spans are the real ones."""
import math
import numpy as np
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, star, leg, f18 as hornet
from red import pla, body, cockpit, j11
from fleet import trunk, nozzle, plate, lines, nose, flaps, speckle, legs, f16 as viper, f15 as eagle, a4 as skyhawk, mig31
from polar import star5
add_ramps(raptor=ramp('2b333a', '55626b', '7d8a92', 'b4bfc3'), raptordk=ramp('20272e', '414d56', '64717a', '98a4aa'), light2=ramp('2c3238', '5a6469', '7f8a8d', 'aeb8b8'), light2dn=ramp('30373c', '626d72', '88949a', 'b6c0c2'), rhino=ramp('343d45', '6d7a83', '98a5ab', 'cdd5d5'), rhinodn=ramp('3e474e', '7d8a91', 'a9b5b9', 'dbe1df'),
          ching=ramp('313a42', '63707a', '8b98a0', 'bcc7ca'), mirageup=ramp('2a3743', '516676', '7a909f', 'adbfc8'), miragedn=ramp('3d4950', '7c8b93', 'a9b7bc', 'd9e0df'), harrier=ramp('2b3134', '555f62', '7e898a', 'b0babb'), seaharr=ramp('1f2a33', '3d5060', '5c7284', '8ea2b0'), dragon=ramp('23292e', '485258', '6c777c', '9ba6a8'), dragondn=ramp('343b40', '6a757a', '929d9f', 'c0c9c8'),
          firebird=ramp('2f383e', '5f6c73', '87949a', 'b8c3c5'), typhoongrey=ramp('363e43', '717c81', '9ca7aa', 'cdd4d3'), rafalegrey=ramp('30383e', '66727a', '8f9ca3', 'c2ccce'), gripengrey=ramp('333b41', '6b777e', '95a1a6', 'c6cfd0'), tonka=ramp('2d3439', '5e696e', '868f92', 'b8bfbf'), felon=ramp('28323b', '536572', '7f93a0', 'b5c3ca'), felondn=ramp('38444c', '76868f', 'a3b1b7', 'd4dcdc'), felondk=ramp('1d252d', '3a4853', '586974', '8b9aa3'),
          strikegrey=ramp('1e252b', '3c474f', '5b6870', '8b979c'), flanker35=ramp('16222c', '2c4252', '4a6476', '7c95a4'), flank34=ramp('1d2c3a', '3a5a72', '6288a2', '9cbacb'), flank34dn=ramp('394c5a', '7395a8', 'a5c1cd', 'd5e4e7'), j16grey=ramp('252b30', '4b555b', '6f7a7f', 'a0aaac'), j15grey=ramp('363e44', '707b81', '9ba6aa', 'ccd4d3'))
PALE = lambda m, sw: setattr(m, 'p', [(*q[:3], sw.get(q[3], q[3]), *q[4:]) if q[0] == 'p' else q for q in m.p]) or m
def without(m, mats): m.p = [q for q in m.p if not (q[0] == 'p' and q[3] in mats)]; return m

def jet(U, D, B, tip, C, spine, bars=(), T=None, rake=.3, E=(), wings=(), fins=(), pipes=(), sq=2., base=.5, radome='radome', z=.24, seams=(), tsq=3., tx=(), pitot=True, pipe='petal'):
    """An aircraft from its measures: stations of the body, canopy and spine, an intake trunk, shoulders, wings and fins. Everything off the middle is mirrored."""
    m = Model(); ring = body(m, B, 20, sq, U, D); nose(m, tip[0], ring, B[0][0], radome, tip[1]); lines(m, ring, seams or (B[0][0]-.03, B[2][0]-.4)); cockpit(m, C, base, spine, bars, U)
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

def f22():
    """The Raptor: a diamond nose with a sharp edge that runs into the intakes, clipped diamond wings, two leaning fins and square pipes."""
    m = jet('raptor', 'light2dn', [(7.6, -.1, .55, .42, .42), (6.2, -.04, .78, .62, .58), (4.8, 0, .94, .74, .7), (3.2, .02, 1.06, .74, .74), (.5, .04, 1.4, .66, .74), (-3, .04, 1.6, .56, .7), (-6, .04, 1.5, .44, .52), (-7, .04, 1.3, .36, .4)], (9.9, -.28), [(7.1, .1, .5), (6.4, .42, .96), (5.6, .56, 1.3), (4.6, .56, 1.38), (3.6, .44, 1.16)], [(3.8, .46, 1.18), (2, .56, .96), (-.6, .5, .74), (-4, .34, .56)], T=[(3.7, 1.5, -.12, .4, .56), (2.4, 1.5, -.1, .5, .62), (-1, 1.4, -.04, .72, .62), (-4.4, 1.1, 0, .76, .5), (-6.6, .92, .02, .66, .4)], rake=-.55, tsq=6, sq=1.45,
        E=[[(8.4, .4), (6.6, .86), (4.4, 1.3), (3.2, 1.95), (2.4, 2.1), (-4.4, 2.1), (-7.6, 1.9)]], z=.02, wings=[(2.2, -4.7, 1.9, .06, -2.45, -3.5, 6.78, -.02, (.3, .07), .6, 'raptor'), (-4.6, -7.6, 1.9, .02, -7.0, -8.6, 4.42, .0, (.16, .05))], fins=[(-2.6, -6.9, 1.6, .4, -5.4, -7.3, 3.0, 2.95, (.2, .07))], base=.42, radome='raptordk', tx=(1.2, -2.6), pitot=False)
    [flatpipe(m, k, .8, .04, -6.6, .52, .3) for k in (1, -1)]; w = m; star(w, (-1.2, -4.2, .2), (1, 0, 0), (0, 1, 0), .42); [star(w, (2.6, k*1.98, -.1), (1, 0, 0), (0, 0, 1), .26) for k in (1, -1)]; return speckle(m, 'raptor', ('raptordk', 'raptor'), 1.7)

def f35(kind='a'):
    """The Lightning: a short deep body round one engine. The B has a hump for its lift fan, the C a wing a quarter larger."""
    big = kind == 'c'; hump = .16 if kind == 'b' else 0
    wing = (1.9, -3.7, 1.5, .1, -2.0, -3.4, 6.55, .02, (.3, .07), .58, 'light2') if big else (1.6, -3.3, 1.5, .1, -1.5, -2.8, 5.35, .04, (.28, .07), .6, 'light2')
    tail = (-3.9, -6.6, 1.4, .02, -6.0, -7.5, 4.0 if big else 3.45, -.02, (.15, .05)); fin = (-2.4, -5.3, 1.3, .5, -4.6, -6.0, 2.15, 2.6 if not big else 2.75, (.2, .07))
    m = jet('light2', 'light2', [(5.6, -.14, .62, .46, .46), (4.4, -.06, .84, .66, .7), (3, 0, .98, .8, .9), (1.2, 0, 1.2, .84+hump, .96), (-1.2, .02, 1.34, .72, .92), (-3.8, .04, 1.2, .62, .76), (-5.6, .04, .74, .6, .62)], (8.05, -.34), [(5.2, .1, .56), (4.6, .44, 1.0), (3.8, .58, 1.34), (3.0, .56, 1.4), (2.2, .42, 1.2)], [(2.4, .5, 1.24+hump*.4), (1.2, .62, 1.06+hump*1.5), (-.6, .56, .92+hump), (-3, .4, .76)], T=[(2.9, 1.24, .0, .36, .52), (1.8, 1.28, .0, .42, .58), (-.6, 1.2, .0, .56, .66), (-3.4, .8, .04, .54, .56)], rake=-.5, tsq=4.5, sq=1.6,
        E=[[(6.2, .4), (4.8, .86), (3.4, 1.2), (2.6, 1.7), (1.8, 1.8), (-3.4, 1.7), (-6.2, 1.45)]], z=.06, wings=[wing, tail], fins=[fin], pipes=[(0, .06, [(-5.6, .6), (-6.2, .62), (-7.1, .5)])], base=.4, radome='raptordk', tx=(1.0, -2), pitot=False)
    m.poly([(6.5, -.2, -.44), (6.9, 0, -.48), (6.5, .2, -.44), (6.1, 0, -.52)], 'canopy')
    if kind == 'b': [m.poly([(x, -.46, .99), (x, .46, .99), (x-.04, .46, .99), (x-.04, -.46, .99)], 'seam') for x in (1.9, .6)]
    star(m, (-1.0, -3.6, .22), (1, 0, 0), (0, 1, 0), .38); [star(m, (3.3, k*.99, -.1), (1, 0, 0), (0, 0, 1), .2) for k in (1, -1)]; return m

def superbug(two=False):
    """The Super Hornet: a quarter larger than the Hornet, square slanted intakes and a sawtooth in the leading edge."""
    C = [(7.1, .05, .58), (6.6, .32, .9), (6.0, .46, 1.16), (5.3, .5, 1.3), (4.5, .5, 1.32)]+([(3.6, .48, 1.34), (2.8, .42, 1.2), (2.2, .24, 1.0)] if two else [(3.8, .42, 1.18), (3.1, .3, 1.0)])
    m = jet('rhino', 'rhinodn', [(7.8, -.16, .44, .44, .44), (6.8, -.08, .6, .58, .56), (5.6, 0, .68, .68, .68), (3.6, .02, .78, .68, .74), (.6, .02, .84, .7, .72), (-2.4, .02, .86, .6, .66), (-5.4, 0, .66, .4, .44), (-7.4, 0, .24, .2, .2)], (9.75, -.24), C, [(2.4 if two else 3.2, .4, 1.06), (1.4, .46, .96), (-1, .44, .84), (-4.4, .3, .6)], (6.1,)+((4.2,) if two else ()), T=[(2.4, 1.3, -.28, .46, .5), (1.2, 1.3, -.26, .5, .54), (-1.4, 1.18, -.16, .62, .56), (-4.2, .84, -.04, .66, .6), (-6.8, .7, .02, .58, .56)], rake=.6, tsq=7,
        E=[[(6.9, .56), (6.2, .96), (5.2, 1.26), (4.0, 1.5), (2.8, 1.86), (1.7, 2.3), (.9, 2.5)], [(.9, 1.9), (-1.5, 1.78), (-4, 1.55), (-6.8, 1.2)]], z=.32, wings=[(.8, -4.0, 1.7, .32, -.72, -3.7, 4.5, .2, (.28, .16), .97), (-.5, -3.72, 4.5, .2, -1.7, -3.4, 6.45, .12, (.17, .08), .97), (-5.7, -8.1, 1.25, 0, -7.7, -9.0, 3.75, -.08, (.15, .05))], fins=[(-2.9, -6.2, 1.1, .42, -5.4, -7.0, 2.15, 3.1, (.2, .07))], pipes=[(.68, .02, [(-6.8, .56), (-7.2, .54), (-8.1, .4)])], tx=(0, -2.6, -5))
    m.poly([(8.6, -.05, .13), (8.1, -.05, .24), (8.1, .05, .24), (8.6, .05, .13)], 'hole'); [without(m, ()) or m.poly([(-4.9, k*1.66, 1.6), (-5.6, k*1.66, 1.6), (-5.6, k*1.68, 1.66), (-4.9, k*1.68, 1.66)], 'strip') for k in (1, -1)]
    star(m, (-1.4, -3.9, .42), (1, 0, 0), (0, 1, 0), .44); [star(m, (.4, k*1.81, -.2), (1, 0, 0), (0, 0, 1), .24) for k in (1, -1)]; return m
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

def harrier2():
    """The Harrier II Plus: a round radar nose, great half-round mouths, a thick wing that droops, and four nozzles."""
    m = jet('harrier', 'harrier', [(5.6, -.1, .44, .44, .44), (4.8, -.02, .58, .62, .56), (3.4, .06, .68, .82, .66), (1.8, .06, .82, .9, .72), (-.6, .06, .86, .8, .7), (-3, .06, .62, .66, .56), (-5.4, .14, .36, .44, .36), (-7.2, .24, .16, .2, .16)], (6.6, -.12), [(5.0, .1, .64), (4.4, .44, 1.12), (3.6, .56, 1.5), (2.8, .56, 1.58), (1.9, .44, 1.34)], [(2.1, .5, 1.36), (.8, .56, 1.12), (-1.4, .46, .94), (-4, .3, .74)], (3.9,), T=[(2.5, 1.06, .06, .5, .8), (1.6, 1.08, .06, .54, .82), (-.2, .98, .02, .46, .72), (-2.2, .68, .06, .3, .54)], rake=.1, tsq=2.2, wings=[(1.6, -2.5, .6, .92, -1.7, -3.0, 4.62, .28, (.34, .1), .6), (-4.8, -6.5, .3, .3, -5.8, -7.1, 2.1, -.14, (.14, .05))], fins=[(-3.8, -6.2, 0, .5, -5.6, -7.0, 0, 2.5, (.18, .06))], base=.56, tx=(.8,), pitot=False)
    for k in (1, -1):
        f = Surf((-4.4, k*.1, -.2), (-6.0, k*.1, -.1), (-5.2, k*.1, -1.0), (-6.0, k*.1, -.9), (0, 1, 0), (.06, .03)); f.skin(m, 'harrier', 'harrier'); m.box((-2.0, k*.62-.05, -.82), (1.6, k*.62+.05, -.6), 'harrier'); loft(m, [oval(x, k*2.7, .5, r, r, r, 8, 2) for x, r in ((-1.5, .03), (-2, .12), (-3.4, .1))], 'harrier')
    star(m, (-.4, -2.9, .74), (1, 0, 0), (0, 1, 0), .3); [star(m, (.2, k*1.36, .0), (1, 0, 0), (0, 0, 1), .22) for k in (1, -1)]; return speckle(m, 'harrier', ('dragon', 'harrier'), 1.5)
def nozzles():
    """The four nozzles of a Harrier on their axles, pointing back; view.rs turns them down."""
    m = Model()
    for x, y in ((.9, 1.42), (-1.5, 1.12)):
        for k in (1, -1): loft(m, [oval(x+a, k*y, -.22, r, r, r, 10, 2.6) for a, r in ((.3, .2), (0, .3), (-.75, .24))], 'bare', [oval(x-.7, k*y, -.22, .2, .2, .2, 10, 2)])
    return m
def shar():
    """The Sea Harrier FRS.1: smaller, with a pointed radar nose, a high canopy and a short drooping wing."""
    m = jet('seaharr', 'linewhite', [(5.5, .02, .4, .4, .4), (4.6, .06, .56, .62, .54), (3.3, .08, .68, .8, .62), (1.8, .06, .8, .84, .66), (-.6, .06, .8, .72, .64), (-3, .06, .58, .6, .52), (-5.4, .14, .32, .4, .32), (-7.2, .22, .14, .18, .14)], (7.2, .02), [(4.7, .1, .66), (4.1, .42, 1.08), (3.4, .52, 1.4), (2.7, .52, 1.46), (1.9, .4, 1.22)], [(2.1, .46, 1.24), (.8, .5, 1.02), (-1.4, .42, .84), (-4, .26, .68)], (3.7,), T=[(2.4, 1.02, .04, .48, .74), (1.6, 1.04, .04, .52, .76), (-.2, .94, .0, .42, .66), (-2.2, .64, .04, .28, .5)], rake=.1, tsq=2.1, wings=[(1.1, -2.3, .6, .78, -1.8, -2.9, 3.85, .1, (.3, .08), .6), (-4.9, -6.5, .3, .26, -6.0, -7.1, 2.1, -.3, (.13, .04))], fins=[(-3.9, -6.2, 0, .46, -5.6, -7.0, 0, 2.3, (.17, .06))], base=.52, tx=(.8,))
    f = Surf((-4.4, 0, -.2), (-5.8, 0, -.12), (-5.2, 0, -.9), (-5.9, 0, -.8), (0, 1, 0), (.06, .03)); f.skin(m, 'seaharr', 'seaharr'); return m

def j20():
    """The Mighty Dragon: long, with canards before a rear delta, small all-moving fins and two round pipes."""
    m = jet('dragon', 'dragondn', [(8.4, -.1, .56, .42, .42), (6.8, -.02, .8, .62, .58), (5.2, .02, .96, .76, .7), (3.4, .02, 1.1, .76, .78), (.4, .02, 1.42, .68, .8), (-3.6, .02, 1.56, .56, .7), (-7.6, .02, 1.3, .44, .46), (-8.8, .02, 1.0, .3, .3)], (11.0, -.3), [(7.9, .1, .52), (7.2, .42, .96), (6.4, .56, 1.28), (5.4, .56, 1.36), (4.4, .44, 1.14)], [(4.6, .46, 1.16), (2.8, .56, .96), (0, .5, .76), (-4.4, .34, .56)], T=[(4.2, 1.42, -.1, .4, .56), (3, 1.44, -.08, .5, .62), (-.6, 1.36, -.02, .7, .64), (-4.6, 1.0, 0, .72, .58), (-8.0, .8, .02, .62, .54)], rake=-.4, tsq=4.5, sq=1.5, E=[[(9.4, .4), (7.4, .84), (5.2, 1.3), (4.2, 1.8), (2.4, 1.95), (-3, 1.95), (-8.4, 1.75)]], z=.06,
        wings=[(.4, -7.0, 1.8, .06, -5.0, -6.6, 6.5, -.04, (.3, .06), .55, 'dragon'), (3.6, .9, 1.7, .2, 1.0, .1, 3.9, .44, (.14, .05))], fins=[(-4.8, -8.0, 1.6, .3, -7.2, -8.6, 2.6, 2.3, (.18, .06)), (-5.8, -8.2, 1.5, -.3, -7.2, -8.2, 1.9, -1.1, (.1, .04))], pipes=[(.78, .04, [(-8.0, .58), (-8.5, .58), (-9.4, .46)])], base=.42, radome='seam', tx=(1.4, -2.6, -6), pitot=False)
    [pla(m, (-3.4, k*4.0, s*.12), (0, k, 0), (1, 0, 0), .4) for k in (1, -1) for s in (1, -1)]; [pla(m, (-7.0, k*2.3, 1.5), (1, 0, 0), (0, k*.42, .9), .26) for k in (1, -1)]; return m
def j35():
    """The J-35: a two-engined cousin of the Lightning with longer lines."""
    m = jet('firebird', 'firebird', [(6.5, -.12, .56, .42, .42), (5.2, -.04, .78, .62, .6), (3.8, 0, .92, .74, .74), (2, .02, 1.12, .74, .8), (-1, .02, 1.36, .64, .76), (-4.6, .02, 1.3, .52, .58), (-6.6, .02, 1.0, .4, .42)], (9.0, -.32), [(6.1, .1, .52), (5.4, .42, .96), (4.6, .56, 1.28), (3.7, .54, 1.34), (2.8, .42, 1.14)], [(3.0, .46, 1.16), (1.4, .56, .98), (-1, .5, .8), (-4, .34, .6)], T=[(3.3, 1.3, -.06, .38, .52), (2.2, 1.32, -.04, .46, .58), (-.8, 1.24, 0, .62, .6), (-4.2, .9, .02, .64, .52), (-6.4, .72, .02, .54, .48)], rake=-.5, tsq=4.5, sq=1.5, E=[[(7.4, .4), (5.6, .86), (3.8, 1.26), (3.0, 1.75), (1.8, 1.85), (-3.6, 1.8), (-6.8, 1.55)]], z=.05,
        wings=[(1.7, -3.9, 1.6, .08, -2.1, -3.4, 5.75, .02, (.28, .07), .6, 'firebird'), (-4.4, -7.0, 1.5, .02, -6.6, -8.0, 3.9, 0, (.15, .05))], fins=[(-2.8, -6.0, 1.3, .4, -5.0, -6.6, 2.4, 2.6, (.18, .06))], pipes=[(.68, .04, [(-6.4, .5), (-6.9, .5), (-7.7, .4)])], base=.4, radome='seam', tx=(1.2, -2.4), pitot=False)
    [pla(m, (-1.2, k*3.7, s*.12+.05), (0, k, 0), (1, 0, 0), .36) for k in (1, -1) for s in (1, -1)]; return m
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
    m = jet('felon', 'felondn', [(7.9, -.12, .6, .46, .46), (6.6, -.02, .78, .64, .6), (5.2, .04, .88, .8, .7), (3.6, .08, .96, .8, .66), (1.4, .1, 1.1, .64, .54), (-1.6, .1, 1.2, .5, .44), (-5, .06, 1.0, .4, .34), (-8.4, .02, .4, .24, .22), (-9.6, .02, .16, .12, .12)], (10.4, -.36), [(7.3, .1, .56), (6.6, .42, 1.0), (5.8, .56, 1.36), (4.9, .56, 1.44), (4.0, .44, 1.24)], [(4.2, .48, 1.26), (2.6, .56, 1.06), (.2, .52, .86), (-3, .4, .64)], (6.0,), T=[(2.9, 1.62, -.46, .5, .5), (1.6, 1.62, -.42, .58, .56), (-1.6, 1.62, -.26, .68, .6), (-5, 1.6, -.1, .68, .58), (-7.0, 1.6, -.04, .6, .54)], rake=.5, tsq=3.6, sq=1.7, E=[[(7.6, .6), (6.0, .96), (4.6, 1.5), (3.4, 2.15), (2.2, 2.6), (-3.6, 2.6), (-7.2, 2.3)]], z=.2,
        wings=[(1.9, -5.2, 2.3, .16, -3.6, -5.0, 7.05, .06, (.3, .07), .56, 'felon'), (-5.0, -8.0, 2.2, .06, -7.6, -9.3, 5.2, 0, (.16, .05))], fins=[(-4.4, -7.2, 2.0, .3, -6.6, -8.2, 2.9, 2.5, (.18, .06))], pipes=[(1.6, -.02, [(-7.0, .56), (-7.5, .56), (-8.6, .44)])], base=.46, radome='felondn', tx=(.4, -3), pitot=False)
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
    [m.box((4.0, k*1.2-.12, -1.0), (5.6, k*1.2+.12, -.76), 'store') for k in (1, -1)]; return m
def hump(kind):
    """The later Skyhawks: electronics in a hump behind the canopy."""
    m = skyhawk(); up = dict(f=('dove', 'snowy'), m=('rhino', 'rhinodn'), k=('kiwi', 'kiwi'))[kind]
    loft(m, [oval(x, 0, z, w, h, h, 12, 2.2) for x, z, w, h in ((1.0, .78, .1, .1), (.4, .86, .3, .3), (-1.4, .84, .34, .32), (-3.0, .7, .24, .22), (-3.8, .6, .08, .08))], 'dove'); return m if kind == 'f' else PALE(m, dict(dove=up[0], snowy=up[1], linewhite=up[1], scarlet=up[0], starblue='mark'))
MODELS = dict(f22=f22, f35a=f35, f35b=lambda: f35('b'), f35c=lambda: f35('c'), f18e=superbug, f18f=lambda: superbug(True), f18a=hornet_a, f16v=viperv, fck1=fck1, mirage=mirage, av8b=harrier2, shar=shar, jets4=nozzles, j20=j20, j35ch=j35, j10=j10, j16=lambda: flanker('j16grey', 'j16grey', 'dragon', True), j15t=lambda: flanker('j15grey', 'j15grey', 'dragon', False, True),
    su35=lambda: flanker('flanker35', 'flank34dn', 'flanker35', mark=star5), su30=lambda: flanker('flank34', 'flank34dn', 'felondk', True, True, mark=star5), su34=su34, su57=su57, eurofighter=typhoon, rafale=rafale, gripen=gripen, tornado=tornado, torr=lambda: tornadowing(1), torl=lambda: tornadowing(-1), f16d=twoviper, f15e=strike, a4f=lambda: hump('f'), a4m=lambda: hump('m'), a4k=lambda: hump('k'),
    gear22=lambda: legs(5.0, -.9, 1.7, .46, -.4, 'light2dn', 1.4), gear35x=lambda: legs(4.0, -1.2, 1.8, .42, -.4, 'light2', 1.4), gear18e=lambda: legs(5.8, -1.3, 1.65, .42, -.3, 'rhinodn', 1.1, True), gearfck=lambda: legs(3.4, -1.0, 1.1, .34, -.4, 'viperdn', .8), gearmir=lambda: legs(3.4, -1.2, 1.7, .36, -.4, 'miragedn', 1.4, True), gearhar=lambda: legs(3.2, -1.9, .24, .4, -.5, 'harrier', .2), gear20=lambda: legs(5.8, -1.8, 1.8, .46, -.4, 'dragondn', 1.4, True), gear35c=lambda: legs(4.6, -1.4, 1.7, .42, -.4, 'firebird', 1.3, True),
    gear10=lambda: legs(3.6, -1.4, 1.3, .38, -.5, 'dragondn', .9, True), gear57=lambda: legs(5.4, -1.8, 2.6, .5, -.3, 'felondn', 2.3, True), gearef=lambda: legs(3.6, -1.6, 2.0, .38, -.4, 'typhoongrey', 1.4), gearraf=lambda: legs(3.6, -1.5, 1.4, .4, -.5, 'rafalegrey', 1.0, True), geargrip=lambda: legs(3.2, -1.4, 1.2, .34, -.4, 'gripengrey', .9, True), geartor=lambda: legs(4.0, -1.4, 1.5, .4, -.5, 'tonka', 1.0, True))

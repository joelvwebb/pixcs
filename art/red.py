"""The PLA's J-11 and MiG-21: outside models and cockpits. Metres, nose along +x, +y is the right wing."""
import math
import numpy as np
from render import Model, ramp, add_ramps
import jets, f104, hornet, pit
from f18 import oval, loft, Surf, wheel, leg, flat
from pit import *
add_ramps(flank=ramp('26323f', '5f7c8c', '94b0ba', 'c6d8da'), flankdn=ramp('33404c', '7993a0', 'a9c1c9', 'd9e6e5'), flankdk=ramp('1c2733', '465d6c', '6d8794', '94acb5'), plared=flat('c8281e'), plagold=flat('f2cf4a'), dielec=ramp('1c2a24', '3d5a4a', '5f8069', '8ba98d'))
def pla(m, p, u, v, r):
    """The national marking: a red star with a yellow edge on a short red bar."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n /= np.linalg.norm(n); q = lambda a, b, h: p+u*a*r+v*b*r+n*h
    for h in (.014, -.014):
        for a, b, mat, k in ((1.75, .3, 'plagold', 1), (1.66, .2, 'plared', 2)): m.poly([q(-a, b, h*k), q(a, b, h*k), q(a, -b, h*k), q(-a, -b, h*k)], mat)
        for s, mat, k in ((1.12, 'plagold', 3), (.92, 'plared', 4)):
            tip = [q(math.sin(i*math.tau/5)*s, math.cos(i*math.tau/5)*s, h*k) for i in range(5)]; mid = [q(math.sin((i+.5)*math.tau/5)*s*.4, math.cos((i+.5)*math.tau/5)*s*.4, h*k) for i in range(5)]
            for i in range(5): m.poly([tip[i], mid[i], q(0, 0, h*k), mid[i-1]], mat)
def nvaf(m, p, u, v, r):
    """The North Vietnamese marking: a yellow star on a red disc, with short red bars edged in yellow."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n /= np.linalg.norm(n); q = lambda a, b, h: p+u*a*r+v*b*r+n*h
    for h in (.014, -.014):
        for a, b, mat, k in ((1.8, .34, 'plagold', 1), (1.7, .22, 'plared', 2)): m.poly([q(-a, b, h*k), q(a, b, h*k), q(a, -b, h*k), q(-a, -b, h*k)], mat)
        for s, mat, k in ((1.08, 'plagold', 3), (.98, 'plared', 4)): m.poly([q(math.cos(i*math.tau/14)*s, math.sin(i*math.tau/14)*s, h*k) for i in range(14)], mat)
        tip = [q(math.sin(i*math.tau/5)*.84, math.cos(i*math.tau/5)*.84, h*5) for i in range(5)]; mid = [q(math.sin((i+.5)*math.tau/5)*.33, math.cos((i+.5)*math.tau/5)*.33, h*5) for i in range(5)]
        for i in range(5): m.poly([tip[i], mid[i], q(0, 0, h*5), mid[i-1]], 'plagold')
def body(m, B, n, sq, top, low):
    """A round fuselage from stations (x, z, half-width, height above, height below); gives back a ring at any x."""
    size = lambda x: [float(np.interp(-x, [-b[0] for b in B], [b[i] for b in B])) for i in range(1, 5)]; ring = lambda x, g=0: (lambda z, w, u, d: oval(x, 0, z, w+g, u+g, d+g, n, sq))(*size(x))
    loft(m, [ring(b[0]) for b in B], lambda i, k: top if i < k/2-.5 else low); m.poly(ring(B[-1][0]), low); return ring
def cockpit(m, C, base, spine, bars, mat):
    arc = lambda x, w, t, g=0: [(x, -math.cos(a)*(w+g), base+math.sin(a)**.8*(t+g-base)) for a in (math.pi*i/9 for i in range(10))]; cw = lambda x: [float(np.interp(-x, [-c[0] for c in C], [c[i] for c in C])) for i in (1, 2)]
    def shell(rs, mat):
        for a, b in zip(rs, rs[1:]):
            for i in range(9): m.poly([a[i], b[i], b[i+1], a[i+1]], mat)
            for i in (0, 9): m.poly([a[i], b[i], (*b[i][:2], base-.14), (*a[i][:2], base-.14)], mat)                 # a sill down into the back
        for r in rs[:1]+rs[-1:]: m.poly(r, mat)
    shell([arc(*c) for c in C], 'canopy'); shell([arc(*c) for c in spine], mat)
    for a in bars: shell([arc(a, *cw(a), .02), arc(a-.12, *cw(a-.12), .02)], 'seam')
def j11():
    m = Model(); U, D = 'flank', 'flankdn'
    ring = body(m, [(8.7, -.32, .57, .57, .57), (7.4, -.13, .7, .72, .7), (6.2, 0, .76, .8, .76), (4.6, .1, .78, .84, .76), (3, .15, .8, .8, .66), (1, .15, .9, .64, .5), (-1.5, .12, 1., .46, .4), (-4, .08, .95, .36, .34), (-7, .02, .6, .3, .28), (-10.1, .0, .26, .22, .22), (-10.7, 0, .16, .14, .14)], 20, 2.2, U, D)
    loft(m, [oval(12.1, 0, -.6, .015, .015, .015, 20, 2), oval(11.1, 0, -.58, .05, .05, .05, 20, 2), oval(10.5, 0, -.54, .24, .24, .24, 20, 2), oval(9.6, 0, -.44, .43, .43, .43, 20, 2), ring(8.7)], 'radome')
    for x in (8.7, 7.9, 4.2, 2.6, -8.2): loft(m, [ring(x+.03, .014), ring(x-.03, .014)], 'seam')
    cockpit(m, [(7.7, .1, .62), (7.15, .36, .98), (6.5, .48, 1.27), (5.8, .52, 1.42), (5.1, .51, 1.42), (4.4, .44, 1.28), (3.6, .28, 1.06)], .45, [(4.1, .42, 1.18), (2.6, .5, 1.08), (.6, .55, .92), (-1.5, .5, .74), (-4.5, .35, .5)], (6.75, 4.5), U); m.poly([(7.55, -.03, .69), (7.4, -.03, .84), (7.4, .1, .84), (7.55, .1, .69)], 'black')
    for k in (1, -1):
        # engines hang under the blended wing, a wide tunnel between them
        T = [(2.9, 1.24, -.86, .46, .5), (1.4, 1.25, -.8, .54, .58), (-1.2, 1.27, -.56, .68, .66), (-4.2, 1.27, -.26, .7, .67), (-7.1, 1.25, -.1, .62, .62)]; tr = lambda t, g=0: oval(t[0], k*t[1], t[2], t[3]+g, t[4]+g, t[4]+g, 16, 2.7)
        lip = oval(3.4, k*1.24, -.86, .46, .5, .5, 16, 3.4, .7); loft(m, [lip]+[tr(t) for t in T[1:]], lambda i, n: U if i < n/2-.5 else D, [tr(T[-1])]); inn = oval(3.35, k*1.24, -.86, .4, .44, .44, 16, 3.4, .7); loft(m, [lip, inn], D); back = oval(2.2, k*1.24, -.8, .34, .38, .38, 16, 3); loft(m, [inn, back], 'hole', [back])
        for x in (.2, -2.6, -5.4): t = [float(np.interp(-x, [-q[0] for q in T], [q[i] for q in T])) for i in range(1, 5)]; loft(m, [tr((x+.03, *t), .014), tr((x-.03, *t), .014)], 'seam')
        c = lambda x, r: oval(x, k*1.25, -.1, r, r, r, 16, 2); loft(m, [c(-7.1, .62), c(-7.7, .6)], 'soot', [c(-7.1, .62)]); loft(m, [c(-7.7, .6), c(-8.7, .45)], lambda i, n: 'petal' if i % 2 else 'soot'); loft(m, [c(-8.7, .45), c(-7.9, .36)], 'hole', [c(-7.9, .36)])
        # leading edge extension and the blended shoulder
        E = [(6.4, .72), (5.4, .98), (4.3, 1.22), (3.2, 1.5), (2.3, 1.82), (1.5, 2.2)]
        for (a, y), (b, w) in zip(E, E[1:]): m.poly([(a, k*.55, .42), (a, k*y, .24), (b, k*w, .24), (b, k*.55, .48)], U); m.poly([(a, k*.5, .02), (a, k*y, .2), (b, k*w, .2), (b, k*.5, .02)], D); m.poly([(a, k*y, .25), (b, k*w, .25), (b, k*w, .19), (a, k*y, .19)], D)
        H = [(1.5, 2.25, .5), (-1, 2.2, .48), (-3.2, 2.15, .42), (-5.6, 2.0, .32), (-7.2, 1.85, .22)]
        for (a, y, z), (b, w, v) in zip(H, H[1:]): m.poly([(a, 0, z+.16), (a, k*y, .24), (b, k*w, .24), (b, 0, v+.16)], U); m.poly([(a, 0, -.1), (a, k*y, .16), (b, k*w, .16), (b, 0, -.1)], D)
        a, y, z = H[-1]; m.poly([(a, 0, z+.16), (a, k*y, .24), (a, k*y, .16), (a, 0, -.1)], D)
        # wing, tailplane on its boom, tall fin, small fin below
        w = Surf((1.45, k*2.1, .2), (-4.1, k*2.1, .2), (-2.75, k*7.15, .08), (-4.35, k*7.15, .08), (0, 0, 1), (.3, .1)); w.skin(m, U, D); w.patch(m, .02, .98, .1, .115, 'seam'); w.patch(m, .03, .62, .74, .985, D, (1,)); w.patch(m, .02, .64, .73, .745, 'seam', lift=.02); w.patch(m, .62, .632, .73, .99, 'seam', lift=.02); w.patch(m, .5, .82, .12, .7, 'flankdk', (1,)); pla(m, w.at(.42, .45, 1, .03), (0, k, -.02), (1, 0, 0), .5); pla(m, w.at(.42, .45, -1, .03), (0, k, -.02), (1, 0, 0), .5)
        loft(m, [oval(x, k*7.2, .08, r, r, r, 8, 2) for x, r in ((-1.6, .03), (-1.9, .07), (-4.4, .07))], D); m.box((-8.9, k*1.95-.16, -.22), (-4.4, k*1.95+.16, .16), D)
        t = Surf((-6.0, k*2.05, -.08), (-8.9, k*2.05, -.08), (-8.9, k*4.95, -.1), (-10.1, k*4.95, -.1), (0, 0, 1), (.15, .05)); t.skin(m, U, D); t.patch(m, .05, .97, .1, .118, 'seam')
        v = Surf((-4.0, k*1.98, .15), (-8.3, k*1.98, .15), (-7.1, k*1.98, 3.75), (-9.0, k*1.98, 3.75), (0, 1, 0), (.22, .08)); v.skin(m, U, U); v.patch(m, .06, .68, .74, .755, 'seam', lift=.02); v.patch(m, .67, .68, .74, .99, 'seam', lift=.02); v.patch(m, .88, .99, .01, .99, 'dielec'); pla(m, (-7.1, k*1.98+.13, 1.75), (1, 0, 0), (0, 0, 1), .42); pla(m, (-7.1, k*1.98-.13, 1.75), (1, 0, 0), (0, 0, 1), .42)
        f = Surf((-5.6, k*2.0, -.2), (-7.4, k*2.0, -.2), (-6.6, k*2.0, -1.15), (-7.5, k*2.0, -1.15), (0, 1, 0), (.08, .04)); f.skin(m, D, D)
        for i, x in enumerate((7.55, 7.2, 6.85)): m.box((x, k*.715-.02, -.22), (x+.22, k*.715+.02, .1), 'plared')                                      # number, too small to read
    return m
def gearj11():
    m = Model(); leg(m, (6.0, 0, -.6), (5.7, 0, -1.66), .09); leg(m, (4.8, 0, -.55), (5.6, 0, -1.2), .05); [wheel(m, 5.7, s*.17, -1.66, .32, .16) for s in (1, -1)]; m.box((5.2, .4, -1.15), (6.6, .44, -.6), 'flankdn')
    for s in (1, -1): leg(m, (-1.2, s*2.1, -.2), (-1.2, s*2.2, -1.5), .12); leg(m, (.1, s*2.05, -.2), (-1.1, s*2.15, -1.1), .06); wheel(m, -1.2, s*2.42, -1.51, .47, .3); m.box((-1.9, s*2.62, -1.2) if s > 0 else (-1.9, s*2.66, -1.2), (.3, s*2.66, -.1) if s > 0 else (.3, s*2.62, -.1), 'flankdn')
    return m
def brakej11():
    m = Model(); a, b = np.array([2.2, 0, 1.0]), np.array([.2, 0, 2.35]); q = lambda t, y, k=0: a+(b-a)*t+np.array([.09*k, y, .1*k]); [m.poly([q(0, -.5, k), q(1, -.5, k), q(1, .5, k), q(0, .5, k)], c) for k, c in ((1, 'flank'), (0, 'store'))]; [m.poly([q(0, y), q(1, y), q(1, y, 1), q(0, y, 1)], 'seam') for y in (-.5, .5)]; m.poly([q(1, -.5), q(1, .5), q(1, .5, 1), q(1, -.5, 1)], 'seam'); leg(m, (.7, 0, .8), q(.55, 0), .07); return m
def mig21(mark=pla, make='j7'):
    """One shape, three makes: the PF of 1966 with a thin back and no cannon, the MF of 1972 with a deep back and a twin cannon under the belly, and the Chinese J-7."""
    m = Model(); U, D = 'silver', 'belly'
    ring = body(m, [(6.75, 0, .47, .47, .47), (6.0, .0, .54, .54, .54), (4.8, .01, .6, .62, .6), (3.2, .02, .63, .66, .63), (.5, .02, .65, .66, .65), (-2.5, .02, .64, .64, .64), (-4.8, .05, .58, .58, .57), (-6.1, .1, .5, .5, .5)], 20, 2, U, D)
    c = lambda x, r, z=0: oval(x, 0, z, r, r, r, 20, 2); loft(m, [ring(6.75), c(6.95, .43)], 'seam'); loft(m, [c(6.95, .43), c(6.0, .4)], 'hole', [c(6.0, .4)]); loft(m, [c(7.85, .012), c(7.3, .14), c(6.75, .26), c(6.1, .3)], 'dielec')              # the nose is a pipe with the radar in a cone
    for x in (6.1, 4.95, 2.2, .3, -1.6, -4.4): loft(m, [ring(x+.022, .012), ring(x-.022, .012)], 'seam')
    leg(m, (5.6, 0, .56), (6.4, 0, .66), .035, 'store'); leg(m, (6.3, 0, .66), (9.0, 0, .74), .028, 'store'); [m.poly([(8.0, 0, .7), (7.8, s*.16, .7), (7.7, s*.16, .7), (7.75, 0, .7)], 'store') for s in (1, -1)]; m.poly([(6.6, -.02, .485), (4.95, -.2, .63), (4.95, .2, .63)], 'tyre')
    cockpit(m, [(4.95, .1, .64), (4.5, .3, .9), (3.95, .38, 1.06), (3.3, .38, 1.1), (2.6, .34, 1.04)], .5, dict(pf=[(2.7, .34, 1.02), (1.4, .3, .9), (-.6, .24, .8), (-2.6, .16, .72), (-4.0, .1, .66)], mf=[(2.7, .37, 1.09), (1.4, .4, 1.09), (-.6, .4, 1.06), (-2.6, .34, .98), (-4.0, .2, .8)]).get(make, [(2.7, .36, 1.06), (1.4, .36, 1.02), (-.6, .33, .98), (-2.6, .24, .88), (-4.0, .14, .74)]), (4.55, 2.8), U)
    if make == 'mf': m.box((-1.2, -.16, -.82), (1.7, .16, -.58), 'store'); [leg(m, (1.7, s*.07, -.74), (2.9, s*.07, -.74), .035, 'black') for s in (1, -1)]
    e = lambda x, r: oval(x, 0, .1, r, r, r, 16, 2); loft(m, [e(-6.1, .5), e(-6.6, .45)], lambda i, n: 'bare' if i % 2 else 'soot'); loft(m, [e(-6.6, .45), e(-6.0, .35)], 'hole', [e(-6.0, .35)])
    for k in (1, -1):
        w = Surf((1.5, k*.6, -.05), (-3.55, k*.6, -.05), (-2.95, k*3.55, -.16), (-3.7, k*3.55, -.16), (0, 0, 1), (.2, .05)); w.skin(m, U, D); w.patch(m, .03, .5, .78, .985, D, (1,)); w.patch(m, .02, .98, .765, .78, 'seam', lift=.02); w.patch(m, .5, .515, .77, .99, 'seam', lift=.02); w.patch(m, .25, .255, .1, .76, 'seam')
        for s in (1, -1): mark(m, w.at(.42, .52, s, .03), (0, k, -.03), (1, 0, 0), .34)
        g = Surf((-1.05, k*2.35, .0), (-3.2, k*2.35, .0), (-1.3, k*2.35, .2), (-3.1, k*2.35, .2), (0, 1, 0), (.03, .03)); g.skin(m, U, U)                                             # fence
        t = Surf((-4.7, k*.5, .02), (-6.25, k*.5, .02), (-6.6, k*1.87, .02), (-7.2, k*1.87, .02), (0, 0, 1), (.1, .04)); t.skin(m, U, D); leg(m, (-6.2, k*1.87, .02), (-7.3, k*1.87, .02), .04)
        for x in (4.35, 4.0, 3.65, 3.3): m.box((x, k*.632-.012, -.2), (x+.22, k*.632+.02, .1), 'plared')
        f = Surf((-2.9, k*.02, -.55), (-5.2, k*.02, -.5), (-4.0, k*.02, -1.1), (-5.2, k*.02, -1.1), (0, 1, 0), (.05, .03)); f.skin(m, D, D) if k > 0 else None
    v = Surf((-2.5, 0, .6), (-6.35, 0, .55), (-5.6, 0, 2.75), (-7.0, 0, 2.75), (0, 1, 0), (.18, .07)); v.skin(m, U, U); v.patch(m, .1, .8, .76, .775, 'seam', lift=.02); v.patch(m, .87, .99, .01, .99, 'dielec', lift=.02); [mark(m, (-5.2, s*.1, 1.5), (1, 0, 0), (0, 0, 1), .32) for s in (1, -1)]; loft(m, [oval(x, 0, .72, r, r, r, 10, 2) for x, r in ((-5.9, .16), (-7.0, .15), (-7.15, .06))], 'store', [oval(-7.15, 0, .72, .06, .06, .06, 10, 2)])
    return m
MODELS = dict(j11=j11, gearj11=gearj11, brakej11=brakej11, f21=mig21, gear21=f104.gear)

# ---- the cockpits, each with its own layout: `FLANKER` and `FISHBED` in view.rs know the places
TEAL = ramp('0c3a3c', '18676a', '2f938e', '74c2b4'); DARK = ramp('101216', '1d2025', '30343a', '4c525a'); MINT = (142, 222, 170); G, Y, R = (72, 160, 120), (214, 170, 60), (200, 64, 48)
def dressed(side, ink, draw):
    """Draw with these side walls, and with print of this colour."""
    was, text = (pit.SIDE, pit.INK, pit.DULL), Pit.text
    try: pit.SIDE, pit.INK, pit.DULL = side, ink, tuple(int(c*.72) for c in ink); Pit.text = lambda s, t, x, y, col=ink, k=1, mid=True: text(s, t, x, y, col, k, mid); p = Pit(); draw(p); return p.save()
    finally: (pit.SIDE, pit.INK, pit.DULL), Pit.text = was, text
def stripes(p, x, y, w, h): m = (sx > x) & (sx < x+w) & (sy > y) & (sy < y+h); p.zone(m*1., YELLOW, 5); p.zone((m & ((sx+sy) % 7 < 3.5))*1., BLACK, 1.4)
def pitj11(c):
    """After pictures of the real one: black, a tall sight on two posts, round dials on the left, a blue screen and a fuel tape on the right."""
    if 1:
        p = c.p
        ax = np.abs(sx-320); hoop(p, 236, 330, 11, BLACK, 3); sides(p, DARK, ('FUEL', 'EXT LT', 'RADIO', 'BATTERY', 'DAMPERS', 'APU', 'SENSORS', 'AIR COND', 'INT LT', 'OXYGEN', 'ANTI ICE', 'IFF', 'HEATING', 'PARACHUTE'))
        top = 209+(ax/206)**6*36; k = (sy > top) & (ax < 222) & (sy < 372); p.zone(k*1., BLACK, 3.0-(sy-top)*.06); p.zone((k & (sy < top+1.6))*1., BLACK, 5.6)
        p.poly([(140, 231), (500, 231), (528, 290), (536, 372), (104, 372), (112, 290)], DARK, 3.4)
        for a, b, e, d in ((168, 266, 168, 358), (246, 264, 246, 358), (320, 264, 320, 332), (394, 322, 498, 322), (140, 264.4, 392, 264.4)): p.line(a, b, e, d, .5, (12, 13, 16)); p.line(a+.6, b+.6, e+.6, d+.6, .3, (92, 98, 106))
        # the sight: hose, projector with its lens, posts and visor
        for (a, b), (e, d) in zip(((228, 176), (212, 178), (203, 190), (200, 204)), ((212, 178), (203, 190), (200, 204), (201, 216))): p.limb(a, b, 5, e, d, 5, GREY, 3.2, .9)
        q = np.hypot((sx-320)/40, (sy-207)/12); p.zone((q < 1)*(sy < 209), PALE, 3.2-(sy-196)*.12+(q > .86)*2)
        for s in (-1, 1): p.poly([(320+s*88, 52), (320+s*95, 52), (320+s*104, 208), (320+s*88, 208)][::s], BLACK, 3.4); p.line(320+s*89, 56, 320+s*89, 206, .6, (84, 90, 98)); p.box(320+s*98-7, 193, 14, 12, BLACK, 3.6, r=2, drop=1); p.screw(320+s*98, 199, 1.6)
        k = np.abs((sy-52)+(1-((sx-320)/92)**2)*15); p.zone((k < 3.4)*(ax < 95), BLACK, 4.2-(k > 2)*1.6)
        p.box(258, 204, 124, 24, BLACK, 3.6, r=3, drop=2); [p.screw(276+i*88, 216, 1.4) for i in (0, 1)]; p.knob(267, 216, 4, -.6); p.knob(373, 216, 4, .9); p.text('BRIGHT', 267, 223.6); p.text('NIGHT', 373, 223.6)
        # weapon switches, and the display with the outline of the aircraft
        p.box(144, 233, 98, 30, DARK, 2.6, r=2, drop=1); c.flips(['F6', 'Z', 'V', 'X'], 147, 235.5, 2, 25, 12.6, frame=False); stripes(p, 199, 235.5, 40, 25); p.box(202, 239, 34, 18, RED, 2, r=1.5, drop=.8); p.text('DROP', 219, 243.4, (250, 226, 200)); p.text('ALL', 219, 249.4, (250, 226, 200))
        p.box(260, 230.5, 120, 32.5, BLACK, 3.6, r=2.4, drop=1.4); c.arms(264, 235.4, 4, 40, 6.6, '', False); c.turn('9', 326, 248, 5, ('1', '2', 'ALL')); c.stations(346, 236, 6, 28, ''); c.drum('rounds', 360, 249, 3)
        # dials
        p.dial(152, 281, 13, (0, 10, 20, 30), 4, 'AOA', [(.75, 1, R)]); p.dial(184, 281, 13, (0, 4, 8, 12, 16), 3, 'KM/H'); p.dial(152, 312, 13, range(10), 1, 'KM', whole=True); p.dial(184, 312, 13, (12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11), 1, whole=True); p.dial(152, 342, 11, (-2, 0, 2, 4, 6, 8), 1, 'G', [(.95, 1, R)]); p.dial(184, 342, 11, (0, 1, 2, 3), 4, 'MACH', [(.8, 1, R)])
        for y in (286, 335): p.box(200.5, y-23.5, 47, 47, BLACK, 3.6, r=3, drop=1.6); p.disc(224, y, 22.4, PANEL, 2.6, -1.8); p.disc(224, y, 21, BLACK, .5, -.3); [p.screw(224+a*20.6, y+b*20.6, 1.1) for a in (-1, 1) for b in (-1, 1)]
        for a in range(-60, 61, 15): t = math.radians(a); p.line(224+math.sin(t)*21.6, 286+math.cos(t)*21.6, 224+math.sin(t)*19, 286+math.cos(t)*19, .5, MINT)
        p.dial(270, 283, 14, (-60, -30, 0, 30, 60), 4, 'M/S'); p.dial(302, 283, 14, (0, 20, 40, 60, 80, 100), 1, 'RPM', [(.85, 1, Y)]); p.dial(266, 314, 10.4, (2, 4, 6, 8, 10), 1, 'EGT L', [(.85, 1, R)], square=False); p.dial(291, 314, 10.4, (2, 4, 6, 8, 10), 1, 'EGT R', [(.85, 1, R)], square=False); p.dial(266, 342, 10.4, (0, 1, 2, 3), 1, 'OIL', [(.3, .8, G)], square=False); p.dial(291, 342, 10.4, (0, 1, 2, 3), 1, 'HYD', [(.4, .9, G)], square=False)
        p.box(320.4, 266.6, 71, 63.6, BLACK, 3.2, r=2, drop=1.2); c.flips('N K J C F 0 - T O U ; L . F2 F1'.split(), 321.6, 268, 3, 23, 11.6, frame=False); c.key(',', 0, 0, 0, 0); p.box(307, 333.5, 84, 25, BLACK, 3.2, r=2, drop=1); c.drum('nm', 321, 338, 3, 'KM'); c.drum('chaff', 349, 338, 2, 'PASS'); c.drum('flares', 374, 338, 2, 'IR')
        # the screen with its buttons
        p.box(394, 226, 100, 95, BLACK, 4, r=3, drop=2); p.box(404.5, 234.5, 79, 77, BLACK, .15); [p.box(a, 242+i*16, 5.4, 9, PANEL, 4.8, r=1, drop=.7) for a in (397, 485.8) for i in range(4)]; [p.knob(a, 230.4, 2.2, a) for a in (402, 486)]; p.text('FLIGHT', 426, 229.4); p.text('TACTICAL', 458, 229.4); p.text('BRT', 444, 314.4)
        c.beryoza(418, 341, .84)
        p.box(441, 324, 53, 17, BLACK, 3.2, r=2, drop=1); c.lamps(('LOCK', 'RANGE'), 443, 326.4, 2, 23, 8); [p.box(442+i % 4*13, 343+i//4*8, 11.6, 6.8, DARK, 4.4, r=1, drop=.6) for i in range(8)]
        p.box(497, 262, 25, 70, BLACK, 3.6, r=2, drop=1.4); p.box(506, 270, 7, 58, BLACK, .2); p.text('FUEL', 509.5, 264.6)
        for i in range(10): p.line(502 if i % 3 == 0 else 503.6, 327-i*6.2, 505.4, 327-i*6.2, .4, MINT); i % 3 == 0 and p.text(str(i), 500.4, 325.8-i*6.2)
        p.box(495, 334, 32, 11, BLACK, 2.8, r=1); p.box(497, 335.6, 28, 7.8, BLACK, .15); p.poly([(501, 239), (522, 246), (524, 258), (503, 255)], PALE, 5.6); [p.line(504, 244+i*3.4, 518, 248.4+i*2.6, .4, (70, 72, 78)) for i in range(3)]
        p.box(103, 301, 34, 54, DARK, 3.2, r=2, drop=1); p.box(117.5, 304, 6, 30, BLACK, .3); p.text('UP', 110, 306); p.text('DOWN', 110, 324); p.text('GEAR', 128.5, 350.5); p.poly([(116, 272), (136, 266), (137, 270), (117, 276)], RED, 4.4); p.text('EMERG', 127, 270, (250, 226, 200))
        # the spare compass hangs from the bow
        p.line(500, 100, 526, 92, 4, (28, 30, 35)); p.disc(500, 114, 13, BLACK, 3.4, 1.2, 1); p.disc(500, 114, 10, BLACK, .4); p.text('N', 500, 127.6)
        glass(p, [(262, 43), (292, 38), (348, 38), (378, 43), (407, 54), (408, 206), (232, 206), (233, 54)], (74, 62, 22, .34)); p.box(306, 571, 28, 14, YELLOW, 4.6, r=3, drop=2); [p.poly([(309+i*8, 571), (313+i*8, 571), (310+i*8, 585), (306+i*8, 585)], BLACK, 1.4) for i in range(3)]
        D = lambda k, x, y, r, a, b: c.note('dial', x, y, r=r, s=k, lo=a, hi=b)
        D('aoa', 152, 281, 13, 0, 30); D('kmh', 184, 281, 13, 0, 16); c.note('height', 152, 312, r=13, s='m'); c.note('clock', 184, 312, r=13); D('g', 152, 342, 11, -2, 8); D('mach', 184, 342, 11, 0, 3); D('ms', 270, 283, 14, -60, 60); D('rpm', 302, 283, 14, 0, 100); [D('egt', x, 314, 10.4, 0, 10) for x in (266, 291)]; D('oil3', 266, 342, 10.4, 0, 3); D('hyd', 291, 342, 10.4, 0, 3)
        c.note('ball', 224, 286, r=19); c.bars(224, 286, 19); c.note('rose', 224, 335, r=1.1); c.key('Y', 203, 314, 42, 42); c.note('page', 406, 236, s='raw'); c.key('click', 406, 246, 76, 64); c.key('O', 406, 236, 76, 10); c.note('tape', 506.8, 270, w=5.4, h=57, s='kg', lo=0, hi=9.2); c.drum('kg', 511, 336.4, 4); c.note('head', 500, 112.6)
        c.key('Backspace', 199, 235.5, 40, 25); c.key('G', 103, 301, 34, 54); c.key('F4', 304, 566, 32, 28); c.key('/', 0, 0, 0, 0); c.key('F3', 0, 0, 0, 0)
def pit21(c):
    """After pictures of the real one: turquoise, an arched sight in a round bolted frame, the hooded radar tube under it, and dials on both sides."""
    if 1:
        p = c.p
        ax = np.abs(sx-320); hoop(p, 366, 290, 14, TEAL, 2.6); sides(p, TEAL, ('THROTTLE', 'TRIM', 'RADIO', 'IFF', 'FLAPS', 'FUEL', 'OXYGEN', 'BATTERY', 'LIGHTS', 'BEACON', 'PITOT', 'AIR COND', 'PARACHUTE', 'CANOPY'))
        d = (np.hypot((sx-320)/152, (sy-140)/146)-1)*150; k = (np.abs(d) < 12) & (sy < 232); p.zone(k*1., TEAL, 3.2-d*.13-(sx-320)*.006); p.zone((k & (d < -10))*1., PALE, 5.6); p.zone((k & (d > 9.6))*1., BLACK, 1.4)      # the round frame of the front glass
        for i in range(-7, 8):
            t = i*.29; x, y = 320+math.sin(t)*153, 140-math.cos(t)*147
            if y < 214: p.disc(x, y, 3.4, TEAL, 5, 1.6, 1.6); p.disc(x, y, 1.3, BLACK, 1)
        for s in (-1, 1):
            for (a, b), (u, e) in zip(((133, 170), (137, 184), (128, 200)), ((137, 184), (128, 200), (118, 214))): p.limb(320+s*a, b, 4.6, 320+s*u, e, 4.6, BLACK, 3, 1.2)
            p.box(320+s*134-14, 146, 28, 24, BLACK, 3.4, r=4, drop=2); p.box(320+s*134-9, 151, 18, 13, BLACK, 1.2, r=2)
        e = np.clip(ax/212, 0, 1); top = 204.5+e**2.3*49; k = (sy > top) & (ax < 212) & (sy < top+20); p.zone(k*1., TEAL, 5.4-(sy-top)*.2)
        k = (sy > top+3) & (sy < 372) & (ax < 206); p.zone(k*1., TEAL, 4.5-(sy-top)*.005-np.clip(9-(sy-top), 0, 9)*.2); [p.zone((k & (np.abs(ax-c) < .5))*1., TEAL, 1.6) for c in (112, 168)]; p.zone((k & (np.abs(sy-311) < .5))*1., TEAL, 1.6)
        # sight brackets, the drum under the glass, and the radar in its hood
        for s in (-1, 1): p.poly([(320+s*82, 150), (320+s*91, 150), (320+s*95, 214), (320+s*82, 214)][::s], BLACK, 2.8); p.line(320+s*84, 154, 320+s*85, 210, .7, (78, 84, 92)); p.disc(320+s*55, 215, 8, BLACK, 3.8, 1.6, 1.4); p.disc(320+s*55, 215, 4.6, BLACK, 1.6)
        p.box(215, 198, 26, 18.5, BLACK, 3.2, r=3, drop=1.4); p.disc(228, 206.5, 5.6, BLACK, 1.4, .6); c.note('ready', 228, 206.5); p.text('LAUNCH', 228, 213)
        p.box(276, 210, 88, 94, BLACK, 3, r=7, drop=3); q = np.hypot((sx-320)/44, (sy-222)/16); k = (q < 1) & (sy < 221); p.zone(k*1., BLACK, 3.6); p.zone((k & (q < .92))*1., PALE, 2.6); p.zone((k & (q > .92))*1., BLACK, 5)
        for i, word in enumerate(('0', '.5', '1', '2', '3')): x = 288+i*16; y = 222-math.sqrt(1-((x-320)/44)**2)*16; p.line(x, y+3, x, y+5.4, .5, (24, 24, 28)); p.text(word, x, y+6.6, (24, 24, 28))
        p.disc(320, 254, 35, BLACK, 4, 1.4); p.disc(320, 254, 33, BLACK, 1.4, -.8); w = p.win(286, 220, 354, 288); d = np.hypot(sx[w]-320, sy[w]-254); p.lay(w, (31.6-d)*S, np.array([34, 74, 52])*(1-np.clip(d/31.6, 0, 1)**2*.5)[..., None]+speck[w][..., None]*8); p.lay(w, ((np.hypot(sx[w]-309, sy[w]-239) < 12) & (d < 30))*.1, (220, 255, 230)); c.lamps(('LOCK', 'RANGE'), 287, 292, 2, 32, 8)
        for s in (-1, 1): p.box(320+s*37-3, 226, 6, 9, RED, 3.4, r=1, drop=.6)
        # dials
        p.dial(184, 238, 17, (0, 4, 8, 12, 16, 20), 3, 'KM/H', [(.62, .75, Y), (.75, 1, R)]); p.dial(184, 276, 17, range(10), 4, 'KM', whole=True)
        for y in (240, 287): p.box(230.5, y-23.5, 47, 47, BLACK, 3.6, r=6, drop=1.6); p.disc(254, y, 22.4, PANEL, 2.6, -1.8); p.disc(254, y, 21, BLACK, .5, -.3); [p.screw(254+a*20, y+b*20, 1.1) for a in (-1, 1) for b in (-1, 1)]
        for y, l, t in ((236, (-2, 2, 6), 'G'), (260, (0, 1, 2), 'CABIN'), (284, (12, 3, 6, 9), '')): p.dial(216, y, 8.6, l, 2, t, whole=not t, square=False)
        p.dial(383, 238, 15, (-60, -30, 0, 30, 60), 4, 'M/S'); p.dial(383, 274, 15, (0, .4, .8, 1.2, 1.6, 2), 1, 'MACH', [(.94, 1, R)]); p.dial(419, 242, 15, (0, 20, 40, 60, 80, 100), 3, 'RPM', [(.85, 1, Y)]); p.dial(419, 278, 15, (2, 4, 6, 8, 10), 3, 'EGT', [(.85, 1, R)]); p.dial(457, 249, 14, (0, 5, 10, 15, 20, 25), 1, 'FUEL', [(0, .16, R)])
        c.sirena(457, 284); c.lamps(('FUEL', 'HIT', 'GEAR', 'BRAKE'), 367, 297, 4, 16, 8.4)
        for i in range(3): p.disc(491, 262+i*13, 4.4, BLACK, 3.6, 1, 1); p.disc(491, 262+i*13, 3, (RED, GREY, RED)[i], 4.6, 1.6); p.toggle(508, 270+i*12, 1.1, i != 1)
        c.quad(145, 246, 48, ('AB', 'MAX', 'IDLE'))
        # switches, weapons, map and lamps
        p.box(126, 311.8, 174, 47.4, BLACK, 3, r=3, drop=1.4)
        c.flips('F6 V Z X - T C F O ; N K J L . F2 F1'.split(), 133, 313.4, 5, 33, 10.8, frame=False); c.key(',', 0, 0, 0, 0)
        p.box(230, 347, 67, 10.6, RED, 2.4, r=1.5, drop=.8); p.text('DROP ALL', 263, 350.6, (250, 226, 200)); c.key('Backspace', 230, 347, 67, 10.6); [p.poly([(a+i*4, 348), (a+2+i*4, 348), (a+i*4, 356.6), (a-1.6+i*4, 356.6)], YELLOW, 4.6) for a in (232, 285) for i in range(3)]
        c.arms(340, 320, 4, 62, 9, 'WEAPONS'); p.box(408, 312, 122, 47, BLACK, 3, r=2, drop=1.2); c.turn('9', 430, 330, 6.6, ('1', '2', 'ALL'), 'BOMBS'); c.drum('rounds', 466, 318, 3, 'ROUNDS'); c.stations(452, 338, 4, 34); [p.toggle(500+i%2*14, 322+i//2*13, 1.2, i%3>0) for i in range(6)]
        p.zone(((ax < 1.7) & (sy > 305) & (sy < 430))*1., PALE, 6.6)                                    # the white line that shows where the stick is centred
        c.fixed(TEAL, 3.4)
        p.disc(560, 236, 15, BLACK, 4, 1.4, 2); p.disc(560, 236, 12, BLACK, 1.2); [p.line(560, 236, 560+math.cos(i*math.tau/3)*11, 236+math.sin(i*math.tau/3)*11, 3.4, (150, 156, 156)) for i in range(3)]; p.disc(560, 236, 2.6, PALE, 5, 1); p.line(560, 251, 566, 268, 2.4, (60, 66, 70))
        arch = [(320+87*math.cos(t), 118-66*math.sin(t)) for t in (math.pi*(1-i/18) for i in range(19))]; glass(p, arch+[(405, 208), (235, 208)], (20, 34, 74, .30))
        for (a, b), (u, e) in zip([(236, 166)]+arch, arch+[(404, 166)]): p.line(a, b, u, e, 2.2, (150, 182, 190)); p.line(a+.5, b+.6, u+.5, e+.6, .8, (226, 240, 240))
        D = lambda k, x, y, r, a, b: c.note('dial', x, y, r=r, s=k, lo=a, hi=b)
        D('kmh', 184, 238, 17, 0, 20); c.note('height', 184, 276, r=17, s='m'); D('g', 216, 236, 8.6, -2, 6); D('cabin', 216, 260, 8.6, 0, 20); c.note('clock', 216, 284, r=8.6); D('ms', 383, 238, 15, -60, 60); D('mach', 383, 274, 15, 0, 2); D('rpm', 419, 242, 15, 0, 100); D('egt', 419, 278, 15, 2, 10); D('lit', 457, 249, 14, 0, 25)
        c.note('ball', 254, 240, r=19); c.bars(254, 240, 19); c.note('rose', 254, 287, r=1.1); c.key('Y', 233, 266, 42, 42); c.note('tube', 320, 254, r=31, s='green'); c.key('click', 288, 222, 64, 64); c.note('span', 288, 210, w=64, h=9.6)

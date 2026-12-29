"""The player's F/A-18C for the outside view, with everything that hangs under it. Metres, nose along +x, +y is the right wing."""
import math
import numpy as np
from render import Model, ramp, add_ramps
import jets
flat = lambda c: ramp(c, c)
add_ramps(upper=ramp('1f2733', '55636f', '8896a1', 'b9c4ca'), lower=ramp('2b333f', '6f7d88', 'a7b3ba', 'dbe1e1'), starlow=ramp('2b333f', '6f7d88', 'a7b3ba', 'dbe1e1'), seam=ramp('1a212b', '3c4852', '5b6872', '77848c'), mark=ramp('222b36', '3f4d5a', '53626e', '6b7a85'),
          radome=ramp('262d38', '5d6871', '8b969c', 'b3bcbf'), petal=ramp('17141c', '463d40', '7a6b64', 'b09d8a'), soot=ramp('0d0c12', '272329', '453d40', '675a56'), hole=ramp('07080d', '0d0f16', '14171f', '1b1f29'), strip=flat('c9d98a'), burn=ramp('c9421a', 'e2571c', 'f0762a', 'f79a3c'), core=flat('ffeeb0'), store=ramp('3a3f48', '8d949a', 'c9cdcc', 'f4f3ea'), bomb=ramp('1c2119', '39422b', '5f6a40', '8d9561'), tyre=ramp('0d0f1a', '1c1f2c', '34394a', '4c5262'))
L = lambda a, b, t: a+(b-a)*t
def oval(x, y, z, w, up, dn, n=16, sq=2.4, rake=0):
    """A rounded box across the jet: half-width, height above and below its middle."""
    out = []
    for i in range(n):
        a = (i+.5)*math.tau/n; c, s = math.cos(a), math.sin(a); f = (abs(c)**sq+abs(s)**sq)**(-1/sq); v = s*f*(up if s > 0 else dn); out.append((x+rake*v, y+c*f*w, z+v))
    return out
def loft(m, rings, mat, cap=()):
    for a, b in zip(rings, rings[1:]):
        for i in range(len(a)):
            k = (i+1) % len(a); m.poly([a[i], b[i], b[k], a[k]], mat(i, len(a)) if callable(mat) else mat)
    for r in cap: m.poly(r[::2] if len(r) > 12 else r, mat if isinstance(mat, str) else 'lower')
skin = lambda i, n: 'upper' if i < n/2-.5 else 'lower'
class Surf:
    """A wing or fin: root and tip each as (leading edge, trailing edge), swelling along `up`."""
    def __init__(s, r0, r1, t0, t1, up, th): s.r = [np.array(p, float) for p in (r0, r1, t0, t1)]; s.up = np.array(up, float); s.th = th
    def at(s, a, f, side, lift=0):
        r0, r1, t0, t1 = s.r; h = np.interp(f, (0, .12, .4, 1), (0, .8, 1, .12))*L(*s.th, a)/2+lift; return L(L(r0, r1, f), L(t0, t1, f), a)+s.up*h*side
    def skin(s, m, top, low):
        fs = (0, .12, .4, .72, 1); y, w = abs(s.r[0][1]), abs(s.r[2][1]-s.r[0][1]); o = -min(.35, y*.9)/w if abs(s.up[2]) > .7 and y < (2.7 if s.r[0][0]+s.r[1][0] < -6 else 1.3) and w > .3 else 0       # a wing runs on into the body, or the ground shows between them
        for side, mat in ((1, top), (-1, low)):
            for f, g in zip(fs, fs[1:]): m.poly([s.at(o, f, side), s.at(1, f, side), s.at(1, g, side), s.at(o, g, side)], mat)
        for a in (o, 1): m.poly([s.at(a, f, 1) for f in fs]+[s.at(a, f, -1) for f in fs[:0:-1]], top)
        m.poly([s.at(o, 1, 1), s.at(1, 1, 1), s.at(1, 1, -1), s.at(o, 1, -1)], 'seam')
    def patch(s, m, a, b, f, g, mat, sides=(1, -1), lift=.015):
        cut = [f]+[c for c in (.12, .4) if f < c < g]+[g]
        for side in sides:
            for p, q in zip(cut, cut[1:]): m.poly([s.at(a, p, side, lift), s.at(b, p, side, lift), s.at(b, q, side, lift), s.at(a, q, side, lift)], mat)
def star(m, p, u, v, r):
    """Low-visibility national marking on a flat place: p the middle, u along the bars, v up."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n = n/np.linalg.norm(n); q = lambda a, b, h=0: p+u*a*r+v*b*r+n*h
    for h in (.012, -.012):
        m.poly([q(math.cos(i*math.tau/12), math.sin(i*math.tau/12), h) for i in range(12)], 'mark')
        for s in (1, -1): m.poly([q(s, .28, h), q(s*1.9, .28, h), q(s*1.9, -.28, h), q(s, -.28, h)], 'mark')
        pt = [q(math.sin(i*math.tau/5)*.92, math.cos(i*math.tau/5)*.92, h*2) for i in range(5)]; mid = [q(math.sin((i+.5)*math.tau/5)*.36, math.cos((i+.5)*math.tau/5)*.36, h*2) for i in range(5)]
        for i in range(5): m.poly([pt[i], mid[i], q(0, 0, h*2), mid[i-1]], 'starlow')
SEG = {'2': 'abged', '0': 'abcdef', '7': 'abc', '4': 'fgbc'}
def f18():
    m = Model()
    # fuselage: x, middle z, half-width, height above, height below
    B = [(9.25, -.2, .03, .03, .03), (8.9, -.19, .15, .15, .15), (8.4, -.17, .27, .27, .27), (7.8, -.14, .39, .39, .39), (7.2, -.1, .48, .5, .47), (6.5, -.05, .55, .6, .54), (5.6, 0, .61, .62, .62), (4.4, 0, .66, .6, .68), (2.6, 0, .7, .62, .7), (.6, 0, .72, .66, .7), (-1.5, 0, .72, .62, .66), (-3.6, 0, .7, .5, .56), (-5.6, 0, .55, .36, .4), (-6.9, 0, .2, .2, .2)]
    size = lambda x: [float(np.interp(-x, [-b[0] for b in B], [b[i] for b in B])) for i in range(1, 5)]
    ring = lambda x, g=0: (lambda z, w, u, d: oval(x, 0, z, w+g, u+g, d+g, 20, 2.3))(*size(x))
    loft(m, [ring(b[0]) for b in B[:4]]+[ring(7.55)], 'radome', [ring(9.25)]); loft(m, [ring(7.55)]+[ring(b[0]) for b in B[4:]], skin, [ring(-6.9)])
    for x in (7.55, 6.62, 4.9, 3.3): loft(m, [ring(x+.025, .012), ring(x-.025, .012)], 'seam')
    m.poly([(8.15, -.05, .2), (7.72, -.05, .285), (7.72, .05, .285), (8.15, .05, .2)], 'hole')                                      # gun port
    # canopy, its frame and the spine behind it
    C = [(6.55, .05, .58), (6.15, .30, .84), (5.65, .42, 1.06), (5.05, .47, 1.2), (4.4, .47, 1.23), (3.7, .43, 1.15), (3.0, .34, 1.0), (2.3, .16, .86)]
    arc = lambda x, w, t, g=0: [(x, -math.cos(a)*(w+g), .46+math.sin(a)**.8*(t+g-.46)) for a in (math.pi*i/9 for i in range(10))]
    cw = lambda x: [float(np.interp(-x, [-c[0] for c in C], [c[i] for c in C])) for i in (1, 2)]
    def shell(rs, mat):
        for a, b in zip(rs, rs[1:]):
            for i in range(9): m.poly([a[i], b[i], b[i+1], a[i+1]], mat)
        for r in (rs[0], rs[-1]): m.poly(r, mat)
    shell([arc(*c) for c in C], 'canopy')
    for a, b in ((5.72, 5.6), (3.12, 3.0)): shell([arc(a, *cw(a), .018), arc(b, *cw(b), .018)], 'seam')
    for s in (1, -1):
        for (a, w, _), (b, v, _) in zip(C, C[1:]): m.poly([(a, s*(w+.03), .46), (b, s*(v+.03), .46), (b, s*(v+.03), .54), (a, s*(w+.03), .54)], 'seam')
    shell([arc(2.95, .34, .97), arc(1.8, .4, .93), arc(0, .42, .86), arc(-2, .4, .76), arc(-4.6, .28, .56)], 'upper'); m.box((1.2, -.02, .9), (1.6, .02, 1.12), 'seam'); m.box((-3.1, -.02, -.95), (-2.7, .02, -.6), 'seam')
    for k in (1, -1):
        # engine trunk from the raked intake back to the nozzle
        T = [(1.7, 1.13, -.26, .4, .45), (.6, 1.12, -.25, .43, .46), (-1.2, 1.02, -.18, .52, .5), (-3.4, .82, -.08, .6, .56), (-5.4, .68, 0, .6, .56), (-6.7, .62, .02, .53, .52)]
        tr = lambda x, g=0: (lambda y, z, w, h: oval(x, k*y, z, w+g, h+g, h+g, 16, 2.6))(*[float(np.interp(-x, [-t[0] for t in T], [t[i] for t in T])) for i in range(1, 5)])
        lip = oval(1.95, k*1.13, -.26, .4, .45, .45, 16, 3.2, .45); loft(m, [lip, tr(.6)]+[tr(t[0]) for t in T[2:]], skin); inner = oval(1.9, k*1.13, -.26, .35, .4, .4, 16, 3.2, .45); loft(m, [lip, inner], 'lower'); loft(m, [inner, oval(.9, k*1.1, -.26, .3, .34, .34, 16, 3)], 'hole', [oval(.9, k*1.1, -.26, .3, .34, .34, 16, 3)])
        for x in (-.4, -2.4, -4.3, -5.7): loft(m, [tr(x+.02, .012), tr(x-.025, .012)], 'seam')
        for i, (x, r, q, t) in enumerate([(-6.7, .52, -7.05, .5), (-7.05, .5, -7.85, .37)]): loft(m, [oval(x, k*.62, .02, r, r, r, 16, 2), oval(q, k*.62, .02, t, t, t, 16, 2)], (lambda i, n: 'petal' if i % 2 else 'soot') if i else 'soot')
        loft(m, [oval(-7.85, k*.62, .02, .37, .37, .37, 16, 2), oval(-7.2, k*.62, .02, .3, .3, .3, 16, 2)], 'hole', [oval(-7.2, k*.62, .02, .3, .3, .3, 12, 2)])
        # leading edge extension, then the flat shoulder over the engines
        E = [(6.0, .6), (5.4, .84), (4.6, 1.02), (3.6, 1.18), (2.6, 1.36), (1.6, 1.66), (.9, 2.0), (.3, 2.35)]
        for (a, y), (b, w) in zip(E, E[1:]):
            m.poly([(a, k*.45, .4), (a, k*y, .3), (b, k*w, .3), (b, k*.45, .42)], 'upper'); m.poly([(a, k*.45, .2), (a, k*y, .28), (b, k*w, .28), (b, k*.45, .2)], 'lower'); m.poly([(a, k*y, .3), (b, k*w, .3), (b, k*w, .27), (a, k*y, .27)], 'lower')
        S = [(.3, 1.75, .36), (-1.5, 1.6, .42), (-3.5, 1.42, .46), (-5.3, 1.2, .42), (-6.6, 1.05, .36)]
        for (a, y, z), (b, w, v) in zip(S, S[1:]): m.poly([(a, k*.35, z+.16), (a, k*y, z-.08), (b, k*w, v-.08), (b, k*.35, v+.1)], 'upper')
        for x in (-.7, -2.5, -4.4): m.poly([(x, k*.5, .6), (x, k*1.3, .47), (x-.05, k*1.3, .47), (x-.05, k*.5, .6)], 'seam')
        for x in (.0, -.3): m.poly([(x, k*.62, .53), (x, k*1.0, .47), (x-.16, k*1.0, .475), (x-.16, k*.62, .535)], 'hole')               # bleed air louvres
        # wing, with flaps, aileron, fold line and tip rail
        w = Surf((.55, k*1.5, .3), (-3.5, k*1.5, .3), (-1.4, k*5.6, .14), (-3.05, k*5.6, .14), (0, 0, 1), (.26, .1)); w.skin(m, 'upper', 'lower')
        w.patch(m, .02, .99, .115, .13, 'seam'); w.patch(m, .03, .56, .72, .985, 'lower', (1,)); w.patch(m, .59, .97, .74, .985, 'lower', (1,)); w.patch(m, .02, .98, .715, .732, 'seam', lift=.02); w.patch(m, .572, .584, .01, .99, 'seam', lift=.02); w.patch(m, .3, .305, .13, .71, 'seam'); w.patch(m, .8, .806, .13, .71, 'seam')
        loft(m, [oval(.2, k*5.68, .15, .03, .04, .04, 8, 2), oval(-.1, k*5.68, .15, .07, .08, .08, 8, 2), oval(-2.9, k*5.68, .15, .07, .08, .08, 8, 2)], 'lower', [oval(-2.9, k*5.68, .15, .07, .08, .08, 8, 2)])
        if k < 0: star(m, w.at(.4, .42, 1, .03), (1, 0, -.02), (0, 1, .04), .42)
        star(m, (-.1, k*1.585, -.2), (1, k*.035, 0), (0, 0, 1), .22)
        # tailplane and fin
        t = Surf((-5.3, k*1.15, -.02), (-7.35, k*1.15, -.02), (-7.3, k*3.4, -.1), (-8.15, k*3.4, -.1), (0, 0, 1), (.13, .05)); t.skin(m, 'upper', 'lower'); t.patch(m, .05, .97, .1, .118, 'seam')
        v = Surf((-2.75, k*.98, .4), (-5.75, k*.98, .4), (-5.15, k*1.93, 3.05), (-6.45, k*1.93, 3.05), (0, k*.94, -.34), (.2, .08)); v.skin(m, 'upper', 'upper')
        v.patch(m, .12, .62, .7, .99, 'lower'); v.patch(m, .1, .64, .685, .705, 'seam', lift=.02); v.patch(m, .62, .632, .7, .99, 'seam', lift=.02); v.patch(m, .1, .112, .7, .99, 'seam', lift=.02); v.patch(m, .8, .97, .01, .99, 'royal'); v.patch(m, .76, .79, .01, .99, 'gold2'); v.patch(m, .22, .25, .2, .55, 'strip', lift=.02)
        # number on the nose, light strips, small probes
        side = lambda x, z: (x, k*(size(x)[1]+.012), z)
        for n, ch in enumerate('207'):
            o = 6.35-k*(n-1)*.28
            for g in SEG[ch]:
                (a, c), (b, d) = dict(a=((-1, 1), (1, 1)), b=((1, 1), (1, 0)), c=((1, 0), (1, -1)), d=((-1, -1), (1, -1)), e=((-1, 0), (-1, -1)), f=((-1, 1), (-1, 0)), g=((-1, 0), (1, 0)))[g]; q = lambda u, h: side(o-k*u*.075, -.08+h*.14); e = .025
                if c == d: m.poly([q(a, c+.18), q(b, c+.18), q(b, c-.18), q(a, c-.18)], 'mark')
                else: m.poly([q(a-.33, c), q(a+.33, c), q(a+.33, d), q(a-.33, d)], 'mark')
        m.poly([side(5.5, .02), side(4.95, .02), side(4.95, .09), side(5.5, .09)], 'strip'); m.box((6.9, k*.5-.03, -.32), (7.25, k*.5+.03, -.27), 'seam')
    return m
def wheel(m, x, y, z, r, w):
    ring = lambda s, q: [(x+q*math.cos(a), y+s*w/2, z+q*math.sin(a)) for a in (i*math.tau/12 for i in range(12))]; loft(m, [ring(-1, r), ring(1, r)], 'tyre', [ring(-1, r), ring(1, r)])
    for s in (1, -1): m.poly([(a, b+s*.012, c) for a, b, c in ring(s, r*.5)], 'store')
def leg(m, a, b, r, mat='store'):
    a, b = np.array(a, float), np.array(b, float); d = (b-a)/np.linalg.norm(b-a); u = np.cross(d, (0, 1, 0) if abs(d[1]) < .9 else (1, 0, 0)); u /= np.linalg.norm(u); v = np.cross(d, u); R = lambda p: [p+(u*math.cos(t)+v*math.sin(t))*r for t in (i*math.tau/8 for i in range(8))]; loft(m, [R(a), R(b)], mat, [R(a), R(b)])
def gear():
    m = Model(); leg(m, (5.45, 0, -.5), (5.7, 0, -1.68), .075); leg(m, (4.7, 0, -.6), (5.6, 0, -1.2), .04); [wheel(m, 5.7, s*.18, -1.69, .28, .16) for s in (1, -1)]; leg(m, (5.7, -.2, -1.69), (5.7, .2, -1.69), .04)
    for s in (1, -1): m.box((4.9, s*.36-.02, -1.1), (6.1, s*.36+.02, -.55), 'lower')
    for s in (1, -1): leg(m, (-.8, s*.95, -.55), (-.85, s*1.3, -1.3), .09); leg(m, (-.85, s*1.3, -1.3), (-1.5, s*1.42, -1.59), .08); leg(m, (-1.7, s*1.1, -.55), (-1.45, s*1.36, -1.5), .045); wheel(m, -1.5, s*1.6, -1.59, .38, .27); m.box((-1.9, s*1.62-.02, -1.05), (-.5, s*1.62+.02, -.5), 'lower')
    return m
def store(l, r, mat, nose, fins, tail=.7, nmat=None, band=None):
    """A round body `l` long with a pointed front `nose` long and sets of four fins (x of the front, chord, span)."""
    m = Model(); R = lambda x, q: oval(x, 0, 0, q, q, q, 10, 2); h = l/2; loft(m, [R(h, r*.12), R(h-nose*.45, r*.62), R(h-nose, r)], nmat or mat, [R(h, r*.12)]); loft(m, [R(h-nose, r), R(-h+l*.12, r), R(-h, r*tail)], mat, [R(-h, r*tail)])
    if band: loft(m, [R(h-nose-.02, r+.012), R(h-nose-.1, r+.012)], band)
    for x, c, s in fins:
        for a in range(4): t = math.pi/4+a*math.pi/2; y, z = math.cos(t), math.sin(t); m.poly([(x, y*r*.9, z*r*.9), (x-c*.6, y*s, z*s), (x-c, y*s, z*s), (x-c, y*r*.9, z*r*.9)], mat)
    return m
def tube(st, mat):
    m = Model(); loft(m, [oval(x, 0, 0, r, r, r, 12, 2) for x, r in st], mat, [oval(x, 0, 0, r, r, r, 12, 2) for x, r in (st[0], st[-1])]); return m
def pylon():
    m = Model(); a = [(1.0, 0), (.7, .5), (-1.1, .5), (-.9, 0)]; [m.poly([(x, y, z) for x, z in a], 'lower') for y in (.05, -.05)]; [m.poly([(p[0], .05, p[1]), (q[0], .05, q[1]), (q[0], -.05, q[1]), (p[0], -.05, p[1])], 'lower') for p, q in zip(a, a[1:]+a[:1])]; return m
def pod():
    m = tube([(1.1, .19), (.95, .22), (-.9, .22), (-1.1, .15)], 'store'); loft(m, [oval(.5, 0, 0, .225, .225, .225, 12, 2), oval(.42, 0, 0, .225, .225, .225, 12, 2)], 'gold2')
    for r, n in ((0, 1), (.075, 6), (.145, 12)):
        for i in range(n): a = i*math.tau/max(n, 1); y, z = r*math.cos(a), r*math.sin(a); m.poly([(1.11, y+.028, z), (1.11, y, z+.028), (1.11, y-.028, z), (1.11, y, z-.028)], 'hole')
    return m
def brake():
    m = Model(); a, b = np.array([-2.6, 0, .72]), np.array([-4.0, 0, 1.75]); n = np.array([.06, 0, .08]); q = lambda t, y, k=0: a+(b-a)*t+np.array([0, y, 0])+n*k; m.poly([q(0, -.42, 1), q(1, -.42, 1), q(1, .42, 1), q(0, .42, 1)], 'upper'); m.poly([q(0, -.42), q(1, -.42), q(1, .42), q(0, .42)], 'store')
    for y in (-.42, .42): m.poly([q(0, y), q(1, y), q(1, y, 1), q(0, y, 1)], 'seam')
    m.poly([q(1, -.42), q(1, .42), q(1, .42, 1), q(1, -.42, 1)], 'seam'); leg(m, (-3.6, 0, .6), q(.6, 0), .06); return m
MODELS = dict(f18=f18, gear=gear, pylon=pylon, flame=lambda: tube([(-7.3, .33), (-8.2, .37), (-9.3, .24), (-10.4, .04)], 'burn'), core=lambda: tube([(-7.3, .36), (-8.2, .39), (-8.7, .06)], 'core'),
    s1=lambda: store(2.9, .075, 'store', .3, [(1.15, .3, .28), (-.85, .6, .32)], nmat='tyre'), s2=lambda: store(3.65, .1, 'store', .7, [(.2, .4, .27), (-1.45, .35, .3)], nmat='lower'), s3=lambda: store(2.2, .16, 'bomb', .8, [(-.65, .45, .27)], .45, band='gold2'), s4=lambda: store(3.2, .15, 'bomb', .6, [(1.25, .25, .27), (-.85, .7, .42)], .7, nmat='lower', band='gold2'),
    s5=lambda: store(3.85, .18, 'store', .5, [(.4, .8, .42), (-1.6, .3, .36)], nmat='lower'), s6=lambda: store(2.5, .16, 'store', .35, [(.1, 1.2, .36)], nmat='canopy'), s7=lambda: store(4.1, .13, 'store', .75, [(.45, .7, .52), (-1.65, .4, .3)], nmat='lower'), s8=lambda: store(5.0, .38, 'lower', 1.4, [(-1.9, .5, .5)], .25, band='seam'), s9=pod, s10=lambda: store(2.3, .17, 'store', .5, [(-.7, .4, .36)], .6, nmat='lower', band='gold2'), brake=brake)

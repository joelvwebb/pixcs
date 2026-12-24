"""Aircraft from real dimensions. Input is metres, nose along +x; `u` metres make one model unit."""
import math
import numpy as np
from render import Model, ramp, add_ramps, VIEW
add_ramps(gull=ramp('2b3348', '6d7a88', 'a9b3b4', 'e3e6dc'), belly=ramp('5d6580', 'a7b0ba', 'dcdfda', 'fbf9ee'), ghost=ramp('222c40', '51627a', '8496a5', 'bccad0'),
          silver=ramp('30323f', '6f7681', 'b3b8b6', 'f1efe0'), camo=ramp('1d2622', '3f5138', '6e7d4c', 'a9ad74'), tan=ramp('4a3430', '8a694c', 'bf9e6c', 'e8d29c'), brown=ramp('2a1c1c', '573d2e', '86643f', 'b7935f'),
          canopy=ramp('10182c', '23405a', '4f8196', 'b9e0dc'), black=ramp('0d0f1a', '1c1f2c', '34394a', '5a6172'), gold2=ramp('5a3a1c', 'a8772a', 'e2b844', 'fae58e'), scarlet=ramp('3c1020', '86202a', 'c83a30', 'ee7a50'), royal=ramp('141c44', '24408a', '4274c0', '8ab4dc'),
          nozzle=ramp('17141c', '3a3338', '675a56', '9a8a7c'), asphalt=ramp('1b1e2a', '30353f', '4a5058', '6e747a'))
def turned(model, head, bank=0, pitch=0):
    """Rolled right-wing-down by `bank`, nose up by `pitch`, then turned to `head` degrees from +x towards +y."""
    h, b, p = (math.radians(a) for a in (head, bank, pitch))
    R = np.array([[1, 0, 0], [0, math.cos(b), -math.sin(b)], [0, math.sin(b), math.cos(b)]]); P = np.array([[math.cos(p), 0, math.sin(p)], [0, 1, 0], [-math.sin(p), 0, math.cos(p)]]); H = np.array([[math.cos(h), math.sin(h), 0], [-math.sin(h), math.cos(h), 0], [0, 0, 1]])
    M = R @ P @ H; m = Model()
    for q in model.p:
        if q[0] == 'p': n = q[2] @ M; m.p.append(('p', q[1] @ M, -n if n @ VIEW.v < 0 else n, q[3], q[4], q[5] @ M, q[6] @ M))
        elif q[0] == 's': m.p.append(('s', q[1] @ M, *q[2:]))
        else: m.p.append(('c', q[1] @ M, q[2] @ M, *q[3:]))
    return m
class Jet:
    def __init__(s, u, top, low=None, at=(0, 0, 0)): s.m = Model(); s.u = u; s.top = top; s.low = low or top; s.at = at
    def q(s, x, y, z=0): return ((x)/s.u+s.at[0], y/s.u+s.at[1], z/s.u+s.at[2])
    def body(s, st, y=0, mat=None):
        """Stations (x, radius, z) from tail to nose; a light belly slung a little lower."""
        N = 12; ring = [(math.cos((i+.5)*math.tau/N), math.sin((i+.5)*math.tau/N)) for i in range(N)]
        for (a, ra, za), (b, rb, zb) in zip(st, st[1:]):
            for i in range(N):
                (c0, s0), (c1, s1) = ring[i], ring[(i+1) % N]; low = s.low != s.top and not mat and s0+s1 < -.3
                s.m.poly([s.q(a, y+c0*ra, za+s0*ra), s.q(b, y+c0*rb, zb+s0*rb), s.q(b, y+c1*rb, zb+s1*rb), s.q(a, y+c1*ra, za+s1*ra)], s.low if low else mat or s.top)
        for (x, r, z) in (st[0], st[-1]): s.m.poly([s.q(x, y+c*r, z+e*r) for c, e in ring], mat or s.top)
        return s
    def wing(s, y0, y1, lr, tr, lt, tt, z=0, dz=0, mat=None, th=.16):
        """Both sides: leading and trailing edge x at root and at tip."""
        for k in (1, -1):
            p = [s.q(lr, k*y0, z), s.q(lt, k*y1, z+dz), s.q(tt, k*y1, z+dz), s.q(tr, k*y0, z)]; s.m.poly(p, mat or s.top)
            s.m.poly([(a, b, c-th/s.u) for a, b, c in p], s.low if s.low != s.top else mat or s.top)
            s.m.rod(p[0], p[1], .05, mat or s.top)
        return s
    def fin(s, x0, x1, t0, t1, z, h, y=0, cant=0, mat=None, tip=None):
        for k in ((1, -1) if y else (1,)):
            f = lambda x, e: s.q(x, k*(y+cant*e), z+h*e); s.m.poly([f(x0, 0), f(t0, 1), f(t1, 1), f(x1, 0)], mat or s.top)
            if tip: a = lambda e: x0+(t0-x0)*e; b = lambda e: x1+(t1-x1)*e; o = .06; s.m.poly([(p[0], p[1]+d, p[2]) for d in (o/s.u*8,) for p in (f(a(.62), .62), f(t0, 1), f(t1, 1), f(b(.62), .62))], tip); s.m.poly([(p[0]+.03, p[1]-.03, p[2]) for p in (f(a(.62), .62), f(t0, 1), f(t1, 1), f(b(.62), .62))], tip)
        return s
    def box(s, a, b, mat=None): s.m.box(s.q(*a), s.q(*b), mat or s.top); return s
    def can(s, x, l, z, r=.42):
        n = max(1, int(l/.5))
        for i in range(n+1): f = i/n; s.m.ball(s.q(x-l*f, 0, z+.12*math.sin(f*3.1)), r*(.8+.2*math.sin(f*3.1))/s.u, 'canopy')
        return s
    def jetpipe(s, x, r, z=0, y=0):
        for k in ((1, -1) if y else (1,)): s.m.rod(s.q(x, k*y, z), s.q(x-.5, k*y, z), r/s.u, 'nozzle')
        return s
    def tube(s, x0, x1, y, z, r, mat, both=True):
        for k in ((1, -1) if both and y else (1,)): s.m.rod(s.q(x0, k*y, z), s.q(x1, k*y, z), max(r/s.u, .055), mat)
        return s
def mig29(u, c=('tan', 'gull')):
    j = Jet(u, *c); j.body([(-1, .5, .4), (3, .75, .3), (5.8, .6, .1), (8, .2, 0), (8.6, .06, 0)]).box((-6, -1.2, .05), (0, 1.2, .5))
    for k in (1, -1): j.body([(-6.4, .55, -.1), (2, .6, -.2)], k*1.05, c[0]); j.tube(2.2, 2.4, k*1.05, -.2, .42, 'black', False)
    return j.wing(.6, 1.8, 5, -3, 1.2, -3, .4).wing(1.7, 5.7, 1.2, -3.4, -2.6, -4, .4).fin(-2.6, -6.4, -5.8, -7.4, .4, 2.5, 1.7, .2, tip=None).wing(1.4, 3.9, -4.8, -7.2, -7, -8.2, .1).can(4.9, 1.5, .95).jetpipe(-6.4, .5, -.1, 1.05).m

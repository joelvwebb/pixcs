"""The F-104 Starfighter of Taiwan's air force: outside model and cockpit. Metres, nose along +x, +y is the right wing."""
import math
import numpy as np
from PIL import Image, ImageDraw
from render import Model, ramp, add_ramps
from f18 import oval, loft, Surf, wheel, leg, tube, flat
from pit import *
add_ramps(silver=ramp('39424c', '7d8991', 'b3bbbd', 'e6e9e3'), belly=ramp('333b45', '727d86', 'a3acb0', 'd2d6d2'), rocblue=flat('24408c'), rocwhite=flat('f1f0e6'), bare=ramp('2a2524', '5f5650', '948a7e', 'c9beaa'))
def sun(m, p, u, v, r):
    """The national marking: a white sun with twelve rays on a blue disc, on both sides of a flat place."""
    p, u, v = (np.array(q, float) for q in (p, u, v)); n = np.cross(u, v); n /= np.linalg.norm(n); q = lambda a, d, h: p+(u*math.cos(a)+v*math.sin(a))*d*r+n*h; t = math.tau
    for h in (.014, -.014):
        m.poly([q(i*t/16, 1, h) for i in range(16)], 'rocblue'); m.poly([q(i*t/12, .46, h*2) for i in range(12)], 'rocwhite')
        for i in range(12): m.poly([q(i*t/12-.16, .52, h*2), q(i*t/12, .9, h*2), q(i*t/12+.16, .52, h*2)], 'rocwhite')
def f104():
    m = Model()
    B = [(8.2, -.12, .05, .05, .05), (7.6, -.1, .19, .19, .19), (6.9, -.06, .32, .33, .33), (6.1, 0, .43, .46, .45), (5.2, .03, .5, .56, .53), (4.0, .05, .54, .62, .58), (2.6, .05, .56, .66, .6), (.5, .03, .62, .66, .64), (-2.0, .03, .64, .66, .64), (-4.2, .05, .62, .64, .62), (-5.8, .08, .56, .57, .56), (-6.9, .1, .49, .49, .49)]
    size = lambda x: [float(np.interp(-x, [-b[0] for b in B], [b[i] for b in B])) for i in range(1, 5)]
    ring = lambda x, g=0: (lambda z, w, u, d: oval(x, 0, z, w+g, u+g, d+g, 20, 2.05))(*size(x)); skin = lambda i, n: 'silver' if i < n/2-.5 else 'belly'
    loft(m, [oval(9.5, 0, -.13, .012, .012, .012, 20), ring(8.2)], 'seam'); loft(m, [ring(b[0]) for b in B[:3]]+[ring(6.55)], 'radome'); loft(m, [ring(6.55)]+[ring(b[0]) for b in B[3:]], skin)
    for x in (6.55, 3.1, 1.2, -1.0, -3.2, -5.2): loft(m, [ring(x+.025, .012), ring(x-.025, .012)], 'seam')
    m.poly([(6.42, -.02, .44), (4.95, -.2, .575), (4.95, .2, .575)], 'tyre')                                                           # black paint against glare
    # canopy
    C = [(5.05, .08, .6), (4.6, .3, .86), (4.05, .37, 1.02), (3.4, .37, 1.06), (2.8, .33, .99), (2.2, .2, .82)]
    arc = lambda x, w, t, g=0: [(x, -math.cos(a)*(w+g), .5+math.sin(a)**.8*(t+g-.5)) for a in (math.pi*i/9 for i in range(10))]
    def shell(rs, mat):
        for a, b in zip(rs, rs[1:]):
            for i in range(9): m.poly([a[i], b[i], b[i+1], a[i+1]], mat)
    shell([arc(*c) for c in C], 'canopy'); cw = lambda x: [float(np.interp(-x, [-c[0] for c in C], [c[i] for c in C])) for i in (1, 2)]
    for a, b in ((4.68, 4.58), (2.85, 2.72)): shell([arc(a, *cw(a), .018), arc(b, *cw(b), .018)], 'seam')
    shell([arc(2.8, .33, .97), arc(1.5, .3, .84), arc(-1, .26, .78), arc(-3.4, .2, .72)], 'silver')
    # tailpipe
    loft(m, [oval(-6.9, 0, .1, .49, .49, .49, 16, 2), oval(-7.45, 0, .1, .43, .43, .43, 16, 2)], lambda i, n: 'bare' if i % 2 else 'soot'); loft(m, [oval(-7.45, 0, .1, .43, .43, .43, 16, 2), oval(-6.8, 0, .1, .34, .34, .34, 16, 2)], 'hole', [oval(-6.8, 0, .1, .34, .34, .34, 12, 2)])
    for k in (1, -1):
        # intakes with their half cones
        T = [(2.55, .72, .02, .25, .5), (1.6, .74, .02, .27, .53), (.2, .72, .02, .26, .53), (-1.6, .64, .02, .2, .46), (-3.4, .52, .02, .12, .32)]; tr = lambda t, g=0: oval(t[0], k*t[1], t[2], t[3]+g, t[4]+g, t[4]+g, 16, 2.3)
        loft(m, [tr(t) for t in T], skin); lip = tr(T[0]); loft(m, [lip, tr((2.5, .72, .02, .21, .45))], 'seam'); loft(m, [tr((2.5, .72, .02, .21, .45)), tr((1.9, .72, .02, .19, .41))], 'hole', [tr((1.9, .72, .02, .19, .41))]); loft(m, [oval(3.1, k*.58, .02, .01, .02, .02, 12, 2), oval(1.95, k*.6, .02, .2, .3, .3, 12, 2)], 'belly')
        # the famous wing: short, thin and drooping
        w = Surf((.55, k*.62, .02), (-3.3, k*.62, .02), (-.95, k*3.32, -.46), (-2.75, k*3.32, -.46), (0, 0, 1), (.15, .06)); w.skin(m, 'silver', 'belly')
        w.patch(m, .04, .97, .13, .145, 'seam'); w.patch(m, .04, .55, .74, .755, 'seam'); w.patch(m, .6, .97, .74, .755, 'seam'); w.patch(m, .55, .56, .74, .99, 'seam')
        c = w.at(.55, .45, 1, .03) if k else 0; sun(m, c, (1, 0, 0), (0, .985, -.17*k), .5)
        # tailplane on top of the fin
        t = Surf((-6.25, k*.02, 2.86), (-7.95, k*.02, 2.86), (-6.95, k*1.8, 2.86), (-7.85, k*1.8, 2.86), (0, 0, 1), (.11, .05)); t.skin(m, 'silver', 'belly'); sun(m, (1.0, k*1.005, .02), (1, 0, 0), (0, 0, 1), .36)
        for x in (4.2, 3.9, 3.6): m.box((x, k*.55-.012, -.18), (x+.2, k*.55+.012, .0), 'mark')                                         # number, too small to read
    v = Surf((-3.7, 0, .62), (-7.0, 0, .6), (-6.05, 0, 2.86), (-7.6, 0, 2.86), (0, 1, 0), (.15, .08)); v.skin(m, 'silver', 'silver'); v.patch(m, .06, .72, .74, .755, 'seam', lift=.02); v.patch(m, .06, .072, .74, .99, 'seam', lift=.02)
    for i in range(6): v.patch(m, .72+i*.035, .72+(i+1)*.035, .04, .97, 'rocwhite' if i % 2 else 'rocblue', lift=.02)                       # striped rudder flash
    loft(m, [oval(-5.95, 0, 2.86, .03, .03, .03, 10, 2), oval(-6.5, 0, 2.87, .09, .1, .09, 10, 2), oval(-7.9, 0, 2.87, .03, .04, .04, 10, 2)], 'silver'); f = Surf((-4.2, 0, -.5), (-5.9, 0, -.45), (-4.8, 0, -.95), (-5.7, 0, -.95), (0, 1, 0), (.06, .04)); f.skin(m, 'belly', 'belly')
    return m
def gear():
    m = Model(); leg(m, (4.4, 0, -.45), (4.5, 0, -1.7), .06); wheel(m, 4.5, 0, -1.69, .28, .16); m.box((4.1, .3, -.95), (4.9, .33, -.5), 'belly')
    for s in (1, -1): leg(m, (.1, s*.4, -.5), (-.3, s*1.25, -1.5), .075); leg(m, (.7, s*.4, -.5), (-.2, s*1.2, -1.4), .04); wheel(m, -.3, s*1.38, -1.62, .35, .2); m.box((-.8, s*.62-.02, -1.0), (.5, s*.62+.02, -.5), 'belly')
    return m
def tank():
    """The long tank at the tip of its wing: a pencil that reaches far ahead, with small fins at its tail."""
    m = Model(); c = lambda x, r: oval(x, 0, 0, r, r, r, 14, 2); loft(m, [c(3.05, .015), c(2.6, .10), c(1.9, .19), c(1.0, .25), c(-.9, .25), c(-1.9, .17), c(-2.6, .06), c(-2.75, .02)], 'gull'); [loft(m, [c(x+.02, .256), c(x-.02, .256)], 'seam') for x in (.8, -.7)]
    for s in (1, -1): Surf((-1.7, s*.16, 0), (-2.45, s*.08, 0), (-2.25, s*.62, 0), (-2.65, s*.62, 0), (0, 0, 1), (.03, .02)).skin(m, 'gull', 'gull'); Surf((-1.8, 0, s*.15), (-2.45, 0, s*.08), (-2.3, 0, s*.42), (-2.6, 0, s*.42), (0, 1, 0), (.03, .02)).skin(m, 'gull', 'gull')
    return m
MODELS = dict(f104=f104, gear104=gear, s8t=tank)

# ---- the cockpit: a plain grey panel of round dials about a radar tube, seen through a flat windscreen
DIALS = ((262, 246, 17), (378, 246, 17), (320, 243, 20), (262, 286, 15), (378, 286, 15), (222, 242, 13), (222, 274, 13), (418, 242, 13), (418, 274, 13)); TUBE = (320, 312, 37)
GREY = ramp('23262b', '43484c', '6d7270', 'a5a79c')
def draw(c):
    """After the real panel: light grey, two rows of small dials under a wide arched hood, and the orange radar tube low in the middle."""
    p = c.p; ax = np.abs(sx-320); hoop(p, 366, 290, 14, GREY, 2.6); sides(p, GREY, ('THROTTLE', 'TRIM', 'UHF', 'IFF', 'FLAPS', 'FUEL', 'OXYGEN', 'CIRCUITS', 'LIGHTS', 'TACAN', 'PITOT', 'AIR COND', 'APC', 'CANOPY'))
    q = lambda a, h, n: (ax/a)**n+(np.maximum(218-sy, 0)/h)**n                    # the windscreen: one arched frame round the front glass, and two bars out to the bow
    k = (q(133, 184, 2.7) < 1) & (q(116, 167, 2.7) > 1) & (sy < 226); p.zone(k*1., BLACK, 3.4+(ax-118)*.05); p.zone((k & (q(118, 169, 2.7) < 1))*1., GREY, 4.6); p.zone(((ax < 9-sy*.02) & (sy < 40))*1., BLACK, 3.4)
    for s in (-1, 1):
        for i in range(5): p.screw(320+s*124.5, 206-i*13, 1.3)
    e = np.clip(ax/212, 0, 1); top = 204.5+e**2.3*49; k = (sy > top) & (ax < 212) & (sy < top+26); p.zone(k*1., BLACK, 3.6-(sy-top)*.12); p.zone((k & (sy < top+1.4))*1., PANEL, 4.4)
    k = (sy > top+5.5) & (sy < 288) & (ax < 204-np.maximum(sy-262, 0)*.55); p.zone(k*1., GREY, 5.0-(sy-top)*.004-np.clip(12-(sy-top), 0, 9)*.34); p.zone((k & (sy > 286.6))*1., GREY, 7)
    p.poly([(126, 289), (514, 289), (518, 372), (122, 372)], GREY, 4.1); p.zone(((np.abs(sy-288.6) < .8) & (ax < 196))*1., BLACK, .8)
    G, Y, R = (72, 160, 120), (214, 170, 60), (200, 64, 48)
    p.dial(272, 231, 15, range(9), 4, 'KNOTS', [(.82, .97, R)]); p.dial(272, 265, 15, range(10), 4, 'ALT', whole=True); p.dial(236, 238, 12, (12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11), 1, whole=True); p.dial(236, 267, 12, (6, 4, 2, 0, 2, 4, 6), 3, 'CLIMB'); p.dial(204, 250, 10.5, ('L', '', 'R'), 1, 'TURN')
    p.dial(306.5, 225, 8.4, range(5), 1, 'TEMP', [(.1, .8, G), (.8, 1, Y)], square=False); p.dial(333.5, 225, 8.4, (-2, 0, 2, 4, 6, 8), 1, 'G', [(.9, 1, R)], square=False); p.box(297.5, 239.5, 45, 45, BLACK, 3.6, r=2.5, drop=1.6); [p.knob(320+a*18.6, 262+b*18.8, 2.4, a+b) for a in (-1, 1) for b in (-1, 1)]
    p.disc(320, 262, 20, PANEL, 2.6, -1.8); p.disc(320, 262, 19, BLACK, .8, -.4)
    for x, y in ((368, 231), (368, 265)): p.box(x-17.6, y-17.6, 35.2, 35.2, BLACK, 3.4, r=2.5, drop=1.4); p.disc(x, y, 16, PANEL, 2.6, -1.8); p.disc(x, y, 15, BLACK, .4); [p.screw(x+a*15.4, y+b*15.4, 1) for a in (-1, 1) for b in (-1, 1)]
    p.dial(405, 232, 9.6, (0, 2, 4, 6, 8, 10), 1, 'RPM', [(.85, 1, Y)], square=False); p.dial(405, 255, 9.6, (0, 2, 4, 6, 8, 10), 1, 'EGT', [(.3, .85, G), (.92, 1, R)], square=False); p.dial(405, 277, 9.2, (0, 2, 4, 6, 8, 10), 1, 'NOZZLE', square=False)
    p.dial(430, 243, 9.6, (0, 25, 50, 75, 100), 1, 'OIL', [(.3, .8, G), (0, .15, R)], square=False); p.dial(430, 268, 9.6, (0, 3, 6, 9, 12), 1, 'FLOW', [(.1, .7, G)], square=False); p.dial(457, 255, 11.5, (0, '', 2, '', 4), 4, 'FUEL', [(0, .16, R), (.16, .3, Y)], square=False)
    p.box(451, 235, 14, 5.4, RED, 1.6, r=.7, drop=.7); p.text('FIRE', 458, 236.4, (240, 150, 120)); p.box(164, 239-1, 14, 5.4, RED, 1.6, r=.7, drop=.7); p.text('FIRE', 171, 239.4, (240, 150, 120)); p.dial(176, 263, 9, (2, 4, 6, 8), 5, 'UHF', whole=True, square=True)
    for s in (-1, 1): [p.box(320+s*(163+i*4)-2.4, 262+i*11, 4.8, 8, GREY, 5.6, r=1.4, drop=.9) for i in range(2)]; [p.screw(320+s*a, b, 1.3) for a, b in ((192, 262), (60, 284), (172, 284), (130, 284), (188, 294), (189, 352))]
    p.box(279, 288, 82, 74, BLACK, 2.5, r=5, drop=2); p.box(304, 285.4, 32, 5.6, PANEL, 2.4, r=1, drop=.6); p.disc(320, 326, 36, BLACK, 3.6, 1.2); p.disc(320, 326, 34, BLACK, 1.6, -.8); w = p.win(285, 291, 355, 361); d = np.hypot(sx[w]-320, sy[w]-326); p.lay(w, (32.6-d)*S, np.array([176, 62, 30])*(1-np.clip(d/32.6, 0, 1)**2*.34)[..., None]+speck[w][..., None]*10); p.lay(w, ((np.hypot(sx[w]-309, sy[w]-309) < 13) & (d < 31))*.10, (255, 220, 190))
    for a, b, t in ((284.5, 294, .4), (355.5, 294, -.8), (284.5, 356, 2), (355.5, 356, .9)): p.knob(a, b, 3, t, PALE)
    p.box(129, 291.5, 147, 66, BLACK, 3, r=3, drop=1.6)                                     # armament and switches
    c.flips('F6 V Z X - T C F O ; N K J L . F2 F1'.split(), 131, 293.4, 4, 36, 12.2, frame=False); c.key(',', 0, 0, 0, 0)
    p.box(203, 343.9, 71, 11.8, RED, 2.4, r=1.5, drop=.8); p.text('DROP ALL', 238.5, 348, (250, 226, 200)); c.key('Backspace', 203, 343.9, 71, 11.8); [p.poly([(205+i*4, 345), (207+i*4, 345), (205+i*4, 354.6), (203.4+i*4, 354.6)], YELLOW, 4.6) for i in range(3)]; [p.poly([(262+i*4, 345), (264+i*4, 345), (262+i*4, 354.6), (260.4+i*4, 354.6)], YELLOW, 4.6) for i in range(3)]
    c.arms(366, 300, 4, 60, 9, 'ARMAMENT'); c.turn('9', 446, 312, 6, ('1', '2', 'ALL'), 'BOMBS'); c.drum('rounds', 484, 296, 3, 'ROUNDS'); c.stations(464, 312, 5, 42); c.lamps(('LOCK', 'RANGE', 'FUEL', 'HIT', 'GEAR', 'BURN', 'BRAKE'), 366, 344, 7, 19.4, 8.4)
    c.fixed(GREY, 3.4)
    p.disc(548, 284, 15, GREY, 5.4, .8, 2); p.dial(548, 284, 9.6, (0, 5, 10), 4, 'CABIN', square=False); p.box(196, 205, 22, 15, BLACK, 3.2, r=2, drop=1); p.box(198.5, 208, 17, 9, BLACK, .3)
    glass(p, [(262, 58), (378, 58), (402, 82), (406, 212), (234, 212), (238, 82)], (26, 40, 38, .22))
    # what moves
    D = lambda k, x, y, r, a, b: c.note('dial', x, y, r=r, s=k, lo=a, hi=b)
    D('kt', 272, 231, 15, 0, 8); c.note('height', 272, 265, r=15, s='ft'); c.note('clock', 236, 238, r=12); D('kfpm', 236, 267, 12, -6, 6); D('slip', 204, 250, 10.5, -1, 1); D('temp', 306.5, 225, 8.4, 0, 4); D('g', 333.5, 225, 8.4, -2, 8)
    D('rpm', 405, 232, 9.6, 0, 100); D('egt', 405, 255, 9.6, 0, 10); D('noz', 405, 277, 9.2, 0, 100); D('oil', 430, 243, 9.6, 0, 100); D('ff', 430, 268, 9.6, 0, 80); D('lb', 457, 255, 11.5, 0, 6)
    c.note('ball', 368, 231, r=14); c.bars(368, 231, 14); c.strobe(368, 265, 14); c.note('rose', 320, 262, r=1.); c.key('Y', 302, 244, 36, 36); c.note('tube', 320, 326, r=32, s='amber'); c.key('click', 287, 293, 66, 66); c.note('head', 207, 210.5); c.note('fire', 164, 238, w=14, h=5.4); c.note('fire', 451, 235, w=14, h=5.4); c.quad(148, 251, 32); c.drum('nm', 342, 279, 3)

"""Supplies: what runs on rails, the track under it, and ammunition stacked in the open. Metres, x forward; an engine carries its tender behind it."""
import math
from render import Model, add_ramps, ramp
from ground import cyl, prism, rect
add_ramps(locoblack=ramp('0c0e14', '1f232b', '3a4049', '737a80'), locogreen=ramp('0f1f1a', '1f4030', '376b48', '7fa777'), boxred=ramp('2a1418', '56281f', '844331', 'b8785a'), wheelred=ramp('3a0f14', '7a1f22', 'a83a30', 'd87a5a'), ballast=ramp('37343a', '5f5a58', '88817a', 'b3aa9c'), steel=ramp('2a2c33', '555a60', '868c90', 'c8cdcc'), sleeper=ramp('1d1618', '3c2d28', '5c463a', '8a705a'))
def wheels(m, xs, r, mat): [cyl(m, (x, s*.66, r+.25), (x, s*.82, r+.25), r, mat, n=12) for x in xs for s in (1, -1)]
def loco(M='locoblack', W='wheelred', big=True):
    """A goods engine: boiler, cab, five coupled wheels a side with their rod, and a tender full of coal."""
    m = Model(); n = 5 if big else 3; r = .7 if big else .9; xs = [2.0+i*(1.6 if big else 2.2) for i in range(n)]; end = xs[-1]+2.6; wheels(m, xs, r, W); wheels(m, [end-.7], .45, W); [m.box((xs[0], min(s*.84, s*.92), r+.15), (xs[-1], max(s*.84, s*.92), r+.35), 'steel') for s in (1, -1)]
    m.box((.2, -1.3, 1.55), (end+.4, 1.3, 1.72), M); cyl(m, (1.6, 0, 2.75), (end-.2, 0, 2.75), .92, M, 'panel', 14); cyl(m, (end-.2, 0, 2.75), (end-.05, 0, 2.75), .7, 'steel', n=12); cyl(m, (end-1, 0, 3.5), (end-1, 0, 4.25), .3, M, n=9, r2=.34); [cyl(m, (x, 0, 3.5), (x, 0, 4.0), .34, M, n=9, r2=.28) for x in (end-3.4, end-5.2)]
    m.box((-.6, -1.4, 1.6), (1.8, 1.4, 3.3), M, 'panel'); [m.box((-.1, min(s*1.4, s*1.43), 2.5), (1.3, max(s*1.4, s*1.43), 3.2), 'glass') for s in (1, -1)]; prism(m, rect(-1, 1.95, 1.5), rect(-1, 1.95, .7), 3.3, 3.85, M); [cyl(m, (end-2.4, s*1.05, 1.0), (end-.7, s*1.05, 1.0), .36, M, n=9) for s in (1, -1)]
    if big: [m.box((end-1.8, min(s*1.25, s*1.3), 1.9), (end+.2, max(s*1.25, s*1.3), 3.5), M) for s in (1, -1)]
    m.box((end+.4, -1.35, .75), (end+.55, 1.35, 1.2), W); wheels(m, (-2, -3.6, -5.2), .5, W); m.box((-6.2, -1.35, 1.1), (-1, 1.35, 2.9), M, 'panel'); prism(m, rect(-6, -1.6, 1.15), rect(-5.3, -2.2, .5), 2.9, 3.45, 'cowlblack', 'bags'); return m
def under(m, l): wheels(m, (-l+1.5, l-1.5), .5, 'cowlblack'); m.box((-l, -1.25, .95), (l, 1.25, 1.2), 'cowlblack'); [m.box((min(s*l, s*(l+.6)), -.1, .95), (max(s*l, s*(l+.6)), .1, 1.15), 'cowlblack') for s in (1, -1)]; return m
def boxcar():
    m = under(Model(), 5.6); m.box((-5.5, -1.4, 1.2), (5.5, 1.4, 3.4), 'boxred', 'board'); [m.box((-1.1, min(s*1.4, s*1.46), 1.25), (1.1, max(s*1.4, s*1.46), 3.3), 'sleeper', 'board') for s in (1, -1)]; prism(m, rect(-5.65, 5.65, 1.5), rect(-5.65, 5.65, .6), 3.4, 3.9, 'grauer', 'panel'); return m
def tankcar():
    m = under(Model(), 5.2); cyl(m, (-4.7, 0, 2.45), (4.7, 0, 2.45), 1.2, 'grauer', 'panel', 14); cyl(m, (0, 0, 3.6), (0, 0, 4.0), .4, 'grauer', n=9); [m.box((x-.15, -1.22, 1.2), (x+.15, 1.22, 2.0), 'cowlblack') for x in (-3.2, 3.2)]; m.box((-4.2, -.3, 3.66), (4.2, .3, 3.74), 'sleeper', 'board'); return m
def flakcar():
    """A flat wagon with a four-barrelled gun behind sandbags."""
    m = under(Model(), 5.2); m.box((-5.1, -1.4, 1.2), (5.1, 1.4, 1.35), 'sleeper', 'board'); [m.box((-5, min(s*1.1, s*1.4), 1.35), (5, max(s*1.1, s*1.4), 1.95), 'thatchgold', 'bags') for s in (1, -1)]; cyl(m, (0, 0, 1.35), (0, 0, 2.0), .7, 'grauer', n=10); m.poly([(.6, -1.05, 1.9), (.6, 1.05, 1.9), (.3, 1.05, 3.1), (.3, -1.05, 3.1)], 'grauer', 'panel'); [cyl(m, (0, y, z), (2.3, y, z+1.25), .06, 'cowlblack', n=5) for y in (-.45, .45) for z in (2.2, 2.55)]; m.box((-4.6, -.7, 1.35), (-3.2, .7, 2.1), 'oakbeam', 'board'); return m
def rail():
    """Forty metres of single track on its ballast, sunk a little so that it follows the ground."""
    m = Model(); prism(m, rect(-20.2, 20.2, 2.6), rect(-20.2, 20.2, 1.6), -1.2, .12, 'ballast', 'bags'); [m.box((x-.13, -1.25, .1), (x+.13, 1.25, .2), 'sleeper') for x in (-19.5+1.3*i for i in range(31))]; [m.box((-20.2, min(s*.7, s*.78), .18), (20.2, max(s*.7, s*.78), .34), 'steel') for s in (1, -1)]; return m
def ammo():
    """Shell crates in stacks with a net over half of them, behind an earth bank."""
    m = Model(); [m.box((x, y, 0), (x+2.6, y+1.7, h), 'oakbeam', 'board') for x, y, h in ((-6, -4, 1.8), (-2.6, -4, 2.4), (.8, -4, 1.8), (4, -4, 1.2), (-6, -1, 2.4), (.8, -1, 2.4), (4, -1, 1.8), (-2.6, 2, 1.2), (.8, 2, 1.8))]; prism(m, [(-6.6, 1.6), (-3.1, 1.6), (-3.1, 4.6), (-6.6, 4.6)], [(-5.6, 2.4), (-4, 2.4), (-4, 3.8), (-5.6, 3.8)], 0, 2.3, 'olive', 'cloth'); [prism(m, rect(-9, 9, .1) if 0 else [(-9, y-1.8), (9, y-1.8), (9, y+1.8), (-9, y+1.8)], [(-8, y-.4), (8, y-.4), (8, y+.4), (-8, y+.4)], 0, 2.0, 'olive', 'camo') for y in (7.4, -7.4)]; return m
MODELS = dict(loco=loco, engine=lambda: loco('locogreen', 'cowlblack', False), boxcar=boxcar, tankcar=tankcar, flakcar=flakcar, rail=rail, ammo=ammo)

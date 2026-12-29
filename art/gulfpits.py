"""The cockpits of the Gulf War of 1991, after photographs of the real panels on Wikimedia Commons: the A-10A, the F-117A, a Mirage F1, the F-111F and the front seat of a Tornado. For the first Harrier II there was only a description."""
import math
import numpy as np
from pit import *
import pit
from red import stripes, G, Y, R
from cabs import Cab, posts, arch, alarm, f4, NIGHT, CHAR, STEEL, SILVER, GREENISH, CREAM, MID, WEST, ALL
from northpits import f111
from glasspits import tapes, bare, lever, INKY, LEAD, GLASS, GS, ALPHA, SPEED
from period import plate, small, none, GUN, FLY, CARE, GLOW, SLATE
PERC = (0, 20, 40, 60, 80, 100); HOT = (0, 2, 4, 6, 8, 10)
HOG = ramp('1d262c', '3d4c56', '62747f', '96a7ae'); FRENCH = ramp('101214', '24282b', '3a4044', '626a6e')
def tele(c, x, y, w, h, s='tv', rim=5, rp=NIGHT):
    """A television tube: what the eye of a missile or of the aircraft sees."""
    c.glassy(x, y, w, h, rim, False, rp, GLASS); c.note('tv', x, y, w=w, h=h, s=s); c.key('T', x, y, w, h)
def fire(p, xs, y): [p.box(x, y, 17, 6.6, RED, 3, r=1, drop=.6) or p.text('FIRE', x+8.5, y+2, (250, 226, 200)) for x in xs]

def a10(c):
    """A-10A, after a photograph: blue-grey, round dials about two big balls, the warning scope at the top left, the television for the Maverick at the top right with the engines under it."""
    p = c.p; c.shell(HOG, BLACK, 206, 200, WEST, wall=HOG, bow=(262, 268, 11), lum=4); posts(p, BLACK, 116, 30, 134, 210, 6); c.sight((66, 106, 70, .14), 78, 48, 204, NIGHT); p.box(270, 197, 100, 15, NIGHT, 4, r=3, drop=2); c.way(320, 200, 86)
    c.rwr(160, 236, .86); [p.box(182, 220+i*7.4, 12, 5.6, (PANEL, RED, YELLOW)[i % 3], 3.4, r=1, drop=.5) for i in range(5)]; c.lamps(('LAUNCH', 'SHOOT'), 182, 259, 1, 20, 7.4, NIGHT)
    c.dial('kt', 224, 236, 14.6, (0, 1, 2, 3, 4, 5), 'KNOTS', [(.9, 1, R)], 4); c.dial('aoa', 224, 271, 12.4, ALPHA, 'AOA', [(.55, .7, Y), (.7, 1, R)]); c.dial('g', 224, 302, 11.4, (-2, 0, 2, 4, 6, 8), 'G', [(.9, 1, R)], 1); c.clock(252, 302, 10.4)
    c.ball(282, 243, 21); c.rose(289, 296, 1.16); c.dial('slip', 252, 274, 8.6, ('L', '', 'R'), 'TURN', square=False); c.height(336, 238, 15, count=True); c.dial('kfpm', 336, 273, 13, (-6, -4, -2, 0, 2, 4, 6), 'CLIMB', (), 1); c.drum('nm', 336, 300, 3, 'MILES')
    tele(c, 392, 214, 60, 46, 'ir'); [p.knob(462, 218+i*13, 3.6, i*1.1) for i in range(4)]; fire(p, (352, 370), 212)
    [small(c, x, 278+i*22, k, l, t, a, 9.4) for i, (k, l, t, a) in enumerate((('egt', HOT, 'ITT', [(.86, 1, R)]), ('rpm', PERC, 'FAN', [(.95, 1, R)]), ('oil', PERC, 'OIL', [(.3, .8, G)]))) for x in (382, 406)]; [small(c, 430, 278+i*22, k, l, t, a, 9.4) for i, (k, l, t, a) in enumerate((('ff', (0, 20, 40), 'FLOW', ()), ('hyd', (0, 1, 2, 3), 'HYD', [(.4, .9, G)]), ('cabin', (0, 5, 10), 'CABIN', ())))]
    c.dial('lb', 462, 294, 15.6, (0, 2, 4, 6, 8, 10), 'FUEL', [(0, .14, R)], 1); c.lamps(('FUEL', 'HIT', 'GEAR', 'BRAKE'), 446, 318, 2, 20, 7.6, NIGHT)
    c.arms(136, 288, 5, 60, 8.4, 'ARMAMENT'); c.turn('9', 208, 332, 5.4, ('1', '2', 'ALL')); c.drum('rounds', 208, 346, 4, 'ROUNDS'); c.stations(136, 346, 8, 60, ''); c.flips(GUN+['C', 'F', '0', 'O']+FLY+CARE, 232, 328, 9, 15, 9.2, NIGHT); none(c, ','); alarm(c, 394, 342, 48, 15, ('DROP ALL',)); c.quad(494, 268, 44, ('MAX', 'IDLE'))

def f117(c):
    """F-117A, after a photograph and what is written of it: a black board with a peak, one big screen for the infrared eyes in the middle, a smaller one on each side, and next to nothing else."""
    p = c.p; c.shell(INKY, BLACK, 207, 200, WEST, wall=LEAD, bow=(232, 240, 18), lum=4.4); [p.poly([(320+t*22, -40), (320+t*32, -40), (320+t*148, 206), (320+t*132, 206)][::t], BLACK, 4) for t in (-1, 1)]; c.sight((60, 96, 60, .14), 84, 44, 205, NIGHT)
    tele(c, 279, 218, 82, 64, 'ir', 6); c.way(320, 291, 88); c.stores(184, 222, 4); [p.box(188+i*12, 273, 9.6, 7, PANEL, 4, r=1, drop=.6) for i in range(6)]; bare(c, 380, 222, 62, 56, 5); c.rose(411, 250, 1.24)
    c.dial('kt', 151, 234, 13.4, SPEED, 'KNOTS', [(.8, 1, R)]); c.height(151, 266, 13.4, count=True); c.ball(151, 298, 12.6); c.dial('kfpm', 471, 234, 12.6, (-6, 0, 6), 'VSI'); c.dial('aoa', 471, 264, 12, ALPHA, 'AOA', [(.5, 1, R)]); c.clock(471, 293, 11); c.dial('g', 236, 322, 11, (-2, 0, 2, 4, 6), 'G', [(.9, 1, R)], 1)
    c.pads(['F5'], 236, 338, 1, 17, 9.4, NIGHT); c.flips(GUN+['C', 'F', '0', 'O']+FLY+CARE, 256, 310, 8, 15, 9.2, NIGHT); none(c, ','); p.box(174, 288, 46, 24, NIGHT, 3, r=2, drop=1); [p.box(177+i%5*8.4, 290+i//5*7, 7, 5.4, GREENISH if (i*7)%5 else PALE, 3, r=.8, bevel=.4) for i in range(15)]
    tapes(c, 392, 296, 22, (('rpm', 0, 105, 'RPM'), ('egt', 0, 10, 'EGT'), ('lb', 0, 19, 'LB'), ('ff', 0, 60, 'FF'))); c.lamps(('LAUNCH', 'FUEL', 'HIT', 'GEAR'), 394, 329, 4, 17, 8, NIGHT); alarm(c, 140, 326, 44, 20, ('DROP', 'ALL')); c.turn('9', 208, 330, 5.4, ('1', '2', 'ALL')); fire(p, (384, 424), 341); c.quad(480, 312, 36, ('MAX', 'IDLE'))

def miragef1(c):
    """Mirage F1, after a photograph: a black board, the sight on a box of switches, the radar in a deep rubber hood to the right of it and yellow-edged dials on the left."""
    p = c.p; c.shell(FRENCH, BLACK, 205, 198, WEST, wall=SLATE, bow=(250, 266, 12), lum=3.4); arch(p, SLATE, 120, 170, 7, 210); c.sight((60, 100, 66, .15), 62, 56, 196, NIGHT); p.box(262, 192, 116, 21, BLACK, 4, r=3, drop=3); [p.toggle(272+i*11, 203, 1, i % 2 > 0) for i in range(3)]; [p.toggle(346+i*11, 203, 1, i % 3 > 0) for i in range(3)]; c.way(320, 197, 38)
    p.limb(396, 250, 38, 392, 238, 34, BLACK, 3.4, .5); [p.ring(394, 244, 36-i*3, 1, (12, 12, 14)) for i in range(4)]; c.scope(394, 244, 22, GLOW, 'green', 3, NIGHT); c.lamps(('LOCK', 'SHOOT', 'LAUNCH'), 362, 290, 3, 21, 7.6, NIGHT)
    c.dial('kt', 226, 235, 15.4, SPEED, 'KT', [(.88, 1, R)], 4); c.dial('mach', 188, 235, 13.4, (0, .5, 1, 1.5, 2, 2.5), 'MACH', [(.84, 1, R)], 4); p.box(168, 251, 78, 34, YELLOW, 4, r=3, drop=.8); p.box(170, 253, 74, 30, FRENCH, 3.2, r=2); c.dial('rpm', 188, 268, 12.4, PERC, 'T/MN', [(.95, 1, R)], 1, False); c.dial('egt', 224, 268, 12.4, HOT, 'T4', [(.84, 1, R)], 1, False); p.box(200, 254, 12, 6, RED, 3, r=1); p.text('FEU', 206, 255.6, (250, 226, 200))
    c.ball(276, 242, 21); c.rose(284, 294, 1.12); c.height(328, 238, 15, count=True); c.dial('kfpm', 328, 272, 12.6, (-6, -3, 0, 3, 6), 'VARIO'); c.dial('aoa', 246, 298, 11.4, ALPHA, 'INC', [(.6, .75, Y), (.75, 1, R)]); c.dial('g', 188, 298, 11, (-2, 0, 2, 4, 6, 8), 'G', [(.9, 1, R)], 1); c.clock(217, 298, 11); c.dial('ralt', 328, 302, 11.4, (0, 1, 2, 3, 4, 5), 'RADAR')
    c.rwr(456, 238, .74); c.dial('lb', 458, 276, 13, (0, 2, 4, 6, 8, 10), 'CARB', [(0, .14, R)], 1); c.dial('oil', 432, 300, 10.4, PERC, 'HUILE', [(.3, .8, G)]); c.dial('hyd', 460, 304, 10.4, (0, 1, 2, 3), 'HYDR', [(.4, .9, G)])
    c.arms(136, 322, 4, 56, 8.4, 'ARMES'); c.turn('9', 206, 332, 5.4, ('1', '2', 'ALL')); c.drum('rounds', 206, 346, 3, 'OBUS'); c.stations(346, 346, 5, 40, ''); c.flips(GUN+['C', 'F', '0', 'O', 'R', 'I']+FLY+CARE, 230, 321, 7, 15, 9.2, NIGHT); none(c, ','); c.lamps(('FUEL', 'HIT', 'GEAR', 'BURN', 'BRAKE'), 346, 322, 5, 17, 7.6, NIGHT); alarm(c, 442, 324, 44, 22, ('LARGAGE',)); c.quad(502, 292, 44, ('PC', 'PG', 'RAL'))

def av8b91(c):
    """The first Harrier II: a high seat, a wide sight, one screen on the left for the glass eye in the nose, keys between, and round dials on the right."""
    p = c.p; c.shell(CHAR, NIGHT, 210, 200, WEST, bow=(290, 270, 13)); c.sight((50, 104, 66, .14), 92, 48, 208); p.box(262, 210, 116, 62, NIGHT, 4.4, r=3, drop=2.4); c.way(320, 213, 100); c.pads(ALL+['I'], 268, 228, 6, 16.6, 9.6, INKY)
    tele(c, 164, 224, 76, 62); [p.box(a, 230+i*11, 4.2, 6, PANEL, 4.4, r=1, drop=.6) for a in (157, 243) for i in range(5)]
    c.dial('kt', 398, 234, 13.4, SPEED, 'KNOTS', [(.8, 1, R)]); c.height(398, 266, 13.4, count=True); c.dial('kfpm', 398, 298, 12, (-6, 0, 6), 'VVI'); c.ball(434, 238, 17); c.rose(434, 284, 1.); c.dial('aoa', 468, 236, 12, ALPHA, 'AOA', [(.66, 1, R)]); c.dial('g', 468, 266, 11.4, GS[:-1], 'G', [(.92, 1, R)], 1); c.clock(468, 295, 11)
    bare(c, 282, 286, 76, 32, 4); tapes(c, 295, 293, 21, (('rpm', 0, 105, 'RPM'), ('egt', 0, 10, 'JPT'), ('lb', 0, 7.5, 'LB'), ('ff', 0, 60, 'FF')), 18); c.dial('noz', 262, 302, 11.4, PERC, 'NOZZLE'); c.rwr(380, 334, .7)
    c.arms(160, 302, 4, 60, 8.4, 'STORES'); c.turn('9', 236, 330, 5.4, ('1', '2', 'ALL')); c.drum('rounds', 236, 346, 3, 'ROUNDS'); c.stations(262, 330, 6, 48, ''); c.lamps(('SHOOT', 'LAUNCH', 'FUEL', 'HIT', 'GEAR', 'BRAKE'), 262, 340, 6, 14.6, 8, NIGHT); alarm(c, 410, 324, 36, 24, ('DROP', 'ALL')); lever(c, 502, 300); c.quad(464, 316, 34, ('MAX', 'IDLE'))

def f4g(c): f4(c, True)
def f111f(c): f111(c, True)

def tornado1(c):
    """Tornado GR.1, after a photograph: a grey board, the glass, under it the map on film that rolls along with you, the ground-following scope at the left, big ball and compass beside it and a block of small engine dials."""
    p = c.p; c.shell(SILVER, NIGHT, 207, 200, WEST, wall=STEEL, bow=(256, 252, 14)); c.sight((58, 104, 64, .15), 80, 52, 205, NIGHT); c.way(320, 212, 96); p.box(276, 230, 88, 86, NIGHT, 4, r=6, drop=2.4); c.chart(284, 237, 72, 72); [p.knob(280+a*80, 234+b*78, 2.8, a+b) for a in (0, 1) for b in (0, 1)]
    c.scope(160, 238, 17, GLOW, 'green', 4, NIGHT, True); p.text('TERRAIN', 160, 263); c.ball(247, 243, 20); c.rose(247, 294, 1.2); c.dial('kt', 206, 236, 14, SPEED, 'KNOTS', [(.9, 1, R)]); c.height(206, 270, 14, count=True); c.dial('kfpm', 206, 303, 12, (-6, 0, 6), 'VSI'); c.dial('ralt', 160, 284, 13, (0, 1, 2, 3, 4, 5), 'RADAR'); c.dial('sweep', 160, 315, 11.6, (25, 45, 67), 'WING', (), 4)
    stripes(p, 367, 214, 5, 100); [small(c, 384+i*20, 224+k*20, w, l, t, a, 8.6) for k, (w, l, t, a) in enumerate((('rpm', PERC, 'NH', [(.95, 1, R)]), ('egt', HOT, 'TBT', [(.85, 1, R)]), ('noz', (0, 50, 100), 'NOZ', ()))) for i in (0, 1)]; c.dial('lb', 432, 228, 12.6, (0, 4, 8, 12), 'FUEL', [(0, .14, R)], 1); c.dial('aoa', 432, 257, 11.4, ALPHA, 'AOA', [(.62, 1, R)]); c.dial('g', 384, 288, 11.4, GS[:-1], 'G', [(.9, 1, R)], 1); c.clock(410, 289, 11.4); c.rwr(470, 236, .8); c.dial('hyd', 436, 288, 11, (0, 1, 2, 3), 'HYD', [(.4, .9, G)])
    c.lamps(('LAUNCH', 'FUEL', 'HIT', 'GEAR', 'BURN', 'BRAKE'), 454, 262, 2, 18, 8, NIGHT); c.arms(376, 312, 4, 54, 8.4, 'WEAPONS'); c.turn('9', 446, 312, 5.2, ('1', '2', 'ALL')); c.drum('rounds', 446, 328, 3, 'ROUNDS'); c.stations(436, 344, 5, 30, ''); c.flips(GUN+['C', 'F', '0', 'O', 'R', 'I']+FLY+CARE, 186, 324, 9, 15, 9.2, NIGHT); none(c, ','); alarm(c, 142, 334, 36, 18, ('DROP',)); c.quad(486, 306, 42)
LIGHT = (222, 228, 222)
SKIN = dict(a10=(a10, HOG, LIGHT), f117=(f117, LEAD, LIGHT), miragef1=(miragef1, SLATE, LIGHT), av8b91=(av8b91, CHAR, LIGHT), f4g=(f4g, SILVER, (226, 222, 206)), f111f=(f111f, CHAR, (226, 224, 212)), tornado1=(tornado1, SILVER, LIGHT))

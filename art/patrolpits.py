"""The cockpits of the aircraft that hunt submarines, each after photographs of the real panel. You sit on the left, so the middle of the machine is off to the right, with the levers of every engine on it and the other pilot's dials beyond."""
from rotorpits import *
from rotorpits import six as dials
from channelpits import twins
from warbirds import done, card, radio, wheel, bank, lamp
from cabs import CREAM
M = 484
def seat(c, rp, wall, half=262, top=196, low=330, foot=56, bow=26): nose(c, rp, wall, M, half, top, low, foot, bow, False)
def column(c, x, y, r, gap, rows, n=4):
    """Engine dials: one column for each engine and one row for each thing that is measured. Those of the engines beside yours read the same."""
    for j, (k, l, t, a) in enumerate(rows): [c.dial(k, x+i*gap, y+j*gap, r, l, t if i == 0 else '', a, 1, False) for i in range(n)]
def quads(c, n, names, x=M, y=352, knobs=(BLACK, RED, YELLOW)):
    """The pedestal: throttles in the middle, with the levers for the propellers and the fuel beside them."""
    p = c.p; w = n*11; c.quad(x-w/2-20, y, 44, ('MAX', 'IDLE')); p.box(x-w/2-2, y-4, w+4, 52, BLACK, 3, r=3, drop=2)
    for i in range(n): a = x-w/2+5.5+i*11; p.box(a-1.2, y, 2.4, 44, BLACK, .2); p.limb(a, y+34, 1.6, a, y+16, 1.6, STEEL, 4, 0); p.disc(a, y+14, 4.2, knobs[0], 4.4, 1.6, 1.2)
    p.text('POWER', x, y+50)
    if names: p.box(x+w/2+8, y-4, n*9+4, 52, BLACK, 3, r=3, drop=2); [p.limb(x+w/2+14.5+i*9, y+38, 1.4, x+w/2+14.5+i*9, y+20, 1.4, STEEL, 4, 0) or p.disc(x+w/2+14.5+i*9, y+18, 3.4, knobs[1+i % 2], 4.4, 1.6, 1.2) for i in range(n)]; p.text(names, x+w/2+10+n*4.5, y+50)
def tools(c, new, x=188, y=346, radios=('UHF', 'HF', 'TACAN'), title='ARMAMENT', bay='BOMB BAY', rp=NIGHT):
    """Weapons and switches on the wall and the shelf by your left hand, the bay lever beside them."""
    p = c.p; plate(p, x-10, y-14, 220, 74, '', rp, 3); c.arms(x-4, y, 4, 58, 8.4, title); c.turn('9', x+70, y+12, 5.4, ('1', '2', 'ALL')); c.stations(x+60, y+30, 4, 28, ''); c.drop(x+56, y+40, 38, 15)
    keys = [k for k in ALL if k not in (('0', 'O', 'R', 'U') if new else ('0', 'O', 'R', 'U', 'C', 'F', ';'))]; c.flips(keys, x+98, y-9, 6, 17.6, 9.4, rp); c.lift(x+216, y+32, bay, 'F5')
    if new: p.disc(x+112, y+44, 8.4, YELLOW, 4, .6, 1.5); p.disc(x+112, y+44, 6.4, RED, 4.4, 1.8, 1); p.text('FLARE', x+112, y+42.8); c.key('F', x+103, y+35, 18, 18); c.drum('flares', x+142, y+36, 2, 'FLR'); c.drum('chaff', x+166, y+36, 2, 'CHF')
    p.box(x-40, y-16, 24, 62, rp, 3, r=2, drop=1.4); p.box(x-31, y-10, 6, 34, BLACK, .4); p.limb(x-28, y+10, 2, x-28, y-4, 2, STEEL, 4, 0); p.disc(x-28, y-6, 5, PALE, 4.4, 1.4, 1.4); p.text('GEAR', x-28, y+38); c.key('G', x-40, y-16, 24, 62)
    for j, t in enumerate(radios): p.box(M-41, 418+j*32, 82, 28, rp, 3, r=2, drop=1); [p.knob(M-28+i*19, 434+j*32, 3.6, i*.9+j) for i in range(4)]; p.text(t, M, 421+j*32)
def yokes(c, word='', horns=True):
    p = c.p
    for x in (320, 648): p.limb(x, 560, 9, x, 452, 7, BLACK, 3, 0); [p.limb(x, 452, 6, x+s*34, 448, 6, BLACK, 3.6, 0) for s in (-1, 1)]; [p.limb(x+s*34, 448, 6, x+s*46, 424, 6, BLACK, 3.8, 0) for s in (-1, 1)]; [p.limb(x+s*46, 424, 6, x+s*42, 404, 5.4, BLACK, 4, 0) for s in (-1, 1)]; p.disc(x, 452, 12, NIGHT, 4, 1.6, 1); word and p.text(word, x, 450, (210, 200, 170))
SHP = ('tq', (0, '', 40, '', 80, '', 120), 'SHP', [(.82, 1, R)]); TURB = ('egt', HOT, 'TIT', [(.85, 1, R)]); REV = ('rpm', PERC, 'RPM', [(.9, 1, R)]); OILP = ('oil', PERC, 'OIL', [(.3, .8, G)]); W1 = ('FUEL', 'HIT', 'GEAR')
F = (0, .5, 1, 1.5, 2, 2.5, 3, 3.5, 4); MPN = [(.8, 1, R)]
def plainsix(c, x, y, r=15, gap=38, top=4, east=False, asi=None):
    """The six dials as the older ones had them: everything on needles, the compass a bare card."""
    c.dial('kmh' if east else 'kt', x-gap, y, r, asi or tuple(range(top+1)), 'KM/H' if east else 'KNOTS', MPN, 3); c.ball(x, y, r); c.height(x+gap, y, r, east); bank(c, x-gap, y+gap+2, r-1); card(c, x, y+gap+3, r/17); c.dial('ms' if east else 'kfpm', x+gap, y+gap+2, r-1, (-20, -10, 0, 10, 20) if east else (-4, -2, 0, 2, 4), 'M/S' if east else 'CLIMB', (), 3)
def p3c(c):
    """P-3C Orion: the wide black board of the Electra, four neat columns of engine dials in the middle, a small screen for the place the computer sends you to, and four fat power levers."""
    p = c.p; seat(c, BLACK, SEAL); plainsix(c, 306, 238); mates(c, 662, 238); column(c, 424, 216, 9, 21, (('prop', (0, 10, 20, 30, 40), 'RPM', [(.8, 1, R)]), TURB, ('oilt', PERC, 'OIL T', [(.4, .85, G)]), OILP)); c.dial('lb', 526, 222, 12, (0, 20, 40, 60), 'FUEL', [(0, .12, R)], 1); c.dial('hyd', 526, 250, 11, (0, 1, 2, 3), 'HYD', [(.4, .9, G)], 1); p.dial(526, 276, 11, (0, '', 20, '', 40), 1, 'FLAPS')
    bare(c, 380, 214, 20, 26, 3); p.text('ON TOP', 390, 246); c.clock(390, 264, 10); c.lamps(W1, 266, 203, 3, 19, 7.6, NIGHT); p.box(404, 304, 150, 18, BLACK, 3, r=2, drop=1); [p.box(410+i*36, 306, 28, 13, RED, 3.6, r=2, drop=1) for i in range(4)]; p.text('E-HANDLES', M-6, 322); quads(c, 4, ''); tools(c, False, radios=('UHF', 'SONO', 'TACAN')); yokes(c, 'ORION'); done(c, False)
def argus(c):
    """CP-107 Argus: a Britannia wing with big piston engines, so the flight engineer behind you has most dials. In front: the six, manifold pressure and revs in pairs, and the bearing needle to the buoys."""
    p = c.p; seat(c, CHAR, FIELD); plainsix(c, 306, 238, 15.4, 38, 3, asi=(0, 1, 2, 3)); mates(c, 662, 238); IN = (10, 20, 30, 40, 50, 60); US_ = (0, 5, 10, 15, 20, 25, 30)
    column(c, 424, 220, 11, 25, (('map', IN, 'MAN P', [(.72, .82, R)]), ('prop', US_, 'RPM', [(.85, 1, R)]), ('cht', (0, 1, 2, 3), 'CYL', [(.86, 1, R)]))); c.dial('lb', 530, 222, 12, (0, 20, 40, 60), 'FUEL', [(0, .12, R)], 1); small = [c.dial(k, 530, y, 10.6, PERC, t, [(.4, .85, G)], 1, False) for k, y, t in (('oil', 250, 'OIL P'), ('oilt', 276, 'OIL T'))]
    c.clock(388, 224, 11); p.dial(388, 254, 11, ('N', 'E', 'S', 'W'), 1, 'BUOY'); c.lamps(W1, 266, 203, 3, 19, 7.6, NIGHT); p.box(404, 304, 150, 16, NIGHT, 3, r=2, drop=1); [(p.disc(420+i*36, 312, 6, RED, 4.4, 1.6, 1.2)) for i in range(4)]; p.text('FEATHER', M-6, 322); quads(c, 4, 'PROPS', knobs=(BLACK, YELLOW, YELLOW)); tools(c, False, radios=('UHF', 'HF', 'JULIE'), rp=CHAR); yokes(c, 'ARGUS'); done(c, False)
def viking(c):
    """S-3 Viking: a small jet's cockpit with room for two, two short columns of tapes for the fans, a multipurpose screen between the pilots, and the hook by your knee."""
    p = c.p; seat(c, CHAR, SEAL, 256); dials(c, 306, 238, 15, 38, 500); mates(c, 662, 238); p.box(396, 210, 60, 88, BLACK, 2.8, r=2, drop=1.4); [c.tape(k, 404+i*15, 222, 6, 64, a, b, t) for i, (k, a, b, t) in enumerate((('rpm', 0, 110, 'N1'), ('egt', 0, 10, 'ITT'), ('ff', 0, 80, 'FF'), ('lb', 0, 13, 'FUEL')))]; c.page(466, 212, s='radar', buttons=True, rp=BLACK, rim=4)
    c.rwr(372, 206+20, .62); c.dial('ralt', 372, 256, 11, (0, .5, 1, 1.5), 'RADAR', (), 1); c.clock(372, 282, 10); c.dial('hyd', 562, 224, 11, (0, 1, 2, 3), 'HYD', [(.4, .9, G)], 1); c.dial('oil', 562, 252, 11, PERC, 'OIL', [(.3, .8, G)], 1); p.dial(562, 280, 11, (0, '', 20, '', 40), 1, 'FLAPS'); c.lamps(WARN, 262, 203, 4, 19, 7.6, NIGHT); c.way(M+20, 304, 96); quads(c, 2, ''); tools(c, True, radios=('UHF', 'SONO', 'ACLS')); c.lift(432, 384, 'HOOK', 'H'); p.box(562, 340, 34, 14, YELLOW, 4, r=2, drop=1.4); p.text('LAUNCH BAR', 579, 345.4, (30, 30, 34)); c.key('Enter', 562, 340, 34, 14)
    p.box(306, 571, 28, 14, YELLOW, 4.6, r=3, drop=2); c.key('F4', 304, 566, 32, 28); yokes(c); done(c, True)
def tracker(c):
    """S-2E Tracker: a little board in Navy black under a big overhead full of levers. The throttles of the Tracker hang from the roof between the pilots. Two radials turn right beside the windows."""
    p = c.p; twins(p, 396, 66, 150, CREAM); seat(c, BLACK, FIELD, 250, 200, 326); plainsix(c, 310, 240, 14.6, 37, 3, asi=(0, 1, 2, 3)); mates(c, 656, 240, 14.6, 37); c.dial('map', 420, 222, 13, (10, 20, 30, 40, 50, 60), 'MAN P', [(.72, .82, R)], 2); c.dial('prop', 420, 254, 13, (0, 5, 10, 15, 20, 25, 30), 'RPM', [(.85, 1, R)], 1); c.dial('map', 450, 222, 13, (10, 20, 30, 40, 50, 60), '', [(.72, .82, R)], 2); c.dial('prop', 450, 254, 13, (0, 5, 10, 15, 20, 25, 30), '', [(.85, 1, R)], 1)
    [c.dial(k, 480+i*24, y, 10, l, t, a, 1, False) for i in (0, 1) for k, y, l, t, a in (('cht', 220, (0, 1, 2, 3), 'CYL', [(.86, 1, R)]), ('oil', 244, PERC, 'OIL P', [(.3, .8, G)]), ('oilt', 268, PERC, 'OIL T', [(.4, .85, G)]))]; c.dial('lb', 532, 224, 12, (0, 1, 2, 3, 4, 5), 'FUEL', [(0, .12, R)], 1); c.clock(532, 254, 10.6); p.dial(532, 280, 10, (), 0, 'MAD'); c.lamps(W1, 266, 206, 3, 19, 7.6, NIGHT); c.p.box(400, 286, 74, 14, NIGHT, 3, r=2, drop=1); p.text('SEARCHLIGHT   70 M CP', 437, 291)
    [p.limb(M-18+i*12, -44, 2.4, M-20+i*13, -4+i % 2*8, 2.4, STEEL, 4, 0) or p.disc(M-20+i*13, i % 2*8, 5, (BLACK, BLACK, RED, RED)[i], 4.4, 1.6, 1.4) for i in range(4)]; c.quad(M-20, 352, 44, ('MAX', 'IDLE')); p.box(M-2, 348, 34, 52, BLACK, 3, r=3, drop=2); p.text('MIXTURE', M+15, 402); [p.disc(M+6+i*18, 366, 5, RED, 4.4, 1.6, 1.4) for i in (0, 1)]
    tools(c, False, radios=('UHF', 'SONO', 'TACAN')); c.lift(432, 384, 'HOOK', 'H'); p.box(562, 340, 34, 14, YELLOW, 4, r=2, drop=1.4); p.text('BRIDLE', 579, 345.4, (30, 30, 34)); c.key('Enter', 562, 340, 34, 14); yokes(c, 'GRUMMAN'); done(c, True)
def poseidon(c):
    """P-8A: the flight deck of a 737 with six wide screens, a sight on a glass before the captain, and one screen more for the hunt."""
    p = c.p; seat(c, LEAD, SEAL, 268, 194, 334, 60, 30); c.page(236, 212, s='hsd', buttons=False, rp=INKY, rim=4); c.stores(330, 212, 8, buttons=False, rp=INKY, rim=4); bare(c, 424, 212, 70, 76, 4); c.note('level', 430, 218, w=58, h=28); [c.tape(k, 434+i*17, 256, 7, 24, a, b, '') for i, (k, a, b) in enumerate((('rpm', 0, 110), ('egt', 0, 10), ('lb', 0, 76)))]
    for x in (510, 598): bare(c, x, 212, 76, 76, 4); p.poly([(x+8, 250), (x+68, 250), (x+68, 280), (x+8, 280)], ramp('2a2014', '4a3a24', '5c4a30', '7a6646'), 3); p.poly([(x+8, 222), (x+68, 222), (x+68, 250), (x+8, 250)], ramp('1a2c44', '28446a', '35598a', '4c76ac'), 3)
    c.height(320, 312, 11); knots(c, 292, 312, 11, 400, 50); c.ball(348, 312, 11); c.clock(376, 312, 10); c.rwr(402, 312, .5); c.way(M-10, 306, 96); c.lamps(WARN, 262, 199, 4, 19, 7.6, NIGHT); quads(c, 2, ''); tools(c, True, radios=('FMS', 'UHF', 'SONO'), rp=LEAD); yokes(c, '737'); done(c, False)
def may(c):
    """Il-38: the turquoise board of the Il-18 airliner, big dials in metres and kilometres, engine dials in rows of four, and a lamp for each thing the Berkut computer has found."""
    p = c.p; seat(c, TURQ, TURQ, 266); plainsix(c, 306, 238, 15.4, 39, 8, True, (0, 2, 4, 6, 8)); mates(c, 662, 238, east=True); column(c, 424, 218, 10, 23, (('prop', (0, 4, 8, 12, 16), 'OBOR', [(.85, 1, R)]), TURB, ('oilt', PERC, 'T OIL', [(.4, .85, G)]), OILP)); c.dial('kg', 526, 222, 12, (0, 10, 20, 30), 'TOPL', [(0, .12, R)], 1); c.dial('hyd', 526, 250, 11, (0, 1, 2, 3), 'GIDR', [(.4, .9, G)], 1)
    c.clock(526, 278, 10.6); p.box(376, 212, 26, 40, NIGHT, 3, r=2, drop=1); [p.disc(383+i % 2*12, 219+i//2*12, 3.4, (YELLOW, G and RED, PALE)[i % 3], 3, 1.2, 1) for i in range(6)]; p.text('BERKUT', 389, 254); c.lamps(W1, 266, 203, 3, 19, 7.6, NIGHT); quads(c, 4, '', knobs=(PALE, RED, YELLOW)); tools(c, False, radios=('R-802', 'R-836', 'ARK'), title='VOORUZH', bay='LUK', rp=TEALGREY); yokes(c, 'IL'); done(c, False)
def chaika(c):
    """Be-12: a boat's bridge in blue-green, the navigator in the glass nose below you, two engines whose dials stand in pairs, and a gauge for the water in the bilge."""
    p = c.p; seat(c, TURQ, TEALGREY, 250, 200, 328, 50); plainsix(c, 310, 240, 15, 38, 6, True, (0, 2, 4, 6)); mates(c, 656, 240, 15, 38, True); column(c, 432, 220, 11.4, 26, (('prop', (0, 4, 8, 12, 16), 'OBOR', [(.85, 1, R)]), TURB, OILP), 2); c.dial('oilt', 490, 220, 11.4, PERC, 'T OIL', [(.4, .85, G)], 1); c.dial('hyd', 490, 246, 11.4, (0, 1, 2, 3), 'GIDR', [(.4, .9, G)], 1); p.dial(490, 272, 11.4, (0, '', 5, '', 10), 1, 'VODA'); c.dial('kg', 520, 222, 12, (0, 2, 4, 6, 8, 10), 'TOPL', [(0, .12, R)], 1); c.clock(520, 252, 11)
    c.lamps(W1, 266, 206, 3, 19, 7.6, NIGHT); quads(c, 2, 'WATER', knobs=(PALE, RED, YELLOW)); tools(c, False, radios=('R-802', 'BAKU', 'ARK'), title='VOORUZH', bay='LUK', rp=TEALGREY); yokes(c, 'BE'); done(c, False)
SKIN = dict(p3c=(p3c, SEAL, LIGHT), argus=(argus, FIELD, LIGHT), viking=(viking, SEAL, LIGHT), s2f=(tracker, FIELD, LIGHT), p8=(poseidon, SEAL, LIGHT), il38=(may, TURQ, LIGHT), be12=(chaika, TEALGREY, LIGHT))

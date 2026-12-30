"""The cockpits, each laid out in one place: every brush stroke that needs a moving part also notes it down, and src/cabs.rs reads the notes (assets/cabs.json).
After training manuals and photographs of the real ones, at the size and with the switches this game has. Places are in the game's 640x360 units."""
import math
import numpy as np
from pit import *
import pit
from red import dressed, stripes, TEAL, DARK, MINT, G, Y, R
MID = ramp('25282c', '4a4f55', '71777c', 'a4aaab'); NIGHT = ramp('0c0d11', '191b20', '2a2d33', '484d55')
BLUE = ramp('163a4c', '31708c', '5597b4', '9ccbdc'); MIST = ramp('3a4144', '767f81', 'a4abaa', 'd2d6d2'); CHAR = ramp('17191d', '2f3237', '50545a', '868b8f'); SILVER = ramp('30353a', '666c72', '969ca0', 'cbcfce'); GREENISH = ramp('283230', '505d5a', '788682', 'a8b4ae'); CREAM = ramp('4a4c4c', '94958f', 'c4c3b8', 'ebe8da'); REDDISH = ramp('1c0608', '42101a', '7a2226', 'a84a44'); DUSK = ramp('0e1228', '1c2346', '35406e', '5c6a9c')
WEST = ('THROTTLE', 'FLAPS', 'TRIM', 'FUEL', 'RADIO 1', 'LIGHTS', 'OXYGEN', 'AIR COND', 'ELEC', 'ANTI ICE', 'IFF', 'TACAN', 'ENGINES', 'CANOPY'); EAST = ('THROTTLE', 'FUEL', 'RADIO', 'BATTERY', 'DAMPERS', 'APU', 'SENSORS', 'AIR COND', 'LIGHTS', 'OXYGEN', 'ANTI ICE', 'IFF', 'HEATING', 'PARACHUTE')
ALL = 'F6 Z X V - T C F 0 ; O R N K J , U L . F2 F1'.split(); OLD = [k for k in ALL if k not in ('0', 'R', 'U')]      # the simple ones have no jammer, no screens and nothing to clear from the sight
# The outline of each jet's instrument panel, after photographs of the real one (art/COCKPITS.md): how often its corners are cut, then the corners from the top middle down the right side to the bottom middle as (out from the middle, y), and the left side where it differs.
CUT = dict(
    f16=(1, [(0, 207), (122, 207), (184, 212), (200, 240), (198, 340), (186, 356), (62, 358), (58, 372), (0, 372)], [(0, 207), (122, 208), (188, 222), (198, 242), (192, 306), (170, 324), (62, 328), (58, 372), (0, 372)]),
    f16v=(1, [(0, 207), (122, 208), (186, 218), (200, 240), (196, 312), (170, 324), (168, 350), (90, 356), (84, 372), (0, 372)], [(0, 207), (122, 208), (188, 214), (198, 236), (180, 316), (160, 326), (90, 332), (84, 372), (0, 372)]),
    f14=(1, [(0, 203), (46, 203), (52, 212), (90, 214), (186, 220), (204, 244), (204, 326), (192, 360), (56, 362), (52, 372), (0, 372)]),
    f15=(1, [(0, 203), (84, 203), (92, 212), (176, 212), (200, 222), (206, 330), (196, 358), (52, 360), (48, 372), (0, 372)]),
    f15e=(0, [(0, 204), (60, 204), (64, 213), (190, 215), (200, 228), (200, 344), (188, 354), (44, 356), (40, 372), (0, 372)]),
    mig29=(2, [(0, 206), (110, 206), (182, 212), (208, 236), (206, 300), (176, 348), (60, 362), (50, 372), (0, 372)]),
    jf17=(0, [(0, 206), (156, 206), (186, 220), (190, 350), (182, 362), (92, 364), (86, 372), (0, 372)]),
    su33=(2, [(0, 206), (120, 206), (190, 216), (206, 246), (200, 330), (180, 360), (0, 366)]),
    su30=(1, [(0, 205), (140, 206), (190, 214), (202, 238), (198, 352), (60, 356), (54, 372), (0, 372)]),
    f4=(1, [(0, 203), (60, 203), (66, 212), (180, 214), (206, 230), (206, 322), (194, 362), (50, 364), (46, 372), (0, 372)]),
    f4c=(1, [(0, 204), (70, 204), (84, 212), (190, 215), (208, 234), (206, 330), (194, 360), (60, 362), (56, 372), (0, 372)]),
    a4=(2, [(0, 207), (70, 207), (134, 214), (164, 238), (174, 286), (194, 310), (194, 358), (60, 362), (56, 372), (0, 372)]),
    a4m=(2, [(0, 207), (84, 208), (126, 214), (146, 246), (152, 288), (178, 308), (178, 354), (50, 360), (46, 372), (0, 372)]),
    a4k=(1, [(0, 205), (66, 205), (152, 213), (166, 226), (164, 316), (174, 328), (170, 352), (46, 356), (42, 372), (0, 372)]),
    mig19=(2, [(0, 208), (116, 208), (174, 220), (196, 262), (196, 312), (192, 354), (100, 360), (0, 362)]),
    mig23=(3, [(0, 206), (110, 206), (184, 210), (210, 236), (210, 300), (192, 350), (60, 368), (0, 368)]),
    mig31=(1, [(0, 206), (160, 206), (200, 214), (208, 232), (206, 330), (190, 354), (50, 358), (46, 372), (0, 372)]),
    mig31bm=(0, [(0, 204), (64, 204), (68, 211), (190, 213), (202, 224), (202, 350), (60, 354), (56, 372), (0, 372)]),
    a7=(1, [(0, 205), (52, 205), (128, 208), (200, 212), (206, 262), (190, 300), (192, 354), (56, 358), (52, 372), (0, 372)]),
    f105=(0, [(0, 203), (62, 203), (66, 211), (160, 211), (194, 216), (196, 246), (180, 262), (180, 294), (192, 300), (192, 356), (44, 360), (40, 372), (0, 372)]),
    f100=(2, [(0, 205), (80, 205), (150, 210), (204, 218), (200, 262), (182, 288), (194, 312), (194, 356), (70, 362), (64, 372), (0, 372)]),
    a1=(2, [(0, 208), (90, 209), (164, 214), (206, 234), (206, 290), (200, 360), (0, 362)]),
    mig21pf=(2, [(0, 205), (120, 206), (172, 210), (194, 236), (188, 286), (196, 310), (196, 358), (0, 362)]),
    mig21mf=(2, [(0, 205), (120, 206), (182, 212), (200, 236), (192, 280), (196, 304), (196, 358), (60, 362), (0, 366)]),
    mig21f=(2, [(0, 205), (116, 206), (180, 214), (196, 240), (172, 290), (194, 312), (196, 358), (0, 362)]),
    mig21bis=(1, [(0, 205), (150, 206), (190, 216), (196, 250), (190, 300), (196, 312), (194, 356), (0, 360)]),
    mig19s=(2, [(0, 206), (90, 207), (140, 212), (156, 238), (160, 280), (198, 298), (198, 356), (0, 360)]),
    mig17=(2, [(0, 205), (90, 206), (150, 209), (202, 215), (190, 284), (196, 304), (196, 356), (50, 362), (46, 372), (0, 372)]),
    mig15=(1, [(0, 204), (76, 204), (84, 212), (184, 215), (202, 230), (198, 298), (56, 302), (50, 372), (0, 372)]),
    f5a=(0, [(0, 205), (178, 205), (192, 214), (192, 294), (196, 300), (196, 354), (60, 356), (56, 372), (0, 372)]),
    cf101=(1, [(0, 205), (110, 206), (194, 212), (202, 236), (200, 296), (164, 302), (162, 342), (140, 356), (40, 360), (36, 372), (0, 372)], [(0, 205), (110, 206), (184, 212), (200, 238), (200, 354), (40, 360), (36, 372), (0, 372)]),
    j35=(1, [(0, 205), (124, 205), (176, 211), (186, 238), (182, 300), (190, 326), (190, 362), (56, 364), (50, 372), (0, 372)]),
    aj37=(1, [(0, 205), (146, 205), (186, 214), (194, 240), (190, 284), (196, 298), (196, 342), (160, 352), (76, 354), (72, 372), (0, 372)]),
    mig25=(3, [(0, 205), (150, 205), (200, 214), (210, 250), (200, 300), (196, 350), (110, 362), (0, 368)]),
    su15=(3, [(0, 206), (110, 206), (180, 210), (204, 246), (204, 300), (200, 346), (120, 366), (0, 370)]),
    su17=(1, [(0, 206), (120, 206), (176, 212), (200, 230), (200, 290), (194, 300), (194, 354), (50, 358), (46, 372), (0, 372)]),
    a10=(1, [(0, 206), (120, 206), (186, 212), (204, 232), (204, 330), (188, 356), (60, 360), (56, 372), (0, 372)]),
    f117=(0, [(0, 204), (150, 210), (196, 222), (202, 300), (194, 352), (96, 356), (90, 372), (0, 372)]),
    miragef1=(1, [(0, 205), (104, 205), (176, 210), (202, 232), (202, 330), (186, 356), (54, 360), (50, 372), (0, 372)]),
    av8b91=(1, [(0, 208), (66, 208), (76, 215), (174, 216), (194, 230), (188, 340), (174, 354), (70, 356), (66, 372), (0, 372)]),
    tornado1=(0, [(0, 206), (152, 206), (188, 213), (200, 226), (200, 362), (0, 364)]),
    su25=(1, [(0, 206), (112, 206), (186, 213), (192, 230), (184, 280), (194, 300), (192, 344), (60, 348), (56, 372), (0, 372)]),
    f22=(1, [(0, 204), (110, 204), (182, 212), (200, 230), (192, 326), (76, 334), (70, 372), (0, 372)]),
    f35a=(3, [(0, 208), (190, 209), (206, 222), (206, 330), (194, 356), (60, 360), (0, 360)]),
    f18e=(1, [(0, 204), (54, 204), (60, 211), (172, 210), (210, 216), (208, 246), (182, 300), (176, 342), (84, 350), (78, 372), (0, 372)]),
    f18a=(1, [(0, 204), (54, 204), (60, 211), (172, 211), (208, 218), (206, 262), (188, 316), (184, 346), (90, 354), (84, 372), (0, 372)]),
    fck1=(1, [(0, 206), (130, 206), (188, 214), (202, 236), (192, 344), (130, 352), (124, 372), (0, 372)]),
    fa50=(1, [(0, 206), (126, 206), (178, 214), (196, 234), (184, 330), (166, 354), (60, 358), (56, 372), (0, 372)]),
    kf21=(2, [(0, 205), (140, 205), (200, 214), (208, 250), (192, 356), (74, 362), (70, 372), (0, 372)]),
    mirage=(0, [(0, 174), (54, 174), (56, 206), (172, 209), (182, 220), (182, 296), (168, 318), (164, 352), (50, 356), (46, 372), (0, 372)]),
    av8b=(1, [(0, 208), (66, 208), (76, 215), (174, 216), (194, 230), (186, 338), (172, 350), (70, 354), (66, 372), (0, 372)]),
    j20=(2, [(0, 205), (150, 205), (196, 214), (204, 240), (194, 346), (60, 352), (56, 372), (0, 372)]),
    j35ch=(2, [(0, 206), (176, 206), (206, 220), (206, 330), (186, 356), (70, 360), (0, 362)]),
    j16=(1, [(0, 205), (150, 205), (198, 216), (206, 240), (198, 340), (172, 362), (0, 366)]),
    j10=(1, [(0, 205), (110, 205), (182, 214), (196, 236), (188, 330), (172, 356), (46, 360), (42, 372), (0, 372)]),
    j15t=(2, [(0, 206), (130, 206), (194, 216), (206, 248), (194, 344), (150, 362), (0, 366)]),
    gripen=(1, [(0, 205), (140, 205), (184, 212), (194, 226), (190, 346), (40, 352), (36, 372), (0, 372)]),
    typhoon2=(0, [(0, 205), (174, 205), (196, 214), (200, 330), (188, 352), (46, 356), (42, 372), (0, 372)]),
    rafale=(1, [(0, 206), (70, 206), (80, 218), (172, 220), (200, 236), (200, 354), (80, 360), (74, 372), (0, 372)]),
    tornado=(0, [(0, 206), (152, 206), (188, 213), (194, 226), (194, 362), (0, 364)]),
    su35=(1, [(0, 205), (150, 205), (194, 214), (202, 232), (198, 346), (80, 352), (74, 372), (0, 372)]),
    su57=(2, [(0, 205), (136, 205), (198, 212), (210, 240), (200, 348), (60, 356), (0, 358)]),
    shar=(1, [(0, 208), (90, 208), (166, 214), (182, 236), (178, 298), (122, 306), (116, 354), (50, 360), (0, 362)], [(0, 208), (90, 208), (166, 213), (184, 234), (188, 300), (188, 360), (50, 364), (0, 366)]),
    f86=(1, [(0, 205), (150, 206), (194, 211), (206, 234), (204, 294), (188, 300), (62, 303), (58, 372), (0, 372)]),
    f80=(2, [(0, 214), (34, 213), (60, 206), (130, 206), (190, 216), (206, 248), (202, 294), (64, 304), (60, 372), (0, 372)]),
    f84=(0, [(0, 206), (194, 206), (208, 216), (208, 298), (0, 300)]),
    f9f=(2, [(0, 206), (150, 206), (198, 216), (210, 250), (200, 296), (150, 304), (0, 305)]),
    f2h=(2, [(0, 215), (26, 214), (60, 206), (140, 205), (200, 212), (220, 248), (208, 300), (70, 304), (66, 372), (0, 372)]),
    f4u4=(2, [(0, 211), (120, 212), (188, 222), (210, 250), (206, 302), (64, 305), (60, 372), (0, 372)]),
    ad4=(3, [(0, 208), (130, 210), (196, 220), (218, 250), (212, 306), (0, 308)]),
    meteor=(0, [(0, 207), (78, 207), (82, 214), (186, 217), (204, 230), (204, 298), (0, 301)]))
CUT |= dict(gr3=(1, [(0, 208), (70, 208), (150, 212), (184, 226), (190, 340), (178, 357), (56, 360), (52, 372), (0, 372)]), etendard=(1, [(0, 206), (90, 206), (172, 212), (196, 232), (196, 340), (184, 357), (56, 360), (52, 372), (0, 372)]), mirage3=(1, [(0, 205), (70, 205), (128, 211), (164, 224), (188, 240), (190, 350), (180, 358), (56, 361), (52, 372), (0, 372)]), pucara=(1, [(0, 212), (110, 212), (178, 217), (194, 238), (194, 334), (182, 357), (60, 361), (56, 372), (0, 372)]))
CUT |= dict(shahak=CUT['mirage3'], saar=CUT['mirage3'], ayit=CUT['a4m'], su7=CUT['su17'], hunter=CUT['a4m'], ja37=CUT['aj37'], f5e=CUT['f5a'], dagger=CUT['mirage3'], a4b=CUT['a4'], f4g=CUT['f4'], a4f=CUT['a4'], a4c=CUT['a4'], f14a=CUT['f14'], f16d=CUT['f16'], f4j=CUT['f4c'], f18f=CUT['f18e'], f35b=CUT['f35a'], f35c=CUT['f35a'])
class Cab:
    def __init__(s, p, name=''): s.p, s.name, s.parts, s.keys = p, name, [], []
    def note(me, k, x, y, **a): me.parts.append(dict(k=k, x=round(x+me.p.ox, 2), y=round(y+me.p.oy, 2), **a))
    def key(s, k, x, y, w, h): s.keys.append((k, round(x+s.p.ox, 2), round(y+s.p.oy, 2), round(w, 2), round(h, 2)) if w else (k, 0, 0, 0, 0))
    def dial(s, what, x, y, r, labels, title='', arcs=(), minor=4, square=None, win=0):
        s.p.dial(x, y, r, labels, minor, title, arcs, square=r > 11 if square is None else square); a, b = (-1, 1) if isinstance(labels[0], str) else (labels[0], labels[-1]); s.note('dial', x, y, r=r, s=what, lo=a, hi=b)
        if win: s.note('win', x, y+r*.34, s=what)
    def height(s, x, y, r, metric=False, count=False): s.p.dial(x, y, r, range(10) if r > 12 else (0, '', 2, '', 4, '', 6, '', 8, ''), 1, '' if r <= 12 else 'KM' if metric else 'ALT', whole=True); s.note('height', x, y, r=r, s=('m' if metric else 'ft')+('c' if count else ''))
    def clock(s, x, y, r): s.p.dial(x, y, r, (12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11) if r > 11 else (12, '', '', 3, '', '', 6, '', '', 9, '', ''), 1, whole=True, square=r > 11); s.note('clock', x, y, r=r)
    def ball(s, x, y, r):
        k = r+4.5; s.p.box(x-k, y-k, 2*k, 2*k, BLACK, 3.6, r=3, drop=1.6); s.p.disc(x, y, r+3.4, PANEL, 2.6, -1.8); s.p.disc(x, y, r+2, BLACK, .5, -.3); [s.p.screw(x+a*(k-2.6), y+b*(k-2.6), 1.1) for a in (-1, 1) for b in (-1, 1)]
        for a in range(-60, 61, 15): t = math.radians(a); s.p.line(x+math.sin(t)*(r+2.6), y-math.cos(t)*(r+2.6), x+math.sin(t)*(r+.4), y-math.cos(t)*(r+.4), .5, pit.INK)
        s.note('ball', x, y, r=r)
    def rose(s, x, y, k):
        r = 19*k; q = r+4; s.p.box(x-q, y-q, 2*q, 2*q, BLACK, 3.6, r=3, drop=1.6); s.p.disc(x, y, r+2.2, PANEL, 2.6, -1.8); s.p.disc(x, y, r+.8, BLACK, .5, -.3); [s.p.screw(x+a*(q-2.4), y+b*(q-2.4), 1.1) for a in (-1, 1) for b in (-1, 1)]; s.note('rose', x, y, r=k)
    def rwr(s, x, y, k=1., square=False):
        r = 15*k; s.p.box(x-r-4, y-r-4, 2*r+8, 2*r+8, BLACK, 3.6, r=2.4 if square else 5, drop=1.4); s.p.disc(x, y, r+1.6, PANEL, 2.8, -1.4); s.p.disc(x, y, r, BLACK, .3); s.note('rwr', x, y, r=k)
    def glassy(s, x, y, w, h, rim=5, buttons=True, rp=BLACK, tint=BLACK, key=PANEL):
        """A screen in its frame, with a row of buttons on each side."""
        s.p.box(x-rim-2, y-rim, w+2*rim+4, h+2*rim, rp, 3.6, r=3, drop=2); s.p.box(x-.8, y-.8, w+1.6, h+1.6, tint, .12 if tint is BLACK else 1.2, r=1.2)
        if buttons: [s.p.box(a, y+6+i*(h-12)/5-2.6, 4.2, 5.4, key, 4.4, r=1, drop=.6) for a in (x-rim-1.2, x+w+rim-3) for i in range(6)]; [s.p.box(x+8+i*(w-16)/4-3, b, 6, 3.4, key, 4.4, r=1, drop=.6) for b in (y-rim+.6, y+h+rim-4) for i in range(5)]
    def page(me, x, y, s='', **a):
        """A screen: with all its pages, `hsd` with the compass round you as the first of them, `radar` with the radar alone, `raw` with the radar and no words."""
        me.glassy(x, y, 76, 76, **a); me.note('page', x, y, s=s); me.key('click', x, y+12, 76, 63); s in ('', 'hsd') and me.key('R', x, y, 44, 11); me.key('O', x+44, y, 32, 11)
    def stores(s, x, y, rows=8, frame=True, **a):
        h = 10+rows*8
        if frame: s.glassy(x, y, 76, h, **a)
        s.note('stores', x, y, n=rows); [s.key(str(i+1), x, y+9+i*8, 48, 8) for i in range(rows)]; s.key('9', x+50, y+h-20, 26, 19)
    def shelf(s, x, y): s.p.box(x-2, y-2.2, 74, 47.4, BLACK, 3.2, r=2, drop=1.2); s.p.box(x, y-.2, 70, 43.4, BLACK, .2); s.note('shelf', x, y); [s.key(str(i+1), x, y+i*9, 70, 9) for i in range(4)]; s.key('9', x, y+36, 70, 7)
    def chart(s, x, y, w, h, frame=True): frame and s.p.box(x-3, y-3, w+6, h+6, BLACK, 3.4, r=2.4, drop=1.6); s.p.box(x, y, w, h, BLACK, .2); s.note('chart', x, y, w=w, h=h)
    def way(s, x, y, w): s.p.box(x-w/2-2, y-2, w+4, 14, BLACK, 3, r=2, drop=.8); s.p.box(x-w/2, y, w, 10, BLACK, .15); s.note('way', x, y); s.key('Y', x-w/2, y, w, 10)
    def pads(s, keys, x, y, cols, w=22, h=9.4, plate=MID):
        """Square buttons with a lit word on each."""
        n = -(-len(keys)//cols); s.p.box(x-2, y-2, cols*(w+1)+3, n*(h+.8)+3.2, plate, 2.6, r=2, drop=1.2)
        for i, k in enumerate(keys): a, b = x+i % cols*(w+1), y+i//cols*(h+.8); s.p.box(a, b, w, h, BLACK, 1.5, r=1, bevel=.5); s.key(k, a, b, w, h); s.note('pad', a, b, w=w, h=h, s=k)
    def levers(s, keys, x, y, cols, w=32.4, h=10.6):
        n = -(-len(keys)//cols); s.p.box(x-2, y-1.6, cols*(w+.6)+3.4, n*(h+.6)+2.8, BLACK, 3, r=3, drop=1.4)
        for i, k in enumerate(keys): a, b = x+i % cols*(w+.6), y+i//cols*(h+.6); s.p.box(a, b, w, h, BLACK, 2.1, r=1, bevel=.4); s.p.disc(a+5.5, b+5.3, 2.6, PANEL, 4.4, 1, .6); s.p.disc(a+5.5, b+5.3, 1.5, BLACK, 1); s.key(k, a, b, w, h); s.note('lever', a, b, w=w, h=h, s=k)
    def flips(s, keys, x, y, cols, w=15.8, h=9.4, plate=NIGHT, frame=True):
        """Switches of the time, with engraved names and nothing lit."""
        n = -(-len(keys)//cols)
        if frame: s.p.box(x-2, y-2, cols*w+4, n*(h+.4)+3.6, plate, 2.6, r=2, drop=1.2)
        for i, k in enumerate(keys):
            a, b = x+i % cols*w, y+i//cols*(h+.4); flip(s.p, k, a, b, w, h); s.key(k, a, b, w, h)
            if k not in PUSH: s.note('flip', a, b, w=w, h=h, s=k)
    def arms(s, x, y, n=4, w=62, h=8.4, title='WEAPONS', frame=True, plate=NIGHT):
        """The weapon selector: a lamp and a name plate for every kind that can hang there. How many are left shows on the station lamps and the rounds counter, not here."""
        if frame: s.p.box(x-2, y-8, w+4, n*h+10, plate, 3, r=2, drop=1.2); s.p.text(title, x+w/2, y-6.4)
        for i in range(n): s.p.box(x+8.4, y+i*h+.6, w-9, h-1.4, BLACK, .9, r=.6, bevel=.4); s.p.disc(x+4, y+i*h+h/2, 2.8, PANEL, 4, .9, .5); s.key(str(i+1), x, y+i*h, w, h)
        s.note('arms', x, y, n=n, w=w, h=h)
    def turn(s, what, x, y, r, labels, title=''):
        """A rotary switch: 9 sets how a weapon leaves, O the range of the radar, Y which station the bearing needle listens to."""
        s.p.disc(x, y, r*1.42, PANEL, 2.4, .4, .6); n = len(labels)
        for i, t in enumerate(labels): a = math.radians(-66+132*i/max(n-1, 1)); s.p.line(x+math.sin(a)*r*1.5, y-math.cos(a)*r*1.5, x+math.sin(a)*r*1.9, y-math.cos(a)*r*1.9, .4); s.p.text(str(t), x+math.sin(a)*(r*2.05+2.2), y-math.cos(a)*(r*2.05+1.4)-1.4)
        if title: s.p.text(title, x, y+r*1.5+1)
        s.note('turn', x, y, r=r, s=what, n=n or 4); k = r*1.4; s.key(what, x-k, y-k, 2*k, 2*k)
    def drum(s, what, x, y, n, title='', key=None):
        """A counter of turning wheels, `n` figures wide, middle at x."""
        w = n*4.2; s.p.box(x-w/2-2, y-1.8, w+4, 9.6, BLACK, 3.4, r=1.4, drop=.8); s.p.box(x-w/2-.4, y-.2, w+.8, 6.4, BLACK, .2); s.note('drum', x, y, s=what, n=n)
        if title: s.p.text(title, x, y+8.4)
        if key: s.key(key, x-w/2-2, y-1.8, w+4, 9.6)
    def stations(s, x, y, n, w=0, title='STATIONS'):
        """One lamp for each place under the wings, lit while something hangs there."""
        w = w or n*8; s.p.box(x-2, y-2, w+4, 13 if title else 8, BLACK, 3, r=1.6, drop=1); [s.p.disc(x+(i+.5)*w/n, y+2, 2.4, PANEL, 4, .8) for i in range(n)]; title and s.p.text(title, x+w/2, y+6.4); s.note('stations', x, y+2, n=n, w=w)
    def strobe(s, x, y, r, square=False):
        """The warning scope of the sixties: a bare tube on which a line grows towards the radar that sees you."""
        k = r+4; (s.p.box(x-k, y-k, 2*k, 2*k, BLACK, 3.6, r=3, drop=1.6) if square else s.p.disc(x, y, k, BLACK, 3.8, 1.4, 1.6)); s.p.disc(x, y, r+1.6, PANEL, 2.8, -1.4); s.p.disc(x, y, r, ramp('06120c', '0e2418', '1a3a28', '2c5a40'), 1.6, .3); [s.p.ring(x, y, r*q, .35, (70, 120, 90)) for q in (.33, .66, .97)]; s.p.line(x-r, y, x+r, y, .3, (70, 120, 90)); s.p.line(x, y-r, x, y+r, .3, (70, 120, 90)); s.note('strobe', x, y, r=r)
    def sirena(s, x, y):
        """Four lamps round a small aircraft: a radar looks at you from that quarter."""
        s.p.box(x-13, y-11, 26, 22, BLACK, 3.4, r=2, drop=1.2); s.p.line(x, y-5, x, y+5, 1.1, (150, 152, 148)); s.p.line(x-4.4, y+1.4, x+4.4, y+1.4, 1, (150, 152, 148)); s.p.line(x-2, y+4.6, x+2, y+4.6, .8, (150, 152, 148)); [s.p.disc(x+a*8.6, y+b*6.4, 2.6, PANEL, 4, .8) for a in (-1, 1) for b in (-1, 1)]; s.note('sirena', x, y)
    def beryoza(s, x, y, k=1.):
        """The Russian warner: a ring of lamps round the outline of the aircraft, and a row of lamps for the kinds of radar."""
        w, h = 22*k, 19*k; s.p.box(x-w-2, y-h-2, 2*w+4, 2*h+4, BLACK, 3.8, r=3, drop=1.6); s.p.box(x-w, y-h, 2*w, 2*h, BLACK, .8, r=2); s.p.poly([(x, y-9*k), (x+2.4*k, y-3*k), (x+2.4*k, y+6*k), (x-2.4*k, y+6*k), (x-2.4*k, y-3*k)], PALE, 4); s.p.line(x-8*k, y+2*k, x+8*k, y+2*k, 2*k, (190, 188, 176)); s.p.line(x-4*k, y+6*k, x+4*k, y+6*k, 1.4*k, (190, 188, 176)); s.note('beryoza', x, y, r=k)
    def bars(s, x, y, r): s.note('bars', x, y, r=r)
    def ils(s, x, y, r, title='ILS'):
        """The course indicator: two needles that cross in the middle when you are on the path to the runway."""
        s.p.dial(x, y, r, (), 0, title); [s.p.disc(x+a*r*.24, y, .5, PALE, 6) for a in (-2, -1, 1, 2)]; [s.p.disc(x, y+a*r*.24, .5, PALE, 6) for a in (-2, -1, 1, 2)]; s.p.ring(x, y, r*.16, .5, pit.INK); s.note('bars', x, y, r=r)
    def quad(s, x, y, h, names=('AB', 'MIL', 'IDLE')):
        """The throttle in its slot."""
        s.p.box(x-8, y-4, 26, h+8, BLACK, 3, r=2, drop=1.4); s.p.box(x-1.6, y, 3.2, h, BLACK, .2); [s.p.text(t, x+11, q) for t, q in zip(names, (y, y+h*.26, y+h-3) if len(names) > 2 else (y, y+h-3))]; s.note('quad', x, y, h=h, r=len(names))
    def scope(s, x, y, r, tint, name='green', rim=4, hood=BLACK, square=False):
        """A radar tube in its rim: no figures on it, only what the beam paints."""
        k = r+rim; (s.p.box(x-k, y-k, 2*k, 2*k, hood, 3.6, r=6, drop=2) if square else s.p.disc(x, y, k, hood, 4, 1.6, 2)); s.p.disc(x, y, r+1.4, BLACK, 1.6, -.8); s.p.disc(x, y, r+.4, tint, 1.7, .3); s.note('tube', x, y, r=r, s=name); s.key('click', x-r, y-r, 2*r, 2*r)
    def tapes(s, x, y, w, h, what, title):
        """One moving scale of the F-105, read against the line across its middle."""
        s.p.box(x-1.4, y-1.4, w+2.8, h+2.8, PANEL, 1.2, r=1); s.p.box(x, y, w, h, BLACK, .2); s.p.text(title, x+w/2, y-5.8); s.note('vtape', x, y, w=w, h=h, s=what)
    def drop(s, x, y, w=40, h=20): stripes(s.p, x, y, w, h); s.p.box(x+3, y+3, w-6, h-6, RED, 2.2, r=1.5, drop=.8); s.p.text('DROP ALL', x+w/2, y+h/2-1.4, (250, 226, 200)); s.key('Backspace', x, y, w, h)
    def lamps(s, names, x, y, cols, w=15, h=8, rp=BLACK):
        n = -(-len(names)//cols); s.p.box(x-1.6, y-1.6, cols*(w+1)+2.2, n*(h+1)+2.2, rp, 3, r=1.6, drop=1); [(s.p.box(x+i % cols*(w+1), y+i//cols*(h+1), w, h, BLACK, 1, r=.8, bevel=.4), s.note('lamp', x+i % cols*(w+1), y+i//cols*(h+1), w=w, h=h, s=k)) for i, k in enumerate(names)]
    def tape(s, what, x, y, w, h, lo, hi, title=''):
        s.p.box(x-6, y-7, w+9, h+12, BLACK, 3.2, r=1.6, drop=1); s.p.box(x, y, w, h, BLACK, .2); [s.p.line(x-(2.6 if i % 2 == 0 else 1.6), y+h-i*h/8, x-.6, y+h-i*h/8, .4, pit.INK) for i in range(9)]; s.p.text(title, x+w/2-1.5, y-5.4); s.note('tape', x, y, w=w, h=h, s=what, lo=lo, hi=hi)
    def rows(s, x, y, n, w=50): s.p.box(x-w/2-2, y-2, w+4, n*6.4+3.4, BLACK, 3, r=1.6, drop=1); s.p.box(x-w/2, y-.6, w, n*6.4+.6, BLACK, .15); s.note('rows', x, y, n=n, w=w)
    def lift(s, x, y, word='HOOK', key='H'): s.p.box(x-9, y-14, 18, 44, BLACK, 3, r=2, drop=1); stripes(s.p, x-7, y-12, 14, 6); s.p.box(x-2.2, y-3, 4.4, 26, BLACK, .3); s.p.text(word, x, y+25); s.note('hook', x, y, s=key); s.key(key, x-9, y-14, 18, 44)
    def shell(s, panel, shield, top, wide, words, wall=None, bow=None, lum=3.2, flare=True, mirrors=(-.86, 0, .86)):
        """Canopy, side walls, legroom and the bare panel with its glare shield, cut to the outline in CUT."""
        p = s.p; ax = np.abs(sx-320)
        wall = panel if wall is None else wall
        if bow: hoop(p, *bow, wall, 3, mirrors=mirrors)
        sides(p, wall, words); p.zone(((sy > 262) & (sy < 354) & ((ax/np.maximum(sy-128, 1) <= .86) | (ax <= 151)))*1., wall, .4+np.clip((ax-120)*.03, -.6, 1.6))
        soft, right, *left = CUT[s.name]; p.slab(right+[(-x, y) for x, y in (left or [right])[0][::-1]], panel, lum, soft, shield, False)
        s.fixed(panel, lum, flare)
    def fixed(s, panel, lum, flare=True):
        """Wheels, flare button and ejection handle, in the same place in every aircraft."""
        p = s.p
        s.key('G', 101, 299, 24, 56); p.box(101, 299, 28, 56, panel, lum, r=2, drop=1.4); p.box(110.5, 303, 6, 30, BLACK, .4); p.text('GEAR', 115, 350.8); s.key('F4', 304, 566, 32, 28); s.key('/', 0, 0, 0, 0); s.key('F3', 0, 0, 0, 0)
        if flare: p.disc(92, 284, 8.4, YELLOW, 4, .6, 1.5); p.disc(92, 284, 6.4, RED, 4.4, 1.8, 1); p.text('FLARE', 92, 282.8); s.key('F', 83, 275, 18, 18)
        p.box(306, 571, 28, 14, YELLOW, 4.6, r=3, drop=2); [p.poly([(309+i*8, 571), (313+i*8, 571), (310+i*8, 585), (306+i*8, 585)], BLACK, 1.4) for i in range(3)]
    def sight(s, tint, wide=86, top=50, low=206, posts=BLACK, arch=0):
        """The glass of the head-up display on its two posts."""
        p = s.p
        for t in (-1, 1): p.poly([(320+t*wide, top+6), (320+t*(wide+4), top+6), (320+t*(wide+9), low+8), (320+t*wide, low+8)][::t], posts, 3.2); p.line(320+t*(wide+.8), top+8, 320+t*(wide+.8), low+4, .6, (96, 102, 110))
        pts = [(320+wide*math.sin(a), top+arch*(1-math.cos(a))) for a in (math.radians(-90+i*15) for i in range(13))] if arch else [(320-wide+8, top), (320+wide-8, top), (320+wide, top+8)]
        pts = pts+[(320+wide+2, low), (320-wide-2, low)]+([] if arch else [(320-wide, top+8)]); glass(p, pts, tint)
def posts(p, rp, a, b, c, d, w=7):
    """Windscreen frames that lean together towards the top."""
    for t in (-1, 1): q = [(320+t*a, b), (320+t*(a+w), b), (320+t*(c+w*1.5), d), (320+t*c, d)]; p.poly(q[::t], rp, 3); p.line(320+t*(a+w*.3), b, 320+t*(c+w*.4), d, .8, (110, 116, 122)); [p.screw(320+t*(a+w*.6+(c-a+w*.3)*f), b+(d-b)*f, 1.3) for f in (.12, .3, .5, .7, .88)]

def arch(p, rp, a, b, w, low=208):
    """The round frame of the windscreen in front of the sight."""
    h = np.hypot((sx-320)/a, (sy-low)/b); r = (h-1)*h/np.maximum(np.hypot((sx-320)/a**2, (sy-low)/b**2), 1e-6); k = (np.abs(r) < w) & (sy < low); p.zone(k*1., rp, 3.2+r/w*1.6); p.zone((k & (r < -w+1.4))*1., BLACK, .8)
    for i in range(-7, 8): t = i*.2; p.screw(320+math.sin(t)*(a+w*.3), low-math.cos(t)*(b+w*.3), 1.1)
def drum(p, rp, top=199):
    """The body of a Russian sight: a fat round lens box on a wide block with a hooded lamp at each end."""
    for t in (-1, 1): p.box(320+t*62-13, top+3, 26, 27, NIGHT, 3.6, r=2, drop=2); p.box(320+t*62-8, top+7, 16, 18, BLACK, .5, r=1); p.box(320+t*62-14, top, 28, 5, rp, 5, r=1, drop=1)
    p.box(272, top+13, 96, 17, rp, 3.4, r=2, drop=1.6); q = (np.abs(sx-320) < 45-np.maximum(np.abs(sy-top-7)-7, 0)*.9) & (np.abs(sy-top-6) < 10.5); p.zone(q*1., NIGHT, 5.6-(sy-top+4)*.22); [p.disc(320+t*31, top+8, 1.4, BLACK, .4) for t in (-1, 1)]
def compass(c, x, y): c.p.limb(x, y-26, 3.4, x, y-8, 3, BLACK, 3.2, 0); c.p.disc(x, y, 12.5, BLACK, 3.6, 1.6, 1); c.p.box(x-8.6, y-4.4, 17.2, 9.4, BLACK, .3, r=2); c.p.line(x, y-4, x, y-2.4, .7, (230, 230, 220)); c.note('head', x, y-1.6)
def alarm(c, x, y, w, h, words=('DROP',)): p = c.p; stripes(p, x, y, w, h); p.box(x+2.4, y+2.4, w-4.8, h-4.8, RED, 2.2, r=1, drop=.6); [p.text(t, x+w/2, y+h/2-1.6+(i-(len(words)-1)/2)*6, (250, 226, 200)) for i, t in enumerate(words)]; c.key('Backspace', x, y, w, h)

def f16(c):
    p = c.p; c.shell(CHAR, NIGHT, 207, 196, WEST); c.sight((46, 92, 60, .15), 88, 48, 206)
    for t in (-1, 1): p.box(320+t*101-5, 178, 10, 26, NIGHT, 3.4, r=2, drop=1.4); [p.disc(320+t*101, 184+i*7, 2.6, (GREY, PALE, GREY)[i], 2.2, .6) for i in range(3)]      # lamps beside the sight
    p.box(258, 207, 124, 48, CHAR, 5, r=4, drop=2); c.way(320, 211, 104); c.pads([k for k in ALL if k != ','], 262, 226.4, 7, 15.4, 8, NIGHT); c.page(166, 240, s='hsd'); c.stores(398, 240, 8); p.box(253, 257, 134, 103, NIGHT, 3.4, r=3, drop=1.6)
    c.dial('kt', 283, 273, 13, (0, 2, 4, 6, 8), 'KTS', [(.9, 1, R)]); c.height(357, 273, 13, count=True); c.ball(320, 291, 15.5); c.rose(320, 334, 1.05); c.dial('aoa', 277, 304, 11, (0, 10, 20, 30), 'AOA', [(.8, 1, R)]); c.dial('kfpm', 363, 304, 11, (-6, 0, 6), 'VVI'); c.dial('g', 277, 334, 11, (-2, 0, 2, 4, 6, 8, 10), 'G', [(.92, 1, R)], 1); c.clock(363, 334, 11.2)
    c.rwr(147, 234, .75); c.lamps(('LOCK', 'SHOOT', 'LAUNCH'), 166, 220, 3, 23, 7.4, NIGHT); c.lamps(('FUEL', 'HIT', 'BURN'), 392, 222, 3, 17, 7, NIGHT); c.drum('chaff', 462, 219, 2, 'CHAFF'); c.drum('flares', 488, 219, 2, 'FLARE')
    for i, (k, l, t, a) in enumerate((('oil', (0, 20, 40, 60, 80, 100), 'OIL', ()), ('noz', (0, 20, 40, 60, 80, 100), 'NOZ', ()), ('rpm', (0, 20, 40, 60, 80, 100), 'RPM', [(.92, 1, R)]), ('egt', (2, 4, 6, 8, 10), 'FTIT', [(.9, 1, R)]))): c.dial(k, 497, 246+i*25, 9.8, l, t, a, 1, False)
    p.box(168, 327, 72, 30, BLACK, 3, r=2, drop=1); [p.toggle(176+i%6*11, 335+i//6*13, 1, i%5>0) for i in range(12)]; c.key(',', 0, 0, 0, 0); c.dial('lb', 462, 341, 12, (0, 2, 4, 6, 8, 10), 'FUEL', [(0, .12, R)], 1, win=1); alarm(c, 398, 332, 46, 24, ('DROP', 'ALL'))
def f14(c):
    p = c.p; c.shell(CREAM, NIGHT, 208, 206, WEST, wall=CHAR, bow=(300, 262, 12)); posts(p, NIGHT, 104, 20, 112, 214, 20)
    k = np.hypot((sx-320)/96, (sy-128)/88)-1; p.zone(((np.abs(k) < .055) & (sy < 210))*1., NIGHT, 3.4+k*30); glass(p, [(320+91*math.sin(math.radians(a)), 128-83*math.cos(math.radians(a))) for a in range(-150, 151, 4)], (40, 112, 74, .2)); [p.screw(320+97*math.sin(math.radians(a)), 128-89*math.cos(math.radians(a)), 1.2) for a in range(-130, 131, 20)]
    for t in (-1, 1): p.box(320+t*119-11, 146, 22, 26, NIGHT, 3.4, r=2, drop=2); p.box(320+t*119-8, 150, 16, 8, BLACK, .6, r=1); p.box(320+t*117-10, 174, 20, 28, NIGHT, 2.8, r=2, drop=2); [p.box(320+t*117-7, 178+i*7, 14, 5, BLACK, .8, r=.6) for i in range(3)]      # boxes of lamps on the frame
    p.poly([(226, 203), (414, 203), (420, 234), (220, 234)], NIGHT, 4); p.box(312, 194, 16, 10, BLACK, 3, r=1.4, drop=1)
    for t in (-1, 1): stripes(p, 320+t*58-6, 208, 12, 20); p.zone(((np.abs(sx-320-t*58) < 6) & (np.abs(sy-218) < 10) & ((sx+sy) % 7 < 3.5))*1., RED, 4.4); p.box(320+t*58-2.6, 216, 5.2, 13, RED, 3.6, r=1, drop=1)      # guarded switches
    p.text('ACM', 262, 229.4); p.text('ARM', 378, 229.4); c.lamps(('LOCK', 'SHOOT', 'LAUNCH', 'FUEL'), 283, 207, 4, 17.6, 7, NIGHT)
    c.glassy(283, 238, 74, 48, 4, False, NIGHT); c.note('level', 283, 238, w=74, h=48, s='green'); c.page(282, 291, buttons=False, rp=NIGHT, s='hsd')
    c.dial('kfpm', 149, 238, 12, (-6, -3, 0, 3, 6), 'VVI'); c.dial('kt', 181, 238, 15, (0, 2, 4, 6, 8), 'KTS', [(.9, 1, R)]); c.dial('ralt', 149, 270, 12.4, (0, 1, 2, 3, 4, 5), 'RADAR'); c.height(181, 274, 15, count=True); c.tape('aoa', 212, 243, 5, 42, 0, 30, 'AOA'); [c.tape(k, 229+i*17, 243, 6, 42, a, b, t) for i, (k, a, b, t) in enumerate((('rpm', 0, 105, 'RPM'), ('egt', 0, 10, 'EGT'), ('ff', 0, 60, 'FF')))]
    keys = [k for k in ALL if k != ',']+['I', 'Enter']; c.key(',', 0, 0, 0, 0); c.flips(keys, 140, 297.6, 5, 18.4, 9.8); p.box(137, 349, 94, 11, BLACK, 2.4, r=1); stripes(p, 139, 350.4, 90, 8.6); p.box(160, 350.4, 48, 8.6, RED, 2.2, r=1); p.text('DROP ALL', 184, 353.2, (250, 226, 200)); c.key('Backspace', 139, 350.4, 90, 8.6); p.box(238, 300, 36, 57, BLACK, 3, r=2, drop=1); [p.toggle(246+i%3*10, 308+i//3*13, 1, i%4>0) for i in range(12)]
    c.tape('sweep', 369, 243, 6, 42, 15, 70, 'WING'); c.ball(400, 242, 12.5); c.rose(400, 280, .86); c.key('Y', 383, 263, 34, 34); c.dial('lb', 435, 241, 13, (0, 4, 8, 12, 16, 20), 'FUEL', [(0, .12, R)], 1, win=1); c.rwr(439, 280, .95, True); c.dial('g', 470, 240, 12, (-2, 0, 2, 4, 6, 8), 'G', [(.86, 1, R)], 1); c.clock(474, 278, 11.4); c.arms(370, 310, 6, 42, 8, 'WEAPONS'); c.turn('9', 432, 313, 5.4, ('1', '2', 'ALL')); c.drum('rounds', 432, 326, 3, 'ROUNDS'); c.stations(418, 343, 4, 30); c.drum('nm', 419, 299, 3); c.lamps(('HIT', 'GEAR', 'BURN', 'HOOK'), 455, 300, 2, 17.6, 8, NIGHT); c.drum('chaff', 468, 325, 2, 'CHAFF'); c.drum('flares', 468, 343, 2, 'FLARE'); c.lift(508, 312)
def f15(c):
    p = c.p; c.shell(SILVER, NIGHT, 206, 204, WEST, wall=GREENISH, bow=(262, 244, 12)); p.box(254, 200, 132, 8, GREENISH, 5, r=2, drop=2); c.sight((52, 104, 66, .1), 84, 50, 206, GREENISH); p.box(278, 209, 84, 9, NIGHT, 3, r=2, drop=1); p.text('EAGLE', 320, 211.6); c.lamps(('LOCK', 'SHOOT'), 248, 209, 1, 22, 7, NIGHT); c.lamps(('LAUNCH', 'HIT'), 370, 209, 1, 22, 7, NIGHT)
    c.page(161, 216, buttons=False, rp=NIGHT, s='radar'); c.stores(161, 303, 6, buttons=False); c.dial('kt', 266, 246, 15, (0, 2, 4, 6, 8), 'KTS', [(.9, 1, R)]); c.dial('aoa', 266, 281, 12, (0, 10, 20, 30, 40), 'AOA', [(.75, 1, R)]); c.dial('g', 266, 312, 12, (-2, 0, 2, 4, 6, 8, 10), 'G', [(.92, 1, R)], 1); c.height(374, 246, 15, count=True); c.dial('kfpm', 374, 281, 12, (-6, -3, 0, 3, 6), 'VVI'); c.clock(374, 312, 12); c.ball(320, 254, 20); c.rose(320, 307, 1.12)
    c.drum('nm', 306, 339, 3, 'MILES'); c.drum('chaff', 327, 339, 2, 'CHF'); c.drum('flares', 342, 339, 2, 'FLR'); c.key('Y', 299, 286, 42, 42); alarm(c, 246, 338, 40, 18, ('DROP ALL',)); stripes(p, 285, 238, 8, 16); stripes(p, 285, 296, 8, 12); c.rwr(421, 238, 1.25); c.dial('lb', 421, 284, 13, (0, 3, 6, 9, 12, 15), 'FUEL', [(0, .12, R)], 1, win=1); c.lamps(('FUEL', 'BURN', 'GEAR'), 353, 340, 3, 16, 8, NIGHT)
    for i, (k, l, t, a) in enumerate((('rpm', (0, 50, 100), 'RPM', [(.9, 1, R)]), ('egt', (2, 6, 10), 'FTIT', [(.9, 1, R)]), ('ff', (0, 40, 80), 'FF', ()), ('noz', (0, 50, 100), 'NOZ', ()))): [c.dial(k, x, 226+i*21.4, 8.4, l, t, a, 4, False) for x in (463, 485)]
    c.flips([k for k in ALL if k not in (',', 'R')], 405, 311, 6, 17.4, 10); c.key(',', 0, 0, 0, 0)
def mig29(c):
    p = c.p; c.shell(MIST, CHAR, 206, 206, EAST, bow=(262, 300, 16)); compass(c, 438, 74); [p.line(320+t*92, 52, 320+t*122, 4, 2, (44, 104, 62)) for t in (-1, 1)]; c.sight((66, 92, 70, .1), 84, 40, 204, STEEL); p.limb(212, 190, 8, 236, 188, 7, SUIT, 3.4, .9); p.box(230, 181, 7, 15, YELLOW, 1.6, r=2); drum(p, MIST);      # a cooling hose runs to the sight
    p.box(136, 219, 103, 46, NIGHT, 3.2, r=3, drop=1.6); c.flips([k for k in ALL if k not in (',', 'R')], 138, 222.6, 6, 16.6, 9.8); c.key(',', 0, 0, 0, 0); c.dial('aoa', 256, 247, 12, (0, 10, 20, 30, 40), 'AOA', [(.65, 1, R)])
    c.dial('kmh', 152, 284, 13.6, (0, 4, 8, 12, 16), 'KM/H', (), 3); c.ball(192, 286, 16); c.dial('ms', 233, 283, 13, (-60, -30, 0, 30, 60), 'M/S'); c.dial('ralt', 290, 250, 13.4, (0, 3, 6, 9, 12, 15), 'RADAR'); c.dial('rpm', 325, 250, 13.4, (0, 20, 40, 60, 80, 100), 'RPM', [(.9, 1, Y)], 1)
    c.height(152, 320, 13.6, True); c.rose(192, 333, 1.05); c.dial('mach', 233, 315, 12, (0, 1, 2, 3), 'MACH', [(.78, 1, R)]); c.dial('g', 233, 344, 10.4, (-2, 0, 2, 4, 6, 8, 10), 'G', [(.92, 1, R)], 1); p.box(254, 266, 17, 92, CREAM, 4.6, r=1.4, drop=1); alarm(c, 254, 280, 17, 34); [p.disc(262.5, y, 3.2, PALE, 4.6, .9, .6) for y in (273, 322, 334, 346)]
    c.dial('egt', 287, 282, 10.6, (2, 4, 6, 8, 10), 'EGT L', [(.85, 1, R)], 1); c.dial('egt', 313, 282, 10.6, (2, 4, 6, 8, 10), 'EGT R', [(.85, 1, R)], 1); c.dial('hyd', 287, 310, 10.6, (0, 1, 2, 3), 'HYD', [(.4, .9, G)], 1); c.dial('oil', 313, 310, 10.6, (0, 50, 100), 'OIL', [(.3, .8, G)]); c.tape('kg', 350, 246, 7, 108, 0, 3.6, 'FUEL'); c.drum('nm', 303, 327, 3, 'KM'); c.drum('chaff', 291, 344, 2, 'PASS'); c.drum('flares', 314, 344, 2, 'IR'); c.key('Y', 171, 312, 42, 42)
    p.box(371, 216, 92, 92, CHAR, 3.4, r=4, drop=2.4); c.page(379, 224, buttons=False, rim=3, tint=DUSK, s='raw'); c.beryoza(390, 336, .9); p.box(414, 311, 80, 48, BLACK, 3, r=2, drop=1); c.arms(417, 315, 4, 40, 8.4, '', False); c.turn('9', 476, 324, 5.4, ('1', '2', 'ALL')); c.drum('rounds', 476, 336, 3); c.stations(461, 347, 6, 30, '')
    p.box(467, 216, 42, 92, CHAR, 3.4, r=3, drop=2); c.lamps(('LOCK', 'SHOOT', 'FUEL', 'GEAR', 'BURN', 'BRAKE', 'HIT', 'LAUNCH'), 470, 220, 2, 17, 8, NIGHT); [p.box(470+a*18, 258+i*9.4, 17, 8, CREAM, 3.6, r=.8, bevel=.5) for a in (0, 1) for i in range(5)]
def jf17(c):
    p = c.p; c.shell(CREAM, NIGHT, 206, 206, EAST[:9]+('CANOPY', 'ANTI ICE', 'IFF', 'HEATING', 'ENGINE'), wall=NIGHT, bow=(300, 276, 18)); c.sight((44, 104, 112, .12), 86, 46, 206); lit = dict(rp=NIGHT, tint=DUSK, key=ramp('0c2a18', '1c6a3a', '3cb45e', '8af0a0'))
    p.box(254, 204, 132, 50, NIGHT, 4.2, r=3, drop=3); c.way(320, 208.6, 104); c.pads(ALL, 261, 223, 7, 16, 8, NIGHT); [p.knob(272+i*32, 249, 2.6, i*1.3) for i in range(4)]
    c.glassy(154, 232, 78, 122, **lit); c.page(155, 235, buttons=False, rim=1, tint=DUSK); c.rows(193, 318, 5, 66)
    c.glassy(281, 261, 78, 97, 5, **lit); c.note('level', 283, 262, w=74, h=36); c.chart(283, 299, 74, 58, False)
    c.glassy(408, 232, 78, 122, **lit); c.stores(409, 234, 7, False); [c.tape(k, 420+i*18, 312, 7, 38, a, b, t) for i, (k, a, b, t) in enumerate((('rpm', 0, 105, 'RPM'), ('egt', 0, 10, 'EGT'), ('kg', 0, 2.4, 'FUEL'), ('noz', 0, 100, 'NOZ')))]
    c.lamps(('LOCK', 'SHOOT', 'LAUNCH'), 176, 215, 3, 18, 7.4, NIGHT); c.lamps(('FUEL', 'HIT', 'GEAR'), 404, 215, 3, 18, 7.4, NIGHT); p.limb(146, 224, 3, 164, 221, 3, YELLOW, 5, 0); p.disc(156, 222.6, 5, YELLOW, 4.6, 1, 1); c.rwr(383, 279, .7); alarm(c, 244, 264, 25, 26); c.dial('g', 256.5, 310, 10.4, (-2, 0, 2, 4, 6, 8), 'G', [(.95, 1, R)], 1, False); c.clock(383, 310, 10.4); c.ball(256.5, 338, 10); c.dial('aoa', 383, 338, 10.4, (0, 10, 20, 30), 'AOA', [(.8, 1, R)], 4, False)
def su33(c):
    p = c.p; c.shell(BLUE, BLUE, 207, 206, EAST, bow=(244, 312, 17)); posts(p, BLUE, 206, -90, 330, 96, 16); compass(c, 446, 82); q = np.hypot((sx-330)/44, (sy-207)/16); p.zone((q < 1)*(sy < 209), PALE, 2.6-(sy-196)*.12+(q > .9)*2); p.limb(238, 178, 6.4, 222, 186, 7.4, SUIT, 3.6, .9); p.limb(222, 186, 7.4, 212, 206, 8, SUIT, 3.4, .9); c.sight((86, 72, 20, .26), 88, 40, 204, NIGHT); drum(p, CHAR)
    p.box(140, 219, 104, 46, NIGHT, 3.2, r=3, drop=1.6); c.flips([k for k in ALL if k not in (',', 'R')], 142, 222.6, 6, 16.6, 9.8); c.key(',', 0, 0, 0, 0); p.box(258, 231, 124, 43, BLACK, 3.6, r=2.4, drop=1.4); p.box(260, 232.4, 120, 40.4, BLACK, .1); c.arms(262, 236, 4, 40, 8.6, '', False); c.turn('9', 324, 246, 5.2, ('1', '2', 'ALL')); c.stations(307, 262, 6, 34, ''); alarm(c, 344, 237, 34, 30, ('DROP', 'ALL'))
    c.dial('kg', 404, 200, 10.6, (0, 2, 4, 6, 8, 10), 'FUEL', [(0, .12, R)], 1); c.dial('aoa', 154, 284, 13, (0, 10, 20, 30), 'AOA', [(.75, 1, R)]); c.clock(185, 284, 13); c.ball(224, 287, 18); c.dial('ralt', 264, 293, 13, (0, 3, 6, 9, 12, 15), 'RADAR'); c.dial('rpm', 296, 293, 13, (0, 20, 40, 60, 80, 100), 'RPM', [(.85, 1, Y)], 1)
    c.dial('kmh', 154, 315, 13, (0, 4, 8, 12, 16), 'KM/H', (), 3); c.height(185, 315, 13, True); c.rose(224, 335, 1.1); c.dial('ms', 264, 324, 12.4, (-60, -30, 0, 30, 60), 'M/S'); [c.dial('egt', x, 322, 10, (2, 4, 6, 8, 10), t, [(.85, 1, R)], 1, False) for x, t in ((292, 'EGT L'), (315, 'EGT R'))]; c.dial('g', 154, 345, 10.6, (-2, 0, 2, 4, 6, 8), 'G', [(.95, 1, R)], 1); c.dial('mach', 185, 345, 10.6, (0, 1, 2, 3), 'MACH', [(.8, 1, R)]); c.drum('nm', 262, 344, 3, 'KM'); c.drum('chaff', 284, 344, 2, 'PASS'); c.drum('flares', 302, 344, 2, 'IR'); c.drum('rounds', 322, 344, 3, 'ROUNDS'); c.key('Y', 203, 314, 42, 42)
    c.lamps(('HOOK', 'GEAR', 'BRAKE', 'BURN', 'LOCK', 'SHOOT', 'LAUNCH', 'HIT'), 333, 282, 2, 18.4, 9, NIGHT); c.tape('kg', 385, 283, 6, 66, 0, 9.6, 'FUEL'); p.box(396, 224, 96, 96, NIGHT, 3.2, r=4, drop=2.4); c.page(406, 232, s='raw'); c.beryoza(416, 341, .85); c.dial('hyd', 449, 341, 11, (0, 1, 2, 3), 'HYD', [(.4, .9, G)], 1); c.lift(490, 332); c.key('Enter', 0, 0, 0, 0); [c.note('index', 219, 146+i*13, r=i) or p.box(212, 139+i*13, 14, 12, BLACK, 3, r=2, drop=1) for i in range(3)]
def f4(c, weasel=False):
    p = c.p; c.shell(CHAR, NIGHT, 207, 206, WEST, wall=SILVER, bow=(268, 268, 10)); arch(p, NIGHT, 98, 156, 7); c.sight((46, 126, 104, .14), 48, 72, 204); p.box(272, 203, 96, 14, NIGHT, 4, r=5, drop=2); p.box(277, 215, 86, 84, NIGHT, 4, r=6, drop=2); c.scope(320, 256, 33, REDDISH, 'amber', 4, NIGHT); c.turn('O', 280.6, 290, 3.8, ()); [p.screw(320+a*40, 257+b*39, 1.6) for a in (-1, 1) for b in (-1, 1)]; c.ball(320, 322, 17.4); c.bars(320, 322, 17.4); c.drum('nm', 303, 349, 3); c.drum('brg', 337, 349, 3)
    c.dial('kt', 258, 235, 15, (0, 2, 4, 6, 8), 'KTS', [(.9, 1, R)]); c.dial('aoa', 258, 270, 12.5, (0, 10, 20, 30), 'AOA', [(.7, .8, Y), (.8, 1, R)]); c.dial('g', 258, 302, 12.5, (-2, 0, 2, 4, 6, 8), 'G', [(.92, 1, R)], 1); c.height(382, 235, 15, count=True); c.dial('kfpm', 382, 270, 12.5, (-6, -3, 0, 3, 6), 'VVI'); c.clock(382, 302, 12.5); c.flips([k for k in ALL if k not in (',', 'R', 'O')], 143, 233, 5, 18.6, 9.8); c.key(',', 0, 0, 0, 0); c.lamps(('LOCK', 'SHOOT', 'LAUNCH'), 145, 284, 3, 18, 7.4, NIGHT); c.arms(138, 308, 6, 50, 8, 'WEAPONS'); c.turn('9', 212, 313, 6.4, ('1', '2', 'ALL'), 'BOMBS'); c.drum('rounds', 212, 332, 3, 'ROUNDS'); c.stations(196, 347, 8, 40, ''); alarm(c, 240, 338, 44, 18, ('DROP ALL',)); c.rose(382, 337, .84); c.key('Y', 366, 321, 32, 32)
    p.limb(192, 214, 4, 190, 200, 4, NIGHT, 3, 0); c.rwr(188, 190, 1.2) if weasel else c.strobe(190, 192, 14); p.limb(134, 232, 3, 134, 262, 3, YELLOW, 4.8, 0); p.limb(127, 230, 3.4, 142, 230, 3.4, YELLOW, 5, 0); c.dial('oil', 421, 240, 11.4, (0, 50, 100), 'OIL', [(.3, .8, G)]); c.dial('lb', 421, 273, 13, (0, 3, 6, 9, 12), 'FUEL', [(0, .14, R)], 2, win=1); [p.box(x, 214, 16, 7, RED, 3.4, r=1, drop=.6) or p.text('FIRE', x+8, 216.4, (250, 226, 200)) for x in (454, 478)]
    for i, (k, l, t, a) in enumerate((('ff', (0, 40, 80), 'FF', ()), ('rpm', (0, 50, 100), 'RPM', [(.92, 1, R)]), ('egt', (2, 6, 10), 'EGT', [(.85, 1, R)]), ('noz', (0, 50, 100), 'NOZ', ()))): [c.dial(k, x, 234+i*22, 8.8, l, t, a, 4, False) for x in (462, 485)]
    p.box(408, 316, 58, 41, BLACK, 3, r=2, drop=1); [p.toggle(416+i%5*11, 326+i//5*18, 1.1, i%4>0) for i in range(10)]; c.lamps(('FUEL', 'HIT', 'BURN', 'GEAR'), 472, 316, 1, 22, 8, NIGHT)
def a4(c):
    p = c.p; c.shell(CHAR, NIGHT, 208, 176, WEST, wall=CREAM, bow=(228, 250, 9)); arch(p, GREENISH, 88, 154, 7); c.sight((74, 90, 66, .14), 56, 68, 206); p.box(270, 204, 100, 12, BLACK, 3.6, r=3, drop=2); c.ball(320, 242, 19); c.rose(320, 288, 1.0)
    c.dial('aoa', 282, 230, 10.5, (0, 10, 20, 30), 'AOA', [(.72, 1, R)]); c.dial('kfpm', 280, 258, 11.5, (-6, 0, 6), 'VVI'); c.dial('g', 281, 287, 11, (-2, 0, 2, 4, 6, 8), 'G', [(.9, 1, R)], 1); c.dial('kt', 245, 238, 15, (0, 2, 4, 6, 8), 'KTS', [(.82, 1, R)]); c.height(245, 274, 15); c.clock(213, 240, 11.5); c.dial('ralt', 213, 270, 11.5, (0, 1, 2, 3, 4, 5), 'RADAR'); c.lamps(('LOCK', 'SHOOT', 'LAUNCH'), 200, 291, 3, 18.6, 8, NIGHT)
    p.box(347, 217, 58, 58, BLACK, 3.2, r=6, drop=2.4); p.box(351, 221, 50, 50, NIGHT, 4, r=4); p.box(353, 223, 46, 46, REDDISH, 1.4, r=3); c.note('tube', 376, 246, r=23, s='green'); c.key('click', 353, 223, 46, 46); c.strobe(375, 292, 11.6); c.dial('rpm', 422, 234, 13, (0, 20, 40, 60, 80, 100), 'RPM', [(.95, 1, R)], 1); c.dial('egt', 422, 265, 12, (2, 4, 6, 8, 10), 'EGT', [(.85, 1, R)], 1); c.dial('ff', 453, 240, 11.5, (0, 20, 40, 60, 80), 'FF', (), 1); c.dial('lb', 453, 269, 12, (0, 2, 4, 6, 8), 'FUEL', [(0, .12, R)], 1, win=1); c.lamps(('FUEL', 'HIT', 'GEAR'), 408, 291, 3, 17, 8, NIGHT)
    c.flips([k for k in OLD if k not in ('F', '.', 'F2', 'F1', ',')]+['F', '.', 'F2', 'F1', 'I', 'Enter'], 134, 314.6, 6, 32.4, 10.4); c.key(',', 0, 0, 0, 0); c.arms(341, 321, 4, 62, 8.8, 'ARMAMENT'); c.turn('9', 432, 326, 6.4, ('1', '2', 'ALL'), 'BOMBS'); c.drum('rounds', 466, 318, 3, 'ROUNDS'); c.stations(416, 345, 5, 60, ''); c.lift(500, 312); c.drum('nm', 184, 219, 3); c.key('Y', 299, 267, 42, 42); c.quad(166, 240, 44, ('MIL', '', 'IDLE')); c.key('Backspace', 464, 288.6, 25, 14); stripes(p, 464, 288.6, 25, 14); p.box(466.4, 291, 20.2, 9.2, RED, 2.2, r=1, drop=.6); p.text('DROP', 476.6, 294.2, (250, 226, 200))
    for i in range(9): t = (i-4)*.19; p.box(320+math.sin(t)*178-8, 218-math.cos(t)*12-4, 16, 6, NIGHT, 5, r=2, drop=.8)      # the padded edge of the shield
def mig19(c):
    p = c.p; c.shell(STEEL, STEEL, 208, 196, EAST, wall=BLUE, bow=(262, 262, 17), lum=3.4); arch(p, STEEL, 100, 160, 9); p.box(206, 217, 254, 95, NIGHT, 2.8, r=8, drop=2); p.box(316, 220, 9, 92, PALE, 5, r=1)
    p.box(270, 190, 100, 9, BLUE, 3.6, r=2, drop=2); p.box(278, 193, 84, 24, NIGHT, 4, r=3, drop=2); [p.limb(320+t*43, 203, 5, 320+t*52, 203, 5, BLACK, 3.6, 0) for t in (-1, 1)]; p.box(298, 203, 44, 12, BLACK, 1.6, r=2); c.sight((104, 128, 110, .16), 46, 76, 192, BLACK); c.ball(320, 243, 20); c.rose(320, 289, .98)
    p.box(212, 186, 26, 32, STEEL, 2.6, r=6, drop=2); c.dial('g', 225, 199, 10.6, (-2, 0, 2, 4, 6, 8), 'G', [(.95, 1, R)], 1, False)
    c.dial('kmh', 228, 238, 16, (0, 4, 8, 12, 16), 'KM/H', [(.75, 1, R)], 3); c.height(228, 276, 16, True); c.dial('mach', 268, 236, 13.5, (0, .4, .8, 1.2, 1.6), 'MACH', [(.9, 1, R)], 1); c.dial('ms', 268, 268, 13.5, (-60, -30, 0, 30, 60), 'M/S'); c.clock(272, 298, 11.4)
    c.dial('rpm', 366, 238, 15, (0, 20, 40, 60, 80, 100), 'RPM', [(.9, 1, R)], 1); c.dial('egt', 401, 240, 13.5, (2, 4, 6, 8, 10), 'EGT', [(.85, 1, R)], 1); c.dial('kg', 366, 274, 13.5, (0, .5, 1, 1.5, 2), 'FUEL', [(0, .15, R)], win=1); c.dial('hyd', 398, 274, 11, (0, 1, 2), 'HYD', [(.4, .9, G)]); c.dial('oil', 424, 274, 11, (0, 50, 100), 'OIL', [(.3, .8, G)])
    p.poly([(424, 186), (482, 190), (480, 250), (420, 248)], NIGHT, 4.4); p.disc(452, 218, 28, BLACK, 4, 2, 2); p.disc(452, 218, 24.4, REDDISH, 1.6, .4); c.note('tube', 452, 218, r=23, s='green'); c.key('click', 429, 195, 46, 46); c.sirena(484, 268)
    c.flips([k for k in OLD if k not in ('F', '.', 'F2', 'F1', ',')]+['F', '.', 'F2', 'F1'], 134, 314.6, 6, 32.4, 10.8); c.key(',', 0, 0, 0, 0); c.arms(341, 321, 4, 62, 8.8, 'WEAPONS'); c.turn('9', 432, 328, 6.4, ('1', '2', 'ALL'), 'BOMBS'); c.drum('rounds', 466, 320, 3, 'ROUNDS'); c.stations(452, 344, 4, 34, ''); c.quad(154, 238, 50); c.key('Y', 299, 268, 42, 42); c.lamps(('LOCK', 'SHOOT', 'LAUNCH'), 346, 295, 3, 18.6, 8, NIGHT); c.lamps(('FUEL', 'HIT', 'GEAR'), 408, 295, 3, 18.6, 8, NIGHT); alarm(c, 468.6, 290, 38, 16, ('DROP ALL',)); p.disc(115, 292, 8, RED, 4.4, 1.8, 1.4)
def a6(c, first=False):
    """Two seats side by side, after photographs. You sit on the left, so the middle of the aircraft is well to your right: a console runs between the seats and the bombardier has the wide black board with the orange scope."""
    p = c.p; steel = ramp('2a3036', '59636a', '87929a', 'c0c8ca'); mid = 474; ax = np.abs(sx-mid); hoop(p, 380, 256, 15, CHAR, 3, mid); sides(p, CHAR, WEST); low = (sy > 262) & (sx > 320); p.a[low] = 0; p.zone((low & (sx > 826))*1., CHAR, 4.2-np.clip(sy-271, 0, 90)*.034); p.zone((low & (sx > 826) & (sy < 263.6))*1., CHAR, 7); p.zone((low & (sy > 352))*1., BLACK, 2.2-np.clip(sy-360, 0, 200)*.006)
    # the windscreen: a flat pane before each seat and a post between them
    p.poly([(464, -100), (482, -100), (484, 208), (464, 208)], NIGHT, 3.4); [p.screw(474, -60+i*52, 1.2) for i in range(5)]
    # the shield runs over both halves, higher on the right
    edge = np.where(sx < 424, 207, np.clip(207-(sx-424)*.5, 197, 207))+np.clip(ax/366, 0, 1.1)**6*42; k = (sy > edge) & (ax < 366) & (sy < 372); p.zone(k*1., NIGHT, 3.4-(sy-edge)*.05); p.zone((k & (sy < edge+1.8))*1., NIGHT, 6)
    face = (sy > edge+9) & (ax < 356) & (sy < 372); p.zone(face*1., steel, 3.2-(sy-280)*.003); p.zone((face & (sy < edge+10))*1., steel, 5); p.box(118, 262, 6, 96, steel, 4, r=2, drop=1); [p.screw(121, 268+i*28, 1.3) for i in range(4)]; c.fixed(steel, 3.2)
    c.sight((104, 128, 110, .16), *((40, 88) if first else (48, 74)), 204, NIGHT); p.box(268, 196, 104, 13, NIGHT, 4, r=3, drop=2); p.box(204, 176, 46, 30, NIGHT, 3.4, r=2, drop=2); p.box(208, 180, 38, 15, BLACK, .3, r=1); [p.text(w, 227, y, (190, 190, 176)) for w, y in (('CALL NO', 182.4), ('500', 188.6))]; p.poly([(204, 176), (214, 168), (256, 168), (250, 176)], NIGHT, 4.4)
    c.glassy(276, 214, 88, 62, 5, False, NIGHT, GREENISH); c.note('level', 276, 214, w=88, h=62, s='green'); [p.knob(282+i*19, 285.6, 2.8, i*1.1) for i in range(5)]; c.drum('nm', 302, 292, 3); c.drum('brg', 338, 292, 3); c.arms(282, 312, 5, 46, 8.4, 'WEAPONS'); c.turn('9', 346, 326, 5.6, ('1', '2', 'ALL')); c.stations(334, 344, 5, 34, ''); c.key('Y', 370, 247, 34, 34)
    c.dial('kt', 254, 230, 13, (0, 2, 4, 6, 8), 'KTS', [(.75, 1, R)]); c.height(254, 260, 13); c.dial('ralt', 226, 226, 11, (0, 1, 2, 3, 4, 5), 'RADAR'); c.dial('aoa', 226, 251, 11, (0, 10, 20, 30), 'AOA', [(.7, 1, R)]); c.dial('g', 226, 276, 10.6, (-2, 0, 2, 4, 6, 8), 'G', [(.82, 1, R)], 1); [c.tape(k, 141+i*18, 224, 7, 46, a, b, t) for i, (k, a, b, t) in enumerate((('rpm', 0, 105, 'RPM'), ('egt', 0, 10, 'EGT'), ('ff', 0, 60, 'FF')))]; c.strobe(200, 236, 12) if first else c.rwr(200, 236, .8); c.dial('kfpm', 254, 288, 11.4, (-6, 0, 6), 'VVI'); c.clock(200, 268, 10.4)
    c.ball(387, 232, 13); c.rose(387, 264, .92); c.dial('lb', 387, 297, 12.6, (0, 4, 8, 12, 16), 'FUEL', [(0, .12, R)], 1, win=1); keys = [k for k in ALL if k not in (',', 'R')]+['I', 'Enter']; c.key(',', 0, 0, 0, 0); c.flips(keys, 138, 297.6, 6, 18.2, 9.8); c.lamps(('LOCK', 'SHOOT', 'LAUNCH', 'FUEL', 'HIT', 'GEAR'), 141, 280, 3, 14.6, 7, NIGHT); stripes(p, 364, 314, 38, 16); p.box(367, 317, 32, 10, RED, 2.4, r=1, drop=.6); p.text('DROP ALL', 383, 320.4, (250, 226, 200)); c.key('Backspace', 364, 314, 38, 16); c.lift(262, 326)
    # the narrow column in the middle that carries on down between the seats
    p.box(410, 214, 40, 152, NIGHT, 2.8, r=3, drop=2); p.box(414, 219, 32, 32, BLACK, 3.4, r=4, drop=1); p.disc(430, 235, 12.6, STEEL, 2.4, 1.6); p.disc(430, 235, 10.4, CREAM, 6.6, .4); [p.toggle(418+(i % 3)*12, 262+(i//3)*13, .9, i % 2 > 0) for i in range(6)]; p.box(413, 288, 34, 16, BLACK, 1.8, r=1); p.text('WEATHER', 430, 289.6); p.knob(422, 299, 2.8, 1); p.knob(438, 299, 2.8, 2.2); c.drum('chaff', 420, 310, 2, 'CHF'); c.drum('flares', 440, 310, 2, 'FLR'); [p.knob(418+(i % 3)*12, 339+(i//3)*13, 3.6, i*.7) for i in range(6)]
    # the bombardier's half: one black board, rows of white keys, the round orange scope and knobs everywhere
    p.box(456, 208, 366, 158, NIGHT, 3, r=5, drop=3); [p.disc(464+i*8.4, 214.6, 2.8, RED, 3.2, .8, .4) for i in range(6)]; [p.box(460+a*8, 223+i*8.4, 6, 6, CREAM, 4.4, r=1.6, bevel=.6) for a in (0, 1) for i in range(9)]; [p.disc(484, 226+i*17, 2.8, RED, 3.4, .8, .4) for i in range(4)]
    p.box(492, 210, 122, 93, BLACK, 3.4, r=6, drop=2); [p.box(498+i*13, 212.6, 10, 4, CREAM, 3.8, r=.8, bevel=.5) for i in range(8)]; p.disc(553, 260, 41, STEEL, 2.4, 2.4, 2); p.ring(553, 260, 37.4, 3, (30, 32, 38)); [p.line(553+math.sin(i*math.pi/18)*36.4, 260-math.cos(i*math.pi/18)*36.4, 553+math.sin(i*math.pi/18)*38.6, 260-math.cos(i*math.pi/18)*38.6, .4) for i in range(36)]; p.disc(553, 260, 35, ramp('8a3a08', 'c85e10', 'ee8420', 'ffab4a'), 5, .3); c.note('tube', 553, 260, r=34, s='orange'); c.key('click', 519, 226, 68, 68); [p.knob(500+a*106, 226+b*70, 3, a+b) for a in (0, 1) for b in (0, 1)]
    (p.box(462, 306, 72, 52, BLACK, 3.4, r=4, drop=1), p.disc(498, 332, 23, STEEL, 2.4, 2, 1), p.disc(498, 332, 20, SUIT, 1.3, .3), p.text('DVRI', 474, 309)) if first else (p.box(462, 306, 72, 52, BLACK, 3.4, r=4, drop=1), p.box(468, 311, 60, 42, GREENISH, 1.4, r=2), p.line(498, 326, 498, 338, .5, (150, 180, 160)), p.line(490, 332, 506, 332, .5, (150, 180, 160))); [p.knob(546+(i % 5)*15, 314+(i//5)*15, 4.4, i*.7, PALE if i % 3 == 0 else BLACK) for i in range(15)]
    def keyed(x, y, w, h, word, cols, rows): p.box(x, y, w, h, BLACK, 2.6, r=2, drop=1); p.text(word, x+w/2, y+2.6); [p.box(x+5+i*(w-10)/cols+.6, y+9+j*(h-12)/rows, (w-10)/cols-1.4, (h-12)/rows-1.4, CREAM if (i+j) % 5 else RED, 4, r=.8, bevel=.5) for i in range(cols) for j in range(rows)]
    keyed(622, 213, 62, 40, 'ATTACK', 5, 3); keyed(690, 213, 62, 40, 'NAV', 4, 3); keyed(622, 258, 62, 44, 'PRES POS', 5, 4); keyed(690, 258, 62, 44, 'DATA', 4, 4); p.box(758, 230, 52, 72, BLACK, 2.6, r=2, drop=1); [p.toggle(768+(i % 3)*16, 244+(i//3)*18, 1.1, i % 3 > 0) for i in range(9)]
    p.box(626, 307, 184, 54, BLACK, 2.6, r=2, drop=1); [p.text(w, 650+i*46, 309.6) for i, w in enumerate(('RADAR', 'VIDEO', 'SEARCH', 'RANGE'))]; [p.knob(638+(i % 8)*23, 326+(i//8)*21, 5, i*.9, PALE if i % 4 else BLACK) for i in range(16)]
    # what stands between the seats and before the bombardier: the keys and the small stick that steers the crosshairs, a knee, the console
    p.poly([(646, 366), (716, 366), (742, 470), (640, 470)], steel, 3.4, .012); p.poly([(652, 372), (710, 372), (720, 412), (650, 412)], NIGHT, 3); [p.box(657+i*12+j*.8, 377+j*8.4, 9, 6, CREAM, 4.6, r=1, drop=.6) for i in range(4) for j in range(4)]; p.disc(700, 440, 15, BLACK, 2, 1); p.limb(700, 440, 6, 708, 404, 5, BLACK, 3.4, .2); p.limb(708, 404, 8, 712, 386, 8, BLACK, 4.2, .1); p.disc(708, 383, 2.2, RED, 4.6, 1)
    p.limb(900, 590, 46, 812, 520, 34, SUIT, 4, .8); p.limb(812, 520, 32, 746, 610, 22, SUIT, 2.8, .5)
    q = lambda u, y: (320+u*(y-128), y); p.poly([q(.845, 366), q(1.24, 366), q(1.24, 720), q(.845, 720)], steel, 2.8); [p.line(*q(u, 366), *q(u, 620), 1.6, (150, 160, 166)) for u in (.853, 1.232)]
    for i, (a, b, word) in enumerate(((370, 404, 'RADIO 1'), (410, 462, 'WEATHER'), (469, 536, 'IFF'), (544, 624, 'TACAN'))):
        g = (a-128)/200; p.poly([q(.88, a), q(1.21, a), q(1.21, b), q(.88, b)], NIGHT, 3); p.text(word, *q(1.045, a+3*g), k=max(1, round(g*.8))); [(p.knob if (i+j) % 2 else p.toggle)(*q(.94+j*.105, a+(b-a)*.6), *((3.8*g, i+j*2.1) if (i+j) % 2 else (g,))) for j in range(3)]; [p.screw(*q(u, v), 1.1*g) for u in (.9, 1.19) for v in (a+3*g, b-3*g)]
def mig23(c):
    """After a photograph: turquoise everywhere, a round-topped glass over a deep black hood, dials to both sides and a red counter on the right."""
    p = c.p; c.shell(TEAL, BLACK, 207, 206, EAST, wall=TEAL, bow=(252, 300, 17)); c.sight((90, 80, 130, .17), 54, 60, 200, BLACK, 24); p.box(300, 12, 40, 16, TEAL, 5, r=2, drop=2); p.box(262, 8, 34, 26, TEAL, 4.4, r=4, drop=2); p.disc(279, 20, 6, BLACK, 3, 1)
    for t in (-1, 1): p.box(320+t*67-8, 158, 16, 40, BLACK, 3.4, r=2, drop=2); [p.disc(320+t*67, 168+i*10, 3.4, q, 4, .9, .5) for i, q in enumerate((RED if t < 0 else SUIT, YELLOW, PALE))]
    p.poly([(256, 196), (384, 196), (376, 264), (264, 264)], NIGHT, 3.6); p.box(272, 199, 96, 62, BLACK, 1.8, r=6); p.disc(320, 231, 29, NIGHT, 5, 2, 2); p.disc(320, 231, 25, SUIT, 1.6, .3); c.note('tube', 320, 231, r=24, s='green'); c.key('click', 296, 207, 48, 48); [p.knob(280+a*80, 208+b*44, 3, a+b*2) for a in (0, 1) for b in (0, 1)]; c.drum('nm', 320, 267, 3)
    p.box(256, 284, 128, 17, TEAL, 5, r=2, drop=2); [p.toggle(268+i*13, 293, 1, i % 3 > 0) for i in range(9)]; p.box(258, 286, 17, 13, RED, 3, r=1); p.box(260, 288, 13, 9, BLACK, 3); c.arms(282, 316, 4, 46, 8.8, 'WEAPONS'); c.turn('9', 346, 320, 5.4, ('1', '2', 'ALL')); c.drum('rounds', 346, 332, 3); c.stations(331, 346, 5, 30, ''); c.key('Y', 171, 312, 42, 42)
    p.box(130, 219, 104, 46, NIGHT, 3.2, r=3, drop=1.6); c.flips([k for k in ALL if k not in (',', 'R')], 132, 222.6, 6, 16.6, 9.8); c.key(',', 0, 0, 0, 0); c.dial('aoa', 247, 238, 11, (0, 10, 20, 30), 'AOA', [(.75, 1, R)])
    c.dial('kmh', 152, 285, 14, (0, 4, 8, 12, 16), 'KM/H', [(.85, 1, R)], 3); c.ball(192, 286, 16); c.dial('ms', 233, 282, 12.6, (-60, -30, 0, 30, 60), 'M/S'); c.height(152, 322, 14, True); c.rose(192, 333, 1.05); c.dial('mach', 233, 313, 12, (0, 1, 2, 3), 'MACH', [(.78, 1, R)]); c.dial('g', 233, 342, 11, (-2, 0, 2, 4, 6, 8), 'G', [(.93, 1, R)], 1)
    p.box(396, 180, 48, 25, BLACK, 3.6, r=2, drop=2); p.box(401, 184, 32, 9, BLACK, .3); p.text('ARK-15', 417, 187); p.knob(438, 188, 2.6)
    c.dial('rpm', 400, 236, 13, (0, 20, 40, 60, 80, 100), 'RPM', [(.9, 1, Y)], 1); c.dial('sweep', 432, 235, 12, (16, 30, 44, 58, 72), 'WING'); c.sirena(465, 236); c.clock(495, 236, 10.2); c.dial('egt', 400, 268, 12, (2, 4, 6, 8, 10), 'EGT', [(.85, 1, R)], 1); c.dial('kg', 432, 266, 12, (0, 1, 2, 3, 4), 'FUEL', [(0, .15, R)], 1, win=1); c.lamps(('LOCK', 'SHOOT', 'LAUNCH', 'FUEL', 'HIT', 'GEAR', 'BURN', 'BRAKE'), 450, 262, 3, 17, 8, NIGHT)
    p.box(388, 298, 62, 56, TEAL, 4.8, r=2, drop=1); [p.toggle(396+i%5*11.5, 308+i//5*16, 1.1, i%4>0) for i in range(15)]; c.drum('chaff', 468, 300, 2, 'CHF'); c.drum('flares', 492, 300, 2, 'IR'); alarm(c, 458, 326, 44, 26, ('DROP', 'ALL'))
def mig31(c):
    """After a photograph: turquoise, a wide black box of switches under a round glass, and the engines on tall scales at the right."""
    p = c.p; c.shell(TEAL, BLACK, 207, 206, EAST, wall=TEAL, bow=(276, 296, 21)); posts(p, BLACK, 112, 10, 148, 212, 9); c.sight((150, 104, 66, .15), 84, 40, 200, BLACK, 30)
    for t in (-1, 1): p.poly([(320+t*20, -20), (320+t*30, -20), (320+t*84, 44), (320+t*76, 48)][::t], TEAL, 4.4)
    p.box(254, 199, 132, 60, NIGHT, 3.8, r=4, drop=3); p.box(250, 197, 140, 7, BLACK, 4.6, r=3, drop=2); c.drum('nm', 320, 209, 3); c.key('Y', 172, 268, 46, 46); c.flips([k for k in ALL if k not in (',', 'R')], 259, 223, 7, 17.4, 9.6); c.key(',', 0, 0, 0, 0); p.box(272, 262, 96, 14, TEAL, 4.4, r=3, drop=1.4); [p.screw(284+i*72, 269, 1.8) for i in (0, 1)]; c.page(282, 281, buttons=False, rim=3, tint=DUSK, s='raw')
    c.dial('kmh', 151, 237, 15, (0, 5, 10, 15, 20, 25, 30), 'KM/H', [(.93, 1, R)], 4); c.height(151, 273, 15, True); c.dial('ms', 151, 307, 13, (-100, -50, 0, 50, 100), 'M/S'); c.dial('g', 151, 338, 11.4, (-1, 0, 1, 2, 3, 4, 5, 6), 'G', [(.86, 1, R)], 1); c.ball(195, 240, 18); c.rose(195, 291, 1.2); c.dial('ralt', 194, 337, 12, (0, 3, 6, 9, 12, 15), 'RADAR')
    c.dial('mach', 239, 237, 13, (0, .5, 1, 1.5, 2, 2.5, 3), 'MACH', [(.93, 1, R)], 4); c.dial('aoa', 239, 269, 12.4, (0, 10, 20, 30), 'AOA', [(.7, 1, R)]); c.clock(239, 300, 11.4); alarm(c, 222, 322, 44, 28, ('DROP', 'ALL')); [p.box(178+i*5, 218, 3, 1.6, PALE, 5) for i in range(6)]
    p.box(392, 214, 48, 82, BLACK, 3.2, r=6, drop=2); [c.tape(k, 403+i*21, 226, 7, 60, a, b, t) for i, (k, a, b, t) in enumerate((('rpm', 0, 105, 'RPM'), ('egt', 0, 10, 'EGT')))]
    c.beryoza(462, 236, .8); c.dial('kg', 494, 237, 12.6, (0, 4, 8, 12, 16), 'FUEL', [(0, .12, R)], 1, win=1); c.lamps(('LOCK', 'SHOOT', 'LAUNCH', 'FUEL', 'HIT', 'GEAR', 'BURN', 'BRAKE'), 446, 261, 3, 18, 8, NIGHT); c.dial('hyd', 491, 304, 10.4, (0, 1, 2, 3), 'HYD', [(.4, .9, G)], 1); c.arms(394, 311, 5, 44, 8.6, 'WEAPONS'); c.turn('9', 456, 316, 5.4, ('1', '2', 'ALL')); c.drum('rounds', 456, 330, 3); c.stations(442, 345, 5, 30, ''); c.drum('chaff', 488, 324, 2, 'PASS'); c.drum('flares', 488, 342, 2, 'IR')
def a7(c):
    """After a photograph: black, a box of white knobs under the glass, a round scope above the moving map, and small engine dials down the right side."""
    p = c.p; c.shell(CHAR, NIGHT, 208, 200, WEST, wall=CHAR, bow=(250, 278, 12)); c.sight((150, 118, 50, .14), 88, 46, 204)
    for t in (-1, 1): p.box(320+t*103-6, 130, 12, 72, BLACK, 3.4, r=2, drop=2); [p.box(320+t*103-4.6, 134+i*11, 9.2, 8, PANEL, 2, r=1) for i in range(6)]      # ribbed boxes beside the glass
    p.box(270, 197, 100, 48, NIGHT, 4, r=4, drop=3); [p.knob(282+a*76, 208+b*26, 4.4, a+b*2, PALE) for a in (0, 1) for b in (0, 1)]; [p.toggle(302+i*18, 209, 1.1, i != 1) for i in range(3)]; p.text('SCALES', 302, 215); p.text('TEST', 338, 215); c.drum('nm', 306, 230, 3); c.drum('brg', 336, 230, 3); c.key('Y', 299, 309, 42, 42)
    c.ball(320, 275, 18.6); c.rose(320, 330, 1.1); c.dial('kt', 268, 247, 14, (0, 2, 4, 6, 8), 'KTS', [(.82, 1, R)]); c.height(268, 282, 14, count=True); c.dial('kfpm', 236, 238, 11, (-6, 0, 6), 'VVI'); c.dial('g', 236, 268, 11, (-2, 0, 2, 4, 6, 8), 'G', [(.9, 1, R)], 1); c.strobe(205, 238, 11.6); c.clock(206, 268, 11); c.dial('ralt', 174, 250, 12.6, (0, 1, 2, 3, 4, 5), 'RADAR'); c.dial('aoa', 143, 252, 11, (0, 10, 20, 30), 'AOA', [(.72, 1, R)]); [p.box(136+i*10, 226-i*1.1, 8.4, 6, (PANEL, PALE)[i % 3 == 0], 3, r=1, drop=.6) for i in range(5)]
    c.flips([k for k in ALL if k != 'R']+['I', 'Enter'], 152, 290, 6, 17, 9.8); c.lift(136, 306); alarm(c, 152, 337, 50, 20, ('SALVO JETT',)); c.drum('chaff', 216, 339, 2, 'CHAFF'); c.drum('flares', 242, 339, 2, 'FLARE'); [p.toggle(268+i*9, 316, .9, i % 2 > 0) for i in range(3)]; [p.toggle(268+i*9, 336, .9, i % 2 < 1) for i in range(3)]
    p.box(360, 212, 62, 70, BLACK, 3.6, r=4, drop=2); p.disc(391, 247, 27, ramp('3a2620', '6a4a3c', '94705c', 'c0a08c'), 3.4, 1.8, 1); p.disc(391, 247, 23.4, SUIT, 1.4, .3); c.note('tube', 391, 247, r=23, s='green'); c.key('click', 368, 224, 46, 46); [p.knob(366+a*50, 218+b*58, 2.8, a+b, PALE) for a in (0, 1) for b in (0, 1)]
    c.chart(362, 291, 62, 62); c.lamps(('LOCK', 'SHOOT', 'LAUNCH', 'FUEL', 'HIT', 'GEAR'), 432, 209, 3, 25, 6.4, NIGHT)
    for k, x, y, l, t, a in (('rpm', 444, 238, (0, 20, 40, 60, 80, 100), 'RPM', [(.95, 1, R)]), ('egt', 471, 238, (2, 4, 6, 8, 10), 'TOT', [(.85, 1, R)]), ('ff', 444, 265, (0, 20, 40, 60), 'FF', ()), ('oil', 471, 265, (0, 20, 40, 60, 80, 100), 'OIL', [(.3, .8, G)]), ('hyd', 498, 265, (0, 1, 2, 3), 'HYD', [(.4, .9, G)])): c.dial(k, x, y, 10.6, l, t, a, 1)
    c.dial('lb', 498, 238, 11.4, (0, 4, 8, 12), 'FUEL', [(0, .14, R)], 1, win=1); p.box(432, 281, 82, 20, BLACK, 3, r=2, drop=1); [p.toggle(440+i*13, 292, .9, i % 3 > 0) for i in range(6)]; c.arms(434, 316, 4, 42, 8.8, 'ARMAMENT'); c.turn('9', 496, 320, 5.6, ('1', '2', 'ALL')); c.drum('rounds', 496, 333, 4, 'ROUNDS'); c.stations(480, 348, 6, 32, '')
SKIN = dict(f16=(f16, CHAR, (226, 222, 206)), f14=(f14, NIGHT, (226, 222, 206)), f15=(f15, GREENISH, (232, 230, 216)), mig29=(mig29, MIST, (226, 232, 228)), jf17=(jf17, NIGHT, (210, 226, 214)), su33=(su33, BLUE, (226, 236, 232)), f4=(f4, SILVER, (226, 222, 206)), a4=(a4, SILVER, (232, 230, 216)), mig19=(mig19, STEEL, (232, 234, 224)), a6=(a6, CHAR, (226, 222, 206)), mig23=(mig23, TEAL, (232, 236, 230)), mig31=(mig31, TEAL, (232, 236, 230)), a7=(a7, CHAR, (226, 222, 206)))
import period, warbirds, channelpits, northpits, f104, red; SKIN |= period.SKIN | warbirds.SKIN | channelpits.SKIN; SKIN['b25'] = SKIN.pop('b25'); SKIN |= northpits.SKIN; import glasspits; SKIN |= glasspits.SKIN; import koreapits; SKIN |= koreapits.SKIN; import bigpits; SKIN |= bigpits.SKIN; import latepits; SKIN |= latepits.SKIN; import gulfpits; SKIN |= gulfpits.SKIN; import southpits; SKIN |= southpits.SKIN; import steppepits; SKIN |= steppepits.SKIN; import siegepits; SKIN |= siegepits.SKIN; import sinaipits; SKIN |= sinaipits.SKIN; import rotorpits; SKIN |= rotorpits.SKIN; import patrolpits; SKIN |= patrolpits.SKIN; SKIN |= dict(f104g=(f104.draw, pit.SIDE, pit.INK), j11=(red.pitj11, DARK, MINT), mig21=(red.pit21, TEAL, (236, 236, 226)))      # the first three beside the Hornet, whose rows in sim::AIR come before the F-16
def make(name):
    """Draws one cockpit; gives the picture and what moves in it. Those that show no throttle on the panel get one on the left wall."""
    new = name in ('j11', 'f16', 'f14', 'f15', 'mig29', 'jf17', 'su33', 'mig31', 'f14a') or name in ('kf21', 'fa50', 'chinookf', 'supercobra', 'apache', 'longbow', 'hawkm', 'alligator', 'havoc', 'z10', 'osprey', 'viking', 'p8') or name in glasspits.SKIN and name not in ('a4f', 'a4c'); bare = name in ('f4c', 'f4j', 'f111', 'cf101', 'mig25', 'f117', 'f4g', 'f111f', 'a6', 'a6a', 'mig21pf', 'j20', 'j35ch')      # what sim.rs `modes` says, and those without a gun
    pit.SWITCH['Z'], pit.SWITCH['X'] = (('AIR', 'AIR'), ('GND', 'GROUND')) if new else (('MSL', 'MISSILE') if bare else ('GUN', 'GUNS'), ('BOMB', 'BOMBS'))
    draw, side, ink = SKIN[name]; keep = []; im = dressed(side, ink, lambda p: (keep.append(Cab(p, name)), draw(keep[0]), any(q['k'] == 'quad' for q in keep[0].parts) or keep[0].quad(62, 262, 46, ('AB', 'MIL', 'IDLE') if name not in ('a4', 'a6', 'a6a', 'a7', 'av8b', 'shar', 'a4f', 'a4m', 'a4k', 'a4c', 'f86', 'f80', 'f84', 'f9f', 'f2h', 'f4u4', 'ad4', 'meteor', 'mig15', 'a10', 'f117', 'av8b91', 'gr3', 'etendard', 'pucara', 'a4b', *latepits.SKIN, *steppepits.SKIN, *siegepits.SKIN, 'saar', 'ayit', 'hunter') else ('MIL', 'IDLE')))); return im, dict(parts=keep[0].parts, keys=keep[0].keys)

"""The fixed parts of the F/A-18C cockpit. The game draws everything that moves."""
import math
import numpy as np
from pit import *
DDI = ((158, 224), (386, 224)); MAP = (274, 300)
def draw():
    p = Pit(); ax = np.abs(sx-320); hoop(p, 297, 345, 9, BLACK, 3.2); sides(p, PANEL, ('FUEL', 'EXT LT', 'COMM', 'GEN TIE', 'FCS', 'APU', 'SENSORS', 'ECS', 'INT LT', 'OXYGEN', 'ANTI ICE', 'KY 58', 'DEFOG', 'SIMMODE'))
    top = 209+(ax/200)**6*46; hood = (sy > top) & (ax < 214) & (sy < 372); p.zone(hood*1., BLACK, 3.3-(sy-top)*.07+(np.sin(sx*1.7)*np.sin(sy*2.1))*.35); p.zone((hood & (sy < top+1.6))*1., BLACK, 6.2); p.zone((hood & (np.abs(sy-top-5) < .4) & (sx % 4 < 2.4))*1., PANEL, 4.4)     # a stitched leather hood
    for a, b in ((286, 312), (328, 354)): p.box(a, 201, b-a, 8, BLACK, 3, r=2)
    face = [(150, 222), (490, 222), (506, 262), (512, 360), (128, 360), (134, 262)]; p.poly(face, PANEL, 3.5); p.box(128, 356, 384, 14, PANEL, 2.4)
    for y in (262, 318): p.line(134, y, 506, y, .5, (30, 31, 37))
    for s in (-1, 1):                                    # yellow and black jettison handles
        x = 320+s*175; k = (np.abs(sx-x-s*(sy-246)*.09) < 4.6) & (sy > 246) & (sy < 290); p.shade(np.s_[:, :], ((np.abs(sx-x-1.6-s*(sy-246)*.09) < 5) & (sy > 247) & (sy < 292))*1., .5); p.zone(k*1., YELLOW, 5-np.abs(sx-x-s*(sy-246)*.09)*.5); p.zone((k & ((sx+sy) % 10 < 5))*1., BLACK, 1.6)
    p.disc(100, 285, 9, YELLOW, 4, .6, 1.5); p.disc(100, 285, 7, RED, 4.4, 1.8, 1); p.text('FLARE', 100, 283.6); p.disc(148, 300, 4, YELLOW, 4.6, 1.6, 1)
    p.box(103, 301, 34, 54, PANEL, 2.6, r=2, drop=1); p.box(117.5, 304, 6, 30, BLACK, .3); p.text('UP', 110, 306); p.text('DN', 110, 324); p.text('GEAR', 128.5, 350.5)
    for n, (x, y) in enumerate(DDI):                     # left and right displays with their twenty buttons
        p.box(x-3, y-3, 102, 98, BLACK, 4.1, r=4, drop=2); p.box(x+7, y+7, 82, 78, BLACK, 1.6, r=2)
        for i in range(5):
            for a, b, w, h in ((x+16+i*13, y+1, 9, 5), (x+16+i*13, y+86, 9, 5), (x+.5, y+15+i*13, 5, 9), (x+90.5, y+15+i*13, 5, 9)):
                p.box(a, b, w, h, PANEL, 5.2, r=1.2, drop=.8); p.box(a+1.2, b+1.2, w-2.4, h-2.4, PANEL, 6, False)
        for a, b, t in ((x+4, y+4, 1), (x+92, y+4, 2.3), (x+4, y+88, -.6), (x+92, y+88, .4)): p.knob(a, b, 2.6, t)
        p.box(x+10, y+10, 76, 72, BLACK, .15, False); p.text('BRT', x+88, y+9.2, DULL); p.text('CONT', x+7.5, y+9.2, DULL); p.text(('LEFT DDI', 'RIGHT DDI')[n], x+48, y+91.6, DULL)
    p.box(262, 212.5, 116, 71.5, BLACK, 4, r=3, drop=2); p.box(268, 217, 104, 13, BLACK, .15); p.text('UPFRONT CONTROL', 320, 213.6, DULL)
    for i in range(5):
        for a in (267, 347): p.box(a, 232+i*10, 26, 9.2, BLACK, 1.2, r=1, bevel=.5)
    for i in range(10): p.box(295+i % 2*25, 232+i//2*10, 24, 9.2, BLACK, 2, r=1, bevel=.5)
    p.box(256, 284.6, 128, 14.8, PANEL, 4.2, r=1.5, drop=1); [p.box(259+i*31, 286, 29, 12, BLACK, 1.2, r=1) for i in range(4)]
    x, y = MAP; p.box(x-7, y-1, 106, 70, BLACK, 3.9, r=3, drop=1.6); [p.box(a, y+8+i*12, 4.6, 8, PANEL, 5.2, r=1, drop=.6) for a in (x-5, x+92.5) for i in range(4)]; p.box(x+2, y+3, 88, 58, BLACK, .15)
    p.box(157, 319.5, 99, 39, BLACK, 3.6, r=2, drop=1.4); p.box(162, 323, 56, 32, BLACK, .15); p.box(221, 323, 4.6, 30, BLACK, .2, r=.4); p.knob(239, 332, 5, .9, PALE); p.knob(239, 348, 4, -.7); p.text('ENGINE', 239, 322.4); p.text('BINGO', 239, 340)
    p.box(387, 319.5, 119, 40, PANEL, 2.8, r=2, drop=1.4); p.disc(408, 339, 16.6, BLACK, 3.8, 1, 1.2); p.disc(408, 339, 15, BLACK, .3); p.disc(443, 339, 16.6, BLACK, 3.8, 1, 1.2); p.disc(443, 339, 15, BLACK, .3); p.dial(471, 330, 8, [0]*9, 1, 'KT', square=False); p.dial(471, 350, 8, [0]*10, 1, 'ALT', whole=True, square=False); p.dial(493, 340, 9.4, ('', '', 0, '', ''), 4, 'CLIMB', square=False)
    for a, b in ((137, 312), (137, 352), (382, 356), (503, 324), (258, 356), (503, 266), (137, 266)): p.screw(a, b, 1.4)
    for i, (a, t, c) in enumerate(((158, 'FIRE', RED), (386, 'CAUTION', YELLOW), (468, 'FIRE', RED))): p.box(a, 214.6-(1 if i == 1 else -1), 16, 4.6, c, 2, r=.6); p.text(t, a+8, 215-(1 if i == 1 else -1.6), (255, 214, 170), 1)
    glass(p, [(236, 48), (404, 48), (412, 58), (400, 214), (240, 214), (228, 58)], (10, 40, 34, .35)); p.box(306, 571, 28, 14, YELLOW, 4.6, r=3, drop=2); [p.poly([(309+i*8, 571), (313+i*8, 571), (310+i*8, 585), (306+i*8, 585)], BLACK, 1.4) for i in range(3)]
    return p.save()
if __name__ == '__main__': draw().save('/tmp/claude-1000/s/520374039865/scratchpad/pit18.png')

"""The pilot, in layers: a head and shoulders with everything each air force wore. The game lays them on each other and gives each its colours; `lum` pictures hold only how light a place is."""
import json, math, os, sys
import numpy as np
from PIL import Image
from render import ramp
from pit import Pit, S, sx, sy, BLACK, PANEL, PALE, WEB, YELLOW, GREY
W, H = 104, 128          # units, three dots each; the middle of the face is at 52, 52
LUM = np.repeat((np.linspace(24, 248, 8))[:, None], 3, 1)       # the game reads this as a place on a ramp of eight
RUBBER = ramp('0c0e10', '1f2324', '363b3a', '565c58'); BRASS = ramp('3a2a10', '7a5a22', 'b8924a', 'ead08c'); FUR = ramp('4a3826', '86694a', 'bda27a', 'e8d9b8'); GLASS = ramp('14202a', '2f4a58', '5f8494', 'c3dfe2')
L = {}
def layer(name):
    def add(f): p = Pit(); f(p); L[name] = p.cut(0, 0, W, H); return f
    return add
def orb(p, x, y, a, b, rp, v, dome=2., cut=None, sq=2.):
    """A rounded thing lit from the upper left; `cut` keeps part of it."""
    q = p.win(x-a-1, y-b-1, x+a+1, y+b+1); X, Y = (sx[q]-x)/a, (sy[q]-y)/b; d = (np.abs(X)**sq+np.abs(Y)**sq)**(1/sq); m = (1-d)*min(a, b)*S+.5
    if cut is not None: m = np.where(cut(sx[q], sy[q]), m, 0)
    up = np.sqrt(np.clip(1-d*d, 0, 1)); p.paint(q, m, rp, v+(-X*.8-Y*.9)*dome*.8+(up-.6)*dome-np.where(d > .95, 1.2, 0))
def folds(p, x, y, u, v, k=1.2): p.limb(x, y, k, u, v, k*.4, LUM, 2.2, 0)
def shoulders(p, rp, v=3.6, wide=46, top=92):
    """The upper body, from the neck out of the picture."""
    q = np.s_[:, :]; X = np.abs(sx-52); edge = top+np.clip(X-11, 0, 99)**1.55*.085+np.where(X < 11, (11-X)*-.2, 0); m = (sy > edge) & (X < wide) & (sy < H+2) & (sx > -4) & (sx < W+4); l = v-(sx-52)*.034-np.clip(sy-edge, 0, 3)*-.5-np.clip(sy-edge-6, 0, 40)*.035+np.sin(sx*.55+sy*.23)*np.sin(sy*.31)*.5; p.zone(m*1., rp, l)

# ---- the person
@layer('neck')
def _(p): p.limb(52, 72, 12.4, 52, 98, 14, LUM, 3.0, .1); q = p.win(38, 70, 66, 96); p.shade(q, (np.abs(sx[q]-52) < 13)*np.clip((92-sy[q])/9, 0, 1), .5)
def head(p, jaw, chin, cheek):
    [orb(p, 52+s*22.6, 55, 4.2, 7.4, LUM, 3.6, 1.6) or orb(p, 52+s*22.8, 55.4, 2, 4.4, LUM, 2.2, .6) for s in (-1, 1)]
    q = p.win(24, 18, 80, 90); X, Y = sx[q]-52, sy[q]; half = np.interp(Y, (22, 28, 38, 50, 60, 68, 76, 81+chin, 83.5+chin), (4, 14, 21, 22.4, 21.6+cheek, 19+jaw, 13.6+jaw, 6+jaw*.6, 1)); d = np.abs(X)/half; m = np.where((Y > 22) & (Y < 83.5+chin), (half-np.abs(X))*S*.8+.5, 0)
    l = 4.9+np.sqrt(np.clip(1-d*d, 0, 1))*1.4-X*.05-1-np.clip(Y-66, 0, 30)*.05; l -= np.exp(-((np.abs(X)-9.4)**2/22+(Y-49)**2/9))*1.3; l -= np.exp(-((X-5)**2/3+(Y-60)**2/30))*.8; l += np.exp(-((X+.8)**2/3+(Y-57)**2/60))*1.1; l += np.exp(-((np.abs(X)-12)**2/22+(Y-60)**2/16))*.6; p.paint(q, m, LUM, l-np.where(half-np.abs(X) < 1, 1.2, 0))
    orb(p, 52, 64.6, 4.6, 2.8, LUM, 5, 1.2); [p.disc(52+s*2.5, 66, .9, LUM, 1.6) for s in (-1, 1)]; [p.limb(52, 72.6, 1.5, 52+s*5.6, 73.4, .5, LUM, 3.2, 0) or p.limb(52, 75.2, 1.7, 52+s*4.6, 74.6, .6, LUM, 3.9, 0) or p.limb(52, 73.8, .5, 52+s*6.6, 73.4, .4, LUM, 1.2, 0) for s in (-1, 1)]; p.limb(50, 78.8, .6, 54, 78.8, .6, LUM, 3.4, 0)
layer('head0')(lambda p: head(p, 0, 0, 0)); layer('head1')(lambda p: head(p, 2.6, -.6, .8)); layer('head2')(lambda p: head(p, -1.8, 1.6, -.8))
@layer('eyes')
def _(p): [(orb(p, 52+s*9.4, 53, 4.8, 2.5, PALE, 6, .3), p.line(52+s*9.4-4.8, 51.4, 52+s*9.4+4.8, 51.4, 1.0, (40, 28, 28))) for s in (-1, 1)]
@layer('iris')
def _(p): [p.disc(52+s*9.2, 52.8, 2.2, LUM, 4.6, .8) for s in (-1, 1)]
@layer('pupil')
def _(p): [(p.disc(52+s*9.2, 52.8, 1.1, BLACK, .6), p.disc(51.4+s*9.2, 52, .5, PALE, 7)) for s in (-1, 1)]
@layer('brows')
def _(p): [p.limb(52+s*5, 46.4, 1.0, 52+s*14.4, 45.6, .7, LUM, 3.2, 0) for s in (-1, 1)]
@layer('lash')
def _(p): [p.limb(52+s*5.2, 46.6, .6, 52+s*14.2, 44.6, .5, LUM, 3, 0) or p.line(52+s*13, 51.6, 52+s*15.8, 50.2, .9, (34, 24, 26)) for s in (-1, 1)]
hairline = lambda y, k=0: lambda X, Y: (Y < y+k*np.abs(X-52)) | ((np.abs(X-52) > 20.4) & (Y < 56))
def strands(p, x0, y0, x1, y1, n, bend, v=4.4): [p.limb(x0+(x1-x0)*i/n, y0+abs(i/n-.5)*bend, 1.3, x0+(x1-x0)*(i+.7)/n, y1+abs(i/n-.5)*bend*1.4, .8, LUM, v+(i % 3)*.5, 0) for i in range(n+1)]
@layer('hair_crew')
def _(p): orb(p, 52, 41, 23.4, 19, LUM, 3.4, 1.4, hairline(33, .16))
@layer('hair_short')
def _(p): orb(p, 52, 41, 24.4, 22, LUM, 3.6, 1.8, hairline(34, .12)); strands(p, 34, 28, 70, 34, 11, 9)
@layer('hair_part')
def _(p): orb(p, 52, 40, 24.8, 23, LUM, 3.6, 1.8, hairline(33, .1)); [p.limb(42, 22+i*.6, 1.6, 44+i*4.4, 30+i*1.4+(i > 4)*2, 1.1, LUM, 4+(i % 2)*.8, 0) for i in range(7)]; [p.limb(41, 22, 1.4, 38-i*3, 28+i*4, 1, LUM, 3.4+(i % 2)*.6, 0) for i in range(4)]; p.line(41.6, 20.4, 41, 31, .7, LUM[1])
@layer('hair_wavy')
def _(p): orb(p, 52, 40, 26, 24.4, LUM, 3.2, 1.6, hairline(35, .1)); [orb(p, 33+i*5.4, 26+abs(i-3.5)*2.2, 4.6, 4.4, LUM, 4.2+(i % 2)*.7, 1.8) for i in range(8)]; [orb(p, 32+i*8, 33+abs(i-2.5)*2, 3.8, 3.4, LUM, 3.6+(i % 2), 1.6) for i in range(6)]
@layer('hair_tied')
def _(p): orb(p, 52, 40, 25.4, 23.4, LUM, 3.4, 1.8, hairline(32, .22)); [p.limb(52, 19, 1.4, 52+i*6.2, 34+abs(i)*4.4, 1, LUM, 4+(i % 2)*.7, 0) for i in range(-4, 5)]; [p.limb(52+s*22.6, 46, 2.6, 52+s*23.6, 66, 1.4, LUM, 3.4, .3) for s in (-1, 1)]
@layer('hair_afro')
def _(p): orb(p, 52, 38, 27.5, 26, LUM, 2.8, 1.2, hairline(34, .12)); [orb(p, 52+math.sin(a)*r, 34-math.cos(a)*r*.8, 2.6, 2.4, LUM, 2.6+(i % 3)*.7, 1.2) for r, n in ((22, 13), (15, 9)) for i, a in enumerate(np.linspace(-1.5, 1.5, n))]
moust = lambda p, w, y, r: [p.limb(52, 69.6, r, 52+s*w, y, r*.45, LUM, 3.8, .3) for s in (-1, 1)]
layer('beard_moustache')(lambda p: moust(p, 8.4, 71.6, 2)); layer('beard_handlebar')(lambda p: (moust(p, 11, 70.4, 2.2), [p.limb(52+s*11, 70.4, 1.2, 52+s*15.4, 66.6, .6, LUM, 4, 0) for s in (-1, 1)]))
def full(p, dens, v):
    q = p.win(26, 54, 78, 90); X, Y = np.abs(sx[q]-52), sy[q]; half = np.interp(Y, (54, 60, 68, 76, 81, 86), (22.8, 22.4, 20, 15, 9, 3)); m = (Y < 86) & (X < half) & (Y > 58+np.clip(19-X, 0, 9)*1.05) & ~((X < 7.6) & (Y > 72) & (Y < 77.2)) & (Y > 67.4*(X < 8)); r = np.random.default_rng(4).random(m.shape)
    p.paint(q, m*(r < dens)*1., LUM, v+r*1.6-(sx[q]-52)*.03)
layer('beard_stubble')(lambda p: full(p, .34, 1.6)); layer('beard_full')(lambda p: (full(p, 1, 2.6), moust(p, 9.6, 73, 2.6)))

# ---- on the body
@layer('suit_flight')
def _(p):
    shoulders(p, LUM); [p.poly([(52+s*2, 98), (52+s*13, 88), (52+s*19, 98), (52+s*8, 110)][::s], LUM, 4.6) for s in (-1, 1)]; p.line(52, 106, 52, 128, 1.3, LUM[1]); p.line(52.8, 106, 52.8, 128, .4, LUM[6]); [folds(p, 52+s*30, 104, 52+s*21, 120) for s in (-1, 1)]; [p.box(52+s*21-8, 114, 16, 14, LUM, 3.8, r=1.4, drop=1) for s in (-1, 1)]
@layer('suit_tunic')
def _(p):
    shoulders(p, LUM, 3.4); [p.poly([(52+s*4, 98), (52+s*14, 89), (52+s*22, 104), (52+s*17, 107), (52+s*3, 126)][::s], LUM, 4.8) for s in (-1, 1)]; [p.box(52+s*24-7, 116, 14, 12, LUM, 4, r=1.4, drop=1) for s in (-1, 1)]; [p.box(52+s*34-6, 96.4, 12, 3.6, LUM, 5.4, r=1) for s in (-1, 1)]
@layer('shirt')
def _(p): [p.poly([(52, 101), (52+s*11, 90), (52+s*12, 97), (52+s*3, 112)][::s], LUM, 5.6) for s in (-1, 1)]; p.poly([(49, 98), (55, 98), (56.4, 118), (52, 126), (47.6, 118)], RUBBER, 3.4); p.box(48.6, 96.4, 7, 4.6, RUBBER, 4.4, r=1)
@layer('wings')
def _(p): [p.poly([(32, 111), (32+s*11, 108.4), (32+s*9, 112.8), (32+s*2, 114)][::s], BRASS, 5) for s in (-1, 1)]; p.disc(32, 111.6, 2.4, BRASS, 5.6, 1)
@layer('suit_leather')
def _(p):
    shoulders(p, LUM, 3.2, 47, 90); [folds(p, 52+s*34, 100, 52+s*26, 118) or folds(p, 52+s*24, 100, 52+s*20, 126) for s in (-1, 1)]; [p.poly([(52+s*2, 100), (52+s*13, 86), (52+s*24, 98), (52+s*10, 116)][::s], LUM, 4.4) for s in (-1, 1)]; p.line(52, 108, 52, 128, 1.8, (150, 140, 110)); [p.line(51, 109+i*2, 53, 109+i*2, .5, (60, 54, 44)) for i in range(10)]
@layer('collar_fur')
def _(p): r = np.random.default_rng(2); [orb(p, 52+s*(7+i*2.6)+r.random()*2, 101-i*2.1+r.random()*2+j*5, 4.6, 4, FUR, 4.6+r.random()*1.6-j*.7, 1.6) for s in (-1, 1) for j in (1, 0) for i in range(7)]
@layer('suit_laced')
def _(p):
    shoulders(p, LUM, 3.6); p.box(38, 88, 28, 10, LUM, 4.6, r=4, drop=1); [(p.line(52+s*26, 98, 52+s*24, 128, 2.8, LUM[1]), [p.line(52+s*26-3+i % 2*0, 100+i*3.4, 52+s*26+3, 102+i*3.4, .8, LUM[7]) for i in range(8)]) for s in (-1, 1)]; p.line(52, 98, 52, 128, 1.4, LUM[1]); p.limb(64, 128, 3.4, 58, 112, 3, RUBBER, 3.4, 0)
def vest(p, rp, v): [p.poly([(52+s*5, 104), (52+s*13, 91), (52+s*27, 95), (52+s*27, 130), (52+s*3, 130)][::s], rp, v) for s in (-1, 1)]; [orb(p, 52+s*15.6, 112, 9.4, 18, rp, v+.4, 2.2, None, 2.8) for s in (-1, 1)]
layer('vest_yellow')(lambda p: (vest(p, YELLOW, 4.4), [p.line(40, 108+i*10, 64, 108+i*10, 1.5, (212, 204, 180)) for i in range(2)]))
layer('vest_kapok')(lambda p: (vest(p, LUM, 3.8), [p.box(52+s*15-9, 98+i*8, 18, 7, LUM, 4.4, r=3, drop=.6) for s in (-1, 1) for i in range(4)], p.line(40, 116, 64, 116, 1.6, (206, 196, 168))))
@layer('harness')
def _(p): [p.limb(52+s*12, 91, 2.6, 52+s*18, 130, 2.8, WEB, 4.8, .1) for s in (-1, 1)]; p.limb(34, 119, 2.4, 70, 119, 2.4, WEB, 4.4, .1); p.box(46.6, 114.6, 11, 9, GREY, 5, r=2, drop=1); [p.box(52+s*15.6-3.4, 104, 6.8, 5, GREY, 5.4, r=1, drop=.8) for s in (-1, 1)]
@layer('vest_gear')
def _(p): [p.poly([(52+s*7, 101), (52+s*16, 92), (52+s*25, 96), (52+s*25, 130), (52+s*7, 130)][::s], LUM, 3) for s in (-1, 1)]; [p.box(52+s*16-6.4, 108+i*10, 12.8, 8.6, LUM, 3.8, r=1.2, drop=1) for s in (-1, 1) for i in range(2)]; [orb(p, 52+s*13, 95, 7, 4.4, LUM, 3.6, 2) for s in (-1, 1)]; p.line(66, 108, 66, 98, 1.1, (24, 26, 24))
@layer('scarf')
def _(p): p.limb(37, 90, 5, 52, 99, 6, LUM, 4.4, .9); p.limb(67, 90, 5, 52, 99, 6, LUM, 4.6, .9); p.limb(50, 100, 5, 45, 116, 6, LUM, 4.2, .9); p.limb(55, 100, 4.4, 59, 111, 5, LUM, 3.6, .9)
@layer('dots')
def _(p): [p.disc(*q, .9, PALE, 6.6) for q in ((39, 91), (43, 95), (48, 98), (46, 93), (53, 101), (57, 96), (62, 95), (66, 90), (49, 105), (45, 109), (50, 112), (43, 114), (57, 106), (60, 109))]

# ---- on the head
FACE = lambda X, Y: ~((np.abs(X-52) < np.interp(Y, (36, 44, 60, 74, 84), (15, 19.4, 19, 15.6, 8))) & (Y > 37) & (Y < 84))
@layer('hat_leather')
def _(p):
    orb(p, 52, 51, 27.4, 34, LUM, 3.4, 2, lambda X, Y: FACE(X, Y) & (Y < 84), 2.2); p.line(52, 17.6, 52, 37, .8, LUM[1]); [p.limb(52+s*9, 19, .5, 52+s*13, 37, .5, LUM, 1.8, 0) for s in (-1, 1)]; [(p.disc(52+s*24.6, 56, 8.2, LUM, 2.6, 2, 1), p.disc(52+s*24.8, 56, 5.8, RUBBER, 3, 2)) for s in (-1, 1)]; [p.limb(52+s*21, 66, 2.6, 52+s*9, 85, 2.2, LUM, 3.6, .2) for s in (-1, 1)]; p.box(48.6, 83, 7, 5, BRASS, 4, r=1)
@layer('hat_net')
def _(p): orb(p, 52, 44, 26.4, 27, LUM, 4, 1.8, lambda X, Y: (Y < 38) | (np.abs(X-52) > 21), 2.1); [p.line(29+i*4, 20+abs(i-5.7)*1.7, 29+i*4, 37, .4, LUM[2]) for i in range(12)]; [p.line(30, 22+i*3.4, 74, 22+i*3.4, .4, LUM[2]) for i in range(5)]
@layer('hat_shell')
def _(p):
    orb(p, 52, 47, 30, 34, LUM, 4.6, 2.4, lambda X, Y: ~((np.abs(X-52) < np.interp(Y, (40, 46, 70, 86), (17, 21, 21, 19))) & (Y > 41)) & (Y < 80), 2.3); [p.box(52+s*26.4-3.4, 58, 6.8, 13, GREY, 4, r=2, drop=.6) for s in (-1, 1)]; p.limb(31, 42, 1.3, 73, 42, 1.3, RUBBER, 3.4, 0); [p.limb(52+s*21.4, 44, 1.3, 52+s*21.4, 78, 1.3, RUBBER, 3, 0) for s in (-1, 1)]
@layer('cover')          # the housing of the visor
def _(p): orb(p, 52, 31, 27.4, 15.6, LUM, 4.8, 1.8, lambda X, Y: Y < 38, 2.6); p.limb(27, 38, 1.4, 77, 38, 1.4, LUM, 3, 0); p.disc(52, 20, 2.6, GREY, 4.4, 1.4, .8)
@layer('hat_dome')       # the white Soviet shell over a leather helmet
def _(p): orb(p, 52, 41, 30.6, 27, LUM, 4.8, 2.4, lambda X, Y: Y < 40+np.clip(np.abs(X-52)-20, 0, 20)*1.6, 2.2); p.limb(28, 39.4, 1.5, 76, 39.4, 1.5, RUBBER, 3.6, 0); p.box(42, 14.6, 20, 7, LUM, 5.4, r=3, drop=1)
@layer('hat_full')       # sealed, for the greatest heights
def _(p): orb(p, 52, 52, 34, 38, LUM, 4.8, 2.4, lambda X, Y: ((X-52)/25.4)**2+((Y-55)/27)**2 > 1, 2.2); q = p.win(24, 26, 80, 84); d = np.hypot((sx[q]-52)/25.4, (sy[q]-55)/27); p.paint(q, (np.abs(d-1) < .07)*1., GREY, 5-(sx[q]-52)*.05); p.lay(q, (d < .95)*.12, (190, 220, 235)); p.limb(38, 37, 1.1, 34, 52, .6, GLASS, 7, 0); p.limb(30, 92, 5, 74, 92, 5, GREY, 4, 0)
@layer('hat_jet35')
def _(p): orb(p, 52, 47, 32, 35, LUM, 3.4, 2.2, lambda X, Y: ~((np.abs(X-52) < 20) & (Y > 62)) & (Y < 82), 2.5); [p.poly([(52+s*3, 14), (52+s*9, 14), (52+s*13, 34), (52+s*4, 34)][::s], LUM, 5.4) for s in (-1, 1)]; [p.disc(52+s*24, 30, 2.2, BLACK, 1.4, 1) for s in (-1, 1)]; p.disc(52, 22, 2, BLACK, 1.4, 1)
@layer('cap_peak')
def _(p): orb(p, 52, 23, 33, 11.6, LUM, 4.4, 2, None, 2.4); p.poly([(27, 28), (77, 28), (74.6, 37), (29.4, 37)], RUBBER, 3.4); p.poly([(30, 36), (74, 36), (68, 43), (52, 45.4), (36, 43)], RUBBER, 4.6); orb(p, 52, 29, 5, 4.6, BRASS, 5, 2)
@layer('cap_side')
def _(p): p.poly([(31, 36), (74, 29), (69, 15), (38, 17)], LUM, 4.4); p.poly([(30, 37), (75, 30), (74, 24), (32, 28)], LUM, 5.4); p.disc(64, 27, 2.4, BRASS, 5.4, 1.4)
@layer('cap_ball')
def _(p): orb(p, 52, 33, 25.4, 18, LUM, 4.2, 2, lambda X, Y: Y < 37, 2.2); p.poly([(33, 36), (71, 36), (69, 42), (52, 45.6), (35, 42)], LUM, 4.6); p.disc(52, 16, 1.6, LUM, 5)
@layer('band')
def _(p): p.limb(29.6, 38, 3.4, 74.4, 38, 3.4, PALE, 6, .2); p.disc(52, 38, 2.8, ramp('7a1a1e', 'b3262b', 'c43a30', 'd85a48'), 4.6)
def lenses(p, y, rim, dark=GLASS, v=4): p.limb(28, y+1, 2.2, 76, y+1, 2.2, RUBBER, 3, 0); [(orb(p, 52+s*10.4, y, 10.6, 7.6, rim, 4, 1.6, None, 2.5), orb(p, 52+s*10.4, y, 8.2, 5.4, dark, v, 2.4, None, 2.4), p.limb(48+s*10.4, y-3, .7, 46+s*10.4, y+1, .5, PALE, 7, 0)) for s in (-1, 1)]
layer('goggles_up')(lambda p: lenses(p, 31, BRASS)); layer('goggles_down')(lambda p: lenses(p, 52.6, BRASS, GLASS, 3)); layer('glasses')(lambda p: [(orb(p, 52+s*9.8, 53.6, 8, 6.2, BRASS, 4.6, .6, None, 2.3), orb(p, 52+s*9.8, 53.6, 7.2, 5.4, GLASS, 1.4, 2.2, None, 2.3)) for s in (-1, 1)] and p.line(48, 51.4, 56, 51.4, .9, (190, 150, 80)))
@layer('visor')
def _(p): q = p.win(28, 34, 76, 70); X, Y = sx[q]-52, sy[q]; m = (np.abs(X) < 21.6-np.clip(Y-58, 0, 9)*.7) & (Y > 38) & (Y < 65-np.exp(-(X/6)**2)*7); p.lay(q, m*.94, np.array([24, 26, 34])); p.paint(q, m*1., LUM, 2.4-X*.08-(Y-40)*.09+np.where(np.abs(X+11-(Y-50)*.3) < 2, 2.6, 0)+np.where(np.abs(X+6-(Y-50)*.3) < .8, 1.8, 0))
def mask(p, rp, v): orb(p, 52, 71, 13.4, 13, rp, v, 1.8, None, 2.5); p.poly([(46, 57), (58, 57), (62, 66), (42, 66)], rp, v+.6); [p.limb(52+s*12, 68, 1.6, 52+s*23, 60, 1.6, WEB, 4.6, 0) for s in (-1, 1)]
@layer('mask_rubber')
def _(p): mask(p, RUBBER, 4); p.disc(52, 74, 5.4, GREY, 3.6, 1.6, 1); p.disc(52, 74, 3.2, BLACK, 1.4); [p.limb(52, 80+i*3.4, 4.2, 52+i*.8, 83+i*3.4, 4.2, RUBBER, 3.4+(i % 2)*1.4, 0) for i in range(13)]
@layer('mask_cloth')
def _(p): mask(p, LUM, 3.8); p.disc(52, 73, 6, RUBBER, 3.6, 1.6, 1); [p.line(47.6+i*2.2, 70, 47.6+i*2.2, 76, .7, (150, 150, 144)) for i in range(5)]; p.limb(60, 78, 2.4, 72, 104, 2.4, RUBBER, 3.4, 0)
@layer('mask_loose')     # hangs beside the face on one strap
def _(p): p.limb(76, 62, 1.4, 79, 82, 1.4, WEB, 4.4, 0); orb(p, 80, 91, 8.4, 9.6, RUBBER, 4, 1.8, None, 2.4); p.disc(80, 93, 3.8, GREY, 3.8, 1.4, .8); [p.limb(80-i*1.4, 100+i*3, 3.4, 79-i*1.4, 103+i*3, 3.4, RUBBER, 3.4+(i % 2)*1.4, 0) for i in range(9)]
# painted on a hard helmet
@layer('mark_stripe')
def _(p): q = p.win(20, 10, 84, 40); X, Y = np.abs(sx[q]-52), sy[q]; m = (X < 4.4) & (Y < 37) & (((sx[q]-52)/27)**2+((Y-31)/16)**2 < 1); p.paint(q, m*1., LUM, 5-(Y-20)*.04); m = (X > 6) & (X < 7.6) & (Y < 37) & (((sx[q]-52)/27)**2+((Y-31)/16)**2 < 1); p.paint(q, m*1., LUM, 5)
@layer('mark_star')
def _(p): c = (52, 28.4); pts = [(c[0]+math.sin(i*math.pi/5)*(7.4 if i % 2 == 0 else 2.9), c[1]-math.cos(i*math.pi/5)*(7.4 if i % 2 == 0 else 2.9)) for i in range(10)]; [p.poly([c, pts[2*i-1], pts[2*i], pts[2*i+1]], LUM, 5) for i in range(5)]
@layer('mark_bolts')
def _(p): [(p.poly([(52+s*20, 21), (52+s*11, 29.6), (52+s*16, 29.8)][::-s], LUM, 5), p.poly([(52+s*15, 28.4), (52+s*20, 28.6), (52+s*10, 37)][::-s], LUM, 5)) for s in (-1, 1)]
@layer('mark_checks')
def _(p): [p.box(27+i*4, 30+j*3.6, 4, 3.6, LUM if (i+j) % 2 else RUBBER, 5 if (i+j) % 2 else 2, False, r=0) for i in range(12) for j in range(2)]
@layer('mark_flames')
def _(p): [p.poly([(28+i*8, 37), (36+i*8, 37), (31+i*8+(i % 2)*3, 22+abs(i-2.5)*2.4)], LUM, 5) for i in range(6)]
@layer('patch')          # the ground of the badge on the chest
def _(p): p.disc(72, 112, 7, LUM, 4.6, .8, 1); p.ring(72, 112, 6.6, .8, (24, 24, 28)); p.ring(72, 112, 5.2, .5, (232, 226, 206)); [p.poly([(72, 110.4), (72+s*4.6, 108.6), (72+s*3.6, 112.2), (72, 114)][::s], PALE, 6) for s in (-1, 1)]; p.poly([(71, 109), (73, 109), (72.8, 115.6), (71.2, 115.6)], YELLOW, 5)

def sheet(out):
    n = list(L); c = 9; w, h = L[n[0]].size; im = Image.new('RGBA', (w*c, h*-(-len(n)//c)))
    for i, k in enumerate(n): im.paste(L[k], (i % c*w, i//c*h))
    im.save(out+'pilot.png', optimize=True); json.dump(n, open(out+'pilot.json', 'w')); return im
if __name__ == '__main__': sheet('../assets/').save(sys.argv[1]) if len(sys.argv) > 1 else sheet('../assets/')

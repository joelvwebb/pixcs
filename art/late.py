"""The last aircraft of the war in Europe: the German jets and the rocket, the long-nosed Focke-Wulf, and what the RAF had to catch them. Metres, nose along +x, +y is the right wing."""
from render import Model, ramp, add_ramps
from f18 import oval, loft, leg, wheel
from red import cockpit
import fleet
from fleet import nozzle, legs
from pacific import fuse, upright, mains, guns, shift
from channel import plan, duct, spinner, pipes, paint, emblem, plan_tail, finflash, glassnose, spitfire, bf109, prop4, RAF44, LW44
add_ramps(rlm82=ramp('101c10', '2a4426', '4a6a3a', '7c9462'), rlm81=ramp('1a1512', '3a3026', '5a4c3a', '857660'))
LW45 = ('rlm81', 'rlm76', 'rlm76'); JET = ('rlm82', 'rlm82', 'rlm76'); MOTTLE = dict(rlm81='rlm82', rlm82='rlm81')
def coat(m, mats): return paint(m, mats, MOTTLE.get(mats[0]))
def turbine(m, k, y, z, x0, x1, r, U, D):
    """A Jumo or a BMW in its long pod: a blunt ring in front with the starter in it, and the cone at the back."""
    s = Model(); c = lambda x, q: oval(x, 0, z, q, q, q, 18, 2); d = x0-x1
    loft(s, [c(x0, r*.72), c(x0-.12, r*.86), c(x0-d*.2, r), c(x0-d*.55, r*1.02), c(x0-d*.82, r*.84), c(x1, r*.66)], lambda i, n: U if i < n/2 else D); loft(s, [c(x0, r*.72), c(x0-.45, r*.62)], 'hole', [c(x0-.45, r*.62)]); loft(s, [c(x0+.02, .03), c(x0-.12, .13), c(x0-.5, .17)], 'store')
    nozzle(s, 0, z, [(x1, r*.66), (x1-.12, r*.6), (x1-.18, r*.54)], 'bare'); loft(s, [c(x1+.1, r*.36), c(x1-.2, r*.28), c(x1-.5, .03)], 'soot'); fleet.lines(s, lambda x, g=0: c(x, r*(1.0 if x > x0-d*.6 else .9)+g), (x0-d*.24, x0-d*.62)); m.p += shift(s, y=k*y).p
def shark(m, B, mats, n=20):
    """The three-cornered body of the Messerschmitt: broad and flat below, narrow above."""
    ring = fuse(Model(), B, mats, n, 2.3)
    def lean(x, g=0): r = ring(x, g); zs = [p[2] for p in r]; a, b = min(zs), max(zs); return [(p[0], p[1]*(1.12-.42*(p[2]-a)/max(b-a, .01)), p[2]) for p in r]
    loft(m, [lean(b[0]) for b in B], lambda i, k: mats[0] if i < k/2 else mats[2]); [m.poly(lean(B[i][0]), mats[2]) for i in (0, -1)]; return lean
def me262():
    """Swept, sleek and set low between two pods, with four heavy cannon in the shark's nose."""
    m = Model(); U, S, D = JET
    ring = shark(m, [(5.25, -.12, .05, .06, .06), (5.0, -.1, .2, .2, .22), (4.3, -.06, .42, .42, .42), (3.2, 0, .62, .6, .52), (1.6, .04, .76, .74, .6), (-.4, .06, .76, .74, .6), (-2.4, .1, .54, .58, .5), (-4.2, .18, .28, .34, .3), (-5.35, .24, .06, .1, .1)], JET); fleet.lines(m, ring, (4.35, 2.55, -1.7, -3.9))
    [leg(m, (4.3, s*y, z), (4.75, s*y*.95, z), .035, 'hole') for s in (1, -1) for y, z in ((.17, .16), (.3, .06))]
    cockpit(m, [(1.75, .1, .74), (1.3, .33, 1.06), (.8, .4, 1.2), (-.1, .38, 1.16), (-.7, .26, .96), (-1.0, .16, .8)], .62, [(-.9, .22, .82), (-2.6, .14, .66)], (1.25, .1), U)
    for k in (1, -1):
        w = plan(m, k, [(.6, 1.35, -1.55, -.4, .34), (1.7, 1.0, -1.35, -.33, .3), (2.75, .62, -1.2, -.24, .24), (5.5, -.35, -1.45, -.02, .12), (6.1, -.62, -1.42, .03, .08), (6.25, -.85, -1.3, .04, .04)], U, D, (.76, 3)); emblem(m, 'lw', w[2], (.62, .45), (-2.6, k*.4, .16), .66); turbine(m, k, 2.2, -.62, 1.95, -1.85, .43, U, D); [q.patch(m, .05, .95, .0, .1, 'seam', (1,), .02) for q in w[2:4]]
    loft(m, [ring(-3.3, .012), ring(-3.55, .012)], 'rafred'); plan_tail(m, [(.05, -3.7, -5.05, .72, .14), (1.75, -4.45, -5.2, .72, .08), (1.95, -4.75, -5.15, .72, .04)], U, D); upright(m, (-3.1, 0, .5), (-5.35, 0, .3), (-4.75, 0, 2.0), (-5.55, 0, 1.95), (.16, .06), U, .62); return coat(m, JET)
def me163():
    """The Komet: a fat egg with swept wooden wings, one tall fin, no tailplane, and a rocket."""
    m = Model(); U, S, D = JET
    ring = fuse(m, [(2.55, -.08, .06, .06, .06), (2.3, -.07, .24, .24, .26), (1.7, -.04, .48, .5, .52), (.8, 0, .62, .66, .64), (-.3, .03, .62, .68, .6), (-1.5, .08, .48, .54, .46), (-2.5, .12, .3, .36, .3), (-3.05, .1, .2, .22, .2)], JET); fleet.lines(m, ring, (1.95, .45, -1.35)); spinner(m, 2.5, .08, .16, 'bare', -.08); [leg(m, (2.62, 0, -.08), (2.6, s*.18, -.08+s*.18), .035, 'store') for s in (1, -1)]
    cockpit(m, [(1.35, .12, .6), (.9, .4, .96), (.35, .46, 1.08), (-.35, .4, .98), (-.75, .24, .78)], .46, [(-.7, .26, .76), (-1.8, .14, .56)], (.88,), U)
    for k in (1, -1): w = plan(m, k, [(.5, .95, -1.35, -.12, .32), (2.0, .3, -1.42, -.02, .24), (3.9, -.55, -1.6, .02, .14), (4.45, -.85, -1.65, .0, .08), (4.65, -1.15, -1.62, .0, .04)], U, D, (.78, 2)); emblem(m, 'lw', w[1], (.6, .45), (-1.75, k*.44, .14), .58); guns(m, k, (.78,), .8, -.08, 0, .2)
    nozzle(m, 0, .02, [(-3.05, .19), (-3.2, .16), (-3.24, .14)], 'bare'); upright(m, (-1.55, 0, .45), (-3.15, 0, .3), (-2.55, 0, 1.9), (-3.3, 0, 1.85), (.15, .05), U, .66); m.box((.9, -.12, -.82), (-1.1, .12, -.62), D); return coat(m, JET)
def he162():
    """The People's Fighter: a jet strapped to the back of a tiny body, a high wing with bent tips, two fins."""
    m = Model(); U, S, D = JET
    ring = fuse(m, [(4.3, -.18, .04, .05, .05), (4.05, -.16, .17, .18, .18), (3.2, -.1, .38, .38, .42), (2.0, -.04, .47, .5, .52), (.4, 0, .48, .52, .52), (-1.4, .04, .4, .44, .42), (-3.2, .16, .22, .26, .24), (-4.5, .26, .07, .09, .09)], JET); fleet.lines(m, ring, (3.3, .2, -2.2)); loft(m, [ring(4.3, .012), ring(4.05, .012), ring(3.85, .012)], 'rafred')
    cockpit(m, [(2.75, .1, .4), (2.4, .3, .72), (1.95, .36, .86), (1.4, .35, .84), (1.0, .28, .66)], .34, [(1.05, .28, .66), (.3, .2, .56)], (2.35, 1.55), U); [leg(m, (2.4, s*.36, -.38), (2.75, s*.35, -.38), .035, 'hole') for s in (1, -1)]
    for k in (1, -1): w = plan(m, k, [(.3, .85, -1.05, .46, .24), (1.5, .72, -.9, .53, .2), (3.0, .5, -.68, .62, .13)], U, D, (.76, 1)); plan(m, k, [(3.0, .5, -.68, .62, .13), (3.6, .1, -.7, .3, .05)], U, D, (.76, 0)); emblem(m, 'lw', w[1], (.45, .45), (-2.3, k*.33, .1), .5)
    turbine(m, 0, 0, 1.12, 2.0, -1.75, .42, U, S); m.box((1.0, -.13, .45), (-1.2, .13, .8), U)
    for k in (1, -1): plan(m, k, [(.05, -3.35, -4.35, .36, .13), (1.32, -3.6, -4.35, .74, .08)], U, D, (.62, 0)); upright(m, (-3.4, k*1.32, .1), (-4.55, k*1.32, .1), (-3.7, k*1.32, 1.38), (-4.45, k*1.32, 1.34), (.1, .05), U, .62)
    return coat(m, JET)
def ar234():
    """The first jet bomber: a clean cigar with a glass nose, a high straight wing and two pods."""
    m = Model(); U, S, D = JET
    ring = fuse(m, [(4.7, 0, .56, .58, .58), (3.6, .02, .62, .68, .64), (1.5, .04, .64, .72, .68), (-1.0, .06, .62, .70, .66), (-3.4, .14, .46, .52, .48), (-5.4, .24, .24, .28, .26), (-6.6, .32, .06, .08, .08)], JET); fleet.lines(m, ring, (3.5, 1.4, -1.6, -3.6)); glassnose(m, [(4.72, 0, .56, .58), (5.3, -.03, .47, .48), (5.75, -.07, .31, .32), (6.02, -.1, .1, .1)], U, (5.3, 5.72))
    cockpit(m, [(4.75, .3, .58), (4.3, .36, .82), (3.7, .33, .84), (3.3, .2, .72)], .4, [(3.4, .22, .74), (2.0, .14, .72)], (4.3,), U); leg(m, (4.1, .0, .82), (4.1, 0, 1.12), .05, 'store'); [leg(m, (-3.9, s*.13, -.3), (-4.4, s*.13, -.3), .04, 'hole') for s in (1, -1)]
    for k in (1, -1): w = plan(m, k, [(.45, 1.35, -1.5, .54, .36), (2.7, 1.12, -1.28, .56, .3), (6.4, .55, -.78, .62, .16), (6.95, .3, -.62, .63, .08), (7.15, .0, -.4, .63, .04)], U, D, (.76, 2)); emblem(m, 'lw', w[1], (.62, .45), (-4.1, k*.42, .2), .72); turbine(m, k, 2.55, -.02, 2.15, -1.65, .43, U, D)
    plan_tail(m, [(.08, -4.95, -6.2, .5, .16), (2.2, -5.3, -6.15, .56, .1), (2.55, -5.6, -6.05, .57, .04)], U, D); upright(m, (-4.4, 0, .5), (-6.5, 0, .3), (-5.65, 0, 2.15), (-6.5, 0, 2.1), (.17, .06), U, .62); return coat(m, JET)
def dora():
    """The long-nosed Focke-Wulf: a Jumo behind a round radiator, and a plug in the tail to match."""
    m = Model(); U, S, D = LW45
    ring = fuse(m, [(3.05, -.02, .5, .5, .5), (2.7, -.02, .53, .53, .55), (1.6, 0, .52, .56, .6), (.6, 0, .5, .6, .64), (-.2, .02, .46, .60, .6), (-1.5, .06, .38, .54, .48), (-3.5, .14, .26, .36, .34), (-5.4, .2, .14, .2, .2), (-6.45, .24, .03, .05, .05)], LW45); c = lambda x, r: oval(x, 0, -.02, r, r, r, 20, 2)
    loft(m, [c(3.05, .5), c(3.1, .4)], U); loft(m, [c(3.1, .4), c(2.75, .38)], 'hole', [c(2.75, .38)]); spinner(m, 3.12, .28, .5, 'rlm70', -.02); fleet.lines(m, ring, (2.3, .75, -1.6, -4.2)); [m.box((2.18, min(k*.50, k*.56), -.42+i*.16), (2.32, max(k*.50, k*.56), -.32+i*.16), 'soot') for k in (1, -1) for i in range(5)]; [leg(m, (.7, y, .62), (1.5, y, .58), .03, 'cowlblack') for y in (.12, -.12)]; duct(m, 1.75, 1.05, .56, .1, .14, .16, U)
    cockpit(m, [(.35, .1, .62), (-.05, .34, .94), (-.4, .39, 1.1), (-1.2, .37, 1.06), (-2.1, .2, .78), (-2.5, .1, .62)], .56, [(-2.3, .18, .62), (-3.4, .13, .5)], (-.02,), U)
    for k in (1, -1): w = plan(m, k, [(.5, 1.15, -1.15, -.44, .42), (1.8, 1.0, -1.1, -.34, .36), (4.6, .5, -.72, -.04, .18), (5.1, .3, -.55, .01, .1), (5.25, .1, -.35, .03, .04)], U, D, (.77, 2)); emblem(m, 'lw', w[1], (.72, .45), (-3.0, k*.31, .12), .62); guns(m, k, (.95,), 1.05, -.36, 0, .5); pipes(m, k, 1.95, 6, .46, .08, .19)
    loft(m, [ring(-3.75, .012), ring(-4.1, .012)], 'rafred'); plan_tail(m, [(.08, -5.0, -6.2, .32, .15), (1.6, -5.15, -6.05, .34, .1), (1.83, -5.35, -5.9, .34, .04)], U, D); upright(m, (-4.5, 0, .4), (-6.55, 0, .15), (-5.55, 0, 1.6), (-6.4, 0, 1.55), (.15, .05), U, .6); return coat(m, LW45)
def tempest():
    """A Typhoon with a thin curved wing, a clear bubble and a big fin: the fastest low down."""
    m = Model(); U, S, D = RAF44
    ring = fuse(m, [(3.5, -.05, .42, .40, .55), (3.1, -.08, .48, .45, .82), (2.0, -.05, .52, .54, .84), (.6, 0, .54, .64, .72), (-1, .04, .48, .62, .62), (-3, .1, .34, .46, .44), (-5, .18, .18, .26, .24), (-6.4, .22, .03, .07, .06)], RAF44, sq=2.3); fleet.lines(m, ring, (3.0, 1.3, -1.7)); spinner(m, 3.5, .36, .62, 'skyduck', .0); m.poly(oval(3.52, 0, -.48, .32, .28, .28, 14, 2.4), 'hole'); m.poly(oval(3.53, 0, -.48, .12, .12, .12, 10, 2), 'store')
    cockpit(m, [(.55, .1, .62), (.1, .35, 1.0), (-.35, .39, 1.16), (-1.1, .37, 1.12), (-1.9, .22, .84), (-2.2, .12, .68)], .58, [(-2.1, .2, .68), (-3.6, .12, .5)], (.06,), U)
    for k in (1, -1): w = plan(m, k, [(.55, 1.4, -1.6, -.52, .42), (2.1, 1.36, -1.55, -.48, .38), (4.0, 1.0, -1.25, -.2, .27), (5.4, .5, -.85, .02, .16), (5.95, .15, -.5, .08, .09), (6.12, .0, -.3, .09, .04)], U, D, (.75, 3)); emblem(m, 'raf', w[2], (.45, .45), (-3.3, k*.34, .14), .68, True); guns(m, k, (2.45, 2.75), 1.25, -.46, .03, .22); pipes(m, k, 2.95, 6, .47, .14, .2); duct(m, 1.35, .7, k*.95, -.45, .32, .08, D)
    loft(m, [ring(-4.0, .012), ring(-4.4, .012)], 'skyduck'); plan_tail(m, [(.08, -4.7, -6.2, .3, .16), (1.95, -5.0, -6.1, .3, .1), (2.35, -5.35, -5.9, .3, .04)], U, D); m.poly([(-3.2, 0, .55), (-4.6, 0, 1.0), (-4.6, 0, .3)], U); upright(m, (-4.2, 0, .4), (-6.6, 0, .1), (-5.5, 0, 1.95), (-6.5, 0, 1.88), (.17, .06), U, .56); finflash(m, -5.4, .95, True); return coat(m, RAF44)
def meteor3():
    """The first Meteor squadrons: a short round nose, a hooped canopy, and the tail high out of the blast."""
    m = Model(); U, S, D = RAF44
    ring = fuse(m, [(5.35, -.08, .05, .06, .06), (5.1, -.07, .22, .22, .22), (4.4, -.03, .42, .44, .44), (3.2, .02, .54, .58, .58), (1.4, .06, .56, .66, .62), (-.8, .08, .52, .6, .56), (-3.0, .14, .4, .46, .42), (-5.4, .24, .2, .26, .22), (-6.6, .32, .05, .09, .08)], RAF44); fleet.lines(m, ring, (4.1, 2.2, -.8, -3.2)); [leg(m, (4.3, s*.4, z), (4.95, s*.3, z), .04, 'cowlblack') for s in (1, -1) for z in (.08, -.18)]
    cockpit(m, [(3.55, .1, .56), (3.1, .33, .88), (2.6, .4, 1.08), (1.7, .39, 1.06), (1.0, .28, .92), (.6, .18, .78)], .5, [(.95, .24, .82), (-1.8, .14, .68)], (3.05, 1.9), U)
    for k in (1, -1):
        c = plan(m, k, [(.45, 1.5, -1.7, -.12, .4), (1.9, 1.45, -1.65, -.06, .36)], U, D, (.76, 0)); w = plan(m, k, [(1.9, 1.45, -1.65, -.06, .36), (5.2, .75, -1.15, .2, .2), (6.2, .4, -.85, .28, .1), (6.55, .05, -.55, .3, .04)], U, D, (.76, 1)); turbine(m, k, 2.2, -.06, 2.0, -1.75, .52, U, D); emblem(m, 'raf', w[0], (.68, .45), (-2.6, k*.47, .16), .62, True)
    loft(m, [ring(-3.4, .012), ring(-3.85, .012)], 'skyduck'); plan_tail(m, [(.08, -5.35, -6.55, 1.5, .13), (1.95, -5.7, -6.5, 1.5, .08), (2.3, -6.0, -6.35, 1.5, .04)], U, D); upright(m, (-4.4, 0, .45), (-6.8, 0, .3), (-5.7, 0, 2.45), (-6.6, 0, 2.4), (.15, .06), U, .64); finflash(m, -5.75, .95, True); return coat(m, RAF44)
def skid():
    """The Komet lands on a skid; the two wheels of its trolley fall away after take-off."""
    m = Model(); [leg(m, (x, 0, -.6), (x-.15, 0, -1.02), .06) for x in (.7, -.7)]; m.box((-1.2, -.13, -1.12), (1.0, .13, -1.0), 'bare'); wheel(m, -2.55, 0, -.62, .16, .1); leg(m, (-2.4, 0, -.2), (-2.55, 0, -.62), .05); return m
MODELS = dict(me262=me262, me163=me163, he162=he162, ar234=ar234, fw190d=dora, bf109k=lambda: bf109(LW45, 2), tempest=tempest, spitfire14=lambda: spitfire(RAF44, 2), meteor3=meteor3,
    gear262=lambda: legs(3.7, -.65, 1.25, .42, -.4, 'rlm76', 1.5), gear163=skid, gear162=lambda: legs(3.0, -.55, .82, .33, -.35, 'rlm76', .4), gear234=lambda: legs(3.6, -.7, 1.0, .46, -.5, 'rlm76', .5), gear190d=lambda: mains(1.15, 1.75, .36, (1.85, -.4), -5.3, 'rlm76', w=.2), geartemp=lambda: mains(1.15, 2.35, .42, (2.4, -.5), -5.5, 'medsea', w=.24), gearmet3=lambda: legs(4.0, -.7, 1.55, .4, -.2, 'medsea', 1.5))

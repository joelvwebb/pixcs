"""Other air forces and their squadrons. Works on the finished models: finds where the national markings and the fin are, and lays new ones there."""
import json, math
from functools import partial
from multiprocessing import Pool
import numpy as np
from render import ramp, add_ramps
import font
flat = lambda c: ramp(c, c)
add_ramps(**{'p'+k: flat(v) for k, v in dict(red='b3262b', blue='2b55a0', navy='1c2748', gold='e2b43a', green='2f6b3a', white='e9e8e0', black='1a1a20', orange='d9762c', grey='6d767c', pale='a9b1b4', sky='7fb2d6', maroon='6b2230', purple='56407f', teal='2f7f86').items()})
# colours of whole aircraft that the makers' own schemes do not have
add_ramps(low36=ramp('3d454b', '7b868c', 'a3acb0', 'c9cfd0'), low35=ramp('363f48', '66737d', '8b989f', 'b3bdc0'), norsk=ramp('3a4247', '737d81', '979f9f', 'bcc2bf'), dansk=ramp('232a22', '4a5443', '69735c', '8f977d'), rafgreen=ramp('20291f', '3d4b37', '586850', '7f8d70'), rafgrey=ramp('2a3138', '535e66', '758189', '9ba6aa'), extra=ramp('1d242c', '36424d', '4f5d69', '73818b'), kiwi=ramp('242b1f', '46523a', '647050', '8a946f'), sand=ramp('4b3a2a', '94785a', 'bba07c', 'dcc8a4'), brun=ramp('33261d', '66503d', '8a7054', 'b29a78'), azure=ramp('2b4257', '5a7f9a', '84a8bf', 'b2cdd9'), black1=ramp('0c0d12', '1d2027', '33373f', '555a62'), hafblue=ramp('26333f', '4a6071', '6d8493', '96a9b3'))
DECAL = set('mark starlow royal gold2 scarlet starblue linewhite plagold plared rocblue rocwhite hinowhite hino rafblue rafred rafwhite rafyellow kreuz segno swedeyellow swedecrown acered'.split())
STRIPED = {'rafwhite', 'kreuz'}       # also the stripes of June 1944, which stay
PARTS = dict(f111f=('f111r', 'f111l'), f14=('f14r', 'f14l'), mig23=('f23r', 'f23l'), f14a=('f14ar', 'f14al'), f111=('f111r', 'f111l'), su24=('su24r', 'su24l'), su17=('su17r', 'su17l'), tornado=('torr', 'torl'))

# ---- flat pictures: a list of (points, material), later ones on top, within a circle of radius 1
def disc(r, mat, x=0, y=0, n=16): return ([(x+r*math.cos(i*math.tau/n), y+r*math.sin(i*math.tau/n)) for i in range(n)], mat)
def bar(x0, y0, x1, y1, mat): return ([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], mat)
def ringed(*mats): k = len(mats); return [disc(1-i/k, c) for i, c in enumerate(mats)]
def spike(n, r, q, mat, turn=0):
    p = lambda i, s: (s*math.sin(i*math.pi/n+turn), s*math.cos(i*math.pi/n+turn)); return [([(0, 0), p(2*i-1, q), p(2*i, r), p(2*i+1, q)], mat) for i in range(n)]
def star(r, mat): return spike(5, r, r*.382, mat)
def pixels(rows, mats, wide=2.):
    """A picture from letters, in runs."""
    h = len(rows); w = max(len(r) for r in rows); s = wide/max(w, h); out = []
    for j, r in enumerate(rows):
        i = 0
        while i < len(r):
            k = i
            while k < len(r) and r[k] == r[i]: k += 1
            if r[i] in mats: out.append(bar((i-w/2)*s, (h/2-j)*s, (k-w/2)*s, (h/2-j-1)*s, mats[r[i]]))
            i = k
    return out
LEAF = '....#....|...###...|.#.###.#.|#########|.#######.|..#####..|.#######.|....#....|....#....'.split('|')
ROO = '.........##.|..........##|......####..|....#####...|..######....|##..###.....|......##....|.......##...'.split('|')
KIWI = '...####...|..######..|.########.|.##########|.#######..#|..##.##...|..#..#....|.##.##....'.split('|')
SKULL = '..#####..|.#######.|.#.###.#.|.#..#..#.|.#######.|..##.##..|...###...|#.......#|.##...##.|...###...|.##...##.|#.......#'.split('|')
BIRD = '#.........#|##.......##|.###...###.|.#########.|..#######..|....###....|...##.##...|...#...#...'.split('|')
CAT = '...........#|##........#.|####.....#.|##########..|..########..|..#.#..#.#..|.#..#..#..#.'.split('|')
BOLT = '....##|...##.|..##..|.#####|...##.|..##..|.##...|#.....'.split('|')
SPADE = '....#....|...###...|..#####..|.#######.|#########|#########|.##.#.##.|....#....|...###...'.split('|')
HEART = '.##...##.|####.####|#########|#########|.#######.|..#####..|...###...|....#....'.split('|')
SNAKE = '.###......|#...#.....|#.........|.###...##.|....#.#..#|....#.#..#|.###..#...|......###.'.split('|')
pic = lambda art, mat: pixels(art, {'#': mat})
def stripes(*mats): k = len(mats); return [bar(-1, 1-2*i/k*1, 1, 1-2*(i+1)/k, c) for i, c in enumerate(mats)]
def upright(*mats): k = len(mats); return [bar(-1+2*i/k, -1, -1+2*(i+1)/k, 1, c) for i, c in enumerate(mats)]
def barred(edge, inner, middle=()): return [bar(-2.1, -.36, 2.1, .36, edge), bar(-2, -.27, 2, .27, inner), *([bar(-2, -.09, 2, .09, middle)] if middle else [])]
def sectors(*mats): k = len(mats); return [([(0, 0)]+[(math.sin(math.tau*(i+j/6)/k), math.cos(math.tau*(i+j/6)/k)) for j in range(7)], c) for i, c in enumerate(mats)]
MARKS = dict(saudi=[disc(1, 'pwhite'), disc(.86, 'pgreen'), bar(-.5, -.42, .5, -.3, 'pwhite'), bar(-.07, -.1, .07, .55, 'pwhite'), bar(-.34, .28, .34, .42, 'pwhite')], 
    usa=barred('starblue', 'linewhite', 'scarlet')+[disc(1.06, 'starblue')]+star(.95, 'linewhite'), usalow=[bar(-1.9, -.28, 1.9, .28, 'mark'), disc(1, 'mark')], usa44=barred('starblue', 'linewhite')+[disc(1.06, 'starblue')]+star(.95, 'linewhite'),
    norway=[disc(1, 'pnavy'), disc(.76, 'pwhite'), ([(-.62, .42), (-.62, .14), (.5, .1)], 'pred'), ([(-.62, -.14), (-.62, -.42), (.5, -.1)], 'pred'), bar(-.72, -.09, .7, .09, 'pnavy')], denmark=[disc(1, 'pred'), disc(.5, 'pwhite')], finland=[disc(1, 'pwhite'), disc(.72, 'pblue'), disc(.36, 'pwhite')],
    canada=[disc(1, 'pnavy'), disc(.74, 'pwhite')]+pixels(LEAF, {'#': 'pred'}, 1.15), canadalow=[disc(1, 'mark'), disc(.74, 'low36')]+pixels(LEAF, {'#': 'mark'}, 1.15), holland=sectors('pred', 'pwhite', 'pblue')+[disc(.26, 'porange')], belgium=ringed('pred', 'pgold', 'pblack'), spain=[disc(1, 'pred'), disc(.62, 'pgold'), disc(.24, 'pred')], italy=ringed('pred', 'pwhite', 'pgreen'),
    france=ringed('pred', 'pwhite', 'pblue'), swiss=[disc(1, 'pred'), bar(-.7, -.22, .7, .22, 'pwhite'), bar(-.22, -.7, .22, .7, 'pwhite')], poland=[bar(-.9, -.9, .9, .9, 'pwhite'), bar(-.9, 0, 0, .9, 'pred'), bar(0, -.9, .9, 0, 'pred'), bar(-.72, .0, 0, .72, 'pwhite'), bar(0, -.72, .72, 0, 'pwhite'), bar(0, 0, .72, .72, 'pred'), bar(-.72, -.72, 0, 0, 'pred')],
    australia=[disc(1, 'pnavy'), disc(.72, 'pwhite')]+pixels(ROO, {'#': 'pred'}, 1.2), newzealand=[disc(1, 'pnavy'), disc(.72, 'pwhite')]+pixels(KIWI, {'#': 'pred'}, 1.05), brazil=star(1.2, 'pgreen')+star(.95, 'pgold')+[disc(.56, 'pwhite'), disc(.46, 'pnavy')], argentina=ringed('psky', 'pwhite', 'psky'), kuwait=ringed('pgreen', 'pwhite', 'pred', 'pblack'),
    israel=[disc(1, 'pwhite'), ([(-.62, -.36), (.62, -.36), (0, .72)], 'pblue'), ([(-.62, .36), (.62, .36), (0, -.72)], 'pblue')], japan=[disc(1.08, 'pwhite'), disc(1, 'pred')], korea=barred('pwhite', 'pred', 'pblue')+[disc(1.05, 'pwhite'), ([(math.cos(i*math.pi/10), math.sin(i*math.pi/10)) for i in range(11)], 'pred'), ([(-math.cos(i*math.pi/10), -math.sin(i*math.pi/10)) for i in range(11)], 'pblue')],
    germany=[bar(-1, -.36, 1, .36, 'pwhite'), bar(-.36, -1, .36, 1, 'pwhite'), bar(-1, -.24, 1, .24, 'pblack'), bar(-.24, -1, .24, 1, 'pblack')], greece=ringed('pblue', 'pwhite', 'pblue'), czech=[disc(1, 'pblue')]+[([(0, 0)]+[(math.cos(a+j*math.pi/12), math.sin(a+j*math.pi/12)) for j in range(9)], c) for a, c in ((math.pi*.0, 'pwhite'), (-math.pi*2/3, 'pred'))],
    britain=[disc(1, 'pnavy'), disc(.68, 'pwhite'), disc(.36, 'pred')], britainlow=[disc(1, 'pnavy'), disc(.45, 'pred')], taiwan=[disc(1, 'rocblue')]+spike(12, .86, .5, 'rocwhite')+[disc(.52, 'rocblue'), disc(.42, 'rocwhite')], iraq=[([(0, 1.05), (-1.1, -.78), (1.1, -.78)], 'pblack'), ([(0, .8), (-.88, -.66), (.88, -.66)], 'pgreen'), ([(0, .5), (.17, .2), (0, -.1), (-.17, .2)], 'pred'), ([(0, -.05), (.2, -.33), (0, -.6), (-.2, -.33)], 'pred'), ([(0, -.18), (.11, -.33), (0, -.48), (-.11, -.33)], 'pwhite')], ussr=star(1.15, 'pwhite')+star(.95, 'pred'), russia=star(1.2, 'pred')+star(1.02, 'pwhite')+star(.86, 'pblue')+star(.7, 'pred'), china=[bar(-1.75, -.3, 1.75, .3, 'plagold'), bar(-1.66, -.2, 1.66, .2, 'plared')]+star(1.12, 'plagold')+star(.92, 'plared'),
    ukraine=[disc(1, 'pblue'), disc(.6, 'pgold')], vietnam=[bar(-1.8, -.34, 1.8, .34, 'plagold'), bar(-1.7, -.22, 1.7, .22, 'plared'), disc(1.08, 'plagold'), disc(.98, 'plared')]+star(.8, 'plagold'), pakistan=[disc(1, 'pgreen'), disc(.62, 'pwhite')], sweden=[disc(1, 'swedeyellow'), disc(.86, 'swedeblue')]+[disc(.24, 'swedeyellow', x, y, 8) for x, y in ((-.36, .25), (.36, .25), (0, -.35))], sealow=[disc(1, 'pnavy'), disc(.45, 'pred')],
    japan44=[disc(1.12, 'hinowhite'), disc(1, 'hino')], anzac44=[bar(-1.9, -.3, 1.9, .3, 'pwhite'), disc(1, 'pnavy'), disc(.66, 'pwhite'), disc(.32, 'psky')])
MARKS['france44'] = MARKS['france']; MARKS['jordan'] = ringed('pblack', 'pwhite', 'pgreen')+[([(0, .95), (-.5, 0), (.5, 0)], 'pred')]; MARKS['iran'] = ringed('pgreen', 'pwhite', 'pred'); MARKS['egypt'] = MARKS['syria'] = ringed('pred', 'pwhite', 'pblack'); MARKS['southviet'] = [bar(-2.1, -.36, 2.1, .36, 'pred'), bar(-2, -.27, 2, .27, 'pgold'), disc(1.06, 'pblue')]+star(.95, 'pwhite')
CROSSY = dict(iran=[bar(-1.4, .33, 1.4, 1, 'pgreen'), bar(-1.4, -.33, 1.4, .33, 'pwhite'), bar(-1.4, -1, 1.4, -.33, 'pred')], egypt=[bar(-1.4, .33, 1.4, 1, 'pred'), bar(-1.4, -.33, 1.4, .33, 'pwhite'), bar(-1.4, -1, 1.4, -.33, 'pblack'), ([(0, .24), (.2, 0), (0, -.24), (-.2, 0)], 'pgold')], saudi=[bar(-1.3, -.9, 1.3, .9, 'pgreen'), bar(-.8, .1, .8, .4, 'pwhite'), bar(-.6, -.4, .6, -.25, 'pwhite')], iraq=[bar(-1.4, .33, 1.4, 1, 'pred'), bar(-1.4, -.33, 1.4, .33, 'pwhite'), bar(-1.4, -1, 1.4, -.33, 'pblack')]+[(([(x+dx, y) for x, y in q]), m) for dx in (-.75, 0, .75) for q, m in star(.26, 'pgreen')], denmark=[bar(-1.3, -1, 1.3, 1, 'pred'), bar(-1.3, -.16, 1.3, .16, 'pwhite'), bar(-.56, -1, -.24, 1, 'pwhite')], norway=[bar(-1.3, -1, 1.3, 1, 'pred'), bar(-1.3, -.24, 1.3, .24, 'pwhite'), bar(-.64, -1, -.16, 1, 'pwhite'), bar(-1.3, -.12, 1.3, .12, 'pnavy'), bar(-.52, -1, -.28, 1, 'pnavy')], canada=[bar(-1.4, -.8, 1.4, .8, 'pwhite'), bar(-1.4, -.8, -.75, .8, 'pred'), bar(.75, -.8, 1.4, .8, 'pred')]+pixels(LEAF, {'#': 'pred'}, 1.1), swiss=[bar(-1, -1, 1, 1, 'pred'), bar(-.65, -.2, .65, .2, 'pwhite'), bar(-.2, -.65, .2, .65, 'pwhite')],
    belgium=upright('pblack', 'pgold', 'pred'), france=upright('pblue', 'pwhite', 'pred'), italy=upright('pgreen', 'pwhite', 'pred'), britain=upright('pred', 'pwhite', 'pnavy'), germany=stripes('pblack', 'pred', 'pgold'), spain=[bar(-1, -1, 1, 1, 'pwhite'), ([(-1, -.8), (-.8, -1), (1, .8), (.8, 1)], 'pblack'), ([(-1, .8), (-.8, 1), (1, -.8), (.8, -1)], 'pblack')], kuwait=stripes('pgreen', 'pwhite', 'pred'), australia=upright('pred', 'pwhite', 'pnavy'), argentina=stripes('psky', 'pwhite', 'psky'), brazil=upright('pgreen', 'pgold'), taiwan=stripes(*['pblue', 'pwhite']*3), greece=upright('pblue', 'pwhite', 'pblue'), pakistan=upright('pwhite', 'pgreen'))

# ---- where things are on a model
class Hull:
    def __init__(s, faces, decals):
        t = [(np.array([f['p'][0], f['p'][i], f['p'][i+1]], float), k) for k, f in enumerate(faces) if k not in decals for i in range(1, len(f['p'])-1)]
        s.t = np.array([q for q, _ in t]); s.of = np.array([k for _, k in t]); n = np.cross(s.t[:, 1]-s.t[:, 0], s.t[:, 2]-s.t[:, 0]); s.n = n/np.maximum(np.linalg.norm(n, axis=1), 1e-9)[:, None]
    def hit(s, axis, u, v):
        """Where the line along `axis` through (u, v) meets the hull: positions and slants."""
        i, j = [k for k in range(3) if k != axis]; a, b, c = (s.t[:, q][:, [i, j]] for q in range(3)); d = (b[:, 1]-c[:, 1])*(a[:, 0]-c[:, 0])+(c[:, 0]-b[:, 0])*(a[:, 1]-c[:, 1]); ok = abs(d) > 1e-9; d = np.where(ok, d, 1)
        p = ((b[:, 1]-c[:, 1])*(u-c[:, 0])+(c[:, 0]-b[:, 0])*(v-c[:, 1]))/d; q = ((c[:, 1]-a[:, 1])*(u-c[:, 0])+(a[:, 0]-c[:, 0])*(v-c[:, 1]))/d; k = ok & (p >= -1e-6) & (q >= -1e-6) & (p+q <= 1+1e-6); return (p*s.t[:, 0, axis]+q*s.t[:, 1, axis]+(1-p-q)*s.t[:, 2, axis])[k], abs(s.n[:, axis])[k]
    def side(s, k, x, z):
        y = np.sort(k*s.hit(1, x, z)[0]); y = y[y > 0]; gap = np.nonzero(np.diff(y) > 1.2)[0]      # what stands apart is an engine or a wing tip, not the body
        return None if not len(y) else k*y[gap[0] if len(gap) else -1]
    def level(s, up, x, y, near=None): z, n = s.hit(2, x, y); z = z if near is None else z[abs(z-near) < .5]; return None if not len(z) else up*max(up*z)
def fin(h):
    """The upright tail: straight lines for its front and back edge, and from where to where it goes."""
    P = h.t.reshape(-1, 3); back = P[P[:, 0] < np.quantile(P[:, 0], .3)]; top = back[:, 2].max(); rows = []
    for z in np.arange(top-.06, 0, -.06):
        best = []; run = []
        for x in np.arange(P[:, 0].min(), P[:, 0].min()*.0+1.5, .06):
            y, n = h.hit(1, x, z); y = [(q, m) for q, m in zip(y, n) if q > -.02 and m > .8]; q = max(y)[0] if y else None
            if q is not None and (not run or abs(q-run[-1][1]) < .09): run.append((x, q))
            else: best = max(best, run, key=len); run = [(x, q)] if q is not None else []
        best = max(best, run, key=len)
        if len(best) > 5: rows.append((z, best[0][0], best[-1][0], np.mean([q for _, q in best])))
    # it ends below where the chord jumps, or where the surface leaves the plane of the fin
    keep = []
    for i in range(min(len(rows), 14)):      # a tailplane on the top spoils the first rows
        run = rows[i:i+1]
        for r in rows[i+1:]:
            a = run[-1]
            if r[0] < a[0]-.3 or abs(r[3]-a[3]) > .1 or abs((r[2]-r[1])-(a[2]-a[1])) > (a[2]-a[1])*.12+.12: break
            run.append(r)
        if len(run) > len(keep)*1.3: keep = run
    k = np.array(keep); f = np.polyfit(k[:, 0], k[:, 1], 1) if len(k) > 3 else (0, 0); g = np.polyfit(k[:, 0], k[:, 2], 1) if len(k) > 3 else (0, 0); return f, g, k[-1][0], min(top, k[0][0]+.06), len(k)
class Coat:
    """The new markings of one part."""
    def __init__(s, h, tail=None): s.h, s.tail, s.out, s.k = h, tail, [], 0
    def lay(s, pts, mat, lift): s.out.append((mat, [tuple(p) for p in pts], lift))
    def flat(s, pic, c, axis, sign, r, up=1):
        """A flat picture round `c`, laid against the hull: on a side (axis 1) or on a wing (axis 2)."""
        see = (lambda a, b: s.h.side(sign, a, b)) if axis == 1 else (lambda a, b: s.h.level(sign, a, b, c[2])); a, b = (c[0], c[2]) if axis == 1 else (c[0], c[1]); m = see(a, b)
        if m is None: return
        d = r*.55; g = lambda p, q: next((((see(p, q)-m) / t) for t in [(p-a)+(q-b)] if see(p, q) is not None), None); da = [v for v in (g(a+d, b), g(a-d, b)) if v is not None]; db = [v for v in (g(a, b+d), g(a, b-d)) if v is not None]; da, db = np.mean(da) if da else 0, np.mean(db) if db else 0
        if max(abs(da), abs(db)) > 1.2: return
        i, last = -1, None
        for pts, mat in pic:
            i += mat != last; last = mat; o = .04+.01*min(i, 5); q = []
            for x, y in pts:
                p, w = (x*r*sign*up, y*r) if axis == 1 else (y*r, x*r); f = m+p*da+w*db
                real = see(a+p, b+w); f = real if real is not None and -.4 < sign*(real-f) < .12 else f; q.append((a+p, f+sign*o, b+w) if axis == 1 else (a+p, b+w, f+sign*o))
            s.lay(q, mat, o)
    def at(s, c, z, k, lift, inner=False):
        """A place on the fin: `c` from its front edge to its back edge, `z` from its foot to its top."""
        f, g, z0, z1, _ = s.tail; z = z0+(z1-z0)*z; a, b = np.polyval(g, z), np.polyval(f, z); x = a+(b-a)*c; x2 = a+(b-a)*np.clip(c, .06, .94); y = s.h.side(k, x2, min(z, z1-.07))
        if inner and y is not None: v = s.h.hit(1, x2, min(z, z1-.07))[0]*k; v = v[v > k*y-.5]; y = k*min(v) if k*y > .6 and len(v) else None; k = -k
        return None if y is None else (x, y+k*lift, z)
    def shape(s, pts, mat):
        s.k += 1; o = .024+.004*min(s.k, 9)
        for k, inner in ((1, False), (-1, False), (1, True), (-1, True)):       # two fins have an inside too
            q = [s.at(c, z, k, o, inner) for c, z in pts]
            if None not in q: s.lay(q, mat, o)
    def band(s, a, b, mat, c0=.02, c1=.98):
        cut = [c0]+[c for c in (.12, .4, .72) if c0 < c < c1]+[c1]
        for p, q in zip(cut, cut[1:]): s.shape([(p, a), (q, a), (q, b), (p, b)], mat); s.k -= 1
        s.k += 1
    def badge(s, pic, c, z, size):
        """A picture on the fin, `size` its half height in metres."""
        f, g, z0, z1, _ = s.tail; h = z0+(z1-z0)*z; a, b = np.polyval(g, h), np.polyval(f, h); x = a+(b-a)*c; s.k += 1
        for k in (1, -1): s.flat([(p, m) for p, m in pic], (x, 0, h), 1, k, size)
def words(t, mat):
    """Text as a flat picture, one unit high above and below the middle; returns it with its half width."""
    rows = ['']*7
    for ch in t:
        g = font.G.get(ch, font.G['?']) if ch != ' ' else np.zeros((9, 2), bool); g = g[:7]; rows = [r+''.join('#' if v else '.' for v in np.atleast_1d(l))+'.' for r, l in zip(rows, g)]
    w = max(map(len, rows))-1; rows = [r[:w] for r in rows]; return pixels(rows, {'#': mat}, 2*max(w, 7)/7), w/7
def groups(faces, idx):
    """The old markings, face by face gathered into spots."""
    out = []
    for i in idx:
        p = np.array(faces[i]['p']); lo, hi = p.min(0), p.max(0); hits = [g for g in out if (lo-.03 <= g[1]).all() and (hi+.03 >= g[0]).all()]
        for g in hits: lo, hi = np.minimum(lo, g[0]), np.maximum(hi, g[1])
        ids = [i]+[k for g in hits for k in g[2]]; out = [g for g in out if not any(g is q for q in hits)]+[[lo, hi, ids]]
    return out

def cut(p, axis, step):
    """A flat convex piece in strips no wider than `step`."""
    out = []; lo, hi = p[:, axis].min(), p[:, axis].max(); n = max(1, int(np.ceil((hi-lo)/step-1e-6)))
    for i in range(n):
        q = p
        for at, k in ((lo+(hi-lo)*i/n, 1), (lo+(hi-lo)*(i+1)/n, -1)):
            r = []
            for a, b in zip(q, np.roll(q, -1, 0)):
                u, v = (a[axis]-at)*k, (b[axis]-at)*k
                if u >= -1e-9: r.append(a)
                if (u > 1e-9 and v < -1e-9) or (u < -1e-9 and v > 1e-9): r.append(a+(b-a)*u/(u-v))
            q = np.array(r)
            if len(q) < 3: break
        if len(q) > 2: out.append(q)
    return out
def press(F):
    """The markings of a model laid on its skin, where they were flat plates that sank into a curve or stood off it."""
    idx = [i for i, f in enumerate(F) if f['m'] in DECAL]
    if not idx: return F
    h = Hull(F, set(idx)); gone = set(); new = []
    for lo, hi, ids in groups(F, idx):
        big = max(ids, key=lambda i: np.prod(np.sort(np.ptp(np.array(F[i]['p']), 0))[1:])); p = np.array(F[big]['p']); n = np.cross(p[1]-p[0], p[2]-p[0]); l = np.linalg.norm(n)
        if l < 1e-9: continue
        n = n/l; k = int(np.argmax(abs(n))); c = (lo+hi)/2
        if k == 0 or abs(n[k]) < .8 or (hi-lo)[k] > .35: continue
        a, b = [i for i in range(3) if i != k]; z, _ = h.hit(k, c[a], c[b]); z = z[abs(z-c[k]) < .4]
        if not len(z): continue
        s = (1 if c[1] > 0 else -1) if k == 1 else (1 if c[2] > z.mean() else -1); roof = max(s*z)+(.1 if k == 1 else .3); mid = np.mean(np.concatenate([np.array(F[i]['p'])@n for i in ids])); laid = []
        for i in ids:
            p = np.array(F[i]['p']); o = (p@n-mid)[0]*np.sign(n[k])*s
            if o < -1e-6: continue      # the copy that faces inwards
            for q in cut(p, b if k == 1 else a, .16):
                for r in cut(q, a if k == 1 else b, .4):
                    for v in r:
                        for t in (0, .1, .2, .3, .45, .6):      # a corner past the edge of the skin stays level with the edge
                            z, _ = h.hit(k, v[a]+(c[a]-v[a])*t, v[b]+(c[b]-v[b])*t); z = z[(abs(z-v[k]) < .45) & (s*z < roof)]      # not the engine beside the body
                            if len(z): break
                        if not len(z): break
                        v[k] = s*max(s*z)+s*(.03+o)
                    else: laid.append((F[i], r)); continue
                    laid = None; break
                if laid is None: break
            if laid is None: break
        if laid: gone |= set(ids); new += [dict(f, p=[[round(float(x), 3) for x in v] for v in r]) for f, r in laid]
    return [f for i, f in enumerate(F) if i not in gone]+new

# ---- the squadrons
T, V6, V7, P, B, N, A = 'taiwan', 'vietnam66', 'vietnam72', 'pacific43', 'britain40', 'normandy44', 'arctic75'
def text(s, c, z, size, mat): return ('text', s, c, z, size, mat)
def bands(*a): return [('band', *q) for q in a]
def cap(h, mat): return [('band', h, .97, mat)]
def navy(code, s=.3, mat='mark', z=.42, c=.5): return [text(code, c, z, s, mat)]
def usaf(code, tip, mat='pblack', z=.36, s=.3): return ([('band', .86, .97, tip)] if tip else [])+[text(code, .5, z, s, mat)]
def letters(a, b, mat='pwhite', k=1.): return dict(code=(a, b, mat, k))
def dress(sw, *keys): return {k: sw for k in keys}
CAMO = ('seatan', 'seagreen', 'seadark'); GREY = lambda up, *k: {q: up for q in k}
F104 = lambda up, low=None: dict(silver=up, belly=low or up)
SCHEMES = []
def add(body, nat, unit, wars=(), fin=(), swap=None, **more): SCHEMES.append(dict(body=body, nat=nat, unit=unit, wars=[wars] if isinstance(wars, str) else list(wars), fin=list(fin), swap=swap or {}, **more))

# USA, 1998 and round it
add('f18', None, 'VFA-195 Dambusters', T, bands((.7, .97, 'pgreen'))+navy('NF', c=.36)+[('badge', pic(BIRD, 'pwhite'), .52, .8, .24)])
add('f18', None, 'VFA-192 Golden Dragons', T, bands((.8, .97, 'pblack'), (.72, .79, 'pgold'))+navy('NF', c=.36)+[('badge', pic(SNAKE, 'pgold'), .52, .88, .2)])
add('f18', None, 'VFA-27 Royal Maces', T, bands((.76, .97, 'pblue'), (.7, .75, 'pwhite'))+navy('NF', c=.36))
add('f18', None, 'VMFA-323 Death Rattlers', T, bands((.6, .97, 'pblack'))+[('badge', pic(SNAKE, 'pgold'), .5, .78, .34)]+navy('WS', z=.36, c=.36))
add('f18', None, 'VMFA-232 Red Devils', (), bands((.62, .97, 'pred'))+navy('WT', c=.36)+[('badge', star(1, 'pwhite'), .5, .79, .24)])
add('f18', 'finland', 'Fighter Squadron 31', (), [('badge', pic(CAT, 'mark'), .5, .6, .4)], nose='HN-431')
add('f18', 'swiss', 'Fliegerstaffel 17', (), [('flag', 'swiss', .5, .72, .3)]+[text('J-5011', .36, .3, .13, 'mark')])
add('f18', 'kuwait', '25 Squadron', (), [('flag', 'kuwait', .5, .76, .24)])
add('f14', None, 'VF-154 Black Knights', T, bands((.14, .97, 'pblack'))+[('badge', pic(SPADE, 'pgold'), .5, .7, .26)]+navy('NF', mat='pgold'))
add('f14', None, 'VF-31 Tomcatters', (), bands((.14, .97, 'pred'))+[('badge', pic(CAT, 'pblack'), .5, .68, .36)]+navy('AE', mat='pwhite'))
add('f14', None, 'VF-84 Jolly Rogers', (), bands((.14, .97, 'pblack'), (.9, .97, 'pgold'))+[('badge', pic(SKULL, 'pwhite'), .5, .62, .42)]+navy('AJ', .22, 'pwhite', .28))
add('f16', None, '13th FS Panthers, Misawa', T, usaf('WW', 'pred'))
add('f16', None, '14th FS Samurais, Misawa', T, usaf('WW', 'pgold'))
add('f16', None, '35th FS Pantons, Kunsan', T, usaf('WP', 'pblue'))
add('f16', None, '80th FS Juvats, Kunsan', T, usaf('WP', 'pgold'))
add('f16', None, '64th Aggressors, Nellis', (), usaf('WA', 'pblue'), dict(viper='extra', viperdn='azure'))
add('f16', 'taiwan', '401st Wing, Hualien', T, [text('6637', .5, .4, .2, 'pblack')], dict(viper='low36', viperdn='low36'))
add('f16', 'norway', '331 Squadron, Bodo', (), bands((.86, .97, 'pblue'), (.8, .86, 'pwhite'), (.74, .8, 'pred'))+[text('273', .5, .4, .2, 'pblack')], dict(viper='norsk', viperdn='norsk'))
add('f16', 'norway', '332 Squadron, Rygge', (), bands((.86, .97, 'pblack'), (.8, .86, 'pgold'), (.74, .8, 'pblack'))+[text('664', .5, .4, .2, 'pblack')], dict(viper='norsk', viperdn='norsk'))
add('f16', 'denmark', 'Eskadrille 727, Skrydstrup', (), [('flag', 'denmark', .5, .78, .2), text('E-191', .5, .4, .15, 'pblack')], dict(viper='low36', viperdn='low36'))
add('f16', 'holland', '322 Squadron, Leeuwarden', (), bands((.84, .97, 'porange'))+[text('J-135', .5, .4, .15, 'pblack')], dict(viper='low36', viperdn='low36'))
add('f16', 'belgium', '31 Tiger Squadron', (), [('band', .62, .97, 'pgold')]+[('shape', [(.02, z), (.7, z+.03), (.98, z), (.7, z-.03)], 'pblack') for z in (.67, .75, .83, .91)]+[text('FA-94', .5, .4, .15, 'pblack')])
add('f16', 'israel', '101 Squadron', (), [('rudder', 'pred', 'pwhite', 'pred', 'pwhite', 'pred'), ('band', .86, .97, 'pred')], dict(viper='sand', viperdn='kiwi'))
add('f16', 'greece', '330 Squadron', (), [('flag', 'greece', .5, .78, .2)], dict(viper='hafblue', viperdn='low36'))
add('f15', None, '44th FS Vampire Bats, Kadena', T, usaf('ZZ', 'pblue'))
add('f15', None, '67th FS Fighting Cocks, Kadena', T, usaf('ZZ', 'pred'))
add('f15', None, '27th FS Fighting Eagles', (), usaf('FF', 'pgold'))
add('f15', None, '94th FS Hat in the Ring', (), usaf('FF', 'pblue')+[('badge', ringed('pred', 'pwhite', 'pblue'), .5, .66, .2)])
add('f15', 'japan', '204 Squadron', (), [('badge', pic(BIRD, 'pblue'), .5, .7, .4)])
add('f15', 'israel', '133 Squadron', (), [('badge', pic(BIRD, 'pred'), .5, .66, .46)])
add('a6', None, 'VA-115 Eagles', T, bands((.78, .97, 'pblue'))+navy('NF')+[('badge', pic(BIRD, 'pwhite'), .5, .86, .2)])
add('a6', None, 'VA-196 Main Battery', T, bands((.76, .97, 'porange'), (.7, .75, 'pblack'))+navy('NK'))
add('a6', 'usa', 'VA-34 Blue Blasters', A, bands((.74, .97, 'pblue'))+navy('AB', .36, 'pblack'), dict(upper='gull', lower='snowy'))
add('a6', 'usa', 'VA-75 Sunday Punchers', A, bands((.8, .97, 'pblue'), (.74, .79, 'pgold'))+navy('AC', .36, 'pblack'), dict(upper='gull', lower='snowy'))
# the Starfighter of many flags
add('f104', None, '427th Wing, Ching Chuan Kang', T, [text('4358', .55, .4, .24, 'pblack')], F104('low36'))
add('f104', 'canada', '439 Tiger Squadron', A, [('flag', 'canada', .55, .74, .24), text('104825', .55, .42, .15, 'pblack')], F104('dansk'))
add('f104', 'canada', '421 Red Indian Squadron', A, [('band', .56, .97, 'pred'), ('badge', pic(LEAF, 'pwhite'), .55, .76, .24), text('104756', .55, .42, .15, 'pblack')], F104('silver', 'silver'))
add('f104', 'canada', '417 Squadron, Cold Lake', A, [('flag', 'canada', .55, .74, .24), text('104646', .55, .42, .15, 'pblack')], F104('low35'))
add('f104', 'canada', '434 Bluebird Squadron, Zweibrucken', (), [('band', .84, .97, 'pred'), ('flag', 'canada', .55, .66, .2), text('12839', .55, .42, .17, 'pblack')], F104('silver', 'silver'))
add('f104', 'norway', '331 Squadron, Bodo', A, bands((.8, .97, 'pblue'), (.7, .8, 'pwhite'), (.6, .7, 'pred'))+[text('232', .55, .32, .22, 'pblack')], F104('low36'))
add('f104', 'norway', '334 Squadron, Bodo', A, bands((.7, .97, 'pblue'))+[('badge', pic(BOLT, 'pgold'), .55, .82, .22), text('882', .55, .4, .22, 'pblack')], F104('low36'))
add('f104', 'denmark', 'Eskadrille 726, Aalborg', A, [('flag', 'denmark', .55, .72, .22), text('R-832', .55, .4, .18, 'pwhite')], F104('dansk'))
add('f104', 'germany', 'JG 71 Richthofen', (), [('flag', 'germany', .55, .74, .2), text('R', .55, .42, .3, 'pred')], F104('dansk', 'low36'))
add('f104', 'germany', 'Marineflieger 2, Eggebek', 'europe85', [('flag', 'germany', .55, .74, .2), ('badge', pic(BIRD, 'pwhite'), .55, .44, .3)], F104('extra', 'low36'))
add('f104', 'holland', '323 Squadron, Leeuwarden', (), [text('D-8061', .55, .42, .16, 'pblack'), ('badge', pic(BIRD, 'pred'), .55, .72, .24)], F104('dansk', 'low36'))
add('f104', 'belgium', '350 Squadron, Beauvechain', (), [('flag', 'belgium', .55, .76, .2), text('FX 52', .55, .44, .18, 'pblack')], F104('kiwi', 'low36'))
add('f104', 'italy', '4 Stormo, Grosseto', (), [('flag', 'italy', .55, .78, .2), text('4-10', .55, .42, .22, 'pwhite')], F104('dansk', 'low36'))
add('f104', 'japan', '203 Squadron, Chitose', (), [('badge', star(1, 'pred'), .55, .72, .3)], F104('silver', 'silver'))
add('f104', 'usa', '479th Wing, George', 'nevada', bands((.78, .97, 'pred'), (.7, .77, 'pwhite'))+[text('FG-885', .55, .4, .15, 'pblack')], F104('silver', 'silver'))
# Phantoms
add('f4', None, '34th TFS Rams', V7, usaf('JJ', None, 'pwhite', .42, .34)+cap(.9, 'pblack'))
add('f4', None, '469th TFS Fighting Bulls', V7, usaf('JV', None, 'pwhite', .42, .34)+cap(.9, 'pgreen'))
add('f4', None, '335th TFS Chiefs, Seymour Johnson', (V7,), usaf('SJ', None, 'pwhite', .42, .34)+cap(.9, 'pgreen'))
add('f4', 'usa', '57th FIS Black Knights, Keflavik', A, [('band', .56, .97, 'pwhite')]+[('band', .56+.1*r, .66+.1*r, 'pblack', c/6+.02, c/6+.15) for r in range(4) for c in range(6) if (r+c) % 2 == 0], dress('gull', *CAMO)|dict(snowy='gull'))
add('f4', 'germany', 'JG 71 Richthofen', (), [('flag', 'germany', .55, .72, .2), text('R', .55, .4, .3, 'pred')], dict(seatan='dansk', seagreen='rafgrey', seadark='dansk', snowy='low36'))
add('f4', 'japan', '302 Squadron, Chitose', (), [('badge', pic(BIRD, 'pred'), .5, .55, .5)], dress('gull', *CAMO)|dict(snowy='gull'))
add('f4', 'israel', '201 Squadron', 'yom73', [('rudder', 'pblue', 'pwhite', 'pblue', 'pwhite', 'pblue')], dict(seatan='sand', seagreen='kiwi', seadark='brun', snowy='azure'))
add('f4', 'australia', '1 Squadron, Amberley', (), [('flag', 'australia', .55, .7, .22), ('badge', pic(ROO, 'pwhite'), .55, .4, .3)])
add('f4', 'korea', '151 Squadron, Daegu', (), [('band', .86, .97, 'pred'), text('60-503', .55, .42, .16, 'pblack')], dict(seatan='low36', seagreen='low35', seadark='low35', snowy='low36'))
add('f4c', None, '433rd TFS Satan’s Angels', (V6, V7), usaf('FG', None, 'pwhite', .42, .34)+cap(.9, 'pgreen'))
add('f4c', None, '435th TFS Eagle Squadron', (V7,), usaf('FO', None, 'pwhite', .42, .34)+cap(.9, 'pblue'))
add('f4c', None, '555th TFS Triple Nickel', (V6, V7), usaf('FY', None, 'pwhite', .42, .34)+cap(.9, 'pgreen'))
add('f4c', 'spain', 'Ala 12, Torrejon', (), [('flag', 'spain', .55, .74, .24), text('121-04', .55, .42, .16, 'pwhite')])
for unit, wars, code, tail in (('VF-96 Fighting Falcons', V7, 'NG', bands((.52, .9, 'pblack'))+[('badge', pic(BIRD, 'pgold'), .5, .71, .3)]), ('VF-111 Sundowners', (), 'NL', [('band', .1, .97, 'pwhite')]+[('shape', [(.98, .1), (.02, .1+.17*i), (.02, .18+.17*i)], 'pred') for i in range(5)]), ('VF-51 Screaming Eagles', (), 'NL', bands((.5, .97, 'pblack'))+[('badge', pic(BIRD, 'pred'), .5, .72, .34)]), ('VF-31 Tomcatters', A, 'AC', bands((.44, .97, 'pred'))+[('badge', pic(CAT, 'pblack'), .5, .7, .36)]), ('VF-103 Sluggers', A, 'AA', bands((.8, .97, 'pgold'), (.62, .72, 'pblack')))):
    add('f4j', None, unit, wars, tail+navy(code, .3, 'pwhite' if unit[3:5] == '96' else 'pblack', .28))
add('f4j', 'britain', '43 Squadron Fighting Cocks, Leuchars', A, [('band', .5, .9, 'pblack')]+[('band', .5+.1*r, .6+.1*r, 'pwhite', c/6+.02, c/6+.15) for r in range(4) for c in range(6) if (r+c) % 2 == 0]+[('flag', 'britain', .5, .28, .22)], dict(gull='rafgreen', snowy='low36'))
add('f4j', 'britain', '892 Naval Air Squadron, Ark Royal', A, [('band', .44, .97, 'pred'), ('badge', [disc(1, 'pwhite'), disc(.66, 'pred'), bar(-.34, -1, .34, -.3, 'pred'), bar(-1, -1, -.34, -.75, 'pwhite'), bar(.34, -1, 1, -.75, 'pwhite')], .5, .7, .3)], dict(gull='extra', snowy='snowy'))
# Skyhawks
SKY = lambda a, b, c: dict(dove=a, snowy=b)
add('a4', None, 'VA-163 Saints', V6, bands((.78, .97, 'pblue'))+navy('AH', .34, 'pblack'))
add('a4', None, 'VA-164 Ghost Riders', (V6, V7), bands((.78, .97, 'porange'))+navy('AH', .34, 'pblack'))
add('a4', None, 'VMA-311 Tomcats', (V6, V7), bands((.8, .97, 'pblue'))+navy('WL', .34, 'pblack')+[('badge', pic(CAT, 'pwhite'), .5, .88, .2)])
add('a4', 'usa', 'Blue Angels', (), [text('6', .5, .5, .4, 'pgold')], dict(dove='pblue', snowy='pblue'))
add('a4', 'usalow', 'Fighter Weapons School', (), [('badge', star(1, 'pred'), .5, .6, .3)], dict(dove='azure', snowy='low36'))
add('a4', 'argentina', 'Grupo 5, Villa Reynolds', (), [('flag', 'argentina', .5, .7, .24), text('C-240', .5, .4, .15, 'pgold')], dict(dove='kiwi', snowy='azure'))
add('a4', 'israel', '102 Squadron', 'yom73', [('rudder', 'pred', 'pwhite', 'pred', 'pwhite'), ('badge', pic(CAT, 'pblack'), .4, .5, .3)], dict(dove='sand', snowy='azure'))
add('a4', 'australia', 'VF-805, HMAS Melbourne', (), [('rudder', 'pred', 'pwhite', 'pred', 'pwhite', 'pred'), text('885', .4, .4, .22, 'pblack')])
add('a4', 'newzealand', '75 Squadron, Ohakea', (), [('flag', 'britain', .5, .72, .24), text('NZ6205', .5, .4, .13, 'pblack')], dict(dove='kiwi', snowy='low36'))
add('a4', 'kuwait', '9 Squadron', (), [('flag', 'kuwait', .5, .7, .24)], dict(dove='sand', snowy='low36'))
add('a4', 'brazil', 'VF-1 Falcoes, Sao Paulo', (), [('flag', 'brazil', .5, .72, .22), text('N-1008', .5, .4, .14, 'pblack')], dict(dove='low35', snowy='low36'))
# Navy and Air Force of the sixties and seventies
add('a7', None, 'VA-147 Argonauts', V7, bands((.76, .97, 'pblue'), (.7, .75, 'pgold'))+navy('NG', .34, 'pblack'))
add('a7', None, 'VA-146 Blue Diamonds', V7, bands((.5, .97, 'pblue'))+[('badge', [([(0, 1), (.7, 0), (0, -1), (-.7, 0)], 'pwhite')], .5, .74, .28)]+navy('NG', .3, 'pblack', .28))
add('a7', None, 'VA-195 Dambusters', V7, bands((.72, .97, 'pgreen'))+navy('NH', .34, 'pblack')+[('badge', pic(BIRD, 'pwhite'), .5, .84, .22)])
add('a7', None, 'VA-46 Clansmen', A, bands((.7, .97, 'pred'), (.76, .79, 'pgold'), (.85, .88, 'pblack'))+navy('AB', .34, 'pblack'))
add('a7', None, 'VA-72 Blue Hawks', A, bands((.72, .97, 'pblue'))+navy('AB', .34, 'pblack')+[('badge', pic(BIRD, 'pwhite'), .5, .84, .22)])
add('a7', 'greece', '335 Tiger Squadron, Araxos', (), [('flag', 'greece', .5, .76, .22)], dict(dove='kiwi', snowy='low36'))
for u, c, tip in (('34th TFS Rams', 'JJ', 'pblack'), ('44th TFS Vampires', 'JE', 'pblue'), ('469th TFS Fighting Bulls', 'JV', 'pgreen'), ('333rd TFS Lancers', 'RK', 'pred'), ('354th TFS Bulldogs', 'RM', 'pblue'), ('357th TFS Dragons', 'RU', 'pgold')): add('f105', None, u, (V6, V7), usaf(c, None, 'pwhite', .42, .34)+cap(.9, tip))
for u, c, tip in (('90th TFS Dicemen', 'CB', 'pred'), ('510th TFS Buzzards', 'CE', 'ppurple'), ('531st TFS Ramrods', 'CP', 'pred'), ('352nd TFS Yellow Jackets', 'VM', 'pgold'), ('614th TFS Lucky Devils', 'VP', 'pblue')): add('f100', None, u, (V6, V7), usaf(c, None, 'pwhite', .42, .32)+cap(.9, tip))
add('f100', 'denmark', 'Eskadrille 727, Karup', A, [('flag', 'denmark', .5, .74, .22), text('G-782', .5, .42, .16, 'pwhite')], dress('dansk', *CAMO)|dict(snowy='dansk'))
add('f100', 'denmark', 'Eskadrille 730, Skrydstrup', A, [('flag', 'denmark', .5, .74, .22), text('G-235', .5, .42, .16, 'pwhite'), ('band', .9, .97, 'pred')], dress('dansk', *CAMO)|dict(snowy='dansk'))
add('f100', 'france', 'Escadron 3/11 Corse, Toul', (), [('flag', 'france', .5, .72, .22), text('11-RA', .5, .42, .16, 'pwhite')])
add('a1', None, 'VA-176 Thunderbolts', V6, bands((.78, .97, 'pred'))+navy('AK', .34, 'pblack')+[('badge', pic(BOLT, 'pgold'), .5, .87, .22)])
add('a1', None, '1st SOS Hobos', (V6, V7), usaf('TC', None, 'pwhite', .5, .34), dict(dove='kiwi', snowy='gull'))
add('a1', None, '602nd SOS Fireflies', (V6, V7), usaf('TT', None, 'pwhite', .5, .34), dict(dove='kiwi', snowy='gull'))
add('a1', 'southviet', '514th Squadron, Bien Hoa', (V6, V7), [('rudder', 'pgold', 'pred', 'pgold', 'pred', 'pgold')], dict(dove='low36', snowy='low36'))
add('a6a', None, 'VA-75 Sunday Punchers', V7, bands((.8, .97, 'pblue'), (.74, .79, 'pgold'))+navy('AC', .36, 'pblack'))
add('a6a', None, 'VA-35 Black Panthers', (V6, V7), bands((.74, .97, 'pblack'))+navy('NG', .36, 'pblack'))
add('a6a', None, 'VMA(AW)-242 Bats', (V6, V7), bands((.8, .97, 'pgreen'))+navy('DT', .36, 'pblack'))
add('f104c', None, '435th TFS, Udorn', (V6, V7), [text('FG-928', .55, .42, .15, 'pblack')])
add('f14a', 'usa', 'VF-14 Tophatters', A, bands((.72, .97, 'pred'))+navy('AB', .36, 'pblack')+[('badge', [bar(-.5, -.3, .5, .9, 'pblack'), bar(-1, -.5, 1, -.3, 'pblack')], .5, .84, .22)], dict(black='gull'))
add('f14a', 'usa', 'VF-32 Swordsmen', A, bands((.8, .97, 'pgold'), (.72, .79, 'pblack'))+navy('AB', .36, 'pblack'), dict(black='gull'))
add('f14a', 'usa', 'VF-1 Wolfpack', A, bands((.7, .97, 'pred'), (.62, .69, 'pwhite'))+navy('NK', .36, 'pblack'), dict(black='gull'))
add('f14a', 'usa', 'VF-2 Bounty Hunters', (), [('shape', [(.02, .5), (.98, .8), (.98, .97), (.02, .67)], m) for m in ('pblue',)]+[('shape', [(.02, .55), (.98, .85), (.98, .9), (.02, .6)], 'pwhite')]+navy('NK', .32, 'pblack', .3), dict(black='gull'))
add('f14a', 'usa', 'VF-84 Jolly Rogers', (), bands((.14, .97, 'pblack'), (.9, .97, 'pgold'))+[('badge', pic(SKULL, 'pwhite'), .5, .62, .42)]+navy('AJ', .22, 'pwhite', .28))
add('f14a', 'usa', 'VF-41 Black Aces', (), bands((.76, .97, 'pblack'))+[('badge', pic(SPADE, 'pred'), .5, .62, .22)]+navy('AJ', .3, 'pblack', .34), dict(black='gull'))
for u, tip in (('55th TFS Fighting Fifty-Fifth', 'pblue'), ('77th TFS Gamblers', 'pred'), ('79th TFS Tigers', 'pgold')): add('f111', None, u+', Upper Heyford', A, usaf('UH', tip, 'pwhite', .42, .34))
add('f5', 'norway', '336 Squadron, Rygge', A, bands((.82, .97, 'pgreen'))+[text('897', .5, .42, .2, 'pblack')], body_at=(-3.2, .1, .3))
add('f5', 'norway', '338 Squadron, Orland', A, bands((.82, .97, 'pgold'), (.76, .81, 'pblack'))+[text('566', .5, .42, .2, 'pblack')], body_at=(-3.2, .1, .3))
add('f5', 'canada', '419 Moose Squadron, Cold Lake', A, [('band', .8, .97, 'pred'), ('band', .1, .2, 'pred'), ('flag', 'canada', .5, .6, .18), text('116704', .5, .36, .1, 'pblack')], body_at=(-3.2, .1, .3))
add('f5', 'canada', '433 Escadrille, Bagotville', A, [('flag', 'canada', .5, .72, .18), text('116733', .5, .42, .1, 'pblack')], dict(norgesilver='dansk'), body_at=(-3.2, .1, .3))
add('f5', 'canada', '434 Bluenose Squadron, Cold Lake', A, [('flag', 'canada', .5, .72, .18), text('116741', .5, .42, .1, 'pblack')], dict(norgesilver='low35'), body_at=(-3.2, .1, .3))
add('f5', 'holland', '315 Squadron, Twenthe', (), [text('K-3021', .5, .5, .13, 'pblack')], dict(norgesilver='low35'), body_at=(-3.2, .1, .3))
add('voodoo', 'canada', '416 Lynx Squadron, Chatham', A, [('band', .1, .97, 'pred'), ('badge', pic(LEAF, 'pwhite'), .5, .6, .4)])
add('voodoo', 'canada', '409 Nighthawk Squadron, Comox', A, [('band', .1, .97, 'pblack'), ('badge', pic(BIRD, 'pgold'), .5, .6, .4)])
add('voodoo', 'canada', '425 Alouette Squadron, Bagotville', A, [('band', .1, .97, 'pblue'), ('badge', pic(LEAF, 'pwhite'), .5, .6, .4)])
add('voodoo', 'usa', '119th FIS, Fargo', (), [('band', .5, .97, 'pred'), ('band', .62, .7, 'pwhite')], body_at=(-4.2, .1, .4))
add('draken', None, 'F 1, Vasteras', (), [text('61', .5, .45, .4, 'swedeyellow')])
add('draken', None, 'F 10, Angelholm', (), [text('05', .5, .45, .4, 'porange')])
add('draken', 'finland', 'Fighter Squadron 11, Rovaniemi', (), [text('DK-241', .5, .4, .16, 'pblack')])
add('draken', 'denmark', 'Eskadrille 725, Karup', A, [('flag', 'denmark', .5, .74, .22), text('A-010', .5, .42, .17, 'pwhite')], dict(swedegreen='dansk', swededark='dansk', swedeblue='dansk'))
add('viggen', None, 'F 7, Satenas', (), [text('07', .5, .45, .4, 'pwhite')])
add('viggen', None, 'F 15, Soderhamn', (), [text('32', .5, .45, .4, 'pred')])
# the other side
add('f13', 'finland', 'Fighter Squadron 31, Rissala', A, [text('MG-61', .5, .4, .17, 'pblack')], body_at=(-2.5, .5, .28))
add('bis21', 'finland', 'Fighter Squadron 31, Rissala', (), [text('MG-130', .5, .4, .15, 'pblack')], dict(silver='kiwi', belly='low36'), body_at=(-2.5, .5, .28))
add('bis21', 'poland', '1st Fighter Regiment, Minsk Mazowiecki', (), [('badge', MARKS['poland'], .5, .55, .34)], dict(silver='kiwi', belly='azure'))
add('mig23', 'ussr', '941st Fighter Regiment, Kilpyavr', A, [('badge', MARKS['ussr'], .5, .55, .42)], plain=True)
add('mig23', 'czech', '1st Fighter Regiment, Ceske Budejovice', (), [('badge', MARKS['czech'], .5, .55, .36)])
add('mig23', 'poland', '28th Fighter Regiment, Slupsk', (), [('badge', MARKS['poland'], .5, .55, .36)])
add('mig31', 'ussr', '174th Guards Regiment, Monchegorsk', (), [('badge', MARKS['ussr'], .5, .55, .46)])
add('mig31', 'russia', '712th Regiment, Kansk', (), [('badge', MARKS['russia'], .5, .55, .46)])
add('mig29', 'ussr', '234th Guards Regiment, Kubinka', (), [('badge', MARKS['ussr'], .5, .5, .4)])
add('mig29', 'germany', 'JG 73 Steinhoff, Laage', (), [('flag', 'germany', .5, .7, .22)], dict(fulcrum='low35', fulcrumdn='low36'), body_at=(-1, .1, .3))
add('mig29', 'poland', '1st Squadron, Minsk Mazowiecki', (), [('badge', MARKS['poland'], .5, .5, .34)])
add('mig29', 'ukraine', 'Ukrainian Falcons, Kirovske', (), bands((.5, .97, 'pblue'), (.1, .5, 'pgold')), dict(fulcrum='pblue', fulcrumdn='pgold'))
add('j11', 'russia', 'Russian Knights, Kubinka', (), stripes and bands((.7, .97, 'pwhite'), (.4, .7, 'pblue'), (.1, .4, 'pred')), dict(flank='pblue', flankdn='pwhite', flankdk='pblue'))
add('j11', 'russia', '159th Regiment, Besovets', (), [('badge', MARKS['russia'], .5, .55, .5)])
add('j11', 'ukraine', '831st Brigade, Myrhorod', (), [('badge', MARKS['ukraine'], .5, .55, .4)], dict(flank='low36', flankdn='low36'))
add('su33', 'russia', '279th Regiment, Admiral Kuznetsov', (), [('badge', MARKS['russia'], .5, .66, .4), ('badge', pic(BIRD, 'pwhite'), .5, .3, .4)])
add('jf17', 'pakistan', '26 Squadron Black Spiders, Peshawar', (), [('band', .7, .97, 'pblack'), ('flag', 'pakistan', .5, .46, .2)], body_at=(-3.5, .22, .28))
add('jf17', 'pakistan', '16 Squadron Black Panthers, Kamra', (), [('badge', pic(CAT, 'pblack'), .5, .7, .3), ('flag', 'pakistan', .5, .4, .2)], body_at=(-3.5, .22, .28))
add('mig19', 'pakistan', '23 Squadron Talons', (), [('flag', 'pakistan', .5, .66, .22)], body_at=(-2.6, .1, .32))
add('mig17', 'ussr', 'Soviet Air Force', (), [('badge', MARKS['ussr'], .5, .55, .36)], dict(nvgreen='silver', nvdark='silver'))
# the Pacific
for body, units in dict(f4u=(('VMF-214 Black Sheep', '883', ()), ('VMF-215 Fighting Corsairs', '76', ()), ('VMF-222 Flying Deuces', '590', ())), f6f=(('VF-9, USS Essex', '27', ()), ('VF-33 Hellcats, Ondonga', '13', ()), ('VF-5, USS Yorktown', '5', ())), f4f=(('VMF-121, Guadalcanal', '84', ()), ('VMF-223 Rainbows', '2', ()), ('VC-21, USS Nassau', '18', ())), sbd=(('VMSB-236 Black Panthers', '119', ()), ('VB-5, USS Yorktown', '21', ())), sb2c=(('VB-17, USS Bunker Hill', '31', ()),), tbf=(('VMTB-143 Rocket Raiders', '64', ()), ('VT-17, USS Bunker Hill', '80', ())), p38=(('339th Fighter Squadron', '122', ()), ('431st Fighter Squadron, Satan’s Angels', '112', ()))).items():
    for u, n, _ in units: add(body, None, u, P, [], **(letters('', n) if body == 'f4f' else letters(n, '')))
add('f4u', None, 'VF-17 Jolly Rogers, Ondonga', P, [], **letters('29', ''), cowl=pic(SKULL, 'pwhite'))
add('f4u', 'anzac44', '20 Squadron RNZAF, Bougainville', P, [], dict(midblue='seablue'), **letters('51', ''))
add('f4u', 'britainlow', '1834 Squadron, HMS Victorious', (), [], dict(midblue='extra', seablue='extra', navywhite='skyduck'), **letters('7', 'A'))
add('f6f', 'britainlow', '800 Squadron, HMS Emperor', (), [], dict(midblue='extra', seablue='extra', navywhite='skyduck'), **letters('E', 'H'))
add('f4f', 'britainlow', '881 Squadron, HMS Illustrious', (), [], dict(midblue='extra', seablue='extra', navywhite='skyduck'), **letters('6', 'O'))
add('sbd', 'anzac44', '25 Squadron RNZAF, Piva', P, [], **letters('39', ''))
for u, c, k in (('204th Air Group, Rabaul', 'T2-157', 'pgold'), ('253rd Air Group, Tobera', 'U3-138', 'pwhite'), ('251st Air Group, Rabaul', 'UI-105', 'pwhite'), ('Carrier Zuikaku', 'A1-2-29', 'pwhite')): add('zero', None, u, P, [text(c, .5, .5, .16 if len(c) < 7 else .13, k)])
add('d3a', None, '582nd Air Group, Rabaul', P, [text('T3-216', .5, .5, .15, 'pwhite')]); add('b5n', None, 'Carrier Zuikaku', P, [text('EII-307', .5, .5, .14, 'pwhite')])
# the Channel
for body, war, units in (('spitfire1', B, (('610 Squadron, Biggin Hill', 'DW', 'K'), ('92 Squadron, Pembrey', 'QJ', 'G'), ('19 Squadron, Fowlmere', 'QV', 'H'), ('74 Tiger Squadron, Hornchurch', 'ZP', 'A'), ('602 City of Glasgow Squadron, Westhampnett', 'LO', 'B'))),
    ('hurricane', B, (('303 Kosciuszko Squadron, Northolt', 'RF', 'E'), ('1 Squadron, Tangmere', 'JX', 'B'), ('32 Squadron, Biggin Hill', 'GZ', 'L'), ('56 Squadron, North Weald', 'US', 'N'), ('85 Squadron, Debden', 'VY', 'K'), ('1 Squadron RCAF, Northolt', 'YO', 'A'))),
    ('blenheim', B, (('82 Squadron, Watton', 'UX', 'E'), ('107 Squadron, Wattisham', 'OM', 'J'), ('110 Squadron, Wattisham', 'VE', 'B'))),
    ('spitfire9', N, (('331 Norwegian Squadron', 'FN', 'T'), ('340 Free French Squadron', 'GW', 'B'), ('312 Czechoslovak Squadron', 'DU', 'V'), ('443 Squadron RCAF', '2I', 'D'), ('412 Falcon Squadron RCAF', 'VZ', 'Z'), ('302 Polish Squadron', 'WX', 'L'))),
    ('typhoon', N, (('609 West Riding Squadron', 'PR', 'G'), ('198 Squadron', 'TP', 'E'), ('245 Squadron', 'MR', 'U'), ('440 Squadron RCAF', 'I8', 'P'))),
    ('mosquito', N, (('487 Squadron RNZAF', 'EG', 'R'), ('464 Squadron RAAF', 'SB', 'F'), ('21 Squadron', 'YH', 'G'), ('418 Squadron RCAF', 'TH', 'M')))):
    for u, a, b in units: add(body, None, u, war, [], **letters(a, b, 'pale44' if war == N else 'pale40'))
add_ramps(pale44=flat('b7cdb5'), pale40=flat('a9b0a6'))
for u, a, b, nose in (('335th FS, 4th Group', 'WD', 'C', 'pred'), ('334th FS, 4th Group', 'QP', 'B', 'pred'), ('363rd FS, 357th Group', 'B6', 'Y', 'pgold'), ('362nd FS, 357th Group', 'G4', 'C', 'pgold'), ('487th FS, 352nd Group', 'HO', 'M', 'pblue'), ('328th FS, 352nd Group', 'PE', 'I', 'pblue')): add('p51d', None, u, N, [], dict(rafred=nose), **letters(a, b, 'pblack'))
for u, a, b, nose in (('61st FS, 56th Group', 'HV', 'A', 'pred'), ('62nd FS, 56th Group', 'LM', 'S', 'pgold'), ('63rd FS, 56th Group', 'UN', 'Z', 'pblue'), ('405th FS, 371st Group', '8N', 'B', 'pred'), ('351st FS, 353rd Group', 'YJ', 'X', 'pblack')): add('p47d', None, u, N, [], dict(yellownose=nose), **letters(a, b, 'pblack'))
for u, a, b in (('55th FS, 20th Group', 'KI', 'W'), ('77th FS, 20th Group', 'LC', 'F'), ('79th FS, 20th Group', 'MC', 'O')): add('p38j', None, u, N, [], **letters(a, b, 'pblack', .8))
for body, war, units in (('bf109e', B, (('JG 26 Schlageter, Audembert', '7', 'pgold'), ('JG 53 Ace of Spades, Rennes', '5', 'pred'), ('JG 2 Richthofen, Beaumont', '3', 'pgold'), ('JG 54 Green Heart, Campagne', '12', 'pwhite'))), ('bf109g', N, (('JG 26 Schlageter', '3', 'pgold'), ('JG 3 Udet', '10', 'pwhite'), ('JG 53 Ace of Spades', '9', 'pgold'))), ('fw190a', N, (('JG 26 Schlageter', '13', 'pblack'), ('JG 2 Richthofen', '7', 'pwhite'), ('JG 1 Oesau', '5', 'pred'))), ('fw190f', N, (('SG 4', '6', 'pwhite'), ('SKG 10', '14', 'pblack')))):
    for u, n, k in units: add(body, None, u, war, [], **letters(n, '', k), cowl={'JG 53': pic(SPADE, 'pblack'), 'JG 54': pic(HEART, 'pgreen')}.get(u[:5]))
for body, units in dict(bf110=(('ZG 26 Horst Wessel', '3U', 'HL'), ('ZG 76 Shark Group', 'M8', 'GP'), ('Test Group 210', 'S9', 'HK')), ju87=(('StG 77', 'S2', 'AN'), ('StG 1', 'J9', 'BL'), ('StG 2 Immelmann', 'T6', 'KM')), ju88=(('KG 30 Eagles', '4D', 'AD'), ('KG 51 Edelweiss', '9K', 'EL'), ('LG 1', 'L1', 'GK'))).items():
    for u, a, b in units: add(body, None, u, B, [], **letters(a, b, 'pblack'))

# The heavies. An American group wore a letter in a shape on the fin.
SHAPE = dict(tri=[(0, 1), (-.95, -.75), (.95, -.75)], square=[(-.85, .85), (-.85, -.85), (.85, -.85), (.85, .85)], round=[(math.cos(i*math.tau/14), math.sin(i*math.tau/14)) for i in range(14)])
group = lambda shape, l: [('badge', [(SHAPE[shape], 'pblack')], .5, .62, .3), text(l, .5, .62, .17, 'pwhite')]
for u, shape, l, a, b in (('322nd BS, 91st Group', 'tri', 'A', 'LG', 'V'), ('351st BS, 100th Group', 'square', 'D', 'EP', 'K'), ('358th BS, 303rd Group', 'tri', 'C', 'VK', 'B'), ('532nd BS, 381st Group', 'tri', 'L', 'VE', 'N')): add('b17', None, u, N, group(shape, l), **letters(a, b, 'pblack', .8))
for u, shape, l, a, b, w in (('66th BS, 44th Group', 'round', 'A', 'QK', 'J', N), ('328th BS, 93rd Group', 'round', 'B', 'GO', 'C', N), ('424th BS, 307th Group Long Rangers', 'round', 'LR', '', '', P), ('31st BS, 5th Group Bomber Barons', 'square', 'V', '', '', P)): add('b24', None, u, w, group(shape, l), **(letters(a, b, 'armygrey', .8) if a else {}))
for body, units in dict(lancaster=(('617 Squadron Dambusters', 'AJ', 'G'), ('101 Squadron', 'SR', 'B'), ('9 Squadron', 'WS', 'J'), ('460 Squadron RAAF', 'AR', 'G'), ('300 Squadron, Polish', 'BH', 'E')), halifax=(('466 Squadron RAAF', 'HD', 'N'), ('76 Squadron', 'MP', 'L'), ('420 Squadron RCAF', 'PT', 'W'), ('346 Squadron Guyenne', 'H7', 'D'))).items():
    for u, a, b in units: add(body, None, u, N, [], **letters(a, b, 'pred'))
for body, units in dict(he111=(('KG 55 Greif', 'G1', 'BL'), ('KG 26 Loewen', '1H', 'KP'), ('KG 53 Legion Condor', 'A1', 'HN')), do17=(('KG 76', 'F1', 'FH'), ('KG 2 Holzhammer', 'U5', 'BL'), ('KG 3 Blitz', '5K', 'AR'))).items():
    for u, a, b in units: add(body, None, u, B, [], **letters(a, b, 'pblack'))

# The last winter over Germany: the stripes of June are painted over
G5 = 'germany45'; PLAIN, BARE = dict(navywhite='oceangrey', kreuz='oceangrey'), dict(navywhite='silver', kreuz='silver')
for body, units in dict(me262=(('JG 7 Nowotny, Brandenburg-Briest', '13', 'pgreen'), ('KG 51 Edelweiss, Rheine', '5', 'pblack'), ('JV 44, Munich-Riem', '3', 'pwhite'), ('Kommando Nowotny, Achmer', '8', 'pwhite')), me163=(('JG 400, Brandis', '14', 'pwhite'), ('JG 400, second group', '3', 'pgold')), he162=(('JG 1 Oesau, Leck', '1', 'pwhite'), ('JG 1, second group', '23', 'pgold')), ar234=(('KG 76, Achmer', 'F1', 'MT'), ('KG 76, Rheine', 'F1', 'DR')), fw190d=(('JG 26 Schlageter', '15', 'pblack'), ('JG 2 Richthofen', '4', 'pgold'), ('JG 54 Green Heart', '7', 'pwhite'), ('JV 44, airfield guard', '1', 'pred')), bf109k=(('JG 27 Afrika', '6', 'pwhite'), ('JG 77 Ace of Hearts', '11', 'pgold'), ('JG 53 Ace of Spades', '1', 'pblack')), bf109g=(('JG 300 Wild Boar', '14', 'pred'), ('JG 11', '2', 'pgold')), fw190a=(('JG 4', '10', 'pwhite'), ('JG 301', '9', 'pred')), fw190f=(('SG 4, Rhine front', '3', 'pwhite'), ('SG 10', '12', 'pblack'))).items():
    for u, a, b in units: add(body, None, u, G5, [], dict(yellownose='rlm75') if body == 'fw190f' else {}, **(letters(a, b, 'pblack') if body == 'ar234' else letters(a, '', b)), cowl={'JG 53': pic(SPADE, 'pblack'), 'JG 54': pic(HEART, 'pgreen'), 'JG 77': pic(HEART, 'pred')}.get(u[:5]))
for body, units, sw in (('tempest', (('486 Squadron RNZAF, Volkel', 'SA', 'M'), ('3 Squadron, Volkel', 'JF', 'E'), ('274 Squadron, Volkel', 'JJ', 'F'), ('80 Squadron, Volkel', 'W2', 'B')), {}), ('spitfire14', (('41 Squadron, Volkel', 'EB', 'V'), ('130 Punjab Squadron, Asch', 'AP', 'D'), ('350 Belgian Squadron, Asch', 'MN', 'E'), ('402 Winnipeg Bear Squadron, Asch', 'AE', 'H')), {}), ('meteor3', (('616 Squadron, winter white, Gilze-Rijen', 'YQ', 'Y'),), dict(oceangrey='navywhite', darkgreen='navywhite', medsea='navywhite')), ('meteor3', (('616 Squadron, Gilze-Rijen', 'YQ', 'P'), ('504 City of Nottingham Squadron', 'TM', 'K')), {}),
    ('spitfire9', (('401 Ram Squadron RCAF, Heesch', 'YO', 'J'), ('317 Wilno Squadron, Grimbergen', 'JH', 'Q')), PLAIN), ('typhoon', (('439 Westmount Squadron RCAF, Eindhoven', '5V', 'S'), ('137 Squadron, Eindhoven', 'SF', 'N')), PLAIN), ('mosquito', (('613 Squadron, Lille', 'SY', 'H'), ('305 Polish Squadron, Epinoy', 'SM', 'A')), PLAIN)):
    for u, a, b in units: add(body, None, u, G5, [], sw, **letters(a, b, 'pblack' if sw.get('medsea') else 'pale44'))
for u, a, b, nose in (('343rd FS, 55th Group, Wormingford', 'CY', 'D', 'pgreen'), ('364th FS, 357th Group, Leiston', 'C5', 'U', 'pred'), ('328th FS, 352nd Group, Asch', 'PE', 'S', 'pblue'), ('100th FS Red Tails', '', '7', 'pred')): add('p51d', None, u, G5, [], BARE | dict(rafred=nose), **letters(a, b, 'pblack'))
for u, a, b, nose in (('63rd FS, 56th Group, Boxted', 'UN', 'M', 'pred'), ('366th FS, 358th Group, Metz', 'IA', 'N', 'pgold'), ('513th FS, 406th Group, Asch', '4P', 'S', 'pgold')): add('p47d', None, u, G5, [], BARE | dict(yellownose=nose), **letters(a, b, 'pblack'))
for u, a, b in (('485th FS, 370th Group, Florennes', '7F', 'P'), ('392nd FS, 367th Group, Saint-Dizier', 'H5', 'A')): add('p38j', None, u, G5, [], BARE, **letters(a, b, 'pblack', .8))
for u, shape, l, a, b in (('349th BS, 100th Group, Thorpe Abbotts', 'square', 'D', 'XR', 'H'), ('401st BS, 91st Group, Bassingbourn', 'tri', 'A', 'LL', 'E'), ('568th BS, 390th Group, Framlingham', 'square', 'J', 'BI', 'C')): add('b17', None, u, G5, group(shape, l), **letters(a, b, 'pblack', .8))
for u, l, a, b in (('68th BS, 44th Group, Shipdham', 'A', 'WQ', 'M'), ('707th BS, 446th Group, Bungay', 'H', 'JU', 'K')): add('b24', None, u, G5, group('round', l), **letters(a, b, 'armygrey', .8))
for body, units in dict(lancaster=(('617 Squadron, Woodhall Spa', 'YZ', 'S'), ('15 Squadron, Mildenhall', 'LS', 'U'), ('622 Squadron, Mildenhall', 'GI', 'C')), halifax=(('462 Squadron RAAF, Foulsham', 'Z5', 'B'), ('192 Squadron, Foulsham', 'DT', 'R'))).items():
    for u, a, b in units: add(body, None, u, G5, [], **letters(a, b, 'pred'))

# The jets of today
TG = (-3.2, .1, .3)      # the Tiger II of Taiwan in grey over the Strait, and in the camouflage of its first years
for nat_, unit_, war_, fin_, sw_ in (('taiwan', '5th Wing, Taoyuan', T, [text('5283', .5, .42, .2, 'pblack'), ('badge', pic(CAT, 'pblack'), .5, .7, .28)], GREY('low36', *CAMO, 'snowy')), ('taiwan', '7th Wing, Taitung', T, [text('5140', .5, .42, .2, 'pblack'), ('badge', pic(BIRD, 'pblack'), .5, .7, .28)], GREY('hafblue', *CAMO, 'snowy')), ('taiwan', '7th Wing, Taitung, camouflage', T, [text('5187', .5, .42, .2, 'pblack')], {}), (None, '64th Aggressor Squadron, Nellis', (), [text('64', .5, .5, .3, 'pred')], dict(seatan='azure', seagreen='low35', seadark='dansk', snowy='azure')), ('korea', '10th Wing, Suwon', (), [text('10-545', .5, .5, .15, 'pblack')], GREY('low36', *CAMO, 'snowy')), ('saudi', '17 Squadron, Tabuk', (), [('flag', 'saudi', .5, .7, .18)], dict(seatan='sand', seagreen='kiwi', seadark='brun'))): add('f5e', nat_, unit_, war_, fin_, sw_, body_at=TG, wing_at=(-1.1, 2.5, .42))

T3, M3, K3 = 'taiwan30', 'arctic30', 'korea30'
for k in ('norway', 'denmark', 'finland', 'holland', 'france', 'italy', 'spain', 'greece', 'australia', 'japan', 'korea', 'sweden', 'germany', 'taiwan', 'brazil', 'israel'): MARKS[k+'low'] = {'japan': [disc(1, 'mark')], 'korea': [disc(1, 'mark')]+pixels(['#####', '##...', '.....'], {'#': 'low36'}, 1.2), 'germany': [bar(-1, -.3, 1, .3, 'mark'), bar(-.3, -1, .3, 1, 'mark')], 'taiwan': [disc(1, 'mark')]+spike(12, .84, .5, 'low36')+[disc(.4, 'low36')], 'sweden': [disc(1, 'mark'), disc(.84, 'low36')]+[disc(.24, 'mark', x, y, 8) for x, y in ((-.36, .25), (.36, .25), (0, -.35))]}.get(k, [disc(1, 'mark'), disc(.68, 'low36'), disc(.34, 'mark')])
def team(body, nat, units, wars=(), at=None, on=None, swap=None):
    """Several squadrons of one air force: (name, what is on the fin, wars if they differ)."""
    for u, fin, *w in units: add(body, nat, u, w[0] if w else wars, fin, swap, **({'body_at': at} if at else {}), **({'wing_at': on} if on else {}))
team('f22', None, [('27th FS Fighting Eagles', usaf('FF', 'pgold', 'mark')), ('94th FS Hat in the Ring', usaf('FF', 'pred', 'mark')), ('199th FS, Hickam', usaf('HH', 'pblack', 'mark')), ('90th FS Pair-O-Dice, Elmendorf', usaf('AK', 'pred', 'mark'), (T3, M3)), ('525th FS Bulldogs, Elmendorf', usaf('AK', 'pblue', 'mark'), (T3, M3))], T3)
team('f35a', None, [('34th FS Rams, Hill', usaf('HL', 'pred', 'mark'), (T3, K3)), ('355th FS Fightin Falcons, Eielson', usaf('AK', 'pblack', 'mark'), (T3, M3, K3)), ('356th FS Green Demons, Eielson', usaf('AK', 'pgreen', 'mark'), (T3, M3)), ('493rd FS Grim Reapers, Lakenheath', usaf('LN', 'pblack', 'mark'), M3)])
for n, units in dict(norwaylow=[('332 Squadron, Orland', [text('5288', .5, .5, .2, 'mark')], M3), ('331 Squadron, Orland', [text('5629', .5, .5, .2, 'mark'), ('band', .92, .97, 'pblue')], M3)], denmarklow=[('Eskadrille 727, Skrydstrup', [text('L-001', .5, .5, .17, 'mark')], M3)], finlandlow=[('Fighter Squadron 11, Rovaniemi', [text('JF-502', .5, .5, .15, 'mark')], M3)], hollandlow=[('322 Squadron, Leeuwarden', [text('F-009', .5, .5, .17, 'mark')], M3)], italylow=[('13 Gruppo, Amendola', [text('32-07', .5, .5, .17, 'mark')], ())], japanlow=[('301 Squadron, Misawa', [('badge', pic(BIRD, 'mark'), .5, .6, .3)], ())], korealow=[('151 Squadron, Cheongju', [text('19-005', .5, .5, .15, 'mark')], K3)], australialow=[('3 Squadron, Williamtown', [text('A35-009', .5, .5, .13, 'mark')], ())]).items(): team('f35a', n, units)
team('f35b', None, [('VMFA-121 Green Knights', navy('VK', .5, c=.45)+cap(.92, 'pgreen')), ('VMFA-242 Bats', navy('DT', .5, c=.45)+cap(.92, 'pblack')), ('VMFA-225 Vikings', navy('CE', .5, c=.45)+cap(.92, 'pblue'))], (T3, K3))
team('f35b', 'britainlow', [('617 Squadron Dambusters, Marham', [('badge', pic(BOLT, 'pred'), .5, .6, .3)], M3), ('809 Naval Air Squadron', [('badge', pic(BIRD, 'mark'), .5, .6, .3)], M3)]); team('f35b', 'italylow', [('GRUPAER, carrier Cavour', [text('4-02', .5, .5, .2, 'mark')])]); team('f35b', 'japanlow', [('202 Squadron, Nyutabaru', [text('501', .5, .5, .2, 'mark')])])
team('f35c', None, [('VFA-147 Argonauts', navy('NE', .45, c=.45)+cap(.9, 'pblue'), T3), ('VFA-97 Warhawks', navy('NE', .45, c=.45)+cap(.9, 'pred'), (T3, K3)), ('VMFA-314 Black Knights', navy('VW', .45, c=.45)+cap(.9, 'pblack'), T3), ('VFA-86 Sidewinders', navy('AB', .45, c=.45)+cap(.9, 'pgold'), M3)])
team('f18e', None, [('VFA-195 Dambusters', bands((.74, .97, 'pgreen'))+navy('NF', c=.36)+[('badge', pic(BIRD, 'pwhite'), .5, .84, .2)], (T3, K3)), ('VFA-27 Royal Maces', bands((.76, .97, 'pblue'), (.7, .75, 'pgold'))+navy('NF', c=.36), (T3, K3)), ('VFA-137 Kestrels', bands((.8, .97, 'pblack'))+navy('NE', c=.36), T3), ('VFA-31 Tomcatters', bands((.7, .97, 'pblack'), (.9, .97, 'pred'))+[('badge', pic(CAT, 'pgold'), .5, .8, .2)]+navy('AJ', c=.36), M3), ('VFA-87 Golden Warriors', bands((.8, .97, 'pgold'), (.72, .79, 'pblack'))+navy('AJ', c=.36), M3)])
team('f18f', None, [('VFA-102 Diamondbacks', bands((.72, .97, 'pblack'))+[('badge', [([(0, 1), (.6, 0), (0, -1), (-.6, 0)], 'pred')], .5, .84, .22)]+navy('NF', c=.36), (T3, K3)), ('VFA-41 Black Aces', bands((.76, .97, 'pblack'))+[('badge', pic(SPADE, 'pred'), .5, .62, .2)]+navy('NG', .28, c=.36, z=.34), T3), ('VFA-213 Blacklions', bands((.62, .97, 'pblue'))+[('badge', pic(CAT, 'pgold'), .5, .8, .3)]+navy('AJ', c=.36), M3)]); team('f18f', 'australialow', [('1 Squadron, Amberley', [('badge', pic(ROO, 'pblack'), .5, .7, .3)])])
team('f16v', 'taiwan', [('21st Fighter Group, Chiayi', [('badge', pic(CAT, 'pblack'), .5, .7, .3), text('6601', .5, .4, .2, 'pblack')]), ('22nd Fighter Group, Chiayi', [('badge', pic(BIRD, 'pblack'), .5, .7, .34), text('6652', .5, .4, .2, 'pblack')]), ('26th Fighter Group, Hualien', [('badge', pic(BOLT, 'pblack'), .5, .7, .3), text('6717', .5, .4, .2, 'pblack')]), ('7th Wing, Taitung', [('badge', star(1, 'pblack'), .5, .7, .26), text('6835', .5, .4, .2, 'pblack')])], T3, (-1.6, .1, .32)); team('f16v', 'greece', [('335 Tiger Squadron, Araxos', [('flag', 'greece', .5, .76, .2)])], (), None, None, dict(low36='hafblue'))
team('f16v', 'korealow', [('161 Squadron, Seosan', [text('92-013', .5, .5, .16, 'pblack')]), ('155 Squadron, Seosan', [text('01-515', .5, .5, .16, 'pblack'), ('band', .9, .97, 'pblue')])], K3); team('f16v', 'usalow', [('80th FS Juvats, Kunsan', usaf('WP', 'pgold')), ('36th FS Fiends, Osan', usaf('OS', 'pred'))], K3)
CK = (-1.2, .1, .28), (-1.1, 2.6, .5)
team('fck1', 'taiwan', [('1st Fighter Group, Tainan', [text('1463', .5, .42, .2, 'pblack'), ('badge', pic(BIRD, 'pblack'), .5, .7, .3)]), ('9th Fighter Group, Tainan', [text('1488', .5, .42, .2, 'pblack'), ('badge', pic(CAT, 'pblack'), .5, .7, .3)]), ('28th Fighter Group, Taichung', [text('1417', .5, .42, .2, 'pblack'), ('badge', star(1, 'pblack'), .5, .7, .24)])], T3, *CK)
MI = (-1.6, .15, .32), (-3., 2.4, .55)
team('mirage', 'taiwan', [('41st Fighter Group, Hsinchu', [text('2020', .5, .4, .17, 'pblack'), ('badge', pic(BIRD, 'pblack'), .5, .7, .3)], (T, T3)), ('42nd Fighter Group, Hsinchu', [text('2031', .5, .4, .17, 'pblack'), ('badge', pic(CAT, 'pblack'), .5, .7, .3)], (T, T3)), ('48th Fighter Group, Hsinchu', [text('2051', .5, .4, .17, 'pblack'), ('badge', pic(BOLT, 'pblack'), .5, .7, .3)], (T, T3))], (), *MI); team('mirage', 'france', [('Escadron 1/2 Cigognes, Luxeuil', [text('2-EF', .5, .4, .2, 'pblack'), ('badge', pic(BIRD, 'pwhite'), .5, .7, .36)])], (), *MI); team('mirage', 'greece', [('331 Theseus Squadron, Tanagra', [text('505', .5, .4, .2, 'pblack')])], (), *MI, dict(mirageup='hafblue')); team('mirage', 'brazil', [('1 GDA Jaguar, Anapolis', [text('4940', .5, .4, .17, 'pblack')])], (), *MI)
team('av8b', None, [('VMA-223 Bulldogs', navy('WP', .4, c=.45)+cap(.9, 'pblack')), ('VMA-214 Black Sheep', navy('WE', .4, c=.45)+[('badge', pic(CAT, 'pblack'), .5, .8, .24)]), ('VMA-231 Ace of Spades', navy('CG', .4, c=.45)+[('badge', pic(SPADE, 'pblack'), .5, .8, .22)])], T3); team('av8b', 'spain', [('9 Escuadrilla, Rota', [('flag', 'spain', .5, .76, .2), text('01-924', .5, .42, .14, 'pblack')])]); team('av8b', 'italy', [('GRUPAER Wolves, Grottaglie', [text('1-14', .5, .5, .2, 'pblack')])])
team('j20', None, [('9th Brigade, Wuhu', [text('62001', .5, .5, .15, 'pgold')]), ('1st Brigade, Anshan', [text('61022', .5, .5, .15, 'pgold')]), ('41st Brigade, Wuyishan', [text('63107', .5, .5, .15, 'pgold')])], T3)
team('j35ch', None, [('Carrier Fujian', [text('35', .5, .5, .3, 'pblack'), ('badge', pic(BIRD, 'pblack'), .5, .74, .3)]), ('1st Brigade, Anshan', [text('61820', .5, .5, .15, 'pblack')])], T3)
team('j16', None, [('98th Brigade, Chongqing', [text('78327', .5, .4, .17, 'pblack')]), ('7th Brigade, Jiaxing', [text('61572', .5, .4, .17, 'pblack')]), ('40th Brigade, Nanchang', [text('65441', .5, .4, .17, 'pblack')])], T3)
team('j10', None, [('5th Brigade, Guilin', [text('60253', .5, .45, .15, 'pblack')]), ('25th Brigade, Wuyishan', [text('64750', .5, .45, .15, 'pblack')]), ('131st Brigade, Nanning', [text('72439', .5, .45, .15, 'pblack')])], T3); team('j10', 'pakistan', [('15 Squadron Cobras, Kamra', [('flag', 'pakistan', .5, .72, .2), text('22-101', .5, .42, .14, 'pblack')])], (), (-2., .1, .3))
team('j15t', None, [('Carrier Shandong', [text('20', .5, .4, .3, 'pblack'), ('badge', pic(BIRD, 'pblue'), .5, .7, .36)]), ('Carrier Fujian', [text('60', .5, .4, .3, 'pblack'), ('badge', pic(BIRD, 'pred'), .5, .7, .36)])], T3)
team('f18a', 'canadalow', [('425 Alouette Squadron, Bagotville', [('badge', pic(LEAF, 'mark'), .5, .7, .26), text('188761', .5, .36, .12, 'mark')], M3), ('409 Nighthawk Squadron, Cold Lake', [('badge', pic(BIRD, 'pblack'), .5, .7, .3), text('188789', .5, .36, .12, 'mark')], M3)]); team('f18a', None, [('VFA-113 Stingers', bands((.78, .97, 'pblue'))+navy('NK', c=.36)), ('VMFA-115 Silver Eagles', navy('VE', c=.36)+[('badge', pic(BIRD, 'pwhite'), .5, .8, .26)]), ('NASA Dryden', bands((.6, .97, 'pblue'))+[text('NASA', .5, .5, .18, 'pred')])]); team('f18a', 'australialow', [('75 Squadron, Tindal', [('badge', pic(CAT, 'pblack'), .5, .7, .3)]), ('77 Squadron, Williamtown', [text('A21-39', .5, .5, .14, 'mark')])]); team('f18a', 'spainlow', [('Ala 15, Zaragoza', [('badge', pic(CAT, 'pblack'), .5, .72, .3), text('15-22', .5, .4, .16, 'mark')])])
GR = (-1.9, .1, .3), (-2.2, 2.7, .5)
team('gripen', 'swedenlow', [('F 7, Satenas', [text('07', .5, .5, .3, 'mark')]), ('F 21, Lulea', [text('21', .5, .5, .3, 'mark')]), ('F 16, Uppsala', [text('16', .5, .5, .3, 'mark')])], M3, *GR); team('gripen', 'brazil', [('1 GDA Jaguar, Anapolis', [text('4100', .5, .5, .2, 'pblack')])], (), *GR); team('gripen', 'czech', [('211 Tiger Squadron, Caslav', [text('9239', .5, .5, .2, 'pblack')])], (), *GR)
team('f15e', None, [('492nd FS Bolars, Lakenheath', usaf('LN', 'pblue'), M3), ('494th FS Panthers, Lakenheath', usaf('LN', 'pred'), M3), ('335th FS Chiefs, Seymour Johnson', usaf('SJ', 'pgreen'), K3), ('389th FS Thunderbolts, Mountain Home', usaf('MO', 'pgold'), (K3, T3)), ('391st FS Bold Tigers, Mountain Home', usaf('MO', 'porange'), T3)]); team('f15e', 'korea', [('122 Squadron, Daegu', [text('02-006', .5, .5, .16, 'pblack')], K3), ('102 Squadron, Daegu', [text('02-041', .5, .5, .16, 'pblack'), ('band', .9, .97, 'pred')], K3)]); team('f15e', 'israel', [('69 Hammers Squadron', [('badge', pic(BOLT, 'pblack'), .5, .66, .3)])], (), None, None, dict(strikegrey='sand')); team('f15e', 'japan', [('306 Squadron, Komatsu', [('badge', pic(BIRD, 'pred'), .5, .66, .36)])])
team('f16d', 'israel', [('119 Bat Squadron', [('badge', pic(BIRD, 'pblack'), .5, .7, .36)]), ('105 Scorpion Squadron', [('badge', pic(SNAKE, 'pred'), .5, .7, .3)])], (), None, None, dict(viper='sand', viperdn='azure', low36='sand')); team('f16d', None, [('13th FS Panthers, Misawa', usaf('WW', 'pred')), ('80th FS Juvats, Kunsan', usaf('WP', 'pgold'))]); team('f16d', 'taiwan', [('401st Wing, Hualien', [text('6820', .5, .4, .2, 'pblack')])])
EF = (-2.6, .1, .32), (-3., 3., .55)
team('eurofighter', 'britainlow', [('1 Squadron, Lossiemouth', bands((.84, .97, 'pred'), (.88, .92, 'pwhite'))+[text('ZK318', .5, .4, .14, 'mark')], M3), ('6 Squadron, Lossiemouth', [text('EB-A', .5, .5, .2, 'mark'), ('badge', pic(BIRD, 'pred'), .5, .76, .26)], M3), ('3 Squadron, Coningsby', [text('QO-R', .5, .5, .2, 'mark'), ('band', .88, .97, 'pgreen')], ())], (), *EF); team('eurofighter', 'germany', [('TLG 71 Richthofen, Wittmund', [text('30+48', .5, .4, .15, 'pblack'), text('R', .5, .7, .24, 'pred')], M3), ('TLG 74, Neuburg', [text('31+16', .5, .4, .15, 'pblack')], ())], (), *EF); team('eurofighter', 'italylow', [('4 Stormo, Grosseto', [text('4-21', .5, .5, .2, 'mark')])], (), *EF); team('eurofighter', 'spainlow', [('Ala 11, Moron', [text('11-08', .5, .5, .18, 'mark')])], (), *EF)
RA = (-2.6, .15, .3), (-2.9, 2.6, .5)
team('rafale', 'francelow', [('Escadron 1/7 Provence, Saint-Dizier', [text('7-HB', .5, .4, .18, 'mark'), ('badge', pic(BOLT, 'pred'), .5, .74, .26)], M3), ('Escadron 2/30 Normandie-Niemen', [text('30-IA', .5, .4, .16, 'mark'), ('badge', pic(CAT, 'pgold'), .5, .74, .26)], M3)], (), *RA); team('rafale', 'greece', [('332 Falcon Squadron, Tanagra', [('flag', 'greece', .5, .76, .18), text('401', .5, .44, .2, 'pblack')])], (), *RA)
TO = (-3., .2, .34), (-1.4, 1.5, .3)
team('tornado', 'britainlow', [('31 Squadron Goldstars, Marham', [('badge', star(1, 'pgold'), .5, .74, .24), text('ZA453', .5, .4, .12, 'mark')]), ('617 Squadron Dambusters', [('band', .7, .97, 'pblack'), ('badge', pic(BOLT, 'pred'), .5, .83, .2)]), ('IX Squadron Bats', [('badge', pic(BIRD, 'pgreen'), .5, .74, .3)])], (), *TO); team('tornado', 'germany', [('TLG 51 Immelmann, Schleswig', [text('46+36', .5, .44, .14, 'pblack'), ('badge', pic(BIRD, 'pblack'), .5, .74, .26)], M3), ('Marineflieger 2, Eggebek', [('flag', 'germany', .5, .74, .2)], ())], (), *TO); team('tornado', 'italy', [('6 Stormo Diavoli Rossi, Ghedi', [text('6-31', .5, .5, .2, 'pblack')])], (), *TO); team('tornado', 'britain', [('15 Squadron, Muharraq', [text('ZA465', .5, .5, .16, 'pblack')]), ('617 Squadron, Tabuk', [text('ZD744', .5, .5, .16, 'pblack'), ('badge', pic(BOLT, 'pred'), .5, .8, .2)]), ('31 Squadron, Dhahran', [text('ZA492', .5, .5, .16, 'pblack')])], 'gulf91', *TO, dict(tonka='jafsand')); team('tornado', 'italy', [('6 Stormo, Al Dhafra', [text('6-12', .5, .5, .2, 'pblack')])], 'gulf91', *TO, dict(tonka='jafsand')); team('tornado', 'saudi', [('7 Squadron, Dhahran', [('flag', 'saudi', .5, .76, .18)])], 'gulf91', *TO, dict(tonka='sand'))
for b, units in dict(su35=[('159th Guards Regiment, Besovets', 'RF-95', M3), ('23rd Regiment, Dzyomgi', '07', ())], su57=[('23rd Regiment, Dzyomgi', '51', M3), ('929th Test Centre, Akhtubinsk', '511', M3)], su34=[('47th Regiment, Baltimor', '21', M3), ('277th Regiment, Khurba', '08', M3)], su30=[('279th Regiment, Severomorsk', '61', M3), ('14th Guards Regiment, Khalino', '35', M3)]).items():
    for u, n, w in units: add(b, None, u, w, [text(n, .5, .36, .24 if len(n) < 4 else .16, 'pblack')])
add('su35', 'china', '6th Brigade, Suixi', T3, [text('61270', .5, .36, .16, 'pblack')]); add('mig31', 'russia', '98th Guards Regiment, Monchegorsk', M3, [('badge', MARKS['russia'], .5, .55, .46)]); add('su33', 'russia', '100th Regiment, Severomorsk', M3, [('badge', MARKS['russia'], .5, .66, .4)]); add('f18', 'finlandlow', 'Fighter Squadron 31, Rissala', M3, [text('HN-448', .5, .5, .14, 'mark')])
SH = (-1., -.1, .3), (-1., 2.2, .4)
team('shar', 'britainlow', [('801 Squadron, HMS Invincible', [text('N', .5, .7, .3, 'pwhite'), text('001', .5, .42, .16, 'pblack')]), ('800 Squadron, HMS Hermes', [text('H', .5, .7, .3, 'pwhite'), text('14', .5, .42, .2, 'pblack')]), ('899 Squadron, Yeovilton', [('badge', pic(BIRD, 'pwhite'), .5, .66, .36)])], (), *SH, dict(snowy='seaharr')); team('shar', 'spain', [('Demonstrator, Rota', [('flag', 'spain', .5, .7, .24)])], (), *SH)
for b, units in dict(a4f=[('VA-212 Rampant Raiders', 'NP', 'pblue'), ('VA-55 Warhorses', 'NP', 'pgreen'), ('VA-164 Ghost Riders, Hancock', 'NP', 'porange')], a4m=[('VMA-214 Black Sheep', 'WE', 'pblack'), ('VMA-211 Avengers', 'CF', 'pred'), ('VMA-324 Vagabonds', 'DX', 'pgold')]).items():
    for u, c, m in units: add(b, None, u, (), bands((.8, .97, m))+navy(c, .34, 'pblack'))
add('a4k', 'newzealand', '75 Squadron, Ohakea', (), [text('NZ6207', .5, .5, .13, 'pblack')]); add('a4k', 'newzealand', '2 Squadron, Nowra', (), [text('NZ6254', .5, .5, .13, 'pblack'), ('badge', pic(BOLT, 'pwhite'), .5, .8, .24)])
add('a4', 'argentina', '3 Escuadrilla, carrier 25 de Mayo', (), [('flag', 'argentina', .5, .7, .24), text('3-A-301', .5, .4, .13, 'pblack')])

# Korea, 1951 and 2030
K5 = 'korea51'
MARKS['gdr'] = [disc(1.08, 'pwhite', 0, 0, 4), ([(0, 1), (.36, .64), (-.36, .64)], 'pblack')]+[([(-.64, .36), (.64, .36), (1, 0), (.64, -.36), (-.64, -.36), (-1, 0)], 'pred'), ([(-.36, .64), (.36, .64), (.64, .36), (-.64, .36)], 'pblack'), ([(-.64, -.36), (.64, -.36), (0, -1)], 'pgold'), disc(.3, 'pgold')]
MARKS['nkorea'] = [disc(1.1, 'pwhite'), disc(1, 'pblue'), disc(.86, 'pwhite'), disc(.74, 'pred')]+star(.62, 'pwhite')
MARKS['rok51'] = MARKS['korea']
def wing4(c='pgold'): return bands((.52, .6, 'pblack'), (.6, .82, c), (.82, .9, 'pblack'))
team('f86', None, [('4th Fighter Wing, Kimpo', bands((.46, .5, 'pwhite'), (.5, .72, 'pblack'), (.72, .76, 'pwhite'))+[text('9-1236', .5, .3, .17, 'pblack')]), ('51st Fighter Wing, Suwon', [('band', .5, .95, 'pgold')]+[text('0-2738', .5, .3, .17, 'pblack')]), ('335th Squadron Chiefs', bands((.7, .92, 'pgold'))+[text('0-0591', .5, .4, .17, 'pblack')]), ('336th Squadron Rocketeers', bands((.7, .92, 'pred'))+[text('0-0634', .5, .4, .17, 'pblack')])], K5)
team('f80', None, [('35th Squadron, 8th Wing', bands((.78, .95, 'pgold'))+[text('9-719', .5, .42, .22, 'pblack')]), ('36th Squadron, 8th Wing', bands((.78, .95, 'pred'))+[text('9-1826', .5, .42, .2, 'pblack')]), ('16th Squadron, 51st Wing', bands((.78, .95, 'pblue'))+[text('9-584', .5, .42, .22, 'pblack')])], K5)
team('f84', None, [('523rd Squadron, 27th Escort Wing', bands((.8, .95, 'pgold'))+[text('9-2334', .5, .42, .2, 'pblack')]), ('111th Squadron, 136th Wing, Texas', bands((.8, .95, 'pred'))+[text('9-2416', .5, .42, .2, 'pblack')]), ('474th Fighter Wing', bands((.8, .95, 'pblue'))+[text('1-493', .5, .42, .22, 'pblack')])], K5)
team('f9f', None, [('VF-111 Sundowners, Philippine Sea', navy('V', .5, 'pwhite')+cap(.86, 'pred')), ('VF-51, carrier Essex', navy('S', .5, 'pwhite')+cap(.86, 'pblue')), ('VMF-311 Tomcats, Pohang', navy('WL', .4, 'pwhite'))], K5)
team('f2h', None, [('VF-172, carrier Essex', navy('R', .5, 'pwhite')+cap(.86, 'pred')), ('VF-11 Red Rippers, Kearsarge', navy('T', .5, 'pwhite')+cap(.86, 'pred')), ('VMJ-1, Pohang', navy('MW', .4, 'pwhite'))], K5)
for u, m, n in (('67th Squadron, 18th Wing', 'pred', 'FF'), ('12th Squadron, 18th Wing', 'pblue', 'FF'), ('39th Squadron, 35th Group', 'pgold', 'FF')): add('f51', None, u, K5, [('band', .84, .96, m)], dict(scarlet=m), **letters(n, '736'[('pred', 'pblue', 'pgold').index(m)]+'41', 'pblack', .7))
add('f51', 'korea', '10th Wing, South Korea', K5, [], dict(scarlet='pblue'), **letters('', '18', 'pblack', .9)); add('f51', 'australia', '77 Squadron, Pohang', K5, [('band', .84, .96, 'pgreen')], dict(scarlet='pred'), **letters('AM', 'G', 'pblack', .8))
team('f4u4', None, [('VF-113 Stingers, Philippine Sea', navy('V', .4, 'pwhite')+cap(.86, 'pblue')), ('VMF-214 Black Sheep, Sicily', navy('WE', .3, 'pwhite')), ('VMF-323 Death Rattlers, Badoeng Strait', navy('WS', .3, 'pwhite')), ('VF-32, carrier Leyte', navy('K', .4, 'pwhite')+cap(.86, 'pwhite'))], K5)
team('ad4', None, [('VA-195 Tigers, Princeton', navy('B', .4, 'pwhite')+cap(.86, 'pgreen')), ('VA-55, Essex', navy('S', .4, 'pwhite')+cap(.86, 'pred')), ('VMA-121 Wolf Raiders, Pyongtaek', navy('AK', .3, 'pwhite'))], K5)
team('f82', None, [('68th All Weather Squadron, Itazuke', [text('46-383', .5, .5, .17, 'pred')]), ('339th All Weather Squadron, Johnson', bands((.8, .95, 'pgold'))+[text('46-357', .5, .45, .17, 'pred')]), ('4th All Weather Squadron, Naha', bands((.8, .95, 'pred'))+[text('46-401', .5, .45, .17, 'pred')])], K5)
for body, units in dict(seafury=(('802 Squadron, HMS Ocean', 'O', '114'), ('807 Squadron, HMS Theseus', 'T', '102'), ('804 Squadron, HMS Glory', 'R', '107')), meteor=(('77 Squadron RAAF, Kimpo', '', '77'), ('77 Squadron RAAF, Black Murray', '', '31'))).items():
    for u, c, n in units: add(body, 'australia' if body == 'meteor' else None, u, K5, [text(c, .5, .5, .34, 'pblack')] if c else [], **letters(n, '', 'pblack' if c else 'pred', .9))
team('mig15', 'nkorea', [('324th Division, Antung', [], K5), ('303rd Division, Tatungkou', bands((.6, .95, 'pred')), K5), ('Korean Peoples Air Force', [], K5)]); SCHEMES[-3].update(letters('325', '', 'pred', .8)); SCHEMES[-2].update(letters('768', '', 'pred', .8)); SCHEMES[-1].update(letters('2057', '', 'pred', .7))
add('mig15', 'china', '4th Division, Antung', K5, [], **letters('079', '', 'pred', .8)); add('mig15', 'ussr', '176th Guards Regiment', K5, [('badge', MARKS['ussr'], .5, .55, .36)], **letters('93', '', 'pred', .9)); add('mig15', 'poland', '1st Fighter Regiment, Warsaw', (), [('badge', MARKS['poland'], .5, .55, .34)])
for body, units in dict(yak9=(('56th Fighter Regiment, Pyongyang', '12'), ('56th Fighter Regiment, Wonsan', '27')), il10=(('57th Assault Regiment, Pyongyang', '55'), ('57th Assault Regiment, Yonpo', '44'))).items():
    for u, n in units: add(body, 'nkorea', u, K5, [], **letters(n, '', 'pwhite', .9))
add('la11', 'china', '2nd Division, Takushan', K5, [], **letters('24', '', 'pred', .9)); add('la11', 'nkorea', 'Night fighters, Sinuiju', K5, [], **letters('31', '', 'pred', .9)); add('yak9', 'ussr', 'Soviet Air Force, 1948', (), [('badge', MARKS['ussr'], .5, .5, .3)], **letters('8', '', 'pwhite', .9)); add('il10', 'ussr', 'Soviet Air Force, 1946', (), [('badge', MARKS['ussr'], .5, .5, .3)], **letters('16', '', 'pwhite', .9))
team('kf21', 'korealow', [('105 Squadron, Gangneung', [text('26-001', .5, .5, .16, 'mark')], K3), ('201 Squadron, Gangneung', [text('26-014', .5, .5, .16, 'mark'), ('band', .92, .97, 'pblue')], K3), ('Test aircraft 001, Sacheon', bands((.6, .95, 'pnavy'), (.55, .6, 'pred'))+[text('001', .5, .75, .2, 'pwhite')], ())])
team('fa50', 'korea', [('103 Squadron, Wonju', [text('13-006', .5, .5, .15, 'pblack')], K3), ('237 Squadron, Wonju', [text('14-038', .5, .5, .15, 'pblack'), ('band', .9, .97, 'pgold')], K3)]); team('fa50', 'poland', [('23rd Air Base, Minsk Mazowiecki', [('badge', MARKS['poland'], .5, .7, .3), text('5002', .5, .4, .17, 'pblack')])], ())
team('su25', 'nkorea', [('55th Assault Regiment, Sunchon', [], K3), ('55th Assault Regiment, second flight', [('band', .9, .97, 'pred')], K3)]); SCHEMES[-2].update(letters('41', '', 'pred', .9)); SCHEMES[-1].update(letters('58', '', 'pred', .9)); add('su25', 'russia', '18th Assault Regiment, Chernigovka', (), [('badge', MARKS['russia'], .5, .5, .4)]); add('su25', 'ukraine', '299th Brigade, Mykolaiv', (), [('badge', [bar(-.7, -.7, .7, 0, 'pgold'), bar(-.7, 0, .7, .7, 'pblue')], .5, .5, .36)])
for b, n in (('mig29', '415'), ('mig23', '125'), ('bis21', '46'), ('f13', '512')): add(b, 'nkorea', {'mig29': '57th Regiment, Sunchon', 'mig23': '60th Regiment, Pukchang', 'bis21': '56th Regiment, Hwangju', 'f13': '86th Regiment, Uiju'}[b], K3, [], **letters(n, '', 'pred', .8))

# the Gulf War of 1991
W = 'gulf91'
team('a10', None, [('74th TFS Flying Tigers, England AFB', usaf('EL', 'pblue')), ('76th TFS Vanguards, England AFB', usaf('EL', 'pred')), ('354th TFW, 353rd TFS Black Panthers', usaf('MB', 'pred')), ('511th TFS Vultures, Alconbury', usaf('AR', 'pblack')), ('706th TFS Cajuns, New Orleans', usaf('NO', 'pgreen')), ('23rd TASS, the OA-10 of the spotters', usaf('NF', None))], W)
team('a10', None, [('355th TFS Falcons, grey of today', usaf('AK', 'pgreen', 'pblack'))], (), swap=dict(hoggreen='low36', hogdark='low35', hoggrey='low36'))
team('f4g', None, [('81st TFS Panthers, Spangdahlem', usaf('SP', 'pgold')), ('561st TFS Black Knights, George', usaf('WW', 'pblack')), ('480th TFS Warhawks, Spangdahlem', usaf('SP', 'pred'))], W)
team('f111f', None, [('492nd TFS Madhatters, Lakenheath', usaf('LN', 'pblue', 'pblack')), ('493rd TFS Roosters, Lakenheath', usaf('LN', 'pgold', 'pblack')), ('494th TFS Panthers, Lakenheath', usaf('LN', 'pred', 'pblack')), ('495th TFS Aardvarks, Lakenheath', usaf('LN', 'pgreen', 'pblack'))], W)
team('av8b91', None, [('VMA-311 Tomcats', navy('WL', .4, c=.45)+cap(.9, 'pblack')), ('VMA-542 Flying Tigers', navy('CR', .4, c=.45)+cap(.9, 'pgold')), ('VMA-231 Ace of Spades', navy('CG', .4, c=.45)+[('badge', pic(SPADE, 'pblack'), .5, .8, .22)]), ('VMA-331 Bumblebees, USS Nassau', navy('VL', .4, c=.45)+cap(.9, 'pblue'))], W)
team('f18', None, [('VFA-82 Marauders, USS America', bands((.8, .97, 'pblue'))+navy('AB', c=.36)), ('VFA-86 Sidewinders, USS America', bands((.8, .97, 'pgold'), (.72, .79, 'pblack'))+navy('AB', c=.36)), ('VFA-81 Sunliners, USS Saratoga', bands((.76, .97, 'porange'))+navy('AA', c=.36)+[('badge', [disc(.9, 'pgold')], .5, .86, .2)]), ('VMFA-212 Lancers', bands((.8, .97, 'pnavy'))+navy('WD', c=.36))], W)
team('f18a', None, [('VFA-15 Valions, USS Theodore Roosevelt', bands((.8, .97, 'pgold'))+navy('AJ', c=.36)), ('VFA-87 Golden Warriors, USS Theodore Roosevelt', bands((.8, .97, 'pblack'), (.72, .79, 'pgold'))+navy('AJ', c=.36)), ('VMFA-314 Black Knights', bands((.7, .97, 'pblack'))+navy('VW', c=.36)), ('VMFA-333 Shamrocks', bands((.8, .97, 'pgreen'))+navy('DN', c=.36)), ('VMFA-451 Warlords', bands((.8, .97, 'pblue'))+navy('VM', c=.36))], W)
team('f18a', 'canada', [('439 Squadron, Doha', [('flag', 'canada', .5, .8, .17)])], W)
team('f14a', None, [('VF-41 Black Aces, USS Theodore Roosevelt', bands((.76, .97, 'pred'))+[('badge', pic(SPADE, 'pblack'), .5, .86, .2)]+navy('AJ', .34)), ('VF-84 Jolly Rogers, USS Theodore Roosevelt', bands((.5, .97, 'pblack'))+[('badge', pic(SKULL, 'pwhite'), .5, .74, .3)]+navy('AJ', .24, z=.28)), ('VF-102 Diamondbacks, USS America', bands((.78, .97, 'pred'))+navy('AB', .34)), ('VF-33 Starfighters, USS America', bands((.78, .97, 'pnavy'))+[('badge', star(1, 'pgold'), .5, .87, .2)]+navy('AB', .34))], W, swap=dict(gull='cat', snowy='lower', black='cat', flapwhite='lower'))
team('a6', None, [('VA-36 Roadrunners, USS Theodore Roosevelt', bands((.8, .97, 'pnavy'))+navy('AJ')), ('VA-65 Tigers, USS Theodore Roosevelt', bands((.78, .97, 'porange'))+navy('AJ')), ('VA-85 Black Falcons, USS America', bands((.78, .97, 'pblack'))+[('badge', pic(BIRD, 'pwhite'), .5, .87, .2)]+navy('AB'))], W)
team('a7', None, [('VA-46 Clansmen, USS John F. Kennedy', bands((.78, .97, 'pblue'))+navy('AC', .34, 'pblack')), ('VA-72 Blue Hawks, USS John F. Kennedy', bands((.78, .97, 'pnavy'))+[('badge', pic(BIRD, 'pwhite'), .5, .87, .2)]+navy('AC', .34, 'pblack'))], W, swap=dict(dove='low35', snowy='low36'))
team('f15', None, [('58th TFS Gorillas, Tabuk', usaf('EG', 'pblue')), ('71st TFS Ironmen, Dhahran', usaf('FF', 'pred')), ('27th TFS Fighting Eagles, Dhahran', usaf('FF', 'pgold')), ('53rd TFS Tigers, Al Kharj', usaf('BT', 'porange'))], W); team('f15', 'saudi', [('13 Squadron, Dhahran', [('flag', 'saudi', .5, .72, .2)])], W)
team('f15e', None, [('335th TFS Chiefs, Al Kharj', usaf('SJ', 'pgreen')), ('336th TFS Rocketeers, Al Kharj', usaf('SJ', 'pgold'))], W)
team('f16', None, [('17th TFS Hooters, Al Dhafra', usaf('SW', 'pwhite')), ('33rd TFS Falcons, Al Dhafra', usaf('SW', 'pblue')), ('4th TFS Fuujins, Al Minhad', usaf('HL', 'pgold')), ('421st TFS Black Widows, Al Minhad', usaf('HL', 'pred')), ('10th TFS, Hahn', usaf('HR', 'pblue'))], W)
IQ = lambda n, z=.5: [('flag', 'iraq', .5, .74, .2), text(n, .5, .36, .16, 'pblack')]
for body, at, sw, units in (('miragef1', (-3.4, .15, .3), {}, (('79 Squadron, Qayyarah', '4004'), ('91 Squadron, Qayyarah', '4622'), ('89 Squadron, Tallil', '4570'))), ('mig29', (-1, .1, .3), {}, (('6 Squadron, Al Taqaddum', '29040'), ('39 Squadron, Al Taqaddum', '29062'))), ('mig23', None, dict(seatan='iraqsand', seagreen='iraqbrown', flankdn='iraqsky'), (('63 Squadron, MiG-23', '23162'), ('73 Squadron, MiG-23', '23271'))), ('bis21', (-2.5, .5, .28), dict(silver='iraqsand', belly='iraqsky'), (('9 Squadron, MiG-21', '21178'), ('47 Squadron, MiG-21', '21302'))), ('mig25', None, {}, (('96 Squadron, Al Asad', '25211'), ('97 Squadron, Qadessiya', '25105'))), ('su17', None, dict(seatan='iraqsand', seagreen='iraqbrown', seadark='seagreen', flankdn='iraqsky'), (('44 Squadron, Su-22', '22540'), ('69 Squadron, Su-22', '22571'))), ('su24', None, {}, (('8 Squadron, Su-24', '24246'),)), ('su25', None, dict(frogsky='iraqsky', frogsand='iraqsand', frogleaf='iraqbrown'), (('109 Squadron, Su-25', '25590'), ('114 Squadron, Su-25', '25616')))): team(body, 'iraq', [(u, IQ(n)) for u, n in units], (W, 'iran80') if body in ('miragef1', 'mig23', 'bis21', 'mig25', 'su17') else W, at, (-2.4, 2.7, .42) if body == 'miragef1' else None, sw)
team('mig29', 'iraq', [('6 Squadron, desert paint', IQ('29038'))], W, (-1, .1, .3), swap=dict(fulcrum='iraqsand', fulcrumdn='iraqsky'))
team('miragef1', 'france', [('EC 1/30 Alsace, Reims', [('flag', 'france', .5, .74, .18)])], (), (-3.4, .15, .3), (-2.4, 2.7, .42), dict(iraqsand='low35', iraqbrown='extra', iraqsky='low36')); team('miragef1', 'spain', [('Ala 14, Albacete', [('flag', 'spain', .5, .74, .18)])], (), (-3.4, .15, .3), (-2.4, 2.7, .42), dict(iraqsand='sand', iraqbrown='rafgreen')); team('miragef1', 'kuwait', [('18 Squadron, Free Kuwait Air Force', [('flag', 'kuwait', .5, .74, .18)])], (), (-3.4, .15, .3), (-2.4, 2.7, .42))
# Midway, June 1942: the plain white star of that summer, and light grey wings from the Kido Butai
MW, F82 = 'midway42', 'falklands82'; MARKS['usa42'] = [disc(1, 'starblue')]+star(.95, 'linewhite'); BLUE42 = dict(seablue='blue42', midblue='blue42', navywhite='grey42')
for body, at, on, units in (('f4f', None, None, (('VF-3, USS Yorktown', 'F', '1'), ('VF-6, USS Enterprise', 'F', '5'), ('VF-8, USS Hornet', 'F', '21'), ('VMF-221, Midway', 'MF', '22'))), ('sbd3', None, None, (('VB-6, USS Enterprise', 'B', '1'), ('VS-6, USS Enterprise', 'S', '7'), ('VB-3, USS Yorktown', 'B', '3'), ('VS-8, USS Hornet', 'S', '12'), ('VMSB-241, Midway', '', '6'))), ('tbd', (-1.9, .1, .42), (.0, 4.9, .7), (('VT-8, USS Hornet', 'T', '16'), ('VT-6, USS Enterprise', 'T', '2'), ('VT-3, USS Yorktown', 'T', '7'))), ('f2a', (-1.7, .1, .36), (.1, 3.5, .52), (('VMF-221, Midway', 'MF', '15'), ('VF-2, USS Lexington', 'F', '9'))), ('tbf', None, None, (('VT-8 Detachment, Midway', 'T', '1'),))):
    for u, a, b in units: add(body, 'usa42', u, MW, [], BLUE42 if body in ('f4f', 'tbf') else {}, **letters(a, b), **({'body_at': at, 'wing_at': on} if at else {}))
for u, n in (('431st Bomb Squadron, Midway', '41-2463'), ('26th Bomb Squadron, Midway', '41-9211')): add('b17e', 'usa42', u, MW, [text(n, .5, .4, .2, 'pgold')])
for u, a in (('Carrier Akagi', 'AI'), ('Carrier Kaga', 'AII'), ('Carrier Soryu', 'BI'), ('Carrier Hiryu', 'BII')):
    for body, n, mat in (('zero21', '155', 'pred'), ('d3a1', '208', 'pred'), ('b5n', '301', 'pwhite')): add(body, None, u, MW, [text(f'{a}-{n}', .5, .5, .14, mat)])
# the Falklands, 1982
team('gr3', 'britainlow', [('1(F) Squadron, HMS Hermes', [text('XZ133', .5, .42, .13, 'pblack')], F82), ('1(F) Squadron, San Carlos strip', [text('XZ989', .5, .42, .13, 'pblack')], F82), ('3(F) Squadron, Gutersloh', [('badge', pic(SNAKE, 'pgreen'), .5, .7, .3), text('AC', .5, .4, .18, 'pblack')], ()), ('233 OCU, Wittering', [text('S', .5, .5, .26, 'pblack')], ())], at=(1.5, .28, .3), on=(-1.3, 2.4, .42))
SEA82 = {'body_at': SH[0], 'wing_at': SH[1]}
for u, n, up in (('801 Squadron, Falklands 1982', '001', {}), ('800 Squadron, Falklands 1982', '14', {}), ('809 Squadron, Falklands 1982', '265', dict(seaharr='low35'))): add('shar', 'britainlow', u, F82, [text(n, .5, .42, .16, 'pblack' if up else 'pwhite')], dict(snowy=up.get('seaharr', 'seaharr'), **up), **SEA82)
AR = lambda n, *m: [('flag', 'argentina', .5, .72, .22), text(n, .5, .4, .14, *(m or ('pblack',)))]
team('etendard', 'argentina', [('2 Escuadrilla, Rio Grande', [('rudder', 'psky', 'pwhite', 'psky'), text('3-A-202', .4, .5, .12, 'pwhite')]), ('2 Escuadrilla, second section', [('rudder', 'psky', 'pwhite', 'psky'), text('3-A-204', .4, .5, .12, 'pwhite')])], F82, (3.2, .1, .3), (-1.6, 3.2, .42)); team('etendard', 'france', [('Flottille 11F, Landivisiau', [text('11', .4, .5, .2, 'pwhite'), ('rudder', 'pblue', 'pwhite', 'pred')]), ('Flottille 17F, Hyeres', [('badge', pic(BIRD, 'pwhite'), .4, .6, .3)])], (), (3.2, .1, .3), (-1.6, 3.2, .42), dict(armada='rafgrey', snowy='low36')); team('etendard', 'iraq', [('Leased to Iraq, 1983', [('flag', 'iraq', .5, .7, .2)])], (), (3.2, .1, .3), (-1.6, 3.2, .42))
DA = (-3.2, .2, .3), (-3.2, 2.4, .4); team('dagger', 'argentina', [('Grupo 6, San Julian', AR('C-412')), ('Grupo 6, Rio Grande', AR('C-432')), ('Grupo 6, La Marinete', AR('C-418'))], F82, *DA); team('dagger', 'israel', [('113 Squadron Hornets, 1973', [('rudder', 'pred', 'pwhite', 'pred', 'pwhite')])], (), *DA, dict(idyellow='argtan'))
team('mirage3', 'argentina', [('Grupo 8, Rio Gallegos', AR('I-015')), ('Grupo 8, Comodoro Rivadavia', AR('I-011'))], F82, *DA); team('mirage3', 'france', [('EC 2/2 Cote d Or, Dijon', [('flag', 'france', .5, .72, .2)])], (), *DA, dict(argtan='silver', arggreen='silver', argsky='silver')); team('mirage3', 'pakistan', [('5 Squadron Falcons, Rafiqui', [('flag', 'pakistan', .5, .72, .2)])], (), *DA, dict(argtan='low35', arggreen='extra', argsky='low36'))
PU = (-2.6, .2, .3), (-.1, 5.4, .42); team('pucara', 'argentina', [('Grupo 3, Goose Green', AR('A-515')), ('Grupo 3, Stanley', AR('A-549')), ('Grupo 3, Pebble Island', AR('A-520')), ('Grupo 3, Reconquista', AR('A-502'), ())], F82, *PU)
SK = (-2.2, .0, .3), (-1.4, 2.6, .4); team('a4b', 'argentina', [('Grupo 5, Rio Gallegos', AR('C-207', 'pwhite')), ('Grupo 5, second flight', AR('C-240', 'pwhite'))], F82, *SK)
add('a4', 'argentina', 'Grupo 4, San Julian', F82, AR('C-301', 'pwhite'), dict(dove='argtan', snowy='argsky')); add('a4', 'argentina', '3 Escuadrilla, Rio Grande', F82, AR('3-A-314'), dict(dove='low36'))
# Japan, 1945: bare metal and black letters from the Marianas, glossy night blue from the ships, dark green from the home islands
J45 = 'japan45'; mark45 = lambda shape, l: [('badge', [(SHAPE[shape], 'pblack')], .5, .62, .3), text(l, .5, .62, .17, 'pwhite')]
for u, tip in (('499th Bomb Group, Saipan', [text('V', .5, .55, .34, 'pblack')]), ('500th Bomb Group, Saipan', [text('Z', .5, .55, .34, 'pblack')]), ('19th Bomb Group, Guam', mark45('square', 'M')), ('505th Bomb Group, Tinian', mark45('round', 'K')), ('462nd Bomb Group, Tinian', mark45('tri', 'U'))): add('b29s', None, u, J45, tip, **letters('', '34', 'pblack', .8))
add('b29p', None, '509th Composite Group, Enola Gay', J45, mark45('round', 'R'), nose='ENOLA GAY', **letters('', '82', 'pblack', .8)); add('b29p', None, '509th Composite Group, Tinian', J45, mark45('round', 'R'), **letters('', '89', 'pblack', .8)); add('b29p', None, '509th Composite Group, square P', J45, mark45('square', 'P'), **letters('', '91', 'pblack', .8))
for u, n, tip, nose in (('19th FS, 318th Group, Ie Shima', '18', bands((.2, .45, 'pgold'), (.6, .85, 'pgold')), 'pblue'), ('333rd FS, 318th Group, Ie Shima', '07', bands((.2, .45, 'pblack'), (.6, .85, 'pblack')), 'pgold'), ('463rd FS, 507th Group, Ie Shima', '122', bands((.1, .95, 'pgold')), 'pblue'), ('1st FS, 413th Group, Ie Shima', '61', bands((.55, .95, 'pgreen')), 'pgreen')): add('p47n', None, u, J45, tip, BARE | dict(yellownose=nose), **letters(n, '', 'pblack'))
for u, c, n in (('VF-83, USS Essex', 'F', '115'), ('VF-88, USS Yorktown', 'RR', '29'), ('VF-94, USS Lexington', 'H', '7'), ('VF-6, USS Hancock', 'U', '12')): add('f6f5', None, u, J45, [text(c, .5, .55, .36 if len(c) < 2 else .24, 'pwhite')], **letters(n, '', 'pwhite'))
add('f6f5', 'britainlow', '1844 Squadron, HMS Indomitable', J45, [text('W', .5, .55, .34, 'pwhite')], **letters('118', '', 'pwhite'))
NAVY45 = dict(midblue='navynight', seablue='navynight', navywhite='navynight')
for body, units in dict(f4u4=(('VBF-83, USS Essex', 'F', '212'), ('VMF-222 Flying Deuces, Yontan', 'WU', '14'), ('VBF-6, USS Hancock', 'U', '133')), sb2c=(('VB-83, USS Essex', 'F', '201'), ('VB-88, USS Yorktown', 'RR', '61')), tbf=(('VT-83, USS Essex', 'F', '301'), ('VT-88, USS Yorktown', 'RR', '92'))).items():
    for u, c, n in units: add(body, 'usa44', u, J45, [text(c, .5, .55, .34 if len(c) < 2 else .24, 'pwhite')], NAVY45, **letters(n, '', 'pwhite'))
for u, n, tip, nose in (('78th FS Bushmasters, Iwo Jima', '101', bands((.8, .97, 'pgold')), 'pgold'), ('531st FS, 21st Group, Iwo Jima', '311', bands((.15, .3, 'pblack'), (.7, .85, 'pblack')), 'pblack'), ('457th FS, 506th Group, Iwo Jima', '519', bands((.3, .95, 'pgreen')), 'pgreen')): add('p51d', None, u, J45, tip, BARE | dict(rafred=nose), **letters(n, '', 'pblack'))
for body, units in dict(a6m5=(('203rd Air Group, Kanoya', '03-09'), ('721st Air Group Jinrai, Kanoya', '721-61'), ('252nd Air Group, Kokubu', '52-103')), n1k2=(('301st Squadron, 343rd Air Group, Omura', 'A-15'), ('407th Squadron, 343rd Air Group, Omura', 'B-23'), ('701st Squadron, 343rd Air Group, Omura', 'C-45')), j2m3=(('302nd Air Group, detached to Kanoya', 'D-1158'), ('352nd Air Group, Omura', '352-20'), ('332nd Air Group, Naruo', '32-101')), d4y3=(('701st Air Group, Kokubu', '701-26'), ('601st Air Group, Kokubu', '601-32'), ('210th Air Group, Kokubu', '210-205')), g4m2=(('721st Air Group Jinrai, Kanoya', '721-328'), ('762nd Air Group, Kanoya', '762-84'))).items():
    for u, n in units: add(body, None, u, J45, [text(n, .5, .5, .14, 'pgold' if body in ('n1k2', 'j2m3') else 'pwhite')])
for u, tip in (('101st Sentai, Miyakonojo', bands((.35, .5, 'pwhite'), (.6, .75, 'pwhite'))), ('102nd Sentai, Miyakonojo', bands((.35, .5, 'pgold'), (.6, .75, 'pgold'))), ('47th Sentai, Ozuki', bands((.3, .8, 'pred')))): add('ki84', None, u, J45, tip)

# Kursk, July 1943: big numbers on the Soviet fuselages, and the German wings of Luftflotte 4 and 6
O43 = 'kursk43'
for body, units in dict(yak9w=(('Normandie Squadron, Khationki', '14', 'pwhite', dict(noser='pblue')), ('6th Guards Fighter Regiment, Tim', '22', 'pgold', dict(noser='pwhite')), ('27th Fighter Regiment, Oboyan', '30', 'pwhite', {})), la5=(('240th Fighter Regiment, Prokhorovka', '14', 'pwhite', {}), ('32nd Guards Fighter Regiment, Yelets', '23', 'pgold', dict(noser='pgold')), ('88th Guards Fighter Regiment, Stary Oskol', '07', 'pwhite', dict(noser='pblue'))),
    p39=(('30th Guards Fighter Regiment, Kursk East', '49', 'pwhite', {}), ('16th Guards Fighter Regiment, Pokryshkin', '100', 'pwhite', dict(noser='pwhite')), ('27th Fighter Regiment, Gulaev', '01', 'pgold', {})), il2=(('800th Assault Regiment, Tim', '18', 'pwhite', {}), ('617th Assault Regiment, the Avenger', '25', 'pgold', dict(noser='pgold')), ('58th Guards Assault Regiment, Kursk East', '9', 'pred', {})), pe2=(('1st Guards Bomber Corps, Voronezh', '16', 'pwhite', {}), ('24th Bomber Regiment, Yelets', '5', 'pgold', dict(noser='pgold')))).items():
    for u, n, k, sw in units: add(body, None, u, O43, [], sw, **letters(n, '', k))
for body, units in dict(bf109g=(('JG 52, Rogan', '1', 'pblack'), ('JG 3 Udet, Rogan', '6', 'pgold'), ('JG 52, Hartmann', '1', 'pwhite')), fw190a=(('JG 51 Moelders, Orel West', '9', 'pwhite'), ('JG 54 Green Heart, Orel West', '8', 'pblack')), fw190f=(('SG 1, Mikoyanovka', '11', 'pred'), ('SG 1, second group', '5', 'pwhite')), ju87g=(('SG 2 Immelmann, Mikoyanovka', '4', 'pwhite'), ('Tank hunters of SG 1', '7', 'pgold')), hs129=(('SG 1, Mikoyanovka', '3', 'pred'), ('Tank hunters of JG 51, Orel', '6', 'pblack'))).items():
    for u, n, k in units: add(body, None, u, O43, [], **letters(n, '', k), cowl=pic(HEART, 'pgreen') if u[:5] == 'JG 54' else None)

# ---- Central Europe, 1985
E85 = 'europe85'; RW = lambda b, mat='pblack': [('badge', MARKS['ussr'], .5, .55, b)]
team('f15', None, [('22nd TFS Bees, Bitburg', usaf('BT', 'pred')), ('525th TFS Bulldogs, Bitburg', usaf('BT', 'pblue')), ('32nd TFS Wolfhounds, Soesterberg', usaf('CR', 'porange'))], E85)
team('f16', None, [('313th TFS Bulldogs, Hahn', usaf('HR', 'porange')), ('496th TFS, Hahn', usaf('HR', 'pgold')), ('512th TFS Dragons, Ramstein', usaf('RS', 'pgreen')), ('526th TFS Black Knights, Ramstein', usaf('RS', 'pred'))], E85)
team('a10', None, [('92nd TFS Skulls, Bentwaters', usaf('WR', 'pgold')), ('510th TFS Buzzards, Bentwaters', usaf('WR', 'ppurple')), ('78th TFS Snakes, Woodbridge', usaf('WR', 'pred'))], E85)
team('f4', None, [('23rd TFS Fighting Hawks, Spangdahlem', usaf('SP', 'pblue')), ('480th TFS Warhawks, Spangdahlem, 1985', usaf('SP', 'pred'))], E85)
team('f4g', None, [('52nd TFW, Spangdahlem, dark green', usaf('SP', 'pgold'))], E85); team('f111f', None, [('492nd TFS Bowlers, 1985', usaf('LN', 'pblue')), ('494th TFS Panthers, 1985', usaf('LN', 'pred'))], E85)
team('tornado', 'britainlow', [('17 Squadron, Bruggen', [('band', .74, .8, 'pblack'), text('BA', .5, .42, .18, 'pblack')]), ('20 Squadron, Laarbruch', [('band', .7, .76, 'pblue'), ('band', .76, .82, 'pred'), text('GC', .5, .42, .18, 'pblack')])], E85, *TO); team('tornado', 'germany', [('JaBoG 31 Boelcke, Norvenich', [text('43+97', .5, .44, .14, 'pblack'), ('badge', pic(BIRD, 'pred'), .5, .74, .24)])], E85, *TO)
team('gr3', 'britainlow', [('IV Squadron, Gutersloh', [('badge', pic(BOLT, 'pgold'), .5, .7, .26), text('CA', .5, .4, .18, 'pblack')]), ('3(F) Squadron, in the woods', [('badge', pic(SNAKE, 'pgreen'), .5, .7, .3), text('AG', .5, .4, .18, 'pblack')])], E85, at=(1.5, .28, .3), on=(-1.3, 2.4, .42))
add('f104', 'canada', '439 Squadron, Baden-Sollingen', E85, [('flag', 'canada', .55, .74, .24), text('104805', .55, .42, .15, 'pblack')], F104('dansk'))
add('f104', 'canada', '421 Squadron, Baden-Sollingen', E85, [('flag', 'canada', .55, .74, .24), text('104720', .55, .42, .15, 'pblack')], F104('dansk'))
add('f104', 'germany', 'JaBoG 34 Allgau, Memmingen', E85, [('flag', 'germany', .5, .75, .16), text('26+63', .5, .45, .12, 'pblack')], dict(silver='seagreen', belly='low36'))
add('f5', 'holland', '316 Squadron, Eindhoven', E85, [text('K-3047', .5, .5, .13, 'pblack')], dict(norgesilver='low35'), body_at=(-3.2, .1, .3))
team('f18a', 'canada', [('409 Nighthawk Squadron, Baden-Soellingen', [('flag', 'canada', .5, .8, .17)]), ('439 Tiger Squadron, Baden-Soellingen', [('flag', 'canada', .5, .8, .17), ('band', .9, .97, 'porange')])], E85)
add('mig29', 'ussr', '33rd Fighter Regiment, Wittstock', E85, RW(.4)); add('mig29', 'ussr', '733rd Fighter Regiment, Damgarten', E85, RW(.4)+[text('14', .5, .24, .16, 'pblue')])
add('mig23', 'ussr', '35th Fighter Regiment, Zerbst', E85, RW(.42)); add('mig23', 'ussr', '296th Fighter Regiment, Altenburg', E85, RW(.42)+[text('07', .5, .26, .16, 'pred')]); add('mig23', 'gdr', 'Fighter Wing 9, Peenemunde', E85, [('badge', MARKS['gdr'], .5, .55, .34)])
add('bis21', 'gdr', 'Fighter Wing 8, Marxwalde', E85, [('badge', MARKS['gdr'], .5, .55, .34)], dict(silver='kiwi', belly='azure')); add('bis21', 'gdr', 'Fighter Wing 2, Trollenhagen', E85, [('badge', MARKS['gdr'], .5, .55, .34)])
add('mig25', 'ussr', '787th Fighter Regiment, Finow', E85, RW(.4)); add('su24', 'ussr', '149th Guards Bomber Regiment, Szprotawa', E85, RW(.42)); add('su24', 'ussr', '3rd Bomber Regiment, Krzywa', E85, RW(.42)+[text('21', .5, .26, .15, 'pred')])
add('su17', 'ussr', '20th Guards Regiment, Gross Dolln', E85, RW(.42)); add('su17', 'ussr', '730th Bomber Regiment, Neuruppin', E85, RW(.42)+[text('33', .5, .26, .15, 'pblue')]); add('su25', 'ussr', '357th Assault Regiment, Brandis', E85, RW(.42)); add('su25', 'ussr', '368th Assault Regiment, Tutow', E85, RW(.42)+[text('09', .5, .26, .15, 'pred')])
# ---- Malta, 1942
M42 = 'malta42'
for body, units in dict(spit5=(('249 Squadron, Takali', 'T', 'C'), ('603 City of Edinburgh Squadron, Takali', 'X', 'R'), ('601 County of London Squadron, Luqa', 'UF', 'F'), ('185 Squadron, Hal Far', 'GL', 'A')), hurricane=(('185 Squadron, Hal Far', 'GL', 'D'), ('229 Squadron, Hal Far', 'HB', 'R'), ('126 Squadron, Takali', 'HA', 'E')), blenheim=(('18 Squadron, Luqa', 'WV', 'R'), ('21 Squadron, Luqa', 'YH', 'S')),
    beau=(('252 Squadron, Luqa', 'PN', 'B'), ('248 Squadron, Takali', 'WR', 'T'), ('235 Squadron, Luqa', 'LA', 'K')), sword=(('830 Squadron, Hal Far', '', 'M'), ('815 Squadron, HMS Illustrious', 'L4', 'A'), ('824 Squadron, HMS Eagle', 'E5', 'G'))).items():
    for u, a, b in units: add(body, None, u, M42, [], **letters(a, b, 'pwhite'))
for body, units in dict(bf109f=(('JG 53 Ace of Spades, Comiso', '7', '', 'pwhite'), ('JG 77 Heart Ace, Comiso', '4', '', 'pblack'), ('JG 3 Udet, San Pietro', '11', '', 'pgold')), ju88=(('KG 54 Death\'s Head, Catania', 'B3', 'HK', 'pblack'), ('KG 77, Comiso', '3Z', 'ER', 'pblack')), ju87=(('StG 3, San Pietro', 'S7', 'GK', 'pblack'),), bf110=(('ZG 26 Horst Wessel, Trapani', '3U', 'AS', 'pblack'),),
    mc202=(('97 Squadriglia, 4 Stormo, Gela', '97', '2', 'pblack'), ('378 Squadriglia, 51 Stormo, Gela', '378', '3', 'pblack'), ('91 Squadriglia Baracca, 4 Stormo', '91', '6', 'pred')), sm79=(('281 Squadriglia, torpedo bombers', '281', '5', 'pblack'), ('278 Squadriglia, the Four Cats', '278', '1', 'pred'), ('130 Gruppo, Castelvetrano', '280', '4', 'pblack'))).items():
    for u, a, b, k in units: add(body, None, u, M42, [], **letters(a, b, k), cowl=pic(SPADE, 'pblack') if u[:5] == 'JG 53' else None)

# ---- October 1973
Y73 = 'yom73'
IS = lambda n, *more: [text(n, .5, .4, .2, 'pblack'), *more]
team('shahak', 'israel', [('101 Squadron, the First Fighter, Hatzor', [('rudder', 'pred', 'pwhite', 'pred', 'pwhite', 'pred', 'pwhite')]), ('117 Squadron, First Jet, Ramat David', [('rudder', 'pblue', 'pwhite', 'pblue', 'pwhite'), text('59', .5, .3, .2, 'pblack')]), ('119 Squadron, Bat, Tel Nof', [('badge', pic(BIRD, 'pblack'), .5, .6, .32)])], Y73, (-3.1, .12, .34), (-2.7, 2.3, .52))
team('saar', 'israel', [('105 Squadron, Scorpion, Hatzor', [('badge', pic(SNAKE, 'pred'), .45, .66, .32), text('82', .5, .34, .2, 'pblack')]), ('105 Squadron, second flight', IS('46', ('band', .84, .97, 'pred')))], Y73, (-3.0, .1, .36), (-1.8, 3.1, .56))
team('ayit', 'israel', [('115 Squadron, Flying Dragon, Tel Nof', IS('341', ('band', .84, .97, 'pgold'))), ('110 Squadron, Knights of the North, Ramat David', IS('305', ('band', .84, .97, 'pblue'))), ('116 Squadron, Flying Wing, Tel Nof', IS('387', ('band', .84, .97, 'pred')))], Y73, (-2.2, .1, .3), (-.9, 2.3, .46))
add('f4', 'israel', '119 Squadron, Bat, Tel Nof', Y73, [('badge', pic(BIRD, 'pblack'), .5, .66, .34)], dict(seatan='sand', seagreen='kiwi', seadark='brun', snowy='azure')); add('a4', 'israel', '109 Squadron, the Valley, Ramat David', Y73, [('rudder', 'pblue', 'pwhite', 'pblue', 'pwhite')], dict(dove='sand', snowy='azure'))
EG = lambda n, z=.5: [('flag', 'egypt', .5, .74, .2), text(n, .5, .36, .18, 'pblack')]
NILE = dict(silver='nilsand', belly='nilblue'); NILE17 = dict(nvgreen='nilsand', nvdark='nilgreen')
for body, at, on, sw, units in (('mig21mf', (-2.5, .5, .28), (-1.6, 2.2, .4), NILE, (('egypt', '104th Air Wing, Mansoura', '8407'), ('egypt', '111th Air Wing, Inshas', '8512'), ('syria', '7th Squadron, Dumeir', '1070'))), ('mig21pf', (-2.5, .5, .28), (-1.6, 2.2, .4), NILE, (('egypt', '102nd Air Wing, Inshas', '5071'), ('syria', '8th Squadron, Seikal', '753'))), ('mig17', (-2.0, .3, .3), (-1.6, 2.9, .46), NILE17, (('egypt', '205th Air Brigade, Salihiya', '2961'), ('syria', '15th Brigade, Khalkhalah', '1062'))),
        ('su7', (-3.4, .1, .4), (-2.8, 2.7, .5), {}, (('egypt', '104th Air Brigade, Kutamiya', '7664'), ('egypt', '205th Air Brigade, Bilbeis', '7912'), ('syria', '53rd Squadron, Dumeir', '882'))), ('su17', None, None, dict(seatan='nilsand', seagreen='nilgreen', flankdn='nilblue'), (('syria', '54th Squadron, Dumeir', '3011'), ('egypt', 'Trials flight, Beni Suef', '7710'))), ('hunter', (-2.6, .2, .34), (-1.6, 3.2, .5), {}, (('egypt', 'Iraqi volunteers, Quwaysina', '570'), ('egypt', 'Second flight, Quwaysina', '661')))):
    for nat, unit, n in units: add(body, nat, unit, Y73, EG(n), sw, **({'body_at': at, 'wing_at': on} if at else {}))
# ---- Iran and Iraq, 1980
I80 = 'iran80'; IRF = lambda n: [('flag', 'iran', .5, .74, .19), text(n, .5, .36, .18, 'pblack')]
team('f14a', 'iran', [('81st Fighter Squadron, Isfahan', IRF('3-6020')), ('82nd Fighter Squadron, Isfahan', IRF('3-6051')), ('72nd Fighter Squadron, Shiraz', IRF('3-6024'))], I80, swap=dict(gull='iraqsand', snowy='low36', black='iraqsand', flapwhite='iraqsand'))
team('f4', 'iran', [('31st Fighter Squadron, Hamadan', IRF('3-6552')), ('33rd Fighter Squadron, Hamadan', IRF('3-6630')), ('61st Fighter Squadron, Bushehr', IRF('3-6698'))], I80, swap=dict(seatan='sand', seagreen='kiwi', seadark='brun', snowy='low36'))
team('f5e', 'iran', [('41st Fighter Squadron, Dezful', IRF('3-7012')), ('42nd Fighter Squadron, Dezful', IRF('3-7058'))], I80, swap=dict(seatan='sand', seagreen='kiwi', seadark='brun', snowy='low36'))
add('su7', 'iraq', '5 Squadron, Kirkuk', I80, IQ('759'), body_at=(-3.4, .1, .4), wing_at=(-2.8, 2.7, .5)); add('hunter', 'iraq', '29 Squadron, H-3', I80, IQ('663'), body_at=(-2.6, .2, .34), wing_at=(-1.6, 3.2, .5)); add('hunter', 'jordan', '1 Squadron, Mafraq', (), [text('714', .5, .4, .18, 'pblack')], body_at=(-2.6, .2, .34), wing_at=(-1.6, 3.2, .5)); add('hunter', 'swiss', 'Flieger Staffel 7', (), [text('J-4040', .5, .4, .14, 'pblack')], dict(nilsand='low35', nilgreen='kiwi', nilblue='low36'), body_at=(-2.6, .2, .34), wing_at=(-1.6, 3.2, .5))
# ---- the Baltic, 1984
B84 = 'baltic84'
team('ja37', None, [('F 13 Bravalla, Norrkoping', [text('13', .5, .45, .4, 'pred')]), ('F 17 Blekinge, Ronneby', [text('17', .5, .45, .4, 'pgold')]), ('F 21 Norrbotten, Lulea', [text('21', .5, .45, .4, 'porange')]), ('F 4 Jamtland, Froson', [text('04', .5, .45, .4, 'pblue')])], B84)
for u, n, c in (('F 7 Skaraborg, Satenas', '07', 'pwhite'), ('F 6 Vastgota, Karlsborg', '06', 'pred'), ('F 15 Halsinge, Soderhamn', '15', 'pgold')): add('viggen', None, u, B84, [text(n, .5, .45, .4, c)])
for u, n, c in (('F 10 Skane, Angelholm', '10', 'porange'), ('F 10 Skane, second squadron', '43', 'pgold')): add('draken', None, u, B84, [text(n, .5, .45, .4, c)])
for b, u, n in (('mig23', '655th Fighter Regiment, Parnu', ''), ('mig23', '425th Fighter Regiment, Haapsalu', '14'), ('mig23', '656th Fighter Regiment, Tapa', '27'), ('bis21', '899th Fighter Regiment, Lielvarde', ''), ('bis21', '53rd Guards Regiment, Siauliai', '08'), ('su15', '54th Guards Regiment, Vainode', ''), ('su24', '668th Bomber Regiment, Tukums', ''), ('su24', '4th Guards Naval Regiment, Chkalovsk', '41'), ('su17', '846th Guards Naval Regiment, Chkalovsk', ''), ('mig25', '47th Guards Reconnaissance Regiment', '')): add(b, 'ussr', u, B84, RW(.42)+([text(n, .5, .26, .15, 'pblue')] if n else []))
# ---- Helicopters of 3.0. They have no fin to speak of, so what tells a unit stands on the boom, the doors and the nose: `on` is a list of (picture, x, half height, z or None for the middle of the side there).
CROSS = [bar(-1, -1, 1, 1, 'pwhite'), bar(-.75, -.25, .75, .25, 'pred'), bar(-.25, -.75, .25, .75, 'pred')]; say = lambda t, x, size, mat='pblack', z=None: (words(t, mat)[0], x, size, z)
HOOP = lambda mat, wide=.4: [bar(-wide, -1.6, wide, 1.6, mat)]; SIGN = lambda k, mat: {'tri': [([(-1, -.8), (1, -.8), (0, .95)], mat)], 'square': [bar(-.8, -.8, .8, .8, mat)], 'round': [disc(1, mat)], 'diamond': [([(0, 1), (.8, 0), (0, -1), (-.8, 0)], mat)], 'heart': pic(HEART, mat), 'skull': pic(SKULL, mat), 'bolt': pic(BOLT, mat), 'cat': pic(CAT, mat), 'bird': pic(BIRD, mat), 'spade': pic(SPADE, mat), 'cross': CROSS, 'snake': pic(SNAKE, mat)}[k]
def rotary(body, nat, war, boom, door, units, swap=None, at=None):
    """`boom` and `door` are places along the body; a unit is (name, words on the boom, colour of the words, sign on the door, its colour, and a swap of its own)."""
    for unit, t, mat, sign, c, *own in units: add(body, nat, unit, own[1] if len(own) > 1 else war, (), {**(swap or {}), **(own[0] if own else {})}, on=([say(t, boom, .13, mat)] if t else [])+([(SIGN(sign, c), door, .3, None)] if sign else []), **({'body_at': at} if at else {}))
A7, V7, F8, B8, G9, I8 = 'arctic75', 'vietnam72', 'falklands82', 'baltic84', 'gulf91', 'iran80'; USA, USMC, USN, USF = 'UNITED STATES ARMY', 'MARINES', 'NAVY', 'U.S. AIR FORCE'
SAND = dict(armyod='sand', armyodlow='sand'); TAN3 = dict(armyod='sand', armyodlow='brun')
rotary('huey', None, V7, -4.6, -1.8, [('1st Cavalry Division, 227th Aviation', USA, 'pwhite', 'tri', 'pgold'), ('101st Airborne, 158th Aviation', USA, 'pwhite', 'diamond', 'pwhite'), ('335th Assault Company Cowboys', USA, 'pwhite', 'heart', 'pred'), ('57th Medical Detachment, Dustoff', USA, 'pwhite', 'cross', 'pred'), ('190th Assault Company Spartans', USA, 'pwhite', 'skull', 'pwhite'), ('Army, Alaska', USA, 'pwhite', 'round', 'pred', {}, A7)])
rotary('huey', 'southviet', V7, -5.8, -1.8, [('219th Squadron King Bee', 'VNAF', 'pwhite', 'bird', 'pgold')], at=(-3.6, .2, .3))
rotary('huey', 'taiwan', T, -5.8, -1.8, [('Army Aviation, 602nd Brigade', 'ARMY', 'pwhite', 'cat', 'pwhite'), ('Army Aviation, rescue flight', 'ARMY', 'pwhite', 'cross', 'pred')], at=(-3.6, .2, .28)); rotary('huey', 'israel', Y73, -5.8, -1.8, [('124 Squadron Rolling Sword, Palmachim', '', 'pwhite', 'bird', 'pwhite'), ('Unit 669, rescue', '', 'pwhite', 'cross', 'pred')], TAN3, (-3.6, .2, .28))
rotary('huey', 'iran', I8, -5.8, -1.8, [('Army Aviation, Kermanshah', '5-4021', 'pblack', 'tri', 'pblack'), ('Army Aviation, hospital flight', '5-4177', 'pblack', 'cross', 'pred')], TAN3, (-3.6, .2, .26)); rotary('huey', 'canada', A7, -5.8, -1.8, [('CH-118 Iroquois, Base Rescue Cold Lake', 'CANADA', 'pwhite', None, '', dict(armyod='pgold', armyodlow='pred')), ('CH-118 Iroquois, 403 Squadron', 'CANADA', 'pwhite', 'bolt', 'pwhite')], at=(-3.6, .2, .28))
rotary('huey', 'germanylow', B8, -5.8, -1.8, [('LTG 62, Holzdorf', 'LUFTWAFFE', 'pblack', None, ''), ('Heeresflieger, Rheine', 'HEER', 'pblack', 'cross', 'pred')], at=(-3.6, .2, .28)); rotary('huey', 'norway', (A7, 'arctic30'), -5.8, -1.8, [('720 Squadron, Rygge', 'LUFTFORSVARET', 'pwhite', None, '')], at=(-3.4, .2, .28))
rotary('hogs', None, V7, -4.6, -1.8, [('174th Assault Company Sharks', USA, 'pwhite', 'cat', 'pred'), ('114th Assault Company Cobras', USA, 'pwhite', 'snake', 'pgold'), ('HA(L)-3 Seawolves', USN, 'pwhite', 'cat', 'pwhite')])
rotary('cobra', None, (V7, E85, G9), -4.8, -1.6, [('F Battery, 79th Artillery Blue Max', USA, 'pwhite', 'spade', 'pblue'), ('1st Squadron, 9th Cavalry', USA, 'pwhite', 'tri', 'pgold'), ('235th Company Delta Devils', USA, 'pwhite', 'skull', 'pwhite')]); rotary('cobra', 'iran', I8, -5.8, -1.7, [('AH-1J, Army Aviation, Kermanshah', '3-4401', 'pblack', None, ''), ('AH-1J, Army Aviation, Masjed Soleyman', '3-4458', 'pblack', 'tri', 'pblack')], TAN3, (-3.8, .2, .24))
rotary('chinook', None, V7, -3., 1., [('213th Company Black Cats', USA, 'pwhite', 'cat', 'pblack'), ('228th Battalion, 1st Cavalry', USA, 'pwhite', 'tri', 'pgold')]); rotary('chinook', None, (G9, E85), -3., 1., [('101st Airborne, 159th Aviation', USA, 'pblack', 'diamond', 'pblack'), ('180th Company Big Windy, Schwaebisch Hall', USA, 'pblack', 'bolt', 'pblack')])
rotary('chinook', None, A7, -3., 1., [('242nd Company Sugar Bears, Fairbanks', USA, 'pwhite', 'square', 'porange')]); rotary('chinook', 'canada', A7, -3.4, 1., [('CH-147, 450 Squadron, Ottawa', 'CANADA', 'pwhite', None, '')], at=(3., .1, .4))
rotary('chinook', 'iran', I8, -3.4, 1., [('Army Aviation, Isfahan', '5-4070', 'pblack', None, '')], TAN3, (3., .1, .4)); rotary('chinook', 'taiwan', T, -3.4, 1., [('Army Aviation, 603rd Brigade', 'ARMY', 'pwhite', None, '')], at=(3., .1, .4)); rotary('chinook', 'britainlow', G9, -3.4, 1., [('18 Squadron, Odiham', 'ROYAL AIR FORCE', 'pblack', 'snake', 'pblack', SAND)], at=(3., .1, .4))
rotary('jollyg', None, V7, -5.2, 1.5, [('37th Rescue Squadron, Da Nang', USF, 'pblack', None, ''), ('40th Rescue Squadron, Nakhon Phanom', USF, 'pblack', 'cat', 'pgreen')])
rotary('seaking', None, V7, -5.4, 1.4, [('HS-4 Black Knights', USN, 'pwhite', 'spade', 'pblack'), ('HS-8 Eightballers', USN, 'pwhite', 'round', 'pblack')], dict(seagrey='snowy')); rotary('seaking', None, A7, -5.4, 1.4, [('HS-3 Tridents', USN, 'pblack', 'bolt', 'pgold'), ('HS-11 Dragonslayers', USN, 'pblack', 'snake', 'pblue')])
rotary('seaking', 'canada', A7, -5.4, 1.4, [('CH-124, HS 443 Squadron, Shearwater', 'CANADA', 'pblack', None, ''), ('CH-124, HS 423 Squadron, Shearwater', 'CANADA', 'pblack', 'bird', 'pblue')], at=(-2.6, -.1, .34)); rotary('seaking', 'britainlow', F8, -5.4, 1.4, [('846 Naval Air Squadron, HMS Fearless', 'ROYAL NAVY', 'pblack', None, ''), ('846 Naval Air Squadron, HMS Intrepid', 'ROYAL NAVY', 'pblack', 'bolt', 'pblack')], dict(seagrey='rngreen'), (-2.6, -.1, .34)); rotary('seaking', 'britain', (), -5.4, 1.4, [('820 Naval Air Squadron, HMS Invincible', 'ROYAL NAVY', 'pwhite', None, '')], dict(seagrey='rnblue'), (-2.6, -.1, .34))
rotary('sioux', None, K5, -4., .0, [('2nd Helicopter Detachment, MASH 8055', '', 'pwhite', 'cross', 'pred'), ('3rd Helicopter Detachment', '', 'pwhite', 'cross', 'pred'), ('VMO-6, Marines', '', 'pwhite', 'round', 'pblue')])
rotary('h19', None, K5, -4.8, .2, [('HMR-161, Marines', USMC, 'pwhite', None, '', dict(armyod='deckblue')), ('6th Transportation Company', USA, 'pwhite', 'cross', 'pred'), ('3rd Air Rescue Squadron', 'U.S. AIR FORCE RESCUE', 'pblack', None, '', dict(armyod='silver'))])
rotary('blackhawk', None, (G9, E85), -5.2, -1.65, [('101st Airborne, 101st Aviation', USA, 'pblack', 'diamond', 'pblack'), ('82nd Airborne, 82nd Aviation', USA, 'pblack', 'tri', 'pblack'), ('45th Medical Company, Dustoff', USA, 'pblack', 'cross', 'pred')])
rotary('blackhawk', None, (T3, K3, M3), -5.2, -1.65, [('25th Combat Aviation Brigade, Hawaii', USA, 'pblack', 'bolt', 'pblack'), ('2nd Combat Aviation Brigade, Humphreys', USA, 'pblack', 'square', 'pblack'), ('1st Battalion, 52nd Aviation, Fort Wainwright', USA, 'pblack', 'bird', 'pblack'), ('C Company, 1-52nd, Arctic Dustoff', USA, 'pblack', 'cross', 'pred')])
rotary('blackhawk', 'taiwanlow', T3, -5.6, -1.65, [('Army Aviation, 601st Brigade', '901', 'pblack', 'cat', 'pblack')], at=(-3.3, .1, .3)); rotary('blackhawk', 'korealow', K3, -5.6, -1.65, [('Army Aviation Command, Icheon', 'ROKA', 'pblack', 'cat', 'pblack')], at=(-3.3, .1, .3)); rotary('blackhawk', 'china', T3, -5.6, -1.65, [('Z-20, 73rd Group Army Aviation', 'LH954', 'pwhite', None, ''), ('Z-20, 121st Air Assault Brigade', 'LH971', 'pwhite', None, '')], dict(hawkgreen='plagreen'), (-3.3, .1, .3))
rotary('apache', None, (G9, E85), -5.4, -1.4, [('1st Battalion, 101st Aviation Expect No Mercy', USA, 'pblack', 'diamond', 'pblack'), ('2nd Squadron, 6th Cavalry, Illesheim', USA, 'pblack', 'spade', 'pblack'), ('1st Cavalry Division, 227th Aviation', USA, 'pblack', 'tri', 'pblack')])
rotary('longbow', None, (T3, K3, M3), -5.4, -1.4, [('1st Battalion, 25th Aviation, Fort Wainwright', USA, 'pblack', 'bolt', 'pblack'), ('4th Battalion, 2nd Aviation, Humphreys', USA, 'pblack', 'square', 'pblack')]); rotary('longbow', 'taiwanlow', T3, -5.6, -1.4, [('Army Aviation, 602nd Brigade', '803', 'pblack', 'bird', 'pblack')], at=(-3.4, .1, .28)); rotary('longbow', 'korealow', K3, -5.6, -1.4, [('901st Attack Battalion, Icheon', 'ROKA', 'pblack', 'snake', 'pblack')], at=(-3.4, .1, .28))
rotary('cobraw', None, G9, -4.8, -1.6, [('HMLA-367 Scarface', USMC, 'pblack', 'skull', 'pblack'), ('HMLA-369 Gunfighters', USMC, 'pblack', 'spade', 'pblack')]); rotary('cobraw', 'taiwanlow', T, -5.6, -1.7, [('Army Aviation, 602nd Brigade', '518', 'pblack', 'snake', 'pblack'), ('Army Aviation, 601st Brigade', '532', 'pblack', 'cat', 'pblack')], dict(cobragrey='armyod'), (-3.8, .2, .24))
rotary('huey2', None, G9, -4.6, -1.8, [('HMLA-369 Gunfighters', USMC, 'pwhite', 'spade', 'pwhite'), ('HMLA-267 Stingers', USMC, 'pwhite', 'bolt', 'pwhite')]); rotary('huey2', 'canadalow', M3, -5.8, -1.8, [('CH-146 Griffon, 408 Squadron, Edmonton', 'CANADA', 'pblack', 'bird', 'pblack'), ('CH-146 Griffon, 417 Squadron, Cold Lake', 'CANADA', 'pblack', 'cross', 'pred')], at=(-3.6, .2, .28))
rotary('seahawk', None, (G9, T), -6.2, -1.65, [('HSL-46 Grandmasters', USN, 'pblack', 'spade', 'pblack'), ('HSL-51 Warlords, Atsugi', USN, 'pblack', 'diamond', 'pred'), ('HSL-44 Swamp Fox', USN, 'pblack', 'cat', 'pblack')]); rotary('seahawk', None, (T3, K3, M3), -6.2, -1.65, [('HSM-77 Saberhawks', USN, 'pblack', 'bolt', 'pblack'), ('HSM-70 Spartans', USN, 'pblack', 'tri', 'pblack')])
rotary('pavehawk', None, (G9, T, T3, K3, M3), -5.4, -1.65, [('33rd Rescue Squadron, Kadena', USF, 'pblack', 'tri', 'pgreen'), ('210th Rescue Squadron, Alaska', USF, 'pblack', 'square', 'pblue'), ('55th Special Operations Squadron', USF, 'pblack', 'skull', 'pblack')])
rotary('chinookf', None, (T3, K3, M3), -3., 1., [('B Company, 1-52nd Sugar Bears, Fort Wainwright', USA, 'pblack', 'square', 'pblack'), ('3rd Battalion, 25th Aviation, Hawaii', USA, 'pblack', 'bolt', 'pblack')]); rotary('chinookf', 'canadalow', M3, -3.4, 1., [('CH-147F, 450 Squadron, Petawawa', 'CANADA', 'pblack', None, '')], at=(3., .1, .4)); rotary('chinookf', 'korealow', K3, -3.4, 1., [('301st Battalion, Icheon', 'ROKA', 'pblack', None, '')], at=(3., .1, .4))
rotary('osprey', None, (T3, K3), -4.2, .8, [('VMM-265 Dragons, Futenma', USMC, 'pblack', 'snake', 'pblack'), ('VMM-262 Flying Tigers, Futenma', USMC, 'pblack', 'cat', 'pblack')]); rotary('osprey', None, (T3, M3), -4.2, .8, [('CMV-22B, VRM-30 Titans', USN, 'pblack', 'bolt', 'pblack')]); rotary('osprey', None, M3, -4.2, .8, [('VMM-263 Thunder Chickens', USMC, 'pblack', 'bird', 'pblack')]); rotary('osprey', 'japanlow', (), -4.4, .8, [('Transport Aviation Group, Kisarazu', '91705', 'pblack', None, '')], at=(2.6, .1, .34))
rotary('wessex', 'britainlow', F8, -5.4, -1.2, [('845 Naval Air Squadron Junglies', 'ROYAL NAVY', 'pblack', None, ''), ('848 Naval Air Squadron', 'ROYAL NAVY', 'pblack', 'bolt', 'pblack'), ('847 Naval Air Squadron', 'ROYAL NAVY', 'pblack', 'tri', 'pblack')], at=(-3., .1, .3))
rotary('lynx', 'britain', F8, -4.6, -.6, [('815 Squadron, HMS Coventry Flight', 'ROYAL NAVY', 'pwhite', None, ''), ('815 Squadron, HMS Alacrity Flight', 'ROYAL NAVY', 'pwhite', 'diamond', 'pred')], at=(-2.5, .1, .26)); rotary('lynx', 'britainlow', (B8, E85), -4.6, -.6, [('815 Squadron, HMS Battleaxe Flight', 'ROYAL NAVY', 'pblack', None, '')], at=(-2.5, .1, .26)); rotary('lynx', 'germanylow', B8, -4.6, -.6, [('MFG 3, Nordholz', 'MARINE', 'pblack', None, '')], dict(rnblue='low35'), (-2.5, .1, .26)); rotary('lynx', 'denmark', (B8,), -4.6, -.6, [('Naval Air Squadron, Vaerlose', 'NAVY', 'pwhite', None, '')], at=(-2.5, .1, .26))
rotary('puma', 'argentina', F8, -5.4, -1.5, [('601 Combat Aviation Battalion', 'EJERCITO', 'pwhite', None, ''), ('Prefectura Naval', 'PREFECTURA NAVAL', 'pblack', None, '', dict(armyod='snowy', armyodlow='pred'))], at=(-3.2, .1, .3)); rotary('puma', 'francelow', (), -5.4, -1.5, [('1st Combat Helicopter Regiment', 'ARMEE DE TERRE', 'pblack', None, '')], at=(-3.2, .1, .3))
rotary('gazelle', 'iraq', (I8, G9), -4., -1., [('Army Aviation, 30th Squadron', '4213', 'pblack', None, ''), ('Army Aviation, 88th Squadron', '4240', 'pblack', 'tri', 'pblack')], at=(-2.2, .0, .2)); rotary('gazelle', 'britainlow', F8, -4., -1., [('3 Commando Brigade Air Squadron', 'ROYAL MARINES', 'pblack', None, '')], dict(sandtan='rngreen'), (-2.2, .0, .2)); rotary('gazelle', 'syria', (), -4., -1., [('976th Squadron, 1982', '1312', 'pblack', None, '')], at=(-2.2, .0, .2))
rotary('mi4', 'ussr', 'bering65', -5.4, -1., [('Border Guards, Provideniya', '27', 'pwhite', None, ''), ('Polar Aviation, Anadyr', '08', 'pwhite', 'round', 'pred')], at=(-3.4, .2, .32)); rotary('mi4', 'vietnam', (V6, V7), -5.4, -1., [('919th Transport Regiment, Gia Lam', '510', 'pwhite', None, ''), ('Medical flight, Gia Lam', '526', 'pwhite', 'cross', 'pred')], at=(-3.4, .2, .32)); rotary('mi8', 'vietnam', V7, -6., 2., [('919th Transport Regiment, Hoa Lac', '7618', 'pwhite', None, '')], at=(-4.4, .4, .34))
rotary('mi4', 'syria', Y73, -5.4, -1., [('Commandos of Mount Hermon', '1140', 'pblack', None, '')], dict(sovgreen='nilsand'), (-3.4, .2, .32)); rotary('mi8', 'egypt', Y73, -6., 2., [('182nd Air Brigade, Kom Awshim', '1424', 'pblack', None, ''), ('Hospital flight, Cairo', '1450', 'pblack', 'cross', 'pred')], dict(sovgreen='nilsand'), (-4.4, .4, .34)); rotary('mi8', 'syria', Y73, -6., 2., [('Commando Transport, Marj Ruhayyil', '1281', 'pblack', None, '')], dict(sovgreen='nilsand'), (-4.4, .4, .34))
rotary('mi8', 'iraq', (I8, G9), -6., 2., [('Army Aviation, 4 Squadron', '1132', 'pblack', None, ''), ('Army Aviation, hospital flight', '1160', 'pblack', 'cross', 'pred')], dict(sovgreen='nilsand'), (-4.4, .4, .34)); rotary('hind', 'iraq', (I8, G9), -6.2, .2, [('Army Aviation, 66 Squadron', '2110', 'pblack', None, ''), ('Army Aviation, 61 Squadron', '2122', 'pblack', 'skull', 'pblack')], dict(sovcamo='nilsand'), (-3.6, .3, .32))
rotary('mi8', 'ussr', ('bering65', A7, B8), -6., 2., [('793rd Helicopter Regiment', '36', 'pwhite', None, ''), ('Northern Fleet, Severomorsk', '14', 'pred', None, ''), ('Medical flight', '41', 'pwhite', 'cross', 'pred')], at=(-4.4, .4, .36)); rotary('mi17', 'ussr', E85, -6., 2., [('239th Guards Helicopter Regiment, Brandis', '52', 'pgold', None, ''), ('337th Helicopter Regiment, Mahlwinkel', '07', 'pred', None, '')], at=(-4.4, .4, .36))
rotary('mi17', 'russia', M3, -6., 2., [('Arctic Brigade, Alakurtti', 'RF-04512', 'pred', None, '')], dict(sovcamo='rusgreen'), (-4.4, .4, .36)); rotary('mi17', 'nkorea', K3, -6., 2., [('Air Transport Regiment, Sunchon', '862', 'pwhite', None, '')], at=(-4.4, .4, .34)); rotary('mi17', 'china', (T, T3), -6., 2., [('1st Army Aviation Brigade', 'LH92703', 'pwhite', None, ''), ('10th Army Aviation Brigade', 'LH94771', 'pwhite', None, '')], dict(sovcamo='plagreen'), (-4.4, .4, .34))
rotary('hind', 'ussr', (B8, E85), -6.2, .2, [('178th Attack Regiment, Stendal', '09', 'pgold', None, ''), ('336th Attack Regiment, Nohra', '33', 'pred', 'bird', 'pgold')], at=(-3.6, .3, .34)); rotary('hind', 'nkorea', K3, -6.2, .2, [('64th Helicopter Regiment, Kwaksan', '702', 'pwhite', None, '')], at=(-3.6, .3, .32)); rotary('hindp', 'ussr', (B8, E85), -6.2, .2, [('172nd Attack Regiment, Parchim', '18', 'pgold', None, ''), ('487th Attack Regiment, Prenzlau', '24', 'pred', 'cat', 'pgold')], at=(-3.6, .3, .34)); rotary('hindp', 'gdr', (), -6.2, .2, [('KHG 5 Adolf von Luetzow, Basepohl', '387', 'pwhite', None, '')], at=(-3.6, .3, .34))
rotary('mi14', 'ussr', (A7, B8), -6., 2., [('Northern Fleet, 830th Regiment', '27', 'pred', None, ''), ('Baltic Fleet, 745th Squadron, Donskoye', '15', 'pblue', None, '')], at=(-4.4, .4, .36)); rotary('mi14', 'gdr', (), -6., 2., [('MHG 18 Kurt Barthel, Parow', '617', 'pblack', None, '')], at=(-4.4, .4, .34)); rotary('helix', 'ussr', (B8, E85), -4., .2, [('Baltic Fleet, 745th Squadron', '08', 'pred', None, ''), ('Northern Fleet, 830th Regiment', '22', 'pblue', None, '')], at=(-1.8, .1, .3)); rotary('helix', 'russia', M3, -4., .2, [('Northern Fleet, 830th Regiment, Severomorsk', '45', 'pred', None, '')], at=(-1.8, .1, .3)); rotary('helix', 'china', T3, -4., .2, [('East Sea Fleet, destroyer flight', '9134', 'pblack', None, '')], dict(seagrey='low36'), (-1.8, .1, .28))
rotary('ka52', 'russia', M3, -5.2, -1.2, [('15th Army Aviation Brigade, Ostrov', 'RF-91332', 'pwhite', None, ''), ('18th Army Aviation Brigade, Khabarovsk', 'RF-90304', 'pwhite', None, '')], at=(-3., .2, .32)); rotary('mi28', 'russia', M3, -5.6, -1.2, [('344th Combat Centre, Torzhok', 'RF-13489', 'pwhite', None, ''), ('487th Regiment, Budyonnovsk', 'RF-95347', 'pwhite', None, '')], at=(-3.4, .1, .32)); rotary('z10', 'china', T3, -5.4, -1.2, [('73rd Group Army Aviation', 'LH95701', 'pwhite', None, ''), ('71st Group Army Aviation', 'LH94118', 'pwhite', 'bolt', 'pwhite')], at=(-3.2, .1, .3))

# ---- Aircraft that hunt submarines
C6, B6 = 'bering65', 'bering30'; code = lambda t, c='mark', z=.42, h=.17: [text(t, .5, z, h, c)]
team('p3', None, [('VP-9 Golden Eagles', bands((.8, .97, 'pblue'))+code('PD', 'pblack')+[('badge', pic(BIRD, 'pgold'), .5, .68, .24)], A7), ('VP-8 Fighting Tigers', bands((.8, .97, 'pgold'))+code('LC', 'pblack')+[('badge', pic(CAT, 'pblack'), .5, .68, .24)], (A7, B8)), ('VP-4 Skinny Dragons', bands((.86, .97, 'pgreen'))+code('YD', 'pblack'), (T, K3)), ('VP-40 Fighting Marlins', bands((.86, .97, 'pred'))+code('QE', 'pblack'), (T, T3, M3, B6)), ('VP-46 Grey Knights', bands((.8, .97, 'pblack'))+code('RC', 'pblack'), (T3, B6))])
team('p3', 'canada', [('CP-140 Aurora, 407 Squadron Comox', bands((.86, .97, 'pred'))+code('140', 'pblack'), (M3, B6)), ('CP-140 Aurora, 405 Squadron Greenwood', bands((.86, .97, 'pblue'))+code('140', 'pblack'), M3)]); team('p3', 'norway', [('333 Squadron, Andoya', code('576', 'pblack'), A7)]); team('p3', 'japan', [('4th Fleet Air Wing, Atsugi', code('5042', 'pblack', .42, .13), ())]); team('p3', 'korea', [('613 Squadron, Pohang', code('9510', 'pblack', .42, .13), K3)])
team('argus', 'canada', [('404 Squadron, Greenwood', code('10732', 'pblack', .36, .11), (A7, C6)), ('407 Demon Squadron, Comox', bands((.88, .97, 'pred'))+code('10741', 'pblack', .36, .11), (A7, C6)), ('415 Swordfish Squadron, Summerside', bands((.88, .97, 'pblue'))+code('10718', 'pblack', .36, .11), A7)])
team('viking', None, [('VS-21 Fighting Redtails', bands((.8, .97, 'pred'))+navy('NF', c=.45), T), ('VS-29 Dragonfires', bands((.86, .97, 'pblack'))+navy('NH', c=.45), T), ('VS-33 Screwbirds', bands((.86, .97, 'pgold'))+navy('NG', c=.45), T), ('VS-22 Checkmates', bands((.74, .97, 'pred'), (.8, .91, 'pwhite'))+navy('AC', c=.4), A7), ('VS-30 Diamondcutters', bands((.86, .97, 'pblue'))+navy('AD', c=.45), A7)])
team('s2f', None, [('VS-37 Sawbucks', bands((.8, .97, 'pred'))+navy('NV', c=.45), (C6, A7)), ('VS-21 Redtails', bands((.86, .97, 'pred'))+navy('RA', c=.45), C6), ('VS-41 Shamrocks', bands((.8, .97, 'pgreen'))+navy('RA', c=.45), C6)])
team('s2f', 'canada', [('VS 880, HMCS Bonaventure', code('1545', 'pblack', .45, .15), (C6, A7))]); team('s2f', 'argentina', [('Escuadrilla Antisubmarina, 25 de Mayo', code('2-AS-23', 'pblack', .45, .11), F8)]); team('s2f', 'taiwan', [('33rd Squadron, Pingtung', code('2209', 'pblack', .45, .15), T)]); team('s2f', 'japan', [('51st Squadron, Atsugi', code('4128', 'pblack', .45, .15), ())])
team('p8', None, [('VP-16 War Eagles', bands((.88, .97, 'mark'))+code('LF'), M3), ('VP-4 Skinny Dragons', code('YD')+[('badge', pic(BIRD, 'mark'), .5, .72, .22)], (T3, B6, K3)), ('VP-5 Mad Foxes', bands((.88, .97, 'pblack'))+code('LA'), (T3, B6))]); team('p8', 'canadalow', [('CP-8A Poseidon, 407 Squadron Comox', code('801'), (M3, B6)), ('CP-8A Poseidon, 404 Squadron Greenwood', code('804'), M3)]); team('p8', 'norwaylow', [('333 Squadron, Evenes', code('9582'), M3)]); team('p8', 'britainlow', [('120 Squadron, Lossiemouth', code('ZP801', 'mark', .42, .12), M3)]); team('p8', 'korealow', [('Air Wing 6, Pohang', code('230921', 'mark', .42, .1), K3)])
team('il38', 'ussr', [('24th Regiment, Severomorsk', [text('08', .5, .5, .18, 'pred')], (A7, B8)), ('77th Regiment, Nikolayevka', [text('19', .5, .5, .18, 'pblue')], C6)]); team('il38', None, [('Il-38N, 7050th Air Base, Severomorsk', [text('24', .5, .5, .18, 'pred')], M3), ('Il-38N, 317th Regiment, Yelizovo', [text('15', .5, .5, .18, 'pblue')], B6)])
team('be12', 'ussr', [('403rd Regiment, Severomorsk', [text('32', .5, .5, .2, 'pred')], A7), ('49th Squadron, Baltiysk', [text('17', .5, .5, .2, 'pblue')], B8), ('122nd Regiment, Yelizovo', [text('51', .5, .5, .2, 'pgold')], C6)])

# The Bering Strait. 1965: the Air Force still flies in silver and grey. 2030: whoever flies in the Arctic then flies here too
add('f4j', None, 'VF-92 Silver Kings', C6, bands((.74, .97, 'pgold'))+navy('NG', .3, 'pblack', .28)); add('f4j', None, 'VF-154 Black Knights', C6, bands((.7, .97, 'pblack'))+navy('NL', .3, 'pblack', .28)+[('badge', pic(SPADE, 'pwhite'), .5, .83, .2)]); add('f4j', None, 'VF-151 Vigilantes', C6, bands((.8, .97, 'pblack'), (.72, .78, 'pred'))+navy('NL', .3, 'pblack', .28))
add('a4', None, 'VA-94 Shrikes', C6, bands((.78, .97, 'porange'))+navy('NG', .34, 'pblack')); add('a4', None, 'VA-93 Blue Blazers', C6, bands((.78, .97, 'pblue'))+navy('NG', .34, 'pblack')); add('a4', None, 'VA-153 Blue Tail Flies', C6, bands((.6, .97, 'pblue'))+navy('NL', .3, 'pblack')+[('badge', pic(BIRD, 'pwhite'), .5, .8, .22)])
add('a6a', None, 'VA-85 Black Falcons', C6, bands((.78, .97, 'pblack'))+navy('NH', .36, 'pblack')+[('badge', pic(BIRD, 'pgold'), .5, .87, .2)])
add('f4c', None, '45th TFS Hoosier Hogs', C6, usaf('40-752', None, 'pblack', .42, .15)+cap(.9, 'pblue'), dress('gull', *CAMO)); add('f4c', None, '391st TFS Bold Tigers', C6, usaf('40-804', None, 'pblack', .42, .15)+cap(.9, 'pred'), dress('gull', *CAMO))
add('f100', None, '522nd TFS Fireballs', C6, usaf('55-3520', None, 'pblack', .42, .15)+cap(.86, 'pred'), dress('silver', *CAMO)); add('f100', None, '481st TFS Crusaders', C6, usaf('55-2895', None, 'pblack', .42, .15)+cap(.86, 'pgreen'), dress('silver', *CAMO))
add('f105', None, '80th TFS Headhunters', C6, usaf('24-361', None, 'pblack', .42, .15)+cap(.88, 'pgold'), dress('silver', *CAMO)); add('f105', None, '36th TFS Flying Fiends', C6, usaf('24-409', None, 'pblack', .42, .15)+cap(.88, 'pred'), dress('silver', *CAMO))
for b, sw in (('f13', {}), ('mig21pf', {}), ('mig19s', {}), ('mig17', dict(nvgreen='silver', nvdark='silver'))):
    for u, mat in (('Air Defence Forces, Ugolny', 'pblue'), ('Air Defence Forces, Provideniya', 'pred')): add(b, 'ussr', u, C6, [('badge', MARKS['ussr'], .5, .55, .36), ('band', .9, .97, mat)], sw)
team('f35a', 'canadalow', [('409 Nighthawk Squadron, Cold Lake', [('badge', pic(BIRD, 'pblack'), .5, .7, .3), text('17701', .5, .36, .14, 'mark')]), ('433 Porcupine Squadron, Bagotville', [('badge', pic(LEAF, 'mark'), .5, .7, .28), text('17712', .5, .36, .14, 'mark')]), ('401 Ram Squadron, Cold Lake', bands((.9, .97, 'pred'))+[text('17705', .5, .5, .16, 'mark')])], (M3, B6))
team('f35c', None, [('VFA-97 Warhawks, Theodore Roosevelt', navy('NG', .45, c=.45)+cap(.9, 'pred')), ('VFA-147 Argonauts, Abraham Lincoln', navy('NE', .45, c=.45)+cap(.9, 'pblue'))], B6)
for q in SCHEMES:
    if M3 in q['wars'] and B6 not in q['wars'] and (q['nat'] in (None, 'canadalow', 'usalow', 'russia')) and not any(k in q['unit'] for k in ('Lakenheath', 'Tophatters', 'Stingers')): q['wars'].append(B6)
    if q['body'] in ('voodoo', 'f104') and q['nat'] == 'canada' and A in q['wars']: q['wars'].append(C6)
REDS = {'su7', 'hunter', 'miragef1', 'j11', 'f21', 'mig29', 'jf17', 'su33', 'mig19', 'mig23', 'mig31', 'mig21pf', 'mig21mf', 'mig19s', 'mig17', 'f13', 'mig25', 'su15', 'su24', 'su17', 'bis21', 'j20', 'j35ch', 'j16', 'j10', 'j15t', 'su35', 'su57', 'su34', 'su30', 'mig15', 'yak9', 'la11', 'il10', 'su25'}
US_WAY = {'usa', 'usa44', 'usalow', None}
def coat(models, q, hulls):
    """What changes on the parts of an aircraft: {part: (faces to leave out, new faces)}."""
    out = {}
    for part in (q['body'], *PARTS.get(q['body'], ())):
        F = models[part]; main = part == q['body']
        if part not in hulls:
            idx = [i for i, f in enumerate(F) if f['m'] in DECAL and not (f['m'] in STRIPED and any(g['m'] == 'kreuz' for g in F) and not any(g['m'] == 'rlm65' or g['m'] == 'rlm76' for g in F))]; h = Hull(F, set(idx)); hulls[part] = (h, fin(h) if main else None, groups(F, idx), idx)
        h, tail, spots, idx = hulls[part]; C = Coat(h, tail); gone = []; sides = []; wings = []
        for lo, hi, ids in spots:
            c, d = (lo+hi)/2, hi-lo; up = d[2] < min(d[0], d[1])*.6 and d[2] < .5; mats = {F[i]['m'] for i in ids}; onfin = main and tail and not up and lo[2] > tail[2]-.15 and hi[0] < np.polyval(tail[1], tail[2])+.4
            if onfin:
                if q['nat'] or q['body'] not in REDS or q['fin']: gone += ids
            elif q['nat']:
                gone += ids
                if up: wings.append((c, min(d[0], d[1])/2))
                elif len(mats) > 1 or 'mark' in mats: sides.append((c, min(d[0], d[2])/2))
            elif not up and (len(mats) > 1 or mats & {'mark', 'kreuz'}): sides.append((c, min(d[0], d[2])/2))
        if q['nat']:
            mark = MARKS[q['nat']]; us = q['nat'] in US_WAY; seen = []
            if main and q.get('wing_at') and not wings: x, y, r = q['wing_at']; wings = [(np.array([x, y, 0.]), r), (np.array([x, -y, 0.]), r)]
            for c, r in wings:
                if any(np.hypot(c[0]-a, abs(c[1])-abs(b)) < r for a, b in seen): continue
                seen.append((c[0], c[1])); r = max(r, .3)
                for k in ((1, -1) if main else (1,)):
                    y = abs(c[1])*k if main else c[1]
                    for sg in (1, -1):
                        lefty = (y < 0) if main else part.endswith('l')
                        if us and lefty != (sg > 0): continue
                        C.flat(mark, (c[0], y, c[2]), 2, sg, r)
            if main and (q.get('body_at') or sides):
                (c, r) = (np.array([q['body_at'][0], 0, q['body_at'][1]]), q['body_at'][2]) if q.get('body_at') else max(sides, key=lambda s: s[1]); [C.flat(mark, c, 1, k, max(r, .2)) for k in (1, -1)]
        if main:
            if q.get('code'):
                a, b, mat, k = q['code']; (c, r) = max(sides, key=lambda s: s[1]) if sides else (np.array([q['body_at'][0], 0, q['body_at'][1]]), q['body_at'][2]) if q.get('body_at') else (np.array([-1.8, 0, .1]), .35); size = min(max(r, .22)*1.0, .42)*k
                for sg in (1, -1):
                    for t, w in ((a, 1), (b, -1)):       # the first letters stand towards the nose on the left side, and towards the tail on the right
                        if not t: continue
                        p, wide = words(t, mat); w *= 1 if sg < 0 else -1 if b else 1; off = (r*(2.75 if q['body'] in ('b17', 'b17e', 'b29s', 'b29p') else 2.05 if q['nat'] != 'usa42' and q['body'] in ('f4u', 'f6f', 'f4f', 'sbd', 'sb2c', 'tbf', 'p38', 'p51d', 'p47d', 'p47n', 'f6f5', 'p38j', 'f51', 'f4u4', 'f82', 'ad4', 'seafury', 'yak9', 'la11', 'il10', 'b24') else 1.1)+.12+wide*size)*w; x = dict(me262=3.4, me163=1.55, he162=2.3).get(q['body'], c[0]+off); tall = [z for z in np.arange(c[2]-1, c[2]+1, .06) if h.side(sg, x, z) is not None and abs(h.side(sg, x, z)) > .12]; C.flat(p, (x, 0, (tall[0]+tall[-1])/2 if tall else c[2]), 1, sg, min(size, (tall[-1]-tall[0])*.36) if tall else size)
            for p, x, size, z in q.get('on', ()):
                for sg in (1, -1):
                    if z is None: tall = [v for v in np.arange(-1.6, 2.6, .06) if h.side(sg, x, v) is not None and abs(h.side(sg, x, v)) > .12]; tall = max(np.split(np.array(tall), np.where(np.diff(tall) > .1)[0]+1), key=len) if tall else [0]; mid, room = (tall[0]+tall[-1])/2, (tall[-1]-tall[0])*.42
                    else: mid, room = z, size
                    C.flat(p, (x, 0, mid), 1, sg, max(min(size, room), .06))
            if q.get('cowl'): nose = max(p[0] for f in F for p in f['p']); [C.flat(q['cowl'], (nose-1.15, 0, .05), 1, sg, .34) for sg in (1, -1)]
            if q.get('nose'): p, w = words(q['nose'], 'mark'); [C.flat(p, (10.9, 0, .32), 1, -1, .2) if q['body'] == 'b29p' else C.flat(p, (4.4, 0, .1), 1, sg, .13) for sg in (1, -1)]
            for it in q['fin'] if tail and tail[4] > 3 else ():
                k, *v = it
                if k == 'band': C.band(*v)
                elif k == 'shape': C.shape(*v)
                elif k == 'rudder': n = len(v); [C.band(.04+.9*i/n, .04+.9*(i+1)/n, m, .72) for i, m in enumerate(v)]
                elif k == 'badge': C.badge(*v)
                elif k == 'flag': C.badge(CROSSY[v[0]], *v[1:])
                elif k == 'text':
                    s, c, z, size, mat = v; p, w = words(s, mat); chord = (np.polyval(tail[1], tail[2]+(tail[3]-tail[2])*z)-np.polyval(tail[0], tail[2]+(tail[3]-tail[2])*z)); size = min(size, chord*.44/w, chord*.94/(2*w+abs(tail[0][0])+abs(tail[1][0]))); C.k += 1
                    back = np.polyval(tail[0], tail[2]+(tail[3]-tail[2])*z); x = np.clip(back+chord*(1-c), back+(w+max(0, -tail[0][0]))*size, back+chord-(w+max(0, -tail[1][0]))*size);       # the corners of the letters stay on a swept fin
                    [C.flat(p, (x, 0, tail[2]+(tail[3]-tail[2])*z), 1, sg, size) for sg in (1, -1)]
        out[part] = (sorted(gone), C.out)
    return out
def scheme(k, keep):
    q = SCHEMES[k]; old = keep.get((q['body'], q['unit'].replace('\u2019', "'")))
    if old: return old|dict(wars=q['wars'])
    parts = coat(BARE, q, HULLS); return dict(body=q['body'], nat=q['nat'] or '', unit=q['unit'].replace('\u2019', "'"), wars=q['wars'], swap=q['swap'], parts={k: dict(gone=g, new=[dict(m=m, p=[[round(float(v), 3) for v in p] for p in pts]) for m, pts, _ in n]) for k, (g, n) in parts.items()})
BARE, HULLS = {}, {}
def sheet(models, keep={}):
    """Every scheme, ready for the game. Those in `keep`, by body and unit, are taken as they are."""
    BARE.update(models)
    with Pool(3) as p: return p.map(partial(scheme, keep=keep), range(len(SCHEMES)), 6)

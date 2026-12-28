"""Brushes for both cockpits. Places are in the game's 640x360 units, drawn three times finer, on a sheet wider and deeper than the screen so the pilot can look round."""
import json, math, os
import numpy as np
from PIL import Image, ImageDraw
from render import ramp, BAY, h2
S = int(os.environ.get('PIT_SCALE', 3)); X0, Y0, X1, Y1 = -240, -100, 880, 620; NW, NH = (X1-X0)*S, (Y1-Y0)*S
PANEL = ramp('191a20', '33353b', '56595d', '8d8f8c'); BLACK = ramp('08090e', '14161d', '24262d', '42464e'); SIDE = ramp('26282b', '4a4d4d', '777a74', 'b0b1a4')
YELLOW = ramp('4a3310', '94681c', 'd9a92e', 'f6dc6c'); RED = ramp('2e1018', '7a1f22', 'c43a30', 'ee7a5a'); PALE = ramp('5a5a5c', '8f8f8b', 'c6c4b8', 'efeadb'); GREY = ramp('2b3036', '596067', '8d959a', 'bcc2c3')
SUIT = ramp('1d2318', '3a4430', '5f6b4c', '8f9a74'); GLOVE = ramp('23261f', '4a4f42', '7b7f6c', 'adae97'); WEB = ramp('1c2024', '3a4147', '646d70', '969c98')
INK = (226, 222, 206); DULL = (150, 152, 148)
sx, sy = np.meshgrid((np.arange(NW)+.5)/S+X0, (np.arange(NH)+.5)/S+Y0); _i, _j = np.meshgrid(np.arange(NW), np.arange(NH)); D = BAY[_j % 2, _i % 2]; speck = (h2(_i, _j, 5)-.5)*.6
HERE = os.path.dirname(os.path.abspath(__file__)); GL = json.load(open(HERE+'/../assets/font.json')); FONT = np.array(Image.open(HERE+'/../assets/font.png').convert('RGBA'))[..., 3] > 127
class Pit:
    def __init__(s): s.c = np.zeros((NH, NW, 3), np.float32); s.a = np.zeros((NH, NW), np.float32); s.go()
    def go(s, ox=0, oy=0):
        """Moves everything drawn after it, so that a group of dials or switches can sit where the real aircraft has it."""
        s.ox, s.oy = ox, oy
    def win(s, a, b, c, d): return np.s_[max(0, int((b-Y0)*S)-3):max(0, min(NH, int((d-Y0)*S)+4)), max(0, int((a-X0)*S)-3):max(0, min(NW, int((c-X0)*S)+4))]
    def lay(s, w, m, col):
        """Mix a colour in by coverage `m`, 0 to 1."""
        m = np.clip(m, 0, 1).astype(np.float32); a = s.a[w]; n = m+a*(1-m); k = np.where(n > 0, m/np.maximum(n, 1e-6), 0)[..., None]; s.c[w] = s.c[w]*(1-k)+np.asarray(col, np.float32)*k; s.a[w] = n
    def paint(s, w, m, rp, v): s.lay(w, m, rp[np.clip(np.round(v+D[w]*.8+speck[w]), 0, 7).astype(int)])
    def shade(s, w, m, k): s.c[w] *= (1-np.clip(m, 0, 1)*k)[..., None]
    def zone(s, m, rp, v):
        a, b = np.flatnonzero(m.any(1)), np.flatnonzero(m.any(0))      # only where there is something to paint
        if len(a): w = np.s_[a[0]:a[-1]+1, b[0]:b[-1]+1]; s.paint(w, m[w], rp, np.broadcast_to(v, m.shape)[w])
    def box(s, x, y, w, h, rp=BLACK, v=2.6, edge=True, r=.8, drop=0, bevel=.7):
        """A plate with rounded corners, lit from the upper left; `drop` is how far its shadow falls."""
        x += s.ox; y += s.oy; q = s.win(x-1, y-1, x+w+1+drop, y+h+1+drop); X, Y = sx[q], sy[q]; f = lambda o=0: np.hypot(np.maximum(np.abs(X-o-x-w/2)-w/2+r, 0), np.maximum(np.abs(Y-o-y-h/2)-h/2+r, 0))-r
        if drop: s.shade(q, .5-f(drop)*1.2, .5)
        e = f(); m = .5-e*S; s.paint(q, m, rp, v-(Y-y)/h*.5)
        if edge: up = (X-x)/w+(Y-y)/h < 1; near = np.maximum(np.abs(X-x-w/2)-w/2, np.abs(Y-y-h/2)-h/2) > -bevel; s.paint(q, m*(near & up), rp, v+2.2*np.ones_like(X)); s.paint(q, m*(near & ~up), rp, v-1.8*np.ones_like(X))
    def disc(s, x, y, r, rp=BLACK, v=1.2, dome=0, drop=0):
        x += s.ox; y += s.oy; q = s.win(x-r-1, y-r-1, x+r+1+drop, y+r+1+drop); X, Y = sx[q]-x, sy[q]-y; d = np.hypot(X, Y)
        if drop: s.shade(q, (r-np.hypot(X-drop, Y-drop))*1.4+.4, .5)
        s.paint(q, (r-d)*S+.5, rp, v-(X+Y)/r*dome)
    def ring(s, x, y, r, w, col, a=0, b=math.tau):
        """Part of a circle, angles clockwise from the top."""
        x += s.ox; y += s.oy; q = s.win(x-r-w, y-r-w, x+r+w, y+r+w); X, Y = sx[q]-x, sy[q]-y; t = (np.arctan2(X, -Y)-a) % math.tau; s.lay(q, (w/2-np.abs(np.hypot(X, Y)-r))*S+.5, col) if b-a >= math.tau else s.lay(q, ((w/2-np.abs(np.hypot(X, Y)-r))*S+.5)*(t < b-a), col)
    def line(s, x, y, u, v, w=.5, col=INK):
        x += s.ox; u += s.ox; y += s.oy; v += s.oy; q = s.win(min(x, u)-w, min(y, v)-w, max(x, u)+w, max(y, v)+w); X, Y = sx[q]-x, sy[q]-y; a, b = u-x, v-y; t = np.clip((X*a+Y*b)/max(a*a+b*b, 1e-6), 0, 1); s.lay(q, (w/2-np.hypot(X-t*a, Y-t*b))*S+.5, col)
    def poly(s, pts, rp, v, slope=0):
        """A flat face; corners in order, bulging outwards."""
        pts = [(a+s.ox, b+s.oy) for a, b in pts]; xs, ys = [p[0] for p in pts], [p[1] for p in pts]; q = s.win(min(xs), min(ys), max(xs), max(ys)); X, Y = sx[q], sy[q]; m = np.full(X.shape, 9.); turn = sum(a[0]*b[1]-b[0]*a[1] for a, b in zip(pts, pts[1:]+pts[:1]))
        for (a, b), (c, d) in zip(pts, pts[1:]+pts[:1]): m = np.minimum(m, ((c-a)*(Y-b)-(d-b)*(X-a))*np.sign(turn)/max(math.hypot(c-a, d-b), 1e-6))
        s.paint(q, m*S+.5, rp, v+np.where(m < .7, 1.4, 0)-(Y-min(ys))*slope)
    def limb(s, x, y, r, u, v, e, rp, lum=4., fold=.5):
        """A sleeve or a trouser leg: a tapering round with creases."""
        x += s.ox; u += s.ox; y += s.oy; v += s.oy; k = max(r, e)+3; q = s.win(min(x, u)-k, min(y, v)-k, max(x, u)+k, max(y, v)+k); X, Y = sx[q]-x, sy[q]-y; a, b = u-x, v-y; n = math.hypot(a, b); t = np.clip((X*a+Y*b)/(n*n), 0, 1); R = r+(e-r)*t; p, z = X-t*a, Y-t*b; d = np.hypot(p, z)
        up = np.sqrt(np.clip(1-(d/R)**2, 0, 1)); l = (-p*.45-z*.55)/R*2.6+up*2.4-1.8; l += fold*np.sin(t*n/5.5+(p-z)/R*1.7)*np.sin(t*n/13+1.3+p/R)
        s.shade(q, (R+3-np.hypot(p-2, z-2))*.3, .35); s.paint(q, (R-d)*S+.5, rp, lum+l-np.where(d > R-.7, 1.6, 0))
    def screw(s, x, y, r=1.1): s.disc(x, y, r, PANEL, 5, .9, .4); s.line(x-r*.6, y+r*.4, x+r*.6, y-r*.4, .34, (22, 23, 30))
    def text(s, t, x, y, col=INK, k=1, mid=True):
        """Print in the game's own letters, `k` fine pixels to a dot; k=1 is engraving."""
        x += s.ox; y += s.oy; w = sum((3 if c == ' ' else GL.get(c, GL['?'])[1]+1) for c in t)-1; px = round((x-X0)*S-(w*k/2 if mid else 0)); py = round((y-Y0)*S)
        for c in t:
            if c == ' ': px += 3*k; continue
            g, n = GL.get(c, GL['?'])
            if px < 0 or py < 0 or px+n*k > NW or py+9*k > NH: return
            m = np.kron(FONT[:, g:g+n], np.ones((k, k))); s.lay(np.s_[py:py+m.shape[0], px:px+m.shape[1]], m, col); px += (n+1)*k
    def dial(s, x, y, r, labels=(), minor=4, title='', arcs=(), whole=False, square=True, note=''):
        """An instrument: black case with screws, glass, scale and figures. The game adds the hand."""
        if square:
            k = r+2.6; s.box(x-k, y-k, 2*k, 2*k, BLACK, 3.4, r=2, drop=1.4)
            for a in (-1, 1):
                for b in (-1, 1): s.screw(x+a*(k-2), y+b*(k-2), .95)
        else: s.disc(x, y, r+1.9, BLACK, 3.6, .8, 1.4)
        s.disc(x, y, r+.9, PANEL, 2.6, -1.8); s.disc(x, y, r, BLACK, .8, -.4)
        for a, b, col in arcs: s.ring(x, y, r-.8, .9, col, *((math.radians(-135+270*q)) for q in (a, b)))
        n = len(labels); span = (0, math.tau) if whole else (math.radians(-135), math.radians(270)); steps = n if whole else n-1
        for i in range(steps*(minor+1)+(0 if whole else 1)):
            t = span[0]+span[1]*i/(steps*(minor+1)); big = i % (minor+1) == 0; a, b = math.sin(t), -math.cos(t); o = r-(2.7 if big else 1.7); s.line(x+a*(r-.7), y+b*(r-.7), x+a*o, y+b*o, .55 if big else .3, INK if big else DULL)
        if not whole and r < 13: labels = ['', *labels[1:-1], '']                              # no room beside the name
        if r >= 9:
            for i, q in enumerate(labels): t = span[0]+span[1]*i/steps; o = r-5.2; s.text(str(q), x+math.sin(t)*o, y-math.cos(t)*o-1.3)
        if title: s.text(title, x, y+r*(.36 if r > 9 else .3), DULL)
        if note: s.text(note, x, y-r*.5, DULL)
        x += s.ox; y += s.oy; q = s.win(x-r, y-r, x+r, y+r); X, Y = sx[q]-x, sy[q]-y; s.lay(q, (np.hypot(X, Y) < r-.5)*(np.hypot(X+r*.5, Y+r*.9) < r*.95)*.07, (200, 215, 225))     # glass
    def slab(s, half, rp, lum=3.3, soft=1, roll=None, mirror=True, at=320):
        """A panel cut to its own outline: corners from the top middle down the right side to the bottom middle, as (out from the middle, y). `soft` rounds the corners off, `roll` is the padding along its upper edge."""
        pts = [(at+x, y) for x, y in half]+([(at-x, y) for x, y in half[::-1]] if mirror else [])
        for _ in range(soft): pts = [(a[0]*(1-t)+b[0]*t, a[1]*(1-t)+b[1]*t) for a, b in zip(pts, pts[1:]+pts[:1]) for t in (.25, .75)]
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]; q = s.win(min(xs)-6, min(ys)-6, max(xs)+6, max(ys)+8); h, w = sx[q].shape; big = Image.new('L', (w*2, h*2)); ImageDraw.Draw(big).polygon([((x-sx[q][0, 0])*S*2+1, (y-sy[q][0, 0])*S*2+1) for x, y in pts], fill=255); m = np.asarray(big.resize((w, h), Image.BOX), np.float32)/255
        def off(dx, dy): o = np.zeros_like(m); a, b = round(dx*S), round(dy*S); o[max(b, 0):h+min(b, 0), max(a, 0):w+min(a, 0)] = m[max(-b, 0):h-max(b, 0), max(-a, 0):w-max(a, 0)]; return o
        Y = sy[q]; s.shade(q, off(1, 4), .55); s.paint(q, m, rp, lum-(Y-min(ys))*.004); s.paint(q, m*(1-off(1, 1.3)), rp, lum+2.2+Y*0); s.paint(q, m*(1-off(-1, -1.6)), rp, lum-2+Y*0)
        if roll is not None: e = off(0, 5); s.paint(q, m*(1-e), roll, 4.6+Y*0); s.paint(q, m*(1-off(0, 1.6)), roll, 6.2+Y*0); s.shade(q, m*e*(1-off(0, 7)), .5)
    def toggle(s, x, y, q=1., up=True): s.disc(x, y, 2.3*q, PANEL, 4.6, 1, .8); s.disc(x, y, 1.4*q, BLACK, 1.4); e = y+(-3.8 if up else 3)*q; s.line(x, y, x, e, 1.1*q, (150, 152, 150)); s.disc(x, e, .95*q, PALE, 5.6, 1)
    def knob(s, x, y, r, t=.6, rp=BLACK): s.disc(x, y, r*1.35, PANEL, 2, .4); s.disc(x, y, r, rp, 3.4, 1.6, 1.2); s.disc(x, y, r*.68, rp, 4.2, .9); s.line(x, y, x+math.sin(t)*r*.9, y-math.cos(t)*r*.9, .7, INK)
    def cut(s, a, b, c, d): im = np.dstack([np.clip(s.c, 0, 255), s.a*255]).round().astype(np.uint8); return Image.fromarray(im[(b-Y0)*S:(d-Y0)*S, (a-X0)*S:(c-X0)*S])
    def save(s): return s.cut(X0, Y0, X1, Y1)
SWITCH = {'F6': ('ARM', 'MASTER ARM'), 'Z': ('AIR', 'AIR'), 'X': ('GND', 'GROUND'), 'V': ('SEL', 'SELECT'), '-': ('TGT-', 'TARGET -'), 'T': ('TGT+', 'TARGET +'), 'C': ('CHAFF', 'CHAFF'), 'F': ('FLARE', 'FLARE'), '0': ('ECM', 'JAMMER'), ';': ('NIGHT', 'NIGHT'), 'O': ('RNG', 'RANGE'), 'R': ('MODE', 'MODE'), 'N': ('SPD', 'SPEED'), 'K': ('ALT', 'ALTITUDE'), 'J': ('HDG', 'HEADING'), ',': ('MAP', 'MAP'), 'U': ('SIGHT', 'SIGHT'), 'L': ('LAMP', 'LAMPS'), '.': ('TIME', 'TIME'), 'F2': ('VIEW', 'VIEW'), 'F1': ('BOOK', 'BOOK'), 'I': ('PROBE', 'PROBE'), 'Enter': ('CAT', 'CATAPULT')}
PUSH = ('V', '-', 'T', 'C', 'F', 'O', 'R', ',', 'F2', 'F1', 'Enter')
def flip(p, k, x, y, w, h):
    """A small switch with its name engraved beside it. The game draws the bat, src/view.rs `bat`; those that only give a pulse are push buttons."""
    a, b = x+min(4.2, w*.24), y+h/2
    if k == 'F6': p.box(a-3.4, y+.7, 6.8, h-1.4, RED, 3, r=1, drop=.5)
    if k in PUSH: p.disc(a, b, 2.5, PANEL, 3.6, .8, .5); p.disc(a, b, 1.6, PALE if k not in 'CF' else YELLOW if k == 'C' else RED, 4.4, .9)
    else: p.disc(a, b, 2.5, PANEL, 4.4, 1, .6); p.disc(a, b, 1.4, BLACK, 1)
    p.text(SWITCH[k][w > 28], (a+3.4+x+w)/2, b-1.4)
def hoop(p, a, b, w, rp, lum, at=320, mirrors=(-.86, 0, .86)):
    """The canopy bow with its bolts and mirrors, round a middle that need not be the pilot."""
    r = (np.hypot((sx-at)/a, (sy-262)/b)-1)*a; k = (np.abs(r) < w) & (sy < 268); p.zone(k*1., rp, lum+r/w*1.8); p.zone((k & (r > w*.45) & (r < w*.6))*1., rp, lum+2.4); p.zone((k & (r < -w+1.2))*1., BLACK, .6)
    for i in range(-15, 16):
        t = i*.098; x, y = at+math.sin(t)*(a-w*.35), 262-math.cos(t)*(b-w*.35)
        if y < 255: p.screw(x, y, 1.5)
    for m in mirrors:
        t = np.arctan2((sx-at)/a, (262-sy)/b); k = (np.abs(r+w*.75) < 8) & (np.abs(t-m) < .115); g = (np.abs(r+w*.75) < 6.4) & (np.abs(t-m) < .108); p.zone(k*1., BLACK, 2.6); q = np.s_[:, :]; f = np.clip((r+w*.75+6.4)/12.8, 0, 1)[..., None]; p.lay(q, g*1., np.array([104, 122, 138])*(f)+np.array([58, 70, 66])*(1-f)); p.lay(q, (g & (np.abs((t-m)*200+r+8) < 1.3))*.35, (230, 236, 240))
STEEL = ramp('1d242b', '3c4852', '5e6f7a', '92a3a8')
def pedals(p, knee):
    for s in (-1, 1): p.go(s*74, knee-352); p.box(301, 368, 38, 32, PANEL, 2.8, r=5, drop=2); [p.box(306, 373+i*6, 28, 3, BLACK, 1.2) for i in range(4)]; p.limb(320, 400, 3, 320-s*4, 440, 3.4, STEEL, 3, 0); p.go()
def sides(p, rp, words):
    """Side walls, consoles and the footwell, all running to the same far point."""
    ax = np.abs(sx-320); dy = np.maximum(sy-128, 1); sill = 262+np.maximum(ax-300, 0)*.10
    p.zone(((sy > sill) & (ax > 150))*1., SIDE, 4.4-np.clip(sy-sill-9, 0, 90)*.034); p.zone(((sy > sill) & (sy < sill+1.6) & (ax > 150))*1., SIDE, 7); p.zone(((sy > sill+9) & (sy < sill+12) & (ax > 150))*1., BLACK, 1.2)
    for i in range(5): p.zone(((np.abs(ax-222-i*62-(sy-262)*.4) < .5) & (sy > sill+12))*1., BLACK, 1.5)                       # wall frames
    k = ax/dy; top = (sy > 292) & (k > .845) & (k < 1.55); p.zone(top*1., rp, 2.6+(sy-292)*.004); p.zone((top & (k > 1.53))*1., rp, 5.4); p.zone((top & (k < .862))*1., rp, 5.2)
    p.zone(((sy > 352) & (k <= .845))*1., BLACK, 2.2-np.clip(sy-360, 0, 200)*.006); p.zone(((sy > 352) & (k <= .845) & (k > .80))*1., rp, 1.2)
    n = 0
    for s in (-1, 1):
        for a, b in ((300, 326), (330, 360), (365, 404), (410, 462), (469, 536), (544, 624)):
            for u, v in ((.89, 1.19), (1.22, 1.5)):
                q = lambda k, y: (320+s*k*(y-128), y); g = (a-128)/200; p.poly([q(u, a), q(v, a), q(v, b), q(u, b)], BLACK, 3.1); word = words[n % len(words)]; n += 1; m = (u+v)/2; big = max(1, round(g*.8)); a == 300 and (s < 0 or u < 1) or p.text(word, *q(m, a+2*g), INK, big)       # those stand behind the throttle, the gear lever and the panel
                for i in range(3):
                    x, y = q(u+(v-u)*(.2+.3*i), a+(b-a)*.62)
                    if (n+i) % 4 == 0: p.knob(x, y, 3.3*g, n+i*2.1)
                    elif (n+i) % 4 == 3: p.box(x-3.6*g, y-2.6*g, 7.2*g, 5.2*g, (RED, YELLOW, PALE)[n % 3], 3.6, drop=.6)
                    else: p.toggle(x, y, g, (n*3+i) % 3 > 0)
                for w, h in ((u, a), (v, b)): x, y = q(w+(.02 if w == u else -.02), h+(3 if h == a else -3)*g); p.screw(x, y, 1.1*g)
    for s in (-1, 1): p.box(320+s*78-26, 372, 52, 40, PANEL, 2.2, r=4); [p.box(320+s*78-22, 377+i*7, 44, 3.4, BLACK, 1.4) for i in range(5)]     # rudder pedals
def glass(p, pts, tint):
    """The sight glass: a faint tint, a dark rim, and light along its upper edge."""
    q = np.s_[:, :]; m = np.full(sx.shape, 99.)
    for (a, b), (c, d) in zip(pts, pts[1:]+pts[:1]): m = np.minimum(m, ((c-a)*(sy-b)-(d-b)*(sx-a))/math.hypot(c-a, d-b))
    free = p.a < .5; p.lay(q, ((m > 0) & free)*tint[3], tint[:3]); p.lay(q, ((np.abs(m-.5) < .8) & free)*1., (24, 27, 33)); p.lay(q, ((m > 1.2) & (m < 1.9) & (sy < pts[0][1]+3) & free)*.9, (176, 206, 196)); p.lay(q, ((m > 1.2) & (np.abs((sx-sy*.45) % 150-60) < 7) & (sy > 60) & free)*.05, (235, 245, 245))
def pilot():
    """The body in its flight suit, and stick and throttle with and without a hand on them. Each is cut to a box the game knows."""
    p = Pit()
    for s in (-1, 1):
        p.limb(320+s*84, 456, 24, 320+s*62, 372, 17, SUIT, 3.0); p.limb(320+s*44, 690, 56, 320+s*82, 458, 29, SUIT, 4.2, .8)
        p.limb(320+s*76, 548, 5, 320+s*30, 556, 5, WEB, 3.6, .1)                                                            # thigh strap
    p.poly([(372, 486), (424, 480), (430, 548), (374, 556)], BLACK, 3); p.poly([(376, 490), (420, 485), (425, 543), (378, 550)], PALE, 5.4); [p.line(382, 500+i*8, 414-(i % 3)*7, 497+i*8, .6, (90, 92, 100)) for i in range(6)]; p.text('CARD', 398, 490, (60, 62, 70), 1)
    p.limb(262, 700, 60, 378, 700, 60, SUIT, 3.6, .3); p.limb(276, 652, 6, 312, 614, 5, WEB, 4.2, .1); p.limb(364, 652, 6, 328, 614, 5, WEB, 4.2, .1); p.disc(320, 612, 8, PANEL, 4.4, 1.4, 1.4); p.disc(320, 612, 3, RED, 4, .8)
    out = {'legs': p.cut(180, 362, 460, 620)}
    def stick():
        p = Pit(); p.limb(320, 548, 15, 320, 520, 9, BLACK, 2.6, 1.2); p.limb(320, 522, 4, 320, 446, 4, PANEL, 3.4, 0); p.limb(320, 448, 7.5, 318, 404, 8.5, BLACK, 3.4, 0); p.box(309, 396, 19, 9, BLACK, 4, r=3); p.disc(314, 400, 2.2, RED, 4.6, 1); p.disc(322.5, 400, 2, PANEL, 4.4, 1); p.box(327, 412, 3, 9, RED, 3.2); return p
    out['stick'] = stick().cut(290, 380, 620, 620); p = stick(); p.limb(600, 668, 46, 392, 452, 21, SUIT, 4.2, .9); p.limb(400, 460, 21, 374, 440, 17, GLOVE, 3.6, .3); p.limb(372, 438, 17, 338, 428, 14, GLOVE, 4.2, .2)
    for i in range(4): p.limb(344, 414+i*9, 6, 313, 413+i*8.6, 5, GLOVE, 4.4-i*.25, .15)
    p.limb(346, 414, 6.5, 322, 402, 5, GLOVE, 4.9, .1); out['arm'] = p.cut(290, 380, 620, 620)
    def lever():
        p = Pit(); p.box(-14, 404, 34, 60, BLACK, 1.4, r=4); p.box(-2, 408, 9, 52, BLACK, .4, False); p.limb(3, 446, 4, 3, 428, 4, PANEL, 3, 0); p.limb(-12, 420, 9, 20, 418, 9, BLACK, 3.6, 0); p.disc(16, 413, 2.2, PALE, 4, 1); p.disc(8, 412, 2, RED, 4, 1); return p
    out['lever'] = lever().cut(-150, 380, 60, 620); p = lever(); p.limb(-110, 690, 48, -22, 462, 22, SUIT, 4, .9); p.limb(-24, 466, 22, -10, 444, 17, GLOVE, 3.6, .3); p.limb(-10, 442, 17, 2, 428, 14, GLOVE, 4.2, .2)
    for i in range(4): p.limb(-12+i*9, 432, 6, -13+i*9.4, 412, 5, GLOVE, 4.6-i*.2, .15)
    p.limb(14, 436, 6, 25, 424, 5, GLOVE, 4.4, .1); out['hand'] = p.cut(-150, 380, 60, 620); out['mate'] = mate(); return out
def mate():
    """The A-6's bombardier on the seat beside you, from the pilot's side: 200 units to a metre, the pilot's eye level at y=60 and 0.6 m ahead of the eye at x=0."""
    p = Pit()
    p.poly([(176, 34), (214, 38), (206, 226), (156, 226)], BLACK, 3.2); p.box(160, 22, 44, 46, BLACK, 3.8, r=6); p.box(164, 30, 12, 32, WEB, 3, r=3); p.box(70, 208, 124, 26, BLACK, 2.8, r=4); p.box(74, 198, 104, 14, SUIT, 1.6, r=5); [p.box(170+i*8, 12, 8, 14, YELLOW if i % 2 else BLACK, 4, r=1) for i in range(4)]
    p.limb(34, 176, 17, 4, 246, 12, SUIT, 2.6, .5); p.limb(132, 190, 24, 34, 172, 18, SUIT, 4.2, .8); p.limb(146, 186, 28, 138, 116, 27, SUIT, 3.8, .6)
    p.limb(120, 158, 9, 124, 112, 10, WEB, 3.6, .2); p.limb(146, 176, 5, 142, 98, 5, WEB, 4.4, .1); p.box(114, 138, 14, 20, SUIT, 5, r=2, drop=1)
    p.limb(134, 86, 11, 138, 102, 13, SUIT, 2.6, .2); p.limb(112, 82, 5, 128, 122, 4, BLACK, 4, .6)
    p.disc(132, 58, 24, PALE, 5, 1.6); p.box(124, 58, 24, 26, PALE, 4, r=9); p.disc(138, 64, 8, PALE, 3.4, .8); p.poly([(108, 46), (122, 40), (126, 64), (109, 66)], BLACK, 2.6); p.line(112, 48, 114, 62, 1.2, (110, 126, 142)); p.limb(112, 74, 7, 104, 78, 6, BLACK, 3.6, .1); p.poly([(116, 35), (124, 34), (152, 42), (150, 47)], RED, 4.6)
    p.limb(144, 114, 14, 124, 162, 12, SUIT, 4.6, .8); p.limb(124, 162, 12, 78, 154, 8, SUIT, 4.8, .7); p.limb(78, 154, 9, 58, 148, 8, GLOVE, 4.4, .3); p.box(40, 146, 40, 5, PALE, 5, r=1, drop=1)
    return p.cut(0, 0, 240, 250)

"""Tiny orthographic renderer: 3D primitives -> palette-limited isometric pixel sprites."""
import numpy as np
S = 8 * 2**.5                       # pixels per metre; ground tile (2 m) = 32x16 px
def unit(v): v = np.array(v, float); return v / np.linalg.norm(v)
class Cam:
    def __init__(s, view, up=(0, 0, 1)):
        s.v = unit(view); s.r = unit(np.cross(s.v, up)); s.u = np.cross(s.r, s.v)
    def proj(s, p): p = np.asarray(p, float); return np.stack([p @ s.r * S, -(p @ s.u) * S], -1)
VIEW = Cam((.75**.5 / 2**.5, .75**.5 / 2**.5, .5))
SUN = unit((-.38, .55, .72)); LIGHT = Cam(SUN)

def hx(s): return np.array([int(s[i:i+2], 16) for i in (0, 2, 4)], float)
def ramp(*cs, n=8):
    c = np.array([hx(x) for x in cs]); t = np.linspace(0, len(c)-1, n)
    return np.stack([np.interp(t, range(len(c)), c[:, i]) for i in range(3)], -1)
R = dict(
    daub=ramp('4a3a44', '9c7f6c', 'd9c39a', 'f4e8c6'), timber=ramp('1d1419', '3d2a26', '6b4a35', '8f6a48'),
    board=ramp('2a1f26', '5c4438', '93704f', 'c4a273'), grey=ramp('24232f', '4c4a55', '7f7b7c', 'b4ada0'),
    thatch=ramp('33231f', '70502f', 'b08a45', 'e3c676'), shingle=ramp('231b26', '4a3538', '7a5747', 'ab8060'),
    stone=ramp('26252f', '55535c', '8b8783', 'c2bba9'), brick=ramp('2e1720', '6a2f2c', 'a3553c', 'cf8a5c'),
    glass=ramp('141a2b', '24374b', '4a6d78', '93b8ad'), iron=ramp('15151d', '34363f', '6d727a', 'c3c9c6'),
    bark=ramp('1f161a', '3f2c28', '69493a', '94705a'), oak=ramp('12241f', '24452a', '4c7332', '94a94a'),
    pine=ramp('0f1f24', '1b3b31', '35603a', '76904b'), maple=ramp('3a1420', '7d2424', 'c4512a', 'f0a044'),
    gold=ramp('3d2316', '86501e', 'cc8c2b', 'f3d161'), rust=ramp('331a1c', '6e3424', 'a9602f', 'd99b52'),
    snow=ramp('56688c', '8ea3bf', 'cfdce6', 'fdfdf8'), sail=ramp('5b5258', '9d8f82', 'd8caa9', 'f7efd6'),
    hull=ramp('1c1218', '432a24', '77502f', 'ab7d47'), red=ramp('2e1018', '6e1f22', 'a8382c', 'd8694a'),
    mat=ramp('2f2620', '6a5538', 'a68a57', 'd6bd84'), rope=ramp('2b211d', '5e4a35', '937850', 'c0a674'),
    corn=ramp('1d3420', '3c6427', '7a9a35', 'c4c958'), wheat=ramp('4d3318', '926826', 'd0a03d', 'f5d97a'),
    wool=ramp('5a5560', '9b948f', 'd6cebc', 'faf5e4'), hideb=ramp('1f1217', '4c2a22', '80492d', 'b57748'),
    hidew=ramp('5a4f55', 'a2958a', 'dccfb7', 'fbf4e2'), dark=ramp('0c0a10', '16121a', '231c25', '30272f'),
    fowl=ramp('54301c', 'a55c27', 'd98f3c', 'f7cb71'), cab=ramp('1c3a30', '34683f', '6c9c50', 'b7cf80'),
    grape=ramp('24142e', '4b2852', '7d4a80', 'b987ac'), flax=ramp('26345c', '4560a0', '7a98d0', 'b8cdec'),
    soil=ramp('1f1518', '40292a', '66442f', '8a6242'), fire=ramp('8c1f12', 'e2571c', 'fbb52e', 'fff6b0'))
MATS = list(R); PAL = np.stack([R[m] for m in MATS]); SNOW = MATS.index('snow')
def add_ramps(**new):
    """Add materials from a game's own module: add_ramps(ice=ramp('2a3a5c', '5f86ab', 'a4cbd9', 'eefaf6'))."""
    global PAL
    R.update(new); MATS[:] = list(R); PAL = np.stack([R[m] for m in MATS])

def h2(a, b, k=0):
    n = np.sin(np.floor(a)*127.1 + np.floor(b)*311.7 + k*74.7) * 43758.5453; return n - np.floor(n)
def vn(a, b, k=0):
    fa, fb = a-np.floor(a), b-np.floor(b); fa, fb = fa*fa*(3-2*fa), fb*fb*(3-2*fb)
    return (h2(a,b,k)*(1-fa)+h2(a+1,b,k)*fa)*(1-fb) + (h2(a,b+1,k)*(1-fa)+h2(a+1,b+1,k)*fa)*fb
def fbm(a, b, k=0): return vn(a,b,k)*.55 + vn(a*2.1,b*2.1,k+1)*.3 + vn(a*4.3,b*4.3,k+2)*.15

class Model:
    """List of primitives in metres; +y faces the viewer's left (sunlit), +x the right (shaded)."""
    def __init__(s): s.p = []
    def poly(s, pts, mat, tex=None):
        """Flat CONVEX polygon, corners in order round the edge; the first three must not be in line."""
        pts = np.array(pts, float); n = unit(np.cross(pts[1]-pts[0], pts[-1]-pts[0]))
        if n @ VIEW.v < 0: n = -n
        U = unit(pts[1]-pts[0]); s.p.append(('p', pts, n, mat, tex, U, np.cross(n, U))); return s
    def ball(s, c, r, mat, tex=None, rag=0): s.p.append(('s', np.array(c, float), r, mat, tex, rag)); return s
    def rod(s, a, b, r, mat, tex=None): s.p.append(('c', np.array(a, float), np.array(b, float), r, mat, tex)); return s
    def box(s, a, b, mat, tex=None, top=None):
        (x0,y0,z0),(x1,y1,z1) = a, b
        s.poly([(x0,y1,z0),(x1,y1,z0),(x1,y1,z1),(x0,y1,z1)], mat, tex)
        s.poly([(x1,y1,z0),(x1,y0,z0),(x1,y0,z1),(x1,y1,z1)], mat, tex)
        s.poly([(x0,y1,z1),(x1,y1,z1),(x1,y0,z1),(x0,y0,z1)], top or mat, tex)
        # back faces: seen from the other camera views, and they throw shadows
        s.poly([(x0,y0,z0),(x0,y1,z0),(x0,y1,z1),(x0,y0,z1)], mat, tex)
        s.poly([(x0,y0,z0),(x1,y0,z0),(x1,y0,z1),(x0,y0,z1)], mat, tex); return s

def tri(x, p): return np.abs((x/p) % 1 - .5) * 2
def texture(tex, u, v, sx, sy, seed):
    """Shade offset in ramp steps for a surface pattern."""
    o = np.zeros_like(u)
    if tex == 'board':  o = np.where((v/.27) % 1 < .3, -1.7, 0) + (h2(u/1.3+np.floor(v/.27)*.37, v/.27)-.5)*1.3
    if tex == 'plank':  o = np.where((u/.3) % 1 < .3, -1.5, 0) + (h2(u/.3, v*1.2)-.5)*1.1
    if tex == 'daub':   o = (fbm(u*1.8, v*1.8, seed)-.5)*1.6 - np.clip(.5-v, 0, 1)*2
    if tex == 'thatch': o = (h2(u/.1, v/.55)-.5)*2.1 + np.where((v/.62) % 1 < .16, -1.1, .15)
    if tex == 'shingle':
        r = np.floor(v/.3); o = np.where((v/.3) % 1 < .3, -1.5, .1) + (h2(u/.34+r*.5, r)-.5)*2
    if tex == 'stone':
        r = np.floor(v/.32); c = u/.5+(r % 2)*.5; o = (h2(c, r)-.5)*2.3 - np.where(((v/.32) % 1 < .2)|(c % 1 < .16), 1.4, 0)
    if tex == 'adobe':  o = (fbm(u*1.6, v*1.6, seed)-.5)*1.8 - np.where((v/.42) % 1 < .14, .7, 0) - np.clip(.6-v, 0, 1)
    if tex == 'tile':   o = (h2(u/.42, v/.42)-.5)*1.5 - np.where(((v/.42) % 1 < .17)|((u/.42) % 1 < .17), 1.2, 0)
    if tex == 'mat':    o = np.where(tri(u, .9) > .84, -1.6, 0) + np.where((v/.75) % 1 < .16, -1.5, 0) + (h2(u*7, v*2)-.5)*1.1
    if tex == 'leaf':   o = (h2(sx/2, sy/2, seed)-.5)*2.6 + (h2(sx, sy, seed)-.5)*1.3
    if tex == 'bark':   o = (h2(sx, sy/4, seed)-.5)*1.8
    if tex == 'wool':   o = (h2(sx/2, sy/2, 3)-.5)*1.5
    if tex == 'pied':   o = np.zeros_like(u)
    if tex == 'soil':   o = (h2(sx, sy)-.5)*1.4
    if tex == 'glow':   o = np.full_like(u, 9.)
    return o

def raster(prims, cam, x0, y0, w, h, full=True):
    gx, gy = np.meshgrid(np.arange(w)+x0+.5, np.arange(h)+y0+.5)
    D = np.full((h, w), -1e9); M = np.full((h, w), -1); N = np.zeros((h, w, 3)); P = np.zeros((h, w, 3))
    U = np.zeros((h, w)); V = np.zeros((h, w)); T = np.full((h, w), -1); names = []
    for q in prims:
        k = q[0]
        if k == 'p': pr = cam.proj(q[1]); lo, hi = pr.min(0), pr.max(0)
        elif k == 's': c = cam.proj(q[1]); lo, hi = c-q[2]*S*1.2, c+q[2]*S*1.2
        else: pr = cam.proj(np.stack([q[1], q[2]])); lo, hi = pr.min(0)-q[3]*S-1, pr.max(0)+q[3]*S+1
        a, b = max(0, int(lo[0]-x0)-1), min(w, int(hi[0]-x0)+2); c0, d0 = max(0, int(lo[1]-y0)-1), min(h, int(hi[1]-y0)+2)
        if a >= b or c0 >= d0: continue
        sl = np.s_[c0:d0, a:b]; X, Y = gx[sl], gy[sl]
        O = X[..., None]/S*cam.r - Y[..., None]/S*cam.u
        if k == 'p':
            _, pts, n, mat, tex, Uv, Vv = q; nv = n @ cam.v
            if abs(nv) < 1e-4: continue
            area = 0; m1 = np.ones(X.shape, bool); m2 = m1.copy()
            for i in range(len(pr)):
                p, r = pr[i], pr[(i+1) % len(pr)]; e = (r[0]-p[0])*(Y-p[1])-(r[1]-p[1])*(X-p[0]); m1 &= e >= -1e-6; m2 &= e <= 1e-6
            m = m1 | m2; t = (pts[0] @ n - O @ n)/nv; pos = O + t[..., None]*cam.v; nn = np.broadcast_to(n, pos.shape)
            uu, vv = (pos-pts[0]) @ Uv, (pos-pts[0]) @ Vv
            if vv[m].size and vv[m].mean() < 0: vv = -vv
        elif k == 's':
            _, ct, r, mat, tex, rag = q; dx = (X-c[0])/S; dy = (Y-c[1])/S; d2 = dx*dx+dy*dy
            m = d2 < (r*(1-rag+2*rag*h2(X/2, Y/2, r*9)))**2
            z = np.sqrt(np.maximum(r*r-d2, 0)); off = dx[..., None]*cam.r - dy[..., None]*cam.u + z[..., None]*cam.v
            pos = ct+off; nn = off/r; t = pos @ cam.v; uu, vv = X/S, Y/S
        else:
            _, A, B, r, mat, tex = q; ab = pr[1]-pr[0]; L = max(ab @ ab, 1e-6)
            s = np.clip(((X-pr[0][0])*ab[0]+(Y-pr[0][1])*ab[1])/L, 0, 1)
            dx = (X-pr[0][0]-s*ab[0])/S; dy = (Y-pr[0][1]-s*ab[1])/S; d2 = dx*dx+dy*dy; rr = max(r, .052); m = d2 < rr*rr
            z = np.sqrt(np.maximum(rr*rr-d2, 0)); off = dx[..., None]*cam.r - dy[..., None]*cam.u + z[..., None]*cam.v
            pos = A+s[..., None]*(B-A)+off; nn = off/rr; t = pos @ cam.v; uu, vv = X/S, s*np.linalg.norm(B-A)
        m = m & (t > D[sl])
        D[sl][m] = t[m]
        if full:
            if tex not in names: names.append(tex)
            M[sl][m] = MATS.index(mat); N[sl][m] = nn[m]; P[sl][m] = pos[m]; U[sl][m] = uu[m]; V[sl][m] = vv[m]; T[sl][m] = names.index(tex)
    return D, M, N, P, U, V, T, names

BAY = np.array([[0, 2], [3, 1]])/4-.375
class Sprite: pass
def bake(model, snow=False, seed=1, outline=True):
    """Returns Sprite with rgba, depth, shadow mask, glow mask and pixel offset of the model origin."""
    pr = model.p; ex = []
    for q in pr:
        if q[0] == 'p': ex += list(q[1])
        elif q[0] == 's': ex += [q[1]+q[2]*np.array(d) for d in ((1,-1,0),(-1,1,0),(0,0,1),(0,0,-1))]
        else: ex += [q[1], q[2]]
    ex = np.array(ex); g = ex-(ex[:, 2:]/SUN[2])*SUN           # shadow footprint on the ground
    a = np.concatenate([VIEW.proj(ex), VIEW.proj(g)]); x0, y0 = np.floor(a.min(0)).astype(int)-14; w, h = np.ceil(a.max(0)).astype(int)+14-(x0, y0)
    D, M, N, P, U, V, T, names = raster(pr, VIEW, x0, y0, w, h)
    lp = LIGHT.proj(ex); lx, ly = np.floor(lp.min(0)).astype(int)-24; lw, lh = np.ceil(lp.max(0)).astype(int)+24-(lx, ly)
    LD = raster(pr, LIGHT, lx, ly, lw, lh, False)[0]
    def shade(pts, bias):
        q = LIGHT.proj(pts); i = np.clip((q[..., 0]-lx).astype(int), 0, lw-1); j = np.clip((q[..., 1]-ly).astype(int), 0, lh-1)
        return LD[j, i] > pts @ LIGHT.v + bias
    on = M >= 0; sy, sx = np.mgrid[0:h, 0:w]
    lit = ~shade(P, .22); lum = .27 + .1*np.clip(N[..., 2], 0, 1) + .06*np.clip(N[..., 1], -1, 1) + .68*np.clip(N @ SUN, 0, 1)*lit
    idx = lum*7.2 - np.clip(.7-P[..., 2], 0, .7)*.9
    glow = np.zeros((h, w), bool)
    for i, nme in enumerate(names):
        k = T == i
        if nme: idx[k] += texture(nme, U[k], V[k], sx[k]+x0+9000, sy[k]+y0+9000, seed)
        if nme == 'glow': glow |= k
        if nme == 'pied': M[k & (vn(P[..., 0]*2.1+seed*3, P[..., 2]*2.6+P[..., 1]) > .52)] = MATS.index('hidew')
    if snow:
        k = on & ~glow & (N[..., 2] > .42) & (vn(P[..., 0]*1.1+7, P[..., 1]*1.6+P[..., 2]*.4) > .13)
        M[k] = SNOW; idx[k] = lum[k]*7.6 + (h2(sx[k]/2, sy[k])-.5)*.7
    pad = np.pad(D, 1, constant_values=-1e9)
    near = np.max([pad[:-2, 1:-1], pad[2:, 1:-1], pad[1:-1, :-2], pad[1:-1, 2:]], 0)
    if outline:
        idx[on & (near > D+.55) & ~glow] -= 1.7
        po = np.pad(on, 1); edge = on & ~(po[2:, 1:-1] & po[1:-1, 2:] & po[1:-1, :-2] & po[:-2, 1:-1]); idx[edge & ~glow] -= 1.5
    idx = np.clip(np.round(idx + BAY[sy % 2, sx % 2]*.55), 0, 7).astype(int)
    s = Sprite(); s.rgba = np.zeros((h, w, 4), np.uint8); s.rgba[on, :3] = PAL[M[on], idx[on]]; s.rgba[on, 3] = 255
    gx, gy = np.meshgrid(np.arange(w)+x0+.5, np.arange(h)+y0+.5); a, b = gx/8, gy/4
    s.shadow = shade(np.stack([(a+b)/2, (b-a)/2, 0*a], -1), .02)
    s.glass = glow | (M == MATS.index('glass')); s.depth = D; s.x, s.y = int(x0), int(y0); s.glow = glow; return s

def turn(model, k):
    """Model rotated k quarter turns about its origin, for the four camera views."""
    def f(p):
        p = np.array(p, float)
        for _ in range(k % 4): p = np.stack([-p[..., 1], p[..., 0], p[..., 2]], -1)
        return p
    m = Model()
    for q in model.p:
        if q[0] == 'p':
            pts = f(q[1]); n = f(q[2]); n = -n if n @ VIEW.v < 0 else n; m.p.append(('p', pts, n, q[3], q[4], f(q[5]), f(q[6])))
        elif q[0] == 's': m.p.append(('s', f(q[1]), *q[2:]))
        else: m.p.append(('c', f(q[1]), f(q[2]), *q[3:]))
    return m

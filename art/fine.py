"""Bakes assets/chan_fine.png after `world.py channel`: two pieces of the Channel map at 25 m instead of 650, the Thames from Windsor to Woolwich and the cliffs from Folkestone to Walmer. Red and green are the height in sixteenths of a metre, blue the way to the water up to 250 m, alpha how far this map replaces the coarse one. land.rs and world.glsl read it."""
import math, sys
import numpy as np
from PIL import Image, ImageDraw
sys.argv.append('channel')
from world import at, noise, fbm, seg, smooth, CELL, CX, CY, OUT, HERE
PX = 25.; TILES = dict(thames=((-46500., 5500.), (2048, 656), 0), dover=((80300., -29900.), (768, 656), 656))
# the river from Windsor down, with half its width in metres
THAMES = [(-.660,51.500,35),(-.633,51.4885,35),(-.612,51.4872,35),(-.604,51.4872,35),(-.596,51.4905,35),(-.585,51.4895,35),(-.575,51.483,36),(-.563,51.476,36),(-.571,51.466,36),(-.568,51.457,36),(-.557,51.447,38),(-.540,51.437,38),(-.515,51.432,38),(-.507,51.415,38),(-.487,51.408,38),(-.486,51.3915,40),(-.458,51.3885,40),(-.440,51.3895,40),(-.415,51.391,40),(-.405,51.402,40),(-.380,51.409,42),(-.362,51.411,42),(-.3425,51.4028,42),(-.328,51.3975,42),(-.311,51.3965,42),(-.3085,51.411,42),(-.310,51.423,42),(-.321,51.431,42),
    (-.327,51.441,42),(-.318,51.4465,44),(-.305,51.4500,46),(-.3075,51.457,46),(-.316,51.463,48),(-.322,51.470,48),(-.319,51.4775,50),(-.304,51.4835,52),(-.287,51.4870,54),(-.275,51.4860,56),(-.268,51.478,58),(-.262,51.4722,60),(-.2525,51.4722,62),(-.2465,51.478,64),(-.2455,51.484,66),(-.239,51.4888,68),(-.2305,51.4880,70),(-.2250,51.482,72),(-.2225,51.474,74),(-.213,51.4668,78),(-.198,51.4610,80),(-.186,51.4610,84),(-.1795,51.467,86),(-.1780,51.475,88),(-.1725,51.4808,92),(-.1667,51.4823,96),(-.150,51.4848,100),(-.138,51.4850,104),(-.1268,51.4877,108),(-.1236,51.4943,114),
    (-.1219,51.5008,118),(-.1200,51.5060,122),(-.1165,51.5086,124),(-.110,51.5103,124),(-.1045,51.5098,122),(-.0945,51.5087,116),(-.0877,51.5078,112),(-.0754,51.5055,118),(-.066,51.5030,125),(-.057,51.5025,130),(-.048,51.5062,135),(-.037,51.5085,140),(-.030,51.5040,150),(-.0295,51.4950,155),(-.0245,51.4875,160),(-.012,51.4845,165),(-.003,51.4862,170),(.0020,51.492,175),(-.0005,51.499,175),(.0005,51.5050,180),(.0060,51.5072,185),(.0115,51.503,190),(.0180,51.4965,200),(.030,51.4945,205),(.050,51.4960,210),(.064,51.4970,215),(.078,51.502,230),(.090,51.509,260),(.105,51.511,320),(.12,51.510,400)]
LAKES = [([(-.1745,51.5078),(-.1690,51.5058),(-.1585,51.5032)], 45), ([(-.1375,51.5030),(-.1310,51.5024)], 26)]          # the Serpentine and the lake in St James's Park
# dock basins: middle, half length east and west, half width
DOCKS = [(-.0192,51.5066,520,42),(-.0192,51.5047,520,36),(-.0190,51.5012,560,46),(-.0215,51.4968,70,300),(-.0170,51.4940,330,45),(.0190,51.5073,980,72),(.0555,51.5073,1400,52),(.0600,51.5042,900,48),(-.0425,51.4950,320,56),(-.0480,51.4985,110,190),(-.0390,51.5010,80,230),(-.0605,51.5070,260,70),(-.0718,51.5068,75,60)]
HILLS = [(-.6044,51.4840,330,120,26),(-.0015,51.4775,520,380,34),(-.2965,51.4480,700,900,36),(-.0760,51.4216,2200,2000,88),(-.2250,51.4400,2200,1700,40)]     # Windsor, Greenwich, Richmond, Sydenham, Wimbledon: middle, half widths, height
# the shore from Folkestone to Walmer with the height of the land above it: Shakespeare Cliff, the valley of the Dour, Langdon Bay, the South Foreland, the gap at St Margaret's
SHORE = [(1.10,51.068,14),(1.150,51.0735,20),(1.172,51.0765,22),(1.187,51.0790,14),(1.200,51.0820,32),(1.213,51.0885,95),(1.232,51.0955,142),(1.256,51.1010,140),(1.272,51.1040,128),(1.287,51.1072,116),(1.297,51.1100,102),(1.305,51.1125,46),(1.311,51.1155,7),(1.3175,51.1215,5),(1.3255,51.1258,7),(1.3300,51.1278,96),(1.3390,51.1290,112),(1.3500,51.1322,108),(1.3620,51.1368,100),(1.3730,51.1400,96),(1.3815,51.1445,92),(1.3850,51.1492,64),(1.3862,51.1520,9),(1.3890,51.1555,62),(1.3935,51.1615,88),(1.3990,51.1700,70),(1.4035,51.1780,38),(1.4060,51.1860,9),(1.4050,51.2010,6),(1.4060,51.2300,5)]
MOLES = [[(1.3150,51.1148),(1.3205,51.1125),(1.3262,51.1118)], [(1.3290,51.1112),(1.3370,51.1140),(1.3440,51.1195)], [(1.3405,51.1288),(1.3440,51.1262),(1.3462,51.1222)]]           # Admiralty Pier, the breakwater and the Eastern Arm

def coarse():
    im = np.asarray(Image.open(OUT+'land.png')).astype(float); rel = np.asarray(Image.open(HERE+'/../assets/relief.png')).astype(float)
    def tap(x, y): u, v = (x-CX)/CELL+512, (y-CY)/CELL+512; i, j = np.floor(u).astype(int), np.floor(v).astype(int); a, b = (u-i)[..., None], (v-j)[..., None]; q = (im[j, i]*(1-a)+im[j, i+1]*a)*(1-b)+(im[j+1, i]*(1-a)+im[j+1, i+1]*a)*b; return (q[..., 0]*256+q[..., 1])/16, (q[..., 2]/255-.5)*2000
    return tap
def line(X, Y, pts, val):
    """Way to a line of points, with a value that goes along it, and on which side we are."""
    best = np.full(X.shape, 1e9); got = np.zeros(X.shape); side = np.zeros(X.shape); p = [at(a, b) for a, b in pts]
    for k, (a, b) in enumerate(zip(p, p[1:])): d, t, s = seg(X, Y, a, b); m = d < best; best = np.where(m, d, best); got = np.where(m, val[k]+(val[k+1]-val[k])*t, got); side = np.where(m, s, side)
    return best, got, side
def curve(pts, n=5):
    """More points on the smooth line through these: rivers do not have corners."""
    q = [pts[0], *pts, pts[-1]]; out = []
    for a, b, c, d in zip(q, q[1:], q[2:], q[3:]):
        for t in np.arange(n)/n: out.append(tuple(.5*(2*b[i]+(c[i]-a[i])*t+(2*a[i]-5*b[i]+4*c[i]-d[i])*t*t+(3*b[i]-a[i]-3*c[i]+d[i])*t**3) for i in range(3)))
    return out+[pts[-1]]
def grid(name): (x, y), (w, h), row = TILES[name]; j, i = np.mgrid[0:h, 0:w]; e = np.minimum(np.minimum(i, w-1-i), np.minimum(j, h-1-j))*PX; return x+(i+.5)*PX, y+(j+.5)*PX, e
def thames(tap):
    X, Y, e = grid('thames'); r = curve(THAMES); d, half, _ = line(X, Y, [q[:2] for q in r], [q[2] for q in r]); shore = d-half
    for pts, w in LAKES: shore = np.minimum(shore, line(X, Y, pts, [0]*len(pts))[0]-w)
    h = 8.4+13*smooth(300, 4200, d)+6*(fbm(X/1700, Y/1700, 5)-.5)*smooth(300, 2000, d)
    for lon, lat, a, b, top in HILLS: x, y = at(lon, lat); q = np.hypot((X-x)/a, (Y-y)/b); h += top*(1-smooth(.75, 1.9, q))
    for lon, lat, a, b in DOCKS: x, y = at(lon, lat); shore = np.minimum(shore, np.maximum(np.abs(X-x)-a, np.abs(Y-y)-b))
    return h, shore, smooth(0, 1200, e)
def dover(tap):
    X, Y, e = grid('dover'); r = curve(SHORE); d, top, s = line(X, Y, [q[:2] for q in r], [q[2] for q in r]); shore = np.where(s < 0, d, -d); wild = fbm(X/420, Y/420, 7)-.5
    shore = shore+wild*80+(fbm(X/110, Y/110, 9)-.5)*30*(top > 40)                                                    # bays and buttresses
    q = line(X, Y, [(1.3215,51.1235),(1.306,51.131),(1.288,51.139),(1.262,51.149),(1.235,51.160)], [0]*5)[0]; m = line(X, Y, [(1.3862,51.1520),(1.3790,51.1530),(1.3660,51.1545)], [0]*3)[0]    # the Dour, and the dry valley at St Margaret's
    land = np.maximum(top, 20)*(1-smooth(300, 3500, d))+(112+34*(fbm(X/1500+3, Y/1500, 12)-.4))*smooth(300, 3500, d); land = np.where(d < 700, np.minimum(land, top+d*.05), land); land *= 1-.9*smooth(51.16, 51.20, Y/111230+51.331)*smooth(1.33, 1.37, X/71110+.0325); land = np.minimum(land, 5+np.clip(q-260, 0, None)*.17+(Y+22200)*.004*(Y > -22200)); land = np.minimum(land, 8+np.clip(m-90, 0, None)*.30)
    x, y = at(1.3225, 51.1296); land = np.maximum(land, 112*(1-smooth(.7, 2.0, np.hypot((X-x)/230, (Y-y)/200))))                                                                          # the castle hill
    for p in MOLES: pier = 17-line(X, Y, p, [0]*len(p))[0]; land = np.where((pier > -60) & (shore < 5), 4, land); shore = np.maximum(shore, pier)
    return np.maximum(land, 3), shore, smooth(0, 1500, e)
if __name__ == '__main__':
    tap = coarse(); out = np.zeros((1312, 2048, 4), np.uint8)
    for name, f in (('thames', thames), ('dover', dover)):
        h, shore, w = f(tap); v = (np.clip(h, 0, 4000)*16).astype(int); _, (a, b), row = TILES[name]; out[row:row+b, :a] = np.stack([v >> 8, v & 255, np.clip(shore/500+.5, 0, 1)*255, w*255], -1).astype(np.uint8)
    Image.fromarray(out, 'RGBA').save(OUT+'fine.png', optimize=True)

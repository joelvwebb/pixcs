"""The atolls of the North Pacific round Midway for world.py: `python world.py midway`. All of it is drawn here: three rings of coral, and the few islands on them that stand out of the water."""
import math
def reef(lon, lat, a, b, n, gap):
    """A ring of coral that the surf breaks on, `a` by `b` km from its middle, open where the ships go in."""
    out = []
    for i in range(n):
        t = 2*math.pi*i/n
        if min(abs(t-gap), 2*math.pi-abs(t-gap)) < 3.4/n: continue
        out.append(('reef', lon+a*math.cos(t)/98.1, lat+b*math.sin(t)/110.85, .42, 1.5*math.pi*(a+b)/2/n*1.05/1.5, -math.degrees(math.atan2(b*math.cos(t), -a*math.sin(t)))+90, 1))
    return out
COAST = []
# islands: name, longitude, latitude, half width and half length in km, tilt from north in degrees, height
ISLES = [('Eastern Island',-177.330,28.212,1.35,2.0,65,3),('Sand Island',-177.383,28.207,1.25,1.75,50,6),('Green Island',-178.296,28.393,.8,1.4,60,5),('Southeast Island',-175.815,27.785,.7,1.1,70,3),('Grass Island',-175.86,27.79,.6,.8,80,3),('Seal Island',-175.93,27.80,.5,.8,80,3),('North Island',-175.75,27.93,.6,.9,10,3)]
ISLES += reef(-177.365, 28.243, 5.6, 5.0, 22, 4.71)+reef(-178.335, 28.42, 5.0, 4.4, 20, 4.2)+reef(-175.85, 27.86, 15.0, 9.0, 40, 4.4)
RIDGES, FLATS, RIVERS, WAYS, ROADS = [], [], [], [], []
# nothing here is Japan's
HELD = [(-182.4,24.0),(-182.3,24.0),(-182.3,24.1)]

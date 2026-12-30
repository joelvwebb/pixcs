"""Bakes a map into assets/: `python world.py` for Taiwan and the Fujian coast, `python world.py vietnam` for Da Nang to Hanoi, `python world.py pacific` for Rabaul to Guadalcanal, `python world.py channel` for southern England and northern France, `python world.py arctic` for the far north, `python world.py korea` for Korea, `python world.py reich` for Germany, `python world.py nevada` for the training grounds, `python world.py gulf` for Iraq and the Gulf, `python world.py japan` for southern Japan, `python world.py ost` for the country round Kursk. Bases and cities are read from src/land.rs, src/vietnam.rs, src/pacific.rs, src/channel.rs, src/arctic.rs, src/korea.rs, src/reich.rs, src/nevada.rs or src/gulf.rs."""
from concurrent.futures import ThreadPoolExecutor
import math, os, re, sys
import numpy as np
from PIL import Image, ImageDraw
from render import h2
HERE = os.path.dirname(os.path.abspath(__file__)); PAC = 'pacific' in sys.argv; CHAN = 'channel' in sys.argv; ARC = 'arctic' in sys.argv; KOR = 'korea' in sys.argv; REI = 'reich' in sys.argv; NEV = 'nevada' in sys.argv; GUL = 'gulf' in sys.argv; MID = 'midway' in sys.argv; FAL = 'falklands' in sys.argv; JAP = 'japan' in sys.argv; OST = 'ost' in sys.argv; MAL = 'malta' in sys.argv; SIN = 'sinai' in sys.argv; BAL = 'baltic' in sys.argv; BER = 'bering' in sys.argv; NAM = 'vietnam' in sys.argv or BER or SIN or BAL or OST or PAC or CHAN or ARC or KOR or REI or NEV or GUL or MID or FAL or JAP or MAL; N = 2048 if BER or SIN or BAL or MAL or OST or REI or NEV or GUL or MID or FAL or JAP else 1024; CELL, CX, CY = (680., 0., 0.) if BER else (400., 42564., 88237.) if SIN else (480., -15600., -31000.) if BAL else (400., -80000., -78000.) if MAL else (500., 0., 0.) if OST else (520., 0., 0.) if JAP else (500., -60000., 60000.) if MID else (500., -256000., 0.) if FAL else (580., -21765., 341307.) if GUL else (264., 16500., 79000.) if NEV else (500., 139500., 36700.) if REI else (900., 43300., 78900.) if KOR else (1100., 364000., 71000.) if ARC else (1000., -34000., 129000.) if PAC else (650., 22577., -114700.) if CHAN else (650., -184400., 296000.) if NAM else (500., -63000., -29000.)
def at(lon, lat): return ((lon+169.200)*49300, (lat-63.700)*111480) if BER else ((lon-33.153)*95220, (lat-30.404)*110850) if SIN else ((lon-19.560)*59900, (lat-57.679)*111350) if BAL else ((lon-14.477)*90530, (lat-35.857)*110950) if MAL else ((lon-36.300)*69400, (lat-51.750)*111250) if OST else ((lon-130.500)*96130, (lat-30.300)*110860) if JAP else ((lon+177.330)*98100, (lat-28.212)*110850) if MID else ((lon+59.000)*69100, (lat+51.600)*111270) if FAL else ((lon-45.528)*95460, (lat-27.901)*110850) if GUL else ((lon+115.034)*89060, (lat-36.236)*110980) if NEV else ((lon-5.590)*69400, (lat-51.070)*111250) if REI else ((lon-127.007)*87850, (lat-37.239)*110990) if KOR else ((lon-18.540)*39890, (lat-69.056)*111570) if ARC else ((lon-156.707)*110615, (lat+7.917)*110590) if PAC else ((lon-.0325)*71110, (lat-51.331)*111230) if CHAN else ((lon-108.199)*105443, (lat-16.044)*110650) if NAM else ((lon-120.620)*101616, (lat-24.264)*110770)
OUT = os.environ.get('OUT', HERE+'/../assets/')+('ber_' if BER else 'sin_' if SIN else 'bal_' if BAL else 'mal_' if MAL else 'ost_' if OST else 'jap_' if JAP else 'mid_' if MID else 'falk_' if FAL else 'pac_' if PAC else 'chan_' if CHAN else 'arc_' if ARC else 'kor_' if KOR else 'rei_' if REI else 'nev_' if NEV else 'gulf_' if GUL else 'nam_' if NAM else ''); src = open(os.environ['SRC'] if 'SRC' in os.environ else HERE+('/../src/bering.rs' if BER else '/../src/sinai.rs' if SIN else '/../src/baltic.rs' if BAL else '/../src/malta.rs' if MAL else '/../src/ost.rs' if OST else '/../src/japan.rs' if JAP else '/../src/midway.rs' if MID else '/../src/falk.rs' if FAL else '/../src/pacific.rs' if PAC else '/../src/channel.rs' if CHAN else '/../src/arctic.rs' if ARC else '/../src/korea.rs' if KOR else '/../src/reich.rs' if REI else '/../src/nevada.rs' if NEV else '/../src/gulf.rs' if GUL else '/../src/vietnam.rs' if NAM else '/../src/land.rs')).read()
if REI: E85 = open(HERE+'/../src/europe.rs').read(); src += E85[E85.index('static BASES'):E85.index('static CITIES')]      # two wars on one land
if GUL: I80 = open(HERE+'/../src/iran.rs').read(); src += I80[I80.index('static BASES'):I80.index('const fn row')]
BASES = [(n, *at(float(a), float(b)), float(z)) for n, a, b, z in re.findall(r'base\("([^"]+)", (-?[\d.]+), (-?[\d.]+), [\d.]+, ([\d.]+)', src)]
CITIES = [(n, *at(float(a), float(b)), float(r)*1000) for n, a, b, r in re.findall(r'city\("([^"]+)", (-?[\d.]+), (-?[\d.]+), ([\d.]+)', src)]
assert MID or FAL or len(BASES) > 9 and len(CITIES) > 12
TAIWAN = [(121.54,25.30),(121.64,25.23),(121.69,25.21),(121.75,25.155),(121.82,25.13),(121.92,25.13),(122.00,25.01),(121.94,24.96),(121.86,24.87),(121.82,24.75),(121.83,24.67),(121.87,24.60),(121.86,24.52),(121.81,24.44),(121.77,24.31),(121.70,24.20),(121.65,24.12),(121.63,23.99),(121.61,23.93),(121.58,23.85),(121.54,23.70),(121.53,23.60),(121.50,23.47),(121.45,23.30),(121.40,23.15),(121.38,23.10),(121.30,22.96),(121.23,22.87),(121.20,22.78),(121.17,22.74),(121.08,22.67),(121.01,22.60),(120.95,22.50),(120.90,22.35),(120.87,22.22),(120.89,22.10),(120.87,21.99),(120.86,21.90),(120.80,21.95),(120.74,21.92),(120.71,22.03),(120.70,22.08),(120.65,22.25),(120.59,22.36),(120.52,22.42),(120.44,22.46),(120.37,22.49),(120.28,22.57),(120.25,22.66),(120.21,22.77),(120.17,22.86),(120.14,23.00),(120.04,23.10),(120.07,23.22),(120.12,23.33),(120.13,23.50),(120.12,23.58),(120.18,23.72),(120.17,23.80),(120.26,23.87),(120.33,23.95),(120.41,24.07),(120.45,24.15),(120.50,24.26),(120.57,24.38),(120.62,24.45),(120.68,24.55),(120.74,24.63),(120.85,24.70),(120.90,24.82),(120.97,24.90),(121.02,25.00),(121.07,25.06),(121.18,25.11),(121.30,25.12),(121.38,25.16),(121.42,25.18),(121.46,25.25)]
CHINA = [(121.2,27.3),(120.45,26.90),(120.30,26.62),(120.12,26.63),(120.05,26.50),(120.12,26.38),(119.98,26.36),(119.86,26.44),(119.82,26.38),(119.93,26.30),(119.92,26.24),(119.72,26.22),(119.66,26.14),(119.61,26.10),(119.45,26.03),(119.46,25.99),(119.62,26.04),(119.68,25.97),(119.71,25.85),(119.62,25.76),(119.62,25.68),(119.48,25.66),(119.50,25.61),(119.64,25.60),(119.62,25.44),(119.50,25.42),(119.36,25.47),(119.22,25.45),(119.31,25.36),(119.18,25.30),(119.30,25.22),(119.12,25.13),(119.08,25.23),(118.97,25.28),(118.92,25.20),(118.99,25.10),(118.97,24.90),(118.86,24.88),(118.72,24.90),(118.66,24.88),(118.76,24.77),(118.77,24.70),(118.69,24.60),(118.63,24.65),(118.57,24.51),(118.46,24.60),(118.32,24.64),(118.24,24.54),(118.14,24.64),(118.05,24.62),(118.07,24.54),(118.18,24.55),(118.19,24.46),(118.09,24.43),(118.05,24.50),(117.92,24.47),(117.93,24.41),(118.06,24.40),(118.13,24.26),(118.00,24.22),(117.92,24.09),(117.82,24.00),(117.78,23.88),(117.67,23.72),(117.60,23.78),(117.54,23.62),(117.42,23.73),(117.27,23.62),(117.0,23.5),(116.0,23.4),(116.0,27.6),(121.2,27.6)]
# islands: centre, half width and half length in km, tilt from north in degrees, height
ISLES = [('Pingtan',119.77,25.54,8,15,10,180),('Kinmen',118.37,24.45,9,5,0,140),('Matsu',119.94,26.155,2.6,1.6,0,150),('Penghu',119.60,23.56,5,6,0,35),('Baisha',119.58,23.66,4,2.2,0,30),('Xiyu',119.505,23.60,1.8,6,10,40),('Wangan',119.50,23.37,2.4,2,0,40),('Liuqiu',120.37,22.34,1.6,2.4,30,80),('Green Island',121.49,22.66,2.2,2,0,270),('Orchid Island',121.55,22.05,3,5,-35,500),('Guishan',121.95,24.84,1.6,.9,0,390),('Nanri',119.48,25.21,5,2.2,-20,90),('Dongyin',120.49,26.37,1.3,1.1,0,170)]
# ridges: points with the height of the crest, and how far the slopes reach to the west and to the east
RIDGES = [([(121.80,24.97,650),(121.62,24.85,1400),(121.45,24.55,3000),(121.35,24.38,3500),(121.28,24.15,3500),(121.20,23.90,3300),(121.08,23.60,3500),(120.98,23.45,3800),(120.92,23.20,3300),(120.80,22.85,2900),(120.76,22.62,2900),(120.79,22.38,1300),(120.82,22.12,450)], 34000, 27000),
          ([(121.05,24.62,1500),(121.20,24.40,3600),(121.02,24.18,2000),(120.88,23.85,1500),(120.78,23.52,2300),(120.68,23.20,1100)], 17000, 17000), ([(121.61,23.88,650),(121.48,23.52,1300),(121.36,23.20,1500),(121.24,22.92,1000)], 7000, 6500), ([(121.52,25.17,1050),(121.58,25.17,1000)], 9000, 9000)]
RIVERS, FLATS, WAYS, ROADS = [], [], None, None
if NAM:
    VIETNAM = [(107.98,21.52),(108.05,21.47),(107.80,21.38),(107.60,21.30),(107.42,21.27),(107.40,21.12),(107.33,21.00),(107.18,20.95),(107.08,20.93),(106.97,20.90),(106.85,20.86),(106.80,20.69),(106.66,20.65),(106.60,20.52),(106.61,20.36),(106.58,20.24),(106.45,20.18),(106.25,20.03),(106.10,19.95),(106.00,19.98),
        (105.96,19.90),(105.93,19.80),(105.91,19.74),(105.83,19.60),(105.80,19.45),(105.82,19.31),(105.74,19.15),(105.63,19.00),(105.72,18.80),(105.77,18.74),(105.83,18.66),(105.92,18.46),(106.00,18.40),(106.13,18.28),(106.35,18.15),(106.44,18.12),(106.51,18.05),(106.49,17.94),(106.47,17.86),(106.48,17.70),(106.63,17.49),(106.80,17.32),
        (107.00,17.17),(107.11,17.09),(107.11,17.01),(107.18,16.90),(107.35,16.78),(107.47,16.67),(107.63,16.56),(107.83,16.40),(107.98,16.33),(108.12,16.25),(108.20,16.21),(108.13,16.15),(108.14,16.10),(108.19,16.078),(108.225,16.09),(108.24,16.135),(108.33,16.13),(108.31,16.09),(108.25,16.06),(108.275,15.98),(108.39,15.88),(108.52,15.70),(108.75,15.40),(108.8,14.5),(101,14.5),(101,23),(107.98,23)]
    TONKIN = [(107.98,21.52),(108.10,21.55),(108.35,21.56),(108.50,21.68),(108.70,21.66),(109.00,21.52),(109.12,21.44),(109.35,21.46),(109.55,21.47),(109.75,21.35),(112,21.3),(112,23.5),(107.98,23.5)]
    HAINAN = [(109.95,20.05),(109.70,20.00),(109.45,19.90),(109.27,19.90),(109.17,19.74),(109.02,19.60),(108.94,19.48),(108.68,19.28),(108.62,19.10),(108.69,18.70),(108.70,18.50),(108.95,18.38),(109.15,18.32),(109.50,18.20),(112,18.2),(112,20.05)]
    TAIWAN, CHINA = VIETNAM, TONKIN                     # the two coasts below; Hainan is a third
    ISLES = [('Cat Ba',107.00,20.79,8,9,30,220),('Cat Hai',106.88,20.80,4,2.5,60,4),('Cai Bau',107.45,21.12,5,11,50,180),('Van Don',107.40,20.93,2,6,40,120),('Quan Lan',107.52,20.87,1.6,6,35,90),('Co To',107.76,20.99,2,3,20,120),('Vinh Thuc',107.98,21.37,2,6,75,90),('Bach Long Vi',107.73,20.13,1.2,1.8,40,50),
        ('Hon Me',105.92,19.37,1.6,1.8,0,200),('Hon Mat',105.96,18.80,1.2,1.2,0,170),('Con Co',107.34,17.16,1.1,1.1,0,55),('Cu Lao Cham',108.51,15.95,2.2,4,-40,430),('Weizhou',109.11,21.04,3,3,0,60)]
    ISLES += [('karst', 107.12+a*.075+(b % 2)*.03, 20.76+b*.045, .9, 1.3, a*40, 130) for a in range(4) for b in range(4)]          # Ha Long: rocks standing in the sea
    # the Annamite chain down the border, the hills of the north-west and of Laos, Tam Dao, Ba Vi and the Dong Trieu
    RIDGES = [([(103.95,19.95,1300),(104.18,19.25,2500),(104.75,18.85,1500),(105.10,18.55,1700),(105.45,18.18,1900),(105.85,17.88,1300),(106.15,17.58,1050),(106.45,17.22,1150),(106.62,16.88,1500),(106.80,16.48,1000),(107.10,16.22,1300),(107.40,15.95,1650),(107.80,15.55,1800)], 38000, 26000),
        ([(107.40,16.08,1300),(107.86,16.19,1400),(108.12,16.19,650)], 9000, 9000), ([(102.9,21.6,1500),(103.9,21.5,1900),(104.6,21.0,1500),(105.15,20.6,950),(105.55,20.22,420)], 34000, 26000), ([(102.9,19.6,1500),(103.5,19.15,2100),(104.0,18.75,1300)], 45000, 40000),
        ([(104.70,18.05,700),(105.30,17.70,850),(105.85,17.32,900)], 16000, 16000), ([(105.36,21.05,1250),(105.37,21.09,1200)], 6000, 6000), ([(105.30,21.70,1100),(105.62,21.47,1500),(105.78,21.34,500)], 8000, 8000), ([(106.20,21.14,450),(106.72,21.14,950),(107.15,21.22,850),(107.65,21.50,1250)], 14000, 12000), ([(103.2,17.05,480),(104.3,16.75,450)], 16000, 16000)]
    # level country: the Red River delta, the coastal plain and the Mekong
    FLATS = [([(105.25,21.42),(105.75,21.32),(106.35,21.35),(106.55,21.05),(107.0,20.95),(107.0,20.2),(106.0,19.7),(105.65,19.65),(105.62,19.95),(105.90,20.25),(105.62,20.65),(105.45,20.95)], 0), ([(105.5,19.7),(106.2,19.7),(106.0,18.9),(106.3,18.35),(106.0,18.15),(105.6,18.45),(105.35,18.85),(105.55,19.25)], 0),
        ([(106.55,17.6),(106.9,17.35),(107.4,16.95),(107.9,16.45),(107.5,16.40),(107.0,16.72),(106.85,17.05),(106.5,17.4)], 0), ([(108.05,16.08),(108.35,16.1),(108.6,15.6),(108.2,15.7)], 0), ([(101,18.2),(104.0,18.15),(104.8,17.55),(105.1,16.95),(105.9,16.6),(106.0,15.0),(101,15.0)], 140)]
    # rivers wide enough to see from the air, with half their width in metres
    RIVERS = [([(105.35,21.33),(105.50,21.17),(105.70,21.13),(105.83,21.085),(105.868,21.03),(105.90,20.95),(105.95,20.80),(106.03,20.62),(106.12,20.50),(106.25,20.42),(106.42,20.33),(106.60,20.23)], 520), ([(105.80,21.12),(105.98,21.08),(106.20,21.08),(106.35,20.96),(106.50,20.85),(106.62,20.72),(106.72,20.62)], 260),
        ([(106.45,21.05),(106.60,20.95),(106.70,20.88),(106.85,20.82)], 330), ([(105.40,20.02),(105.65,19.95),(105.79,19.85),(105.93,19.78)], 330), ([(105.10,18.92),(105.40,18.72),(105.62,18.62),(105.78,18.76)], 360), ([(106.20,17.78),(106.35,17.74),(106.50,17.70)], 360), ([(106.55,17.36),(106.62,17.42),(106.64,17.50)], 260),
        ([(106.92,17.00),(107.02,17.005),(107.12,17.01)], 180), ([(107.09,16.80),(107.18,16.74),(107.16,16.86),(107.20,16.91)], 230), ([(107.55,16.43),(107.60,16.48),(107.57,16.55),(107.63,16.57)], 250), ([(108.20,15.95),(108.223,16.03),(108.225,16.10)], 260)]
    WAYS = [r for r, _ in RIVERS]+[[(103.0,18.3),(104.0,18.25),(104.70,17.55),(104.78,17.20),(104.74,16.56),(105.05,16.1),(105.5,15.6)]]
    # North Vietnam and China, for the colour of the chart
    BORDER = Image.new('1', (N, N)); ImageDraw.Draw(BORDER).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in [(107.3,17.0),(106.92,17.0),(106.55,16.98),(106.40,17.25),(105.95,17.62),(105.72,18.02),(105.40,18.20),(105.12,18.45),(105.10,18.68),(104.55,18.98),(103.90,19.28),(104.05,19.42),(104.55,19.62),(104.90,19.90),(104.70,20.20),(104.40,20.42),(104.62,20.65),(103.95,20.82),(103.55,20.80),(103.1,20.9),(103,23),(112,23),(112,18)]], fill=1)
    NORTH, SOUTH = (196, 150, 98), (222, 178, 92)
    ROADS = [([(105.85,21.02),(105.92,20.60),(105.975,20.25),(105.78,19.81),(105.75,19.3),(105.62,18.95),(105.68,18.67),(105.90,18.34),(106.30,18.07),(106.47,17.75),(106.61,17.47),(106.85,17.22),(107.02,17.05),(107.10,16.82),(107.19,16.745),(107.585,16.465),(107.90,16.27),(108.12,16.17),(108.20,16.06),(108.33,15.85),(108.5,15.6)], SOUTH),
        ([(105.85,21.02),(106.32,20.94),(106.68,20.86)], SOUTH), ([(105.85,21.02),(106.20,21.27),(106.5,21.6)], SOUTH), ([(105.85,21.02),(105.40,21.31),(105.1,21.7)], NORTH), ([(105.85,21.02),(105.84,21.59)], NORTH), ([(107.10,16.82),(106.90,16.70),(106.73,16.62),(106.55,16.62),(106.0,16.68),(105.2,16.62),(104.76,16.56)], SOUTH),
        # the Ho Chi Minh trail: over the Mu Gia and Ban Karai passes and south through Laos
        ([(105.68,18.67),(105.60,18.25),(105.80,17.75),(105.85,17.45),(106.10,17.10),(106.25,16.75),(106.50,16.45),(106.85,16.05),(107.2,15.6)], NORTH), ([(106.47,17.65),(106.20,17.35),(106.15,17.0)], NORTH), ([(106.85,16.35),(107.20,16.25),(107.35,16.10)], NORTH)]
if PAC:
    from pacific_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS
    # what Japan still holds, for the colour of the chart
    BORDER = Image.new('1', (N, N)); ImageDraw.Draw(BORDER).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in [(150,-2),(162,-2),(162,-7.4),(158.4,-7.62),(157.0,-7.55),(156.2,-7.22),(155.4,-7.22),(154,-7.3),(150,-7.6)]], fill=1)
if CHAN or KOR or REI or NEV or GUL or MID or FAL or JAP or OST or MAL or SIN or BAL or BER:
    if BER: from bering_land import COAST, ISLES, RIDGES, FLATS, RIVERS, LAKES, STREAMS, WAYS, ROADS, HELD
    elif SIN or BAL:
        if SIN: from sinai_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD, NEUTRAL, SYRIA, green
        else: from baltic_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD, NEUTRAL
        ASIDE = Image.new('1', (N, N)); [ImageDraw.Draw(ASIDE).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in q], fill=1) for q in NEUTRAL]
    elif MAL: from malta_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD as AXIS; HELD = AXIS[0]
    elif OST: from steppe_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD
    elif JAP: from japan_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD
    elif MID: from midway_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD
    elif FAL: from falk_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD
    elif KOR: from korea_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD
    elif NEV: from nevada_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD, shape
    elif GUL: from gulf_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD, IRAN, shape; ASIDE = Image.new('1', (N, N)); ImageDraw.Draw(ASIDE).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in IRAN], fill=1)
    elif REI: from reich_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD
    else: from channel_land import COAST, ISLES, RIDGES, FLATS, RIVERS, WAYS, ROADS, HELD
    if REI: EAST = [(float(a), float(b)) for a, b in re.findall(r'at\((-?[\d.]+), (-?[\d.]+)\)', re.search(r'const EAST.*', E85)[0].split('=', 1)[1])]; HELD = EAST if '85' in sys.argv else HELD      # python world.py reich 85: only the chart with the border of 1985
    BORDER = Image.new('1', (N, N)); ImageDraw.Draw(BORDER).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in HELD], fill=1)
    if SIN: ImageDraw.Draw(BORDER).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in SYRIA], fill=1)
    if MAL: [ImageDraw.Draw(BORDER).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in q], fill=1) for q in AXIS[1:]]
if ARC:
    from arctic_land import COAST, ISLES, RIDGES, FLATS, RIVERS, LAKES, STREAMS, WAYS, ROADS, HELD
    ASIDE = Image.new('1', (N, N))      # Sweden and Finland, as arctic.rs has them
    for poly in re.findall(r'const (?:SWEDEN|FINLAND): \[Vec2; \d+\] = \[(.*?)\];', src): ImageDraw.Draw(ASIDE).polygon([((at(float(a), float(b))[0]-CX)/CELL+N/2, (at(float(a), float(b))[1]-CY)/CELL+N/2) for a, b in re.findall(r'at\(([\d.]+), ([\d.]+)\)', poly)], fill=1)
    BORDER = Image.new('1', (N, N)); ImageDraw.Draw(BORDER).polygon([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in HELD], fill=1)
def smooth(a, b, v): t = np.clip((v-a)/(b-a), 0, 1); return t*t*(3-2*t)
def noise(x, y, k, wrap=0):
    """Value noise; with `wrap` it repeats after that many cells."""
    i, j = np.floor(x).astype(int), np.floor(y).astype(int); a, b = x-i, y-j; a, b = a*a*(3-2*a), b*b*(3-2*b); w = (lambda v: v % wrap) if wrap else (lambda v: v)
    return (h2(w(i), w(j), k)*(1-a)+h2(w(i+1), w(j), k)*a)*(1-b)+(h2(w(i), w(j+1), k)*(1-a)+h2(w(i+1), w(j+1), k)*a)*b
POOL = ThreadPoolExecutor(3)
def fbm(x, y, k): return sum(POOL.map(lambda q: noise(x*q[0], y*q[0], k+q[1])*q[2], ((1, 0, .55), (2.1, 1, .3), (4.3, 2, .15))))
def seg(px, py, a, b):
    """Distance to a segment, how far along it, and which side."""
    dx, dy = b[0]-a[0], b[1]-a[1]; t = np.clip(((px-a[0])*dx+(py-a[1])*dy)/max(dx*dx+dy*dy, 1e-9), 0, 1); return np.hypot(px-a[0]-t*dx, py-a[1]-t*dy), t, (px-a[0])*dy-(py-a[1])*dx
def ring(X, Y, p):
    """Distance to a closed line. On the big map it is measured coarsely far from the line, where no metre counts."""
    d = np.full(X.shape, 1e9)
    if N == 1024:
        for a, b in zip(p, p[1:]+p[:1]): d = np.minimum(d, seg(X, Y, a, b)[0])
        return d
    s = 8; x, y = X[s//2::s, s//2::s], Y[s//2::s, s//2::s]; far = np.full(x.shape, 1e9)
    for a, b in zip(p, p[1:]+p[:1]): far = np.minimum(far, seg(x, y, a, b)[0])
    d = np.asarray(Image.fromarray(np.float32(far)).resize(X.shape[::-1], Image.BILINEAR)).astype(float)
    for a, b in zip(p, p[1:]+p[:1]): w = window(a, b, 9000); d[w] = np.where(d[w] < 9000, 1e9, d[w])
    for a, b in zip(p, p[1:]+p[:1]): w = window(a, b, 12000); d[w] = np.minimum(d[w], seg(X[w], Y[w], a, b)[0])
    return d
def window(a, b, pad):
    """The part of the map within `pad` metres of a line."""
    f = lambda u, v, c: slice(max(0, int((min(u, v)-pad-c)/CELL+N/2)), max(0, int((max(u, v)+pad-c)/CELL+N/2)+2)); return f(a[1], b[1], CY), f(a[0], b[0], CX)
if __name__ == '__main__':
    j, i = np.mgrid[0:N, 0:N]; X, Y = (i-N/2)*CELL+CX, (j-N/2)*CELL+CY
    shore = np.full((N, N), -1e9)
    for poly in COAST if NAM and (BER or SIN or BAL or MAL or OST or PAC or CHAN or ARC or KOR or REI or NEV or GUL or MID or FAL or JAP) else (TAIWAN, CHINA)+((HAINAN,) if NAM else ()):
        p = [at(*q) for q in poly]; im = Image.new('1', (N*4, N*4)); ImageDraw.Draw(im).polygon([(((x-CX)/CELL+N/2+.5)*4, ((y-CY)/CELL+N/2+.5)*4) for x, y in p], fill=1); inside = np.array(im)[2::4, 2::4]
        d = ring(X, Y, p)
        shore = np.maximum(shore, np.where(inside, d, -d))
    isle = np.zeros((N, N))
    for _, lon, lat, w, h, tilt, top in ISLES:
        x, y = at(lon, lat); t = math.radians(tilt); u, v = (X-x)*math.cos(t)-(Y-y)*math.sin(t), (X-x)*math.sin(t)+(Y-y)*math.cos(t); q = np.hypot(u/(w*1000), v/(h*1000)); shore = np.maximum(shore, (1-q)*min(w, h)*1000); isle = np.maximum(isle, top*np.clip(1-q, 0, 1)**.7)
    if not MID and not OST: shore += ((fbm(X/11000+3, Y/11000+9, 21)-.5)*3400+(fbm(X/2600+3, Y/2600+9, 25)-.5)*1100)*(np.where(np.hypot(X, Y) < 45000, .22, .7) if MAL else .4 if SIN else 1)                                  # a less regular coast
    if BAL:      # the skerries off Stockholm, off the west coast and round Aland
        lon, lat = X/59900+19.560, Y/111350+57.679; belt = np.maximum(np.maximum(smooth(16.2, 17.2, lon)*smooth(57.6, 58.4, lat)*smooth(60.6, 60.1, lat)*smooth(19.8, 19.2, lon), smooth(11.9, 11.6, lon)*smooth(57.3, 57.7, lat)), smooth(19.2, 19.8, lon)*smooth(23.6, 22.6, lon)*smooth(59.6, 59.9, lat)*smooth(61.0, 60.6, lat)); shore += belt*smooth(20000, 2000, abs(shore))*((fbm(X/4200+5, Y/4200+2, 29)-.47)*15000+(fbm(X/1500+5, Y/1500+2, 33)-.5)*3400)
    if FAL: shore += smooth(9000, 1500, abs(shore))*((fbm(X/6200+5, Y/6200+2, 29)-.5)*6800+(fbm(X/1900+5, Y/1900+2, 33)-.5)*1800)*np.where(X > -300000, 1, .15)      # long inlets everywhere
    dry = shore.copy()                                                                                                      # how far inland, before the rivers cut in
    U, V = X+(fbm(X/5000, Y/5000, 23)-.5)*2600, Y+(fbm(X/5000, Y/5000, 27)-.5)*2600
    for line, half in RIVERS:
        q = [at(*p) for p in line]; k = min(half/1500, 1) if NEV else (1.8 if half > 3000 else 0) if GUL else 1      # a river in a canyon stays on its floor
        for a, b in zip(q, q[1:]): w = window(a, b, half+4000); shore[w] = np.minimum(shore[w], seg(X[w]+(U[w]-X[w])*k, Y[w]+(V[w]-Y[w])*k, a, b)[0]-half)
    pools = np.zeros((N, N), bool)
    if ARC:                 # Lapland's lakes, thousands of them, each a mile or two long
        m = fbm(X/7600+(Y/9000), Y/6100, 91)+(fbm(X/60000, Y/60000, 93)-.5)*.16; keep = Image.new('1', (N, N)); [ImageDraw.Draw(keep).line([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in line], fill=1, width=6) for line, _ in ROADS]; pools = (m < .265) & (shore > 5000) & ~np.array(keep); bank = Image.new('1', (N, N)); [ImageDraw.Draw(bank).line([((at(a, b)[0]-CX)/CELL+N/2, (at(a, b)[1]-CY)/CELL+N/2) for a, b in line], fill=1, width=4) for line, c in ROADS if c[0] < 60]; shore = np.where(np.array(bank), np.maximum(shore, 700), shore);      # railways cross the water on a bank of stone
             # none across a road or a railway
        shore = np.where(pools, np.minimum(shore, (m-.245)*22000), shore)
    if BAL:
        for _, x, y, r in CITIES: shore = np.maximum(shore, min(r, 2500)+300-np.hypot(X-x, Y-y))
    if BER:                 # the tundra of the deltas is half water
        m = fbm(X/5200+3, Y/4600+5, 91)+(fbm(X/60000, Y/60000, 93)-.5)*.16; low = np.zeros((N, N), bool)
        for poly, z in FLATS: im = Image.new('1', (N, N)); ImageDraw.Draw(im).polygon([((at(*p)[0]-CX)/CELL+N/2, (at(*p)[1]-CY)/CELL+N/2) for p in poly], fill=1); low |= np.array(im)
        pools = (m < np.where(low, .37, .24)) & (shore > 3500); shore = np.where(pools, np.minimum(shore, (m-np.where(low, .35, .22))*22000), shore)
        for _, x, y, r in CITIES: shore = np.maximum(shore, min(r, 1500)+900-np.hypot(X-x, Y-y))
        for x, y in [at(float(a), float(b)) for block in ('const FRONTS', 'const DEPOTS', 'const SITES') for a, b in re.findall(r'at\((-?[\d.]+), (-?[\d.]+)\)', re.search(block+r'.*', src)[0])]: shore = np.maximum(shore, 1300-np.hypot(X-x, Y-y))
    if FAL:                 # water where the ships lie, land under every town and gun
        spots = lambda block: [at(float(a), float(b)) for a, b in re.findall(r'at\((-?[\d.]+), (-?[\d.]+)\)', re.search(block+r'.*', src)[0])]
        for x, y in spots('const LANES')+spots('const DOWNS')+spots('const CELLS')+spots('const WATER'): shore = np.minimum(shore, np.hypot(X-x, Y-y)-1900)
        for x, y in spots('const SITES')+spots('const DEPOTS')+spots('const FRONTS'): shore = np.maximum(shore, 900-np.hypot(X-x, Y-y))
        for _, x, y, r in CITIES: shore = np.maximum(shore, r+700-np.hypot(X-x, Y-y))
    for _, x, y, z in [] if MID else BASES: shore = np.maximum(shore, 3300-np.hypot(X-x, Y-y))
    big = np.zeros((N, N)); G, H = (X+(fbm(X/26000, Y/26000, 11)-.5)*44000+(fbm(X/9000, Y/9000, 13)-.5)*15000, Y+(fbm(X/26000, Y/26000, 17)-.5)*44000+(fbm(X/9000, Y/9000, 19)-.5)*15000) if REI or OST or BAL or BER else (X, Y)      # no straight hills in Germany
    for line, west, east in RIDGES:
        q = [(*at(a, b), h) for a, b, h in line]
        for k, (a, b) in enumerate(zip(q, q[1:])): w = window(a, b, max(west, east)+30000); d, t, s = seg(G[w], H[w], a, b); reach = np.where(s < 0, east, west); reach = np.where(((t <= 0) & (k == 0)) | ((t >= 1) & (k == len(q)-2)), min(west, east), reach); reach = np.where((t <= 0) | (t >= 1), min(west, east)+(np.where(s < 0, east, west)-min(west, east))*np.clip(np.abs(s)/math.hypot(b[0]-a[0], b[1]-a[1])/np.maximum(d, 1), 0, 1), reach) if SIN or BAL or BER else reach; big[w] = np.maximum(big[w], (a[2]+(b[2]-a[2])*t)*np.clip(1-d/reach, 0, 1)**1.25)
    main = np.array(BORDER) if NAM else (X-at(118.9, 24.4)[0])*.80-(Y-at(118.9, 24.4)[1])*.60 < 42000            # China: everything north-west of the middle of the strait
    inland = np.clip(dry if NAM else shore, 0, None); hills = smooth(2500, 60000, inland)*(200+1150*fbm(X/21000+4, Y/21000+2, 31))+smooth(1500, 9000, inland)*330*np.clip(fbm(X/9000+1, Y/9000+7, 34)-.42, 0, 1)*2.4
    big = np.where(main, np.maximum(big, hills), big*(.72+.5*fbm(X/7000, Y/7000, 41))) if not NAM else np.maximum(big*(.62+.7*fbm(X/7000, Y/7000, 41)), hills*(np.where(np.hypot(X, Y) < 45000, .04, .5-.38*smooth(-170000, -240000, Y)) if MAL else .10 if SIN else .05 if OST else .11 if CHAN or REI or FAL or BAL else .34 if ARC or BER else .7))
    if MAL:      # the long slopes of the Libyan hills meet without a step
        soft = big.copy(); south = smooth(-190000, -220000, Y)
        for _ in range(60): soft = (soft+np.roll(soft, 1, 0)+np.roll(soft, -1, 0)+np.roll(soft, 1, 1)+np.roll(soft, -1, 1))/5
        big = big*(1-south)+soft*south
    up = np.zeros((N, N))
    for poly, z in FLATS:
        q = [at(*p) for p in poly]; im = Image.new('1', (N, N)); ImageDraw.Draw(im).polygon([((x-CX)/CELL+N/2, (y-CY)/CELL+N/2) for x, y in q], fill=1); inside = np.array(im); d = ring(X, Y, q)
        k = smooth(-7000, 5000, np.where(inside, d, -d)+(fbm(X/9000, Y/9000, 44)-.5)*9000); big *= 1-.97*k; up = np.maximum(up, z*k)
    for _, x, y, r in CITIES: big = big*smooth(.8*r, 1.7*r+2000, np.hypot(X-x, Y-y)+(fbm(X/3000+5, Y/3000+1, 63)-.5)*2500)      # cities lie on level ground: Taipei in its basin
    rough = np.clip(big/1500, 0, 1)*.88+.05; rough = np.where(isle > 60, .16, rough); rough = np.minimum(rough, .08) if MID else np.maximum(rough, .2) if PAC else np.maximum(rough, .10) if ARC or BER else np.maximum(rough*.8, .04) if CHAN or REI or OST or BAL else np.maximum(rough, .07) if FAL else rough        # jungle down to the beach
    h = 6+smooth(0, 14000, inland)*(38 if not NAM else 0 if MID else 8)+up+big+isle+(fbm(X/4000, Y/4000, 51)-.5)*(1 if MID else np.where(np.hypot(X, Y) < 45000, 7, 18) if MAL else 18)
    if MID: h -= 4
    town = np.zeros((N, N)); ragged = (fbm(X/2600, Y/2600, 61)-.5)
    for _, x, y, r in CITIES: town = np.maximum(town, np.clip(1.05-np.hypot(X-x, Y-y)/r*.62+ragged*.75, 0, 1))
    town = np.maximum(town, np.clip((fbm(X/3300+8, Y/3300+3, 66)-(.76 if PAC or SIN else .7 if CHAN or REI else .76 if BAL else .74 if OST else .97 if BER else .82 if ARC or FAL else .66))*5, 0, .75)); town *= 1-smooth(120, 420, big)      # villages on the plains
    for _, x, y, z in BASES:
        q = np.hypot(X-x, Y-y); f = smooth(2900, 6500, q); h = z+(h-z)*f; rough = .0+rough*f; town *= smooth(*((1500, 1900) if MAL else (2700, 3300)), q)      # Mosta and Mdina stand close to Takali
    ice = pools*1.
    if ARC:
        lon, lat = X/39890+18.540, Y/111570+69.056; ragged = (fbm(X/30000, Y/30000, 71)-.5)
        for line, half in LAKES+STREAMS:
            q = [at(*p) for p in line]
            for a, b in zip(q, q[1:]): ice = np.maximum(ice, seg(X, Y, a, b)[0] < half+6000)
        ice = np.maximum(ice, (lat < 66.6) & (lon > 17) & (lon < 28)); ice = np.maximum(ice, smooth(-.25, .45, (68.1-lat)+(lon-38)*.0+ragged*1.2)*(lon > 31.5)); ice = np.maximum(ice, smooth(0, 1.5, (lat-73.6)+(lon-30)*.16+ragged*3.4))
    if BER:      # the pack ice comes down from the north and grows out from every coast and bay
        lon, lat = X/49300-169.200, Y/111480+63.700; ragged = (fbm(X/30000, Y/30000, 71)-.5); floes = (fbm(X/5200, Y/5200, 73)-.5)
        ice = smooth(-.35, .45, (lat-67.1)+ragged*2.2+floes*.8); ice = np.maximum(ice, (smooth(-16000, -4000, shore+ragged*16000)*smooth(61.5, 64.5, lat)))
        for a, b, w in ((-161.6, 64.3, 62000), (-162.3, 66.5, 60000), (-179.0, 65.9, 40000), (-182.5, 64.7, 52000), (-165.9, 65.2, 26000), (-164.6, 62.7, 40000)): x, y = at(a, b); ice = np.maximum(ice, smooth(w*1.15, w*.8, np.hypot(X-x, Y-y)+ragged*30000))
        ice = np.where((shore < 0) & (ice < .9), ice*(floes+.5 < ice*.9+.05), ice); ice = np.maximum(ice, pools)
    if MAL:      # what is green in July: Etna's foot, the citrus of Catania and Palermo, the terraces of Malta; in Africa only the oases of the coast
        ragged = fbm(X/12000, Y/12000, 163)-.5; desert = smooth(-130000, -190000, Y+X*.0+60000*smooth(-190000, -250000, X)); ice = np.where(shore > 0, np.clip(.78+ragged*.7-big/4200-desert*.66+desert*smooth(9000, 1500, shore)*.62*(fbm(X/14000, Y/14000, 171) > .47), 0, 1), 0)
    if REI:      # how far it is to the fence between the two Germanies: a half on it, less in the east
        q = [at(*p) for p in EAST]; im = Image.new('1', (N, N)); ImageDraw.Draw(im).polygon([((x-CX)/CELL+N/2, (y-CY)/CELL+N/2) for x, y in q], fill=1); d = ring(X, Y, q)
        ice = np.where(shore > 0, .5+np.clip((np.where(np.array(im), -d, d)+(fbm(X/6000, Y/6000, 141)-.5)*5000)/2000, -.5, .5), 1.)
    if SIN: ice = green(X, Y, shore, at, fbm, smooth, seg, window, np); rough = np.where(ice > .4, np.minimum(rough, .06+big/4000), rough); town = np.maximum(town, ice*np.clip((fbm(X/3300+8, Y/3300+3, 66)-.68)*5, 0, .75)); town *= np.where(sum((np.hypot(X-x, Y-y) < 2700) for _, x, y, _ in BASES) > 0, 0, 1)
    if NEV or GUL: h, big, rough, ice, town = shape(X, Y, shore, globals())
    if MID or FAL: deep = shore < -1500; h, big, rough, town = [np.where(deep, a, q) for a, q in ((1, h), (0, big), (.05, rough), (0, town))]      # open sea packs small
    h = np.clip(h, 1, 4090); v = (h*16).astype(int); b = np.clip(shore/1000*.5+.5, 0, 1)*255
    keep = lambda im, name, **k: None if '85' in sys.argv and name != 'chart.png' else im.save(OUT+('chart85.png' if '85' in sys.argv else name), **k)
    keep(Image.fromarray(np.stack([v >> 8, v & 255, b, rough*255], -1).astype(np.uint8), 'RGBA'), 'land.png')
    keep(Image.fromarray((np.stack([town, np.clip(big/4000, 0, 1), ice if ARC or BER or NEV or GUL or REI or MAL or SIN else np.where(main & (not NAM), 1., 0.)], -1)*255).astype(np.uint8), 'RGB'), 'cover.png')
    # relief too fine for the map: a 20 km tile that repeats, scaled by the roughness of the country
    M = 512; j, i = np.mgrid[0:M, 0:M]/M; tot = np.zeros((M, M)); amp = 1.
    for o, n in enumerate((4, 9, 19, 41, 83)): tot += amp*(1-np.abs(noise(i*n, j*n, 70+o, n)*2-1)**.8*1.0); amp *= .46
    tot = (tot-tot.min())/(tot.max()-tot.min()); v = (tot*65535).astype(int)
    woods = noise(i*34, j*34, 81, 34)*.55+noise(i*71, j*71, 82, 71)*.3+noise(i*143, j*143, 83, 143)*.15; fine = noise(i*60, j*60, 91, 60)*.6+noise(i*128, j*128, 92, 128)*.4
    if not NAM: Image.fromarray(np.stack([v >> 8, v & 255, woods*255, fine*255], -1).astype(np.uint8), 'RGBA').save(HERE+'/../assets/relief.png')
    # the chart in the cockpit and the ready room: 250 m to the pixel, north up
    K = 1 if N == 2048 else 2; B = K*N; big_ = lambda v: np.asarray(Image.fromarray(np.float32(v)).resize((B, B), Image.BICUBIC)); hh, sh, tw, ro, mn = big_(h), big_(shore), big_(town), big_(rough), big_(main*1.)
    q, p = np.mgrid[0:B, 0:B]; x, y = (p-B/2)*CELL/K+CX, (q-B/2)*CELL/K+CY; hh = hh+ro*480*(tot[np.floor(y/40).astype(int) % M, np.floor(x/40).astype(int) % M]-.3); sh = sh+(noise(x/700, y/700, 95)-.5)*260
    gy, gx = np.gradient(hh, 250.); lit = np.clip((gx*-.7+gy*-.7)*2.2, -1, 1)*-1; band = np.floor(np.clip(hh, 0, 3999)/500); step = np.clip(band/7, 0, 1)[..., None]
    tai = np.array([44, 82, 46.])*(1-step)+np.array([150, 142, 104.])*step; chi = np.array([92, 72, 44.])*(1-step)+np.array([168, 146, 110.])*step; c = np.where(mn[..., None] > .5, chi, tai)*(1+.42*lit[..., None])
    if ARC or BER: ASIDE = ASIDE if ARC else np.zeros((N, N)); tai = np.array([150, 164, 158.])*(1-step)+np.array([232, 236, 238.])*step; chi = np.array([176, 158, 140.])*(1-step)+np.array([238, 230, 222.])*step; neu = np.array([188, 184, 142.])*(1-step)+np.array([238, 236, 220.])*step; c = np.where(mn[..., None] > .5, chi, np.where(big_(np.array(ASIDE)*1.)[..., None] > .5, neu, tai))*(1+.6*lit[..., None])
    if NEV: tai = np.array([178, 146, 108.])*(1-step)+np.array([226, 208, 176.])*step; chi = np.array([164, 128, 104.])*(1-step)+np.array([214, 188, 164.])*step; red = smooth(-114.4, -113.4, x/89060-115.034+(fbm(x/30000, y/30000, 131)-.5)*.9)[..., None]; tai = tai*(1-red)+red*(np.array([176, 112, 78.])*(1-step)+np.array([220, 176, 134.])*step); pine = smooth(1450, 1900, hh)[..., None]; tai = tai*(1-pine*.6)+np.array([96, 120, 78.])*pine*.6; c = np.where(mn[..., None] > .5, chi, tai)*(1+.75*lit[..., None]); c = np.where((big_(ice) > .5)[..., None], np.array([236, 228, 208.]), c)
    if FAL: tai = np.array([112, 112, 66.])*(1-step)+np.array([168, 160, 132.])*step; chi = np.array([146, 126, 86.])*(1-step)+np.array([196, 184, 160.])*step; c = np.where(mn[..., None] > .5, chi, tai)*(1+.6*lit[..., None])
    if MAL: dry_ = np.clip(1-big_(ice), 0, 1)[..., None]; tai = np.array([116, 124, 72.])*(1-dry_)+np.array([206, 180, 134.])*dry_; chi = np.array([138, 118, 74.])*(1-dry_)+np.array([194, 158, 116.])*dry_; c = np.where(mn[..., None] > .5, chi, tai)*(1-step*.5)+np.array([196, 188, 170.])*step*.5; c = c*(1+.55*lit[..., None])
    if GUL or SIN: tai = np.array([196, 172, 128.])*(1-step)+np.array([224, 208, 176.])*step; chi = np.array([172, 132, 92.])*(1-step)+np.array([206, 176, 140.])*step; neu = np.array([168, 164, 140.])*(1-step)+np.array([214, 210, 194.])*step; c = np.where(mn[..., None] > .5, chi, np.where(big_(np.array(ASIDE)*1.)[..., None] > .5, neu, tai)); c = (c+(np.array([112, 124, 66.])-c)*np.clip(big_(ice), 0, 1)[..., None]*.7)*(1+.7*lit[..., None])
    if BAL: tai = np.array([58, 96, 62.])*(1-step)+np.array([140, 146, 112.])*step; chi = np.array([120, 88, 62.])*(1-step)+np.array([172, 150, 118.])*step; neu = np.array([128, 130, 96.])*(1-step)+np.array([176, 174, 148.])*step; c = np.where(mn[..., None] > .5, chi, np.where(big_(np.array(ASIDE)*1.)[..., None] > .5, neu, tai))*(1+.5*lit[..., None])
    edge = np.zeros((B, B), bool)
    for dq, dp in ((0, 1), (1, 0)): edge |= band != np.roll(band, -1, 0 if dq else 1)
    c[edge & (hh > 450)] *= .78; c[tw > .5] = (176, 138, 92); c[(tw > .5) & ((p+q) % 3 == 0)] = (120, 92, 64)
    im = Image.fromarray(np.clip(c, 0, 255).astype(np.uint8)); g = ImageDraw.Draw(im); px = lambda lon, lat: ((at(lon, lat)[0]-CX)/CELL*K+B/2, (at(lon, lat)[1]-CY)/CELL*K+B/2)
    def way(pts, col, w, wild):
        out = []
        for k, (a, b) in enumerate(zip(pts, pts[1:])):
            a, b = px(*a), px(*b); n = max(2, int(math.dist(a, b)/5))
            for t in np.arange(n)/n: u = a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t; e = math.sin(math.pi*t)*wild; out.append((u[0]+(float(noise(np.array(u[0]/9), np.array(u[1]/9), 97))-.5)*e, u[1]+(float(noise(np.array(u[0]/9), np.array(u[1]/9), 98))-.5)*e))
        g.line(out+[px(*pts[-1])], fill=col, width=w)
    for r in WAYS or ([(121.2, 23.95), (120.9, 23.82), (120.6, 23.8), (120.2, 23.85)], [(120.72, 23.15), (120.6, 22.9), (120.48, 22.7), (120.41, 22.44)], [(121.25, 24.27), (120.95, 24.2), (120.72, 24.32), (120.55, 24.36)], [(120.95, 23.98), (120.68, 24.06), (120.46, 24.2)], [(121.35, 24.75), (121.45, 24.98), (121.51, 25.07), (121.41, 25.2)], [(120.7, 23.3), (120.35, 23.17), (120.03, 23.06)], [(121.35, 24.46), (121.6, 24.66), (121.86, 24.72)], [(121.25, 23.1), (121.32, 23.4), (121.53, 23.47)], [(118.2, 26.6), (118.8, 26.2), (119.3, 26.03), (119.6, 26.07)], [(118.0, 25.3), (118.45, 25.0), (118.72, 24.86)], [(117.2, 24.9), (117.6, 24.53), (117.96, 24.44)]): way(r, (58, 116, 146), 2, 26)
    for r, col in ROADS or (([(121.73, 25.12), (121.53, 25.05), (121.3, 24.98), (120.98, 24.79), (120.82, 24.55), (120.68, 24.2), (120.56, 24.05), (120.5, 23.75), (120.45, 23.48), (120.28, 23.2), (120.24, 23.0), (120.34, 22.68), (120.33, 22.6)], (222, 178, 92)), ([(120.36, 22.64), (120.49, 22.67), (120.58, 22.4), (120.72, 22.2), (120.88, 22.3), (121.0, 22.62), (121.13, 22.75), (121.3, 23.05), (121.4, 23.5), (121.58, 23.98), (121.72, 24.3), (121.83, 24.6), (121.75, 24.74), (121.72, 24.95), (121.55, 25.04)], (186, 150, 96)), ([(120.67, 24.15), (120.95, 24.2), (121.3, 24.18), (121.6, 24.0)], (186, 150, 96)), ([(119.3, 26.6), (119.3, 26.07), (119.37, 25.72), (119.01, 25.43), (118.6, 24.9), (118.15, 24.68), (117.66, 24.51), (117.4, 24.0), (117.1, 23.7)], (222, 178, 92)), ([(119.3, 26.07), (118.5, 26.35), (117.8, 26.9)], (186, 150, 96))): way(r, col, 1, 12)
    c = np.array(im).astype(float); deep = np.floor(np.clip(-sh/9000, 0, 5))/5; sea = np.array([52, 118, 146.])*(1-deep[..., None])+np.array([24, 62, 92.])*deep[..., None]; wet = sh <= 0; sea = np.where((big_(ice)*(ARC or BER) > .5)[..., None], np.array([186, 206, 214.])-deep[..., None]*14, sea); c = np.where(wet[..., None], sea, c); rim = wet ^ (np.roll(wet, 1, 0) & np.roll(wet, -1, 0) & np.roll(wet, 1, 1) & np.roll(wet, -1, 1)); c[rim & wet] = (64, 122, 150) if N == 2048 else (24, 40, 48)
    keep(Image.fromarray(np.clip(c, 0, 255).astype(np.uint8)[::-1]).quantize(96, dither=Image.Dither.NONE), 'chart.png', optimize=True)
    # a picture for checking
    land = shore > 0; pic = np.where(land[..., None], np.stack([60+h/22, 105+h/30-rough*30, 60+h/26], -1), np.array([34, 74, 104.])); pic[(town > .5) & land] = (190, 150, 120); im = Image.fromarray(np.clip(pic, 0, 255).astype(np.uint8)[::-1]); g = ImageDraw.Draw(im)
    for n, x, y, *_ in BASES: a, b = (x-CX)/CELL+N/2, N/2-(y-CY)/CELL; g.ellipse((a-3, b-3, a+3, b+3), fill='red'); g.text((a+6, b-5), n, fill='white')
    pics = [a for a in sys.argv[1:] if a.endswith('.png')]; im.save(pics[0]) if pics else None

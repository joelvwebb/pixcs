# Drives the game inside its own nested display with real key and mouse events.
import ctypes as C, subprocess as S, os, time, sys
D=b':7'; O=os.path.dirname(os.path.abspath(__file__)); data=O+'/save'; os.makedirs(data,exist_ok=True)
x=S.Popen(['Xephyr',':7','-screen','1280x720','-br','-ac','-noreset'],stderr=S.DEVNULL); g=None
try:
    time.sleep(1.5); X=C.CDLL('libX11.so.6'); T=C.CDLL('libXtst.so.6'); X.XOpenDisplay.restype=C.c_void_p; d=C.c_void_p(X.XOpenDisplay(D)); assert d.value
    X.XStringToKeysym.restype=C.c_ulong; X.XKeysymToKeycode.argtypes=[C.c_void_p,C.c_ulong]
    env=dict(os.environ,DISPLAY=':7',XDG_DATA_HOME=data); env.pop('WAYLAND_DISPLAY',None)
    [os.remove(os.path.join(r,q)) for r,_,f in os.walk(data) for q in f if q in ('crash.txt','last-run.txt')]      # a run that was stopped looks like a crash, and Enter would then open the browser with a report
    g=S.Popen(['target/debug/pixcs'],env=env,stdout=S.PIPE,stderr=S.STDOUT); time.sleep(5)
    X.XDefaultRootWindow.restype=C.c_ulong; root=X.XDefaultRootWindow(d); a,b=C.c_ulong(),C.c_ulong(); kids=C.POINTER(C.c_ulong)(); n=C.c_uint(); X.XQueryTree(d,C.c_ulong(root),C.byref(a),C.byref(b),C.byref(kids),C.byref(n))
    for i in range(n.value): X.XSetInputFocus(d,C.c_ulong(kids[i]),1,0)
    def key(k,hold=.12):
        c=X.XKeysymToKeycode(d,X.XStringToKeysym(k.encode())); assert c,k; T.XTestFakeKeyEvent(d,c,1,0); X.XFlush(d); time.sleep(hold); T.XTestFakeKeyEvent(d,c,0,0); X.XFlush(d); time.sleep(.18)
    def click(px,py):
        T.XTestFakeMotionEvent(d,-1,int(px*2),int(py*2),0); X.XFlush(d); time.sleep(.15); T.XTestFakeButtonEvent(d,1,1,0); X.XFlush(d); time.sleep(.12); T.XTestFakeButtonEvent(d,1,0,0); X.XFlush(d); time.sleep(.18)
    class I(C.Structure): _fields_=[('w',C.c_int),('h',C.c_int),('xo',C.c_int),('f',C.c_int),('data',C.POINTER(C.c_ubyte)),('bo',C.c_int),('u',C.c_int),('bbo',C.c_int),('pad',C.c_int),('depth',C.c_int),('bpl',C.c_int)]
    X.XGetImage.restype=C.POINTER(I); from PIL import Image; pics=[]
    def pic(name): q=X.XGetImage(d,C.c_ulong(root),0,0,1280,720,C.c_ulong(0xffffffff),2).contents; pics.append((name,Image.frombytes('RGB',(1280,720),C.string_at(q.data,q.bpl*720),'raw','BGRX',q.bpl)))
    exec(open(sys.argv[1]).read())
    print('alive',g.poll() is None,'code',g.poll())
    im=Image.new('RGB',(1280*2,720*((len(pics)+1)//2)))
    for i,(n,p) in enumerate(pics): im.paste(p,(i%2*1280,i//2*720))
    im.save(O+'/drive.png')
finally:
    if g:
        g.terminate(); print(g.stdout.read().decode()[-800:])
    x.terminate()
for r,_,f in os.walk(data):
    for q in f: print(q,open(os.path.join(r,q)).read()[:900])

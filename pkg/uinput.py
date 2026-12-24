"""A pretend game pad or joystick, to try the controllers without one. Linux only; needs write access to /dev/uinput.
python3 pkg/uinput.py pad|stick "k 304 1; s .1; k 304 0; a 1 32767; s 1; a 1 0"   (k: button code and state, a: axis code and value, s: seconds)"""
import fcntl, struct, sys, time
kind, plan = sys.argv[1], sys.argv[2]; f = open('/dev/uinput', 'wb', buffering=0); I = lambda n, v: fcntl.ioctl(f, 0x40045500+n, v)
keys = [0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e] if kind == 'pad' else list(range(0x120, 0x12c)); axes = [0, 1, 2, 3, 4, 5, 16, 17] if kind == 'pad' else [0, 1, 5, 6, 16, 17]
I(100, 1); I(100, 3); [I(101, k) for k in keys]; [I(103, a) for a in axes]
lo, hi = [0]*64, [0]*64
for a in axes: lo[a], hi[a] = (-1, 1) if a > 15 else (0, 255) if kind == 'pad' and a in (2, 5) else (-32767, 32767)
f.write(struct.pack('80sHHHHI', b'PixCS test '+kind.encode(), 3, 0x1234, 0x5678 if kind == 'pad' else 0x5679, 1, 0)+struct.pack('256i', *hi, *lo, *[0]*128)); fcntl.ioctl(f, 0x5501)
def send(t, c, v): f.write(struct.pack('llHHi', 0, 0, t, c, v)+struct.pack('llHHi', 0, 0, 0, 0, 0))
time.sleep(1.5)
for q in plan.split(';'):
    q = q.split()
    if q: time.sleep(float(q[1])) if q[0] == 's' else send({'k': 1, 'a': 3}[q[0]], int(q[1]), int(q[2]))
time.sleep(.3); fcntl.ioctl(f, 0x5502)

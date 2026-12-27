# A pretend person with a mouse and a keyboard of their own (those of the test screen, not the ones programs press through).
# usage: theirs.py STEP...    to X,Y   nudge N   click   down   up   type TEXT   key NAME   chord alt+Tab   wait SECONDS
import ctypes as c, sys, time
class Info(c.Structure): _fields_ = [("id", c.c_ulong), ("type", c.c_ulong), ("name", c.c_char_p), ("classes", c.c_int), ("use", c.c_int), ("info", c.c_void_p)]
X, Xi, T = c.CDLL("libX11.so.6"), c.CDLL("libXi.so.6"), c.CDLL("libXtst.so.6")
P, U = c.c_void_p, c.c_ulong
X.XOpenDisplay.restype = Xi.XOpenDevice.restype = P; Xi.XListInputDevices.restype = c.POINTER(Info); Xi.XListInputDevices.argtypes = [P, c.POINTER(c.c_int)]; Xi.XOpenDevice.argtypes = [P, U]
X.XSync.argtypes = [P, c.c_int]; X.XKeysymToKeycode.argtypes = [P, U]; X.XKeysymToKeycode.restype = c.c_ubyte; X.XKeycodeToKeysym.argtypes = [P, c.c_ubyte, c.c_int]; X.XKeycodeToKeysym.restype = U
X.XStringToKeysym.restype = U; X.XStringToKeysym.argtypes = [c.c_char_p]; X.XDefaultRootWindow.argtypes = [P]; X.XDefaultRootWindow.restype = U
X.XQueryPointer.argtypes = [P, U] + [P] * 7
T.XTestFakeDeviceMotionEvent.argtypes = [P, P, c.c_int, c.c_int, c.POINTER(c.c_int), c.c_int, U]
for f in (T.XTestFakeDeviceButtonEvent, T.XTestFakeDeviceKeyEvent): f.argtypes = [P, P, c.c_uint, c.c_int, P, c.c_int, U]
d = X.XOpenDisplay(None); root = X.XDefaultRootWindow(d); n = c.c_int(); every = Xi.XListInputDevices(d, c.byref(n))
def own(kind):
    found = [every[i].id for i in range(n.value) if kind in every[i].name.lower() and b"XTEST" not in every[i].name and b"core" not in every[i].name]
    if not found: sys.exit("no " + kind.decode() + " of its own")
    return Xi.XOpenDevice(d, found[0])
mouse, keyboard = own(b"mouse"), own(b"keyboard")
def at():
    a = [c.c_ulong(), c.c_ulong(), c.c_int(), c.c_int(), c.c_int(), c.c_int(), c.c_uint()]; X.XQueryPointer(d, root, *[c.cast(c.byref(v), P) for v in a]); return a[2].value, a[3].value
def move(dx, dy): T.XTestFakeDeviceMotionEvent(d, mouse, 1, 0, (c.c_int * 2)(int(dx), int(dy)), 2, 0); X.XSync(d, 0); time.sleep(0.012)
def to(x, y):
    for _ in range(400):
        p = at(); dx, dy = x - p[0], y - p[1]
        if abs(dx) <= 1 and abs(dy) <= 1: return
        cut = lambda v: max(-40, min(40, v if abs(v) < 6 else v / 3)); move(cut(dx), cut(dy))
def button(down): T.XTestFakeDeviceButtonEvent(d, mouse, 1, down, None, 0, 0); X.XSync(d, 0); time.sleep(0.05)
def key(code, down): T.XTestFakeDeviceKeyEvent(d, keyboard, code, down, None, 0, 0); X.XSync(d, 0); time.sleep(0.015)
def write(text):
    shift = X.XKeysymToKeycode(d, 0xffe1)
    for ch in text:
        sym = 0xff0d if ch == "\n" else ord(ch); code = X.XKeysymToKeycode(d, sym); up = X.XKeycodeToKeysym(d, code, 0) != sym
        if up: key(shift, 1)
        key(code, 1); key(code, 0)
        if up: key(shift, 0)
        time.sleep(0.04)
a = sys.argv[1:]
while a:
    s = a.pop(0)
    if s == "to": to(*map(int, a.pop(0).split(",")))
    elif s == "nudge": n_ = int(a.pop(0)); [move(3, 2) for _ in range(n_)]
    elif s == "click":
        button(1); button(0)
        # a hand takes this long from the mouse to the keys; faster ones overtake the click, which the window manager looks at first
        if a and a[0] in ("type", "key"): time.sleep(0.35)
    elif s == "down": button(1)
    elif s == "up": button(0)
    elif s == "type": write(a.pop(0).replace("\\n", "\n"))
    elif s == "key": k = X.XKeysymToKeycode(d, X.XStringToKeysym(a.pop(0).encode())); key(k, 1); key(k, 0)
    elif s == "chord":
        *held, k = [X.XKeysymToKeycode(d, X.XStringToKeysym({"alt": "Alt_L", "ctrl": "Control_L", "super": "Super_L", "shift": "Shift_L"}.get(n, n).encode())) for n in a.pop(0).split("+")]
        [key(m, 1) for m in held]; time.sleep(0.1); key(k, 1); key(k, 0); time.sleep(0.25); [key(m, 0) for m in held]; time.sleep(0.4)
    elif s == "wait": time.sleep(float(a.pop(0)))
    else: sys.exit("no step " + s)

# Uses the mouse and the keyboard of the test screen itself, where xdotool presses as programs do.
# usage: mouse.py [down|up|click]     mouse.py keys "Text\n"     mouse.py press "ctrl+a shift+Left Delete"
import ctypes as c, sys, time
class Info(c.Structure): _fields_ = [("id", c.c_ulong), ("type", c.c_ulong), ("name", c.c_char_p), ("classes", c.c_int), ("use", c.c_int), ("info", c.c_void_p)]
X, Xi, T = c.CDLL("libX11.so.6"), c.CDLL("libXi.so.6"), c.CDLL("libXtst.so.6")
X.XOpenDisplay.restype = Xi.XOpenDevice.restype = c.c_void_p; Xi.XListInputDevices.restype = c.POINTER(Info)
Xi.XListInputDevices.argtypes = [c.c_void_p, c.POINTER(c.c_int)]; Xi.XOpenDevice.argtypes = [c.c_void_p, c.c_ulong]; X.XSync.argtypes = [c.c_void_p, c.c_int]
X.XKeysymToKeycode.argtypes = [c.c_void_p, c.c_ulong]; X.XKeysymToKeycode.restype = c.c_ubyte; X.XKeycodeToKeysym.argtypes = [c.c_void_p, c.c_ubyte, c.c_int]; X.XKeycodeToKeysym.restype = c.c_ulong
for f in (T.XTestFakeDeviceButtonEvent, T.XTestFakeDeviceKeyEvent): f.argtypes = [c.c_void_p, c.c_void_p, c.c_uint, c.c_int, c.c_void_p, c.c_int, c.c_ulong]
d = X.XOpenDisplay(None); n = c.c_int(); all = Xi.XListInputDevices(d, c.byref(n)); how = sys.argv[1] if len(sys.argv) > 1 else "click"
kind = b"keyboard" if how in ("keys", "press") else b"mouse"
own = [all[i].id for i in range(n.value) if kind in all[i].name.lower() and b"XTEST" not in all[i].name and b"core" not in all[i].name]
if not own: sys.exit("no " + kind.decode() + " of its own")
m = Xi.XOpenDevice(d, own[0])
def send(f, code, down): f(d, m, code, down, None, 0, 0); X.XSync(d, 0); time.sleep(0.01)
if how == "keys":
    shift = X.XKeysymToKeycode(d, 0xffe1)
    for ch in sys.argv[2].replace("\\n", "\n").replace("\\b", "\b"):
        sym = {"\n": 0xff0d, "\b": 0xff08}.get(ch, ord(ch)); code = X.XKeysymToKeycode(d, sym); up = X.XKeycodeToKeysym(d, code, 0) != sym
        if up: send(T.XTestFakeDeviceKeyEvent, shift, 1)
        send(T.XTestFakeDeviceKeyEvent, code, 1); send(T.XTestFakeDeviceKeyEvent, code, 0)
        if up: send(T.XTestFakeDeviceKeyEvent, shift, 0)
elif how == "press":
    X.XStringToKeysym.restype = c.c_ulong; names = {"ctrl": "Control_L", "shift": "Shift_L"}
    for chord in sys.argv[2].split():
        codes = [X.XKeysymToKeycode(d, X.XStringToKeysym(names.get(k, k).encode())) for k in chord.split("+")]
        for code in codes: send(T.XTestFakeDeviceKeyEvent, code, 1)
        for code in codes[::-1]: send(T.XTestFakeDeviceKeyEvent, code, 0)
else:
    for press in {"down": [1], "up": [0], "click": [1, 0]}[how]: send(T.XTestFakeDeviceButtonEvent, 1, press); time.sleep(0.08)

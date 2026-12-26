# Presses the button of a mouse of the test screen itself, where xdotool presses as programs do. usage: mouse.py [down|up|click]
import ctypes as c, sys, time
class Info(c.Structure): _fields_ = [("id", c.c_ulong), ("type", c.c_ulong), ("name", c.c_char_p), ("classes", c.c_int), ("use", c.c_int), ("info", c.c_void_p)]
X, Xi, T = c.CDLL("libX11.so.6"), c.CDLL("libXi.so.6"), c.CDLL("libXtst.so.6")
X.XOpenDisplay.restype = Xi.XOpenDevice.restype = c.c_void_p; Xi.XListInputDevices.restype = c.POINTER(Info)
Xi.XListInputDevices.argtypes = [c.c_void_p, c.POINTER(c.c_int)]; Xi.XOpenDevice.argtypes = [c.c_void_p, c.c_ulong]; X.XSync.argtypes = [c.c_void_p, c.c_int]
T.XTestFakeDeviceButtonEvent.argtypes = [c.c_void_p, c.c_void_p, c.c_uint, c.c_int, c.c_void_p, c.c_int, c.c_ulong]
d = X.XOpenDisplay(None); n = c.c_int(); all = Xi.XListInputDevices(d, c.byref(n))
mice = [all[i].id for i in range(n.value) if b"mouse" in all[i].name.lower() and b"XTEST" not in all[i].name]
if not mice: sys.exit("no mouse of its own")
m = Xi.XOpenDevice(d, mice[0]); how = sys.argv[1] if len(sys.argv) > 1 else "click"
for press in {"down": [1], "up": [0], "click": [1, 0]}[how]: T.XTestFakeDeviceButtonEvent(d, m, 1, press, None, 0, 0); X.XSync(d, 0); time.sleep(0.08)

#!/usr/bin/python3
"""Switch to keyboard layout N (1 is the first) through XKB, as a layout switcher does; with no N, print the one in use."""
import ctypes, sys
x = ctypes.CDLL("libX11.so.6"); d = x.XOpenDisplay(None)
class State(ctypes.Structure): _fields_ = [("group", ctypes.c_ubyte), ("rest", ctypes.c_ubyte * 31)]
if len(sys.argv) > 1: x.XkbLockGroup(d, 0x100, int(sys.argv[1]) - 1); x.XSync(d, 0)
s = State(); x.XkbGetState(d, 0x100, ctypes.byref(s)); print(s.group + 1)

#!/usr/bin/python3
"""Watch the screen round a point for up to 15 s, as the click comes late on a busy computer; exit 0 if the ripple's blue shows there and has gone by the end.
usage: ripple.py X Y"""
import sys, time, gi
import os; os.environ["GDK_SCALE"] = "1"   # places on the screen are dots, at any size
gi.require_version("Gdk", "3.0"); from gi.repository import Gdk
x, y = int(sys.argv[1]), int(sys.argv[2]); root = Gdk.get_default_root_window()
def blue():
    p = Gdk.pixbuf_get_from_window(root, x - 40, y - 40, 80, 80)
    d, n, r = p.get_pixels(), p.get_n_channels(), p.get_rowstride()
    return sum(1 for j in range(0, 80, 2) for i in range(0, 80, 2)
               if (lambda q: q[2] > 150 and q[2] - q[0] > 90)(d[j * r + i * n:j * r + i * n + 3]))
seen, last, start = 0, None, time.time()
while time.time() - start < 15 and (last is None or time.time() - last < 0.3):
    n = blue(); seen = max(seen, n)
    if n > 5: last = time.time()
    time.sleep(0.02)
time.sleep(0.4); left = blue()
print(f"blue pixels seen {seen}, left after {left}"); sys.exit(not (seen > 5 and left == 0))

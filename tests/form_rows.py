# Where the rows of a question's form are: one "x y" per letter or box, from the top. usage: form_rows.py X Y WIDTH HEIGHT EM [picture]
import os, sys, gi
os.environ["GDK_SCALE"] = "1"; gi.require_version("Gdk", "3.0")
from gi.repository import Gdk
x, y, w, h, em = map(int, sys.argv[1:6]); pad = em * 5 // 4
p = Gdk.pixbuf_get_from_window(Gdk.get_default_root_window(), x, y, w, h)
if len(sys.argv) > 6: p.savev(sys.argv[6], "png", [], [])
px, n, row = p.get_pixels(), p.get_n_channels(), p.get_rowstride(); col = pad + em // 2 + 1
plain = [(30, 31, 34), (45, 48, 54)]
def ground(j): q = px[j * row + col * n:j * row + col * n + 3]; return any(max(abs(q[i] - g[i]) for i in range(3)) < 5 for g in plain)
start = None
for j in range(em // 2, h - em // 2):
    if not ground(j): start = j if start is None else start
    elif start is not None:
        if j - start >= em * 0.8: print(x + pad + em * 6 // 5, y + (start + j) // 2)
        start = None

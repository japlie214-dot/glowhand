#!/usr/bin/python3
"""Exit 0 when two pictures of the same size differ by at most TOLERANCE levels (of 255) in every pixel and channel.
A button still easing back from its pressed shade differs by a level or two; anything drawn on top, such as a click
ripple, by far more."""
import sys, gi
gi.require_version("GdkPixbuf", "2.0")
from gi.repository import GdkPixbuf as G
a, b = (G.Pixbuf.new_from_file(f) for f in sys.argv[1:3]); tolerance = int(sys.argv[3]) if len(sys.argv) > 3 else 8
if (a.get_width(), a.get_height()) != (b.get_width(), b.get_height()): print("not the same size"); sys.exit(1)
worst = max((abs(x - y) for x, y in zip(a.get_pixels(), b.get_pixels())), default=0)
if worst > tolerance: print(f"they differ by up to {worst} levels"); sys.exit(1)

#!/usr/bin/python3
"""Exit 0 if the PNG has none of the glow's blue along its edge. usage: no_blue.py FILE"""
import sys, gi
gi.require_version("GdkPixbuf", "2.0"); from gi.repository import GdkPixbuf
p = GdkPixbuf.Pixbuf.new_from_file(sys.argv[1])
data, step, stride = p.get_pixels(), p.get_n_channels(), p.get_rowstride()
pixels = [data[x * step:x * step + 3] for x in range(p.get_width())]  # the top row, where the glow is strongest
sys.exit(any(b > 150 and b - r > 90 and 90 < g < 200 for r, g, b in pixels))

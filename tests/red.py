#!/usr/bin/python3
"""Exit 0 if there is mark-red within a few pixels of X,Y. usage: red.py FILE X Y"""
import sys, gi
gi.require_version("GdkPixbuf", "2.0"); from gi.repository import GdkPixbuf
p = GdkPixbuf.Pixbuf.new_from_file(sys.argv[1]); d, n, s = p.get_pixels(), p.get_n_channels(), p.get_rowstride()
x, y = int(sys.argv[2]), int(sys.argv[3])
red = lambda r, g, b: r > 190 and g < 50 and b < 50
sys.exit(not any(red(*d[j * s + i * n:j * s + i * n + 3]) for i in range(x - 4, x + 5) for j in range(y - 4, y + 5)))

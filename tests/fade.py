#!/usr/bin/python3
"""Exit 0 if the glow along the top edge dims step by step and then goes. Start it as the cool-down begins."""
import sys, time, gi
gi.require_version("Gdk", "3.0"); from gi.repository import Gdk
root = Gdk.get_default_root_window(); x = root.get_width() // 2
def blue(): return Gdk.pixbuf_get_from_window(root, x, 1, 1, 1).get_pixels()[2]
seen, start = [], time.time()
for at in (0.6, 2.4, 4.2, 6.5):
    time.sleep(max(0, start + at - time.time())); seen.append(blue())
print("top edge blue:", seen)
sys.exit(not (seen[0] > seen[1] > seen[2] > seen[3] and seen[3] < 60 and seen[2] > 60))

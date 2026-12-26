#!/usr/bin/python3
"""A notification bubble over X,Y (W x H) that closes by itself after SECONDS, as notifications do."""
import sys, gi
import os; os.environ["GDK_SCALE"] = "1"   # places on the screen are dots, at any size
gi.require_version("Gtk", "3.0"); gi.require_version("Gdk", "3.0")
from gi.repository import Gtk, Gdk
from gi.repository import GLib
x, y, w, h, secs = (int(a) for a in sys.argv[1:6])
win = Gtk.Window(title=f"hand-overlay {secs}"); win.set_type_hint(Gdk.WindowTypeHint.NOTIFICATION)
win.set_decorated(False); win.set_keep_above(True); win.set_accept_focus(False); win.set_app_paintable(True)
win.set_visual(win.get_screen().get_rgba_visual()); win.set_default_size(w, h); win.move(x, y)
def draw(_, cr):
    cr.set_operator(1)   # SOURCE: replace what is there, alpha included
    cr.set_source_rgba(0.5, 0.5, 0.5, 0.9); cr.paint()
win.connect("draw", draw); win.connect("destroy", Gtk.main_quit); win.show_all(); GLib.timeout_add(secs * 1000, Gtk.main_quit); Gtk.main()

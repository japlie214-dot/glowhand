"""A window with a text cursor that fades in and out, as GTK 4 draws it, whatever this computer has set. With MORE, a thin line that
grows as well, which is work going on. caret.py [MORE]"""
import sys, time, gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, GLib
w = Gtk.Window(title="caret"); w.set_default_size(700, 300); a = Gtk.DrawingArea(); w.add(a); start = time.time()
def draw(_, c):
    c.set_source_rgb(1, 1, 1); c.paint(); t = time.time() - start; f = abs((t / 0.6) % 2 - 1)
    c.set_source_rgba(0, 0, 0, f); c.rectangle(int(sys.argv[2]) if len(sys.argv) > 2 else 101, 60, 1, 18); c.fill()
    if len(sys.argv) > 1 and sys.argv[1] == "more": c.set_source_rgb(0, 0, 0); c.rectangle(20, 201, t * 9, 1); c.fill()
a.connect("draw", draw); GLib.timeout_add(16, lambda: a.queue_draw() or True); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

"""A window that is busy for some seconds after a key before it shows anything. slow.py KIT SECONDS"""
import sys, time
kit, secs = sys.argv[1], float(sys.argv[2])
if kit == "tk":
    import tkinter as tk
    r = tk.Tk(className="slow"); r.title("slow-tk"); r.geometry("500x200+300+300")
    c = tk.Label(r, text="ready", font=("Sans", 30)); c.pack(expand=True)
    def go(_): time.sleep(secs); c.config(text="done")
    r.bind("<Key-a>", go); r.mainloop(); sys.exit()
import gi
gi.require_version("Gtk", "4.0" if kit == "gtk4" else "3.0"); gi.require_version("Gdk", "4.0" if kit == "gtk4" else "3.0")
from gi.repository import Gtk, Gdk, Gio
def start(app):
    w = Gtk.ApplicationWindow(application=app, title=f"slow-{kit}"); w.set_default_size(500, 200)
    label = Gtk.Label(label="ready")
    def go(key):
        if key == Gdk.KEY_a: time.sleep(secs); label.set_markup("<span size='30000'>done</span>")
        return False
    if kit == "gtk4":
        w.set_child(label); k = Gtk.EventControllerKey(); k.connect("key-pressed", lambda c, key, *_: go(key)); w.add_controller(k); w.present()
    else:
        w.add(label); w.connect("key-press-event", lambda _, e: go(e.keyval)); w.show_all()
a = Gtk.Application(flags=Gio.ApplicationFlags.NON_UNIQUE); a.connect("activate", start); a.run([])

"""A long form that writes down how it was used: follow.py gtk3|gtk4|tk LOG. Its last field is far below what shows."""
import sys, time
kit, log = sys.argv[1], open(sys.argv[2], "w", buffering=1)
def say(*a): print(f"{time.monotonic():.3f}", *a, file=log)
if kit == "tk":
    import tkinter as tk
    r = tk.Tk(); r.title("follow-tk"); r.geometry("700x500+300+300")
    c = tk.Canvas(r, bg="white"); c.pack(fill="both", expand=True)
    r.bind_all("<Motion>", lambda e: say("motion", e.x_root, e.y_root))
    c.bind("<ButtonPress-1>", lambda e: say("down")); c.bind("<ButtonRelease-1>", lambda e: say("up")); c.bind("<Button-4>", lambda e: say("wheel")); c.bind("<Button-5>", lambda e: say("wheel"))
    r.mainloop(); sys.exit()
import gi
four = kit == "gtk4"
gi.require_version("Gtk", "4.0" if four else "3.0"); gi.require_version("Gdk", "4.0" if four else "3.0")
from gi.repository import Gtk, GLib
def build(w):
    w.set_title("follow-" + kit); w.set_default_size(700, 500)
    sc = Gtk.ScrolledWindow(); box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=30)
    (w.set_child if four else w.add)(sc); (sc.set_child if four else sc.add)(box)
    add = box.append if four else (lambda x: box.pack_start(x, False, False, 0))
    adj = sc.get_vadjustment(); adj.connect("value-changed", lambda a: say("moved", int(a.get_value())))
    for i in range(1, 25):
        l = Gtk.Label(label=f"Field {i}", xalign=0); e = Gtk.Entry(); l.set_mnemonic_widget(e); add(l); add(e)
        e.connect("changed", lambda e, i=i: say("text", i, len(e.get_text()), "scrolled", int(adj.get_value()), repr(e.get_text())))
    held = Gtk.Label(label="nothing yet"); b = Gtk.Button(label="Hold me"); state = {}
    def down(*_): state["t"] = GLib.timeout_add(900, lambda: held.set_text("Unlocked now") or False); say("down"); return False
    def up(*_): say("up"); return False
    if four:
        g = Gtk.GestureClick(); g.set_propagation_phase(Gtk.PropagationPhase.CAPTURE); g.connect("pressed", down); b.connect("clicked", up); b.add_controller(g)
    else: b.connect("pressed", down); b.connect("released", up)
    top = Gtk.Box(spacing=20)
    for x in (b, held): (top.append(x) if four else top.pack_start(x, False, False, 0))
    (box.prepend(top) if four else (add(top), box.reorder_child(top, 0)))
    return w
if four:
    app = Gtk.Application(); app.connect("activate", lambda a: build(Gtk.ApplicationWindow(application=a)).present()); app.run([])
else: w = build(Gtk.Window()); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

"""GTK 4 controls in boxes with padding, which its accessibility forgets when it adds up where they are. padded.py LOG [SEED]"""
import random, sys
import gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, Gdk, Gio
log = open(sys.argv[1], "w", buffering=1); rnd = random.Random(sys.argv[2] if len(sys.argv) > 2 else None)
pads = [rnd.randint(6, 30) for _ in range(8)]; print("pads", pads, file=log)
def start(app):
    css = Gtk.CssProvider(); css.load_from_string("".join(f".p{i} {{ padding: {a}px {rnd.randint(4, 30)}px; }}" for i, a in enumerate(pads)) + ".rows > * { margin: 0; } button { min-width: 90px; }")
    Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css, 800)
    w = Gtk.ApplicationWindow(application=app, title="padded"); w.set_default_size(560, 100)
    outer = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8); outer.add_css_class("p0"); w.set_child(outer)
    form = Gtk.Box(); form.add_css_class("p1"); outer.append(form); inner = Gtk.Box(); inner.add_css_class("p2"); inner.set_hexpand(True); form.append(inner)
    g = Gtk.Grid(row_spacing=6, column_spacing=12, hexpand=True); inner.append(g)
    plans = ["Basic", "Pro", "Team"]; row = 0
    for name in ("City", "Street"):
        e = Gtk.Entry(hexpand=True); e.connect("changed", lambda e, n=name: print(n, e.get_text(), file=log)); l = Gtk.Label(label=name, mnemonic_widget=e); g.attach(l, 0, row, 1, 1); g.attach(e, 1, row, 1, 1); row += 1
    d = Gtk.DropDown.new_from_strings(plans); d.connect("notify::selected", lambda d, _: print("Plan", plans[d.get_selected()], file=log)); l = Gtk.Label(label="Plan", mnemonic_widget=d); g.attach(l, 0, row, 1, 1); g.attach(d, 1, row, 1, 1)
    grid = Gtk.Grid(row_spacing=3, column_spacing=3); grid.add_css_class("p3"); outer.append(grid)
    for i in range(12):
        b = Gtk.Button(label=f"Key {i}"); b.connect("clicked", lambda b: print("pressed", b.get_label(), file=log)); grid.attach(b, i % 4, i // 4, 1, 1)
    w.present()
a = Gtk.Application(flags=Gio.ApplicationFlags.NON_UNIQUE); a.connect("activate", start); a.run([])

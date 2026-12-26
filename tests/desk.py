# Windows for two at one desk. usage: desk.py form|mine|drop|plain|member     What happens in them is written to KIND.log
import sys, gi; gi.require_version("Gtk", "3.0"); gi.require_version("Gdk", "3.0")
kind = sys.argv[1]
log = lambda t: open(kind + ".log", "a").write(t + "\n")
if kind == "plain":   # an app that tells nothing about its controls
    import tkinter as tk
    r = tk.Tk(); r.title("plain"); r.geometry("700x300+60+560"); t = tk.Text(r, font="Mono 14"); t.pack(); t.focus_set()
    def save(): open("plain.txt", "w").write(t.get("1.0", "end-1c")); r.after(50, save)
    save(); r.mainloop(); sys.exit()
from gi.repository import Gtk, Gdk, GLib
w = Gtk.Window(title=kind); box = Gtk.Box(orientation=1, spacing=14, margin=24); w.add(box)
if kind == "form":
    w.set_default_size(700, 420); w.move(60, 60)
    for n in ("Name", "Town", "Note"):
        e = Gtk.Entry(); e.get_accessible().set_name(n); box.pack_start(e, False, False, 0)
    for n in ("Save", "Delete"):
        b = Gtk.Button(label=n); b.connect("clicked", lambda b: log(b.get_label())); box.pack_start(b, False, False, 0)
elif kind == "member":   # one box whose words are a password, in plain sight
    w.set_default_size(480, 300)
    for n, v in (("Name", "Rosa Lind"), ("Password", "Tulip-99x"), ("Town", "")):
        l = Gtk.Label(label=n, xalign=0); e = Gtk.Entry(text=v); l.set_mnemonic_widget(e); e.get_accessible().set_name(n); box.pack_start(l, False, False, 0); box.pack_start(e, False, False, 0)
elif kind == "mine":
    w.set_default_size(700, 500); w.move(1100, 300)
    t = Gtk.TextView(); t.get_accessible().set_name("My notes"); s = Gtk.ScrolledWindow(vexpand=True); s.add(t); box.add(s)
    GLib.timeout_add(50, lambda: (open("mine.txt", "w").write(t.get_buffer().get_property("text")), True)[1])
elif kind == "drop":
    w.set_default_size(900, 400); w.move(60, 60); row = Gtk.Box(spacing=20, homogeneous=True, vexpand=True); box.add(row)
    for n in ("Letter", "Bin", "Folder"):
        e = Gtk.EventBox(); e.add(Gtk.Label(label=n)); e.get_accessible().set_name(n); row.pack_start(e, True, True, 0); e.override_background_color(0, Gdk.RGBA(.8, .85, .9, 1))
        if n == "Letter": e.drag_source_set(Gdk.ModifierType.BUTTON1_MASK, [Gtk.TargetEntry.new("text/plain", 0, 0)], Gdk.DragAction.MOVE); e.connect("drag-data-get", lambda w, c, d, i, t: d.set_text("letter", -1)); e.connect("drag-begin", lambda *a: log("taken"))
        else: e.drag_dest_set(Gtk.DestDefaults.ALL, [Gtk.TargetEntry.new("text/plain", 0, 0)], Gdk.DragAction.MOVE); e.connect("drag-data-received", lambda w, c, x, y, d, i, t, n=n: log("into " + n))
    k = Gtk.Scale.new_with_range(0, 0, 100, 1); k.set_value(20); k.get_accessible().set_name("Volume"); k.connect("value-changed", lambda k: open("volume", "w").write(str(int(k.get_value())))); box.pack_start(k, False, False, 0)
w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

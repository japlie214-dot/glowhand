#!/usr/bin/python3
"""A stock list of 160 rows to scroll, a tip that lies in the way at the start, and a question before a row is deleted. usage: list.py LOG"""
import sys, gi
gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, GLib
log = open(sys.argv[1], "w", buffering=1)
w = Gtk.Window(title="Stock"); w.set_default_size(420, 460); w.connect("destroy", Gtk.main_quit)
b = Gtk.Box(orientation=1, spacing=6, margin=8); w.add(b)
m = Gtk.ListStore(str, int); [m.append(["Part %03d" % i, i * 7 % 50]) for i in range(1, 161)]
v = Gtk.TreeView(model=m); [v.append_column(Gtk.TreeViewColumn(t, Gtk.CellRendererText(), text=i)) for i, t in enumerate(("Name", "Pieces"))]; v.set_enable_search(False)
sc = Gtk.ScrolledWindow(); sc.add(v); b.pack_start(sc, True, True, 0)
d = Gtk.Button(label="Delete"); b.add(d)
def delete(*_):
    model, it = v.get_selection().get_selected()
    if not it: return
    q = Gtk.MessageDialog(transient_for=w, modal=True, text="Delete %s?" % model[it][0], buttons=Gtk.ButtonsType.NONE); q.add_buttons("Keep", 0, "Delete", 1)
    if q.run() == 1: print("deleted", model[it][0], file=log); model.remove(it)
    q.destroy()
d.connect("clicked", delete); w.show_all()
def tip():
    t = Gtk.MessageDialog(transient_for=w, modal=True, text="Tip of the day", secondary_text="Rows can be sorted.", buttons=Gtk.ButtonsType.CLOSE); t.run(); t.destroy(); print("tip closed", file=log)
GLib.idle_add(tip); Gtk.main()

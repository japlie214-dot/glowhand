#!/usr/bin/python3
"""Test window that records what it really receives. usage: app.py TITLE LOGFILE [--above]"""
import sys, gi
gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, GLib
log = open(sys.argv[2], "w", buffering=1)
w = Gtk.Window(title=sys.argv[1]); w.set_default_size(500, 400)

def shown():
    if "--above" in sys.argv: w.set_keep_above(True)
    w.connect("destroy", Gtk.main_quit); w.show_all()

if "--tall" in sys.argv:   # a list longer and wider than the window
    sc = Gtk.ScrolledWindow(); box = Gtk.Box(orientation=1); sc.add(box); w.add(sc)
    for i in range(1, 61):
        b = Gtk.Button(label="Row %d" % i); b.connect("clicked", lambda b: print("row", b.get_label(), file=log)); box.pack_start(b, False, False, 0)
    wide = Gtk.Label(label="wide " * 300); box.pack_start(wide, False, False, 0)
    sc.get_hadjustment().connect("value-changed", lambda a: print("across", int(a.get_value()), file=log))
    shown(); Gtk.main(); sys.exit()
if "--red" in sys.argv:    # a plain red window, to cover another one
    css = Gtk.CssProvider(); css.load_from_data(b"window { background: #ff0000; }")
    w.get_style_context().add_provider(css, 800)
    shown(); Gtk.main(); sys.exit()
box = Gtk.Box(orientation=1, spacing=8); w.add(box)
def add(x, grow=False): box.pack_start(x, grow, grow, 0); return x
b = add(Gtk.Button(label="Ping")); b.connect("clicked", lambda *_: print("clicked", file=log))
d = add(Gtk.Button(label="Disabled")); d.set_sensitive(False)
b.connect("button-press-event", lambda x, e: print("button %d" % e.button, file=log))
b.connect("button-press-event", lambda x, e: print("press ctrl=%d shift=%d" % (bool(e.state & 4), bool(e.state & 1)), file=log))
acc = Gtk.AccelGroup(); w.add_accel_group(acc)
bar = add(Gtk.MenuBar()); top = Gtk.MenuItem(label="Tools"); bar.append(top); menu = Gtk.Menu(); top.set_submenu(menu)
item = Gtk.MenuItem(label="Export report"); menu.append(item)
item.add_accelerator("activate", acc, ord("e"), 4, Gtk.AccelFlags.VISIBLE)
def named(x, name): x.get_accessible().set_name(name); return x
pw = add(named(Gtk.Entry(), "Secret")); pw.set_visibility(False); pw.connect("changed", lambda x: print("secret", file=log))
f = add(named(Gtk.Entry(), "Field")); f.connect("changed", lambda x: print("field", x.get_text(), file=log))
ro = add(named(Gtk.Entry(), "Locked")); ro.set_text("fixed"); ro.set_editable(False)
sl = add(named(Gtk.Scale.new_with_range(0, 0, 100, 1), "Level")); sl.connect("value-changed", lambda x: print("level", int(x.get_value()), file=log))
row = Gtk.Box(spacing=8); cl = Gtk.Label(label="City"); ce = Gtk.Entry(); cl.set_mnemonic_widget(ce)
row.pack_start(cl, False, False, 0); row.pack_start(ce, True, True, 0); add(row)
status = Gtk.Label(label="idle")
def load(*_):
    status.set_text("loading now")
    GLib.timeout_add(1500, lambda: status.set_text("all finished") and False)
lb = add(Gtk.Button(label="Load")); lb.connect("clicked", load); add(status)
view = Gtk.TextView(); sc = Gtk.ScrolledWindow(); sc.add(view); add(sc, True)
buf = view.get_buffer()
def dump(*_):
    print("text", repr(buf.get_text(buf.get_start_iter(), buf.get_end_iter(), True)), file=log)
buf.connect("changed", dump)
if "--long" in sys.argv: buf.set_text("L" * 500)
if "--above" in sys.argv: w.set_keep_above(True)
w.connect("destroy", Gtk.main_quit); w.show_all(); view.grab_focus()
if "--dialog" in sys.argv:
    dlg = Gtk.Dialog(title=sys.argv[1] + "-dialog", transient_for=w, modal=True)
    dlg.add_button("Later", 1); dlg.connect("response", lambda d, _: d.destroy()); dlg.show_all()
Gtk.main()

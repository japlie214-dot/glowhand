"""A form with boxes that are not ours to write in, and with lists; it logs what it receives: choices.py gtk3|gtk4 LOGFILE"""
import sys, gi
four = sys.argv[1] == "gtk4"; log = open(sys.argv[2], "w", buffering=1)
gi.require_version("Gtk", "4.0" if four else "3.0"); from gi.repository import Gtk, GLib
def say(*a): print(*a, file=log)
w = Gtk.Window(title="choices-" + sys.argv[1]); w.set_default_size(520, 420)
g = Gtk.Grid(row_spacing=12, column_spacing=12); w.set_child(g) if four else w.add(g)
def row(i, name, x):
    l = Gtk.Label(label=name, xalign=0); l.set_mnemonic_widget(x); g.attach(l, 0, i, 1, 1); g.attach(x, 1, i, 1, 1); return x
name = row(0, "Name", Gtk.Entry()); name.connect("changed", lambda e: say("name", e.get_text()))
if four: p = Gtk.PasswordEntry()
else: p = Gtk.Entry(); p.set_visibility(False)
row(1, "Pass", p).connect("changed", lambda e: say("pass", len(e.get_text())))
row(2, "Card number", Gtk.Entry()).connect("changed", lambda e: say("card", e.get_text()))
v = Gtk.Entry(); v.set_visibility(False); row(6, "Vault", v).connect("changed", lambda e: say("vault", e.get_text()))   # no role and no name tells
def items(names):
    c = Gtk.ComboBoxText(); [c.append_text(n) for n in names]; c.set_active(0); return c
row(3, "Plan", items(["Basic", "Pro", "Team"])).connect("changed", lambda c: say("plan", c.get_active_text()))
if four: d = Gtk.DropDown.new_from_strings(["Red", "Blue"]); d.connect("notify::selected", lambda c, _: say("colour", c.get_selected_item().get_string()))
else: d = items(["Red", "Blue"]); d.connect("changed", lambda c: say("colour", c.get_active_text()))
row(4, "Colour", d)
b = Gtk.Button(label="Enterprise"); b.connect("clicked", lambda _: say("button")); g.attach(b, 0, 5, 2, 1)
if four: loop = GLib.MainLoop(); w.connect("close-request", lambda *_: (say("closed"), loop.quit())); w.present(); loop.run()
else:
    w.connect("key-press-event", lambda _, e: e.keyval == 0xff1b and (say("escape"), w.destroy())); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

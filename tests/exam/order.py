#!/usr/bin/python3
"""An order form with every common kind of field, for the exam. usage: order.py LOG"""
import sys, gi
gi.require_version("Gtk", "3.0"); from gi.repository import Gtk
log = open(sys.argv[1], "w", buffering=1)
w = Gtk.Window(title="Order"); w.set_default_size(460, 420); w.connect("destroy", Gtk.main_quit)
g = Gtk.Grid(row_spacing=10, column_spacing=12, margin=16); w.add(g)
def row(i, text, field):
    l = Gtk.Label(label=text, xalign=0); l.set_mnemonic_widget(field); g.attach(l, 0, i, 1, 1); field.set_hexpand(True); g.attach(field, 1, i, 1, 1); return field
name = row(0, "Name:", Gtk.Entry())
size = row(1, "Size:", Gtk.ComboBoxText()); [size.append_text(t) for t in ("Small", "Medium", "Large")]; size.set_active(0)
count = row(2, "Pieces:", Gtk.SpinButton.new_with_range(1, 20, 1))
colour = row(3, "Colour:", Gtk.ComboBoxText()); [colour.append_text(t) for t in ("Red", "Green", "Blue")]; colour.set_active(0)
wrap = Gtk.CheckButton(label="Gift wrapping"); g.attach(wrap, 1, 4, 1, 1)
box = Gtk.Box(spacing=12); slow = Gtk.RadioButton(label="Standard"); fast = Gtk.RadioButton(label="Express", group=slow); box.add(slow); box.add(fast); g.attach(Gtk.Label(label="Delivery:", xalign=0), 0, 5, 1, 1); g.attach(box, 1, 5, 1, 1)
note = row(6, "Note:", Gtk.Entry())
b = Gtk.Button(label="Place order"); g.attach(b, 1, 7, 1, 1)
b.connect("clicked", lambda *_: print("|".join([name.get_text(), size.get_active_text(), str(count.get_value_as_int()), colour.get_active_text(), "wrap" if wrap.get_active() else "-", "Express" if fast.get_active() else "Standard", note.get_text()]), file=log))
w.show_all(); Gtk.main()

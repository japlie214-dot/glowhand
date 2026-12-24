#!/usr/bin/python3
"""Puts a text on the clipboard whenever ctrl+c is pressed, marked the way password managers do. usage: unseen.py"""
import gi
gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, Gdk
w = Gtk.Window(title="Vault"); w.set_default_size(300, 200); w.connect("destroy", Gtk.main_quit)
def key(_, e):
    if e.keyval == Gdk.KEY_c and e.state & Gdk.ModifierType.CONTROL_MASK:
        Gtk.selection_owner_set(w, Gdk.SELECTION_CLIPBOARD, e.time)
for i, t in enumerate(("UTF8_STRING", "x-kde-passwordManagerHint")): Gtk.selection_add_target(w, Gdk.SELECTION_CLIPBOARD, Gdk.atom_intern(t, False), i)
w.connect("selection-get", lambda _, d, i, t: d.set(d.get_target(), 8, b"hunter2" if i == 0 else b"secret"))
w.connect("key-press-event", key); w.show_all(); Gtk.main()

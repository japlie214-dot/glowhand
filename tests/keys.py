#!/usr/bin/python3
"""Buttons called by digits and a field for a card number, which log what they get. usage: keys.py TITLE LOG"""
import sys, gi
gi.require_version("Gtk", "3.0"); from gi.repository import Gtk
log = open(sys.argv[2], "w", buffering=1)
w = Gtk.Window(title=sys.argv[1]); w.set_default_size(420, 220); w.connect("destroy", Gtk.main_quit)
b = Gtk.Box(orientation=1, spacing=8, margin=12); w.add(b); r = Gtk.Box(spacing=8); b.add(r)
for t in "9", "7", "2":
    k = Gtk.Button(label=t); k.connect("clicked", lambda k: print("key", k.get_label(), file=log)); r.add(k)
e = Gtk.Entry(); e.get_accessible().set_name("Card number"); e.connect("changed", lambda e: print("card", len(e.get_text()), file=log)); b.add(e)
w.show_all(); Gtk.main()

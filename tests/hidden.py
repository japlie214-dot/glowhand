#!/usr/bin/python3
"""Controls that are there and cannot be seen: in closed menus, in a menu in a menu, on another tab. hidden.py gtk3|qt|late
`late`: a window that has nothing with the focus for a moment after it comes to the front, and then a box for a card number."""
import sys
kit = sys.argv[1]
if kit == "qt":
    try: from PyQt5 import QtWidgets as Q, QtGui
    except ImportError: sys.exit(3)
    app = Q.QApplication(sys.argv); w = Q.QMainWindow(); w.setWindowTitle("hidden-qt"); w.resize(700, 400)
    said = Q.QLabel("nothing yet"); tabs = Q.QTabWidget()
    def press(t): return lambda *_: said.setText("pressed " + t)
    m = w.menuBar().addMenu("Garden"); m.addAction("Water the beans...", press("beans")); sub = m.addMenu("Tools"); sub.addAction("Rake", press("rake"))
    first = Q.QWidget(); l = Q.QVBoxLayout(first); l.addWidget(said); b = Q.QPushButton("Front"); b.clicked.connect(press("front")); l.addWidget(b)
    second = Q.QPushButton("Behind"); second.clicked.connect(press("behind"))
    tabs.addTab(first, "One"); tabs.addTab(second, "Two"); w.setCentralWidget(tabs); w.show(); sys.exit(app.exec_())
import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, GLib
w = Gtk.Window(title="hidden-" + kit, default_width=700, default_height=400); w.connect("destroy", Gtk.main_quit)
box = Gtk.VBox(spacing=8); w.add(box); said = Gtk.Label(label="nothing yet")
def press(_, t): said.set_text("pressed " + t)
if kit == "late":
    card = Gtk.Entry(); card.get_accessible().set_name("Card number"); box.add(card); box.add(said); wait = int(sys.argv[2])
    def front(*_): w.set_focus(None); GLib.timeout_add(wait, lambda: (w.set_focus(card), False)[1]); return False
    w.connect("focus-in-event", front); card.connect("changed", lambda e: said.set_text("written: " + e.get_text()))
else:
    def item(menu, name, does=None, sub=None):
        i = Gtk.MenuItem(label=name); menu.append(i)
        if sub: i.set_submenu(sub)
        elif does: i.connect("activate", press, does)
    bar, garden, tools = Gtk.MenuBar(), Gtk.Menu(), Gtk.Menu()
    item(bar, "Garden", sub=garden); item(garden, "Water the beans...", "beans"); item(garden, "Tools", sub=tools); item(tools, "Rake", "rake")
    tabs = Gtk.Notebook(); front = Gtk.Button(label="Front"); front.connect("clicked", press, "front")
    behind = Gtk.Button(label="Behind"); behind.connect("clicked", press, "behind")
    tabs.append_page(front, Gtk.Label(label="One")); tabs.append_page(behind, Gtk.Label(label="Two"))
    for c in (bar, tabs, said): box.add(c)
w.show_all(); Gtk.main()

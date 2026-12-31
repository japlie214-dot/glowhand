"""A field, a menu, and a box to search in that opens over the window, in GTK 4. Used by tests/open_menu.sh."""
import gi; gi.require_version("Gtk", "4.0")
from gi.repository import Gio, Gtk
def up(a):
    w = Gtk.ApplicationWindow(application=a, title="four", default_width=500, default_height=300); b = Gtk.Box(orientation=1); e = Gtk.Entry(); b.append(e)
    m = Gio.Menu(); m.append("Save", "app.save"); m.append("Alter", "app.alter"); b.append(Gtk.MenuButton(label="Tools", menu_model=m))
    for n in "save", "alter": s = Gio.SimpleAction.new(n, None); a.add_action(s)
    p = Gtk.Popover(); p.set_child(Gtk.SearchEntry()); b.append(Gtk.MenuButton(label="Find", popover=p)); w.set_child(b); w.present(); e.grab_focus()
a = Gtk.Application(); a.connect("activate", up); a.run()

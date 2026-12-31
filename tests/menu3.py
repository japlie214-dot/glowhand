"""A field and a menu, in GTK 3. What is chosen is written to the file `said`. Used by tests/open_menu.sh."""
import gi; gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
open("said", "w").close()
w = Gtk.Window(title="three"); b = Gtk.Box(orientation=1); bar = Gtk.MenuBar(); top = Gtk.MenuItem(label="Tools"); m = Gtk.Menu(); top.set_submenu(m); bar.append(top)
for n in "_Save", "_Alter", "_Void": i = Gtk.MenuItem.new_with_mnemonic(n); i.connect("activate", lambda i: open("said", "a").write("chosen " + i.get_label() + "\n")); m.append(i)
e = Gtk.Entry(); b.add(bar); b.add(e); w.add(b); w.set_default_size(500, 300); w.connect("destroy", Gtk.main_quit); w.show_all(); e.grab_focus(); Gtk.main()

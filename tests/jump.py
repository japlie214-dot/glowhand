# Fields between which the text cursor moves by itself. usage: jump.py    USR1: to "Second"; USR2: to "Password"
import signal, gi; gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, GLib
w = Gtk.Window(title="jump", default_width=600); box = Gtk.Box(orientation=1, spacing=12, margin=20); w.add(box); f = {}
for n in ("First", "Second", "Password", "Day", "Month", "Year", "Town", "Hasty"):
    e = Gtk.Entry(); e.get_accessible().set_name(n); e.set_visibility(n != "Password"); box.pack_start(e, False, False, 0); f[n] = e
f["Day"].connect("changed", lambda e: len(e.get_text()) == 2 and f["Month"].grab_focus()); f["Month"].connect("changed", lambda e: len(e.get_text()) == 2 and f["Year"].grab_focus())
f["Hasty"].connect("changed", lambda e: len(e.get_text()) == 2 and f["Second"].grab_focus())
m = Gtk.ListStore(str); [m.append([t]) for t in ("Northern harbour town", "Northern hill town")]; c = Gtk.EntryCompletion(model=m, text_column=0, inline_completion=False); f["Town"].set_completion(c)
b = Gtk.Button(label="Press me"); b.connect("clicked", lambda b: open("jump.log", "a").write("pressed\n")); box.pack_start(b, False, False, 0)
GLib.unix_signal_add(0, signal.SIGUSR1, lambda: (f["Second"].grab_focus(), True)[1]); GLib.unix_signal_add(0, signal.SIGUSR2, lambda: (f["Password"].grab_focus(), True)[1]); GLib.unix_signal_add(0, signal.SIGHUP, lambda: (b.grab_focus(), True)[1])
w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

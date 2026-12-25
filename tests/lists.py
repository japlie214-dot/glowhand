"""A form with a list to choose from and a field that is locked. lists.py KIT LOG      KIT: gtk3, gtk4 or tk"""
import sys
kit, log = sys.argv[1], open(sys.argv[2], "w", buffering=1)
if kit == "tk":
    import tkinter as tk
    r = tk.Tk(); r.title("lists-tk"); r.geometry("760x560+200+200"); f = ("DejaVu Sans", 16)
    for i, (name, how) in enumerate([("Ticket number", {"state": "readonly"}), ("Login word", {"show": "*"}), ("Home town", {})]):
        tk.Label(r, text=name, font=f).grid(row=i, column=0, padx=20, pady=25); e = tk.Entry(r, font=f, width=24, **how); e.grid(row=i, column=1)
        e.bind("<KeyRelease>", lambda ev, n=name: print(n, ev.widget.get(), file=log))
    tk.Label(r, text="Remarks", font=f).grid(row=3, column=0, padx=20); t = tk.Text(r, font=f, width=24, height=3); t.insert("1.0", "old line\nand more"); t.grid(row=3, column=1)
    t.bind("<KeyRelease>", lambda ev: print("Remarks", repr(t.get("1.0", "end-1c")), file=log))
    r.mainloop(); sys.exit()
import gi
gi.require_version("Gtk", "4.0" if kit == "gtk4" else "3.0")
from gi.repository import Gtk, Gio
def start(app):
    w = Gtk.ApplicationWindow(application=app, title=f"lists-{kit}"); w.set_default_size(500, 260)
    g = Gtk.Grid(row_spacing=12, column_spacing=12)
    plans = ["Basic", "Pro", "Team"]
    if kit == "gtk4":
        c = Gtk.DropDown.new_from_strings(plans); c.connect("notify::selected", lambda c, _: print("plan", plans[c.get_selected()], file=log))
    else:
        c = Gtk.ComboBoxText(); [c.append_text(p) for p in plans]; c.connect("changed", lambda c: print("plan", c.get_active_text(), file=log))
    name = Gtk.Entry(); name.connect("changed", lambda e: print("name", e.get_text(), file=log))
    for i, (t, x) in enumerate([("Name", name), ("Plan", c)]):
        l = Gtk.Label(label=t); l.set_mnemonic_widget(x); g.attach(l, 0, i, 1, 1); g.attach(x, 1, i, 1, 1)
    if kit == "gtk4": w.set_child(g); w.present()
    else: w.add(g); w.show_all()
a = Gtk.Application(flags=Gio.ApplicationFlags.NON_UNIQUE); a.connect("activate", start); a.run([])

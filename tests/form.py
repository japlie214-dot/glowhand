#!/usr/bin/python3
"""One small form, the same in several toolkits, that logs what it really receives.
usage: form.py TOOLKIT TITLE LOGFILE [--dark] [--font N]      TOOLKIT: gtk3, gtk4 or tk
A button "Save draft", a field "Name", a check box "Subscribe", and a status line that says what happened."""
import sys
kit, title, logfile = sys.argv[1:4]
dark = "--dark" in sys.argv
font = int(sys.argv[sys.argv.index("--font") + 1]) if "--font" in sys.argv else 0
log = open(logfile, "w", buffering=1)
def say(*a): print(*a, file=log)

if kit == "tk":
    import tkinter as tk
    root = tk.Tk(); root.title(title); root.geometry("520x360")
    bg, fg = ("#1e1e1e", "#e8e8e8") if dark else ("#f4f4f4", "#101010")
    size = font or 14
    root.configure(bg=bg); opts = dict(bg=bg, fg=fg, font=("DejaVu Sans", size))
    status = tk.StringVar(value="Nothing saved yet")
    def save(): status.set("Saved " + name.get()); say("save", name.get())
    tk.Button(root, text="Save draft", command=save, activebackground=bg, highlightbackground=bg, **opts).pack(pady=10)
    tk.Label(root, text="Name", **opts).pack()
    name = tk.Entry(root, insertbackground=fg, **opts); name.pack(pady=6)
    name.bind("<KeyRelease>", lambda e: say("name", name.get()))
    sub = tk.IntVar()
    tk.Checkbutton(root, text="Subscribe", variable=sub, command=lambda: say("subscribe", sub.get()), selectcolor=bg, activebackground=bg, **opts).pack(pady=6)
    tk.Label(root, textvariable=status, **opts).pack(pady=10)
    name.focus_set()
    root.mainloop(); sys.exit()

import gi
gi.require_version("Gtk", "4.0" if kit == "gtk4" else "3.0")
from gi.repository import Gtk
if dark: Gtk.Settings.get_default().set_property("gtk-application-prefer-dark-theme", True)
if font: Gtk.Settings.get_default().set_property("gtk-font-name", "Sans %d" % font)
four = kit == "gtk4"
w = Gtk.Window(title=title); w.set_default_size(520, 360)
box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
for side in ("top", "bottom", "start", "end"): getattr(box, "set_margin_" + side)(16)
add = box.append if four else (lambda x: box.pack_start(x, False, False, 0))
save = Gtk.Button(label="Save draft"); add(save)
add(Gtk.Label(label="Name"))
name = Gtk.Entry(); add(name)
sub = Gtk.CheckButton(label="Subscribe"); add(sub)
status = Gtk.Label(label="Nothing saved yet"); add(status)
name.connect("changed", lambda e: say("name", e.get_text()))
sub.connect("toggled", lambda c: say("subscribe", int(c.get_active())))
def saved(*_): status.set_text("Saved " + name.get_text()); say("save", name.get_text())
save.connect("clicked", saved)
if four:
    w.set_child(box); w.connect("close-request", lambda *_: sys.exit()); w.present(); name.grab_focus()
    from gi.repository import GLib
    loop = GLib.MainLoop(); loop.run()
else:
    w.add(box); w.connect("destroy", Gtk.main_quit); w.show_all(); name.grab_focus(); Gtk.main()

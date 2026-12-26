# A prompt that opens by itself and seizes the keyboard and the mouse, as those for passwords do. It writes down what it gets.
# usage: prompt.py gtk|tk SECONDS LOG     It closes after 6 s.
import sys
kind, wait, log = sys.argv[1], float(sys.argv[2]), sys.argv[3]
open(log, "w").close()
def got(ch): open(log, "a").write(ch)
if kind == "gtk":
    import gi; gi.require_version("Gtk", "3.0")
    from gi.repository import Gtk, Gdk, GLib
    def show():
        w = Gtk.Window(title="Password needed"); w.set_default_size(420, 130); w.set_keep_above(True); w.set_focus_on_map(False); w.set_accept_focus(False)
        e = Gtk.Entry(visibility=False); w.add(e); w.connect("key-press-event", lambda _, ev: got(ev.string))
        def seize():
            Gdk.Display.get_default().get_default_seat().grab(w.get_window(), Gdk.SeatCapabilities.ALL, False, None, None, None); open(log + ".open", "w").close(); return False
        w.show_all(); GLib.timeout_add(60, seize); GLib.timeout_add(6000, Gtk.main_quit); return False
    GLib.timeout_add(int(wait * 1000), show); Gtk.main()
else:
    import tkinter as tk
    r = tk.Tk(); r.withdraw()
    def show():
        w = tk.Toplevel(r); w.title("Question"); w.geometry("400x120+60+60"); w.attributes("-topmost", True); w.bind("<Key>", lambda e: got(e.char))
        def seize():
            try: w.grab_set_global(); open(log + ".open", "w").close()
            except tk.TclError: w.after(30, seize)
        w.after(60, seize); w.after(6000, r.destroy)
    r.after(int(wait * 1000), show); r.mainloop()

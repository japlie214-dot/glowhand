"""A window whose names, texts and lists are longer than anything glowhand shows at once: long.py gtk3|gtk4."""
import sys, gi
kit = sys.argv[1]; four = kit == "gtk4"
gi.require_version("Gtk", "4.0" if four else "3.0")
from gi.repository import Gtk, GLib
long = "Report about the ducks of the northern lakes and what they eat in the winter months, as counted by the people who live there, "
def build(w):
    w.set_title("long-" + kit); w.set_default_size(1100, 800)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6); (w.set_child if four else w.add)(box)
    add = box.append if four else (lambda x: box.pack_start(x, False, False, 0))
    said = Gtk.Label(label="nothing pressed")
    for end in ("first part", "second part"):
        b = Gtk.Button(label=long + end); b.connect("clicked", lambda b, e=end: said.set_text("pressed " + e)); add(b)
    add(said)
    # names that begin like others that are not there: "Preferences…" is an ordinary name for a button
    b = Gtk.Button(label="Preferences for birds"); b.connect("clicked", lambda *_: said.set_text("pressed preferences")); add(b)
    m = Gtk.Label(label="Favourite lake", xalign=0); add(m); me = Gtk.Entry(); m.set_mnemonic_widget(me); add(me); me.connect("changed", lambda *_: said.set_text("wrote lake"))
    l = Gtk.Label(label="Story", xalign=0); add(l)
    t = Gtk.TextView(wrap_mode=Gtk.WrapMode.WORD); l.set_mnemonic_widget(t)
    t.get_buffer().set_text("A line that says little. " * 40 + "Here stands the heron.\n")
    sc = Gtk.ScrolledWindow(); sc.set_size_request(-1, 160); (sc.set_child if four else sc.add)(t); add(sc)
    def later():
        b = t.get_buffer(); b.insert(b.get_end_iter(), "All is finished now."); return False
    go = Gtk.Button(label="Work"); go.connect("clicked", lambda *_: GLib.timeout_add(1500, later) and None); add(go)
    h = Gtk.Label(label="Password hints", xalign=0); add(h); ht = Gtk.TextView(); h.set_mnemonic_widget(ht); add(ht)
    told = Gtk.Label(label=long + "and then the otter came.", wrap=True, xalign=0); told.set_max_width_chars(80); add(told)
    n = Gtk.Label(label="Note", xalign=0); add(n); e = Gtk.Entry(); n.set_mnemonic_widget(e); add(e)
    grid = Gtk.Grid(column_spacing=4)
    for i in range(28):
        x = Gtk.Entry(); x.set_width_chars(3); x.set_max_width_chars(3)
        g = Gtk.Label(label=f"P{i}"); g.set_mnemonic_widget(x); grid.attach(g, i % 14, i // 14 * 2, 1, 1); grid.attach(x, i % 14, i // 14 * 2 + 1, 1, 1)
    add(grid)
    return w
if four:
    app = Gtk.Application(); app.connect("activate", lambda a: build(Gtk.ApplicationWindow(application=a)).present()); app.run([])
else: w = build(Gtk.Window()); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

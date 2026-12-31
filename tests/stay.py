"""What a job leaves behind for the person: fields, a secret one, a switch, and a list from which things can be taken. stay.py 3|4 [FILE that the title names]"""
import gi, sys
v = sys.argv[1]; gi.require_version("Gtk", v + ".0"); from gi.repository import Gtk
def build(w):
    b = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10); put = b.append if v == "4" else lambda c: b.pack_start(c, False, False, 0)
    def field(name, text, hidden=False):
        l = Gtk.Label(label=name); e = Gtk.Entry(); e.set_text(text); e.set_visibility(not hidden); l.set_mnemonic_widget(e); e.set_size_request(700, -1); put(l); put(e)
        if v == "3": e.get_accessible().set_name(name)
        else: e.update_property([Gtk.AccessibleProperty.LABEL], [name])
    field("Title", "Bees in the city"); field("Password", "zebra", True)
    put(Gtk.CheckButton(label="With pictures"))
    for t in "Hives", "Honey", "Winter":
        r = Gtk.Box(spacing=20); n, x = Gtk.Label(label=f"Page about {t}"), Gtk.Button(label=f"Remove {t}"); x.connect("clicked", lambda _, r=r: b.remove(r))
        for c in (n, x): r.append(c) if v == "4" else r.pack_start(c, False, False, 0)
        put(r)
    w.set_default_size(900, 700); w.set_child(b) if v == "4" else w.add(b)
if v == "4": a = Gtk.Application(); a.connect("activate", lambda a: (w := Gtk.ApplicationWindow(application=a, title="stay four"), build(w), w.present())); a.run()
else: w = Gtk.Window(title=sys.argv[2] if sys.argv[2:] else "stay three"); build(w); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

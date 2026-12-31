# A line, a text of several lines and one that is only to be read, in GTK 3 or 4: twokits.py 3|4. What they hold is in kit.json, with how many letters came in.
import gi, sys, json
v = sys.argv[1]; gi.require_version("Gtk", v + ".0"); from gi.repository import Gtk, Gdk, GLib
n = {"keys": 0, "cleared": 0}; L = "The quik brown fox jumps over the lasy dog"; T = "Dear Rosa,\nsee you on Monday at ten.\nOn Monday we meet, on Friday we rest.\nBees"
def build(w):
    b = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12); e = Gtk.Entry(); e.set_text(L); t = Gtk.TextView(); t.get_buffer().set_text(T); t.set_size_request(700, 260)
    l = Gtk.Label(label="Only to read: honey and wax"); l.set_selectable(True)
    def tell(*_):
        q = t.get_buffer(); text = q.get_text(*q.get_bounds(), True)
        if not text or not e.get_text(): n["cleared"] = 1
        json.dump({"line": e.get_text(), "text": text, **n}, open("kit.new", "w")); import os; os.rename("kit.new", "kit.json"); return True
    def key(letter): n["keys"] += letter >= 32 and letter != 127; return False
    if v == "3":
        e.get_accessible().set_name("Line"); t.get_accessible().set_name("Text"); [b.add(x) for x in (e, t, l)]; w.add(b); w.show_all()
        for x in (e, t): x.connect("key-press-event", lambda _w, k: key(0 if k.state & Gdk.ModifierType.CONTROL_MASK else Gdk.keyval_to_unicode(k.keyval)))
    else:
        for x, name in ((e, "Line"), (t, "Text")):
            x.update_property([Gtk.AccessibleProperty.LABEL], [name]); c = Gtk.EventControllerKey(); c.set_propagation_phase(Gtk.PropagationPhase.CAPTURE)
            c.connect("key-pressed", lambda _c, k, _k, s: key(0 if s & Gdk.ModifierType.CONTROL_MASK else Gdk.keyval_to_unicode(k))); x.add_controller(c)
        [b.append(x) for x in (e, t, l)]; w.set_child(b); w.present()
    e.connect("changed", tell); t.get_buffer().connect("changed", tell); GLib.timeout_add(100, tell); tell()
if v == "3": w = Gtk.Window(title="kit3"); w.set_default_size(800, 420); w.connect("destroy", Gtk.main_quit); build(w); Gtk.main()
else: a = Gtk.Application(application_id="org.example.kit4"); a.connect("activate", lambda a: build(Gtk.ApplicationWindow(application=a, title="kit4", default_width=800, default_height=420))); a.run()

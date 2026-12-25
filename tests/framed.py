"""A window with one of every kind of control, each far from the next, so that most are out of sight: framed.py gtk3|gtk4"""
import sys, gi
kit = sys.argv[1]; four = kit == "gtk4"
gi.require_version("Gtk", "4.0" if four else "3.0"); from gi.repository import Gtk, GLib
def build(w):
    w.set_title("framed-" + kit); w.set_default_size(640, 420)
    sc = Gtk.ScrolledWindow(); box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=170)
    (w.set_child if four else w.add)(sc); (sc.set_child if four else sc.add)(box)
    def add(x):
        x.set_halign(Gtk.Align.START); x.set_margin_start(40)
        box.append(x) if four else box.pack_start(x, False, False, 0)
    def named(x, name):
        if four: x.update_property([Gtk.AccessibleProperty.LABEL], [name])
        else: x.get_accessible().set_name(name)
        add(x)
    add(Gtk.Button(label="Push")); add(Gtk.CheckButton(label="Tick")); add(Gtk.ToggleButton(label="Stay"))
    if four: a, b = Gtk.CheckButton(label="One"), Gtk.CheckButton(label="Two"); b.set_group(a)
    else: a = Gtk.RadioButton.new_with_label(None, "One"); b = Gtk.RadioButton.new_with_label_from_widget(a, "Two")
    add(a); add(b); named(Gtk.Switch(), "Turn"); add(Gtk.LinkButton(uri="about:blank", label="Link"))
    s = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 100, 1); s.set_size_request(260, -1); named(s, "Slide")
    named(Gtk.SpinButton.new_with_range(0, 9, 1), "Count")
    if four: c = Gtk.DropDown.new_from_strings(["Red", "Blue"])
    else: c = Gtk.ComboBoxText(); c.append_text("Red"); c.append_text("Blue"); c.set_active(0)
    if four: l = Gtk.Label(label="Colour"); l.set_mnemonic_widget(c); add(l); add(c)
    else: named(c, "Colour")
    named(Gtk.Button.new_from_icon_name("list-add") if four else Gtk.Button.new_from_icon_name("list-add", 4), "Plus")
    e = Gtk.Entry(); named(e, "Name"); add(Gtk.Expander(label="More")); add(Gtk.Button(label="Last"))
    return w
if four: app = Gtk.Application(); app.connect("activate", lambda x: build(Gtk.ApplicationWindow(application=x)).present()); app.run([])
else: w = build(Gtk.Window()); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()

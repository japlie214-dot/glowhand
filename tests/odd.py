#!/usr/bin/python3
"""A window with what is awkward to record: submenus, a slider, a secret, painted words. usage: odd.py LOGFILE"""
import sys, gi
gi.require_version("Gtk","3.0"); from gi.repository import Gtk, Gdk
log=open(sys.argv[1],"a",buffering=1); say=lambda *a: print(*a,file=log)
w=Gtk.Window(title="Odd box"); w.set_default_size(600,640); b=Gtk.Box(orientation=1,spacing=10); w.add(b)
def add(x): b.pack_start(x,False,False,0); return x
bar=add(Gtk.MenuBar()); v=Gtk.MenuItem(label="View"); bar.append(v); m=Gtk.Menu(); v.set_submenu(m); s=Gtk.MenuItem(label="Style"); m.append(s); sm=Gtk.Menu(); s.set_submenu(sm)
for n in ("Plain","Fancy"): i=Gtk.MenuItem(label=n); sm.append(i); i.connect("activate",lambda i:say("style",i.get_label()))
c=add(Gtk.CheckButton(label="Keep a copy")); c.connect("toggled",lambda c:say("copy",c.get_active()))
sl=Gtk.Scale.new_with_range(0,0,100,1); sl.get_accessible().set_name("Level"); add(sl); sl.connect("value-changed",lambda s:say("level",int(s.get_value())))
cb=Gtk.ComboBoxText(); [cb.append_text(t) for t in ("Small","Medium","Large")]; cb.set_active(0); add(cb); cb.connect("changed",lambda c:say("size",c.get_active_text()))
p=Gtk.Entry(); p.set_visibility(False); p.get_accessible().set_name("Password"); add(p); p.connect("changed",lambda e:say("pw",len(e.get_text())))
e=Gtk.Entry(); e.get_accessible().set_name("City"); add(e); e.connect("changed",lambda e:say("city",e.get_text()))
d=Gtk.DrawingArea(); d.set_size_request(580,160); d.add_events(Gdk.EventMask.BUTTON_PRESS_MASK|Gdk.EventMask.BUTTON_RELEASE_MASK)
def draw(a,cr):
    cr.set_source_rgb(1,1,1); cr.paint(); cr.set_source_rgb(0,0,0); cr.set_font_size(26); cr.move_to(40,60); cr.show_text("Bake bread"); cr.move_to(320,60); cr.show_text("Water plants")
d.connect("draw",draw); P=[0,0]
def dn(a,ev): P[:]=[ev.x,ev.y]; say("canvas","left" if ev.x<290 else "right",ev.button)
def up(a,ev):
    if abs(ev.x-P[0])>20: say("dragged",int(ev.x-P[0]),int(ev.y-P[1]))
d.connect("button-press-event",dn); d.connect("button-release-event",up); add(d)
def dele(*_): say("deleted")
x=add(Gtk.Button(label="Delete all")); x.connect("clicked",dele)
t=add(Gtk.Label(label="x")); w.connect("destroy",Gtk.main_quit); w.show_all(); Gtk.main()

#!/bin/bash
# A list to choose from in an app that is slow, as on a busy computer: the choice is made all the same. tests/virtual.sh tests/slowlist.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
cat > slow.py <<'P'
import sys, time, gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, Gdk, GLib
late = float(sys.argv[1]); w = Gtk.Window(title="slow list"); b = Gtk.Box(orientation=1, spacing=12, border_width=30); w.add(b); b.add(Gtk.Label(label="Order"))
c = Gtk.ComboBoxText(); [c.append_text(t) for t in ("Red", "Green", "Blue")]; c.get_accessible().set_name("Colour"); b.add(c); e = Gtk.Entry(); e.get_accessible().set_name("Name"); b.add(e)
if sys.argv[2] == "stuck": c.connect("notify::popup-shown", lambda *a: time.sleep(late) if c.get_property("popup-shown") else None)
# it answers all the time, and the list comes when it has been fetched
if sys.argv[2] == "fetches":
    def fetch(x, e):
        if e.type == Gdk.EventType.BUTTON_PRESS and not c.get_property("popup-shown"): GLib.timeout_add(int(late * 1000), lambda: (c.popup(), False)[1])
        return True
    over = Gtk.Overlay(); b.remove(c); over.add(c); lid = Gtk.EventBox(visible_window=False, above_child=True); over.add_overlay(lid); lid.connect("button-press-event", fetch); b.add(over)
w.connect("destroy", Gtk.main_quit); w.show_all(); w.move(300, 200)
GLib.timeout_add(100, lambda: (open("colour.txt", "w").write(c.get_active_text() or ""), True)[1]); Gtk.main()
P
ms(){ date +%s%3N; }
for how in "0 stuck" "2 stuck" "0.8 fetches" "1.6 fetches" "2.6 fetches"; do late=${how% *}
  : > colour.txt; /usr/bin/python3 slow.py $how 2>/dev/null & p=$!; W=$($D find --title "slow list" --timeout 30); $D wait --id "$W" >/dev/null
  t=$(ms); out=$($D fill --id "$W" "Colour=Blue" 2>&1); t=$(($(ms) - t)); sleep 0.4; echo "$how: $t ms"
  ok "a list that comes after $how"                             '[ "$(cat colour.txt)" = Blue ] && [[ $out == *"FILLED 1"* ]] || { echo "$out"; cat colour.txt; false; }'
  [ $late != 0 ] || { t=$(ms); out=$($D fill --id "$W" "Colour=Pink" 2>&1); t=$(($(ms) - t)); echo "missing: $t ms"
    ok "a choice that is not there is said, with what is"         '[[ $out == *NO_SUCH_CHOICE* && $out == *"Red"*"Green"*"Blue"* ]] || { echo "$out"; false; }'; }
  kill $p; wait $p 2>/dev/null
done
echo "$pass passed, $fail failed"; [ $fail = 0 ]

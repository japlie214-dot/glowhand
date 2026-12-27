#!/bin/bash
# A menu that belongs to no window, as after a right click, is read by itself: not the controls that lie under it. So is one that opens out of it.
# tests/virtual.sh tests/menus.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
popups(){ $D windows | awk -F'\t' '/\(popup\)/{print $1}'; }
cat > menus.py <<'E2'
import gi; gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
w = Gtk.Window(title="menus app"); w.set_default_size(700, 500); b = Gtk.Box(orientation=1, spacing=6); w.add(b)
for i in range(9): b.pack_start(Gtk.Button(label=f"Under {i}"), True, True, 0)
def item(m, t, sub=None):
    i = Gtk.MenuItem(label=t); m.append(i)
    if sub: i.set_submenu(sub)
    else: i.connect("activate", lambda _: open("chosen", "a").write(t + "\n"))
s = Gtk.Menu(); item(s, "Red paint"); item(s, "Blue paint"); m = Gtk.Menu(); item(m, "Water it"); item(m, "Paint it", s); item(m, "Give it away"); m.show_all()
w.connect("button-press-event", lambda _w, e: e.button == 3 and (m.popup_at_pointer(e), True)[1]); b.foreach(lambda c: c.connect("button-press-event", lambda _w, e: e.button == 3 and (m.popup_at_pointer(e), True)[1]))
w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()
E2
$D begin >/dev/null; /usr/bin/python3 menus.py 2>/dev/null & p=$!; W=$($D find --title "menus app" --timeout 30); $D wait --id "$W" >/dev/null
$D click --id "$W" --at 200,60 --button right >/dev/null; sleep 0.5; m=$(popups | head -1); all=$($D tree --id "$m" --compact)
ok "a menu after a right click is read by its own items"      '[[ $all == *"\"Water it\""*"\"Paint it\""*"\"Give it away\""* ]] || { echo "$all"; false; }'
ok "what lies under it is not listed"                         '[[ $all != *Under* ]] && ! $D look --id "$m" | grep -q Under || { echo "$all"; $D look --id "$m"; false; }'
$D click --id "$m" --match "Paint it" >/dev/null; sleep 0.8; n=$(popups | grep -vx "$m" | head -1); more=$($D tree --id "$n" --compact)
ok "so is the one that opens out of it"                       '[[ $more == *"\"Blue paint\""* && $more != *Water* ]] || { popups; echo "$more"; false; }'
$D click --id "$n" --match "Blue paint" >/dev/null; sleep 0.5
ok "and an item in it is pressed by its name"                 '[ "$(cat chosen)" = "Blue paint" ] || { cat chosen; false; }'
kill $p
if command -v mousepad >/dev/null; then
  $D launch -- mousepad >/dev/null; W=$($D find --app mousepad --timeout 20); $D wait --id "$W" >/dev/null; $D type --id "$W" --text "one two" >/dev/null
  $D click --id "$W" --at 200,200 --button right >/dev/null; sleep 0.6; m=$(popups | head -1); all=$($D tree --id "$m" --compact)
  ok "Mousepad: the menu in its text has its own items"       '[[ $all == *Paste* && $all == *"Select"* ]] || { echo "$all"; false; }'
  $D key --id "$W" --keys escape >/dev/null; $D click --id "$W" --match File >/dev/null; sleep 0.5; m=$(popups | head -1)
  ok "Mousepad: a menu of its bar is read as before"          '$D tree --id "$m" --compact | grep -q "Open" || { $D tree --id "$m" --compact; false; }'
  $D key --id "$W" --keys escape >/dev/null
else echo "SKIP  Mousepad is not here"; fi
W=$($D windows | head -1 | cut -f1); $D click --id "$W" --at 5,5 --button abc > said 2>&1
ok "a button that is none is told by the names it has"        'grep -q BAD_BUTTON said && grep -q "left, middle, right" said || { cat said; false; }'
$D end >/dev/null; echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# A prompt that seizes the keyboard, as those for passwords do, gets nothing that was meant for another window. tests/virtual.sh tests/seized.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
long="the quick brown fox jumps over the lazy dog and runs on through the wide green field"
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
holds(){ $D tree --id "$W" --match First --full 2>/dev/null | grep -oE '="[^"]*"' | head -1 | tr -d '="'; }
prompt(){ rm -f got got.open; /usr/bin/python3 "$here/prompt.py" "$1" "$2" got 2>/dev/null & q=$!; }
open_(){ for _ in $(seq 80); do [ -e got.open ] && return; sleep 0.1; done; echo "the prompt did not open"; }
closed(){ wait $q 2>/dev/null; sleep 0.3; }
run(){ "$@" > out 2>&1; code=$?; out=$(cat out); }
/usr/bin/python3 "$here/jump.py" 2>/dev/null & p=$!; W=$($D find --title jump --timeout 30); $D wait --id "$W" >/dev/null; $D begin >/dev/null
clear_(){ $D click --id "$W" --match First >/dev/null; HAND_PACE=quick $D key --id "$W" --keys "ctrl+a delete" >/dev/null; }
for kind in gtk tk; do
  clear_; prompt $kind 0; open_
  run $D type --id "$W" --text "$long";      ok "$kind prompt: nothing is typed into it"          '[ $code = 1 ] && says KEYBOARD_TAKEN "Effect: nothing was sent" && [ ! -s got ] || { echo "it got: $(cat got)"; false; }'
  run $D key --id "$W" --keys "ctrl+a";      ok "$kind prompt: nor a key"                         '[ $code = 1 ] && says KEYBOARD_TAKEN && [ ! -s got ]'
  run $D click --id "$W" --match First;      ok "$kind prompt: nor a click"                       '[ $code = 1 ] && says KEYBOARD_TAKEN'
  run $D fill --id "$W" "First=Ann" "Second=Bee"; ok "$kind prompt: a form is really filled, or refused" '[ ! -s got ] && if [ $code = 0 ]; then says "FILLED 2" && [ "$(holds)" = Ann ]; else says KEYBOARD_TAKEN; fi || { echo "$out"; echo "it got: $(cat got), the field: $(holds)"; false; }'
  closed
  clear_; run $D type --id "$W" --text "after"; ok "$kind prompt closed: typing goes on"          '[ $code = 0 ] && says "verified" && [ "$(holds)" = after ] || { echo "$out"; false; }'
  clear_; prompt $kind 1; sleep 0.2; run $D type --id "$W" --text "$long$long"; a=$(holds)
  ok "$kind prompt opens on the way: typing stops" '[ $code = 1 ] && says _MIDSEND && [ "$(wc -c < got)" -le 1 ] && [[ $long$long == "$a"* ]] || { echo "it got: $(cat got)"; echo "the field: $a"; false; }'
  closed
done
# what seizes the keyboard for the window itself is no stranger
cat > menu.py <<'P'
import gi; gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
w = Gtk.Window(title="menus", default_width=400, default_height=200); box = Gtk.Box(orientation=1); w.add(box); bar = Gtk.MenuBar(); box.add(bar)
f = Gtk.MenuItem(label="_File", use_underline=True); bar.add(f); m = Gtk.Menu(); f.set_submenu(m)
for n in ("New", "Old"): i = Gtk.MenuItem(label=n); i.connect("activate", lambda i: open("chosen", "a").write(i.get_label() + "\n")); m.add(i)
w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()
P
/usr/bin/python3 menu.py 2>/dev/null & m=$!; M=$($D find --title menus --timeout 20); $D wait --id "$M" >/dev/null
run $D key --id "$M" --keys "alt+f down enter";  ok "its own menu takes keys"                      '[ $code = 0 ] && grep -qx "Old\|New" chosen'
cat > viewer.py <<'P'
# a remote desktop or a game: it holds the keyboard for itself for as long as it is in front
import tkinter as tk
r = tk.Tk(); r.title("viewer"); r.geometry("500x300+500+300"); e = tk.Entry(r); e.pack(); e.focus_set(); r.after(500, r.grab_set_global); r.after(20000, r.destroy)
e.bind("<Key>", lambda k: open("viewer.log", "a").write(k.char)); r.mainloop()
P
/usr/bin/python3 viewer.py & v=$!; V=$($D find --title viewer --timeout 20); sleep 1
run $D type --id "$V" --text "hello viewer";     ok "a window that holds the keyboard itself gets what is typed into it" '[ $code = 0 ] && [ "$(cat viewer.log)" = "hello viewer" ] || { echo "$out"; cat viewer.log; false; }'
kill $p $m $v 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

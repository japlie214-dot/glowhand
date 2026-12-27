#!/bin/bash
# glowhand's own signs are not taken for something the app did, also when the screen is painted late. tests/virtual.sh tests/ownsigns.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
cat > still.py <<'P'
import gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk
w = Gtk.Window(title="still one", default_width=1500, default_height=1000); w.add(Gtk.Label(label="Nothing happens here")); w.connect("destroy", Gtk.main_quit); w.show_all(); w.move(300, 200); Gtk.main()
P
/usr/bin/python3 still.py 2>/dev/null & p=$!; W=$($D find --title "still one" --timeout 30); $D wait --id "$W" >/dev/null; $D begin >/dev/null
wm=$(mine xfwm4 | head -1); [ -n "$wm" ] || { echo "no window manager found"; exit 1; }
trap 'kill -CONT $wm 2>/dev/null; kill $p 2>/dev/null' EXIT
wrong=0; n=0; for late in 0.15 0.25 0.35 0.45 0.6 0.8; do for from in "700,500" "1100,900"; do
  n=$((n+1)); $D hover --id "$W" --x "${from%,*}" --y "${from#*,}" >/dev/null 2>&1; sleep 0.4
  # from here on nothing is painted: the sign goes elsewhere, and its picture stays behind until later
  kill -STOP "$wm"; $D hover --id "$W" --x 1400 --y 400 >/dev/null 2>&1; sleep 0.2
  $D key --id "$W" --keys F8 > out 2>&1 & k=$!; sleep "$late"; kill -CONT "$wm"; wait $k
  if grep -q "^CHANGED" out; then wrong=$((wrong+1)); grep "^CHANGED" out | cut -c1-70; fi; sleep 0.3
done; done
ok "where a sign of its own was is no change in the window ($wrong of $n)" '[ $wrong = 0 ]'
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# A program that the agent opens comes up while the person is writing in a window of their own: their letters stay in theirs.
# tests/virtual.sh tests/lateguest.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_REST=2
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
/usr/bin/python3 "$here/desk.py" mine 2>/dev/null & p=$!; M=$($D find --title mine --timeout 30); $D move --id "$M" --x 60 --y 60 >/dev/null; $D begin >/dev/null
# a window that takes its time, and has a field that would take the letters
cat > guest.py <<'P'
import sys, time, gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, GLib
time.sleep(float(sys.argv[2])); w = Gtk.Window(title=sys.argv[1]); w.set_default_size(500, 200); e = Gtk.Entry(); w.add(e); w.connect("destroy", Gtk.main_quit); w.show_all(); w.move(900, 500)
if len(sys.argv) > 3: GLib.timeout_add(int(float(sys.argv[3]) * 1000), lambda: (Gtk.MessageDialog(transient_for=w, text="Shall I look for updates?", buttons=Gtk.ButtonsType.YES_NO, title="update").show_all(), False)[1])
GLib.timeout_add(50, lambda: (open(sys.argv[1] + ".txt", "w").write(e.get_text()), True)[1]); Gtk.main()
P
text="milk, eggs, bread, a bag of rice, two lemons and tea"
for late in 1.2 1.7 2.2; do
  n=guest${late/./}; : > out; was=$(cat mine.txt); $D launch -- /usr/bin/python3 "$PWD/guest.py" $n $late > out 2>&1 & t=$!; sleep 0.7; they to 300,300 click key End type "$text"; wait $t; sleep 0.4
  got=$(cat mine.txt); got=${got#"$was"}; G=$($D find --title $n --timeout 5); lost=$((${#text}-${#got}))
  ok "opened $late s later: every letter is in their window"             '[ "$got" = "$text" ] && [ -z "$(cat $n.txt)" ] || { echo "theirs: $got"; echo "the new window: $(cat $n.txt)"; false; }'
  sleep 2.2; $D click --id "$G" --x 1100 --y 600 >/dev/null 2>&1; $D type --id "$G" --text "for the agent" >/dev/null 2>&1; sleep 0.2
  ok "and then the agent can use the new window"                         '[ "$(cat $n.txt)" = "for the agent" ] || { cat $n.txt; false; }'
done
$D launch -- /usr/bin/python3 "$PWD/guest.py" asks 0 3 > /dev/null 2>&1; was=$(cat mine.txt); sleep 0.5; they to 300,300 click key End type "$text and some honey for the breakfast"; got=$(cat mine.txt); got=${got#"$was"}
ok "a dialog of the agent's program does not catch them either"          '[ "$got" = "$text and some honey for the breakfast" ] || { echo "theirs: $got"; false; }'
# a window they open themselves is theirs to use
cat > own.py <<'P'
import gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, GLib
w = Gtk.Window(title="own"); e = Gtk.Entry(); w.add(e); w.show_all(); w.move(1300, 100)
def new(*a): n = Gtk.Window(title="own new"); x = Gtk.Entry(); n.add(x); n.show_all(); GLib.timeout_add(50, lambda: (open("ownnew.txt", "w").write(x.get_text()), True)[1])
e.connect("activate", new); Gtk.main()
P
/usr/bin/python3 own.py & q=$!; O=$($D find --title own --timeout 10); read -r x y < <(xdotool version >/dev/null 2>&1; $D windows | grep "^$O" | sed -E 's/^[0-9]+\t([0-9]+),([0-9]+) .*/\1 \2/'); they to $((x+30)),$((y+15)) click key Return wait 0.5 type "hello"; sleep 0.3
ok "a window that they open themselves gets what they write"             '[ "$(cat ownnew.txt)" = hello ] || { cat ownnew.txt; false; }'
$D end >/dev/null; kill $p $q; pkill -f "$PWD/guest.py"
echo "$pass passed, $fail failed"; [ $fail = 0 ]

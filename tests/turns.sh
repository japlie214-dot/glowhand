#!/bin/bash
# What the agent hears of the person's turn, what it does not do when its place is lost, and that nobody is held up once a job is over.
# tests/virtual.sh tests/turns.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_REST=2 HAND_PACE=quick; run=$XDG_RUNTIME_DIR/glowhand
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
label(){ $D windows >/dev/null; xwininfo -root -tree 2>/dev/null | grep -c '"glowhand"'; }
# as a browser does: a press on its page brings another page, with another title; the app tells nothing about its cursor
cat > page.py <<'P'
import gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk, Gdk
w=Gtk.Window(title="Search results"); w.set_default_size(600,400); a=Gtk.DrawingArea(can_focus=True); w.add(a); n=[0]
def press(*_): n[0]+=1; w.set_title(f"Jigsaw {n[0]}"); a.queue_draw()
def draw(_, c): c.set_source_rgb(0.2, 0.5 * (n[0] % 2), 0.4); c.rectangle(40, 40, 300 + 40 * n[0], 200); c.fill()
a.connect("draw", draw)
a.add_events(Gdk.EventMask.BUTTON_PRESS_MASK|Gdk.EventMask.KEY_PRESS_MASK); a.connect("button-press-event", press)
w.connect("key-press-event", lambda _, e: (open("keys","a").write((Gdk.keyval_name(e.keyval) or "")+" "), False)[1]); w.show_all(); a.grab_focus(); Gtk.main()
P
/usr/bin/python3 page.py 2>/dev/null & page=$!
W=$($D find --title "Search results" --timeout 20); $D wait --id "$W" >/dev/null; $D move --id "$W" --x 100 --y 100 >/dev/null
$D begin "Find a game" >/dev/null; $D key --id "$W" --keys ctrl+l >/dev/null; sleep 1.5; : > keys
they to 300,300 click wait 0.4 click; /usr/bin/python3 -c '
import gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk
w=Gtk.Window(title="Settings"); w.set_default_size(300,200); w.show_all(); Gtk.main()' 2>/dev/null & other=$!; sleep 0.7
out=$(bash -c "$D key --id $W --keys ctrl+l; $D type --id $W --text address; $D key --id $W --keys enter" 2>&1)
ok "the agent hears what the person did, with the names of the windows"  'grep -q "^THEIR_TURN" <<<"$out" && grep -q "in the window that was \"Search results\" they pressed the mouse 2 times; now it is \"Jigsaw 2\"" <<<"$out" && grep -q "opened \"Settings\"" <<<"$out" && grep -q "in front now: " <<<"$out" || { echo "$out"; false; }'
ok "it hears that once"                          '[ "$(grep -c "^THEIR_TURN" <<<"$out")" = 1 ]'
ok "after a lost place nothing that follows in the same script is typed"  '[ "$(grep -c "ERROR PLACE_LOST" <<<"$out")" = 3 ] && [ ! -s keys ] || { echo "$out"; cat keys; false; }'
$D shot --id "$W" --out look.png >/dev/null; out=$($D type --id "$W" --text new 2>&1)
ok "once it has looked it types"                 'grep -q "^TYPED" <<<"$out" && grep -q "n e w" keys || { echo "$out"; cat keys; false; }'
sleep 1.5; they nudge 60; out=$($D key --id "$W" --keys a 2>&1)
ok "a mouse that was only moved is no doing"     '! grep -q "THEIR_TURN" <<<"$out" && grep -q "used the computer meanwhile" <<<"$out" || { echo "$out"; false; }'
# the job is over, the glow goes out
$D end >/dev/null; sleep 0.8; they nudge 60; they to 300,300 click; sleep 0.4
ok "moving and pressing while the glow goes out is no turn"  '[ ! -e "$run/turn" ]'
$D key --id "$W" --keys b >/dev/null; sleep 1; they nudge 60; sleep 0.3
ok "nor after a single step without a job"       '[ ! -e "$run/turn" ]'
t=$(date +%s%N); $D key --id "$W" --keys c >/dev/null; t=$((($(date +%s%N) - t) / 1000000))
ok "whoever begins anew then warns first"        '[ $t -gt 1500 ] || { echo "$t ms"; false; }'
$D begin "Another job" >/dev/null; they nudge 60; sleep 0.2
ok "during a job it is their turn as ever"       '[ -e "$run/turn" ]'
$D end >/dev/null; kill $page $other
echo "$pass passed, $fail failed"; [ $fail = 0 ]

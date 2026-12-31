#!/bin/bash
# End-to-end tests on the real screen, against test windows only. Leave the machine alone.
# Part 1; tests/virtual.sh runs every part at once on private screens.
# Needs: an Xfce/X11 session, /usr/bin/python3 with gi, xdotool and xclip (tests only).
. "$(dirname "$(readlink -f "$0")")/lib.sh"

$D begin >/dev/null
$D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null; W=$(win hand-test)
[ -n "$W" ] || { echo "test window did not open"; exit 1; }
$D move --id "$W" --x 100 --y 150 --width 1200 --height 1450 >/dev/null

$D launch -- /usr/bin/python3 "$A" hand-cover cover.log --above >/dev/null; C=$(win hand-cover)
$D move --id "$C" --x 100 --y 150 --width 1200 --height 400 >/dev/null
out=$($D click --id "$W" --x 700 --y 260 2>&1); sleep 0.3
ok "click on a covered point is refused"  '[[ $out == *COVERED* ]] && ! grep -q clicked cover.log main.log'
$D close --id "$C" >/dev/null

$D type --id "$W" --text aaaaaaaaaaaaaaaaaaaa >/dev/null & $D type --id "$W" --text bbbbbbbbbbbbbbbbbbbb >/dev/null; wait; sleep 0.3
ok "parallel commands do not interleave"  '[[ $(last) == *aaaaaaaaaaaaaaaaaaaa* && $(last) == *bbbbbbbbbbbbbbbbbbbb* ]]'

clear_text; xdotool key Caps_Lock; $D type --id "$W" --text "Hello World" >/dev/null; xdotool key Caps_Lock; sleep 0.3
ok "Caps Lock does not invert typing"     '[[ $(last) == *"Hello World"* ]]'
clear_text; $D type --id "$W" --text 'ÜÄ é→✓' >/dev/null; sleep 0.3
ok "unicode typing"                       '[[ $(last) == *"ÜÄ é→✓"* ]]'
ok "disabled control is not pressed"      '[[ $($D press --id "$W" --match Disabled 2>&1) == *CONTROL_DISABLED* ]]'
ok "compact tree gives a point to click"  '$D tree --id "$W" --compact | grep -qE "^btn \"Ping\" [0-9]+,[0-9]+"'
ok "tree | head does not crash"           '[[ $($D tree --id "$W" 2>&1 | head -1) != *panicked* ]]'

clear_text; head -c 300000 /dev/zero | tr '\0' x > big.txt; $D paste --id "$W" --file big.txt >/dev/null; sleep 1
ok "300 kB paste arrives whole"           '[ $(last | wc -c) = 300008 ]'
clear_text; xclip -selection clipboard -i </dev/null; $D paste --id "$W" --text PRIVATE --keys ctrl+v >/dev/null; sleep 0.3
ok "pasted text does not stay on clipboard" '[ "$(timeout 2 xclip -selection clipboard -o 2>/dev/null)" != PRIVATE ]'

$D minimize --id "$W" >/dev/null; clear_text; $D type --id "$W" --text back >/dev/null; sleep 0.3
ok "typing restores a minimized window"   '[[ $(last) == *back* ]]'
ok "failed program is reported"           '[[ $($D launch -- false 2>&1) == *PROGRAM_EXITED* ]]'
ok "missing program is reported"          '[[ $($D launch -- no-such-program 2>&1) == *PROGRAM_NOT_FOUND* ]]'
ok "point outside window is refused"      '[[ $($D click --id "$W" --x -5 --y -5 2>&1) == *NOT_ON_TARGET* ]]'
kill $(mine 'hand-.* __glow'); s=$(date +%s%N); $D focus --id "$W" >/dev/null; ms=$(( ($(date +%s%N)-s)/1000000 ))
ok "glow restarts with its warning delay" '[ $ms -ge 1900 ]'
# the big text area is the only unnamed input: find it, whatever the screen scale
view(){ $D tree --id "$W" --compact | awk '$1=="input" && $2=="\"\""{split($3,a,","); print a[1], a[2]; exit}'; }
focus_view(){ read -r vx vy <<<"$(view)"; $D click --id "$W" --x "$vx" --y "$vy" >/dev/null; }
focus_view; clear_text
ok "typed text is read back"              '[[ $($D type --id "$W" --text "read me back") == *"verified: read back"* ]]'
clear_text
ok "multi-line paste is read back"        '[[ $($D paste --id "$W" --text "$(printf "one\ntwo")") == *"verified: read back"* ]]'
$D click --id "$W" --match Locked >/dev/null
ok "text that does not arrive is an error" '[[ $($D type --id "$W" --text zzz 2>&1) == *TEXT_NOT_ARRIVED* ]]'
ok "set writes a field and reads it back" '[[ $($D set --id "$W" --match Field --value "set directly ✓") == *matches* ]] && sleep 0.2 && grep -q "field set directly ✓" main.log'
ok "set moves a slider"                   '$D set --id "$W" --match Level --value 42 >/dev/null && sleep 0.2 && grep -q "^level 42" main.log'
ok "click finds a control by name"        '$D tree --id "$W" --compact >/dev/null; $D click --id "$W" --match Load >/dev/null'
ok "wait sees text appear"                '[[ $($D wait --id "$W" --text "all finished" --timeout 8) == APPEARED* ]]'
ok "wait times out with a diagnosis"      '[[ $($D wait --id "$W" --text "never there" --timeout 1 2>&1) == *WAIT_TIMEOUT* ]]'
ok "wait settles when nothing moves"      '[[ $($D wait --id "$W") == SETTLED* ]]'
$D tree --id "$W" --compact >/dev/null; $D set --id "$W" --match Field --value changed >/dev/null
ok "--changes shows only what differs"    'out=$($D tree --id "$W" --compact --changes); [[ $out == *"+ input"*changed* ]] && [ $(echo "$out" | wc -l) -lt 6 ]'
ok "unknown action lists the real ones"   '[[ $($D press --id "$W" --match Ping --action fly 2>&1) == *"its actions"* ]]'
$D click --id "$W" --match Secret >/dev/null
ok "typing into a password box is refused"  '[[ $($D type --id "$W" --text hunter2 2>&1) == *PASSWORD_FIELD* ]] && ! grep -q "^secret" main.log'
ok "a label names its text box"              '$D tree --id "$W" --compact | grep -q "^input \"City\""'
ok "pressing a text box does not send Enter" '[[ $($D press --id "$W" --match City 2>&1) == *WOULD_PRESS_ENTER* ]]'
ok "set refuses a read-only field"           '[[ $($D set --id "$W" --match Locked --value x 2>&1) == *READ_ONLY* ]]'
ok "set refuses a non-finite number"         '[[ $($D set --id "$W" --match Level --value inf 2>&1) == *NOT_A_NUMBER* ]]'
clear_text; focus_view
ok "shifted and plus keys arrive"            '$D key --id "$W" --keys "shift+a ? +" >/dev/null; sleep 0.3; [[ $(last) == *"A?+"* ]]'
app=$(mine 'app.py hand-test' | tail -1); fds(){ ls /proc/$app/fd | wc -l; }
before=$(fds); for _ in 1 2 3 4 5 6; do $D tree --id "$W" --compact >/dev/null; $D wait --id "$W" >/dev/null; done; sleep 0.3; after=$(fds)
ok "reading leaves no connection open in the app" '[ $after -le $((before+2)) ]'
clear_text; focus_view
ok "several special characters stay distinct" '$D type --id "$W" --text "→✓★→✓★ ∑∂→" >/dev/null; sleep 0.3; [[ $(last) == *"→✓★→✓★ ∑∂→"* ]]'
xdotool keydown shift; out=$($D type --id "$W" --text nope 2>&1); xdotool keyup shift
ok "typing is refused while a key is held"  '[[ $out == *KEYBOARD_BUSY* && $out == *"nothing was sent"* ]]'

# a second keyboard layout, switched on: Russian after English
setxkbmap -layout us,ru -option ''; sleep 0.3; /usr/bin/python3 "$here/layout.py" 2 >/dev/null; sleep 0.2
clear_text
ok "typing works in the second layout"     '[[ $($D type --id "$W" --text "hello Привет 123 !?") == *verified* ]] && sleep 0.3 && [[ $(last) == *"hello Привет 123 !?"* ]]'
ok "shortcuts work there by the key's place" '$D key --id "$W" --keys "ctrl+a" >/dev/null; $D type --id "$W" --text "x" >/dev/null; sleep 0.3; [[ $(last) == "text '"'"'x'"'"'" ]]'
ok "a lone key off the layout is refused"  '[[ $($D key --id "$W" --keys q 2>&1) == *KEY_NOT_ON_LAYOUT*"no key was sent"* ]]'
ok "and the layout is left as it was"      '[ "$(/usr/bin/python3 "$here/layout.py")" = 2 ]'
# on a busy computer the change can come before the first letter: then once more, a little later
for d in 0.15 0.3 0.6; do /usr/bin/python3 "$here/layout.py" 2 >/dev/null; sleep 0.1
  out=$($D type --id "$W" --text "abcdefghijklmnopqrstuvwxyz0123456789" 2>&1 & sleep $d; /usr/bin/python3 "$here/layout.py" 1 >/dev/null; wait); [[ $out == *MIDSEND* ]] && break; done
ok "a layout change midway stops typing"   '[[ $out == *KEYBOARD_CHANGED_MIDSEND*"layout changed to layout 1"* ]]'
# a third layout, German, where z and y swap places
setxkbmap -layout us,ru,de -option ''; sleep 0.3; /usr/bin/python3 "$here/layout.py" 3 >/dev/null; sleep 0.2; clear_text
ok "the third layout types its own keys"   '$D key --id "$W" --keys "z" >/dev/null && $D type --id "$W" --text "y Grüße Мир" >/dev/null; sleep 0.3; [[ $(last) == "text '"'"'zy Grüße Мир'"'"'" ]]'
setxkbmap -layout us -option ''; sleep 0.3
ok "refusal says nothing was sent"        '[[ $($D click --id "$W" --x -5 --y -5 2>&1) == *"Effect: nothing was sent"* ]]'

held(){ /usr/bin/python3 -c 'import gi; gi.require_version("Gdk","3.0"); from gi.repository import Gdk; d=Gdk.Display.get_default(); p=d.get_default_seat().get_pointer(); print(int(bool(d.get_default_screen().get_root_window().get_device_position(p)[3] & Gdk.ModifierType.BUTTON1_MASK)))'; }
for sig in TERM KILL; do
  read -r vx vy <<<"$(view)"; $D drag --id "$W" --x "$vx" --y "$vy" --x2 $((vx+200)) --y2 $((vy+10)) >/dev/null 2>&1 & p=$!; sleep 0.45; kill -$sig $p; wait $p 2>/dev/null; sleep 0.5
  ok "drag killed with $sig leaves no button down" '[ $(held) = 0 ]'
done

echo "$pass passed, $fail failed"; [ $fail = 0 ]

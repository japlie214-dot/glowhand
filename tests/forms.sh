#!/bin/bash
# `fill`, `notes`, `look --changes`, waiting for words in an app that reports nothing, the STUCK notice, and that a
# command read through a pipe ends.
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export XDG_DATA_HOME=$tmp/data
F=$here/form.py
$D begin >/dev/null
for kit in gtk3 gtk4; do
  log=$kit.log; /usr/bin/python3 "$F" $kit "form-$kit" $log & p=$!
  W=$(win "form-$kit")
  if [ $kit = gtk3 ]; then
    # the first command to read an app starts a helper, which must not keep this pipe open; end any helper there is
    kill $(mine 'hand-x86_64 __a11y') 2>/dev/null; sleep 0.3
    n=$(timeout 8 bash -c "$D tree --id $W --compact 2>&1 | grep -c Save"); ok "a command that starts the helper ends when read through a pipe" '[ "$n" = 1 ]'
  fi
  out=$($D fill --id $W --field "Name=Zoë = 42" --field "Subscribe=on" --press "Save draft" 2>&1)
  sleep 0.3
  ok "$kit: a form is filled and sent in one call" 'grep -q "FILLED 2 fields" <<<"$out" && grep -qx "subscribe 1" $log && [ "$(tail -1 $log)" = "save Zoë = 42" ]'
  out=$($D fill --id $W --field "Subscribe=on" 2>&1); ok "$kit: a box that is on already is left on" '[ "$(grep -c "^subscribe" $log)" = 1 ]'
  out=$($D fill --id $W --field "Subscribe=off" --field "Colour=red" 2>&1)
  ok "$kit: a missing field stops it, and it tells what was done" 'grep -q CONTROL_NOT_FOUND <<<"$out" && grep -q "filled before it: \"Subscribe\"" <<<"$out"'
  kill $p; wait $p 2>/dev/null
done
/usr/bin/python3 "$F" tk form-tk tk.log & p=$!; W=$(win form-tk); sleep 0.5
$D fill --id $W --field "Name=Plain words 7" >/dev/null 2>&1; sleep 0.2
ok "tk: a field beside or below its words is found on the picture" '[ "$(tail -1 tk.log)" = "name Plain words 7" ]'
out=$($D fill --id $W --field "Password=x" 2>&1); ok "a password is not written" 'grep -q PASSWORD_FIELD <<<"$out"'
$D look --id $W >/dev/null; ( sleep 1; $D click --id $W --seen "Save draft" >/dev/null 2>&1 ) & 
out=$($D wait --id $W --text "Saved Plain" --timeout 15 2>&1); ok "wait sees words in an app that reports nothing" 'grep -q APPEARED <<<"$out"'
wait %2 2>/dev/null
out=$($D look --id $W --changes); ok "look --changes tells what came and went" 'grep -q "^- .*Nothing saved" <<<"$out" && grep -q "^+ .*Saved Plain" <<<"$out" && [ "$(wc -l <<<"$out")" -le 5 ]'
kill $p; wait $p 2>/dev/null
/usr/bin/python3 "$here/canvas.py" still still.log --dark & p=$!; W=$(win still); sleep 0.5
a=$($D click --id $W --at 400,150); b=$($D click --id $W --at 400,150); c=$($D click --id $W --at 80,30); d=$($D click --id $W --at 400,150)
ok "the same click to no effect twice is called stuck, and another one clears it" '! grep -q STUCK <<<"$a" && grep -q "STUCK.*2 times" <<<"$b" && ! grep -q STUCK <<<"$c$d"'
kill $p; wait $p 2>/dev/null
$D notes --app xfce4-appfinder --add "typing narrows  the list" >/dev/null; $D notes --app xfce4-appfinder --add second >/dev/null; $D notes --app xfce4-appfinder --forget 2 >/dev/null
out=$($D launch -- xfce4-appfinder); ok "a note on an app is shown when it is opened again" 'grep -q "NOTE 1 on xfce4-appfinder: typing narrows the list" <<<"$out" && ! grep -q second <<<"$out"'
kill $(mine xfce4-appfinder) 2>/dev/null
echo "$pass passed, $fail failed"
[ $fail = 0 ]

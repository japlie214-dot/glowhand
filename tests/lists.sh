#!/bin/bash
# `fill`: lists to choose from, and fields that take nothing or do not tell. tests/virtual.sh tests/lists.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
$D begin >/dev/null
for kit in gtk3 gtk4; do
  /usr/bin/python3 "$here/lists.py" $kit $kit.log 2>/dev/null & p=$!; W=$($D find --title lists-$kit --timeout 15); $D wait --id "$W" >/dev/null
  out=$($D fill --id "$W" "Name=Ann" "Plan=Pro" 2>&1); sleep 0.3
  ok "$kit: a list is chosen from, along with a field"      'grep -qx "name Ann" $kit.log && [ "$(grep "^plan" $kit.log | tail -1)" = "plan Pro" ] || { echo "$out"; cat $kit.log; $D tree --id "$W" --compact; false; }'
  ok "$kit: only what was read back is called filled"       '[[ $out == *"FILLED 2 fields"* || $out == *"FILLED 1 field"*"NOT_VERIFIED \"Plan\""* ]] || { echo "$out"; false; }'
  out=$($D fill --id "$W" "Plan=Team" 2>&1); sleep 0.3
  ok "$kit: and once more, by the same name"                '[[ $out == *"FILLED 1"* ]] && [ "$(grep "^plan" $kit.log | tail -1)" = "plan Team" ] || { echo "$out"; $D tree --id "$W" --compact; false; }'
  kill $p; wait $p 2>/dev/null
done
/usr/bin/python3 "$here/lists.py" tk tk.log & p=$!; W=$($D find --title lists-tk --timeout 15); $D wait --id "$W" >/dev/null
out=$($D fill --id "$W" "Ticket number=TK-4471" 2>&1); r=$?
ok "a locked field is not called filled"                    '[ $r != 0 ] && [[ $out == *NOT_FILLED* && $out != *"FILLED 1"* ]] || { echo "$out"; false; }'
out=$($D fill --id "$W" "Login word=apple tree" 2>&1); r=$?
ok "one that shows dots is written, and said not to be read" '[ $r = 0 ] && [[ $out == *"NOT_VERIFIED \"Login word\""* && $out != *"FILLED"* ]] && [ "$(tail -1 tk.log)" = "Login word apple tree" ] || { echo "$out"; tail -1 tk.log; false; }'
out=$($D fill --id "$W" "Home town=Bandung" 2>&1); r=$?
ok "one that can be read is filled"                         '[ $r = 0 ] && [[ $out == *"FILLED 1 field"* ]] || { echo "$out"; false; }'
out=$($D fill --id "$W" "Home town=Bandung" 2>&1); r=$?
ok "and also when it held that already"                     '[ $r = 0 ] && [[ $out == *"FILLED 1 field"* ]] && [ "$(tail -1 tk.log)" = "Home town Bandung" ] || { echo "$out"; tail -1 tk.log; false; }'
$D fill --id "$W" "Remarks=all new" >/dev/null 2>&1; sleep 0.2
want="Remarks 'all new'"; ok "a box of several lines is written over as a whole" '[ "$(tail -1 tk.log)" = "$want" ] || { tail -2 tk.log; false; }'
out=$($D fill --id "$W" "Home town=1" 2>&1); r=$?
ok "one thin letter is not taken for nothing"               '[ $r = 0 ] && [ "$(tail -1 tk.log)" = "Home town 1" ] || { echo "$out"; false; }'
kill $p; wait $p 2>/dev/null
# a cursor that fades in and out is a window at rest; a thin line that grows is not
for at in 101 102 103; do
  /usr/bin/python3 "$here/caret.py" no $at & p=$!; W=$($D find --title caret --timeout 15); out=$($D wait --id "$W" --timeout 5 2>&1)
  ok "a text cursor that fades is not waited for ($at)"  '[[ $out == *"SETTLED after"* ]] || { echo "$out"; false; }'; kill $p; wait $p 2>/dev/null; sleep 0.3
done
/usr/bin/python3 "$here/caret.py" more & p=$!; W=$($D find --title caret --timeout 15); out=$($D wait --id "$W" --timeout 3 2>&1); kill $p; wait $p 2>/dev/null
ok "work that shows only as a thin line still counts"    '[[ $out == *WAIT_TIMEOUT* ]] || { echo "$out"; false; }'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

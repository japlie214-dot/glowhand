#!/bin/bash
# Controls whose place the app adds up wrongly are clicked where they are drawn. tests/virtual.sh tests/padded.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
$D begin >/dev/null
# GTK 4 leaves out the padding of the boxes when it adds up where a control is: the picture says where it really is
seed=${GLOWHAND_SEED:-$RANDOM}
for round in 1 2 3; do
  /usr/bin/python3 "$here/padded.py" pad.log $seed$round 2>/dev/null & p=$!; W=$($D find --title padded --timeout 15); $D wait --id "$W" --text City >/dev/null
  $D fill --id "$W" "City=Solo" "Street=Jalan 7" "Plan=Team" > out 2>&1; r=$?; sleep 0.3
  ok "padded boxes ($seed$round): each field gets its own"     '[ $r = 0 ] && grep -q "FILLED 3" out && grep -qx "City Solo" pad.log && grep -qx "Street Jalan 7" pad.log && [ "$(grep "^Plan" pad.log | tail -1)" = "Plan Team" ] || { cat out pad.log; false; }'
  for i in 0 5 10 7; do $D click --id "$W" --match "Key $i" >/dev/null 2>&1; done; sleep 0.2
  ok "padded boxes ($seed$round): clicks land on the button named" '[ "$(grep -o "Key .*" pad.log | tr "\n" " ")" = "Key 0 Key 5 Key 10 Key 7 " ] || { cat pad.log; $D tree --id "$W" --compact; false; }'
  kill $p; wait $p 2>/dev/null
done
if command -v zenity >/dev/null; then
  zenity --forms --title="Signup form" --add-entry=Name --add-combo=Plan "--combo-values=Basic|Pro" > form.out 2>/dev/null & p=$!; W=$($D find --title "Signup form" --timeout 15); $D wait --id "$W" --text Plan >/dev/null
  $D fill --id "$W" "Plan=Pro" "Name=Ann" > out 2>&1; $D fill --id "$W" "Plan=Basic" >> out 2>&1; $D fill --id "$W" "Plan=Pro" --press OK >> out 2>&1; sleep 0.5; kill $p 2>/dev/null; wait $p 2>/dev/null
  ok "a form of zenity: list and field, and sent"             '[ "$(cat form.out)" = "Ann|Pro" ] || { cat out form.out; false; }'
fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

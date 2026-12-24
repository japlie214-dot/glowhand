#!/bin/bash
# `fill` in an app that reports nothing: every kind of field from its picture. tests/virtual.sh tests/blind.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
command -v tesseract >/dev/null || { echo "SKIP  forms by their picture (no Tesseract)"; echo "0 passed, 0 failed"; exit 0; }
for how in "" "--dark" "--font 20" "--dark --font 18"; do
  /usr/bin/python3 "$here/blind.py" one.log $how & p=$!; W=$(win Blind); sleep 0.5
  out=$($D fill --id $W --field "Full name=Ann Brown" --field "Remarks=Call after six" --field "Country=Norway" --field "Send me news=off" --field "Keep a copy=on" --field "Large=on" 2>&1); sleep 0.2
  ok "a whole form by its picture ${how:-as usual}"  '[ "$(cat one.log)" = "Ann Brown|Call after six|Norway|0|1|Large" ] || { cat one.log; echo "$out"; $D look --id $W | cut -c1-90; false; }'
  out=$($D fill --id $W --field "Send me news=off" --field "Country=Norway" 2>&1); sleep 0.2
  ok "what is right already stays ${how:-as usual}"  '[ "$(cat one.log)" = "Ann Brown|Call after six|Norway|0|1|Large" ]'
  kill $p; wait $p 2>/dev/null
done
/usr/bin/python3 "$here/blind.py" one.log & p=$!; W=$(win Blind); sleep 0.5
ok "a value that is not in the list is refused" '[[ $($D fill --id $W --field "Country=Atlantis" 2>&1) == *"was read 0 times"* ]] && [ "$(cut -d"|" -f3 one.log)" = Japan ]'
kill $p; wait $p 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

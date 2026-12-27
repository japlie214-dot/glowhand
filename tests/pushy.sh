#!/bin/bash
# A shop as pushy as real ones: a page that comes late, and a window in the page that jumps in while the agent writes. Its first button has the focus, and a space would press it.
# tests/virtual.sh tests/pushy.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
own_browser || { echo "SKIP  the pushy shop (no Chromium-based browser is installed)"; echo "0 passed, 0 failed"; exit 0; }
port=$((20000 + RANDOM % 20000)); long="lavender and thyme and sage in small pots for the club"
# "3:1.5": it jumps in after 3 s, and the page then hangs for 1.5 s, as on a busy computer
for at in ${AT:-0.6 1.4 2.2 3 4.5 6 2.6:1.5 3.4:1.5 4.2:1.5 3:8}; do
  rm -f arrived; port=$((port+1)); /usr/bin/python3 "$here/shop.py" $port arrived ${at%:*} $([[ $at == *:* ]] && echo ${at#*:}) & shop=$!
  until curl -s -o /dev/null "http://127.0.0.1:$port/none"; do sleep 0.1; done
  $D browser "http://127.0.0.1:$port/" >/dev/null 2>&1; W=$($D find --title Bluebird --timeout 30); $D wait --id "$W" --text "Contact name" --timeout 20 >/dev/null; $D begin >/dev/null
  $D fill --id "$W" "Contact name=Rosa Lind" "Item=$long" "Note for the driver=by the side gate and not at the front door" > out 2>&1; code=$?; sleep 1; out=$(cat out)
  ok "it jumps in after $at s: nothing is pressed that nobody asked for"  '[ ! -s arrived ] || { cat arrived; echo "$out"; false; }'
  ok "after $at s: what is said to be written is there, or it says what is in the way" '[ $code = 0 ] || [[ $out == *"Ten per cent off"* || ( $at == *:* && $out == *"did not all arrive"* ) ]] || { echo "$out"; false; }'
  [ "${at#*:}" = 8 ] && $D wait --id "$W" --text "No thanks" --timeout 15 >/dev/null
  # what an agent does next: the window is sent away, and the form is filled in once more
  $D click --id "$W" --match "No thanks" >/dev/null 2>&1; $D fill --id "$W" "Contact name=Rosa Lind" "Item=$long" "Note for the driver=by the side gate and not at the front door" > out 2>&1
  $D click --id "$W" --match "Review order" >/dev/null 2>&1; $D wait --id "$W" --text "Save as draft" --timeout 15 >/dev/null; $D click --id "$W" --match "Save as draft" >/dev/null 2>&1; $D wait --id "$W" --text "Draft saved" >/dev/null
  ok "after $at s: the right order arrives in the end"                    'grep -q "\"Item\":\"$long\"" arrived && grep -q "\"Contact name\":\"Rosa Lind\"" arrived && ! grep -q "subscribed\|ordered" arrived || { cat arrived out; false; }'
  $D end >/dev/null; $D key --id "$W" --keys ctrl+w >/dev/null 2>&1; kill $shop; sleep 0.5
done
echo "$pass passed, $fail failed"; [ $fail = 0 ]

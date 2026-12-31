#!/bin/bash
# With a menu open the letters go to the menu: nothing is typed then, and a box to search in that stands in the menu itself is still written in.
# tests/virtual.sh tests/open_menu.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
run(){ "$@" > out 2>&1; code=$?; out=$(cat out); }
$D begin >/dev/null
/usr/bin/python3 "$here/menu3.py" 2>/dev/null & W=$($D find --title "three" --timeout 30); $D wait --id "$W" >/dev/null
$D click --id "$W" --match Tools --role menu >/dev/null
run $D type --id "$W" --text "save it"; ok "gtk3: nothing is typed while a menu is open"  '[ $code = 1 ] && [[ $out == *MENU_OPEN*"nothing was sent"* ]] && ! grep -q chosen said || { echo "$out"; cat said; false; }'
$D key --id "$W" --keys escape >/dev/null
run $D type --id "$W" --text "save it"; ok "gtk3: with the menu closed it is"              '[ $code = 0 ] && [[ $out == *verified* ]] || { echo "$out"; false; }'
/usr/bin/python3 "$here/menu4.py" 2>/dev/null & W=$($D find --title "four" --timeout 30); $D wait --id "$W" >/dev/null
$D click --id "$W" --match Tools --role "toggle button" >/dev/null
run $D type --id "$W" --text "save it"; ok "gtk4: nothing is typed while a menu is open"  '[ $code = 1 ] && [[ $out == *MENU_OPEN* ]] || { echo "$out"; false; }'
$D key --id "$W" --keys escape >/dev/null; $D click --id "$W" --match Find --role "toggle button" >/dev/null
run $D type --id "$W" --text "bread"; ok "gtk4: a box to search in that opened is written in" '[ $code = 0 ] && [[ $out == *verified* ]] || { echo "$out"; false; }'
$D end >/dev/null
echo "$pass passed, $fail failed"; [ "$fail" = 0 ]

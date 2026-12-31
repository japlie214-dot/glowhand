#!/bin/bash
# The recorder where letters are twice as large, as on a screen at double size: a name that is only seen is kept whole.
# tests/virtual.sh tests/record5.sh
export GDK_SCALE=2
. "$(dirname "$(readlink -f "$0")")/lib.sh"; . "$here/person.sh"
touch one.log; $D launch -- /usr/bin/python3 "$here/odd.py" "$PWD/one.log" >/dev/null; W=$(win "Odd box"); $D move --id "$W" --x 800 --y 300 --width 600 --height 640 >/dev/null; sleep 0.5
$D record start --name "Large letters" >/dev/null
read -r x y < <(written "$W" Water); to "$x" "$y"; press; sleep 0.5; read -r x y < <(written "$W" Bake); to "$x" "$y"; press; sleep 0.5
finish > brief
ok "large painted words are kept whole"     'grep -q "“Water plants”" brief && grep -q "“Bake bread”" brief || { cat brief; false; }'
echo "$pass passed, $fail failed"; [ "$fail" = 0 ]

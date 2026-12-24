#!/bin/bash
# Recording an app that reports nothing: icons are kept by their looks and found again elsewhere. tests/virtual.sh tests/record4.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"; . "$here/person.sh"
command -v tesseract >/dev/null || { echo "SKIP  recorded icons (no Tesseract)"; echo "0 passed, 0 failed"; exit 0; }
begin(){ /usr/bin/python3 "$here/exam/player.py" $1 & p=$!; W=$(win Player); sleep 0.5; read -r X Y _ < <($D windows | awk -F'\t' '$3=="Player"{print $2}' | tr ',' ' '); }
end(){ kill $p; wait $p 2>/dev/null; sleep 0.3; }
begin one.log; $D record start --name Song >/dev/null
to $((X+508)) $((Y+235)); press          # the heart of Fjord Morning
to $((X+229)) $((Y+475)); press          # shuffle
$D record stop > brief
ok "the person liked a song and shuffled" '[ "$(paste -sd" " one.log)" = "like Fjord Morning shuffle 1" ] || { cat one.log; false; }'
ok "the notes say which icon"             'grep -q "the icon beside “Fjord Morning”" brief || { cat brief; false; }'
end; $D record draft --out draft.sh >/dev/null
ok "the draft finds them by their looks"  '[ "$(grep -c -- "--like" draft.sh)" = 2 ] && [ "$(grep -c -- "--beside" draft.sh)" = 1 ] && ! grep -q -- "--at " draft.sh || { grep HAND draft.sh; false; }'
# another place, scrolled, so that the song is in another row
begin two.log; $D move --id $W --x 40 --y 60 >/dev/null; $D scroll --id $W --amount -1 >/dev/null; $D wait --id $W >/dev/null; sleep 0.2
$D shot --id $W --out rows.png >/dev/null; bash draft.sh > ran 2>&1; sleep 0.3
ok "and clicks the same song elsewhere"   '[ "$(paste -sd" " two.log)" = "like Fjord Morning shuffle 1" ] || { cat ran two.log; grep HAND draft.sh; false; }'
end
# the song is not in sight: nothing is clicked by mistake
begin three.log; $D scroll --id $W --amount -30 >/dev/null; sleep 0.3; sed -i "s/--timeout 10/--timeout 1/g" draft.sh; bash draft.sh > ran 2>&1; sleep 0.3
ok "when it is not in sight nothing is clicked" '[ ! -s three.log ] && grep -q "none is in a row with" ran || { cat ran three.log; false; }'
end
# only the first song's heart is on the screen: it is not the one, and it is the only one that looks like it
begin four.log; read -r SW SH < <(xdotool getdisplaygeometry); $D move --id $W --x 300 --y $((SH-75)) >/dev/null; sleep 0.3; bash draft.sh > ran 2>&1; sleep 0.3
cp ran four.txt; $D look --id $W --plain > four.list; ok "nor is another song's when it is the only one" '[ ! -s four.log ] && grep -q "none is in a row with" ran || { cat ran four.log; false; }'
end
echo "$pass passed, $fail failed"; [ $fail = 0 ]

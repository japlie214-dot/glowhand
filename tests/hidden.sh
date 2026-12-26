#!/bin/bash
# What is in the window and cannot be seen is told as such, and nothing is said to be sent when nothing was. tests/virtual.sh tests/hidden.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_PACE=quick; $D begin >/dev/null
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
not(){ [[ $out != *"$1"* ]] || { echo "$out" | head -30; false; }; }
came(){ $D wait --id "$W" --text "$1" --timeout 5 >/dev/null; }
for kit in gtk3 qt; do
  /usr/bin/python3 "$here/hidden.py" $kit 2>/dev/null & p=$!; sleep 1.5
  kill -0 $p 2>/dev/null || { echo "SKIP  $kit is not installed for Python"; continue; }
  W=$($D find --title hidden-$kit --timeout 30); [ -n "$W" ] || { ok "$kit: the window opens" false; continue; }; $D wait --id "$W" >/dev/null
  out=$($D click --id "$W" --match "Water the beans…" 2>&1)
  ok "$kit: an entry of a closed menu: which menu, and nothing sent" 'says IN_CLOSED_MENU "\"Garden\"" "click --id $W --match" "nothing was sent" && not "already been sent"'
  eval "hand(){ $D \"\$@\"; }"; eval "$(grep -o "click --id $W --match '[^']*'" <<<"$out" | sed 's/^/hand /')" >/dev/null
  $D click --id "$W" --match "Water the beans…" >/dev/null 2>&1;      ok "$kit: what it advises works"          'came "pressed beans"'
  out=$($D click --id "$W" --match Rake 2>&1);                       ok "$kit: a menu in a menu: both are named" 'says IN_CLOSED_MENU "\"Garden\" > \"Tools\"" "nothing was sent"'
  out=$($D click --id "$W" --match Behind 2>&1);                     ok "$kit: on another tab: it is there, out of sight" 'says OUT_OF_SIGHT Behind "nothing was pressed" && not "already been sent"'
  $D click --id "$W" --match Two >/dev/null; $D click --id "$W" --match Behind >/dev/null; $D click --id "$W" --match One >/dev/null
  ok "$kit: and is pressed when its tab is open"                     'came "pressed behind"'
  out=$($D click --id "$W" --match Nowhere 2>&1);                    ok "$kit: what is not there is not there"  'says CONTROL_NOT_FOUND "nothing was sent"'
  # somebody else opens it meanwhile: a second `hand` would wait for its turn
  at=$($D tree --id "$W" --compact --match Garden | grep -oE '[0-9]+,[0-9]+' | head -1); ( sleep 1.5; xdotool mousemove ${at/,/ } click 1 ) & out=$($D click --id "$W" --match "Water the beans..." --timeout 8 2>&1); wait $!
  ok "$kit: with --timeout it is waited for until its menu opens"    'says CLICKED'
  kill $p; wait $p 2>/dev/null
done
# a menu that is open, read by itself: its entries lie where they are, at double size as well
for scale in 1 2; do for more in "" second; do
  [ -z "$more" ] || { GDK_SCALE=$scale /usr/bin/python3 "$here/hidden.py" gtk3 2>/dev/null & q=$!; sleep 1.5; xdotool search --name hidden-gtk3 set_window --name other; }
  GDK_SCALE=$scale /usr/bin/python3 "$here/hidden.py" gtk3 2>/dev/null & p=$!; W=$($D find --title hidden-gtk3 --timeout 30); $D wait --id "$W" >/dev/null
  $D click --id "$W" --match Garden >/dev/null; M=$($D windows | awk -F'\t' '/popup/{print $1; exit}'); out=$($D tree --id "$M" --compact 2>&1)
  ok "size $scale${more:+, with a second window}: an open menu lists its entries" 'says "Water the beans..." "\"Tools\"" && not "input"'
  $D click --id "$M" --match "Water the beans..." >/dev/null 2>&1
  ok "size $scale${more:+, with a second window}: and is clicked by its own number" 'came "pressed beans"'
  kill $p $q 2>/dev/null; wait $p $q 2>/dev/null; q=
done; done
# a real app, whose entries came about in another way
if command -v mousepad >/dev/null; then
  $D launch -- mousepad >/dev/null; W=$($D find --app mousepad --timeout 15)
  out=$($D click --id "$W" --match "Preferences…" 2>&1);             ok "mousepad: the same"                     'says IN_CLOSED_MENU "\"Edit\"" "nothing was sent"'
  $D close --id "$W" >/dev/null
fi
# an app that does not say at once what has the focus: a box for a card number must not slip through
/usr/bin/python3 "$here/hidden.py" gtk3 2>/dev/null & q=$!; front=$($D find --title hidden-gtk3 --timeout 30)
for ms in 120 220; do for how in type paste; do
  /usr/bin/python3 "$here/hidden.py" late $ms 2>/dev/null & p=$!; W=$($D find --title hidden-late --timeout 30); $D wait --id "$W" >/dev/null
  $D focus --id "$front" >/dev/null
  out=$(if [ $how = type ]; then $D type --id "$W" --text 4000; else printf 4000 | $D paste --id "$W" --file -; fi 2>&1)
  ok "$how: a card number that gets the focus $ms ms late is noticed" 'says PASSWORD_FIELD "nothing was sent" && [[ $($D tree --id "$W") != *"written: "* ]]'
  kill $p; wait $p 2>/dev/null
done; done
kill $q
$D end >/dev/null; echo "$pass passed, $fail failed"; [ $fail = 0 ]

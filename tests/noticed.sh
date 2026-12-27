#!/bin/bash
# The person changes something in the agent's window with their own hands: the agent is told, and leaves it so.
# tests/virtual.sh tests/noticed.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_REST=3
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -20; return 1; }; done; }
quiet(){ [[ $out != *THEY_CHANGED* && $out != *KEPT* ]] || { echo "$out"; false; }; }
now(){ $D tree --id "$W" --match "$1" --compact 2>/dev/null | grep -v "^ *label" | grep -oE '="[^"]*"| on\b' | head -1 | sed 's/^="//;s/"$//;s/^ //'; }
agent(){ : > out; "$D" "$@" > out 2>&1 & t=$!; }
done_(){ wait $t; code=$?; out=$(cat out); }
at(){ $D tree --id "$W" --compact --match "$1" | grep -v '^label' | grep -oE '" [0-9]+,[0-9]+' | head -1 | tr -d '" '; }
all(){ # $1 what it is: a window with Name, Town, Day (Monday, Wednesday, Friday), Gift
  $D focus --id "$W" >/dev/null; name=$(at Name) town=$(at Town) gift=$(at Gift) day=$(at Day)
  $D fill --id "$W" "Name=Rosa Lind" "Town=Ubud" >/dev/null; sleep 1.2
  they to "$town" click key End type " Selatan"; agent click --id "$W" --match Name; done_
  ok "$1: a field they changed between two steps is told"          '[ $code = 0 ] && says "THEY_CHANGED \"Town\": it held \"Ubud Selatan\"" || { echo "$out"; false; }'
  sleep 1; agent key --id "$W" --keys End; done_; ok "$1: once, and not again"  'quiet'
  sleep 1; they to "$gift" click; agent fill --id "$W" "Name=Rosie Lind" "Gift=off"; done_
  ok "$1: a box they ticked stays ticked, and the rest is written" '[ $code = 0 ] && says "KEPT \"Gift\"" "\"on\"" "FILLED 1" && [ "$(now Name)" = "Rosie Lind" ] && [[ $(now Gift) == on ]] || { echo "$out"; now Gift; false; }'
  agent fill --id "$W" "Gift=off"; done_; ok "$1: asked for once more, knowing that, it is done" '[ $code = 0 ] && says "FILLED 1" && quiet && [[ $(now Gift) != on ]] || { echo "$out"; false; }'
  # quicker than the look at the fields after a step, as on a busy computer: that look is taken away here
  hasty(){ sleep 1.2; rm -f "$XDG_RUNTIME_DIR/glowhand/fields-$W"; }
  hasty; they to "$gift" click; agent fill --id "$W" "Name=Rosa Lind" "Gift=off"; done_
  ok "$1: also when they were quicker than the look at it"        '[ $code = 0 ] && says "KEPT \"Gift\"" "FILLED 1" && [[ $(now Gift) == on ]] || { echo "$out"; now Gift; false; }'
  $D fill --id "$W" "Gift=off" >/dev/null; hasty; they to "$town" click; agent click --id "$W" --match Name; done_
  ok "$1: a click into a text is not called a change of it"       'quiet'
  sleep 1; agent fill --id "$W" "Name=The garden club of the village by the river" "Town=Tabanan"; sleep 1.2; they to "$town" click key End type " Tengah"; done_
  ok "$1: while it writes one field they change the next"          '[ $code = 0 ] && says "KEPT \"Town\"" "THEY_CHANGED" && [ "$(now Town)" = "Ubud Selatan Tengah" ] && [ "$(now Name)" = "The garden club of the village by the river" ] || { echo "$out"; now Town; now Name; false; }'
  $D fill --id "$W" "Town=Ubud" >/dev/null; sleep 1; agent fill --id "$W" "Town=Gianyar" "Name=The garden club of the village behind the hill"; for _ in $(seq 40); do [ "$(now Town)" = Gianyar ] && break; sleep 0.1; done; sleep 0.7; they to "$town" click key End type " Kota"; done_
  ok "$1: or the one it has written already"                       '[ $code = 0 ] && says "KEPT \"Town\"" && [ "$(now Town)" = "Gianyar Kota" ] || { echo "$out"; now Town; false; }'
  # their click into the next field may end the step: whichever way it goes, what they wrote is told, by that step or by the next
  $D fill --id "$W" "Town=Ubud" >/dev/null; sleep 1.2; agent fill --id "$W" "Name=The garden club of the village behind the hill" "Town=Gianyar"; sleep 1.5; they to "$town" click key End type " Utara"; done_; one=$out
  [[ $one == *"KEPT \"Town\""* ]] || { sleep 1; agent fill --id "$W" "Name=Rosa Lind" "Town=Gianyar"; done_; one+=$out; }
  ok "$1: also when their click cuts the step short"               '[[ $one == *"KEPT \"Town\""* ]] && [[ $(now Town) == *Utara ]] || { echo "$one"; now Town; false; }'
  # they write in the very field that it is about to fill in: before its first letter, and as that comes. What it held before may be gone by then, their words are not
  for when in 0.2 0.7 1.3; do
    $D fill --id "$W" "Town=Ubud" >/dev/null; $D fill --id "$W" "Town=Ubud" "Gift=off" >/dev/null; sleep 1.2; agent fill --id "$W" "Town=Gianyar"; sleep $when; they to "$town" click key End type " Utara"; done_
    ok "$1: they write where it is about to write ($when s)"       '[[ $(now Town) == *\ Utara && $out == *Town* && $out != *FILLED* ]] || { echo "$out"; now Town; false; }'
  done
  $D fill --id "$W" "Town=Ubud" >/dev/null; $D fill --id "$W" "Town=Ubud" >/dev/null; sleep 1.2
  agent fill --id "$W" "Gift=on"; sleep 0.3; they to "$gift" click wait 0.5 click; done_; ok "$1: a box they come back to is as they left it, or told" '[[ $(now Gift) != on && $out == *Gift* || $(now Gift) == on ]] || { echo "$out"; now Gift; false; }'
  sleep 1; they to $((${town%,*}+300)),40; agent click --id "$W" --match Name; done_; ok "$1: they only moved the mouse: nothing is told" 'quiet'
  for v in A B C D; do "$D" fill --id "$W" "Name=$v" "Town=$v$v"; "$D" type --id "$W" --text x; "$D" key --id "$W" --keys End; done > out 2>&1; they nudge 5; "$D" click --id "$W" --match Town >> out 2>&1; out=$(cat out)
  ok "$1: what the agent changed itself is never called theirs"    'quiet'
}
$D begin "Fill in the order" >/dev/null
/usr/bin/python3 "$here/desk.py" order 2>/dev/null & p=$!; W=$($D find --title order --timeout 30); $D wait --id "$W" >/dev/null; $D move --id "$W" --x 100 --y 200 >/dev/null; all app
run=$XDG_RUNTIME_DIR/glowhand
ok "what the fields hold is written nowhere"                       '! grep -rqa "Selatan\|Gianyar" "$run"/fields-* "$run"/place 2>/dev/null'
kill $p
if own_browser; then
  echo '<!doctype html><meta charset=utf-8><title>order web</title><body style="font:20px sans-serif;margin:30px"><p><label>Name <input size=50></label><p><label>Town <input size=50></label><p><label>Day <select><option>Monday<option>Wednesday<option>Friday</select></label><p><label><input type=checkbox> Gift</label>' > order.html
  $D browser "file://$PWD/order.html" >/dev/null 2>&1; W=$($D find --title "order web" --timeout 45); $D move --id "$W" --x 100 --y 100 --width 1200 --height 800 >/dev/null; for _ in $(seq 40); do [ -n "$(at Town)" ] && break; sleep 0.3; done; all web
  $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
$D end >/dev/null
$D end >/dev/null 2>&1; sleep 0.3
ok "where their hands were is forgotten at the end"              '[ -z "$(ls "$XDG_RUNTIME_DIR/glowhand" | grep -E "^(hands|fields)-")" ] || { ls "$XDG_RUNTIME_DIR/glowhand"; false; }'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

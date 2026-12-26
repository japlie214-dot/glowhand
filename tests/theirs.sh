#!/bin/bash
# Two at one desk: the person takes the mouse in the middle of the agent's work. It gives way, and goes on where it was.
# tests/virtual.sh tests/theirs.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -20; return 1; }; done; }
field(){ $D tree --id "$1" --match "$2" --full 2>/dev/null | grep -v "^ *label" | grep -oE '="[^"]*"' | head -1 | tr -d '="'; }
agent(){ : > out; "$D" "$@" > out 2>&1 & t=$!; }
done_(){ wait $t; code=$?; out=$(cat out); }
app(){ /usr/bin/python3 "$here/desk.py" "$1" 2>/dev/null & eval "p_$1=$!"; local w; w=$($D find --title "$1" --timeout 30); $D wait --id "$w" >/dev/null; echo "$w" > "$1.id"; }
spot(){ $D tree --id "$1" --compact --match "$2" | grep -oE '" [0-9]+,[0-9]+' | head -1 | tr -d '" '; }
app form; F=$(cat form.id); app mine; M=$(cat mine.id); $D move --id "$F" --x 60 --y 60 >/dev/null; $D move --id "$M" --x 1100 --y 300 >/dev/null
$D end >/dev/null; sleep 6; $D begin >/dev/null
long="the quick brown fox jumps over the lazy dog and runs on through the wide green field"
put(){ $D click --id "$F" --match "$1" >/dev/null; HAND_PACE=quick $D key --id "$F" --keys "ctrl+a delete" >/dev/null; }

put Name; agent type --id "$F" --text "$long"; sleep 1.2; they to 1400,500 click type "milk, eggs\n"; mid=$(field "$F" Name); sleep 1; mid2=$(field "$F" Name); done_
ok "they write a line of their own in the middle of a text: it waits"  '[ "$mid" = "$mid2" ] && [ ${#mid} -lt ${#long} ]'
ok "then it goes on at the very letter"                               '[ $code = 0 ] && [ "$(field "$F" Name)" = "$long" ] && says "verified" "the person used the computer" || { echo "$out"; echo "the field: $(field "$F" Name)"; false; }'
ok "and what they wrote is whole, and only theirs"                    '[ "$(cat mine.txt)" = "milk, eggs" ] || { cat mine.txt; false; }'
$D click --id "$F" --match Town >/dev/null; agent click --id "$F" --match Save; sleep 0.25; they nudge 30; s=$SECONDS; done_
ok "they only move the mouse: a click comes 3 s later, once"          '[ $code = 0 ] && [ "$(cat form.log)" = Save ] && [ $((SECONDS-s)) -le 6 ] || { echo "$out"; cat form.log; false; }'
put Name; agent type --id "$F" --text "$long"; sleep 0.8; they nudge 1; s=$(date +%s%N); done_
ok "a knock on the table stops nothing"                               '[ $code = 0 ] && ! says "the person used" >/dev/null && [ "$(field "$F" Name)" = "$long" ]'
: > form.log; they to 1400,500 click type "bread"; agent click --id "$F" --match Save; sleep 2; mid=$(cat form.log); done_
ok "a command that comes in their turn waits for its own"             '[ -z "$mid" ] && [ $code = 0 ] && [ "$(cat form.log)" = Save ] || { echo "$out"; cat form.log; false; }'
put Name; agent type --id "$F" --text "$long"; sleep 1.2; p=$(spot "$F" Name); they to "$p" click type "HALLO"; done_; now=$(field "$F" Name)
ok "they write in the same field: it is left to them"                 '[ $code = 1 ] && says INTERRUPTED_MIDSEND && [[ $now == *HALLO* ]] && [ ${#now} -lt 70 ] || { echo "$out"; echo "the field: $now"; false; }'
put Name; put Town; agent key --id "$F" --keys "a b c d e f g h i j k l m n o p q r s t"; sleep 0.7; they to 1400,500 click type " and"; done_
ok "keys one after another go on as well"                             '[ $code = 0 ] && [ "$(field "$F" Town)" = abcdefghijklmnopqrst ] || { echo "$out"; echo "$(field "$F" Town)"; false; }'
p=$(spot "$F" Delete); : > form.log; agent click --id "$F" --x ${p%,*} --y ${p#*,}; sleep 0.2; read -r x y < <($D windows | awk -F'\t' -v w="$F" '$1==w{split($2,a,/[, x]/); print a[1], a[2]}'); they to $((x+300)),$((y-14)) down to $((x+300)),$((y+34)) up; done_
ok "they move the window: a point in it is not pressed blindly"       '[ $code = 1 ] && says CHANGED_MEANWHILE && [ ! -s form.log ] || { echo "$out"; cat form.log; false; }'
they to 1400,500 click; $D click --id "$F" --match Town >/dev/null; $D end > out; ok "at the end their window is in front again"          'grep -q "^FRONT $M" out && [ "$(printf %d "$(xprop -root _NET_ACTIVE_WINDOW | grep -oE "0x[0-9a-f]+" | head -1)")" = "$M" ]'
sleep 1; $D minimize --id "$M" >/dev/null; $D minimize --id "$F" >/dev/null

app drop; W=$(cat drop.id); a=$(spot "$W" Letter); a=${a:-200,200}; read -r gx gy gw < <($D windows | awk -F'\t' -v w="$W" '$1==w{split($2,a,/[, x]/); print a[1], a[2], a[3]}'); from="$((gx+gw/6)) $((gy+150))"; bin="$((gx+gw/2)) $((gy+150))"; to="$((gx+gw*5/6)) $((gy+150))"
carry(){ agent drag --id "$W" --x ${1% *} --y ${1#* } --x2 ${2% *} --y2 ${2#* }; }
for at in 0.9 1.1 1.3; do
  : > drop.log; carry "$from" "$to"; sleep $at; they nudge 25; sleep 0.6; mid=$(grep into drop.log); done_
  ok "a drag taken over after $at s drops nothing on the way, and is done after" '[ -z "$mid" ] && [ $code = 0 ] && [ "$(grep into drop.log)" = "into Folder" ] || { echo "in between: $mid"; echo "$out"; cat drop.log; false; }'
done
: > drop.log; carry "$from" "$to"; sleep 1.2; kill -TERM $t; done_; ok "a drag that is ended drops nothing either"  '[ $code != 0 ] && ! grep -q into drop.log || { echo "$out"; cat drop.log; false; }'
$D end >/dev/null; $D minimize --id "$W" >/dev/null

app plain; T=$(cat plain.id); $D move --id "$T" --x 60 --y 560 >/dev/null; $D focus --id "$M" >/dev/null; $D move --id "$M" --x 1100 --y 300 >/dev/null; $D begin >/dev/null; $D focus --id "$T" >/dev/null
was=$(cat mine.txt); agent type --id "$T" --text "$long"; sleep 1.2; they to 1400,500 click key End type " tea"; done_
ok "an app that tells nothing: goes on when they were elsewhere"      '[ $code = 0 ] && [ "$(cat plain.txt)" = "$long" ] && [ "$(cat mine.txt)" = "$was tea" ] || { echo "$out"; cat plain.txt; false; }'
agent type --id "$T" --text "$long"; sleep 1.2; they to 300,700 click; done_
ok "and stops when they pressed in it"                                '[ $code = 1 ] && says INTERRUPTED_MIDSEND || { echo "$out"; false; }'
$D end >/dev/null; kill $p_form $p_mine $p_drop $p_plain 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

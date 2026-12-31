#!/bin/bash
# The card of a question is dragged, pulled wider and taller, and folded to a bar, by the person only. tests/virtual.sh tests/card.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_PACE=quick
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
read -r sw sh < <(xdotool getdisplaygeometry); em=$((sw / 80 < sh / 48 ? sw / 80 : sh / 48)); [ $em -ge 14 ] || em=14; [ $em -le 44 ] || em=44; pad=$((em * 5 / 4)); tile=$((em * 12 / 5))
person(){ /usr/bin/python3 "$here/mouse.py" "$@"; }
got(){ wait $a; code=$?; out=$(cat out); }
where(){ eval "$(xdotool getwindowgeometry --shell "$Q")"; }
asks(){ : > out; "$@" > out 2>&1 & a=$!; local i; Q=; for i in $(seq 60); do Q=$(xdotool search --onlyvisible --name '^glowhand-question$' 2>/dev/null | head -1); [ -n "$Q" ] && break; sleep 0.1; done; [ -n "$Q" ] || { cat out; return 1; }; sleep 1; where; }
# the first line of the field of a question without choices, counted from its foot while it is empty; $1: so far from its left edge, in hundredths of an em
line=$((em * 13 / 10)); to(){ xdotool mousemove $((X + pad + em / 2 + $1 * em / 100)) $((top + line / 2 + ${2:-0} * line)); sleep 0.1; }
foot(){ top=$((Y + HEIGHT - pad * 3 / 4 - em - em * 3 / 4 - em / 2 - 3 * line)); }
write(){ asks $D ask --text "Who is coming?" --write "$@"; foot; to 100; person; sleep 0.2; }
press(){ person press "$1"; sleep 0.15; }
sends(){ press Return; got; }
is(){ [ $code = 0 ] && [[ $out == "ANSWER in their own words: \"$1\""* ]] || { echo "$out"; false; }; }
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; sleep 0.3; where; }
near(){ [ $(($1 - $2)) -le ${3:-4} ] && [ $(($2 - $1)) -le ${3:-4} ]; }
now(){ echo "$X,$Y $WIDTH x $HEIGHT"; }
picture(){ [ -z "$KEEP" ] || /usr/bin/python3 "$here/form_rows.py" $X $Y $WIDTH $HEIGHT $em "$KEEP/$1.png" >/dev/null; }
two=(--choice "The harbour (Recommended)=Quiet" --choice "The hill")
# free ground: between the first line and the buttons at the top
ground(){ echo "$((X + WIDTH / 2)),$((Y + pad / 2))"; }
$D begin "Book a table" >/dev/null 2>&1

asks $D ask --text "Where shall I book the table?" "${two[@]}"; x0=$X y0=$Y w0=$WIDTH h0=$HEIGHT; picture open
g=$(ground); they to $g down to $((${g%,*} - 200)),$((${g#*,} + 150)) up
ok "it goes along when they drag it"                    'near $X $((x0 - 200)) && near $Y $((y0 + 150)) && [ $WIDTH = $w0 ] || { echo "$x0,$y0"; now; false; }'
g=$(ground); they to $g down to 5,5 up; ok "and stays whole on the screen"  '[ $X -ge 0 ] && [ $Y -ge 0 ] && [ $X -le 4 ] && [ $Y -le 4 ] || { now; false; }'
g=$(ground); they to $g down to $((${g%,*} + 300)),$((${g#*,} + 200)) up; x1=$X y1=$Y
xdotool mousemove $(ground | tr , " ") mousedown 1 mousemove_relative 90 90 mouseup 1; sleep 0.3; where; ok "a program cannot move it"  '[ $X = $x1 ] && [ $Y = $y1 ] || { now; false; }'
they to $((X + WIDTH - 2)),$((Y + HEIGHT / 2)) down to $((X + WIDTH + 200)),$((Y + HEIGHT / 2)) up; w1=$WIDTH
ok "pulled at its side it is wider"                     'near $WIDTH $((w0 + 200)) 8 && [ $X = $x1 ] || { now; false; }'
they to $((X + 2)),$((Y + HEIGHT / 2)) down to $((X + 102)),$((Y + HEIGHT / 2)) up; ok "at the left one the right side stays"  'near $((X + WIDTH)) $((x1 + w1)) 8 && near $WIDTH $((w1 - 100)) 8 || { now; false; }'
they to $((X + WIDTH - 2)),$((Y + HEIGHT / 2)) down to $((X + 40)),$((Y + HEIGHT / 2)) up; ok "it is never too narrow to be read"  '[ $WIDTH -ge $((20 * em)) ] || { now; false; }'
xdotool key Escape; got; x2=$X y2=$Y w2=$WIDTH
asks $D ask --text "And when?" "${two[@]}"; ok "the next one comes where they put it, as wide"  'near $X $x2 && near $Y $y2 && near $WIDTH $w2 $em || { echo "$x2,$y2 $w2"; now; false; }'

fold(){ echo "$((X + WIDTH - pad * 3 / 4 - tile * 3 / 2)),$((Y + pad / 2 + tile / 2))"; }
h=$HEIGHT; they to $(fold) click; picture folded; f=$HEIGHT; ok "folded it is a bar"  '[ $f -lt $((4 * em)) ] && [ $f -lt $h ] && kill -0 $a || { now; false; }'
they to $((X + 3 * em)),$((Y + HEIGHT / 2)) down to $((X + 3 * em + 120)),$((Y + HEIGHT / 2 + 60)) up; ok "which can be dragged and stays one"  'near $X $((x2 + 120)) && [ $HEIGHT = $f ] || { now; false; }'
they to $((X + 3 * em)),$((Y + HEIGHT / 2)) click; ok "a click on it opens it again"  '[ $HEIGHT = $h ] || { now; false; }'
xdotool key Escape; got; ok "and nothing was answered by all that"  '[ $code = 1 ] && says DECLINED'

write; h=$HEIGHT; person keys "Ann"; they to $((X + WIDTH / 2)),$((Y + HEIGHT - 2)) down to $((X + WIDTH / 2)),$((Y + HEIGHT + 150)) up; picture tall
ok "pulled at the foot there is more room to write"  'near $HEIGHT $((h + 150)) 8 || { echo "$h"; now; false; }'
they to $(fold) click; they to $((X + 3 * em)),$((Y + HEIGHT / 2)) click; they to $((X + pad + 6 * em)),$((Y + HEIGHT / 2)) click; person keys " Lee"; sends; ok "what they wrote is kept while it is folded"  'is "Ann Lee"'
asks $D ask --text "Shall I send it?"; yh=$HEIGHT; they to $((X + WIDTH - em / 2 - tile * 3 / 2)),$((Y + em / 2 + tile / 2)) click; ok "a yes or no can be folded as well"  '[ $HEIGHT -lt $yh ] || { now; false; }'
they to $((X + 3 * em)),$((Y + HEIGHT / 2)) click; picture yesno; they to $((X + WIDTH - 5 * em)),$((Y + HEIGHT - 2 * em)) click; got; ok "and answered after that"  '[ $code = 0 ] && says YES'
$D end >/dev/null; echo "$pass passed, $fail failed"; [ $fail = 0 ]

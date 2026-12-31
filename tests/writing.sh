#!/bin/bash
# The field for words of their own, used as any field is: clicked into, moved in, marked, corrected. tests/virtual.sh tests/writing.sh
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
$D begin "Fill in the application" >/dev/null 2>&1

write; person keys "Ann Smth"; press "Left Left"; person keys "i"; sends
ok "the arrows move the cursor, and a letter goes there"        'is "Ann Smith"'
write; person keys "one two three"; press "Home"; person keys "a "; press "ctrl+Right Right"; person keys "b "; press End; person keys "!"; press "ctrl+Left ctrl+Left Delete"; sends
ok "Home, End, whole words, and Delete"                         'is "a one b wo three!"'
write; person keys "iiiiiiiiiiiiiiiiiiii"; to 5; person; sleep 0.2; person keys "X"; sends
ok "a click puts the cursor there: before the first letter"     'is "Xiiiiiiiiiiiiiiiiiiii"'
write; person keys "iiiiiiiiiiiiiiiiiiii"; to 200; person; sleep 0.2; person keys "X"; sends
ok "or in the middle"                                           '[[ $out =~ \"(i+)Xi+\" ]] && [ ${#BASH_REMATCH[1]} -ge 4 ] && [ ${#BASH_REMATCH[1]} -le 16 ] || { echo "$out"; false; }'
write; person keys "Budi is late"; to 50; person; person; sleep 0.2; person keys "Cleo"; sends; ok "twice on a word marks it" 'is "Cleo is late"'
write; person keys "Budi is late"; to 50; person; person; person; sleep 0.2; person keys "no"; sends; ok "three times marks all of it" 'is "no"'
write; person keys "Budi is late"; to 3000; person down; to 2; person up; sleep 0.2; person keys "ok"; sends; ok "drawn over, words are marked" 'is "ok"'
write; person keys "abcdef"; press "shift+Left shift+Left"; person keys "X"; press "ctrl+z"; press "End"; person keys "!"; sends; ok "Shift marks, and ctrl+z takes back" 'is "abcdef!"'
$D end >/dev/null; echo "$pass passed, $fail failed"; [ $fail = 0 ]

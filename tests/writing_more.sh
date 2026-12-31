#!/bin/bash
# The field for words of their own: copy and paste, long answers, several questions. The rest is in writing.sh. tests/virtual.sh tests/writing_more.sh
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

write; person keys "red blue"; press "shift+Home ctrl+x"; sleep 0.4; person keys "is "; press "ctrl+v"; press "ctrl+a ctrl+c"; sleep 0.4; press "End ctrl+v"; sends
ok "cut, copied and pasted"                                     'is "is red blueis red blue"'
ok "and what they copied can be pasted elsewhere"               '[ "$(timeout 3 xclip -selection clipboard -o)" = "is red blue" ]'
long="Father Budi aged 61 went to high school and drives a bus for the city; mother Sri aged 58 studied law and works at the court in town; "
write; before=$HEIGHT; at=$Y; person keys "$long"; person keys "$long"; person keys "$long"; sleep 0.3; where; import -window root grown.png 2>/dev/null; grown=$HEIGHT
press "ctrl+Home"; person keys "1"; press "Down"; person keys "2"; press "ctrl+End BackSpace"; person keys "3"; sends
ok "a long answer breaks into lines, and the card grows with it" '[ $grown -gt $before ] && [ $((Y + grown)) -le $sh ] && [ $Y -ge 0 ] || { echo "$before $grown at $Y of $sh"; false; }'
ok "up and down go by lines, and nothing is lost"               'plain=${out#*\"}; plain=${plain%\"*}; [[ $plain == 1Father* && $plain == *3 && $plain == *2* ]] && [ ${#plain} = $((3 * ${#long} + 2)) ] || { echo "${#plain} of $((3 * ${#long} + 2))"; echo "$out"; false; }'
write; person keys "one"; press "shift+Return"; person keys "two"; sends; ok "Shift+Enter begins a new line"  'is "one\\ntwo"'
write; person keys "abc"; xdotool key Left Left BackSpace; person keys "d"; sends; ok "what a program presses moves nothing" 'is "abcd"'
write --timeout 5; sleep 5; kill -0 $a && still=1; person keys "x"; sends; ok "who is in the field has time to think"  '[ "$still" = 1 ] && is x'
# --- with choices above it, where the field is one line ---
asks $D ask --text "Where?" --choice "The harbour" --choice "The hill"; fy=$((Y + HEIGHT - pad * 3 / 4 - em - em * 3 / 4 - tile / 2)); fx=$((X + pad + tile + em + em / 2))
xdotool mousemove $((fx + em)) $fy; person; sleep 0.2; person keys "At nns"; press "ctrl+Left"; person keys "A"; sends; ok "the same under choices" 'is "At Anns"'
# --- several, each its own ---
asks $D ask --text "Your father: name and job?" --write --text "And your mother?" --write; foot; to 100; person; sleep 0.2; person keys "Budi, driver\n"; sleep 1.6
Q=$(xdotool search --onlyvisible --name '^glowhand-question$' | head -1); where; foot; to 100; person; sleep 0.2; person keys "Sri, judge\n"; got
ok "several to write, one after the other"                      '[ $code = 0 ] && says "1 of 2" "\"Budi, driver\"" "2 of 2" "\"Sri, judge\""'
out=$($D ask --text "Who?" --write --choice a --choice b 2>&1); ok "choices or writing, not both"  'says OPTIONS_CONFLICT "nothing was asked"'
$D end >/dev/null; echo "$pass passed, $fail failed"; [ $fail = 0 ]

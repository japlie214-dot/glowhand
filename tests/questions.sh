#!/bin/bash
# Several questions in one go, one card after the other. tests/virtual.sh tests/questions.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_PACE=quick
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
read -r sw sh < <(xdotool getdisplaygeometry); em=$((sw / 80 < sh / 48 ? sw / 80 : sh / 48)); [ $em -ge 14 ] || em=14; [ $em -le 44 ] || em=44; pad=$((em * 5 / 4)); tile=$((em * 12 / 5))
person(){ /usr/bin/python3 "$here/mouse.py" "$@"; }
got(){ wait $a; code=$?; out=$(cat out); }
row(){ xdotool mousemove ${rows[$(($1 - 1))]}; sleep 0.1; person; sleep 0.1; }
send(){ local r=(${rows[-1]}); if [ "$1" = many ]; then xdotool mousemove $((X + WIDTH - pad - 2 * em)) $((Y + HEIGHT - pad * 3 / 4 - tile / 2)); else xdotool mousemove $((X + WIDTH - pad - 2 * em)) ${r[1]}; fi; sleep 0.1; person; }
# the next card, which is another window than the one before, and its rows; past the moment in which no click counts
card(){ local i was=$Q; Q=; for i in $(seq 80); do Q=$(xdotool search --onlyvisible --name '^glowhand-question$' 2>/dev/null | head -1); [ -n "$Q" ] && [ "$Q" != "$was" ] && break; Q=; sleep 0.1; done
  [ -n "$Q" ] || { cat out; return 1; }; sleep 1; eval "$(xdotool getwindowgeometry --shell "$Q")"; mapfile -t rows < <(/usr/bin/python3 "$here/form_rows.py" $X $Y $WIDTH $HEIGHT $em card.png); }
asks(){ : > out; "$@" > out 2>&1 & a=$!; card; }
out=$($D begin "Fill in the application" 2>&1); ok "begin says where a question goes" 'says "goes on their screen" "hand ask --text" "not into the chat"'
three=(--text "How good is your SQL?" --choice "Daily (Recommended)=Joins and windows" --choice "A little" --text "Which areas do you know?" --many --choice "Reports" --choice "Models" --choice "Pipelines" --text "And Git?" --choice "Basic" --choice "Every day")
asks $D ask "${three[@]}"; first=${#rows[@]}
if command -v tesseract >/dev/null; then out=$(tesseract card.png - --psm 6 2>/dev/null); ok "it says which of how many" 'says "1 of 3" "How good is your SQL"'; fi
row 1; card; second=${#rows[@]}; row 1; row 3; sleep 0.2; kept=$(cat out); kill -0 $a && alive=1; send many; card; row 2; got
ok "each has its own rows"                            '[ "$first $second ${#rows[@]}" = "3 4 3" ] || { echo "$first $second ${#rows[@]}"; false; }'
ok "an answer is told at once, while the next waits"  '[ "$alive" = 1 ] && [[ $kept == *"1 of 3 \"How good is your SQL?\" ANSWER A \"Daily\""* && $kept != *"2 of 3"* ]] || { echo "$kept"; false; }'
ok "and all of them, each with its question"          '[ $code = 0 ] && says "2 of 3 \"Which areas do you know?\" ANSWER A \"Reports\", C \"Pipelines\"" "3 of 3 \"And Git?\" ANSWER B \"Every day\"" && [ "$(grep -c ANSWER <<<"$out")" = 3 ]'
Q=; asks $D ask "${three[@]}"; row 2; card; xdotool key Escape; got; sleep 0.5
ok "they have enough: what they answered stands"      '[ $code = 1 ] && says "ANSWER B \"A little\"" DECLINED "1 of 3 were answered" && [ -z "$(xdotool search --onlyvisible --name "^glowhand-question$" 2>/dev/null)" ]'
Q=; asks $D ask --timeout 5 --text "One?" --choice a --choice b --text "Two?" --choice c --choice d; row 1; got; ok "nobody answers the next" '[ $code = 1 ] && says "ANSWER A" NO_ANSWER "1 of 2 were answered"'
none_shown(){ [ $code != 0 ] && [ -z "$(xdotool search --onlyvisible --name '^glowhand-question$' 2>/dev/null)" ]; }
none(){ [ $code != 0 ] && says "nothing was asked" && [ -z "$(xdotool search --onlyvisible --name '^glowhand-question$' 2>/dev/null)" ]; }
out=$($D ask --text "One?" --choice a --choice b --text "Two?" --choice c 2>&1); code=$?; ok "one of them cannot be asked: none is" 'none && says BAD_CHOICES'
out=$($D ask --text "One?" --choice a --choice b --text "Two?" 2>&1); code=$?;           ok "nor one without choices"          'none && says MISSING_OPTION'
out=$($D ask $(for i in 1 2 3 4 5 6 7; do echo "--text Q$i --choice a --choice b"; done) 2>&1); code=$?; ok "nor seven" 'none && says TOO_MANY_QUESTIONS'
out=$($D ask --text "Type your bank password and card number" --write 2>&1); code=$?;    ok "a password is not asked for"       'none_shown && says SECRET_ASKED "Nothing was asked"'
out=$($D ask --text "Who?" --write --text "And your PIN?" --write 2>&1); code=$?;         ok "nor as one of several"             'none_shown && says SECRET_ASKED'
out=$($D ask --text "Enter the code we sent you by SMS" --write 2>&1); code=$?;         ok "nor the code of a message"         'none_shown && says SECRET_ASKED'
out=$($D ask --text "Who?" --write --many 2>&1); code=$?;                                 ok "no boxes to tick without answers"  'none && says MISSING_OPTION'
asks $D ask --text "Which discount code do you want to use?" --write; xdotool key Escape; got; ok "a code for a discount is asked for" '! says SECRET_ASKED && says DECLINED'
Q=; asks $D ask --text "Where is your password kept?" --choice "In the browser" --choice "In my head"; n=${#rows[@]}; row 2; got; ok "about one can be asked, without a field to write it in" '[ $n = 2 ] && says "ANSWER B"'
out=$(printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | $D mcp | head -1); ok "the tool itself says where questions go, for a guide read long ago" 'says "with \`hand ask\`"'
$D end >/dev/null; echo "$pass passed, $fail failed"; [ $fail = 0 ]

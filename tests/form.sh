#!/bin/bash
# A question with answers to choose from, on the screen. tests/virtual.sh tests/form.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_PACE=quick
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
read -r sw sh < <(xdotool getdisplaygeometry); em=$((sw / 80 < sh / 48 ? sw / 80 : sh / 48)); [ $em -ge 14 ] || em=14; [ $em -le 44 ] || em=44; pad=$((em * 5 / 4)); tile=$((em * 12 / 5))
person(){ /usr/bin/python3 "$here/mouse.py" "$@"; }
# shows a form, and finds its rows: R1x R1y ... ; past the moment in which no click counts
asks(){ : > out; "$@" > out 2>&1 & a=$!; local i; Q=; for i in $(seq 60); do Q=$(xdotool search --onlyvisible --name '^glowhand-question$' 2>/dev/null | head -1); [ -n "$Q" ] && break; sleep 0.1; done
  [ -n "$Q" ] || { cat out; return 1; }; sleep 1; eval "$(xdotool getwindowgeometry --shell "$Q")"; mapfile -t rows < <(/usr/bin/python3 "$here/form_rows.py" $X $Y $WIDTH $HEIGHT $em card.png); }
got(){ wait $a; code=$?; out=$(cat out); }
row(){ xdotool mousemove ${rows[$(($1 - 1))]}; sleep 0.1; person; sleep 0.1; }
field(){ local r=(${rows[-1]}); xdotool mousemove $((r[0] + 6 * em)) ${r[1]}; sleep 0.1; person; sleep 0.2; }
send(){ local r=(${rows[-1]}); if [ "$1" = many ]; then xdotool mousemove $((X + WIDTH - pad - 2 * em)) $((Y + HEIGHT - pad * 3 / 4 - tile / 2)); else xdotool mousemove $((X + WIDTH - pad - 2 * em)) ${r[1]}; fi; sleep 0.1; person; }
/usr/bin/python3 "$here/jump.py" 2>/dev/null & p=$!; W=$($D find --title jump --timeout 30); $D wait --id "$W" >/dev/null; $D click --id "$W" --match First >/dev/null
three=(--choice "The harbour (Recommended)=Quiet, and ten minutes nearer" --choice "The hill=A view over the whole town" --choice "Neither")
# --- one answer ---
asks $D ask --text "Where shall I book the table?" "${three[@]}"
ok "a row for each answer, and one for their own"    '[ ${#rows[@]} = 4 ] || { printf "%s\n" "${rows[@]}"; false; }'
ok "it takes no keyboard focus"                      '[ "$(xdotool getactivewindow)" = "$W" ]'
if command -v tesseract >/dev/null; then out=$(tesseract card.png - --psm 6 2>/dev/null); ok "it can be read" 'says "Where shall I book" "The harbour" Recommended "ten minutes nearer" "The hill" "Something else"'; fi
row 2; got;                                           ok "the answer that is clicked"              '[ $code = 0 ] && says "ANSWER B \"The hill\""'
asks $D ask --text "Where?" "${three[@]}"; row 1; got; ok "the badge is no part of the answer"     'says "ANSWER A \"The harbour\"" && [[ $out != *ecommended* ]]'
asks $D ask --text "Where?" "${three[@]}"; field; person keys 'At Ann\bn, 7:30?\n'; got
ok "a short one in their own words, with Enter"       '[ $code = 0 ] && says "ANSWER in their own words: \"At Ann, 7:30?\""'
ok "then the keyboard is back where it was"           'person keys "back"; sleep 0.4; $D tree --id "$W" --match First | grep -q "back"'
asks $D ask --text "Where?" "${three[@]}"; send; field; person keys "Home"; send; got; ok "or with Send, which does nothing while it is empty" 'says "own words: \"Home\""'
asks $D ask --text "Where?" "${three[@]}"; field; printf 'two\nlines' | xclip -selection clipboard -i >/dev/null 2>&1; xdotool type "forged"; xdotool key Return; person keys "x\n"; got
ok "what a program types does not count"              'says "own words: \"x\""'
asks $D ask --text "Where?" "${three[@]}" --timeout 5; xdotool mousemove ${rows[0]} click 1; got
ok "nor what a program clicks"                        '[ $code = 1 ] && says NO_ANSWER "pressed by a program"'
asks $D ask --text "Where?" "${three[@]}"; xdotool key Escape; got; ok "Esc closes it without an answer"  '[ $code = 1 ] && says DECLINED "nothing was chosen"'
asks $D ask --text "Where?" "${three[@]}"; xdotool mousemove $((X + WIDTH - pad * 3 / 4 - tile / 2)) $((Y + pad / 2 + tile / 2)); person; got; ok "and so does the cross" 'says DECLINED'
asks $D ask --text "Where?" "${three[@]}" --timeout 6; field; for i in 1 2 3 4 5 6 7; do person keys "a"; sleep 0.8; done; person keys "\n"; got; ok "it stays while they write" 'says "own words: \"aaaaaaa\""'
# --- several ---
asks $D ask --text "Whom shall I invite?" --many --choice "Ann" --choice "Budi=back on Friday" --choice "Cleo" --choice "Dewi"
ok "five rows at most"                                '[ ${#rows[@]} = 5 ]'
send many; row 1; row 3; row 4; row 3; sleep 0.2; ok "still open after ticking" 'kill -0 $a'; send many; got
ok "the ticked ones, and not one that was unticked"   'says "ANSWER A \"Ann\", D \"Dewi\""'
asks $D ask --text "Whom?" --many --choice "Ann" --choice "Budi"; row 2; field; person keys "Eko"; send many; got
ok "ticked ones and their own words"                  'says "ANSWER B \"Budi\", in their own words: \"Eko\""'
# --- how long it waits: by the person's own devices, whatever a program presses ---
person; sleep 3; xdotool click 1; xdotool key shift; out=$($D doctor 2>&1); ok "what a program presses is not the person" '[[ $out =~ "last used "([0-9]+)" s ago; a question waits 120 s" ]] && [ ${BASH_REMATCH[1]} -ge 3 ] || { echo "$out"; false; }'
person; out=$($D doctor 2>&1);                        ok "their own mouse is"                      '[[ $out =~ "last used "([0-9]+)" s ago" ]] && [ ${BASH_REMATCH[1]} -le 2 ] || { echo "$out"; false; }'
# an agent's command has a time limit: the person's time to answer does not count
cat > call.py <<'P'
import json, subprocess, sys
r = lambda i, m, p: json.dumps({"jsonrpc": "2.0", "id": i, "method": m, "params": p}) + "\n"
print(subprocess.run([sys.argv[1], "mcp"], input=r(1, "initialize", {}) + r(2, "tools/call", {"name": "exec", "arguments": {"command": sys.argv[2], "timeout": 2500}}), capture_output=True, text=True).stdout)
P
asks /usr/bin/python3 call.py $D "hand ask --text Where --choice One --choice Two"; sleep 4; row 2; got
ok "a command is not ended while it asks"             'says "ANSWER B" && [[ $out != *"timed out"* ]]'
asks /usr/bin/python3 call.py $D "hand ask --text Where --choice One --choice Two; sleep 30"; sleep 3; row 1; got
ok "but is afterwards"                                'says "ANSWER A" "timed out"'
# --- what cannot be shown ---
out=$($D ask --text "Where?" --choice One 2>&1);      ok "one choice is none"                      'says BAD_CHOICES "two to four"'
out=$($D ask --text "Where?" --choice 1 --choice 2 --choice 3 --choice 4 --choice 5 2>&1); ok "five are too many" 'says BAD_CHOICES'
out=$($D ask --text "Where?" --many 2>&1);            ok "--many without choices"                  'says MISSING_OPTION "nothing was asked"'
kill $p
echo "$pass passed, $fail failed"; [ $fail = 0 ]

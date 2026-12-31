#!/bin/bash
# "Stay with me" in Right Hand: the button after a job, the green line, what the agent hears when it is its turn again, and letting go.
# tests/virtual.sh tests/stay_pane.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
mkdir -p "$HOME/.local/bin"; ln -s "$here/fake_claude.py" "$HOME/.local/bin/claude"; log=$HOME/fake.log; export HAND_REST=1
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
at(){ $D tree --id "$1" --compact --match "$2" 2>/dev/null | grep -v '^label' | grep -oE '" [0-9]+,[0-9]+' | tail -1 | tr -d '" '; }
until_(){ for _ in $(seq "${T:-40}"); do eval "$1" && return 0; sleep 0.2; done; return 1; }
says(){ want=$1; until_ '$D tree --id "$W" --full 2>/dev/null | tr "\n" " " | grep -qF -- "$want"' || { echo "without: $1"; $D tree --id "$W" | tail -14; return 1; }; }
press(){ want=$1; until_ '[ -n "$(at "$W" "$want")" ]'; they to "$(at "$W" "$1")" click; }
write(){ they to "$(at "$W" "Message to Right Hand")" click type "$1" key Return; }
lines(){ xwininfo -root -children | grep -c '"glowhand-glow".* \([0-9]*x3\|3x[0-9]*\)+'; }
heard(){ grep '^HEARD {"type": "user"' "$log" | tail -1; }
/usr/bin/python3 "$here/stay.py" 3 & app=$!; A3=$($D find --title "stay three" --timeout 20); $D move --id "$A3" --x 100 --y 100 >/dev/null; $D end >/dev/null
echo "'$D' begin 'A plan'; '$D' click --id $A3 --match 'With pictures'; '$D' end" > "$HOME/fake.job"
"$D" righthand > /dev/null 2>side.err; W=$($D find --title "Right Hand" --timeout 30); [ -n "$W" ] || { cat side.err; echo "FAIL the pane opens"; exit 1; }
write "What is on my list?"; says "bread & butter" >/dev/null; sleep 1
ok "after an answer in words there is nothing to stay with"  '[ -z "$(at "$W" "Stay with me")" ]'
write "a draft please"; says "The draft is there" >/dev/null
ok "after a job it offers to stay"                           'until_ "[ -n \"\$(at $W \"Stay with me\")\" ]"'
press "Stay with me"
ok "then it is the person's turn, and a green line says so"  'says "I do not watch" && says "Your turn" && until_ "[ \$(lines) = 4 ]" || { lines; false; }'
n=$(grep -c ^HEARD "$log"); $D shot --out s.png >/dev/null
ok "the line is on no picture, and comes back after it"      '/usr/bin/python3 -c "
import gi; gi.require_version(\"GdkPixbuf\",\"2.0\"); from gi.repository import GdkPixbuf as G
p=G.Pixbuf.new_from_file(\"s.png\"); d=p.get_pixels(); print(tuple(d[p.get_width()//2*p.get_n_channels()+i] for i in range(3)))" | tee dot | grep -qv "(64, 199, 115)" && until_ "xwininfo -name glowhand-glow | grep -q IsViewable" || { cat dot; false; }'
they to "$(at "$A3" Title)" click key End type " centre"; p=$(at "$A3" "Remove Honey"); they to "$p" click; sleep 1
ok "a click goes through to the window, and nobody is asked meanwhile" '! $D tree --id "$A3" | grep -q "about Honey" && [ "$(grep -c ^HEARD "$log")" = "$n" ]'
write "make the rest like this"
ok "the agent hears what is different, and then the words"   'until_ "heard | grep -q \"make the rest like this\"" && heard | grep -qE "It is your turn again.*centre.*put in.*gone: words .*Page about Honey.*make the rest like this" || { heard; false; }'
ok "the person sees what it heard, and the line is gone"     'says "It hears what is different" && [ "$(lines)" = 0 ]'
# what was kept to compare with is gone: of one window, and then altogether
k=$XDG_RUNTIME_DIR/glowhand/stay
sleep 1; write "a second draft"; press "Stay with me"; says "Let go" >/dev/null; rm "$k/$A3.png"; : > "$k/words-$A3"; press "Go on"
ok "what could not be compared is named, and who looks there" 'says "It is not known whether something is different" && says "stay three" && says ": its words could not be compared" && says "it is told to look there" && until_ "heard | grep -q \"NOT_KNOWN.*look at it yourself\"" && ! $D tree --id "$W" --full | grep -q "look at it yourself"'
sleep 1; write "a third draft"; press "Stay with me"; says "Let go" >/dev/null; rm "$k/list"; press "Go on"
ok "when nothing is left to compare with, the person hears that" 'says "What is different is not known this time" && until_ "heard | grep -q \"look first\"" || { heard | tail -c 600; false; }'
sleep 1; write "another draft"; press "Stay with me"; says "Let go" >/dev/null; press "Let go"
ok "let go: it is forgotten"                                 'says "I have forgotten" && until_ "[ ! -e $XDG_RUNTIME_DIR/glowhand/stay ]" && [ "$(lines)" = 0 ] && [ -z "$(at "$W" "Go on")" ]'
ok "nothing went wrong inside"                               '! grep -A6 Traceback "$XDG_RUNTIME_DIR/glowhand/righthand.err"'
kill $app $(mine "Right Hand: the person") 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

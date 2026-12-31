#!/bin/bash
# An agent that is stopped, or goes away, does not say `end`: the screen is the person's again all the same. tests/virtual.sh tests/stopped.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
until_(){ for _ in $(seq "${T:-40}"); do eval "$1" && return 0; sleep 0.2; done; return 1; }
G=$XDG_RUNTIME_DIR/glowhand
/usr/bin/python3 "$here/stay.py" 3 & app=$!; W=$($D find --title "stay three" --timeout 20)
case_(){ out=$(/usr/bin/python3 "$here/stopped_agent.py" "$D" "$W" "$1" 2>&1); }
case_ typing;  ok "stopped while it types: typing ends, and the glow goes"  'says "held True" "let go True" "dark True" "still True"'
ok "the list of jobs says so"                             '$D diary 2>&1 | tee list | grep -q "stopped in the middle" || { cat list; false; }'
case_ closed;  ok "its program ends between two steps"    'says "held True" "let go True" "dark True"'
case_ killed;  ok "its program is killed"                 'says "held True" "let go True" "dark True"'
case_ another; ok "another agent that works on keeps the glow" 'says "held True" "let go False" "dark False"'
$D end >/dev/null; until_ '! xwininfo -root -tree | grep -q "\"glowhand-glow\""'
out=$($D begin 2>&1; $D click --id "$W" --match "With pictures" 2>&1); ok "a new job begins as ever"  'says "CLICKED" && [ -e "$G/hold" ]'
$D end >/dev/null
# in Right Hand it can be stopped between two steps as well, when there is no command to call off
mkdir -p "$HOME/.local/bin"; ln -s "$here/fake_claude.py" "$HOME/.local/bin/claude"; export HAND_REST=1
echo "GLOWHAND_RIGHT=1 '$D' begin 'A plan'; GLOWHAND_RIGHT=1 '$D' click --id $W --match 'With pictures'" > "$HOME/fake.job"
"$D" righthand > /dev/null 2>side.err; P=$($D find --title "Right Hand" --timeout 30); [ -n "$P" ] || { cat side.err; echo "FAIL the pane opens"; exit 1; }
item(){ $D gone 2>/dev/null; gdbus call --session --dest org.glowhand.RightHand --object-path /StatusNotifierItem --method "$1" "${@:2}" >/dev/null; }
# the pane goes out of the way of its own hands: a click on the icon brings it back, as for a person
pane(){ $D windows | grep -q "Right Hand" || item org.kde.StatusNotifierItem.Activate 1500 10 >/dev/null; P=$($D find --title "Right Hand" --timeout 10); }
at(){ $D tree --id "$P" --compact --match "$1" 2>/dev/null | grep -v '^label' | grep -oE '" [0-9]+,[0-9]+' | tail -1 | tr -d '" '; }
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
say(){ pane; until_ '[ -n "$(at "Message to Right Hand")" ]'; they to "$(at "Message to Right Hand")" click type "$1" key Return; }
hold(){ [ -e "$G/hold" ]; }
say "hold on"; until_ hold; sleep 2; held=$(hold && echo yes); pane; until_ '[ -n "$(at Stop)" ]'; they to "$(at Stop)" click; s=$(date +%s%N)
until_ '! hold'; took=$((($(date +%s%N)-s)/1000000))
ok "Right Hand, stopped while it thinks: the screen is free at once" '[ "$held" = yes ] && ! hold && [ $took -lt 2500 ] || { echo "held before: $held, $took ms"; $D tree --id "$P" --compact | tail; false; }'
sleep 1; n=$(grep -c "^HEARD {\"type\": \"user\"" "$HOME/fake.log"); say "a draft please"; until_ '[ "$(grep -c "^HEARD {\"type\": \"user\"" "$HOME/fake.log")" -gt "$n" ]'; until_ hold; held=$(hold && echo yes)
ok "and when its turn is over without a word"             '[ "$held" = yes ] && until_ "! hold" || { echo "held before: $held"; false; }'
ok "nothing went wrong inside"                            '! grep -A6 Traceback "$G/righthand.err"'
kill $app $(mine "Right Hand: the person") 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

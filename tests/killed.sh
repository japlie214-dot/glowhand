#!/bin/bash
# A command that is killed while it waits for the person leaves nothing behind that takes their next move for something else. tests/virtual.sh tests/killed.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_REST=2 HAND_PACE=quick; run=$XDG_RUNTIME_DIR/glowhand
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
until_(){ local i; for i in $(seq 40); do eval "$1" && return 0; sleep 0.1; done; return 1; }
/usr/bin/python3 "$here/desk.py" form 2>/dev/null & p=$!; F=$($D find --title form --timeout 30)
$D begin "Put Rosa on the list" >/dev/null; until_ '[ ! -e $run/turn ]'
for how in "draw --id $F --mark Save=Press_this --wait" "ask --text Shall_I_save_it?" "ask --text Who? --write"; do
  sleep 2.5; $D $how > out 2>&1 & c=$!
  until_ '[ -e $run/asking ]'; sleep 0.5; they nudge 40; sleep 0.4
  ok "${how%% -*}: while it waits, a move of theirs is their answer"      '[ ! -e $run/turn ] && kill -0 $c || { cat out; false; }'
  kill -9 $c; wait $c 2>/dev/null; sleep 1.2; they nudge 60
  ok "${how%% -*}: once it was killed, a move of theirs is their turn"    'until_ "[ -e $run/turn ]" || { ls $run; false; }'
  $D draw --clear >/dev/null 2>&1; until_ '[ ! -e $run/turn ]'
done
$D end >/dev/null; kill $p 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

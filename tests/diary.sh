#!/bin/bash
# The day after: every job is written down, with its own steps and files, and nothing that anybody typed. tests/virtual.sh tests/diary.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
B=$HOME/.local/state/glowhand/diary
agent(){ /usr/bin/python3 "$here/steps.py" "$D" "$1" > "$1.out" 2>&1; }
# one that is still there after its last step, as an agent that thinks: only then the job goes on
stays(){ HAND_STAYS=$PWD/$1.go /usr/bin/python3 "$here/steps.py" "$D" "$1" > "$1.out" 2>&1 & for _ in $(seq 100); do [ -e "$1.go" ] && return; sleep 0.1; done; echo "$1 did not get there"; cat "$1.out"; }
say(){ out=$($D diary "$@" 2>&1); }
no(){ local w; for w in "$@"; do ! grep -qF -- "$w" <<<"$out" || { echo "there: $w"; return 1; }; done; }
yes_(){ local w; for w in "$@"; do grep -qF -- "$w" <<<"$out" || { echo "without: $w"; return 1; }; done; }
say; ok "before the first job it says that there is none"          'yes_ "NO_JOBS" || { echo "$out"; false; }'
/usr/bin/python3 "$here/desk.py" form 2>/dev/null & p=$!; F=$($D find --title form --timeout 30); $D wait --id "$F" >/dev/null
cat > one <<X
{"description": "Open the letter", "next": "Write the letter; save it", "command": "hand begin 'Write a letter to Rosa'; hand launch -- mousepad $PWD/rosa.txt; hand find --title rosa.txt > one.id"}
{"description": "Write the letter", "command": "hand type --id \$(cat one.id) --text 'the moonlight sonata'"}
{"description": "Save it", "command": "hand key --id \$(cat one.id) --keys ctrl+s; hand end"}
X
cat > two <<X
{"description": "Write the name", "next": "Save the form", "command": "hand begin 'Put Rosa on the list'; hand type --id $F --match Name --text 'Rosa Lind'"}
{"description": "Look for a thing that is not there", "command": "hand click --id $F --match Nosuch"}
{"description": "Finish and end session", "command": "hand end"}
X
agent one; agent two; sleep 2; say
ok "two jobs in a row, each with its own steps and no others"      '[ "$(grep -cE "^[0-9]{2}:[0-9]{2}  " <<<"$out")" = 2 ] && [ "$(grep -c "Write the letter" <<<"$out")" = 1 ] && [ "$(sed -n "/on the list/,\$p" <<<"$out" | grep -cE "^ +- ")" -le 3 ] || { echo "$out"; false; }'
ok "with the day, and the file that was written"                   'yes_ "Today, $(date "+%A %-d %B %Y")" "file $PWD/rosa.txt (as it was left)" || { echo "$out"; cat one.out; false; }'
ok "what did not work is not passed off as done"                   'yes_ "not done: Look for a thing" || { echo "$out"; false; }'
ok "nothing that was typed is in it, and only they can read it"    '! grep -qiE "moonlight|Rosa Lind" "$B" && [ "$(stat -c %a "$B")" = 600 ] || { cat "$B"; stat -c %a "$B"; false; }'
rm rosa.txt; say --match letter
ok "one job is found by a word, and a file that is gone is told"   'yes_ "Write a letter" "rosa.txt (not there any more)" && no "on the list" || { echo "$out"; false; }'
# what is done after the end without a new job is not part of it
$D click --id "$F" --match Name >/dev/null 2>&1; kill $(mine "__glow"); sleep 0.5; say
ok "what comes after the end does not change it"                   '[ "$(grep -cE "^[0-9]{2}:[0-9]{2}  " <<<"$out")" = 2 ] && no "without an end" || { echo "$out"; false; }'
# what they told and changed is theirs
cat > three <<X
{"description": "Write the name", "command": "hand begin 'Fill in the list'; hand type --id $F --match Name --text 'Ada'"}
X
stays three; printf 'done\tYou said: call the doctor about the rash\ndone\tYou changed Name to Beatrix\n' >> "$XDG_RUNTIME_DIR/glowhand/work"
cat > four <<X
{"description": "Look at the form", "command": "hand begin 'Another job'; hand windows"}
X
stays four; sleep 1; say
ok "a job that nobody ended is there, and said to be"              'yes_ "Fill in the list" "the agent left it without an end" || { echo "$out"; false; }'
ok "that they told or changed something is there, not what"        'yes_ "You told the agent something" "You changed Name" && ! grep -qiE "rash|Beatrix" "$B" || { cat "$B"; false; }'
xdotool key Escape; sleep 0.2; xdotool key Escape; for _ in $(seq 40); do sleep 0.3; say; grep -q "you stopped it" <<<"$out" && break; done
ok "one that they stopped says so"                                 'grep -q "Another job (.*you stopped it" <<<"$out" || { echo "$out"; false; }'
$D diary off >/dev/null; was=$(cat "$B"); agent two; sleep 1.5
ok "switched off, nothing is added"                                '[ "$(cat "$B")" = "$was" ] || { cat "$B"; false; }'
$D diary on >/dev/null; $D diary forget >/dev/null; say; ok "and it can be forgotten" '[ ! -e "$B" ] && yes_ "NO_JOBS" || { echo "$out"; false; }'
rm -f three.go four.go; kill $p; echo "$pass passed, $fail failed"; [ $fail = 0 ]

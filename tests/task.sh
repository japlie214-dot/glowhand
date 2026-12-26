#!/bin/bash
# `hand task`: saved scripts as small apps, on the command line and through their window. tests/virtual.sh tests/task.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
work=$HOME/work; mkdir -p "$work/out"; cd "$work" || exit 1
cat > card.sh <<'S'
#!/bin/bash
# task: Greeting cards
# about: Writes a card for each person
# ask who "Name" text
# ask day "Day" date = 2026-12-25
# ask to "Save into" folder
# ask how "Style" choice Plain | Fancy = Plain
# ask loud "In capitals" yesno = no
# check: grep -q . "$to/$who.txt"
set -eu
[ "$1" = "$who" ]
echo "$who" >> "$to/calls"
[ "$who" != Bad ] || { echo "nobody is called Bad" >&2; exit 1; }
[ "$who" != Liar ] || exit 0
[ "$who" != Slow ] || sleep 5
echo "$how $loud $day" > "$to/$who.txt"
echo "RESULT Card=$who.txt"
echo "=wrote $who"
S
out=$($D task add card.sh 2>&1)
ok "a script is saved, and is in the menu"                '[[ $out == ADDED* ]] && grep -q "^Name=Greeting cards" ~/.local/share/applications/glowhand-greeting-cards.desktop || { echo "$out"; false; }'
ok "its menu entry is a valid one, and is found"          '{ ! command -v desktop-file-validate >/dev/null || desktop-file-validate ~/.local/share/applications/glowhand-greeting-cards.desktop; } && $D apps --match Greeting | grep -q Greeting'
out=$($D task run greeting-cards to=/no/such day=2026-02-30 how=odd 2>&1); r=$?
ok "all wrong answers are told at once, nothing starts"   '[ $r != 0 ] && [[ $out == *"Name is missing"*Day*"Save into"*Style* ]] && [ ! -e out/calls ] || { echo "$out"; false; }'
out=$($D task run greeting-cards "Name=Zoë \$HOME" to="$work/out" how=fancy loud=on 2>&1); r=$?
ok "one run, with odd letters, proved by its check"       '[ $r = 0 ] && [[ $out == *"DONE \"Greeting cards\""* ]] && grep -qx "Fancy yes 2026-12-25" "out/Zoë \$HOME.txt" || { echo "$out"; false; }'
out=$($D task run greeting-cards who=Liar to="$work/out" 2>&1); r=$?
ok "a script that ends well but did nothing has failed"   '[ $r != 0 ] && [[ $out == *FAILED*check* ]] || { echo "$out"; false; }'

printf '#!/bin/bash\n# task: Own\n# check: "$HAND" windows >/dev/null\n"$HAND" windows >/dev/null && echo "there: $(basename "$HAND")"\n' > own.sh; $D task add own.sh >/dev/null 2>&1
out=$(env -u HAND $D task run own 2>&1); r=$?; $D task remove own >/dev/null 2>&1
ok "a script finds this program as \$HAND, whoever started it" '[ $r = 0 ] && [[ $out == *DONE*there:* ]] || { echo "$out"; false; }'

# a table, with semicolons, a column the task does not know, and a name twice
rm -f out/calls; printf 'Name;Phone;style\nAnn;1;plain\n"Bo; Li";2;Fancy\nBad;3;\nAnn;1;plain\n' > people.csv
out=$($D task run greeting-cards --table people.csv to="$work/out" 2>&1); r=$?
R=$work/"people - results.csv"
ok "a table: each row once, the bad one named"            '[ $r != 0 ] && [[ $out == *"3 of 4 rows done, 1 failed, 0 not begun"* ]] && [ "$(wc -l < out/calls)" = 4 ] || { echo "$out"; cat out/calls; false; }'
ok "the results keep the columns, and add what came of it" 'grep -q "Name,Phone,style,Card,Result" "$R" && grep -q "\"Bo; Li\",2,Fancy,\"Bo; Li.txt\",done" "$R" && grep -q "nobody is called Bad" "$R" || { cat "$R"; false; }'
ok "nothing in them runs as a formula"                    'grep -q "'"'"'=wrote" "$R" && ! grep -q ",=wrote" "$R" || { cat "$R"; false; }'
out=$($D task run greeting-cards --table people.csv to="$work/out" 2>&1); r=$?
ok "the same again does nothing twice"                    '[ $r != 0 ] && [[ $out == *NOTHING_LEFT* ]] && [ "$(wc -l < out/calls)" = 4 ] || { echo "$out"; false; }'
printf 'Name;Phone;style\nAnn;1;plain\n"Bo; Li";2;Fancy\nGus;3;\nAnn;1;plain\nEve;5;\n' > people.csv
$D task run greeting-cards --table people.csv to="$work/out" >/dev/null 2>&1; r=$?
ok "a row put right and a new one: only those run"        '[ $r = 0 ] && [ "$(tail -2 out/calls | tr "\n" " ")" = "Gus Eve " ] && [ "$(wc -l < out/calls)" = 6 ] || { cat out/calls; false; }'


# the same table somewhere else is the same work
mkdir -p moved; cp people.csv moved/clients.csv; rm -f out/calls
out=$($D task run greeting-cards --table moved/clients.csv to="$work/out" 2>&1); r=$?
ok "a copy of a table knows what was done"                '[ $r != 0 ] && [[ $out == *NOTHING_LEFT* ]] && [ ! -e out/calls ] || { echo "$out"; false; }'
printf 'Name\nAda\nBad\n' > first.csv; $D task run greeting-cards --table first.csv to="$work/out" >/dev/null 2>&1; mv first.csv moved/second.csv; rm -f out/calls
out=$($D task run greeting-cards --table moved/second.csv to="$work/out" --plan 2>&1); $D task run greeting-cards --table moved/second.csv to="$work/out" >/dev/null 2>&1
ok "a moved one does not repeat a row that failed"        '[[ $out == *"0 to do, 1 done, 1 failed"* ]] && [ ! -e out/calls ] || { echo "$out"; false; }'
$D task run greeting-cards --table moved/second.csv to="$work/out" --again failed >/dev/null 2>&1; printf 'Name\nAda\nBea\n' > moved/second.csv
$D task run greeting-cards --table moved/second.csv to="$work/out" >/dev/null 2>&1
ok "and goes on with it, its results beside it"           '[ "$(tr "\n" " " < out/calls)" = "Bad Bea " ] && grep -q "^Bea,.*,done" "moved/second - results.csv" || { cat out/calls; ls moved; false; }'
printf 'Name\nAda\nCy\n' > other.csv; rm -f out/calls; $D task run greeting-cards --table other.csv to="$work/out" >/dev/null 2>&1
ok "another table that shares a row is work of its own"   '[ "$(tr "\n" " " < out/calls)" = "Ada Cy " ] || { cat out/calls; false; }'
cat > quiet.sh <<'S'
#!/bin/bash
# task: Quiet end
# ask who "Name" text
set -eu
trap '"$HAND" end' EXIT
"$HAND" begin >/dev/null
"$HAND" key --keys Shift_L >/dev/null 2>&1 || true
sleep 1.5   # long enough for a film of it
echo "wrote $who"
S
$D task add quiet.sh >/dev/null 2>&1
printf 'Name\nAda\n' > quiet.csv; $D task run quiet-end --table quiet.csv >/dev/null 2>&1; $D task remove quiet-end >/dev/null
ok "what a script said, not that the glow went off"       'grep -q "^Ada,.*done.*,wrote Ada," "quiet - results.csv" && ! grep -qE "RELEASED|NOTE" "quiet - results.csv" || { cat quiet.sh "quiet - results.csv"; false; }'

# stopped, cut off, and going on
rm -f out/calls; printf 'Name\nOne\nSlow\nTwo\n' > slow.csv
$D task run greeting-cards --table slow.csv to="$work/out" > log 2>&1 & p=$!
for _ in $(seq 100); do grep -q Slow out/calls 2>/dev/null && break; sleep 0.1; done
out=$($D task run greeting-cards --table slow.csv to="$work/out" 2>&1); ok "the same table twice at a time is refused" '[[ $out == *TASK_RUNS_ALREADY* ]] || { echo "$out"; false; }'
kill -TERM $p; wait $p; r=$?
ok "stop: the row that runs is finished, no new one"      '[ $r = 130 ] && [ -s out/Slow.txt ] && grep -q "2 of 3 rows done, 0 failed, 1 not begun" log && ! grep -q Two out/calls || { cat log; false; }'
$D task run greeting-cards --table slow.csv to="$work/out" >/dev/null 2>&1
ok "and it goes on where it was"                          '[ "$(tr "\n" " " < out/calls)" = "One Slow Two " ] || { cat out/calls; false; }'
rm -f out/calls; printf 'Name\nSlow\nTen\n' > cut.csv
$D task run greeting-cards --table cut.csv to="$work/out" > log 2>&1 & p=$!
for _ in $(seq 100); do grep -q Slow out/calls 2>/dev/null && break; sleep 0.1; done
kill -KILL $p; wait $p 2>/dev/null; sleep 1
ok "killed outright, its script stops as well"            '! pgrep -u "$(id -u)" -f "$HOME/.local/share/glowhand/tasks/greeting-cards.sh" >/dev/null'
out=$($D task run greeting-cards --table cut.csv to="$work/out" --plan 2>&1)
ok "the row it was in counts as cut off, not as done"     '[[ $out == *"2 rows: 1 to do, 0 done, 0 failed, 1 cut off"* ]] || { echo "$out"; false; }'
$D task run greeting-cards --table cut.csv to="$work/out" >/dev/null 2>&1
ok "and is not done again by itself"                      '[ "$(tr "\n" " " < out/calls)" = "Slow Ten " ] || { cat out/calls; false; }'
rm -f out/calls; printf 'Name\nBad\nBad\nBad\nBad\nLast\n' > bad.csv
out=$($D task run greeting-cards --table bad.csv to="$work/out" 2>&1)
ok "three failures in a row end it"                       '[ "$(wc -l < out/calls)" = 3 ] && [[ $out == *"2 not begun"* ]] || { echo "$out"; false; }'

# two tasks at the same time take turns
printf '#!/bin/bash\necho in >> %s/turns; sleep 0.7; echo out >> %s/turns\n' "$work" "$work" > turn.sh; chmod +x turn.sh
$D run --quiet -- ./turn.sh >/dev/null 2>&1 & a=$!; $D run --quiet -- ./turn.sh >/dev/null 2>&1 & b=$!; wait $a $b
ok "two runs do not mix their steps"                      '[ "$(tr "\n" " " < turns)" = "in out in out " ] || { cat turns; false; }'

# the window
$D begin >/dev/null; rm -f out/calls
(~/.local/share/glowhand/hand task open greeting-cards > win.log 2>&1) & W=$($D find --title "Greeting cards" --timeout 20); $D wait --id "$W" --text "Still to answer" --timeout 10 >/dev/null
ok "the window asks, and says what is still to answer"    'x=$($D tree --id "$W"); [[ $x == *"Name is missing"* && $x == *"Save into is missing"* ]] || { echo "$x"; cat win.log; false; }'
out=$($D fill --id "$W" "Name=Win" "Save into=$work/out" "Style=Fancy" 2>&1); sleep 1
ok "its fields and its list can be filled and read back"  '[[ $out == *"FILLED 3"* ]] || { echo "$out"; false; }'
$D click --id "$W" --match Start --role button --timeout 5 >/dev/null 2>&1; $D wait --id "$W" --text "Done" --timeout 20 >/dev/null 2>&1
ok "it runs from the window, and says so"                 'grep -q "^Fancy no" out/Win.txt && $D tree --id "$W" | grep -q "Done" || { $D tree --id "$W"; cat win.log; false; }'
[ -z "${HAND_SHOTS:-}" ] || $D shot --id "$W" --out "$HAND_SHOTS/window.png" >/dev/null
$D close --id "$W" >/dev/null 2>&1; $D end >/dev/null
out=$($D task remove greeting-cards 2>&1)
ok "removed: gone from the menu and the list"             '[ ! -e ~/.local/share/applications/glowhand-greeting-cards.desktop ] && [[ $($D task list) == *NONE* ]] || { echo "$out"; false; }'
# a session writes its copy of the program only for tasks that are there
for t in $($D task list 2>/dev/null | grep -oE '^[a-z0-9-]+'); do $D task remove "$t" >/dev/null 2>&1; done; copy=$HOME/.local/share/glowhand/hand; mkdir -p "${copy%/*}/tasks"; echo other > "$copy"
$D mcp < /dev/null >/dev/null 2>&1; now=$(head -c 5 "$copy"); $D task add quiet.sh >/dev/null 2>&1; echo other > "$copy"; $D mcp < /dev/null >/dev/null 2>&1
ok "with no task saved, the copy of the program is left"  '[ "$now" = other ] && cmp -s "$copy" "$(readlink -f "$D")-x86_64" || { echo "$now"; ls -la "${copy%/*}"; $D task list; false; }'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

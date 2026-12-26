#!/bin/bash
# `hand task at`: saved tasks that run by themselves, and rows side by side. tests/virtual.sh tests/timer.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
work=$HOME/work; mkdir -p "$work" "$tmp/bin"; cd "$work" || exit 1; T=$HOME/.local/share/glowhand; U=$HOME/.config/systemd/user
# the system's timers are not there on a private screen: this one writes down what it is told
cat > "$tmp/bin/systemctl" <<S
#!/bin/bash
echo "\$*" >> $work/told; echo "\$XDG_RUNTIME_DIR" > $work/where
[ ! -e $work/broken ] || { echo "no bus" >&2; exit 1; }
[[ "\$*" != *enable*timer || ! -e $work/refuses ]] || [[ "\$*" == *disable* ]] || { echo "bad unit" >&2; exit 1; }
[[ "\$*" != *NextElapse* ]] || echo "Sun 2027-01-03 07:00:00 WIB"
S
printf '#!/bin/bash\nprintf "%%s|" "$@" >> %s/notes; echo >> %s/notes\n' "$work" "$work" > "$tmp/bin/notify-send"; chmod +x "$tmp/bin/"*; export PATH=$tmp/bin:$PATH
cat > note.sh <<'S'
#!/bin/bash
# task: Daily 100% note
# ask who "Name" text
# ask day "Day" date = today
# ask to "Save into" folder = /tmp
# check: test -x "$HAND" && test -s "$to/$who.txt"
"$HAND" windows >/dev/null || exit 1
[ "$who" != Bad ] || { echo "nobody is called Bad" >&2; exit 1; }
echo "$day ${GLOWHAND_PRIVATE:-0}" >> "$to/$who.txt"
echo "wrote $who"
S
$D task add note.sh >/dev/null 2>&1; S=daily-100-note
has(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out"; return 1; }; done; }
out=$($D task at $S soon who=Ann day=today to=. 2>&1);            ok "a time that is not understood says what is"    'has NOT_A_TIME "weekdays 08:30" "nothing was changed" && [ ! -e "$U" ]'
out=$($D task at $S "every day 07:00" day=today 2>&1);            ok "answers that do not fit are told, nothing is set" 'has "Name is missing" && [ ! -e "$U" ]'
out=$($D task at $S "weekdays 08:30" who='Ann $HOME "x"' day=today to=. 2>&1)
ok "it is set, with the next time and where it works"            'has TIMER_SET "weekdays at 08:30" "next Sun 2027-01-03" "second screen" "at $S off" && grep -q "enable --now glowhand-$S.timer" told'
ok "the system would take the files as they are"                 'cp "$U"/* . && { ! command -v systemd-analyze >/dev/null || [ -z "$(systemd-analyze --user verify ./glowhand-$S.timer ./glowhand-$S.service 2>&1 | grep -F "glowhand-$S")" ]; } || { systemd-analyze --user verify ./glowhand-$S.*; cat "$U"/*; false; }'
ok "the answers are kept for the user only"                      '[ "$(stat -c %a "$T/tasks/$S.when")" = 600 ] && ! grep -rq Ann "$U"'
# as the system starts it: without $HAND, which the tests have
eval "run_it(){ env -u HAND $(sed -n 's/^ExecStart=//p' "$U/glowhand-$S.service"); }"
out=$(run_it 2>&1); r=$?
ok "it runs on the second screen, with odd letters and the day of now" '[ $r = 0 ] && [ "$(cat "$work/Ann \$HOME \"x\".txt")" = "$(date +%F) 1" ] || { echo "$out"; ls; false; }'
ok "the screen it started for this is gone again"                '[ "$($D screen status)" = DOWN ]'
ok "it is told, once, where the person is"                       '[ "$(wc -l < notes)" = 1 ] && grep -q "Daily 100% note: done|wrote Ann" notes || { cat notes; false; }'
out=$($D task at $S; $D task list);                              ok "when, when next, and what came of it last" 'has "runs weekdays at 08:30" "next Sun" "last $(date +%F)" "done: wrote Ann"'
$D task at $S "every 30 minutes" who=Bad day=yesterday to=. >/dev/null 2>&1; rm -f notes; run_it >/dev/null 2>&1; run_it >/dev/null 2>&1
ok "the same trouble every half hour is told once"               '[ "$(wc -l < notes)" = 1 ] && grep -q "failed|failed: nobody is called Bad" notes || { cat notes; false; }'
printf 'Name\nEve\nGus\n' > list.csv; rm -f notes; $D task at $S 7:00 day=today to=. --table list.csv >/dev/null 2>&1; run_it >/dev/null 2>&1; echo Ida >> list.csv; run_it >/dev/null 2>&1; n=$(wc -l < notes); run_it > last 2>&1; r=$?
ok "a table: only its new rows, and nothing new is no trouble"   '[ $r = 0 ] && grep -q "nothing new" last && [ "$n$(wc -l < notes)$(cat Eve.txt Gus.txt Ida.txt | wc -l)" = 223 ] || { cat last notes; false; }'
touch refuses; out=$($D task at $S "every hour" who=A day=today to=. 2>&1); rm refuses
ok "one the system refuses is taken away again"                  'has NO_TIMERS "bad unit" && [ -z "$(ls "$U")" ] && [[ $($D task at $S) == NO_TIMER* ]]'
$D task at $S "every hour" who=A day=today to=. >/dev/null; touch broken; out=$($D task at $S "7:00" who=A day=today to=. 2>&1); rm broken
ok "without systemd that is said, and what was set stays"        'has NO_TIMERS "no bus" crontab && [ -e "$U/glowhand-$S.timer" ]'
printf '#!/bin/bash\n# task: 日報\necho x\n' > jp.sh; $D task add jp.sh >/dev/null 2>&1; out=$($D task at 日報 "monthly last 18:00" 2>&1)
ok "a name in other letters"                                     'has TIMER_SET "the last day of every month" && [ "$(ls "$U" | LC_ALL=C grep -vc "^[a-z0-9.-]*$")" = 0 ] && $D task due 日報 | grep -q DONE'
ok "every calendar is one the system knows"                      '! command -v systemd-analyze >/dev/null || ( for w in "7:00" "weekends 09:00" "mon, thu 09:00" "monthly 31 09:00" "monthly last 18:00" "every 5 minutes" "every 12 hours" hourly; do $D task at 日報 "$w" >/dev/null && systemd-analyze calendar "$(sed -n s/^OnCalendar=//p "$U"/glowhand-????????????????.timer)" >/dev/null || { echo "$w"; exit 1; }; done )'
$D task remove 日報 >/dev/null 2>&1
out=$($D screen -- hand task at $S "weekdays 06:45" who=A to=. 2>&1; echo; $D screen -- bash -c 'readlink -f "$(command -v hand)"'; $D screen stop)
ok "set from the second screen: with the person's timers, by this very program" 'has TIMER_SET "$(readlink -f "$D")" && [ "$(cat where)" = "$XDG_RUNTIME_DIR" ] || { cat where; false; }'

# rows side by side
cat > side.sh <<'S'
#!/bin/bash
# task: Side
# screen: none
# at once: 3
# ask n "N" text
set -e
echo "in $n" >> log; sleep 1; echo "out $n" >> log
[ "$n" != 2 ] || exit 1
[ "$n" != shot ] || "$HAND" shot
[ "$n" != screen ] || "$HAND" screen -- true
exit 0
S
sed "s|>> log|>> $work/log|g" -i side.sh; $D task add side.sh >/dev/null 2>&1
printf 'N\n1\n2\n3\n4\n5\n6\n' > six.csv; s=$(date +%s%N); out=$($D task run side --table six.csv 2>&1); ms=$((($(date +%s%N) - s) / 1000000))
ok "three rows at a time, each once, and in order in the results" 'has "5 of 6 rows done, 1 failed, 0 not begun" && [ $ms -lt 4500 ] && [ "$(sort log | uniq | wc -l)$(head -3 log | grep -c in)" = 123 ] && [ "$(cut -d, -f1 "six - results.csv" | tr -d "\r\n\357\273\277")" = N123456 ] || { echo "$out $ms"; cat log; false; }'
for x in shot screen; do out=$($D task run side n=$x 2>&1); ok "a task without a screen is held to it: $x" 'has FAILED NEEDS_SCREEN'; done
printf 'N\n' > many.csv; seq 11 30 >> many.csv; $D task run side --table many.csv > cut 2>&1 & p=$!; sleep 1.6; kill -TERM $p; wait $p; r=$?
ok "stopped: those that run are finished, no new ones"           '[ $r = 130 ] && [ "$(grep -cE "in [1-3][0-9]" log)" = "$(grep -cE "out [1-3][0-9]" log)" ] && grep -q "0 failed, [0-9]* not begun" cut || { cat cut; false; }'
sed '/^# screen/d' side.sh > wrong.sh; out=$($D task add wrong.sh 2>&1); ok "rows that need the screen cannot share it" 'has BAD_TASK "# screen: none"'

# the window
$D begin >/dev/null; export HAND_PACE=quick; printf '{"who":"Win","day":"%s","to":"%s"}' "$(date +%F)" "$work" > "$T/tasks/$S.answers"; $D task at $S off >/dev/null
("$T/hand" task open $S > win.log 2>&1) & W=$($D find --title "Daily 100% note" --timeout 20); $D wait --id "$W" >/dev/null
$D click --id "$W" --match "Let it run by itself…" >/dev/null 2>&1; G=$($D find --title "Let it run by itself" --timeout 9); $D wait --id "$G" >/dev/null
[ -z "${HAND_SHOTS:-}" ] || $D shot --id "$G" --out "$HAND_SHOTS/timer.png" >/dev/null
ok "the window says what it will do"                             'x=$($D tree --id "$G" --full); [[ $x == *"“Day” is always the day it runs"*"does not disturb you"* ]] || { echo "$x"; cat win.log; false; }'
$D fill --id "$G" "Time=8.30" >/dev/null 2>&1; $D click --id "$G" --match "Set it" >/dev/null 2>&1; $D wait --id "$G" --text "written like" --timeout 9 >/dev/null
ok "a wrong time is told there"                                  '$D tree --id "$G" | grep -q "written like 08:30" || { $D tree --id "$G"; false; }'
$D fill --id "$G" "How often=Every week" "On=Thursday" "Time=9:15" > filled 2>&1; $D click --id "$G" --match "Set it" >/dev/null 2>&1; $D wait --id "$W" --text "Runs every" --timeout 9 >/dev/null
[ -z "${HAND_SHOTS:-}" ] || $D shot --id "$W" --out "$HAND_SHOTS/timed.png" >/dev/null
ok "set from the window, with the day it runs"                   '[[ $($D tree --id "$W") == *"Runs every Thursday at 09:15. Next: Sun"* ]] && grep -q "\"day\":\"today\"" "$T/tasks/$S.when" && grep -q "Thu 09:15" "$U/glowhand-$S.timer" || { cat filled; $D tree --id "$W"; cat win.log; false; }'
$D click --id "$W" --match "Let it run by itself…" >/dev/null 2>&1; G=$($D find --title "Let it run by itself" --timeout 9); $D click --id "$G" --match "Never again" --timeout 5 >/dev/null 2>&1; sleep 1
ok "and ended there"                                             '[ -z "$(ls "$U")" ] && [[ $($D tree --id "$W") != *"Runs every"* ]]'
$D close --id "$W" >/dev/null 2>&1; $D end >/dev/null
$D task at $S 7:00 who=A day=today to=. >/dev/null; $D task remove $S >/dev/null 2>&1; ok "a task that is removed takes its timer along" '[ -z "$(ls "$U")" ] && [ -z "$(ls "$T/tasks" | grep $S)" ] || { ls "$U" "$T/tasks"; false; }'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

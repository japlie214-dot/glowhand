#!/bin/bash
# After a job the person works on what it left, and the agent hears what is different: in fields, lists, files, and where an app tells nothing.
# tests/virtual.sh tests/stay.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export GLOWHAND_RIGHT=1 HAND_REST=1
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
at(){ $D tree --id "$W" --compact --match "$1" | grep -v '^label' | grep -oE '" [0-9]+,[0-9]+' | head -1 | tr -d '" '; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
job(){ $D __stay forget; $D begin >/dev/null; "$@" >/dev/null; $D end >/dev/null; sleep 0.5; $D __stay keep > kept; }
tell(){ out=$($D __stay tell 2>&1); }
for v in 3 4; do
  /usr/bin/python3 "$here/stay.py" $v & app=$!; W=$($D find --title "stay" --timeout 20); $D wait --id "$W" >/dev/null
  job $D click --id "$W" --match "With pictures"; tell
  ok "GTK $v: nothing touched, nothing told"               'grep -q "KEPT 1 windows" kept && says "NO_CHANGE seen" || { cat kept; false; }'
  t=$(at Title); they to "$t" click key End type " centre"; p=$(at Password); they to "$p" click type "wax"; they to "$(at "With pictures")" click; they to "$(at "Remove Honey")" click; sleep 0.5; tell
  ok "GTK $v: a word added, a switch, and a page taken out" 'says "Title" "centre\" put in" "\"on\" -> \"off\"" "gone: words \"Page about Honey\"" && ! grep -qE "Hives|Winter" <<<"$out" || { echo "$out"; false; }'
  ok "GTK $v: of a password nothing is kept or told"        '! grep -qiE "wax|zebra|password" <<<"$out" && ! grep -rqaiE "zebra|wax|^(input|password).Password" "$XDG_RUNTIME_DIR/glowhand/stay"/words-* || { echo "$out"; false; }'
  kill $app; sleep 0.5; tell; ok "GTK $v: a window that was closed"   'says "\"stay" "was closed"'
done
# a text in a file: what is on the screen and what is in the file
printf 'Dear Rosa,\nsee you on Monday at ten.\nBees\n' > letter.txt; mousepad "$PWD/letter.txt" & W=$($D find --title letter --timeout 30); $D wait --id "$W" >/dev/null; job $D key --id "$W" --keys "ctrl+Home"
ok "the file a window shows is known"                      'grep -q "1 windows, 1 files" kept || { cat kept; false; }'
they to "$($D windows | awk -F'\t' '/letter/{print $2}' | awk '{split($1,a,","); print a[1]+300","a[2]+300}')" click chord ctrl+End type "and honey" chord ctrl+s; sleep 0.8; tell
ok "what was written, and that it was saved"               'says "and honey\" put in" "letter.txt was saved again" && [ "$(grep -c "and honey" <<<"$out")" = 1 ] || { echo "$out"; false; }'
kill $(mine mousepad); sleep 0.3
# a small job: something is opened, and that was all
printf 'a\n' > small.txt; $D launch -- mousepad "$PWD/small.txt" >/dev/null 2>&1; $D __stay keep > kept
ok "a small job without begin and end counts as well"      'grep -qE "KEPT [1-9] windows" kept && grep -q small.txt "$XDG_RUNTIME_DIR/glowhand/stay/list" || { cat kept "$XDG_RUNTIME_DIR/glowhand/stay.work"; false; }'
kill $(mine mousepad); sleep 0.3
# files that the agent wrote without a window: text line by line, others with a copy to compare
printf 'one\ntwo\nthree\n' > list.txt; head -c 3000 /dev/urandom > talk.bin; $D __stay keep "$PWD/list.txt" "$PWD/talk.bin" > kept; printf 'one\n2\nthree\nfour\n' > list.txt; old=$(sha1sum < talk.bin); echo more >> talk.bin; tell
ok "a text file: line by line"                             'says "line 2: \"two\" -> \"2\"" "line 4: \"four\" put in"'
ok "another file: the copy from before is there"           'c=$(grep -oE "as it was before: [^ ]+bin" <<<"$out" | cut -d" " -f5) && [ "$(sha1sum < "$c")" = "$old" ] || { echo "$out"; false; }'
rm list.txt; tell; ok "a file that is gone"                'says "list.txt is not there any more"'
# a file that was changed elsewhere, while its window shows it as it was
echo first > plan.bin; /usr/bin/python3 "$here/stay.py" 3 plan.bin & app=$!; W=$($D find --title plan.bin --timeout 20); $D wait --id "$W" >/dev/null; job $D focus --id "$W"; $D __stay keep > kept; echo second >> plan.bin; tell
ok "a window that does not know of the change yet"         'says "plan.bin was saved again" "window $W shows this file, and looks as it did" || { cat kept; echo "$out"; false; }'
kill $app; sleep 0.3
# an app that tells nothing of itself; how large it is made is what the person did
/usr/bin/python3 "$here/canvas.py" drawn draw.log & W=$($D find --title drawn --timeout 20); sleep 0.5; g=$($D windows | awk -F'\t' '$3=="drawn"{print $2}'); gx=${g%%,*}; gy=$(cut -d, -f2 <<<"$g" | cut -d' ' -f1); job $D click --id "$W" --x $((gx+300)) --y $((gy+300)); tell; first=$out
they to $((gx+60)),$((gy+120)) click; sleep 0.5; xdotool windowsize "$W" 700 500; sleep 0.5; tell
ok "an app without words: its pictures from before and now" '[[ $first == NO_CHANGE* && $first == *"tells no words"*"out of sight is not known"* ]] && says "it looks different" && [ -s "$(grep -oE "looked: [^ ]+png" <<<"$out" | cut -d" " -f2)" ] || { echo "first: $first"; echo "$out"; false; }'
# nothing to compare with: that is not the same as nothing changed
job $D click --id "$W" --x $((gx+300)) --y $((gy+300)); rm "$XDG_RUNTIME_DIR/glowhand/stay/$W.png"; tell
ok "without a picture to compare it says that it is not known" '[[ $out == NOT_KNOWN* && $out != *NO_CHANGE* ]] && says "could not be compared" || { echo "$out"; false; }'
/usr/bin/python3 "$here/stay.py" 3 & app=$!; F=$W; W=$($D find --title "stay three" --timeout 20); $D wait --id "$W" >/dev/null; job $D click --id "$W" --match "With pictures"; : > "$XDG_RUNTIME_DIR/glowhand/stay/words-$W"; tell
ok "words that could not be read are not all new"          '[[ $out != *"new:"* ]] && says "its words could not be compared" || { echo "$out"; false; }'
kill $app; W=$F
ok "what is kept is for the person alone"                  '[ "$(stat -c %a "$XDG_RUNTIME_DIR/glowhand/stay")" = 700 ]'
$D __stay forget; out=$($D __stay tell 2>&1)
ok "forgotten, nothing is left"                            '[ ! -e "$XDG_RUNTIME_DIR/glowhand/stay" ] && says "ERROR NOTHING_KEPT"'
unset GLOWHAND_RIGHT; job $D click --id "$W" --x $((gx+300)) --y $((gy+300))
ok "a job of another agent is not Right Hand's to tell"    'grep -q "KEPT 0 windows, 0 files" kept || { cat kept; false; }'
kill $(mine canvas.py) 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

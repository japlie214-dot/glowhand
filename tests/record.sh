#!/bin/bash
# The recorder: what it understands, what it never keeps, and whether its drafts run. tests/virtual.sh tests/record.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"; . "$here/person.sh"
store=$HOME/.local/state/glowhand/recordings
odd(){ $D launch -- /usr/bin/python3 "$here/odd.py" "$tmp/$1" >/dev/null; W=$(win "Odd box"); $D move --id "$W" --x 800 --y 300 --width 600 --height 640 >/dev/null; }
odd one.log
ok "recording starts and says so"           '[[ $($D record start --name "Odd things" --goal "try it all") == RECORDING* ]] && $D windows | grep -q glowhand-recording'
ok "only one at a time"                     '[[ $($D record start 2>&1) == *ALREADY_RECORDING* ]]'
tap "$W" View; tap "$W" Style
# on a busy computer the menu can open by itself just before the click, which then closes it: a person clicks once more
[ -n "$(at "$W" Fancy)" ] || { sleep 0.6; [ -n "$(at "$W" Fancy)" ]; } || tap "$W" Style
tap "$W" Fancy; tap "$W" "Keep a copy"
read -r x y < <(at "$W" Level); to $((x+60)) "$y"; press
read -r x y < <($D tree --id "$W" --compact | grep '^combo' | sed -E 's/.*" ([0-9]+),([0-9]+).*/\1 \2/'); to "$x" "$y"; press; tap "$W" Large
tap "$W" Password; keys "hunter2"; tap "$W" City; keys "Bandung"
read -r x y < <(written "$W" Water); to "$x" "$y"; press
xdotool mousemove 1000 $((y+60)) mousedown 1; sleep 0.2; for i in 1 2 3 4 5; do xdotool mousemove $((1000+i*20)) $((y+60)); sleep 0.05; done; xdotool mouseup 1; sleep 0.3
tap "$W" "Delete all"; $D record note "all gone now" >/dev/null; sleep 0.4
zenity --entry --title="Enter password" --text="Vault code" & z=$!; Z=$(win "Enter password"); $D focus --id "$Z" >/dev/null; sleep 0.5; keys "topsecret"; xdotool key Return; wait $z 2>/dev/null; sleep 0.4
finish > brief; f=$(ls "$store"/*.jsonl); level=$(sed -n 's/^level //p' one.log | tail -1); size=$(sed -n 's/^size //p' one.log | tail -1)
ok "a click on the label ends it"           'grep -q "(done)" brief && ! $D windows | grep -q glowhand-recording'
ok "menus are known by their path"          'grep -q "“View › Style › Fancy”" brief'
ok "a check box by how it was left"         'grep -q "“Keep a copy” (now on)" brief'
ok "a slider by its value"                  '[ -n "$level" ] && grep -q "set “Level” to $level" brief'
ok "painted words are read"                 'grep -q "“Water plants”" brief'
ok "a drag and a note are kept"             'grep -q "by 100,0" brief && grep -q "note: all gone now" brief'
ok "nothing typed is kept"                  '! grep -rqiE "hunter2|bandung|topsecret" "$store" brief'
ok "a private window is not looked at"      'grep -q "private window" brief && ! grep -rqE "Vault code|Enter password" "$store" brief'
ok "only the user can read it"              '[ "$(stat -c %a "$f" "$store" | tr "\n" " ")" = "600 700 " ]'
$D close --id "$W" >/dev/null; sleep 0.5; odd two.log
ok "a draft is saved"                       '[[ $($D record draft --out draft.sh) == DRAFTED* ]] && bash -n draft.sh'
ok "and overwrites nothing"                 '[[ $($D record draft --out draft.sh 2>&1) == *DRAFT_NOT_SAVED* ]]'
mkdir fake; printf '#!/bin/bash\nprintf "%%s\\n" "$*" >> "%s/asked"\n' "$tmp" > fake/zenity; chmod +x fake/zenity
PATH=$tmp/fake:$PATH ./draft.sh Jakarta > ran 2>&1; rc=$?; sleep 0.3
ok "the draft runs to its end"              '[ $rc = 0 ] || { cat ran; false; }'
ok "and does the same with other text"      '[[ $(tr "\n" " " < two.log) == *"style Fancy"*"copy True"*"level $level"*"size $size"*"city Jakarta"*"canvas right"*"dragged 100 0"*deleted* ]] && ! grep -q "^pw" two.log || { echo "the person:"; tr "\n" " " < one.log | sed "s/city [^ ]*//g"; echo; echo "the draft:"; tr "\n" " " < two.log; echo; grep -n HAND draft.sh; false; }'
ok "secrets are left to the person"         'grep -q -- "--info.*private text" asked'
ok "deleting is asked about"                'grep -q -- "--question.*Delete all" asked'
PATH=$tmp/fake:$PATH ./draft.sh Solo > ran 2>&1
ok "a second run is safe"                   '[ $(grep -c ^copy two.log) = 1 ] && [[ $(tail -20 two.log) == *"city Solo"* && $(cat two.log) != *JakartaS* ]]'
$D record start --name Not >/dev/null; keys x; $D record cancel >/dev/null
ok "cancelling keeps nothing"               '! $D record list | grep -q Not'
ok "recordings can be forgotten"            '[[ $($D record forget all) == "FORGOTTEN 1" ]] && [ -z "$(ls "$store")" ] && [[ $($D record show 2>&1) == *NO_SUCH_RECORDING* ]]'

# what the drafts stand on
ok "a window is waited for"                 '(sleep 1; $D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null) & V=$($D find --title hand-test --timeout 8) && [ "$V" = "$(win hand-test)" ]'; wait %+ 2>/dev/null; V=$(win hand-test)
ok "find can leave one out"                 '[[ $($D find --title hand-test --not "$V" 2>&1) == *WINDOW_NOT_FOUND* ]]'
ok "a control that never comes times out"   '[[ $($D click --id "$V" --match Nowhere --timeout 1 2>&1) == *CONTROL_NOT_FOUND* ]]'
ok "a closed window is noticed"             '(sleep 0.8; $D close --id "$V" >/dev/null) & [[ $($D wait --id "$V" --closed --timeout 5) == CLOSED* ]]'
$D close --id "$W" >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

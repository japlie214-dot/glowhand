#!/bin/bash
# The recorder with real apps: record a task, run the draft with other input, look at the files. tests/virtual.sh tests/record2.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"; . "$here/person.sh"
for b in thunar mousepad gnome-calculator; do command -v $b >/dev/null || { echo "SKIP  recording in real apps ($b is not installed)"; echo "0 passed, 0 failed"; exit 0; }; done
# drafts are run twice removed: the apps are closed in between
draft(){ rm -f draft.sh; $D record draft --out draft.sh >/dev/null; }

# from the file manager to an editor and back: a file named only in pixels, two windows of one app, a dialog
mkdir -p ~/work; echo "alpha beta" > ~/work/words.txt; $D launch -- thunar ~/work >/dev/null; T=$($D find --app thunar)
$D record start --name "Copy over" >/dev/null
to $(written "$T" words.txt); xdotool click --repeat 2 --delay 120 1; M=$($D find --app mousepad --timeout 8); sleep 1
xdotool key ctrl+a; sleep 0.3; xdotool key ctrl+c; sleep 0.3; tap "$M" File; tap "$M" "New Window"
# a person looks whether the window is there, and whether the file was saved, before going on
N=$($D find --app mousepad --not "$M" --timeout 10); sleep 0.6
xdotool key ctrl+v; sleep 0.5; keys " gamma"; xdotool key ctrl+s; Q=$($D find --app mousepad --dialog --timeout 10); sleep 0.6; keys "joined.txt"; xdotool key Return; $D wait --id "$Q" --closed --timeout 10 >/dev/null; sleep 0.8; finish > brief
ok "a file is known by its written name"    'grep -q "double-clicked “words.txt”" brief'
ok "the file that was made is named"        'grep -q "/work/joined.txt" brief'
ok "what was typed is not in there"         '! grep -q gamma brief && ! grep -rq gamma ~/.local/state/glowhand/recordings'
quit mousepad; draft; ./draft.sh " delta" two.txt > ran 2>&1; rc=$?; sleep 0.3
ok "the draft makes the other file"         '[ $rc = 0 ] && [ "$(cat ~/work/two.txt)" = "$(printf "alpha beta\n delta")" ] || { cat ran; cat brief; grep -E "HAND" draft.sh; ls ~/work; false; }'
quit mousepad
echo "$pass passed, $fail failed"; [ $fail = 0 ]

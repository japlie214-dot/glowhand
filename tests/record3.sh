#!/bin/bash
# The recorder with real apps: record a task, run the draft with other input, look at the files. tests/virtual.sh tests/record3.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"; . "$here/person.sh"
for b in thunar mousepad gnome-calculator; do command -v $b >/dev/null || { echo "SKIP  recording in real apps ($b is not installed)"; echo "0 passed, 0 failed"; exit 0; }; done
# drafts are run twice removed: the apps are closed in between
draft(){ rm -f draft.sh; $D record draft --out draft.sh >/dev/null; }

mkdir -p ~/work; $D launch -- thunar ~/work >/dev/null; T=$($D find --app thunar --timeout 15)
$D record start --name "New folder" >/dev/null
tap "$T" File; tap "$T" "Create Folder..."; Q=$($D find --app thunar --dialog --timeout 5); sleep 0.4; xdotool key ctrl+a; keys alpha; tap "$Q" Create; sleep 0.5; $D record stop > brief
ok "a folder is made by name"               '[ -d ~/work/alpha ] && grep -q "“File › Create Folder...”" brief || { ls ~/work; cat brief; false; }'
draft; ./draft.sh beta > ran 2>&1; sleep 0.3
ok "and another by the draft"               '[ -d ~/work/beta ] || { cat ran; cat brief; grep -v "^#" draft.sh | grep -E "HAND|find" | head -20; false; }'

# someone in a hurry
$D launch -- gnome-calculator >/dev/null; K=$(win Calculator); declare -A P; for k in 1 2 3 4 5 6 7 8 9 + =; do P[$k]=$(at "$K" $k); done
$D record start --name Hurry >/dev/null
for k in 1 2 3 4 5 6 7 8 9 + 9 8 7 6 5 4 3 2 1 =; do xdotool mousemove ${P[$k]}; sleep 0.06; xdotool mousedown 1; sleep 0.04; xdotool mouseup 1; sleep 0.03; done; sleep 0.8; $D record stop > brief
ok "20 clicks in 3 seconds, none missed"    '[ "$(sed -n "s/.*clicked “\(.*\)”.*/\1/p" brief | tr -d "\n")" = "123456789+987654321=" ] || { echo "recorder heard: $(sed -n "s/.*clicked “\(.*\)”.*/\1/p" brief | tr -d "\n")"; echo "calculator shows: $($D tree --id "$K" --compact | grep -oE "[0-9]{6,}" | head -2 | tr "\n" " ")"; false; }'
quit gnome-calculator; draft; ./draft.sh > ran 2>&1; K=$(win Calculator); sleep 0.5
ok "the draft opens the app and gets the same" '$D tree --id "$K" --compact | grep -q 1111111110 || { cat ran; false; }'
quit gnome-calculator

# the panel's menu leads to an app; how is not repeated
$D record start --name Menu >/dev/null; to 24 12; press; sleep 0.4; for k in Down Down Down Return; do xdotool key $k; sleep 0.3; done; sleep 2; $D record stop > brief
ok "the panel is not mixed up with the app" 'grep -q "used the panel" brief && ! grep -q "pressed" brief'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

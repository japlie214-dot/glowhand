#!/bin/bash
# What an action did out of sight: copied, saved. tests/virtual.sh tests/unseen.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
command -v mousepad >/dev/null || { echo "SKIP  copying and saving (mousepad is not installed)"; echo "0 passed, 0 failed"; exit 0; }
$D begin >/dev/null; printf 'alpha beta\n' > ~/note.txt; $D launch -- mousepad ~/note.txt >/dev/null; M=$($D find --app mousepad --timeout 15); $D wait --id "$M" >/dev/null
says(){ out=$("$@" 2>&1); [[ $out == *"$want"* ]] || { echo "$out"; return 1; }; }
want='COPIED 11 characters: "alpha beta\n"'; ok "what was copied is told"      'says $D key --id "$M" --keys "ctrl+a ctrl+c"'
$D key --id "$M" --keys "ctrl+end" >/dev/null
want='COPIED nothing';                       ok "and that nothing was"         'says $D key --id "$M" --keys ctrl+c'
ok "a script is not slowed down by it"       '[ -z "$(HAND_RUN=/dev/null $D key --id "$M" --keys ctrl+c | grep COPIED)" ]'
$D type --id "$M" --text "gamma" >/dev/null
want="WRITTEN $HOME/note.txt (";             ok "the file a save wrote is told" 'says $D key --id "$M" --keys ctrl+s'
[ "$(tail -1 ~/note.txt)" = gamma ] || echo "the file was not saved"
$D key --id "$M" --keys ctrl+shift+s >/dev/null; Q=$($D find --app mousepad --dialog --timeout 8); $D wait --id "$Q" >/dev/null; $D key --id "$Q" --keys ctrl+a >/dev/null; $D type --id "$Q" --text "other.txt" >/dev/null
want="WRITTEN $HOME/other.txt (";            ok "also after a dialog asked for its name" 'says $D key --id "$Q" --keys enter'
# another program writes just when a save is refused: that file is not passed off as the saved one
M=$($D find --app mousepad --timeout 5); $D key --id "$M" --keys ctrl+s >/dev/null; (sleep 0.3; echo hi > ~/background.log) &
out=$($D key --id "$M" --keys ctrl+s 2>&1); wait $!
ok "a file of another program is not called saved" '[[ $out != *WRITTEN* && $out == *NOTE* ]] || { echo "$out"; false; }'
# many files, and one saved deep down
mkdir -p ~/glowhand-many/{1..60} ~/glowhand-test/x/y/z; (cd ~/glowhand-many && for i in {1..60}; do touch $i/{1..500}; done)
$D key --id "$M" --keys ctrl+shift+s >/dev/null; Q=$($D find --app mousepad --dialog --timeout 8); $D wait --id "$Q" >/dev/null; $D key --id "$Q" --keys ctrl+a >/dev/null; $D type --id "$Q" --text "$HOME/glowhand-test/x/y/z/deep.txt" >/dev/null
want="WRITTEN $HOME/glowhand-test/x/y/z/deep.txt ("; ok "a file deep down among 30000 others is seen" 'says $D key --id "$Q" --keys enter'
# leaving a dialog saves nothing, and a file outside the home folder is found by the path in the dialog
saveas(){ $D key --id "$M" --keys ctrl+shift+s >/dev/null; Q=$($D find --app mousepad --dialog --timeout 8); $D wait --id "$Q" >/dev/null; }
sleep 1; M=$($D find --app mousepad --timeout 5); saveas; out=$($D key --id "$Q" --keys escape 2>&1)
ok "leaving a dialog says nothing of a file" '[[ $out != *NOTE* && $out != *WRITTEN* ]] || { echo "$out"; false; }'
saveas; out=$($D type --id "$Q" --match "Name" --text "$tmp/outside.txt" 2>&1)
ok "a named field is typed into, and typing in a dialog is no save yet" '[[ $out == *FILLED* && $out != *NOTE* ]] || { echo "$out"; false; }'
want="WRITTEN $tmp/outside.txt (";           ok "a file outside the home folder is told as well" 'says $D key --id "$Q" --keys enter'
out=$($D tree --id "$M" --match "no such words" 2>&1); ok "nothing of that name: the picture is the next step" '[[ $out == *"look --id $M --match"* ]] || { echo "$out"; false; }'
/usr/bin/python3 "$here/unseen.py" & p=$!; V=$($D find --title Vault --timeout 10); sleep 0.5
want='marks as secret';                      ok "a password on the clipboard is not shown" 'says $D key --id "$V" --keys ctrl+c && [[ $out != *hunter2* ]]'
kill $p; echo "$pass passed, $fail failed"; [ $fail = 0 ]

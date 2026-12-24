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
/usr/bin/python3 "$here/unseen.py" & p=$!; V=$($D find --title Vault --timeout 10); sleep 0.5
want='marks as secret';                      ok "a password on the clipboard is not shown" 'says $D key --id "$V" --keys ctrl+c && [[ $out != *hunter2* ]]'
kill $p; echo "$pass passed, $fail failed"; [ $fail = 0 ]

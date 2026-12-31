#!/bin/bash
# A terminal in tmux: a line is typed when the shell is ready, what it wrote comes back, and only what is new.
# tests/virtual.sh tests/panes.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
command -v tmux >/dev/null || { echo "SKIP  tmux is not installed"; echo "1 passed, 0 failed"; exit 0; }
export TMUX_TMPDIR=$tmp HAND_PACE=quick
new(){ tmux new-session -d -s "$1" -x "${3:-80}" -y 20 "$2"; tmux list-panes -t "$1" -F '#{pane_id}'; }
run(){ local t; t=$(date +%s%N); out=$($D send --pane "$P" --text "$1" --keys enter "${@:2}" 2>&1); code=$?; ms=$((($(date +%s%N) - t) / 1000000)); }
has(){ grep -qF -- "$1" <<< "$out"; }

# a shell that takes its time before it listens, and throws away what was typed until then
printf 'sleep 1.5; while read -r -t 0.01 -n 1; do :; done; PS1="ready> "\n' > slow.rc
P=$(new slow "bash --noprofile --rcfile $tmp/slow.rc"); run 'echo first-$((40+2))'
ok "a shell that is still starting is waited for"         'has first-42 && has READY || { echo "$out"; false; }'

P=$(new t "bash --norc --noprofile"); run 'echo one; echo two'
ok "what a command wrote comes back with it"              '[ $code = 0 ] && grep -qx one <<< "$out" && grep -qx two <<< "$out" && has "READY" || { echo "$out"; false; }'
run 'echo three'
ok "and nothing of the one before"                        'grep -qx three <<< "$out" && ! grep -qx one <<< "$out" || { echo "$out"; false; }'
run 'sleep 1; echo late'
ok "one that is quiet for a second is waited for"         'grep -qx late <<< "$out" && has READY || { echo "$out"; false; }'
run 'echo begun; sleep 6; echo ended'
ok "a longer one is said to be running"                   'grep -qx begun <<< "$out" && ! grep -qx ended <<< "$out" && has "RUNNING sleep" && [ $ms -lt 5000 ] || { echo "$ms ms"; echo "$out"; false; }'
out=$($D panes --pane "$P" --new --timeout 20)
ok "and its end can be waited for: only what is new"      'grep -qx ended <<< "$out" && ! grep -qx begun <<< "$out" && has READY || { echo "$out"; false; }'
out=$($D panes --pane "$P" --new); code=$?
ok "once read, it is not new any more"                    '[ $code = 0 ] && has READY && ! grep -qx ended <<< "$out" || { echo "$out"; false; }'
run 'seq 3000' --timeout 20; n=$(grep -cxE '[0-9]+' <<< "$out")
ok "more than tmux keeps: what there is, and it says so"  '[ $n -gt 1900 ] && grep -qx 3000 <<< "$out" && has "NOTE it was cleared, or wrote more" || { echo "$n lines"; head -3 <<< "$out"; false; }'
run 'seq 5000 5100'
ok "after that, only the new lines again"                 '[ "$(grep -cxE "[0-9]+" <<< "$out")" = 101 ] || { echo "$out" | head -5; false; }'
run 'yes same | head -40'; run 'yes same | head -70'
ok "the same line over and over is counted right"         '[ "$(grep -cx same <<< "$out")" = 70 ] || { grep -cx same <<< "$out"; false; }'
run 'clear; echo afresh'
ok "after a clear it goes on"                             'grep -qx afresh <<< "$out" && has READY || { echo "$out"; false; }'
run "/usr/bin/python3 -q"; run '6*7'
ok "a program that is talked to answers too"              'grep -qx 42 <<< "$out" && has "where python3" && [ $ms -lt 4000 ] || { echo "$ms ms"; echo "$out"; false; }'
run 'exit()'; tmux resize-window -t t -x 60 -y 15; run 'echo narrower'
ok "another width of the window makes nothing old new"    'grep -qx narrower <<< "$out" && ! grep -qx same <<< "$out" || { echo "$out" | head; false; }'
run 'less /etc/services'
ok "a program that fills the pane is shown as it is"      'has "less fills the whole pane" && has tcp || { echo "$out" | head -5; false; }'
$D send --pane "$P" --keys q >/dev/null; sleep 0.3
run 'read -s hidden'
ok "a password is asked for: it says who types it"        'has "ASKS for hidden input" || { echo "$out"; false; }'
out=$($D send --pane "$P" --text x --keys enter 2>&1)
ok "and nothing is typed there"                           'has PASSWORD_PROMPT || { echo "$out"; false; }'
out=$($D send --pane %99 --text x 2>&1); ok "a pane that is not there is an error"  'has ERROR || { echo "$out"; false; }'
tmux kill-server
echo "$pass passed, $fail failed"; [ $fail = 0 ]

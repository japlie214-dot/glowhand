#!/bin/bash
# The person presses Esc twice: everything stops, and nothing begins again by itself. tests/virtual.sh tests/stop.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
# one program for both, or a busy computer makes them two single ones
esc(){ xdotool key Escape sleep "${1:-0.2}" key Escape; }
S=$XDG_RUNTIME_DIR/glowhand/stopped
$D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null; W=$(win hand-test)
[ -n "$W" ] || { ok "the window opens" false; echo "$pass passed, $fail failed"; exit 1; }
$D begin >/dev/null; sleep 0.5
grab(){ /usr/bin/python3 -c "import gi; gi.require_version('Gdk','3.0'); from gi.repository import Gdk; w=Gdk.get_default_root_window(); p=Gdk.pixbuf_get_from_window(w,w.get_width()//3,30,w.get_width()//3,90); p.scale_simple(p.get_width()*2,180,2).savev('$1','png',[],[])" 2>/dev/null; }
if command -v tesseract >/dev/null; then sleep 0.4; grab cap.png; ok "the label says how to stop it"      'tesseract cap.png - --psm 11 2>/dev/null | grep -qi "twice stops"'; fi
$D key --id "$W" --keys "esc esc" >/dev/null; sleep 0.2; $D key --id "$W" --keys "esc" >/dev/null
ok "the agent's own Esc stops nothing"              '[ ! -e $S ] && $D click --id $W --x 5 --y 5 >/dev/null 2>&1 || [ ! -e $S ]'
sleep 0.5; xdotool key Escape; sleep 1.4; xdotool key Escape; sleep 0.3
ok "two that are far apart stop nothing"            '[ ! -e $S ]'
sleep 1.1; xdotool key Escape a Escape; sleep 0.3;  ok "nor with another key between"                 '[ ! -e $S ]'
sleep 1.1; xdotool keydown Escape; sleep 1.2; xdotool keyup Escape; sleep 0.3; ok "nor when it is held down" '[ ! -e $S ]'
# a busy computer: the glow comes to hear the keys late. It is halted for a while, as if others had the processor
glow_of(){ for g in $(pgrep -u "$(id -u)" -f "__glow"); do { tr '\0' '\n' < /proc/$g/environ; } 2>/dev/null | grep -qx "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR" && echo $g; done; }
halt(){ local g; g=$(glow_of); [ -n "$g" ] || { echo "no glow is running"; ls -la --time-style=full-iso "$XDG_RUNTIME_DIR/glowhand"; date; cat "$XDG_RUNTIME_DIR/glowhand/glow.err"; return; }; kill -STOP $g; sleep "$1"; kill -CONT $g; }
$D click --id "$W" --x 5 --y 5 >/dev/null 2>&1; sleep 1.2; halt 2.2 & h=$!; sleep 0.2; esc 1.5; wait $h; sleep 0.5
ok "busy: two that were far apart still stop nothing" '[ ! -e $S ]'
sleep 1.1; xdotool key Escape; sleep 0.15; halt 1.6 & h=$!; sleep 0.15; xdotool key Escape; wait $h; sleep 0.5
ok "busy: two quick ones do, although they are heard late" '[ -e $S ]'
sleep 5; $D begin >/dev/null 2>&1; $D click --id "$W" --match "idle" >/dev/null 2>&1; sleep 0.5
# in the middle of typing, with a key held
sleep 1; ( HAND_PACE=calm $D type --id "$W" --text "$(printf 'word %.0s' $(seq 38))" > typed 2>&1; echo "code $?" >> typed ) & t=$!; sleep 2.5; s=$(date +%s%N); esc; wait $t; took=$(( ($(date +%s%N)-s)/1000000 )); out=$(cat typed)
ok "typing stops, and says why"                     'says STOPPED_BY_USER "pressed Esc twice" "Effect:" "code 130"'
ok "at once"                                        '[ $took -lt 900 ] || { echo "$took ms"; false; }'
ok "no key is left held"                            '[ ! -s $XDG_RUNTIME_DIR/glowhand/held ]'
out=$($D click --id "$W" --match OK 2>&1);           ok "after that nothing is pressed any more"       'says STOPPED_BY_USER "nothing was sent" "hand begin"'
out=$($D launch -- true 2>&1);                       ok "nor opened"                                   'says STOPPED_BY_USER'
out=$($D windows 2>&1; $D tree --id "$W" --compact 2>&1); ok "looking is still possible"               'says "$W"'
out=$($D begin 2>&1);                                ok "a script cannot simply begin again"           'says STOPPED_BY_USER'
sleep 5; out=$($D begin 2>&1);                       ok "after a while \`begin\` goes on"              'says IN_CONTROL && [ ! -e $S ]'
# a script and what it started, through `run` and through MCP
cat > long.sh <<'X'
#!/bin/bash
hand begin >/dev/null; echo started > started; sleep 30 & echo $! > child; wait; echo ended > ended
X
chmod +x long.sh; rm -f started; $D run --quiet --name long -- ./long.sh > run.out 2>&1 & r=$!; for _ in $(seq 60); do [ -s child ] && break; sleep 0.1; done; sleep 0.5; esc; wait $r; code=$?; out=$(cat run.out)
gone(){ local i; for i in $(seq 20); do kill -0 "$(cat child)" 2>/dev/null || return 0; sleep 0.1; done; echo "what it started still runs"; false; }
ok "a running task is stopped with all it started"  '{ [ $code = 130 ] || { echo "code $code"; cat run.out; ls -la $S; false; }; } && says STOPPED_BY_USER && [ ! -e ended ] && gone'
sleep 5.2; rm -f child; { printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"exec","arguments":{"command":"hand begin >/dev/null; sleep 30 & echo $! > '"$tmp"'/child; wait","timeout_ms":25000}}}'; sleep 9; } | $D mcp > mcp.out 2>/dev/null & m=$!
for _ in $(seq 60); do [ -s child ] && break; sleep 0.1; done; sleep 0.5; esc; for _ in $(seq 30); do grep -q '"id":2' mcp.out && break; sleep 0.1; done; out=$(cat mcp.out)
ok "and a command given over MCP"                   'says STOPPED_BY_USER && gone'
sleep 5.2; $D begin >/dev/null; $D end >/dev/null; sleep 0.3; esc; sleep 0.4
ok "once the agent has let go, Esc is the person's" '[ ! -e $S ]'
wait $m; out=$($D run --quiet --name after -- true 2>&1); ok "and a new task runs"                     'says "finished"'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# An app that is slow to take a key, in several toolkits: "nothing happened" is only said when that is known.
# tests/virtual.sh tests/slow.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
$D begin >/dev/null
ms(){ date +%s%3N; }
start(){ /usr/bin/python3 "$here/slow.py" "$1" "$2" 2>/dev/null & p=$!; W=$($D find --title "slow-$1" --timeout 15); $D wait --id "$W" >/dev/null; }
for kit in gtk3 gtk4; do
  secs=1.$((RANDOM % 9))
  start $kit $secs; out=$($D key --id "$W" --keys a 2>&1)
  ok "$kit: what a key did after $secs s is seen"         '[[ $out == *CHANGED* && $out != *NO_CHANGE* ]] || { echo "$out"; false; }'
  t=$(ms); out=$($D key --id "$W" --keys F8 2>&1); t=$(($(ms) - t))
  ok "$kit: a key without effect is still said at once"   '[[ $out == *NO_CHANGE* && $t -lt 2500 ]] || { echo "$t ms: $out"; false; }'
  kill $p; wait $p 2>/dev/null
done
start gtk3 8; out=$($D key --id "$W" --keys a 2>&1)
ok "one that hangs is called busy, not unchanged"         '[[ $out == *BUSY* && $out != *NO_CHANGE* ]] || { echo "$out"; false; }'
out=$($D wait --id "$W" 2>&1); now=$($D tree --id "$W" --match done 2>&1)
ok "waiting then ends when it is done, not before"        '[[ $out == *SETTLED* && $out != *"cannot be asked"* && $now == *done* ]] || { echo "$out"; echo "$now"; false; }'
$D key --id "$W" --keys a >/dev/null; out=$($D wait --id "$W" --timeout 2 2>&1)
ok "still frozen at the end of the time: that is said"    '[[ $out == *WAIT_TIMEOUT*"does not answer"* && $out != *SETTLED* ]] || { echo "$out"; false; }'
kill $p; wait $p 2>/dev/null
# Tk takes no questions: nothing is claimed about it, and it does not cost more time than before
start tk 2; t=$(ms); out=$($D key --id "$W" --keys a 2>&1); t=$(($(ms) - t))
ok "one that takes no questions is not called busy"       '[[ $out == *"NO_CHANGE seen so far"* && $out != *BUSY* && $t -lt 2500 ]] || { echo "$t ms: $out"; false; }'
out=$($D wait --id "$W" 2>&1)
ok "waiting for it says that it cannot be asked, and what to do"        '[[ $out == *SETTLED*"cannot be asked"*"--text"* && $out != *"--text WORD"* ]] || { echo "$out"; false; }'
kill $p; wait $p 2>/dev/null
if command -v xedit >/dev/null; then
  xedit >/dev/null 2>&1 & p=$!; W=$($D find --title xedit --timeout 10); out=$($D wait --id "$W" 2>&1)
  ok "nor for an old X app"                               '[[ $out == *SETTLED*"cannot be asked"* ]] || { echo "$out"; false; }'
  kill $p; wait $p 2>/dev/null
fi
# a terminal answers for itself, whatever the program inside it does: its answer must not be taken for "done"
if command -v kitty >/dev/null; then
  kitty --title slow-term bash -c 'read -rsn1; sleep 2; echo done; sleep 60' >/dev/null 2>&1 & p=$!
  W=$($D find --title slow-term --timeout 15); $D wait --id "$W" >/dev/null; out=$($D key --id "$W" --keys a 2>&1)
  ok "a busy program in a terminal: no more than \"so far\"" '[[ $out == *"seen so far"* || $out == *CHANGED* ]] || { echo "$out"; false; }'
  kill $p; wait $p 2>/dev/null
fi
# (a browser with an empty profile asks for the keyring, over everything, unless told to do without)
# the page in a browser: the window answers for itself, so the page is asked too, when the browser has a DevTools port
for b in helium chromium google-chrome brave-browser microsoft-edge vivaldi; do real=$(command -v $b) && break; done
if [ -n "$real" ]; then
  for t in busy other; do echo "<title>$t page</title><h1 id=h>ready</h1><script>onkeydown=e=>{if(e.key=='m')alert('hello');if(e.key=='b'){document.body.style.borderTop='40px solid #888';setTimeout(()=>{const t=Date.now();while(Date.now()-t<1800);document.title='busy page finished'},60)}if(e.key=='a'){const t=Date.now();while(Date.now()-t<1800);h.textContent='done, and much longer'}}</script>" > $t.html; done
  port=$((20000 + RANDOM % 20000))
  "$real" --no-first-run --password-store=basic --user-data-dir="$tmp/prof" --remote-debugging-port=$port "file://$tmp/other.html" "file://$tmp/busy.html" >/dev/null 2>&1 & p=$!
  W=$($D find --title "page" --timeout 25); $D wait --id "$W" >/dev/null; sleep 1
  $D key --id "$W" --keys ctrl+2 >/dev/null; $D find --title "busy page" --timeout 10 >/dev/null; $D wait --id "$W" >/dev/null; out=$($D key --id "$W" --keys a 2>&1)
  ok "what a key did in a busy page is seen"               '[[ $out == *CHANGED* && $out != *NO_CHANGE* ]] || { echo "$out"; $D windows; false; }'
  # something in the page moves at once, and it is done much later: the first change is not the end of it
  out=$($D key --id "$W" --keys b 2>&1); now=$(xprop -id "$W" _NET_WM_NAME)
  ok "a change elsewhere does not end the wait for the page" '[[ $now == *finished* ]] || { echo "$now"; false; }'
  $D wait --id "$W" >/dev/null; sleep 1; $D wait --id "$W" >/dev/null   # its own bar moves a little longer
  t=$(ms); out=$($D key --id "$W" --keys F8 2>&1); t=$(($(ms) - t))
  ok "in an idle page, no effect is still said at once"    '[[ $out == *NO_CHANGE* && $t -lt 2500 ]] || { echo "$t ms: $out"; false; }'
  $D key --id "$W" --keys m >/dev/null; sleep 1; t=$(ms); out=$($D wait --id "$W" 2>&1); t=$(($(ms) - t))
  ok "a message box in the page is not waited out"         '[[ $out == *"message box"* && $t -lt 8500 ]] || { echo "$t ms: $out"; false; }'
  kill $p; wait $p 2>/dev/null
  # without the port nothing can be asked, and nothing is claimed
  "$real" --no-first-run --password-store=basic --user-data-dir="$tmp/prof2" "file://$tmp/busy.html" >/dev/null 2>&1 & p=$!
  W=$($D find --title "busy page" --timeout 25); $D wait --id "$W" >/dev/null; sleep 1; out=$($D key --id "$W" --keys a 2>&1)
  ok "without the port: no more than \"so far\""           '[[ $out == *"seen so far"* || $out == *CHANGED* ]] || { echo "$out"; false; }'
  kill $p; wait $p 2>/dev/null
else echo "SKIP  a busy page (no Chromium-based browser is installed)"; fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

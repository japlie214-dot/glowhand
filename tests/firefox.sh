#!/bin/bash
# Reading and typing in Firefox through WebDriver BiDi. Firefox here is a Snap, which runs only under the real home
# and in a systemd scope of its own: so it runs headless (no window anywhere), with a throwaway profile under the real
# home, on this private screen's display. tests/virtual.sh tests/firefox.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
real_home=$(getent passwd "$(id -u)" | cut -d: -f6); run=/run/user/$(id -u); port=9334
command -v firefox >/dev/null && command -v systemd-run >/dev/null && [ -S "$run/bus" ] || { echo "SKIP  Firefox (no firefox, or no systemd user session)"; echo "0 passed, 0 failed"; exit 0; }
prof=$real_home/snap/firefox/common/glowhand-test-$$; [ -d "$real_home/snap/firefox" ] || prof=$real_home/.cache/glowhand-test-$$
mkdir -p "$prof"
cat > "$prof/form.html" <<'H'
<title>Fox form</title><form onsubmit="event.preventDefault(); document.getElementById('out').textContent='submitted: '+this.q.value">
<label>Search <input name=q></label> <label>Notes <textarea></textarea></label> <label>Secret <input type=password></label><button>Go</button></form>
<p id=out>nothing yet</p><div contenteditable aria-placeholder="Write a note" style="min-height:3em"><p>Old line</p></div>
<iframe style="position:absolute;top:-10000px;height:1px" srcdoc="<div contenteditable role=textbox aria-label='Hidden page text' style='width:600px'></div>"></iframe>
H
stop_fox(){ local p sc; for p in $(pgrep -f "glowhand-test-$$"); do sc=$(grep -o 'snap\.[^/]*\.scope\|glowhand-fox[^/]*\.scope' /proc/$p/cgroup 2>/dev/null); [ -n "$sc" ] && DBUS_SESSION_BUS_ADDRESS=unix:path=$run/bus XDG_RUNTIME_DIR=$run systemctl --user stop "$sc" 2>/dev/null; done; sleep 1; pkill -f "glowhand-test-$$" 2>/dev/null; rm -rf "$prof"; }
trap '$D end >/dev/null; stop_fox; kill $(mine "$A") 2>/dev/null; rm -rf "$tmp"' EXIT
HOME=$real_home DBUS_SESSION_BUS_ADDRESS=unix:path=$run/bus XDG_RUNTIME_DIR=$run systemd-run --user --scope --quiet --unit=glowhand-fox-$$ -E DISPLAY="$DISPLAY" \
  firefox --headless --profile "$prof" --no-remote --remote-debugging-port $port "file://$prof/form.html" >/dev/null 2>&1 &
for _ in $(seq 60); do ss -ltn | grep -q "127.0.0.1:$port " && break; sleep 0.5; done; sleep 2

ok "Firefox's page is read"               '[[ $($D page --port $port) == *"PAGE \"Fox form\""*"input:text \"Search\""* ]]'
ok "a page is not read out of sight, and it says how" '[[ $($D page --port $port "file://$prof/form.html" 2>&1) == *NO_HIDDEN_TAB*"hand browser"* ]]'
$D launch -- /usr/bin/python3 "$A" hand-test bg.log >/dev/null; W=$(win hand-test); $D focus --id "$W" >/dev/null
ok "a field is typed into, in the background" '[[ $($D page --port $port --into search --type "héllo wörld ✓") == *"FOCUSED input:text \"Search\""*"TYPED 13 characters"*verified* ]]'
ok "enter submits its form"               '$D page --port $port --keys enter >/dev/null; sleep 0.3; [[ $($D page --port $port) == *"submitted: héllo wörld ✓"* ]]'
ok "lines go into a text box"             '[[ $($D page --port $port --into Notes --type "$(printf "one\ntwo")") == *verified* ]]'
ok "chords work, and typing replaces the selection" '$D page --port $port --into Search --keys "ctrl+a" >/dev/null; [[ $($D page --port $port --type again) == *verified* && $($D page --port $port) == *"\"Search\" =\"again\""* ]]'
ok "an editor is found and read back"     '[[ $($D page --port $port --into editor --keys "ctrl+end"; $D page --port $port --type " and more") == *"FOCUSED editable text \"Write a note\""*verified* ]]'
ok "a box in a frame off the screen is typed into" '[[ $($D page --port $port --into "hidden page" --type "in the frame") == *verified* ]]'
ok "the password box is refused"          '[[ $($D page --port $port --into secret --type x 2>&1) == *PASSWORD_FIELD* ]]'
ok "each call ends its session, so the next one gets in" '[[ $($D page --port $port 2>&1) == PAGE* ]]'
# killed outright in the middle of its work, with its whole group: the next one must still get in
for i in 1 2 3; do
  setsid bash -c "$D page --port $port --into Notes --type '$(head -c 1500 /dev/zero | tr '\0' x)' >/dev/null 2>&1" & k=$!; sleep 0.$((3 + i)); kill -KILL -$k 2>/dev/null; wait $k 2>/dev/null; sleep 2
  out=$($D page --port $port 2>&1); [[ $out == PAGE* ]] || break
done
ok "a call that is killed does not leave Firefox held" '[[ $out == PAGE* ]] || { echo "$out"; false; }'
ok "nor a process behind"                 '[ -z "$(mine "page --port $port")" ]'
ok "the focus stayed on the other window" '[[ $(xprop -root _NET_ACTIVE_WINDOW) == *$(printf "%x" "$W")* ]]'
# the same pages as in page.sh, in a Firefox of their own
stop_fox; for _ in $(seq 40); do ss -ltn | grep -q "127.0.0.1:$port " || break; sleep 0.3; done
. "$here/page_checks.sh"; web=$((20000 + RANDOM % 9000)); u=http://127.0.0.1:$web; /usr/bin/python3 "$here/page.py" $web & s=$!
mkdir -p "$prof"; HOME=$real_home DBUS_SESSION_BUS_ADDRESS=unix:path=$run/bus XDG_RUNTIME_DIR=$run systemd-run --user --scope --quiet --unit=glowhand-fox-$$-2 -E DISPLAY="$DISPLAY" \
  firefox --headless --profile "$prof" --no-remote --remote-debugging-port $port $u/late $u/kinds $u/hidden $u/plain $u/robot $u/empty >/dev/null 2>&1 &
for _ in $(seq 60); do [ "$($D page --port $port 2>/dev/null | grep -c "$u")" = 6 ] && break; sleep 0.5; done
page_checks Firefox $port; kill $s
echo "$pass passed, $fail failed"; [ $fail = 0 ]

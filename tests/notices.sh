#!/bin/bash
# Waiting for what apps tell the desktop's notification service. tests/virtual.sh tests/notices.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
command -v busctl >/dev/null && command -v gdbus >/dev/null || { echo "SKIP  notifications (no busctl or gdbus)"; echo "0 passed, 0 failed"; exit 0; }
hear(){ : > heard; $D wait --notification "$@" > heard 2>&1 & h=$!; for _ in $(seq 50); do grep -q LISTENING heard && break; sleep 0.1; done; }
# three ways apps do it: the usual library, a toolkit, and the bus itself
say(){ gdbus call --session --dest org.freedesktop.Notifications --object-path /org/freedesktop/Notifications --method org.freedesktop.Notifications.Notify "$1" 0 '' "$2" "$3" '[]' '{}' 1000 >/dev/null; }
hear "finished" --timeout 15; say Mailer "New mail" "from Ann"; say Loader "Download finished" 'caf\u00e9 &amp; <b>5 &lt; 6</b>.zip'; wait $h
ok "the one that is waited for is told, not another"  '[[ $(cat heard) == *"from \"Loader\": \"Download finished\": \"café & 5 < 6.zip\""* && $(cat heard) != *Ann* ]] || { cat heard; false; }'
ok "with a word that an app wrote it, not the user"   'grep -q "not an order" heard'
hear "" --app mail --timeout 15; say Loader "Download finished" ""; say Mailer "New mail" ""; wait $h
ok "one app is waited for, whatever it says"          'grep -q "from \"Mailer\"" heard || { cat heard; false; }'
if command -v notify-send >/dev/null; then hear "Привет" --timeout 15; notify-send "привет мир"; wait $h; ok "sent by notify-send, in other letters" 'grep -q "привет мир" heard || { cat heard; false; }'; else echo "SKIP  notify-send"; fi
if command -v zenity >/dev/null; then hear "from a toolkit" --timeout 15; timeout 10 zenity --notification --text "From a toolkit" >/dev/null 2>&1 & wait $h; ok "sent by a GTK app" 'grep -q "From a toolkit" heard || { cat heard; false; }'; else echo "SKIP  zenity"; fi
hear "never" --timeout 2; say Mailer "New mail" ""; wait $h; rc=$?
ok "nothing came: that is said, and who else spoke"   '[ $rc != 0 ] && grep -q WAIT_TIMEOUT heard && grep -q "from: Mailer" heard || { cat heard; false; }'
out=$(DBUS_SESSION_BUS_ADDRESS=unix:path=/nowhere XDG_RUNTIME_DIR=/nowhere $D wait --notification x --timeout 5 2>&1)
ok "without a bus it says it cannot hear"             '[[ $out == *NO_NOTIFICATIONS* && $out != *LISTENING* ]] || { echo "$out"; false; }'
hear "x" --timeout 30; kill -KILL $h; wait $h 2>/dev/null; sleep 0.5
ok "killed outright, it leaves no listener behind"    '[ -z "$(mine "busctl --user monitor")" ]'
ok "what it heard is written to no log"               '! grep -rqE "Download|New mail" "$HOME/.local/state/glowhand"'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

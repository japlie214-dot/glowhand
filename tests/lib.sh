# Shared by run.sh and more.sh; sourced, not run.
# The tests write to the home folder, ~/Projects included. In a real one they would mix with the user's files, and whoever
# tidies up afterwards deletes those too: it happened on 25 Dec 2026.
if [ "$(readlink -f "${HOME:-/}")" = "$(readlink -f "$(getent passwd "$(id -u)" | cut -d: -f6)")" ]; then
  echo "STOP: this test writes to the home folder and must not run in your real one. Run: tests/virtual.sh $0" >&2; exit 1
fi
here=$(dirname "$(readlink -f "$0")")
D=$here/../skills/glowhand/bin/hand; A=$here/app.py
export HAND=$D   # drafts and saved scripts run the program that is tested, not the one on the PATH
tmp=$(mktemp -d); cd "$tmp" || exit 1
pass=0; fail=0
ok(){ if eval "$2"; then echo "PASS  $1"; pass=$((pass+1)); else printf "\nFAIL  %s\n" "$1"; fail=$((fail+1)); fi; }
last(){ grep '^text' main.log | tail -1; }
win(){ local w; for _ in $(seq 30); do w=$($D windows | awk -F'\t' -v t="$1" '$3==t{print $1}'); [ -n "$w" ] && break; sleep 0.2; done; echo "$w"; }
clear_text(){ $D key --id "$W" --keys "ctrl+a delete" >/dev/null; sleep 0.2; }
# A real Chromium browser with an empty profile and a port of its own, in $port: `hand browser` always asks for 9222, which the
# browser in daily use may have, and so would each part of the suite that runs at the same time. False when there is none.
own_browser(){ local b real; for b in helium chromium google-chrome brave-browser microsoft-edge vivaldi; do real=$(command -v $b) && break; done; [ -n "$real" ] || return 1
  port=$(/usr/bin/python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
  # `hand browser` always asks for 9222, which the browser in daily use may have
  printf '#!/bin/bash\nargs=(); for a in "$@"; do [[ $a == --remote-debugging-port=* ]] && a=--remote-debugging-port=%s; args+=("$a"); done\nexec %s "${args[@]}"\n' "$port" "$real" > realbrowser; chmod +x realbrowser
  export GLOWHAND_BROWSER=$tmp/realbrowser
}
# only processes on this screen: the other half of the suite runs the same programs on its own
mine(){ local p; for p in $(pgrep -f "$1"); do tr '\0' '\n' </proc/$p/environ 2>/dev/null | grep -qx "DISPLAY=$DISPLAY" && echo $p; done; }
keep=$(xclip -selection clipboard -o 2>/dev/null)
trap '$D end >/dev/null; printf %s "$keep" | xclip -selection clipboard -i >/dev/null 2>&1; kill $(mine "$A") 2>/dev/null; rm -rf "$tmp"' EXIT


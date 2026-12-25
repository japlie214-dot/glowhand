#!/bin/bash
# What `hand page` makes of a page, in a Chromium-based browser. tests/virtual.sh tests/page.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"; . "$here/page_checks.sh"
for b in helium chromium google-chrome brave-browser microsoft-edge vivaldi; do real=$(command -v $b) && break; done
[ -n "$real" ] || { echo "SKIP  reading pages (no Chromium-based browser is installed)"; echo "0 passed, 0 failed"; exit 0; }
web=$((20000 + RANDOM % 9000)); port=$((web + 10000)); u=http://127.0.0.1:$web
/usr/bin/python3 "$here/page.py" $web & s=$!
"$real" --no-first-run --password-store=basic --user-data-dir="$tmp/prof" --remote-debugging-port=$port $u/late $u/kinds $u/hidden $u/plain $u/robot $u/empty >/dev/null 2>&1 & p=$!
$D find --title late --timeout 25 >/dev/null || $D windows
for _ in $(seq 40); do [ "$($D page --port $port 2>/dev/null | grep -c "$u")" = 6 ] && break; sleep 0.3; done
page_checks page $port
# a tab that opens this moment is read when it has opened, not as it was before
curl -s -X PUT "http://127.0.0.1:$port/json/new?$u/opening" >/dev/null; out=$($D page --port $port --tab 1 2>&1)
ok "a page that is just opening is waited for"            'has "opened at last"'
kill $p $s; wait $p 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

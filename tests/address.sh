#!/bin/bash
# `hand browser ADDRESS` as a person opens it: by the link on the page in front, else typed. tests/virtual.sh tests/address.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
unset HAND_PACE
own_browser || { echo "SKIP  opening addresses (no Chromium-based browser is installed)"; echo "0 passed, 0 failed"; exit 0; }
web=$((20000 + RANDOM % 9000)); u=http://127.0.0.1:$web; /usr/bin/python3 "$here/address.py" $web site.log & s=$!
for _ in $(seq 50); do curl -s "$u/ready" >/dev/null && break; sleep 0.1; done; : > site.log
$D begin >/dev/null
tabs(){ curl -s "http://127.0.0.1:$port/json/list" | /usr/bin/python3 -c 'import json,sys; print("\n".join(t["url"] for t in json.load(sys.stdin) if t["type"]=="page"))'; }
visit(){ $D browser "$@" > out 2>&1; r=$?; }
said(){ [ $r = 0 ] && grep -q "$1" out && tail -n1 site.log | grep -qx "$2" || { cat out site.log; false; }; }
visit "$u/first"
ok "the very first time the address is handed over"              '[ $r = 0 ] && grep -q LAUNCHED out && for _ in $(seq 50); do grep -q "GET /first from nowhere" site.log && break; sleep 0.1; done && grep -q /first site.log || { cat out; false; }'
W=$($D find --title "Page first" --timeout 10 | grep -oE '^[0-9]+' | head -1); $D close --id "$W" >/dev/null
for _ in $(seq 80); do curl -s "http://127.0.0.1:$port/json/version" >/dev/null || break; sleep 0.1; done; sleep 0.5
visit "$u/"
ok "a browser that was closed is opened, and the address typed"  'said "OPENED tab .*Front page.*typed into the address bar" "GET / from nowhere"'
n=$(tabs | wc -l); visit "$u/near"
ok "a link on the page in front is clicked"                      'said "OPENED tab .*Page near.*clicked the link" "GET /near from $u/"'
ok "in a tab of its own: the page that was open stays"           '[ $(tabs | wc -l) = $((n+1)) ] && tabs | grep -qx "$u/" || { tabs; false; }'
visit "127.0.0.1:$web/other"
ok "without a link the address is typed"                         'said "OPENED tab .*Page other.*typed" "GET /other from nowhere"'
# typing "…/ot" would be completed to the page visited just now
visit "$u/ot"
ok "what the browser completes by itself is not taken"           'said "OPENED tab .*Page ot\"" "GET /ot from nowhere"'
# the front page in front again
front(){ local id; id=$(curl -s "http://127.0.0.1:$port/json/list" | /usr/bin/python3 -c 'import json,sys; print([t["id"] for t in json.load(sys.stdin) if t["url"]==sys.argv[1]][0])' "$u/")
  curl -s "http://127.0.0.1:$port/json/activate/$id" >/dev/null; W=$($D find --title "Front page" --timeout 5 | grep -oE '^[0-9]+' | head -1); }
front
visit "$u/deep#part"
ok "a link far down is scrolled to and clicked"                  'said "OPENED tab .*Page deep.*clicked the link" "GET /deep from $u/"'
front; $D look --id "$W" --match "near page" > seen 2>&1
ok "and the page is back where it was"                           'grep -qi "near page" seen || { cat seen; false; }'
visit "$u/covered"
ok "a link under something else is not clicked, but typed"       'said "OPENED tab .*Page covered.*typed" "GET /covered from nowhere"'
front; visit "$u/dead"
ok "a link that opens nothing: it says so, and types"            'grep -q "NOTE.*opened no tab" out && said "OPENED tab .*Page dead.*typed" "GET /dead from nowhere"'
t0=$SECONDS; visit "$u/bare"
ok "a page that has no title is not waited for in vain"          'said "OPENED tab .*(no title yet)" "GET /bare from nowhere" && [ $((SECONDS-t0)) -lt 13 ]'
visit "$u/slow"
ok "a page that takes long is not given a title it has not told"  '[ $r = 0 ] && grep -q "OPENED tab .*(no title yet)" out || { cat out; false; }'
long="$u/long?$(printf 'word%.0s' $(seq 70))"; visit "$long"
ok "a long address arrives whole"                                'said "OPENED tab" "GET ${long#"$u"} from nowhere"'
echo "<title>A file</title>text" > "a file #1.html"; visit "a file #1.html"
ok "a file is opened by its name"                                '[ $r = 0 ] && grep -q "OPENED tab .*A file.*file:///.*%231.html" out || { cat out; false; }'
: > site.log; HAND_PACE=quick $D browser "$u/quick" > out 2>&1; for _ in $(seq 30); do grep -q quick site.log && break; sleep 0.1; done
ok "quick: handed to the browser at once"                        'grep -q "GET /quick" site.log && ! grep -q "address bar" out || { cat out site.log; false; }'
$D page --port $port --check > out 2>&1; r=$?
ok "what sites can see: not automated, and why else"             '[ $r = 0 ] && grep -q "^not so.*automated" out && grep -qE "^(NO_SIGN|SIGNS)" out || { cat out; false; }'
# a browser that does show signs: without a window, and saying itself that it is automated; and one that does not name its graphics card
look_at(){ local p; p=$(/usr/bin/python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
  "$(sed -n 's/^exec \([^ ]*\) .*/\1/p' realbrowser)" --headless --no-first-run --user-data-dir="$tmp/$1" --remote-debugging-port=$p "${@:2}" about:blank >/dev/null 2>&1 & local b=$!
  for _ in $(seq 60); do curl -s "http://127.0.0.1:$p/json/list" | grep -q '"page"' && break; sleep 0.2; done; $D page --port $p --check > out 2>&1; kill $b; wait $b 2>/dev/null; }
look_at signs --enable-automation
ok "a browser with signs is told by them"                        'grep -q "^SEEN.*automated.*Next: " out && grep -q "^SEEN.*headless" out && grep -qE "^SIGNS [2-5] of 5" out || { cat out; false; }'
look_at nocard --disable-3d-apis --disable-gpu
ok "what the browser does not tell is unknown, not fine"         'grep -q "^unknown.*graphics card" out && ! grep -q "^not so.*graphics card" out || { cat out; false; }'
out=$(HAND_PACE= $D browser "javascript:alert(1)" 2>&1)
ok "a script is never typed into the address bar"                '[[ $out != *"address bar"* ]] || { echo "$out"; false; }'
$D end >/dev/null; kill $s; wait $s 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

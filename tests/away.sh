#!/bin/bash
# `hand page ADDRESS`: read out of sight, and what changed since. tests/virtual.sh tests/away.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
own_browser || { echo "SKIP  reading addresses (no Chromium-based browser is installed)"; echo "0 passed, 0 failed"; exit 0; }
web=$((20000 + RANDOM % 9000)); u=http://127.0.0.1:$web; /usr/bin/python3 "$here/away.py" $web & s=$!
for _ in $(seq 50); do curl -s "$u/front" >/dev/null && break; sleep 0.1; done
HAND_PACE=quick $D browser "$u/front" >/dev/null 2>&1; W=$($D find --title "Mine" --timeout 20 | grep -oE '^[0-9]+' | head -1); $D end >/dev/null; sleep 1
all(){ curl -s "http://127.0.0.1:$port/json/list" | /usr/bin/python3 -c 'import json,sys; print(sorted(t["url"] for t in json.load(sys.stdin) if "extension" not in t["url"]))'; }
saved(){ find "$HOME" -name 'away*' -o -name '*.crdownload' | grep -v realbrowser; }
read_(){ out=$($D page --port $port "$@" 2>&1); r=$?; }
was=$(all); front=$(xprop -root _NET_ACTIVE_WINDOW); 
# the tabs and the page; between them stand icons of extensions, which change by themselves
G=$($D windows | awk -F'\t' -v w="$W" '$1==w{print $2}'); IFS=', x' read -r X Y w h <<< "$G"
look(){ $D shot --region "$X,$Y,$w,38" --out "$1-tabs.png" >/dev/null; $D shot --region "$X,$((Y+100)),$w,$((h-100))" --out "$1-page.png" >/dev/null; }
look a
read_ "$u/lines" --numbered
ok "an address is read, its lines with numbers"        '[ $r = 0 ] && [[ $out == *"PAGE \"Lines\""* ]] && grep -qx " *1  one" <<< "$out" && grep -qx " *[0-9]*  - four" <<< "$out" || { echo "$out"; false; }'
read_ "$u/wide"
ok "as on a window of the usual width"                 '[[ $out == *"only on a wide window"*"width 1280"* ]] || { echo "$out"; false; }'
read_ "$u/hop"; ok "a forwarded address is followed"   '[[ $out == *"$u/lines"*three* ]] || { echo "$out"; false; }'
read_ "$u/late"; ok "a page that takes six seconds is waited for" '[[ $out == *"here at last"* ]] || { echo "$out"; false; }'
read_ "$u/box"; ok "message boxes hold nothing up, and are refused" '[[ $out == *"PAGE \"Box\""*"after the boxes"* ]] || { echo "$out"; false; }'
read_ "$u/login"; ok "a page that wants a sign-in says so" '[[ $out == *"error 401"* || $out == *PAGE_NOT_OPENED* ]] || { echo "$out"; false; }'
for p in zip moved; do read_ "$u/$p"; ok "/$p is a file: told, and not saved" '[ $r != 0 ] && [[ $out == *IS_A_FILE*zip* ]] && [ -z "$(saved)" ] || { echo "$out"; saved; false; }'; done
read_ "$u/inner"; ok "a file inside a page is left out" '[[ $out == *"a page with a file in it"* ]] && [ -z "$(saved)" ] || { echo "$out"; saved; false; }'
read_ "$u/then"; ok "a download that starts by itself is not saved" 'sleep 1; [ -z "$(saved)" ] || { echo "$out"; saved; false; }'
read_ "http://127.0.0.1:1/"; ok "one that cannot be reached is an error" '[ $r != 0 ] && [[ $out == *PAGE_NOT_OPENED*CONNECTION* || $out == *PAGE_NOT_OPENED*UNSAFE* ]] || { echo "$out"; false; }'
read_ "javascript:alert(1)//."; ok "a script is no address"   '[ $r != 0 ] && [[ $out == *NOT_AN_ADDRESS* ]] || { echo "$out"; false; }'
read_ "$u/lines" --into x --type y; ok "nothing is typed out of sight" '[ $r != 0 ] && [[ $out == *OPTIONS_CLASH* ]] || { echo "$out"; false; }'
read_ "$u/shop" --changes; ok "the first time a page is kept"   '[[ $out == *KEPT* ]] && [ "$(stat -c %a "$HOME"/.local/share/glowhand/pages/*)" = 600 ] || { echo "$out"; false; }'
read_ "$u/shop" --changes; ok "then only what came and went is told" '[[ $out == *"CHANGES since it was read"*"- Price \$50"*"+ Price \$49"* && $out != *Delivery* && $out != *Menu* ]] || { echo "$out"; false; }'
read_ "$u/shop" --changes; ok "an error of the site is not taken for a change" '[[ $out == *"error 503"*NOT_COMPARED* ]] || { echo "$out"; false; }'
read_ "$u/shop#reviews" --changes; ok "and what was kept before it still counts" '[[ $out == *"- Price \$49"*"- In stock"*"+ Price \$47"*"+ Sold out"* && $out != *Delivery* ]] || { echo "$out"; false; }'
read_ "$u/lines" --changes >/dev/null; read_ "$u/lines" --changes; ok "nothing new is said to be nothing new" '[[ $out == *NO_CHANGES* ]] || { echo "$out"; false; }'
back(){ local f; f=$(grep -l "$1" "$HOME"/.local/share/glowhand/pages/* | head -1); sed -i "1s/.*/$(($(head -1 "$f") - $2))/" "$f"; sed -i "s/Jetzt .*/Jetzt $(date -d "-$2 seconds" +%H:%M)/" "$f"; }
read_ "$u/ago" --changes; back /ago 600; read_ "$u/ago" --changes
ok "a clock and an age that only grew are no news, in German too" '[[ $out == *"+ Aufrufe 1"*"(2 lines differ only in a clock"* && $out != *Ente* && $out != *Jetzt* ]] || { echo "$out"; false; }'
read_ "$u/ago" --changes >/dev/null; back /ago 600; read_ "$u/ago" --changes
ok "an age that shrank is"                             '[[ $out == *"- Ente, vor 13 Minuten"*"+ Ente, vor 2 Minuten"* ]] || { echo "$out"; false; }'
read_ "$u/tick" --changes --match stock --timeout 30 --every 1
ok "it waits until the words asked for change"         '[ $r = 0 ] && [[ $out == *"CHANGES in lines with \"stock\""*"- Stock 0"*"+ Stock 7"*"1 line changed without"* && $out != *"+ Visits"* && $out != *KEPT* ]] || { echo "$out"; false; }'
read_ "$u/lines" --changes --timeout 3 --every 1; ok "and says when nothing came" '[ $r != 0 ] && [[ $out == *WAIT_TIMEOUT*"read "[2-4]" times"* ]] || { echo "$out"; false; }'
read_ "$u/lines" --timeout 3; ok "only changes are waited for" '[ $r != 0 ] && [[ $out == *OPTIONS_CLASH*"--changes --timeout"* ]] || { echo "$out"; false; }'
read_ "$u/lines" --match FOUR --numbered; ok "only the lines with some words" 'grep -qx " *[0-9]*  - four" <<< "$out" && [[ $out != *three* ]] || { echo "$out"; false; }'
printf 'Page\n%s/lines\n%s/zip\n%s/hop\n' "$u" "$u" "$u" > pages.csv
printf '#!/bin/bash\n# task: Collect\n# ask page "Page" text\nset -euo pipefail\nout=$("$HAND" page --port %s "$page")\necho "RESULT Title=$(sed -n "s/^PAGE \\"\\(.*\\)\\"  .*/\\1/p" <<< "$out")"\n' "$port" > collect.sh
$D task add collect.sh >/dev/null 2>&1; out=$($D task run collect --table pages.csv 2>&1)
ok "a table of addresses becomes a table of what they say" 'grep -q "^$u/lines,Lines,\"*done" "pages - results.csv" && grep -q "^$u/zip,,failed,\"*IS_A_FILE" "pages - results.csv" && grep -q "^$u/hop,Lines,\"*done" "pages - results.csv" || { echo "$out"; cat "pages - results.csv"; false; }'
( $D page --port $port "$u/late" > /dev/null 2>&1 ) & sleep 1.5; mid=$(all); for p in $(mine "page --port $port"); do kill -KILL $p; done; sleep 1
ok "it was there, and is gone when it is killed"       '[[ $mid == *late* ]] && [ "$(all)" = "$was" ] || { echo "$mid"; all; false; }'
look b; $D windows > w.txt
ok "the browser of the person looks as before"         'for i in tabs page; do /usr/bin/python3 "$here/same_picture.py" a-$i.png b-$i.png || break; [ $i = page ]; done && [ "$(xprop -root _NET_ACTIVE_WINDOW)" = "$front" ] && [ "$(grep -ci helium w.txt)" -le 1 ] || { cat w.txt; false; }'
kill $s; wait $s 2>/dev/null; $D close --id "$W" >/dev/null 2>&1
echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# Pictures do not show passwords, and a point read off a picture is pressed only while it shows the same. tests/virtual.sh tests/guarded.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_PACE=quick; $D begin >/dev/null
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
not(){ local w; for w in "$@"; do [[ $out != *"$w"* ]] || { echo "with: $w"; echo "$out" | head -30; return 1; }; done; }
# the point of the picture where a control is: from the screen, back through the numbers `shot` gives
map(){ local p k x y; p=$($D tree --id "$W" --compact --match "$1" | grep -oE '[0-9]+,[0-9]+' | head -1); k=$(sed -n 's|.*image_x / ||p' <<<"$out"); x=$(sed -n 's|^screen_x = \([-0-9]*\).*|\1|p' <<<"$out"); y=$(sed -n 's|^screen_y = \([-0-9]*\).*|\1|p' <<<"$out")
  awk -v p="$p" -v k="$k" -v x="$x" -v y="$y" 'BEGIN{split(p,a,","); printf "%d,%d", (a[1]-x)*k, (a[2]-y)*k}'; }
# how much of the box round a point of the picture is black, in hundredths
black(){ /usr/bin/python3 - "$1" "$2" <<'P'
import sys, gi; gi.require_version("GdkPixbuf", "2.0"); from gi.repository import GdkPixbuf
p = GdkPixbuf.Pixbuf.new_from_file(sys.argv[1]); x, y = map(int, sys.argv[2].split(",")); d, s, n = p.get_pixels(), p.get_rowstride(), p.get_n_channels()
v = [max(d[j * s + i * n: j * s + i * n + 3]) < 12 for j in range(y - 3, y + 4) for i in range(x - 40, x + 41)]; print(100 * sum(v) // len(v))
P
}
for kit in gtk3 qt; do
  : > guarded.log; /usr/bin/python3 "$here/guarded.py" $kit 2>/dev/null & p=$!; sleep 1.5
  kill -0 $p 2>/dev/null || { echo "SKIP  $kit is not installed for Python"; continue; }
  W=$($D find --title guarded-$kit --timeout 30); [ -n "$W" ] || { ok "$kit: the window opens" false; continue; }; $D wait --id "$W" >/dev/null
  out=$($D shot --id "$W" --out one.png 2>&1)
  ok "$kit: it says how many boxes are blacked out"    'says "2 password or card boxes are blacked out"'
  ok "$kit: the password and the card number are black" '[ "$(black one.png "$(map Password)")" = 100 ] && [ "$(black one.png "$(map "Card number")")" = 100 ]'
  ok "$kit: an ordinary field and an empty one are not" '[ "$(black one.png "$(map Name)")" -lt 60 ] && [ "$(black one.png "$(map Pin)")" -lt 60 ]'
  $D click --id "$W" --match Reveal >/dev/null; $D wait --id "$W" >/dev/null
  out=$($D shot --id "$W" --out two.png 2>&1);        ok "$kit: revealed by the person, still black"   '[ "$(black two.png "$(map Password)")" = 100 ]'
  out=$($D shot --out whole.png 2>&1);                ok "$kit: on a picture of the whole screen too"  'says "2 password" && [ "$(black whole.png "$(map Password)")" = 100 ]'
  out=$($D tree --id "$W" 2>&1; $D look --id "$W" 2>&1); ok "$kit: nor is it told in words"            'says "Ann Example" && not hunter2x 4111'
  if command -v tesseract >/dev/null; then out=$($D text --id "$W" 2>&1); ok "$kit: nor read off the screen" 'says "Save draft" && not hunter2 4111'; fi
  # --- the spot ---
  $D shot --id "$W" --out p.png > note; out=$(cat note); at=$(map "Save draft")
  out=$($D click --id "$W" --pic "$at" 2>&1);         ok "$kit: the same as on the picture: pressed"    'says CLICKED && grep -q "pressed Save draft" guarded.log'
  out=$($D click --id "$W" --pic "$at" 2>&1);         ok "$kit: again, with the pointer on it: pressed" '[ "$(grep -c "pressed Save draft" guarded.log)" = 2 ]'
  out=$(cat note); name=$(map Name); $D click --id "$W" --pic "$name" >/dev/null; sleep 0.7
  out=$($D click --id "$W" --pic "$name" 2>&1);       ok "$kit: a field with the text cursor in it"     'says CLICKED'
  out=$(cat note); secret=$(map Password); out=$($D click --id "$W" --pic "$secret" 2>&1); ok "$kit: what was blacked out is not judged" 'says CLICKED'
  $D move --id "$W" --x 300 --y 200 >/dev/null
  out=$($D click --id "$W" --pic "$at" 2>&1);         ok "$kit: the window was moved: still pressed"    '[ "$(grep -c "pressed Save draft" guarded.log)" = 3 ]'
  kill -USR1 $p; sleep 0.4
  out=$($D click --id "$W" --pic "$at" 2>&1);         ok "$kit: another button there: refused"          'says PICTURE_OUTDATED "nothing was pressed" "shot --id $W" "nothing was sent" && ! grep -q Erase guarded.log'
  out=$($D drag --id "$W" --pic "$at" --by 40,0 2>&1); ok "$kit: nor dragged from there"                'says PICTURE_OUTDATED && ! grep -q Erase guarded.log'
  $D shot --id "$W" --out p.png >/dev/null
  out=$($D click --id "$W" --pic "$at" 2>&1);         ok "$kit: with a new picture it is pressed"       'grep -q "pressed Erase everything" guarded.log'
  kill -USR2 $p; sleep 0.4; $D shot --id "$W" --out p.png > note; k=$(sed -n 's|.*image_x / ||p' note)
  spot=$(/usr/bin/python3 -c "import sys, gi; gi.require_version('GdkPixbuf','2.0'); from gi.repository import GdkPixbuf; p=GdkPixbuf.Pixbuf.new_from_file('p.png'); print(f'{p.get_width()//2},{p.get_height()-30}')")
  out=$($D click --id "$W" --pic "$spot" 2>&1);       ok "$kit: what keeps moving is let through, with a note" 'says CLICKED && grep -q "pressed moving" guarded.log'
  kill $p; wait $p 2>/dev/null
done
# a web page: its boxes are found as well, and a list that has moved up is not what the picture showed
if own_browser; then
  { echo '<!doctype html><title>guarded web</title><body style="font:16px sans-serif"><p><label>Name <input value="Ann Example"></label><p><label>Password <input id=s type=password value=hunter2x></label><p><label>Card number <input value="4111 1111 1111"></label><p><button onclick="s.type=`text`">Reveal</button><div>'
    for i in $(seq 90); do echo "<p><button onclick=\"document.title='chosen $i'\">Entry number $i</button>"; done; } > web.html
  $D browser "file://$PWD/web.html" >/dev/null 2>&1; W=$($D find --title "guarded web" --timeout 45); $D wait --id "$W" --timeout 15 >/dev/null
  for _ in $(seq 40); do $D tree --id "$W" --compact --match Reveal | grep -q Reveal && break; sleep 0.3; done
  out=$($D shot --id "$W" --out web.png 2>&1);        ok "web: both boxes are black"                   'says "2 password" && [ "$(black web.png "$(map Password)")" = 100 ] && [ "$(black web.png "$(map "Card number")")" = 100 ] && [ "$(black web.png "$(map Name)")" -lt 60 ]'
  $D click --id "$W" --match Reveal >/dev/null; sleep 0.5
  out=$($D shot --id "$W" --out web2.png 2>&1);       ok "web: revealed, still black"                  '[ "$(black web2.png "$(map Password)")" = 100 ]'
  at=$(map "Entry number 3"); xdotool click 5 click 5 click 5; sleep 1
  out=$($D click --id "$W" --pic "$at" 2>&1);         ok "web: the page was scrolled: refused"         'says PICTURE_OUTDATED "nothing was sent" && ! $D windows | grep -q chosen'
  out=$($D shot --id "$W" --out web3.png 2>&1); n=$($D tree --id "$W" --compact | grep -oE 'Entry number [0-9]+' | sed -n 3p); at=$(map "$n")
  out=$($D click --id "$W" --pic "$at" 2>&1); sleep 0.5; ok "web: with a new picture it is pressed"    '$D windows | grep -q "chosen ${n##* }"'
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

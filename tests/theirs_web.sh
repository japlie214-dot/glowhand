#!/bin/bash
# Two at one desk, with a form on a web page. tests/virtual.sh tests/theirs_web.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -20; return 1; }; done; }
field(){ $D tree --id "$1" --match "$2" --full 2>/dev/null | grep -v "^ *label" | grep -oE '="[^"]*"' | head -1 | tr -d '="'; }
export HAND_REST=3   # so many seconds they have to be still, instead of 8: enough for one who does not think
agent(){ : > out; "$D" "$@" > out 2>&1 & t=$!; }
done_(){ wait $t; code=$?; out=$(cat out); }
app(){ /usr/bin/python3 "$here/desk.py" "$1" 2>/dev/null & eval "p_$1=$!"; local w; w=$($D find --title "$1" --timeout 30); $D wait --id "$w" >/dev/null; echo "$w" > "$1.id"; }
spot(){ $D tree --id "$1" --compact --match "$2" | grep -oE '" [0-9]+,[0-9]+' | head -1 | tr -d '" '; }
if own_browser; then
  echo '<!doctype html><title>two web</title><body style="font:20px sans-serif;margin:30px"><p><label>First <input id=a size=60></label><p><label>Count <input type=number></label><p><label>Day <select><option>Monday<option>Friday</select></label><p><label>Last <input size=60></label><p><button onclick="document.title=this.textContent">Send it</button>' > two.html
  $D browser "file://$PWD/two.html" >/dev/null 2>&1; B=$($D find --title "two web" --timeout 45); $D move --id "$B" --x 40 --y 40 --width 1000 --height 700 >/dev/null; $D wait --id "$B" --timeout 15 >/dev/null; for _ in $(seq 40); do $D tree --id "$B" --compact --match First | grep -q First && break; sleep 0.3; done
  app mine; M=$(cat mine.id); $D move --id "$M" --x 1100 --y 300 >/dev/null; $D begin >/dev/null; was=$(cat mine.txt); more=""
  $D fill --id "$B" "First=same" >/dev/null 2>&1; $D fill --id "$B" "First=same" > out 2>&1; code=$?; out=$(cat out); ok "web: a field that holds it already is no error" '[ $code = 0 ] && says "FILLED 1"'
  for at in 0.4 0.7 1 1.4 2 3 4; do
    $D fill --id "$B" "First=" "Last=" >/dev/null 2>&1
    agent fill --id "$B" "First=Rosa Lind of the garden club" "Count=24" "Day=Friday" "Last=by the side gate"; sleep $at; they to 1400,500 click key End type "x"; more+=x; done_
    now="$(field "$B" First)|$(field "$B" Last)"
    ok "web: a form, taken over after $at s, is whole in the end" '[ $code = 0 ] && says "FILLED 4" && [ "$now" = "Rosa Lind of the garden club|by the side gate" ] && [ "$(cat mine.txt)" = "$was$more" ] || { echo "$out"; echo "$now"; cat mine.txt; false; }'
  done
  for at in 0.6 1.2 1.8; do
    $D fill --id "$B" "First=" "Last=" >/dev/null 2>&1
    agent fill --id "$B" "First=Rosa Lind of the garden club" "Last=by the side gate"; sleep $at; they to 700,600 click; done_; now="$(field "$B" First)|$(field "$B" Last)"
    ok "web: a press beside the fields after $at s loses no letter"  '[ $code = 0 ] && [ "$now" = "Rosa Lind of the garden club|by the side gate" ] || { [ $code = 1 ] && says _MIDSEND; } || { echo "$out"; echo "$now"; false; }'
  done
  $D end >/dev/null; $D close --id "$B" >/dev/null 2>&1
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
kill $p_mine 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# The person clicks into the next field just as the agent is about to write there, which ends its step: what they write then stays, at several moments.
# tests/virtual.sh tests/cutshort.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_REST=3
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -20; return 1; }; done; }
quiet(){ [[ $out != *THEY_CHANGED* && $out != *KEPT* ]] || { echo "$out"; false; }; }
now(){ $D tree --id "$W" --match "$1" --compact 2>/dev/null | grep -v "^ *label" | grep -oE '="[^"]*"| on\b' | head -1 | sed 's/^="//;s/"$//;s/^ //'; }
agent(){ : > out; "$D" "$@" > out 2>&1 & t=$!; }
done_(){ wait $t; code=$?; out=$(cat out); }
at(){ $D tree --id "$W" --compact --match "$1" | grep -v '^label' | grep -oE '" [0-9]+,[0-9]+' | head -1 | tr -d '" '; }
if own_browser; then
  $D begin "Order for the garden club" >/dev/null; $D browser "about:blank" >/dev/null 2>&1
  # an offer that lies over the page when they are done, and a real number field
  echo '<!doctype html><meta charset=utf-8><title>offer web</title><body style="font:20px sans-serif;margin:30px"><p><label>Name <input size=50></label><p><label>Amount <input id=q type=number style="width:300px"></label><p><label>Note <input size=50></label><dialog id=d><p>Ten per cent off</p><button onclick="d.close()">No thanks</button></dialog><script>q.oninput=()=>{if(q.value==36)setTimeout(()=>d.showModal(),300)}</script>' > offer.html
  $D browser "file://$PWD/offer.html" >/dev/null 2>&1; W=$($D find --title "offer web" --timeout 30); for _ in $(seq 40); do [ -n "$(at Amount)" ] && break; sleep 0.3; done; q=$(at Amount)
  ok "web: an empty number field is empty, not 0"                  '! $D tree --id "$W" --match Amount --compact | grep -q "=\"" || { $D tree --id "$W" --match Amount --compact; false; }'
  offer(){ # $1 when they reach in
    ok "web, $1: the offer covers the field that they changed"      'for _ in 1 2 3 4 5 6 7 8; do [ -n "$(at "No thanks")" ] && break; sleep 0.3; done; [ -n "$(at "No thanks")" ] || { echo "$out"; false; }'
    sleep 1; first=$out; agent click --id "$W" --match "No thanks"; done_; first+=$out; sleep 1.2; agent fill --id "$W" "Name=Rosa Lind of the garden club" "Amount=24"; done_; first+=$out
    ok "web, $1: when it is gone, their number stands and is told"  '[ "$(now Amount)" = 36 ] && says "KEPT \"Amount\"" && [[ $first == *"THEY_CHANGED \"Amount\""* ]] || { echo "$first"; now Amount; false; }'
    agent fill --id "$W" "Amount=24"; done_
    ok "web, $1: asked for once more, it is written"                '[ "$(now Amount)" = 24 ] || { echo "$out"; now Amount; false; }'; }
  again(){ $D key --id "$W" --keys F5 >/dev/null; sleep 1; for _ in $(seq 40); do [ -n "$(at Amount)" ] && break; sleep 0.3; done; $D click --id "$W" --match Name >/dev/null; sleep 1.2; }
  # several moments: before it begins to write the next field, as it does, and just after
  for when in 1.35 1.5 1.65; do again; agent fill --id "$W" "Name=Rosa Lind of the garden club, who has ordered here for years" "Amount=24"; sleep $when; they to "$q" click type 36; done_; offer "as a step is cut short ($when s)"; done
  $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  the pages (no Chromium-based browser is installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

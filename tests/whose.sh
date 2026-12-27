#!/bin/bash
# Whose change it was, on pages that do things of their own: one that fills in a number itself, one that lays an offer over the field.
# tests/virtual.sh tests/whose.sh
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
  $D begin "Order for the garden club" >/dev/null
  $D browser "about:blank" >/dev/null 2>&1
  # a page that changes a number itself while they are there: that is not their word
  echo '<!doctype html><meta charset=utf-8><title>pushy web</title><body style="font:20px sans-serif;margin:30px"><p><label>Name <input size=50></label><p><label>Quantity <input id=q size=50></label><p><label><input id=g type=checkbox> Insurance</label><p style="margin-top:200px">Some text.<script>addEventListener("mousedown",e=>{if(e.isTrusted&&e.clientY>330)setTimeout(()=>{q.value="240";g.checked=true},200)})</script>' > pushy.html
  $D page --open "file://$PWD/pushy.html" >/dev/null 2>&1; $D browser "file://$PWD/pushy.html" >/dev/null 2>&1; W=$($D find --title "pushy web" --timeout 30); for _ in $(seq 40); do [ -n "$(at Quantity)" ] && break; sleep 0.3; done
  $D fill --id "$W" "Name=Rosa" "Quantity=24" >/dev/null; sleep 1.2; q=$(at Quantity); they to $((${q%,*}+60)),$((${q#*,}+330)) click; agent fill --id "$W" "Name=Rosa Lind" "Quantity=24" "Insurance=off"; done_
  ok "web: what the page changed is not taken for their word"      '[[ $out != *THEY_CHANGED* && $out != *KEPT* ]] && [ "$(now Quantity)" = 24 ] && [ "$(now Insurance)" != on ] || { echo "$out"; now Quantity; now Insurance; false; }'
  sleep 1; they to $((${q%,*}+60)),$((${q#*,}+330)) click; agent click --id "$W" --match Name; done_
  ok "web: but it is told, as what it is"                          'says "CHANGED_BY_ITSELF \"Quantity\"" "\"240\"" || { echo "$out"; false; }'
  # they write in one field, and the page changes another one by it: nobody can know whether they meant that
  echo '<!doctype html><meta charset=utf-8><title>linked web</title><body style="font:20px sans-serif;margin:30px"><p><label>Name <input size=50></label><p><label>Quantity <input id=q size=50></label><p><label>Boxes <input id=b size=50></label><script>b.oninput=()=>{q.value=b.value*12}</script>' > linked.html
  $D browser "file://$PWD/linked.html" >/dev/null 2>&1; W=$($D find --title "linked web" --timeout 30); for _ in $(seq 40); do [ -n "$(at Quantity)" ] && break; sleep 0.3; done
  $D fill --id "$W" "Name=Rosa" "Quantity=24" >/dev/null; sleep 1.2; they to "$(at Boxes)" click type 4; agent click --id "$W" --match Name; done_
  ok "web: what followed from their writing is asked about"        'says "THEY_CHANGED \"Boxes\"" "MAYBE_THEIRS \"Quantity\"" "ask them" || { echo "$out"; false; }'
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
  $D click --id "$W" --match Name >/dev/null; sleep 1.2; they to "$q" click type 36; agent fill --id "$W" "Name=Rosa Lind of the garden club" "Amount=24"; done_; offer "before a step"
  again(){ $D key --id "$W" --keys F5 >/dev/null; sleep 1; for _ in $(seq 40); do [ -n "$(at Amount)" ] && break; sleep 0.3; done; $D click --id "$W" --match Name >/dev/null; sleep 1.2; }
  # quicker than the look at the fields after a step, as on a busy computer: that look is taken away here
  again; rm -f "$XDG_RUNTIME_DIR/glowhand/fields-$W"; they to "$q" click type 36; agent fill --id "$W" "Name=Rosa Lind of the garden club" "Amount=24"; done_; offer "right after a step"
  again
  agent fill --id "$W" "Name=Rosa Lind of the garden club, who has ordered here for many years" "Amount=24"; sleep 2.2; they to "$q" click type 36; done_; offer "within a step"
  # the click into the next field comes as the agent is about to write, and ends its step
  again; agent fill --id "$W" "Name=Rosa Lind of the garden club, who has ordered here for years" "Amount=24"; sleep 1.6; they to "$q" click type 36; done_; offer "as a step is cut short"
  $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  the pages (no Chromium-based browser is installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# After a job in a page the person changes something in it, and the agent hears what.
# tests/virtual.sh tests/stay_web.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export GLOWHAND_RIGHT=1 HAND_REST=1
own_browser || { echo "SKIP  staying in a page (no Chromium-based browser is installed)"; echo "0 passed, 0 failed"; exit 0; }
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
at(){ $D tree --id "$W" --compact --match "$1" | grep -v '^label' | grep -oE '" [0-9]+,[0-9]+' | head -1 | tr -d '" '; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
cat > web.html <<'H'
<!doctype html><meta charset=utf-8><title>stay web</title><body style="font:20px sans-serif;margin:30px"><h1>The plan</h1><p><label>Name <input value="Rosa" size=40></label><p><label>Letter <textarea rows=3 cols=60>Dear Rosa, see you on Monday at ten.</textarea></label>
<div contenteditable role=textbox aria-label=Editor style="border:1px solid;padding:8px"><p>One bee, two bees.</p><p>Three bees.</p></div>
<ul id=l><li>Hives <button onclick="this.parentNode.remove()">Remove hives</button><li>Winter <button onclick="this.parentNode.remove()">Remove winter</button></ul><div style="height:3000px"></div><p>The end of it
H
$D begin >/dev/null; $D browser "file://$PWD/web.html" >/dev/null 2>&1; W=$($D find --title "stay web" --timeout 45); $D wait --id "$W" >/dev/null; for _ in $(seq 40); do [ -n "$(at Name)" ] && break; sleep 0.3; done
$D click --id "$W" --match Name >/dev/null; $D end >/dev/null; sleep 0.5; $D __stay keep > kept; out=$($D __stay tell 2>&1)
ok "a page: nothing touched, nothing told"                 'grep -q "KEPT 1 windows" kept && says "NO_CHANGE seen"'
they to "$(at Letter)" click chord ctrl+End type " Bring wax."; they to "$(at Editor)" click chord ctrl+End type "Four"; they to "$(at "Remove hives")" click; sleep 1; out=$($D __stay tell 2>&1); echo "$out" > told
ok "a page: a field, an editor and a list"                 'says "Bring wax.\" put in" "Four" "Hives" && ! grep -qE "Winter|Rosa\"|The end|The plan" told || { cat told; false; }'
they to "$(at Name)" click wait 0.3; $D begin >/dev/null; $D scroll --id "$W" --amount 5 >/dev/null; $D end >/dev/null; sleep 0.5; out=$($D __stay tell 2>&1)
ok "a page: scrolled, it tells the same"                   'diff told <(echo "$out")'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

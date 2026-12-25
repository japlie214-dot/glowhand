#!/bin/bash
# Nothing is cut without saying so, and what is cut can still be found, used and read. tests/virtual.sh tests/long.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_PACE=quick; $D begin >/dev/null
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
not(){ [[ $out != *"$1"* ]] || { echo "$out" | head -30; false; }; }
for kit in gtk3 gtk4; do
  /usr/bin/python3 "$here/long.py" $kit 2>/dev/null & p=$!; W=$($D find --title long-$kit --timeout 45)
  [ -n "$W" ] || { ok "$kit: the window opens" false; continue; }; $D wait --id "$W" >/dev/null
  out=$($D tree --id "$W" --compact)
  ok "$kit: a long name is shown with its end, and a …"          'says "Report about" "…" "first part\"" "second part\"" "NOTE … stands where"'
  shown=$(grep -oP '^btn "\K[^"]*second part' <<<"$out"); out=$($D click --id "$W" --match "$shown" 2>&1)
  ok "$kit: click takes the name as it is shown"                 'says CLICKED && $D wait --id "$W" --text "pressed second part" --timeout 5 >/dev/null'
  shown=$($D look --id "$W" --plain | grep -oP '^btn "\K[^"]*first part'); out=$($D click --id "$W" --seen "$shown" 2>&1)
  ok "$kit: and as look shows it"                                'says CLICKED && $D wait --id "$W" --text "pressed first part" --timeout 5 >/dev/null'
  # only what glowhand itself shows of a name stands for it: "Preferences…" may be a button that is not there
  out=$($D click --id "$W" --match "Preferences…" 2>&1);         ok "$kit: click: a name that only begins so is not taken" 'says CONTROL_NOT_FOUND "nothing was sent"'
  out=$($D click --id "$W" --seen "Preferences…" 2>&1);          ok "$kit: nor by --seen"  'says CONTROL_NOT_FOUND "nothing was sent"'
  out=$($D fill --id "$W" "Favourite…=x" 2>&1);                  ok "$kit: nor by fill"    'says CONTROL_NOT_FOUND'
  out=$($D click --id "$W" --match "Report about…part" 2>&1);    ok "$kit: nor a name cut by hand" 'says CONTROL_NOT_FOUND "nothing was sent"'
  ok "$kit: and nothing was pressed or written"                  '[[ $($D tree --id "$W") != *"pressed preferences"* && $($D tree --id "$W") != *"wrote lake"* ]]'
  out=$($D tree --id "$W" --match otter);                        ok "$kit: words at the end of a long text are found and shown" 'says "the otter came" "…" NOTE'
  out=$($D tree --id "$W" --match otter --full);                 ok "$kit: --full shows it whole" 'says "Report about the ducks of the northern lakes and what they eat in the winter months, as counted by the people who live there, and then the otter" && not NOTE'
  out=$($D tree --id "$W" --match "the heron");                  ok "$kit: tree finds words far into a field"    'says "stands the heron"'
  out=$($D tree --id "$W" --compact --match "the heron");        ok "$kit: so does the short list"               'says "stands the heron" Story'
  out=$($D look --id "$W" --plain --match "the heron");          ok "$kit: so does look"                         'says "stands the heron" Story'
  out=$($D tree --id "$W" --compact --match unicorn);            ok "$kit: nothing found is not no controls"     'says NO_MATCH && not NO_CONTROLS'
  out=$($D wait --id "$W" --gone heron --timeout 1 2>&1);        ok "$kit: words far into a text are not gone"   'says WAIT_TIMEOUT'
  $D tree --id "$W" --compact >/dev/null; $D click --id "$W" --match Work >/dev/null
  out=$($D wait --id "$W" --text "finished now" --timeout 9 2>&1); ok "$kit: wait sees what is added at the end" 'says APPEARED'
  out=$($D tree --id "$W" --compact --changes);                  ok "$kit: and it counts as a change"            'says "+ input \"Story\"" && not NO_CHANGES'
  out=$($D fill --id "$W" "Nowhere=x" 2>&1);                     ok "$kit: a long list says how many more there are" '[[ $out =~ "and "[0-9]+" more" ]]'
  out=$($D fill --id "$W" "Note=$(printf 'word %.0s' $(seq 30))end" 2>&1); ok "$kit: a long value read back is marked as cut" 'says "…" "FILLED 1 field"'
  out=$($D fill --id "$W" "Password hints=about birds" 2>&1);    ok "$kit: a box for a long text may be about passwords" 'says "FILLED 1 field"'
  rm -f "$XDG_RUNTIME_DIR/glowhand/look-$W" "$XDG_RUNTIME_DIR"/glowhand/*"$W"*
  out=$($D click --id "$W" --seen 7 2>&1);                       ok "$kit: a number without a list is told"      'says NOT_LISTED "look --id $W" "nothing was sent"'
  out=$($D scroll --id "$W" --to "" 2>&1);                       ok "$kit: scroll needs words"                   'says MISSING_VALUE'
  kill $p; wait $p 2>/dev/null
done
out=$($D notes --app ducks --add "$(printf 'word %.0s' $(seq 90))END" 2>&1); ok "a note that is too long is refused, not cut" 'says NOTE_TOO_LONG "not kept" && [[ $($D notes --app ducks) == NO_NOTES* ]]'
if command -v tmux >/dev/null; then
  export TMUX_TMPDIR=$tmp; tmux new-session -d -s long -x 80 -y 10 'seq 1500; sleep 90'; sleep 1; q=$(tmux list-panes -a -F '#{pane_id}' | head -1)
  out=$($D panes --pane "$q");                                   ok "a terminal says how much is above what shows" '[[ $out =~ "+"([0-9]+)" lines above" ]] && [ "${BASH_REMATCH[1]}" -gt 1400 ]'
  out=$($D panes --pane "$q" --lines "$(grep -oE -- '--lines [0-9]+' <<<"$out" | grep -oE '[0-9]+')"); ok "and gives them all"        'grep -qx 1 <<<"$out" && grep -qx 1500 <<<"$out" && not "lines above"'
  tmux kill-server
fi
if own_browser; then
  /usr/bin/python3 - > long.html <<'P'
long = "What the people who live near the northern lakes have to say about the birds, in their own words, "
print("<!doctype html><title>long page</title>" + "".join(f"<p><label>{long}{e}<br><input id=i{i}></label>" for i, e in enumerate(["part one", "part two"])) + "".join(f"<button>B{i}</button> " for i in range(100)) + "<p><label>Favourite lake <input id=f></label>" + "<p>word " * 3000 + "THE END")
P
  $D browser "file://$PWD/long.html" >/dev/null 2>&1; for _ in $(seq 40); do $D page --port $port 2>/dev/null | grep -q northern && break; sleep 0.3; done
  out=$($D page --port $port);                                   ok "web: a cut page says how long it is, and what is left of the controls" '[[ $out =~ "cut at 8000 of "([0-9]+) ]] && says "more controls" "part two\""'
  n=$(grep -oE -- '--max [0-9]+' <<<"$out"); shown=$(grep -oP '^input:text "\K[^"]*part two' <<<"$out")
  out=$($D page --port $port $n --full);                         ok "web: and all of it can be had"              'says "THE END" "button \"B99\"" && not "more controls"'
  out=$($D page --port $port --into "$shown" --type here 2>&1);  ok "web: a field is found by its name as shown" '$D page --port $port | grep -q "part two.*=\"here\""'
  out=$($D page --port $port --into "Favourite…" --type x 2>&1); ok "web: a field that only begins so is not taken" 'says NO_SUCH_FIELD "nothing was sent"'
  out=$($D page --port $port --into "in their own words, part one" --type there 2>&1); ok "web: and by the end of a long name" '$D page --port $port | grep -q "part one.*=\"there\"" || { echo "$out"; false; }'
else echo "SKIP  a web page (no Chromium-based browser is installed)"; fi
$D end >/dev/null; echo "$pass passed, $fail failed"; [ $fail = 0 ]

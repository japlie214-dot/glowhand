#!/bin/bash
# The person tells the agent something on the screen: a button on the card in their turn, a field, and the agent hears it before its next step.
# tests/virtual.sh tests/said.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -20; return 1; }; done; }
field(){ $D tree --id "$1" --match "$2" --full 2>/dev/null | grep -v "^ *label" | grep -oE '="[^"]*"' | head -1 | tr -d '="'; }
agent(){ : > out; "$D" "$@" > out 2>&1 & t=$!; }
done_(){ wait $t; code=$?; out=$(cat out); }
# where the blue button on the card is, looked for on the screen as they do
button(){ /usr/bin/python3 - <<'P'
import os; os.environ["GDK_SCALE"] = "1"
import gi; gi.require_version("Gdk", "3.0"); from gi.repository import Gdk
r = Gdk.get_default_root_window(); p = Gdk.pixbuf_get_from_window(r, 0, 0, r.get_width(), r.get_height()); d, s, n = p.get_pixels(), p.get_rowstride(), p.get_n_channels()
for y in range(p.get_height() // 2, p.get_height(), 4):
    row = [x for x in range(p.get_width() * 2 // 3, p.get_width(), 4) if d[y*s+x*n:y*s+x*n+3] == bytes((24, 104, 200))]
    if len(row) > 50: print(f"{(row[0]+row[-1])//2},{y+12}"); break
P
}
/usr/bin/python3 "$here/desk.py" form 2>/dev/null & p=$!; F=$($D find --title form --timeout 30); $D move --id "$F" --x 60 --y 60 >/dev/null; $D end >/dev/null; sleep 6
$D begin "Put Rosa on the list" >/dev/null; long="the quick brown fox jumps over the lazy dog and runs on through the wide green field"
$D click --id "$F" --match Name >/dev/null; [ -z "$(button)" ]; none=$?
agent type --id "$F" --text "$long"; sleep 1.2; they nudge 25; sleep 0.7; b=$(button)
ok "in their turn the card has a button, and only then"                    '[ $none = 0 ] && [ -n "$b" ] || { echo "before: $none, now: $b"; false; }'
they to "${b:-10,10}" click; sleep 1; q=$(xwininfo -root -tree | grep -c '"glowhand-question"'); they type "make it Thursday" key Return; done_
ok "they press it and write; the agent stops and hears it word for word"   '[ $q = 1 ] && [ $code = 1 ] && says "ERROR THEY_SPOKE" "make it Thursday" || { echo "windows: $q"; echo "$out"; false; }'
now=$(field "$F" Name); ok "what it was doing goes no further, and their words are not in the app"  '[ ${#now} -lt ${#long} ] && [[ $long == "$now"* ]] || { echo "$now"; false; }'
sleep 0.8; agent click --id "$F" --match Save; done_; ok "then it goes on as told"    '[ $code = 0 ] && [ "$(cat form.log)" = Save ] || { echo "$out"; false; }'
: > form.log; they nudge 25; sleep 0.7; b=$(button); they to "$b" click; sleep 1; they type "not that one" key Return; sleep 0.5; agent click --id "$F" --match Delete; done_
ok "said between two steps: the next one is not done before it is heard"   '[ $code = 1 ] && says THEY_SPOKE "not that one" && [ ! -s form.log ] || { echo "$out"; cat form.log; false; }'
they nudge 25; sleep 0.7; b=$(button); they to "$b" click; sleep 1; they key Escape; sleep 4; agent click --id "$F" --match Save; done_
ok "Esc closes the field, and nothing was said"                            '[ $code = 0 ] && [ "$(cat form.log)" = Save ] && [ ! -e "$XDG_RUNTIME_DIR/glowhand/said" ] || { echo "$out"; cat form.log; false; }'
they nudge 25; sleep 0.7; b=$(button); xdotool version >/dev/null 2>&1; $D click --id "$F" --x "${b%,*}" --y "${b#*,}" >/dev/null 2>&1; sleep 0.5
ok "a program cannot open it, so nobody can speak for them"                '[ "$(xwininfo -root -tree | grep -c "\"glowhand-question\"")" = 0 ]'
they nudge 25; sleep 0.7; b=$(button); they to "$b" click; sleep 1; they type "one more thing" key Return; sleep 0.5; out=$($D end 2>&1); ok "said just before the end, it is heard too" 'says THEY_SPOKE "one more thing"'
# a script goes on after a command that failed, and an agent sends two steps at once: what was written before it heard them is not done
field_(){ sleep 0.8; $D click --id "$F" --match Name >/dev/null; : > form.log; : > out; }
press(){ they nudge 25; sleep 0.7; b=$(button); they to "$b" click; sleep 1; they type "$1" key Return; }
$D begin "Put Rosa on the list" >/dev/null; field_; bash -c '"$0" type --id "$1" --text "$2"; "$0" click --id "$1" --match Save' "$D" "$F" "$long" > out 2>&1 & t=$!; sleep 1.2; press "not that one"; done_
ok "the rest of a script is not done either"                               'says THEY_SPOKE "written before you heard" && [ ! -s form.log ] || { echo "$out"; cat form.log; false; }'
field_; PATH="$(dirname "$D"):$PATH" /usr/bin/python3 "$here/mcp_check.py" "$D" together "hand type --id $F --text '$long'; true" "sleep 1; hand click --id $F --match Save" > out 2>&1 & t=$!; sleep 1.8; press "wait, not yet"; done_; second=${out#*=== 2}; third=${second#*=== 3}; second=${second%%=== 3*}
ok "nor a step that was sent off together with the one that was stopped"   '[[ $second == *"written before you heard"*"wait, not yet"* ]] || { echo "$out"; false; }'
ok "once it has read them, the same step is done"                          '[[ $third == *CLICKED* ]] && [ "$(cat form.log)" = Save ] || { echo "$out"; cat form.log; false; }'
$D end >/dev/null; kill $p
echo "$pass passed, $fail failed"; [ $fail = 0 ]

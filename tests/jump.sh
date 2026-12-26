#!/bin/bash
# Typing ends when the text cursor goes to another field on the way. tests/virtual.sh tests/jump.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
holds(){ $D tree --id "$W" --match "$1" --full | grep -oE '="[^"]*"' | head -1 | tr -d '="'; }
go(){ $D click --id "$W" --match "$1" >/dev/null; }
clear_(){ go "$1"; HAND_PACE=quick $D key --id "$W" --keys "ctrl+a delete" >/dev/null; }
/usr/bin/python3 "$here/jump.py" 2>/dev/null & p=$!; W=$($D find --title jump --timeout 30); $D wait --id "$W" >/dev/null; $D begin >/dev/null
long="the quick brown fox jumps over the lazy dog and runs on through the wide green field"
type_(){ $D type --id "$W" --text "$1" > out 2>&1 & t=$!; sleep "${2:-1.2}"; }
got(){ wait $t; code=$?; out=$(cat out); }
go First; type_ "$long" 0; got;                      ok "a long text goes in whole"                'says "TYPED ${#long}" "verified: read back" && [ "$(holds First)" = "$long" ]'
clear_ First; type_ "$long"; kill -USR1 $p; got
ok "to another field: typing stops and says where"  '[ $code = 1 ] && says FIELD_CHANGED_MIDSEND "\"Second\"" "of ${#long} characters" "Effect:"'
a=$(holds First); b=$(holds Second); ok "next to nothing went astray" '[ -n "$a" ] && [ ${#b} -le 12 ] && [[ $long == "$a$b"* ]] || { echo "first: $a / second: $b"; false; }'
clear_ Second; clear_ First; type_ "$long"; kill -USR2 $p; got
ok "to a password box: the same, and it is named"   'says FIELD_CHANGED_MIDSEND "for a password"'
clear_ First; : > jump.log; type_ "$long"; kill -HUP $p; got
ok "to a button: it is not pressed by the spaces"   'says FIELD_CHANGED_MIDSEND "Press me" && [ "$(grep -c pressed jump.log)" -le 1 ]'
clear_ First; go First; at=$($D tree --id "$W" --compact --match Second | grep -oE '[0-9]+,[0-9]+' | head -1); type_ "$long"; xdotool mousemove ${at/,/ } click 1; got
ok "the person clicks elsewhere"                    'says FIELD_CHANGED_MIDSEND "\"Second\""'
go Day; type_ 24121990 0; got
ok "the parts of a date go on by themselves"        'says "verified: the cursor went on by itself" "\"Year\" = \"1990\"" && [ "$(holds Day) $(holds Month) $(holds Year)" = "24 12 1990" ] || { echo "$out"; echo "$(holds Day) $(holds Month) $(holds Year)"; false; }'
go Hasty; clear_ Second; go Hasty; type_ "$long" 0; got; b=$(holds Second)
ok "the app moves it after two letters: stopped"    'says FIELD_CHANGED_MIDSEND "\"Second\"" && [ ${#b} -le 12 ] || { echo "$out"; echo "second: $b"; false; }'
# the cursor goes at any moment: before the first letter, and within the first few
for d in 0 0.1 0.2 0.3 0.4 0.5; do
  clear_ Second; clear_ First; go First; type_ "$long" 0; sleep $d; kill -USR1 $p; got; a=$(holds First); b=$(holds Second)
  ok "gone after $d s: stopped, or the right field is named" '{ says FIELD_CHANGED && [ ${#b} -le 12 ]; } || { says "read back from the field \"Second\"" && [ -z "$a" ] && [ "$b" = "$long" ]; } || { echo "$out"; echo "first: $a / second: $b"; false; }'
done
clear_ Second; clear_ First; go First; at=$($D tree --id "$W" --compact --match Second | grep -oE '[0-9]+,[0-9]+' | head -1); type_ 081234567890123456789012345678901234567890 0.42; xdotool mousemove ${at/,/ } click 1; got; b=$(holds Second)
ok "digits, and the person clicks elsewhere: stopped" 'says FIELD_CHANGED && [ ${#b} -le 12 ] || { echo "$out"; echo "second: $b"; false; }'
number=0812345678901234567890123456
for d in 0.3 0.4 0.5 0.6 0.7 0.8; do
  clear_ Second; clear_ First; go First; type_ $number 0; sleep $d; kill -USR1 $p; got; a=$(holds First); b=$(holds Second)
  ok "a long number, gone after $d s: no more than a few" 'says FIELD_CHANGED && [ ${#b} -le 12 ] || { echo "$out"; echo "first: $a / second: $b"; false; }'
done
go Town; type_ "Northern harbour" 0; got
ok "a list of proposals is no other field"          'says "TYPED 16" && [ "$(holds Town)" = "Northern harbour" ]'
kill $p
if own_browser; then
  echo '<!doctype html><title>jump web</title><p><label>First <input id=a size=90></label><p><label>Password <input id=b type=password></label><p><label>Dd <input id=d size=2></label> <label>Mm <input id=m size=2></label> <label>Yy <input id=y size=4></label><script>d.oninput=()=>{if(d.value.length==2)m.focus()};m.oninput=()=>{if(m.value.length==2)y.focus()};a.oninput=()=>{if(a.value.length==30)b.focus()}</script>' > jump.html
  $D browser "file://$PWD/jump.html" >/dev/null 2>&1; W=$($D find --title "jump web" --timeout 45); $D wait --id "$W" --timeout 15 >/dev/null; for _ in $(seq 40); do $D tree --id "$W" --compact --match First | grep -q First && break; sleep 0.3; done
  go First; type_ "$long" 0; got;                   ok "web: a page that moves it to a password box" 'says FIELD_CHANGED_MIDSEND "for a password"'
  go Dd; type_ 24121990 0; got;                     ok "web: the parts of a date"                 'says "went on by itself" "\"Yy\" = \"1990\"" || { echo "$out"; false; }'
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

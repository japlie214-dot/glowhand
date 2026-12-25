#!/bin/bash
# Boxes that are not ours to write in, lists that do not have what is asked for, and time limits. tests/virtual.sh tests/choices.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
$D begin >/dev/null
says(){ [[ $out == *"$1"* ]] || { echo "$out"; false; }; }
for kit in gtk3 gtk4; do
  log=$kit.log; /usr/bin/python3 "$here/choices.py" $kit $log 2>/dev/null & p=$!; W=$($D find --title choices-$kit --timeout 45)
  [ -n "$W" ] || { ok "$kit: the window opens" false; continue; }; $D wait --id "$W" >/dev/null
  out=$($D fill --id "$W" "Name=Ann" "Pass=made-up" 2>&1);         ok "$kit: fill knows a password box whatever it is called" 'says PASSWORD_FIELD && ! grep -q ^pass $log'
  n=$(grep -c ^name $log); out=$($D fill --id "$W" "Name=Bob" "Card number=4111" 2>&1); ok "$kit: and writes nothing when one name in it says so" 'says PASSWORD_FIELD && [ $(grep -c ^name $log) = $n ] && ! grep -q ^card $log'
  for c in "Card number" Pass; do
    out=$($D set --id "$W" --match "$c" --value 4111 2>&1);        ok "$kit: set does not write into \"$c\""      'says PASSWORD_FIELD'
    $D click --id "$W" --match "$c" --role "$($D tree --id "$W" --match "$c" | grep -oE '^ *(text|password text|entry) ' | head -1 | xargs)" >/dev/null 2>&1
    out=$($D type --id "$W" --text 4111 2>&1);                     ok "$kit: nor type into \"$c\""                'says PASSWORD_FIELD'
    out=$($D paste --id "$W" --text 4111 2>&1);                    ok "$kit: nor paste into \"$c\""               'says PASSWORD_FIELD'
  done
  for how in fill set type; do
    case $how in fill) set -- "Vault=made-up";; set) set -- --match Vault --value made-up;; type) $D click --id "$W" --match Vault --nth 2 >/dev/null 2>&1 || $D click --id "$W" --match Vault >/dev/null 2>&1; set -- --text made-up;; esac
    out=$($D $how --id "$W" "$@" 2>&1);                            ok "$kit: $how: a box that hides what is written is left empty" 'says PASSWORD_FIELD && [ -z "$(grep ^vault $log | tail -1 | cut -c7-)" ]'
  done
  ok "$kit: nothing arrived in them"                               '! grep -qE "^(pass|card)" $log'
  ok "$kit: the hint for a form does not name them"                '[[ $($D tree --id "$W" --compact | grep "NOTE a form" | tee hint) != *Card* && ! $(<hint) =~ Pass ]]'
  for l in Plan Colour; do
    first=$([ $l = Plan ] && echo Basic || echo Red); told="FILLED 1 field"; held="read back"
    # GTK 4 does not report what its older kind of list holds: seen on the picture, which is not verified
    if [ $kit$l = gtk4Plan ]; then told='NOT_VERIFIED "Plan"'; held="only called seen, as the app does not report it"; fi
    out=$($D fill --id "$W" "$l=Enterprise" 2>&1);                 ok "$kit: $l: a choice it does not have is named, with those it has" 'says NO_SUCH_CHOICE && says "it offers" && says "\"$first\", \"" && says "closed again" && ! grep -qE "^(button|escape|closed)" $log'
    v=$([ $l = Plan ] && echo Pro || echo Blue); out=$($D fill --id "$W" "$l=$v" 2>&1); ok "$kit: $l: the next one works at once, and is $held" 'says "$told" && grep -qx "${l,,} $v" $log'
    v=$([ $l = Plan ] && echo Team || echo Red); out=$($D fill --id "$W" "$l=$v" 2>&1); ok "$kit: $l: it keeps its name after a choice"             'says "$told" && grep -qx "${l,,} $v" $log'
  done
  [ $kit = gtk4 ] && { out=$($D fill --id "$W" Plan=Pro Colour=Red 2>&1); ok "$kit: what was only seen is not counted as filled" 'says "FILLED 1 field" && says "\"Pro\" on the picture; the app does not report it" && says "NOT_VERIFIED \"Plan\""'; }
  out=$($D click --id "$W" --match Plan 2>&1);                     ok "$kit: a list with its label and button is one control" 'says CLICKED'
  $D key --id "$W" --keys escape >/dev/null; $D fill --id "$W" Colour=Blue >/dev/null 2>&1
  out=$($D hover --id "$W" --match Blue 2>&1);                      ok "$kit: a list is still found by what is chosen in it" 'says HOVERING'
  kill $p 2>/dev/null; wait $p 2>/dev/null
done
if own_browser; then
  echo '<!doctype html><title>web form</title><p><label>Name <input id=n></label><p><label>Card number <input id=c></label><p><label>Plan <select id=s><option>Basic<option>Pro<option>Team</select></label><p><button onclick="document.title+=1">Enterprise</button>' > web.html
  $D browser "file://$PWD/web.html" >/dev/null 2>&1; for _ in $(seq 40); do $D page --port $port 2>/dev/null | grep -q Name && break; sleep 0.3; done
  W=$($D find --title "web form" --timeout 45); $D wait --id "$W" >/dev/null
  out=$($D page --port $port --into "Card number" --type 4111 2>&1);            ok "web: a card number is known by the name of its field" 'says PASSWORD_FIELD'
  out=$($D fill --id "$W" "Plan=Enterprise" 2>&1);                 ok "web: a list tells what it offers, and no button is pressed" 'says NO_SUCH_CHOICE && says "\"Basic\", \"Pro\"" && says "closed again" && [[ $($D windows) != *"web form1"* ]]'
  out=$($D fill --id "$W" "Plan=Team" "Name=Ann" 2>&1);            ok "web: a list is filled in and read back"          'says "FILLED 2 fields" && $D page --port $port | grep -q "Plan.*=\"Team\""'
else echo "SKIP  a web page (no Chromium-based browser is installed)"; fi
if command -v zenity >/dev/null; then
  zenity --forms --title="another form" --text=x --add-entry=Name --add-password=Pass --add-combo=Plan --combo-values='Basic|Pro' > sent 2>/dev/null & W=$($D find --title "another form" --timeout 45); $D wait --id "$W" >/dev/null
  $D fill --id "$W" "Plan=Enterprise" >/dev/null 2>&1; out=$($D fill --id "$W" "Name=Ann" "Plan=Pro" --press OK 2>&1); sleep 0.6; ok "zenity: a form with a list is filled in and sent" '[ "$(cat sent)" = "Ann||Pro" ] || { echo "$out"; cat sent; false; }'
else echo "SKIP  zenity's form (not installed)"; fi
out=$($D run --quiet --limit 1 -- sleep 9 2>&1);                   ok "a run that is stopped by its limit says so"   'says "TIME_LIMIT" && says "after 1 s" && says "\"why\":\"limit\""'
out=$($D run --quiet --limit 0 -- touch ran 2>&1);                 ok "a limit of 0 is refused"                      'says BAD_LIMIT && [ ! -e ran ]'
out=$($D run --quiet --check-timeout 1 --check "sleep 9" -- true 2>&1); ok "and so does a check"                     'says "TIME_LIMIT: the check" && says "\"why\":\"check\""'
out=$($D run --quiet --limit 5 -- bash -c 'exit 124' 2>&1; echo "exit $?"); ok "a script's own 124 is not taken for it" 'says "exit 124" && [[ $out != *TIME_LIMIT* && $out != *limit* ]]'
ok "the guide can be printed"                                      '[ "$($D help operate | wc -c)" -gt 9000 ] && [[ $($D help) == *"wait "* ]]'
echo "$pass passed, $fail failed"; [ $fail = 0 ]

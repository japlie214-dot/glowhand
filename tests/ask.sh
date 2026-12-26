#!/bin/bash
# The person is asked on the screen, and only their own yes counts. tests/virtual.sh tests/ask.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export HAND_PACE=quick
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
box(){ local i; Q=; for i in $(seq 60); do Q=$(xdotool search --onlyvisible --name '^glowhand-question$' 2>/dev/null | head -1); [ -n "$Q" ] && break; sleep 0.1; done; [ -n "$Q" ] || return 1; eval "$(xdotool getwindowgeometry --shell "$Q")"; }
read -r sw sh < <(xdotool getdisplaygeometry); em=$((sw / 80 < sh / 48 ? sw / 80 : sh / 48)); [ $em -ge 14 ] || em=14; [ $em -le 44 ] || em=44
to_yes(){ xdotool mousemove $((X + WIDTH - 5 * em)) $((Y + HEIGHT - 2 * em)); }
to_no(){ xdotool mousemove $((X + WIDTH - 14 * em)) $((Y + HEIGHT - 2 * em)); }
person(){ /usr/bin/python3 "$here/mouse.py" "$@"; }
asks(){ : > out; "$@" > out 2>&1 & a=$!; box; }
got(){ wait $a; code=$?; out=$(cat out); }
/usr/bin/python3 "$here/guarded.py" gtk3 2>/dev/null & p=$!; W=$($D find --title guarded-gtk3 --timeout 30); $D wait --id "$W" >/dev/null; : > guarded.log
# --- the question by itself ---
asks $D ask --text "Shall I send the letter to Ann?"; before=$(xdotool getactivewindow)
$D shot --out ask.png >/dev/null 2>&1 & sleep 1; to_yes; person; got
ok "yes with the person's mouse"                     '[ $code = 0 ] && says "YES the person agreed"'
ok "it did not take the keyboard from them"          '[ "$before" = "$W" ]'
ok "and is gone afterwards"                          '! xdotool search --onlyvisible --name "^glowhand-question$" >/dev/null 2>&1'
asks $D ask --text "And to Budi?"; sleep 1; to_no; person; got; ok "no"                                  '[ $code = 1 ] && says DECLINED "nothing was sent"'
asks $D ask --text "And to Cleo?"; sleep 1; xdotool key Escape; got; ok "Esc is no"                       'says DECLINED'
asks $D ask --text "And to Dewi?" --timeout 5; sleep 1; to_yes; xdotool click 1; sleep 0.3; xdotool click 1; got
ok "a program that presses Yes is not listened to"   '[ $code = 1 ] && says NO_ANSWER "within 5 s" "pressed by a program"'
asks $D ask --text "And to Eko?" --timeout 5; to_yes; person; got; ok "a click that was on its way is no yes" 'says NO_ANSWER'
asks $D ask --text "And to Fay?" --timeout 5; sleep 1; to_yes; person down; to_no; person up; got; ok "pressed on Yes and let go elsewhere: no yes" 'says NO_ANSWER'
# the agent has no way to it with its own hands either
asks $D ask --text "And to Gus?" --timeout 6; sleep 1; ( $D click --id "$W" --x $((X + WIDTH - 5 * em)) --y $((Y + HEIGHT - 2 * em)) > other 2>&1 ) & o=$!; got; ok "other commands wait until it is answered" 'says NO_ANSWER'; wait $o
out=$($D ask --text " " 2>&1);                        ok "nothing to ask"                                 'says NO_QUESTION'
out=$($D ask --text "$(printf 'long %.0s' $(seq 100))" 2>&1); ok "too long to be read"                     'says QUESTION_TOO_LONG'
out=$(GLOWHAND_PRIVATE=1 $D ask --text "Anyone?" 2>&1); ok "not on a screen that nobody sees"              'says NOBODY_THERE'
# --- before a click ---
asks $D click --id "$W" --match "Save draft" --ask "Save it now?"; at=($($D windows >/dev/null; echo $X $Y $WIDTH $HEIGHT)); sleep 1
if command -v tesseract >/dev/null; then /usr/bin/python3 -c "import gi; gi.require_version('Gdk','3.0'); from gi.repository import Gdk; w=Gdk.get_default_root_window(); Gdk.pixbuf_get_from_window(w,$X,$Y,$WIDTH,$HEIGHT).savev('card.png','png',[],[])"
  out=$(tesseract card.png - --psm 6 2>/dev/null); ok "it says itself what would be pressed, and the agent's words" 'says "Save draft" "guarded-gtk3" "Save it now?" "Esc means no"'; fi
b=$($D tree --id "$W" --compact --match "Save draft" | grep -oE '[0-9]+,[0-9]+' | head -1); ok "it does not cover what it is about" '[ ${b#*,} -lt $Y ] || [ ${b#*,} -gt $((Y + HEIGHT)) ]'
to_yes; person; got;                                  ok "after a yes it is pressed"                      '[ $code = 0 ] && says "YES the person agreed" CLICKED && grep -q "pressed Save draft" guarded.log'
: > guarded.log; asks $D click --id "$W" --match "Save draft" --ask "And again?"; sleep 1; to_no; person; got
ok "after a no it is not"                            '[ $code = 1 ] && says DECLINED && [ ! -s guarded.log ]'
asks $D click --id "$W" --match "Save draft" --ask "Once more?"; sleep 0.6; kill -USR1 $p; sleep 0.6; to_yes; person; got
ok "another button there by then: not pressed"       'says CHANGED_MEANWHILE "nothing was sent" && [ ! -s guarded.log ]'
out=$($D click --id "$W" --match "Erase everything" --direct --ask "Now?" 2>&1); ok "no way round it with --direct" 'says OPTIONS_CONFLICT && [ ! -s guarded.log ]'
$D click --id "$W" --match "Erase everything" >/dev/null; : > guarded.log
asks $D key --id "$W" --keys space --ask "Press the button?"; sleep 1; to_yes; person; got; ok "a key as well"  'says "YES the person agreed" && sleep 0.3 && grep -q "pressed Erase" guarded.log'
asks $D ask --text "Stop?"; sleep 1; xdotool key Escape; got; $D begin >/dev/null 2>&1; asks $D ask --text "Still there?"; sleep 1; ok "the label says that the agent waits" 'grep -q "waits for your answer" $XDG_RUNTIME_DIR/glowhand/doing'
to_yes; person; got; ok "and with the glow on it works as well" 'says YES'; $D end >/dev/null
kill $p
echo "$pass passed, $fail failed"; [ $fail = 0 ]

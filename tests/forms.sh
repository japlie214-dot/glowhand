#!/bin/bash
# `fill`, `notes`, `look --changes`, waiting for words in an app that reports nothing, the STUCK notice, and that a
# command read through a pipe ends.
. "$(dirname "$(readlink -f "$0")")/lib.sh"
export XDG_DATA_HOME=$tmp/data
F=$here/form.py
$D begin >/dev/null
for kit in gtk3 gtk4; do
  log=$kit.log; /usr/bin/python3 "$F" $kit "form-$kit" $log & p=$!
  W=$(win "form-$kit")
  if [ $kit = gtk3 ]; then
    # the first command to read an app starts a helper, which must not keep this pipe open; end any helper there is
    kill $(mine 'hand-x86_64 __a11y') 2>/dev/null; sleep 0.3
    n=$(timeout 8 bash -c "$D tree --id $W --compact 2>&1 | grep -c Save"); ok "a command that starts the helper ends when read through a pipe" '[ "$n" = 1 ]'
  fi
  out=$($D fill --id $W --field "Name=Zoë = 42" --field "Subscribe=on" --press "Save draft" 2>&1)
  sleep 0.3
  ok "$kit: a form is filled and sent in one call" 'grep -q "FILLED 2 fields" <<<"$out" && grep -qx "subscribe 1" $log && [ "$(tail -1 $log)" = "save Zoë = 42" ]'
  out=$($D fill --id $W --field "Subscribe=on" 2>&1); ok "$kit: a box that is on already is left on" '[ "$(grep -c "^subscribe" $log)" = 1 ]'
  out=$($D fill --id $W --field "Subscribe=off" --field "Colour=red" 2>&1)
  ok "$kit: a missing field stops it, and it tells what was done" 'grep -q CONTROL_NOT_FOUND <<<"$out" && grep -q "filled before it: \"Subscribe\"" <<<"$out"'
  out=$($D fill --id $W "Name=Å = b" --press "Save draft" "Subscribe=yes" 2>&1); sleep 0.3
  ok "$kit: the same without --field before each"          'grep -q "FILLED 2 fields" <<<"$out" && [ "$(tail -1 $log)" = "save Å = b" ] || { echo "$out"; tail -2 $log; false; }'
  ok "$kit: a bare word is answered with the line to use"  '[[ $($D click --id $W Subscribe 2>&1) == *UNKNOWN_OPTION*"hand click --id $W --match Subscribe"* ]]'
  line=$($D click --id $W "Save draft" 2>&1 | sed -n "s/.*say what it is: hand //p"); n=$(grep -c "^save" $log); eval "$D $line" >/dev/null 2>&1; sleep 0.3
  ok "$kit: and that line works as it is"                  '[ "$(grep -c "^save" $log)" = $((n + 1)) ] || { echo "$line"; false; }'
  # several words, one with a quote, before another option: tried by running the line, whatever it looks like
  $D click --id $W --match Name >/dev/null; $D key --id $W --keys ctrl+a >/dev/null
  line=$($D type it\'s --id $W two words 2>&1 | sed -n "s/.*say what it is: hand //p"); eval "$D $line" >/dev/null 2>&1; sleep 0.3
  want="it's two words"
  ok "$kit: so does one for several words"                 '[ "$(sed -n "s/^name //p" $log | tail -1)" = "$want" ] || { echo "$line"; tail -2 $log; false; }'
  $D key --id $W --keys ctrl+a >/dev/null; line=$($D type two  "words, first" --id $W 2>&1 | sed -n "s/.*say what it is: hand //p"); eval "$D $line" >/dev/null 2>&1; sleep 0.3
  ok "$kit: and one with the words before the option"      '[ "$(sed -n "s/^name //p" $log | tail -1)" = "two words, first" ] || { echo "$line"; tail -2 $log; false; }'
  line=$($D key --id $W ctrl+a delete 2>&1 | sed -n "s/.*say what it is: hand //p"); eval "$D $line" >/dev/null 2>&1; sleep 0.3
  ok "$kit: and one for several keys"                      '[ -z "$(sed -n "s/^name *//p" $log | tail -1)" ] || { echo "$line"; tail -2 $log; false; }'
  kill $p; wait $p 2>/dev/null
done
/usr/bin/python3 "$F" tk form-tk tk.log & p=$!; W=$(win form-tk); sleep 0.5
$D fill --id $W --field "Name=Plain words 7" >/dev/null 2>&1; sleep 0.2
ok "tk: a field beside or below its words is found on the picture" '[ "$(tail -1 tk.log)" = "name Plain words 7" ]'
out=$($D fill --id $W --field "Password=x" 2>&1); ok "a password is not written" 'grep -q PASSWORD_FIELD <<<"$out"'
$D look --id $W >/dev/null; ( sleep 1; $D click --id $W --seen "Save draft" >/dev/null 2>&1 ) & 
out=$($D wait --id $W --text "Saved Plain" --timeout 15 2>&1); ok "wait sees words in an app that reports nothing" 'grep -q APPEARED <<<"$out"'
wait %2 2>/dev/null
out=$($D look --id $W --changes); ok "look --changes tells what came and went" 'grep -q "^- .*Nothing saved" <<<"$out" && grep -q "^+ .*Saved Plain" <<<"$out" && [ "$(wc -l <<<"$out")" -le 5 ]'
kill $p; wait $p 2>/dev/null
/usr/bin/python3 "$here/canvas.py" still still.log --dark & p=$!; W=$(win still); sleep 0.5
a=$($D click --id $W --at 400,150); b=$($D click --id $W --at 400,150); c=$($D click --id $W --at 80,30); d=$($D click --id $W --at 400,150)
ok "the same click to no effect twice is called stuck, and another one clears it" '! grep -q STUCK <<<"$a" && grep -q "STUCK.*2 times" <<<"$b" && ! grep -q STUCK <<<"$c$d"'
kill $p; wait $p 2>/dev/null
/usr/bin/python3 "$here/keys.py" keys keys.log & p=$!; W=$(win keys); sleep 0.5; $D look --id $W --plain >/dev/null
$D click --id $W --seen "=71" >/dev/null 2>&1; sleep 0.2; ok "a button called 71 is clicked by its name" '[ "$(cat keys.log)" = "key 71" ]'
$D click --id $W --seen 93 >/dev/null 2>&1; sleep 0.2; ok "a number beyond the list can only be a name" '[ "$(tail -1 keys.log)" = "key 93" ]'
out=$($D click --id $W --seen 2 2>&1); sleep 0.2; ok "a number that is also a name is asked about, not guessed" 'grep -q AMBIGUOUS_CONTROL <<<"$out" && [ "$(wc -l < keys.log)" = 2 ]'
out=$($D fill --id $W --field "Card number=4111" 2>&1); sleep 0.2; ok "a card number is not written, though the app reports its field" 'grep -q PASSWORD_FIELD <<<"$out" && ! grep -q card keys.log'
list=$($D tree --id $W --compact)
ok "a switch and a field without a name go by the label beside or above" 'grep -q "toggle \"Night light\"" <<<"$list" && grep -q "input \"Street\"" <<<"$list"'
$D fill --id $W --field "Night light=on" --field "Street=Main 4" >/dev/null 2>&1; $D click --id $W --match "High Contrast" >/dev/null 2>&1; sleep 0.2
ok "and are filled in by it; a name of two lines is clicked by its first" '[ "$(grep -A99 "^night 1" keys.log | grep -v "^street" | paste -sd" ")" = "night 1 two" ] && [ "$(grep "^street" keys.log | tail -1)" = "street Main 4" ] || { cat keys.log; false; }'
$D click --id $W --seen Store >/dev/null 2>&1; sleep 0.2; ok "a label the app reports elsewhere does not stand in a button's way" '[ "$(tail -1 keys.log)" = store ]'
out=$($D fill --id $W --field "Street=Side 9" --field "Night light=off" 2>&1); ok "fill says what each field holds now" '[ "$out" = "$(printf "input \"Street\" = \"Side 9\"\ntoggle \"Night light\" = \"off\"\nFILLED 2 fields")" ] || { echo "$out"; false; }'
ok "several fields in sight: \`fill\` is named, but not in a saved script" '$D tree --id $W --compact | grep -q "NOTE a form" && ! HAND_RUN=/dev/null $D tree --id $W --compact | grep -q "NOTE a form"'
out=$($D fill --id $W --field "Card-number=4111" 2>&1); ok "a card number however it is spelled" 'grep -q PASSWORD_FIELD <<<"$out"'
$D move --id $W --x -45 --y 300 --width 420 --height 220 >/dev/null; sleep 0.5; before=$(wc -l < keys.log)
n=$($D look --id $W --plain --match 93 | grep -oE '#[0-9]+$' | head -1); $D click --id $W --seen "$n" >/dev/null 2>&1; sleep 0.3
ok "a button partly off the screen is clicked on the part that shows" '[ "$(tail -1 keys.log)" = "key 93" ] && [ "$(wc -l < keys.log)" = $((before + 1)) ]'
kill $p; wait $p 2>/dev/null
/usr/bin/python3 "$here/canvas.py" off off.log --light & p=$!; W=$(win off); sleep 0.5; $D move --id $W --x -150 --y 200 --width 560 --height 320 >/dev/null; sleep 0.4
n=$($D look --id $W --plain --match red | grep -oE '#[0-9]+$' | head -1); $D click --id $W --seen "$n" >/dev/null 2>&1; sleep 0.3
ok "a window partly off the screen: a listed number still clicks" '[ "$(tail -1 off.log)" = red ]'
kill $p; wait $p 2>/dev/null
# cut off at the top, where the panel lies over it: what shows can be clicked, what the panel hides is refused by name
/usr/bin/python3 "$here/canvas.py" top top.log --light & p=$!; W=$(win top); sleep 0.4; $D move --id $W --x 300 --y -40 --width 560 --height 320 >/dev/null; sleep 0.4
$D look --id $W >/dev/null; $D click --id $W --seen "Reset for free" >/dev/null 2>&1; sleep 0.2; ok "a window cut off at the top is clicked where it shows" '[ "$(tail -1 top.log)" = reset ]'
n=$($D look --id $W --plain --match red | grep -oE '#[0-9]+$' | head -1); out=$($D click --id $W --seen "$n" 2>&1); sleep 0.2
ok "and under the panel nothing is clicked by mistake" '[ "$(tail -1 top.log)" = red ] || ! grep -q "LOOKS_DIFFERENT\|CLICKED" <<<"$out" || { echo "$out"; false; }'
kill $p; wait $p 2>/dev/null
# another window over it: `look` sees what is underneath, and the click brings it up
/usr/bin/python3 "$here/canvas.py" under under.log --light & p=$!; U=$(win under); $D move --id $U --x 300 --y 200 --width 560 --height 320 >/dev/null
/usr/bin/python3 "$here/canvas.py" over over.log --dark & q=$!; O=$(win over); $D move --id $O --x 420 --y 180 --width 560 --height 320 >/dev/null; $D focus --id $O >/dev/null; sleep 0.4
n=$($D look --id $U --plain --match green | grep -oE '#[0-9]+$' | head -1); $D click --id $U --seen "$n" > cov 2>&1; sleep 0.3
ok "a number from a window that another one covers" '[ "$(tail -1 under.log)" = green ] && [ ! -s over.log ] || { cat cov; false; }'
# the same two, the one below asked for by its point while the other one is kept above it: nothing goes to the wrong one
xprop -id $O -f _NET_WM_STATE 32a -set _NET_WM_STATE _NET_WM_STATE_ABOVE 2>/dev/null; wmctrl -i -r $O -b add,above 2>/dev/null; sleep 0.3; $D focus --id $U >/dev/null 2>&1; : > over.log
$D click --id $U --x 500 --y 300 >/dev/null 2>&1; sleep 0.2; ok "a stranger's window on top gets no click meant for the one below" '[ ! -s over.log ]'
kill $p $q; wait $p $q 2>/dev/null
# a list that is only drawn, with Part 117 at the top and Part 11 far below
cat > rows.py <<'P'
import tkinter as tk
r = tk.Tk(); r.title("Rows"); r.geometry("360x300"); c = tk.Canvas(r, bg="white"); c.pack(fill="both", expand=True)
rows = ["Part %d" % i for i in range(113, 123)] + ["Filler %d" % i for i in range(30)] + ["Part 11"] + ["Other %d" % i for i in range(12)]
[c.create_text(20, 16 + 26 * i, text=t, anchor="w", font=("DejaVu Sans", -15)) for i, t in enumerate(rows)]
c.configure(scrollregion=(0, 0, 360, 26 * len(rows) + 10), yscrollincrement=26)
c.bind("<Button-4>", lambda e: c.yview_scroll(-2, "units")); c.bind("<Button-5>", lambda e: c.yview_scroll(2, "units")); r.mainloop()
P
if command -v tesseract >/dev/null; then
  /usr/bin/python3 rows.py & p=$!; W=$(win Rows); sleep 0.4
  out=$($D scroll --id $W --to "Part 11" 2>&1); ok "--to does not stop at a longer word" 'grep -q "FOUND \"Part 11\"" <<<"$out" || { echo "$out"; false; }'
  kill $p; wait $p 2>/dev/null
fi
# a spreadsheet: its empty cells are one line, and one of them is clicked by column and row
/usr/bin/python3 "$here/cells.py" cells.log & p=$!; W=$(win Cells); sleep 0.4; $D look --id $W --max 400 > list
ok "a sheet of 168 cells is a short list"  '[ "$(wc -l < list)" -lt 30 ] && grep -q "^grid \"12x14\"" list || { cat list; false; }'
$D click --id $W --seen "$(sed -n 's/^grid.*#//p' list)" --cell 4,8 >/dev/null 2>&1; sleep 0.2; ok "a cell by column and row" '[ "$(tail -1 cells.log)" = "cell 4 8" ] || { cat cells.log; false; }'
if command -v tesseract >/dev/null; then
  $D click --id $W --seen 1450 >/dev/null 2>&1; sleep 0.2; ok "a cell by what is in it"  '[ "$(tail -1 cells.log)" = "cell 2 2" ]'
  out=$($D click --id $W --seen Insert 2>&1); sleep 0.2; ok "two things of one name are asked about, not guessed" '[[ $out == *AMBIGUOUS_CONTROL* ]] && [ "$(tail -1 cells.log)" = "cell 2 2" ]'
fi
$D type --id $W --text "January" >/dev/null 2>&1; $D key --id $W --keys enter >/dev/null; sleep 0.2
ok "typing waits for an editor that opens slowly" '[ "$(tail -1 cells.log)" = "typed January" ] || { tail -2 cells.log; false; }'
ok "a cell that is not there is refused"   '[[ $($D click --id $W --seen "$(sed -n "s/^grid.*#//p" list)" --cell 13,1 2>&1) == *NO_SUCH_CELL* ]]'
kill $p; wait $p 2>/dev/null
# further down a list: one the app reports, and one it only draws
/usr/bin/python3 "$here/exam/list.py" stock.log & p=$!; W=$(win Stock); d=$($D find --app python3 --dialog --timeout 5); $D key --id $d --keys escape >/dev/null; sleep 0.3
out=$($D scroll --id $W --to "Part 117" 2>&1); at=$(grep -oE '[0-9]+,[0-9]+' <<<"$out" | head -1); $D click --id $W --x ${at%,*} --y ${at#*,} >/dev/null; $D click --id $W --match Delete >/dev/null
d=$($D find --app python3 --dialog --timeout 5); ok "scroll --to finds a row far down, where it says" '$D tree --id $d | grep -q "Delete Part 117?"'
kill $p; wait $p 2>/dev/null
/usr/bin/python3 "$here/exam/player.py" player.log & p=$!; W=$(win Player); sleep 0.4
if command -v tesseract >/dev/null; then
  out=$($D scroll --id $W --to "Lagoon Evening" 2>&1); at=$(grep -oE '[0-9]+,[0-9]+' <<<"$out" | head -1); $D click --id $W --x ${at%,*} --y ${at#*,} >/dev/null; sleep 0.2
  ok "and in a list that is only drawn"   '[ "$(tail -1 player.log)" = "choose Lagoon Evening" ]'
fi
$D scroll --id $W --amount 100 >/dev/null; $D shot --id $W --max-width 310 >/dev/null; $D move --id $W --x 90 --y 120 >/dev/null; sleep 0.3; $D click --id $W --pic 254,17 >/dev/null; sleep 0.2
ok "a point as it is on a smaller picture, the window moved since" '[ "$(tail -1 player.log)" = "like Amber Morning" ]'
before=$($D windows | awk -F'\t' '$3=="Player"{print $2}'); ok "move without a size keeps the size" '[[ $before == 90,*620x520 || $before == 9[0-9],*620x520 ]] || { echo "$before"; false; }'
ok "a point beside the picture is refused" '[[ $($D click --id $W --pic 900,17 2>&1) == *NOT_ON_PICTURE* ]]'
kill $p; wait $p 2>/dev/null
$D notes --app xfce4-appfinder --add "typing narrows  the list" >/dev/null; $D notes --app xfce4-appfinder --add second >/dev/null; $D notes --app xfce4-appfinder --forget 2 >/dev/null
out=$($D launch -- xfce4-appfinder); ok "a note on an app is shown when it is opened again" 'grep -q "NOTE 1 on xfce4-appfinder: typing narrows the list" <<<"$out" && ! grep -q second <<<"$out" || { echo "$out"; $D notes --app xfce4-appfinder; false; }'
kill $(mine xfce4-appfinder) 2>/dev/null
echo "$pass passed, $fail failed"
[ $fail = 0 ]

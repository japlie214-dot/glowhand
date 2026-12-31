#!/bin/bash
# Words of a text are marked by themselves and changed by themselves, and the rest is left alone. In two toolkits, and in an app that tells no text. precise_web.sh does it in a page.
# tests/virtual.sh tests/precise.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ [[ $out == *"$1"* ]]; }
now(){ sleep 0.3; jq -r ".$1" kit.json; }
# how many letters came since the last time
typed(){ local k; k=$(now keys); got=$((k - was)); was=$k; }
$D begin >/dev/null
for v in 3 4; do
  rm -f kit.json; /usr/bin/python3 "$here/twokits.py" $v 2>/dev/null & p=$!; W=$($D find --title kit$v --timeout 20); $D wait --id "$W" >/dev/null; was=0
  out=$($D edit --id "$W" --match Line --words quik --text quick 2>&1); typed
  ok "gtk$v: one word is changed, and only that is written"        '[ "$(now line)" = "The quick brown fox jumps over the lasy dog" ] && [ $got = 5 ] && says verified || { echo "$out"; cat kit.json; false; }'
  out=$($D fill --id "$W" "Line=The quick brown fox leaps over the lazy dog" 2>&1); typed
  ok "gtk$v: a form field that is nearly right gets only the words that differ" '[ "$(now line)" = "The quick brown fox leaps over the lazy dog" ] && [ $got -le 9 ] && [ "$(now cleared)" = 0 ] || { echo "$out"; cat kit.json; false; }'
  $D click --id "$W" --match Line >/dev/null; $D key --id "$W" --keys ctrl+a >/dev/null; out=$($D type --id "$W" --text "The quick brown fox leaps over the lazy cat" 2>&1); typed
  ok "gtk$v: so does one that was marked as a whole to be written over" '[ "$(now line)" = "The quick brown fox leaps over the lazy cat" ] && [ $got = 3 ] && says "only what differs" || { echo "$out"; cat kit.json; false; }'
  out=$($D edit --id "$W" --words Monday --text Tuesday 2>&1); typed
  ok "gtk$v: words that stand there twice are not guessed at"      'says AMBIGUOUS_WORDS && says "On Monday we" && [ $got = 0 ] || { echo "$out"; false; }'
  { $D edit --id "$W" --words "On Monday we" --text "On Tuesday we"; $D edit --id "$W" --words Monday --nth 1 --text Sunday; $D edit --id "$W" --after "Bees" --text " and wax"
    $D edit --id "$W" --words ", on Friday we rest" --text ""; $D edit --id "$W" --before "see you" --text "we "; } > out 2>&1
  want=$'Dear Rosa,\nwe see you on Sunday at ten.\nOn Tuesday we meet.\nBees and wax'
  ok "gtk$v: in a text of several lines, put in and taken out too" '[ "$(now text)" = "$want" ] && grep -q "on Friday we rest. taken out" out && grep -q "and wax. put in" out || { cat out kit.json; false; }'
  out=$($D select --id "$W" --words "Sunday at" 2>&1; $D key --id "$W" --keys ctrl+c 2>&1)
  ok "gtk$v: words are marked by themselves, to be copied"         '[ "$(timeout 3 xclip -selection clipboard -o)" = "Sunday at" ] || { echo "$out"; false; }'
  out=$($D select --id "$W" --from "Rosa" --till "Tuesday" 2>&1; $D key --id "$W" --keys ctrl+c 2>&1); want=$'Rosa,\nwe see you on Sunday at ten.\nOn Tuesday'
  ok "gtk$v: a longer part, by its first and its last words"       '[ "$(timeout 3 xclip -selection clipboard -o)" = "$want" ] || { echo "$out"; false; }'
  out=$($D select --id "$W" --words "honey and" 2>&1)
  ok "gtk$v: also in a text that is only to be read"               'says SELECTED && [ "$(timeout 3 xclip -selection primary -o)" = "honey and" ] || { echo "$out"; false; }'
  out=$($D edit --id "$W" --words "honey" --text "milk" 2>&1)
  ok "gtk$v: which is not written in"                              'says READ_ONLY || { echo "$out"; false; }'
  kill $p; wait $p 2>/dev/null
done
# Tk tells nothing about what is in its windows
cat > tkdesk.py <<'P'
import tkinter as tk
r = tk.Tk(); r.title("tkdesk"); r.geometry("900x500"); f = ("DejaVu Sans", 18); e = tk.Entry(r, font=f, width=50); e.insert(0, "The quik brown fox jumps over the lasy dog"); e.pack(pady=20)
t = tk.Text(r, font=f, width=50, height=5); t.insert("1.0", "Dear Rosa,\nsee you on Monday at ten."); t.pack()
def tell(): open("tk.txt", "w").write(e.get() + "\n" + t.get("1.0", "end-1c")); r.after(100, tell)
tell(); r.mainloop()
P
if /usr/bin/python3 -c 'import tkinter' 2>/dev/null; then
  /usr/bin/python3 tkdesk.py & p=$!; W=$($D find --title tkdesk --timeout 20); $D wait --id "$W" >/dev/null
  out=$($D edit --id "$W" --words quik --text quick 2>&1; $D edit --id "$W" --words Monday --text Tuesday 2>&1); sleep 0.4
  want=$'The quick brown fox jumps over the lasy dog\nDear Rosa,\nsee you on Tuesday at ten.'
  ok "an app that tells no text: read off the picture, marked and changed" '[ "$(cat tk.txt)" = "$want" ] || { echo "$out"; cat tk.txt; false; }'
  kill $p; wait $p 2>/dev/null
else echo "SKIP  an app that tells no text (no tkinter)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

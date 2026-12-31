#!/bin/bash
# The agent's place is kept: whatever the person does in its window between two steps, or in the middle of one, the next letter goes where it was.
# tests/virtual.sh tests/place.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -20; return 1; }; done; }
field(){ $D tree --id "$1" --match "$2" --full 2>/dev/null | grep -v "^ *label" | grep -oE '="[^"]*"' | head -1 | tr -d '="'; }
agent(){ : > out; "$D" "$@" > out 2>&1 & t=$!; }
done_(){ wait $t; code=$?; out=$(cat out); }
spot(){ $D tree --id "$1" --compact --match "$2" | grep -oE '" [0-9]+,[0-9]+' | head -1 | tr -d '" '; }
app(){ /usr/bin/python3 "$here/desk.py" "$1" 2>/dev/null & eval "p_$1=$!"; W=$($D find --title "$1" --timeout 30); $D wait --id "$W" >/dev/null; }
clear_(){ $D click --id "$1" --match "$2" >/dev/null; HAND_PACE=quick $D key --id "$1" --keys "ctrl+a delete" >/dev/null; }
export HAND_REST=2   # their turn is over sooner than in earnest
app form; F=$W; app mine; M=$W; $D move --id "$F" --x 60 --y 60 >/dev/null; $D move --id "$M" --x 1000 --y 60 >/dev/null; $D end >/dev/null; sleep 6; $D begin >/dev/null
town=$(spot "$F" Town); note=$(spot "$F" Note)

$D click --id "$F" --match Name >/dev/null; $D type --id "$F" --text "Rosa" >/dev/null; they to "$town" click type "Delft"; agent type --id "$F" --text " Lind"; done_
ok "between two steps they write in another field of the window: each has its own"   '[ $code = 0 ] && [ "$(field "$F" Name)" = "Rosa Lind" ] && [ "$(field "$F" Town)" = Delft ] && says "back where you were" || { echo "$out"; field "$F" Name; field "$F" Town; false; }'
they to "$note" click; agent key --id "$F" --keys "! !"; done_
ok "the same with keys"                                                    '[ $code = 0 ] && [ "$(field "$F" Name)" = "Rosa Lind!!" ] && [ -z "$(field "$F" Note)" ] || { echo "$out"; field "$F" Name; field "$F" Note; false; }'
they to "$town" click; agent click --id "$F" --match Note; done_; $D type --id "$F" --text "gate" >/dev/null
ok "a click of the agent's own goes where it says"                         '[ "$(field "$F" Note)" = gate ] && [ "$(field "$F" Town)" = Delft ] || { field "$F" Note; field "$F" Town; false; }'
clear_ "$F" Name; $D type --id "$F" --text "Rosa" >/dev/null; they to "$(spot "$F" Name)" click key End key BackSpace key BackSpace key BackSpace key BackSpace type "Tom"; agent type --id "$F" --text " Lind"; done_
ok "they wrote something else there: it is left to them, and it says so"   '[ $code = 1 ] && says PLACE_LOST "nothing was sent" && [ "$(field "$F" Name)" = Tom ] || { echo "$out"; field "$F" Name; false; }'

clear_ "$F" Name; clear_ "$F" Town; long="the quick brown fox jumps over the lazy dog and runs on"; $D click --id "$F" --match Name >/dev/null; agent type --id "$F" --text "$long"; sleep 1.4; they to "$town" click type "Delft"; done_
ok "the same in the middle of a text"                                      '[ $code = 0 ] && [ "$(field "$F" Name)" = "$long" ] && [ "$(field "$F" Town)" = Delft ] || { echo "$out"; field "$F" Name; field "$F" Town; false; }'

one="Dear Rosa, thank you so much for the lavender you brought us in spring."; spot_=1300,500
$D click --id "$M" --match "My notes" >/dev/null; agent type --id "$M" --text "$one"; sleep 1.6; they to $spot_ click type " milk, eggs"; done_
ok "they write in the same document in the middle of a sentence: both are whole"  '[ $code = 0 ] && grep -qF "$one" mine.txt && grep -qF " milk, eggs" mine.txt && [ $(wc -m < mine.txt) = $((${#one} + 11)) ] && says "Theirs is untouched" || { echo "$out"; cat mine.txt; false; }'
clear_ "$M" "My notes"; $D type --id "$M" --text "Dear Rosa," >/dev/null; $D key --id "$M" --keys enter >/dev/null; they to $spot_ click key Home key Up type "Shopping\n"; agent type --id "$M" --text "thank you."; done_
ok "between two steps they write a line above it"                          '[ $code = 0 ] && [ "$(tr "\n" "|" < mine.txt)" = "Shopping|Dear Rosa,|thank you." ] || { echo "$out"; cat mine.txt; false; }'
letter=$'Dear Rosa,\n\nthank you for the lavender.\nThe bees like it.\n\nSam'
clear_ "$M" "My notes"; agent type --id "$M" --text "$letter"; sleep 1.2; mid=$(wc -m < mine.txt); done_
ok "a letter with line breaks is written before their eyes"                '[ $code = 0 ] && [ "$(cat mine.txt)" = "$letter" ] && [ $mid -gt 3 ] && [ $mid -lt ${#letter} ] && says TYPED verified || { echo "$out"; echo "in between: $mid"; cat mine.txt; false; }'
clear_ "$M" "My notes"; agent type --id "$M" --text $'if a:\n    b()'; done_
ok "a text that is moved in is typed too, and nothing moves it twice"     '[ $code = 0 ] && says TYPED && [ "$(cat mine.txt)" = $'"'if a:\\n    b()'"' ] || { echo "$out"; cat mine.txt; false; }'
clear_ "$M" "My notes"; agent type --id "$M" --text "$one"; sleep 1.6; they to $spot_ click $(printf 'key BackSpace %.0s' {1..40}) type "no"; done_
ok "they wrote over it: the rest is not typed"                             '[ $code = 1 ] && says INTERRUPTED_MIDSEND && [ "$(cat mine.txt)" != "" ] && ! grep -q spring mine.txt || { echo "$out"; cat mine.txt; false; }'
[ ! -e "$XDG_RUNTIME_DIR/glowhand/place" ] || { ok "what is kept of the place holds nothing of the text" '! grep -q "Rosa\|milk" "$XDG_RUNTIME_DIR/glowhand/place"'; }
kill $p_form $p_mine
# an editor that is open already puts a new document into the window that is there: that is the person's
mkdir -p papers; echo "milk" > papers/list.txt; for app in mousepad gedit xed geany; do command -v $app >/dev/null && break; app=; done
if [ -n "$app" ]; then
  $D end >/dev/null; $app papers/list.txt >/dev/null 2>&1 & own=$!; O=$($D find --title list.txt --timeout 20); $D begin >/dev/null
  out=$($D launch -- $app papers/letter.txt 2>&1); code=$?; L=$(grep -oE "LAUNCHED window [0-9]+" <<<"$out" | grep -oE "[0-9]+")
  ok "$app: the agent's letter gets a window of its own"                   '[ -n "$L" ] && [ "$L" != "$O" ] && $D windows | grep -q "^$O.*list.txt" || { echo "$out"; $D windows; false; }'
  $D type --id "$L" --text "Dear Rosa" >/dev/null; out=$($D key --id "$L" --keys ctrl+s 2>&1)
  ok "$app: after ctrl+s it says which file was written, outside the home folder too" 'says "WRITTEN $PWD/papers/letter.txt" && [ "$(cat papers/letter.txt)" = "Dear Rosa" ] || { echo "$out"; $D windows; false; }'
  for w in $L $O; do $D close --id "$w" >/dev/null 2>&1; done; kill $own 2>/dev/null
else echo "SKIP  an editor with tabs (none is installed)"; fi
if command -v thunar >/dev/null; then
  mkdir -p files; for f in apple bread cheese; do echo $f > files/$f.txt; done
  $D launch -- thunar "$PWD/files" >/dev/null 2>&1; T=$($D find --title "files - Thunar" --timeout 20); $D wait --id "$T" --text cheese --timeout 10 >/dev/null; sleep 1
  $D look --id "$T" --plain > /dev/null 2>&1; at(){ $D text --id "$T" --match "$1" | grep -oE "[0-9]+,[0-9]+" | head -1; }; a=$(at apple); c=$(at cheese)
  $D click --id "$T" --x ${a%,*} --y ${a#*,} >/dev/null; sleep 0.6; they to "$c" click; agent key --id "$T" --keys "ctrl+x"; done_
  ok "files: they chose another one meanwhile, and that is not cut"        '[ -n "$a" ] && [ -n "$c" ] && [ $code = 1 ] && says PLACE_LOST "nothing was sent" || { echo "at $a and $c"; echo "$out"; false; }'
  $D click --id "$T" --x ${a%,*} --y ${a#*,} >/dev/null; sleep 0.6; they to 40,1500; agent key --id "$T" --keys "F2"; done_
  ok "files: they only moved the mouse, and it goes on"                    '[ $code = 0 ] || { echo "$out"; false; }'
  $D key --id "$T" --keys "esc" >/dev/null 2>&1; $D close --id "$T" >/dev/null 2>&1
else echo "SKIP  a file manager (Thunar is not installed)"; fi
if own_browser; then
  cat > page.html <<'X'
<!doctype html><title>Two fields</title><style>body{font:22px sans-serif;margin:40px}input,textarea{font-size:22px;width:600px;display:block;margin:10px 0 30px}</style><label>Name<input id=a></label><label>Town<input id=b></label><label>Letter<textarea id=c rows=6></textarea></label>
<label>Message<textarea id=d rows=3></textarea></label>
<script>let sent='';d.onkeydown=e=>{if(e.key=='Enter'&&!e.shiftKey){e.preventDefault();sent='SENT';d.value=''}};setInterval(()=>document.title=[a.value,b.value,c.value.replace(/\n/g,'|')].join('/')+sent+d.value.replace(/\n/g,'|')+' Two fields',50)</script>
X
  now(){ sleep 0.3; $D windows | awk -F'\t' -v w="$B" '$1==w{print $3}' | sed 's/ - [A-Z][a-z]*$//'; }
  $D browser "file://$PWD/page.html" >/dev/null 2>&1; B=$($D find --title "Two fields" --timeout 40); $D wait --id "$B" --text Town --timeout 15 >/dev/null
  $D click --id "$B" --match Name >/dev/null; $D type --id "$B" --text "Rosa" >/dev/null; they to "$(spot "$B" Town)" click type "Delft"; agent type --id "$B" --text " Lind"; done_
  ok "a page: each has its own field"                                      '[ $code = 0 ] && [ "$(now)" = "Rosa Lind/Delft/ Two fields" ] || { echo "$out"; now; false; }'
  $D click --id "$B" --match Letter >/dev/null; agent type --id "$B" --text "$one"; sleep 1.6; they to "$(spot "$B" Letter)" click type " milk, eggs"; done_
  ok "a page: two in one letter"                                           '[ $code = 0 ] && [[ "$(now)" == *"$one"* ]] && [[ "$(now)" == *"milk, eggs"* ]] || { echo "$out"; now; false; }'
  $D click --id "$B" --match Message >/dev/null; agent type --id "$B" --text $'See you\nat five'; done_
  ok "a chat: a line break is one, and sends nothing"                      '[ $code = 0 ] && [[ "$(now)" == *"See you|at five"* ]] && [[ "$(now)" != *SENT* ]] || { echo "$out"; now; false; }'
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

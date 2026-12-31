#!/bin/bash
# Work that can be followed: what is used comes into view, the pointer travels, text is typed. tests/virtual.sh tests/follow.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
unset HAND_PACE; $D begin >/dev/null
for kit in gtk3 gtk4; do
  /usr/bin/python3 "$here/follow.py" $kit $kit.log 2>/dev/null & p=$!; W=$($D find --title follow-$kit --timeout 15); $D wait --id "$W" >/dev/null
  $D fill --id "$W" "Field 2=hello there" > out 2>&1; r=$?
  ok "$kit: a field is typed in letter by letter"           '[ $r = 0 ] && [ "$(grep -c " text 2 " $kit.log)" -ge 10 ] && grep -q "hello there" $kit.log || { cat out $kit.log; false; }'
  $D fill --id "$W" "Field 22=far below" > out 2>&1; r=$?
  ok "$kit: one far below is scrolled to before a letter"   '[ $r = 0 ] && [ "$(grep -m1 " text 22 " $kit.log | awk "{print \$6}")" -gt 100 ] && grep " text 22 " $kit.log | grep -q "far below" || { cat out; tail -3 $kit.log; false; }'
  $D fill --id "$W" "Field 1=top" "Field 20=low" > out 2>&1
  ok "$kit: what was scrolled away again is still read back" 'grep -q "FILLED 2" out || { cat out; false; }'
  $D fill --id "$W" "Field 22=$(printf 'long %.0s' $(seq 80))" > out 2>&1; r=$?
  ok "$kit: a long text is typed as well, and quicker"      '[ $r = 0 ] && [ "$(grep -c " text 22 " $kit.log)" -gt 300 ] || { cat out; grep -c " text 22 " $kit.log; false; }'
  # without `begin`: the window is not even scrolled before the glow has warned
  $D end >/dev/null; for _ in $(seq 80); do [ -z "$(mine 'hand-.* __glow')" ] && break; sleep 0.1; done; dark=$(mine 'hand-.* __glow')
  $D click --id "$W" --match "Field 1" >/dev/null 2>&1; $D end >/dev/null; for _ in $(seq 80); do [ -z "$(mine 'hand-.* __glow')" ] && break; sleep 0.1; done
  : > $kit.log; t0=$(/usr/bin/python3 -c 'import time; print(time.monotonic())'); $D fill --id "$W" "Field 22=x" > out 2>&1; r=$?
  ok "$kit: the glow warns before the window is scrolled"   '[ $r = 0 ] && [ -z "$dark" ] && awk -v t="$t0" "/ moved /{exit !(\$1-t>=1.9)}" <(tr -d "\000" < $kit.log) && grep -aq " moved " $kit.log || { cat out; tr -d "\000" < $kit.log | head -3; echo "began $t0"; false; }'
  $D begin >/dev/null
  $D click --id "$W" --match "Hold me" --hold 6 --until "Unlocked" > out 2>&1; r=$?
  ok "$kit: a button is held until something comes"         '[ $r = 0 ] && grep -qE "HELD (0\.[89]|[1-3]\.)" out || { cat out; false; }'
  # five clicks on one button: not all on one spot, all inside it, and held about as long as a hand does
  : > $kit.log; for _ in 1 2 3 4 5; do $D click --id "$W" --match "Hold me" | grep -o "CLICKED .*"; sleep 0.5; done > spots; $D end >/dev/null; $D begin >/dev/null
  ok "$kit: a button is pressed on a different spot each time" '[ "$(grep -c CLICKED spots)" = 5 ] && [ "$(sort -u spots | wc -l)" -ge 3 ] && [ "$(tr -d "\000" < $kit.log | grep -c up)" = 5 ] || { cat spots; tr -d "\000" < $kit.log; false; }'
  ok "$kit: and held as long as a hand does"                'tr -d "\000" < $kit.log | awk "/ down/{d=\$1} / up/{h=\$1-d; if (h<0.05 || h>0.3) bad=1; n++} END{exit !(n==5 && !bad)}" || { tr -d "\000" < $kit.log; false; }'
  kill $p; wait $p 2>/dev/null
done
python=$(command -v python3); /usr/bin/python3 -c 'import tkinter' 2>/dev/null && python=/usr/bin/python3
$python "$here/follow.py" tk tk.log & p=$!; W=$($D find --title follow-tk --timeout 15); $D wait --id "$W" >/dev/null
read -r x y < <($D windows | awk -F'\t' -v w="$W" '$1==w{split($2,a,/[ ,x]/); print a[1], a[2]}')
moves(){ grep -c motion tk.log; }
$D click --id "$W" --at 40,40 >/dev/null; : > tk.log; $D click --id "$W" --at 600,400 >/dev/null; sleep 0.2
ok "the pointer travels to a click, and rests there"        '[ "$(moves)" -ge 10 ] && awk "/motion/{m=\$1} /down/{exit !(\$1-m>=0.1)}" tk.log || { cat tk.log; false; }'
: > tk.log; $D drag --id "$W" --at 600,400 --by -500,-300 >/dev/null; sleep 0.2
ok "and it carries a drag along"                            '[ "$(awk "/down/{d=1} /up/{d=0} d&&/motion/{n++} END{print n+0}" tk.log)" -ge 15 ] || { cat tk.log; false; }'
# how far the way lies off the straight line, in dots
off(){ /usr/bin/python3 - "$1" <<'P'
import sys
down = False; ways = [[]]
for l in open("tk.log"):
    w = l.split()
    if w[1] == "down": down = True; ways.append([])
    elif w[1] == "up": down = False; ways.append([])
    elif w[1] == "motion" and down == (sys.argv[1] == "drag"): ways[-1].append((int(w[2]), int(w[3])))
most = 0
for p in ways:
    if len(p) > 5:
        (a, b), (c, d) = p[0], p[-1]; long = max(1, ((c-a)**2 + (d-b)**2) ** .5)
        most = max(most, max(abs((x-a)*(d-b) - (y-b)*(c-a)) / long for x, y in p))
print(int(most))
P
}
ok "the drag is straight"                                   '[ "$(off drag)" -le 2 ] || { off drag; cat tk.log; false; }'
: > tk.log; for _ in 1 2 3; do $D click --id "$W" --at 60,60 >/dev/null; $D click --id "$W" --at 640,440 >/dev/null; done; sleep 0.2
ok "the pointer comes in a bow, not along a ruler"          '[ "$(off way)" -ge 6 ] && [ "$(off way)" -le 200 ] || { off way; false; }'
# the person takes the mouse on the way
: > tk.log; (sleep 0.05; for _ in $(seq 40); do xdotool mousemove_relative -- 37 5; sleep 0.04; done) & m=$!
$D click --id "$W" --at 650,450 > out 2>&1; r=$?; wait $m
ok "the person moves the mouse: nothing is pressed"         '[ $r != 0 ] && grep -q POINTER_MOVED out && ! grep -q down tk.log || { cat out tk.log; false; }'
$D click --id "$W" --at 40,40 >/dev/null; : > tk.log; HAND_PACE=quick $D click --id "$W" --at 600,400 >/dev/null; sleep 0.2
ok "quick: straight there"                                  '[ "$(moves)" -le 3 ] && grep -q down tk.log || { cat tk.log; false; }'
$D pace quick >/dev/null; a=$($D pace); $D pace calm >/dev/null; b=$($D pace); out=$($D pace fast 2>&1)
ok "the pace is kept"                                       '[ "$a" = "PACE quick" ] && [ "$b" = "PACE calm" ] && [[ $out == *PACE_USAGE* ]]'
kill $p; wait $p 2>/dev/null
if own_browser; then
  cat > far.html <<'H'
<!doctype html><title>start</title><body><label>Top <input id=a></label><div style="height:3000px"></div><label>Deep <input id=b></label><div style="height:900px"></div>
<script>let s=0,k=0;addEventListener('scroll',()=>s++);b.oninput=()=>{k++;document.title=`typed ${k} steps ${s} seen ${b.getBoundingClientRect().top>0&&b.getBoundingClientRect().bottom<innerHeight} ${b.value}.`}</script>
H
  $D browser "file://$PWD/far.html" >/dev/null 2>&1; for _ in $(seq 40); do $D page --port $port 2>/dev/null | grep -q Deep && break; sleep 0.3; done
  $D page --port $port --into Deep --type "hello deep" > out 2>&1; sleep 0.5; t=$($D windows | grep -o "typed .*\." )
  ok "a web page scrolls to the field, and is typed in"     '[[ $t =~ typed\ 10\ steps\ ([0-9]+)\ seen\ true\ hello\ deep ]] && [ "${BASH_REMATCH[1]}" -ge 4 ] || { cat out; echo "$t"; false; }'
else echo "SKIP  a web page (no Chromium-based browser is installed)"; fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

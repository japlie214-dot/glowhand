#!/bin/bash
# Whatever is used is brought into view and framed, not only fields. tests/virtual.sh tests/framed.sh [gtk3] [gtk4] [drawn] [web]
set -- ${@:-gtk3 drawn web}; parts=" $* "   # gtk4 is framed4.sh, so that both run at the same time
. "$(dirname "$(readlink -f "$0")")/lib.sh"
unset HAND_PACE; $D begin >/dev/null
f=$XDG_RUNTIME_DIR/glowhand/frame
# what is framed while a command runs, one line for each new frame; `drawn` is a window of the glow with that very place
framed(){ rm -f "$f"; : > seen; "$@" > out 2>&1 & local p=$! now was=; while kill -0 $p 2>/dev/null; do now=$(cat "$f" 2>/dev/null); [ -n "$now" ] && [ "$now" != "$was" ] && { echo "$now" >> seen; was=$now; }; sleep 0.03; done; wait $p; }
# the last frame lies in the window, is not the whole of it, and holds the point that was clicked
fits(){ read -r fx fy fw fh _ < <(tail -1 seen); [ -n "$fh" ] || { echo "no frame: $(cat out)"; return 1; }
  read -r x y < <(grep -oE '(CLICKED|HOVERING) [0-9]+ [0-9]+' out | tail -1 | cut -d' ' -f2-); x=${x:-$((fx + fw / 2))}; y=${y:-$((fy + fh / 2))}
  [ $x -ge $fx ] && [ $x -le $((fx + fw)) ] && [ $y -ge $fy ] && [ $y -le $((fy + fh)) ] && [ $((fw * fh)) -lt $((ww * wh / 2)) ] && [ $y -ge $wy ] && [ $y -le $((wy + wh)) ] || { echo "frame $fx,$fy ${fw}x$fh, clicked $x,$y, window $wx,$wy ${ww}x$wh: $(cat out)"; return 1; }; }
# where the window is. Without one it says so and that part is left out: `xwininfo` with no id would wait for a click for ever
place(){ [ -n "$W" ] || { ok "$1: the window opens" false; return 1; }; $D wait --id "$W" >/dev/null
  read -r wx wy ww wh < <(xwininfo -id "$W" | awk '/Absolute.*X/{x=$4} /Absolute.*Y/{y=$4} /Width/{w=$2} /Height/{h=$2} END{print x,y,w,h}'); }
for kit in gtk3 gtk4; do
  [[ $parts == *" $kit "* ]] || continue
  /usr/bin/python3 "$here/framed.py" $kit 2>/dev/null & p=$!; W=$($D find --title framed-$kit --timeout 45)
  place "$kit" || { kill $p 2>/dev/null; wait $p 2>/dev/null; continue; }; miss=
  for c in Push Last Tick Stay Two One Turn Link Slide Count Plus Name More; do framed $D hover --id "$W" --match "$c"; fits > why || { miss+=" $c"; cat why; }; done
  ok "$kit: 13 kinds of controls come into view and are framed${miss:+, but not$miss}" '[ -z "$miss" ]'
  framed $D click --id "$W" --match Push; ok "$kit: a button that is clicked"        fits
  framed $D press --id "$W" --match Last; ok "$kit: a button pressed without the pointer" fits
  framed $D set --id "$W" --match Slide --value 40; ok "$kit: a slider that is set"   fits
  framed $D fill --id "$W" "Colour=Blue"; ok "$kit: a list that is filled in"         '[ -s seen ] && grep -qE "FILLED|NOT_VERIFIED" out || { cat out; false; }'
  $D click --id "$W" --match Name >/dev/null; framed $D type --id "$W" --text hello;  ok "$kit: the field that is typed in" fits
  framed $D key --id "$W" --keys end;     ok "$kit: what a plain key acts on"         fits
  framed $D key --id "$W" --keys ctrl+a;  ok "$kit: a shortcut acts on the app: no frame" '[ ! -s seen ] || { cat seen; false; }'
  framed $D click --id "$W" --at 300,200; ok "$kit: a bare point"                     fits
  kill $p; wait $p 2>/dev/null
done
# an app that only draws
if [[ $parts == *" drawn "* ]]; then
/usr/bin/python3 "$here/canvas.py" plain c.log --light --scale 1 & p=$!; W=$($D find --title plain --timeout 45); sleep 0.5
if place "drawn only"; then
framed $D click --id "$W" --seen "Reset for free"; ok "drawn only: words on it"       fits
n=$($D look --id "$W" --plain --match green | grep -oE '#[0-9]+$' | head -1); framed $D click --id "$W" --seen "$n"; ok "drawn only: a number from the list" fits
framed $D click --id "$W" --ocr "Nothing drawn yet"; ok "drawn only: words that are read"  fits
# the frame is really on the screen: a window of the glow, a little bigger than what it goes round
$D hover --id "$W" --seen "$n" >/dev/null & sleep 0.1; up=; for _ in $(seq 60); do [ -s "$f" ] && { read -r a b c d _ < "$f"; sleep 0.12; xwininfo -root -children | grep glowhand-glow | grep -oE " [0-9]+x[0-9]+\+" | tr "x+" "  " | awk -v w=$c -v h=$d '$1>=w && $1<=w+60 && $2>=h && $2<=h+60 && $1-w==$2-h{f=1} END{exit !f}' && up=1; break; }; sleep 0.03; done; wait $!
ok "the glow draws it"                                    '[ -n "$up" ]'
fi; kill $p 2>/dev/null; wait $p 2>/dev/null
fi
[[ $parts == *" web "* ]] && for b in helium chromium google-chrome brave-browser microsoft-edge vivaldi; do real=$(command -v $b) && break; done
if [[ $parts != *" web "* ]]; then :; elif [ -n "$real" ]; then
  cat > web.html <<'H'
<!doctype html><title>framed web</title><body style="margin:0"><button style="margin:40px">Send it</button><p><a href="#x">A link</a><div style="height:2500px"></div><label>Deep <input id=d></label><p><input type=checkbox id=k><label for=k>Agree</label><div style="height:900px"></div>
H
  $D browser "file://$PWD/web.html" >/dev/null 2>&1; for _ in $(seq 40); do $D page 2>/dev/null | grep -q Deep && break; sleep 0.3; done
  W=$($D find --title "framed web" --timeout 45)
  if place web; then
  framed $D page --into Deep --type "hi"; sleep 0.4
  read -r l t bw bh < <($D tree --id "$W" --match Deep | grep -E "entry|text" | tail -1 | sed -E 's/.*@(-?[0-9]+),(-?[0-9]+) ([0-9]+)x([0-9]+).*/\1 \2 \3 \4/')
  ok "web: a field typed in from the background is framed where it is" 'fits && dx=$((fx - l)) && dy=$((fy - t)) && [ ${dx#-} -le 6 ] && [ ${dy#-} -le 6 ] && [ $((fw - bw)) -le 4 ] && [ $((bw - fw)) -le 4 ] || { cat seen; echo "the browser says $l,$t ${bw}x$bh; window $wx,$wy ${ww}x$wh"; false; }'
  framed $D click --id "$W" --match Agree; ok "web: a box to tick"                   fits
  framed $D click --id "$W" --match "Send it"; ok "web: a button far above"          fits
  framed $D hover --id "$W" --match "A link"; ok "web: a link"                       fits
  fi
else echo "SKIP  a web page (no Chromium-based browser is installed)"; fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

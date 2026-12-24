#!/bin/bash
# The same tasks on varied ground, so glowhand is not fitted to one app, theme or screen: a small form in GTK3, GTK4
# and Tk, and xedit, each with a theme, font size, scale, window place and size, text and keyboard layout picked at
# random. tests/virtual.sh tests/terrain.sh     (GLOWHAND_SEED=N replays one draw; it is printed first)
. "$(dirname "$(readlink -f "$0")")/lib.sh"
F=$here/form.py
seed=${GLOWHAND_SEED:-$((RANDOM * 32768 + RANDOM))}; RANDOM=$seed
# pick NAME VALUES...: sets NAME to one of them. Not through $(...): a subshell draws from a seed of its own.
pick(){ local -n picked=$1; shift; picked=${@:RANDOM % $# + 1:1}; }
read -r sw sh < <($D doctor | sed -n 's/.*display [^ ]* \([0-9]*\)x\([0-9]*\).*/\1 \2/p')
[ -n "$sw" ] || read -r sw sh < <(xdpyinfo | awk '/dimensions:/{split($2,a,"x"); print a[1], a[2]}')
pick layout us de fr
setxkbmap "$layout" 2>/dev/null
texts=("Crème brûlée" "Zoë & Ana, 50% (x+y)" "Привет мир" "terrain check 42" "a_b-c/d @home #7" "Ñandú über straße")
echo "NOTE seed $seed: screen ${sw}x${sh}, keyboard $layout (replay: GLOWHAND_SEED=$seed HAND_SCREEN=${sw}x${sh} tests/virtual.sh tests/terrain.sh)"
$D begin >/dev/null

for kit in $(printf '%s\n' gtk3 gtk4 tk | shuf --random-source=<(yes $seed)); do
  pick theme Greybird Adwaita Adwaita:dark HighContrast Greybird-compact Greybird-dark
  pick font 9 11 13 16 20; pick scale 1 1 2
  [ "$kit" = tk ] && scale=1
  dark=; [[ $theme == *dark* ]] && dark=--dark
  pick text "${texts[@]}"
  title="terrain-$kit"; log=$kit.log
  # the window keeps to the screen, anywhere on it, at a size from cramped to roomy
  ww=$((560 + RANDOM % 600)); wh=$((420 + RANDOM % 500)); ww=$((ww * scale)); wh=$((wh * scale))
  ((ww > sw - 40)) && ww=$((sw - 40)); ((wh > sh - 80)) && wh=$((sh - 80))
  x=$((RANDOM % (sw - ww))); y=$((30 + RANDOM % (sh - wh - 30)))
  echo "NOTE $kit: theme $theme, font $font, scale $scale, window ${ww}x${wh} at $x,$y, text \"$text\""
  GTK_THEME=$theme GDK_SCALE=$scale $D launch -- /usr/bin/python3 "$F" $kit "$title" $log $dark --font $font >/dev/null
  W=$(win "$title")
  ok "$kit: the window is found"                 '[ -n "$W" ]' || continue
  $D move --id "$W" --x $x --y $y --width $ww --height $wh >/dev/null; $D wait --id "$W" >/dev/null
  # the field has the keyboard when the form opens
  out=$($D type --id "$W" --text "$text" 2>&1)
  ok "$kit: \"$text\" is typed in a $layout layout" '[ "$(sed -n "s/^name //p" $log | tail -1)" = "$text" ] || { echo "$out"; tail -2 $log; false; }'
  out=$($D click --id "$W" --ocr "Save draft" 2>&1)
  ok "$kit: a button is clicked by the words on it" 'grep -qxF "save $text" $log || { echo "$out"; echo "read there:"; $D text --id "$W" | head -12; false; }'
  if [ $kit = tk ]; then
    out=$($D click --id "$W" --ocr Subscribe 2>&1)
  else
    before=$(grep -c "^save " $log); out=$($D click --id "$W" --match "Save draft" 2>&1)
    ok "$kit: and by its name"                   '[ "$(grep -c "^save " $log)" = $((before + 1)) ] || { echo "$out"; false; }'
    out=$($D click --id "$W" --match Subscribe 2>&1)
  fi
  ok "$kit: a check box is ticked"               'grep -qx "subscribe 1" $log || { echo "$out"; echo "read there:"; $D text --id "$W" | head -12; false; }'
  out=$($D text --id "$W" --match Saved 2>&1)
  ok "$kit: the status line is read off the screen" '[[ $out == *Saved* ]] || { echo "$out" | head -5; false; }'
  $D close --id "$W" >/dev/null
done

# the old X toolkit: no accessibility at all, so only the screen tells what happened
if command -v xedit >/dev/null; then
  words="terrain $((RANDOM % 900 + 100)) ok"
  $D launch -- xedit >/dev/null; X=$(win xedit)
  [ -z "$X" ] && X=$($D find --app xedit --timeout 10 2>/dev/null)
  ok "xedit: the window is found"                '[ -n "$X" ]'
  if [ -n "$X" ]; then
    read -r gx gy gw gh < <($D windows | awk -F'\t' -v id="$X" '$1==id{split($2,g,"[, x]"); print g[1], g[2], g[3], g[4]}')
    $D click --id "$X" --x $((gx + gw / 2)) --y $((gy + gh * 2 / 3)) >/dev/null
    $D type --id "$X" --text "$words" >/dev/null 2>&1
    out=$($D text --id "$X" --match "$words" 2>&1)
    ok "xedit: \"$words\" is typed and read back off the screen" '[[ $out == *"$words"* ]] || { echo "$out" | head -5; false; }'
    $D close --id "$X" >/dev/null 2>&1; sleep 0.3
    D2=$($D find --app xedit --dialog --timeout 1 2>/dev/null) && $D close --id "$D2" >/dev/null 2>&1
    kill $(mine xedit) 2>/dev/null
  fi
fi
setxkbmap us 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

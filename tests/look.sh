#!/bin/bash
# `look`: seeing and clicking what an app does not report: light at ordinary size and dark at double.
# tests/look.sh all: the other two pairs as well; tests/look.sh "--dark 1": one pair
. "$(dirname "$(readlink -f "$0")")/lib.sh"
C=$here/canvas.py
export XDG_DATA_HOME=$tmp/data   # names given here are not mixed with anyone's own
colours(){ local c; for c in red green blue; do grep -qE " \? [0-9]+,[0-9]+ $c #" <<<"$list" || return 1; done; }
$D begin >/dev/null
clicked(){ local i; for i in $(seq 15); do [ "$(tail -1 $log 2>/dev/null)" = "$1" ] && return; sleep 0.1; done; tail -2 $log; return 1; }
number(){ $D look --id $W --plain | awk -v x=$1 -v y=$2 '{ for (i = 2; i < NF; i++) if ($i ~ /^[0-9]+,[0-9]+$/) { split($i, p, ","); d = (p[1]-x)^2 + (p[2]-y)^2; if (!n || d < best) { best = d; n = $NF } } } END { print substr(n, 2) }'; }
all=("--light 1" "--dark 2"); [ "$1" = all ] && all+=("--dark 1" "--light 2"); [ -n "$1" ] && [ "$1" != all ] && all=("$1")
for look in "${all[@]}"; do
  set -- $look; k=$2; t="canvas$1-$k"; log=$t.log
  /usr/bin/python3 "$C" "$t" $log $1 --scale $k & p=$!
  W=$(win "$t"); sleep 0.5; $D move --id $W --x 60 --y 80 --width $((560 * k)) --height $((320 * k)) >/dev/null; sleep 0.4
  read -r X Y < <($D shot --id $W --out s.png | awk '/screen_[xy]/{print $3}' | paste -sd' ')
  list=$($D look --id $W); [ -n "$LOOK_SAY" ] && echo "$list"
  ok "$t: an app without controls says so" 'grep -q "reports no controls" <<<"$list"'
  ok "$t: words are read, also on a button in opposite colours" 'grep -q "\"Nothing drawn yet\"" <<<"$list" && grep -q "box \"Reset for free\"" <<<"$list"'
  ok "$t: colours are told by name" colours
  $D click --id $W --seen "Reset for free" >/dev/null
  ok "$t: words on it are clicked by name" 'clicked reset'
  # the pen is named while it is the chosen tool, the others while they are not
  i=0; for tool in pen fill crop wave; do n=$(number $((X + (40 + i * 50) * k)) $((Y + 32 * k))); $D look --id $W --name "$n=my $tool" >/dev/null; i=$((i + 1)); done
  hit=0; for tool in fill pen wave crop pen; do $D click --id $W --seen "my $tool" >/dev/null; clicked $tool >/dev/null && hit=$((hit + 1)); done
  ok "$t: icons are known by the names given, chosen or not ($hit of 5)" '[ $hit = 5 ]'
  n=$($D look --id $W --plain --match green | grep -oE '#[0-9]+$' | head -1)
  $D click --id $W --seen "$n" >/dev/null; ok "$t: a number from the list clicks that thing" 'clicked green'
  kill $p; wait $p 2>/dev/null
  # another run of the app, somewhere else on the screen: the names are still there
  /usr/bin/python3 "$C" "$t" $log $1 --scale $k & p=$!
  W=$(win "$t"); sleep 0.5; $D move --id $W --x 333 --y 211 --width $((560 * k)) --height $((320 * k)) >/dev/null; sleep 0.4
  $D click --id $W --seen "my wave" >/dev/null; ok "$t: names outlive the app" 'clicked wave'
  $D look --id $W --plain >/dev/null; n=$($D look --id $W --plain --match blue | grep -oE '[0-9]+$' | head -1)
  $D move --id $W --x 333 --y 211 --width 200 --height 100 >/dev/null; sleep 0.4; before=$(wc -l < $log)
  out=$($D click --id $W --seen ${n:-1} 2>&1)
  ok "$t: a number whose place has changed is refused" 'grep -q LOOKS_DIFFERENT <<<"$out" && [ "$(wc -l < $log)" = $before ]'
  kill $p; wait $p 2>/dev/null; rm -rf "$tmp/data"
done
ok 'a name without a number is refused' '$D look --id $($D windows | head -1 | cut -f1) --name x=y 2>&1 | grep -q BAD_NAME'
echo "$pass passed, $fail failed"
[ $fail = 0 ]

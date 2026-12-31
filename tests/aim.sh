#!/bin/bash
# Where a press lands: somewhere on a thing, a little elsewhere each time, or on just the part of it that is asked for. aim_web.sh does it in a page.
# tests/virtual.sh tests/aim.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
$D begin >/dev/null
for v in 3 4; do
  rm -f kit.json; /usr/bin/python3 "$here/twokits.py" $v 2>/dev/null & p=$!; W=$($D find --title kit$v --timeout 20); $D wait --id "$W" >/dev/null
  for i in 1 2 3 4 5 6; do $D click --id "$W" --match Text; done > spots 2>&1
  ok "gtk$v: a field is pressed at a different spot each time"     '[ "$(grep -o "CLICKED .*" spots | sort -u | wc -l)" -ge 5 ] || { cat spots; false; }'
  for part in 90%,50% 90%,50% middle; do $D click --id "$W" --match Line --spot $part; done > spots 2>&1; mapfile -t at < <(grep -o "CLICKED .*" spots | cut -d" " -f2)
  ok "gtk$v: or at just the part that is asked for"                '[ "${at[0]}" = "${at[1]}" ] && [ "${at[0]}" -gt $((at[2] + 200)) ] || { cat spots; false; }'
  # what was pressed is marked, and marked words read badly: the mark is taken away in between
  for i in 1 2 3 4; do $D click --id "$W" --match Line >/dev/null; sleep 0.5; $D click --id "$W" --ocr "Only to read: honey and wax"; done > spots 2>&1
  ok "gtk$v: so are words that are only seen on the picture"       '[ "$(grep -o "CLICKED .*" spots | sort -u | wc -l)" -ge 3 ] || { cat spots; false; }'
  kill $p; wait $p 2>/dev/null
done
# it tells the place of its keys with a margin counted twice: each press still has to land on the one that was named
if command -v gnome-calculator >/dev/null; then
  $D launch -- gnome-calculator >/dev/null; W=$(win Calculator); $D wait --id "$W" >/dev/null; keys="1 2 3 4 5 6 7 8 9 8 5 2 4 6"
  for k in $keys; do $D click --id "$W" --match $k --role button; done > spots 2>&1; sleep 0.5
  ok "fourteen keys of a calculator, each the one that is named"   '$D tree --id "$W" | grep -q "text=\"${keys// /}\"" || { cat spots; $D tree --id "$W" | grep "text=\|button \"[0-9]"; false; }'
  $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  a calculator (gnome-calculator is not installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

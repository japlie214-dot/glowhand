#!/bin/bash
# The film of a job: what is on it, what must never be on it, and that nothing is saved unasked.
# tests/virtual.sh tests/film.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
run="$XDG_RUNTIME_DIR/glowhand"
app(){ /usr/bin/python3 "$here/desk.py" "$1" 2>/dev/null & eval "p_$1=$!"; local w; w=$($D find --title "$1" --timeout 30); $D wait --id "$w" >/dev/null; echo "$w" > "$1.id"; }
app member; W=$(cat member.id); app mine; M=$(cat mine.id); $D move --id "$W" --x 700 --y 500 >/dev/null; $D move --id "$M" --x 1230 --y 500 >/dev/null
$D focus --id "$M" >/dev/null; $D type --id "$M" --text "Dentist Thursday 4711" >/dev/null; $D end >/dev/null; sleep 6
$D film > none 2>&1; ok "no job, no film: it says so"                          'grep -q "ERROR NO_FILM" none'
cat > steps <<X
{"description": "Open the member list", "next": "Write the town", "command": "hand begin 'Add a town to the member'; hand focus --id $W; sleep 1"}
{"think": 0.5, "description": "Write the town", "command": "hand click --id $W --match Town; hand type --id $W --text 'Bandung and the hills around it'"}
{"think": 2.5, "description": "Finish", "command": "hand end"}
X
/usr/bin/python3 "$here/steps.py" "$D" steps > out 2>&1 & t=$!
until grep -q "^> Open" out; do sleep 0.1; done; sleep 2.4; they to 1500,700 click type " and Friday"; wait $t
ok "the job was done around their turn"                                        'grep -q "the person used the computer" out && grep -q "film of this job" out || { cat out; false; }'
ok "nothing is saved unasked, and only this user can read what is in memory"   '[ -z "$(find ~ -name "*.mp4" -o -name "*.png" | head -1)" ] && [ "$(stat -c %a "$run/film")" = 600 ]'
/usr/bin/python3 - "$run/film" > turns <<'P'
import struct, sys
b = open(sys.argv[1], "rb").read(); at = b.index(b"\n") + 1; whose, seen = "agent", {"agent": 0, "theirs": 0}
while at + 9 <= len(b):
    kind, t, n = b[at:at + 1], *struct.unpack("<II", b[at + 1:at + 9]); d = b[at + 9:at + 9 + n]; at += 9 + n
    if kind == b"T": whose = d.decode()
    if kind in b"FP": seen[whose] = seen.get(whose, 0) + 1
print(seen["agent"], seen["theirs"])
P
ok "their own turn is not filmed"                                              'read -r a b < turns; [ "$a" -gt 10 ] && [ "$b" = 0 ] || { cat turns; false; }'
$D film --out sheet.png > sheet.out 2>&1; ok "a picture with a panel for each step" 'grep -q "^PICTURE sheet.png (2 steps)" sheet.out && [ -s sheet.png ] || { cat sheet.out; false; }'
if command -v tesseract >/dev/null; then
  words=$(tesseract sheet.png - --psm 11 2>/dev/null); has(){ grep -qi -- "$1" <<<"$words"; }
  ok "the job, the steps and what was written can be read"                     'has "Add a town" && has "Open the member" && has "Write the town" && has "Bandung" || { echo "$words"; false; }'
  ok "what the password box holds cannot"                                      '! has Tulip && ! has 99x || { echo "$words"; false; }'
  ok "nor what stands in a window the agent did not use"                       '! has Dentist && ! has Thursday && ! has 4711 || { echo "$words"; false; }'
else echo "SKIP  reading the picture (tesseract is not installed)"; fi
if command -v ffmpeg >/dev/null || command -v gst-launch-1.0 >/dev/null; then

  read -r w h x y < <(xwininfo -root -tree | grep '"glowhand-glow"' | grep -oE '[0-9]+x[0-9]+\+[0-9]+\+[0-9]+ ' | sed 's/[x+]/ /g' | awk '$2>150 && $1>200 && $1<1200 {print; exit}')
  they to $((x+w/2)),$((y+h-90)) wait 0.3 click; for _ in $(seq 100); do f=$(find ~ -name "Add a town*.mp4" ! -name "*.part.mp4" | head -1); [ -n "$f" ] && break; sleep 0.3; done
  ok "one click on the card at the end keeps the film, under the name of the job" '[ -n "$f" ] && [ "$(head -c 8 "$f" | tail -c 4)" = ftyp ] && [ $(stat -c %s "$f") -gt 20000 ] || { echo "card: $w $h $x $y"; find ~ -name "*.mp4"; false; }'
  size(){ ffprobe -v error -select_streams v -show_entries stream=width,height -of csv=p=0:s=x "$1"; }
  if command -v ffprobe >/dev/null; then
    ok "it is tall, for a phone"                                               '[ "$(size "$f")" = 1080x1440 ] || { size "$f"; false; }'
    if command -v tesseract >/dev/null; then
      ffmpeg -v error -i "$f" -vf fps=2 frame%03d.png; for p in frame*.png; do tesseract "$p" - --psm 11 2>/dev/null; done > film.txt
      ok "on it the steps and the work can be read"                            'grep -q "Write the town" film.txt && grep -q "Bandung and" film.txt || { sort film.txt | uniq -c | sort -rn | head -40; false; }'
      ok "and nothing of theirs"                                               '! grep -qiE "dentist|thursday|4711|tulip|99x" film.txt || { grep -iE "dentist|thursday|4711|tulip|99x" film.txt; false; }'
    fi
    $D film --wide --out wide.mp4 >/dev/null 2>&1; ok "or as wide as the screen, when asked" 'read -r w h < <(size wide.mp4 | tr x " "); [ "$w" -gt "$h" ] || { size wide.mp4; false; }'
  fi
fi
$D begin >/dev/null; sleep 0.5; $D end >/dev/null; $D film --out second.png > second 2>&1; ok "the next job takes its place" '! grep -q "2 steps" second || { cat second; false; }'
kill $p_member $p_mine 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

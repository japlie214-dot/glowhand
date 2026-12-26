#!/bin/bash
# What the person beside the agent can read on the screen: the job, the steps, what happens now, and why something stopped.
# tests/virtual.sh tests/signs.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
# everything that stands on the signs now, read off the screen as they do: `hand` itself leaves its signs out of its pictures
seen(){ /usr/bin/python3 - "$1" <<'P'
import sys, os; os.environ["GDK_SCALE"] = "1"
import gi; gi.require_version("Gdk", "3.0"); from gi.repository import Gdk
r = Gdk.get_default_root_window(); Gdk.pixbuf_get_from_window(r, 0, 0, r.get_width(), r.get_height()).savev(sys.argv[1], "png", [], [])
P
}
at(){ xwininfo -root -tree | grep '"glowhand-glow"' | grep -oE '[0-9]+x[0-9]+\+-?[0-9]+\+-?[0-9]+ ' ; }
has(){ local w; for w in "$@"; do grep -qi -- "$w" <<<"$words" || { echo "without: $w"; echo "$words" | head -20; return 1; }; done; }
/usr/bin/python3 "$here/desk.py" form 2>/dev/null & p=$!; F=$($D find --title form --timeout 30); $D move --id "$F" --x 200 --y 500 >/dev/null; $D wait --id "$F" >/dev/null
cat > steps <<X
{"description": "Open the form", "next": "Write the name", "command": "hand begin 'Put Rosa on the list'; hand focus --id $F"}
{"think": 1.5, "description": "Write the name", "next": "Save it", "command": "hand click --id $F --match Name; hand wait --id $F --text Nowhere --timeout 5; cat \$XDG_RUNTIME_DIR/glowhand/work"}
{"think": 0.2, "description": "Save it", "command": "hand click --id $F --match Nosuch; sleep 2; hand click --id $F --match Save"}
{"description": "Finish", "command": "sleep 1; hand end"}
X
/usr/bin/python3 "$here/steps.py" "$D" steps > out 2>&1 & t=$!
until grep -q "^> Open" out; do sleep 0.1; done; sleep 4.5; cp "$XDG_RUNTIME_DIR/glowhand/work" work1; cp "$XDG_RUNTIME_DIR/glowhand/doing" doing1; seen one.png; at > at1
until grep -q "^> Write" out; do sleep 0.1; done; sleep 1.6; cp "$XDG_RUNTIME_DIR/glowhand/why" why2; cp "$XDG_RUNTIME_DIR/glowhand/work" work2; at > at2
wait $t; out=$(cat out)
ok "the card tells the job, what is done, what is done now and what is next" 'grep -qx "job	Put Rosa on the list" work1 && grep -qx "done	Open the form" work1 && grep -qx "now	Write the name" work1 && grep -qx "next	Save it" work1 || { cat work1; false; }'
ok "the tag says what it waits for"                                          'grep -qi "waiting for “Nowhere”" doing1 || { cat doing1; false; }'
ok "a step that did not work is marked, the next one is on"                  'grep -qx "not	Write the name" work2 || grep -qx "done	Write the name" work2; grep -qx "now	Save it" work2 || { cat work2; false; }'
ok "why it stopped stands there in plain words"                              'grep -q "not here; looking again" why2 || { cat why2; false; }'
ok "card, tag and glow are on the screen while it works"                     '[ $(wc -l < at1) -ge 6 ] || { cat at1; false; }'
if command -v tesseract >/dev/null; then words=$(tesseract one.png - --psm 11 2>/dev/null)
  read -r w h x y < <(sed -E 's/[x+]/ /g' at1 | awk '$2 > 20 && $2 < 70 && $1 < 900 {print; exit}')   # the tag is small: looked at from nearer by
  words+=$(/usr/bin/python3 -c "from PIL import Image, ImageOps; i=Image.open('one.png').convert('L').crop(($x,$y,$x+$w,$y+$h)); ImageOps.invert(i).resize((3*$w,3*$h)).save('tag.png')" && tesseract tag.png - --psm 7 2>/dev/null); ok "all of that can be read off the screen" 'has "Put Rosa on the list" "Open the form" "Write the name" "Waiting for" "Esc twice"'
else echo "SKIP  reading the signs (tesseract is not installed)"; fi
$D begin >/dev/null; ok "a new job begins with an empty card"                '! grep -q Rosa "$XDG_RUNTIME_DIR/glowhand/work" 2>/dev/null'
$D end >/dev/null; kill $p
echo "$pass passed, $fail failed"; [ $fail = 0 ]

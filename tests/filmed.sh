#!/bin/bash
# The film of a job in the browser: no pages visited before, and nothing of a window that was in front until then. tests/virtual.sh tests/filmed.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
command -v tesseract >/dev/null && command -v ffmpeg >/dev/null && own_browser || { echo "SKIP  needs a browser, tesseract and ffmpeg"; echo "0 passed, 0 failed"; exit 0; }
# large enough to be read off the film
sed -i 's/"${args\[@\]}"$/--force-device-scale-factor=2.5 --start-maximized "${args[@]}"/' realbrowser; grep -q scale-factor realbrowser || { echo "the browser is not made larger"; exit 1; }
page(){ printf '<!doctype html><title>%s</title><body style="font:44px sans-serif;margin:60px"><h1>%s</h1><p>%s</p><p><label>Colour <input style="font-size:40px"></label></p>' "$2" "$2" "$3" > "$1.html"; }
page fever "Quince fever remedy" "Private one"; page fence "Walrus fence dispute" "Private two"; page fresh "Order of plants" "Marigold seedlings"; page final "Second shop" "Tangerine trees"
$D begin >/dev/null; for i in 1 2; do for n in fever fence; do $D browser "file://$PWD/$n.html" >/dev/null 2>&1; done; done
B=$($D find --title "Walrus" --timeout 45); $D wait --id "$B" >/dev/null; $D end >/dev/null; $D close --id "$B" >/dev/null 2>&1; for _ in $(seq 50); do $D find --title "Walrus" --timeout 1 >/dev/null 2>&1 || break; sleep 0.2; done; sleep 6
cat > theirs.py <<'P'
import gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk
w = Gtk.Window(title="diary of theirs"); l = Gtk.Label(); l.set_markup('<span size="40000">' + "\n".join(["Dentist Octopus Thursday"] * 9) + "</span>"); w.add(l); w.maximize(); w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()
P
/usr/bin/python3 theirs.py 2>/dev/null & p=$!; T=$($D find --title "diary of theirs" --timeout 30); $D wait --id "$T" >/dev/null
cat > steps <<X
{"description": "Open the shop", "next": "Open the second", "command": "hand begin 'Look at two shops'; hand browser file://$PWD/fresh.html; sleep 2.5"}
{"think": 0.5, "description": "Open the second", "command": "W=\$(hand find --title 'Order of plants'); hand key --id \$W --keys ctrl+l; hand type --id \$W --text 'file://$PWD/fi'; sleep 1; hand type --id \$W --text 'nal.html'; hand key --id \$W --keys enter; hand wait --id \$W --text Tangerine; hand click --id \$W --match Colour; sleep 2"}
{"think": 0.5, "description": "Finish", "command": "hand end"}
X
/usr/bin/python3 "$here/steps.py" "$D" steps > out 2>&1; $D film --out f.mp4 > made 2>&1; cat made | head -2
ffmpeg -v error -i f.mp4 -vf fps=5 q%04d.png; ls q*.png | OMP_THREAD_LIMIT=1 xargs -P 6 -I{} sh -c 'tesseract {} - --psm 11 2>/dev/null | sed "s/^/{} /"' > read.txt
# the address bar once more, larger and with more contrast: what a browser completes there stands on a coloured ground
ffmpeg -v error -i f.mp4 -vf "fps=5,crop=1080:100:0:50,scale=3240:-1:flags=lanczos,format=gray,eq=contrast=3" t%04d.png; ls t[0-9]*.png | OMP_THREAD_LIMIT=1 xargs -P 6 -I{} sh -c 'tesseract {} - --psm 11 2>/dev/null | sed "s/^/{} /"' >> read.txt
seen(){ grep -iE "$1" read.txt | sort -u | head -8; false; }
ok "both pages can be seen in it"                    'grep -q arigold read.txt && grep -q angerine read.txt || { cat out; false; }'
ok "no page visited before"                          '! grep -qiE "quince|fever|walrus|fence" read.txt || seen "quince|fever|walrus|fence"'
ok "nothing of the window that was in front before"  '! grep -qiE "dentist|octopus|thursday" read.txt || seen "dentist|octopus|thursday"'
kill $p 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

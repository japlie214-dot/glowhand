#!/bin/bash
# Shapes drawn on the live screen: round the right place, never in the agent's own pictures, clicked through, and gone when pressed. tests/virtual.sh tests/drawn.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
cat > theirs.py <<'P'
import gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk
def button(n): b = Gtk.Button(label=n); b.connect("clicked", lambda *_: print(n, flush=True)); return b
w = Gtk.Window(title="Letter", default_width=900, default_height=600); b = Gtk.Box(orientation=1, spacing=20, margin=40)
t = Gtk.Box(spacing=150); [t.add(button(n)) for n in ("New", "Export", "Share")]; b.add(t)
s = Gtk.ScrolledWindow(); i = Gtk.Box(orientation=1, spacing=8); [i.add(button("Part %d" % n)) for n in range(1, 40)]; s.add(i); b.pack_start(s, True, True, 0)
w.add(b); w.connect("destroy", Gtk.main_quit); w.show_all(); w.move(200, 150); Gtk.main()
P
cat > plain.py <<'P'
import tkinter as t
r = t.Tk(); r.title("Plain one"); r.geometry("500x300+1300+200"); t.Canvas(r, bg="white").pack(fill="both", expand=1); r.bind("<Button-1>", lambda e: print("canvas", flush=True)); r.mainloop()
P
# how many dots have the colour of the drawing, on the screen as the person sees it, in a part of it
cat > ink.py <<'P'
import gi, sys; gi.require_version("Gdk", "3.0"); from gi.repository import Gdk
x, y, w, h = map(int, sys.argv[1:5]); r = Gdk.get_default_root_window(); x, y = max(x, 0), max(y, 0); w, h = min(w, r.get_width() - x), min(h, r.get_height() - y)
p = Gdk.pixbuf_get_from_window(r, x, y, w, h); d, s, n = p.get_pixels(), p.get_rowstride(), p.get_n_channels()
print(sum(abs(d[j * s + i * n] - 236) < 12 and abs(d[j * s + i * n + 1] - 108) < 12 and abs(d[j * s + i * n + 2] - 16) < 14 for j in range(h) for i in range(w)))
P
ink(){ /usr/bin/python3 ink.py "$@" 2>/dev/null; }
all(){ ink 0 0 99999 99999; }
none(){ local i; for i in $(seq 25); do [ "$(all)" = 0 ] && return 0; sleep 0.2; done; echo "still $(all) dots"; return 1; }
some(){ local i; for i in $(seq 25); do [ "$(all)" -gt 150 ] && return 0; sleep 0.2; done; echo "nothing drawn"; return 1; }
# x y of a control, as the person would point at it
at(){ $D tree --id "$W" --compact --match "$1" | grep -oE '[0-9]+,[0-9]+' | head -1; }
round(){ local p x y; p=$(at "$1"); x=${p%,*} y=${p#*,}; ink $((x-90)) $((y-50)) 180 100; }
/usr/bin/python3 theirs.py > pressed 2>/dev/null & p1=$!; /usr/bin/python3 plain.py > canvas 2>/dev/null & p2=$!
W=$($D find --title "Letter" --timeout 30); T=$($D find --title "Plain one" --timeout 30); $D wait --id "$W" >/dev/null; $D wait --id "$T" >/dev/null

$D draw --id "$W" --mark "Export=First press this" --mark "Share=Then this" > out 2>&1; some; sleep 0.6
ok "it says what is drawn"                          'grep -q "^DRAWN 1 circle \"First press this\", 2 circle \"Then this\"" out || { cat out; false; }'
ok "round each control named, and no other"         '[ "$(round Export)" -gt 150 ] && [ "$(round Share)" -gt 150 ] && [ "$(all)" -gt 400 ]'
$D shot --id "$W" --out own.png >/dev/null 2>&1; $D shot --out whole.png >/dev/null 2>&1
ok "not in the pictures the agent takes"            '/usr/bin/python3 -c "
import gi; gi.require_version(\"GdkPixbuf\", \"2.0\"); from gi.repository import GdkPixbuf
for f in (\"own.png\", \"whole.png\"):
    p = GdkPixbuf.Pixbuf.new_from_file(f); d, s, n = p.get_pixels(), p.get_rowstride(), p.get_n_channels()
    assert not any(d[y*s+x*n] > 224 and 90 < d[y*s+x*n+1] < 125 and d[y*s+x*n+2] < 40 for y in range(p.get_height()) for x in range(p.get_width())), f"'
ok "nor among the windows"                          '! $D windows | grep -qi glowhand'
$D move --id "$W" --x 420 --y 330 >/dev/null 2>&1; sleep 1
ok "it goes along when the window is moved"         '[ "$(round Export)" -gt 150 ] && [ "$(round Share)" -gt 150 ]'
$D click --id "$W" --match Export >/dev/null 2>&1; sleep 0.5
ok "a press goes through it to the button"          'grep -qx Export pressed'
ok "and takes that one away, not the other"         '[ "$(round Export)" -lt 60 ] && [ "$(round Share)" -gt 150 ] || { echo "$(round Export) $(round Share)"; false; }'
$D draw --clear > out; ok "cleared when asked"      'grep -q ^CLEARED out && none'

$D draw --id "$W" --mark "New=One" --mark "Share=Two" --wait --timeout 40 > waited 2>&1 & k=$!; some
$D click --id "$W" --match Share >/dev/null 2>&1; sleep 0.7; ok "it waits until all are pressed"  'kill -0 $k'
$D click --id "$W" --match New >/dev/null 2>&1; wait $k; ok "and says that they are"  'grep -q "^DONE the person pressed all 2" waited || { cat waited; false; }'
none
$D draw --id "$W" --mark "New=One" --mark "Share=Two" --wait --timeout 40 > waited 2>&1 & k=$!; some
$D click --id "$W" --match New >/dev/null 2>&1; sleep 0.3; $D key --id "$W" --keys escape >/dev/null 2>&1; wait $k
ok "Esc takes all away, and it says what was left"  'none && grep -q "^NOT_DONE 1 of 2 pressed, not: 2 \"Two\"" waited && grep -q "pressed Esc" waited || { cat waited; false; }'
$D draw --id "$W" --mark "New=One" --wait --timeout 3 > waited 2>&1
ok "it goes by itself when the time is over"        'none && grep -q "^NOT_DONE 0 of 1" waited && grep -q "time was over" waited || { cat waited; false; }'

$D draw --id "$W" --mark "Part 3=This part" >/dev/null 2>&1; some; sleep 0.6; before=$(at "Part 3"); $D scroll --id "$W" --match "Part 1" --amount 1 >/dev/null 2>&1; c=$(at "Part 5"); $D hover --id "$W" --x "${c%,*}" --y "${c#*,}" >/dev/null 2>&1
$D scroll --id "$W" --x "${c%,*}" --y "${c#*,}" --amount -1 >/dev/null 2>&1; sleep 1.8; now=$(at "Part 3 " ); now=${now:-$(at "Part 3")}
ok "it follows what it is round when that scrolls"  '[ "$before" != "$now" ] && [ "$(round "Part 3")" -gt 150 ] || { echo "$before $now $(round "Part 3")"; false; }'
$D scroll --id "$W" --x "${c%,*}" --y "${c#*,}" --amount -15 >/dev/null 2>&1
ok "and is not there while that is out of sight"    'none'
$D draw --clear >/dev/null

# the wheel again, looked at at once: while the page rolls, nothing may point at the wrong place
$D scroll --id "$W" --x "${c%,*}" --y "${c#*,}" --amount 30 >/dev/null 2>&1; sleep 1; $D draw --id "$W" --mark "Part 3=This part" >/dev/null 2>&1; some; sleep 0.6; p=$(at "Part 3"); x=${p%,*} y=${p#*,}
/usr/bin/python3 "$here/theirs.py" to "$x,$y" >/dev/null 2>&1; xdotool click 5 2>/dev/null || $D scroll --id "$W" --x "$x" --y "$y" --amount -1 >/dev/null 2>&1; sleep 0.12
ok "nothing points at the old place meanwhile"      '[ "$(ink $((x-90)) $((y-20)) 60 40)" -lt 20 ] || { ink $((x-90)) $((y-20)) 60 40; false; }'
$D draw --clear >/dev/null; none

g=$($D windows | awk -F'\t' -v t="$T" '$1==t{print $2}'); gx=$(echo "$g" | grep -oE '^-?[0-9]+'); gy=$(echo "$g" | sed -E 's/^-?[0-9]+,(-?[0-9]+).*/\1/')
$D draw --mark "$((gx+200)),$((gy+150))=Here" > out 2>&1; some
ok "a point in an app that names nothing: an arrow" 'grep -q "^DRAWN 1 arrow \"Here\"" out || { cat out; false; }'
$D focus --id "$W" >/dev/null 2>&1; $D move --id "$W" --x $((gx-50)) --y $((gy-50)) >/dev/null 2>&1
ok "not on a window that lies over it"              'none'
$D focus --id "$T" >/dev/null 2>&1; ok "and there again when it is in front"  'some'
$D click --id "$T" --x $((gx+200)) --y $((gy+150)) >/dev/null 2>&1; ok "pressed there, it goes as well"  'none && grep -q canvas canvas'
$D draw --id "$T" --mark "$((gx+200)),$((gy+150))=Here" --wait > waited 2>&1 & k=$!; some; kill $p2; wait $k
ok "it goes with its window"                        'none && grep -q "^NOT_DONE.*0 of 1" waited || { cat waited; false; }'

ok "a name that is not there: nothing is drawn"     '! $D draw --id "$W" --mark "Exprot=x" > out 2>&1 && grep -q CONTROL_NOT_FOUND out && grep -q "nothing was drawn" out && [ "$(all)" = 0 ]'
ok "a wrong shape is refused"                       '! $D draw --id "$W" --mark "New=x" --shape star > out 2>&1 && grep -q BAD_SHAPE out'
$D minimize --id "$W" >/dev/null 2>&1; sleep 0.5
ok "a window that is not in sight is said"          '! $D draw --id "$W" --mark "New=x" > out 2>&1 && grep -qE "WINDOW_HIDDEN|CONTROL_NOT_FOUND" out || { cat out; false; }'
sleep 0.5; ok "no program is left behind"           '[ -z "$(mine "hand.* __draw")" ]'
kill $p1 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

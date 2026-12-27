#!/bin/bash
# The window of a password manager is black in every picture; other windows are not, whatever their title says. tests/virtual.sh tests/vault.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
cat > pots.py <<'P'
import gi, sys; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, GLib
title, name, x, y, colour = sys.argv[1:6]; GLib.set_prgname(name)
w = Gtk.Window(title=title, default_width=500, default_height=360); w.set_wmclass(name, name)
c = Gtk.CssProvider(); c.load_from_data(("window, label { background: %s; }" % colour).encode()); l = Gtk.Label(label="Bank of the river"); [z.get_style_context().add_provider(c, 900) for z in (w, l)]
w.add(l); w.connect("destroy", Gtk.main_quit); w.show_all(); w.move(int(x), int(y)); Gtk.main()
P
# how much of a picture, in hundredths, has this colour; the middle of these windows is 500x360
cat > share.py <<'P'
import gi, sys; gi.require_version("GdkPixbuf", "2.0"); from gi.repository import GdkPixbuf
p = GdkPixbuf.Pixbuf.new_from_file(sys.argv[1]); d, s, n = p.get_pixels(), p.get_rowstride(), p.get_n_channels(); c = tuple(map(int, sys.argv[2].split(",")))
print(sum(all(abs(d[y*s+x*n+i] - c[i]) < 9 for i in range(3)) for y in range(p.get_height()) for x in range(p.get_width())))
P
dots(){ /usr/bin/python3 share.py "$1" "$2" 2>/dev/null; }
/usr/bin/python3 pots.py "Letters - KeePassXC" keepassxc 100 100 "#c81e78" 2>/dev/null & p1=$!
/usr/bin/python3 pots.py "Reset your password" pagelike 800 100 "#1e78c8" 2>/dev/null & p2=$!
V=$($D find --title "Letters - KeePassXC" --timeout 30); N=$($D find --title "Reset your password" --timeout 30); $D wait --id "$V" >/dev/null; $D wait --id "$N" >/dev/null
$D shot --out all.png --max-width 9999 > out 2>&1
ok "nothing of it in a picture of the screen"        '[ "$(dots all.png 200,30,120)" = 0 ]'
ok "and it is said"                                  'grep -q "^NOTE a password manager.s window is black" out || { cat out; false; }'
ok "a page that has the word in its title is seen"   '[ "$(dots all.png 30,120,200)" -gt 100000 ]'
$D shot --id "$V" --out own.png --max-width 9999 > out 2>&1; ok "not when it is asked for by itself either"  '[ "$(dots own.png 200,30,120)" = 0 ] && grep -q "is black" out'
ok "nor are its words read off the screen"           '! $D text --id "$V" 2>/dev/null | grep -qi river'
$D look --id "$V" > out 2>&1; ok "by no other way"   '! grep -qi river out || { cat out; false; }'
$D shot --id "$N" --out page.png --max-width 9999 > out 2>&1; ok "a picture of the other window has no note"  '! grep -q "is black" out'
# half under the other window: that one stays whole
$D move --id "$N" --x 300 --y 160 >/dev/null 2>&1; $D focus --id "$N" >/dev/null 2>&1; sleep 0.6; $D shot --out half.png --max-width 9999 > out 2>&1
ok "a window that lies over it stays whole"          '[ "$(dots half.png 30,120,200)" -gt 100000 ] && [ "$(dots half.png 200,30,120)" = 0 ] || { dots half.png 30,120,200; dots half.png 200,30,120; false; }'
kill $p1 $p2 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

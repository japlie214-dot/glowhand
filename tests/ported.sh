#!/bin/bash
# End-to-end tests of what came from the older projects, ClaudeLinus and conux: reading text off the screen, finding
# the session, apps by name, window states, and the checks around input. Only for a private screen.
. "$(dirname "$(readlink -f "$0")")/lib.sh"

$D begin >/dev/null
$D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null; W=$(win hand-test)
[ -n "$W" ] || { echo "test window did not open"; exit 1; }
$D move --id "$W" --x 100 --y 150 --width 1000 --height 1000 >/dev/null

if command -v tesseract >/dev/null; then
  ok "text is read off the screen"          'out=$($D text --id "$W"); [[ $out == *\"Ping\"* && ${out,,} == *city* && $out == *idle* ]]'
  ok "it gives a point that can be clicked" 'read -r x y <<<"$($D text --id "$W" --match Load | sed -E "s/^\"[^\"]*\" ([0-9]+),([0-9]+) .*/\1 \2/;q")"; $D click --id "$W" --x "$x" --y "$y" >/dev/null; [[ $($D wait --id "$W" --text "all finished" --timeout 4) == APPEARED* ]]'
  ok "a region reads only that"             'out=$($D text --region 100,180,1000,40); [[ $out == *Ping* && ${out,,} != *city* ]]'
  ok "text that is not there is said so"    '[[ $($D text --id "$W" --match zebra) == NO_MATCH* ]]'
  for theme in Adwaita Adwaita:dark; do
    $D launch -- env GTK_THEME=$theme /usr/bin/python3 "$A" hand-theme theme.log >/dev/null; T=$(win hand-theme)
    ok "every label is read in $theme"      'out=$($D text --id "$T"); miss=0; for w in Ping Disabled Tools fixed Load idle; do [[ $out == *\"$w\"* ]] || miss=1; done; [ $miss = 0 ] && [[ ${out,,} == *city* ]]'
    $D close --id "$T" >/dev/null; sleep 0.5
  done
  if tesseract --list-langs 2>/dev/null | grep -qx rus; then
    /usr/bin/python3 -c 'import gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk; w=Gtk.Window(title="hand-rus"); w.add(Gtk.Label(label="Настройки клавиатуры и сохранить отчёт")); w.set_default_size(500,120); w.show_all(); w.connect("destroy",Gtk.main_quit); Gtk.main()' & R=$(win hand-rus)
    ok "another language is read with --lang"  'out=$($D text --id "$R" --lang eng+rus); [[ $out == *Настройки* && $out == *отчёт* ]]'
    $D close --id "$R" >/dev/null
  else echo "SKIP  reading Russian (tesseract-ocr-rus is not installed)"; fi
  ok "a missing language is explained"      '[[ $($D text --id "$W" --lang xyz 2>&1) == *TEXT_NOT_READ*tesseract-ocr-LANG* ]]'
else echo "SKIP  tesseract is not installed"; fi
ok "without tesseract it says what to install" '[[ $(PATH=$tmp "$(dirname "$D")/hand-x86_64" text --id "$W" 2>&1) == *NO_TESSERACT*"apt install tesseract-ocr"* ]]'

ok "a window is found by its app"           '[[ $($D focus --title app.py) == FOCUS_OK* ]]'
$D maximize --id "$W" >/dev/null; big=$(xdotool getwindowgeometry --shell "$W" | grep WIDTH); $D unmaximize --id "$W" >/dev/null
ok "a maximize can be undone"               '[[ $big != WIDTH=1000 && $(xprop -id "$W" _NET_WM_STATE) != *MAXIMIZED* ]]'
ok "full screen, and back"                  '[[ $($D fullscreen --id "$W") == "FULLSCREEN 0,0 2880x1800"* && $($D fullscreen --id "$W" --off) == FULLSCREEN_OFF* && $(xprop -id "$W" _NET_WM_STATE) != *FULLSCREEN* ]]'
$D move --id "$W" --x 100 --y 150 --width 1000 --height 1000 >/dev/null

$D click --id "$W" --match Ping --button 8 >/dev/null; sleep 0.2
ok "the back button is the back button"     'grep -qx "button 8" main.log'
ok "a button that is not one is refused"    '[[ $($D click --id "$W" --match Ping --button 5 2>&1) == *BAD_BUTTON* ]]'
$D set --id "$W" --match Field --value "$(printf 'x%.0s' $(seq 80))" >/dev/null
ok "a long value is shown as cut"           '[[ $($D tree --id "$W" --compact --match Field) == *"x…\""* ]]'
$D set --id "$W" --match Field --value "" >/dev/null; $D click --id "$W" --match Field >/dev/null
$D type --id "$W" --text "$(printf 'y%.0s' $(seq 150))" > typed 2>&1 & p=$!; sleep 1; xdotool keydown shift; wait $p; xdotool keyup shift
ok "typing stops when a key is held midway" 'grep -q KEYBOARD_CHANGED_MIDSEND typed && grep -q "had already been sent" typed'
ok "an ordinary shortcut has no note"       '[[ $($D key --id "$W" --keys ctrl+j) != *NOTE* ]]'
$D hover --id "$W" --match Ping >/dev/null; read -r x y <<<"$(xdotool getmouselocation | sed -E 's/x:([0-9]+) y:([0-9]+).*/\1 \2/')"
blue(){ /usr/bin/python3 -c 'import sys,gi; gi.require_version("GdkPixbuf","2.0"); from gi.repository import GdkPixbuf as G; p=G.Pixbuf.new_from_file(sys.argv[1]); i=20*p.get_rowstride()+20*p.get_n_channels(); sys.exit(tuple(p.get_pixels()[i:i+3])!=(59,158,255))' "$1"; }
$D shot --region $((x-20)),$((y-20)),40,40 --pointer --out dot.png >/dev/null; $D shot --region $((x-20)),$((y-20)),40,40 --out nodot.png >/dev/null
ok "the pointer is in the picture on request" 'blue dot.png && ! blue nodot.png'
$D move --id "$W" --x -300 --y 150 --width 1000 --height 1000 >/dev/null; n=$(grep -c ^button main.log)
ok "a pointer that did not get there presses nothing" '[[ $($D click --id "$W" --x -100 --y 200 2>&1) == *POINTER_MOVED*"nothing was pressed"* ]] && [ $(grep -c ^button main.log) = $n ]'
$D move --id "$W" --x 100 --y 150 --width 1000 --height 1000 >/dev/null

# the menu
mkdir -p "$tmp/data/applications"; export XDG_DATA_HOME=$tmp/data
entry(){ printf '[Desktop Entry]\nType=Application\nName=%s\nExec=/usr/bin/python3 "%s" %s %s.log %%U\n' "$2" "$A" "$3" "$3" > "$tmp/data/applications/$1.desktop"; }
entry org.hand.Sketch "Hand Sketch" hand-sketch; entry org.hand.One "Hand Pad one" hand-one; entry org.hand.Two "Hand Pad two" hand-two
ok "the menu's apps are listed"             '[[ $($D apps --match "hand sketch") == "Hand Sketch"*org.hand.Sketch* ]]'
ok "an app opens by its menu name"          '[[ $($D launch -- "hand sketch") == *LAUNCHED*hand-sketch* ]]'
ok "a name that fits two is not guessed"    '[[ $($D launch -- "hand pad" 2>&1) == *AMBIGUOUS_APP*org.hand.One*org.hand.Two* ]]'
K=$(win hand-sketch)
xprop -root -f _NET_NUMBER_OF_DESKTOPS 32c -set _NET_NUMBER_OF_DESKTOPS 2; xdotool set_num_desktops 2 2>/dev/null; sleep 0.3; xdotool set_desktop_for_window "$K" 1 2>/dev/null; sleep 0.3
ok "a window elsewhere says which workspace" '$D windows | grep hand-sketch | grep -q "workspace 2" && ! $D windows | grep hand-test | grep -q workspace'
xdotool set_desktop_for_window "$K" 0; sleep 0.3
ok "a shortcut the desktop keeps is noted"  '[[ $($D key --id "$K" --keys alt+f4) == *"NOTE alt+f4 is a shortcut of the desktop"* ]]'

# started with nothing but a home and a PATH. The session's runtime folder keeps it from finding the real screen
cp /bin/bash xfce4-session; ./xfce4-session -c "read -t 60 <> <(:)" & s=$!; sleep 0.2
bare(){ env -i HOME="$HOME" PATH="$PATH" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" "$@"; }
ok "the session is found without DISPLAY"   '[[ $(bare "$D" windows) == *hand-test* && $(bare "$D" doctor) == *"on $DISPLAY, taken from the running Xfce session"* ]]'
kill $s; wait $s 2>/dev/null
ok "and is not made up where there is none" '[[ $(bare "$D" windows 2>&1) == *NO_DISPLAY* ]]'
ok "MCP says which tool only reads"         '[[ $(echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}" | $D mcp) == *\"name\":\"help\",\"annotations\":*\"readOnlyHint\":true* ]]'
$D launch -- /usr/bin/python3 "$here/odd.py" "$tmp/menu.log" >/dev/null; O=$(win "Odd box")
for _ in 1 2 3; do $D click --id "$O" --match View --role menu >/dev/null; $D hover --id "$O" --match Style --role menu >/dev/null; $D click --id "$O" --match Plain >/dev/null; sleep 0.2; done
p=$(mine odd.py | head -1); $D click --id "$W" --match Tools >/dev/null; read -r x y < <($D tree --id "$W" --compact | sed -n 's/^item "Export report" \([0-9]*\),\([0-9]*\).*/\1 \2/p'); $D key --id "$W" --keys esc >/dev/null
$D click --id "$W" --match Tools >/dev/null; $D click --id "$W" --x "$x" --y "$y" >/dev/null; sleep 0.3
ok "a menu item chosen at once still counts" '[ $(grep -c "style Plain" menu.log) = 3 ] && ! $D windows | grep -q "(popup) hand-test"'
$D close --id "$O" >/dev/null
$D close --id "$W" >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

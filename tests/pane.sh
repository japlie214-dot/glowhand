#!/bin/bash
# The pane of Right Hand: where it opens, how it makes way for glowhand's own hands, what can be read and copied in it.
# tests/virtual.sh tests/pane.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
mkdir -p "$HOME/.local/bin"; ln -s "$here/fake_claude.py" "$HOME/.local/bin/claude"; log=$HOME/fake.log; conf=$HOME/.config/glowhand/righthand.json; export HAND_REST=1
kick(){ "$D" righthand "$@"; }
# on a busy computer it needs longer to go, and one that is started meanwhile only calls the old one
quit(){ kill "$side"; for _ in $(seq 100); do kill -0 "$side" 2>/dev/null || return 0; sleep 0.1; done; echo "Right Hand $side does not end"; }
they(){ /usr/bin/python3 "$here/theirs.py" "$@"; }
at(){ $D tree --id "$1" --compact --match "$2" 2>/dev/null | grep -oE '" [0-9]+,[0-9]+' | tail -1 | tr -d '" '; }
until_(){ for _ in $(seq "${T:-30}"); do eval "$1" && return 0; sleep 0.2; done; return 1; }
says(){ for _ in $(seq 30); do $D tree --id "$W" --full 2>/dev/null | tr '\n' ' ' | grep -qF -- "$1" && return 0; sleep 0.2; done; echo "without: $1"; $D tree --id "$W" | tail -14; return 1; }
say(){ $D click --id "$W" --match "Message to Right Hand" >/dev/null; $D type --id "$W" --text "$1" >/dev/null; $D key --id "$W" --keys enter >/dev/null; }
item(){ $D gone 2>/dev/null; gdbus call --session --dest org.glowhand.RightHand --object-path /StatusNotifierItem --method "$1" "${@:2}" >/dev/null; }
visible(){ $D windows | grep -q "	Right Hand	"; }
starts(){ grep -c ^START "$log"; }
popups(){ $D windows | awk -F'\t' '/\(popup\)/{print $1}'; }
seen(){ at "$1" "$2"; }
menu(){ # the person goes through the menu: its item, and what is in that
  local p m i; $D end >/dev/null; sleep 1; they to "$(at "$W" Menu)" click; sleep 0.7
  for i in "$@"; do p=; for _ in 1 2 3; do for m in $(popups); do p=$(seen "$m" "$i"); [ -n "$p" ] && break 2; done; sleep 0.4; done; [ -n "$p" ] || { echo "no $i in the menu"; return 1; }; 
    # what has more behind it opens when the pointer rests on it
    if [ "$i" = "${@: -1}" ]; then they to "$p" click; else they to "$p" nudge 1; fi; sleep 0.8; done; $D begin >/dev/null; }
side=$(kick 2>side.err | grep -oE "process [0-9]+" | cut -d" " -f2); W=$($D find --title "Right Hand" --timeout 30)
[ -n "$W" ] || { cat side.err; ok "the pane opens" false; echo "$pass passed, $fail failed"; exit 1; }
ok "its icon is in the notification area"        'until_ "gdbus call --session --dest org.kde.StatusNotifierWatcher --object-path /StatusNotifierWatcher --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems | grep -q StatusNotifierItem"'
toggle(){ item org.kde.StatusNotifierItem.Activate 1500 10; sleep 0.8; W=$($D find --title "Right Hand" --timeout 5 2>/dev/null); }
place(){ $D windows | awk -F'\t' '$3=="Right Hand"{print $2}'; }
visible || toggle; toggle; toggle; one=$(place); toggle; toggle; ok "not moved, it opens beside its icon each time"  '[ -n "$one" ] && [ "$(place)" = "$one" ] && ! grep -q "\"place\"" "$conf" || { echo "$one / $(place)"; cat "$conf"; false; }'
$D end >/dev/null; x=${one%%,*}; y=${one#*,}; y=${y%% *}; they to $((x+150)),$((y+20)) down to $((x-350)),$((y+220)) up; sleep 0.5; two=$(place); toggle; toggle
ok "dragged elsewhere, it opens there again"     '[ "$two" != "$one" ] && [ "$(place)" = "$two" ] || { echo "$one / $two / $(place)"; false; }'
menu "What was done on my screen"; ok "nor does the menu move it, and the list says what it is"  'says "jobs that agents did on your screen" && [ "$(place)" = "$two" ] || { echo "$two / $(place)"; false; }'
# its edges, though it has no frame
$D end >/dev/null; x=${two%%,*}; y=${two#*,}; y=${y%% *}; they to $((x+2)),$((y+300)) down to $((x-98)),$((y+300)) up; sleep 0.5; two=$(place); toggle; toggle
ok "made wider by its edge, it stays so"         '[[ $two == *" 5"[12]"0x"* || $two == *" 51"* || $two == *" 52"* ]] && [ "$(place)" = "$two" ] || { echo "$two / $(place)"; false; }'
# what stands in it
say "show me the table of birds"; ok "a table, words in italics and an address are read as such" 'says "House sparrow  ·  about 30 g" && says "This is simple." && ! $D tree --id "$W" --full | grep -q -e "---|"'
sleep 1; $D end >/dev/null; p=$($D tree --id "$W" --full | grep "about 30 g" | grep -oE "@[0-9]+,[0-9]+" | tr -d @); they to $((${p%,*}+14)),$((${p#*,}+18)) down to $((${p%,*}+90)),$((${p#*,}+18)) up; sleep 0.3
they chord ctrl+c; sleep 0.4
ok "words chosen in it are copied with ctrl+c"   'c=$(/usr/bin/python3 -c "
import gi; gi.require_version(\"Gtk\",\"3.0\"); from gi.repository import Gtk, Gdk
print(Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD).wait_for_text())" 2>/dev/null); [ ${#c} -gt 2 ] && [[ "Bird  ·  WeightHouse sparrow  ·  about 30 g" == *"$c"* ]] || { echo "copied: $c"; false; }'
# it lies over what glowhand has to click on
above(){ xprop -id "$W" _NET_WM_STATE | grep -q ABOVE; }
/usr/bin/python3 -c '
import gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk
w=Gtk.Window(title="under it"); b=Gtk.Button(label="Everywhere"); w.add(b); b.connect("clicked", lambda _: open("pressed","a").write("x")); w.maximize(); w.show_all(); Gtk.main()' 2>/dev/null & under=$!
U=$($D find --title "under it" --timeout 20); $D wait --id "$U" >/dev/null; visible || toggle; toggle; toggle; g=$(place); x=${g%%,*}; y=${g#*,}; y=${y%% *}; above; was=$?
$D begin "Press what lies under the pane" >/dev/null; out=$($D click --id "$U" --x $((x+200)) --y $((y+250)) 2>&1)
ok "it makes way for a click on what is under it"  '[ $was = 0 ] && [ -s pressed ] && ! above || { echo "$was $out"; false; }'
$D end >/dev/null; item org.kde.StatusNotifierItem.Activate 1500 10; sleep 0.8
ok "a click on its icon brings it up, not away"  'visible && above'
$D begin "Press it again" >/dev/null; $D click --id "$U" --x $((x+200)) --y $((y+250)) >/dev/null 2>&1; above; gone=$?; $D page >/dev/null 2>&1
$D type --id "$W" --text "delete the old file" >/dev/null 2>&1 || { $D click --id "$W" --match "Message to Right Hand" >/dev/null; $D type --id "$W" --text "delete the old file" >/dev/null; }; $D key --id "$W" --keys enter >/dev/null
$D focus --id "$U" >/dev/null; ok "with a question it comes up by itself"           '[ $gone = 1 ] && until_ above && says "May I?"'
$D end >/dev/null; kill $under
quit; side=$(kick | grep -oE "process [0-9]+" | cut -d" " -f2); sleep 1
ok "also after a restart"                        '[ "$(place)" = "$two" ] || { echo "$two / $(place)"; false; }'
quit; sed -i -z 's/"place": \[[^]]*\]/"place": [9000, 9000, 420, 620]/' "$conf"; side=$(kick | grep -oE "process [0-9]+" | cut -d" " -f2); sleep 1; three=$(place); size=$(xdpyinfo | grep -oE '[0-9]+x[0-9]+ pixels' | cut -d' ' -f1)
ok "never out of sight, when a screen is gone"   'x=${three%%,*}; y=${three#*,}; y=${y%% *}; [ -n "$three" ] && [ $((x+420)) -le ${size%x*} ] && [ $((y+620)) -le ${size#*x} ] || { echo "$three"; false; }'
menu "Its instructions"; ok "its instructions open in an app to write in"  'E=$($D find --title righthand --timeout 20) && [ -n "$E" ] && says "counts from the next conversation" && ! ps --ppid "$side" -o stat= | grep -q Z'; $D close --id "$E" >/dev/null 2>&1; $D end >/dev/null
# an update puts another program in its place
toggle; visible && toggle; who(){ gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.GetConnectionUnixProcessID org.glowhand.RightHand 2>/dev/null | grep -oE "[0-9]+," | tr -d ,; }
copy=$HOME/.local/share/glowhand/hand; cp "$copy" new && echo >> new && mv new "$copy"; T=250 until_ '[ -n "$(who)" ] && [ "$(who)" != $side ]'
ok "after an update it begins anew by itself, unseen"  '[ -n "$(who)" ] && [ "$(who)" != $side ] && ! visible || { who; echo $side; false; }'
kill $(who)
echo "$pass passed, $fail failed"; [ $fail = 0 ]

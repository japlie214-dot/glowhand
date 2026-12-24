#!/bin/bash
# End-to-end tests against real programs, and of the viewer for the second screen.
# Only for a private screen, where the home folder is empty too: tests/virtual.sh tests/real.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
$D begin >/dev/null

# what an action did, said without a wait
$D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null; W=$(win hand-test)
$D move --id "$W" --x 100 --y 150 --width 1000 --height 1000 >/dev/null
ok "a click says what it changed"        '[[ $($D click --id "$W" --match Load) == *"CHANGED "[0-9]*,* ]]'
ok "a menu that opens is named"          '[[ $($D click --id "$W" --match Tools) == *"OPENED "[0-9]* ]]'
$D key --id "$W" --keys esc >/dev/null; sleep 1.6   # Load has finished by now
ok "a key that does nothing is noticed"  '[[ $($D key --id "$W" --keys shift) == *NO_CHANGE* ]]'
ok "a script that reads nothing is not slowed down" 'for i in 1 2 3; do s=$(date +%s%N); $D key --id "$W" --keys shift >/dev/null; t=$(( ($(date +%s%N)-s)/1000000 )); [ $t -lt 400 ] && break; done; [ $t -lt 400 ] || { echo "$t ms"; false; }'

# the viewer
ok "no second screen, nothing to view"   '[[ $($D screen view 2>&1) == *SCREEN_DOWN* ]]'
$D screen start 1280x800 >/dev/null; $D focus --id "$W" >/dev/null; active=$(xprop -root _NET_ACTIVE_WINDOW)
ok "the viewer opens"                    '[[ $($D screen view) == VIEWING* ]]'; V=$(win "Second screen (view only)"); sleep 0.5
ok "it leaves the focus where it was"    '[[ $(xprop -root _NET_ACTIVE_WINDOW) == "$active" ]]'
ok "a second one is not opened"          '[[ $($D screen view) == ALREADY_VIEWING* && $($D windows | grep -c "Second screen") = 1 ]]'
$D screen -- $D launch -- /usr/bin/python3 "$A" hand-red red.log --red >/dev/null
$D screen -- $D move --title hand-red --x 100 --y 100 --width 1000 --height 600 >/dev/null; sleep 0.6
$D shot --id "$V" --out seen.png >/dev/null
ok "it shows what is on the second screen" '/usr/bin/python3 -c "import gi; gi.require_version(\"GdkPixbuf\",\"2.0\"); from gi.repository import GdkPixbuf as G; p=G.Pixbuf.new_from_file(\"seen.png\"); d=p.get_pixels(); n=p.get_n_channels(); r=p.get_rowstride(); i=p.get_height()//3*r+p.get_width()//3*n; assert d[i]>240 and d[i+1]<15 and d[i+2]<15"'
ok "its title says what the agent does"  '$D windows | grep -q "Second screen (view only): move"'
v=$(mine __view | tail -1); $D screen stop >/dev/null; sleep 0.7
ok "it closes with the second screen"    '[ -n "$v" ] && [ ! -d /proc/$v ]'
$D close --id "$W" >/dev/null

# keys arriving while accessibility clients come and go used to crash GTK 3 programs
if command -v mousepad >/dev/null; then
  $D launch -- mousepad >/dev/null; M=$($D windows | awk -F'\t' '$3~/Mousepad/{print $1}'); p=$(xdotool getwindowpid "$M"); $D focus --id "$M" >/dev/null
  text=$(printf 'abcdefghij%.0s' $(seq 40))
  xdotool type --delay 12 "$text" & for _ in $(seq 12); do $D tree --id "$M" --compact >/dev/null 2>&1; done; wait $!; sleep 0.4
  ok "Mousepad survives being read while keys arrive" '[ -d /proc/$p ] && [[ $($D tree --id "$M" --max 400) == *"${text:0:60}"* ]]'
  kill "$p" 2>/dev/null
else echo "SKIP  Mousepad is not installed"; fi

# a real Chromium browser, with an empty profile and a port of its own
for b in helium chromium google-chrome brave-browser microsoft-edge vivaldi; do real=$(command -v $b) && break; done
if [ -n "$real" ]; then
  port=$(/usr/bin/python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
  # `hand browser` always asks for 9222, which the browser in daily use may have
  printf '#!/bin/bash\nargs=(); for a in "$@"; do [[ $a == --remote-debugging-port=* ]] && a=--remote-debugging-port=%s; args+=("$a"); done\nexec %s "${args[@]}"\n' "$port" "$real" > realbrowser; chmod +x realbrowser
  export GLOWHAND_BROWSER=$tmp/realbrowser
  echo '<title>One</title><h1>First page</h1><button>Press me</button>' > one.html; echo '<title>Two</title><h1>Other page</h1>' > two.html
  $D browser "file://$tmp/one.html" >/dev/null; for _ in $(seq 40); do $D page --port "$port" >/dev/null 2>&1 && break; sleep 0.25; done
  ok "a real browser's page is read on its screen" '[[ $($D page --port $port) == *"# First page"*"button \"Press me\""* ]]'
  ok "and not from the other screen"     '[[ $($D screen -- $D page --port $port 2>&1) == *BROWSER_ON_OTHER_SCREEN* ]]'
  ok "nor opened there at the same time" '[[ $($D screen -- env GLOWHAND_BROWSER=$GLOWHAND_BROWSER $D browser 2>&1) == *BROWSER_OPEN_ELSEWHERE* ]]'
  $D browser "file://$tmp/two.html" >/dev/null; sleep 1
  ok "a second call adds a tab to the open browser" '[[ $($D page --port $port) == *One*Two* || $($D page --port $port) == *Two*One* ]]'
  B=$($D windows | awk -F'\t' '$3~/One|Two/{print $1}' | head -1)
  ok "its buttons are readable"          '$D click --id "$B" --match One --role "page tab" >/dev/null 2>&1; sleep 0.5; $D tree --id "$B" --compact --max 300 | grep -q "Press me"'

  # typing into a tab in the background, while another window has the focus
  cat > form.html <<'H'
<title>Form</title><form onsubmit="event.preventDefault(); document.getElementById('out').textContent='submitted: '+this.q.value">
<label>Search <input name=q></label> <label>Notes <textarea></textarea></label> <label>Secret <input type=password></label>
<label>Fixed <input value=x readonly></label> <button>Go</button></form><p id=out>nothing yet</p>
<div contenteditable aria-placeholder="Write a note" style="min-height:3em;border:1px solid"><p>Old line</p></div>
<iframe style="position:absolute;top:-10000px;height:1px" srcdoc="<div contenteditable role=textbox aria-label='Hidden page text' style='width:600px'></div>"></iframe>
H
  $D browser "file://$tmp/form.html" >/dev/null; sleep 1
  F=$($D page --port $port | awk -F'\t' '$2=="Form"{print $1}')
  ok "with several tabs open, one must be named" '[[ $($D page --port $port --type x 2>&1) == *WHICH_TAB* ]]'
  $D launch -- /usr/bin/python3 "$A" hand-test bg.log >/dev/null; W=$(win hand-test); $D focus --id "$W" >/dev/null; sleep 0.3
  active=$(xprop -root _NET_ACTIVE_WINDOW); pointer=$(xdotool getmouselocation)
  ok "a field is typed into in the background" '[[ $($D page --port $port --tab "$F" --into search --type "héllo wörld") == *"FOCUSED input:text \"Search\""*"TYPED 11 characters"*verified* ]]'
  ok "enter submits its form"            '$D page --port $port --tab "$F" --keys enter >/dev/null; sleep 0.3; [[ $($D page --port $port --tab "$F") == *"submitted: héllo wörld"* ]]'
  ok "lines go into a text box"          '[[ $($D page --port $port --tab "$F" --into Notes --type "$(printf "one\ntwo")") == *verified* ]]'
  ok "chords work, and typing replaces the selection" '$D page --port $port --tab "$F" --into Search --keys "ctrl+a" >/dev/null; [[ $($D page --port $port --tab "$F" --type again) == *verified* && $($D page --port $port --tab "$F") == *"\"Search\" =\"again\""* ]]'
  ok "typing into a tab lights the glow"  'g=$XDG_RUNTIME_DIR/glowhand/until; before=$(stat -c %Y "$g"); sleep 1.1; $D page --port $port --tab "$F" --keys end >/dev/null; [ "$(stat -c %Y "$g")" != "$before" ]'
  ok "the focus and the pointer stay where they were" '[[ $(xprop -root _NET_ACTIVE_WINDOW) == "$active" && $(xdotool getmouselocation) == "$pointer" ]]'
  ok "an editor is found and read back"   '[[ $($D page --port $port --tab "$F" --into editor --keys "ctrl+end"; $D page --port $port --tab "$F" --type " and more ✓") == *"FOCUSED editable text \"Write a note\""*"TYPED 11 characters"*verified* ]]'
  ok "the editor shows it"               '[[ $($D page --port $port --tab "$F") == *"Old line and more ✓"* ]]'
  ok "two fields of one name are told apart" '[[ $($D page --port $port --tab "$F" --into e --type x 2>&1) == *SEVERAL_FIELDS*--nth* ]]'
  ok "a box in a frame off the screen is typed into, as in Google Docs" '[[ $($D page --port $port --tab "$F" --into "hidden page" --type "in the frame") == *"FOCUSED editable text \"Hidden page text\""*"TYPED 12 characters"*verified* ]]'
  ok "the password box is refused"         '[[ $($D page --port $port --tab "$F" --into secret --type x 2>&1) == *PASSWORD_FIELD* ]]'
  ok "so are letter keys there"          '[[ $($D page --port $port --tab "$F" --keys a 2>&1) == *PASSWORD_FIELD* ]]'
  ok "a read-only field is refused"      '[[ $($D page --port $port --tab "$F" --into fixed --type x 2>&1) == *READ_ONLY* ]]'
  ok "a wrong name lists the fields"     '[[ $($D page --port $port --tab "$F" --into nope --type x 2>&1) == *NO_SUCH_FIELD*"\"Search\", \"Notes\""* ]]'
  ok "a key a page cannot take is refused first" '[[ $($D page --port $port --tab "$F" --keys "ctrl+@" 2>&1) == *UNKNOWN_KEY*"nothing was sent"* ]]'
  ok "nor is a browser on the other screen typed into" '[[ $($D screen -- $D page --port $port --tab "$F" --type x 2>&1) == *BROWSER_ON_OTHER_SCREEN* ]]'
  $D close --id "$W" >/dev/null
  $D screen stop >/dev/null; kill $(mine "$HOME/.local/share/glowhand/browser") 2>/dev/null; sleep 1
else echo "SKIP  no Chromium-based browser is installed"; fi

echo "$pass passed, $fail failed"; [ $fail = 0 ]

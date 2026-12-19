#!/bin/bash
# End-to-end tests, part 2 of 2: covered and scrolled windows, dialogs, handles, direct typing, the MCP exec tool.
# Needs the same as run.sh. tests/virtual.sh runs both parts at once on private screens.
. "$(dirname "$(readlink -f "$0")")/lib.sh"

$D begin >/dev/null
$D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null; W=$(win hand-test)
[ -n "$W" ] || { echo "test window did not open"; exit 1; }
$D move --id "$W" --x 100 --y 150 --width 1200 --height 1450 >/dev/null

listed=$($D tree --id "$W" --compact)
num(){ echo "$listed" | grep -E "^$1 " | head -1 | sed 's/.*#//'; }
ok "compact tree numbers its controls"      '[[ $(num "btn \"Ping\"") =~ ^[0-9]+$ ]]'
ok "--direct click leaves the pointer"      'xdotool mousemove 5 900; out=$($D click --direct --id "$W" --index $(num "btn \"Ping\"")); sleep 0.3; [[ $out == *"pointer not moved"* ]] && grep -q clicked main.log && [[ $(xdotool getmouselocation) == "x:5 y:900 "* ]]'
ok "a wrong number is refused"              '[[ $($D press --id "$W" --index 999 2>&1) == *STALE_INDEX* ]]'
ok "a click uses the real pointer"          'xdotool mousemove 5 900; [[ $($D click --id "$W" --match Ping) == CLICKED\ [0-9]* && $(xdotool getmouselocation) != "x:5 y:900 "* ]]'
ok "set by number"                          '[[ $($D set --id "$W" --index $(num "input \"Field\"") --value numbered) == *matches* ]]'
view(){ echo "$listed" | awk '$1=="input" && $2=="\"\""{split($3,a,","); print a[1], a[2]; exit}'; }
read -r vx vy <<<"$(view)"; $D click --id "$W" --x "$vx" --y "$vy" >/dev/null
ok "typing goes straight into the field"    '[[ $($D type --direct --id "$W" --text "direct →") == *directly*verified* ]] && sleep 0.3 && [[ $(last) == *"direct →"* ]]'
ok "direct insert lands at the caret"       '$D key --id "$W" --keys home >/dev/null; $D type --direct --id "$W" --text "A " >/dev/null; sleep 0.3; [[ $(last) == *"A direct"* ]]'
ok "typing over a selection replaces it"    '$D key --id "$W" --keys ctrl+a >/dev/null; $D type --direct --id "$W" --text only >/dev/null; sleep 0.3; [[ $(last) == *"'"'"'only'"'"'"* ]]'
ok "extra key names are known"              '$D key --id "$W" --keys "kp_5 arrowleft cmd+a" >/dev/null'
ok "windows names the app"                  '$D windows | grep -qP "hand-test\t[^\t]+$"'
ok "doctor --json"                          '$D doctor --json | /usr/bin/python3 -c "import json,sys; sys.exit(not json.load(sys.stdin)[\"ok\"])"'
mcp(){ # mcp COMMAND [TIMEOUT]: one exec call, printing "isError=.. images=N" then the text
  /usr/bin/python3 -c 'import json,sys
a={"command":sys.argv[1]}
if len(sys.argv)>2: a["timeout"]=int(sys.argv[2])
print(json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"exec","arguments":a}}))' "$@" | $D mcp | /usr/bin/python3 -c 'import json,sys,base64
r=json.load(sys.stdin)["result"]; c=r["content"]
p=[x for x in c if x["type"]=="image"]; assert all(base64.b64decode(x["data"])[:4]==b"\x89PNG" for x in p)
print("isError=%s images=%d" % (r["isError"], len(p))); print(c[0]["text"])'; }
hello='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}'
list='{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
ok "MCP starts and offers exec and help"    'out=$(printf "%s\n" "$hello" "$list" | $D mcp); [[ $out == *2025-06-18* && $out == *\"name\":\"exec\"* && $out == *\"name\":\"help\"* ]]'
ok "help returns the operating guide"       '[[ $(echo "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"help\",\"arguments\":{\"topic\":\"operate\"}}}" | $D mcp) == *"Operate an Xfce desktop"* ]]'
ok "exec runs shell logic around drive"     '[[ $(mcp "for i in 1 2; do hand windows | grep -c hand-test; done | paste -sd+") == *"isError=False"*"1+1"* ]]'
ok "exec returns a screenshot as a picture" '[[ $(mcp "hand shot --id '"$W"'") == "isError=False images=1"* ]]'
ok "exec reports the exit code"             '[[ $(mcp "echo before; false") == "isError=True"*before*"Exit code 1"* ]]'
ok "exec keeps the working directory"       'out=$( { echo "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"exec\",\"arguments\":{\"command\":\"cd /usr/share\"}}}"; echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"exec\",\"arguments\":{\"command\":\"pwd\"}}}"; } | $D mcp); [[ $out == *\"/usr/share\"* ]]'
ok "exec stops a command that runs too long" 's=$(date +%s); out=$(mcp "sleep 30" 700); [[ $out == *"timed out"* ]] && [ $(($(date +%s)-s)) -lt 10 ]'
ok "exec is not held by a background child" 's=$(date +%s); mcp "sleep 20 & echo started" >/dev/null; [ $(($(date +%s)-s)) -lt 10 ]'

for c in cancel terminate kill eof pictures trap; do
  ok "MCP: $c" "timeout 40 /usr/bin/python3 $here/mcp_check.py $D $c"
done

crate=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../rust/Cargo.toml")
ok "plugin, crate and shipped binary agree on the version" '[[ -n $crate && $(echo "$hello" | $D mcp) == *\"version\":\"$crate\"* ]] && grep -q "\"version\": \"$crate\"" "$here/../.claude-plugin/plugin.json"'
ok "a screenshot leaves the glow out" '$D begin >/dev/null; sleep 0.5; $D shot --region 0,0,40,40 --out lit.png >/dev/null; /usr/bin/python3 "$here/no_blue.py" lit.png'
ok "an accessibility client stays connected" '$D tree --id "$W" >/dev/null; ! flock -n "$XDG_RUNTIME_DIR/glowhand/a11y.lock" true'
ok "wait says where the screen changed"    '$D click --id "$W" --match Load >/dev/null; [[ $($D wait --id "$W" --text "all finished" --timeout 8) == *"CHANGED "[0-9]*,*"shot --region "* ]]'
ok "a wait settles while the glow cools down" '$D end >/dev/null; [[ $($D wait --id "$W" --timeout 4) == SETTLED* ]]; r=$?; $D begin >/dev/null; [ $r = 0 ]'
ok "MCP warns when a password box could not be noticed" 'grep -q HAND_MCP <<<"$(mcp "env")"'

$D shot --region 0,0,400,300 --out plain.png >/dev/null
$D shot --region 0,0,400,300 --mark '50,100,200,80=Héllo 漢字' --mark '20,250=note' --out marked.png >/dev/null
ok "marks are drawn in red"                  '/usr/bin/python3 "$here/red.py" marked.png 150 180 && ! /usr/bin/python3 "$here/red.py" plain.png 150 180'
ok "a control can be marked by name"         '[[ $($D shot --id "$W" --mark "Ping=this one" --out m2.png) == SHOT* ]]'
ok "a bad mark is named"                     '[[ $($D shot --mark 1,2 2>&1) == *BAD_MARK* ]]'
/usr/bin/python3 "$here/fake_devtools.py" port & fake=$!; for _ in $(seq 30); do [ -s port ] && break; sleep 0.1; done
ok "a page is read over DevTools"            '[[ $($D page --port $(cat port)) == *"hello from the page"*"button \"Go\""* ]]'
ok "a long page is cut and says so"          '[[ $($D page --port $(cat port) --max 30) == *"cut at 30"* ]]'
ok "no DevTools port is explained"           '[[ $($D page --port 1 2>&1) == *NO_DEVTOOLS* ]]'
ok "a browser on another screen is not read" '[[ $($D screen -- $D page --port $(cat port) 2>&1) == *BROWSER_ON_OTHER_SCREEN* ]]'; $D screen stop >/dev/null
kill $fake
if command -v tmux >/dev/null; then
  export TMUX_TMPDIR=$tmp; unset TMUX
  tmux new-session -d -s t -x 80 -y 20 "bash --norc --noprofile"; sleep 0.5; P=$(tmux list-panes -t t -F '#{pane_id}')
  $D send --pane "$P" --text 'echo sent-$((40+2))' >/dev/null; $D send --pane "$P" --keys enter >/dev/null; sleep 0.5
  ok "tmux: text goes into a pane"           '[[ $($D panes --pane "$P") == *sent-42* && $($D panes) == *"$P"* ]]'
  $D send --pane "$P" --text 'read -s secret' >/dev/null; $D send --pane "$P" --keys enter >/dev/null; sleep 0.5
  ok "tmux: hidden input is refused"         '[[ $($D send --pane "$P" --text x 2>&1) == *PASSWORD_PROMPT* ]]'
  tmux kill-server
fi

printf 'PNGDATA%.0s' $(seq 100000) > pic.bin   # large enough to travel in pieces
xclip -selection clipboard -t image/png -i pic.bin >/dev/null 2>&1
$D paste --id "$W" --text borrowed >/dev/null
ok "paste puts a picture back on the clipboard" 'timeout 3 xclip -selection clipboard -t image/png -o | cmp -s - pic.bin'
echo old | xclip -selection clipboard -i >/dev/null 2>&1
$D paste --id "$W" --text during >/dev/null & p=$!
for _ in $(seq 200); do grep -q during main.log && break; sleep 0.02; done; echo newer | xclip -selection clipboard -i >/dev/null 2>&1; wait $p
ok "something copied during a paste is kept"  '[[ $(timeout 3 xclip -selection clipboard -o) == newer ]]'
$D key --id "$W" --keys ctrl+s >/dev/null
ok "the caption says what was done"           '[[ $(cat "$XDG_RUNTIME_DIR/glowhand/doing") == "press ctrl+s" ]]'
$D type --id "$W" --text TOPSECRET >/dev/null
ok "the caption never shows typed text"       '[[ $(cat "$XDG_RUNTIME_DIR/glowhand/doing") == "typing 9 characters" ]]'
ok "doctor marks what it did not try"         '[[ $($D doctor) == *"untested input"*"ok       screenshots"* ]]'

printf '#!/bin/sh\nprintf "%%s\\n" "$@" > %s/browser.args\nexec /usr/bin/python3 %s hand-browser browser.log\n' "$tmp" "$A" > fakebrowser; chmod +x fakebrowser
ok "a private screen starts"                 '[[ $($D screen start 1280x800) == SCREEN_UP* && $($D screen status) == UP* ]]'
ok "it is a different screen"                '[[ $($D screen -- bash -c "echo \$DISPLAY") != "$DISPLAY" && $($D screen -- $D windows) != *hand-test* ]]'
mkdir -p sys/applications; printf '[Desktop Entry]\nType=Application\nName=Fake\nExec=%s/fakebrowser %%U\n' "$tmp" > sys/applications/fakebrowser.desktop
export XDG_DATA_DIRS=$tmp/sys:/usr/share
said=$(GLOWHAND_BROWSER=$tmp/fakebrowser $D screen -- $D browser http://x/); entry=$HOME/.local/share/applications/fakebrowser.desktop
ok "the menu icon opens the same profile"    '[[ $said == *"port 9222"* ]] && grep -qx "Exec=$tmp/fakebrowser --user-data-dir=$HOME/.local/share/glowhand/browser --password-store=basic --remote-debugging-port=9222 --force-renderer-accessibility %U" "$entry"'
ok "its browser has the profile and port"    'grep -q -- "--user-data-dir=$HOME/.local/share/glowhand/browser" browser.args && grep -q -- --remote-debugging-port=9222 browser.args && grep -qx http://x/ browser.args'
ok "the app is on the private screen only"   '[[ $($D screen -- $D windows) == *hand-browser* && $($D windows) != *hand-browser* ]]'
ok "no glow or warning there"                's=$(date +%s%N); $D screen -- $D key --title hand-browser --keys tab >/dev/null && [ $(( ($(date +%s%N)-s)/1000000 )) -lt 1500 ] && [[ $($D screen -- xdotool search --name glowhand-glow) == "" ]]'
ok "it has the same home and settings"       '[[ $($D screen -- bash -c "echo \$HOME:\$XDG_CONFIG_HOME") == "$HOME:${XDG_CONFIG_HOME:-}" ]]'
$D screen stop >/dev/null
ok "it is the size of the first screen"      '[[ $($D screen -- $D doctor) == *"display $($D doctor | sed -n "s/.*display //p")"* ]]'
ok "unshare puts the menu back"              'GLOWHAND_BROWSER=$tmp/fakebrowser $D browser --unshare >/dev/null && [ ! -e "$entry" ]'
$D screen stop >/dev/null

# shortcuts, extra input, and recorded runs
ok "shortcuts lists an app's keys"          '[[ $($D shortcuts --id "$W") == *"ctrl+e"*"Export report"* ]]'
ok "click holds modifiers"                  '$D click --id "$W" --match Ping --mod ctrl+shift >/dev/null; sleep 0.3; grep -q "press ctrl=1 shift=1" main.log'
ok "modifiers are let go afterwards"        '$D click --id "$W" --match Ping >/dev/null; sleep 0.3; [[ $(grep ^press main.log | tail -1) == "press ctrl=0 shift=0" ]]'
ok "hover points without clicking"          'n=$(grep -c clicked main.log); $D hover --id "$W" --match Ping >/dev/null; sleep 0.2; [ $(grep -c clicked main.log) = $n ]'
ok "a region is shot at full size"          '$D shot --id "$W" --region 100,150,200,100 --out r.png >/dev/null && /usr/bin/python3 -c "import struct,sys; d=open(\"r.png\",\"rb\").read(24); sys.exit(struct.unpack(\">II\",d[16:24])!=(200,100))"'
ok "a key can be held"                      's=$(date +%s); $D key --id "$W" --keys shift --hold 1 >/dev/null && [ $(($(date +%s)-s)) -ge 1 ]'
cat > good.sh <<S
hand begin >/dev/null; hand click --id $W --match Ping >/dev/null; hand click --id $W --match Field >/dev/null; hand type --id $W --text SECRETWORD >/dev/null; hand end >/dev/null
S
cat > bad.sh <<S
set -e; hand click --id $W --match Ping >/dev/null; hand click --id $W --match "No Such Button"
S
runs=$HOME/.local/state/glowhand/runs
ok "--direct with --mod is refused"         '[[ $($D click --id "$W" --match Ping --direct --mod ctrl 2>&1) == *OPTIONS_CONFLICT* ]]'
ok "--double with --triple is refused"      '[[ $($D click --id "$W" --match Ping --double --triple 2>&1) == *OPTIONS_CONFLICT* ]]'
ok "a held shifted symbol is that symbol"   '$D click --id "$W" --match Field >/dev/null; $D set --id "$W" --match Field --value "" >/dev/null; $D key --id "$W" --keys "?" --hold 1 >/dev/null; sleep 0.3; [[ $(grep ^field main.log | tail -1) == "field ?"* && $(grep ^field main.log | tail -1) != */* ]]'
ok "an impossible hold time is refused"     '[[ $($D key --id "$W" --keys a --hold 999 2>&1) == *BAD_HOLD* ]]'
ok "a bad region is named as such"          '[[ $($D shot --region 10,10,0,0 2>&1) == *BAD_REGION* && $($D shot --region 5,5,2147483647,2147483647 --out big.png 2>&1) == SHOT* ]]'
ok "a region obeys --max-width"             '$D shot --region 0,0,900,600 --max-width 300 --out s.png >/dev/null && /usr/bin/python3 -c "import struct,sys; d=open(\"s.png\",\"rb\").read(24); sys.exit(struct.unpack(\">II\",d[16:24])!=(300,200))"'
ok "the check writes nothing to stdout"     '[[ $($D run --quiet --name t-noise --check "echo NOISE" -- true 2>/dev/null) == \{* ]]'
ok "a hanging check is cut off"             's=$(date +%s); out=$($D run --quiet --name t-hang --check "sleep 60" --check-timeout 1 -- true); [[ $out == *failed* ]] && [ $(($(date +%s)-s)) -lt 10 ]'
$D run --quiet --name t-stop -- bash -c 'sleep 33; true' >/dev/null 2>&1 & p=$!; sleep 1; kill $p; wait $p 2>/dev/null; sleep 0.5
ok "stopping a run stops its script"        '[ -z "$(mine "sleep 33")" ] && [[ $($D runs | grep t-stop) == *failed* ]]'
ok "a run with a passing check is done"     '[[ $($D run --quiet --name t-good --check "grep -q SECRETWORD main.log" -- bash good.sh) == *\"status\":\"done\"* ]]'
ok "no check means not verified"            '[[ $($D run --quiet --name t-good -- bash good.sh) == *"finished, not checked"* ]]'
ok "a failing check fails the run"          '$D run --quiet --name t-check --check false -- bash good.sh >/dev/null; [ $? = 1 ]'
ok "a failed step is recorded"              '[[ $($D run --quiet --name t-bad -- bash bad.sh 2>/dev/null) == *\"status\":\"failed\"*\"failed_steps\":1* ]]'
ok "typed text is not recorded"             '! grep -r SECRETWORD "$runs"'
ok "a failure keeps a private picture"      'p=$(ls $runs/*.png | head -1); [ -n "$p" ] && [ $(stat -c %a "$p") = 600 ]'
ok "the report tells the journey"           'f=$($D report --name t-bad --no-open | awk "{print \$2}"); grep -q "No Such Button" "$f" && grep -q "The journey" "$f" && grep -q "data:image/png" "$f"'
ok "runs are listed"                        '[[ $($D runs) == *t-bad*failed* ]]'

$D launch -- /usr/bin/python3 "$A" hand-red red.log --red >/dev/null; R=$(win hand-red)
$D move --id "$R" --x 200 --y 250 --width 600 --height 400 >/dev/null; xdotool windowactivate "$R"; wmctrl -i -r "$R" -b add,above 2>/dev/null
$D shot --id "$W" --out cov.png >/dev/null 2>&1
red(){ /usr/bin/python3 -c 'import sys,gi; gi.require_version("GdkPixbuf","2.0"); from gi.repository import GdkPixbuf as G; p=G.Pixbuf.new_from_file(sys.argv[1]); d=p.get_pixels(); n=p.get_n_channels(); r=p.get_rowstride(); print(sum(1 for y in range(0,p.get_height(),4) for x in range(0,p.get_width(),4) if d[y*r+x*n]>240 and d[y*r+x*n+1]<15 and d[y*r+x*n+2]<15))' "$1"; }
$D shot --id "$W" --out whole.png >/dev/null 2>&1; $D shot --id "$W" --region 105,400,400,120 --out part.png >/dev/null 2>&1
ok "a region of a covered window is that region" '/usr/bin/python3 -c "import gi; gi.require_version(\"GdkPixbuf\",\"2.0\"); from gi.repository import GdkPixbuf as G; a=G.Pixbuf.new_from_file(\"part.png\"); d=a.get_pixels(); n=a.get_n_channels(); assert sum(1 for i in range(0,len(d)-n,n*7) if d[i]>240 and d[i+1]<15 and d[i+2]<15) < 20 and (a.get_width(),a.get_height())==(400,120)"'
ok "covered window is shot without the cover" '[ -f cov.png ] && [ $(red cov.png) -lt 50 ]'
$D close --id "$R" >/dev/null

$D launch -- /usr/bin/python3 "$A" hand-tall tall.log --tall >/dev/null; T=$(win hand-tall)
$D move --id "$T" --x 100 --y 150 --width 700 --height 600 >/dev/null
ok "click scrolls a hidden row into view"    '$D click --id "$T" --match "Row 55" >/dev/null && sleep 0.3 && grep -q "row Row 55" tall.log'
ok "sideways scroll moves across"            '$D scroll --id "$T" --amount 8 --sideways >/dev/null; sleep 0.5; grep -q "^across [1-9]" tall.log'
tp=$(mine 'app.py hand-tall' | tail -1); kill -STOP $tp
ok "a paused app is reported, not waited on" '[[ $(timeout 30 $D tree --id "$T" 2>&1) == *APP_NOT_ANSWERING* ]]'
kill -CONT $tp; $D close --id "$T" >/dev/null

$D close --id "$W" >/dev/null
$D launch -- /usr/bin/python3 "$A" hand-modal modal.log --dialog >/dev/null; M=$(win hand-modal); X=$(win hand-modal-dialog)
ok "blocked window names its dialog"      '[[ $($D focus --id "$M" 2>&1) == *DIALOG_IN_FRONT* ]]'
ok "press behind a modal dialog is refused" '[[ $($D press --id "$M" --match Ping 2>&1) == *DIALOG_IN_FRONT* ]] && ! grep -q clicked modal.log'
ok "set behind a modal dialog is refused"   '[[ $($D set --id "$M" --match Field --value x 2>&1) == *DIALOG_IN_FRONT* ]]'
ok "dialog controls are readable"         '$D tree --id "$X" --compact | grep -q "Later"'
$D close --id "$X" >/dev/null; $D close --id "$M" >/dev/null

P=$($D windows | awk -F'\t' '$3=="xfce4-panel"{print $1}' | head -1)
ok "taskbar can be targeted"              '[ -n "$P" ] && $D tree --id "$P" --compact | grep -qE "^(btn|toggle)"'

if command -v gnome-calculator >/dev/null && [ -z "$(mine gnome-calculator)" ]; then
  $D launch -- gnome-calculator >/dev/null; K=$(win Calculator)
  at(){ $D tree --id "$K" --compact | awk -v k="\"$1\"" '$1=="btn" && $2==k{split($3,a,","); print "--x "a[1]" --y "a[2]; exit}'; }
  for key in 7 × 8 =; do $D click --id "$K" $(at "$key") >/dev/null; done; sleep 0.5
  ok "GTK4 buttons are where tree says"   '$D tree --id "$K" --max 400 | grep -q "text=\"56\""'
  $D close --id "$K" >/dev/null
fi
# last: it opens a window over the others
mkdir -p "$tmp/data/applications"
printf '#!/bin/sh\necho "$HAND_PROBE $*" > %s/probe.log\nexec /usr/bin/python3 %s hand-menu menu.log\n' "$tmp" "$A" > probe.sh; chmod +x probe.sh
printf '[Desktop Entry]\nType=Application\nName=probe\nExec=env HAND_PROBE=scaled %s/probe.sh --force-device-scale-factor=2 %%F\n' "$tmp" > "$tmp/data/applications/hand-test-probe.desktop"
said=$(XDG_DATA_HOME=$tmp/data $D launch -- "$tmp/probe.sh" mine)
ok "launch adds what the menu entry adds" '[[ $said == *HAND_PROBE=scaled* && $(cat probe.log) == "scaled --force-device-scale-factor=2 mine" ]]'
$D close --id "$(win hand-menu)" >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

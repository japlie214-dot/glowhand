#!/bin/bash
# End-to-end tests, part 2: handles, direct typing, the MCP exec tool, marks, pages, the clipboard, the second screen.
# Needs the same as run.sh. tests/virtual.sh runs every part at once on private screens.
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
# "--match NAME --index 1" is said for the first one called so, also where #1 of the list is another control
third=$(echo "$listed" | grep '^btn' | sed -n 3p); name=$(sed -E 's/^btn "([^"]*)".*/\1/' <<<"$third"); own=${third##*#}; read -r cx cy < <(sed -E 's/.*" (-?[0-9]+),(-?[0-9]+).*/\1 \2/' <<<"$third")
on(){ local x y; eval "$(xdotool getmouselocation --shell | grep -E '^[XY]=')"; [ $((X-cx)) -lt 60 ] && [ $((cx-X)) -lt 60 ] && [ $((Y-cy)) -lt 20 ] && [ $((cy-Y)) -lt 20 ]; }
xdotool mousemove 5 900; out=$($D hover --id "$W" --match "$name" --index 1 2>&1)
ok "a name with a number: the one with the name"    '[ "$own" != 1 ] && on || { echo "$third: $out"; xdotool getmouselocation; false; }'
xdotool mousemove 5 900; out=$($D hover --id "$W" --match "$name" --index 2 2>&1)
ok "or none, when they do not go together"          '[ "$own" != 2 ] && [[ $out == *NUMBER_AND_NAME*"nothing was sent"* ]] && ! on || { echo "$third: $out"; false; }'
out=$($D hover --id "$W" --match "$name" --index "$own" 2>&1)
ok "and its own number with its name is it"         'on || { echo "$third: $out"; false; }'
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

for c in cancel terminate kill eof pictures trap pages; do
  ok "MCP: $c" "timeout 40 /usr/bin/python3 $here/mcp_check.py $D $c"
done

crate=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../rust/Cargo.toml")
ok "plugin, crate and shipped binary agree on the version" '[[ -n $crate && $(echo "$hello" | $D mcp) == *\"version\":\"$crate\"* ]] && grep -q "\"version\": \"$crate\"" "$here/../.claude-plugin/plugin.json"'
ok "a screenshot leaves the glow out" '$D begin >/dev/null; sleep 0.5; $D shot --region 0,0,40,40 --out lit.png >/dev/null; /usr/bin/python3 "$here/no_blue.py" lit.png'
read -r px py < <($D tree --id "$W" --compact --match Ping | grep -oE '[0-9]+,[0-9]+' | head -1 | tr , ' ')
ok "a click leaves a ripple that fades"     '/usr/bin/python3 "$here/ripple.py" $px $py & r=$!; sleep 0.2; $D click --id "$W" --match Ping >/dev/null; wait $r'
ok "a screenshot leaves the ripple out"     'reg=$((px-40)),$((py-40)),80,80; $D click --id "$W" --match Ping >/dev/null & up=0; "$here/ripple_up.sh" && up=1; $D shot --region $reg --out rip.png >/dev/null; wait; sleep 1; $D shot --region $reg --out rip2.png >/dev/null; [ $up = 1 ] && /usr/bin/python3 "$here/same_picture.py" rip.png rip2.png'
bubble(){ /usr/bin/python3 "$here/overlay.py" $((px-60)) $((py-30)) 120 60 $1 & for _ in $(seq 30); do $D windows | grep -q "hand-overlay $1" && break; sleep 0.1; done; }
ok "a click waits for a notification on top to close" 'bubble 3; s=$SECONDS; out=$($D click --id "$W" --match Ping 2>&1); [[ $out == CLICKED* ]] && (( SECONDS - s >= 2 )) || { echo "$out"; false; }'
ok "one that stays is refused, and nothing is sent" 'bubble 12; out=$($D click --id "$W" --match Ping 2>&1); kill $(mine overlay.py); [[ $out == *COVERED*notification* && $out == *"nothing was sent"* ]] || { echo "$out"; false; }'
ok "an accessibility client stays connected" '$D tree --id "$W" >/dev/null; ! flock -n "$XDG_RUNTIME_DIR/glowhand/a11y.lock" true'
ok "wait says where the screen changed"    '$D click --id "$W" --match Load >/dev/null; [[ $($D wait --id "$W" --text "all finished" --timeout 8) == *"CHANGED "[0-9]*,*"shot --region "* ]]'
ok "the glow fades out as it cools down"    '$D end >/dev/null; /usr/bin/python3 "$here/fade.py"; r=$?; $D begin >/dev/null; [ $r = 0 ]'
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
  ok "tmux: sending lights the glow"        'g=${XDG_RUNTIME_DIR:-/tmp}/glowhand/until; before=$(stat -c %Y.%N "$g" 2>/dev/null); sleep 1.1; $D send --pane "$P" --keys enter >/dev/null; [[ $(stat -c %Y.%N "$g") != "$before" ]] && pgrep -f __glow >/dev/null'
  ok "tmux: hidden input is refused"         '[[ $($D send --pane "$P" --text x 2>&1) == *PASSWORD_PROMPT* ]]'
  tmux kill-server
fi

printf 'PNGDATA%.0s' $(seq 100000) > pic.bin   # large enough to travel in pieces
xclip -selection clipboard -t image/png -i pic.bin >/dev/null 2>&1
out=$($D paste --id "$W" --text borrowed --keys ctrl+v 2>&1)
picture(){ timeout 3 xclip -selection clipboard -t image/png -o 2>/dev/null | cmp -s - pic.bin; }
ok "paste puts a picture back on the clipboard" 'picture || { echo "$out"; false; }'
out=$(/usr/bin/python3 "$here/late_helper.py" 1 5 $D paste --id "$W" --text borrowed --keys ctrl+v 2>&1); sleep 3
ok "a helper that comes too late does not take it" '[[ $out == *held* && ( $out == *CLIPBOARD_MISMATCH* || $out == *PASTED* ) ]] && picture || { echo "$out"; false; }'
out=$(/usr/bin/python3 "$here/late_helper.py" 2 1.2 $D paste --id "$W" --text borrowed --keys ctrl+v 2>&1)
ok "paste ends when the picture is back, not before" '[[ $out == *held* ]] && picture || { echo "$out"; false; }'
echo old | xclip -selection clipboard -i >/dev/null 2>&1
$D paste --id "$W" --text during --keys ctrl+v >/dev/null & p=$!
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

$D close --id "$W" >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

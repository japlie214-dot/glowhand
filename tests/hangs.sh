#!/bin/bash
# An app that hangs in the middle of a word, longer than anybody waits: nothing more is typed, as a space would press whatever has the focus when it wakes up.
# tests/virtual.sh tests/hangs.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
again(){ # $1 what it is
  out=$($D fill --id "$W" "Name=gardens by the river" 2>&1); code=$?
  ok "$1: once it answers, the same goes in"     '[ $code = 0 ] && [[ $out == *"FILLED 1"* ]] || { echo "$out"; false; }'
}
cat > hangs.py <<'E2'
import gi, sys, time
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, GdkX11
w = Gtk.Window(title="hangs app"); b = Gtk.Box(spacing=8); l = Gtk.Label(label="Name"); e = Gtk.Entry(width_chars=40); l.set_mnemonic_widget(e); e.get_accessible().set_name("Name")
once = []
def changed(_):
    if len(e.get_text()) == 3 and not once: time.sleep(float(sys.argv[1])); once.append(GdkX11.x11_get_server_time(e.get_window()))
def key(_, v):
    # what was pressed before it woke up came blindly
    if v.keyval == 32: open("spaces", "a").write("blind\n" if once and v.time < once[0] else "seen\n")
e.connect("key-press-event", key); e.connect("changed", changed); w.connect("destroy", Gtk.main_quit)
[b.pack_start(x, False, False, 8) for x in (l, e, Gtk.Button(label="Order"))]; w.add(b); w.show_all(); Gtk.main()
E2
$D begin >/dev/null
for t in 8 20; do
  rm -f spaces; /usr/bin/python3 hangs.py $t 2>/dev/null & p=$!; W=$($D find --title "hangs app" --timeout 30); $D wait --id "$W" >/dev/null
  $D click --id "$W" --match Name >/dev/null; out=$($D type --id "$W" --text "gardens by the river" 2>&1); code=$?; for _ in $(seq 40); do $D tree --id "$W" --match Name --compact 2>/dev/null | grep -q gardens && break; sleep 0.5; done
  ok "an app that hangs for $t s: no space is pressed meanwhile"   '! grep -q blind spaces 2>/dev/null || { cat spaces; echo "$out"; false; }'
  ok "an app that hangs for $t s: it is typed, or it says that not" '[[ $code = 0 && $out == *verified:* ]] || [[ $code != 0 && $out == *TEXT_NOT_ARRIVED* ]] || { echo "$out"; false; }'
  again "an app that hangs for $t s"; kill $p; sleep 0.5
done
if own_browser; then
  echo '<!doctype html><meta charset=utf-8><title>hangs web</title><body style="font:20px sans-serif;margin:30px"><label>Name <input id=n size=40></label> <button>Order</button><script>let once=0;n.oninput=()=>{if(n.value.length==3&&!once){once=1;const t=Date.now();while(Date.now()-t<8000);}}</script>' > hangs.html
  $D browser "file://$PWD/hangs.html" >/dev/null 2>&1; W=$($D find --title "hangs web" --timeout 45); $D wait --id "$W" --text Order --timeout 20 >/dev/null
  $D click --id "$W" --match Name >/dev/null; out=$($D type --id "$W" --text "gardens by the river" 2>&1); code=$?
  ok "web: typing stops and says so"             '[ $code != 0 ] && [[ $out == *TEXT_NOT_ARRIVED*"did not all arrive within 5 s"* ]] || { echo "$out"; false; }'
  sleep 5; now=$($D tree --id "$W" --match Name --compact | grep -oE '="[^"]*"' | head -1)
  ok "web: no space and nothing after it was sent" '[ "$now" = "=\"gardens\"" ] || { echo "it holds $now"; false; }'
  again web; $D close --id "$W" >/dev/null 2>&1
  # a window that opens, and hangs the page, just when the space after a word is on its way: each time a little later
  cat > opens.html <<'E3'
<!doctype html><meta charset=utf-8><title>opens web 0</title><body style="font:20px sans-serif;margin:30px"><label>Name <input id=n size=40></label>
<dialog id=d><button id=y onclick="pressed++;d.close()">Subscribe</button> <button onclick="d.close()">No</button></dialog><script>
let pressed=0,late=+location.hash.slice(1),opened=0;n.oninput=()=>{if(n.value=='sage'&&!opened){opened=1;setTimeout(()=>{d.showModal();const t=Date.now();while(Date.now()-t<600);setTimeout(()=>document.title='opens web '+pressed+' done',900)},late)}}</script>
E3
  hit=0; tries=0; for late in ${LATES:-0 5 10 15 20 25 30 35 40 50 60 70}; do
    $D browser "file://$PWD/opens.html?$late#$late" >/dev/null 2>&1; W=$($D find --title "opens web 0" --timeout 45); $D click --id "$W" --match Name >/dev/null
    $D type --id "$W" --text "sage in small pots" >/dev/null 2>&1; t=$($D find --title " done" --timeout 8 >/dev/null && $D windows | grep -oE "opens web [0-9]+ done" | head -1)
    tries=$((tries+1)); [ "$t" = "opens web 0 done" ] || { hit=$((hit+1)); echo "$late ms: ${t:-never opened}"; }; $D key --id "$W" --keys ctrl+w >/dev/null 2>&1; sleep 0.3; done
  ok "a window that opens while the space is on its way: its button is not pressed" '[ $hit = 0 ] || { echo "$hit of $tries"; false; }'
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

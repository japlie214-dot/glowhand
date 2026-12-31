#!/bin/bash
# Words are typed, never pasted: whichever command an agent takes, however long they are, and in a window, a page or a page in the background.
# tests/virtual.sh tests/keys.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ [[ $out == *"$1"* ]]; }
# counts what comes in by keys and what comes in by the clipboard, and moves lines in by itself as an editor for programs does
cat > desk.py <<'P'
import gi, sys
gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, Gdk
w = Gtk.Window(title="desk"); b = Gtk.Box(orientation=Gtk.Orientation.VERTICAL); t = Gtk.TextView(); t.get_accessible().set_name("Text"); t.set_size_request(700, 500); e = Gtk.Entry(); e.get_accessible().set_name("Line"); n = {"keys": 0, "pasted": 0}
def tell(): b = t.get_buffer(); open("desk.txt", "w").write(b.get_text(*b.get_bounds(), True)); open("line.txt", "w").write(e.get_text()); open("count", "w").write(f"{n['pasted']} {n['keys']}")
def key(_w, v):
    n["keys"] += v.string != ""
    if v.keyval == Gdk.KEY_Return and "in" in sys.argv:
        b = t.get_buffer(); i = b.get_iter_at_mark(b.get_insert()); s = i.copy(); s.set_line_offset(0); l = b.get_text(s, i, True); lead = l[:len(l) - len(l.lstrip())] + ("    " if l.endswith(":") else ""); b.insert_at_cursor("\n" + lead); return True
for x in (t, e): x.connect("key-press-event", key); x.connect("paste-clipboard", lambda _: n.__setitem__("pasted", n["pasted"] + 1)); x.connect("key-release-event", lambda *_: tell())
t.get_buffer().connect("changed", lambda _: tell()); e.connect("changed", lambda _: tell()); b.add(e); b.add(t); w.add(b); w.show_all(); w.connect("destroy", Gtk.main_quit); Gtk.main()
P
desk(){ [ -z "$p" ] || kill $p; rm -f desk.txt line.txt count; /usr/bin/python3 desk.py "$@" 2>/dev/null & p=$!; sleep 0.5; W=$($D find --title desk --timeout 20); $D wait --id "$W" >/dev/null; $D click --id "$W" --match Text >/dev/null; }
long=$(for i in $(seq 60); do echo "Line $i: the bees like lavender, thyme & sage; do they?"; done); printf '%s\n' "$long" > long.txt
xclip -selection clipboard -i <<< "what they had copied"; $D begin >/dev/null
desk; s=$(date +%s%N); out=$($D type --id "$W" --file long.txt 2>&1); s=$((($(date +%s%N) - s) / 1000000)); sleep 0.3
ok "a text of ${#long} characters out of a file is typed"  '[ "$(cat desk.txt)" = "$long" ] && [ "$(cut -d" " -f1 count)" = 0 ] && [ "$(cut -d" " -f2 count)" -ge ${#long} ] && says verified || { echo "$out"; cat count; diff desk.txt long.txt | head -5; false; }'
ok "at a pace that is not in the way ($((${#long} * 1000 / s)) letters a second)"  '[ $((${#long} * 1000 / s)) -ge 60 ]'
desk; out=$($D paste --id "$W" --text "Dear Rosa, thank you." 2>&1); sleep 0.3
ok "words that are to be pasted are typed as well"         '[ "$(cat desk.txt)" = "Dear Rosa, thank you." ] && [ "$(cut -d" " -f1 count)" = 0 ] && says "words are typed, not pasted" || { echo "$out"; cat count; false; }'
$D click --id "$W" --match Line >/dev/null; line=$(printf 'lavender and thyme %.0s' {1..20}); out=$($D fill --id "$W" "Line=$line" 2>&1); sleep 0.3
ok "and a long line in a form"                              '[ "$(cat line.txt)" = "$line" ] && [ "$(cut -d" " -f1 count)" = 0 ] || { echo "$out"; cat count line.txt; false; }'
out=$($D paste --id "$W" --text "ask first" --keys ctrl+v 2>&1); sleep 0.3
ok "pasting is there for when the person asks for it"      '[ "$(cut -d" " -f1 count)" = 1 ] && says PASTED || { echo "$out"; cat count; false; }'
ok "what they had copied is still there"                    '[ "$(timeout 3 xclip -selection clipboard -o)" = "what they had copied" ]'
code=$'def bees(n):\n    for i in range(n):\n        fly(i)\n\n    return n\n\nbees(3)'
for how in plain in; do desk $how; out=$($D type --id "$W" --text "$code" 2>&1); sleep 0.3
ok "a program keeps its shape$([ $how = in ] && echo ", also in an editor that moves lines in by itself")"  '[ "$(cat desk.txt)" = "$code" ] && [ "$(cut -d" " -f1 count)" = 0 ] || { echo "$out"; cat -A desk.txt; cat count; false; }'; done
kill $p; p=
if own_browser; then
  cat > keys.html <<'H'
<!doctype html><meta charset=utf-8><title>keys web</title><body style="font:20px sans-serif;margin:30px"><label>Letter <textarea id=t rows=8 cols=60></textarea></label><p id=o></p><script>
let k=0,p=0,u=0;const s=()=>o.textContent='pasted '+p+' down '+k+' up '+u;t.onkeydown=e=>{if(e.isTrusted&&(e.key.length==1||e.key=='Enter'))k++;s()};t.onkeyup=()=>{u++;s()};t.onpaste=()=>{p++;s()};t.oninput=e=>{if(e.inputType=='insertFromPaste')p++;s()}</script>
H
  text=$'Dear Rosa,\n  "50%" of the lavender [blue] is yours; caf\u00e9 at 3?\nSam'
  $D browser "file://$PWD/keys.html" >/dev/null 2>&1; W=$($D find --title "keys web" --timeout 45); $D click --id "$W" --match Letter >/dev/null
  out=$($D type --id "$W" --text "$text" 2>&1); sleep 0.5
  held(){ $D page --port $port 2>/dev/null | grep -oE "pasted [0-9]+ down [0-9]+ up [0-9]+"; }
  ok "in a page it is typed too"                           '[[ $(held) == "pasted 0 down "* ]] && read -r _ _ _ d _ u < <(held) && [ "$d" -ge $((${#text})) ] && says verified || { echo "$out"; held; false; }'
  $D key --id "$W" --keys "ctrl+a delete" >/dev/null; read -r _ _ _ d0 _ u0 < <(held)
  out=$($D page --port $port --into Letter --type "$text" 2>&1); sleep 0.5; read -r _ _ _ d _ u < <(held)
  # one letter is on no key of this keyboard: it comes as an input method gives it
  ok "and in the background: each letter goes down and up"  '[ $((d - d0)) = $((${#text} - 1)) ] && [ $((u - u0)) = $((${#text} - 1)) ] && says verified || { echo "$out"; echo "$d0 $u0 -> $(held), of ${#text}"; false; }'
  $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

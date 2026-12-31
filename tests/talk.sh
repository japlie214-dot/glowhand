#!/bin/bash
# What is said in the pane of Right Hand, and with it: pictures, words that are answered, what was written on the card; how full it is, and how it is made shorter.
# tests/virtual.sh tests/talk.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
mkdir -p "$HOME/.local/bin"; ln -s "$here/fake_claude.py" "$HOME/.local/bin/claude"; log=$HOME/fake.log; conf=$HOME/.config/glowhand/righthand.json; export HAND_REST=1
kick(){ "$D" righthand "$@"; }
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
rows(){ $D tree --id "$W" --full 2>/dev/null | tr '\n' ' '; }
heard(){ /usr/bin/python3 - "$log" "$1" <<'P'
import json, sys
# the last message that holds these words: how many pictures went with it, and its text
for l in reversed([l for l in open(sys.argv[1]) if l.startswith("HEARD")]):
    o = json.loads(l[6:])
    if o["type"] != "user": continue
    c = o["message"]["content"]; c = c if isinstance(c, list) else [{"type": "text", "text": c}]
    t = "\n".join(x["text"] for x in c if x["type"] == "text")
    if sys.argv[2] in t: print(sum(x["type"] == "image" for x in c), t.replace("\n", " / ")); break
P
}
visible || { item org.kde.StatusNotifierItem.Activate 1500 10; W=$($D find --title "Right Hand" --timeout 5); }
/usr/bin/python3 -c '
import gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk
w=Gtk.Window(title="Letter to Rosa"); w.add(Gtk.Label(label="Dear Rosa")); w.set_default_size(500,300); w.show_all(); Gtk.main()' 2>/dev/null & letter=$!; $D find --title "Letter to Rosa" --timeout 20 >/dev/null
say "think about it"
ok "while it thinks three dots say so"           'rows | grep -q "Right Hand is working"'
ok "and they are gone with the answer"           'says "I have thought about it." && sleep 0.4 && ! rows | grep -q "Right Hand is working"'
ok "the screen goes along, with what is in front" 'h=$(heard "think about it"); [[ $h == "1 (My screen as I sent this, without your pane; in front: \"Letter to Rosa\")"* ]] || { echo "$h"; false; }'
/usr/bin/python3 - "$log" <<'P' 2>/dev/null > seen
import base64, json, sys, gi
gi.require_version("Gtk", "3.0"); from gi.repository import GdkPixbuf
l = [json.loads(l[6:]) for l in open(sys.argv[1]) if l.startswith("HEARD") and '"image"' in l][-1]
b = base64.b64decode(l["message"]["content"][0]["source"]["data"]); p = GdkPixbuf.PixbufLoader(); p.write(b); p.close(); p = p.get_pixbuf(); p.savev("view.png", "png", [], [])
d, n, r = p.get_pixels(), p.get_n_channels(), p.get_rowstride()
# the blue of the button to send with is nowhere else on this screen
print(p.get_width(), sum(d[y * r + x * n:y * r + x * n + 3] == b"\x1d\x6f\xd1" for y in range(p.get_height()) for x in range(p.get_width())))
P
ok "the message says that the screen went with it"  'says "with your screen"'
ok "without the pane itself"                     'read -r a b < seen; [ "$a" = 1400 ] && [ "$b" = 0 ] || { cat seen; false; }'
went=$(rows | grep -o "with your screen" | wc -l); $D click --id "$W" --match "Send my screen" >/dev/null; say "What is on my list?"; says "bread & butter" >/dev/null
ok "unless that is switched off"                 '[ "$(rows | grep -o "with your screen" | wc -l)" = "$went" ] && h=$(heard "What is on my list?"); [ "$h" = "0 What is on my list?" ] || { echo "$h"; false; }'
$D end >/dev/null; for _ in $(seq 60); do [ -z "$(mine __glow)" ] && break; sleep 0.2; done; (they nudge 100) & t=$(date +%s%N); $D shot --without "$W" --out quick.png > /dev/null; t=$((($(date +%s%N) - t) / 1000000)); g=$(mine __glow); wait $!
ok "a look at the screen is no use of it: no glow, and no waiting for the person"  '[ -s quick.png ] && [ $t -lt 1500 ] && [ -z "$g" ] || { echo "$t ms, glow: $g"; false; }'
# an app that takes its time over each question
/usr/bin/python3 -c '
import time, gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk, GLib
w=Gtk.Window(title="Slow"); g=Gtk.Grid(); w.add(g)
for i in range(120): e=Gtk.Entry(text=f"text {i}", width_chars=6); g.attach(e, i%10, i//10, 1, 1)
w.show_all(); w.move(20,60); GLib.timeout_add_seconds(3, lambda: (GLib.timeout_add(1, lambda: (time.sleep(0.06), True)[1]), False)[1]); Gtk.main()' 2>/dev/null & slow=$!; $D find --title Slow --timeout 20 >/dev/null; sleep 3.5
$D gone >/dev/null 2>&1; t=$(date +%s%N); $D shot --without "$W" --out slow.png > slow.out; t=$((($(date +%s%N) - t) / 1000000))
ok "an app that is slow to answer does not hold the picture up"  '[ -s slow.png ] && [ $t -lt 3500 ] || { echo "$t ms"; cat slow.out; false; }'
$D click --id "$W" --match "Send my screen" >/dev/null; say "one of them takes its time"
ok "it goes nowhere when it could not be looked through for passwords"  'T=60 until_ "[ -n \"\$(heard \"one of them takes its time\")\" ]"; [ "$(heard "one of them takes its time")" = "0 one of them takes its time" ] && says "Your screen did not go along this time" || { heard "one of them takes its time"; false; }'
kill $slow; $D click --id "$W" --match "Send my screen" >/dev/null
out=$($D shot --without 99999999 --out none.png 2>&1)
ok "a window that is not there cannot be left out"  '[[ $out == *NO_SUCH_WINDOW* ]] && [ ! -e none.png ] || { echo "$out"; false; }'
# words are chosen and answered
$D end >/dev/null; sleep 1; p=$($D tree --id "$W" --full | grep "thought about it" | grep -oE "@[0-9]+,[0-9]+ [0-9]+" | tr -d @ | tail -1); x=${p%%,*}; y=${p#*,}; w=${y#* }; y=${y% *}; they to $((x+14)),$((y+18)) down to $((x+w-4)),$((y+18)) up; sleep 0.7
b=$(at "$W" Reply); [ -n "$b" ] || for m in $(popups); do b=$(at "$m" Reply); [ -n "$b" ] && break; done
they to "$b" click; sleep 0.5; they type "Are you sure" key Return; sleep 0.8
ok "words chosen in it can be answered"          'h=$(heard "Are you sure"); [ -n "$b" ] && [[ $h == "0 > I have thought about it"*" /  / Are you sure" ]] || { echo "$b: $h"; false; }'
# a picture on the clipboard
clip(){ /usr/bin/python3 -c '
import sys, gi; gi.require_version("Gtk","3.0"); from gi.repository import Gtk, Gdk, GdkPixbuf, GLib
p=GdkPixbuf.Pixbuf.new(0, False, 8, 320, 200); p.fill(0xcc3322ff); c=Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD); c.set_image(p); GLib.timeout_add_seconds(25, Gtk.main_quit); Gtk.main()' 2>/dev/null & sleep 1; }
clip; they to "$(at "$W" "Message to Right Hand")" click chord ctrl+v; sleep 0.7
ok "a picture is pasted with ctrl+v"             'rows | grep -q "Leave out the picture"'
they type "What is this" key Return; sleep 0.8
ok "and sent along"                              'h=$(heard "What is this"); [ "$h" = "1 What is this" ] && ! rows | grep -q "Leave out the picture" || { echo "$h"; false; }'
says Ready >/dev/null; they to "$(at "$W" "Message to Right Hand")" click chord alt+v; sleep 0.7
ok "alt+v does it too, and it can be left out"   'x=$(at "$W" "Leave out the picture"); [ -n "$x" ] && they to "$x" click && sleep 0.4 && ! rows | grep -q "Leave out the picture"'
printf 'only words' | xclip -selection clipboard -i >/dev/null 2>&1; they to "$(at "$W" "Message to Right Hand")" click chord ctrl+v; sleep 0.4; they key Return; sleep 0.5
ok "words are pasted as ever"                    '[ "$(heard "only words")" = "0 only words" ]'
# what was written on the card
says Ready >/dev/null; say "the card"
ok "what was written on the card stands in the conversation"  'says "not that one, the \\\"blue\\\" one" && says "You wrote that on the card" && says "The blue one, then."'
# how full it is
says Ready >/dev/null; say "a long read"
ok "how full it is can be read"                  'says "150k of 400k"'
$D click --id "$W" --match Compact >/dev/null
ok "a button makes it shorter"                   'says "The conversation was made shorter" && says "9k of 400k" && says Ready && grep -q "\"/compact\"" "$log"'
# a new conversation while the old one is being made shorter
kill $side; sleep 0.5; export FAKE_SLOW=8; side=$(kick | grep -oE "process [0-9]+" | cut -d" " -f2); W=$($D find --title "Right Hand" --timeout 10); say "a long read"; says "150k of 400k" >/dev/null; says Ready >/dev/null
old=$(grep -o '"session": "[^"]*"' "$conf"); $D click --id "$W" --match Compact >/dev/null; sleep 1; menu "New conversation"; sleep 0.3; say "What is on my list?"
ok "a new conversation begins at once while the old one is made shorter"  'T=10 until_ "rows | grep -q \"bread & butter\"" && says "A new conversation"'
sleep 7.5
ok "and nothing of the old one comes into it"    'new=$(grep -o "\"session\": \"[^\"]*\"" "$conf"); [ -n "$new" ] && [ "$new" != "$old" ] && ! rows | grep -q "made shorter" || { echo "$old $new"; rows; false; }'
# once without and once with a picture of the screen, which takes a moment to be made
for with in 0 1; do
  $D click --id "$W" --match "Send my screen" >/dev/null; [ "$(grep -o '"screen": [a-z]*' "$conf")" = "\"screen\": $([ $with = 1 ] && echo true || echo false)" ] || $D click --id "$W" --match "Send my screen" >/dev/null
  say "a long read"; says "150k of 400k" >/dev/null; says Ready >/dev/null; n=$(wc -l < "$log"); $D click --id "$W" --match Compact >/dev/null; sleep 0.4; say "What did we buy, $with?"; typed=$(tail -n +$((n+1)) "$log" | grep -c ^SHORTER)
  T=60 until_ "[ -n \"\$(heard \"What did we buy, $with\")\" ]"; tail -n +$((n+1)) "$log" | grep -oE "^SHORTER|What did we buy, $with" | tr '\n' ' ' > order
  ok "what is written meanwhile waits for it$([ $with = 1 ] && echo ", also with a picture")"  '[ $typed = 0 ] && [ "$(cat order)" = "SHORTER What did we buy, $with " ] && [[ "$(heard "What did we buy, $with")" == $with* ]] || { echo "ended before it was typed: $typed; order: $(cat order)"; false; }'
  says Ready >/dev/null; sleep 0.5
done
# after a restart
session=$(grep -o '"session": "[^"]*"' "$conf" | cut -d'"' -f4); kill $side; sleep 0.5; rec=$HOME/.claude/projects/$(sed 's/[^A-Za-z0-9]/-/g' <<<"$HOME"); mkdir -p "$rec"
/usr/bin/python3 - "$rec/$session.jsonl" <<'P'
import json, sys
t = 'ERROR THEY_SPOKE: the person says: "leave the \\"red\\" one"\nDiagnosis:'
u = {"input_tokens": 5, "cache_read_input_tokens": 41000, "output_tokens": 95}
with open(sys.argv[1], "w") as f:
    for o in ({"type": "user", "message": {"content": [{"type": "image"}, {"type": "text", "text": "(My screen as I sent this, without your pane; in front: \"x\")\nfind a game"}]}}, {"type": "attachment", "attachment": {"type": "queued_command", "prompt": "no, on the web"}},
        {"type": "user", "message": {"content": [{"type": "tool_result", "content": [{"type": "text", "text": t}]}]}}, {"type": "assistant", "message": {"content": [{"type": "text", "text": "I found one."}], "usage": u}}): f.write(json.dumps(o) + "\n")
P
side=$(kick | grep -oE "process [0-9]+" | cut -d" " -f2); W=$($D find --title "Right Hand" --timeout 10)
ok "after a restart all you said is there, on the card and while it worked too"  'says "find a game" && says "no, on the web" && says "leave the \\\"red\\\" one" && says "I found one." && ! rows | grep -q "My screen as"'
ok "and how full it was"                         'says "41k of 400k"'
# it is out of the way while its hands are on the screen
export HAND_PACE=quick; say "slow work"; says "Sorting the pictures" >/dev/null; $D focus --title "Letter to Rosa" >/dev/null 2>&1; GLOWHAND_RIGHT=1 $D begin "Sort the pictures" >/dev/null; sleep 0.6
ok "while its hands are on the screen the pane is away"  '! visible'
$D end >/dev/null; sleep 0.8
ok "and back when they let go, without taking the keyboard"  'visible && [ $(($(xprop -root _NET_ACTIVE_WINDOW | grep -oE "0x[0-9a-f]+" | head -1))) = "$($D windows | grep "Letter to Rosa" | cut -f1)" ] || { $D windows; xprop -root _NET_ACTIVE_WINDOW; false; }'
GLOWHAND_RIGHT=1 $D begin "Sort the rest" >/dev/null; sleep 0.6; visible; gone=$?; gdbus call --session --dest org.glowhand.RightHand --object-path /StatusNotifierItem --method org.kde.StatusNotifierItem.Activate 1500 10 >/dev/null; sleep 1.2
ok "called up meanwhile, it stays"               '[ $gone = 1 ] && visible'
$D end >/dev/null; sleep 0.6; $D begin "Something else" >/dev/null; sleep 0.7
ok "for the hands of another agent it stays"     'visible'
$D end >/dev/null
ok "nothing went wrong inside"                   '! grep -A6 "Traceback\|CRITICAL" "$XDG_RUNTIME_DIR/glowhand/righthand.err"'
kill $side $letter
echo "$pass passed, $fail failed"; [ $fail = 0 ]

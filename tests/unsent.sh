#!/bin/bash
# No word of the person's is lost in Right Hand: what is not sent yet, what was not read when they press Stop, what cannot be sent, and what was said long ago.
# tests/virtual.sh tests/unsent.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
mkdir -p "$HOME/.local/bin"; ln -s "$here/fake_claude.py" "$HOME/.local/bin/claude"; log=$HOME/fake.log; conf=$HOME/.config/glowhand/righthand.json; export HAND_REST=1 HAND_QUIET=3
# only the Claude Code of the test is to be found, never the real one
kick(){ PATH=/usr/bin:/bin "$D" righthand "$@"; }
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
unsent=$HOME/.config/glowhand/righthand.unsent
box(){ sleep 0.6; cat "$unsent" 2>/dev/null; }
click(){ $D click --id "$W" --match "$1" --role button >/dev/null; }
writes(){ $D click --id "$W" --match "Message to Right Hand" >/dev/null; $D type --id "$W" --text "$1" >/dev/null; }
again(){ $D end >/dev/null; kill "$side"; until_ '! kill -0 $side 2>/dev/null'; side=$(kick 2>>side.err | grep -oE "process [0-9]+" | cut -d" " -f2); W=$($D find --title "Right Hand" --timeout 30); }
$D click --id "$W" --match "Send my screen" >/dev/null

# Stop, while a message waits that it has not come to
say "slow work please"; says "Sorting the pictures" >/dev/null; say "and then the garden"; writes "half a thought"; click Stop
printf "and then the garden\n\nhalf a thought" > want   # kept a moment after it is in the box, and later on a busy computer
ok "Stop gives back what it had not read, before what was being written"  'until_ "diff -q <(cat \$unsent) want" || { cat "$unsent"; false; }'
ok "and it has stopped: that is not begun with after all"  'says "Stopped." && sleep 1 && ! rows | grep -q "Your list has" && ! rows | grep -q "Right Hand is working"'
ok "in the conversation it is no longer said"    '! rows | grep -q "\"and then the garden\""'
again
ok "what is not sent yet is there after a restart"  '[ "$(box)" = "and then the garden

half a thought" ] && [ "$(stat -c %a "$unsent")" = 600 ] || { box; ls -l "$unsent"; false; }'
$D key --id "$W" --keys "ctrl+a BackSpace" >/dev/null; $D click --id "$W" --match "Message to Right Hand" >/dev/null; $D key --id "$W" --keys "ctrl+a BackSpace" >/dev/null
ok "and nothing is kept of an empty box"         'until_ "[ ! -e $unsent ]"'

# read by then: it stays said
say "What is on my list?"; says "bread & butter" >/dev/null; say "slow work please"; says "Sorting the pictures" >/dev/null; click Stop
ok "what it had read stays where it is"          'sleep 1; [ -z "$(box)" ] && rows | grep -q "What is on my list?"'
say "think first"; say "slow work at last"; says "I have thought about it" >/dev/null; until_ 'tail -1 "$log" | grep -q get_context_usage'; sleep 0.6
ok "the next message is begun with at once, and that can be stopped as well"  '[ -n "$(at "$W" Stop)" ] && rows | grep -q "Right Hand is working" || { rows; false; }'
click Stop
ok "also what was written while it worked, and read since"  'says Ready >/dev/null; [ -z "$(box)" ] && rows | grep -q "slow work at last" && grep -q "cancel_async_message" <(tail -8 "$log") || { box; tail -3 "$log" | cut -c1-200; false; }'

# one that does not hear any more
say "be deaf now"; says "Nothing heard for" > quiet.out; q=$?
ok "when nothing is heard for long, it says so"  '[ $q = 0 ] || { cat quiet.out; false; }'
n=$(starts); click Stop
ok "and Stop ends it all the same"               'T=60 until_ "rows | grep -q \"Ready\"" && ! rows | grep -q "Something went wrong"'
say "What is on my list?"
ok "the next message goes on with the same conversation"  'until_ "[ $(starts) -gt $n ]"; until_ "grep ^START $log | tail -1 | grep -q -- --resume"'
says "bread & butter" >/dev/null

# what cannot be sent
$D end >/dev/null; mv "$HOME/.local/bin/claude" claude.away; kill $(pgrep -P "$side"); sleep 1; say "are you there"
ok "a message that cannot be sent comes back into the box"  'says "could not be sent" && [ "$(box)" = "are you there" ] || { box; false; }'
mv claude.away "$HOME/.local/bin/claude"; $D click --id "$W" --match "Message to Right Hand" >/dev/null; $D key --id "$W" --keys "ctrl+a BackSpace" >/dev/null

# made shorter, with what matters
say "/compact the garden above all"
ok "what matters most can be said with /compact" 'until_ "grep -q \"/compact the garden above all\" $log" && says "was made shorter"'

# a conversation of long ago
$D end >/dev/null; kill "$side"; until_ '! kill -0 $side 2>/dev/null'
s=$(/usr/bin/python3 - "$HOME" "$conf" <<'P'
import json, os, re, sys
s = json.load(open(sys.argv[2]))["session"]; d = os.path.join(sys.argv[1], ".claude", "projects", re.sub(r"[^A-Za-z0-9]", "-", sys.argv[1])); os.makedirs(d, exist_ok=True)
with open(os.path.join(d, s + ".jsonl"), "w") as f:
    for n in range(1, 111):
        if n == 90: f.write(json.dumps({"type": "system", "subtype": "compact_boundary", "compactMetadata": {"postTokens": 5000}}) + "\n")
        f.write(json.dumps({"type": "user" if n % 2 else "assistant", "message": {"content": f"Letter number {n}."}}) + "\n")
P
); side=$(kick 2>>side.err | grep -oE "process [0-9]+" | cut -d" " -f2); W=$($D find --title "Right Hand" --timeout 30)
where(){ $D tree --id "$W" --full --max 900 2>/dev/null | grep -F "\"Letter number $1.\"" | grep -oE "@[0-9]+,[0-9]+" | cut -d, -f2; }
first(){ $D tree --id "$W" --full --max 900 2>/dev/null | grep -oE "Letter number [0-9]+" | head -1 | grep -oE "[0-9]+"; }
all_(){ /usr/bin/python3 - "$side" <<'P'
import sys, gi
gi.require_version("Atspi", "2.0"); from gi.repository import Atspi
Atspi.init(); d = Atspi.get_desktop(0); out = []
def walk(o):
    for i in range(o.get_child_count()):
        c = o.get_child_at_index(i)
        if c is None: continue
        if c.get_role_name() == "label": out.append(c.get_name())
        walk(c)
for i in range(d.get_child_count()):
    a = d.get_child_at_index(i)
    if a and a.get_process_id() == int(sys.argv[1]): walk(a)
print("\n".join(out))
P
}
ok "the last of a long conversation is shown, and where it was made shorter"  'all_ > l1; grep -q "Letter number 110." l1 && ! grep -q "Letter number 60." l1 && grep -q "made shorter here" l1 || { head -5 l1; false; }'
$D scroll --id "$W" --to "Earlier messages" >/dev/null; f=$(first); y=$(where "$f"); click "Earlier messages"; sleep 1
ok "earlier ones come at a click, in their order"  'all_ > l2; [ "$(grep -oE "number [0-9]+" l2 | grep -oE "[0-9]+" | tr "\n" " ")" = "$(seq -s " " 32 110) " ] || { grep -c number l2; head -8 l2; false; }'
ok "and what was looked at stays in its place"   'z=$(where "$f"); [ -n "$y" ] && [ -n "$z" ] && [ $((z - y)) -ge -40 ] && [ $((z - y)) -le 40 ] || { echo "number $f was at $y, is at $z"; false; }'

# files that are dropped on it
echo hello > "$HOME/notes of mine.txt"
/usr/bin/python3 -c '
import gi, sys; gi.require_version("Gtk","3.0"); from gi.repository import Gtk, Gdk
w=Gtk.Window(title="Folder"); b=Gtk.Button(label="notes of mine"); w.add(b); w.set_default_size(260,120); b.drag_source_set(Gdk.ModifierType.BUTTON1_MASK, [], Gdk.DragAction.COPY); b.drag_source_add_uri_targets()
b.connect("drag-data-get", lambda _w,_c,d,_i,_t: d.set_uris(["file://"+sys.argv[1].replace(" ","%20")])); w.show_all(); w.move(20,60); Gtk.main()' "$HOME/notes of mine.txt" 2>/dev/null & folder=$!; F=$($D find --title Folder --timeout 20)
read -r x y < <(at "$F" "notes of mine" | tr , ' '); read -r x2 y2 < <(at "$W" "Message to Right Hand" | tr , ' '); $D drag --id "$F" --x "$x" --y "$y" --x2 "$x2" --y2 "$y2" > drag.out 2>&1
ok "a file dropped on it is named in the message"  '[ "$(box)" = "\`$HOME/notes of mine.txt\` " ] || { box; cat drag.out; false; }'
kill $folder; $D end >/dev/null; kill "$side"
echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# Right Hand: the icon, the pane, and what only the person may decide. A stand-in speaks as Claude Code does.
# tests/virtual.sh tests/righthand.sh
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
mkdir -p "$HOME/.claude"; echo '{"enabledPlugins": {"glowhand@glowhand": true, "notes@shop": true, "old@shop": false}}' > "$HOME/.claude/settings.json"
side=$(kick 2>side.err | grep -oE "process [0-9]+" | cut -d" " -f2); W=$($D find --title "Right Hand" --timeout 30)
[ -n "$W" ] || { cat side.err; ok "the pane opens" false; echo "$pass passed, $fail failed"; exit 1; }
ok "its icon is in the notification area"        'until_ "gdbus call --session --dest org.kde.StatusNotifierWatcher --object-path /StatusNotifierWatcher --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems | grep -q StatusNotifierItem"'
auto=$HOME/.config/autostart/glowhand-righthand.desktop
ok "it starts with the computer, as an icon only, and says so" 'grep -q "righthand --quiet" "$auto" && says "when the computer starts"'
item org.kde.StatusNotifierItem.Activate 1500 10; sleep 0.6
ok "a click on it closes the pane"               '! visible'
item org.kde.StatusNotifierItem.Activate 1500 10; W=$($D find --title "Right Hand" --timeout 10)
ok "and opens it again"                          'visible'
$D begin >/dev/null; say "What is on my list?"
ok "an answer is read as it comes, without its marks" 'says "bread & butter" && says "Done. Your list has three things:"'
ok "it begins with Sonnet 5.6 at low effort, and asks first" 'grep -q -- "--model claude-sonnet-5-6 --effort low --permission-mode manual" "$log"'
ok "it starts with its own hands and a few tools, and none of the person's plugins"  'l=$(grep -m1 "^START" "$log"); [[ $l == *"--tools Bash,Read,Edit,Write,Glob,Grep,WebSearch,WebFetch,AskUserQuestion,TaskStop --mcp-config"* && $l == *"\"notes@shop\": false"* && $l == *"--strict-mcp-config"* ]]'
say "delete old.txt"
ok "before a change it asks"                     'says "May I? Delete old.txt"'
$D click --id "$W" --match Yes >/dev/null 2>&1; $D press --id "$W" --match Yes >/dev/null 2>&1; $D key --id "$W" --keys "space" >/dev/null 2>&1; sleep 1
ok "an agent cannot say yes for the person"      '! grep -q control_response "$log"'
they to "$(at "$W" Yes)" click
ok "the person can"                              'says "Deleted." && says "You: Yes"'
say "delete old.txt"; says "May I? Delete old.txt" >/dev/null; until_ '[ -n "$(at "$W" No)" ]'; they to "$(at "$W" No)" click
ok "a no is a no"                                'says "Then I leave it."'
say "peek at it"
ok "one that only looks does not ask"            'says "I looked." && ! says "May I? Looking"'
say "press it"
ok "one that looks and presses does"             'says "May I? Pressing Save" && until_ "[ -n \"\$(at $W No)\" ]"'
they to "$(at "$W" No)" click; says "Then I do not press." >/dev/null
say "which Budi"; says "Which Budi?" >/dev/null; they to "$(at "$W" "Budi Hartono")" click
ok "a question with answers to choose from"      'says "You said" && grep control_response "$log" | grep -q "Which Budi?.*Budi Hartono"'
say "slow work"
ok "what it does now can be read"                'says "Sorting the pictures" && says "Working"'
item org.kde.StatusNotifierItem.Activate 1500 10; sleep 0.5; [ -n "$(at "$W" Stop)" ] || item org.kde.StatusNotifierItem.Activate 1500 10; W=$($D find --title "Right Hand" --timeout 10)
ok "with the pane closed it goes on"             '[ "$(starts)" = 1 ] && ! grep -q interrupt "$log" && says "Working"'
$D click --id "$W" --match "Your turn" >/dev/null
ok "your turn: it stops"                         'says "Your turn: nothing is touched" && grep -q interrupt "$log"'
sleep 0.5; $D click --id "$W" --match "Go on" >/dev/null
ok "go on: it is told to look first"             'until_ "grep -q \"look first\" $log"'
say "slow again"; says "Sorting the pictures" >/dev/null; n=$(grep -c interrupt "$log"); $D click --id "$W" --match Stop >/dev/null
ok "stop stops"                                  'until_ "[ \$(grep -c interrupt $log) -gt $n ]" && says "Ready"'
one=$(grep -o '"session": "[^"]*"' "$conf"); menu Model "Haiku 5.5"; says "Now Haiku 5.5" >/dev/null; say "What is on my list?"
ok "another model goes on with the same conversation" 'until_ "[ \$(grep -c \"What is on my list\" $log) = 2 ]" && [ $(starts) = 1 ] && grep -A1 "\"set_model\", \"model\": \"claude-haiku-5-5\"" "$log" | grep -q "What is on my list" || { grep set_model "$log"; starts; false; }'
ok "a short one is not made shorter for it"      '! grep -q "/compact" "$log"'
says Ready >/dev/null; sleep 0.5; say "a long read"; says "That was a lot to read." >/dev/null; sleep 0.5; menu Model "Sonnet 5.6"
ok "one of more than 100k tokens is, first"      'says "(150k tokens). It is made shorter before" && says "Now Sonnet 5.6" && c=$(grep -n "/compact" "$log" | cut -d: -f1) && m=$(grep -n "\"set_model\", \"model\": \"claude-sonnet-5-6\"" "$log" | cut -d: -f1) && [ "$c" -lt "$m" ]'
$D click --id "$W" --match Menu >/dev/null; sleep 0.5; for m in $(popups); do p=$(seen "$m" "How freely it acts"); [ -n "$p" ] && $D hover --id "$m" --x "${p%,*}" --y "${p#*,}" >/dev/null 2>&1; done; sleep 1
for m in $(popups); do $D click --id "$m" --match "Do it without asking" >/dev/null 2>&1 && reached=1; done; $D key --id "$W" --keys escape >/dev/null 2>&1; sleep 0.5
visible || (kick); W=$($D find --title "Right Hand" --timeout 10)
ok "an agent cannot free itself from asking"     '[ -n "$reached" ] && says "only be changed with your own mouse" && grep -q "\"mode\": \"manual\"" "$conf"'
menu "How freely it acts" "Do it without asking"; ok "and it holds at once"  'until_ "grep -q \"set_permission_mode.*bypassPermissions\" $log"'
ok "the person can allow that"                   'until_ "grep -q bypassPermissions $conf"'
say "break it"
ok "what goes wrong is told as it is"            'says "The limit is reached until 3 pm."'
(kick); ok "started twice, there is still one"     'kill -0 $side && [ "$($D windows | grep -c "	Right Hand	")" = 1 ]'
$D end >/dev/null
# by the menu, as the person does; by its number should that fail, and never by its name: the person's own may be running
menu "Your plugins" notes; ok "a plugin can be let in, from the next message on"  'says "notes is there from the next message on" && grep -q "notes@shop" "$conf"'
n=$(starts); say "What is on my list?"; ok "it is, and the conversation goes on"  'until_ "[ \$(starts) -gt $n ]" && l=$(grep "^START" "$log" | tail -1) && [[ $l == *"\"notes@shop\": true"* && $l == *",ToolSearch --mcp-config"* && $l == *"--resume"* && $l != *"--strict-mcp-config"* ]]'
menu "Start with the computer"
ok "the menu switches that off"                  'until_ "[ ! -e $auto ]"'
ok "nothing went wrong inside"                   '! grep -A6 Traceback "$XDG_RUNTIME_DIR/glowhand/righthand.err"'
copy=$HOME/.local/share/glowhand/hand; echo old > "$copy"; "$D" mcp </dev/null >/dev/null 2>&1
ok "after an update it starts with the new program"  'cmp -s "$copy" "$(readlink -f "$here/../skills/glowhand/bin/hand-x86_64")"'
echo 99.0.0 > "$HOME/.local/share/glowhand/hand.version"; echo newer > "$copy"; "$D" mcp </dev/null >/dev/null 2>&1
ok "an older program does not take its place"    '[ "$(cat "$copy")" = newer ]'; rm "$HOME/.local/share/glowhand/hand.version"; "$D" mcp </dev/null >/dev/null 2>&1
menu Quit; for _ in $(seq 20); do kill -0 $side 2>/dev/null || break; sleep 0.2; done
ok "quit ends it, and the agent behind it"       '! kill -0 $side 2>/dev/null && until_ "[ \$(grep -c ^END $log) = \$(starts) ]" || { kill $side; false; }'
 # a long conversation from before the restart, as Claude Code keeps it
old=$(grep -o '"session": "[^"]*"' "$conf" | cut -d'"' -f4); rec=$HOME/.claude/projects/$(sed 's/[^A-Za-z0-9]/-/g' <<<"$HOME"); mkdir -p "$rec"
printf '%s\n' '{"type":"user","message":{"content":"the long story"}}' '{"type":"assistant","message":{"content":[{"type":"text","text":"It was a long one."}]}}' > "$rec/$old.jsonl"; echo 140000 > "$HOME/fake.size"
side=$(kick --quiet | grep -oE "process [0-9]+" | cut -d" " -f2); sleep 2
ok "started again, it stays off, and --quiet shows no pane"  'kill -0 $side && [ ! -e "$auto" ] && ! visible'
item org.kde.StatusNotifierItem.Activate 1500 10; W=$($D find --title "Right Hand" --timeout 10)
ok "its pane opens then as well, with what was said"  'visible && says "It was a long one."'
c=$(grep -c "/compact" "$log"); menu Model "Haiku 5.5"
ok "a long one from before is made shorter as well"  'says "(140k tokens)" && until_ "[ \$(grep -c /compact $log) -gt $c ]" && says "Now Haiku 5.5"'
menu Model "Haiku 4.5"; says "Now Haiku 4.5" > model.out; m=$?; top=$($D tree --id "$W" --full | grep -F "·  Haiku 4.5")
ok "an older model can be taken, and one without effort shows none"  '[ $m = 0 ] && [ -n "$top" ] && [[ $top != *", low"* ]] && grep -q "\"set_model\", \"model\": \"claude-haiku-4-5\"" "$log" || { cat model.out; echo "$top"; false; }'
kill $side; sleep 1
rm -f "$conf"; sh -c "$(grep ^Exec= "$HOME/.local/share/applications/glowhand-righthand.desktop" | cut -d= -f2-) --quiet" > again; sleep 1
ok "the line that the desktop runs is a right one" 'grep -q OPENED again && sh -c "$(grep ^Exec= "$auto" | cut -d= -f2-)" | grep -q "running already"'
kill $(grep -oE "process [0-9]+" again | cut -d" " -f2)
echo "$pass passed, $fail failed"; [ $fail = 0 ]

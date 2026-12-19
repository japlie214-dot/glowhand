#!/bin/bash
# End-to-end tests, part 3: shortcuts, extra input, recorded runs, covered and scrolled windows, dialogs, menu entries.
# Needs the same as run.sh. tests/virtual.sh runs every part at once on private screens.
. "$(dirname "$(readlink -f "$0")")/lib.sh"

$D begin >/dev/null
$D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null; W=$(win hand-test)
[ -n "$W" ] || { echo "test window did not open"; exit 1; }
$D move --id "$W" --x 100 --y 150 --width 1200 --height 1450 >/dev/null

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

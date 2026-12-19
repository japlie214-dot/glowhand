#!/bin/bash
# End-to-end test of the message for a screen that another command will not let go of. Takes 30 s by nature, so it is a
# part of its own. Only for a private screen: tests/virtual.sh tests/busy.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"

$D begin >/dev/null
$D launch -- /usr/bin/python3 "$A" hand-test main.log >/dev/null; W=$(win hand-test)
[ -n "$W" ] || { echo "test window did not open"; exit 1; }
$D key --id "$W" --keys shift --hold 5 >/dev/null & sleep 0.7
p=$(mine 'hand-.* key --id' | tail -1); kill -STOP "$p"   # stuck while it has the screen
out=$($D click --id "$W" --match Ping 2>&1)
kill -CONT "$p"; wait
ok "a busy screen names the command that has it" '[[ $out == *SCREEN_BUSY*"\`key\` (pid $p) has had it for "[0-9]*" s"*"nothing was sent"* ]]'
ok "nothing reached the window meanwhile"        '! grep -q clicked main.log'
ok "the screen is free again afterwards"         '$D click --id "$W" --match Ping >/dev/null; sleep 0.3; grep -q "press ctrl=0 shift=0" main.log'
$D close --id "$W" >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

#!/bin/bash
# What Right Hand lets through without asking the person: lines that only look, and none that could do more. Nothing of them is run here.
. "$(dirname "$(readlink -f "$0")")/lib.sh"
ok "only what looks goes through unasked"   '/usr/bin/python3 -I "$here/looks.py" "$here/../rust/src/righthand.py"'
echo "$pass passed, $fail failed"; [ "$fail" = 0 ]

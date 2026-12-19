#!/bin/bash
# Example automation: multiply two whole numbers in GNOME Calculator and print the answer.
# usage: example.sh 12 8
set -euo pipefail
HAND=${HAND:-$(dirname "$(readlink -f "$0")")/../glowhand/bin/hand}
[[ ${1:-} =~ ^[0-9]+$ && ${2:-} =~ ^[0-9]+$ ]] || { echo "usage: $0 NUMBER NUMBER" >&2; exit 2; }

"$HAND" begin >/dev/null
trap '"$HAND" end >/dev/null' EXIT
window=$("$HAND" launch -- gnome-calculator | awk '/^LAUNCHED/{print $3}')
[ -n "$window" ] || { echo "no new calculator window (is one already open?)" >&2; exit 1; }
# --role: the display has a label with the same text as the key
press(){ "$HAND" click --id "$window" --match "$1" --role button >/dev/null; }

for ((i = 0; i < ${#1}; i++)); do press "${1:i:1}"; done
press ×
for ((i = 0; i < ${#2}; i++)); do press "${2:i:1}"; done
press =
"$HAND" wait --id "$window" >/dev/null

want=$(($1 * $2))
shown=$("$HAND" tree --id "$window" --max 400)   # read first: `| grep -q` would fail under pipefail
grep -q "text=\"$want\"" <<<"$shown" || { echo "the calculator does not show $want" >&2; exit 1; }
"$HAND" close --id "$window" >/dev/null
echo "$want"

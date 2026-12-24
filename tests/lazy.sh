#!/bin/bash
# Search in a list that only exists as a picture and loads more as it is scrolled. tests/virtual.sh tests/lazy.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
command -v tesseract >/dev/null || { echo "SKIP  searching by picture (tesseract is not installed)"; echo "0 passed, 0 failed"; exit 0; }
/usr/bin/python3 "$here/lazy.py" feed & p=$!; W=$($D find --title Feed --timeout 10)
# what is found is clicked, and the app says which entry that was
seek(){ out=$($D scroll --id "$W" --to "$1" 2>&1); xy=$(sed -n 's/^FOUND.* at \([0-9]*\),\([0-9]*\) .*/--x \1 --y \2/p' <<<"$out"); [ -n "$xy" ] || { echo "$out"; return 1; }
  $D click --id "$W" $xy >/dev/null; sleep 0.2; [ "$(tail -1 feed)" = "entry $2" ] || { echo "$out"; tail -1 feed; return 1; }; }
ok "an entry that is not loaded yet is found"       'seek "Honey Moor" 32'
ok "the last one, after seven times loading more"   'seek "Lemon Reef" 96'
ok "one far above is found again"                   'seek "Cloud Hill" 3'
ok "one that is not there is said not to be"        '[[ $($D scroll --id "$W" --to "Zebra Moor" 2>&1) == *WORDS_NOT_SEEN* ]]'
kill $p
echo "$pass passed, $fail failed"; [ $fail = 0 ]

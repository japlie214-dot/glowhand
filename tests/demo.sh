#!/bin/bash
# "Show me what you can do": the made-up shop works, is on this computer only, and can be done as `hand demo` says. tests/virtual.sh tests/demo.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
if own_browser; then
  out=$($D demo 2>&1); url=$(grep -oE 'file://[^ "]+' <<<"$out" | head -1); page=${url#file://}
  ok "it says what to tell the person, and what to do"       '[[ $out == *"Tell the person first"*"Order lavender"*"24"*"Save it"* || $out == *"Tell the person first"*"24"*"draft"* ]] && [ -s "$page" ] || { echo "$out"; false; }'
  ok "the page asks nothing of any other computer"           '! grep -qiE "https?://|src=|@import|fetch\(|XMLHttp|<form [^>]*action" "$page"'
  $D begin "Order lavender for the garden club" >/dev/null; $D browser "$url" >/dev/null 2>&1; W=$($D find --title Bluebird --timeout 45); $D wait --id "$W" --text "Order for a garden club" --timeout 20 >/dev/null
  $D wait --id "$W" --text "No thanks" --timeout 20 >/dev/null; $D click --id "$W" --match "No thanks" >/dev/null
  $D fill --id "$W" "Contact name=Rosa Lind" "Item=Lavender" "Quantity=24" "Delivery day=Wednesday" "Note for the driver=Please ring the bell." --press "Review order" > out 2>&1
  $D wait --id "$W" --text "Save as draft" --timeout 20 >/dev/null; out=$($D click --id "$W" --match "Save as draft" 2>&1); $D wait --id "$W" --text "Draft saved" --timeout 10 > saved 2>&1; code=$?
  ok "the job can be done, and the draft is saved"           '[ $code = 0 ] && $D tree --id "$W" --match "Rosa Lind" --full | grep -q Rosa || { cat out saved; false; }'
  ok "a save on a page is not asked for a file"              '[[ $out == *CHANGED* && $out != *"no file"* ]] || { echo "$out"; false; }'
  $D end >/dev/null; $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  the demonstration (no Chromium-based browser is installed)"; fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

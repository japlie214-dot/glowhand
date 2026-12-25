#!/bin/bash
# `hand task` with tables from spreadsheet files, as different programs write them. tests/virtual.sh tests/tables.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
work=$HOME/tables; mkdir -p "$work"; cd "$work" || exit 1
python3 -I "$here/book.py" "$work" || exit 1
cat > card.sh <<'S'
#!/bin/bash
# task: Table cards
# ask who "Name" text
# ask day "Day" date = 2020-01-01
# ask post "Post code" optional
# ask loud "In capitals" yesno = no
set -eu
echo "$who|$day|$post|$loud" >> "$HOME/tables/calls"
S
$D task add card.sh >/dev/null 2>&1
both=$'Zoë & Söhne|2026-12-31|01234|yes\nBo|2027-01-01|0.3|no'
for f in office.xlsx office.ods; do
    rm -f calls; out=$($D task run table-cards --table "$f" --again all 2>&1); r=$?
    ok "$f: texts, days, post codes and yes as they are seen" '[ $r = 0 ] && [ "$(cat calls)" = "$both" ] || { echo "$out"; cat calls; false; }'
    ok "$f: its sheet and a hidden row are told of"  '[[ $out == *"NOTE 2 rows of the sheet \"People\", 1 of them hidden in the table"* || ( $f == *.ods && $out == *"NOTE 2 rows, 1 of them hidden in the table"* ) ]] || { echo "$out"; false; }'
    ok "$f: the results are a table beside it"       'grep -q "^Bo,2027-01-01,0.3,.*done" "${f%.*} - results.csv" || grep -q "^Bo,2027-01-01,0.3,.*done" "${f%.*} - results 2.csv" || { cat *results*; false; }'
done
rm -f calls; cp office.xlsx again.xlsx; out=$($D task run table-cards --table again.xlsx 2>&1)
ok "a copy knows what was done"                      '[[ $out == *NOTHING_LEFT* ]] && [ ! -e calls ] || { echo "$out"; false; }'
rm -f calls; out=$($D task run table-cards --table library.xlsx 2>&1)
ok "a file of a small library, counted from 1904"    '[ "$(cat calls)" = "Ann|2026-12-31||no" ] || { echo "$out"; cat calls; false; }'
rm -f calls; out=$($D task run table-cards --table fresh.xlsx 2>&1)
ok "what a formula gave is asked for, not made up"   '[[ $out == *BAD_ANSWERS*"row 1: Name is a formula, and its result is not in the file"*"row 3: Name is #DIV/0!"* ]] && [ ! -e calls ] || { echo "$out"; false; }'
out=$($D task run table-cards --table extra.xlsx 2>&1); r=$?
ok "one that no question needs does not matter"      '[ $r = 0 ] && grep -q "^Cy,,done\|^Cy,,\"done" "extra - results.csv" || { echo "$out"; cat "extra - results.csv"; false; }'
rm -f calls; printf 'Our customers;;\n\nName;Day\nDee;2026-05-01\n' > titled.csv; out=$($D task run table-cards --table titled.csv 2>&1)
ok "a CSV file with a title above the names"         '[ "$(cat calls)" = "Dee|2026-05-01||no" ] || { echo "$out"; false; }'
rm -f calls
for f in "locked.ods password" "cut.xlsx damaged" "old.xls old" "letter.docx spreadsheet"; do
    out=$($D task run table-cards --table "${f% *}" 2>&1)
    ok "${f% *} is refused, with what to do"         '[[ $out == *BAD_TABLE*"${f#* }"*CSV* ]] && [ ! -e calls ] || { echo "$out"; false; }'
done
for f in huge-rows.ods huge-spaces.ods huge-text.ods huge-right.xlsx huge-words.xlsx; do
    out=$(ulimit -v 3000000; timeout 20 $D task run table-cards --table "$f" --plan 2>&1)
    ok "$f, $(($(stat -c %s "$f") / 1000)) kB that claim to be huge: refused" '[[ $out == *BAD_TABLE*"more than"* ]] || { echo "$out" | head -5; false; }'
done
rm -f calls; printf 'Name;Post code\nN/A;1\n#N/A;2\nErr:501;#REF!\n' > words.csv; out=$($D task run table-cards --table words.csv 2>&1); r=$?
ok "in a CSV file #N/A is a word like any other"     '[ $r = 0 ] && [ "$(cut -d"|" -f1,3 calls | tr "\n" " ")" = "N/A|1 #N/A|2 Err:501|#REF! " ] || { echo "$out"; cat calls; false; }'
(~/.local/share/glowhand/hand task open table-cards > win.log 2>&1) & W=$($D find --title "Table cards" --timeout 20)
$D click --id "$W" --match "Do it for a whole table…" >/dev/null 2>&1; F=$($D find --title "A table, a row for each time" --timeout 10)
$D key --id "$F" --keys ctrl+l >/dev/null 2>&1; $D type --id "$F" --text "$work/office.xlsx" >/dev/null 2>&1; $D key --id "$F" --keys enter >/dev/null 2>&1; $D wait --id "$F" --closed --timeout 3 >/dev/null 2>&1 || $D click --id "$F" --match "Use it" >/dev/null 2>&1
$D wait --id "$W" --text "of the sheet" --timeout 10 >/dev/null 2>&1
ok "its window takes one, and tells of the sheet"    'x=$($D tree --id "$W" --full); [[ $x == *"2 of 2 rows are done"*"in the sheet “People”. 1 of them is hidden in the table"* ]] || { echo "$x"; cat win.log; false; }'
$D close --id "$W" >/dev/null 2>&1; $D end >/dev/null 2>&1
$D task remove table-cards >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

# What `hand page` makes of the pages in page.py, for any browser. Sourced by page.sh and firefox.sh: page_checks NAME DEVTOOLS_PORT
# Every page is open in a tab already; tabs are found by their address, as their order differs.
read_tab(){ local n; n=$($D page --port "$1" | awk -F'\t' -v u="/$2" 'substr($3, length($3) - length(u) + 1) == u {print $1; exit}'); $D page --port "$1" --tab "${n:-99}" 2>&1; }
has(){ local w; for w in "$@"; do grep -qF -- "$w" <<<"$out" || { echo "missing: $w"; echo "$out"; return 1; }; done; }
hasnt(){ local w; for w in "$@"; do ! grep -qF -- "$w" <<<"$out" || { echo "should not be there: $w"; echo "$out"; return 1; }; done; }
page_checks(){ local b=$1 port=$2 h
  out=$(read_tab $port late);   ok "$b: a page that fills itself in late is waited for"  'has "came late"'
  out=$(read_tab $port kinds)
  ok "$b: cells over several columns or rows keep the others in place" 'has "| wide |  | x |" "| tall | 1 | 2 |" "|  | 3 | 4 |"'
  ok "$b: code keeps its language"                        'has "\`\`\`rust" "\`\`\`shell"'
  ok "$b: a picture without words is mentioned"           'has "![picture without a description]"'
  ok "$b: links that are only an icon are there, once"    'has "[link without a name](http" "/cart)" "[Open settings](" "[upvote](" "[Blue chair](" "[![a dog]](" && [ "$(grep -o "/item)" <<<"$out" | wc -l)" = 1 ]'
  ok "$b: a price that is crossed out is shown as such"   'has "~~\$50~~ ~~\$40~~ \$30"'
  ok "$b: raised and lowered figures"                     'has "mc^2" "H_2O" "the 1st" "\$19^99"'
  ok "$b: a formula is read once, as it was written"      'has "sum \$x^2\$" && hasnt "x2" "unseen"'
  ok "$b: a frame of the same site is read"               'has "inside the frame"'
  out=$(read_tab $port hidden)
  for h in 1 2 3 4 5 6 7; do ok "$b: what the user cannot see is marked ($h)" "has '⟦unseen: HID$h⟧'"; done
  ok "$b: what is not shown at all is left out"           'hasnt GONE1 GONE2'
  ok "$b: characters nobody sees are gone"                'has "zerowidth, abcd, tagged"'
  h=$(sed -n '2s/.*until END \([0-9a-f]*\)).*/\1/p' <<<"$out")
  ok "$b: a page cannot pretend to be glowhand"           '[ ${#h} = 8 ] && [ "$(grep -cx "END $h" <<<"$out")" = 1 ] && has "[unseen: fake]" "END 00000000"'
  out=$(read_tab $port plain)
  ok "$b: nothing is called unseen that can be seen"      'has "White on a picture" "White on a drawn ground" "Gradient words" "Light on dark" "Unfolded" "Faint" "Far below" && hasnt "unseen"'
  out=$(read_tab $port robot);  ok "$b: a check for robots is left to the user, and the error is told" 'has "check for robots" "error 403"'
  out=$(read_tab $port empty);  ok "$b: an empty page is not passed off as read"  'has "no text so far"'
}

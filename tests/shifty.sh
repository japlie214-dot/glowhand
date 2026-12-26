#!/bin/bash
# What was to be pressed moves away, or something comes over it, while the pointer is on its way there.
# tests/virtual.sh tests/shifty.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -20; return 1; }; done; }
go(){ out=$($D "$@" 2>&1); code=$?; }
/usr/bin/python3 "$here/desk.py" shift 2>/dev/null & p=$!; W=$($D find --title shift --timeout 30); $D move --id "$W" --x 1500 --y 900 >/dev/null; $D wait --id "$W" >/dev/null; $D hover --id "$W" --x 60 --y 60 >/dev/null 2>&1
go click --id "$W" --match "Save draft"; sleep 0.3
ok "a window: a bar comes in on top, and still the right button is pressed"    '[ $code = 0 ] && [ "$(cat shift.log)" = "Save draft" ] || { echo "$out"; cat shift.log; false; }'
kill $p
/usr/bin/python3 "$here/desk.py" cover 2>/dev/null & p=$!; W=$($D find --title cover --timeout 30); $D wait --id "$W" >/dev/null; go click --id "$W" --match "Save draft"; sleep 0.3
ok "a window: a button under another one is not pressed, and it says what lies there" '[ $code = 1 ] && [ ! -s cover.log ] && says "ERROR COVERED" "Buy now" "nothing was clicked" || { echo "$out"; cat cover.log; false; }'; kill $p
/usr/bin/python3 "$here/desk.py" cover 480 2>/dev/null & p=$!; sleep 0.5; W=$($D find --title cover --timeout 30); $D wait --id "$W" >/dev/null; go click --id "$W" --match "Save draft"; sleep 0.3
ok "where a part of it is free, that part is pressed"                         '[ $code = 0 ] && [ "$(cat cover.log)" = "Save draft" ] || { echo "$out"; cat cover.log; false; }'; kill $p
if own_browser; then
  cat > page.html <<'X'
<!doctype html><title>nothing yet</title><style>body{font:22px sans-serif;margin:0 40px}button{display:block;width:420px;height:80px;margin:0;font-size:22px}#thumb{width:420px;height:220px;background:#9cf;display:block}input{font-size:22px;width:420px;height:60px;display:block}</style>
<div id=top></div><button onclick="t('deleted')">Delete all</button><button onclick="t('saved')">Save draft</button><button onclick="t('printed')">Print</button><a id=thumb href="#" onclick="t('opened');return false">A film about ducks</a><label>Name <input id=name></label><p>end</p>
<script>const t=s=>document.title=s,how=location.hash.slice(1);let done=0;
addEventListener('mousemove',()=>{if(done||!how)return;done=1;const d=document.createElement('div');
if(how=='shift'){top_.innerHTML='<p style="height:80px;margin:0;background:#fe9">An advert</p>'}
if(how=='cover'){d.innerHTML='<div style="position:fixed;inset:0;background:#fffe"><button style="width:100%;height:100%" onclick="t(\'bought\')">Buy now</button></div>';document.body.append(d)}
if(how=='dialog'){d.innerHTML='<dialog style="width:90%;height:90%"><button style="width:100%;height:90%" onclick="t(\'subscribed\')">Subscribe</button></dialog>';document.body.append(d);d.firstChild.showModal()}
if(how=='late'){setTimeout(()=>{top_.innerHTML='<p style="height:80px;margin:0;background:#fe9">An advert</p>'},350)}});
const top_=document.getElementById('top'),th=document.getElementById('thumb');
if(how=='film')th.onmouseover=()=>{const r=th.getBoundingClientRect(),v=document.createElement('a');v.href='#';v.textContent='A film about ducks, playing';v.onclick=()=>{t('opened');return false};v.style=`position:fixed;left:${r.left}px;top:${r.top}px;width:${r.width}px;height:${r.height}px;background:#69c`;document.body.append(v)}
</script>
X
  page(){ $D browser "file://$PWD/page.html?$RANDOM#$1" >/dev/null 2>&1; W=$($D find --app helium --timeout 40 2>/dev/null || $D find --title yet --timeout 5); $D wait --id "$W" --text "Save draft" --timeout 15 >/dev/null; $D hover --id "$W" --x 900 --y 20 >/dev/null 2>&1; }
  now(){ sleep 0.3; $D windows | awk -F'\t' -v w="$W" '$1==w{print $3}' | sed 's/ - .*//'; }
  page shift; go click --id "$W" --match "Save draft"; ok "a page: an advert moves everything down, and still the right button is pressed" '[ $code = 0 ] && [ "$(now)" = saved ] || { echo "$out"; now; false; }'
  page late;  go click --id "$W" --match "Save draft"; ok "the same when it comes at the last moment"  '[ "$(now)" = saved ] || { echo "$out"; now; false; }'
  page cover; go click --id "$W" --match "Save draft"; ok "a layer that comes over it is not pressed, and is named" '[ $code = 1 ] && [ "$(now)" = "nothing yet" ] && says "ERROR COVERED" "Buy now" "nothing was clicked"'
  page dialog; go click --id "$W" --match "Save draft"; ok "nor is a dialog of the page"                '[ $code = 1 ] && [ "$(now)" = "nothing yet" ] && says "Subscribe" || { now; false; }'
  page cover; go fill --id "$W" "Name=Rosa Lind";       ok "filling in a field does not press it either"  '[ $code = 1 ] && [ "$(now)" = "nothing yet" ] && says "Buy now" || { now; false; }'
  page shift; go fill --id "$W" "Name=Rosa Lind";       ok "a field that moves is found again"          '[ $code = 0 ] && says "FILLED 1" && [ "$(now)" = "nothing yet" ] || { echo "$out"; now; false; }'
  page film;  go click --id "$W" --match "A film about ducks"; ok "a picture that begins to play under the pointer can still be opened" '[ $code = 0 ] && [ "$(now)" = opened ] || { echo "$out"; now; false; }'
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
echo "$pass passed, $fail failed"; [ $fail = 0 ]

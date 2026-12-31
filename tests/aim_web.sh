#!/bin/bash
# The same in a page as aim.sh in windows: a press lands somewhere on a thing or on just the part that is asked for, and a drag and the wheel go by names.
# tests/virtual.sh tests/aim_web.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
$D begin >/dev/null
cat > web.html <<'H'
<!doctype html><meta charset=utf-8><title>aim web</title><body style="font:20px sans-serif;margin:30px"><p id=r>Only to read: honey and <a href="#no">wax</a> here</p>
<label>Letter <textarea id=t rows=4 cols=60>Dear Rosa, see you on Monday at ten.</textarea></label><br><label>Line <input id=i size=60 value="The quik brown fox"></label>
<div id=e contenteditable role=textbox aria-label=Editor style="border:1px solid;padding:8px"><p>One bee, two bees.</p><p>Three <b>bold</b> bees.</p></div>
<input type=range id=v aria-label=Volume min=0 max=100 value=10 style="width:400px"><div style="display:flex;gap:80px;margin:20px 0"><div id=c draggable=true role=button aria-label=Card style="width:120px;height:60px;background:#fc8">Card</div><div id=d role=button aria-label=Done style="width:220px;height:90px;background:#8cf">Done</div>
<div id=s role=listbox tabindex=0 aria-label=List style="height:90px;width:300px;overflow:auto;border:1px solid"><div style="height:3000px">long</div></div></div><pre id=o></pre><script>
let k=0,cl=0,dr='no';const $=x=>document.getElementById(x),s=()=>{if(!$('t').value||!$('i').value)cl=1;$('o').textContent='STATE '+btoa(unescape(encodeURIComponent(JSON.stringify({t:$('t').value,i:$('i').value,e:$('e').innerText.replace(/\n+/g,'|'),k,cl,dr,v:$('v').value,s:Math.round($('s').scrollTop),y:scrollY,h:location.hash}))))};
onkeydown=x=>{if(x.isTrusted&&x.key.length==1&&!x.ctrlKey)k++;s()};oninput=s;$('c').ondragstart=x=>x.dataTransfer.setData('text','card');$('d').ondragover=x=>x.preventDefault();$('d').ondrop=x=>{x.preventDefault();dr='dropped';s()};$('s').onscroll=s;s()</script>
H
if own_browser; then
  $D browser "file://$PWD/web.html" >/dev/null 2>&1; W=$($D find --title "aim web" --timeout 45); $D wait --id "$W" >/dev/null
  web(){ sleep 0.4; $D page --port "$port" --full 2>/dev/null | grep -oE 'STATE [A-Za-z0-9+/=]+' | cut -d" " -f2 | base64 -d | jq -r ".$1"; }
  out=$(for i in 1 2 3 4; do $D click --id "$W" --match Done; done 2>&1)
  ok "a page: somewhere on a thing"                                 '[ "$(grep -o "CLICKED .*" <<< "$out" | sort -u | wc -l)" -ge 3 ] || { echo "$out"; false; }'
  out=$($D drag --id "$W" --match Card --onto Done 2>&1)
  ok "a thing is dragged onto another one, both by name"           '[ "$(web dr)" = dropped ] || { echo "$out"; web ""; false; }'
  out=$($D click --id "$W" --match Volume --spot 75%,50% 2>&1)
  ok "a slider is pressed at three quarters of it"                 'v=$(web v); [ "$v" -ge 73 ] && [ "$v" -le 77 ] || { echo "$out"; web ""; false; }'
  out=$($D scroll --id "$W" --match List --amount -3 2>&1)
  ok "a list that is named is scrolled, and not the page round it" '[ "$(web s)" -gt 0 ] && [ "$(web y)" = 0 ] || { echo "$out"; web ""; false; }'
  $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

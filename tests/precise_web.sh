#!/bin/bash
# Precision in a page: words marked and changed by themselves, in fields and in an editor; and in a tab in the background.
# tests/virtual.sh tests/precise_web.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ [[ $out == *"$1"* ]]; }
$D begin >/dev/null
cat > web.html <<'H'
<!doctype html><meta charset=utf-8><title>precise web</title><body style="font:20px sans-serif;margin:30px"><p id=r>Only to read: honey and <a href="#no">wax</a> here</p>
<label>Letter <textarea id=t rows=4 cols=60>Dear Rosa, see you on Monday at ten.</textarea></label><br><label>Line <input id=i size=60 value="The quik brown fox"></label>
<div id=e contenteditable role=textbox aria-label=Editor style="border:1px solid;padding:8px"><p>One bee, two bees.</p><p>Three <b>bold</b> bees.</p></div>
<input type=range id=v aria-label=Volume min=0 max=100 value=10 style="width:400px"><div style="display:flex;gap:80px;margin:20px 0"><div id=c draggable=true role=button aria-label=Card style="width:120px;height:60px;background:#fc8">Card</div><div id=d role=button aria-label=Done style="width:220px;height:90px;background:#8cf">Done</div>
<div id=s role=listbox tabindex=0 aria-label=List style="height:90px;width:300px;overflow:auto;border:1px solid"><div style="height:3000px">long</div></div></div><pre id=o></pre><script>
let k=0,cl=0,dr='no';const $=x=>document.getElementById(x),s=()=>{if(!$('t').value||!$('i').value)cl=1;$('o').textContent='STATE '+btoa(unescape(encodeURIComponent(JSON.stringify({t:$('t').value,i:$('i').value,e:$('e').innerText.replace(/\n+/g,'|'),k,cl,dr,v:$('v').value,s:Math.round($('s').scrollTop),y:scrollY,h:location.hash}))))};
onkeydown=x=>{if(x.isTrusted&&x.key.length==1&&!x.ctrlKey)k++;s()};oninput=s;$('c').ondragstart=x=>x.dataTransfer.setData('text','card');$('d').ondragover=x=>x.preventDefault();$('d').ondrop=x=>{x.preventDefault();dr='dropped';s()};$('s').onscroll=s;s()</script>
H
if own_browser; then
  $D browser "file://$PWD/web.html" >/dev/null 2>&1; W=$($D find --title "precise web" --timeout 45); $D wait --id "$W" >/dev/null
  web(){ sleep 0.4; $D page --port "$port" --full 2>/dev/null | grep -oE 'STATE [A-Za-z0-9+/=]+' | cut -d" " -f2 | base64 -d | jq -r ".$1"; }
  out=$($D edit --id "$W" --words Monday --text Tuesday 2>&1; $D edit --id "$W" --words quik --text quick 2>&1; $D edit --id "$W" --words "two bees" --text "ten bees" 2>&1)
  ok "a page: a word in a letter, in a line and in an editor"      '[ "$(web t)" = "Dear Rosa, see you on Tuesday at ten." ] && [ "$(web i)" = "The quick brown fox" ] && [[ "$(web e)" == "One bee, ten bees."* ]] && [ "$(web k)" = 15 ] || { echo "$out"; web ""; false; }'
  out=$($D fill --id "$W" "Line=The quick red fox" 2>&1)
  ok "a page: a form field gets only the word that differs"        '[ "$(web i)" = "The quick red fox" ] && [ "$(web k)" = 18 ] && [ "$(web cl)" = 0 ] || { echo "$out"; web ""; false; }'
  out=$($D select --id "$W" --words "honey and" 2>&1)
  ok "a page: words that are only read are marked"                 'says SELECTED && [ "$(timeout 3 xclip -selection primary -o)" = "honey and" ] || { echo "$out"; false; }'
  out=$($D page --port "$port" --into Letter --words "at ten" --type "at nine" 2>&1)
  ok "words in a tab in the background are changed by themselves"  '[ "$(web t)" = "Dear Rosa, see you on Tuesday at nine." ] && says verified || { echo "$out"; web ""; false; }'
  out=$($D page --port "$port" --into Editor --words "bold bees" --type "big bees" 2>&1)
  ok "in an editor there too, over the edge of a bold word"        '[[ "$(web e)" == *"Three big bees."* ]] || { echo "$out"; web ""; false; }'
  out=$($D page --port "$port" --into Letter --words "Monday" --type "x" 2>&1)
  ok "words that are not there change nothing"                     'says WORDS_NOT_FOUND && [ "$(web t)" = "Dear Rosa, see you on Tuesday at nine." ] || { echo "$out"; web ""; false; }'
  $D close --id "$W" >/dev/null 2>&1
else echo "SKIP  the web page (no Chromium-based browser is installed)"; fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

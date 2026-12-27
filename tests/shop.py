#!/usr/bin/python3
"""A small shop on this computer, as slow and as pushy as real ones: a page that comes late, a window that jumps in while one writes, a check that
takes its time. What was saved is written to a file, so that a test can see what really arrived. usage: shop.py PORT FILE [seconds until the jumping window]"""
import http.server, sys, time
PORT, OUT, JUMP = int(sys.argv[1]), sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 6
PAGE = """<!doctype html><meta charset=utf-8><title>Bluebird Garden Shop: order</title><style>
body{font:18px sans-serif;margin:0;background:#fbfaf5;color:#234}header{background:#2a7d4f;color:#fff;padding:18px 40px;font-size:24px}main{margin:30px 40px;max-width:760px}
label{display:block;margin:16px 0 4px}input,select{font:18px sans-serif;padding:7px;width:360px;box-sizing:border-box}button{font:18px sans-serif;margin-top:22px;padding:10px 22px;background:#2a7d4f;color:#fff;border:0;border-radius:6px}
.spin{width:44px;height:44px;border:6px solid #ddd;border-top-color:#2a7d4f;border-radius:50%;animation:t 1s linear infinite;margin:30px}@keyframes t{to{transform:rotate(1turn)}}
dialog{border:0;border-radius:12px;padding:30px 40px;box-shadow:0 12px 60px #0006;font-size:20px}dialog::backdrop{background:#0007}dl{line-height:1.9}dt{float:left;width:180px;color:#678}</style>
<header>Bluebird Garden Shop</header><main id=m><div class=spin></div></main>
<dialog id=d><b>Ten per cent off your next order</b><p>Get our letter with what is in flower.</p><button id=yes>Subscribe</button> <button id=no style="background:#889">No thanks</button></dialog>
<script>const $=i=>document.getElementById(i),wait=s=>new Promise(r=>setTimeout(r,s*1000));$('no').onclick=()=>$('d').close();$('yes').onclick=()=>{fetch('/subscribed',{method:'POST'});$('d').close()};
const F=[['name','Contact name','<input id=name>'],['item','Item','<input id=item>'],['qty','Quantity','<input id=qty type=number min=1>'],['when','Delivery day','<select id=when><option value="">Choose a day<option>Monday<option>Wednesday<option>Friday</select>'],['note','Note for the driver','<input id=note>']];
(async()=>{await wait(2.5);$('m').innerHTML='<h2>Order for a club</h2>'+F.map(f=>`<label for=${f[0]}>${f[1]}</label>${f[2]}`).join('')+'<br><button id=go>Review order</button>';
setTimeout(()=>{$('d').showModal();const t=Date.now();while(Date.now()-t<%JAM%*1000);},%JUMP%*1000);
$('go').onclick=async()=>{const v=Object.fromEntries(F.map(f=>[f[1],$(f[0]).value]));$('m').innerHTML='<h2>Checking what is in stock</h2><div class=spin></div>';await wait(4);
$('m').innerHTML='<h2>Your order</h2><dl>'+Object.entries(v).map(([k,x])=>`<dt>${k}<dd>${x||'(empty)'}`).join('')+'</dl><button id=save>Save as draft</button> <button id=order>Order now</button>';
const send=k=>async()=>{const r=await fetch('/'+k,{method:'POST',body:JSON.stringify(v)});$('m').innerHTML=k=='draft'?'<h2>Draft saved</h2><p>Your number: GC-2041. Nothing is ordered yet.</p>':'<h2>Thank you for your order</h2>'};
$('save').onclick=send('draft');$('order').onclick=send('ordered')}})()</script>""".replace("%JUMP%", str(JUMP)).replace("%JAM%", str(float(sys.argv[4]) if len(sys.argv) > 4 else 0))
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        time.sleep(1.5 if self.path == "/" else 0)
        self.send_response(200 if self.path == "/" else 404); self.send_header("Content-Type", "text/html; charset=utf-8"); self.end_headers()
        if self.path == "/": self.wfile.write(PAGE.encode())
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode()
        open(OUT, "a").write(self.path[1:] + " " + body + "\n"); self.send_response(200); self.end_headers()
    def log_message(self, *a): pass
http.server.ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()

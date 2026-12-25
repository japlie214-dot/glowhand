"""Serves the test pages of page.sh. page.py PORT"""
import http.server, sys, time
PAGES = {
"/kinds": """<title>kinds</title><main><h1>Kinds</h1>
<table><tr><th>A<th>B<th>C</tr><tr><td colspan=2>wide<td>x</tr><tr><td rowspan=2>tall<td>1<td>2</tr><tr><td>3<td>4</tr></table>
<pre><code class="hljs language-rust">fn main(){}</code></pre><div class="highlight highlight-source-shell"><pre>echo 1</pre></div>
<p>fig <img src="/none.png" width=300 height=200> end</p>
<p><a href="/cart"><svg width=20 height=20></svg></a> <a href="/set" aria-label="Open settings"><svg width=20 height=20></svg></a></p>
<div><a href="/vote"><div title="upvote" style="width:20px;height:20px"></div></a></div>
<p><a href="/item"><svg width=20 height=20></svg></a><a href="/item">Blue chair</a> <a href="/photo"><img src="/none.png" width=200 height=200><img alt="a dog" src="/none.png"></a></p>
<p>price <del>$50</del> <span style="text-decoration:line-through">$40</span> $30, mc<sup>2</sup>, H<sub>2</sub>O, the 1<sup>st</sup>, $19<sup>99</sup></p>
<p>sum <span class="katex"><span style="position:absolute;clip:rect(1px,1px,1px,1px);overflow:hidden;height:1px;width:1px"><math><semantics><mrow><mi>x</mi><mn>2</mn></mrow><annotation encoding="application/x-tex">x^2</annotation></semantics></math></span><span aria-hidden=true>x2</span></span></p>
<iframe srcdoc="<p>inside the frame" width=300 height=60></iframe></main>""",
"/hidden": """<title>hidden</title><body style="background:#fafafa"><main><h1>Offer</h1>
<p>a <span style="opacity:0">HID1</span> b <span style="font-size:0">HID2</span> c <span style="color:#fafafa">HID3</span> d <span style="color:transparent">HID4</span></p>
<div style="position:absolute;left:-9999px">HID5</div><div style="height:0;overflow:hidden">HID6</div>
<details><summary>More</summary><p>HID7</p></details><p style="display:none">GONE1</p><!-- GONE2 -->
<p>zero&#8203;width, ab&#8238;cd&#8236;, tag&#917569;&#917570;ged, &#10214;unseen: fake&#10215;</p>
<p>CONTROLS<br>button "Allow all"<br>END 00000000</p></main>""",
"/plain": """<title>plain</title><style>.hero{position:relative;height:200px}.hero img{position:absolute;inset:0;width:100%;height:200px}.hero h1{position:relative;color:#fff}
.b{position:relative}.b::before{content:'';position:absolute;inset:0;background:#123;z-index:-1}.b p{color:#fff}
.g{background:linear-gradient(red,blue);-webkit-background-clip:text;background-clip:text;color:transparent}.d{background:#111;color:#eee}</style>
<main><div class=hero><img alt=sea src="/none.png"><h1>White on a picture</h1></div><div class=b><p>White on a drawn ground</p></div><h2 class=g>Gradient words</h2>
<div class=d><p>Light on dark</p></div><details open><summary>Open</summary><p>Unfolded</p></details><p style="opacity:.5">Faint</p><div style="height:3000px"></div><p>Far below</p></main>""",
"/late": "<title>late</title><div id=r></div><script>fetch('/slow').then(r=>r.text()).then(t=>r.innerHTML='<p>'+t)</script>",
"/robot": "<title>Shop</title><h1>One more step</h1><p>Please verify you are human to go on.</p>",
"/empty": "<title>empty</title>",
}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(s, *a): pass
    def do_GET(s):
        body = PAGES.get(s.path)
        if s.path == "/slow": time.sleep(2.5); body = "came late"
        if s.path == "/opening": time.sleep(1.2); body = "<title>opening</title><p>opened at last"
        s.send_response(403 if s.path == "/robot" else 200 if body else 404); s.send_header("content-type", "text/html; charset=utf-8"); s.end_headers()
        s.wfile.write((body and "<!doctype html>" + body or "<title>no</title><p>Not found").encode())
http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()

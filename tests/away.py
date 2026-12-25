"""Serves the pages of away.sh. away.py PORT"""
import http.server, sys, time
asked = {}
def shop(n): return f"<title>Shop</title><nav>Menu {n}</nav><main><h1>Blue chair</h1><p>Price ${50 - n}</p>" + ("<p>In stock</p><p>Delivery</p>" if n < 2 else "<p>Delivery</p><p>Sold out</p>") + "</main>"
PAGES = {
    "/front": "<title>Mine</title><h1>What the person reads</h1><p>and a link <a href=/lines>here</a></p>",
    "/wide": "<title>Wide</title><style>@media (max-width:900px){.w{display:none}}</style><p class=w>only on a wide window</p><p id=v></p><script>v.textContent='width '+innerWidth</script>",
    "/box": "<title>Box</title><script>alert('stop'); if (confirm('sure?')) document.title='Yes'; prompt('name')</script><p>after the boxes</p>",
    "/inner": "<title>Inner</title><p>a page with a file in it</p><iframe src=/zip></iframe>",
    "/then": "<title>Then</title><p>starts by itself</p><script>setTimeout(()=>location.href='/zip',50)</script>",
    "/lines": "<title>Lines</title><p>one</p><p>two</p><ul><li>three<li>four</ul>",
}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(s, *a): pass
    def do_GET(s):
        p = s.path; code, head, body = 200, {"Content-Type": "text/html"}, PAGES.get(p, "")
        n = asked[p] = asked.get(p, -1) + 1
        if p == "/shop": body = shop(n) if n != 2 else "<title>Error</title><p>try later</p>"; code = 200 if n != 2 else 503
        elif p == "/late": time.sleep(6); body = "<title>Late</title><p>here at last</p>"
        elif p == "/zip": head = {"Content-Type": "application/zip", "Content-Disposition": "attachment; filename=away.zip"}; body = "PK"
        elif p == "/moved": code, head = 302, {"Location": "/zip"}
        elif p == "/hop": code, head = 302, {"Location": "/lines"}
        elif p == "/login": code, head, body = 401, {"WWW-Authenticate": 'Basic realm="x"', "Content-Type": "text/html"}, "<title>No</title><p>sign in first</p>"
        elif not body: code, body = 404, "<title>Not here</title><p>no such page</p>"
        s.send_response(code)
        for k, v in head.items(): s.send_header(k, v)
        s.send_header("Content-Length", str(len(body))); s.end_headers(); s.wfile.write(body.encode())
http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()

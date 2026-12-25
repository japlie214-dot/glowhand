"""A small site that writes down how each page was asked for: address.py PORT LOG."""
import sys, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
port, log = int(sys.argv[1]), open(sys.argv[2], "a", buffering=1)
words = "".join(f"<p>Line {i} of a long page</p>" for i in range(120))
pages = {
    "/": "<title>Front page</title><p><a href='/near'>The near page</a></p><p style='position:relative'><a href='/covered'>Covered</a><span style='position:absolute;inset:0;background:#eee'>over it</span></p>"
         f"<p><a href='/dead' onclick='event.preventDefault()'>Goes nowhere</a></p>{words}<p><a href='/deep#part'>The deep page</a></p>{words}",
    "/bare": "<p>a page without a title</p>",
}
class Site(BaseHTTPRequestHandler):
    def do_GET(self):
        path = self.path.split("?")[0]
        if path != "/favicon.ico": print("GET", self.path, "from", self.headers.get("Referer", "nowhere"), file=log)
        if path == "/slow": time.sleep(12)
        body = pages.get(path, f"<title>Page {path[1:]}</title><h1>{path[1:]}</h1><p>text of {path[1:]}</p>").encode()
        self.send_response(200); self.send_header("Content-Type", "text/html"); self.send_header("Content-Length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def log_message(self, *a): pass
ThreadingHTTPServer(("127.0.0.1", port), Site).serve_forever()

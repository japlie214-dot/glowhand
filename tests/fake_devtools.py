#!/usr/bin/python3
"""A stand-in for a browser's DevTools port: one tab, always the same page. usage: fake_devtools.py PORTFILE"""
import json, socket, sys
s = socket.socket(); s.bind(("127.0.0.1", 0)); s.listen(); port = s.getsockname()[1]
open(sys.argv[1], "w").write(str(port))
page = {"title": "Fake", "url": "http://x/", "text": "hello from the page " * 20, "note": "", "controls": ['button "Go"']}
while True:
    c, _ = s.accept(); head = b""
    while not head.endswith(b"\r\n\r\n"): head += c.recv(1)
    if b"/json/list" in head:
        body = json.dumps([{"type": "page", "title": "Fake", "url": "http://x/", "webSocketDebuggerUrl": "ws://evil.example:1/devtools/page/1"}]).encode()
        c.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: %d\r\n\r\n" % len(body) + body)
    else:
        c.sendall(b"HTTP/1.1 101 Switching\r\n\r\n")
        while len(h := c.recv(2, socket.MSG_WAITALL)) == 2:
            n = h[1] & 127
            if n > 125: n = int.from_bytes(c.recv(2 if n == 126 else 8, socket.MSG_WAITALL), "big")
            mask = c.recv(4, socket.MSG_WAITALL); data = bytes(b ^ mask[i % 4] for i, b in enumerate(c.recv(n, socket.MSG_WAITALL)))
            if h[0] & 15 != 1: break
            q = json.loads(data); e = q["params"]["expression"]
            value = page["url"] if e == "JSON.stringify(location.href)" else "complete 400 http://x/" if "readyState" in e and len(e) < 300 else page
            out = json.dumps({"id": q["id"], "result": {"result": {"value": json.dumps(value)}}}).encode()
            c.sendall(bytes([0x81, 126]) + len(out).to_bytes(2, "big") + out)
    c.close()

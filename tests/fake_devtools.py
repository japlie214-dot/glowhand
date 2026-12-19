#!/usr/bin/python3
"""A stand-in for a browser's DevTools port: one tab, one answer. usage: fake_devtools.py PORTFILE"""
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
        h = c.recv(2, socket.MSG_WAITALL); n = int.from_bytes(c.recv(2, socket.MSG_WAITALL), "big"); c.recv(4 + n, socket.MSG_WAITALL)
        out = json.dumps({"id": 1, "result": {"result": {"value": json.dumps(page)}}}).encode()
        c.sendall(bytes([0x81, 126]) + len(out).to_bytes(2, "big") + out)
    c.close()

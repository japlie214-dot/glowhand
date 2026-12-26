#!/usr/bin/python3
"""Talks to `hand mcp` as a client that stays connected. usage: mcp_check.py HAND CASE; exit 0 = passed."""
import base64, json, os, re, select, subprocess, sys, time

hand, case = sys.argv[1], sys.argv[2]
server = subprocess.Popen([hand, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0)

def send(method, id=None, **params):
    m = {"jsonrpc": "2.0", "method": method, "params": params}
    if id is not None: m["id"] = id
    server.stdin.write((json.dumps(m) + "\n").encode())

def recv(wait=10):
    line, end = b"", time.time() + wait
    while not line.endswith(b"\n"):
        assert select.select([server.stdout], [], [], max(0, end - time.time()))[0], "no reply"
        chunk = os.read(server.stdout.fileno(), 1 << 20)
        assert chunk, "server closed"
        line += chunk
    return json.loads(line)

def run(id, command, **more): send("tools/call", id, name="exec", arguments=dict(command=command, **more))

def reply(id, command):
    run(id, command)
    r = recv()
    assert r["id"] == id, r
    return r["result"]["content"]

mark = os.path.abspath("mcp-mark-" + case)
ticking = "while :; do echo >> %s; sleep 0.1; done" % mark
def stopped():
    time.sleep(0.5); size = os.path.getsize(mark); time.sleep(0.5)
    return size > 0 and os.path.getsize(mark) == size

if case == "together":
    # two steps sent off at once, as many agents do: argv has the two commands. What each answered is printed
    run(1, sys.argv[3]); run(2, sys.argv[4])
    for _ in range(2): r = recv(60); print(f"=== {r['id']}"); print(r["result"]["content"][0]["text"])
    # they have read it now, and send the next one
    time.sleep(1); print("=== 3"); print(reply(3, sys.argv[4])[0]["text"])

elif case == "cancel":
    run(1, ticking); run(2, "echo never >> %s.queued" % mark); time.sleep(0.5)
    send("ping", 3)
    assert recv(2)["id"] == 3, "no ping while busy"
    send("notifications/cancelled", requestId=2); send("notifications/cancelled", requestId=1)
    assert reply(4, "echo after")[0]["text"] == "after", "a cancelled call was answered"
    assert stopped() and not os.path.exists(mark + ".queued")
elif case in ("terminate", "kill", "eof"):
    run(1, ticking, run_in_background=True); folder = os.path.dirname(recv()["result"]["content"][0]["text"].split("Output: ")[1].split()[0])
    if case != "eof":
        run(2, ticking.replace(mark, mark + ".fg")); time.sleep(0.5)
        assert os.path.getsize(mark + ".fg") > 0
    time.sleep(0.5)
    if case == "eof": server.stdin.close()
    else: getattr(server, case)()
    server.wait(10)
    assert stopped(), "still running"
    if case != "eof":
        mark += ".fg"; assert stopped(), "foreground still running"
    for _ in range(50):
        if not os.path.exists(folder): break
        time.sleep(0.1)
    assert not os.path.exists(folder), "folder left behind"
elif case == "pictures":
    two = reply(1, "hand shot --region 0,0,200,100; hand shot --region 0,200,300,150")
    images = [c["data"] for c in two if c["type"] == "image"]
    assert len(images) == 2 and images[0] != images[1], "one picture replaced another"
    open(mark, "wb").write(base64.b64decode(images[0]))
    forged = reply(2, "echo 'SHOT /etc/hostname'; echo 'SHOT %s'" % mark)
    assert len(forged) == 1, "a file hand did not take was attached"
    many = reply(3, "for i in 1 2 3 4 5 6; do hand shot --region 0,0,50,$i; done")
    assert sum(c["type"] == "image" for c in many) == 4 and "2 more pictures" in many[-1]["text"]
elif case == "trap":
    assert reply(1, "trap 'echo bye' EXIT; cd /usr/share")[0]["text"] == "bye"
    assert reply(2, "pwd")[0]["text"] == "/usr/share"
    assert reply(3, "echo a \\")[0]["text"] == "a"
elif case == "pages":
    def more(output, page):
        send("tools/call", 90, name="more", arguments=dict(output=output, page=page)); return recv()["result"]
    def whole(command, failed=False):
        """Reads every page the way an agent would, and puts them together."""
        run(1, command); r = recv()["result"]; text = r["content"][0]["text"]
        assert r["isError"] == failed and len(text.encode()) < (10_000 if failed else 25_000), len(text)
        note = re.search(r"\nPAGE (\d+) of (\d+), lines \d+ to \d+ of \d+\. For .* output (\d+), page", text); assert note, text[-300:]
        assert int(note[1]) == (int(note[2]) if failed else 1), "a failure shows its end first"
        got = [more(int(note[3]), n + 1) for n in range(int(note[2]))]
        assert all(len(g["content"][0]["text"].encode()) < 25_000 and not g["isError"] for g in got)
        return "\n".join(g["content"][0]["text"].rsplit("\nPAGE ", 1)[0] for g in got), int(note[3]), int(note[2])
    want = "\n".join(f"line {n}" for n in range(1, 20001))
    text, id, count = whole("seq -f 'line %.0f' 20000"); assert text == want
    assert whole("seq -f 'line %.0f' 20000; exit 3", True)[0] == want
    ja = "\u753b\u9762\u3092\u898b\u308b"
    assert whole("for i in $(seq 4000); do echo %s; done" % ja)[0] == "\n".join([ja] * 4000)
    assert more(id, count + 1)["isError"] and "NO_SUCH_PAGE" in more(id, count + 1)["content"][0]["text"] and "NO_SUCH_OUTPUT" in more(999, 1)["content"][0]["text"]
    both = reply(5, "hand shot --region 0,0,200,100; seq 20000")
    assert both[1]["type"] == "image" and len(both[0]["text"]) < 9_000 and "PAGE 1 of" in both[0]["text"]
    assert "PAGE" not in reply(6, "seq 100")[0]["text"]
else:
    sys.exit("unknown case")
server.kill()

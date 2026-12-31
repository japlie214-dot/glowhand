#!/usr/bin/python3
"""An agent that is stopped or goes away in the middle, as Claude Code does it over MCP. stopped_agent.py HAND WINDOW CASE; prints what became of the screen"""
import json, os, signal, subprocess, sys, time
hand, w, case = sys.argv[1:4]; state = os.path.join(os.environ["XDG_RUNTIME_DIR"], "glowhand")
def there(n): return os.path.exists(os.path.join(state, n))
def field(): return subprocess.run([hand, "tree", "--id", w, "--full"], capture_output=True, text=True).stdout
def glows(): return subprocess.run(["xwininfo", "-root", "-tree"], capture_output=True, text=True).stdout.count('"glowhand-glow"')
server = subprocess.Popen([hand, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
def send(m, id=None, **p): server.stdin.write(json.dumps({"jsonrpc": "2.0", "method": m, "params": p, **({"id": id} if id else {})}) + "\n")
def run(id, c): send("tools/call", id, name="exec", arguments={"command": c, "description": "Writing a long text"})
run(1, "hand begin 'A long text' >/dev/null; echo ready"); assert "ready" in server.stdout.readline(); print("held", there("hold") and glows() > 0)
if case in ("typing", "another"):
    run(2, f"hand click --id {w} --match Title >/dev/null; hand type --id {w} --text '{'word ' * 40}'; hand type --id {w} --text 'AFTERWARDS'"); time.sleep(3)
    if case == "another":
        # with a server of its own, which stays
        second = subprocess.Popen([hand, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        second.stdin.write(json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "exec", "arguments": {"command": "hand begin 'Something else' >/dev/null; echo ready"}}}) + "\n")
        assert "ready" in second.stdout.readline()
    send("notifications/cancelled", requestId=2)
elif case == "closed": server.stdin.close()
elif case == "killed": server.send_signal(signal.SIGKILL)
t = time.time()
while there("hold") and time.time() - t < 5: time.sleep(0.05)
print("let go", not there("hold"))
a = field()
while glows() and time.time() - t < 10: time.sleep(0.1)
print("dark", not glows()); b = field(); print("still", a == b and "AFTERWARDS" not in b)

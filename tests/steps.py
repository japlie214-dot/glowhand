#!/usr/bin/python3
"""An agent that works through the MCP tool: each line of the file is one call, {"description":…, "next":…, "command":…, "think": seconds before it}.
usage: steps.py HAND FILE"""
import json, os, subprocess, sys, time
p = subprocess.Popen([sys.argv[1], "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
n = 0
def call(method, params):
    global n
    n += 1
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}) + "\n"); p.stdin.flush()
    return json.loads(p.stdout.readline())
call("initialize", {"protocolVersion": "2025-06-18", "clientInfo": {"name": "claude-code"}})
for line in open(sys.argv[2]):
    s = json.loads(line)
    time.sleep(s.pop("think", 0))
    r = call("tools/call", {"name": "exec", "arguments": s})
    print(">", s.get("description"), flush=True); print("\n".join(c.get("text", "") for c in r["result"]["content"]), flush=True)
# with HAND_STAYS it is still there after the last step, until somebody takes that file away
stays = os.environ.get("HAND_STAYS")
if stays:
    open(stays, "w").close()
    for _ in range(600):
        if not os.path.exists(stays): break
        time.sleep(0.1)
p.stdin.close(); p.wait()

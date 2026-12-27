#!/usr/bin/python3
"""Speaks as Claude Code does with a program (`-p --input-format stream-json`), for the tests. What it was started with and what it heard is in $FAKE_LOG."""
import json, os, sys, threading, time, uuid
log = open(os.path.join(os.environ["HOME"], "fake.log"), "a", buffering=1); a = sys.argv[1:]; log.write("START " + " ".join(a) + "\n")
s = a[a.index("--resume") + 1] if "--resume" in a else str(uuid.uuid4()); gone = threading.Event(); answers = {}
# how long the conversation is outlives this program, as the real one reads it from its record
held = os.path.join(os.environ["HOME"], "fake.size"); size = int(open(held).read()) if "--resume" in a and os.path.exists(held) else 30000
def out(**o): print(json.dumps({**o, "session_id": s}), flush=True)
def words(t):
    out(type="stream_event", event={"type": "content_block_start", "content_block": {"type": "text", "text": ""}})
    for w in t.split(" "):
        if gone.is_set(): return
        out(type="stream_event", event={"type": "content_block_delta", "delta": {"type": "text_delta", "text": w + " "}}); time.sleep(0.03)
    out(type="assistant", message={"content": [{"type": "text", "text": t}], "usage": {"input_tokens": size, "output_tokens": 5}})
def tool(name, i): out(type="assistant", message={"content": [{"type": "tool_use", "id": "t1", "name": name, "input": i}], "usage": {"input_tokens": size}})
def ask(name, i):
    r = str(uuid.uuid4()); tool(name, i); answers[r] = [threading.Event(), None]; out(type="control_request", request_id=r, request={"subtype": "can_use_tool", "tool_name": name, "input": i})
    while not answers[r][0].wait(0.1):
        if gone.is_set(): return None
    return answers[r][1]
def turn(t):
    global size
    gone.clear(); out(type="system", subtype="init")
    if t == "/compact": time.sleep(0.5); size = 9000; out(type="system", subtype="compact_boundary", compact_metadata={"post_tokens": 9000})
    elif "long" in t: size = 150000; words("That was a lot to read.")
    elif "delete" in t:
        r = ask("Bash", {"command": "rm old.txt", "description": "Delete old.txt"}); words("Deleted." if r and r["behavior"] == "allow" else "Then I leave it.")
    elif "which" in t:
        r = ask("AskUserQuestion", {"questions": [{"question": "Which Budi?", "options": [{"label": "Budi Santoso", "description": "from work"}, {"label": "Budi Hartono", "description": "from the club"}]}]}); words("You said " + json.dumps(r["updatedInput"]["answers"]) if r else "")
    elif "table" in t: words("| Bird | Weight |\n|---|---|\n| House sparrow | about 30 g |\n\nThis is *simple*. See https://example.org/a_b?x=1&y=2.")
    elif "slow" in t:
        tool("Bash", {"command": "sleep 60", "description": "Sorting the pictures"})
        while not gone.wait(0.1): pass
    elif "break" in t: out(type="result", subtype="error", is_error=True, result="The limit is reached until 3 pm."); return
    else: words("**Done.** Your list has `three` things:\n- milk\n- bread & butter\n- six eggs <fresh>")
    open(held, "w").write(str(size)); out(type="result", subtype="success", is_error=False, result="")
for l in sys.stdin:
    log.write("HEARD " + l); o = json.loads(l)
    if o["type"] == "user": threading.Thread(target=turn, args=(o["message"]["content"],), daemon=True).start()
    elif o["type"] == "control_request" and o["request"]["subtype"] == "interrupt": gone.set()
    elif o["type"] == "control_request": out(type="control_response", response={"subtype": "success", "request_id": o["request_id"], "response": {"totalTokens": size} if o["request"]["subtype"] == "get_context_usage" else {}})
    elif o["type"] == "control_response": r = o["response"]; answers[r["request_id"]][1] = r["response"]; answers[r["request_id"]][0].set()
log.write("END\n")

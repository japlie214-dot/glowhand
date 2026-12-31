#!/usr/bin/python3
"""Speaks as Claude Code does with a program (`-p --input-format stream-json`), for the tests. What it was started with and what it heard is in $FAKE_LOG."""
import json, os, subprocess, sys, threading, time, uuid
log = open(os.path.join(os.environ["HOME"], "fake.log"), "a", buffering=1); a = sys.argv[1:]; log.write("START " + " ".join(a).replace("\n", " ") + "\n")
s = a[a.index("--resume") + 1] if "--resume" in a else str(uuid.uuid4()); gone = threading.Event(); answers = {}; at_work = threading.Lock(); waiting = {}
# how long the conversation is outlives this program, as the real one reads it from its record
held = os.path.join(os.environ["HOME"], "fake.size"); size = int(open(held).read()) if "--resume" in a and os.path.exists(held) else 30000
# what the real one answered to the same questions, recorded with real_claude.py
real = {(o["request"]["subtype"], o["response"]["response"].get("cancelled")): o["response"]["response"] for o in map(json.loads, open(os.path.join(os.path.dirname(os.path.realpath(__file__)), "real_claude.jsonl"))) if "request" in o}
def answer(o, r): out(type="control_response", response={"subtype": "success", "request_id": o["request_id"], "response": r})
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
    # words, and pictures with them
    if isinstance(t, list): t = "\n".join(c["text"] for c in t if c["type"] == "text")
    if t.startswith("(My screen"): t = t.split("\n", 1)[1]
    if t.startswith("/compact"): time.sleep(float(os.environ.get("FAKE_SLOW") or 0.5)); size = 9000; log.write("SHORTER\n"); out(type="system", subtype="compact_boundary", compact_metadata={"post_tokens": 9000})
    elif "long" in t: size = 150000; words("That was a lot to read.")
    elif "delete" in t:
        r = ask("Bash", {"command": "rm old.txt", "description": "Delete old.txt"}); words("Deleted." if r and r["behavior"] == "allow" else "Then I leave it.")
    elif "peek" in t:
        r = ask("mcp__hand__exec", {"command": "hand windows; hand tree --id 5 | head -3", "description": "Looking at the screen"}); words("I looked." if r and r["behavior"] == "allow" else "I may not look.")
    elif "press" in t:
        r = ask("mcp__hand__exec", {"command": "hand windows; hand click --id 5 --match Save", "description": "Pressing Save"}); words("Pressed." if r and r["behavior"] == "allow" else "Then I do not press.")
    elif "draft" in t:
        # a job of its own on the screen, as the test has written it down
        tool("mcp__hand__exec", {"command": "hand click", "description": "Writing the draft"}); subprocess.run(["bash", os.path.join(os.environ["HOME"], "fake.job")]); words("The draft is there.")
    elif "hold on" in t:
        # its hands have the screen, and it thinks before the next step
        tool("mcp__hand__exec", {"command": "hand begin", "description": "Looking at the plan"}); subprocess.run(["bash", os.path.join(os.environ["HOME"], "fake.job")]); words("Now I think.")
        while not gone.wait(0.1): pass
    elif "which" in t:
        r = ask("AskUserQuestion", {"questions": [{"question": "Which Budi?", "options": [{"label": "Budi Santoso", "description": "from work"}, {"label": "Budi Hartono", "description": "from the club"}]}]}); words("You said " + json.dumps(r["updatedInput"]["answers"]) if r else "")
    elif "table" in t: words("| Bird | Weight |\n|---|---|\n| House sparrow | about 30 g |\n\nThis is *simple*. See https://example.org/a_b?x=1&y=2.")
    elif "slow" in t:
        tool("Bash", {"command": "sleep 60", "description": "Sorting the pictures"})
        while not gone.wait(0.1): pass
    elif "card" in t:
        tool("mcp__hand__exec", {"command": "hand click", "description": "Pressing the button"}); time.sleep(0.4)
        out(type="user", message={"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t1", "content": [{"type": "text", "text": 'ERROR THEY_SPOKE: the person says: "not that one, the \\"blue\\" one"\nDiagnosis: they wrote it'}]}]})
        time.sleep(0.4); words("The blue one, then.")
    elif "deaf" in t: time.sleep(600)
    elif "hush" in t: time.sleep(5); words("Here I am.")
    elif "think" in t: time.sleep(3); words("I have thought about it.")
    elif "break" in t: out(type="result", subtype="error", is_error=True, result="The limit is reached until 3 pm."); return
    else: words("**Done.** Your list has `three` things:\n- milk\n- bread & butter\n- six eggs <fresh>")
    open(held, "w").write(str(size)); out(type="result", subtype="success", is_error=False, result="")
def turns(k):
    # what comes while it works waits, and is begun with as soon as that is over, also when it was interrupted
    with at_work:
        if k in waiting: turn(waiting.pop(k))
for l in sys.stdin:
    log.write("HEARD " + l); o = json.loads(l)
    if o["type"] == "user": k = o.get("uuid") or str(uuid.uuid4()); waiting[k] = o["message"]["content"]; threading.Thread(target=turns, args=(k,), daemon=True).start()
    elif o["type"] == "control_request":
        what = o["request"]["subtype"]
        if what == "interrupt": gone.set(); answer(o, real[what, None])
        elif what == "cancel_async_message":
            k = o["request"]["message_uuid"]; r = real[what, waiting.pop(k, None) is not None]; answer(o, {**r, "message_uuid": k} if "message_uuid" in r else r)
        elif what == "get_context_usage": answer(o, {**real[what, None], "totalTokens": size, "maxTokens": 400000, "categories": [{"name": "System prompt", "tokens": 2600}, {"name": "Messages", "tokens": size - 2600}, {"name": "Free space", "tokens": 1}]})
        else: answer(o, {})
    elif o["type"] == "control_response": r = o["response"]; answers[r["request_id"]][1] = r["response"]; answers[r["request_id"]][0].set()
log.write("END\n")

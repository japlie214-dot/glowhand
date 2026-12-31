#!/usr/bin/python3
"""Asks the real Claude Code what Right Hand asks it, and writes down what it answers: tests/real_claude.jsonl, which the fake one of the tests answers from.
It needs a Claude Code that is signed in and costs a few cents, so no test runs it. After a new version of Claude Code:
    python3 tests/real_claude.py > new.jsonl && diff new.jsonl tests/real_claude.jsonl"""
import json, os, subprocess, sys, tempfile, time
READ, UNREAD = "00000000-0000-4000-8000-000000000001", "00000000-0000-4000-8000-000000000002"
env = {k: v for k, v in os.environ.items() if not k.startswith(("CLAUDE", "ANTHROPIC_PARENT", "HAND_"))}
p = subprocess.Popen(["claude", "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--model", "claude-haiku-5-5", "--effort", "low", "--tools", "Bash",
                      "--allowedTools", "Bash", "--strict-mcp-config", "--no-session-persistence"], cwd=tempfile.mkdtemp(), env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
def write(o): print(json.dumps(o), flush=True)
def send(o): p.stdin.write(json.dumps(o) + "\n"); p.stdin.flush()
def say(t, name): send({"type": "user", "uuid": name, "message": {"role": "user", "content": t}})
def until(that):
    for l in p.stdout:
        o = json.loads(l)
        if that(o): return o
    sys.exit("Claude Code ended before it answered")
def ask(what, why, **more):
    send({"type": "control_request", "request_id": what, "request": {"subtype": what, **more}})
    r = until(lambda o: o["type"] == "control_response" and o["response"]["request_id"] == what)["response"]
    if what == "get_context_usage": r["response"] = {**{k: r["response"][k] for k in ("totalTokens", "maxTokens")}, "categories": [{k: c[k] for k in ("name", "tokens")} for c in r["response"]["categories"]]}
    write({"why": why, "request": {"subtype": what, **more}, "response": r})
write({"version": subprocess.run(["claude", "--version"], capture_output=True, text=True).stdout.strip()})
say("Run `sleep 40` with Bash in the foreground, then say done.", READ)
until(lambda o: o["type"] == "assistant" and any(c["type"] == "tool_use" for c in o["message"]["content"]))
say("Then say goodbye.", UNREAD); time.sleep(1)
ask("cancel_async_message", "written while it works, not read yet", message_uuid=UNREAD)
ask("cancel_async_message", "it works on this one already", message_uuid=READ)
ask("interrupt", "the job itself")
until(lambda o: o["type"] == "result")
ask("get_context_usage", "after it")
# a second message while it answers the first: what is heard between the two answers
say("Count from 1 to 30 in words, one a line.", "00000000-0000-4000-8000-000000000003"); until(lambda o: o["type"] == "system" and o.get("subtype") == "init"); say("Say only: two.", "00000000-0000-4000-8000-000000000004")
order = []
while order.count("result") < 2:
    o = until(lambda o: o["type"] in ("result", "assistant") or o.get("subtype") == "init"); order.append(o["type"] if o["type"] != "system" else "init")
write({"why": "written while it answers another one", "order": [k for n, k in enumerate(order) if order[n - 1:n] != [k]]})
p.stdin.close()
try: said = [json.loads(l) for l in p.stdout]; p.wait(20)
except subprocess.TimeoutExpired: p.kill()
# the one that was taken back is not begun with
write({"why": "after the interruption", "turns begun": sum(o["type"] == "system" and o.get("subtype") == "init" for o in said), "answers": sum(o["type"] == "assistant" for o in said)})

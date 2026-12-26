#!/usr/bin/python3
"""Runs a command and holds its clipboard helper still, as a busy computer does. usage: late_helper.py WHICH SECONDS COMMAND...
WHICH: 1 is the helper that brings the text, 2 the one that puts the old clipboard back."""
import os, signal, subprocess, sys, time
which, secs = int(sys.argv[1]), float(sys.argv[2]); p = subprocess.Popen(sys.argv[3:]); met = []
while p.poll() is None:
    try: children = open(f"/proc/{p.pid}/task/{p.pid}/children").read().split()
    except OSError: break
    for c in children:
        try: helper = b"__clip" in open(f"/proc/{c}/cmdline", "rb").read()
        except OSError: continue
        if helper and c not in met:
            met.append(c)
            if len(met) == which:
                os.kill(int(c), signal.SIGSTOP); subprocess.Popen([sys.executable, "-c", f"import os,time;time.sleep({secs});os.kill({c},18)"], stderr=subprocess.DEVNULL)
print("held" if len(met) >= which else "never met"); sys.exit(p.returncode)

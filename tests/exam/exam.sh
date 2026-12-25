#!/bin/bash
# An exam for glowhand, taken by a small model that has nothing else: real tasks in real apps on private screens, each
# checked by a script. It costs usage, so it is not part of the suite.
#   tests/exam/exam.sh OUT NAME=FOLDER... [-- task... | -- hard]     FOLDER holds bin/hand and SKILL.md of one version
# Prints a line for each run, and a table. JOBS=5 at once, MODEL=haiku, TRIES=1
export EX=$(dirname "$(readlink -f "$0")"); export MODEL=${MODEL:-haiku}
# everything runs with /home read-only, so that nothing a model does can reach the user's own files
safe=(bwrap --dev-bind / / --ro-bind /home /home --die-with-parent --)
command -v bwrap >/dev/null || { echo "missing bwrap (sudo apt install bubblewrap)"; exit 1; }
if [ "$1" = --one ]; then   # on the private screen: OUT VERSION FOLDER TASK
  out=$2; version=$3; dir=$4; task=$5; H=$dir/bin/hand; mkdir -p ~/files; . "$EX/tasks.sh"
  "setup_$task"; env -0 > "$out.env"; touch "$out.up"
  for _ in $(seq 600); do [ -e "$out.done" ] && break; sleep 0.5; done
  A=$(cat "$out.answer"); if "check_$task" > "$out.check" 2>&1; then echo pass > "$out.result"; else echo fail > "$out.result"; fi
  $H shot --out "$out.png" --max-width 1200 >/dev/null 2>&1
  exit
fi
if [ "$1" = --run ]; then   # OUT VERSION FOLDER TASK
  out=$2; rm -f "$out".*
  HAND_SCREEN=2560x1600 "${safe[@]}" "$EX/../virtual.sh" "$EX/exam.sh" --one "$2" "$3" "$4" "$5" > "$out.screen" 2>&1 & screen=$!
  for _ in $(seq 180); do [ -e "$out.up" ] && break; sleep 0.5; done
  # without the screen the task would name a folder that does not exist, and the model would be blamed for it
  [ -s "$out.env" ] || { echo "$3 $5 not held: its screen did not start"; : > "$out.unheld"; kill $screen 2>/dev/null; exit; }
  printf '#!/bin/bash\nmapfile -d "" -t e < "%s"\ncd "$(printf "%%s\\n" "${e[@]}" | sed -n s/^HOME=//p)"; exec %s env -i "${e[@]}" "%s" mcp\n' "$out.env" "${safe[*]}" "$4/bin/hand" > "$out.mcp"; chmod +x "$out.mcp"
  # the task names folders of the private home, not of the real one
  private=$(tr '\0' '\n' < "$out.env" | sed -n 's/^HOME=//p')
  ask=$(HOME=$private bash -c '. "$1"; n=ask_$2; echo "${!n}"' _ "$EX/tasks.sh" "$5")
  start=$(date +%s)
  (cd "$(mktemp -d)" && timeout 270 claude -p "$ask

Work only through what is on the screen, as a person would: do not write, move or read files or settings with shell commands. When it is done, answer in one sentence." --model "$MODEL" --tools "" --allowedTools "mcp__hand" --strict-mcp-config \
    --mcp-config "{\"mcpServers\":{\"hand\":{\"command\":\"$out.mcp\"}}}" --setting-sources "" --no-session-persistence --append-system-prompt "$(cat "$4/SKILL.md")" --output-format stream-json --verbose < /dev/null > "$out.json" 2> "$out.err")
  /usr/bin/python3 - "$out" <<'PY'
import json, sys
o = sys.argv[1]; calls = []; last = ""; r = {}
for l in open(o + ".json"):
    try: e = json.loads(l)
    except ValueError: continue
    if e.get("type") == "assistant":
        for c in e["message"]["content"]:
            if c["type"] == "tool_use": calls.append(c["input"].get("command", c["name"]))
            if c["type"] == "text": last = c["text"]
    if e.get("type") == "result": r = e
open(o + ".answer", "w").write(r.get("result") or last); open(o + ".calls", "w").write("\n".join(calls))
u = r.get("usage", {})
open(o + ".nums", "w").write("%d %d" % (len(calls), sum(u.get(k, 0) for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens"))))
PY
  touch "$out.done"; took=$(( $(date +%s) - start )); wait $screen
  read -r calls tokens < "$out.nums"; echo "$3 $5 $(cat "$out.result" 2>/dev/null || echo fail) $calls calls $((tokens / 1000))k tokens ${took}s" | tee "$out.line"
  exit
fi
out=$(readlink -m "$1"); [[ $out == /tmp/* ]] || { echo "OUT must be under /tmp"; exit 1; }; shift; mkdir -p "$out"; . "$EX/tasks.sh"; versions=()
while [ $# -gt 0 ] && [ "$1" != -- ]; do versions+=("$1"); shift; done; [ "$1" = -- ] && { shift; TASKS="$*"; [ "$1" = hard ] && TASKS=$HARD; }
for n in $(seq "${TRIES:-1}"); do for t in $TASKS; do for v in "${versions[@]}"; do printf '%s\0%s\0%s\0%s\0' "$out/${v%%=*}-$t-$n" "${v%%=*}" "${v#*=}" "$t"; done; done; done | xargs -0 -n4 -P "${JOBS:-5}" "$EX/exam.sh" --run
echo; n=$(ls "$out"/*.unheld 2>/dev/null | wc -l); [ "$n" = 0 ] || echo "$n tries were not held, as their screen did not start: they are not in the counts"; cat "$out"/*.line | awk '{n[$1]++; p[$1]+=$3=="pass"; c[$1]+=$4; k[$1]+=$6; s[$1]+=$8} END {for (v in n) printf "%s: %d of %d done, %.1f calls, %.0fk tokens, %.0f s a task\n", v, p[v], n[v], c[v]/n[v], k[v]/n[v], s[v]/n[v]}'

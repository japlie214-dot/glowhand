# A pretend person for the recorder's tests: moves, rests and presses as people do. Sourced, after lib.sh.
to(){ local i X Y; read -r X Y < <(xdotool getmouselocation | sed -E 's/x:([0-9]+) y:([0-9]+).*/\1 \2/')
  for i in 1 2 3 4; do xdotool mousemove "$X" $((Y+($2-Y)*i/4)); sleep 0.03; done
  for i in 1 2 3 4; do xdotool mousemove $((X+($1-X)*i/4)) "$2"; sleep 0.03; done; sleep 0.35; }
press(){ xdotool mousedown "${1:-1}"; sleep 0.09; xdotool mouseup "${1:-1}"; sleep 0.5; }
at(){ $D tree --id "$1" --compact --match "$2" | grep -F "\"$2\"" | head -1 | sed -E 's/.*" ([0-9]+),([0-9]+).*/\1 \2/'; }
written(){ $D text --id "$1" --match "$2" | sed -E 's/.*" ([0-9]+),([0-9]+).*/\1 \2/' | head -1; }
# a person waits for what is not there yet
tap(){ local p i; for i in 1 2 3 4 5 6 7 8; do p=$(at "$1" "$2"); [ -n "$p" ] && break; sleep 0.3; done; [ -n "$p" ] || { echo "the person sees no $2"; return 1; }; to $p; press; }
keys(){ xdotool type --delay 60 "$1"; sleep 0.3; }
finish(){ to 1440 12; press; $D record wait --timeout 10; }   # the label at the top
quit(){ local p; for p in $(mine "$1"); do kill "$p"; done 2>/dev/null; sleep 0.7; }

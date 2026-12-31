#!/bin/bash
# Run the tests (or any command) on a private, invisible X screen with its own D-Bus, window manager and
# accessibility bus. Your own screen, pointer and clipboard are not touched.
# usage: tests/virtual.sh [command...]           default: the whole suite, its parts side by side
#        tests/virtual.sh --changed [COMMIT]     only the parts that try what differs from COMMIT (default: the last one); the whole suite is for a release
# Needs: xvfb dbus-x11 xfwm4 xfce4-panel at-spi2-core
here=$(dirname "$(readlink -f "$0")")
if [ $# = 0 ] || [ "$1" = --changed ]; then   # every part of the suite, each on its own screen, at the same time
  parts="real guarded stop stopped ask form questions writing writing_more card jump seized signs film theirs theirs_web turns place said noticed whose demo lateguest slowlist diary ready filmed ownsigns drawn killed vault shifty pushy sound more run forms record3 record blind terrain lazy choices follow framed framed4 task runs ported busy record2 record4 look firefox unseen slow notices page lists padded address long away tables hidden timer double hangs menus righthand pane panes keys aim aim_web precise precise_web talk unsent cutshort open_menu looks record5 stay stay_web stay_pane"
  if [ $# != 0 ]; then
    some= whole=; cd "$here/.." || exit 1
    for f in $(git diff --name-only "${2:-HEAD}" --; git ls-files -o --exclude-standard); do
      case $f in
        *.md|skills/*/bin/*|rust/Cargo.*|.claude-plugin/*|tests/parts) continue;;
        tests/*.sh) n=$(basename "$f" .sh); [[ " $parts " == *" $n "* ]] || { [ "$n" = virtual ] || whole="$whole $f"; n=; };;
        rust/src/*|tests/*.py) n=$(sed -n '/^#/d; s/: / : /p' "$here/parts" | awk -v f="$(basename "$f")" '{h=0; for(i=1;$i!=":";i++) if($i==f) h=1; if(h) {for(i++;i<=NF;i++) printf "%s ", $i}}'); [ -n "$n" ] || whole="$whole $f";;
        *) n=; whole="$whole $f";;
      esac; some="$some $n"
    done
    if [ -n "$whole" ]; then echo "The whole suite, as everything uses:$whole"
    else parts=$(printf '%s\n' $some | sort -u); [ -n "$parts" ] || { echo "Nothing differs that a test looks at."; exit 0; }; echo "Only what tries the changes:" $parts; fi
  fi
  out=$(mktemp -d)
  # a few at a time, the longest first: with all at once the pretend person's clicks come too late and tests fail for no fault.
  # The varied part gets a screen of a size picked at random as well
  size=$(shuf -n1 -e 1024x768 1280x800 1366x768 1600x900 1920x1080 2560x1440 2880x1800); some=$(($(nproc) * 2 / 3)); [ $some -ge 2 ] || some=2
  printf '%s\n' $parts |
    xargs -P "${HAND_JOBS:-$some}" -I{} bash -c 'd=${HAND_SCREEN:-2880x1800}; [ {} = terrain ] && d='"$size"'; s=$SECONDS; HAND_SCREEN=$d timeout -k 15 "${HAND_LIMIT:-600}" "$0" "$1/{}.sh" > "$2/{}"; [ -z "$HAND_TIMES" ] || echo "{} $((SECONDS-s)) s" >&2' "$0" "$here" "$out"
  # a part that did not get to its end counts as failed. One that hangs is stopped after ten minutes (HAND_LIMIT, in seconds);
  # the longest takes about two
  for f in "$out"/*; do grep -q 'passed, .* failed' "$f" || printf 'FAIL  the part "%s" did not run to its end\n0 passed, 1 failed\n' "$(basename "$f")" >> "$f"; done
  # one that failed beside the others is tried again by itself. It counts as failed all the same: whoever reads this decides
  bad=$(grep -l '^FAIL' "$out"/*); if [ -n "$bad" ] && [ "$(wc -w <<< "$bad")" -le 6 ]; then
    for f in $bad; do n=$(basename "$f"); again=$(timeout -k 15 "${HAND_LIMIT:-600}" "$0" "$here/$n.sh" | grep -a 'passed, .* failed' | tail -1); echo "AGAIN $n, by itself: ${again:-did not run to its end}"; done; fi
  grep -ahE '^(PASS|FAIL|SKIP)|ERROR' "$out"/*
  # what a failing part said besides, which tells why
  for f in $(grep -l '^FAIL' "$out"/*); do echo "--- $(basename "$f") said:"; grep -avE '^(PASS|SKIP)' "$f" | head -40; done
  cat "$out"/* | awk '/passed, .* failed/{p+=$1; f+=$3} END{printf "%d passed, %d failed\n", p, f; exit !(p>0 && f==0)}'
  rc=$?; rm -rf "$out"; exit $rc
fi
if [ "$1" != --inside ]; then
  for b in Xvfb dbus-run-session xfwm4; do command -v $b >/dev/null || { echo "missing $b (sudo apt install xvfb dbus-x11 xfwm4)"; exit 1; }; done
  box=$(mktemp -d); mkdir -p "$box/home" "$box/run"; chmod 700 "$box/run"
  # a run that is stopped halfway leaves nothing behind either, such as a second screen of its own
  left(){ local p; for p in $(pgrep -u "$(id -u)"); do [ "$p" != $$ ] && grep -qsF "=$box/" /proc/$p/environ && echo "$p"; done; }
  trap 'kill $xvfb $(left) 2>/dev/null; rm -rf "$box" 2>/dev/null' EXIT; trap 'exit 130' INT TERM
  exec 3>"$box/display"
  Xvfb -displayfd 3 -screen 0 ${HAND_SCREEN:-2880x1800}x24 -nolisten tcp >/dev/null 2>&1 & xvfb=$!
  for _ in $(seq 50); do [ -s "$box/display" ] && break; sleep 0.1; done
  [ -s "$box/display" ] || { echo "Xvfb did not start"; exit 1; }
  env -i PATH="$PATH" ${GLOWHAND_SEED:+GLOWHAND_SEED="$GLOWHAND_SEED"} LANG="${LANG:-C.UTF-8}" HOME="$box/home" XDG_RUNTIME_DIR="$box/run" DISPLAY=":$(cat "$box/display")" \
    GVFS_DISABLE_FUSE=1 XDG_SESSION_TYPE=x11 XDG_CURRENT_DESKTOP=XFCE GTK_MODULES=gail:atk-bridge LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo \
    dbus-run-session -- "$0" --inside "$@" 2>"${HAND_TEST_LOG:-/dev/null}"
  exit
fi
shift
xfwm4 --compositor=on >/dev/null 2>&1 &
xfce4-panel >/dev/null 2>&1 &
gsettings set org.gnome.desktop.interface toolkit-accessibility true 2>/dev/null
# file windows would start wsdd, which AppArmor lets nobody but root stop: it would outlive the test and hold its output open
gsettings set org.gnome.system.wsdd display-mode disabled 2>/dev/null
# a loaded computer can take a while: without a window manager every test would fail and none would say why
managed(){ xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q '#'; }
for i in $(seq 150); do managed && break; [ $i = 75 ] && { xfwm4 --compositor=on >/dev/null 2>&1 & }; sleep 0.1; done
managed || echo "ERROR the private screen has no window manager after 15 s: what fails below says nothing about glowhand"
for _ in $(seq 60); do xdotool search --class xfce4-panel >/dev/null 2>&1 && break; sleep 0.1; done
sleep 1
"$@" 2>&1
rc=$?
pkill -P $$ 2>/dev/null
exit $rc

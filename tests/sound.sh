#!/bin/bash
# What an app plays goes into a file, only that app's, and never the microphone. With a sound system of its own that knows no
# hardware: nothing can be heard. tests/virtual.sh tests/sound.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
says(){ local w; for w in "$@"; do [[ $out == *"$w"* ]] || { echo "without: $w"; echo "$out" | head -30; return 1; }; done; }
out=$($D sound 2>&1);                                              ok "without a sound system it says so"          'says NO_SOUND_SYSTEM "Next step"'
out=$(GLOWHAND_PRIVATE=1 $D sound 2>&1);                           ok "and on the second screen why"               'says NO_SOUND_SYSTEM "second screen"'
for c in pipewire wireplumber pw-play; do command -v $c >/dev/null || { echo "SKIP  PipeWire is not installed"; echo "$pass passed, $fail failed"; exit $((fail>0)); }; done
pipewire >/dev/null 2>&1 & pw=$!; sleep 0.7; wireplumber -p policy >/dev/null 2>&1 & wp=$!; sleep 1.2
node(){ pw-cli create-node adapter "{ factory.name=support.null-audio-sink node.name=$1 media.class=$2 object.linger=true audio.position=[FL FR] }" >/dev/null; }
about(){ pw-dump | /usr/bin/python3 -c 'import json,sys; print([o["id"] for o in json.load(sys.stdin) if ((o.get("info") or {}).get("props") or {}).get("node.name")==sys.argv[1]][0])' "$1"; }
node speaker Audio/Sink; node microphone Audio/Source/Virtual; sleep 0.5
# tones that can be told apart: 440 and 1500 in two apps, 3000 in the microphone
/usr/bin/python3 - <<'P'
import wave, math, struct
for f in (440, 1500, 3000):
    w = wave.open(f"{f}.wav", "wb"); w.setnchannels(1); w.setsampwidth(2); w.setframerate(48000)
    w.writeframes(b"".join(struct.pack("<h", int(9000 * math.sin(2 * math.pi * f * i / 48000))) for i in range(48000)) * 60); w.close()
P
cat > tone.py <<'P'
import wave, array, math, sys
w = wave.open(sys.argv[1]); r = w.getframerate(); d = array.array("h", w.readframes(w.getnframes())); a, b = (int(float(x) * r) for x in sys.argv[2:4]); d = d[a:b]
print(" ".join(str(f) for f in (440, 1500, 3000) if math.hypot(*(sum(x * g(2 * math.pi * f * i / r) for i, x in enumerate(d)) for g in (math.sin, math.cos))) / max(1, len(d)) > 200) or "nothing")
P
tones(){ /usr/bin/python3 tone.py "$@"; }
play(){ pw-play --target "$1" -P "{ application.name=$2 }" "$3.wav" >/dev/null 2>&1 & }
# the pretend microphone hears a tone all the time: whatever slips over to it is found out
pw-play --target microphone -P '{ node.name=hum }' 3000.wav >/dev/null 2>&1 & hum=$!; sleep 0.8
timeout 1.5 pw-record --rate 48000 --channels 1 mic.wav >/dev/null 2>&1
ok "a recorder left to itself takes the pretend microphone"          '[ "$(tones mic.wav 0.5 1)" = 3000 ]'
out=$($D sound --record 2 --app flute 2>&1);                       ok "an app that does not play: told, no file"   'says NOTHING_PLAYS "nothing was recorded" && [ ! -e "$HOME/.cache/glowhand/sound" ]'
play speaker flute 440; f=$!; play speaker drum 1500; d=$!; sleep 0.8
out=$($D sound 2>&1);                                              ok "it lists who plays"                         'says flute drum playing "hand sound --record"'
out=$($D sound --record 2 --app flute --out one.wav 2>&1);         ok "one app is recorded"                        'says "RECORDED $tmp/one.wav" "2 s of flute"'
ok "and only that one"                              '[ "$(tones one.wav 0.5 1.5)" = 440 ]'
ok "the length is right"                            '[ "$(/usr/bin/python3 -c "import wave; w=wave.open(\"one.wav\"); print(w.getnframes()/w.getframerate())")" = 2.0 ]'
ok "nobody else can read it"                        '[ "$(stat -c %a one.wav)" = 600 ]'
for how in INT KILL; do
  timeout -s $how 2.6 $D sound --record 20 --app flute --out part.wav > part.out 2>&1; out=$(cat part.out)
  ok "stopped halfway ($how): what was heard is there" 'says "RECORDING into $tmp/part.wav" "holds what was heard" && [ "$(tones part.wav 0.5 1.3)" = 440 ]'
done
wpctl set-default "$(about speaker)"; sleep 0.3
# the hum belongs to the microphone alone
for side in FL FR; do pw-link -d hum:output_$side speaker:playback_$side; done 2>/dev/null
out=$($D sound --record 2 2>&1); p=$(sed -n 's/^RECORDED //p' <<<"$out")
ok "without an app: everything that is heard"       'says "everything that plays" && [ "$(tones "$p" 0.5 1.5)" = "440 1500" ]'
ok "it lies in the home, where it may be opened"    '[[ $p == "$HOME/.cache/glowhand/sound/"* ]]'
# the app stops halfway and goes on later: silence between, times right, no microphone
( sleep 1.6; kill $f; sleep 2; exec pw-play --target speaker -P "{ application.name=flute }" 440.wav >/dev/null 2>&1 ) & g=$!
out=$($D sound --record 8 --app flute --out gap.wav 2>&1)
ok "an app that stops: silence, not the microphone" '[ "$(tones gap.wav 0.5 1.2)" = 440 ] && [ "$(tones gap.wav 2.3 3.2)" = nothing ]'
ok "and when it goes on it is heard again"          '[ "$(tones gap.wav 7 7.8)" = 440 ] || { for i in 3 4 5 6 7; do echo "second $i: $(tones gap.wav $i $i.9)"; done; false; }'
kill $d $g; sleep 0.3; ( sleep 2; exec pw-play --target speaker -P "{ application.name=late }" 1500.wav >/dev/null 2>&1 ) & l=$!
out=$($D sound --record 2 --app late --timeout 8 --out late.wav 2>&1); ok "it can wait until an app plays"        'says RECORDED && [ "$(tones late.wav 1 1.7)" = 1500 ]'
out=$($D sound --app flute 2>&1);                                  ok "an app without --record: asks for it"       'says MISSING_OPTION "nothing was recorded"'
out=$($D sound --record 0 2>&1);                                   ok "no length is refused"                       'says BAD_LENGTH'
kill $l $hum $wp $pw 2>/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

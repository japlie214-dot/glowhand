#!/bin/bash
# A window that says it is still at work is not called ready, and one where only something small moves is. tests/virtual.sh tests/ready.sh
. "$(dirname "$(readlink -f "$0")")/lib.sh"
cat > ready.py <<'P'
import sys, gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk, GLib, Atk
how, late = sys.argv[1], float(sys.argv[2]); w = Gtk.Window(title="ready " + how, default_width=700, default_height=500); b = Gtk.Box(orientation=1, spacing=12, border_width=30); w.add(b)
l = Gtk.Label(label="Loading…" if how == "words" else "Orders"); b.add(l); x = None
if how == "wheel": x = Gtk.Spinner(); x.set_size_request(40, 40); x.start(); b.add(x)
if how == "bar": x = Gtk.ProgressBar(); x.set_fraction(0.4); b.add(x)
if how == "clock": x = Gtk.Label(label="0"); b.add(x); n = [0]; GLib.timeout_add(1000, lambda: (n.__setitem__(0, n[0] + 1), x.set_text(str(n[0])), True)[2])
def done():
    if how in ("words", "wheel", "bar"): l.set_text("12 orders"); x and x.destroy()
    open("done", "w").write("1"); return False
GLib.timeout_add(int(late * 1000), done); w.connect("destroy", Gtk.main_quit); w.show_all(); w.move(300, 200); Gtk.main()
P
$D begin >/dev/null
ms(){ date +%s%3N; }
wait_(){ local t=$(ms); out=$($D wait --id "$W" "$@" 2>&1); took=$(($(ms)-t)); }
app(){ rm -f done; /usr/bin/python3 ready.py "$1" "$2" 2>/dev/null & p=$!; W=$($D find --title "ready $1" --timeout 30); }
gone(){ kill $p; wait $p 2>/dev/null; }
say(){ echo "$took ms: $out" | head -5; false; }
for how in words bar wheel; do app $how 3; wait_; ok "$how: ready is said when it is, not before" '[ -e done ] && [[ $out == SETTLED\ after* ]] || say'; gone; done
app clock 60; wait_; ok "a clock that ticks is no work" '[ $took -lt 2500 ] && [[ $out == SETTLED\ after* ]] || say'; gone
app wheel 60; wait_ --timeout 3; ok "a wheel that goes on turning: where it is" '[[ $out == *"something small at "*"the rest of the window stands still"* ]] || say'; gone
app words 60; wait_; first=$took; ok "words that stay: so far, and what to wait for" '[[ $out == "SETTLED so far"*"--gone \"Loading…\""* ]] || say'
wait_; ok "and they cost time only once ($first, then $took ms)" '[ $took -lt 2000 ] && [[ $out == "SETTLED so far"* ]] || say'; gone
if own_browser; then
  cat > busy.html <<'P'
<!doctype html><title>web busy</title><body style="font:20px sans-serif;margin:30px"><h1>Pesanan</h1><div id=a></div><script>
const a=document.getElementById("a"), kind=location.hash.slice(1);
a.innerHTML = {words:"<p>Memuat…</p>", busy:"<p aria-busy=true role=region aria-label=Pesanan>Sebentar</p>", bar:"<progress max=100 value=30></progress>",
  news:"<p>Ducks are the new…</p><p>Why a small garden…</p><p>Ten things about…</p>", menu:"<p>Teks</p><button>Simpan sebagai…</button>"}[kind];
if (["words","busy","bar"].includes(kind)) setTimeout(()=>{a.innerHTML="<p>12 pesanan</p>"; document.title="web done"}, 4000);
</script>
P
  for how in words busy bar news menu; do
    $D browser "file://$PWD/busy.html#$how" >/dev/null 2>&1; W=$($D find --title "web busy" --timeout 45); wait_; now=$($D find --title "web done" --timeout 1 2>/dev/null)
    case $how in news|menu) ok "web, $how: nothing to wait for" '[ $took -lt 3500 ] && [[ $out == *"SETTLED after"* ]] || say';; *) ok "web, $how: ready is said when it is" '[ -n "$now" ] && [[ $out == *"SETTLED after"* ]] || say';; esac
    $D close --id "$W" >/dev/null 2>&1; for _ in $(seq 40); do $D find --title "web" --timeout 1 >/dev/null 2>&1 || break; sleep 0.2; done
  done
fi
$D end >/dev/null
echo "$pass passed, $fail failed"; [ $fail = 0 ]

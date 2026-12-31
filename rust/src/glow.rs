//! Click-through blue edge glow shown while an agent is in control, and the deadlines that keep it alive.
use crate::error::{x, Fail, R};
use crate::x::{sleep, X};
use std::fs;
use std::io::Write as _;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::record::{self as rec, ConnectionExt as _};
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub const TITLE: &str = "glowhand-glow";
/// Whether a window of this title is one of glowhand's own signs on the screen.
pub fn ours(title: &str) -> bool { title == TITLE || title == crate::ask::TITLE }
pub const LEAD_MS: u64 = 2000;
/// The warning when someone is at the keyboard or mouse: they get longer to finish what they are doing.
const LEAD_BUSY_MS: u64 = 15_000;
/// No input for this long means they have stopped.
const QUIET_MS: u64 = 3000;
const BLINK_MS: u128 = 400;
pub const LINGER: f64 = 5.0;
pub const HOLD: f64 = 180.0;
const RGB: (f64, f64, f64) = (59.0, 158.0, 255.0); // mid azure: readable on dark and light themes

pub fn dir() -> PathBuf {
    PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| format!("/tmp/glowhand-{}", unsafe { libc::getuid() }))).join("glowhand")
}
fn now() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) }

pub fn stamp(name: &str, secs: f64) -> R<()> {
    let d = dir();
    fs::create_dir_all(&d).and_then(|_| {
        let tmp = d.join(format!("{name}.{}", std::process::id()));
        fs::write(&tmp, (now() + secs).to_string())?;
        fs::rename(tmp, d.join(name))
    }).map_err(|e| Fail::new("STATE_NOT_WRITABLE", format!("cannot write the control state in {}", d.display())).found(e.to_string())
        .next("check the folder's owner; if it belongs to root, someone ran this with sudo: ask the user to delete that folder, then run without sudo"))
}
/// What the caption says now.
pub fn said() -> String { fs::read_to_string(dir().join("doing")).unwrap_or_default() }
/// The name of the field that is written in, for the sign beside the pointer.
pub fn field(name: &str) { let _ = fs::write(dir().join("field"), crate::brief::name(name, 40)); }
/// The command is done. `why` tells the person what kept it from doing what it was to do.
pub fn idle(why: Option<String>) {
    if !running("until") && !held() { return }
    let _ = match why { Some(w) => fs::write(dir().join("why"), w), None => fs::remove_file(dir().join("why")) };
    let _ = fs::write(dir().join("idle"), "");
}
/// Whether the last job is over and only its glow is still going out. What the person does then holds nobody up; whoever wants to begin anew warns first.
pub fn cooling() -> bool {
    let left = |n: &str| read(n) - now();
    !held() && !dir().join("waiting").exists() && !crate::turn::waited_for() && (dir().join("ended").exists() || left("until") <= LINGER)
}
/// The person was at it in that time.
pub const COOLED: &str = "cooled";

/// How the last thing went that this step of the job did, or waited for.
pub fn did(well: bool) { if running("until") || held() { let _ = fs::write(dir().join("did"), if well { "1" } else { "0" }); } }
/// The same, for the card: None when the step has only looked. Asking begins it anew.
pub fn went() -> Option<bool> { let r = fs::read_to_string(dir().join("did")).ok().map(|t| t == "1"); let _ = fs::remove_file(dir().join("did")); r }
pub const IN_CONTROL: &str = "An agent is in control";
/// What the caption under the glow says. Never anything typed.
pub fn doing(text: &str) {
    let _ = fs::create_dir_all(dir());
    for old in ["why", "field"] { let _ = fs::remove_file(dir().join(old)); }
    let _ = fs::write(dir().join("doing"), text);
}
/// Where a click landed, for the glow to draw a ripple there. Only when the glow is on: nobody is shown otherwise.
pub fn ripple(x: i32, y: i32) {
    if !running("until") && !held() { return }
    let tmp = dir().join(format!("ripple.{}", std::process::id()));
    if fs::write(&tmp, format!("{x} {y}")).is_ok() { let _ = fs::rename(tmp, dir().join("ripple")); }
}
/// Frames what is about to be used. False when no glow is on, so that nobody is shown anything.
pub fn frame(r: &crate::x::Rect) -> bool { frame_for(r, FRAME_MS) }
/// The same for a set time: with a key press, which is not held up for it.
pub fn frame_for(r: &crate::x::Rect, ms: u128) -> bool {
    if !running("until") && !held() { return false }
    let tmp = dir().join(format!("frame.{}", std::process::id()));
    fs::write(&tmp, format!("{} {} {} {} {ms}", r.x, r.y, r.w, r.h)).and_then(|_| fs::rename(tmp, dir().join("frame"))).is_ok()
}
/// Takes the frame away again: once something is pressed it would only cover what comes of it.
pub fn unframe() { let _ = fs::remove_file(dir().join("frame")); }
/// A frame stays no longer than this, whatever becomes of the command that asked for it.
const FRAME_MS: u128 = 3000;
const RIPPLE_MS: f64 = 450.0;

/// One frame of the ripple, `t` from 0 to 1: a ring that grows and fades, round a dot that fades sooner.
/// Premultiplied BGRA, `size` pixels square.
fn ripple_frame(size: u16, t: f64) -> Vec<u8> {
    let n = f64::from(size);
    let (centre, far) = (n / 2.0, n / 2.0 - 2.0);
    let ease = 1.0 - (1.0 - t).powi(3);
    let (radius, width) = (far * (0.25 + 0.75 * ease), (n / 24.0).max(2.0));
    let ring = 0.9 * (1.0 - t).powf(1.5);
    let dot = (0.8 * (1.0 - t / 0.35)).max(0.0);
    let mut out = Vec::with_capacity(usize::from(size) * usize::from(size) * 4);
    for py in 0..size { for px in 0..size {
        let d = ((f64::from(px) + 0.5 - centre).powi(2) + (f64::from(py) + 0.5 - centre).powi(2)).sqrt();
        let on_ring = (1.0 - ((d - radius).abs() - width / 2.0).max(0.0)).clamp(0.0, 1.0) * ring;
        let in_dot = (far * 0.22 + 0.5 - d).clamp(0.0, 1.0) * dot;
        let a = on_ring.max(in_dot);
        out.extend_from_slice(&[(RGB.2 * a) as u8, (RGB.1 * a) as u8, (RGB.0 * a) as u8, (255.0 * a) as u8]);
    }}
    out
}

/// The agent is gone, or was stopped, and cannot say `end` any more: the screen is the person's again. Only when it was the last to act there: `by` is
/// the number of its MCP server, None is Right Hand. Another agent that works on keeps the glow.
pub fn let_go(by: Option<&str>, stop: bool) {
    if crate::screen::private() || dir().join("ended").exists() || stopped() || !held() && !running("until") { return }
    let last = fs::read_to_string(dir().join("by")).unwrap_or_default();
    if !match by { Some(b) => !b.is_empty() && last == b, None => dir().join("righthand").exists() } { return }
    crate::diary::keep(&crate::sign::Work::read(), if stop { crate::diary::HALTED } else { crate::diary::LEFT });
    crate::diary::ended();
    // what stands in it tells this end from one that the agent has said itself
    let _ = fs::write(dir().join("ended"), if stop { HALTED } else { "left" });
    drop_hold(); unframe();
    let _ = stamp("until", LINGER);
}
const HALTED: &str = "stopped";
/// Whether the agent itself has said that it is done.
pub fn ended_well() -> bool { fs::read_to_string(dir().join("ended")).is_ok_and(|t| t.is_empty()) }
pub fn drop_hold() { let _ = fs::remove_file(dir().join("hold")); }
pub fn held() -> bool { dir().join("hold").exists() }
fn read(name: &str) -> f64 { fs::read_to_string(dir().join(name)).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0.0) }
/// Whether the time stamped under this name is still to come.
pub fn running(name: &str) -> bool { now() < read(name) }
fn deadline() -> f64 { read("until").max(read("hold")) }

// ----- Esc twice: the person stops everything -----
/// Two presses no further apart than this are meant for us.
const TWICE_MS: u32 = 1000;
/// So long nothing starts again by itself: a script that goes on after a stop must not simply take control anew.
const STOP_FIRM: u64 = 5;
/// Whether the glow hears the person's Esc: only then it says so.
static LISTENS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const TELL: &str = ". Esc twice stops it";

pub fn stopped() -> bool { dir().join("stopped").exists() }
/// Whether the person has stopped everything after this moment.
pub fn stopped_since(t: SystemTime) -> bool { fs::metadata(dir().join("stopped")).and_then(|m| m.modified()).is_ok_and(|m| m >= t) }
pub fn stopped_fail() -> Fail {
    Fail::new("STOPPED_BY_USER", "the person pressed Esc twice, which stops everything; nothing more is sent")
        .next("tell them how far it got, and ask what they want. Go on only when they say so, with `hand begin`")
}
/// Our own Esc is no word of the person's.
pub fn own_escape() { let _ = fs::write(dir().join("own-esc"), ""); }
/// Control is taken anew, by `begin` or by a task that starts: the stop is over, unless it was only just given.
pub fn after_stop() -> R<()> {
    let mark = dir().join("stopped");
    let Some(age) = fs::metadata(&mark).and_then(|m| m.modified()).ok() else { return Ok(()) };
    if age.elapsed().is_ok_and(|a| a.as_secs() < STOP_FIRM) { return Err(stopped_fail()) }
    let _ = fs::remove_file(mark);
    Ok(())
}

/// Watches for Esc pressed twice, held down for no longer than a tap, with no other key between.
/// It goes by the time at which the X server saw the keys: on a busy computer they are heard here later, and not all equally late.
struct Twice { down: Option<u32>, last: Option<u32>, up: u32 }
impl Twice {
    /// A key event of the X server at its `time`. True when it completes the second press.
    fn event(&mut self, esc: bool, press: bool, time: u32) -> bool {
        if !esc { if press { self.last = None } return false }
        if !press { self.down = None; self.up = time; return false }
        // held down, a key repeats by itself, with nothing between letting go and pressing
        if self.down.is_some() || time == self.up { self.down = Some(time); self.last = None; return false }
        self.down = Some(time);
        let twice = self.last.is_some_and(|l| time.wrapping_sub(l) <= TWICE_MS);
        self.last = (!twice).then_some(time);
        twice
    }
}

/// Runs beside the glow for as long as it is there.
fn listen_for_stop() -> R<()> {
    let (data, look) = (X::open()?, X::open()?);
    x(x(data.c.record_query_version(1, 13), "asking for the RECORD extension")?.reply(), "asking for the RECORD extension")?;
    let ctx = x(data.c.generate_id(), "listening for Esc")?;
    let none = rec::Range8 { first: 0, last: 0 };
    let ext = || rec::ExtRange { major: none, minor: rec::Range16 { first: 0, last: 0 } };
    let range = rec::Range { core_requests: none, core_replies: none, ext_requests: ext(), ext_replies: ext(), delivered_events: none, device_events: rec::Range8 { first: KEY_PRESS_EVENT, last: KEY_RELEASE_EVENT }, errors: none, client_started: false, client_died: false };
    x(x(data.c.record_create_context(ctx, 0, &[rec::CS::ALL_CLIENTS.into()], &[range]), "listening for Esc")?.check(), "listening for Esc")?;
    let replies = x(data.c.record_enable_context(ctx), "listening for Esc")?;
    let _ = data.c.flush();
    let mut twice = Twice { down: None, last: None, up: 0 };
    let mut keys = look.codes_of(0xff1b);
    let (began, mut least) = (std::time::Instant::now(), i64::MAX);
    for reply in replies {
        let Ok(reply) = reply else { break };
        LISTENS.store(true, std::sync::atomic::Ordering::Relaxed); // the first one only says it has begun
        if reply.category != 0 { continue }
        for e in reply.data.chunks_exact(32) {
            let (press, code, time) = (e[0] & 0x7f == KEY_PRESS_EVENT, e[1], u32::from_ne_bytes([e[4], e[5], e[6], e[7]]));
            if keys.is_empty() { keys = look.codes_of(0xff1b) }
            let esc = keys.contains(&code);
            // how much later than usual this one is heard
            let behind = began.elapsed().as_millis() as i64 - i64::from(time);
            if (behind - least).abs() > 60_000 { least = behind }
            least = least.min(behind);
            let late = (behind - least) as u128;
            let fresh = |name: &str| fs::metadata(dir().join(name)).and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).is_some_and(|a| a.as_millis() < 300 + late);
            // the agent notes each key before it presses it: what it types must not come between the person's two presses
            if !esc && press && fresh("held") { continue }
            if esc && press && fresh("own-esc") { twice.last = None; twice.down = Some(time); continue }
            // once the agent has let go, Esc means what it always means
            if twice.event(esc, press, time) && !dir().join("ended").exists() && !stopped() {
                let _ = fs::write(dir().join("stopped"), "");
                drop_hold(); unframe();
                let _ = stamp("until", LINGER);
            }
        }
    }
    Ok(())
}

/// Whether no glow is on the screen any more, as when its program was stopped.
pub fn gone() -> bool { lock().is_some() }
fn lock() -> Option<fs::File> {
    let f = fs::OpenOptions::new().create(true).append(true).open(dir().join("lock")).ok()?;
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(f)
}

/// What the holder of the screen wrote about itself, as a sentence.
fn holder(note: &str, now: u64) -> String {
    let mut parts = note.split(' ');
    match (parts.next().and_then(|p| p.parse::<u32>().ok()), parts.next().and_then(|t| t.parse::<u64>().ok()), parts.next()) {
        (Some(pid), Some(since), Some(command)) => format!("`{command}` (pid {pid}) has had it for {} s", now.saturating_sub(since)),
        _ => "the holder did not say who it is".into(),
    }
}

/// One command drives the screen at a time; others queue, so keystrokes never interleave.
pub fn input_lock() -> R<fs::File> {
    let d = dir();
    let fail = |e: String| Fail::new("INPUT_LOCK", "could not queue for the screen").found(e).next("check that the state folder is yours and writable");
    fs::create_dir_all(&d).map_err(|e| fail(e.to_string()))?;
    let f = fs::OpenOptions::new().create(true).append(true).open(d.join("input.lock")).map_err(|e| fail(e.to_string()))?;
    for _ in 0..600 {
        if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            // say who has it, for whoever has to wait: the command's name only, never what it was given
            let command = std::env::args().nth(1).unwrap_or_default();
            let _ = f.set_len(0).and_then(|_| (&f).write_all(format!("{} {} {}", std::process::id(), now() as u64, command).as_bytes()));
            crate::held::recover();
            return Ok(f)
        }
        sleep(50);
    }
    let by = holder(&fs::read_to_string(d.join("input.lock")).unwrap_or_default(), now() as u64);
    Err(Fail::new("SCREEN_BUSY", "another glowhand command has held the screen for 30 s; nothing was sent")
        .found(by)
        .next("wait for it to finish, or find it with `pgrep -af glowhand` and ask the user before stopping it"))
}

pub fn locked_screen() -> bool {
    Command::new("xfce4-screensaver-command").arg("--query").output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("screensaver is active")).unwrap_or(false)
}

/// How long the warning lasts, in ms from its start. `quiet_at` is when the person last stopped, if they have.
fn lead_ms(was_busy: bool, quiet_at: Option<u64>) -> u64 {
    match (was_busy, quiet_at) {
        (false, _) => LEAD_MS,
        (true, Some(q)) => (q + LEAD_MS).min(LEAD_BUSY_MS),
        (true, None) => LEAD_BUSY_MS,
    }
}

/// Wait while the glow blinks: 2 s, or up to 15 s for as long as someone is using the computer. Nothing has been
/// sent yet, so the X server's idle time is theirs alone.
fn lead() {
    let s = X::open().ok();
    let idle = || s.as_ref().and_then(|s| s.c.screensaver_query_info(s.root).ok()?.reply().ok()).map(|r| u64::from(r.ms_since_user_input));
    let start = std::time::Instant::now();
    let (mut was_busy, mut quiet_at) = (false, None);
    loop {
        let t = start.elapsed().as_millis() as u64;
        if idle().is_some_and(|i| i < QUIET_MS) { was_busy = true; quiet_at = None } else { quiet_at.get_or_insert(t); }
        if t >= lead_ms(was_busy, quiet_at) { break }
        sleep(50);
    }
    let _ = fs::remove_file(dir().join("waiting"));
}

/// A note that a command leaves for as long as it does something, with its number: one that was killed cannot take its note away, so a
/// note counts only while its writer is alive.
pub fn note(file: &str) { let _ = fs::write(dir().join(file), std::process::id().to_string()); }
pub fn noted(file: &str) -> bool {
    let Ok(t) = fs::read_to_string(dir().join(file)) else { return false };
    // just being written: it is there
    let Ok(pid) = t.trim().parse::<u32>() else { return true };
    fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.rsplit_once(')').is_some_and(|(_, r)| !r.trim_start().starts_with(['Z', 'X'])))
}

/// Whether the glow is away for a picture just now.
pub fn picture_being_taken() -> bool { capture_lock(false).is_none() }
/// Held while the screen is being photographed; the glow stays off meanwhile. The kernel lets go if the holder dies.
fn capture_lock(block: bool) -> Option<fs::File> {
    let f = fs::OpenOptions::new().create(true).append(true).open(dir().join("capture.lock")).ok()?;
    let how = if block { libc::LOCK_EX } else { libc::LOCK_EX | libc::LOCK_NB };
    (unsafe { libc::flock(f.as_raw_fd(), how) } == 0).then_some(f)
}

/// Takes the glow out of the picture: keep the result until the screen has been read.
pub fn out_of_picture(s: &X, area: &crate::x::Rect) -> Option<fs::File> {
    let held = capture_lock(true);
    let mut hid = false;
    for w in s.c.query_tree(s.root).ok().and_then(|c| c.reply().ok()).map(|t| t.children).unwrap_or_default() {
        let shown = s.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok()).is_some_and(|a| a.map_state == MapState::VIEWABLE);
        // only what lies over the picture: hiding costs time, and flickers
        let over = || s.geometry(w).map_or(true, |g| g.x < area.x + area.w && area.x < g.x + g.w && g.y < area.y + area.h && area.y < g.y + g.h);
        if shown && s.title(w) == TITLE && over() { let _ = s.c.unmap_window(w); hid = true; }
    }
    if hid {
        let _ = s.c.get_input_focus().ok().and_then(|c| c.reply().ok());
        sleep(80); // the compositor has to paint the screen without it
    }
    held
}

/// Show the glow. If it was off, wait so a person can stop typing.
pub fn acquire() -> R<()> {
    // nobody is looking at the private screen, so there is nobody to warn
    if crate::screen::private() { return Ok(()) }
    if locked_screen() {
        return Err(Fail::new("SCREEN_LOCKED", "the screen is locked or blanked by the screensaver; nothing was sent")
            .found("xfce4-screensaver reports it is active")
            .next("tell the user and wait for them to unlock; never type their password"));
    }
    if stopped() { return Err(stopped_fail()) }
    crate::held::watch_stop();
    // whose hands these are: the pane of Right Hand goes out of the way of its own
    if std::env::var_os("GLOWHAND_RIGHT").is_some() { let _ = fs::write(dir().join("righthand"), ""); } else { let _ = fs::remove_file(dir().join("righthand")); }
    let _ = fs::write(dir().join("by"), std::env::var("HAND_BY").unwrap_or_default());
    let _ = fs::remove_file(dir().join("ended"));
    stamp("until", 60.0)?;
    if held() { stamp("hold", HOLD)?; }
    let (waiting, resting) = (dir().join("waiting"), dir().join("resting"));
    // already glowing; but a command stopped during the warning leaves it unfinished, and it is due again
    // or it is there only for the card of the job before
    if resting.exists() || dir().join(COOLED).exists() { let _ = fs::write(&waiting, ""); }
    let _ = fs::remove_file(dir().join(COOLED));
    if lock().is_none() { if waiting.exists() { lead() } return crate::turn::give_way().map(drop) }
    let _ = fs::write(&waiting, "");
    let ready = dir().join("ready");
    let _ = fs::remove_file(&ready);
    let log = dir().join("glow.err");
    let err = fs::File::create(&log).map(Stdio::from).unwrap_or_else(|_| Stdio::null());
    let fail = |why: String| Fail::new("GLOW_FAILED", "the on-screen warning could not be shown, so nothing was sent").found(why);
    let exe = std::env::current_exe().map_err(|e| fail(format!("cannot find own program: {e}")))?;
    let mut child = Command::new(exe).arg("__glow").stdin(Stdio::null()).stdout(Stdio::null()).stderr(err)
        .spawn().map_err(|e| fail(format!("could not start the glow process: {e}")))?;
    for _ in 0..60 {
        if ready.exists() { lead(); return crate::turn::give_way().map(drop) }
        if let Ok(Some(st)) = child.try_wait() {
            return Err(fail(format!("glow process exited with {st}: {}", fs::read_to_string(&log).unwrap_or_default().trim()))
                .next("run `doctor` and fix what it reports"));
        }
        sleep(50);
    }
    Err(fail("the glow process did not become ready within 3 s".into()).next("run `doctor`; a hung X server or compositor is the likely cause"))
}

fn label(s: &X, text: &str, theirs: bool, (mx, my, mw): (i32, i32, i32), depth: u8, visual: u32, cmap: u32) -> R<Window> {
    let c = &s.c;
    let bar = s.workarea().y - my;
    let (w, h, pixels) = crate::sign::banner(text, mw, theirs, bar)?;
    let win = x(c.generate_id(), "making the caption")?;
    let pix = x(c.generate_id(), "making the caption")?;
    x(c.create_pixmap(depth, pix, s.root, w, h), "making the caption")?;
    let gc = x(c.generate_id(), "drawing the caption")?;
    x(c.create_gc(gc, pix, &CreateGCAux::new()), "drawing the caption")?;
    x(c.put_image(ImageFormat::Z_PIXMAP, pix, gc, w, h, 0, 0, 0, depth, &pixels), "drawing the caption")?;
    let aux = CreateWindowAux::new().override_redirect(1).border_pixel(0).colormap(cmap).background_pixmap(pix);
    // in the bar of the desktop, if there is one at the top: titles and buttons of windows stay free
    let inside = (bar - i32::from(h)) / 2;
    let (left, top) = (mx + (mw - i32::from(w)) / 2, my + if inside >= -2 && bar < 200 { inside.max(0) } else { 12 });
    x(c.create_window(depth, win, s.root, left as i16, top as i16, w, h, 0, WindowClass::INPUT_OUTPUT, visual, &aux), "making the caption")?;
    x(c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()), "naming the caption")?;
    x(c.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[]), "making the caption click-through")?;
    let _ = c.free_gc(gc);
    let _ = c.free_pixmap(pix);
    Ok(win)
}

pub fn run() -> R<()> {
    let _ = fs::create_dir_all(dir());
    let Some(_lock) = lock() else { return Ok(()) };
    unsafe { libc::setsid() };
    let s = X::open()?;
    let c = &s.c;
    let screen = &c.setup().roots[s.screen];
    let cm = s.atom(&format!("_NET_WM_CM_S{}", s.screen))?;
    let argb = screen.allowed_depths.iter().find(|d| d.depth == 32).and_then(|d| d.visuals.iter().find(|v| v.class == VisualClass::TRUE_COLOR));
    let composited = argb.is_some() && x(x(c.get_selection_owner(cm), "finding the compositor")?.reply(), "finding the compositor")?.owner != 0;
    let (depth, visual) = if composited { (32, argb.unwrap().visual_id) } else { (screen.root_depth, screen.root_visual) };
    let cmap = x(c.generate_id(), "making a colormap")?;
    x(c.create_colormap(ColormapAlloc::NONE, cmap, s.root, visual), "making a colormap")?;

    let monitors = c.randr_get_monitors(s.root, true).ok().and_then(|k| k.reply().ok())
        .map(|r| r.monitors.iter().map(|m| (m.x, m.y, m.width, m.height)).collect::<Vec<_>>())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| vec![(0, 0, screen.width_in_pixels, screen.height_in_pixels)]);
    let mut wins = vec![];
    for (mx, my, mw, mh) in monitors {
        let t = if composited { (mh / 90).clamp(10, 28) } else { 4 };
        // side: 0 top, 1 bottom, 2 left, 3 right
        for (side, wx, wy, w, h) in [(0, mx, my, mw, t), (1, mx, my + (mh - t) as i16, mw, t),
                                     (2, mx, my, t, mh), (3, mx + (mw - t) as i16, my, t, mh)] {
            let win = x(c.generate_id(), "making the glow")?;
            let pix = x(c.generate_id(), "making the glow")?;
            x(c.create_pixmap(depth, pix, s.root, w, h), "making the glow")?;
            let mut data = Vec::with_capacity(w as usize * h as usize * 4);
            for py in 0..h { for px in 0..w {
                let from_edge = match side { 0 => py, 1 => h - 1 - py, 2 => px, _ => w - 1 - px } as f64 / t as f64;
                let a = if !composited { 1.0 } else if from_edge < 0.3 { 0.95 - from_edge / 0.3 * 0.40 } else { 0.55 * (1.0 - (from_edge - 0.3) / 0.7) };
                // premultiplied BGRA
                data.extend_from_slice(&[(RGB.2 * a) as u8, (RGB.1 * a) as u8, (RGB.0 * a) as u8, (255.0 * a) as u8]);
            }}
            let aux = CreateWindowAux::new().override_redirect(1).border_pixel(0).colormap(cmap).background_pixmap(pix);
            x(c.create_window(depth, win, s.root, wx, wy, w, h, 0, WindowClass::INPUT_OUTPUT, visual, &aux), "making the glow")?;
            let gc = x(c.generate_id(), "drawing the glow")?;
            x(c.create_gc(gc, pix, &CreateGCAux::new()), "drawing the glow")?;
            x(c.put_image(ImageFormat::Z_PIXMAP, pix, gc, w, h, 0, 0, 0, depth, &data), "drawing the glow")?;
            x(c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()), "naming the glow")?;
            // empty input shape: every click passes straight through
            x(c.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[]), "making the glow click-through")?;
            x(c.map_window(win), "showing the glow")?;
            wins.push(win);
        }
    }
    x(x(c.get_input_focus(), "showing the glow")?.reply(), "showing the glow")?;
    let _ = fs::write(dir().join("ready"), std::process::id().to_string());
    let start = std::time::Instant::now();
    let (mut caption, mut said): (Option<Window>, String) = (None, String::new());
    let middle = c.randr_get_monitors(s.root, true).ok().and_then(|k| k.reply().ok())
        .and_then(|r| r.monitors.iter().find(|m| m.primary).or(r.monitors.first()).map(|m| (i32::from(m.x), i32::from(m.y), i32::from(m.width))))
        .unwrap_or((0, 0, i32::from(screen.width_in_pixels)));
    // a ripple where the last click landed: (window, its size, when it began)
    let mut ripple: Option<(Window, u16, std::time::Instant)> = None;
    let opacity = s.atom("_NET_WM_WINDOW_OPACITY")?;
    let mut shade: Option<u32> = None;
    let ripple_size = (middle.2 / 30).clamp(48, 160) as u16 & !1;
    let gc = x(c.generate_id(), "drawing the ripple")?;
    // a GC is made for a drawable of one depth: a one-pixel pixmap of the glow's depth will do
    let like = x(c.generate_id(), "drawing the ripple")?;
    x(c.create_pixmap(depth, like, s.root, 1, 1), "drawing the ripple")?;
    x(c.create_gc(gc, like, &CreateGCAux::new()), "drawing the ripple")?;
    // the frame round what is being used: (window, what was asked, when it began)
    let mut frame: Option<(Window, String, std::time::Instant)> = None;
    unframe();
    std::thread::spawn(|| { if let Err(e) = listen_for_stop() { eprintln!("{e}") } });
    std::thread::spawn(|| { if let Err(e) = crate::turn::watch() { eprintln!("{e}"); crate::turn::over() } });
    let monitor = c.randr_get_monitors(s.root, true).ok().and_then(|k| k.reply().ok())
        .and_then(|r| r.monitors.iter().find(|m| m.primary).or(r.monitors.first()).map(|m| crate::x::Rect { x: m.x.into(), y: m.y.into(), w: m.width.into(), h: m.height.into() }))
        .unwrap_or(crate::x::Rect { x: 0, y: 0, w: screen.width_in_pixels.into(), h: screen.height_in_pixels.into() });
    let kit = crate::sign::Kit { s: &s, depth, visual, cmap, gc, composited };
    let mut signs = crate::sign::Signs::default();
    if !crate::screen::private() { std::thread::spawn(move || { if let Err(e) = crate::film::watch(monitor) { eprintln!("{e}") } }); }
    let mut bye: Option<crate::farewell::Farewell> = None;
    let mut said_bye = false;
    let _ = fs::remove_file(dir().join("resting"));
    while now() < deadline() || bye.is_some() {
        let ended = ended_well() && !stopped();
        if !ended { if let Some(mut b) = bye.take() { b.gone(&kit) } said_bye = false; }
        else if !said_bye && crate::turn::clock().is_none() { said_bye = true; bye = crate::farewell::Farewell::new(); }
        if let Some(b) = &mut bye {
            // both the edge and the label go when their time is over; the card may stay longer
            let on = if now() >= deadline() && !dir().join("resting").exists() {
                for &w in wins.iter().chain(caption.iter()) { let _ = c.unmap_window(w); }
                let _ = fs::write(dir().join("resting"), "");
                true
            } else { match capture_lock(false) { Some(_capture) => { signs.gone(&kit); b.step(&kit, &monitor) }, None => true } };
            if !on { bye = None }
            if now() >= deadline() { sleep(40); continue }
        }
        let _ = fs::remove_file(dir().join("resting"));
        let asked = fs::read_to_string(dir().join("frame")).unwrap_or_default();
        if frame.as_ref().is_some_and(|f| f.1 != asked || f.2.elapsed().as_millis() > f.1.rsplit(' ').next().and_then(|v| v.parse().ok()).unwrap_or(FRAME_MS)) {
            if let Some((w, was, _)) = frame.take() { let _ = c.destroy_window(w); if was == asked { unframe() } }
            let _ = c.flush();
        }
        else if frame.is_none() && !asked.is_empty() {
            let place: Vec<i32> = asked.split(' ').filter_map(|n| n.parse().ok()).collect();
            if let (&[px, py, pw, ph, _ms], Ok(win)) = (&place[..], c.generate_id()) {
                // a little outside, so that nothing of it is covered; cut out by its shape, so it needs no compositor
                let t = (middle.2 / 700).clamp(2, 5);
                let (fw, fh) = ((pw + 4 * t).clamp(8, 16000), (ph + 4 * t).clamp(8, 16000));
                let bar = |x: i32, y: i32, w: i32, h: i32| Rectangle { x: x as i16, y: y as i16, width: w as u16, height: h as u16 };
                let blue = 0xff00_0000 | (RGB.0 as u32) << 16 | (RGB.1 as u32) << 8 | RGB.2 as u32;
                let aux = CreateWindowAux::new().override_redirect(1).border_pixel(0).colormap(cmap).background_pixel(blue);
                let made = c.create_window(depth, win, s.root, (px - 2 * t) as i16, (py - 2 * t) as i16, fw as u16, fh as u16, 0, WindowClass::INPUT_OUTPUT, visual, &aux).is_ok()
                    && c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()).is_ok()
                    && c.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::UNSORTED, win, 0, 0, &[bar(0, 0, fw, t), bar(0, fh - t, fw, t), bar(0, 0, t, fh), bar(fw - t, 0, t, fh)]).is_ok()
                    && c.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[]).is_ok();
                if made { frame = Some((win, asked, std::time::Instant::now())) }
            } else { unframe() }
        }
        if let Some((w, _, _)) = &frame {
            if let Some(_capture) = capture_lock(false) {
                let _ = c.map_window(*w);
                let _ = c.configure_window(*w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
                let _ = c.get_input_focus().ok().and_then(|c| c.reply().ok());
            }
        }
        // a click asked for a ripple; without a compositor it would be a solid square, so there is none
        if let Ok(at) = fs::read_to_string(dir().join("ripple")) {
            let _ = fs::remove_file(dir().join("ripple"));
            if let (true, Some((px, py))) = (composited, at.split_once(' ').and_then(|(a, b)| Some((a.trim().parse::<i32>().ok()?, b.trim().parse::<i32>().ok()?)))) {
                if let Some((w, _, _)) = ripple.take() { let _ = c.destroy_window(w); }
                let half = i32::from(ripple_size) / 2;
                if let Ok(win) = c.generate_id() {
                    let aux = CreateWindowAux::new().override_redirect(1).border_pixel(0).colormap(cmap).background_pixel(0);
                    let made = c.create_window(depth, win, s.root, (px - half) as i16, (py - half) as i16, ripple_size, ripple_size, 0, WindowClass::INPUT_OUTPUT, visual, &aux).is_ok()
                        && c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()).is_ok()
                        && c.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[]).is_ok();
                    if made { ripple = Some((win, ripple_size, std::time::Instant::now())) }
                }
            }
        }
        if let Some((w, size, began)) = ripple {
            let t = began.elapsed().as_secs_f64() * 1000.0 / RIPPLE_MS;
            if t >= 1.0 { let _ = c.destroy_window(w); ripple = None }
            // drawn only while no screenshot is being taken, which takes it off the screen
            else if let Some(_capture) = capture_lock(false) {
                let _ = c.map_window(w);
                let _ = c.configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
                let _ = c.put_image(ImageFormat::Z_PIXMAP, w, gc, size, size, 0, 0, 0, depth, &ripple_frame(size, t));
                let _ = c.get_input_focus().ok().and_then(|c| c.reply().ok());
            }
            let _ = c.flush();
            sleep(16);
            continue;
        }
        // blinking fast before it starts, solid while an agent is in control, fading out while it cools down
        let warming = dir().join("waiting").exists();
        let left = deadline() - now();
        // while it is their turn the blue edge, which means hands off, is away
        if crate::said::sent() { crate::turn::over() }
        let theirs = if stopped() || dir().join("ended").exists() && !ended_well() { crate::turn::over(); None } else { crate::turn::clock().filter(|_| !crate::ask::open() && !cooling()) };
        let cooling = !warming && theirs.is_none() && left <= LINGER;
        // a label near the top saying what the agent is doing
        let hint = if LISTENS.load(std::sync::atomic::Ordering::Relaxed) { TELL } else { "" };
        let says = if stopped() || cooling && fs::read_to_string(dir().join("ended")).is_ok_and(|t| t == HALTED) { "Stopped. The computer is yours".to_string() }
            else if let Some(left) = theirs {
                if left > crate::turn::COUNTED { "Your turn. The agent waits until you are done; click here to let it go on".to_string() }
                else { format!("Your turn. The agent goes on in {} s, unless you move", left.as_secs_f64().ceil() as u32) }
            }
            else if warming { format!("An agent is about to use this computer{hint}") }
            else if cooling { format!("Done: yours again in {} s", left.ceil().max(1.0)) }
            // what it does stands beside the pointer, and how to stop it on the card
            else if dir().join("work").exists() { String::new() } else { format!("{IN_CONTROL}{hint}") };
        if says != said {
            if let Some(w) = caption.take() { let _ = c.destroy_window(w); }
            said = says;
            // the caption is a courtesy: the glow goes on without it
            if !said.is_empty() { caption = label(&s, &said, theirs.is_some(), middle, depth, visual, cmap).ok(); shade = None; }
            // only in their turn it takes a click: "go on"
            crate::turn::sign(None);
            if let (Some(_), Some(w)) = (theirs, caption) {
                let _ = c.shape_mask(shape::SO::SET, shape::SK::INPUT, w, 0, 0, x11rb::NONE);
                crate::turn::sign(s.geometry(w).ok());
            }
        }
        // the compositor dims the windows: in twenty steps, so the property is not rewritten every time round
        let want = if cooling { fade(left) } else { 20 };
        if shade != Some(want) {
            let value = (u64::from(u32::MAX) * u64::from(want) / 20) as u32;
            for &w in wins.iter().chain(caption.iter()) {
                let _ = if want == 20 { c.delete_property(w, opacity).map(drop) } else { c.change_property32(PropMode::REPLACE, w, opacity, AtomEnum::CARDINAL, &[value]).map(drop) };
            }
            shade = Some(want);
        }
        // asked every time round, as a screenshot unmaps the glow itself
        if let Some(_capture) = capture_lock(false) {
            let show = theirs.is_none() && (!warming || (start.elapsed().as_millis() / BLINK_MS) % 2 == 0);
            for &w in wins.iter().chain(caption.iter()) {
                let _ = if show || theirs.is_some() && Some(w) == caption { c.map_window(w) } else { c.unmap_window(w) };
                let _ = c.configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
            }
            let _ = c.get_input_focus().ok().and_then(|c| c.reply().ok()); // done before the lock is let go
        }
        let turn = if stopped() || warming || cooling || crate::ask::open() { crate::sign::Turn::Nobody } else { theirs.map_or(crate::sign::Turn::Agent, crate::sign::Turn::Theirs) };
        if let Some(_capture) = capture_lock(false) {
            let place = s.pointer_at().and_then(|p| s.monitor_at(p.0, p.1)).unwrap_or(monitor);
            signs.show(&kit, turn, &place, if hint.is_empty() { "glowhand" } else { "Esc twice stops it  ·  glowhand" });
            let _ = c.get_input_focus().ok().and_then(|c| c.reply().ok());
        }
        // a command killed mid-action leaves keys or a button down: let go as soon as its lock is free
        if fs::metadata(dir().join("held")).map(|m| m.len() > 0).unwrap_or(false) {
            if let Ok(f) = fs::OpenOptions::new().append(true).open(dir().join("input.lock")) {
                if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 { crate::held::recover(); }
            }
        }
        let _ = c.flush();
        // the tag goes along with the pointer, as smoothly as the screen is drawn
        for _ in 0..if cooling || frame.is_some() || theirs.is_some() { 3 } else { 6 } {
            sleep(16);
            if turn == crate::sign::Turn::Agent { if let Some(_capture) = capture_lock(false) { signs.follow(&kit, &monitor); } }
        }
    }
    // a job that the person stopped, or that nobody ended, is written down as well
    if !dir().join("ended").exists() { crate::diary::keep(&crate::sign::Work::read(), if stopped() { crate::diary::STOPPED } else { crate::diary::LEFT }) }
    crate::turn::over();
    let _ = fs::remove_file(dir().join("resting"));
    Ok(())
}

/// How bright the glow is while it cools down, in twentieths: from full to a fifth over `LINGER` seconds, so
/// the end is plain to see without it vanishing before time.
fn fade(left: f64) -> u32 { (4.0 + 16.0 * (left / LINGER).clamp(0.0, 1.0)).round() as u32 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_two_taps_of_esc_stop() {
        let new = || Twice { down: None, last: None, up: 0 };
        let mut w = new();
        assert!(!w.event(true, true, 100) && !w.event(true, false, 150));
        assert!(w.event(true, true, 400), "two taps");
        let mut w = new();
        w.event(true, true, 100); w.event(true, false, 150);
        assert!(!w.event(true, true, 1300), "too far apart");
        w.event(true, false, 1350);
        assert!(w.event(true, true, 1700), "but the later one counts as a first");
        let mut w = new();
        w.event(true, true, 100); w.event(true, false, 150); w.event(false, true, 200); w.event(false, false, 210);
        assert!(!w.event(true, true, 400), "another key between");
        // held down: the server repeats the press, with or without letting go between
        let mut w = new();
        w.event(true, true, 100);
        assert!(!w.event(true, true, 600) && !w.event(true, true, 640));
        w.event(true, false, 680);
        assert!(!w.event(true, true, 680), "held down is no second tap");
    }
    #[test]
    fn the_cool_down_fades_but_never_to_nothing() {
        assert_eq!(fade(LINGER), 20);
        assert_eq!(fade(0.0), 4);
        assert!(fade(LINGER / 2.0) > fade(1.0));
    }
    #[test]
    fn the_ripple_is_a_ring_that_fades() {
        let px = |f: &[u8], x: usize, y: usize| f[(y * 96 + x) * 4 + 3];
        let start = ripple_frame(96, 0.0);
        assert!(px(&start, 48, 48) > 150, "a dot in the middle at first");
        assert_eq!(px(&start, 1, 1), 0, "the corners stay clear");
        let mid = ripple_frame(96, 0.5);
        assert!(mid.chunks(4).any(|p| p[3] > 60) && px(&mid, 48, 48) == 0, "a ring, no dot, half way");
        assert!(ripple_frame(96, 0.999).chunks(4).all(|p| p[3] < 5), "nearly gone at the end");
    }
    #[test]
    fn a_busy_screen_names_its_holder() {
        assert_eq!(holder("42 100 type", 131), "`type` (pid 42) has had it for 31 s");
        assert_eq!(holder("", 131), "the holder did not say who it is");
    }
    #[test]
    fn the_warning_lasts_longer_while_someone_is_busy() {
        assert_eq!(lead_ms(false, Some(0)), 2000);
        assert_eq!(lead_ms(true, None), 15_000);
        assert_eq!(lead_ms(true, Some(4000)), 6000);
        assert_eq!(lead_ms(true, Some(14_000)), 15_000);
    }
}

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
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub const TITLE: &str = "glowhand-glow";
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
/// What the caption under the glow says. Never anything typed.
pub fn doing(text: &str) {
    let _ = fs::create_dir_all(dir());
    let _ = fs::write(dir().join("doing"), text);
}
pub fn drop_hold() { let _ = fs::remove_file(dir().join("hold")); }
pub fn held() -> bool { dir().join("hold").exists() }
fn read(name: &str) -> f64 { fs::read_to_string(dir().join(name)).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0.0) }
/// Whether the time stamped under this name is still to come.
pub fn running(name: &str) -> bool { now() < read(name) }
fn deadline() -> f64 { read("until").max(read("hold")) }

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

/// Held while the screen is being photographed; the glow stays off meanwhile. The kernel lets go if the holder dies.
fn capture_lock(block: bool) -> Option<fs::File> {
    let f = fs::OpenOptions::new().create(true).append(true).open(dir().join("capture.lock")).ok()?;
    let how = if block { libc::LOCK_EX } else { libc::LOCK_EX | libc::LOCK_NB };
    (unsafe { libc::flock(f.as_raw_fd(), how) } == 0).then_some(f)
}

/// Takes the glow out of the picture: keep the result until the screen has been read.
pub fn out_of_picture(s: &X) -> Option<fs::File> {
    let held = capture_lock(true);
    let mut hid = false;
    for w in s.c.query_tree(s.root).ok().and_then(|c| c.reply().ok()).map(|t| t.children).unwrap_or_default() {
        let shown = s.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok()).is_some_and(|a| a.map_state == MapState::VIEWABLE);
        if shown && s.title(w) == TITLE { let _ = s.c.unmap_window(w); hid = true; }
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
    stamp("until", 60.0)?;
    if held() { stamp("hold", HOLD)?; }
    let waiting = dir().join("waiting");
    // already glowing; but a command stopped during the warning leaves it unfinished, and it is due again
    if lock().is_none() { if waiting.exists() { lead() } return Ok(()) }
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
        if ready.exists() { lead(); return Ok(()) }
        if let Ok(Some(st)) = child.try_wait() {
            return Err(fail(format!("glow process exited with {st}: {}", fs::read_to_string(&log).unwrap_or_default().trim()))
                .next("run `doctor` and fix what it reports"));
        }
        sleep(50);
    }
    Err(fail("the glow process did not become ready within 3 s".into()).next("run `doctor`; a hung X server or compositor is the likely cause"))
}

fn label(s: &X, text: &str, (mx, my, mw): (i32, i32, i32), depth: u8, visual: u32, cmap: u32) -> R<Window> {
    let c = &s.c;
    let (w, h, pixels) = crate::mark::pill(text, mw, (RGB.0 / 255.0 * 0.6, RGB.1 / 255.0 * 0.6, RGB.2 / 255.0 * 0.6))?;
    let win = x(c.generate_id(), "making the caption")?;
    let pix = x(c.generate_id(), "making the caption")?;
    x(c.create_pixmap(depth, pix, s.root, w, h), "making the caption")?;
    let gc = x(c.generate_id(), "drawing the caption")?;
    x(c.create_gc(gc, pix, &CreateGCAux::new()), "drawing the caption")?;
    x(c.put_image(ImageFormat::Z_PIXMAP, pix, gc, w, h, 0, 0, 0, depth, &pixels), "drawing the caption")?;
    let aux = CreateWindowAux::new().override_redirect(1).border_pixel(0).colormap(cmap).background_pixmap(pix);
    let (left, top) = (mx + (mw - i32::from(w)) / 2, my + 40);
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
    while now() < deadline() {
        // solid while an agent is in control; blinking before it starts and while it cools down
        let blink = dir().join("waiting").exists() || deadline() - now() <= LINGER;
        // a label near the top saying what the agent is doing
        let says = if dir().join("waiting").exists() { "An agent is about to use this computer".to_string() }
            else { fs::read_to_string(dir().join("doing")).unwrap_or_default() };
        if says != said {
            if let Some(w) = caption.take() { let _ = c.destroy_window(w); }
            said = says;
            // the caption is a courtesy: the glow goes on without it
            if !said.is_empty() { caption = label(&s, &said, middle, depth, visual, cmap).ok(); }
        }
        // asked every time round, as a screenshot unmaps the glow itself
        if let Some(_capture) = capture_lock(false) {
            let show = !blink || (start.elapsed().as_millis() / BLINK_MS) % 2 == 0;
            for &w in wins.iter().chain(caption.iter()) {
                let _ = if show { c.map_window(w) } else { c.unmap_window(w) };
                let _ = c.configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
            }
            let _ = c.get_input_focus().ok().and_then(|c| c.reply().ok()); // done before the lock is let go
        }
        // a command killed mid-action leaves keys or a button down: let go as soon as its lock is free
        if fs::metadata(dir().join("held")).map(|m| m.len() > 0).unwrap_or(false) {
            if let Ok(f) = fs::OpenOptions::new().append(true).open(dir().join("input.lock")) {
                if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 { crate::held::recover(); }
            }
        }
        let _ = c.flush();
        sleep(100);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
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

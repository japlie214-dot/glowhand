//! What is pressed or temporarily changed on the X server. The server keeps test input pressed after
//! the program that sent it is gone, so it is let go of on stop signals, and the record on disk lets the
//! next command clean up after a kill that cannot be caught.
use crate::glow;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Mutex;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::xtest::ConnectionExt as _;

#[derive(Clone, Copy, PartialEq)]
pub enum Held { Key(u8), Button(u8), Borrowed(u8), CapsOff }

static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());
/// True once anything that can have an effect has left this program.
static SENT: AtomicBool = AtomicBool::new(false);
static PIPE: AtomicI32 = AtomicI32::new(-1);

pub fn mark_sent() { SENT.store(true, Ordering::SeqCst) }
/// True once an app was asked to bring something into view: it may have scrolled, and nothing was pressed or written.
static SHOWN: AtomicBool = AtomicBool::new(false);
pub fn mark_shown() { SHOWN.store(true, Ordering::SeqCst) }
/// What a command that failed has done until then.
pub fn effect() -> &'static str {
    if sent() { "input had already been sent, so part or all of it may have happened. Check with tree or shot before retrying; do not resend blindly." }
    else if SHOWN.load(Ordering::SeqCst) { "nothing was pressed or typed; the app was only asked to bring a control into view, so it may have scrolled." }
    else { "nothing was sent." }
}
pub fn sent() -> bool { SENT.load(Ordering::SeqCst) }

fn encode(h: &Held) -> String {
    match h { Held::Key(c) => format!("k{c}"), Held::Button(b) => format!("b{b}"), Held::Borrowed(c) => format!("m{c}"), Held::CapsOff => "c0".into() }
}
fn decode(s: &str) -> Option<Held> {
    let (kind, n) = s.split_at(1.min(s.len()));
    let n: u8 = n.parse().ok()?;
    match kind { "k" => Some(Held::Key(n)), "b" => Some(Held::Button(n)), "m" => Some(Held::Borrowed(n)), "c" => Some(Held::CapsOff), _ => None }
}
fn persist(v: &[Held]) {
    let _ = std::fs::write(glow::dir().join("held"), v.iter().map(encode).collect::<Vec<_>>().join(" "));
}
pub fn set(h: Held, on: bool) {
    let mut v = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if on { v.push(h) } else if let Some(i) = v.iter().rposition(|&x| x == h) { v.remove(i); }
    persist(&v);
}

/// Where a drag began, for as long as it lasts: what is dragged goes back there when it is cut short, and is not dropped on whatever lies
/// under the pointer by then.
pub fn dragging(from: Option<(i32, i32)>) {
    let file = glow::dir().join("dragged");
    let _ = match from { Some((x, y)) => std::fs::write(file, format!("{x} {y}")), None => std::fs::remove_file(file) };
}
/// Esc ends a drag from one place to another in every toolkit; a slider or a window is brought back by going there.
pub fn put_back(c: &x11rb::rust_connection::RustConnection, root: Window, button: u8) {
    let Some((px, py)) = std::fs::read_to_string(glow::dir().join("dragged")).ok().and_then(|t| { let (a, b) = t.split_once(' ')?; Some((a.parse::<i16>().ok()?, b.parse::<i16>().ok()?)) }) else {
        let _ = c.xtest_fake_input(BUTTON_RELEASE_EVENT, button, 0, root, 0, 0, 0); return
    };
    let owned = || { let a = c.intern_atom(false, b"XdndSelection").ok()?.reply().ok()?.atom; Some(c.get_selection_owner(a).ok()?.reply().ok()?.owner != 0) };
    if owned() == Some(true) {
        let s = c.setup();
        let map = c.get_keyboard_mapping(s.min_keycode, s.max_keycode - s.min_keycode + 1).ok().and_then(|r| r.reply().ok());
        if let Some(i) = map.and_then(|m| m.keysyms.chunks(m.keysyms_per_keycode as usize).position(|k| k[0] == 0xff1b)) {
            glow::own_escape();
            for kind in [KEY_PRESS_EVENT, KEY_RELEASE_EVENT] { let _ = c.xtest_fake_input(kind, s.min_keycode + i as u8, 0, root, 0, 0, 0); }
            let _ = c.get_input_focus().ok().and_then(|r| r.reply().ok());
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
    }
    // together, so that the person's hand cannot come between
    let _ = c.xtest_fake_input(MOTION_NOTIFY_EVENT, 0, 0, root, px, py, 0);
    let _ = c.xtest_fake_input(BUTTON_RELEASE_EVENT, button, 0, root, 0, 0, 0);
    dragging(None);
}

fn undo(items: &[Held]) -> bool {
    let Ok((c, screen)) = x11rb::connect(None) else { return false };
    let root = c.setup().roots[screen].root;
    let fake = |kind: u8, detail: u8| { let _ = c.xtest_fake_input(kind, detail, 0, root, 0, 0, 0); };
    for h in items.iter().rev() {
        match *h {
            Held::Key(k) => fake(KEY_RELEASE_EVENT, k),
            Held::Button(b) => put_back(&c, root, b),
            Held::Borrowed(k) => { let _ = c.change_keyboard_mapping(1, k, 2, &[0, 0]); }
            Held::CapsOff => {
                let s = c.setup();
                if let Some(m) = c.get_keyboard_mapping(s.min_keycode, s.max_keycode - s.min_keycode + 1).ok().and_then(|r| r.reply().ok()) {
                    if let Some(i) = m.keysyms.chunks(m.keysyms_per_keycode as usize).position(|k| k[0] == 0xffe5) {
                        let code = s.min_keycode + i as u8;
                        fake(KEY_PRESS_EVENT, code); fake(KEY_RELEASE_EVENT, code);
                    }
                }
            }
        }
    }
    let _ = c.get_input_focus().ok().and_then(|r| r.reply().ok());
    let _ = c.flush();
    true
}

/// Call only while holding the input lock: whatever is on record belongs to a command that died.
pub fn recover() {
    let path = glow::dir().join("held");
    let left: Vec<Held> = std::fs::read_to_string(&path).unwrap_or_default().split_whitespace().filter_map(decode).collect();
    if left.is_empty() { return }
    if undo(&left) {
        let _ = std::fs::remove_file(path);
        println!("NOTE an earlier command was killed while holding keys or a button; they were released. Check the window before going on.");
    }
}

/// From the first use of the screen on: when the person stops everything, let go of what is held and end.
pub fn watch_stop() {
    static ON: std::sync::Once = std::sync::Once::new();
    ON.call_once(|| { std::thread::spawn(|| {
        while !glow::stopped() { std::thread::sleep(std::time::Duration::from_millis(30)) }
        unsafe { libc::signal(libc::SIGALRM, libc::SIG_DFL); libc::alarm(3) };
        // holding the lock stops the command from pressing anything more
        let v = HELD.lock().unwrap_or_else(|e| e.into_inner());
        if !v.is_empty() && undo(&v) { let _ = std::fs::remove_file(glow::dir().join("held")); }
        eprint!("{}", glow::stopped_fail());
        eprintln!("Effect: {}", effect());
        std::process::exit(130);
    }); });
}

extern "C" fn on_signal(sig: libc::c_int) {
    let byte = sig as u8;
    unsafe { libc::write(PIPE.load(Ordering::SeqCst), (&byte as *const u8).cast(), 1) };
}

/// Release everything, then exit, when asked to stop.
pub fn watch_signals() {
    let mut fds = [0; 2];
    if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 { return }
    PIPE.store(fds[1], Ordering::SeqCst);
    std::thread::spawn(move || {
        let mut sig = 0u8;
        if unsafe { libc::read(fds[0], (&mut sig as *mut u8).cast(), 1) } != 1 { return }
        // releasing must not hang either
        unsafe { libc::signal(libc::SIGALRM, libc::SIG_DFL); libc::alarm(3) };
        // holding the lock stops the interrupted command from pressing anything more
        let v = HELD.lock().unwrap_or_else(|e| e.into_inner());
        if !v.is_empty() && undo(&v) { let _ = std::fs::remove_file(glow::dir().join("held")); }
        if i32::from(sig) == libc::SIGALRM { eprintln!("ERROR TIMED_OUT: the command ran far too long, so an app or the display server is not answering; held keys and buttons were released"); }
        else { eprintln!("ERROR INTERRUPTED: stopped by signal {sig}; held keys and buttons were released"); }
        eprintln!("Effect: {}", if sent() { "input had already been sent, so part of it may have happened. Check before retrying." } else { "nothing was sent." });
        std::process::exit(128 + sig as i32);
    });
    for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGALRM] {
        unsafe { libc::signal(s, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_record_reads_back() {
        for h in [Held::Key(38), Held::Button(1), Held::Borrowed(250), Held::CapsOff] {
            assert!(decode(&encode(&h)) == Some(h));
        }
        assert!(decode("").is_none() && decode("z9").is_none() && decode("k999").is_none());
    }
}
